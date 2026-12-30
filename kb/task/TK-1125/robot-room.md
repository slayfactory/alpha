# TK-1125: C when every sent order holds its room and coin, as a robot must

Owner: «нужна максимальная правдоподобность движка» · «я сколько раз просил считать по вчера» · «меня интересует всегда просадка и риск ревард».

**Thesis (written before any number).** C's $ do not rest on knowing which order will fill: with every SENT order holding room and its coin and side, C keeps at least 98 % of its $ on each range. **False if on any range it keeps less.**

## The rule, written before the numbers

`alpha-rows`, key `resting=on` (default off; the present rows stay byte-equal). It goes with `judge=send` only.

- **Which orders:** every order sent by either stream, filled or not, on list coins and on still coins, taken from the engine's order lists at 4 ms (`blow-orders.tsv`, every row but `not sent`), put into the streams by the reader's own rules (the list's tick rule, the still line, the sticks' blow under 5 %). No rule of membership is written anew.
- **What it holds:** its $ (the order's $ at the brake's share of the send, under the stick's ceiling of 300 $ and the row's 500 $ a lot) of the room, and its coin and side as a lot of its stream does today.
- **Until when:** a filled order: as today. A stick not filled within its life: arrival + 40 ms. Version 4 not filled: arrival + 1 s on list coins, the end of its wave on still coins. Plus 4 ms, the cancel's way, on all three.
- **A version 4 signal while a stick of its coin and side still rests** (sent, not yet filled), key `rests=`:
  - **(a) `rests=refuse`:** version 4 is refused.
  - **(b) `rests=cancel`:** the stick is cancelled and version 4 goes at the send. A stick that fills within the cancel's way (4 ms after that send) fills all the same, and version 4 is refused. The cancelled stick's $ stay in the room until the cancel has arrived, so version 4 needs room beside them. A version 4 order that has no room cancels nothing. The refusal is read from a fill up to 4 ms after version 4's send; a robot would have sent both.
- **Which of the two is C's rule:** (a), unless it costs over 1 % of C's $ on both February - July and 1 October - 18 December.
- **Version 4 alone** is read the same way (its own unfilled orders hold room).

## What is read

C (`d4 life=40 caps=300 room=500`) and version 4 alone, each with `resting` off | on (a) | on (b): largest fall % of 500 / risk-reward / $ on February - July, 1 October - 18 December, the 72 days (August, September, 19 - 29 December), all on one deposit 1 February - 29 December, and by month. 4 ms, launch brake, fixed 500 $, four grids / 4. Beside: version 4 signals a grid that meet a resting stick, orders refused for room and for the coin. Nothing is chosen on the 72 days; 2025 is not read.

## Gate before a row is read

1. Every lot of the stored 4 ms tables is found among the classified sent orders (stream, grid, coin, side, arrival; fill and $ of the order equal), and every filled send that the reader would take is in the table. A difference stops the read and is named.
2. With `resting` off the rows are the lines of the present program, byte for byte.

## Gate 1 as measured (written before any row number)

- All four ranges: every lot is among the sent orders, 0 lots on an unsent order, 0 with another fill. Version 4's lots are all filled sends: 6 046 | 1 987 | 2 774 | 220 (February - July | October - 18 December | August - September | 19 - 29 December); a list order filled after its 1 s life is a sent order without a lot.
- **$ are not equal for part of the lots, by the reader's own book-size rule** (a lot is cut by the book behind its level, `riskset::money::scale`; never larger than the order, beyond rounding of the stored blow). February - July, $ of lots over $ of their orders (order and lot both capped at 500): sticks on list coins 0.752, version 4 on list coins 0.885, still sticks 0.977, version 4 on still coins 0.994. On list coins the cut is the book's, known at the send; on still coins it is the prints' of the second after the fill, which a robot does not know at the send. A filled lot therefore holds less than its order here: at most 21 $ of C on 1 October - 18 December (the verifier's measure).
- **One filled send without a lot**, in all four grids (February - July, list stick, LABUSDT short, arrival 1 780 595 997 188, order 625 $): the engine's walk has the lot, the reader's table has not. The one rule left that drops it is a book size of zero (by elimination, the book was not read for this).
- **What follows:** a filled order holds the reader's cut $ (as today). An unfilled order holds the engine's full $: the stored books cover filled lots only. Where a robot would have cut it, it holds more room here than the robot's order - **against C**, so a kept thesis stands and a failed one is re-read with this first.
- The read goes on with these two differences named; the rule's «stops» meant a difference with no name.

## The count: every order of the engine's list is in the table or named (four grids together)

The first tables (30.12) lacked 97 % of version 4's and 92 % of the list sticks' unfilled list orders: the lots' 1 s life was asked of an order's stay, so every unfilled list order whose wave outlived 1 s fell out (verifier, `docs/research/reviews/tk1125-verifier-2026-12-31-robot-room.md`). The writer of the tables now counts, for each cell, stream and list / still: **sent in the engine's list = in the table + left out under a named reason; a remainder stops the write.** All four ranges close (`sends/count.rs`).

| range | version 4 list: sent / in | version 4 still | stick list | stick still | in the table | left out, and why |
|---|---|---|---|---|---|---|
| February - July | 9 673 / 9 545 | 3 676 / 3 668 | 34 296 / 24 681 | 12 604 / 9 609 | 47 503 | 81 244: neither a list nor a still coin 67 690; blow 5 % and over 12 050; 1 February 1 504 |
| August - September | 4 229 / 4 229 | 2 026 / 2 026 | 13 816 / 10 358 | 5 729 / 4 283 | 20 896 | 28 474: neither 23 570; blow 4 904 |
| 1 October - 18 December | 3 526 / 3 526 | 1 510 / 1 510 | 11 334 / 8 198 | 4 877 / 3 720 | 16 954 | 35 226: neither 30 933; blow 4 293 |
| 19 - 29 December | 367 / 367 | 220 / 220 | 1 265 / 955 | 732 / 524 | 2 066 | 20 128: days before the range 17 471; neither 2 139; blow 518 |

