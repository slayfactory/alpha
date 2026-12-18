# TK-1125 gap rows 5 / 6: stop cells on the Rust walker (executor, 18.12.2026)

The cell list below was written BEFORE the run; results, equality, rate and Next follow it.

Owner words (brief): «я писал всё в раст» · «нельзя просто взять и написать нужно соблюдать конвенцию скорости» · «4% зачем стоп тестировал».
Code: `src/wickwalk/` (`alpha-wick walk`, `alpha-wick tables`), branch `t3/tk1125-stop-cells-rust`; glue `tools/p42/tk1125/wick_g56_cells.py` (writes the cells file, computes nothing). Rule В-339 (computing code Rust), speed convention В-324 (throughput).
Inputs: the walker's stored fills and caches of the two bases at four phases (`/data/tk1125/wickwalk/in/fills-{r3,r2}-ph{0,250,500,750}.tsv`: `r3` = R0's gate cell, `r2` = W10s10; month 14.10 – 13.11.2026), the 1-s marks of the walker's `mtm`.
Thesis (brief): a stop that switches the ladder off, a resting stop, or a stop tighter than 0.25 of the deepest rung distance cuts the largest drawdown of the two bases at 4 of 4 phases while keeping >= 50 % of the no-exit money — or it does not, and the table shows by how much.

## Result (label: измерено — one month 14.10 – 13.11.2026 by UTC entry date, seen data, one run; the MTM headline's null is the section «MTM selection null» (below p5 at 5 of 8, both conditions 4 of 8 vs 6 asked; the realised-dd nulls in «Nulls» are a weaker measure); critic record: FIX of the text; my reading, a direction, not a verdict)

**Thesis by this count: partly — it holds for the ladder-off stops, not for the resting stop, not for a tighter rung stop, not for the farthest stop.** Counts below are base-phases (2 bases x 4 phases = 8; per base of 4) where the cell's largest MTM drawdown (the worst single coin's, % of its capital) is below `ctrl-live`'s at that base-phase AND its ex-UAI money is >= 50 % of `ctrl-live`'s (the same base and phase, no stop). Table A of `tables.md`, per base and phase in B.

| cell | largest MTM dd %, mean of 8 (worst) | money % ex-UAI of `ctrl-live`, mean (min - max) | fills kept % | cut and keep >= 50 % (of 8; R0 / W10s10 of 4 each) |
|---|---|---|---|---|
| `ctrl-live` (no stop) | 20.1 (24.2) | 100 | 100 | - |
| `stk-rgk0.25` (P5d control) | 17.8 (19.4) | 88.9 (86.3 - 91.5) | 100 | 7 (3 / 4) |
| `stk-rgk0.5` (P5d control) | 17.6 (19.2) | 82.2 (73.9 - 90.9) | 100 | 7 (3 / 4) |
| `stk-rgk0.25-offw` (ladder off for the rest of the window) | 14.8 (16.7) | 90.9 (83.9 - 97.6) | 98.5 | **8 (4 / 4)** |
| `stk-rgk0.25-off24h` | 13.8 (16.7) | 80.6 (71.1 - 85.2) | 89.3 | **8 (4 / 4)** |
| `stk-rgk0-offw` (stop AT the rung, ladder off) | 16.9 (19.7) | 75.0 (65.4 - 81.0) | 97.8 | **8 (4 / 4)** |
| `stk-rgk0.5-offw` | 17.1 (18.0) | 81.0 (72.1 - 91.6) | 98.8 | 7 (3 / 4) |
| `stk-rgk0` (tighter, ladder on) | 18.3 (20.1) | 70.6 (62.8 - 77.7) | 100 | 7 (3 / 4) |
| `stk-rgk0.1` (tighter, ladder on) | 19.3 (23.0) | 71.5 (62.1 - 78.7) | 100 | 6 (2 / 4) |
| `stk-rgk0.25-rest` (resting order) | 17.8 (19.4) | 83.7 (79.2 - 86.5) | 100 | 7 (3 / 4) |
| `stk-stoppx2-rest` vs `stk-stoppx2` | 13.0 (14.0) vs 9.2 (10.8) | 14.8 vs 25.9 | 100 | 0 and 0 |
| `stk-stoppx4-rest` vs `stk-stoppx4` | 21.4 (27.1) vs 18.3 (23.0) | 42.2 vs 52.9 | 100 | 0 vs 5 |
| `stk-rgk0.25-far` (farthest open fill) | 20.2 (21.6) | 84.8 (76.6 - 90.1) | 100 | 3 (1 / 2) |
| `stk-rgk0.5-far` | 19.8 (23.7) | 87.7 (69.4 - 99.5) | 100 | 4 (2 / 2) |

