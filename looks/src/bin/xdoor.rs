//! TK-1129 `kb/task/TK-1129/queue-exact.md` round 3, H-648: the money of the own stop on the exchange, with entry and exit delayed
//! by the crowd. Owner: «Блин ну прогнозы крутые. Делай» · «Больше всего беспокоит очередь на вход и выход конечно».
//!
//! `xdoor run OUT FIRST LAST THREADS SYMBOLS ROOTS E4... -- E11...` - one piece of days (epoch days, GMT+4): lot tables for
//! `alpha-rows` in OUT/<set>-<arm>/, OUT/usd-<piece>.tsv (a send's $ by arm) and OUT/count-<piece>.tsv. E4 / E11 = version 4's
//! engine lot tables at entry 4 / 11 ms (E11 only where the exact pass exists).
//! `xdoor late ...` and `xdoor late-sum ...` - the same lots with late news and its cures (`xdoor/late.rs`).
//! `xdoor money ...` - the money of version 4 and C by segment and by lever, the door as arguments (`xdoor/money.rs`);
//! `xdoor maker-sum maker-*.tsv` - what its colour exits met where a maker's price is asked first (`xdoor/maker.rs`).
//! `xdoor gap ...` / `gap-sum` - the engine's lot against this reader's of the same send, the difference in parts (`xdoor/gap.rs`).
//! `xdoor anchor ...` - money's lots by the engine's exits (`xdoor/anchor.rs`).
//! `xdoor top ARM USD...` - the ten sends that make most of ARM's difference from our own sale, and the sum without them.
//!
//! One order waits by the crowd: 4 ms while the coin has at most 294 prints in the 10 ms before it, 11 ms above.
//! Sets: `h` = engine 4 ms fills of the calm sends and, for the crowded ones, engine 11 ms fills where that pass exists, else the
//! model's; `hm` = the same with the model's 11 ms everywhere (the check of the stand-in); `m` = the model's fills alone;
//! `m4x8`, `m11x8` = the control against the stored `xstop s1` tables.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use alpha::breakout::xgrid::xcols::date_of_day;
use alpha::wickwalk::num::f64_from_i64;
use alpha_rows::table::{Exit, Lot, Stream, Table};
use anyhow::{bail, ensure, Context, Result};

#[allow(dead_code)]
#[path = "../xtape.rs"]
mod xtape;
use xtape::{
    blows, class, colour, dollars, exits, extreme, matching, save, walk, Blow, Entry, Ground, Tape,
    DAY_MS, E8, EXIT_MACD, GRIDS, MAKER, TAKER,
};

#[path = "xdoor/anchor.rs"]
mod anchor;
#[path = "xdoor/gap.rs"]
mod gap;
#[path = "xdoor/late.rs"]
mod late;
#[path = "xdoor/maker.rs"]
mod maker;
#[path = "xdoor/money.rs"]
mod money;
#[path = "xdoor/month.rs"]
mod month;
#[path = "xdoor/parts.rs"]
mod parts;

/// The MACD of the order's life (spec 12.1).
const LIFE_MACD: (u32, u32, u32) = (6, 52, 21);
const ORDER_MS: i64 = 1_000;
const NEWS_MS: i64 = 4;
const BOUNCE_MS: i64 = 600_000;
/// An order waits 11 ms with more prints than this in the 10 ms before it.
const CROWD: usize = 294;
/// The news of a rejection or of a cancel, ms.
const WORD_MS: i64 = 3;
/// What a standing stop that does not fire holds our sale, ms (`OWN_STOP_WAIT_MS`).
const HOLD_SALE_MS: i64 = 60;
/// The market sale of the limit's rest, ms after the limit's arrival.
const REST_MS: i64 = 100;

/// How a lot's stop is left.
#[derive(Clone, Copy)]
enum Arm {
    /// our own sale at the touching print (today's bot)
    Own,
    /// the exchange's limit stop, acting this many ms after the print
    Limit(i64),
    /// the same with a `STOP_MARKET` this share of the price beyond it instead of our market sale
    Leg(f64),
    /// the exchange's market stop
    Market(i64),
    /// `Limit(1)` with the code's rule: a stop touched before the fill is rejected and our sale goes
    Rules,
    /// the code's wait taken by every stop: our sale 60 ms later, then the cancel's answer
    NoFire,
}

const ARMS: [(&str, Arm); 9] = [
    ("own", Arm::Own),
    ("lim1", Arm::Limit(1)),
    ("lim9", Arm::Limit(9)),
    ("leg1", Arm::Leg(0.001)),
    ("leg2", Arm::Leg(0.002)),
    ("leg3", Arm::Leg(0.003)),
    ("mkt1", Arm::Market(1)),
    ("rules", Arm::Rules),
    ("nofire", Arm::NoFire),
];

fn prints(tape: &Tape, t: i64) -> usize {
    tape.at(t + 1) - tape.at(t - 9)
}

/// The crowd's door: an order waits `calm` ms, `crowd` with more than `prints` of the coin in the 10 ms before it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Door {
    calm: i64,
    crowd: i64,
    prints: usize,
}

