//! The reference of the shared-series MACD exit: the exit of d2e3afbcb copied verbatim (every line from `MacdState` on reads the tape print by print, one series per lot). Test code only.
#![allow(dead_code, clippy::too_many_arguments)]

use super::filter::tick_round;
use super::macd::{
    bar_end, bar_of, warm_start, ExitKind, MacdCfg, MacdMode, PosIn, Shape, HOW_LOW, HOW_MACD,
    HOW_TGT, HOW_TIMER, KIND_LOW, KIND_T, KIND_TGT, KIND_TIMER, RULE_G, RULE_P, RULE_R, RULE_T,
};
use super::walk::{
    exit_side_ok, standing_stop, stop_hit, taker_fill_at_bm, Exit, TakerFill, HOW_STOP, MK, TK,
};
use crate::wickwalk::num::f64_from_i64;

const HOW_END: u8 = 3;
const PULLBACK_MS: i64 = 60_000;

/// The three EMAs of the MACD, one bar at a time.
#[derive(Clone, Copy, Debug)]
pub struct MacdState {
    af: f64,
    asl: f64,
    ag: f64,
    ef: f64,
    es: f64,
    eg: f64,
    init: bool,
}

fn alpha(n: u32) -> f64 {
    2.0 / (f64::from(n) + 1.0)
}

impl MacdState {
    #[must_use]
    pub fn new(fast: u32, slow: u32, sig: u32) -> MacdState {
        MacdState {
            af: alpha(fast),
            asl: alpha(slow),
            ag: alpha(sig),
            ef: 0.0,
            es: 0.0,
            eg: 0.0,
            init: false,
        }
    }

    /// The histogram the next bar would have if its close were `x`, the state untouched (the forming bar's provisional value).
    #[must_use]
    pub fn peek(&self, x: f64) -> f64 {
        let mut c = *self;
        c.push(x)
    }

    /// One bar's close in; the histogram out. The first bar seeds the EMAs with its close (macd 0, signal 0, hist 0).
    pub fn push(&mut self, x: f64) -> f64 {
        self.push_full(x).2
    }

    /// The same step with the three numbers of the bar: `(macd, signal, hist)` (the page of the trades draws the series; `push` is its histogram).
    pub fn push_full(&mut self, x: f64) -> (f64, f64, f64) {
        if !self.init {
            self.init = true;
            self.ef = x;
            self.es = x;
            self.eg = 0.0;
            return (0.0, 0.0, 0.0);
        }
        self.ef += self.af * (x - self.ef);
        self.es += self.asl * (x - self.es);
        let m = self.ef - self.es;
        self.eg += self.ag * (m - self.eg);
        (m, self.eg, m - self.eg)
    }
}

/// The completed bars of the tape from print `k0` on: for every bar that a later print proves over, `f(bar, close, k, silent)` with `k` the print that completed it (the first print of a later bar) and `silent` true for a bar without a print of its own
/// (it repeats the close). The bar of the last print read never completes. `f` returns true to stop. Prints `k0 ..= k_end` are read; the bars are `w` ms long, shifted by `off`.
pub fn each_bar(
    t: &[i64],
    p: &[f64],
    off: i64,
    w: i64,
    k0: usize,
    k_end: usize,
    mut f: impl FnMut(i64, f64, usize, bool) -> bool,
) {
    let (Some(&t0), Some(&p0)) = (t.get(k0), p.get(k0)) else {
        return;
    };
    let mut cur = bar_of(t0, off, w);
    let mut close = p0;
    let hi = k_end.saturating_add(1).min(t.len());
    for k in k0 + 1..hi {
        let (Some(&tk), Some(&pk)) = (t.get(k), p.get(k)) else {
            return;
        };
        let b = bar_of(tk, off, w);
        if b > cur {
            for gb in cur..b {
                if f(gb, close, k, gb > cur) {
                    return;
                }
            }
            cur = b;
        }
        close = pk;
    }
}

