//! Phase 2: the position model `Pos` — entry, takes, stops and exit by trades.

use super::plan::{lvl_dist, next_take_plan, tp_lots_n, tp_mult_m, LevelCtx, TLeg, Units};
use super::round::{level_anchor, round_anchor, snap_take};
use super::stops::{AdTrail, Guard, NatrStop, StepLadder, NATR_STOP_MIN_PM, NONE_MS};
use crate::breakout::data::SCALE;
use crate::breakout::orders::{
    cancel_open, push_reprice, OrdEv, EV_CANCEL, EV_FILL, EV_PLACE, EV_REPRICE, OID_AV, OID_AX,
    OID_EXIT, OID_LT, OID_NX, OID_RT, OID_SB, OID_STOP, OID_SX, OID_TRL, OID_TU, OID_TX, TY_COND,
    TY_LIMIT, TY_MARKET, TY_STOP,
};
use crate::breakout::params::{ExitCfg, U_CW, U_LS, U_NX, U_SL, U_SN, U_TNO, U_TP, U_TR};
use crate::breakout::trade::{frac, ExitKind};
use crate::breakout::volstop;

pub(super) struct Pos {
    pub(super) e: i64,
    pub(super) tps: Vec<i64>,
    pub(super) lots: Vec<i64>,
    pub(super) a_dist: i64,
    pub(super) r_dist: i64,
    pub(super) be_cfg: bool,
    pub(super) rem: i64,
    pub(super) stop_base: i64,
    pub(super) be_on: bool,
    pub(super) armed: bool,
    pub(super) trail: i64,
    pub(super) maxp: i64,
    pub(super) next_tp: usize,
    pub(super) legs: Vec<TLeg>,
    pub(super) s: i64,
    /// §13.19: breakeven (mode `bm`) and its «beyond the level» stop.
    pub(super) be_mode: u8,
    pub(super) be_lvl: Option<i64>,
    /// §13.19: rules from the level — the level price (frame), exit by time (ms; 0 — none) and the «breakout» depth, return (depth, ms; 0 — none).
    pub(super) rules: bool,
    pub(super) lp: i64,
    pub(super) tx_ms: i64,
    pub(super) tx_x: i64,
    pub(super) rt_d: i64,
    pub(super) rt_ms: i64,
    /// TK-772 (`rk`): after the first filled take the return threshold is the level itself (distance 0), not `lp − rt_d`.
    pub(super) rt_k: bool,
    /// TK-800 (`rd`, D1): time of the first take of another lot of the position (`i64::MAX` — none) and the «has already happened» flag.
    pub(super) tk_ext: i64,
    pub(super) pos_tk: bool,
    /// TK-1038 (`rw`): the return exit is paused / loosened for `rw_ms` (0 — off) from the first print of the lot beyond the level by `rw_d` (the break; `broke_ms`, `NONE_MS` — none yet);
    /// inside the window the threshold depth is `rw_t` (never tighter than `rt_d`; negative — the return exit is off); `rw_on` — the window is open as of the last print.
    pub(super) rw_ms: i64,
    pub(super) rw_d: i64,
    pub(super) rw_t: i64,
    pub(super) broke_ms: i64,
    pub(super) rw_on: bool,
    /// TK-1038 (`rw`): the break counts only up to this moment — the lot's fill + 60 min (protocol §6.3, as `rre`).
    pub(super) rw_cap: i64,
    pub(super) touched_ms: i64,
    pub(super) broke: bool,
    pub(super) below_since: i64,
    /// §13.31 (`nx`): before the touch the price ≤ this threshold (frame) — the exit «scenario cancelled»; `i64::MIN` — off.
    pub(super) nx_lvl: i64,
    /// TK-649 (`tu`): touch deadline — `вход + T` (ms); `i64::MAX` — off.
    pub(super) tu_due: i64,
    /// TK-789: protections from the stop (`lt`, `av`, `sx`); `None` — off.
    pub(super) guard: Option<Box<Guard>>,
    /// §13.21: NATR stop (`sn`) and the take-ladder step (`tj`); `None` — off.
    pub(super) natr_stop: Option<NatrStop>,
    pub(super) step: Option<StepLadder>,
    /// TK-799 (`tw`): adaptive trail; `None` — the earlier one.
    pub(super) ad: Option<AdTrail>,
    /// v22 (`tl`): a limit trail order is standing — the takes are cancelled, the trail is frozen, the market stops and exits from the level remain.
    pub(super) lim: bool,
    /// TK-669 (`trp`): the trail is switched on by the first filled take (the pullback `r_dist` is already in the price), not by a move of `+a` NATR.
    pub(super) trp: bool,
    /// TK-776 V2 (`tr`): `false` — the trail is not armed.
    pub(super) tr: bool,
    /// TK-681 (`sm`): see `TickOut::floor`.
    pub(super) floor: [bool; 2],
    /// TK-743: the lot's order log (`ExitCfg::keep_orders`); off — empty, no memory is allocated.
    pub(super) ord: Vec<OrdEv>,
    pub(super) ord_on: bool,
    /// The last recorded price of the standing stop (frame) and the remainder it stands for.
    pub(super) ord_stop: i64,
    pub(super) ord_rem: i64,
    /// TK-827: offsets `rnt` (target at a round number), `rns` (anchor behind a round number), `lvs` (anchor behind a level), thousandths of a percent; 0 — off.
    pub(super) rnt: i64,
    pub(super) rns: i64,
    pub(super) lvs: i64,
    /// TK-827: stop anchors (frame) — the anchor price behind the last passed round number / level; `i64::MIN` — none. One `i64` per key, no search and no memory.
    pub(super) rn_a: i64,
    pub(super) lv_a: i64,
    /// TK-827 (`lvs`): levels beyond the entry level (frame, ascending), `lv_n` — how many (`LevelCtx::lv`).
    pub(super) lv: [i64; 8],
    pub(super) lv_n: u8,
    /// TK-870 (`rm`): the distance «through the price» of the maker return exit (`LevelCtx::rm_tk`), price ×1e8; 0 — off.
    pub(super) rm_tk: i64,
    /// TK-834 (`xc`): mask of the exit kinds that trigger only on a trade of the side opposite to the exit order (1 `rt`, 2 trail and anchors, 4 stop); 0 — off.
    pub(super) xc: i64,
    /// TK-834: the current trade is of the opposite side (the bid for a short); set by `sim_tail` before each `on_trade`; `true` — «any trade» (before TK-834).
    pub(super) opp: bool,
    /// TK-865 (`fzt`): the far part leaves by time — `вход + T` (ms); `i64::MAX` — off.
    pub(super) tz_due: i64,
    /// TK-893 (`l2s`): from the moment `l2s_ms` (lot 2 filled; `i64::MAX` — off) the lot's stop is no looser than `l2s_px` (frame: `e − l2s` % of the lot's own entry price; `i64::MIN` — off).
    pub(super) l2s_ms: i64,
    pub(super) l2s_px: i64,
    /// TK-985 (`s1`): before the moment `s1_until` (lot 2 filled; `i64::MAX` — never filled; `i64::MIN` — off) the lot's stop is no looser than `s1_px`
    /// (frame: `e − s1` % of the lot's own entry price); from it the stop is the plain `stop_base` again (the one stop that loosens).
    pub(super) s1_until: i64,
    pub(super) s1_px: i64,
    /// TK-968 (`xbe`): from the moment `xbe_ms` (the row's arrival; `i64::MAX` — off, or the lot was not open at it) the lot's stop is no looser than its own entry price `e`.
    pub(super) xbe_ms: i64,
    /// TK-968 (`xbm`): `true` — a lot at or beyond its entry price at the first print after the arrival drops the row; `xbe_st` — the decision: 0 none yet, 1 armed, 2 beyond the entry price.
    pub(super) xbm: bool,
    pub(super) xbe_st: u8,
    /// TK-929 (`fzb`, `fzbl`): once `maxp − e ≥ bx_dist` the hard stop moves to `bx_to` (frame; only tightens); `i64::MAX` — off or already moved.
    pub(super) bx_dist: i64,
    pub(super) bx_to: i64,
}

