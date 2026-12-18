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
//! Indices into the tape (`t`, `p`) are relative to the slice the caller gives: the caller adds the offset of its slice to the exit index it reads from X.

use super::coin::CoinGate;
use super::num::f64_from_i64;

pub const MK: f64 = 1.4;
pub const TK: f64 = 3.5;
pub const POS: f64 = 500.0;
pub const BIG: f64 = 1e300;
pub const STEP: i64 = 1000;
pub const KG: f64 = 0.05;
pub const CL: f64 = 4.0;
pub const NW: usize = 1800;
pub const SMIN: usize = 300;
/// The parameters of the walker of the Python kernel (a cells file may still carry only these).
pub const NPAR_LEGACY: usize = 18;
pub const NPAR: usize = 22;

pub const P_STOPCAP: usize = 0;
pub const P_STOPPX: usize = 1;
pub const P_STOPNAT: usize = 2;
pub const P_TAKEPX: usize = 3;
pub const P_TAKENAT: usize = 4;
pub const P_RR: usize = 5;
pub const P_AVGARM: usize = 6;
pub const P_AVGOFF: usize = 7;
pub const P_CUTK: usize = 8;
pub const P_CUTF: usize = 9;
pub const P_BEA: usize = 10;
pub const P_TSA: usize = 11;
pub const P_TSB: usize = 12;
pub const P_TTK: usize = 13;
pub const P_CMODE: usize = 14;
pub const P_FAR: usize = 15;
pub const P_RGK: usize = 16;
pub const P_RGX: usize = 17;
pub const P_OFFD: usize = 18;
pub const P_REST: usize = 19;
pub const P_RGON: usize = 20;
pub const P_RGFAR: usize = 21;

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
                let lo = (s + 1).saturating_sub(NW).max(1);
                if let Some(win) = inn.get(lo..=s) {
                    sig = 1.4826 * median(win, &mut scratch);
                }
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

