//! The per-second arrays of one window: the second index of the tape (`levers.second_arrays`), the 1-s range before each second (`wick_only.move_ranges`, its `r1`), the burst features of a window of W seconds
//! (`wick_burst.burst_features`: running low / high, range R, speed V), the rung arrays of family V (`wick_burst.rung_arrays`), the arming mask (`wick_only.gate_mask`) and the selector of the main case
//! (`levers.gate_masks` for `MAIN_SEL` = 1: top 20 by the hour rank, armed 24 h after a wick).
//! Every array has `ns1 = ns + 1` values (one per grid second). Times are `i64` ms; the latency is a whole number of ms (4), so the Python's float arithmetic on whole numbers is exact in `i64`.

use super::filter::STEP;

/// `levers.second_arrays`: second `s` holds the prints with `t` in `[w0 + s STEP + lat, w0 + (s+1) STEP + lat)`; `send[s]` = the index of the first print of the next second; `smin` / `smax` = the lowest / highest price
/// of the second (`+inf` / `-inf` when no print).
pub struct SecArrays {
    pub send: Vec<usize>,
    pub smin: Vec<f64>,
    pub smax: Vec<f64>,
}

pub fn second_arrays(t: &[i64], p: &[f64], w0: i64, lat: i64, ns: usize) -> SecArrays {
    let mut send = Vec::with_capacity(ns);
    let mut smin = Vec::with_capacity(ns);
    let mut smax = Vec::with_capacity(ns);
    let mut j = t.iter().take_while(|&&v| v < w0 + lat).count();
    let mut prints = t
        .get(j..)
        .unwrap_or(&[])
        .iter()
        .zip(p.get(j..).unwrap_or(&[]))
        .peekable();
    for s in 0..ns {
        let edge = w0 + (s as i64 + 1) * STEP + lat;
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        while let Some((_, &v)) = prints.next_if(|&(&tj, _)| tj < edge) {
            if v < lo {
                lo = v;
            }
            if v > hi {
                hi = v;
            }
            j += 1;
        }
        send.push(j);
        smin.push(lo);
        smax.push(hi);
    }
    SecArrays { send, smin, smax }
}

/// The width of a bin of the shared tape index of a window, ms: the four phases of the grid (0 / 250 / 500 / 750 ms) share the 250 ms grid, so a second of any of them is four consecutive bins.
pub const QUARTER: i64 = 250;

/// The prints of a tape cut into bins of `QUARTER` ms on the grid `base + lat + QUARTER k`: `j[k]` = the number of prints consumed by the scan before bin `k` (the prints with `t < base + lat + QUARTER k`, taken in order
/// as `second_arrays` takes them), `lo[k]` / `hi[k]` = the lowest / highest price of the prints of bin `k` (`+inf` / `-inf` when none). Built by one pass over the prints, whatever the number of phases that read it.
pub struct QuarterGrid {
    j: Vec<usize>,
    lo: Vec<f64>,
    hi: Vec<f64>,
}

impl QuarterGrid {
    /// `nq` bins from `base + lat`; the scan is `second_arrays`' own (a print is consumed when `t` is below the edge, the scan stops at the first print that is not).
    pub fn build(t: &[i64], p: &[f64], base: i64, lat: i64, nq: usize) -> QuarterGrid {
        let mut j = Vec::with_capacity(nq + 1);
        let mut lo = Vec::with_capacity(nq);
        let mut hi = Vec::with_capacity(nq);
        let mut n = t.iter().take_while(|&&v| v < base + lat).count();
        j.push(n);
        let mut prints = t
            .get(n..)
            .unwrap_or(&[])
            .iter()
            .zip(p.get(n..).unwrap_or(&[]))
            .peekable();
        let mut edge = base + lat;
        for _ in 0..nq {
            edge += QUARTER;
            let mut l = f64::INFINITY;
            let mut h = f64::NEG_INFINITY;
            while let Some((_, &v)) = prints.next_if(|&(&tj, _)| tj < edge) {
                if v < l {
                    l = v;
                }
                if v > h {
                    h = v;
                }
                n += 1;
            }
            j.push(n);
            lo.push(l);
            hi.push(h);
        }
        QuarterGrid { j, lo, hi }
    }

    /// The prints consumed before bin `k` (a boundary of the grid: `base + lat + QUARTER k`).
    pub fn count_before(&self, k: usize) -> usize {
        self.j.get(k).copied().unwrap_or(0)
    }

