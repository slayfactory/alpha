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

- All four ranges: every lot is among the sent orders, 0 lots on an unsent order, 0 with another fill. Version 4's filled sends = its lots: 6 046 | 1 987 | 2 774 | 220.
- **$ are not equal for part of the lots, by the reader's own book-size rule** (a lot is cut by the book behind its level, `riskset::money::scale`; never larger than the order, beyond rounding of the stored blow). February - July, $ of lots over $ of their orders (order and lot both capped at 500): sticks on list coins 0.752, version 4 on list coins 0.885, still sticks 0.977, version 4 on still coins 0.994. On list coins the cut is the book's, known at the send; on still coins it is the prints' of the second after the fill, which a robot does not know at the send. A filled lot therefore holds less than its order here: at most 21 $ of C on 1 October - 18 December (the verifier's measure).
- **One filled send without a lot**, in all four grids (February - July, list stick, LABUSDT short, arrival 1 780 595 997 188, order 625 $): the engine's walk has the lot, the reader's table has not. The one rule left that drops it is a book size of zero (by elimination, the book was not read for this).
- **What follows:** a filled order holds the reader's cut $ (as today). An unfilled order holds the engine's full $: the stored books cover filled lots only. Where a robot would have cut it, it holds more room here than the robot's order - **against C**, so a kept thesis stands and a failed one is re-read with this first.
- The read goes on with these two differences named; the rule's «stops» meant a difference with no name.

## Result (stored 4 ms lists and tables, no engine run)

**The thesis is false on 1 October - 18 December: C keeps 97.7 % of its $ there (1 663 of 1 701).** February - July 99.6 %. **C's rule is (a)**, by the rule above: it costs 0.4 % on February - July and 2.3 % on October - 18 December, not over 1 % on both.

Gate 2: with `resting` off the rows are byte-equal to master's program on all three sets (169, 41, 85 lines; `tools/p42/tk1125/robot-room/gate.sh`).

Cells: largest fall % of 500 / risk-reward / $ (share of the `off` $ kept). 4 ms, launch brake, four grids / 4. Tables with months: `robot-room/{seen,days72,year}.tsv`.

| row | February - July | 1 October - 18 December | 72 days, one deposit | 1 February - 29 December, one deposit |
|---|---|---|---|---|
| C off | 7.17 / 1.88 / 8 170 | 5.88 / 2.04 / 1 701 | 6.73 / 1.64 / 1 997 | 7.25 / 1.84 / 11 862 |
| C (a) | 7.17 / 1.88 / 8 139 (99.6 %) | 5.88 / 2.04 / 1 663 (97.7 %) | 6.74 / 1.64 / 1 956 (97.95 %) | 7.27 / 1.84 / 11 752 (99.1 %) |
| C (b) | 7.17 / 1.88 / 8 146 (99.7 %) | 5.88 / 2.04 / 1 663 (97.7 %) | 6.43 / 1.64 / 1 966 (98.5 %) | 7.20 / 1.84 / 11 770 (99.2 %) |
| version 4 off | 7.11 / 1.98 / 4 387 | 7.14 / 2.15 / 1 370 | 6.38 / 1.87 / 1 388 | 7.17 / 1.99 / 7 151 |
| version 4 (a) = (b) | 7.11 / 1.98 / 4 356 (99.3 %) | 7.14 / 2.15 / 1 328 (96.9 %) | 5.86 / 1.86 / 1 386 (99.8 %) | 7.17 / 1.99 / 7 070 (98.9 %) |

The 72 days: nothing is chosen on them.

**By month** ($, C off → (a) | version 4 off → (a); all on one deposit):

| month | C | version 4 |
|---|---|---|
| 02 | 346 → 346 | 271 → 271 |
| 03 | 702 → 683 | 485 → 475 |
| 04 | 1 993 → 1 993 | 1 201 → 1 201 |
| 05 | 1 654 → 1 645 | 834 → 831 |
| 06 | 2 315 → 2 312 | 1 061 → 1 043 |
| 07 | 1 147 → 1 147 | 523 → 523 |
| 08 | 1 260 → 1 259 | 732 → 723 |
| 09 | 498 → 484 | 518 → 515 |
| 10 | 951 → 913 | 790 → 754 |
| 11 | 429 → 433 | 417 → 417 |
| 12 (to 29) | 566 → 536 | 319 → 317 |

**What the deposit met, a grid** (refusals are all of them, with those the deposit refuses with `resting` off too; `filled | unfilled` = the refused order's own fate):

| range, row | version 4 signals on a resting stick | refused for room | refused for the coin | sticks cancelled |
|---|---|---|---|---|
| February - July, C (a) | 120 | 55 \| 88 | 293 \| 94 | - |
| February - July, C (b) | 120 | 78 \| 101 | 265 \| 81 | 5 |
| October - 18 December, C (a) | 64 | 85 \| 167 | 113 \| 34 | - |
| October - 18 December, C (b) | 64 | 90 \| 182 | 108 \| 18 | 0.8 |
| 72 days, C (a) | 58 | 173 \| 405 | 119 \| 34 | - |
| one deposit, February - 29 December, C (a) | 242 | 313 \| 657 | 526 \| 162 | - |

**The failed thesis re-read with the full-$ bias first** (`tools/p42/tk1125/robot-room/cut.sh`): every unfilled list order held at the book rule's mean cut (S 0.752, version 4 0.885). The C and version 4 rows of February - July and October - 18 December come out the same line for line; on the 72 days C (a) moves by 0.2 $. **The bias moves nothing: the failure stands.**

Where October's loss sits: version 4 alone loses as much (−42.6 $ against C's −38.3 $), 36 $ of it in October. Unfilled version 4 orders there a grid: 261 on still coins, 12 on list coins.

**Item 4, unfilled orders of still coins:** the stored lists hold them on all four ranges (still sticks sent | filled: February - July 9 609 | 3 380, August - September 4 283 | 1 504, October - 18 December 3 720 | 1 069, 19 - 29 December 524 | 66; four grids together). They are in the rows above; no engine pass is needed.

Not checked: the LABUSDT stick's book (its zero size is by elimination); no order's stay on the venue was measured, the «until when» times are the rule's.
