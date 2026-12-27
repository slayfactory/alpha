//! A row of the saw's tables: which lots it keeps, their sizes and takes, the deposit dealt again, the numbers, and the same row
//! made to live's largest fall.

use super::Read;
use crate::fastturn::load::Cases;
use crate::fastturn::money::{self, in_set, Set, Stats};
use crate::riskset::money::{granted, taking, Trade};

/// A lot is at most the deposit, $.
pub const LOT_CAP: f64 = 500.0;

/// The take of a lot: the level (0 the edge, 1 half way), the stand (its place in `STANDS`), the lot's share.
#[derive(Clone, Copy)]
pub struct Take {
    pub level: usize,
    pub stand: usize,
    pub share: f64,
}

/// What a row does with each lot.
#[derive(Clone)]
pub struct Spec {
    pub keep: Vec<bool>,
    pub mult: Vec<f64>,
    pub take: Vec<Option<Take>>,
}

impl Spec {
    pub fn live(n: usize) -> Spec {
        Spec {
            keep: vec![true; n],
            mult: vec![1.0; n],
            take: vec![None; n],
        }
    }

    /// Live with the lots `f` says no to left out.
    pub fn only(n: usize, f: impl Fn(usize) -> bool) -> Spec {
        Spec {
            keep: (0..n).map(f).collect(),
            ..Spec::live(n)
        }
    }

    /// Live with each lot's risk times `f`.
    pub fn sized(n: usize, f: impl Fn(usize) -> f64) -> Spec {
        Spec {
            mult: (0..n).map(f).collect(),
            ..Spec::live(n)
        }
    }
}

/// The book of a row: the deposit dealt over its lots, every size times `scale`.
pub fn book<'a>(c: &'a Cases, read: &[Read], set: Set, spec: &Spec, scale: f64) -> Vec<Trade<'a>> {
    let all = (0..c.lots.len())
        .filter(|&i| in_set(c, i, set) && spec.keep.get(i) == Some(&true))
        .filter_map(|i| {
            let l = c.lots.get(i)?;
            let size = (l.size * spec.mult.get(i).copied().unwrap_or(1.0) * scale).min(LOT_CAP);
            if size <= 0.0 {
                return None;
            }
            let t = spec.take.get(i).copied().flatten();
            let found = t.and_then(|t| {
                let level = read.get(i)?.levels.get(t.level)?.as_ref()?;
                Some((level.price, level.quals.get(t.stand)?, t.share))
            });
            Some(match found {
                Some((price, quals, share)) => taking(l, size, price, share, quals.iter().copied()),
                None => taking(l, size, 0.0, 0.0, std::iter::empty()),
            })
        })
        .collect();
    granted(all)
}

/// The trades of one side of a book (0 = all).
pub fn side<'a>(v: &[Trade<'a>], sd: i8) -> Vec<Trade<'a>> {
    v.iter()
        .filter(|t| sd == 0 || t.l.sd == sd)
        .cloned()
        .collect()
}

pub const SIDES: [(i8, &str); 3] = [(0, "all"), (1, "long"), (-1, "short")];

/// The row with every size times one factor, found so that its largest fall is `fall`: (the factor, the numbers).
pub fn at_fall(c: &Cases, read: &[Read], set: Set, spec: &Spec, fall: f64) -> (f64, Stats) {
    at_fall_of(c, fall, |by| book(c, read, set, spec, by))
}

/// `at_fall` of any book that can be dealt with every size times a factor.
pub fn at_fall_of<'a>(c: &Cases, fall: f64, deal: impl Fn(f64) -> Vec<Trade<'a>>) -> (f64, Stats) {
    let mut scale = 1.0;
    let mut stats = money::stats(c, &deal(scale));
    let mut best = (scale, (stats.fall - fall).abs());
    for _ in 0..12 {
        if stats.fall <= 0.0 || (stats.fall - fall).abs() < 0.05 {
            break;
        }
        scale *= fall / stats.fall;
        stats = money::stats(c, &deal(scale));
        if (stats.fall - fall).abs() < best.1 {
            best = (scale, (stats.fall - fall).abs());
        }
    }
    let stats = money::stats(c, &deal(best.0));
    (best.0, stats)
}
