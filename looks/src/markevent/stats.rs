//! The choice of the rows of each test, the clusters and the bands.

use super::record::{col, EMPTY, FORETOLD, NO_NEXT, PRINTED, ZERO};
use super::Row;
use std::collections::{BTreeMap, HashMap};

/// Two fees of 0.035 %, in %.
pub const FEES: f64 = 0.07;
const DRAWS: usize = 2_000;

/// A way in and a way out: the arrival's print of our side, the print of the other side at the way out.
pub struct Way {
    entry: [usize; 2],
    exit: [usize; 2],
}

impl Way {
    /// `from` = `a4` (our arrival on a foretold row) or `at250` …; `to` = `at250` …
    pub fn new(names: &[String], from: &str, to: &str) -> Way {
        let pair = |p: &str| {
            let fill = if p.starts_with("at") { "fill_" } else { "" };
            [
                col(names, &format!("{p}_{fill}buy_px")),
                col(names, &format!("{p}_{fill}sell_px")),
            ]
        };
        Way {
            entry: pair(from),
            exit: pair(to),
        }
    }

    /// The move our way before fees, %; NaN with no print on either side.
    pub fn gross(&self, r: &Row, side: f64) -> f64 {
        let k = usize::from(side < 0.0);
        side * (r.get(self.exit[1 - k]) / r.get(self.entry[k]) - 1.0) * 100.0
    }
}

pub fn cluster(r: &Row, block: bool) -> (u16, i64) {
    if block {
        (0, (r.day() - super::FIRST_DAY).div_euclid(3))
    } else {
        (r.coin, r.day())
    }
}

/// Test 1: the foretold rows in the order of their sends; `one_lot` = one at a time a coin and side (in at p + 99 ms, out at S + 254 ms).
pub fn test1(rows: &[Row], one_lot: bool) -> Vec<(&Row, f64)> {
    let mut all: Vec<&Row> = rows
        .iter()
        .filter(|r| r.flags & FORETOLD != 0 && r.flags & (ZERO | EMPTY) == 0)
        .collect();
    all.sort_by_key(|r| (r.pt, r.coin));
    let mut busy: HashMap<(u16, bool), i64> = HashMap::new();
    let mut out = Vec::new();
    for r in all {
        let side = f64::from(r.v.get(dir_col()).copied().unwrap_or(f32::NAN));
        let key = (r.coin, side < 0.0);
        if one_lot && busy.get(&key).is_some_and(|&until| r.pt + 99 < until) {
            continue;
        }
        busy.insert(key, r.s + 254);
        out.push((r, side));
    }
    out
}

/// `dir` is the last column of the meta block (`record.rs`).
fn dir_col() -> usize {
    21
}

pub const GROUPS: [&str; 5] = [
    "quiet (next under 0.05)",
    "more to come (next 0.3+ the same way)",
    "in between (0.05 - 0.3)",
    "next 0.3+ the other way",
    "no next row",
];

pub fn group(names: &[String], r: &Row) -> usize {
    if r.flags & NO_NEXT != 0 {
        return 4;
    }
    let moved = r.get(col(names, "moved"));
    let next = r.get(col(names, "foretold_next"));
    match next.abs() {
        x if x < 0.05 => 0,
        x if x >= 0.3 && next * moved > 0.0 => 1,
        x if x >= 0.3 => 3,
        x if x.is_finite() => 2,
        _ => 4,
    }
}

/// Rows chosen for a test: (row, side, group).
pub type Picked<'a> = Vec<(&'a Row, f64, usize)>;

/// Test 2: the printed rows inside a blow of 5 %, against the row's way (in at S + 254 ms, out 10 s later), one lot a coin and side in
/// each group. `clock` = 0 or `EMPTY`.
pub fn test2<'a>(
    names: &[String],
    rows: &'a [Row],
    clock: u16,
    one_lot: bool,
) -> Vec<(&'a Row, f64, usize)> {
    let five = col(names, "in_blow5");
    let moved = col(names, "moved");
    let mut all: Vec<&Row> = rows
        .iter()
        .filter(|r| {
            r.flags & PRINTED != 0 && r.flags & (ZERO | EMPTY) == clock && r.get(five) > 0.0
        })
        .collect();
    all.sort_by_key(|r| (r.s, r.coin));
    let mut busy: BTreeMap<(u16, bool, usize), i64> = BTreeMap::new();
    let mut out = Vec::new();
    for r in all {
        let side = -r.get(moved).signum();
        let g = group(names, r);
        let key = (r.coin, side < 0.0, g);
        if one_lot && busy.get(&key).is_some_and(|&until| r.s + 254 < until) {
            continue;
        }
        busy.insert(key, r.s + 10_254);
        out.push((r, side, g));
    }
    out
}

