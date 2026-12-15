//! TK-1108: the exit kernel — one lot over its compressed tape, for one exit config. It is the engine's `Pos` state machine (`tick/pos.rs`, `tick/sim.rs::sim_tail`) written for the
//! supported key set, run on the stored ticks only (`table.rs`); omitted ticks provably change nothing. Integer prices; `f64` only in the settlement (the same operations as
//! `settle_tick`, in the same order, so the money equals the engine's).

use super::table::{
    Fnd, Lot, Sig, Table, XTick, NONE_SEQ, X_BE, X_FORCED, X_RETURN, X_STOP, X_TAKES, X_TRAIL,
};
use crate::breakout::costs::leg_fee_bps;
use crate::breakout::data::SCALE;
use crate::breakout::params::ExitCfg;
use crate::breakout::tick::{tp_lots_n, tp_mult_m};
use crate::breakout::trade::{frac, NOTIONAL_U};
use anyhow::{bail, Result};

pub const MAXTP: usize = 24;

/// An exit config compiled once per variant: everything that does not depend on the signal.
#[derive(Clone, Debug)]
pub struct ExitC {
    pub s: i64,
    pub n_tp: usize,
    pub mults: [i64; MAXTP],
    pub s_pm: i64,
    pub a_m: i64,
    pub r_m: i64,
    pub tr: bool,
    pub be: bool,
    pub be_mode: u8,
    pub rt_f_pm: i64,
    pub rt_k: bool,
    pub slip_bps: i64,
    pub n1: i64,
    pub n2: i64,
    pub lots1: [i64; MAXTP],
    pub lots2: [i64; MAXTP],
    pub split: bool,
    pub lat_ms: i64,
    pub fee_m: f64,
    pub fee_t: f64,
}

impl ExitC {
    pub fn new(ex: &ExitCfg, s: i64, lat_ms: i64) -> Result<ExitC> {
        if ex.n_tp == 0 || ex.n_tp > MAXTP {
            bail!("n_tp {} outside 1..={MAXTP}", ex.n_tp);
        }
        if ex.rt_s != 0 {
            bail!("rs (return hold) is not representable");
        }
        if ex.be_mode == 3 {
            bail!("bm 3 (breakeven beyond the level) is not representable");
        }
        let mut mults = [0i64; MAXTP];
        for (i, m) in mults.iter_mut().enumerate().take(ex.n_tp) {
            *m = tp_mult_m(ex, i as i64, ex.n_tp as i64);
        }
        let (n1, n2) = ex.lots(NOTIONAL_U);
        let mut lots1 = [0i64; MAXTP];
        let mut lots2 = [0i64; MAXTP];
        for (d, v) in lots1.iter_mut().zip(tp_lots_n(ex, n1)) {
            *d = v;
        }
        if n2 > 0 {
            for (d, v) in lots2.iter_mut().zip(tp_lots_n(ex, n2)) {
                *d = v;
            }
        }
        Ok(ExitC {
            s,
            n_tp: ex.n_tp,
            mults,
            s_pm: ex.s_pm,
            a_m: ex.a_m,
            r_m: ex.r_m,
            tr: ex.tr,
            be: ex.be,
            be_mode: ex.be_mode,
            rt_f_pm: ex.rt_f_pm,
            rt_k: ex.rt_k,
            slip_bps: ex.slip_bps,
            n1,
            n2,
            lots1,
            lots2,
            split: ex.split(),
            lat_ms,
            fee_m: leg_fee_bps(false),
            fee_t: leg_fee_bps(true),
        })
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Leg {
    pub ms: i64,
    pub px: i64,
    pub u: i64,
    pub maker: bool,
}

#[derive(Clone, Debug)]
pub struct LotRes {
    pub exit_ms: i64,
    pub kind: u8,
    pub takes: u32,
    pub n_legs: usize,
    pub legs: [Leg; MAXTP + 1],
    pub unres: bool,
}

pub struct LotIn<'a> {
    pub lot: &'a Lot,
    pub ticks: &'a [XTick],
    pub lp: i64,
    pub unit_tp: i64,
    pub unit_tr: i64,
    pub notional: i64,
    pub lots: &'a [i64; MAXTP],
}

struct St {
    e: i64,
    s: i64,
    tps: [i64; MAXTP],
    n: usize,
    lots: [i64; MAXTP],
    next_tp: usize,
    rem: i64,
    stop_base: i64,
    be_on: bool,
    armed: bool,
    trail: i64,
    maxp: i64,
    a_dist: i64,
    r_dist: i64,
    touched: bool,
    legs: [Leg; MAXTP + 1],
    n_legs: usize,
}

impl St {
    #[inline]
    fn fill_takes(&mut self, c: &ExitC, ms: i64, p: i64) {
        while self.next_tp < self.n && p > self.tps[self.next_tp] {
            let lot = self.lots[self.next_tp];
            self.legs[self.n_legs] = Leg {
                ms,
                px: self.s * self.tps[self.next_tp],
                u: lot,
                maker: true,
            };
            self.n_legs += 1;
            self.rem -= lot;
            if c.be && matches!((c.be_mode, self.next_tp), (0, 0) | (2, 1)) {
                self.be_on = true;
                self.stop_base = self.stop_base.max(self.e);
            }
            self.next_tp += 1;
        }
    }

