//! The one word of the page, on bets = half hours: the sum of the contracts that share a settlement moment.

use alpha::wickwalk::num::f64_from_usize;

/// the one-sided 5 % point of the normal law
const Z: f64 = 1.644_853_626_951_472_2;

/// The one-sided 5 % point of Student's t at `v` degrees of freedom (expansion in `1/v`; under 0.001 off from `v` = 10).
pub fn t_95(v: usize) -> f64 {
    let v = f64_from_usize(v.max(1));
    let z = Z;
    let first = (z.powi(3) + z) / (4.0 * v);
    let second = (5.0 * z.powi(5) + 16.0 * z.powi(3) + 3.0 * z) / (96.0 * v * v);
    z + first + second
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Word {
    Pays,
    DoesNotPay,
    NotShown,
}

impl Word {
    pub fn text(self) -> &'static str {
        match self {
            Self::Pays => "the pair pays",
            Self::DoesNotPay => "does not pay",
            Self::NotShown => "not shown",
        }
    }
}

pub struct Reading {
    pub n: usize,
    pub sum: f64,
    pub without_best: f64,
    pub mean: f64,
    pub error: f64,
    pub t: f64,
    pub above_zero: usize,
    pub word: Word,
}

/// Pays: the sum without the best bet is above zero and `mean - t x error` is above zero; does not pay: `mean + t x error`
/// is under zero; else not shown. None under two bets.
pub fn read(bets: &[f64]) -> Option<Reading> {
    let n = bets.len();
    if n < 2 {
        return None;
    }
    let sum: f64 = bets.iter().sum();
    let mean = sum / f64_from_usize(n);
    let square: f64 = bets.iter().map(|x| (x - mean) * (x - mean)).sum();
    let error = (square / f64_from_usize(n - 1) / f64_from_usize(n)).sqrt();
    let best = bets.iter().copied().fold(f64::MIN, f64::max);
    let t = t_95(n - 1);
    let word = if sum - best > 0.0 && mean - t * error > 0.0 {
        Word::Pays
    } else if mean + t * error < 0.0 {
        Word::DoesNotPay
    } else {
        Word::NotShown
    };
    Some(Reading {
        n,
        sum,
        without_best: sum - best,
        mean,
        error,
        t,
        above_zero: bets.iter().filter(|x| **x > 0.0).count(),
        word,
    })
}
