# TK-1125: the validation runs of version 4 (H-638, H-636) - items and rules, written before any number

Owner words: «пока собираешь параллельно спеку провалидируй» · «надо доебаться» · «ну давай сдеаем задержку 3 мс, что в целом тоже более менее реально» · «меня интересует всегда просадка и риск ревард».

**Thesis.** Version 4 pays because it sells into the end of a 5 % one-second stick on a fine-step coin. If that is the reason, it pays the same way when the chain knows only its own days, and near values of the stop, the exit and the window pay too.

**The ruler (best variant):** version 4, a third at +2.5 %, brake, 4 ms: fall 7.1 % / risk-reward 1.98 / 4 366 $ on February - July | 7.1 % / 2.15 / 1 372 $ on 1 October - 18 December; without the brake 10.1 / 1.96 / 4 608 | 9.5 / 2.12 / 1 477 (500 $ fixed, four grids / 4).

Days: February - July and 1 October - 18 December 2026 only; `LYNUSDT` out as before. Nothing is chosen here: a neighbour that reads better is written down and not taken. No other timer, bar, coin, year or site change. Order of the runs: 1, 3, 2.

## Item 1. The chain on February alone

2026-02-01 … 2026-02-28, four grids, 4 ms: first engine pass, crossed list, second pass, walk, charge pool, as if later days did not exist. Cells and steps are those of `tools/p42/tk1125/post-only/{srv,final}.sh`.

**Rule.** Against the stored version 4 (`/tmp/tk1125-po/fj/new4`), lot by lot (grid, coin, side, send): every lot equal in time, side, size, entry and exit. Only the money of an exit without a book may differ (no book, no answer, frozen book: it is charged from the pool of the range). Any other difference: stop, find the cause, report at once - then the chain knows later days. Looked at by name, not excused in advance: the last half hour of the range (`src/wickentry/retune/driver.rs:1507`) and the first day.

**Not tested by it:** `ctx-db` and the coin-day list of the range were built once for February - July and are read as they are.

## Item 3. The road of 2 and 3 ms as real cells

Version 4, both ranges, the repaired post-only rule, entry and exits at the same delay; exits without a book charged from the 4 ms live cell of the same rule (as the stored 8 ms cell was).

**Gate:** the $ (all sides, with and without the brake) are monotone: 2 ms >= 3 ms >= the stored 4 ms row, in both ranges. If not, the cause is said. Months are printed.

## Item 2. Three tops on February - July, version 4, 4 ms, one engine pass

| lever | base | neighbours |
|---|---|---|
| the stop's share of the blow (`rs`) | 0.25 | 0.15, 0.35 |
| the exit MACD (`mf`/`ms`/`mg`) | 12 / 104 / 42 | 8 / 70 / 28, 18 / 156 / 63 |
| the blow's window (`bw`) | 1 s | 300 ms, 3 s |

Six cells and the base in the same pass. **Gate:** the base of this pass equals the stored rows.

**Rule.** The base is "the top" of a lever when, with the brake, its $ (all sides) are more than 15 % above both neighbours' (base > 1.15 x each). If the base is the top in the stop, the exit AND the window, the $ of version 4 are to be read as the neighbours' mean (the mean $ of the six neighbour cells), not the top. Otherwise the fear of a fit goes. Each neighbour is printed with and without the brake, per lever.

## Table of every row

Fall % / risk-reward / $ / trades / won % / worst $; long, short, all; with and without the brake. "Worst $" is the worst single lot; "trades" and $ are the mean of the four grids.
