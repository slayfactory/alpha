//! TK-1125 retune reducer, part 2 (SPEC § 2 step 1, § 6.7 «no parameter left behind»): the sensitivity of the score S to every axis of the crossed Sobol sample.
//!
//! Owner: «обязательно прогоняй не по одному гиперпараметру а по много сразу тоже» — the effect of ONE axis (the one-hot / level main effect, the tree) is read beside the effect of all axes at once
//! (the joint linear model with the two-way products). Primary (SPEC): the level one-hot effect `eta2` = the share of the variance of S that the levels of ONE axis explain (the first-order Sobol index
//! of a balanced sample) and the importance of a small regression tree (ordinal splits `level <= t`, depth 4, minimum leaf 30); second: the joint linear regression on the standardised level indices,
//! with the 20 largest two-way products. A row is `(levels per axis, S)`; a level < 0 means the axis is inert for the row (E1 / E2 / E4 on an R3 cell) and the row is left out of that axis.

use super::num::{f64_from_usize, usize_from_f64};

pub type SRow<'a> = (&'a [i32], f64);

/// The sensitivity of S to ONE axis.
#[derive(Clone, Debug)]
pub struct AxisSens {
    pub axis: usize,
    pub n: usize,
    pub n_levels: usize,
    /// first-order one-hot effect: variance of S explained by the levels of this axis alone
    pub eta2: f64,
    /// regression-tree importance (share of the total sum of squares)
    pub tree: f64,
    /// standardised coefficient of the level index in the joint linear model
    pub beta: f64,
    pub level_mean: Vec<f64>,
    pub level_n: Vec<usize>,
}

/// One two-way product of the joint linear model.
#[derive(Clone, Debug)]
pub struct PairSens {
    pub a: usize,
    pub b: usize,
    pub beta: f64,
}

#[derive(Clone, Debug, Default)]
pub struct Sens {
    pub axes: Vec<AxisSens>,
    pub pairs: Vec<PairSens>,
    /// rows used by the joint models (all analysed axes active)
    pub n_joint: usize,
    /// R² of the joint linear model (singles and products)
    pub lin_r2: f64,
    /// R² of the singles only
    pub lin_r2_main: f64,
    pub tree_r2: f64,
}

fn level(row: &SRow, axis: usize) -> i32 {
    row.0.get(axis).copied().unwrap_or(-1)
}

fn mean_ss(ys: &[f64]) -> (f64, f64) {
    if ys.is_empty() {
        return (0.0, 0.0);
    }
    let m = ys.iter().sum::<f64>() / f64_from_usize(ys.len());
    (m, ys.iter().map(|y| (y - m) * (y - m)).sum::<f64>())
}

/// Per level: the count and the sum of S (rows of this axis with level >= 0).
fn level_hist<I: Iterator<Item = (f64, i32)>>(it: I) -> Vec<(f64, f64)> {
    let mut h: Vec<(f64, f64)> = Vec::new();
    for (y, l) in it {
        let Ok(l) = usize::try_from(l) else { continue };
        if h.len() <= l {
            h.resize(l + 1, (0.0, 0.0));
        }
        if let Some(c) = h.get_mut(l) {
            c.0 += 1.0;
            c.1 += y;
        }
    }
    h
}

/// The one-hot first-order effect of one axis: (eta2, level means, level counts, rows used).
fn eta2_of(rows: &[SRow], axis: usize) -> (f64, Vec<f64>, Vec<usize>, usize) {
    let used: Vec<(&SRow, i32)> = rows
        .iter()
        .map(|r| (r, level(r, axis)))
        .filter(|(_, l)| *l >= 0)
        .collect();
    let ys: Vec<f64> = used.iter().map(|(r, _)| r.1).collect();
    let (m, ss) = mean_ss(&ys);
    let h = level_hist(used.iter().map(|(r, l)| (r.1, *l)));
    let between: f64 = h
        .iter()
        .filter(|c| c.0 > 0.0)
        .map(|c| {
            let d = c.1 / c.0 - m;
            c.0 * d * d
        })
        .sum();
    let means = h
        .iter()
        .map(|c| if c.0 > 0.0 { c.1 / c.0 } else { f64::NAN })
        .collect();
    let counts = h.iter().map(|c| usize_from_f64(c.0)).collect();
    let e = if ss > 0.0 { between / ss } else { 0.0 };
    (e, means, counts, used.len())
}

/// Greedy regression tree on the ordinal level indices; adds each split's reduction of the sum of squares to `imp` (one slot per analysed axis).
fn grow(
    rows: &[SRow],
    idx: &[usize],
    axes: &[usize],
    depth: usize,
    min_leaf: usize,
    imp: &mut [f64],
) {
    if depth == 0 || idx.len() < 2 * min_leaf {
        return;
    }
    let n = f64_from_usize(idx.len());
    let tot: f64 = idx.iter().filter_map(|&i| rows.get(i)).map(|r| r.1).sum();
    let mut best: Option<(f64, usize, i32)> = None;
    for (ap, &ax) in axes.iter().enumerate() {
        let h = level_hist(
            idx.iter()
                .filter_map(|&i| rows.get(i))
                .map(|r| (r.1, level(r, ax))),
        );
        let (mut cn, mut cs) = (0.0f64, 0.0f64);
        for (t, c) in h.iter().enumerate() {
            cn += c.0;
            cs += c.1;
            let (rn, rs) = (n - cn, tot - cs);
            if cn < f64_from_usize(min_leaf) || rn < f64_from_usize(min_leaf) {
                continue;
            }
            let gain = cs * cs / cn + rs * rs / rn - tot * tot / n;
            if gain > best.map_or(1e-10 * (1.0 + tot * tot / n), |b| b.0) {
                best = Some((gain, ap, i32::try_from(t).unwrap_or(i32::MAX)));
            }
        }
    }
    let Some((gain, ap, thr)) = best else { return };
    if let Some(slot) = imp.get_mut(ap) {
        *slot += gain;
    }
    let ax = axes.get(ap).copied().unwrap_or(0);
    let (left, right): (Vec<usize>, Vec<usize>) = idx
        .iter()
        .copied()
        .partition(|&i| rows.get(i).is_some_and(|r| level(r, ax) <= thr));
    grow(rows, &left, axes, depth - 1, min_leaf, imp);
    grow(rows, &right, axes, depth - 1, min_leaf, imp);
}

