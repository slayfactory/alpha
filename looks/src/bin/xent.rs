//! TK-1129 `kb/task/TK-1129/exchange-queue.md`, H-650 and H-649: two entries that do not stand in the exchange's line, as
//! lot tables for `alpha-rows`, with version 4's own lots sold by the same exit model as the control. Owner: «Аааа нихуя себе
//! прогрессивно. Делаем. Поищи еще прогрессивные механик вот такого рода взлома».
//!
//! `xent OUT THREADS SYMBOLS ROOTS TABLES...` - ROOTS = tick stores, comma separated, the first that holds a day is read;
//! TABLES = version 4's stored lot tables of 4 and 8 ms. One pass over the tape, 1.02 - 29.12.2026, no engine pass.
//!
//! The exit model (one for every arm): colour exit on 0.25-s bars of four grids, the stop at a quarter of the stick with the
//! limit at the level for 100 ms, a third taken at 2.5 % on list lots; a market order takes the exit side's next prints for its
//! $ (no book). No book shrink of the size (spec 8.3) in any arm.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use alpha::breakout::xgrid::xcols::{date_of_day, read_day_file, Day};
use alpha::wickentry::blowlist::grid_step;
use alpha::wickentry::macd::{bar_end, bar_of, MacdState};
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
        self.t.extend_from_slice(&d.t[from..to]);
        self.p.extend_from_slice(&d.p[from..to]);
        self.v.extend_from_slice(&d.v[from..to]);
        self.bm.extend_from_slice(&d.bm[from..to]);
    }

    /// The first print at or after `ms`.
    fn at(&self, ms: i64) -> usize {
        self.t.partition_point(|&x| x < ms)
    }

    fn px(&self, i: usize) -> f64 {
        self.p[i] as f64
    }

    /// A market order of `usd` from print `from`: the next prints whose taker took our side (`sold` = the taker sold) until the
    /// $ are there, one second at most. (ms of the first, mean price, $ got.) Without such a print in a minute: the last print.
    fn market(&self, from: usize, sold: bool, usd: f64) -> (i64, f64, f64, usize) {
        let mut i = from;
        let (mut got, mut coins, mut first) = (0.0, 0.0, None);
        while i < self.t.len() {
            if self.bm[i] == sold {
                let (t0, _) = *first.get_or_insert((self.t[i], i));
                if self.t[i] >= t0 + 1_000 {
                    break;
                }
                let take = self.v[i].min(usd - got);
                got += take;
                coins += take / self.px(i);
                if got >= usd - 1e-9 {
                    break;
                }
            }
            if first.is_none() && self.t[i] > self.t[from.min(self.t.len() - 1)] + 60_000 {
                break;
            }
            i += 1;
        }
        match first {
            Some((t, at)) if coins > 0.0 => (t, got / coins, got, at),
            _ => {
                let last = from.min(self.t.len() - 1);
                (self.t[last], self.px(last), 0.0, last)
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
    let mut b = bar_of(tape.t[k.min(tape.t.len() - 1)], off, BAR);
    let fill_bar = bar_of(fill, off, BAR);
    let mut close = tape.px(k.min(tape.t.len() - 1));
    let mut macd = MacdState::new(12, 104, 42);
    let (mut prev, mut crossed) = (0.0, false);
    while bar_end(b, off, BAR) <= end {
        let be = bar_end(b, off, BAR);
        while i < tape.t.len() && tape.t[i] < be {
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
    let step = g.step as f64;
    // a long sells into takers who sell
    let sold = e.sd > 0;
    let decide = colour(tape, e.fill, sd, off);
    let mut stop = None;
    let mut i = e.from;
    while i < tape.t.len() && tape.t[i] <= decide {
        if sd * (tape.px(i) - level) <= level * 1e-12 {
            stop = Some(tape.t[i]);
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
                while j < tape.t.len() && tape.t[j] < fired + g.x + 100 && got < coins {
                    if tape.bm[j] != sold && sd * (tape.px(j) - level) >= step - 1e-6 {
                        got += tape.v[j] / (tape.px(j) / E8);
                        last = tape.t[j];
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
        while j < tape.t.len() && tape.t[j] < limit.t && left > 0.0 {
            if tape.bm[j] != sold && sd * (tape.px(j) - price) >= step - 1e-6 {
                let c = tape.v[j] / (tape.px(j) / E8);
                let c = c.min(left);
                left -= c;
                quals.push((tape.t[j], c));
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
        let t = tape.t[i];
        while j < tape.t.len() && tape.t[j] <= t - 1_000 {
            j += 1;
        }
        let Some(r) = j.checked_sub(1) else { continue };
        let (p, rp) = (tape.p[i], tape.p[r]);
        for (side, sd, hit) in [
            (0, 1_i8, p * 100 <= rp * (100 - pct)),
            (1, -1_i8, p * 100 >= rp * (100 + pct)),
        ] {
            if hit && last[side].is_none_or(|x| t - x > QUIET_MS) {
                last[side] = Some(t);
                out.push(Blow { sd, i, j: r });
            }
        }
    }
    out
}

/// The furthest price of the prints `a..=b` against the side.
fn extreme(tape: &Tape, a: usize, b: usize, sd: i8) -> i64 {
    let span = &tape.p[a..=b.max(a).min(tape.p.len() - 1)];
    let x = if sd > 0 {
        span.iter().min()
    } else {
        span.iter().max()
    };
    x.copied().unwrap_or(tape.p[a])
}

/// (listed, still): the list by the day's price step, the still line by the 240 complete minutes before the stick's minute.
fn class(tape: &Tape, t: i64, price: f64, step: i64, sd: i8) -> (bool, bool) {
    let listed = step > 0 && (step as f64) / price < 0.000_1;
    if listed || sd < 0 {
        return (listed, false);
    }
    let minute = t.div_euclid(60_000) * 60_000;
    let (a, b) = (tape.at(minute - 240 * 60_000), tape.at(minute));
    let (mut lo, mut hi) = (i64::MAX, i64::MIN);
    for k in a..b {
        // the last print of its minute
        if k + 1 >= b || tape.t[k + 1].div_euclid(60_000) != tape.t[k].div_euclid(60_000) {
            lo = lo.min(tape.p[k]);
            hi = hi.max(tape.p[k]);
        }
    }
    let still = lo <= hi && (hi - lo) * 10 < lo;
    (listed, still)
}

/// The $ of the takers who meet us at our price or past it within a second of the fill.
fn matching(tape: &Tape, fill: i64, sold: bool, our: f64, sd: f64) -> f64 {
    let (a, b) = (tape.at(fill), tape.at(fill + 1_000));
    (a..b)
        .filter(|&k| tape.bm[k] == sold && sd * (tape.px(k) - our) <= 0.0)
        .map(|k| tape.v[k])
        .sum()
}

/// H-650: the exchange's trailing order, alive `place` ms after the 5 % print, that buys at market `act` ms after its trigger.
fn trailing(tape: &Tape, b: Blow, place: i64, act: i64, still: bool) -> Option<Entry> {
    let sd = f64::from(b.sd);
    let (t5, rp) = (tape.t[b.i], tape.p[b.j]);
    let level = rp as f64 * (1.0 - sd * 0.05);
    let alive = t5 + place;
    let mut k = tape.at(alive + 1);
    let mut ext: Option<i64> = None;
    let fired = loop {
        if k >= tape.t.len() || tape.t[k] > alive + ORDER_MS {
            return None;
        }
        let p = tape.p[k];
        match ext {
            None => {
                if sd * (p as f64 - level) <= 0.0 {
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
        tape.at(tape.t[fired] + act)
    };
    if from >= tape.t.len() {
        return None;
    }
    let stick = |upto: usize| (extreme(tape, b.j, upto, b.sd) as f64 / rp as f64 - 1.0).abs();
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

/// H-649: a post-only limit at the 5 % level, sent at the 4 % print, in the book `flight` ms later, standing one second.
enum Early {
    Filled(Box<Entry>, bool),
    Refused,
    Unfilled,
}

fn early(tape: &Tape, b: Blow, flight: i64, step: i64, still: bool) -> Early {
    let sd = f64::from(b.sd);
    let (t4, rp) = (tape.t[b.i], tape.p[b.j]);
    let raw = rp as f64 * (1.0 - sd * 0.05);
    let st = step.max(1) as f64;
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
    while k < tape.t.len() && tape.t[k] <= arrive + ORDER_MS {
        let ms = tape.t[k];
        let mut end = k;
        let (mut beyond, mut met) = (None, false);
        while end < tape.t.len() && tape.t[end] == ms {
            if beyond.is_none() && sd * (tape.px(end) - level) < 0.0 {
                beyond = Some(end);
            }
            met |= tape.bm[end] == sold && sd * (tape.px(end) - level) <= 0.0;
            end += 1;
        }
        if let (Some(x), true) = (beyond, met) {
            let stick = (extreme(tape, b.j, x, b.sd) as f64 / rp as f64 - 1.0).abs();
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
            while m < tape.t.len() && tape.t[m] <= ms + 60_000 {
                let p = tape.p[m];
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
            let flying = sd * (level - last as f64) > 0.01 * last as f64;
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

#[derive(Default)]
struct Out {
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
            let t5 = tape.t[b.i];
            let Some(range) = self.range(t5) else {
                continue;
            };
            let level = tape.p[b.j] as f64 * (1.0 - f64::from(b.sd) * 0.05);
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
            let t4 = tape.t[b.i];
            let Some(range) = self.range(t4) else {
                continue;
            };
            let level = tape.p[b.j] as f64 * (1.0 - f64::from(b.sd) * 0.05);
            let (listed, still) = class(tape, t4, level, step, b.sd);
            if !listed && !still {
                continue;
            }
            for flight in [4, 11] {
                let name = format!("B{flight}");
                out.say(&format!("{name} sent"));
                match early(tape, b, flight, step, !listed) {
                    Early::Refused => out.say(&format!("{name} refused")),
                    Early::Unfilled => {}
                    Early::Filled(e, flying) => {
                        let half = format!("{name}{}", if flying { "fly" } else { "end" });
                        out.say(&half);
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
                            out.lots
                                .entry(half.clone())
                                .or_default()
                                .push((range, lot.clone()));
                            out.lots.entry(name.clone()).or_default().push((range, lot));
                        }
                    }
                }
            }
        }
        // the control: version 4's stored lots, their entries as they are, sold by the same model
        for (range, flight, l) in stored.iter().map(|s| (&s.0, s.1, &s.2)) {
            // the 5 % move this order answers, and the extreme known at the send
            let k = five.partition_point(|b| tape.t[b.i] <= l.send);
            let blow = five[..k]
                .iter()
                .rev()
                .find(|b| b.sd == l.sd && l.send - tape.t[b.i] <= 120_000);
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
            let s = (0.25 * (ext as f64 / tape.p[j] as f64 - 1.0).abs()).clamp(0.003, 0.05);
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
                && tape.t[first] == l.fill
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

fn main() -> Result<()> {
    let a: Vec<String> = std::env::args().skip(1).collect();
    anyhow::ensure!(
        a.len() > 4,
        "usage: xent OUT THREADS SYMBOLS ROOTS TABLES..."
    );
    let out_dir = PathBuf::from(&a[0]);
    let threads: usize = a[1].parse()?;
    let symbols = std::fs::read_to_string(&a[2]).context("symbols")?;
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
    for path in &a[4..] {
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
        roots: a[3].split(',').map(PathBuf::from).collect(),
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
    }
    for (k, v) in &sum.said {
        println!("count\t{k}\t{v}");
    }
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
