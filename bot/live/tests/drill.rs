//! The drill against the made exchange, in made time: all steps as written; one spoiled answer per step is found, and the drill
//! ends with the exchange flat by its own count.

#![cfg(target_os = "linux")]

#[path = "../../guard/tests/fake/mod.rs"]
mod fake;
#[path = "../../wire/tests/made_key/mod.rs"]
mod made_key;

use alpha_bot::types::{Coin, Ns, OwnStop, Px, Qty, Side, E8, NS_IN_MS};
use alpha_bot_guard::{Answer, Guard, Lane, Rest, Said};
use alpha_bot_hands::link::{Got, Link, Maker, Want};
use alpha_bot_hands::pulse::{Beat, NoGuard, Pulse, Reply};
use alpha_bot_hands::state::State;
use alpha_bot_hands::{Hands, Tick, Told};
use alpha_bot_live::drill::{Around, Clock, Drill, Plan, Record, Tap};
use alpha_bot_live::live::Waited;
use alpha_bot_wire::{recover, Account, Coins, Contract, Symbol, Writer};
use fake::Exchange;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::io;
use std::rc::Rc;

const TICK: Px = 1_000;
const STEP: Qty = E8 / 10;
const NAME: &str = "QQQUSDT";
const START_MS: i64 = 1_800_000_000_000;
/// The made book: ten steps each side of 1.00000; its prints go through both sides of it.
const MID: Px = E8;
const BID: Px = MID - 10 * TICK;
const ASK: Px = MID + 10 * TICK;

/// One answer of one step, spoiled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spoil {
    Nothing,
    /// (i)
    OneWay,
    /// (ii): another code for a question about no order.
    RoadCode,
    /// (iii): the stream says nothing of the cancel.
    NoStreamWord,
    /// (iv)
    OtherCode,
    /// (v), (vii): the exchange's list holds more than our ledger, once.
    PositionDiffers,
    /// (vi): the small close is refused.
    SmallRefused,
    /// (ix): the exchange's list shows something else than a stop.
    OtherStop,
    /// (x): the countdown is taken and never runs out.
    CountdownDead,
    /// (v): from the crossing step on every post-only is refused.
    PostOnlyAlways,
}

struct World {
    x: RefCell<Exchange>,
    now: Cell<Ns>,
    spoil: Cell<Spoil>,
    beats: RefCell<VecDeque<Vec<u8>>>,
    replies: RefCell<VecDeque<Reply>>,
    guard: RefCell<Guard<GuardRest>>,
    fired: Cell<u32>,
    /// The made time of each post-only refused, once the crossing step has had its own.
    refused: RefCell<Vec<i64>>,
    crossed: Cell<bool>,
    /// The drill's own stop's step, and whether the price is let down to the stops' level once a lot is held.
    own: Cell<Option<OwnStop>>,
    touched: Cell<bool>,
    /// The drill's exit paths: (stop-unfilled, spare-stop).
    exits: Cell<(bool, bool)>,
}

struct GuardRest(
    Rc<RefCell<Option<Rc<World>>>>,
    VecDeque<(Lane, io::Result<Answer>)>,
);

impl Rest for GuardRest {
    fn start(&mut self, lane: Lane, method: &'static str, path: String) {
        let world = self.0.borrow().clone().expect("a world");
        let (status, body) = world.x.borrow_mut().rest(method, &path);
        let answer = Answer {
            status,
            body: body.into_bytes(),
            ..Answer::default()
        };
        self.1.push_back((lane, Ok(answer)));
    }

    fn done(&mut self) -> Option<(Lane, io::Result<Answer>)> {
        self.1.pop_front()
    }
}

fn world(spoil: Spoil) -> Rc<World> {
    let mut x = Exchange::new(vec![NAME.to_string()], 1);
    x.now = START_MS;
    x.print(0, MID);
    let back = Rc::new(RefCell::new(None));
    let world = Rc::new(World {
        x: RefCell::new(x),
        now: Cell::new(START_MS * NS_IN_MS),
        spoil: Cell::new(spoil),
        refused: RefCell::new(Vec::new()),
        crossed: Cell::new(false),
        own: Cell::new(None),
        touched: Cell::new(true),
        exits: Cell::default(),
        beats: RefCell::default(),
        replies: RefCell::default(),
        guard: RefCell::new(Guard::new(
            GuardRest(back.clone(), VecDeque::new()),
            made_key::account(),
            500 * E8,
        )),
        fired: Cell::new(0),
    });
    *back.borrow_mut() = Some(world.clone());
    world
}

