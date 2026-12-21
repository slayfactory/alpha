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

## Run C (executor C, 20.12.2026, branch `t3/tk1125-retune-run-2` = run A @ 0852aed70 + master 240e1fb5e)

Owner words: «делай, прогоняй на скорость надо быстро чтобы» · «перетитровывай, добавляй шагов, обязательно прогоняй не по одному гиперпараметру а по много сразу тоже» · «ну и несколько месяцев точно нужно. декабрь по вчера» · «оптимизируй будущее смотри прошлое».

- **Stage 1 re-run with schema v2** as `--stage s1` (cells `cells-s1.tsv` from `retune gen --kind stage1`: same 16 384 ids and base strings as the v1 file, md5 of the id + base columns equal; the new `name` column). Phases 0,500, 8 threads, `MemoryMax=40G`, under `/data/p42-engine.lock`. Stage 1b (`s1b/`) and the controls (`ctrl/`) were already run with v2: not re-run.
- **Stage-2 finer levels — our reading (the coordinator accepts it):** a numeric axis with more than 5 levels has the **half-step lattice** of its list (the levels and the midpoints of neighbours); the five lattice points centred on the region's stage-1 level are the finer levels (the window is shifted at the ends of the list). An axis with ≤ 5 levels enters with all its levels; a non-numeric level (E2's `none`) takes five consecutive list levels centred on the centre. **Integer axes (E1 the window in minutes, E9 the top-N, E14 the cap) round a midpoint half up** and drop a repeated value, so such an axis may have fewer than five levels. Implemented in `src/wickentry/retune/stages.rs` (header). Stage 2 is cut to **2 regions** by the § 4.3 stop rules (pilot, run A).
- **Chronicle amendment `L-1040`** (kind amend, linked to PS-1432, recorded before stage 2, no money): (a) sha256 of the cell lists of stage 1 v1 and v2, `ctrl`, `s1b`, and of `axes.tsv`; the id + base-string columns of v1 and v2 are equal; (b) the re-plan after the § 4.3 stop rules (pilot 58.8 s = 2.45 × the model, distinct share 97.8 %; stage 2 cut to 2 regions, ≈ 3 h модель).

### Run C: stage 1 v2, the reducer on stages ctrl + s1 + s1b, stage 2 (20.12.2026; ids and counts only, no money here)

