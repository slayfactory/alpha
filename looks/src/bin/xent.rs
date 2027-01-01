//! TK-1129 `kb/task/TK-1129/exchange-queue.md`, H-650 and H-649: two entries that do not stand in the exchange's line, as
//! lot tables for `alpha-rows`, with version 4's own lots sold by the same exit model as the control. Owner: «Аааа нихуя себе
//! прогрессивно. Делаем. Поищи еще прогрессивные механик вот такого рода взлома».
//!
//! `xent pick OUT FALLS LOTS F FEATURE L,L,L` - one cell of H-649's grids out of the pass's tables (`pick`).
//! `xent OUT THREADS SYMBOLS ROOTS TABLES...` - ROOTS = tick stores, comma separated, the first that holds a day is read;
//! TABLES = version 4's stored lot tables of 4 and 8 ms. One pass over the tape, 1.02 - 29.12.2026, no engine pass.
//!
//! The exit model (one for every arm): colour exit on 0.25-s bars of four grids, the stop at a quarter of the stick with the
//! limit at the level for 100 ms, a third taken at 2.5 % on list lots; a market order takes the exit side's next prints for its
//! $ (no book). No book shrink of the size (spec 8.3) in any arm.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use alpha::breakout::xgrid::xcols::{date_of_day, read_day_file, Day};
use alpha::wickentry::blowlist::grid_step;
use alpha::wickentry::macd::{bar_end, bar_of, MacdState};
use alpha::wickwalk::num::f64_from_i64;
use alpha_rows::table::{Exit, Lot, Stream, Table};
use anyhow::{Context, Result};

const DAY_MS: i64 = 86_400_000;
/// 31.01.2026 (read as the day before only), 1.02.2026, 29.12.2026: nothing later is a day of the count.
const FIRST: i64 = 20_485;
const LAST: i64 = 20_816;
const MAKER: f64 = 0.000_14;
const TAKER: f64 = 0.000_35;
const E8: f64 = 1e8;
const GRIDS: [(u32, i64); 4] = [(0, 125), (250, 187), (500, 0), (750, 62)];
const BAR: i64 = 250;
const WARM_MS: i64 = 40 * 104 * BAR;
const HOLD_MS: i64 = 600_000;
const ORDER_MS: i64 = 1_000;
const QUIET_MS: i64 = 60_000;

/// The prints of a span: ms, price x 1e8, $, the buyer is the maker (the taker sold).
#[derive(Default)]
struct Tape {
    t: Vec<i64>,
    p: Vec<i64>,
    v: Vec<f64>,
    bm: Vec<bool>,
}

impl Tape {
    fn extend(&mut self, d: &Day, from: usize, to: usize) {
        self.t.extend(d.t.iter().take(to).skip(from));
        self.p.extend(d.p.iter().take(to).skip(from));
        self.v.extend(d.v.iter().take(to).skip(from));
        self.bm.extend(d.bm.iter().take(to).skip(from));
    }

    fn ms(&self, i: usize) -> i64 {
        self.t.get(i).copied().unwrap_or(i64::MAX)
    }

    fn e8(&self, i: usize) -> i64 {
        self.p.get(i).copied().unwrap_or(0)
    }

    fn usd(&self, i: usize) -> f64 {
        self.v.get(i).copied().unwrap_or(0.0)
    }

    fn maker(&self, i: usize) -> bool {
        self.bm.get(i).copied().unwrap_or(false)
    }

    /// The first print at or after `ms`.
    fn at(&self, ms: i64) -> usize {
        self.t.partition_point(|&x| x < ms)
    }

    fn px(&self, i: usize) -> f64 {
        f64_from_i64(self.e8(i))
    }

    /// A market order of `usd` from print `from`: the next prints whose taker took our side (`sold` = the taker sold) until the
    /// $ are there, one second at most. (ms of the first, mean price, $ got.) Without such a print in a minute: the last print.
    fn market(&self, from: usize, sold: bool, usd: f64) -> (i64, f64, f64, usize) {
        let mut i = from;
        let (mut got, mut coins, mut first) = (0.0, 0.0, None);
        while i < self.t.len() {
            if self.maker(i) == sold {
                let (t0, _) = *first.get_or_insert((self.ms(i), i));
                if self.ms(i) >= t0 + 1_000 {
                    break;
                }
                let take = self.usd(i).min(usd - got);
                got += take;
                coins += take / self.px(i);
                if got >= usd - 1e-9 {
                    break;
                }
            }
            if first.is_none() && self.ms(i) > self.ms(from.min(self.t.len() - 1)) + 60_000 {
                break;
            }
            i += 1;
        }
        match first {
            Some((t, at)) if coins > 0.0 => (t, got / coins, got, at),
            _ => {
                let last = from.min(self.t.len() - 1);
                (self.ms(last), self.px(last), 0.0, last)
            }
        }
    }
}

/// An entry as filled.
struct Entry {
    sd: i8,
    /// when the order was sent, arrived and filled
    send: i64,
    arrive: i64,
    fill: i64,
    /// the first print that may fire the stop
    from: usize,
    p_in: f64,
    /// the order, $
    size: f64,
    /// the stop's distance, a share
    s: f64,
    still: bool,
    fee_in: f64,
}

