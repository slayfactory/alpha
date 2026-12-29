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
- Wall 13 min, 11:12 - 11:25 UTC (engine passes 550 s, the three crossed lists 87 s, news to read 122 s). Not tested: `ctx-db` and the coin-day list, built once for February - July.

## Item 3: passes. The $ are monotone in the delay

Real cells of 2 and 3 ms (repaired post-only rule, entry and exits at the same delay), both ranges. **$ rise at each ms taken off, in both ranges, with and without the brake:**

| $, brake | 2 ms | 3 ms | 4 ms (stored) |
|---|---|---|---|
| February - July | 5 639 | 4 944 | 4 366 |
| 1 October - 18 December | 2 092 | 1 685 | 1 372 |

- The ms from 4 to 3 is worth 578 | 313 $, the ms from 3 to 2 is worth 695 | 407 $ (February - July | October - December).
- **New lots filled in the first ms after the arrival are 51 | 45 % of the gain from 4 to 3 ms and 58 | 85 % of the gain from 3 to 2** (critic). With half of all first-ms fills missed: 2 ms 4 848 | 1 479 $, 3 ms 4 255 | 1 263, 4 ms 3 882 | 1 046. The launch plan stays on the as-in-life row (about 4 000 | 1 170 $ as run; October - December is planned at about 1 070, item 4); 3 ms is the goal, 2 ms carries no plan.
- The fall is not monotone: February - July with the brake 6.5 % at 2 ms, 6.0 % at 3 ms, 7.1 % at 4 ms. At 4 ms it is one coin's evening on each range (critic, 29.12); at 2 and 3 ms it falls on other days and several coins. So it does not rank the delays.
- Gate of each pass: cell 1504 equals the stored run on all four grids, both ranges. Crossed list: October 71 sends and 4 new in the second pass; February - July 86 and 10, so a third pass ran (8 new after it).

Each cell: fall % / risk-reward / $ / trades / won % / worst $ (one lot); trades and $ = mean of the four grids.

### February - July

| row | all: fall % / RR / $ / trades / won % / worst $ | long | short |
|---|---|---|---|
| 2 ms, no brake | 8.7 / 2.13 / 5776 / 1586 / 66.0 / -19.5 | 9.9 / 2.12 / 3861 / 969 / 66.8 / -19.5 | 6.6 / 2.11 / 1915 / 616 / 64.7 / -16.8 |
| 2 ms, brake | 6.5 / 2.16 / 5639 / 1586 / 66.0 / -19.5 | 7.0 / 2.15 / 3757 / 969 / 66.8 / -19.5 | 6.1 / 2.17 / 1882 / 616 / 64.7 / -16.8 |
| 3 ms, no brake | 7.9 / 1.99 / 5106 / 1526 / 64.2 / -20.0 | 8.5 / 2.02 / 3398 / 929 / 64.7 / -20.0 | 7.5 / 1.93 / 1708 / 597 / 63.3 / -16.8 |
| 3 ms, brake | 6.0 / 2.01 / 4944 / 1526 / 64.2 / -20.0 | 6.3 / 2.02 / 3280 / 929 / 64.7 / -20.0 | 5.7 / 1.97 / 1664 / 597 / 63.3 / -12.5 |
| 4 ms stored, no brake | 10.1 / 1.96 / 4608 / 1484 / 62.3 / -20.6 | 9.9 / 1.95 / 3059 / 900 / 63.2 / -20.6 | 8.3 / 1.96 / 1549 / 583 / 60.7 / -12.5 |
| 4 ms stored, brake | 7.1 / 1.98 / 4366 / 1484 / 62.3 / -20.6 | 7.0 / 1.97 / 2898 / 900 / 63.2 / -20.6 | 6.6 / 1.98 / 1468 / 583 / 60.7 / -12.5 |

### 1 October - 18 December

| row | all: fall % / RR / $ / trades / won % / worst $ | long | short |
|---|---|---|---|
| 2 ms, no brake | 4.5 / 2.46 / 2120 / 537 / 63.2 / -10.3 | 3.6 / 2.39 / 1138 / 262 / 64.6 / -8.9 | 5.1 / 2.52 / 982 / 275 / 61.8 / -10.3 |
| 2 ms, brake | 4.8 / 2.45 / 2092 / 538 / 63.1 / -10.3 | 4.8 / 2.37 / 1119 / 262 / 64.6 / -8.9 | 5.1 / 2.51 / 974 / 276 / 61.8 / -10.3 |
| 3 ms, no brake | 5.3 / 2.33 / 1720 / 496 / 59.7 / -15.7 | 4.6 / 2.31 / 971 / 241 / 62.3 / -15.7 | 6.2 / 2.32 / 748 / 255 / 57.3 / -10.3 |
| 3 ms, brake | 5.0 / 2.32 / 1685 / 497 / 59.6 / -15.7 | 4.2 / 2.31 / 958 / 242 / 62.0 / -15.7 | 6.2 / 2.29 / 728 / 255 / 57.3 / -10.3 |
| 4 ms stored, no brake | 9.5 / 2.12 / 1477 / 474 / 58.5 / -16.7 | 7.3 / 2.14 / 857 / 230 / 60.9 / -16.7 | 5.2 / 2.07 / 619 / 244 / 56.1 / -10.3 |
| 4 ms stored, brake | 7.1 / 2.15 / 1372 / 475 / 58.3 / -15.7 | 6.3 / 2.19 / 808 / 231 / 60.7 / -15.7 | 5.2 / 2.08 / 564 / 244 / 56.1 / -10.3 |

### By month, 2 and 3 ms

Months are the reader's (GMT+4): the one lot of month 8 was sent on 31 July in the evening, UTC.

