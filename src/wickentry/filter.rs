//! The 1-s grid filter of the coin (`coin_fit.grid_filter`) and the tick rounding (`levers.tick_round`). `grid_filter` is the walker's (`src/wickwalk/kernel.rs` of branch t3/stack-walker-rust-port, commit 612a8d367) with ONE change: the median of the last 1 800 innovations every 10 s is read from an incrementally
//! zone of sorted ranks around it (`MedianWin`) instead of a copy and a selection per query; the values are the same bit for bit (test `incremental_median_equals_the_selection`, and the golden against numba).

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

/// Half the number of ranks `MedianWin` keeps sorted around the median.
const ZH: usize = 160;
/// The zone is dropped (and rebuilt at the next query) when it has grown past this many values.
const ZMAX: usize = 4 * ZH;

/// The median of the `NW` newest innovations, kept without an ordered copy of the whole window: only the ZONE of about `2 ZH` values around the median is kept sorted (`z`, ascending by `total_cmp`) with the number of values
/// below it (`below`; the number above is `n - below - z.len()`). A value that leaves or enters is compared with the two ends of the zone: outside it only the count moves, inside it one binary search and one short move. The median
/// every 10 s is read from the zone; when the median ranks have left the zone it is rebuilt from the window itself (two selections, `O(NW)`, a few times per window of a few thousand seconds). The zone always holds the values of the
/// ranks `below ..` of the window, so the median is the value the full sort gives, bit for bit. `np.median` of the window: the middle value, or the mean of the two middle ones `(a + b) / 2`.
pub(crate) struct MedianWin {
    z: Vec<f64>,
    below: usize,
    n: usize,
    /// the zone does not describe the window (start, an inconsistent step, too long): rebuild at the next query, track nothing until then
    stale: bool,
    buf: Vec<f64>,
}

impl MedianWin {
    pub(crate) fn new() -> MedianWin {
        MedianWin {
            z: Vec::with_capacity(ZMAX + 1),
            below: 0,
            n: 0,
            stale: true,
            buf: Vec::with_capacity(NW + 1),
        }
    }

    /// Forget the window (its values are given at the next query).
    pub(crate) fn reset(&mut self) {
        self.stale = true;
    }

    /// `x` enters the window.
    pub(crate) fn insert(&mut self, x: f64) {
        if self.stale {
            return;
        }
        self.n += 1;
        let (Some(&first), Some(&last)) = (self.z.first(), self.z.last()) else {
            self.stale = true;
            return;
        };
        if x.total_cmp(&first).is_lt() {
            self.below += 1;
        } else if x.total_cmp(&last).is_le() {
            let j = self.z.partition_point(|a| a.total_cmp(&x).is_lt());
            self.z.insert(j, x);
            if self.z.len() > ZMAX {
                self.stale = true;
            }
        }
    }

    /// `old` (present in the window) leaves, `new` enters.
    pub(crate) fn replace(&mut self, old: f64, new: f64) {
        if self.stale {
            return;
        }
        let (Some(&first), Some(&last)) = (self.z.first(), self.z.last()) else {
            self.stale = true;
            return;
        };
        if old.total_cmp(&first).is_lt() {
            match self.below.checked_sub(1) {
                Some(b) => self.below = b,
                None => {
                    self.stale = true;
                    return;
                }
            }
        } else if old.total_cmp(&last).is_le() {
            let j = self.z.partition_point(|a| a.total_cmp(&old).is_lt());
            if self.z.get(j).is_some_and(|a| a.to_bits() == old.to_bits()) {
                self.z.remove(j);
            } else {
                self.stale = true;
                return;
            }
        }
        match self.n.checked_sub(1) {
            Some(n) => self.n = n,
            None => {
                self.stale = true;
                return;
            }
        }
        self.insert(new);
    }

    /// The zone from the window itself: the values of the ranks `n / 2 - ZH .. n / 2 + ZH`, sorted.
    fn rebuild(&mut self, window: &[f64]) {
        let n = window.len();
        self.buf.clear();
        self.buf.extend_from_slice(window);
        let c = n >> 1;
        let a = c.saturating_sub(ZH);
        let b = (c + ZH).min(n);
        if a > 0 {
            self.buf.select_nth_unstable_by(a, f64::total_cmp);
        }
        self.z.clear();
        if let Some(tail) = self.buf.get_mut(a..) {
            let k = b - a;
            if k < tail.len() {
                tail.select_nth_unstable_by(k, f64::total_cmp);
            }
            if let Some(zone) = tail.get_mut(..k) {
                zone.sort_unstable_by(f64::total_cmp);
                self.z.extend_from_slice(zone);
            }
        }
        self.below = a;
        self.n = n;
        self.stale = false;
    }

    /// The median of `window` (the current values of the window in any order, the ones this structure has been told about).
    pub(crate) fn median(&mut self, window: &[f64]) -> f64 {
        let n = window.len();
        if n == 0 {
            return f64::NAN;
        }
        let hi = n >> 1;
        let lo = if n & 1 == 1 { hi } else { hi - 1 };
        if self.stale || self.n != n || lo < self.below || hi >= self.below + self.z.len() {
            self.rebuild(window);
        }
        let at = |r: usize| {
            r.checked_sub(self.below)
                .and_then(|k| self.z.get(k))
                .copied()
        };
        if n & 1 == 1 {
            at(hi).unwrap_or(f64::NAN)
        } else {
            match (at(lo), at(hi)) {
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
    filter_from_y(y, first)
}

/// The filter of `grid_filter` from its last-print array `y` (`ns + 1` values, `first` = the first print of the tape): the same recursion, so a caller that already knows `y` (the shared tape index of the window) skips the scan of the prints.
pub fn filter_from_y(y: Vec<f64>, first: f64) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let ns = y.len().saturating_sub(1);
    let y0 = y.first().copied().unwrap_or(first);
    let mut c: Vec<f64> = Vec::with_capacity(ns + 1);
    let mut sg: Vec<f64> = Vec::with_capacity(ns + 1);
    let mut inn: Vec<f64> = Vec::with_capacity(ns + 1);
    c.push(y0);
    sg.push(f64::NAN);
    inn.push(0.0);
    let mut cprev = y0;
    let mut sig = f64::NAN;
    let mut win = MedianWin::new();
    for (s, &ys) in y.iter().enumerate().skip(1) {
        let mut e = ys - cprev;
        let ia = e.abs();
        inn.push(ia);
        let mut sgs = f64::NAN;
        if s >= SMIN {
            // the window of `s` is `inn[max(s + 1 - NW, 1) ..= s]`: it is built at `SMIN`, then one value enters (and from `s = NW + 1` one leaves) per second
            if s == SMIN {
                win.reset();
            } else if s > NW {
                if let Some(&old) = inn.get(s - NW) {
                    win.replace(old, ia);
                }
            } else {
                win.insert(ia);
            }
            if s % 10 == 0 || sig.is_nan() {
                let from = if s > NW { s + 1 - NW } else { 1 };
                sig = 1.4826 * win.median(inn.get(from..=s).unwrap_or(&[]));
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