/// The standard deviation of the values and the correlation inside a cluster (one way analysis of variance).
pub fn spread(values: &[((u16, i64), f64)]) -> (f64, f64) {
    let mut by: BTreeMap<(u16, i64), (f64, f64, f64)> = BTreeMap::new();
    for &(c, x) in values {
        let e = by.entry(c).or_default();
        e.0 += 1.0;
        e.1 += x;
        e.2 += x * x;
    }
    let total = super::n(values.len());
    let clusters = super::n(by.len());
    let mean = by.values().map(|e| e.1).sum::<f64>() / total;
    let within: f64 = by.values().map(|e| e.2 - e.1 * e.1 / e.0).sum::<f64>();
    let between: f64 = by.values().map(|e| e.0 * (e.1 / e.0 - mean).powi(2)).sum();
    let sd = ((within + between) / (total - 1.0)).sqrt();
    let msb = between / (clusters - 1.0);
    let msw = within / (total - clusters);
    let size = (total - by.values().map(|e| e.0 * e.0).sum::<f64>() / total) / (clusters - 1.0);
    let rho = (msb - msw) / (msb + (size - 1.0) * msw);
    (sd, rho.clamp(0.0, 1.0))
}

/// The standard error of a mean of rows standing in these clusters.
pub fn se(clusters: &[(u16, i64)], sd: f64, rho: f64) -> f64 {
    let mut by: BTreeMap<(u16, i64), f64> = BTreeMap::new();
    for &c in clusters {
        *by.entry(c).or_default() += 1.0;
    }
    let total = super::n(clusters.len());
    let mean_size = by.values().map(|x| x * x).sum::<f64>() / total;
    sd * ((1.0 + rho * (mean_size - 1.0)) / total).sqrt()
}

/// Sums and counts of up to four groups of one cluster.
pub type Agg = [(f64, f64); 4];

pub fn gather(items: &[((u16, i64), usize, f64)]) -> Vec<Agg> {
    let mut by: BTreeMap<(u16, i64), Agg> = BTreeMap::new();
    for &(c, g, x) in items {
        if let Some(slot) = by.entry(c).or_default().get_mut(g) {
            slot.0 += x;
            slot.1 += 1.0;
        }
    }
    by.into_values().collect()
}

fn total(list: impl Iterator<Item = Agg>) -> Agg {
    let mut out: Agg = [(0.0, 0.0); 4];
    for a in list {
        for (o, x) in out.iter_mut().zip(a) {
            o.0 += x.0;
            o.1 += x.1;
        }
    }
    out
}

/// The statistic on all rows and its 95 % band by resampling whole clusters.
pub fn band(clusters: &[Agg], stat: impl Fn(&Agg) -> f64) -> (f64, f64, f64) {
    let point = stat(&total(clusters.iter().copied()));
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let size = clusters.len().max(1) as u64;
    let mut draws: Vec<f64> = (0..DRAWS)
        .map(|_| {
            let picks = (0..clusters.len()).filter_map(|_| {
                usize::try_from(next() % size)
                    .ok()
                    .and_then(|i| clusters.get(i).copied())
            });
            stat(&total(picks))
        })
        .filter(|x| x.is_finite())
        .collect();
    draws.sort_by(f64::total_cmp);
    let at = |p: usize| {
        draws
            .get(p * draws.len() / 1000)
            .copied()
            .unwrap_or(f64::NAN)
    };
    (point, at(25), at(975))
}

pub fn quantile(v: &mut [f64], tenth: usize) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get((v.len().saturating_sub(1) * tenth + 5) / 10)
        .copied()
        .unwrap_or(f64::NAN)
}
