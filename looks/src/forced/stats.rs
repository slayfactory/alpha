//! A difference of shares at equal cells, with its band: whole 3-day blocks and whole coin-days drawn 4 000 times (seed 1), the wider of the two.

use std::collections::BTreeMap;

pub const DRAWS: usize = 4_000;

/// One blow (or one blow's moments) on one side of a comparison.
#[derive(Clone, Copy, Debug)]
pub struct Item {
    /// successes of `n` tries
    pub x: f64,
    pub n: f64,
    /// the row is there
    pub with: bool,
    pub cell: u32,
    pub coin_day: u64,
    pub block: i64,
}

/// (with share - without share) in each cell that has both, weighted by the tries with a row.
pub fn diff<'a>(items: impl Iterator<Item = &'a Item>) -> f64 {
    let mut c: BTreeMap<u32, [f64; 4]> = BTreeMap::new();
    for i in items {
        let [x1, n1, x0, n0] = c.entry(i.cell).or_default();
        let (x, n) = if i.with { (x1, n1) } else { (x0, n0) };
        *x += i.x;
        *n += i.n;
    }
    let (mut s, mut w) = (0.0, 0.0);
    for [x1, n1, x0, n0] in c.into_values() {
        if n1 > 0.0 && n0 > 0.0 {
            s += n1 * (x1 / n1 - x0 / n0);
            w += n1;
        }
    }
    s / w
}

pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    pub fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % u64::try_from(n.max(1)).unwrap_or(1)).unwrap_or(0)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Band {
    pub d: f64,
    pub lo: f64,
    pub hi: f64,
}

impl Band {
    /// The difference seen at 80 of 100 (two-sided 5 %): 2.8 standard errors.
    pub fn seen(&self) -> f64 {
        2.8 * (self.hi - self.lo) / 3.92
    }
}

pub fn band(items: &[Item]) -> Band {
    let d = diff(items.iter());
    let (mut lo, mut hi) = (f64::NAN, f64::NAN);
    for by_block in [true, false] {
        let mut g: BTreeMap<u64, Vec<Item>> = BTreeMap::new();
        for i in items {
            let k = if by_block {
                i.block.unsigned_abs()
            } else {
                i.coin_day
            };
            g.entry(k).or_default().push(*i);
        }
        let g: Vec<Vec<Item>> = g.into_values().collect();
        let mut rng = Rng(1);
        let mut v: Vec<f64> = (0..DRAWS)
            .map(|_| {
                diff((0..g.len()).flat_map(|_| g.get(rng.below(g.len())).into_iter().flatten()))
            })
            .filter(|x| x.is_finite())
            .collect();
        if v.is_empty() {
            continue;
        }
        v.sort_by(f64::total_cmp);
        let at = |q: f64| super::blind::at(&v, q);
        let (a, z) = (at(0.025), at(0.975));
        if lo.is_nan() || z - a > hi - lo {
            (lo, hi) = (a, z);
        }
    }
    Band { d, lo, hi }
}

/// The flags dealt again inside each cell (seed 1): what the band looks like when the row says nothing, so that its width is told before the word.
pub fn dealt(items: &[Item]) -> Vec<Item> {
    let mut out = items.to_vec();
    let mut by: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
    for (i, x) in out.iter().enumerate() {
        by.entry(x.cell).or_default().push(i);
    }
    let mut rng = Rng(1);
    for at in by.into_values() {
        let mut flags: Vec<bool> = at
            .iter()
            .filter_map(|&i| out.get(i).map(|x| x.with))
            .collect();
        for k in (1..flags.len()).rev() {
            flags.swap(k, rng.below(k + 1));
        }
        for (&i, f) in at.iter().zip(flags) {
            if let Some(x) = out.get_mut(i) {
                x.with = f;
            }
        }
    }
    out
}

/// The `k`-th of `n` equal parts of the sorted values the value falls in.
pub fn part(sorted: &[f64], x: f64, n: usize) -> u32 {
    let below = sorted.partition_point(|&v| v < x);
    u32::try_from(((below * n) / sorted.len().max(1)).min(n - 1)).unwrap_or(0)
}
