//! Taker entry decisions: `entry_decision`, `entry_at*`, second lot (`lot2_decision`), `ek` (TK-660), `xb`, `e1`, old entry.

use super::maker::minute_end;
use super::plan::TickOut;
use super::sigs::TSig;
use super::sim::Cursor;
use super::src::{Tick, TradeSrc};
use super::stops::NONE_MS;
use super::{mul_div, DAY_MS};
use crate::breakout::data::{Sym, SCALE};
use crate::breakout::params::ExitCfg;
use crate::breakout::trade::frac;
use crate::breakout::Side;

/// TK-800 (`rd`, D1): lot fill — (entry time, entry price in the frame, size, price of the common stop `s2`).
pub(super) type LotFill = (i64, i64, i64, Option<i64>);

/// TK-800 (`rd`, D1): time of the first executed take of the lot (`None` — no lot or no takes).
pub(super) fn first_take(t: Option<&TickOut>) -> Option<i64> {
    t.filter(|t| t.takes > 0)
        .and_then(|t| t.legs.first())
        .map(|l| l.ms)
}

/// Reason for the entry refusal by the tape (§13.16).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryRej {
    /// The proxy price is already beyond the level by more than X bps.
    Beyond,
    /// No trade of the entry side with time ≤ `сигнал + lat` not older than W ms.
    Stale,
    /// §13.28 (`mk`): the maker order was not filled by the end of the minute.
    Unfilled,
    /// §13.28 (`mk = 1`): before the fill a trade reached the level — the order is cancelled.
    Touched,
    /// §13.28 (`mk`): the price tick of the coin is not defined anywhere (no window of ≥ 100 trades).
    NoTick,
    /// TK-660 (`ek`): the threshold E(k) is at the level or beyond it already at setting — the order is not placed.
    NoRoom,
    /// TK-800 (`ez`): the entry proxy price is farther than the upper edge of the signal zone — the zone rule does not take the entry.
    Zone,
}

/// Entry decision for a signal (§13.16).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryDec {
    /// `ew = 0`: old entry — the next trade of the side (§13.2 п. 2).
    Next,
    /// Entry at moment `ms` at price `p0` (frame).
    Fill {
        ms: i64,
        p0: i64,
    },
    Reject(EntryRej),
}

/// The last trade of the entry side (long — buyer-taker, `bm = false`; short — `bm = true`) with time ≤ `t_abs` (ms from
/// 01.09) not older than `cap_ms`: (price ×1e8, age in ms). `ticks` — day `day`; when the day is exhausted within the age — the previous ones.
pub fn tape_last_side(
    src: &dyn TradeSrc,
    name: &str,
    day: usize,
    ticks: &[Tick],
    t_abs: i64,
    taker_bm: bool,
    cap_ms: i64,
) -> Option<(i64, i64)> {
    let t_off = t_abs - day as i64 * DAY_MS;
    let hi = ticks.partition_point(|x| i64::from(x.off()) <= t_off);
    for tk in ticks[..hi].iter().rev() {
        let age = t_off - i64::from(tk.off());
        if age > cap_ms {
            return None;
        }
        if tk.bm() == taker_bm {
            return Some((tk.px, age));
        }
    }
    let v = src.day(name, day.checked_sub(1)?)?;
    for tk in v.iter().rev() {
        let age = t_off + DAY_MS - i64::from(tk.off());
        if age > cap_ms {
            return None;
        }
        if tk.bm() == taker_bm {
            return Some((tk.px, age));
        }
    }
    None
}

