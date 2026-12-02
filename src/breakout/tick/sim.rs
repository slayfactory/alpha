//! Фаза 2: прогон позиции по ленте сделок (`Cursor`, `sim_stream`, `sim_fill`, `sim_tail`, `simulate_tick`).

use super::plan::{level_ctx, lvl_dist, pre_touch, LevelCtx, TLeg, TickOut, Units};
use super::pos::Pos;
use super::sigs::TSig;
use super::src::{Tick, TradeSrc};
use super::DAY_MS;
use crate::breakout::data::{Sym, DAYS_TOTAL};
use crate::breakout::memo::MoveKey;
use crate::breakout::orders::{OrdEv, EV_PLACE, OID_TRL, TY_LIMIT};
use crate::breakout::params::ExitCfg;
use crate::breakout::trade::{frac, ExitKind, NOTIONAL_U};
use crate::breakout::Side;
use std::sync::Arc;

/// Курсор по сделкам монеты от места `(day, idx)`; сутки без файла пропускаются.
pub struct Cursor<'a> {
    src: &'a dyn TradeSrc,
    name: &'a str,
    day: usize,
    idx: usize,
    cur: Option<Arc<Vec<Tick>>>,
}

impl<'a> Cursor<'a> {
    pub fn new(src: &'a dyn TradeSrc, name: &'a str, day: usize, idx: usize) -> Cursor<'a> {
        Cursor {
            src,
            name,
            day,
            idx,
            cur: None,
        }
    }

    /// (время от 01.09 в мс, цена, `is_buyer_maker`).
    pub fn next_tick(&mut self) -> Option<(i64, i64, bool)> {
        loop {
            if self.day >= DAYS_TOTAL {
                return None;
            }
            if self.cur.is_none() {
                self.cur = Some(
                    self.src
                        .day(self.name, self.day)
                        .unwrap_or_else(|| Arc::new(Vec::new())),
                );
            }
            if let Some(v) = &self.cur {
                if let Some(tk) = v.get(self.idx) {
                    self.idx += 1;
                    return Some((
                        self.day as i64 * DAY_MS + i64::from(tk.off()),
                        tk.px,
                        tk.bm(),
                    ));
                }
            }
            self.cur = None;
            self.day += 1;
            self.idx = 0;
        }
    }
}

/// Вход и выходы по потоку сделок `next` (после сигнала в момент `sig_ms`): §13.2 п. 2–3.
pub fn sim_stream(
    next: &mut dyn FnMut() -> Option<(i64, i64, bool)>,
    sig_ms: i64,
    side: Side,
    natr_e8: impl Into<Units>,
    ex: &ExitCfg,
) -> Option<TickOut> {
    let natr_e8 = natr_e8.into();
    let s = side.s();
    let taker_bm = side == Side::Short;
    let (entry_ms, p0) = loop {
        let (ms, px, bm) = next()?;
        if ms >= sig_ms + ex.lat_ms && bm == taker_bm {
            break (ms, s * px);
        }
    };
    Some(sim_tail(
        next,
        entry_ms,
        p0,
        side,
        natr_e8,
        ex,
        FillOpts::default(),
    ))
}

/// TK-677: цена жёсткого стопа лота (рама) на входе по `p0` с проскальзыванием `entry_slip_bps` — та, с которой стартует `sim_fill`
/// («самый плотный» из `s`, `ls`, `sl`, `cw`, `vf`); для общего стопа позиции (`s2`).
pub fn entry_stop_px(
    p0: i64,
    side: Side,
    natr_e8: impl Into<Units>,
    ex: &ExitCfg,
    lc: Option<LevelCtx>,
    entry_slip_bps: i64,
) -> i64 {
    let e = p0 + frac(p0.abs(), entry_slip_bps, 10_000);
    Pos::new(side.s(), e, p0, 0, natr_e8.into(), ex, lc, NOTIONAL_U, None).stop_base
}

/// Лот на входе (TK-806, аудит TK-762 D2): контекст уровня `lc` (§13.19: стоп и выходы от уровня), размер лота `notional` (мкУЕ),
/// проскальзывание входа `entry_slip_bps` (`None` — `ex.slip_bps`; §13.28: лимитный вход — 0), цена жёсткого стопа `stop_px` (рама; TK-677 `s2` — стоп
/// лота 1; `None` — от своей цены входа). `FillOpts::default()` — лот на всю ставку без уровня.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FillOpts {
    pub lc: Option<LevelCtx>,
    pub notional: i64,
    pub entry_slip_bps: Option<i64>,
    pub stop_px: Option<i64>,
}

