//! Which rows of the mark are read (every row of 1 % and every quiet second; the conditions on the rows are the critic's) and what is kept of each.

use super::super::rows::Mark;
use super::super::{DAY_MS, FIRST_DAY, LAST_DAY};
use super::day::{side, Day};
use std::collections::BTreeMap;

/// The blocks of 3 days (from 1 October, 1-based) of the open half; the rest are the closed one.
const OPEN_BLOCKS: [i64; 14] = [1, 2, 3, 5, 6, 8, 10, 11, 12, 17, 21, 23, 26, 27];
const GAP_MS: i64 = 1_500;
const OFF: f64 = 0.15;
const CAP: f64 = 3.0;
/// the 30 min before a delisting
pub const CLOSING_MS: i64 = 1_800_000;

/// Offsets from the stamp at which the first print of each side is kept: the ways in, then the ways out.
pub const FIRST_AT: [i64; 12] = [
    250, 300, 350, 400, 500, 750, 1_000, 2_000, 5_000, 10_000, 30_000, 60_000,
];
/// Offsets at which the mean price of 500 $ is kept; 254 and 10 004 are the critic's own 500 $ way in and out of the open half.
pub const BIG_AT: [i64; 15] = [
    250, 254, 300, 350, 400, 500, 750, 1_000, 2_000, 5_000, 5_004, 10_000, 10_004, 30_000, 60_000,
];
/// The sizes beside 500 $, at + 250 ms and + 10 000 ms.
pub const SIZES: [f64; 2] = [1_000.0, 2_000.0];

pub fn block(day: i64) -> i64 {
    (day - FIRST_DAY).div_euclid(3) + 1
}

pub fn is_open(day: i64) -> bool {
    OPEN_BLOCKS.contains(&block(day))
}

pub fn in_days(day: i64) -> bool {
    (FIRST_DAY..=LAST_DAY).contains(&day)
}

/// One row of the store as the rule reads it.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    /// the printed move from the row before, %
    pub moved: f64,
    /// mark / index moved apart, rows too far apart: no row of the study
    pub reset: bool,
    pub gap: bool,
    /// the debt of the mark to the index, clamped: rows of 0.3 % of debt are read beside the moved ones
    pub debt: f64,
    pub cap: bool,
}

pub fn steps(v: &[Mark]) -> Vec<Step> {
    let mut out = Vec::with_capacity(v.len());
    if !v.is_empty() {
        out.push(Step {
            moved: f64::NAN,
            reset: true,
            gap: false,
            debt: 0.0,
            cap: false,
        });
    }
    let mut ratio = 0.0;
    for w in v.windows(2) {
        let [p, x] = [w[0], w[1]];
        let moved = (x.mark / p.mark - 1.0) * 100.0;
        let cap = (moved.abs() - CAP).abs() < 0.005;
        let gap = x.t - p.t > GAP_MS;
        let reset = gap || (x.mark / x.index - 1.0).abs() > OFF && !cap;
        if reset || !cap {
            ratio = x.mark / x.index;
        }
        let debt = (x.index * ratio / x.mark - 1.0) * 100.0;
        out.push(Step {
            moved,
            reset,
            gap,
            debt: debt.clamp(-CAP, CAP),
            cap,
        });
    }
    out
}

/// A blow of the list: from and the end of its stick (told beside the lots, never a condition).
#[derive(Clone, Copy, Debug)]
pub struct Blow {
    pub t0: i64,
    pub te: i64,
}

/// A row under this is a quiet second.
pub const QUIET: f64 = 0.05;

/// The rows of the coin to read, by day: every row of 1 % and more (the rules') and every quiet second (their zero). A quiet second is
/// taken wherever it stands: one chosen by what came after it would be hindsight.
pub fn wanted(
    v: &[Mark],
    steps: &[Step],
    closing_from: i64,
    days: &dyn Fn(i64) -> bool,
) -> BTreeMap<i64, Vec<usize>> {
    let mut want: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
    for (j, (m, a)) in v.iter().zip(steps).enumerate().skip(1) {
        let d = m.t.div_euclid(DAY_MS);
        if !days(d) || a.reset || m.t >= closing_from {
            continue;
        }
        let size = a.moved.abs();
        if !(QUIET..1.0).contains(&size) {
            want.entry(d).or_default().push(j);
        }
    }
    want
}

