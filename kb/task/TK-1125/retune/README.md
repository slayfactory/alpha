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
