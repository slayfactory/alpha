//! The real [`Maker`](crate::link::Maker) and the disk: threads of their own, so that nothing that waits is on the deciding one.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender, TrySendError};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use alpha_bot_net::conn::Conn;
use alpha_bot_net::http::Client;
use alpha_bot_wire::recover::KEY_HEADER;
use alpha_bot_wire::Coins;
use rustls::ClientConfig;

use crate::link::{Got, Want};
use crate::rig::Offered;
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

pub struct Maker {
    wants: SyncSender<Want>,
    got: Receiver<Got<Conn>>,
}

impl Maker {
    /// `api_key` goes into the header of the `GET`s; it is written to no log.
    pub fn start(hosts: Hosts, api_key: &[u8]) -> std::io::Result<Maker> {
        let (wants, asked) = sync_channel::<Want>(64);
        let (give, got) = sync_channel::<Got<Conn>>(64);
        let header = format!("{KEY_HEADER}: {}\r\n", String::from_utf8_lossy(api_key));
        thread::Builder::new()
            .name("bot-connect".into())
            .spawn(move || {
                let mut rest: Option<Client> = None;
                for want in asked {
                    let made = make(&hosts, &header, &mut rest, want);
                    if give.send(made.unwrap_or(Got::Failed(want))).is_err() {
                        return;
                    }
                }
            })?;
        Ok(Maker { wants, got })
    }
}

fn make(hosts: &Hosts, header: &str, rest: &mut Option<Client>, want: Want) -> Option<Got<Conn>> {
    let open = |(host, port): &(String, u16), path: &str| {
        let conn = Conn::open(host, *port, path, hosts.tls.clone(), false);
        conn.map_err(|e| eprintln!("hands: no connection to {host}: {e}"))
            .ok()
            .map(|mut c| {
                c.set_send_wait(SEND_WAIT);
                c
            })
    };
    match want {
        Want::Api(i) => Some(Got::Api(i, open(&hosts.api, API_PATH)?)),
        Want::Stream(path) => {
            let path = std::str::from_utf8(path.as_bytes()).ok()?;
            Some(Got::Stream(open(&hosts.stream, path)?))
        }
        Want::Get(list, path) => {
            let path = std::str::from_utf8(path.as_bytes()).ok()?;
            // a kept connection may have been closed: once more on a new one
            for _ in 0..2 {
                if rest.is_none() {
                    let (host, port) = &hosts.rest;
                    *rest = Client::connect_to(host, *port, hosts.tls.clone()).ok();
                }
                match rest.as_mut()?.request("GET", path, header) {
                    Ok((200, body)) => return Some(Got::List(list, body)),
                    Ok((status, _)) => {
                        eprintln!("hands: a list answered {status}");
                        return None;
                    }
                    Err(_) => *rest = None,
                }
            }
            None
        }
    }
}

impl crate::link::Maker for Maker {
    type Link = Conn;

    fn want(&mut self, what: Want) -> bool {
        self.wants.try_send(what).is_ok()
    }

    fn got(&mut self) -> Option<Got<Conn>> {
        self.got.try_recv().ok()
    }
}

/// The disk thread: the newest state it has is the one written.
pub struct Disk {
    states: SyncSender<State>,
    broken: Arc<AtomicBool>,
}

impl Disk {
    pub fn start(dir: PathBuf, coins: Coins) -> std::io::Result<Disk> {
        let (give, states) = sync_channel::<State>(16);
        let broken = Arc::new(AtomicBool::new(false));
        let tell = broken.clone();
        thread::Builder::new()
            .name("bot-state".into())
            .spawn(move || {
                while let Ok(mut state) = states.recv() {
                    while let Ok(newer) = states.try_recv() {
                        state = newer;
                    }
                    if let Err(e) = state::save(&dir, &state, &coins) {
                        eprintln!("ALARM: the state is not on disk: {e}");
                        tell.store(true, Ordering::Relaxed);
                    }
                }
            })?;
        Ok(Disk {
            states: give,
            broken,
        })
    }

    pub fn offer(&self, state: &State) -> Offered {
        if self.broken.load(Ordering::Relaxed) {
            return Offered::Broken;
        }
        match self.states.try_send(*state) {
            Ok(()) => Offered::Taken,
            Err(TrySendError::Full(_)) => Offered::Busy,
            Err(TrySendError::Disconnected(_)) => Offered::Broken,
        }
    }
}