/// Round 3's door.
const DOOR: Door = Door {
    calm: 4,
    crowd: 11,
    prints: CROWD,
};

impl Door {
    fn crowded(self, tape: &Tape, t: i64) -> bool {
        prints(tape, t) > self.prints
    }

    fn wait(self, tape: &Tape, t: i64) -> i64 {
        if self.crowded(tape, t) {
            self.crowd
        } else {
            self.calm
        }
    }
}

fn door(tape: &Tape, t: i64) -> i64 {
    DOOR.wait(tape, t)
}

/// The price has come 2 % back from the extreme `x`.
fn back(p: i64, x: i64, sd: i8) -> bool {
    if sd > 0 {
        p * 100 >= x * 102
    } else {
        p * 100 <= x * 98
    }
}

fn beyond(p: i64, x: i64, sd: i8) -> bool {
    if sd > 0 {
        p < x
    } else {
        p > x
    }
}

/// Version 4's limit, 0.05 % short of the extreme, on the step, rounded towards it.
fn edge(x: f64, step: i64, sd: i8) -> f64 {
    let st = f64_from_i64(step.max(1));
    if sd > 0 {
        (x * 1.000_5 / st + 1e-9).floor() * st
    } else {
        (x * 0.999_5 / st - 1e-9).ceil() * st
    }
}

/// The first print past a limit in the book from `arrive`, with a taker who meets it; `None`: refused or unfilled.
fn find_fill(tape: &Tape, level: f64, arrive: i64, sd: i8) -> Option<usize> {
    let sgn = f64::from(sd);
    let after = tape.at(arrive + 1);
    if after == 0 || sgn * (tape.px(after - 1) - level) <= 0.0 {
        return None;
    }
    let sold = sd > 0;
    let mut k = after;
    while k < tape.t.len() && tape.ms(k) <= arrive + ORDER_MS {
        let ms = tape.ms(k);
        let mut end = k;
        let (mut past, mut met) = (None, false);
        while end < tape.t.len() && tape.ms(end) == ms {
            if past.is_none() && sgn * (tape.px(end) - level) < 0.0 {
                past = Some(end);
            }
            met |= tape.maker(end) == sold && sgn * (tape.px(end) - level) <= 0.0;
            end += 1;
        }
        if let (Some(x), true) = (past, met) {
            return Some(x);
        }
        k = end;
    }
    None
}

/// The bounce that ends a stick: the first print 2 % back from its extreme.
#[derive(Clone, Copy)]
struct Bounce {
    t: i64,
    ext: i64,
    ext_ms: i64,
}

/// The furthest price of the prints `a..=b` and the ms of its first print.
fn extreme_at(tape: &Tape, a: usize, b: usize, sd: i8) -> (i64, i64) {
    let x = extreme(tape, a, b, sd);
    let i = (a..=b).find(|&k| tape.e8(k) == x).unwrap_or(a);
    (x, tape.ms(i))
}

fn bounce(tape: &Tape, b: Blow) -> Option<Bounce> {
    let (mut ext, mut ext_ms) = extreme_at(tape, b.j, b.i, b.sd);
    let t5 = tape.ms(b.i);
    let mut seen = false;
    let mut k = b.i + 1;
    // the blow's own ms may end in the bounce: it is decided at a ms's last print (`xstop`'s)
    while k < tape.t.len() && tape.ms(k) <= t5 + BOUNCE_MS {
        let p = tape.e8(k);
        if beyond(p, ext, b.sd) {
            (ext, ext_ms, seen) = (p, tape.ms(k), false);
        } else if back(p, ext, b.sd) {
            seen = true;
        }
        if tape.ms(k + 1) != tape.ms(k) {
            if seen && back(p, ext, b.sd) {
                return Some(Bounce {
                    t: tape.ms(k),
                    ext,
                    ext_ms,
                });
            }
            seen = false;
        }
        k += 1;
    }
    None
}

/// A stick with what its lots need.
struct Stick<'a> {
    tape: &'a Tape,
    b: Blow,
    rp: f64,
    step: i64,
    still: bool,
    coin: &'a str,
    ends: HashMap<(i64, i64), i64>,
    exits: HashMap<(i64, i64), i64>,
}