impl Pos {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn new(
        s: i64,
        e: i64,
        p0: i64,
        entry_ms: i64,
        u: Units,
        ex: &ExitCfg,
        lc: Option<LevelCtx>,
        notional: i64,
        stop_px: Option<i64>,
    ) -> Pos {
        let ea = e.abs();
        // TK-776 V3: the distance `x_m` thousandths of the mechanic's unit `k` (`U_*`)
        let nat = |k: usize, x_m: i64| -> i64 {
            (i128::from(ea) * i128::from(u.v[k]) * i128::from(x_m) / (i128::from(SCALE) * 1000))
                as i64
        };
        let n = ex.n_tp as i64;
        // TK-681 (`sm`): the price from the level is no closer than `sm` % from the entry (the distance is rounded from the entry); `sm = 0` — the earlier clamp `вход − 1e-8`
        let near = if ex.sm_pm > 0 {
            e - ((i128::from(ea) * i128::from(ex.sm_pm) + 99_999) / 100_000).max(1) as i64
        } else {
            e - 1
        };
        let mut floor = [false; 2];
        let mut lvl_px = |raw: i64| -> i64 {
            floor[0] |= ex.sm_pm > 0 && raw > near;
            floor[1] |= raw > e - 1;
            raw.min(near)
        };
        let mut stop_base = e - frac(ea, ex.s_pm, 100_000);
        let mut be_lvl = None;
        if let Some(l) = lc {
            if ex.ls_m > 0 {
                stop_base = stop_base.max(e.min(l.far) - nat(U_LS, ex.ls_m));
            }
            // §13.31: the stop behind the consolidation (`cw`) — if the range width is within the tolerance `[cl, ch]` NATR; otherwise the fallback rubber stop from the level (`sl`)
            let mut cons_ok = false;
            if ex.cs_w > 0 {
                if let Some((rlo, rhi)) = l.rng {
                    let w = rhi - rlo;
                    if w >= nat(U_CW, ex.cs_lo_m) && w <= nat(U_CW, ex.cs_hi_m) {
                        stop_base = stop_base.max(lvl_px(rlo - nat(U_CW, ex.cs_m_m)));
                        cons_ok = true;
                    }
                }
            }
            if !cons_ok && ex.sl_m > 0 {
                stop_base = stop_base.max(lvl_px(l.lp - nat(U_SL, ex.sl_m)));
            }
            // TK-773 (`zs`): short stop — a single price above the level (`L·(1 + zs %)`) for all lots; the «tightest» together with `s`, `sl`, `cw`
            if ex.zs_pm > 0 {
                let d = (i128::from(l.lp.abs()) * i128::from(ex.zs_pm) / 100_000) as i64;
                stop_base = stop_base.max(lvl_px(l.lp - d));
            }
            // TK-813 (`ps`): stop of the first lot of the place on idea cancellation — the «tightest» together with `s`, `sl`, `cw`, `zs`
            if l.ps != 0 {
                stop_base = stop_base.max(lvl_px(l.ps));
            }
            if ex.be_mode == 3 {
                let kb = if ex.ls_m > 0 { ex.ls_m } else { 500 };
                be_lvl = Some(e.min(l.far) - nat(U_LS, kb));
            }
            // TK-676 (`vf`): volatility stop — the distance is frozen at entry; the «tightest» together with `s`, `ls`, `sl`, `cw`
            if let Some(d_pm) = volstop::stop_pm(ex, l.vol, l.volz) {
                stop_base = stop_base.max(e - frac(ea, d_pm, 100_000));
            }
        }
        // TK-677 (`s2`): the position's common stop — the lot's hard stop stands at the given price (the stop of lot 1), not from its own entry price
        if let Some(sp) = stop_px {
            stop_base = sp.min(e - 1);
        }
        let lp = lc.map_or(0, |l| l.lp);
        let nx_lvl = if ex.nx_m > 0 {
            lvl_px(lp - nat(U_NX, ex.nx_m))
        } else {
            i64::MIN
        };
        let rules = lc.is_some()
            && (ex.tx_min > 0 || ex.rt_f_pm > 0 || ex.nx_m > 0 || ex.tu_min > 0 || ex.guard_opts());
        let dist = |x_pm: i64| lvl_dist(lp, x_pm);
        let unit = |k: usize| i128::from(ea) * i128::from(u.v[k]);
        let natr_stop = (ex.sn_m > 0).then(|| NatrStop {
            k0_m: ex.sn_m,
            sg: ex.sg,
            sb_m: ex.sb_m,
            sr_m: ex.sr_m,
            sd_m: ex.sd_m,
            unit: unit(U_SN),
            lo: frac(ea, NATR_STOP_MIN_PM, 100_000),
            hi: frac(ea, ex.s_pm, 100_000),
            entry_ms,
        });
        // TK-669 (`tpp`, `trp`): takes and the trail pullback — in percent of the entry price, not in NATR
        let tp_at = |i: i64| {
            if ex.tpp {
                e + frac(ea, tp_mult_m(ex, i, n), 100_000)
            } else {
                e + nat(U_TP, tp_mult_m(ex, i, n))
            }
        };
        let ladder: Vec<i64> = (0..n).map(tp_at).collect();
        // TK-697 (`tn`): the first take at the next level; `None` — the ordinary ladder (key off or the take is not suitable)
        let nt = if ex.tn_pct > 0 {
            lc.and_then(|l| next_take_plan(ex, l.nxt, e, nat(U_TNO, ex.tno_m), &ladder, notional))
        } else {
            None
        };
        // the recomputation of `tj` goes by the multipliers of the original steps (the take at the level does not use a multiplier: after it is filled it is not recomputed)
        // TK-827 (`rnt`): the take at the next level (`tn`) is first in the plan and is not snapped to a round number
        let snap_from = usize::from(nt.is_some());
        let step = (ex.tj_m > 0).then(|| StepLadder {
            delta_m: ex.tj_m,
            mults: match &nt {
                Some(pl) => pl
                    .steps
                    .iter()
                    .map(|&i| tp_mult_m(ex, i as i64, n))
                    .collect(),
                None => (0..n).map(|i| tp_mult_m(ex, i, n)).collect(),
            },
            unit: unit(U_TP),
        });
        let (mut tps, lots) = match nt {
            Some(pl) => (pl.tps, pl.lots),
            None => (ladder, tp_lots_n(ex, notional)),
        };
        // TK-827 (`rnt`): target at a round number — once at entry, before the trigger; a take on the other side of the entry or coinciding with a neighbor does not change
        if ex.rnt_pm > 0 {
            for i in snap_from..tps.len() {
                let prev = if i == 0 { e } else { tps[i - 1] };
                if let Some(v) = snap_take(s, tps[i], ex.rnt_pm).filter(|&v| v > prev) {
                    tps[i] = v;
                }
            }
        }
        let guard = Guard::new(s, e, entry_ms, ex, lc.as_ref(), u.base);
        let mut pos = Pos {
            e,
            tps,
            lots,
            a_dist: nat(U_TR, ex.a_m),
            r_dist: if ex.trp {
                frac(ea, ex.r_m, 100_000)
            } else {
                nat(U_TR, ex.r_m)
            },
            trp: ex.trp,
            tr: ex.tr,
            be_cfg: ex.be,
            rem: notional,
            stop_base,
            be_on: false,
            armed: false,
            trail: i64::MIN,
            maxp: p0,
            next_tp: 0,
            legs: Vec::new(),
            s,
            be_mode: ex.be_mode,
            be_lvl,
            rules,
            lp,
            tx_ms: ex.tx_min * 60_000,
            tx_x: dist(ex.tx_x_pm),
            rt_d: dist(ex.rt_f_pm),
            rt_ms: ex.rt_s * 1000,
            rw_ms: ex.rw_min * 60_000,
            rw_d: dist(ex.rw_d_pm),
            rw_t: if ex.rw_t_pm < 0 { -1 } else { dist(ex.rw_t_pm) },
            broke_ms: NONE_MS,
            rw_on: false,
            rw_cap: entry_ms + super::retest::RRE_BREAK_MIN * crate::breakout::data::MIN_MS,
            rt_k: ex.rt_k,
            tk_ext: lc.and_then(|l| l.tk_ext).unwrap_or(i64::MAX),
            pos_tk: false,
            touched_ms: NONE_MS,
            broke: false,
            below_since: NONE_MS,
            nx_lvl,
            tu_due: if ex.tu_min > 0 {
                entry_ms + ex.tu_min * 60_000
            } else {
                i64::MAX
            },
            guard,
            natr_stop,
            step,
            ad: AdTrail::new(ex, nat(U_TR, 1000)),
            lim: false,
            floor,
            ord: Vec::new(),
            ord_on: false,
            ord_stop: i64::MIN,
            ord_rem: 0,
            rnt: ex.rnt_pm,
            rns: ex.rns_pm,
            lvs: if lc.is_some() { ex.lvs_pm } else { 0 },
            rn_a: i64::MIN,
            lv_a: i64::MIN,
            lv: lc.map_or([0; 8], |l| l.lv),
            lv_n: lc.map_or(0, |l| l.lv_n),
            rm_tk: lc.map_or(0, |l| l.rm_tk),
            xc: ex.xc,
            opp: true,
            tz_due: {
                let t = if ex.fzt_min > 0 {
                    entry_ms + ex.fzt_min * 60_000
                } else {
                    i64::MAX
                };
                // TK-929 (`fzy`): the far part's exit on an alt bounce — the earlier of it and `fzt` (looked at up to `fzt`, else 24 h)
                let t = if ex.fzy_pm > 0 {
                    let until = t.min(entry_ms + 1440 * 60_000);
                    t.min(super::alt::bounce_due(entry_ms, ex.fzy_pm, until))
                } else {
                    t
                };
                // TK-951 (`xx`): the external exit moment — the earlier of it and the above
                t.min(lc.and_then(|l| l.xd_ms).unwrap_or(i64::MAX))
            },
            bx_dist: if ex.fzb_m > 0 {
                nat(U_TP, ex.fzb_m)
            } else {
                i64::MAX
            },
            bx_to: e + nat(U_TP, ex.fzbl_m),
            l2s_ms: lc.and_then(|l| l.l2s_ms).unwrap_or(i64::MAX),
            s1_until: if ex.s1_pm > 0 {
                lc.and_then(|l| l.s1_end).unwrap_or(i64::MIN)
            } else {
                i64::MIN
            },
            s1_px: if ex.s1_pm > 0 {
                e - frac(ea, ex.s1_pm, 100_000)
            } else {
                i64::MIN
            },
            l2s_px: if ex.l2s_pm > 0 {
                e - frac(ea, ex.l2s_pm, 100_000)
            } else {
                i64::MIN
            },
            // TK-968 (`xbe`): only a lot already open at the row's arrival (its fill strictly earlier) gets the stop at its entry price
            xbe_ms: lc
                .and_then(|l| l.xbe_ms)
                .filter(|&m| entry_ms < m)
                .unwrap_or(i64::MAX),
            xbm: ex.xbm > 0,
            xbe_st: 0,
        };
        // TK-787 (`rp`): a trade beyond the level within the signal → fill latency — the touch has already happened; then `rt`, `tt`, `tu`, `nx` as after a touch
        if let (true, true, Some((m, broke))) = (ex.rt_p, pos.rules, lc.and_then(|l| l.pre)) {
            pos.touched_ms = m;
            pos.broke = broke;
        }
        if ex.keep_orders {
            pos.ord_init(entry_ms);
            if pos.touched_ms != NONE_MS {
                pos.ord_touch(entry_ms);
                if pos.broke && pos.tx_ms > 0 {
                    pos.ord.push(OrdEv::new(
                        entry_ms, EV_CANCEL, OID_TX, TY_COND, 0, pos.rem, "broke",
                    ));
                }
            }
        }
        pos
    }

