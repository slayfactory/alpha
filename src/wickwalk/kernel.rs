//! The kernels: the 1-s grid filter, the centre with memory, the tick rounding, the deepest rung and the STACK walker (`wick_r5_kernel.stack_walk`, every line in the order of the Python).
//!
//! `stack_walk` walks ONE window of one coin and one cell: the candidates ([`Fill`], sorted by the entry print) are admitted in the order of their entry print; every open same-side leg belongs to ONE stack (side 0 = long, 1 = short).
//! Parameters `par` (NPAR = 22, every distance in PERCENT) and the output columns X (8) are those of the Python docstring (`wick_r5_kernel.py`, entries 0 - 17); the indices are the `P_*` constants.
//! Entries 18 - 21 (TK-1125 gap rows 5 / 6; all 0 = the walker of entries 0 - 17 bit by bit, the cells file of 18 parameters is padded with zeros):
//! * `P_OFFD` 18 (ladder off at a stop): the coin's ladder is OFF after any stop that EXECUTES (the print at which the stop order fills; how 8 / 9 / 17 / 19): -1 = for the rest of the window, x > 0 = for x ms after that print (carried across the coin's later windows through `off_in` / `off_out`);
//!   a fill whose entry print falls in the off time never happens (its X row is `-1, 0, 0, -1, 0, 0, 0, 0`); a fill admitted between the trigger and the execution is closed with the stack, as before.
//! * `P_REST` 19 (resting stop order): 1 = the stop (how 8 / 9 / 17 / 19) is an order already on the book: the print that crosses its level is the exit, AT the level, taker fee, no order delay (the favourable bound: no gap slippage); 0 = the taker sent `lat` later at the first print after.
//!   A stack stop is one level: how 8 / 9 / 17 the stack's own level, how 19 the stop level of the leg that is crossed first (`P_RGFAR` 0) or last (`P_RGFAR` 1); every leg of the side leaves at that level.
//! * `P_RGON` 20: 1 = the rung stop (how 19) is armed even with `P_RGK = P_RGX = 0` (the stop AT the rung).
//! * `P_RGFAR` 21: 1 = the rung stop fires when the print is at or beyond the stop level of EVERY open leg whose exit order has arrived (the farthest stop of the open fills); 0 = of ANY (the nearest, P5d).
//!
//! Entries 22 - 25 (TK-1125 size levers; all 0 = the walker of entries 0 - 21 bit by bit, a cells file of 18 or 22 parameters is padded with zeros):
//! * `P_SCUTR` 22 (size cut in loss): when the stack's marked loss `upl` reaches `P_SCUTR` R (1 R = 1 % of the coin's capital, the unit of `P_STOPCAP`) a taker order sent `lat` later reduces EVERY open leg of the stack by the fraction `P_SCUTF`, once per stack;
//!   unlike the old cut (`P_CUTK`), the cut shows in the marks: the size path of a fill (`stack_walk_sized`, output `szo`) lets `mtm::mtm_add` mark the rest of it at `1 - f` and book the cut piece at the cut second.
//! * `P_SCUTF` 23: the fraction of the open size that the size cut closes (0.25 / 0.5 / 0.75).
//! * `P_NATRSZ` 24: 1 = the size of a fill is scaled by `K / natf` (inverse to the coin's NATR; `K` matches the base's total exposure, computed by the driver over the fills file); read by the driver (`run.rs`), the kernel takes the multiplier of every fill in `sz_in`.
//! * `P_RWT` 25: the tilt `a` of the rung weights, `w_j = 1 + a (1 - 2 j / (L - 1))` for the rung index `j` of `L` rungs (the weights of one ladder sum to `L`: the same total size when every rung fills); a > 0 front-loaded (shallow rungs heavier), a < 0 back-loaded; read by the driver.
//!
//! Every size multiplier scales the fill's size (the stack's sums, the loss trigger, the net of column 4 of `x`, the marks), so a cell's money and marks are in $ of the sized positions.
//!
//! Indices into the tape (`t`, `p`) are relative to the slice the caller gives: the caller adds the offset of its slice to the exit index it reads from X.

use crate::wickentry::filter::FilterParams;

pub const MK: f64 = 1.4;
pub const TK: f64 = 3.5;
pub const POS: f64 = 500.0;
pub const BIG: f64 = 1e300;
pub const STEP: i64 = 1000;
pub const KG: f64 = 0.05;
pub const CL: f64 = 4.0;
pub const NW: usize = 1800;
pub const SMIN: usize = 300;
pub const NPAR: usize = 26;

/// The target rounded in favour of the passive side: up for a buy position (`sd > 0`), down for a sell (`levers.tick_round`).
#[inline]
pub fn tick_round(x: f64, sd: f64, tick: f64) -> f64 {
    if sd > 0.0 {
        (x / tick - 1e-9).ceil() * tick
    } else {
        (x / tick + 1e-9).floor() * tick
    }
}

