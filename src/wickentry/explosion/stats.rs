//! The band of a mean R: a bootstrap of clusters (3-day blocks, or coin-days), 4 000 draws, seed 1.

use crate::wickentry::newhighs::stats::{quantile, Rng};
use crate::wickwalk::num::f64_from_usize;
use std::collections::BTreeMap;

pub const DRAWS: usize = 4_000;
pub const SEED: u64 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Band {
    pub n: usize,
    pub mean: f64,
    pub se: f64,
    pub lo: f64,
    pub hi: f64,
    /// two-sided p of "the mean is zero"
    pub p: f64,
    pub clusters: usize,
}

/// `values` as `(cluster, value)`.
pub fn band(values: &[(String, f64)]) -> Band {
    let mut by: BTreeMap<&str, (f64, f64)> = BTreeMap::new();
    let mut total = 0.0;
    for (c, v) in values {
        let slot = by.entry(c.as_str()).or_default();
        slot.0 += v;
        slot.1 += 1.0;
        total += v;
    }
    let cl: Vec<(f64, f64)> = by.into_values().collect();
    let n = values.len();
    let mut out = Band {
        n,
        mean: total / f64_from_usize(n.max(1)),
        clusters: cl.len(),
        p: 1.0,
        ..Band::default()
    };
    if cl.is_empty() {
        return out;
    }
    let mut rng = Rng(SEED);
    let mut draws = Vec::with_capacity(DRAWS);
    for _ in 0..DRAWS {
        let (mut s, mut k) = (0.0, 0.0);
        for _ in 0..cl.len() {
            let (a, b) = cl.get(rng.below(cl.len())).copied().unwrap_or_default();
            s += a;
            k += b;
        }
        draws.push(s / f64::max(k, 1.0));
    }
    draws.sort_by(f64::total_cmp);
    let m = draws.iter().sum::<f64>() / f64_from_usize(draws.len());
    out.se = (draws.iter().map(|x| (x - m) * (x - m)).sum::<f64>()
        / f64_from_usize(draws.len() - 1))
    .sqrt();
    out.lo = quantile(&draws, 0.025).unwrap_or(f64::NAN);
    out.hi = quantile(&draws, 0.975).unwrap_or(f64::NAN);
    out.p = crate::wickentry::newhighs::stats::p_two_sided(&draws);
    out
}