    /// TK-743: the lot's standing stop (frame) at a trade at `ms` — the «tightest» of the hard stop, breakeven, trail and NATR stop (the same formula as in `on_trade`).
    pub(super) fn eff_stop(&self, ms: i64) -> i64 {
        // TK-893 (`l2s`): the tighter stop of both lots after lot 2 filled
        let l2s_lvl = self.l2s_at(ms);
        let trail_lvl = if self.armed && !self.lim {
            self.trail
        } else {
            i64::MIN
        };
        let natr_lvl = self
            .natr_stop
            .as_ref()
            .map_or(i64::MIN, |n| self.e - n.dist(ms, self.next_tp));
        self.stop_base
            .max(l2s_lvl)
            .max(self.s1_at(ms))
            .max(self.xbe_at(ms))
            .max(trail_lvl)
            .max(natr_lvl)
            .max(self.rn_a)
            .max(self.lv_a)
    }

    /// TK-968 (`xbe`): the stop level (frame) of the stop-to-entry rule at a trade at `ms` — the lot's own entry price from `xbe_ms`; `i64::MIN` — not in force.
    fn xbe_at(&self, ms: i64) -> i64 {
        if ms >= self.xbe_ms {
            self.e
        } else {
            i64::MIN
        }
    }

    /// TK-985 (`s1`): the stop level (frame) of lot 1 while lot 2 is pending at a trade at `ms`; `i64::MIN` — not in force.
    fn s1_at(&self, ms: i64) -> i64 {
        if ms < self.s1_until {
            self.s1_px
        } else {
            i64::MIN
        }
    }

