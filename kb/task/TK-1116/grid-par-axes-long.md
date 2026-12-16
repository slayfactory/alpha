# TK-1116 · grid cell list, round 2: parallel outcomes in list mode, threshold axes, long side (17.12.2026)

Owner words: «Так блять нахуй они пересобираются» · «не только одного а все сразу если» · «нагружай сервер по максимуму чтобы ускориться».
Thesis: the cell phase of a listed cell (62 % of a heavy set) runs on all threads, the 18 off-axis and 27 long-side build keys of `grid-cell-list.md` §6 stop needing an engine build.
Labels: «измерено» = a number in a committed log of this directory; «модель» = arithmetic over measured numbers; «не посчитано». Trading numbers: none read or claimed (tool equality and tool time only).
Base: branch `t3/tk1116-grid-cell-list` @ `c300410cb` (verifier LAND; its notes file `grid-cell-list.md` is not edited). Branch `t3/tk1116-grid-par-axes-long` (after `git merge master`). Binaries (plain release on srv, `/data/tk1116/gcl/`):
`alpha-grid-cl2` md5 `936e8820…` (the base, `binrel-2.log` of the base notes) · `alpha-grid-par1` `6afe3bd6…` (item 1 @ `74345bacb`) · `par2` `f128a266…` (item 2 @ `d0c582118`) · `par3` `3ad44b77…` (item 3 @ `d853a391d`) · `par4` `5def1bd7…` (final tree @ `0eb3f29c5`, drops one unused fn; `binrel-1..4.log`).

## 0. Verifier findings of the base, handled here

- (a) `sw` (sweep rule) in list mode: the grid's table keeps ONE «level used up» mark per `(coin, level)` and drops `TSig::sw` (`coin_rows`: `sw: Default::default()`), while the engine keys the mark by `sw.own` (`tick/run.rs:626`, `… | sw.own << 31`), so a swept level and its parent would share a mark. **Refused**, not fixed: `--cells` with a level set whose line carries `sw ≠ 0` stops before the window loads (`list_mode_refusal`, test `list_mode_refuses_the_sweep_rule`). The full pass (no `--cells`) is unchanged and equally unsupported for `sw` (unchanged since TK-790; none of the 526 screened sets uses it).
- (b) correction to `grid-cell-list.md` §4: the maximum of the list-`base` time per K0N-like set after the first set is **0.40 s** (y08 / n1 / fwd 0.10–0.40 s), 0.45 s is a `neigh` (8 cells) value; the file itself is untouched.

## 1. Item 1 — parallel outcomes in list mode (`74345bacb`)

`prefetch-unverified.patch` applied as it was and finished: before the cell jobs, in list mode with `--threads > 1`, the first pass-list entry of every level of every listed cell (per listed e2) is computed by all threads (`par_map`, the same `OnceLock::get_or_init`, the same `compute_outcome`, so the same values); the rest stay lazy. The patch's test helper `ent` clashed with the existing `ent` in `tests.rs`: renamed `rk`; `in_pass` (the cell filter) is now one function shared by the prefetch and the pass; test `in_pass_is_the_cell_filter`.
Cost of the prefetch: it computes some outcomes the cell would never ask for (an entry rejected by the busy-coin / pause / position-cap rules before `out()`): outcomes computed on the 15 heavy sets 5 534 → 5 561 on wb (+0.5 %), 2 487 → 2 523 on y08 (+1.4 %) (`timing-r*-*.tsv`, column `outcomes`).

**Gate (измерено):** `cells_gate.py` on the new binary, y08 n1 wb fwd, 8 level sets, lists A (192 cells) / B (64) / C (24 cells, one set), negative controls 3 of 3 — **0 differences on all four windows** (`item1-gate-timing.log`); trades 22 072 / 4 239 / 19 349 / 5 528 for list A, the same counts as the base notes §2. Old binary vs new on the same lists A and B, 4 windows (8 pairs): every file byte-equal, 1 040 files (`item23-equiv-axes-gates.log`, `equiv-row-1.json`).
**Paired timing (измерено; exclusive lock, `systemd-run`, MemoryMax 20G, 15 heaviest sampled sets of wb + y08, `--threads 8 --cap-gb 2`, 1 cell a set, 2 rounds in order A B / B A, foreign CPU 0.0 %):**

