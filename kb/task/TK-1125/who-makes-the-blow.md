# Who makes the blow: the tape marks (TK-1125, H-490; PS-1496 as amended by PS-1497)

Owner: «возможно это работает алгос и нужно что то поискать в стакане» · «выяснить почему 5» · «проверь еще с ебаным шагом цены монеты» · «про роботов не понял. в чем их роботность. или алгосность заключается.» Tape part only; the book marks are a later brief. Seen days, 1 Oct - 18 Dec 2026.

**What looks like a program in the tape is little.** Blows start in the first two seconds of a quarter hour twice as often as the trading there explains (0.78 % of the blows, 0.41 % of the prints, 0.22 % by chance; 160 of 20 417 blows, under 1 %). A third of the way is made in one millisecond (median 0.30 - 0.37), which one big market order sent by hand does too. Equal sizes before the blow are no more than in any minute as busy (0.224 against 0.219 beside minutes of the same hour with a like number of prints, 3 316 blows). There is no timer of whole seconds; none of this is a filter.

**Result by the rule** (all filled orders, as registered). None of the 4 tests is seen. `one` (share of the way made in the largest millisecond) has a negative sign on both sides: rises -0.28 R [-0.58..+0.01] (Holm 0.23), falls -0.13 R [-0.42..+0.16] (Holm 0.80), at the own-side cap (`own_px`).

**The one mark for days not seen: `one` on rises.** On the lots one 500 $ deposit takes (a further look on these seen days, added after the result was read; no word) it is -0.37 R [-0.66..-0.09] (Holm 0.045): the third with the smaller `one` +413 $, the third with the larger -41 $. Same sign in October (-0.58) and Nov - Dec (-0.25), without BTWUSDT (-0.31), in both halves of the price step, at all four prices (-0.37 to -0.40).

**The millisecond of `E` is cut at the print that reaches it**: what follows in it may stand past `E`, after our bounce. The first version read the whole millisecond (rises -0.30, Holm 0.14); `one` changes on 80 of 3 659 blows.

## What ran

- Reader `alpha-wickentry who-marks | who-gate | who-read` (`src/wickentry/whoblow.rs`, `whoblow_read.rs`); no engine run, no engine lock, no download.
- Trades: filled orders of `wx=1`, cell 401, exit P, four grids, the run of PS-1495 (`/data/tk1125/next-extreme/run`). Real prices: a book walk of the same lots without `--cap-own`, made by this job (`/data/tk1125/who-blow/walk/walk401.tsv`, 318 s); its `own_px` equals the run's `walk5.tsv` price on all 6 034 lots.
- $ = sum of the four grids / 4; % = of the 500 $ deposit. R = $ / (size x stop %). Tables carry `book`: `deposit500` (one 500 $ deposit a grid, a lot taken only while its whole size fits: fill time, coin) and `all_fills` (no limit; a grid holds up to 5 272 - 6 327 $ at once, the verifier's count).
- Price step: `grid_step` of the prints of the day before the blow (unknown on 6 of 3 659 blows). The first version took the common divisor of all prints of the blow's day, too fine on 609 blows (the verifier's count).
- Speed: the marks of all three lists (3 659 + 3 620 + 20 417 blows) in 221 s on 3 threads; reading 2 s.
- Data on `srv`: `/data/tk1125/who-blow/cut2/`.

## Gates (before money)

- (a) against the critic's rows, 3 316 blows. Before the cut: `one`, `orders`, the two parts of `twins` and its history mean differ on 0 (`macd-exit/who-gate-a.tsv`). After the cut, against the same rows that read the whole millisecond: `one` differs on 2, `orders` on 4, the rest on 0.
- (b) counts (`macd-exit/who-counts.tsv`): 3 659 distinct blows in the four grids, `one` unknown 0, `twins` unknown 305; fills 6 095, all joined.

| side | trades (4 grids) | with a real price | the deposit takes | coins | coin-days | `one` borders | `twins` borders |
|---|---|---|---|---|---|---|---|
| rises | 2 986 | 2 946 | 2 648 | 163 | 398 | 0.187 / 0.405 | 1.02 / 1.62 |
| falls | 3 109 | 3 088 | 2 686 | 191 | 489 | 0.229 / 0.400 | 1.09 / 1.82 |

## Money of the object, by price (`who-money.tsv`, rows `all` = rises and falls in one deposit)