- **Best working variant: the rung stop at 0.25 x D with the ladder off after it, `stk-rgk0.25-offw`** (or `-off1h`: 14.8 / 91.6 %): the largest MTM drawdown falls from 20.1 % to 14.8 % (worst of 8: 24.2 to 16.7), below the base at 8 of 8 base-phases (P5d's plain `rgk0.25`: 7 of 8; the R0 phase +250 ms was the miss) — **this is not a stop effect beyond thinning at 5 of 8 base-phases** (critic record `docs/research/reviews/tk1125-critic-2026-12-18-g56-stops.md`: the thesis «beats the money-matched null at >= 6 of 8» is NOT met, 3 of 8; the headline MTM dd was then tested by the «MTM selection null» section (below p5 at 5 of 8, both conditions 4 of 8 vs 6 asked); the «Nulls» section tests the realised dd ex-UAI, a different and weaker measure, and cannot see the 5.3 pp MTM cut against 2.0 pp realised; the §1.2 null cannot see a stop) — at 90.9 % of the money; 1.5 % of the base's fills never happen, 3.3 % are stopped. Realised dd 12.8 % against 15.8 %.
- **Caveat that changes the decision: the ladder-off gain is not at every base-phase and the floor is one coin.** The worst coin of `rgk0.25` is PTBUSDT at 6 of 8 base-phases; it loses inside the ladder (no stop fires on it) and `-offw` leaves it unchanged (15.6 / 16.7 / 16.4 % at R0 +500 / +750 and W10s10 +750): after `-offw` the worst coin is PTBUSDT at 4 of 8, QUSDT at 3, LYNUSDT at 1, and the cut over the plain rung stop is at 5 of 8 (R0 +0 19.2 -> 13.1, R0 +250 18.5 -> 12.4, W10s10 +500 17.3 -> 15.6). With the stop AT the rung the worst coin is AGTUSDT at 7 of 8 (its money is the wicks that go beyond the rung: P5d). The money-matched random refusal of the same 1.5 – 11 % of the fills was run later (section «Nulls» below): the realised drawdown beats it at 3 of 8 only, and the MTM selection null (section at the end) is below p5 at 5 of 8, both conditions at 4 of 8 vs 6 asked; so «cuts the drawdown» is NOT yet «cuts it more than losing the same fills at random» (in P5d it was not, at 8 of 8).
- **Why (my mechanism, not tested):** the fills that follow a stop inside the same fall are the losers (the all-coin money of `-offw` is 100.4 – 109.0 % of the base's at 5 of 8 base-phases with those 1.5 % of fills gone), so switching the ladder off after a stop removes the tail's re-entries at a small cost.
- **Resting stop order: no.** The three stack stops are worse on both axes than the taker 4 ms later (`stk-stoppx2-rest` 14.8 % of the money and 13.0 % dd against 25.9 % and 9.2 %; `stoppx4` 21.4 % dd against 18.3 %; `stopcap2` 16.1 against 15.4); the four rung stops keep the dd within 0 to -1.0 pp (`rgk0.25` 17.8 = 17.8) and lose 0 – 5 pp of money (`rgk0.25` 83.7 against 88.9). No resting cell reaches 4 of 4 at R0. It fills AT the level (the favourable bound), so the loss is not the price: the taker's 4 ms lets the wick bounce before the exit, the resting order is filled at the extreme print (hypothesis, not tested: it needs the share of taker stops that exit above their level).
- **Tighter than 0.25: no.** k = 0 and 0.1 cut at 7 and 6 of 8 but not further (18.3 / 19.3 % against 17.8 %) and keep less money (70.6 / 71.5 % against 88.9 %). Answer to «4% зачем стоп тестировал»: the rung-sized stops keep 71 – 92 % of the money against the 4 % stop's 52.9 %; a stop tighter than the rung adds nothing.
- **The farthest stop of the open fills: no.** It waits for every leg: dd 19.7 – 21.5 % (below the base at 2 – 5 of 8), money 72 – 88 %.
- **Reproduction of P5d (the controls walked again): MTM dd identical at every base-phase and cell printed there** (20.1 / 15.4 / 18.3 / 17.8 / 17.6 means; per phase R0 19.9 / 17.0 / 20.4 / 18.2 for `ctrl-live`); money % differs by up to 0.5 pp (`rgk0.25` 88.9 against 89.0 means, W10s10 +500 `rgk0.25` 86.7 against 87.2) and the realised dd by up to 0.2 pp (15.8 against 15.9): the walker's realised dd is the 1-s realised series (`m.f64`), P5d's is the per-coin trade list (`wick_p4_agg.summarize`); the money gap cause is not traced.

## Equality (the existing 102 cells stay bit-identical)

New binary `/data/tk1125/wickwalk/alpha-wick-g56` (md5 a9f76afa9332b40c9c31908a9e7d4321, release, built from this branch) on r3-ph0: the 102 cells and the 5 P5d cells — `rows.f64`, `m.f64`, `cells.txt` are byte-identical (`cmp`) to the earlier binary's files; the walker's Python compare against the stored runs: 102 / 102 cell-runs, 138 618 / 138 618 fills, 7 242 M rows, max abs 0.0; P5d cells 5 / 5, 6 795 fills. The six controls inside the 47-cell file equal their stored rows too (r3-ph0 and r2-ph500: 6 / 6 cells, 8 154 and 9 672 fills, max abs 0.0). Logs: `logs/equality.txt`, `logs/equality.jsonl`. Walker unit tests: 18 pass (8 new: resting stop at the level, stop AT the rung, farthest stop, ladder off in the window and across windows, a take does not switch it off, legacy 18-parameter cells file, the table ratios).

## Rate (В-324)

47 cells x 53.5 coins x 8 base-phases = 20 116 cell-coins; the walks' wall 229.1 s at 3 threads (the cache read 68.0 s, the walk 161.1 s): **Rust 20 116 cell-coins / 229 s / 3 cores = 29.3 v/s per core in wall, 41.6 v/s per core in the walk itself** (the earlier walker's base: 46 v/s per core, 102 cells in 45 s per base-phase). The per-core rate in wall is BELOW the base, because 47 cells carry the same 8.5 s cache read as 102 (one base-phase = 25 – 33 s, 0.64 of the base's wall for 0.46 of its cells); in the walk alone it is 0.9 of the base, no slower path was added. The lever (all 47 new cells in one resident pass per base-phase) holds; the next one is the fixed read: walk all 8 base-phases of a base from one resident cache, not one process per base-phase. The whole job on srv: equality + 8 walks + tables, 294 s of walker wall, one run engine (flock `/data/p42-engine.lock`, systemd unit `tk1125-g56-rust`, 3 threads).

## Files

`tables.md` (A: mean over the 8 base-phases + the counts; B: per base, four phases side by side), `tables.csv` (every base x phase x cell: fills, kept %, stopped, money in $ and % ex-UAI and all coins, largest dd MTM / realised with the coin; the two null columns EMPTY), `logs/` (wall, equality, the walk JSON, `cells-g56.tsv` = the 47 parameter vectors). Raw run outputs on srv: `/data/tk1125/wickwalk/g56/out/g56-<base>-ph<phase>/` (`rows.f64`, `m.f64`).

## Next

1. The Rust nulls: DONE in the «Nulls» section below (`nulls.csv`, `nulls-k.csv`); the critic read it (docs/research/reviews/tk1125-critic-2026-12-18-g56-stops.md): thesis not met (beats the money-matched null at 3 of 8 vs 6 asked), so no «selective» label.
   The MTM selection null (the critic's § 6 test): DONE in the section «MTM selection null» at the end (`mtm-null.csv`); the critic read it: thesis not met (4 of 8 vs 6), four of five hits one coin, PTBUSDT.
   The next test: a second month fixed in advance (R7), thesis ≥ 5 of 8 parts carried by ≥ 3 coins, money ≥ p50 of the null at 6 of 8.
2. The PTBUSDT floor (worst coin at 4 – 6 of 8 base-phases of every rung-stop cell, 15.6 – 16.7 %): a stop on losses INSIDE the ladder (the owner's tail), not another rung distance.
3. Resting stop + ladder off, and the bounce test of the 4 ms (share of taker stops exiting above their level) — both cells are one line in `tools/p42/tk1125/wick_g56_cells.py`.
4. Gap row 6 rest: the stop from a shallower rung (j = 4 / 6 of 10), a stop on the number of rungs filled, stops at 1.5 / 3 / 6 % — not run.
5. Lint debt of this branch: DONE (18.12, label: измерено). The CI branch `t3/tk1125-mtm-selection-null-ci` = master + the wick lint branch (82fd68071) + this branch; the stop modes sit on the lint-clean walker (conflicts in `src/wickwalk/{io,kernel,run}.rs` resolved onto master's code). `src/wicknull/*`, `selnull.rs`, `tables.rs` and the two `read_f64` helpers are rewritten without indexing / unchecked casts / expect (num.rs helpers, `get`, `zip`, slice patterns; no `allow`, the file-level one of `selnull.rs` is gone). Strict lints: 0 errors; budget 248 -> 8 (the 8 outside wick), `lint-gate` green; clippy `-D warnings --all-targets` 0, fmt clean, wicknull 12 and wickwalk 24 tests pass.
   Byte identity on srv (`tools/p42/tk1125/wick_lintci_verify.sh`, binaries `/data/tk1125/lintci/bin/`, `cmp` against the stored files of the earlier binaries): 48 files, 0 differ — the 102 + 5 P5d cells (`rows.f64`, `m.f64`, `cells.txt`), the 47 stop cells x 8 base-phases and `tables.csv` / `tables.md`, the Rust nulls over the new walk outputs (six files) with `nulls.csv` / `nulls-k.csv`, the P5b nulls (six files), `mtm-null.csv` / `mtm-null-draws.csv` (200 draws x 8 base-phases, 557 s).
   Speed (shared lock, neighbours at load 4.5: noisy, no exclusive timing of the walker): the 102-cell walk of r3-ph0 wall 43.8 s (`walk_s` 36.9; the stored run of the earlier binary 44.8 s, 37.9); the P5b null stage 8 threads, old / new binary alternately x 3: wall 4.86 / 5.03 / 4.54 s against 4.63 / 4.59 / 5.42 s, `draw_s` median 3.58 against 3.45 s (the stored run: 3.72 s, 3.15 s) — no slowdown beyond the noise; the `rng` conversions are exact (`f64_from_u64`), the draw loops use `zip` / `get`, no allocation added per draw.
6. The MTM selection null: the matched pool (refuse `n` random fills among the fills that follow a rung stop in a window), then the window splice for the speed (see the section «MTM selection null» below).

## What the new modes are (kernel entries 18 - 21 of `par`; all 0 = the old walker bit by bit)

| entry | name | meaning |
|---|---|---|
| 18 | `offd` | ladder off at a stop: after any stop that EXECUTES (how 8 / 9 / 17 / 19) the coin's ladder is off — -1 = the rest of the window, x > 0 = x ms from that print, carried over the coin's later windows; a fill entering in the off time never happens and is no row of the cell |
| 19 | `rest` | resting stop order: the print that crosses the stop level is the exit, AT the level, taker fee, no 4 ms delay (the favourable bound: no gap slippage, no spread); a stack stop is one level (how 8 / 9 / 17 the stack's own; how 19 the level of the leg crossed first, or last with `far`) and every leg of the side leaves at it |
| 20 | `rgon` | the rung stop is armed with k = 0 (the stop AT the deepest rung) |
| 21 | `far` | the rung stop fires only when the print is beyond the stop level of EVERY open leg whose exit order has arrived (the farthest stop of the open fills); 0 = ANY (the nearest, P5d) |

## The cells (47)

Controls, walked again in the same pass (the P5 / P5d cells; their stored rows are the equality reference): `ctrl-live` (no stop — the denominator of every money %), `stk-stopcap2`, `stk-stoppx2`, `stk-stoppx4`, `stk-rgk0.25`, `stk-rgk0.5` (P5d's k = 0.25 / 0.5).

| group | cells | count |
|---|---|---|
| rung stop tighter than 0.25 (the stop k x D beyond the deepest rung, D = that rung's distance from the centre) | `stk-rgk0` (AT the rung), `stk-rgk0.1` | 2 |
| ladder off at the stop: 6 stops x {`-offw` rest of the window, `-off1h`, `-off6h`, `-off24h` after the stop's exit print} | stops `stk-stopcap2`, `stk-stoppx2`, `stk-stoppx4`, `stk-rgk0.25`, `stk-rgk0.5`, `stk-rgk0` | 24 |
| resting stop order (`-rest`) | `stk-stopcap2`, `stk-stoppx2`, `stk-stoppx4`, `stk-rgk0`, `stk-rgk0.1`, `stk-rgk0.25`, `stk-rgk0.5` | 7 |
| farthest stop of the open fills (`-far`; and with a resting order `-far-rest`) | `stk-rgk0`, `stk-rgk0.1`, `stk-rgk0.25`, `stk-rgk0.5` | 8 |

Tables (`tables.md`, `tables.csv`): per base x phase x cell, in % with the denominator named — money % = the cell's ex-UAI money in % of the SAME base and phase's `ctrl-live` money (and all coins); largest drawdown realised and at the 1-s marks = the worst single coin's, in % of that coin's one capital; fills stopped % of the base's fills. The null columns of this table are empty; the Rust nulls are in the sections «Nulls» and «MTM selection null» below (no Python nulls here).

## Nulls (executor, 18.12.2026; label: измерено — the same month, seen data, one pass of 1 000 draws per null set, seed 7; no verdict words; critic record docs/research/reviews/tk1125-critic-2026-12-18-g56-stops.md)

Owner words: «4% зачем стоп тестировал» · «нельзя просто взять и написать нужно соблюдать конвенцию скорости».
Branch `t3/tk1125-stop-cell-nulls` = `t3/tk1125-stop-cells-rust` @ 262b6b0f2 + `t3/tk1125-wicknull-rust-port-2` (faae65d09) + this step (Rust: `Run::absorb`, `--walks MANIFEST`, `--extra DIR --extra-cells` of `alpha-wicknull`, one test; glue `tools/p42/tk1125/wick_g56_nulls.py` + `wick_g56_nulls_srv.sh`).

**Input.** The walker's own output of the 47 cells at 8 base-phases (`--walks logs/nulls-walks.tsv`: 8 walker dirs, every cell enters as `ph<P>|<base>|<cell>`, base `W10s10` = r2, `r0` = r3), read by `read_walk` = the first real-walker-output use of `--walk`; plus the four ungated references `ph<P>|ref` from P5b's stored `nullin` (the walker has no ungated cell). One resident run, ONE null pass. Capitals: the 57 symbols have one capital in all 8 fills files and it equals P5b's `capitals.csv` (checked, 0 differ).
**Jobs = P5b's, per cell** (752 jobs = 47 cells x 8 base-phases x 2; 388 distinct null sets of 1 000 draws, seed 7):
* **money-matched null** (`qkind money`): the base's `ctrl-live` fills thinned at q = the share of the base's ex-UAI money the cell does NOT keep (so the null has the cell's money), episode mode;
* **§1.2 tail null** (`qkind share`): the ungated reference `ph<P>|ref` thinned to the base's fill share (q = 1 - n(`ctrl-live`) / n(ref)), episode and fill modes.
**Statistic and flags (written before the run).** Largest dd % ex-UAI = the worst single coin's REALISED drawdown in % of that coin's one capital (the null thins fills; it has no 1-s marks, so `tables.csv`'s MTM dd is a different measure). «dd below p5» = `low_dd` of `verdict.tsv`: the cell's value < p5 of that null's value. `lower` = P5b's tail flag (episodes < -2 % ex-UAI, or the ten worst episodes' loss, below p5); `ctrl-live` has q = 0 in its own money-matched null, so its money columns are 0 by construction.
**Counts: k of 8 base-phases** (2 bases x 4 phases; denominator 8 in every cell; all 47 cells in `nulls-k.csv`; rows here = the six controls and every cell with dd below the money-matched p5 at >= 1 base-phase):

| cell | money-matched: dd below p5 | money-matched: tail `lower` | §1.2 episode: dd below p5 | §1.2 episode: `lower` | §1.2 fill: dd below p5 | §1.2 fill: `lower` |
|---|---|---|---|---|---|---|
| `ctrl-live` | 0 | 0 | 1 | 8 | 0 | 8 |
| `stk-stopcap2` | 0 | 0 | 2 | 8 | 1 | 8 |
| `stk-stoppx2` | 0 | 0 | 8 | 8 | 8 | 8 |
| `stk-stoppx4` | 0 | 0 | 0 | 8 | 0 | 8 |
| `stk-rgk0.25` | 0 | 0 | 1 | 7 | 0 | 7 |
| `stk-rgk0.5` | 0 | 0 | 0 | 4 | 0 | 3 |
| `stk-rgk0.25-offw` | 3 | 1 | 5 | 8 | 3 | 8 |
| `stk-rgk0.25-off1h` | 3 | 1 | 5 | 8 | 3 | 8 |
| `stk-rgk0.25-off6h` | 2 | 0 | 5 | 8 | 3 | 8 |
| `stk-rgk0.25-off24h` | 2 | 0 | 5 | 8 | 3 | 8 |
| `stk-rgk0-off6h` | 2 | 2 | 6 | 8 | 5 | 8 |
| `stk-rgk0-off24h` | 4 | 0 | 8 | 8 | 8 | 8 |

Thesis cell `stk-rgk0.25-offw`, per base-phase (`nulls.csv` has every cell; % of the coin's one capital):

| base | phase | largest dd % ex-UAI (cell) | money-matched null p5 / p50 | below p5 | §1.2 episode null p5 | below p5 | §1.2 fill null p5 | below p5 |
|---|---|---|---|---|---|---|---|---|
| W10s10 | 0 | 12.83 | 12.18 / 14.79 | no | 14.55 | yes | 13.32 | yes |
| W10s10 | 250 | 11.29 | 14.39 / 16.22 | yes | 14.59 | yes | 13.10 | yes |
| W10s10 | 500 | 14.65 | 10.93 / 14.12 | no | 15.47 | yes | 14.58 | no |
| W10s10 | 750 | 14.06 | 11.22 / 14.74 | no | 13.82 | no | 13.39 | no |
| r0 | 0 | 12.93 | 13.54 / 13.72 | yes | 12.61 | no | 11.98 | no |
| r0 | 250 | 11.12 | 14.22 / 15.73 | yes | 12.86 | yes | 11.77 | yes |
| r0 | 500 | 13.08 | 10.86 / 14.30 | no | 13.73 | yes | 12.77 | no |
| r0 | 750 | 13.98 | 11.40 / 13.98 | no | 12.14 | no | 11.98 | no |

Thesis counts for `stk-rgk0.25-offw` (the brief's thesis: beats the money-matched null and the §1.2 tail null at >= 6 of 8): money-matched dd below p5 **3 of 8** (tail `lower` 1 of 8); §1.2 episode dd below p5 **5 of 8**, fill **3 of 8**; §1.2 `lower` 8 of 8 in both modes (`ctrl-live` itself: 8 of 8).

**Equality (the first walker + nulls chain).** `wick_null_compare.py p5b` on this run against P5b's stored table (4 decimals) and its Python pass at full precision: the cells both runs hold are `ctrl-live`, `stk-stopcap2`, `stk-stoppx2`, `stk-stoppx4` (`stk-rgk0.25` / `0.5` are P5d cells, not in P5b's table) = 32 rows (4 cells x 8 base-phases): every numeric column within 5e-5 (stored, its rounding) and 1.1e-13 (Python full precision), **9 verdict columns against each reference (18 comparisons), 0 mismatches**, the 5 k-of-4 counts per base and cell against each reference 0 mismatches (`logs/nulls-compare.txt`). `null.tsv` / `verdict.tsv` / `verdict-k.tsv` are byte-identical at 1 and 3 threads (md5).
**Rate (В-324; shared engine lock, systemd-run, nice 10, srv load 8 - 9 of 8 cores from other builds — not a clean timing).** 388 000 draws; 3 threads: wall 9.51 s (read of 8 walker dirs + references 1.03 s, plan 0.23 s, draws 8.18 s), user 20.7 s = 40 800 v/s wall = 13 600 v/s per core in wall = 0.58 of the base 23 450 v/s per core (the nulls port's 187 600 v/s on 8 cores, idle host); 1 thread: wall 18.66 s, user 17.2 s = 20 800 v/s = 0.89 of the base per core. The lever (all 47 cells x 8 base-phases in one resident pass, 4 refs shared) held: one process, 1.0 s read, 388 sets for 752 jobs; the 3-thread per-core figure is a shared-host effect (user seconds 20.7 vs 17.2 for the same draws), to be remeasured exclusive if it matters. null + metrics + table: 12.5 s wall.
**Files:** `nulls.csv` (376 rows = 47 cells x 8 base-phases: dd obs, null p5 / p50 of largest dd ex-UAI and p5 all coins, `*_beats_dd`, `*_lower`, `*_low_i`, `*_low_ii`, the money-matched null's money p5 / p95; `money_` / `share_ep_` / `share_fill_` prefixes), `nulls-k.csv` (per cell, the same flags summed over the 8 base-phases), `logs/nulls-compare.txt`, `logs/nulls-run.txt`, `logs/nulls-walks.tsv`. `tables.csv`'s two null columns stay empty (it is the walker's own table); raw `null.tsv` (1.5 MB), `verdict*.tsv`, `per-coin.tsv`, `summary.tsv` on srv: `/data/tk1125/g56nulls/rust/` (jobs `/data/tk1125/g56nulls/jobs.tsv`, binary `/data/tk1125/g56nulls/bin/alpha-wicknull`, md5 f662b3b52cdb5ec18bf16cc543286c29). Re-run: `systemd-run --unit=tk1125-g56nulls --collect -p MemoryMax=20G -p Nice=10 -E P42_MODE=shared bash /data/tk1125/g56nulls/code/wick_g56_nulls_srv.sh jobs null metrics table compare`.
**Not checked:** the null above is not run on the MTM dd (that is the section «MTM selection null» below); `stk-rgk0.25` / `0.5` and the ladder-off cells have no Python reference (their equality rests on the four shared cells and on the shared code path); one month, seen data.

## MTM selection null (executor, 18.12.2026; label: измерено — the same month, seen data, 200 draws per base-phase, seed 7; no verdict words; critic record docs/research/reviews/tk1125-critic-2026-12-18-g56-mtm-null.md)

Owner: «а нужно чтобы он не денег добавил а идиотизма сократил» · «нельзя просто взять и написать нужно соблюдать конвенцию скорости». The test is § 6 of the critic record (`docs/research/reviews/tk1125-critic-2026-12-18-g56-stops.md`); the code is `src/wickwalk/selnull.rs`, `alpha-wick selnull` (В-339: all computing in Rust).

**What is compared.** `stk-rgk0.25-offw` removes `n` fills of `stk-rgk0.25` at a base-phase (the re-buys after a rung stop; `n` = fills of `stk-rgk0.25` minus fills of `-offw`, 18 – 29, all coins). The null refuses `n` RANDOM fills of `stk-rgk0.25` instead (uniform over all its fills of all coins, UAIUSDT included), 200 draws per base-phase, `Pcg64(7 + draw)`. A refused fill never happens: the coin is walked again by the same walker (`walk_coin`), so the stops of the other fills, the 1-s marks and the series all follow, nothing is subtracted afterwards. Statistic = the largest MTM dd (1-s marks) over coins, % of the coin's one capital — the measure of the claim (all coins); the same without UAIUSDT (`ex`), and the sum of the five largest coin dd ex-UAI (`w5`, the critic's second statistic, sees the tail and not one coin). «Below p5» is strict (`-offw` < null p5). Thesis written before the run: `-offw`'s MTM dd is below the p5 of the random refusals at >= 6 of 8 base-phases (denominator 8 = 2 bases x 4 phases; money: `-offw` ex-UAI money >= the null's p50 as the critic's second condition).

**Counts (k of 8 base-phases).** MTM dd below the null p5: **5 of 8** all coins (the claim's measure), **5 of 8** ex-UAI, **5 of 8** `w5`. Money ex-UAI of `-offw` >= null p50: 6 of 8. Both (dd below p5 AND money >= p50): **4 of 8** — the thesis of § 6 is this conjunction, so its count is **4 of 8 against the 6 asked: not met** (critic record `docs/research/reviews/tk1125-critic-2026-12-18-g56-mtm-null.md`). The dd alone is 5 of 8, but four of those five hits are ONE coin, PTBUSDT (the +0 / +250 phases of both bases, where a rung stop fires on it); the fifth (W10s10 +500) is QUSDT, 2 of 200 draws below, and there `w5` is not below p5.

| base +phase ms | n removed | dd `stk-rgk0.25` % | dd `-offw` % | null p5 / p50 % | `-offw` < p5 | random draws below `-offw` (of 200) | money ex-UAI `-offw` $ | null p50 $ | >= p50 |
|---|---|---|---|---|---|---|---|---|---|
| r0 +0 | 24 | 19.2 | 13.1 | 16.6 / 19.2 | yes | 0 | 2417 | 2197 | yes |
| W10s10 +0 | 29 | 19.4 | 15.2 | 17.0 / 19.4 | yes | 0 | 2671 | 2559 | yes |
| r0 +250 | 20 | 18.5 | 12.4 | 16.2 / 18.5 | yes | 0 | 2985 | 2757 | yes |
| W10s10 +250 | 22 | 19.0 | 13.2 | 17.5 / 19.0 | yes | 0 | 3325 | 3095 | yes |
| r0 +500 | 18 | 15.6 | 15.6 | 14.6 / 15.6 | no | 26 | 2957 | 2861 | yes |
| W10s10 +500 | 28 | 17.3 | 15.6 | 15.9 / 17.3 | yes | 2 | 2551 | 2587 | no |
| r0 +750 | 18 | 16.7 | 16.7 | 15.4 / 16.7 | no | 28 | 2818 | 2796 | yes |
| W10s10 +750 | 23 | 16.4 | 16.4 | 16.4 / 16.4 | no | 9 | 2561 | 2593 | no |

What the table shows: at the four phases +0 and +250 `-offw` is 1.4 – 6.3 pp under the base and under the null p5 (0 of 200 random draws are as low at all four; at W10s10 +500, the fifth dd hit, 2 of 200); at +500 and +750 it equals the base at 3 of 4 (the worst coin is one that no stop touches: 15.6 / 16.7 / 16.4 %, the PTBUSDT floor of the critic record) and sits inside the null. The null p50 equals the base dd at 8 of 8: a random refusal of 18 – 29 of 1 359 – 1 526 fills leaves the worst coin untouched in at least half of the draws (median 11 – 15 of the ~54 coins lose a fill), so the null is narrow above and wide only below — it is a test of «which fills», not of «how many».

**Equality (the observed cells).** The two observed cells are walked again by the same `walk_coin` inside the pass; against this README's `tables.csv` (`logs/mtm-null-check.json`): fills 0 differences at 8 of 8, money ex-UAI 0, MTM dd max abs difference 5e-4 (the 3 decimals of the csv).

**Speed (В-324; the convention: one resident pass, threads over (draw, coin) on a flat queue).** The cached windows of a base-phase are prepared once; the two cells are walked once; a draw walks again only the coins that lose a fill, the others keep the base dd. Whole run, 8 base-phases x 200 draws = 1 600 draws, 21 161 coin re-walks + the 2 observed cells: wall 582.7 s, user 1 595.8 s, 3 threads, shared lock, srv load 5.9 of 8 (`logs/mtm-null-wall.txt`; not a clean timing). One base-phase alone under the EXCLUSIVE lock at load 1.0 (r0 +0, 200 draws, 2 791 re-walks): wall 70.7 s (cache read 1.5 GB + 1.7 s base walk + null stage 59.3 s), user 183.5 s = 2.8 draws / s on 3 cores = 47 re-walks / s = 65 ms of cpu per re-walk. Slow against the base walker's 34 ms per cell-coin (20 116 cell-coins / 229 s / 3 cores): not the load (the shared and the exclusive run give 57 s and 59 s for the same base-phase) — the unit is a WHOLE coin and the coin that loses a fill is drawn by its fill share, so large coins are walked more often than the mean coin (my reading, not measured by a profile). Lever not taken (the pass is already resident): walk again only the windows that lose a fill and splice their marks into the coin's stored series; windows are independent for a cell with no ladder-off, so it is exact — at most ~9 x fewer prints per re-walk (модель: 494 windows over 54 coins at r0 +0, one window touched per refusal; the dd sweep over the coin's series stays).

**Tests:** `alpha-wick` unit tests `selnull_*` (3, green on the build host): the refused sets are seeded, distinct and of the asked size; money and dd of every draw follow the walker (money = a count of fills, the dd doubles exactly when a coin keeps two stopped fills, UAI excluded from `ex`); one and four threads give identical draws bit for bit; `n` = 0 returns the base cell. Clippy `-D warnings --all-targets` clean.

**Not checked:** the refused fills are uniform over all fills; the removed fills of `-offw` are not (they come after a stop in the same window), so a null that draws only among the fills that follow a rung stop in a window (matched to when and where `-offw` removes) is not run; the statistic is a max over ~54 coins and moves with one coin; one month, seen data, the `-offw` cell was picked among 47 on this month; no held-out month; the critic read it (docs/research/reviews/tk1125-critic-2026-12-18-g56-mtm-null.md: thesis conjunction 4 of 8 vs 6 asked, four of five hits one coin, PTBUSDT).

**Files:** `mtm-null.csv` (per base-phase: observed, null p5 / p50 / p95 of the three statistics, `test_below_p5_*`, random draws below `-offw`, money), `mtm-null-draws.csv` (all 1 600 draws: dd all / ex / w5, money, coins hit), `logs/mtm-null-*` (runs, wall, selnull.out, check). Binary `/data/tk1125/wickwalk/alpha-wick-mtmnull` (md5 1e135458a4ba…), glue `tools/p42/tk1125/wick_g56_mtmnull_srv.sh`, `wick_g56_mtmnull_check.py`.