impl World {
    /// The spoiled answer is given once.
    fn spoils(&self, what: Spoil) -> bool {
        let yes = self.spoil.get() == what;
        if yes {
            self.spoil.set(Spoil::Nothing);
        }
        yes
    }

    /// One millisecond: the exchange, a print every fifth, the safety program.
    fn ms(&self) {
        self.now.set(self.now.get() + NS_IN_MS);
        let at = self.now.get();
        let ms = at / NS_IN_MS;
        {
            let mut x = self.x.borrow_mut();
            x.advance(ms);
            // the spare stop's level lies a tick from the middle: while its lot is held the price stays at the entry's, and
            // only `idle` takes it to the level
            let calm = if !self.exits.get().1 {
                None
            } else if x.positions[0][0].qty > 0 {
                Some(ASK - TICK)
            } else {
                (x.positions[0][1].qty > 0).then_some(BID + TICK)
            };
            if let Some(px) = calm {
                x.print(0, px);
            } else if ms % 5 == 0 {
                let side = if ms % 10 == 0 { 12 } else { -12 };
                x.print(0, MID + side * TICK);
            }
        }
        let beats: Vec<Vec<u8>> = self.beats.borrow_mut().drain(..).collect();
        let mut guard = self.guard.borrow_mut();
        for beat in beats {
            if let Some(reply) = guard.beat(&beat, at) {
                self.replies.borrow_mut().push_back(reply);
            }
        }
        guard.tick(tick(at), &mut |said| match said {
            Said::Fired(_) => self.fired.set(self.fired.get() + 1),
            Said::Flat => {}
            Said::Failing(what) => panic!("the guard: {what}"),
        });
    }
}

/// The made world has one clock for both.
fn tick(at: Ns) -> Tick {
    Tick { at, mono: at }
}

struct FakeLink {
    w: Rc<World>,
    /// `None` = the account's stream.
    conn: Option<usize>,
    /// Replies the spoil has made up.
    made: VecDeque<String>,
}

impl Waited for FakeLink {
    fn waited(&self) -> Option<std::os::fd::RawFd> {
        None
    }
}

impl Link for FakeLink {
    fn send(&mut self, text: &[u8]) -> io::Result<()> {
        let conn = self.conn.expect("nothing is sent on the stream");
        let text = std::str::from_utf8(text).unwrap();
        // the only close under 5 $: a market order for a handful of coins
        let small = text.contains("\"type\":\"MARKET\"");
        if small && text.contains("\"quantity\":\"4.") && self.w.spoils(Spoil::SmallRefused) {
            let id = text
                .split("\"id\":\"")
                .nth(1)
                .and_then(|r| r.split('"').next());
            self.made.push_back(format!(
                r#"{{"id":"{}","status":400,"error":{{"code":-4164,"msg":"made"}}}}"#,
                id.unwrap()
            ));
            return Ok(());
        }
        if self.w.spoil.get() == Spoil::PostOnlyAlways
            && self.w.crossed.get()
            && text.contains("\"timeInForce\":\"GTX\"")
        {
            let id = text
                .split("\"id\":\"")
                .nth(1)
                .and_then(|r| r.split('"').next());
            self.w
                .refused
                .borrow_mut()
                .push(self.w.now.get() / NS_IN_MS);
            self.made.push_back(format!(
                r#"{{"id":"{}","status":400,"error":{{"code":-5022,"msg":"made"}}}}"#,
                id.unwrap()
            ));
            return Ok(());
        }
        self.w.x.borrow_mut().send(conn, text);
        Ok(())
    }

    fn ping(&mut self) -> io::Result<()> {
        if let Some(conn) = self.conn {
            self.w.x.borrow_mut().ping(conn);
        }
        Ok(())
    }