/// §13.16: entry by the tape «as at the signal moment + `lat`»: proxy price — the last trade of the side ≤ `T` not older than W; beyond the level
/// by more than X bps — refusal; TK-800 (`ez`) — check of the zone top (`zone_top`). Plain entry of lot 1 (`run_tick`, without `mk`/`ek`/`xb`).
pub fn entry_decision(
    src: &dyn TradeSrc,
    sym: &Sym,
    side: Side,
    sig: &TSig,
    ex: &ExitCfg,
) -> EntryDec {
    // TK-832 (`swb`, PS-1136): breakout signal `E` of the born level — the bot's market order arrives `lat` ms after the trigger trade, the price — the last trade of the side ≤ the arrival (`ew`), without the `Beyond` refusal
    if sig.sw.brk != 0 {
        return if ex.tape_entry() {
            entry_at_ex(
                src,
                sym,
                side,
                usize::from(sig.day),
                sig.ms + ex.lat_ms,
                sig.lp,
                ex,
                false,
            )
        } else {
            EntryDec::Next
        };
    }
    let dec = entry_anchor(src, sym, side, sig, ex);
    zone_top(src, sym, side, sig, ex, sig.ms + ex.lat_ms, dec)
}

/// §13.16 without the zone-top check: the anchor of `ek`/`xb` (moment and price of setting the order). TK-800: the `ek`/`xb` paths do not check the zone top
/// neither at the anchor nor at the real entry (`ez` does not apply to them, `config_tips.json`).
fn entry_anchor(src: &dyn TradeSrc, sym: &Sym, side: Side, sig: &TSig, ex: &ExitCfg) -> EntryDec {
    if !ex.tape_entry() {
        return EntryDec::Next;
    }
    let t = sig.ms + ex.lat_ms;
    entry_at(src, sym, side, usize::from(sig.day), t, sig.lp, ex)
}

/// TK-800 (`ez`, zone top): entry of lot 1 of a zone signal at price `p0` (frame) whose distance from the level `(lp − p0)/|lp|` (×1e8, as in `first_signal`) is greater than the zone width
/// of the signal `TSig::zone` (for a short: the proxy price above `L·(1 + e)`). `ez = 1` — refusal `Zone`; `ez = 2` — the proxy price is stale: entry at the first trade of the side of
/// entry with time ≥ `t` (arrival of the order; the bid/ask proxy at the moment of arrival — no time cap, as in `xs`; `ew` — only the age
/// of the proxy backwards, §13.16), if its price is in the zone and not beyond the level by more than X (`ex`); otherwise refusal `Zone` / `Beyond`.
/// A line signal and a signal without a zone width are not checked.
#[allow(clippy::too_many_arguments)]
pub fn zone_top(
    src: &dyn TradeSrc,
    sym: &Sym,
    side: Side,
    sig: &TSig,
    ex: &ExitCfg,
    t: i64,
    dec: EntryDec,
) -> EntryDec {
    let above = |p: i64| {
        sig.lx == 0
            && sig.zone > 0
            && mul_div(sig.lp - p, SCALE, sig.lp.abs()) > i128::from(sig.zone)
    };
    match dec {
        EntryDec::Fill { p0, .. } if ex.ez > 0 && above(p0) => {
            if ex.ez >= 2 {
                let day = (t / DAY_MS) as usize;
                let base = day as i64 * DAY_MS;
                let idx = src
                    .day(&sym.name, day)
                    .map_or(0, |v| v.partition_point(|x| base + i64::from(x.off()) < t));
                let mut cur = Cursor::new(src, &sym.name, day, idx);
                let taker_bm = side == Side::Short;
                while let Some((ms, px, bm)) = cur.next_tick() {
                    if bm != taker_bm {
                        continue;
                    }
                    let p = side.s() * px;
                    if above(p) {
                        break;
                    }
                    if i128::from(p - sig.lp) * 10_000
                        > i128::from(ex.ent_x_bp) * i128::from(sig.lp.abs())
                    {
                        return EntryDec::Reject(EntryRej::Beyond);
                    }
                    return EntryDec::Fill { ms, p0: p };
                }
            }
            EntryDec::Reject(EntryRej::Zone)
        }
        d => d,
    }
}

/// Entry by the tape at moment `t` (ms from 01.09; day of the file — `day`) at level price `lp` (frame): proxy price — the last trade
/// of the side ≤ `t` not older than W; beyond the level by more than X bps — refusal.
pub fn entry_at(
    src: &dyn TradeSrc,
    sym: &Sym,
    side: Side,
    day: usize,
    t: i64,
    lp: i64,
    ex: &ExitCfg,
) -> EntryDec {
    entry_at_ex(src, sym, side, day, t, lp, ex, true)
}

