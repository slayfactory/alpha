//! The numpy reductions of the Python pass, with numpy's own order of operations so a sum or a percentile is the same double:
//! `np.sum` / `np.mean` of a contiguous float array is a PAIRWISE sum (8 accumulators, blocks of 128), `np.percentile` is the linear interpolation with numpy's `_lerp`.

/// `pairwise_sum` of numpy's `DOUBLE_add` loop.
fn pairwise(a: &[f64]) -> f64 {
    let n = a.len();
    if n < 8 {
        let mut r = 0.0;
        for &x in a {
            r += x;
        }
        r
    } else if n <= 128 {
        let mut r = [a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7]];
        let mut i = 8;
        while i < n - (n % 8) {
            for j in 0..8 {
                r[j] += a[i + j];
            }
            i += 8;
        }
        let mut res = ((r[0] + r[1]) + (r[2] + r[3])) + ((r[4] + r[5]) + (r[6] + r[7]));
        while i < n {
            res += a[i];
            i += 1;
        }
        res
    } else {
        let mut n2 = n / 2;
        n2 -= n2 % 8;
        pairwise(&a[..n2]) + pairwise(&a[n2..])
    }
}

/// `np.sum(a)` of a contiguous float64 array.
pub fn np_sum(a: &[f64]) -> f64 {
    pairwise(a)
}

/// `np.mean(a)` of a contiguous float64 array (empty: NaN).
pub fn np_mean(a: &[f64]) -> f64 {
    if a.is_empty() {
        f64::NAN
    } else {
        np_sum(a) / a.len() as f64
    }
}

/// `np.std(a, ddof)` of a contiguous float64 array: `sqrt(sum((a - mean)^2) / (n - ddof))`.
pub fn np_std(a: &[f64], ddof: usize) -> f64 {
    let n = a.len();
    if n <= ddof {
        return f64::NAN;
    }
    let m = np_sum(a) / n as f64;
    let sq: Vec<f64> = a
        .iter()
        .map(|&x| {
            let d = x - m;
            d * d
        })
        .collect();
    (np_sum(&sq) / (n - ddof) as f64).sqrt()
}

/// `np.median(a)` (empty: NaN): the middle value, or the mean of the two middle values.
pub fn np_median(a: &[f64]) -> f64 {
    let n = a.len();
    if n == 0 {
        return f64::NAN;
    }
    let mut v = a.to_vec();
    v.sort_by(f64::total_cmp);
    if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    }
}

/// `np.percentile(col, p)` (method `linear`) of an ASCENDING array with no NaN; `p` in percent.
pub fn percentile_sorted(sorted: &[f64], p: f64) -> f64 {
    let n = sorted.len();
    if n == 0 {
        return f64::NAN;
    }
    let q = p / 100.0;
    let vi = (n - 1) as f64 * q;
    let prev = vi.floor();
    let t = vi - prev;
    let i = (prev as usize).min(n - 1);
    let a = sorted[i];
    let b = sorted[(i + 1).min(n - 1)];
    let diff = b - a;
    if t >= 0.5 {
        b - diff * (1.0 - t)
    } else {
        a + diff * t
    }
}

/// `np.percentile(col, p)` of an unsorted column; any NaN makes the result NaN (numpy's rule).
pub fn percentile(col: &[f64], p: f64) -> f64 {
    if col.iter().any(|x| x.is_nan()) {
        return f64::NAN;
    }
    let mut v = col.to_vec();
    v.sort_by(f64::total_cmp);
    percentile_sorted(&v, p)
}