/// The price step of the day x 1e8 and the exit's flight, ms.
#[derive(Clone, Copy)]
struct Ground {
    step: i64,
    x: i64,
}

/// The colour exit's decision: the end of the first bar whose histogram is lower than the one before, which was in our favour,
/// after the histogram first crossed into our favour on the fill's bar or later.
fn colour(tape: &Tape, fill: i64, sd: f64, off: i64) -> i64 {
    let k = tape.at(fill - WARM_MS);
    let end = fill + HOLD_MS;
    let mut i = k;
    let mut b = bar_of(tape.ms(k.min(tape.t.len() - 1)), off, BAR);
    let fill_bar = bar_of(fill, off, BAR);
    let mut close = tape.px(k.min(tape.t.len() - 1));
    let mut macd = MacdState::new(12, 104, 42);
    let (mut prev, mut crossed) = (0.0, false);
    while bar_end(b, off, BAR) <= end {
        let be = bar_end(b, off, BAR);
        while i < tape.t.len() && tape.ms(i) < be {
            close = tape.px(i);
            i += 1;
        }
        let h = macd.push(close) * sd;
        if b >= fill_bar {
            if crossed && h < prev && prev > 0.0 {
                return be;
            }
            if !crossed && prev <= 0.0 && h > 0.0 {
                crossed = true;
            }
        }
        prev = h;
        b += 1;
    }
    end
}

/// The lot sold by version 4's exits with the exit's flight `g.x`.
fn exits(tape: &Tape, e: &Entry, g: Ground, coin: &str, grid: u32, off: i64) -> Lot {
    let sd = f64::from(e.sd);
    let level = e.p_in * (1.0 - sd * e.s);
    let step = f64_from_i64(g.step);
    // a long sells into takers who sell
    let sold = e.sd > 0;
    let decide = colour(tape, e.fill, sd, off);
    let mut stop = None;
    let mut i = e.from;
    while i < tape.t.len() && tape.ms(i) <= decide {
        if sd * (tape.px(i) - level) <= level * 1e-12 {
            stop = Some(tape.ms(i));
            break;
        }
        i += 1;
    }
    // a share of the lot's $, fees in, for a sale at `price` with `fee`
    let net =
        |price: f64, fee: f64| sd * (price - e.p_in) / e.p_in - e.fee_in - fee * price / e.p_in;
    let coins = e.size / (e.p_in / E8);
    let (limit, market) = match stop {
        None => {
            let (t, price, _, _) = tape.market(tape.at(decide + g.x), sold, e.size);
            let out = Exit {
                t,
                net: net(price, TAKER),
            };
            (out, out)
        }
        Some(at) => {
            let fired = at.max(e.fill + g.x);
            let (t, price, _, _) = tape.market(tape.at(fired + g.x), sold, e.size);
            let now = Exit {
                t,
                net: net(price, TAKER),
            };
            if sd * (price - sd * 2.0 * step - level) >= 0.0 {
                (now, now)
            } else {
                // the limit at the level for 100 ms, filled by the other side's takers a whole step past it
                let (mut j, mut got, mut last) = (tape.at(fired + g.x), 0.0, fired + g.x);
                while j < tape.t.len() && tape.ms(j) < fired + g.x + 100 && got < coins {
                    if tape.maker(j) != sold && sd * (tape.px(j) - level) >= step - 1e-6 {
                        got += tape.usd(j) / (tape.px(j) / E8);
                        last = tape.ms(j);
                    }
                    j += 1;
                }
                let share = (got / coins).min(1.0);
                let (mut when, mut rest) = (last, 0.0);
                if share < 1.0 {
                    let (t, price, _, _) = tape.market(
                        tape.at(fired + g.x + 100 + g.x),
                        sold,
                        e.size * (1.0 - share),
                    );
                    when = t;
                    rest = net(price, TAKER);
                }
                (
                    Exit {
                        t: when,
                        net: share * net(level, MAKER) + (1.0 - share) * rest,
                    },
                    now,
                )
            }
        }
    };
    // the take: a third at 2.5 %, list lots only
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
        let mut j = tape.at(e.fill + 2 * g.x);
        while j < tape.t.len() && tape.ms(j) < limit.t && left > 0.0 {
            if tape.maker(j) != sold && sd * (tape.px(j) - price) >= step - 1e-6 {
                let c = tape.usd(j) / (tape.px(j) / E8);
                let c = c.min(left);
                left -= c;
                quals.push((tape.ms(j), c));
            }
            j += 1;
        }
    }
    // `Lot::pieces` charges the take a maker's entry: an entry at market pays the difference in the take's price
    let price = price - sd * (e.fee_in - MAKER) * e.p_in;
    Lot {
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
        market,
        quals,
        walk: None,
        book: true,
    }
}

/// A move of the counted size.
#[derive(Clone, Copy)]
struct Blow {
    sd: i8,
    /// the print that makes it and the reference print
    i: usize,
    j: usize,
}