impl Stick<'_> {
    /// The last ms of an order's life for an extreme of `ext_ms`, on the grid's bars.
    fn end(&mut self, ext_ms: i64, off: i64) -> i64 {
        let (tape, sd) = (self.tape, f64::from(self.b.sd));
        *self
            .ends
            .entry((ext_ms, off))
            .or_insert_with(|| colour(tape, ext_ms, sd, off, LIFE_MACD) + NEWS_MS)
    }

    fn decide(&mut self, fill: i64, off: i64) -> i64 {
        let (tape, sd) = (self.tape, f64::from(self.b.sd));
        *self
            .exits
            .entry((fill, off))
            .or_insert_with(|| colour(tape, fill, sd, off, EXIT_MACD))
    }

    fn share_of(&self, ext: f64) -> f64 {
        (0.25 * (ext / self.rp - 1.0).abs()).clamp(0.003, 0.05)
    }

    /// The model's order sent at `send`, in the book at `arrive`: 5 $ at the stop, 500 at most, the takers who met us.
    fn model(&self, v: Bounce, arrive: i64) -> Option<Entry> {
        self.near(v, arrive, 0)
    }

    /// The same order `bps` nearer the market than the strategy's price: filled at its own price, the stop's share unchanged
    /// (a quarter of the blow), the stop, the take and the exits from the fill price.
    fn near(&self, v: Bounce, arrive: i64, bps: i64) -> Option<Entry> {
        let (tape, sd) = (self.tape, self.b.sd);
        let shifted = 1.0 + f64::from(sd) * f64_from_i64(bps) / 10_000.0;
        let level = edge(f64_from_i64(v.ext) * shifted, self.step, sd);
        let x = find_fill(tape, level, arrive, sd)?;
        let s = self.share_of(f64_from_i64(v.ext));
        let fill = tape.ms(x);
        let size = (5.0 / (s + MAKER + TAKER)).min(500.0).min(matching(
            tape,
            fill,
            sd > 0,
            level,
            f64::from(sd),
        ));
        // the one fill the count removes by hand (spec 0.3): a broken print of BABYUSDT on 5 June
        let broken = self.coin == "BABYUSDT" && (fill - 1_780_651_800_842).abs() <= 1_500;
        (size >= 5.0 && !broken).then_some(Entry {
            sd,
            send: v.t,
            arrive,
            fill,
            from: x,
            p_in: level,
            size,
            s,
            still: self.still,
            fee_in: MAKER,
        })
    }

    /// The engine's filled order, with its own stop's share (`stop`), else the share its price gives: the limit stands 0.05 %
    /// short of the extreme.
    fn engine(&self, l: &Lot, stop: Option<f64>) -> Entry {
        let ext = l.p_in * E8 / (1.0 + f64::from(l.sd) * 0.000_5);
        Entry {
            sd: l.sd,
            send: l.send,
            arrive: l.arrive,
            fill: l.fill,
            from: self.tape.at(l.fill),
            p_in: l.p_in * E8,
            size: l.size,
            s: stop.unwrap_or_else(|| self.share_of(ext)),
            still: l.line,
            fee_in: MAKER,
        }
    }
}

/// Where a lot's stop leaves it, and what it met.
struct Sold {
    lot: Lot,
    stopped: bool,
    rejected: bool,
}

/// Our fees (maker, taker) and the exchange's own.
const OURS: (f64, f64) = (MAKER, TAKER);
const VENUE: (f64, f64) = (0.000_2, 0.000_5);

/// One lot's exits. `wait(t)` = how long an order sent at `t` takes to the book.
#[derive(Clone, Copy)]
struct Sale<'a> {
    tape: &'a Tape,
    e: &'a Entry,
    step: f64,
    decide: i64,
    fees: (f64, f64),
}

