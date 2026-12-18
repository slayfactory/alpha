//! The NATR of a coin at a fill's decision second: port of `wick_p5.natr_at` (the same formula is inline in `wick_r5.coin_job`) and of the `w0` of `wick_p5.coin_job`.
//!
//! `natr[m]` (f32, as the Python stores it) is the mean true range of the 180 one-minute candles strictly BEFORE minute `m` of the window that starts at `T0_MS`; second `sec` of the grid that starts at `w0` ms lies in the minute
//! `floor((w0 + sec x STEP - T0_MS) / 60 000)`; NaN for a minute outside the stored window or without 180 clean candles before it, and for a coin with no minute file (the Python's empty array).

use super::bars::{natr_window, read_minutes};
use super::{STEP, T0_MS, WARM};
use crate::wickwalk::num::{f64_from_i64, i64_from_f64};
use anyhow::Result;
use std::path::Path;

/// The NATR series of a coin (`NMIN` values, f32) from its store file; empty when the coin has no minute data (every `natr_at` is then NaN).
pub fn coin_natr(m42: &Path, sym: &str) -> Result<Vec<f32>> {
    Ok(match read_minutes(&m42.join(format!("{sym}.m42")))? {
        Some(m) => natr_window(&m),
        None => Vec::new(),
    })
}

/// `wick_p5.coin_job`: `w0 = ((int(D - WARM)) // STEP) * STEP + PHASE` (the start of the 1-s grid of a window decided at `d` ms, `phase` ms).
pub fn w0_of(d: f64, phase: i64) -> i64 {
    i64_from_f64(d - f64_from_i64(WARM)).div_euclid(STEP) * STEP + phase
}

/// `wick_p5.natr_at` for one fill: the NATR as a fraction of the price (f64 widened from the stored f32), NaN when unknown.
pub fn natr_at(natr: &[f32], w0: i64, sec: i64) -> f64 {
    let usd = w0 + sec * STEP;
    let mi = (usd - T0_MS).div_euclid(60_000);
    usize::try_from(mi)
        .ok()
        .and_then(|i| natr.get(i))
        .map_or(f64::NAN, |&v| f64::from(v))
}
