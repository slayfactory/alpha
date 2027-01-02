//! The real [`Maker`](crate::link::Maker) and the disk: threads of their own, so that nothing that waits is on the deciding one.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, RecvTimeoutError, SyncSender};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use alpha_bot_net::conn::Conn;
use alpha_bot_net::http::Client;
use alpha_bot_net::skew;
use alpha_bot_wire::codes::OVERLOADED;
use alpha_bot_wire::recover::{self, KEY_HEADER};
use alpha_bot_wire::{json, say, Account, Coins};
use rustls::ClientConfig;

use crate::lane::{self, Lane, FIRST_WAIT_MS};
use crate::link::{Got, Want, NOT_SENT};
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
/// A state whose write failed is written again this often.
const DISK_AGAIN: Duration = Duration::from_millis(100);
/// A write under way longer than this counts as failed: a disk that stands still says nothing.
const DISK_LATE: Duration = Duration::from_secs(1);
/// A list without an answer is dropped after this, its connection with it.
const LIST_WAIT: Duration = Duration::from_secs(2);

/// The status codes by which the exchange says «stay away», and how long if it names no time.
pub(crate) fn away_ms(status: u16) -> i64 {
    match status {
        429 => 10_000,
        418 => 120_000,
        503 => 1_000,
        _ => 0,
    }
}

/// What the threads of what rests share.
#[derive(Default)]
struct Queue {
    lane: Lane,
    account: Option<&'static Account>,
    /// The program is ending.
    closed: bool,
}

#[derive(Default)]
struct Rest {
    queue: Mutex<Queue>,
    wake: Condvar,
}

impl Rest {
    fn queue(&self) -> MutexGuard<'_, Queue> {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Takes what is next, sends it, tells the answer.
    fn serve(&self, hosts: &Hosts, header: &str, give: &SyncSender<Got<Conn>>) {
        let mut kept: Option<Client> = None;
        loop {
            let mut queue = self.queue();
            let want = loop {
                if queue.closed {
                    return;
                }
                if let Some(want) = queue.lane.take() {
                    break want;
                }
                queue = self
                    .wake
                    .wait(queue)
                    .unwrap_or_else(PoisonError::into_inner);
            };
            let account = queue.account;
            drop(queue);
            let made = rest_call(hosts, header, &mut kept, account, want);
            let made = made.unwrap_or_else(|wait| Got::Failed(want, wait));
            if give.send(made).is_err() {
                return;
            }
            // after its word is given: the next of its key is answered after it
            if let Want::Rest { key, .. } = want {
                self.queue().lane.done(key);
                self.wake.notify_all();
            }
        }
    }
}

/// Connections are made by one thread, lists asked by another, the exchange's time by a third, what rests sent by
/// [`lane::CONNECTIONS`] more: none waits behind another.
pub struct Maker {
    connect: SyncSender<Asked>,
    lists: SyncSender<Asked>,
    time: SyncSender<Asked>,
    rest: Arc<Rest>,
    got: Receiver<Got<Conn>>,
}

/// A want and when it was queued.
type Asked = (Want, Instant);

impl Drop for Maker {
    fn drop(&mut self) {
        self.rest.queue().closed = true;
        self.rest.wake.notify_all();
    }
}

impl Maker {
    /// `api_key` goes into the header of the REST requests; it is written to no log.
    pub fn start(hosts: Hosts, api_key: &[u8]) -> std::io::Result<Maker> {
        let (connect, to_connect) = sync_channel::<Asked>(16);
        let (lists, to_list) = sync_channel::<Asked>(64);
        let (time, to_ask) = sync_channel::<Asked>(4);
        let (give, got) = sync_channel::<Got<Conn>>(64);
        // the names are asked now, not when there is something to sell
        for (host, port) in [&hosts.api, &hosts.stream, &hosts.rest] {
            let _ = alpha_bot_net::addr::of(host, *port);
        }
        let header = format!("{KEY_HEADER}: {}\r\n", String::from_utf8_lossy(api_key));
        let rest = Arc::new(Rest::default());
        let asks = [
            ("bot-connect", to_connect),
            ("bot-lists", to_list),
            ("bot-time", to_ask),
        ];
        for (name, asked) in asks {
            let (hosts, header, give) = (hosts.clone(), header.clone(), give.clone());
            let shared = rest.clone();
            thread::Builder::new().name(name.into()).spawn(move || {
                let mut kept: Option<Client> = None;
                for (want, queued) in asked {
                    // told before any want
                    let account = shared.queue().account;
                    let made = make(&hosts, &header, &mut kept, account, queued, want);
                    let made = made.unwrap_or_else(|wait| Got::Failed(want, wait));
                    if give.send(made).is_err() {
                        return;
                    }
                }
            })?;
        }
        for i in 0..lane::CONNECTIONS {
            let (serving, hosts, header, give) =
                (rest.clone(), hosts.clone(), header.clone(), give.clone());
            thread::Builder::new()
                .name(format!("bot-rest-{i}"))
                .spawn(move || serving.serve(&hosts, &header, &give))?;
        }
        Ok(Maker {
            connect,
            lists,
            time,
            rest,
            got,
        })
    }
}