    /// TK-893 (`l2s`): the stop level (frame) of the lot-2-only rule at a trade at `ms`; `i64::MIN` — not in force.
    fn l2s_at(&self, ms: i64) -> i64 {
        if ms >= self.l2s_ms {
            self.l2s_px
        } else {
            i64::MIN
        }
    }

    /// TK-743: the lot's orders at entry — the take ladder (limit orders), the stop and the conditional exits before the touch (`nx`, `tu`).
    pub(super) fn ord_init(&mut self, entry_ms: i64) {
        self.ord_on = true;
        self.ord = Vec::with_capacity(64);
        let s = self.s;
        for (i, (&tp, &lot)) in self.tps.iter().zip(&self.lots).enumerate() {
            self.ord.push(OrdEv::new(
                entry_ms,
                EV_PLACE,
                i as u8,
                TY_LIMIT,
                s * tp,
                lot,
                "ladder",
            ));
        }
        let sp = self.eff_stop(entry_ms);
        self.ord_stop = sp;
        self.ord_rem = self.rem;
        self.ord.push(OrdEv::new(
            entry_ms,
            EV_PLACE,
            OID_STOP,
            TY_STOP,
            s * sp,
            self.rem,
            "entry",
        ));
        if self.nx_lvl != i64::MIN {
            self.ord.push(OrdEv::new(
                entry_ms,
                EV_PLACE,
                OID_NX,
                TY_COND,
                s * self.nx_lvl,
                self.rem,
                "until touch",
            ));
        }
        if self.tu_due != i64::MAX {
            let mut e = OrdEv::new(
                entry_ms,
                EV_PLACE,
                OID_TU,
                TY_COND,
                0,
                self.rem,
                "until touch",
            );
            e.aux = self.tu_due;
            self.ord.push(e);
        }
    }

