//! The marks of the registered protocol `touch-prereg.md` § 2 (PS-1474) as a table of named functions. A mark sees [`At`]: the prints of the
//! lot's coin up to the moment of the look (the slices end there), the book before it, and numbers of other tapes, of the liquidation feed and
//! of the day before the blow. Nothing later can be read (gate (d)).

use super::super::{Book, BANDS_PCT};
use crate::wickentry::macd::{bar_of, each_bar, MacdState, WARM_MULT};
use crate::wickwalk::num::f64_from_i64;

/// The MACD of the marks: the periods (bars) and the bar, ms (the runs' `mf=12;ms=104;mg=42;mw=250`).
pub const FAST: u32 = 12;
pub const SLOW: u32 = 104;
pub const SIG: u32 = 42;
pub const BAR_MS: i64 = 250;
/// The band of the depth mark F5, %.
const DEPTH_PCT: f64 = 1.0;
pub const HOUR: i64 = 3_600_000;
/// The «last hour» ends this long before the blow.
pub const BEFORE_BLOW_MS: i64 = 1000;
const BURST_MS: i64 = 250;
const MINUTE: i64 = 60_000;

/// What is known of a lot at one look (the touch, or the second after it).
pub struct At<'a> {
    /// +1 a long lot (the dip is a fall), -1 a short one
    pub sd: f64,
    pub p_in: f64,
    pub t_in: i64,
    /// the start of the blow that filled us (B: the engine's `t_blow_ms`; A: the fill)
    pub blow_ms: i64,
    /// the level of the touch, %
    pub level: f64,
    /// the touch print
    pub touch_ms: i64,
    /// the moment of the look: the touch, or one second after it
    pub now: i64,
    /// time, price, notional $ and «the buyer was the maker» of the prints up to the look (at the first look: up to and including the touch
    /// print)
    pub t: &'a [i64],
    pub p: &'a [f64],
    pub usd: &'a [f64],
    pub bm: &'a [bool],
    /// the offset of the MACD bars of the lot's grid, ms
    pub macd_off: i64,
    /// the book before the millisecond of the look (`None` = unknown)
    pub pre: Option<&'a Book>,
    /// F8: the blow that filled us, %
    pub blow_pct: Option<f64>,
    /// F11: the median move of the other coins of the day's list over the last 60 s, % (signed)
    pub others_move: Option<f64>,
    /// F13: $ of the liquidations of the blow's side received in the last 60 s
    pub liq_usd: Option<f64>,
    /// F16: the lowest (long) / highest (short) price of the 24 h that end with the «last hour»
    pub day_extreme: Option<f64>,
}

impl At<'_> {
    fn last_p(&self) -> Option<f64> {
        self.p.last().copied()
    }

    /// The first print at or after `t`.
    fn from(&self, t: i64) -> usize {
        self.t.partition_point(|&v| v < t)
    }

    /// $ of the takers against us (a seller against a long, a buyer against a short) of the prints from index `i` on.
    fn against_usd(&self, i: usize) -> f64 {
        let long = self.sd > 0.0;
        self.usd
            .iter()
            .zip(self.bm)
            .skip(i)
            .filter(|(_, &bm)| bm == long)
            .fold(0.0, |s, (u, _)| s + u)
    }

    /// $ against us a second over the last `ms`.
    fn flow_rate(&self, ms: i64) -> f64 {
        self.against_usd(self.from(self.now - ms)) * 1000.0 / f64_from_i64(ms)
    }

    /// The span of the «last hour»: `[end - 1 h, end)`.
    fn hour_span(&self) -> (usize, usize) {
        let end = self.blow_ms - BEFORE_BLOW_MS;
        (self.from(end - HOUR), self.from(end))
    }

    /// $ of the last hour before the blow.
    fn hour_usd(&self) -> Option<f64> {
        let (a, b) = self.hour_span();
        let v = self.usd.get(a..b.max(a))?.iter().fold(0.0, |s, u| s + u);
        (v > 0.0).then_some(v)
    }

    /// The move of the price against us from `from` to `to`, % of `from`.
    fn against(&self, from: f64, to: f64) -> f64 {
        -self.sd * (to - from) / from * 100.0
    }
}

