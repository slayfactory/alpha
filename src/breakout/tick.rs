//! П-42 step B (protocol §13.2): signal, entry and exits from Binance aggTrades trades instead of the minute approximation.
//!
//! What does not change: levels (hourly bars built from minute bars), the pool and NATR (from closed minute bars), the false-breakout ban
//! (from minute closes), the portfolio, costs, funding. What changes: (1) the signal — the first trade of minute `t`
//! that came within ≤ E % below the level, while no trade of the minute has reached the level; (2) the entry — the next
//! aggressive trade on the entry side (± slippage); (3) takes/stop/trail — by trade prices: a take — only
//! strictly through the price, a stop — at the price of the trade that broke through it.
//!
//! Phase 1 (`signals_for_coin`): candidates (level, minute) from the minute bars → checked against the coin's trades of the day.
//! Phase 2 (`run_tick`): the portfolio (like `portfolio::run`, but in ms) and the trade outcome from trades (`simulate_tick`).
//!
//! Modules (TK-809, audit D1): `src` — the trade tape; `ticksize` — the price step; `ctr` — phase 1 counters; `fresh`, `cands`, `sigs` — phase 1;
//! `plan`, `stops`, `pos`, `sim` — phase 2, the position; `entry`, `maker` — entry decisions; `settle`, `run` — settlement and the portfolio.
//! External code calls everything through `tick::…` (re-exported below).

pub(in crate::breakout) mod alt;
mod cands;
mod ctr;
mod entry;
mod fresh;
pub(in crate::breakout) mod ladder;
mod maker;
mod plan;
mod pos;
mod retest;
mod round;
mod run;
mod settle;
mod sigs;
mod sim;
mod src;
mod stops;
mod stuck;
mod sweep;
mod ticksize;
pub(in crate::breakout) mod xe;

pub use cands::*;
pub use ctr::*;
pub use entry::*;
pub use fresh::*;
pub use ladder::{LqRow, Part, PartDec, PartKind};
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
#[cfg(test)]
pub(in crate::breakout) use stuck::reentry_sig as stuck_reentry;
pub use stuck::SkCtx;
pub use sweep::{sweep_scan, SwOut, SwTag, SW_A, SW_B, SW_LIFE_MIN, SW_V};
pub use ticksize::*;

/// Option `ap` (§13.13): how many days back to look for the deciding trade.
pub const AP_LOOKBACK_DAYS: usize = 3;

pub const DAY_MS: i64 = 86_400_000;

/// `a·b/d` truncated toward zero — like the earlier `i128` expression; fast path in `i64`, on overflow (and divisor 0, `MIN/−1`) — `i128`.
#[inline]
pub fn mul_div(a: i64, b: i64, d: i64) -> i128 {
    if let Some(q) = a.checked_mul(b).and_then(|x| x.checked_div(d)) {
        return i128::from(q);
    }
    i128::from(a) * i128::from(b) / i128::from(d)
}
