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

# Results

Chain: `tools/p42/tk1125/neighbours/{chain,compare}.sh`. Engine `alpha-wickentry` of the stored pass (md5 389d999c), crossed list by its `alpha-look` (86395f9e), stop news / books / walk by `b48be59a`, reader = this branch (`assembly --brake --brake-cell`, 65a5fed0). The reader over the stored version 4 gives the page's rows: 10.12 / 1.957 / 4 607.77 and 7.11 / 1.978 / 4 365.95 (February - July), 9.47 / 2.123 / 1 476.59 and 7.14 / 2.152 / 1 372.12 (October - December). The stored engine binary has no `--crossed-first-pass`; a first pass runs without a list.

## Item 1: passes. February alone equals the stored run

| February, four grids together | stored | February alone | equal |
|---|---|---|---|
| version 4, engine lots (7101) | 1 291 | 1 291 | 1 291 |
| version 4, orders | 3 556 | 3 556 | 3 556 |
| version 4, walked exits | 1 291 | 1 291 | 1 291 |
| live cell 1504: lots / orders / walk | 1 199 / 3 556 / 1 199 | the same | all |
| version 4, lots of the reader: time, side, size, entry, exit | 387 | 387 | 387 |
| the same with the money | 387 | 387 | 385 |

- The two rows that differ are one lot without a book (AZTECUSDT, 11 February, grids 500 and 750): -2.31 $ stored, -3.76 $ alone. That is the charge pool of the range, the allowed difference.
- The last half hour of 28 February holds no lot and no order difference: the exception at `driver.rs:1507` is not exercised here. 1 February: the engine's lots are equal (46 a grid); version 4 holds none of that day in either run.
- Crossed list of February alone: 9 sends after the first pass, 2 new after the second, so a third pass ran (as on February - July).
- Wall 122 s for the whole chain. Not tested: `ctx-db` and the coin-day list, built once for February - July.