/// A standardised column (mean 0, sd 1 over the rows; a constant column is all 0).
fn standardise(v: &mut [f64]) {
    let n = f64_from_usize(v.len().max(1));
    let m = v.iter().sum::<f64>() / n;
    let sd = (v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / n).sqrt();
    for x in v.iter_mut() {
        *x = if sd > 0.0 { (*x - m) / sd } else { 0.0 };
    }
}

/// Cyclic coordinate descent for the standardised least squares: returns the coefficients and the R².
fn lin_fit(cols: &[Vec<f64>], y: &[f64]) -> (Vec<f64>, f64) {
    let n = f64_from_usize(y.len().max(1));
    let mut r: Vec<f64> = y.to_vec();
    let mut beta = vec![0.0f64; cols.len()];
    for _ in 0..200 {
        let mut worst = 0.0f64;
        for (b, x) in beta.iter_mut().zip(cols.iter()) {
            let dot: f64 = x.iter().zip(r.iter()).map(|(a, c)| a * c).sum();
            let new = dot / n + *b;
            let d = new - *b;
            if d != 0.0 {
                for (ri, xi) in r.iter_mut().zip(x.iter()) {
                    *ri -= d * xi;
                }
            }
            worst = worst.max(d.abs());
            *b = new;
        }
        if worst < 1e-10 {
            break;
        }
    }
    let ss: f64 = y.iter().map(|v| v * v).sum();
    let sse: f64 = r.iter().map(|v| v * v).sum();
    (beta, if ss > 0.0 { 1.0 - sse / ss } else { 0.0 })
}

/// The sensitivity of S to `axes` over `rows`: the per-axis one-hot effect on the rows where the axis is active, the tree and the joint linear model on the rows where ALL `axes` are active.
pub fn sensitivity(rows: &[SRow], axes: &[usize], top_pairs: usize) -> Sens {
    let joint: Vec<SRow> = rows
        .iter()
        .filter(|r| axes.iter().all(|&a| level(r, a) >= 0))
        .copied()
        .collect();
    let idx: Vec<usize> = (0..joint.len()).collect();
    let ys: Vec<f64> = joint.iter().map(|r| r.1).collect();
    let (_, yss) = mean_ss(&ys);
    let mut imp = vec![0.0f64; axes.len()];
    grow(&joint, &idx, axes, 4, 30, &mut imp);
    let tree_total: f64 = imp.iter().sum();
    // joint linear model: standardised singles, then the standardised two-way products
    let mut ystd: Vec<f64> = ys.clone();
    standardise(&mut ystd);
    let mut cols: Vec<Vec<f64>> = axes
        .iter()
        .map(|&a| {
            let mut c: Vec<f64> = joint.iter().map(|r| f64::from(level(r, a))).collect();
            standardise(&mut c);
            c
        })
        .collect();
    let n_single = cols.len();
    let singles: Vec<Vec<f64>> = cols.clone();
    let mut pair_ix: Vec<(usize, usize)> = Vec::new();
    for (i, ci) in singles.iter().enumerate() {
        for (j, cj) in singles.iter().enumerate().skip(i + 1) {
            let mut c: Vec<f64> = ci.iter().zip(cj.iter()).map(|(a, b)| a * b).collect();
            standardise(&mut c);
            cols.push(c);
            pair_ix.push((i, j));
        }
    }
    let (beta, r2_all) = if joint.is_empty() {
        (vec![0.0; cols.len()], 0.0)
    } else {
        lin_fit(&cols, &ystd)
    };
    let (_, r2_main) = if joint.is_empty() {
        (Vec::new(), 0.0)
    } else {
        lin_fit(cols.get(..n_single).unwrap_or(&[]), &ystd)
    };
    let mut out = Sens {
        n_joint: joint.len(),
        lin_r2: r2_all,
        lin_r2_main: r2_main,
        tree_r2: if yss > 0.0 { tree_total / yss } else { 0.0 },
        ..Sens::default()
    };
    for (k, &a) in axes.iter().enumerate() {
        let (e, means, counts, used) = eta2_of(rows, a);
        out.axes.push(AxisSens {
            axis: a,
            n: used,
            n_levels: means.len(),
            eta2: e,
            tree: if yss > 0.0 {
                imp.get(k).copied().unwrap_or(0.0) / yss
            } else {
                0.0
            },
            beta: beta.get(k).copied().unwrap_or(0.0),
            level_mean: means,
            level_n: counts,
        });
    }
    let mut pairs: Vec<PairSens> = pair_ix
        .iter()
        .zip(beta.iter().skip(n_single))
        .filter_map(|(&(i, j), &b)| {
            Some(PairSens {
                a: *axes.get(i)?,
                b: *axes.get(j)?,
                beta: b,
            })
        })
        .collect();
    pairs.sort_by(|x, y| y.beta.abs().total_cmp(&x.beta.abs()));
    pairs.truncate(top_pairs);
    out.pairs = pairs;
    out
}
