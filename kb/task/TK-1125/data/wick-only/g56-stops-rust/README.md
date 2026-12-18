# TK-1125 gap rows 5 / 6: stop cells on the Rust walker (executor, 18.12.2026)

The cell list below was written BEFORE the run; results, equality, rate and Next follow it.

Owner words (brief): «я писал всё в раст» · «нельзя просто взять и написать нужно соблюдать конвенцию скорости» · «4% зачем стоп тестировал».
Code: `src/wickwalk/` (`alpha-wick walk`, `alpha-wick tables`), branch `t3/tk1125-stop-cells-rust`; glue `tools/p42/tk1125/wick_g56_cells.py` (writes the cells file, computes nothing). Rule В-339 (computing code Rust), speed convention В-324 (throughput).
Inputs: the walker's stored fills and caches of the two bases at four phases (`/data/tk1125/wickwalk/in/fills-{r3,r2}-ph{0,250,500,750}.tsv`: `r3` = R0's gate cell, `r2` = W10s10; month 14.10 – 13.11.2026), the 1-s marks of the walker's `mtm`.
Thesis (brief): a stop that switches the ladder off, a resting stop, or a stop tighter than 0.25 of the deepest rung distance cuts the largest drawdown of the two bases at 4 of 4 phases while keeping >= 50 % of the no-exit money — or it does not, and the table shows by how much.

## Result (label: измерено — one month 14.10 – 13.11.2026 by UTC entry date, seen data, one run, no null, no critic record; my reading, a direction, not a verdict)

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

- **Best working variant: the rung stop at 0.25 x D with the ladder off after it, `stk-rgk0.25-offw`** (or `-off1h`: 14.8 / 91.6 %): the largest MTM drawdown falls from 20.1 % to 14.8 % (worst of 8: 24.2 to 16.7), below the base at 8 of 8 base-phases (P5d's plain `rgk0.25`: 7 of 8; the R0 phase +250 ms was the miss), at 90.9 % of the money; 1.5 % of the base's fills never happen, 3.3 % are stopped. Realised dd 12.8 % against 15.8 %.
- **Caveat that changes the decision: the ladder-off gain is not at every base-phase and the floor is one coin.** The worst coin of `rgk0.25` is PTBUSDT at 6 of 8 base-phases; it loses inside the ladder (no stop fires on it) and `-offw` leaves it unchanged (15.6 / 16.7 / 16.4 % at R0 +500 / +750 and W10s10 +750): after `-offw` the worst coin is PTBUSDT at 4 of 8, QUSDT at 3, LYNUSDT at 1, and the cut over the plain rung stop is at 5 of 8 (R0 +0 19.2 -> 13.1, R0 +250 18.5 -> 12.4, W10s10 +500 17.3 -> 15.6). With the stop AT the rung the worst coin is AGTUSDT at 7 of 8 (its money is the wicks that go beyond the rung: P5d). No null: the money-matched random refusal of the same 1.5 – 11 % of the fills is NOT run (empty columns), so «cuts the drawdown» is NOT yet «cuts it more than losing the same fills at random» (in P5d it was not, at 8 of 8).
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

1. The Rust nulls (another branch): the money-matched random refusal for the ladder-off cells (the dropped share is 1.5 – 11 %) and for `rgk0.25` / `rgk0` — the table's null columns are empty until then; without it no «selective» label.
2. The PTBUSDT floor (worst coin at 4 – 6 of 8 base-phases of every rung-stop cell, 15.6 – 16.7 %): a stop on losses INSIDE the ladder (the owner's tail), not another rung distance.
3. Resting stop + ladder off, and the bounce test of the 4 ms (share of taker stops exiting above their level) — both cells are one line in `tools/p42/tk1125/wick_g56_cells.py`.
4. Gap row 6 rest: the stop from a shallower rung (j = 4 / 6 of 10), a stop on the number of rungs filled, stops at 1.5 / 3 / 6 % — not run.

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

Tables (`tables.md`, `tables.csv`): per base x phase x cell, in % with the denominator named — money % = the cell's ex-UAI money in % of the SAME base and phase's `ctrl-live` money (and all coins); largest drawdown realised and at the 1-s marks = the worst single coin's, in % of that coin's one capital; fills stopped % of the base's fills. The null columns are EMPTY (the Rust nulls are finished on another branch; no Python nulls here).
