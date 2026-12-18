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

/// `wick_r5_kernel.centre_tau`: the 1-s grid centre with the gain `kg` (memory 1 / kg seconds) on the base's own `y` and sigma; `kg = 0.05` reproduces `c` of `grid_filter` bit by bit.
pub fn centre_tau(y: &[f64], sg: &[f64], kg: f64) -> Vec<f64> {
    let ns = y.len();
    let mut c = vec![0.0; ns];
    c[0] = y[0];
    for s in 1..ns {
        let mut e = y[s] - c[s - 1];
        if s >= SMIN {
            let lim = CL * sg[s];
            if e > lim {
                e = lim;
            } else if e < -lim {
                e = -lim;
            }
        }
        c[s] = c[s - 1] + kg * e;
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

/// Per-leg state of the walker (`_close` writes the account and, for the last close, the exit).
struct Legs {
    st: Vec<i8>,
    qty: Vec<f64>,
    acc: Vec<f64>,
    exk: Vec<i64>,
    exv: Vec<f64>,
    exh: Vec<i64>,
}

impl Legs {
    /// Close `frac` of the leg's remaining size (`last`: all of it) at price `xp`: its net (bps of the position, both fees) is added to the leg's account.
    #[inline]
    #[allow(clippy::too_many_arguments)]
    fn close(
        &mut self,
        l: usize,
        frac: f64,
        k: usize,
        xp: f64,
        how: i64,
        fee: f64,
        ep: f64,
        sd: f64,
        last: bool,
    ) {
        let q = if last {
            self.qty[l]
        } else {
            frac * self.qty[l]
        };
        self.acc[l] += q * (sd * (xp - ep) / ep * 1e4 - MK - fee);
        self.qty[l] -= q;
        if last {
            self.qty[l] = 0.0;
            self.st[l] = 2;
            self.exk[l] = k as i64;
            self.exv[l] = xp;
            self.exh[l] = how;
        }
    }
}

/// `_rung_hit`, with the level: `Some(level)` when the print `pk` is at or beyond the stop level of ANY open leg whose exit order has arrived (`far`: of EVERY such leg); the stop = the rung - sd x (rgk x distance + rgx / 100 x rung price).
/// The level is that of the leg crossed first (`far` false: the nearest to the market) or last (`far`: the farthest). A fill without a rung (NaN) is not counted; no counted leg = `None`.
fn rung_level(
    ol: &[usize],
    arrj: &[usize],
    k: usize,
    nlp: usize,
    rg: &[[f64; 2]],
    par: &[f64; NPAR],
    sd: f64,
    pk: f64,
    far: bool,
) -> Option<f64> {
    let mut best: Option<f64> = None; // the level, in the units of sd x price: the largest (nearest) or the smallest (farthest)
    let mut all_hit = true;
    for &l in ol {
        if arrj[l] > k {
            continue;
        }
        let c = l / nlp;
        let deep = rg[c][0];
        if deep.is_nan() {
            continue;
        }
        let mg = par[P_RGK] * rg[c][1] + par[P_RGX] / 100.0 * deep;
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
        let u = tk as f64 + offd;
        if u > *offu {
            *offu = u;
        }
        off_out.push(tk as f64);
    }
}

/// First index `i` with `t[i] >= v` (`np.searchsorted(t, v)`, side left).
#[inline]
fn lower(t: &[i64], v: i64) -> usize {
    t.partition_point(|&x| x < v)
}

/// `stack_walk` of entries 0 - 17 of `par` only (no ladder-off carried over windows): `stack_walk_off` with no earlier stop.
#[allow(clippy::too_many_lines)]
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
/// `off_in` = the exit times (ms) of the stops that executed in the coin's EARLIER windows (used only with `P_OFFD > 0`); `off_out` receives the exit times of the stops that execute in this window (appended, `P_OFFD > 0` only).
#[allow(clippy::too_many_lines)]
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
    let (t, p) = (w.t, w.p);
    let n = t.len();
    let nc = fills.len();
    let lat = w.lat;
    let tick = w.tick;
    let half = 0.5 * tick;
    let ns = w.gcx.len();
    let far_m = par[P_FAR];
    let nlp: usize = if far_m > 0.0 { 2 } else { 1 };
    let nl = nc * nlp;
    let mut lg = Legs {
        st: vec![0; nl],
        qty: vec![1.0; nl],
        acc: vec![0.0; nl],
        exk: vec![-1; nl],
        exv: vec![0.0; nl],
        exh: vec![0; nl],
    };
    let mut arrj = vec![0usize; nl];
    let mut lw = vec![0.0; nl];
    let mut lfix = vec![0.0; nl];
    let mut lmode = vec![0i8; nl];
    let mut tgt0 = vec![0.0; nc];
    let mut cutflag = vec![0.0; nc];
    let frozen = par[P_CMODE] > 0.0;
    for c in 0..nc {
        let f = &fills[c];
        let (sd, ep) = (f.sd, f.ep);
        let s0 = f.sec.clamp(0, ns as i64 - 1) as usize;
        let tg = if w.own_gc {
            f.tgt
        } else {
            tick_round(f.level + 1.0 * (w.gcx[s0] - f.level), sd, tick)
        };
        tgt0[c] = tg;
        if nlp == 2 {
            let dist = sd * (tg - ep);
            lw[2 * c] = 0.5;
            lw[2 * c + 1] = 0.5;
            lmode[2 * c + 1] = 1;
            lfix[2 * c + 1] = tick_round(ep + sd * far_m * dist, sd, tick);
            if frozen {
                lmode[2 * c] = 1;
                lfix[2 * c] = tg;
            }
        } else {
            lw[c] = 1.0;
            if frozen {
                lmode[c] = 1;
                lfix[c] = tg;
            }
        }
    }
    let mut olist: [Vec<usize>; 2] = [Vec::with_capacity(nl), Vec::with_capacity(nl)];
    let mut npar_open = [0i64; 2];
    let mut best_ps = [0.0f64; 2];
    let mut worst_ps = [BIG; 2];
    let mut qlp = [0usize; 2];
    let mut pend_k = [-1i64; 2];
    let mut pend_how = [0i64; 2];
    let mut pend_cut = [-1i64; 2];
    let mut cut_done = [false; 2];
    let mut armed = [false; 2];
    let mut ts_on = [false; 2];
    let mut be_on = [false; 2];
    let mut nx = 0usize;
    let offd = par[P_OFFD];
    let mut dropped = vec![false; nc]; // fills that never happen: the coin's ladder is off
    let mut offu = 0.0f64; // in this window: no fill happens at a print before this time (ms) after a stop that executed in it
    let mut k: usize = if nc > 0 { fills[0].ie } else { n };
    while k < n {
        if olist[0].is_empty() && olist[1].is_empty() {
            if nx >= nc {
                break;
            }
            if fills[nx].ie > k {
                k = fills[nx].ie;
            }
        }
        let tk = t[k];
        let pk = p[k];
        // 1. admissions of this print
        while nx < nc && fills[nx].ie == k {
            let c = nx;
            if offd != 0.0 {
                let tf = tk as f64;
                let mut blocked = tf < offu;
                if !blocked && offd > 0.0 {
                    blocked = off_in.iter().any(|&o| o <= tf && tf < o + offd);
                }
                if blocked {
                    dropped[c] = true;
                    nx += 1;
                    continue;
                }
            }
            let sd = fills[c].sd;
            let s = if sd > 0.0 { 0 } else { 1 };
            if olist[s].is_empty() {
                best_ps[s] = sd * pk;
                worst_ps[s] = BIG;
                qlp[s] = k;
                pend_k[s] = -1;
                pend_cut[s] = -1;
                cut_done[s] = false;
                armed[s] = false;
                ts_on[s] = false;
                be_on[s] = false;
            }
            let j = lower(t, tk + lat);
            for q in 0..nlp {
                let l = c * nlp + q;
                lg.st[l] = 1;
                arrj[l] = j;
                olist[s].push(l);
            }
            npar_open[s] += 1;
            nx += 1;
        }
        for s in 0..2 {
            if olist[s].is_empty() {
                continue;
            }
            let sd = if s == 0 { 1.0 } else { -1.0 };
            olist[s].retain(|&l| lg.st[l] == 1);
            if olist[s].is_empty() {
                continue;
            }
            // 2. orders that arrive at this print
            if pend_k[s] == k as i64 {
                for &l in &olist[s] {
                    let c = l / nlp;
                    lg.close(l, 1.0, k, pk, pend_how[s], TK, fills[c].ep, sd, true);
                }
                olist[s].clear();
                npar_open[s] = 0;
                if offd != 0.0 && matches!(pend_how[s], 8 | 9 | 17 | 19) {
                    stop_executed(offd, tk, &mut offu, off_out);
                }
                pend_k[s] = -1;
                pend_cut[s] = -1;
                continue;
            }
            if pend_cut[s] == k as i64 {
                for &l in &olist[s] {
                    let c = l / nlp;
                    lg.close(l, par[P_CUTF], k, pk, 18, TK, fills[c].ep, sd, false);
                    cutflag[c] = 1.0;
                }
                cut_done[s] = true;
                pend_cut[s] = -1;
            }
            // 3. the stack
            let mut nsum = 0.0;
            let mut usum = 0.0;
            let mut upl = 0.0;
            let mut nw = 0.0;
            let mut nat = 0.0;
            let mut natok = true;
            let mut nact = 0usize;
            for &l in &olist[s] {
                let c = l / nlp;
                let wt = POS * lw[l] * lg.qty[l];
                let u = wt / fills[c].ep;
                nsum += wt;
                usum += u;
                upl += u * sd * (pk - fills[c].ep);
                if !natf[c].is_nan() {
                    nat += wt * natf[c];
                    nw += wt;
                } else {
                    natok = false;
                }
                if arrj[l] <= k {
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
                && !cut_done[s]
                && pend_cut[s] < 0
                && npar_open[s] >= par[P_CUTK] as i64
            {
                let mut m = lower(t, tk + lat);
                if m <= k {
                    m = k + 1;
                }
                if m < n {
                    pend_cut[s] = m as i64;
                }
            }
            // worst print since the stack began (prints at least lat old)
            if par[P_TTK] > 0.0 {
                while qlp[s] < k && t[qlp[s]] <= tk - lat {
                    let e = sd * p[qlp[s]];
                    if e < worst_ps[s] {
                        worst_ps[s] = e;
                    }
                    qlp[s] += 1;
                }
            }
            // take levels: the nearer to the entry wins
            let mut has_s = false;
            let mut lvl_s = 0.0;
            let mut how_s = 7i64;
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
                if !armed[s] && npar_open[s] >= par[P_AVGARM] as i64 {
                    armed[s] = true;
                }
                if armed[s] {
                    let la = avg + sd * par[P_AVGOFF] / 100.0 * avg;
                    if !has_s || sd * (la - lvl_s) < 0.0 {
                        has_s = true;
                        lvl_s = la;
                        how_s = 15;
                    }
                }
            }
            if par[P_TTK] > 0.0 && worst_ps[s] < BIG * 0.5 {
                let lt = sd * (worst_ps[s] + par[P_TTK] / 100.0 * avg);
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
            for qi in 0..olist[s].len() {
                let l = olist[s][qi];
                if arrj[l] > k {
                    continue;
                }
                let c = l / nlp;
                let ep = fills[c].ep;
                if k == arrj[l] {
                    let mut tg0 = if lmode[l] == 0 { tgt0[c] } else { lfix[l] };
                    if has_s && sd * (lvl_s - tg0) < 0.0 {
                        tg0 = lvl_s;
                    }
                    if k > 0 && sd * (p[k - 1] - tg0) > half {
                        lg.close(l, 1.0, k, pk, 1, TK, ep, sd, true);
                        closed_any = true;
                        continue;
                    }
                }
                let mut eff;
                let mut how_e;
                if lmode[l] == 0 {
                    let si = ((tk - lat - w.w0).div_euclid(STEP)).clamp(0, ns as i64 - 1) as usize;
                    eff = tick_round(
                        fills[c].level + 1.0 * (w.gcx[si] - fills[c].level),
                        sd,
                        tick,
                    );
                    how_e = 0i64;
                } else {
                    eff = lfix[l];
                    how_e = if nlp == 2 && (l % 2) == 1 { 16 } else { 0 };
                }
                let mut used_s = false;
                if has_s && sd * (lvl_s - eff) < 0.0 {
                    eff = lvl_s;
                    how_e = how_s;
                    used_s = true;
                }
                if sd * (pk - eff) > half {
                    if used_s && k > arrj[l] && sd * (p[k - 1] - eff) > half {
                        lg.close(l, 1.0, k, pk, 1, TK, ep, sd, true);
                    } else {
                        lg.close(l, 1.0, k, eff, how_e, MK, ep, sd, true);
                    }
                    closed_any = true;
                }
            }
            if closed_any {
                olist[s].retain(|&l| lg.st[l] == 1);
                let mut cnt = 0i64; // open fills of the side = parents with an open leg (the legs of one parent are adjacent in the list)
                let mut last = usize::MAX;
                for &l in &olist[s] {
                    let c2 = l / nlp;
                    if c2 != last {
                        cnt += 1;
                        last = c2;
                    }
                }
                npar_open[s] = cnt;
                if olist[s].is_empty() {
                    pend_k[s] = -1;
                    pend_cut[s] = -1;
                    continue;
                }
                nsum = 0.0;
                usum = 0.0;
                upl = 0.0;
                nact = 0;
                for &l in &olist[s] {
                    let c = l / nlp;
                    let wt = POS * lw[l] * lg.qty[l];
                    let u = wt / fills[c].ep;
                    nsum += wt;
                    usum += u;
                    upl += u * sd * (pk - fills[c].ep);
                    if arrj[l] <= k {
                        nact += 1;
                    }
                }
                avg = nsum / usum;
            }
            // 5. taker triggers on the stack (the order arrives lat later; the first print at or after is the exit)
            if pend_k[s] < 0 && nact > 0 {
                let mut trig = 0i64;
                let mut rest_lv = 0.0f64; // the level of a resting stop (par[P_REST])
                let exc = (best_ps[s] - sd * avg) / avg * 100.0;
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
                            if let Some(lv) = rung_level(
                                &olist[s],
                                &arrj,
                                k,
                                nlp,
                                rg,
                                par,
                                sd,
                                pk,
                                par[P_RGFAR] > 0.0,
                            ) {
                                trig = 19;
                                rest_lv = lv;
                            }
                        }
                    }
                    if trig == 0 {
                        if par[P_TSB] > 0.0 && !ts_on[s] && exc >= par[P_TSA] {
                            ts_on[s] = true;
                        }
                        if par[P_BEA] > 0.0 && !be_on[s] && exc >= par[P_BEA] {
                            be_on[s] = true;
                        }
                        if par[P_TSB] > 0.0
                            && ts_on[s]
                            && sd * pk <= best_ps[s] - par[P_TSB] / 100.0 * avg
                        {
                            trig = 12;
                        } else if par[P_BEA] > 0.0
                            && be_on[s]
                            && sd * (pk - avg * (1.0 + sd * (MK + TK) * 1e-4)) <= 0.0
                        {
                            trig = 13;
                        }
                    }
                }
                if trig > 0 && par[P_REST] > 0.0 && matches!(trig, 8 | 9 | 17 | 19) {
                    // a resting stop order: this print is the exit, at the stop level, taker fee, no order delay
                    for &l in &olist[s] {
                        let c = l / nlp;
                        lg.close(l, 1.0, k, rest_lv, trig, TK, fills[c].ep, sd, true);
                    }
                    olist[s].clear();
                    npar_open[s] = 0;
                    pend_k[s] = -1;
                    pend_cut[s] = -1;
                    if offd != 0.0 {
                        stop_executed(offd, tk, &mut offu, off_out);
                    }
                } else if trig > 0 {
                    let mut m = lower(t, tk + lat);
                    if m <= k {
                        m = k + 1;
                    }
                    pend_k[s] = if m < n { m as i64 } else { n as i64 };
                    pend_how[s] = trig;
                }
            }
            // 6. trackers (after the triggers: the best print BEFORE this print is what a trigger sees)
            if sd * pk > best_ps[s] {
                best_ps[s] = sd * pk;
            }
        }
        k += 1;
    }
    // end of the tape: every leg still open leaves at the last print (taker)
    for l in 0..nl {
        if lg.st[l] == 1 {
            let c = l / nlp;
            lg.close(
                l,
                1.0,
                n - 1,
                p[n - 1],
                3,
                TK,
                fills[c].ep,
                fills[c].sd,
                true,
            );
        }
    }
    for c in 0..nc {
        if dropped[c] {
            x[c] = [-1.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0];
            continue;
        }
        let sd = fills[c].sd;
        let ep = fills[c].ep;
        let mut net = 0.0;
        let mut kx = -1i64;
        let mut xp = 0.0;
        let mut hw = 0i64;
        for q in 0..nlp {
            let l = c * nlp + q;
            net += lw[l] * lg.acc[l];
            if lg.exk[l] >= kx {
                kx = lg.exk[l];
                xp = lg.exv[l];
                hw = lg.exh[l];
            }
        }
        let j0 = lower(t, t[fills[c].ie] + lat);
        let mut mfe = 0.0;
        let mut mae = 0.0;
        for m in j0..=(kx as usize) {
            let r = sd * (p[m] - ep) / ep * 1e4;
            if r > mfe {
                mfe = r;
            }
            if r < mae {
                mae = r;
            }
        }
        x[c] = [
            kx as f64,
            t[kx as usize] as f64,
            xp,
            hw as f64,
            net,
            mfe,
            mae,
            cutflag[c],
        ];
    }
}
