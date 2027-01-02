//! TK-1129: the verifier's tapes against the hands, in made time, each with what must hold.

#[path = "../../wire/tests/made_key/mod.rs"]
mod made_key;

use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::io;
use std::rc::Rc;

use alpha_bot::bars::Colour;
use alpha_bot::coin::Rules;
use alpha_bot::exits::{Ids, Lot, Plan};
use alpha_bot::size::stop_share;
use alpha_bot::types::{
    Act, Alarm, Coin, Kind, Note, Ns, Order, OrderId, Out, OwnStop, Print, Px, Said, Side, E8,
    NS_IN_MS,
};
use alpha_bot_hands::dummy::{Moment, Shot};
use alpha_bot_hands::lane;
use alpha_bot_hands::ledger::{Holding, Ledger};
use alpha_bot_hands::link::{Got, Link, Maker, Want};
use alpha_bot_hands::pulse::{self, Beat, Pulse, Reply};
use alpha_bot_hands::start::Difference;
use alpha_bot_hands::state::{self, State};
use alpha_bot_hands::trigger::{self, Fall, TrigShot};
use alpha_bot_hands::{Hands, Tick, Told, Trouble};
use alpha_bot_wire::recover::List;
use alpha_bot_wire::{Account, Coins, Contract, Heard, Hearer, Symbol};

// a part of this file in a file of its own (`autotests = false` in Cargo.toml: it is no test program by itself)
mod faulted;

const T0: i64 = 1_798_000_000_000;
const RUN: u64 = 7;

#[derive(Default)]
struct ConnS {
    seat: usize,
    cut: bool,
    /// The far end says nothing (requests are taken by the kernel).
    mute: bool,
    ponged: bool,
    inbox: VecDeque<String>,
}

/// (client id, coin, long)
type Algos = Vec<(String, String, bool)>;

struct World {
    now: Ns,
    conns: Vec<ConnS>,
    streams: Vec<ConnS>,
    /// (when, connection, text)
    sent: Vec<(Ns, usize, String)>,
    asked: Vec<(Ns, String)>,
    /// The real maker is three threads, for connections, for lists and for what rests, each one job at a time.
    queue: [VecDeque<(Ns, Want)>; 3],
    free_at: [Ns; 3],
    /// The time one request of what rests takes; 0 = it shares the lists' thread and time, as the older tapes have it.
    rest_ms: i64,
    net: bool,
    rest_ok: bool,
    get_ms: i64,
    /// Open orders, trades, positions, commissions.
    lists: [String; 6],
    /// `Retry-After` of a list that fails, ms.
    retry_ms: i64,
    key: &'static str,
    keys: usize,
    beats: Vec<Ns>,
    /// The coins the last pulse named.
    named: Vec<Vec<u8>>,
    key_fails: bool,
    /// The codes the next first requests of an order connection are refused with.
    refuse: VecDeque<i32>,
    replies: VecDeque<Reply>,
    guarded: bool,
    /// The safety program: 0 answers, 1 is not there, 2 takes pulses and says nothing.
    guard: u8,
    /// The made exchange keeps the resting stops: (client id, coin, long); its list of them is what it keeps.
    exchange: bool,
    algos: Algos,
    /// The own stops it keeps, by client id.
    owns: Vec<String>,
    /// A number it has had is not taken again; those it has had.
    once: bool,
    had: Vec<String>,
    /// Its list of the stops shows what stood this long ago.
    lag_ms: i64,
    past: Vec<(Ns, Algos)>,
    /// An answer given instead of doing the request, by (post, path).
    script: Option<Script>,
    /// Every request of what rests: (ms, post, path).
    rest: Vec<(i64, bool, String)>,
}
type Script = Box<dyn FnMut(bool, &str) -> Option<(u16, i64)>>;

impl World {
    /// The exchange's rules of a resting stop and its cancels.
    fn serve(&mut self, post: bool, path: &str) -> (u16, i64) {
        let (name, query) = path.split_once('?').unwrap_or((path, ""));
        let p = |k: &str| {
            let mut words = query.split('&').filter_map(|w| w.split_once('='));
            words.find(|w| w.0 == k).map_or("", |w| w.1).to_string()
        };
        match (name, post) {
            // an own stop of the bot's has a quantity and closes nothing whole
            ("/fapi/v1/algoOrder", true) if p("clientAlgoId").starts_with('r') => {
                self.owns.push(p("clientAlgoId"));
            }
            ("/fapi/v1/algoOrder", false) if p("clientAlgoId").starts_with('r') => {
                let (id, before) = (p("clientAlgoId"), self.owns.len());
                let listed = self.algos.len();
                self.owns.retain(|o| *o != id);
                self.algos.retain(|a| a.0 != id);
                if self.owns.len() == before && self.algos.len() == listed {
                    return (400, -2011);
                }
            }
            ("/fapi/v1/algoOrder", true) => {
                let (id, coin, long) =
                    (p("clientAlgoId"), p("symbol"), p("positionSide") == "LONG");
                if self.algos.iter().any(|a| a.0 == id) || (self.once && self.had.contains(&id)) {
                    return (400, -4116);
                }
                if self.algos.iter().any(|a| a.1 == coin && a.2 == long) {
                    return (400, -4130);
                }
                self.had.push(id.clone());
                self.algos.push((id, coin, long));
            }
            ("/fapi/v1/algoOrder", false) => {
                let (id, before) = (p("clientAlgoId"), self.algos.len());
                self.algos.retain(|a| a.0 != id);
                if self.algos.len() == before {
                    return (400, -2011);
                }
            }
            ("/fapi/v1/algoOpenOrders", false) => {
                let coin = p("symbol");
                self.algos.retain(|a| a.1 != coin);
            }
            _ => {}
        }
        (200, 0)
    }

    fn stands(&self, coin: &str, long: bool) -> bool {
        self.algos.iter().any(|a| a.1 == coin && a.2 == long)
    }

