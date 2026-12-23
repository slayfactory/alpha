//! `new-highs spot`, the arithmetic: ranks, a rank correlation with the controls taken out, its draws by blocks, medians, a drawdown. TK-1125, H-535.

use super::stats::{Rng, SEED};
use crate::wickwalk::num::{f64_from_usize, usize_from_f64};
use std::collections::BTreeMap;

pub const DRAWS: usize = 4_000;

pub fn median(mut v: Vec<f64>) -> Option<f64> {
    v.sort_by(f64::total_cmp);
    let n = v.len();
    let (a, b) = (v.get(n.checked_sub(1)? / 2)?, v.get(n / 2)?);
    Some(f64::midpoint(*a, *b))
}

pub fn mean(v: &[f64]) -> Option<f64> {
    (!v.is_empty()).then(|| v.iter().sum::<f64>() / f64_from_usize(v.len()))
}

/// Ranks from 1, equal values share their mean rank.
pub fn ranks(v: &[f64]) -> Vec<f64> {
    let mut order: Vec<(f64, usize)> = v.iter().copied().zip(0..).collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = vec![0.0; v.len()];
    let mut seen = 0;
    for run in order.chunk_by(|a, b| a.0.total_cmp(&b.0).is_eq()) {
        let rank = f64_from_usize(2 * seen + run.len() + 1) / 2.0;
        for &(_, i) in run {
            if let Some(slot) = out.get_mut(i) {
                *slot = rank;
            }
        }
        seen += run.len();
    }
    out
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn take_off(v: &mut [f64], basis: &[Vec<f64>]) {
    for q in basis {
        let k = dot(v, q) / dot(q, q);
        for (x, y) in v.iter_mut().zip(q) {
            *x -= k * y;
        }
    }
}

/// The ranks of `x` and `y` with what the ranks of the controls say of them taken out (least squares, with a constant).
pub fn residuals(x: &[f64], y: &[f64], controls: &[Vec<f64>]) -> (Vec<f64>, Vec<f64>) {
    let mut basis = vec![vec![1.0; x.len()]];
    for c in controls {
        let mut q = ranks(c);
        take_off(&mut q, &basis);
        if dot(&q, &q) > 1e-6 {
            basis.push(q);
        }
    }
    let (mut x, mut y) = (ranks(x), ranks(y));
    take_off(&mut x, &basis);
    take_off(&mut y, &basis);
    (x, y)
}

#[derive(Clone, Copy, Default)]
struct Sums {
    n: f64,
    x: f64,
    y: f64,
    xx: f64,
    yy: f64,
    xy: f64,
}

impl Sums {
    fn add(&mut self, o: &Sums) {
        self.n += o.n;
        self.x += o.x;
        self.y += o.y;
        self.xx += o.xx;
        self.yy += o.yy;
        self.xy += o.xy;
    }

    fn one(x: f64, y: f64) -> Sums {
        Sums {
            n: 1.0,
            x,
            y,
            xx: x * x,
            yy: y * y,
            xy: x * y,
        }
    }

    fn corr(&self) -> Option<f64> {
        let vx = self.xx - self.x * self.x / self.n;
        let vy = self.yy - self.y * self.y / self.n;
        (vx > 0.0 && vy > 0.0).then(|| (self.xy - self.x * self.y / self.n) / (vx * vy).sqrt())
    }
}

pub fn corr(x: &[f64], y: &[f64]) -> Option<f64> {
    let mut s = Sums::default();
    for (&a, &b) in x.iter().zip(y) {
        s.add(&Sums::one(a, b));
    }
    s.corr()
}

/// A correlation with its 95 % band and two-sided p over draws of the blocks.
#[derive(Clone, Copy, Debug, Default)]
pub struct Band {
    pub at: Option<f64>,
    pub lo: Option<f64>,
    pub hi: Option<f64>,
    pub p: Option<f64>,
}

fn quantile(sorted: &[f64], q: f64) -> Option<f64> {
    let last = sorted.len().checked_sub(1)?;
    sorted
        .get(usize_from_f64((q * f64_from_usize(last)).round()))
        .copied()
}

/// The correlation of `x` and `y` with draws of whole blocks, `block[i]` = the block of row `i`.
pub fn corr_band<K: Ord>(x: &[f64], y: &[f64], block: &[K]) -> Band {
    let mut blocks: BTreeMap<&K, Sums> = BTreeMap::new();
    for ((&a, &b), k) in x.iter().zip(y).zip(block) {
        blocks.entry(k).or_default().add(&Sums::one(a, b));
    }
    let blocks: Vec<Sums> = blocks.into_values().collect();
    let at = corr(x, y);
    if blocks.len() < 2 || at.is_none() {
        return Band {
            at,
            ..Band::default()
        };
    }
    let mut rng = Rng(SEED);
    let mut draws: Vec<f64> = (0..DRAWS)
        .filter_map(|_| {
            let mut s = Sums::default();
            for _ in 0..blocks.len() {
                if let Some(b) = blocks.get(rng.below(blocks.len())) {
                    s.add(b);
                }
            }
            s.corr()
        })
        .collect();
    draws.sort_by(f64::total_cmp);
    let n = f64_from_usize(draws.len() + 1);
    let below = f64_from_usize(draws.iter().filter(|&&d| d <= 0.0).count() + 1) / n;
    let above = f64_from_usize(draws.iter().filter(|&&d| d >= 0.0).count() + 1) / n;
    Band {
        at,
        lo: quantile(&draws, 0.025),
        hi: quantile(&draws, 0.975),
        p: Some((2.0 * below.min(above)).min(1.0)),
    }
}

/// The wider of two bands: the larger p.
pub fn wider(a: Band, b: Band) -> Band {
    if b.p.unwrap_or(1.0) > a.p.unwrap_or(1.0) {
        b
    } else {
        a
    }
}

/// The 2.5 % and 97.5 % of the SUM over draws of the blocks.
pub fn sum_band<K: Ord>(v: &[f64], block: &[K]) -> (Option<f64>, Option<f64>) {
    let mut blocks: BTreeMap<&K, f64> = BTreeMap::new();
    for (&x, k) in v.iter().zip(block) {
        *blocks.entry(k).or_default() += x;
    }
    let blocks: Vec<f64> = blocks.into_values().collect();
    if blocks.len() < 2 {
        return (None, None);
    }
    let mut rng = Rng(SEED);
    let mut draws: Vec<f64> = (0..DRAWS)
        .map(|_| {
            (0..blocks.len())
                .filter_map(|_| blocks.get(rng.below(blocks.len())))
                .sum()
        })
        .collect();
    draws.sort_by(f64::total_cmp);
    (quantile(&draws, 0.025), quantile(&draws, 0.975))
}

/// The deepest fall of the running sum, the values taken in the order of their times.
pub fn drawdown(rows: &mut [(i64, f64)]) -> f64 {
    rows.sort_by_key(|r| r.0);
    let (mut sum, mut top, mut deep) = (0.0f64, 0.0f64, 0.0f64);
    for &(_, x) in rows.iter() {
        sum += x;
        top = top.max(sum);
        deep = deep.max(top - sum);
    }
    deep
}