    /// TK-743: a shift of the standing stop after a trade at `ms` (breakeven, trail, NATR stop, the remainder after takes) — one event per ms.
    pub(super) fn log_stop(&mut self, ms: i64) {
        let sp = self.eff_stop(ms);
        if sp != self.ord_stop || self.rem != self.ord_rem {
            let note = if self.rn_a == sp {
                "rn"
            } else if self.lv_a == sp {
                "lv"
            } else if self.armed && !self.lim && self.trail >= sp {
                "trail"
            } else if self.s1_at(ms) == sp && sp > self.stop_base {
                "s1"
            } else if self.l2s_at(ms) == sp && sp > self.stop_base {
                "l2s"
            } else if self.xbe_at(ms) == sp && sp > self.stop_base {
                "xbe"
            } else if self.be_on {
                "be"
            } else {
                "rest"
            };
            self.ord_stop = sp;
            self.ord_rem = self.rem;
            push_reprice(
                &mut self.ord,
                OrdEv::new(
                    ms,
                    EV_REPRICE,
                    OID_STOP,
                    TY_STOP,
                    self.s * sp,
                    self.rem,
                    note,
                ),
            );
        }
    }

    /// TK-743: the first touch of the level at `ms` — the «before the touch» conditions are removed, the «after the touch» conditions are set (return, exit by time).
    pub(super) fn ord_touch(&mut self, ms: i64) {
        let s = self.s;
        if self.nx_lvl != i64::MIN {
            self.ord.push(OrdEv::new(
                ms,
                EV_CANCEL,
                OID_NX,
                TY_COND,
                s * self.nx_lvl,
                self.rem,
                "touched",
            ));
        }
        if self.tu_due != i64::MAX {
            let mut e = OrdEv::new(ms, EV_CANCEL, OID_TU, TY_COND, 0, self.rem, "touched");
            e.aux = self.tu_due;
            self.ord.push(e);
        }
        if self.rt_d > 0 {
            let mut e = OrdEv::new(
                ms,
                EV_PLACE,
                OID_RT,
                TY_COND,
                s * (self.lp - self.rt_dist()),
                self.rem,
                "touched",
            );
            e.aux = self.rt_ms;
            self.ord.push(e);
        }
        if self.tx_ms > 0 {
            let mut e = OrdEv::new(ms, EV_PLACE, OID_TX, TY_COND, 0, self.rem, "touched");
            e.aux = self.touched_ms + self.tx_ms;
            self.ord.push(e);
        }
    }

    /// TK-870 (`rm`): the return threshold in the frame — the level minus the effective return depth; the return rule triggers on a trade at or below it.
    pub(super) fn rt_thr(&self) -> i64 {
        self.lp - self.rt_dist()
    }

    /// TK-870 (`rm`): the maker return order is placed at `ms` (frame limit `px`, in the book from `live`) — the order log.
    pub(super) fn ord_rt_place(&mut self, ms: i64, live: i64, px: i64) {
        let mut e = OrdEv::new(
            ms,
            EV_PLACE,
            OID_RT,
            TY_LIMIT,
            self.s * px,
            self.rem,
            "rt maker",
        );
        e.aux = live;
        self.ord.push(e);
    }

    /// TK-870 (`rm`): the maker return order is cancelled at `ms` (the price went too far / another exit) — the order log.
    pub(super) fn ord_rt_cancel(&mut self, ms: i64, why: &'static str) {
        self.ord.push(OrdEv::new(
            ms, EV_CANCEL, OID_RT, TY_LIMIT, 0, self.rem, why,
        ));
    }

    /// TK-772 (`rk`): the effective return depth — after the first take 0 (the threshold is the level), otherwise `rt_d`.
    pub(super) fn rt_dist(&self) -> i64 {
        let base = if self.rt_k && (self.next_tp > 0 || self.pos_tk) {
            0
        } else {
            self.rt_d
        };
        // TK-1038 (`rw`): inside the window the threshold is held at `rw_t` (looser only)
        if self.rw_on {
            base.max(self.rw_t)
        } else {
            base
        }
    }

    /// TK-1038 (`rw`): the window state at the print `(ms, p)`: the break is the first print at or beyond `lp + rw_d`; the window is `[broke_ms, broke_ms + rw_ms)`. The order log gets the conditional return order
    /// re-priced (or cancelled, `rw_t < 0`) at the break and put back at the end of the window (the event time is the end of the window, not the print that notices it).
    fn rw_step(&mut self, ms: i64, p: i64) {
        if self.broke_ms == NONE_MS && ms <= self.rw_cap && p >= self.lp + self.rw_d {
            self.broke_ms = ms;
        }
        let on = self.broke_ms != NONE_MS && ms < self.broke_ms + self.rw_ms;
        if on == self.rw_on {
            return;
        }
        self.rw_on = on;
        if !self.ord_on || self.rt_d == 0 {
            return;
        }
        let t = if on {
            self.broke_ms
        } else {
            self.broke_ms + self.rw_ms
        };
        let mut e = if on && self.rw_t < 0 {
            OrdEv::new(t, EV_CANCEL, OID_RT, TY_COND, 0, self.rem, "rw window")
        } else {
            let ev = if !on && self.rw_t < 0 {
                EV_PLACE
            } else {
                EV_REPRICE
            };
            let why = if on { "rw window" } else { "rw window over" };
            OrdEv::new(
                t,
                ev,
                OID_RT,
                TY_COND,
                self.s * (self.lp - self.rt_dist()),
                self.rem,
                why,
            )
        };
        e.aux = self.rt_ms;
        self.ord.push(e);
    }