    /// `Pos::on_trade_inner` for the supported keys: `Some(kind)` — an exit triggered on this trade.
    #[inline]
    fn on_trade(&mut self, c: &ExitC, lp: i64, rt_d: i64, ms: i64, p: i64) -> Option<u8> {
        let trail_lvl = if self.armed { self.trail } else { i64::MIN };
        let sp = self.stop_base.max(trail_lvl);
        if p <= sp {
            return Some(if trail_lvl > self.stop_base {
                X_TRAIL
            } else if self.be_on {
                X_BE
            } else {
                X_STOP
            });
        }
        self.fill_takes(c, ms, p);
        if self.rem <= 0 {
            return Some(X_TAKES);
        }
        self.maxp = self.maxp.max(p);
        if !self.armed && c.tr && self.maxp - self.e >= self.a_dist {
            self.armed = true;
        }
        if self.armed {
            self.trail = self.trail.max(self.maxp - self.r_dist);
        }
        if c.rt_f_pm > 0 {
            if !self.touched && p >= lp {
                self.touched = true;
            }
            if self.touched && rt_d > 0 {
                let dist = if c.rt_k && self.next_tp > 0 { 0 } else { rt_d };
                if p <= lp - dist {
                    return Some(X_RETURN);
                }
            }
        }
        None
    }
}

/// One lot over its stored ticks. The exit is the engine's: a trigger tick makes the exit pending until its exit-fill tick (stored with the trigger); takes keep filling in between.
pub fn replay(c: &ExitC, li: &LotIn) -> LotRes {
    let e = li.lot.e;
    let ea = e.abs();
    let nat = |unit: i64, x_m: i64| -> i64 {
        (i128::from(ea) * i128::from(unit) * i128::from(x_m) / (i128::from(SCALE) * 1000)) as i64
    };
    let mut st = St {
        e,
        s: c.s,
        tps: [0; MAXTP],
        n: c.n_tp,
        lots: *li.lots,
        next_tp: 0,
        rem: li.notional,
        stop_base: e - frac(ea, c.s_pm, 100_000),
        be_on: false,
        armed: false,
        trail: i64::MIN,
        maxp: li.lot.p0,
        a_dist: nat(li.unit_tr, c.a_m),
        r_dist: nat(li.unit_tr, c.r_m),
        touched: li.lot.pre != 0,
        legs: [Leg::default(); MAXTP + 1],
        n_legs: 0,
    };
    for i in 0..c.n_tp {
        st.tps[i] = e + nat(li.unit_tp, c.mults[i]);
    }
    let lp = li.lp;
    let rt_d = (i128::from(lp.abs()) * i128::from(c.rt_f_pm) / 100_000) as i64;
    let mut exit: Option<(i64, i64, u8)> = None;
    let mut pending: Option<(u32, i64, i64, u8)> = None;
    for t in li.ticks {
        if let Some((xseq, ..)) = pending {
            if xseq != NONE_SEQ && t.seq >= xseq {
                break;
            }
            st.fill_takes(c, t.ms, t.p);
            continue;
        }
        if let Some(kind) = st.on_trade(c, lp, rt_d, t.ms, t.p) {
            if kind == X_TAKES {
                exit = Some((t.ms, t.p, kind));
                break;
            }
            if t.xseq == t.seq {
                exit = Some((t.xms, t.xp, kind));
                break;
            }
            pending = Some((t.xseq, t.xms, t.xp, kind));
        }
    }
    // a trail distance that rounds to 0 makes the trail fire on any tick: the compressed tape does not hold those ticks — never silent
    let mut unres = c.tr && st.r_dist <= 0;
    if exit.is_none() {
        match pending {
            Some((xseq, xms, xp, kind)) if xseq != NONE_SEQ => exit = Some((xms, xp, kind)),
            _ => {
                // no trigger, or a trigger whose exit fill lies beyond the stored tape: the engine's `Forced` at the last tick when the tape ended, otherwise unresolved
                unres |= li.lot.eod == 0;
                exit = Some((li.lot.last_ms, li.lot.last_p, X_FORCED));
            }
        }
    }
    let (xm, xp, kind) = exit.unwrap_or((li.lot.last_ms, li.lot.last_p, X_FORCED));
    if kind != X_TAKES {
        let px_frame = xp - frac(xp.abs(), c.slip_bps, 10_000);
        st.legs[st.n_legs] = Leg {
            ms: xm,
            px: c.s * px_frame,
            u: st.rem,
            maker: false,
        };
        st.n_legs += 1;
    }
    LotRes {
        exit_ms: xm,
        kind,
        takes: st.next_tp as u32,
        n_legs: st.n_legs,
        legs: st.legs,
        unres,
    }
}

/// `settle_tick`: (gross, fees, funding) of one lot in the engine's order of operations.
pub fn settle(
    c: &ExitC,
    lot: &Lot,
    res: &LotRes,
    funds: &[Fnd],
    notional: i64,
    entry_taker: bool,
) -> (f64, f64, f64) {
    let s = c.s as f64;
    let entry_px = c.s * lot.e;
    let e = entry_px as f64;
    let n0 = notional as f64 / 1e6;
    let entry_fee = n0 * (if entry_taker { c.fee_t } else { c.fee_m }) / 1e4;
    let mut gross = 0.0;
    let mut fees = entry_fee;
    for leg in &res.legs[..res.n_legs] {
        let u = leg.u as f64 / 1e6;
        let g = u * s * (leg.px - entry_px) as f64 / e;
        let fee = u * (leg.px as f64 / e) * (if leg.maker { c.fee_m } else { c.fee_t }) / 1e4;
        gross += g;
        fees += fee;
    }
    let mut funding = 0.0;
    for f in funds {
        if !(f.ms > lot.entry_ms && f.ms < res.exit_ms) {
            continue;
        }
        let closed: i64 = res.legs[..res.n_legs]
            .iter()
            .filter(|l| l.ms < f.ms)
            .map(|l| l.u)
            .sum();
        let rem = (notional - closed) as f64 / 1e6;
        funding += -s * (f.rate_e8 as f64 / 1e8) * rem * (f.mark as f64 / e);
    }
    (gross, fees, funding)
}

/// The outcome of one signal (both lots) under one exit config.
#[derive(Clone, Copy, Debug, Default)]
pub struct SigOut {
    pub exit_all: i64,
    pub stop: bool,
    pub net: f64,
    pub kind: u8,
    pub lot2: bool,
    pub unres: bool,
    pub takes: u32,
    pub gross: f64,
    pub fees: f64,
    pub funding: f64,
    pub entry_px: i64,
}

pub fn kind_name(k: u8) -> &'static str {
    match k {
        X_STOP => "stop",
        X_BE => "be",
        X_TRAIL => "trail",
        X_FORCED => "forced",
        X_RETURN => "rt",
        X_TAKES => "takes",
        _ => "other",
    }
}