Unfilled version 4 orders on list coins a grid are now the verifier's targets: 1 102.75 | 474.25 | 407.75 | 46.25.

## Result (stored 4 ms lists and tables, no engine run)

**The thesis is false: with every sent order holding its room and coin, C keeps 96.6 % of its $ on 1 October - 18 December (1 643 of 1 701) and 97.7 % on the 72 days (1 950 of 1 997).** February - July 99.7 %. **C's rule is (a)**, by the rule above: it costs 0.3 % on February - July and 3.4 % on October - 18 December, not over 1 % on both. This is the cost of the room. The refusal itself costs 0 $ on both ranges (the verifier's replay). C's falls and risk / reward barely move; version 4's fall on the 72 days goes from 6.38 to 5.86 %.

Gate 2: with `resting` off the rows of C and version 4 are the lines of the tables that were byte-equal to master's program (`tools/p42/tk1125/robot-room/gate.sh`): 168, 40 and 84 lines identical.

Cells: largest fall % of 500 / risk-reward / $ (share of the `off` $ kept). 4 ms, launch brake, four grids / 4. Tables with months: `robot-room/{seen,days72,year}.tsv`.

| row | February - July | 1 October - 18 December | 72 days, one deposit | 1 February - 29 December, one deposit |
|---|---|---|---|---|
| C off | 7.17 / 1.88 / 8 170 | 5.88 / 2.04 / 1 701 | 6.73 / 1.64 / 1 997 | 7.25 / 1.84 / 11 862 |
| C (a) | 7.17 / 1.88 / 8 143 (99.7 %) | 5.88 / 2.04 / 1 643 (96.6 %) | 6.74 / 1.64 / 1 950 (97.7 %) | 7.27 / 1.84 / 11 731 (98.9 %) |
| C (b) | 7.17 / 1.88 / 8 147 (99.7 %) | 5.88 / 2.04 / 1 646 (96.7 %) | 6.43 / 1.64 / 1 963 (98.3 %) | 7.20 / 1.84 / 11 750 (99.1 %) |
| version 4 off | 7.11 / 1.98 / 4 387 | 7.14 / 2.15 / 1 370 | 6.38 / 1.87 / 1 388 | 7.17 / 1.99 / 7 151 |
| version 4 (a) = (b) | 7.11 / 1.97 / 4 360 (99.4 %) | 7.14 / 2.15 / 1 317 (96.1 %) | 5.86 / 1.87 / 1 404 (101.1 %) | 7.17 / 1.99 / 7 082 (99.0 %) |

The 72 days: nothing is chosen on them.

**By month** ($, off → (a); all on one deposit):

| month | C | version 4 |
|---|---|---|
| 02 | 346 → 361 | 271 → 276 |
| 03 | 702 → 683 | 485 → 475 |
| 04 | 1 993 → 1 993 | 1 201 → 1 201 |
| 05 | 1 654 → 1 645 | 834 → 831 |
| 06 | 2 315 → 2 302 | 1 061 → 1 043 |
| 07 | 1 147 → 1 147 | 523 → 523 |
| 08 | 1 260 → 1 262 | 732 → 740 |
| 09 | 498 → 500 | 518 → 516 |
| 10 | 951 → 904 | 790 → 754 |
| 11 | 429 → 426 | 417 → 410 |
| 12 (to 29) | 566 → 508 | 319 → 314 |

**What the deposit met, a grid** (refusals are all of them, with those the deposit refuses with `resting` off too; `filled | unfilled` = the refused order's own fate):

| range, row | version 4 signals on a resting stick | refused for room | refused for the coin | sticks cancelled |
|---|---|---|---|---|
| February - July, C (a) | 142 | 57 \| 152 | 293 \| 239 | - |
| February - July, C (b) | 142 | 80 \| 179 | 265 \| 209 | 8 |
| October - 18 December, C (a) | 98 | 88 \| 201 | 113 \| 111 | - |
| October - 18 December, C (b) | 98 | 93 \| 234 | 108 \| 73 | 6.5 |
| 72 days, C (a) | 91 | 180 \| 536 | 119 \| 106 | - |
| one deposit, February - 29 December, C (a) | 331 | 325 \| 888 | 525 \| 456 | - |

**The failed thesis re-read with the full-$ bias first** (`tools/p42/tk1125/robot-room/cut.sh`): every unfilled list order held at the book rule's mean cut (S 0.752, version 4 0.885). On 1 October - 18 December C (a) gives 1 650 and version 4 1 324, **+7 $ each**; February - July the same (C (b) −5 $), the 72 days −0.4 $ for C. The bias moves something; **the thesis stays false (97.0 %).**

Where the loss of 1 October - 18 December sits: version 4 alone loses −53.5 $ against C's −58 $. Unfilled version 4 orders there a grid: 261 on still coins, 408 on list coins. With still coins' orders alone C is at 1 658 and version 4 at 1 328, with list orders alone at 1 686 and 1 359 (the verifier's replay).

**Item 4, unfilled orders of still coins:** the stored lists hold them on all four ranges (still sticks sent | filled: February - July 9 609 | 3 380, August - September 4 283 | 1 504, October - 18 December 3 720 | 1 069, 19 - 29 December 524 | 66; four grids together). They are in the rows above; no engine pass is needed.

Not checked: the LABUSDT stick's book (its zero size is by elimination); no order's stay on the venue was measured, the «until when» times are the rule's.
