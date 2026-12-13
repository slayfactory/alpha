//! Phase 2: running a position over the trade tape (`Cursor`, `sim_stream`, `sim_fill`, `sim_tail`, `simulate_tick`).

use super::entry::first_take;
use super::plan::{level_ctx, lvl_dist, pre_touch, LevelCtx, TLeg, TickOut, Units};
use super::pos::Pos;
use super::sigs::TSig;
use super::src::{Tick, TradeSrc};
use super::stuck;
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

    /// TK-1038: the place `(day, idx)` of the trade `next_tick` returned last (call it right after a successful `next_tick`).
    pub(super) fn last_pos(&self) -> (usize, usize) {
        (self.day, self.idx - 1)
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
    if ex.fp_pct == 0 {
        return sim_fill_mem1(
            src,
            coin,
            entry_ms,
            p0,
            side,
            natr_e8,
            ex,
            lc,
            notional,
            entry_slip_bps,
            stop_px,
        );
    }
    // TK-929 (`fpl`, `fzm`): this lot gets no far split (not lot 2 under `fpl = 2`; the alt market did not fall over the 24 h before the entry under `fzm`) — the base lot
    if (ex.fpl == 2 && !lc.lot2)
        || (ex.fzm_pm < 0
            && !matches!(super::alt::alt24_before(entry_ms), Some(v) if v <= ex.fzm_pm))
    {
        return sim_fill_mem1(
            src,
            coin,
            entry_ms,
            p0,
            side,
            natr_e8,
            &no_far(ex),
            lc,
            notional,
            entry_slip_bps,
            stop_px,
        );
    }
    // TK-865 (`fp`): the lot is two lots of one entry — the main part (the ladder with the earlier absolute take sizes) and the far part (its own exit); one `TickOut` of the whole lot
    let (main_ex, far_ex) = far_split(ex);
    let n_far = notional * ex.fp_pct / 100;
    let m = sim_fill_mem1(
        src,
        coin,
        entry_ms,
        p0,
        side,
        natr_e8,
        &main_ex,
        lc,
        notional - n_far,
        entry_slip_bps,
        stop_px,
    );
    // the return threshold of the far part (as of the lot) is the level after the first take of the lot; with its own depth (`fzf > 0`) — always its own depth
    let lc_far = if ex.fzf_pm == 0 {
        LevelCtx {
            tk_ext: match (lc.tk_ext, first_take(Some(&m))) {
                (Some(a), Some(b)) => Some(a.min(b)),
                (a, b) => a.or(b),
            },
            ..lc
        }
    } else {
        LevelCtx { tk_ext: None, ..lc }
    };
    let f = sim_fill_mem1(
        src,
        coin,
        entry_ms,
        p0,
        side,
        natr_e8,
        &far_ex,
        lc_far,
        n_far,
        entry_slip_bps,
        stop_px,
    );
    merge_far(m, f)
}

/// TK-929: the lot's config without the far part — the base lot (all far keys off), byte-equal to the config parsed without them.
fn no_far(ex: &ExitCfg) -> ExitCfg {
    let mut b = ex.clone();
    b.fp_pct = 0;
    b.fz_m = 0;
    b.fza_m = 0;
    b.fzr_m = 0;
    b.fzf_pm = 0;
    b.fzt_min = 0;
    b.fzs_pm = 0;
    b.fpl = 0;
    b.fzb_m = 0;
    b.fzbl_m = 0;
    b.fzy_pm = 0;
    b.fzm_pm = 0;
    b.q_den = 100;
    b
}