| row | month | all: fall % / RR / $ / trades / won % / worst $ | long | short |
|---|---|---|---|---|
| 2 ms, no brake | 2 | 5.3 / 2.05 / 450 / 113 / 66.3 / -11.6 | 2.0 / 1.97 / 262 / 60 / 70.0 / -9.8 | 4.5 / 2.13 / 188 / 53 / 62.1 / -11.6 |
| 2 ms, no brake | 3 | 5.7 / 2.41 / 756 / 182 / 67.3 / -5.0 | 2.8 / 2.66 / 527 / 108 / 70.8 / -5.0 | 5.7 / 2.08 / 229 / 74 / 62.2 / -5.0 |
| 2 ms, no brake | 4 | 5.6 / 2.09 / 1683 / 488 / 65.5 / -19.5 | 4.4 / 2.09 / 1056 / 300 / 65.1 / -19.5 | 4.9 / 2.09 / 627 / 188 / 66.2 / -16.8 |
| 2 ms, no brake | 5 | 3.0 / 2.23 / 937 / 195 / 74.4 / -10.2 | 2.8 / 2.23 / 707 / 132 / 76.0 / -10.2 | 1.7 / 2.13 / 231 / 64 / 71.0 / -5.6 |
| 2 ms, no brake | 6 | 5.5 / 2.09 / 1219 / 372 / 65.3 / -14.3 | 5.5 / 2.02 / 798 / 217 / 66.3 / -14.3 | 3.5 / 2.17 / 420 / 156 / 63.9 / -11.5 |
| 2 ms, no brake | 7 | 8.7 / 2.05 / 720 / 234 / 59.9 / -16.1 | 9.9 / 2.06 / 512 / 153 / 58.9 / -16.1 | 6.6 / 2.06 / 208 / 81 / 61.7 / -5.4 |
| 2 ms, no brake | 8 | 0.0 / -inf / 12 / 1 / 100.0 / 0.0 |  | 0.0 / -inf / 12 / 1 / 100.0 / 0.0 |
| 2 ms, brake | 2 | 4.8 / 2.03 / 436 / 113 / 66.3 / -11.6 | 2.0 / 1.92 / 254 / 60 / 70.0 / -9.8 | 4.0 / 2.13 / 182 / 53 / 62.1 / -11.6 |
| 2 ms, brake | 3 | 4.9 / 2.42 / 743 / 182 / 67.3 / -5.0 | 2.8 / 2.65 / 522 / 108 / 70.8 / -5.0 | 4.9 / 2.10 / 221 / 74 / 62.2 / -5.0 |
| 2 ms, brake | 4 | 5.6 / 2.06 / 1642 / 488 / 65.5 / -19.5 | 4.4 / 2.04 / 1023 / 300 / 65.1 / -19.5 | 4.9 / 2.09 / 620 / 188 / 66.2 / -16.8 |
| 2 ms, brake | 5 | 3.0 / 2.23 / 937 / 195 / 74.4 / -10.2 | 2.8 / 2.23 / 707 / 132 / 76.0 / -10.2 | 1.7 / 2.13 / 231 / 64 / 71.0 / -5.6 |
| 2 ms, brake | 6 | 5.1 / 2.15 / 1204 / 372 / 65.3 / -14.3 | 5.0 / 2.08 / 789 / 217 / 66.3 / -14.3 | 2.9 / 2.25 / 415 / 156 / 63.9 / -7.2 |
| 2 ms, brake | 7 | 6.5 / 2.15 / 664 / 234 / 59.9 / -16.1 | 7.0 / 2.11 / 462 / 153 / 58.9 / -16.1 | 5.5 / 2.33 / 201 / 81 / 61.7 / -5.4 |
| 2 ms, brake | 8 | 0.0 / -inf / 12 / 1 / 100.0 / 0.0 |  | 0.0 / -inf / 12 / 1 / 100.0 / 0.0 |
| 3 ms, no brake | 2 | 5.5 / 1.70 / 340 / 101 / 64.3 / -12.5 | 2.0 / 1.74 / 207 / 53 / 67.9 / -9.8 | 4.9 / 1.67 / 134 / 48 / 60.2 / -12.5 |
| 3 ms, no brake | 3 | 4.5 / 2.19 / 593 / 165 / 63.8 / -6.2 | 3.3 / 2.35 / 404 / 95 / 66.6 / -6.2 | 4.4 / 1.96 / 189 / 70 / 60.0 / -5.0 |
| 3 ms, no brake | 4 | 6.7 / 1.95 / 1435 / 469 / 62.4 / -20.0 | 5.7 / 2.00 / 883 / 288 / 61.2 / -20.0 | 5.2 / 1.89 / 552 / 181 / 64.4 / -16.8 |
| 3 ms, no brake | 5 | 3.5 / 1.86 / 876 / 191 / 74.6 / -17.3 | 3.5 / 1.82 / 660 / 128 / 77.0 / -17.3 | 2.0 / 1.85 / 216 / 63 / 69.7 / -7.6 |
| 3 ms, no brake | 6 | 4.6 / 2.09 / 1171 / 372 / 63.6 / -14.3 | 5.5 / 2.05 / 752 / 217 / 64.0 / -14.3 | 3.8 / 2.15 / 419 / 155 / 63.0 / -11.5 |
| 3 ms, no brake | 7 | 7.7 / 1.98 / 678 / 228 / 59.9 / -13.8 | 8.5 / 2.02 / 492 / 148 / 59.6 / -13.8 | 7.5 / 1.89 / 186 / 80 / 60.6 / -5.4 |
| 3 ms, no brake | 8 | 0.0 / -inf / 12 / 1 / 100.0 / 0.0 |  | 0.0 / -inf / 12 / 1 / 100.0 / 0.0 |
| 3 ms, brake | 2 | 4.9 / 1.71 / 326 / 101 / 64.3 / -12.5 | 2.0 / 1.73 / 198 / 53 / 67.9 / -9.8 | 4.2 / 1.69 / 128 / 48 / 60.2 / -12.5 |
| 3 ms, brake | 3 | 4.4 / 2.12 / 566 / 165 / 63.8 / -6.2 | 3.3 / 2.30 / 394 / 95 / 66.6 / -6.2 | 4.4 / 1.85 / 173 / 70 / 60.0 / -5.0 |
| 3 ms, brake | 4 | 5.6 / 1.94 / 1392 / 469 / 62.4 / -20.0 | 5.2 / 1.96 / 848 / 288 / 61.2 / -20.0 | 4.3 / 1.92 / 545 / 181 / 64.4 / -10.6 |
| 3 ms, brake | 5 | 3.5 / 1.86 / 876 / 191 / 74.6 / -17.3 | 3.5 / 1.82 / 660 / 128 / 77.0 / -17.3 | 2.0 / 1.85 / 216 / 63 / 69.7 / -7.6 |
| 3 ms, brake | 6 | 4.5 / 2.15 / 1143 / 372 / 63.6 / -14.3 | 5.2 / 2.10 / 736 / 217 / 64.0 / -14.3 | 3.7 / 2.21 / 408 / 155 / 63.0 / -7.2 |
| 3 ms, brake | 7 | 5.9 / 2.08 / 628 / 228 / 59.9 / -12.2 | 6.3 / 2.05 / 445 / 148 / 59.6 / -12.2 | 5.7 / 2.16 / 183 / 80 / 60.6 / -5.4 |
| 3 ms, brake | 8 | 0.0 / -inf / 12 / 1 / 100.0 / 0.0 |  | 0.0 / -inf / 12 / 1 / 100.0 / 0.0 |

