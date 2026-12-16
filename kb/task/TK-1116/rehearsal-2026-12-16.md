# TK-1116 · morning rehearsal of the idea → answer planes: throughput first (16.12.2026)

Owner words: «ну пока ключевое это начать чето новое и что бы это новое неизвестное на пробоя было тоже быстрое очень» · «поставим что то считаться проверим как это быстро, если например другую плоскоть берем незнакомую» · «нужно не в секундах а в пропускной способности у нас же бенчмарка» · «меня интересует сперва пропускная способность».

A speed clock only. No trading conclusion is read from the answers (the answer tables print in-sample best rows; they are not quoted here). Labels: «измерено» = a wall printed by the lane or a count in the stage log; «модель» = counted from measured walls; «догадка» = a reason not tested. Status: rows 1, 4, 5, 8 and 9 measured (rows 8 and 9 in section 5). Chronicle: L-1004.

## 1. Throughput table (measured, srv, master binary, 16 windows, 1 944 signals, 8 threads)

One «variant» here = one idea = one feature column (rows 1, 5) or one stake weight with its 19 shuffled placebo copies (row 4). In engine units one idea of rows 1 and 5 is 6 mask cells (3 quantiles × 2 sides) × 10 368 variants (5 184 exit configs × 2 portfolio) = 62 208 engine variants; one idea of row 4 is 20 weights × 10 368 = 207 360 engine variants.