/// TK-865 (`fp`): the exit configs of the main and the far part of a lot. Main — the lot's config with the far keys off and `q` scaled so that the absolute take sizes stay equal
/// (`q·100/(100 − fp)`, validated to be whole and ≤ 100). Far — one take at `fz` NATR (two equal steps at one price; no take — the price is unreachable), the trail / return / time of the far keys
/// (0 — as the lot, `fza = −1` — no trail, `fzf = −1` — no return exit).
fn far_split(ex: &ExitCfg) -> (ExitCfg, ExitCfg) {
    let mut main = ex.clone();
    main.fp_pct = 0;
    main.fz_m = 0;
    main.fza_m = 0;
    main.fzr_m = 0;
    main.fzf_pm = 0;
    main.fzt_min = 0;
    main.fzs_pm = 0;
    main.fpl = 0;
    main.fzb_m = 0;
    main.fzbl_m = 0;
    main.fzy_pm = 0;
    main.fzm_pm = 0;
    // TK-918: `q / (100 − fp)` of the main part = `q` % of the lot (exact for any `fp ≤ 100 − q`; for TK-865's whole `q·100/(100 − fp)` the same integer lots)
    main.q_den = 100 - ex.fp_pct;
    let mut far = main.clone();
    far.q_den = 100;
    let z = if ex.fz_m > 0 { ex.fz_m } else { 1_000_000_000 };
    far.n_tp = 2;
    far.t_low_m = z;
    far.t_high_m = z;
    far.q_pct = 100;
    far.tp_gamma_m = 1000;
    far.tp_kappa_m = 0;
    if ex.fza_m < 0 {
        far.tr = false;
    } else if ex.fza_m > 0 {
        far.a_m = ex.fza_m;
    }
    if ex.fzr_m > 0 {
        far.r_m = ex.fzr_m;
    }
    if ex.fzf_pm < 0 {
        far.rt_f_pm = 0;
    } else if ex.fzf_pm > 0 {
        far.rt_f_pm = ex.fzf_pm;
    }
    far.fzt_min = ex.fzt_min;
    // TK-929 (`fzb`, `fzbl`, `fzy`): the far part's breakeven after X NATR and its exit on an alt bounce
    far.fzb_m = ex.fzb_m;
    far.fzbl_m = ex.fzbl_m;
    far.fzy_pm = ex.fzy_pm;
    // TK-918 (`fzs`): the far part's own hard stop (the lot's other stops still tighten it)
    if ex.fzs_pm > 0 {
        far.s_pm = ex.fzs_pm;
    }
    (main, far)
}

/// TK-865 (`fp`): the two parts of a lot (one entry) as one lot — the take legs of both in time order, then the exit legs; the exit — the later one; the kind — «stop» if any part was stopped,
/// else the kind of the later exit (as for lots of a position); the days' marks — the longer series (the same coin tape).
fn merge_far(m: TickOut, f: TickOut) -> TickOut {
    let (mt, mx) = m.legs.split_at(m.takes as usize);
    let (ft, fx) = f.legs.split_at(f.takes as usize);
    let mut legs: Vec<TLeg> = mt.iter().chain(ft).cloned().collect();
    legs.sort_by_key(|l| l.ms);
    let mut exits: Vec<TLeg> = mx.iter().chain(fx).cloned().collect();
    exits.sort_by_key(|l| l.ms);
    legs.extend(exits);
    let kind = if m.kind == ExitKind::HardStop || f.kind == ExitKind::HardStop {
        ExitKind::HardStop
    } else if f.exit_ms > m.exit_ms {
        f.kind
    } else {
        m.kind
    };
    let marks = if f.marks.len() > m.marks.len() {
        f.marks
    } else {
        m.marks
    };
    let mut ord = m.ord;
    ord.extend(f.ord);
    TickOut {
        entry_ms: m.entry_ms,
        entry_px: m.entry_px,
        legs,
        exit_ms: m.exit_ms.max(f.exit_ms),
        kind,
        takes: m.takes + f.takes,
        marks,
        tl: m.tl.or(f.tl),
        floor: [m.floor[0] || f.floor[0], m.floor[1] || f.floor[1]],
        ord,
        rtm: m.rtm.max(f.rtm),
        xbe: m.xbe.max(f.xbe),
    }
}