/// `entry_at` with a switchable check «beyond the level — refusal» (`check_beyond = false` — entry beyond the level, TK-669 `xb`).
#[allow(clippy::too_many_arguments)]
pub fn entry_at_ex(
    src: &dyn TradeSrc,
    sym: &Sym,
    side: Side,
    day: usize,
    t: i64,
    lp: i64,
    ex: &ExitCfg,
    check_beyond: bool,
) -> EntryDec {
    let Some(ticks) = src.day(&sym.name, day) else {
        return EntryDec::Reject(EntryRej::Stale);
    };
    let Some((px, _)) = tape_last_side(
        src,
        &sym.name,
        day,
        &ticks,
        t,
        side == Side::Short,
        ex.ent_w_ms,
    ) else {
        return EntryDec::Reject(EntryRej::Stale);
    };
    let p = side.s() * px;
    if check_beyond && i128::from(p - lp) * 10_000 > i128::from(ex.ent_x_bp) * i128::from(lp.abs())
    {
        return EntryDec::Reject(EntryRej::Beyond);
    }
    EntryDec::Fill { ms: t, p0: p }
}

/// Decision on the second lot (§13.19, `e2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lot2Dec {
    /// Lot 2 enters at `ms` at price `p0` (frame); `immediate` — the price of lot 1 is already within d, entry at the same moment at the same price.
    Fill { ms: i64, p0: i64, immediate: bool },
    /// Lot 1 is closed by the moment of entry / the price crossed the level earlier than it came within d.
    Cancel,
    /// The proxy price of lot 2 is beyond the level or there is no tape — refusal (as for lot 1).
    Reject,
}

/// Distance of the second entry `e2` from level `lp` in price units.
pub fn lot2_dist(lp: i64, e2_pm: i64) -> i64 {
    (i128::from(lp.abs()) * i128::from(e2_pm) / 100_000) as i64
}

/// Second lot (§13.19): market entry when the price has come closer to the level than `d` price units (`p ≥ L − d`; `e2` — `lot2_dist`, TK-677 `e2t` — `N·тик`) and has not
/// yet crossed it (`p < L`), while lot 1 is open. `lot1` — (entry time, price without slippage) of lot 1, `lot1_exit_ms` — the time of its exit.
/// The second and third elements — a mark for the order log (TK-743): the moment of the event and its cause — the entry condition fired (execution / refusal), the order cancelled
/// (lot 1 closed / the price reached the level before approaching within `d`). Limit entry of lot 2 — `lot2_decision_mk`.
#[allow(clippy::too_many_arguments)]
pub fn lot2_decision(
    src: &dyn TradeSrc,
    sym: &Sym,
    side: Side,
    sig: &TSig,
    ex: &ExitCfg,
    lot1: (i64, i64),
    lot1_exit_ms: i64,
    d: i64,
) -> (Lot2Dec, i64, &'static str) {
    let (ms1, p1) = lot1;
    if p1 >= sig.lp - d {
        return (
            Lot2Dec::Fill {
                ms: ms1,
                p0: p1,
                immediate: true,
            },
            ms1,
            "immediate: lot 1 entry already inside the e2 distance",
        );
    }
    let s = side.s();
    let mut cur = Cursor::new(src, &sym.name, usize::from(sig.day), sig.idx as usize + 1);
    while let Some((ms, px, _)) = cur.next_tick() {
        if ms <= ms1 {
            continue;
        }
        if ms >= lot1_exit_ms {
            return (Lot2Dec::Cancel, lot1_exit_ms, "lot 1 closed first");
        }
        let p = s * px;
        if p >= sig.lp {
            return (
                Lot2Dec::Cancel,
                ms,
                "price reached the level before the e2 distance",
            );
        }
        if p >= sig.lp - d {
            let t2 = ms + ex.lat_ms;
            if t2 >= lot1_exit_ms {
                return (
                    Lot2Dec::Cancel,
                    lot1_exit_ms,
                    "lot 1 closed before the entry",
                );
            }
            return match entry_at(src, sym, side, (t2 / DAY_MS) as usize, t2, sig.lp, ex) {
                EntryDec::Fill { ms: m2, p0 } => (
                    Lot2Dec::Fill {
                        ms: m2,
                        p0,
                        immediate: false,
                    },
                    ms,
                    "later: price came within the e2 distance",
                ),
                _ => (Lot2Dec::Reject, ms, "rejected: no tape or beyond the level"),
            };
        }
    }
    (Lot2Dec::Cancel, lot1_exit_ms, "lot 1 closed first")
}

