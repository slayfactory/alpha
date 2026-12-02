//! Решения о входе тейкером: `entry_decision`, `entry_at*`, второй лот (`lot2_decision`), `ek` (TK-660), `xb`, `e1`, старый вход.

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

/// TK-800 (`rd`, D1): заполнение лота — (время входа, цена входа в раме, размер, цена общего стопа `s2`).
pub(super) type LotFill = (i64, i64, i64, Option<i64>);

/// TK-800 (`rd`, D1): время первого исполненного тейка лота (`None` — лота нет или тейков не было).
pub(super) fn first_take(t: Option<&TickOut>) -> Option<i64> {
    t.filter(|t| t.takes > 0)
        .and_then(|t| t.legs.first())
        .map(|l| l.ms)
}

/// Причина отказа входа по ленте (§13.16).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryRej {
    /// Цена-заменитель уже за уровнем больше чем на X бп.
    Beyond,
    /// Нет сделки стороны входа со временем ≤ `сигнал + lat` не старше W мс.
    Stale,
    /// §13.28 (`mk`): заявка мейкера не заполнилась до конца минуты.
    Unfilled,
    /// §13.28 (`mk = 1`): до заполнения сделка дошла до уровня — заявка снята.
    Touched,
    /// §13.28 (`mk`): тик монеты нигде не определён (нет окна из ≥ 100 сделок).
    NoTick,
    /// TK-660 (`ek`): порог E(k) на уровне или за ним уже при постановке — приказ не ставится.
    NoRoom,
    /// TK-800 (`ez`): цена-заменитель входа дальше верхнего края зоны сигнала — правило зоны вход не берёт.
    Zone,
}

/// Решение о входе для сигнала (§13.16).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryDec {
    /// `ew = 0`: прежний вход — следующая сделка стороны (§13.2 п. 2).
    Next,
    /// Вход в момент `ms` по цене `p0` (рама).
    Fill {
        ms: i64,
        p0: i64,
    },
    Reject(EntryRej),
}

/// Последняя сделка стороны входа (лонг — покупатель-тейкер, `bm = false`; шорт — `bm = true`) со временем ≤ `t_abs` (мс от
/// 01.09) не старше `cap_ms`: (цена ×1e8, возраст мс). `ticks` — сутки `day`; при исчерпании суток в пределах возраста — предыдущие.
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