/// The bars of one position: the series, the signal and the counters of the shape.
struct Scanner {
    st: MacdState,
    /// the second set's EMAs, its histogram on the last bar and on the one before; whether it has been in the position's favour since the middle
    st2: Option<MacdState>,
    h2: (f64, f64),
    z_fav: bool,
    sd: f64,
    cfg: MacdCfg,
    /// the fill's bar: bars before it only feed the EMAs
    b0: i64,
    /// the first bar a signal may fire on
    first: i64,
    prev_h: f64,
    prev_s: i8,
    /// rule T: the histogram has been in the position's favour since the entry
    t_fav: bool,
    /// rule P: armed (the histogram crossed zero into the position's favour at or after the fill's bar); at its signal, the histogram of the bar before the break and of the break bar
    p_arm: bool,
    brk: (f64, f64),
    /// rule P's readings of ours (per lot): the bar the arming cross closed on, the bars of the favourable run before the break (the arming bar to the bar before the break; 1 = a one-bar «trend»),
    /// the histogram of the last bar closed before the fill's bar in the position's favour (1 / 0; NaN unknown or no rule P), whether the break bar had no print of its own
    arm_gb: i64,
    nrun: f64,
    entry_fav: f64,
    brk_silent: bool,
    /// the bar being decided had no print (a silent bar: the close is carried); the forming bar of the intrabar reading always has one
    bar_silent: bool,
    /// the close of the fill's bar (the first-lower-close baseline)
    c0: f64,
    /// the close of the bar that gave the signal
    sig_close: f64,
    bars: u32,
    flips: u32,
    silent: u32,
    runs: u32,
    runs1: u32,
    cur_run: u32,
}

impl Scanner {
    fn new(cfg: &MacdCfg, sd: f64, b0: i64) -> Scanner {
        Scanner {
            st: MacdState::new(cfg.fast, cfg.slow, cfg.sig),
            st2: cfg.second.map(|z| MacdState::new(z.fast, z.slow, z.sig)),
            h2: (f64::NAN, f64::NAN),
            z_fav: false,
            sd,
            cfg: *cfg,
            b0,
            first: b0 + 1 + i64::from(cfg.skip),
            prev_h: f64::NAN,
            prev_s: 0,
            t_fav: false,
            p_arm: false,
            brk: (f64::NAN, f64::NAN),
            arm_gb: i64::MIN,
            nrun: f64::NAN,
            entry_fav: f64::NAN,
            brk_silent: false,
            bar_silent: false,
            c0: f64::NAN,
            sig_close: f64::NAN,
            bars: 0,
            flips: 0,
            silent: 0,
            runs: 0,
            runs1: 0,
            cur_run: 0,
        }
    }

    /// The sign run that ends here (a flip or the exit).
    fn close_run(&mut self) {
        if self.cur_run > 0 {
            self.runs += 1;
            if self.cur_run == 1 {
                self.runs1 += 1;
            }
            self.cur_run = 0;
        }
    }

    /// One completed bar in: the EMAs and the counters of the shape take it (the MACD kind only). Returns the bar's histogram and the one before.
    fn commit(&mut self, gb: i64, close: f64, silent: bool) -> (f64, f64) {
        let h = self.st.push(close);
        let prev = self.prev_h;
        self.prev_h = h;
        if let Some(s2) = self.st2.as_mut() {
            self.h2 = (s2.push(close), self.h2.0);
        }
        if gb < self.b0 {
            // the last bar closed before the fill's bar: the colour the lot is entered in (rule P waits for a NEW cross when it is the favourable one)
            if gb + 1 == self.b0 && self.cfg.rule & RULE_P != 0 && h.is_finite() {
                self.entry_fav = f64::from(u8::from(self.sd * h > 0.0));
            }
            return (h, prev);
        }
        // P: the cross into the position's favour (a closed bar only: the forming bar never arms)
        if self.cfg.rule & RULE_P != 0 && !self.p_arm && self.sd * h > 0.0 && self.sd * prev <= 0.0
        {
            self.p_arm = true;
            self.arm_gb = gb;
            // the second set's colour at the middle, read here because no rule runs on the fill's own bar
            self.z_fav = self.sd * self.h2.0 > 0.0;
        }
        self.bars += 1;
        let s: i8 = if h > 0.0 {
            1
        } else if h < 0.0 {
            -1
        } else {
            0
        };
        if s != 0 {
            if self.prev_s != 0 && s != self.prev_s {
                self.flips += 1;
                if silent {
                    self.silent += 1;
                }
                self.close_run();
            }
            self.cur_run += 1;
            self.prev_s = s;
        }
        (h, prev)
    }