/// The $ of one side within `pct` % of its best price: the money between two bands is spread evenly over them (as the pricing takes it).
pub fn depth_within(depth: &[f64; 14], pct: f64) -> f64 {
    let (mut near, mut below) = (0.0, 0.0);
    for (&d, far) in depth.iter().zip(BANDS_PCT) {
        if pct <= far {
            let part = if far > near {
                ((pct - near) / (far - near)).max(0.0)
            } else {
                0.0
            };
            return below + (d - below) * part;
        }
        near = far;
        below = d;
    }
    below
}

/// F1: seconds from the fill to the touch.
fn time_to_touch(a: &At<'_>) -> Option<f64> {
    Some(f64_from_i64(a.touch_ms - a.t_in) / 1000.0)
}

/// F2: the best price for us between the fill and the look, % of the entry (0 = it never went our way).
fn best_bounce(a: &At<'_>) -> Option<f64> {
    let best =
        a.p.get(a.from(a.t_in)..)?
            .iter()
            .map(|&p| a.sd * (p - a.p_in) / a.p_in * 100.0)
            .fold(0.0, f64::max);
    Some(best)
}

/// F3: the move against us in the last 250 ms, %: from the last print 250 ms or more before the look to the last print.
fn burst(a: &At<'_>) -> Option<f64> {
    let i =
        a.t.partition_point(|&v| v <= a.now - BURST_MS)
            .checked_sub(1)?;
    Some(a.against(*a.p.get(i)?, a.last_p()?))
}

/// F4: taker $ against us from the fill to the look, over the coin's $ a minute of the last hour.
fn resistance(a: &At<'_>) -> Option<f64> {
    let a_minute = a.hour_usd()? / 60.0;
    Some(a.against_usd(a.from(a.t_in)) / a_minute)
}

/// The resting $ of our side within 1 % beyond the last price.
fn resting_beyond(a: &At<'_>) -> Option<f64> {
    let book = a.pre?;
    let p = a.last_p()?;
    // our side of the book: the bids under a long, the asks over a short; distances are from its best price, %
    let (best, depth) = if a.sd > 0.0 {
        (book.bid, &book.b)
    } else {
        (book.ask, &book.a)
    };
    let from_best = |price: f64| (a.sd * (best - price) / best * 100.0).max(0.0);
    let near = from_best(p);
    let far = from_best(p * (1.0 - a.sd * DEPTH_PCT / 100.0));
    Some(depth_within(depth, far) - depth_within(depth, near))
}

/// F5 over a window: the seconds of the selling of the last `ms` that the resting $ beyond the price would hold.
fn wall(a: &At<'_>, ms: i64) -> Option<f64> {
    let resting = resting_beyond(a)?;
    let rate = a.flow_rate(ms);
    (rate > 0.0).then(|| resting / rate)
}

fn wall_1s(a: &At<'_>) -> Option<f64> {
    wall(a, 1000)
}

fn wall_250ms(a: &At<'_>) -> Option<f64> {
    wall(a, 250)
}

fn wall_5s(a: &At<'_>) -> Option<f64> {
    wall(a, 5000)
}

/// F7: the spread before the look, % of the mid.
fn spread(a: &At<'_>) -> Option<f64> {
    let book = a.pre?;
    let mid = (book.bid + book.ask) / 2.0;
    (mid > 0.0).then(|| (book.ask - book.bid) / mid * 100.0)
}

/// F8: the size of the blow that filled us, %.
fn blow_size(a: &At<'_>) -> Option<f64> {
    a.blow_pct
}

