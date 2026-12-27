# TK-1125 / H-610, H-611: long and short on their own coins

Owner: «я думаю что можно попробовать развести лонг и шорт. глянь как по разному у них выглядят кривые» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии».

**Plan, written before this reader's numbers. Not blind:** the coordinator's quick count was seen first (cell 1504, usual clock, no deposit limit, border 20 % picked after 8 classes): live + the quiet long line 3 427 / fall 77 against 2 230 / 74 (February - July) and 1 245 / 102 against 1 058 / 52 (October - 18 December). Both ranges are seen; a pick here is a candidate.

## Data and rules

- Stored lots of cell 3404 (live, one clock), every contract; charge of an exit without a book from cell 1504; LYNUSDT and the BABYUSDT lot out; four grids / 4. No engine run.
- **One 500 $ deposit held**: a lot is taken if it fits beside what is still open, in the order of the fills; long and short share it unless a row says two deposits.
- **List** = the live rule's fine step. **Quiet** = outside the list, long, the day before's high over low of minute closes under 20 %.
- Gate: live = 2 141.19 $ / 1 119.75 / 68.06 (February - July), 954.20 / 406.25 / 52.41 (October - 18 December).

## Rows

1. Quiet long alone; live + it; live + all outside long; live short alone; live long + quiet long; the last two as two deposits of 500 $ and as one (= live + quiet). Outside short quiet alone beside, for the why.
2. Border 10 / 15 / 20 / 25 / 30 / 40 % and none; the same by the day before's $ under 5 / 10 / 20 / 50 M$.
3. Quiet lots open at once capped at 1 / 2 / 3 / 5.
4. Is the money real: our size against the $ in the book within 1 % on the side we hit at the exit; the exit's cost (the engine's price less the walked one) beside live's; the line at 100 / 250 / 500 $ a lot at most; at twice the exit cost; lots filled in the first ms apart; the price step as a share of the stop; $ traded at our price or beyond within 100 ms of the fill against our size.
5. Why: the stick's size, the best and worst price after the fill, long against short on the same quiet coins, BTC in the same minute.
6. Assembly in one deposit: K (a coarsened coin kept by its step before, H-606), Z (H-602: a turn later than 10 ms, taken back 10 ms after the send), half out at 2.5 %, the quiet long line outside the live list, under each cap. All combinations; long and short together and apart. Amended before the run, after the H-606 critic (`t3/tk1125-step-change-critic` @ 59c658dff): the assembly's K is **Ke**, the step known the evening before; **Kc**, the same with the February - July coarsenings carried into October - December, is the row beside; **Kb**, K at the blow as the step-change page has it, is shown alone.
7. Bands of each row less live by 3-day blocks and by coins; without the three coins that add most; without 5 December; without 23.10 19:55 - 24.10 01:30 (UTC); months. The number of rows read.

## Prediction

- Live + quiet long beats live in $ on both ranges; on October - December its fall is about twice live's without a cap, and a cap of 3 to 5 brings it near live's.
- The money of the quiet line survives double exit cost on February - July and loses most of it on October - December.
- The full assembly beats live in $ on both ranges with a fall not above live's on February - July.

## Result

**Best working variant: T+Q**, the live list, half out at 2.5 %, and the quiet long line outside the list, all in one 500 $ deposit. More $ than live at a smaller fall on both ranges. The list's own rule is not moved.

| $ / fall, one 500 $ deposit | February - July | October - 18 December |
|---|---|---|
| live | 2 141 / 68 | 954 / 52 |
| live + quiet long | 3 343 / 84 | 1 064 / 63 |
| **T+Q** | **3 368 / 63** | **1 108 / 43** |
| Kc+T+Q (K with the carried coarsenings) | 3 611 / 63 | 1 208 / 50 |
| full: Ke+Z+T+Q, cap 2 | 3 549 / 49 | 1 003 / 58 |
| full: Kc+Z+T+Q, cap 2 | 3 549 / 49 | 1 033 / 58 |
| T+Q sized to live's fall | 3 633 | 1 354 |
| Kc+T+Q sized to live's fall | 3 896 | 1 268 |
| Ke+Z+T+Q cap 2 sized to live's fall | 4 949 | 912 |

«Sized to live's fall» = $ × live's fall / the row's fall; the deposit is not dealt again at the new size.

T+Q less live: +1 227 [885 .. 1 571 by 3-day blocks; 813 .. 1 679 by coins] and +154 [-128 .. 439; -56 .. 373]. Kc+T+Q less live: +1 470 [1 049 .. 1 936; 963 .. 1 989] and +254 [14 .. 510; -8 .. 560]. So February - July holds; October - December is up, not told from zero. A pick from many rows on seen days: a candidate.