/// TK-815 (`e2x`): second lot — a stop order beyond the level (instead of the limit order `lot2_decision`): market entry by the tape when a trade (of any side) went beyond the level
/// by `dx` price units (`p ≥ L + dx`, frame), while lot 1 is open. Crossing the level does not cancel the order — it is the trigger condition; not reaching `L + dx` — no lot 2
/// (`Cancel`, lot 1 closed earlier). Entry — `entry_at_ex` without the check «beyond the level» (as `xb`): the lot enters beyond the level by construction.
#[allow(clippy::too_many_arguments)]
pub fn lot2x_decision(
    src: &dyn TradeSrc,
    sym: &Sym,
    side: Side,
    sig: &TSig,
    ex: &ExitCfg,
    lot1: (i64, i64),
    lot1_exit_ms: i64,
    dx: i64,
) -> (Lot2Dec, i64, &'static str) {
    let (ms1, p1) = lot1;
    if p1 >= sig.lp + dx {
        return (
            Lot2Dec::Fill {
                ms: ms1,
                p0: p1,
                immediate: true,
            },
            ms1,
            "immediate: lot 1 entry already beyond the e2x trigger",
        );
    }
    let s = side.s();
    let mut cur = Cursor::new(src, &sym.name, usize::from(sig.day), sig.idx as usize + 1);
    while let Some((ms, px, _)) = cur.next_tick() {
        if ms <= ms1 {
            continue;
        }
        if ms >= lot1_exit_ms {
            return (Lot2Dec::Cancel, lot1_exit_ms, "lot 1 closed first");
        }
        if s * px >= sig.lp + dx {
            let t2 = ms + ex.lat_ms;
            if t2 >= lot1_exit_ms {
                return (
                    Lot2Dec::Cancel,
                    lot1_exit_ms,
                    "lot 1 closed before the entry",
                );
            }
            return match entry_at_ex(
                src,
                sym,
                side,
                (t2 / DAY_MS) as usize,
                t2,
                sig.lp,
                ex,
                false,
            ) {
                EntryDec::Fill { ms: m2, p0 } => (
                    Lot2Dec::Fill {
                        ms: m2,
                        p0,
                        immediate: false,
                    },
                    ms,
                    "later: price went beyond the level by the e2x distance",
                ),
                _ => (Lot2Dec::Reject, ms, "rejected: no tape for the stop entry"),
            };
        }
    }
    (Lot2Dec::Cancel, lot1_exit_ms, "lot 1 closed first")
}

// ───────────────────────────── TK-660: entry on E(k) confirmation, option `ek` ─────────────────────────────

/// TK-660 (`ek`): the E(k) order lives this long from `сигнал + lat`, ms (60 min, as the TK-617 repeat / §13.55).
pub const EK_EXPIRY_MS: i64 = 3_600_000;

