# TK-1125 retune: the F1 equality gate (the fast path against the one-position walker)

Status (20.12.2026, executor): **F1 passed: 40 of 40 cells equal, max |Δ| 0.000000 $** after one engine fix. The spec is `SPEC.md` (§ 4.5 holds the full text); this file is the record of the run and how to repeat it.

## Result (измерено)

| | first pass (independent exits) | second pass (`np=1`) |
|---|---|---|
| cells equal | 31 of 40 | **40 of 40** |
| compared parts / fills | 140 / 209 884 | 140 / 209 884 |
| fills bit-equal / close / different | 209 634 / 0 / 250 | **209 884 / 0 / 0** |
| positions engine / walker / equal | 119 493 / 119 412 / 119 285 | **119 412 / 119 412 / 119 412** |
| money engine / walker | 266 474.54 $ / 266 223.45 $ | **266 223.45 $ / 266 223.45 $** |
| max abs diff, one coin of one part | 52.445 $ (c29 A +0) | **0.000000 $** |
| engine wall A / B | 142.9 s / 125.4 s (busy machine) | **72.7 s / 66.0 s** (8 threads) |

Unequal in the first pass: c04, c21, c29, c30, c33, c34, c36, c37, c39 (`f1/per-cell-indep.tsv`, first lines per part `f1/diffs-indep-head.txt`). Per cell, second pass: `f1/per-cell-np.tsv`; per part: `f1/fastcmp-np.tsv`; the diff list of the second pass is empty.

**Cause (ours):** the walker (`onepos`, `src/wickwalk/position.rs`) nets an opposite-side fill that arrives while a position is open: the OLDEST open lot is closed at the opposite fill's own price with `how` 21, net `sd (xp − ep) / ep 1e4 − 2 MK`, and the opposite fill is the zero-money pair of that lot. The entry engine gave every fill its own independent exit. **Fix:** `engine::net_one_position` + the `Extras` axis `np` (`;np=1` in a base string; default off, the stored engines are unchanged), and `fastcmp`'s position reducer counts positions by the walker's rule. Every retune base must carry `np=1` (SPEC § 4.4).

## Wall against the base

Base: 99 s for 16 onepos walks of A + B (3.1 s per cell-part walk, no tape cache). Fast path, same 40 cells: **138.7 s for 160 cell-parts = 0.87 s per cell-part** (engine A 72.7 s + B 66.0 s, `fastcmp` 1.1 s). The reference side of the same cells in the first pass: 24 tape caches 306 s + 32 walks ≈ 252 s ≈ 560 s, so the fast path is 4.0 × faster than caches + walks and 3.6 × faster per cell-part than a walk alone. One walk waited 657 s behind another task's engine lock (`f1/wall-indep.txt`), not counted.

## Checks of the code (Sofia / srv, measured)

`cargo fmt --check`, `cargo clippy -D warnings`, `tools/lint-gate.sh` (**8 of 8**, the budget; the first run of this round was red with 7 `float_cmp` hits in `wickentry/run.rs::extras_suffix`, fixed with bit comparison), the lib tests with debug asserts and overflow checks (**1 526 passed, 0 failed, 7 ignored** with the netting test; 1 525 before `np`). All on the tree of this commit (`vps-check.sh all`, exit 0).

## Repeat

srv, engine lock `/data/p42-engine.lock`, own unit only (`systemctl stop tk1125-f1-np`):

```
R=/data/tk1125/retune-f1; BIN=$R/bin-np     # alpha-wickentry-np md5 0dcbaf28, alpha-wick-np md5 259a25a4
systemd-run --unit=tk1125-f1-np --collect -p MemoryMax=40G -E BIN=$BIN bash -c \
  "for s in entriesA entriesB cmp; do bash $R/f1_gate.sh \$s; done > $R/logs/run-np.out 2>&1"
```

`walk` (caches + onepos walks, ≈ 560 s) is needed once per change of the walker or of a fill set: `np` changes only the exit columns, so the first pass's walks were reused. The driver is `tools/p42/tk1125/retune/f1_gate.sh`, the cells `f1-cells.tsv` (all `;np=1`; the first-pass cells without `np` are `/data/tk1125/retune-f1/f1-cells-indep.tsv` on srv).

## Not covered (SPEC § 4.5)

Nov – Dec months (the walker gate on the winners repeats it), phases other than +0 / +500, stops / take / cut / size levers, the order-message count, joined windows of one coin.

