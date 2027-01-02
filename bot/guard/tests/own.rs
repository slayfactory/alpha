//! The whole bot with own stops on (`own_stop`, В-410; TK-1129): core, hands, a made exchange that fires own stops as the probe
//! measured them, and the guard, in made time; the exchange's own count judges. The verifier's walks of 2 January 2027
//! (`docs/research/reviews/tk1129-verifier-2027-01-02-own-stop.md`), one for each of its three repairs.

#[path = "fake/mod.rs"]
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
use alpha_bot::types::{Coin, Event, Note, Ns, OwnStop, Print, Px, Qty, Timed, E8, NS_IN_MS};
use alpha_bot_guard::{Answer, Guard, Lane, Rest, Said, Why};
use alpha_bot_hands::link::{Got, Link, Maker, Want};
use alpha_bot_hands::pulse::{Beat, Pulse, Reply};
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
                if status == 0 || status == 429 {
                    return Some(Got::Failed(want, if status == 429 { 2_000 } else { 0 }));
                }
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
    fresh: Vec<alpha_bot::types::OrderId>,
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
            Note::Bounce { sent: Ok(id), .. } => {
                self.entries += 1;
                self.fresh.push(id);
            }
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
                step: STEP,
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
/// The walks' size step: fine enough for a third of every lot.
const STEP: Qty = E8 / 1_000;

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
            .map(|_| Rules::new(TICK, STEP, 5 * E8, true, false, Some(TICK)))
            .collect();
        let x = Rc::new(RefCell::new(Exchange::new(names, seed)));
        x.borrow_mut().now = START_MS;
        x.borrow_mut().step = STEP;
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

// ---- the verifier's attack on the own stops (TK-1129, 2 January 2027) ----

fn set_of(kind: Option<OwnStop>) -> Settings {
    Settings {
        own_stop: kind,
        ..flat_20()
    }
}

fn world(seed: u64, kind: Option<OwnStop>, saved: Option<State>) -> World {
    let mut w = World::new(names(COINS), set_of(kind), seed, saved);
    w.rig.hands.own_stop(kind);
    w.rig.hands.resting_stop(Some(STOP_BPS));
    w
}

/// What the own stops did beside the lots.
#[derive(Default)]
struct Watch {
    /// A stop that stands while the core holds nothing of its coin: the longest, ms; how many stood over 5 s; over 60 s.
    longest: i64,
    over_5: u32,
    over_60: u32,
    /// More than two stand for one side of a coin for over 2 s.
    doubled: u32,
    many: std::collections::HashMap<(usize, bool), i64>,
    touched: std::collections::HashMap<(usize, bool), i64>,
    /// Stops that once stood 1 s with no lot of the core's, and those of them that later sold coins of another lot.
    old: std::collections::HashSet<String>,
    stale_fired: std::collections::HashSet<String>,
    /// From the touch of a standing stop to nothing held, ms.
    flat_in: Vec<i64>,
}

impl Watch {
    fn look(&mut self, w: &World) {
        let mut x = w.x.borrow_mut();
        let now = x.now;
        let mut count: std::collections::HashMap<(usize, bool), u32> = Default::default();
        for i in 0..x.owns.len() {
            let held = w.rig.core.holds(Coin(x.owns[i].coin as u16));
            let (coin, long, due) = (x.owns[i].coin, x.owns[i].long, x.owns[i].due);
            let o = &mut x.owns[i];
            o.ghost = if held || due.is_some() {
                0
            } else {
                o.ghost + 1
            };
            self.longest = self.longest.max(o.ghost);
            self.over_5 += u32::from(o.ghost == 5_000);
            self.over_60 += u32::from(o.ghost == 60_000);
            if o.ghost == 1_000 {
                self.old.insert(o.client.clone());
            }
            if due.is_some()
                && self.old.contains(&x.owns[i].client)
                && x.positions[coin][usize::from(!long)].qty > 0
            {
                self.stale_fired.insert(x.owns[i].client.clone());
            }
            if x.owns[i].ghost == 5_000 {
                let text = format!("{} {} {}", x.owns[i].client, coin, now - START_MS);
                x.stuck.push(text);
            }
            if due.is_none() {
                *count.entry((coin, long)).or_default() += 1;
            } else if x.positions[coin][usize::from(!long)].qty > 0 {
                self.touched.entry((coin, long)).or_insert(now);
            }
        }
        for (k, n) in count {
            let t = self.many.entry(k).or_default();
            *t = if n > 2 { *t + 1 } else { 0 };
            self.doubled += u32::from(*t == 2_000);
        }
        let done: Vec<_> = self
            .touched
            .iter()
            .filter(|(k, _)| x.positions[k.0][usize::from(!k.1)].qty == 0)
            .map(|(k, t)| (*k, now - t))
            .collect();
        for (k, ms) in done {
            self.touched.remove(&k);
            self.flat_in.push(ms);
        }
    }
}

