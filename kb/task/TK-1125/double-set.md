# TK-1125 H-639: near twice version 4's profit from more small bets in one deposit (result, then the rules written before any $ of a new row)

**C (frozen): version 4 + the 3 - 5 % sticks, each stick's order at most 300 $ and living 40 ms, never more than 500 $ out.**
**Judged at the send, as a robot can: 8 170 | 1 701 $ (x 1.86 | x 1.24 of version 4) at a fall of 7.17 | 5.88 % on seen days.** At the fill, a replay's convention: 8 621 | 1 888 $ (x 1.98 | x 1.38), 7.17 | 5.80 %. On new days, 1 in 20 histories of 72 days falls over 8.6 % (critic, model, at the fill).

**The moment of the refusal** (verifier, `docs/research/reviews/tk1125-verifier-2026-12-30-double-join.md`): the room and «one lot a coin and side» are judged at the order's send, by what is open or already on its way; once sent an order is not taken back; orders of one ms go version 4, then the listed sticks, then the still ones. The tables hold filled orders only: the unfilled orders' hold on the room would take about 2 | 22 $ more from C (the verifier's estimate).

Owner: «выясни как удвоить прибыль без просадки или с малой просадкой» · «или приблизиться к удвоению» · «ты куда то не туда свернул. опять взлом системы за счет риска» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии».

The frame of `double.md` binds: ruler, twice (8 720 | 2 730 $) / near (7 415 | 2 320 $), small fall (largest 8.5 % or less and bad case 9 % or less), risk-reward 1.8, not risk in disguise, roads, stresses, days (February - July | 1 October - 18 December 2026, seen).

**Thesis.** The 3 - 5 % sticks fall on other minutes than version 4's, so more independent small bets carry near twice the $ at the ruler's fall. False if the plain larger order at the same bad case earns as much.

## Best working variant

**The cell to freeze is B with version 4's own room: every stick at most 300 $, its order lives 40 ms, 500 $ out at a time: 8 170 | 1 701 $ at the send (8 621 | 1 888 at the fill, a replay's convention); D4 40 ms, A and B beside it.**

Judged at the send (`double-set/send-rows.tsv`, filled orders only). C2 = C with version 4's order sent whatever its coin's stick does, the stick's $ counted in the 500 $ room; no pick between C and C2 here.

| 4 ms, at the send, FJ \| OD | $ | over version 4 | fall % | bad case % | per risk | fall % without the two bad coins | every stop at once, $ (x version 4 under it) | share of the gain that needs the limit at the stop |
|---|---|---|---|---|---|---|---|---|
| **C (frozen)** | **8 170 \| 1 701** | x 1.86 \| x 1.24 | 7.17 \| 5.88 | 7.21 \| 5.88 | 227 \| 58 | 6.03 \| 5.88 | 7 121 \| 1 125 (x 1.80 \| x 1.01) | 16 \| 95 % |
| C2 | 8 314 \| 1 735 | x 1.90 \| x 1.27 | 7.40 \| 5.80 | 7.40 \| 5.80 | 225 \| 60 | 6.10 \| 5.80 | 7 324 \| 1 207 (x 1.85 \| x 1.09) | 14 \| 73 % |
| version 4 | 4 387 \| 1 370 | - | 7.11 \| 7.14 | 7.34 \| 7.53 | 120 \| 36 | 5.88 \| 7.14 | 3 959 \| 1 109 | - |
| B | 8 130 \| 1 794 | x 1.85 \| x 1.31 | 7.62 \| 5.88 | 7.62 \| 5.84 | 213 \| 61 | 7.62 \| 5.88 | 7 090 \| 1 103 (x 1.79 \| x 0.99) | 16 \| 101 % |
| A | 8 772 \| 1 989 | x 2.00 \| x 1.45 | 8.81 \| 5.81 | 8.81 \| 6.44 | 199 \| 62 | 7.27 \| 5.81 | 7 496 \| 1 228 (x 1.89 \| x 1.11) | 19 \| 81 % |
| D4 40 ms | 9 674 \| 2 077 | x 2.21 \| x 1.52 | 10.35 \| 5.81 | 10.35 \| 6.83 | 187 \| 61 | 8.10 \| 5.81 | 8 126 \| 1 222 (x 2.05 \| x 1.10) | 21 \| 84 % |

With every stop sold at the market at once, C makes on October - December no more than version 4 does under the same (x 1.01).

At the fill, a replay's convention (the table as it stood): The critic's table (`docs/research/reviews/tk1125-critic-2026-12-30-double.md`), its figures re-read by `alpha-rows`, with D4 at 40 ms, A, B (items 11 - 12) and the line «every stop sold at the market at once»; C is the frozen one, first:

| 4 ms, FJ \| OD | $ | over version 4 | fall % | bad case % | per risk | fall % without the two bad coins | every stop at once, $ (x version 4 under it) | share of the gain that needs the limit at the stop |
|---|---|---|---|---|---|---|---|---|
| **C = every stick at most 300 $, lives 40 ms, 500 $ out at a time (frozen)** | **8 621 \| 1 888** | x 1.98 \| x 1.38 | 7.17 \| 5.80 | 7.18 \| 5.80 | 240 \| 65 | 6.04 \| 5.80 | 7 666 \| 1 374 (x 1.96 \| x 1.24) | 12 \| 48 % |
| version 4 | 4 362 \| 1 366 | - | 7.11 \| 7.14 | 7.34 \| 7.53 | 119 \| 36 | 5.74 \| 7.14 | 3 908 \| 1 104 | - |
| **D4 = d c without the coin brake** | **10 000 \| 2 077** | x 2.29 \| x 1.52 | 10.35 \| 7.87 | 10.35 \| 8.43 | 193 \| 49 | 8.10 \| 7.87 | 8 469 \| 1 271 (x 2.17 \| x 1.15) | 19 \| 77 % |
| f = the same + version 4's order x 2 | 10 687 \| 2 256 | x 2.45 \| x 1.65 | 10.35 \| 7.87 | 10.35 \| 8.61 | 207 \| 52 | 9.52 \| 7.87 | 8 975 \| 1 206 (x 2.30 \| x 1.09) | 20 \| 89 % |
| f, still sticks at most 250 $ | 9 862 \| 2 197 | x 2.26 \| x 1.61 | 9.01 \| 7.58 | 9.01 \| 8.61 | 219 \| 51 | not counted | 8 461 \| 1 301 (x 2.17 \| x 1.18) | 17 \| 76 % |
| D4, sticks live 40 ms | 10 134 \| 2 234 | x 2.32 \| x 1.64 | 10.35 \| 5.80 | 10.35 \| 6.16 | 196 \| 73 | 8.10 \| 5.80 | 8 578 \| 1 410 (x 2.20 \| x 1.28) | 19 \| 65 % |
| A = D4 40 ms, still sticks at most 250 $ | 9 213 \| 2 202 | x 2.11 \| x 1.61 | 8.61 \| 5.82 | 8.61 \| 6.16 | 214 \| 71 | 7.30 \| 5.82 | 7 956 \| 1 454 (x 2.04 \| x 1.32) | 17 \| 58 % |
| B = D4 40 ms, every stick at most 300 $ | 8 580 \| 1 974 | x 1.97 \| x 1.45 | 7.62 \| 5.80 | 7.63 \| 5.80 | 225 \| 68 | 7.62 \| 5.80 | 7 555 \| 1 376 (x 1.93 \| x 1.25) | 14 \| 55 % |

## Falls by month (4 ms)

**The new variant (D4, the columns below, at the fill) falls deeper than version 4 by over 2 points in two months, April (8.61 against 5.51 %) and July (10.35 against 7.11 %); in the other seven the difference is -0.2 ... +1.6 points. C's months are in «C, the frozen cell»: its deepest are July 7.17 and April 6.99 % at the send (6.58 at the fill).** Owner: «а что с просадкой» · «а по месяцам мне запрещено смотреть? или че».

Month by the entry, GMT+4. The fall is the largest inside the month, its top started anew at the month's first lot; the brake's state runs through the whole range. Four grids / 4. All columns, long and short: `double-set/months-4ms.tsv`.

| fall % of 500 | Feb | Mar | Apr | May | Jun | Jul | Oct | Nov | Dec 1-18 |
|---|---|---|---|---|---|---|---|---|---|
| version 4 | 4.86 | 5.08 | 5.51 | 4.54 | 4.64 | 7.11 | 5.68 | 3.57 | 7.14 |
| a SET no coin brake | 4.56 | 5.41 | 8.68 | 4.94 | 3.89 | 7.60 | 6.41 | 5.18 | 8.01 |
| D4 | 5.04 | 6.14 | 8.61 | 5.16 | 4.57 | 10.35 | 5.52 | 5.18 | 7.87 |
| f | 5.73 | 6.45 | 9.52 | 5.60 | 5.31 | 10.35 | 6.38 | 5.16 | 7.87 |
| D4 40 ms | 5.56 | 6.14 | 8.61 | 5.16 | 4.57 | 10.35 | 5.70 | 5.18 | 5.80 |

| fall $ | Feb | Mar | Apr | May | Jun | Jul | Oct | Nov | Dec 1-18 |
|---|---|---|---|---|---|---|---|---|---|
| version 4 | 24.3 | 25.4 | 27.5 | 22.7 | 23.2 | 35.5 | 28.4 | 17.8 | 35.7 |
| a SET no coin brake | 22.8 | 27.1 | 43.4 | 24.7 | 19.4 | 38.0 | 32.1 | 25.9 | 40.1 |
| D4 | 25.2 | 30.7 | 43.0 | 25.8 | 22.9 | 51.7 | 27.6 | 25.9 | 39.3 |
| f | 28.7 | 32.3 | 47.6 | 28.0 | 26.5 | 51.7 | 31.9 | 25.8 | 39.3 |
| D4 40 ms | 27.8 | 30.7 | 43.0 | 25.8 | 22.9 | 51.7 | 28.5 | 25.9 | 29.0 |

