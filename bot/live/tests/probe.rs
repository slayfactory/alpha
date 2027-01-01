//! The probe (В-410) against a made exchange in made time: every question gets its line and the run ends flat with nothing left,
//! whatever the exchange answers: a stop refused before a position, one taken that never fires, one that fires with no position.
//! The made exchange's answers are made up: what the real one does is what the probe is for.

#![cfg(target_os = "linux")]

#[path = "../../wire/tests/made_key/mod.rs"]
mod made_key;

use alpha_bot::types::{Ns, Px, Qty, E8, NS_IN_MS};
use alpha_bot_hands::link::{Got, Link, Maker, Want};
use alpha_bot_hands::pulse::NoGuard;
use alpha_bot_live::drill::probe::Probe;
use alpha_bot_live::drill::{Around, Clock, Plan, Record};
use alpha_bot_live::live::Waited;
use alpha_bot_wire::{Account, Writer};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::io;
use std::rc::Rc;

const NAME: &str = "XRPUSDT";
const TICK: Px = 10_000;
const STEP: Qty = E8 / 10;
const START_MS: i64 = 1_800_000_000_000;
const MID: Px = 2 * E8;

#[derive(Clone, Copy, Default)]
struct Ways {
    /// A conditional order that closes what is not held is refused with -4509.
    refuse_bare: bool,
    /// Conditional orders are taken and never fire.
    never_fires: bool,
}

#[derive(Clone)]
struct Order {
    number: i64,
    cid: String,
    long: bool,
    buy: bool,
    qty: Qty,
    px: Px,
    open: bool,
    gtx: bool,
}

struct Algo {
    cid: String,
    kind: String,
    long: bool,
    buy: bool,
    qty: Qty,
    trigger: Px,
    price: Px,
    /// Of a trailing one: percent, and the extreme since it was taken.
    rate: f64,
    best: Px,
}

#[derive(Default)]
struct X {
    ways: Ways,
    now: i64,
    last: Px,
    orders: Vec<Order>,
    algos: Vec<Algo>,
    held: [Qty; 2],
    most_held: Qty,
    /// (due ms, text): replies by seat, the market, the account.
    replies: [VecDeque<(i64, String)>; 2],
    market: VecDeque<(i64, String)>,
    user: VecDeque<(i64, String)>,
    number: i64,
}

fn dec(v: i64) -> String {
    format!("{}.{:08}", v / E8, v % E8)
}

fn parse(text: &str) -> i64 {
    let (whole, part) = text.split_once('.').unwrap_or((text, ""));
    let part = format!("{part:0<8}");
    whole.parse::<i64>().unwrap() * E8 + part[..8].parse::<i64>().unwrap()
}

impl X {
    /// A price that swings 0.4 % both ways every four seconds, sales at the bid and buys at the ask in turn.
    fn bid(&self) -> Px {
        let phase = self.now.rem_euclid(4_000);
        let up = if phase < 2_000 { phase } else { 4_000 - phase };
        MID + (up - 1_000) / 12 * TICK
    }

    fn ms(&mut self) {
        self.now += 1;
        if self.now % 5 != 0 {
            return;
        }
        let (bid, ask, now) = (self.bid(), self.bid() + TICK, self.now);
        let sell = now % 10 == 0;
        let px = if sell { bid } else { ask };
        self.last = px;
        self.market.push_back((
            now,
            format!(
                r#"{{"stream":"x","data":{{"e":"bookTicker","T":{now},"b":"{}","a":"{}"}}}}"#,
                dec(bid),
                dec(ask)
            ),
        ));
        self.market.push_back((
            now,
            format!(
                r#"{{"stream":"x","data":{{"e":"trade","T":{now},"p":"{}","m":{sell}}}}}"#,
                dec(px)
            ),
        ));
        self.fire(px);
        self.resting(px);
    }