/// §13.16: вход по ленте «как на момент сигнала + `lat`»: цена-заменитель — последняя сделка стороны ≤ `T` не старше W; за уровнем
/// больше чем на X бп — отказ; TK-800 (`ez`) — проверка верха зоны (`zone_top`). Простой вход лота 1 (`run_tick`, без `mk`/`ek`/`xb`).
pub fn entry_decision(
    src: &dyn TradeSrc,
    sym: &Sym,
    side: Side,
    sig: &TSig,
    ex: &ExitCfg,
) -> EntryDec {
    // TK-832 (`swb`, PS-1136): сигнал пробоя `E` рождённого уровня — рыночная заявка бота приходит через `lat` мс после сделки срабатывания, цена — последняя сделка стороны ≤ прихода (`ew`), без отказа `Beyond`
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

/// §13.16 без проверки верха зоны: опора `ek`/`xb` (момент и цена постановки приказа). TK-800: пути `ek`/`xb` верх зоны не проверяют
/// ни на опоре, ни на настоящем входе (`ez` для них не действует, `config_tips.json`).
fn entry_anchor(src: &dyn TradeSrc, sym: &Sym, side: Side, sig: &TSig, ex: &ExitCfg) -> EntryDec {
    if !ex.tape_entry() {
        return EntryDec::Next;
    }
    let t = sig.ms + ex.lat_ms;
    entry_at(src, sym, side, usize::from(sig.day), t, sig.lp, ex)
}

/// TK-800 (`ez`, верх зоны): вход лота 1 сигнала зоны по цене `p0` (рама), чьё расстояние от уровня `(lp − p0)/|lp|` (×1e8, как у `first_signal`) больше ширины зоны
/// сигнала `TSig::zone` (у шорта: цена-заменитель выше `L·(1 + e)`). `ez = 1` — отказ `Zone`; `ez = 2` — цена-заменитель устарела: вход по первой сделке стороны
/// входа со временем ≥ `t` (приход заявки; заменитель бида/аска в момент прихода — без потолка по времени, как у `xs`; `ew` — только возраст
/// заменителя назад, §13.16), если её цена в зоне и не за уровнем больше X (`ex`); иначе отказ `Zone` / `Beyond`.
/// Сигнал линии и сигнал без ширины зоны не проверяются.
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

/// Вход по ленте на момент `t` (мс от 01.09; сутки файла — `day`) при цене уровня `lp` (рама): цена-заменитель — последняя сделка
/// стороны ≤ `t` не старше W; за уровнем больше чем на X бп — отказ.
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

/// `entry_at` с выключаемой проверкой «за уровнем — отказ» (`check_beyond = false` — вход за уровнем, TK-669 `xb`).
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

/// Решение о втором лоте (§13.19, `e2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lot2Dec {
    /// Лот 2 входит в `ms` по цене `p0` (рама); `immediate` — цена лота 1 уже в пределах d, вход в тот же момент по той же цене.
    Fill { ms: i64, p0: i64, immediate: bool },
    /// Лот 1 закрыт к моменту входа / цена пересекла уровень раньше, чем подошла на d.
    Cancel,
    /// Цена-заменитель лота 2 за уровнем или ленты нет — отказ (как у лота 1).
    Reject,
}

/// Расстояние второго входа `e2` от уровня `lp` в единицах цены.
pub fn lot2_dist(lp: i64, e2_pm: i64) -> i64 {
    (i128::from(lp.abs()) * i128::from(e2_pm) / 100_000) as i64
}

/// Второй лот (§13.19): рыночный вход, когда цена подошла к уровню ближе `d` единиц цены (`p ≥ L − d`; `e2` — `lot2_dist`, TK-677 `e2t` — `N·тик`) и ещё
/// не пересекла (`p < L`), пока лот 1 открыт. `lot1` — (время входа, цена без проскальзывания) лота 1, `lot1_exit_ms` — время его выхода.
/// Второй и третий элементы — пометка для журнала заявок (TK-743): момент события и его причина — срабатывание условия входа (исполнение / отказ), снятие заявки
/// (лот 1 закрыт / цена дошла до уровня раньше подхода на `d`). Лимитный вход лота 2 — `lot2_decision_mk`.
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

/// TK-815 (`e2x`): второй лот — стоп-заявка за уровнем (вместо лимитки `lot2_decision`): рыночный вход по ленте, когда сделка (любой стороны) прошла за уровень
/// на `dx` единиц цены (`p ≥ L + dx`, рама), пока лот 1 открыт. Пересечение уровня не снимает заявку — оно условие срабатывания; не дошла до `L + dx` — лота 2 нет
/// (`Cancel`, лот 1 закрыт раньше). Вход — `entry_at_ex` без проверки «за уровнем» (как `xb`): лот входит за уровнем по построению.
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

// ───────────────────────────── TK-660: вход по подтверждению E(k), опция `ek` ─────────────────────────────

/// TK-660 (`ek`): приказ E(k) живёт столько от `сигнал + lat`, мс (60 мин, как повтор TK-617 / §13.55).
pub const EK_EXPIRY_MS: i64 = 3_600_000;

