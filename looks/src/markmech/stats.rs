//! Quantiles, the weighted median (the slope through the origin that is least in absolute errors), bands by coin-days.

pub fn quantile(v: &mut [f64], p: f64) -> f64 {
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(f64::total_cmp);
    let last = v.len() - 1;
    let at = (alpha::wickwalk::num::f64_from_usize(last) * p).round();
    // the nearest rank, found without a float-to-int cast
    let mut k = 0;
    while k < last && alpha::wickwalk::num::f64_from_usize(k) < at {
        k += 1;
    }
    v[k]
}

/// `a` of `y = a * x` with the least sum of `|y - a x|` (x > 0): the median of `y / x` weighted by `x`.
pub fn lad_slope(pairs: &mut [(f64, f64)]) -> f64 {
    pairs.sort_by(|a, b| (a.1 / a.0).total_cmp(&(b.1 / b.0)));
    let half: f64 = pairs.iter().map(|p| p.0).sum::<f64>() / 2.0;
    let mut seen = 0.0;
    for p in pairs.iter() {
        seen += p.0;
        if seen >= half {
            return p.1 / p.0;
        }
    }
    f64::NAN
}

/// Deterministic draws of `n` out of `n` groups.
pub struct Boot(u64);

impl Boot {
    pub fn new() -> Boot {
        Boot(0x1125_2026)
    }
    pub fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % u64::try_from(n.max(1)).unwrap_or(1)).unwrap_or(0)
    }
}
