//! Фаза 2: модель позиции `Pos` — вход, тейки, стопы и выход по сделкам.

use super::plan::{lvl_dist, next_take_plan, tp_lots_n, tp_mult_m, LevelCtx, TLeg, Units};
use super::round::{level_anchor, round_anchor, snap_take};
use super::stops::{AdTrail, Guard, NatrStop, StepLadder, NATR_STOP_MIN_PM, NONE_MS};
use crate::breakout::data::SCALE;
use crate::breakout::orders::{
    cancel_open, push_reprice, OrdEv, EV_CANCEL, EV_FILL, EV_PLACE, EV_REPRICE, OID_AV, OID_AX,
    OID_EXIT, OID_LT, OID_NX, OID_RT, OID_STOP, OID_SX, OID_TRL, OID_TU, OID_TX, TY_COND, TY_LIMIT,
    TY_MARKET, TY_STOP,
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
    /// §13.19: безубыток (режим `bm`) и его стоп «за уровнем».
    pub(super) be_mode: u8,
    pub(super) be_lvl: Option<i64>,
    /// §13.19: правила от уровня — цена уровня (рама), выход по времени (мс; 0 — нет) и глубина «пробоя», возврат (глубина, мс; 0 — нет).
    pub(super) rules: bool,
    pub(super) lp: i64,
    pub(super) tx_ms: i64,
    pub(super) tx_x: i64,
    pub(super) rt_d: i64,
    pub(super) rt_ms: i64,
    /// TK-772 (`rk`): после первого исполненного тейка порог возврата — сам уровень (расстояние 0), а не `lp − rt_d`.
    pub(super) rt_k: bool,
    /// TK-800 (`rd`, D1): время первого тейка другого лота позиции (`i64::MAX` — нет) и признак «уже наступило».
    pub(super) tk_ext: i64,
    pub(super) pos_tk: bool,
    pub(super) touched_ms: i64,
    pub(super) broke: bool,
    pub(super) below_since: i64,
    /// §13.31 (`nx`): до касания цена ≤ этого порога (рама) — выход «сценарий отменён»; `i64::MIN` — выкл.
    pub(super) nx_lvl: i64,
    /// TK-649 (`tu`): срок касания — `вход + T` (мс); `i64::MAX` — выкл.
    pub(super) tu_due: i64,
    /// TK-789: защиты от стопа (`lt`, `av`, `sx`); `None` — выкл.
    pub(super) guard: Option<Box<Guard>>,
    /// §13.21: NATR-стоп (`sn`) и шаг лестницы тейков (`tj`); `None` — выкл.
    pub(super) natr_stop: Option<NatrStop>,
    pub(super) step: Option<StepLadder>,
    /// TK-799 (`tw`): адаптивный трейл; `None` — прежний.
    pub(super) ad: Option<AdTrail>,
    /// v22 (`tl`): лимитный приказ трейла стоит — тейки сняты, трейл заморожен, остаются рыночные стопы и выходы от уровня.
    pub(super) lim: bool,
    /// TK-669 (`trp`): трейл включается первым исполненным тейком (откат `r_dist` — уже в цене), а не ходом `+a` NATR.
    pub(super) trp: bool,
    /// TK-776 V2 (`tr`): `false` — трейл не взводится.
    pub(super) tr: bool,
    /// TK-681 (`sm`): см. `TickOut::floor`.
    pub(super) floor: [bool; 2],
    /// TK-743: журнал заявок лота (`ExitCfg::keep_orders`); выключен — пуст, память не выделяется.
    pub(super) ord: Vec<OrdEv>,
    pub(super) ord_on: bool,
    /// Последняя записанная цена действующего стопа (рама) и остаток, под который он стоит.
    pub(super) ord_stop: i64,
    pub(super) ord_rem: i64,
    /// TK-827: отступы `rnt` (цель у круглого), `rns` (якорь за круглым), `lvs` (якорь за уровнем), тысячные процента; 0 — выкл.
    pub(super) rnt: i64,
    pub(super) rns: i64,
    pub(super) lvs: i64,
    /// TK-827: стоп-якоря (рама) — цена якоря за последним пройденным круглым / уровнем; `i64::MIN` — нет. Одно `i64` на ключ, без поиска и памяти.
    pub(super) rn_a: i64,
    pub(super) lv_a: i64,
    /// TK-827 (`lvs`): уровни за уровнем входа (рама, по возрастанию), `lv_n` — сколько (`LevelCtx::lv`).
    pub(super) lv: [i64; 8],
    pub(super) lv_n: u8,
    /// TK-834 (`xc`): маска видов выхода, которые срабатывают только на сделке стороны, противоположной заявке выхода (1 `rt`, 2 трейл и якоря, 4 стоп); 0 — выкл.
    pub(super) xc: i64,
    /// TK-834: текущая сделка — противоположной стороны (бид у шорта); проставляет `sim_tail` перед каждым `on_trade`; `true` — «любая сделка» (до TK-834).
    pub(super) opp: bool,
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
        // TK-776 V3: расстояние `x_m` тысячных единицы механики `k` (`U_*`)
        let nat = |k: usize, x_m: i64| -> i64 {
            (i128::from(ea) * i128::from(u.v[k]) * i128::from(x_m) / (i128::from(SCALE) * 1000))
                as i64
        };
        let n = ex.n_tp as i64;
        // TK-681 (`sm`): цена от уровня не ближе `sm` % от входа (расстояние округлено от входа); `sm = 0` — прежний зажим `вход − 1e-8`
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
            // §13.31: стоп за проторговкой (`cw`) — если ширина диапазона в допуске `[cl, ch]` NATR; иначе запасной резиновый стоп от уровня (`sl`)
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
            // TK-773 (`zs`): короткий стоп — одна цена над уровнем (`L·(1 + zs %)`) на все лоты; «самый плотный» вместе с `s`, `sl`, `cw`
            if ex.zs_pm > 0 {
                let d = (i128::from(l.lp.abs()) * i128::from(ex.zs_pm) / 100_000) as i64;
                stop_base = stop_base.max(lvl_px(l.lp - d));
            }
            // TK-813 (`ps`): стоп первой пачки места по отмене идеи — «самый плотный» вместе с `s`, `sl`, `cw`, `zs`
            if l.ps != 0 {
                stop_base = stop_base.max(lvl_px(l.ps));
            }
            if ex.be_mode == 3 {
                let kb = if ex.ls_m > 0 { ex.ls_m } else { 500 };
                be_lvl = Some(e.min(l.far) - nat(U_LS, kb));
            }
            // TK-676 (`vf`): стоп от волатильности — расстояние заморожено на входе; «самый плотный» вместе с `s`, `ls`, `sl`, `cw`
            if let Some(d_pm) = volstop::stop_pm(ex, l.vol, l.volz) {
                stop_base = stop_base.max(e - frac(ea, d_pm, 100_000));
            }
        }
        // TK-677 (`s2`): общий стоп позиции — жёсткий стоп лота стоит на заданной цене (стоп лота 1), а не от своей цены входа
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
        // TK-669 (`tpp`, `trp`): тейки и откат трейла — в процентах цены входа, а не в NATR
        let tp_at = |i: i64| {
            if ex.tpp {
                e + frac(ea, tp_mult_m(ex, i, n), 100_000)
            } else {
                e + nat(U_TP, tp_mult_m(ex, i, n))
            }
        };
        let ladder: Vec<i64> = (0..n).map(tp_at).collect();
        // TK-697 (`tn`): первый тейк у следующего уровня; `None` — обычная лестница (ключ выключен или тейк не годится)
        let nt = if ex.tn_pct > 0 {
            lc.and_then(|l| next_take_plan(ex, l.nxt, e, nat(U_TNO, ex.tno_m), &ladder, notional))
        } else {
            None
        };
        // пересчёт `tj` идёт по множителям исходных ступеней (у тейка у уровня множитель не используется: после его исполнения он не пересчитывается)
        // TK-827 (`rnt`): тейк у следующего уровня (`tn`) — первый в плане и не привязывается к круглому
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
        // TK-827 (`rnt`): цель у круглого — один раз на входе, до триггера; тейк по ту сторону входа или совпавший с соседом не меняется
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
            xc: ex.xc,
            opp: true,
        };
        // TK-787 (`rp`): сделка за уровнем внутри задержки сигнал → заполнение — касание уже было; дальше `rt`, `tt`, `tu`, `nx` как после касания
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

    /// TK-743: действующий стоп лота (рама) на сделке в `ms` — «самый плотный» из жёсткого, безубытка, трейла и NATR-стопа (та же формула, что в `on_trade`).
    pub(super) fn eff_stop(&self, ms: i64) -> i64 {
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
            .max(trail_lvl)
            .max(natr_lvl)
            .max(self.rn_a)
            .max(self.lv_a)
    }

    /// TK-743: заявки лота на входе — лестница тейков (лимитки), стоп и условные выходы до касания (`nx`, `tu`).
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

    /// TK-743: сдвиг действующего стопа после сделки в `ms` (безубыток, трейл, NATR-стоп, остаток после тейков) — одно событие на мс.
    pub(super) fn log_stop(&mut self, ms: i64) {
        let sp = self.eff_stop(ms);
        if sp != self.ord_stop || self.rem != self.ord_rem {
            let note = if self.rn_a == sp {
                "rn"
            } else if self.lv_a == sp {
                "lv"
            } else if self.armed && !self.lim && self.trail >= sp {
                "trail"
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

    /// TK-743: первое касание уровня в `ms` — снимаются условия «до касания», ставятся условия «после касания» (возврат, выход по времени).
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

    /// TK-772 (`rk`): действующая глубина возврата — после первого тейка 0 (порог — уровень), иначе `rt_d`.
    pub(super) fn rt_dist(&self) -> i64 {
        if self.rt_k && (self.next_tp > 0 || self.pos_tk) {
            0
        } else {
            self.rt_d
        }
    }

    /// TK-743: лимитный трейл встал на биржу (`tl`) — оставшиеся тейки сняты в `ms`.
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

    /// TK-743: конец лота — исполнение выходной заявки по виду выхода и снятие всех остальных заявок. `xm`, `px` — время и цена последней ноги, `trig` — время срабатывания
    /// (отличается от `xm` при задержке выхода), `limit` — выход лимитным приказом трейла, `trl` — выход трейлом-лимиткой.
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
            ExitKind::Return => (OID_RT, TY_COND, "rt"),
            ExitKind::TimeExit => (OID_TX, TY_COND, "tx"),
            ExitKind::NoTouch => (OID_NX, TY_COND, "nx"),
            ExitKind::TimeNoTouch => (OID_TU, TY_COND, "tu"),
            ExitKind::LossTime => (OID_LT, TY_COND, "lt"),
            ExitKind::Adverse => (OID_AV, TY_COND, "av"),
            ExitKind::AgainstEntry => (OID_AX, TY_COND, "ax"),
            ExitKind::Situational => (OID_SX, TY_COND, "sx"),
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

    /// Тейки-лимитки, пройденные сделкой `p` строго насквозь.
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
                // §13.19 `bm`: 0 — стоп в цену входа после 1-го тейка; 1 — выкл; 2 — после 2-го; 3 — за уровнем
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
        // TK-772 (`rk`): первый тейк исполнен — условная заявка возврата, если уже стоит (уровень тронут), переносится на уровень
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
        // §13.21 (`tj`): лестница пересчитана после этой сделки — действует со следующей (внутри сделки ступени идут по прежним ценам)
        if self.next_tp > filled0 {
            if let Some(st) = &self.step {
                let f = 1000 + i128::from(st.delta_m) * self.next_tp as i128;
                let nt = self.next_tp;
                // TK-827 (`rnt`): пересчитанные ступени снова привязываются к круглому (после пересчёта `tj`)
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

    /// Сделка с ценой `p` (рама) в момент `ms`. `Some(вид)` — стоп сработал на этой сделке (исполнение по `p`).
    pub(super) fn on_trade(&mut self, ms: i64, p: i64) -> Option<ExitKind> {
        let r = self.on_trade_inner(ms, p);
        if self.ord_on && r.is_none() {
            self.log_stop(ms);
        }
        r
    }

    pub(super) fn on_trade_inner(&mut self, ms: i64, p: i64) -> Option<ExitKind> {
        let trail_lvl = if self.armed && !self.lim {
            self.trail
        } else {
            i64::MIN
        };
        // §13.21: NATR-стоп пересчитывается на каждой сделке; «самый плотный из активных» — уровень, ближайший к цене (в рамe — наибольший)
        let natr_lvl = self
            .natr_stop
            .as_ref()
            .map_or(i64::MIN, |n| self.e - n.dist(ms, self.next_tp));
        // TK-834 (`xc`): на сделке стороны выхода стоп отмеченного вида не срабатывает — его уровень не учитывается (остальные стопы — как раньше)
        let skip = |bit: i64| self.xc & bit != 0 && !self.opp;
        let (stop_base, natr_lvl) = if skip(4) {
            (i64::MIN, i64::MIN)
        } else {
            (self.stop_base, natr_lvl)
        };
        let trail_lvl = if skip(2) { i64::MIN } else { trail_lvl };
        let (rn_a, lv_a) = if skip(2) {
            (i64::MIN, i64::MIN)
        } else {
            (self.rn_a, self.lv_a)
        };
        let sp0 = stop_base.max(trail_lvl).max(natr_lvl);
        let sp = sp0.max(rn_a).max(lv_a);
        if p <= sp {
            // TK-827: якорь строго плотнее остальных стопов — выход `rn` / `lv` (при равенстве — прежний вид выхода)
            if rn_a.max(lv_a) > sp0 {
                return Some(if rn_a >= lv_a {
                    ExitKind::RoundAnchor
                } else {
                    ExitKind::LevelAnchor
                });
            }
            return Some(if trail_lvl > stop_base.max(natr_lvl) {
                ExitKind::Trail
            } else if natr_lvl > stop_base {
                ExitKind::HardStop
            } else if self.be_on {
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
        // TK-669 (`q = 100`): лестница закрыла позицию целиком — выход на сделке последнего тейка
        if self.rem <= 0 {
            return Some(ExitKind::Takes);
        }
        self.maxp = self.maxp.max(p);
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
        // TK-827: якоря за пройденным круглым (`rns`) и уровнем (`lvs`) — только в плюсе (за ценой входа), только подтягиваются; считается целым делением на каждой сделке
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
        if self.rules {
            return self.level_exit(ms, p);
        }
        None
    }

    /// TK-799 (`tw`): бары адаптивного трейла обновляются на каждой сделке (и до взвода); трейл только подтягивается.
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
                // взвод: стартовый уровень `макс − rr·NATR` один раз, дальше — только пивоты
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

    /// §13.19: выход по времени (`tt/tb`) и при возврате за уровень (`rf/rs`); «пересекли» — сделка `p ≥ L`.
    pub(super) fn level_exit(&mut self, ms: i64, p: i64) -> Option<ExitKind> {
        // TK-800 (`rd`, D1): тейк другого лота позиции исполнен — порог возврата этого лота тоже уровень (условная заявка, если уже стоит, переносится)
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
        // TK-789: защиты от стопа — ситуационный стоп (`sx`) действует и после касания; `lt`, `av` — только до касания
        if let Some(g) = self.guard.as_mut() {
            if let Some(k) = g.on_trade(ms, p, self.touched_ms == NONE_MS) {
                return Some(k);
            }
        }
        if self.touched_ms == NONE_MS {
            // §13.31 (`nx`): до касания цена ушла от уровня против позиции на X·NATR — сценарий отменён
            if p <= self.nx_lvl {
                return Some(ExitKind::NoTouch);
            }
            // TK-649 (`tu`): уровень не тронут за T минут от входа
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
        // TK-834 (`xc` & 1): сделка стороны выхода возврат не запускает и выдержку `rs` не начинает и не сбрасывает
        if self.rt_d > 0 && !(self.xc & 1 != 0 && !self.opp) {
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
