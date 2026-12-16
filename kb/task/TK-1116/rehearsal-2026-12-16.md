# TK-1116 · morning rehearsal of the idea → answer planes: throughput first (16.12.2026)

Owner words: «ну пока ключевое это начать чето новое и что бы это новое неизвестное на пробоя было тоже быстрое очень» · «поставим что то считаться проверим как это быстро, если например другую плоскоть берем незнакомую» · «нужно не в секундах а в пропускной способности у нас же бенчмарка» · «меня интересует сперва пропускная способность».

A speed clock only. No trading conclusion is read from the answers (the answer tables print in-sample best rows; they are not quoted here). Labels: «измерено» = a wall printed by the lane or a count in the stage log; «модель» = counted from measured walls; «догадка» = a reason not tested. Status: rows 1, 4, 5 measured (this file); rows 8 and 9 are not yet run (section 5).

## 1. Throughput table (measured, srv, master binary, 16 windows, 1 944 signals, 8 threads)

One «variant» here = one idea = one feature column (rows 1, 5) or one stake weight with its 19 shuffled placebo copies (row 4). In engine units one idea of rows 1 and 5 is 6 mask cells (3 quantiles × 2 sides) × 10 368 variants (5 184 exit configs × 2 portfolio) = 62 208 engine variants; one idea of row 4 is 20 weights × 10 368 = 207 360 engine variants.

