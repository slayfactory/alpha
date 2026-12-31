//! The real [`Maker`](crate::link::Maker) and the disk: threads of their own, so that nothing that waits is on the deciding one.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use alpha_bot_net::conn::Conn;
use alpha_bot_net::http::Client;
use alpha_bot_wire::recover::KEY_HEADER;
use alpha_bot_wire::{json, say, Coins};
use rustls::ClientConfig;

use crate::link::{Got, Want};
use crate::state::{self, State};

/// Where the exchange is; the tests give their own.
#[derive(Clone)]
pub struct Hosts {
    pub api: (String, u16),
    pub stream: (String, u16),
    pub rest: (String, u16),
    pub tls: Arc<ClientConfig>,
}

impl Hosts {
    pub fn binance() -> Result<Hosts, rustls::Error> {
        Ok(Hosts {
            api: ("ws-fapi.binance.com".into(), 443),
            stream: ("fstream.binance.com".into(), 443),
            rest: ("fapi.binance.com".into(), 443),
            tls: alpha_bot_net::http::tls_config()?,
        })
    }
}

const API_PATH: &str = "/ws-fapi/v1";
/// A full socket holds the deciding thread no longer than this; then the other connection takes the act.
const SEND_WAIT: Duration = Duration::from_millis(5);
/// A list without an answer is dropped after this, its connection with it.
const LIST_WAIT: Duration = Duration::from_secs(2);

/// Connections are made by one thread, lists asked by another: a list that hangs holds no connection back.
pub struct Maker {
    connect: SyncSender<Want>,
    lists: SyncSender<Want>,
    got: Receiver<Got<Conn>>,
}

impl Maker {
    /// `api_key` goes into the header of the `GET`s; it is written to no log.
    pub fn start(hosts: Hosts, api_key: &[u8]) -> std::io::Result<Maker> {
        let (connect, to_connect) = sync_channel::<Want>(16);
        let (lists, to_list) = sync_channel::<Want>(64);
        let (give, got) = sync_channel::<Got<Conn>>(64);
        let header = format!("{KEY_HEADER}: {}\r\n", String::from_utf8_lossy(api_key));
        for (name, asked) in [("bot-connect", to_connect), ("bot-lists", to_list)] {
            let (hosts, header, give) = (hosts.clone(), header.clone(), give.clone());
            thread::Builder::new().name(name.into()).spawn(move || {
                let mut rest: Option<Client> = None;
                for want in asked {
                    let made = make(&hosts, &header, &mut rest, want);
                    let made = made.unwrap_or_else(|wait| Got::Failed(want, wait));
                    if give.send(made).is_err() {
                        return;
                    }
                }
            })?;
        }
        Ok(Maker {
            connect,
            lists,
            got,
        })
    }
}

/// `Err` = not made, with the ms the exchange said to stay away (0 = it said nothing).
fn make(
    hosts: &Hosts,
    header: &str,
    rest: &mut Option<Client>,
    want: Want,
) -> Result<Got<Conn>, i64> {
    let open = |(host, port): &(String, u16), path: &str| {
        let conn = Conn::open(host, *port, path, hosts.tls.clone(), false);
        // the path is not printed: a stream's is its key
        conn.map_err(|e| say!("hands: no connection to {host}: {e}"))
            .map(|mut c| {
                c.set_send_wait(SEND_WAIT);
                c
            })
            .map_err(|()| 0)
    };
    match want {
        Want::Rest { post, path, key } => {
            let path = std::str::from_utf8(path.as_bytes()).map_err(|_| 0_i64)?;
            let (status, body) = ask(hosts, header, rest, post, path)?;
            let code = json::parse(&body)
                .and_then(|v| v.get(b"code")?.int())
                .unwrap_or(0);
            Ok(Got::Rest {
                key,
                post,
                status,
                code,
            })
        }
        Want::Api(i) => Ok(Got::Api(i, open(&hosts.api, API_PATH)?)),
        Want::Stream(path) => {
            let path = std::str::from_utf8(path.as_bytes()).map_err(|_| 0_i64)?;
            Ok(Got::Stream(open(&hosts.stream, path)?))
        }
        Want::Get(list, path, round) => {
            let path = std::str::from_utf8(path.as_bytes()).map_err(|_| 0_i64)?;
            // a kept connection may have been closed: once more on a new one
            for _ in 0..2 {
                let kept = rest.is_some();
                if !kept {
                    let (host, port) = &hosts.rest;
                    *rest = Client::connect_within(host, *port, hosts.tls.clone(), LIST_WAIT).ok();
                }
                let Some(client) = rest.as_mut() else {
                    break;
                };
                match client.request("GET", path, header) {
                    Ok((200, body)) => return Ok(Got::List(list, round, body)),
                    Ok((status, _)) => {
                        say!("hands: a list answered {status}");
                        let wait = client.retry_after.unwrap_or(0).saturating_mul(1_000);
                        return Err(i64::try_from(wait).unwrap_or(0));
                    }
                    Err(_) => {
                        *rest = None;
                        // a new connection that does not answer is not asked twice
                        if !kept {
                            break;
                        }
                    }
                }
            }
            Err(0)
        }
    }
}

