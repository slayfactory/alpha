//! The whole path: core + hands + a made exchange + the guard, in made time. The exchange's own count judges.

mod fake;
#[path = "../../wire/tests/made_key/mod.rs"]
mod made_key;

use std::cell::RefCell;
use std::collections::VecDeque;
use std::io;
use std::rc::Rc;

use alpha_bot::coin::Rules;
use alpha_bot::main_loop::{Bot, Settings};
use alpha_bot::size::{self, Risk};
use alpha_bot::types::{Coin, Event, Note, Ns, Print, Px, Side, Timed, E8, NS_IN_MS};
use alpha_bot_guard::{Answer, Guard, Lane, Rest, Said, Why};
use alpha_bot_hands::link::{Got, Link, Maker, Want};
use alpha_bot_hands::pulse::{self, Beat, Pulse, Reply};
use alpha_bot_hands::rig::{Record, Rig};
use alpha_bot_hands::state::State;
use alpha_bot_hands::stops::STOP_BPS;
use alpha_bot_hands::{Hands, Tick, Trouble};
use alpha_bot_net::skew;
use alpha_bot_wire::recover;
use alpha_bot_wire::{Account, Coins, Contract, Symbol};
use fake::{Exchange, Faults, Rng, HARD};

type Shared = Rc<RefCell<Exchange>>;

struct FakeLink {
    x: Shared,
    /// `None` = the account's stream.
    conn: Option<usize>,
}

impl Link for FakeLink {
    fn send(&mut self, text: &[u8]) -> io::Result<()> {
        let mut x = self.x.borrow_mut();
        let conn = self.conn.expect("nothing is sent on the stream");
        if x.conns[conn].cut {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        x.send(conn, std::str::from_utf8(text).unwrap());
        Ok(())
    }

    fn ping(&mut self) -> io::Result<()> {
        if let Some(conn) = self.conn {
            self.x.borrow_mut().ping(conn);
        }
        Ok(())
    }

    fn poll(&mut self, mut on: impl FnMut(&[u8])) -> io::Result<bool> {
        let got = match self.conn {
            Some(c) => self.x.borrow_mut().receive(c),
            None => {
                let mut x = self.x.borrow_mut();
                let events = x.events();
                // the made stream is alive as long as it stands
                events.map(|mut e| {
                    if x.now % 500 == 0 {
                        e.push("{\"e\":\"pong\"}".into());
                    }
                    e
                })
            }
        };
        let got = got.ok_or(io::ErrorKind::ConnectionReset)?;
        for text in &got {
            on(text.as_bytes());
        }
        Ok(!got.is_empty())
    }
}

/// Connections take 20 ms to make, lists 10 ms to come.
struct FakeMaker {
    x: Shared,
    asked: VecDeque<(i64, Want)>,
    signer: Option<&'static Account>,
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
        let due = self.x.borrow().now + wait;
        self.asked.push_back((due, what));
        true
    }