impl Sale<'_> {
    /// `fee`, one of our two, at this sale's rates.
    fn rate(&self, fee: f64) -> f64 {
        if (fee - MAKER).abs() < 1e-12 {
            self.fees.0
        } else if (fee - TAKER).abs() < 1e-12 {
            self.fees.1
        } else {
            fee
        }
    }

    fn net(&self, price: f64, fee: f64) -> f64 {
        let e = self.e;
        let (fee_in, fee) = (self.rate(e.fee_in), self.rate(fee));
        f64::from(e.sd) * (price - e.p_in) / e.p_in - fee_in - fee * price / e.p_in
    }

    fn level(&self) -> f64 {
        self.e.p_in * (1.0 - f64::from(self.e.sd) * self.e.s)
    }

    /// The first print at or through `level` from print `from` up to `until` ms.
    fn touch(&self, from: usize, level: f64, until: i64) -> Option<usize> {
        let sd = f64::from(self.e.sd);
        (from..self.tape.t.len())
            .take_while(|&i| self.tape.ms(i) <= until)
            .find(|&i| sd * (self.tape.px(i) - level) <= level * 1e-12)
    }

    /// Our market order of `share` of the lot, in the book at `arrive`.
    fn market(&self, arrive: i64, share: f64) -> (i64, f64) {
        let (t, price, _, _) =
            self.tape
                .market(self.tape.at(arrive), self.e.sd > 0, self.e.size * share);
        (t, price)
    }

    /// Takers of the other side a whole step past the limit in `arrive..until`: the share of the lot they took, and the last one's ms.
    fn limit(&self, level: f64, arrive: i64, until: i64) -> (f64, i64) {
        let (tape, e) = (self.tape, self.e);
        let (sd, sold) = (f64::from(e.sd), e.sd > 0);
        let coins = e.size / (e.p_in / E8);
        let (mut j, mut got, mut last) = (tape.at(arrive), 0.0, arrive);
        while j < tape.t.len() && tape.ms(j) < until && got < coins {
            if tape.maker(j) != sold && sd * (tape.px(j) - level) >= self.step - 1e-6 {
                got += tape.usd(j) / (tape.px(j) / E8);
                last = tape.ms(j);
            }
            j += 1;
        }
        ((got / coins).min(1.0), last)
    }

    /// A stop's order in the book at `arrive`: sold there if the price is still two steps our way, else a limit at the level and the
    /// rest by market, sent `REST_MS` after the arrival; `leg`: the rest by a standing `STOP_MARKET` that far beyond the level.
    fn stop(&self, at: usize, arrive: i64, leg: f64, wait: &dyn Fn(i64) -> i64) -> Exit {
        let (sd, level) = (f64::from(self.e.sd), self.level());
        let (t, price) = self.market(arrive, 1.0);
        if sd * (price - sd * 2.0 * self.step - level) >= 0.0 {
            return Exit {
                t,
                net: self.net(price, TAKER),
            };
        }
        let trigger = self.tape.ms(at);
        let (until, send) = if leg > 0.0 {
            let far = level * (1.0 - sd * leg);
            let horizon = self.decide.max(trigger + REST_MS);
            match self.touch(at, far, horizon) {
                Some(i) => {
                    let t = self.tape.ms(i) + (arrive - trigger);
                    (t, (t, t))
                }
                None => (horizon, (horizon, horizon + wait(horizon))),
            }
        } else {
            let send = arrive + REST_MS;
            (send, (send, send + wait(send)))
        };
        let (share, last) = self.limit(level, arrive, until);
        let (mut when, mut rest) = (last, 0.0);
        if share < 1.0 {
            let (t, price) = self.market(send.1, 1.0 - share);
            when = t;
            rest = self.net(price, TAKER);
        }
        Exit {
            t: when,
            net: share * self.net(level, MAKER) + (1.0 - share) * rest,
        }
    }

    /// The lot sold by version 4's exits, the stop left as `arm` says.
    fn lot(&self, coin: &str, grid: u32, arm: Arm, wait: &dyn Fn(i64) -> i64) -> Sold {
        let (tape, e) = (self.tape, self.e);
        let level = self.level();
        let found = self.touch(e.from, level, self.decide);
        let mut rejected = false;
        let limit = match found {
            None => {
                let (t, price) = self.market(self.decide + wait(self.decide), 1.0);
                Exit {
                    t,
                    net: self.net(price, TAKER),
                }
            }
            Some(at) => {
                let t = tape.ms(at);
                // our sale, not sent before the fill's news nor before `first`
                let ours = |first: i64| {
                    let send = first.max(e.fill + wait(e.fill));
                    self.stop(at, send + wait(send), 0.0, wait)
                };
                match arm {
                    Arm::Own => ours(t),
                    Arm::Limit(d) => self.stop(at, t + d, 0.0, wait),
                    Arm::Leg(g) => self.stop(at, t + 1, g, wait),
                    Arm::Market(d) => {
                        let (t, price) = self.market(t + d, 1.0);
                        Exit {
                            t,
                            net: self.net(price, TAKER),
                        }
                    }
                    Arm::Rules => {
                        // the stop goes behind the entry and waits in the same crowd; touched before the fill it is rejected
                        let stands = e.send + wait(e.send);
                        let early = (tape.at(stands)..tape.at(e.fill))
                            .find(|&i| f64::from(e.sd) * (tape.px(i) - level) <= level * 1e-12);
                        match early {
                            Some(i) => {
                                rejected = true;
                                ours(t.max(tape.ms(i) + WORD_MS))
                            }
                            None => self.stop(at, t + 1, 0.0, wait),
                        }
                    }
                    Arm::NoFire => {
                        let cancel = t + HOLD_SALE_MS;
                        ours(cancel + wait(cancel) + WORD_MS)
                    }
                }
            }
        };
        let (price, share, quals) = self.take(e.fill + 2 * wait(e.fill), limit.t);
        let lot = Lot {
            stream: Stream::V4,
            grid,
            coin: coin.to_owned(),
            sd: e.sd,
            send: e.send,
            arrive: e.arrive,
            fill: e.fill,
            line: e.still,
            size: e.size,
            p_in: e.p_in / E8,
            price: price / E8,
            share,
            limit,
            market: limit,
            quals,
            walk: None,
            book: true,
        };
        Sold {
            lot,
            stopped: found.is_some(),
            rejected,
        }
    }

    /// The take: a third at 2.5 %, list lots only, filled before the lot is gone.
    fn take(&self, from: i64, gone: i64) -> (f64, f64, Vec<(i64, f64)>) {
        let (tape, e, step) = (self.tape, self.e, self.step);
        let (sd, sold) = (f64::from(e.sd), e.sd > 0);
        let (mut price, mut share, mut quals) = (e.p_in, 0.0, Vec::new());
        if !e.still {
            let want = e.p_in * (1.0 + sd * 0.025);
            price = if e.sd > 0 {
                (want / step).ceil() * step
            } else {
                (want / step).floor() * step
            };
            share = 1.0 / 3.0;
            let mut left = 4.0 * 500.0 * share / (e.p_in / E8);
            let mut j = tape.at(from);
            while j < tape.t.len() && tape.ms(j) < gone && left > 0.0 {
                if tape.maker(j) != sold && sd * (tape.px(j) - price) >= step - 1e-6 {
                    let c = (tape.usd(j) / (tape.px(j) / E8)).min(left);
                    left -= c;
                    quals.push((tape.ms(j), c));
                }
                j += 1;
            }
        }
        // `Lot::pieces` charges the take a maker's entry: an entry at market pays the difference in the take's price
        (price - sd * (e.fee_in - MAKER) * e.p_in, share, quals)
    }
}