/// TK-660 (`ek`): entry on E(k) confirmation, both sides in the frame. The anchor `p_ref` — tape entry §13.16 at `сигнал + lat`
/// (`entry_anchor`, without the zone top; its refusal is the refusal of the signal, no order, the second element `None`). Frame threshold `p_ref + k·|p_ref|/10⁴` (long — a rise
/// by k bps, short — a fall) not below the level at any price `p < L` — the order is not placed (`NoRoom`, no occupancy). Otherwise the order
/// lives from `сигнал + lat`: the first trade of the tape (of any side) at the level or beyond it (`p ≥ L`) — cancelled (`Touched`); the first trade with
/// a price at the threshold or farther — trigger; not triggered within `EK_EXPIRY_MS` — cancelled (`Unfilled`);
/// triggered at `ms` — market entry by the tape §13.16 at `ms + lat` (`entry_at`; refusal — `Stale` / `Beyond`). The second element —
/// the moment the order is cancelled / executed (occupancy of the coin and of the portfolio slot up to it, `run_tick`).
pub fn ek_decision(
    src: &dyn TradeSrc,
    sym: &Sym,
    side: Side,
    sig: &TSig,
    ex: &ExitCfg,
    k_bp: i64,
) -> (EntryDec, Option<i64>) {
    let (t0, pref) = match entry_anchor(src, sym, side, sig, ex) {
        EntryDec::Fill { ms, p0 } => (ms, p0),
        other => return (other, None),
    };
    let need = i128::from(pref.abs()) * i128::from(k_bp);
    if i128::from(sig.lp - 1 - pref) * 10_000 < need {
        return (EntryDec::Reject(EntryRej::NoRoom), None);
    }
    let until = t0 + EK_EXPIRY_MS;
    let s = side.s();
    let mut cur = Cursor::new(src, &sym.name, usize::from(sig.day), sig.idx as usize + 1);
    while let Some((ms, px, _)) = cur.next_tick() {
        if ms <= t0 {
            continue;
        }
        if ms > until {
            break;
        }
        let p = s * px;
        if p >= sig.lp {
            return (EntryDec::Reject(EntryRej::Touched), Some(ms));
        }
        if i128::from(p - pref) * 10_000 < need {
            continue;
        }
        let t1 = ms + ex.lat_ms;
        let dec = entry_at(src, sym, side, (t1 / DAY_MS) as usize, t1, sig.lp, ex);
        return (dec, Some(t1));
    }
    (EntryDec::Reject(EntryRej::Unfilled), Some(until))
}

/// TK-669 (`xb`): entry beyond the level, both sides in the frame. The anchor and the deadline — as for `ek`: tape entry §13.16 at `сигнал + lat` (`entry_anchor`, without the zone top; its
/// refusal is the refusal of the signal, no order, the second element `None`), the order lives `EK_EXPIRY_MS` from this moment. Frame threshold
/// `T = lp + |lp|·NATR·xb/10³` (`natr_e8` — NATR of the exit at the signal, `xb_m` — X in thousandths of NATR): the first trade of the tape (of any side) later than the
/// anchor moment with price `p ≥ T` — trigger at `ms`; entry — market by the tape §13.16 at `ms + lat` (`entry_at_ex` without the check «beyond the level»;
/// refusal — `Stale`). Not triggered within the deadline — `Unfilled`. There is no cancellation «touched the level»: the price crosses the level before the threshold by construction.
/// The second element — the moment the order is cancelled / executed (occupancy of the coin and of the portfolio slot up to it, `run_tick`).
pub fn xb_decision(
    src: &dyn TradeSrc,
    sym: &Sym,
    side: Side,
    sig: &TSig,
    ex: &ExitCfg,
    natr_e8: i64,
    xb_m: i64,
) -> (EntryDec, Option<i64>) {
    let t0 = match entry_anchor(src, sym, side, sig, ex) {
        EntryDec::Fill { ms, .. } => ms,
        other => return (other, None),
    };
    let thr = sig.lp + mul_div(sig.lp.abs(), natr_e8 * xb_m, SCALE * 1000) as i64;
    let until = t0 + EK_EXPIRY_MS;
    let s = side.s();
    let mut cur = Cursor::new(src, &sym.name, usize::from(sig.day), sig.idx as usize + 1);
    while let Some((ms, px, _)) = cur.next_tick() {
        if ms <= t0 {
            continue;
        }
        if ms > until {
            break;
        }
        if s * px < thr {
            continue;
        }
        let t1 = ms + ex.lat_ms;
        let dec = entry_at_ex(
            src,
            sym,
            side,
            (t1 / DAY_MS) as usize,
            t1,
            sig.lp,
            ex,
            false,
        );
        return (dec, Some(t1));
    }
    (EntryDec::Reject(EntryRej::Unfilled), Some(until))
}

