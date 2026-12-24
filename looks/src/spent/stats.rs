//! The test of H-541: thirds of a mark's rank inside month and side, `behind` and the depth held, each cell's own level taken out; a
//! band of no knowledge by whole coins and two bootstrap bands.

use super::{below, n, FIRST_DAY};
use std::collections::BTreeMap;

/// One lot as the statistics see it.
pub(crate) struct Item<'a> {
    pub(crate) coin: &'a str,
    /// the order, the same in every grid
    pub(crate) event: (u32, i64),
    pub(crate) day: i64,
    /// (month, side): ranks and deals stay inside
    pub(crate) deal: (usize, usize),
    /// (side, set, blow class, time to the fill, month)
    pub(crate) cell: (usize, usize, usize, usize, usize),
    pub(crate) x: f64,
    pub(crate) behind: f64,
    pub(crate) depth: f64,
    pub(crate) y: f64,
}

#[derive(Clone, Copy)]
pub(crate) struct Reading {
    /// lots of all grids
    pub(crate) lots: f64,
    pub(crate) mean: f64,
    pub(crate) held: f64,
    pub(crate) placebo: f64,
    pub(crate) sd: f64,
    /// 2.5 and 97.5 of the deals
    pub(crate) null: (f64, f64),
    pub(crate) less: f64,
    pub(crate) lo: f64,
    pub(crate) hi: f64,
    pub(crate) by: &'static str,
    pub(crate) p: f64,
}

/// Mid-ranks in (0, 1) of every value among all.
fn ranks(x: &[f64]) -> Vec<f64> {
    let mut s = x.to_vec();
    s.sort_by(f64::total_cmp);
    x.iter()
        .map(|v| {
            let under = s.partition_point(|y| y.total_cmp(v).is_lt());
            let upto = s.partition_point(|y| y.total_cmp(v).is_le());
            n(under + upto) / 2.0 / n(s.len())
        })
        .collect()
}

/// Mid-ranks inside each group.
pub(crate) fn rank_groups(x: &[f64], group: &[(usize, usize)]) -> Vec<f64> {
    let mut by: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
    for (i, g) in group.iter().enumerate() {
        by.entry(*g).or_default().push(i);
    }
    let mut out = vec![0.5; x.len()];
    for own in by.values() {
        let r = ranks(
            &own.iter()
                .filter_map(|&i| x.get(i).copied())
                .collect::<Vec<_>>(),
        );
        for (&i, r) in own.iter().zip(r) {
            if let Some(o) = out.get_mut(i) {
                *o = r;
            }
        }
    }
    out
}

/// Least squares of `y` on the columns with each cell's own level taken out; `w` = the weight of every lot. A column with no spread has
/// no coefficient (NaN).
fn fit(cell: &[usize], x: &[&[f64]], y: &[f64], w: &[f64]) -> Vec<f64> {
    let p = x.len();
    let cells = cell.iter().max().map_or(0, |m| m + 1);
    let cols: Vec<&[f64]> = x.iter().copied().chain([y]).collect();
    let mut sums = vec![vec![0.0; p + 2]; cells];
    for (i, (&c, &k)) in cell.iter().zip(w).enumerate() {
        let Some(s) = sums.get_mut(c) else { continue };
        let values = cols
            .iter()
            .filter_map(|col| col.get(i).copied())
            .chain([1.0]);
        for (a, v) in s.iter_mut().zip(values) {
            *a += k * v;
        }
    }
    let mut m = vec![vec![0.0; p + 1]; p];
    let mut d = vec![0.0; p + 1];
    for (i, (&c, &k)) in cell.iter().zip(w).enumerate() {
        if k == 0.0 {
            continue;
        }
        let Some(s) = sums.get(c) else { continue };
        let total = s.get(p + 1).copied().unwrap_or(0.0);
        for ((o, col), sum) in d.iter_mut().zip(&cols).zip(s) {
            *o = col.get(i).copied().unwrap_or(0.0) - sum / total;
        }
        for (row, &a) in m.iter_mut().zip(&d) {
            for (o, &b) in row.iter_mut().zip(&d) {
                *o += k * a * b;
            }
        }
    }
    for a in 0..p {
        let pivot = m.get(a).and_then(|r| r.get(a)).copied().unwrap_or(0.0);
        if pivot.abs() < 1e-12 {
            continue;
        }
        let base = m.get(a).cloned().unwrap_or_default();
        for (i, row) in m.iter_mut().enumerate() {
            if i != a {
                let k = row.get(a).copied().unwrap_or(0.0) / pivot;
                for (o, b) in row.iter_mut().zip(&base) {
                    *o -= k * b;
                }
            }
        }
    }
    m.iter()
        .enumerate()
        .map(|(a, row)| {
            let pivot = row.get(a).copied().unwrap_or(0.0);
            if pivot.abs() < 1e-12 {
                f64::NAN
            } else {
                row.get(p).copied().unwrap_or(f64::NAN) / pivot
            }
        })
        .collect()
}

