//! H-634: ridge on ranks, the small boosted tree set beside it, and the rank correlation with its shuffles.

use alpha::wickwalk::num::f64_from_i64;

use super::signs::{Signs, N};
use crate::assembly::levers::Rng;

/// The penalties tried, one chosen by leaving one month out inside the training range.
pub const PENALTIES: [f64; 8] = [1.0, 3.0, 10.0, 30.0, 100.0, 300.0, 1_000.0, 3_000.0];
const TREES: usize = 100;
const RATE: f64 = 0.05;
/// The thresholds a tree may split a rank column at.
const CUTS: i64 = 19;

fn count(n: usize) -> f64 {
    f64_from_i64(i64::try_from(n).unwrap_or(0))
}

/// One stick as the model reads it.
pub struct Sample {
    pub x: Signs,
    /// the mean clipped R of its lots
    pub r: f64,
    pub month: u32,
}

/// The training sticks' values of each column, sorted: a value's place among them, -0.5 .. 0.5; blank = 0.
pub struct Ranks([Vec<f64>; N]);

impl Ranks {
    pub fn fit(train: &[&Sample]) -> Self {
        Ranks(std::array::from_fn(|k| {
            let mut v: Vec<f64> = train
                .iter()
                .filter_map(|s| s.x.get(k).copied().flatten())
                .collect();
            v.sort_by(f64::total_cmp);
            v
        }))
    }

    pub fn of(&self, x: &Signs) -> [f64; N] {
        std::array::from_fn(|k| {
            let (Some(Some(v)), Some(col)) = (x.get(k), self.0.get(k)) else {
                return 0.0;
            };
            if col.is_empty() {
                return 0.0;
            }
            let below = col.partition_point(|a| a < v);
            let upto = col.partition_point(|a| a <= v);
            0.5 * count(below + upto) / count(col.len()) - 0.5
        })
    }
}

/// Solves `a w = b`, `a` symmetric positive.
fn solve(mut a: [[f64; N]; N], mut b: [f64; N]) -> [f64; N] {
    for k in 0..N {
        let pivot = a.get(k).and_then(|r| r.get(k)).copied().unwrap_or(1.0);
        let row = a.get(k).copied().unwrap_or([0.0; N]);
        let rhs = b.get(k).copied().unwrap_or(0.0);
        for (r, y) in a.iter_mut().zip(b.iter_mut()).skip(k + 1) {
            let f = r.get(k).copied().unwrap_or(0.0) / pivot;
            for (v, &p) in r.iter_mut().zip(&row) {
                *v -= f * p;
            }
            *y -= f * rhs;
        }
    }
    let mut w = [0.0; N];
    for k in (0..N).rev() {
        let row = a.get(k).copied().unwrap_or([0.0; N]);
        let done: f64 = row.iter().zip(&w).skip(k + 1).map(|(r, w)| r * w).sum();
        let pivot = row.get(k).copied().unwrap_or(1.0);
        if let Some(x) = w.get_mut(k) {
            *x = (b.get(k).copied().unwrap_or(0.0) - done) / pivot;
        }
    }
    w
}

/// A fitted ridge; `drop` = the column left out.
pub struct Ridge {
    pub ranks: Ranks,
    pub mean: f64,
    pub w: [f64; N],
    pub penalty: f64,
}

fn ridge(train: &[&Sample], penalty: f64, drop: Option<usize>) -> (Ranks, f64, [f64; N]) {
    let ranks = Ranks::fit(train);
    let mean = train.iter().map(|s| s.r).sum::<f64>() / count(train.len()).max(1.0);
    let mut a = [[0.0; N]; N];
    let mut b = [0.0; N];
    for s in train {
        let mut x = ranks.of(&s.x);
        if let Some(v) = drop.and_then(|d| x.get_mut(d)) {
            *v = 0.0;
        }
        for ((row, y), &xi) in a.iter_mut().zip(b.iter_mut()).zip(&x) {
            for (v, &xj) in row.iter_mut().zip(&x) {
                *v += xi * xj;
            }
            *y += xi * (s.r - mean);
        }
    }
    for (k, row) in a.iter_mut().enumerate() {
        if let Some(v) = row.get_mut(k) {
            *v += penalty;
        }
    }
    (ranks, mean, solve(a, b))
}

fn at(mean: f64, w: &[f64; N], x: &[f64; N]) -> f64 {
    mean + w.iter().zip(x).map(|(w, x)| w * x).sum::<f64>()
}