    /// TK-743: the limit trail has been placed on the exchange (`tl`) — the remaining takes are cancelled at `ms`.
    pub(super) fn ord_cancel_takes(&mut self, ms: i64) {
        for i in self.next_tp..self.tps.len() {
            self.ord.push(OrdEv::new(
                ms,
                EV_CANCEL,
                i as u8,
                TY_LIMIT,
                self.s * self.tps[i],
                self.lots[i],
                "trail limit set",
            ));
        }
    }

    /// TK-743: end of the lot — the fill of the exit order by exit kind and the cancellation of all other orders. `xm`, `px` — time and price of the last leg, `trig` — trigger time
    /// (differs from `xm` with an exit latency), `limit` — an exit by the limit trail order, `trl` — an exit by the trail as a limit order.
    pub(super) fn ord_close(
        &mut self,
        xm: i64,
        px: i64,
        kind: ExitKind,
        trig: i64,
        limit: bool,
        trl: bool,
    ) {
        let rem = self.rem;
        let (oid, typ, note) = match kind {
            ExitKind::Takes => {
                cancel_open(&mut self.ord, xm, "all takes filled");
                return;
            }
            ExitKind::Trail if trl => (
                OID_TRL,
                if limit { TY_LIMIT } else { TY_MARKET },
                if limit {
                    "trail limit"
                } else {
                    "trail limit, marketable at arrival"
                },
            ),
            ExitKind::HardStop => (OID_STOP, TY_STOP, "stop"),
            ExitKind::BreakEven => (OID_STOP, TY_STOP, "be"),
            ExitKind::Trail => (OID_STOP, TY_STOP, "trail"),
            ExitKind::Return if limit => (OID_RT, TY_LIMIT, "rt maker"),
            ExitKind::Return => (OID_RT, TY_COND, "rt"),
            ExitKind::TimeExit => (OID_TX, TY_COND, "tx"),
            ExitKind::NoTouch => (OID_NX, TY_COND, "nx"),
            ExitKind::TimeNoTouch => (OID_TU, TY_COND, "tu"),
            ExitKind::LossTime => (OID_LT, TY_COND, "lt"),
            ExitKind::Adverse => (OID_AV, TY_COND, "av"),
            ExitKind::AgainstEntry => (OID_AX, TY_COND, "ax"),
            ExitKind::Situational => (OID_SX, TY_COND, "sx"),
            ExitKind::StuckBusy => (OID_SB, TY_COND, "sb"),
            ExitKind::Forced => (OID_EXIT, TY_MARKET, "forced: end of data"),
            ExitKind::RoundAnchor => (OID_STOP, TY_STOP, "rn"),
            ExitKind::LevelAnchor => (OID_STOP, TY_STOP, "lv"),
        };
        if !self.ord.iter().any(|e| e.oid == oid) {
            self.ord
                .push(OrdEv::new(trig, EV_PLACE, oid, typ, 0, rem, note));
        }
        let mut f = OrdEv::new(xm, EV_FILL, oid, typ, px, rem, note);
        if trig != xm {
            f.aux = trig;
        }
        self.ord.push(f);
        cancel_open(&mut self.ord, xm, "position closed");
    }

    /// Limit takes passed strictly through by trade `p`.
    pub(super) fn fill_takes(&mut self, ms: i64, p: i64) {
        let filled0 = self.next_tp;
        while self.next_tp < self.tps.len() && p > self.tps[self.next_tp] {
            let lot = self.lots[self.next_tp];
            self.legs.push(TLeg {
                ms,
                px: self.s * self.tps[self.next_tp],
                u: lot,
                maker: true,
            });
            if self.ord_on {
                self.ord.push(OrdEv::new(
                    ms,
                    EV_FILL,
                    self.next_tp as u8,
                    TY_LIMIT,
                    self.s * self.tps[self.next_tp],
                    lot,
                    "",
                ));
            }
            self.rem -= lot;
            if self.be_cfg {
                // §13.19 `bm`: 0 — stop at the entry price after the 1st take; 1 — off; 2 — after the 2nd; 3 — beyond the level
                let to = match (self.be_mode, self.next_tp) {
                    (0 | 3, 0) | (2, 1) => Some(self.be_lvl.unwrap_or(self.e)),
                    _ => None,
                };
                if let Some(lvl) = to {
                    self.be_on = true;
                    self.stop_base = self.stop_base.max(lvl);
                }
            }
            self.next_tp += 1;
        }
        // TK-772 (`rk`): the first take is filled — the conditional return order, if it is already standing (the level was touched), is moved to the level
        if self.rt_k
            && filled0 == 0
            && self.next_tp > 0
            && !self.pos_tk
            && self.ord_on
            && self.rt_d > 0
            && self.touched_ms != NONE_MS
        {
            let mut e = OrdEv::new(
                ms,
                EV_REPRICE,
                OID_RT,
                TY_COND,
                self.s * self.lp,
                self.rem,
                "take filled",
            );
            e.aux = self.rt_ms;
            self.ord.push(e);
        }
        // §13.21 (`tj`): the ladder is recomputed after this trade — effective from the next one (within the trade the steps go at the earlier prices)
        if self.next_tp > filled0 {
            if let Some(st) = &self.step {
                let f = 1000 + i128::from(st.delta_m) * self.next_tp as i128;
                let nt = self.next_tp;
                // TK-827 (`rnt`): the recomputed steps are snapped to a round number again (after the `tj` recomputation)
                let mut prev = nt.checked_sub(1).map_or(self.e, |j| self.tps[j]);
                let rest = self.tps[nt..].iter_mut().zip(&st.mults[nt..]).enumerate();
                for (k, (tp, &m)) in rest {
                    let old = *tp;
                    *tp = self.e
                        + (st.unit * i128::from(m) * f / (i128::from(SCALE) * 1_000_000)) as i64;
                    if self.rnt > 0 {
                        if let Some(v) = snap_take(self.s, *tp, self.rnt).filter(|&v| v > prev) {
                            *tp = v;
                        }
                    }
                    prev = *tp;
                    if self.ord_on && *tp != old {
                        self.ord.push(OrdEv::new(
                            ms,
                            EV_REPRICE,
                            (nt + k) as u8,
                            TY_LIMIT,
                            self.s * *tp,
                            self.lots[nt + k],
                            "tj",
                        ));
                    }
                }
            }
        }
    }