| $ (% of 500) | Feb | Mar | Apr | May | Jun | Jul | Oct | Nov | Dec 1-18 |
|---|---|---|---|---|---|---|---|---|---|
| version 4 | 271 (54) | 485 (97) | 1190 (238) | 824 (165) | 1057 (211) | 523 (105) | 775 (155) | 417 (83) | 174 (35) |
| a SET no coin brake | 384 (77) | 719 (144) | 1810 (362) | 1492 (298) | 2339 (468) | 1018 (204) | 1079 (216) | 501 (100) | 273 (55) |
| D4 | 442 (88) | 836 (167) | 2333 (467) | 2034 (407) | 2999 (600) | 1345 (269) | 1227 (245) | 569 (114) | 281 (56) |
| f | 409 (82) | 880 (176) | 2401 (480) | 2260 (452) | 3291 (658) | 1422 (284) | 1336 (267) | 617 (123) | 303 (60) |
| D4 40 ms | 449 (90) | 833 (166) | 2361 (472) | 2069 (414) | 3060 (612) | 1349 (270) | 1258 (252) | 603 (121) | 372 (74) |

| risk-reward \| lots \| won % | Feb | Mar | Apr | May | Jun | Jul | Oct | Nov | Dec 1-18 |
|---|---|---|---|---|---|---|---|---|---|
| version 4 | 1.75 \| 96 \| 61 | 2.15 \| 157 \| 61 | 1.85 \| 449 \| 61 | 1.84 \| 189 \| 73 | 2.06 \| 366 \| 63 | 2.12 \| 226 \| 56 | 2.38 \| 242 \| 57 | 2.56 \| 100 \| 66 | 1.45 \| 132 \| 56 |
| D4 | 1.61 \| 192 \| 60 | 1.87 \| 334 \| 61 | 1.72 \| 967 \| 63 | 1.93 \| 506 \| 74 | 2.15 \| 848 \| 68 | 1.95 \| 562 \| 60 | 2.19 \| 458 \| 55 | 2.10 \| 232 \| 55 | 1.49 \| 239 \| 54 |

| fall %, long \| short | Feb | Mar | Apr | May | Jun | Jul | Oct | Nov | Dec 1-18 |
|---|---|---|---|---|---|---|---|---|---|
| version 4 | 1.97 \| 4.45 | 3.68 \| 5.02 | 5.77 \| 4.22 | 3.25 \| 2.96 | 5.62 \| 3.22 | 6.96 \| 6.57 | 6.35 \| 5.23 | 1.98 \| 2.76 | 5.50 \| 3.27 |
| D4 | 2.81 \| 6.80 | 7.10 \| 5.12 | 7.43 \| 8.44 | 5.84 \| 2.96 | 3.76 \| 3.13 | 10.33 \| 4.45 | 5.50 \| 5.98 | 5.22 \| 6.99 | 6.86 \| 4.24 |
| f | 3.66 \| 5.88 | 7.99 \| 5.55 | 9.34 \| 8.44 | 5.89 \| 2.86 | 5.31 \| 4.78 | 10.33 \| 5.53 | 4.88 \| 6.82 | 5.22 \| 6.99 | 6.86 \| 4.38 |

## Result (30.12; the rules and cells below were written first)

This section and items 11 - 14 are the state before C was chosen, judged at the fill. All numbers measured on stored lots. FJ = February - July, OD = 1 October - 18 December 2026. $ on a 500 $ deposit; fall (largest) and bad case in % of 500 $. Target: twice 8 720 | 2 730, near 7 415 | 2 320.

**Best row: f = SET + still S in one deposit (1 000 $ room, no coin brake), version 4's orders x 2 while the fall is under 1 %. FJ 10 687 $ (x 2.45, over twice) | OD 2 255 $ (x 1.65, 97 % of near).** f was picked after seeing; the cell named before its $ is e: 10 525 | 2 134 $, x 2.41 | x 1.56, 92 % of near. No row is a find by the written rule: the fall on FJ is 10.35 % (small = 8.5 or less).

| 4 ms | $ FJ \| OD | fall % | bad case % | risk-reward | plain larger version 4 at the same bad case, $ | paired % |
|---|---|---|---|---|---|---|
| version 4 (ruler) | 4 362 \| 1 366 | 7.11 \| 7.14 | 7.34 \| 7.53 | 1.98 \| 2.15 | - | - |
| a SET | 7 775 \| 1 853 | 8.68 \| 8.01 | 8.68 \| 8.17 | 1.93 \| 2.00 | 5 720 \| 1 482 | 99.6 \| 90.5 |
| b SET + coin brake | 7 675 \| 1 721 | 8.68 \| 8.38 | 8.68 \| 8.29 | 1.94 \| 2.02 | 5 720 \| 1 470 | 99.6 \| 82.9 |
| c b + still S | 10 012 \| 1 825 | 10.35 \| 8.12 | 10.35 \| 8.50 | 1.92 \| 1.98 | 7 071 (not reached) \| 1 492 | 97.9 \| 84.2 |
| d b, room 1 000 $ | 7 617 \| 1 761 | 8.86 \| 8.38 | 8.86 \| 8.29 | 1.92 \| 2.01 | 5 544 \| 1 530 | 99.4 \| 80.2 |
| d c, room 1 000 $ | 9 929 \| 1 951 | 10.35 \| 8.12 | 10.35 \| 8.50 | 1.90 \| 2.00 | 6 466 \| 1 560 | 98.3 \| 87.4 |
| e d c + k 2 (named) | 10 525 \| 2 134 | 10.35 \| 8.12 | 10.35 \| 8.66 | 1.81 \| 2.02 | 5 053 \| 1 610 (walked) | 99.9 \| 96.7 |
| **f d c no coin brake + k 2** | **10 687 \| 2 255** | 10.35 \| 7.87 | 10.35 \| 8.61 | 1.80 \| 2.00 | 5 053 \| 1 628 (walked) | 99.9 \| 96.5 |
| h d c no coin brake + k 1.5 | 10 593 \| 2 193 | 10.35 \| 7.87 | 10.35 \| 8.46 | 1.84 \| 1.98 | 5 053 \| 1 673 (walked) | 99.9 \| 80.0 |

**Why it pays.** The sticks add lots on other coins and minutes: about 3 300 lots a grid taken on FJ (870 on OD) against version 4's 1 480 (475), at a risk-reward of 1.8 - 2.0. The larger order near the top adds $; the fall stays only because TACUSDT's lot covers it. Without the two bad sticks (TACUSDT, PIEVERSEUSDT) d c without the coin brake falls 8.10 % on FJ and f 9.52 %: FIOUSDT, version 4's own long, doubled to 497 $, -30.1 $ (critic): e - d c = +596 | +183 $ (bad case on OD 8.50 -> 8.66). It gives twice on FJ, not near twice on OD (e 92 %, f 97 %).

