//! A weighted mean with its 95 % band: whole coin-days and whole 3-day blocks drawn 1 000 times, the wider of the two.

use alpha::wickwalk::num::{f64_from_usize, usize_from_f64};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug)]
pub struct Val {
    pub x: f64,
    pub weight: f64,
    pub cluster: u64,
    pub block: i64,
}

#[derive(Clone, Copy, Debug)]
pub struct Band {
    pub mean: f64,
    pub lo: f64,
    pub hi: f64,
}

impl Band {
    /// The smallest mean the band could see: 2.8 standard errors.
    pub fn seen(&self) -> f64 {
        2.8 * (self.hi - self.lo) / 3.92
    }

    pub fn text(&self) -> String {
        format!("{:+.4}\t{:+.4}\t{:+.4}", self.mean, self.lo, self.hi)
    }
}

const DRAWS: u64 = 1_000;

pub fn band(v: &[Val]) -> Band {
    let (mut sum, mut weight) = (0.0, 0.0);
    for x in v {
        sum += x.weight * x.x;
        weight += x.weight;
    }
    let mean = sum / weight;
    let (mut lo, mut hi) = (mean, mean);
    for by_block in [false, true] {
        let mut g: BTreeMap<u64, (f64, f64)> = BTreeMap::new();
        for x in v {
            let key = if by_block {
                x.block.unsigned_abs()
            } else {
                x.cluster
            };
            let e = g.entry(key).or_default();
            e.0 += x.weight * x.x;
            e.1 += x.weight;
        }
        let g: Vec<(f64, f64)> = g.into_values().collect();
        if g.len() < 3 {
            continue;
        }
        let n = u64::try_from(g.len()).unwrap_or(1);
        let mut means: Vec<f64> = (0..DRAWS)
            .map(|k| {
                let (mut s, mut w) = (0.0, 0.0);
                for j in 0..n {
                    let at = usize::try_from(super::hash(&[13, k, j]) % n).unwrap_or(0);
                    s += g[at].0;
                    w += g[at].1;
                }
                s / w
            })
            .collect();
        means.sort_by(f64::total_cmp);
        let at = |q: f64| means[usize_from_f64((f64_from_usize(means.len() - 1) * q).round())];
        if at(0.975) - at(0.025) > hi - lo {
            (lo, hi) = (at(0.025), at(0.975));
        }
    }
    Band { mean, lo, hi }
}
