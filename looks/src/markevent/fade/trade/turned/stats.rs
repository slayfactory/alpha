//! Turned less others: the share inside cells (fifths of a number), weighted by the turned rows; its band by coin-days and by 3-day
//! blocks (the wider); the signs dealt at random inside the cells; the slope over S inside the cells.

use super::super::super::stats::quantile;
use super::super::tables::Rng;
use super::object::Obs;
use crate::markevent::{n, DAY_MS, FIRST_DAY};
use std::collections::BTreeMap;

const DRAWS: usize = 4_000;
const SEED: u64 = 0x9E37_79B9_7F4A_7C15;

/// One row as the statistic sees it.
#[derive(Clone, Copy, Debug)]
pub struct Item {
    /// 1 = the outcome happened
    pub y: f64,
    pub turned: bool,
    /// the cell the two groups are compared inside
    pub cell: usize,
    /// S itself, for the slope
    pub x: f64,
    pub coin_day: (u64, i64),
    pub block: i64,
}

impl Item {
    pub fn new(o: &Obs, y: bool, turned: bool, x: f64) -> Item {
        let coin = o.coin.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
        });
        let day = o.s.div_euclid(DAY_MS);
        Item {
            y: f64::from(u8::from(y)),
            turned,
            cell: 0,
            x,
            coin_day: (coin, day),
            block: (day - FIRST_DAY).div_euclid(3),
        }
    }
}

/// The two shares and their difference.
#[derive(Clone, Copy, Debug)]
pub struct Shares {
    pub turned: f64,
    /// the others, the cells weighted as the turned rows stand in them
    pub others: f64,
    pub diff: f64,
    pub n_turned: usize,
    pub n_others: usize,
}

/// `[turned y, turned n, others y, others n]` of each cell
type Sums = BTreeMap<usize, [f64; 4]>;

fn add(s: &mut Sums, i: &Item) {
    let e = s.entry(i.cell).or_insert([0.0; 4]);
    let at = if i.turned { 0 } else { 2 };
    e[at] += i.y;
    e[at + 1] += 1.0;
}

/// The turned share and the others' inside the cells that hold both, weighted by the turned rows.
fn weigh(s: &Sums) -> (f64, f64) {
    let (mut a, mut b, mut w) = (0.0, 0.0, 0.0);
    for &[ty, tn, oy, on] in s.values() {
        if tn > 0.0 && on > 0.0 {
            a += ty;
            b += oy / on * tn;
            w += tn;
        }
    }
    (a / w, b / w)
}

pub fn shares(items: &[Item]) -> Shares {
    let mut s = Sums::new();
    for i in items {
        add(&mut s, i);
    }
    let (turned, others) = weigh(&s);
    let n_turned = items.iter().filter(|i| i.turned).count();
    Shares {
        turned,
        others,
        diff: turned - others,
        n_turned,
        n_others: items.len() - n_turned,
    }
}

fn clusters(items: &[Item], block: bool) -> Vec<Vec<Item>> {
    let mut by: BTreeMap<(u64, i64), Vec<Item>> = BTreeMap::new();
    for i in items {
        let key = if block { (0, i.block) } else { i.coin_day };
        by.entry(key).or_default().push(*i);
    }
    by.into_values().collect()
}

/// The 95 % band of `stat` with whole clusters drawn again.
fn drawn(items: &[Item], block: bool, stat: &dyn Fn(&[Item]) -> f64) -> (f64, f64) {
    let groups = clusters(items, block);
    let mut r = Rng(SEED);
    let mut buf = Vec::with_capacity(items.len());
    let mut out: Vec<f64> = (0..DRAWS)
        .filter_map(|_| {
            buf.clear();
            for _ in 0..groups.len() {
                buf.extend_from_slice(&groups[r.below(groups.len())]);
            }
            Some(stat(&buf)).filter(|x| x.is_finite())
        })
        .collect();
    out.sort_by(f64::total_cmp);
    (quantile(&out, 0.025), quantile(&out, 0.975))
}

/// The wider of the coin-days' band and the blocks'.
pub fn band(items: &[Item], stat: &dyn Fn(&[Item]) -> f64) -> (f64, f64) {
    let (a, b) = (drawn(items, false, stat), drawn(items, true, stat));
    if b.1 - b.0 > a.1 - a.0 {
        b
    } else {
        a
    }
}

/// The slope of the outcome over S, % of S, both taken from their means inside the cell.
pub fn slope(items: &[Item]) -> f64 {
    let mut means: BTreeMap<usize, (f64, f64, f64)> = BTreeMap::new();
    for i in items {
        let e = means.entry(i.cell).or_default();
        e.0 += i.x;
        e.1 += i.y;
        e.2 += 1.0;
    }
    let (mut xy, mut xx) = (0.0, 0.0);
    for i in items {
        let Some(&(x, y, k)) = means.get(&i.cell) else {
            continue;
        };
        let dx = i.x - x / k;
        xy += dx * (i.y - y / k);
        xx += dx * dx;
    }
    xy / xx
}

/// The spread of the difference when the turned signs are dealt at random inside each cell.
pub fn dealt_sd(items: &[Item]) -> f64 {
    let mut cells: BTreeMap<usize, Vec<Item>> = BTreeMap::new();
    for i in items {
        cells.entry(i.cell).or_default().push(*i);
    }
    let mut r = Rng(SEED);
    let draws: Vec<f64> = (0..DRAWS)
        .map(|_| {
            let mut s = Sums::new();
            for part in cells.values_mut() {
                for k in (1..part.len()).rev() {
                    let j = r.below(k + 1);
                    let (a, b) = (part[k].turned, part[j].turned);
                    part[k].turned = b;
                    part[j].turned = a;
                }
                for i in part.iter() {
                    add(&mut s, i);
                }
            }
            let (a, b) = weigh(&s);
            a - b
        })
        .collect();
    let mean = draws.iter().sum::<f64>() / n(draws.len());
    (draws.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n(draws.len() - 1)).sqrt()
}
