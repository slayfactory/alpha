//! Step (a2) of the ladder (`kb/task/TK-1125/launch.md` § 5): the first minutes on a real account. One quiet coin, small sizes,
//! one step after the other, each with its check and one line; the first difference stops the drill with everything cancelled and
//! closed. Orders go by the hands (`bot/hands`) as the bot sends them: there is no second road to the exchange. What the drill asks
//! beside them are lists and settings, all `GET`s. Every message of the exchange and every request (keys left out) goes to a file.

mod exits;
mod own;
pub mod probe;

use crate::address::Address;
use crate::http::Client;
use crate::parse::fixed;
use crate::preflight;
use alpha_bot::types::{
    usd_of, Act, Answer, Coin, Kind, Ns, Order, OrderId, OwnStop, Px, Qty, Said, Side, Usd, E8,
    NS_IN_MS,
};
use alpha_bot_hands::link::{Got, Link, Maker, Text, Want};
use alpha_bot_hands::own::OwnShot;
use alpha_bot_hands::pulse::Pulse;
use alpha_bot_hands::state::State;
use alpha_bot_hands::{Hands, Tick, Told, Trouble};
use alpha_bot_wire::recover::{self, KEY_HEADER};
use alpha_bot_wire::{Account, ClientId, Symbol, Writer};
use serde_json::Value;
use std::cell::RefCell;
use std::fs::File;
use std::io::{self, Write as _};
use std::rc::Rc;

/// The exchange's time as the program reckons it.
pub type Clock = Rc<dyn Fn() -> Ns>;

/// The most the drill has out at once, $.
pub const MAX_OUT_USD: i64 = 45;
/// Its entry, $.
pub const ENTRY_USD: i64 = 20;
/// The leverage the account is set to by hand.
pub const LEVERAGE: i64 = 10;
/// The close that is under the exchange's smallest order, $.
const SMALL_CLOSE_USD: i64 = 4;
/// The exchange's smallest order, $.
const LEAST_USD: i64 = 5;
/// A reply or a word of the stream is waited for this long.
const REPLY_MS: i64 = 5_000;
/// An entry that waits to be filled moves to the new price this often, and gives up after this long.
const REPRICE_MS: i64 = 10_000;
const FILL_MS: i64 = 600_000;
/// A post-only entry the exchange refused: the pause before the new price, and how many in a row end the drill.
const POST_ONLY_PAUSE_MS: i64 = 1_000;
const POST_ONLY_TRIES: u32 = 5;
/// The ids of the questions that measure the road: orders that do not exist.
const ASK_FROM: u32 = 900_000;
const QUESTIONS: u32 = 20;
/// The stop's trigger is this many bps beyond what was paid: 10 %, give or take the tick and a second fill.
const STOP_FAR: std::ops::RangeInclusive<i64> = 900..=1_100;
/// The drill's own countdown.
const SHORT_MS: u64 = 5_000;
/// A cancelled stop is back this soon: the hands' list is a minute apart.
const STOP_BACK_MS: i64 = 75_000;

/// What stands around the drill: the wait for the next message and the exchange's `GET`s.
pub trait Around {
    /// Until a link in `fds` has something, or about a millisecond.
    fn idle(&mut self, fds: &mut Vec<libc::pollfd>);
    fn get(&mut self, path: &str) -> io::Result<(u16, Vec<u8>)>;
    /// The drill's own short countdown and its own stop.
    fn post(&mut self, path: &str) -> io::Result<(u16, Vec<u8>)>;
    fn delete(&mut self, path: &str) -> io::Result<(u16, Vec<u8>)>;
}

/// The exchange itself: its `GET`s with the key's header on a kept connection, and a sleep on the links.
pub struct Real {
    address: Address,
    header: String,
    client: Option<Client>,
}

impl Real {
    pub fn new(address: Address, api_key: &[u8]) -> io::Result<Real> {
        let header = format!("{KEY_HEADER}: {}\r\n", String::from_utf8_lossy(api_key));
        Ok(Real {
            client: Some(address.rest()?),
            address,
            header,
        })
    }
}

impl Around for Real {
    fn idle(&mut self, fds: &mut Vec<libc::pollfd>) {
        // SAFETY: the array is live and as long as said.
        unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, 1) };
    }

    fn get(&mut self, path: &str) -> io::Result<(u16, Vec<u8>)> {
        self.ask("GET", path)
    }

    fn post(&mut self, path: &str) -> io::Result<(u16, Vec<u8>)> {
        self.ask("POST", path)
    }

    fn delete(&mut self, path: &str) -> io::Result<(u16, Vec<u8>)> {
        self.ask("DELETE", path)
    }
}

impl Real {
    fn ask(&mut self, method: &str, path: &str) -> io::Result<(u16, Vec<u8>)> {
        // a kept connection may have been closed: once more on a new one
        let mut failed = io::Error::other("not asked");
        for _ in 0..2 {
            let client = match self.client.as_mut() {
                Some(c) => c,
                None => self.client.insert(self.address.rest()?),
            };
            match client.request(method, path, &self.header) {
                Ok(got) => return Ok(got),
                Err(e) => (failed, self.client) = (e, None),
            }
        }
        Err(failed)
    }
}

/// The words that are never written: the values of these members.
const SECRET: [&str; 3] = ["\"apiKey\":\"", "\"signature\":\"", "\"listenKey\":\""];

fn scrub(text: &str, api_key: &str) -> String {
    let mut out = text.to_string();
    if !api_key.is_empty() {
        out = out.replace(api_key, "***");
    }
    for key in SECRET {
        let mut from = 0;
        while let Some(at) = out.get(from..).and_then(|s| s.find(key)) {
            let start = from + at + key.len();
            let end = out
                .get(start..)
                .and_then(|s| s.find('"'))
                .map_or(out.len(), |n| start + n);
            out.replace_range(start..end, "***");
            from = start;
        }
    }
    if let Some(at) = out.find("signature=") {
        let start = at + "signature=".len();
        let end = out
            .get(start..)
            .and_then(|s| s.find('&'))
            .map_or(out.len(), |n| start + n);
        out.replace_range(start..end, "***");
    }
    out
}

/// One message: when, by which road, what.
pub struct Message {
    pub at: Ns,
    pub road: &'static str,
    pub text: String,
}

/// Everything that went and came.
pub struct Record {
    file: Option<File>,
    clock: Clock,
    api_key: String,
    pub messages: Vec<Message>,
    /// The stop-unfilled case: how far past its level, on the side where it cannot fill, the limit of an own stop goes out.
    /// 0 = as the hands wrote it.
    wrong_limit: Px,
}