- **Stage 1 v2 (`s1/`, schema 2, 2 phases × 3 blocks):** wall **2 532 s** (Oct 1 052 s, Nov 928 s, Dec 553 s), **19.4 cells·months/s**, unit runtime 42 min 15 s, RSS peak 4.10 GB, 98 304 rows, 4 windows dropped at the tape end of Nov 30 (counted); `s1/cells.tsv` is byte equal to `cells-s1.tsv`. v1 (`stage1/`, 2 998 s) is kept, not read by the reducer.
- **Reducer** `alpha-wick retune-report` (binary `/data/tk1125/retune/bin/alpha-wick`, md5 d8c5309d…, built from this branch) on `ctrl + s1 + s1b` with `--live ctrl:0,ctrl:1` and one `coin3` file (the three stage files with the cell id qualified as `<stage>:<id>`), output `/data/tk1125/retune/red-s1/`; wall **7.8 s**, 16 616 cells scored, 101 088 book rows. Admitted by § 6.1: **s1 3 305 of 16 384, s1b 171 of 229, ctrl 3 of 3**. 6 profile cells of `s1b` have no resolvable varied axis (an R3 centre's inert axes), left out of § 5 by the reducer.
- **The six axes** (the reducer's order): **E11, E2, E1, E3, E9, E13** (the same six for all three seeds; no filter axis among them, so the F5b bound of ≤ 2 filter axes holds).
- **Seeds picked by the rule (≥ 25 admitted filter points, ≥ 3 half-steps apart): 3** — entry 242 (centre cell `s1:7758`), entry 268 (`s1:8600`), entry 90 (`s1:2892`), all R2; **cut to 2 regions by the § 4.3 stop rules (L-1040): R1 = `s1:7758`, R2 = `s1:8600`** (the two with the higher seed score; `s1:2892` is dropped, not read further). Of the 25 best seed rows 15 are candidates.
- **Stage 2 cell file:** `retune gen --kind region --vary E11,E2,E1,E3,E9,E13` per region → R1 9 375 cells, R2 9 375 cells (E11 enters with its 3 levels; E2, E1, E3, E9, E13 with 5 half-step levels; 3·5⁵ = 9 375), 18 750 cells, 4 phases (0 / 250 / 500 / 750), sha256 of `cells-s2.tsv` de0e2ac035ef1cf01df1660e8b84ad25800b0be0d2a576ec399bf5d2c400a0f9. The registered 15 625 per region became 9 375 because E11 has only 3 levels.
- **Stage 2 launched** 08:58 UTC as `tk1125-retune-s2` (engine lock, `MemoryMax=40G`, 8 threads), outputs `/data/tk1125/retune/s2/`.

### Run C: stage 2 done, reducer on ctrl + s1 + s1b + s2 → 0 carried centres; stage 3 NOT run (blocker for the coordinator; 20.12.2026; ids and counts only)

- **Stage 2 (`s2/`, 18 750 cells × 4 phases × 3 blocks, 75 000 cell-parts):** wall **3 786 s** compute (Oct 1 432 s, Nov 1 492 s, Dec 862 s), **14.8 cells·months/s**, RSS peak 4.94 GB, 225 000 book rows, 4 windows dropped at the Nov 30 tape end (counted). Model was ≈ 3 h; measured 63 min (2.9 × under the model: the stage's 2 regions hold the 5 filter axes fixed, one filter point per region).
- **Reducer on ctrl + s1 + s1b + s2** (`red-s2/`, 15.6 s, 35 366 cells scored, 326 088 book rows): admitted **s2 8 056 of 18 750** (s1 3 305, s1b 171, ctrl 3 unchanged). Fails in s2: (a) 1 243, (b) 10 687, (c) 1 484, (d) 0, (e) 0, (h) 0.
- **§ 6.3 plateau rule applied as registered (3⁶ = 729 block, ≥ 90 % of the block admitted, plateau score > 0, no spike, ring positive): 0 candidates qualify before the ring → rings to run 0, carried centres 0.** The reducer lists 40 cells with a complete block, all in R1 (R2 has none in the list); the **highest admitted share of a block is 89.2 %** (the bar is 90 %); the plateau score > 0 and the spike test pass for all 40. Nothing is carried « by the best single cell » (§ 6.3).
- **Tables on the tune months** (calendar months on D0 = 10 000 $ for the controls, the 3 seed centres, the top admitted of each stage; 16 finalists) are written to `result/tune-s2/` (`retune-report.md`, `calmonth-finalists.tsv`, `sensitivity.tsv`, `stage2-seeds.tsv`, `rings-to-run.tsv`); the full `cells-scored.tsv` (35 366 rows, 4.5 MB) stays on srv in `/data/tk1125/retune/red-s2/`. The check months Feb – Jul are **not read yet**.
- **Calibration sample — our reading** (SPEC § 2 item 4 names neither the 10 filter points nor the draw): the first ten filter points (`fpt` 0 – 9, 5 120 stage-1 cells), ranked by the reducer's tune score S, cut into 10 deciles of 512, 200 evenly spaced cells per decile (`floor((i + 0.5) · 512 / 200)`), no random draw, never a selection input. `tools/p42/tk1125/retune/calib_sample.py`; ids `result/calib-ids.txt` (2 000), sha256 6d5497d6784ced33959e8dae45b9784f01d6e57b0eee057375028d926817da84.
- **Why stage 3 waits:** with 0 carried centres the registered stage 3 is only the 3 controls + the calibration sample, and it **spends the 6 check months for any later selection** (F12f). That is irreversible, so it is the coordinator's call, not an executor's: (A) run it as registered (controls + calibration: the check months then say nothing about any candidate); (B) first amend the registration (a Chronicle amendment to PS-1432) to carry the plateau-ranked top ≤ 3 cells whose block is admitted at ≥ 85 % (the 89.2 % cell of R1 first) as « not qualified, label only » and then run stage 3 with their 729-cell neighbourhoods (my reading of what the owner's «оптимизируй будущее смотри прошлое» wants; a change of the registered rule is not mine); (C) widen stage 2 (the third seed `s1:2892`, ≈ 31 min модель from this wall) and read again.
- **Next (ready, commands):** stage 3 = `retune gen --kind controls` + `--kind neigh --centre s2/cells.tsv:<id> --vary E11,E2,E1,E3,E9,E13 --region <label>` per carried centre + `--kind subset --centre s1/cells.tsv --ids calib-ids.txt` (calibration, phases 0,500 as stage 1), run with `BLOCKS=2026-02:2026-02-01:2026-02-28,2026-03:2026-03-01:2026-03-31,2026-04:2026-04-01:2026-04-30,2026-05:2026-05-01:2026-05-31,2026-06:2026-06-01:2026-06-30,2026-07:2026-07-01:2026-07-31` under the engine lock (contexts `ctx/one/2026-02 … 2026-07` exist on srv); the wall at the stage-1 speed: 2 003 controls + calibration cells × 6 months ≈ 12 000 cell-months ≈ 10 – 12 min, plus 729 cells × 6 months ≈ 4 min per centre (модель); then `retune-report --check 2026-02-01..2026-07-31` for the final tables in `result/`.

## Run D (executor D, 20.12.2026, branch `t3/tk1125-retune-run-3` = run C @ 661b2e7e5; ids and counts only, no money here)

Option C of the critic record (`docs/research/reviews/tk1125-critic-2026-12-20-stage3-choice.md`, Q2 / Q4): restore region 3 of stage 2, re-reduce by the registered rule. **Result: region 3 carries nothing, the reducer on ctrl + s1 + s1b + s2 + s2r3 carries 0 centres, rings to run 0. Stage 3 NOT run, check months Feb – Jul NOT read** (the coordinator's order after this task was set: no stage 3 even if a centre is carried, the one-time read of the check months waits for the audit of the whole spec).

- **Chronicle amendment `L-1041`** (kind amend, linked to PS-1432, L-1040, TK-1125), recorded BEFORE the run: the L-1040 cut to 2 regions was a cost cut whose reason is void (stage 2 measured 3 786 s against the ≈ 3 h model); restoring region 3 is decided AFTER reading «0 carried centres» (optional continuation); trial count 28 125 ≤ 46 875 registered; check months stay unread; sha256 of the region-3 cell list `cells-s2-R3.tsv` **72433488da4a8fd29713255a249b972ae106270500b54c4b9a9416789917bcaf**. No threshold of SPEC § 6 changed.
- **Region R3:** the third seed of the reducer's seed rule, entry 90, centre `s1:2892` (R2 base, W 10, topN 60); `retune gen --kind region --centre s1/cells.tsv:2892 --vary E11,E2,E1,E3,E9,E13 --region R3 --first-id 18750` (same `axes.tsv` (sha256 d490fe25…, unchanged), binary `alpha-wickentry` md5 ea471ea1…): 9 375 cells (E11 3 levels × 5⁵), group `s2:R3`, ids 18 750 – 28 124, 4 phases × 3 tune blocks; `s2r3/cells.tsv` is byte equal to `cells-s2-R3.tsv`. Run as its own stage label `s2r3` (cell ids `s2r3:<id>` in the reducer).
- **Run (srv, unit `tk1125-retune-s2r3`, engine lock, `MemoryMax=40G`, 8 threads):** wall **2 109 s** (Oct 807 s, Nov 793 s, Dec 506 s; unit runtime 35 min 9 s), **13.3 cells·months/s** (run C stage 2: 14.8), 37 500 cell-parts, 112 500 rows, RSS peak 3.46 GB, distinct fill sets 24 499 of 37 500 cell-parts (65.3 %) and 7 578 of 9 375 cells, 4 windows dropped at the Nov 30 tape end (counted, as in stage 2). The model was ≈ 1 900 s (half of stage 2's 3 786 s for two regions); measured 1.11 × it (under the 2 × stop bar of § 4.3). Outputs `/data/tk1125/retune/s2r3/` (`book.tsv`, `cells.tsv`, `coin3.tsv`, `run.json`).
- **Reducer** (`alpha-wick` md5 d8c5309d…, same binary as run C) on `ctrl + s1 + s1b + s2 + s2r3`, `--live ctrl:0,ctrl:1`, one coin3 file `coin3-all3.tsv` (= `coin3-all2.tsv` + `s2r3/coin3.tsv` with the id qualified `s2r3:`), output `/data/tk1125/retune/red-s2r3/`; wall 24.3 s (repeat; the output `cells-scored.tsv` is byte-equal on the repeat), 44 741 cells scored, 438 588 book rows. Admitted by § 6.1: s2 **10 260 of 28 125** (R1 4 683, R2 3 373, **R3 2 204** of 9 375 each), s1 3 305, s1b 171, ctrl 3. Result files: `result/tune-s2r3/` (`retune-report.md`, `rings-to-run.tsv`, `run.json`, `region-blocks.tsv`); the four other tables of `result/tune-s2/` (`calmonth-finalists.tsv`, `sensitivity.tsv`, `stage2-seeds.tsv`, `rings-to-run.tsv`; identical ignoring line ends) are unchanged by region 3, so they are not copied again; the full `cells-scored.tsv` (44 741 rows) stays on srv.
- **Fails by condition (a)-(h), a cell may fail several** (`region-blocks.tsv`, an independent count by `region_blocks.py` over `cells.tsv` + `cells-scored.tsv`, equal to the reducer's funnel): s2 all regions (a) 3 802, (b) 17 442, (c) 5 134, (d) 0, (e) 0, (h) 77, (p) 0. By region: **R1** (a) 54, (b) 4 692, (c) 0, (h) 0; **R2** (a) 1 189, (b) 5 995, (c) 1 484, (h) 0; **R3** (a) 2 559, (b) 6 755, (c) 3 650, (d) 0, (e) 0, **(h) 77**. The guard (h) the critic named as likely binding at topN = 60 binds 77 of 9 375 cells: it is not the reason for R3's low share; the positions floor (b) and the top-3 coin share (c) are.
- **Blocks (3⁶ = 729, complete = interior on all six axes; levels 3/5/5/5/5/5, so 243 complete blocks per region):** R1 243, best admitted share **89.2 %** (`s2:3916`, 650 of 729), 0 ≥ 90 %, 15 ≥ 85 %; R2 243, best **47.3 %** (`s2:13291`), 0 ≥ 85 %; **R3 243, best 36.5 %** (`s2r3:22791`, 266 of 729), 0 ≥ 85 %, 0 ≥ 90 %. R1 and R2 equal the critic's count and the reducer's table. The reducer's § 6 list (top 40 by plateau) is all R1 again, max 89.2 %; "cells with an incomplete block: 0" in its text is its own wording, the count above is by complete blocks.
- **§ 6.3 as registered (unchanged):** 0 candidates qualify before the ring → rings to run **0**, carried centres **0**; nothing is carried by the best single cell. The label count is the realised one: «selected from 44 741 tune cells (distinct fill sets 41 340)»; trials realised in stage 2 are 28 125 of the registered 46 875.
- **Not run (item 4, order of the coordinator):** the ring (no candidate to ring), stage 3 (controls + calibration + neighbourhoods), `retune-report --check`. The check months Feb – Jul stay unread, so the one look at them (F12f) is unspent. The ready commands of run C « Next » (above) are unchanged; whether stage 3 is run at all waits for the owner-ordered audit of the whole spec («пройдись по всей спеке выясни где говно вот такое же»).
- **What this changes for the decision (our reading, не вердикт):** all three seeds are now read by the registered rule; the best block shares are R1 89.2 %, R2 47.3 %, R3 36.5 %, so the nearest miss stays the 7 cells of R1 at E11 = 3 (critic Q3); a further widening of stage 2 inside PS-1432 does not exist (3 of 3 regions run).

## Re-read without bar (b) (executor, 20.12.2026, branch `t3/tk1125-retune-reread` = run D @ f11c41009; tune months only, no engine run, Feb – Jul NOT read, no Chronicle verdict, no stage 3)

Owner words: «То есть эта синтетика по которой ты отбраковываешь но по самой синтетике нет вердикта?» · «Нужно прям доебаться я не хочу опять напороться на синтетическое говно без обоснований которое выкидывает сделки». Rows J1 – J3 of `docs/research/reviews/tk1125-turbo-critic-2026-12-20-code-drop-audit.md`. Every reading but the first is **label only, not registered**.

**Result (измерено, stored book of run D):**
- **Bar (b) is the bar that decides R1.** The best R1 block (`s2:3916`, 650 of 729 admitted): **all 79 missing cells fail (b); 74 fail (b) only, 5 fail (b) and another bar** (the earlier line «all 79 fail (b) only» was too strong by 5). The 79 trade 73 – 99 positions per 30 days (none below 50).
- **With (b) not rejecting (bar 0): R1 243 of 243 complete blocks are ≥ 90 % (best 99.6 %), R2 15 of 243 (best 97.1 %), R3 0 (best 81.6 %).** Bar 50: R1 99, R2 0 (best 66.3 %), R3 0 (best 61.9 %). Bar 25: R1 243, R2 0 (best 76.5 %), R3 0 (best 63.9 %). Registered (100): R1 0 (best 89.2 %), R2 0 (47.3 %), R3 0 (36.5 %).
- **Carried centres: 0 in every reading, because the ring is an engine run and was NOT run** (not done). Candidates that pass the plateau rule before the ring (≥ 90 % block admitted, plateau S25 > 0, spike ≤ 1.5, 729-block): registered 0; bar 0: R1 243 + R2 15; bar 50: R1 99; bar 25: R1 243. Stage-1 seeds, six axes and `sensitivity.tsv` are byte-identical in all four readings (same three seeds), so stage 2 as run does not change.
- **S does not read (b): max |S − S registered| = 0 over 44 741 cells in every reading; no sign or rank change.** The cells with few positions score LOWER, not higher: ρ(S, pos30_min) = +0.76 (stage 2); median S 0.54 below 25 positions per 30 days, 6.87 from 100. The top 5 admitted stage-2 cells by S are the same five in all readings and trade 568 – 603 positions per 30 days (live controls 560 / 618).
- **The top plateau centres are not thin cells but are ≈ ⅓ of the control's trading:** `s2:3916` 288 / 188 / 130 positions in Oct / Nov / Dec 1 – 18 against 592 / 688 / 359 (ctrl:0) and 644 / 752 / 396 (ctrl:1). In R2 and R3 the blocks that (b) leaves out hold cells with 7 – 12 positions per 30 days: bar 0 admits them into the block.

### 1. Every admission condition (SPEC § 6.1; registered reading; cells that FAIL it (cells that fail ONLY it); a cell can fail several; ids and counts, `result/reread/conditions.tsv`)

| cond | in plain words (unit) | whose | s1 16 384 | s1b 229 | s2 R1 9 375 | s2 R2 9 375 | s2 R3 9 375 |
|---|---|---|---|---|---|---|---|
| (a) | net ≥ 0 in each of the 3 tune blocks (Oct 31 d, Nov 30 d, Dec 1 – 18), every phase (net $ per block) | owner 28.09 «not minus» in each month (RULEBOOK § 4 line 52; no decision card found by `kb.py find`); «every phase, every block» ours | 6 777 (917) | 37 (11) | 54 (0) | 1 189 (7) | 2 559 (297) |
| (b) | ≥ 100 positions per 30 days in every tune block of every phase (closed one-position walks × 30 ÷ block days) | **ours** (SPEC § 6.1 F12b); the same RULEBOOK line records the owner's «no ≥ 30 trades» for the selection | **10 405 (5 080)** | 2 (0) | **4 692 (4 638)** | **5 995 (3 748)** | **6 755 (2 718)** |
| (c) | net without the 3 best coins ≥ 0 (net $ over the tune blocks) | **ours** (SPEC § 6.1; RULEBOOK § 5 prints it as a robustness line); no owner quote found | 4 500 (54) | 5 (0) | 0 (0) | 1 484 (0) | 3 650 (29) |
| (d) | end-of-tape exits (`how` 3) ≤ 5 % of fills and their net ≤ 10 % of the cell's \|net\| | levels **ours** (F10); the topic is В-333 «нужно четкое обоснование для таймаута» | 369 (58) | 2 (0) | 0 | 0 | 0 |
| (e) | peak open notional ≤ D0 = 10 000 $ (no leverage) | «без плеча» В-274 (and В-268); the value 10 000 $ ours (F2: the control's 9 000 $ rounded up) | 83 (9) | 4 (0) | 0 | 0 | 0 |
| (h) | net $ per 1 000 $ of mean open notional ≥ 0.9 × the same-base live control's median (median over phases) | **ours** (H3) | 2 066 (281) | 46 (17) | 0 | 0 | 77 (54) |
| (p) | every part the book header lists has rows | bookkeeping, no trading content | 0 | 0 | 0 | 0 | 0 |
| (f), (g) | (f) marks windows not joined (> 2 % of fills), (g) prints the netted share: marks, never bars | ours | 0 marked | 0 | 0 | 0 | 0 |
| admitted | all of (a) – (e), (h), (p) hold | | 3 305 | 171 | 4 683 | 3 373 | 2 204 |

Stage 2 together (28 125 cells): (a) 3 802 (304), **(b) 17 442 (11 104 = 39.5 % of the cells)**, (c) 5 134 (29), (h) 77 (54), (d) (e) (p) 0; admitted 10 260. Of the 17 865 cells refused in stage 2, 11 104 (62.2 %) are refused by (b) alone.

### 2. The plateau, three readings (`result/reread/plateau-readings.tsv`, `plateau-top3-per-region.tsv`, `best-block-positions.tsv`, `best-block-refusals.tsv`, `plateau-candidates-top40.tsv`)

| reading | admitted s2 (28 125) | R1 complete / best block % / ≥ 90 % | R2 | R3 | qualify before the ring |
|---|---|---|---|---|---|
| **registered**: (b) = 100 | 10 260 | 243 / 89.2 / 0 | 243 / 47.3 / 0 | 243 / 36.5 / 0 | 0 |
| *label only, not registered*: (b) not rejecting (a column) | 21 364 | 243 / 99.6 / **243** | 243 / 97.1 / **15** | 243 / 81.6 / 0 | R1 243, R2 15 |
| *label only*: (b) = 50 | 15 891 | 243 / 99.6 / 99 | 243 / 66.3 / 0 | 243 / 61.9 / 0 | R1 99 |
| *label only*: (b) = 25 | 18 177 | 243 / 99.6 / 243 | 243 / 76.5 / 0 | 243 / 63.9 / 0 | R1 243 |

Positions per 30 days (`pos30_min` = a cell's lowest (phase, block) value; `pos30_med` = their median) over the 729 cells of the best block: R1 `s2:3916` pos30_min lowest 73 / median 181 (79 cells < 100, 0 < 50); R2 `s2:13291` lowest 10 / median 94 (384 < 100, 243 < 50, 129 < 25); R3 `s2r3:22791` lowest 12 / median 71 (463 < 100, 258 < 50, 225 < 25). Under bar 0 the best R2 block (`s2:13342`, 97.1 %) holds cells down to 6.7 per 30 days (168 below 25); its candidates `s2:13341` (90.1 %, S 2.97, plateau 1.17) are the first R2 pass. Who refuses the best block's missing cells (registered): R1 74 by (b) only + 5 by (b) and another; R2 277 + 107; R3 311 + 152; **0 by a bar other than (b) in all three** (so in R2 and R3 the 90 % bar fails with (b) off for another reason: (a) and (c) remove 2 559 and 3 650 cells of R3).

The top 5 centres by plateau score (month % of D0 = 10 000 $, median of the 4 phases; Dec 1 – 18 is 18 days, per 30 days in the tsv; dd = realised drawdown % of D0; wr = win rate %) — the ranking by plateau does not read (b), so the five are the same in the registered, bar 0 and bar 25 readings, and in bar 50 `s2:5416` leaves and `s2:3942` enters (`result/reread/top5-by-month.tsv`):

| centre (S) | block adm % reg. / bar 0 | pos30 min / med | October: pos · % · dd · wr | November | Dec 1 – 18 (% per 30 d) |
|---|---|---|---|---|---|
| `s2:3916` (7.28) | 89.2 / 99.3 | 180 / 217 | 288 · 24.02 · 4.07 · 79.1 | 188 · 9.01 · 3.65 · 72.8 | 130 · 15.61 (26.01) · 2.67 · 72.8 |
| `s2:3917` (3.89) | 80.1 / 99.3 | 158 / 192 | 245 · 24.19 · 3.71 · 78.2 | 161 · 7.45 · 3.40 · 72.1 | 116 · 16.21 (27.01) · 2.00 · 74.8 |
| `s2:3941` (6.98) | 88.2 / 99.5 | 179 / 212 | 285 · 23.46 · 4.19 · 78.6 | 185 · 8.76 · 3.65 · 72.9 | 128 · 16.20 (27.00) · 2.37 · 73.1 |
| `s2:5416` (8.10) | 38.8 / 99.6 | 81 / 108 | 132 · 18.78 · 3.16 · 79.0 | 88 · 8.56 · 1.56 · 74.6 | 65 · 9.33 (15.55) · 3.03 · 70.9 |
| `s2:4042` (3.25) | 78.6 / 99.3 | 155 / 182 | 240 · 22.93 · 3.70 · 77.7 | 158 · 6.56 · 3.39 · 72.0 | 109 · 14.60 (24.33) · 2.10 · 72.5 |
| ctrl:0 live R3 (2.38) | | 560 / 598 | 592 · 27.87 · 4.84 · 74.2 | 688 · 10.15 · 6.58 · 69.9 | 359 · 5.32 (8.87) · 7.15 · 71.4 |
| ctrl:1 live R2 (3.15) | | 618 / 661 | 644 · 32.47 · 4.88 · 74.7 | 752 · 6.03 · 8.24 · 69.3 | 396 · 10.55 (17.58) · 5.53 · 72.5 |

Against the controls the five earn less in October, about the same in November (6.6 – 9.0 % against 10.2 / 6.0) and more in December 1 – 18; the realised drawdown is lower (3.2 – 4.2 against 4.8 / 4.9 in October, 1.6 – 3.7 against 6.6 / 8.2 in November, 2.0 – 3.0 against 7.2 / 5.5 in December); the win rate is 3 – 5 points higher in October, 2 – 5 in November and about equal in December — at one third of the positions. **A tune score of cells chosen among 44 741 on the same months: a direction, not a result; the check months are unread.**

### 3. Is a centre good only because it trades little?
- S is a function of the month % only: the cross-check (`crosscheck.tsv`) shows 0 admission mismatches between the glue and each reducer run and max |ΔS| = 0, so S neither changes sign nor rank between readings; only the admitted set changes (13 739 → 29 923 cells of all stages at bar 0; 20 806 at 50; 24 227 at 25).
- ρ(S, pos30_min), stage 2: R1 +0.58, R2 +0.75, R3 +0.69, all +0.76 (only the 21 364 cells that pass every bar but (b): +0.74). Cells by pos30_min (stage 2): < 25 → 6 797 cells, 73.2 % with S > 0, median S 0.54; 25 – 50 → 3 911, 83.4 %, 1.16; 50 – 100 → 6 734, 92.6 %, 2.61; ≥ 100 → 10 683, 97.0 %, 6.87 (`pos30-buckets.tsv`). Of the 11 104 cells refused by (b) alone, 99.8 % (< 25), 95.6 % (25 – 50) and 98.3 % (50 – 100) have S > 0.
- Positions per month of the top centres against the live control: above (⅓ of the control in R1; in R2 / R3 the first three candidates have pos30_min 68 – 100).

### 4. Code and files
`alpha-wick retune-report` got `--min-pos-per30 <bar>` (default 100 = registered; 0 = never rejects; a not-100 value puts «READING NOT REGISTERED» on top of the report), the columns `pos30_min`, `pos30_med` at the end of `cells-scored.tsv` (columns 1 – 26 are byte-equal to run D's: md5 e1051590…), and `--top-plateau N` (calendar-month tables for the first N plateau candidates, qualifying ones first). Test `bar_b_is_a_switch_and_the_positions_per_30_days_are_a_column`; `tools/vps-check.sh . all retune` (srv / Sofia): lib tests 1 610 passed, 0 failed, lint gate 8 of 8. Binary `/data/tk1125/retune-reread/bin/alpha-wick` (md5 0eeebc8c…), four runs 22.9 – 25.5 s each (`reread.sh`, outputs `/data/tk1125/retune-reread/{registered,b0,b50,b25}/`); glue `tools/p42/tk1125/retune/reread.py` filters and groups the reducer's stored columns (the block rule of § 6 recomputed from `cells-scored.tsv`: its top-40 list equals the reducer's § 6 table in cell, rank, plateau, block % and qualifies for all four readings; no money is computed in Python); tables `result/reread/` (`reread.md` holds all of them).

**Not done:** the ring (an engine run) — no centre is «carried» in any reading; (a), (c), (h) and the 90 % block bar were not varied (counted only, item 1; the ≥ 85 / 80 / 70 / 50 % block counts are in `plateau-readings.tsv`); R2 / R3 calendar-month tables of their first candidates (only S, positions and m per block are in `plateau-top3-per-region.tsv`); stage 3 and the check months.

## Run E (executor E, 20.12.2026, branch `t3/tk1125-retune-run-e` = re-read @ 3e01f2e08; tune months only, Feb – Jul NOT read, no stage 3)

Owner words: «Нужно прям доебаться я не хочу опять напороться на синтетическое говно без обоснований которое выкидывает сделки» · «То есть эта синтетика по которой ты отбраковываешь но по самой синтетике нет вердикта?». Rule: В-350 (a bar «ours» and «not checked» may only label).

**Result (измерено, tune months; a tune score of cells chosen among 44 798 on the same months: a direction, not a result):**
- **The three rings are positive, in both readings of (b).** Registered reading ((b) = 100 rejects): 0 centres carried (block shares 89.2 / 80.1 / 88.2 % < 90). Label reading ((b) = 0): **3 of 3 carried** (block shares 99.3 / 99.3 / 99.5 %, ring positive, no spike). The ring rule reads S of every ring cell, admitted or not, and S does not read (b), so (b) cannot change the ring verdict; the stricter p25 over the admitted ring cells only is printed too.
- **The three are lattice neighbours, so this is one cluster, not three regions** (`s2:3917` differs from `s2:3916` in E13 1.75 → 2, `s2:3941` in E3 0.275 → 0.3; said in L-1043 before the run). The first qualifying R2 candidate `s2:13341` (plateau 1.17) was not run (not among the first three).
- **(b) removes from their blocks 79 / 145 / 86 of 729 cells = 4.8 / 10.0 / 5.3 % of the block's positions**; from the rings 0 / 2 / 1 of 19 cells. The centres themselves pass (b) at 100 (pos30_min 180 / 158 / 179).
- They trade about **⅓ of the live controls' positions** (`s2:3916`: 288 / 188 / 130 against 592 / 688 / 359 for ctrl:0) at a lower drawdown; October % of D0 is lower than both controls', November is between them, Dec 1 – 18 is higher (table below).

### Chronicle and cells (before the run)
- **Amendment `L-1043`** (kind amend, linked to PS-1432, L-1041, L-1042, TK-1125; the В-350 card is on master, not yet in this branch, so it is named in the text, not linked), recorded 20.12.2026 19:06 (GMT+4) BEFORE any ring cell ran: (b) turned from a rejection into a label **decided AFTER reading the stage-2 tables (post hoc, said in the entry)**; a «Drop basis» table of (a), (b), (c), (d), (e), (h), (p), the 90 % block and the spike bar with whose / formula / checked / cells removed; the centres named (`s2:3916`, `s2:3917`, `s2:3941` = the first three in plateau order among the 258 candidates that qualify before the ring under the label reading: R1 243 + R2 15); the ring as registered; the other bars unchanged; Feb – Jul unread. **By the letter of В-350 the other «ours» / «not checked» bars ((c), (h), the (d) levels, the (e) value, the 90 % block, the spike) may only label too; the order for this run named only (b), so they stay as registered and their label reading was NOT run** (said in L-1043).
- **Ring cells:** `alpha-wickentry retune gen --kind ring --centre s2/cells.tsv:<id> --vary E11,E2,E1,E3,E9,E13 --first-id 0 / 30 / 60` (axes.tsv sha256 d490fe25…, binary md5 ea471ea1…): **19 cells per centre, 57 in all** (the registered ring is ≤ 28 cells per centre; the brief's «729 cells per centre» is the stage-3 neighbourhood, not the ring); `cells-ring-e.tsv` sha256 f320f5fe71b6d04c87263bd65651c5545b355aaeaa68eb4a79064942f7bdf3e1 (equal to `ring/cells.tsv` on srv), group `ring:s2:<id>`.
- **Run (srv, unit `tk1125-retune-ring`, `flock /data/p42-engine.lock`, `MemoryMax=40G`, 8 threads, 4 phases × 3 tune blocks):** wall **116.2 s** (Oct 37.1, Nov 47.4, Dec 31.5), 57 cells, 228 cell-parts, 684 rows, RSS peak 2.85 GB, **1.47 cells·months/s** (run D: 13.3 — every ring cell has its own filter point, 57 of 57 distinct fill sets, filter time 352 thread-s against cell time 310), 4 windows dropped at the Nov 30 tape end (counted, as in stage 2). Against the base 2 109 s (9 375 cells) it is 5.5 %. Outputs `/data/tk1125/retune/ring/` (`book.tsv`, `cells.tsv`, `coin3.tsv`, `run.json`).
- **Reducer** `alpha-wick retune-report` (md5 0eeebc8c…, the re-read binary) on `ctrl + s1 + s1b + s2 + s2r3 + ring`, `--live ctrl:0,ctrl:1`, `coin3-all4.tsv` (= `coin3-all3.tsv` + the ring coin3 with ids qualified `ring:`), `--top-plateau 5`, twice (`run_e.sh`): `--min-pos-per30 100` (registered) 25.8 s, `0` (label) 23.2 s; 44 798 cells = 44 741 + 57 ring; admitted 13 792 (registered; +53 ring cells) / 29 979 (label; +56). **The rows of the 44 741 earlier cells are byte-equal to the re-read's** (`cells-scored.tsv` without the ring rows: md5 51e0f497… registered, abc3aefa… label). Outputs `/data/tk1125/retune-e/{registered,label,tables}/`.

### Rings (p25 of S over the ring cells > 0; `result/run-e/rings.tsv`, `run-e/{registered,label}/retune-report.md` § 6)

| centre | S | plateau p25 | block admitted % registered → label | ring p25 S (the rule) | ring positive | ring cells admitted reg. → label | p25 over admitted ring cells reg. / label | (b) fails in ring | pos30_min of ring, lowest / median |
|---|---|---|---|---|---|---|---|---|---|
| `s2:3916` | 7.28 | 4.45 | 89.2 → 99.3 | 4.34 of 19 (min 2.15) | **yes** | 19 → 19 | 4.34 / 4.34 | 0 | 101 / 179 |
| `s2:3917` | 3.89 | 4.40 | 80.1 → 99.3 | 1.96 of 19 (min −0.65; 1 cell ≤ 0) | **yes** | 16 → 18 | 2.08 / 1.84 | 2 | 86 / 156 |
| `s2:3941` | 6.98 | 4.24 | 88.2 → 99.5 | 4.24 of 19 (min 1.18) | **yes** | 18 → 19 | 4.16 / 4.24 | 1 | 97 / 178 |

Carried by the reducer: registered **0**, label **3**. Spike test pass for all three. No ring cell fails (a), (c) or (h) in either reading. **One ring cell is refused by (d) in both readings: `ring:42` of `s2:3917` (the timeout axis `taux` 0 → 57.14; S 7.48, above the centre's 3.89; the best ring cell of each centre has S 11.52 / 7.94 / 10.83, all above their centres)**; (d) is ours (F10 levels, not checked) and removed 0 of the 28 125 stage-2 cells, so this is its first refusal in these runs; the ring p25 as registered counts the cell either way. Ring cells refused by (b) alone: `ring:33`, `ring:37` (`s2:3917`) and `ring:63` (`s2:3941`).

### Calendar months on D0 = 10 000 $ (median over the 4 phases; band = min … max of the month %; dd = realised drawdown % of D0; loss run = longest run of losing positions, median (max) over phases; `result/run-e/months.tsv`)

| cell | Oct positions | % of D0 (band) | dd % | wr % | loss run | Nov positions | % of D0 (band) | dd % | wr % | loss run | Dec 1 – 18 positions | % of D0 (band) | dd % | wr % | loss run |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `s2:3916` | 288 | 24.02 (21.0 … 33.6) | 4.07 | 79.1 | 3 (3) | 188 | 9.01 (7.7 … 11.2) | 3.65 | 72.8 | 4 (5) | 130 | 15.61 (10.7 … 19.1) | 2.67 | 72.8 | 2 (3) |
| `s2:3917` | 245 | 24.19 (18.7 … 27.8) | 3.71 | 78.2 | 3 (3) | 161 | 7.45 (3.3 … 10.4) | 3.40 | 72.1 | 4 (5) | 116 | 16.21 (10.2 … 18.1) | 2.00 | 74.8 | 2 (2) |
| `s2:3941` | 285 | 23.46 (20.6 … 33.2) | 4.19 | 78.6 | 3 (3) | 185 | 8.76 (7.7 … 11.2) | 3.65 | 72.9 | 4 (5) | 128 | 16.20 (11.5 … 18.9) | 2.37 | 73.1 | 2 (3) |
| ctrl:0 (live R3) | 592 | 27.87 (26.1 … 29.4) | 4.84 | 74.2 | 4 (7) | 688 | 10.15 (6.1 … 14.1) | 6.58 | 69.9 | 4 (6) | 359 | 5.32 (3.3 … 13.4) | 7.15 | 71.4 | 4 (4) |
| ctrl:1 (live R2) | 644 | 32.47 (29.3 … 35.8) | 4.88 | 74.7 | 5 (6) | 752 | 6.03 (2.0 … 7.8) | 8.24 | 69.3 | 4 (5) | 396 | 10.55 (6.9 … 17.5) | 5.53 | 72.5 | 4 (5) |

Per 30 days the Dec 1 – 18 column is 26.0 / 27.0 / 27.0 % for the three centres against 8.86 (ctrl:0) and 17.59 (ctrl:1). October: the centres earn 3.7 – 4.4 points less than ctrl:0 and 8.3 – 9.0 less than ctrl:1; November: 1.1 – 2.7 less than ctrl:0 and 1.4 – 3.0 more than ctrl:1; Dec 1 – 18: 10.3 – 10.9 more than ctrl:0 and 5.1 – 5.7 more than ctrl:1. Their drawdown is below both controls' in all three months; the win rate is 3.5 – 4.9 points higher in October, 2.2 – 3.6 in November, 0.3 – 3.4 in Dec 1 – 18. The phase band of Dec 1 – 18 (10.7 … 19.1 %) is wide: 18 days.

### What bar (b) would remove, with and without it (`result/run-e/b-removed.tsv`; positions = closed one-position walks of the cells in the 3 tune blocks, median phase; net $ = the reducer's per-cell tune net summed over the cells — the cells are alternatives, not a portfolio, so the sum is a size indicator only)

| centre | set | cells failing (b) (alone) | positions: all → failing (b) | net $: all → failing (b) | admitted: (b) = 100 → (b) off | p25 S: all → without the (b)-failing cells |
|---|---|---|---|---|---|---|
| `s2:3916` | block 729 | 79 (74) | 514 652 → 24 779 (4.8 %) | 3 932 868 → 252 161 (6.4 %) | 650 → 724 | 4.45 → 5.08 |
| `s2:3916` | ring 19 | 0 | 11 186 → 0 | 93 774 → 0 | 19 → 19 | 4.34 → 4.34 |
| `s2:3917` | block 729 | 145 (140) | 433 853 → 43 532 (10.0 %) | 3 662 386 → 465 980 (12.7 %) | 584 → 724 | 4.40 → 5.53 |
| `s2:3917` | ring 19 | 2 (2) | 9 617 → 633 (6.6 %) | 83 447 → 4 974 (6.0 %) | 16 → 18 | 1.96 → 2.20 |
| `s2:3941` | block 729 | 86 (82) | 509 467 → 27 056 (5.3 %) | 3 901 146 → 274 761 (7.0 %) | 643 → 725 | 4.24 → 4.83 |
| `s2:3941` | ring 19 | 1 (1) | 10 972 → 347 (3.2 %) | 92 808 → 3 177 (3.4 %) | 18 → 19 | 4.24 → 4.16 |

So (b) was the only bar between the best R1 blocks and the 90 % line: 74 / 140 / 82 of the cells it removes from the three blocks fail nothing else. The cells it removes are the ones with the fewest positions: they are 10.8 – 19.9 % of a block's cells and hold 4.8 – 10.0 % of its positions and 6.4 – 12.7 % of its net (less than an average cell, more per position); removing them RAISES the block's p25 S (4.45 → 5.08, 4.40 → 5.53, 4.24 → 4.83).

### Attack on the result (the seven moves, ours; no critic record yet)
- **What the ring answers:** «does S stay positive when one of the 14 fixed axes moves one level», on the same three tune months the centres were chosen on (post hoc); it is not a test on new months. The check months are unread.
- **One cluster:** three neighbouring cells with 4.4 plateau score each are one finding with three names; the 3 carried are not 3 confirmations.
- **The ring's p25 is over 19 cells** and the registered rule reads every ring cell, admitted or not; the stricter admitted-only p25 gives the same sign for all three in both readings.
- **S** = median over phases of the minimum month % per 30 days, minus ½ the phase band; November (9.0 / 7.5 / 8.8 % of D0) is the minimum block of all three centres, so the 18-day December block is not what sets their S (Dec 26.0 / 27.0 / 27.0 per 30 days).
- **The three trade ⅓ of the control's positions**, so their month % comes from fewer, larger-win trades (win rate 3.5 – 4.9 points higher in October): whether that is a better rule or a smaller sample of the same edge is not decided by a tune table.

**Not done:** stage 3 and the check months (the order); the ring of any candidate beyond the first three (the registered continuation to 10 candidates is not run: all three rings are positive, so nothing asks for it); the label reading of (a), (c), (d), (e), (h), the 90 % block and the spike bar; the leave-one-month-out (reducer only, § 6.4) was not read for these centres; no critic / verifier record.

**Code and files:** `tools/p42/tk1125/retune/run_e.sh` (reducer twice), `ring_e.py` (glue over the reducer's stored columns: rings, (b)-removed, months); tables `result/run-e/` (`run-e.md` holds all of them, `rings.tsv`, `b-removed.tsv`, `months.tsv`, `cells-scored-ring-centres-controls.{registered,label}.tsv`, `{registered,label}/retune-report.md` + `rings-to-run.tsv`, `calmonth-finalists.tsv` (label reading), `cells-ring-e.tsv`, `run.json`, `wall.txt`).

## Run F (executor F, 20.12.2026, branch `t3/tk1125-retune-run-f` = run E @ 2e8cd2067; tune months only, Feb – Jul NOT read, no stage 3)

Owner words: «Нужно прям доебаться я не хочу опять напороться на синтетическое говно без обоснований которое выкидывает сделки» · «Я говорил тестить другие окна». Rule: В-350 (a bar «ours» and «not checked» may only label). Question: the carried centres of run E sit where our own lists end (turbo-critic audit § 2: E1, E11, E12, K2, K3, K4, K5, E6 on R2); is a value BEYOND the list end better?

**Result (измерено, tune months; a tune score of cells picked among 44 837 distinct strings on the same months: a direction, not a result):**
- **Three levels beat their centre by more than the centre's own phase band in 3 of 3 centres: E11 = 0 (no known-wick arming: S +11.6 / +12.1 / +12.4), E12 = 4 320 min (+7.8 / +7.9 / +7.6), K2 f = 0.25 (+6.4 / +7.6 / +5.8; refused by bar (d) in 3 of 3).** E1 (150 / 180 / 240 s) and K3 (2 sigma) rise in 3 of 3 but inside the band (+0.8 … +4.8 against a band of 3.5 / 7.1 / 3.6), K4 (5 400 / 7 200 s) in 2 of 3 (+0.3 … +2.0; −1.6 / −1.2 at `s2:3917`); K5 is flat (+0.03; 0.08 % is −0.3 … −0.4); E6 = 0.25 is worse in 3 of 3 (−1.6 … −2.2). The question per axis is in the table «Does the best value move past the old end».
- **Of the three axes where the centres really sit AT a list end, one moves:** E12 (top end 2 880 min → 4 320 min better, 5 760 min lower: an interior optimum of the new range); K5 (top end 0.0004: 0.0008 is worse, the lower side is flat) and E6 (bottom end 0.5: 0.25 is worse) do not. The other five axes (E1, E11, K2, K3, K4) have the centres INSIDE their lists, so their new levels are jumps to the far side, not steps from a boundary.
- **E11 = 0 doubles S and adds positions (607 / 524 / 597 → 1 024 / 874 / 1 009, +69 / +67 / +69 %).** October, November and Dec 1 – 18 all rise (`s2:3916`: 24.0 / 9.0 / 15.6 → 39.3 / 22.5 / 19.8 % of D0); the lowest block (November) keeps +838 of its +1 343 $ with its 3 best coins taken out. The same holds for E12 = 4 320 min (+437 of +812 $). K2 = 0.25 (+188 of +1 035 $), K3 = 2 (+91 of +686 $) and K4 = 7 200 s (−158 of +283 $) keep little without their 3 best coins.
- **E1 × E11 at the new ends: no pair beats E11 = 0 alone** (S 11.3 … 18.6 against 18.9 / 16.0 / 19.4 alone; −0.4 … −1.9): the window does not add to the loosened arming.
- **Labels (b), (c), (h) would remove 0 of the 48 new cells (0 of 32 850 positions, 0 of 290 817 $ summed over alternatives; lowest pos/30 d among them 127 against the bar 100); (a) and (e) 0; (d) rejects 3 of 48** (K2 = 0.25, 1 640 positions, 20 816 $): their end-of-tape exits are 1.8 – 2.1 % of fills and 13.2 – 14.4 % of |net| and lose 926 – 967 $. Admitted 45 of 48 in both readings. Reducer: carried 0 registered / 3 label, the three centres of run E, unchanged (the `edge` stage is not read by the selection).
- **The re-run centres equal their stored rows:** S 7.2814 / 3.8898 / 6.9845 as stored; book rows byte-equal in 28 of 36 (part × block); the other 8 differ in the last digits of `net_bps_fill` only (max |Δ| 2.84e-14 bps, a float summation order); every money, fill, position column is equal. The 44 798 earlier rows of `cells-scored.tsv` are byte-equal to run E's (md5 b340c20f… registered, dc757864… label).

### Chronicle and cells (before the run)
- **Amendment `L-1044`** (kind amend, linked to PS-1432, L-1043, L-1041, TK-1125), recorded 20.12.2026 19:48 (GMT+4), the run queued 19:49:31: the new levels **decided AFTER reading the stage tables and the audit (post hoc, said in the entry)**; the levels with units in words, where the centres sit; the «Drop basis» table of (b), (c), (h) (labels), (a), (d), (e) (reject), with the counts of run E; the K4 warm-up statement; the trial count (+48); caveats. The K5 level 0.0008 (0.08 %) is an addition of the executor: the centres sit at the TOP end of K5 and the order names only the lower side (0.005 %).
- **Cells:** `alpha-wickentry retune gen --kind edge --centre s2/cells.tsv:<id> --levels 'E1=150,180,240;E11=0;E12=4320,5760;K2=0.25;K3=2;K4=5400,7200;K5=0.00005,0.0008;E6=0.25' --pair E1,E11 --first-id 0 / 30 / 60` (`run_f.sh gen`): per centre 1 re-run of the centre + 13 one-axis cells + 3 pair cells = 17, **51 cells (48 new trials)**; group `edge:s2:<id>`; `cells-edge.tsv` sha256 d2c3645866eb0f8412589224671984db0a6ebe3a21c407b243905a0e1c9488a3 (equal to `edge/cells.tsv` on srv); axes.tsv sha256 d490fe25… unchanged; `alpha-wickentry` md5 7d1c470bef522819fde5d34cfb8f9299 (rebuilt from this branch), the reducer `alpha-wick` md5 821b8fe97c9f55e6a6356ff188f0cc0d.
- **E11 = 0 in code:** one condition in `parse_arm` (`src/wickentry/run.rs`: a wick count `k < 0` is refused, 0 is accepted); `sel_mask` already counts `known wicks in the window >= k`, so k = 0 arms a second by the hour rank alone. The window builder's own «≥ 5 earlier known wicks» rule stays: the windows are the same 4 190 as in run E; only the arming inside them changes. E12 is not read at k = 0 (no cell was run to show it).
- **K4 warm-up effect:** the tape slice starts WARM = 7 200 s before the window start and the filter runs from its start, so NW ≤ 7 200 s is a full window at every armed second (NW = 7 200 s exactly at the window start; the code cap is 7 200 s): nothing is cut at 5 400 / 7 200 s. A longer window carries the wick's own aftermath into sigma (догадка for the positions: 607 → 754 / 809 at 5 400 / 7 200 s).
- **Run (srv, unit `tk1125-retune-edge`, `flock /data/p42-engine.lock`, `MemoryMax=40G`, 8 threads, 4 phases × 3 tune blocks):** wall **201.9 s** (Oct 83.2, Nov 77.5, Dec 41.0), 51 cells, 204 cell-parts, 612 rows, RSS peak 2.83 GB, 0.76 cells·months/s; 4 windows dropped at the Nov 30 tape end (as in run E). Against run E's 116.2 s for 57 cells: 1.74× the wall, 1.94× per cell. **Slow: srv load 13 – 14 on 8 cores during the run (my own `alpha-wick` release build and another run), and the cell thread-seconds are 798 against 310 (long burst windows E1, NW up to 7 200 s, E11 = 0 arms every second of a window); the share of each is not measured («не посчитано»).** Outputs `/data/tk1125/retune-f/edge/` (`book.tsv`, `cells.tsv`, `coin3.tsv`, `run.json`).
- **Reducer** (`run_f.sh reduce`): `alpha-wick retune-report` on `ctrl + s1 + s1b + s2 + s2r3 + ring + edge`, `--finalist-stage edge` (new: calendar-month tables for every edge cell), twice (`--min-pos-per30 100` 26.6 s, `0` 24.6 s); 44 849 cells = 44 798 + 51, distinct canon strings 44 837 (+48), distinct fill sets 41 445 (+48). Outputs `/data/tk1125/retune-f/{registered,label,tables}/`.

### S of every level (registered reading; S is the same in the label reading; dS in brackets; the three centres are one lattice cluster; `result/run-f/cells-edge-scored.tsv`)

| axis (unit) | level | where the centres sit | S `s2:3916` | S `s2:3917` | S `s2:3941` | positions, 3 tune months | bars that reject |
|---|---|---|---|---|---|---|---|
| E1 (seconds) | **75 (centre)** | inside (list 5…120) | 7.28 | 3.89 | 6.98 | 607 / 524 / 597 | — |
| | 150 | | 8.11 (+0.83) | 5.29 (+1.40) | 7.81 (+0.82) | 517 / 454 / 508 | none |
| | 180 | | 8.84 (+1.56) | 5.61 (+1.72) | 8.59 (+1.60) | 496 / 437 / 489 | none |
| | 240 | | 9.56 (+2.28) | 6.53 (+2.64) | 9.40 (+2.41) | 465 / 411 / 457 | none |
| E11 (wicks) | **2 (centre)** | inside (1…3) | 7.28 | 3.89 | 6.98 | 607 / 524 / 597 | — |
| | 0 | | 18.91 (+11.63) | 16.01 (+12.12) | 19.41 (+12.43) | 1024 / 874 / 1009 | none |
| E12 (minutes) | **2 880 (centre)** | TOP end (360…2 880) | 7.28 | 3.89 | 6.98 | 607 / 524 / 597 | — |
| | 4320 | | 15.10 (+7.81) | 11.76 (+7.87) | 14.57 (+7.58) | 702 / 607 / 690 | none |
| | 5760 | | 11.95 (+4.67) | 10.22 (+6.33) | 11.89 (+4.91) | 736 / 636 / 724 | none |
| K2 (f) | **1 (centre)** | inside (0.5…2) | 7.28 | 3.89 | 6.98 | 607 / 524 / 597 | — |
| | 0.25 | | 13.71 (+6.43) | 11.47 (+7.58) | 12.82 (+5.83) | 574 / 500 / 566 | (d) |
| K3 (sigma) | **5 (centre)** | inside (2.5…6) | 7.28 | 3.89 | 6.98 | 607 / 524 / 597 | — |
| | 2 | | 10.41 (+3.12) | 8.66 (+4.77) | 9.71 (+2.73) | 552 / 478 / 544 | none |
| K4 (seconds) | **1 800 (centre)** | inside (600…3 600) | 7.28 | 3.89 | 6.98 | 607 / 524 / 597 | — |
| | 5400 | | 7.76 (+0.48) | 2.32 (-1.57) | 7.32 (+0.34) | 754 / 662 / 739 | none |
| | 7200 | | 9.23 (+1.95) | 2.67 (-1.22) | 8.41 (+1.43) | 809 / 702 / 794 | none |
| K5 (share of price) | **0.0004 (centre)** | TOP end (0.0001…0.0004) | 7.28 | 3.89 | 6.98 | 607 / 524 / 597 | — |
| | 0.00005 | | 7.32 (+0.03) | 3.92 (+0.03) | 7.02 (+0.03) | 608 / 526 / 598 | none |
| | 0.0008 | | 6.87 (-0.41) | 3.60 (-0.29) | 6.58 (-0.41) | 606 / 522 / 596 | none |
| E6 (factor) | **0.5 (centre)** | BOTTOM end (0.5…2) | 7.28 | 3.89 | 6.98 | 607 / 524 / 597 | — |
| | 0.25 | | 5.24 (-2.04) | 2.31 (-1.58) | 4.79 (-2.19) | 1100 / 958 / 1084 | none |

### Calendar months of `s2:3916` at each level (positions · % of D0 = 10 000 $ · realised drawdown % of D0 · win rate % · longest loss run; median over the 4 phases; Dec 1 – 18 is 18 days; the other two centres in `result/run-f/run-f.md`)

| axis | level | S | October | November | Dec 1 – 18 |
|---|---|---|---|---|---|
| — | **centre** | 7.28 | 288 · 24.02 · 4.07 · 79.1 · 3 | 188 · 9.01 · 3.65 · 72.8 · 4 | 130 · 15.61 · 2.67 · 72.8 · 2 |
| E1 | 150 s | 8.11 | 244 · 24.15 · 3.69 · 80.6 · 3 | 166 · 10.18 · 2.55 · 74.3 · 4 | 108 · 10.43 · 2.82 · 72.2 · 2 |
| E1 | 180 s | 8.84 | 232 · 23.64 · 3.69 · 81.1 · 3 | 158 · 10.17 · 2.56 · 74.4 · 4 | 105 · 10.53 · 2.82 · 72.0 · 2 |
| E1 | 240 s | 9.56 | 216 · 23.72 · 3.33 · 81.9 · 2 | 152 · 10.67 · 3.75 · 76.1 · 4 | 98 · 11.31 · 1.52 · 75.0 · 2 |
| E11 | 0 wicks | 18.91 | 446 · 39.32 · 4.59 · 77.5 · 6 | 348 · 22.45 · 5.44 · 75.4 · 4 | 226 · 19.82 · 4.68 · 73.1 · 3 |
| E12 | 4320 min | 15.10 | 322 · 29.18 · 4.07 · 80.0 · 3 | 233 · 17.13 · 3.77 · 73.8 · 4 | 146 · 17.13 · 2.67 · 72.8 · 2 |
| E12 | 5760 min | 11.95 | 326 · 31.32 · 4.07 · 80.2 · 3 | 256 · 14.74 · 5.44 · 72.9 · 5 | 154 · 15.28 · 4.26 · 72.7 · 2 |
| K2 | f = 0.25 | 13.71 | 268 · 31.52 · 5.72 · 79.8 · 4 | 179 · 19.37 · 5.29 · 73.2 · 4 | 126 · 20.20 · 3.89 · 78.3 · 2 |
| K3 | 2 sigma | 10.41 | 260 · 28.92 · 3.97 · 80.0 · 4 | 172 · 15.87 · 3.47 · 76.3 · 3 | 124 · 17.59 · 2.98 · 75.3 · 2 |
| K4 | 5400 s | 7.76 | 352 · 33.01 · 7.73 · 78.6 · 4 | 241 · 12.01 · 4.26 · 75.6 · 4 | 167 · 9.36 · 5.54 · 72.4 · 4 |
| K4 | 7200 s | 9.23 | 382 · 35.52 · 6.58 · 78.8 · 3 | 257 · 11.84 · 4.97 · 74.8 · 4 | 170 · 10.34 · 6.76 · 73.6 · 4 |
| K5 | 0.00005 (0.005 % of the price) | 7.32 | 289 · 24.97 · 4.07 · 79.2 · 3 | 188 · 9.04 · 3.65 · 72.8 · 4 | 130 · 15.61 · 2.67 · 72.8 · 2 |
| K5 | 0.0008 (0.08 % of the price) | 6.87 | 286 · 23.81 · 4.13 · 79.1 · 3 | 189 · 8.74 · 3.65 · 72.9 · 4 | 130 · 15.58 · 2.67 · 72.7 · 2 |
| E6 | 0.25 x | 5.24 | 516 · 50.28 · 6.46 · 79.6 · 4 | 334 · 7.34 · 6.74 · 70.3 · 8 | 241 · 18.53 · 7.02 · 71.2 · 4 |

### Does the best value move past the old end (label, not a verdict; the rule was written before the numbers: «beats» = S above the centre's own, «clears the band» = the gain above the centre's phase band of its lowest block, 3.46 / 7.12 / 3.55 % — the only noise yardstick the book has; `result/run-f/moves.tsv`)

| axis | beats the centre | clears the phase band | moves past the old end | best level at the top of the new range |
|---|---|---|---|---|
| E1 | 3 of 3 | 0 of 3 | **inside the band** | yes |
| E11 | 3 of 3 | 3 of 3 | **yes** | one level |
| E12 | 3 of 3 | 3 of 3 | **yes** | yes |
| K2 | 3 of 3 | 3 of 3 | **yes** | one level |
| K3 | 3 of 3 | 0 of 3 | **inside the band** | one level |
| K4 | 2 of 3 | 0 of 3 | **partly** | yes |
| K5 | 3 of 3 | 0 of 3 | **inside the band** | yes |
| E6 | 0 of 3 | 0 of 3 | **no** | one level |

### Labels (b), (c), (h) and the rejecting bars over the 48 new cells (`result/run-f/labels.tsv`; a cell is removed whole)

| bar | cells failing | positions in them | net $ in them |
|---|---|---|---|
| (b) < 100 positions per 30 days in some block of some phase (ours, label) | 0 of 48 | 0 of 32 850 | 0 of 290 817 |
| (c) net without the 3 best coins < 0 (ours, label) | 0 of 48 | 0 | 0 |
| (h) net per 1 000 $ of mean open notional < 0.9 × the live control's (ours, label) | 0 of 48 | 0 | 0 |
| (a) net < 0 in a block of some phase (rejects) | 0 of 48 | 0 | 0 |
| (d) end-of-tape exits too many (ours F10 levels; rejects as ordered) | 3 of 48 (K2 = 0.25 at the three centres) | 1 640 | 20 816 |
| (e) peak open notional above D0 (rejects) | 0 of 48 | 0 | 0 |

For scale, in run E (b) alone removed 79 / 145 / 86 of the 729 cells around the three centres (4.8 / 10.0 / 5.3 % of the block's positions): the new cells sit near the centres, so none of them is that thin.

### Attack on the result (the seven moves, ours; no critic record yet)
- **What the table answers:** «does a value outside the stage-1 list give a higher tune S than the centre»; the same three tune months that chose the centres and the lists; 48 more trials added post hoc. It is not a test on new months and not a carried centre: no ring, no 729-block, no leave-one-month-out was run for any edge cell.
- **One cluster:** the three centres are lattice neighbours (L-1043), so «3 of 3» is one finding with three names.
- **The gain is not the same size of finding everywhere:** E11 = 0 and E12 = 4 320 clear the band and hold without the 3 best coins; K2 = 0.25, K3 = 2 and K4 = 7 200 rest mostly on the 3 best coins of November (the share of the block's net held by them 72 – 92 % against 66 / 85 / 66 % at the centres). Two axes (E1 up to 240 s, K4 up to 7 200 s) have the best level at the top of the new range again: the edge moved, not found.
- **E11 = 0 turns the known-wick arming off inside the windows we have;** the arming rule («≥ k known wicks in the last w minutes») is our formula for the owner's notion and was never checked as a detector (audit item 5): its removal makes the strategy trade every window of a top-N coin, 69 % more positions with a higher S; whether those windows are the ones he means is not decided by a tune table.
- **(d) is the only bar that rejects any of the new cells, and it is «ours»:** under В-350 it may only label; the order for this run keeps it rejecting, so the K2 = 0.25 cells (S 13.7 / 11.5 / 12.8, the strongest K2 level) are outside the admitted set; their end-of-tape exits lose 926 – 967 $ (13 – 14 % of |net|), so the label reading of (d) would move S down by an amount that is not computed.
- **The wall and the load:** 201.9 s is not comparable one-to-one with run E's 116.2 s (load, cell cost).

**Not done:** stage 3 and the check months (the order); a ring or a 729-block around any edge cell (the registered way to carry a new centre); the label reading of (a), (d), (e); levels between the old end and the new ones (E1 120 – 150 s, K4 3 600 – 5 400 s) and beyond them (E1 above 240 s, E12 above 5 760 min, K4 above 7 200 s: the code caps NW at 7 200 s); pairs other than E1 × E11 (E11 = 0 with K2 / K3 / E12 inert); leave-one-month-out for the edge cells; no critic / verifier record.

**Code and files:** `src/wickentry/retune/stages.rs` (`edge_cells`, `parse_levels`), `mod.rs` + `src/bin/alpha-wickentry.rs` (`gen --kind edge --levels --pair`), `src/wickentry/run.rs` (`parse_arm` k = 0), `src/wickwalk/retunesel.rs` + `retunereport.rs` + `src/bin/alpha-wick.rs` (stage `edge`, `--finalist-stage`); tests `edge_cells_move_one_axis_past_the_list_and_cross_the_pair`, `an_arm_of_zero_wicks_parses_and_a_negative_one_does_not`; checks `bash tools/vps-check.sh . all retune` on the srv runner: `cargo fmt --check`, `clippy -D warnings`, lint gate, 1 612 lib tests passed, 0 failed (exit 0). Glue `tools/p42/tk1125/retune/run_f.sh` (gen, reducer twice), `edge_f.py` (tables); tables `result/run-f/` (`run-f.md` holds all of them, `cells-edge-scored.tsv`, `moves.tsv`, `labels.tsv`, `equality.tsv`, `cells-scored-edge-centres-controls.{registered,label}.tsv`, `calmonth-finalists-edge-controls.label.tsv`, `{registered,label}/retune-report.md`, `cells-edge.tsv`, `run.json`, `stdout.json`, `wall.txt`).

## Run H (executor H, 20.12.2026, branch `t3/tk1125-retune-run-h` = run F @ 5b55c3bc1; tune months only, Feb – Jul NOT read, no stage 3)

Owner words: «Нужно прям доебаться я не хочу опять напороться на синтетическое говно без обоснований которое выкидывает сделки» · В-349 «делай, прогоняй на скорость надо быстро чтобы». Rule: В-350 (a bar «ours» and «not checked» may only label; in this run (b), (c), (d), (h) label, (a), (e), (p) reject). Question: run F moved ONE axis at a time around `s2:3916` and found E11 = 0 (no arming by known wicks), E12 = 4 320 min and K2 f = 0.25 beyond the lists; do the winners add up when they sit in one cell?

**Result (измерено, tune months; a tune score of the best of 120 distinct books picked on the same three months that picked the centre and the levels: a direction, not a result):**
- **The combination adds, and K2 carries most of it.** Best distinct book `E11 0 · E1 120 s · K2 f 0.125 · K3 2 sigma`: **S 29.01** against the centre 7.28, run F's best single axis (E11 = 0) 18.91, ctrl:0 2.38, ctrl:1 3.15; +10.10 over run F's best, above the larger phase band (3.91 / 7.06), so «adds» by the rule written before the numbers (a label). 150 of 240 cells beat 18.91. Median S by level: **K2 f 0.125 / 0.25 / 0.5 / 1 = 23.8 / 22.4 / 17.5 / 17.1** (K2 0.5 and 1 sit below E11 = 0 alone); E1 120 / 180 / 240 / 300 / 360 s = 23.8 / 20.1 / 20.1 / 19.8 / 17.4; K3 1.5 / 2 / 2.5 sigma = 19.3 / 20.6 / 21.2.
- **120 distinct books in 240 cells (измерено, `fp_in` / `fp_all`; `run.json`: 121 fill sets with the centre).** E11 = 1 with E12 = 4 320 or 5 760 min is bit-equal to E11 = 0 in **120 of 120 pairs**: with a window of 3 days or more every armed second of our windows already has a known wick, so the arming reads the hour rank alone. E11 = 1 at 2 880 min is a different book in 60 of 60 pairs (median S 19.7 against 20.4). The pair E11 × E12 carries two results, not four; the literal first 10 cells by S are 4 books, so the tables below give the top 10 DISTINCT books.
- **The best sits at the low edge of the new ranges on K2 (f 0.125: 6 of the top 10 books), E1 (120 s, the bottom of 120 … 360 s: 6 of 10) and E11 (0: 9 of 10); K3 = 2 is inside 1.5 … 2.5.** The edge moved again: K2 below 0.125 and E1 between 75 and 120 s were not run.
- **Calendar months, % of D0 = 10 000 $ (best book / centre / ctrl:0 / ctrl:1): October 40.8 / 24.0 / 27.9 / 32.5; November 31.0 / 9.0 / 10.2 / 6.0; Dec 1 – 18 23.4 / 15.6 / 5.3 / 10.6.** Positions 370 / 302 / 204 against ctrl:0 592 / 688 / 359 (about half). Drawdown October **9.68 %** against 4.07 / 4.84 / 4.88 (twice the controls'), November 5.96 against 3.65 / 6.58 / 8.24, Dec 4.60 against 2.67 / 7.15 / 5.53. Win rate 76.7 / 74.4 / 77.2 against 74.2 / 69.9 / 71.4 (ctrl:0).
- **Labels: (b) 0 and (c) 0 of 240; (d) 60 of 240 = every K2 = 0.125 cell; (h) 100 of 240 = every K2 = 0.125 and 40 of the 60 K2 = 0.25 cells; (a), (e), (p) 0 of 240, so nothing is rejected.** The top 5 books (K2 = 0.125) carry (d)(h). 140 of 240 cells (70 books) carry no label; the best of them: S 25.99 (E11 0 · E1 180 s · K2 0.25 · K3 2.5; 828 positions, 9 209 $ against the best book's 874 and 9 853 $). Peak open notional is 0.50 – 0.55 of D0 in every cell (ctrl:0 and ctrl:1 0.90).
- **Equality and carry:** the re-run centre has S 7.2814 as stored; 6 of 12 book rows byte-equal, the other 6 differ in `net_bps_fill` only (max 2.84e-14 bps, float summation order). The 44 798 earlier rows of `cells-scored.tsv` are byte-equal to run F's (md5 b340c20f… registered, dc757864… label); reducer carried 0 registered / 3 label, the three centres of run E, unchanged (the `edge` stage is not read by the selection).

### Chronicle and cells (before the run)
- **Amendment `L-1045`** (kind amend, linked to PS-1432, L-1041, L-1043, L-1044, TK-1125), recorded 20.12.2026 20:20 (GMT+4), the run queued after it: the grid **decided AFTER reading run F (post hoc, said in the entry)**; the five axes and their levels with units in words; E12 at E11 = 0 inert by code (`sel_mask`: `count >= k`); the «Drop basis» table of (b), (c), (h), **(d) moved from reject to label** (В-350: levels ours, F10, not checked), (a), (e), (p) (reject), with the counts of runs E and F; the reading rule (top 10, «edge», «adds»); the trial count and caveats. The В-350 card is on master, not in this branch, so it is named in the text, not linked (the Chronicle refused the link). **The entry said «240 new trials / 45 077 distinct cells» by base strings; by books the run has 120 + the centre (see the Result), so every later label reads the book count (`L-1046`, kind measure, records the realised counts).**
- **Cells:** `alpha-wickentry retune gen --kind joint --centre s2/cells.tsv:3916 --levels 'E11=0,1;E12=2880,4320,5760;E1=120,180,240,300,360;K2=0.125,0.25,0.5,1;K3=1.5,2,2.5' --collapse E12@E11=0 --group edge:s2:3916` (`run_h.sh gen`): row 0 = the centre re-run; E11 = 0: 5 × 4 × 3 = 60 cells (E12 left at the centre's 2 880, inert); E11 = 1: 3 × 5 × 4 × 3 = 180 cells; **240 grid cells + 1 re-run = 241 rows, 241 distinct base strings**; none equals a run-F cell (every grid cell moves E1 off 75 s and K3 off 5); `cells-joint.tsv` sha256 fcee6b416f6bb72178175ccb804b7fa4d79a0d7e270b94935df1a7f5cb1610f1; axes.tsv sha256 d490fe25… unchanged; `alpha-wickentry` md5 e5e03f7d55a761d12dd04eebfa4439d6 (built on srv from this branch, before the last test-only edit), the reducer `alpha-wick` md5 821b8fe97c9f55e6a6356ff188f0cc0d (run F's, unchanged). The stage label is `edge` (the reducer binary knows no other non-selecting stage), the group `edge:s2:3916`; the cells differ from run F's by the directory `/data/tk1125/retune-h/`.
- **Run (srv, unit `tk1125-retune-h`, `flock /data/p42-engine.lock`, `MemoryMax=40G`, 8 threads, 4 phases × 3 tune blocks; the lock was free, no queue):** wall **162.0 s** (Oct 66.7, Nov 60.7, Dec 34.4), 241 cells, 964 cell-parts, 2 892 rows, RSS peak 3.0 GB, **4.46 cells·months/s** (run F 0.76, run E 1.47); thread-s: cell 994, filter 107, decode 96, tape arrays 58; 4 windows dropped at the Nov 30 tape end (as in runs E and F); load 5.7 – 7.5 of 8 during the run (another unit on srv). `distinct_fp_cell_parts` 484 of 964 (50.2 %), `distinct_fp_cells` 121. Against the base 201.9 s (51 cells, run F): 0.80× the wall for 4.7× the cells (0.17× per cell; the long-window E11 = 0 cells of run F cost 15.6 thread-s per cell, these 4.1). Outputs `/data/tk1125/retune-h/edge/`.
- **Reducer** (`run_h.sh reduce`): `alpha-wick retune-report` on `ctrl + s1 + s1b + s2 + s2r3 + ring + edge` (this run's), `--finalist-stage edge`, twice (`--min-pos-per30 100` 31.1 s, `0` 28.7 s); 45 039 cells = 44 798 + 241; the tables by `joint_h.py` (glue over the stored columns: § 1 – § 7, `result/run-h/run-h.md`).

### Which bars reject and which label (В-350; `result/run-h/labels.tsv`; positions = closed one-position walks of the cells in the 3 tune blocks, median phase; net $ = the reducer's tune net, the cells are alternatives, so the sum is a size indicator only)

| bar | in this run | cells failing | positions in those cells (3 tune months, median phase) | net $ in those cells (tune; alternatives, a size indicator) | highest S among them |
|---|---|---|---|---|---|
| (a) net $ < 0 in a tune block of some phase (owner «not minus» per month; every phase / block is ours) | REJECTS | 0 of 240 | 0 of 186088 | 0 of 1,956,486 | — |
| (e) peak open notional above D0 = 10 000 $ (his «без плеча», our value) | REJECTS | 0 of 240 | 0 of 186088 | 0 of 1,956,486 | — |
| (p) a phase the header lists has no rows (structural) | REJECTS | 0 of 240 | 0 of 186088 | 0 of 1,956,486 | — |
| (b) positions per 30 days < 100 in some tune block of some phase (ours) | label | 0 of 240 | 0 of 186088 | 0 of 1,956,486 | — |
| (c) net $ without the 3 best coins < 0 (ours) | label | 0 of 240 | 0 of 186088 | 0 of 1,956,486 | — |
| (d) end-of-tape exits too many: > 5 % of fills or > 10 % of |net| (levels ours, F10; MOVED to a label in this run) | label | 60 of 240 | 45964 of 186088 | 535,923 of 1,956,486 | 29.01 |
| (h) net $ per 1 000 $ of mean open notional < 0.9 x the live control's (ours) | label | 100 of 240 | 76274 of 186088 | 853,340 of 1,956,486 | 29.01 |

### Does the combination of E11 = 1 and a long arming window repeat E11 = 0? (cells paired by E1, K2, K3)

| cells | pairs | same fill set as the E11 = 0 cell | same book as the E11 = 0 cell |
|---|---|---|---|
| E11 = 1, E12 = 2880 min | 60 | 0 of 60 | 0 of 60 |
| E11 = 1, E12 = 4320 min | 60 | 60 of 60 | 60 of 60 |
| E11 = 1, E12 = 5760 min | 60 | 60 of 60 | 60 of 60 |

### Top 10 DISTINCT books by S (registered reading of S, which is the same in the label reading; the cells that carry the same book are named in the last column; the centre and both controls below; `result/run-h/top10.tsv`)

| rank | E11 (wicks) | E12 (min) | E1 (s) | K2 (f) | K3 (sigma) | S | lowest block | phase band of it, % | positions (3 tune months) | net $ (tune) | pos/30d min | October | November | Dec 1-18 | labels failing | peak open / D0 | equal cells (E11·E12) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | 2880 | 120 | 0.125 | 2 | 29.01 | November | 3.91 | 874 | 9853 | 288 | 370 · 40.82 · 9.68 · 76.7 · 4 | 302 · 30.97 · 5.96 · 74.4 · 4 | 204 · 23.43 · 4.60 · 77.2 · 4 | (d) (h) | 0.50 | 1·4320, 1·5760 |
| 2 | 0 | 2880 | 120 | 0.125 | 2.5 | 27.72 | November | 6.39 | 884 | 10127 | 293 | 373 · 42.09 · 9.68 · 77.1 · 3 | 304 · 30.91 · 6.28 · 73.4 · 4 | 204 · 25.22 · 4.64 · 76.9 · 4 | (d) (h) | 0.50 | 1·4320, 1·5760 |
| 3 | 0 | 2880 | 120 | 0.125 | 1.5 | 26.91 | November | 5.96 | 832 | 9427 | 282 | 354 · 40.79 · 8.68 · 78.8 · 3 | 293 · 30.39 · 6.17 · 76.9 · 4 | 194 · 22.72 · 4.35 · 76.2 · 4 | (d) (h) | 0.50 | 1·4320, 1·5760 |
| 4 | 0 | 2880 | 180 | 0.125 | 2 | 26.35 | November | 5.75 | 814 | 9383 | 270 | 342 · 40.22 · 9.94 · 77.7 · 3 | 281 · 29.22 · 5.74 · 75.6 · 4 | 191 · 22.35 · 4.51 · 78.0 · 4 | (d) (h) | 0.50 | 1·4320, 1·5760 |
| 5 | 1 | 2880 | 120 | 0.125 | 2 | 26.32 | November | 5.53 | 866 | 9382 | 284 | 366 · 38.73 · 9.68 · 76.5 · 4 | 297 · 29.08 · 5.96 · 74.1 · 4 | 203 · 23.07 · 4.60 · 77.1 · 4 | (d) (h) | 0.50 | — |
| 6 | 0 | 2880 | 120 | 0.25 | 2 | 26.13 | November | 7.20 | 873 | 9426 | 292 | 372 · 41.34 · 13.00 · 76.9 · 4 | 300 · 32.66 · 4.57 · 77.2 · 4 | 204 · 19.86 · 4.68 · 77.6 · 3 | (h) | 0.50 | 1·4320, 1·5760 |
| 7 | 0 | 2880 | 180 | 0.25 | 2.5 | 25.99 | November | 7.21 | 828 | 9209 | 276 | 352 · 40.52 · 10.96 · 77.3 · 4 | 286 · 29.60 · 4.66 · 75.7 · 4 | 193 · 20.63 · 4.21 · 77.9 · 3 | none | 0.50 | 1·4320, 1·5760 |
| 8 | 0 | 2880 | 180 | 0.25 | 2 | 25.68 | December | 7.10 | 815 | 8880 | 271 | 346 · 38.16 · 12.30 · 77.5 · 4 | 280 · 31.96 · 4.59 · 77.6 · 4 | 190 · 18.67 · 4.63 · 77.9 · 3 | none | 0.50 | 1·4320, 1·5760 |
| 9 | 0 | 2880 | 120 | 0.25 | 2.5 | 25.56 | November | 7.86 | 890 | 9566 | 296 | 380 · 43.98 · 11.28 · 75.6 · 4 | 308 · 29.49 · 4.95 · 76.0 · 4 | 206 · 21.33 · 4.34 · 77.4 · 3 | (h) | 0.50 | 1·4320, 1·5760 |
| 10 | 0 | 2880 | 300 | 0.125 | 2 | 25.24 | November | 2.72 | 728 | 8714 | 242 | 305 · 39.64 · 9.59 · 77.4 · 4 | 255 · 26.61 · 7.15 · 76.7 · 4 | 167 · 20.57 · 4.69 · 76.7 · 4 | (d) (h) | 0.55 | 1·4320, 1·5760 |
| centre `s2:3916` (re-run) | 2 | 2880 | 75 | 1 | 5 | 7.28 | November | 3.46 | 607 | 5213 | 180 | 288 · 24.02 · 4.07 · 79.1 · 3 | 188 · 9.01 · 3.65 · 72.8 · 4 | 130 · 15.61 · 2.67 · 72.8 · 2 | none | 0.50 | — |
| ctrl:0 (live R3) | — | — | — | — | — | 2.38 | December | 7.93 |  | 4408 | 560 | 592 · 27.87 · 4.84 · 74.2 · 4 | 688 · 10.15 · 6.58 · 69.9 · 4 | 359 · 5.32 · 7.15 · 71.4 · 4 | none | 0.90 | — |
| ctrl:1 (live R2) | — | — | — | — | — | 3.15 | November | 5.76 |  | 5003 | 618 | 644 · 32.47 · 4.88 · 74.7 · 5 | 752 · 6.03 · 8.24 · 69.3 · 4 | 396 · 10.55 · 5.53 · 72.5 · 4 | none | 0.90 | — |

### Calendar months of the same cells (% of D0 = 10 000 $ with the min … max over the 4 phases; dd = realised drawdown % of D0; wr = win rate %; loss run = longest run of losing positions, median (max); `result/run-h/months-top10.tsv`)

| cell | E11 · E12 · E1 · K2 · K3 | October positions | October % of D0 (band) | dd % | wr % | loss run | November positions | November % of D0 (band) | dd % | wr % | loss run | Dec 1-18 positions | Dec 1-18 % of D0 (band) | dd % | wr % | loss run |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 0·2880·120·0.125·2 | 370 | 40.82 (36.4 … 48.6) | 9.68 | 76.7 | 4 (4) | 302 | 30.97 (29.2 … 33.1) | 5.96 | 74.4 | 4 (5) | 204 | 23.43 (22.7 … 33.1) | 4.60 | 77.2 | 4 (5) |
| 2 | 0·2880·120·0.125·2.5 | 373 | 42.09 (36.0 … 51.2) | 9.68 | 77.1 | 3 (3) | 304 | 30.91 (27.0 … 33.4) | 6.28 | 73.4 | 4 (4) | 204 | 25.22 (24.5 … 32.9) | 4.64 | 76.9 | 4 (4) |
| 3 | 0·2880·120·0.125·1.5 | 354 | 40.79 (37.8 … 48.8) | 8.68 | 78.8 | 3 (4) | 293 | 30.39 (24.8 … 30.8) | 6.17 | 76.9 | 4 (4) | 194 | 22.72 (17.8 … 30.0) | 4.35 | 76.2 | 4 (5) |
| 4 | 0·2880·180·0.125·2 | 342 | 40.22 (34.7 … 43.4) | 9.94 | 77.7 | 3 (4) | 281 | 29.22 (27.7 … 33.5) | 5.74 | 75.6 | 4 (5) | 191 | 22.35 (21.8 … 31.9) | 4.51 | 78.0 | 4 (5) |
| 5 | 1·2880·120·0.125·2 | 366 | 38.73 (34.6 … 46.9) | 9.68 | 76.5 | 4 (4) | 297 | 29.08 (26.1 … 31.7) | 5.96 | 74.1 | 4 (5) | 203 | 23.07 (22.2 … 33.0) | 4.60 | 77.1 | 4 (5) |
| 6 | 0·2880·120·0.25·2 | 372 | 41.34 (29.3 … 42.5) | 13.00 | 76.9 | 4 (5) | 300 | 32.66 (30.7 … 37.0) | 4.57 | 77.2 | 4 (4) | 204 | 19.86 (14.8 … 31.0) | 4.68 | 77.6 | 3 (4) |
| 7 | 0·2880·180·0.25·2.5 | 352 | 40.52 (33.3 … 43.6) | 10.96 | 77.3 | 4 (4) | 286 | 29.60 (25.0 … 33.2) | 4.66 | 75.7 | 4 (5) | 193 | 20.63 (15.4 … 31.1) | 4.21 | 77.9 | 3 (3) |
| 8 | 0·2880·180·0.25·2 | 346 | 38.16 (31.1 … 41.0) | 12.30 | 77.5 | 4 (5) | 280 | 31.96 (29.0 … 34.6) | 4.59 | 77.6 | 4 (4) | 190 | 18.67 (13.9 … 29.5) | 4.63 | 77.9 | 3 (4) |
| 9 | 0·2880·120·0.25·2.5 | 380 | 43.98 (32.9 … 46.1) | 11.28 | 75.6 | 4 (4) | 308 | 29.49 (26.8 … 35.8) | 4.95 | 76.0 | 4 (7) | 206 | 21.33 (16.0 … 32.0) | 4.34 | 77.4 | 3 (3) |
| 10 | 0·2880·300·0.125·2 | 305 | 39.64 (36.5 … 40.8) | 9.59 | 77.4 | 4 (4) | 255 | 26.61 (24.7 … 27.5) | 7.15 | 76.7 | 4 (5) | 167 | 20.57 (19.1 … 29.1) | 4.69 | 76.7 | 4 (5) |
| centre | 2·2880·75·1·5 | 288 | 24.02 (21.0 … 33.6) | 4.07 | 79.1 | 3 (3) | 188 | 9.01 (7.7 … 11.2) | 3.65 | 72.8 | 4 (5) | 130 | 15.61 (10.7 … 19.1) | 2.67 | 72.8 | 2 (3) |
| ctrl:0 | live | 592 | 27.87 (26.1 … 29.4) | 4.84 | 74.2 | 4 (7) | 688 | 10.15 (6.1 … 14.1) | 6.58 | 69.9 | 4 (6) | 359 | 5.32 (3.3 … 13.4) | 7.15 | 71.4 | 4 (4) |
| ctrl:1 | live | 644 | 32.47 (29.3 … 35.8) | 4.88 | 74.7 | 5 (6) | 752 | 6.03 (2.0 … 7.8) | 8.24 | 69.3 | 4 (5) | 396 | 10.55 (6.9 … 17.5) | 5.53 | 72.5 | 4 (5) |

### Does the best sit at an edge of the new ranges (top 10 distinct books; `result/run-h/edges.tsv`)

| axis | range of this grid (low … high) | level of the best cell | the best cell sits at | top 10: levels at edge / interior | levels present in the top 10 |
|---|---|---|---|---|---|
| E11 — known wicks to arm (count) | 0 … 1 (2 levels) | 0 | low edge | 1 high edge, 9 low edge | 0, 1 |
| E12 — arming window (min) | 2880 … 5760 (3 levels) | 2880 | low edge | 10 low edge | 2880 |
| E1 — burst window W (s) | 120 … 360 (5 levels) | 120 | low edge | 4 interior, 6 low edge | 120, 180, 300 |
| K2 — exit-memory factor f | 0.125 … 1 (4 levels) | 0.125 | low edge | 4 interior, 6 low edge | 0.125, 0.25 |
| K3 — innovation clip (sigma) | 1.5 … 2.5 (3 levels) | 2 | interior | 3 high edge, 6 interior, 1 low edge | 1.5, 2, 2.5 |

### S by level (eligible cells; E12 only over E11 = 1; `result/run-h/levels.tsv`)

| axis | level | eligible cells | distinct books | median S | best S | best cell id | cells with S above run F's best single (18.91) |
|---|---|---|---|---|---|---|---|
| E11 | 0 | 60 | 60 | 20.37 | 29.01 | 2 | 39 |
| E11 | 1 | 180 | 120 | 20.03 | 29.01 | 122 | 111 |
| E12 | 2880 | 60 | 60 | 19.68 | 26.32 | 62 | 33 |
| E12 | 4320 | 60 | 60 | 20.37 | 29.01 | 122 | 39 |
| E12 | 5760 | 60 | 60 | 20.37 | 29.01 | 182 | 39 |
| E1 | 120 | 48 | 24 | 23.80 | 29.01 | 2 | 45 |
| E1 | 180 | 48 | 24 | 20.11 | 26.35 | 14 | 27 |
| E1 | 240 | 48 | 24 | 20.11 | 25.06 | 26 | 32 |
| E1 | 300 | 48 | 24 | 19.76 | 25.24 | 38 | 31 |
| E1 | 360 | 48 | 24 | 17.37 | 23.74 | 50 | 15 |
| K2 | 0.125 | 60 | 30 | 23.83 | 29.01 | 2 | 56 |
| K2 | 0.25 | 60 | 30 | 22.42 | 26.13 | 5 | 54 |
| K2 | 0.5 | 60 | 30 | 17.54 | 23.80 | 9 | 23 |
| K2 | 1 | 60 | 30 | 17.06 | 22.45 | 10 | 17 |
| K3 | 1.5 | 80 | 40 | 19.34 | 26.91 | 1 | 45 |
| K3 | 2 | 80 | 40 | 20.57 | 29.01 | 2 | 47 |
| K3 | 2.5 | 80 | 40 | 21.21 | 27.72 | 3 | 58 |

### Labels (d) and (h) of the top 10 books: end-of-tape exits and money per open notional (3 tune months, median phase; the guard of (h) is 0.9 × the control's median: 197 350 (R3) / 189 319 (R2); `result/run-h/labels-d-h-top10.tsv`)

| rank | E11·E12·E1·K2·K3 | fills | end-of-tape exits | % of fills | net $ | net $ of the end-of-tape exits | % of |net| | net $ per 1 000 $ of mean open notional | labels (d) (h) |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0·2880·120·0.125·2 | 1746 | 64 | 3.7 | 9,853 | -1,325 | 13.4 | 122,090 | (d)(h) |
| 2 | 0·2880·120·0.125·2.5 | 1754 | 76 | 4.4 | 10,127 | -1,663 | 16.4 | 117,144 | (d)(h) |
| 3 | 0·2880·120·0.125·1.5 | 1688 | 56 | 3.3 | 9,427 | -1,153 | 12.2 | 125,080 | (d)(h) |
| 4 | 0·2880·180·0.125·2 | 1626 | 62 | 3.8 | 9,383 | -1,210 | 12.9 | 126,301 | (d)(h) |
| 5 | 1·2880·120·0.125·2 | 1718 | 64 | 3.7 | 9,382 | -1,325 | 14.1 | 118,673 | (d)(h) |
| 6 | 0·2880·120·0.25·2 | 1760 | 12 | 0.7 | 9,426 | -579 | 6.1 | 188,843 | (h) |
| 7 | 0·2880·180·0.25·2.5 | 1656 | 16 | 0.9 | 9,209 | -565 | 6.1 | 192,877 |  |
| 8 | 0·2880·180·0.25·2 | 1635 | 12 | 0.7 | 8,880 | -545 | 6.1 | 194,549 |  |
| 9 | 0·2880·120·0.25·2.5 | 1778 | 16 | 0.9 | 9,566 | -647 | 6.8 | 184,438 | (h) |
| 10 | 0·2880·300·0.125·2 | 1454 | 56 | 3.8 | 8,714 | -1,182 | 13.6 | 129,534 | (d)(h) |
| ctrl:0 | live |  |  |  |  |  |  | 219,277 |  |
| ctrl:1 | live |  |  |  |  |  |  | 210,354 |  |
| centre | 2·2880·75·1·5 | 1190 | 0 | 0.0 | 5,213 | 0 | 0.0 | 559,243 |  |

### Run F's single-axis cells at the same centre against the best grid cell (`result/run-h/run-h.md` § 5)

| run F single-axis cell at `s2:3916` | S | lowest block | phase band, % | net $ (tune) | pos/30d min |
|---|---|---|---|---|---|
| E11 = 0 | 18.91 | November | 7.06 | 8504 | 344 |
| E12 = 4320 | 15.10 | November | 4.07 | 6658 | 222 |
| K2 = 0.25 | 13.71 | November | 11.32 | 7070 | 170 |
| E12 = 5760 | 11.95 | November | 5.57 | 6461 | 237 |
| K3 = 2 | 10.41 | November | 10.93 | 6010 | 167 |
| E1 = 240 | 9.56 | November | 2.22 | 4736 | 149 |
| centre (run F re-run) | 7.28 | November |  |  |  |

### Attack on the result (the seven moves, ours; no critic record yet)
- **What the table answers:** «does a cell that holds run F's winners together have a higher tune S than the best of them alone»; the grid was chosen after reading run F on these same three months, the centre was picked among 44 741 cells on them too; the best of 120 distinct books is a tune score, not a test on new months and not a carried centre: no ring, no 729-block, no leave-one-month-out was run. The levels beyond run F's (E1 300 / 360 s, K2 0.125, K3 1.5) are new to every table.
- **120 books, not 240:** a reader of the cell count would see 240 trials; the cells at E11 = 1 with E12 ≥ 4 320 min are copies of E11 = 0. The top 10 cells are 4 books; the top 10 books differ by one level in E1, K2 or K3 and share the same coin windows, so they are one finding in several variants, not ten.
- **K2 carries it, and K2 is where the labels sit.** K2 f 0.125 / 0.25 is an exit-centre memory of 229 / 114 s (kg 0.035): the exit order follows the filter slowly, positions stay open longer. The best books earn 117 – 126 k $ per 1 000 $ of mean open notional against the controls' 210 – 219 k (label (h)), and their end-of-tape exits lose 1 153 – 1 663 $, 12 – 16 % of |net| (label (d)): both would remove the cell whole. K2 = 0.25 without labels still has S 25.99, so the gain is not only the end-of-tape cut; whether the extra money is a better exit or more exposure × time is not decided by a tune table.
- **The best book trades half the controls' positions with twice their October drawdown (9.7 % against 4.8 – 4.9 %).** A shorter table (3 tune months, Dec 1 – 18 = 18 days) and S = the minimum block less half the phase band: November is the lowest block of 9 of the 10 books, December of the 8th, so the 18-day block is not what sets S; the three best coins of November hold 46 – 58 % of its net against 66 % at the centre (`result/run-h/run-h.md` § 6).
- **E11 = 0 is run F's finding in a new form:** the equality of E11 = 1 at 3 days and E11 = 0 says the known-wick arming adds nothing inside our windows at windows of 3 days or more (the window builder already needs ≥ 5 earlier known wicks); the arming rule is our formula for the owner's notion and was never checked as a detector (audit item 5), so «no arming» is a statement about our formula, not about «a wick».
- **One centre of three, one cluster** (L-1043): the other two centres were not run in this grid.
- **The wall** (162.0 s under load 5.7 – 7.5 of 8, another unit on srv) is not comparable one-to-one with run F's 201.9 s; the cells share fills (50 % distinct cell-parts), so the per-cell cost is lower than a grid of independent cells.

**Not done:** stage 3 and the check months (the order); a ring, a 729-block or leave-one-month-out around any grid cell; the label reading of (a), (e), (p); K2 below 0.125, E1 between 75 and 120 s and above 360 s, K3 below 1.5, E12 above 5 760 min (E12 has no effect at E11 = 0 and none above 3 days at E11 = 1); the axes K4, K5, E6 and the other 10 at the centre's values; the other two centres; no critic / verifier record.

**Code and files:** `src/wickentry/retune/stages.rs` (`joint_cells`, `parse_collapse`), `mod.rs` + `src/bin/alpha-wickentry.rs` (`gen --kind joint --collapse`); tests `joint_cells_cross_every_level_and_leave_an_inert_axis_at_the_centre`, `the_arming_window_is_inert_at_zero_wicks` (checks `bash tools/vps-check.sh . all retune` on the srv runner: `cargo fmt --check`, `clippy -D warnings`, lint gate, tests filtered `retune`, exit 0). Glue `tools/p42/tk1125/retune/run_h.sh` (gen, reducer twice), `joint_h.py` (tables); tables `result/run-h/` (`run-h.md` holds all of them, `top10.tsv`, `months-top10.tsv`, `edges.tsv`, `levels.tsv`, `labels.tsv`, `labels-d-h-top10.tsv`, `equality.tsv`, `cells-joint-scored.tsv` (every cell with flags and months), `cells-scored-joint-centres-controls.{registered,label}.tsv`, `calmonth-finalists-joint-controls.label.tsv`, `{registered,label}/retune-report.md`, `cells-joint.tsv`, `run.json`, `stdout.json`, `wall.txt`).

## Refusal counters (landed on master, merged here; 20.12.2026 executors; code, schema, checks and the control run done)

Owner: «Нужно прям доебаться я не хочу опять напороться на синтетическое говно без обоснований которое выкидывает сделки». Book schema **v3** (`book-schema.md`, « Refusal counters »): 31 integer columns `d_*` after `daily` (26 of the first commit + 5 appended after the verifier's RETURN; v2 columns unchanged), one list in `src/wickentry/drops.rs`; they export the engine's discarded `Rej` (R5), the arming seconds (F3 range gate, F4 R2 share mask), the rung-second refusals (G1 – G5 + «no print reaches»), attempts, dead rungs (H2), spent rungs (H5), no-exit (H6) and status 5 by reason apart from status 6 (R4). Counters are plain adds on the existing branches (the plain scan is compiled without them: `RungCnt` for `()`); they belong to the block of the window's context, not of the exit. `retune-report` prints a counters table per finalist beside its calendar-month table (counts per tune block, pooled, share of the base named on the line; no bar reads them).

- **Verifier RETURN on `b23d7a10f`, three fixes (20.12.2026):** (1) the range gate F3 counted every second the selector arms, a print or not, while G2 counts rung-seconds with a print, so « 96.5 % » read as dropped trades: five counters are appended after `d_spent` — `d_sel_pr`, `d_rg_pr`, `d_sh_pr`, `d_arm_pr` (the same four seconds counts restricted to the seconds that HOLD a print, the only seconds in which an entry could happen) and `d_rs_none`; the old rows keep their counts and are now named « of all selector seconds », the new ones « of selector seconds that hold a print » (reducer table, `book-schema.md`, the script); (2) a rung visit that passes every gate and finds no print through the level (a rung restarted inside a second, or a scan started inside it) was counted nowhere: `d_rs_none` closes the partition (rung-seconds with a print = `d_rs_*` + `d_rs_none` + `d_att`; the second-by-second test counts it independently); (3) `gen_with` / `gen_traced` count into a throwaway `Drops` on purpose (their callers `run`, `gridrun`, `msgs` read only the fills, `gen_core` is one body for the three, only `gen_counted` hands the counters on): said in the doc comments. The first 26 columns keep their places, so a book of `f865c2ca8` / `b23d7a10f` (26 `d_*` columns) is read by the new reducer as « not in this book », not misread.
- **Checks on the final tree (измерено):** `cargo fmt --check` ok (local); `bash tools/vps-check.sh . all retune` (the runner chose srv, Sofia was busy) exit 0 = fmt, clippy `-D warnings`, lint gate, **1 615 tests passed, 0 failed, 7 ignored** (the `retune` filter is not applied by `all`; one test added: `the_print_holding_second_count_skips_the_seconds_without_a_print`); `tools/lint-gate.sh` alone: **8 of 8**. New in the tests: the print-holding funnel identity `sel_pr = rg_pr + sh_pr + arm_pr` and `*_pr ≤ *_s` on every cell call of the driver test; `rs_none` in the second-by-second count (> 20 visits over the random starts); the book header keeps `d_spent` at place 26 and `d_sel_pr` at 27.
- **Control run (измерено):** `/data/tk1125/retune-drops-c/bin/alpha-wickentry` md5 968f01f3… (the tree of this commit; the reducer `alpha-wick` beside it, md5 52bd69dd…), the stored `ctrl/cells.tsv` (live-r3, live-r2, best-r2-w60), phases 0,250,500,750, the three tune blocks, 8 threads, under `flock /data/p42-engine.lock` (free at 15:47 UTC), own unit `tk1125-drops-ctrl-c` (`MemoryMax=40G`), outputs `/data/tk1125/retune-drops-c/ctrl/` (copy: `drops-ctrl/book.tsv`, `cells.tsv`, `run.json`).
- **Equality (the thesis: the counters change no money value):** `compare_controls.py` against the 8 live parts of `retune-v4/controls2`: **552 values over 24 rows, 0 differences**. The first 54 fields of the 36 lines against the stored v2 `book.tsv`: 53 of 54 columns byte-equal, `net_bps_fill` differs in 21 rows in the last digits only (the float-sum noise of the first run: the v2 binary itself differs from its own stored book in this column, 23 / 21 rows in two reruns, `sum_net` is added in the threads' arrival order — hypothesis). The first 26 counter columns of this book equal the previous v3 book (`b23d7a10f`) byte for byte: **0 differences** over 36 rows. The print-holding identity: **0 breaks** over 36 rows.
- **Wall (измерено, NOT clean — srv shared, other sessions' builds ran at the same time):** the run itself 91.0 s (my check was compiling on srv), CPU 4 min 44 s (the first v3 run, 26 counters: 4 min 49 s). Interleaved on the same host, new binary / v2 binary: **64.6 / 63.5, 56.6 / 48.4, 47.8 / 47.8 s**; sums 169.0 vs 159.7 s (+5.8 %), the quietest pair equal; `cell_us` per call in that pair: R2 1 856 vs 1 750 µs (+6.1 %), R3 3 615 vs 3 461 µs (+4.5 %). So the counters cost about 5 % of the cell time and 0 – 6 % of the wall, against the stored 73.0 s (not reproducible: the v2 binary now takes 47.8 – 63.5 s). « Within 5 % » is neither shown nor refuted on this host.
- **The reducer on the control book** (`alpha-wick retune-report --cells ctrl/cells.tsv --book ctrl/book.tsv --live 0,1,2`) prints each control's counters table at its median phase (250 / 750 / 750): **396 values equal to the independent reading** `tools/p42/tk1125/retune_drops_table.py` (33 lines per table, 0 differences); the script's identity checks over the 36 book rows: **0 breaks**. Tables: `drops-ctrl/counters-phase0.md` (phase 0, per month, count and share of the base named on the line), `drops-ctrl/retune-report-ctrl.md` (the reducer's).

**Counters of the 3 controls, phase 0** (share of the base named; October / November / December 1 – 18 / pooled; the full table is `drops-ctrl/counters-phase0.md`). The three controls run the same 4 186 windows (October 1 519, November 1 635 — 4 windows end at the tape end —, December 1 032) and the same **25.74 M selector seconds** (9.39 M / 10.17 M / 6.18 M), of which **19.14 M (74.4 %) hold a print** (74.5 / 74.9 / 73.2 %).

| condition (base) | live-r3 | live-r2 | best-r2-w60 |
|---|---|---|---|
| F3 1-s range gate — of ALL selector seconds (a print or not) | 96.3 / 96.4 / 96.9 / **96.5 %** (24.83 M) | same | same |
| **F3 1-s range gate — of selector seconds that HOLD a print** | 95.5 / 95.6 / 96.2 / **95.7 %** (18.31 M of 19.14 M) | same | same |
| F4 R2 share mask — of the print-holding seconds F3 left (0.82 M) | 0 | 19.4 / 18.5 / 19.4 / **19.0 %** (156 597) | 17.6 / 16.6 / 17.1 / **17.1 %** (141 063) |
| armed and left — of print-holding selector seconds | 4.5 / 4.4 / 3.8 / **4.3 %** (823 984) | 3.7 / 3.6 / 3.1 / **3.5 %** (667 387) | 3.7 / 3.7 / 3.1 / **3.6 %** (682 921) |
| calls with no armed second (of 4 186 calls) | 0.1 % selector + 0.8 % F3 | 0.1 % + 0.8 % F3 + 1 call F4 | same as live-r3 |
| G2 rung shallower than the floor (of rung-seconds) | 56.1 / 55.1 / 52.4 / **54.9 %** | 55.2 / 54.4 / 51.8 / **54.2 %** | 41.7 / 44.3 / 41.0 / **42.6 %** |
| no print reaches the level (of rung-seconds) | 43.9 / 44.9 / 47.6 / **45.1 %** | 44.7 / 45.5 / 48.1 / **45.8 %** | 58.3 / 55.7 / 59.0 / **57.4 %** |
| fill attempts (count) | 1 540 / 1 725 / 994 / **4 259** | 1 184 / 1 321 / 736 / **3 241** | 1 266 / 1 025 / 703 / **2 994** |
| H2 approach-share gate at the fill, rung dead (of attempts) | 31.5 / 31.0 / 34.0 / **31.9 %** (**1 358**) | 0 | 0 |
| filled (of attempts) | 68.5 / 69.0 / 66.0 / **68.1 %** | 100 % | 100 % |
| grid seconds the H2-dead rungs stay closed | 1.72 M / 2.12 M / 1.40 M / **5.24 M** | 0 | 0 |
| H5 filled rungs not re-armed (of fills) | 100 % | 100 % | 100 % |

Zero in all 36 book rows (G5, touch without a print through, is 328 rung-seconds pooled for live-r3, 0.0 %): G1 (thin tape), G3 (depth gate, `dmax = 0`), G4 (last print already through), `d_rs_none` (no re-entry in the controls: every filled rung is spent, so no rung is restarted — the counter is non-zero only in the second-by-second test), H1 target guard, H3 one order per price, H4 same-side cap (so `d_dead_cap` 0), H6 no exit, status 6. The R3 line matches the audit's expectation (`d_rej_gate` 1 358 of `d_att` 4 259, row H2). Read: by count the largest silent removals are F3 (**95.7 % of the 19.14 M selector seconds that hold a print**, 96.5 % of all 25.74 M; each such second is visited by every rung of the ladder, so this is a share of entry-capable seconds, not of trades), G2 (42 – 55 % of the rung-seconds) and, for R3 only, H2 (31.9 % of the fill attempts, its rung dead for 5.24 M seconds); the R2 controls refuse nothing at the fill. The counters carry no counterfactual (what a refused second or a dead rung would have filled is not counted), the three months differ by at most 4 points on any share, and no bar reads them.


## Run G: open windows (executor G, 20.12.2026, branch `t3/tk1125-run-g` = open windows @ 9224e8e3d + run E @ 2e8cd2067 + refusal counters @ b23d7a10f; tune months only, Feb – Jul NOT read, no stage 3, no bar, no selection, no Chronicle verdict)

Owner words: «Нужно прям доебаться я не хочу опять напороться на синтетическое говно без обоснований которое выкидывает сделки». Thesis (the brief's): our top-20 / 24-hour selector (D7) and the «6 known bursts» rule (D4) keep 4 182 of 12 685 armed tune windows; the 8 503 dropped windows were never traded in any test, so their money was unknown. Drops named (printed as label columns, none rejects): D7, D4, C1 (`open-windows/README.md`), the audit rows D4, D7, G2, D6 (`docs/research/reviews/tk1125-turbo-critic-2026-12-20-code-drop-audit.md`).

**Result (измерено; 5 cells × 4 phases × 3 tune blocks, D0 = 10 000 $, median over the phases; each class is run ALONE on its windows, and the classes add up to the joint open run exactly, below).**
- **Class (ii), the windows D7 alone threw away (6 455 windows): the 3 centres earn +8.96 … +9.27 % of D0 in 59 – 66 positions (drawdown 0.76 – 0.88 %, win rate 76 – 79 %), positive in all 3 months and all 4 phases (Oct 2.9 … 5.2, Nov 1.6 … 4.1, Dec 0.9 … 3.3 % of D0, the min … max over phases); the live controls earn 0 with 0 positions, by construction: their own selector IS the D7 selector, so the 6 449 windows it does not arm give «no armed second» (status 5) in 6 449 of 6 449.** For the centres the cell's own selector arms a second in 607 – 610 of the 6 449 class-(ii) windows (9.4 – 9.5 %).
- **The whole open set against the kept set: the centres go 52.13 / 44.71 / 51.31 → 62.84 / 55.22 / 61.95 % of D0 (+10.7 / +10.5 / +10.6 points; positions 607 / 524 / 597 → 728 / 622 / 716), the drawdown stays (4.44 / 3.92 / 4.44 → 4.40 / 4.09 / 4.44 %); the controls move +0.5 / +0.4 points (44.08 / 50.03 → 44.59 / 50.44 %) at a lower drawdown (9.09 / 8.24 → 8.12 / 7.73 %).** The peak open notional is the same in both sets (4 750 / 4 500 / 4 750 / 6 250 / 6 250 $ against D0 10 000 $); fills in overlapping windows of one coin: 0.0 % in every class.
- **Class (iii), the windows D4 threw away (< 6 known bursts, 2 067 windows): about zero for the centres (−0.24 / −0.00 / −0.33 % in 56 / 43 / 54 positions), small for the controls (+0.23 / +0.41 %, 174 / 193 positions), and mixed by known bursts: 2 known: centres −1.4 … −1.5 % (15 – 18 positions, win rate 54 – 56 %), controls +0.5 / +0.6 %; 3 known: centres −0.04 … −0.38 % (3 – 4 positions), controls −3.1 / −3.3 % (32 / 36 positions); 4 and 5 known: positive for all five cells (+0.3 … +1.8 %) on 6 – 60 positions.** The cuts by known bursts hold 3 – 60 positions: they are labels, not rates.
- **Class (iv), the 1 303 windows whose coin floor was `nan` under the stored rule (2 – 4 known bursts; the floor is now the 15 % quantile of the 2 – 4 depths, labelled): negative for all five cells (−1.16 … −1.46 % of D0, 24 – 130 positions, win rate 65 – 73 %); class (iv) is the union of (iii) with 2, 3 and 4 known bursts, not a further cut.** The three centres do not read the coin floor (their floor is a % of the price), so for them (iv) is only the 2 – 4-burst windows; the controls' floor from 2 – 4 depths is the thin one.
- Class (i) is the stored context byte for byte, and its money equals the stored books (below). By month, positions in brackets (Oct / Nov / Dec 1 – 18, % of D0, median over phases; the medians of the parts do not add up to the median of the whole, the exact additivity is per phase and block below):

| class | s2:3916 | s2:3917 | s2:3941 | ctrl:0 R3 | ctrl:1 R2 |
|---|---|---|---|---|---|
| (i) kept: D7 + D4 | 24.02 / 9.01 / 15.61 (288 / 188 / 130) | 24.19 / 7.45 / 16.21 (245 / 161 / 116) | 23.46 / 8.76 / 16.20 (285 / 185 / 128) | 27.87 / 10.15 / 5.32 (592 / 688 / 359) | 32.47 / 6.03 / 10.55 (644 / 752 / 396) |
| (ii) dropped by D7 only | 4.04 / 3.14 / 2.69 (30 / 22 / 15) | 4.04 / 3.01 / 2.43 (26 / 20 / 14) | 3.93 / 3.14 / 2.69 (30 / 22 / 15) | 0.00 / 0.00 / 0.00 (0 / 0 / 0) | 0.00 / 0.00 / 0.00 (0 / 0 / 0) |
| (iii) dropped by D4, < 6 known | -0.68 / 0.77 / -0.40 (44 / 8 / 2) | -0.21 / 0.74 / -0.47 (32 / 6 / 2) | -0.71 / 0.77 / -0.44 (43 / 8 / 2) | -1.91 / 1.44 / 0.77 (102 / 38 / 34) | -1.74 / 1.55 / 0.88 (118 / 40 / 35) |
|   of them 2 known | -1.42 / 0.22 / -0.24 (16 / 2 / 1) | -1.30 / 0.19 / -0.27 (12 / 1 / 0) | -1.39 / 0.22 / -0.27 (15 / 2 / 0) | 0.26 / 0.25 / 0.00 (39 / 4 / 0) | 0.42 / 0.25 / 0.00 (44 / 4 / 0) |
|   3 known | -0.04 / 0.00 / 0.00 (4 / 0 / 0) | -0.42 / 0.00 / 0.00 (3 / 0 / 0) | -0.04 / 0.00 / 0.00 (4 / 0 / 0) | -3.50 / 0.31 / 0.08 (22 / 6 / 5) | -3.67 / 0.37 / 0.08 (26 / 6 / 5) |
|   4 known | 0.00 / 0.54 / -0.21 (0 / 6 / 2) | 0.00 / 0.55 / -0.23 (0 / 6 / 1) | 0.00 / 0.54 / -0.21 (0 / 6 / 2) | 0.35 / 0.70 / 0.28 (22 / 18 / 6) | 0.40 / 0.72 / 0.28 (26 / 18 / 6) |
|   5 known | 1.78 / 0.00 / 0.00 (24 / 0 / 0) | 1.00 / 0.00 / 0.00 (17 / 0 / 0) | 1.78 / 0.00 / 0.00 (24 / 0 / 0) | 0.93 / 0.18 / 0.35 (21 / 12 / 25) | 0.98 / 0.18 / 0.60 (22 / 12 / 26) |
| (iv) floor from 2 – 4 bursts | -1.55 / 0.77 / -0.40 (20 / 8 / 2) | -1.40 / 0.74 / -0.47 (16 / 6 / 2) | -1.51 / 0.77 / -0.44 (19 / 8 / 2) | -2.92 / 1.26 / 0.36 (82 / 26 / 10) | -3.00 / 1.38 / 0.36 (95 / 28 / 10) |
| the whole open set | 28.41 / 12.59 / 17.27 (362 / 219 / 148) | 27.58 / 10.81 / 17.59 (309 / 190 / 131) | 27.72 / 12.47 / 17.83 (358 / 214 / 146) | 26.12 / 11.79 / 6.46 (698 / 726 / 394) | 30.20 / 7.83 / 11.63 (764 / 792 / 432) |

Class (ii) band over the 4 phases, Oct / Nov / Dec: `s2:3916: 2.9 … 5.2 / 1.8 … 3.8 / 1.1 … 3.3; s2:3917: 3.2 … 5.2 / 1.6 … 3.7 / 0.9 … 3.3; s2:3941: 2.9 … 5.0 / 1.8 … 4.1 / 1.1 … 3.3`.

Pool of the 3 tune blocks (79 days), % of D0 (positions):

| class | windows (Σ 3 blocks) | s2:3916 | s2:3917 | s2:3941 | ctrl:0 R3 | ctrl:1 R2 |
|---|---|---|---|---|---|---|
| (i) kept: D7 + D4 | 4190 | 52.13 (607) | 44.71 (524) | 51.31 (597) | 44.08 (1654) | 50.03 (1804) |
| (ii) dropped by D7 only | 6455 | 9.27 (66) | 8.96 (59) | 9.16 (65) | 0.00 (0) | 0.00 (0) |
| (iii) dropped by D4, < 6 known | 2067 | -0.24 (56) | -0.00 (43) | -0.33 (54) | 0.23 (174) | 0.41 (193) |
|   of them 2 known | 303 | -1.48 (18) | -1.41 (15) | -1.45 (18) | 0.49 (42) | 0.61 (47) |
|   3 known | 428 | -0.04 (4) | -0.38 (3) | -0.04 (4) | -3.14 (32) | -3.30 (36) |
|   4 known | 572 | 0.35 (8) | 0.33 (6) | 0.35 (8) | 1.17 (44) | 1.26 (48) |
|   5 known | 764 | 1.78 (24) | 1.00 (17) | 1.78 (24) | 1.27 (56) | 1.60 (60) |
| (iv) floor from 2 – 4 bursts | 1303 | -1.30 (31) | -1.16 (24) | -1.30 (30) | -1.46 (118) | -1.34 (130) |
| the whole open set | 12712 | 62.84 (728) | 55.22 (622) | 61.95 (716) | 44.59 (1829) | 50.44 (1994) |

Drawdown % of D0 / win rate % / longest run of losing positions, median (max over phases), pooled across the block boundaries:

| class | s2:3916 | s2:3917 | s2:3941 | ctrl:0 R3 | ctrl:1 R2 |
|---|---|---|---|---|---|
| (i) kept: D7 + D4 | 4.44 / 75.5 / 4 (5) | 3.92 / 75.7 / 4 (5) | 4.44 / 75.4 / 4 (5) | 9.09 / 71.6 / 6 (7) | 8.24 / 72.0 / 5 (6) |
| (ii) dropped by D7 only | 0.88 / 76.2 / 4 (4) | 0.76 / 78.8 / 2 (3) | 0.88 / 76.0 / 4 (4) | 0.00 / nan / 0 (0) | 0.00 / nan / 0 (0) |
| (iii) dropped by D4, < 6 known | 3.49 / 73.0 / 4 (5) | 2.47 / 71.4 / 2 (5) | 3.49 / 73.3 / 4 (5) | 4.48 / 72.8 / 4 (6) | 4.48 / 72.7 / 4 (5) |
|   of them 2 known | 2.43 / 55.0 / 4 (5) | 2.12 / 56.4 / 2 (5) | 2.43 / 53.9 / 4 (5) | 1.37 / 67.4 / 4 (6) | 1.37 / 69.7 / 4 (5) |
|   3 known | 0.77 / 90.0 / 0 (1) | 0.77 / 87.5 / 0 (1) | 0.77 / 90.0 / 0 (1) | 3.69 / 67.1 / 3 (4) | 3.89 / 65.5 / 3 (4) |
|   4 known | 0.29 / 75.0 / 1 (2) | 0.23 / 73.2 / 1 (1) | 0.29 / 75.0 / 1 (2) | 0.36 / 79.7 / 2 (3) | 0.47 / 79.0 / 2 (3) |
|   5 known | 0.55 / 78.3 / 2 (2) | 0.48 / 79.5 / 2 (3) | 0.55 / 78.0 / 2 (2) | 0.48 / 73.6 / 3 (5) | 0.44 / 73.6 / 3 (4) |
| (iv) floor from 2 – 4 bursts | 2.80 / 65.5 / 4 (5) | 2.47 / 65.2 / 2 (5) | 2.80 / 65.0 / 4 (5) | 4.48 / 72.8 / 4 (6) | 4.48 / 72.2 / 4 (5) |
| the whole open set | 4.40 / 75.7 / 5 (5) | 4.09 / 75.6 / 5 (5) | 4.44 / 75.5 / 5 (5) | 8.12 / 71.9 / 6 (7) | 7.73 / 71.9 / 5 (6) |

### What was changed (verifier fixes F1 – F3 on the open-windows branch; it lands through this branch)
- **F1, the `nan` floor.** `alpha-wickwin ctx` in the open variant (windows with `selmask`) computes the coin floor from every known burst once a ladder exists (2 or more finite positive depths); the stored rule (`nan` below `MINKNOWN` = 5) is untouched without `selmask`. The sidecar `windows-open.tsv` gets the label column `fl_n` (the depths the floor is the 15 % quantile of; 0 = none). The windows by `fl_n` (Σ 3 blocks, `result/run-g/floor-labels.tsv`): the 1 303 windows with 2 – 4 known bursts have a floor from 2 (473) / 3 (470) / 4 (360) depths; no window of the open context has no floor (`nan` count 0 in the three contexts). **The driver (`retune/driver.rs`) no longer skips a window with a `nan` floor for every cell: only cells that read the floor (`Floor::P15`: R3 and `p15` R2 cells) skip it, and a window every cell would skip is skipped whole as before; both are counted and printed in `run.json` (`wins_floor_unknown`, `cells_skipped_floor_unknown`, `wins_no_ladder`); the book schema (v3) is unchanged.** Counted in the 27 contexts of the 9 runs: 0 windows with an unknown floor, 0 skipped cell calls (nothing to skip once the floor exists; the counter is there for the next context).
- **Tests (run once, module only):** `wickwin` 31 passed (the open sidecar test now expects a floor for the window with 2 known bursts and the `fl_n` column; the default exporter test is the Python's bytes, unchanged), `retune` 42 passed (new: `a_window_without_a_floor_is_skipped_only_by_the_cells_that_read_it_and_counted`, 5 cases: all cells read it → skipped whole; a `none` or `%` cell keeps the window; a window with a floor moves no counter), clippy `-D warnings` and `cargo fmt --check` clean.
- **F3, the default cut is the stored context byte for byte.** `alpha-wickwin ctx` of this build on the stored windows (`out-c18-v2`) against `/data/tk1125/retune-v3/ctx/one/2026-10 / -11 / -12`: **240 files compared (windows.tsv, tk.tsv, rank.tsv and 76 / 77 / 78 natr files per month), 0 differences, 0 extra files** (`result/run-g/default-vs-stored.txt`). Class (i) of the open cut against the stored `windows.tsv`: 1 519 / 1 639 / 1 032 rows, 0 differing lines (`i-vs-stored.txt`).
- **F2, D6 named as a remaining drop** in `open-windows/README.md`: status −2 (`windows.rs:349`), 349 windows (137 / 121 / 91 by month) in which none of the 10 candidate selectors arms a second; ours, derived from the 24 h / 72 h arm (D1) and the selector family (D7); the audit calls it sound («a window nobody could trade under D1's own rule»); counted, not lifted. Also still dropped and counted: no ladder (status −1, 814 windows; 597 of them with 0 or 1 known bursts), tape missing or short (76 windows, D8) and **12 windows of the November context that need the tape past the block's last day (the engine's own rule, `wins_dropped_at_tape_end` = 12 in the open run, 4 of them in class (i) as in the stored runs)**, D1 (the 24 h / 72 h arm) and D2 (pieces ≤ 2 h).

### Checks
- **Equality, class (i) against the stored books (run E for the three centres: `s2/book.tsv`; the stored controls: `ctrl/book.tsv`): 60 rows (5 cells × 4 phases × 3 blocks), 3 240 values (the 54 columns of schema v2 per row), 0 differences**; 30 of the 60 `net_bps_fill` values (a derived float) differ from the stored text in the last digits, by at most 6.2e-16 relative, the other 3 210 values are equal as text (`equality.txt`). The context, the cells (`cells-g.tsv`, 5 rows: ctrl 0, 1 and `s2` 3916, 3917, 3941 of `s2/cells.tsv`) and the phases are the stored ones.
- **Additivity (each class run alone against the run of the union), per cell × phase × block, 5 columns (positions, fills, net $, winners, losers): (i) + (ii) + (iii) = the open run, (iii) with 2 + 3 + 4 + 5 known bursts = (iii), 2 + 3 + 4 known = (iv): 900 values, 0 differences** (`additivity.txt`). So the money of a window does not depend on which other windows are run: class money can be attributed within the joint run.
- Windows that reached a cell with tape: 12 700 of 12 712 (12 without tape, all at the November tape end); class (i) 4 186 of 4 190.

### Attack on the result (the seven moves, ours; no critic record yet)
1. **The cells were chosen on class (i):** the three centres are the first three plateau candidates of the 258 that qualify, selected among 44 798 cells on the SAME months' kept windows (run E, L-1043). Class (i) money is therefore a tune score; classes (ii) – (iv) were never in a selection, but they are the same months, the same market days and many of the same coins (class (ii): 85 coins in Oct, 85 in Nov, 92 in Dec against 76 / 77 / 78 in class (i)), so this is not an independent test in time, only on windows the selection never saw.
2. **The question the number answers:** what do the dropped windows earn under cells chosen on the kept ones. It does not say what cells tuned on the open set would earn, and it does not say that D7 or D4 should be lifted: that is a decision on the retune axes, not here.
3. **D7 does not bind the controls:** their selector is the D7 selector; the 0.00 % of class (ii) for the controls is the definition, not a finding. D7 matters only for cells whose selector differs: the centres' arm (E9 / E12 / E11) is wider.
4. **Size:** class (ii) holds 59 – 66 positions per cell in 3 months; its best coin is AINUSDT (276 of 736 $, phase 0) and the best three coins hold 489 of 736 $ (22 coins with a position); the phase band is wide (Oct 2.9 … 5.2 % of D0). The cuts by known bursts hold 3 – 60 positions.
5. **Net per position:** class (ii) 14.0 $ (927 / 66, `s2:3916`) against 8.6 $ in class (i) (5 213 / 607): the windows D7 removes are few but each position earns more; the sample is small.
6. **The floor from 2 – 4 depths is thin:** it is a label (`fl_n`), not a decision; it reaches only the two controls, and (iv) is negative for them (−1.46 / −1.34 %).
7. **Not covered:** Feb – Jul (no stage 3), the windows named under F2 (D6, no ladder, tape, D1, D2), cells chosen on the open windows, the live latency model (LAT) and the 500 $ lot size (unchanged from the stored runs).

### Wall and files
- **Wall (измерено, srv, engine lock, `systemd-run` MemoryMax 40G, 8 threads, book v3):** the unit **258.2 s** (3 default ctx cuts 1.4 – 1.6 s, 3 open cuts 1.9 – 2.5 s, 9 `retune run`s 242.6 s: (i) 47.2, (ii) 44.0, (iii) 12.6, (iii) 2 / 3 / 4 / 5 known 3.3 / 3.4 / 5.8 / 9.2, (iv) 8.1, open 109.0 s), RSS peak 3.28 GB. Base 116.2 s (run E, 57 cells on 4 182 windows) → 2.2×: **Slow:** the classes are separate runs, so each window is decoded and filtered 2.3 times on average (its class, a union and the open run: 28 794 window-runs for 12 712 distinct windows); the five-cell open run alone is 109.0 s, 0.94× the base.
- Code: `src/wickwin/ctx.rs`, `src/wickentry/retune/driver.rs` (+ tests), `tools/p42/tk1125/retune/run_g.sh` (the srv unit), `run_g_split.py` (the class cut: a row filter on `windows.tsv` by `nk` and the `selmask` bit of the D7 selector), `run_g_tables.py` (sums, medians over phases and the pooling formulas of `book-schema.md` on the book's columns). Tables `result/run-g/` (`run-g.md` holds all of them; `pool-by-class.tsv`, `months-by-class.tsv`, `open-vs-kept.tsv`, `cell-windows-by-class.tsv` (what each cell did with the windows: status 5 by reason, attempts, fills), `concentration-load-by-class.tsv`, `windows-by-class.tsv`, `floor-labels.tsv`, `equality.txt`, `additivity.txt`, `run-*.json`, `wall.txt`). On srv `/data/tk1125/run-g/` (binaries `alpha-wickwin` md5 81d8fd2b…, `alpha-wickentry` md5 c8391da3…, books `g-<class>/book.tsv`, contexts `ctx-open/`, `ctx-cls/`).
- Branch merges: `origin/t3/tk1125-retune-run-e` merged cleanly; `origin/t3/tk1125-refusal-counters` had ONE conflict, the end of this README (both sides appended a section), resolved by keeping both.
- **Not done:** a critic / verifier record; the label reading of the cuts beyond the ones above; any bar, selection or verdict (the order).

## Run I (executor I, 20.12.2026, branch `t3/tk1125-retune-run-i` = run H @ 9be1d4af7 + master 892ffd495 (merge c6146e3d4); tune months only, Feb – Jul NOT read, no stage 3)

Owner words: «Нужно прям доебаться я не хочу опять напороться на синтетическое говно без обоснований которое выкидывает сделки» · В-349 «делай, прогоняй на скорость надо быстро чтобы» · «а как так просадка такая небольшая. это реально? причем аж на 3х месяцах» · «почему реальная просадка не посчитана?) по нереализованной прибыли же можно смаржинколиться тоже» · «не мы пока считаем по месяцам. с обнулением».

**Result (измерено, tune months; the best of 40 cells chosen on the same three months that chose the centre and the axes: a direction, not a result):**
- **The best book is `edge:36` = E1 120 s · K2 f 0.125 · K3 2 σ · E6 0.25 · K4 1 800 s, S 41.85** against run H's best re-run (row 0) 29.01, the centre 7.28, ctrl:0 2.38, ctrl:1 3.15: +12.84, above the larger phase band of the lowest block (2.73 / 3.91), so the label «improves on run H's best» (the rule of L-1047). **It sits at the LOW edge of E6 and below the registered list:** S by E6 0.75 → 0.5 → 0.25 = 12.97 → 29.01 → 41.85, monotone; 0.25 is not on the axis list (0.5 … 2). The E6 optimum is not located; the three other axes were not re-crossed at E6 0.25.
- **The gain is mostly more money at risk, not more money per unit at risk.** Peak open notional 8 000 $ against 5 000 $ for run H's best (1.60×; 0.80 of D0, so (e) passes). Month net above run H's best on D0 = 10 000 $: +7.5 / +13.6 / +17.3 pp (Oct / Nov / Dec 1 – 18); on each book's own peak open: −21.2 / −6.2 / +4.0 pp. End-of-tape lots 142 against 64, their net −3 664 $ (27 % of |net|) against −1 325 $ (13 %); net per 1 000 $ of mean open notional 72 700 against 122 090 (the controls 219 277 / 210 354): labels (d) and (h).
- **E1, K2, K3, K4 at run H's best (row 0):** E1 90 s (S 30.48) ≥ 120 s (29.01) ≥ 60 s (22.66) ≥ 45 s (19.06): E1 is interior at 90 – 120; K2 0.125 is the top of this run's range (0.03 → 13.65, 0.06 → 14.21), run H's levels above it (0.25 and more) scored lower; K3 2 is interior (1.5 → 26.91, 2.5 → 27.72); K4 1 800 is interior at 1 200 (27.59) and 3 600 (S 30.48 but peak open 1.35 of D0, rejected by (e)).
- **Bars over the 40 cells (В-350):** (a) rejects 9 (9 of the 12 cells with E1 ≤ 60 s and K2 ≤ 0.06; the 3 that pass have K3 2.5), (e) rejects 1 (`edge:39`, K4 3 600), (p) 0; (b) 0, (c) 0; **(d) 40 of 40 and (h) 40 of 40** (every cell carries them: the end-of-tape exits are above 10 % of |net| or the exposure ratio is below 0.9 × the live control's). Eligible 30; 40 distinct books.
- **N = 20 twins beside every finalist (FIX 6):** the same order of the five (36 > 26 > 0 > 35 > 38); S is lower by 0.71 – 4.86 (36: 41.85 → 36.99; run H's best 29.01 → 28.30; rank 7 25.99 → 24.60; centre 7.28 → 6.53).
- **Drawdown, marked, each calendar month from 0 (the engine's `--marks`): the realised drawdown is the smaller number.** Run H's best: realised 9.68 % of D0 in October (median phase; 12.28 % in the worst phase), marked at the worst print of the second 23.52 % (27.56 % in the worst phase, October, phase 750 = 55 % of the book's own peak open); one position went −199.5 % of its notional against us (IRYSUSDT short, 2026-10-23) and was closed at −58 %. By the written rule (D1 / D2 > 2 or D4 beyond −50 %) **run H's best, rank 7, the centre and run I's best carry «the small drawdown is the realised measure's, the book carries an open tail»; the live controls «between»** (a label; no book removed). D6: with the tape kept 3 600 s and 21 600 s after the window end **no lot is closed by the end of the tape and the net moves −28 / −85 $** (37 windows dropped at the tape end at 21 600 s against 4): the forced close does not hide a 322 $ tail.
- **Open windows (no top-20 selector):** the 5 books and both controls on run G's classes; class i equals the stored books (6 312 values, 0 differences beyond float sums ≤ 5.8e-16), i + ii + iii = open (420 values, 0 differing). The five books earn on the whole open set (run I best 17 301 $ against 13 433 $ on the kept windows) but with the largest month drawdown 1.5 – 2.7× the kept windows' (run H's best 22.0 % against 9.7 %, run I's best 33.4 % against 23.0 %).

### Chronicle and cells (before the run)
- **Amendment `L-1047`** (kind amend, linked PS-1432, L-1043 … L-1046, TK-1125), recorded 20.12.2026 BEFORE the engine run: the grid post hoc after runs G and H, «Drop basis» (labels b, c, d, h; rejects a, e, p; window rules D7 / D4 / `fl_n`), the reading rule («improves» = S above run H's best by more than the larger phase band), 40 rows = 1 + 35 + 4, 37 new trials, the trial count 45 114 distinct base strings. **Measure `L-1048`** (kind measure, the counts, the binaries, the open-window and drawdown numbers).
- **Cells:** `run_i.sh gen` (`retune gen --kind joint --centre edge/cells.tsv:2 …` of run H + `--kind edge` for E6 0.25 / 0.75 and K4 1 200 / 3 600): 40 rows, ids 0 … 39, 40 distinct base strings; sha256 `522382b5…`. Row 0 = run H's best; rows 34 / 35 = run H's cells 1 / 3.
- **Run (srv, unit `tk1125-retune-i`, `flock /data/p42-engine.lock`, `MemoryMax=40G`, 8 threads, 4 phases × 3 tune blocks, binary md5 `5f91fc36…`):** wall **188.3 s** (Oct 52.6, Nov 77.1, Dec 58.4) for 40 cells, 160 cell-parts, 480 rows, 4 190 windows (4 dropped at the Nov 30 tape end), RSS peak 3.05 GB. Base 162.0 s for 241 cells (run H) → 1.16× with srv load 11 – 13 of 8 cores from this executor's own build.
- **Reducer** (`run_i.sh reduce`, twice: bar 100 25.8 s, bar 0 26.4 s): 44 838 cells = 44 798 + 40, admitted 13 792 / 29 979, finalists 61, carried 0 / 3 (unchanged). **Equality with run H:** rows 0 / 34 / 35 against run H's cells 2 / 1 / 3 on the 53 shared columns: S equal to 4 digits, differences only in float sums (≤ 1.14e-13 absolute); run H wrote book schema v2, run I v3 (31 refusal counters).

### Top 5 DISTINCT books by S among the cells that pass (a), (e), (p) (`result/run-i/top5.tsv`, `run-i.md` § 2)
| book | E1 s | K2 f | K3 σ | E6 s | K4 s | S | lowest block | band % | positions | net $ | pos/30d min | labels | peak open / D0 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1: edge:36 | 120 | 0.125 | 2 | 0.25 | 1800 | 41.85 | November | 2.73 | 1557 | 13433 | 546 | (d) (h) | 0.80 |
| 2: edge:26 | 90 | 0.125 | 2 | 0.5 | 1800 | 30.48 | November | 2.74 | 915 | 9938 | 300 | (d) (h) | 0.60 |
| 3: edge:0 (= run H's best) | 120 | 0.125 | 2 | 0.5 | 1800 | 29.01 | November | 3.91 | 874 | 9853 | 288 | (d) (h) | 0.50 |
| 4: edge:35 | 120 | 0.125 | 2.5 | 0.5 | 1800 | 27.72 | November | 6.39 | 884 | 10127 | 293 | (d) (h) | 0.50 |
| 5: edge:38 | 120 | 0.125 | 2 | 0.5 | 1200 | 27.59 | November | 6.44 | 830 | 9506 | 281 | (d) (h) | 0.55 |
| ctrl:0 (live R3) | — | — | — | — | — | 2.38 | December | 7.93 |  | 4408 | 560 |  |  |
| ctrl:1 (live R2) | — | — | — | — | — | 3.15 | November | 5.76 |  | 5003 | 618 |  |  |
| `s2:3916` (the centre of run H) | — | — | — | — | — | 7.28 | November | 3.46 |  | 5213 | 180 |  |  |

Month cell = positions · % of D0 = 10 000 $ · realised drawdown % of D0 (median phase; the worst phase in brackets) · win rate % · longest loss run (median over the 4 phases): **the drawdown here is realised, median phase, each month from 0 — a floor** (FIX 1); the marked measures are below.

| book | October | November | Dec 1-18 |
|---|---|---|---|
| 1: edge:36 | 642 · 48.31 · 22.98 (24.31) · 74.2 · 5 | 560 · 44.57 · 13.12 (14.44) · 72.7 · 4 | 356 · 40.69 · 11.62 (12.92) · 76.0 · 4 |
| 2: edge:26 | 388 · 38.44 · 9.64 (12.22) · 76.8 · 3 | 317 · 31.85 · 5.91 (6.42) · 73.6 · 4 | 212 · 25.44 · 5.57 (7.62) · 76.4 · 4 |
| 3: edge:0 (= run H's best) | 370 · 40.82 · 9.68 (12.28) · 76.7 · 4 | 302 · 30.97 · 5.96 (6.55) · 74.4 · 4 | 204 · 23.43 · 4.60 (7.40) · 77.2 · 4 |
| 4: edge:35 | 373 · 42.09 · 9.68 (10.19) · 77.1 · 3 | 304 · 30.91 · 6.28 (8.57) · 73.4 · 4 | 204 · 25.22 · 4.64 (6.73) · 76.9 · 4 |
| 5: edge:38 | 354 · 39.00 · 9.56 (10.77) · 76.3 · 4 | 288 · 30.81 · 5.91 (7.85) · 77.0 · 4 | 188 · 19.82 · 4.83 (5.80) · 74.9 · 4 |
| ctrl:0 (live R3) | 592 · 27.87 · 4.84 (5.41) · 74.2 · 4 | 688 · 10.15 · 6.58 (7.51) · 69.9 · 4 | 359 · 5.32 · 7.15 (10.14) · 71.4 · 4 |
| ctrl:1 (live R2) | 644 · 32.47 · 4.88 (5.01) · 74.7 · 5 | 752 · 6.03 · 8.24 (9.01) · 69.3 · 4 | 396 · 10.55 · 5.53 (8.78) · 72.5 · 4 |
| `s2:3916` (the centre of run H) | 288 · 24.02 · 4.07 (4.94) · 79.1 · 3 | 188 · 9.01 · 3.65 (3.93) · 72.8 · 4 | 130 · 15.61 · 2.67 (5.48) · 72.8 · 2 |

### Does the best sit at an edge (`result/run-i/edges.tsv`; the cross at run H's best, row 0, and E6 at the best cell)
| axis | range tried | level | sits at | cells differing in this axis only (level: S, flags a e p) |
|---|---|---|---|---|
| E1 — burst window W (s) | 45 … 120 (4 levels) | 120 | high edge | 45: S 19.06 111, 60: S 22.66 111, 90: S 30.48 111, 120: S 29.01 111 |
| K2 — exit-memory factor f | 0.03 … 0.125 (3 levels) | 0.125 | high edge | 0.03: S 13.65 111, 0.06: S 14.21 111, 0.125: S 29.01 111 |
| K3 — innovation clip (sigma) | 1.5 … 2.5 (3 levels) | 2 | interior | 1.5: S 26.91 111, 2: S 29.01 111, 2.5: S 27.72 111 |
| E6 — ladder scale s | 0.25 … 0.75 (3 levels) | 0.5 | interior | 0.25: S 41.85 111, 0.5: S 29.01 111, 0.75: S 12.97 111 |
| K4 — sigma window NW (s) | 1200 … 3600 (3 levels) | 1800 | interior | 1200: S 27.59 111, 1800: S 29.01 111, 3600: S 30.48 101 |
| E6 — ladder scale s | 0.25 … 0.75 (3 levels) | 0.25 | low edge | 0.25: S 41.85, 0.5: S 29.01, 0.75: S 12.97 |

### N = 20 twin beside every finalist (`result/run-i/twins-n20.tsv`; E9 = topn 20 instead of 25, every other axis equal; own pass 90.2 s)
| finalist | S N = 25 | S N = 20 | difference | net $ N = 25 | net $ N = 20 | labels at N = 20 |
|---|---|---|---|---|---|---|
| edge:36 | 41.85 | 36.99 | -4.86 | 13433 | 12956 | (d) (h) |
| edge:26 | 30.48 | 29.08 | -1.40 | 9938 | 9640 | (d) (h) |
| edge:0 | 29.01 | 28.30 | -0.71 | 9853 | 9549 | (d) (h) |
| edge:35 | 27.72 | 26.83 | -0.89 | 10127 | 9749 | (d) (h) |
| edge:38 | 27.59 | 26.35 | -1.24 | 9506 | 9238 | (d) (h) |
| run H rank 7 (run H cell 18) | 25.99 | 24.60 | -1.39 | 9209 | 8860 | none |
| `s2:3916` | 7.28 | 6.53 | -0.75 | 5213 | 4893 | none |

### Open windows: the books on run G's classes (positions · net $ · win rate %; median over the 4 phases; `result/run-i/open/`)
| book | kept: positions · net $ · wr % | D7 only: positions · net $ · wr % | D4: positions · net $ · wr % | floor unknown: positions · net $ · wr % | open: positions · net $ · wr % |
|---|---|---|---|---|---|
| ctrl:0 (live R3) | 1654 · 4408 · 71.6 | 0 · 0 · nan | 174 · 23 · 72.8 | 118 · -146 · 72.8 | 1829 · 4459 · 71.9 |
| ctrl:1 (live R2) | 1804 · 5003 · 72.0 | 0 · 0 · nan | 193 · 41 · 72.7 | 130 · -134 · 72.2 | 1994 · 5044 · 71.9 |
| edge:36 | 1557 · 13433 · 74.3 | 790 · 1792 · 70.9 | 240 · 1888 · 74.2 | 112 · 242 · 70.3 | 2588 · 17301 · 73.3 |
| edge:26 | 915 · 9938 · 76.0 | 436 · 789 · 70.5 | 129 · 962 · 72.6 | 56 · 337 · 70.5 | 1468 · 11282 · 74.0 |
| edge:0 | 874 · 9853 · 76.1 | 422 · 806 · 70.8 | 126 · 898 · 73.4 | 54 · 285 · 70.0 | 1412 · 11074 · 74.2 |
| edge:35 | 884 · 10127 · 75.8 | 432 · 836 · 70.3 | 126 · 859 · 74.3 | 53 · 276 · 71.5 | 1430 · 11466 · 74.2 |
| edge:38 | 830 · 9506 · 76.3 | 396 · -82 · 70.2 | 116 · 1062 · 76.7 | 53 · 342 · 71.8 | 1340 · 10035 · 74.5 |

Class ii (dropped by D7 only) adds +1 792 $ to run I's best and +789 … +836 $ to three more, −82 $ to `edge:38`, and nothing to the controls (0 positions: their selector is the stored top 20). Equality, additivity, windows per class, concentration and load: `open/run-i-open.md`.

### The drawdown measured (D1 – D7 of the turbo-critic list, FIX 1, 2, 3, 5; each calendar month from 0, 4 phases, kept windows; `result/run-i/ddm/ddm-i.md`)
| book | D2 realised, worst phase of 3 months, % of D0 | D1 marked at 1-s closes, worst, % | D1 marked at the worst print, worst, % of D0 | D4 deepest position % | positions beyond −50 % / −100 % | D5 D_min at mmr 1 % $ | end-of-tape lots at 600 s → at 3 600 / 21 600 s | net $ at 3 600 / 21 600 s minus at 600 s | label (the read rule) |
|---|---|---|---|---|---|---|---|---|---|
| 2004 run-H best (= run-I edge:0) | 12.28 | 27.39 | 27.56 (55.1 % of peak) | -199.5 | 4 / 1 | 2,166 | 64 → 0 / 0 | -28 / -85 | OPEN TAIL |
| 2010 run-H rank 7 (run-H cell 18) | 11.96 | 22.69 | 22.79 (45.6 % of peak) | -199.5 | 3 / 1 | 2,081 | 16 → 0 / 0 | -62 / -166 | OPEN TAIL |
| 2012 centre s2:3916 | 5.48 | 11.79 | 12.47 (24.9 % of peak) | -44.4 | 0 / 0 | 1,274 | 0 → 0 / 0 | +0 / -78 | OPEN TAIL |
| 0 ctrl:0 (live R3) | 10.14 | 11.40 | 11.92 (13.2 % of peak) | -38.2 | 0 / 0 | 780 | 0 → 0 / 0 | -6 / -33 | between |
| 1 ctrl:1 (live R2) | 9.01 | 11.75 | 12.38 (13.8 % of peak) | -38.2 | 0 / 0 | 1,137 | 0 → 0 / 0 | -6 / -68 | between |
| 2000 run-I best (edge:36) | 24.31 | 54.80 | 55.12 (68.9 % of peak) | -206.3 | 5 / 1 | 4,425 | 142 → 0 / 0 | -112 / -380 | OPEN TAIL |

The 72 of 72 (cell, phase, month) rows of the marks series equal the book's realised `dd` and positions (largest difference 0.0000 $), so the marks and the book share one realised measure. D3 (the worst instant, run H's best): 2026-10-23 19:23:56 UTC, 8 lots on AGTUSDT / IRYSUSDT / QUSDT / XNYUSDT, open notional 4 000 $, U_min −2 126 $ = −21.3 % of D0 = −53 % of that notional. D5: the smallest deposit that never falls below a 1 % maintenance margin is 2 166 $ for run H's best (21.7 % of D0; peak open / D_min = 2.31×), 4 425 $ for run I's best, 780 / 1 137 $ for the controls. D7: run H's best has the marked open result below −1 % of D0 for 8.9 / 10.6 / 7.9 % of its in-market seconds (Oct / Nov / Dec), the controls 7.0 / 4.4 / 8.1 and 7.3 / 6.2 / 7.8 %. Each % also on the own peak open notional: `ddm-i.md`.

### Attack on the result (the seven moves, ours; no critic record yet)
1. **Speaker off the sentence:** every S, month %, drawdown is the reducer's / the engine's own column; the glue only filters, counts, takes medians (`edge_i.py`, `open_i.py`, `ddm_i.py`).
2. **The question the number answers:** S ranks the monthly % of D0 and its floor; it does not ask what the book risks. On the own peak open the best book is below run H's best in two of three months.
3. **Object and what the data see:** kept windows (the stored rules) for the grid, the marks and the twins; the open windows show the same books with a 1.5 – 2.7× larger month drawdown.
4. **Whose words:** the grid, E6 0.25 and K4 are ours (post hoc after run H); «топ 20» is his, the twins show it costs 0.7 – 4.9 S and changes no order.
5. **What the bar could see:** the marks use the engine's 1-s close and the worst print of the second; no liquidation engine, no funding, no maintenance margin in the series (D5 adds it as a deposit), no order-book slippage on exit. The deepest position (−199.5 %, IRYSUSDT) rests on one coin's prints and is not checked against another feed; its realised exit (−58 %) fits a real pump.
6. **Open the sum:** the best book's 3 best coins hold 5 316 of 15 338 $ in phase 0 (35 %); positions 1 557 against 874 (1.8×); on the open set the best coin alone is AINUSDT 2 784 $ of 18 475 $.
7. **Push the other way:** the 40-cell grid is one lattice cluster of one centre: E6 0.25 is not an interior point, so the S 41.85 may be a boundary artefact of the E6 list, not an optimum; the controls and the centre have no end-of-tape lots and a D4 of −38 … −44 %: the tail may come with the long holds of K2 0.125 (a hypothesis, not tested alone).

### Code, wall and files
- **V1 / V2 (verifier RETURN on run H):** the README conflict with master kept both endings (the master section «Refusal counters» is now a level-2 heading); `split_group` reads `joint:<centre>` as the stage `edge` (test `the_default_joint_group_is_read_as_the_edge_stage`). Runs C – H land through this branch.
- **Code:** `src/wickentry/marks.rs` (+ `marks_tests.rs`: per-second closes and worst print, `PortSeries`, spans restarted at 0, drawdown, D_min), `retune/driver.rs` (`--marks`: `marks.tsv`, `positions.tsv`, `endlots.tsv`; `--timeout-s`), `run.rs` (`timeout_ms()`), `tools/p42/tk1125/retune/run_i.sh` (gen / reduce, also for the twins), `run_i_open.sh`, `run_i_ddm.sh`, `run_i_twins.sh`, glue `edge_i.py`, `open_i.py`, `ddm_i.py`.
- **Wall (измерено, srv, engine lock, one unit at a time):** edge run 188.3 s; open windows 117.3 + 85.9 + 18.2 + 12.8 + 163.0 = 397.2 s (7 cells × 5 classes); N = 20 twins 90.2 s; marks runs 97.2 + 112.7 + 233.5 = 443.4 s (6 cells × 3 tape lengths, binary md5 `67e00f64…`); reducers 23 – 27 s each. Tables `result/run-i/` (`run-i.md`, `open/run-i-open.md`, `ddm/ddm-i.md`).
- **Pre-check:** `vps-check . all "retune marks"` on srv: 1 636 passed, 0 failed, 7 ignored, exit 0 (clippy `-D warnings`, fmt, lint-gate in the same call).
- **Not done:** a critic / verifier record; stage 3; any verdict; E6 below 0.25 and the other axes re-crossed at E6 0.25 (the next step the edge asks for); the dd of the marks beyond the tune months.

## Run J (executor J, 20.12.2026, branch `t3/tk1125-retune-run-j` = run I @ ce55ba98d; tune months only, Feb – Jul NOT read, no stage 3) — grid, scoring, marked drawdown per month and margin labels done (no critic record yet)

Owner words: «почему реальная просадка не посчитана?) по нереализованной прибыли же можно смаржинколиться тоже» · «не мы пока считаем по месяцам. с обнулением» · «я думаю что не нужно переписывать логику бектестера но нужно помечать сделки которые привели к маржин колу».

**Result so far (измерено, tune months; the best of 33 cells chosen on the same three months: a direction, not a result):**
- **A smaller E6 does NOT hold on the book's own peak open.** S_own (= S × D0 / peak open; S recomputed from `book.tsv` for all 33 cells, largest difference 4.9e-5) = **58.02 at E6 0.5 (run H's best, row 32)**, 52.31 at 0.25 (run I's best, row 0), 39.79 at 0.2 (edge:23), 35.47 at 0.15 (edge:11, rejected by (e)), at most 20.12 at 0.1 (all rejected by (e)). S on D0 for the same books: 29.01 / 41.85 / 37.80 / 37.25 / at most 28.16. Rule (3) of L-1049: «does not hold on the own peak open» for every E6 level (own gain −5.71 at 0.25, −18.23 at 0.2; bar ≈ 7.8).
- **No cell improves on run I's best** (rule 2): best S 41.85 = row 0 (the re-run of run I's `edge:36`, equal to run I's stored S to 4 digits; 6 of 12 book rows byte-equal, the rest differ only in float sums ≤ 2.3e-13), next 40.39 (edge:27: E1 90) and 40.08 (edge:31: K3 2.5). The E6 axis on D0 is now bracketed: 0.1 → 22.95, 0.15 → 37.14, 0.2 → 37.80, **0.25 → 41.85**, 0.5 → 29.01 (best cells, K2 0.125, K3 2, E1 120); K2 0.06 halves S (20.05).
- **More money at risk, little more money:** median net $ over the cells of a level 15 024 / 14 795 / 13 978 / 13 410 / 9 853 at E6 0.1 / 0.15 / 0.2 / 0.25 / 0.5, positions 2 244 / 1 976 / 1 761 / 1 558 / 874, peak open of the best cells 10 500 – 20 000 / 10 500 / 9 500 / 8 000 / 5 000 $. Going from E6 0.5 to 0.25: net +36 %, peak open +60 %, positions +78 %.
- **(e) rejects 22 of 33** (every E6 0.1 and 0.15 cell; E6 0.2 with K2 0.06; two E6 0.25 cells with K2 0.06, K3 2.5); (a) 0, (p) 0, (b) 0, (c) 0; (d) 33 of 33 and (h) 33 of 33 (labels). Eligible 11; 33 distinct books.
- **Marked drawdown and margin labels (6 books, measured):** run I's best (edge:0) marked drawdown in October 55.1 % of D0 in the worst phase (realised 24.3 %), November 17.0 % (14.4), December 13.3 % (12.9); run H's best (edge:32) 27.6 % (12.3), 11.4 % (6.6), 8.2 % (7.4). **Cross margin calls 0 of 72 (book, month, phase) cells at mmr 1 % and 2.5 %.** Isolated labels (edge:0, 4 phases, after the F1 fix of 21.12.2026): 24 positions at 2×, 51 at 3×, 222 at 5×, 775 at 10× (edge:32: 17 / 34 / 118 / 433; before the fix 24 / 51 / 221 / 744 and 17 / 34 / 116 / 422). Details: section «Marked drawdown per calendar month from 0 and the margin label» below.

### Chronicle and cells (before the run)
- **Amendment `L-1049`** (kind amend, linked PS-1432, L-1043 … L-1048, TK-1125), recorded 20.12.2026 BEFORE the engine run, with the «Drop basis» section (only (a), (e), (p) reject; (b), (c), (d), (h) and «open tail» are labels; the margin labels are labels), the grid, the scoring (S_own, own peak open), the marks pass books, the margin-label definitions (cross mmr 1 % / 2.5 %; isolated L = 2, 3, 5, 10 at mmr 1 %), the reading rules, the trial count **45 114 + 31 = 45 145 distinct base strings**.
- **Cells:** `run_j.sh gen`: centre = run I's `edge:36` (`cells-i.tsv:36`), E6 {0.1, 0.15, 0.2, 0.25} × E1 {90, 120} × K2 {0.06, 0.125} × K3 {2, 2.5} = 32 rows (row 0 = the centre re-run), + row 32 = E6 0.5 at the centre = run H's best. **33 rows, 33 distinct base strings, 2 already run (rows 0 and 32), 31 new trials.** The brief's 34 counted `edge:36` twice: it is a corner of the grid, one row (deviation). sha256 of `cells-j.tsv` `9fef854e…`.
- **Run (srv, unit `tk1125-retune-j`, `flock /data/p42-engine.lock`, `MemoryMax=40G`, 8 threads, 4 phases × 3 tune blocks, binary md5 `67e00f64…` = run I's marks binary):** wall **135.1 s** (Oct 58.6, Nov 45.8, Dec 30.5) for 33 cells, one driver pass; base 188.3 s for 40 cells → 4.09 against 4.71 s per cell (0.87×); RSS peak 2.96 GB. **Reducer** (`run_j.sh reduce`, twice): 44 831 cells = 44 798 + 33; bar 100 24.8 s, bar 0 25.8 s; finalists 54 / 54, carried 0 / 3.
- **Equality with run I:** row 0 against run I's `edge:36`, row 32 against run I's `edge:0` on the shared columns: S equal to 4 digits (41.8515 / 29.0108), differences only in float sums (≤ 2.3e-13).

### Top books by S among the cells that pass (a), (e), (p), with S_own (`result/run-j/top12.tsv`, `run-j.md` § 2)
| book | E6 | E1 s | K2 f | K3 σ | S | S_own | peak open $ | peak / D0 | positions | net $ | Oct / Nov / Dec 1-18 % of D0 (median phase) | same on own peak open % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| edge:0 (= run I's best) | 0.25 | 120 | 0.125 | 2 | 41.85 | 52.31 | 8 000 | 0.80 | 1557 | 13 433 | 48.31 / 44.57 / 40.69 | 60.39 / 55.72 / 50.86 |
| edge:27 | 0.25 | 90 | 0.125 | 2 | 40.39 | 50.49 | 8 000 | 0.80 | 1593 | 13 387 | 44.85 / 42.73 / 42.70 | 56.06 / 53.41 / 53.38 |
| edge:31 | 0.25 | 120 | 0.125 | 2.5 | 40.08 | 50.10 | 8 000 | 0.80 | 1566 | 14 137 | 53.00 / 43.92 / 45.00 | 66.25 / 54.90 / 56.25 |
| edge:23 | 0.2 | 120 | 0.125 | 2 | 37.80 | 39.79 | 9 500 | 0.95 | 1756 | 13 952 | 49.56 / 44.57 / 44.04 | 52.17 / 46.91 / 46.36 |
| edge:19 | 0.2 | 90 | 0.125 | 2 | 36.54 | 38.46 | 9 500 | 0.95 | 1798 | 14 056 | 45.47 / 45.67 / 44.68 | 47.86 / 48.08 / 47.04 |
| **edge:32 (= run H's best)** | 0.5 | 120 | 0.125 | 2 | 29.01 | **58.02 (best)** | 5 000 | 0.50 | 874 | 9 853 | 40.82 / 30.97 / 23.43 | 81.64 / 61.93 / 46.86 |

Realised drawdown per month from 0 (median phase, worst phase in brackets, % of D0): edge:0 22.98 (24.31) / 13.12 (14.44) / 11.62 (12.92); edge:23 27.74 (29.45) / 15.53 (16.33) / 14.55 (17.36); edge:32 9.68 (12.28) / 5.96 (6.55) / 4.60 (7.40). The marked drawdown is the NEXT step (below). All tables: `result/run-j/run-j.md` (§ 0 checks, § 1 bars, § 2 top 12, § 3 months, § 4 E6 levels with rule (3), § 5 edges, § 6 S by level), `cells-j-scored.tsv` (all 33 cells).

### Marked drawdown per calendar month from 0 and the margin label (marks pass, 6 books, tune months only; `result/run-j/ddm/ddm-j.md`)
Owner: «почему реальная просадка не посчитана?) по нереализованной прибыли же можно смаржинколиться тоже» · «не мы пока считаем по месяцам. с обнулением» · «я думаю что не нужно переписывать логику бектестера но нужно помечать сделки которые привели к маржин колу».

**Run (srv, unit `tk1125-retune-j-ddm`, `flock /data/p42-engine.lock`, `MemoryMax=40G`, 8 threads, `--marks --timeout-s 600`, kept windows, 4 phases × 3 months, 6 books = ids 0 27 31 23 19 32):** binary `alpha-wickentry-m` md5 `759c5481…` (built from `713169bde`), wall **95.1 s** (измерено; base 443.4 s for the run-I marks runs → 0.21×), `ddm_j.py` < 5 s. Every series restarts at 0 at the first second of the calendar month (Oct, Nov, Dec 1-18), D0 = 10 000 $; the marks are the engine's own 1-s close and the worst print of the second; the drawdown is peak-to-trough of the month's own series, % of D0 (own peak open in the last column = D0 × worst / the book's peak open).

| book | month | realised dd % D0, median phase (worst) | marked at the 1-s close (worst) | marked at the worst print (worst) | worst print, % of the book's own peak open | worst phase |
|---|---|---|---|---|---|---|
| edge:0 (run I's best) | Oct | 22.98 (24.31) | 52.13 (54.80) | 52.43 (55.12) | 68.9 | phase 750 |
| edge:0 | Nov | 13.12 (14.44) | 14.79 (16.92) | 15.25 (17.00) | 21.3 | phase 250 |
| edge:0 | Dec 1-18 | 11.62 (12.92) | 12.61 (13.30) | 12.63 (13.32) | 16.6 | phase 0 |
| edge:27 | Oct | 22.25 (25.24) | 52.25 (56.58) | 52.55 (56.84) | 71.0 | phase 750 |
| edge:27 | Nov | 13.33 (14.43) | 14.87 (17.06) | 15.33 (17.15) | 21.4 | phase 250 |
| edge:27 | Dec 1-18 | 11.41 (14.85) | 12.42 (15.23) | 12.43 (15.25) | 19.1 | phase 0 |
| edge:31 | Oct | 22.97 (24.34) | 53.21 (55.64) | 53.53 (55.92) | 69.9 | phase 250 |
| edge:31 | Nov | 12.85 (15.36) | 14.22 (16.43) | 14.59 (16.42) | 20.5 | phase 0 |
| edge:31 | Dec 1-18 | 11.35 (11.70) | 12.52 (13.05) | 12.52 (13.20) | 16.5 | phase 0 |
| edge:23 | Oct | 27.74 (29.45) | 62.64 (66.59) | 62.98 (66.95) | 70.5 | phase 750 |
| edge:23 | Nov | 15.53 (16.33) | 16.75 (18.54) | 17.20 (18.49) | 19.5 | phase 250 |
| edge:23 | Dec 1-18 | 14.55 (17.36) | 15.72 (17.92) | 15.76 (17.95) | 18.9 | phase 0 |
| edge:19 | Oct | 27.92 (30.54) | 63.87 (69.26) | 64.21 (69.58) | 73.2 | phase 750 |
| edge:19 | Nov | 15.30 (16.44) | 16.80 (18.47) | 17.26 (18.41) | 19.4 | phase 250 |
| edge:19 | Dec 1-18 | 14.49 (19.04) | 15.65 (19.61) | 15.70 (19.64) | 20.7 | phase 0 |
| edge:32 (run H's best) | Oct | 9.68 (12.28) | 23.39 (27.39) | 23.52 (27.56) | 55.1 | phase 750 |
| edge:32 | Nov | 5.96 (6.55) | 8.41 (10.51) | 8.82 (11.39) | 22.8 | phase 750 |
| edge:32 | Dec 1-18 | 4.60 (7.40) | 5.75 (8.23) | 5.88 (8.24) | 16.5 | phase 750 |

- **October dominates:** the marked drawdown of the worst phase is 55.1 % of D0 for run I's best (edge:0, realised 24.3 %: 2.27×) and 27.6 % for run H's best (edge:32, realised 12.3 %: 2.25×); November and December are 1.0 – 1.7× the realised. One position makes it: IRYSUSDT short, entry 2026-10-23 23:10 GMT+4, worst move −206 % of its notional (edge:0) / −199.5 % (edge:32), backtest exit −63 % / −60 % (equal to run I's D-rows for run H's best: 27.56 % marked, −199.5 %).
- **Per exposure the smaller E6 is not safer:** % of own peak open in October is 68.9 (edge:0) against 55.1 (edge:32); per D0 it is half (55.1 against 27.6) because the peak open is 8 000 against 5 000 $.
- **Positions beyond −50 / −100 % of the entry notional** (the engine's `mae`, sum over the 4 phases and 3 months, phase 0 / 250 / 500 / 750; `ddm-j.md` § 2 also gives the open-lots reading): edge:0 5 / 5 / 3 / 5 beyond −50 and 1 / 1 / 1 / 1 beyond −100 (deepest −206.3 %); edge:27 5 / 6 / 3 / 5 and 1 each (−206.5 %); edge:31 5 / 5 / 3 / 4 and 1 each (−206.3 %); edge:23 6 / 6 / 3 / 5 and 1 each (−172.3 %); edge:19 5 / 6 / 3 / 5 and 1 each (−172.6 %); edge:32 3 / 4 / 3 / 6 and 1 each (−199.5 %), of 874 – 1798 positions per phase. The −100 % position is always the same IRYS short.

**Margin labels (labels only: no position and no book is removed; the definitions are L-1049 and `src/wickentry/retune/margin.rs`; the engine's trading logic untouched).**
- **(A) Cross margin, mmr 1 % and 2.5 %: 0 margin calls in 72 of 72 (book, month, phase) cells, both levels.** The account (D0 + the month's realised + the open marks at the worst print) never came near the line: lowest equity per month (worst phase, % of D0): October edge:0 7 835 (78.4), edge:27 7 536 (75.4), edge:31 8 100 (81.0), edge:23 6 504 (65.0), edge:19 6 551 (65.5), edge:32 9 123 (91.2); November and December 91.7 – 96.6 %; lowest equity over the open notional 0.69 (edge:19 Oct) – 1.97 against the lines 0.01 / 0.025; seconds below the line 0 in all 72 cells. Reason (mechanism): the peak open is ≤ 0.95 × D0, so the account is never levered above 1× and the lowest equity stays at 65 – 97 % of D0 against an open notional of at most 0.95 × D0, so equity over notional never falls below 0.69.
- **(B) Isolated margin per position, liquidated at 1 / L − mmr (mmr 1 %) adverse move of the position's open notional, labelled positions over the 4 phases (the positions are the engine's: all lots of one coin and side until flat, inside one calendar month's coin job; F1 fixed 21.12.2026 — before it lots of different months were merged, see «F1 correction» below; counts are by the close block):**

| book | positions per phase | B2 (liq. at 49 %) | B3 (32.3 %) | B5 (19 %) | B10 (9 %) |
|---|---|---|---|---|---|
| edge:0 (run I's best) | 1557 | 24 (Oct 17 / Nov 3 / Dec 4) | 51 | 222 | 775 |
| edge:27 | 1593 | 24 | 54 | 221 | 793 |
| edge:31 | 1566 | 23 | 49 | 220 | 749 |
| edge:23 | 1756 | 25 | 53 | 261 | 862 |
| edge:19 | 1798 | 25 | 56 | 256 | 871 |
| edge:32 (run H's best) | 874 | 17 (Oct 13 / Nov 0 / Dec 4) | 34 | 118 | 433 |

Per book × month × label (median over the 4 phases; month % = (the month's realised net + delta) / D0, `delta` = −the stored net of every lot that no longer exists as it was, booked at its exit second in ITS month, + the result of the liquidated lots, booked in the month of the liquidation; a lot of a position that exits after the block's last second would be booked in the next block (0 positions open and close in different months after F1); the book's own month % in the last column; every phase and book: `ddm-j.md` § 3, `margin-months.tsv`):

| book | label | month | labelled n | their backtest net $ | their result at liquidation $ | month % with them at liquidation, median (min phase) | the book's month % |
|---|---|---|---|---|---|---|---|
| edge:0 | B2 | Oct | 4.5 | -2 445 | -4 580 | 27.9 (15.8) | 48.3 |
| edge:0 | B2 | Nov | 1 | -355 | -368 | 44.5 (44.0) | 44.6 |
| edge:0 | B2 | Dec 1-18 | 1 | -867 | -858 | 40.8 (36.5) | 40.7 |
| edge:0 | B3 | Oct | 7 | -2 914 | -4 170 | 36.0 (29.0) | 48.3 |
| edge:0 | B3 | Nov | 3 | -1 066 | -970 | 46.1 (44.4) | 44.6 |
| edge:0 | B3 | Dec 1-18 | 3 | -1 804 | -1 374 | 44.7 (40.9) | 40.7 |
| edge:0 | B5 | Oct | 24 | -5 808 | -7 600 | 31.7 (20.4) | 48.3 |
| edge:0 | B5 | Nov | 19.5 | -3 660 | -5 890 | 21.5 (17.5) | 44.6 |
| edge:0 | B5 | Dec 1-18 | 11.5 | -3 157 | -2 636 | 47.5 (44.3) | 40.7 |
| edge:0 | B10 | Oct | 80.5 | -9 170 | -11 655 | 25.2 (18.4) | 48.3 |
| edge:0 | B10 | Nov | 69.5 | -6 492 | -9 697 | 13.1 (4.2) | 44.6 |
| edge:0 | B10 | Dec 1-18 | 43.5 | -4 606 | -5 981 | 27.2 (26.5) | 40.7 |
| edge:32 | B2 | Oct | 3 | -963 | -2 219 | 26.2 (23.9) | 40.8 |
| edge:32 | B2 | Nov | 0 | 0 | 0 | 31.0 (29.2) | 31.0 |
| edge:32 | B2 | Dec 1-18 | 1 | -358 | -368 | 23.5 (22.3) | 23.4 |
| edge:32 | B3 | Oct | 4.5 | -1 177 | -1 954 | 33.5 (29.0) | 40.8 |
| edge:32 | B3 | Nov | 1.5 | -639 | -566 | 31.2 (29.9) | 31.0 |
| edge:32 | B3 | Dec 1-18 | 2 | -524 | -404 | 24.9 (24.0) | 23.4 |
| edge:32 | B5 | Oct | 14 | -2 344 | -3 562 | 30.0 (21.6) | 40.8 |
| edge:32 | B5 | Nov | 10 | -1 638 | -2 708 | 20.1 (14.6) | 31.0 |
| edge:32 | B5 | Dec 1-18 | 5.5 | -842 | -760 | 26.6 (24.3) | 23.4 |
| edge:32 | B10 | Oct | 47 | -3 451 | -5 085 | 24.6 (17.2) | 40.8 |
| edge:32 | B10 | Nov | 34.5 | -2 467 | -4 072 | 15.1 (12.3) | 31.0 |
| edge:32 | B10 | Dec 1-18 | 26.5 | -1 333 | -2 542 | 13.1 (11.1) | 23.4 |

- **Reading (a direction, not a verdict; no critic record yet).** (1) No cross call at any level: the book as run needs no extra margin beyond D0 at 1×. (2) Isolated positions at 5× and 10× are hit in every month (edge:0: 222 / 775 of 6 229 position-phases; the month's result with them at liquidation falls from 41 – 48 % to 13 – 27 % at 10×); at 2× and 3× it is 6 and 13 positions per phase on average (edge:0), the same few drivers (IRYS short 23.10 19:05 – 23:29, AGTUSDT short 17.10 04:35 – 04:58, EVAAUSDT 14.11, AVAAIUSDT long 7.12). (3) An isolated liquidation also CUTS a loss: the IRYS short loses −1 254 $ in the backtest and −980 $ at 2× (margin), so the month % with liquidation can be above the book's in a phase (edge:0 B5 Dec phase 250: 49.0 % against the book's 41.8 %); and it cuts recoveries inside one position (AGTUSDT short 17.10, 9 lots, 23 min: −458 $ backtest against −1 715 $ at 2×, the price came back within the position; the old reading «held to 11.11 / 6.12» was the F1 artefact). (4) Run I's best against run H's best: edge:0 has S 1.44× and net 1.36× of edge:32 for 1.6× the peak open and 2.0× the October marked drawdown on D0 (55.1 against 27.6 %), 1.25× on the own peak open (68.9 against 55.1 %); the labelled count scales with the positions (B10 775 against 433 = 1.79× for 1.78× the positions).
- **Files (rerun 21.12.2026 after F1):** `result/run-j/ddm/` — `ddm-j.md` (§ 1 drawdown, § 2 beyond −50 / −100, § 3 margin label, § 4 cross-margin equity, § 5 the 25 deepest labelled positions per book), `ddm-months.tsv`, `beyond.tsv`, `margin-months.tsv`, `margin-account.tsv`, **`margin-positions-<cell>.tsv` (EVERY labelled position, 6 files: coin, side, entry / exit time GMT+4, lots, max notional, worst move %, time of the worst move, net $, backtest exit %, the result at liquidation for each of the six labels)**, `margin.tsv` (the engine's per-(cell, phase, block) label rows), `wall.txt`, `run-marks.json` (of the first pass).

### Attack on the result (the seven moves, ours; no critic record yet)
1. **Speaker off the sentence:** every S, month %, peak open, drawdown is the reducer's / the book's own column; `edge_j.py` only filters, groups, takes medians and the one product S × D0 / peak (checked against S recomputed from `book.tsv`).
2. **The question the number answers:** S ranks the lowest block on D0; S_own ranks it on the book's WORST instant of exposure (the peak open is the maximum over phases and blocks, so a book with one rare high peak is penalised in all three months).
3. **Object and what the data see:** kept windows only; no open-window run in this step.
4. **Whose words:** the grid, E6 below 0.25 and S_own are ours (post hoc after run I); «без плеча» (peak open ≤ D0) is his.
5. **What the bar could see:** (e) is a value of ours; it rejects all E6 ≤ 0.15 cells, so those levels have no «eligible» reading; their S_own is printed from the rejected cells too (`cells-j-scored.tsv`).
6. **Open the sum:** net $ per level above; the S gain from E6 0.5 to 0.25 is +60 % exposure for +36 % net.
7. **Push the other way:** S_own divides by a maximum; a mean open notional would rank E6 differently (label (h) is the money per mean open notional: 72 700 at E6 0.25 against 122 090 at 0.5, run I); the E6 optimum on S (0.25) is bracketed only by 0.2 and 0.5 in this grid (0.3 – 0.4 untried).

### Code, wall and files
- **Code (item 5, committed):** `src/wickentry/retune/margin.rs` (`label`: per (cell, phase) from the `--marks` series; cross lines via `PortSeries::breaches` in `marks.rs`; isolated lines per position; per-block bookkeeping), `margin_tests.rs` (8 tests, the new one: the same `pos` id of one coin in two blocks is two positions; 7 before: the 1/L − mmr lines, lots closed before / not yet entered, cross breach, block delta, out-of-block position, GMT+4), `driver.rs` (`MarkRun.pos` / `.sd`; `account` numbers the positions per coin; `marks_of` calls `margin::label`; `write_marks` writes `margin.tsv` and `margin-positions.tsv` next to `marks.tsv`). **F1 (21.12.2026): `MarkRun.blk` = the calendar block of the coin job that entered the lot (`driver.rs`, `m.blk = jc.bi`), and `margin::label` keys a position by `(coin, blk, pos)`; before, `(coin, pos)` merged lots of different months because `pseq` restarts at 0 in every coin job.** The engine's trading logic is untouched. Glue: `run_j.sh`, `run_j_ddm.sh`, `edge_j.py`, `ddm_j.py` (the marks-pass tables).
- **Pre-check:** `vps-check . test margin` on srv: 12 passed (7 new), 0 failed. **`vps-check . all margin` on srv at `713169bde` (executor J2, 20.12): exit 0** — `cargo fmt --check`, `cargo clippy --release --all-targets -D warnings`, `lint-gate` and the debug-assertion test run (the `all` mode runs the whole suite, the filter does not apply): 1 643 passed, 0 failed, 7 ignored; nothing to fix. `binrel` (`alpha-wickentry-m`, md5 `759c5481…`, 5 min 19 s build, the 18:30 file of the first context was overwritten) built from the same commit.
- **F1 rerun (21.12.2026, branch `t3/tk1125-margin-f1` from master `69419c4ea`; измерено):** the marks pass alone (not the grid) with `alpha-wickentry-mf1` (md5 `b76f812d…`, built from `813faea37`), unit `tk1125-margin-f1-ddm` under `flock /data/p42-engine.lock`, data `/data/tk1125/retune-j-f1/`, wall **62.3 s** (the first pass 95.1 s); `ddm_j.py` on it. Trades unchanged: `marks.tsv` byte-equal, `positions.tsv` equal as a set (36 599 rows), `book.tsv` differs in 55 cells by ≤ 4.5e-13 (float sums, thread order); the cross label (A) 0 of 72 as before, `margin-account.tsv`, `ddm-months.tsv`, `beyond.tsv` byte-equal. After the fix the labelled net equals the book's net in 72 of 72 rows (before: 2 957 against 6 928 $ for edge:0 October phase 0, the merged positions closed in later blocks were counted there). Positions that open in one month and close in another: edge:0 286 → **0**, edge:32 153 → **0** (all 6 books: 1 665 → 0). Labels, old → new (4 phases): edge:0 B2 / B3 / B5 / B10 24 / 51 / 221 / 744 → 24 / 51 / 222 / 775, edge:32 17 / 34 / 116 / 422 → 17 / 34 / 118 / 433. The counts did NOT shrink: splitting a merged position into its months gives more positions, each crossing the 9 % and 19 % lines on its own (the thesis «the isolated labels shrink» is contradicted on the counts; the month-spanning merge only hid positions). The «at liquidation» table is regenerated from the new `margin-months.tsv`; the critic's F1 record: `docs/research/reviews/tk1125-critic-2026-12-21-hypotheses-reread.md` § 0; the Chronicle correction of L-1051: **L-1054** (kind amend, `--corrects L-1051`). Pre-check: `CHECK_HOST=srv vps-check . all retune` at `813faea37`: exit 0 (fmt, clippy -D warnings, lint-gate, tests) — 1 644 passed (1 643 + the new F1 test), 0 failed, 7 ignored.
- **Wall (измерено):** engine 135.1 s; reducers 24.8 + 25.8 s; edge_j.py < 5 s; marks pass (6 books × 4 phases × 3 months, `--marks`) 95.1 s against the base 443.4 s of the run-I marks runs (0.21×; the lever: one pass for all 6 ids); `ddm_j.py` < 5 s; the `all` check 19 min 29 s and the binary build 8 min 49 s of wall, mostly the srv queue (the build slots were held by others' cargo runs).

### Next
1. **A critic record of run J** (nothing written yet): the S_own ranking, the marked-drawdown reading (October 55.1 % of D0 is one IRYS short, 23.10 23:10, −206 %), the margin-label definitions (a position = all lots of one coin and side until flat inside one month's coin job (F1 fixed); isolated loss at liquidation = (1 / L − mmr) × the open notional, without the exchange's liquidation fee; the cross account is D0 per month, not the owner's real account).
2. The owner's open question stands as a label, not a result: which of run I's best (edge:0) and run H's best (edge:32) is the book he can hold: no cross call in either at 1×, the isolated 5× / 10× labels hit about 3.5 % / 12.4 % of the position-phases of both (222 / 775 of 6 229 for edge:0, 118 / 433 of 3 481 for edge:32).
3. Not done: the open-window runs (class i / ii / iii) and N = 20 twins for the J books (run I did them for the run-I books only); Feb – Jul NOT read, no stage 3.

## Run K (executor K2, 21.12.2026, branch `t3/tk1125-run-k-ladder-stop` = run K code `t3/tk1125-run-k-ladder` @ fac3c42f5 + tables; tune months only, Feb – Jul NOT read, no stage 3) — grid and tables done (no critic record yet)
Owner words: «я думаю что надо протитровать сетку лимиток» · «также надо попробовать стоп за импульсный хай от которого лимитки … за 0.1% или 0.2% чекнуть» · «не по одному гиперпараметру а по много сразу». Report: `result/run-k/run-k.md` (every number is a TSV of `alpha-wickentry retune ladder-tables`, `src/wickentry/retune/ladder.rs`; `md_k.py` only formats). A label under the rules of L-1049, not a verdict.
- **Chronicle:** amendment `L-1055` (kind amend, linked PS-1432, L-1043 … L-1049, TK-1125), recorded BEFORE the run. Cells: `/data/tk1125/retune-k/cells-k.tsv`, 2 991 rows (1 centre + 50 cross + 2 940 grid), 2 991 distinct base strings, 2 988 new; trials 45 145 + 2 988 = 48 133. Binary `alpha-wickentry` md5 d269bd5c… (`result/run-k/binaries.md5`).
- **Best by S (rule 2 «improves on run J's best»: S above 41.85 by more than the larger band): YES, 55.69 vs 41.85 (+13.83, larger band 4.26)** = cell 2874: `ls` 0.35, `lk` 2, `ln` 10, `lr` 1.25 (geometric), cap none, stop off; peak open 9 000 $ = 0.90 of D0; S_own 61.87 (run J's best 52.31, gain +9.56, bar 4.73: holds; against run H's best 58.02: +3.85, bar 7.82: does not hold); months of D0 64.6 / 59.0 / 47.1 % (run J's best 48.3 / 44.6 / 40.7), positions 514 / 444 / 290, realised drawdown 20.7 / 12.0 / 11.1 % (worst phase 24.4 / 12.3 / 16.3). Labels (d), (h) fail as in every earlier book. Top 6 distinct books by S are all `lr` 1.25 and cap none (55.69, 54.70, 52.60, 52.03, 51.47, 51.03).
- **Best on the own peak open:** cell 2901 (`ls` 0.35, `lk` 3, `ln` 6, stored spacing, cap none): S_own 65.98 (S 29.69, peak open 4 500 $; gain over run J's best +13.66, bar 5.46: holds).
- **Levels (eligible cells; best S): ls** 0.15 41.59, 0.2 41.21, 0.225 45.04, 0.25 54.70, 0.275 52.03, 0.3 52.60, **0.35 55.69 (the HIGH EDGE of the grid)**; **`lr`** stored list 41.85, **1.25 55.69**, 1.4 42.74, 1.6 31.60, 2 20.92 (denser is better, wider is worse; 1.25 is the lowest geometric level tried); `lk` 0 / 1 / 2 / 3: 38.33 / 42.49 / 55.69 / 54.70; `ln` 6 … 12: 43.88 / 51.47 / 54.70 (9) / 55.69 (10) / 42.49 (11) / 38.33; cap none 55.69 (the low edge), 6: 48.22, 10: 42.74, 4: 25.12 (3 cells).
- **The impulse-extreme stop (`ihs` 0.1 / 0.2 %): 0 eligible cells of 997 + 997** (stop off: 696 of 997); median S over all cells 25.68 (off) / −0.01 (0.1 %) / −0.62 (0.2 %). Mechanism (measured, dump pass over 57 cells): the gate «a rung at or beyond its own stop is not placed» removes nearly every rung: median gated share 39.4 % of the visits, and on the centre ladder the lots per phase fall from 4 057.5 (stop off, net 13 831.6 $) to **1.0 (0.1 %, net −0.4 $)** and **14.8 (0.2 %, −3.7 $)**, of which 100 % / 98.0 % of positions exit by the stop; 304 cells (274 at 0.1 %, 30 at 0.2 %) have no position in any phase or block (bar (p), the reducer's empty row). So this run answers «the stop as gate at 0.1 / 0.2 %»: it kills the ladder; the other reading (the deep rung is placed, filled and stopped at once) was NOT run.
- **Checks (измерено):** S recomputed from `book.tsv` against the reducer for all 2 991 cells, largest difference 4.99e-5 (agree to 4 digits: yes); cells 0 / 1 / 4 = run J's `edge:0` / `edge:15` / `edge:23`: S equal (41.8515 / 37.1381 / 37.7995), 0 / 0 / 1 of 12 book rows byte-equal, the differences only in the float sums `end_net`, `netted_net`, `net_bps_fill` (≤ 9.1e-13 = 1 ulp), every counter, `n_pos` and `fp_all` equal; cells with the stop off and a gated rung-second: 0; bars (a) rejects 1 760, (e) 297, (p) 304; eligible 696; (b) 1 601, (c) 1 423, (d) 997, (h) 2 687 (labels); 950 distinct books.
- **Speed (измерено; owner «Движок надо супер быстрый ультра на раст»):** engine pass **2 572.6 s wall** (Oct 1 074.8 / Nov 891.6 / Dec 604.6 s), 8 threads, one pass, contexts reused: 1.163 cells/s = 0.860 s per cell against the base 0.672 s (162 s / 241 cells, run H) = **1.28x, no «Slow»**; CPU 13 404.6 s = 65.1 % of 8 threads (srv load 8.6 – 11.8 on 8 cores: another cargo build and other children ran meanwhile); 50 081 304 cell calls, 401 µs each. Reducer 147.6 s (both bars, 47 789 cells), dump pass 308.4 s (57 cells with marks, 5.4 s per cell), tables (Rust) 3.9 s. `perf record -F 99 -g` 60 s during block 1 (18 890 samples; top self time: `driver::run_coin_job` 29.77 %, `scan::Scan::entry_cnt` 27.21 %, `Vec::from_iter` 11.95 % + 9.94 %, `scan::next_armed` 6.87 %, `engine::net_one_position` 5.49 %, `walk::walk_centre_stop` 4.03 %; `result/run-k/perf-top.tsv`) seeds a separate speed-up task; the engine is not optimised here.
- **Attack (ours, no critic record yet):** (1) the best of 2 988 cells on the same three months, 950 distinct books; the top 6 share `lr` 1.25 and cap none, so the direction is consistent but a noise maximum is partly in the top; the best of `ls` sits at the grid's high edge (0.35) and the best of `lr` at the lowest geometric level (1.25; 0 is the stored list, a different family, so 1.25 is an EDGE of the geometric levels, not interior; rule 4), so the optimum is not bracketed on either axis. (2) Peak open 0.90 of D0: close to the bar (e) (297 cells fail it); a denser ladder holds more at once. (3) The stop result is about our gate reading, not about a stop's value. (4) Marked drawdown and margin labels of the new best books were NOT measured (`dump/marks.tsv`, `margin.tsv` are on srv, unread). (5) Cap levels 4 / 10 only at the centre ladder (3 / 48 cells): the cap axis is not crossed.
### Next (run K)
1. A critic record on this reading before any claim (L-1055 rules). 2. Bracket the best: `ls` 0.4 / 0.45 / 0.5 with `lr` 1.1 / 1.15 / 1.2 / 1.25, cap none, `lk` 2 – 3, `ln` 9 – 10 (one more amendment). 3. The marked drawdown and margin labels of cells 2874, 1704, 2544, 2901 (`--marks` pass, as run J). 4. The stop, second reading (rung placed, filled, stopped at once) and wider levels (0.5 / 1 / 2 %). 5. A speed-up task from `perf-top.tsv` (the scan and the per-coin job dominate: 57 % of the self time).

## Run L (executor L2, 21.12.2026, branch `t3/tk1125-run-l-2` from `t3/tk1125-run-l` @ 246ae61e4 = run K merged with master; tune months only, Feb – Jul NOT read, no stage 3) — grid, tables, dump pass done (no critic record yet)
Owner words: «я думаю что надо протитровать сетку лимиток» · «перетитровывай, добавляй шагов, обязательно прогоняй не по одному гиперпараметру а по много сразу тоже». Report: `result/run-l/run-l.md` (every number is a TSV of `alpha-wickentry retune ladder-tables --run l`, `src/wickentry/retune/ladder.rs`; `md_l.py` only formats). A label under the rules of L-1049 / L-1055 / L-1060, not a verdict. Thesis: run K's best (cell 2874: `ls` 0.35, `lk` 2, `ln` 10, `lr` 1.25, cap none, S 55.69) sat on the edge of two axes (`ls` top, `lr` bottom); past the edge S either keeps rising or turns.
- **Chronicle:** amendment `L-1060` (kind amend, linked PS-1432, L-1049, L-1055, L-1056, TK-1125), recorded BEFORE the run; no new drop condition (the stop `ihs` is off in every cell, its gate is not active). Cells: `ls` {0.3 … 0.7: 7 levels} × (`lk`, `ln`) 7 distinct pairs (`lk` 1 / 2 / 3 × `ln` 8 / 10 / 12, the engine clips `ln` to 12 − `lk`) × `lr` {1.1, 1.15, 1.2, 1.25, 1.3} × cap {none, 6} = 490 + the centre row = **491 rows, 491 distinct base strings, 29 already run in run K (the centre + 28 cells at `lr` 1.25 with `ls` 0.3 / 0.35), 462 new trials; trials through run K 48 133 (L-1056; it already contains run K's 2 988) + 462 = 48 595.** The brief's «48 133 + run K's + new» would count run K twice; this is the count used.
- **Best by S (rule 2 «improves on run K's best»: S above 55.69 by more than the larger band): YES, 62.62 vs 55.69 (+6.94, larger band 4.26)** = cell 373: `ls` 0.6, `lk` 1, `ln` 11, `lr` 1.2, cap none; peak open 9 500 $ = 0.95 of D0; S_own 65.92; months 76.1 / 63.9 / 47.7 % of D0, positions 473 / 404 / 264, realised drawdown 21.3 / 11.5 / 10.6 % (worst phase 24.3 / 13.8 / 18.0). Top distinct books by S WITH the bars: 62.62 (373), 60.58 (183: `ls` 0.4, `lk` 2, `ln` 10, `lr` 1.2), 59.49 (242), 59.47 (122), 57.29 (63), 57.12 (304); 421 distinct books of 491 cells.
- **On the own peak open the gain does NOT hold:** S_own of cell 373 65.92 against run K's best 61.87 = +4.05, bar 4.73; against run K's best by S_own (cell 2901, 65.98) −0.06, bar 5.46. Best by S_own: cell 245 (`ls` 0.45, `lk` 2, `ln` 8, `lr` 1.3, cap none): S_own 66.97, S 40.18, peak open 6 000 $ = 0.60 of D0; gain +5.09 over run K's best, bar 7.51: does not hold either. So the S gain is real on S but small on S_own: part of it is more notional held at once.
- **Bars:** (a) rejects 0 of 491, (p) 0, **(e) rejects 178 of 491** (peak open / D0: min 0.45, median 0.90, max 2.05); 313 eligible cells; labels (b) 0, (c) 0 fail, (d) 491 and (h) 491 fail (as in every book). **Bar (e) note:** WITHOUT the bars the top S is 81.04 (cell 371: `ls` 0.6, `lk` 1, `ln` 11, **`lr` 1.1**), then 77.59 (441), 76.57 (302), 75.00 (251), 73.92 (232); cell 371 holds a peak open of 15 500 $ = 1.55 of D0 (S_own 52.29), so it is REJECTED by (e), not a result. S keeps rising as `lr` falls (denser) only by holding more at once: the best cell per `lr` level among the eligible cells is 1.1 51.36 / 1.15 59.49 / 1.2 **62.62** / 1.25 57.12 / 1.3 54.11 (eligible cells 33 / 47 / 65 / 78 / 89 of 98), and WITHOUT the bars 1.1 is the best level (81.04). Whether the yardstick (e) = D0 10 000 $ is the right one is a question for the owner and the critic (a ladder with a bigger account D0 is the owner's decision), not settled here.
- **Levels (eligible cells; best S):** `ls` 0.3 57.29, 0.35 59.47, 0.4 60.58, 0.45 59.49, 0.5 57.12, **0.6 62.62**, 0.7 59.47 (the median S of the eligible cells falls from 46.2 at 0.3 to 18.6 at 0.7: the wide ladders mostly lose); `lk` 1 / 2 / 3: 62.62 / 60.58 / 59.47; `ln` 8 / 9 / 10 / 11: 59.49 / 57.29 / 60.58 / 62.62; cap none 62.62 (135 eligible cells), cap 6 52.30 (177). The best S per pair is jagged: `ls` × `lr` best eligible cells 38 – 63 with no ridge (`result/run-l/run-l.md` § 7).
- **Which axes are still on an edge (rule 4, grid levels only, the centre row excluded):** best by S (373): `ls` 0.6 and `lr` 1.2 INTERIOR **on the eligible cells, but only because bar (e) cuts the neighbours** (the one-axis neighbours of 373 on `ls` 0.3 … 0.5 have S 64.06 / 65.89 / 68.91 / 69.88 / 68.29 and on `lr` 1.1 / 1.15 81.04 / 71.26, all failing (e); on the other side `ls` 0.7 54.74, `lr` 1.25 / 1.3 49.36 / 42.20 are lower); **`lk` 1 = LOW edge** (run K's `lk` 0 at its own cross was worse, 38.33, a different cross); **`ln` 11 = HIGH edge and not bracketable: the engine clips `ln` to 12 − `lk`** (the dump pass shows the outermost rung of cell 373 still earns +376.6 $ per phase, the outermost rung of cell 371 +1 644 $); **cap none = low edge** (cap 6 at the same cross: 47.75). Best by S_own (245): `ln` 8 LOW edge, `lr` 1.3 HIGH edge, cap none low edge; `ls` 0.45 and `lk` 2 interior.
- **Dump pass (17 cells, marks and fills, 4 phases, 3 blocks, wall 203.9 s):** lots per rung index per phase and net $ per rung index per phase (`result/run-l/fills-rung.tsv`, `fills-rung-usd.tsv`, `run-l.md` § 9): cell 373 4 phases mean 3 788 lots, rung 0 911 … rung 10 45.5; net per rung 2 393 (rung 0), 3 115 (rung 2, the maximum), 377 (rung 10); every rung of every dumped book has a positive net. A denser ladder (cell 371, `lr` 1.1) holds 5 777 lots per phase and 27 573 $ net against 3 788 and 19 322 $ at `lr` 1.2 with the same `ls`, `lk`, `ln`.
- **Checks (измерено):** S recomputed from `book.tsv` against the reducer for all 491 cells, largest difference 4.99e-5 (agree to 4 digits: yes). Equality: the centre row 0 against run J's `edge:0` and the 28 repeated cells against run K's rows (30 pairs, `result/run-l/equality.tsv`): S equal to 4 digits in all 30 pairs, every counter equal, the only differing columns are the float sums `end_net`, `net_bps_fill`, `netted_net` (≤ 9.09e-13, as run K against run J); the merge of master's MACD exit (off) did not change the engine. Cells with the stop on: 0; with a gated rung-second above 0: 0.
- **Speed (измерено):** engine pass **359.9 s wall** (Oct 158.7 / Nov 124.8 / Dec 75.9), 8 threads, one pass, contexts reused: 1.364 cells/s = **0.733 s per cell** against run K's 0.860 (0.85×) and run H's base 0.672 (162 s / 241 cells; 1.09×), no «Slow»; CPU 2 680.7 s = 93.1 % of 8 threads. Reducer 32.0 s (bar 100) + 33.0 s (bar 0), 45 289 cells; dump pass 203.9 s (17 cells, 12.0 s per cell with marks); tables (Rust) 2.4 s. The engine is not optimised here. Binaries on srv `/data/tk1125/retune-l/bin/`: engine pass `alpha-wickentry.engine-084be131` md5 084be13178d5cc077b3884281ad2799e; tables and dump pass `alpha-wickentry` = `-t` md5 1704ffb3e6e528dc786faa1b4e8df8c7 (built from the tree of 246ae61e4; between run K's base 1892f13c1 and this tree only `src/bin/alpha-wickentry.rs`, `retune/ladder.rs`, `retune/ladder_tests.rs` changed, so the engine code is the same).
- **Gates (final tree):** `vps-check . all wickentry` (fmt, clippy -D warnings, lint gate 8 of 8) green; `vps-check . test wickentry` 166 passed, 0 failed.
- **Attack (ours, no critic record yet):** (1) the best of 313 eligible cells chosen on the same three months, 421 distinct books; 48 595 trials in the family: a noise maximum is partly in the top; the surface is jagged (`ls` × `lr` best per pair 38 – 63 without a ridge), so cell 373 is one of a plateau of 57 – 62, not a point optimum. (2) The best by S sits at peak open 0.95 of D0, right under bar (e): the ordering by S is partly an ordering by how close the cell sits to the bar; the neighbours with a higher S fail it. (3) `ln` is capped by the engine at 12 − `lk`: the axis cannot be bracketed without a code change (the outermost rung still earns). (4) Marked drawdown and margin labels of cells 373 / 183 / 245 were NOT read (`dump/marks.tsv`, `margin.tsv` on srv, unread). (5) The stop is untouched (off in every cell). (6) The grid is `lr` 1.1 – 1.3 only; below 1.1 the notional only grows (bar (e)).
### Next (run L)
1. A critic record on this reading before any claim (L-1049 / L-1055 / L-1060 rules). 2. The marks pass for cells 373 / 183 / 245 (`dump/marks.tsv`, `margin.tsv` are made; read them as in run J). 3. Whether bar (e) at D0 10 000 $ is the right yardstick: the S_own view moves little (65.9 – 67.0 against 61.9 / 66.0); a ladder at a bigger account D0 is the owner's decision. 4. `ln` above 12 − `lk` (more rung slots) only as a code change, then bracket `ln` and `lk` 1. 5. A speed-up task from run K's `perf-top.tsv`.

## Run M (executor, 21.12.2026, tables and reading; pre-registration PS-1437 + PS-1438; tune months only, Feb – Jul NOT read) — 244 cells, tables M1 – M6 done, dump pass NOT run, thesis NOT SUPPORTED on the old exit
Owner words: «я думаю что надо протитровать сетку лимиток». Drop basis: the bars (a), (e), (p) and the labels of the «Drop basis» table of `result/run-m/prereg.md`, as registered in PS-1437 / PS-1438 (no new drop condition). Report `result/run-m/run-m.md`, tables `result/run-m/tables/`. Run M on the old exit is the no-MACD baseline of the owner's MACD direction («нахуя без макди блять я же говорил для макди надо и щас эту гипотезу прорабатываем»): see the card TK-1125 «Retune run M-MACD».
**Tables M1–M6 and the reading (executor, 21.12.2026, branch `t3/tk1125-retune-run-m-tables` = master a8421cd41 + `t3/tk1125-retune-run-m-grid-2` @ 0fb20c9d9; tune months only, Feb – Jul NOT read; tables binary `alpha-wickentry-tables` md5 prefix 5a908919 = table commit db6594495 + test-line fix; the dump pass was NOT run, see «Not done»).** Files: `kb/task/TK-1125/retune/result/run-m/` (`run-m.md`, `tables/*.tsv`, `wall.txt`); srv `/data/tk1125/retune-m/tables/`.
- **Equality (PS-1437 «Equality», read first): (1) and (2) hold.** The 16 old rows (row 0, the references 241 / 242 / 243, the 12 grid cells that are run L's cells) give 19 pairs against run J / K / L; S is equal to 4 digits in all 19; the only differing columns are the float sums `end_net`, `net_bps_fill`, `netted_net`, at most 9.09e-13 (the registered limit 1e-12). Re-run 373 (= row 111): S 62.6237, S_own 65.92 = run L's stored value (difference 0.0000); re-run 245 (= row 242): 66.97 = stored. **(3) Cap 12 at `ln` 9 / 11 against its cap-none twin: 24 of 40 pairs have the same book, 16 differ** (cap 12 binds there: a finding about the cap, not a rerun reason; the cap-refusal counts are in `m4-cap.tsv`). 244 cells, 244 distinct base strings, **216 distinct books among the 240 grid rows**; S recomputed from `book.tsv` against the reducer: largest difference 5.0e-5; cells with the stop on: 0.
- **M1 (best by S_own among the grid candidates WITH (e), 94 eligible): M\* = cell 111 = the re-run of run L's 373 (`ls` 0.6, `lk` 1, `ln` 11, `lr` 1.2, cap none), S_own 65.92. Gain over 373: 0.00, bar 4.73: NO.** Against 245 (66.97, own band 7.51): −1.05: NO. The best of the 240 grid rows by S_own, with or without (e), is that same cell: **0 cells above 65.92, 0 cells above the bar 70.65**. Next by S_own: cell 100 (`ls` 0.6, `ln` 9, `lr` 1.25) 65.75, cell 104 (cap 8) 64.64.
- **M2 (plateau, «gain > Y»): NO.** Y 8.91 (neighbours 7 of 8, 0 of 7 above 373), same without (e); not bracketed on the eighth side.
- **M3 (does a rung past 12 − `lk` help): NO on S_own.** Triples (60): with (e) the median `ln` 13 − `ln` 11 is −2.46 (0 positive of 22 triples with candidates), `ln` 15 − `ln` 11 −4.82 (0 positive); without (e) +0.03 (30 of 60 positive) and −1.08 (27 of 60). Where the first rung is small and the spacing dense (`ls` 0.45, `lr` 1.1 / 1.15) S_own does rise with `ln` (35.5 → 40.2 → 47.0 at `lr` 1.1; 49.3 → 57.4 → 61.7 at `lr` 1.15), but those cells hold more at once and (e) removes `ln` 13 / 15 there. Best S_own by `ln` WITH (e): 9 → 65.75 (cell 100), 11 → 65.92 (111), 13 → 62.40 (123), 15 → 58.87 (143, cap 12); WITHOUT (e): 13 → 62.44 (170, peak 11 000 $), 15 → 62.98 (134, peak 12 500 $): all below M\*. The deep-fill table (does rung ≥ 11 fill at all) needs the dump pass: **not computed**.
- **M4 (cap): no help.** Cap 8: best S_own 64.64 (cell 104) against 65.92 with no cap; cap 12: the best is the same book as none at 9 / 11 (65.92), at `ln` 13 / 15 every cap-12 cell differs from its twin (20 of 20) and is lower at the top (cell 131 62.25 against 123 62.40); the cap is per coin and side (4 000 / 6 000 $), a book-wide cap was not tried.
- **M5 (marked drawdown, margin of the top books): not computed** (needs `--marks`, the dump pass).
- **M6 (month concentration): M\* IS «chosen on November»: yes.** All 94 candidates (and the top 20 by S_own) have November as their lowest block, M\*'s November own-% is 67.2 and its rank 5 of 94; its October 77.5 (rank 51) and December 83.6 (rank 24), per 30 days. Gain of M\* over 373 by month: 0.00 / 0.00 / 0.00 (it is 373). **Result without November: M\* has no gain outside November.** Descriptive, not registered (post hoc, the best of 240): on the own-peak % of each block (not per 30 days), 17 of 240 cells beat 373 by more than 4.73 in October and 22 in December, none in November (best +1.46); picking by October or December is choosing on a month.
- **Reading label (rule PS-1437 + PS-1438 F2 / F3: a label, no winner): the thesis «a ladder past run L's edges raises S_own over 65.92 by more than the bar 4.73, holding outside November» is NOT SUPPORTED on the old exit (the Kalman take, no stop): M1 no, M2 no, M\* is not at `ln` 13 / 15, M6 says chosen on November.** Said plainly: the grid cannot show a gain at the old exit because its best cell is run L's own best; the edge at `ln` 11 is a real top of this surface (the `ln` 13 / 15 columns fall below it where (e) lets them stay), not an unbracketed edge. The owner's direction is the MACD exit: this run stays as the no-MACD baseline (card «Retune run M-MACD»).
- **Wall (измерено):** engine pass 56.5 s (244 cells, 8 threads; 0.232 s a cell, «Slow» 2.1× the base 0.11 s: 120 of 244 cells have `ln` 13 / 15 and a gate build ran on srv), reducer 31.0 s + 30.3 s, tables 1.4 s.
- **Not done:** the dump pass (`run_m.sh dump`, 125 cells, `--marks --dump-fills`, an engine pass: the brief said no engine re-run and the lock was held by the combos grid): the deep-fill table before M3, M5 (marks, margin), M4's coin shares. Run it when the engine is free: `bash /data/tk1125/retune-m/glue/run_m.sh dump`, then `FILLS=/data/tk1125/retune-m/dump/fills.tsv bash run_m.sh tables` (the label cannot change: M1 fails first).

## Run M-MACD (pre-registration PS-1443, 21.12.2026; the grid NOT run): the ladder titration under the MACD exits C1 – C4 with the stops X 0.1 – 1 % at G 10 s
84 hosts (run M's 80 no-cap cells + row 0 + 3 references) × 30 rows × 4 phases = 10 176 cell-phases, 2 407 new trials, cost 60 – 106 min on the speed-3 binary (модель; 91 – 164 min without the speed-up), text `result/run-m-macd/prereg.md`, rows `result/run-m-macd/cells-m-macd.tsv`, generator `tools/p42/tk1125/retune/cells_m_macd.py`; details and Next in the card TK-1125 «Retune run M-MACD».