/// The moves of `pct` % against the print at or before one second earlier, one a side a minute; prints `from..to`.
fn blows(tape: &Tape, from: usize, to: usize, pct: i64, last: &mut [Option<i64>; 2]) -> Vec<Blow> {
    let mut out = Vec::new();
    let mut j = 0;
    for i in from..to {
        let t = tape.ms(i);
        while j < tape.t.len() && tape.ms(j) <= t - 1_000 {
            j += 1;
        }
        let Some(r) = j.checked_sub(1) else { continue };
        let (p, rp) = (tape.e8(i), tape.e8(r));
        let hits = [
            (1_i8, p * 100 <= rp * (100 - pct)),
            (-1_i8, p * 100 >= rp * (100 + pct)),
        ];
        for (quiet, (sd, hit)) in last.iter_mut().zip(hits) {
            if hit && quiet.is_none_or(|x| t - x > QUIET_MS) {
                *quiet = Some(t);
                out.push(Blow { sd, i, j: r });
            }
        }
    }
    out
}

/// The furthest price of the prints `a..=b` against the side.
fn extreme(tape: &Tape, a: usize, b: usize, sd: i8) -> i64 {
    let end = b.max(a).min(tape.p.len().saturating_sub(1));
    let span = tape.p.get(a..=end).unwrap_or_default();
    let x = if sd > 0 {
        span.iter().min()
    } else {
        span.iter().max()
    };
    x.copied().unwrap_or(tape.e8(a))
}

/// (listed, still): the list by the day's price step, the still line by the 240 complete minutes before the stick's minute.
fn class(tape: &Tape, t: i64, price: f64, step: i64, sd: i8) -> (bool, bool) {
    let listed = step > 0 && f64_from_i64(step) / price < 0.000_1;
    if listed || sd < 0 {
        return (listed, false);
    }
    let minute = t.div_euclid(60_000) * 60_000;
    let (a, b) = (tape.at(minute - 240 * 60_000), tape.at(minute));
    let (mut lo, mut hi) = (i64::MAX, i64::MIN);
    for k in a..b {
        // the last print of its minute
        if k + 1 >= b || tape.ms(k + 1).div_euclid(60_000) != tape.ms(k).div_euclid(60_000) {
            lo = lo.min(tape.e8(k));
            hi = hi.max(tape.e8(k));
        }
    }
    let still = lo <= hi && (hi - lo) * 10 < lo;
    (listed, still)
}

/// The $ of the takers who meet us at our price or past it within a second of the fill.
fn matching(tape: &Tape, fill: i64, sold: bool, our: f64, sd: f64) -> f64 {
    let (a, b) = (tape.at(fill), tape.at(fill + 1_000));
    (a..b)
        .filter(|&k| tape.maker(k) == sold && sd * (tape.px(k) - our) <= 0.0)
        .map(|k| tape.usd(k))
        .sum()
}

/// H-650: the exchange's trailing order, alive `place` ms after the 5 % print, that buys at market `act` ms after its trigger.
fn trailing(tape: &Tape, b: Blow, place: i64, act: i64, still: bool) -> Option<Entry> {
    let sd = f64::from(b.sd);
    let (t5, rp) = (tape.ms(b.i), tape.e8(b.j));
    let level = f64_from_i64(rp) * (1.0 - sd * 0.05);
    let alive = t5 + place;
    let mut k = tape.at(alive + 1);
    let mut ext: Option<i64> = None;
    let fired = loop {
        if k >= tape.t.len() || tape.ms(k) > alive + ORDER_MS {
            return None;
        }
        let p = tape.e8(k);
        match ext {
            None => {
                if sd * (f64_from_i64(p) - level) <= 0.0 {
                    ext = Some(p);
                }
            }
            Some(x) => {
                let x = if b.sd > 0 { x.min(p) } else { x.max(p) };
                ext = Some(x);
                let back = if b.sd > 0 {
                    p * 100 >= x * 102
                } else {
                    p * 100 <= x * 98
                };
                if back {
                    break k;
                }
            }
        }
        k += 1;
    };
    // a long buys from takers who buy
    let buyer_side = b.sd < 0;
    let from = if act == 0 {
        fired + 1
    } else {
        tape.at(tape.ms(fired) + act)
    };
    if from >= tape.t.len() {
        return None;
    }
    let stick =
        |upto: usize| (f64_from_i64(extreme(tape, b.j, upto, b.sd)) / f64_from_i64(rp) - 1.0).abs();
    let s = (0.25 * stick(fired)).clamp(0.003, 0.05);
    let want = (5.0 / (s + 2.0 * TAKER)).min(500.0);
    let (fill, price, got, at) = tape.market(from, buyer_side, want);
    if got < 5.0 {
        return None;
    }
    Some(Entry {
        sd: b.sd,
        send: t5,
        arrive: alive,
        fill,
        from: at + 1,
        p_in: price,
        size: got,
        s,
        still,
        fee_in: TAKER,
    })
}