| | old `cl2` r1 | old r2 | new `par1` r1 | new r2 |
|---|---|---|---|---|
| wb task wall | 183.7 s | 193.8 s | 98.8 s | 99.3 s |
| y08 task wall | 72.3 s | 65.8 s | 39.6 s | 38.2 s |
| process wall | 256.0 s | 259.6 s | 138.5 s | 137.5 s |
| our CPU | 873 s | 840 s | 865 s | 865 s |
| busy cores (CPU / wall) | 3.41 | 3.24 | 6.25 | 6.29 |

Medians: process wall 257.8 → 138.0 s (**1.87×**), wb task 188.8 → 99.1 s (1.91×); busy cores 3.3 → 6.3 of 8 (`timing-r*.tsv`, `item1-gate-timing.log`). The same work (CPU 840–873 s vs 865 s): the gain is idle cores turned into work. `screen-cells.tsv` of old and new equal in both rounds (61 lines, `timing-heavy-screen-cells.tsv`).
Phases of the wb sample (sums over the 15 sets, `timing-*.tsv`): cell phase 109.9 / 124.6 s → 28.5 / 28.4 s (3.9–4.4×); **row phase 65.6–69.7 s → 66.3 / 67.3 s unchanged = ≈ 70 % of the new wb wall** — the next lever (section 6).

Equiv: 74345bacb `guard.py equiv` scope grid-cells, new `6afe3bd6…` old `936e8820…`, 8 pairs, 1040 files md5-equal, digest 307113f5bbfea4f37ab56bb162723ce5 (private ledger on srv `/data/tk1116/par/out/item23/ledger`, the live ledger not written; record `equiv-row-1.json`).

## 2. Item 2 — threshold axes (`d0c582118`)

`breakout grid --natr-axis / --t1h-axis / --t24-axis` (comma lists, ascending, ≤ 16, positive; `Axes::of`; default axes unchanged): `Thr::on(&Axes)`, `load_cells` / `--dump` indices read against the run's axes, the wide job's soft thresholds and the full-pass loops follow the axes, `axes.json` stores them. Validation also on the engine's integer units (0.0003 and 0.0004 `natr_min` are the same pm → refused); `t24 > 0` (engine `t24 = 0` = rule off). The rank test is the engine's own (`v >= threshold`, `natr_min_pm · 1000`, `t1h_u`, `t24_u` from the same `pm` / `(f·1e6·1e5).round()`).
**Gate (`axes_gate.py`, `grid_gate.py` style; измерено):** axes `natr_min 0.4 0.6 0.8 1.0`, `t1h 0.1 0.25 0.6 1 2 5 10`, `t24 20 200 500 1000 2000`; per level set of the 8 gate sets the base cell, EVERY new value one at a time at the base, random cells over the new axes (16 a set); the listed cells through `breakout grid --cells --dump`, the same cells as variant lines through `breakout tick`; csv byte for byte + cell summary against the engine's trades. Binary `par2`: n1 128 cells (427 trades) and y08 128 cells (1 805 trades), **0 differences**; per-value counts in `item23-equiv-axes-gates.log` (on the short side `natr_min 1.0` has 0 trades on n1 and 6 on y08, `t24 2000` has 0 on both: those values prove «same empty» only there). The 16-window run with 24 cells a set on the final binary: section 3.
Test: `threshold_axes_are_validated`, `thresholds_follow_the_given_axes_in_engine_units` (against `Params::set`), `rank_on_a_given_axis_counts_thresholds_reached`, `cells_list_follows_the_given_threshold_axes`, `cell_keys_follow_the_given_threshold_axes`.

## 3. Item 3 — long side (`d853a391d`)