pub(crate) fn rank_corr(a: &[f64], b: &[f64]) -> f64 {
    let (a, b) = (ranks(a), ranks(b));
    let mean = |v: &[f64]| v.iter().sum::<f64>() / n(v.len());
    let (ma, mb) = (mean(&a), mean(&b));
    let (mut s, mut x, mut y) = (0.0, 0.0, 0.0);
    for (p, q) in a.iter().zip(&b) {
        s += (p - ma) * (q - mb);
        x += (p - ma) * (p - ma);
        y += (q - mb) * (q - mb);
    }
    s / (x * y).sqrt()
}

fn variance(v: &[f64]) -> f64 {
    let m = v.iter().sum::<f64>() / n(v.len());
    v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / n(v.len().saturating_sub(1))
}

/// (the part of the ranked `x` the two ranked columns say, what is left)
fn split(x: &[f64], a: &[f64], b: &[f64]) -> (Vec<f64>, Vec<f64>) {
    let c = fit(&vec![0; x.len()], &[a, b], x, &vec![1.0; x.len()]);
    let (ka, kb) = (
        c.first().copied().unwrap_or(0.0),
        c.get(1).copied().unwrap_or(0.0),
    );
    let said: Vec<f64> = a.iter().zip(b).map(|(a, b)| ka * a + kb * b).collect();
    let left = x.iter().zip(&said).map(|(x, s)| x - s).collect();
    (said, left)
}

/// The share of the ranks' spread of `x` left after `a` and `b`.
pub(super) fn left(x: &[f64], a: &[f64], b: &[f64]) -> f64 {
    let r = ranks(x);
    let (_, rest) = split(&r, &ranks(a), &ranks(b));
    variance(&rest) / variance(&r)
}

struct Frame {
    cell: Vec<usize>,
    group: Vec<(usize, usize)>,
    behind: Vec<f64>,
    depth: Vec<f64>,
    y: Vec<f64>,
    slope: bool,
}

impl Frame {
    /// The columns of the mark's ranks: the two thirds, or the rank itself for a slope.
    fn columns(&self, rank: &[f64]) -> Vec<Vec<f64>> {
        if self.slope {
            vec![rank.to_vec()]
        } else {
            vec![
                rank.iter()
                    .map(|&r| f64::from(u8::from(r <= 1.0 / 3.0)))
                    .collect(),
                rank.iter()
                    .map(|&r| f64::from(u8::from(r > 2.0 / 3.0)))
                    .collect(),
            ]
        }
    }

    /// Upper third less lower, or the slope over the same span.
    fn stat(&self, mark: &[Vec<f64>], w: &[f64]) -> f64 {
        let x: Vec<&[f64]> = mark
            .iter()
            .map(Vec::as_slice)
            .chain([self.behind.as_slice(), self.depth.as_slice()])
            .collect();
        let c = fit(&self.cell, &x, &self.y, w);
        let first = c.first().copied().unwrap_or(f64::NAN);
        if self.slope {
            first * 2.0 / 3.0
        } else {
            c.get(1).copied().unwrap_or(f64::NAN) - first
        }
    }
}

type Deals = Vec<Vec<Vec<Vec<usize>>>>;

/// group -> coin -> event -> its lots
fn deals_of(v: &[Item]) -> Deals {
    type Coins<'a> = BTreeMap<&'a str, BTreeMap<(u32, i64), Vec<usize>>>;
    let mut g: BTreeMap<(usize, usize), Coins> = BTreeMap::new();
    for (i, l) in v.iter().enumerate() {
        g.entry(l.deal)
            .or_default()
            .entry(l.coin)
            .or_default()
            .entry(l.event)
            .or_default()
            .push(i);
    }
    g.into_values()
        .map(|coins| {
            coins
                .into_values()
                .map(|events| events.into_values().collect())
                .collect()
        })
        .collect()
}

/// Every coin of a group takes another coin's left part, event by event; the lots of one event stay together.
fn deal(deals: &Deals, left: &[f64], state: &mut u64) -> Vec<f64> {
    let mut out = left.to_vec();
    for coins in deals {
        let mut from: Vec<usize> = (0..coins.len()).collect();
        for i in (1..from.len()).rev() {
            from.swap(i, below(state, i + 1));
        }
        for (to, &donor) in coins.iter().zip(&from) {
            let Some(own) = coins.get(donor) else {
                continue;
            };
            for (k, event) in to.iter().enumerate() {
                let Some(&value) = own
                    .get(k % own.len().max(1))
                    .and_then(|e| e.first())
                    .and_then(|&j| left.get(j))
                else {
                    continue;
                };
                for &i in event {
                    if let Some(o) = out.get_mut(i) {
                        *o = value;
                    }
                }
            }
        }
    }
    out
}

fn quantile(sorted: &[f64], q: usize) -> f64 {
    sorted
        .get(sorted.len().saturating_sub(1) * q / 1000)
        .copied()
        .unwrap_or(f64::NAN)
}