/// H-649: a post-only limit `depth` % from the reference, sent at the 4 % print, in the book `flight` ms later, standing one
/// second.
enum Early {
    Filled(Box<Entry>, bool),
    Refused,
    Unfilled,
}

fn early(tape: &Tape, b: Blow, depth: i64, flight: i64, step: i64, still: bool) -> Early {
    let sd = f64::from(b.sd);
    let (t4, rp) = (tape.ms(b.i), tape.e8(b.j));
    let raw = f64_from_i64(rp) * (1.0 - sd * f64_from_i64(depth) / 100.0);
    let st = f64_from_i64(step.max(1));
    // rounded towards the extreme: never nearer to the market than 5 %
    let level = if b.sd > 0 {
        (raw / st + 1e-9).floor() * st
    } else {
        (raw / st - 1e-9).ceil() * st
    };
    let arrive = t4 + flight;
    let after = tape.at(arrive + 1);
    // post-only: the market has already reached our level when the order arrives
    if after == 0 || sd * (tape.px(after - 1) - level) <= 0.0 {
        return Early::Refused;
    }
    let sold = b.sd > 0;
    let mut k = after;
    while k < tape.t.len() && tape.ms(k) <= arrive + ORDER_MS {
        let ms = tape.ms(k);
        let mut end = k;
        let (mut beyond, mut met) = (None, false);
        while end < tape.t.len() && tape.ms(end) == ms {
            if beyond.is_none() && sd * (tape.px(end) - level) < 0.0 {
                beyond = Some(end);
            }
            met |= tape.maker(end) == sold && sd * (tape.px(end) - level) <= 0.0;
            end += 1;
        }
        if let (Some(x), true) = (beyond, met) {
            let stick = (f64_from_i64(extreme(tape, b.j, x, b.sd)) / f64_from_i64(rp) - 1.0).abs();
            let s = (0.25 * stick).clamp(0.003, 0.05);
            let size = (5.0 / (s + MAKER + TAKER))
                .min(500.0)
                .min(matching(tape, ms, sold, level, sd));
            if size < 5.0 {
                return Early::Unfilled;
            }
            // the stick's end: the furthest price before the price is 2 % back from it, a minute at most
            let mut last = extreme(tape, b.j, x, b.sd);
            let mut m = x;
            while m < tape.t.len() && tape.ms(m) <= ms + 60_000 {
                let p = tape.e8(m);
                last = if b.sd > 0 { last.min(p) } else { last.max(p) };
                let back = if b.sd > 0 {
                    p * 100 >= last * 102
                } else {
                    p * 100 <= last * 98
                };
                if back {
                    break;
                }
                m += 1;
            }
            let flying = sd * (level - f64_from_i64(last)) > 0.01 * f64_from_i64(last);
            return Early::Filled(
                Box::new(Entry {
                    sd: b.sd,
                    send: t4,
                    arrive,
                    fill: ms,
                    from: x,
                    p_in: level,
                    size,
                    s,
                    still,
                    fee_in: MAKER,
                }),
                flying,
            );
        }
        k = end;
    }
    Early::Unfilled
}

/// The levels H-649's order is tried at, % from the reference, and its flights.
const DEPTHS: [i64; 5] = [5, 6, 7, 8, 10];
const FLIGHTS: [i64; 2] = [4, 11];

/// A 4 % fall as it is known at the print that reaches 4 %: ms since the last print that had not fallen at all, the prints and $
/// since it, the share of the biggest single taker order (one ms, our meeting side) in those $, ms since the print of an earlier
/// ms.
fn features(tape: &Tape, b: Blow) -> (i64, usize, f64, f64, i64) {
    let sd = f64::from(b.sd);
    let rp = tape.px(b.j);
    let mut k = b.i;
    while k > b.j && sd * (tape.px(k) - rp) < 0.0 {
        k -= 1;
    }
    let sold = b.sd > 0;
    let (mut usd, mut top, mut sweep, mut ms) = (0.0, 0.0_f64, 0.0, i64::MIN);
    for m in k + 1..=b.i {
        usd += tape.usd(m);
        if tape.ms(m) != ms {
            ms = tape.ms(m);
            sweep = 0.0;
        }
        if tape.maker(m) == sold {
            sweep += tape.usd(m);
            top = top.max(sweep);
        }
    }
    let mut g = b.i;
    while g > 0 && tape.ms(g) == tape.ms(b.i) {
        g -= 1;
    }
    let t = tape.ms(b.i);
    (
        t - tape.ms(k),
        b.i - k,
        usd,
        if usd > 0.0 { top / usd } else { 0.0 },
        t - tape.ms(g),
    )
}