    /// `second_arrays(t, p, base + QUARTER qoff, lat, ns)` from the bins: second `s` is the bins `qoff + 4 s ..= qoff + 4 s + 3`; its extremes are the extremes of those bins, `send[s]` the count before bin `qoff + 4 (s + 1)`.
    pub fn seconds(&self, qoff: usize, ns: usize) -> SecArrays {
        let mut send = Vec::with_capacity(ns);
        let mut smin = Vec::with_capacity(ns);
        let mut smax = Vec::with_capacity(ns);
        for s in 0..ns {
            let k = qoff + 4 * s;
            let mut l = f64::INFINITY;
            let mut h = f64::NEG_INFINITY;
            if let (Some(lw), Some(hw)) = (self.lo.get(k..k + 4), self.hi.get(k..k + 4)) {
                for (&a, &b) in lw.iter().zip(hw) {
                    if a < l {
                        l = a;
                    }
                    if b > h {
                        h = b;
                    }
                }
            }
            send.push(self.count_before(k + 4));
            smin.push(l);
            smax.push(h);
        }
        SecArrays { send, smin, smax }
    }
}

/// The shared tape index of one window: the bins of latency 0 (the last print before each second `y`, the extremes of the whole seconds) and of latency `lat` (the second index the scan reads) on the grid of `base`,
/// read by every phase of the window instead of a scan of the prints per phase and array.
pub struct TapeIndex {
    pub base: i64,
    q0: QuarterGrid,
    ql: QuarterGrid,
    nq: usize,
}

impl TapeIndex {
    /// Bins up to the end of the tape at the latest phase; the phases read bins `qoff + 4 s` for `s` up to `ns + 1`.
    pub fn build(t: &[i64], p: &[f64], base: i64, lat: i64) -> TapeIndex {
        let t_last = t.last().copied().unwrap_or(base);
        let ns_max = usize::try_from(((t_last - base).div_euclid(1000) + 2).max(0)).unwrap_or(0);
        let nq = 4 * ns_max + 8;
        TapeIndex {
            base,
            q0: QuarterGrid::build(t, p, base, 0, nq),
            ql: QuarterGrid::build(t, p, base, lat, nq),
            nq,
        }
    }

    /// The bin offset of a phase of the window (`phase` ms after `base`), or `None` when the phase is not on the 250 ms grid.
    pub fn qoff(phase: i64) -> Option<usize> {
        if !(0..1000).contains(&phase) || phase % QUARTER != 0 {
            return None;
        }
        usize::try_from(phase / QUARTER).ok()
    }

    /// Whether the index holds the bins a phase reads for `ns1` seconds.
    pub fn covers(&self, qoff: usize, ns1: usize) -> bool {
        qoff + 4 * ns1 + 4 <= self.nq
    }

    /// `grid_filter`'s `y`: second `s` = the last print before `base + phase + 1000 s` (`first` when there is none), `ns1` values.
    pub fn last_prints(&self, p: &[f64], qoff: usize, ns1: usize) -> Vec<f64> {
        let first = p.first().copied().unwrap_or(f64::NAN);
        (0..ns1)
            .map(|s| {
                let n = self.q0.count_before(qoff + 4 * s);
                n.checked_sub(1)
                    .and_then(|i| p.get(i))
                    .copied()
                    .unwrap_or(first)
            })
            .collect()
    }

    /// `second_arrays(.., lat = 0, ..)` of the phase: only the extremes are read from it (`move_r1`, `burst_base`), `send` is filled too.
    pub fn seconds0(&self, qoff: usize, ns1: usize) -> SecArrays {
        self.q0.seconds(qoff, ns1)
    }

    /// `second_arrays(.., lat, ..)` of the phase.
    pub fn seconds_lat(&self, qoff: usize, ns1: usize) -> SecArrays {
        self.ql.seconds(qoff, ns1)
    }
}

/// `move_ranges`' `r1`: `r1[s]` = the range of the prints of the second `s - 1` (the last whole second before `u_s`, prints with `t < u_s` only), 0 when there was none; `r1[0] = 0`. `s0` = `second_arrays` with `lat = 0`.
pub fn move_r1(s0: &SecArrays, ns1: usize) -> Vec<f64> {
    let mut r1 = vec![0.0; ns1];
    for (r, (&lo, &hi)) in r1.iter_mut().skip(1).zip(s0.smin.iter().zip(&s0.smax)) {
        if lo.is_finite() {
            *r = hi - lo;
        }
    }
    r1
}

/// The shifted second extremes of `burst_features`: index `s` holds the second `s - 1` (known at `u_s`); `r_p` its range (0 when empty).
pub struct BurstBase {
    lo_p: Vec<f64>,
    hi_p: Vec<f64>,
    r_p: Vec<f64>,
}