| row | month | all: fall % / RR / $ / trades / won % / worst $ | long | short |
|---|---|---|---|---|
| 2 ms, no brake | 10 | 4.5 / 2.46 / 1074 / 268 / 61.6 / -10.3 | 3.3 / 2.42 / 640 / 138 / 64.6 / -7.7 | 5.1 / 2.46 / 434 / 130 / 58.5 / -10.3 |
| 2 ms, no brake | 11 | 2.9 / 2.96 / 542 / 113 / 67.0 / -8.9 | 2.2 / 2.72 / 271 / 57 / 69.7 / -8.9 | 3.0 / 3.23 / 271 / 56 / 64.3 / -4.9 |
| 2 ms, no brake | 12 | 3.3 / 2.18 / 504 / 156 / 63.0 / -6.0 | 3.6 / 2.18 / 227 / 66 / 60.1 / -6.0 | 2.8 / 2.25 / 277 / 89 / 65.2 / -5.0 |
| 2 ms, brake | 10 | 4.8 / 2.43 / 1047 / 270 / 61.5 / -10.3 | 4.8 / 2.38 / 621 / 138 / 64.6 / -7.7 | 5.1 / 2.44 / 426 / 132 / 58.4 / -10.3 |
| 2 ms, brake | 11 | 2.9 / 2.96 / 542 / 113 / 67.0 / -8.9 | 2.2 / 2.72 / 271 / 57 / 69.7 / -8.9 | 3.0 / 3.23 / 271 / 56 / 64.3 / -4.9 |
| 2 ms, brake | 12 | 3.3 / 2.18 / 504 / 156 / 63.0 / -6.0 | 3.6 / 2.18 / 227 / 66 / 60.1 / -6.0 | 2.8 / 2.25 / 277 / 89 / 65.2 / -5.0 |
| 3 ms, no brake | 10 | 4.7 / 2.57 / 936 / 247 / 58.7 / -10.3 | 3.8 / 2.61 / 584 / 126 / 62.8 / -9.1 | 6.2 / 2.46 / 352 / 121 / 54.5 / -10.3 |
| 3 ms, no brake | 11 | 3.0 / 2.71 / 460 / 106 / 64.9 / -5.0 | 2.0 / 2.57 / 229 / 52 / 68.8 / -5.0 | 2.8 / 2.88 / 232 / 54 / 61.1 / -4.9 |
| 3 ms, no brake | 12 | 5.3 / 1.76 / 323 / 142 / 57.5 / -15.7 | 4.6 / 1.80 / 158 / 62 / 56.0 / -15.7 | 3.2 / 1.75 / 165 / 80 / 58.8 / -6.2 |
| 3 ms, brake | 10 | 4.7 / 2.56 / 917 / 248 / 58.5 / -10.3 | 3.8 / 2.60 / 576 / 127 / 62.3 / -9.1 | 6.2 / 2.43 / 341 / 121 / 54.5 / -10.3 |
| 3 ms, brake | 11 | 3.0 / 2.71 / 460 / 106 / 64.9 / -5.0 | 2.0 / 2.57 / 229 / 52 / 68.8 / -5.0 | 2.8 / 2.88 / 232 / 54 / 61.1 / -4.9 |
| 3 ms, brake | 12 | 5.0 / 1.73 / 308 / 142 / 57.5 / -15.7 | 4.2 / 1.78 / 153 / 62 / 56.0 / -15.7 | 3.2 / 1.71 / 155 / 80 / 58.8 / -6.2 |

Rows as the reader wrote them: `neighbours/rows-*.tsv`, `neighbours/months-*.tsv`.

## Item 2: on February - July the base is the top of no lever; these $ stand, October - December's carry the choice

February - July, version 4, 4 ms. $ (all sides):

| lever | lower neighbour | base | upper neighbour | base > 1.15 x both |
|---|---|---|---|---|
| stop 0.15 / 0.25 / 0.35, brake | 5 222 | 4 366 | 3 510 | no |
| exit 8/70/28, 12/104/42, 18/156/63, brake | 4 350 | 4 366 | 4 477 | no |
| window 300 ms / 1 s / 3 s, brake | 4 320 | 4 366 | 4 572 | no |
| the same three, no brake | 5 635 / 4 579 / 4 470 | 4 608 | 3 688 / 4 744 / 4 878 | no / no / no |