fn attack(name: &str, kind: Option<OwnStop>, faults: Faults, seed: u64, entries: u64) {
    let mut w = world(seed, kind, None);
    let mut tape = Tape::new(0x2545_f491_4f6c_dd1d ^ seed);
    warm(&mut w, &mut tape);
    w.x.borrow_mut().faults = faults;
    let mut watch = Watch::default();
    for _ in 0..16_000_000 {
        if w.log.entries >= entries {
            break;
        }
        let p = tape.next(400);
        w.ms(&p, true);
        watch.look(&w);
    }
    let (queue, calm) = (faults.queue_ms, Faults::default());
    w.x.borrow_mut().faults = Faults {
        queue_ms: queue,
        ..calm
    };
    for _ in 0..120_000 {
        let p = tape.next(0);
        w.ms(&p, true);
        watch.look(&w);
    }
    for _ in 0..60_000 {
        w.ms(&[], true);
        watch.look(&w);
    }
    let x = w.x.borrow();
    let lots = x.orders.iter().filter(|o| o.gtx && o.filled > 0).count();
    watch.flat_in.sort_unstable();
    let at = |q: usize| watch.flat_in.get(watch.flat_in.len() * q / 1_000).copied();
    let mut kinds: std::collections::BTreeMap<String, u32> = Default::default();
    for a in &w.log.alarms {
        let text = format!("{a:?}");
        let text = text.split('(').take(2).collect::<Vec<_>>().join("(");
        *kinds.entry(text).or_default() += 1;
    }
    println!(
        "{name}: entries {}, lots {lots}, result {:.2} $, placed {}, own placed {} (POST {} DELETE {}), fired {} empty {} cut {} refused over {}; \
         touch to flat p50 {:?} p90 {:?} p99 {:?} max {:?} n {}; ghosts: longest {} ms, over 5 s {}, over 60 s {}, doubled {}, left {}; stood alone 1 s {}, of them sold another lot {}; \
         stops hit {}, counted out {}, guard {:?} {}, flat {}, ledger {}, lots left {}, cuts {}\n   {kinds:?}\n   {:?}",
        w.log.entries,
        x.cash as f64 / E8 as f64,
        x.placed,
        x.owns_placed,
        x.own_rest[0],
        x.own_rest[1],
        x.own_tally[0],
        x.own_tally[1],
        x.own_tally[2],
        x.own_tally[3],
        at(500),
        at(900),
        at(990),
        watch.flat_in.last(),
        watch.flat_in.len(),
        watch.longest,
        watch.over_5,
        watch.over_60,
        watch.doubled,
        x.owns.len(),
        watch.old.len(),
        watch.stale_fired.len(),
        x.stops_hit,
        x.counted_out,
        w.fired,
        x.guard_orders,
        x.flat(),
        w.rig.hands.ledger().flat(),
        w.rig.core.lots(),
        x.cuts,
        x.stuck.iter().take(6).collect::<Vec<_>>(),
    );
    assert!(x.refused_keys.is_empty(), "{:?}", x.refused_keys);
    assert!(w.fired.is_empty() && x.guard_orders == 0, "{:?}", w.fired);
    assert!(x.flat(), "open: {} orders", x.open_orders());
    assert_eq!(w.rig.core.lots(), 0);
    assert!(w.rig.hands.ledger().flat());
    assert!(x.most_cost <= i128::from(500 * E8));
    assert!(x.owns.is_empty(), "{} own stops left", x.owns.len());
}

/// The faults of the own stops' door and words on top.
const WORSE: Faults = Faults {
    queue_ms: 200,
    own_lost: 30,
    own_408: 0,
    own_503: 20,
    own_429: 5,
    word_lost: 30,
    ..HARD
};
const TIMEOUTS: Faults = Faults {
    own_408: 50,
    queue_ms: 40,
    ..HARD
};
const MARKET: Option<OwnStop> = Some(OwnStop::Market);
const LIMIT: Option<OwnStop> = Some(OwnStop::Limit);