| row · plane | variants (ideas) per hour, batched | marginal s per extra variant | single-variant latency, save → answer | bottleneck |
|---|---|---|---|---|
| 1 · filter column (`idea.sh`, mask) | **3 040** (batch 20, 23.7 s); 3 410 (batch 100, 105.6 s); 1 550 (batch 5, 11.6 s) | **0.80** (5 → 20), 1.02 (20 → 100, of which 0.21 is the author's own Python loop in the 100-column file) | **8.4 s** (8.77, 8.09) | the sweep stage: engine grid walk 0.37 s an idea + the nulls 0.35 s an idea; a fixed floor of about 7 s a call |
| 4 · stake weight (`PLAN=wt`, 19 placebo copies a weight) | **3 680** (batch 20, 19.6 s) · before the fix 647 (111.3 s) | **0.67** (after the fix) · 5.5 (before) | **6.8 s** (6.91, 6.66) | before: the plan step re-parsing the wide ftab file once per column (93.4 s of 111.3 s); after: the sweep stage (5.5–5.8 s) and the import (2.2–3.4 s) |
| 5 · feature from the cube (`CUBE=`, `pre`, `pre1s`, BTC) | **3 160** (batch 20, 22.8 s) | **0.81** | **7.4 s** (7.81, 6.90) | the sweep stage (17.2–17.5 s of 22.8 s), same as row 1; the cube read is 1.3–1.6 s of the feature step for 20 columns |
| 8 · level by a new phase-1 key value (`build_set.sh` + one lane call), 3 values one after another | **20 values/hour** (180.8 s a value: 198.8, 162.9, 180.7) · batch of 3 values in one table pass (tables + native columns, no answer): **39 values/hour** (273.9 s for 3) | **163–199 s** a value one after another (nothing shared); **≈ 51 s** an extra value inside a batch («модель»: (273.9 − 172.8) / 2) | **198.8 s** (the first value) | the lot tables of phase 1 (119–147 s of 154–191 s a build), then the native columns (35–43 s); the lane call is 7–8 s |
| 9 · level or trigger as a list (`SIGLIST=`, one command), 3 new lists + the old stream as a calibration | **25–57 lists/hour** for the three new lists (141.3, 84.6, 62.9 s; mean 96.3 s = 37/hour) · 20/hour at the full trade count (the old stream, 1 556 lots: 181.1 s) | **63–181 s** a list, one after another: about 55–60 s of floor + 0.07–0.1 s a trading lot («модель», 4 points) | **84.6 s** (round-number list, the first) | the tables of the list (96–98 % of the clock: 60–174 s of 63–181 s); the lane call 3–8 s |

Reading the table: every batched column of the three measured planes sits at 3 000–3 700 ideas an hour, 0.7–0.8 s an idea; a single idea costs 7–8 s because a call has a floor of about 7 s (setup 0.4, import 1.3–2.5, sweep floor 3.7–5.5, answer 0.5). A first-ever call of each plane (the single variants, run before their repeats) was not slower than its repeat by more than 1 s. Rows 8 and 9 are a different scale: a value or a list is a new table set, 1–3 minutes, 20–57 an hour; the feature columns on top of one table set are 3 000–3 700 an hour. One new level definition plus 100 columns on it is about 180 s + 105 s («модель» from the two measurements).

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

## 5. Rows 8 and 9 — measured (after the merge of master; the coordinator's «Lock is yours»: queue empty at every start, load 0.7–6.7)

Binary and machine as in section 3. Row 8: `build_set.sh` (phase 1 on a fresh key value, the signal cache cold, the engine lock per window, the native columns of the three families in parallel) then one lane call on the new set (`idea.sh rh1_one.py`, the same feature as row 1 single). Row 9: `SIGLIST=<dir> SET=<name> idea.sh rh1_one.py` — list → tables → native columns → answer in ONE command. Each row is run sequentially, nothing shared between values or lists. Commands (srv, `SETS_ROOT=/data/tk1116/reh/sets`, `BIN=/data/tk1116/reh/alpha-m490`): row 8 `THREADS=8 bash build_set.sh $BIN rh8_a rh8_a.base.txt` then `SET=rh8_a … idea.sh rh1_one.py` (chain `/data/tk1116/reh/chain8.sh`); row 9 `SIGLIST=/data/tk1116/reh/lists/oneday SET=rh9_oneday … idea.sh rh1_one.py` (chains `chain9.sh`, `chain9b.sh`); the batch lever `chain8b.sh` (three lines in one variants file, `batch_bench.sh … batch`) then `build_set.sh` over the existing batch directories for the native columns.

**Row 8 — three new key values of the base line `a tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.25 …` (never in a variants file on srv; table `rehearsal-rows89-2026-12-16.tsv`)**

| value | rows (signals) | trading lots | build wall | = batches + native columns | lane call | save → answer |
|---|---|---|---|---|---|---|
| `d=0.83` (a) | 1 944 | 1 556 | 190.9 s | 147.2 + 43.3 s | 7.9 s (stages 7.58) | **198.8 s** |
| `tau=0.17` (b) | 1 705 | 1 367 | 154.2 s | 119.1 + 34.7 s | 8.7 s (stages 8.31) | **162.9 s** |
| `e=0.27` (c) | 2 057 | 1 681 | 173.4 s | 132.1 + 41.0 s | 7.2 s (stages 6.81) | **180.7 s** |

- Mean 180.8 s a value = 19.9 values an hour; the spread of 163–199 s follows the number of trading lots (1 367 → 1 681), about 0.10–0.12 s a lot of the build.
- The value `d=0.83` gave the same 1 944 signal rows and the same engine result as the base (`d=0.8`; the base net printed 111.963 for both; the table files differ): `d` is a key that changes the table's content and not its rows here, so the set-default cube still matched (the lane call went through the cube-aware feature step, its cube check passed); the other two values give other rows.
- Lock wait inside the builds is not logged by `build_set.sh`; the batch wall minus the sum of the per-window engine walls is 1.3–1.8 s over 16 windows, so the lock wait was at most that. The lane's own lock wait 0.05–0.07 s.
- Against the earlier measurement of the same path (328.8 s, turbo-critic scope record, load 7–20): 163–199 s now (load 3–7, the three native-column families in parallel since part LL: native columns 35–43 s against 106 s then).
- **The batch lever** (a measurement of the table half only): the three FRESH values `d=0.87`, `tau=0.13`, `e=0.29` as three lines of ONE variants file, one `breakout tick` per window (`batch_bench.sh … batch`, `N=3`): batches **211.8 s** (against 119–147 s, mean 132.8 s, for one value), then the native columns of the 5 324-row union table **62.1 s** (against 35–43 s): **273.9 s for three values = 91.3 s a value, 39 values an hour, 1.9× the sequential path** (three sequential builds would be 518.5 s at the mean of 172.8 s). Marginal ≈ 51 s an extra value («модель»). Not built: the lane's plan writes ONE base config `a`; a consumer of a three-config table (`from=` per config) does not exist, so there is no answer from the batch yet.

**Row 9 — three new lists written as small programs over the phase-1 candidate stream of the 16 windows (`/data/tk1115ll/dump16/lists`, 1 944 rows, the input a list has today), plus the old stream itself as a calibration**

| list (rule) | rows | trading lots | tables (batches + native) | whole command, save → answer | lists an hour |
|---|---|---|---|---|---|
| `oneday` (one signal a coin a day: the first row of each coin-UTC-day) | 1 071 | 772 | 136.36 s (101.4 + 34.3) | **141.3 s** (outer 141.7) | 25 |
| `round` (the level moves to the nearest 2-significant-digit round number; a row stays when it is within 2 % of the old level) | 1 690 | 177 | 81.05 s (67.9 + 12.5) | **84.6 s** (outer 85.0) | 43 |
| `delay90` (the trigger is a 90 s confirmation: `sig_ms` + 90 000 ms, level kept) | 1 944 | **3** | 60.30 s (58.6 + 1.0) | **62.9 s** (outer 63.3) | 57 |
| calibration: the old stream as it is (same as the u16 set) | 1 944 | 1 556 | 174.16 s (127.5 + 45.9) | **181.1 s** (outer 181.4) | 20 |

- Every list was accepted by the engine with 0 rows without a day file and 0 without a trade at `sig_ms`. The lane call after the tables is 2.5–7 s (its sweep 0.2–3.9 s).
- **Most rows of `round` and `delay90` did not trade** (177 of 1 690 and 3 of 1 944 stood as a lot): the entry rule is applied to the list's own (`sig_ms`, `lp_e8`) pair, and a level moved off the real break price or a signal 90 s after it is rejected by the entry rule for most rows («измерено» for the lot counts; the reason is «догадка», the entry rule was not read for this). This confirms the open point of the scope review («how the entry rule treats a pseudo-level»): a rule that moves the level or the time must keep the entry's own conditions, or its list is mostly entry-rejected rows. It also makes the table clock of those two lists a lower bound: 60 s is the floor (3.7 s a window of loading, with 3 lots) and the clock grows with the lots.
- The clock fits (4 points, «модель») tables ≈ 58 s + 0.07–0.10 s a trading lot; at the u16 scale (1 556 lots) a list costs 181 s, the same as a phase-1 key value (163–199 s): the list lane removes phase 1, which is about 10–15 % of the batches wall (127.5 against 147.2 s), not the lot tables.
- The three rules are one-off scripts (kept out of the branch; the program is 40 lines of Python over the dump); the lists are in `/data/tk1116/reh/lists/<rule>/` on srv.

**Against the engine benchmark.** Rows 8 and 9 build the tables the benchmark starts from; the benchmark has no clock for that step except `batch_bench.sh` (TK-1108 part B), which is the path used here: `N=1` 119–147 s and `N=3` 211.8 s for 16 windows. A new table set is 1–3.3 minutes; a spec sweep over it is 0.7–1.1 s at 1.5e4–1.7e5 variants/s (section 2).

**Levers, in order** (rows over 60 s): (1) the batch: three values in one pass are 1.9× the sequential path for the table half; a consumer of a many-config table is the missing half («не построено»). (2) A repeat of a key value hits the signal cache and skips phase 1 (not measured: every value here was fresh). (3) The lot tables dominate (about 0.1 s a lot): a list or value with fewer trading rows is cheaper; `LIST_WINDOWS` runs a subset of windows for a first look (a quarter of the windows ≈ a quarter of the lots, «модель»). (4) The per-window floor of 3.7 s (loading the window's bar cache and symbols) is paid by every list even with 3 lots; a resident process would remove it («догадка»).

**A finding on the lane.** The set template `u16.sh` carries `SET_CUBE=/data/tk1116/cube/u16`, and master's `idea.sh` takes it as the default cube for a `.py` feature; a set built from another list or key value has other rows, so the lane refuses it (`the table's rows_key … is not the cube's`, exit 2 after 0.4 s — this stopped my first lane call on the `tau=0.17` set, whose set file I had copied from the template). Fix, one line in `idea.sh`: in list mode `SET_CUBE=""` after the template is read (a cube can still be named with `CUBE=<dir>`). Not repeated without the line for lists; the key-value sets simply drop `SET_CUBE` from their set file.

## 6. Attack on the result (what was not checked)

- Quiet server: load 0.4–4.9 and a free lock; the morning figure with the family-null executor running beside would be higher (the earlier measured lock wait was 28.8 s). Not repeated under load.
- «Fresh» means fresh code and a fresh tag; the ideas are ordinary transforms of two native columns and the cube, not a claim that nobody ran them. The signal set is one (1 944 rows, 16 windows, short side); the table walls grow with the row count.
- Two repeats a cell for singles and batch 20, one for batch 5 and 100: the 1–13 % spread of the repeats is the noise floor; the marginal second is read from two to four batch sizes and agrees (0.79, 0.80, 1.02 with 0.21 of it the 100-column file's loop).
- The engine and the nulls were not profiled this run; the split of the sweep stage is the difference between the stage wall and the engine's printed grid wall, and `NO_NULL=1` runs.
- The plain build, not the PGO binary, was used; the figures are an upper bound for a PGO run («не посчитано»).
- Row 5 was timed through the lane (`CUBE=`); the equality of cube columns against the producer's was proven by part K (16 of 16 windows) and was not repeated.
- The answers' content was not read for any trading meaning.
- Rows 8 and 9: one measurement per value or list (no repeats; the three builds differ by 20 %, the spread follows the lot counts, so a repeat of one value was not needed for the order of magnitude but the third digit is not stable). The load was 0.7–6.7 from other jobs; the engine lock was free.
- The lists of rows 9 are derived from the phase-1 candidate stream, not from price data; no bar panel exists to write a level found by a scan of all coins (`prior-day high` needs daily highs per coin and window, which the srv tick stores can give only through a decode pass; not built). `round` and `delay90` mostly did not trade, so their clocks are lower bounds of a list that trades (the calibration list, 181 s, is the upper figure at the u16 scale).
- The batch lever was measured for the tables and native columns only, with other fresh values than the sequential three (`d=0.87`, `tau=0.13`, `e=0.29`), so the 1.9× compares unequal values; the per-window walls of N=1 (8.4 s on y09) against N=3 (12.4 s) say the same.
- «Fresh» values: no variants file on srv carried them (grep); the signal cache has 197 entries named by hash and was not searched for them.

## Development

- **What works and why.** Batching works: one lane call pays a floor of about 7 s and then about 0.8 s an idea in all three planes (a column, a weight, a cube feature), because the columns share the import, the tables and the grid walk. The cube plane costs the same as the native-column plane once the cube is warm; the 1-s bins (`pre1s`) are as cheap as the 1-min bars.
- **Next, in order.** (1) Land the `idea_lib.py` ftab cache and the list-mode `SET_CUBE=""` line with the rest of the lane. (2) A consumer of a many-config table for the lane (the batch lever of row 8: 1.9× on the tables, no answer yet). (3) Make the nulls cheaper or optional by plane (a screening pass with `NO_NULL=1`, the nulls only on the top rows). (4) Resident engine for the import floor and the per-window floor of the list lane. (5) A level rule that keeps the entry's own conditions (so `round` and `delay90` trade), and a source of price bars for levels found by a scan.
- **Outsiders kept alive.** The signal cache for repeated key values; `LIST_WINDOWS` for a first look at a list; `WT_CTRL` below 19 for a screening pass of weights; a part read of the cube for a cold start; the Rust snippet path for heavy feature loops; the PGO binary for the grid walk.
