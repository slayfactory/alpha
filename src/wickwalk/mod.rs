//! TK-1125: the stack walker of the wick research in Rust (port of `tools/p42/tk1125/wick_r5_kernel.py` `stack_walk` / `centre_tau`, `coin_fit.grid_filter`, `wick_p3_kernel.mtm_add` / `drawdown`).
//!
//! Owner: «а зачем так долго?» · «на питон?)» · «в че с растом?)» · «И почему 3 часа это быстро?» · «я писал всё в раст».
//! The Python run re-decoded the month's tape and re-built the 1-s grid on every run (1 300 – 1 615 s for one base × one phase × 89 cells). Here the tape slice and the grid of every window are decoded ONCE into a cache
//! (`cache.rs`); a new exit cell is then one more `stack_walk` over the cached prints.
//!
//! Layers (the first three do not know a file format, so an entry engine or a null can call them with its own fills):
//! * `kernel` — `grid_filter`, `centre_tau`, `tick_round`, `stack_walk` (the per-window walker over a list of [`kernel::Fill`]), `deepest_rung`;
//! * `tape` — the tick-store slicer with the Python rules of `coin_fit.CoinTape.slice` (days 12.12.2025 – 13.11.2026 only, the `ok` flag), `tick_of`;
//! * `month` — the month of a pass (`Month`, `--month FIRST:LAST`); the fills file carries it, the walker reads it from there;
//! * `mtm` — the 1-s marks and the drawdown of the P3 kernel (the M rows of a run);
//! * `cache` — the per-window cache file (prints from the first fill, the 1-s `y` / `c` / `sigma` of the grid);
//! * `io` — the flat input (fills and cells as TSV, written by `tools/p42/tk1125/wick_walk_export.py`) and the flat output (`f64` matrices);
//! * `coin` — the coin levers (trade stop, stop list, shortlist) as a causal gate the walker consults at every entry (`stack_walk_gate`; no gate = the walker as it was);
//! * `blocknull` — the block null of the coin levers: random coin-periods of the lever's own shape, over the stored rows of the base cell (`alpha-wick blocknull`);
//! * `run` — the two drivers: `build_cache`, `walk` (one or several fills files over one resident cache);
//! * `agg` — the table of a walk per cell: money, share exited, largest drawdown realised and at 1-s marks, in % (the CSV of `alpha-wick agg`);
//! * `selnull` — the MTM selection null of a cell pair: refuse `n` random fills of the base cell (`n` = what the test cell removes), re-walk, the largest MTM drawdown of every draw (`alpha-wick selnull`);
//! * `sizenull` — the nulls of the size-lever cells (permutation of the multipliers, random cut at the same count per coin), one draw over all the runs (`alpha-wick sizenull`);
//! * `sizeinputs` — the two causal inputs of the size levers from month B: the cut capital per coin (B's capital file, the median of it for a coin B lacks) and the NATR size constant K per base (`alpha-wick sizeinputs`);
//! * `sizelabels` — what reads the walk of the size-lever cells: the counts of a cell from the walk's own files (`alpha-wick sizecounts`), the label of every cell by the pre-registered rule (`alpha-wick sizelabels`), the multiplier ranges (`alpha-wick sizemult`);
//! * `capital` — the one capital per coin of a set of runs (the most `ctrl-live` positions open at one instant, the maximum over the parts, × 500 $; the coins with no capital counted): `alpha-wick capital`;
//! * `percoin` — the per-coin protocol, COUNTS ONLY (no walk, no dd, no money): step 0a (the S counts of the stored walks per coin, how-3, same-price pairs) and step 0b (the blind check by entry fills over earlier months): `alpha-wick percoin step0 | blind`;
//! * `reading` — the thesis counts a / b / c and the label L0 – L4 of the second month (R7), decided by code from the walker runs of three cells and the MTM selection null: `alpha-wick reading`;
//! * `position` — the `onepos` mode: the fills of a window walked as the adds of ONE net position of the coin with one exit order at the live centre (the owner's «Центр, как сейчас»), the position's marks and the exit order messages;
//! * `exitarith` — the arithmetic of the candidate tests T1 – T3 on the stored lot rows: the T1 return count, the lots removed by «no more adds» (`alpha-wick exitaudit`, В-345, critic F1 / F3);
//! * `exitcarry` — T1 without an exit time-out: a position that never reaches the floor in its window is carried over the coin's later windows (open mark-to-market), and the R1′ delayed-centre control (critic N2);
//! * `exitt1` — the T1 runner: the T1 cells' rows with the carry of the never-returning positions, the money change against the base, the R1′ control (`alpha-wick exitt1`, В-345);
//! * `exitdepth` — the descriptive count of the depth-stop grid (how many carried legs / base positions reach each adverse depth; no money, no walk): `alpha-wick exitdepth`, В-345, spec `kb/task/TK-1125/exit-depth-stop/SPEC.md`;
//! * `exitfire` — the descriptive count of the fires of a depth stop on T1's carried legs, at the base close and after it, read in the pass of `exittape` (`alpha-wick exittape --depths`; critic AMEND of the spec: no stop money, no grid);
//! * `exittape` — the raw-tape read of the T1 positions the cache cannot judge (open, lifted by a later centre, crossed in a gap): the first floor print, the cache's booking against it, the mark at the month end (`alpha-wick exittape`, В-345, critic F4);
//! * `exitr1p` — the R1′ control of `exitt1` redrawn with its carried legs walked on the raw tick store (`alpha-wick exitr1p`, В-345, critic F4 c); `exitmae` — the worst drawdown of a carried position in time (`alpha-wick exitmae`); `exitworst` — the worst-mark split of the tape gain and the month tables of README § 6.9 (`alpha-wick exitworst`);
//! * `exitwin` — the window-level lot arithmetic («rest of the window», T4 refusals) with R1 / R4 draws (critic N1);
//! * `exitaudit` — descriptive counts over the stored one-position walks (exit below the average entry, fall from the first fill, distance from the Kalman centre, coin character), no walk (`alpha-wick exitaudit`, В-345);
//! * `onecmp` — `ctrl-live` against its `onepos` twin on one walk, per fill and per coin (`alpha-wick onecmp`);
//! * `audit` — the count over the stored `ctrl-live` rows of whether the fills of one stack exit at one print and price (`alpha-wick e0audit`, the owner's «Центр, как сейчас»);
//! * `retunebook` / `retunesens` / `retunesel` / `retunereport` — the reducer of the retune grid (TK-1125, spec `kb/task/TK-1125/retune/SPEC.md` § 4.4 item 4): the block book of the driver (`book-schema.md`) and the calendar-month rows composed from it, the sensitivity of the score to every axis, the score S with the admission guards (a) – (h), the seed score, the plateau, the ring and the leave-one-month-out, the report (`alpha-wick retune-report`);
//! * `tables` — the tables of a set of base-phase runs (money in % of the same base and phase with no exit, the largest drawdown in % of the coin's capital, the share of fills stopped): `alpha-wick tables`.
//!
//! Numbers: prices, sizes and fees are `f64`, as in the Python reference: this is the research walker (a read of stored fills over a replayed tape), not the live decision path of `breakout::tick`, and the equality
//! with the numba kernel is bit by bit only when the same IEEE operations are done in the same order. Every expression of `stack_walk` keeps the order of the Python source. The tape itself is integer (`i64` ms, `i64` price ×1e8
//! until the one division by 1e8 that the Python makes too).

