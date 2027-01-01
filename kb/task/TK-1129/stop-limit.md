# H-658: a conditional STOP-LIMIT that already lies inside the exchange (1.01.2027)

**Best working form: send the stop-limit ahead of its level (S2): one order a 0.5 % level from 5 %, sent 1 point before the level, cancelled 7 ms after a level the fall never reached. It pays because our limit is already in the book when the price comes back - not because its price is shallower - and only if the exchange puts a triggered limit in the book at once (D = 0): then 5 878 $ against 4 962 $ of the ordinary order at 4 ms and 3 805 $ against 2 022 $ at 11 ms (February - July), 1 630 against 1 379 and 1 253 against 749 (1 October - 18 December). At D = 11 ms nothing is gained on February - July. The price of it: the fall of the deposit on October - December nearly doubles (8.0 against 4.5 %).**

Owner: «Ну в общем идеи чтобы хоть чут снизить очереди есть? Может виды заявок? Ищи что то» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии».

Numbers: fall % / risk-reward / $ / lots on one 500 $ deposit, four grids, launch brake. **Model, not verified by a second reader.**

## The plain form (S1) adds nothing

The stop sent at each new extreme is not alive yet when the bounce comes: **81 - 88 % of version 4's filled lots (February - July) turn within 4 ms of their extreme**. The stop serves 35 % of the sticks (1 249 of 3 553), the slow ones, and they bring 260 $ of the fills' 5 050 $ (P = 7, D = 0, fallback 4 ms, no deposit). On them an 11 ms wait costs about as little as none. No S1 row makes more $ than the ordinary order of the same flights.

## What is measured and what is not

