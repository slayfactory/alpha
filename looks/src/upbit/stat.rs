//! The word's numbers: the exact binomial tail against 1/3, and the pairs of one notice as one bet.

use alpha::wickwalk::num::f64_from_usize;

/// `P(X >= k)` for `X ~ Bin(n, p)`, exact sum.
pub fn tail(k: usize, n: usize, p: f64) -> f64 {
    let mut term = 1.0_f64;
    for _ in 0..n {
        term *= 1.0 - p;
    }
    let mut sum = 0.0;
    for i in 0..=n {
        if i >= k {
            sum += term;
        }
        if i < n {
            let ratio = f64_from_usize(n - i) / f64_from_usize(i + 1);
            term *= ratio * p / (1.0 - p);
        }
    }
    sum.min(1.0)
}

/// One bet per notice from (notice, up) of its decided pairs: the majority; a tie is dropped. Returns (up, decided, tied).
pub fn by_notice(decided: &[(u64, bool)]) -> (usize, usize, usize) {
    let mut notices: std::collections::BTreeMap<u64, (usize, usize)> =
        std::collections::BTreeMap::new();
    for &(id, up) in decided {
        let e = notices.entry(id).or_default();
        if up {
            e.0 += 1;
        } else {
            e.1 += 1;
        }
    }
    let up = notices.values().filter(|(u, d)| u > d).count();
    let down = notices.values().filter(|(u, d)| d > u).count();
    (up, up + down, notices.len() - up - down)
}