    fn got(&mut self) -> Option<Got<FakeLink>> {
        let now = self.x.borrow().now;
        let at = self.asked.iter().position(|a| a.0 <= now)?;
        let (_, want) = self.asked.remove(at)?;
        let link = |conn| FakeLink {
            x: self.x.clone(),
            conn,
        };
        Some(match want {
            Want::Api(i) => {
                let c = self.x.borrow_mut().connect();
                Got::Api(i, link(Some(c)))
            }
            Want::Stream(_) => {
                self.x.borrow_mut().open_stream();
                Got::Stream(link(None))
            }
            Want::Get(list, path, round) => {
                let path = std::str::from_utf8(path.as_bytes()).unwrap().to_string();
                let (status, body) = self.x.borrow_mut().rest("GET", &path);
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
                let time = path.as_bytes() == skew::PATH.as_bytes();
                let mut signed = path.as_bytes().to_vec();
                if !time {
                    let at = u64::try_from(at_ms).unwrap();
                    recover::stamp(self.signer.unwrap(), at, &mut signed);
                }
                let path = String::from_utf8(signed).unwrap();
                let method = match (time, post) {
                    (true, _) => "GET",
                    (_, true) => "POST",
                    (_, false) => "DELETE",
                };
                let (status, body) = self.x.borrow_mut().rest(method, &path);
                let code = if status == 200 && !time {
                    0
                } else {
                    body.trim_matches(|c: char| !c.is_ascii_digit() && c != '-')
                        .rsplit(':')
                        .next()
                        .and_then(|c| c.parse().ok())
                        .unwrap_or(0)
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

#[derive(Default)]
struct Wire {
    beats: VecDeque<Vec<u8>>,
    replies: VecDeque<Reply>,
}

struct FakePulse(Rc<RefCell<Wire>>);

impl Pulse for FakePulse {
    fn beat(&mut self, beat: &[u8]) -> Beat {
        self.0.borrow_mut().beats.push_back(beat.to_vec());
        Beat::Sent
    }

    fn reply(&mut self) -> Option<Reply> {
        self.0.borrow_mut().replies.pop_front()
    }
}

struct GuardRest(Shared, VecDeque<(Lane, io::Result<Answer>)>);

impl GuardRest {
    fn new(x: Shared) -> GuardRest {
        GuardRest(x, VecDeque::new())
    }
}

/// The made exchange answers at once; the guard hears it at its next turn.
impl Rest for GuardRest {
    fn start(&mut self, lane: Lane, method: &'static str, path: String) {
        let (status, body) = self.0.borrow_mut().rest(method, &path);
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

#[derive(Default)]
struct Log {
    alarms: Vec<Trouble>,
    closed: u64,
    entries: u64,
    state: Option<State>,
    disk_broken: bool,
}

impl Record for Log {
    fn note(&mut self, note: Note, at: Ns) {
        if std::env::var_os("DBG").is_some() {
            eprintln!("NOTE {} {note:?}", at / NS_IN_MS - START_MS);
        }
        match note {
            Note::Closed { .. } => self.closed += 1,
            Note::Bounce { sent: Ok(_), .. } => self.entries += 1,
            _ => {}
        }
    }

    fn alarm(&mut self, what: Trouble, _: Ns) {
        self.alarms.push(what);
    }

    fn state(&mut self, state: &State) -> bool {
        self.state = Some(*state);
        true
    }

    fn disk_ok(&mut self) -> bool {
        !self.disk_broken
    }
}

const TICK: Px = 1_000;

fn coins(names: &[String]) -> Coins {
    Coins::new(
        names
            .iter()
            .map(|n| Contract {
                symbol: Symbol::new(n.as_bytes()).unwrap(),
                tick: TICK,
                step: E8 / 10,
            })
            .collect(),
    )
}

/// The whole bot, its guard and the exchange, one millisecond at a time.
struct World {
    x: Shared,
    rig: Rig<Bot, FakeMaker, FakePulse>,
    guard: Guard<GuardRest>,
    wire: Rc<RefCell<Wire>>,
    log: Log,
    fired: Vec<Why>,
    guard_flat: bool,
    now: i64,
}

const START_MS: i64 = 1_800_000_000_000;

/// The made world has one clock for both.
fn tick(ms: i64) -> Tick {
    Tick {
        at: ms * NS_IN_MS,
        mono: ms * NS_IN_MS,
    }
}

impl World {
    fn new(names: Vec<String>, set: Settings, seed: u64, saved: Option<State>) -> World {
        let coins = coins(&names);
        let rules: Vec<Rules> = (0..names.len())
            .map(|_| Rules::new(TICK, E8 / 10, 5 * E8, true, false, Some(TICK)))
            .collect();
        let x = Rc::new(RefCell::new(Exchange::new(names, seed)));
        x.borrow_mut().now = START_MS;
        let wire = Rc::new(RefCell::new(Wire::default()));
        let maker = FakeMaker {
            x: x.clone(),
            asked: VecDeque::new(),
            signer: None,
        };
        let hands = Hands::new(
            7,
            made_key::account(),
            coins,
            maker,
            FakePulse(wire.clone()),
            saved,
        );
        let risk = saved.map_or_else(Risk::default, |s| s.risk);
        World {
            rig: Rig::new(Bot::new(set, &rules), hands, risk),
            guard: Guard::new(GuardRest::new(x.clone()), made_key::account(), 500 * E8),
            x,
            wire,
            log: Log::default(),
            fired: Vec::new(),
            guard_flat: false,
            now: START_MS,
        }
    }

    fn guard_turn(&mut self) {
        let at = self.now * NS_IN_MS;
        let beats: Vec<Vec<u8>> = self.wire.borrow_mut().beats.drain(..).collect();
        for beat in beats {
            if let Some(reply) = self.guard.beat(&beat, at) {
                self.wire.borrow_mut().replies.push_back(reply);
            }
        }
        let (fired, flat) = (&mut self.fired, &mut self.guard_flat);
        self.guard.tick(tick(self.now), &mut |said| match said {
            Said::Fired(why) => fired.push(why),
            Said::Flat => *flat = true,
            Said::Failing(what) => panic!("the guard: {what}"),
        });
    }

    /// One ms: the prints, the exchange, the bot (unless it is dead), the guard.
    fn ms(&mut self, prints: &[(u16, Px, bool)], alive: bool) {
        self.now += 1;
        {
            let mut x = self.x.borrow_mut();
            x.advance(self.now);
            for &(coin, px, _) in prints {
                x.print(usize::from(coin), px);
            }
        }
        if alive {
            let at = self.now * NS_IN_MS;
            if self.now % 100 == 1 {
                self.rig.hands.clock_error(NS_IN_MS);
            }
            self.rig.turn(tick(self.now), &mut self.log);
            for &(coin, px, taker_buy) in prints {
                let print = Print {
                    coin: Coin(coin),
                    px,
                    qty: 1_000 * E8,
                    t_ms: self.now,
                    id: 0,
                    taker_buy,
                };
                let t = Timed {
                    at,
                    ev: Event::Print(print),
                };
                self.rig.event(t, at, &mut self.log);
            }
        }
        self.guard_turn();
    }

    fn run_ms(&mut self, n: i64) {
        for _ in 0..n {
            self.ms(&[], true);
        }
    }
}

/// One coin's walk: now and then a stick of 6 - 10 % that comes back in steps.
#[derive(Clone, Copy)]
struct Walk {
    px: Px,
    left: u32,
    dir: i64,
}

const HOME: Px = 100 * E8;

impl Walk {
    fn step(&mut self, rng: &mut Rng, stick_in: u64) -> Px {
        if self.left > 0 {
            self.left -= 1;
            let back = if rng.below(4) == 0 { 1 } else { -1 };
            self.px += self.dir * back * HOME / 120;
        } else if stick_in > 0 && rng.below(stick_in) == 0 {
            self.dir = if rng.below(2) == 0 { -1 } else { 1 };
            self.px += self.dir * HOME * (6 + rng.below(5) as i64) / 100;
            self.left = 3 + rng.below(8) as u32;
        } else {
            self.px += (rng.below(41) as i64 - 20) * TICK + (HOME - self.px) / 64;
        }
        self.px = self.px.clamp(HOME / 2, HOME * 2) / TICK * TICK;
        self.px
    }
}

const COINS: usize = 60;
const WARM_MS: i64 = 1_100_000;

struct Tape {
    walks: [Walk; COINS],
    rng: Rng,
}

impl Tape {
    fn new(seed: u64) -> Tape {
        Tape {
            walks: [Walk {
                px: HOME,
                left: 0,
                dir: 1,
            }; COINS],
            rng: Rng(seed),
        }
    }

    fn next(&mut self, stick_in: u64) -> [(u16, Px, bool); 1] {
        let c = self.rng.below(COINS as u64) as usize;
        let px = self.walks[c].step(&mut self.rng, stick_in);
        [(c as u16, px, self.rng.below(2) == 0)]
    }
}

fn names(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("C{i:03}USDT")).collect()
}

fn flat_20() -> Settings {
    Settings {
        size: size::Settings {
            flat: Some(20 * E8),
            ..size::Settings::default()
        },
        ..Settings::default()
    }
}

fn warm(world: &mut World, tape: &mut Tape) {
    for _ in 0..WARM_MS {
        let p = tape.next(0);
        world.ms(&p, true);
    }
}

#[test]
fn the_told_trade_of_spec_17_ends_flat() {
    made_key::both(the_told_trade_of_spec_17_ends_flat_with);
}

fn the_told_trade_of_spec_17_ends_flat_with() {
    let mut w = World::new(names(1), Settings::default(), 1, None);
    // the tape was told with no road: with one the post-only entry arrives after the price is back above it
    w.x.borrow_mut().road = 0;
    let p = |steps: i64| steps * TICK;
    let h = START_MS + 1_200_000 - 52_196;
    let at = |w: &mut World, to: i64, px: Px| {
        while w.now < to - 1 {
            w.ms(&[], true);
        }
        w.ms(&[(0, px, true)], true);
    };
    let mut t = w.now + 250;
    while t < h + 52_196 {
        at(&mut w, t, p(98_501));
        t += 250;
    }
    for (ms, px) in [
        (52_196, 98_501),
        (53_182, 99_000),
        (53_195, 102_350),
        (53_196, 103_510),
    ] {
        at(&mut w, h + ms, p(px));
    }
    w.ms(&[(0, p(103_530), true), (0, p(96_600), false)], true);
    for (ms, px) in [
        (53_199, 104_000),
        (53_200, 104_060),
        (53_201, 104_130),
        (53_204, 104_338),
        (53_206, 104_487),
        (53_212, 100_187),
        (53_216, 100_100),
        (53_230, 100_100),
    ] {
        at(&mut w, h + ms, p(px));
    }
    let mut px = p(100_000);
    let mut t = h + 53_250;
    while t < h + 70_000 {
        at(&mut w, t, px);
        px = if t < h + 56_600 {
            px - p(380)
        } else {
            (px + p(150)).min(p(96_600))
        };
        t += 250;
    }
    let x = w.x.borrow();
    let kinds: Vec<_> = x
        .orders
        .iter()
        .map(|o| (o.market, o.buy, o.status))
        .collect();
    assert!(x.flat(), "{kinds:?}");
    // the entry sold, the take bought, the rest bought at a bar's end
    assert_eq!(
        kinds,
        [
            (false, false, "FILLED"),
            (false, true, "FILLED"),
            (true, true, "FILLED")
        ],
        "{:?}",
        w.log.alarms
    );
    assert_eq!(
        (x.orders[0].px, x.orders[0].qty),
        (p(103_479), 36_450_000_000)
    );
    assert!(w.fired.is_empty() && x.guard_orders == 0, "{:?}", w.fired);
    assert_eq!(w.log.closed, 2);
}

/// 1 000 lots and more under the hard faults: flat by the exchange's count, orders bounded, the guard quiet.
/// The long walk with its faults; `stops` = the resting stops switched on. What came out of it, for the two to be compared.
fn walk(stops: Option<u32>) -> (World, String) {
    let mut w = World::new(names(COINS), flat_20(), 0x1129, None);
    w.rig.hands.resting_stop(stops);
    let mut tape = Tape::new(0x2545_f491_4f6c_dd1d);
    warm(&mut w, &mut tape);
    w.x.borrow_mut().faults = HARD;
    for _ in 0..16_000_000 {
        if w.log.entries >= 2_800 {
            break;
        }
        let p = tape.next(400);
        w.ms(&p, true);
    }
    // the faults stop, the sticks stop, the open lots end; then the tape stops and the silence sells all
    w.x.borrow_mut().faults = Faults::default();
    for _ in 0..120_000 {
        let p = tape.next(0);
        w.ms(&p, true);
    }
    w.run_ms(60_000);
    let x = w.x.borrow();
    let lots = x.orders.iter().filter(|o| o.gtx && o.filled > 0).count();
    println!(
        "entries {}, lots {lots}, placed {}, cuts {}, closed pieces {}, most cost {} $, alarms {}",
        w.log.entries,
        x.placed,
        x.cuts,
        w.log.closed,
        x.most_cost / i128::from(E8),
        w.log.alarms.len()
    );
    let mut kinds: std::collections::BTreeMap<String, u32> = Default::default();
    for a in &w.log.alarms {
        *kinds.entry(format!("{a:?}")).or_default() += 1;
    }
    println!("ALARMS {kinds:?} ran {} ms", w.now - START_MS);
    let same = format!(
        "{} {lots} {} {} {} {} {kinds:?} {}",
        w.log.entries, x.placed, x.cuts, w.log.closed, x.most_cost, w.now
    );
    assert!(lots >= 1_000, "{lots}");
    assert!(x.cuts > 0);
    assert!(w.fired.is_empty() && x.guard_orders == 0, "{:?}", w.fired);
    assert!(x.refused_keys.is_empty(), "{:?}", x.refused_keys);
    assert!(x.flat(), "open: {} orders", x.open_orders());
    assert_eq!(w.rig.core.lots(), 0);
    assert!(w.rig.hands.ledger().flat());
    assert!(x.placed < 4 * w.log.entries + 100, "{}", x.placed);
    assert!(x.most_cost <= i128::from(500 * E8));
    drop(x);
    (w, same)
}

#[test]
fn a_thousand_lots_with_cuts_end_flat_and_the_guard_stays_quiet() {
    made_key::in_use(a_thousand_lots_with_cuts_end_flat_and_the_guard_stays_quiet_with);
}

fn a_thousand_lots_with_cuts_end_flat_and_the_guard_stays_quiet_with() {
    let (_, without) = walk(None);
    // with a resting stop that the made tape's jumps do not reach: our own stop is first in every lot, the results are the same
    let (w, with) = walk(Some(2 * STOP_BPS));
    assert_eq!(with, without);
    assert_eq!(w.x.borrow().stops_hit, 0);
    // at 10 % the made tape jumps over some stops of ours in one print: those lots are closed by the exchange and end as well
    let (ten, _) = walk(Some(STOP_BPS));
    assert!(
        ten.x.borrow().stops_hit <= 10,
        "{}",
        ten.x.borrow().stops_hit
    );
    let x = w.x.borrow();
    assert!(x.stops_placed >= 100, "{}", x.stops_placed);
    assert!(x.algos.is_empty(), "{} stops left", x.algos.len());
    // a countdown ran for each coin with a resting entry, and none ran out under a living bot
    assert!(x.countdowns_set >= 100, "{}", x.countdowns_set);
    assert_eq!(x.counted_out, 0);
    assert!(x.countdowns.is_empty());
}

/// The machine and its network are dead: neither the bot nor the guard. Every countdown has long run out when the price runs
/// against every side held: the stops must have outlived them.
#[test]
fn a_dead_machine_is_sold_out_by_the_resting_stops() {
    made_key::in_use(a_dead_machine_is_sold_out_by_the_resting_stops_with);
}

fn a_dead_machine_is_sold_out_by_the_resting_stops_with() {
    let mut w = World::new(names(COINS), flat_20(), 3, None);
    let mut tape = Tape::new(99);
    warm(&mut w, &mut tape);
    let held = |w: &World| {
        let x = w.x.borrow();
        let sides = x.positions.iter().enumerate();
        sides
            .flat_map(|(c, p)| [(c, true, p[0].qty), (c, false, p[1].qty)])
            .filter(|s| s.2 > 0)
            .map(|s| (s.0, s.1))
            .collect::<Vec<_>>()
    };
    for _ in 0..2_000_000 {
        let p = tape.next(400);
        w.ms(&p, true);
        // with no entry left on a held coin: what closes may rest
        let sides = held(&w);
        let enters = |c: usize| {
            let x = w.x.borrow();
            let mut orders = x.orders.iter();
            orders.any(|o| o.coin == c && o.open() && o.gtx)
        };
        if sides.len() >= 2 && !sides.iter().any(|s| enters(s.0)) {
            break;
        }
    }
    // the requests of the stops and of the countdowns arrive
    w.run_ms(50);
    let sides = held(&w);
    assert!(sides.len() >= 2);
    for &(coin, long) in &sides {
        let x = w.x.borrow();
        assert!(x.algos.iter().any(|a| a.coin == coin && a.long == long));
    }
    let (placed, mut now) = (w.x.borrow().placed, w.now + 300_000);
    w.x.borrow_mut().advance(now);
    for &(coin, long) in &sides {
        let from = w.x.borrow().last[coin];
        for percent in 1..=60 {
            now += 1;
            let mut x = w.x.borrow_mut();
            x.advance(now);
            let away = from / 100 * percent / 2;
            x.print(coin, if long { from - away } else { from + away });
        }
    }
    let x = w.x.borrow();
    assert!(x.positions.iter().all(|p| p[0].qty == 0 && p[1].qty == 0));
    assert!(x.stops_hit >= 2);
    assert_eq!((x.placed, x.guard_orders), (placed, 0));
}

/// The bot killed with coins open: the guard cancels and sells all, once, a second later.
#[test]
fn a_killed_bot_is_sold_out_by_the_guard_and_stays_fenced() {
    made_key::in_use(a_killed_bot_is_sold_out_by_the_guard_and_stays_fenced_with);
}

fn a_killed_bot_is_sold_out_by_the_guard_and_stays_fenced_with() {
    let mut w = World::new(names(COINS), flat_20(), 3, None);
    let mut tape = Tape::new(99);
    warm(&mut w, &mut tape);
    for _ in 0..2_000_000 {
        let p = tape.next(400);
        w.ms(&p, true);
        let x = w.x.borrow();
        if x.positions.iter().flatten().filter(|p| p.qty > 0).count() >= 2 {
            break;
        }
    }
    assert!(!w.x.borrow().flat());
    assert!(w.fired.is_empty());
    let died = w.now;
    while w.fired.is_empty() && w.now < died + 3_000 {
        w.ms(&[], false);
    }
    assert_eq!(w.fired, [Why::Silence]);
    assert!(
        w.now - died >= 900 && w.now - died <= 1_100,
        "{}",
        w.now - died
    );
    for _ in 0..2_000 {
        w.ms(&[], false);
    }
    assert!(w.x.borrow().flat() && w.guard_flat);
    // it was only stalled: it wakes, and sends nothing
    let placed = w.x.borrow().placed;
    for _ in 0..5_000 {
        let p = tape.next(50);
        w.ms(&p, true);
    }
    assert_eq!(w.x.borrow().placed, placed);
    assert!(w.x.borrow().flat());
    assert!(w.log.alarms.contains(&Trouble::Fired));
}

#[test]
fn the_guard_fires_on_what_it_does_not_know_and_on_too_much() {
    made_key::both(the_guard_fires_on_what_it_does_not_know_and_on_too_much_with);
}

fn the_guard_fires_on_what_it_does_not_know_and_on_too_much_with() {
    for (qty, why) in [(E8 / 10, Why::Unknown), (6 * E8, Why::Over)] {
        let x = Rc::new(RefCell::new(Exchange::new(names(2), 1)));
        {
            let mut x = x.borrow_mut();
            x.last[1] = HOME;
            x.positions[1][0] = fake::Position {
                qty,
                cost: i128::from(HOME) * i128::from(qty) / i128::from(E8),
            };
        }
        let mut guard = Guard::new(GuardRest::new(x.clone()), made_key::account(), 500 * E8);
        let mut beat = [0; pulse::BEAT_MAX];
        // the bot names coin 0 only
        let name = Symbol::new(b"C000USDT").unwrap();
        let mut said = Vec::new();
        for ms in 0..3_000 {
            let at = (START_MS + ms) * NS_IN_MS;
            if ms % 100 == 0 {
                let (n, _) = pulse::write(&mut beat, at, 1, [name].into_iter());
                guard.beat(&beat[..n], at);
            }
            // the exchange stamps by the same clock as the guard: nothing is refused for its age
            x.borrow_mut().now = START_MS + ms;
            guard.tick(tick(START_MS + ms), &mut |s| said.push(s));
        }
        assert!(x.borrow().refused_keys.is_empty());
        assert_eq!(said, [Said::Fired(why), Said::Flat]);
        assert!(x.borrow().flat());
    }
}

/// A restart: whatever the exchange holds is told to the core, which sells it; what differs from the disk is said.
#[test]
fn a_restart_hands_the_coins_to_the_core() {
    made_key::in_use(a_restart_hands_the_coins_to_the_core_with);
}

fn a_restart_hands_the_coins_to_the_core_with() {
    let mut w = World::new(names(COINS), flat_20(), 5, None);
    let mut tape = Tape::new(7);
    warm(&mut w, &mut tape);
    for _ in 0..2_000_000 {
        let p = tape.next(400);
        w.ms(&p, true);
        if w.rig.hands.ledger().holdings().count() >= 2 {
            break;
        }
    }
    // no fill is on its way
    w.run_ms(50);
    let saved = w.log.state.unwrap();
    assert!(!saved.ledger.flat());
    // nothing wrong; a coin the disk does not know; one step more of a coin it does know
    let held = w.rig.hands.ledger().holdings().next().copied().unwrap();
    for spoil in 0..3 {
        let mut next = World::new(names(COINS), flat_20(), 5, Some(saved));
        {
            // the same exchange, as the dead run left it
            let old = w.x.borrow();
            let mut x = next.x.borrow_mut();
            x.positions = old.positions.clone();
            x.algos = old.algos.clone();
            assert!(!x.algos.is_empty());
            x.last = old.last.clone();
            for o in old.orders.iter().filter(|o| o.open()) {
                x.take_over(o.clone());
            }
            if spoil == 1 {
                x.positions[COINS - 1][1].qty = E8 / 10;
                x.positions[COINS - 1][1].cost = i128::from(HOME) / 10;
            }
            if spoil == 2 {
                let side = usize::from(held.side == Side::Short);
                x.positions[usize::from(held.coin.0)][side].qty += E8 / 10;
            }
        }
        let mut walk = Tape::new(7);
        for _ in 0..8_000 {
            let p = walk.next(0);
            next.ms(&p, true);
        }
        let differs = next
            .log
            .alarms
            .iter()
            .any(|a| matches!(a, Trouble::Differs(_)));
        let case = format!("case {spoil}: {:?}", next.log.alarms);
        assert_eq!(differs, spoil != 0, "{case}");
        assert!(next.x.borrow().flat(), "{case}: not sold");
        // the stops of the run before are known by their list, and go once their side is flat
        assert!(next.x.borrow().algos.is_empty(), "{case}: stops left");
        assert!(next.fired.is_empty(), "{case}: {:?}", next.fired);
        assert!(next.rig.hands.open_for_entries(tick(next.now)), "{case}");
        assert_eq!(next.rig.hands.floor(), saved.ledger.last_id, "{case}");
        if spoil == 0 {
            // a write that fails leaves an old file on disk: nothing more is opened
            next.log.disk_broken = true;
            next.run_ms(100);
            assert!(!next.rig.hands.open_for_entries(tick(next.now)));
            assert!(next.log.alarms.contains(&Trouble::Disk));
        }
    }
}

/// How long an order is in doubt: from the fault to the exchange's answer to the question reaching the bot (the made road, 4 ms
/// each way).
#[test]
fn an_order_lost_on_its_way_is_settled_in_a_known_time() {
    made_key::in_use(an_order_lost_on_its_way_is_settled_in_a_known_time_with);
}

fn an_order_lost_on_its_way_is_settled_in_a_known_time_with() {
    let cut = Faults {
        cut: 1_000,
        ..Faults::default()
    };
    let silent = Faults {
        silent: 1_000,
        ..Faults::default()
    };
    let lost = Faults {
        lose_request: 1_000,
        ..Faults::default()
    };
    // (what, the fault, the questions it takes, the bound, ms). An order that never arrived is dead after two `Unknown`s said
    // 1 s or more after its send and 3 s apart: the question at 500 ms does not count.
    for (what, fault, questions, bound) in [
        ("cut", cut, 1, 100),
        ("silent", silent, 1, 600),
        ("never arrived", lost, 3, 2_100),
    ] {
        let mut w = World::new(names(COINS), flat_20(), 3, None);
        let mut tape = Tape::new(99);
        warm(&mut w, &mut tape);
        w.x.borrow_mut().faults = fault;
        while w.x.borrow().hit.is_empty() {
            let p = tape.next(400);
            w.ms(&p, true);
            assert!(w.now < START_MS + 4_000_000, "no order");
        }
        w.x.borrow_mut().faults = Faults::default();
        let from = w.x.borrow().hit[0];
        w.run_ms(8_000);
        let x = w.x.borrow();
        let asked: Vec<i64> = x.asked.iter().map(|a| a.1 - from).collect();
        let at = asked.get(questions - 1).copied().expect("a question") + x.road;
        println!("DOUBT {what}: {at} ms (questions at {asked:?})");
        assert!(at <= bound, "{what}: {at}");
        assert!(w.fired.is_empty(), "{:?}", w.fired);
    }
}

/// What the made exchange refuses, as the real one does, with either kind of key.
#[test]
fn the_made_exchange_refuses_a_wrong_signature_no_key_and_an_old_stamp() {
    made_key::both(|| {
        let now = 1_800_000_000_000_i64;
        let account = made_key::account();
        let logged = false;
        let writer = alpha_bot_wire::Writer::new(1, account);
        let mut out = Vec::new();
        writer.opening(u64::try_from(now).unwrap(), &mut out);
        let good = String::from_utf8(out).unwrap();
        let ws = |t: &str, at: i64| made_key::check_ws_text(t, at, logged);
        assert_eq!(ws(&good, now), Ok(()));
        assert_eq!(ws(&good, now + 5_001), Err(-1021));
        let spoiled = good.replace(&now.to_string(), &(now + 1).to_string());
        assert_eq!(ws(&spoiled, now), Err(-1022));
        let key = std::str::from_utf8(made_key::api_key()).unwrap();
        assert_eq!(ws(&good.replace(key, "OTHER"), now), Err(-2015));
        let none = good.replace(&format!("\"apiKey\":\"{key}\","), "");
        assert_eq!(ws(&none, now), Err(-2014));

        let mut out = Vec::new();
        recover::positions(&writer, u64::try_from(now).unwrap(), &mut out);
        let path = String::from_utf8(out).unwrap();
        let mut x = Exchange::new(names(1), 1);
        x.now = now;
        assert_eq!(x.rest("GET", &path).0, 200);
        assert_eq!(made_key::check_rest(&path, now + 5_001), Err(-1021));
        assert_eq!(made_key::check_rest(&format!("{path}0"), now), Err(-1022));
        let bare = path.split("&signature").next().unwrap();
        assert_eq!(made_key::check_rest(bare, now), Err(-1022));
        let head = format!("X-MBX-APIKEY: {key}\r\n");
        assert_eq!(made_key::check_head(&head, &path), Ok(()));
        assert_eq!(made_key::check_head("Host: x\r\n", &path), Err(-2014));
        assert_eq!(
            made_key::check_head("X-MBX-APIKEY: OTHER\r\n", &path),
            Err(-2015)
        );
    });
}