impl Ridge {
    /// The penalty of the least squared error on the months left out, then the fit on all of `train`.
    pub fn fit(train: &[&Sample], drop: Option<usize>) -> Self {
        let mut months: Vec<u32> = train.iter().map(|s| s.month).collect();
        months.sort_unstable();
        months.dedup();
        let mut best = (f64::INFINITY, PENALTIES[0]);
        for p in PENALTIES {
            let mut error = 0.0;
            for &m in &months {
                let inside: Vec<&Sample> = train.iter().copied().filter(|s| s.month != m).collect();
                let (ranks, mean, w) = ridge(&inside, p, drop);
                for s in train.iter().filter(|s| s.month == m) {
                    let mut x = ranks.of(&s.x);
                    if let Some(v) = drop.and_then(|d| x.get_mut(d)) {
                        *v = 0.0;
                    }
                    error += (at(mean, &w, &x) - s.r).powi(2);
                }
            }
            if error < best.0 {
                best = (error, p);
            }
        }
        let (ranks, mean, w) = ridge(train, best.1, drop);
        Ridge {
            ranks,
            mean,
            w,
            penalty: best.1,
        }
    }

    pub fn score(&self, x: &Signs) -> f64 {
        at(self.mean, &self.w, &self.ranks.of(x))
    }
}

#[derive(Clone, Copy, Default)]
struct Split {
    column: usize,
    cut: f64,
}

/// A tree of depth 2: the root, its two children, four leaves.
struct Tree {
    root: Split,
    child: [Split; 2],
    leaf: [f64; 4],
}

/// The split of the rows with the most squared error taken off.
fn split(x: &[[f64; N]], left: &[usize], y: &[f64]) -> Split {
    let total: f64 = left.iter().filter_map(|&i| y.get(i)).sum();
    let n = count(left.len());
    let mut best = (f64::NEG_INFINITY, Split::default());
    for column in 0..N {
        for c in 0..CUTS {
            let cut = f64_from_i64(c - CUTS / 2) / f64_from_i64(CUTS + 1);
            let (mut sum, mut under) = (0.0, 0_usize);
            for &i in left {
                if x.get(i)
                    .and_then(|r| r.get(column))
                    .is_some_and(|&v| v <= cut)
                {
                    sum += y.get(i).copied().unwrap_or(0.0);
                    under += 1;
                }
            }
            if under == 0 || under == left.len() {
                continue;
            }
            let a = count(under);
            let gain = sum * sum / a + (total - sum) * (total - sum) / (n - a);
            if gain > best.0 {
                best = (gain, Split { column, cut });
            }
        }
    }
    best.1
}

fn under(x: &[f64; N], s: Split) -> bool {
    x.get(s.column).is_some_and(|&v| v <= s.cut)
}

impl Tree {
    fn leaf_of(&self, x: &[f64; N]) -> usize {
        let side = usize::from(!under(x, self.root));
        let child = self.child.get(side).copied().unwrap_or_default();
        2 * side + usize::from(!under(x, child))
    }
}

/// Gradient boosting on the ranks, squared loss.
pub struct Trees {
    ranks: Ranks,
    mean: f64,
    trees: Vec<Tree>,
}

impl Trees {
    pub fn fit(train: &[&Sample]) -> Self {
        let ranks = Ranks::fit(train);
        let x: Vec<[f64; N]> = train.iter().map(|s| ranks.of(&s.x)).collect();
        let mean = train.iter().map(|s| s.r).sum::<f64>() / count(train.len()).max(1.0);
        let mut y: Vec<f64> = train.iter().map(|s| s.r - mean).collect();
        let all: Vec<usize> = (0..x.len()).collect();
        let mut trees = Vec::with_capacity(TREES);
        for _ in 0..TREES {
            let root = split(&x, &all, &y);
            let (l, r): (Vec<usize>, Vec<usize>) = all
                .iter()
                .partition(|&&i| x.get(i).is_some_and(|x| under(x, root)));
            let mut tree = Tree {
                root,
                child: [split(&x, &l, &y), split(&x, &r, &y)],
                leaf: [0.0; 4],
            };
            let mut sum = [0.0; 4];
            let mut n = [0_usize; 4];
            let leaves: Vec<usize> = x.iter().map(|x| tree.leaf_of(x)).collect();
            for (&k, &v) in leaves.iter().zip(&y) {
                if let (Some(s), Some(c)) = (sum.get_mut(k), n.get_mut(k)) {
                    *s += v;
                    *c += 1;
                }
            }
            for ((leaf, &s), &c) in tree.leaf.iter_mut().zip(&sum).zip(&n) {
                *leaf = if c == 0 { 0.0 } else { RATE * s / count(c) };
            }
            for (v, &k) in y.iter_mut().zip(&leaves) {
                *v -= tree.leaf.get(k).copied().unwrap_or(0.0);
            }
            trees.push(tree);
        }
        Trees { ranks, mean, trees }
    }

    pub fn score(&self, x: &Signs) -> f64 {
        let x = self.ranks.of(x);
        self.mean
            + self
                .trees
                .iter()
                .map(|t| t.leaf.get(t.leaf_of(&x)).copied().unwrap_or(0.0))
                .sum::<f64>()
    }
}