impl Default for FillOpts {
    fn default() -> FillOpts {
        FillOpts {
            lc: None,
            notional: NOTIONAL_U,
            entry_slip_bps: None,
            stop_px: None,
        }
    }
}

/// §13.16: вход заполнен в момент `entry_ms` по цене `p0` (рама); выходы — по сделкам со временем строго после `entry_ms`; лот — `o`.
pub fn sim_fill(
    next: &mut dyn FnMut() -> Option<(i64, i64, bool)>,
    entry_ms: i64,
    p0: i64,
    side: Side,
    natr_e8: impl Into<Units>,
    ex: &ExitCfg,
    o: FillOpts,
) -> TickOut {
    let natr_e8 = natr_e8.into();
    let mut after = || -> Option<(i64, i64, bool)> {
        loop {
            let t = next()?;
            if t.0 > entry_ms {
                return Some(t);
            }
        }
    };
    sim_tail(&mut after, entry_ms, p0, side, natr_e8, ex, o)
}

/// TK-706: ход лота по ленте монеты `coin` (сделки строго после `entry_ms`) с памятью исходов запуска: ход — чистая функция аргументов и ленты, поэтому равный
/// ключ (`MoveKey`: все аргументы по значению + монета) берёт готовый исход; без памяти (`move_memo` = `None`) — прежний счёт по свежему курсору. Место старта
/// чтения **выводится из `entry_ms`** (сутки входа, первая сделка со временем > `entry_ms` — двоичный поиск), а не берётся извне: ключ определяет ход целиком
/// (условие C1 критика). Ход лота 2 — тот же вызов с `m2` / `q0` / `lot2_n` / `stop2`.
#[allow(clippy::too_many_arguments)]
pub(in crate::breakout) fn sim_fill_mem(
    src: &dyn TradeSrc,
    coin: &str,
    entry_ms: i64,
    p0: i64,
    side: Side,
    natr_e8: Units,
    ex: &ExitCfg,
    lc: LevelCtx,
    notional: i64,
    entry_slip_bps: i64,
    stop_px: Option<i64>,
) -> TickOut {
    // TK-787 (`rp`): касание внутри задержки — по ленте от сигнала до `entry_ms`; результат входит в ключ памяти через `lc.pre`
    let lc = match lc.rp_from {
        Some(from) if ex.rt_p => LevelCtx {
            pre: pre_touch(src, coin, side.s(), from, entry_ms, (lc.lp, ex.tx_x_pm)),
            ..lc
        },
        _ => lc,
    };
    let mut compute = || {
        let day = (entry_ms.max(0) / DAY_MS) as usize;
        let base = day as i64 * DAY_MS;
        let idx = src.day(coin, day).map_or(0, |v| {
            v.partition_point(|x| base + i64::from(x.off()) <= entry_ms)
        });
        let mut cur = Cursor::new(src, coin, day, idx);
        sim_fill(
            &mut || cur.next_tick(),
            entry_ms,
            p0,
            side,
            natr_e8,
            ex,
            FillOpts {
                lc: Some(lc),
                notional,
                entry_slip_bps: Some(entry_slip_bps),
                stop_px,
            },
        )
    };
    let Some(memo) = src.move_memo() else {
        return compute();
    };
    let key = MoveKey {
        coin: coin.into(),
        entry_ms,
        p0,
        side,
        u: natr_e8,
        ex: ex.clone(),
        lc: Some(lc),
        notional,
        entry_slip_bps,
        stop_px,
    };
    memo.get_or_compute(key, &mut compute)
}