    /// A trade at price `p` (frame) at the moment `ms`. `Some(вид)` — a stop triggered on this trade (filled at `p`).
    pub(super) fn on_trade(&mut self, ms: i64, p: i64) -> Option<ExitKind> {
        let r = self.on_trade_inner(ms, p);
        if self.ord_on && r.is_none() {
            self.log_stop(ms);
        }
        r
    }

    pub(super) fn on_trade_inner(&mut self, ms: i64, p: i64) -> Option<ExitKind> {
        // TK-968 (`xbe`, `xbm`): the first trade at or after the row's arrival decides — at or beyond the entry price (frame `p ≤ e`): beyond (under `xbm` the row is dropped: the base stop stays),
        // otherwise armed; `xbe_ms = i64::MAX` (off, or the lot was not open at the arrival) never decides
        if self.xbe_st == 0 && ms >= self.xbe_ms {
            if p <= self.e {
                self.xbe_st = 2;
                if self.xbm {
                    self.xbe_ms = i64::MAX;
                }
            } else {
                self.xbe_st = 1;
            }
        }
        let trail_lvl = if self.armed && !self.lim {
            self.trail
        } else {
            i64::MIN
        };
        // §13.21: the NATR stop is recomputed on every trade; the «tightest of the active» — the level closest to the price (in the frame — the largest)
        let natr_lvl = self
            .natr_stop
            .as_ref()
            .map_or(i64::MIN, |n| self.e - n.dist(ms, self.next_tp));
        // TK-834 (`xc`): on a trade of the exit side a stop of the marked kind does not trigger — its level is not counted (the other stops — as before)
        let skip = |bit: i64| self.xc & bit != 0 && !self.opp;
        let (stop_base, natr_lvl, l2s_lvl, xbe_lvl) = if skip(4) {
            (i64::MIN, i64::MIN, i64::MIN, i64::MIN)
        } else {
            (
                self.stop_base,
                natr_lvl,
                self.l2s_at(ms).max(self.s1_at(ms)),
                self.xbe_at(ms),
            )
        };
        // TK-893 (`l2s`), TK-985 (`s1`): a hard stop like `stop_base` (the kind — `stop`, never `be`); without the keys `l2s_lvl = i64::MIN` and `sb == stop_base`
        let sb = stop_base.max(l2s_lvl);
        let trail_lvl = if skip(2) { i64::MIN } else { trail_lvl };
        let (rn_a, lv_a) = if skip(2) {
            (i64::MIN, i64::MIN)
        } else {
            (self.rn_a, self.lv_a)
        };
        // TK-968 (`xbe`): the stop at the entry price from the row's arrival; the kind is `be` when it is the strictly tightest hard stop; without the key `xbe_lvl = i64::MIN` — nothing changes
        let sp0 = sb.max(xbe_lvl).max(trail_lvl).max(natr_lvl);
        let sp = sp0.max(rn_a).max(lv_a);
        if p <= sp {
            // TK-827: the anchor strictly tighter than the other stops — the exit `rn` / `lv` (on a tie — the earlier exit kind)
            if rn_a.max(lv_a) > sp0 {
                return Some(if rn_a >= lv_a {
                    ExitKind::RoundAnchor
                } else {
                    ExitKind::LevelAnchor
                });
            }
            return Some(if trail_lvl > sb.max(natr_lvl).max(xbe_lvl) {
                ExitKind::Trail
            } else if natr_lvl > sb.max(xbe_lvl) {
                ExitKind::HardStop
            } else if xbe_lvl > sb || (self.be_on && l2s_lvl <= stop_base) {
                ExitKind::BreakEven
            } else {
                ExitKind::HardStop
            });
        }
        if self.lim {
            return if self.rules {
                self.level_exit(ms, p)
            } else {
                None
            };
        }
        self.fill_takes(ms, p);
        // TK-669 (`q = 100`): the ladder closed the position entirely — exit at the trade of the last take
        if self.rem <= 0 {
            return Some(ExitKind::Takes);
        }
        self.maxp = self.maxp.max(p);
        // TK-929 (`fzb`): the far part moved `fzb` NATR in favour — its hard stop to the entry + `fzbl` NATR (from the next trade, as the lot's breakeven)
        if self.maxp - self.e >= self.bx_dist {
            self.stop_base = self.stop_base.max(self.bx_to);
            self.be_on = true;
            self.bx_dist = i64::MAX;
        }
        let arm = if self.trp {
            self.next_tp > 0
        } else {
            self.maxp - self.e >= self.a_dist
        };
        if !self.armed && arm && self.tr {
            self.armed = true;
        }
        match self.ad.is_some() {
            false if self.armed => self.trail = self.trail.max(self.maxp - self.r_dist),
            false => {}
            true => self.ad_trail(ms, p),
        }
        // TK-827: anchors behind a passed round number (`rns`) and level (`lvs`) — only in profit (beyond the entry price), only tightened; computed by integer division on every trade
        if self.rns > 0 {
            let a = round_anchor(self.s, p, self.rns);
            if a > self.e {
                self.rn_a = self.rn_a.max(a);
            }
        }
        if self.lvs > 0 {
            for &lf in &self.lv[..usize::from(self.lv_n)] {
                let a = level_anchor(lf, p, self.lvs);
                if a > self.e {
                    self.lv_a = self.lv_a.max(a);
                }
            }
        }
        // TK-865 (`fzt`): the far part's exit by time — a market exit (kind `tx`) on the first trade not earlier than `вход + T`
        if ms >= self.tz_due {
            return Some(ExitKind::TimeExit);
        }
        if self.rules {
            return self.level_exit(ms, p);
        }
        None
    }

