//! TK-1125: the wick nulls and the per-coin metrics in Rust (port of `tools/p42/tk1125/wick_e1_metrics.py` `coin_metrics`, `wick_p1r2_agg.py` `Ref` / `null_draws` / `book_dd` / `per_coin_table`,
//! `wick_p5b_agg.py`'s money-matched null and `wick_p7b_agg.py` / `wick_p9_agg.py`'s per-cell null and «lower at k of 4 phases» count).
//!
//! Owner (18.12, В-339): «я не писал переделываем в раст. я писал всё в раст» · «у нас же упор на скорость. и прямое указание языка. в чем проблема?».
//! The Python aggregators built a `Ref` and drew 1 000 thinned lists per cell and phase in numpy (6 – 12 min for one money-matched pass); here the references are built once, the draws run on threads over the SAME numbers
//! (`rng`: numpy's PCG64 over `SeedSequence(7)`, a draw starts at its own place of the stream, `stats`: numpy's pairwise sums and percentiles), so a table is the Python table up to the last digit the 4-decimal csv shows.
//!
//! Layers:
//! * `rng`      — numpy's `default_rng(seed)` bit for bit, `advance`;
//! * `stats`    — `np.sum` / `mean` / `std` / `median` / `percentile` with numpy's order of operations;
//! * `metrics`  — `coin_metrics` (the E1 metric set in % of the coin's capital), `book_dd`, the episodes;
//! * `nullstat` — the reference list, the eight tail statistics, the thinned draws on threads;
//! * `io`       — the flat input (the walker's output format or the same files written by the glue) and the TSV output;
//! * `run`      — the drivers: the per-coin / per-cell tables and the jobs (null, money-matched null, verdicts).
//!
//! Numbers are `f64` as in the Python reference: this is the research read of stored fills, not the live decision path of `breakout::tick`.

#![allow(
    clippy::needless_range_loop,
    clippy::too_many_lines,
    clippy::type_complexity,
    clippy::float_cmp
)]

pub mod io;
pub mod metrics;
pub mod nullstat;
pub mod rng;
pub mod run;
pub mod stats;

#[cfg(test)]
mod tests;

/// The position of one fill, $.
pub const POS: f64 = 500.0;
pub use crate::wickwalk::month::Month;
/// The default month of the TK-1125 passes (`--month`): 2026-10-14 00:00 UTC .. 2026-11-14 00:00 UTC (ms); the month of a run is `Run::month`.
pub const MS0: f64 = 1_791_936_000_000.0;
pub const MS1: f64 = 1_794_614_400_000.0;
/// GMT+4 days.
pub const GMT4: f64 = 4.0 * 3_600_000.0;
pub const DAY: f64 = 86_400_000.0;
