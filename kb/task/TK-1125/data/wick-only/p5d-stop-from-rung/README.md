# TK-1125 round 2, row P5d: the stop sized from the ladder (beyond the coin's deepest rung) on R0's gate cell and W10s10 at four grid phases (executor, 18.12.2026)

Owner words (brief): «4% зачем стоп тестировал» · «Когда все досчитается смотрю дохуя всего не считано» · «И почему 3 часа это быстро?» · «все нужно в ПРОЦЕНТАХ!»
Base fills: `../p4-p5-gate-cross/` (ctrl-live and the 2 % stack stop are bit-identical in `../p5b-six-exits-phases/runs/`, which is the stored input). Walker: `tools/p42/tk1125/wick_r5_kernel.py` (`stack_walk`, P5b's, plus the rung stop). Driver `wick_p5d.py`, tables `wick_p5d_agg.py`, per-coin tail table `wick_p5d_tail.py`, queue `queue_wick_p5d.sh`.
Thesis (brief): the stop grid 1 / 2 / 4 / 8 % beyond the stack's average entry price was a doubling grid, not sized from the wicks. A stop placed a fixed distance beyond the coin's deepest ladder rung (the rung depth known at the decision second, from the ladder in force) should cut the tail without cutting normal wicks.

**Result (label: измерено — one month 14.10–13.11.2026 by UTC entry date, seen data, nothing registered, no critic record; my reading, a direction, not a verdict). Thesis by this count: partly — the first half holds (the two best cells keep 82 – 89 % of the money and stop 2.9 – 3.3 % of the fills), the second does not (the tail is not cut: 0 of 8 below the money-matched null, the ten worst episodes go UP at 7 – 8 of 8 base-phases).** All % are of the coin's ONE capital (the E1 base's) unless a column names another denominator; «money» is the ex-UAI money in % of the same base and phase with no exit — a cost column, never a result.
- **Best working variant: `stk-rgk0.5` (the stop 0.5 x D beyond the deepest rung, D = that rung's distance from the centre) and `stk-rgk0.25`.** The largest drawdown at 1-s marks falls from 20.1 % to 17.6 % / 17.8 % (means of the 8 base-phases = 2 bases x 4 phases; worst base-phase 24.2 % to 19.2 % / 19.4 %) at 82.2 % / 89.0 % of the money (73.8 – 90.8 / 86.2 – 91.5), below the base at 7 of 8 base-phases; 2.9 % / 3.3 % of the fills are stopped. Against the 4 % stop the cells cut as far AND keep at least as much money at 5 (`rgk0.5`) / 4 (`rgk0.25`) of 8 base-phases (weak); not on the ten worst episodes (0 of 8 strict).
- **Caveat that changes the decision: the rung stop does not touch the tail the owner means.** Ten worst episodes ex-UAI: base 43.0 pp, `stk-rgk0.25` 47.8, `stk-rgk0.5` 50.8 (higher at 7 / 8 of 8 base-phases); episodes below -2 % ex-UAI: 16.2 base, 16.9 / 18.0. Against the money-matched null no cell of the five is below its p5 at any base-phase (0 of 8 each; the 2 % and the 4 % stops also 0 of 8): losing the same 11 – 30 % of the money at random gives the same tail. The §1.2 rule does not tell them apart (the base is «lower» than its null at 8 of 8).
- **Why: the losing stacks sit inside the ladder, the money is made beyond it.** Per coin (table below): AGTUSDT earns 21.2 % of its capital with no exit; a stop beyond its deepest rung cuts that to 15.5 % / 12.3 % and its worst trade falls from -4.8 % to -16.2 % / -21.1 %: its money is the wicks that go through the whole ladder and come back. PTBUSDT (-11.6 %, MTM drawdown 17.3 %) and LYNUSDT (-9.5 %, 12.0 %) lose inside the ladder and the rung stop leaves them as they are (17.5 / 16.7 % and 11.5 / 11.6 %); the 4 % stop cuts PTB to 8.7 % and LYN to 7.1 %.
- **«4% зачем стоп тестировал» — answer.** The 1 / 2 / 4 / 8 % beyond the stack's average price (`stk-stoppx*`) were R5's own reading of the word «стоп» (the `ours` flag in `wick_r5.build_cells`), a doubling grid, not sized from anything. The ladder it sat on reaches its deepest rung a median 8.8 % (p90 26.1 %, max 139.8 %) beyond the fill's entry (W10s10; R0: 8.5 / 26.0 / 139.8): a 4 % stop sits INSIDE the ladder of the median fill, so it stops 14.5 % of the fills (the rung stops 2.9 – 3.3 %) and keeps 52.7 % of the money (45.4 – 61.8). It is also the only reference that lowers the episode count (13.5 against 16.2) — and at UAIUSDT it turns -4.2 % into +2.9 %.
- **What was not run:** the rung stop with k below 0.25 or exactly 0; the stack rule «the farthest stop of the open fills» (this run uses the nearest); a stop from a shallower rung (the j-th); a stop on the number of rungs filled. Paths below.

## Tables (% of the coin's one capital; every cell, four phases side by side, the reconcile and the blind checks: `tables.md`; per coin with the columns of the «Result tables» rule: `per-coin-tables.md`; the tail coins: `tail-coins.md`)

**A. The five rung cells and the two references, means over the 8 base-phases** (the largest drawdown is the worst single coin's at each base-phase, then averaged over the 8)

| cell | largest MTM dd % (worst of 8) | largest realised dd % | ten worst episodes ex-UAI, loss pp | episodes < -2 % ex-UAI | money % of the same base with no exit (min - max) | fills stopped, % of the base's fills | MTM dd below the base's (of 8) | dominates the 4 % stop, weak / strict (of 8) | below the money-matched null (of 8) |
|---|---|---|---|---|---|---|---|---|---|
| `ctrl-live` no exit (the base) | 20.1 (24.2) | 15.9 | 43.0 | 16.2 | 100.0 | 0.0 | - | - | 0 |
| `stk-stopcap2` stack stop 2 % of the coin's capital (P5) | 15.4 (17.8) | 14.5 | 25.4 | 29.4 | 38.1 (22.9 - 54.4) | 15.0 | 8 | - | 0 |
| `stk-stoppx4` stop 4 % beyond the stack's average price | 18.3 (23.0) | 16.9 | 30.2 | 13.5 | 52.7 (45.4 - 61.8) | 14.5 | 7 | - | 0 |
| `stk-rgk0.25` 0.25 x D beyond the deepest rung | 17.8 (19.4) | 15.4 | 47.8 | 16.9 | 89.0 (86.2 - 91.5) | 3.3 | 7 | 4 / 0 | 0 |
| `stk-rgk0.5` 0.5 x D beyond the deepest rung | 17.6 (19.2) | 15.9 | 50.8 | 18.0 | 82.2 (73.8 - 90.8) | 2.9 | 7 | 5 / 0 | 0 |
| `stk-rgk1` 1 x D beyond the deepest rung | 21.3 (23.6) | 20.2 | 60.1 | 18.0 | 71.2 (59.1 - 83.0) | 2.5 | 2 | 0 / 0 | 0 |
| `stk-rgx0.5` 0.5 % of the rung's price beyond it | 19.3 (21.9) | 19.0 | 57.7 | 18.1 | 72.2 (66.3 - 76.7) | 5.1 | 6 | 1 / 0 | 0 |
| `stk-rgx1` 1 % of the rung's price beyond it | 19.7 (22.2) | 19.3 | 58.1 | 18.5 | 69.9 (62.0 - 75.1) | 4.6 | 6 | 1 / 0 | 0 |

**B. The two best rung cells by base and phase (+0 / +250 / +500 / +750 ms)**

| base | cell | largest MTM dd % | largest realised dd % | ten worst episodes ex-UAI, loss pp | money % of the same base with no exit | fills stopped, % |
|---|---|---|---|---|---|---|
| W10s10 | `ctrl-live` | 20.3 / 20.4 / 24.2 / 20.5 | 18.2 / 17.8 / 15.9 / 17.0 | 45.1 / 38.3 / 46.0 / 46.2 | 100.0 / 100.0 / 100.0 / 100.0 | 0 |
| W10s10 | `stk-rgk0.25` | 19.4 / 19.0 / 17.3 / 16.4 | 15.7 / 17.9 / 14.6 / 14.8 | 49.2 / 41.1 / 58.8 / 46.1 | 87.7 / 90.8 / 87.2 / 91.2 | 3.3 / 3.1 / 3.5 / 3.0 |
| W10s10 | `stk-rgk0.5` | 18.3 / 17.5 / 19.2 / 17.9 | 16.0 / 16.9 / 16.6 / 16.3 | 54.8 / 54.0 / 49.2 / 49.8 | 76.7 / 76.7 / 90.8 / 85.2 | 3.1 / 2.7 / 2.9 / 2.6 |
| R0 gate cell | `ctrl-live` | 19.9 / 17.0 / 20.4 / 18.2 | 13.7 / 15.7 / 14.5 / 14.0 | 44.6 / 37.1 / 43.8 / 42.9 | 100.0 / 100.0 / 100.0 / 100.0 | 0 |
| R0 gate cell | `stk-rgk0.25` | 19.2 / 18.5 / 15.6 / 16.7 | 15.5 / 17.2 / 13.8 / 14.0 | 48.9 / 38.7 / 55.6 / 44.4 | 86.2 / 91.5 / 87.4 / 90.1 | 3.7 / 3.2 / 3.5 / 3.1 |
| R0 gate cell | `stk-rgk0.5` | 17.3 / 17.0 / 16.8 / 16.8 | 14.0 / 15.7 / 16.1 / 15.3 | 54.7 / 48.8 / 47.6 / 47.5 | 73.8 / 78.4 / 89.9 / 85.9 | 3.4 / 2.7 / 2.9 / 2.6 |

**C. Per coin: the five coins that carry the largest drawdown of the base, mean over the 8 base-phases** (% of the coin's own capital; the net in $ last; `tail-coins.md` has the range of the MTM drawdown, the win rate and the losses in a row, `per-coin-tables.md` every coin)

| coin | cell | trades | net % | max dd % (realised) | MTM dd % | worst trade % (of 8) | capital $ | net $ |
|---|---|---|---|---|---|---|---|---|
| AGTUSDT | `ctrl-live` | 56 | 21.2 | 2.1 | 19.6 | -4.8 | 3000 | 637 |
| AGTUSDT | `stk-stopcap2` | 56 | 6.6 | 5.7 | 6.0 | -7.0 | 3000 | 197 |
| AGTUSDT | `stk-stoppx4` | 56 | 10.6 | 5.1 | 5.2 | -6.3 | 3000 | 319 |
| AGTUSDT | `stk-rgk0.25` | 56 | 15.5 | 7.7 | 8.7 | -16.2 | 3000 | 466 |
| AGTUSDT | `stk-rgk0.5` | 56 | 12.3 | 10.9 | 11.6 | -21.1 | 3000 | 369 |
| QUSDT | `ctrl-live` | 191 | 6.7 | 14.4 | 17.4 | -28.7 | 4000 | 270 |
| QUSDT | `stk-stopcap2` | 191 | 1.0 | 14.5 | 15.4 | -16.0 | 4000 | 40 |
| QUSDT | `stk-stoppx4` | 191 | -4.1 | 16.9 | 18.3 | -7.1 | 4000 | -163 |
| QUSDT | `stk-rgk0.25` | 191 | 5.3 | 13.6 | 15.3 | -19.3 | 4000 | 212 |
| QUSDT | `stk-rgk0.5` | 191 | 1.2 | 15.5 | 17.2 | -19.3 | 4000 | 48 |
| UAIUSDT | `ctrl-live` | 42 | -4.2 | 11.6 | 13.6 | -28.2 | 5000 | -209 |
| UAIUSDT | `stk-stopcap2` | 42 | 0.0 | 5.6 | 5.6 | -20.1 | 5000 | 0 |
| UAIUSDT | `stk-stoppx4` | 42 | 2.9 | 1.9 | 2.2 | -4.9 | 5000 | 143 |
| UAIUSDT | `stk-rgk0.25` | 42 | -0.8 | 7.8 | 9.7 | -28.2 | 5000 | -41 |
| UAIUSDT | `stk-rgk0.5` | 42 | -1.5 | 8.4 | 10.2 | -28.2 | 5000 | -75 |
| PTBUSDT | `ctrl-live` | 24 | -11.6 | 14.2 | 17.3 | -13.4 | 2500 | -289 |
| PTBUSDT | `stk-stopcap2` | 24 | -6.8 | 9.2 | 9.6 | -10.4 | 2500 | -169 |
| PTBUSDT | `stk-stoppx4` | 24 | -5.4 | 8.3 | 8.7 | -5.8 | 2500 | -135 |
| PTBUSDT | `stk-rgk0.25` | 24 | -12.7 | 15.1 | 17.5 | -15.3 | 2500 | -316 |
| PTBUSDT | `stk-rgk0.5` | 24 | -12.0 | 14.5 | 16.7 | -13.4 | 2500 | -301 |
| LYNUSDT | `ctrl-live` | 27 | -9.5 | 9.5 | 12.0 | -9.3 | 2500 | -237 |
| LYNUSDT | `stk-stopcap2` | 27 | -5.7 | 5.7 | 6.2 | -7.4 | 2500 | -142 |
| LYNUSDT | `stk-stoppx4` | 27 | -6.4 | 6.5 | 7.1 | -6.0 | 2500 | -160 |
| LYNUSDT | `stk-rgk0.25` | 27 | -9.4 | 9.4 | 11.5 | -9.3 | 2500 | -235 |
| LYNUSDT | `stk-rgk0.5` | 27 | -9.5 | 9.6 | 11.6 | -9.3 | 2500 | -238 |

**D. The geometry the rung stop is sized from** (per fill, the four phases pooled; W10s10 6 309 fills, R0 5 678 fills; `tables.md` §3)

| quantity | W10s10 median / p90 / max | R0 median / p90 / max |
|---|---|---|
| the deepest rung beyond the fill's entry, % of the entry price | 8.76 / 26.10 / 139.76 | 8.52 / 26.03 / 139.76 |
| D = the deepest rung's distance from the centre, % of the centre | 11.14 / 32.23 / 136.90 | 10.80 / 31.21 / 136.90 |
| the stop of `stk-rgk0.25` beyond the entry, % of the entry price | 11.56 / 34.36 / 178.69 | 11.24 / 34.03 / 178.69 |
| the stop of `stk-rgk0.5` beyond the entry, % | 14.43 / 42.91 / 217.61 | 14.01 / 42.03 / 217.61 |
| the stop of `stk-rgk1` beyond the entry, % | 20.03 / 59.61 / 295.47 | 19.50 / 57.67 / 295.47 |
| the stop of `stk-rgx0.5` / `stk-rgx1` beyond the entry, % | 9.25 / 26.59 / 139.56 and 9.75 / 27.11 / 139.36 | 9.01 / 26.49 / 139.56 and 9.51 / 26.97 / 139.36 |

## Checks (attack on the result, before it leaves)

- **Reconcile, exact.** The rebuilt `ctrl-live` equals the engine's own exits at every fill of the 8 base-phases (exit time and net, `reconcile-ctrl-live.csv`); the walker on the rebuilt fills equals the STORED rows of `stk-stopcap2` and `stk-stoppx4` of P5b at every fill (exit index, time, net: 100 % of 1 359 – 1 612 fills per base-phase, `reconcile-stored-rows.csv`); the drawdown at 1-s marks per coin of the three reference cells equals the stored value in 428 of 428 coin rows (the 140 stored coin rows with no fill are zero).
- **No look-ahead.** The deepest rung is built from the fill's own rung data of its decision second. Blind check of the ladder model (`ladder-check.csv`): fills of one burst (one coin, window, decision second, side), 299 – 372 bursts per base-phase, give the same base = level + sd x j x unit to a median 0.00 bps, p90 0.78 – 1.06 bps, max 3.7 – 6.6 bps of the price (the tick rounding of the level).
- **The trigger, from the walker's own outputs (`stop-check.csv`).** Every stopped stack (8 – 25 per rung cell and base-phase) holds a fill whose worst excursion reached its own stop distance (100 %); no unstopped fill went beyond its own stop level while open (0 of the 40 cell rows). Plus the unit test `test_stop_from_the_deepest_rung` (hand-built stack: trigger print, exit print one print later at 4 ms, how 19, the nearest of two ladders closes both, margin 0.25 x D / 1 % of the rung / never reached, rg omitted = the old walker): 8 passed (the test file of the walker, run on the PC, one process).
- **Not checked / limits.** One month, one set of coins, four phases of one grid: the phases are one sample shifted by milliseconds, not independent months. The deepest rung is estimated within one tick (the base of the burst is not stored). «Nearest stop of the open fills» is one reading of «the stack's stop»; the farthest one is not run. Nothing here is registered; no critic has read it (my reading).

## What worked and what to try next (a direction, not a closure)

- **Works:** a stop that fires only when the wick has gone through the whole ladder is cheap: it stops 2.9 – 3.3 % of the fills, keeps 82 – 89 % of the money and lowers the worst coin's marked drawdown at 7 of 8 base-phases. It protects against the one case the ladder is not built for (a move through all ten rungs that does not come back).
- **Does not work as a tail cut:** the largest losses of the base are stacks that fill many rungs and sit under the average (PTB, LYN, QUSDT, UAI), not stacks beyond the last rung; and the stop turns the coins whose money is the deep wick (AGT) into the largest single losses (worst trade -16 % to -28 % of the coin's capital). A larger margin makes it worse (`stk-rgk1`: 2 of 8 below the base).
- **Next, in order of what the data point at:** (1) a stop from a SHALLOWER rung (beyond the j-th rung, j = 4 or 6 of 10) or on the number of rungs filled, which is where the losers sit; (2) the stack rule «the farthest stop of the open fills» and k = 0 / 0.1; (3) the 4 % stop as a stop on the stack's depth: it lowers the episode count (13.5 against 16.2) and cuts PTB, LYN, UAI, at the price of AGT; the fills it stops (14.5 %) are the ones to read, not its distance.

## Method (what ran)

- **Fills: stored, not regenerated.** The engine was not re-run. The input is the `ctrl-live` rows of the P5b run files (`../p5b-six-exits-phases/runs/run-r{2,3}-ph{0,250,500,750}.npz`); they are bit-identical to the `ctrl-live` and `stk-stopcap2` rows of `../p4-p5-gate-cross/runs/` (checked: 8 of 8 files equal). The base is R0's gate cell (`r3`, share >= 0.33 on the fill) and W10s10 (`r2`, W10 / p15 floor / share >= 0.33 on 10 / 60 s) at the grid phases +0 / +250 / +500 / +750 ms, month 14.10-13.11.2026 by UTC entry date.
- **Walker.** `wick_r5_kernel.stack_walk` (the one of P5 / P5b, one extra optional argument `rg` and two parameters `rgk`, `rgx`; every other parameter, the fees maker 0.014 % / taker 0.035 % and the 4 ms order delay unchanged; a rung stop is a taker order 4 ms after the trigger that closes the whole stack, `how` 19). One order per price, no re-entry, the ladder is not switched off after a stop (as in P5b). Per stored window the tape slice, the tick and the 1-s centre grid are rebuilt as `wick_p5.coin_job` builds them; the walker's candidate rows are rebuilt from the stored columns, the target = the centre rounded to the tick (the engine's `f = 1`).
- **The rung.** The ladder is the burst's V family: the rung j sits j x V beyond the running extreme, j = 0.5 1 1.5 2 3 4 6 8 12 16 (`wick_burst.MULT['V']`). Per fill, from its own stored rung data (level, unit, rung index; known at the decision second): base = level + sd x j_r x unit; the deepest rung = base - sd x 16 x unit, rounded outward to the tick; D = the deepest rung's distance from the centre of the decision second (`centre`, also stored). No look-ahead: only the rung data of the fill's own decision second, and a stop is armed per fill only once its exit order has arrived (4 ms after the fill).
- **Cells.** `stk-rgk0.25 / 0.5 / 1`: the stop at k x D beyond the deepest rung. `stk-rgx0.5 / 1`: the stop 0.5 / 1 % of the deepest rung's price beyond it. Stack rule: the first print at or beyond the stop level of ANY open fill of the stack (the nearest stop) is the trigger; the whole stack closes. References on the same fills: `ctrl-live` (no exit), `stk-stopcap2` (P5's stack stop, 2 % of the coin's capital), `stk-stoppx4` (the stop 4 % beyond the stack's average price, the owner's «4% зачем стоп тестировал»).
- **Tables.** `wick_p5d_agg.py` calls `wick_p5b_agg.one()` unchanged (the §1.2 tail rule, the money-matched null at 1 000 draws seed 7, largest drawdown realised and at the 1-s marks as % of the coin's one capital, ten worst episodes, episodes < -2 % ex-UAI, money in % of the same base with no exit and of the same-phase reference), adds the share of fills stopped, the dominance over the two stop references, the stop geometry and a blind check of the ladder model.

## Files

`tables.md` (all tables), `compact-base-cell.csv`, `summary-phase-base-cell.csv` (64 rows = 8 cells x 8 base-phases, every column filled), `means-8-base-phases.csv`, `per-coin-phase-base-cell.csv.gz` (3 424 rows), `per-coin-tables.md`, `tail-coins.md`, `geometry.csv`, `ladder-check.csv`, `stop-check.csv`, `reconcile-ctrl-live.csv`, `reconcile-stored-rows.csv`, `runs/run-r{2,3}-ph*.npz` (the walked fills of the 8 cells, the stop geometry `G`, the marked drawdowns `M`, the reconcile counts), `logs/` (the run logs, `wall.txt`, `queue-wall.txt`, `agg.log`). Nothing is «не посчитано» in the tables: no empty value in the 64 summary rows and the 3 424 per-coin rows.

## Wall and deviations

- **Wall (измерено).** 8 runs as systemd units, three at a time (srv shared with the P5c and P9 runs, load 15 – 20 on 8 vCPU while they ran): 1 481 s (24.7 min) for all 8, 344 – 618 s per run; the aggregator 143 s (3 workers). P5b ran 8 units at once at 1 540 – 1 615 s each for 89 cells. Lever used: the stored fills (no engine pass) and 8 cells instead of 89. The brief's «3 часа» has no referent in my brief; the only wall measured here is the one above.
- Deviations from the brief: (1) the stored input is P5b's run files (the same `ctrl-live` and `stk-stopcap2` rows as P4/P5, checked 8 of 8) because they also hold the `stk-stoppx4` rows needed for the reconcile; (2) the 1-s marks are rebuilt from the tape for every cell (the run files store only the per-coin drawdowns) and equal the stored ones for the three reference cells; (3) two reference cells were added to the five rung cells (7 walked cells + `ctrl-live`, within the 12); (4) the walker `stack_walk` got an optional last argument `rg` and two parameters (`rgk`, `rgx`, NPAR 16 to 18): every other cell is untouched (reproduced exactly).
