//! Question 2's statistic and its zero: the mean of y in crossed rows less the same in rows not crossed, inside groups, and the same with
//! every cluster's grid (or level) moved by its own dealt shift.

use super::rows::{on_grid, on_level};
use alpha::wickwalk::num::{f64_from_usize, usize_from_f64};
use anyhow::Result;

pub const DEALS: usize = 1_000;

/// What must lie inside the way for the row to be «crossed».
#[derive(Clone, Copy, Debug)]
pub enum What {
    /// a grid of this step, moved over a whole step
    Grid(i64),
    /// one price, moved by a dealt part of `range`, half down and half up
    Level { level: i64, range: i64 },
}

#[derive(Clone, Copy, Debug)]
pub struct Item {
    pub group: u32,
    /// coin and day, and coin alone: what a shift is dealt to
    pub cluster: u64,
    pub coin: u64,
    pub up: bool,
    pub end: i64,
    pub way: i64,
    pub what: What,
    /// y in the wave's window and in the later one
    pub y: [f64; 2],
}

/// A part of `0..n` by the 64 dealt bits.
fn part(bits: u64, n: i64) -> i64 {
    let n = u128::try_from(n.max(1)).unwrap_or(1);
    i64::try_from((u128::from(bits) * n) >> 64).unwrap_or(0)
}

impl Item {
    /// `draw` = the dealt bits of the row's cluster, `None` = the true grid or level.
    pub fn crossed(&self, draw: Option<u64>) -> bool {
        match self.what {
            What::Grid(step) => {
                let shift = draw.map_or(0, |b| part(b, step));
                on_grid(self.up, self.end, self.way, step, shift)
            }
            What::Level { level, range } => {
                let shift = draw.map_or(0, |b| part(b, range + 1) - range / 2);
                on_level(self.up, self.end, self.way, level + shift)
            }
        }
    }
}

/// The groups' differences, weighted by `n1 * n0 / (n1 + n0)`: one number a window.
pub fn statistic(items: &[Item], groups: usize, draw: impl Fn(&Item) -> Option<u64>) -> [f64; 2] {
    // [not crossed, crossed] x (sum of y, sum of the later y, rows)
    let mut acc = vec![[[0.0f64; 3]; 2]; groups];
    for i in items {
        let a = &mut acc[usize_from_f64(f64::from(i.group))][usize::from(i.crossed(draw(i)))];
        a[0] += i.y[0];
        a[1] += i.y[1];
        a[2] += 1.0;
    }
    let (mut sum, mut weight) = ([0.0; 2], 0.0);
    for [no, yes] in acc {
        if no[2] > 0.0 && yes[2] > 0.0 {
            let w = no[2] * yes[2] / (no[2] + yes[2]);
            for k in 0..2 {
                sum[k] += w * (yes[k] / yes[2] - no[k] / no[2]);
            }
            weight += w;
        }
    }
    sum.map(|s| s / weight)
}

/// `DEALS` statistics with a shift dealt to every cluster (`by_coin`: to every coin), each list sorted.
pub fn deals(
    items: &[Item],
    groups: usize,
    by_coin: bool,
    threads: usize,
) -> Result<[Vec<f64>; 2]> {
    let got = crate::markwho::parallel(DEALS, threads, |k| {
        let k = u64::try_from(k).unwrap_or(0);
        statistic(items, groups, |i| {
            let key = if by_coin { i.coin } else { i.cluster };
            Some(super::hash(&[3 + u64::from(by_coin), k, key]))
        })
    })?;
    Ok([0, 1].map(|w| {
        let mut v: Vec<f64> = got.iter().map(|x| x[w]).collect();
        v.sort_by(f64::total_cmp);
        v
    }))
}

pub fn quantile(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() {
        return f64::NAN;
    }
    let at = usize_from_f64((f64_from_usize(sorted.len() - 1) * q).round());
    sorted[at.min(sorted.len() - 1)]
}

/// The statistic against its zero.
#[derive(Clone, Copy, Debug)]
pub struct Read {
    pub raw: f64,
    /// the statistic less the mean of the deals
    pub size: f64,
    pub lo: f64,
    pub hi: f64,
    /// deals under the statistic, of the wider zero
    pub under: usize,
    /// the wider zero is the one a coin
    pub by_coin: bool,
}

/// The wider of the two zeros (by the width of its middle 95 %) reads the statistic.
pub fn read(raw: f64, by_cluster: &[f64], by_coin: &[f64]) -> Read {
    let width = |v: &[f64]| quantile(v, 0.975) - quantile(v, 0.025);
    let coin = width(by_coin) > width(by_cluster);
    let z = if coin { by_coin } else { by_cluster };
    let mean = z.iter().sum::<f64>() / f64_from_usize(z.len());
    Read {
        raw,
        size: raw - mean,
        lo: raw - quantile(z, 0.975),
        hi: raw - quantile(z, 0.025),
        under: z.iter().filter(|x| **x < raw).count(),
        by_coin: coin,
    }
}

/// «Of use for the size» and «not at round prices», beside the word.
pub const USE: f64 = 0.22;
pub const NOT: f64 = 0.05;

/// The page's one word. `late` = the same statistic in `[+ 500; + 800)`, `alone` = the size in the rows of the kind «none» alone.
pub fn word(main: &Read, late: &Read, alone: f64) -> &'static str {
    let above = main.under * 1000 > 975 * DEALS;
    match () {
        () if above && !(late.size < main.size / 2.0) => "flow at round prices, not the mark's",
        () if above && alone > 0.0 => "stops by the mark stand at round prices",
        () if above => "flow at round prices",
        () if main.hi < NOT => "not at round prices",
        () => "not decidable",
    }
}
