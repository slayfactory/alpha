# TK-1116 · `breakout grid --cells`: a cell list for the screen, one screen pass for all level sets (17.12.2026)

Owner words: «понял тогда вруби супер критика пусть сформирует план для этого для охуитительного ускорения» · «не только одного а все сразу если» · «Так блять нахуй они пересобираются» (scope addition: the key-class table, section 6).
Thesis: a cell-list option brings one K0N level set to ≈ 0.5 s a window, and one screen pass covers every level set of the rerun, so ≈ 141 engine builds shrink to a screen plus a few top-value builds.
Labels: «измерено» = a number in a committed log; «модель» = arithmetic over measured numbers; «догадка» = no measured input; «не посчитано». Trading numbers: none read or claimed (tool equality and tool time only).
Branch `t3/tk1116-grid-cell-list` (base `184376f0b`, the grid-screen branch with K0N + e). Binary: plain release built on srv from commit `3d1e3bdf0` (`src/` of the branch is byte-identical to it): md5 `936e882095cbc1eeef41bbd6ec9af2bc`, `/data/tk1116/gcl/alpha-grid-cl2` (`binrel-2.log`).
Caveat added by the verifier (TK-1116 `grid-screen.md` §4): the TK-790 / TK-792 grids ran on the graph 0221 (`ez = 2`); the slot fix of the grid gate changes their cells by an unmeasured amount.

## 1. What was added (items 1, 5)

- `breakout grid --cells <file>`: lines `[label] <level set id> e e2 natr t1h t24 win` (axis indices; the `--dump` format; 7 or 8 fields; `#` and blank lines skipped; repeated cells once). Default (no file) = all cells, code path unchanged. Indices off their axis, a wrong field count, an id not in the levels file and an empty list refuse before the window is loaded (negative controls in section 2).
- Only the listed cells of the listed sets are computed; a set without cells is skipped and is not in `cells.bin` / `axes.json`. Per set: the wide candidates job takes the softest `natr_min / t1h / t24` and the widest `e` OF THE LISTED CELLS (the rank test `v >= threshold` is the engine's own, so a cell's rows are the same), the signal per e step is computed only for the listed e steps (`emask`), outcomes stay lazy (`OnceLock`), and a listed cell is one job (threads share cells, not the 19 200 cells of a set).
- Tests (`src/breakout/grid/tests.rs`, 18 pass, `test-1.log`): list format and dedup, refusals, job masks. `cargo fmt --check` clean. Hot-path rules: `grid` is not the event path; no `BTreeMap` / `HashMap` was added to `breakout::tick`.

## 2. Equality (item 2): listed cells against the same cells of the full pass of the same binary

Tool: `tools/p42/tk1116/cells_gate.py` + `run_cells_gate.sh` (`gate.log`). Lock: exclusive (a shared take was not admitted: `/data` free 13.3 GiB under the 15 GiB floor); `systemd-run`, MemoryMax 20G, no pkill. Per window the 8 level sets of `grid_gate.py` run four times: full (reference), list A (the gate's 24 cells a set drawn over all axes: soft floors), list B (the screen's list: the lane base cell + 4 e + 3 e2 neighbours, strict floors natr 0.4 / t1h 0.6), list C (one set only: the other 7 skipped).
Compared: every listed cell's record in `cells.bin` (key + all segments) against the full pass byte for byte; `short-trades.csv` of every dumped cell byte for byte; the record count equals the listed count; `axes.json` names the listed sets only.

| window | list A cells / trades | list B cells / trades | list C cells | differences | negative controls (unknown id, index off axis, empty list) |
|---|---|---|---|---|---|
| y08 | 192 / 22 072 | 64 / 1 699 | 24 | 0 | refused 3 of 3 |
| n1 | 192 / 4 239 | 64 / 561 | 24 | 0 | refused 3 of 3 |
| wb | 192 / 19 349 | 64 / 2 747 | 24 | 0 | refused 3 of 3 |
| fwd | 192 / 5 528 | 64 / 867 | 24 | 0 | refused 3 of 3 |