The mean of the six neighbours with the brake is 4 409 $ against the base's 4 366 $: +1.0 % [-2.7 .. +5.2] (critic, paired redraws). **The $ of February - July are read as they are.** By the rule as written the fear of a fit goes, but the rule was blind: it sees only a top of about 20 % and more on every lever, and it does not fire on October - December either, where the three numbers were picked (+20 / +13 / +7 % over the better neighbour, version 1). That range carries the choice: 1 372 $ are read as about 1 190 (model: the six neighbours' mean there is 0.864 of the base); counted since on version 4 itself: 1 264 $, 0.921 (item 4). H-638: «описательно».

**Read better, written down, not taken:**
- **Stop 0.15:** risk-reward 2.39 against 1.98, $ 5 222 against 4 366, fall 7.7 against 7.1; the worst lot is -40 $ against -21 $. Its share also sets the lot's size (mean lot 384 / 283 / 212 $ at 0.15 / 0.25 / 0.35), so these $ are not on equal money in a lot. **The gain is the lot, not the exit** (critic): size +1 759 $, exit -544 [-826 .. -278], together -166. At the base's lot size 5.8 / 2.40 / 3 965; the base's exits at 0.15's lot size 9.0 / 2.03 / 5 859. 38 % of its lots stand at the full 500 $. The -40 $ is one lot without a book (AZTECUSDT, 11 February, two grids). It is the one lever with a slope: risk-reward 2.39 / 1.98 / 1.47, $ per 100 $ of lot 0.97 / 1.08 / 1.15.
- **Window 300 ms:** fall 5.2 against 7.1, risk-reward 2.02, $ 4 320. 1.4 of the 1.9 points are TACUSDT of 7 - 12 July (without it 5.7 against 5.2); redrawn -0.8 [-3.3 .. +2.2]. The lots it drops earn the average lot's $ (critic). Window 3 s: $ 4 572, fall 7.6, risk-reward 1.86.
- **Exit:** flat - $ 4 350 / 4 366 / 4 477, risk-reward 1.91 / 1.98 / 2.05.

| row | all: fall % / RR / $ / trades / won % / worst $ | long | short |
|---|---|---|---|
| base (stop 0.25, MACD 12/104/42, window 1 s), no brake | 10.1 / 1.96 / 4608 / 1484 / 62.3 / -20.6 | 9.9 / 1.95 / 3059 / 900 / 63.2 / -20.6 | 8.3 / 1.96 / 1549 / 583 / 60.7 / -12.5 |
| base (stop 0.25, MACD 12/104/42, window 1 s), brake | 7.1 / 1.98 / 4366 / 1484 / 62.3 / -20.6 | 7.0 / 1.97 / 2898 / 900 / 63.2 / -20.6 | 6.6 / 1.98 / 1468 / 583 / 60.7 / -12.5 |
| stop 0.15, no brake | 10.1 / 2.41 / 5635 / 1481 / 58.9 / -40.2 | 8.9 / 2.40 / 4095 / 898 / 61.8 / -40.2 | 6.2 / 2.32 / 1540 / 582 / 54.5 / -25.3 |
| stop 0.15, brake | 7.7 / 2.39 / 5222 / 1481 / 58.9 / -40.2 | 7.4 / 2.37 / 3805 / 898 / 61.8 / -40.2 | 5.9 / 2.31 / 1416 / 582 / 54.5 / -25.3 |
| stop 0.35, no brake | 7.2 / 1.47 / 3688 / 1500 / 67.4 / -16.2 | 7.1 / 1.45 / 2406 / 913 / 68.5 / -16.2 | 7.8 / 1.48 / 1282 / 586 / 65.8 / -10.4 |
| stop 0.35, brake | 6.2 / 1.47 / 3510 / 1500 / 67.4 / -16.2 | 6.0 / 1.46 / 2302 / 913 / 68.5 / -16.2 | 5.4 / 1.48 / 1209 / 586 / 65.8 / -10.4 |
| MACD 8/70/28, no brake | 9.8 / 1.90 / 4579 / 1486 / 63.6 / -20.6 | 9.2 / 1.90 / 3111 / 902 / 64.8 / -20.6 | 9.0 / 1.85 / 1468 / 584 / 61.7 / -12.5 |
| MACD 8/70/28, brake | 7.0 / 1.91 / 4350 / 1486 / 63.6 / -20.6 | 6.7 / 1.91 / 2938 / 902 / 64.8 / -20.6 | 8.1 / 1.87 / 1412 / 584 / 61.7 / -12.5 |
| MACD 18/156/63, no brake | 10.1 / 2.04 / 4744 / 1482 / 61.2 / -20.6 | 10.1 / 1.96 / 3054 / 899 / 62.4 / -20.6 | 8.1 / 2.15 / 1690 / 582 / 59.3 / -12.7 |
| MACD 18/156/63, brake | 7.1 / 2.05 / 4477 / 1482 / 61.2 / -20.6 | 7.1 / 1.97 / 2880 / 899 / 62.4 / -20.6 | 6.2 / 2.17 / 1598 / 582 / 59.3 / -12.7 |
| window 300 ms, no brake | 6.2 / 2.03 / 4470 / 1350 / 63.5 / -20.6 | 5.5 / 2.01 / 2938 / 831 / 63.9 / -20.6 | 5.3 / 2.04 / 1533 / 520 / 62.8 / -18.9 |
| window 300 ms, brake | 5.2 / 2.02 / 4320 / 1351 / 63.5 / -20.6 | 5.5 / 2.00 / 2836 / 832 / 63.9 / -20.6 | 5.5 / 2.04 / 1484 / 520 / 62.8 / -18.9 |
| window 3 s, no brake | 8.7 / 1.85 / 4878 / 1682 / 62.0 / -22.0 | 6.4 / 1.84 / 3320 / 1035 / 62.9 / -22.0 | 6.8 / 1.84 / 1558 / 647 / 60.4 / -18.9 |
| window 3 s, brake | 7.6 / 1.86 / 4572 / 1684 / 62.0 / -22.0 | 5.9 / 1.83 / 3095 / 1036 / 63.0 / -22.0 | 6.0 / 1.89 / 1477 / 648 / 60.3 / -18.9 |