## Spec v3 (20.12.2026)

`SPEC.md` is now **v3** (the critic's second reading, FIX G1 – G9; F2 / F4 / F6 / F8 filled): tune set T3 = Oct 1 – 31 + Nov 1 – 30 + Dec 1 – 18, check Feb – Jul on the strict windows (−472 of 6 274 windows), base kind R2 / R3 as the 15th entry axis (20 axes, 67 941 trial cells), D0 = 10 000 $, score = the worst tune block (October is 57.5 % of the mean score, median over 8 parts). The measured inputs are in `v3/` (see `v3/README.md`); scripts `tools/p42/tk1125/retune/{calparts.sh,ctx_v3.sh,tape_vs_listed.py}`. Nothing of the retune itself is run.

## Spec v4 (20.12.2026)

`SPEC.md` is **v4** (third reading, H1 – H6): D0 = 10 000 $ as a formula measured on the controls only (`v4/`: 8 live parts × Oct / Nov / Dec 1 – 18 strict, peak 9 000 $; fast path = walker in 24 of 24 parts; fast path 44.8 s). Engine finding: the np engine read no tape after 13.11.2026; fixed by the month-C tape-bound hunks in this branch.

## Retune run A (20.12.2026, branch `t3/tk1125-retune-run`)

**Protocol registered before any candidate ran: `PS-1432`** (Chronicle, protocol P-42, `--prereg`: SPEC v4.1 + `axes.tsv` + `book-schema.md`). Seeds: entry 1125001, filter 1125002 (`axes.tsv`).

Code: `alpha-wickentry retune gen|run` (`src/wickentry/retune/`: `sobol.rs`, `axes.rs`, `book.rs`, `driver.rs`). The driver runs the cells of a cell file over the calendar blocks (Oct 1 – 31, Nov 1 – 30, Dec 1 – 18 2026, exit basis) with the engine's own `np=1` fast path, decodes every window's tape once, runs the 1-s filter once per filter setting, reduces every (cell, phase) to positions / lots / open-notional events on the spot and writes the book (`book-schema.md`: `cells.tsv`, `book.tsv`, `run.json`). Tape guard (v4): error when a window starts after the tape's last readable day, when a context with windows decodes in 0 s, or when a window has no tape inside the readable days. Tests: `retune::tests` (axes, Sobol, book vs `calmonth::span_row`, cell runner vs `run_phase_ext` bit for bit).

### Results of run A (измерено unless marked)

Binary `/data/tk1125/retune/bin/alpha-wickentry` (md5 de57f2c6…, tree = the commit of this README), outputs `/data/tk1125/retune/<stage>/` on srv (`book.tsv`, `run.json`, `stderr.log`), runner `run_stage.sh` (engine lock + own unit + `MemoryMax=40G`, 8 threads).

- **Checks (Sofia / srv runner):** `cargo fmt --check` ok; `clippy --all-targets -D warnings` ok; lint gate **8 of 8** (the new code adds 0; a first run was 9 > 8 because of one `type_complexity`, fixed); 15 `retune::tests` pass (the cell runner equals `run_phase_ext` fill by fill and bit by bit over 8 base strings × 2 phases × 2 windows; the book row equals `calmonth::span_row` on 39 random books).
- **Equality gate on srv (`compare_controls.py`):** the 8 live control parts (R3 and R2 × phases 0 / 250 / 500 / 750) on Oct, Nov, Dec 1 – 18 through the new driver against the stored `calmonth.tsv` of `retune-v4/controls2`: **552 values over 24 rows, 0 differences** (23 columns; `wr` compared to the 2 decimals the table prints); wall 36.0 s for 3 cells × 4 phases × 3 blocks.
- **Pilot (§ 4.3, Nov, 300 stage-1 cells = 150 R3 + 150 R2, 2 filter points, 4 phases, no money printed):** wall **58.8 s**, **5.10 cells·months/s** (8 threads, load 5.75 / 8), thread-s 461 (cell 390, filter 28, decode 21, tape arrays 19), RSS **3.04 GB** (2.88 GB of it the fixed part, 0.14 GB per 1 000 cell-parts), cell cost **R2 245 µs, R3 153 µs per call** (ratio 1.6), **distinct fill-set share 97.8 %** (1 174 of 1 200 cell-parts; 298 of 300 cells), 4 windows dropped at the tape end of Nov 30 (counted, `wins_dropped_at_tape_end`; windows that START after the last readable day stop the run).
- **Stop rules § 4.3 fired twice:** wall 58.8 s is 2.45 × the model's 24 s, and the distinct share 97.8 % is above the ≈ 19 % bar. Re-price (модель from the pilot's own thread-s): the cell part is 5 × the model's 0.254 thread-s per cell per 4 phases, and ≈ 40 % of it is per-window work (burst features, selector masks) shared across cells, so stage 1 (32 768 cell-parts over 4 182 windows) ≈ 17 000 thread-s ≈ 35 – 40 min at 8 threads (the model's stage 1 was 15 min); stage 2 at 46 875 cells × 4 phases ≈ 4 – 5 h, so the first cut of the registered order applies when its cell file is made: **stage 2 to 2 regions** (≈ 3 h). Stage 1 is run at the full 512 × 32.
- perf profile of the pilot (2 phases): `Scan::next_entry` 23 %, `sel_mask` 20 %, `roll` 14 %, the gate / share masks 11 %, `run_coin_job` 10 %.