/// What is kept of one row. Prices are % of the last price printed before the stamp.
#[derive(Clone, Debug)]
pub struct Rec {
    pub coin: u32,
    pub s: i64,
    pub moved: f64,
    pub cap: bool,
    /// the last price before the stamp
    pub r: f64,
    /// the last print at + 200 ms
    pub push: f64,
    /// the last print 1 s and 250 ms before the stamp
    pub sp1: f64,
    pub sp250: f64,
    /// the price before the stamp against the one 10 s earlier, %
    pub mv10: f64,
    /// the index against the price, the sign turned
    pub idx: f64,
    /// $ of the last second
    pub usd1: f64,
    /// the price step of the day before (a price); of the day itself without one
    pub step: f64,
    /// no day before in the store
    pub own_step: bool,
    pub first: [[f64; 2]; FIRST_AT.len()],
    pub big: [[f64; 2]; BIG_AT.len()],
    /// ms until the 500 $ are there, at + 250 and at + 10 000
    pub ms: [[f64; 2]; 2],
    /// 1 000 and 2 000 $: [size][in / out][side]
    pub sized: [[[f64; 2]; 2]; 2],
    /// the lowest and the highest price of `[+ 250 ms, + 10 000 ms)`
    pub lo: f64,
    pub hi: f64,
    /// within the last half hour before the coin left
    pub closing: bool,
}

/// The way of a row: -1 for a fall, +1 else.
pub fn way(moved: f64) -> f64 {
    if moved < 0.0 {
        -1.0
    } else {
        1.0
    }
}

/// The record of the row of `s`, or `None` when nothing was printed in the second before it or the day is too young.
pub fn record(
    day: &Day,
    d: i64,
    coin: u32,
    mark: &Mark,
    a: Step,
    step: (f64, bool),
) -> Option<Rec> {
    let s = mark.t;
    let end = (d + 1) * DAY_MS;
    if day.at(s) == day.at(s - 1_000) || s < d * DAY_MS + 11_000 {
        return None;
    }
    let r = day.last(s - 1);
    if !r.is_finite() {
        return None;
    }
    let pc = |x: f64| (x / r - 1.0) * 100.0;
    let last = |h: i64| {
        if s + h >= end {
            f64::NAN
        } else {
            pc(day.last(s + h))
        }
    };
    let l1 = day.usd_between(s - 1_000, s);
    let mut first = [[f64::NAN; 2]; FIRST_AT.len()];
    for (out, &h) in first.iter_mut().zip(&FIRST_AT) {
        if s + h < end && (s + h + 60_000 < end || h < 60_000) {
            *out = [pc(day.first(s + h, true)), pc(day.first(s + h, false))];
        }
    }
    let mean = |h: i64, buy: bool, usd: f64| {
        (s + h + 10_000 < end)
            .then(|| day.vwap(s + h, buy, usd))
            .flatten()
            .map_or((f64::NAN, f64::NAN), |(p, ms)| (pc(p), super::super::f(ms)))
    };
    let mut big = [[f64::NAN; 2]; BIG_AT.len()];
    for (out, &h) in big.iter_mut().zip(&BIG_AT) {
        *out = [mean(h, true, 500.0).0, mean(h, false, 500.0).0];
    }
    let ms = [250, 10_000].map(|h| [mean(h, true, 500.0).1, mean(h, false, 500.0).1]);
    let sized =
        SIZES.map(|usd| [250, 10_000].map(|h| [mean(h, true, usd).0, mean(h, false, usd).0]));
    let (lo, hi) = day.range(s + 250, (s + 10_000).min(end));
    Some(Rec {
        coin,
        s,
        moved: a.moved,
        cap: a.cap,
        r,
        push: last(200),
        sp1: pc(day.last(s - 1_000)),
        sp250: pc(day.last(s - 250)),
        mv10: (r / day.last(s - 10_001) - 1.0) * 100.0,
        idx: -pc(mark.index / 1e8),
        usd1: l1[side(true)] + l1[side(false)],
        step: step.0,
        own_step: step.1,
        first,
        big,
        ms,
        sized,
        lo: pc(lo),
        hi: pc(hi),
        closing: false,
    })
}
