# TK-1125 H-646: version 4's order at the room left while a small stick holds its coin

Owner: «выясни как удвоить прибыль без просадки или с малой просадкой» · «или приблизиться к удвоению» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии».

**Thesis (written before this page's numbers).** A stick that runs on into version 4's blow blocks a good order. Version 4's order cut to the room left while the stick holds the coin adds at least 5 % to C's $ on each range, at a largest fall no more than half a percent of the deposit higher.

**Seen before writing.** The critic counted both rows below on February - July and 1 October - 18 December, about ten forms in all (`docs/research/reviews/tk1125-critic-2026-12-31-lost-sticks.md` §2). Its replay held no unfilled orders and let a stick's later fill speak for it at version 4's send, so its figures are not these rows'.

## The rule, in the robot's words

C today: a stick holds its coin and side from its send; a version 4 signal on the same coin and side gets no order.

The new rule changes that one refusal. At the send of a version 4 order the robot knows its own orders: whether a stick of this coin and side is out (resting or filled), that stick's order in $ and its stop, and the room (500 $ less every $ held or resting).

- **A stick of this coin and side is out → version 4 is sent beside it**, at the smaller of its own order and the room left. All other orders: as today, whole or nothing.
- **The smallest order is 5 $.** Under it, no order.
- **The stick still rests unfilled:** the same. The stick is not cancelled; its $ are already in the room, so both filling keeps the deposit inside 500 $. The robot needs no fill report to decide.
- **The stick has filled:** the same. The room counts what is still held (a part sold frees its $).
- **The stick has the other side:** it does not hold version 4's side; as today.
- **Two lots of one coin and side**, each with its own take, stop and colour exit, each counted apart. A further stick on that coin and side is refused while either is out, as today.
- **Every** version 4 order sent while the stick is out is cut this way, not only the first.

## The two rows

C = `d4 life=40 caps=300 room=500 resting=on` (every sent order holds its room and coin, `robot-room.md`). 4 ms, launch brake, fixed 500 $ deposit, four grids / 4.

| row | key | version 4's order beside a stick |
|---|---|---|
| **A** «at the room left» | `beside=room` | min(own order, room left) |
| **B** «the pair risks no more than version 4 alone would» | `beside=pair` | min(own order, room left, (own order × own stop − stick's order × stick's stop) / own stop) |

`own order` is after the brake's share and the 500 $ a lot. `stick's order` is as sent while it rests; a filled one counts at the table's cut $ (cut by the thin book, known at the send, and by the prints of the second after the fill, not known), also after a part of it is sold. With every order at the $ sent B makes +310 | +177 | +191 $ over C, falls 7.83 | 5.80 | 6.50 % (the verifier's replay): the choice stays. A stop is a quarter of the blow measured at the order's send, at most 5 % (checked on one grid's 12 188 filled orders of February - July: 12 174 are a quarter, the other 14 are blows of 20 % and more stopped at 5 %), so B knows both at the send. B reads the blows from the engine's order lists.

## The reading, written before the numbers

A and B each **pass** if, on each of February - July, 1 October - 18 December and the 72 days (August, September, 19 - 29 December, one deposit): $ ≥ C + 5 % and largest fall ≤ C's + 0.5 % of the deposit.

**What the critic has seen already stands:** A fails by its fall on February - July, B by its $ there. So neither row can pass the rule as a whole, and nothing below re-words it. The page's own questions are **the 72 days**, **the stresses**, and **which of the two is read as an extra row beside C** on 2025 (after C's own reading) and on days from 30.12.

**Which of the two, written now:** among the rows whose $ are above C's on all three ranges with the fills of the first ms after the arrival missed: (1) the one that passes on the 72 days; (2) if both or neither do, the one whose largest fall rises less over C's (the largest rise of the three ranges). If neither row is above C so, none is read.

Also shown, not judged: 1 February - 29 December on one deposit, months, long and short.

## Stresses, C beside A and B

Fills of the first 1 ms after the arrival missed · as in life · 3 and 6 ms roads · stops at the market at once · the bad case · the ten best added lots out. A stress that drops fills cannot hold the unfilled orders (`resting=on` takes none of them), so those rows go with `resting` off, C's too; each table says which.

## Result (4 ms, `resting=on`; stored tables, no engine run)

**The thesis holds on 1 October - 18 December and on the 72 days and fails on February - July, by the fall; so neither row passes the rule. By the rule written above B is the row to read beside C.** On the 72 days A adds 338 $ (+17.3 %) at a fall of 6.41 % against C's 6.74, B adds 206 $ (+10.6 %) at 6.51. On February - July the added lots earn what C's earn per $ at risk (0.76 against 0.78); on 1 October - 18 December and the 72 days 1.6 | 1.7 times that (0.92 | 0.87 against 0.56 | 0.52).

Cells: largest fall % of 500 / risk-reward / $ / lots a grid. C is `robot-room.md`'s C (a) to the dollar. Full lines: `room-left/rows.tsv`.

| row | Feb - Jul | 1 Oct - 18 Dec | 72 days | 1 Feb - 29 Dec |
|---|---|---|---|---|
| C | 7.17 / 1.88 / 8 143 / 3 290 | 5.88 / 2.04 / 1 643 / 863 | 6.74 / 1.64 / 1 950 / 1 207 | 7.27 / 1.84 / 11 731 / 5 360 |
| A | 8.70 / 1.88 / 8 717 / 3 580 | 5.80 / 2.07 / 1 931 / 974 | 6.41 / 1.69 / 2 288 / 1 328 | 8.70 / 1.86 / 12 922 / 5 882 |
| B | 7.83 / 1.89 / 8 462 / 3 556 | 5.80 / 2.04 / 1 835 / 966 | 6.51 / 1.66 / 2 156 / 1 316 | 7.83 / 1.85 / 12 442 / 5 838 |

| row - C | February - July | 1 October - 18 December | 72 days | 1 February - 29 December |
|---|---|---|---|---|
| A, $ / fall | +574 (+7.0 %) / +1.53 | +289 (+17.6 %) / -0.08 | +338 (+17.3 %) / -0.33 | +1 191 (+10.2 %) / +1.43 |
| B, $ / fall | +319 (+3.9 %) / +0.66 | +192 (+11.7 %) / -0.08 | +206 (+10.6 %) / -0.23 | +711 (+6.1 %) / +0.56 |
| A passes | no (fall) | yes | yes | - |
| B passes | no ($ and fall) | yes | yes | - |

**Which of the two:** with the first 1 ms of fills missed both stay above C on all three (table below); both pass the 72 days; the largest rise of the fall over C is A +1.53, B +0.66. **B.** B keeps about 60 % of A's gain. A is printed beside B as a label, not registered. The deeper fall of both is TACUSDT, 11 July; without it C 6.99, A 7.40, B 7.08 %.

### Months (one deposit, 1 February - 29 December; fall % / risk-reward / $)

A and B make more than C in each of the 11 months.

| month | C | A | B |
|---|---|---|---|
| 02 | 4.64 / 1.64 / 361 | 4.64 / 1.63 / 419 | 4.64 / 1.59 / 391 |
| 03 | 5.43 / 1.98 / 683 | 5.43 / 1.94 / 766 | 5.43 / 1.94 / 736 |
| 04 | 6.99 / 1.75 / 1 993 | 7.40 / 1.79 / 2 171 | 6.95 / 1.79 / 2 100 |
| 05 | 3.46 / 1.92 / 1 645 | 4.17 / 1.89 / 1 724 | 3.82 / 1.90 / 1 696 |
| 06 | 3.56 / 2.06 / 2 302 | 4.16 / 2.03 / 2 407 | 3.89 / 2.05 / 2 366 |
| 07 | 7.17 / 1.89 / 1 147 | 8.70 / 1.89 / 1 218 | 7.83 / 1.92 / 1 162 |
| 08 | 5.91 / 1.68 / 1 262 | 6.39 / 1.71 / 1 373 | 6.22 / 1.71 / 1 322 |
| 09 | 6.74 / 1.61 / 500 | 6.27 / 1.68 / 693 | 6.45 / 1.59 / 617 |
| 10 | 5.84 / 2.20 / 904 | 5.66 / 2.25 / 1 056 | 5.17 / 2.22 / 1 025 |
| 11 | 4.16 / 2.17 / 426 | 4.01 / 2.21 / 552 | 4.01 / 2.14 / 496 |
| 12 | 5.80 / 1.62 / 508 | 5.80 / 1.65 / 541 | 5.80 / 1.66 / 531 |

The smaller fall on the 72 days is not protection: C's four grids there are 7.28, 6.13, 7.42 and 6.14.

### Long

| row | Feb - Jul | 1 Oct - 18 Dec | 72 days | 1 Feb - 29 Dec |
|---|---|---|---|---|
| C | 7.16 / 1.89 / 5 872 / 2 178 | 4.81 / 2.12 / 995 / 442 | 6.40 / 1.59 / 1 267 / 778 | 7.16 / 1.83 / 8 129 / 3 398 |
| A | 8.70 / 1.89 / 6 250 / 2 370 | 4.81 / 2.12 / 1 125 / 485 | 8.74 / 1.64 / 1 477 / 857 | 9.11 / 1.85 / 8 845 / 3 712 |
| B | 7.81 / 1.90 / 6 088 / 2 358 | 4.81 / 2.10 / 1 080 / 482 | 6.72 / 1.60 / 1 399 / 848 | 7.81 / 1.85 / 8 562 / 3 688 |

### Short

| row | Feb - Jul | 1 Oct - 18 Dec | 72 days | 1 Feb - 29 Dec |
|---|---|---|---|---|
| C | 6.98 / 1.84 / 2 272 / 1 112 | 5.98 / 1.93 / 648 / 421 | 8.16 / 1.75 / 683 / 428 | 8.16 / 1.84 / 3 602 / 1 962 |
| A | 7.23 / 1.84 / 2 467 / 1 210 | 5.23 / 1.99 / 807 / 489 | 7.59 / 1.82 / 811 / 471 | 7.59 / 1.86 / 4 076 / 2 170 |
| B | 6.62 / 1.84 / 2 374 / 1 198 | 5.23 / 1.96 / 755 / 484 | 7.92 / 1.77 / 758 / 468 | 7.92 / 1.84 / 3 880 / 2 150 |

On the 72 days the long side alone falls 8.74 % under A against C's 6.40; the two sides together fall less.

## Stresses

C: $ / largest fall %. A and B: $ over C / their own largest fall %. `resting` off except the line of the stops at once. Lines: `room-left/stress.tsv`.

| stress | February - July | 1 October - 18 December | 72 days |
|---|---|---|---|
| none, `resting` off | C 8 170 / 7.17; A +574 / 8.70; B +319 / 7.83 | C 1 701 / 5.88; A +316 / 5.80; B +181 / 5.80 | C 1 997 / 6.73; A +298 / 6.56; B +162 / 6.49 |
| first 1 ms of fills missed | C 6 918 / 7.21; A +314 / 8.70; B +191 / 7.93 | C 1 094 / 6.44; A +33 / 6.44; B +19 / 6.44 | C 1 447 / 6.74; A +76 / 6.74; B +32 / 6.74 |
| as in life, news + 0.6 | C 7 761 / 7.31; A +577 / 8.08; B +332 / 7.65 | C 1 762 / 5.94; A +286 / 5.93; B +158 / 5.91 | C 2 053 / 7.10; A +279 / 7.14; B not read |
| 3 ms road | C 9 199 / 7.16; A +692 / 7.37; B +411 / 7.41 | C 2 243 / 5.17; A +299 / 5.20; B +166 / 5.18 | C 2 643 / 6.39; A +328 / 6.23; B +167 / 6.14 |
| 6 ms road | C 6 514 / 7.32; A +568 / 7.26; B +288 / 7.30 | C 868 / 7.72; A +301 / 7.36; B +147 / 7.58 | C 903 / 13.52; A +194 / 15.95; B not read |
| stops at the market at once | C 7 092 / 8.11; A +627 / 7.76; B +326 / 7.41 | C 1 109 / 8.30; A +310 / 8.60; B +203 / 8.12 | C 1 504 / 10.43; A +213 / 10.20; B +47 / 10.65 |
| bad case fall %, the main rows | C 7.21; A 8.70; B 7.83 | C 5.88; A 5.80; B 5.80 | C 7.10; A 7.23; B 7.20 |
| the ten best added sticks out | C 8 143; A +453 (ten best 121 of 631); B +231 (ten best 88 of 359) | C 1 643; A +191 (ten best 98 of 290); B +124 (ten best 68 of 170) | C 1 950; A +245 (ten best 93 of 287); B +147 (ten best 59 of 158) |

- **The first 1 ms of fills:** A keeps +314 | +33 | +76 $ of +574 | +316 | +298 (`resting` off), B, the chosen row, +191 | +19 | +32 of +319 | +181 | +162. With the first 1 ms missed A's added lots go from 292 | 112 | 117 a grid to 129 | 13 | 26, B's from 266 | 103 | 107 to 118 | 10 | 23: a stick that did not fill does not hold the coin, and C sends version 4 by itself. The lots left pay as before.
- **3 and 6 ms roads, stops at once, as in life:** A and B add on every range that could be read. On the 72 days' 6 ms road C itself falls 13.52 % and A 15.95.
- **72 days, B at 6 ms and as in life: not read.** Their order lists hold the sends of 3 and 4 ms only, and B is sized by the blow.

## What carries the added lots (row A, 1 February - 29 December)

524 version 4 lots a grid beside a stick, 1 208 $ (the row's gain over C is 1 191 $). B: 478 lots, 687 $.

| the stick at version 4's send | A lots | A $ | B lots | B $ |
|---|---|---|---|---|
| resting, not filled yet | 174 | 396 | 153 | 210 |
| filled, version 4's price short of its stop | 90 | 167 | 78 | 78 |
| filled, version 4's price at or past its stop (the stop has fired) | 260 | 645 | 248 | 400 |

- **Months:** every month is plus, February 59 $ to April 198 $; December, 29 days of it, is the smallest (about 30 $).
- **Coins:** 139 of them, 27 in minus. The eight largest (AGT, AIN, BULLA, AKE, BTW, KOMA, BR, 龙虾) carry 403 $ of 1 208.
- **Ten best added sticks** (a coin and side, fills within 60 s): 131 $ of 1 208.

## What is known at a stick's send about the blow running on to 5 % (the critic's «next» 2)

**The blow at the stick's send says it.** «Ran on» = version 4 signalled while the stick was out. Row A, 1 February - 29 December, sticks a grid, list and still coins together:

| blow at the stick's send | sticks | ran on | share | $ of those that ran on | $ of the others |
|---|---|---|---|---|---|
| under 3.5 % | 1 138 | 103 | 9 % | -197 | +1 810 |
| 3.5 - 4 % | 964 | 183 | 19 % | -196 | +1 890 |
| 4 - 4.5 % | 693 | 227 | 33 % | +215 | +1 694 |
| 4.5 - 5 % | 534 | 336 | 63 % | +524 | +691 |

Every band makes money as a whole, so no band is left to drop on this. The border between losing and earning, 4 %, is arithmetic: 5 % / 1.25 = 4 %, under it a stick that runs on has passed its own stop. «Ran on» is known only afterwards; no rule in it.

## Run and gate

- `alpha-rows`, key `beside=off|room|pair` with `--blows DIR` (the engine's order lists); tests in `looks/lots`; scripts `tools/p42/tk1125/room-left/`. CI green.
- Rows without `beside=` are the bytes of the program before the key (1d43c3e5a): 679, 160 and 340 lines equal.
- The sent-orders tables of 4 ms were written again from the stored lists (47 503 | 16 954 | 20 896 | 2 066 orders, the counts of `robot-room.md`).

**Not checked:** the exchange's size step and smallest order of each coin for a cut order (only the 5 $ floor); two lots of one coin and side as one position on the exchange; 2025 (since read once, 31.12: B too few, `double-2025/result.md` §4); new days.