pub fn burst_base(s0: &SecArrays, ns1: usize) -> BurstBase {
    let mut lo_p = vec![f64::INFINITY; ns1];
    let mut hi_p = vec![f64::NEG_INFINITY; ns1];
    for ((l, h), (&mn, &mx)) in lo_p
        .iter_mut()
        .skip(1)
        .zip(hi_p.iter_mut().skip(1))
        .zip(s0.smin.iter().zip(&s0.smax))
    {
        if mn.is_finite() {
            *l = mn;
            *h = mx;
        }
    }
    let r_p: Vec<f64> = lo_p
        .iter()
        .zip(&hi_p)
        .map(|(&l, &h)| if l.is_finite() { h - l } else { 0.0 })
        .collect();
    BurstBase { lo_p, hi_p, r_p }
}

/// The window of the last `w` values ENDING at index `s` (inclusive), the start padded with `fill` (`wick_burst._roll`): `min` when `want_min` else `max`. Values are never NaN.
fn roll(a: &[f64], w: usize, want_min: bool, fill: f64) -> Vec<f64> {
    if want_min {
        roll_of::<true>(a, w, fill)
    } else {
        roll_of::<false>(a, w, fill)
    }
}

/// The running extreme over blocks of `w` values (van Herk / Gil-Werman): a window is the end of the block before and the start of its own, so three compares a value and no queue. The values of the monotonic deque this
/// replaces (TK-1125), bit for bit: an extreme of equal numbers is the same bits (no NaN, no `-0.0` here).
fn roll_of<const MIN: bool>(a: &[f64], w: usize, fill: f64) -> Vec<f64> {
    let w = w.max(1);
    let pick = |x: f64, y: f64| {
        if (MIN && y < x) || (!MIN && y > x) {
            y
        } else {
            x
        }
    };
    let none = if MIN {
        f64::INFINITY
    } else {
        f64::NEG_INFINITY
    };
    let mut out = Vec::with_capacity(a.len());
    // `end[i]`: the extreme of the block before from its position `i` to its last value; `none` before the first block and past the last position
    let mut end = vec![none; w.min(a.len()) + 1];
    for block in a.chunks(w) {
        let mut run = none;
        for (&x, &e) in block.iter().zip(end.iter().skip(1)) {
            run = pick(run, x);
            out.push(pick(e, run));
        }
        if block.len() == w {
            let mut run = none;
            for (e, &x) in end.iter_mut().zip(block).rev() {
                run = pick(run, x);
                *e = run;
            }
        }
    }
    // the padded part of the window: `w - 1 - s` values of `fill`
    for x in out.iter_mut().take(w - 1) {
        *x = pick(*x, fill);
    }
    out
}

/// The features of one window of `w` seconds: `low` / `high` = the running extreme (prints before the second, and the last print `y`), `r = high - low`, `v` = the largest 1-s range inside the window.
pub struct Burst {
    pub low: Vec<f64>,
    pub high: Vec<f64>,
    pub r: Vec<f64>,
    pub v: Vec<f64>,
}

pub fn burst_features(bb: &BurstBase, y: &[f64], w: usize) -> Burst {
    let rl = roll(&bb.lo_p, w, true, f64::INFINITY);
    let rh = roll(&bb.hi_p, w, false, f64::NEG_INFINITY);
    let v = roll(&bb.r_p, w, false, 0.0);
    let low: Vec<f64> = rl.iter().zip(y).map(|(a, b)| a.min(*b)).collect();
    let high: Vec<f64> = rh.iter().zip(y).map(|(a, b)| a.max(*b)).collect();
    let r: Vec<f64> = high.iter().zip(&low).map(|(h, l)| h - l).collect();
    Burst { low, high, r, v }
}