    /// TK-799 (`tw`): the adaptive trail's bars are updated on every trade (and before arming); the trail only tightens.
    pub(super) fn ad_trail(&mut self, ms: i64, p: i64) {
        let Some(ad) = self.ad.as_mut() else {
            return;
        };
        let piv = ad.on_tick(ms, p);
        if !self.armed {
            return;
        }
        let r = self.r_dist;
        let lvl = match ad.mode {
            1 => {
                let give = (i128::from(self.maxp - self.e) * i128::from(ad.g_m) / 1000) as i64;
                self.maxp - r.max(give)
            }
            2 => match piv {
                Some(c) => c - ad.buf,
                // arming: the starting level `макс − rr·NATR` once, afterwards — pivots only
                None if self.trail == i64::MIN => self.maxp - r,
                None => i64::MIN,
            },
            3 => {
                let d = (i128::from(ad.atr()) * i128::from(ad.rr_m) / 1000) as i64;
                self.maxp - d
            }
            _ => {
                let f = (1000 + ad.step_m * self.next_tp as i64).max(100);
                self.maxp - (i128::from(r) * i128::from(f) / 1000) as i64
            }
        };
        self.trail = self.trail.max(lvl);
    }

    /// §13.19: exit by time (`tt/tb`) and on a return beyond the level (`rf/rs`); «crossed» — a trade `p ≥ L`.
    pub(super) fn level_exit(&mut self, ms: i64, p: i64) -> Option<ExitKind> {
        // TK-800 (`rd`, D1): a take of another lot of the position is filled — the return threshold of this lot is also the level (a conditional order, if already standing, is moved)
        if !self.pos_tk && ms >= self.tk_ext {
            self.pos_tk = true;
            if self.rt_k
                && self.next_tp == 0
                && self.ord_on
                && self.rt_d > 0
                && self.touched_ms != NONE_MS
            {
                let mut e = OrdEv::new(
                    ms,
                    EV_REPRICE,
                    OID_RT,
                    TY_COND,
                    self.s * self.lp,
                    self.rem,
                    "position take",
                );
                e.aux = self.rt_ms;
                self.ord.push(e);
            }
        }
        if self.touched_ms == NONE_MS && p >= self.lp {
            self.touched_ms = ms;
            if self.ord_on {
                self.ord_touch(ms);
            }
        }
        // TK-789: protections from the stop — the situational stop (`sx`) also acts after the touch; `lt`, `av` — only before the touch
        if let Some(g) = self.guard.as_mut() {
            if let Some(k) = g.on_trade(ms, p, self.touched_ms == NONE_MS) {
                return Some(k);
            }
        }
        if self.touched_ms == NONE_MS {
            // §13.31 (`nx`): before the touch the price moved away from the level against the position by X·NATR — the scenario is cancelled
            if p <= self.nx_lvl {
                return Some(ExitKind::NoTouch);
            }
            // TK-649 (`tu`): the level was not touched within T minutes of the entry
            return (ms >= self.tu_due).then_some(ExitKind::TimeNoTouch);
        }
        if !self.broke && p >= self.lp + self.tx_x {
            self.broke = true;
            if self.ord_on && self.tx_ms > 0 {
                self.ord.push(OrdEv::new(
                    ms, EV_CANCEL, OID_TX, TY_COND, 0, self.rem, "broke",
                ));
            }
        }
        if self.tx_ms > 0 && !self.broke && ms >= self.touched_ms + self.tx_ms {
            return Some(ExitKind::TimeExit);
        }
        if self.rw_ms > 0 {
            self.rw_step(ms, p);
        }
        // TK-1038 (`rw`, `rwt < 0`): inside the window the return exit is off — the hold is reset
        if self.rw_on && self.rw_t < 0 {
            self.below_since = NONE_MS;
            return None;
        }
        // TK-834 (`xc` & 1): a trade of the exit side does not start the return and does not start or reset the hold `rs`
        if self.rt_d > 0 && (self.xc & 1 == 0 || self.opp) {
            if p <= self.lp - self.rt_dist() {
                if self.below_since == NONE_MS {
                    self.below_since = ms;
                }
                if ms - self.below_since >= self.rt_ms {
                    return Some(ExitKind::Return);
                }
            } else {
                self.below_since = NONE_MS;
            }
        }
        None
    }
}