/// One request of what rests. Each try is stamped when it leaves; it goes once more on a new connection if it has no answer
/// (a kept one may have been closed). Each may arrive twice without harm: a stop carries its id, a countdown and a cancel say
/// the same again.
fn rest_call(
    hosts: &Hosts,
    header: &str,
    rest: &mut Option<Client>,
    account: Option<&Account>,
    want: Want,
) -> Result<Got<Conn>, i64> {
    let Want::Rest {
        post,
        path,
        key,
        at_ms,
        queued,
    } = want
    else {
        return Err(0);
    };
    let time = path.as_bytes() == skew::PATH.as_bytes();
    let method = match (time, post) {
        (true, _) => "GET",
        (_, true) => "POST",
        (_, false) => "DELETE",
    };
    let mut unanswered = false;
    for first in [true, false] {
        // a close is not tried twice: one carried out whose reply was lost would sell again
        if unanswered && crate::road::is_key(key) {
            break;
        }
        if rest.is_none() {
            let (host, port) = &hosts.rest;
            *rest = Client::connect_within(host, *port, hosts.tls.clone(), LIST_WAIT).ok();
        }
        // a close with no connection, or held too long before it: surely not sent, and said so
        if crate::road::is_key(key) && (rest.is_none() || queued.elapsed() > crate::road::AGE) {
            return Ok(Got::Rest {
                key,
                post,
                status: 0,
                code: NOT_SENT,
            });
        }
        // stamped once the connection stands: its making is no part of the request's window
        let mut signed = path.as_bytes().to_vec();
        if !time {
            let waited = i64::try_from(queued.elapsed().as_millis()).unwrap_or(0);
            let now = u64::try_from(at_ms.saturating_add(waited)).unwrap_or(0);
            recover::stamp(account.ok_or(0_i64)?, now, &mut signed);
        }
        let signed = std::str::from_utf8(&signed).map_err(|_| 0_i64)?;
        let Some(client) = rest.as_mut() else {
            break;
        };
        client.whole = first.then_some(Duration::from_millis(FIRST_WAIT_MS));
        let Ok((status, body)) = client.request(method, signed, header) else {
            *rest = None;
            unanswered = true;
            continue;
        };
        if away_ms(status) > 0 {
            let told = client.retry_after.and_then(|s| i64::try_from(s).ok());
            let told = told.map(|s| s.saturating_mul(1_000));
            let ms = told.unwrap_or_else(|| away_ms(status));
            // 429 / 418 and the overload refuse a request before it is looked at; any other 503 says nothing
            if crate::road::is_key(key) {
                let overloaded = i64::from(OVERLOADED);
                let code = json::parse(&body).and_then(|v| {
                    let v = v.get(b"code")?;
                    v.int().or_else(|| v.code().map(i64::from))
                });
                let refused = match status {
                    429 | 418 => Some(NOT_SENT),
                    503 if code == Some(overloaded) => Some(overloaded),
                    _ => None,
                };
                if let Some(code) = refused {
                    return Ok(Got::Away {
                        key,
                        status,
                        code,
                        ms,
                    });
                }
            }
            return Err(ms);
        }
        let field: &[u8] = if time { b"serverTime" } else { b"code" };
        let code = json::parse(&body)
            .and_then(|v| {
                let v = v.get(field)?;
                v.int().or_else(|| v.code().map(i64::from))
            })
            .unwrap_or(0);
        if !lane::says(post, unanswered, code) {
            return Err(0);
        }
        return Ok(Got::Rest {
            key,
            post,
            status,
            code,
        });
    }
    Err(0)
}