/// The stick after the 4 % print: its furthest price before 2 % back (a minute at most), and when each depth was first passed
/// before that, ms after the print; -1 = never.
fn path(tape: &Tape, b: Blow) -> (f64, [i64; 5]) {
    let sd = f64::from(b.sd);
    let (t4, rp) = (tape.ms(b.i), tape.px(b.j));
    let mut last = extreme(tape, b.j, b.i, b.sd);
    let mut at = [-1_i64; 5];
    let mut m = b.i;
    while m < tape.t.len() && tape.ms(m) <= t4 + 60_000 {
        let p = tape.e8(m);
        last = if b.sd > 0 { last.min(p) } else { last.max(p) };
        for (when, depth) in at.iter_mut().zip(DEPTHS) {
            if *when < 0 && sd * (tape.px(m) - rp * (1.0 - sd * f64_from_i64(depth) / 100.0)) < 0.0
            {
                *when = tape.ms(m) - t4;
            }
        }
        let back = if b.sd > 0 {
            p * 100 >= last * 102
        } else {
            p * 100 <= last * 98
        };
        if back {
            break;
        }
        m += 1;
    }
    ((f64_from_i64(last) / rp - 1.0).abs() * 100.0, at)
}

/// A lot's $ at the size it was sent with, fees in.
fn dollars(l: &Lot) -> f64 {
    l.pieces(l.size.min(500.0), false)
        .iter()
        .map(|x| x.pnl)
        .sum()
}

#[derive(Default)]
struct Out {
    /// a line of `falls.tsv` a 4 % fall
    falls: Vec<String>,
    /// variant -> (range, lots)
    lots: BTreeMap<String, Vec<(usize, Lot)>>,
    said: BTreeMap<String, u64>,
}

impl Out {
    fn say(&mut self, key: &str) {
        *self.said.entry(key.to_owned()).or_default() += 1;
    }
}

/// A version 4 lot of the stored tables: (range, its flight, the lot).
type Stored = (usize, i64, Lot);

struct Job<'a> {
    roots: Vec<PathBuf>,
    /// (first day GMT+4, days) of each range
    ranges: Vec<(i64, i64)>,
    stored: &'a HashMap<String, Vec<Stored>>,
}