- **D, trigger to the book, in a rush is NOT measured** (the probe: +0 ms, calm, n = 3, `mechanics.md`). D = 2 already takes the gain at 4 ms (5 037 against 4 962 February - July, 1 549 against 1 379 October - December); at 11 ms it keeps 2 682 against 2 022 and 1 067 against 749. D = 11 is the floor: 4 209 | 1 621 $ (fallback 4 | 11) against 4 962 | 2 022.
- The price level is not the gain: control **q** (the ordinary order with its limit on S2's 0.5 % level) makes 4 794 $ at 4 ms and 1 825 $ at 11 ms, under the ordinary order.
- Against the **stored** version 4 (4,4) the best row is +9 % on February - July (5 878 against 5 406) and **-10 % on October - December** (1 630 against 1 804): this reader's fill of the ordinary order is 8 % | 24 % under the stored one (no re-send after a refusal, refusal by the last print, no book). Compare S2 with the «own fill» rows.

## Flying fills (filled more than 1 % past the stick's end), share of filled lots

| arm | Feb-Jul | 1.10-18.12 |
|---|---|---|
| ordinary send, 4 ms \| 11 ms | 25 \| 45 % | 30 \| 49 % |
| S1 (P 7, D 0), fallback 4 \| 11 | 26 \| 45 % | 31 \| 49 % |
| S2 (g 1, C 7, D 0), fallback 4 \| 11 | 38 \| 48 % | 45 \| 51 % |
| S2, D 11, fallback 4 \| 11 | 40 \| 56 % | 52 \| 63 % |
| H-649 (limit standing before the 5 %, F 4, February - December, `exchange-queue.md`) | 47 % | |

S2's flying fills do not lose on February - July (+118 $ of 6 398 $ of fills at D 0, fallback 4), -69 of 1 941 $ on October - December.

Where S2's $ come from (D 0, fallback 4, February - July, lots / $ of fills, no deposit): the ordinary send where no level was alive 838 / 3 883; a reached level 1 147 / 1 679; a level not reached at its trigger that filled before the cancel 261 / 837.

## The rules as counted

- Sticks: version 4's (5 % in 1 s, list or a still long), its life (wave end, 1 s), size (5 $ at the stop, 500 $, the takers who met us), stop, take, colour exit; exit flight 4 or 8 ms. No book, no book shrink. BABYUSDT's broken print of 5 June removed (spec 0.3): it alone gave S2's D = 11 rows +9 000 $.
- Trigger = the level x 1.02 (short x 0.98) by the last price; limit = the level x 1.0005 rounded to the step towards it; refused by the last print at its arrival; filled in a later ms by a print past it with a taker who meets us.
- An order is alive P ms (S1: 7, 15; S2: 7) after the print that sent it; trigger not ahead of the price then = refused (-2021) and, in S2, sent again. S1: the old one dies when the new is taken, one change in 10 ms. S2: of the fired levels the deepest reached stays, the others and every unreached one are cancelled C ms after their arrival in the book; after the first fill no new one; never over 500 $ in a stick's lots.
- No stop alive and touched at the bounce: version 4's own send, F = 4 or 11 ms.
- S2's levels hang on the stick's own reference; a robot has the rolling one. Only falls that became a 5 % blow are read.

**Not counted:** the exchange's limits for S2 (conditional orders per falling coin, 300 orders in 10 s, their margin), the cancel's own flight for S1's old order, the number of orders sent.

Tries: S1 12 cells, S2 24, each at two exit flights. g and C were chosen on February - July (they differ by about 2 % in $ at D = 0), October - December read once; g = 1.9 reads higher there (2 132 against 1 630 $) and was not chosen on it. August - September and after 18 December are pictures.

## Item 1: age of the extreme at the bounce

From the first print of the extreme to the first print 2 % back, version 4's stored orders of 4 ms; share (%) at or under the age, ms.

| orders | span | long n: 0 / 4 / 7 / 10 / 15 / 25 | short n: same |
|---|---|---|---|
| filled | Feb-Jul | 929: 47 / 88 / 90 / 90 / 91 / 91 | 586: 41 / 81 / 83 / 84 / 86 / 87 |
| filled | 1.10-18.12 | 255: 61 / 77 / 80 / 82 / 84 / 87 | 244: 67 / 86 / 88 / 89 / 89 / 89 |
| filled | Aug-Sep | 494: 49 / 69 / 71 / 72 / 74 / 76 | 208: 57 / 78 / 81 / 83 / 83 / 84 |
| filled | 19-29.12 | 34: 59 / 85 / 88 / 88 / 88 / 91 | 20: 70 / 85 / 90 / 95 / 95 / 95 |
| sent | Feb-Jul | 2 027: 33 / 66 / 67 / 68 / 69 / 70 | 1 296: 27 / 61 / 63 / 64 / 65 / 66 |
| sent | 1.10-18.12 | 757: 53 / 68 / 71 / 72 / 74 / 76 | 511: 54 / 72 / 73 / 74 / 74 / 76 |
| sent | Aug-Sep | 1 051: 46 / 63 / 65 / 65 / 66 / 69 | 517: 37 / 56 / 59 / 60 / 61 / 62 |
| sent | 19-29.12 | 93: 54 / 73 / 75 / 76 / 76 / 77 | 54: 41 / 67 / 69 / 70 / 70 / 72 |

## How

`looks/src/bin/xstop.rs` (tests `looks/src/xstop_tests.rs`; the tape code it shares with `xent` is `looks/src/xtape.rs`), glue `tools/p42/tk1129/stop-limit*.sh`, srv `/root/tk1129-stop`, one month at a time, no engine pass. Every row, by month too: `stop-limit/rows.tsv`; fills and outcomes: `stop-limit/counts.tsv`; ages: `stop-limit/age.tsv`.

## Tables

### Controls (version 4)

| arm | Feb-Jul all | Feb-Jul long \| short | 1.10-18.12 all | 1.10-18.12 long \| short | pictures: Aug-Sep \| 19-29.12 $ |
|---|---|---|---|---|---|
| stored V4 (4,4) | 6.9 / 2.03 / 5406 / 1479 | 7.1 / 2.01 / 3501 \| 6.1 / 2.05 / 1905 | 5.8 / 2.28 / 1804 / 470 | 4.0 / 2.27 / 992 \| 4.5 / 2.25 / 812 | 1799 \| 216 |
| stored V4 (4,8) | 8.1 / 1.84 / 4793 / 1479 | 8.0 / 1.87 / 3118 \| 7.7 / 1.80 / 1675 | 7.2 / 1.99 / 1482 / 472 | 4.4 / 2.08 / 877 \| 8.4 / 1.89 / 605 | 1542 \| 213 |
| stored V4 (8,8) | 9.4 / 1.72 / 3152 / 1287 | 7.8 / 1.72 / 1954 \| 7.2 / 1.71 / 1198 | 8.1 / 1.87 / 862 / 398 | 4.9 / 2.04 / 590 \| 8.7 / 1.67 / 272 | 952 \| 173 |
| stored V4 (11,8) low | 7.6 / 1.68 / 1332 / 620 | 5.5 / 1.71 / 839 \| 8.5 / 1.63 / 493 | 6.5 / 1.89 / 452 / 200 | 5.5 / 2.22 / 357 \| 6.8 / 1.43 / 95 | 750 \| 41 |
| own fill, ordinary send 4, exit 4 | 7.6 / 2.10 / 4962 / 1292 | 7.5 / 2.12 / 3143 \| 5.5 / 2.06 / 1818 | 4.5 / 2.43 / 1379 / 344 | 3.6 / 2.58 / 800 \| 4.1 / 2.27 / 579 | 1558 \| 152 |
| own fill, ordinary send 4, exit 8 | 8.3 / 1.95 / 4579 / 1292 | 8.3 / 2.00 / 2898 \| 6.8 / 1.86 / 1681 | 5.1 / 2.08 / 1173 / 344 | 4.2 / 2.27 / 729 \| 6.5 / 1.88 / 444 | 1350 \| 160 |
| own fill, ordinary send 11, exit 4 | 7.0 / 1.76 / 2022 / 916 | 5.9 / 1.71 / 1181 \| 5.9 / 1.83 / 842 | 4.0 / 2.22 / 749 / 276 | 7.8 / 2.50 / 460 \| 4.2 / 1.95 / 290 | 767 \| 120 |
| own fill, ordinary send 11, exit 8 | 7.8 / 1.58 / 1732 / 916 | 6.1 / 1.60 / 1018 \| 7.6 / 1.55 / 713 | 5.9 / 1.91 / 577 / 274 | 8.8 / 2.05 / 373 \| 6.5 / 1.73 / 204 | 708 \| 119 |
| q: send 4 on S2's level, exit 4 | 6.6 / 1.96 / 4794 / 1419 | 7.2 / 1.99 / 3192 \| 6.8 / 1.90 / 1602 | 5.3 / 2.30 / 1255 / 390 | 4.5 / 2.37 / 776 \| 4.7 / 2.19 / 479 | 1492 \| 78 |
| q: send 4 on S2's level, exit 8 | 7.1 / 1.79 / 4354 / 1419 | 8.6 / 1.83 / 2914 \| 7.0 / 1.74 / 1440 | 5.4 / 2.10 / 1084 / 390 | 4.4 / 2.26 / 752 \| 7.7 / 1.90 / 332 | 1372 \| 95 |
| q: send 11 on S2's level, exit 4 | 8.8 / 1.67 / 1825 / 1003 | 7.3 / 1.71 / 1164 \| 7.3 / 1.61 / 661 | 5.2 / 2.12 / 748 / 317 | 7.4 / 2.16 / 519 \| 5.0 / 2.00 / 229 | 712 \| 70 |
| q: send 11 on S2's level, exit 8 | 9.0 / 1.59 / 1523 / 1003 | 8.2 / 1.66 / 993 \| 8.3 / 1.49 / 531 | 6.8 / 1.87 / 557 / 314 | 8.0 / 1.95 / 412 \| 8.8 / 1.71 / 145 | 646 \| 81 |

### S2, the chosen cell g = 1, cancel 7 (D = touch to book, F = fallback send, X = exit)

| arm | Feb-Jul all | Feb-Jul long \| short | 1.10-18.12 all | 1.10-18.12 long \| short | pictures: Aug-Sep \| 19-29.12 $ |
|---|---|---|---|---|---|
| D 0, F 4, X 4 | 7.6 / 1.96 / 5878 / 2196 | 7.9 / 1.93 / 3800 \| 6.2 / 2.00 / 2078 | 8.0 / 2.03 / 1630 / 694 | 8.5 / 2.23 / 934 \| 10.2 / 1.83 / 697 | 1715 \| 154 |
| D 0, F 4, X 8 | 10.5 / 1.80 / 4772 / 2192 | 10.9 / 1.86 / 3146 \| 9.3 / 1.70 / 1625 | 9.6 / 1.87 / 1265 / 698 | 9.2 / 1.83 / 763 \| 7.3 / 1.89 / 502 | 1388 \| 128 |
| D 0, F 11, X 4 | 8.0 / 1.82 / 3805 / 1904 | 8.0 / 1.71 / 2347 \| 7.0 / 1.98 / 1458 | 9.4 / 1.96 / 1253 / 652 | 10.4 / 2.10 / 695 \| 9.7 / 1.83 / 558 | 1147 \| 142 |
| D 0, F 11, X 8 | 10.7 / 1.61 / 2802 / 1908 | 9.3 / 1.60 / 1725 \| 9.5 / 1.62 / 1077 | 9.8 / 1.75 / 1000 / 654 | 10.4 / 1.59 / 539 \| 4.4 / 1.96 / 461 | 1025 \| 105 |
| D 2, F 4, X 4 | 8.0 / 1.96 / 5037 / 2001 | 8.3 / 1.90 / 3258 \| 7.6 / 2.05 / 1779 | 7.6 / 2.27 / 1549 / 666 | 8.7 / 2.40 / 858 \| 8.4 / 2.14 / 691 | 1763 \| 176 |
| D 2, F 4, X 8 | 9.4 / 1.81 / 4259 / 2002 | 10.1 / 1.82 / 2810 \| 9.7 / 1.80 / 1449 | 10.2 / 2.11 / 1100 / 670 | 11.1 / 2.05 / 645 \| 7.8 / 2.16 / 454 | 1352 \| 151 |
| D 2, F 11, X 4 | 11.2 / 1.76 / 2682 / 1714 | 11.6 / 1.64 / 1625 \| 9.2 / 1.95 / 1058 | 8.7 / 2.12 / 1067 / 613 | 9.3 / 2.17 / 559 \| 5.1 / 2.09 / 508 | 1126 \| 175 |
| D 2, F 11, X 8 | 10.2 / 1.61 / 2127 / 1721 | 12.0 / 1.58 / 1309 \| 9.3 / 1.66 / 818 | 11.2 / 2.00 / 686 / 616 | 11.6 / 1.91 / 385 \| 5.7 / 2.11 / 302 | 840 \| 126 |
| D 11, F 4, X 4 | 8.7 / 2.02 / 4209 / 1640 | 6.7 / 1.98 / 2676 \| 8.3 / 2.07 / 1533 | 6.4 / 2.15 / 1382 / 516 | 5.7 / 2.20 / 798 \| 4.4 / 2.07 / 584 | 1463 \| 31 |
| D 11, F 4, X 8 | 8.8 / 1.86 / 3652 / 1642 | 8.1 / 1.86 / 2341 \| 8.4 / 1.86 / 1311 | 6.4 / 2.08 / 1169 / 519 | 6.2 / 2.24 / 745 \| 5.2 / 1.87 / 424 | 1167 \| 55 |
| D 11, F 11, X 4 | 10.8 / 1.72 / 1621 / 1435 | 9.2 / 1.61 / 902 \| 8.8 / 1.90 / 720 | 7.7 / 2.06 / 866 / 480 | 10.5 / 2.26 / 525 \| 6.0 / 1.86 / 342 | 844 \| 0 |
| D 11, F 11, X 8 | 11.8 / 1.60 / 1295 / 1440 | 12.0 / 1.56 / 732 \| 8.6 / 1.66 / 563 | 7.8 / 1.87 / 655 / 486 | 10.7 / 1.99 / 417 \| 5.8 / 1.74 / 238 | 778 \| 8 |

### S2, the other cells at X = 4 (g / cancel)

| D, F | g1 C7 | g1 C15 | g1.9 C7 | g1.9 C15 |
|---|---|---|---|---|
| D 0, F 4, Feb-Jul | 7.6 / 1.96 / 5878 | 7.6 / 1.94 / 5845 | 7.8 / 2.01 / 5754 | 8.1 / 1.99 / 5755 |
| D 0, F 4, Oct-Dec | 8.0 / 2.03 / 1630 | 8.0 / 2.05 / 1687 | 7.0 / 1.98 / 2132 | 7.4 / 1.98 / 2131 |
| D 0, F 11, Feb-Jul | 8.0 / 1.82 / 3805 | 8.0 / 1.80 / 3781 | 8.4 / 1.80 / 3780 | 8.5 / 1.78 / 3767 |
| D 0, F 11, Oct-Dec | 9.4 / 1.96 / 1253 | 9.4 / 1.96 / 1267 | 7.0 / 1.92 / 1764 | 7.4 / 1.88 / 1714 |
| D 2, F 4, Feb-Jul | 8.0 / 1.96 / 5037 | 8.0 / 1.96 / 5166 | 9.2 / 1.98 / 5130 | 9.2 / 1.97 / 5171 |
| D 2, F 4, Oct-Dec | 7.6 / 2.27 / 1549 | 7.6 / 2.25 / 1559 | 7.5 / 2.00 / 1696 | 7.7 / 1.98 / 1714 |
| D 2, F 11, Feb-Jul | 11.2 / 1.76 / 2682 | 11.4 / 1.76 / 2798 | 9.6 / 1.72 / 2906 | 9.9 / 1.71 / 2930 |
| D 2, F 11, Oct-Dec | 8.7 / 2.12 / 1067 | 8.7 / 2.09 / 1056 | 8.5 / 1.98 / 1326 | 8.5 / 1.97 / 1319 |
| D 11, F 4, Feb-Jul | 8.7 / 2.02 / 4209 | 9.0 / 2.00 / 4228 | 8.2 / 1.97 / 3994 | 8.1 / 1.90 / 4051 |
| D 11, F 4, Oct-Dec | 6.4 / 2.15 / 1382 | 6.7 / 2.12 / 1389 | 5.3 / 2.07 / 1552 | 5.6 / 2.05 / 1560 |
| D 11, F 11, Feb-Jul | 10.8 / 1.72 / 1621 | 10.5 / 1.70 / 1610 | 10.1 / 1.71 / 1609 | 9.7 / 1.66 / 1617 |
| D 11, F 11, Oct-Dec | 7.7 / 2.06 / 866 | 7.7 / 2.00 / 825 | 7.0 / 1.96 / 1049 | 7.0 / 1.93 / 1038 |

### S1, the plain form (P = alive after the print)

| P, D, F, X | Feb-Jul all | long \| short | 1.10-18.12 all | long \| short |
|---|---|---|---|---|
| 7, 0, 4, 4 | 7.5 / 2.06 / 4865 / 1314 | 7.5 / 2.06 / 3084 \| 5.2 / 2.05 / 1781 | 4.5 / 2.28 / 1260 / 347 | 6.9 / 2.29 / 715 \| 4.1 / 2.24 / 546 |
| 7, 0, 4, 8 | 8.3 / 1.87 / 4344 / 1315 | 8.3 / 1.93 / 2770 \| 6.5 / 1.78 / 1574 | 5.0 / 1.96 / 1064 / 347 | 7.4 / 2.02 / 644 \| 6.5 / 1.88 / 420 |
| 7, 0, 11, 4 | 6.8 / 1.70 / 1937 / 945 | 6.5 / 1.63 / 1122 \| 6.0 / 1.79 / 814 | 5.9 / 2.12 / 731 / 288 | 12.0 / 2.29 / 460 \| 4.2 / 1.91 / 271 |
| 7, 0, 11, 8 | 8.1 / 1.49 / 1538 / 945 | 7.0 / 1.48 / 900 \| 7.6 / 1.51 / 638 | 6.5 / 1.88 / 581 / 287 | 10.6 / 1.98 / 378 \| 6.4 / 1.74 / 203 |
| 7, 2, 4, 4 | 6.7 / 2.04 / 4855 / 1304 | 6.5 / 2.05 / 3090 \| 5.2 / 2.01 / 1765 | 4.5 / 2.36 / 1248 / 340 | 3.6 / 2.49 / 714 \| 4.8 / 2.23 / 534 |
| 7, 2, 4, 8 | 8.0 / 1.85 / 4267 / 1305 | 8.2 / 1.91 / 2725 \| 6.5 / 1.75 / 1542 | 5.0 / 2.07 / 1066 / 340 | 4.2 / 2.22 / 652 \| 6.5 / 1.91 / 414 |
| 7, 2, 11, 4 | 6.9 / 1.66 / 1887 / 935 | 6.2 / 1.61 / 1090 \| 5.9 / 1.75 / 797 | 4.6 / 2.19 / 706 / 278 | 9.2 / 2.48 / 454 \| 4.2 / 1.89 / 252 |
| 7, 2, 11, 8 | 8.3 / 1.48 / 1447 / 936 | 6.1 / 1.48 / 855 \| 7.6 / 1.48 / 592 | 5.9 / 1.91 / 547 / 278 | 8.7 / 2.04 / 367 \| 6.9 / 1.73 / 180 |
| 7, 11, 4, 4 | 7.5 / 2.08 / 4839 / 1290 | 7.5 / 2.11 / 3069 \| 5.0 / 2.02 / 1770 | 4.5 / 2.29 / 1229 / 342 | 6.6 / 2.35 / 691 \| 4.1 / 2.22 / 537 |
| 7, 11, 4, 8 | 8.3 / 1.94 / 4452 / 1290 | 8.3 / 1.98 / 2809 \| 5.8 / 1.88 / 1643 | 5.0 / 2.01 / 1027 / 342 | 7.4 / 2.11 / 613 \| 6.5 / 1.89 / 414 |
| 7, 11, 11, 4 | 7.3 / 1.73 / 1872 / 922 | 6.7 / 1.69 / 1085 \| 5.8 / 1.80 / 787 | 4.9 / 2.15 / 683 / 280 | 11.2 / 2.36 / 428 \| 4.3 / 1.91 / 256 |
| 7, 11, 11, 8 | 8.4 / 1.58 / 1596 / 922 | 6.0 / 1.60 / 950 \| 7.6 / 1.56 / 646 | 6.1 / 1.93 / 536 / 280 | 10.7 / 2.08 / 352 \| 6.5 / 1.74 / 184 |
| 15, 0, 4, 4 | 7.5 / 2.06 / 4918 / 1310 | 7.5 / 2.05 / 3103 \| 5.7 / 2.06 / 1815 | 4.8 / 2.40 / 1372 / 350 | 3.6 / 2.59 / 810 \| 4.1 / 2.19 / 562 |
| 15, 0, 4, 8 | 8.3 / 1.91 / 4462 / 1310 | 8.3 / 1.93 / 2800 \| 6.4 / 1.89 / 1662 | 6.0 / 2.06 / 1172 / 350 | 4.2 / 2.26 / 750 \| 6.5 / 1.84 / 423 |
| 15, 0, 11, 4 | 7.0 / 1.71 / 1932 / 936 | 5.5 / 1.66 / 1122 \| 5.9 / 1.79 / 809 | 4.7 / 2.15 / 727 / 282 | 7.2 / 2.52 / 472 \| 4.2 / 1.79 / 256 |
| 15, 0, 11, 8 | 8.0 / 1.51 / 1554 / 936 | 5.9 / 1.51 / 891 \| 7.6 / 1.52 / 663 | 5.9 / 1.87 / 579 / 282 | 5.9 / 2.13 / 404 \| 6.9 / 1.59 / 175 |
| 15, 2, 4, 4 | 6.7 / 2.06 / 4928 / 1298 | 6.5 / 2.06 / 3128 \| 5.7 / 2.05 / 1800 | 4.3 / 2.40 / 1345 / 344 | 3.6 / 2.52 / 781 \| 4.1 / 2.26 / 564 |
| 15, 2, 4, 8 | 7.9 / 1.91 / 4435 / 1298 | 8.1 / 1.92 / 2794 \| 6.4 / 1.88 / 1640 | 5.5 / 2.07 / 1145 / 344 | 4.2 / 2.22 / 717 \| 6.5 / 1.90 / 428 |
| 15, 2, 11, 4 | 7.0 / 1.70 / 1911 / 924 | 6.2 / 1.64 / 1106 \| 6.0 / 1.78 / 805 | 4.0 / 2.16 / 730 / 276 | 7.8 / 2.34 / 439 \| 4.2 / 1.98 / 291 |
| 15, 2, 11, 8 | 8.0 / 1.51 / 1548 / 924 | 6.0 / 1.51 / 904 \| 7.6 / 1.51 / 644 | 5.9 / 1.87 / 573 / 275 | 8.8 / 1.93 / 361 \| 6.5 / 1.78 / 212 |
| 15, 11, 4, 4 | 7.5 / 2.09 / 4955 / 1296 | 7.5 / 2.11 / 3130 \| 5.3 / 2.06 / 1824 | 4.5 / 2.39 / 1349 / 346 | 3.6 / 2.55 / 786 \| 4.1 / 2.23 / 563 |
| 15, 11, 4, 8 | 8.3 / 1.93 / 4511 / 1295 | 8.3 / 1.97 / 2847 \| 6.6 / 1.87 / 1664 | 6.2 / 1.99 / 1101 / 351 | 4.2 / 2.24 / 693 \| 6.5 / 1.77 / 408 |
| 15, 11, 11, 4 | 7.0 / 1.74 / 1955 / 922 | 6.0 / 1.71 / 1148 \| 5.9 / 1.79 / 807 | 4.0 / 2.16 / 737 / 279 | 7.8 / 2.41 / 446 \| 4.2 / 1.93 / 291 |
| 15, 11, 11, 8 | 8.0 / 1.56 / 1635 / 921 | 5.9 / 1.59 / 970 \| 7.6 / 1.52 / 665 | 6.5 / 1.80 / 532 / 282 | 8.8 / 1.98 / 352 \| 6.5 / 1.60 / 179 |

### Months (fall % / risk-reward / $)

| month | S2 D0 F4 X4 | ordinary 4, X4 | stored (4,4) | S2 D0 F11 X8 | ordinary 11, X8 | stored (11,8) low |
|---|---|---|---|---|---|---|
| 02 | 6.4 / 1.71 / 330 | 4.6 / 2.13 / 325 | 5.0 / 1.86 / 313 | 6.7 / 1.56 / 210 | 5.8 / 1.87 / 194 | 3.1 / 1.89 / 170 |
| 03 | 7.6 / 1.92 / 520 | 4.8 / 2.09 / 444 | 4.9 / 2.20 / 546 | 7.9 / 1.46 / 218 | 7.6 / 1.51 / 148 | 7.5 / 1.34 / 34 |
| 04 | 6.9 / 2.05 / 1597 | 4.2 / 2.10 / 1359 | 4.9 / 2.01 / 1574 | 10.7 / 1.78 / 923 | 7.4 / 1.54 / 595 | 6.0 / 1.71 / 495 |
| 05 | 3.7 / 2.32 / 1350 | 3.2 / 2.01 / 983 | 3.2 / 2.02 / 1028 | 5.1 / 1.78 / 736 | 5.2 / 1.47 / 269 | 4.2 / 1.56 / 246 |
| 06 | 6.3 / 1.77 / 1399 | 4.8 / 2.01 / 1259 | 4.8 / 1.95 / 1274 | 10.5 / 1.31 / 423 | 7.7 / 1.43 / 359 | 7.3 / 1.48 / 284 |
| 07 | 7.5 / 1.98 / 681 | 7.6 / 2.19 / 591 | 6.9 / 2.06 / 660 | 7.2 / 1.59 / 294 | 6.2 / 1.81 / 167 | 7.2 / 1.67 / 90 |
| 08 | 5.9 / 1.86 / 1063 | 5.0 / 2.15 / 877 | 5.0 / 2.18 / 1010 | 8.0 / 1.60 / 658 | 6.8 / 1.76 / 444 | 6.1 / 2.01 / 426 |
| 09 | 10.7 / 1.66 / 652 | 4.7 / 2.03 / 681 | 4.8 / 1.91 / 774 | 12.0 / 1.39 / 367 | 7.7 / 1.70 / 264 | 4.8 / 1.72 / 323 |
| 10 | 8.0 / 2.08 / 774 | 4.5 / 2.55 / 722 | 3.7 / 2.50 / 1038 | 9.8 / 1.92 / 520 | 5.0 / 2.11 / 305 | 5.0 / 2.14 / 285 |
| 11 | 4.0 / 2.13 / 432 | 3.3 / 3.11 / 378 | 3.3 / 2.70 / 458 | 6.2 / 1.59 / 247 | 3.0 / 1.94 / 146 | 2.3 / 1.72 / 80 |
| 12 | 5.8 / 1.89 / 424 | 3.4 / 1.92 / 278 | 5.8 / 1.69 / 308 | 9.7 / 1.59 / 233 | 5.9 / 1.61 / 126 | 6.5 / 1.56 / 87 |
| 12 (19-29) | 4.6 / 1.69 / 154 | 2.2 / 2.52 / 152 | 3.7 / 2.20 / 216 | 3.7 / 1.79 / 105 | 2.3 / 1.73 / 119 | 3.0 / 1.43 / 41 |
