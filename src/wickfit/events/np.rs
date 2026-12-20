//! The numpy / pandas numerics the Python stages (`setups.py` tape, `coin_fit.py` bursts) rely on, reproduced operation for operation so a port equals the Python bit for bit:
//! the pairwise `np.sum` (`DOUBLE_pairwise_sum`, 8-way unrolled blocks of up to 128, halves above), `np.median`, `np.nanmedian`, the linear `np.quantile`, the NaN-propagating
//! `np.minimum`, and `pd.Series.ewm(halflife=300, adjust=False, ignore_na=True).mean()`.

use crate::wickwalk::num::f64_from_usize;
use std::cmp::Ordering;

/// `a[i]`, NaN outside (no indexing panic).
#[inline]
pub fn at(a: &[f64], i: usize) -> f64 {
    a.get(i).copied().unwrap_or(f64::NAN)
}

/// `a[i]` of an integer vector, 0 outside.
#[inline]
pub fn ati(a: &[i64], i: usize) -> i64 {
    a.get(i).copied().unwrap_or(0)
}

/// `a[lo:hi]` with numpy's clipping: the bounds are cut to the length, an inverted range is empty.
#[inline]
pub fn sl<T>(a: &[T], lo: usize, hi: usize) -> &[T] {
    let hi = hi.min(a.len());
    let lo = lo.min(hi);
    a.get(lo..hi).unwrap_or(&[])
}

/// `np.minimum`: NaN wins (`a <= b || isnan(a) ? a : b`).
#[inline]
pub fn np_min(a: f64, b: f64) -> f64 {
    if a <= b || a.is_nan() {
        a
    } else {
        b
    }
}

/// The element count of numpy's reduction buffer: the inner loop of `np.add.reduce` is called per chunk of this size (measured: the sum of a longer vector is the chunks' pairwise sums added in turn, 0 of 300 trials differ, numpy 2.2.4).
const NP_BUFSIZE: usize = 8192;

/// `np.add.reduce` of a contiguous float64 vector: the output starts at 0.0 and takes the `pairwise_sum` of each chunk of 8192 elements in turn.
pub fn np_sum(a: &[f64]) -> f64 {
    a.chunks(NP_BUFSIZE).fold(0.0, |acc, c| acc + pairwise(c))
}

fn pairwise(a: &[f64]) -> f64 {
    let n = a.len();
    if n < 8 {
        let mut res = 0.0;
        for &x in a {
            res += x;
        }
        res
    } else if n <= 128 {
        let mut r = [0.0f64; 8];
        for (k, slot) in r.iter_mut().enumerate() {
            *slot = at(a, k);
        }
        let lim = n - n % 8;
        let mut i = 8;
        while i < lim {
            for (k, slot) in r.iter_mut().enumerate() {
                *slot += at(a, i + k);
            }
            i += 8;
        }
        let [r0, r1, r2, r3, r4, r5, r6, r7] = r;
        let mut res = ((r0 + r1) + (r2 + r3)) + ((r4 + r5) + (r6 + r7));
        while i < n {
            res += at(a, i);
            i += 1;
        }
        res
    } else {
        let mut n2 = n / 2;
        n2 -= n2 % 8;
        let (x, y) = a.split_at(n2);
        pairwise(x) + pairwise(y)
    }
}

fn sorted(v: &[f64]) -> Vec<f64> {
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    s
}

/// `np.median` of a 1-d vector: the middle value, the mean of the two middle values of an even count; NaN when empty or when any value is NaN.
pub fn np_median(v: &[f64]) -> f64 {
    if v.is_empty() || v.iter().any(|x| x.is_nan()) {
        return f64::NAN;
    }
    let s = sorted(v);
    let n = s.len();
    let h = n / 2;
    if n % 2 == 1 {
        at(&s, h)
    } else {
        (at(&s, h - 1) + at(&s, h)) / 2.0
    }
}

/// `np.nanmedian`: the median of the non-NaN values, NaN when there are none.
pub fn np_nanmedian(v: &[f64]) -> f64 {
    let kept: Vec<f64> = v.iter().copied().filter(|x| !x.is_nan()).collect();
    np_median(&kept)
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    let d = b - a;
    let r = a + d * t;
    if t >= 0.5 {
        b - d * (1.0 - t)
    } else {
        r
    }
}

/// `np.quantile(v, q)` (method `linear`) of a 1-d vector; NaN when empty or when any value is NaN.
pub fn np_quantile(v: &[f64], q: f64) -> f64 {
    if v.is_empty() || v.iter().any(|x| x.is_nan()) {
        return f64::NAN;
    }
    let s = sorted(v);
    let top = f64_from_usize(s.len() - 1);
    let virt = top * q;
    if virt >= top {
        return at(&s, s.len() - 1);
    }
    if virt <= 0.0 {
        return at(&s, 0);
    }
    let prev = virt.floor();
    let gamma = virt - prev;
    let k = crate::wickwalk::num::usize_from_f64(prev);
    lerp(at(&s, k), at(&s, k + 1), gamma)
}

/// `alpha` of `ewm(halflife=300)` as pandas computes it (`decay = 1 - exp(log(0.5) / 300)`, `com = 1 / decay - 1`, `alpha = 1 / (1 + com)`), taken as bits from pandas 2.2.3 + numpy 2.2.4 on srv so
/// the port does not depend on the libm of the machine; the test `ewm_constants_equal_the_formula` recomputes it.
pub const EWM_ALPHA_BITS: u64 = 0x3f62_e7db_4aec_8d00;

/// `pd.Series(x).ewm(halflife=300, adjust=False, ignore_na=True).mean()` (`min_periods` 1: NaN until the first non-NaN value).
pub fn ewm_mean(vals: &[f64]) -> Vec<f64> {
    let alpha = f64::from_bits(EWM_ALPHA_BITS);
    let old_wt_factor = 1.0 - alpha;
    let new_wt = alpha;
    let mut out = Vec::with_capacity(vals.len());
    let Some(&v0) = vals.first() else {
        return out;
    };
    let mut weighted = v0;
    let mut nobs = usize::from(!v0.is_nan());
    out.push(if nobs >= 1 { weighted } else { f64::NAN });
    let mut old_wt = 1.0f64;
    for &cur in vals.iter().skip(1) {
        let obs = !cur.is_nan();
        if obs {
            nobs += 1;
        }
        if weighted.is_nan() {
            if obs {
                weighted = cur;
            }
        } else if obs {
            old_wt *= old_wt_factor;
            if weighted.partial_cmp(&cur) != Some(Ordering::Equal) {
                weighted = old_wt * weighted + new_wt * cur;
                weighted /= old_wt + new_wt;
            }
            old_wt = 1.0;
        }
        out.push(if nobs >= 1 { weighted } else { f64::NAN });
    }
    out
}

/// The first index of the smallest (`want_min`) or largest value (`np.argmin` / `np.argmax`: the first occurrence); 0 for an empty vector.
pub fn arg_first(v: &[f64], want_min: bool) -> usize {
    let mut best = 0usize;
    let mut bv = at(v, 0);
    for (i, &x) in v.iter().enumerate().skip(1) {
        let better = if want_min { x < bv } else { x > bv };
        if better {
            best = i;
            bv = x;
        }
    }
    best
}
