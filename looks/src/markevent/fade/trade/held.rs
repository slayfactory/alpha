//! H-555 (PS-1569, `kb/task/TK-1125/wave-backed-draft.md`): against the mark's wave, not at a row held at 3 %. One sign, known at the
//! send, read on every row of rule 1 each lot alone (step (f)), our price and beside it the verifier's.

pub mod inputs;
pub mod stats;
pub mod tables;

#[cfg(test)]
mod tests;

use super::super::rec::{in_days, is_open};
use super::entry::{Out, DELAYS};
use super::tables::{bound, cell, priced, Input};
use super::{by_price, Result1, Row, MAIN, WORD};
use crate::markevent::DAY_MS;
use anyhow::{ensure, Result};
use std::collections::HashSet;

/// The exchange cuts a row's step at 3 %.
const CUT_AT: f64 = 3.0;
const WITHIN: f64 = 0.005;
/// Float room for the border itself (3.005 - 3 is a hair over 0.005).
const HAIR: f64 = 1e-9;
/// The stop of 1 push and of 2 pushes among `KS`.
pub const ONE: usize = 1;
pub const TWO: usize = 2;

/// The row's step was cut at 3.00 % by the exchange.
pub fn is_held(step: f64) -> bool {
    (step.abs() - CUT_AT).abs() <= WITHIN + HAIR
}

/// No row of a closed day is read here.
pub fn open_only(stamps: impl Iterator<Item = i64>) -> Result<()> {
    for s in stamps {
        let d = s.div_euclid(DAY_MS);
        ensure!(in_days(d) && is_open(d), "day {d} is not of the open half");
    }
    Ok(())
}

/// What one row made, each lot alone, and what was known of it.
pub struct Val<'a> {
    pub row: &'a Row,
    pub held: bool,
    /// our price, stop 1 push and 2 pushes, O1
    pub ours: Result1,
    pub ours2: Result1,
    /// the verifier's price of the same lots
    pub theirs: Option<f64>,
    pub theirs2: Option<f64>,
    /// the futures' way over 60 s and the index's step in the row, along the run, %
    pub f60: Option<f64>,
    pub irow: Option<f64>,
    /// the spot's own way over 60 s by the send over the futures' (the venues' tapes)
    pub spot: Option<f64>,
    /// a lot of the named cell on one deposit (step (g))
    pub named: bool,
}

/// The rows of the fine step with every price, each lot alone.
pub fn values<'a>(i: &Input<'a>, x: &inputs::Inputs) -> Result<Vec<Val<'a>>> {
    let rows: Vec<&'a Row> = i
        .rows
        .iter()
        .filter(|r| !r.quiet && r.fine && priced(i, r, MAIN))
        .collect();
    open_only(rows.iter().map(|r| r.s))?;
    let one = |r: &Row| cell(i, r, MAIN, ONE, Out::O1, None);
    let named: HashSet<(&str, i64)> = bound(&rows, false, one)
        .0
        .iter()
        .map(|(r, _)| (r.coin.as_str(), r.s))
        .collect();
    let mut out = Vec::with_capacity(rows.len());
    for &row in &rows {
        let (Some(ours), Some(ours2)) = (one(row), cell(i, row, MAIN, TWO, Out::O1, None)) else {
            continue;
        };
        let key = (row.coin.clone(), row.s);
        let sign = x.signs.get(&key);
        let f60 = sign.map(|s| s.f60);
        out.push(Val {
            row,
            held: is_held(row.step),
            ours,
            ours2,
            theirs: x.theirs.get(&(ONE, key.clone())).copied(),
            theirs2: x.theirs.get(&(TWO, key.clone())).copied(),
            f60,
            irow: sign.map(|s| s.irow),
            spot: f60.and_then(|f| x.spot.get(&key).map(|s| s / f)),
            named: named.contains(&(row.coin.as_str(), row.s)),
        });
    }
    Ok(out)
}

/// A row's lot with the stop and the limit of its own first book after the arrival (the verifier's «moved»), priced by the word's way.
/// No book in time = no such lot: an older book is never the price (PS-1567).
pub fn own_after(i: &Input<'_>, row: &Row, k: usize) -> Option<Result1> {
    let t = row
        .at
        .get(MAIN)?
        .as_ref()?
        .moved
        .first()?
        .get(k)?
        .as_ref()?;
    i.books.after(&row.coin, row.s + DELAYS[MAIN])?;
    by_price(i.books, row, t, Out::O1, None, WORD)
}
