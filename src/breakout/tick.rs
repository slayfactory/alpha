//! П-42 шаг B (протокол §13.2): сигнал, вход и выходы по сделкам Binance aggTrades вместо минутного приближения.
//!
//! Что не меняется: уровни (часовые бары из минуток), пул и NATR (по закрытым минуткам), запрет ложного пробоя
//! (по закрытиям минуток), портфель, издержки, фандинг. Что меняется: (1) сигнал — первая сделка минуты `t`,
//! подошедшая к уровню на ≤ E % снизу, пока ни одна сделка минуты не дошла до уровня; (2) вход — следующая
//! агрессивная сделка стороны входа (± проскальзывание); (3) тейки/стоп/трейл — по ценам сделок: тейк — только
//! строго через цену, стоп — по цене сделки, пробившей его.
//!
//! Фаза 1 (`signals_for_coin`): кандидаты (уровень, минута) по минуткам → проверка по сделкам суток монеты.
//! Фаза 2 (`run_tick`): портфель (как `portfolio::run`, но в мс) и исход сделки по сделкам (`simulate_tick`).
//!
//! Модули (TK-809, аудит D1): `src` — лента сделок; `ticksize` — шаг цены; `ctr` — счётчики фазы 1; `fresh`, `cands`, `sigs` — фаза 1;
//! `plan`, `stops`, `pos`, `sim` — фаза 2, позиция; `entry`, `maker` — решения о входе; `settle`, `run` — расчёт и портфель.
//! Внешний код зовёт всё через `tick::…` (реэкспорт ниже).

mod cands;
mod ctr;
mod entry;
mod fresh;
mod maker;
mod plan;
mod pos;
mod round;
mod run;
mod settle;
mod sigs;
mod sim;
mod src;
mod stops;
mod sweep;
mod ticksize;

pub use cands::*;
pub use ctr::*;
pub use entry::*;
pub use fresh::*;
pub use maker::*;
pub use plan::*;
pub use round::{
    digits, grid_step, level_anchor, round_above, round_anchor, round_below, round_ceil, snap_take,
};
pub use run::*;
pub use settle::*;
pub use sigs::*;
pub use sim::*;
pub use src::*;
pub use sweep::SwTag;
pub use sweep::{sweep_scan, SwOut, SwTag, SW_A, SW_B, SW_LIFE_MIN, SW_V};
pub use ticksize::*;

/// Опция `ap` (§13.13): сколько суток назад искать решающую сделку.
pub const AP_LOOKBACK_DAYS: usize = 3;

pub const DAY_MS: i64 = 86_400_000;

/// `a·b/d` с усечением к нулю — как прежнее `i128`-выражение; быстрый путь в `i64`, при переполнении (и делителе 0, `MIN/−1`) — `i128`.
#[inline]
pub fn mul_div(a: i64, b: i64, d: i64) -> i128 {
    if let Some(q) = a.checked_mul(b).and_then(|x| x.checked_div(d)) {
        return i128::from(q);
    }
    i128::from(a) * i128::from(b) / i128::from(d)
}
