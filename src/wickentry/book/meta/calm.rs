//! `book meta calm` (PS-1509): the fine price step and the ten minutes before the blow on the lots of the live entry. The mark is feature 6
//! of PS-1498 by its own code (`features::range_10m`). Without `--walk` only the gate and the counts are written; no money is read.
//! Note: `kb/task/TK-1125/calm-before.md`.

use super::features::last_at;
use super::features::WIN_MS;

use crate::wickwalk::num::f64_from_i64;
use anyhow::Context;

use std::fmt::Write as _;

/// The border of the mark, %.
pub(super) const BORDER: f64 = 14.6;

/// One blow of a cell: the order of its first lot, its lots and its marks.
pub(super) struct Blow {
    pub coin: String,
    pub sd: i8,
    pub t_blow: i64,
    pub t_send: i64,
    pin: i64,
    ref_p: i64,
    pub size: f64,
    /// `(grid, fill ms)`
    pub lots: Vec<(u32, i64)>,
    /// the step of the day BEFORE (1 October: its own) over the price of the order under `FINE_PCT`; `None` = no step of that day
    pub fine: Option<bool>,
    /// the same by the step of the blow's own day (PS-1509 as written)
    pub fine_day: Option<bool>,
    /// the own day's step over the price at `ref` (the critic's first count)
    pub fine_ref: Option<bool>,
    pub f6: Option<f64>,
    /// the ten minutes ending 10 s before `ref`
    pub early: Option<f64>,
    /// another blow of 4 % of this coin in the ten minutes before
    pub repeated: bool,
    /// the extreme of a pool event within 60 s
    pub copy: bool,
}

/// Whether a print of `[from, to)` stands `pct` % or more from the last print 1 s before it.
pub(crate) fn blew(t: &[i64], p: &[i64], from: i64, to: i64, pct: f64) -> bool {
    let (a, b) = (
        t.partition_point(|&x| x < from),
        t.partition_point(|&x| x < to),
    );
    (a..b).any(|k| {
        let (Some(&at), Some(&price)) = (t.get(k), p.get(k)) else {
            return false;
        };
        last_at(t, at - WIN_MS)
            .and_then(|q| p.get(q))
            .is_some_and(|&was| {
                (f64_from_i64(price) / f64_from_i64(was) - 1.0).abs() * 100.0 >= pct - 1e-9
            })
    })
}