    /// One completed bar in; the signal that fires on it, if one does (a `KIND_` code, or `RULE_R` / `RULE_G`).
    fn bar(&mut self, gb: i64, close: f64, silent: bool) -> Option<u8> {
        if self.cfg.kind != ExitKind::Macd {
            if gb == self.b0 {
                self.c0 = close;
            }
            let hit = match self.cfg.kind {
                ExitKind::Timer => gb >= self.b0 + i64::from(self.cfg.timer_k),
                ExitKind::Low => gb > self.b0 && self.sd * (close - self.c0) > 0.0,
                _ => false,
            };
            if hit {
                self.sig_close = close;
                return Some(if self.cfg.kind == ExitKind::Timer {
                    KIND_TIMER
                } else {
                    KIND_LOW
                });
            }
            return None;
        }
        let (h, prev) = self.commit(gb, close, silent);
        if gb < self.b0 {
            return None;
        }
        self.bar_silent = silent;
        self.macd_rules(gb, h, prev, close)
    }

    /// The forming bar `gb` with the print `price` as its provisional close: the rules on the histogram that bar would have (the committed EMAs, the state untouched).
    fn provisional(&mut self, gb: i64, price: f64) -> Option<u8> {
        if gb < self.first {
            return None;
        }
        let h = self.st.peek(price);
        self.bar_silent = false;
        self.macd_rules(gb, h, self.prev_h, price)
    }

    /// The rules R, G, T on a histogram value `h` (a closed bar's, or the forming bar's provisional one) with the closed bar before it, `prev`; `price` is the close that made it.
    fn macd_rules(&mut self, gb: i64, h: f64, prev: f64, price: f64) -> Option<u8> {
        if gb < self.first {
            return None;
        }
        let short = self.sd < 0.0;
        // T: wait for the colour in the position's favour, hold while it stays, fire when the histogram is back at the zero line (>= 0 for a short, <= 0 for a long)
        let mut t_fire = false;
        if self.cfg.rule & RULE_T != 0 {
            let fav = if short { h < 0.0 } else { h > 0.0 };
            let back = if short { h >= 0.0 } else { h <= 0.0 };
            if self.t_fav {
                t_fire = back;
            } else if fav {
                self.t_fav = true;
            }
        }
        // R: the colour of the move in the position's favour has started (short: red, long: green)
        let r = if short { h < 0.0 } else { h > 0.0 };
        if self.cfg.rule & RULE_R != 0 && r {
            self.sig_close = price;
            return Some(RULE_R);
        }
        // G: the opposite colour (the one that hurts the position) for a second bar in a row, and weaker than the bar before
        let g = prev.is_finite()
            && if short {
                h > 0.0 && prev > 0.0 && h < prev
            } else {
                h < 0.0 && prev < 0.0 && h > prev
            };
        if self.cfg.rule & RULE_G != 0 && g {
            self.sig_close = price;
            return Some(RULE_G);
        }
        // Z: after the middle bar only the second set is read
        if let Some(z) = self.cfg.second {
            let (u, up) = (self.sd * self.h2.0, self.sd * self.h2.1);
            if !self.p_arm {
                return None;
            }
            if gb <= self.arm_gb {
                return None;
            }
            let fire = if z.zero {
                let back = self.z_fav && u <= 0.0;
                self.z_fav |= u > 0.0;
                back
            } else {
                u < up
            };
            if !fire {
                return None;
            }
            self.sig_close = price;
            self.brk = (self.h2.1, self.h2.0);
            self.brk_silent = self.bar_silent;
            self.nrun = f64_from_i64(gb - self.arm_gb);
            return Some(if z.zero { KIND_T } else { RULE_P });
        }
        // P: armed, the bar before in the position's favour and this one lower (a long: a green bar, then a lower bar)
        if self.cfg.rule & RULE_P != 0
            && self.p_arm
            && self.sd * prev > 0.0
            && self.sd * h < self.sd * prev
        {
            self.sig_close = price;
            self.brk = (prev, h);
            self.brk_silent = self.bar_silent;
            self.nrun = f64_from_i64(gb - self.arm_gb);
            return Some(RULE_P);
        }
        if t_fire {
            self.sig_close = price;
            return Some(KIND_T);
        }
        None
    }
}

