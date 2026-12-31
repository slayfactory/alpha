# TK-1125 critic: H-646, version 4's order at the room left beside a stick

Reviewed: `kb/task/TK-1125/room-left.md`, `room-left/rows.tsv`, `stress.tsv` @ 78fc5c0d8 (CI: GC and Quality green on that SHA).

**Verdict: FIX, texts only. The numbers stand and so does the choice of B. The gain is a lever on the late ranges (an added $ at risk earns 1.6 | 1.7 times what C's earns) and more of the same bet on February - July (0.76 against 0.78). Register B beside C, print A as a label. Bank: candidate.**

Owner: «выясни как удвоить прибыль без просадки или с малой просадкой» · «или приблизиться к удвоению» · «что угодно кроме можешь юзать как взлом системы но не просадку» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии»

Scope vs owner words: «или приблизиться к удвоению» - over version 4 on the same days C makes x 1.87 | 1.25 | 1.39, B x 1.94 | 1.39 | 1.54, A x 2.00 | 1.47 | 1.63. On February - July A is the doubling, at a fall of 8.70 against version 4's 7.11 %.
Speed first: no engine; the stored 4 ms lots and sent orders replayed, ranges in parallel, 10 s a pass.
Drop basis: 2 conditions (no order under 5 $; B's cut to version 4's own risk), 0 checked as detectors, 0 only label, 2 reject: the floor alone 1 | 0 | 0 filled orders a grid in A, both together 27 | 9 | 11 in B. Both ours. A beside B shows the row without the second.
False positive: of the added lots' $ October - December holds 26 % in A and 27 % in B, the best month (April) 16 | 16 %, the ten best sticks 11 | 14 %. No period carries it.
False negative: half of the room left is the steadier outsider: fall +0.42 | -0.08 | -0.60 against C, inside half a point on all three ranges, for 265 | 147 | 125 $ less than A.
Axes: the gain = true plus on the late ranges. "Falls less on the 72 days" = false plus. "+33 $, so little is left" = half a false minus (section 2).

All figures: February - July | 1 October - 18 December | the 72 days, 4 ms, $ a grid on 500 $, launch brake, seen days.
**Gate:** my own replay with every sent order holding its room gives C, A and B to the dollar, their falls and lots on all three ranges and on the eleven months.

## 1. Lever or paid risk?

| over C | A | B |
|---|---|---|
| $ | +7.0 \| +17.6 \| +17.3 % | +3.9 \| +11.7 \| +10.6 % |
| $ at risk at the stops, summed over lots | +7.2 \| +10.5 \| +10.8 % | +3.9 \| +6.2 \| +6.3 % |
| hours of $ held | +5.4 \| +8.8 \| +9.6 % | +3.1 \| +5.2 \| +5.7 % |
| mean of the ten largest falls | +5.6 \| +3.4 \| +6.7 % | +2.8 \| -1.1 \| -0.8 % |
| $ per $ of the largest fall (C 227 \| 56 \| 58) | 200 \| 67 \| 71 | 216 \| 63 \| 66 |

- **February - July: more of the same bet.** An added lot earns 0.76 $ per $ at risk, all of C 0.78. Each extra $ of the largest fall brings 75 $ in A and 98 in B, where C's own brings 227.
- **Late ranges: a lever.** 0.92 | 0.87 $ per $ at risk against C's 0.56 | 0.52.
- **It uses idle room.** The most out stays 500 $. Filled orders refused for room go 57 -> 59 | 88 -> 90 | 180 -> 177.
- **Off zero by 3-day blocks (95 %):** A +574 [392 .. 764] | +289 [163 .. 429] | +338 [206 .. 483]; B +319 [212 .. 437] | +192 [104 .. 291] | +206 [124 .. 295].

**The pair on one coin**

| | A | B |
|---|---|---|
| the two orders together, mean $ (version 4's own order there: 307 - 340) | 469 \| 483 \| 456 | 395 \| 409 \| 391 |
| their risk at the stops over version 4's own | 1.31 \| 1.27 \| 1.26 | 1.0 |
| both lose, share of pairs | 30 \| 29 \| 27 % | 30 \| 28 \| 27 % |
| the worst pair, $ | -39.9 \| -10.6 \| -20.7 | -34.8 \| -15.0 \| -20.5 |

**The deeper fall is one coin.** TACUSDT, 11 July: the stick loses 28.8 $, version 4's order sent 3 ms later 11.0 more. One coin takes 8.0 % of the deposit in A, 7.0 in B, 5.8 in C. Without TACUSDT the falls are C 6.99, A 7.40, B 7.08 % (hindsight, a label). On February - July at 3 ms, at 6 ms and with stops at once A's fall is +0.21, -0.06 and -0.35 from C's.

**It is still a real cost.** With the 3-day blocks of February - July redrawn A falls deeper than C by over half a point in 73 % of the draws and B in 52 %; on the late ranges 10 | 11 % and 2 | 1 %.

**"Down on the 72 days" is not protection.** C's 6.74 is the mean of four grids at 7.28, 6.13, 7.42 and 6.14. In redraws A is -0.07 from C there and B -0.16: level.

## 2. The weakest spot: the first ms

**The gain stands on two first milliseconds, version 4's and the stick's.** The added lots filled in the first ms after the arrival make 30 | 68 | 51 % of the added $; in C's own lots that share is 18 | 44 | 35 %.

| A over C, $ (added lots a grid) | February - July | 1 October - 18 December | 72 days |
|---|---|---|---|
| nothing missed | +574 (292) | +316 (112) | +298 (117) |
| only version 4 misses its first ms | +369 (187) | +124 (45) | +175 (54) |
| only the sticks miss theirs | +373 (169) | +60 (20) | +105 (39) |
| both miss | +314 (129) | +33 (13) | +76 (26) |

- **The added lot does not turn bad, its occasion goes.** A stick that did not fill does not hold the coin, and C sends version 4 whole by itself: on October - December C even gains, 1 701 -> 1 775 $. The lots that are left pay as before, 2.4 | 2.5 | 2.9 $ each against 2.0 | 2.8 | 2.5.
- **So +33 $ is what the rule adds in that world, and the danger is C's, not the rule's:** there C itself keeps 1 094 of 1 701 $.

**What the robot's log shows first: the sticks' fills, not the added orders.** One grid; "to tell" = 5 % false alarm, 90 % caught; a model from the stored rates.

| of 100 orders sent | filled | of them in the first ms | if we miss that ms | orders to tell | days |
|---|---|---|---|---|---|
| sticks, 47 \| 38 \| 56 a day | 25 \| 19 \| 19 | 7 \| 12 \| 9 | 18 \| 7 \| 10 | 315 \| 69 \| 133 | 7 \| 2 \| 2 |
| version 4 beside a stick (B), 2.6 \| 2.6 \| 2.7 a day | 56 \| 51 \| 55 | 21 \| 31 \| 29 | 35 \| 20 \| 26 | 48 \| 18 \| 23 | 18 \| 7 \| 9 |

Write for each order: sent, acknowledged, filled, and the first print at its price after the acknowledgement.

## 3. Which row to register: B

**B, with A printed beside it as a label.**
- The rule written before the numbers picks B, and nothing I counted overturns it.
- B asks nothing of a fill report: both orders and both stops are known at the send.
- The same lots are in both (478 of A's 524 on the eleven months), so the days test one thing. By 3-day blocks B stands 5.5 | 3.9 | 4.6 spreads off zero, A 6.0 | 4.1 | 4.6. A second registration would buy nothing; a printed label is free.
- The owner rules out paying with the fall. A pays 1.53 points on February - July, B 0.66.

**Forms between and beside them** (11, my count on seen days; nothing is chosen from it):

| form | $ over C, % | fall over C |
|---|---|---|
| B | +3.9 \| +11.7 \| +10.6 | +0.66 \| -0.08 \| -0.23 |
| the pair at 1.1 of version 4's risk | +4.9 \| +14.0 \| +13.1 | +0.92 \| -0.08 \| -0.42 |
| at 1.25 | +5.9 \| +16.3 \| +15.1 | +1.34 \| -0.08 \| -0.37 |
| at 1.5 | +6.6 \| +17.2 \| +16.6 | +1.53 \| -0.08 \| -0.37 |
| A | +7.0 \| +17.6 \| +17.3 | +1.53 \| -0.08 \| -0.34 |
| the pair at most 5 $ of risk | +4.8 \| +12.9 \| +13.1 | +0.74 \| -0.08 \| -0.48 |
| at most 6 $ | +6.3 \| +16.9 \| +16.2 | +1.29 \| -0.08 \| -0.37 |
| half of the room left | +3.8 \| +8.6 \| +10.9 | +0.42 \| -0.08 \| -0.60 |
| A at full size, B under the brake | +6.6 \| +18.9 \| +15.1 | +1.67 \| -0.08 \| -0.08 |
| A if the stick's stop has fired, else B | +5.3 \| +14.4 \| +13.1 | +0.66 \| -0.08 \| -0.09 |
| only if it has fired | +3.6 \| +9.1 \| +9.9 | +0.23 \| -0.08 \| -0.09 |
| A if the price is past the stick's stop, else B | +5.8 \| +14.5 \| +14.2 | +1.67 \| -0.08 \| -0.34 |
| only if the price is past it | +4.9 \| +11.4 \| +11.7 | +1.67 \| -0.08 \| -0.34 |

- **None makes + 5 % at half a point of fall on February - July.** The multiples between B and A are one dial: $ and fall rise together.
- **"A if the stop has fired, else B" looks best and is not a robot's rule yet.** In 76 of 146 | 20 of 53 | 33 of 61 such lots the stick's fill is under 4 ms old at the send, so its report may not be in. Read from the price alone its fall on February - July goes to 8.85 %.

**Label: candidate.** B is above C on every range, month, road and stress that was read; it misses its own bar on February - July (+3.9 % for 5, +0.66 for 0.5), so it is not "works". Two marks for unseen days, before any is read:
- B - C over 0 $. At the seen size that is two spreads off zero after 24 | 21 | 14 days; expect less than the seen size.
- The fall is not judged on under two months: on February - July one coin made it.

## 4. The blow at the stick's send

**Neither a rule nor noise: arithmetic.** Version 4 signals at a blow of 5 %, a stick's stop is a quarter of its blow away. A stick of blow b that runs on to 5 % has passed its stop when b x 1.25 is under 5, so when b is under 4 %.

| sticks that ran on, blow at the send | under 4 % | 4 - 4.25 % | over 4.25 % |
|---|---|---|---|
| stop already fired at version 4's send, share by quarter-point band | 0.60 - 0.92 | 0.44 - 0.62 | 0.10 - 0.35 |
| $ | -181 \| -37 \| -175 | +8 \| +33 \| +2 | +463 \| +101 \| +131 |

- **The sign holds** in 11 of 12 bands under 4 % and in 12 of 12 from 4 % up. It is no chance reading.
- **But "ran on" is known only afterwards.** At the stick's send every band earns, 0.5 - 3.3 $ a stick.
- **What is known at the send is the chance that version 4 comes:** from 4 | 12 | 11 % at 3 - 3.25 % to 64 | 85 | 78 % at 4.75 - 5 %.
- **It does not help the size.** In row A sticks of 4.5 % and over held to 150 $ give -325 | +27 | -2 $; those under 3.5 % at 150 $ give -493 | -22 | -151 $.

## Texts to change in `room-left.md`

1. **The bold result line, add:** "On February - July the added lots earn what C's earn per $ at risk (0.76 against 0.78); on 1 October - 18 December and the 72 days 1.6 | 1.7 times that (0.92 | 0.87 against 0.56 | 0.52)."
2. **"Which of the two", add:** "A is printed beside B as a label, not registered. The deeper fall of both is TACUSDT, 11 July; without it C 6.99, A 7.40, B 7.08 %."
3. **After the months or the stresses, add:** "The smaller fall on the 72 days is not protection: C's four grids there are 7.28, 6.13, 7.42 and 6.14."
4. **"The first 1 ms of fills is most of the gain" ->** "With the first 1 ms missed the added lots go from 292 | 112 | 117 a grid to 129 | 13 | 26: a stick that did not fill does not hold the coin, and C sends version 4 by itself. The lots left pay as before."
5. **"What runs on from under 4 % loses ..." ->** "The border is arithmetic: 5 % / 1.25 = 4 %, under it a stick that runs on has passed its own stop. «Ran on» is known only afterwards; no rule in it."
6. **Card line 21 and the bank row:** candidate, B; A a label.

## Development

- **What works:** the room beside a stick is idle and version 4's order earns in it on every range. Take B into C's reading of 2025 and of the days from 30.12.
- **Next by size:** the first ms. It holds 607 | 550 $ of C's own on the late ranges, against 192 | 206 from this lever. The road and the robot's place in the queue are worth more than any form above.
- **Outsiders kept:** half of the room left (the smallest fall that needs no report); "A if the stop has fired, else B", once the robot's log says how old a fill report is when version 4 is sent.
- **Not checked by me:** the forms at 3 and 6 ms and as in life, the size step and smallest order of each coin, 2025, new days. Looks on these seen days so far: about 10 of the critic before, 2 of the page, 13 of mine (11 forms, 2 ceilings).
