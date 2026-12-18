//! The 1-s grid filter of the coin (`coin_fit.grid_filter`) and the tick rounding (`levers.tick_round`). `grid_filter` is the walker's (`src/wickwalk/kernel.rs` of branch t3/stack-walker-rust-port, commit 612a8d367) with ONE change: the median of the last 1 800 innovations every 10 s is read from an incrementally
//! sorted window (`SortedWin`) instead of a copy and a selection per query; the values are the same bit for bit (test `incremental_median_equals_the_selection`, and the golden against numba).

pub const STEP: i64 = 1000;
pub const KG: f64 = 0.05;
pub const CL: f64 = 4.0;
pub const NW: usize = 1800;
pub const SMIN: usize = 300;

/// 1.5 * 2^52: adding it to `x` and subtracting it again rounds `x` to the nearest integer (ties to even) for `|x| < 2^51`.
const ROUND_MAGIC: f64 = 6_755_399_441_055_744.0;
/// 2^51: the bound under which `floor_f` / `ceil_f` take the arithmetic path.
const ROUND_LIMIT: f64 = 2_251_799_813_685_248.0;

/// `x.floor()` bit for bit (signed zeros included), without the libm call (no SSE4.1 `roundsd` in the baseline x86-64 build, so `f64::floor` is a call through the PLT): the nearest integer by the magic-number round, one step down when it is above `x`. `|x| >= 2^51`, NaN and inf take `f64::floor`.
#[inline]
pub fn floor_f(x: f64) -> f64 {
    if x.abs() < ROUND_LIMIT {
        let t = (x + ROUND_MAGIC) - ROUND_MAGIC;
        let r = if t > x { t - 1.0 } else { t };
        if r == 0.0 {
            0.0f64.copysign(x)
        } else {
            r
        }
    } else {
        x.floor()
    }
}

/// `x.ceil()` bit for bit, see `floor_f`.
#[inline]
pub fn ceil_f(x: f64) -> f64 {
    if x.abs() < ROUND_LIMIT {
        let t = (x + ROUND_MAGIC) - ROUND_MAGIC;
        let r = if t < x { t + 1.0 } else { t };
        if r == 0.0 {
            0.0f64.copysign(x)
        } else {
            r
        }
    } else {
        x.ceil()
    }
}

/// The target rounded in favour of the passive side: up for a buy position (`sd > 0`), down for a sell (`levers.tick_round`).
#[inline]
pub fn tick_round(x: f64, sd: f64, tick: f64) -> f64 {
    if sd > 0.0 {
        ceil_f(x / tick - 1e-9) * tick
    } else {
        floor_f(x / tick + 1e-9) * tick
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

    /// `old` (present in the window) leaves, `new` enters: the span between their places is rotated by one (one `memmove`), `new` takes the freed place.
    fn replace(&mut self, old: f64, new: f64) {
        let i = self.v.partition_point(|a| a.total_cmp(&old).is_lt());
        if new.total_cmp(&old).is_ge() {
            let k = self.v.get(i + 1..).map_or(0, |tail| {
                tail.partition_point(|a| a.total_cmp(&new).is_le())
            });
            if let Some(span) = self.v.get_mut(i..=i + k) {
                span.rotate_left(1);
                if let Some(last) = span.last_mut() {
                    *last = new;
                }
            }
        } else {
            let j = self.v.get(..i).map_or(0, |head| {
                head.partition_point(|a| a.total_cmp(&new).is_lt())
            });
            if let Some(span) = self.v.get_mut(j..=i) {
                span.rotate_right(1);
                if let Some(first) = span.first_mut() {
                    *first = new;
                }
            }
        }
    }

    fn median(&self) -> f64 {
        let n = self.v.len();
        let mid = n >> 1;
        if n & 1 == 1 {
            self.v.get(mid).copied().unwrap_or(f64::NAN)
        } else {
            match (
                mid.checked_sub(1).and_then(|m| self.v.get(m)),
                self.v.get(mid),
            ) {
                (Some(a), Some(b)) => (a + b) / 2.0,
                _ => f64::NAN,
            }
        }
    }
}

/// `coin_fit.grid_filter`: `y[s]` = the last print before `u_s = w0 + 1000 s`; `c[s]` = the Kalman centre after `y[s]`; `sg[s]` = sigma known at `u_s` (NaN before 300 s). `ns + 1` values each. Causal: the level decided at `u_s` uses prints `< u_s` only.
pub fn grid_filter(t: &[i64], p: &[f64], w0: i64, ns: usize) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let Some(&first) = p.first() else {
        return (
            vec![f64::NAN; ns + 1],
            vec![f64::NAN; ns + 1],
            vec![f64::NAN; ns + 1],
        );
    };
    let mut y = vec![0.0; ns + 1];
    let mut prints = t.iter().zip(p).peekable();
    let mut last = first;
    let mut u = w0;
    for ys in y.iter_mut() {
        while let Some((_, &pj)) = prints.next_if(|&(&tj, _)| tj < u) {
            last = pj;
        }
        *ys = last;
        u += STEP;
    }
    let y0 = y.first().copied().unwrap_or(first);
    let mut c: Vec<f64> = Vec::with_capacity(ns + 1);
    let mut sg: Vec<f64> = Vec::with_capacity(ns + 1);
    let mut inn: Vec<f64> = Vec::with_capacity(ns + 1);
    c.push(y0);
    sg.push(f64::NAN);
    inn.push(0.0);
    let mut cprev = y0;
    let mut sig = f64::NAN;
    let mut win = SortedWin::with_capacity(NW + 1);
    for (s, &ys) in y.iter().enumerate().skip(1) {
        let mut e = ys - cprev;
        let ia = e.abs();
        inn.push(ia);
        let mut sgs = f64::NAN;
        if s >= SMIN {
            // the window of `s` is `inn[max(s + 1 - NW, 1) ..= s]`: it is built at `SMIN`, then one value enters (and from `s = NW + 1` one leaves) per second
            if s == SMIN {
                win.reset(inn.get(1..=s).unwrap_or(&[]));
            } else if s > NW {
                if let Some(&old) = inn.get(s - NW) {
                    win.replace(old, ia);
                }
            } else {
                win.insert(ia);
            }
            if s % 10 == 0 || sig.is_nan() {
                sig = 1.4826 * win.median();
            }
            let fl = 2e-4 * cprev;
            sgs = if sig > fl { sig } else { fl };
            let lim = CL * sgs;
            if e > lim {
                e = lim;
            } else if e < -lim {
                e = -lim;
            }
        }
        cprev += KG * e;
        c.push(cprev);
        sg.push(sgs);
    }
    (y, c, sg)
}