| price of the exit | 500 $: rises / falls / all, $ | 500 $: % of deposit, drawdown $ | all fills: rises / falls / all, $ | all fills: %, drawdown $ |
|---|---|---|---|---|
| **own-side cap, `own_px`** | **448 / 510 / 958** | **+192 %, 144** | **528 / 548 / 1 077** | **+215 %, 185** |
| first book after the exit, `after_px` | 329 / 625 / 954 | +191 %, 191 | 491 / 665 / 1 156 | +231 %, 234 |
| last-print cap, `real_px` | 599 / 732 / 1 332 | +266 %, 128 | 719 / 780 / 1 499 | +300 %, 148 |
| engine model | 930 / 869 / 1 799 | +360 %, 124 | 1 264 / 1 094 / 2 358 | +472 %, 124 |

- The deposit takes 1 334 trades a grid of 1 524. Own-side is the lowest price over all fills (the word is read there); with the deposit the after-book sum is lower by 4 $.
- Own-side cap by months, 500 $: rises Oct 157 $, Nov - Dec 291 $; falls Oct 508 $, Nov - Dec 2 $. All fills: rises 124 / 404, falls 551 / -3.
- `tape_px` of the walk is another price, the bare last print with no size walked: +2 337 $ over all fills, not a row here.
- No capped sum is above the model's: the reader stops if one is. An earlier version showed `old_px` (the stale book without a cap, +5 203 $) as the last-print cap, and an after-book sum read from a walk where that column was mostly empty.

## The four tests (own-side cap; top third less bottom third, `who-tests.tsv`)

The word belongs to `all fills` (PS-1497 names all filled orders). The 500 $ rows take their thirds from the lots the deposit takes.

| mark, side | book | bottom R, $ (%) | top R, $ (%) | diff R [95 %] | Holm p | Oct / Nov-Dec | without best coin | inside step halves | word |
|---|---|---|---|---|---|---|---|---|---|
| `one` rises | all fills | +0.34, 403 (+81 %) | +0.06, 1 (+0 %) | -0.28 [-0.58..+0.01] | 0.23 | -0.48 / -0.17 | -0.23 | -0.09 / -0.17 | less than 0.42 R is not excluded |
| `one` rises | 500 $ | +0.39, 413 (+83 %) | +0.02, -41 (-8 %) | -0.37 [-0.66..-0.09] | 0.045 | -0.58 / -0.25 | -0.31 | -0.10 / -0.32 | none |
| `one` falls | all fills | +0.27, 332 (+66 %) | +0.14, 67 (+13 %) | -0.13 [-0.42..+0.16] | 0.80 | +0.04 / -0.16 | -0.10 | -0.22 / -0.02 | less than 0.42 R is not excluded |
| `one` falls | 500 $ | +0.28, 303 (+61 %) | +0.15, 55 (+11 %) | -0.13 [-0.42..+0.17] | 0.78 | -0.12 / -0.07 | -0.18 | -0.25 / +0.00 | none |
| `twins` rises | all fills | +0.24, 251 (+50 %) | +0.28, 231 (+46 %) | +0.04 [-0.28..+0.37] | 0.84 | -0.60 / +0.35 | +0.06 | -0.42 / +0.41 | less than 0.46 R is not excluded |
| `twins` rises | 500 $ | +0.18, 164 (+33 %) | +0.31, 231 (+46 %) | +0.12 [-0.17..+0.44] | 0.78 | -0.49 / +0.46 | +0.10 | -0.38 / +0.49 | none |
| `twins` falls | all fills | +0.04, -14 (-3 %) | +0.22, 230 (+46 %) | +0.18 [-0.14..+0.49] | 0.80 | +0.19 / +0.21 | +0.23 | +0.15 / +0.24 | less than 0.45 R is not excluded |
| `twins` falls | 500 $ | +0.00, -57 (-11 %) | +0.34, 321 (+64 %) | +0.34 [+0.04..+0.64] | 0.085 | +0.38 / +0.32 | +0.30 | +0.26 / +0.39 | none |

- Beside `one`: bottom / top third median price step 0.0083 / 0.030 % (rises), 0.0132 / 0.033 % (falls); prints of the blow's side in the minute 2 665 / 367 and 2 177 / 506. A high `one` is a quieter coin with a coarser step: the mark is not clean of the coin.
- `twins`: median step 0.016 / 0.023 % (rises), 0.024 / 0.031 % (falls); prints 725 / 1 009 and 596 / 926. On rises it loses its sign inside halves of the step: by PS-1497 point 6 that is **a mark of the coin**.
- Other prices, all fills, none seen: `one` rises / falls: last-print cap -0.31 (Holm 0.15) / -0.17, after-book -0.28 (Holm 0.28) / -0.15, model -0.27 / +0.00; model `twins` falls +0.27 (Holm 0.23). The same on 500 $, `one` rises: last-print -0.40 (Holm 0.02), after-book -0.39 (0.048), model -0.39 (0.027).
- Looks on these days: the 4 registered tests, each at 4 prices, before and after the cut of `E`'s millisecond; 2 more readings with the 156 blows below unknown; `place` at 4 prices; then the 500 $ rows.

