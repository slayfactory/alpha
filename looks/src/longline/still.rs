//! H-614, H-615 (`kb/task/TK-1125/long-line.md`): the line of coins that stood still before the stick, and the size of the list's lots by
//! the same range. A lot's $ is a quarter of its grid's, so a sum is one 500 $ deposit's.
//! Owner: «просто поищи как бороться с такими пидорасами как сирен».

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt::Write as _;

use alpha::wickentry::tape::{CoinTape, DAY_MS};
use anyhow::{ensure, Result};

use super::deal::{Extra, Memory, Rule};
use super::tables::months;
use super::{Info, Study};
use crate::fastturn::load::Cases;
use crate::fastturn::money::{count, stats, Stats, GMT4, R_USD};
use crate::riskset::lots::Lot;
use crate::riskset::money::{granted_capped, trade, Trade};
use crate::stepchange::bars;
use crate::stepchange::stats::of_sum;

/// The windows before the stick's minute, minutes; `FOUR` = the line's.
pub const WINDOWS: [i64; 5] = [60, 120, 240, 480, 1440];
pub const FOUR: usize = 2;
/// The line's border.
pub const LINE: f64 = 0.10;
const MINUTE: i64 = 60_000;
const DAY_MIN: i64 = 1_440;

/// 1 February 2026, days since 1970: nothing before it is read. Where the owner's word opened the days before 12.12.2025, the
/// first of them: the closes start there and its own lots are out, as 1 February's.
pub fn floor() -> i64 {
    floor_from(alpha::wickentry::tape::first_readable_day())
}

/// [`floor`] under a first readable day.
pub(crate) fn floor_from(first: i64) -> i64 {
    if first < alpha::wickentry::tape::DAY0 {
        first
    } else {
        20_485
    }
}

/// A lot's ranges by `WINDOWS`, whether the tick store gave them, the minutes with a close in the line's window.
pub type Seen = ([Option<f64>; 5], bool, u32);

/// The closes' range (highest over lowest, less 1) of each window of completed minutes before each lot's stick. A coin without a
/// minute bar in the longest window, or without the bars of a day the line's window touches, is read from the tick store (the last
/// print of each minute); a day of a listed coin that neither holds is an error.
pub fn windows(
    lots: &[Lot],
    blows: &[i64],
    bars_root: &std::path::Path,
    tape_root: &std::path::Path,
    floor: i64,
) -> Result<Vec<Seen>> {
    let mut of: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (k, l) in lots.iter().enumerate() {
        of.entry(l.coin.as_str()).or_default().push(k);
    }
    let longest = WINDOWS.iter().copied().max().unwrap_or(DAY_MIN);
    let mut out = vec![([None; 5], false, 0); lots.len()];
    let mut from_ticks = 0_usize;
    for (coin, at) in of {
        let minutes: Vec<i64> = at
            .iter()
            .filter_map(|&k| blows.get(k))
            .map(|t| t.div_euclid(MINUTE))
            .collect();
        let (lo, hi) = (
            minutes.iter().copied().min().unwrap_or(0),
            minutes.iter().copied().max().unwrap_or(0),
        );
        let days = bars::closes(
            bars_root,
            coin,
            (lo - longest).div_euclid(DAY_MIN).max(floor),
            hi.div_euclid(DAY_MIN),
        )?;
        let bar = |m: i64| {
            let (d, i) = (m.div_euclid(DAY_MIN), m.rem_euclid(DAY_MIN));
            let i = usize::try_from(i).ok()?;
            days.get(&d)?.get(i).copied().filter(|&c| c > 0)
        };
        let mut tape = CoinTape::with_last_day(tape_root, coin, hi.div_euclid(DAY_MIN) + 1);
        for (&k, &m) in at.iter().zip(&minutes) {
            let start = (m - longest).max(floor * DAY_MIN);
            let mut closes: Vec<(i64, i64)> = (start..m)
                .filter_map(|x| bar(x).map(|c| (m - x, c)))
                .collect();
            let four = WINDOWS.get(FOUR).copied().unwrap_or(0);
            let line_start = (m - four).max(floor * DAY_MIN);
            let hole = (line_start.div_euclid(DAY_MIN)..=(m - 1).div_euclid(DAY_MIN))
                .find(|d| !days.contains_key(d));
            let barless = closes.is_empty() || hole.is_some();
            if let Some(d) = hole.filter(|&d| days.keys().any(|&x| x < d)) {
                let (a, b) = (d * DAY_MIN * MINUTE, (d + 1) * DAY_MIN * MINUTE);
                ensure!(
                    !tape.slice(a, b, a).t.is_empty(),
                    "{coin}: no minute bars and no tape of day {d} (days since 1970) before the stick at minute {m}"
                );
            }
            if barless {
                let slice = tape.slice(start * MINUTE, m * MINUTE, start * MINUTE);
                let mut last: BTreeMap<i64, i64> = BTreeMap::new();
                for (&t, &p) in slice.t.iter().zip(&slice.pe8) {
                    last.insert(t.div_euclid(MINUTE), p);
                }
                closes = last.into_iter().map(|(x, c)| (m - x, c)).collect();
                from_ticks += usize::from(!closes.is_empty());
            }
            let Some(o) = out.get_mut(k) else {
                continue;
            };
            o.1 = barless;
            o.2 = u32::try_from(closes.iter().filter(|c| c.0 <= four).count())?;
            for (w, x) in WINDOWS.iter().zip(o.0.iter_mut()) {
                let inside = closes.iter().filter(|c| c.0 <= *w).map(|c| c.1);
                *x = inside
                    .clone()
                    .max()
                    .zip(inside.min())
                    .filter(|&(_, low)| low > 0)
                    .map(|(high, low)| {
                        alpha::wickwalk::num::f64_from_i64(high - low)
                            / alpha::wickwalk::num::f64_from_i64(low)
                    });
            }
        }
    }
    println!("windows from the tick store: {from_ticks} lots");
    Ok(out)
}

#[cfg(test)]
mod tests;
