//! A mean or a median with its band: coin-days drawn with return.

use std::collections::HashMap;

use alpha::wickentry::book::read::quantile;
use alpha::wickentry::retune::natr::Rng;
use alpha::wickwalk::num::f64_from_usize;

pub const DRAWS: usize = 2_000;

/// (coin-day, value)
pub type Items = Vec<(usize, f64)>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Of {
    Mean,
    Median,
}

#[derive(Clone, Copy)]
pub struct Band {
    pub v: f64,
    pub lo: f64,
    pub hi: f64,
}

impl Band {
    pub const NONE: Self = Self {
        v: f64::NAN,
        lo: f64::NAN,
        hi: f64::NAN,
    };
}

/// `items` sorted by value; each weighs its coin-day's weight.
fn weighted(items: &[(usize, f64)], weight: &[u32], of: Of) -> f64 {
    let w = |c: usize| f64::from(weight.get(c).copied().unwrap_or(0));
    let total: f64 = items.iter().map(|&(c, _)| w(c)).sum();
    if total <= 0.0 {
        return f64::NAN;
    }
    match of {
        Of::Mean => items.iter().map(|&(c, v)| w(c) * v).sum::<f64>() / total,
        Of::Median => {
            let mut seen = 0.0;
            items
                .iter()
                .find(|&&(c, _)| {
                    seen += w(c);
                    seen * 2.0 >= total
                })
                .map_or(f64::NAN, |&(_, v)| v)
        }
    }
}

/// `items` with the coin-days numbered from 0 and sorted by value.
fn packed(items: &[(usize, f64)], ids: &mut HashMap<usize, usize>) -> Items {
    let mut out: Items = items
        .iter()
        .map(|&(c, v)| {
            let n = ids.len();
            (*ids.entry(c).or_insert(n), v)
        })
        .collect();
    out.sort_by(|a, b| a.1.total_cmp(&b.1));
    out
}

/// The statistic of `a`, less that of `b` when there is one.
pub fn band(a: &[(usize, f64)], b: Option<&[(usize, f64)]>, of: Of) -> Band {
    if a.is_empty() || b.is_some_and(<[_]>::is_empty) {
        return Band::NONE;
    }
    let mut ids = HashMap::new();
    let a = packed(a, &mut ids);
    let b = b.map(|b| packed(b, &mut ids));
    let n = ids.len();
    let read = |weight: &[u32]| {
        weighted(&a, weight, of) - b.as_ref().map_or(0.0, |b| weighted(b, weight, of))
    };
    let v = read(&vec![1; n]);
    let mut rng = Rng(u64::try_from(n).unwrap_or(1) ^ 0x1125);
    let mut drawn = Vec::with_capacity(DRAWS);
    let mut weight = vec![0u32; n];
    for _ in 0..DRAWS {
        weight.fill(0);
        for _ in 0..n {
            if let Some(w) = weight.get_mut(rng.below(n)) {
                *w += 1;
            }
        }
        let x = read(&weight);
        if x.is_finite() {
            drawn.push(x);
        }
    }
    drawn.sort_by(f64::total_cmp);
    Band {
        v,
        lo: quantile(&drawn, 25),
        hi: quantile(&drawn, 975),
    }
}

pub fn share(items: &[(usize, f64)], keep: impl Fn(f64) -> bool) -> f64 {
    f64_from_usize(items.iter().filter(|x| keep(x.1)).count()) / f64_from_usize(items.len())
}

/// The `pm`-th per mille of the values.
pub fn at(items: &[(usize, f64)], pm: usize) -> f64 {
    let mut v: Vec<f64> = items.iter().map(|x| x.1).collect();
    v.sort_by(f64::total_cmp);
    quantile(&v, pm)
}
