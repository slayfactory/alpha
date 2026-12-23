//! Which hours are asked of the vendor, what one hour read holds, and the hole test (PS-1513 as amended by PS-1516): a pure part.
//!
//! An hour is read only if it lies in what the engine reads around two neighbouring hourly candles that span 5 % or more: from 10 s + 2 h before a moving print to 300 s + 1 860 s after it, so for the pair
//! `(h - 1, h)` the hours `h - 4 ..= h + 1`. A file holds the prints the vendor RECEIVED in its hour, so the last moments of hour `h` sit in the file of `h + 1`: each run of read hours asks one file more.
//! A minute read is `holed` when it differs from Bybit's one-minute candle: the size is not equal to the unit, or the high or the low differ once the last close is taken into both; a file that is absent while the
//! candle has size makes its minutes `holed`.

use super::candles::{Candle, Candles, PAGE};
use crate::wickentry::book::hour::TradeRow;
use crate::wickwalk::num::f64_from_i64;
use std::collections::{BTreeSet, HashMap};

pub const SPAN: f64 = 0.05;
const BEFORE: i64 = 3;
const AFTER: i64 = 1;
/// Minutes before a blow that must be held against their candle.
pub const LEAD_MIN: i64 = 5;

fn wide(high: i64, low: i64) -> bool {
    low > 0 && f64_from_i64(high) / f64_from_i64(low) - 1.0 >= SPAN
}

/// Does candle `k`, alone or with the one before, span `SPAN` or more.
#[must_use]
pub fn spans(c: &Candles, k: i64) -> bool {
    let Some(now) = c.get(&k) else {
        return false;
    };
    let (top, bottom) = c.get(&(k - 1)).map_or((now.high, now.low), |p| {
        (now.high.max(p.high), now.low.min(p.low))
    });
    wide(top, bottom)
}

/// The hours of the pairs that span 5 % or more with an hour in a counted day (`counted(day)`).
#[must_use]
pub fn pair_hours(c: &Candles, counted: impl Fn(i64) -> bool) -> Vec<i64> {
    c.keys()
        .copied()
        .filter(|&h| {
            let from = if c.contains_key(&(h - 1)) { h - 1 } else { h };
            spans(c, h) && (counted(from.div_euclid(24)) || counted(h.div_euclid(24)))
        })
        .collect()
}

/// The hours to read, inside `[first, end)`: around every such pair.
#[must_use]
pub fn read_hours(
    c: &Candles,
    first: i64,
    end: i64,
    counted: impl Fn(i64) -> bool,
) -> BTreeSet<i64> {
    let mut out = BTreeSet::new();
    for h in pair_hours(c, counted) {
        let from = if c.contains_key(&(h - 1)) { h - 1 } else { h };
        out.extend((from - BEFORE..=h + AFTER).filter(|x| (first..end).contains(x)));
    }
    out
}

/// The first minutes of the one-minute requests: together they cover, for every pair hour `h`, the minutes from `LEAD_MIN` (and the close before) ahead of hour `h - 1` to the end of hour `h + 1`.
#[must_use]
pub fn minute_pages(pair_hours: &[i64]) -> Vec<i64> {
    let mut out: Vec<i64> = Vec::new();
    let mut covered = i64::MIN;
    for &h in pair_hours {
        let (from, to) = ((h - 1) * 60 - LEAD_MIN - 1, (h + 2) * 60);
        let mut at = from.max(covered);
        while at < to {
            // the page starts one minute early: its first candle gives the close before
            let start = if at == covered { at - 1 } else { at };
            out.push(start);
            covered = start + PAGE;
            at = covered;
        }
    }
    out
}

/// The runs of neighbouring hours, `(first, last)`.
#[must_use]
pub fn runs(hours: &BTreeSet<i64>) -> Vec<(i64, i64)> {
    let mut out: Vec<(i64, i64)> = Vec::new();
    for &h in hours {
        match out.last_mut() {
            Some(r) if r.1 + 1 == h => r.1 = h,
            _ => out.push((h, h)),
        }
    }
    out
}

/// What the prints of one minute add up to; size in the base coin x 1e8.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Minute {
    pub high: i64,
    pub low: i64,
    pub size: u128,
}

/// What the prints of one read hour add up to.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HourStat {
    /// fills of resting orders (the rows of the file)
    pub rows: u64,
    /// size in the base coin x 1e8, and turnover in USDT
    pub size: u128,
    pub usd: f64,
    /// by minute of the hour
    pub minutes: Vec<Option<Minute>>,
    /// joined prints: their count, the first one's price, how many at each price (all the price step needs)
    pub prints: u64,
    pub first_px: i64,
    pub at_price: HashMap<i64, u32>,
}

impl HourStat {
    /// The rows of one hour and their joined prices, in time order. A size of more than 8 decimals is taken as `None` (no minute can then be equal).
    #[must_use]
    pub fn of(rows: &[TradeRow], joined_px: &[i64]) -> HourStat {
        let mut s = HourStat {
            rows: u64::try_from(rows.len()).unwrap_or(u64::MAX),
            prints: u64::try_from(joined_px.len()).unwrap_or(u64::MAX),
            first_px: joined_px.first().copied().unwrap_or(0),
            minutes: vec![None; 60],
            ..HourStat::default()
        };
        for r in rows {
            let size = 8u32
                .checked_sub(u32::from(r.dec))
                .map_or(0, |up| u128::from(r.qty) * 10u128.pow(up));
            s.size += size;
            s.usd += f64_from_i64(r.px) / 1e8
                * f64_from_i64(i64::try_from(size / 100).unwrap_or(i64::MAX))
                / 1e6;
            let at = usize::try_from(r.t.rem_euclid(3_600_000) / 60_000).unwrap_or(0);
            if let Some(m) = s.minutes.get_mut(at) {
                let m = m.get_or_insert(Minute {
                    high: r.px,
                    low: r.px,
                    size: 0,
                });
                m.high = m.high.max(r.px);
                m.low = m.low.min(r.px);
                m.size += size;
            }
        }
        for &p in joined_px {
            *s.at_price.entry(p).or_default() += 1;
        }
        s
    }
}

/// Is a minute `holed`: `tape` = the recording's prints of it, `candle` = Bybit's, `before` = the close of the minute before, `no_file` = the vendor has no file of the hour.
#[must_use]
pub fn holed(tape: Option<&Minute>, candle: &Candle, before: Option<i64>, no_file: bool) -> bool {
    if no_file && candle.size > 0 {
        return true;
    }
    let Some(m) = tape else {
        return candle.size > 0;
    };
    let high = before.map_or(m.high, |c| m.high.max(c));
    let low = before.map_or(m.low, |c| m.low.min(c));
    m.size != candle.size || high != candle.high || low != candle.low
}
