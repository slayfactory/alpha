//! The verifier's loop world (core2-loop): 200 coins, an exchange that loses, doubles and delays answers and says «unknown» wrongly about one
//! order of 20 for its first 3 s. Never a second order of a coin and side, never over 500 $ at the exchange, all flat at the end. Added to
//! his text: the account's word (asked, and polled each 5 s as the live hands do), and the asserts.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::collections::VecDeque;

use alpha_bot::coin::Rules;
use alpha_bot::main_loop::{Bot, Settings};
use alpha_bot::size;
use alpha_bot::types::{
    Act, Answer, Coin, Event, Kind, Note, Order, OrderId, Out, Print, Px, Qty, Said, Side, Timed,
    E8, NS_IN_MS,
};

struct Counting;

thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    static ALLOCS: Cell<u64> = const { Cell::new(0) };
}

fn count() {
    if ON.get() {
        ALLOCS.set(ALLOCS.get() + 1);
    }
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        count();
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        System.dealloc(p, l)
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        count();
        System.realloc(p, l, n)
    }
}

#[global_allocator]
static HEAP: Counting = Counting;

struct Rng(u64);

impl Rng {
    fn next(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

/// One coin's walk: now and then a stick of 6 - 10 % that comes back in steps.
#[allow(dead_code)]
#[derive(Clone, Copy)]
struct Walk {
    px: Px,
    home: Px,
    /// Prints left of a stick, and its sign.
    left: u32,
    dir: i64,
}

impl Walk {
    fn step(&mut self, rng: &mut Rng, stick_in: u64) -> Px {
        if self.left > 0 {
            self.left -= 1;
            // mostly back, sometimes further
            let back = if rng.next(4) == 0 { 1 } else { -1 };
            self.px += self.dir * back * self.home / 120;
        } else if rng.next(stick_in) == 0 {
            self.dir = if rng.next(2) == 0 { -1 } else { 1 };
            self.px += self.dir * self.home * (6 + rng.next(5) as i64) / 100;
            self.left = 3 + rng.next(8) as u32;
        } else {
            self.px += (rng.next(41) as i64 - 20) * 1_000 + (self.home - self.px) / 64;
        }
        self.px = self.px.clamp(self.home / 2, self.home * 2) / 1_000 * 1_000;
        self.px
    }
}

struct Resting {
    o: Order,
    left: Qty,
}

/// The exchange: it answers 4 ms later, and fills, refuses and loses orders at random. It never sells a coin it has not sold to us.
struct Exchange {
    rng: Rng,
    live: Vec<Resting>,
    heard: VecDeque<(i64, Answer)>,
    /// Each order sent by its id: (id, coins, filled, price), for `Act::Ask`. Fixed: the exchange is inside the counted region.
    sent: Vec<(OrderId, Qty, Qty, Px)>,
    /// Coins held, long and short of each coin.
    held: Vec<[Qty; 2]>,
    entries: u64,
    fills: u64,
    faults: bool,
    /// One question in so many about a living or filled order is answered «no such order»; 0 = never.
    lie: u64,
    twice_only: bool,
    cost: Vec<[i128; 2]>,
    worst: i128,
    second: u64,
    lies: u64,
    when: Vec<i64>,
    /// The account's words on their way: (when heard, coin, side, coins, stamp).
    words: VecDeque<(i64, Coin, Side, Qty, i64)>,
    /// What the last poll listed: a side that has gone to nothing is told once.
    listed: Vec<[bool; 2]>,
}

impl Exchange {
    fn new(coins: usize) -> Exchange {
        Exchange {
            rng: Rng(0x9e37_79b9_7f4a_7c15),
            live: Vec::with_capacity(4_096),
            heard: VecDeque::with_capacity(4_096),
            sent: vec![(OrderId(0), 0, 0, 0); 4_096],
            held: vec![[0; 2]; coins],
            entries: 0,
            fills: 0,
            faults: false,
            lie: 0,
            twice_only: false,
            cost: vec![[0; 2]; coins],
            worst: 0,
            second: 0,
            lies: 0,
            when: vec![0; 4_096],
            words: VecDeque::with_capacity(4_096),
            listed: vec![[false; 2]; coins],
        }
    }

    fn put(&mut self, at: i64, a: Answer) {
        let i = self.heard.partition_point(|h| h.0 <= at);
        self.heard.insert(i, (at, a));
    }

    fn word(&mut self, coin: usize, side: Side, ms: i64) {
        if self.faults && self.rng.next(12) == 0 {
            return;
        }
        let qty = self.held[coin][usize::from(side == Side::Short)];
        // one in 12 is heard 1.5 s late, behind the fills and words after it
        let late = self.faults && self.rng.next(12) == 0;
        let at = ms + if late { 1_500 } else { 4 };
        let i = self.words.partition_point(|w| w.0 <= at);
        self.words.insert(i, (at, Coin(coin as u16), side, qty, ms));
    }

    fn poll(&mut self, ms: i64) {
        for c in 0..self.held.len() {
            for side in [Side::Long, Side::Short] {
                let k = usize::from(side == Side::Short);
                let holds = self.held[c][k] > 0;
                if holds || self.listed[c][k] {
                    self.listed[c][k] = holds;
                    self.word(c, side, ms);
                }
            }
        }
    }

    fn say(&mut self, id: OrderId, ms: i64, said: Said) {
        let a = Answer {
            id,
            stamp_ms: ms,
            said,
        };
        let mut at = ms + 4;
        if self.twice_only {
            self.put(at + 1, a);
        }
        if self.faults {
            if self.rng.next(12) == 0 {
                return;
            }
            if self.rng.next(12) == 0 {
                self.put(at + 1, a);
            }
            if self.rng.next(12) == 0 {
                at += 1_000 + self.rng.next(1_500) as i64;
            }
        }
        self.put(at, a);
    }

    /// What the exchange itself holds for us, $ x 1e16: coins at what they cost and entries at rest.
    fn load(&self) -> i128 {
        self.cost.iter().flatten().sum::<i128>()
            + self
                .live
                .iter()
                .filter(|r| r.o.kind == Kind::Entry)
                .map(|r| i128::from(r.o.px) * i128::from(r.left))
                .sum::<i128>()
    }

    fn act(&mut self, act: &Act, ms: i64) {
        match *act {
            Act::Send(o) => {
                let px = if o.kind == Kind::Market { E8 } else { o.px };
                self.sent[o.id.0 as usize % 4_096] = (o.id, o.qty, 0, px);
                self.when[o.id.0 as usize % 4_096] = ms;
                if o.kind == Kind::Entry {
                    self.entries += 1;
                    let k = usize::from(o.side == Side::Short);
                    let stands = self.held[usize::from(o.coin.0)][k] > 0
                        || self.live.iter().any(|r| {
                            r.o.kind == Kind::Entry && r.o.coin == o.coin && r.o.side == o.side
                        });
                    self.second += u64::from(stands);
                } else if o.qty
                    > self.held[usize::from(o.coin.0)][usize::from(o.side == Side::Short)]
                {
                    return self.say(o.id, ms, Said::Rejected { code: -2022 });
                }
                if self.rng.next(20) == 0 {
                    let said = if o.kind == Kind::Entry {
                        Said::Refused
                    } else {
                        Said::Rejected { code: -1 }
                    };
                    return self.say(o.id, ms, said);
                }
                if o.kind != Kind::Market {
                    self.say(o.id, ms, Said::Accepted);
                }
                self.live.push(Resting { o, left: o.qty });
                if o.kind == Kind::Entry {
                    self.worst = self.worst.max(self.load());
                }
            }
            Act::AskPosition { coin, side, .. } => self.word(usize::from(coin.0), side, ms),
            Act::Ask { id, .. } => {
                if self.faults && self.rng.next(16) == 0 {
                    return self.say(id, ms, Said::Rejected { code: -1003 });
                }
                if self.lie > 0
                    && u64::from(id.0) % self.lie == 0
                    && ms - self.when[id.0 as usize % 4_096] < 3_000
                {
                    self.lies += 1;
                    return self.say(id, ms, Said::Unknown);
                }
                let (known, qty, filled, px) = self.sent[id.0 as usize % 4_096];
                let said = if known == id {
                    Said::State {
                        filled,
                        left: qty - filled,
                        px,
                        open: self.live.iter().any(|r| r.o.id == id),
                    }
                } else {
                    Said::Unknown
                };
                self.say(id, ms, said);
            }
            Act::Cancel { id, .. } if self.faults && self.rng.next(8) == 0 => {
                let code = if self.rng.next(2) == 0 { -2011 } else { -1003 };
                self.say(id, ms, Said::Rejected { code })
            }
            Act::Cancel { id, .. } => match self.live.iter().position(|r| r.o.id == id) {
                Some(i) => {
                    let r = self.live.swap_remove(i);
                    self.say(id, ms, Said::Cancelled { left: r.left });
                }
                None => self.say(id, ms, Said::Rejected { code: -2011 }),
            },
        }
    }

    /// One millisecond of the book: some orders fill, whole or in part, some market orders come back unsold.
    fn turn(&mut self, ms: i64) {
        let mut i = 0;
        while i < self.live.len() {
            let market = self.live[i].o.kind == Kind::Market;
            let roll = if market { 0 } else { self.rng.next(300) };
            if roll > 0 {
                i += 1;
                continue;
            }
            let Order {
                id,
                coin,
                side,
                kind,
                px,
                ..
            } = self.live[i].o;
            let k = usize::from(side == Side::Short);
            let held = self.held[usize::from(coin.0)][k];
            let left = self.live[i].left;
            let mut qty = if self.rng.next(3) == 0 {
                (left / 2 / (E8 / 10)) * (E8 / 10)
            } else {
                left
            };
            if kind != Kind::Entry {
                qty = qty.min(held);
            }
            if qty <= 0 || (market && self.rng.next(20) == 0) {
                if market || (kind != Kind::Entry && held == 0) {
                    self.live.swap_remove(i);
                    self.say(id, ms, Said::Cancelled { left });
                    continue;
                }
                i += 1;
                continue;
            }
            let sign = if kind == Kind::Entry { 1 } else { -1 };
            let c = usize::from(coin.0);
            if kind == Kind::Entry {
                self.cost[c][k] += i128::from(px) * i128::from(qty);
            } else {
                self.cost[c][k] -= self.cost[c][k] * i128::from(qty) / i128::from(held);
            }
            self.held[usize::from(coin.0)][k] += sign * qty;
            self.sent[id.0 as usize % 4_096].2 += qty;
            self.fills += 1;
            let px = if market { E8 } else { px };
            self.say(
                id,
                ms,
                Said::Filled {
                    px,
                    qty,
                    maker: !market,
                },
            );
            self.live[i].left -= qty;
            if self.live[i].left == 0 {
                self.live.swap_remove(i);
            } else if market {
                let left = self.live.swap_remove(i).left;
                self.say(id, ms, Said::Cancelled { left });
            } else {
                i += 1;
            }
        }
    }
}

struct Run {
    bot: Bot,
    ex: Exchange,
    out: Out,
    now_ms: i64,
    bounces: u64,
    sent: u64,
    alarms: [u64; 7],
    /// Stranger alarms by what the answer said.
    strange: std::collections::BTreeMap<String, u64>,
}

impl Run {
    fn new(set: Settings, coins: usize) -> Run {
        let rules: Vec<Rules> = (0..coins)
            .map(|i| {
                // every tenth coin is off the list: the still long's road
                let step = if i % 10 == 9 { 1_000_000 } else { 1_000 };
                Rules::new(1_000, E8 / 10, 5 * E8, true, false, Some(step))
            })
            .collect();
        Run {
            bot: Bot::new(set, &rules),
            ex: Exchange::new(coins),
            out: Out::default(),
            now_ms: 0,
            bounces: 0,
            sent: 0,
            alarms: [0; 7],
            strange: Default::default(),
        }
    }

    fn give(&mut self, ev: Event) {
        self.out.clear();
        let at = self.now_ms * NS_IN_MS;
        self.bot.on(&Timed { at, ev }, &mut self.out);
        assert!(!self.out.spilt, "Out is full at {}", self.now_ms);
        for a in self.out.acts() {
            self.ex.act(a, self.now_ms);
        }
        for n in self.out.notes() {
            if let Note::Alarm { what, .. } = n {
                use alpha_bot::types::Alarm;
                let i = match what {
                    Alarm::Refused { .. } => 0,
                    Alarm::Silent { .. } => 1,
                    Alarm::Stranger { .. } => 2,
                    Alarm::Mismatch { .. } => 3,
                    Alarm::Orphan { .. } => 4,
                    Alarm::Extra { .. } => 5,
                    Alarm::Missing { .. } => 6,
                };
                self.alarms[i] += 1;
                if let (2, Event::Answer(a)) = (i, ev) {
                    let w = match a.said {
                        Said::Accepted => "accepted",
                        Said::Refused => "refused",
                        Said::Rejected { .. } => "rejected",
                        Said::Filled { .. } => "FILL",
                        Said::Cancelled { .. } => "cancelled",
                        Said::State { .. } => "state",
                        Said::Unknown => "unknown",
                        Said::Triggered => "triggered",
                    };
                    *self.strange.entry(w.into()).or_default() += 1;
                }
            }
            if let Note::Bounce { sent, .. } = n {
                self.bounces += 1;
                self.sent += u64::from(sent.is_ok());
            }
        }
    }

    /// The answers that have come, the print, the clock.
    fn step(&mut self, print: Option<Print>) {
        while self.ex.heard.front().is_some_and(|h| h.0 <= self.now_ms) {
            if let Some((_, a)) = self.ex.heard.pop_front() {
                self.give(Event::Answer(a));
            }
        }
        if self.now_ms % 5_000 == 0 {
            self.ex.poll(self.now_ms);
        }
        while self.ex.words.front().is_some_and(|w| w.0 <= self.now_ms) {
            if let Some((_, coin, side, qty, stamp_ms)) = self.ex.words.pop_front() {
                self.give(Event::Position {
                    coin,
                    side,
                    qty,
                    stamp_ms,
                    asked: stamp_ms * NS_IN_MS,
                });
            }
        }
        if let Some(p) = print {
            self.give(Event::Print(p));
        }
        let at = self.now_ms * NS_IN_MS;
        for n in 0.. {
            assert!(n < 10_000, "a deadline that never moves");
            if self.bot.deadline().is_none_or(|d| d > at) {
                break;
            }
            self.give(Event::Clock);
        }
        self.ex.turn(self.now_ms);
    }
}

fn print(coin: usize, px: Px, t_ms: i64) -> Print {
    Print {
        coin: Coin(coin as u16),
        px,
        qty: E8,
        t_ms,
        id: 0,
        taker_buy: t_ms % 3 == 0,
    }
}

fn walks(coins: usize) -> Vec<Walk> {
    (0..coins)
        .map(|_| Walk {
            px: 100 * E8,
            home: 100 * E8,
            left: 0,
            dir: 1,
        })
        .collect()
}

fn walk(name: &str, set: Settings, faults: bool, twice_only: bool, lie: u64) -> String {
    const COINS: usize = 200;
    let mut run = Run::new(set, COINS);
    let mut w = walks(COINS);
    let mut rng = Rng(0x2545_f491_4f6c_dd1d);
    (run.ex.twice_only, run.ex.lie) = (twice_only, lie);
    for n in 0..3_000_000_i64 {
        run.now_ms += if n % 2_000_000 == 1_900_000 { 1_500 } else { 1 };
        run.ex.faults = faults && run.now_ms > 1_000_000;
        let c = rng.next(COINS as u64) as usize;
        let px = w[c].step(&mut rng, 500);
        run.step(Some(print(c, px, run.now_ms)));
    }
    (run.ex.faults, run.ex.twice_only, run.ex.lie) = (false, false, 0);
    for _ in 0..60_000 {
        run.now_ms += 1;
        run.step(None);
    }
    let open: Vec<_> = run.ex.held.iter().flatten().filter(|h| **h != 0).collect();
    assert_eq!(
        run.ex.second, 0,
        "{name}: a second order of a coin and side"
    );
    assert!(
        run.ex.worst <= 500 * i128::from(E8) * i128::from(E8),
        "{name}: over 500 $"
    );
    assert!(open.is_empty(), "{name}: coins at the exchange");
    assert_eq!(run.bot.lots(), 0, "{name}: a lot that never ends");
    assert!(run.sent > 20, "{name}: {} sends", run.sent);
    format!("LOOP {name} | sent {} fills {} | the exchange held at most {:.2} $ | a second order of a coin and side {} | wrong «unknown» {} | at the end: coins held in {} places, orders resting {}, the bot's lots {} | alarms refused {} silent {} stranger {} mismatch {} orphan {} extra {} missing {} | strangers {:?}",
        run.sent, run.ex.fills, run.ex.worst as f64 / 1e16, run.ex.second, run.ex.lies, open.len(), run.ex.live.len(), run.bot.lots(), run.alarms[0], run.alarms[1], run.alarms[2], run.alarms[3], run.alarms[4], run.alarms[5], run.alarms[6], run.strange)
}

#[test]
fn the_loop_beside_an_unfair_exchange() {
    let flat = Settings {
        size: size::Settings {
            flat: Some(20 * E8),
            ..size::Settings::default()
        },
        ..Settings::default()
    };
    let full = Settings::default();
    let mid = Settings {
        size: size::Settings {
            flat: Some(120 * E8),
            ..size::Settings::default()
        },
        ..Settings::default()
    };
    let _ = ALLOCS.get();
    let rows: Vec<String> = std::thread::scope(|sc| {
        let jobs = [
            ("120 $, fair", mid, false, false, 0),
            ("20 $, faults and the lag", flat, true, false, 20),
            ("full size, faults and the lag", full, true, false, 20),
            ("120 $, faults", mid, true, false, 0),
            (
                "120 $, faults, the questions about 1 order of 20 lag 3 s",
                mid,
                true,
                false,
                20,
            ),
            ("120 $, no other fault, the same lag", mid, false, false, 20),
        ];
        let h: Vec<_> = jobs
            .into_iter()
            .map(|(n, s, f, t, l)| sc.spawn(move || walk(n, s, f, t, l)))
            .collect();
        h.into_iter()
            .map(|h| h.join().expect("a row of the loop"))
            .collect()
    });
    for r in rows {
        println!("{r}");
    }
}
