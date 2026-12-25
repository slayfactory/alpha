//! Held less others: its band by coin-days and by 3-day blocks (the wider), the same inside fifths of a number, and the draw that takes
//! lots out by whole coin-hours.

use super::super::super::stats::quantile;
use super::super::tables::Rng;
use crate::markevent::{n, DAY_MS, FIRST_DAY, HOUR_MS};
use std::collections::BTreeMap;

const DRAWS: usize = 4_000;

/// One lot: its $, its group, and the clusters it belongs to.
#[derive(Clone, Copy)]
pub struct Lot {
    pub usd: f64,
    pub held: bool,
    pub coin: u64,
    pub day: i64,
}

impl Lot {
    pub fn new(usd: f64, held: bool, coin: &str, s: i64) -> Lot {
        let coin = coin.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
        });
        Lot {
            usd,
            held,
            coin,
            day: s.div_euclid(DAY_MS),
        }
    }

    fn cluster(&self, block: bool) -> (u64, i64) {
        if block {
            (0, (self.day - FIRST_DAY).div_euclid(3))
        } else {
            (self.coin, self.day)
        }
    }
}

/// `[held $, held lots, other $, other lots]`
type Sums = [f64; 4];

fn add(s: &mut Sums, o: &Sums) {
    for (a, b) in s.iter_mut().zip(o) {
        *a += b;
    }
}

fn sums(lots: &[Lot]) -> Sums {
    let mut s = [0.0; 4];
    for l in lots {
        let at = if l.held {
            [l.usd, 1.0, 0.0, 0.0]
        } else {
            [0.0, 0.0, l.usd, 1.0]
        };
        add(&mut s, &at);
    }
    s
}

fn diff_of(s: &Sums) -> f64 {
    let [a, b, c, d] = *s;
    a / b - c / d
}

#[derive(Clone, Copy)]
pub struct Diff {
    pub d: f64,
    pub lo: f64,
    pub hi: f64,
    pub held: usize,
    pub other: usize,
    pub held_usd: f64,
    pub other_usd: f64,
}

fn band(lots: &[Lot], block: bool) -> (f64, f64) {
    let mut by: BTreeMap<(u64, i64), Sums> = BTreeMap::new();
    for l in lots {
        add(by.entry(l.cluster(block)).or_insert([0.0; 4]), &sums(&[*l]));
    }
    let g: Vec<Sums> = by.into_values().collect();
    if g.len() < 3 {
        return (f64::NAN, f64::NAN);
    }
    let mut r = Rng(1);
    let mut out: Vec<f64> = (0..DRAWS)
        .filter_map(|_| {
            let mut s = [0.0; 4];
            for _ in 0..g.len() {
                if let Some(x) = g.get(r.below(g.len())) {
                    add(&mut s, x);
                }
            }
            Some(diff_of(&s)).filter(|x| x.is_finite())
        })
        .collect();
    out.sort_by(f64::total_cmp);
    (quantile(&out, 0.025), quantile(&out, 0.975))
}

/// Held less others, $ a lot, with the wider of the two bands.
pub fn diff(lots: &[Lot]) -> Diff {
    let s = sums(lots);
    let [a, b, c, d] = s;
    let (cd, blocks) = (band(lots, false), band(lots, true));
    let (lo, hi) = if blocks.1 - blocks.0 > cd.1 - cd.0 {
        blocks
    } else {
        cd
    };
    Diff {
        d: diff_of(&s),
        lo,
        hi,
        held: usize::try_from(int(b)).unwrap_or(0),
        other: usize::try_from(int(d)).unwrap_or(0),
        held_usd: a / b,
        other_usd: c / d,
    }
}

fn int(x: f64) -> i64 {
    #[allow(
        clippy::cast_possible_truncation,
        reason = "a count of lots held in a float"
    )]
    let y = x.round() as i64;
    y
}

/// The fifth (0..5) of each value by its rank; ties keep their order.
pub fn fifths(v: &[f64]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..v.len()).collect();
    order.sort_by(|&a, &b| {
        v.get(a)
            .copied()
            .unwrap_or(f64::NAN)
            .total_cmp(&v.get(b).copied().unwrap_or(f64::NAN))
    });
    let mut out = vec![0; v.len()];
    for (rank, &i) in order.iter().enumerate() {
        if let Some(x) = out.get_mut(i) {
            *x = rank * 5 / v.len();
        }
    }
    out
}

/// The difference inside each fifth, weighted by the held lots of the fifth: the run's size taken out.
pub fn inside(lots: &[Lot], fifth: &[usize]) -> (f64, Vec<Diff>) {
    let (mut sum, mut weight) = (0.0, 0.0);
    let mut each = Vec::new();
    for q in 0..5 {
        let part: Vec<Lot> = lots
            .iter()
            .zip(fifth)
            .filter(|(_, &f)| f == q)
            .map(|(l, _)| *l)
            .collect();
        let d = diff(&part);
        if d.d.is_finite() {
            sum += d.d * n(d.held);
            weight += n(d.held);
        }
        each.push(d);
    }
    (sum / weight, each)
}

/// The key of a coin-hour.
pub fn coin_hour(coin: &str, s: i64) -> (String, i64) {
    (coin.to_string(), s.div_euclid(HOUR_MS))
}

/// As many lots as `target` taken out by whole groups in a random order; a group that would overshoot is passed by.
pub(super) fn deal(sizes: &[usize], target: usize, r: &mut Rng) -> Vec<bool> {
    let mut order: Vec<usize> = (0..sizes.len()).collect();
    for i in (1..order.len()).rev() {
        order.swap(i, r.below(i + 1));
    }
    let mut out = vec![false; sizes.len()];
    let mut taken = 0;
    for i in order {
        let size = sizes.get(i).copied().unwrap_or(0);
        if taken + size <= target {
            taken += size;
            if let Some(x) = out.get_mut(i) {
                *x = true;
            }
        }
    }
    out
}