/// Позиция после входа: цена входа `p0` (рама) ± проскальзывание входа (`o.entry_slip_bps`, §13.28: у лимитного входа 0; проскальзывание выходов —
/// `ex.slip_bps`), тейки, стоп, трейл по потоку `next` (сделки после входа).
fn sim_tail(
    next: &mut dyn FnMut() -> Option<(i64, i64, bool)>,
    entry_ms: i64,
    p0: i64,
    side: Side,
    natr_e8: Units,
    ex: &ExitCfg,
    o: FillOpts,
) -> TickOut {
    let FillOpts {
        lc,
        notional,
        entry_slip_bps,
        stop_px,
    } = o;
    let entry_slip_bps = entry_slip_bps.unwrap_or(ex.slip_bps);
    let s = side.s();
    let e = p0 + frac(p0.abs(), entry_slip_bps, 10_000);
    let mut pos = Pos::new(s, e, p0, entry_ms, natr_e8, ex, lc, notional, stop_px);
    let mut cur_day = (entry_ms / DAY_MS) as usize;
    let mut marks: Vec<(usize, i64)> = Vec::new();
    let mut last = (entry_ms, p0);
    let mut exit: Option<(i64, i64, ExitKind)> = None;
    let mut pending: Option<(i64, ExitKind)> = None;
    // v22 (`tl`): стоящий приказ трейла — (цена в рамe, момент, с которого он живёт, цена последней сделки до его прихода); `tl_info` — (мс срабатывания,
    // настоящая цена) для вывода
    let mut lim: Option<(i64, i64, i64)> = None;
    let mut tl_info: Option<(i64, i64)> = None;
    let mut maker_exit = false;
    // TK-800 (`xs`): рыночный выход исполняет только сделка стороны выхода — у шорта покупатель-агрессор (`bm = false`, аск), у лонга продавец (`bm = true`);
    // сработавший выход ждёт такую сделку не раньше прихода заявки (`pending`). `xs = 0` — любая сделка (до TK-800).
    let x_bm = s > 0;
    // TK-834 (`xp`): последняя сделка стороны выхода и последняя противоположной — (мс, цена в раме), два `i64` на позицию, `i64::MIN` — сделки ещё не было; обновляются на каждой
    // сделке после входа (при `xp > 0`), памяти и поиска нет
    let (mut last_x, mut last_o) = ((i64::MIN, 0_i64), (i64::MIN, 0_i64));
    while let Some((ms, px, bm)) = next() {
        let fills_x = !ex.x_side || bm == x_bm;
        // TK-834 (`xp` > 0): заявка выхода пришла (`due`), эта сделка — первая строго после прихода: рыночный выход по цене, известной к приходу, в момент прихода. Проверка идёт до
        // учёта этой сделки, поэтому в трекерах только сделки со временем ≤ приход (в том числе до срабатывания). Нет сделки стороны выхода с входа — прежнее правило (`xp = 0`).
        let arr = ex.xp > 0 && lim.is_none() && last_x.0 != i64::MIN;
        if arr {
            if let Some((due, kind)) = pending {
                if ms > due {
                    let at = if ex.xp == 2 && last_o.0 != i64::MIN {
                        last_x.1.min(last_o.1)
                    } else {
                        last_x.1
                    };
                    exit = Some((due, at, kind));
                    break;
                }
            }
        }
        let d = (ms / DAY_MS) as usize;
        while cur_day < d {
            marks.push((cur_day, s * last.1));
            cur_day += 1;
        }
        let p = s * px;
        last = (ms, p);
        pos.opp = bm != x_bm;
        if ex.xp > 0 {
            if pos.opp {
                last_o = (ms, p);
            } else {
                last_x = (ms, p);
            }
        }
        if let Some((lpx, live, arrival)) = lim {
            if ms < live {
                // приказ в пути (задержка выхода): как окно задержки рыночного выхода — сделки только исполняют тейки
                pos.fill_takes(ms, p);
                lim = Some((lpx, live, p));
                continue;
            }
            // `tl = 2`: к приходу приказа цена уже строго за ним — приказ маркетабелен и исполняется как рыночный выход v21 (тейкер по сделке, с проскальзыванием)
            if ex.tl == 2 && arrival > lpx {
                if fills_x {
                    exit = Some((ms, p, ExitKind::Trail));
                    break;
                }
                // TK-800 (`xs`): маркетабельный приказ — рыночный выход первой сделкой стороны выхода
                pending = Some((ms, ExitKind::Trail));
                lim = None;
                continue;
            }
            lim = Some((lpx, live, i64::MIN));
            if pos.ord_on && !pos.lim {
                pos.ord_cancel_takes(ms);
            }
            pos.lim = true;
            if let Some((due, kind)) = pending {
                if ms >= due && fills_x {
                    exit = Some((ms, p, kind));
                    break;
                }
            }
            if p >= lpx {
                exit = Some((ms, lpx, ExitKind::Trail));
                maker_exit = true;
                break;
            }
            if pending.is_none() {
                if let Some(kind) = pos.on_trade(ms, p) {
                    if ex.lat_exit_ms > 0 || !fills_x {
                        pending = Some((ms + ex.lat_exit_ms, kind));
                    } else {
                        exit = Some((ms, p, kind));
                        break;
                    }
                }
            }
            continue;
        }
        if let Some((due, kind)) = pending {
            if !arr && ms >= due && fills_x {
                exit = Some((ms, p, kind));
                break;
            }
            // TK-834: при `xp > 0` сделка в момент прихода тейки не берёт — заявка выхода приходит раньше (консервативно); до прихода тейки исполняются как раньше
            if !arr || ms < due {
                pos.fill_takes(ms, p);
            }
            continue;
        }
        if let Some(kind) = pos.on_trade(ms, p) {
            if ex.tl > 0 && kind == ExitKind::Trail {
                lim = Some((pos.trail, ms + ex.lat_exit_ms, p));
                tl_info = Some((ms, s * pos.trail));
                if pos.ord_on {
                    let mut e = OrdEv::new(
                        ms,
                        EV_PLACE,
                        OID_TRL,
                        TY_LIMIT,
                        s * pos.trail,
                        pos.rem,
                        "trail",
                    );
                    e.aux = ms + ex.lat_exit_ms;
                    pos.ord.push(e);
                }
                continue;
            }
            // TK-669: «всё взято» — лимитки уже исполнены, выхода (и его задержки) нет
            if (ex.lat_exit_ms > 0 || !fills_x || ex.xp > 0) && kind != ExitKind::Takes {
                pending = Some((ms + ex.lat_exit_ms, kind));
                continue;
            }
            exit = Some((ms, p, kind));
            break;
        }
    }
    let (xm, xp, kind) = exit.unwrap_or((last.0, last.1, ExitKind::Forced));
    // лимитный выход трейла — по цене приказа, мейкер, без проскальзывания; остальные выходы — тейкер с проскальзыванием
    let px_frame = if maker_exit {
        xp
    } else {
        xp - frac(xp.abs(), ex.slip_bps, 10_000)
    };
    if pos.ord_on {
        // TK-743: срабатывание выхода — момент ухода сделки в задержку (`pending`), для трейла-лимитки — момент постановки приказа
        let trl = tl_info.is_some() && kind == ExitKind::Trail;
        let trig = match (pending, tl_info) {
            (Some((due, _)), _) => due - ex.lat_exit_ms,
            (None, Some((m, _))) if trl => m,
            _ => xm,
        };
        let px = s * px_frame;
        pos.ord_close(xm, px, kind, trig, maker_exit, trl);
    }
    let ord = std::mem::take(&mut pos.ord);
    let mut legs = pos.legs;
    if kind != ExitKind::Takes {
        legs.push(TLeg {
            ms: xm,
            px: s * px_frame,
            u: pos.rem,
            maker: maker_exit,
        });
    }
    TickOut {
        entry_ms,
        entry_px: s * e,
        legs,
        exit_ms: xm,
        kind,
        takes: pos.next_tp as u32,
        marks,
        tl: tl_info,
        floor: pos.floor,
        ord,
    }
}