/// `run_tick`'s position: lot 1, lot 2 (cancelled when its trigger comes at or after lot 1's exit), the whole-position exit and kind, the money.
pub fn sig_out(c: &ExitC, tb: &Table, sg: &Sig) -> SigOut {
    let l1 = &tb.lots[sg.lot_lo as usize];
    let r1 = replay(
        c,
        &LotIn {
            lot: l1,
            ticks: &tb.ticks[l1.tick_lo as usize..l1.tick_hi as usize],
            lp: sg.lp,
            unit_tp: sg.unit_tp,
            unit_tr: sg.unit_tr,
            notional: c.n1,
            lots: &c.lots1,
        },
    );
    let (mut gross, mut fees, mut funding) = settle(
        c,
        l1,
        &r1,
        &tb.fund[l1.fund_lo as usize..l1.fund_hi as usize],
        c.n1,
        true,
    );
    let mut out = SigOut {
        exit_all: r1.exit_ms,
        stop: r1.kind == X_STOP,
        net: 0.0,
        kind: r1.kind,
        lot2: false,
        unres: r1.unres,
        takes: r1.takes,
        gross: 0.0,
        fees: 0.0,
        funding: 0.0,
        entry_px: c.s * l1.e,
    };
    if c.split {
        let l2 = &tb.lots[sg.lot_lo as usize + 1];
        if l2.present != 0 && (l2.imm != 0 || l2.trig_ms + c.lat_ms < r1.exit_ms) {
            let r2 = replay(
                c,
                &LotIn {
                    lot: l2,
                    ticks: &tb.ticks[l2.tick_lo as usize..l2.tick_hi as usize],
                    lp: sg.lp,
                    unit_tp: sg.unit_tp,
                    unit_tr: sg.unit_tr,
                    notional: c.n2,
                    lots: &c.lots2,
                },
            );
            let (g2, f2, u2) = settle(
                c,
                l2,
                &r2,
                &tb.fund[l2.fund_lo as usize..l2.fund_hi as usize],
                c.n2,
                true,
            );
            gross += g2;
            fees += f2;
            funding += u2;
            out.kind = if r1.kind == X_STOP || r2.kind == X_STOP {
                X_STOP
            } else if r2.exit_ms > r1.exit_ms {
                r2.kind
            } else {
                r1.kind
            };
            out.stop = out.kind == X_STOP;
            out.exit_all = r1.exit_ms.max(r2.exit_ms);
            out.unres |= r2.unres;
            out.lot2 = true;
            out.takes += r2.takes;
        }
    }
    out.net = gross - fees + funding;
    out.gross = gross;
    out.fees = fees;
    out.funding = funding;
    out
}