    fn poll(&mut self, mut on: impl FnMut(&[u8])) -> io::Result<bool> {
        let got = {
            let mut x = self.w.x.borrow_mut();
            match self.conn {
                Some(c) => x.receive(c),
                None => {
                    let now = x.now;
                    x.events().map(|mut e| {
                        if now % 500 == 0 {
                            e.push("{\"e\":\"pong\"}".into());
                        }
                        e
                    })
                }
            }
        };
        let mut got = got.ok_or(io::ErrorKind::ConnectionReset)?;
        got.extend(self.made.drain(..));
        let mut any = false;
        for mut text in got {
            if self.conn.is_none()
                && text.contains("\"x\":\"CANCELED\"")
                && self.w.spoils(Spoil::NoStreamWord)
            {
                continue;
            }
            if text.contains("\"id\":\"q900003\"") && self.w.spoils(Spoil::RoadCode) {
                text = text.replace("-2013", "-1021");
            }
            if text.contains("-5022") {
                self.w.crossed.set(true);
            }
            if text.contains("-5022") && self.w.spoils(Spoil::OtherCode) {
                text = text.replace("-5022", "-2010");
            }
            any = true;
            on(text.as_bytes());
        }
        Ok(any)
    }
}

/// Connections take 20 ms to make, lists 10 ms to come.
struct FakeMaker {
    signer: Option<&'static Account>,
    w: Rc<World>,
    asked: VecDeque<(i64, Want)>,
}

impl Maker for FakeMaker {
    type Link = FakeLink;

    fn signer(&mut self, account: &'static Account) {
        self.signer = Some(account);
    }

    fn want(&mut self, what: Want) -> bool {
        let wait = if matches!(what, Want::Get(..) | Want::Rest { .. }) {
            10
        } else {
            20
        };
        let due = self.w.x.borrow().now + wait;
        self.asked.push_back((due, what));
        true
    }

    fn got(&mut self) -> Option<Got<FakeLink>> {
        let now = self.w.x.borrow().now;
        let at = self.asked.iter().position(|a| a.0 <= now)?;
        let (_, want) = self.asked.remove(at)?;
        let link = |conn| FakeLink {
            w: self.w.clone(),
            conn,
            made: VecDeque::new(),
        };
        Some(match want {
            Want::Api(i) => {
                let c = self.w.x.borrow_mut().connect();
                Got::Api(i, link(Some(c)))
            }
            Want::Stream(_) => {
                self.w.x.borrow_mut().open_stream();
                Got::Stream(link(None))
            }
            Want::Get(list, path, round) => {
                let path = std::str::from_utf8(path.as_bytes()).unwrap().to_string();
                let (status, body) = self.w.x.borrow_mut().rest("GET", &path);
                assert_eq!(status, 200);
                Got::List(list, round, body.into_bytes())
            }
            Want::Rest {
                post,
                path,
                key,
                at_ms,
                ..
            } => {
                let path = std::str::from_utf8(path.as_bytes()).unwrap().to_string();
                let method = if post { "POST" } else { "DELETE" };
                // the exchange's time is asked unsigned, its answer comes as the code
                let (status, code) = if path == alpha_bot_net::skew::PATH {
                    (200, self.w.x.borrow().now)
                } else {
                    // the real maker stamps and signs as it sends
                    let mut signed = path.clone().into_bytes();
                    let at = u64::try_from(at_ms).unwrap();
                    recover::stamp(self.signer.unwrap(), at, &mut signed);
                    let signed = String::from_utf8(signed).unwrap();
                    let (status, body) = self.w.x.borrow_mut().rest(method, &signed);
                    let code = serde_json::from_str::<serde_json::Value>(&body)
                        .ok()
                        .and_then(|v| v["code"].as_i64());
                    (status, if status == 200 { 0 } else { code.unwrap_or(-1) })
                };
                Got::Rest {
                    key,
                    post,
                    status,
                    code,
                }
            }
        })
    }
}

struct FakePulse(Rc<World>);

impl Pulse for FakePulse {
    fn beat(&mut self, beat: &[u8]) -> Beat {
        self.0.beats.borrow_mut().push_back(beat.to_vec());
        Beat::Sent
    }

    fn reply(&mut self) -> Option<Reply> {
        self.0.replies.borrow_mut().pop_front()
    }
}

struct Made(Rc<World>);