/// `Err` = not made, with the ms the exchange said to stay away (0 = it said nothing).
fn make(
    hosts: &Hosts,
    header: &str,
    rest: &mut Option<Client>,
    account: Option<&Account>,
    queued: Instant,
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
        Want::Rest { .. } if lane::apart(&want) => rest_call(hosts, header, rest, None, want),
        // the lane of its own has these
        Want::Rest { .. } => Err(0),
        Want::Api(i) => Ok(Got::Api(i, open(&hosts.api, API_PATH)?)),
        Want::Stream(path) => {
            let path = std::str::from_utf8(path.as_bytes()).map_err(|_| 0_i64)?;
            Ok(Got::Stream(open(&hosts.stream, path)?))
        }
        Want::Get(list, path, round) => {
            let mut signed = Vec::new();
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
                // signed as it leaves: a dead connection's try before it has taken its seconds
                match account {
                    Some(account) => {
                        let waited = u64::try_from(queued.elapsed().as_millis()).unwrap_or(0);
                        recover::restamp(account, path.as_bytes(), waited, &mut signed);
                    }
                    None => {
                        signed.clear();
                        signed.extend_from_slice(path.as_bytes());
                    }
                }
                let path = std::str::from_utf8(&signed).map_err(|_| 0_i64)?;
                // not the limit a first try of the time left
                client.whole = None;
                match client.request("GET", path, header) {
                    Ok((200, body)) => return Ok(Got::List(list, round, body)),
                    Ok((status, body)) => {
                        let code = json::parse(&body)
                            .and_then(|v| v.get(b"code").and_then(json::Val::code));
                        let code = code.unwrap_or(0);
                        say!("hands: the list {list:?} answered {status}, code {code}");
                        let told = client.retry_after.and_then(|s| i64::try_from(s).ok());
                        let wait = told.map(|s| s.saturating_mul(1_000));
                        return Err(wait.unwrap_or_else(|| away_ms(status)));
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

impl crate::link::Maker for Maker {
    type Link = Conn;

    fn signer(&mut self, account: &'static Account) {
        self.rest.queue().account = Some(account);
    }

    fn want(&mut self, what: Want) -> bool {
        let to = match what {
            Want::Rest { .. } if !lane::apart(&what) => {
                let taken = self.rest.queue().lane.push(what);
                self.rest.wake.notify_one();
                return taken;
            }
            Want::Get(..) => &self.lists,
            Want::Rest { .. } => &self.time,
            Want::Api(_) | Want::Stream(_) => &self.connect,
        };
        to.try_send((what, Instant::now())).is_ok()
    }

    fn got(&mut self) -> Option<Got<Conn>> {
        self.got.try_recv().ok()
    }
}

/// The disk thread: the newest state it has is the one written.
pub struct Disk {
    states: SyncSender<State>,
    well: Arc<AtomicBool>,
    /// The names the file is written with; held while the file is written.
    names: Arc<Mutex<Coins>>,
    dir: PathBuf,
    /// The last write is done: the thread writes no older state over it.
    closed: Arc<AtomicBool>,
    /// The clock of `writing`.
    from: Instant,
    /// Since when a write is under way, ns of `from`; 0 = none.
    writing: Arc<AtomicU64>,
}

impl Disk {
    pub fn start(dir: PathBuf, coins: Coins) -> std::io::Result<Disk> {
        let (give, states) = sync_channel::<State>(16);
        let well = Arc::new(AtomicBool::new(true));
        let tell = well.clone();
        let names = Arc::new(Mutex::new(coins));
        let coins = names.clone();
        let closed = Arc::new(AtomicBool::new(false));
        let (over, own) = (closed.clone(), dir.clone());
        let writing = Arc::new(AtomicU64::new(0));
        let (from, since) = (Instant::now(), writing.clone());
        thread::Builder::new()
            .name("bot-state".into())
            .spawn(move || {
                // the state whose write failed: tried again until written or a newer one comes
                let mut failed: Option<State> = None;
                loop {
                    let next = match failed {
                        None => states.recv().ok(),
                        Some(old) => match states.recv_timeout(DISK_AGAIN) {
                            Ok(newer) => Some(newer),
                            Err(RecvTimeoutError::Timeout) => Some(old),
                            Err(RecvTimeoutError::Disconnected) => None,
                        },
                    };
                    let Some(mut state) = next else {
                        break;
                    };
                    while let Ok(newer) = states.try_recv() {
                        state = newer;
                    }
                    let coins = coins.lock().unwrap_or_else(PoisonError::into_inner);
                    if over.load(Ordering::Relaxed) {
                        break;
                    }
                    let begun = u64::try_from(from.elapsed().as_nanos()).unwrap_or(u64::MAX);
                    since.store(begun.max(1), Ordering::Release);
                    let written = state::save(&own, &state, &coins);
                    // said once a row of failures
                    if let (Err(e), None) = (&written, failed) {
                        say!("ALARM: the state is not on disk: {e}");
                    }
                    failed = written.is_err().then_some(state);
                    tell.store(written.is_ok(), Ordering::Relaxed);
                    // after its word: a late write that failed is never seen as sound
                    since.store(0, Ordering::Release);
                }
            })?;
        Ok(Disk {
            states: give,
            well,
            names,
            dir,
            closed,
            from,
            writing,
        })
    }

    /// The state written at the end, after any write of the thread under way; the thread writes nothing after it.
    pub fn last(&self, state: &State) -> std::io::Result<()> {
        let coins = self.names.lock().unwrap_or_else(PoisonError::into_inner);
        self.closed.store(true, Ordering::Relaxed);
        state::save_through(&self.dir, "state.last.tmp", state, &coins)
    }

    /// The list of coins has changed: a new listing has its name in the file before anything of it is.
    pub fn coins(&self, coins: &Coins) {
        *self.names.lock().unwrap_or_else(PoisonError::into_inner) = coins.clone();
    }

    /// `false` = not taken now: offered again.
    pub fn offer(&self, state: &State) -> bool {
        self.states.try_send(*state).is_ok()
    }

    /// Did the last write succeed, and is the one under way not late?
    pub fn healthy(&self) -> bool {
        let since = self.writing.load(Ordering::Acquire);
        let late = since > 0
            && self
                .from
                .elapsed()
                .saturating_sub(Duration::from_nanos(since))
                > DISK_LATE;
        !late && self.well.load(Ordering::Relaxed)
    }
}