macro_rules! attacks {
    ($($name:ident $kind:expr, $faults:expr, $seed:expr;)*) => {$(
        #[test]
        fn $name() {
            made_key::in_use(|| attack(stringify!($name), $kind, $faults, $seed, 1_500));
        }
    )*};
}

attacks! {
    a_walk_with_words_and_answers_lost_ends_with_no_stop_standing MARKET, WORSE, 13;
    a_walk_with_timeouts_ends_with_no_stop_standing MARKET, TIMEOUTS, 14;
}

/// A lot held with its stops standing; `filled` = false: an entry that rests, its stops standing, nothing held.
fn standing(seed: u64, kind: Option<OwnStop>, filled: bool) -> World {
    let mut w = world(seed, kind, None);
    let mut tape = Tape::new(99 + seed);
    warm(&mut w, &mut tape);
    for _ in 0..3_000_000 {
        let p = tape.next(400);
        w.ms(&p, true);
        let x = w.x.borrow();
        let owns: Vec<_> = x.owns.iter().filter(|o| o.due.is_none()).collect();
        let held = |o: &&&fake::Own| x.positions[o.coin][usize::from(!o.long)].qty > 0;
        let rests = |o: &&&fake::Own| {
            let mut all = x.orders.iter();
            all.any(|e| e.coin == o.coin && e.long == o.long && e.gtx && e.open())
        };
        let good = if filled {
            owns.iter().filter(held).count() >= 4
        } else {
            owns.iter().filter(|o| rests(o) && !held(o)).count() >= 2
        };
        if good {
            break;
        }
    }
    w
}

/// The bot dies: the guard cancels the own stops too and sells all.
#[test]
fn killed() {
    made_key::in_use(|| {
        for filled in [true, false] {
            let mut w = standing(3, MARKET, filled);
            let before = w.x.borrow().owns.len();
            assert!(before >= 2, "{before}");
            let died = w.now;
            for _ in 0..4_000 {
                w.ms(&[], false);
            }
            let x = w.x.borrow();
            println!(
                "KILLED filled {filled}: stops {before} -> {}, fired {:?}, flat {}, {} ms",
                x.owns.len(),
                w.fired,
                x.flat(),
                w.now - died
            );
            let sides = x.positions.iter().flatten().filter(|p| p.qty > 0).count();
            assert_eq!(sides, 0);
            // what is left of the stops, with the entries gone, can sell nothing: how long?
            let left = x.owns.len();
            drop(x);
            for _ in 0..130_000 {
                w.ms(&[], false);
            }
            println!("   after 130 s: {left} -> {}", w.x.borrow().owns.len());
        }
    });
}

/// The machine dies, the guard with it: the own stops close every lot at its level.
#[test]
fn dead_machine() {
    made_key::in_use(|| {
        for kind in [MARKET, LIMIT] {
            let w = standing(4, kind, true);
            let mut now = w.now;
            let held: Vec<(usize, bool)> = {
                let x = w.x.borrow();
                (0..COINS)
                    .flat_map(|c| [(c, true), (c, false)])
                    .filter(|s| x.positions[s.0][usize::from(!s.1)].qty > 0)
                    .collect()
            };
            let mut x = w.x.borrow_mut();
            for &(coin, long) in &held {
                let from = x.last[coin];
                let at: Vec<_> = x
                    .owns
                    .iter()
                    .filter(|o| o.coin == coin && o.long == long)
                    .map(|o| (o.trigger, o.qty))
                    .collect();
                println!(
                    "   coin {coin} long {long}: last {from}, held {}, own stops {at:?}",
                    x.positions[coin][usize::from(!long)].qty
                );
                for percent in 1..=400 {
                    now += 1;
                    x.advance(now);
                    let away = from / 1_000 * percent;
                    x.print(coin, if long { from - away } else { from + away });
                }
            }
            x.advance(now + 300_000);
            let left: Qty = x.positions.iter().flatten().map(|p| p.qty).sum();
            println!(
                "DEAD {kind:?}: sides {}, own fired {}, spare stops hit {}, coins left {left}, own stops left {}",
                held.len(),
                x.own_tally[0],
                x.stops_hit,
                x.owns.len()
            );
        }
    });
}