#![allow(
    clippy::needless_range_loop,
    clippy::too_many_arguments,
    clippy::too_many_lines,
    clippy::identity_op,
    clippy::float_cmp,
    clippy::type_complexity
)]

pub mod agg;
pub mod audit;
pub mod blocknull;
pub mod cache;
pub mod calmonth;
pub mod capital;
pub mod coin;
pub mod episodes;
pub mod equity;
pub mod exitarith;
pub mod exitaudit;
pub mod exitcarry;
pub mod exitdepth;
pub mod exitfire;
pub mod exitmae;
pub mod exitr1p;
pub mod exitt1;
pub mod exittape;
pub mod exitwin;
pub mod exitworst;
pub mod fastcmp;
pub mod io;
pub mod kernel;
pub mod latency;
pub mod month;
pub mod mtm;
pub mod num;
pub mod onecmp;
pub mod percoin;
pub mod percoineq;
pub mod percoinfit;
pub mod percoinrun;
pub mod position;
pub mod reading;
pub mod regimechecks;
pub mod regimechoice;
pub mod regimeepisodes;
pub mod regimelabels;
pub mod regimenull;
pub mod regimer4;
pub mod regimer4pair;
pub mod regimeshift;
pub mod retunebook;
pub mod retunereport;
pub mod retunesel;
pub mod retunesens;
pub mod run;
pub mod selnull;
pub mod sizeinputs;
pub mod sizelabels;
pub mod sizenull;
pub mod tables;
pub mod tape;

#[cfg(test)]
mod calmonth_tests;
#[cfg(test)]
mod coin_tests;
#[cfg(test)]
mod exitaudit_tests;
#[cfg(test)]
mod exitdepth_tests;
#[cfg(test)]
mod exitfire_tests;
#[cfg(test)]
mod exitr1p_tests;
#[cfg(test)]
mod exitt1_tests;
#[cfg(test)]
mod exittape_tests;
#[cfg(test)]
mod exitworst_tests;
#[cfg(test)]
mod percoin_tests;
#[cfg(test)]
mod percoinrun_tests;
#[cfg(test)]
mod position_tests;
#[cfg(test)]
mod regimechecks_tests;
#[cfg(test)]
mod regimechoice_tests;
#[cfg(test)]
mod regimeepisodes_tests;
#[cfg(test)]
mod regimenull_tests;
#[cfg(test)]
mod regimer4_tests;
#[cfg(test)]
mod regimer4pair_tests;
#[cfg(test)]
mod retune_tests;
#[cfg(test)]
mod sizelabels_tests;
#[cfg(test)]
mod tests;