/// A request of what rests: once more on a new connection, a kept one may have been closed. Each may arrive twice without harm: a
/// stop carries its id, a countdown and a cancel say the same again.
fn ask(
    hosts: &Hosts,
    header: &str,
    rest: &mut Option<Client>,
    post: bool,
    path: &str,
) -> Result<(u16, Vec<u8>), i64> {
    let method = if post { "POST" } else { "DELETE" };
    for _ in 0..2 {
        if rest.is_none() {
            let (host, port) = &hosts.rest;
            *rest = Client::connect_within(host, *port, hosts.tls.clone(), LIST_WAIT).ok();
        }
        let Some(client) = rest.as_mut() else {
            break;
        };
        match client.request(method, path, header) {
            Ok(answer) => return Ok(answer),
            Err(_) => *rest = None,
        }
    }
    Err(0)
}

impl crate::link::Maker for Maker {
    type Link = Conn;

    fn want(&mut self, what: Want) -> bool {
        let to = match what {
            Want::Get(..) | Want::Rest { .. } => &self.lists,
            Want::Api(_) | Want::Stream(_) => &self.connect,
        };
        to.try_send(what).is_ok()
    }

    fn got(&mut self) -> Option<Got<Conn>> {
        self.got.try_recv().ok()
    }
}

/// The disk thread: the newest state it has is the one written.
pub struct Disk {
    states: SyncSender<State>,
    well: Arc<AtomicBool>,
    /// The names the file is written with.
    names: Arc<Mutex<Coins>>,
}

impl Disk {
    pub fn start(dir: PathBuf, coins: Coins) -> std::io::Result<Disk> {
        let (give, states) = sync_channel::<State>(16);
        let well = Arc::new(AtomicBool::new(true));
        let tell = well.clone();
        let names = Arc::new(Mutex::new(coins));
        let coins = names.clone();
        thread::Builder::new()
            .name("bot-state".into())
            .spawn(move || {
                while let Ok(mut state) = states.recv() {
                    while let Ok(newer) = states.try_recv() {
                        state = newer;
                    }
                    // a failed write is tried again with the next change
                    let coins = coins.lock().unwrap_or_else(PoisonError::into_inner);
                    let written = state::save(&dir, &state, &coins);
                    if let Err(e) = &written {
                        say!("ALARM: the state is not on disk: {e}");
                    }
                    tell.store(written.is_ok(), Ordering::Relaxed);
                }
            })?;
        Ok(Disk {
            states: give,
            well,
            names,
        })
    }

    /// The list of coins has changed: a new listing has its name in the file before anything of it is.
    pub fn coins(&self, coins: &Coins) {
        *self.names.lock().unwrap_or_else(PoisonError::into_inner) = coins.clone();
    }

    /// `false` = not taken now: offered again.
    pub fn offer(&self, state: &State) -> bool {
        self.states.try_send(*state).is_ok()
    }

    /// Did the last write succeed?
    pub fn healthy(&self) -> bool {
        self.well.load(Ordering::Relaxed)
    }
}
