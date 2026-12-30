# TK-1125 H-644: a stick whose stop has fired must not keep version 4's order of its coin from being sent

The code of this page is not in the tree (the lever did not pay): tag `archive/tk1125-h644-fired-stop`, srv `bin/alpha-rows.65ef82abb`; Chronicle L-1225 and its correction.

Owner: «выясни как удвоить прибыль без просадки или с малой просадкой» · «или приблизиться к удвоению».

## Result (30.12): no row meets the reading rule on February - July - C stays

**Corrected by the verifier (`docs/research/reviews/tk1125-verifier-2026-12-30-two-levers.md`): this page's rule for "the stick was stopped" (the limit rested, or 0.75 % or more lost) misses 46 | 38 % of the sticks' stops, those where the price came back during the flight. The engine's own exit reason, the verifier's replay on the same lots, 4 ms, judged at the send:**

| | this page's rule | the engine's exit reason |
|---|---|---|
| sticks stopped, a grid | 501 \| 209 | **927.5 \| 336.25** |
| version 4 refused while the holding stick's stop had fired | 25 \| 20 | **69 \| 35** of 292 \| 112 |
| C3, $ against C | -0.2 \| +1.0 % | -0.1 \| +0.9 % |
| C4 | +0.1 \| +4.5 % | **+1.5 \| +7.4 %** |
| C5 (the stick's $ leave the room too) | +0.4 \| +4.5 % | **+2.3 \| +11.0 %** |
| largest fall, C3 - C5 (C 7.17 \| 5.88 %) | 7.61 \| 5.80 - 5.93 | 7.61 \| 5.80 |

- **The word stands:** the rule asks + 5 % $ on both ranges; C4 and C5 reach it on October - December, no row does on February - July (+ 2.3 % at most, with every other exit of a stick counted as a fired stop too).
- **What works:** C5 is a small plus on both ranges at a fall 0.44 point deeper on February - July and 0.08 smaller on October - December. Not counted by the engine's reason: the bad case, the stresses, the other roads. Its place is new days from 30.12, not another look at these.
- Everything below is by this page's own rule and too low where it counts fired stops.


**By this page's rule the lots it meant to bring back are few: at version 4's send the stop of the stick that holds its coin has already fired for only 25 | 20 lots a grid (56 | 85 $, 0.7 | 5 % of C's $), and in C3 the stick's $ still fill most of that room.** All measured on stored filled lots, judged at the send, February - July | 1 October - 18 December 2026, $ on 500 $, four grids / 4.

| 4 ms | $ | against C | fall % | bad case % | risk-reward | lots a grid | first ms missed, $ | half of fast winners missed, $ |
|---|---|---|---|---|---|---|---|---|
| C (frozen) | 8 170 \| 1 701 | - | 7.17 \| 5.88 | 7.21 \| 5.88 | 1.88 \| 2.04 | 3 297 \| 878 | 6 918 \| 1 094 | 4 367 \| 617 |
| C3 | 8 153 \| 1 718 | -0.2 \| +1.0 % | 7.61 \| 5.80 | 7.61 \| 5.80 | 1.89 \| 2.04 | 3 300 \| 880 | 6 925 \| 1 094 | 4 361 \| 631 |
| C4 | 8 180 \| 1 778 | +0.1 \| +4.5 % | 7.61 \| 5.80 | 8.13 \| 5.80 | 1.89 \| 2.04 | 3 342 \| 910 | 6 926 \| 1 116 | 4 359 \| 662 |
| C5 | 8 202 \| 1 778 | +0.4 \| +4.5 % | 7.61 \| 5.93 | 7.61 \| 5.93 | 1.89 \| 2.05 | 3 321 \| 902 | 6 936 \| 1 105 | 4 380 \| 643 |
| version 4 | 4 387 \| 1 370 | - | 7.11 \| 7.14 | 7.34 \| 7.53 | 1.98 \| 2.15 | 1 482 \| 474 | 3 438 \| 697 | 2 343 \| 661 |

What each lacks: C3 the 5 % on both ranges, and it does not stay above C under the stresses (equal with the first ms missed on October - December, 6 $ under with half the winners missed on February - July); C4 the 5 % on both ranges and its bad case on February - July is 0.92 deeper (over 0.5), under C with half the winners missed there; C5 the 5 % on both ranges (+0.4 | +4.5), though it keeps falls within 0.5 and stays above C under both stresses.

**Why** (a count of C's refusals at the send by a second script, not the program; the same script gives the program's $ to 0.1). Version 4 is refused by «coin held by a stick» 293 | 112 times a grid; of them

| the holding stick at version 4's send | lots a grid | the refused lots, $ |
|---|---|---|
| not seen to be stopped | 157 \| 41 | 734 \| 170 |
| stop fired after the send | 111 \| 51 | 191 \| 233 |
| stop fired at or before the send | 25 \| 20 | 56 \| 85 |

So most refusals are by a stick that is still open in the trade, not one on its way out. C3 takes back about 3 | 2 lots a grid, the rest of the 25 | 20 do not fit beside the stick's $ in 500 $; C5 frees those $ and takes about 24 | 24, with 684 | 696 $ out at most, over 500 $ for 168 | 172 ms in a grid over the whole range, the longest 98 | 92 ms.

### The other lines, 4 ms

| | longest losing run | $ without the ten best sticks | $ without the best coin | the most out, $ | both lose in one move: lots a grid ($ of both) |
|---|---|---|---|---|---|
| C | 11 \| 9 | 7 954 \| 1 464 | 7 817 \| 1 506 | 495 \| 495 | 22 \| 8 (-123 \| -51) |
| C3 | 11 \| 9 | 7 944 \| 1 481 | 7 800 \| 1 516 | 495 \| 495 | 24 \| 8 (-162 \| -51) |
| C4 | 11 \| 8 | 7 970 \| 1 541 | 7 822 \| 1 578 | 500 \| 500 | 34 \| 15 (-219 \| -87) |
| C5 | 11 \| 10 | 7 992 \| 1 541 | 7 843 \| 1 576 | 684 \| 696 | 34 \| 16 (-231 \| -100) |
| version 4 | 8 \| 10 | 4 145 \| 1 131 | 4 200 \| 1 216 | 493 \| 454 | - |

The deeper fall on February - July (7.61 against 7.17) is April's in all three; the worst five lots of each range are the same as C's (`double-set.md`).

### Every road and stress, $ (fall %; bad case %), February - July \| October - December

| road | C | C3 | C4 | C5 | version 4 |
|---|---|---|---|---|---|
| 3ms | 9 199 \| 2 243 (7.16 \| 5.17; 7.16 \| 5.24) | 9 203 \| 2 241 (7.37 \| 5.17; 7.37 \| 5.25) | 9 296 \| 2 315 (7.37 \| 5.17; 7.37 \| 5.84) | 9 352 \| 2 300 (7.37 \| 5.60; 7.37 \| 5.95) | 4 948 \| 1 678 (6.03 \| 4.95; 6.52 \| 6.01) |
| 6ms | 6 514 \| 868 (7.32 \| 7.72; 7.80 \| 8.54) | 6 529 \| 869 (7.32 \| 7.70; 7.83 \| 8.44) | 6 545 \| 931 (7.32 \| 7.70; 7.83 \| 8.44) | 6 549 \| 916 (7.32 \| 7.70; 7.83 \| 8.45) | 3 489 \| 843 (7.94 \| 7.97; 9.01 \| 7.68) |
| 8ms | 4 059 \| 624 (9.12 \| 7.69; 9.53 \| 9.39) | 4 062 \| 630 (9.12 \| 7.69; 9.47 \| 9.53) | 4 059 \| 647 (9.29 \| 7.69; 9.59 \| 9.56) | 4 054 \| 584 (9.12 \| 7.70; 9.48 \| 9.63) | 2 376 \| 689 (10.13 \| 6.36; 11.41 \| 7.83) |
| life 0.6 | 7 761 \| 1 762 (7.31 \| 5.94; 7.85 \| 6.68) | 7 762 \| 1 766 (7.48 \| 5.94; 7.95 \| 6.68) | 7 801 \| 1 831 (7.50 \| 5.94; 7.99 \| 6.68) | 7 836 \| 1 812 (7.53 \| 6.08; 8.07 \| 6.68) | 4 242 \| 1 390 (7.30 \| 6.53; 8.08 \| 7.52) |
| life 1.5 | 6 940 \| 1 423 (7.35 \| 6.31; 7.98 \| 7.37) | 6 940 \| 1 432 (7.45 \| 6.29; 7.99 \| 7.23) | 6 961 \| 1 489 (7.51 \| 6.30; 8.13 \| 7.28) | 6 986 \| 1 473 (7.53 \| 6.39; 8.20 \| 7.30) | 3 823 \| 1 200 (7.69 \| 7.01; 8.68 \| 7.84) |
| life 3 | 5 620 \| 1 031 (7.87 \| 6.72; 8.55 \| 8.05) | 5 625 \| 1 042 (7.86 \| 6.71; 8.55 \| 7.97) | 5 631 \| 1 085 (7.90 \| 6.74; 8.57 \| 7.98) | 5 647 \| 1 063 (7.91 \| 6.78; 8.55 \| 8.02) | 3 187 \| 938 (8.31 \| 7.12; 9.52 \| 7.94) |
| first ms missed | 6 918 \| 1 094 (7.21 \| 6.44; 7.21 \| 7.53) | 6 925 \| 1 094 (7.21 \| 6.44; 7.21 \| 7.53) | 6 926 \| 1 116 (7.21 \| 6.44; 7.21 \| 7.53) | 6 936 \| 1 105 (7.21 \| 6.44; 7.21 \| 7.53) | 3 438 \| 697 (7.61 \| 5.01; 8.47 \| 6.20) |
| half of fast winners missed | 4 367 \| 617 (7.98 \| 7.61; 8.53 \| 9.28) | 4 361 \| 631 (8.07 \| 7.51; 8.76 \| 9.23) | 4 359 \| 662 (8.07 \| 7.50; 8.81 \| 9.20) | 4 380 \| 643 (8.06 \| 7.51; 8.77 \| 9.22) | 2 343 \| 661 (7.84 \| 8.18; 8.66 \| 8.18) |
| stop at market | 7 121 \| 1 125 (8.11 \| 8.34; 8.44 \| 9.04) | 7 140 \| 1 150 (7.87 \| 8.15; 8.44 \| 8.88) | 7 180 \| 1 191 (7.87 \| 8.15; 8.43 \| 8.88) | 7 265 \| 1 215 (7.87 \| 8.15; 8.43 \| 8.88) | 3 959 \| 1 109 (7.61 \| 7.23; 8.32 \| 7.56) |

### By month, 4 ms: the largest fall inside the month, % (the month's profit, $)

| row and side | Feb | Mar | Apr | May | Jun | Jul | Oct | Nov | Dec 1-18 |
|---|---|---|---|---|---|---|---|---|---|
| C all | 4.64 (346) | 5.43 (702) | 6.99 (1 993) | 3.46 (1 654) | 3.56 (2 315) | 7.17 (1 147) | 5.84 (936) | 4.21 (429) | 5.80 (337) |
| C long | 2.24 (252) | 4.74 (444) | 4.68 (1 404) | 4.48 (1 301) | 3.73 (1 595) | 7.16 (897) | 3.99 (659) | 3.98 (180) | 4.81 (211) |
| C short | 6.44 (94) | 4.78 (259) | 6.98 (589) | 2.64 (353) | 2.87 (720) | 4.14 (250) | 5.98 (277) | 3.71 (248) | 2.91 (126) |
| C3 all | 4.64 (346) | 5.43 (702) | 7.61 (1 969) | 3.46 (1 654) | 3.56 (2 323) | 7.17 (1 147) | 5.54 (953) | 4.21 (429) | 5.80 (337) |
| C3 long | 2.24 (252) | 4.74 (444) | 4.68 (1 396) | 4.48 (1 301) | 3.73 (1 603) | 7.16 (897) | 3.99 (659) | 3.98 (180) | 4.81 (211) |
| C3 short | 6.44 (94) | 4.78 (259) | 7.44 (573) | 2.64 (353) | 2.87 (720) | 4.14 (250) | 5.98 (293) | 3.71 (248) | 2.91 (126) |
| C4 all | 4.64 (346) | 5.43 (701) | 7.61 (1 970) | 3.46 (1 648) | 4.16 (2 348) | 7.17 (1 155) | 5.54 (973) | 4.21 (469) | 5.80 (336) |
| C4 long | 2.24 (252) | 4.74 (442) | 5.09 (1 398) | 4.48 (1 299) | 3.73 (1 619) | 7.16 (905) | 4.68 (665) | 3.98 (217) | 4.81 (217) |
| C4 short | 6.44 (94) | 4.78 (259) | 7.44 (572) | 2.64 (349) | 3.28 (729) | 4.14 (250) | 5.98 (308) | 3.90 (252) | 3.27 (119) |
| C5 all | 4.64 (346) | 5.43 (700) | 7.61 (1 990) | 3.51 (1 656) | 4.45 (2 335) | 7.17 (1 162) | 5.54 (996) | 4.21 (469) | 5.93 (313) |
| C5 long | 2.24 (252) | 4.74 (442) | 4.68 (1 416) | 4.48 (1 303) | 3.73 (1 598) | 7.16 (912) | 4.98 (666) | 3.98 (214) | 5.60 (207) |
| C5 short | 6.44 (94) | 4.78 (259) | 7.44 (574) | 2.64 (353) | 3.13 (737) | 4.14 (249) | 5.98 (330) | 4.34 (255) | 4.00 (106) |
| version 4 all | 4.86 (271) | 5.08 (485) | 5.86 (1 201) | 4.54 (834) | 4.64 (1 061) | 7.11 (523) | 5.68 (775) | 3.57 (417) | 7.14 (178) |
| version 4 long | 1.97 (182) | 3.68 (320) | 6.12 (730) | 3.25 (640) | 5.62 (690) | 6.96 (359) | 6.35 (490) | 1.98 (211) | 5.50 (108) |
| version 4 short | 4.45 (89) | 5.02 (165) | 4.22 (470) | 2.96 (194) | 3.22 (370) | 6.57 (164) | 5.23 (285) | 2.76 (206) | 3.27 (70) |

### By side, 4 ms: $ (fall %), February - July \| October - December

| row | long | short |
|---|---|---|
| C | 5 893 (7.16) \| 1 050 (4.81) | 2 277 (6.98) \| 651 (5.98) |
| C3 | 5 892 (7.16) \| 1 050 (4.81) | 2 261 (7.44) \| 667 (5.98) |
| C4 | 5 916 (7.16) \| 1 099 (4.81) | 2 264 (7.44) \| 679 (5.98) |
| C5 | 5 924 (7.16) \| 1 087 (5.69) | 2 278 (7.44) \| 691 (5.98) |
| version 4 | 2 922 (6.96) \| 809 (6.35) | 1 465 (6.57) \| 562 (5.23) |

Rows `tools/p42/tk1125/double-set/h644.rows`, output `stop-frees/h644-rows.tsv`, program `bin/alpha-rows.65ef82abb --extra` (`tools/p42/tk1125/fast-rows/h644.sh`; its C and version 4 lines are `double-set/send-rows.tsv`'s byte for byte). Not counted: the plain larger version 4 and the paired share; the unfilled orders' hold on the room.

## The rules, as written before any $

Written before any $ of the rows below was computed (pushed at bacafbcee).

**Thesis.** When a blow runs from 3 to 5 %, the stick's stop (a quarter of its blow, 0.75 - 1.25 %) has traded before version 4's order is sent. At that send the robot knows the stick is being closed: the sale takes the flight and at most 100 ms. Refusing version 4 there gives away its lot; freeing the coin brings the lot back without a deeper fall. False if the returned lots earn under 5 % of C's $ on either range, or deepen the fall or the bad case by over 0.5 point.

Where the number comes from (not of this page, `t3/tk1125-double-days`): judged at the send, the sticks take 519 lots, 1 872 $, away from version 4 by «coin already held», 1 February - 29 December.

## Rows

All are judged at the send (`fast-rows.md`): `d4 life=40 caps=300 room=500` with the keys beside.

| row | rule | keys |
|---|---|---|
| version 4 | the ruler | `v4` |
| C (frozen) | a coin is held until the stick's sale is filled | - |
| C3 | a stick whose stop's trigger print is at or before the other order's send neither holds its coin nor blocks; its $ count in the 500 $ room until sold | `fired=coin` |
| C4 | C3, and version 4's order that does not fit is sent at what the room leaves, 20 $ or more, not refused | `fired=coin part=20` |
| C5 | C3, and the fired stick's $ leave the room at the trigger too; more than 500 $ is out while the sale flies | `fired=room` |

- «The other order» is version 4's or another stick's. **The mirror does not change:** a stick's send while version 4 holds the coin stays refused, whether or not version 4's stop has fired.
- One ms: a trigger at the same ms as the send frees.

## What the table holds of a stop

The tables have no word on how a lot left, so it is inferred:

- **the stick was stopped** when its exit with the limit at the stop differs from its exit sold at once (the limit rested), or when the at-once sale lost 0.75 % or more (the smallest stop of a 3 % blow);
- **the trigger** = the at-once sale's ms less the flight of the table;
- **what the robot sees** = the trigger print's ms, in the clock of the table's sends: a send is the signal print's ms and the flight is the road, so the news of the stop and of version 4's signal are late alike;
- **not seen by this rule:** a stopped stick whose limit took at once and lost under 0.75 %. It is sold one flight after the trigger, so it holds its coin those few ms in C3 - C5 too (against C3 - C5).
- A stick that left otherwise and lost 0.75 % or more would be taken for stopped; on 4 ms lots, February - July, the sticks are 8 623: 1 568 with a rested limit, 435 more by the loss.

## Read

February - July and 1 October - 18 December 2026 only; the 72 days (August, September, 19 - 29 December) and 2025 are not read for the choice. For each row and range: $, fall, bad case, risk-reward, by month and side; roads 3, 4, 6, 8 ms and as in life (news + 0.6, 1.5, 3); first ms missed; half of the fast winners missed; every stop at once; the worst lots; the longest losing run, $ without the ten best sticks and without the best coin; the most out and, for C5, for how long over 500 $.

**Both lose in one move:** a stick and a version 4 lot of one coin and side, version 4 sent within 60 s after the stick's fill, both with a result under 0: how many a grid, their $ together. The row's fall beside C's says what it does to the fall.

## The reading rule

A row is better than C when, on each of the two ranges, at 4 ms:

1. it gives at least 5 % more $ than C;
2. its fall and its bad case are no more than 0.5 point deeper than C's;
3. it stays above C in $ with the first ms missed and with half of the fast winners missed.

A row that meets this is named as better; none meeting it is said so, with what each row lacks. The other roads are shown, not part of the rule.
