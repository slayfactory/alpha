//! The statistics of the protocol: the bootstrap by coin-day, Holm, the binomial tail, the rank correlation.

use crate::wickwalk::num::{f64_from_usize, usize_from_f64};

/// splitmix64: a fixed seed, so a table is the same on every run.
pub struct Rng(pub u64);

impl Rng {
    pub fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        let n = u64::try_from(n.max(1)).unwrap_or(1);
        usize::try_from(z % n).unwrap_or(0)
    }

    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.below(i + 1);
            v.swap(i, j);
        }
    }
}

pub const DRAWS: usize = 5_000;
pub const SEED: u64 = 1493;

/// The statistic `f` of the summed totals over `DRAWS` resamples of the clusters, sorted; draws where it is not defined are left out.
pub fn bootstrap(clusters: &[[f64; 4]], f: impl Fn(&[f64; 4]) -> Option<f64>) -> Vec<f64> {
    let mut rng = Rng(SEED);
    let mut out = Vec::with_capacity(DRAWS);
    if clusters.is_empty() {
        return out;
    }
    for _ in 0..DRAWS {
        let mut tot = [0.0; 4];
        for _ in 0..clusters.len() {
            if let Some(c) = clusters.get(rng.below(clusters.len())) {
                for (a, b) in tot.iter_mut().zip(c) {
                    *a += b;
                }
            }
        }
        out.extend(f(&tot));
    }
    out.sort_by(f64::total_cmp);
    out
}

/// The `q` quantile of a sorted list.
pub fn quantile(sorted: &[f64], q: f64) -> Option<f64> {
    let k = usize_from_f64((q * f64_from_usize(sorted.len().saturating_sub(1))).round());
    sorted.get(k).copied()
}

/// The two-sided bootstrap p of "the statistic is zero".
pub fn p_two_sided(draws: &[f64]) -> f64 {
    let n = f64_from_usize(draws.len());
    let low = f64_from_usize(draws.iter().filter(|&&x| x <= 0.0).count());
    let high = f64_from_usize(draws.iter().filter(|&&x| x >= 0.0).count());
    (2.0 * (low.min(high) + 1.0) / (n + 1.0)).min(1.0)
}

/// Holm's adjusted p of each test, in the order given.
pub fn holm(p: &[f64]) -> Vec<f64> {
    let mut order: Vec<usize> = (0..p.len()).collect();
    order.sort_by(|&a, &b| {
        p.get(a)
            .copied()
            .unwrap_or(1.0)
            .total_cmp(&p.get(b).copied().unwrap_or(1.0))
    });
    let mut out = vec![1.0; p.len()];
    let mut top = 0.0f64;
    for (rank, &k) in order.iter().enumerate() {
        top = top.max(f64_from_usize(p.len() - rank) * p.get(k).copied().unwrap_or(1.0));
        if let Some(slot) = out.get_mut(k) {
            *slot = top.min(1.0);
        }
    }
    out
}

/// `P(X >= k)` of `n` trials of probability `q`.
pub fn binomial_tail(k: usize, n: usize, q: f64) -> f64 {
    if k == 0 {
        return 1.0;
    }
    let (lq, lr) = (q.ln(), (1.0 - q).ln());
    let mut ln_c = 0.0f64;
    let mut sum = 0.0f64;
    for i in 0..=n {
        if i > 0 {
            ln_c += (f64_from_usize(n - i + 1) / f64_from_usize(i)).ln();
        }
        if i >= k {
            sum += (ln_c + f64_from_usize(i) * lq + f64_from_usize(n - i) * lr).exp();
        }
    }
    sum.min(1.0)
}

/// The ranks of `x`, ties averaged.
pub fn ranks(x: &[f64]) -> Vec<f64> {
    let mut order: Vec<(f64, usize)> = x.iter().copied().zip(0..).collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = vec![0.0; x.len()];
    let mut start = 0;
    for run in order.chunk_by(|a, b| a.0.total_cmp(&b.0).is_eq()) {
        let mean = f64_from_usize(2 * start + run.len() - 1) / 2.0;
        for &(_, k) in run {
            if let Some(slot) = out.get_mut(k) {
                *slot = mean;
            }
        }
        start += run.len();
    }
    out
}

/// Spearman's rank correlation.
pub fn spearman(x: &[f64], y: &[f64]) -> Option<f64> {
    let (a, b) = (ranks(x), ranks(y));
    let n = f64_from_usize(a.len().min(b.len()));
    if n < 3.0 {
        return None;
    }
    let mean = (n - 1.0) / 2.0;
    let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
    for (u, v) in a.iter().zip(&b) {
        let (u, v) = (u - mean, v - mean);
        ab += u * v;
        aa += u * u;
        bb += v * v;
    }
    (aa > 0.0 && bb > 0.0).then(|| ab / (aa * bb).sqrt())
}