/// A restart over standing own stops: cancelled, the lot sold, entries open again.
#[test]
fn restart() {
    made_key::in_use(|| {
        for filled in [true, false] {
            for kind in [MARKET, None] {
                let mut w = standing(5, MARKET, filled);
                w.run_ms(30);
                let saved = w.log.state.unwrap();
                let mut next = World::new(names(COINS), set_of(kind), 5, Some(saved));
                next.rig.hands.own_stop(kind);
                let had;
                {
                    let old = w.x.borrow();
                    let mut x = next.x.borrow_mut();
                    x.positions = old.positions.clone();
                    x.algos = old.algos.clone();
                    x.owns = old.owns.clone();
                    had = x.owns.len();
                    x.last = old.last.clone();
                    for o in old.orders.iter().filter(|o| o.open()) {
                        x.take_over(o.clone());
                    }
                }
                let mut walk = Tape::new(7);
                let mut gone = None;
                for ms in 0..8_000 {
                    let p = walk.next(0);
                    next.ms(&p, true);
                    if next.x.borrow().owns.is_empty() {
                        gone.get_or_insert(ms);
                    }
                }
                let x = next.x.borrow();
                println!(
                    "RESTART filled {filled} {kind:?}: stops {had}, gone after {gone:?} ms, flat {}, spare left {}, entries open {}, guard {:?}, alarms {:?}",
                    x.flat(),
                    x.algos.len(),
                    next.rig.hands.open_for_entries(tick(next.now)),
                    next.fired,
                    next.log.alarms
                );
                assert!(had > 0 && x.owns.is_empty() && x.flat() && next.fired.is_empty());
            }
        }
    });
}

/// No random fault at all. One -1015 of the exchange holds the entries, as in a crowd: what the bot sends meanwhile.
fn storm(name: &str, kind: Option<OwnStop>, seed: u64, sticks: u64) {
    let mut w = world(seed, kind, None);
    let mut tape = Tape::new(0x2545_f491_4f6c_dd1d ^ seed);
    warm(&mut w, &mut tape);
    for _ in 0..20_000 {
        let p = tape.next(400);
        w.ms(&p, true);
    }
    let calm = w.x.borrow().reqs;
    w.x.borrow_mut().faults = Faults {
        too_many: 1_000,
        ..Faults::default()
    };
    w.log.fresh.clear();
    let (start, mut on, mut unsent, mut sent) = (w.now, true, 0, 0);
    let mut first = std::collections::BTreeMap::<&str, u32>::new();
    let mut per_10 = Vec::new();
    let mut before = w.x.borrow().reqs;
    let mut lots_held = 0;
    for ms in 1..=180_000 {
        let p = tape.next(if ms <= 60_000 { sticks } else { 0 });
        w.ms(&p, true);
        for id in std::mem::take(&mut w.log.fresh) {
            match w.rig.hands.why_held(id) {
                Some(why) => {
                    unsent += 1;
                    *first.entry(why).or_default() += 1;
                }
                None => sent += 1,
            }
        }
        if on && w.x.borrow().reqs != before {
            on = false;
            w.x.borrow_mut().faults = Faults::default();
        }
        if ms > 60_000 && w.rig.core.lots() > 0 {
            lots_held = ms - 60_000;
        }
        if ms % 10_000 == 0 {
            let now = w.x.borrow().reqs;
            per_10.push([now[0] - before[0], now[1] - before[1], now[2] - before[2]]);
            before = now;
        }
    }
    println!(
        "{name}: 20 calm s {calm:?}; {} s after one -1015: entries sent {sent}, held {unsent} {first:?}; \
         [place, cancel, status] per 10 s {per_10:?}; last lot gone {lots_held} ms after the last stick",
        (w.now - start) / 1_000
    );
    // the repair of 2 January: a held entry costs its first two cancels, and nothing is asked of orders that never left
    let since = w.x.borrow().reqs;
    let asked = since[1] - calm[1] + since[2] - calm[2];
    assert!(unsent > 50, "the crowd held {unsent} entries only");
    assert!(
        asked <= 4 * unsent + 8 * sent,
        "{asked} cancels and questions for {unsent} held entries and {sent} sent ones"
    );
}

macro_rules! storms {
    ($($name:ident $kind:expr, $seed:expr, $sticks:expr;)*) => {$(
        #[test]
        fn $name() {
            made_key::in_use(|| storm(stringify!($name), $kind, $seed, $sticks));
        }
    )*};
}

storms! {
    a_held_entrys_stops_are_asked_of_nobody MARKET, 31, 400;
}
