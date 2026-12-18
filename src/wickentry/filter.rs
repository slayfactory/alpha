//! The 1-s grid filter of the coin (`coin_fit.grid_filter`) and the tick rounding (`levers.tick_round`). The code of `grid_filter` and `median` is the walker's (`src/wickwalk/kernel.rs` of branch t3/stack-walker-rust-port,
//! commit 612a8d367) copied line for line, for the reason in `tape.rs`; both are proven bit for bit against the numba kernel there and re-proven here by the entry equality.

pub const STEP: i64 = 1000;
pub const KG: f64 = 0.05;
pub const CL: f64 = 4.0;
pub const NW: usize = 1800;
pub const SMIN: usize = 300;

/// The target rounded in favour of the passive side: up for a buy position (`sd > 0`), down for a sell (`levers.tick_round`).
#[inline]
pub fn tick_round(x: f64, sd: f64, tick: f64) -> f64 {
    if sd > 0.0 {
        (x / tick - 1e-9).ceil() * tick
    } else {
        (x / tick + 1e-9).floor() * tick
    }
}

/// `np.median` of a non-empty slice without NaN (numba: the mean of the two middle values is `(a + b) / 2`); `scratch` is reused.
fn median(v: &[f64], scratch: &mut Vec<f64>) -> f64 {
    scratch.clear();
    scratch.extend_from_slice(v);
    let n = scratch.len();
    let half = n >> 1;
    if n & 1 == 1 {
        let (_, m, _) = scratch.select_nth_unstable_by(half, |a, b| a.total_cmp(b));
        *m
    } else {
        let (lo, m, _) = scratch.select_nth_unstable_by(half, |a, b| a.total_cmp(b));
        let b = *m;
        let a = lo.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        (a + b) / 2.0
    }
}

/// `coin_fit.grid_filter`: `y[s]` = the last print before `u_s = w0 + 1000 s`; `c[s]` = the Kalman centre after `y[s]`; `sg[s]` = sigma known at `u_s` (NaN before 300 s). `ns + 1` values each. Causal: the level decided at `u_s` uses prints `< u_s` only.
pub fn grid_filter(t: &[i64], p: &[f64], w0: i64, ns: usize) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let n = t.len();
    let mut y = vec![0.0; ns + 1];
    let mut c = vec![0.0; ns + 1];
    let mut sg = vec![f64::NAN; ns + 1];
    let mut inn = vec![0.0; ns + 1];
    let mut j = 0usize;
    let mut last = p[0];
    for (s, ys) in y.iter_mut().enumerate() {
        let u = w0 + (s as i64) * STEP;
        while j < n && t[j] < u {
            last = p[j];
            j += 1;
        }
        *ys = last;
    }
    c[0] = y[0];
    let mut sig = f64::NAN;
    let mut scratch: Vec<f64> = Vec::with_capacity(NW + 1);
    for s in 1..=ns {
        let mut e = y[s] - c[s - 1];
        inn[s] = e.abs();
        if s >= SMIN {
            if s % 10 == 0 || sig.is_nan() {
                let lo = (s + 1).saturating_sub(NW).max(1);
                sig = 1.4826 * median(&inn[lo..=s], &mut scratch);
            }
            let fl = 2e-4 * c[s - 1];
            sg[s] = if sig > fl { sig } else { fl };
            let lim = CL * sg[s];
            if e > lim {
                e = lim;
            } else if e < -lim {
                e = -lim;
            }
        }
        c[s] = c[s - 1] + KG * e;
    }
    (y, c, sg)
}