/// mfe / mae (bps, running extremes from 0, as the base walk reports them) and the first prints of the best and of the worst price, over the prints `j0 ..= kx`.
fn excursion_ix(
    p: &[f64],
    sd: f64,
    entry_p: f64,
    j0: usize,
    kx: usize,
) -> (f64, f64, Option<usize>, Option<usize>) {
    let (mut e_hi, mut e_lo) = (f64::NEG_INFINITY, f64::INFINITY);
    let (mut k_hi, mut k_lo): (Option<usize>, Option<usize>) = (None, None);
    for (q, &pk) in p.get(j0..=kx).unwrap_or(&[]).iter().enumerate() {
        let e = sd * (pk - entry_p);
        if e > e_hi {
            e_hi = e;
            k_hi = Some(j0 + q);
        }
        if e < e_lo {
            e_lo = e;
            k_lo = Some(j0 + q);
        }
    }
    let (mut mfe, mut mae) = (0.0f64, 0.0f64);
    for e in [e_hi, e_lo] {
        if e.is_finite() {
            let r = e / entry_p * 1e4;
            if r > mfe {
                mfe = r;
            }
            if r < mae {
                mae = r;
            }
        }
    }
    (mfe, mae, k_hi, k_lo)
}

/// M3 / M4 source: the best print (index) of the first pullback after the fill: from the print after the fill, the first print in the position's favour starts it, the first print back through the fill price (against the position) ends it, at most 60 s after the fill.
fn first_pullback(t: &[i64], p: &[f64], ie: usize, sd: f64, entry_p: f64) -> Option<usize> {
    let te = *t.get(ie)?;
    let (mut started, mut best_e, mut best_k) = (false, 0.0f64, None);
    for k in ie + 1..t.len() {
        if t.get(k).is_none_or(|&tk| tk - te > PULLBACK_MS) {
            break;
        }
        let e = sd * (p.get(k).copied().unwrap_or(entry_p) - entry_p);
        if e > 0.0 {
            started = true;
            if e > best_e {
                best_e = e;
                best_k = Some(k);
            }
        } else if e < 0.0 && started {
            break;
        }
    }
    best_k
}

/// A maker limit at `tgt`: the first print `k >= j0` through it by more than half a tick fills it at `tgt`; a print before the arrival already through makes it a taker at the first print `j0`. Prints up to `k_end`. `(print, price, maker)`.
fn target_hit(
    t: &[i64],
    p: &[f64],
    j0: usize,
    sd: f64,
    tgt: f64,
    half: f64,
    k_end: usize,
) -> Option<(usize, f64, bool)> {
    let _ = t;
    if j0 > k_end {
        return None;
    }
    if let Some(&pj1) = j0.checked_sub(1).and_then(|k| p.get(k)) {
        if sd * (pj1 - tgt) > half {
            return Some((j0, *p.get(j0)?, false));
        }
    }
    for k in j0..=k_end {
        if sd * (*p.get(k)? - tgt) > half {
            return Some((k, tgt, true));
        }
    }
    None
}

