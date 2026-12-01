//! §13.28: вход лимиткой (мейкер, `mk`): заявка, исполнение, второй лот мейкером.

use super::entry::{entry_at, EntryDec, EntryRej, Lot2Dec};
use super::sigs::TSig;
use super::sim::Cursor;
use super::src::TradeSrc;
use super::stops::NONE_MS;
use super::DAY_MS;
use crate::breakout::data::{Sym, MIN_MS};
use crate::breakout::params::ExitCfg;
use crate::breakout::Side;

// ───────────────────────────── §13.28: вход лимиткой (мейкер), опция `mk` ─────────────────────────────

/// §13.28: минимум сделок окна для определения тика.
pub const MK_MIN_TRADES: usize = 100;

/// §13.28: окно тика — столько календарных суток до суток `T` плюс сутки `T` до `T`.
pub const MK_TICK_DAYS: usize = 7;

/// Конец минуты, содержащей `t` (мс).
pub(super) fn minute_end(t: i64) -> i64 {
    (t.div_euclid(MIN_MS) + 1) * MIN_MS
}

/// §13.28: заявка мейкера на вход, выставляемая в момент `t` (мс от 01.09) при цене уровня `lp` (рама); живёт до `until` (мс, не включая).
/// Допуск по ленте — как у тейкера (`entry_at`: `Stale` / `Beyond`). Цена-заменитель `p` — последняя сделка стороны ≤ `t`; тик — `tick_of(t)`.
/// `mode = 1` (mk1): лимит `p − тик` (рама); снимается сделкой `≥ lp` (`Touched`); заполняет первая сделка после `t` строго ниже лимита.
/// `mode = 2` (mk2): лимит — цена уровня, округлённая вниз на сетку заменителя (`p + ⌊(lp − p)/тик⌋·тик`); заявка рабочая после пробоя —
/// первой сделки после `t` с ценой `≥ lp` плюс `lat`; заполняет первая сделка строго после этого момента строго ниже лимита.
/// Заполнение — по цене лимита, время — время сквозной сделки. `from` — (сутки, индекс) первой сделки курсора после сигнальной.
#[allow(clippy::too_many_arguments)]
pub fn mk_order(
    src: &dyn TradeSrc,
    sym: &Sym,
    side: Side,
    from: (usize, usize),
    day: usize,
    t: i64,
    lp: i64,
    ex: &ExitCfg,
    mode: u8,
    until: i64,
    tick_of: &mut dyn FnMut(i64) -> Option<i64>,
) -> EntryDec {
    let p_sur = match entry_at(src, sym, side, day, t, lp, ex) {
        EntryDec::Fill { p0, .. } => p0,
        other => return other,
    };
    let Some(tick) = tick_of(t) else {
        return EntryDec::Reject(EntryRej::NoTick);
    };
    let s = side.s();
    let limit = if mode == 1 {
        p_sur - tick
    } else {
        p_sur + (lp - p_sur).div_euclid(tick) * tick
    };
    let mut live_from = if mode == 1 { t } else { NONE_MS };
    let mut cur = Cursor::new(src, &sym.name, from.0, from.1);
    while let Some((ms, px, _)) = cur.next_tick() {
        if ms <= t {
            continue;
        }
        if ms >= until {
            break;
        }
        let p = s * px;
        if mode == 1 {
            if p >= lp {
                return EntryDec::Reject(EntryRej::Touched);
            }
        } else if live_from == NONE_MS {
            if p >= lp {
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

/// §13.28: решение о входе лимиткой для сигнала (лот 1): заявка в `сигнал + lat`, жизнь — до конца минуты этого момента.
pub fn mk_decision(
    src: &dyn TradeSrc,
    sym: &Sym,
    side: Side,
    sig: &TSig,
    ex: &ExitCfg,
    mode: u8,
    tick_of: &mut dyn FnMut(i64) -> Option<i64>,
) -> EntryDec {
    let t = sig.ms + ex.lat_ms;
    mk_order(
        src,
        sym,
        side,
        (usize::from(sig.day), sig.idx as usize + 1),
        usize::from(sig.day),
        t,
        sig.lp,
        ex,
        mode,
        minute_end(t),
        tick_of,
    )
}

/// Второй лот лимиткой (§13.28): как `lot2_decision` (расстояние подхода `d`), но заявка подхода (`t2 = ms + lat`) — мейкер mk1, живёт до конца минуты `t2` и не дольше
/// выхода лота 1; не заполнилась / уровень сорван — `Cancel`; у mk2 лот 2 заполняется тем же событием и по той же цене, что лот 1.
#[allow(clippy::too_many_arguments)]
pub fn lot2_decision_mk(
    src: &dyn TradeSrc,
    sym: &Sym,
    side: Side,
    sig: &TSig,
    ex: &ExitCfg,
    lot1: (i64, i64),
    lot1_exit_ms: i64,
    mode: u8,
    tick_of: &mut dyn FnMut(i64) -> Option<i64>,
    d: i64,
) -> Lot2Dec {
    let (ms1, p1) = lot1;
    if mode == 2 || p1 >= sig.lp - d {
        return Lot2Dec::Fill {
            ms: ms1,
            p0: p1,
            immediate: true,
        };
    }
    let s = side.s();
    let mut cur = Cursor::new(src, &sym.name, usize::from(sig.day), sig.idx as usize + 1);
    while let Some((ms, px, _)) = cur.next_tick() {
        if ms <= ms1 {
            continue;
        }
        if ms >= lot1_exit_ms {
            return Lot2Dec::Cancel;
        }
        let p = s * px;
        if p >= sig.lp {
            return Lot2Dec::Cancel;
        }
        if p >= sig.lp - d {
            let t2 = ms + ex.lat_ms;
            if t2 >= lot1_exit_ms {
                return Lot2Dec::Cancel;
            }
            let until = minute_end(t2).min(lot1_exit_ms);
            let dec = mk_order(
                src,
                sym,
                side,
                (usize::from(sig.day), sig.idx as usize + 1),
                (t2 / DAY_MS) as usize,
                t2,
                sig.lp,
                ex,
                1,
                until,
                tick_of,
            );
            return match dec {
                EntryDec::Fill { ms, p0 } => Lot2Dec::Fill {
                    ms,
                    p0,
                    immediate: false,
                },
                EntryDec::Reject(EntryRej::Unfilled | EntryRej::Touched) => Lot2Dec::Cancel,
                _ => Lot2Dec::Reject,
            };
        }
    }
    Lot2Dec::Cancel
}