impl Job<'_> {
    fn read(&self, coin: &str, d: i64) -> Option<Day> {
        if !(FIRST - 1..=LAST).contains(&d) {
            return None;
        }
        let name = format!("{coin}-{}.tk", date_of_day(d));
        self.roots
            .iter()
            .find_map(|r| read_day_file(&r.join(coin).join(&name), d))
    }

    /// The range of an instant (the ranges are cut by GMT+4 days).
    fn range(&self, t: i64) -> Option<usize> {
        let day = (t + 4 * 3_600_000).div_euclid(DAY_MS);
        self.ranges
            .iter()
            .position(|&(first, days)| day >= first && day < first + days)
    }

    fn coin(&self, coin: &str, out: &mut Out) {
        let stored = self.stored.get(coin).map(Vec::as_slice).unwrap_or_default();
        let (mut quiet5, mut quiet4) = ([None; 2], [None; 2]);
        let mut prev: Option<Day> = None;
        let mut cur = self.read(coin, FIRST - 1);
        let mut step_before = cur.as_ref().map_or(0, |d| grid_step(&d.p));
        prev = std::mem::replace(&mut cur, self.read(coin, FIRST)).or(prev);
        for d in FIRST..=LAST {
            let next = self.read(coin, d + 1);
            let mine: Vec<&Stored> = stored
                .iter()
                .filter(|s| s.2.send.div_euclid(DAY_MS) == d)
                .collect();
            let mut own_step = 0;
            if let Some(today) = &cur {
                own_step = grid_step(&today.p);
                let step = if step_before > 0 {
                    step_before
                } else {
                    own_step
                };
                // 5 h of the day before (the still line and the bars' warm-up) and 20 min of the next
                let mut tape = Tape::default();
                if let Some(p) = &prev {
                    let a = p.t.partition_point(|&x| x < d * DAY_MS - 18_000_000);
                    tape.extend(p, a, p.t.len());
                }
                let from = tape.t.len();
                tape.extend(today, 0, today.t.len());
                let to = tape.t.len();
                if let Some(n) = &next {
                    let b = n.t.partition_point(|&x| x < (d + 1) * DAY_MS + 1_200_000);
                    tape.extend(n, 0, b);
                }
                if to > from {
                    self.day(
                        coin,
                        &tape,
                        (from, to),
                        step,
                        (&mut quiet5, &mut quiet4),
                        &mine,
                        out,
                    );
                }
            }
            if own_step > 0 {
                step_before = own_step;
            } else {
                step_before = 0;
            }
            prev = cur.take();
            cur = next;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn day(
        &self,
        coin: &str,
        tape: &Tape,
        span: (usize, usize),
        step: i64,
        quiet: (&mut [Option<i64>; 2], &mut [Option<i64>; 2]),
        stored: &[&Stored],
        out: &mut Out,
    ) {
        let (from, to) = span;
        let five = blows(tape, from, to, 5, quiet.0);
        for &b in &five {
            let t5 = tape.ms(b.i);
            let Some(range) = self.range(t5) else {
                continue;
            };
            let level = tape.px(b.j) * (1.0 - f64::from(b.sd) * 0.05);
            let (listed, still) = class(tape, t5, level, step, b.sd);
            if !listed && !still {
                continue;
            }
            out.say("sticks 5%");
            for (place, act) in [(4, 0), (4, 6), (11, 0), (11, 6)] {
                let name = format!("A{place}-{act}");
                let Some(e) = trailing(tape, b, place, act, !listed) else {
                    out.say(&format!("{name} no order"));
                    continue;
                };
                for (grid, off) in GRIDS {
                    let lot = exits(
                        tape,
                        &e,
                        Ground {
                            step: step.max(1),
                            x: 8,
                        },
                        coin,
                        grid,
                        off,
                    );
                    out.lots.entry(name.clone()).or_default().push((range, lot));
                }
            }
        }
        for b in blows(tape, from, to, 4, quiet.1) {
            let t4 = tape.ms(b.i);
            let Some(range) = self.range(t4) else {
                continue;
            };
            let level = tape.px(b.j) * (1.0 - f64::from(b.sd) * 0.05);
            let (listed, still) = class(tape, t4, level, step, b.sd);
            if !listed && !still {
                continue;
            }
            let (ms, prints, usd, sweep, gap) = features(tape, b);
            let (end, reach) = path(tape, b);
            let mut line = format!(
                "{range}\t{coin}\t{}\t{t4}\t{}\t{ms}\t{prints}\t{usd}\t{sweep}\t{gap}\t{end}",
                b.sd,
                u8::from(!listed),
            );
            for when in reach {
                let _ = write!(line, "\t{when}");
            }
            for depth in DEPTHS {
                for flight in FLIGHTS {
                    let name = format!("L{depth}-{flight}");
                    out.say(&format!("{name} sent"));
                    match early(tape, b, depth, flight, step, !listed) {
                        Early::Refused => {
                            out.say(&format!("{name} refused"));
                            line.push_str("\t1\t0\t0\t0");
                        }
                        Early::Unfilled => line.push_str("\t0\t0\t0\t0"),
                        Early::Filled(e, flying) => {
                            let half = format!("{name}{}", if flying { "fly" } else { "end" });
                            out.say(&half);
                            let (mut sum, mut net) = (0.0, 0.0);
                            for (grid, off) in GRIDS {
                                let lot = exits(
                                    tape,
                                    &e,
                                    Ground {
                                        step: step.max(1),
                                        x: 8,
                                    },
                                    coin,
                                    grid,
                                    off,
                                );
                                let d = dollars(&lot);
                                sum += d / 4.0;
                                net += d / lot.size.min(500.0) / 4.0;
                                out.lots.entry(name.clone()).or_default().push((range, lot));
                            }
                            let _ = write!(line, "\t2\t{}\t{sum}\t{net}", u8::from(flying));
                        }
                    }
                }
            }
            out.falls.push(line);
        }
        // the control: version 4's stored lots, their entries as they are, sold by the same model
        for (range, flight, l) in stored.iter().map(|s| (&s.0, s.1, &s.2)) {
            // the 5 % move this order answers, and the extreme known at the send
            let k = five.partition_point(|b| tape.ms(b.i) <= l.send);
            let blow = five
                .get(..k)
                .unwrap_or_default()
                .iter()
                .rev()
                .find(|b| b.sd == l.sd && l.send - tape.ms(b.i) <= 120_000);
            let (j, own) = match blow {
                Some(b) => (b.j, true),
                None => {
                    // the move was counted at another print here: the print one second before the send's last second
                    let a = tape.at(l.send - 1_000);
                    (a.saturating_sub(1), false)
                }
            };
            out.say(if own {
                "stored matched"
            } else {
                "stored unmatched"
            });
            let upto = tape.at(l.send + 1).saturating_sub(1);
            let ext = extreme(tape, j.min(upto), upto, l.sd);
            let s = (0.25 * (f64_from_i64(ext) / tape.px(j) - 1.0).abs()).clamp(0.003, 0.05);
            let p_in = l.p_in * E8;
            let sd = f64::from(l.sd);
            let size = (5.0 / (s + MAKER + TAKER)).min(500.0).min(matching(
                tape,
                l.fill,
                l.sd > 0,
                p_in,
                sd,
            ));
            if size < 5.0 {
                out.say("stored no cap");
                continue;
            }
            let mut first = tape.at(l.fill);
            while first + 1 < tape.t.len()
                && tape.ms(first) == l.fill
                && sd * (tape.px(first) - p_in) >= 0.0
            {
                first += 1;
            }
            let e = Entry {
                sd: l.sd,
                send: l.send,
                arrive: l.arrive,
                fill: l.fill,
                from: first,
                p_in,
                size,
                s,
                still: l.line,
                fee_in: MAKER,
            };
            let off = GRIDS.iter().find(|g| g.0 == l.grid).map_or(0, |g| g.1);
            let xs: &[i64] = if flight == 4 { &[4, 8] } else { &[8] };
            for &x in xs {
                let lot = exits(
                    tape,
                    &e,
                    Ground {
                        step: step.max(1),
                        x,
                    },
                    coin,
                    l.grid,
                    off,
                );
                out.lots
                    .entry(format!("V{flight}-{x}"))
                    .or_default()
                    .push((*range, lot));
            }
        }
    }
}

fn save(t: &Table, dir: &Path) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    let path = dir.join(t.file_name());
    std::fs::write(&path, zstd::encode_all(t.text().as_bytes(), 3)?)
        .with_context(|| path.display().to_string())
}

