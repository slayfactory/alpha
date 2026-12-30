//! A row = the parts of one or more cells, each a share of its size, dealt on one 500 $ deposit a grid; its numbers and its
//! difference to live by coin-days.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;

use alpha::wickentry::book::read::drawdown_of;
use alpha::wickwalk::num::f64_from_i64;
use alpha::wickwalk::tape::CoinTape;
use anyhow::{anyhow, Result};
use chrono::Datelike;

use super::load::{Book, Part, DAY_MS, LIVE};
use super::Args;
use crate::riskset::lots::Lot;
use crate::riskset::money::{granted, trade, Trade, GRIDS};

/// $ of the row less live's by (coin, day of the fill), and its 2.5 .. 97.5 % band when coin-days are drawn again.
pub fn band(diffs: &[f64], draws: usize) -> (f64, f64) {
    if diffs.is_empty() {
        return (f64::NAN, f64::NAN);
    }
    let mut x: u64 = 0x9e37_79b9_7f4a_7c15;
    let n = u64::try_from(diffs.len()).unwrap_or(1);
    let mut sums: Vec<f64> = (0..draws)
        .map(|_| {
            (0..diffs.len())
                .filter_map(|_| {
                    x ^= x << 13;
                    x ^= x >> 7;
                    x ^= x << 17;
                    diffs.get(usize::try_from(x % n).unwrap_or(0))
                })
                .sum()
        })
        .collect();
    sums.sort_by(f64::total_cmp);
    let q = |pm: usize| {
        sums.get(sums.len().saturating_sub(1) * pm / 1000)
            .copied()
            .unwrap_or(f64::NAN)
    };
    (q(25), q(975))
}
