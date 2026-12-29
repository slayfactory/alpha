# TK-1125: one frozen reading of 29 June - 11 December 2025 - the plan (28.12)

Owner: «чистый форвард это любой ансин разве нет? хоть в прошлое хоть в будущее» · «меня интересует всегда просадка и риск ревард».

**Not ordered. The owner has not given his word.** No print, book, bar or price of these days was read for this page: names, dates and sizes of files only.

167 days, backward in time from everything TK-1125 has used; no TK-1125 file names them. The tick store is TK-901's; whether another task's choice used these days was not checked.

## Seen days: version 4 with the brake (G), 4 ms (the word) and 7 ms (the hard row)

Measured 29.12 by this reader, real lots, 500 $ a grid: $ / largest fall % of 500 $ / risk-reward. Best row first; seen days, not a forecast of 2025.

| road, row | February - July | 1 October - 18 December |
|---|---|---|
| **4 ms, G: version 4 with the brake** | **4 366 $ / 7.1 % / 1.98** | **1 372 $ / 7.1 % / 2.15** |
| 4 ms, set 2: version 4 | 4 608 $ / 10.1 % / 1.96 | 1 477 $ / 9.5 % / 2.12 |
| 4 ms, live | 2 118 $ / 13.9 % / 1.52 | 911 $ / 14.2 % / 1.50 |
| 7 ms, G | 2 922 $ / 9.0 % / 1.76 | 832 $ / 6.4 % / 1.93 |
| 7 ms, set 2 | 3 243 $ / 14.8 % / 1.68 | 964 $ / 8.2 % / 1.95 |
| 7 ms, live | 1 383 $ / 20.4 % / 1.39 | 421 $ / 20.2 % / 1.40 |

7 ms: cells 7107 / 3407 of the 7 ms engine pass (`clean-2025/seen7-fj-sets.tsv`, `seen7-oct-sets.tsv`; the draws of its bars in `widths-7.txt`); 4 ms: the stored 4 ms lots.

## The five frozen sets