/// TK-660 (`ek`): вход по подтверждению E(k), обе стороны в раме. Опора `p_ref` — вход по ленте §13.16 на `сигнал + lat`
/// (`entry_anchor`, без верха зоны; её отказ — отказ сигнала, приказа нет, второй элемент `None`). Порог рамы `p_ref + k·|p_ref|/10⁴` (лонг — рост
/// на k бп, шорт — падение) не ниже уровня ни при одной цене `p < L` — приказ не ставится (`NoRoom`, без занятости). Иначе приказ
/// живёт с `сигнал + lat`: первая сделка ленты (любой стороны) на уровне или за ним (`p ≥ L`) — снят (`Touched`); первая сделка с
/// ценой у порога или дальше — срабатывание; не сработал за `EK_EXPIRY_MS` — снят (`Unfilled`);
/// сработал в `ms` — рыночный вход по ленте §13.16 на `ms + lat` (`entry_at`; отказ — `Stale` / `Beyond`). Второй элемент —
/// момент снятия / исполнения приказа (занятость монеты и места в портфеле до него, `run_tick`).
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

/// TK-669 (`xb`): вход за уровнем, обе стороны в раме. Опора и срок — как у `ek`: вход по ленте §13.16 на `сигнал + lat` (`entry_anchor`, без верха зоны; её
/// отказ — отказ сигнала, приказа нет, второй элемент `None`), приказ живёт `EK_EXPIRY_MS` с этого момента. Порог рамы
/// `T = lp + |lp|·NATR·xb/10³` (`natr_e8` — NATR выхода на сигнале, `xb_m` — X в тысячных NATR): первая сделка ленты (любой стороны) позже
/// момента опоры с ценой `p ≥ T` — срабатывание в `ms`; вход — рыночный по ленте §13.16 на `ms + lat` (`entry_at_ex` без проверки «за уровнем»;
/// отказ — `Stale`). Не сработал за срок — `Unfilled`. Отмены «коснулась уровня» нет: цена пересекает уровень до порога по построению.
/// Второй элемент — момент снятия / исполнения приказа (занятость монеты и места в портфеле до него, `run_tick`).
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

/// TK-688 (`e1t`): вся ставка одной лимитной заявкой в `|ticks|` тиков от уровня; `ticks` со знаком: > 0 — со стороны подхода (лимит `L − ticks·тик`
/// в раме), < 0 — за уровнем (лимит `L + |ticks|·тик`). Заявка встаёт в `сигнал + lat` и живёт до конца минуты этого момента (как `mk`); допуск по
/// ленте и тик — как у `mk_order` (`Stale` / `Beyond` / `NoTick`). Цена — уровень, округлённый вниз на сетку заменителя (как mk2), минус `ticks·тик`.
/// В книге заявка стоит, только пока рынок не ниже лимита (зона как у `e2t`: `p ≥ L − N·тик`; лимитная покупка выше рынка исполнилась бы сразу
/// как тейкер — мейкером она не была бы): последняя сделка стороны ≥ лимита — со времени постановки, иначе — с первой сделки `p ≥ лимит` плюс `lat`.
/// Заполняет первая сделка строго позже этого момента строго ниже лимита (сделка на цене лимита — очередь впереди — не заполняет), по цене лимита.
/// Со стороны подхода сделка `p ≥ L` до заполнения снимает заявку (`Touched`; последняя сделка стороны ≥ L при постановке — тоже); за уровнем снятия
/// касанием нет: заявка встаёт после пробоя на `|ticks|` тиков и заполняется возвратом цены ниже лимита (ретест), как mk2 со сдвигом.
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

/// Вход прежней модели для сигнала (§13.2 п. 2): (время, цена ×1e8 без проскальзывания) первой сделки стороны со временем
/// ≥ `сигнал + lat` после сигнальной; справочно для сравнения с §13.16.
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

/// Цена входа прежней модели с проскальзыванием (`px` — настоящая цена сделки, ×1e8).
pub(super) fn with_slip(side: Side, px: i64, slip_bps: i64) -> i64 {
    let p0 = side.s() * px;
    side.s() * (p0 + frac(p0.abs(), slip_bps, 10_000))
}