impl Record {
    pub fn new(file: Option<File>, clock: Clock, api_key: &[u8]) -> Rc<RefCell<Record>> {
        Rc::new(RefCell::new(Record {
            file,
            clock,
            api_key: String::from_utf8_lossy(api_key).into_owned(),
            messages: Vec::new(),
            wrong_limit: 0,
        }))
    }

    /// One message, its keys left out.
    pub fn add(&mut self, road: &'static str, text: &[u8]) {
        let at = (self.clock)();
        let text = scrub(&String::from_utf8_lossy(text), &self.api_key);
        if let Some(f) = self.file.as_mut() {
            // the drill goes on if the file fails: its lines on the screen are the result
            drop(writeln!(f, "{}\t{road}\t{text}", at / NS_IN_MS));
        }
        self.messages.push(Message { at, road, text });
    }
}

/// The hands' maker with every message written down.
pub struct Tap<M> {
    inner: M,
    record: Rc<RefCell<Record>>,
}

impl<M> Tap<M> {
    pub fn new(inner: M, record: Rc<RefCell<Record>>) -> Tap<M> {
        Tap { inner, record }
    }
}

pub struct TapLink<L> {
    inner: L,
    record: Rc<RefCell<Record>>,
    road: &'static str,
}

impl<L: crate::live::Waited> crate::live::Waited for TapLink<L> {
    fn waited(&self) -> Option<std::os::fd::RawFd> {
        self.inner.waited()
    }
}

impl<L: Link> Link for TapLink<L> {
    fn send(&mut self, text: &[u8]) -> io::Result<()> {
        self.record.borrow_mut().add("sent", text);
        self.inner.send(text)
    }

    fn ping(&mut self) -> io::Result<()> {
        self.inner.ping()
    }

    fn poll(&mut self, mut on: impl FnMut(&[u8])) -> io::Result<bool> {
        let (record, road) = (&self.record, self.road);
        self.inner.poll(|doc| {
            record.borrow_mut().add(road, doc);
            on(doc);
        })
    }
}

impl<M: Maker> Maker for Tap<M> {
    type Link = TapLink<M::Link>;

    fn signer(&mut self, account: &'static Account) {
        self.inner.signer(account);
    }

    fn want(&mut self, what: Want) -> bool {
        let off = self.record.borrow().wrong_limit;
        let what = match what {
            // the hands write these unsigned: the lane signs what it is given
            Want::Rest {
                post: true,
                path,
                key,
                at_ms,
                queued,
            } if off != 0 => {
                let moved = moved_limit(path.as_bytes(), off).and_then(|p| Text::new(&p));
                Want::Rest {
                    post: true,
                    path: moved.unwrap_or(path),
                    key,
                    at_ms,
                    queued,
                }
            }
            other => other,
        };
        self.inner.want(what)
    }

    fn got(&mut self) -> Option<Got<TapLink<M::Link>>> {
        let record = self.record.clone();
        let link = |inner, road| TapLink {
            inner,
            record: record.clone(),
            road,
        };
        Some(match self.inner.got()? {
            Got::Api(i, l) => Got::Api(i, link(l, "reply")),
            Got::Stream(l) => Got::Stream(link(l, "stream")),
            Got::List(list, round, body) => {
                self.record.borrow_mut().add("list", &body);
                Got::List(list, round, body)
            }
            Got::Rest {
                key,
                post,
                status,
                code,
            } => {
                let what = format!("{} {status} {code}", if post { "POST" } else { "DELETE" });
                self.record.borrow_mut().add("rest", what.as_bytes());
                Got::Rest {
                    key,
                    post,
                    status,
                    code,
                }
            }
            Got::Away {
                key,
                status,
                code,
                ms,
            } => {
                let what = format!("refused {status} {code}");
                self.record.borrow_mut().add("rest", what.as_bytes());
                Got::Away {
                    key,
                    status,
                    code,
                    ms,
                }
            }
            Got::Failed(want, away_ms) => {
                // the stream's path carries the listen key: never its text
                let what: &[u8] = match want {
                    Want::Api(_) => b"no order connection",
                    Want::Stream(_) => b"no stream",
                    Want::Get(..) => b"no list",
                    Want::Rest { .. } => b"no answer about a stop or a countdown",
                };
                self.record.borrow_mut().add("failed", what);
                Got::Failed(want, away_ms)
            }
        })
    }
}

/// The request of a limit own stop with its limit `off` past its level: over it for a long's sale, under it for a short's
/// buy, so that the order the exchange makes of it rests. `None` = not such a request.
fn moved_limit(path: &[u8], off: Px) -> Option<Vec<u8>> {
    let text = std::str::from_utf8(path).ok()?;
    if !text.contains("&type=STOP&") {
        return None;
    }
    let from = text.find("&price=")? + "&price=".len();
    let len = text.get(from..)?.find('&')?;
    let was = text.get(from..from + len)?;
    let px = fixed(was.as_bytes(), &mut 0)?;
    let px = if text.contains("positionSide=LONG") {
        px + off
    } else {
        px - off
    };
    let places = was.split('.').nth(1).map_or(0, str::len).min(8);
    let mut moved = (px / E8).to_string();
    if places > 0 {
        let frac = format!("{:08}", px % E8);
        moved.push('.');
        moved.push_str(frac.get(..places)?);
    }
    let (head, tail) = (text.get(..from)?, text.get(from + len..)?);
    Some(format!("{head}{moved}{tail}").into_bytes())
}

/// The account's word of the hands, kept for the exit paths' lot.
struct Held {
    coin: Coin,
    side: Side,
    qty: Qty,
    stamp_ms: i64,
    asked: Ns,
}

pub struct Plan {
    pub symbol: String,
    pub coin: Coin,
    pub tick: Px,
    pub step: Qty,
    /// The entry and the most out, $ x 1e8.
    pub entry: Usd,
    pub max_out: Usd,
    /// The exchange's clock minus ours, ms: told in step (ii).
    pub offset_ms: i64,
    /// What the offset may be wrong by, ns: half of its round trip.
    pub clock_error: Ns,
    /// Only open a long and leave it, for the bot's own start to close.
    pub leave: bool,
}