/// (set, date, coin, side, send)
type Key = (&'static str, i64, String, i8, i64);

#[derive(Default)]
struct Out {
    /// (set-arm) -> lots
    lots: BTreeMap<String, Vec<Lot>>,
    /// a count's key -> count
    said: BTreeMap<String, u64>,
    /// a send -> (its grids, $ by arm)
    usd: BTreeMap<Key, (u32, [f64; ARMS.len()])>,
    /// `xdoor late`: (arm, date, coin, side, send) -> what the send's lots made
    sends: BTreeMap<late::Sent, late::Made>,
    /// `xdoor money` with the scenario `maker`: "arm set side" -> what its colour lots met
    tally: BTreeMap<String, maker::Tally>,
    /// `xdoor gap`: a line a lot
    notes: Vec<String>,
}

impl Out {
    fn say(&mut self, key: &str, n: u64) {
        *self.said.entry(key.to_owned()).or_default() += n;
    }

    /// One entry on one grid: every arm's lot into each of `sets`.
    fn sell(&mut self, st: &mut Stick, e: &Entry, grid: (u32, i64), sets: &[&'static str]) {
        let decide = st.decide(e.fill, grid.1);
        let tape = st.tape;
        let sale = Sale {
            tape,
            e,
            step: f64_from_i64(st.step),
            decide,
            fees: OURS,
        };
        let wait = |t| door(tape, t);
        let mut usd = [0.0; ARMS.len()];
        let mut sold = Vec::with_capacity(ARMS.len());
        for ((_, arm), u) in ARMS.iter().zip(usd.iter_mut()) {
            let s = sale.lot(st.coin, grid.0, *arm, &wait);
            *u = dollars(&s.lot);
            sold.push(s);
        }
        for &set in sets {
            let row = self
                .usd
                .entry((
                    set,
                    e.send.div_euclid(DAY_MS),
                    st.coin.to_owned(),
                    e.sd,
                    e.send,
                ))
                .or_default();
            row.0 += 1;
            for (a, b) in row.1.iter_mut().zip(usd) {
                *a += b;
            }
            for ((name, _), s) in ARMS.iter().zip(&sold) {
                self.lots
                    .entry(format!("{set}-{name}"))
                    .or_default()
                    .push(s.lot.clone());
            }
            self.say(&format!("lot\t{set}"), 1);
            if sold.first().is_some_and(|s| s.stopped) {
                self.say(&format!("stopped\t{set}"), 1);
            }
            if sold.iter().any(|s| s.rejected) {
                self.say(&format!("stop rejected before the fill\t{set}"), 1);
            }
        }
    }

    /// The control: the model's entry sold by `xtape`'s own exits at 8 ms, and this file's own sale at a constant 8 ms beside it.
    fn control(&mut self, st: &mut Stick, e: &Entry, grid: (u32, i64), set: &str) {
        let decide = st.decide(e.fill, grid.1);
        let ground = Ground {
            step: st.step,
            x: 8,
        };
        let lot = exits(st.tape, e, ground, st.coin, grid.0, decide);
        let sale = Sale {
            tape: st.tape,
            e,
            step: f64_from_i64(st.step),
            decide,
            fees: OURS,
        };
        let mine = sale.lot(st.coin, grid.0, Arm::Own, &|_| 8).lot;
        let same = mine.limit.t == lot.limit.t
            && (mine.limit.net - lot.limit.net).abs() < 1e-12
            && mine.quals.len() == lot.quals.len();
        self.say(
            &format!("control\t{set}\t{}", if same { "same" } else { "differs" }),
            1,
        );
        self.lots.entry(set.to_owned()).or_default().push(lot);
    }
}

/// An engine lot and whether it waited at 11 ms.
type Engine = HashMap<String, Vec<(bool, Lot)>>;
/// The engine's own stop share of a 4 ms lot, by (coin, side, arrival).
type Stops = HashMap<(String, i8, i64), f64>;

struct Job<'a> {
    roots: Vec<PathBuf>,
    first: i64,
    last: i64,
    engine: &'a Engine,
    stops: &'a Stops,
    /// the piece has the exact 11 ms pass
    exact: bool,
    /// the late-news arms (`xdoor late`), else the round-3 arms
    late: Option<&'a late::Plan>,
}

impl Job<'_> {
    fn mine(&self, t: i64) -> bool {
        (self.first..=self.last).contains(&(t + 4 * 3_600_000).div_euclid(DAY_MS))
    }

    fn coin(&self, coin: &str, out: &mut Out) {
        let engine = self.engine.get(coin).map(Vec::as_slice).unwrap_or_default();
        let mut quiet = [None; 2];
        let mut used = vec![false; engine.len()];
        walk(
            &self.roots,
            coin,
            (self.first - 1, self.last),
            |_, tape, (from, to), step| {
                let all = blows(tape, from, to, 5, &mut quiet);
                for (k, &b) in all.iter().enumerate() {
                    let t5 = tape.ms(b.i);
                    let mut st = Stick {
                        tape,
                        b,
                        rp: tape.px(b.j),
                        step: step.max(1),
                        still: false,
                        coin,
                        ends: HashMap::new(),
                        exits: HashMap::new(),
                    };
                    // the engine's lots of this stick: sent from its blow to the side's next one
                    let end = all
                        .iter()
                        .skip(k + 1)
                        .find(|x| x.sd == b.sd)
                        .map_or(i64::MAX, |x| tape.ms(x.i))
                        .min(t5 + BOUNCE_MS);
                    let mut mine = Vec::new();
                    for ((slow11, l), used) in engine.iter().zip(used.iter_mut()) {
                        // a table's `send` is the arrival less the pass's flight: the signal is the arrival less 4 or 11 ms
                        let signal = l.arrive - if *slow11 { 11 } else { 4 };
                        if !*used
                            && l.sd == b.sd
                            && (t5..end).contains(&signal)
                            && self.mine(l.send)
                        {
                            *used = true;
                            mine.push((*slow11, signal, l.clone()));
                        }
                    }
                    self.engine_lots(&mut st, &mine, out);
                    let level = tape.px(b.j) * (1.0 - f64::from(b.sd) * 0.05);
                    let (listed, still) = class(tape, t5, level, step, b.sd);
                    if listed || still {
                        st.still = !listed;
                        self.model_lots(&mut st, out);
                    }
                }
            },
        );
        for ((slow, l), used) in engine.iter().zip(&used) {
            if !used && self.mine(l.send) {
                out.say(
                    &format!(
                        "engine lot outside every stick\t{}",
                        if *slow { 11 } else { 4 }
                    ),
                    1,
                );
            }
        }
    }

    /// The engine's lots by the crowd's door: a calm signal takes the 4 ms fill, a crowded one the 11 ms fill.
    fn engine_lots(&self, st: &mut Stick, mine: &[(bool, i64, Lot)], out: &mut Out) {
        let tape = st.tape;
        for (slow11, signal, l) in mine {
            let slow = prints(tape, *signal) > CROWD;
            let stop = self
                .stops
                .get(&(l.coin.clone(), l.sd, l.arrive))
                .copied()
                .filter(|_| !*slow11);
            let e = st.engine(l, stop);
            let off = GRIDS.iter().find(|g| g.0 == l.grid).map_or(0, |g| g.1);
            if let Some(own) = stop {
                let by_price = st.engine(l, None).s;
                out.say(
                    if (by_price / own - 1.0).abs() < 0.02 {
                        "stop share by the price\twithin 2 % of the engine's"
                    } else {
                        "stop share by the price\tfurther"
                    },
                    1,
                );
            }
            if *slow11 {
                // the level printed while the entry was still on its way (round 2's «touched»)
                let level = e.p_in * (1.0 - f64::from(e.sd) * e.s);
                let early = (tape.at(e.arrive - 7)..tape.at(e.arrive))
                    .any(|i| f64::from(e.sd) * (tape.px(i) - level) <= 0.0);
                out.say(
                    if early {
                        "11 ms lot\tlevel printed in arrival - 7 .. arrival"
                    } else {
                        "11 ms lot\tlevel not printed before arrival"
                    },
                    1,
                );
            }
            if let Some(plan) = self.late {
                if slow == *slow11 {
                    plan.sell(st, &e, (l.grid, off), out);
                }
                continue;
            }
            if slow == *slow11 {
                out.sell(st, &e, (l.grid, off), &["h"]);
            }
            if !*slow11 && !slow {
                out.sell(st, &e, (l.grid, off), &["hm"]);
            }
        }
    }

    /// The model's fills of the stick.
    fn model_lots(&self, st: &mut Stick, out: &mut Out) {
        let tape = st.tape;
        let Some(v) = bounce(tape, st.b) else { return };
        if !self.mine(v.t) {
            return;
        }
        let t5 = tape.ms(st.b.i);
        let slow = prints(tape, v.t) > CROWD;
        out.say(if slow { "send\tcrowded" } else { "send\tcalm" }, 1);
        // the life starts at the blow's print where the extreme is older (spec 12.2); the grids differ by a bar's edge
        let off0 = GRIDS.first().map_or(0, |g| g.1);
        if v.t > st.end(v.ext_ms.max(t5), off0) {
            return;
        }
        if let Some(plan) = self.late {
            plan.model(st, v, slow && !self.exact, out);
            return;
        }
        let crowd = if slow { 11 } else { 4 };
        for (arrive, set) in [(4, Some("m4x8")), (11, Some("m11x8")), (crowd, None)] {
            let Some(e) = st.model(v, v.t + arrive) else {
                continue;
            };
            for (grid, off) in GRIDS {
                if e.fill > st.end(v.ext_ms.max(t5), off) {
                    continue;
                }
                match set {
                    Some(set) => out.control(st, &e, (grid, off), set),
                    None => {
                        let mut sets: Vec<&'static str> = vec!["m"];
                        if slow {
                            sets.push("hm");
                            if !self.exact {
                                sets.push("h");
                            }
                        }
                        out.sell(st, &e, (grid, off), &sets);
                    }
                }
            }
        }
    }
}

