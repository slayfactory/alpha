//! The second model of PS-1498: ranks, ridge on the normal equations, three folds by month, shuffles of the labels and the planted check. One side at a time.

use super::gate::median;
use crate::wickentry::retune::natr::Rng;
use crate::wickwalk::num::f64_from_usize;

/// The penalty per training event.
pub const PENALTY: f64 = 0.1;
/// $ at risk a trade, the unit of the label.
pub const RISK_USD: f64 = 5.0;

/// One event of one side.
#[derive(Clone, Debug)]
pub struct Item {
    pub month: usize,
    pub bin: usize,
    pub usd: f64,
    pub f: Vec<Option<f64>>,
}

#[must_use]
pub fn label(usd: f64) -> f64 {
    (usd / RISK_USD).clamp(-1.5, 3.0)
}

/// One fold with everything that does not depend on the labels.
struct Fold {
    train: Vec<usize>,
    test: Vec<usize>,
    /// ranks of the training and the read events, row by row, minus the training means
    x: Vec<f64>,
    z: Vec<f64>,
    /// Cholesky factor of x'x + penalty
    l: Vec<f64>,
    n: usize,
}

/// The three folds of one side.
pub struct Design {
    folds: Vec<Fold>,
    /// training values replaced by the median, over the folds
    pub imputed: usize,
}

/// The share of the sorted training values below `v`, a tie counted half.
fn rank_of(sorted: &[f64], v: f64) -> f64 {
    let lo = sorted.partition_point(|&x| x < v);
    let hi = sorted.partition_point(|&x| x <= v);
    f64_from_usize(lo + hi) / 2.0 / f64_from_usize(sorted.len().max(1))
}

/// Cholesky of the symmetric positive `a` (`n` x `n`), lower factor.
fn cholesky(a: &[f64], n: usize) -> Vec<f64> {
    let mut l = vec![0.0; n * n];
    for i in 0..n {
        for j in 0..=i {
            let dot: f64 = (0..j).map(|k| at(&l, i * n + k) * at(&l, j * n + k)).sum();
            let s = at(a, i * n + j) - dot;
            let v = if i == j {
                s.max(1e-12).sqrt()
            } else {
                s / at(&l, j * n + j)
            };
            set(&mut l, i * n + j, v);
        }
    }
    l
}

fn at(v: &[f64], k: usize) -> f64 {
    v.get(k).copied().unwrap_or(0.0)
}

fn set(v: &mut [f64], k: usize, x: f64) {
    if let Some(slot) = v.get_mut(k) {
        *slot = x;
    }
}

/// `l l' w = b`.
fn solve(l: &[f64], n: usize, b: &[f64]) -> Vec<f64> {
    let mut w = b.to_vec();
    for i in 0..n {
        let dot: f64 = (0..i).map(|k| at(l, i * n + k) * at(&w, k)).sum();
        let v = (at(&w, i) - dot) / at(l, i * n + i);
        set(&mut w, i, v);
    }
    for i in (0..n).rev() {
        let dot: f64 = (i + 1..n).map(|k| at(l, k * n + i) * at(&w, k)).sum();
        let v = (at(&w, i) - dot) / at(l, i * n + i);
        set(&mut w, i, v);
    }
    w
}

impl Design {
    #[must_use]
    pub fn new(items: &[Item]) -> Design {
        Design::folds(items, &[(&[1, 2], 0), (&[0, 2], 1), (&[0, 1], 2)])
    }

    /// Only months already gone teach: November by October, December by October and November.
    #[must_use]
    pub fn honest(items: &[Item]) -> Design {
        Design::folds(items, &[(&[0], 1), (&[0, 1], 2)])
    }

    /// One fold a `(months that teach, month that is read)`.
    fn folds(items: &[Item], months: &[(&[usize], usize)]) -> Design {
        let n = items.first().map_or(0, |x| x.f.len());
        let mut imputed = 0;
        let folds = months
            .iter()
            .map(|&(teach, month)| {
                let train: Vec<usize> = (0..items.len())
                    .filter(|&k| items.get(k).is_some_and(|x| teach.contains(&x.month)))
                    .collect();
                let test: Vec<usize> = (0..items.len())
                    .filter(|&k| items.get(k).is_some_and(|x| x.month == month))
                    .collect();
                let value =
                    |k: usize, c: usize| items.get(k).and_then(|x| x.f.get(c).copied().flatten());
                let mut x = vec![0.0; train.len() * n];
                let mut z = vec![0.0; test.len() * n];
                for c in 0..n {
                    let mut known: Vec<f64> = train.iter().filter_map(|&k| value(k, c)).collect();
                    let mid = median(&mut known);
                    let mid = if mid.is_nan() { 0.0 } else { mid };
                    imputed += train.len() - known.len();
                    let mut sorted: Vec<f64> =
                        train.iter().map(|&k| value(k, c).unwrap_or(mid)).collect();
                    sorted.sort_by(f64::total_cmp);
                    let ranked = |k: usize| rank_of(&sorted, value(k, c).unwrap_or(mid));
                    let mean = train.iter().map(|&k| ranked(k)).sum::<f64>()
                        / f64_from_usize(train.len().max(1));
                    for (rows, ids) in [(&mut x, &train), (&mut z, &test)] {
                        for (r, &k) in ids.iter().enumerate() {
                            set(rows, r * n + c, ranked(k) - mean);
                        }
                    }
                }
                let mut a = vec![0.0; n * n];
                for row in x.chunks_exact(n.max(1)) {
                    for (i, p) in row.iter().enumerate() {
                        for (j, q) in row.iter().enumerate() {
                            let k = i * n + j;
                            let v = at(&a, k) + p * q;
                            set(&mut a, k, v);
                        }
                    }
                }
                for i in 0..n {
                    let k = i * n + i;
                    let v = at(&a, k) + PENALTY * f64_from_usize(train.len());
                    set(&mut a, k, v);
                }
                Fold {
                    l: cholesky(&a, n),
                    train,
                    test,
                    x,
                    z,
                    n,
                }
            })
            .collect();
        Design { folds, imputed }
    }

