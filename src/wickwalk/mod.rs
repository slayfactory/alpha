//! What the engine and the readers still use of the stack walker of the wick research (TK-1125). The walker, its levers, nulls and reports (the `alpha-wick` commands) left in TK-1128:
//! `git show archive/before-clean-2026-12-30:src/wickwalk/<path>`.
//!
//! * `tape` — the slicer of the store with the rules of `coin_fit.CoinTape.slice` (the `ok` flag), `tick_of`, the readable days;
//! * `month` — the month of a pass (`Month`, `--month FIRST:LAST`);
//! * `mtm` — the 1-s closes and marks of the P3 kernel;
//! * `num` — the number conversions;
//! * `calmonth` — `civil_from_days`; its calendar table (`span_row`) is what the tests of the engine's account compare with;
//! * `kernel` — `POS` and the grid filter, the reference of the engine's tests;
//! * `position` — the one-position walk, the reference of the engine's own one-position accounting.

#![allow(
    clippy::needless_range_loop,
    clippy::too_many_arguments,
    clippy::too_many_lines,
    clippy::identity_op,
    clippy::float_cmp,
    clippy::type_complexity
)]

pub mod calmonth;
pub mod kernel;
pub mod month;
pub mod mtm;
pub mod num;
pub mod position;
pub mod tape;

#[cfg(test)]
mod calmonth_tests;
#[cfg(test)]
mod position_tests;
#[cfg(test)]
mod tests;