/// The lot's move over the tape with the memory (one part of a lot): see `sim_fill_mem`.
#[allow(clippy::too_many_arguments)]
fn sim_fill_mem1(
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
        // TK-999 (`sk`): the stuck-position rule is armed from the tape before the move is run, inside the memoised computation (the memo key stays the arguments by value: the tape is immutable)
        let lc = stuck::arm(src, coin, side, ex, lc, (entry_ms, p0, entry_slip_bps));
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
    // TK-870 (`rm`): the standing maker return order — (price in the frame, live from, filled by a trade not below, given up by a trade not above, the last trade before it is live);
    // `rtm_res` — its fate (`TickOut::rtm`)
    let mut rtm: Option<(i64, i64, i64, i64, i64)> = None;
    let mut rtm_res = 0u8;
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
        if let Some((px_o, live, fill_at, give, arrival)) = rtm {
            if ms < live {
                // an order in flight (exit latency): trades only fill takes
                pos.fill_takes(ms, p);
                rtm = Some((px_o, live, fill_at, give, p));
                continue;
            }
            if !pos.lim && arrival > px_o {
                // by the arrival of the order the price is already strictly through it: the order is marketable — the market exit as without `rm` (taker, slippage), as the limit trail `tl = 2`
                rtm = None;
                rtm_res = 5;
                if pos.ord_on {
                    pos.ord_rt_cancel(ms, "marketable");
                }
                if fills_x {
                    exit = Some((ms, p, ExitKind::Return));
                    break;
                }
                pending = Some((ms, ExitKind::Return));
                continue;
            }
            if !pos.lim {
                // on arrival the order takes the position's reduce-only capacity: the remaining takes are cancelled (as the limit trail `tl`)
                if pos.ord_on {
                    pos.ord_cancel_takes(ms);
                }
                pos.lim = true;
            }
            // filled by a trade strictly through the price (by `rm` ticks): at the order's price, maker
            if p >= fill_at {
                exit = Some((ms, px_o, ExitKind::Return));
                maker_exit = true;
                rtm_res = 1;
                break;
            }
            // the price went `rx` beyond the threshold without a fill: the order is cancelled, the exit is the market one (as without `rm`)
            let kind = if p <= give {
                rtm_res = 2;
                Some(ExitKind::Return)
            } else {
                match pos.on_trade(ms, p) {
                    // the return rule keeps firing while the order stands
                    Some(ExitKind::Return) | None => None,
                    Some(k) => {
                        rtm_res = 3;
                        Some(k)
                    }
                }
            };
            if let Some(kind) = kind {
                rtm = None;
                if pos.ord_on {
                    pos.ord_rt_cancel(
                        ms,
                        if rtm_res == 2 {
                            "given up"
                        } else {
                            "other exit"
                        },
                    );
                }
                if ex.lat_exit_ms > 0 || !fills_x {
                    pending = Some((ms + ex.lat_exit_ms, kind));
                    continue;
                }
                exit = Some((ms, p, kind));
                break;
            }
            continue;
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
            // TK-870 (`rm`): the return rule triggered — a reduce-only limit at the return threshold instead of the market exit; no order if the price is already `rx` beyond it
            if ex.rm > 0 && kind == ExitKind::Return && pos.rm_tk > 0 {
                let tick = pos.rm_tk / i64::from(ex.rm);
                let thr = pos.rt_thr();
                let give = thr - lvl_dist(pos.lp, ex.rx_pm);
                if tick > 0 && p > give {
                    // the limit price — the threshold rounded to the tick grid towards the safe side (a frame sell: up)
                    let px_o = -(-thr).div_euclid(tick) * tick;
                    rtm = Some((px_o, ms + ex.lat_exit_ms, px_o + pos.rm_tk, give, p));
                    rtm_res = 4;
                    if pos.ord_on {
                        pos.ord_rt_place(ms, ms + ex.lat_exit_ms, px_o);
                    }
                    continue;
                }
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
        rtm: rtm_res,
        xbe: pos.xbe_st,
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
    // TK-999 (`sk`): the plain taker entry of lot 1 (no tape entry `ew`) — the rule is armed from the tape up to the fill
    let lc = stuck::arm(src, &sym.name, side, ex, lc, (entry_ms, p0, ex.slip_bps));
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