/// The exit of one position under the signal rules. `walked` is the base exit (the take) of the same position: `None` when the position cannot be walked (it stays unwalked, as without the signal); in `OrTake` it is the take to beat.
/// Returns the exit and the shape; `None` only when `walked` is `None` or the fill print is outside the tape.
#[must_use]
pub fn macd_exit(pos: &PosIn, cfg: &MacdCfg, walked: Option<Exit>) -> Option<(Exit, Shape)> {
    let PosIn {
        t,
        p,
        ie,
        entry_p,
        sd,
        lat,
        tick,
        stop,
        arm_t,
        bm,
    } = *pos;
    let x0 = walked?;
    let last = t.len().checked_sub(1)?;
    let te = *t.get(ie)?;
    let lat_x = if cfg.lat_ms >= 0 { cfg.lat_ms } else { lat } + cfg.sig_delay_ms;
    let j0 = ie + t.get(ie..)?.partition_point(|&v| v < te + lat);
    // the walk's own exit as the signal's rival: the print of it, or the first print after a standing stop's order arrived
    let take = (cfg.mode == MacdMode::OrTake).then(|| {
        x0.standing
            .map_or(x0.kx, |s| t.partition_point(|&v| v < s.arrives))
    });
    // `Only`: the stop is the one rival of the signal (the take is replaced); the first print at or through it from the arrival of the exit order, once armed, sends the stop order; it fills at the first print `ml` after that print, `mt` ticks
    // worse (`TakerFill`, the same two costs the signal exits pay; `ml` -1 = no delay for the stop, the stored outputs); a signal exit that fills before the stop's fill print wins. `OrTake`: the base walk already holds the stop inside `x0`
    // the stop's order: `sl` ms later than `ml` alone
    let tf = TakerFill::new(cfg.lat_ms, cfg.slip, tick)
        .delayed(cfg.stop_lat_ms)
        .standing(cfg.stop_standing);
    // (the trigger print, the fill print, the fill price); a trigger whose order finds no print before the tape's end is no stop (the end of the tape closes the lot)
    let standing = if take.is_none() {
        standing_stop(t, p, ie, sd, stop, (te + lat).max(arm_t), &tf, bm)
    } else {
        None
    };
    let stop_k: Option<(usize, usize, f64)> = if let Some(s) = standing {
        Some((s.kt, t.partition_point(|&v| v < s.at.arrives), s.px))
    } else if take.is_none() && stop > 0.0 {
        (j0..=last)
            .find(|&k| {
                matches!((t.get(k), p.get(k)), (Some(&tk), Some(&pk)) if tk >= arm_t && stop_hit(sd, stop, pk))
            })
            .and_then(|k| taker_fill_at_bm(t, p, k, sd, &tf, bm).map(|(m, px)| (k, m, px)))
    } else {
        None
    };
    let cap = take.or(stop_k.map(|s| s.1));
    let k_end = cap.unwrap_or(last).min(last);
    let b0 = bar_of(te, cfg.off_ms, cfg.bar_ms);
    let mut sc = Scanner::new(cfg, sd, b0);
    // (the exit print, its price, the maker flag, the time of the decision or of the exit print, the signal, the `how`)
    let mut hit: Option<(usize, f64, bool, i64, u8, u8)> = None;
    // the closed bar that gave the signal and the print that completed it (rule P's labels read the bars after it)
    let mut fired: Option<(i64, usize)> = None;
    if cfg.kind == ExitKind::Target {
        let tgt = tick_round(entry_p * (1.0 + sd * cfg.tgt_pct / 100.0), sd, tick);
        if let Some((k, xp, maker)) = target_hit(t, p, j0, sd, tgt, 0.5 * tick, k_end) {
            let beats = stop_k.is_none_or(|s| k < s.1)
                && take.is_none_or(|tk| k < tk || (k == tk && x0.how == 0 && sd * xp < sd * x0.xp));
            if beats {
                hit = Some((k, xp, maker, *t.get(k)?, KIND_TGT, HOW_TGT));
            }
        }
    } else {
        let k0 = warm_start(t, b0, cfg).min(ie);
        let how = match cfg.kind {
            ExitKind::Timer => HOW_TIMER,
            ExitKind::Low => HOW_LOW,
            _ => HOW_MACD,
        };
        let slip = sd * f64::from(cfg.slip) * tick;
        // the exit print of a decision at time `e`, no earlier than print `from`: the first print at or after `e + lat_x`; the signal exit wins unless the tape ends first or the take comes first (or on the same print)
        let mut act = |from: usize, e: i64, kind: u8| {
            let mut m = from;
            while t.get(m).is_some_and(|&v| v < e + lat_x) {
                m += 1;
            }
            // the signal's market order fills at a print of its own aggressor side (the stored rule: any print)
            while m <= last && !exit_side_ok(bm, m, sd) {
                m += 1;
            }
            if m <= last && cap.is_none_or(|c| m < c) {
                let px = p.get(m).copied().unwrap_or(f64::NAN) - slip;
                hit = Some((m, px, false, e, kind, how));
            }
        };
        if cfg.intrabar && cfg.kind == ExitKind::Macd {
            // every print: the histogram of the forming bar with this print as its close; the decision is the print's time
            let (Some(&t0), Some(&p0)) = (t.get(k0), p.get(k0)) else {
                return None;
            };
            let mut cur = bar_of(t0, cfg.off_ms, cfg.bar_ms);
            let mut close = p0;
            for k in k0..=k_end {
                let (Some(&tk), Some(&pk)) = (t.get(k), p.get(k)) else {
                    break;
                };
                let b = bar_of(tk, cfg.off_ms, cfg.bar_ms);
                if b > cur {
                    for gb in cur..b {
                        sc.commit(gb, close, gb > cur);
                    }
                    cur = b;
                }
                close = pk;
                if let Some(kind) = sc.provisional(b, pk) {
                    act(k, tk, kind);
                    break;
                }
            }
        } else {
            each_bar(
                t,
                p,
                cfg.off_ms,
                cfg.bar_ms,
                k0,
                k_end,
                |gb, close, kc, silent| {
                    let Some(kind) = sc.bar(gb, close, silent) else {
                        return false;
                    };
                    act(kc, bar_end(gb, cfg.off_ms, cfg.bar_ms), kind);
                    fired = Some((gb, kc));
                    true
                },
            );
        }
    }
    let (kx, xp, how, fee, kind, t_ref) = match hit {
        Some((m, px, maker, tr, kind, how)) => (m, px, how, if maker { MK } else { TK }, kind, tr),
        None if take.is_some() => (x0.kx, x0.xp, x0.how, 0.0, 0, x0.when(t)?),
        None if stop_k.is_some() => {
            let (_, k, px) = stop_k.unwrap_or((last, last, f64::NAN));
            match standing {
                Some(s) => (s.kx, px, HOW_STOP, TK, 0, s.at.arrives),
                None => (k, px, HOW_STOP, TK, 0, *t.get(k)?),
            }
        }
        None => (last, *p.get(last)?, HOW_END, TK, 0, *t.get(last)?),
    };
    let (mut mfe, mut mae, k_fav, k_adv) = excursion_ix(p, sd, entry_p, j0, kx);
    let stood = standing.filter(|_| hit.is_none());
    if let Some(s) = stood {
        let r = sd * (s.px - entry_p) / entry_p * 1e4;
        (mfe, mae) = (mfe.max(r), mae.min(r));
    }
    let exit = if hit.is_some() || take.is_none() {
        Exit {
            kx,
            kt: match stop_k {
                Some((kt, _, _)) if hit.is_none() => kt,
                _ => kx,
            },
            xp,
            how,
            net: sd * (xp - entry_p) / entry_p * 1e4 - MK - fee,
            mfe,
            mae,
            standing: stood.map(|s| s.at),
        }
    } else {
        x0
    };
    sc.close_run();
    let k_pb = first_pullback(t, p, ie, sd, entry_p);
    let at = At {
        te,
        t_exit: exit.when(t)?,
        t_ref,
        k_fav,
        k_adv,
        k_pb,
    };
    let mut shape = shape_of(t, p, &sc, (sd, entry_p, exit.xp, kind), &at);
    if kind == RULE_P && fired.is_some() {
        shape.brk_x_silent = f64::from(u8::from(sc.brk_silent));
        shape.p_nrun = sc.nrun;
    }
    // a second set that was not in the position's favour before its break has no favourable run to read: its run labels stay NaN (rule P's bar before the break always is)
    if let (RULE_P, Some((gs, kc)), true) = (kind, fired, sd * sc.brk.0 > 0.0) {
        // the favourable run after the break, on the same bars (the bars up to the break bar are in the state already; the bars between it and print `kc` repeat the close of print `kc - 1`)
        let mut st = sc.st2.unwrap_or(sc.st);
        let mut lb = Brk::new(sd * sc.brk.0, sd * sc.brk.1, sc.brk_silent);
        if let (false, Some(k0)) = (lb.done, kc.checked_sub(1)) {
            each_bar(
                t,
                p,
                cfg.off_ms,
                cfg.bar_ms,
                k0,
                last,
                |gb, close, _, silent| gb > gs && lb.feed(sd * st.push(close), silent),
            );
        }
        shape.brk = f64::from(lb.n);
        shape.brk_x1 = lb.x1;
        shape.brk_new = lb.newh;
        shape.brk_bars = f64::from(lb.bars);
        shape.brk_s = f64::from(lb.bars) * f64_from_i64(cfg.bar_ms) / 1000.0;
        shape.brk_silent = f64::from(lb.n_sil);
    }
    Some((exit, shape))
}

