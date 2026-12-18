//! The 1-s grid filter of the coin (`coin_fit.grid_filter`) and the tick rounding (`levers.tick_round`). `grid_filter` is the walker's (`src/wickwalk/kernel.rs` of branch t3/stack-walker-rust-port, commit 612a8d367) with ONE change: the median of the last 1 800 innovations every 10 s is read from an incrementally
//! sorted window (`SortedWin`) instead of a copy and a selection per query; the values are the same bit for bit (test `incremental_median_equals_the_selection`, and the golden against numba).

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

/// The sorted window of the innovations (`NW` newest values, ascending by `total_cmp`), kept incrementally: a new value replaces the one leaving by shifting only the span between their places (one binary search
/// each and one `copy_within`), so the median every 10 s is two array reads, not a copy and a selection of 1 800 values. `np.median` of the window: the middle value, or the mean of the two middle ones `(a + b) / 2`.
struct SortedWin {
    v: Vec<f64>,
}

impl SortedWin {
    fn with_capacity(n: usize) -> SortedWin {
        SortedWin {
            v: Vec::with_capacity(n),
        }
    }

    /// The window from scratch (the first query: `SMIN` values).
    fn reset(&mut self, vals: &[f64]) {
        self.v.clear();
        self.v.extend_from_slice(vals);
        self.v.sort_unstable_by(f64::total_cmp);
    }

    fn insert(&mut self, x: f64) {
        let j = self.v.partition_point(|a| a.total_cmp(&x).is_lt());
        self.v.insert(j, x);
    }

    /// `old` (present in the window) leaves, `new` enters.
    fn replace(&mut self, old: f64, new: f64) {
        let v = &mut self.v[..];
        let i = v.partition_point(|a| a.total_cmp(&old).is_lt());
        if new.total_cmp(&old).is_ge() {
            let k = v[i + 1..].partition_point(|a| a.total_cmp(&new).is_le());
            v.copy_within(i + 1..=i + k, i);
            v[i + k] = new;
        } else {
            let j = v[..i].partition_point(|a| a.total_cmp(&new).is_lt());
            v.copy_within(j..i, j + 1);
            v[j] = new;
        }
    }

    fn median(&self) -> f64 {
        let n = self.v.len();
        if n & 1 == 1 {
            self.v[n >> 1]
        } else {
            (self.v[(n >> 1) - 1] + self.v[n >> 1]) / 2.0
        }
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
    let mut win = SortedWin::with_capacity(NW + 1);
    for s in 1..=ns {
        let mut e = y[s] - c[s - 1];
        inn[s] = e.abs();
        if s >= SMIN {
            // the window of `s` is `inn[max(s + 1 - NW, 1) ..= s]`: it is built at `SMIN`, then one value enters (and from `s = NW + 1` one leaves) per second
            if s == SMIN {
                win.reset(&inn[1..=s]);
            } else if s > NW {
                win.replace(inn[s - NW], inn[s]);
            } else {
                win.insert(inn[s]);
            }
            if s % 10 == 0 || sig.is_nan() {
                sig = 1.4826 * win.median();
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