All 1 120 cell records (768 + 256 + 96) and 1 120 csv files equal (измерено); the list A trades (51 188) are the same 51 188 trades as the full gate of `grid-screen.md`. Not compared: the other 12 windows; cells outside the 8 sets.

## 3. The list for one screen pass and the pick rule (item 3)

Tools: `screen_levels.py` (level-set list + `items.tsv`), `screen_values_398.py` (the 398's lines from `build-keys-398.tsv`; `values-398.tsv`), `screen_pass.py` (the driver), `screen_probe.sh`.
List = **526 level sets**: the 480 of TK-790 / TK-792 (384 with tf 30 / 60 / 120 / 240, 96 with tf 15; read from srv `/data/p42-tk790/levels384.txt`, `levels-tf15.txt`) each with the K0N filter keys, + 46 lines of the 398 first-generation variants (44 values of the class B1-LS / B1-SIG / B2 on the short side + 2 base lines). Every one of the 526 lines ran on n1 without a parse or engine refusal (`probe-n1-all-timing.tsv`).
Driver: a task = (window, round-robin shard of the level sets); `--procs` tasks at once, each `breakout grid --threads T --cells …`; writes `screen-cells.tsv` (set × window × cell × segment), `screen-values.tsv` (per set over the windows: N, Σ net, windows positive, worst segment, worst drawdown, picks), `screen-picks.tsv`, `screen-timing.tsv`, `screen-walls.tsv`. Cell modes: `base` (1 cell: e 0.25, e2 0.05, natr_min 0.4, t1h 0.6, t24 20, fw 30 fx 240), `neigh` (8), `axes` (17: every value of every axis one at a time), `all` (no list).
Pick rule (written in the driver's docstring before any screen was read; plan lever C): per item P1 the base value · P2 the best Σ net · P3 the smallest worst drawdown · P4 the highest worst-segment Σ net · P5 the value the old record named · P6 an old «no» whose screen reading is a «yes» (Σ net above the base's and at least as many positive windows). `old` / `old_no` roles are not in the count file: P5 / P6 stay silent until a roles file is supplied. A pick is a selection aid for table builds, not a verdict.

## 4. Timing (item 4)

Paired, per level set and window, from the grid's own per-set lines: `cells_timing.py` (`timing.log`, `timing.tsv`, `timing-summary.tsv`). Exclusive lock (alone among lock holders; other users of the box were not stopped: foreign CPU 0.0–8.9 % of ours per run, 2 of 28 runs over 6 % (the y08 warm-up, discarded, and n1 `neigh` round 2), listed in `timing.log`), `systemd-run`, MemoryMax 20G, `--threads 7`, one warm-up run discarded, 2 rounds of {full, base, neigh} in rotating order, medians. 8 level sets a window (K0N base, tf / d / k / n_bounce values, fu = 0, no filter, the fresh-level pair).

| window | full, sum of 8 sets | list `base` (1 cell a set) | list `neigh` (8 cells) | full / base | process wall full → base |
|---|---|---|---|---|---|
| y08 | 53.8 s | 3.8 s | 4.15 s | 14.2× | 57.5 → 6.3 s (9.1×) |
| n1 | 12.35 s | 2.45 s | 2.70 s | 5.0× | 15.5 → 5.3 s (3.0×) |
| wb | 86.0 s | 7.2 s | 7.5 s | 11.9× | 90.5 → 10.8 s (8.4×) |
| fwd | 13.15 s | 2.8 s | 3.2 s | 4.7× | 15.9 → 5.2 s (3.1×) |

Per K0N-like set the list `base` takes **0.10–0.45 s after the first set on y08 / n1 / fwd and 0.40–0.70 s on wb** (the thesis's ≈ 0.5 s holds for these sets, измерено); the first set of a process pays the cold tick reads (1.25–3.2 s) in every mode; `neigh` (8 cells) costs the same as `base` ± 0.05 s a set. The full pass of the same sets: 0.2–21 s a set (after the first). Ratio full / base per set: 1.5–40.8×.
**Not the whole list.** The heavy sets are the TK-792 tf = 15 sets (96 of 526) and the low-d / k = 1 sets: on wb (4 threads, 66-set sample, `probe-sweep-2-4-1-timing.tsv`) the 48 sampled TK-790 sets took 1.25 s, the 12 tf = 15 sets 12.3 s, the 6 value sets 6.9 s a set (1 cell a set); y08 1.22 s a set mean. On the 15 heaviest sampled sets of wb (8 threads, cap 2): 183 s = 12.2 s a set; **rows 69 s, outcomes of the single cell 110 s (62 %)**: a cell is one job, its ≈ 530 outcomes (≈ 20 ms each, `run_tick` on one signal) run one after another; our CPU 851 s in 247 s wall = 3.45 of 8 cores busy.
Whole list on n1 (11 days): 526 sets in **176.9 s** (0.34 s a set, 7 threads; largest process RSS 7.30 GiB). Two monthly windows at once (y08 + wb, 66-set sample, 2 processes × 4 threads): 84 s and 254 s.
**The whole 16-window screen pass wall: не посчитано** (not run: it is hours of exclusive box time and this task ended at its context limit). Bound (модель, from the sample means above): 526 sets × 16 windows between y08's 1.22 s and wb's 3.8 s a set = 2.8–8.8 h of 4-thread process time, ≈ 1.4–4.4 h on 2 processes. Against it the 474 builds are 20.8 h of the plan's table («модель»). Memory fixes the layout: largest process RSS 7.3 GiB (n1), 9.7 GiB (y08 + wb, `--cap-gb 2`), 10.7 GiB (8 threads, cap 2); `--cap-gb 6` was OOM-killed at the 20 GiB cap (`cap.log` on srv) — so at most 2 processes in 20 G, `--cap-gb` 1–2.

## 5. Pre-check

`vps-check test breakout::grid`: 18 passed, 0 failed (`test-3.log` on the final tree; `test-1.log` on the tree before the list parsing moved ahead of the window load). `cargo fmt --check` clean. `python tools/kb.py check`: 0 errors. `py_compile` of the tools. Gate, timing and probes ran on the binary of the header; `screen_pass.py` got its foreign-CPU line after the n1 / sample probe (the heavy-sample run has it).

## 6. The owner's scope addition: which of the 105 build keys the one screen pass answers without an engine build

Source: `build-keys-398-summary.txt` (the count-by-key task; 105 distinct build keys = B1 78 + B2 27; X / F / V are not builds). «Answered» = the pass gives the cell summary (N, Σ net, peak, trough, drawdown by segment) of the value at the K0N base cell; a table build is still needed for a picked value (nulls, xgrid exits). «Family gated» = the byte gates exercised the key family (tf, k, d, n_bounce, e, e2, natr_min, t1h, t24); the other families are answered by the same engine code but no gate has compared them.

| class | keys | answered by the screen, no build | still needs a build: count and reason |
|---|---|---|---|
| X (78 variants, 0 builds) | exit ladder / stop / breakeven / trail / portfolio keys, `fu` | not the screen's job: xgrid evaluates them over the base table, no engine build | 0 |
| F (24 variants, 0 builds) | feature filters `fa fo fv` | not the screen's job: a mask over the table made by the feature producer; the grid takes only the live columns `h3 s0004 h3n s1` (`--ftab @hot`), the csv path is unexercised | 0 |
| V (2 variants, 0 builds) | `track` | byte-equal to the base (vacuous) | 0 |
| B1-LS (20) | level-set keys: tf 2, k 3, d 3, n_bounce 3, tau 5, l_days 4 | **20 answered** (lines of `values-398.tsv`, ran on n1): 11 family gated (tf, k, d, n_bounce), 9 not (tau 5, l_days 4) | 0 |
| B1-SIG (10) | `natr_p 2, color 1, f 3, r 3, ban 1` | **10 answered**, none family gated (no gate set varies them) | 0 |
| B1-CA (48) | cell axes `e e2 natr_min t1h t24` | **16 answered** (short side, on the axes; e takes any value in (0; 1), ≤ 5 a pass: 0.05 / 0.1 / 0.2 / 0.3 / 0.5 and the base 0.25 need two e-axis lists), all family gated | **32**: 14 long side (the grid is short-only, `Side::Short`); 18 off the axes (`natr_min` 0.6 / 0.8 / 1.0, `t1h` 0.1 / 0.25 / 1 / 2 / 5 / 10, `t24` 200 / 500 / 1000 / 2000: the axes are constants `NATR 0.1–0.4`, `T1H 0.3–0.7`, `T24 20 / 50 / 100`; a `--natr-axis` style option like `--e-axis` removes them, not done: the brief fixes the code scope) |
| B2 (27) | exit keys outside xgrid's set (`ls sn sg sb sr sd tt tb rs tj natr_exit_p`) | **14 answered** (short side: L-129 2, TK-493 S 12; the exit goes through the engine's own `run_tick`), none family gated | **13**: TK-493 long side (short-only grid) |
| **sum** | 105 build keys | **60** answered: 27 family gated, 33 not gated | **45**: 27 long side (grid short-only), 18 off the grid's axes |

The 33 answered-but-ungated keys need a build only if the family gate (one set a family, as the plan's step 1) fails; the gate was not run (not done). Counts by `screen_values_398.py --classes`.

## 7. Not checked / limits / weak points

- The whole 16-window pass was not run: its wall is не посчитано; the screen table (`screen-values.tsv`) of the full list does not exist; the pick rule was only exercised on the n1 pass and two samples (no trading reading made).
- Equality: 4 of 16 windows; 8 level sets; the K0N filter paths of `grid-screen.md` §3 (the `fu = 0` / no-filter / fresh-level sets are in the 8). Key families outside tf, k, d, n_bounce, e, e2, natr_min, t1h, t24 are ungated (section 6).
- Timing: 8 K0N-like sets × 4 windows, 2 rounds; the heavy sets (tf = 15, k = 1, low d) only as a sample on y08 / wb; foreign load not controlled beyond the lock (foreign CPU column).
- The roles of the pick rule (`old`, `old_no`) are not supplied; the 480 are one item (`grid480`), the 46 lines two items (`L-129:both`, `TK-493:S`), the TK-493 long side is not screened.
- `screen_pass.py` default `--cap-gb 2`; a single 8-thread process at cap 2 is 10.7 GiB.

## 8. Next (resume from here)

1. **Parallel outcomes in list mode** — `prefetch-unverified.patch` (not in `src/`, not gated): the first pass-list entry of every level of each listed cell is computed ahead by all threads (`par_map`, same `get_or_init`, same values); target: the cell phase (62 % of the heavy sets) and the 3.45 of 8 busy cores. The patch's test helper `ent` clashes with an existing `ent` in `tests.rs` (rename it); then rebuild, run `cells_gate.py` on the 4 windows (equality must stay 0 differences), time the heavy sample (`screen_cap_probe.sh` layout, `--cap-gb 2`).
2. **The whole pass**, two halves so other timing jobs interleave: `run_locked.sh bash screen_probe.sh`-style call with `screen_pass.py --windows <8 windows> --cells base --procs 2 --threads 4 --cap-gb 1` on `levels.txt` of `screen_levels.py --values values-398.tsv`, then the other 8; the walls of both halves add to the pass wall; read `screen-timing.tsv` by block (grid384 / tf15 / values).
3. Gate one set per key family not yet gated (tau, l_days, natr_p, color, f, r, ban, the B2 keys) on 2 windows, and the other 12 windows once (plan step 1).
4. A roles file for P5 / P6; `--natr-axis / --t1h-axis / --t24-axis` for the 18 off-axis B1-CA keys; the long side (27 keys) needs a grid with `Side::Long` or stays on builds.

Artifacts on srv (`/data/tk1116/gcl/`): `alpha-grid-cl2`, `tools/` (the committed scripts), `out/gate`, `out/timing`, `out/probe` (list, n1 pass, sample sweep), `out/cap` (heavy sample, cap 2; the cap-6 run OOM-killed).