/// What a group of ranges gave in one cell: falls, orders, fills, flying ones, $ of the fills at the end and of the flying, the
/// worst lot's $.
#[derive(Default)]
struct Said {
    falls: u32,
    orders: u32,
    fills: u32,
    flying: u32,
    end_usd: f64,
    fly_usd: f64,
    worst: f64,
}

/// One cell of the grids: the falls cut by `feature` (thirds by the bounds of February - July's falls; `still` and `side` are
/// two classes), each class's order at its level of `levels` (0 = none), as lot tables for `alpha-rows` in OUT. Prints, for each
/// group of ranges, the fills, the flying ones, their $ and the worst lot.
fn pick(a: &[String]) -> Result<()> {
    let [out, falls, lots, flight, feature, levels] = a else {
        anyhow::bail!("usage: xent pick OUT FALLS LOTS F FEATURE L,L,L");
    };
    let levels: Vec<i64> = levels
        .split(',')
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    let text = std::fs::read_to_string(falls).context("falls")?;
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().context("no head")?.split('\t').collect();
    let col = |name: &str| {
        head.iter()
            .position(|h| *h == name)
            .with_context(|| format!("no column {name}"))
    };
    let binary = matches!(feature.as_str(), "still" | "side");
    let at = col(if feature == "side" { "sd" } else { feature })?;
    let (range_at, coin_at, sd_at, t_at) = (col("range")?, col("coin")?, col("sd")?, col("t4")?);
    let rows: Vec<Vec<&str>> = lines.map(|l| l.split('\t').collect()).collect();
    let cell = |row: &[&str], i: usize| row.get(i).copied().unwrap_or_default().to_owned();
    let value = |row: &[&str]| -> Result<f64> { Ok(cell(row, at).parse()?) };
    // the bounds of the thirds: February - July's falls alone
    let mut seen = Vec::new();
    for row in &rows {
        if cell(row, range_at) == "0" {
            seen.push(value(row)?);
        }
    }
    seen.sort_by(f64::total_cmp);
    let bound = |q: usize| {
        seen.get(seen.len().saturating_sub(1) * q / 3)
            .copied()
            .unwrap_or(0.0)
    };
    let (low, high) = (bound(1), bound(2));
    let class_of = |v: f64| -> usize {
        if binary {
            // still: 1 = a still long; side: 1 = short
            usize::from(if feature == "side" { v < 0.0 } else { v > 0.0 })
        } else {
            usize::from(v > low) + usize::from(v > high)
        }
    };
    let mut chosen: HashMap<(String, i8, i64), i64> = HashMap::new();
    let mut said: BTreeMap<&str, Said> = BTreeMap::new();
    for row in &rows {
        let class = class_of(value(row)?);
        let depth = levels.get(class).copied().context("a level a class")?;
        let group = match cell(row, range_at).as_str() {
            "0" => "feb-jul",
            "2" => "oct-18dec",
            _ => "other",
        };
        let g = said.entry(group).or_default();
        g.falls += 1;
        if depth == 0 {
            continue;
        }
        g.orders += 1;
        chosen.insert(
            (
                cell(row, coin_at),
                cell(row, sd_at).parse()?,
                cell(row, t_at).parse()?,
            ),
            depth,
        );
        let tag = format!("{depth}-{flight}");
        if cell(row, col(&format!("state{tag}"))?) == "2" {
            let usd: f64 = cell(row, col(&format!("usd{tag}"))?).parse()?;
            g.fills += 1;
            g.worst = g.worst.min(usd);
            if cell(row, col(&format!("fly{tag}"))?) == "1" {
                g.flying += 1;
                g.fly_usd += usd;
            } else {
                g.end_usd += usd;
            }
        }
    }
    println!("cuts\t{feature}\t{low}\t{high}");
    for (group, g) in said {
        println!(
            "cell\t{group}\tfalls {}\torders {}\tfills {}\tflying {}\tat-end$ {:.0}\tflying$ {:.0}\tworst$ {:.2}",
            g.falls, g.orders, g.fills, g.flying, g.end_usd, g.fly_usd, g.worst
        );
    }
    let mut out_tables: BTreeMap<String, Table> = BTreeMap::new();
    let mut used: Vec<i64> = levels.iter().copied().filter(|&l| l > 0).collect();
    used.sort_unstable();
    used.dedup();
    for depth in used {
        let dir = Path::new(lots).join(format!("L{depth}-{flight}"));
        for entry in std::fs::read_dir(&dir).with_context(|| dir.display().to_string())? {
            let mut t = Table::read(&entry?.path())?;
            t.lots
                .retain(|l| chosen.get(&(l.coin.clone(), l.sd, l.send)) == Some(&depth));
            match out_tables.get_mut(&t.ground) {
                Some(have) => have.lots.append(&mut t.lots),
                None => {
                    out_tables.insert(t.ground.clone(), t);
                }
            }
        }
    }
    for t in out_tables.values() {
        save(t, Path::new(out))?;
    }
    Ok(())
}