    fn side(long: bool) -> &'static str {
        if long {
            "LONG"
        } else {
            "SHORT"
        }
    }

    fn update(&mut self, o: &Order, x: &str, status: &str, last: Qty) {
        let now = self.now;
        let text = format!(
            r#"{{"e":"ORDER_TRADE_UPDATE","T":{now},"o":{{"s":"{NAME}","c":"{}","i":{},"S":"{}","ps":"{}","x":"{x}","X":"{status}","l":"{}"}}}}"#,
            o.cid,
            o.number,
            if o.buy { "BUY" } else { "SELL" },
            Self::side(o.long),
            dec(last)
        );
        self.user.push_back((now + 3, text));
    }

    fn algo_update(&mut self, cid: &str, state: &str, number: i64, why: &str) {
        let now = self.now;
        let text = format!(
            r#"{{"e":"ALGO_UPDATE","T":{now},"o":{{"s":"{NAME}","caid":"{cid}","X":"{state}","ai":"{}","rm":"{why}"}}}}"#,
            if number == 0 {
                String::new()
            } else {
                number.to_string()
            }
        );
        self.user.push_back((now + 3, text));
    }

    /// The whole of the order at `px`.
    fn fill(&mut self, at: usize, _px: Px) {
        let mut o = self.orders[at].clone();
        self.orders[at].open = false;
        let slot = usize::from(!o.long);
        if o.buy == o.long {
            self.held[slot] += o.qty;
        } else {
            o.qty = o.qty.min(self.held[slot]);
            self.held[slot] -= o.qty;
        }
        self.most_held = self.most_held.max(self.held[0] + self.held[1]);
        self.update(&o, "TRADE", "FILLED", o.qty);
    }

    /// `(cid, long, buy, qty, type, price, tif, priceMatch)`: the answer's status and body.
    fn place(&mut self, p: &dyn Fn(&str) -> String) -> (u16, String) {
        let err = |code: i32| (400, format!(r#"{{"code":{code},"msg":"made"}}"#));
        let cid = p("newClientOrderId");
        if self.orders.iter().any(|o| o.open && o.cid == cid) {
            return err(-4116);
        }
        let (long, buy) = (p("positionSide") == "LONG", p("side") == "BUY");
        let qty = parse(&p("quantity"));
        if long != buy && qty > self.held[usize::from(!long)] {
            return err(-2022);
        }
        let (bid, ask) = (self.bid(), self.bid() + TICK);
        let market = p("type") == "MARKET";
        let gtx = p("timeInForce") == "GTX";
        let mut px = if p("price").is_empty() {
            0
        } else {
            parse(&p("price"))
        };
        match p("priceMatch").as_str() {
            "QUEUE" => px = if buy { bid } else { ask },
            "OPPONENT_5" => px = if buy { ask + 4 * TICK } else { bid - 4 * TICK },
            _ => {}
        }
        let crosses = market || if buy { px >= ask } else { px <= bid };
        if gtx && crosses {
            return err(-5022);
        }
        self.number += 1;
        let o = Order {
            number: self.number,
            cid,
            long,
            buy,
            qty,
            px,
            open: true,
            gtx,
        };
        self.orders.push(o.clone());
        self.update(&o, "NEW", "NEW", 0);
        let body = format!(
            r#"{{"orderId":{},"status":"NEW","price":"{}","updateTime":{}}}"#,
            o.number,
            dec(o.px),
            self.now
        );
        if crosses {
            self.fill(self.orders.len() - 1, self.last);
        }
        (200, body)
    }

    fn resting(&mut self, px: Px) {
        for at in 0..self.orders.len() {
            let o = &self.orders[at];
            if o.open && (if o.buy { px < o.px } else { px > o.px }) {
                assert!(!o.gtx || o.px > 0);
                self.fill(at, px);
            }
        }
    }

    fn cancel(&mut self, cid: Option<&str>) {
        for at in 0..self.orders.len() {
            if self.orders[at].open && cid.is_none_or(|c| self.orders[at].cid == c) {
                self.orders[at].open = false;
                let o = self.orders[at].clone();
                self.update(&o, "CANCELED", "CANCELED", 0);
            }
        }
    }

    fn reached(a: &mut Algo, px: Px) -> bool {
        match a.kind.as_str() {
            "TRAILING_STOP_MARKET" => {
                a.best = if a.best == 0 {
                    px
                } else if a.buy {
                    a.best.min(px)
                } else {
                    a.best.max(px)
                };
                let moved = if a.buy { px - a.best } else { a.best - px };
                moved as f64 >= a.best as f64 * a.rate / 100.0
            }
            "TAKE_PROFIT" => px >= a.trigger,
            _ if a.buy => px >= a.trigger,
            _ => px <= a.trigger,
        }
    }

    fn fire(&mut self, px: Px) {
        if self.ways.never_fires {
            return;
        }
        let mut i = 0;
        while i < self.algos.len() {
            if !Self::reached(&mut self.algos[i], px) {
                i += 1;
                continue;
            }
            let a = self.algos.remove(i);
            self.algo_update(&a.cid, "TRIGGERING", 0, "");
            if a.long != a.buy && a.qty > self.held[usize::from(!a.long)] {
                self.algo_update(&a.cid, "REJECTED", 0, "ReduceOnly Order is rejected");
                continue;
            }
            self.number += 1;
            let limit = matches!(a.kind.as_str(), "STOP" | "TAKE_PROFIT");
            let o = Order {
                number: self.number,
                cid: a.cid.clone(),
                long: a.long,
                buy: a.buy,
                qty: a.qty,
                px: if limit { a.price } else { 0 },
                open: true,
                gtx: false,
            };
            self.orders.push(o);
            self.algo_update(&a.cid, "TRIGGERED", self.number, "");
            self.fill(self.orders.len() - 1, px);
        }
    }

    fn rest(&mut self, method: &str, path: &str) -> (u16, String) {
        assert!(made_key::check_rest(path, self.now).is_ok(), "{path}");
        let (path, query) = path.split_once('?').unwrap_or((path, ""));
        let p = |name: &str| {
            let found = query
                .split('&')
                .find_map(|p| p.strip_prefix(name)?.strip_prefix('='));
            found.unwrap_or("").to_string()
        };
        let ok = |body: String| (200, body);
        match (method, path) {
            ("GET", "/fapi/v1/positionSide/dual") => ok(r#"{"dualSidePosition":true}"#.into()),
            ("GET", "/fapi/v1/symbolConfig") => ok(format!(
                r#"[{{"symbol":"{NAME}","marginType":"CROSSED","leverage":10}}]"#
            )),
            ("GET", "/fapi/v3/positionRisk") => {
                let rows: Vec<String> = (0..2)
                    .filter(|&k| self.held[k] != 0)
                    .map(|k| {
                        format!(
                            r#"{{"symbol":"{NAME}","positionSide":"{}","positionAmt":"{}"}}"#,
                            Self::side(k == 0),
                            dec(self.held[k])
                        )
                    })
                    .collect();
                ok(format!("[{}]", rows.join(",")))
            }
            ("GET", "/fapi/v1/openOrders") => {
                let rows: Vec<String> = self
                    .orders
                    .iter()
                    .filter(|o| o.open)
                    .map(|o| format!(r#"{{"symbol":"{NAME}","clientOrderId":"{}"}}"#, o.cid))
                    .collect();
                ok(format!("[{}]", rows.join(",")))
            }
            ("GET", "/fapi/v1/openAlgoOrders") => {
                let rows: Vec<String> = self
                    .algos
                    .iter()
                    .map(|a| format!(r#"{{"symbol":"{NAME}","clientAlgoId":"{}"}}"#, a.cid))
                    .collect();
                ok(format!("[{}]", rows.join(",")))
            }
            ("POST", "/fapi/v1/algoOrder") => {
                let (long, buy) = (p("positionSide") == "LONG", p("side") == "BUY");
                let kind = p("type");
                // the spare of the whole side: taken and no more of it here
                if p("closePosition") == "true" {
                    assert!(p("quantity").is_empty());
                    return ok("{}".into());
                }
                let qty = parse(&p("quantity"));
                let price = |n: &str| if p(n).is_empty() { 0 } else { parse(&p(n)) };
                let trigger = price("triggerPrice");
                if self.ways.refuse_bare && long != buy && self.held[usize::from(!long)] == 0 {
                    return (400, r#"{"code":-4509}"#.into());
                }
                if kind.starts_with("STOP") && !buy && self.last <= trigger {
                    return (400, r#"{"code":-2021}"#.into());
                }
                let rate: f64 = p("callbackRate").parse().unwrap_or(0.0);
                if kind == "TRAILING_STOP_MARKET" && rate < 0.1 {
                    return (400, r#"{"code":-2007}"#.into());
                }
                let cid = p("clientAlgoId");
                self.algo_update(&cid, "NEW", 0, "");
                self.algos.push(Algo {
                    cid,
                    kind,
                    long,
                    buy,
                    qty,
                    trigger,
                    price: price("price"),
                    rate,
                    best: 0,
                });
                ok("{}".into())
            }
            ("DELETE", "/fapi/v1/algoOrder") => {
                let cid = p("clientAlgoId");
                if self.algos.iter().any(|a| a.cid == cid) {
                    self.algos.retain(|a| a.cid != cid);
                    self.algo_update(&cid, "CANCELED", 0, "");
                    ok("{}".into())
                } else {
                    (400, r#"{"code":-2011}"#.into())
                }
            }
            ("DELETE", "/fapi/v1/algoOpenOrders") => {
                self.algos.clear();
                ok("{}".into())
            }
            ("DELETE", "/fapi/v1/allOpenOrders") => {
                self.cancel(None);
                ok("{}".into())
            }
            ("DELETE", "/fapi/v1/order") => {
                self.cancel(Some(&p("origClientOrderId")));
                ok("{}".into())
            }
            ("POST", "/fapi/v1/order") => self.place(&p),
            other => panic!("not asked of the exchange: {other:?}"),
        }
    }

    fn request(&mut self, seat: usize, text: &[u8]) {
        let v: Value = serde_json::from_slice(text).expect("a request that is JSON");
        let id = v["id"].as_str().unwrap().to_string();
        let params = &v["params"];
        let p = |name: &str| match &params[name] {
            Value::String(s) => s.clone(),
            Value::Null => String::new(),
            other => other.to_string(),
        };
        let (status, body) = match v["method"].as_str().unwrap() {
            "userDataStream.start" => (200, r#"{"listenKey":"made"}"#.into()),
            "order.place" => self.place(&p),
            _ => (200, "{}".into()),
        };
        let word = if status == 200 { "result" } else { "error" };
        let reply = format!(r#"{{"id":"{id}","status":{status},"{word}":{body}}}"#);
        self.replies[seat].push_back((self.now + 4 + seat as i64, reply));
    }
}

type World = Rc<RefCell<X>>;

#[derive(Clone, Copy)]
enum Road {
    Seat(usize),
    Market,
    User,
}

struct FakeLink {
    w: World,
    road: Road,
}

impl Waited for FakeLink {
    fn waited(&self) -> Option<std::os::fd::RawFd> {
        None
    }
}

impl Link for FakeLink {
    fn send(&mut self, text: &[u8]) -> io::Result<()> {
        match self.road {
            Road::Seat(i) => self.w.borrow_mut().request(i, text),
            _ => panic!("nothing is sent on a stream"),
        }
        Ok(())
    }

    fn ping(&mut self) -> io::Result<()> {
        Ok(())
    }

    fn poll(&mut self, mut on: impl FnMut(&[u8])) -> io::Result<bool> {
        let got: Vec<String> = {
            let mut x = self.w.borrow_mut();
            let now = x.now;
            let queue = match self.road {
                Road::Seat(i) => &mut x.replies[i],
                Road::Market => &mut x.market,
                Road::User => &mut x.user,
            };
            let due = queue.iter().take_while(|m| m.0 <= now).count();
            queue.drain(..due).map(|m| m.1).collect()
        };
        for text in &got {
            on(text.as_bytes());
        }
        Ok(!got.is_empty())
    }
}

struct FakeMaker {
    w: World,
    asked: VecDeque<Want>,
    streams: u32,
}

impl Maker for FakeMaker {
    type Link = FakeLink;

    fn signer(&mut self, _: &'static Account) {}

    fn want(&mut self, what: Want) -> bool {
        self.asked.push_back(what);
        true
    }

    fn got(&mut self) -> Option<Got<FakeLink>> {
        let want = self.asked.pop_front()?;
        let link = |road| FakeLink {
            w: self.w.clone(),
            road,
        };
        Some(match want {
            Want::Api(i) => Got::Api(i, link(Road::Seat(i))),
            Want::Stream(_) => {
                self.streams += 1;
                Got::Stream(link(if self.streams == 1 {
                    Road::Market
                } else {
                    Road::User
                }))
            }
            _ => panic!("the probe asks for links only"),
        })
    }
}

struct Made(World);

impl Around for Made {
    fn idle(&mut self, _: &mut Vec<libc::pollfd>) {
        self.0.borrow_mut().ms();
    }

    fn get(&mut self, path: &str) -> io::Result<(u16, Vec<u8>)> {
        let (status, body) = self.0.borrow_mut().rest("GET", path);
        Ok((status, body.into_bytes()))
    }

    fn post(&mut self, path: &str) -> io::Result<(u16, Vec<u8>)> {
        let (status, body) = self.0.borrow_mut().rest("POST", path);
        Ok((status, body.into_bytes()))
    }

    fn delete(&mut self, path: &str) -> io::Result<(u16, Vec<u8>)> {
        let (status, body) = self.0.borrow_mut().rest("DELETE", path);
        Ok((status, body.into_bytes()))
    }
}

struct Ran {
    w: World,
    result: Result<(), String>,
    lines: Vec<String>,
    messages: Vec<String>,
}

impl Ran {
    fn result(&self, start: &str) -> &str {
        let head = format!("RESULT {start}");
        let found = self.lines.iter().find(|l| l.starts_with(&head));
        found.unwrap_or_else(|| panic!("no line {head}: {:#?}", self.lines))
    }

    /// Flat, nothing of any kind left, never more than two orders held, no key written.
    fn clean(&self) {
        assert_eq!(self.result, Ok(()), "{:#?}", self.lines);
        let x = self.w.borrow();
        assert_eq!(x.held, [0, 0]);
        assert!(x.orders.iter().all(|o| !o.open) && x.algos.is_empty());
        // 20 $ at 2 $ a coin is 10 coins; the price swings by under 1 %
        assert!(x.most_held <= 21 * E8, "{}", x.most_held);
        let key = std::str::from_utf8(made_key::api_key()).unwrap();
        for m in &self.messages {
            assert!(!m.contains(key) && !m.contains(made_key::SECRET), "{m}");
        }
        assert!(self.lines.last().unwrap().starts_with("probe end: flat"));
    }
}

fn probe(ways: Ways) -> Ran {
    let w: World = Rc::new(RefCell::new(X {
        ways,
        now: START_MS,
        ..Default::default()
    }));
    let at = w.clone();
    // read while the exchange is not at work
    let clock: Clock = Rc::new(move || at.borrow().now * NS_IN_MS as Ns);
    let record = Record::new(None, clock.clone(), made_key::api_key());
    let maker = FakeMaker {
        w: w.clone(),
        asked: VecDeque::new(),
        streams: 0,
    };
    let plan = Plan {
        symbol: NAME.to_string(),
        coin: alpha_bot::types::Coin(0),
        tick: TICK,
        step: STEP,
        entry: 20 * E8,
        max_out: 45 * E8,
        offset_ms: 0,
        clock_error: NS_IN_MS,
        leave: false,
    };
    let lines: Rc<RefCell<Vec<String>>> = Rc::default();
    let told = lines.clone();
    let say = Box::new(move |line: &str| told.borrow_mut().push(line.to_string()));
    let signer = Writer::new(7, made_key::account());
    let mut probe = Probe::new(
        maker,
        NoGuard,
        Made(w.clone()),
        signer,
        record.clone(),
        clock,
        plan,
        say,
    );
    let result = probe.run();
    let messages = record
        .borrow()
        .messages
        .iter()
        .map(|m| m.text.clone())
        .collect();
    let lines = lines.borrow().clone();
    for line in &lines {
        println!("{line}");
    }
    Ran {
        w,
        result,
        lines,
        messages,
    }
}

#[test]
fn every_question_gets_its_line_and_it_ends_flat() {
    let r = probe(Ways::default());
    r.clean();
    for q in [
        "a1: STOP_MARKET",
        "a1: STOP with",
        "a1: TAKE_PROFIT",
        "a2",
        "a3",
        "a4",
        "b:",
        "b-race",
        "b-over",
        "a5",
        "c1",
        "c2",
        "d: priceMatch QUEUE with GTX",
        "d: priceMatch OPPONENT_5 with GTX",
        "e: one client id on both connections, resting",
        "e: one client id on both connections, crossing",
    ] {
        r.result(q);
    }
    assert!(r.result("a1: STOP_MARKET").ends_with("5 x taken"));
    // touched with no position: refused at the trigger by the made exchange
    assert!(r.result("a3").contains("REJECTED"), "{}", r.result("a3"));
    // the made exchange takes no rate under 0.1
    assert!(r
        .result("c1")
        .contains("0.05 % without activatePrice: refused 400 code -2007"));
    assert!(
        !r.result("c2").starts_with("RESULT c2: 0 "),
        "{}",
        r.result("c2")
    );
    let gtx = r.result("d: priceMatch OPPONENT_5 with GTX");
    assert!(gtx.contains("5 x refused code -5022"), "{gtx}");
    // resting: the second is refused; crossing: the first is filled and gone, and the second is a second order
    let resting = r.result("e: one client id on both connections, resting");
    assert!(
        resting.contains("refused code -4116, 1 orders"),
        "{resting}"
    );
    let crossing = r.result("e: one client id on both connections, crossing");
    assert!(crossing.contains("2 orders"), "{crossing}");
    let race = r.result("b-race");
    assert!(race.contains("long left 0.00000000"), "{race}");
}

#[test]
fn a_stop_refused_before_a_position_is_a_result_and_is_measured_after_the_fill() {
    let r = probe(Ways {
        refuse_bare: true,
        ..Default::default()
    });
    r.clean();
    let a1 = r.result("a1: STOP_MARKET");
    assert!(a1.ends_with("5 x refused 400 code -4509"), "{a1}");
    assert!(r.result("a3").contains("not taken: refused 400 code -4509"));
    // the entry is sent first, so the stop of the same millisecond meets a position and is taken
    assert!(r.result("b:").contains("median"), "{}", r.result("b:"));
}

#[test]
fn taken_but_never_fires_is_told_and_ends_flat() {
    let r = probe(Ways {
        never_fires: true,
        ..Default::default()
    });
    r.clean();
    let a3 = r.result("a3");
    assert!(a3.contains("touched, never fired, still stands"), "{a3}");
    let a4 = r.result("a4");
    assert!(a4.contains("touched, never fired"), "{a4}");
    assert!(r.result("b:").contains("stop's match not measured"));
    assert!(r.result("c2").starts_with("RESULT c2: 0 "));
}