/// `np.median` of a slice without NaN (numba: the mean of the two middle values is `(a + b) / 2`); `scratch` is reused. An empty slice gives NaN.
fn median(v: &[f64], scratch: &mut Vec<f64>) -> f64 {
    scratch.clear();
    scratch.extend_from_slice(v);
    let n = scratch.len();
    if n == 0 {
        return f64::NAN;
    }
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
/// A tape without a print has no grid: NaN everywhere.
pub fn grid_filter(t: &[i64], p: &[f64], w0: i64, ns: usize) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    grid_filter_fp(t, p, w0, ns, &FilterParams::LIVE)
}

/// `grid_filter` with the filter constants as arguments (`FilterParams`, the walker's OWN copy of the recursion: the retune's equality gate compares it with the entry engine's); `FilterParams::LIVE` gives the values of the constants bit for bit.
pub fn grid_filter_fp(
    t: &[i64],
    p: &[f64],
    w0: i64,
    ns: usize,
    fp: &FilterParams,
) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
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
    let mut scratch: Vec<f64> = Vec::with_capacity(NW + 1);
    for (s, &ys) in y.iter().enumerate().skip(1) {
        let mut e = ys - cprev;
        inn.push(e.abs());
        let mut sgs = f64::NAN;
        if s >= SMIN {
            if s % 10 == 0 || sig.is_nan() {
                let lo = (s + 1).saturating_sub(fp.nw).max(1);
                if let Some(win) = inn.get(lo..=s) {
                    sig = 1.4826 * median(win, &mut scratch);
                }
            }
            let fl = fp.sfloor * cprev;
            sgs = if sig > fl { sig } else { fl };
            let lim = fp.cl * sgs;
            if e > lim {
                e = lim;
            } else if e < -lim {
                e = -lim;
            }
        }
        cprev += fp.kg * e;
        c.push(cprev);
        sg.push(sgs);
    }
    (y, c, sg)
}

/// `wick_r5_kernel.centre_tau`: the 1-s grid centre with the gain `kg` (memory 1 / kg seconds) on the base's own `y` and sigma; `kg = 0.05` reproduces `c` of `grid_filter` bit by bit.
/// `y` and `sg` have one value per second; the result has as many values as the shorter of the two (an empty `y` gives an empty centre).
pub fn centre_tau(y: &[f64], sg: &[f64], kg: f64) -> Vec<f64> {
    let mut c = Vec::with_capacity(y.len());
    let Some(&y0) = y.first() else {
        return c;
    };
    c.push(y0);
    let mut cprev = y0;
    for (s, (&ys, &sgs)) in y.iter().zip(sg).enumerate().skip(1) {
        let mut e = ys - cprev;
        if s >= SMIN {
            let lim = CL * sgs;
            if e > lim {
                e = lim;
            } else if e < -lim {
                e = -lim;
            }
        }
        cprev += kg * e;
        c.push(cprev);
    }
    c
}

/// One candidate fill of a window (the rows of `gen_candidates_r2`; fills are fixed, an exit does not move an entry), sorted by `ie`.
#[derive(Clone, Copy, Debug)]
pub struct Fill {
    /// +1 long, -1 short.
    pub sd: f64,
    /// Index of the entry print in the tape slice given to the walker.
    pub ie: usize,
    /// Entry price.
    pub ep: f64,
    /// The rung level of the fill.
    pub level: f64,
    /// The stored target (`tick_round` of the centre at the decision, f = 1); used when `own_gc`.
    pub tgt: f64,
    /// The decision second of the fill on the grid.
    pub sec: i64,
}

/// One window, one coin: the tape slice and the 1-s centre grid the exits read.
pub struct Window<'a> {
    pub t: &'a [i64],
    pub p: &'a [f64],
    pub tick: f64,
    /// Order delay, ms (`coin_fit.LAT` = 4).
    pub lat: i64,
    /// The 1-s grid centre used for the exits (own_gc: the base centre `c`).
    pub gcx: &'a [f64],
    /// True: the stored target `Fill::tgt` is used (the base centre); false: `gcx` gives the target too (the centre-with-memory cells).
    pub own_gc: bool,
    /// The grid origin (ms) of `gcx`.
    pub w0: i64,
}

/// Hooks of the size-lever nulls (`sizenull`), all optional: `Ext::default()` is the walker as it was.
#[derive(Default)]
pub struct Ext<'a> {
    /// external size-cut triggers `(side, print)`, sorted: at that print the stack of the side (0 = long, 1 = short) is sent the size-cut order if it has an arrived leg and no cut yet; this REPLACES the loss test of `P_SCUTR`
    pub scut_at: Option<&'a [(usize, usize)]>,
    /// receives one `[side, print where the first leg's order has arrived, last print at which the stack had an open leg]` per stack, in the order the stacks end
    pub lives: Option<&'a mut Vec<[usize; 3]>>,
}

/// First index `i` with `t[i] >= v` (`np.searchsorted(t, v)`, side left).
#[inline]
pub fn lower(t: &[i64], v: i64) -> usize {
    t.partition_point(|&x| x < v)
}

/// The grid centre of second `sec` of the window's grid, the second clamped into the grid (`np.clip`); NaN for an empty grid.
#[inline]
pub fn grid_at(gcx: &[f64], sec: i64) -> f64 {
    let i = usize::try_from(sec)
        .unwrap_or(0)
        .min(gcx.len().saturating_sub(1));
    gcx.get(i).copied().unwrap_or(f64::NAN)
}