/// Times and prints a shape is measured against.
struct At {
    te: i64,
    t_exit: i64,
    t_ref: i64,
    k_fav: Option<usize>,
    k_adv: Option<usize>,
    k_pb: Option<usize>,
}

/// The shape of one lot. `pos` = (side, fill price, exit price, the signal that fired or 0).
fn shape_of(t: &[i64], p: &[f64], sc: &Scanner, pos: (f64, f64, f64, u8), at: &At) -> Shape {
    let (sd, entry_p, xp, kind) = pos;
    let dur_min = f64_from_i64(at.t_ref - at.te) / 60_000.0;
    let lag = |k: Option<usize>| match k.and_then(|k| t.get(k)) {
        Some(&tk) => f64_from_i64(at.t_ref - tk) / 1000.0,
        None => f64::NAN,
    };
    let price = |k: Option<usize>| k.and_then(|k| p.get(k)).copied();
    let giveback = price(at.k_fav).map_or(f64::NAN, |pf| sd * (pf - xp) / entry_p * 1e4);
    let (best_pb, capture) = match price(at.k_pb) {
        Some(pb) if sd * (pb - entry_p) > 0.0 => (pb, sd * (xp - entry_p) / (sd * (pb - entry_p))),
        _ => (f64::NAN, f64::NAN),
    };
    Shape {
        kind,
        bars: sc.bars,
        flips: sc.flips,
        silent: sc.silent,
        runs: sc.runs,
        runs1: sc.runs1,
        flips_pm: if dur_min > 0.0 && sc.cfg.kind == ExitKind::Macd {
            f64::from(sc.flips) / dur_min
        } else {
            f64::NAN
        },
        t_sig: if kind == 0 || kind == KIND_TGT {
            0
        } else {
            at.t_ref
        },
        sig_close: sc.sig_close,
        hold_s: f64_from_i64(at.t_exit - at.te) / 1000.0,
        best_pb,
        capture,
        lag_pb_s: lag(at.k_pb),
        lag_fav_s: lag(at.k_fav),
        lag_adv_s: lag(at.k_adv),
        giveback_bps: giveback,
        stop_gap_ms: f64::NAN,
        brk: f64::NAN,
        brk_x1: f64::NAN,
        brk_new: f64::NAN,
        brk_bars: f64::NAN,
        brk_s: f64::NAN,
        brk_silent: f64::NAN,
        brk_x_silent: f64::NAN,
        p_entry_fav: sc.entry_fav,
        p_nrun: f64::NAN,
        hs: super::macd::HsState::NONE,
        touch: [0; super::riskexit::TOUCHES],
        halves: None,
        ev: super::macd_events::EvState::default(),
        stop_sent: 0,
        loss_ms: -1,
    }
}