/// The deepest ladder rung of a fill (price) and its distance from the centre of the decision second (`wick_p5d.deepest_rung`): `jr` = the fill's rung multiple, `maxm` = the largest multiple of the ladder.
pub fn deepest_rung(
    jr: f64,
    maxm: f64,
    sd: f64,
    level: f64,
    unit: f64,
    centre: f64,
    tick: f64,
) -> (f64, f64) {
    let raw = level - sd * (maxm - jr) * unit;
    let deep = if sd > 0.0 {
        (raw / tick + 1e-9).floor() * tick
    } else {
        (raw / tick - 1e-9).ceil() * tick
    };
    (deep, sd * (centre - deep))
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

/// One leg of a fill (a fill has `nlp` legs: one, or two with the far half): its state in the walk (`_close` writes the account and, for the last close, the exit) and the constants of its fill, so a leg is read through ONE lookup.
#[derive(Clone, Copy)]
struct Leg {
    /// The parent fill (its index in `fills`).
    c: usize,
    /// The parent's entry price, rung level, NATR fraction (NaN = unknown), base target.
    ep: f64,
    level: f64,
    natf: f64,
    tgt0: f64,
    /// The parent's own side as given (the end-of-tape close uses it; the walk uses the side of the stack).
    fsd: f64,
    /// 0 not admitted, 1 open, 2 closed.
    st: i8,
    qty: f64,
    acc: f64,
    exk: i64,
    exv: f64,
    exh: i32,
    /// The first print at which the leg's exit order has arrived.
    arrj: usize,
    /// The leg's weight in its fill.
    lw: f64,
    /// 0: the target is the base target / the centre; 1: fixed at `lfix`.
    lmode: i8,
    lfix: f64,
    /// The far half of a two-leg fill (exit code 16 when its own target is hit).
    far: bool,
    /// The fill was cut (the cut order closed a part of it).
    cut: bool,
}

impl Leg {
    /// Close `frac` of the leg's remaining size (`last`: all of it) at price `xp`: its net (bps of the position, both fees) is added to the leg's account.
    #[inline]
    fn close(&mut self, frac: f64, k: usize, xp: f64, how: i32, fee: f64, sd: f64, last: bool) {
        let q = if last { self.qty } else { frac * self.qty };
        self.acc += q * (sd * (xp - self.ep) / self.ep * 1e4 - MK - fee);
        self.qty -= q;
        if last {
            self.qty = 0.0;
            self.st = 2;
            self.exk = k as i64;
            self.exv = xp;
            self.exh = how;
        }
    }
}

/// The stack of one side (0 = long, 1 = short): the open legs in the order of their admission and the state of the stack's orders.
struct Side {
    ol: Vec<usize>,
    npar_open: i32,
    best_ps: f64,
    worst_ps: f64,
    qlp: usize,
    pend_k: i64,
    pend_how: i32,
    pend_cut: i64,
    cut_done: bool,
    armed: bool,
    ts_on: bool,
    be_on: bool,
}

impl Side {
    fn new(nl: usize) -> Side {
        Side {
            ol: Vec::with_capacity(nl),
            npar_open: 0,
            best_ps: 0.0,
            worst_ps: BIG,
            qlp: 0,
            pend_k: -1,
            pend_how: 0,
            pend_cut: -1,
            cut_done: false,
            armed: false,
            ts_on: false,
            be_on: false,
        }
    }
}

/// `_rung_hit`, with the level: `Some(level)` when the print `pk` is at or beyond the stop level of ANY open leg whose exit order has arrived (`far`: of EVERY such leg); the stop = the rung - sd x (rgk x distance + rgx / 100 x rung price).
/// The level is that of the leg crossed first (`far` false: the nearest to the market) or last (`far`: the farthest). A fill without a rung (NaN) is not counted; no counted leg = `None`.
fn rung_level(
    ol: &[usize],
    legs: &[Leg],
    k: usize,
    rg: &[[f64; 2]],
    par: &[f64; NPAR],
    sd: f64,
    pk: f64,
    far: bool,
) -> Option<f64> {
    let mut best: Option<f64> = None; // the level, in the units of sd x price: the largest (nearest) or the smallest (farthest)
    let mut all_hit = true;
    for &l in ol {
        let Some(g) = legs.get(l) else {
            continue;
        };
        if g.arrj > k {
            continue;
        }
        let Some(&[deep, dist]) = rg.get(g.c) else {
            continue;
        };
        if deep.is_nan() {
            continue;
        }
        let mg = par[P_RGK] * dist + par[P_RGX] / 100.0 * deep;
        let lv = deep - sd * mg;
        if sd * (pk - lv) <= 0.0 {
            if !far {
                // the first hit is the exit level of the stack: the nearest to the market (a stop of the legs not yet crossed is farther)
                let better = match best {
                    None => true,
                    Some(b) => sd * lv > sd * b,
                };
                if better {
                    best = Some(lv);
                }
            }
        } else {
            all_hit = false;
        }
        if far {
            let better = match best {
                None => true,
                Some(b) => sd * lv < sd * b,
            };
            if better {
                best = Some(lv);
            }
        }
    }
    if far && !all_hit {
        return None;
    }
    best
}

/// A stop executed at the print of time `tk`: the coin's ladder is off from here (`offd` < 0: for the rest of the window; > 0: for `offd` ms, the time is kept for the coin's later windows).
#[inline]
fn stop_executed(offd: f64, tk: i64, offu: &mut f64, off_out: &mut Vec<f64>) {
    if offd < 0.0 {
        *offu = BIG;
    } else {
        let u = f64_from_i64(tk) + offd;
        if u > *offu {
            *offu = u;
        }
        off_out.push(f64_from_i64(tk));
    }
}

/// The stack of side `s` is closed at the print time `ms` (every leg of its members has its final account): its net $ (the fills' net bps of the 500 $ position, legs weighted) goes to the coin gate. No gate, or no open stack: nothing.
fn gate_stack_closed(
    gate: &mut Option<&mut CoinGate>,
    s: usize,
    legs: &[Leg],
    nlp: usize,
    ms: i64,
    eot: bool,
) {
    let Some(g) = gate.as_mut() else {
        return;
    };
    let mut net = 0.0;
    for &c in g.members(s) {
        for l in legs.get(c * nlp..(c + 1) * nlp).unwrap_or(&[]) {
            net += l.lw * l.acc;
        }
    }
    g.stack_closed(s, ms, net * POS * 1e-4, eot);
}

/// First index `i` with `t[i] >= v` (`np.searchsorted(t, v)`, side left).
#[inline]
fn lower(t: &[i64], v: i64) -> usize {
    t.partition_point(|&x| x < v)
}

/// The grid centre of second `sec` of the window's grid, the second clamped into the grid (`np.clip`); NaN for an empty grid.
#[inline]
fn grid_at(gcx: &[f64], sec: i64) -> f64 {
    let i = usize::try_from(sec)
        .unwrap_or(0)
        .min(gcx.len().saturating_sub(1));
    gcx.get(i).copied().unwrap_or(f64::NAN)
}

/// `stack_walk` of entries 0 - 17 of `par` only (no ladder-off carried over windows): `stack_walk_off` with no earlier stop.
pub fn stack_walk(
    w: &Window,
    fills: &[Fill],
    natf: &[f64],
    cap_usd: f64,
    par: &[f64; NPAR],
    rg: Option<&[[f64; 2]]>,
    x: &mut [[f64; 8]],
) {
    let mut off_out = Vec::new();
    stack_walk_off(w, fills, natf, cap_usd, par, rg, &[], &mut off_out, x);
}

/// `stack_walk`. `fills` sorted by `ie`; `natf` (per fill) the NATR as a fraction of the price (NaN = unknown); `cap_usd` the coin's capital; `rg` per fill (deepest rung price, its distance from the centre) for the stops from the rung, `None` = not used.
/// `x` (one row per fill, 8 columns): exit index of the last leg, its time, its price, its how, net bps of the 500 $ position (halves and cut pieces weighted), mfe, mae (bps of the entry price before fees), cut flag; a fill that the ladder-off time (`P_OFFD`) drops is `-1, 0, 0, -1, 0, 0, 0, 0`.
/// A fill that never gets a leg closed (its entry print is outside the tape) has a NaN row.
/// `off_in` = the exit times (ms) of the stops that executed in the coin's EARLIER windows (used only with `P_OFFD > 0`); `off_out` receives the exit times of the stops that execute in this window (appended, `P_OFFD > 0` only).
pub fn stack_walk_off(
    w: &Window,
    fills: &[Fill],
    natf: &[f64],
    cap_usd: f64,
    par: &[f64; NPAR],
    rg: Option<&[[f64; 2]]>,
    off_in: &[f64],
    off_out: &mut Vec<f64>,
    x: &mut [[f64; 8]],
) {
    stack_walk_gate(w, fills, natf, cap_usd, par, rg, off_in, off_out, None, x);
}

/// `stack_walk_off` with the coin levers of `coin.rs` (TK-1125, the coin gate): `gate` = `None` is `stack_walk_off` byte for byte. With a gate, a fill the gate refuses at its entry print (after the ladder-off check) never happens and its row is
/// `-1, 0, 0, -1, 0, 0, 0, 0`, as for a fill the ladder-off time drops; every stack that closes (all its legs closed, or the end of the tape) reports its net $ and its closing print time to the gate, which pauses / bars the coin from what it has seen so far only.
#[allow(clippy::too_many_lines)]
pub fn stack_walk_gate(
    w: &Window,
    fills: &[Fill],
    natf: &[f64],
    cap_usd: f64,
    par: &[f64; NPAR],
    rg: Option<&[[f64; 2]]>,
    off_in: &[f64],
    off_out: &mut Vec<f64>,
    mut gate: Option<&mut CoinGate>,
    x: &mut [[f64; 8]],
) {
    let (t, p) = (w.t, w.p);
    let n = t.len();
    let nc = fills.len();
    let lat = w.lat;
    let tick = w.tick;
    let half = 0.5 * tick;
    let far_m = par[P_FAR];
    let nlp: usize = if far_m > 0.0 { 2 } else { 1 };
    let nl = nc * nlp;
    let frozen = par[P_CMODE] > 0.0;
    // `npar_open >= par as i64` of the Python, in the float domain: the counts are whole and small, `trunc` is the integer cast
    let cutk_thr = par[P_CUTK].trunc();
    let avgarm_thr = par[P_AVGARM].trunc();
    let mut legs: Vec<Leg> = Vec::with_capacity(nl);
    for (c, f) in fills.iter().enumerate() {
        let (sd, ep) = (f.sd, f.ep);
        let tg = if w.own_gc {
            f.tgt
        } else {
            tick_round(f.level + 1.0 * (grid_at(w.gcx, f.sec) - f.level), sd, tick)
        };
        let base = Leg {
            c,
            ep,
            level: f.level,
            natf: natf.get(c).copied().unwrap_or(f64::NAN),
            tgt0: tg,
            fsd: sd,
            st: 0,
            qty: 1.0,
            acc: 0.0,
            exk: -1,
            exv: 0.0,
            exh: 0,
            arrj: 0,
            lw: 1.0,
            lmode: 0,
            lfix: 0.0,
            far: false,
            cut: false,
        };
        if nlp == 2 {
            let dist = sd * (tg - ep);
            legs.push(Leg {
                lw: 0.5,
                lmode: i8::from(frozen),
                lfix: if frozen { tg } else { 0.0 },
                ..base
            });
            legs.push(Leg {
                lw: 0.5,
                lmode: 1,
                lfix: tick_round(ep + sd * far_m * dist, sd, tick),
                far: true,
                ..base
            });
        } else {
            legs.push(Leg {
                lmode: i8::from(frozen),
                lfix: if frozen { tg } else { 0.0 },
                ..base
            });
        }
    }
    let mut sides = [Side::new(nl), Side::new(nl)];
    let mut nx = 0usize;
    let offd = par[P_OFFD];
    let mut dropped = vec![false; nc]; // fills that never happen: the coin's ladder is off
    let mut offu = 0.0f64; // in this window: no fill happens at a print before this time (ms) after a stop that executed in it
    let mut k: usize = fills.first().map_or(n, |f| f.ie);
    while k < n {
        if sides[0].ol.is_empty() && sides[1].ol.is_empty() {
            let Some(nf) = fills.get(nx) else {
                break;
            };
            if nf.ie > k {
                k = nf.ie;
            }
        }
        let (Some(&tk), Some(&pk)) = (t.get(k), p.get(k)) else {
            break;
        };
        // the print before this one (None at the first print), read only where a leg asks for it
        let prev_p = || k.checked_sub(1).and_then(|i| p.get(i)).copied();
        // 1. admissions of this print
        while let Some(f) = fills.get(nx).filter(|f| f.ie == k) {
            let c = nx;
            let sd = f.sd;
            if offd != 0.0 {
                let tf = f64_from_i64(tk);
                let blocked =
                    tf < offu || (offd > 0.0 && off_in.iter().any(|&o| o <= tf && tf < o + offd));
                if blocked {
                    if let Some(d) = dropped.get_mut(nx) {
                        *d = true;
                    }
                    nx += 1;
                    continue;
                }
            }
            if let Some(g) = gate.as_mut() {
                let dec_ms = w.w0 + f.sec * STEP;
                if g.verdict(tk, lat, dec_ms, natf.get(c).copied().unwrap_or(f64::NAN)) != 0 {
                    if let Some(d) = dropped.get_mut(c) {
                        *d = true;
                    }
                    nx += 1;
                    continue;
                }
            }
            let side = if sd > 0.0 {
                &mut sides[0]
            } else {
                &mut sides[1]
            };
            if side.ol.is_empty() {
                side.best_ps = sd * pk;
                side.worst_ps = BIG;
                side.qlp = k;
                side.pend_k = -1;
                side.pend_cut = -1;
                side.cut_done = false;
                side.armed = false;
                side.ts_on = false;
                side.be_on = false;
            }
            if let Some(g) = gate.as_mut() {
                g.admit(usize::from(sd < 0.0), c, side.ol.is_empty());
            }
            let j = lower(t, tk + lat);
            for l in (c * nlp)..((c + 1) * nlp) {
                if let Some(g) = legs.get_mut(l) {
                    g.st = 1;
                    g.arrj = j;
                    side.ol.push(l);
                }
            }
            side.npar_open += 1;
            nx += 1;
        }
        for (s, side) in sides.iter_mut().enumerate() {
            if side.ol.is_empty() {
                continue;
            }
            let sd = if s == 0 { 1.0 } else { -1.0 };
            side.ol.retain(|&l| legs.get(l).is_some_and(|g| g.st == 1));
            if side.ol.is_empty() {
                continue;
            }
            // 2. orders that arrive at this print
            if side.pend_k == k as i64 {
                for &l in &side.ol {
                    if let Some(g) = legs.get_mut(l) {
                        g.close(1.0, k, pk, side.pend_how, TK, sd, true);
                    }
                }
                side.ol.clear();
                side.npar_open = 0;
                gate_stack_closed(&mut gate, s, &legs, nlp, tk, false);
                if offd != 0.0 && matches!(side.pend_how, 8 | 9 | 17 | 19) {
                    stop_executed(offd, tk, &mut offu, off_out);
                }
                side.pend_k = -1;
                side.pend_cut = -1;
                continue;
            }
            if side.pend_cut == k as i64 {
                for &l in &side.ol {
                    if let Some(g) = legs.get_mut(l) {
                        g.close(par[P_CUTF], k, pk, 18, TK, sd, false);
                        g.cut = true;
                    }
                }
                side.cut_done = true;
                side.pend_cut = -1;
            }
            // 3. the stack
            let mut nsum = 0.0;
            let mut usum = 0.0;
            let mut upl = 0.0;
            let mut nw = 0.0;
            let mut nat = 0.0;
            let mut natok = true;
            let mut nact = 0usize;
            for g in side.ol.iter().filter_map(|&l| legs.get(l)) {
                let wt = POS * g.lw * g.qty;
                let u = wt / g.ep;
                nsum += wt;
                usum += u;
                upl += u * sd * (pk - g.ep);
                if !g.natf.is_nan() {
                    nat += wt * g.natf;
                    nw += wt;
                } else {
                    natok = false;
                }
                if g.arrj <= k {
                    nact += 1;
                }
            }
            let mut avg = nsum / usum;
            let natfr = if natok && nw > 0.0 {
                nat / nw
            } else {
                f64::NAN
            };
            // the cut order of this stack: the cutk-th open fill
            if par[P_CUTK] > 0.0
                && !side.cut_done
                && side.pend_cut < 0
                && f64::from(side.npar_open) >= cutk_thr
            {
                let mut m = lower(t, tk + lat);
                if m <= k {
                    m = k + 1;
                }
                if m < n {
                    side.pend_cut = m as i64;
                }
            }
            // worst print since the stack began (prints at least lat old)
            if par[P_TTK] > 0.0 {
                while side.qlp < k {
                    let (Some(&tq), Some(&pq)) = (t.get(side.qlp), p.get(side.qlp)) else {
                        break;
                    };
                    if tq > tk - lat {
                        break;
                    }
                    let e = sd * pq;
                    if e < side.worst_ps {
                        side.worst_ps = e;
                    }
                    side.qlp += 1;
                }
            }
            // take levels: the nearer to the entry wins
            let mut has_s = false;
            let mut lvl_s = 0.0;
            let mut how_s = 7i32;
            let mut take_d = 0.0;
            if par[P_RR] > 0.0 {
                if par[P_STOPPX] > 0.0 {
                    take_d = par[P_RR] * par[P_STOPPX] / 100.0 * avg;
                } else if par[P_STOPNAT] > 0.0 && !natfr.is_nan() {
                    take_d = par[P_RR] * par[P_STOPNAT] * natfr * avg;
                }
            } else {
                if par[P_TAKEPX] > 0.0 {
                    take_d = par[P_TAKEPX] / 100.0 * avg;
                }
                if par[P_TAKENAT] > 0.0 && !natfr.is_nan() {
                    let dn = par[P_TAKENAT] * natfr * avg;
                    if take_d == 0.0 || dn < take_d {
                        take_d = dn;
                    }
                }
            }
            if take_d > 0.0 {
                has_s = true;
                lvl_s = avg + sd * take_d;
            }
            if par[P_AVGARM] > 0.0 {
                if !side.armed && f64::from(side.npar_open) >= avgarm_thr {
                    side.armed = true;
                }
                if side.armed {
                    let la = avg + sd * par[P_AVGOFF] / 100.0 * avg;
                    if !has_s || sd * (la - lvl_s) < 0.0 {
                        has_s = true;
                        lvl_s = la;
                        how_s = 15;
                    }
                }
            }
            if par[P_TTK] > 0.0 && side.worst_ps < BIG * 0.5 {
                let lt = sd * (side.worst_ps + par[P_TTK] / 100.0 * avg);
                if !has_s || sd * (lt - lvl_s) < 0.0 {
                    has_s = true;
                    lvl_s = lt;
                    how_s = 10;
                }
            }
            if has_s {
                lvl_s = tick_round(lvl_s, sd, tick);
            }
            // 4. the legs
            let mut closed_any = false;
            for &l in &side.ol {
                let Some(g) = legs.get_mut(l) else {
                    continue;
                };
                if g.arrj > k {
                    continue;
                }
                if k == g.arrj {
                    let mut tg0 = if g.lmode == 0 { g.tgt0 } else { g.lfix };
                    if has_s && sd * (lvl_s - tg0) < 0.0 {
                        tg0 = lvl_s;
                    }
                    if prev_p().is_some_and(|pp| sd * (pp - tg0) > half) {
                        g.close(1.0, k, pk, 1, TK, sd, true);
                        closed_any = true;
                        continue;
                    }
                }
                let mut eff;
                let mut how_e;
                if g.lmode == 0 {
                    eff = tick_round(
                        g.level
                            + 1.0 * (grid_at(w.gcx, (tk - lat - w.w0).div_euclid(STEP)) - g.level),
                        sd,
                        tick,
                    );
                    how_e = 0i32;
                } else {
                    eff = g.lfix;
                    how_e = if g.far { 16 } else { 0 };
                }
                let mut used_s = false;
                if has_s && sd * (lvl_s - eff) < 0.0 {
                    eff = lvl_s;
                    how_e = how_s;
                    used_s = true;
                }
                if sd * (pk - eff) > half {
                    if used_s && k > g.arrj && prev_p().is_some_and(|pp| sd * (pp - eff) > half) {
                        g.close(1.0, k, pk, 1, TK, sd, true);
                    } else {
                        g.close(1.0, k, eff, how_e, MK, sd, true);
                    }
                    closed_any = true;
                }
            }
            if closed_any {
                side.ol.retain(|&l| legs.get(l).is_some_and(|g| g.st == 1));
                let mut cnt = 0i32; // open fills of the side = parents with an open leg (the legs of one parent are adjacent in the list)
                let mut last = usize::MAX;
                for g in side.ol.iter().filter_map(|&l| legs.get(l)) {
                    if g.c != last {
                        cnt += 1;
                        last = g.c;
                    }
                }
                side.npar_open = cnt;
                if side.ol.is_empty() {
                    side.pend_k = -1;
                    side.pend_cut = -1;
                    gate_stack_closed(&mut gate, s, &legs, nlp, tk, false);
                    continue;
                }
                nsum = 0.0;
                usum = 0.0;
                upl = 0.0;
                nact = 0;
                for g in side.ol.iter().filter_map(|&l| legs.get(l)) {
                    let wt = POS * g.lw * g.qty;
                    let u = wt / g.ep;
                    nsum += wt;
                    usum += u;
                    upl += u * sd * (pk - g.ep);
                    if g.arrj <= k {
                        nact += 1;
                    }
                }
                avg = nsum / usum;
            }
            // 5. taker triggers on the stack (the order arrives lat later; the first print at or after is the exit)
            if side.pend_k < 0 && nact > 0 {
                let mut trig = 0i32;
                let mut rest_lv = 0.0f64; // the level of a resting stop (par[P_REST])
                let exc = (side.best_ps - sd * avg) / avg * 100.0;
                if par[P_STOPCAP] > 0.0 && cap_usd > 0.0 && upl <= -par[P_STOPCAP] / 100.0 * cap_usd
                {
                    trig = 8;
                    rest_lv = avg - sd * (par[P_STOPCAP] / 100.0 * cap_usd) / usum;
                } else if par[P_STOPPX] > 0.0
                    && sd * (pk - (avg - sd * par[P_STOPPX] / 100.0 * avg)) <= 0.0
                {
                    trig = 9;
                    rest_lv = avg - sd * par[P_STOPPX] / 100.0 * avg;
                } else if par[P_STOPNAT] > 0.0
                    && !natfr.is_nan()
                    && sd * (pk - (avg - sd * par[P_STOPNAT] * natfr * avg)) <= 0.0
                {
                    trig = 17;
                    rest_lv = avg - sd * par[P_STOPNAT] * natfr * avg;
                } else {
                    if let Some(rg) = rg {
                        if par[P_RGK] > 0.0 || par[P_RGX] > 0.0 || par[P_RGON] > 0.0 {
                            if let Some(lv) =
                                rung_level(&side.ol, &legs, k, rg, par, sd, pk, par[P_RGFAR] > 0.0)
                            {
                                trig = 19;
                                rest_lv = lv;
                            }
                        }
                    }
                    if trig == 0 {
                        if par[P_TSB] > 0.0 && !side.ts_on && exc >= par[P_TSA] {
                            side.ts_on = true;
                        }
                        if par[P_BEA] > 0.0 && !side.be_on && exc >= par[P_BEA] {
                            side.be_on = true;
                        }
                        if par[P_TSB] > 0.0
                            && side.ts_on
                            && sd * pk <= side.best_ps - par[P_TSB] / 100.0 * avg
                        {
                            trig = 12;
                        } else if par[P_BEA] > 0.0
                            && side.be_on
                            && sd * (pk - avg * (1.0 + sd * (MK + TK) * 1e-4)) <= 0.0
                        {
                            trig = 13;
                        }
                    }
                }
                if trig > 0 && par[P_REST] > 0.0 && matches!(trig, 8 | 9 | 17 | 19) {
                    // a resting stop order: this print is the exit, at the stop level, taker fee, no order delay
                    for &l in &side.ol {
                        if let Some(g) = legs.get_mut(l) {
                            g.close(1.0, k, rest_lv, trig, TK, sd, true);
                        }
                    }
                    side.ol.clear();
                    side.npar_open = 0;
                    side.pend_k = -1;
                    side.pend_cut = -1;
                    gate_stack_closed(&mut gate, s, &legs, nlp, tk, false);
                    if offd != 0.0 {
                        stop_executed(offd, tk, &mut offu, off_out);
                    }
                } else if trig > 0 {
                    let mut m = lower(t, tk + lat);
                    if m <= k {
                        m = k + 1;
                    }
                    side.pend_k = if m < n { m as i64 } else { n as i64 };
                    side.pend_how = trig;
                }
            }
            // 6. trackers (after the triggers: the best print BEFORE this print is what a trigger sees)
            if sd * pk > side.best_ps {
                side.best_ps = sd * pk;
            }
        }
        k += 1;
    }
    // end of the tape: every leg still open leaves at the last print (taker)
    if let Some((i, &pl)) = n.checked_sub(1).and_then(|i| p.get(i).map(|pl| (i, pl))) {
        for g in legs.iter_mut().filter(|g| g.st == 1) {
            let sd = g.fsd;
            g.close(1.0, i, pl, 3, TK, sd, true);
        }
    }
    if gate.is_some() {
        let t_end = t.last().copied().unwrap_or(0);
        for s in 0..2 {
            gate_stack_closed(&mut gate, s, &legs, nlp, t_end, true);
        }
    }
    for (f, ((xo, cl), &gone)) in fills
        .iter()
        .zip(x.iter_mut().zip(legs.chunks_exact(nlp)).zip(&dropped))
    {
        if gone {
            *xo = [-1.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0];
            continue;
        }
        let (sd, ep) = (f.sd, f.ep);
        let mut net = 0.0;
        let mut kx = -1i64;
        let mut xp = 0.0;
        let mut hw = 0i32;
        for g in cl {
            net += g.lw * g.acc;
            if g.exk >= kx {
                kx = g.exk;
                xp = g.exv;
                hw = g.exh;
            }
        }
        let cut = cl.iter().any(|g| g.cut);
        let (Some(kxu), Some(&tie)) = (usize::try_from(kx).ok(), t.get(f.ie)) else {
            *xo = [f64::NAN; 8];
            continue;
        };
        let Some(&tx) = t.get(kxu) else {
            *xo = [f64::NAN; 8];
            continue;
        };
        let j0 = lower(t, tie + lat);
        let mut mfe = 0.0;
        let mut mae = 0.0;
        for &pm in p.get(j0..=kxu).unwrap_or(&[]) {
            let r = sd * (pm - ep) / ep * 1e4;
            if r > mfe {
                mfe = r;
            }
            if r < mae {
                mae = r;
            }
        }
        *xo = [
            f64_from_i64(kx),
            f64_from_i64(tx),
            xp,
            f64::from(hw),
            net,
            mfe,
            mae,
            if cut { 1.0 } else { 0.0 },
        ];
    }
}