`Side::Long` needed no second tick walk: `coin_rows`, the levels (`build_levels_far`), `first_signal`, `next_px`, `entry_decision` and `run_tick` already take `Side` (the long frame sign `s`), the feature filters are functions of `(coin, sig ms)`. Added: `--side short|long` (`side_of`, default short, one side a run like `P42_SIDES`), the dump file `<side>-trades.csv` (`dump_file`), `axes.json` carries `side`. Test `side_option_and_dump_file`.
**Gate (`axes_gate.py … long`; `P42_SIDES=long` for `breakout tick`):** binary `par3`, n1 128 cells (614 trades) and y08 128 cells (1 597 trades), **0 differences** (`item23-equiv-axes-gates.log`).
**Queued, not read when this file was written (context limit):** systemd unit `tk1116-par-final` on srv (engine-lock queue, research priority, behind another child's timing proof) runs `par_final.sh`: the FINAL binary `par4` against the base on the 4 gate lists (guard `equiv` record) and `axes_gate.py` on 16 windows × 24 cells a set × both sides. Read `/data/tk1116/par/final.log` (summary lines), `/data/tk1116/par/out/final/{final-equiv.log,equiv-row.json,axes-<side>-<window>.log}`; a run that ends non-zero or prints «differences» ≠ 0 means item 2 / 3 / the final tree is NOT proven on that window. The two-window gates above (`par2`, `par3`) stand on their own.

## 4. Pre-check

`vps-check test breakout::grid` (Sofia, final tree `0eb3f29c5`): **26 passed, 0 failed** (`test-1.log`; the base had 18, +1 in_pass, +7). `vps-check clippy` (`-D warnings`, Sofia): clean (`clippy-1.log`). `cargo fmt --check` clean. The first lib build of `par2` warned «unused `Thr::new`» (dead code after the axes change): removed in `0eb3f29c5`.

## 5. Not checked / limits

- Item 1's timing: one sample (15 heaviest sampled sets of wb + y08, 1 cell a set), 2 rounds; the whole 526-set pass was not timed (the pass-wall number of `grid-cell-list.md` §4 is still не посчитано; scale it by the cell-phase share: the cell phase falls 3.9–4.4×, the row phase does not move).
- Axes / long gates: the gate sets are the 8 sets of `grid_gate.py` (K0N-style filters, tf 30 / 60, d, k, n_bounce); key families outside them stay ungated on the long side, as on the short side (`grid-cell-list.md` §6). A value with no trade on a window proves «same empty» only.
- The screen driver `screen_pass.py` still builds default-axis short cells: the new axes and `--side` are not passed through (Next 2).
- Full pass (no `--cells`) and `sw`: unchanged; `sw` is refused only in list mode.

## 6. Next (resume from here)

1. **Row phase** (66–67 s of the 99 s wb wall, now ≈ 70 %): `coin_rows` per coin (`par_map` over coins) + the serial `build_table` + `fsrc.dropped`; profile per phase on one heavy set, then parallelise inside a coin or share rows between sets of the same tf (`screen_pass.py` already shards sets).
2. `screen_pass.py` / `screen_levels.py`: pass `--side long`, `--natr-axis …` and the `axes` cell mode over the new values, so the 18 off-axis + 27 long keys of `grid-cell-list.md` §6 get their lines (`values-398.tsv` rows for long / off-axis).
3. The whole pass (`grid-cell-list.md` §8 item 2), now with the parallel cell phase: re-time two halves.
4. Family gates for tau, l_days, natr_p, color, f, r, ban and the B2 keys (`grid-cell-list.md` §8 item 3), short and long.

Artifacts: here — `item1-gate-timing.log`, `item23-equiv-axes-gates.log`, `equiv-row-1.json`, `timing-r{1,2}-{A,B}.tsv`, `timing-heavy-screen-cells.tsv`, `binrel-{1..4}.log`, `test-1.log`, `clippy-1.log`; tools `tools/p42/tk1116/` (`axes_gate.py`, `par_timing.sh`, `par_item1.sh`, `par_item23.sh`, `par_equiv.py`, `par_final.py`, `par_final.sh`); srv `/data/tk1116/par/` (`out/item1`, `out/item23`, `out/final`, logs), binaries `/data/tk1116/gcl/alpha-grid-par{1..4}`.

## 7. Final gates on par4 (17.12.2026; head binary `par4` md5 `5def1bd7…`, tree `0eb3f29c5`)

The verifier RETURNed §3's queued run: no gate had run on `par4`. Cause (our scripts, reproduced in `final-run1-axes.log` lines 3–18): (1) `par_final.sh` was called with the gate root `out/item23` instead of `out/item1/gate` → all 8 base-compare runs rc=2 «Directory nonexistent»; (2) the whole-tree md5 compare includes `axes.json`, which carries the new `"side"` key from item 3, so it could never be EQUAL.
**Fix** (`par_final.py`, `par_final.sh`): the gate root is checked (missing inputs fail loudly, `NO GATE INPUT` / `FAIL gate root`); the final tree is compared through a hard-link view `final-listX-cmp` whose `axes.json` is the final one with the single line `  "side": "short",` removed (19 bytes; exactly one such line asserted, the rest of the file must still parse to the same keys), every other file as is; `guard.py equiv` gets the same view. A data change in any other file still makes the trees differ (checked on a fake tree). The windows of the base compare and of the cells gate now run in two lanes side by side (`wb` ‖ `y08 n1 fwd`, 6 threads each) under one exclusive lock; the axes part (run 1) was not repeated.

**Run 1** (unit `tk1116-par-final`, `final-run1-axes.log`, `final-run1-axes-per-value.txt`): its base compare failed as above; its axes part ran on `par4` and is read here: **16 windows × 24 cells a set × 2 sides = 32 runs of 192 cells (6 144 cells): 0 differences in every one** (trades 36 876 short, 34 867 long; the cell csv byte for byte + the cell summary against the engine's own trades, `axes_gate.py`). Per new axis value (sums over the 16 windows, `final-run1-axes-per-value.txt`): every `natr_min`, `t1h`, `t24` value has trades in all 16 windows on both sides except `t24 1000` (13 short / 14 long windows) and `t24 2000` (10 / 9 windows; 42 short / 71 long trades in all): on a window with 0 trades a value proves «same empty» only.

**Run 2** (unit `tk1116-par4-gates`, `final-run2-base-compare-cells-gate.log`, MemoryMax 30G for two lanes; wall 317 s):
- Base compare, `par4` vs the base binary `alpha-grid-cl2` (`936e8820…`) on the item-1 lists of y08, n1, wb, fwd (`out/item1/gate/<w>/old-listA|B`, the base's own output): **8 of 8 lists EQUAL**, listA 194 files and listB 66 files each, names and md5 (`axes.json` without `side`). `guard.py equiv` scope grid-cells: new `5def1bd7`, old `936e8820`, 8 pairs, **1040 files md5-equal**, digest `445384dfb5e65fec5955668393369d92` (`equiv-row-final.json`; private ledger `/data/tk1116/par/out/final2/ledger`, the live ledger not written). The digest differs from the item-1 record's `307113f5…` only by the pair order (wb first): recomputed over the same old trees in the order y08 n1 wb fwd it is `307113f5bbfea4f37ab56bb162723ce5`, in the order wb y08 n1 fwd `445384df…`.
- Cells gate (`cells_gate.py`, listed cells vs the full pass of the SAME `par4`, byte for byte; negative controls) y08 / n1 / wb / fwd: **differences 0 in all four** (listA 192 cells + listB 64 + listC 24 each; trades listA 22 072 / 4 239 / 19 349 / 5 528; walls of the gate 130.8 / 42.6 / 188.7 / 38.4 s).
- Full pass of `par4` vs the full pass of the base binary (`/data/tk1116/gcl/out/gate/<w>/full`, the base round's gate, `final-full-pass-vs-base.txt`): **EQUAL on y08, n1, wb, fwd** (197 files each, 19 200 cells × 8 sets in `cells.bin`, the dumped cell csvs, `axes.json` without `side`).
So the thesis holds on what ran: `par4` gives byte-equal cells to the base binary on the default axes in list mode (8 lists) and in the full pass (4 windows), and the short / long axes gates are 0 differences on 16 windows.

**Speed (измерено).** Unit wall 317 s for 8 list runs + 4 cells gates; lane walls 272 s (`wb`) and 316 s (`y08 n1 fwd`); the same jobs one after another sum to 588 s (the sum of their walls measured under the two-lane contention, so an upper bound for a serial run: модель) → ≈ 1.9× faster than serial. Per window the lanes are not faster: y08 cells gate 130.8 s here vs 124.4 s one at a time (`item1-gate-timing.log`), `wb` cells-gate listA 62.8 s vs 61.0 s. cgroup `memory.peak` of the unit 29.8 GB of the 30 G limit (includes page cache; run 1 with one lane at a time peaked at 12.6 GB); whether two lanes would have held under 20 G is не посчитано.

**Not checked.** (a) Run 1's axes gates and run 2's list compare are two units, not one; the binary is the same file (md5 `5def1bd7`). (b) The full pass was compared on 4 windows only; the full pass of the other 12 windows was not run. (c) The gate sets are the 8 sets of `grid_gate.py`; other key families stay ungated (§5). (d) No trading number read or claimed.
Artifacts here: `final-run1-axes.log`, `final-run1-axes-per-value.txt`, `final-run2-base-compare-cells-gate.log`, `equiv-row-final.json`, `final-full-pass-vs-base.txt`; srv `/data/tk1116/par/out/final` (run 1), `/data/tk1116/par/out/final2` (run 2, `gate/<w>` outputs), the fixed tools `/data/tk1116/par/tools2/`.