/// Rule P's labels over the favourable run after its exit: fed the histogram of each bar after the break bar, in the position's favour (`sd x h`).
struct Brk {
    prev: f64,
    /// the bar before the exit's break
    hi: f64,
    n: u32,
    /// the bars of the run so far (the exit's break bar included) and the breaks among them that fell on a bar without a print
    bars: u32,
    n_sil: u32,
    x1: f64,
    newh: f64,
    done: bool,
}

impl Brk {
    /// `a` the bar before the exit's break, `b` the break bar (`b < a`, `a > 0`), `silent` the break bar had no print.
    fn new(a: f64, b: f64, silent: bool) -> Brk {
        let done = b <= 0.0;
        let v = if done { 0.0 } else { f64::NAN };
        Brk {
            prev: b,
            hi: a,
            n: 1,
            bars: 1,
            n_sil: u32::from(silent),
            x1: v,
            newh: v,
            done,
        }
    }

    /// One more bar (`silent`: it had no print); true when the run is over (the histogram at <= 0).
    fn feed(&mut self, u: f64, silent: bool) -> bool {
        self.bars += 1;
        if self.x1.is_nan() {
            self.x1 = if u > self.hi { 1.0 } else { 0.0 };
        }
        if u > self.hi {
            self.newh = 1.0;
        }
        if u <= 0.0 {
            self.n += 1;
            self.n_sil += u32::from(silent);
            self.done = true;
            if self.newh.is_nan() {
                self.newh = 0.0;
            }
            return true;
        }
        if u < self.prev {
            self.n += 1;
            self.n_sil += u32::from(silent);
        }
        self.prev = u;
        false
    }
}