Common to all five (`docs/archive/TK-1125-spec-v9-2026-12-27.md`, the post-only rule of H-621, `bx=4` with the crossed list (the list is made from the first pass's own sends; a third pass only if the second adds more than a tenth of list 1; sends new in the last pass rest)):

| what | value |
|---|---|
| contracts | the 557 crypto names of the archive in these days (`new-days/coverage.sh`, its `symbols-list.txt`), the delisted ones included, as `new-days/srv.sh` does; the store's other 4 names, `LYNUSDT` among them, are not read. |
| list | price step / our price < 0.0001; step = the day before's (28.06 takes its own: 27.06 is not held); step = coarsest {1,2,5}x10^k, at most a tenth of the day's first print, with >= 80 % of prints on it |
| blow | 5 % against the last print >= 1 000 ms old; one a coin and side in 60 s |
| extreme, bounce | furthest print from the reference on; 2 % back, the whole ms |
| order | one post-only limit; arrives send + flight; refused only if the other side's best quote crosses or equals; sent again at once if the bounce was already seen |
| fill | a print beyond by more than half a step, with the taker against us in that ms |
| size | min(500, 5 / (s + 0.00049)) $; not over the takers' $ at our price or past it in [fill, fill + 1 000 ms) |
| stop | s = a quarter of the blow's %, held in [0.3 %, 5 %], level = fill x (1 - side x s); sent no earlier than the fill's news |
| exit | MACD 12/104/42 on 0.25 s bars, warmed 1 040 s: cross into favour from the fill's bar on, then the first worse bar; sent at the bar's end, book walk for our size at end + flight (book at most 2 000 ms old); no book = our side's print, 2 steps worse, less the mean of the worst quarter of the walk's gaps in the coin's volume band; the gaps are those of this pass's own walked lots of cell 1504 at 4 ms, for the 8 ms sets too; a band with no walked lot takes all bands together (bands 5 / 20 / 70 / 850 M$ of the day before; cell 1504 = H-621's post-only live cell) |
| the stop's limit (sets 2-5) | level = the stop's price moved by the set's offset; arrives trigger + flight (trigger = first print through the stop, not before fill + flight); waits 100 ms; fills a whole step past, takers' coins, maker fee; the rest to market. The limit takes at its arrival only if both the exit's own print and the price the stored sale is charged at (the book's) are at the limit or better for us, and then the stored sale stands; otherwise it rests by this fill rule |
| early take (sets 2-5) | limit at fill x (1 +- the set's distance), rounded away to the step, standing from fill + 2 flights; filled by the other side's takers a whole step past, at most their coins, strictly before the stored exit; 1.5 R = 1.5 x s |
| order life | MACD 6/52/21 on the same bars, + flight |
| deposit | 500 $ a grid, 4 grids (bars start 125 / 187 / 0 / 62 ms past the quarter second), $ and fall = mean of four; 10 lots a side, one a price; no reinvestment |
| fees | maker 0.014 %, taker 0.035 %; funding not read |
| delay, the whole road (all legs) | **4 ms gives the word** (`MAIN` in `srv.sh`); **7 ms is the second, hard row**, read after it, said; no 8 ms pass («The delay») |

| set | 1 live (version 1) | 2 version 4 | 3 v4, limit 0.25 % better | 4 the autumn's choice | 5 v4, third at 1.5 R (H-620: the critic read it, FIX applied: a hair better than 2.5 %, inside the noise; a row of the reading, mark D) |
|---|---|---|---|---|---|
| limit | at the extreme | 0.05 % short of it, rounded toward the extreme | as 2 | at the extreme | as 2 |
| long on a coin off the list | no | minute-close range of the 240 minutes before the stick's minute, (high - low) / low < 10 % | as 2 | the same over 480 minutes, < 15 % | as 2 |
| 1 s of life (list lots; fill - arrival) | no | yes | yes | no | yes |
| size x min(1, book $ extreme..stop / border), list lots; borders 35 425 $ long, 50 067 $ short | no | yes | yes | no | yes |
| stop's sale | market | limit at the stop, 100 ms, then market | limit 0.25 % better for us than the stop, 100 ms | limit 1 % better, 100 ms | as 2 |
| early take, long, list lots | none | a third at 2.5 % | as 2 | none | a third at 1.5 R |
| early take, short, list lots | none | a third at 2.5 % | as 2 | the whole lot at 1.5 R | a third at 1.5 R |
| engine cell (4 ms; at 7 ms: 3407, 7107) | 3404 | 7101 | 7101 | 3404 | 7101 |

Sets 2, 3, 5 differ in the reader only; set 4 is read from set 1's engine cell.

**Days that count:** 29 June - 11 December, 166 days. 28 June's lots do not count (as 1 February's in every reading here): the day only warms books, bars and price steps. Every window is read 1 860 s past its end and no file after 11 December exists, so no blow in the last 31 minutes of 11 December is listed. A stopped lot with no print at or past its stop keeps its stored exit and is counted (`gaps.tsv`); it does not stop the pass. The widths below are drawn to 167 days, one day apart.

**10 - 11 October 2025.** The market-wide liquidation of the evening of 10 October 2025 (UTC) is public knowledge and lies inside these days; nothing of it was looked up. Its lots stay in every set, column, fall and mark. Every mark is also printed with the lots filled on 10 and 11 October UTC left out and the deposit dealt again. A keep must hold both ways; a drop or a «too few to say» is read with them in. No other day, hour or coin is taken out of any number that decides.

**Lots still open after 11 December:** a lot with no exit is sold at its contract's last print before 12 December 00:00 UTC, taker fee, and frees its $ at that print's ms (a contract taken off the exchange does not hold the deposit); listed.

**Empty book, applied by code to all alike.** A sale charged at more than twice or less than half the lot's own exit print (`p_out`; for the sale 100 ms later the last print of an earlier ms) is a sale into an empty book: the price is real, ours is not known. The lot STAYS in every set and column and is charged its worst: the whole lot's size (isolated margin at 1x: a lot cannot lose more than itself); a sale that would be better than the exit print by that much is charged at the exit print. Each such lot is listed. Every mark is also printed with these lots at their exit print; a mark that changes between the two is «too few to say».

## Marks, written before the word

Every set prints, at 4 ms and then at 7 ms: $ (and % of 500 $), largest fall $ (% of 500 $), risk / reward, longest losing run, lots, lots without a book; then by month, long / short, list / still.

**Expected widths at 4 ms** (February - July's stored lots redrawn by 3-day blocks to 167 days, 4 000 draws; `alpha-look assembly --forward --widths`, its output `clean-2025/widths.txt`; model, not a forecast of 2025: the draws are of one seen period):

| set, 167 days, 2.5 / 50 / 97.5 % of draws | largest fall, % of 500 $ | risk / reward | $ | longest losing run |
|---|---|---|---|---|
| 1 live | 9.9 / 12.0 / 17.0 | 1.39 / 1.52 / 1.64 | 1 312 / 1 936 / 2 609 | 7 / 9 / 12 |
| 2 version 4 | 6.1 / 8.7 / 10.3 | 1.82 / 1.96 / 2.11 | 3 408 / 4 222 / 5 057 | 6 / 8 / 10 |
| 3 v4, limit 0.25 % better | 5.9 / 8.2 / 9.9 | 1.76 / 1.91 / 2.07 | 3 474 / 4 297 / 5 159 | 6 / 8 / 8 |
| 4 autumn | 8.3 / 12.3 / 17.0 | 1.49 / 1.63 / 1.78 | 2 706 / 3 523 / 4 436 | 7 / 9 / 12 |
| 5 v4, third at 1.5 R | 5.7 / 7.6 / 10.0 | 1.86 / 2.01 / 2.18 | 3 427 / 4 242 / 5 082 | 6 / 8 / 10 |
| (v4 without the still coin, for mark B) | 5.3 / 6.5 / 10.7 | 1.79 / 1.96 / 2.16 | 2 056 / 2 684 / 3 363 | 6 / 8 / 9 |

| difference | fall, points of 500 $ | risk / reward | $ | draws with $ <= 0 |
|---|---|---|---|---|
| version 4 - live | -9.3 / -4.1 / -0.9 | +0.30 / +0.44 / +0.60 | +1 836 / +2 283 / +2 766 | 0.000 |
| limit 0.25 % - version 4 | -0.9 / -0.4 / +0.6 | -0.13 / -0.05 / +0.02 | +21 / +74 / +120 | 0.004 |
| third at 1.5 R - version 4 | -1.5 / -1.1 / +0.1 | 0.00 / +0.05 / +0.10 | -16 / +20 / +56 | 0.126 |
| version 4 - version 4 without the still coin | -2.1 / +1.3 / +2.8 | -0.12 / 0.00 / +0.10 | +1 160 / +1 539 / +1 935 | 0.000 |
| autumn - live | -6.2 / -0.4 / +5.1 | -0.04 / +0.11 / +0.25 | +1 139 / +1 590 / +2 040 | 0.000 |
| version 4 - autumn | -7.2 / -3.6 / -1.4 | +0.16 / +0.33 / +0.51 | +322 / +690 / +1 091 | 0.000 |

**The stop's charge was repaired after the first widths** (a limit no longer takes at once when the book stood past it; the other rows of version 1 did not move by a cent). Each $ threshold is the half-width of its difference's draws, rounded to ten; it is derived again only where the width moved by a tenth or more. Half-widths now (before the repair): A 465 (449), B 387 (389), C 49 (57), D 36 (37), E 450 (431) $. So A, B, D and E stand (450 / 390 / 40 / 450) and **C moves from +60 to +50 $**. The line «a threshold is derived again only where its width moved by a tenth or more», which moves C from +60 to +50 $ and no other, was written on 28.12 after the widths under the repaired charge were known, on seen days. A's own floor, one half-width of version 4's $: 825 (821), +820 stands. The fall's 4 points stand (version 4 - live's half-width 4.2, was 4.35). **Two sets of bars, one a road (29.12, before the run).** 4 ms gives the word, 7 ms is the hard row (`MAIN`, `SECOND` in `srv.sh`; `--main-flight` in the reader); the reader takes the bars of the road it reads (`clean.rs`, `BARS_4` / `BARS_7`). The 7 ms bars are set by the pinned reader alone: `--forward --widths --flights 7` on the real 7 ms lots of February - July. A bar becomes the half-width of its difference in `widths.txt`, rounded to ten, where that half-width moved by a tenth or more from the same reader's at 4 ms; otherwise the 4 ms bar stands. They replace the critic's provisional 7 ms bars, counted another way (blocks from any day, the deposit dealt again in every draw):

| $ bar | 4 ms (the word): half-width -> bar | 7 ms (hard row): half-width -> bar | provisional 7 ms bar it replaces |
|---|---|---|---|
| A, version 4's own $ | 825 -> +820 | 694 -> **+690** | +820 |
| A, difference | 465 -> +450 | 410 -> **+410** | +450 |
| B | 387 -> +390 | 280 -> **+280** | +310 |
| C | 49 -> +50 | 60 -> **+60** | +70 |
| D, lower by no more than | 36 -> -40 | 39 (moved 8 %) -> -40 | -50 |
| E | 450 -> +450 | 435 (moved 3 %) -> +450 | +450 |

These widths are **inside one period**. Between periods the pace moves more: version 4 - live is 13.8 $ a day on February - July, 7.2 on October - December (12.1 on August - September, read before the repair); over 167 days that is ~1 200 - 2 300 $ (model). So a mark asks for the sign beyond one half-width, not for February - July's size.

### The marks (4 ms bars give the word | 7 ms bars, the hard row; re-set 29.12 before the run)

Each is read once. **Between keep and drop = too few to say:** nothing changes, it is written so, and these days are not read again for it. All thresholds are compared with unrounded numbers.

**Order, fixed: A, B, C, D, then F, E.** A and F are read against version 4 as frozen (set 2). B, C and D are steps: M0 = version 4; B reads M0 against M0 without the still coin, M1 = the one kept (M0 on «too few»); C reads M1 with the limit 0.25 % better against M1, M2 = the one kept; D reads M2 with the third at 1.5 R against M2, and the one kept is the version they lead to. Every version they can lead to is a column, printed at 4 ms and at 7 ms:

| column | still coin | limit at the stop | long's early third |
|---|---|---|---|
| set 2 | in | stop's price | 2.5 % |
| set 3 | in | 0.25 % better | 2.5 % |
| set 5 | in | stop's price | 1.5 R |
| 2n | out | stop's price | 2.5 % |
| 6 | in | 0.25 % better | 1.5 R |
| 7 | out | 0.25 % better | 2.5 % |
| 8 | out | stop's price | 1.5 R |
| 9 | out | 0.25 % better | 1.5 R |

(The short's third follows the long's: 2.5 % or 1.5 R.)

| mark | keep | drop | next step on keep / on drop |
|---|---|---|---|
| **A. version 4** against live | version 4's own $ >= +820 \| +690 (4 ms \| 7 ms), $ difference >= +450 \| +410, fall not above live's, risk / reward not below | version 4's own $ <= 0, or $ difference <= 0, or fall above live's by > 4 points with risk / reward below | the robot is written to version 4 / version 4 is a hypothesis again, live stays the ruler |
| **B. long on a still coin** (v4 with - without) | >= +390 \| +280 $ and fall not larger by > 4 points | <= 0 $ | stays in version 4 / it is dropped: version 4 = the column without it |
| **C. limit 0.25 % better** - version 4 | >= +50 \| +60 $ and fall not larger | <= 0 $ | the offset goes into version 4 / the limit stays at the stop's price |
| **D. third at 1.5 R** - version 4 (H-620, read by the critic) | risk / reward higher, fall not larger, $ not lower by > 40 | risk / reward lower and fall larger | it replaces 2.5 % / 2.5 % stays |
| **E. the autumn's choice** | >= +450 $ over live | <= 0 $ over live | choosing on one season carries to unseen days / it does not; E adopts nothing |
| **F. twice the thin-book border for every lot (H-628)** - version 4 | largest fall and one-in-twenty bad case not above version 4's, risk / reward not below, and $ at version 4's bad case ($ x version 4's bad case / F's) not below version 4's $ | any one of the four fails | the border goes into version 4 / today's border stays |

(Mark A's first $ number is one half-width of version 4's own $ in the draws: 825 at 4 ms, 694 at 7 ms.) **What follows.** A kept: the robot is written to version 4. A dropped: version 4 is a hypothesis again, live stays the ruler. A too few: nothing is built on this reading, both stay as they are. If A is not kept, B, C, D and F are printed and change nothing. If A is kept, the version the steps B, C, D lead to, with both borders doubled if F is kept, is printed as a column too (seven more: each of the other versions with F's border) and must itself meet A's four conditions against live; if it does not, the robot is written to set 2 as frozen. E adopts nothing. No set, column, month, side or part of a set is adopted by any other route.

At 4 ms: by the widths a zero effect passes C in about 1 of 80 draws and D in 1 of 3 - 4, and a true C of the seen size misses C's $ bar in about 1 of 6 (model); a kept D is said as "not worse", not as "better". F has no width: a kept F is said as "two ranges of three". On the seen 7 ms lots C is +61 | -1 $ (February - July | October - December) with a larger fall on February - July (17.0 against 14.8 %): not kept on either range.

**Mark F's row:** version 4 with the thin-book border doubled (2 x 35 425 $ long, 2 x 50 067 $ short) for **every** lot, the still coin's longs included; fixed 500 $, nothing else changed. Bad case = the largest fall one draw in twenty exceeds, of 4 000 draws of 3-day blocks. F has no «too few»: it is kept or dropped. Its seen-day numbers (February - July / October - December), measured under the page's rule with share 10 %, not under this page's size rule (`size-weight.md`):

| | one-in-twenty bad case, % | risk / reward | $ |
|---|---|---|---|
| F | 7.1 / 7.7 | 1.64 / 1.86 | 2 851 / 1 077 |
| version 4 | 7.6 / 10.2 | 1.58 / 1.71 | 3 535 / 1 096 |

By a straight line F's $ at version 4's bad case are 3 050 / 1 430 (model): on February - July that fails the fourth condition, on October - December it passes.

### G and the launch plans (added 29.12, before the word; H-635, `brake.md`)

Owner: «ну давай ещзе поищешь взлом для сокращения риска и наверно все будем думать над запуском в прод» · «меня интересует всегда просадка и риск ревард».

**G = set 2 with the brake** (half from a 4 % fall until under 2 %, a quarter from 7 % until under 3.5 %, `sitecount::brake::LAUNCH`), the same fixed 500 $: a second dealing of set 2's lots, no other pass. A column of `sets.tsv` with every number the others have; its bad case replays the brake inside every draw. **P0 = 0.7x without the brake, P1 = 1x with it**, and P0 with the brake, in the size plan's counter (`sizeplan one`, `read/plans-P.tsv`).

| mark | keep | drop |
|---|---|---|
| **G. the brake** - set 2 | largest fall and bad case <= 0.9 of set 2's, $ per $ of bad case >= 1.10 of set 2's, risk / reward not below by more than 0.10 | fall not smaller, or $ per $ of bad case below set 2's |

No lot sent smaller = «too few to say». G and the line P are read beside A alone and adopt nothing when A is not kept. **P:** P1 stays the launch plan if its $ is larger than P0's and its bad case not larger by more than 1 point of the peak; else P0 with the brake.

Seen days (measured; fall and bad case % of 500 $ for G and set 2, % of the deposit's peak for P0 / P1):

| | February - July | 1 October - 18 December |
|---|---|---|
| set 2: fall / risk-reward / $ (bad case) | 10.1 / 1.96 / 4 608 (10.0) | 9.5 / 2.12 / 1 477 (10.7) |
| **G** | **7.1 / 1.98 / 4 366 (7.2)** | **7.1 / 2.15 / 1 372 (7.5)** |
| lots sent smaller, a grid | 165 of 1 484 | 67 of 475 |
| P0 | 4.6 / 1.67 / 4 724 (6.0) | 4.9 / 2.00 / 1 644 (6.7) |
| P1 | 5.4 / 1.67 / 5 298 (5.9) | 5.0 / 2.03 / 2 223 (6.3) |
| P0 with the brake | 4.4 / 1.67 / 4 693 (5.0) | 4.6 / 1.99 / 1 571 (5.5) |
| switch-off line on G | not called | not called |

**The next lines, to «Trials of the brake», belong to the first text of G, at 4 ms; the text in the table above replaced it, its 7 ms spans stand in `prereg.md`.**

**Where the bars come from** (`alpha-look assembly --forward --widths`, `clean-2025/g-widths.tsv`; model): 200 histories of 166 days a range, each lot drawn alone from the range's set 2 (no memory), the same draw for the four grids, each history's bad case from 200 redraws of its own blocks.

| G / set 2, 5 / 50 / 90 % of histories | February - July | October - December |
|---|---|---|
| largest fall | 0.72 / 0.82 / 0.90 | 0.67 / 0.81 / 0.90 |
| bad case | 0.68 / 0.79 / 0.85 | 0.62 / 0.75 / 0.81 |
| $ | 0.94 / 0.96 / 0.97 | 0.92 / 0.95 / 0.97 |
| risk / reward, difference | -0.02 / 0.00 / +0.02 | -0.03 / 0.00 / +0.03 |
| keep / drop, of 100 | 92 / 0 | 89 / 2 |

With 3-day blocks in place of single lots (the seen memory kept inside a block): keep 100 / 94, drop 0 / 1. **A keep says the brake did its arithmetic on 2025, not that losses come together there**; the bars proposed for $ (0.85 / 0.75) never bit, so they were raised to 0.90 / 0.85.

**Trials of the brake:** five forms (a1 half from 4 %, a2 half from 6 %, a3 none from 4 %, a4 none from 6 %, the launch form a1 + a quarter from 7 %) and seven rows in the size plan's counter (0.7x, 0.7x braked, 0.6x, 1x, 1x braked, fixed 500 $ 1x plain and braked), all on seen days.

**Said of G, not a mark:** the lot at which the switch-off line would have called it, a grid (`read/switch-off.tsv`): from the 20th lot, won < 0.575 x lots - 13.6, or a fall over 7.5 % of 500 $; counted from the first lot and begun again every 300 lots.

On each set, no keep or drop, only what is said:
- **$ below the 2.5 % column:** 2025 is a weaker market for this rule than February - July; marks A - E still stand (they are differences). At 4 ms the column is 3 408 $, at 7 ms 2 303 $ (measured: draws on February - July's lots of each road).
- **Version 4's fall over 20 % of 500 $ (100 $):** outside every draw of February - July; the 5 $ at the stop is re-sized before money.
- **Version 4's risk / reward under 1.6** (at 4 ms every draw of February - July is above, at 7 ms 91 of 100): said first in the report.
- **Said too:** the ten worst lots the full deposit turned away, and version 4's fall with a deposit of 1 000 $ at the same sizes.
- **Longest losing run over 12:** outside February - July's 97.5 %; any stop-after-N rule of the robot is re-counted.
- **No book at the send.** Such an order is not refused and, in version 4 only, is not shrunk, so absent books favour version 4 over live. Mark A is also printed with every lot whose send had no picture of the book left out of both sets; a keep must hold both ways. A - E are also printed for 1 October - 11 December alone, with no mark of their own.

### The delay; row H is not read (29.12, before the word; H-633, H-636)

Owner: «нет задержку 4 мс не e2e. 4 мс только на постановку лимитки» · «ну давай сдеаем задержку 3 мс, что в целом тоже более менее реально» (В-396) · «ключевая задача — это убрать фиксированные 5%».

**The delay: both roads are read, 4 ms gives the word.** `MAIN=4`, `SECOND=7` in `srv.sh`; `--main-flight 4` in the reader. The 4 ms pass comes first, the 7 ms pass second, ~2.8 h each (model).

«4 ms gives the word. Beside the exchange (AWS Tokyo, 29.12, 571 596 prints in 13 minutes) the feed was late by 1.60 ms at the middle and an order took about 0.6 ms: a road of about 2.2 ms, inside 4 (measured by another run). 7 ms - the news as the Google recorder measured it in 2026 (3.3 | 3.7 ms at the middle, 4.4 - 4.5 on the two oldest days) and an order of 3 ms - is the hard row: every mark is printed there at its own bars and gives no word. The news of 2025 was not measured. After a fill the engine counts the news twice; this is on the hard side and the same in every set.»

The 7 ms pass is read after the 4 ms reading whatever that reading says, and changes no mark of it.

On the seen 7 ms lots, before the word: `--widths --flights 7`; every $ bar is set from it as said above; G / set 2 must lie inside the 5 - 95 % spans above; live's and the autumn's rows at 7 ms must be there. If G / set 2 falls outside them, the run waits for the critic. **Done 29.12** (measured, February - July | October - December): G / set 2 at 7 ms fall 0.61 | 0.78, bad case 0.53 | 0.73, $ 0.90 | 0.86, $ per $ of bad case 1.69 | 1.19 - all inside; the rows are there. At 4 ms, the main road: fall 0.70 | 0.75, bad case 0.72 | 0.70, $ 0.95 | 0.93, $ per $ of bad case 1.32 | 1.33, kept on both.

**Said first in the report, no mark:** the hard row. «At 7 ms the seen days earned 2 922 $ (February - July) and 832 $ (1 October - 18 December) with the brake, against 4 366 and 1 372 $ at 4 ms. 2025 was not read there before.»

**Row H.** Row H and the sticks S are not read here and no number of S on these days is opened. At 7 ms the seen days split (February - July keeps H, October - December drops it), so the mark would answer the length of the road. They are read once, on these same days, when the robot's own road has been timed at the moment of a blow: one cell of that road, marks written from its seen lots before. The reader keeps its row behind `SET` in `srv.sh` (0: no cell, no send, no number of S).

**The first milliseconds (said, decides nothing).** For A and G: the share of $ filled within 1 and 4 ms of the order's arrival, and the row with those fills missing (not dealt again into the places they free). The owner doubts such fills; **the 2025 tape cannot answer it**.

## What must be there

| what | state | source |
|---|---|---|
| ticks | held: 561 contracts, 28.06 - 11.12.2025, ~31 GB; 82 258 archive contract-days of 557 crypto names, 0 missing | `/data/tk901/tick-store`; `new-days/coverage.sh`, 479 s (measured) |
| names outside the contract table | 83 of the 557 (delisted or renamed: not checked); the engine takes them all | `/data/p42-tk621/universe/contracts.csv` |
| coin list by day | not built (needs prints). First stage after the word: `blow-list`, then contexts by `new-days/ctx_db.py` | the list rule above |
| minute bars (still line) | held: a file for all 557 names; the merged store starts 12.12.2024 (each coin's first day not checked) | `/data/bars/m42`, TK-899's card |
| vendor books | 7 199 of 8 209 asked hours present (87.7 %); by month 06 74 %, 07 79, 08 81, 09 86, 10 93, 11 98, 12 99.6; mean 1.53 MB an hour file | cryptohftdata, one-byte size requests: every 13th coin every day + every coin on 15.07 and 15.10; 935 s (measured) |
| old contracts' price filters | **missing:** no dated exchangeInfo of 2025 held. Not needed by the rule: the step is read from the prints | - |

**Missing books bias the result upward.** Without a book picture the order is not refused, the size is not shrunk. The exit's charge, the worst quarter, errs the other way. The pass prints the share of sends and lots with no book by month.

**Books to download (model):** August - September asked 1 823 coin-hours, fetched 4 198 raw hours, 32 446 MB, kept 125 MB, 777 s (measured). Scaled by days (x 2.74): ~11 500 hours, ~89 GB, ~35 min for the refusal books at one flight. The books of exits and sends come on top: their MB was not recorded, their stage took 481 s (~22 min scaled).

## Wall and disk

August - September's stages (61 days, 532 coins, one flight; measured), scaled by 2.74 (model):

| stage | measured, s | 167 days, s |
|---|---|---|
| list + contexts | 523 | 1 430 |
| engine | 425 | 1 160 |
| crossed list with its books | 936 | 2 560 |
| engine, second pass | 327 | 900 |
| stop news | 13 | 40 |
| books of exits and sends | 481 | 1 320 |
| walk | 424 | 1 160 |
| **4 ms** | | **~2.4 h** |
| **the second road, 7 ms** (all but list and contexts) | | **~2 h** |

Plus: reader build 19 min (measured), reading of the sets ~15 min (model: 14 min on February - July and October - December). **All: ~5 h (model, before the dry run; its 4 ms figure: «Prepared before the word», 4)**, more if the crossed list needs a third pass (+ ~15 min engine a flight). One engine at a time under the lock.

**Disk:** `/data` had 292 MB free at the critic's look on 28.12 (550 MB earlier that day, measured): free the space before the run; `/tmp` 20 GB free. The work of both flights fits `/tmp` (under 4 GB, model: post-only work of 181 days 1.3 GB a flight). `/tmp` is lost on reboot: the sealed lots and walk (~0.2 GB a flight, model) go to `/data` once space is freed (~45 GB may be). The 89 GB of vendor hours are read in memory, not stored.

**Two roads (29.12).** 4 ms first, then 7 ms: ~2.8 h each (model, as above).

| stage | under the engine lock |
|---|---|
| coin list (`blow-list`), engine passes 1 and 2 | yes, one at a time |
| coverage, crossed judge with its books, stop news, books, exit walk, health counts, reading | no: they run beside another run (3 cores, `CPUQuota=300%`) |

**Room in `/tmp` at the peak: ~1.2 GB (model):** the dry week's work with S was 51 MB (measured), x 23.7. With 6 GB free on 29.12 and the floor of 4 GB nothing has to go first.

## Prepared before the word (no 2025 day is opened by any of it)

0. Before the owner's word: a critic PASS on this page, then the immutable Chronicle pre-registration (`chron.py psec add P-42 --heading "… H-619 one reading of 29.06 - 11.12.2025 - written before the run" --body-file kb/task/TK-1125/clean-2025/prereg.md --prereg`; the coordinator adds it after the critic).
1. **Done** (28639cac1): `--tape-from <day> --owner-word "<words>"` on `alpha-wickentry` and `alpha-look`; without the word a day before 12.12.2025 is refused, without the flags every reading is as before. The still line's first day and the two date guards follow the same day.
2. **Done** (d7b02623f): `alpha-look assembly --clean [--health]` on one range: the frozen sets and columns, the marks printed both ways round the rules, the empty-book and open-lot rules, the health counts before any $. Gate on February - July: 2 117.61 / 4 607.77 / 4 686.54 / 3 852.62 / 4 630.49 $ for sets 1 - 5 (measured; BABYUSDT left out of this gate as the pages leave it). Empty book on February - July: BABYUSDT of 5 June alone, a short on a coin off the list, which no set takes. Tests: every mark's keep / drop / too few, the empty book, the 10 - 11 October cut, both guards.
3. **Done** (d7b02623f): `tools/p42/tk1125/clean-2025/srv.sh <from> <to> <work> <flight> <store> inputs|read [word]`. `inputs`: coverage, lists and contexts, engine pass 1, crossed list, pass 2 (a third only over a tenth), stop news, books, walk, seal (hashes), health counts, STOP; sealed inputs are not made again, the health counts may be. `read`: the seal checked, needs `<work>/health.pushed`, once. Both stages check `pins.md5` (engine, reader, script); `<work>` lies under `/tmp`; of the unopened days only 2025-06-28 .. 2025-12-11 is taken; a marker under `/root/tk1125-clean-2025/` is written before the reading and refuses a second start; 7 ms only after the 4 ms reading (at d7b02623f it was: 4 ms only after a 7 ms reading that dropped A).
4. **Done**, dry run on 1 - 7 October 2026 with the pinned binaries and script (`/data/p42-tk599/tick-store`, srv `/tmp/tk1125-clean/dry2`): the 20 lot files and the walk are byte for byte those of the first dry run, whose lots equal the stored October lots of that week. No health fault; the health counts repeat from the seal. Refused as they should be: a 2025 day without the owner's word, a `<work>` outside `/tmp`. **Run again as 2025 will run** (020b9aa40's script, 5 - 7 October 2026): a store of links holding those three days alone, its own root, the real tick store hidden from the unit (`InaccessiblePaths`), empty `<work>`, the day's command, `inputs` then `read` to the printed marks. It found two silent default paths, both mended: the engine (`retune run`, `blow-list`) and the exit walk (`book walk --tape`) read `/data/p42-tk599/tick-store`, which holds nothing of 2025; a run with the real store visible would not have shown it. The same command on the real store: `marks`, `sets`, `open`, `turned-away`, `empty-book`, `gaps`, both lists and stop news are byte for byte the same; the health counts and some order rows differ, every differing timestamp on 5 October (measured) - the real store holds 4 October to warm it, the link store does not, as 27 June is not held in 2025 (28 June only warms). The final reader on the two seen ranges: the February - July gate holds, BABYUSDT of 5 June is the one empty-book lot there, October - December has none. Binaries: `pins.md5` (engine 648ef63d, reader b0a022b2).

   **29.12, again with column G and the two launch plans** (887f4b9aa's script, 1 - 7 October, the link store, real store hidden, empty `<work>`; measured): against the previous pinned script and binaries on the same store, the lots, the walk, `open`, `turned-away`, `empty-book`, the health counts and both lists are byte for byte; `sets.tsv`, `marks.tsv` and `health-sends.tsv` keep every old row first and add the G and count rows; `coverage/listed.txt` differs in line order and paths, the two warm files in their wall time. G there equals set 2 (166.14 $, no lot sent smaller of 45 a grid: a week is too short to brake), its mark reads Few; P0 89 $, P1 125 $; the switch-off line is not called. The new steps add the site feeds (25 s) and the plan counter. The first attempt printed P0 / P1 as zeros: a `sizeplan` built before its flight argument. It is rebuilt, and `read` now stops on a launch plan with no $. Binaries: `pins.md5` (engine 648ef63d, reader 8d0c27d3, `sizeplan` 8488f2da).

   | stage, 7 days, 3 cores | s (measured) |
   |---|---|
   | coverage / list + contexts | 90 / 37 |
   | engine pass 1 / crossed list with its books | 42 / 132 |
   | engine pass 2 / crossed again | 38 / 11 |
   | stop news / books / walk | 2 / 68 / 36 |
   | health counts / reading | 13 / 15 |
   | the reading on February - July (180 days, health + marks) | 485 |

   **The whole pass at 4 ms: ~2.8 h** (model: these stages x 23.7 days, coverage 480 s and the 180-day reading as measured); a third engine pass adds ~20 min.
**Health counts beside `health.tsv`** (`health-sends.tsv`): a FAULT where more than 1 in 100 of a grid's stops have no print at or past the stop (`gaps.tsv`), and where every vendor hour of a month is absent (nothing to check: never «ok»); `new-sends.txt` (the list, the second pass's new sends, the crossed share of sends; seen 0.5 - 0.7 %) is pushed with them. Sends before 01:30 UTC on 28 June warm their books 90 minutes back, into the vendor's hours of 27 June (`book warm --warm-min 90`); no file of the tick store of 27 June is held or read, and 28 June only warms.

   **29.12, at 7 ms with the sticks out** (measured; pins of this commit). Dry week 1 - 7 October, link store, real store hidden, empty `<work>`: `inputs` and `read` end clean, 402 - 409 lots walked a grid, no health fault; the reader rebuilt for the 4 ms gate alone prints all seven tables of `read/` byte for byte on the same work. The first tries stopped on two faults of ours, both mended: the 4 ms news cell was not judged in the crossed list at another delay, and `--gaps` did not walk the 7 ms cells once the sticks were out. A third was silent and is mended too: the reader did not load the 6 and 7 ms stop sales and would have kept the stored exit.

   **Seen days read again by this reader** (the stored 4 and 8 ms lots): February - July at 4 ms live / set 2 / G = 2 118 / 4 608 / 4 366 $, October - December G 1 372 $ (set 2 1 477); 8 ms, October - December: G 6.4 / 1.85 / 694 $, set 2 830 $, live 310 $ - the stored rows.

   **Live's and the autumn's rows at 7 ms** (section 10 of the critic): both are engine cell 3407, version 4 is 7107. The seen lots are made by the delay-tail pass on srv (H-636, `/tmp/tk1125-dt7`), not by this page's script; after its walk, `alpha-look assembly --clean --flights 7 --main-flight 7` and `--forward --widths --flights 7` read them. **Done 29.12:** the width check (bars above), G / set 2 inside its spans, live's and the autumn's rows. Seen marks at 4 ms, February - July | October - December: A keep | keep, B keep | keep, C keep | too few, D keep | keep, F drop | keep, E keep | keep, G keep | keep. At 7 ms: A keep | keep, B keep | keep, C too few | drop, D keep | keep, F drop | keep, E keep | keep, G keep | keep (seen days: the marks were chosen there, they prove nothing).
   **29.12, 4 ms as the main road** (measured; pins of this commit: reader 63bd2bcc, script `MAIN=4`, engine and `sizeplan` unchanged). Dry week 1 - 7 October at 4 ms, link store, real store hidden, empty `<work>`: `inputs` and `read` end clean. The dry week's 7 ms work read as the second road prints every mark, says no word, and its `sets`, `health`, `open` and `empty-book` tables are byte for byte the stored ones. February - July at 4 ms meets the gate's five rows. On the dry week every mark is too few or dropped.
5. After the word: inputs, one sealed pass at 4 ms, the health counts printed and pushed first (`clean-2025/prereg.md`, «Health first»), hashes pushed, then one reading of the marks above; then the same for 7 ms, its own `<work>`. No second pass of a flight after its $ are opened.

## The day's command and what can still stop it

One command a stage, scripts and pinned binaries on disk (`/root/tk1125-clean-2025/`, they survive a reboot; `bin/` holds the three pinned binaries - engine, reader, `sizeplan`; a copy of them lies on Sofia in `/opt/alpha-compute/tk1125-clean-bin/`, copied into `bin/` over the old ones before the run, `pins.md5` refuses any other):

```
git archive <pinned commit> tools/p42/tk1125/clean-2025 tools/p42/tk1125/new-days | ssh srv 'tar -x -C /root/tk1125-clean-2025'
systemd-run --unit=tk1125-clean-2025 --collect -p CPUQuota=300% -p MemoryMax=20G -p EnvironmentFile=/root/.chft.env bash -c 'BIN=/root/tk1125-clean-2025/bin bash /root/tk1125-clean-2025/tools/p42/tk1125/clean-2025/srv.sh 2025-06-28 2025-12-11 /tmp/tk1125-clean-2025 4 /data/tk901/tick-store inputs "<the owner's words>" > /root/tk1125-clean-2025/inputs.log 2>&1'
```
The same with `read` for `inputs` after `<work>/health.pushed` is written. The 7 ms road: the same two commands with `7` and `<work>` `/tmp/tk1125-clean-2025-7`, after the 4 ms reading.

The first price is read by `blow-list`. No $ reaches a screen before the reading: the engine's and the walk's money goes to files nobody opens, and a failed reader shows its error stream alone.

| what can stop | what is done, without a second look |
|---|---|
| anything before the seal: the engine, the lists, stop news, the walk, the lock, under 1 500 MB free for `<work>`, a vendor download | free or wait, then the same command and `<work>`: the inputs run again from the start, the books held are kept |
| coverage under 99 % of the archive's contract-days | the missing names are in `coverage/engine-missing.tsv`; the store is mended, `<work>` emptied, the same command |
| a fault of our code or script | repaired, pinned again, `<work>` emptied, the same command (allowed before the $ by «Health first») |
| a `FAULT` row in the health counts | as above; any other odd count is the market: named, the $ are opened |
| the health counts stop after the seal | the same command: the seal is checked and the counts alone are made again |
| reboot of srv before the reading (`/tmp` is lost) | the same command from an empty `<work>` |
| `read` refused: no `health.pushed`, other binaries or script, pins not the sealed ones | push the counts; run the pinned commit's script with `BIN=/root/tk1125-clean-2025/bin` |
| the reader fails after the marker, `<work>/read/marks.tsv` not written | `read.err` alone is looked at, `read.log` is not opened; the marker is removed and `read` run again on the same seal |
| the reader fails after `marks.tsv` (a later table is missing) | `read/` is moved aside unopened, the marker removed, `read` run again: `marks.tsv` must come out byte for byte the same |
| reboot after the marker and before `marks-main.tsv` is under `/root` | nobody saw a $: the marker is removed, both stages run again; the new `seal.sha256` is compared with the pushed one and a difference is said |
| `/` full (under 200 MB free on 28.12): the marker or a log cannot be written | the script stops before the reader, but can leave an EMPTY marker that refuses the next start: free space, remove `/root/tk1125-clean-2025/read-<flight>ms.started` by hand only if `<work>/read/marks.tsv` is not there, the same command |
| the plan counter (`sizeplan`) fails after `marks.tsv` | `plan.err` is looked at; `sizeplan one` alone is run again on the sealed `feeds/4` (the last line of the `read` stage); nothing else is repeated |
| the 7 ms road | its own `<work>`; it starts only after the 4 ms reading (`/root/tk1125-clean-2025/marks-main.tsv`) |