/// The 4 ms lots' stop shares from the engine's own table of cell 3404 (`site-new/4/root/lots.tsv`).
fn stops(path: &str) -> Result<Stops> {
    let text = std::fs::read_to_string(path).with_context(|| path.to_owned())?;
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().context("empty")?.split('\t').collect();
    let at = |name: &str| {
        head.iter()
            .position(|h| *h == name)
            .with_context(|| format!("{path}: no column {name}"))
    };
    let cols = [
        at("cell")?,
        at("coin")?,
        at("sd")?,
        at("t_arrive_ms")?,
        at("p_in")?,
        at("stop_px")?,
    ];
    let mut out = HashMap::new();
    for line in lines {
        let f: Vec<&str> = line.split('\t').collect();
        let got = cols.map(|i| f.get(i).copied().unwrap_or_default());
        let [cell, coin, sd, arrive, p_in, stop] = got;
        if cell != "3404" {
            continue;
        }
        let (p_in, stop): (f64, f64) = (p_in.parse()?, stop.parse()?);
        let sd: i8 = sd.parse()?;
        out.insert(
            (coin.to_owned(), sd.signum(), arrive.parse()?),
            (1.0 - stop / p_in).abs(),
        );
    }
    Ok(out)
}

/// Version 4's engine lots by coin, the crowd's door of each table's set.
fn engine(four: &[String], eleven: &[String]) -> Result<Engine> {
    let mut by: Engine = HashMap::new();
    for (slow, files) in [(false, four), (true, eleven)] {
        for path in files {
            for l in Table::read(Path::new(path))?.lots {
                if l.stream == Stream::V4 {
                    by.entry(l.coin.clone()).or_default().push((slow, l));
                }
            }
        }
    }
    Ok(by)
}