fn frame_of(v: &[Item], slope: bool) -> Frame {
    let mut cells: BTreeMap<(usize, usize, usize, usize, usize), usize> = BTreeMap::new();
    let cell: Vec<usize> = v
        .iter()
        .map(|l| {
            let next = cells.len();
            *cells.entry(l.cell).or_insert(next)
        })
        .collect();
    let group: Vec<(usize, usize)> = v.iter().map(|l| l.deal).collect();
    let col = |g: fn(&Item) -> f64| v.iter().map(g).collect::<Vec<f64>>();
    Frame {
        behind: rank_groups(&col(|l| l.behind), &group),
        depth: rank_groups(&col(|l| l.depth), &group),
        y: col(|l| l.y),
        cell,
        group,
        slope,
    }
}

/// The statistic over marks that know nothing: what `behind` and the depth say of the mark's rank, plus another coin's rest.
fn dealt_null(v: &[Item], frame: &Frame, rank: &[f64], deals: usize) -> Vec<f64> {
    let ones = vec![1.0; v.len()];
    let (said, rest) = split(rank, &frame.behind, &frame.depth);
    let groups = deals_of(v);
    let mut state = 541u64;
    (0..deals)
        .map(|_| {
            let other = deal(&groups, &rest, &mut state);
            let fake: Vec<f64> = said.iter().zip(&other).map(|(s, e)| s + e).collect();
            frame.stat(&frame.columns(&rank_groups(&fake, &frame.group)), &ones)
        })
        .filter(|e| e.is_finite())
        .collect()
}

/// The sd of the statistic over dealt marks only: the mark itself is never put beside the outcome.
pub(crate) fn noise(v: &[Item], deals: usize) -> f64 {
    let frame = frame_of(v, false);
    let rank = rank_groups(&v.iter().map(|l| l.x).collect::<Vec<_>>(), &frame.group);
    variance(&dealt_null(v, &frame, &rank, deals)).sqrt()
}

pub(crate) fn reading(v: &[Item], slope: bool, deals: usize, draws: usize) -> Option<Reading> {
    if v.len() < 24 {
        return None;
    }
    let frame = frame_of(v, slope);
    let rank = rank_groups(&v.iter().map(|l| l.x).collect::<Vec<_>>(), &frame.group);
    let mark = frame.columns(&rank);
    let ones = vec![1.0; v.len()];
    let held = frame.stat(&mark, &ones);
    let mut null = dealt_null(v, &frame, &rank, deals);
    null.sort_by(f64::total_cmp);
    let placebo = null.iter().sum::<f64>() / n(null.len());
    let less = held - placebo;
    let far = null
        .iter()
        .filter(|&&e| (e - placebo).abs() >= less.abs())
        .count();
    let mut band = (f64::NAN, f64::NAN, "-");
    for blocks in [true, false] {
        let mut seen: BTreeMap<(&str, i64), usize> = BTreeMap::new();
        let id: Vec<usize> = v
            .iter()
            .map(|l| {
                let key = if blocks {
                    ("", (l.day - FIRST_DAY).div_euclid(3))
                } else {
                    (l.coin, l.day)
                };
                let next = seen.len();
                *seen.entry(key).or_insert(next)
            })
            .collect();
        let k = seen.len();
        let mut state = 1u64;
        let mut got: Vec<f64> = (0..draws)
            .map(|_| {
                let mut c = vec![0.0; k];
                for _ in 0..k {
                    if let Some(o) = c.get_mut(below(&mut state, k)) {
                        *o += 1.0;
                    }
                }
                let w: Vec<f64> = id
                    .iter()
                    .map(|&i| c.get(i).copied().unwrap_or(0.0))
                    .collect();
                frame.stat(&mark, &w) - placebo
            })
            .filter(|e| e.is_finite())
            .collect();
        got.sort_by(f64::total_cmp);
        let (lo, hi) = (quantile(&got, 25), quantile(&got, 975));
        if band.0.is_nan() || hi - lo > band.1 - band.0 {
            band = (lo, hi, if blocks { "3day_blocks" } else { "coin_days" });
        }
    }
    Some(Reading {
        lots: n(v.len()),
        mean: frame.y.iter().sum::<f64>() / n(v.len()),
        held,
        placebo,
        sd: variance(&null).sqrt(),
        null: (quantile(&null, 25), quantile(&null, 975)),
        less,
        lo: band.0,
        hi: band.1,
        by: band.2,
        p: n(far + 1) / n(null.len() + 1),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cell_s_own_level_is_taken_out() {
        let cell = [0, 0, 1, 1];
        let x = [0.0, 1.0, 0.0, 1.0];
        let y = [1.0, 3.0, 10.0, 12.0];
        let c = fit(&cell, &[&x], &y, &[1.0; 4]);
        assert!((c.first().copied().unwrap_or(0.0) - 2.0).abs() < 1e-12);
    }
}