## Rows, no test

Size by the largest one-second move (`who-sizes.tsv`; the 2.5 % list of the new-highs pass, 20 417 blows, their `max1s`, as that list stood at this note's first run; it was rewritten later the same night). Medians:

| side, bin % | blows | `one` | `one` >= 0.9, % | ms with own prints (`orders`) | made in 1 ms, % | `twins` | `place` |
|---|---|---|---|---|---|---|---|
| rises 2.5-4 | 7 144 | 0.32 | 6.4 | 51 | 2.7 | 1.21 | 0.20 |
| rises 4-5 | 1 213 | 0.33 | 8.3 | 40 | 3.4 | 1.18 | 0.20 |
| rises 5-6 | 525 | 0.33 | 8.4 | 41 | 2.9 | 1.15 | 0.21 |
| rises 6+ | 756 | 0.33 | 8.9 | 20 | 5.0 | 1.08 | 0.22 |
| falls 2.5-4 | 8 056 | 0.32 | 4.4 | 43 | 1.6 | 1.26 | 0.23 |
| falls 4-5 | 1 322 | 0.30 | 4.8 | 31 | 1.6 | 1.22 | 0.23 |
| falls 5-6 | 594 | 0.31 | 5.4 | 25 | 2.2 | 1.18 | 0.28 |
| falls 6+ | 807 | 0.30 | 7.1 | 18 | 3.7 | 1.21 | 0.25 |

«Почему 5»: no step at 5 % in these medians. `orders` falls with size: on rises mostly at 6 % and more (41 -> 20), on falls from 4 % on (43 -> 31 -> 25 -> 18).

By class and `wave` (5 % blows, `who-class.tsv`):
- rises ordinary (1 289 blows): `one` 0.37, `orders` 22, `twins` 1.16; strong / wild / wild+strong: `one` 0.23 - 0.25, `orders` 58 - 114, `twins` 1.17 - 1.48.
- falls: `one` 0.31 - 0.33 for ordinary, strong, wild; 0.45 wild+strong (133); `twins` 1.20 / 1.29 / 2.11 / 1.86.
- `wave` 0 -> 1+: `twins` 1.08 -> 1.6 - 1.9 (rises), 1.18 -> 1.85 - 2.1 (falls). The same minutes hold 3.5 - 8 times more prints (388 -> 1 928 - 3 203, 411 -> 1 472 - 1 876), and the repeats go with the number of prints: against minutes with a like number the ratio is 1.00 on all blows, and where the minute holds 4 times more prints and up 1.80 becomes 1.02 (`docs/research/reviews/tk1125-verifier-2026-12-23-who-blow-3.md`).

`clock`, first moving prints against chance (`who-clock.tsv`):

| list, side | blows | first 50 ms of a second (5 %) | first half (50 %) | first 2 s of a minute (3.3 %) | of a quarter hour (0.22 %) |
|---|---|---|---|---|---|
| 5 % rises / falls | 1 720 / 1 909 | 5.4 / 5.2 | 55.0 / 53.2 | 3.1 / 3.8 | 0.64 / 0.47 |
| 2.5 % rises / falls | 9 638 / 10 779 | 5.3 / 4.9 | 52.3 / 53.3 | 4.3 / 4.5 | 0.67 / 0.88 |

No timer of whole seconds (first 50 ms: 5.3 / 4.9 %, chance 5). In the first 2 s of a quarter hour: 160 blows of 20 417 against 45 by chance, on 96 coins, 65 days, 141 different quarter hours (the verifier's count). Under 1 % of the blows: a trace of timers, not a filter.

`place` by thirds, mean R, own-side cap, a look without a word. All fills: rises -0.04 / +0.31 / +0.25 (borders 0.17, 0.45); falls +0.19 / +0.16 / +0.21. 500 $: rises +0.00 / +0.25 / +0.25; falls +0.15 / +0.28 / +0.18.

## Not checked

- The book marks; the walk file itself (its run's own checks are not repeated here).
- 156 of 3 659 blows reach E before the first moving print (a second leg inside a second). Kept, as the definition reads; with their `one` set unknown (all fills): rises -0.32 (Holm 0.12), falls -0.21 (Holm 0.54). In the 2.5 % list 755 of 20 417.
- 61 trades have no walked exit and stand at the model price under every name.
- The four grids are near-copies of one book; the coin-day bootstrap keeps them together. All days were seen before.
- Size of a print = notional / price rounded to 1e-6 (the tick store's reader returns notionals).

Verifier's records: `docs/research/reviews/tk1125-verifier-2026-12-23-who-blow-1.md` (the first version), `...-who-blow.md` (the deposit and the price step), `...-who-blow-3.md` (the plain sentence at the head).