**Gate of the base:** its 6 046 lot rows (four grids) equal the stored version 4 in time, side, size, entry and exit; the money differs on 72 of them, so the rows read 4 607.87 / 4 366.06 $ against the stored 4 607.77 / 4 365.95 $ (fall, risk-reward, trades, won and worst equal). The cause is the book store, shown by a run: the same cell of this pass walked on a copy of the stored store gives walk rows byte-equal to the stored ones (14 031 rows, md5 `e18faf683816`; on the pass's store `c7cf6a0a95ee`). `book warm` rebuilds an hour when more cells ask moments in it, and merges the windows (AGTUSDT, 22 March, 12 h: two windows in the stored store, one in the pass's), so a book can be built from a slightly earlier start. Cell 1504 equals the stored run on all four grids.

Said, not repaired:
- One stopped lot of the stop-0.15 cell (DENTUSDT, April) has no crossing print: its recorded stop is 3e-11 beyond a price tick. The gap writer names it and writes a gap of 0 (`--no-crossing-ok`); only its later-sale columns count from its exit. It is not a lot of version 4: no row holds it.
- Crossed list: 58 sends, 6 new in the second pass, a third pass, 6 new after it. The chain stops at three passes.

## Wall, the engine's idle share, the lots

- From the first engine pass (29.12 11:09 UTC) to the last read (18:05): 6 h 56 min. Engine passes ran 7 197 s of it (February 550, October 798, February - July at 2 and 3 ms 3 196, the tops 2 653): **the engine was idle 71 % of the time.** The rest: crossed-book passes 9 270 s, book warm 3 233, reads 2 592, walks 2 051, news 162 (some beside the engine), waits for RAM and restarts. Item 2 alone: 14:28 - 18:05.
- Lots, walks, read rows, lists and logs of the three chains: `box:offload-srv-2026-12-28/tk1125-neighbours-lots.tar.zst` (219 files, 44 324 954 bytes, md5 `93ff999fb229725fbc6eeccb086fc5ba`, read back equal). The scratch books and dumps of `/dev/shm/tk1125-tops` are deleted.
- The reader of items 1 and 3 was `65a5fed0`, of item 2 `8b151969` (it only adds the name of a lot without a crossing print).

## Item 4: the same neighbours on 1 October - 18 December (rule written before any number)

Why: the three numbers were picked on this range (version 1); version 4's own neighbours were never run on it.

The same six cells (stop 0.15, 0.35; exit 8/70/28, 18/156/63; window 300 ms, 3 s) and the base, version 4, four grids, 4 ms, 1 October - 18 December 2026. No other cell, delay or day.

**Gate:** the base's lots equal the stored version 4.

**Reading: the $ to plan with for this range = the smaller of the base and the mean of the six neighbours, both with the brake.** Nothing is chosen: a neighbour that reads better is written down and not taken.

### Item 4, read: plan this range with 1 264 $ (the neighbours' mean), not 1 372 $

