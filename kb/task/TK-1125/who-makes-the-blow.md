# Who makes the blow: the tape marks (TK-1125, H-490; PS-1496 as amended by PS-1497)

Owner: «возможно это работает алгос и нужно что то поискать в стакане» · «выяснить почему 5» · «проверь еще с ебаным шагом цены монеты». Tape part only; the book marks are a later brief. Seen days, 1 Oct - 18 Dec 2026.

**Result by the rule.** None of the 4 tests is seen. `one` (share of the way made in the largest millisecond) has a negative sign on both sides: rises -0.28 R [-0.58..+0.01] (Holm 0.23), falls -0.13 R [-0.42..+0.16] (Holm 0.80), at the own-side cap (`own_px`).

**The millisecond of `E` is cut at the print that reaches it**: what follows in it may stand past `E`, after our bounce. The first version read the whole millisecond (rises -0.30, Holm 0.14); `one` changes on 80 of 3 659 blows.

## What ran

- Reader `alpha-wickentry who-marks | who-gate | who-read` (`src/wickentry/whoblow.rs`, `whoblow_read.rs`); no engine run, no engine lock, no download.
- Trades: filled orders of `wx=1`, cell 401, exit P, four grids, the run of PS-1495 (`/data/tk1125/next-extreme/run`). Real prices: a book walk of the same lots without `--cap-own`, made by this job (`/data/tk1125/who-blow/walk/walk401.tsv`, 318 s); its `own_px` equals the run's `walk5.tsv` price on all 6 034 lots.
- $ = sum of the four grids / 4 = one 500 $ book; % = of the 500 $ deposit. R = $ / (size x stop %).
- Speed: 3 659 blows with 1 h of tape each in 41 s on 3 threads (117 CPU s; the critic's reader: 62 s for 3 316 on 2 cores); 20 417 blows in 117 s; reading 2 s.

## Gates (before money)

- (a) against the critic's rows, 3 316 blows. Before the cut: `one`, `orders`, the two parts of `twins` and its history mean differ on 0 (`macd-exit/who-gate-a.tsv`). After the cut, against the same rows that read the whole millisecond: `one` differs on 2, `orders` on 4, the rest on 0.
- (b) counts (`macd-exit/who-counts.tsv`): 3 659 distinct blows in the four grids, `one` unknown 0, `twins` unknown 305; fills 6 095, all joined.

| side | trades (4 grids) | with a real price | coins | coin-days | `one` borders | `twins` borders |
|---|---|---|---|---|---|---|
| rises | 2 986 | 2 946 | 163 | 398 | 0.187 / 0.405 | 1.02 / 1.62 |
| falls | 3 109 | 3 088 | 191 | 489 | 0.229 / 0.400 | 1.09 / 1.82 |

## Money of the object, by price (`who-money.tsv`)

| price of the exit | rises $ (%) | falls $ (%) | both $ |
|---|---|---|---|
| **own-side cap, `own_px` (lowest total: the word is read here)** | **+528 (+106 %)** | **+548 (+110 %)** | **+1 077** |
| first book after the exit, `after_px` | +491 (+98 %) | +665 (+133 %) | +1 156 |
| last-print cap, `real_px` | +719 (+144 %) | +780 (+156 %) | +1 499 |
| engine model | +1 264 (+253 %) | +1 094 (+219 %) | +2 358 |

- Own-side cap by months: rises Oct +124 $, Nov - Dec +404 $; falls Oct +551 $, Nov - Dec -3 $.
- `tape_px` of the walk is another price, the bare last print with no size walked: +2 337 $ both, not a row here.
- No capped sum is above the model's: the reader stops if one is. An earlier version showed `old_px` (the stale book without a cap, +5 203 $) as the last-print cap, and an after-book sum read from a walk where that column was mostly empty.

## The four tests (own-side cap; top third less bottom third, `who-tests.tsv`)

| mark, side | 2.8 SE | bottom R, $ (%) | top R, $ (%) | diff R [95 %] | Holm p | Oct / Nov-Dec | without best coin | inside step halves | word |
|---|---|---|---|---|---|---|---|---|---|
| `one` rises | 0.42 | +0.34, +403 (+81 %) | +0.06, +1 (+0 %) | -0.28 [-0.58..+0.01] | 0.23 | -0.48 / -0.17 | -0.23 | -0.26 / -0.12 | less than 0.42 R is not excluded |
| `one` falls | 0.42 | +0.27, +332 (+66 %) | +0.14, +67 (+13 %) | -0.13 [-0.42..+0.16] | 0.80 | +0.04 / -0.16 | -0.10 | +0.00 / -0.13 | less than 0.41 R is not excluded |
| `twins` rises | 0.46 | +0.24, +251 (+50 %) | +0.28, +231 (+46 %) | +0.04 [-0.28..+0.37] | 0.84 | -0.60 / +0.35 | +0.06 | -0.37 / +0.36 | less than 0.46 R is not excluded |
| `twins` falls | 0.45 | +0.04, -14 (-3 %) | +0.22, +230 (+46 %) | +0.18 [-0.14..+0.49] | 0.80 | +0.19 / +0.21 | +0.23 | +0.34 / +0.15 | less than 0.45 R is not excluded |

- Beside `one`: bottom / top third median price step 0.0055 / 0.020 % (rises), 0.0083 / 0.027 % (falls); prints of the blow's side in the minute 2 665 / 367 and 2 177 / 506. A high `one` is a quieter coin with a coarser step: the mark is not clean of the coin.
- `twins`: median step 0.009 / 0.020 % (rises), 0.016 / 0.024 % (falls); prints 725 / 1 009 and 596 / 926. On rises it changes sign between step halves and between months.
- Other prices, none seen: `one` rises / falls: last-print cap -0.31 (Holm 0.15) / -0.17, after-book -0.28 (Holm 0.28) / -0.15, model -0.27 / +0.00; model `twins` falls +0.27 (Holm 0.23).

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

«Почему 5»: no step at 5 % in these medians; `orders` falls with size, most at 6 % and more.

By class and `wave` (5 % blows, `who-class.tsv`):
- rises ordinary (1 289 blows): `one` 0.37, `orders` 22, `twins` 1.16; strong / wild / wild+strong: `one` 0.23 - 0.25, `orders` 58 - 114, `twins` 1.17 - 1.48.
- falls: `one` 0.31 - 0.33 for ordinary, strong, wild; 0.45 wild+strong (133); `twins` 1.20 / 1.29 / 2.11 / 1.86.
- `wave` 0 -> 1+: `twins` 1.08 -> 1.6 - 1.9 (rises), 1.18 -> 1.85 - 2.1 (falls): quantities repeat more after an earlier burst.

`clock`, first moving prints against chance (`who-clock.tsv`):

| list, side | blows | first 50 ms of a second (5 %) | first half (50 %) | first 2 s of a minute (3.3 %) | of a quarter hour (0.22 %) |
|---|---|---|---|---|---|
| 5 % rises / falls | 1 720 / 1 909 | 5.4 / 5.2 | 55.0 / 53.2 | 3.1 / 3.8 | 0.64 / 0.47 |
| 2.5 % rises / falls | 9 638 / 10 779 | 5.3 / 4.9 | 52.3 / 53.3 | 4.3 / 4.5 | 0.67 / 0.88 |

`place` by thirds, mean R, own-side cap, a look without a word: rises -0.04 / +0.31 / +0.25 (borders 0.17, 0.45); falls +0.19 / +0.16 / +0.21.

## Not checked

- The book marks; a read by another agent; the walk file itself (its run's own checks are not repeated here).
- 156 of 3 659 blows reach E before the first moving print (a second leg inside a second). Kept, as the definition reads; with their `one` set unknown: rises -0.32 (Holm 0.12), falls -0.21 (Holm 0.54). In the 2.5 % list 755 of 20 417.
- 61 trades have no walked exit and stand at the model price under every name.
- The four grids are near-copies of one book; the coin-day bootstrap keeps them together. All days were seen before.
- Size of a print = notional / price rounded to 1e-6 (the tick store's reader returns notionals).