/// The histogram of the last closed MACD bar minus that of the bar before it, over the bars the prints given close. The warm-up starts
/// `WARM_MULT` periods before the fill's bar, as the engine's series does.
pub fn hist_change(t: &[i64], p: &[f64], t_in: i64, off: i64) -> Option<f64> {
    let warm = WARM_MULT * i64::from(SLOW.max(SIG));
    let start = (bar_of(t_in, off, BAR_MS) - warm) * BAR_MS + off;
    let k0 = t.partition_point(|&v| v < start);
    let mut state = MacdState::new(FAST, SLOW, SIG);
    let (mut last, mut before, mut bars) = (0.0, 0.0, 0_usize);
    each_bar(
        t,
        p,
        off,
        BAR_MS,
        k0,
        t.len().saturating_sub(1),
        |_, close, _, _| {
            before = last;
            last = state.push(close);
            bars += 1;
            false
        },
    );
    (bars >= 2).then_some(last - before)
}

/// F9: that change in our favour, over the price at the look, bps.
fn macd_turn(a: &At<'_>) -> Option<f64> {
    Some(a.sd * hist_change(a.t, a.p, a.t_in, a.macd_off)? / a.last_p()? * 1e4)
}

/// F11: the median move of the other coins of the day's list against us, %.
fn others_against(a: &At<'_>) -> Option<f64> {
    Some(-a.sd * a.others_move?)
}

/// F12: $ traded in the last hour before the blow.
fn hour_volume(a: &At<'_>) -> Option<f64> {
    a.hour_usd()
}

/// F13: liquidations of the blow's side received in the last 60 s, over the hour's volume.
fn liquidations(a: &At<'_>) -> Option<f64> {
    Some(a.liq_usd? / a.hour_usd()?)
}

/// F14 over a window: the $ against us of the last `ms` over the same length of the last 2 s.
fn drying(a: &At<'_>, ms: i64) -> Option<f64> {
    let whole = a.flow_rate(2000);
    (whole > 0.0).then(|| a.flow_rate(ms) / whole)
}

fn drying_250ms(a: &At<'_>) -> Option<f64> {
    drying(a, 250)
}

fn drying_100ms(a: &At<'_>) -> Option<f64> {
    drying(a, 100)
}

fn drying_500ms(a: &At<'_>) -> Option<f64> {
    drying(a, 500)
}

/// F15: the level of the touch in the coin's own mean minute range (high over low, %) of the last hour before the blow; a minute without a
/// print is left out.
fn level_in_ranges(a: &At<'_>) -> Option<f64> {
    let (from, to) = a.hour_span();
    let start = a.blow_ms - BEFORE_BLOW_MS - HOUR;
    let (mut sum, mut minutes) = (0.0, 0.0);
    let mut held: Option<(i64, f64, f64)> = None;
    let mut close = |m: Option<(i64, f64, f64)>| {
        if let Some((_, lo, hi)) = m {
            sum += (hi - lo) / lo * 100.0;
            minutes += 1.0;
        }
    };
    for (&t, &p) in a.t.iter().zip(a.p).take(to).skip(from) {
        let minute = (t - start).div_euclid(MINUTE);
        held = match held {
            Some((m, lo, hi)) if m == minute => Some((m, lo.min(p), hi.max(p))),
            other => {
                close(other);
                Some((minute, p, p))
            }
        };
    }
    close(held);
    (sum > 0.0).then(|| a.level / (sum / minutes))
}

/// F16: 1 when the price is beyond the extreme of the 24 h before the blow (below the lowest under a long), else 0.
fn beyond_day(a: &At<'_>) -> Option<f64> {
    let beyond = a.sd * (a.day_extreme? - a.last_p()?) > 0.0;
    Some(if beyond { 1.0 } else { 0.0 })
}

/// What the protocol expects of a dip, written before the count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dip {
    /// a dip has more of the mark
    More,
    /// a dip has less of it
    Less,
    /// two-sided: D is read as «above the median minus below»
    Either,
}