### Stage 1 done; schema v2; Next (20.12.2026, run A)

- **Stage 1 (16 384 cells × 2 phases × 3 blocks, schema v1):** `/data/tk1125/retune/stage1/{book.tsv,cells.tsv,run.json}`; wall **2 998 s** (Oct 1 062 s, Nov 1 367 s, Dec 567 s), **16.4 cells·months/s** (the pilot's 5.1 was 4 phases on 2 filter groups; the per-window work is shared over 32 groups here), RSS peak **4.16 GB**, 98 304 rows, distinct fill sets **31 450 of 32 768 cell-parts (96.0 %)**, **15 967 of 16 384 cells**, 4 windows dropped at the tape end. The book's first line was relabelled `stage=s1 schema=1` after the run (the label the reducer prefixes to the ids).
- **v1 lacks** the columns the reducer asked for (report.md « Columns / facts the reducer needs »): `ties`, `eq_hi`, `eq_lo`, `lr_head`, `lr_tail`, `coin3.tsv`; re-emitting the whole stage costs ≈ 50 min of srv. Cheap path: the reducer names the cells it needs exactly (the finalists, or the cells that fail only admission (c) on the lower bound) and `retune gen --kind subset` + `retune run --stage s1x` re-runs just those with v2 columns.
- **Schema v2** (`book-schema.md`): `name` column and group `ctrl` for the controls, stage-qualified groups `prof:<stage>:<id>` / `ring:<stage>:<id>`, `s2:<region>` / `s3:<region>`, `V_` finer values, book columns `ties eq_hi eq_lo lr_head lr_tail`, `coin3.tsv`, `cells.tsv` copied into the stage directory; generators `region`, `ring`, `neigh`, `subset` (`stages.rs`; the finer-level rule is OUR reading, stated in its header).
- **Next:** (1) controls re-run as `--stage ctrl` with the v2 cell file; (2) stage 1b as `--stage s1b` from `retune gen --kind profile` (`prof:ctrl:<0|1|2>`), 4 phases; (3) the reducer reads stage 1 → six axes, ≤ 3 seeds; (4) `retune gen --kind region` per seed (**cut to 2 regions**, § 4.3), run `--stage s2` (≈ 3 h for 2 regions, модель from the pilot); (5) carried centres: `ring`, `profile`, `neigh`, `subset` (calibration sample), stage 3 on the check months (`BLOCKS` and `CTX` overrides in `run_stage.sh`).

### Run A, later in the day (v2 outputs; измерено)

- **Checks on the final tree:** `cargo fmt --check` ok, `clippy --all-targets -D warnings` ok, lint gate **8 of 8**, 20 `retune` tests (new: names / groups, the finer-level lattice, region → ring → neighbourhood → subset round trip through a cell file, `eq_hi` / `eq_lo` / `lr_*` / `coin3`). The v2 binary on srv is `/data/tk1125/retune/bin/alpha-wickentry` md5 ea471ea1… (the tree minus one dead method and a loop turned into three assignments for the lint gate; no behaviour change).
- **Controls, v2 (`ctrl/`, stage label `ctrl`, 4 phases × 3 blocks):** wall 73 s; the equality gate again **552 values, 0 differences** against `calmonth.tsv`; `coin3.tsv` pooled tune row of the live R3 phase 0: 95 coins, best AGTUSDT (the stored «all days» row: 95 coins, AGTUSDT).
- **Stage 1b (`s1b/`, 229 cells = 64 + 83 + 82, 4 phases × 3 blocks, groups `prof:ctrl:0|1|2`):** wall **234.5 s**, 2.93 cells·months/s, RSS 2.86 GB, 2 748 rows, distinct fill sets 863 of 916 cell-parts (94.2 %).
- Outputs on srv under `/data/tk1125/retune/`: `stage1/` (v1), `ctrl/`, `s1b/` (v2), cell files `cells-*.tsv`, `run_stage.sh`, `compare_controls.py`. Stage 2 and 3 are NOT run: they need the reducer's six axes, seeds, candidates (reading the money is not mine).

### Refusal counters (20.12.2026 executors; code, schema, checks and the control run done)

Owner: «Нужно прям доебаться я не хочу опять напороться на синтетическое говно без обоснований которое выкидывает сделки». Book schema **v3** (`book-schema.md`, « Refusal counters »): 26 integer columns `d_*` after `daily` (v2 columns unchanged), one list in `src/wickentry/drops.rs`; they export the engine's discarded `Rej` (R5), the arming seconds (F3 range gate, F4 R2 share mask), the rung-second refusals (G1 – G5 + «no print reaches»), attempts, dead rungs (H2), spent rungs (H5), no-exit (H6) and status 5 by reason apart from status 6 (R4). Counters are plain adds on the existing branches (the plain scan is compiled without them: `RungCnt` for `()`); they belong to the block of the window's context, not of the exit. `retune-report` prints a counters table per finalist beside its calendar-month table (counts per tune block, pooled, share of the base named on the line; no bar reads them).

- **Checks on the final tree (`f865c2ca8`, after the `RungCnt` refactor; измерено):** `cargo fmt --check` ok (local); `bash tools/vps-check.sh . all retune` on Sofia exit 0: clippy `-D warnings` ok, lint gate **8 of 8**, **1 614 tests passed, 0 failed, 7 ignored** (the `retune` filter is not applied by `all`: the whole suite ran, so the earlier 1 failed — my coverage assertion in `driver_fills_equal_run_phase_ext` — is gone). The identities held in every test (`att = rej + noexit + acc`, `sel_s = rg_s + sh_s + arm_s`, scan counters = an independent second-by-second count, fills of the counted and the plain scan equal).
- **Control run (измерено):** binary built from this tree on srv, `/data/tk1125/retune-drops/bin/alpha-wickentry` md5 9489af1e…, the reducer `alpha-wick` beside it (md5 d011248a…); the stored `ctrl/cells.tsv` (live-r3, live-r2, best-r2-w60), phases 0,250,500,750, the three tune blocks, 8 threads, under `flock /data/p42-engine.lock` in the own unit `tk1125-drops-ctrl` (`MemoryMax=40G`), outputs `/data/tk1125/retune-drops/ctrl/` (copy here: `drops-ctrl/book.tsv`, `cells.tsv`, `run.json`).
- **Equality (the thesis: the 26 counters change no money value):** `compare_controls.py` against the 8 live parts of `retune-v4/controls2` (`calmonth.tsv`): **552 values over 24 rows, 0 differences**. The stronger test, the first 54 fields of the 36 book lines against the stored v2 `book.tsv`: **53 of the 54 columns are byte-equal in all 36 rows; `net_bps_fill` differs in 18 rows by the last digits (max relative 8.6e-16)**. This is not the counters: the v2 binary (md5 ea471ea1…) rerun on the same cells differs from its own stored book in the same column only (23 and 21 rows in two reruns), and two runs of the v3 binary differ from each other in this column only (20 and 17 rows) with all 26 `d_*` columns and the other 53 byte-equal. Hypothesis, not tested: `net_bps_fill` is `1e4·sum_net/(LOT·n)` and `sum_net` is a float sum added in the threads' arrival order. So the literal « `cut -f1-54`, 0 differences » of the earlier plan does not hold for this one derived column (corrected in `book-schema.md`); no money value (`net`, `dd`, `wr`, `n_pos`, fills, fingerprints) moved.
- **Wall (измерено, NOT within 5 % of 73 s — the host is not quiet):** v3 runs **52.1, 61.2, 57.4, 106.5 s**; the v2 binary on the same cells, same session: **79.7, 91.9, 88.0 s**; the stored v2 run 73.0 s. The srv load was 7.6 – 9.8 on 8 cores during these runs (other sessions' builds: `rustc` at 100 %), so the same binary scatters 52 – 107 s. Medians: v3 59.3 s, v2 88.0 s; in the interleaved pairs v3 was faster once (57.4 vs 91.9) and slower once (106.5 vs 88.0, the load peak). Read: no sign of a slowdown (the counters are plain adds, the plain scan is compiled without them), but a 5 % statement needs a quiet host and is not made.
- **The reducer on the control book** (`alpha-wick retune-report --cells ctrl/cells.tsv --book ctrl/book.tsv --live 0,1,2`) prints the counters table of each control at its median phase (250 / 750 / 750): **336 values equal to the independent reading** `tools/p42/tk1125/retune_drops_table.py` (0 differences); the script's identity checks over all 36 book rows: **0 breaks**. Tables: `drops-ctrl/counters-phase0.md` (phase 0, per month, count and share of the base named on the line), `drops-ctrl/retune-report-ctrl.md` (the reducer's).

**Counters of the 3 controls, phase 0** (share of the base named in the header; October / November / December 1 – 18 / pooled; the full table is `drops-ctrl/counters-phase0.md`). The three controls run the same 4 186 windows (October 1 519, November 1 635 — 4 windows end at the tape end —, December 1 032) and the same 25.74 M selector seconds (9.39 M / 10.17 M / 6.18 M).

| condition (base) | live-r3 | live-r2 | best-r2-w60 |
|---|---|---|---|
| F3 1-s range gate (of selector seconds) | 96.3 / 96.4 / 96.9 / **96.5 %** | same | same |
| F4 R2 share mask (of seconds left by F3) | 0 | 18.7 / 17.7 / 18.6 / **18.3 %** | 16.7 / 15.6 / 16.1 / **16.1 %** |
| armed, left (of selector seconds) | 3.7 / 3.6 / 3.1 / **3.5 %** | 3.0 / 3.0 / 2.5 / **2.9 %** | 3.1 / 3.1 / 2.6 / **3.0 %** |
| calls with no armed second (of 4 186 calls) | 0.1 % selector + 0.8 % F3 | 0.1 % + 0.8 % F3 + 1 call F4 | same as live-r3 |
| G2 rung shallower than the floor (of rung-seconds) | 56.1 / 55.1 / 52.4 / **54.9 %** | 55.2 / 54.4 / 51.8 / **54.2 %** | 41.7 / 44.3 / 41.0 / **42.6 %** |
| no print reaches the level (of rung-seconds) | 43.9 / 44.9 / 47.6 / **45.1 %** | 44.7 / 45.5 / 48.1 / **45.8 %** | 58.3 / 55.7 / 59.0 / **57.4 %** |
| fill attempts (count) | 1 540 / 1 725 / 994 / **4 259** | 1 184 / 1 321 / 736 / **3 241** | 1 266 / 1 025 / 703 / **2 994** |
| H2 approach-share gate at the fill, rung dead (of attempts) | 31.5 / 31.0 / 34.0 / **31.9 %** (**1 358**) | 0 | 0 |
| filled (of attempts) | 68.5 / 69.0 / 66.0 / **68.1 %** | 100 % | 100 % |
| grid seconds the H2-dead rungs stay closed | 1.72 M / 2.12 M / 1.40 M / **5.24 M** | 0 | 0 |
| H5 filled rungs not re-armed (of fills) | 100 % | 100 % | 100 % |

Zero in all 36 book rows (G5, touch without a print through, is 328 rung-seconds pooled for live-r3, 0.0 %): G1 (thin tape), G3 (depth gate, `dmax = 0`), G4 (last print already through), H1 target guard, H3 one order per price, H4 same-side cap (so `d_dead_cap` 0), H6 no exit, status 6. The R3 line matches the audit's expectation (`d_rej_gate` 1 358 of `d_att` 4 259, row H2). Read: by count the largest silent removals are F3 (96.5 % of the seconds the selector arms), G2 (42 – 55 % of the rung-seconds) and, for R3 only, H2 (31.9 % of the fill attempts, its rung dead for 5.24 M seconds); the R2 controls refuse nothing at the fill. These are seconds and attempts, not trades: the counters carry no counterfactual (what a refused second or a dead rung would have filled is not counted), the three months differ by at most 4 points on any share, and no bar reads them.