Kc's October - December edge over Ke is IRYSUSDT's: without its carried memory Kc+T+Q is 1 149 $ / fall 50, not 1 208 (59 $ of the row, under Ke+T+Q's 1 153); Kc alone 1 047, not 1 093 (Ke 1 059); Kc+Z+T+Q cap 2 1 004, not 1 033 (`long-line/no-irys/compare.tsv`: the same reader, IRYSUSDT's rows left out of the carried range's `list/days.tsv`).

Why it pays (measured beside, the cause is a guess): the line adds lots that live never takes, on coins that stood still the day before. On the same coins the fall that comes back pays and the rise does not: long R 0.43 against short 0.17 (91 coins, February - July), 0.18 against -0.02 (82 coins, October - December). The take of half then cuts the fall the added lots bring.

## Long and short apart

| $ / fall | February - July | October - December |
|---|---|---|
| live long | 933 / 80 | 572 / 32 |
| live short | 1 192 / 57 | 429 / 68 |
| quiet long alone | 1 200 / 70 | 133 / 67 |
| quiet short outside alone | 308 / 94 | -36 / 165 |
| live, two deposits | 2 125 / 71 | 1 001 / 52 |
| live + quiet long, two deposits | 3 319 / 82 | 1 112 / 63 |

- Months, February ... July: live long 38 / -52 / 271 / 259 / 312 / 103; live short 89 / 86 / 371 / 193 / 213 / 240; quiet long alone 42 / 186 / 241 / 264 / 255 / 212 (all six up). October ... December: live long 423 / 44 / 105; live short 176 / 223 / 30; quiet long 71 / 28 / 35.
- A deposit for each side changes little: -17 $ and +46 $ on live.
- Short on quiet coins outside the list does not pay.

## Border and cap

- February - July, border 10 / 15 / 20 / 25 / 30 / 40 % / none: $ 2 876 / 3 058 / 3 343 / 3 458 / 3 473 / 3 644 / 4 074, fall 78 / 84 / 84 / 88 / 88 / 88 / 118, R of the added lots 0.62 / 0.46 / 0.49 / 0.46 / 0.42 / 0.43 / 0.33. Every border is above live.
- October - December: $ 1 075 / 1 052 / 1 064 / 1 076 / 1 110 / 1 200 / 1 244, fall 63 / 64 / 63 / 63 / 63 / 67 / 85, R 0.22 / 0.12 / 0.13 / 0.12 / 0.14 / 0.18 / 0.14. No border is better than its neighbours: 20 % is not a special number.
- By the day before's $ instead of the range: on October - December the added R is 0.02 .. 0.10, weaker than by range.
- Lots far from live's quiet coins also earn; they bring the fall. «A coin that swung 40 % goes on» is not shown: they pay less per lot, not a loss.
- A cap on quiet lots open at once does nothing beside live: cap 2, 3, 5 and none are the same, cap 1 loses 10 $ / 6 $. The 500 $ deposit is already the cap. With Z it matters on October - December (Z+Q: fall 90 without, 65 at 2), because Z frees room in the deposit.
- 5 December: 80 quiet lots offered, 46 fit the deposit, +40 $. The worst evening of February - July (25 May) offered 19, -19 $.

## Is the money of a thin coin real

| quiet long outside, against live's list long / short | February - July | October - December |
|---|---|---|
| our size / $ in the book within 1 % at the exit, median | 2.5 % (1.7 / 1.4) | 3.4 % (1.0 / 1.0) |
| the same, 9th decile | 13 % (7 / 6) | 50 % (6 / 7) |
| lots larger than that $, their $ | 8 of 500, -32 $ | 18 of 246, -59 $ |
| exit cost against the engine's price, bps, mean | 18 (27 / 22) | 33 (20 / 33) |
| price step as a share of the stop, median | 1.6 % (0.3) | 2.0 % (0.3) |
| lots with $ traded at our price or past it in 100 ms ≥ our size; ≥ 10 sizes | 504; 393 of 508 | 228; 160 of 246 |
| filled in the first ms: lots, R; later: lots, R | 73, 0.74; 436, 0.43 | 29, 0.50; 217, 0.11 |

- A lot of 100 $ at most: the line adds 433 $ (from 1 196) and 55 $ (from 122). At 250 $: 1 003 and 99.
- Twice the exit cost: the line adds 943 $ and -42 $; the fall goes to 104 and 119. October - December does not survive it.
- Without the first-ms fills October - December's line is weak (R 0.11).

## Why: the groups, lots at their own result, no deposit

| group | Feb - Jul: lots, R | Oct - Dec: lots, R |
|---|---|---|
| quiet long outside | 508, 0.48 | 246, 0.15 |
| loud long outside | 528, 0.21 | 257, 0.11 |
| quiet short outside | 317, 0.19 | 216, -0.04 |
| loud short outside | 312, 0.34 | 189, 0.08 |
| list long | 517, 0.36 | 160, 0.72 |
| list short | 611, 0.40 | 253, 0.35 |

- The 5 % stick is the same size in all groups (6 .. 6.5 % median), and so is the best price after the fill (2.5 .. 3.3 %): the difference is not a bigger bounce.
- BTC in the same minute is within 0.2 % for 486 of 508 quiet longs (February - July): the coin falls alone. October - December: 135 flat (R 0.14), 92 with BTC down (R 0.04), 19 with BTC up (R 0.79).

## Assembly: each lever

Added in turn, one deposit (cap 2 where Q is in):

| $ / fall | February - July | October - December |
|---|---|---|
| live | 2 141 / 68 | 954 / 52 |
| + Ke | 2 520 / 67 | 1 059 / 47 |
| + Z | 2 480 / 48 | 946 / 50 |
| + T | 2 454 / 51 | 962 / 49 |
| + Q | 3 549 / 49 | 1 003 / 58 |

What each adds on top of the other three:

| $, fall | February - July | October - December |
|---|---|---|
| Ke | +213, 0 | +30, +11 |
| Z | -62, -14 | -122, +8 |
| T | -130, -19 | +79, -19 |
| Q | +1 095, -2 | +41, +8 |

Alone on live: Ke +379 / +105, Kc (October - December) +138, Z +17 / -54, T +109 / -1, Q +1 201 / +110 $.

- **Z does not carry over**: with the quiet line it costs $ on both ranges, and on October - December the full set sized to live's fall is below live (912 against 954). That is why the best variant is without Z.
- Every one of the combinations, the caps, one and two deposits, long and short: `assembly.tsv`.

## Attack

| less live, $ | T+Q | Kc+T+Q |
|---|---|---|
| February - July: without its three best coins | +985 | +1 159 |
| October - December: without its three best coins | +68 | +99 |
| October - December: without 5 December | +67 | +175 |
| October - December: without 23.10 19:55 - 24.10 01:30 | +133 | +190 |

- Months, T+Q less live: February ... July +75 / +254 / +181 / +217 / +278 / +221; October ... December +50 / +12 / +93.
- Rows read: 12 445 lots of four grids on 302 coins, 5 283 on 225. Both ranges seen; the best is taken from dozens of rows.
- Live + quiet long by the same cuts: +1 201 (+973 without three coins) and +110 (+24 without three coins, +77 without 5 December). Without the take, October - December rests on a few coins.

## The plan's prediction

- Live + quiet long above live in $ on both ranges: yes. Fall on October - December twice live's without a cap: no, 63 against 52, and a cap changes nothing.
- The quiet money survives twice the exit cost on February - July and not on October - December: yes.
- The full assembly above live in $ on both ranges, fall not above on February - July: yes (October - December only +49, fall 58 against 52).

## Not checked

- No engine run: the added lots are the stored lots of cell 3404, which already hold every contract.
- The robot's queue: $ traded is seen, our place in it is not.
- Days after 18 December, August, 1 - 13 September: not read.
- The stored book of the exit is the vendor's snapshot, not our own capture.

Tables: `long-line/<range>/{counts,rows,borders,caps,compare,assembly,why,sides,real,size,evenings}.tsv`. Reader: `alpha-look long-line` (`looks/src/longline/`), 387 s for both ranges on 2 threads of srv; live reproduced first on both. Ke, Kbc and Kb as measured here match the H-606 critic's within 2 $.

## H-614, H-615: the plan, pushed before the numbers

Owner: «просто поищи как бороться с такими пидорасами как сирен». **Not blind:** the critic's counts were seen first (4 hours under 10 %: 3 341 / 64 and 1 242 / 54 against live 2 141 / 68 and 954 / 52, found among 60 rules on both ranges). Stored lots, no engine run; one 500 $ deposit a grid; the 0.01 % rule stays; nothing is chosen for live.

- **Reading rule:** a row pays when its $ at live's fall ($ x live's fall / the row's) are above live's on both ranges. Every row read is counted.
- **The 31 January hole.** Lots of 1 February are left out of every new book (a window before them reaches a closed day), and no bar or tick before 1 February is read. The gate (live 2 141.19 / 68.06) is checked with them first.
- **H-614:** beside live, a long outside the list on a coin whose minute closes of the 240 minutes completed before the stick's minute stayed within 10 % (max / min - 1). A coin with no minute bars in 2026: the closes are the last print of each minute in the tick store. No window at all: not in the line, counted.
  - borders 5 / 10 / 15 / 20 % x windows 1 / 2 / 4 / 8 / 24 h: a slope is wanted, no cell is picked;
  - months; coins up and down and without the ten best; the line's exit cost twice; 4 and 8 ms (live and the line on the same clock); the worst lot;
  - the row with: the order's life 1 s (the engine's own 1 s run, every lot); the half at 2.5 % on the list alone; both; the site's risk set on the list (L, LS, LST) with the line as it is beside.
  - 19 - 25 December apart, from the stored lots of the week's book, if they hold every contract.
- **H-615:** the same 4-hour range inside the list, long and short apart, classes 0-5 / 5-10 / 10-20 / 20-40 / over 40 %: lots, R, $, minuses, the loss over the plan (the $ past 5 of the lots that lost more than 5, and their count). SIRENUSDT, RAVEUSDT, POWERUSDT, IRYSUSDT lot by lot. Size rows, every list lot: size x min(1, B / range), B = 20 % (named), 10 % and 40 % beside; all sides and long alone; raw and at live's fall; SIRENUSDT's own fall in each.
- **Assembly:** live + H-614 (10 %, 4 h) + the H-615 size row that pays on both ranges, if one does, + Ke + Z, lever by lever, one deposit, raw and at live's fall.