impl Dip {
    pub fn sign(self) -> f64 {
        match self {
            Dip::More | Dip::Either => 1.0,
            Dip::Less => -1.0,
        }
    }
}

/// How the protocol reads a row of the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// read by its own band (MAIN 1, MAIN 2); inside the family of the largest |D|
    Main,
    /// one of the other twelve of the map
    Map,
    /// another window of a mark: printed beside, outside the family
    Beside,
}

pub struct Mark {
    pub id: &'static str,
    pub name: &'static str,
    pub dip: Dip,
    pub kind: Kind,
    pub value: fn(&At<'_>) -> Option<f64>,
}

const fn mark(
    id: &'static str,
    name: &'static str,
    dip: Dip,
    kind: Kind,
    value: fn(&At<'_>) -> Option<f64>,
) -> Mark {
    Mark {
        id,
        name,
        dip,
        kind,
        value,
    }
}

pub const N_MARKS: usize = 18;

pub const MARKS: [Mark; N_MARKS] = [
    mark(
        "F1",
        "time_to_touch_s",
        Dip::Either,
        Kind::Map,
        time_to_touch,
    ),
    mark("F2", "best_bounce_pct", Dip::More, Kind::Map, best_bounce),
    mark("F3", "burst_250ms_pct", Dip::Either, Kind::Map, burst),
    mark("F4", "flow_over_minute", Dip::More, Kind::Map, resistance),
    mark("F5", "wall_seconds_1s", Dip::More, Kind::Main, wall_1s),
    mark("F7", "spread_pct", Dip::Less, Kind::Map, spread),
    mark("F8", "blow_size_pct", Dip::More, Kind::Map, blow_size),
    mark("F9", "macd_hist_turn_bps", Dip::More, Kind::Map, macd_turn),
    mark(
        "F11",
        "others_median_against_pct",
        Dip::Less,
        Kind::Map,
        others_against,
    ),
    mark("F12", "hour_usd", Dip::Either, Kind::Map, hour_volume),
    mark("F13", "liq_over_hour", Dip::More, Kind::Map, liquidations),
    mark("F14", "drying_250ms", Dip::Less, Kind::Main, drying_250ms),
    mark(
        "F15",
        "level_in_minute_ranges",
        Dip::Less,
        Kind::Map,
        level_in_ranges,
    ),
    mark(
        "F16",
        "beyond_day_extreme",
        Dip::Less,
        Kind::Map,
        beyond_day,
    ),
    mark(
        "F5_250ms",
        "wall_seconds_250ms",
        Dip::More,
        Kind::Beside,
        wall_250ms,
    ),
    mark("F5_5s", "wall_seconds_5s", Dip::More, Kind::Beside, wall_5s),
    mark(
        "F14_100ms",
        "drying_100ms",
        Dip::Less,
        Kind::Beside,
        drying_100ms,
    ),
    mark(
        "F14_500ms",
        "drying_500ms",
        Dip::Less,
        Kind::Beside,
        drying_500ms,
    ),
];

/// The place of a mark in the table.
pub fn place(id: &str) -> Option<usize> {
    MARKS.iter().position(|m| m.id == id)
}

/// Every mark of the table at one look.
pub fn all(a: &At<'_>) -> [Option<f64>; N_MARKS] {
    let mut out = [None; N_MARKS];
    for (slot, m) in out.iter_mut().zip(&MARKS) {
        *slot = (m.value)(a).filter(|v| v.is_finite());
    }
    out
}

/// The median (the mean of the two middle values of an even count), `None` of nothing.
pub fn median(v: &mut [f64]) -> Option<f64> {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    let hi = *v.get(n / 2)?;
    if n % 2 == 1 {
        Some(hi)
    } else {
        Some((*v.get(n / 2 - 1)? + hi) / 2.0)
    }
}