    fn algo_list(&self, coin: Option<&str>) -> String {
        let old = self.past.iter().rev();
        let old = old.skip_while(|p| p.0 > self.now - self.lag_ms * NS_IN_MS);
        let then = match (self.lag_ms, old.map(|p| &p.1).next()) {
            (0, _) => &self.algos,
            (_, Some(then)) => then,
            // before the first change: as it began
            (_, None) => self.past.first().map_or(&self.algos, |p| &p.1),
        };
        let rows: Vec<String> = then
            .iter()
            .filter(|a| coin.is_none_or(|c| a.1 == c))
            .map(|a| {
                let side = if a.2 { "LONG" } else { "SHORT" };
                format!(r#"{{"symbol":"{}","clientAlgoId":"{}","positionSide":"{side}","closePosition":true,"orderType":"STOP_MARKET","algoStatus":"NEW"}}"#, a.1, a.0)
            })
            .collect();
        format!("[{}]", rows.join(","))
    }
}
type W = Rc<RefCell<World>>;

fn world(of: usize) -> W {
    Rc::new(RefCell::new(World {
        now: T0 * NS_IN_MS,
        conns: Vec::new(),
        streams: Vec::new(),
        sent: Vec::new(),
        asked: Vec::new(),
        queue: [VecDeque::new(), VecDeque::new(), VecDeque::new()],
        free_at: [0, 0, 0],
        rest_ms: 0,
        net: true,
        rest_ok: true,
        get_ms: 10,
        lists: std::array::from_fn(|i| {
            let mode = |n| {
                format!(
                    r#"{{"symbol":"{}","marginType":"CROSSED","leverage":10}}"#,
                    vsym(n)
                )
            };
            let all: Vec<String> = (0..of).map(mode).collect();
            if i == 5 {
                format!("[{}]", all.join(","))
            } else {
                "[]".into()
            }
        }),
        retry_ms: 0,
        named: Vec::new(),
        key_fails: false,
        refuse: VecDeque::new(),
        key: "KEYONE",
        keys: 0,
        beats: Vec::new(),
        replies: VecDeque::new(),
        guarded: false,
        guard: 0,
        exchange: false,
        algos: Vec::new(),
        owns: Vec::new(),
        once: false,
        had: Vec::new(),
        lag_ms: 0,
        past: Vec::new(),
        script: None,
        rest: Vec::new(),
    }))
}

struct FakeLink {
    w: W,
    i: usize,
    stream: bool,
}
impl Link for FakeLink {
    fn send(&mut self, text: &[u8]) -> io::Result<()> {
        let mut w = self.w.borrow_mut();
        if w.conns[self.i].cut {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        let text = String::from_utf8(text.to_vec()).unwrap();
        let now = w.now;
        let mute = w.conns[self.i].mute;
        // an order connection's first request: a session's logon, or the signed question of a key that takes none
        if text.starts_with(r#"{"id":"l","#) && !mute {
            let doc = match w.refuse.pop_front() {
                Some(code) => error("l", 401, code),
                None => r#"{"id":"l","status":200,"result":{}}"#.into(),
            };
            w.conns[self.i].inbox.push_back(doc);
        }
        if text.contains("userDataStream.start") {
            w.keys += 1;
            if !mute {
                let doc = format!(
                    r#"{{"id":"s","status":200,"result":{{"listenKey":"{}"}}}}"#,
                    w.key
                );
                let doc = if w.key_fails {
                    error("s", 400, -1000)
                } else {
                    doc
                };
                w.conns[self.i].inbox.push_back(doc);
            }
        }
        if text.contains("v2/account.position") && !mute {
            let id = text.split('"').nth(3).unwrap_or("");
            let doc = ok(id, w.lists[2].clone());
            w.conns[self.i].inbox.push_back(doc);
        }
        w.sent.push((now, self.i, text));
        Ok(())
    }
    fn ping(&mut self) -> io::Result<()> {
        let mut w = self.w.borrow_mut();
        let list = if self.stream {
            &mut w.streams
        } else {
            &mut w.conns
        };
        let c = &mut list[self.i];
        if c.cut {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        c.ponged |= !c.mute;
        Ok(())
    }
    fn poll(&mut self, mut on: impl FnMut(&[u8])) -> io::Result<bool> {
        let docs: Vec<String> = {
            let mut w = self.w.borrow_mut();
            let list = if self.stream {
                &mut w.streams
            } else {
                &mut w.conns
            };
            let c = &mut list[self.i];
            if c.cut {
                return Err(io::ErrorKind::ConnectionReset.into());
            }
            if std::mem::take(&mut c.ponged) && c.inbox.is_empty() {
                return Ok(true);
            }
            c.inbox.drain(..).collect()
        };
        for d in &docs {
            on(d.as_bytes());
        }
        Ok(!docs.is_empty())
    }
}

struct FakeMaker(W);
impl Maker for FakeMaker {
    type Link = FakeLink;
    fn signer(&mut self, _: &'static Account) {}
    fn want(&mut self, what: Want) -> bool {
        let mut w = self.0.borrow_mut();
        let list = match what {
            Want::Rest { .. } if w.rest_ms > 0 && !lane::apart(&what) => 2,
            Want::Get(..) | Want::Rest { .. } => 1,
            _ => 0,
        };
        if w.queue[list].len() >= 64 {
            return false;
        }
        // the real one gives a list up after 2 s
        let ms = match list {
            1 => w.get_ms.min(2_000),
            2 => w.rest_ms,
            _ => 20,
        };
        let due = w.free_at[list].max(w.now) + ms * NS_IN_MS;
        w.free_at[list] = due;
        let now = w.now;
        w.asked.push((now, format!("{what:?}")));
        w.queue[list].push_back((due, what));
        true
    }
    fn got(&mut self) -> Option<Got<FakeLink>> {
        let mut w = self.0.borrow_mut();
        let now = w.now;
        let list = (0..3).find(|&i| w.queue[i].front().is_some_and(|j| j.0 <= now))?;
        let (_, want) = w.queue[list].pop_front()?;
        Some(match want {
            Want::Api(i) if w.net => {
                w.conns.push(ConnS {
                    seat: i,
                    ..Default::default()
                });
                let i2 = w.conns.len() - 1;
                Got::Api(
                    i,
                    FakeLink {
                        w: self.0.clone(),
                        i: i2,
                        stream: false,
                    },
                )
            }
            Want::Stream(_) if w.net => {
                w.streams.push(ConnS::default());
                let i2 = w.streams.len() - 1;
                Got::Stream(FakeLink {
                    w: self.0.clone(),
                    i: i2,
                    stream: true,
                })
            }
            Want::Get(kind, path, round) if w.rest_ok && w.get_ms <= 2_000 => {
                let at = match kind {
                    List::OpenOrders => 0,
                    List::Trades => 1,
                    List::Positions => 2,
                    List::Commissions => 3,
                    List::OpenAlgo => 4,
                    List::SymbolConfig => 5,
                };
                let body = if at == 4 && w.exchange {
                    // one symbol's list names only its own
                    let asked = String::from_utf8(path.as_bytes().to_vec()).unwrap();
                    w.algo_list(
                        asked
                            .split("symbol=")
                            .nth(1)
                            .and_then(|s| s.split('&').next()),
                    )
                } else {
                    w.lists[at].clone()
                };
                Got::List(kind, round, body.into_bytes())
            }
            Want::Rest {
                post,
                path,
                key,
                at_ms,
                queued,
            } if w.rest_ok && w.exchange && path.as_bytes() != b"/fapi/v1/time" => {
                let text = String::from_utf8(path.as_bytes().to_vec()).unwrap();
                w.rest.push((now / NS_IN_MS - T0, post, text.clone()));
                let mut script = w.script.take();
                let said = script.as_mut().and_then(|f| f(post, &text));
                w.script = script;
                let (status, code) = said.unwrap_or_else(|| w.serve(post, &text));
                // what the live hands make of a close's 429, and of no reply (`real.rs`, `rest_call`)
                let close = text.starts_with("/fapi/v1/order?");
                if close && status == 429 {
                    Got::Away {
                        key,
                        status,
                        code: alpha_bot_hands::link::NOT_SENT,
                        ms: 5_000,
                    }
                } else if close && status == 0 && code != alpha_bot_hands::link::NOT_SENT {
                    let want = Want::Rest {
                        post,
                        path,
                        key,
                        at_ms,
                        queued,
                    };
                    Got::Failed(want, 0)
                } else {
                    Got::Rest {
                        key,
                        post,
                        status,
                        code,
                    }
                }
            }
            Want::Rest {
                post, path, key, ..
            } if w.rest_ok => Got::Rest {
                key,
                post,
                status: 200,
                // the exchange's time is what the one unsigned question asks
                code: if path.as_bytes() == b"/fapi/v1/time" {
                    now / NS_IN_MS
                } else {
                    0
                },
            },
            other => Got::Failed(other, w.retry_ms),
        })
    }
}

struct FakePulse(W);
impl Pulse for FakePulse {
    fn guarded(&self) -> bool {
        self.0.borrow().guarded
    }
    fn beat(&mut self, beat: &[u8]) -> Beat {
        let mut w = self.0.borrow_mut();
        if let Some(said) = pulse::read(beat) {
            w.named = said.names().map(<[u8]>::to_vec).collect();
        }
        if w.guard == 1 {
            return Beat::Gone;
        }
        let now = w.now;
        w.beats.push(now);
        if w.guard == 0 {
            w.replies.push_back(Reply::Well);
        }
        Beat::Sent
    }
    fn reply(&mut self) -> Option<Reply> {
        self.0.borrow_mut().replies.pop_front()
    }
}

/// The names of the made exchange's contracts: the two of the tapes, then as many as the faulted runs ask for.
fn vsym(i: usize) -> String {
    match i {
        0 => "BTCUSDT".into(),
        1 => "ADAUSDT".into(),
        i => format!("C{i}USDT"),
    }
}
fn coins(of: usize) -> Coins {
    let c = |name: &[u8]| Contract {
        symbol: Symbol::new(name).unwrap(),
        tick: 1_000_000,
        step: 100_000,
    };
    Coins::new((0..of).map(|i| c(vsym(i).as_bytes())).collect())
}
struct H {
    w: W,
    hands: Hands<FakeMaker, FakePulse>,
    /// What the bot takes for the time, less the true one.
    skew: Ns,
    /// The uncertainty the clock's syncer says, each turn; `None` = it says nothing.
    clock: Option<Ns>,
    told: Vec<(i64, Told)>,
}
impl H {
    fn new(saved: Option<State>, guarded: bool) -> H {
        H::of(2, saved, guarded)
    }
    /// With `of` contracts.
    fn of(of: usize, saved: Option<State>, guarded: bool) -> H {
        let w = world(of);
        w.borrow_mut().guarded = guarded;
        let hands = Hands::new(
            RUN,
            made_key::account(),
            coins(of),
            FakeMaker(w.clone()),
            FakePulse(w.clone()),
            saved,
        );
        H {
            w,
            hands,
            skew: 0,
            clock: Some(NS_IN_MS),
            told: Vec::new(),
        }
    }
    fn ms(&self) -> i64 {
        self.w.borrow().now / NS_IN_MS - T0
    }
    fn at(&self) -> Ns {
        self.w.borrow().now + self.skew
    }
    /// The two clocks: a skewed wall clock leaves the monotonic one alone.
    fn tick(&self) -> Tick {
        Tick {
            at: self.at(),
            mono: self.w.borrow().now,
        }
    }
    /// A long quiet stretch, in turns of 10 ms.
    fn skip(&mut self, ms: i64) {
        for _ in 0..ms / 10 {
            self.w.borrow_mut().now += 10 * NS_IN_MS;
            self.turn();
        }
    }
    fn open(&self) -> bool {
        self.hands.open_for_entries(self.tick())
    }
    fn held(&self) -> Vec<i64> {
        self.hands.ledger().holdings().map(|x| x.qty / E8).collect()
    }
    /// The account's words told: (ms, coins, when asked).
    fn words(&self) -> Vec<(i64, i64, Ns)> {
        self.told
            .iter()
            .filter_map(|(ms, t)| match t {
                Told::Position { qty, asked, .. } => Some((*ms, qty / E8, *asked)),
                _ => None,
            })
            .collect()
    }
    fn named(&self, coin: &str) -> bool {
        self.w.borrow().named.iter().any(|n| n == coin.as_bytes())
    }
    fn turn(&mut self) {
        {
            let mut w = self.w.borrow_mut();
            if w.past.last().is_none_or(|p| p.1 != w.algos) {
                let (now, algos) = (w.now, w.algos.clone());
                w.past.push((now, algos));
            }
        }
        let at = self.tick();
        if let Some(error) = self.clock {
            self.hands.clock_error(error);
        }
        self.hands.poll(at);
        // the tapes of what rests take the loop's last step too
        if self.w.borrow().exchange {
            self.hands.rest(at);
        }
        let ms = self.ms();
        while let Some(t) = self.hands.told() {
            self.told.push((ms, t));
        }
    }
    fn step(&mut self, ms: i64) {
        for _ in 0..ms {
            self.w.borrow_mut().now += NS_IN_MS;
            self.turn();
        }
    }
    /// Logged on, the stream up, the lists flat; then the log is emptied.
    fn start(saved: Option<State>, guarded: bool) -> H {
        let mut h = H::new(saved, guarded);
        h.step(200);
        h
    }
    fn calm(&mut self) {
        self.told.clear();
        let mut w = self.w.borrow_mut();
        w.sent.clear();
        w.asked.clear();
        w.beats.clear();
    }
    fn act(&mut self, a: &Act) {
        let at = self.tick();
        self.hands.act(a, at);
        let ms = self.ms();
        while let Some(t) = self.hands.told() {
            self.told.push((ms, t));
        }
    }
    /// A document on the connection now in this seat.
    fn api(&self, seat: usize, doc: String) {
        let mut w = self.w.borrow_mut();
        let c = w.conns.iter_mut().rev().find(|c| c.seat == seat).unwrap();
        c.inbox.push_back(doc);
    }
    fn conn(&self, seat: usize, f: impl FnOnce(&mut ConnS)) {
        let mut w = self.w.borrow_mut();
        f(w.conns.iter_mut().rev().find(|c| c.seat == seat).unwrap());
    }
    fn stream(&self, doc: String) {
        self.w
            .borrow_mut()
            .streams
            .last_mut()
            .unwrap()
            .inbox
            .push_back(doc);
    }
    fn sent(&self, from: usize) -> Vec<String> {
        let w = self.w.borrow();
        w.sent
            .iter()
            .skip(from)
            .map(|(at, c, t)| {
                let id = t.split('"').nth(3).unwrap_or("");
                format!("{}ms c{} {}", at / NS_IN_MS - T0, w.conns[*c].seat, id)
            })
            .collect()
    }
    fn n_sent(&self) -> usize {
        self.w.borrow().sent.len()
    }
    fn answers(&self) -> Vec<(i64, u32, Said)> {
        self.told
            .iter()
            .filter_map(|(ms, t)| match t {
                Told::Answer(a) => Some((*ms, a.id.0, a.said)),
                _ => None,
            })
            .collect()
    }
    fn alarms(&self) -> Vec<(i64, Trouble)> {
        self.told
            .iter()
            .filter_map(|(ms, t)| match t {
                Told::Alarm(a) => Some((*ms, *a)),
                _ => None,
            })
            .collect()
    }
}

fn order(id: u32, kind: Kind, qty: i64) -> Act {
    Act::Send(Order {
        id: OrderId(id),
        coin: Coin(0),
        side: Side::Long,
        kind,
        px: if kind == Kind::Market { 0 } else { 100 * E8 },
        qty: qty * E8,
        sig_ms: T0,
        at_ms: T0,
    })
}
fn text(run: u64, n: u32) -> String {
    format!("r{run}-{n}")
}
/// The order as a reply writes it.
fn result(client: &str, status: &str, qty: i64, filled: i64, ms: i64) -> String {
    let n: u64 = client.rsplit('-').next().unwrap().parse().unwrap();
    format!(
        r#"{{"orderId":{},"symbol":"BTCUSDT","status":"{status}","clientOrderId":"{client}","avgPrice":"100.0","origQty":"{qty}","executedQty":"{filled}","timeInForce":"GTX","updateTime":{}}}"#,
        9_000 + n,
        T0 + ms
    )
}
fn ok(id: &str, body: String) -> String {
    format!(r#"{{"id":"{id}","status":200,"result":{body}}}"#)
}
fn error(id: &str, status: u32, code: i32) -> String {
    format!(r#"{{"id":"{id}","status":{status},"error":{{"code":{code},"msg":"made"}}}}"#)
}
/// The stream's event.
fn event(client: &str, exec: &str, status: &str, q: [i64; 3], trade: u64, ms: i64) -> String {
    let n: u64 = client.rsplit('-').next().unwrap().parse().unwrap();
    let [qty, last, cum] = q;
    let t = T0 + ms;
    format!(
        r#"{{"e":"ORDER_TRADE_UPDATE","E":{t},"T":{t},"o":{{"s":"BTCUSDT","c":"{client}","S":"BUY","f":"GTX","q":"{qty}","p":"100","x":"{exec}","X":"{status}","i":{},"l":"{last}","z":"{cum}","L":"100","T":{t},"t":{trade},"m":true}}}}"#,
        9_000 + n
    )
}

fn lot(floor: u32) -> (Lot, Ids, Out) {
    let plan = Plan {
        coin: Coin(0),
        side: Side::Long,
        px: 100 * E8,
        qty: 3 * E8,
        stop: stop_share(105 * E8, 99 * E8),
        rules: Rules::new(1_000_000, 100_000, 5 * E8, true, false, Some(1_000_000)),
        takes: true,
        sig_ms: T0 + 200,
    };
    let (mut ids, mut out) = (Ids(floor), Out::default());
    let lot = Lot::send(plan, Colour::new(Side::Long, i64::MAX), &mut ids, &mut out);
    (lot, ids, out)
}

/// The core's lot on the hands: answers to the lot, its acts out, its clock. Answers no lot holds are printed by the caller.
struct Ride {
    h: H,
    lot: Lot,
    ids: Ids,
    out: Out,
    at: usize,
    done_at: Option<i64>,
    /// The core's alarms.
    alarms: Vec<Alarm>,
}
impl Ride {
    fn new(mut h: H) -> Ride {
        h.calm();
        let (lot, ids, out) = lot(h.hands.floor());
        let mut r = Ride {
            h,
            lot,
            ids,
            out,
            at: 0,
            done_at: None,
            alarms: Vec::new(),
        };
        r.acts();
        r
    }
    fn acts(&mut self) {
        let acts: Vec<Act> = self.out.acts().copied().collect();
        self.alarms.extend(self.out.notes().filter_map(|n| match n {
            Note::Alarm { what, .. } => Some(*what),
            _ => None,
        }));
        self.out.clear();
        for a in &acts {
            self.h.act(a);
        }
    }
    fn step(&mut self, ms: i64) {
        for _ in 0..ms {
            self.h.step(1);
            let at = self.h.at();
            while let Some((_, t)) = self.h.told.get(self.at).copied() {
                self.at += 1;
                // the main loop frees a done lot: later news are strangers
                let free = self.done_at.is_some();
                match t {
                    Told::Answer(a) if !free => {
                        self.lot.on_answer(&a, at, &mut self.ids, &mut self.out);
                    }
                    Told::Position {
                        side: Side::Long,
                        qty,
                        stamp_ms,
                        asked,
                        ..
                    } if !free => {
                        self.lot.on_position(
                            qty,
                            stamp_ms,
                            asked,
                            at,
                            &mut self.ids,
                            &mut self.out,
                        );
                    }
                    _ => {}
                }
                self.acts();
            }
            for _ in 0..16 {
                if self.done_at.is_some() || self.lot.deadline().is_none_or(|d| d > at) {
                    break;
                }
                self.lot.on_clock(at, &mut self.ids, &mut self.out);
                self.acts();
            }
            if self.done_at.is_none() && self.lot.done() {
                self.done_at = Some(self.h.ms());
            }
        }
    }
}

/// 2a. The entry sits in a stalled TCP connection; the exchange says -2013 meanwhile. It carries a window of 100 ms, so it can no
/// longer arrive later than that; and no «unknown» from a question written before window and margin reaches the core.
#[test]
fn a_late_entry() {
    let mut r = Ride::new(H::start(None, false));
    let id = r.lot.entry_id().0;
    let body = r.h.w.borrow().sent[0].2.clone();
    assert!(body.contains(r#""recvWindow":100,"#), "{body}");
    r.h.conn(0, |c| c.mute = true);
    let mut answered = 0;
    for _ in 0..9_000 {
        r.step(1);
        let asked: Vec<(Ns, String)> = r.h.w.borrow().sent[answered..]
            .iter()
            .map(|s| (s.0, s.2.clone()))
            .collect();
        for (at, t) in asked {
            if r.h.w.borrow().now < at + 8 * NS_IN_MS {
                break;
            }
            answered += 1;
            if t.split('"').nth(3) == Some(&format!("q{id}")) {
                r.h.api(1, error(&format!("q{id}"), 400, -2013));
            }
        }
    }
    let heard = r.h.answers();
    let first = heard.iter().find(|a| a.2 == Said::Unknown).map(|a| a.0);
    assert!(first.is_some_and(|ms| ms >= 200 + 1_000), "{heard:?}");
    assert!(
        r.done_at.is_some_and(|ms| ms >= 200 + 4_000),
        "{:?} {heard:?} {:?}",
        r.done_at,
        r.h.sent(0)
    );
    assert!(r.h.held().is_empty());
}

/// 2b. The hands' own early question, answered 510 ms late, is not one of the core's «two questions».
#[test]
fn whose_question() {
    let mut r = Ride::new(H::start(None, false));
    let id = r.lot.entry_id().0;
    r.h.conn(0, |c| c.mute = true);
    let mut answered = 0;
    for _ in 0..5_000 {
        r.step(1);
        let sent: Vec<(Ns, String)> = r.h.w.borrow().sent[answered..]
            .iter()
            .map(|s| (s.0, s.2.clone()))
            .collect();
        for (at, t) in sent {
            if r.h.w.borrow().now < at + 510 * NS_IN_MS {
                break;
            }
            answered += 1;
            if t.starts_with(&format!(r#"{{"id":"q{id}""#)) {
                r.h.api(1, error(&format!("q{id}"), 400, -2013));
            }
        }
    }
    let heard = r.h.answers();
    let unknown: Vec<i64> = heard
        .iter()
        .filter(|a| a.2 == Said::Unknown)
        .map(|a| a.0)
        .collect();
    assert!(
        unknown.first().is_some_and(|&ms| ms >= 200 + 1_500),
        "{heard:?}"
    );
    assert!(
        r.done_at.is_none_or(|ms| ms >= 200 + 2_000),
        "{:?}",
        r.done_at
    );
}

/// 2c. The hands' count forgets an order only when the core calls it dead, never by two -2013 of its own.
#[test]
fn the_ledger_and_two_unknowns() {
    let mut h = H::start(None, false);
    h.calm();
    let id = h.hands.floor() + 1;
    h.act(&order(id, Kind::Entry, 3));
    h.step(2);
    h.conn(0, |c| c.cut = true);
    h.step(4);
    h.api(1, error(&format!("q{id}"), 400, -2013));
    h.step(2);
    assert!(
        h.answers().iter().all(|a| a.2 != Said::Unknown),
        "too early to count"
    );
    h.step(800);
    for _ in 0..2 {
        h.w.borrow_mut().streams.last_mut().unwrap().cut = true;
        h.step(200);
        h.api(1, error(&format!("q{id}"), 400, -2013));
        h.step(3);
    }
    let unknown = h.answers().iter().filter(|a| a.2 == Said::Unknown).count();
    assert_eq!(unknown, 2, "{:?}", h.answers());
    assert_eq!(h.hands.ledger().open().count(), 1);
    assert!(!h.hands.ledger().flat());
    h.hands.dead(OrderId(id));
    assert_eq!(h.hands.ledger().open().count(), 0);
}

/// 2d. Both connections cut at once with a close in the air; what goes twice, and when it is asked about.
#[test]
fn both_cut() {
    for down in [100_i64, 1_500, 8_000, 12_000] {
        let mut r = Ride::new(H::start(None, false));
        let id = r.lot.entry_id().0;
        r.step(4);
        r.h.api(
            0,
            ok(&format!("n{id}"), result(&text(RUN, id), "NEW", 3, 0, 204)),
        );
        r.h.stream(event(&text(RUN, id), "NEW", "NEW", [3, 0, 0], 0, 204));
        r.h.stream(event(&text(RUN, id), "TRADE", "FILLED", [3, 3, 3], 1, 210));
        r.step(6);
        let from = r.h.n_sent();
        // the stop: a print through the level; the limit at the stop goes out, then everything is cut
        let p = Print {
            coin: Coin(0),
            px: 90 * E8,
            qty: E8,
            t_ms: T0 + 215,
            id: 1,
            taker_buy: false,
        };
        let at = r.h.at();
        r.lot.on_print(&p, at, &mut r.ids, &mut r.out);
        r.acts();
        r.step(1);
        {
            let mut w = r.h.w.borrow_mut();
            w.net = false;
            for c in &mut w.conns {
                c.cut = true;
            }
            w.streams.last_mut().unwrap().cut = true;
        }
        r.step(down);
        r.h.w.borrow_mut().net = true;
        let up = r.h.ms();
        let mark = r.h.n_sent();
        // the exchange never had the close: every question gets -2013, every close is heard of
        let mut seen = mark;
        for _ in 0..25_000 {
            r.step(1);
            let new: Vec<String> = r.h.w.borrow().sent[seen..]
                .iter()
                .map(|s| s.2.clone())
                .collect();
            seen += new.len();
            for t in new {
                let head = t.split('"').nth(3).unwrap().to_string();
                let seat = r.h.w.borrow().conns[r.h.w.borrow().sent[seen - 1].1].seat;
                if head.starts_with('q') {
                    r.h.api(seat, error(&head, 400, -2013));
                }
            }
        }
        let after = r.h.sent(mark);
        assert!(
            after.iter().any(|s| s.contains(" q")),
            "{down} ms, up at {up}: {after:?}"
        );
        assert!(
            after.iter().any(|s| s.contains(" n")),
            "{down} ms: no close again {after:?}"
        );
        let ids: Vec<String> =
            r.h.sent(from)
                .into_iter()
                .filter(|s| s.contains(" n"))
                .collect();
        let mut n: BTreeMap<String, usize> = BTreeMap::new();
        for s in &ids {
            *n.entry(s.split(' ').next_back().unwrap().to_string())
                .or_default() += 1;
        }
        assert!(
            n.values().all(|&k| k == 1),
            "{down} ms: a number sent twice {ids:?}"
        );
    }
}

/// 2e. Lists that fail or hang hold back no connection, and are not asked again and again.
#[test]
fn the_lists_fail() {
    for get_ms in [10_i64, 100, 20_000] {
        let mut h = H::start(None, false);
        h.calm();
        {
            let mut w = h.w.borrow_mut();
            w.rest_ok = false;
            w.get_ms = get_ms;
            w.streams.last_mut().unwrap().cut = true;
        }
        h.step(5_000);
        let gets =
            h.w.borrow()
                .asked
                .iter()
                .filter(|a| a.1.starts_with("Get"))
                .count();
        assert!(gets <= 24, "a list of {get_ms} ms: {gets} asked for in 5 s");
        let from = h.ms();
        h.conn(0, |c| c.cut = true);
        let made = h.w.borrow().conns.len();
        for _ in 0..5_000 {
            h.step(1);
            if h.w.borrow().conns.len() > made {
                break;
            }
        }
        assert!(
            h.ms() - from <= 300,
            "a list of {get_ms} ms: made again after {} ms",
            h.ms() - from
        );
    }
}

/// The exchange says how long to stay away: no list is asked before.
#[test]
fn retry_after_is_obeyed() {
    let mut h = H::start(None, false);
    h.calm();
    {
        let mut w = h.w.borrow_mut();
        w.rest_ok = false;
        w.retry_ms = 30_000;
        w.streams.last_mut().unwrap().cut = true;
    }
    h.skip(29_000);
    let times = |h: &H| {
        let w = h.w.borrow();
        let mut t: Vec<Ns> = w
            .asked
            .iter()
            .filter(|a| a.1.starts_with("Get"))
            .map(|a| a.0)
            .collect();
        t.dedup();
        t.len()
    };
    assert_eq!(times(&h), 1);
    h.skip(3_000);
    assert_eq!(times(&h), 2);
}

/// One count of weight for all of REST: half of the minute's limit at most, however often the stream is made again.
#[test]
fn the_minutes_weight() {
    let mut h = H::start(None, false);
    h.calm();
    for _ in 0..500 {
        h.w.borrow_mut().streams.last_mut().unwrap().cut = true;
        h.skip(100);
    }
    let w = h.w.borrow();
    let mut minutes: BTreeMap<i64, u32> = BTreeMap::new();
    for (at, what) in &w.asked {
        let weight = if what.starts_with("Get(OpenOrders") {
            40
        } else if what.starts_with("Get(") {
            5
        } else {
            0
        };
        *minutes.entry(at / NS_IN_MS / 60_000).or_default() += weight;
    }
    assert!(minutes.values().any(|&x| x > 1_000), "{minutes:?}");
    assert!(minutes.values().all(|&x| x <= 1_200), "{minutes:?}");
}

/// A pair of lists with news of the account between its first question and its last answer is not believed.
#[test]
fn news_between_the_lists() {
    let mut h = H::new(Some(saved(None, 0)), false);
    h.w.borrow_mut().get_ms = 100;
    h.w.borrow_mut().lists[2] = position(5);
    while h.w.borrow().asked.iter().all(|a| !a.1.starts_with("Get")) {
        h.step(1);
    }
    h.step(50);
    let update = format!(
        r#"{{"e":"ACCOUNT_UPDATE","E":{T0},"T":{T0},"a":{{"m":"ORDER","B":[],"P":[{{"s":"BTCUSDT","pa":"5","ep":"100","ps":"LONG"}}]}}}}"#
    );
    let at = h.w.borrow().now;
    h.stream(update);
    h.step(1_500);
    let words = h.words();
    assert!(
        !words.is_empty() && words.iter().all(|w| w.1 == 5 && w.2 > at),
        "{words:?}"
    );
}

/// The core asks what is there: the hands put the question on the order road and pass the answer on.
#[test]
fn positions_are_asked_for() {
    let mut h = H::start(None, false);
    h.calm();
    h.w.borrow_mut().lists[2] = position(2);
    let at = h.w.borrow().now;
    h.act(&Act::AskPosition {
        coin: Coin(0),
        side: Side::Long,
        sig_ms: T0,
    });
    h.step(3);
    assert!(
        h.sent(0).iter().any(|s| s.ends_with(" p1")),
        "{:?}",
        h.sent(0)
    );
    assert_eq!(h.words(), vec![(h.ms() - 2, 2, at)]);
}

/// One question about the positions a second at most, however many lots ask: its answer serves those that asked before it was
/// written, the others wait for the next.
#[test]
fn many_lots_ask() {
    let mut h = H::start(None, false);
    h.calm();
    let mut n = 0;
    for k in 0..3_000 {
        if k % 200 == 0 {
            let side = if k % 400 == 0 {
                Side::Long
            } else {
                Side::Short
            };
            h.act(&Act::AskPosition {
                coin: Coin(0),
                side,
                sig_ms: T0,
            });
            n += 1;
        }
        h.step(1);
    }
    let questions: Vec<Ns> =
        h.w.borrow()
            .sent
            .iter()
            .filter(|s| s.2.contains("account.position"))
            .map(|s| s.0)
            .collect();
    assert!(n == 15 && questions.len() <= 4, "{questions:?}");
    assert!(
        questions
            .windows(2)
            .all(|q| q[1] - q[0] >= 1_000 * NS_IN_MS),
        "{questions:?}"
    );
    // the first, asked alone, is answered by the first question; the second lot's ask came after it was written
    let words = h.words();
    assert_eq!(words[0].2, questions[0], "{words:?}");
    assert_eq!(words[1].2, questions[1], "{words:?}");
}

/// After a restart the core is told no coins while an order of the run before stands; then the positions are polled once a second
/// for 60 s, so that what an old entry bought late is found.
#[test]
fn coins_wait_for_the_old_orders_and_are_polled() {
    let mut h = H::new(Some(saved(Some(40), 0)), false);
    h.w.borrow_mut().lists[0] = format!("[{}]", result("r6-40", "NEW", 3, 0, 0));
    h.w.borrow_mut().lists[2] = position(2);
    h.step(3_000);
    assert!(h.words().is_empty(), "{:?}", h.words());
    h.w.borrow_mut().lists[0] = "[]".into();
    h.skip(6_000);
    assert!(h.words().iter().any(|w| w.1 == 2), "{:?}", h.words());
    h.w.borrow_mut().lists[2] = position(3);
    let mark = h.words().len();
    h.skip(3_000);
    assert!(
        h.words()[mark..].iter().any(|w| w.1 == 3),
        "{:?}",
        h.words()
    );
    h.skip(60_000);
    let from = h.n_sent();
    h.skip(10_000);
    let polls = h.w.borrow().sent[from..]
        .iter()
        .filter(|s| s.2.contains("account.position"))
        .count();
    assert_eq!(polls, 0, "the poll ends");
}

/// A word over the limit, or no word for 2 minutes, closes entries and nothing else.
#[test]
fn an_uncertain_clock() {
    for (word, after) in [(Some(3 * NS_IN_MS), 10), (None, 121_000)] {
        let mut h = H::start(None, false);
        assert!(h.open());
        h.clock = word;
        h.step(after);
        assert!(!h.open(), "{word:?}");
        assert!(h.alarms().iter().any(|a| a.1 == Trouble::Clock));
        // an exit still goes out
        h.calm();
        h.act(&order(2, Kind::Take, 1));
        assert!(h
            .w
            .borrow()
            .sent
            .iter()
            .any(|s| s.2.contains("order.place")));
        h.clock = Some(2 * NS_IN_MS);
        h.step(10);
        assert!(h.open());
    }
}

/// Trades on the account that the state file has not seen: nothing is sent, unless the flag is given.
#[test]
fn trades_the_state_has_not_seen() {
    let mut old = saved(Some(40), 0);
    old.mark_ms = T0 - 1_000;
    for accept in [false, true] {
        let mut h = H::new(Some(old), true);
        if accept {
            h.hands.accept_newer_trades();
        }
        h.w.borrow_mut().lists[3] = r#"[{"symbol":"BTCUSDT","incomeType":"COMMISSION"}]"#.into();
        h.w.borrow_mut().lists[0] = format!("[{}]", result("r6-40", "NEW", 3, 0, 0));
        h.step(2_000);
        assert_eq!(h.hands.refused(), !accept);
        let touched = h
            .sent(0)
            .iter()
            .any(|s| s.contains(" x") || s.contains(" n"));
        assert_eq!(touched, accept);
        assert_eq!(h.alarms().iter().any(|a| a.1 == Trouble::NotOurs), !accept);
        assert_eq!(
            h.w.borrow().beats.is_empty(),
            !accept,
            "no pulse for a stranger's account"
        );
    }
}

fn saved(open: Option<u32>, held: i64) -> State {
    let mut s = State::default();
    s.ledger.last_id = 50;
    if let Some(id) = open {
        let Act::Send(o) = order(id, Kind::Entry, 3) else {
            return s;
        };
        s.ledger.restore(&o, 6, 0);
    }
    if held > 0 {
        s.ledger.held[0] = Holding {
            coin: Coin(0),
            side: Side::Long,
            qty: held * E8,
            cost: held * 100 * E8,
        };
    }
    s
}
fn position(n: i64) -> String {
    if n == 0 {
        return "[]".into();
    }
    format!(
        r#"[{{"symbol":"BTCUSDT","positionSide":"LONG","positionAmt":"{n}","updateTime":{T0}}}]"#
    )
}

/// 2f. After a restart the hands close nothing: the coins are told to the core, twice; still there after 10 s, the guard is told
/// they are not the bot's.
#[test]
fn the_restarts_coins() {
    let mut h = H::new(Some(saved(None, 5)), true);
    h.w.borrow_mut().lists[2] = position(5);
    h.step(3_000);
    let words = h.words();
    assert!(
        words.len() >= 2 && words.iter().all(|w| w.1 == 5),
        "{words:?}"
    );
    assert!(
        words
            .last()
            .is_some_and(|w| w.2 - words[0].2 >= 500 * NS_IN_MS),
        "{words:?}"
    );
    assert!(h.named("BTCUSDT"));
    h.skip(9_000);
    let left = h.alarms();
    assert!(
        left.iter()
            .any(|a| a.1 == Trouble::Leftover(Coin(0)) && a.0 >= 10_000),
        "{left:?}"
    );
    assert!(!h.named("BTCUSDT"));
    assert!(!h.open(), "coins of nobody are there");
    assert!(
        h.sent(0).iter().all(|s| !s.contains(" n")),
        "{:?}",
        h.sent(0)
    );
}

/// 2f. An entry of the run before fills as it is cancelled.
#[test]
fn the_restarts_entry_fills_under_its_cancel() {
    let mut h = H::new(Some(saved(Some(40), 0)), true);
    h.w.borrow_mut().lists[0] = format!("[{}]", result("r6-40", "NEW", 3, 0, 0));
    let mut seen = 0;
    for _ in 0..8_000 {
        h.step(1);
        let new: Vec<String> = h.w.borrow().sent[seen..]
            .iter()
            .map(|s| s.2.clone())
            .collect();
        seen += new.len();
        for t in new {
            let head = t.split('"').nth(3).unwrap().to_string();
            if head.starts_with('x') {
                h.stream(event("r6-40", "TRADE", "FILLED", [3, 3, 3], 5, 300));
                h.api(0, error(&head, 400, -2011));
                let mut w = h.w.borrow_mut();
                w.lists[0] = "[]".into();
                w.lists[2] = position(3);
            }
        }
    }
    assert!(h.sent(0).iter().any(|s| s.ends_with(" x40")));
    assert!(h.sent(0).iter().all(|s| !s.contains(" n")));
    assert_eq!(h.held(), vec![3]);
    assert!(h.words().iter().any(|w| w.1 == 3), "{:?}", h.words());
    assert!(!h.open());
}

/// 2g. The numbers after a restart: an order of an older run does not raise this run's floor, and is not this run's.
#[test]
fn numbers() {
    let mut h = H::start(Some(saved(None, 0)), false);
    let floor = h.hands.floor();
    assert_eq!(floor, 50);
    h.calm();
    let id = floor + 1;
    h.act(&order(id, Kind::Entry, 3));
    h.step(4);
    h.api(
        0,
        ok(&format!("n{id}"), result(&text(RUN, id), "NEW", 3, 0, 204)),
    );
    h.step(2);
    {
        let mut w = h.w.borrow_mut();
        w.lists[0] = format!(
            "[{},{}]",
            result("r6-51", "NEW", 3, 0, 0),
            result(&text(RUN, id), "NEW", 3, 0, 204)
        );
        w.streams.last_mut().unwrap().cut = true;
    }
    h.step(100);
    let mark = h.told.len();
    h.stream(event(&text(RUN, id), "TRADE", "FILLED", [3, 3, 3], 9, 400));
    h.step(5);
    assert_eq!(h.hands.floor(), floor);
    assert!(h.told[mark..]
        .iter()
        .any(|t| matches!(t.1, Told::Answer(_))));
    assert_eq!(h.held(), vec![3]);
    let strange = Trouble::Differs(Difference::StrangeOrder(Some(Coin(0))));
    assert!(
        h.alarms().iter().any(|a| a.1 == strange),
        "{:?}",
        h.alarms()
    );
}

/// 2h. The clock's offset jumps.
#[test]
fn the_clock_jumps() {
    for jump in [-20_i64, -900, -5_000, 20, 900, 5_000] {
        let mut h = H::start(None, true);
        h.calm();
        h.skew = jump * NS_IN_MS;
        let from = h.ms();
        let mut entries = 0;
        for k in 0..6_000 {
            h.step(1);
            if k % 100 == 50 {
                let n = h.n_sent();
                let id = h.hands.floor() + 1 + k as u32;
                h.act(&order(id, Kind::Entry, 3));
                if h.n_sent() > n {
                    let dead = result(&text(RUN, id), "EXPIRED", 3, 0, h.ms());
                    h.api(0, ok(&format!("n{id}"), dead));
                }
                let late =
                    h.w.borrow()
                        .beats
                        .last()
                        .map_or(h.ms() - from, |b| h.ms() - (b / NS_IN_MS - T0));
                // the guard has fired by its own clock
                entries += u32::from(h.n_sent() > n && late > 1_000);
            }
        }
        let beats: Vec<i64> =
            h.w.borrow()
                .beats
                .iter()
                .map(|b| b / NS_IN_MS - T0 - from)
                .collect();
        let mut last = 0;
        let mut gap = 0;
        for b in beats {
            gap = gap.max(b - last);
            last = b;
        }
        let lost: Vec<_> = h
            .alarms()
            .into_iter()
            .filter(|a| matches!(a.1, Trouble::Lost(_) | Trouble::Fenced))
            .collect();
        assert!(gap <= 200, "clock {jump} ms: the pulse silent for {gap} ms");
        assert_eq!(entries, 0);
        assert!(lost.is_empty(), "clock {jump} ms: {lost:?}");
    }
}

/// A thread held between its two clock readings sees a jump that is none: such a pair is not judged, the next one is.
#[test]
fn a_pair_of_clocks_read_apart_is_not_judged() {
    let mut h = H::start(None, true);
    h.calm();
    h.step(10);
    assert!(h.hands.open_for_entries(h.tick()));
    h.skew = 900 * NS_IN_MS;
    h.hands.pair_apart();
    h.hands.poll(h.tick());
    assert!(h.hands.open_for_entries(h.tick()));
    h.hands.poll(h.tick());
    assert!(!h.hands.open_for_entries(h.tick()));
}

/// 2i. The listen key: expired; renewed as another one; a renewal that fails.
#[test]
fn the_listen_key() {
    let mut h = H::start(None, false);
    h.calm();
    let id = h.hands.floor() + 1;
    h.act(&order(id, Kind::Entry, 3));
    h.step(4);
    h.api(
        0,
        ok(&format!("n{id}"), result(&text(RUN, id), "NEW", 3, 0, 204)),
    );
    h.step(2);
    h.w.borrow_mut().key = "KEYTWO";
    h.stream(format!(
        r#"{{"e":"listenKeyExpired","E":{T0},"listenKey":"KEYONE"}}"#
    ));
    // filled in the gap
    h.w.borrow_mut().lists[1] = format!(
        r#"[{{"symbol":"BTCUSDT","id":77,"orderId":{},"side":"BUY","price":"100","qty":"3","time":{},"maker":true}}]"#,
        9_000 + id,
        T0 + 210
    );
    h.step(300);
    let heard = h.answers();
    assert!(
        matches!(heard.last(), Some((_, _, Said::Filled { .. }))),
        "{heard:?}"
    );

    let mut h = H::start(None, false);
    h.calm();
    h.w.borrow_mut().key = "KEYTWO";
    let streams = h.w.borrow().streams.len();
    h.skip(31 * 60 * 1_000);
    assert_eq!(h.w.borrow().streams.len() - streams, 1, "{:?}", h.alarms());

    let mut h = H::start(None, false);
    h.calm();
    h.w.borrow_mut().key_fails = true;
    let mut tries = Vec::new();
    for _ in 0..32 * 60 * 100 {
        let k = h.w.borrow().keys;
        h.skip(10);
        if h.w.borrow().keys > k {
            tries.push(h.ms() / 1_000);
        }
    }
    assert!(
        tries.len() >= 3 && tries[1] - tries[0] == 60,
        "renewals, s: {tries:?}"
    );
}

/// 2j. Every order of arrival of an entry's and its close's news on both roads, some absent or twice; the hands' count at the end.
#[test]
fn all_orders_of_the_news() {
    let mut rng = 88_172_645_463_325_252_u64;
    let mut below = |n: usize| {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        (rng % n as u64) as usize
    };
    for _ in 0..30_000 {
        let mut hearer = Hearer::new(RUN, coins(2));
        let mut ledger = Ledger::default();
        let (Act::Send(e), Act::Send(m)) = (order(1, Kind::Entry, 3), order(2, Kind::Market, 2))
        else {
            return;
        };
        ledger.sent(&e, RUN);
        ledger.sent(&m, RUN);
        let (a, b) = (text(RUN, 1), text(RUN, 2));
        let must = [
            event(&a, "TRADE", "PARTIALLY_FILLED", [3, 1, 1], 1, 10),
            event(&a, "TRADE", "PARTIALLY_FILLED", [3, 1, 2], 2, 11),
            event(&a, "CANCELED", "CANCELED", [3, 0, 2], 0, 12),
            event(&b, "TRADE", "PARTIALLY_FILLED", [2, 1, 1], 3, 13),
            event(&b, "TRADE", "FILLED", [2, 1, 2], 4, 14),
        ];
        let may = [
            ok("n1", result(&a, "NEW", 3, 0, 9)),
            event(&a, "NEW", "NEW", [3, 0, 0], 0, 9),
            ok("q1", result(&a, "PARTIALLY_FILLED", 3, 1, 10)),
            ok("q1", result(&a, "PARTIALLY_FILLED", 3, 2, 11)),
            ok("q1", result(&a, "CANCELED", 3, 2, 12)),
            ok("x1", result(&a, "CANCELED", 3, 2, 12)),
            error("x1", 400, -2011),
            error("q1", 429, -1003),
            ok("n2", result(&b, "NEW", 2, 0, 12)),
            ok("n2", result(&b, "FILLED", 2, 2, 14)),
            ok("q2", result(&b, "PARTIALLY_FILLED", 2, 1, 13)),
            ok("q2", result(&b, "FILLED", 2, 2, 14)),
        ];
        let mut docs: Vec<&String> = must.iter().collect();
        for d in &may {
            for _ in 0..below(3) {
                docs.push(d);
            }
        }
        if below(3) == 0 {
            docs.push(&must[below(5)]);
        }
        for i in (1..docs.len()).rev() {
            docs.swap(i, below(i + 1));
        }
        for d in &docs {
            hearer.feed(d.as_bytes(), T0, &mut |x| {
                if let Heard::Answer(a) = x {
                    ledger.heard(a.id, a.said);
                }
            });
        }
        assert!(ledger.flat(), "not flat after {docs:#?}");
    }
}

/// 2k. Trades told again after a gap once the memory of trades has overflowed: ids as an exchange gives them (many coins, gaps).
#[test]
fn trades_told_again() {
    for total in [2_000_u64, 8_000, 40_000] {
        let mut hearer = Hearer::new(RUN, coins(2));
        let mut ledger = Ledger::default();
        let mut rng = 1_234_567_u64;
        let mut trade = 5_000_000_000_u64;
        let mut told = Vec::new();
        let mut again = 0;
        // one order in four trades: entry and close by turns
        let mut n = 0_u32;
        for k in 0..total {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            trade += 1 + rng % 5_000;
            if k % 4 == 0 {
                n += 1;
                let kind = if n % 2 == 1 {
                    Kind::Entry
                } else {
                    Kind::Market
                };
                let Act::Send(o) = order(n, kind, 4) else {
                    return;
                };
                ledger.sent(&o, RUN);
            }
            let cum = (k % 4 + 1) as i64;
            let status = if cum == 4 {
                "FILLED"
            } else {
                "PARTIALLY_FILLED"
            };
            let doc = event(&text(RUN, n), "TRADE", status, [4, 1, cum], trade, k as i64);
            hearer.feed(doc.as_bytes(), T0, &mut |x| {
                if let Heard::Answer(a) = x {
                    ledger.heard(a.id, a.said);
                }
            });
            told.push((trade, n, k));
        }
        let flat = ledger.flat();
        let page = told.len().saturating_sub(1_000);
        let rows: Vec<String> = told[page..]
            .iter()
            .map(|(t, n, k)| {
                format!(
                    r#"{{"symbol":"BTCUSDT","id":{t},"orderId":{},"side":"BUY","price":"100","qty":"1","time":{},"maker":true}}"#,
                    9_000 + n,
                    T0 + *k as i64
                )
            })
            .collect();
        let body = format!("[{}]", rows.join(","));
        hearer.list(List::Trades, body.as_bytes(), &mut |x| {
            if let Heard::Answer(a) = x {
                again += 1;
                ledger.heard(a.id, a.said);
            }
        });
        assert_eq!(again, 0, "after {total} trades");
        assert!(
            flat && ledger.flat(),
            "after {total} trades: {:?}",
            ledger.holdings().collect::<Vec<_>>()
        );
    }
}

/// 1. A placing refused by 503 -1001 whose order is alive after all: what the core and the hands hear.
#[test]
fn final_or_not() {
    for code in [-1001, -1008] {
        let mut r = Ride::new(H::start(None, false));
        let id = r.lot.entry_id().0;
        r.step(4);
        r.h.api(0, error(&format!("n{id}"), 503, code));
        r.step(3);
        r.h.stream(event(&text(RUN, id), "NEW", "NEW", [3, 0, 0], 0, 208));
        r.step(3);
        r.h.act(&Act::Ask {
            id: OrderId(id),
            coin: Coin(0),
            sig_ms: 0,
        });
        r.step(2);
        r.h.api(
            0,
            ok(&format!("q{id}"), result(&text(RUN, id), "NEW", 3, 0, 208)),
        );
        r.step(3);
        r.h.stream(event(&text(RUN, id), "TRADE", "FILLED", [3, 3, 3], 1, 300));
        r.step(3);
        // whatever was called final, a fill is counted and told
        let heard = r.h.answers();
        assert!(
            matches!(heard.last(), Some((_, _, Said::Filled { .. }))),
            "{code}: {heard:?}"
        );
        assert_eq!(r.h.held(), vec![3], "{code}");
    }
}

/// 2l. The reply's first bytes.
#[test]
fn a_reply_whose_id_is_not_first() {
    let mut h = H::start(None, false);
    h.calm();
    let mut lost = 0;
    for k in 0..20_u32 {
        let id = h.hands.floor() + 1 + k;
        h.act(&order(id, Kind::Entry, 3));
        h.step(8);
        let body = result(&text(RUN, id), "EXPIRED", 3, 0, h.ms());
        let doc = format!(r#"{{"status":200,"id":"n{id}","result":{body}}}"#);
        let seat = if h.sent(0).last().is_some_and(|s| s.contains("c1")) {
            1
        } else {
            0
        };
        h.api(seat, doc);
        h.step(992);
        lost = h
            .alarms()
            .iter()
            .filter(|a| matches!(a.1, Trouble::Lost(_)))
            .count();
    }
    assert_eq!(lost, 0);
    assert_eq!(h.answers().len(), 20, "{:?}", h.answers());
}

/// 3. The state on disk.
#[test]
fn the_state() {
    let mut s = saved(Some(40), 5);
    s.risk.brake.sum = -3 * E8;
    s.risk.brake.half = true;
    let good = state::write(&s, &coins(2));
    let bytes = good.as_bytes();
    for at in 0..bytes.len() {
        for b in 0..=127_u8 {
            let mut t = bytes.to_vec();
            t[at] = b;
            let read = state::read(std::str::from_utf8(&t).unwrap(), &coins(2));
            assert!(read.is_err() || read.ok() == Some(s), "byte {at} made {b}");
        }
    }
    // the old head and the new tail of two whole files at every place
    let mut s2 = s;
    s2.risk.brake.sum = -4 * E8;
    let other = state::write(&s2, &coins(2));
    for at in 0..good.len().min(other.len()) {
        let t = format!("{}{}", &good[..at], &other[at..]);
        assert!(
            t == good || t == other || state::read(&t, &coins(2)).is_err(),
            "joined at {at}"
        );
    }
    let sum = |body: &str| {
        let h = body.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
        format!("{body}end {h:016x}\n")
    };
    let body = &good[..good.rfind("end ").unwrap()];
    for (what, text) in [
        ("another version", sum(&body.replace("state 2", "state 3"))),
        ("a line unheard of", sum(&format!("{body}time 1\n"))),
        (
            "no risk line",
            sum(&body
                .lines()
                .filter(|l| !l.starts_with("risk"))
                .map(|l| format!("{l}\n"))
                .collect::<String>()),
        ),
        ("empty", String::new()),
    ] {
        assert!(state::read(&text, &coins(2)).is_err(), "{what} was taken");
    }
    // the held coin has left the exchange's list since: said as it is
    let fewer = Coins::new(vec![Contract {
        symbol: Symbol::new(b"ADAUSDT").unwrap(),
        tick: 100,
        step: 100,
    }]);
    let dir = std::env::temp_dir().join(format!("tape-state-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(state::NAME), &good).unwrap();
    let words = state::load(&dir, &fewer).err().map(|e| e.to_string());
    assert!(
        words.as_deref().is_some_and(|w| w.contains("BTCUSDT")),
        "{words:?}"
    );

    // one failed write, then room again
    use alpha_bot_hands::real::Disk;
    let wait = || std::thread::sleep(std::time::Duration::from_millis(100));
    let gone = dir.join("sub");
    std::fs::create_dir_all(&gone).unwrap();
    let disk = Disk::start(gone.clone(), coins(2)).unwrap();
    let old = State::default();
    assert!(disk.offer(&old));
    wait();
    assert!(disk.healthy());
    std::fs::remove_dir_all(&gone).unwrap();
    assert!(disk.offer(&s));
    wait();
    assert!(!disk.healthy());
    std::fs::create_dir_all(&gone).unwrap();
    assert!(disk.offer(&s));
    wait();
    assert!(disk.healthy());
    assert_eq!(state::load(&gone, &coins(2)).unwrap(), Some(s));
    std::fs::remove_dir_all(dir).unwrap();

    // entries wait while the last write failed
    let mut h = H::start(None, false);
    h.hands.disk(false);
    assert!(!h.open());
    h.hands.disk(true);
    assert!(h.open());
}

/// 3b. A full disk: run with the file size limited to 0 (`ulimit -f 0`, SIGXFSZ ignored).
#[test]
#[ignore]
fn full_disk() {
    let dir = std::path::PathBuf::from(std::env::var("PROBE_DIR").unwrap());
    let before = state::load(&dir, &coins(2)).unwrap();
    let r = state::save(&dir, &saved(Some(40), 5), &coins(2));
    let left = std::fs::metadata(dir.join("state.tmp")).map(|m| m.len());
    eprintln!(
        "full disk: save = {:?}; the file before is whole and unchanged = {}; state.tmp {:?}",
        r.map_err(|e| e.to_string()),
        state::load(&dir, &coins(2)).unwrap() == before,
        left
    );
}

/// 4. Whatever the key file holds, no error text holds a piece of it.
#[test]
fn the_key_file() {
    use alpha_bot_hands::keys;
    use std::os::unix::fs::PermissionsExt;
    let path = std::env::temp_dir().join(format!("probe-key-{}", std::process::id()));
    let good = "MC4CAQAwBQYDK2VwBCIEIAcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcH";
    let pem = |b: &str| format!("-----BEGIN PRIVATE KEY-----\n{b}\n-----END PRIVATE KEY-----\n");
    let mut files: Vec<Vec<u8>> = vec![
        format!("SECRETAPIKEY\n{}", pem(good)).into_bytes(),
        format!("SECRETAPIKEY\r\n{}", pem(good)).into_bytes(),
        b"SECRETAPIKEY".to_vec(),
        format!("SECRETAPIKEY\n{good}\n").into_bytes(),
        format!("SECRET_API-KEY!\n{}", pem(good)).into_bytes(),
        format!("\n{}", pem(good)).into_bytes(),
        format!("SECRETAPIKEY\n{}", pem("SECRET-BODY")).into_bytes(),
        format!("SECRETAPIKEY\n{}", pem("U0VDUkVUQk9EWQ==")).into_bytes(),
        [b"SECRETAPIKEY\n\xff\xfe".to_vec(), pem(good).into_bytes()].concat(),
        pem(good).into_bytes(),
    ];
    let whole = files[0].clone();
    files.extend((0..whole.len()).map(|n| whole[..n].to_vec()));
    // the same of a system-generated key: the file and every cut of it
    let hmac = format!("SECRETAPIKEY\n{}\n", made_key::SECRET).into_bytes();
    files.extend((0..=hmac.len()).map(|n| hmac[..n].to_vec()));
    let (mut errors, mut leaks) = (BTreeMap::<String, u32>::new(), 0);
    let mut fine = 0;
    for f in &files {
        std::fs::write(&path, f).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
        match keys::load(&path) {
            Ok(_) => fine += 1,
            Err(e) => {
                let said = format!("{e} {e:?}");
                let body = String::from_utf8_lossy(f).into_owned();
                let chars: Vec<char> = body.chars().collect();
                leaks += u32::from(chars.windows(5).any(|w| {
                    let w: String = w.iter().collect();
                    !"-----BEGIN PRIVATE KEY-----END".contains(&w) && said.contains(&w)
                }));
                *errors.entry(e.to_string()).or_default() += 1;
            }
        }
    }
    for mode in [0o640, 0o604, 0o620, 0o400] {
        std::fs::write(&path, &whole).ok();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
        assert_eq!(keys::load(&path).is_ok(), mode == 0o400, "mode {mode:o}");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
    }
    std::fs::remove_file(&path).unwrap();
    assert_eq!(
        leaks,
        0,
        "{errors:?} of {} files, {fine} taken",
        files.len()
    );
    let shown = format!("{:?}", made_key::account());
    assert!(!shown.contains("MADEUPKEY"), "{shown}");
    let path = alpha_bot_hands::link::Text::new(b"/private/ws/LISTENKEY").unwrap();
    let shown = format!("{:?}", Want::Stream(path));
    assert!(!shown.contains("LISTENKEY"), "{shown}");
}

/// 4b. The limits through the hands: after -1003 entries wait, closes go.
#[test]
fn limits() {
    let mut h = H::start(None, false);
    h.calm();
    let id = h.hands.floor();
    h.act(&order(id + 1, Kind::Entry, 3));
    h.step(3);
    h.api(0, error(&format!("n{}", id + 1), 429, -1003));
    h.step(3);
    let n = h.n_sent();
    h.act(&order(id + 2, Kind::Entry, 3));
    let entry = h.n_sent() - n;
    let mut closes = 0;
    for k in 0..300 {
        let n = h.n_sent();
        h.act(&order(
            id + 3 + k,
            [Kind::Market, Kind::StopLimit, Kind::Take][k as usize % 3],
            3,
        ));
        closes += h.n_sent() - n;
    }
    // every order message stays under 300 in 10 s: with the entry sent above, 289 closes go and the rest are held
    assert_eq!((entry, closes), (0, 289), "{:?}", h.answers().last());
}

/// 2m. As 2j, but each road keeps its own order, as sockets do; a gap of the stream is repaired by the trade list and a fresh question, with
/// later live events before or after the list.
#[test]
fn news_as_roads_carry_it() {
    let mut rng = 88_172_645_463_325_252_u64;
    let mut below = |n: usize| {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        (rng % n as u64) as usize
    };
    let (a, b) = (text(RUN, 1), text(RUN, 2));
    let stream = [
        event(&a, "NEW", "NEW", [3, 0, 0], 0, 9),
        event(&a, "TRADE", "PARTIALLY_FILLED", [3, 1, 1], 1, 10),
        event(&a, "TRADE", "PARTIALLY_FILLED", [3, 1, 2], 2, 10),
        event(&a, "CANCELED", "CANCELED", [3, 0, 2], 0, 12),
        event(&b, "NEW", "NEW", [2, 0, 0], 0, 13),
        event(&b, "TRADE", "PARTIALLY_FILLED", [2, 1, 1], 3, 13),
        event(&b, "TRADE", "FILLED", [2, 1, 2], 4, 13),
    ];
    let replies = [
        ok("n1", result(&a, "NEW", 3, 0, 9)),
        ok("q1", result(&a, "PARTIALLY_FILLED", 3, 1, 10)),
        ok("q1", result(&a, "PARTIALLY_FILLED", 3, 2, 10)),
        ok("x1", result(&a, "CANCELED", 3, 2, 12)),
        ok("n2", result(&b, "NEW", 2, 0, 13)),
        ok("q2", result(&b, "PARTIALLY_FILLED", 2, 1, 13)),
        ok("q2", result(&b, "FILLED", 2, 2, 13)),
    ];
    let row = |t: u64, n: u64, ms: i64| {
        format!(
            r#"{{"symbol":"BTCUSDT","id":{t},"orderId":{},"side":"BUY","price":"100","qty":"1","time":{},"maker":true}}"#,
            9_000 + n,
            T0 + ms
        )
    };
    let list = format!(
        "[{},{},{},{}]",
        row(1, 1, 10),
        row(2, 1, 10),
        row(3, 2, 13),
        row(4, 2, 13)
    );
    for gap in [false, true] {
        for _ in 0..30_000 {
            let mut hearer = Hearer::new(RUN, coins(2));
            let mut ledger = Ledger::default();
            let (Act::Send(e), Act::Send(m)) =
                (order(1, Kind::Entry, 3), order(2, Kind::Market, 2))
            else {
                return;
            };
            ledger.sent(&e, RUN);
            ledger.sent(&m, RUN);
            // (what, is the list)
            let mut docs: Vec<(String, bool)> = Vec::new();
            let (from, to) = if gap {
                let from = below(7);
                (from, from + 1 + below(7 - from))
            } else {
                (7, 7)
            };
            for (i, d) in stream.iter().enumerate() {
                if i < from || i >= to {
                    docs.push((d.clone(), false));
                }
            }
            // replies in their order, each absent now and then, laid at rising places
            let mut at = 0;
            for r in &replies {
                if below(3) == 0 {
                    continue;
                }
                at += below(docs.len() + 1 - at.min(docs.len()));
                docs.insert(at.min(docs.len()), (r.clone(), false));
                at += 1;
            }
            if gap {
                // the numbers of the orders are known to the exchange's list; the questions are asked after it
                let k = below(docs.len() + 1);
                docs.insert(k, (list.clone(), true));
                for q in [
                    ok("q1", result(&a, "CANCELED", 3, 2, 12)),
                    ok("q2", result(&b, "FILLED", 2, 2, 13)),
                ] {
                    let j = k + 1 + below(docs.len() - k);
                    docs.insert(j, (q, false));
                }
            }
            for (d, is_list) in &docs {
                let mut hear = |x: Heard<'_>| {
                    if let Heard::Answer(a) = x {
                        ledger.heard(a.id, a.said);
                    }
                };
                if *is_list {
                    hearer.list(List::Trades, d.as_bytes(), &mut hear);
                } else {
                    hearer.feed(d.as_bytes(), T0, &mut hear);
                }
            }
            assert!(
                ledger.flat(),
                "gap {gap}: {:?} after {docs:#?}",
                ledger.holdings().collect::<Vec<_>>()
            );
        }
    }
}

/// 2n. A close in a stalled connection is given up, and written again, only after its window and the margin.
#[test]
fn a_close_given_up() {
    for slow in [510_i64, 8] {
        let mut r = Ride::new(H::start(None, false));
        let id = r.lot.entry_id().0;
        r.step(4);
        r.h.api(
            0,
            ok(&format!("n{id}"), result(&text(RUN, id), "NEW", 3, 0, 204)),
        );
        r.h.stream(event(&text(RUN, id), "NEW", "NEW", [3, 0, 0], 0, 204));
        r.h.stream(event(&text(RUN, id), "TRADE", "FILLED", [3, 3, 3], 1, 210));
        r.step(6);
        r.h.told.clear();
        r.at = 0;
        r.h.conn(0, |c| c.mute = true);
        let mut answered = r.h.n_sent();
        let from = answered;
        let p = Print {
            coin: Coin(0),
            px: 90 * E8,
            qty: E8,
            t_ms: T0 + 215,
            id: 1,
            taker_buy: false,
        };
        let at = r.h.at();
        r.lot.on_print(&p, at, &mut r.ids, &mut r.out);
        r.acts();
        let t0 = r.h.ms();
        for _ in 0..6_000 {
            r.step(1);
            let sent: Vec<(Ns, usize, String)> = r.h.w.borrow().sent[answered..].to_vec();
            for (at, c, t) in sent {
                if r.h.w.borrow().now < at + slow * NS_IN_MS {
                    break;
                }
                answered += 1;
                let seat = r.h.w.borrow().conns[c].seat;
                let head = t.split('"').nth(3).unwrap().to_string();
                if head.starts_with('q') {
                    r.h.api(seat, error(&head, 400, -2013));
                }
            }
        }
        let placed: Vec<(i64, String)> = r.h.w.borrow().sent[from..]
            .iter()
            .filter(|s| s.2.contains("order.place"))
            .map(|s| {
                (
                    s.0 / NS_IN_MS - T0 - t0,
                    s.2.split('"').nth(3).unwrap().to_string(),
                )
            })
            .collect();
        assert!(
            placed.len() >= 2 && placed[1].0 - placed[0].0 >= 1_500,
            "answered {slow} ms late: {placed:?}"
        );
        assert!(r.h.w.borrow().sent[from]
            .2
            .contains(r#""recvWindow":1000,"#));
    }
}

/// 2o. In the middle of a run the lists show an order and coins the bot does not know: entries closed until they are gone.
#[test]
fn strange_things_in_the_middle() {
    let mut h = H::start(None, true);
    h.calm();
    {
        let mut w = h.w.borrow_mut();
        w.lists[0] = format!("[{}]", result("web_abc-1", "NEW", 3, 0, 0));
        w.lists[2] = position(6);
        w.streams.last_mut().unwrap().cut = true;
    }
    h.step(5_000);
    let alarms = h.alarms();
    let order = Trouble::Differs(Difference::StrangeOrder(Some(Coin(0))));
    assert!(alarms.iter().any(|a| a.1 == order), "{alarms:?}");
    assert!(
        alarms
            .iter()
            .any(|a| matches!(a.1, Trouble::Differs(Difference::Coins(..)))),
        "{alarms:?}"
    );
    assert!(!h.open());
    assert!(!h.named("BTCUSDT"), "the guard is not told it is the bot's");
    {
        let mut w = h.w.borrow_mut();
        w.lists[0] = "[]".into();
        w.lists[2] = "[]".into();
    }
    h.skip(20_000);
    assert!(h.open(), "{:?}", h.alarms());
}

/// 2p. The order in which the hands pass on what is waiting in one turn: the replies are read before the stream.
#[test]
fn which_news_first() {
    let cases: [(&str, i64); 3] = [
        ("a question's reply: 1 of 3, then the stream's 1, 2, 3", 0),
        (
            "a cancel's reply: 2 of 3 bought, then the stream's 1, 2, end",
            1,
        ),
        ("the place's reply FILLED, then the stream's 1, 2, 3", 2),
    ];
    for (what, k) in cases {
        let mut h = H::start(None, false);
        h.calm();
        let id = h.hands.floor() + 1;
        h.act(&order(id, Kind::Entry, 3));
        h.step(4);
        let t = text(RUN, id);
        let tr = |n: i64, st: &str| event(&t, "TRADE", st, [3, 1, n], n as u64, 210 + n);
        match k {
            0 => {
                h.api(
                    0,
                    ok(&format!("q{id}"), result(&t, "PARTIALLY_FILLED", 3, 1, 211)),
                );
                h.stream(tr(1, "PARTIALLY_FILLED"));
                h.stream(tr(2, "PARTIALLY_FILLED"));
                h.stream(tr(3, "FILLED"));
            }
            1 => {
                h.api(0, ok(&format!("x{id}"), result(&t, "CANCELED", 3, 2, 213)));
                h.stream(tr(1, "PARTIALLY_FILLED"));
                h.stream(tr(2, "PARTIALLY_FILLED"));
                h.stream(event(&t, "CANCELED", "CANCELED", [3, 0, 2], 0, 213));
            }
            _ => {
                h.api(0, ok(&format!("n{id}"), result(&t, "FILLED", 3, 3, 213)));
                h.stream(tr(1, "PARTIALLY_FILLED"));
                h.stream(tr(2, "PARTIALLY_FILLED"));
                h.stream(tr(3, "FILLED"));
            }
        }
        h.step(1);
        let coins = if k == 1 { 2 } else { 3 };
        assert_eq!(h.held(), vec![coins], "{what}: {:?}", h.answers());
        assert_eq!(h.hands.ledger().open().count(), 0, "{what}");
    }
}

/// 2q. The first case of 2p through the core's lot: a stop right after; coins past the stop, and for how long.
#[test]
fn a_state_before_its_fill() {
    let mut r = Ride::new(H::start(None, false));
    let id = r.lot.entry_id().0;
    let t = text(RUN, id);
    r.step(4);
    r.h.api(0, ok(&format!("n{id}"), result(&t, "NEW", 3, 0, 204)));
    r.step(2);
    r.h.api(
        0,
        ok(&format!("q{id}"), result(&t, "PARTIALLY_FILLED", 3, 1, 211)),
    );
    for n in 1..=3 {
        let st = if n == 3 { "FILLED" } else { "PARTIALLY_FILLED" };
        r.h.stream(event(&t, "TRADE", st, [3, 1, n], n as u64, 210 + n));
    }
    r.step(2);
    let seen = (
        r.lot.filled() / E8,
        r.h.hands
            .ledger()
            .holdings()
            .map(|x| x.qty / E8)
            .sum::<i64>(),
    );
    let from = r.h.n_sent();
    let p = Print {
        coin: Coin(0),
        px: 90 * E8,
        qty: E8,
        t_ms: T0 + 215,
        id: 1,
        taker_buy: false,
    };
    let at = r.h.at();
    r.lot.on_print(&p, at, &mut r.ids, &mut r.out);
    r.acts();
    let mut n = from;
    for _ in 0..4_000 {
        r.step(1);
        let sent: Vec<String> = r.h.w.borrow().sent[n..]
            .iter()
            .map(|s| s.2.clone())
            .collect();
        n += sent.len();
        for s in sent {
            let head = s.split('"').nth(3).unwrap().to_string();
            if head == format!("q{id}") {
                r.h.api(0, ok(&head, result(&t, "FILLED", 3, 3, 213)));
            }
        }
    }
    assert_eq!(seen, (3, 3), "the lot and the hands count the coins once");
    assert!(
        r.h.sent(from).iter().any(|s| s.contains(" n")),
        "the stop goes out"
    );
}

/// 2r. A resting entry of the run before fills at any moment of a start with slow lists: entries never open with its coins held.
#[test]
fn position_words() {
    // the run before left an entry; the lists are slow; it fills at some moment
    for get_ms in [10_i64, 400, 1_100, 1_900] {
        for fill in (50..12_000).step_by(797) {
            let mut h = H::new(Some(saved(Some(40), 0)), false);
            {
                let mut w = h.w.borrow_mut();
                w.get_ms = get_ms;
                w.lists[0] = format!("[{}]", result("r6-40", "NEW", 3, 0, 0));
            }
            let mut seen = 0;
            let mut filled = false;
            for _ in 0..14_000 {
                h.step(1);
                if !filled && h.ms() >= fill {
                    filled = true;
                    let mut w = h.w.borrow_mut();
                    w.lists[0] = "[]".into();
                    w.lists[2] = position(3);
                    if let Some(s) = w.streams.last_mut() {
                        s.inbox
                            .push_back(event("r6-40", "TRADE", "FILLED", [3, 3, 3], 5, fill));
                    }
                }
                let new: Vec<String> = h.w.borrow().sent[seen..]
                    .iter()
                    .map(|s| s.2.clone())
                    .collect();
                seen += new.len();
                for t in new {
                    let head = t.split('"').nth(3).unwrap().to_string();
                    if head.starts_with('x') && filled {
                        h.api(0, error(&head, 400, -2011));
                    } else if head.starts_with('x') {
                        // cancelled in time: nothing to see in this run
                        filled = true;
                        h.api(0, ok(&head, result("r6-40", "CANCELED", 3, 0, fill)));
                        h.w.borrow_mut().lists[0] = "[]".into();
                    } else if head.starts_with('q') {
                        let st = if filled {
                            result("r6-40", "FILLED", 3, 3, fill)
                        } else {
                            result("r6-40", "NEW", 3, 0, 0)
                        };
                        h.api(0, ok(&head, st));
                    }
                }
                if h.open() {
                    break;
                }
            }
            let there = h.w.borrow().lists[2] != "[]";
            assert!(
                !(h.open() && there),
                "lists of {get_ms} ms, filled at {fill}: entries opened at {}",
                h.ms()
            );
        }
    }
}

/// 1b. A state of the order, then the list with two trades of the state's own millisecond: both are told; the core takes the larger.
#[test]
fn two_trades_of_one_ms() {
    let mut hearer = Hearer::new(RUN, coins(2));
    let q = ok("q1", result(&text(RUN, 1), "PARTIALLY_FILLED", 3, 1, 10));
    hearer.feed(q.as_bytes(), T0, &mut |_| {});
    let row = |t: u64| {
        format!(
            r#"{{"symbol":"BTCUSDT","id":{t},"orderId":9001,"side":"BUY","price":"100","qty":"1","time":{},"maker":true}}"#,
            T0 + 10
        )
    };
    let list = format!("[{},{}]", row(1), row(2));
    let mut told = 0;
    for _ in 0..2 {
        hearer.list(List::Trades, list.as_bytes(), &mut |x| {
            told += i32::from(matches!(x, Heard::Answer(_)))
        });
    }
    assert_eq!(told, 2, "each trade once");
}

/// A guard lost and found again: no entry until it has answered, however lately it spoke before.
#[test]
fn a_bot_that_lost_its_guard_waits_for_its_answer() {
    let mut h = H::start(None, true);
    assert!(h.open());
    h.w.borrow_mut().guard = 1;
    h.step(150);
    assert!(!h.open());
    h.w.borrow_mut().guard = 2;
    h.step(150);
    assert!(!h.open(), "open before the new guard answered");
    h.w.borrow_mut().guard = 0;
    h.step(150);
    assert!(h.open());
}

/// A close refused for its stamp is not given up: the exchange's time is asked and the same order goes again, the core not told.
#[test]
fn a_close_refused_for_its_stamp_goes_again() {
    let mut h = H::start(None, false);
    h.calm();
    h.act(&order(41, Kind::Market, 3));
    h.api(0, error(&format!("n{}", 41), 400, -1021));
    h.step(100);
    let placed = h.sent(0).iter().filter(|t| t.ends_with(" n41")).count();
    assert_eq!(placed, 2, "{:?}", h.sent(0));
    assert!(h.answers().is_empty(), "{:?}", h.answers());
    assert!(
        h.alarms().iter().any(|a| a.1 == Trouble::Clock),
        "{:?}",
        h.alarms()
    );
}

/// A coin the margin list does not name is not traded, one alarm; the others are.
#[test]
fn a_coin_the_margin_list_lacks_is_not_traded() {
    let mut h = H::new(None, false);
    h.w.borrow_mut().lists[5] =
        r#"[{"symbol":"ADAUSDT","marginType":"CROSSED","leverage":10}]"#.into();
    h.step(200);
    let told = h.alarms();
    let mode = told
        .iter()
        .filter(|a| a.1 == Trouble::Mode(Coin(0)))
        .count();
    assert_eq!(mode, 1, "{told:?}");
    h.calm();
    h.act(&order(41, Kind::Entry, 3));
    let blocked = Said::Rejected {
        code: alpha_bot_hands::BLOCKED,
    };
    assert_eq!(h.answers().first().map(|a| a.2), Some(blocked));
    assert_eq!(h.n_sent(), 0);
}

/// A share's contract in the account's margin list is not as the crypto ones are kept: nothing to alarm at.
#[test]
fn a_share_the_margin_list_lacks_is_no_alarm() {
    let mut h = H::new(None, false);
    h.hands.foreign(Coin(0));
    h.w.borrow_mut().lists[5] =
        r#"[{"symbol":"ADAUSDT","marginType":"CROSSED","leverage":10}]"#.into();
    h.step(200);
    let told = h.alarms();
    assert!(
        !told.iter().any(|a| matches!(a.1, Trouble::Mode(_))),
        "{told:?}"
    );
}

/// A restart with no list coming: the state file's coins are told within a second, with an alarm, and the guard hears pulses.
#[test]
fn a_restart_with_no_lists_sells_on_the_states_word() {
    let mut ledger = Ledger::default();
    ledger.held[0] = Holding {
        coin: Coin(0),
        side: Side::Long,
        qty: 3 * E8,
        cost: 300 * E8,
    };
    let saved = State {
        risk: Default::default(),
        ledger,
        run: RUN - 1,
        written_ms: T0 - 1_000,
        mark_ms: T0 - 2_000,
    };
    let mut h = H::new(Some(saved), true);
    h.w.borrow_mut().rest_ok = false;
    h.step(1_500);
    let words: Vec<i64> = h.words().iter().map(|w| w.1).collect();
    assert_eq!(words, [3, 3], "{:?}", h.words());
    assert!(h.words()[0].0 <= 1_000, "{:?}", h.words());
    assert!(h.alarms().iter().any(|a| a.1 == Trouble::Blind));
    assert!(h.named("BTCUSDT") && !h.w.borrow().beats.is_empty());
}

/// Told to stay away, nothing is asked over REST until the time is out, a new stream or not.
#[test]
fn a_429_stops_every_rest_question() {
    let mut h = H::new(None, false);
    {
        let mut w = h.w.borrow_mut();
        (w.rest_ok, w.retry_ms) = (false, 30_000);
    }
    h.step(100);
    h.calm();
    h.skip(20_000);
    let asked: Vec<String> =
        h.w.borrow()
            .asked
            .iter()
            .map(|a| a.1.clone())
            .filter(|a| a.starts_with("Get") || a.starts_with("Rest"))
            .collect();
    assert!(asked.is_empty(), "{asked:?}");
    assert!(h.alarms().is_empty(), "{:?}", h.alarms());
}

/// A start with these coins held (coin, long, entry price) as the state and the exchange say, beside an exchange that keeps stops.
fn held_start(
    held: &[(usize, bool, &str)],
    stops: &[(&str, &str, bool)],
    f: impl FnOnce(&mut World),
) -> H {
    const NAMES: [&str; 2] = ["BTCUSDT", "ADAUSDT"];
    let mut before = saved(None, 0);
    for (i, &(coin, long, px)) in held.iter().enumerate() {
        before.ledger.held[i] = Holding {
            coin: Coin(coin as u16),
            side: if long { Side::Long } else { Side::Short },
            qty: E8,
            cost: px.parse::<i64>().unwrap_or(0) * E8,
        };
    }
    let h = H::new((!held.is_empty()).then_some(before), false);
    {
        let mut w = h.w.borrow_mut();
        let rows: Vec<String> = held
            .iter()
            .map(|&(coin, long, px)| {
                let (side, qty) = if long { ("LONG", "1") } else { ("SHORT", "-1") };
                format!(r#"{{"symbol":"{}","positionSide":"{side}","positionAmt":"{qty}","entryPrice":"{px}","updateTime":{T0}}}"#, NAMES[coin])
            })
            .collect();
        w.lists[2] = format!("[{}]", rows.join(","));
        w.exchange = true;
        w.algos = stops
            .iter()
            .map(|&(id, coin, long)| (id.to_string(), coin.to_string(), long))
            .collect();
        f(&mut w);
    }
    h
}

fn posts(h: &H, what: &str) -> usize {
    h.w.borrow()
        .rest
        .iter()
        .filter(|r| r.2.contains(what))
        .count()
}

/// Third reading, fault 2: lists slower than the start waits for; the old stops stand all the way.
#[test]
fn a_restart_takes_no_good_stop_off() {
    let stops = [("s6-1", "BTCUSDT", true), ("s6-2", "ADAUSDT", true)];
    for ms in [300, 700, 1_200] {
        let mut h = held_start(&[(0, true, "100"), (1, true, "100")], &stops, |w| {
            (w.get_ms, w.rest_ms) = (ms, 30);
        });
        let mut bare = 0;
        for _ in 0..75_000 {
            h.step(1);
            let w = h.w.borrow();
            bare += i32::from(!w.stands("BTCUSDT", true) || !w.stands("ADAUSDT", true));
        }
        assert_eq!(bare, 0, "lists {ms} ms");
    }
}

/// Third reading, fault 3: a countdown refused for good, and a stop refused for its stamp for good, go at a pace.
#[test]
fn refusals_are_paced() {
    let mut h = held_start(&[], &[], |w| {
        w.script = Some(Box::new(|_, path| {
            path.contains("countdown").then_some((500, 0))
        }));
    });
    h.step(3_000);
    let f = h.hands.floor();
    h.act(&order(f + 1, Kind::Entry, 1));
    h.skip(60_000);
    assert!(
        (1..=20).contains(&posts(&h, "countdown")),
        "{}",
        posts(&h, "countdown")
    );

    let mut h = held_start(&[(0, true, "100")], &[], |w| {
        w.script = Some(Box::new(|post, path| {
            (post && path.contains("algoOrder")).then_some((400, -1021))
        }));
    });
    h.skip(60_000);
    assert!(
        (1..=70).contains(&posts(&h, "algoOrder")),
        "{}",
        posts(&h, "algoOrder")
    );
}

/// Third reading, fault 4: a stop that stands and is not known, beside lots too short for a minute of one standing.
#[test]
fn a_forgotten_stop_is_found_beside_short_lots() {
    let mut h = held_start(&[], &[], |_| {});
    h.step(3_000);
    // the start's own list is behind: this one was never heard of
    let forgotten = ("s7-9001".to_string(), "ADAUSDT".to_string(), true);
    h.w.borrow_mut().algos.push(forgotten);
    let mut id = h.hands.floor();
    for lot in 0..30_u64 {
        for (kind, held) in [(Kind::Entry, 5_000), (Kind::Market, 1_000)] {
            id += 1;
            h.act(&order(id, kind, 1));
            h.step(2);
            let trade = 2 * lot + u64::from(kind == Kind::Market) + 1;
            h.stream(event(
                &text(RUN, id),
                "TRADE",
                "FILLED",
                [1, 1, 1],
                trade,
                h.ms(),
            ));
            h.step(held);
        }
    }
    assert!(
        !h.w.borrow().stands("ADAUSDT", true),
        "{:?}",
        h.w.borrow().algos
    );
}

/// Third reading, fault 5: another stop of the long for good leaves the short's alone; taken and not standing is told.
#[test]
fn a_side_the_exchange_refuses_leaves_the_other_guarded() {
    let mut h = held_start(&[(0, true, "100"), (0, false, "100")], &[], |w| {
        w.script = Some(Box::new(|post, path| {
            (post && path.contains("algoOrder") && path.contains("LONG")).then_some((400, -4130))
        }));
    });
    h.step(5_000);
    let mut bare = 0;
    for _ in 0..55_000 {
        h.step(1);
        bare += i32::from(!h.w.borrow().stands("BTCUSDT", false));
    }
    assert!(bare <= 1_500, "the short bare {bare} ms of 55 s");
    assert!(
        h.alarms()
            .iter()
            .any(|a| a.1 == Trouble::Unguarded(Coin(0))),
        "{:?}",
        h.alarms()
    );
}

#[test]
fn a_stop_taken_that_does_not_stand_is_told() {
    let mut h = held_start(&[(0, true, "100")], &[], |w| {
        w.script = Some(Box::new(|post, path| {
            (post && path.contains("algoOrder")).then_some((200, 0))
        }));
    });
    h.skip(130_000);
    assert!(
        h.alarms()
            .iter()
            .any(|a| a.1 == Trouble::Unguarded(Coin(0))),
        "{:?}",
        h.alarms()
    );
}

/// Third reading, fault 7: a stop left over whose cancel answers an unknown code for good closes no other coin.
#[test]
fn a_cancel_refused_for_good_closes_its_coin_alone() {
    let mut h = held_start(&[], &[("s6-1", "ADAUSDT", true)], |w| {
        w.script = Some(Box::new(|post, path| {
            (!post && path.contains("algoOrder")).then_some((400, -1000))
        }));
    });
    h.skip(40_000);
    assert!(h.open(), "{:?}", h.alarms());
    // the entry itself: another coin's goes out, the coin's own stays shut
    let f = h.hands.floor();
    h.act(&order(f + 1, Kind::Entry, 1));
    assert_eq!(h.hands.why_held(OrderId(f + 1)), None, "{:?}", h.answers());
    let Act::Send(mut own) = order(f + 2, Kind::Entry, 1) else {
        unreachable!()
    };
    own.coin = Coin(1);
    h.act(&Act::Send(own));
    assert_eq!(h.hands.why_held(OrderId(f + 2)), Some("resting stop"));
}

/// Fourth reading, N1: what goes on the lane is dead at the exchange before its first try is given up; a close by market keeps
/// its second.
#[test]
fn a_request_of_the_lane_dies_before_it_is_given_up() {
    let mut h = held_start(&[(0, true, "100")], &[("s6-1", "ADAUSDT", true)], |_| {});
    h.step(3_000);
    let f = h.hands.floor();
    h.act(&order(f + 1, Kind::Entry, 1));
    h.step(3_000);
    h.act(&order(f + 2, Kind::Market, 1));
    let w = h.w.borrow();
    for (post, what) in [
        (true, "algoOrder?"),
        (false, "algoOrder?"),
        (true, "countdown"),
    ] {
        let mut of = w
            .rest
            .iter()
            .filter(|r| r.1 == post && r.2.contains(what))
            .peekable();
        assert!(of.peek().is_some(), "none {what} {post}");
        assert!(of.all(|r| r.2.contains("recvWindow=600&")), "{:?}", w.rest);
    }
    let close = &w
        .sent
        .iter()
        .rev()
        .find(|s| s.2.contains("order.place"))
        .unwrap()
        .2;
    assert!(close.contains(r#""recvWindow":1000,"#), "{close}");
}

/// Fourth reading, N2: a stop refused for its stamp goes again as the new time is learned, not a second later.
#[test]
fn a_stop_refused_for_its_stamp_goes_with_the_new_time() {
    let mut refused = 0;
    let mut h = held_start(&[(0, true, "100")], &[], move |w| {
        w.script = Some(Box::new(move |post, path| {
            let stop = post && path.contains("algoOrder");
            refused += u32::from(stop);
            (stop && refused <= 2).then_some((400, -1021))
        }));
    });
    // the bot's clock is 5 s ahead: the time learned moves it
    h.skew = 5_000 * NS_IN_MS;
    for _ in 0..900 {
        h.step(1);
    }
    assert!(
        h.w.borrow().stands("BTCUSDT", true),
        "{:?}",
        h.w.borrow().rest
    );
}

/// The drill of 1 January: the exchange refuses a stop that comes before its own stops have heard of the fill (-4509, 13 ms
/// after it). It goes again within tens of ms and nobody is alarmed.
#[test]
fn a_stop_ahead_of_its_position_goes_again_at_once() {
    let mut refused = 0;
    let mut h = held_start(&[(0, true, "100")], &[], move |w| {
        w.script = Some(Box::new(move |post, path| {
            let stop = post && path.contains("algoOrder");
            refused += u32::from(stop);
            (stop && refused <= 2).then_some((400, -4509))
        }));
    });
    let (mut first, mut stood) = (None, None);
    for ms in 0..3_000 {
        h.step(1);
        if first.is_none() && posts(&h, "algoOrder?algoType") > 0 {
            first = Some(ms);
        }
        if stood.is_none() && h.w.borrow().stands("BTCUSDT", true) {
            stood = Some(ms);
        }
    }
    let bare = stood.expect("no stop") - first.expect("never asked");
    assert!(bare <= 150, "bare {bare} ms after the first refusal");
    assert!(
        !h.alarms()
            .iter()
            .any(|a| a.1 == Trouble::Unguarded(Coin(0))),
        "{:?}",
        h.alarms()
    );
}

/// The drill of 1 January: a countdown that runs out takes the resting stop too. It is off as soon as the entry has filled, and
/// what closes the lot sets none.
#[test]
fn no_countdown_runs_over_a_lot() {
    let mut h = held_start(&[], &[], |_| {});
    h.step(3_000);
    let id = h.hands.floor() + 1;
    h.act(&order(id, Kind::Entry, 1));
    h.step(5);
    h.step(40);
    assert_eq!(posts(&h, "countdownTime=120000&"), 1);
    assert_eq!(posts(&h, "countdownTime=0&"), 0);
    let row = r#"[{"symbol":"BTCUSDT","positionSide":"LONG","positionAmt":"1","entryPrice":"100","updateTime":"#;
    h.w.borrow_mut().lists[2] = format!("{row}{}}}]", T0 + h.ms());
    let ms = h.ms();
    h.stream(event(&text(RUN, id), "NEW", "NEW", [1, 0, 0], 0, ms));
    h.stream(event(
        &text(RUN, id),
        "TRADE",
        "FILLED",
        [1, 1, 1],
        1,
        ms + 1,
    ));
    h.step(1);
    h.act(&order(id + 1, Kind::Take, 1));
    for _ in 0..100 {
        h.step(1);
    }
    assert!(h.w.borrow().stands("BTCUSDT", true));
    assert_eq!(posts(&h, "countdownTime=0&"), 1, "{:?}", h.w.borrow().rest);
    assert_eq!(posts(&h, "countdownTime=120000&"), 1);
}

/// The same refusal for good: told as any bare lot is, and asked ever more rarely.
#[test]
fn a_position_the_stops_never_hear_of_is_told() {
    let mut h = held_start(&[(0, true, "100")], &[], |w| {
        w.script = Some(Box::new(|post, path| {
            (post && path.contains("algoOrder")).then_some((400, -4509))
        }));
    });
    h.skip(5_000);
    assert!(
        h.alarms()
            .iter()
            .any(|a| a.1 == Trouble::Unguarded(Coin(0))),
        "{:?}",
        h.alarms()
    );
    h.skip(55_000);
    let asked = posts(&h, "algoOrder?algoType");
    assert!((8..=20).contains(&asked), "{asked} asked in a minute");
}

/// Fourth reading, fault 5b: a stop answered «taken» that does not stand is found on its coin's list, placed again and told;
/// the other coin's stop is not judged by that list.
#[test]
fn a_stop_that_is_not_on_its_coins_list_is_placed_again() {
    let mut lied = false;
    let mut h = held_start(&[(0, true, "100"), (1, true, "100")], &[], move |w| {
        w.script = Some(Box::new(move |post, path| {
            let hit = !lied && post && path.contains("algoOrder") && path.contains("BTCUSDT");
            lied |= hit;
            hit.then_some((200, 0))
        }));
    });
    for _ in 0..6_000 {
        h.step(1);
    }
    assert!(
        h.w.borrow().stands("BTCUSDT", true) && h.w.borrow().stands("ADAUSDT", true),
        "{:?}",
        h.w.borrow().rest
    );
    assert_eq!(
        h.alarms()
            .iter()
            .filter(|a| a.1 == Trouble::Unguarded(Coin(0)))
            .count(),
        1
    );
    assert!(!h
        .alarms()
        .iter()
        .any(|a| a.1 == Trouble::Unguarded(Coin(1))));
    assert_eq!(posts(&h, "symbol=ADAUSDT&triggerPrice"), 1);
}

/// Third reading, fault 8: a coin whose price nobody told has no stop, and holds up no other coin's.
#[test]
fn a_coin_without_a_price_holds_no_stop_back() {
    let mut h = held_start(&[(0, true, "0"), (1, true, "100")], &[], |_| {});
    h.skip(10_000);
    assert!(h.w.borrow().stands("ADAUSDT", true), "{:?}", h.alarms());
}

/// Third reading, fault 9: a stop that is gone with nothing said is placed again and told.
#[test]
fn a_vanished_stop_is_told() {
    let mut h = held_start(&[(0, true, "100")], &[], |_| {});
    h.skip(30_000);
    assert!(h.w.borrow().stands("BTCUSDT", true));
    h.w.borrow_mut().algos.clear();
    h.calm();
    h.skip(100_000);
    assert!(h.w.borrow().stands("BTCUSDT", true));
    assert!(
        h.alarms()
            .iter()
            .any(|a| a.1 == Trouble::Unguarded(Coin(0))),
        "{:?}",
        h.alarms()
    );
}

/// The verifier's A1: a list of the stops that shows what stood a while ago replaces no good stop, and the stop of a lot that
/// is over is cancelled all the same.
#[test]
fn an_old_list_replaces_no_good_stop() {
    for lag in [300, 1_100, 3_000, 5_000] {
        let mut h = held_start(&[], &[], |w| (w.lag_ms, w.rest_ms) = (lag, 10));
        h.step(3_000);
        h.calm();
        let f = h.hands.floor();
        h.act(&order(f + 1, Kind::Entry, 1));
        h.step(2);
        h.stream(event(
            &text(RUN, f + 1),
            "TRADE",
            "FILLED",
            [1, 1, 1],
            1,
            h.ms(),
        ));
        let mut bare = 0;
        h.step(500);
        let stood = h.w.borrow().algos.clone();
        for _ in 0..180_000 {
            h.step(1);
            bare += i32::from(!h.w.borrow().stands("BTCUSDT", true));
        }
        let ids: Vec<String> = {
            let w = h.w.borrow();
            let posts = w.rest.iter().filter(|r| r.1 && r.2.contains("algoOrder?"));
            let ids = posts.filter_map(|r| r.2.split("clientAlgoId=").nth(1)?.split('&').next());
            ids.map(String::from).collect()
        };
        assert_eq!(bare, 0, "lag {lag}: {:?}", h.w.borrow().rest);
        // at most one new number was tried, and refused for the side's standing stop
        let other = ids.iter().filter(|&id| *id != ids[0]).count();
        assert!(other <= 1, "lag {lag}: {ids:?}");
        assert_eq!(h.w.borrow().algos, stood, "lag {lag}: {ids:?}");
        assert!(bare_alarms(&h).is_empty(), "lag {lag}: {:?}", h.alarms());
        assert_eq!(posts(&h, "algoOpenOrders"), 0);
        h.act(&order(f + 2, Kind::Market, 1));
        h.step(2);
        h.stream(event(
            &text(RUN, f + 2),
            "TRADE",
            "FILLED",
            [1, 1, 1],
            2,
            h.ms(),
        ));
        h.step(15_000);
        assert!(
            !h.w.borrow().stands("BTCUSDT", true),
            "lag {lag}: a stop with no lot"
        );
    }
}

/// A stop the exchange takes and never keeps: after the second time its coin is shut until a list names it, later every coin.
#[test]
fn a_stop_that_is_never_there_shuts_its_coin() {
    let mut h = held_start(&[], &[], |_| {});
    h.step(3_000);
    h.w.borrow_mut().script = Some(Box::new(|post, path| {
        (post && path.contains("algoOrder")).then_some((200, 0))
    }));
    let mut id = h.hands.floor() + 1;
    h.act(&order(id, Kind::Entry, 1));
    h.step(2);
    h.stream(event(
        &text(RUN, id),
        "TRADE",
        "FILLED",
        [1, 1, 1],
        1,
        h.ms(),
    ));
    // why an entry of `coin` would not go now
    let mut why = |h: &mut H, coin: u16| {
        id += 1;
        let Act::Send(mut o) = order(id, Kind::Entry, 1) else {
            unreachable!()
        };
        o.coin = Coin(coin);
        h.act(&Act::Send(o));
        h.hands.why_held(OrderId(id))
    };
    h.skip(30_000);
    // not there twice: shut all the time, for all that each try is answered «taken»
    for _ in 0..60 {
        h.skip(1_000);
        assert_eq!(why(&mut h, 0), Some("resting stop"), "{:?}", h.alarms());
        assert_eq!(why(&mut h, 1), Some("resting stop"), "{:?}", h.alarms());
    }
    // it stands at last: the next list that names it opens
    h.w.borrow_mut().script = None;
    h.skip(30_000);
    assert!(h.w.borrow().stands("BTCUSDT", true));
    assert_eq!(why(&mut h, 1), None, "{:?}", h.alarms());
}

/// The alarms that say a side has no stop.
fn bare_alarms(h: &H) -> Vec<(i64, Trouble)> {
    let alarms = h.alarms().into_iter();
    alarms
        .filter(|a| matches!(a.1, Trouble::Unguarded(_)))
        .collect()
}

/// The verifier's A2: a list answered after it was given up judges nothing asked since.
#[test]
fn a_list_answered_too_late_judges_nothing() {
    let mut h = held_start(&[(0, true, "100"), (1, true, "100")], &[], |_| {});
    let mut late = Vec::new();
    for ms in 0..30_000 {
        h.step(1);
        let mut w = h.w.borrow_mut();
        let now = w.now;
        let stops = |j: &(Ns, Want)| matches!(j.1, Want::Get(List::OpenAlgo, ..));
        // from 900 ms on the stops' lists hang: the first for 12 s, the next for longer
        if let Some(i) = w.queue[1]
            .iter()
            .position(stops)
            .filter(|_| ms > 900 && late.len() < 2)
        {
            let job = w.queue[1].remove(i).unwrap();
            late.push((ms, job.1));
        }
        if late.len() == 2 && ms == late[0].0 + 12_000 {
            w.queue[1].push_front((now, late[0].1));
        }
    }
    assert_eq!(late.len(), 2);
    assert!(bare_alarms(&h).is_empty(), "{:?}", h.alarms());
    assert_eq!(posts(&h, "algoOrder?"), 2, "{:?}", h.w.borrow().rest);
}

/// A dead run's cancel that arrives after the new run has taken its stop up: looked for after a second, not a minute.
#[test]
fn a_stop_taken_up_is_looked_for() {
    let mut h = held_start(&[(0, true, "100")], &[("s6-1", "BTCUSDT", true)], |_| {});
    h.step(500);
    h.w.borrow_mut().algos.clear();
    h.step(3_000);
    assert!(
        h.w.borrow().stands("BTCUSDT", true),
        "{:?}",
        h.w.borrow().rest
    );
}

/// The verifier's A3: a disk that stands still counts as a failed write after a second, and as sound again after a whole one.
#[test]
fn a_disk_that_stands_still_is_seen() {
    use alpha_bot_hands::real::Disk;
    let dir = std::env::temp_dir().join(format!("hands-still-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    // a pipe where the file is written: the write waits for somebody to read it
    let pipe = dir.join("state.tmp");
    let made = std::process::Command::new("mkfifo")
        .arg(&pipe)
        .status()
        .unwrap();
    assert!(made.success());
    let disk = Disk::start(dir.clone(), coins(2)).unwrap();
    let s = saved(None, 0);
    assert!(disk.offer(&s));
    std::thread::sleep(std::time::Duration::from_millis(300));
    assert!(disk.healthy(), "a write is not late at once");
    std::thread::sleep(std::time::Duration::from_millis(1_000));
    let seen = !disk.healthy();
    // let it go: the write into the pipe fails at its sync, the next one makes a whole file
    let mut end = std::fs::File::open(&pipe).unwrap();
    std::fs::remove_file(&pipe).unwrap();
    let mut text = Vec::new();
    std::io::Read::read_to_end(&mut end, &mut text).unwrap();
    assert!(seen, "the disk stood still and was called healthy");
    let from = std::time::Instant::now();
    while !disk.healthy() {
        assert!(from.elapsed().as_secs() < 5);
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_eq!(state::load(&dir, &coins(2)).unwrap(), Some(s));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The requests in their own words, not the short form of `H::sent`.
fn whole_text(h: &H) -> Vec<String> {
    let w = h.w.borrow();
    w.sent.iter().map(|x| x.2.clone()).collect()
}

/// With a key that takes no session a connection is ready by the answer to a signed question, and what follows is signed.
#[test]
fn a_key_without_a_session_signs_each_request() {
    made_key::use_hmac(true);
    let mut h = H::new(None, false);
    h.step(200);
    let asked = whole_text(&h);
    let opening: Vec<&String> = asked
        .iter()
        .filter(|t| t.contains("v2/account.balance"))
        .collect();
    assert_eq!(opening.len(), 2, "{asked:?}");
    assert!(opening
        .iter()
        .all(|t| t.contains("\"signature\":\"") && t.contains("\"apiKey\":\"")));
    assert!(!asked.iter().any(|t| t.contains("session.logon")));
    assert!(h.open(), "{:?}", h.told);
    h.calm();
    let id = h.hands.floor() + 1;
    h.act(&order(id, Kind::Entry, 3));
    let placed = whole_text(&h);
    assert!(
        placed[0].contains("\"method\":\"order.place\"")
            && placed[0].contains("\"signature\":\"")
            && placed[0].contains("\"apiKey\":\""),
        "{placed:?}"
    );
}

/// A refused signature at a connection's opening shuts the entries, says so, and is not asked again.
#[test]
fn a_refused_key_shuts_the_entries() {
    made_key::use_hmac(true);
    let mut h = H::new(None, false);
    h.w.borrow_mut().refuse = [-1022, -1022].into();
    h.skip(5_000);
    assert!(!h.open());
    assert!(
        h.told
            .iter()
            .any(|t| t.1 == Told::Alarm(Trouble::Stop(-1022))),
        "{:?}",
        h.told
    );
    let asked = whole_text(&h);
    let openings = asked.iter().filter(|t| t.contains("v2/account.balance"));
    assert_eq!(openings.count(), 2, "{asked:?}");
}

/// A stamp refused at a connection's opening: the connection is made again and asks again.
#[test]
fn a_late_stamp_at_the_opening_is_asked_again() {
    made_key::use_hmac(true);
    let mut h = H::new(None, false);
    h.w.borrow_mut().refuse = [-1021, -1021].into();
    h.skip(15_000);
    let asked = whole_text(&h);
    let openings = asked.iter().filter(|t| t.contains("v2/account.balance"));
    assert_eq!(openings.count(), 4, "{asked:?}");
    assert!(h.open(), "{:?}", h.told);
}

/// A first request refused for too many requests: asked again when the exchange's hold is over, not a second later.
#[test]
fn a_held_opening_waits_for_the_hold() {
    made_key::use_hmac(true);
    let mut h = H::new(None, false);
    h.w.borrow_mut().refuse = [-1003, -1003].into();
    h.skip(3_000);
    let openings = |h: &H| {
        let asked = whole_text(h);
        asked
            .iter()
            .filter(|t| t.contains("v2/account.balance"))
            .count()
    };
    assert_eq!(openings(&h), 2, "{:?}", h.told);
    h.skip(70_000);
    assert_eq!(openings(&h), 4);
    assert!(h.open(), "{:?}", h.told);
}

/// A lot of one coin long, its stop standing, against an exchange that takes no number twice.
fn a_lot_with_its_stop(lag: i64) -> H {
    let mut h = held_start(&[], &[], |w| {
        (w.once, w.lag_ms, w.rest_ms) = (true, lag, 10);
    });
    h.step(3_000);
    h.calm();
    let id = h.hands.floor() + 1;
    h.act(&order(id, Kind::Entry, 1));
    h.step(2);
    h.stream(event(
        &text(RUN, id),
        "TRADE",
        "FILLED",
        [1, 1, 1],
        1,
        h.ms(),
    ));
    h.step(300);
    assert!(h.w.borrow().stands("BTCUSDT", true));
    h
}

/// Ms of the next minute without a stop.
fn bare_ms(h: &mut H) -> i32 {
    (0..60_000)
        .map(|_| {
            h.step(1);
            i32::from(!h.w.borrow().stands("BTCUSDT", true))
        })
        .sum()
}

/// The verifier's fault 1 (stops-2): a stop gone whose number is spent (-4116) goes under a new one at once, and is told.
#[test]
fn a_gone_stop_with_a_spent_number_is_put_back_at_once() {
    let mut h = a_lot_with_its_stop(0);
    h.w.borrow_mut().algos.clear();
    let bare = bare_ms(&mut h);
    assert!(bare < 2_000, "bare {bare} ms: {:?}", h.w.borrow().rest);
    assert_eq!(bare_alarms(&h).len(), 1, "{:?}", h.alarms());
}

/// The same answer from an old list of a stop that stands: the new number is refused (-4130), nothing is replaced or told.
#[test]
fn a_spent_number_of_a_standing_stop_replaces_nothing() {
    let mut h = a_lot_with_its_stop(3_000);
    let stood = h.w.borrow().algos.clone();
    assert_eq!(bare_ms(&mut h), 0);
    assert_eq!(h.w.borrow().algos, stood);
    assert!(bare_alarms(&h).is_empty(), "{:?}", h.alarms());
    assert_eq!(posts(&h, "algoOpenOrders"), 0);
}

/// Another's close-all in the place of a gone stop of ours: ours is put back, and it is told.
#[test]
fn anothers_stop_does_not_pass_for_a_spent_one() {
    let mut h = a_lot_with_its_stop(0);
    h.w.borrow_mut().algos = vec![("web-1".into(), "BTCUSDT".into(), true)];
    h.step(60_000);
    let algos = h.w.borrow().algos.clone();
    assert!(
        algos.len() == 1 && algos[0].0 != "web-1",
        "{algos:?} {:?}",
        h.w.borrow().rest
    );
    assert!(!bare_alarms(&h).is_empty(), "{:?}", h.alarms());
}

/// The deciding thread writes to no stream: a held terminal would stop it, and the guard would sell. Its words go to the log's
/// thread (`Told`); the threads of `real.rs` may write.
#[test]
fn the_deciding_thread_writes_to_no_stream() {
    for (file, source) in [
        ("lib", include_str!("../src/lib.rs")),
        ("stops", include_str!("../src/stops.rs")),
        ("start", include_str!("../src/start.rs")),
        ("ledger", include_str!("../src/ledger.rs")),
        ("lane", include_str!("../src/lane.rs")),
        ("link", include_str!("../src/link.rs")),
        ("pulse", include_str!("../src/pulse.rs")),
        ("rig", include_str!("../src/rig.rs")),
        ("dummy", include_str!("../src/dummy.rs")),
        ("trigger", include_str!("../src/trigger.rs")),
    ] {
        for word in ["say!", "println!", "eprint", "stderr()", "stdout()"] {
            assert!(!source.contains(word), "{file}.rs has {word}");
        }
    }
}

// TK-1129: the dummies (`kb/task/TK-1129/dummies.md`) and the margin alarm of a coin outside the pool.

/// A dummy of `coin` for the lot side `lot` at a print of 100 $.
fn dummy(h: &mut H, coin: u16, lot: Side, view: Result<(i64, i64), &'static str>) {
    let now = h.tick();
    h.hands
        .dummy(Coin(coin), lot, Moment::Stick, T0 + h.ms(), view, now);
    let ms = h.ms();
    while let Some(t) = h.hands.told() {
        h.told.push((ms, t));
    }
}

const AT_100: Result<(i64, i64), &str> = Ok((100 * E8, 5 * E8));

fn shots(h: &H) -> Vec<Shot> {
    h.told
        .iter()
        .filter_map(|(_, t)| match t {
            Told::Dummy(s) => Some(*s),
            _ => None,
        })
        .collect()
}

fn whys(h: &H) -> Vec<&'static str> {
    shots(h).iter().map(|s| s.why).collect()
}

/// The text of the request `n` back from the last.
fn last_text(h: &H, back: usize) -> String {
    let w = h.w.borrow();
    w.sent.iter().rev().nth(back).unwrap().2.clone()
}

#[test]
fn a_dummy_goes_by_the_other_connection_far_from_the_market_and_is_written_down() {
    let mut h = H::start(None, true);
    h.calm();
    h.hands.dummies(10, 0);
    h.hands.dummy_offset(7);
    // a falling stick: a sale of a short, 3 % above
    dummy(&mut h, 0, Side::Long, AT_100);
    assert_eq!(h.sent(0).len(), 1, "{:?}", h.sent(0));
    assert!(h.sent(0)[0].ends_with("c1 d1"), "{:?}", h.sent(0));
    let text = last_text(&h, 0);
    for part in [
        format!(r#""newClientOrderId":"d{RUN}-1""#),
        r#""newOrderRespType":"RESULT""#.into(),
        r#""positionSide":"SHORT""#.into(),
        r#""price":"103.00""#.into(),
        r#""quantity":"0.050""#.into(),
        r#""side":"SELL""#.into(),
        r#""timeInForce":"IOC""#.into(),
        r#""type":"LIMIT""#.into(),
    ] {
        assert!(text.contains(&part), "{part} in {text}");
    }
    assert!(h.named("BTCUSDT"), "the guard was not told of the coin");
    // a rising one: a buy of a long, 3 % below
    dummy(&mut h, 1, Side::Short, AT_100);
    let text = last_text(&h, 0);
    for part in [
        r#""positionSide":"LONG""#,
        r#""price":"97.00""#,
        r#""quantity":"0.052""#,
        r#""side":"BUY""#,
        r#""symbol":"ADAUSDT""#,
    ] {
        assert!(text.contains(part), "{part} in {text}");
    }
    let client = format!("d{RUN}-1");
    h.api(1, ok("d1", result(&client, "EXPIRED", 1, 0, 205)));
    h.stream(event(&client, "NEW", "NEW", [1, 0, 0], 0, 204));
    h.stream(event(&client, "EXPIRED", "EXPIRED", [1, 0, 0], 0, 205));
    h.step(2);
    let first = shots(&h).into_iter().find(|s| s.coin == Coin(0)).unwrap();
    assert_eq!(
        (first.why, first.status, first.conn, first.side),
        ("", "expired", 1, Side::Short)
    );
    assert_eq!((first.ack_ms, first.stream_ms), (T0 + 205, T0 + 205));
    assert_eq!(first.offset_ns, 7);
    assert!(first.sent_ns > 0 && first.answer_ns >= first.sent_ns);
    assert!(h.answers().is_empty(), "the core heard of a dummy");
    assert!(h.alarms().is_empty(), "{:?}", h.alarms());
    assert!(h.open(), "a dummy's events shut the entries");
    // the other had no word at all: written down after three seconds
    h.step(3_100);
    let second = shots(&h).into_iter().find(|s| s.coin == Coin(1)).unwrap();
    assert_eq!(second.status, "unanswered");
}

#[test]
fn a_dummy_keeps_its_pace_its_cap_and_off_our_coins() {
    let mut h = H::start(None, false);
    h.calm();
    h.hands.dummies(2, 0);
    dummy(&mut h, 0, Side::Long, Err("pool"));
    dummy(&mut h, 0, Side::Long, AT_100);
    dummy(&mut h, 0, Side::Long, AT_100);
    // a real order of the other coin a moment ago
    h.act(&order(41, Kind::Entry, 3));
    dummy(&mut h, 0, Side::Long, AT_100);
    h.conn(1, |c| c.cut = true);
    h.step(1);
    dummy(&mut h, 1, Side::Long, AT_100);
    h.step(200);
    dummy(&mut h, 1, Side::Long, AT_100);
    dummy(&mut h, 1, Side::Long, AT_100);
    assert_eq!(
        whys(&h)[..4],
        ["pool", "coin pace", "lot", "no second connection"],
        "{:?}",
        h.sent(0)
    );
    assert_eq!(whys(&h).last(), Some(&"day cap"), "{:?}", whys(&h));
    let dummies = h.sent(0).iter().filter(|t| t.contains(" d")).count();
    assert_eq!(dummies, 2, "{:?}", h.sent(0));
}

#[test]
fn no_dummy_within_a_second_of_a_real_order() {
    let mut h = H::start(None, false);
    h.hands.dummies(10, 0);
    h.act(&order(41, Kind::Entry, 3));
    // the entry is gone: no lot and no order, only the second
    h.api(0, error("n41", 400, -2010));
    h.step(2);
    h.calm();
    dummy(&mut h, 0, Side::Long, AT_100);
    h.step(1_000);
    dummy(&mut h, 0, Side::Long, AT_100);
    assert_eq!(whys(&h), ["real order"]);
    assert_eq!(h.sent(0).iter().filter(|t| t.contains(" d")).count(), 1);
}

#[test]
fn a_dummy_that_fills_is_sold_at_once_and_ends_the_dummies() {
    let mut h = H::start(None, false);
    h.calm();
    h.hands.dummies(10, 0);
    dummy(&mut h, 0, Side::Long, AT_100);
    let client = format!("d{RUN}-1");
    // the account's word may come before the order's
    let t = T0 + h.ms();
    h.stream(format!(
        r#"{{"e":"ACCOUNT_UPDATE","E":{t},"T":{t},"a":{{"P":[{{"s":"BTCUSDT","pa":"-1","ps":"SHORT","ep":"103"}}]}}}}"#
    ));
    h.stream(event(&client, "TRADE", "FILLED", [1, 1, 1], 5, 205));
    h.api(1, ok("d1", result(&client, "FILLED", 1, 1, 205)));
    h.step(5);
    let mut sales: Vec<String> = h.w.borrow().sent.iter().map(|s| s.2.clone()).collect();
    sales.retain(|t| t.contains(&format!("dc{RUN}-1")));
    assert_eq!(sales.len(), 1, "{:?}", h.sent(0));
    for part in [
        r#""positionSide":"SHORT""#,
        r#""quantity":"1.000""#,
        r#""side":"BUY""#,
        r#""type":"MARKET""#,
    ] {
        assert!(sales[0].contains(part), "{part} in {}", sales[0]);
    }
    assert!(h.words().is_empty(), "the core was told: {:?}", h.words());
    assert!(h.answers().is_empty());
    assert_eq!(h.alarms().iter().map(|a| a.1).collect::<Vec<_>>(), {
        vec![Trouble::DummyFilled(Coin(0))]
    });
    assert_eq!(shots(&h).first().map(|s| s.status), Some("filled"));
    h.step(11_000);
    h.told.clear();
    dummy(&mut h, 1, Side::Long, AT_100);
    assert_eq!(whys(&h), ["off"]);
}

#[test]
fn two_refusals_in_a_row_end_the_dummies() {
    let mut h = H::start(None, false);
    h.calm();
    h.hands.dummies(10, 0);
    dummy(&mut h, 0, Side::Long, AT_100);
    h.api(1, error("d1", 400, -2010));
    h.step(2);
    assert!(h.alarms().is_empty(), "{:?}", h.alarms());
    dummy(&mut h, 1, Side::Long, AT_100);
    h.api(1, error("d2", 400, -4164));
    h.step(2);
    assert_eq!(h.alarms().iter().map(|a| a.1).collect::<Vec<_>>(), {
        vec![Trouble::DummiesOff(Coin(1))]
    });
    h.step(11_000);
    h.told.clear();
    dummy(&mut h, 0, Side::Long, AT_100);
    assert_eq!(whys(&h), ["off"]);
}

/// With no `dummies` setting nothing goes and nothing is told; with it the real order's bytes are the same.
#[test]
fn without_the_setting_there_is_no_byte_of_a_dummy() {
    let run = |most: Option<u32>| {
        let mut h = H::start(None, true);
        h.calm();
        if let Some(most) = most {
            h.hands.dummies(most, 0);
        }
        dummy(&mut h, 1, Side::Long, AT_100);
        h.act(&order(41, Kind::Entry, 3));
        h.step(20);
        let w = h.w.borrow();
        let sent: Vec<String> = w.sent.iter().map(|s| s.2.clone()).collect();
        // the record of real orders is told with or without the setting
        let told = h.told.iter().filter(|t| !matches!(t.1, Told::Order(_)));
        (sent, told.count())
    };
    let (off, told_off) = run(None);
    let (zero, _) = run(Some(0));
    let (on, _) = run(Some(10));
    let real = |v: &[String]| -> Vec<String> {
        let real = v.iter().filter(|t| !t.starts_with(r#"{"id":"d"#));
        real.cloned().collect()
    };
    assert_eq!(off, zero);
    assert_eq!(real(&on), off);
    assert_eq!(on.len(), off.len() + 1);
    assert_eq!(told_off, 0);
}

/// A coin outside the bot's pool raises no margin alarm; a pooled one after it still does.
#[test]
fn a_coin_outside_the_pool_raises_no_mode_alarm() {
    let none = r#"[]"#;
    for (pooled, alarm) in [
        ([false, true], Some(Coin(1))),
        ([true, true], Some(Coin(0))),
        ([false, false], None),
    ] {
        let mut h = H::new(None, false);
        h.w.borrow_mut().lists[5] = none.into();
        h.hands.pool_later();
        h.step(200);
        assert!(h.alarms().is_empty(), "before the pool: {:?}", h.alarms());
        for (i, &p) in pooled.iter().enumerate() {
            h.hands.pool(Coin(u16::try_from(i).unwrap()), p);
        }
        h.hands.pool_known();
        h.step(1);
        let told: Vec<Trouble> = h.alarms().iter().map(|a| a.1).collect();
        let mode: Vec<Trouble> = alarm.map(Trouble::Mode).into_iter().collect();
        assert_eq!(told, mode, "{pooled:?}");
    }
}

/// The exchange holds a dummy for seconds: its connection stays good, and the account's word alone sells what it bought.
#[test]
fn a_dummy_held_for_seconds_shuts_no_connection_and_its_fill_is_not_lost() {
    let mut h = H::start(None, false);
    h.calm();
    h.hands.dummies(10, 0);
    dummy(&mut h, 0, Side::Long, AT_100);
    h.step(4_500);
    assert!(h.alarms().is_empty(), "{:?}", h.alarms());
    let t = T0 + h.ms();
    h.stream(format!(
        r#"{{"e":"ACCOUNT_UPDATE","E":{t},"T":{t},"a":{{"P":[{{"s":"BTCUSDT","pa":"-1","ps":"SHORT","ep":"103"}}]}}}}"#
    ));
    h.step(1);
    let sale = format!("dc{RUN}-1");
    let sales =
        h.w.borrow()
            .sent
            .iter()
            .filter(|s| s.2.contains(&sale))
            .count();
    assert_eq!(sales, 1, "{:?}", h.sent(0));
    assert!(h.words().is_empty(), "the core was told: {:?}", h.words());
    assert_eq!(h.alarms().iter().map(|a| a.1).collect::<Vec<_>>(), {
        vec![Trouble::DummyFilled(Coin(0))]
    });
}

#[test]
fn a_dummy_refused_for_its_margin_shuts_no_entry() {
    let mut h = H::start(None, false);
    h.calm();
    h.hands.dummies(10, 0);
    dummy(&mut h, 0, Side::Long, AT_100);
    h.api(1, error("d1", 400, -2019));
    h.step(2);
    assert!(h.alarms().is_empty(), "{:?}", h.alarms());
    assert!(h.open(), "a dummy's refusal shut the entries");
}

/// The account's word of a filled dummy's position may come after the two seconds an empty one is kept.
#[test]
fn a_late_word_of_a_filled_dummy_shows_the_core_no_lot() {
    let mut h = H::start(None, false);
    h.calm();
    h.hands.dummies(10, 0);
    dummy(&mut h, 0, Side::Long, AT_100);
    let client = format!("d{RUN}-1");
    h.api(1, ok("d1", result(&client, "FILLED", 1, 1, 205)));
    h.step(3_000);
    let t = T0 + h.ms();
    h.stream(format!(
        r#"{{"e":"ACCOUNT_UPDATE","E":{t},"T":{t},"a":{{"P":[{{"s":"BTCUSDT","pa":"-1","ps":"SHORT","ep":"103"}}]}}}}"#
    ));
    h.step(1);
    assert!(h.words().is_empty(), "the core was told: {:?}", h.words());
}

/// A word that nothing is held is the core's, a dummy in the air or not: a stop may have closed a lot there.
#[test]
fn a_word_of_nothing_held_is_not_hidden_behind_a_dummy() {
    let mut h = H::start(None, false);
    h.calm();
    h.hands.dummies(10, 0);
    dummy(&mut h, 0, Side::Long, AT_100);
    let t = T0 + h.ms();
    h.stream(format!(
        r#"{{"e":"ACCOUNT_UPDATE","E":{t},"T":{t},"a":{{"P":[{{"s":"BTCUSDT","pa":"0","ps":"SHORT","ep":"0"}}]}}}}"#
    ));
    h.step(1);
    let words: Vec<i64> = h.words().iter().map(|w| w.1).collect();
    assert_eq!(words, [0]);
}

// TK-1129: the trigger dummies (`kb/task/TK-1129/dummies.md`).

/// A coin that fell from 105 to 100 and stands at 100.5: the stop to buy at 102, the limit 97.
fn fall() -> Fall {
    Fall {
        side: Side::Long,
        reference: 105 * E8,
        extreme: 100 * E8,
        last: 100 * E8 + E8 / 2,
        min_usd: 5 * E8,
    }
}

fn trigger(h: &mut H, coin: u16) {
    let now = h.tick();
    h.hands.trigger(Coin(coin), fall(), T0 + h.ms(), now);
    let ms = h.ms();
    while let Some(t) = h.hands.told() {
        h.told.push((ms, t));
    }
}

fn trig_shots(h: &H) -> Vec<TrigShot> {
    h.told
        .iter()
        .filter_map(|(_, t)| match t {
            Told::Trigger(s) => Some(*s),
            _ => None,
        })
        .collect()
}

fn first_n() -> u32 {
    trigger::FIRST + 1
}

/// The requests of trigger dummies the lane of what rests has carried: the `POST`s or the `DELETE`s.
fn lane_said(h: &H, post: bool) -> Vec<String> {
    let w = h.w.borrow();
    let ours = |r: &&(i64, bool, String)| r.1 == post && r.2.contains(&format!("=dt{RUN}-"));
    w.rest.iter().filter(ours).map(|r| r.2.clone()).collect()
}

fn sent_with(h: &H, part: &str) -> usize {
    let w = h.w.borrow();
    w.sent.iter().filter(|s| s.2.contains(part)).count()
}

fn algo(state: &str, ai: &str, ms: i64) -> String {
    let t = T0 + ms;
    format!(
        r#"{{"e":"ALGO_UPDATE","E":{t},"T":{t},"o":{{"s":"BTCUSDT","caid":"dt{RUN}-{}","X":"{state}","ai":"{ai}","rm":""}}}}"#,
        first_n()
    )
}

#[test]
fn a_trigger_dummy_is_triggered_and_expires_and_is_written_down() {
    let mut h = H::start(None, true);
    h.calm();
    h.hands.trigger_dummies(5, 0);
    h.w.borrow_mut().exchange = true;
    trigger(&mut h, 0);
    h.step(50);
    assert_eq!(h.sent(0).len(), 0, "{:?}", h.sent(0));
    let text = lane_said(&h, true).pop().unwrap();
    // the door and the signing of the resting stop: a signed POST to /fapi/v1/algoOrder
    for part in [
        "/fapi/v1/algoOrder?".to_string(),
        "algoType=CONDITIONAL&".into(),
        format!("clientAlgoId=dt{RUN}-{}&", first_n()),
        "positionSide=LONG&side=BUY&symbol=BTCUSDT&".into(),
        "price=97.00&quantity=0.052&triggerPrice=102.00&".into(),
        "timeInForce=IOC&type=STOP&workingType=CONTRACT_PRICE&".into(),
    ] {
        assert!(text.contains(&part), "{part} in {text}");
    }
    assert!(h.named("BTCUSDT"), "the guard was not told of the coin");
    h.stream(algo("NEW", "", 204));
    h.stream(algo("TRIGGERED", "9001", 300));
    let client = format!("dt{RUN}-{}", first_n());
    h.stream(event(&client, "NEW", "NEW", [1, 0, 0], 0, 301));
    h.stream(event(&client, "EXPIRED", "EXPIRED", [1, 0, 0], 0, 302));
    h.step(3_000);
    let last = *trig_shots(&h).last().unwrap();
    assert_eq!((last.why, last.status), ("", "expired"));
    assert_eq!(
        (
            last.new_ms,
            last.triggered_ms,
            last.order_ms,
            last.expired_ms
        ),
        (T0 + 204, T0 + 300, T0 + 301, T0 + 302)
    );
    assert!(last.reply_ns > 0);
    assert!(lane_said(&h, false).is_empty());
    assert!(h.words().is_empty() && h.answers().is_empty() && h.alarms().is_empty());
    assert!(h.open(), "a trigger dummy's events shut the entries");
}

#[test]
fn one_never_triggered_is_cancelled_after_two_seconds_and_a_refused_one_shuts_nothing() {
    let mut h = H::start(None, false);
    h.calm();
    h.hands.trigger_dummies(5, 0);
    h.w.borrow_mut().exchange = true;
    trigger(&mut h, 0);
    h.step(1_900);
    assert!(lane_said(&h, false).is_empty());
    h.step(200);
    assert_eq!(lane_said(&h, false).len(), 1);
    assert_eq!(trig_shots(&h).last().map(|s| s.status), Some("canceled"));
    // another coin: the exchange refuses one that would trigger at once, and that is no fault
    h.calm();
    h.w.borrow_mut().script = Some(Box::new(|_, _| Some((400, -2021))));
    trigger(&mut h, 1);
    h.step(50);
    let last = *trig_shots(&h).last().unwrap();
    assert_eq!((last.status, last.code), ("refused", -2021));
    assert!(h.alarms().is_empty(), "{:?}", h.alarms());
    assert!(h.open(), "a trigger dummy's refusal shut the entries");
}

#[test]
fn a_real_entry_of_the_coin_wins_and_a_foreign_lot_shuts_the_triggers() {
    let mut h = H::start(None, false);
    h.calm();
    h.hands.trigger_dummies(5, 0);
    h.w.borrow_mut().exchange = true;
    trigger(&mut h, 0);
    h.calm();
    h.act(&order(1, Kind::Entry, 1));
    assert_eq!(sent_with(&h, "order.place"), 1, "{:?}", h.sent(0));
    h.step(100);
    assert_eq!(lane_said(&h, false).len(), 1);
    // its fill is the core's: nothing is sold as a dummy's
    let t = T0 + h.ms();
    h.stream(format!(
        r#"{{"e":"ACCOUNT_UPDATE","E":{t},"T":{t},"a":{{"P":[{{"s":"BTCUSDT","pa":"1","ps":"LONG","ep":"100"}}]}}}}"#
    ));
    h.step(5);
    assert_eq!(sent_with(&h, &format!("dc{RUN}")), 0);
    assert!(h.alarms().is_empty(), "{:?}", h.alarms());

    let mut h = H::start(None, false);
    h.calm();
    h.hands.trigger_dummies(5, 0);
    h.w.borrow_mut().exchange = true;
    trigger(&mut h, 0);
    let t = T0 + h.ms();
    h.stream(format!(
        r#"{{"e":"ACCOUNT_UPDATE","E":{t},"T":{t},"a":{{"P":[{{"s":"BTCUSDT","pa":"1","ps":"LONG","ep":"100"}}]}}}}"#
    ));
    h.step(100);
    let off = Trouble::DummiesOff(Coin(0));
    assert!(h.alarms().iter().any(|a| a.1 == off), "{:?}", h.alarms());
    assert_eq!(
        sent_with(&h, &format!("dc{RUN}")),
        0,
        "a foreign lot was sold"
    );
    assert_eq!(lane_said(&h, false).len(), 1);
    trigger(&mut h, 1);
    assert_eq!(trig_shots(&h).last().map(|s| s.why), Some("off"));
}

#[test]
fn without_the_trigger_setting_there_is_no_byte_of_one() {
    let mut h = H::start(None, false);
    h.calm();
    let now = h.tick();
    assert!(!h.hands.trigger_due(Coin(0), now));
    trigger(&mut h, 0);
    assert!(
        h.sent(0).is_empty() && trig_shots(&h).is_empty(),
        "{:?}",
        h.sent(0)
    );
}

// ---- the lot's own stops (`own_stop`, В-410; TK-1129) ----

fn own_order(id: u32, qty: i64) -> Act {
    order(id, Kind::OwnStop, qty)
}

/// The hands with the setting on, an entry of 3 coins gone and its stop of 1: (hands, entry, stop).
fn with_an_own_stop(kind: OwnStop) -> (H, u32, u32) {
    let mut h = H::new(None, false);
    h.w.borrow_mut().exchange = true;
    h.step(200);
    h.calm();
    h.hands.own_stop(Some(kind));
    let entry = h.hands.floor() + 1;
    h.act(&order(entry, Kind::Entry, 3));
    h.act(&own_order(entry + 1, 1));
    h.step(30);
    (h, entry, entry + 1)
}

fn own_algo(id: u32, state: &str, ms: i64) -> String {
    let t = T0 + ms;
    format!(
        r#"{{"e":"ALGO_UPDATE","E":{t},"T":{t},"o":{{"s":"BTCUSDT","caid":"r{RUN}-{id}","X":"{state}","ai":"7","rm":""}}}}"#
    )
}

/// The requests about own stops: the `POST`s or the `DELETE`s.
fn own_said(h: &H, post: bool) -> Vec<String> {
    let w = h.w.borrow();
    let ours = |r: &&(i64, bool, String)| r.1 == post && r.2.contains(&format!("=r{RUN}-"));
    w.rest.iter().filter(ours).map(|r| r.2.clone()).collect()
}

fn own_answers(h: &H, id: u32) -> Vec<Said> {
    let all = h.answers().into_iter();
    all.filter_map(|a| (a.1 == id).then_some(a.2)).collect()
}

fn own_ends(h: &H) -> Vec<&'static str> {
    h.told
        .iter()
        .filter_map(|(_, t)| match t {
            Told::Own(s) => Some(s.status),
            _ => None,
        })
        .collect()
}

#[test]
fn an_own_stop_goes_by_the_resting_stops_door_and_the_streams_words_are_told() {
    let (mut h, _, id) = with_an_own_stop(OwnStop::Limit);
    let text = own_said(&h, true).pop().expect("no POST");
    for part in [
        "/fapi/v1/algoOrder?".to_string(),
        "algoType=CONDITIONAL&".into(),
        format!("clientAlgoId=r{RUN}-{id}&"),
        "positionSide=LONG&side=SELL&symbol=BTCUSDT&".into(),
        "price=100".into(),
        "quantity=1".into(),
        "triggerPrice=100".into(),
        "type=STOP&workingType=CONTRACT_PRICE&".into(),
        "recvWindow=".into(),
    ] {
        assert!(text.contains(&part), "{part} in {text}");
    }
    assert!(own_answers(&h, id).is_empty(), "the 200 says nothing");
    h.stream(own_algo(id, "NEW", 300));
    h.stream(own_algo(id, "TRIGGERED", 400));
    h.step(5);
    assert_eq!(own_answers(&h, id), [Said::Accepted, Said::Triggered]);
}

#[test]
fn an_own_market_stop_has_no_price() {
    let (h, _, _) = with_an_own_stop(OwnStop::Market);
    let text = own_said(&h, true).pop().expect("no POST");
    assert!(text.contains("type=STOP_MARKET&"), "{text}");
    assert!(!text.contains("&price="), "{text}");
}

#[test]
fn a_stop_touched_with_nothing_held_is_over_with_all_it_had() {
    let (mut h, _, id) = with_an_own_stop(OwnStop::Market);
    h.stream(own_algo(id, "NEW", 300));
    h.stream(own_algo(id, "REJECTED", 400));
    h.step(5);
    assert_eq!(
        own_answers(&h, id),
        [Said::Accepted, Said::Cancelled { left: E8 }]
    );
    assert_eq!(own_ends(&h), ["rejected"]);
}

#[test]
fn the_cancel_of_a_stop_goes_by_delete_and_a_429_is_waited_out() {
    let (mut h, _, id) = with_an_own_stop(OwnStop::Market);
    let mut refused = false;
    h.w.borrow_mut().script = Some(Box::new(move |post, _| {
        (!post && !std::mem::replace(&mut refused, true)).then_some((429, -1003))
    }));
    let cancel = Act::Cancel {
        coin: Coin(0),
        id: OrderId(id),
        sig_ms: T0,
    };
    h.act(&cancel);
    h.step(20);
    assert_eq!(own_said(&h, false).len(), 1);
    // the exchange said to stay away: said again by the core, nothing leaves
    h.act(&cancel);
    h.step(20);
    assert_eq!(own_said(&h, false).len(), 1, "sent during the pause");
    h.skip(130_000);
    h.act(&cancel);
    h.step(20);
    assert_eq!(own_said(&h, false).len(), 2);
    assert_eq!(own_answers(&h, id), [Said::Cancelled { left: E8 }]);
}

#[test]
fn unknown_order_to_a_stops_cancel_says_it_has_fired_and_twice_says_it_is_gone() {
    let (mut h, _, id) = with_an_own_stop(OwnStop::Market);
    h.w.borrow_mut().owns.clear();
    let cancel = Act::Cancel {
        coin: Coin(0),
        id: OrderId(id),
        sig_ms: T0,
    };
    h.act(&cancel);
    h.step(20);
    assert_eq!(own_answers(&h, id), [Said::Rejected { code: -2011 }]);
    assert!(own_ends(&h).is_empty());
    h.step(1_100);
    h.act(&cancel);
    h.step(20);
    assert_eq!(
        own_answers(&h, id).last(),
        Some(&Said::Cancelled { left: E8 })
    );
    assert_eq!(own_ends(&h), ["gone"]);
}

#[test]
fn a_dead_runs_own_stop_is_cancelled_at_the_start() {
    let mut h = H::new(None, false);
    {
        let mut w = h.w.borrow_mut();
        w.exchange = true;
        w.algos.push(("r3-5".into(), "BTCUSDT".into(), true));
    }
    h.step(500);
    let sent: Vec<String> = {
        let w = h.w.borrow();
        let ours = |r: &&(i64, bool, String)| !r.1 && r.2.contains("clientAlgoId=r3-5&");
        w.rest.iter().filter(ours).map(|r| r.2.clone()).collect()
    };
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert!(h.w.borrow().algos.is_empty());
}

#[test]
fn without_the_setting_no_own_stop_leaves() {
    let mut h = H::new(None, false);
    h.w.borrow_mut().exchange = true;
    h.step(200);
    h.calm();
    let entry = h.hands.floor() + 1;
    h.act(&order(entry, Kind::Entry, 3));
    h.act(&own_order(entry + 1, 1));
    h.step(30);
    assert!(own_said(&h, true).is_empty());
    assert_eq!(own_answers(&h, entry + 1), [Said::Rejected { code: 0 }]);
}

#[test]
fn a_timeout_to_a_stops_post_is_no_refusal() {
    let mut h = H::new(None, false);
    h.w.borrow_mut().exchange = true;
    h.step(200);
    h.calm();
    h.w.borrow_mut().script = Some(Box::new(|post, path| {
        (post && path.contains(&format!("=r{RUN}-"))).then_some((408, -1007))
    }));
    h.hands.own_stop(Some(OwnStop::Market));
    let entry = h.hands.floor() + 1;
    h.act(&order(entry, Kind::Entry, 3));
    h.act(&own_order(entry + 1, 1));
    h.step(30);
    assert_eq!(own_said(&h, true).len(), 1);
    assert!(
        own_answers(&h, entry + 1).is_empty(),
        "the exchange may have taken it"
    );
    assert!(own_ends(&h).is_empty());
}

/// `n` prints of `coin` in this millisecond, falling from 101 to 100, then what the live path asks of a crowd.
fn crowd(h: &mut H, coin: u16, n: u32) {
    let (t, now) = (T0 + h.ms(), h.tick());
    for i in 0..n {
        let px = if i == 0 { 101 * E8 } else { 100 * E8 };
        // each the other side's: none is joined to the one before
        h.hands.crowd_print(Coin(coin), t, px, i % 2 == 0);
    }
    if h.hands.crowd_due(Coin(coin), now) {
        h.hands.crowd_dummy(Coin(coin), AT_100, now);
    }
    let ms = h.ms();
    while let Some(t) = h.hands.told() {
        h.told.push((ms, t));
    }
}

/// The crowd dummies that left: (coin, prints of the window).
fn crowded(h: &mut H) -> Vec<(u16, u32)> {
    h.step(3_100);
    let mut all: Vec<Shot> = shots(h);
    h.told.clear();
    all.retain(|s| s.why.is_empty() && s.moment == Moment::Crowd);
    let seen = |s: &Shot| (s.coin.0, s.aggs_10ms.unwrap_or(0));
    all.iter().map(seen).collect()
}

fn crowd_hands(most: u32) -> H {
    let mut h = H::start(None, false);
    h.calm();
    h.hands.crowd_dummies(most, &[]);
    h
}

#[test]
fn a_crowd_dummy_goes_once_at_each_level_and_keeps_its_pace() {
    let mut h = crowd_hands(200);
    crowd(&mut h, 0, 294);
    assert!(h.sent(0).is_empty(), "{:?}", h.sent(0));
    h.step(20);
    crowd(&mut h, 0, 295);
    // a fall of the window: sold 3 % above, as at a falling stick
    let text = last_text(&h, 0);
    for part in [
        r#""positionSide":"SHORT""#,
        r#""side":"SELL""#,
        r#""price":"103.00""#,
    ] {
        assert!(text.contains(part), "{part} in {text}");
    }
    // one in all in a second
    crowd(&mut h, 1, 295);
    assert_eq!(h.sent(0).len(), 1, "{:?}", h.sent(0));
    assert_eq!(crowded(&mut h), [(0, 295)]);
    crowd(&mut h, 1, 295);
    assert_eq!(crowded(&mut h), [(1, 295)]);
    // the coin's minute
    crowd(&mut h, 0, 661);
    assert!(crowded(&mut h).is_empty());
    h.skip(60_000);
    // it has had a low one: the next is a high one
    crowd(&mut h, 0, 400);
    assert!(crowded(&mut h).is_empty());
    crowd(&mut h, 0, 661);
    assert_eq!(crowded(&mut h), [(0, 661)]);
}

#[test]
fn a_crowd_dummy_keeps_its_half_of_the_day_and_its_hour() {
    let mut h = crowd_hands(2);
    crowd(&mut h, 0, 295);
    assert_eq!(crowded(&mut h), [(0, 295)]);
    // `most / 12` an hour, one at least
    crowd(&mut h, 1, 661);
    assert!(crowded(&mut h).is_empty());
    h.skip(3_600_000);
    // the low half of the day is used, the high one is not
    crowd(&mut h, 1, 295);
    assert!(crowded(&mut h).is_empty());
    crowd(&mut h, 1, 661);
    assert_eq!(crowded(&mut h), [(1, 661)]);
    // what an earlier start of the day sent is counted
    let mut h = H::start(None, false);
    h.calm();
    h.hands
        .crowd_dummies(2, &[(None, 295, false), (None, 661, false)]);
    crowd(&mut h, 0, 661);
    assert!(h.sent(0).is_empty(), "{:?}", h.sent(0));
}

#[test]
fn no_crowd_dummy_with_a_lot_a_real_order_or_entries_shut() {
    let mut h = crowd_hands(200);
    h.act(&order(41, Kind::Entry, 3));
    h.calm();
    // the order of coin 0 is a lot of the coin
    crowd(&mut h, 0, 295);
    assert_eq!(whys(&h), ["lot"]);
    // written once: the coin's minute runs for a moment not sent too
    h.told.clear();
    crowd(&mut h, 0, 295);
    assert!(h.told.is_empty(), "{:?}", whys(&h));
    assert!(h.sent(0).is_empty(), "{:?}", h.sent(0));

    let mut h = crowd_hands(200);
    h.act(&order(41, Kind::Entry, 3));
    h.api(0, error("n41", 400, -2010));
    h.step(2);
    h.told.clear();
    crowd(&mut h, 0, 295);
    assert_eq!(whys(&h), ["real order"]);

    let mut h = crowd_hands(200);
    h.hands.hold_entries(Some("made"));
    crowd(&mut h, 0, 295);
    assert_eq!(whys(&h), ["entries shut"]);
    assert!(h.sent(0).is_empty(), "{:?}", h.sent(0));
}

/// A stick's own dummy is not held by a crowd one; with no `dummies` setting a stick sends and writes nothing.
#[test]
fn a_crowd_dummy_takes_nothing_from_the_sticks() {
    let mut h = crowd_hands(200);
    dummy(&mut h, 0, Side::Long, AT_100);
    assert!(h.told.is_empty() && h.sent(0).is_empty());
    h.hands.dummies(1, 0);
    h.hands.crowd_dummies(200, &[]);
    crowd(&mut h, 0, 295);
    h.step(20);
    dummy(&mut h, 0, Side::Long, AT_100);
    assert_eq!(h.sent(0).len(), 2, "{:?}", whys(&h));
    // and a stick's holds the crowd's for the coin's minute
    h.step(30_000);
    crowd(&mut h, 0, 661);
    assert_eq!(h.sent(0).len(), 2, "{:?}", h.sent(0));
}

#[test]
fn a_crowd_dummy_that_fills_is_sold_and_ends_only_the_crowd_ones_for_the_day() {
    let mut h = crowd_hands(200);
    h.hands.dummies(10, 0);
    h.hands.crowd_dummies(200, &[]);
    crowd(&mut h, 0, 295);
    let client = format!("d{RUN}-1");
    h.stream(event(&client, "TRADE", "FILLED", [1, 1, 1], 5, 205));
    h.api(1, ok("d1", result(&client, "FILLED", 1, 1, 205)));
    h.step(5);
    let sale = last_text(&h, 0);
    assert!(
        sale.contains(&format!("dc{RUN}-1")) && sale.contains(r#""type":"MARKET""#),
        "{sale}"
    );
    assert_eq!(h.alarms().iter().map(|a| a.1).collect::<Vec<_>>(), {
        vec![Trouble::DummyFilled(Coin(0))]
    });
    h.step(61_000);
    h.calm();
    h.told.clear();
    let sent = h.sent(0).len();
    crowd(&mut h, 1, 661);
    assert!(h.told.is_empty(), "{:?}", whys(&h));
    assert_eq!(h.sent(0).len(), sent, "{:?}", h.sent(0));
    // a stick's goes on
    dummy(&mut h, 1, Side::Long, AT_100);
    assert_eq!(h.sent(0).len(), sent + 1, "{:?}", whys(&h));
}

#[test]
fn six_crowd_dummies_a_coin_a_day_at_each_level() {
    let mut h = crowd_hands(200);
    for i in 0..8 {
        crowd(&mut h, 0, 661);
        assert_eq!(crowded(&mut h).len(), usize::from(i < 6), "high {i}");
        h.skip(60_000);
        h.calm();
    }
    // the low level has its own six, and another coin its own
    crowd(&mut h, 0, 295);
    assert_eq!(crowded(&mut h), [(0, 295)]);
    crowd(&mut h, 1, 661);
    assert_eq!(crowded(&mut h), [(1, 661)]);
}

#[test]
fn an_earlier_start_of_the_day_counts_against_the_coin_and_a_fill_of_it_holds() {
    let six = [(Some(Coin(0)), 661, false); 6];
    let mut h = H::start(None, false);
    h.calm();
    h.hands.crowd_dummies(200, &six);
    crowd(&mut h, 0, 661);
    assert!(h.sent(0).is_empty(), "{:?}", h.sent(0));
    crowd(&mut h, 1, 661);
    assert_eq!(crowded(&mut h), [(1, 661)]);

    let mut h = H::start(None, false);
    h.calm();
    h.hands.crowd_dummies(200, &[(Some(Coin(0)), 295, true)]);
    crowd(&mut h, 1, 661);
    assert!(h.sent(0).is_empty(), "{:?}", h.sent(0));
}

/// Three hundred prints of one stamp, price and side are one: no crowd.
#[test]
fn a_run_of_one_print_is_no_crowd() {
    let mut h = crowd_hands(200);
    let (t, now) = (T0 + h.ms(), h.tick());
    for _ in 0..2_000 {
        h.hands.crowd_print(Coin(0), t, 100 * E8, true);
    }
    assert!(!h.hands.crowd_due(Coin(0), now));
}

#[test]
fn without_the_crowd_setting_there_is_no_byte_of_one() {
    let run = |most: Option<u32>| {
        let mut h = H::start(None, true);
        h.calm();
        h.hands.dummies(10, 0);
        if let Some(most) = most {
            h.hands.crowd_dummies(most, &[]);
        }
        crowd(&mut h, 1, 900);
        dummy(&mut h, 0, Side::Long, AT_100);
        h.step(3_100);
        let seen: Vec<Option<u32>> = shots(&h).iter().map(|s| s.aggs_10ms).collect();
        (h.sent(0), seen)
    };
    let (off, seen) = run(None);
    assert_eq!(run(Some(0)), (off.clone(), seen.clone()));
    assert_eq!((off.len(), seen), (1, vec![None]));
    assert_eq!(run(Some(10)).0.len(), 2);
}

// ---- under load (TK-1129, `hands-under-load.md`): refusals for overload, a silent stream, no order connection ----

/// A refusal as the documentation writes it for overload. By the documentation, not measured.
fn overloaded(id: &str) -> String {
    error(id, 503, -1008)
}

/// The requests written from `from` on: (ms, seat, id, text).
fn written(h: &H, from: usize) -> Vec<(i64, usize, String, String)> {
    let w = h.w.borrow();
    w.sent
        .iter()
        .skip(from)
        .map(|(at, c, t)| {
            let id = t.split('"').nth(3).unwrap_or("").to_string();
            (at / NS_IN_MS - T0, w.conns[*c].seat, id, t.clone())
        })
        .collect()
}

/// A held lot: the entry accepted and filled, its take out.
fn held_ride() -> Ride {
    let mut r = Ride::new(H::start(None, false));
    let id = r.lot.entry_id().0;
    r.step(4);
    r.h.api(
        0,
        ok(&format!("n{id}"), result(&text(RUN, id), "NEW", 3, 0, 204)),
    );
    r.h.stream(event(&text(RUN, id), "NEW", "NEW", [3, 0, 0], 0, 204));
    r.h.stream(event(&text(RUN, id), "TRADE", "FILLED", [3, 3, 3], 1, 210));
    r.step(6);
    r
}

/// The act that `pick` names, refused `times` in a row as it comes: the ms from each refusal to the same act again, and the
/// connection each went by.
fn refused_in_a_row(
    r: &mut Ride,
    from: usize,
    times: usize,
    pick: impl Fn(&str, &str) -> bool,
    refusal: impl Fn(&str) -> String,
) -> Vec<(i64, usize)> {
    let mut seen = from;
    let mut refused_at = None;
    let mut got = Vec::new();
    let mut n = 0;
    for _ in 0..6_000 {
        r.step(1);
        for (ms, seat, id, t) in written(&r.h, seen) {
            seen += 1;
            if !pick(&id, &t) {
                continue;
            }
            if let Some(at) = refused_at.take() {
                got.push((ms - at, seat));
            }
            if n < times {
                n += 1;
                r.h.api(seat, refusal(&id));
                refused_at = Some(r.h.ms());
            }
        }
        if got.len() >= times {
            break;
        }
    }
    got
}

fn market(id: &str, t: &str) -> bool {
    id.starts_with('n') && t.contains(r#""type":"MARKET""#)
}

/// An entry refused for overload never goes again.
#[test]
fn an_entry_refused_for_overload_stays_dead() {
    let mut r = Ride::new(H::start(None, false));
    let id = r.lot.entry_id().0;
    r.h.api(0, overloaded(&format!("n{id}")));
    r.step(5_000);
    let sends = written(&r.h, 0)
        .iter()
        .filter(|w| w.2.starts_with('n'))
        .count();
    println!("MEASURE entry: sends {sends}");
    assert_eq!(sends, 1);
}

/// Our own market sale refused for overload goes again at once, five times; then every 100 ms.
#[test]
fn a_sale_refused_for_overload_goes_at_once() {
    for times in [1, 5, 8] {
        let mut r = held_ride();
        let from = r.h.n_sent();
        let at = r.h.at();
        r.lot.flatten(at, &mut r.ids, &mut r.out);
        r.acts();
        let got = refused_in_a_row(&mut r, from, times, market, overloaded);
        println!("MEASURE sale x{times}: (ms, seat) {got:?}");
        assert_eq!(got.len(), times);
        assert!(got.iter().take(5).all(|g| g.0 <= 1), "{got:?}");
        assert!(
            got.iter().skip(5).all(|g| (100..=102).contains(&g.0)),
            "{got:?}"
        );
    }
}

/// «Service Unavailable» with no code is a failure for certain; «Unknown error» is not, and is asked about.
#[test]
fn the_other_two_503s() {
    for (msg, code, at_once) in [
        ("Service Unavailable.", "", true),
        (
            "Unknown error, please check your request or try again later.",
            r#""code":-1000,"#,
            false,
        ),
    ] {
        let mut r = held_ride();
        let from = r.h.n_sent();
        let at = r.h.at();
        r.lot.flatten(at, &mut r.ids, &mut r.out);
        r.acts();
        // the sale again, or a question about it
        let sale = std::cell::RefCell::new(String::new());
        let close = |id: &str, t: &str| {
            let again = market(id, t);
            if again && sale.borrow().is_empty() {
                *sale.borrow_mut() = id[1..].to_string();
            }
            again || id.strip_prefix('q').is_some_and(|n| n == *sale.borrow())
        };
        let got = refused_in_a_row(&mut r, from, 1, close, |id| {
            format!(r#"{{"id":"{id}","status":503,"error":{{{code}"msg":"{msg}"}}}}"#)
        });
        println!("MEASURE 503 «{msg}»: next word about the sale (ms, seat) {got:?}");
        assert_eq!(got.first().map(|g| g.0 <= 1), Some(at_once), "{got:?}");
    }
}

/// The cancel of the take, which holds a third of the coins.
#[test]
fn a_cancel_refused_for_overload_goes_at_once() {
    for times in [1, 5] {
        let mut r = held_ride();
        let from = r.h.n_sent();
        let at = r.h.at();
        r.lot.flatten(at, &mut r.ids, &mut r.out);
        r.acts();
        let cancel = |id: &str, _: &str| id.starts_with('x');
        let got = refused_in_a_row(&mut r, from, times, cancel, overloaded);
        println!("MEASURE cancel x{times}: (ms, seat) {got:?}");
        assert_eq!(got.len(), times);
        assert!(got.iter().all(|g| g.0 <= 1), "{got:?}");
    }
}

/// A lot's own conditional stop refused for overload over REST.
#[test]
fn an_own_stop_refused_for_overload() {
    let mut h = H::start(None, false);
    h.w.borrow_mut().exchange = true;
    h.step(200);
    h.calm();
    h.w.borrow_mut().script = Some(Box::new(|post, path| {
        (post && path.contains(&format!("=r{RUN}-"))).then_some((503, -1008))
    }));
    h.hands.own_stop(Some(OwnStop::Market));
    let entry = h.hands.floor() + 1;
    h.act(&order(entry, Kind::Entry, 3));
    h.act(&own_order(entry + 1, 1));
    h.step(3_000);
    let posts = own_said(&h, true).len();
    let told = own_answers(&h, entry + 1);
    println!("MEASURE own stop: posts {posts}, the core is told {told:?}");
    // the core is not told (a 503), nothing goes again: the lot's own sale at the level stays
    assert_eq!(posts, 1);
}

/// The spare stop (the one that rests for the safety of a position) refused for overload.
#[test]
fn a_spare_stop_refused_for_overload() {
    for times in [1_usize, 5] {
        let mut h = held_start(&[(0, true, "100")], &[], |w| {
            let mut left = times;
            w.script = Some(Box::new(move |post, path| {
                (post && path.contains("algoOrder") && left > 0).then(|| {
                    left -= 1;
                    (503, -1008)
                })
            }));
        });
        h.skip(20_000);
        let at: Vec<i64> =
            h.w.borrow()
                .rest
                .iter()
                .filter(|r| r.1 && r.2.contains("algoOrder"))
                .map(|r| r.0)
                .collect();
        let gaps: Vec<i64> = at.windows(2).map(|w| w[1] - w[0]).collect();
        println!(
            "MEASURE spare stop x{times}: gaps ms {gaps:?}, stands {}",
            h.w.borrow().stands("BTCUSDT", true)
        );
        assert_eq!(gaps.len(), times);
        assert!(h.w.borrow().stands("BTCUSDT", true));
    }
}

/// The account's stream is silent: the entry's reply came, a print goes through its price.
#[test]
fn a_silent_stream_is_asked_about() {
    let mut r = Ride::new(H::start(None, false));
    let id = r.lot.entry_id().0;
    r.step(4);
    r.h.api(
        0,
        ok(&format!("n{id}"), result(&text(RUN, id), "NEW", 3, 0, 204)),
    );
    r.step(20);
    let from = r.h.n_sent();
    let printed = r.h.ms();
    let p = Print {
        coin: Coin(0),
        px: 99 * E8 + E8 / 2,
        qty: E8,
        t_ms: T0 + printed,
        id: 1,
        taker_buy: false,
    };
    let at = r.h.at();
    r.lot.on_print(&p, at, &mut r.ids, &mut r.out);
    r.acts();
    let mut knew = None;
    let mut seen = from;
    for _ in 0..3_000 {
        r.step(1);
        for (_, seat, word, _) in written(&r.h, seen) {
            seen += 1;
            if word == format!("q{id}") {
                r.h.api(seat, ok(&word, result(&text(RUN, id), "FILLED", 3, 3, 225)));
            }
            if word == format!("x{id}") {
                r.h.api(seat, error(&word, 400, -2011));
            }
        }
        if knew.is_none() && r.lot.open() > 0 {
            knew = Some(r.h.ms() - printed);
        }
    }
    println!("MEASURE silent stream: the fill known {knew:?} ms after the print through");
    assert!(knew.is_some_and(|ms| ms <= 105), "{knew:?}");
}

/// Both order connections gone at once with a lot open: the sale and the take's cancel go by REST in the same turn.
#[test]
fn no_order_connection_and_a_lot_open() {
    for refusal in [None, Some((400, -2022))] {
        let mut r = held_ride();
        {
            let mut w = r.h.w.borrow_mut();
            w.exchange = true;
            w.net = false;
            for c in &mut w.conns {
                c.cut = true;
            }
            w.script = Some(Box::new(move |post, path| {
                refusal.filter(|_| post && path.starts_with("/fapi/v1/order?"))
            }));
        }
        r.step(5);
        let (from, sent) = (r.h.ms(), r.h.n_sent());
        let at = r.h.at();
        r.lot.flatten(at, &mut r.ids, &mut r.out);
        r.acts();
        // when it was handed to the lane, which is the made exchange's queue here
        let by_rest = |r: &Ride, post: bool| {
            let w = r.h.w.borrow();
            let word = format!("Rest({post}, /fapi/v1/order?");
            let one = w.asked.iter().find(|q| q.1.starts_with(&word));
            one.map(|q| (q.0 / NS_IN_MS - T0 - from, q.1.clone()))
        };
        r.step(3);
        let (sale, cancel) = (by_rest(&r, true), by_rest(&r, false));
        r.step(2_000);
        // the order connections come back: how long it took a sale to leave by them, if REST carried none
        r.h.w.borrow_mut().net = true;
        let up = r.h.ms();
        let mut left = None;
        for _ in 0..3_000 {
            r.step(1);
            let new = written(&r.h, sent);
            if let Some(w) = new.iter().find(|w| market(&w.2, &w.3)) {
                left = Some(w.0 - up);
                break;
            }
        }
        println!("MEASURE no order connection {refusal:?}: sale by REST {sale:?}; by a connection {left:?} ms after they are back");
        let sale = sale.expect("the sale by REST");
        assert!(sale.0 <= 1, "{sale:?}");
        assert!(sale.1.contains("type=MARKET"), "{sale:?}");
        assert!(sale.1.contains("quantity=2"), "{sale:?}");
        assert!(
            cancel.is_some_and(|c| c.0 <= 1),
            "the take's cancel by REST"
        );
        if refusal.is_some() {
            assert!(r
                .h
                .answers()
                .iter()
                .any(|a| a.2 == Said::Rejected { code: -2022 }));
        }
    }
}

/// The record of real orders: told at the send, and again once the reply and the first fill are both heard.
#[test]
fn an_orders_road_is_told() {
    let r = held_ride();
    let id = r.lot.entry_id().0;
    let of: Vec<_> =
        r.h.told
            .iter()
            .filter_map(|(_, t)| match t {
                Told::Order(s) if s.id == id => Some(*s),
                _ => None,
            })
            .collect();
    assert_eq!(of.iter().map(|s| s.sent).collect::<Vec<_>>(), [true, false]);
    let line = of[1];
    assert_eq!(
        (line.kind, line.order_ms, line.fill_ms, line.code),
        (Kind::Entry, T0 + 204, T0 + 210, 0),
        "{line:?}"
    );
    assert!(
        line.reply_ns > 0 && line.fill_ns >= line.reply_ns,
        "{line:?}"
    );
}

/// The most messages in any window of `ms`.
fn most(at: &[i64], ms: i64) -> usize {
    let (mut from, mut most) = (0, 0);
    for (to, &t) in at.iter().enumerate() {
        while at[from] <= t - ms {
            from += 1;
        }
        most = most.max(to + 1 - from);
    }
    most
}

/// Ten lots held, every message of theirs refused for overload for a minute and a half: the closes stop at the ceiling of the
/// orders, the cancels are paced lot by lot, and all of it stays under the address's 2 400 a minute.
#[test]
fn ten_lots_and_every_answer_refused_stay_under_the_weight() {
    let mut h = H::start(None, false);
    h.calm();
    let mut lots: Vec<(Lot, Ids)> = (0..10)
        .map(|k| {
            let (first, mut ids, mut out) = lot(h.hands.floor() + 100 * k);
            let first_acts: Vec<Act> = out.acts().copied().collect();
            out.clear();
            for a in &first_acts {
                h.act(a);
            }
            ids.0 = ids.0.max(first.entry_id().0);
            (first, ids)
        })
        .collect();
    h.step(4);
    for (l, _) in &lots {
        let id = l.entry_id().0;
        h.api(
            0,
            ok(&format!("n{id}"), result(&text(RUN, id), "NEW", 3, 0, 204)),
        );
        h.stream(event(
            &text(RUN, id),
            "TRADE",
            "FILLED",
            [3, 3, 3],
            u64::from(id),
            210,
        ));
    }
    let (mut told, mut seen) = (0, 0);
    let mut out = Out::default();
    let (mut all, mut closes) = (Vec::new(), Vec::new());
    let mut flat_at = None;
    for ms in 0..90_000 {
        h.step(1);
        let at = h.at();
        while let Some((_, t)) = h.told.get(told).copied() {
            told += 1;
            if let Told::Answer(a) = t {
                for (l, ids) in &mut lots {
                    if l.on_answer(&a, at, ids, &mut out) {
                        break;
                    }
                }
            }
        }
        for (l, ids) in &mut lots {
            if ms == 20 {
                l.flatten(at, ids, &mut out);
            }
            for _ in 0..4 {
                if l.deadline().is_none_or(|d| d > at) {
                    break;
                }
                l.on_clock(at, ids, &mut out);
            }
        }
        let acts: Vec<Act> = out.acts().copied().collect();
        out.clear();
        for a in &acts {
            h.act(a);
        }
        for (at, seat, word, t) in written(&h, seen) {
            seen += 1;
            if ms < 20 || !(word.starts_with('n') || word.starts_with('x') || word.starts_with('q'))
            {
                continue;
            }
            all.push(at);
            if market(&word, &t) {
                closes.push(at);
            }
            h.api(seat, overloaded(&word));
        }
        flat_at = flat_at.or((!closes.is_empty() && lots.iter().all(|l| l.0.done())).then_some(ms));
    }
    let (ten, minute) = (most(&all, 10_000), most(&all, 60_000));
    let (orders, shut) = (most(&closes, 10_000), closes.len());
    println!("MEASURE ten lots: messages most in 10 s {ten}, in 60 s {minute}, closes most in 10 s {orders}, in all {shut} of {} {flat_at:?}", all.len());
    assert!(orders <= 290, "{orders} closes in 10 s");
    // here the questions are refused too, and each is asked again: 1 812 measured (1 560 in `faulted.rs`, where they are
    // answered)
    assert!(minute < 2_400, "{minute} messages in a minute");
    // they go on for the whole of it: a ceiling, not a stop
    assert!(shut > 1_000, "{shut} closes in a minute and a half");
}

/// Both order connections gone for 3 s and REST says nothing: one sale by REST, and one by a connection as soon as it is back.
/// REST that surely did not send is told to the core at once.
#[test]
fn a_cut_with_rest_down_closes_as_fast_as_without_it() {
    for not_sent in [false, true] {
        let mut r = held_ride();
        {
            let mut w = r.h.w.borrow_mut();
            w.net = false;
            w.rest_ok = false;
            if not_sent {
                (w.exchange, w.rest_ok) = (true, true);
                w.script = Some(Box::new(|_, path| {
                    path.starts_with("/fapi/v1/order?")
                        .then_some((0, alpha_bot_hands::link::NOT_SENT))
                }));
            }
            for c in &mut w.conns {
                c.cut = true;
            }
        }
        r.step(5);
        let (from, sent) = (r.h.ms(), r.h.n_sent());
        let at = r.h.at();
        r.lot.flatten(at, &mut r.ids, &mut r.out);
        r.acts();
        r.step(30);
        let told =
            r.h.answers()
                .into_iter()
                .find(|a| a.0 >= from && a.2 == Said::Rejected { code: 0 });
        r.step(2_970);
        r.h.w.borrow_mut().net = true;
        let up = r.h.ms();
        let mut left = None;
        let mut seen = sent;
        let mut closes = 0;
        for _ in 0..8_000 {
            r.step(1);
            for (ms, seat, word, t) in written(&r.h, seen) {
                seen += 1;
                // the exchange never had the sale by REST
                if word.starts_with('q') {
                    r.h.api(seat, error(&word, 400, -2013));
                }
                if market(&word, &t) {
                    let qty = t
                        .split(r#""quantity":""#)
                        .nth(1)
                        .and_then(|q| q.split('"').next());
                    // the lot's own sale is of 2 coins; the take's third goes after its cancel
                    closes += usize::from(qty == Some("2.000"));
                    left = left.or(Some(ms - up));
                    // it sells: the reply and the stream's trade
                    let n = &word[1..];
                    let id = format!("r{RUN}-{n}");
                    r.h.api(seat, ok(&word, result(&id, "NEW", 2, 0, 3_300)));
                    r.h.stream(event(&id, "TRADE", "FILLED", [2, 2, 2], 7, 3_300));
                }
            }
        }
        let posts =
            r.h.w
                .borrow()
                .asked
                .iter()
                .filter(|a| a.1.starts_with("Rest(true, /fapi/v1/order?"))
                .count();
        println!("MEASURE cut 3 s, REST {}: told {told:?}, REST posts {posts}, sales by a connection {closes}, the first {left:?} ms after it is back", if not_sent { "not sent" } else { "silent" });
        assert_eq!(closes, 1, "never sold twice: the 2 coins are sold once");
        assert!(left.is_some_and(|ms| ms <= 1_100), "{left:?}");
        assert_eq!(told.is_some(), not_sent, "{told:?}");
    }
}

// ---- the exchange's stop stood out (`own_stop_out`, TK-1129): the level is 98.58, the two stops stand 0.5 % beyond, at 98.08 ----

/// A lot of 3 coins with its stops stood out, the entry filled, both stops standing: (ride, entry, third, two thirds).
fn stood_out() -> (Ride, u32, u32, u32) {
    let mut h = H::start(None, false);
    h.w.borrow_mut().exchange = true;
    h.hands.own_stop(Some(OwnStop::Limit));
    h.calm();
    let (mut lot, mut ids, mut out) = lot(h.hands.floor());
    lot.stand_out(50);
    lot.arm(OwnStop::Limit, h.at(), &mut ids, &mut out);
    let mut r = Ride {
        h,
        lot,
        ids,
        out,
        at: 0,
        done_at: None,
        alarms: Vec::new(),
    };
    r.acts();
    let entry = r.lot.entry_id().0;
    r.step(4);
    r.h.api(
        0,
        ok(
            &format!("n{entry}"),
            result(&text(RUN, entry), "NEW", 3, 0, 204),
        ),
    );
    r.h.stream(event(&text(RUN, entry), "NEW", "NEW", [3, 0, 0], 0, 204));
    r.h.stream(event(
        &text(RUN, entry),
        "TRADE",
        "FILLED",
        [3, 3, 3],
        1,
        210,
    ));
    let (third, rest) = (entry + 1, entry + 2);
    r.h.stream(own_algo(third, "NEW", 212));
    r.h.stream(own_algo(rest, "NEW", 212));
    r.step(20);
    (r, entry, third, rest)
}

fn printed(r: &mut Ride, px: Px) {
    let p = Print {
        coin: Coin(0),
        px,
        qty: E8,
        t_ms: T0 + r.h.ms(),
        id: 1,
        taker_buy: false,
    };
    let at = r.h.at();
    r.lot.on_print(&p, at, &mut r.ids, &mut r.out);
    r.acts();
}

/// A print of the level, and the exchange's word that the take it cancels is gone (the take is the lot's fourth order).
fn left(r: &mut Ride, px: Px, take: u32) {
    printed(r, px);
    r.step(2);
    let at = r.h.ms();
    r.h.api(
        0,
        ok(
            &format!("x{take}"),
            result(&text(RUN, take), "CANCELED", 1, 0, at),
        ),
    );
    r.step(2);
}

/// The lot's own sales written so far: (id, quantity in coins, the text), the take left out.
fn sales(r: &Ride, from: usize, take: Option<u32>) -> Vec<(u32, i64, String)> {
    written(&r.h, from)
        .into_iter()
        .filter(|w| w.2.starts_with('n') && w.3.contains(r#""side":"SELL""#))
        .filter_map(|w| {
            let id: u32 = w.2[1..].parse().ok()?;
            let q = w.3.split(r#""quantity":""#).nth(1)?.split('"').next()?;
            (Some(id) != take).then_some((id, q.parse::<f64>().ok()? as i64, w.3))
        })
        .collect()
}

/// Every sale written since `from` is refused with `code`, on the connection it came by; the mark for the next call (a
/// refusal makes the core write again at once, so it is taken before the answers) and how many there were.
fn refuse(r: &mut Ride, from: usize, code: i32) -> (usize, usize) {
    let next = r.h.n_sent();
    let sent = sales(r, from, None);
    for w in written(&r.h, from) {
        if sent.iter().any(|s| w.2 == format!("n{}", s.0)) {
            r.h.api(w.1, error(&w.2, 400, code));
        }
    }
    (next, sent.len())
}

fn cancels(r: &Ride, id: u32) -> usize {
    let name = format!("=r{RUN}-{id}&");
    own_said(&r.h, false)
        .iter()
        .filter(|t| t.contains(&name))
        .count()
}

fn filled(r: &mut Ride, id: u32, qty: i64, trade: u64) {
    let at = r.h.ms();
    r.h.stream(event(
        &text(RUN, id),
        "TRADE",
        "FILLED",
        [qty, qty, qty],
        trade,
        at,
    ));
}

#[test]
fn stood_out_two_stops_beyond_the_level() {
    let (r, ..) = stood_out();
    let posts = own_said(&r.h, true);
    assert_eq!(posts.len(), 2, "{posts:?}");
    for (post, qty) in posts.iter().zip(["quantity=1", "quantity=2"]) {
        for part in ["triggerPrice=98.08&", "price=98.08&", qty] {
            assert!(post.contains(part), "{part} in {post}");
        }
    }
}

#[test]
fn stood_out_a_wick_is_sold_by_the_lot_and_the_stops_go_after() {
    let (mut r, entry, third, rest) = stood_out();
    let from = r.h.n_sent();
    // through the level, short of the stops
    left(&mut r, 98 * E8 + E8 / 2, entry + 3);
    r.step(40);
    let sent = sales(&r, from, None);
    // the whole lot, the take's third once it is free: the limit at the level, and beside it by market (9A)
    assert_eq!(sent.iter().map(|s| s.1).sum::<i64>(), 3, "{sent:?}");
    assert!(sent[0].2.contains(r#""price":"98.58""#), "{sent:?}");
    assert_eq!(
        (cancels(&r, third), cancels(&r, rest)),
        (0, 0),
        "not before it has sold"
    );
    for (k, (id, qty, _)) in sent.iter().enumerate() {
        filled(&mut r, *id, *qty, 10 + k as u64);
    }
    r.step(40);
    assert_eq!((cancels(&r, third), cancels(&r, rest)), (1, 1));
    r.h.stream(own_algo(third, "CANCELED", 300));
    r.h.stream(own_algo(rest, "CANCELED", 300));
    r.step(1_000);
    assert!(r.done_at.is_some() && r.lot.open() == 0);
    assert!(r.alarms.is_empty(), "{:?}", r.alarms);
}

#[test]
fn stood_out_a_run_through_both_sells_once_and_raises_nothing() {
    let (mut r, entry, third, rest) = stood_out();
    // the account still shows the coins for a moment: the sales go again and are refused again
    r.h.w.borrow_mut().lists[2] = position(3);
    let mut from = r.h.n_sent();
    left(&mut r, 97 * E8, entry + 3);
    let mut refused = 0;
    for _ in 0..12_000 {
        r.step(1);
        let (next, n) = refuse(&mut r, from, -2022);
        (from, refused) = (next, refused + n);
    }
    assert!(refused >= 3, "{refused}");
    assert!(r.alarms.is_empty(), "{:?}", r.alarms);
    // the exchange's stops have them
    r.h.w.borrow_mut().lists[2] = "[]".into();
    for (id, qty, trade) in [(third, 1, 2), (rest, 2, 3)] {
        r.h.stream(own_algo(id, "TRIGGERED", 300));
        filled(&mut r, id, qty, trade);
    }
    r.step(3_000);
    assert!(r.done_at.is_some() && r.lot.open() == 0, "{:?}", r.h.held());
    assert_eq!(r.h.held(), Vec::<i64>::new());
}

#[test]
fn stood_out_a_sale_refused_leaves_the_stops_to_sell() {
    let (mut r, entry, third, rest) = stood_out();
    r.h.w.borrow_mut().lists[2] = position(3);
    let mut from = r.h.n_sent();
    left(&mut r, 98 * E8 + E8 / 2, entry + 3);
    for _ in 0..2_000 {
        r.step(1);
        from = refuse(&mut r, from, -4131).0;
    }
    assert_eq!(
        (cancels(&r, third), cancels(&r, rest)),
        (0, 0),
        "they cover the lot"
    );
    r.h.w.borrow_mut().lists[2] = "[]".into();
    for (id, qty, trade) in [(third, 1, 2), (rest, 2, 3)] {
        r.h.stream(own_algo(id, "TRIGGERED", 300));
        filled(&mut r, id, qty, trade);
    }
    // what is still on its way meets a flat position and dead orders: refused, unknown, and no new alarm
    for _ in 0..12_000 {
        r.step(1);
        let next = r.h.n_sent();
        for w in written(&r.h, from) {
            let code = match w.2.as_bytes().first() {
                Some(b'n') => -2022,
                Some(b'x') => -2011,
                Some(b'q') => -2013,
                _ => continue,
            };
            r.h.api(w.1, error(&w.2, 400, code));
        }
        from = next;
    }
    assert_eq!((r.lot.open(), r.h.held()), (0, Vec::new()));
    assert!(r.done_at.is_some(), "{:?}", r.alarms);
    assert!(
        r.alarms
            .iter()
            .all(|a| matches!(a, Alarm::Refused { code: -4131, .. })),
        "{:?}",
        r.alarms
    );
}

#[test]
fn stood_out_a_dead_line_leaves_the_stops_to_sell() {
    let (mut r, _, third, rest) = stood_out();
    {
        let mut w = r.h.w.borrow_mut();
        (w.net, w.rest_ok) = (false, false);
        for c in &mut w.conns {
            c.cut = true;
        }
    }
    r.step(50);
    printed(&mut r, 98 * E8 + E8 / 2);
    r.step(2_000);
    assert_eq!((cancels(&r, third), cancels(&r, rest)), (0, 0));
    for (id, qty, trade) in [(third, 1, 2), (rest, 2, 3)] {
        r.h.stream(own_algo(id, "TRIGGERED", 300));
        filled(&mut r, id, qty, trade);
    }
    r.step(100);
    assert_eq!(r.lot.open(), 0);
    assert_eq!(r.h.held(), Vec::<i64>::new());
}

#[test]
fn stood_out_after_the_take_only_the_two_thirds_stop_stands() {
    let (mut r, _, third, rest) = stood_out();
    let takes = sales(&r, 0, None);
    assert!(takes.len() == 1 && takes[0].1 == 1, "{takes:?}");
    let take = takes[0].0;
    r.h.api(
        0,
        ok(
            &format!("n{take}"),
            result(&text(RUN, take), "NEW", 1, 0, 230),
        ),
    );
    filled(&mut r, take, 1, 2);
    r.step(40);
    assert_eq!((cancels(&r, third), cancels(&r, rest)), (1, 0), "as today");
    r.h.stream(own_algo(third, "CANCELED", 240));
    let from = r.h.n_sent();
    printed(&mut r, 98 * E8 + E8 / 2);
    r.step(2);
    r.step(40);
    let sent = sales(&r, from, Some(take));
    assert!(sent.len() == 1 && sent[0].1 == 2, "{sent:?}");
    assert_eq!(cancels(&r, rest), 0);
    filled(&mut r, sent[0].0, 2, 3);
    r.step(40);
    assert_eq!(cancels(&r, rest), 1);
    r.h.stream(own_algo(rest, "CANCELED", 250));
    r.step(1_000);
    assert!(r.done_at.is_some() && r.alarms.is_empty(), "{:?}", r.alarms);
}

/// The stops of a run that has died stand where it put them; the next run cancels what the exchange lists.
#[test]
fn stood_out_a_restart_cancels_the_stops_that_rest() {
    let (r, _, third, rest) = stood_out();
    let mut h = H::new(None, false);
    {
        let mut w = h.w.borrow_mut();
        w.exchange = true;
        for id in [third, rest] {
            w.algos.push((format!("r3-{id}"), "BTCUSDT".into(), true));
        }
    }
    drop(r);
    h.step(1_500);
    assert!(h.w.borrow().algos.is_empty());
}
