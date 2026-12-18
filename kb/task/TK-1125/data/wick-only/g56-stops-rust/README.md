# TK-1125 gap rows 5 / 6: stop cells on the Rust walker (executor, 18.12.2026) — cell list written BEFORE the run

Owner words (brief): «я писал всё в раст» · «нельзя просто взять и написать нужно соблюдать конвенцию скорости» · «4% зачем стоп тестировал».
Code: `src/wickwalk/` (`alpha-wick walk`, `alpha-wick tables`), branch `t3/tk1125-stop-cells-rust`; glue `tools/p42/tk1125/wick_g56_cells.py` (writes the cells file, computes nothing). Rule В-339 (computing code Rust), speed convention В-324 (throughput).
Inputs: the walker's stored fills and caches of the two bases at four phases (`/data/tk1125/wickwalk/in/fills-{r3,r2}-ph{0,250,500,750}.tsv`: `r3` = R0's gate cell, `r2` = W10s10; month 14.10 – 13.11.2026), the 1-s marks of the walker's `mtm`.
Thesis (brief): a stop that switches the ladder off, a resting stop, or a stop tighter than 0.25 of the deepest rung distance cuts the largest drawdown of the two bases at 4 of 4 phases while keeping >= 50 % of the no-exit money — or it does not, and the table shows by how much.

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