/// The place of each value, 1-based, ties at their mean place.
pub fn places(v: &[f64]) -> Vec<f64> {
    let mut order: Vec<usize> = (0..v.len()).collect();
    order.sort_by(|&a, &b| {
        v.get(a)
            .copied()
            .unwrap_or(0.0)
            .total_cmp(&v.get(b).copied().unwrap_or(0.0))
    });
    let mut out = vec![0.0; v.len()];
    let mut from = 0;
    while from < order.len() {
        let value = order.get(from).and_then(|&i| v.get(i)).copied();
        let mut to = from + 1;
        while order
            .get(to)
            .and_then(|&i| v.get(i))
            .is_some_and(|x| value.is_some_and(|y| x.total_cmp(&y).is_eq()))
        {
            to += 1;
        }
        let mean = count(from + to + 1) / 2.0;
        for &i in order.iter().take(to).skip(from) {
            if let Some(o) = out.get_mut(i) {
                *o = mean;
            }
        }
        from = to;
    }
    out
}

fn pearson(a: &[f64], b: &[f64]) -> f64 {
    let n = count(a.len()).max(1.0);
    let (ma, mb) = (a.iter().sum::<f64>() / n, b.iter().sum::<f64>() / n);
    let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
    for (x, y) in a.iter().zip(b) {
        ab += (x - ma) * (y - mb);
        aa += (x - ma) * (x - ma);
        bb += (y - mb) * (y - mb);
    }
    if aa <= 0.0 || bb <= 0.0 {
        0.0
    } else {
        ab / (aa * bb).sqrt()
    }
}

pub fn spearman(a: &[f64], b: &[f64]) -> f64 {
    pearson(&places(a), &places(b))
}

pub fn shuffle<T>(v: &mut [T], rng: &mut Rng) {
    for k in (1..v.len()).rev() {
        let j = rng.below(k + 1);
        v.swap(k, j);
    }
}

/// The correlation of `score` with `r`, and the share of `draws` shuffles of `r` among the sticks of one `side` under it.
pub fn against_shuffles(
    score: &[f64],
    r: &[f64],
    side: &[i8],
    draws: usize,
    seed: u64,
) -> (f64, f64) {
    let (a, mut b) = (places(score), places(r));
    let real = pearson(&a, &b);
    let groups: Vec<Vec<usize>> = [1_i8, -1]
        .iter()
        .map(|&s| {
            side.iter()
                .enumerate()
                .filter(|(_, &x)| x == s)
                .map(|(i, _)| i)
                .collect()
        })
        .collect();
    let mut rng = Rng(seed);
    let mut under = 0;
    for _ in 0..draws {
        for g in &groups {
            let mut values: Vec<f64> = g.iter().filter_map(|&i| b.get(i).copied()).collect();
            shuffle(&mut values, &mut rng);
            for (&i, &v) in g.iter().zip(&values) {
                if let Some(x) = b.get_mut(i) {
                    *x = v;
                }
            }
        }
        under += usize::from(pearson(&a, &b) < real);
    }
    (real, count(under) / count(draws).max(1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(first: Option<f64>, r: f64) -> Sample {
        let mut x: Signs = [None; N];
        x[0] = first;
        Sample { x, r, month: 2 }
    }

    /// Four values of one column: their places are -3/8, -1/8, 1/8, 3/8, a blank is in the middle.
    #[test]
    fn ranks_are_places_among_the_training_values() {
        let set = [3.0, 1.0, 4.0, 2.0].map(|v| sample(Some(v), 0.0));
        let ranks = Ranks::fit(&set.iter().collect::<Vec<_>>());
        for (v, place) in [
            (1.0, -0.375),
            (2.0, -0.125),
            (4.0, 0.375),
            (9.0, 0.5),
            (0.0, -0.5),
        ] {
            assert!((ranks.of(&sample(Some(v), 0.0).x)[0] - place).abs() < 1e-12);
        }
        assert!(ranks.of(&sample(None, 0.0).x)[0].abs() < 1e-12);
    }

    /// One column, R = 1, 2, 3, 4: sum x (R - 2.5) = 1.25, sum x x = 0.3125, so the weight at a penalty of 1 is 1.25 / 1.3125.
    #[test]
    fn ridge_of_one_column_by_hand() {
        let set = [1.0, 2.0, 3.0, 4.0].map(|v| sample(Some(v), v));
        let (_, mean, w) = ridge(&set.iter().collect::<Vec<_>>(), 1.0, None);
        assert!((mean - 2.5).abs() < 1e-12);
        assert!((w[0] - 1.25 / 1.3125).abs() < 1e-12);
        assert!(w.iter().skip(1).all(|v| v.abs() < 1e-12));
    }
}
