//! The words' numbers: days drawn (seed 1), Holm over two, the share that would be seen at 80 of 100, the usual trade metrics.

use crate::upbit::stat::tail;
use alpha::wickwalk::num::{f64_from_u64, f64_from_usize, usize_from_f64};
use std::collections::BTreeMap;

pub const DRAWS: usize = 4_000;

pub struct Rng(pub u64);

impl Rng {
    pub fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let n = u64::try_from(n).unwrap_or(1).max(1);
        usize_from_f64(f64_from_u64(self.0 % n))
    }
}

/// A trade with the day it belongs to: (day, % after fees).
pub type Lot = (i64, f64);

#[derive(Clone, Copy, Default)]
pub struct Band {
    /// share paid, %: the point and the 95 % band
    pub paid: f64,
    pub paid_lo: f64,
    pub paid_hi: f64,
    /// mean % a trade: the point and the 95 % band
    pub mean: f64,
    pub mean_lo: f64,
    pub mean_hi: f64,
    /// the share of the draws whose share paid is at most 36 %
    pub p36: f64,
}

fn share(lots: &[Lot]) -> (f64, f64) {
    let n = f64_from_usize(lots.len().max(1));
    let paid = f64_from_usize(lots.iter().filter(|l| l.1 > 0.0).count());
    (paid / n * 100.0, lots.iter().map(|l| l.1).sum::<f64>() / n)
}

fn at(sorted: &[f64], q: f64) -> f64 {
    let n = sorted.len();
    let i = usize_from_f64(q * f64_from_usize(n.saturating_sub(1)));
    sorted.get(i).copied().unwrap_or(0.0)
}

/// The band by days drawn with replacement: the pairs of one day are one bet.
pub fn band(lots: &[Lot]) -> Band {
    let mut days: BTreeMap<i64, Vec<Lot>> = BTreeMap::new();
    for &l in lots {
        days.entry(l.0).or_default().push(l);
    }
    let days: Vec<Vec<Lot>> = days.into_values().collect();
    let (paid, mean) = share(lots);
    let mut out = Band {
        paid,
        mean,
        ..Band::default()
    };
    if days.is_empty() {
        return out;
    }
    let mut rng = Rng(1);
    let (mut p, mut m) = (Vec::with_capacity(DRAWS), Vec::with_capacity(DRAWS));
    let mut drawn = Vec::new();
    for _ in 0..DRAWS {
        drawn.clear();
        for _ in 0..days.len() {
            if let Some(d) = days.get(rng.below(days.len())) {
                drawn.extend_from_slice(d);
            }
        }
        let (a, b) = share(&drawn);
        p.push(a);
        m.push(b);
    }
    out.p36 = f64_from_usize(p.iter().filter(|&&x| x <= 36.0).count()) / f64_from_usize(DRAWS);
    p.sort_by(f64::total_cmp);
    m.sort_by(f64::total_cmp);
    out.paid_lo = at(&p, 0.025);
    out.paid_hi = at(&p, 0.975);
    out.mean_lo = at(&m, 0.025);
    out.mean_hi = at(&m, 0.975);
    out
}

/// Holm over two: the smaller p against 0.025, then the other against 0.05; `None`: not read.
pub fn holm(p: [Option<f64>; 2]) -> [bool; 2] {
    let [a, b] = p;
    let first_is_a = match (a, b) {
        (Some(a), Some(b)) => a <= b,
        (Some(_), None) => true,
        _ => false,
    };
    let (small, big) = if first_is_a { (a, b) } else { (b, a) };
    let s = small.is_some_and(|x| x <= 0.025);
    let g = s && big.is_some_and(|x| x <= 0.05);
    if first_is_a {
        [s, g]
    } else {
        [g, s]
    }
}

/// The true share (%) a word over `n` independent pairs sees in 80 cases of 100: it asks for `bar` % paid and for a share over 36
/// at p 0.025 (model: pairs of one day taken as independent).
pub fn seen_at_80(n: usize, bar: usize) -> Option<f64> {
    let need = (0..=n).find(|&k| k * 100 >= bar * n && tail(k, n, 0.36) <= 0.025)?;
    (360..=1000)
        .map(|i| f64_from_usize(i) / 1000.0)
        .find(|&p| p >= 1.0 || tail(need, n, p) >= 0.8)
        .map(|p| p * 100.0)
}

pub fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    let mid = v.len() / 2;
    if v.len() % 2 == 1 {
        v.get(mid).copied().unwrap_or(0.0)
    } else {
        v.get(mid.wrapping_sub(1))
            .zip(v.get(mid))
            .map_or(0.0, |(a, b)| (a + b) / 2.0)
    }
}

/// Over trades in time order, % of one lot: sum, gross profit, gross loss, deepest fall of the running sum, best, worst, most
/// losses in a row.
pub struct Curve {
    pub sum: f64,
    pub profit: f64,
    pub loss: f64,
    pub drawdown: f64,
    pub best: f64,
    pub worst: f64,
    pub losses_in_row: usize,
}

pub fn curve(net: &[f64]) -> Curve {
    let mut c = Curve {
        sum: 0.0,
        profit: 0.0,
        loss: 0.0,
        drawdown: 0.0,
        best: 0.0,
        worst: 0.0,
        losses_in_row: 0,
    };
    let (mut peak, mut run) = (0.0_f64, 0_usize);
    for &x in net {
        c.sum += x;
        if x > 0.0 {
            c.profit += x;
            run = 0;
        } else {
            c.loss += x;
            run += 1;
            c.losses_in_row = c.losses_in_row.max(run);
        }
        peak = peak.max(c.sum);
        c.drawdown = c.drawdown.max(peak - c.sum);
        c.best = c.best.max(x);
        c.worst = c.worst.min(x);
    }
    c
}
