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