1 October - 18 December, version 4, 4 ms, with the brake. The six neighbours' mean is **1 264 $ against the base's 1 372 $: 0.921** (the critic's model from version 1: 0.864, about 1 190 $). No brake: 1 343 against 1 477, 0.910. By the rule the smaller of the two is the plan: **1 264 $**.

| lever | $, brake: lower / base / upper | base over each | $, no brake | base over each |
|---|---|---|---|---|
| stop 0.15 / 0.25 / 0.35 | 1 358 / 1 372 / 1 175 | +1.0 % / +16.8 % | 1 454 / 1 477 / 1 223 | +1.6 % / +20.8 % |
| exit 8/70/28, 12/104/42, 18/156/63 | 1 264 / 1 372 / 1 320 | +8.5 % / +3.9 % | 1 356 / 1 477 / 1 416 | +8.9 % / +4.3 % |
| window 300 ms / 1 s / 3 s | 1 113 / 1 372 / 1 353 | +23.3 % / +1.4 % | 1 167 / 1 477 / 1 443 | +26.5 % / +2.3 % |

On this range the base reads the most $ of its three on every lever; on February - July, on none. No lever has both neighbours more than 15 % under it. So a choice made here would look (the numbers were picked here, with version 1); it is not a proof of one: the base leads the better neighbour by 1.0, 3.9 and 1.4 %, each inside the noise, and the ratio is 0.921 [0.87 .. 1.00] (verifier, redraws by 3-day blocks).

| stop, share of the blow | 0.15 | 0.25 | 0.35 |
|---|---|---|---|
| fall % / risk-reward / $, brake, October - December | 6.4 / 2.64 / 1 358 | 7.1 / 2.15 / 1 372 | 5.9 / 1.74 / 1 175 |
| mean lot, $: October - December (February - July) | 415 (384) | 295 (283) | 217 (212) |
| $ per 100 $ of lot: October - December (February - July) | 0.72 (0.97) | 1.04 (1.08) | 1.17 (1.15) |
| lots at the full 500 $: October - December (February - July) | 48 % (38 %) | 0 | 0 |

**The stop's slope of February - July holds in part.** $ per 100 $ of lot fall with a nearer stop, steeper than there; risk-reward rises with it (2.64 / 2.15 / 1.74). The $ rise with a nearer stop only from 0.35 to 0.25: at 0.15 the larger lot no longer covers the worse price (1 358 against 1 372). $ per 100 $ of lot = the lots' $ over the lots' size, every lot at full size before the deposit; the same count on the February - July pack gives the critic's 0.97 / 1.08 / 1.15.

**Read better, written down, not taken** (none reads more $): stop 0.15 - risk-reward 2.64 against 2.15, fall 6.4 against 7.1, worst lot -22 against -16; MACD 18/156/63 - risk-reward 2.24; window 300 ms - fall 5.7, $ 1 113; stop 0.35 - fall 5.9, $ 1 175.

| row | all: fall % / RR / $ / trades / won % / worst $ | long | short |
|---|---|---|---|
| base, no brake | 9.5 / 2.12 / 1477 / 474 / 58.5 / -16.7 | 7.3 / 2.14 / 857 / 230 / 60.9 / -16.7 | 5.2 / 2.07 / 619 / 244 / 56.1 / -10.3 |
| base, brake | 7.1 / 2.15 / 1372 / 475 / 58.3 / -15.7 | 6.3 / 2.19 / 808 / 231 / 60.7 / -15.7 | 5.2 / 2.08 / 564 / 244 / 56.1 / -10.3 |
| stop 0.15, no brake | 8.3 / 2.64 / 1454 / 478 / 50.4 / -21.6 | 9.5 / 2.59 / 829 / 235 / 51.6 / -21.6 | 8.3 / 2.67 / 625 / 243 / 49.3 / -12.1 |
| stop 0.15, brake | 6.4 / 2.64 / 1358 / 479 / 50.3 / -21.6 | 7.4 / 2.62 / 778 / 236 / 51.4 / -21.6 | 7.8 / 2.65 / 581 / 243 / 49.3 / -12.1 |
| stop 0.35, no brake | 6.2 / 1.72 / 1223 / 482 / 63.2 / -12.9 | 5.1 / 1.66 / 677 / 238 / 64.9 / -12.9 | 4.0 / 1.77 / 546 / 244 / 61.5 / -6.3 |
| stop 0.35, brake | 5.9 / 1.74 / 1175 / 482 / 63.2 / -12.9 | 4.8 / 1.70 / 660 / 238 / 64.9 / -12.9 | 4.0 / 1.75 / 515 / 244 / 61.5 / -6.3 |
| MACD 8/70/28, no brake | 10.8 / 2.00 / 1356 / 474 / 59.0 / -16.7 | 8.5 / 2.03 / 795 / 230 / 61.7 / -16.7 | 5.2 / 1.95 / 562 / 244 / 56.5 / -10.3 |
| MACD 8/70/28, brake | 7.7 / 2.11 / 1264 / 476 / 58.9 / -10.3 | 6.5 / 2.16 / 754 / 232 / 61.5 / -9.3 | 5.2 / 2.01 / 510 / 244 / 56.5 / -10.3 |
| MACD 18/156/63, no brake | 9.4 / 2.18 / 1416 / 472 / 56.7 / -16.7 | 7.3 / 2.20 / 819 / 228 / 58.7 / -16.7 | 6.2 / 2.12 / 597 / 244 / 54.8 / -10.3 |
| MACD 18/156/63, brake | 7.2 / 2.24 / 1320 / 473 / 56.6 / -15.7 | 6.7 / 2.28 / 772 / 229 / 58.5 / -15.7 | 6.2 / 2.17 / 548 / 244 / 54.8 / -10.3 |
| window 300 ms, no brake | 7.5 / 2.06 / 1167 / 433 / 57.3 / -15.9 | 8.2 / 2.00 / 631 / 213 / 58.2 / -15.9 | 4.9 / 2.12 / 536 / 220 / 56.4 / -7.7 |
| window 300 ms, brake | 5.7 / 2.07 / 1113 / 441 / 56.9 / -15.9 | 8.3 / 2.02 / 593 / 220 / 57.3 / -15.9 | 4.8 / 2.11 / 520 / 221 / 56.6 / -7.7 |
| window 3 s, no brake | 10.7 / 1.95 / 1443 / 554 / 56.0 / -27.7 | 10.7 / 1.83 / 759 / 282 / 56.6 / -27.7 | 4.9 / 2.11 / 684 / 273 / 55.5 / -10.5 |
| window 3 s, brake | 9.7 / 2.06 / 1353 / 564 / 55.7 / -20.2 | 9.7 / 1.93 / 705 / 291 / 56.0 / -20.2 | 4.4 / 2.23 / 647 / 273 / 55.5 / -10.5 |

By month (GMT+4, as the reader writes them):

| row | month | all: fall % / RR / $ / trades / won % / worst $ | long | short |
|---|---|---|---|---|
| base, no brake | 10 | 6.7 / 2.38 / 828 / 241 / 56.9 / -10.3 | 5.8 / 2.53 / 508 / 121 / 59.6 / -9.1 | 5.2 / 2.20 / 320 / 120 / 54.2 / -10.3 |
| base, no brake | 11 | 3.6 / 2.56 / 417 / 100 / 65.8 / -5.0 | 2.0 / 2.34 / 211 / 50 / 69.5 / -5.0 | 2.8 / 2.79 / 206 / 50 / 62.0 / -4.9 |
| base, no brake | 12 | 9.5 / 1.52 / 231 / 132 / 55.8 / -16.7 | 7.3 / 1.58 / 138 / 58 / 56.4 / -16.7 | 3.3 / 1.44 / 93 / 74 / 55.4 / -6.3 |
| base, brake | 10 | 5.7 / 2.39 / 781 / 242 / 56.7 / -10.3 | 6.3 / 2.66 / 494 / 122 / 59.1 / -7.7 | 5.2 / 2.10 / 287 / 120 / 54.2 / -10.3 |
| base, brake | 11 | 3.6 / 2.56 / 417 / 100 / 65.8 / -5.0 | 2.0 / 2.34 / 211 / 50 / 69.5 / -5.0 | 2.8 / 2.79 / 206 / 50 / 62.0 / -4.9 |
| base, brake | 12 | 7.1 / 1.46 / 174 / 132 / 55.8 / -15.7 | 5.5 / 1.45 / 104 / 58 / 56.4 / -15.7 | 3.3 / 1.44 / 70 / 74 / 55.4 / -6.3 |
| stop 0.15, no brake | 10 | 8.3 / 2.79 / 680 / 246 / 46.2 / -21.6 | 9.5 / 2.65 / 433 / 126 / 50.2 / -21.6 | 8.3 / 2.89 / 246 / 119 / 42.0 / -10.2 |
| stop 0.15, no brake | 11 | 3.1 / 3.00 / 489 / 101 / 61.1 / -4.9 | 2.8 / 2.81 / 211 / 51 / 56.4 / -4.9 | 2.4 / 3.32 / 277 / 50 / 66.0 / -4.9 |
| stop 0.15, no brake | 12 | 6.8 / 2.16 / 286 / 131 / 50.1 / -16.4 | 4.6 / 2.37 / 184 / 58 / 50.4 / -16.4 | 5.5 / 1.90 / 102 / 74 / 49.8 / -12.1 |
| stop 0.15, brake | 10 | 6.4 / 2.77 / 594 / 246 / 46.0 / -21.6 | 7.4 / 2.65 / 381 / 128 / 49.8 / -21.6 | 7.8 / 2.83 / 213 / 119 / 42.0 / -10.2 |
| stop 0.15, brake | 11 | 3.1 / 3.00 / 489 / 101 / 61.1 / -4.9 | 2.8 / 2.81 / 211 / 51 / 56.4 / -4.9 | 2.4 / 3.32 / 277 / 50 / 66.0 / -4.9 |
| stop 0.15, brake | 12 | 6.0 / 2.14 / 276 / 131 / 50.1 / -16.4 | 4.3 / 2.42 / 185 / 58 / 50.4 / -16.4 | 5.3 / 1.81 / 90 / 74 / 49.8 / -12.1 |
| stop 0.35, no brake | 10 | 5.4 / 1.91 / 691 / 246 / 61.9 / -7.2 | 4.2 / 1.81 / 409 / 126 / 65.1 / -7.2 | 4.0 / 2.00 / 282 / 120 / 58.5 / -6.3 |
| stop 0.35, no brake | 11 | 2.8 / 1.76 / 331 / 100 / 71.8 / -6.8 | 1.9 / 1.78 / 162 / 50 / 71.5 / -6.8 | 3.1 / 1.73 / 169 / 50 / 72.0 / -5.0 |
| stop 0.35, no brake | 12 | 6.2 / 1.37 / 201 / 136 / 59.1 / -12.9 | 5.1 / 1.37 / 106 / 62 / 59.1 / -12.9 | 2.9 / 1.38 / 94 / 74 / 59.1 / -5.0 |
| stop 0.35, brake | 10 | 4.9 / 1.96 / 665 / 246 / 61.9 / -7.2 | 3.8 / 1.94 / 404 / 126 / 65.1 / -7.2 | 4.0 / 1.94 / 261 / 120 / 58.5 / -6.3 |
| stop 0.35, brake | 11 | 2.8 / 1.76 / 331 / 100 / 71.8 / -6.8 | 1.9 / 1.78 / 162 / 50 / 71.5 / -6.8 | 3.1 / 1.73 / 169 / 50 / 72.0 / -5.0 |
| stop 0.35, brake | 12 | 5.9 / 1.33 / 179 / 136 / 59.1 / -12.9 | 4.8 / 1.30 / 94 / 62 / 59.1 / -12.9 | 2.8 / 1.37 / 85 / 74 / 59.1 / -5.0 |
| MACD 8/70/28, no brake | 10 | 6.5 / 2.28 / 784 / 242 / 57.7 / -10.3 | 7.8 / 2.44 / 478 / 122 / 60.0 / -9.1 | 5.2 / 2.09 / 306 / 120 / 55.4 / -10.3 |
| MACD 8/70/28, no brake | 11 | 3.6 / 2.29 / 373 / 100 / 67.2 / -5.0 | 2.0 / 2.14 / 197 / 50 / 72.0 / -5.0 | 2.8 / 2.45 / 176 / 50 / 62.5 / -4.9 |
| MACD 8/70/28, no brake | 12 | 10.8 / 1.47 / 200 / 132 / 55.1 / -16.7 | 8.5 / 1.49 / 120 / 58 / 56.4 / -16.7 | 3.6 / 1.42 / 80 / 74 / 54.1 / -6.3 |
| MACD 8/70/28, brake | 10 | 5.6 / 2.34 / 747 / 243 / 57.5 / -10.3 | 6.5 / 2.65 / 473 / 123 / 59.6 / -5.0 | 5.2 / 2.01 / 275 / 120 / 55.4 / -10.3 |
| MACD 8/70/28, brake | 11 | 3.6 / 2.29 / 373 / 100 / 67.2 / -5.0 | 2.0 / 2.14 / 197 / 50 / 72.0 / -5.0 | 2.8 / 2.45 / 176 / 50 / 62.5 / -4.9 |
| MACD 8/70/28, brake | 12 | 7.7 / 1.47 / 144 / 133 / 55.2 / -9.3 | 6.0 / 1.41 / 84 / 59 / 56.6 / -9.3 | 3.2 / 1.50 / 60 / 74 / 54.1 / -6.3 |
| MACD 18/156/63, no brake | 10 | 6.8 / 2.45 / 802 / 240 / 55.4 / -10.3 | 5.1 / 2.58 / 494 / 120 / 58.5 / -9.1 | 6.2 / 2.29 / 308 / 120 / 52.3 / -10.3 |
| MACD 18/156/63, no brake | 11 | 3.6 / 2.60 / 381 / 99 / 62.6 / -5.0 | 2.6 / 2.32 / 185 / 49 / 65.3 / -5.0 | 2.8 / 2.91 / 196 / 50 / 60.0 / -4.9 |
| MACD 18/156/63, no brake | 12 | 9.4 / 1.58 / 233 / 132 / 54.5 / -16.7 | 7.3 / 1.72 / 139 / 58 / 53.4 / -16.7 | 3.4 / 1.45 / 94 / 74 / 55.4 / -6.3 |
| MACD 18/156/63, brake | 10 | 5.7 / 2.44 / 756 / 242 / 55.2 / -10.3 | 6.7 / 2.63 / 474 / 122 / 58.0 / -9.1 | 6.2 / 2.21 / 283 / 120 / 52.3 / -10.3 |
| MACD 18/156/63, brake | 11 | 3.6 / 2.60 / 381 / 99 / 62.6 / -5.0 | 2.6 / 2.32 / 185 / 49 / 65.3 / -5.0 | 2.8 / 2.91 / 196 / 50 / 60.0 / -4.9 |
| MACD 18/156/63, brake | 12 | 7.2 / 1.61 / 183 / 133 / 54.6 / -15.7 | 5.1 / 1.71 / 113 / 59 / 53.6 / -15.7 | 3.2 / 1.50 / 70 / 74 / 55.4 / -6.3 |
| window 300 ms, no brake | 10 | 7.5 / 2.29 / 632 / 207 / 56.0 / -9.3 | 5.5 / 2.28 / 370 / 107 / 57.9 / -9.3 | 4.9 / 2.28 / 262 / 100 / 54.0 / -7.7 |
| window 300 ms, no brake | 11 | 2.0 / 2.29 / 318 / 95 / 63.9 / -5.0 | 2.0 / 2.17 / 176 / 50 / 65.5 / -5.0 | 2.3 / 2.43 / 142 / 45 / 62.2 / -4.9 |
| window 300 ms, no brake | 12 | 5.0 / 1.63 / 217 / 131 / 54.4 / -15.9 | 7.8 / 1.53 / 85 / 56 / 52.2 / -15.9 | 4.8 / 1.77 / 131 / 75 / 56.0 / -6.2 |
| window 300 ms, brake | 10 | 5.7 / 2.35 / 614 / 211 / 55.9 / -9.3 | 6.2 / 2.42 / 357 / 110 / 57.3 / -9.3 | 4.5 / 2.26 / 257 / 101 / 54.5 / -7.7 |
| window 300 ms, brake | 11 | 2.0 / 2.29 / 318 / 95 / 63.9 / -5.0 | 2.0 / 2.17 / 176 / 50 / 65.5 / -5.0 | 2.3 / 2.43 / 142 / 45 / 62.2 / -4.9 |
| window 300 ms, brake | 12 | 5.2 / 1.55 / 181 / 135 / 53.6 / -15.9 | 7.9 / 1.42 / 59 / 60 / 50.6 / -15.9 | 4.8 / 1.74 / 122 / 75 / 56.0 / -6.2 |
| window 3 s, no brake | 10 | 6.0 / 2.25 / 863 / 279 / 55.8 / -10.5 | 4.7 / 2.14 / 500 / 141 / 58.9 / -9.2 | 4.9 / 2.34 / 363 / 138 / 52.6 / -10.5 |
| window 3 s, no brake | 11 | 3.5 / 2.02 / 401 / 130 / 60.6 / -6.5 | 3.0 / 1.95 / 203 / 68 / 59.9 / -5.0 | 2.8 / 2.11 / 198 / 62 / 61.3 / -6.5 |
| window 3 s, no brake | 12 | 10.7 / 1.43 / 180 / 146 / 52.4 / -27.7 | 10.7 / 1.34 / 57 / 72 / 49.0 / -27.7 | 4.2 / 1.68 / 123 / 73 / 55.8 / -6.7 |
| window 3 s, brake | 10 | 5.1 / 2.26 / 849 / 279 / 55.8 / -10.5 | 3.9 / 2.17 / 494 / 141 / 58.9 / -9.2 | 4.4 / 2.33 / 355 / 138 / 52.6 / -10.5 |
| window 3 s, brake | 11 | 3.5 / 2.02 / 401 / 130 / 60.6 / -6.5 | 3.0 / 1.95 / 203 / 68 / 59.9 / -5.0 | 2.8 / 2.11 / 198 / 62 / 61.3 / -6.5 |
| window 3 s, brake | 12 | 9.7 / 1.42 / 103 / 154 / 51.5 / -20.2 | 9.7 / 1.17 / 8 / 82 / 47.5 / -20.2 | 2.0 / 2.10 / 94 / 73 / 55.8 / -4.9 |

**Gate of the base:** passes exactly - its 1 987 lot rows (four grids) equal the stored version 4 in every column, the money too, and the rows read 9.47 / 2.123 / 1 476.59 and 7.14 / 2.152 / 1 372.12. Cell 1504 equals the stored run on all four grids.

Run: `chain.sh tops oct`, the stored pass's two binaries read in place (`/tmp/tk1125-po/bin`), the reader of item 2 (`8b151969`, taken from the build cache: built before the merge of master, so without the charge repair of R5: the base reads 1 372 $ here and 1 366 after it). The crossed list was judged on cells 2504, 9101, 9130, 9140 only: the four cells that differ in the exit alone made no send beyond 9101's, checked on each pass (0 of 3 335 and of 3 331). 49 sends on the list, 2 new in the second pass (under a tenth: no third pass). No stopped lot without a crossing print.

**Wall** 29.12 18:48 - 19:50 UTC, 3 734 s. Engine passes 633 s (the eight cells on February - July: 2 653 s), so the engine was idle 83 % of it; crossed-book passes 1 014, book warm 932, reads 648, walk 472, news 27. Lots, walks, read rows, lists and logs: `box:offload-srv-2026-12-28/tk1125-tops-oct-lots.tar.zst` (64 files, 10 340 149 bytes, md5 `a66f749da58e242a1b5ab9abdecce231`, read back equal). The scratch books and dumps of `/dev/shm/tk1125-tops-oct` are deleted. Rows as the reader wrote them: `neighbours/{rows,months}-tops-*-oct.tsv`.