impl Around for Made {
    fn idle(&mut self, _: &mut Vec<libc::pollfd>) {
        self.0.ms();
        let mut x = self.0.x.borrow_mut();
        // a lot's own stop; for the spare stop's path, the side's close-all one
        let own = x.owns.iter().find(|o| o.due.is_none());
        let spare = x.algos.first().filter(|_| self.0.exits.get().1);
        let level = own
            .map(|o| (o.trigger, o.long))
            .or_else(|| spare.map(|a| (a.trigger, a.long)));
        if let Some((level, long)) = level {
            if self.0.touched.get() && x.positions[0][usize::from(!long)].qty > 0 {
                x.print(0, if long { level - TICK } else { level + TICK });
            }
        }
    }

    fn get(&mut self, path: &str) -> io::Result<(u16, Vec<u8>)> {
        let w = &self.0;
        let name = path.split('?').next().unwrap_or(path);
        let body = match name {
            "/fapi/v1/positionSide/dual" => {
                format!(r#"{{"dualSidePosition":{}}}"#, !w.spoils(Spoil::OneWay))
            }
            "/fapi/v1/symbolConfig" => {
                format!(r#"[{{"symbol":"{NAME}","marginType":"CROSSED","leverage":10}}]"#)
            }
            "/fapi/v3/balance" => r#"[{"asset":"USDT","availableBalance":"100.0"}]"#.into(),
            "/fapi/v1/ticker/bookTicker" => format!(
                r#"{{"symbol":"{NAME}","bidPrice":"{}","askPrice":"{}"}}"#,
                dec(BID),
                dec(ASK)
            ),
            "/fapi/v1/aggTrades" => {
                let x = w.x.borrow();
                format!(r#"[{{"p":"{}","T":{}}}]"#, dec(TICK), x.now)
            }
            _ => {
                let mut body = w.x.borrow_mut().rest("GET", path).1;
                let both = body.contains("LONG") && body.contains("SHORT");
                if name == "/fapi/v1/openAlgoOrders" && body != "[]" && w.spoils(Spoil::OtherStop) {
                    body = body.replace("STOP_MARKET", "TAKE_PROFIT_MARKET");
                }
                if name == "/fapi/v3/positionRisk" && both && w.spoils(Spoil::PositionDiffers) {
                    body = body.replacen("\"positionAmt\":\"", "\"positionAmt\":\"1", 1);
                }
                body
            }
        };
        Ok((200, body.into_bytes()))
    }

    fn post(&mut self, path: &str) -> io::Result<(u16, Vec<u8>)> {
        if path.contains("countdown") && self.0.spoils(Spoil::CountdownDead) {
            return Ok((200, b"{}".to_vec()));
        }
        let (status, body) = self.0.x.borrow_mut().rest("POST", path);
        Ok((status, body.into_bytes()))
    }

    fn delete(&mut self, path: &str) -> io::Result<(u16, Vec<u8>)> {
        let (status, body) = self.0.x.borrow_mut().rest("DELETE", path);
        Ok((status, body.into_bytes()))
    }
}

fn dec(v: i64) -> String {
    format!("{}.{:08}", v / E8, v % E8)
}

/// The drill's coin and a contract nobody has set to 10x cross: the margin list lacks it, the hands say `Mode` of it.
fn coins() -> Coins {
    let contract = |name: &str| Contract {
        symbol: Symbol::new(name.as_bytes()).unwrap(),
        tick: TICK,
        step: STEP,
    };
    Coins::new(vec![contract(NAME), contract("SHAREUSDT")])
}

struct Ran {
    w: Rc<World>,
    result: Result<(), String>,
    lines: Vec<String>,
    messages: Vec<String>,
    ledger: alpha_bot_hands::ledger::Ledger,
    left: State,
}

fn drill_with<P: Pulse>(w: Rc<World>, pulse: P, leave: bool) -> Ran {
    let at = w.clone();
    let clock: Clock = Rc::new(move || at.now.get());
    let record = Record::new(None, clock.clone(), made_key::api_key());
    let maker = FakeMaker {
        signer: None,
        w: w.clone(),
        asked: VecDeque::new(),
    };
    let start = 7;
    let hands = Hands::new(
        start,
        made_key::account(),
        coins(),
        Tap::new(maker, record.clone()),
        pulse,
        None,
    );
    let plan = Plan {
        symbol: NAME.to_string(),
        coin: Coin(0),
        tick: TICK,
        step: STEP,
        entry: 20 * E8,
        max_out: 45 * E8,
        offset_ms: 0,
        clock_error: NS_IN_MS,
        leave,
    };
    let lines: Rc<RefCell<Vec<String>>> = Rc::default();
    let told = lines.clone();
    let say = Box::new(move |line: &str| told.borrow_mut().push(line.to_string()));
    let signer = Writer::new(start, made_key::account());
    let mut drill = Drill::new(
        hands,
        Made(w.clone()),
        signer,
        record.clone(),
        clock,
        plan,
        say,
    );
    if let Some(kind) = w.own.get() {
        drill.own_stop(kind);
    }
    let (unfilled, spare) = w.exits.get();
    drill.exit_paths(unfilled, spare);
    let result = drill.run();
    let ledger = *drill.ledger();
    let left = drill.left(start);
    let messages = record
        .borrow()
        .messages
        .iter()
        .map(|m| m.text.clone())
        .collect();
    let lines = lines.borrow().clone();
    Ran {
        w,
        result,
        lines,
        messages,
        ledger,
        left,
    }
}

fn drill(spoil: Spoil) -> Ran {
    let w = world(spoil);
    let pulse = FakePulse(w.clone());
    drill_with(w, pulse, false)
}

fn own_drill(kind: OwnStop, touched: bool) -> Ran {
    let w = world(Spoil::Nothing);
    w.own.set(Some(kind));
    w.touched.set(touched);
    let pulse = FakePulse(w.clone());
    drill_with(w, pulse, false)
}

#[test]
fn the_own_stops_whole_road_ends_flat_with_nothing_standing() {
    made_key::both(the_own_stops_whole_road_ends_flat_with_nothing_standing_with);
}

fn the_own_stops_whole_road_ends_flat_with_nothing_standing_with() {
    for kind in [OwnStop::Market, OwnStop::Limit] {
        let r = own_drill(kind, true);
        assert_eq!(r.result, Ok(()), "{kind:?} {:#?}", r.lines);
        for line in &r.lines {
            println!("{line}");
        }
        assert!(
            r.lines.iter().any(|l| l == "own stop: PASS"),
            "{:#?}",
            r.lines
        );
        let x = r.w.x.borrow();
        assert!(x.flat() && r.ledger.flat() && x.owns.is_empty(), "{kind:?}");
        // a touched market stop fills at once and is counted; a limit one rests at the level and fills by a later print
        let at_once = if kind == OwnStop::Market { 2 } else { 0 };
        assert_eq!(
            (x.own_rest[0], x.own_tally[0]),
            (4, at_once),
            "{:#?}",
            r.lines
        );
        assert_eq!((x.guard_orders, r.w.fired.get()), (0, 0));
    }
}

#[test]
fn a_level_never_touched_ends_the_own_stops_step_flat_and_says_fail() {
    made_key::in_use(a_level_never_touched_ends_the_own_stops_step_flat_and_says_fail_with);
}

fn a_level_never_touched_ends_the_own_stops_step_flat_and_says_fail_with() {
    let r = own_drill(OwnStop::Market, false);
    assert!(r.result.is_err(), "{:#?}", r.lines);
    let said = |part: &str| r.lines.iter().any(|l| l.contains(part));
    assert!(
        said("own stop: FAIL the level was not touched"),
        "{:#?}",
        r.lines
    );
    let x = r.w.x.borrow();
    assert!(x.flat() && r.ledger.flat() && x.owns.is_empty());
}

fn exit_drill(unfilled: bool, spare: bool, touched: bool) -> Ran {
    let w = world(Spoil::Nothing);
    w.exits.set((unfilled, spare));
    w.touched.set(touched);
    let pulse = FakePulse(w.clone());
    drill_with(w, pulse, false)
}

#[test]
fn a_stop_not_filled_is_sold_by_market_and_the_spare_stop_sells_alone() {
    made_key::both(a_stop_not_filled_is_sold_by_market_and_the_spare_stop_sells_alone_with);
}

fn a_stop_not_filled_is_sold_by_market_and_the_spare_stop_sells_alone_with() {
    for (unfilled, spare, name) in [(true, false, "stop-unfilled"), (false, true, "spare-stop")] {
        let r = exit_drill(unfilled, spare, true);
        for line in &r.lines {
            println!("{line}");
        }
        assert_eq!(r.result, Ok(()), "{name} {:#?}", r.lines);
        for side in ["long", "short"] {
            let head = format!("{name} {side}: PASS");
            assert!(
                r.lines.iter().any(|l| l.starts_with(&head)),
                "{:#?}",
                r.lines
            );
        }
        let x = r.w.x.borrow();
        assert!(x.flat() && r.ledger.flat() && x.owns.is_empty() && x.algos.is_empty());
        // the moved limit filled nothing; the spare stop sold both lots
        assert_eq!(x.own_tally[0], 0, "{:#?}", r.lines);
        assert_eq!(x.stops_hit, if spare { 2 } else { 0 }, "{:#?}", r.lines);
        assert_eq!((x.guard_orders, r.w.fired.get()), (0, 0));
    }
}

#[test]
fn an_exchange_that_never_triggers_ends_both_exit_paths_flat_and_says_fail() {
    made_key::in_use(an_exchange_that_never_triggers_ends_both_exit_paths_flat_and_says_fail_with);
}

fn an_exchange_that_never_triggers_ends_both_exit_paths_flat_and_says_fail_with() {
    for (unfilled, spare, name) in [(true, false, "stop-unfilled"), (false, true, "spare-stop")] {
        let r = exit_drill(unfilled, spare, false);
        assert!(r.result.is_err(), "{:#?}", r.lines);
        for side in ["long", "short"] {
            let head = format!("{name} {side}: FAIL");
            assert!(
                r.lines.iter().any(|l| l.starts_with(&head)),
                "{:#?}",
                r.lines
            );
        }
        let x = r.w.x.borrow();
        assert!(x.flat() && r.ledger.flat() && x.owns.is_empty() && x.algos.is_empty());
    }
}

#[test]
fn all_steps_as_written_end_flat_and_no_key_is_written() {
    made_key::both(all_steps_as_written_end_flat_and_no_key_is_written_with);
}

fn all_steps_as_written_end_flat_and_no_key_is_written_with() {
    let r = drill(Spoil::Nothing);
    assert_eq!(r.result, Ok(()), "{:#?}", r.lines);
    assert_eq!(r.lines.len(), 13, "{:#?}", r.lines);
    assert!(
        r.lines.iter().any(|l| l.contains("is taken again")),
        "{:#?}",
        r.lines
    );
    for line in &r.lines {
        println!("{line}");
    }
    // the stops of both sides placed and, flat, gone; a countdown of the hands, then the drill's own, which ran out
    let x = r.w.x.borrow();
    assert!(x.stops_placed >= 2 && x.algos.is_empty());
    assert!(x.countdowns_set >= 2 && x.counted_out >= 1);
    drop(x);
    assert!(
        r.lines.iter().all(|l| l.ends_with(": as written")),
        "{:#?}",
        r.lines
    );
    let x = r.w.x.borrow();
    assert!(x.flat() && r.ledger.flat());
    assert!(x.most_cost <= i128::from(45 * E8), "{}", x.most_cost);
    assert_eq!((x.guard_orders, r.w.fired.get()), (0, 0));
    assert!(r.messages.len() > 40);
    for m in &r.messages {
        let key = std::str::from_utf8(made_key::api_key()).unwrap();
        assert!(!m.contains(key) && !m.contains(made_key::SECRET), "{m}");
        let signed = m.split("signature").nth(1);
        assert!(signed.is_none_or(|s| s.contains("***")), "{m}");
    }
}

#[test]
fn a_number_the_exchange_has_had_leaves_the_long_bare_until_the_hands_put_it_back() {
    made_key::in_use(
        a_number_the_exchange_has_had_leaves_the_long_bare_until_the_hands_put_it_back_with,
    );
}

fn a_number_the_exchange_has_had_leaves_the_long_bare_until_the_hands_put_it_back_with() {
    let w = world(Spoil::Nothing);
    w.x.borrow_mut().spent = true;
    let pulse = FakePulse(w.clone());
    let r = drill_with(w, pulse, false);
    assert_eq!(r.result, Ok(()), "{:#?}", r.lines);
    let step = r.lines.iter().find(|l| l.starts_with("(ix-b)"));
    let step = step.expect("the step");
    println!("{step}");
    assert!(step.contains("is not taken again"), "{step}");
    assert!(step.contains("code -4116"), "{step}");
    assert!(r.w.x.borrow().flat());
}

#[test]
fn a_spoiled_answer_of_any_step_is_found_and_ends_flat() {
    made_key::both(a_spoiled_answer_of_any_step_is_found_and_ends_flat_with);
}

fn a_spoiled_answer_of_any_step_is_found_and_ends_flat_with() {
    for (spoil, step) in [
        (Spoil::OneWay, "(i)"),
        (Spoil::RoadCode, "(ii)"),
        (Spoil::NoStreamWord, "(iii)"),
        (Spoil::OtherCode, "(iv)"),
        (Spoil::PositionDiffers, "(vii)"),
        (Spoil::SmallRefused, "(vi)"),
        (Spoil::OtherStop, "(ix)"),
        (Spoil::CountdownDead, "(x)"),
    ] {
        let r = drill(spoil);
        let why = r.result.clone().expect_err("a difference");
        println!("{spoil:?}: {why}");
        assert!(
            why.starts_with(&format!("{step} DIFFERENT: ")),
            "{spoil:?}: {:#?}",
            r.lines
        );
        assert_eq!(r.w.spoil.get(), Spoil::Nothing, "{spoil:?} was not met");
        let x = r.w.x.borrow();
        assert!(x.flat(), "{spoil:?}: {:#?}", r.lines);
        let end = r.lines.last().unwrap();
        if spoil == Spoil::OneWay {
            assert_eq!(end, "stopped: nothing was sent");
            assert_eq!(x.placed, 0);
        } else {
            assert_eq!(end, "stopped: all cancelled and closed, the coin is flat");
        }
    }
}

/// `--leave-a-lot`, then a start on the state it wrote: the long is told to the core.
#[test]
fn a_lot_left_open_is_told_to_the_next_start() {
    made_key::both(a_lot_left_open_is_told_to_the_next_start_with);
}

fn a_lot_left_open_is_told_to_the_next_start_with() {
    let w = world(Spoil::Nothing);
    let r = drill_with(w, NoGuard, true);
    assert_eq!(r.result, Ok(()), "{:#?}", r.lines);
    assert!(!r.w.x.borrow().flat() && !r.ledger.flat());
    let w = r.w;
    // its own fill is the last trade the state knows: a start asks the account for newer ones only
    let saved = r.left;
    let now = w.now.get() / NS_IN_MS;
    assert!(saved.ledger == r.ledger && saved.run == 7 && saved.written_ms == now);
    assert!(
        saved.mark_ms > START_MS && saved.mark_ms <= now,
        "{}",
        saved.mark_ms
    );
    let maker = FakeMaker {
        signer: None,
        w: w.clone(),
        asked: VecDeque::new(),
    };
    let mut hands = Hands::new(8, made_key::account(), coins(), maker, NoGuard, Some(saved));
    // The start sells nothing itself: the long is told to the core, which sells it (`bot/guard/tests/whole.rs`).
    let mut told = 0;
    for _ in 0..5_000 {
        w.ms();
        hands.clock_error(NS_IN_MS);
        hands.poll(tick(w.now.get()));
        while let Some(word) = hands.told() {
            if let Told::Position { side, qty, .. } = word {
                told = if side == Side::Long { qty } else { told };
            }
        }
        hands.rest(tick(w.now.get()));
    }
    assert!(hands.settled() && told > 0, "the long is not told");
}

/// A post-only refused again and again: a second between tries, five of them, then the drill says so and ends flat.
#[test]
fn a_refused_post_only_waits_a_second_and_is_given_up_after_five() {
    made_key::both(a_refused_post_only_waits_a_second_and_is_given_up_after_five_with);
}

fn a_refused_post_only_waits_a_second_and_is_given_up_after_five_with() {
    let r = drill(Spoil::PostOnlyAlways);
    let why = r.result.clone().expect_err("a difference");
    assert!(
        why.starts_with("(v) DIFFERENT: ") && why.contains("-5022"),
        "{why}"
    );
    let at = r.w.refused.borrow().clone();
    // two sides of a step may be refused in one round
    assert!((5..=10).contains(&at.len()), "{at:?}");
    assert!(at[at.len() - 1] - at[0] >= 4_000, "{at:?}");
    assert!(r.w.x.borrow().flat(), "{:#?}", r.lines);
}
