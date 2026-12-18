# TK-1125 — the wick nulls and per-coin metrics in Rust (executor, 18.12.2026; branch `t3/tk1125-wicknull-rust-port`)

Owner words: «я не писал переделываем в раст. я писал всё в раст» · «у нас же упор на скорость. и прямое указание языка. в чем проблема?» · «ну делай хули» · and, relayed 18.12: «нельзя просто взять и написать нужно соблюдать конвенцию скорости» (В-324: throughput = variants a second, with its three parts — variants, wall s, cores; the Python base first, then the Rust rate).

Status: DONE (second executor, 18.12.2026). The port runs on the stored P5b / P7b / P9 runs on srv: equal to the Python (verdict mismatches 0, numbers within the rounding of the stored csv and 9.1e-13 of the Python at full precision), 46 times faster on the wall of the whole money-matched pass. Tables, logs and the numbers are in `kb/task/TK-1125/data/rust-nulls/` (`run2.log` is the Python base and the first Rust timings, `run3.log` the final binary after the clippy refactor — its tables are byte-equal to run2's; `run1.log` is the first run, whose only red line, «k of n phases» of P7b / P9, was the missing phase-prefix strip of the k key, fixed in the same branch).

## Result (srv, 8 cores, exclusive engine lock, `tools/p42/tk1125/wick_null_srv.sh`)

* **Equality** (`wick_null_compare.py`, `data/rust-nulls/<run>/compare.log`):
  * P5b, 712 cells (8 base-phases x 89): against the stored 4-decimal csv max abs diff 4.997e-5 over 37 numeric columns (the rounding is 5e-5); against the Python at full precision (`wick_null_pyref.py`, 712 rows) max abs diff 9.095e-13 over 21 columns (ten of them exactly 0); verdict columns (low_i, low_ii, lower, eps_above_p95, money_below_p5, sel_i, sel_ii, selective, sel_dd) 0 mismatches of 712 rows each; «k of 4 phases» 0 mismatches over 5 columns x 178 cells.
  * P7b: 2 644 null rows, 0 stored rows missing, max abs diff 4.999e-5 (q, obs, p5, p50, p95), share 0 exactly; «k of n phases» 153 cell x column pairs, 0 mismatches.
  * P9: 584 null rows, 0 missing, max abs diff 4.994e-5, share 0 exactly; «k of n» 65 pairs, 0 mismatches.
  * `cargo test wicknull` 11 passed and `clippy -D warnings` clean on srv, final head (the 8 of the first executor + flat queue independent of chunk / threads / task mix + sorted-set share equal to the naive count + the phase strip).
* **Speed convention (В-324)**: a variant = one null draw (one thinned list -> its 8 statistics). The money-matched pass of P5b asks 8 base-phases x (89 cells + 2 share-nulls) x 1 000 = 728 000 draws; the Rust draws 577 000 of them (561 distinct money q + 16 share-nulls per 8 base-phases; two cells with the same q share a set), the same tables come out.

  | | variants | wall | cores | v/s | CPU s (user+sys) |
  |---|---|---|---|---|---|
  | Python, 8 processes (`wick_null_pyref.py`) | 728 000 | 177.0 (null seconds per process 152-162) | 8 | 4 113 | 1 345 |
  | Rust before (`79532b36a`: threads spawned per null set, serial plan and sorts), null stage | 728 000 | 11.9 / 12.4 | 8 | 58 700-61 200 | 56-57 |
  | Rust flat queue (this branch), null stage, 3 runs before the clippy refactor | 728 000 | 3.93 / 4.04 / 4.13 | 8 | 176 000-185 000 | 27.3-27.4 |
  | Rust flat queue, FINAL binary (head of the branch), null stage, 4 runs (the first beside a neighbour's rustc) | 728 000 | 4.87 / 3.80 / 3.96 / 3.78 (median 3.88) | 8 | 187 600 at the median | 26.0-31.0 |
  | Rust flat queue, 1 thread | 728 000 | 23.1 | 1 | 31 500 | 23.1 |
  | Rust before, 1 thread | 728 000 | 49.0 | 1 | 14 900 | 49.0 |

  The first Python pass (364 s) ran beside three neighbour rust builds (load 5-13) and is not used; the second ran at load 3.4 with no build: `data/rust-nulls/run1.log` vs `run2.log`. The wall includes reading the input (0.3 s); the Rust metrics stage is 2.3-2.9 s more (`alpha-wicknull metrics`, 716 cells; the Python side has no separate number).
* **Rate: Python 728 000/177.0 s/8 cores = 4 113 v/s; Rust 728 000/3.88 s/8 cores = 187 600 v/s (46x; 577 000 distinct draws = 148 700 v/s); next bottleneck: the per-draw statistic (numpy-stream RNG of n numbers + the 8 tail statistics of one thinned list, 22.0 s of the 23.1 s on one thread, 3.3 s of the 4.0 s on 8 threads, scaling 6.7x of 8; plan 0.14 s, read 0.33 s, rows + write about 0.25 s). The thread scaling is the second one: 26.7 CPU s (user) on 8 threads against 22.5 s on one.**
* Stages in the stderr json line of `alpha-wicknull null`: `read_s`, `plan_s` (references and observed rows in parallel: 0.69 s in the first flat version, 0.14 s now), `draw_s` (the queue + each set's columns sorted once: the 89 cells of a base-phase read one sorted set), `compute_wall_s`, `wall_s`.

## What exists (state)

* `src/wicknull/` (`mod.rs`, `rng.rs`, `stats.rs`, `metrics.rs`, `nullstat.rs`, `io.rs`, `run.rs`, `tests.rs`) + `src/bin/alpha-wicknull.rs` + one line `pub mod wicknull;` in `src/lib.rs`.
  * `rng` — numpy's `default_rng(seed)` bit for bit (PCG64 over `SeedSequence`, `advance` = LCG jump-ahead): the null draws are the SAME numbers as Python's `rng.random(n) >= q` (seed 7); a draw starts at its own place of the stream, so threads do not change a number (test: 1, 4, 7 threads give equal draws).
  * `stats` — numpy's pairwise `np.sum`, `mean`, `std`, `median`, linear `percentile`, same order of operations.
  * `metrics` — `coin_metrics` (E1 set, % of the coin's capital), `book_dd`, `episode_spans`.
  * `nullstat` — (this branch) `null_draws_queue` = the flat queue: every (null set, 125-draw chunk) is one item of one atomic counter, `threads` workers on resident references, a chunk starts at stream place `advance(start x size)` so the numbers do not depend on chunk or thread count; `SortedSet` = the 8 columns of a set sorted once (percentiles + the share by `partition_point`); `par_map`; `Ref` (= `wick_p1r2_agg.Ref`), `Ref::stat` (the 8 tail statistics, with the excluded coin as in the repo version: `iuai < 0` keeps every coin), `null_draws` (episode / fill mode, threads over draws, buffers reused per thread: no allocation per draw), `summarise` (p5 / p50 / p95 and the share of draws at least as good; money `>=`, others `<=`).
  * `run` — (this branch) `run_jobs` in four stages: resolve, references + observed rows in parallel, q + distinct null sets, queue draws + sorted sets, then the rows in job order; the k-of-n key drops the exporter's `ph<P>|` prefix (`strip_phase`); `run_metrics` (per-coin table `per-coin.tsv` + per-cell `summary.tsv` + `units.txt` with every denominator named) and `run_jobs` (jobs file: `phase cell ref excl qkind qcell modes`; `qkind` = `share` / `share-guard` (P7b / P9: no null when q <= 1e-12) / `money` (P5b's money-matched q on the reference's ex-excluded money); `excl` = symbol / `-` / `@worst`; `qcell` = the cell whose fill count sets q (P5b: `ctrl-live`); draws are cached per (reference, excluded coin, q, mode), so the 89 cells of a base-phase share one share-null). Output `null.tsv` (the NL table), `verdict.tsv` (low_i, low_ii, lower, lower_tol (the 1e-12 margin of P7b / P9), low_dd, eps_above_p95, money_below_p5, money_above_p95, book_below_p5), `verdict-k.tsv` («beats the null at k of n phases»).
  * `io` — input `--in DIR` (`fills.f64` 11 columns, `m.f64`, `cells.txt`, `coins.tsv`) or the walker's own output `--walk DIR --fills F.tsv` (`rows.f64` 13 columns + `m.f64` + `cells.txt`, joined with the walker's fills TSV for `t_in`, `sd`, the symbol and the capital `cap`) — the format of `src/wickwalk/io.rs` on branch `t3/stack-walker-rust-port`, read with `git show`, not merged.
* Glue (Python, no computation): `tools/p42/tk1125/wick_null_export.py` (stored npz → `nullin/` + `jobs.tsv`, for p5b / p7b / p9), `wick_null_pyref.py` (the Python P5b null pass at full precision + its wall), `wick_null_compare.py` (Rust tables against the stored csv at 4 decimals and against the pyref at 1e-9; verdict columns and «k of 4 phases» counted).
* Tests (`wicknull::tests`, 8): numpy RNG / sums / percentiles, `coin_metrics`, `book_dd`, `Ref.stat`, 1 / 4 / 7-thread draws against numbers produced by the Python pass itself on a synthetic list (3 coins x 60 fills, `P1_NDRAW=40`), the jobs / verdict / k-of-n tables, `run_metrics`.
* Measured on the fixture (the first srv test run, 6 of 8 green; the two red ones were my expectations, not the code, and are corrected): the Rust `Ref.stat`, draws 0 and 39 and the p5 / p50 / p95 of both modes equal the Python values to 1e-12 relative.

## Deviations / notes

* `wick_g4_fillq.py` has no null code (its output goes through `wick_p5b_agg`'s null); nothing of it is ported here (its fill sizes are a tape computation: the walker's side).
* The srv copy `/data/tk1125/code-p5b/wick_p1r2_agg.py` hard-codes `k != UAI` in `ddu` (largest dd without the excluded coin); the repo version (and `code-p7b`, `code-p9`) uses `self.iuai`. Same number when the excluded coin is UAI (P5b); the Rust follows the repo version.
* Not ported (not nulls / metrics, stay in the agg glue): the dominance and pick columns of P5b, `n_stop` / `n_take` counts, `fills_after_a_stop`, the md / csv writers.
* The summary's episode sum is numpy's pairwise sum of the episode's slice (as `wick_p4_agg.episodes_full`); P7b / P9 summaries use `P1.episodes` (a running sum): the two differ in the last digit only on episodes of 8 or more fills.

## Next

1. Coordinator: land `t3/tk1125-wicknull-rust-port-2` (verifier first). The old branch `t3/tk1125-wicknull-rust-port` (first executor, head `79532b36a`) is an ancestor of this one.
2. Use: `alpha-wicknull null --in <nullin> --jobs <jobs.tsv> --out <dir> --threads 8` and `metrics`; the srv run script `tools/p42/tk1125/wick_null_srv.sh` (steps `export`, `rnull`, `rust`, `pyref`, `compare`; exclusive engine lock; copy of `tools/p42/tk1125` + `tools/p42/tk1054/engine-lock.sh` + `engine_lock.py` in `/data/tk1125/wicknull/code`, the binary in `/data/tk1125/wicknull/bin/`). The walker's own output (`--walk DIR --fills F.tsv`) is read by `io.rs`; since 18.12 it has run on a real walker output (the 47 stop cells x 8 base-phases, `--walks MANIFEST` + `--extra`, branch `t3/tk1125-stop-cell-nulls`): 32 rows of the shared cells equal P5b's table and its Python pass, 0 verdict mismatches (`kb/task/TK-1125/data/wick-only/g56-stops-rust/README.md`, «Nulls»).
3. Speed, if a campaign needs it: the per-draw statistic (see Rate) — the thinned list is rebuilt from a keep mask each draw; an incremental or sorted-by-exit pass could cut it, the gate stays the equality above.
