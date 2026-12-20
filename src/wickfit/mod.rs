//! TK-1125: the per-coin fit inputs of the wick strategy in Rust (rule В-339, `kb/decision/В-339.md`: all computing code is Rust, Python glue only).
//! Ports `tools/p42/tk1125/coin_fit.py` (`known_mask`, `ladder_of`), `setups.py` (`coin_bars` / `bar_events` NATR) and the parts of `levers.py` that `wick_r5.py`, `wick_p5.py` and `wick_p5d.py` call
//! (`coin_series`, `rank_table`, `second_arrays`, `gate_masks`, `predict_class`, `SELECTORS`, the return flags of a wick).
//!
//! Owner: «я не писал переделываем в раст. я писал всё в раст» · «у нас же упор на скорость. и прямое указание языка. в чем проблема?» · «ну делай хули».
//!
//! What is NOT here, and why:
//! * the Kalman centre (`grid_filter`), the centre with memory (`centre_tau`), `tick_of`, the tape slicer — the stack walker already holds them (`wickwalk::kernel` / `wickwalk::tape`, branch `t3/stack-walker-rust-port`);
//!   a copy here would be a second place to keep equal, so the walker's is the one;
//! * `levers.grid_filter2`, `machines2`, `exit_trade2`, `build_windows`, `window_spans`, the lever table `LEVERS` and the `coin_job` driver — no call site of the P5 runs reads them (see the card, section «Rust port — fit inputs»);
//! * the entry engines (`gen_r3`, `gen_candidates_r2`, `wb.burst_features`, `wb.rung_arrays`, `wb.coin_floor`, `wo.move_ranges`, `wo.gate_mask`) — group 2 of the port.
//!
//! The contract with the walker (`wickwalk::io`): the walker reads the fills file (TSV, `#meta` line, `natf` = the coin's NATR at the fill's decision second, `cap` = the coin's capital). [`io::rewrite_natf`] writes the same file with the
//! `natf` column recomputed from the minute store; every other byte of the file is kept. An entry engine takes the NATR series with [`natr::natr_at`], the gate and the arrays of a second with [`levers`].
//!
//! Numbers. Everything here is a FIT statistic or a gate over seconds, off the event path of the live engine: the minute-bar prices are the store's `i64` ×1e8 and become `f64` once, in the same division by 1e8 the Python makes
//! (`bars.rs`: TR / NATR / the 24-h volume are ratios and sums of those doubles, the same IEEE operations in the same order as numpy, so the result is bit for bit the Python's). Prices of the TAPE stay `i64` ×1e8
//! (`levers::second_arrays` returns the min / max of a second as `i64`, and [`levers::px`] is the one place where the Python's `pe8 / 1e8` is made again).

#![allow(clippy::needless_range_loop, clippy::too_many_arguments)]

pub mod bars;
pub mod events;
pub mod io;
pub mod levers;
pub mod natr;
pub mod regime;
pub mod regime_run;
pub mod regimeek;
pub mod regimefs;
pub mod regimeg;
pub mod regimek;
pub mod regimesource;
pub mod regimetwins;
pub mod sweep;
pub mod watch;

#[cfg(test)]
#[rustfmt::skip]
mod ref_data;
#[cfg(test)]
mod regime_tests;
#[cfg(test)]
mod regimeek_tests;
#[cfg(test)]
mod regimefs_tests;
#[cfg(test)]
mod regimeg_tests;
#[cfg(test)]
mod regimek_tests;
#[cfg(test)]
mod regimesource_tests;
#[cfg(test)]
mod regimetwins_tests;
#[cfg(test)]
mod tests;

/// `coin_fit.STEP`: the decision grid, ms.
pub const STEP: i64 = 1000;
/// `coin_fit.WARM`: ms of tape before the window start (the filter warm-up).
pub const WARM: i64 = 7_200_000;
/// `coin_fit.TIMEOUT`: ms after the entry.
pub const TIMEOUT: i64 = 600_000;
/// `coin_fit.KNOWN`: a burst is known at D when its last event + 20 min <= D.
pub const KNOWN: f64 = 1_200_000.0;
/// `coin_fit.QS`: the quantiles of the ladder.
pub const QS: [f64; 5] = [0.15, 0.30, 0.50, 0.70, 0.85];
/// `coin_fit.MINKNOWN`: bursts known at the decision a coin needs.
pub const MINKNOWN: usize = 5;
/// `setups.LOOK`: candles of the NATR window.
pub const LOOK: usize = 180;
/// `levers.HALF_BACK_S`: the last wick "returned" = half back within this many seconds.
pub const HALF_BACK_S: f64 = 10.0;
/// `levers.VOL_MIN`: $ quote volume of the trailing 24 h a coin needs to be on a watchlist.
pub const VOL_MIN: f64 = 1_000_000.0;
/// `setups.D`: minutes of a day.
pub const DM: usize = 1440;
/// `coin_fit.DAY0`: 2025-12-12 as an epoch day (the first seen day).
pub const DAY0: i64 = 20_434;
/// `coin_fit.DAY1`: 2026-11-13 as an epoch day (the last seen day; the day after is never read).
pub const DAY1: i64 = 20_770;
/// `levers.T0_MS`: the start of the first seen day, ms.
pub const T0_MS: i64 = DAY0 * 86_400_000;
/// The days of the seen window, `DAY1 - DAY0 + 1`, as a count (the compile-time check below ties it to the epoch days).
const DAYS: usize = 337;
const _: () = assert!(DAY1 - DAY0 + 1 == 337);
/// `levers.NH`: hours of the window.
pub const NH: usize = DAYS * 24;
/// `setups.NMIN`: minutes of the window.
pub const NMIN: usize = DAYS * DM;
/// Minutes of the working array: one more day in front for the NATR window (`setups.coin_bars`).
pub const NPOS: usize = (DAYS + 1) * DM;
/// The merged minute-bar store of the research (`levers.M42`).
pub const M42_ROOT: &str = "/data/bars/m42";