pub fn simulate_tick(
    src: &dyn TradeSrc,
    sym: &Sym,
    side: Side,
    sig: &TSig,
    natr_e8: impl Into<Units>,
    ex: &ExitCfg,
) -> Option<TickOut> {
    let natr_e8 = natr_e8.into();
    let mut cur = Cursor::new(src, &sym.name, usize::from(sig.day), sig.idx as usize + 1);
    let taker_bm = side == Side::Short;
    let mut next = || cur.next_tick();
    // TK-787 (`rp`): касание внутри задержки — сделки после сигнальной до заполнения включительно (те же, что читает вход)
    let beyond = sig.lp + lvl_dist(sig.lp, ex.tx_x_pm);
    let (mut pre_first, mut pre_broke) = (None::<i64>, false);
    let (entry_ms, p0) = loop {
        let (ms, px, bm) = next()?;
        if ex.rt_p && side.s() * px >= sig.lp {
            pre_first.get_or_insert(ms);
            pre_broke |= side.s() * px >= beyond;
        }
        if ms >= sig.ms + ex.lat_ms && bm == taker_bm {
            break (ms, side.s() * px);
        }
    };
    let mut lc = level_ctx(sym, side, sig, ex);
    lc.pre = pre_first.map(|m| (m, pre_broke));
    Some(sim_tail(
        &mut next,
        entry_ms,
        p0,
        side,
        natr_e8,
        ex,
        FillOpts {
            lc: Some(lc),
            ..FillOpts::default()
        },
    ))
}
