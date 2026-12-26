//! Quantiles, rank correlation and bands by coin-days.

use std::collections::BTreeMap;

use alpha::wickwalk::num::{f64_from_usize, usize_from_f64};

/// The value at share `q` of the sorted finite values (nearest rank).
pub fn quantile(sorted: &[f64], q: f64) -> f64 {
    let n = sorted.len();
    let i = usize_from_f64((q * f64_from_usize(n)).floor()).min(n.saturating_sub(1));
    sorted.get(i).copied().unwrap_or(f64::NAN)
}

pub fn finite_sorted(x: impl Iterator<Item = f64>) -> Vec<f64> {
    let mut v: Vec<f64> = x.filter(|v| v.is_finite()).collect();
    v.sort_by(f64::total_cmp);
    v
}

/// The mean rank of every value (ties share it).
fn ranks(x: &[f64]) -> Vec<f64> {
    let sorted = finite_sorted(x.iter().copied());
    x.iter()
        .map(|&v| {
            let a = sorted.partition_point(|&s| s < v);
            let b = sorted.partition_point(|&s| s <= v);
            f64_from_usize(a + b) / 2.0
        })
        .collect()
}

/// Spearman's correlation over the pairs where both are finite.
pub fn spearman(x: &[f64], y: &[f64]) -> f64 {
    let (a, b): (Vec<f64>, Vec<f64>) = x
        .iter()
        .zip(y)
        .filter(|(a, b)| a.is_finite() && b.is_finite())
        .map(|(a, b)| (*a, *b))
        .unzip();
    let (ra, rb) = (ranks(&a), ranks(&b));
    let n = f64_from_usize(ra.len());
    let (ma, mb) = (ra.iter().sum::<f64>() / n, rb.iter().sum::<f64>() / n);
    let (mut s, mut sa, mut sb) = (0.0, 0.0, 0.0);
    for (x, y) in ra.iter().zip(&rb) {
        s += (x - ma) * (y - mb);
        sa += (x - ma) * (x - ma);
        sb += (y - mb) * (y - mb);
    }
    s / (sa * sb).sqrt()
}

/// The chance that a `yes` ranks above a `no` (ties half): 0.5 = tells nothing.
pub fn auc(rows: &[(f64, bool)]) -> f64 {
    let x: Vec<f64> = rows
        .iter()
        .filter(|r| r.0.is_finite())
        .map(|r| r.0)
        .collect();
    let yes: Vec<bool> = rows
        .iter()
        .filter(|r| r.0.is_finite())
        .map(|r| r.1)
        .collect();
    let r = ranks(&x);
    let n1 = yes.iter().filter(|y| **y).count();
    let n0 = yes.len() - n1;
    let sum: f64 = r
        .iter()
        .zip(&yes)
        .filter(|(_, y)| **y)
        .map(|(r, _)| r)
        .sum();
    let n1f = f64_from_usize(n1);
    (sum - n1f * n1f / 2.0) / (n1f * f64_from_usize(n0))
}

/// Seeded draws: the same numbers on every run.
pub struct Draws(u64);

impl Draws {
    pub fn new() -> Draws {
        Draws(0x9e37_79b9_7f4a_7c15)
    }

    pub fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let n64 = u64::try_from(n).unwrap_or(1).max(1);
        usize::try_from(self.0 % n64).unwrap_or(0)
    }
}

const DRAWS: usize = 2_000;

/// Counts of one coin-day: `(moments, flying)` in each of the three thirds.
pub type Cell = [(f64, f64); 3];

/// The shares of the three thirds, their 95 % bands, and the worst third over the rest with its band.
pub struct Thirds {
    pub n: [f64; 3],
    pub share: [f64; 3],
    pub band: [(f64, f64); 3],
    pub worst: usize,
    pub ratio: f64,
    pub ratio_band: (f64, f64),
    /// two-sided, from the draws: twice the share of draws at or past a ratio of 1
    pub p: f64,
    /// the standard error of worst share less the rest's
    pub se_diff: f64,
    pub rest: f64,
}

fn total(cells: &[Cell], pick: impl Iterator<Item = usize>) -> Cell {
    let mut t: Cell = Cell::default();
    for i in pick {
        if let Some(c) = cells.get(i) {
            for (a, b) in t.iter_mut().zip(c) {
                a.0 += b.0;
                a.1 += b.1;
            }
        }
    }
    t
}

fn shares(t: &Cell) -> [f64; 3] {
    t.map(|(n, k)| k / n)
}

/// `(worst share, rest share)` of third `w`.
fn split(t: &Cell, w: usize) -> (f64, f64) {
    let (mut a, mut b) = ((0.0, 0.0), (0.0, 0.0));
    for (i, (n, k)) in t.iter().enumerate() {
        let side = if i == w { &mut a } else { &mut b };
        side.0 += n;
        side.1 += k;
    }
    (a.1 / a.0, b.1 / b.0)
}

/// `worst` = the third named beforehand; `None` = the one with the highest share (chosen after looking).
pub fn thirds(clusters: &BTreeMap<String, Cell>, worst: Option<usize>) -> Thirds {
    let cells: Vec<Cell> = clusters.values().copied().collect();
    let all = total(&cells, 0..cells.len());
    let share = shares(&all);
    let worst = worst.unwrap_or_else(|| {
        share
            .iter()
            .enumerate()
            .filter(|(_, s)| s.is_finite())
            .max_by(|a, b| a.1.total_cmp(b.1))
            .map_or(0, |(i, _)| i)
    });
    let (w, rest) = split(&all, worst);
    let mut draws = Draws::new();
    let mut s = [Vec::new(), Vec::new(), Vec::new()];
    let (mut r, mut diff) = (Vec::new(), Vec::new());
    for _ in 0..DRAWS {
        let t = total(&cells, (0..cells.len()).map(|_| draws.below(cells.len())));
        for (v, x) in s.iter_mut().zip(shares(&t)) {
            v.push(x);
        }
        let (a, b) = split(&t, worst);
        r.push(a / b);
        diff.push(a - b);
    }
    let band = |v: &[f64]| {
        let v = finite_sorted(v.iter().copied());
        (quantile(&v, 0.025), quantile(&v, 0.975))
    };
    let under = f64_from_usize(r.iter().filter(|x| **x <= 1.0).count()) / f64_from_usize(r.len());
    let d = finite_sorted(diff.iter().copied());
    let mean = d.iter().sum::<f64>() / f64_from_usize(d.len());
    let se_diff =
        (d.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / f64_from_usize(d.len())).sqrt();
    Thirds {
        n: all.map(|c| c.0),
        share,
        band: [
            band(s.first().map_or(&[], Vec::as_slice)),
            band(s.get(1).map_or(&[], Vec::as_slice)),
            band(s.get(2).map_or(&[], Vec::as_slice)),
        ],
        worst,
        ratio: w / rest,
        ratio_band: band(&r),
        p: (2.0 * under.min(1.0 - under)).min(1.0),
        se_diff,
        rest,
    }
}
