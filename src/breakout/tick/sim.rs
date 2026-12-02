//! Phase 2: running a position over the trade tape (`Cursor`, `sim_stream`, `sim_fill`, `sim_tail`, `simulate_tick`).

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

/// Cursor over the coin's trades from the place `(day, idx)`; a day without a file is skipped.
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

    /// (time from 01.09 in ms, price, `is_buyer_maker`).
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

/// Entry and exits over the trade stream `next` (after the signal at the moment `sig_ms`): §13.2 п. 2–3.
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

/// TK-677: the lot's hard-stop price (frame) at entry by `p0` with slippage `entry_slip_bps` — the one with which `sim_fill` starts
/// (the «tightest» of `s`, `ls`, `sl`, `cw`, `vf`); for the position's common stop (`s2`).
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

/// Lot at entry (TK-806, audit TK-762 D2): level context `lc` (§13.19: stop and exits from the level), lot size `notional` (micro-USD),
/// entry slippage `entry_slip_bps` (`None` — `ex.slip_bps`; §13.28: a limit entry — 0), the hard-stop price `stop_px` (frame; TK-677 `s2` — the stop of
/// lot 1; `None` — from its own entry price). `FillOpts::default()` — a lot for the whole stake without a level.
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

/// §13.16: the entry is filled at the moment `entry_ms` at price `p0` (frame); exits — by trades with time strictly after `entry_ms`; the lot — `o`.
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

/// TK-706: the lot's move over the tape of coin `coin` (trades strictly after `entry_ms`) with the run's outcome memory: the move is a pure function of the arguments and the tape, so an equal
/// key (`MoveKey`: all arguments by value + the coin) takes a ready outcome; without memory (`move_memo` = `None`) — the earlier computation over a fresh cursor. The start place
/// of reading is **derived from `entry_ms`** (the entry day, the first trade with time > `entry_ms` — binary search), not taken from outside: the key determines the move entirely
/// (condition C1 of the critic). The move of lot 2 — the same call with `m2` / `q0` / `lot2_n` / `stop2`.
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
    // TK-787 (`rp`): a touch within the latency — by the tape from the signal to `entry_ms`; the result enters the memory key via `lc.pre`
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

/// Position after the entry: entry price `p0` (frame) ± entry slippage (`o.entry_slip_bps`, §13.28: 0 for a limit entry; exit slippage —
/// `ex.slip_bps`), takes, stop, trail over the stream `next` (trades after the entry).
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
    // v22 (`tl`): the standing trail order — (price in the frame, the moment from which it lives, the price of the last trade before its arrival); `tl_info` — (trigger ms,
    // real price) for the output
    let mut lim: Option<(i64, i64, i64)> = None;
    let mut tl_info: Option<(i64, i64)> = None;
    let mut maker_exit = false;
    // TK-800 (`xs`): a market exit is filled only by a trade of the exit side — for a short a buyer-aggressor (`bm = false`, ask), for a long a seller (`bm = true`);
    // a triggered exit waits for such a trade no earlier than the arrival of the order (`pending`). `xs = 0` — any trade (before TK-800).
    let x_bm = s > 0;
    // TK-834 (`xp`): the last trade of the exit side and the last of the opposite one — (ms, price in the frame), two `i64` per position, `i64::MIN` — no trade yet; updated on every
    // trade after the entry (when `xp > 0`), no memory and no search
    let (mut last_x, mut last_o) = ((i64::MIN, 0_i64), (i64::MIN, 0_i64));
    while let Some((ms, px, bm)) = next() {
        let fills_x = !ex.x_side || bm == x_bm;
        // TK-834 (`xp` > 0): the exit order arrived (`due`), this trade is the first strictly after the arrival: a market exit at the price known by the arrival, at the moment of arrival. The check runs before
        // this trade is accounted, so the trackers hold only trades with time ≤ arrival (including those before the trigger). No trade of the exit side since the entry — the earlier rule (`xp = 0`).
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
                // an order in flight (exit latency): like the latency window of a market exit — trades only fill takes
                pos.fill_takes(ms, p);
                lim = Some((lpx, live, p));
                continue;
            }
            // `tl = 2`: by the arrival of the order the price is already strictly beyond it — the order is marketable and is filled as the v21 market exit (taker by the trade, with slippage)
            if ex.tl == 2 && arrival > lpx {
                if fills_x {
                    exit = Some((ms, p, ExitKind::Trail));
                    break;
                }
                // TK-800 (`xs`): a marketable order — a market exit by the first trade of the exit side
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
            // TK-834: at `xp > 0` a trade at the moment of arrival does not take the takes — the exit order arrives earlier (conservative); before the arrival the takes are filled as before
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
            // TK-669: «all taken» — the limit orders are already filled, there is no exit (and no latency of it)
            if (ex.lat_exit_ms > 0 || !fills_x || ex.xp > 0) && kind != ExitKind::Takes {
                pending = Some((ms + ex.lat_exit_ms, kind));
                continue;
            }
            exit = Some((ms, p, kind));
            break;
        }
    }
    let (xm, xp, kind) = exit.unwrap_or((last.0, last.1, ExitKind::Forced));
    // the limit exit of the trail — at the order's price, maker, no slippage; the other exits — taker with slippage
    let px_frame = if maker_exit {
        xp
    } else {
        xp - frac(xp.abs(), ex.slip_bps, 10_000)
    };
    if pos.ord_on {
        // TK-743: the trigger of an exit — the moment the trade goes into latency (`pending`), for a limit trail — the moment the order is placed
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
    // TK-787 (`rp`): a touch within the latency — trades after the signal one up to and including the fill (the same ones the entry reads)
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