fn run(a: &[String]) -> Result<()> {
    let [out, first, last, threads, symbols, roots, stops_path, tables @ ..] = a else {
        bail!("usage: xdoor run OUT FIRST LAST THREADS SYMBOLS ROOTS STOPS E4... -- E11...");
    };
    let out_dir = PathBuf::from(out);
    let (first, last): (i64, i64) = (first.parse()?, last.parse()?);
    let threads: usize = threads.parse()?;
    let symbols = std::fs::read_to_string(symbols).context("symbols")?;
    let mut coins: Vec<&str> = symbols
        .split([',', '\n', ' '])
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "LYNUSDT")
        .collect();
    coins.sort_unstable();
    coins.dedup();
    let cut = tables.iter().position(|s| s == "--").context("no --")?;
    let (four, eleven) = tables.split_at(cut);
    let eleven = eleven.get(1..).unwrap_or_default();
    let engine = engine(four, eleven)?;
    let job = Job {
        roots: roots.split(',').map(PathBuf::from).collect(),
        first,
        last,
        engine: &engine,
        stops: &stops(stops_path)?,
        exact: !eleven.is_empty(),
        late: None,
    };
    let one = |coin: &str, out: &mut Out| job.coin(coin, out);
    each((first, last), &coins, threads, &out_dir, one)
}

/// Every coin of a piece on `threads` threads, then its files.
fn each(
    (first, last): (i64, i64),
    coins: &[&str],
    threads: usize,
    out_dir: &Path,
    one: impl Fn(&str, &mut Out) + Sync,
) -> Result<()> {
    let (next, all) = (AtomicUsize::new(0), Mutex::new(Vec::<(usize, Out)>::new()));
    std::thread::scope(|scope| {
        for _ in 0..threads.max(1) {
            scope.spawn(|| loop {
                let n = next.fetch_add(1, Ordering::Relaxed);
                let Some(coin) = coins.get(n) else { break };
                let mut out = Out::default();
                one(coin, &mut out);
                if let Ok(mut v) = all.lock() {
                    v.push((n, out));
                }
            });
        }
    });
    let mut parts = all
        .into_inner()
        .map_err(|_| anyhow::anyhow!("a thread died"))?;
    parts.sort_by_key(|p| p.0);
    ensure!(parts.len() == coins.len(), "a coin is missing");
    write(out_dir, (first, last), parts.into_iter().map(|p| p.1))
}

