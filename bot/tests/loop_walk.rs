//! M9 from outside: 200 coins walking with sticks, an exchange that answers at random. At the end: no open coin, no order without a lot,
//! `Out` never full, and no allocation inside the core after the warm-up. Also the loop's speed (ignored).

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
        }
    }

    fn say(&mut self, id: OrderId, ms: i64, said: Said) {
        self.heard.push_back((
            ms + 4,
            Answer {
                id,
                stamp_ms: ms,
                said,
            },
        ));
    }

    fn act(&mut self, act: &Act, ms: i64) {
        match *act {
            Act::Send(o) => {
                let px = if o.kind == Kind::Market { E8 } else { o.px };
                self.sent[o.id.0 as usize % 4_096] = (o.id, o.qty, 0, px);
                if o.kind == Kind::Entry {
                    self.entries += 1;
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
            }
            // this exchange never refuses a close as over the position
            Act::AskPosition { .. } => {}
            Act::Ask { id, .. } => {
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

fn walk(set: Settings) -> (u64, u64) {
    const COINS: usize = 200;
    const WARM_MS: i64 = 1_100_000;
    let mut run = Run::new(set, COINS);
    let mut w = walks(COINS);
    let mut rng = Rng(0x2545_f491_4f6c_dd1d);
    ALLOCS.set(0);
    // two silences of 1.5 s, each followed by a new warm-up
    for n in 0..4_000_000_i64 {
        run.now_ms += if n % 1_700_000 == 1_600_000 { 1_500 } else { 1 };
        let c = rng.next(COINS as u64) as usize;
        let px = w[c].step(&mut rng, 3_000);
        let p = print(c, px, run.now_ms);
        ON.set(run.now_ms > WARM_MS);
        run.step(Some(p));
        ON.set(false);
    }
    // the tape stops: the silence sells all
    for _ in 0..20_000 {
        run.now_ms += 1;
        run.step(None);
    }
    assert_eq!(ALLOCS.get(), 0, "allocations after the warm-up");
    assert_eq!(run.bot.lots(), 0);
    assert_eq!(run.bot.held_usd(), 0);
    assert_eq!(run.bot.deadline(), None);
    assert!(run.ex.live.is_empty(), "an order without a lot");
    assert!(run.ex.held.iter().all(|h| *h == [0, 0]), "an open coin");
    println!(
        "bounces {}, sent {}, entries {}, fills {}",
        run.bounces, run.sent, run.ex.entries, run.ex.fills
    );
    (run.sent, run.ex.fills)
}

#[test]
fn a_random_walk_of_200_coins_ends_flat_without_allocating() {
    let flat = Settings {
        size: size::Settings {
            flat: Some(20 * E8),
            ..size::Settings::default()
        },
        ..Settings::default()
    };
    for (set, least) in [(flat, 100), (Settings::default(), 20)] {
        let (sent, fills) = walk(set);
        assert!(sent > least && fills > sent, "{sent} {fills}");
    }
}

/// `cargo test --release -p alpha-bot --test loop_walk timing -- --ignored --nocapture`
#[test]
#[ignore = "a speed measurement"]
fn timing_of_the_loop() {
    const COINS: usize = 517;
    const N: usize = 10_000_000;
    let mut run = Run::new(Settings::default(), COINS);
    let mut w = walks(COINS);
    let mut rng = Rng(0x2545_f491_4f6c_dd1d);
    // the warm-up, not timed: every coin once in 517 ms
    for n in 0..1_100_000_i64 {
        run.now_ms += 1;
        let c = n as usize % COINS;
        let px = w[c].step(&mut rng, 3_000);
        run.step(Some(print(c, px, run.now_ms)));
    }
    // made before the timing: five prints a ms, a coin at random
    let start_ms = run.now_ms;
    let tape: Vec<Print> = (0..N)
        .map(|i| {
            let c = rng.next(COINS as u64) as usize;
            let px = w[c].step(&mut rng, 20_000);
            print(c, px, start_ms + 1 + i as i64 / 5)
        })
        .collect();
    let mut took: Vec<u32> = Vec::with_capacity(N);
    let mut clocks = 0_u64;
    let before = (run.sent, run.ex.fills);
    let whole = std::time::Instant::now();
    for p in &tape {
        run.now_ms = p.t_ms;
        while run.ex.heard.front().is_some_and(|h| h.0 <= run.now_ms) {
            if let Some((_, a)) = run.ex.heard.pop_front() {
                run.give(Event::Answer(a));
            }
        }
        let at = p.t_ms * NS_IN_MS;
        while run.bot.deadline().is_some_and(|d| d < at) {
            run.give(Event::Clock);
            clocks += 1;
        }
        run.out.clear();
        let t = Timed {
            at,
            ev: Event::Print(*p),
        };
        let one = std::time::Instant::now();
        run.bot.on(&t, &mut run.out);
        std::hint::black_box(run.bot.deadline());
        took.push(u32::try_from(one.elapsed().as_nanos()).unwrap_or(u32::MAX));
        for a in run.out.acts() {
            run.ex.act(a, run.now_ms);
        }
        for n in run.out.notes() {
            if let Note::Bounce { sent, .. } = n {
                run.sent += u64::from(sent.is_ok());
            }
        }
        run.ex.turn(run.now_ms);
    }
    let whole = whole.elapsed().as_nanos() / N as u128;
    let mut empty: Vec<u32> = (0..100_000)
        .map(|_| u32::try_from(std::time::Instant::now().elapsed().as_nanos()).unwrap_or(0))
        .collect();
    empty.sort_unstable();
    took.sort_unstable();
    let at = |q: usize| took[(took.len() - 1) * q / 1_000];
    println!(
        "a print, ns: p50 {} p99 {} p99.9 {} max {} (the timer alone p50 {}); with the made exchange {whole} ns a print; {} sends, {} fills, {clocks} clocks",
        at(500),
        at(990),
        at(999),
        took[took.len() - 1],
        empty[empty.len() / 2],
        run.sent - before.0,
        run.ex.fills - before.1,
    );
}