| row · plane | variants (ideas) per hour, batched | marginal s per extra variant | single-variant latency, save → answer | bottleneck |
|---|---|---|---|---|
| 1 · filter column (`idea.sh`, mask) | **3 040** (batch 20, 23.7 s); 3 410 (batch 100, 105.6 s); 1 550 (batch 5, 11.6 s) | **0.80** (5 → 20), 1.02 (20 → 100, of which 0.21 is the author's own Python loop in the 100-column file) | **8.4 s** (8.77, 8.09) | the sweep stage: engine grid walk 0.37 s an idea + the nulls 0.35 s an idea; a fixed floor of about 7 s a call |
| 4 · stake weight (`PLAN=wt`, 19 placebo copies a weight) | **3 680** (batch 20, 19.6 s) · before the fix 647 (111.3 s) | **0.67** (after the fix) · 5.5 (before) | **6.8 s** (6.91, 6.66) | before: the plan step re-parsing the wide ftab file once per column (93.4 s of 111.3 s); after: the sweep stage (5.5–5.8 s) and the import (2.2–3.4 s) |
| 5 · feature from the cube (`CUBE=`, `pre`, `pre1s`, BTC) | **3 160** (batch 20, 22.8 s) | **0.81** | **7.4 s** (7.81, 6.90) | the sweep stage (17.2–17.5 s of 22.8 s), same as row 1; the cube read is 1.3–1.6 s of the feature step for 20 columns |
| 8 · level by a new phase-1 key value (`build_set.sh`) | not measured in this run · earlier measurement 328.8 s a value = 11 a hour | not measured | not measured | the table build (phase 1 + tables) — section 5 |
| 9 · level or trigger as a five-column list (`SIGLIST=`) | not measured in this run · «модель» 5–12 min a list = 5–12 a hour | not measured | not measured | the tables of the list — section 5 |

Reading the table: every batched column of the three measured planes sits at 3 000–3 700 ideas an hour, 0.7–0.8 s an idea; a single idea costs 7–8 s because a call has a floor of about 7 s (setup 0.4, import 1.3–2.5, sweep floor 3.7–5.5, answer 0.5). A first-ever call of each plane (the single variants, run before their repeats) was not slower than its repeat by more than 1 s.

Same-minute repeats (rows of `rehearsal-stages-2026-12-16.tsv`): single r1 8.77 / 8.09, r4 6.91 / 6.66 (fixed code), r5 7.81 / 6.90; batch-20 r1 25.21 / 22.09, r4 20.25 / 18.85 (fixed code), r5 22.92 / 22.61. The repeats differ by 1–13 %; the figures above are their means.

## 2. Against the engine benchmark (the ladder of `kb/task/TK-1108.md`, «измерено» there, 16 windows, 8 threads, evaluation phase)

| reference | value | unit |
|---|---|---|
| exit-bound spec E, rung 12 final (5 184 exit configs × 2 portfolio, one entry set) | 6.8e3–8.4e3 exit configs/s wall, 0.60 ms CPU per exit config | ≈ 1.4e4–1.7e4 variants/s |
| portfolio-axis spec A (559 872 variants), rung 6 | 2.3e6 | variants/s |
| portfolio-axis spec C (3.98e8 variants), rung 8 | 3.5e8–3.8e8 | variants/s |
| **lane, grid walk only** (the engine's own «sweep wall»), row 1 batch 100 | 6.23e6 variants in 36.3–38.7 s | **1.6e5–1.7e5 variants/s** = 8.3e4 (exit config × entry)/s |
| lane, grid walk only, row 1 / row 5 batch 20 | 1.16e6–1.20e6 variants in 7.1–8.1 s | 1.4e5–1.6e5 variants/s |
| **lane, end to end** (save → answer, nulls included), row 1 batch 100 | 6.23e6 variants in 105.6 s | **5.9e4 variants/s** (2.1e8 an hour) |
| lane, end to end, row 4 batch 20 | 4.16e6 variants in 19.6 s | 2.1e5 variants/s |

Where each plane sits: the mask planes (1 and 5) run the grid at about 1.6e5 variants/s, about 10× the exit-bound bench per exit config and 14–2 200× below the portfolio-axis benches. The reason it is not the portfolio-axis figure: a mask cell is a different signal subset, so its boxes are new walks (3.5e6 boxes for 6.2e6 variants in batch 100), where a portfolio key is a free merge. Why it is above the exit-bound bench per exit config: «догадка» — the lot results are shared across the mask cells by the run-wide result table and a mask keeps only 25–75 % of the signals; not tested. The end-to-end figure is a third lower than the grid walk because the nulls (sign-flip and same-count signal null, 400 draws each) cost as much as the walk: batch 100, 36.3 s of 105.6 s with `NO_NULL=1` removed (69.2 s); batch 20, 9.1 s of 23.7 s (14.6 s with `NO_NULL=1`).

## 3. What was run (commands, measured)

Binary: master `490bd7f0e`, built on srv for this rehearsal (`CHECK_HOST=srv BIN_OUT=/data/tk1116/reh/alpha-m490 bash tools/vps-check.sh <tree> binrel`, 2 min 10 s, release, plain — not the PGO binary; md5 `53710771795373e62809ad1fac6690a1`). Set `u16` (16 windows, 1 944 signals, tables `/data/tk1115/sets/u16`, native columns `pre_atr1m_bps`, `pre_flow15_kusd`), cube `/data/tk1116/cube/u16` (the rows_key of the cube equals the tables': every one of the 1 944 rows was found). Wrapper `/data/tk1116/reh/run_one.sh <label> <feature> [VAR=…]` sets `SET=u16 BIN=… WORKROOT=/data/tk1116/reh/work THREADS=8 PRIORITY=speed` and calls `tools/p42/tk1115/idea.sh` under `systemd-run`; features in `/data/tk1116/reh/feat/` (one-off files, not in the branch), logs in `/data/tk1116/reh/logs/`, stage table `rehearsal-stages-2026-12-16.tsv` beside this file.

Step 1 — warm (`/data/tk1116/reh/warm.sh`, «измерено»): tables 0.70 s (already in the page cache), **cube 40.64 s cold** (9.6 GB on disk, 0.24 GB/s), second pass of the tables 0.56 s, second pass of the `pre*`/`pre1s*`/`rows` files a feature reads 0.25 s. The `path` and index files (9 of the 9.6 GB) are read only by exit-side features.

Step 2 — the clocks (each fresh code; the tag of a run is the hash of its feature file):

| row | command | variants | save → answer | stages (setup / feature / import / plan / sweep / answer, s) | engine grid |
|---|---|---|---|---|---|
| 1 single | `idea.sh rh1_one.py` | 1 column (flow of 15 min divided by 1 + the crowd of the last 30 min) | 8.77 s, repeat 8.09 s | 0.39 / 0.36 / 1.58 / 0.40 / 5.50 / 0.51 | 7 entries, 72 576 variants, 1.14 s |
| 1 batch 5 | `idea.sh rh1_b5.py` | 5 columns | 11.60 s | 0.49 / 1.30 / 1.93 / 0.30 / 6.88 / 0.68 | 31 entries, 0.32e6, 2.09 s |
| 1 batch 20 | `idea.sh rh1_b20.py` | 20 columns (logs, ratios, hour / day, coin history, rank, crowd, z-scores of the native columns; earlier rows only; the prefix probe of every run: 0 findings) | 25.21 s, repeat 22.09 s; `NO_NULL=1` 14.58 s | 0.49 / 1.56 / 1.97 / 0.83 / 18.98 / 1.36 | 112 entries, 1.16e6, 8.08 s |
| 1 batch 100 | `idea.sh rh1_b100.py` | 100 columns (ATR against the median of the earlier signals of the last k × 10 min, k = 1..100) | 105.55 s; `NO_NULL=1` 69.22 s | 0.44 / 18.42 / 3.74 / 1.14 / 75.42 / 6.38 | 601 entries, 6.23e6, 38.66 s |
| 4 single | `PLAN=wt idea.sh rh4_one.py` | 1 weight + 19 copies | 6.91 s; fixed code 6.66 s | 0.44 / 0.45 / 1.80 / 0.79 / 2.85 / 0.56 | 21 weights, 0.22e6, 0.59 s |
| 4 batch 20 | `PLAN=wt idea.sh rh4_b20.py` | 20 weights (`clip(k/atr)` ×6, flow ×4, hour patterns ×5, minimum / geometric mean, rank, crowd, sqrt) + 380 copies | **111.29 s** (old code), **20.25 s / 18.85 s** (fixed code) | old 0.40 / 2.58 / 2.59 / **93.36** / 8.14 / 4.21 · fixed 0.45 / 2.90 / 3.37 / 3.79 / 5.81 / 3.91 | 401 weights, 4.16e6, 4.21 s old, 3.10 s fixed |
| 5 single | `CUBE=… idea.sh rh5_one.py` | 1 column (share of down-ticks of the last 120 s, from `pre1s`) | 7.81 s, repeat 6.90 s | 0.40 / 0.46 / 2.39 / 0.29 / 3.85 / 0.41 | 7 entries, 72 576, 0.92 s |
| 5 batch 20 | `CUBE=… idea.sh rh5_b20.py` | 20 columns (1-min buy share ×3, flow acceleration, realized volatility, range, drift, trade count, BTC 15 min and 240 min, ten 1-s features from `pre1s`: buy share, count, volatility, range, silence, move, peak sell, flow, down-ticks, last gap) | 22.92 s, repeat 22.61 s | 0.42 / 1.63 / 1.40 / 0.91 / 17.16 / 1.39 | 116 entries, 1.20e6, 7.42 s |

Lock wait (the engine lock `/data/p42-engine.lock`, `PRIORITY=speed`, printed by the lane apart from the clock): **0.04–0.07 s on all 17 runs** — the lock was free (the family-null executor yielded, no job was running). srv load before a run 0.4–4.9 (1-minute figure), engine idle share of the 8 threads 8–25 %.

## 4. What was slow, why, and the next lever

1. **Row 4 batch, 111.3 s → 19.6 s (fixed).** The plan step of `idea_lib.py` called `read_import_values` once per weight column, and each call re-parsed every window's ftab text file; the file holds the 20 weights and their 380 copies, so the work grew with the square of the column count (93.4 s for 401 columns × 16 windows). Fix: parse each window's file once (`read_ftab_text_cached`, 15 lines in `tools/p42/tk1115/idea_lib.py`). Proof of no change: `plan.json`, `entries.txt`, `spec.txt` of the old and the fixed run are byte-equal and the answer table is equal except the printed sweep wall; the touched module's tests (`test_idea.py`) 18 passed. The mask planes were not affected (plan 0.3–1.1 s). Next lever on row 4: the 380 copies add 1–2 s of import, 3 s of plan and 3–4 s of answer; `WT_CTRL` below 19 shortens it but changes the placebo, so it stays the author's call.
2. **The nulls are a third of every call.** Single: about 3 s of the 3.7–5.5 s sweep stage (the grid walk is 0.6–1.1 s); batch 20: 9–10 s of 17–19 s; batch 100: 36 s of 75 s. `NO_NULL=1` removes them (row 1: 23.7 → 14.6 s at 20, 105.6 → 69.2 s at 100) for a screening pass; a cheaper null (fewer draws, or the draws inside the grid walk) is the lever that moves the marginal second per idea.
3. **The floor of about 7 s a call** (import 1.3–2.5 s: one process per window, 16 of them; the sweep floor 3.7–5.5 s; setup 0.4 s; answer 0.5 s). The batch is the lever that exists today: 20 ideas pay the floor once. A resident engine would remove the import process starts («догадка», not built).
4. **User code can be the batch's slowest step.** The 100-column file spent 18.4 s in its own Python loop (0.2 s a column); the lane's Rust snippet path (`feature.rs`) or a numpy rewrite is the author's lever.
5. **Cold cube.** 40.6 s once for 9.6 GB; a pre-signal feature needs only 0.35 GB of it (0.25 s when warm), so a part read (`pre*`, `pre1s*`, `rows.bin`) would cost about 1.5 s cold («модель» from 0.24 GB/s) — not built.
6. **No row is over 60 s for a batch of 20** after the fix; the batch of 100 of row 1 is 105.6 s with 18.4 s of it the author's loop and 36 s the nulls.

## 5. Rows 8 and 9 — not yet measured

Plan for the resumed part (owner: throughput, 2–3 values / lists a row): row 8 — build 2–3 new key values with `build_set.sh` (a base line with `d`, `tau` or `n_bounce` changed to values never run; each build is phase 1 + tables + native columns, the engine lock held by phase 1), then one lane call on each new set; report variants (key values) an hour and the marginal seconds a value against the earlier 328.8 s. Row 9 — 2–3 new lists written by new code over the phase-1 candidate dump (`/data/tk1115ll/dump16/lists`, 1 944 rows; the input a list needs today — a level found by a scan of all coins needs the bar panel, not built): a round-number snap of the level price, a trigger delayed by a confirmation time, one signal a coin a day; each `SIGLIST=<dir> idea.sh <feature>` (list → tables → answer), reporting lists an hour and the marginal seconds a list.

Compare when measured: the 328.8 s of row 8 is 11 values an hour against 3 000–3 700 ideas an hour of a feature column, a gap of 270–340×; the engine benchmark does not reach this plane at all (it starts from a built table).

## 6. Attack on the result (what was not checked)

- Quiet server: load 0.4–4.9 and a free lock; the morning figure with the family-null executor running beside would be higher (the earlier measured lock wait was 28.8 s). Not repeated under load.
- «Fresh» means fresh code and a fresh tag; the ideas are ordinary transforms of two native columns and the cube, not a claim that nobody ran them. The signal set is one (1 944 rows, 16 windows, short side); the table walls grow with the row count.
- Two repeats a cell for singles and batch 20, one for batch 5 and 100: the 1–13 % spread of the repeats is the noise floor; the marginal second is read from two to four batch sizes and agrees (0.79, 0.80, 1.02 with 0.21 of it the 100-column file's loop).
- The engine and the nulls were not profiled this run; the split of the sweep stage is the difference between the stage wall and the engine's printed grid wall, and `NO_NULL=1` runs.
- The plain build, not the PGO binary, was used; the figures are an upper bound for a PGO run («не посчитано»).
- Row 5 was timed through the lane (`CUBE=`); the equality of cube columns against the producer's was proven by part K (16 of 16 windows) and was not repeated.
- The answers' content was not read for any trading meaning.

## Development

- **What works and why.** Batching works: one lane call pays a floor of about 7 s and then about 0.8 s an idea in all three planes (a column, a weight, a cube feature), because the columns share the import, the tables and the grid walk. The cube plane costs the same as the native-column plane once the cube is warm; the 1-s bins (`pre1s`) are as cheap as the 1-min bars.
- **Next, in order.** (1) Land the `CUBE=` wiring and the ftab cache with the rest of the lane. (2) Measure rows 8 and 9 as above. (3) Make the nulls cheaper or optional by plane (a screening pass with `NO_NULL=1`, the nulls only on the top rows). (4) Resident engine for the import floor.
- **Outsiders kept alive.** `WT_CTRL` below 19 for a screening pass of weights; a part read of the cube for a cold start; the Rust snippet path for heavy feature loops; the PGO binary for the grid walk.