/// TK-688 (`e1t`): the whole stake as one limit order `|ticks|` price ticks from the level; `ticks` signed: > 0 — from the approach side (limit `L − ticks·тик`
/// in the frame), < 0 — beyond the level (limit `L + |ticks|·тик`). The order is set at `сигнал + lat` and lives until the end of the minute of that moment (as `mk`); the tape tolerance
/// and the price tick — as in `mk_order` (`Stale` / `Beyond` / `NoTick`). The price — the level rounded down to the proxy grid (as mk2), minus `ticks·тик`.
/// In the book the order stands only while the market is not below the limit (the zone as for `e2t`: `p ≥ L − N·тик`; a limit buy order above the market would have been executed at once
/// as a taker — it would not have been a maker): the last trade of the side ≥ the limit — from the setting time, otherwise — from the first trade `p ≥ лимит` plus `lat`.
/// It is filled by the first trade strictly later than this moment strictly below the limit (a trade at the limit price — the queue is ahead — does not fill), at the limit price.
/// From the approach side a trade `p ≥ L` before the fill cancels the order (`Touched`; the last trade of the side ≥ L at setting does too); beyond the level there is no cancellation
/// by touch: the order is set after the breakout by `|ticks|` price ticks and filled by the price returning below the limit (retest), like mk2 with a shift.
pub fn e1_decision(
    src: &dyn TradeSrc,
    sym: &Sym,
    side: Side,
    sig: &TSig,
    ex: &ExitCfg,
    ticks: i64,
    tick_of: &mut dyn FnMut(i64) -> Option<i64>,
) -> EntryDec {
    let t = sig.ms + ex.lat_ms;
    let day = usize::from(sig.day);
    let p_sur = match entry_at(src, sym, side, day, t, sig.lp, ex) {
        EntryDec::Fill { p0, .. } => p0,
        other => return other,
    };
    let Some(tick) = tick_of(t) else {
        return EntryDec::Reject(EntryRej::NoTick);
    };
    let approach = ticks > 0;
    if approach && p_sur >= sig.lp {
        return EntryDec::Reject(EntryRej::Touched);
    }
    let limit = p_sur + (sig.lp - p_sur).div_euclid(tick) * tick - ticks * tick;
    let until = minute_end(t);
    let mut live_from = if p_sur >= limit { t } else { NONE_MS };
    let s = side.s();
    let mut cur = Cursor::new(src, &sym.name, day, sig.idx as usize + 1);
    while let Some((ms, px, _)) = cur.next_tick() {
        if ms <= t {
            continue;
        }
        if ms >= until {
            break;
        }
        let p = s * px;
        if approach && p >= sig.lp {
            return EntryDec::Reject(EntryRej::Touched);
        }
        if live_from == NONE_MS {
            if p >= limit {
                live_from = ms + ex.lat_ms;
            }
            continue;
        }
        if ms > live_from && p < limit {
            return EntryDec::Fill { ms, p0: limit };
        }
    }
    EntryDec::Reject(EntryRej::Unfilled)
}

/// Entry of the old model for a signal (§13.2 п. 2): (time, price ×1e8 without slippage) of the first trade of the side with time
/// ≥ `сигнал + lat` after the signal one; for reference, to compare with §13.16.
pub fn old_entry(
    src: &dyn TradeSrc,
    sym: &Sym,
    side: Side,
    sig: &TSig,
    ex: &ExitCfg,
) -> Option<(i64, i64)> {
    let mut cur = Cursor::new(src, &sym.name, usize::from(sig.day), sig.idx as usize + 1);
    let taker_bm = side == Side::Short;
    while let Some((ms, px, bm)) = cur.next_tick() {
        if ms >= sig.ms + ex.lat_ms && bm == taker_bm {
            return Some((ms, px));
        }
    }
    None
}

/// Entry price of the old model with slippage (`px` — the real trade price, ×1e8).
pub(super) fn with_slip(side: Side, px: i64, slip_bps: i64) -> i64 {
    let p0 = side.s() * px;
    side.s() * (p0 + frac(p0.abs(), slip_bps, 10_000))
}
