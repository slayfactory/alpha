//! The 1-s grid filter of the coin (`coin_fit.grid_filter`) and the tick rounding (`levers.tick_round`). `grid_filter` is the walker's (`src/wickwalk/kernel.rs` of branch t3/stack-walker-rust-port, commit 612a8d367) with ONE change: the median of the last 1 800 innovations every 10 s is read from an incrementally
//! sorted window (`SortedWin`, in blocks) instead of a copy and a selection per query; the values are the same bit for bit (test `incremental_median_equals_the_selection`, and the golden against numba).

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

/// The block length of `SortedWin`: a block holds `BLK ..= 2 BLK` values (one is split when it reaches `2 BLK + 1`).
const BLK: usize = 64;

/// The sorted window of the innovations (`NW` newest values, ascending by `total_cmp`), kept incrementally in blocks of `BLK ..= 2 BLK` values: a value leaves and a value enters with one search over the block ends, one binary search in
/// the block and a move of at most `2 BLK` values each, not a rotation of the span between their places in one array of 1 800 values (about 600 on average). The multiset is the same, so the median every 10 s (two reads walking
/// the block lengths) is the same value bit for bit. `np.median` of the window: the middle value, or the mean of the two middle ones `(a + b) / 2`.
pub(crate) struct SortedWin {
    blocks: Vec<Vec<f64>>,
    n: usize,
}

impl SortedWin {
    pub(crate) fn with_capacity(n: usize) -> SortedWin {
        SortedWin {
            blocks: Vec::with_capacity(n / BLK + 2),
            n: 0,
        }
    }

    /// The window from scratch (the first query: `SMIN` values).
    pub(crate) fn reset(&mut self, vals: &[f64]) {
        let mut sorted = vals.to_vec();
        sorted.sort_unstable_by(f64::total_cmp);
        self.blocks.clear();
        for ch in sorted.chunks(BLK + BLK / 2) {
            let mut b = Vec::with_capacity(2 * BLK + 1);
            b.extend_from_slice(ch);
            self.blocks.push(b);
        }
        self.n = sorted.len();
    }

    /// The first place whose value is not below `x`: (block, index in it); the end of the last block when every value is below.
    fn lower(&self, x: f64) -> (usize, usize) {
        let b = self
            .blocks
            .partition_point(|blk| blk.last().is_some_and(|l| l.total_cmp(&x).is_lt()));
        match self.blocks.get(b) {
            Some(blk) => (b, blk.partition_point(|a| a.total_cmp(&x).is_lt())),
            None => (
                b.saturating_sub(1),
                self.blocks.get(b.saturating_sub(1)).map_or(0, Vec::len),
            ),
        }
    }

    pub(crate) fn insert(&mut self, x: f64) {
        if self.blocks.is_empty() {
            let mut b = Vec::with_capacity(2 * BLK + 1);
            b.push(x);
            self.blocks.push(b);
            self.n = 1;
            return;
        }
        let (b, j) = self.lower(x);
        let mut split = None;
        if let Some(blk) = self.blocks.get_mut(b) {
            blk.insert(j, x);
            if blk.len() > 2 * BLK {
                let mut tail = Vec::with_capacity(2 * BLK + 1);
                tail.extend_from_slice(blk.get(BLK..).unwrap_or(&[]));
                blk.truncate(BLK);
                split = Some(tail);
            }
        }
        if let Some(tail) = split {
            self.blocks.insert(b + 1, tail);
        }
        self.n += 1;
    }

    /// `old` (present in the window) leaves, `new` enters.
    pub(crate) fn replace(&mut self, old: f64, new: f64) {
        let (b, j) = self.lower(old);
        let mut emptied = false;
        if let Some(blk) = self.blocks.get_mut(b) {
            if j < blk.len() {
                blk.remove(j);
                self.n -= 1;
            }
            emptied = blk.is_empty();
        }
        if emptied {
            self.blocks.remove(b);
        }
        self.insert(new);
    }

    /// The value at rank `k` (0 = the lowest).
    fn nth(&self, k: usize) -> Option<f64> {
        let mut k = k;
        for blk in &self.blocks {
            if k < blk.len() {
                return blk.get(k).copied();
            }
            k -= blk.len();
        }
        None
    }

    pub(crate) fn median(&self) -> f64 {
        let mid = self.n >> 1;
        if self.n & 1 == 1 {
            self.nth(mid).unwrap_or(f64::NAN)
        } else {
            match (mid.checked_sub(1).and_then(|m| self.nth(m)), self.nth(mid)) {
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
