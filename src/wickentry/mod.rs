//! TK-1125: the entry engines of the wick research in Rust (port of `tools/p42/tk1125/wick_r3_kernel.py` `gen_r3`, `wick_r2_kernel.py` `gen_candidates_r2`, `wick_h9_kernel.next_entry_b`, `wick_e1_kernel.walk_rule` with the zero rule,
//! and the per-second arrays of `wick_burst` / `wick_only` / `levers` they read).
//!
//! Owner: «я не писал переделываем в раст. я писал всё в раст» · «у нас же упор на скорость. и прямое указание языка. в чем проблема?» · «ну делай хули».
//! The Python run (`wick_p5.py`) re-decoded the month's tape and re-built the 1-s grid for every base and every phase. Here one pass decodes the tape slice of a window ONCE and every (base, phase) configuration runs on it.
//!
//! The two live bases (the ones the stack walker walks): R0's gate cell `r3:0.33:0:1:0` (approach share R10 / R60 >= 0.33, refused at the fill) and W10s10 `r2:10:p15:a0.33@1` (the same share as a mask on the armed seconds). Both:
//! ladder of family V (W = 10 s, multiples 0.5 .. 16 of the fastest 1-s range), the coin's own floor, the arming (selector top 20 / armed 24 h AND 1-s range >= 1.5 sigma), one order per price across windows, maker at the
//! level, 4 ms, the base exit at the live centre. Not ported (dead for the two bases, listed in `kb/task/TK-1125/rust-port-entries.md`): the other rung families, the event clock, the depth gate, the floors in %, the exit rules
//! of `walk_rule`, the other selectors.
//!
//! Layers: `tape` (the tick-store slicer: the walker's, re-exported), `filter` (the 1-s grid filter, a COPY of the walker's), `grid` (second arrays, burst features, arming, selector), `scan` (the first fill of a rung),
//! `walk` (the base exit), `engine` (the fills of one window, the ledger), `io` (the flat context and the walker's fills format), `run` (the driver, one pass over the tape for every configuration).
//!
//! Numbers: prices are `f64` as in the Python reference: this is the research pass (a replay of stored ticks), not the live decision path of `breakout::tick`; equality with the numba kernels is bit by bit because every
//! expression keeps the order of the Python source. Times are `i64` ms from the event timestamps only.

#![allow(clippy::too_many_arguments, clippy::needless_range_loop)]

pub mod beforewall;
pub mod blow;
pub mod blowgate;
pub mod blowlist;
pub mod blowmoney;
pub mod book;
pub mod bybit;
pub mod cell;
pub mod coinban;
pub mod coinban_tables;
pub mod crossed;
pub mod drops;
pub mod engine;
pub mod explosion;
pub mod fillcap;
pub mod fillreal;
pub mod filter;
pub mod grid;
pub mod gridrun;
pub mod io;
pub mod keep;
pub mod lagtake;
pub mod liquidity;
pub mod macd;
pub mod macd_events;
pub mod markgate;
pub mod marks;
pub mod msgs;
pub mod newhighs;
pub mod openint;
pub mod otherex;
pub mod rank;
pub mod retune;
pub mod riskexit;
pub mod run;
pub mod scan;
pub mod secondorder;
pub mod stickend;
pub mod tape;
pub mod walk;
pub mod whoblow;
pub mod whoblow_read;

#[cfg(test)]
mod blow_tests;
#[cfg(test)]
mod coinban_tests;
#[cfg(test)]
mod extras_tests;
#[cfg(test)]
mod fillcap_tests;
#[cfg(test)]
mod fillreal_tests;
#[cfg(test)]
mod keep_tests;
#[cfg(test)]
mod liquidity_tests;
#[cfg(test)]
mod macd_bar_tests;
#[cfg(test)]
mod macd_event_tests;
#[cfg(test)]
mod macd_peak_tests;
#[cfg(test)]
mod macd_ref;
#[cfg(test)]
mod macd_shared_tests;
#[cfg(test)]
mod macd_state_tests;
#[cfg(test)]
mod macd_tests;
#[cfg(test)]
mod macd_two_tests;
#[cfg(test)]
mod markgate_tests;
#[cfg(test)]
mod marks_tests;
#[cfg(test)]
mod riskexit_tests;
#[cfg(test)]
mod standing_tests;
#[cfg(test)]
mod stopfill_tests;
#[cfg(test)]
mod stoplevel_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod whoblow_tests;

/// Hours of the stored window (`levers.NH` = `(DAY1 - DAY0 + 1) * 24`): the length of a coin's hour-rank row.
pub const NH: usize = 8_088;