/// The worst lot of each directory of lot tables: $ of one order, the mean of its four grids.
fn worst(dirs: &[String]) -> Result<()> {
    for dir in dirs {
        let mut by: HashMap<(String, i8, i64), (f64, u32)> = HashMap::new();
        for entry in std::fs::read_dir(dir).with_context(|| dir.clone())? {
            for l in Table::read(&entry?.path())?.lots {
                let e = by.entry((l.coin.clone(), l.sd, l.send)).or_default();
                e.0 += dollars(&l);
                e.1 += 1;
            }
        }
        let low = by
            .values()
            .map(|&(usd, n)| usd / f64::from(n.max(1)))
            .fold(0.0, f64::min);
        println!("worst\t{dir}\t{low:.2}");
    }
    Ok(())
}

fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if let [word, rest @ ..] = a.as_slice() {
        if word == "pick" {
            return pick(rest);
        }
        if word == "worst" {
            return worst(rest);
        }
    }
    let [out, threads, symbols, roots, tables @ ..] = a.as_slice() else {
        anyhow::bail!("usage: xent OUT THREADS SYMBOLS ROOTS TABLES...");
    };
    let out_dir = PathBuf::from(out);
    let threads: usize = threads.parse()?;
    let symbols = std::fs::read_to_string(symbols).context("symbols")?;
    let mut coins: Vec<&str> = symbols
        .split([',', '\n', ' '])
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "LYNUSDT")
        .collect();
    coins.sort_unstable();
    coins.dedup();
    // the ranges and version 4's stored lots
    let mut grounds: Vec<(String, i64, usize)> = Vec::new();
    let mut stored: HashMap<String, Vec<Stored>> = HashMap::new();
    for path in tables {
        let t = Table::read(Path::new(path))?;
        let at = match grounds.iter().position(|g| g.0 == t.ground) {
            Some(i) => i,
            None => {
                grounds.push((t.ground.clone(), t.first, t.days));
                grounds.len() - 1
            }
        };
        for l in t.lots.into_iter().filter(|l| l.stream == Stream::V4) {
            stored
                .entry(l.coin.clone())
                .or_default()
                .push((at, t.flight, l));
        }
    }
    let job = Job {
        roots: roots.split(',').map(PathBuf::from).collect(),
        ranges: grounds
            .iter()
            .map(|g| (g.1, i64::try_from(g.2).unwrap_or(0)))
            .collect(),
        stored: &stored,
    };
    let (next, all) = (AtomicUsize::new(0), Mutex::new(Vec::<(usize, Out)>::new()));
    std::thread::scope(|scope| {
        for _ in 0..threads.max(1) {
            scope.spawn(|| loop {
                let n = next.fetch_add(1, Ordering::Relaxed);
                let Some(coin) = coins.get(n) else { break };
                let mut out = Out::default();
                job.coin(coin, &mut out);
                if n % 50 == 0 {
                    eprintln!("coin {n} of {}", coins.len());
                }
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
    anyhow::ensure!(parts.len() == coins.len(), "a coin is missing");
    let mut sum = Out::default();
    for (_, p) in parts {
        for (k, v) in p.said {
            *sum.said.entry(k).or_default() += v;
        }
        for (k, v) in p.lots {
            sum.lots.entry(k).or_default().extend(v);
        }
        sum.falls.extend(p.falls);
    }
    for (k, v) in &sum.said {
        println!("count\t{k}\t{v}");
    }
    std::fs::create_dir_all(&out_dir)?;
    let mut falls =
        String::from("range\tcoin\tsd\tt4\tstill\tms\tprints\tusd\tsweep\tgap\tend_pct");
    for depth in DEPTHS {
        let _ = write!(falls, "\treach{depth}");
    }
    for depth in DEPTHS {
        for flight in FLIGHTS {
            for c in ["state", "fly", "usd", "net"] {
                let _ = write!(falls, "\t{c}{depth}-{flight}");
            }
        }
    }
    for line in &sum.falls {
        falls.push('\n');
        falls.push_str(line);
    }
    falls.push('\n');
    // the range column is the index into the grounds, named here
    let names: Vec<String> = grounds.iter().map(|g| g.0.clone()).collect();
    std::fs::write(out_dir.join("falls.tsv"), falls)?;
    std::fs::write(out_dir.join("grounds.tsv"), names.join("\n"))?;
    for (name, lots) in sum.lots {
        let flight = if name.starts_with("V8") { 8 } else { 4 };
        for (at, g) in grounds.iter().enumerate() {
            let t = Table {
                ground: g.0.clone(),
                first: g.1,
                days: g.2,
                flight,
                lots: lots
                    .iter()
                    .filter(|l| l.0 == at)
                    .map(|l| l.1.clone())
                    .collect(),
                books: true,
            };
            println!("lots\t{name}\t{}\t{}", g.0, t.lots.len());
            save(&t, &out_dir.join(&name))?;
        }
    }
    Ok(())
}
