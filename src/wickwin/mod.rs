//! TK-1125 month C: the armed windows of the wick strategy in Rust (rule В-339, `kb/decision/В-339.md`: all computing code is Rust, Python glue only).
//! Ports `tools/p42/tk1125/levers.py` `build_windows` + `coin_job` (the windows, their statuses, the base money of the burst windows), `levers_agg.decide` / `coin_fit_agg.choose` (the stand-aside decision),
//! `wick_only.stage_frozen` (`frozen.npz`) and the critic's `skipw.py` (`skipped.npz`), so that `tools/p42/tk1125/wick_entry_export.py ctx` can cut a context for any month the tick store holds.
//!
//! Owner: «а че ноябрь есть декабря нет» · «я не писал переделываем в раст. я писал всё в раст».
//!
//! What is here and what is not:
//! * the day range is a parameter (`windows::Span`): the stored A / B run is `2025-12-12 .. 2026-11-13` (the Python `coin_fit.DAY1` asserts «< 14.11.2026»), month C needs the days to 2026-12-13; the hour count of the rank rows,
//!   the first instant and the last instant a window may end follow from it;
//! * only the BASE lever of the ladder kernel is ported (`kernel`): the stand-aside decision reads the base money of the burst windows and nothing else (`levers_agg.h_money(...)[0]`); the 44 other levers of `levers.LEVERS`
//!   and the other 9 selector runs of `levers.RUNS` are not (their only effect on `frozen.npz` is the status 3 of a window whose fills overflow the 400 000-row buffer in ANY of the 145 runs — no such window is in the stored A / B
//!   shards, and the base run here checks the same buffer);
//! * the inputs are flat files (`io`): the stored A / B inputs are written by `wickwin_inputs.py inputs`, month C's by the Rust stages that build bursts, events and bars.
//!
//! Numbers: a window time is an `f64` of an integer ms (exact), prices are `f64` as in the Python reference, and every expression keeps the order of the Python source, so a fill is the numba kernel's bit for bit.

#![allow(
    clippy::needless_range_loop,
    clippy::too_many_arguments,
    clippy::too_many_lines,
    clippy::float_cmp,
    clippy::type_complexity
)]

pub mod counts;
pub mod ctx;
pub mod decide;
pub mod io;
pub mod kernel;
pub mod run;
pub mod tape;
pub mod watch;
pub mod windows;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_counts;
#[cfg(test)]
mod tests_ctx;
#[cfg(test)]
mod tests_ref;