/// A difference: the step it was found in, and what.
type Found = (&'static str, String);

pub struct Drill<M: Maker, P: Pulse, A: Around> {
    hands: Hands<Tap<M>, P>,
    around: A,
    signer: Writer,
    record: Rc<RefCell<Record>>,
    clock: Clock,
    plan: Plan,
    say: Box<dyn FnMut(&str)>,
    fds: Vec<libc::pollfd>,
    answers: Vec<Answer>,
    alarms: Vec<Trouble>,
    /// Ids of the orders sent.
    sent: Vec<OrderId>,
    next_id: u32,
    /// The start is done: from here a fence of the hands is an alarm.
    started: bool,
    /// The account was flat at the start: what is on the coin now is the drill's to close.
    mine: bool,
    /// `--own-stop`: the drill is the own stop's step (`drill/own.rs`), and the lines of the stops that have ended.
    own: Option<OwnStop>,
    owns: Vec<OwnShot>,
    /// `--stop-unfilled`, `--spare-stop`: the drill is these exit paths (`drill/exits.rs`), and the account's words they read.
    exits: Vec<exits::Case>,
    words: Vec<Held>,
}

fn side_name(side: Side) -> &'static str {
    match side {
        Side::Long => "long",
        Side::Short => "short",
    }
}

fn dollars(usd: Usd) -> String {
    format!("{}.{:02} $", usd / E8, (usd % E8) / (E8 / 100))
}

fn number(v: &Value) -> Option<i64> {
    let t = v.as_str()?;
    let n = fixed(t.trim_start_matches('-').as_bytes(), &mut 0)?;
    Some(if t.starts_with('-') { -n } else { n })
}