fn write(
    out_dir: &Path,
    (first, last): (i64, i64),
    parts: impl Iterator<Item = Out>,
) -> Result<()> {
    let mut sum = Out::default();
    for p in parts {
        for (k, v) in p.said {
            *sum.said.entry(k).or_default() += v;
        }
        for (k, v) in p.lots {
            sum.lots.entry(k).or_default().extend(v);
        }
        sum.usd.extend(p.usd);
        sum.notes.extend(p.notes);
        for (k, v) in p.tally {
            sum.tally.entry(k).or_default().add(&v);
        }
        for (k, v) in p.sends {
            sum.sends.entry(k).or_default().add(&v);
        }
    }
    let ground = format!("{}_{}", date_of_day(first), date_of_day(last));
    std::fs::create_dir_all(out_dir)?;
    let mut text = String::new();
    for (k, v) in &sum.said {
        let _ = writeln!(text, "{ground}\t{k}\t{v}");
    }
    std::fs::write(out_dir.join(format!("count-{ground}.tsv")), text)?;
    let mut text = String::new();
    for ((set, day, coin, sd, send), (grids, usd)) in &sum.usd {
        // a quarter of the four grids' $
        let _ = write!(
            text,
            "{set}\t{}\t{coin}\t{sd}\t{send}\t{grids}",
            date_of_day(*day)
        );
        for u in usd {
            let _ = write!(text, "\t{:.4}", u / 4.0);
        }
        text.push('\n');
    }
    std::fs::write(out_dir.join(format!("usd-{ground}.tsv")), text)?;
    late::write(out_dir, &ground, &sum.sends)?;
    if !sum.notes.is_empty() {
        let text = sum.notes.join("\n") + "\n";
        std::fs::write(out_dir.join(format!("gap-{ground}.tsv")), text)?;
    }
    if !sum.tally.is_empty() {
        let text = maker::lines(&ground, &sum.tally);
        std::fs::write(out_dir.join(format!("maker-{ground}.tsv")), text)?;
    }
    for (arm, lots) in sum.lots {
        let t = Table {
            ground: ground.clone(),
            first,
            days: usize::try_from(last - first + 1)?,
            flight: 4,
            lots,
            books: true,
        };
        save(&t, &out_dir.join(arm))?;
    }
    Ok(())
}

/// The span of days a send's date belongs to.
fn span(date: &str) -> &'static str {
    match date {
        d if d < "2026-08-01" => "feb-jul",
        d if d < "2026-10-01" => "aug-sep",
        d if d < "2026-12-19" => "oct-18dec",
        _ => "late-dec",
    }
}

/// (date, coin, side, own $, arm $) of one send.
type Row = (String, String, String, f64, f64);

fn top(arm: &str, files: &[String]) -> Result<()> {
    let col = ARMS
        .iter()
        .position(|a| a.0 == arm)
        .context("an unknown arm")?;
    let mut by: BTreeMap<String, Vec<Row>> = BTreeMap::new();
    for path in files {
        for line in std::fs::read_to_string(path)
            .with_context(|| path.clone())?
            .lines()
        {
            let f: Vec<&str> = line.split('\t').collect();
            let [set, date, coin, sd, _, _, usd @ ..] = f.as_slice() else {
                bail!("{path}: {line}");
            };
            let get = |i: usize| -> Result<f64> { Ok(usd.get(i).context("short")?.parse()?) };
            by.entry((*set).to_owned()).or_default().push((
                (*date).to_owned(),
                (*coin).to_owned(),
                (*sd).to_owned(),
                get(0)?,
                get(col)?,
            ));
        }
    }
    for (set, mut rows) in by {
        rows.sort_by(|a, b| (b.4 - b.3).abs().total_cmp(&(a.4 - a.3).abs()));
        for name in ["all", "feb-jul", "aug-sep", "oct-18dec", "late-dec"] {
            let of: Vec<&Row> = rows
                .iter()
                .filter(|r| name == "all" || span(&r.0) == name)
                .collect();
            let diff = |r: &&Row| r.4 - r.3;
            let (all, ten): (f64, f64) = (
                of.iter().map(diff).sum(),
                of.iter().take(10).map(diff).sum(),
            );
            println!(
                "sum\t{set}\t{arm}\t{name}\tsends {}\tdifference {all:.1}\tthe ten {ten:.1}\twithout them {:.1}",
                of.len(),
                all - ten
            );
        }
        for r in rows.iter().take(10) {
            println!(
                "lot\t{set}\t{arm}\t{}\t{}\t{}\town {:.2}\t{arm} {:.2}\tdifference {:.2}",
                r.0,
                r.1,
                r.2,
                r.3,
                r.4,
                r.4 - r.3
            );
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    match a.split_first() {
        Some((mode, rest)) if mode == "run" => run(rest),
        Some((mode, rest)) if mode == "late" => late::run(rest),
        Some((mode, rest)) if mode == "late-sum" => late::sum(rest),
        Some((mode, rest)) if mode == "money" => money::run(rest),
        Some((mode, rest)) if mode == "money-count" => money::sum(rest),
        Some((mode, rest)) if mode == "month" => month::run(rest),
        Some((mode, rest)) if mode == "anchor" => anchor::run(rest),
        Some((mode, rest)) if mode == "maker-sum" => maker::sum(rest),
        Some((mode, rest)) if mode == "gap" => money::gap(rest),
        Some((mode, rest)) if mode == "gap-sum" => gap::sum(rest),
        Some((mode, rest)) if mode == "top" => {
            let (arm, files) = rest.split_first().context("xdoor top ARM USD...")?;
            top(arm, files)
        }
        _ => {
            bail!("xdoor run|late|late-sum|money|money-count|month|anchor|maker-sum|gap|gap-sum|top ...")
        }
    }
}