    /// Fit on two months, apply to the third: the events taken, those whose prediction lies in the best third of the training predictions.
    /// The intercept is left out of both sides of the comparison: it moves the predictions and the cut alike.
    #[must_use]
    pub fn take(&self, labels: &[f64]) -> Vec<bool> {
        let mut taken = vec![false; labels.len()];
        for fold in &self.folds {
            let n = fold.n;
            if fold.train.is_empty() || n == 0 {
                continue;
            }
            let y = |k: usize| at(labels, k);
            let mean =
                fold.train.iter().map(|&k| y(k)).sum::<f64>() / f64_from_usize(fold.train.len());
            let mut b = vec![0.0; n];
            for (row, &k) in fold.x.chunks_exact(n).zip(&fold.train) {
                let d = y(k) - mean;
                for (slot, v) in b.iter_mut().zip(row) {
                    *slot += v * d;
                }
            }
            let w = solve(&fold.l, n, &b);
            let predict = |row: &[f64]| row.iter().zip(&w).map(|(a, b)| a * b).sum::<f64>();
            let mut own: Vec<f64> = fold.x.chunks_exact(n).map(predict).collect();
            let cut = best_third_cut(&mut own);
            for (row, &k) in fold.z.chunks_exact(n).zip(&fold.test) {
                if let Some(slot) = taken.get_mut(k) {
                    *slot = predict(row) >= cut;
                }
            }
        }
        taken
    }
}

/// The lowest value of the best third (a third rounded up).
pub fn best_third_cut(values: &mut [f64]) -> f64 {
    let k = values.len().div_ceil(3);
    if k == 0 {
        return f64::INFINITY;
    }
    let (_, cut, _) = values.select_nth_unstable_by(k - 1, |a, b| b.total_cmp(a));
    *cut
}

#[must_use]
pub fn sum_taken(items: &[Item], taken: &[bool]) -> f64 {
    items
        .iter()
        .zip(taken)
        .filter_map(|(x, &t)| t.then_some(x.usd))
        .sum()
}

/// The events of each (month, size bin): labels are shuffled inside them.
#[must_use]
pub fn strata(items: &[Item]) -> Vec<Vec<usize>> {
    let mut out = vec![Vec::new(); 9];
    for (k, x) in items.iter().enumerate() {
        if let Some(s) = out.get_mut(x.month * 3 + x.bin) {
            s.push(k);
        }
    }
    out.retain(|s| !s.is_empty());
    out
}

/// The $ of the items moved about inside each stratum.
#[must_use]
pub fn shuffled(usd: &[f64], strata: &[Vec<usize>], rng: &mut Rng) -> Vec<f64> {
    let mut out = usd.to_vec();
    for s in strata {
        for k in (1..s.len()).rev() {
            if let (Some(&a), Some(&b)) = (s.get(k), s.get(rng.below(k + 1))) {
                out.swap(a, b);
            }
        }
    }
    out
}

/// The share of shuffles (the observed one counted) whose sum of the taken events is as high as with these $.
#[must_use]
pub fn chance(
    design: &Design,
    usd: &[f64],
    strata: &[Vec<usize>],
    shuffles: usize,
    rng: &mut Rng,
) -> f64 {
    let sum = |u: &[f64]| {
        let y: Vec<f64> = u.iter().map(|&x| label(x)).collect();
        u.iter()
            .zip(design.take(&y))
            .filter_map(|(x, t)| t.then_some(*x))
            .sum::<f64>()
    };
    let seen = sum(usd);
    let high = (0..shuffles)
        .filter(|_| sum(&shuffled(usd, strata, rng)) >= seen - 1e-9)
        .count();
    f64_from_usize(high + 1) / f64_from_usize(shuffles + 1)
}

/// Shuffle, then `diff` R between the halves of feature `by` (half added to the upper, half taken from the lower).
#[must_use]
pub fn plant(
    items: &[Item],
    by: usize,
    diff: f64,
    strata: &[Vec<usize>],
    rng: &mut Rng,
) -> Vec<f64> {
    let usd: Vec<f64> = items.iter().map(|x| x.usd).collect();
    let value = |x: &Item| x.f.get(by).copied().flatten();
    let mut known: Vec<f64> = items.iter().filter_map(value).collect();
    let mid = median(&mut known);
    shuffled(&usd, strata, rng)
        .into_iter()
        .zip(items)
        .map(|(u, x)| {
            let half = if value(x).unwrap_or(mid) > mid {
                0.5
            } else {
                -0.5
            };
            u + half * diff * RISK_USD
        })
        .collect()
}