impl<M, P, A> Drill<M, P, A>
where
    M: Maker,
    M::Link: crate::live::Waited,
    P: Pulse,
    A: Around,
{
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        hands: Hands<Tap<M>, P>,
        around: A,
        signer: Writer,
        record: Rc<RefCell<Record>>,
        clock: Clock,
        plan: Plan,
        say: Box<dyn FnMut(&str)>,
    ) -> Drill<M, P, A> {
        let first = hands.floor();
        Drill {
            hands,
            around,
            signer,
            record,
            clock,
            plan,
            say,
            fds: Vec::with_capacity(4),
            answers: Vec::new(),
            alarms: Vec::new(),
            sent: Vec::new(),
            next_id: first,
            started: false,
            mine: false,
            own: None,
            owns: Vec::new(),
            exits: Vec::new(),
            words: Vec::new(),
        }
    }

    pub fn ledger(&self) -> &alpha_bot_hands::ledger::Ledger {
        self.hands.ledger()
    }

    /// What the next start reads of a lot left open. A start stops at a trade newer than the last one of its state: the drill's own
    /// fill is that last one, however long it was waited for.
    pub fn left(&self, run: u64) -> State {
        State {
            risk: Default::default(),
            ledger: *self.hands.ledger(),
            run,
            written_ms: self.now() / NS_IN_MS,
            mark_ms: self.hands.mark_ms(),
        }
    }

    /// All the steps. `Err` = the first difference, after everything was cancelled and closed.
    pub fn run(&mut self) -> Result<(), String> {
        let Err((step, why)) = self.steps() else {
            return Ok(());
        };
        let line = format!("{step} DIFFERENT: {why}");
        (self.say)(&line);
        let end = if !self.mine {
            "stopped: nothing was sent".to_string()
        } else {
            match self.clean() {
                Ok(()) => "stopped: all cancelled and closed, the coin is flat".to_string(),
                Err(left) => format!("stopped: NOT FLAT, close by hand on the exchange: {left}"),
            }
        };
        (self.say)(&end);
        Err(line)
    }

    fn line(&mut self, step: &str, what: &str) -> Result<(), Found> {
        if let Some(a) = self.alarms.first() {
            return Err(("(alarm)", format!("the hands said {a:?}")));
        }
        (self.say)(&format!("{step} {what}: as written"));
        Ok(())
    }

    fn steps(&mut self) -> Result<(), Found> {
        self.account().map_err(|e| ("(i)", e))?;
        self.links()?;
        if !self.exits.is_empty() {
            self.exit_road().map_err(|e| ("(exit)", e))?;
            return self.check();
        }
        if let Some(kind) = self.own {
            self.own_road(kind).map_err(|e| ("(own)", e))?;
            return self.check();
        }
        if self.plan.leave {
            self.open(&[Side::Long]).map_err(|e| ("(leave)", e))?;
            self.check()?;
            let held = self.held(Side::Long);
            let text = format!(
                "a long of {} of {} is left open",
                amount(held),
                self.plan.symbol
            );
            return self.line("(leave)", &text);
        }
        self.rest_and_cancel().map_err(|e| ("(iii)", e))?;
        self.check()?;
        self.line(
            "(iii)",
            "a post-only 3 % away: seen in the reply and in the stream, cancelled, seen as cancelled",
        )?;
        self.crossing().map_err(|e| ("(iv)", e))?;
        self.check()?;
        self.line("(iv)", "a post-only that would trade is refused with -5022")?;
        self.open(&[Side::Long, Side::Short])
            .map_err(|e| ("(v)", e))?;
        self.check()?;
        self.line("(v)", "a long and a short of the coin at once")?;
        let what = self.stops_stand().map_err(|e| ("(ix)", e))?;
        self.line("(ix)", &what)?;
        let what = self.stop_again().map_err(|e| ("(ix-b)", e))?;
        self.check()?;
        self.line("(ix-b)", &what)?;
        let long = self.held(Side::Long);
        self.close(Side::Short, self.held(Side::Short))
            .map_err(|e| ("(v)", e))?;
        self.check()?;
        if self.held(Side::Long) != long {
            return Err(("(v)", "closing the short moved the long".into()));
        }
        self.line("(v)", "the short closed alone, the long untouched")?;
        let what = self.small().map_err(|e| ("(vi)", e))?;
        self.check()?;
        self.line("(vi)", &what)?;
        self.close(Side::Long, self.held(Side::Long))
            .map_err(|e| ("(v)", e))?;
        self.check()?;
        self.line("(v)", "the long closed alone")?;
        self.stops_gone().map_err(|e| ("(xi)", e))?;
        self.line(
            "(xi)",
            "flat: the exchange's list of conditional orders is empty",
        )?;
        let what = self.countdown().map_err(|e| ("(x)", e))?;
        self.check()?;
        self.line("(x)", &what)?;
        self.line(
            "(vii)",
            "our ledger = the exchange's lists after every step",
        )
    }

    // ---- the loop

    fn now(&self) -> Ns {
        (self.clock)()
    }

    fn pump(&mut self) {
        let tick = self.tick();
        self.hands.clock_error(self.plan.clock_error);
        self.hands.poll(tick);
        while let Some(told) = self.hands.told() {
            match told {
                Told::Answer(a) => self.answers.push(a),
                // the first pulse has not been answered yet at a start
                Told::Alarm(Trouble::Fenced) if !self.started => {}
                // another contract's leverage (a share, a coin never prepared) is not this drill's; its own is read in (i)
                Told::Alarm(Trouble::Mode(c)) if c != self.plan.coin => {}
                Told::Alarm(what) => self.alarms.push(what),
                Told::Listed { ms, on, .. } => {
                    let line = format!("the list of stops asked {ms} ms after taken, named {on}");
                    self.record.borrow_mut().add("line", line.as_bytes());
                }
                // the drill reads the positions itself; the exit paths' lot is told them as the bot's is
                Told::Position {
                    coin,
                    side,
                    qty,
                    stamp_ms,
                    asked,
                } => {
                    if !self.exits.is_empty() {
                        self.words.push(Held {
                            coin,
                            side,
                            qty,
                            stamp_ms,
                            asked,
                        });
                    }
                }
                Told::Own(s) => self.owns.push(s),
                Told::Sold(_) | Told::Dummy(_) | Told::Trigger(_) | Told::Order(_) => {}
            }
        }
        // the stop of a side held, the countdown of what rests
        self.hands.rest(tick);
    }

    /// The drill's clock only goes forward: it serves the hands' waits too.
    fn tick(&self) -> Tick {
        let at = self.now();
        Tick { at, mono: at }
    }

    /// Reads until `done` or for `ms`.
    fn until(&mut self, ms: i64, mut done: impl FnMut(&Self) -> bool) -> bool {
        let end = self.now() + ms * NS_IN_MS;
        loop {
            self.pump();
            if done(self) {
                return true;
            }
            if self.now() >= end {
                return false;
            }
            self.fds.clear();
            let fds = &mut self.fds;
            self.hands.each_link(|l| {
                if let Some(fd) = crate::live::Waited::waited(l) {
                    if fds.len() < fds.capacity() {
                        fds.push(libc::pollfd {
                            fd,
                            events: libc::POLLIN,
                            revents: 0,
                        });
                    }
                }
            });
            self.around.idle(&mut self.fds);
        }
    }

    // ---- the lists

    fn get(&mut self, path: &str) -> Result<Value, String> {
        let name = path.split('?').next().unwrap_or(path).to_string();
        let (status, body) = self.around.get(path).map_err(|e| format!("{name}: {e}"))?;
        let text = format!(
            "{} {status} {}",
            scrub(path, ""),
            String::from_utf8_lossy(&body)
        );
        self.record.borrow_mut().add("get", text.as_bytes());
        if status != 200 {
            return Err(format!(
                "{name} answered {status}: {}",
                String::from_utf8_lossy(&body)
            ));
        }
        serde_json::from_slice(&body).map_err(|e| format!("{name}: {e}"))
    }

    fn stamp(&self) -> u64 {
        u64::try_from(self.now() / NS_IN_MS).unwrap_or(0)
    }

    fn signed(&mut self, ask: fn(&Writer, u64, &mut Vec<u8>)) -> Result<Value, String> {
        let mut out = Vec::new();
        ask(&self.signer, self.stamp(), &mut out);
        let path = String::from_utf8(out).map_err(|e| e.to_string())?;
        self.get(&path)
    }

    /// A signed `GET` the wire has no writer for.
    fn signed_path(&mut self, path: &str, query: &str) -> Result<Value, String> {
        let query = format!("{query}timestamp={}", self.stamp());
        let mut signature = Vec::new();
        self.signer
            .account()
            .sign(query.as_bytes(), true, &mut signature);
        let signature = String::from_utf8(signature).map_err(|e| e.to_string())?;
        self.get(&format!("{path}?{query}&signature={signature}"))
    }

    /// The exchange's positions of the whole account: (symbol, side, coins).
    fn positions(&mut self) -> Result<Vec<(String, Side, Qty)>, String> {
        let body = self.signed(recover::positions)?;
        let held = preflight::positions(&body, self.hands.coins())?;
        Ok(held.into_iter().map(|h| (h.name, h.side, h.qty)).collect())
    }

    /// The exchange's open orders of the whole account: (symbol, our text of the order).
    fn open_orders(&mut self) -> Result<Vec<(String, String)>, String> {
        let body = self.signed(recover::open_orders)?;
        let rows = body.as_array().ok_or("open orders are not a list")?;
        let text = |row: &Value, key: &str| row[key].as_str().unwrap_or("?").to_string();
        Ok(rows
            .iter()
            .map(|r| (text(r, "symbol"), text(r, "clientOrderId")))
            .collect())
    }

    /// (best bid, best ask).
    fn book(&mut self) -> Result<(Px, Px), String> {
        let body = self.get(&format!(
            "/fapi/v1/ticker/bookTicker?symbol={}",
            self.plan.symbol
        ))?;
        let bid = number(&body["bidPrice"]).filter(|&p| p > 0);
        let ask = number(&body["askPrice"]).filter(|&p| p > 0);
        bid.zip(ask).ok_or_else(|| "the book has no price".into())
    }

    // ---- orders

    fn down(&self, px: Px) -> Px {
        px / self.plan.tick * self.plan.tick
    }

    fn up(&self, px: Px) -> Px {
        self.down(px + self.plan.tick - 1)
    }

    fn coins_for(&self, usd: Usd, px: Px) -> Qty {
        let qty = i128::from(usd) * i128::from(E8) / i128::from(px.max(1));
        let step = i128::from(self.plan.step.max(1));
        Qty::try_from(qty / step * step).unwrap_or(0)
    }

    fn held(&self, side: Side) -> Qty {
        self.hands
            .ledger()
            .holdings()
            .filter(|h| h.coin == self.plan.coin && h.side == side)
            .map(|h| h.qty)
            .sum()
    }

    fn resting(&self, id: OrderId) -> bool {
        self.hands.ledger().row(id).is_some_and(|r| r.open)
    }

    fn client(&self, id: OrderId) -> String {
        let mut out = Vec::new();
        ClientId::of(self.signer.start(), id).put(&mut out);
        String::from_utf8_lossy(&out).into_owned()
    }

    /// What has been told about order `id`.
    fn about(&self, id: OrderId) -> impl Iterator<Item = Said> + '_ {
        self.answers
            .iter()
            .filter(move |a| a.id == id)
            .map(|a| a.said)
    }

    /// The exchange's refusal of order `id`, if it has refused it.
    fn refusal(&self, id: OrderId) -> Option<String> {
        self.about(id).find_map(|said| match said {
            Said::Refused => Some("refused as post-only (-5022)".into()),
            Said::Rejected { code: 0 } => Some("our own side would not send it".into()),
            Said::Rejected { code } => Some(format!("refused with code {code}")),
            _ => None,
        })
    }

    fn send(&mut self, side: Side, kind: Kind, px: Px, qty: Qty) -> Result<OrderId, String> {
        if kind == Kind::Entry {
            let ledger = self.hands.ledger();
            let held: Usd = ledger.holdings().map(|h| h.cost).sum();
            let resting: Usd = ledger.open().map(|r| usd_of(r.px, r.qty - r.filled)).sum();
            if held + resting + usd_of(px, qty) > self.plan.max_out {
                return Err(format!(
                    "this order would put more than {} out",
                    dollars(self.plan.max_out)
                ));
            }
        }
        self.next_id += 1;
        let id = OrderId(self.next_id);
        let tick = self.tick();
        let ms = tick.at / NS_IN_MS;
        self.sent.push(id);
        self.hands.act(
            &Act::Send(Order {
                id,
                coin: self.plan.coin,
                side,
                kind,
                px,
                qty,
                sig_ms: ms,
                at_ms: ms,
            }),
            tick,
        );
        Ok(id)
    }

    fn cancel(&mut self, id: OrderId) {
        let tick = self.tick();
        self.hands.act(
            &Act::Cancel {
                id,
                coin: self.plan.coin,
                sig_ms: tick.at / NS_IN_MS,
            },
            tick,
        );
    }

    /// Does a message of `road` hold all of `words`?
    fn heard(&self, road: &str, words: &[&str]) -> bool {
        self.record
            .borrow()
            .messages
            .iter()
            .any(|m| m.road == road && words.iter().all(|w| m.text.contains(w)))
    }

    /// The order's word of `status` in a reply and in the stream.
    fn seen(&mut self, id: OrderId, status: &str) -> Result<(), String> {
        let client = self.client(id);
        let reply = [
            format!("\"clientOrderId\":\"{client}\""),
            format!("\"status\":\"{status}\""),
        ];
        let stream = [format!("\"c\":\"{client}\""), format!("\"x\":\"{status}\"")];
        let in_reply = |d: &Self| d.heard("reply", &[&reply[0], &reply[1]]);
        let in_stream = |d: &Self| d.heard("stream", &[&stream[0], &stream[1]]);
        self.until(REPLY_MS, |d| {
            (in_reply(d) && in_stream(d)) || d.refusal(id).is_some()
        });
        if let Some(why) = self.refusal(id) {
            return Err(why);
        }
        match (in_reply(self), in_stream(self)) {
            (true, true) => Ok(()),
            (false, true) => Err(format!("no {status} in the reply")),
            (true, false) => Err(format!("no {status} in the account's stream")),
            (false, false) => Err(format!("no {status} at all")),
        }
    }

    // ---- the steps

    /// (i)
    fn account(&mut self) -> Result<(), String> {
        let dual = self.signed(recover::position_side)?["dualSidePosition"].as_bool();
        if dual != Some(true) {
            return Err("the account is one-way: set hedge mode".into());
        }
        let symbol = self.plan.symbol.clone();
        let config = self.signed_path("/fapi/v1/symbolConfig", &format!("symbol={symbol}&"))?;
        let row = &config[0];
        let leverage = row["leverage"].as_i64();
        if leverage != Some(LEVERAGE) {
            return Err(format!(
                "the leverage of {symbol} is {leverage:?}, set {LEVERAGE}x"
            ));
        }
        let margin = row["marginType"].as_str().unwrap_or("?").to_string();
        if margin != "CROSSED" {
            return Err(format!("the margin of {symbol} is {margin}, set cross"));
        }
        let balance = self.signed_path("/fapi/v3/balance", "")?;
        let free = balance
            .as_array()
            .into_iter()
            .flatten()
            .find(|r| r["asset"] == "USDT")
            .and_then(|r| number(&r["availableBalance"]))
            .ok_or("no USDT balance")?;
        if free < self.plan.max_out / LEVERAGE * 2 {
            return Err(format!("only {} of USDT is free", dollars(free)));
        }
        let held = self.positions()?;
        if let Some(h) = held.first() {
            return Err(format!(
                "the account holds {} {} of {}",
                side_name(h.1),
                amount(h.2),
                h.0
            ));
        }
        if let Some(o) = self.open_orders()?.first() {
            return Err(format!("the account has an open order on {}", o.0));
        }
        if let Some(s) = self.stops()?.first() {
            return Err(format!("the account has a conditional order on {}", s.0));
        }
        self.mine = true;
        let text = format!(
            "hedge mode, {LEVERAGE}x cross, {} free, nothing held",
            dollars(free)
        );
        (self.say)(&format!("(i) {text}: as written"));
        Ok(())
    }

    /// (ii)
    fn links(&mut self) -> Result<(), Found> {
        let up = self.until(20_000, |d| d.hands.open_for_entries(d.tick()));
        let logged = self.heard("reply", &["\"id\":\"l\"", "\"status\":200"]);
        let keyed = self.heard("reply", &["\"id\":\"s\"", "\"status\":200"]);
        if !up || !logged || !keyed {
            let why = if !logged {
                "the key was not taken on an order connection (see the file for the code)"
            } else if !keyed {
                "the account's stream has no listen key"
            } else {
                "the hands do not come up (the stream, the start's lists or the guard)"
            };
            return Err(("(ii)", why.into()));
        }
        self.started = true;
        let mut roads: Vec<i64> = Vec::new();
        for k in 0..QUESTIONS {
            let id = OrderId(ASK_FROM + k);
            let (from, at) = (self.record.borrow().messages.len(), self.now());
            let tick = self.tick();
            self.hands.act(
                &Act::Ask {
                    id,
                    coin: self.plan.coin,
                    sig_ms: at / NS_IN_MS,
                },
                tick,
            );
            let word = format!("\"id\":\"q{}\"", id.0);
            let answered = |d: &Self| {
                let record = d.record.borrow();
                let new = record.messages.get(from..).unwrap_or(&[]);
                new.iter()
                    .find(|m| m.road == "reply" && m.text.contains(&word))
                    .map(|m| (m.at, m.text.contains("-2013")))
            };
            self.until(REPLY_MS, |d| answered(d).is_some());
            match answered(self) {
                Some((back, true)) => roads.push((back - at) / (NS_IN_MS / 10)),
                Some((_, false)) => {
                    return Err((
                        "(ii)",
                        "a question about no order was not answered -2013".into(),
                    ))
                }
                None => return Err(("(ii)", format!("question {k} had no reply in 5 s"))),
            }
        }
        roads.sort_unstable();
        let tenth =
            |v: Option<&i64>| v.map_or_else(String::new, |&v| format!("{}.{}", v / 10, v % 10));
        let text = format!(
            "the key taken, the stream up, clock offset {} ms, the road there and back of {QUESTIONS}: {} ms median, {} ms worst",
            self.plan.offset_ms,
            tenth(roads.get(roads.len() / 2)),
            tenth(roads.last()),
        );
        self.line("(ii)", &text)
    }

    /// (iii)
    fn rest_and_cancel(&mut self) -> Result<(), String> {
        let (bid, _) = self.book()?;
        let px = self.down(bid / 100 * 97);
        let qty = self.coins_for(self.plan.entry, px);
        let id = self.send(Side::Long, Kind::Entry, px, qty)?;
        self.seen(id, "NEW")?;
        self.cancel(id);
        self.seen(id, "CANCELED")?;
        if !self.until(REPLY_MS, |d| !d.resting(id)) {
            return Err("our ledger still shows it resting".into());
        }
        Ok(())
    }

    /// (iv)
    fn crossing(&mut self) -> Result<(), String> {
        let (_, ask) = self.book()?;
        let px = self.up(ask / 100 * 101);
        let qty = self.coins_for(self.plan.entry, px);
        let id = self.send(Side::Long, Kind::Entry, px, qty)?;
        self.until(REPLY_MS, |d| d.about(id).next().is_some());
        let first = self.about(id).next();
        match first {
            Some(Said::Refused) => Ok(()),
            Some(Said::Rejected { code }) => Err(format!("refused with code {code}, not -5022")),
            Some(said) => Err(format!("not refused: {said:?}")),
            None => Err("no answer in 5 s".into()),
        }
    }

    /// Entries at the front of the book until each side holds its dollars.
    fn open(&mut self, sides: &[Side]) -> Result<(), String> {
        let end = self.now() + FILL_MS * NS_IN_MS;
        let mut want: Vec<(Side, Qty)> = Vec::new();
        let mut refused = 0;
        loop {
            let (bid, ask) = self.book()?;
            let tick = self.plan.tick;
            let mut out: Vec<OrderId> = Vec::new();
            for &side in sides {
                // inside the spread when there is room: the first to be hit
                let px = match side {
                    Side::Long => (ask - tick).max(tick),
                    Side::Short => bid + tick,
                };
                let target = match want.iter().find(|w| w.0 == side) {
                    Some(w) => w.1,
                    None => {
                        let qty = self.coins_for(self.plan.entry, px);
                        want.push((side, qty));
                        qty
                    }
                };
                let rest = target - self.held(side);
                if usd_of(px, rest) >= LEAST_USD * E8 {
                    out.push(self.send(side, Kind::Entry, px, rest)?);
                }
            }
            if out.is_empty() {
                return Ok(());
            }
            self.until(REPRICE_MS, |d| out.iter().all(|&id| !d.resting(id)));
            for &id in &out {
                if self.resting(id) {
                    self.cancel(id);
                }
            }
            if !self.until(REPLY_MS, |d| out.iter().all(|&id| !d.resting(id))) {
                return Err("a cancel was not heard of".into());
            }
            for &id in &out {
                if let Some(code) = self.about(id).find_map(|s| match s {
                    Said::Rejected { code } => Some(code),
                    _ => None,
                }) {
                    return Err(format!("an entry was refused with code {code}"));
                }
            }
            // refused as post-only: the price moved. A pause and a new price, not at once again
            if out
                .iter()
                .any(|&id| self.about(id).any(|s| s == Said::Refused))
            {
                refused += 1;
                if refused >= POST_ONLY_TRIES {
                    return Err(format!(
                        "{refused} entries in a row were refused as post-only (-5022): the price leaves no room inside the \
                         spread, take a quieter coin"
                    ));
                }
                self.until(POST_ONLY_PAUSE_MS, |_| false);
            } else {
                refused = 0;
            }
            if self.now() >= end {
                return Err("the entries were not filled in 10 minutes: take a busier coin".into());
            }
        }
    }

    /// A close at once of `qty` of a side.
    fn close(&mut self, side: Side, qty: Qty) -> Result<(), String> {
        let before = self.held(side);
        if qty <= 0 || qty > before {
            return Err(format!("nothing to close on the {} side", side_name(side)));
        }
        let id = self.send(side, Kind::Market, 0, qty)?;
        self.until(REPLY_MS, |d| {
            d.held(side) == before - qty || d.refusal(id).is_some()
        });
        if let Some(why) = self.refusal(id) {
            return Err(format!("the close of the {} was {why}", side_name(side)));
        }
        if self.held(side) != before - qty {
            return Err(format!(
                "the close of the {} was not heard as filled",
                side_name(side)
            ));
        }
        Ok(())
    }

    /// (vi)
    fn small(&mut self) -> Result<String, String> {
        let (bid, _) = self.book()?;
        let qty = self.coins_for(SMALL_CLOSE_USD * E8, bid);
        if qty <= 0 || qty >= self.held(Side::Long) {
            return Err(
                "the coin's step is too coarse for a 4 $ piece: take a cheaper coin".into(),
            );
        }
        let worth = dollars(usd_of(bid, qty));
        self.close(Side::Long, qty)
            .map_err(|e| format!("a close of {worth}: {e}"))?;
        Ok(format!(
            "a close of {worth}, under the 5 $ of an order, is taken"
        ))
    }

    /// The exchange's conditional orders of the whole account: (symbol, side, the row as it said it).
    fn stops(&mut self) -> Result<Vec<(String, String, Value)>, String> {
        let body = self.signed(recover::open_algo_orders)?;
        let rows = body.as_array().ok_or("conditional orders are not a list")?;
        let text = |row: &Value, key: &str| row[key].as_str().unwrap_or("?").to_string();
        Ok(rows
            .iter()
            .map(|r| (text(r, "symbol"), text(r, "positionSide"), r.clone()))
            .collect())
    }

    /// (ix): each side held has its stop on the exchange, 10 % beyond what was paid.
    fn stops_stand(&mut self) -> Result<String, String> {
        let mut said = Vec::new();
        for side in [Side::Long, Side::Short] {
            let (name, symbol) = (side_name(side), self.plan.symbol.clone());
            let held = self.held(side);
            let cost: Usd = self
                .hands
                .ledger()
                .holdings()
                .filter(|h| h.side == side)
                .map(|h| h.cost)
                .sum();
            let paid = i128::from(cost) * i128::from(E8) / i128::from(held.max(1));
            let end = self.now() + REPLY_MS * NS_IN_MS;
            let row = loop {
                let want = name.to_ascii_uppercase();
                let found = self
                    .stops()?
                    .into_iter()
                    .find(|s| s.0 == symbol && s.1 == want);
                if let Some(s) = found {
                    break s.2;
                }
                if self.now() >= end {
                    return Err(format!("no stop of the {name} in the exchange's list"));
                }
                self.until(500, |_| false);
            };
            if row["orderType"].as_str() != Some("STOP_MARKET") {
                return Err(format!(
                    "the {name}'s conditional order is not a STOP_MARKET: {row}"
                ));
            }
            let trigger = number(&row["triggerPrice"])
                .ok_or_else(|| format!("the {name}'s stop has no trigger price: {row}"))?;
            let far = (i128::from(trigger) - paid) * 10_000 / paid.max(1);
            let far = i64::try_from(far).unwrap_or(0) * -side.sign();
            if !STOP_FAR.contains(&far) {
                return Err(format!("the {name}'s stop is {far} bps from what was paid"));
            }
            said.push(format!("{name} {far} bps"));
        }
        // it would take the stops with it
        let coin = self.plan.coin;
        if !self.until(REPLY_MS, |d| !d.hands.counted(coin)) {
            return Err("the hands' countdown still runs over the stops".into());
        }
        Ok(format!(
            "a STOP_MARKET closing the whole side stands on the exchange for each, no countdown runs over them: {}",
            said.join(", ")
        ))
    }

    /// (ix-b): the exchange's word on a client number it has had. The long's stop is cancelled behind the hands' back and sent
    /// again as it was; if the exchange does not take it, the hands are left to find the long bare on their list.
    fn stop_again(&mut self) -> Result<String, String> {
        let symbol = Symbol::new(self.plan.symbol.as_bytes()).ok_or("the symbol is too long")?;
        let row = self.stop_of_long()?.ok_or("no stop of the long")?;
        let old = row["clientAlgoId"]
            .as_str()
            .and_then(|t| ClientId::read_stop(t.as_bytes()))
            .ok_or_else(|| format!("the long's stop is not under a number of the bot's: {row}"))?;
        let trigger = number(&row["triggerPrice"])
            .ok_or_else(|| format!("the long's stop has no trigger price: {row}"))?;
        let mut path = Vec::new();
        recover::cancel_resting_stop(&self.signer, old, &mut path);
        let (status, body) = self.sent_signed(path, false)?;
        if status != 200 {
            return Err(format!("the cancel of the stop answered {status}: {body}"));
        }
        let from = self.now();
        let stop = recover::RestingStop {
            symbol: &symbol,
            side: Side::Long,
            trigger,
            places: alpha_bot_wire::num::decimals(self.plan.tick),
            id: old,
        };
        let mut path = Vec::new();
        recover::resting_stop(&self.signer, &stop, &mut path);
        let code_of = |body: &str| {
            let said = serde_json::from_str::<Value>(body).ok();
            said.and_then(|v| v["code"].as_i64()).unwrap_or(0)
        };
        let (mut status, body) = self.sent_signed(path, true)?;
        let mut code = code_of(&body);
        // -4509: the exchange's stops may not have heard of the position yet; asked once more
        if code == -4509 {
            self.until(100, |_| false);
            let mut path = Vec::new();
            recover::resting_stop(&self.signer, &stop, &mut path);
            let (again, body) = self.sent_signed(path, true)?;
            (status, code) = (again, code_of(&body));
        }
        // the hands read their list of the stops a minute apart
        let end = from + STOP_BACK_MS * NS_IN_MS;
        let row = loop {
            if let Some(row) = self.stop_of_long()? {
                break row;
            }
            if self.now() >= end {
                return Err(format!(
                    "the stop sent again answered {status} {code}, and no stop of the long {} s later",
                    STOP_BACK_MS / 1_000
                ));
            }
            self.until(5_000, |_| false);
        };
        if status == 200 {
            let text = "a cancelled stop's number is taken again (the exchange answered 200); the long's stop stands";
            return Ok(text.into());
        }
        let bare = (self.now() - from) / NS_IN_MS;
        // the hands tell that it was not there: expected here, and no alarm of the drill's
        self.until(2_000, |_| false);
        self.alarms.retain(|a| !matches!(a, Trouble::Unguarded(_)));
        let new = row["clientAlgoId"].as_str().unwrap_or("?");
        Ok(format!(
            "a cancelled stop's number is not taken again ({status}, code {code}); the hands put the long's stop back as {new}, \
             seen {bare} ms after the cancel"
        ))
    }

    /// The long's stop of the drill's coin, as the exchange's list of that coin has it.
    fn stop_of_long(&mut self) -> Result<Option<Value>, String> {
        let symbol = Symbol::new(self.plan.symbol.as_bytes()).ok_or("the symbol is too long")?;
        let mut out = Vec::new();
        recover::open_algo_orders_of(&self.signer, &symbol, self.stamp(), &mut out);
        let path = String::from_utf8(out).map_err(|e| e.to_string())?;
        let body = self.get(&path)?;
        let rows = body.as_array().ok_or("conditional orders are not a list")?;
        let long = |r: &&Value| {
            r["symbol"].as_str() == Some(self.plan.symbol.as_str())
                && r["positionSide"].as_str() == Some("LONG")
        };
        Ok(rows.iter().find(long).cloned())
    }

    /// A `POST` or a `DELETE` of the drill's own, stamped and signed now: the status and the body, both kept in the record.
    fn sent_signed(&mut self, mut path: Vec<u8>, post: bool) -> Result<(u16, String), String> {
        recover::stamp(self.signer.account(), self.stamp(), &mut path);
        let path = String::from_utf8(path).map_err(|e| e.to_string())?;
        let (name, got) = if post {
            ("post", self.around.post(&path))
        } else {
            ("delete", self.around.delete(&path))
        };
        let (status, body) = got.map_err(|e| format!("{name}: {e}"))?;
        let body = String::from_utf8_lossy(&body).into_owned();
        let text = format!("{} {status} {body}", scrub(&path, ""));
        self.record.borrow_mut().add(name, text.as_bytes());
        Ok((status, body))
    }

    /// (x): a countdown is let run out with nothing held: it takes the stops of a coin too (seen on 1 January 2027). The hands set one of 120 s on a coin with a resting order; the drill sets
    /// a short one in its place, which nobody renews for 30 s.
    fn countdown(&mut self) -> Result<String, String> {
        let (bid, _) = self.book()?;
        let px = self.down(bid / 100 * 97);
        let qty = self.coins_for(self.plan.entry, px);
        let id = self.send(Side::Long, Kind::Entry, px, qty)?;
        self.seen(id, "NEW")?;
        // the hands' own setting has gone out by now
        self.until(1_000, |_| false);
        let symbol = Symbol::new(self.plan.symbol.as_bytes()).ok_or("the symbol is too long")?;
        let mut path = Vec::new();
        recover::countdown(&self.signer, &symbol, SHORT_MS, &mut path);
        recover::stamp(self.signer.account(), self.stamp(), &mut path);
        let path = String::from_utf8(path).map_err(|e| e.to_string())?;
        let (status, body) = self
            .around
            .post(&path)
            .map_err(|e| format!("countdown: {e}"))?;
        if status != 200 {
            return Err(format!(
                "countdownCancelAll answered {status}: {}",
                String::from_utf8_lossy(&body)
            ));
        }
        let wait = i64::try_from(SHORT_MS).unwrap_or(0) + REPLY_MS;
        if !self.until(wait, |d| !d.resting(id)) {
            return Err("the countdown ran out and the order still rests".into());
        }
        Ok(format!(
            "a countdownCancelAll of {} s ran out with nothing held: the resting order is cancelled",
            SHORT_MS / 1_000
        ))
    }

    /// (xi): a flat side's stop is cancelled.
    fn stops_gone(&mut self) -> Result<(), String> {
        let end = self.now() + REPLY_MS * NS_IN_MS;
        loop {
            let left = self.stops()?;
            let Some(first) = left.first() else {
                return Ok(());
            };
            if self.now() >= end {
                return Err(format!(
                    "flat, and a stop of {} {} is left",
                    first.1, first.0
                ));
            }
            self.until(500, |_| false);
        }
    }

    /// (vii): the ledger beside the exchange's lists. Nothing rests at this point.
    fn check(&mut self) -> Result<(), Found> {
        // the second road's word of the same fills
        self.until(1_000, |_| false);
        let theirs = self.positions().map_err(|e| ("(vii)", e))?;
        let orders = self.open_orders().map_err(|e| ("(vii)", e))?;
        let mut theirs: Vec<(String, Side, Qty)> = theirs;
        let mut ours: Vec<(String, Side, Qty)> = [Side::Long, Side::Short]
            .into_iter()
            .map(|side| (self.plan.symbol.clone(), side, self.held(side)))
            .filter(|h| h.2 != 0)
            .collect();
        let key = |h: &(String, Side, Qty)| (h.0.clone(), h.1.sign());
        theirs.sort_by_key(key);
        ours.sort_by_key(key);
        if ours != theirs {
            return Err((
                "(vii)",
                format!(
                    "our ledger holds {}, the exchange {}",
                    told(&ours),
                    told(&theirs)
                ),
            ));
        }
        let resting = self.hands.ledger().open().count();
        if resting != 0 || !orders.is_empty() {
            return Err((
                "(vii)",
                format!(
                    "our ledger has {resting} orders resting, the exchange {}",
                    orders.len()
                ),
            ));
        }
        if let Some(a) = self.alarms.first() {
            return Err(("(alarm)", format!("the hands said {a:?}")));
        }
        Ok(())
    }

    /// Cancels what rests and closes what the exchange says is held of the coin. `Err` = what is left.
    fn clean(&mut self) -> Result<(), String> {
        let mut left = String::new();
        for _ in 0..3 {
            for id in self.sent.clone() {
                if self.resting(id) {
                    self.cancel(id);
                }
            }
            self.until(2_000, |_| false);
            let held = self.positions().unwrap_or_else(|_| {
                // no list: our own count
                [Side::Long, Side::Short]
                    .into_iter()
                    .map(|s| (self.plan.symbol.clone(), s, self.held(s)))
                    .collect()
            });
            for (symbol, side, qty) in held {
                if symbol == self.plan.symbol && qty > 0 {
                    // a close that could not be sent is told by the lists below
                    drop(self.send(side, Kind::Market, 0, qty));
                }
            }
            self.until(2_000, |_| false);
            let held = self.positions()?;
            let orders = self.open_orders()?;
            let ours: Vec<_> = held
                .into_iter()
                .filter(|h| h.0 == self.plan.symbol)
                .collect();
            let resting = orders.iter().filter(|o| o.0 == self.plan.symbol).count();
            if ours.is_empty() && resting == 0 {
                return Ok(());
            }
            left = format!(
                "held {}, {resting} orders resting on {}",
                told(&ours),
                self.plan.symbol
            );
        }
        Err(left)
    }
}

fn amount(qty: Qty) -> String {
    format!("{}.{:08}", qty / E8, qty % E8)
}

fn told(held: &[(String, Side, Qty)]) -> String {
    if held.is_empty() {
        return "nothing".into();
    }
    held.iter()
        .map(|h| format!("{} {} {}", side_name(h.1), amount(h.2), h.0))
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_and_signatures_are_not_written() {
        let sent = r#"{"id":"l","method":"session.logon","params":{"apiKey":"KEYKEY","signature":"abc","timestamp":1}}"#;
        let text = scrub(sent, "KEYKEY");
        assert!(
            !text.contains("KEYKEY") && !text.contains("abc") && text.contains("session.logon")
        );
        assert!(!scrub(r#"{"result":{"listenKey":"SECRET"}}"#, "").contains("SECRET"));
        let path = scrub("/fapi/v1/openOrders?timestamp=1&signature=abc%3D", "");
        assert_eq!(path, "/fapi/v1/openOrders?timestamp=1&signature=***");
    }
}
