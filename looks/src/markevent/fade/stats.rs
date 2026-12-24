//! The band of the critic (`ana.rs`, to the letter, so that the open half reproduces): 1 000 draws of whole coin-days and of whole
//! 3-day blocks, the wider of the two; and a two-sided p from 20 000 draws for Holm.

use std::collections::BTreeMap;

/// (value, coin-day, block)
pub type Val = (f64, i64, i64);

const SEED: u64 = 0x9E37_79B9_7F4A_7C15;

struct Rng(u64);

impl Rng {
    fn below(&mut self, count: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let m = u64::try_from(count.max(1)).unwrap_or(1);
        usize::try_from(self.0 % m).unwrap_or(0)
    }
}

pub fn mean(v: impl Iterator<Item = f64>) -> f64 {
    let (mut s, mut n) = (0.0, 0.0);
    for x in v {
        if x.is_finite() {
            s += x;
            n += 1.0;
        }
    }
    s / n
}

fn groups(v: &[Val], by_block: bool) -> Vec<(f64, f64)> {
    let mut g: BTreeMap<i64, (f64, f64)> = BTreeMap::new();
    for x in v {
        if x.0.is_finite() {
            let e = g.entry(if by_block { x.2 } else { x.1 }).or_default();
            e.0 += x.0;
            e.1 += 1.0;
        }
    }
    g.into_values().collect()
}

fn draws(g: &[(f64, f64)], count: usize) -> Vec<f64> {
    let mut r = Rng(SEED);
    let mut out: Vec<f64> = (0..count)
        .map(|_| {
            let (mut s, mut n) = (0.0, 0.0);
            for _ in 0..g.len() {
                if let Some(x) = g.get(r.below(g.len())) {
                    s += x.0;
                    n += x.1;
                }
            }
            s / n
        })
        .collect();
    out.sort_by(f64::total_cmp);
    out
}

#[derive(Clone, Copy)]
pub struct Band {
    pub mean: f64,
    pub lo: f64,
    pub hi: f64,
}

impl Band {
    /// The smallest mean the bar could see (2.8 standard errors).
    pub fn seen(&self) -> f64 {
        2.8 * (self.hi - self.lo) / 3.92
    }

    pub fn text(&self) -> String {
        format!("{:+.3} [{:+.3}; {:+.3}]", self.mean, self.lo, self.hi)
    }
}

/// The mean and the wider band of weighted values (the draw stands for the hours it was drawn from).
pub fn band_w(v: &[(Val, f64)]) -> Band {
    let keep: Vec<&(Val, f64)> = v.iter().filter(|x| x.0 .0.is_finite()).collect();
    let m = keep.iter().map(|x| x.0 .0 * x.1).sum::<f64>() / keep.iter().map(|x| x.1).sum::<f64>();
    let (mut lo, mut hi) = (m, m);
    for by_block in [false, true] {
        let mut g: BTreeMap<i64, (f64, f64)> = BTreeMap::new();
        for &&((x, day, block), w) in &keep {
            let e = g.entry(if by_block { block } else { day }).or_default();
            e.0 += w * x;
            e.1 += w;
        }
        let g: Vec<(f64, f64)> = g.into_values().collect();
        if g.len() < 3 {
            continue;
        }
        let b = draws(&g, 1_000);
        let (Some(&low), Some(&high)) = (b.get(25), b.get(974)) else {
            continue;
        };
        if high - low > hi - lo {
            lo = low;
            hi = high;
        }
    }
    Band { mean: m, lo, hi }
}

/// The mean and the wider 95 % band.
pub fn band(v: &[Val]) -> Band {
    let m = mean(v.iter().map(|x| x.0));
    let (mut lo, mut hi) = (m, m);
    for by_block in [false, true] {
        let g = groups(v, by_block);
        if g.len() < 3 {
            continue;
        }
        let b = draws(&g, 1_000);
        let (Some(&low), Some(&high)) = (b.get(25), b.get(974)) else {
            continue;
        };
        if high - low > hi - lo {
            lo = low;
            hi = high;
        }
    }
    Band { mean: m, lo, hi }
}

/// Two-sided p of a mean against 0, the larger of the two clusterings (`NaN` with fewer than 3 clusters in both).
pub fn p_value(v: &[Val]) -> f64 {
    let mut worst = f64::NAN;
    for by_block in [false, true] {
        let g = groups(v, by_block);
        if g.len() < 3 {
            continue;
        }
        let b = draws(&g, 20_000);
        let below = super::super::n(b.iter().filter(|x| **x <= 0.0).count()) / 20_000.0;
        let above = super::super::n(b.iter().filter(|x| **x >= 0.0).count()) / 20_000.0;
        let p = (2.0 * below.min(above)).min(1.0);
        worst = if worst.is_nan() { p } else { worst.max(p) };
    }
    worst
}

/// The value at the share `q` of the sorted finite values.
pub fn quantile(sorted: &[f64], q: f64) -> f64 {
    let last = sorted.len().saturating_sub(1);
    let at = (super::super::n(last) * q).round();
    let mut i = 0;
    while i < last && super::super::n(i) < at {
        i += 1;
    }
    sorted.get(i).copied().unwrap_or(f64::NAN)
}