/// The same features computed ONLY at the seconds of `act` (the arming mask), by a direct scan of the `w` seconds of each: the engines read the features at armed seconds alone (the scan skips an unarmed second whole, the
/// share and the ladder are read at the armed second of a fill, the share mask of the R2 gate is ANDed with `act`), and the armed seconds are few, so this costs `w` steps per armed second instead of three
/// running-extreme passes over every second of the window. The other seconds hold NaN (a read there would show). Bit for bit the values of `burst_features` at the armed seconds (min / max are exact).
pub fn burst_features_at(bb: &BurstBase, y: &[f64], w: usize, act: &[bool]) -> Burst {
    let n = y.len();
    // the four arrays start as NaN in one fill each; only the armed seconds are visited and written
    let mut low = vec![f64::NAN; n];
    let mut high = vec![f64::NAN; n];
    let mut r = vec![f64::NAN; n];
    let mut v = vec![f64::NAN; n];
    let armed = act.iter().zip(y).enumerate().filter(|(_, (&on, _))| on);
    for (s, (_, &ys)) in armed {
        let a = (s + 1).saturating_sub(w);
        let (Some(lo_w), Some(hi_w), Some(r_w)) =
            (bb.lo_p.get(a..=s), bb.hi_p.get(a..=s), bb.r_p.get(a..=s))
        else {
            continue;
        };
        // one pass over the three windows; the values are never NaN (finite prices, +-inf for a second without prints), so the plain compares equal `min` / `max` bit for bit
        let (mut lo, mut hi, mut vv) = (f64::INFINITY, f64::NEG_INFINITY, 0.0f64);
        for ((&l, &h), &rr) in lo_w.iter().zip(hi_w).zip(r_w) {
            if l < lo {
                lo = l;
            }
            if h > hi {
                hi = h;
            }
            if rr > vv {
                vv = rr;
            }
        }
        let (l, h) = (lo.min(ys), hi.max(ys));
        if let (Some(lo_o), Some(hi_o), Some(r_o), Some(v_o)) =
            (low.get_mut(s), high.get_mut(s), r.get_mut(s), v.get_mut(s))
        {
            *lo_o = l;
            *hi_o = h;
            *r_o = h - l;
            *v_o = vv;
        }
    }
    Burst { low, high, r, v }
}

/// `wick_only.gate_mask`: the selector's armed seconds AND (sigma known AND the 1-s range >= `k` sigma).
pub fn gate_mask(sel: &[bool], r: &[f64], sg: &[f64], k: f64) -> Vec<bool> {
    sel.iter()
        .zip(r)
        .zip(sg)
        .map(|((&sl, &rr), &g)| sl && !g.is_nan() && rr >= k * g)
        .collect()
}

/// The selector of the main case (`levers.SELECTORS[1]`: `n` = 20, `k` = 1 wick, `w` = 24 h): a second is armed when the coin had at least `k` known wicks (`tk`, sorted ms) in the last `w` ms AND the coin's hour rank
/// (`rank[h]`, `h` = hours since `t0_ms`) is in `1..=n`. Computed for the seconds `lo..hi` of the grid (`us = w0 + s STEP`), false elsewhere (`gate_masks` of the window only).
pub struct Selector {
    pub n: i64,
    pub k: i64,
    pub w_ms: i64,
}

pub const MAIN_SELECTOR: Selector = Selector {
    n: 20,
    k: 1,
    w_ms: 24 * 60 * 60_000,
};

pub fn sel_mask(
    sel: &Selector,
    w0: i64,
    lo: usize,
    hi: usize,
    ns1: usize,
    tk: &[i64],
    rank: &[i16],
    t0_ms: i64,
) -> Vec<bool> {
    let mut m = vec![false; ns1];
    for (s, slot) in m.iter_mut().enumerate().take(hi.min(ns1)).skip(lo) {
        *slot = sel.armed_at(w0 + (s as i64) * STEP, tk, rank, t0_ms);
    }
    m
}

impl Selector {
    /// The selector at the grid second that starts at `us`: `k` known wicks in the last `w_ms` AND the coin's hour rank in `1..=n`.
    #[must_use]
    pub fn armed_at(&self, us: i64, tk: &[i64], rank: &[i16], t0_ms: i64) -> bool {
        let hi_c = tk.partition_point(|&x| x <= us);
        let lo_c = tk.partition_point(|&x| x <= us - self.w_ms);
        let mut ok = i64::try_from(hi_c.saturating_sub(lo_c)).unwrap_or(i64::MAX) >= self.k;
        if ok && self.n > 0 {
            let h = (us - t0_ms).div_euclid(3_600_000);
            let rk = usize::try_from(h)
                .ok()
                .and_then(|hu| rank.get(hu))
                .map_or(0, |&r| i64::from(r));
            ok = rk >= 1 && rk <= self.n;
        }
        ok
    }
}

/// The first index `s` with `w0 + s STEP >= x` (`np.searchsorted(us, x, 'left')`), clamped to `0..=n`.
pub fn grid_left(w0: i64, x: i64, n: usize) -> usize {
    let d = x - w0;
    let s = if d <= 0 { 0 } else { (d + STEP - 1) / STEP };
    usize::try_from(s).unwrap_or(usize::MAX).min(n)
}

/// The number of grid seconds with `w0 + s STEP <= x` (`np.searchsorted(us, x, 'right')`), clamped to `0..=n`.
pub fn grid_right(w0: i64, x: i64, n: usize) -> usize {
    let d = x - w0;
    let s = if d < 0 { 0 } else { d / STEP + 1 };
    usize::try_from(s).unwrap_or(usize::MAX).min(n)
}