**The caveat that changes the decision.** The fall on FJ is not small: 10.35 % (3 ms 10.12; as in life bad case 10.95 - 11.40 against version 4's 8.1 - 8.7). On OD the won fast fills carry it: f is level with version 4 at 48 % of them missed (per $ of bad case at about 43 %; critic), at half it makes 635 against 657 $. FJ stays above at any share.

**Parts.** The coin's own brake costs $ here (d c 9 929 | 1 951 with, 10 000 | 2 077 without). The 1 000 $ room is hardly used (over 500 $ for 0.3 % of FJ's time, 1.6 % of OD's): b -58 | +40 $, c -83 | +126 $, and it is what lets version 4's own still longs of 13 May in together: 11.84 % of fall with every stop at the market against 7.7 - 9.0 at 500 $. The larger order, with the 500 $ ceiling, adds +417 | +279 $ on version 4 alone and +596 | +183 $ inside d c (H-640, without the ceiling, on version 4: +929 | +359).

**What to try next.** Judge f and a on new days. Measure live, at the smallest order, how many of the won fills inside 4 ms we really get: half of them missed puts f behind version 4 on OD. Every first-ms fill missed does not: 1 367 against 702 $, x 1.95.

### Other roads, $ (bad case %)

| row | FJ 3 ms | FJ life 0.6 | FJ life 1.5 | OD 3 ms | OD life 0.6 | OD life 1.5 |
|---|---|---|---|---|---|---|
| version 4 | 4 940 (6.5) | 4 229 (8.1) | 3 808 (8.7) | 1 679 (6.0) | 1 389 (7.5) | 1 197 (7.8) |
| a SET | 8 978 (8.6) | 7 426 (9.3) | 6 588 (9.5) | 2 614 (6.9) | 1 974 (8.0) | 1 539 (8.3) |
| c b + still S | 11 511 (10.1) | 9 487 (11.4) | 8 360 (11.0) | 2 602 (7.5) | 1 982 (8.4) | 1 560 (8.6) |
| d c | 11 474 (10.1) | 9 411 (11.4) | 8 294 (11.0) | 2 754 (7.5) | 2 094 (8.4) | 1 657 (8.6) |
| e | 12 323 (10.1) | 10 054 (11.4) | 8 815 (11.0) | 3 002 (7.6) | 2 214 (8.6) | 1 734 (8.7) |
| f | 12 540 (10.1) | 10 229 (11.4) | 8 938 (11.0) | 3 170 (7.4) | 2 393 (8.5) | 1 865 (8.7) |
| f / version 4 on the road | x 2.54 | x 2.42 | x 2.35 | x 1.89 | x 1.72 | x 1.56 |

The road the owner set on 29.12, news + 3 ms for the order (`small-sticks.md`), is not in this table. OD there (critic, 24 - 40 draws): version 4 951, d c without the coin brake 1 223, f 1 272 $ (x 1.34, bad case 8.3 / 9.0 / 9.3 %); every order at 6 ms 840 / 1 069 / 1 104, at 8 ms 685 / 628 / 660: f pays on OD to about 7 ms. February - July there: not counted for the still sticks.

### Stresses at 4 ms, $ (fall % | bad case %)

| row | FJ first ms missed | FJ half of fast winners missed | OD first ms missed | OD half of fast winners missed |
|---|---|---|---|---|
| version 4 | 3 437 (7.6 \| 8.5) | 2 332 (7.8 \| 8.7) | 702 (5.0 \| 6.2) | 657 (8.2 \| 8.2) |
| a SET | 6 429 (6.9 \| 7.1) | 4 033 (9.1 \| 9.6) | 1 055 (6.8 \| 8.2) | 543 (8.5 \| 9.5) |
| d c | 8 303 (10.0 \| 10.0) | 4 989 (11.2 \| 11.7) | 1 289 (6.8 \| 7.9) | 562 (9.2 \| 10.0) |
| f | 9 050 (10.0 \| 10.0) | 5 224 (11.1 \| 11.8) | 1 367 (7.2 \| 8.2) | 635 (9.0 \| 9.9) |

Every stop sold at the market at once, no limit at the stop (`stop=now`): version 4 3 908 | 1 104 $, f 8 975 | 1 206, x 2.30 | x 1.09, risk-reward 1.50 | 1.39. On OD **89 %** of f's gain needs that limit to fill, on FJ 20 %. (The critic's 9 073 | 1 411 had left version 4's doubled orders on their limit.)

Without TACUSDT and POWERUSDT: version 4 4 308 | 1 347 $, SET 7 643 | 1 835 $ (fall 8.68 | 6.41).

### Months, f against version 4 (4 ms), $ (% of 500)

| month | f all | f long | f short | version 4 all | v4 long | v4 short |
|---|---|---|---|---|---|---|
| Feb | 409 (82) | 292 (58) | 117 (23) | 271 (54) | 183 (37) | 89 (18) |
| Mar | 880 (176) | 558 (112) | 322 (64) | 485 (97) | 320 (64) | 165 (33) |
| Apr | 2 401 (480) | 1 736 (347) | 665 (133) | 1 190 (238) | 719 (144) | 471 (94) |
| May | 2 260 (452) | 1 803 (361) | 457 (91) | 824 (165) | 630 (126) | 194 (39) |
| Jun | 3 291 (658) | 2 284 (457) | 1 007 (201) | 1 057 (211) | 686 (137) | 370 (74) |
| Jul | 1 446 (289) | 1 087 (217) | 359 (72) | 535 (107) | 359 (72) | 176 (35) |
| Oct | 1 336 (267) | 884 (177) | 453 (91) | 775 (155) | 490 (98) | 285 (57) |
| Nov | 617 (123) | 285 (57) | 332 (66) | 417 (83) | 211 (42) | 206 (41) |
| Dec 1-18 | 303 (61) | 185 (37) | 117 (23) | 174 (35) | 104 (21) | 70 (14) |

Worst lot -46.3 | -22.2 $ (version 4 -20.6 | -15.7), longest losing run 11 | 8 (8 | 10). Without the ten best sticks f makes 10 362 | 1 966 $, without the best coin 10 216 | 1 936 $.

### Item 6: what makes the fall, a list

- **FJ, c's 10.35 %** = 51.7 $ a grid, 10.07 11:22 - 11.07 15:15 (GMT+4). One lot is 46.3 of it: **TACUSDT long, c, 482 $, stop 0.99 %, filled 11.07 02:26, -46.3 $**, sold about 8.6 % of the entry past its stop. The rest: 7 - 11 small lots, -10 ... -14 $ against +5 ... +8 $.
- Without that stick (label only): c 10 134 $, fall 8.61, bad case 8.61; d c 10 052 $, 8.61 / 8.61.
- **OD, c's 8.12 %** (06.12 - 11.12) is no single lot: three of version 4's lose 6.6 - 8.4 $, 23 small ones 56 $ against 36 $ won. Without the worst stick (AINUSDT short, -22.2 $): c 1 858 $, d c 1 984 $, fall unchanged.
- **Stick lots a grid losing over 25 $ (5 %):** FJ 2.00 of about 2 040 at 4 and 3 ms (-88 | -82 $), 1.77 as in life 0.6, 1.63 at 1.5; OD none on any road. OD's none in 493 is chance: at FJ's rate (1 in 1 000) half a lot was due. Planted at 0.8 in 1 000, 9.6 % of the order, the bad case is 12.3 | 11.7 % for f and 11.9 | 11.5 for d c (critic, model).
- The two are PIEVERSEUSDT short (S, 20.04 09:00, 406 $, stop 1.18 %, -42.2 $, about 9.2 % past the stop) and the TACUSDT lot.
- **Nothing known before the send marks them.** $ in the book behind the stop: 149 716 and 22 743 against 10 737 / 34 498 / 132 810 (10th / median / 90th of all stick lots). Stop in price steps: 180 and 42 against 27 / 131 / 449. Order: 406 and 482 $ against 158 / 438 / 500. The spread at the send is not stored. Both were sold after the limit's 100 ms at the stop: at the market at once -24.1 and -11.6 $. Selling every stick at once is no cure: BTWUSDT would lose 45.2, ROBOUSDT 37.9, f 9 633 | 1 502 $.

**Limits.** OD chose S's 3 % and 20 ms, the -8 $ over 4 h was found on both ranges: neither range is clean; FJ is one sample of one bad stick. Our orders' effect on the tape is not seen; a lot with no book picture (201 of 6 046 version 4 lots on FJ, 19 of 1 987 OD) is priced at the stored price at any size. The stored-price twin assumes any size fills; the walked twin cannot grow past the book. "No ceiling" (as H-640) gives e 10 664 | 2 056 $; version 4 + k 2 with no ceiling 5 145 | 1 723 $ (H-640: 5 291 | 1 725, admission by version 4's size there). The still 10 % was found on 5 % sticks with both ranges seen, x 2 under 1 % on each range, f over e after seeing. With every number taken from the other range f is x 2.47 | x 1.59 (critic). 34 | 36 % of the still sticks' orders are over a tenth of the $ printed past our price; held to a tenth, f makes 9 122 | 1 993 $.

**Files** (`double-set/`): `rows-*.tsv` rows a - d, `join/` items 6 - 8 (`join-rows`, `join-roads`, `join-stress`, `item6`, `item6-rows`; in `item6` the sale price and way-out columns are empty, the figure past the stop is derived from $ and order). Reader `looks/src/assembly/rows/sticks/double.rs`, glue `tools/p42/tk1125/double-set/`. Lots, lists, quotes and logs: `box:offload-srv-2026-12-28/tk1125-double-set-lots.tar.zst` (138 MB, read back equal); my scratch on srv is deleted.

**Deviations.** The engine ran four cells the brief did not name (3504 as the gate, 3506 / 3508 for as-in-life, 3703 = S at 3 ms); c needed no cell at 4 ms. The February - July news gate differs from H-633's lots by one OPGUSDT short a grid: its list holds the refusal H-633's second pass found and never applied; the 4 ms rows of both readings are equal to the $.

## Item 9: what the ceiling gives (30.12; the rule is below)

**An insurance, not a find.** On February - July a ceiling of 250 $ takes f from 10.35 % to **8.23 %** of fall for **1 901 $** (10 687 -> 8 786, still x 2.01 of version 4): **897 $ per point of fall**, 130 $ per $ of the worst lot (-46.3 -> -31.7). A ceiling of 300 $ pays 1 363 $ for 1.77 points (**770 $ per point**, 93 $ per $ of the worst lot) and stops at 8.58 %, above 8.5. **The fall under 8.5 % is reached with a ceiling chosen on this same range** (300 $ was chosen on February - July in `double-gas.md`, the lot it cuts was known). **October - December needs no insurance:** 250 $ pays **302 $ for 0.03 point** of fall (2 255 -> 1 953; 7.87 -> 7.84), 300 $ pays 238 $ for 0.12 point; only its bad case falls (8.61 -> 8.14 and 8.18). Both autumn rows are under near twice (2 320 $), as f is.

4 ms, $ 500 a grid, four grids / 4; fall | bad case in %; paired = share of redraws with more $ than the plain larger version 4.

| range, row | $ | over version 4 | fall | bad case | per risk | risk-reward | won % | lots | worst lot $ | without ten sticks | without best coin | paired |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| FJ f | 10 687 | x 2.45 | 10.35 | 10.35 | 207 | 1.80 | 65.1 | 3407 | -46.3 | - | - | - |
| FJ 300 $ | 9 324 | x 2.14 | 8.58 | 8.58 | 217 | 1.77 | 65.1 | 3408 | -31.7 | 9 001 | 8 923 | 100 |
| FJ 250 $ | 8 786 | x 2.01 | 8.23 | 8.23 | 213 | 1.76 | 65.1 | 3412 | -31.7 | 8 471 | 8 414 | 100 |
| OD f | 2 255 | x 1.65 | 7.87 | 8.61 | 52 | 2.00 | 55.0 | 928 | -22.2 | - | - | - |
| OD 300 $ | 2 017 | x 1.48 | 7.75 | 8.14 | 50 | 2.06 | 54.7 | 934 | -16.8 | 1 742 | 1 766 | 97.0 |
| OD 250 $ | 1 953 | x 1.43 | 7.84 | 8.18 | 48 | 2.07 | 54.8 | 936 | -14.0 | 1 683 | 1 726 | 93.8 |

The critic's row with the ceiling on the still sticks only (250 $: 9 698 | 2 161 at 9.01 | 7.54 %) costs 738 $ per point on February - July and does not reach 8.5 %; this reader did not run it.

Long / short, $ (fall %), 4 ms:

| row | FJ long | FJ short | OD long | OD short |
|---|---|---|---|---|
| f | 7 760 (10.33) | 2 926 (8.44) | 1 354 (6.86) | 902 (6.99) |
| 300 $ | 6 606 (8.39) | 2 718 (6.34) | 1 182 (7.14) | 835 (6.82) |
| 250 $ | 6 178 (8.04) | 2 609 (5.77) | 1 163 (7.16) | 790 (6.82) |

The plain larger version 4 at the same bad case, 4 ms: FJ 5 335 (walked 4 748) beside 300 $, 5 023 (4 695) beside 250 $; OD 1 506 (1 519) and 1 512 (1 530).

Other roads, $ (fall % | bad case %):

| road | version 4 | f | 300 $ | 250 $ |
|---|---|---|---|---|
| FJ 3 ms | 4 940 (6.03 \| 6.52) | 12 540 (10.12 \| 10.12) | 10 900 (8.21 \| 8.21) | 10 284 (8.23 \| 8.23) |
| FJ as in life, news + 0.6 | 4 229 (7.29 \| 8.08) | 10 229 (10.11 \| 11.40) | 8 955 (8.65 \| 9.82) | 8 463 (8.45 \| 9.82) |
| FJ as in life, news + 1.5 | 3 808 (7.69 \| 8.68) | 8 938 (10.00 \| 10.95) | 7 873 (8.91 \| 10.35) | 7 446 (8.68 \| 10.35) |
| OD 3 ms | 1 679 (4.95 \| 6.00) | 3 170 (7.00 \| 7.39) | 2 788 (7.06 \| 7.33) | 2 673 (6.99 \| 7.35) |

- On the as-in-life roads of February - July the ceiling rows are **not** under the limits: bad case 9.82 - 10.35 % (over 9), and at 300 $ and at news + 1.5 the fall is over 8.5 %. The worst lot there stays -46.8 $ with either ceiling: not a capped stick.
- The autumn's as-in-life rows of the ceiling are not written here: they come from the new program (`bin/alpha-rows.93ef1d7aa`, `fast-rows.md`).

Stresses at 4 ms, $ (fall % | bad case %):

| row | FJ first-ms fills missed | FJ half of fast winners missed | OD first-ms | OD half fast |
|---|---|---|---|---|
| version 4 | 3 437 (7.61 \| 8.47) | 2 332 (7.83 \| 8.67) | 702 (5.01 \| 6.20) | 657 (8.18 \| 8.18) |
| f | 9 050 (9.99 \| 9.99) | 5 224 (11.07 \| 11.75) | 1 367 (7.21 \| 8.24) | 635 (8.95 \| 9.85) |
| 300 $ | 7 885 (8.15 \| 9.05) | 4 733 (8.83 \| 9.23) | 1 149 (6.83 \| 8.11) | 650 (8.81 \| 9.64) |
| 250 $ | 7 461 (8.42 \| 8.80) | 4 514 (8.58 \| 8.92) | 1 141 (6.74 \| 8.04) | 679 (8.83 \| 9.57) |

Months, $ (4 ms). The falls by month of the ceiling rows are not computed (the run's program predates the month column).

| row | Feb | Mar | Apr | May | Jun | Jul | Oct | Nov | Dec 1-18 |
|---|---|---|---|---|---|---|---|---|---|
| f | 409 | 880 | 2 401 | 2 260 | 3 291 | 1 446 | 1 336 | 617 | 303 |
| 300 $ | 366 | 823 | 2 117 | 1 933 | 2 774 | 1 312 | 1 164 | 589 | 264 |
| 250 $ | 359 | 782 | 1 972 | 1 820 | 2 579 | 1 274 | 1 105 | 570 | 278 |

Worst five lots, 4 ms ($; a lot once over the four grids):

- FJ 300 $: ALCHUSDT v4-still 07-03 -31.7, PIEVERSEUSDT S 04-20 -31.2, FIOUSDT v4-still 04-09 -30.1, TACUSDT c 07-11 -28.8, HEIUSDT v4 05-29 -26.7.
- FJ 250 $: ALCHUSDT -31.7, FIOUSDT -30.1, HEIUSDT -26.7, 龙虾USDT v4-still 06-25 -26.5, PIEVERSEUSDT -26.0.
- OD 300 $: AINUSDT S 10-30 -16.8, GTCUSDT v4 10-12 -12.8, IRYSUSDT v4 10-23 -11.8, AGTUSDT c 12-14 -11.3, EVAAUSDT v4-still 12-07 -10.7.
- OD 250 $: AINUSDT -14.0, GTCUSDT -12.8, CTRUSDT v4 10-20 -12.0, IRYSUSDT -11.8, EVAAUSDT -10.7.

Files: `double-set/cap/cap-{rows,roads,stress,worst}-{fj,oct}.tsv`. The October - December run was stopped after its 3 ms rows.

## C, the frozen cell (30.12; chosen by the critic's second reading, `docs/research/reviews/tk1125-critic-2026-12-30-double-2.md`)

`d4 life=40 caps=300 room=500`: version 4 + the 3 - 5 % sticks, each stick's order at most 300 $ and living 40 ms, never more than 500 $ out at a time, refused at the send. Program: `bin/alpha-rows.93ef1d7aa --extra`; with `judge=fill` it gives every earlier table of this page byte for byte but the printed name. Rows `tools/p42/tk1125/double-set/send.rows`, output `double-set/send-rows.tsv`. A count of the five rows at 4 ms written from the rule apart from the program gives the same $ to 0.1 and the same falls.

### At the send: every road and stress, FJ \| OD

| road or stress | C, $ | x version 4 there | fall % | bad case % | risk-reward | C2, $ | C2 fall % | C2 bad case % |
|---|---|---|---|---|---|---|---|---|
| 4 ms | 8 170 \| 1 701 | x 1.86 \| x 1.24 | 7.17 \| 5.88 | 7.21 \| 5.88 | 1.88 \| 2.04 | 8 314 \| 1 735 | 7.40 \| 5.80 | 7.40 \| 5.80 |
| 3 ms | 9 199 \| 2 243 | x 1.86 \| x 1.34 | 7.16 \| 5.17 | 7.16 \| 5.24 | 1.90 \| 2.19 | 9 360 \| 2 256 | 7.37 \| 5.18 | 7.37 \| 5.30 |
| 6 ms | 6 514 \| 868 | x 1.87 \| x 1.03 | 7.32 \| 7.72 | 7.80 \| 8.54 | 1.78 \| 1.87 | 6 677 \| 984 | 7.12 \| 7.22 | 7.68 \| 8.25 |
| 8 ms | 4 059 \| 624 | x 1.71 \| x 0.91 | 9.12 \| 7.69 | 9.53 \| 9.39 | 1.64 \| 1.83 | 4 164 \| 723 | 8.78 \| 7.38 | 9.13 \| 8.61 |
| as in life, news + 0.6 | 7 761 \| 1 762 | x 1.83 \| x 1.27 | 7.31 \| 5.94 | 7.85 \| 6.68 | 1.85 \| 2.07 | 7 876 \| 1 792 | 7.40 \| 5.94 | 7.94 \| 6.68 |
| as in life, news + 1.5 | 6 940 \| 1 423 | x 1.82 \| x 1.19 | 7.35 \| 6.31 | 7.98 \| 7.37 | 1.80 \| 1.99 | 7 062 \| 1 467 | 7.42 \| 6.31 | 8.08 \| 7.04 |
| as in life, news + 3 | 5 620 \| 1 031 | x 1.76 \| x 1.10 | 7.87 \| 6.72 | 8.55 \| 8.05 | 1.74 \| 1.92 | 5 742 \| 1 101 | 8.00 \| 6.70 | 8.71 \| 7.82 |
| first-ms fills missed | 6 918 \| 1 094 | x 2.01 \| x 1.57 | 7.21 \| 6.44 | 7.21 \| 7.53 | 1.90 \| 2.32 | 6 969 \| 1 105 | 7.21 \| 6.44 | 7.21 \| 7.53 |
| half of fast winners missed | 4 367 \| 617 | x 1.86 \| x 0.93 | 7.98 \| 7.61 | 8.53 \| 9.28 | 1.92 \| 2.08 | 4 449 \| 688 | 8.00 \| 7.14 | 8.85 \| 8.40 |
| every stop at once | 7 121 \| 1 125 | x 1.80 \| x 1.01 | 8.11 \| 8.34 | 8.44 \| 9.04 | 1.53 \| 1.45 | 7 324 \| 1 207 | 7.63 \| 9.30 | 8.10 \| 9.46 |

Without TACUSDT and PIEVERSEUSDT, at the send: 4 ms 8 270 \| 1 700 $ (fall 6.03 \| 5.88), 3 ms 9 276 \| 2 238 (5.97 \| 5.23), as in life + 0.6 / 1.5 / 3: 7 830 \| 1 760 (6.77 \| 5.94), 6 999 \| 1 422 (7.11 \| 6.31), 5 672 \| 1 030 (7.79 \| 6.72). 4 ms: lots a grid 3 297 \| 878, won 65.3 \| 54.6 %.

The other lines of the frame, 4 ms at the send:

| | longest losing run | $ without the ten best sticks | $ without the best coin | the most out, $ |
|---|---|---|---|---|
| C | 11 \| 9 | 7 954 \| 1 464 | 7 817 \| 1 506 | 495 \| 495 |
| C2 | 11 \| 10 | 8 105 \| 1 498 | 7 959 \| 1 534 | 498 \| 495 |
| version 4 | 8 \| 10 | 4 145 \| 1 131 | 4 200 \| 1 216 | 493 \| 454 |

No larger version 4 stands beside C: C's bad case (7.21 \| 5.88) is under version 4's own (7.34 \| 7.53). The paired share is not counted. Beside the sticks version 4 keeps 1 323 \| 401 of its 1 484 \| 475 lots a grid (the verifier, at the fill): the sticks take some of its lots away.

C by month at the send, 4 ms: the largest fall inside the month, % of 500 (in brackets the month's profit, $):

| side | Feb | Mar | Apr | May | Jun | Jul | Oct | Nov | Dec 1-18 |
|---|---|---|---|---|---|---|---|---|---|
| all | 4.64 (346) | 5.43 (702) | 6.99 (1 993) | 3.46 (1 654) | 3.56 (2 315) | 7.17 (1 147) | 5.84 (936) | 4.21 (429) | 5.80 (337) |
| long | 2.24 (252) | 4.74 (444) | 4.68 (1 404) | 4.48 (1 301) | 3.73 (1 595) | 7.16 (897) | 3.99 (659) | 3.98 (180) | 4.81 (211) |
| short | 6.44 (94) | 4.78 (259) | 6.98 (589) | 2.64 (353) | 2.87 (720) | 4.14 (250) | 5.98 (277) | 3.71 (248) | 2.91 (126) |

Whole range, $ (fall %), FJ \| OD: all 8 170 (7.17) \| 1 701 (5.88); long 5 893 (7.16) \| 1 051 (4.81); short 2 277 (6.98) \| 651 (5.98). The worst five lots are the same as at the fill (below).

### At the fill, a replay's convention: every road and stress, FJ \| OD

The critic's figures to the dollar (its separate replay: 8 618 | 1 886). Rows `tools/p42/tk1125/double-set/c.rows`, output `double-set/c-rows.tsv`.

| road or stress | $ | x version 4 there | fall % | bad case % | risk-reward |
|---|---|---|---|---|---|
| 4 ms | 8 621 \| 1 888 | x 1.98 \| x 1.38 | 7.17 \| 5.80 | 7.18 \| 5.80 | 1.89 \| 2.08 |
| 3 ms | 9 772 \| 2 483 | x 1.98 \| x 1.48 | 7.16 \| 5.17 | 7.16 \| 5.47 | 1.91 \| 2.22 |
| as in life, news + 0.6 | 8 211 \| 1 941 | x 1.94 \| x 1.40 | 7.33 \| 5.98 | 8.08 \| 6.68 | 1.86 \| 2.10 |
| as in life, news + 1.5 | 7 318 \| 1 570 | x 1.92 \| x 1.31 | 7.42 \| 6.32 | 8.33 \| 7.31 | 1.81 \| 2.03 |
| as in life, news + 3 | 5 894 \| 1 126 | x 1.86 \| x 1.21 | 7.93 \| 6.86 | 8.60 \| 8.02 | 1.74 \| 1.95 |
| first-ms fills missed | 7 210 \| 1 136 | x 2.10 \| x 1.62 | 7.21 \| 6.44 | 7.21 \| 7.54 | 1.90 \| 2.34 |
| half of fast winners missed | 4 612 \| 707 | x 1.98 \| x 1.08 | 8.01 \| 7.37 | 8.52 \| 8.81 | 1.92 \| 2.11 |
| every stop at once | 7 666 \| 1 374 | x 1.96 \| x 1.24 | 7.68 \| 7.71 | 7.90 \| 8.44 | 1.54 \| 1.53 |

Without TACUSDT and PIEVERSEUSDT, at the fill (the coins taken out whole, a label):

| road | $ | fall % |
|---|---|---|
| 4 ms | 8 694 \| 1 884 | 6.04 \| 5.80 |
| 3 ms | 9 831 \| 2 477 | 5.97 \| 5.23 |
| as in life, news + 0.6 | 8 264 \| 1 938 | 6.80 \| 5.98 |
| as in life, news + 1.5 | 7 365 \| 1 568 | 7.21 \| 6.32 |
| as in life, news + 3 | 5 939 \| 1 125 | 7.89 \| 6.86 |

4 ms: lots a grid 3418 \| 920, won 65.4 \| 55.0 %.

### C by month at the fill, 4 ms: the largest fall inside the month, % of 500 (in brackets the month's profit, $)

| side | Feb | Mar | Apr | May | Jun | Jul | Oct | Nov | Dec 1-18 |
|---|---|---|---|---|---|---|---|---|---|
| all | 4.64 (375) | 5.43 (764) | 6.58 (2 091) | 4.49 (1 714) | 4.45 (2 446) | 7.17 (1 218) | 5.54 (1 033) | 4.16 (512) | 5.80 (343) |
| long | 2.24 (270) | 4.74 (478) | 4.70 (1 461) | 4.00 (1 350) | 3.73 (1 674) | 7.16 (946) | 4.98 (666) | 4.02 (226) | 4.81 (230) |
| short | 6.44 (104) | 4.78 (286) | 6.25 (630) | 2.96 (364) | 3.13 (773) | 4.22 (272) | 5.23 (367) | 4.34 (286) | 4.00 (113) |

Whole range, $ (fall %):

| side | FJ | OD |
|---|---|---|
| all | 8 621 (7.17) | 1 888 (5.80) |
| long | 6 179 (7.16) | 1 122 (4.98) |
| short | 2 442 (6.48) | 766 (5.23) |

### C: the worst five lots, 4 ms

- FJ: PIEVERSEUSDT short 04-20 09:00 -31.2 $ (order 300 $); TACUSDT long 07-11 02:26 -28.8 $ (order 300 $); FIOUSDT long 04-09 10:00 -20.6 $ (order 343 $); TAUSDT long 07-04 22:02 -16.8 $ (order 300 $); ALCHUSDT long 07-03 21:23 -16.4 $ (order 259 $).
- OD: AINUSDT short 10-30 16:29 -16.8 $ (order 300 $); POWERUSDT long 12-10 21:26 -15.7 $ (order 310 $); AGTUSDT long 12-14 12:55 -11.3 $ (order 300 $); IRYSUSDT short 10-23 23:27 -10.3 $ (order 297 $); CVCUSDT long 12-18 11:00 -9.3 $ (order 265 $).

### C: the marks for new days (written by the critic before the days are seen; 4 ms)

The marks were written beside the figures at the fill; they compare C with version 4 under one convention, and a reading of them must name which. The 72 days (August, September, 19 - 29 December) are one sum, the fall the largest of the three pieces; 2025 = 29 June - 11 December, also with and without 10 - 11 October.

| word | 72 days | 2025 (166 days) |
|---|---|---|
| keep | at least x 1.2 and +150 $ over version 4, fall 10 % or less | at least x 1.2 and +350 $, fall 11 % or less |
| near | keep, and at least x 1.7 | the same |
| twice | keep, and at least x 2.0 | the same |
| no | under x 1.1, or the fall over 10 % | under x 1.1, or the fall over 11 % |
| between | too few days to say | too few days to say |

Version 4 under 300 $ in the 72 days: read the $ over it, not the ratio. The hard row is as in life, news + 3 ms: above version 4 in $.

## Items 11 - 14: H-642 and the joined rows (30.12; read by `alpha-rows`, the rule is below)

**Against the frame at 4 ms: A makes twice on February - July at 8.61 % of fall (0.11 over 8.5) and 2 202 $ on October - December (under near, 2 320); B makes near on February - July at 7.62 % and 1 974 $ on October - December (under near). Both fall less than version 4 on October - December (5.82 | 5.80 against 7.14 %). No pick here.** The fall to expect over 72 new days, 1 in 20: A 10.7 | 11.3, D4 40 ms 11.3 | 11.7, B 8.6 | 8.5 % (critic, model): A's fall is not small.

A = D4 with every stick living 40 ms and the still sticks at most 250 $; B = the same with every stick at most 300 $. Program: `bin/alpha-rows.93ef1d7aa` (`fast-rows.md`) with `judge=fill`, its gate passed (six cells equal). D4 at 40 ms is 10 134 $ by it (the critic had 10 154: 20 $ sits in the critic's reader, at 20 ms too). Rows file `tools/p42/tk1125/double-set/h642.rows`, output `double-set/h642-{rows,drop,fstill}.tsv`.

### H-642: the life of the sticks' order, 4 ms, $ (fall % FJ | OD)

| row | 20 ms | 30 ms (label) | 40 ms | 60 ms (label) |
|---|---|---|---|---|
| D4 | 10 000 \| 2 077 (10.35 \| 7.87) | 10 059 \| 2 116 (10.35 \| 7.87) | 10 134 \| 2 234 (10.35 \| 5.80) | 10 119 \| 2 263 (10.35 \| 5.80) |
| f | 10 687 \| 2 256 (10.35 \| 7.87) | 10 754 \| 2 286 (10.35 \| 7.87) | 10 824 \| 2 344 (10.35 \| 7.46) | 10 841 \| 2 372 (10.35 \| 7.46) |

October - December's 7.87 -> 5.80 % is two won lots, POWERUSDT 06.12 and IOTXUSDT 09.12, not the life.

### All roads: $ FJ \| OD; fall %; bad case %

| road | version 4 | D4 | D4 40 ms | f | f 40 ms | A | B |
|---|---|---|---|---|---|---|---|
| 4 ms | 4 362 \| 1 366; 7.11 \| 7.14; 7.34 \| 7.53 | 10 000 \| 2 077; 10.35 \| 7.87; 10.35 \| 8.43 | 10 134 \| 2 234; 10.35 \| 5.80; 10.35 \| 6.16 | 10 687 \| 2 256; 10.35 \| 7.87; 10.35 \| 8.61 | 10 824 \| 2 344; 10.35 \| 7.46; 10.35 \| 7.67 | 9 213 \| 2 202; 8.61 \| 5.82; 8.61 \| 6.16 | 8 580 \| 1 974; 7.62 \| 5.80; 7.63 \| 5.80 |
| 3 ms | 4 940 \| 1 679; 6.03 \| 4.95; 6.52 \| 6.00 | 11 522 \| 2 857; 10.12 \| 7.13; 10.12 \| 7.21 | 11 614 \| 2 992; 10.12 \| 6.15; 10.12 \| 6.22 | 12 540 \| 3 170; 10.12 \| 7.00; 10.12 \| 7.39 | 12 608 \| 3 290; 10.12 \| 6.78; 10.12 \| 6.78 | 10 533 \| 2 962; 8.57 \| 5.31; 8.57 \| 5.82 | 9 745 \| 2 596; 7.47 \| 5.17; 7.47 \| 5.47 |
| as in life, news + 0.6 | 4 229 \| 1 389; 7.29 \| 6.53; 8.08 \| 7.52 | 9 509 \| 2 211; 9.77 \| 7.36; 11.40 \| 8.19 | 9 603 \| 2 330; 9.77 \| 6.50; 11.40 \| 7.19 | 10 229 \| 2 393; 10.11 \| 7.50; 11.40 \| 8.46 | 10 333 \| 2 482; 10.11 \| 7.23; 11.40 \| 8.32 | 8 736 \| 2 295; 8.58 \| 6.25; 8.87 \| 6.89 | 8 165 \| 2 046; 7.67 \| 5.98; 8.23 \| 6.68 |
| as in life, news + 1.5 | 3 808 \| 1 197; 7.69 \| 7.01; 8.68 \| 7.84 | 8 376 \| 1 754; 9.34 \| 7.58; 10.95 \| 8.40 | 8 478 \| 1 857; 9.34 \| 6.81; 10.95 \| 7.61 | 8 938 \| 1 865; 10.00 \| 7.67; 10.95 \| 8.68 | 9 051 \| 1 932; 9.95 \| 7.54; 10.95 \| 8.52 | 7 750 \| 1 825; 8.54 \| 6.60; 9.00 \| 7.57 | 7 265 \| 1 662; 7.87 \| 6.32; 8.81 \| 7.30 |
| as in life, news + 3 | 3 169 \| 934; 8.31 \| 7.12; 9.52 \| 7.94 | 6 626 \| 1 238; 9.23 \| 7.47; 10.52 \| 8.57 | 6 723 \| 1 318; 9.20 \| 7.06; 10.50 \| 8.29 | 7 032 \| 1 272; 10.19 \| 7.65; 10.90 \| 8.91 | 7 149 \| 1 324; 10.07 \| 7.65; 10.83 \| 9.32 | 6 202 \| 1 290; 8.93 \| 7.04; 10.02 \| 8.31 | 5 843 \| 1 207; 8.24 \| 6.86; 9.27 \| 8.05 |

Times version 4 on the same road, FJ \| OD:

| road | D4 | D4 40 ms | f | f 40 ms | A | B |
|---|---|---|---|---|---|---|
| 4 ms | 2.29 \| 1.52 | 2.32 \| 1.64 | 2.45 \| 1.65 | 2.48 \| 1.72 | 2.11 \| 1.61 | 1.97 \| 1.45 |
| 3 ms | 2.33 \| 1.70 | 2.35 \| 1.78 | 2.54 \| 1.89 | 2.55 \| 1.96 | 2.13 \| 1.76 | 1.97 \| 1.55 |
| as in life, news + 0.6 | 2.25 \| 1.59 | 2.27 \| 1.68 | 2.42 \| 1.72 | 2.44 \| 1.79 | 2.07 \| 1.65 | 1.93 \| 1.47 |
| as in life, news + 1.5 | 2.20 \| 1.46 | 2.23 \| 1.55 | 2.35 \| 1.56 | 2.38 \| 1.61 | 2.04 \| 1.52 | 1.91 \| 1.39 |
| as in life, news + 3 | 2.09 \| 1.32 | 2.12 \| 1.41 | 2.22 \| 1.36 | 2.26 \| 1.42 | 1.96 \| 1.38 | 1.84 \| 1.29 |

### The lots that 40 ms adds (D4 40 ms against D4; lots a grid = mean of the four grids)

| road or stress | FJ | OD |
|---|---|---|
| 4 ms | 43.2 lots, +134 $ | 21.0 lots, +157 $ |
| 3 ms | 37.2 lots, +93 $ | 21.0 lots, +136 $ |
| as in life, news + 0.6 | 38.6 lots, +94 $ | 20.7 lots, +119 $ |
| as in life, news + 1.5 | 40.4 lots, +102 $ | 20.5 lots, +103 $ |
| as in life, news + 3 | 42.3 lots, +97 $ | 19.4 lots, +80 $ |
| first-ms fills missed | 43.2 lots, +129 $ | 20.3 lots, +167 $ |
| half of fast winners missed | 43.4 lots, +129 $ | 19.1 lots, +136 $ |
| every stop at once | 43.2 lots, +109 $ | 18.0 lots, +139 $ |

- The thesis's «false if» did not happen: the added $ are there on every road and under every stress; the roads and stresses share days and lots: one confirmation a range. The $ are small on February - July (about 1 % of D4), and October - December at 40 ms (2 234 $) is still under near.
- The lots of 21 - 40 ms earn 0.81 +- 0.23 | 1.60 +- 0.48 $ per 100 $ of order; the same days redrawn, above zero in 100 | 100 % at 4 ms (critic). The paired share against the larger version 4 is not counted.

### Stresses at 4 ms, $ (fall % FJ | OD | bad case % FJ | OD)

| stress | version 4 | D4 | D4 40 ms | f | f 40 ms | A | B |
|---|---|---|---|---|---|---|---|
| first-ms fills missed | 3 437 \| 702 (7.61 \| 5.01 \| bad 8.47 \| 6.20) | 8 424 \| 1 289 (9.99 \| 6.82 \| bad 9.99 \| 7.91) | 8 553 \| 1 456 (9.99 \| 6.82 \| bad 9.99 \| 7.90) | 9 050 \| 1 368 (9.99 \| 7.21 \| bad 9.99 \| 8.24) | 9 195 \| 1 541 (9.99 \| 7.21 \| bad 9.99 \| 8.10) | 7 700 \| 1 390 (7.13 \| 6.82 \| bad 7.81 \| 7.80) | 7 178 \| 1 238 (7.61 \| 6.44 \| bad 8.86 \| 7.56) |
| half of fast winners missed | 2 332 \| 657 (7.83 \| 8.18 \| bad 8.67 \| 8.18) | 5 054 \| 610 (11.03 \| 8.92 \| bad 11.69 \| 9.77) | 5 183 \| 746 (11.01 \| 7.78 \| bad 11.69 \| 9.26) | 5 224 \| 635 (11.07 \| 8.95 \| bad 11.75 \| 9.85) | 5 367 \| 759 (11.03 \| 7.93 \| bad 11.79 \| 9.32) | 4 833 \| 768 (8.94 \| 7.74 \| bad 9.50 \| 9.20) | 4 578 \| 765 (8.30 \| 7.41 \| bad 8.89 \| 8.93) |
| every stop at once | 3 908 \| 1 104 (7.61 \| 7.23 \| bad 8.32 \| 7.56) | 8 469 \| 1 271 (11.84 \| 10.20 \| bad 11.84 \| 10.39) | 8 578 \| 1 410 (11.84 \| 9.11 \| bad 11.84 \| 9.46) | 8 975 \| 1 206 (12.33 \| 10.20 \| bad 12.33 \| 10.45) | 9 107 \| 1 310 (12.33 \| 9.11 \| bad 12.33 \| 9.47) | 7 956 \| 1 454 (11.84 \| 8.10 \| bad 11.84 \| 9.03) | 7 555 \| 1 376 (11.84 \| 8.32 \| bad 11.84 \| 8.66) |

### Every stop sold at the market at once: the line for the choice

| row | $ FJ \| OD | x version 4 under the same stress | share of the gain that needs the limit | fall % |
|---|---|---|---|---|
| D4 | 8 469 \| 1 271 | x 2.17 \| x 1.15 | 19 \| 77 % | 11.84 \| 10.20 |
| f | 8 975 \| 1 206 | x 2.30 \| x 1.09 | 20 \| 89 % | 12.33 \| 10.20 |
| A | 7 956 \| 1 454 | x 2.04 \| x 1.32 | 17 \| 58 % | 11.84 \| 8.10 |
| B | 7 555 \| 1 376 | x 1.93 \| x 1.25 | 14 \| 55 % | 11.84 \| 8.32 |

Version 4 there: 3 908 | 1 104 $. On February - July the fall is 11.84 % for D4, A and B alike: it is version 4's own still longs of 13 May (SYSUSDT, ATAUSDT, MLNUSDT), let in by the 1 000 $ of room; no stick ceiling touches it, 500 $ of room does: D4 9.03, A 7.78, B 7.68 %.

### Months at 4 ms: largest fall inside the month, % of 500 (in brackets the month's profit, $)

| row | Feb | Mar | Apr | May | Jun | Jul | Oct | Nov | Dec 1-18 |
|---|---|---|---|---|---|---|---|---|---|
| **C** | 4.64 (375) | 5.43 (764) | 6.58 (2 091) | 4.49 (1 714) | 4.45 (2 446) | 7.17 (1 218) | 5.54 (1 033) | 4.16 (512) | 5.80 (343) |
| version 4 | 4.86 (271) | 5.08 (485) | 5.51 (1 190) | 4.54 (824) | 4.64 (1 057) | 7.11 (523) | 5.68 (775) | 3.57 (417) | 7.14 (174) |
| D4 | 5.04 (442) | 6.14 (836) | 8.61 (2 333) | 5.16 (2 034) | 4.57 (2 999) | 10.35 (1 345) | 5.52 (1 227) | 5.18 (569) | 7.87 (281) |
| D4 40 ms | 5.56 (449) | 6.14 (833) | 8.61 (2 362) | 5.16 (2 069) | 4.57 (3 060) | 10.35 (1 349) | 5.70 (1 258) | 5.18 (603) | 5.80 (372) |
| f | 5.73 (409) | 6.45 (880) | 9.52 (2 401) | 5.60 (2 260) | 5.31 (3 291) | 10.35 (1 422) | 6.38 (1 336) | 5.16 (616) | 7.87 (303) |
| f 40 ms | 6.03 (411) | 6.45 (877) | 9.52 (2 427) | 5.60 (2 296) | 5.31 (3 364) | 10.35 (1 426) | 6.38 (1 365) | 5.16 (651) | 7.46 (328) |
| A | 5.56 (422) | 5.74 (785) | 8.61 (2 110) | 5.16 (1 794) | 4.35 (2 759) | 6.66 (1 332) | 5.70 (1 246) | 5.18 (552) | 5.82 (404) |
| B | 4.64 (375) | 5.43 (758) | 7.62 (2 030) | 5.10 (1 696) | 4.45 (2 497) | 7.17 (1 213) | 5.54 (1 078) | 4.16 (534) | 5.80 (363) |

One lot entered after 31 July (GMT+4) is left out of the columns (12 $; f and f 40 ms 24 $). Risk-reward and lots by month, long, short and the other roads: in `h642-rows.tsv`.

Long and short, $ (fall %), 4 ms:

| row | FJ long | FJ short | OD long | OD short |
|---|---|---|---|---|
| version 4 | 2 897 (6.96) | 1 465 (6.57) | 804 (6.35) | 562 (5.23) |
| D4 | 7 372 (10.33) | 2 628 (8.44) | 1 248 (6.86) | 829 (6.99) |
| D4 40 ms | 7 485 (10.33) | 2 649 (8.44) | 1 371 (5.64) | 862 (6.99) |
| f | 7 760 (10.33) | 2 926 (8.44) | 1 354 (6.86) | 902 (6.99) |
| f 40 ms | 7 878 (10.33) | 2 947 (8.44) | 1 433 (6.74) | 911 (6.99) |
| A | 6 516 (6.84) | 2 697 (8.44) | 1 329 (5.67) | 873 (6.99) |
| B | 6 178 (7.19) | 2 402 (6.48) | 1 218 (4.98) | 756 (5.23) |

Risk-reward and lots (a grid), 4 ms:

| row | RR FJ | RR OD | lots FJ | lots OD |
|---|---|---|---|---|
| version 4 | 1.98 | 2.15 | 1484 | 475 |
| D4 | 1.90 | 2.00 | 3409 | 928 |
| D4 40 ms | 1.90 | 2.05 | 3452 | 949 |
| f | 1.80 | 2.00 | 3407 | 928 |
| f 40 ms | 1.80 | 2.03 | 3450 | 949 |
| A | 1.89 | 2.08 | 3457 | 957 |
| B | 1.87 | 2.09 | 3457 | 954 |

### Worst five lots, 4 ms ($, order)

- D4 and D4 40 ms, FJ: TACUSDT c 07-11 -46.3 (482), PIEVERSEUSDT S 04-20 -42.2 (406), TAUSDT 07-04 -22.5, FIOUSDT 04-09 -20.6, ALCHUSDT 07-03 -16.4.
- f and f 40 ms, FJ: TACUSDT -46.3, PIEVERSEUSDT -42.2, ALCHUSDT -31.7 (498), FIOUSDT -30.1 (497), HEIUSDT 05-29 -26.7.
- A, FJ: PIEVERSEUSDT -42.2 (406), TACUSDT -24.0 (250), FIOUSDT -20.6, ALCHUSDT -16.4, HEIUSDT -16.3.
- B, FJ: PIEVERSEUSDT -31.2 (300), TACUSDT -28.8 (300), FIOUSDT -20.6, TAUSDT -16.8 (300), ALCHUSDT -16.4.
- OD: D4 40 ms AINUSDT 10-30 -22.2, AGTUSDT 12-14 -18.8, POWERUSDT 12-10 -15.7, IRYSUSDT 10-23 -10.3, AGTUSDT 10-22 -9.1; f 40 ms POWERUSDT -25.3 (498), AINUSDT -22.2, AGTUSDT -18.8, GTCUSDT 10-12 -12.8, IRYSUSDT -11.8; A AINUSDT -22.2, POWERUSDT -15.7, IRYSUSDT -10.3, AGTUSDT -9.4, -9.1; B AINUSDT -16.8, POWERUSDT -15.7, AGTUSDT -11.3, IRYSUSDT -10.3, CVCUSDT 12-18 -9.3.

### Without TACUSDT and PIEVERSEUSDT (a label; `drop=` takes the two coins out whole)

| road | version 4 | D4 | D4 40 ms | f | f 40 ms | A | B |
|---|---|---|---|---|---|---|---|
| 4 ms | 4 412 \| 1 366; 5.74 \| 7.14; 6.34 \| 7.53 | 10 214 \| 2 078; 8.10 \| 7.87; 8.10 \| 8.43 | 10 341 \| 2 231; 8.10 \| 5.80; 8.10 \| 6.16 | 10 945 \| 2 256; 9.52 \| 7.87; 9.52 \| 8.61 | 11 075 \| 2 344; 9.52 \| 7.46; 9.52 \| 7.67 | 9 291 \| 2 200; 7.30 \| 5.82; 7.30 \| 6.16 | 8 653 \| 1 970; 7.62 \| 5.80; 7.62 \| 5.80 |
| 3 ms | 4 946 \| 1 679; 5.77 \| 4.95; 6.05 \| 6.00 | 11 706 \| 2 848; 7.64 \| 7.13; 7.64 \| 7.21 | 11 799 \| 2 984; 7.64 \| 6.15; 7.64 \| 6.22 | 12 759 \| 3 161; 8.55 \| 7.00; 8.55 \| 7.39 | 12 824 \| 3 281; 8.55 \| 6.78; 8.55 \| 6.78 | 10 589 \| 2 953; 7.21 \| 5.33; 7.21 \| 5.82 | 9 804 \| 2 590; 7.47 \| 5.23; 7.47 \| 5.47 |
| as in life, news + 0.6 | 4 269 \| 1 389; 6.66 \| 6.53; 7.68 \| 7.52 | 9 672 \| 2 208; 7.96 \| 7.36; 8.61 \| 8.19 | 9 762 \| 2 326; 7.96 \| 6.50; 8.61 \| 7.19 | 10 432 \| 2 389; 9.35 \| 7.50; 10.07 \| 8.46 | 10 532 \| 2 478; 9.35 \| 7.23; 10.04 \| 8.32 | 8 812 \| 2 291; 7.66 \| 6.25; 8.59 \| 6.89 | 8 218 \| 2 043; 7.62 \| 5.98; 8.23 \| 6.68 |
| as in life, news + 1.5 | 3 860 \| 1 197; 7.27 \| 7.01; 8.55 \| 7.84 | 8 509 \| 1 753; 8.22 \| 7.58; 9.12 \| 8.40 | 8 606 \| 1 856; 8.23 \| 6.81; 9.12 \| 7.63 | 9 133 \| 1 864; 9.52 \| 7.67; 10.30 \| 8.68 | 9 241 \| 1 932; 9.51 \| 7.54; 10.30 \| 8.52 | 7 825 \| 1 824; 7.92 \| 6.60; 8.70 \| 7.58 | 7 313 \| 1 661; 7.83 \| 6.32; 8.74 \| 7.30 |
| as in life, news + 3 | 3 232 \| 934; 8.29 \| 7.12; 9.33 \| 7.94 | 6 707 \| 1 238; 8.84 \| 7.47; 10.04 \| 8.57 | 6 798 \| 1 318; 8.87 \| 7.06; 10.03 \| 8.30 | 7 174 \| 1 272; 9.84 \| 7.65; 10.72 \| 8.93 | 7 287 \| 1 324; 9.82 \| 7.65; 10.72 \| 9.32 | 6 266 \| 1 290; 8.61 \| 7.04; 9.99 \| 8.31 | 5 890 \| 1 206; 8.22 \| 6.86; 9.29 \| 8.05 |

### Item 13: the ceilings beside A and B (labels, nobody chooses one), sticks live 40 ms, 4 ms

| Every stick's order at most | $ FJ \| OD | fall % | bad case % | risk-reward |
|---|---|---|---|---|
| 200 $ | 7 275 \| 1 718 | 7.43 \| 5.87 | 7.43 \| 5.87 | 1.84 \| 2.10 |
| 250 $ | 8 016 \| 1 872 | 7.27 \| 5.80 | 7.27 \| 5.80 | 1.87 \| 2.10 |
| 300 $ | 8 580 \| 1 974 | 7.62 \| 5.80 | 7.63 \| 5.80 | 1.87 \| 2.09 |
| 350 $ | 9 104 \| 2 052 | 7.72 \| 5.80 | 8.57 \| 5.93 | 1.89 \| 2.07 |
| 400 $ | 9 549 \| 2 135 | 8.67 \| 5.82 | 8.67 \| 6.17 | 1.90 \| 2.06 |
| 500 $ | 10 134 \| 2 234 | 10.35 \| 5.80 | 10.35 \| 6.16 | 1.90 \| 2.05 |

| The still sticks' order alone at most | $ FJ \| OD | fall % | bad case % | risk-reward |
|---|---|---|---|---|
| 200 $ | 8 925 \| 2 137 | 8.61 \| 5.81 | 8.61 \| 6.26 | 1.88 \| 2.07 |
| 250 $ | 9 213 \| 2 202 | 8.61 \| 5.82 | 8.61 \| 6.16 | 1.89 \| 2.08 |
| 300 $ | 9 428 \| 2 211 | 8.61 \| 5.82 | 8.61 \| 6.16 | 1.89 \| 2.07 |
| 350 $ | 9 674 \| 2 197 | 8.61 \| 5.82 | 9.15 \| 6.16 | 1.90 \| 2.06 |
| 400 $ | 9 863 \| 2 222 | 8.67 \| 5.81 | 8.67 \| 6.16 | 1.90 \| 2.06 |
| 500 $ | 10 134 \| 2 234 | 10.35 \| 5.80 | 10.35 \| 6.16 | 1.90 \| 2.05 |

**The $ are a smooth slope; February - July's fall is steps made by two lots; B sits on the smooth part, A on a flat step held by one lot, and a ceiling on one stream has no reason in the lots: both have two lots a grid over 5 %; at the same $ every stick at most 350 $ falls less on new days (9.2 | 9.2 against 10.7 | 11.3 %).** October - December's fall is flat (5.80 - 5.87 %).

February - July, $ (fall %) with one of the two coins out:

| row | as it is | without TACUSDT | without PIEVERSEUSDT |
|---|---|---|---|
| D4 40 ms | 10 134 (10.35) | 10 233 (8.61) | 10 242 (10.35) |
| A | 9 213 (8.61) | 9 187 (8.61) | 9 318 (7.30) |
| B | 8 580 (7.62) | 8 596 (7.62) | 8 637 (7.62) |
| every stick 350 | 9 104 (7.72) | 9 134 (7.72) | 9 188 (7.72) |
| every stick 400 | 9 549 (8.67) | 9 605 (8.48) | 9 653 (8.67) |
| still 400 | 9 863 (8.67) | 9 921 (8.61) | 9 969 (8.67) |

- A's 8.61 % is PIEVERSEUSDT's list stick of 04-20, which A's ceiling (still sticks only) does not touch: without the coin 7.30.
- D4 40 ms's 10.35 % is TACUSDT's still stick of 07-11.
- B's 7.62 % stays with either coin out: neither lot makes it.

### Item 14: against the frame of `double.md`, 4 ms

Twice 8 720 | 2 730 $; near 7 415 | 2 320; fall <= 8.5 and bad case <= 9 %; risk-reward >= 1.8.

| row, range | meets | misses |
|---|---|---|
| A, February - July | twice in $, not at a small fall (9 213 $), bad case 8.61, risk-reward 1.89 | fall 8.61 (over 8.5 by 0.11) |
| A, October - December | fall 5.82, bad case 6.16, risk-reward 2.08 | near and twice (2 202 $) |
| B, February - July | near (8 580 $), fall 7.62, bad case 7.63, risk-reward 1.87 | twice (by 140 $) |
| B, October - December | fall 5.80, bad case 5.80, risk-reward 2.09 | near and twice (1 974 $) |
| **C, February - July, at the send** | near (8 170 $), fall 7.17, bad case 7.21, risk-reward 1.88 | twice (by 550 $) |
| **C, October - December, at the send** | fall 5.88, bad case 5.88, risk-reward 2.04 | near (1 701 $) and twice |
| C, at the fill, a replay's convention | near on February - July (8 621 $), fall 7.17 \| 5.80 | twice (by 99 $); near on October - December (1 888 $) |

- On the other roads the $ marks of the frame are not set; times version 4 on the same road is in the table above. At news + 3 ms risk-reward on February - July is 1.75 (A) and 1.74 (B) and A's fall 8.93, bad case 10.02.
- **The plain larger version 4** (the stored twins of this page, 4 ms; this program computed none and no paired share). February - July: beside A's bad case 8.61 stands 5 335 $ (walked 4 748) at 8.60 | 8.62, against A 9 213; B's 7.63 lies between version 4 itself (4 362 $ at 7.34) and the twins at 8.13 - 8.24 (4 649 - 5 023 $), against B 8 580. October - December: A's 6.16 and B's 5.80 are under version 4's own 7.53, so a plain version 4 at that bad case is a smaller order than version 4, under 1 366 $, against 2 202 and 1 974.

## Cells (nothing else)

All with the launch brake (marks in % of 500 $) and today's repaired rules (R5), four grids / 4, 500 $ an order at most.

| | row | what it is |
|---|---|---|
| ruler | version 4 | a third at +2.5 %; its still-coin longs are in it |
| a | SET | version 4 + S as frozen in `small-sticks.md`: list coins, blow 3 to under 5 % at the send, the order lives 20 ms from its arrival, one lot a coin and side between the two streams |
| b | SET + coin brake | no send on a coin whose closed $ over the last 4 h are -8 or worse: each grid's own deposit, the pieces the deposit really took, both streams, both sides, at their real size; closed in (send - 4 h, send] |
| c | b + still S | also a long on a coin **outside** the list: blow 3 to under 5 %, the 240 minute closes within 10 % (version 4's still rule), the order lives 20 ms; it counts as S (same apart rule, same coin brake) |
| d | b and c, room 1 000 $ | up to 1 000 $ out at a time, each order still at most 500 $; the brake's marks stay on 500 $. Printed: the most that was out, the share of the time (of the range, and of the time with anything out) over 500 $, the share of lots sent over 500 $ |

- **c's lots are inside S's engine cell** (the cell runs every contract; S kept the list alone): no new engine cell at 4 ms.
- **Count first.** c's lots a grid by month and side, and the share on a coin and minute where SET has a lot. Under 60 lots a grid on February - July: c is left out.

## The measures

- **The plain larger order** beside every row: version 4, every order times k (an order never over 500 $), the same room and brake as the row, k set so that its bad case equals the row's (bisection, k up to 8; a row whose bad case it cannot reach says so). d is read also against the larger order in 500 $ of room.
- **Bad case** = one in twenty of 4 000 redraws of the days in 3-day blocks, the brake replayed inside each redraw.
- **Paired draws** as `small-sticks.md`: 2 000 redraws of the days, the same days for both, $ per $ of bad case counted anew in each (250 inner redraws a grid, the brake's decisions of the real path held). A row beats the larger order: 80 % or more on February - July and over 50 % on October - December. October - December chose S's 3 % and 20 ms; the -8 $ over 4 h was found by the critic on both ranges, so no range is clean for b.
- **A row is a find** only if on both ranges it earns more than the larger order, keeps the small fall and risk-reward 1.8, and passes the paired draws.

## Roads

- 4 ms (main); 3 ms: version 4's stored cell (`neighbours.md`, 7103) and S's new cell.
- **As in life**, order's own way 0.6 and 1.5 ms (one in ten over twice it): each second of sending draws its own delay = news as measured (`feed-lateness.md`, the range's own table) + the way; a second with sends on four coins and more is late (16 ms). The lot is served by the 3 / 4 / 6 / 8 ms cells: whole ms up to 3 → 3, 4 → 4, 5 → 4 or 6 by chance, 6 → 6, 7 → 6 or 8 by chance, 8 and more → 8; an S order 12 ms late and more does not fill. 60 draws; fall, risk-reward, $ the mean of the draws, the bad case over all their redraws.
- **Stresses at 4 ms**, the deposit dealt again: every fill of the first ms (≤ 1 ms after the arrival) missed; half of the fast winners (≤ 4 ms, result above zero) missed at random, 200 draws.

## Also printed

All / long / short, months, the worst lot, the longest losing run, the $ without the ten best sticks and without the best coin; b and version 4 + coin brake also without TACUSDT and POWERUSDT (the two evenings the brake was found on).

## Gates before a new row is read

1. Version 4's engine cell of the pass equals its stored lots.
2. The reader gives version 4 4 362 | 1 366 $ at 4 ms with the brake.

## Run

`tools/p42/tk1125/double-set/` (glue), reader `looks/src/assembly/rows/sticks/double.rs`. New engine cells: S at 3 ms (3703); version 4 at 4 ms (3504, the gate) and at 6 and 8 ms (3506, 3508: its stored 6 ms lots were lost from srv's memory disk, and "as in life" needs them). One engine pass a grid, crossed passes as in `small-sticks.md`.

## Count (no $; H-633's stored 4 ms lots, written before any $ of a new row)

| lots a grid | February - July | October - December |
|---|---|---|
| c (all long) | **649** | 113 |
| of them on a coin and minute where SET has a lot | 110.75 (17 %) | 25 (22 %) |
| beside: SET's version 4 / S | 1 511.5 / 1 434.5 | 496.75 / 423 |
| by month | Feb 29, Mar 75, Apr 173, May 119, Jun 132, Jul 121 | Oct 55, Nov 27, Dec 31 |
| coins, the largest | 199, BULLAUSDT 21 | 81, AGTUSDT 6 |

Over the floor of 60: **c stays.**

## Item 7: the joined cell (written before any $ of it)

**Thesis.** The small bets (d c) and the larger order near the top (H-640, k 2 under 1 % of fall) earn at different moments, so together they reach twice on February - July and near it on October - December. False if the join only adds the falls.

**The cell e.** d c (SET + still S, coin brake, money out up to 1 000 $ counted at real size), and version 4's lots in it, and only them, sent at twice the order while the fall of the closed $ (both streams, the brake's own sum: peak less sum at the send) is under 1 % of 500 $ and the brake is at full size.

- The larger order is H-640's (`double-gas.md`, `gas/deal.rs`): asked 2 × version 4's, at most the $ on the book at the exit and 10 % of the $ printed past our price, never under version 4's; the take as stored; the exit's result per $ moved by the counter's walk of the book. A lot with no book picture: the stored price at any size. Our order's effect on the tape is not seen.
- Each order still 500 $ at most (d's rule; H-640 had no such ceiling: label "no ceiling" beside).
- A larger order that does not fit into 1 000 $ out goes at version 4's size if that fits, else it is not sent.
- **Beside:** f = e without the coin's own brake; g, h = e, f with k 1.5; the parts: d c with and without the coin brake at k 1, version 4 with k 2 under 1 % alone (room 1 000 $; with and without the 500 $ ceiling: H-640 has 5 291 | 1 725 $ at 4 ms, its deposit admitted by version 4's size).
- **Plain larger order** beside an enlarged row, two: version 4, every order × k at the stored price (as above), and version 4 with the lots sent at full size × k and walked on the book (as the row), each with its k at the row's bad case. The paired share of the row is read against the walked one.
- Stored lots only (no engine cell); the books of version 4's lots at 3, 4, 6, 8 ms from `book walk --quotes` over the stored books. All roads from one set of lots, so 4 ms differs from the tables above by H-633's one refused OPGUSDT lot (below).

**Item 6 is read in the same pass**, labels only: the lots of c's largest fall on February - July at 4 ms; c and d c without the worst stick; the stick lots a grid that lose more than 25 $ (5 % of the deposit), by range and road, and what is known of them before the send (stop's distance, $ in the book behind the stop, the stop in price steps). The spread at the send is not stored with the lots: not read.

## Item 9: a ceiling on the small sticks' order (written before any $ of it)

**Thesis.** f's fall on February - July is one short-stop stick with a full order (TACUSDT, 482 $, -46.3 $), and such a lot can come again at any size of slip; an order ceiling on the 3 - 5 % sticks is an insurance worth its $ if f stays near twice on February - July at a fall under 8.5 %. False if the $ go down as much as the fall.

**February - July has seen the ceiling** (300 $ was chosen there in `double-gas.md` item 7, and the lot it cuts is known): the rows are read as an insurance, not as a find - $ given up per point of fall and per $ of the worst lot.

- **Two rows:** f with every small stick's order (list S and still c) at most **300 $**, and at most **250 $**. As in H-640: the order is the brake's share of the lot's size, then cut at the ceiling. Version 4's lots as in f (x 2 while the fall is under 1 %, 500 $ an order at most), room 1 000 $, no coin brake.
- **Tables as before:** 4 ms, 3 ms, as in life 0.6 and 1.5 ms, the two stresses at 4 ms, months, the worst five lots (the deposit's real path, a lot once over the four grids), both ranges, the plain twins (stored price, walked). Against f itself.

## Items 11 and 12: H-642, the sticks' order lives 40 ms (written before this reader's numbers of it)

**Thesis.** A small stick that fills 21 - 40 ms after the order's arrival is still the end of the same blow (critic: R 0.90 | 1.34 for S, 0.86 | 1.80 for the still ones), so 40 ms adds lots that need no kindness of the first ms and brings October - December near twice at a smaller fall. False if the $ of the added lots are not there on the as-in-life roads or under the missed-fill stress.

**Seen before this page wrote it:** the critic counted 40 ms at 4 ms (D4 10 154 | 2 234, f 10 824 | 2 344 $; `alpha-rows` gives D4 10 134, which is the figure used). New here: 3 ms; as in life with the order's way 0.6 and 1.5 ms and with news + 3 ms; the two stresses and the third, «every stop sold at the market at once» (no limit at the stop); the paired share against the plain larger version 4; months long / short / all and % of 500 $; the worst five lots; the lots filled at 21 - 40 ms by road, a grid and their R (net over the stop's distance + fees).

- **Rows:** D4 and f with every 3 - 5 % stick (list S and still) living 40 ms. **Labels** at 4 ms: 30 and 60 ms. The sticks' lots are the stored ones of the same engine cells, kept by their own fill delay; no engine pass.
- **As in life** as before (60 draws; an S order 12 ms late and more does not fill - kept for every life).
- **Item 12, the joined rows:** D4 at 40 ms with the still sticks at most 250 $, and with every stick at most 300 $; 4 and 3 ms. The insurance read as best is the one that gives up fewer $ per point of February - July's fall.
- Beside every row the fall and $ without the two bad sticks (TACUSDT long of 11.07 and PIEVERSEUSDT short of 20.04, on every road), a label.

