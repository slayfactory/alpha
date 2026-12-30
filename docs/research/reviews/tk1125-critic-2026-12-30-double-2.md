# TK-1125 critic, second reading: the one cell of the doubling to freeze

Reviewed: `t3/tk1125-double-set` @ 61e48cb53, `kb/task/TK-1125/double-set.md`, items 9 and 11 - 16 (H-642), against the frame `double.md`. My first record: `tk1125-critic-2026-12-30-double.md`.

Owner: «выясни как удвоить прибыль без просадки или с малой просадкой» · «или приблизиться к удвоению» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии»

**Verdict: FIX, 9 texts (section 7). Freeze B with version 4's own room: every stick at most 300 $, its order lives 40 ms, 500 $ out at a time. 8 621 | 1 888 $ (x 1.98 | x 1.38), fall 7.17 | 5.80 %. Its path falls less than version 4's own (7.11 | 7.14 %, bad case 7.18 | 5.80 against 7.34 | 7.53).**

**The 72 days (August, September, 19 - 29 December) were not opened:** not the branch `t3/tk1125-double-days`, not its page, tables or units. The choice rests on February - July (FJ) and 1 October - 18 December (OD) only, so those days stay its check. The 2025 days were not opened either.

$ on one 500 $ deposit a grid, mean of the four grids, launch brake, 4 ms unless said. Stored lots are measured. A redraw, a planted lot and a road as in life are a model.

**Gate.** `alpha-rows` (9cdbd67d0, the cell again on ed969be1b) gives the page's version 4, D4, D4 40 ms, A and B to the dollar. My own small replay in Rust reads the same lot tables apart from the program: 4 352 | 1 365, 10 127 | 2 231, 9 206 | 2 200, 8 573 | 1 972 $, within 0.3 %, falls equal to 0.01 point. The chosen cell was run by both: 8 621 | 1 888 and 8 618 | 1 886 $. Both read one set of tables, so an error in the tables would be in both.

Scope vs owner words: «удвоить» -> sections 1 and 6; «с малой просадкой» -> section 3, a number for new days; «приблизиться к удвоению» -> OD, section 6; «ищем взлом» -> sections 4 and 8.
Speed first: stored tables, base 8 s for nine rows of the program; my reader reads all eight tables and runs a stage in 2 - 40 s. No engine, no new lots.
Drop basis: 3 conditions, 2 checked as detectors, 1 only label. The 40 ms life (section 2) and the 500 $ room (section 4) are checked; the 300 $ ceiling drops no lot, it only cuts the order. The seven older conditions stand as in the first record.
False positive: the cell's gain over version 4: last quarter 30 | 41 %, best month 33 % (June) | 49 % (October), ten best stick events 3 | 30 %.
False negative: every stick at most 250 $ with the same room is steadier (1 in 20 over 72 days 7.9 | 7.7 % against 8.6 | 8.4) and loses 577 | 96 $. Sticks at 3 $ of risk instead of the ceiling: 7.8 | 7.7 %, loses 817 | 89 $ (1 000 $ of room there).
Axes: «40 ms is a gain» = true plus, small. «40 ms lowers OD's fall» = false plus, two lots. «A makes twice at a small fall» = false plus. «No ceiling holds the market stop» = false minus: the room holds it. «B is near twice» = true plus on FJ, not on OD.
Looks: 12 lives, 12 ceilings on three streams, 6 levels of risk, 8 rooms on 4 roads, 12 cells with planted lots, and one cell of my own. All on seen days, after the page.

## 1. The cell beside the others

| 4 ms, FJ \| OD | $ | x version 4 | fall % | bad case % | every stop at the market: $ | its fall % |
|---|---|---|---|---|---|---|
| version 4 | 4 362 \| 1 366 | - | 7.11 \| 7.14 | 7.34 \| 7.53 | 3 908 \| 1 104 | 7.61 \| 7.23 |
| D4 40 ms | 10 134 \| 2 234 | 2.32 \| 1.64 | 10.35 \| 5.80 | 10.35 \| 6.16 | 8 578 \| 1 410 | 11.84 \| 9.11 |
| A | 9 213 \| 2 202 | 2.11 \| 1.61 | 8.61 \| 5.82 | 8.61 \| 6.16 | 7 956 \| 1 454 | 11.84 \| 8.10 |
| B | 8 580 \| 1 974 | 1.97 \| 1.45 | 7.62 \| 5.80 | 7.63 \| 5.80 | 7 555 \| 1 376 | 11.84 \| 8.32 |
| **B, room 500 $** | **8 621 \| 1 888** | **1.98 \| 1.38** | **7.17 \| 5.80** | **7.18 \| 5.80** | **7 666 \| 1 374** | **7.68 \| 7.71** |

Program row: `d4 life=40 caps=300 room=500`. Risk-reward 1.89 | 2.08, lots 3 418 | 920.

| road or stress | the cell, $ | x version 4 there | fall % | bad case % |
|---|---|---|---|---|
| 3 ms | 9 773 \| 2 483 | 1.98 \| 1.48 | 7.16 \| 5.17 | 7.16 \| 5.47 |
| as in life, news + 0.6 | 8 211 \| 1 941 | 1.94 \| 1.40 | 7.33 \| 5.98 | 8.08 \| 6.68 |
| as in life, news + 1.5 | 7 318 \| 1 570 | 1.92 \| 1.31 | 7.42 \| 6.32 | 8.33 \| 7.31 |
| as in life, news + 3 (the owner's road) | 5 894 \| 1 126 | 1.86 \| 1.21 | 7.93 \| 6.86 | 8.60 \| 8.02 |
| first-ms fills missed | 7 210 \| 1 136 | 2.10 \| 1.62 | 7.21 \| 6.44 | 7.21 \| 7.54 |
| half of the won fast fills missed | 4 612 \| 707 | 1.98 \| 1.08 | 8.01 \| 7.37 | 8.52 \| 8.81 |

- **Not risk in disguise:** its bad case is under version 4's own on both ranges, so no larger version 4 can stand beside it.
- The limit at the stop carries 12 | 48 % of its gain (B 14 | 55).
- On the owner's road the bad case goes 9.27 (B) -> 8.60 %, under the frame's 9.

## 2. 40 ms over 20 ms: a real gain, a small one

| filled after, ms (S and still sticks together) | 0 - 4 | 5 - 10 | 11 - 20 | 21 - 30 | 31 - 40 | 41 - 50 | 51 - 60 |
|---|---|---|---|---|---|---|---|
| FJ, $ per 100 $ of order | 0.78 | 1.05 | 1.09 | 0.90 | 0.72 | 0.35 | 0.28 |
| OD | 0.48 | 0.89 | 0.83 | 1.18 | 1.99 | 0.78 | 1.03 |
| lots a grid | 1 569 \| 461 | 450 \| 48 | 65 \| 27 | 23 \| 15 | 22 \| 16 | 17 \| 7 | 10 \| 10 |

- The lots of 21 - 40 ms earn 0.81 +- 0.23 | 1.60 +- 0.48 $ per 100 $ (39 | 17 days): over three errors from zero on each range if every lot counts as separate, and no worse than the quick ones.
- The same days redrawn, 40 less 20 ms is above zero in 90 - 100 % of draws at 3, 4, 6 and 8 ms (D4 and the cell). The roads share days and lots, so this is one confirmation a range and not eight.
- $ stand flat from 35 to 60 ms, so 40 is not a peak. It was named after the $ were seen, by me: the honest size is what the cell gets, +66 | +168 $.
- **OD's fall 7.87 -> 5.80 % is not the life's work.** It steps between 30 and 35 ms on two won lots before 10 December, POWERUSDT +16.1 and IOTXUSDT +23.3 $. Do not count on it.

## 3. The fall to expect on new days (model)

Days redrawn in 3-day blocks with the brake replayed. The tables' own sticks that lost over 5 % go out. In their place 0.8 stick lots in 1 000 lose 10 % of their order (seen: 2 a grid in about 2 700, 9.6 and 10.4 %).

| fall %, FJ \| OD | path | 72 days: half of the histories under | **72 days: 1 in 20 over** | 72 days: over 10 % in | 166 days (2025): 1 in 20 over |
|---|---|---|---|---|---|
| version 4 | 7.11 \| 7.14 | 5.8 \| 5.8 | 6.9 \| 7.5 | 0 \| 0 % | 7.4 \| 7.6 |
| D4 40 ms | 10.35 \| 5.80 | 7.6 \| 5.8 | **11.3 \| 11.7** | 18 \| 17 % | 12.1 \| 12.5 |
| A | 8.61 \| 5.82 | 7.3 \| 5.8 | **10.7 \| 11.3** | 11 \| 13 % | 11.5 \| 12.4 |
| B | 7.62 \| 5.80 | 6.4 \| 5.8 | **8.6 \| 8.5** | 1 \| 0 % | 9.2 \| 9.3 |
| **B, room 500 $** | 7.17 \| 5.80 | 6.1 \| 5.8 | **8.6 \| 8.4** | 1 \| 1 % | 9.2 \| 9.2 |

- OD's calm 5.80 % for D4 and A is a range without a bad lot, not a property of the rows.
- If version 4's own lots carry the same tail, 166 days give version 4 9.5 | 9.3 % and the cell 9.5 | 9.6 %: the same fall. That tail is not seen yet: none of its lots has lost over 8 % with the limit at the stop, SYSUSDT did when sold at the market (8.8 %).
- With every stop at the market the cell's 1 in 20 is 9.2 | 9.7 % (B 11.8 | 10.0, A 11.8 | 11.8).

## 4. The 11.84 % is the room, not the sticks

- **13 May, version 4's own still longs in one alarm:** SYSUSDT -23.0 (263 $, 8.8 %), ATAUSDT -13.1, MLNUSDT -10.0, PHBUSDT -6.1. They make 52.3 of the 61.1 $ in the fall. With every stick at most 100 $ it is still 11.25 %.
- Version 4 alone falls 7.61 % there: its 500 $ of room turns part of them away. D4's 1 000 $ let them all in.
- **So a ceiling that holds does exist: on the money out.** At 500 $ of room D4 falls 9.03, A 7.78, the cell 7.68 % on FJ and 7.87 | 7.83 | 7.71 % on OD (the program).

| room, every stick at most 300 $ | 400 | 500 | 600 | 800 | 1 000 | none |
|---|---|---|---|---|---|---|
| FJ, fall % (at the market) | 7.17 (7.74) | 7.17 (7.68) | 7.17 (7.80) | 7.17 (7.70) | 7.62 (11.84) | 7.62 (11.84) |
| OD | 5.80 (7.71) | 5.80 (7.71) | 5.80 (7.71) | 5.80 (7.86) | 5.80 (8.32) | 9.28 (12.30) |
| FJ at 6 ms | 7.32 (8.65) | 7.32 (8.65) | 7.32 (8.65) | 8.16 (9.01) | 8.86 (9.55) | 8.86 (9.55) |
| OD at 6 ms | 7.29 (9.92) | 7.29 (10.40) | 7.29 (10.99) | 7.29 (12.12) | 7.29 (12.43) | 9.46 (15.33) |
| $ FJ \| OD | 8 601 \| 1 855 | 8 618 \| 1 886 | 8 602 \| 1 897 | 8 594 \| 1 950 | 8 573 \| 1 972 | 8 568 \| 2 027 |

- As the room grows the fall never shrinks by over 0.1 point, on both ranges and roads, so this is a slope and not one day. The room buys nothing on FJ (-45 $) and 86 $ on OD.
- 800 $ would cost less on OD, but it is a number picked here. 500 $ is version 4's own rule: the cell takes a change away and adds none.
- **Its limit:** at 6 ms with every stop at the market OD's sticks earn less than nothing: the cell 486 against version 4's 597 $.

## 5. The ceiling: one rule for every stick

- **The $ are a slope** (8 009 at 250, 8 573 at 300, 9 098 at 350, 9 542 at 400, 10 127 at 500 $ on FJ; 1 870 ... 2 231 on OD). FJ's fall is steps made by two lots.
- **A's one-stream ceiling is a fit.** Both streams have the same tail on FJ, two lots a grid over 5 % and one over 8 %. The still sticks earn more per 100 $ of order (0.88 | 0.76 against 0.77 | 0.51), so the lots give no reason to cut them alone. A cuts TACUSDT and leaves PIEVERSEUSDT whole.
- **At the same $ the one rule falls less:** every stick at most 350 $ makes 3 616 | 1 808 $ in 72 days with 1 in 20 over 9.2 | 9.2 %; A 3 642 | 1 924 $ with 10.7 | 11.3 %. Per 1 $ of that fall 79 | 39 against 68 | 34 $.
- **«At most R $ of risk» is as good, not better.** Per 1 $ of the 166-day fall: 3 $ of risk 172 | 91, the 300 $ ceiling 171 | 87, 250 $ 169 | 90. The $ ceiling is plainer: the robot has a ceiling of 500 $ already.
- **Why 300 and not 350:** one bad lot is 10 % of the order, 30 $ = 6 % of the deposit. At 300 $ the 1 in 20 is 8.6 | 8.4 %, on the frame's 8.5; at 350 $ 9.4 | 9.2 %.

The ceiling as a dial (room 500 $, 72 days, model):

| every stick at most | $ path FJ \| OD | x version 4, median | 1 in 20 over, fall % |
|---|---|---|---|
| 250 $ | 8 041 \| 1 790 | 1.83 \| 1.26 | 7.9 \| 7.7 |
| **300 $** | 8 618 \| 1 886 | 1.97 \| 1.33 | 8.6 \| 8.4 |
| 350 $ | 9 137 \| 1 973 | 2.09 \| 1.39 | 9.4 \| 9.2 |
| 400 $ | 9 596 \| 2 046 | 2.20 \| 1.44 | 10.2 \| 10.1 |
| 500 $ | 10 175 \| 2 127 | 2.34 \| 1.49 | 11.6 \| 11.7 |

## 6. The words, and the marks for new days

- **«Twice»:** FJ misses it by 99 $ (8 621 of 8 720), OD by 842. The honest words: near twice on February - July, a third more on October - December, x 1.83 over both.
- **«Near»:** met on FJ, not on OD (1 888 of 2 320). On the owner's road x 1.86 | x 1.21.
- **«Small fall»:** the cell meets it on the path and stands on its border for new days. A and D4 do not: 1 in 20 over 10.7 - 11.7 %. A's «0.11 over 8.5» hides that.
- **«Малой просадкой»:** 36 | 29 $ on 500 $ seen; expect up to 43 $ in 72 days and 46 $ in 166 (1 in 20 over it).

Marks at 4 ms, written before any of the days is seen by me. The 72 days are one sum, the fall is the largest of the three pieces.

| word | 72 days | 2025 (29 June - 11 December, 166 days) |
|---|---|---|
| **keep** | at least x 1.2 and +150 $ over version 4, fall 10 % or less | at least x 1.2 and +350 $, fall 11 % or less |
| **near** | keep, and at least x 1.7 | the same |
| **twice** | keep, and at least x 2.0 | the same |
| **no** | under x 1.1, or the fall over 10 % | under x 1.1, or the fall over 11 % |
| between | too few days to say | too few days to say |

Version 4 under 300 $ in the 72 days: read the $ over it, not the ratio. The hard row is as in life, news + 3 ms: above version 4 in $. 2025 also both ways, with and without 10 - 11 October.

| the sticks keep of their edge | 72 days: keep \| near \| twice \| no, % (FJ-like; OD-like) | 166 days |
|---|---|---|
| all | 100 \| 97 \| 42 \| 0; 90 \| 1 \| 0 \| 2 | 99 \| 100 \| 43 \| 0; 96 \| 0 \| 0 \| 0 |
| half | 91 \| 1 \| 0 \| 4; 2 \| 0 \| 0 \| 84 | 92 \| 0 \| 0 \| 1; 0 \| 0 \| 0 \| 94 |
| none | 0 \| 0 \| 0 \| 100; 0 \| 0 \| 0 \| 100 | 0 \| 0 \| 0 \| 100; 0 \| 0 \| 0 \| 100 |

- «Near» and «twice» here count the ratio alone. A «no» on days like October - December may mean half an edge and not none: there the sticks need half of it to pay for the version 4 lots they crowd out and brake (x 0.99).
- These marks replace those of my first record for D4 at 20 ms.
- The cell needs one more row on the 72 days (5 s of the program), since A and B are what is read there now. B's own row may be read by the same marks.

## 7. Texts to fix, `kb/task/TK-1125/double-set.md` @ 61e48cb53

1. `:11` «The cell to freeze is D4 = d c without the coin brake: 10 000 | 2 077 $» -> «The cell to freeze is B with version 4's own room: every stick at most 300 $, its order lives 40 ms, 500 $ out at a time: 8 621 | 1 888 $, fall 7.17 | 5.80 %; D4 40 ms, A and f beside it».
2. `:86` «The 1 000 $ room is hardly used» -> add «and it is what lets version 4's own still longs of 13 May in together: 11.84 % of fall with every stop at the market against 7.7 - 9.0 at 500 $».
3. `:215` «A makes twice on February - July at 8.61 % of fall (0.11 over 8.5)» -> add «the fall to expect over 72 new days, 1 in 20: A 10.7 | 11.3, D4 40 ms 11.3 | 11.7, B 8.6 | 8.5 % (critic, model): A's fall is not small».
4. `:223` D4 at 40 ms (10.35 | 5.80) -> add under the table «October - December's 7.87 -> 5.80 % is two won lots, POWERUSDT 06.12 and IOTXUSDT 09.12, not the life».
5. `:259` «the added $ are there on every road and under every stress» -> add «the roads and stresses share days and lots: one confirmation a range».
6. `:260` «are not counted» -> «0.81 +- 0.23 | 1.60 +- 0.48 $ per 100 $ of order; the same days redrawn, above zero in 100 | 100 % at 4 ms (critic). The paired share against the larger version 4 is not counted».
7. `:279` «under this stress no ceiling holds it» -> «it is version 4's own still longs of 13 May (SYSUSDT, ATAUSDT, MLNUSDT), let in by the 1 000 $ of room; no stick ceiling touches it, 500 $ of room does: D4 9.03, A 7.78, B 7.68 %».
8. `:357` «A on a flat step held by one lot» -> add «and a ceiling on one stream has no reason in the lots: both have two lots a grid over 5 %; at the same $ every stick at most 350 $ falls less on new days (9.2 | 9.2 against 10.7 | 11.3 %)».
9. `:380` A «meets twice» -> «twice in $, not at a small fall»; and add the chosen cell's two rows: February - July near, twice missed by 99 $; October - December under near.

## 8. Development

1. **The road is the larger lever, not the ceiling.** The cell makes 5 894 | 1 126 $ at news + 3 ms and 8 211 | 1 941 at news + 0.6: x 1.39 | x 1.72. At 3 ms OD's 2 483 $ passes the frame's near (2 320). Each ms off the order's way is worth more than any stick rule left here.
2. **The dial is the owner's.** Each 50 $ of ceiling buys about +500 | +80 $ and costs 0.8 points of the fall to expect. 350 $ makes twice on February - July at 9.4 | 9.2 %. Freeze 300, then ask him which fall he takes.
3. **Shorten the bad lot instead of the order.** TACUSDT and PIEVERSEUSDT lost 46 and 42 $ after 100 ms of waiting at the stop, 24 and 12 $ at the market at once, and 85 | 80 % of the limit's $ come within 5 ms. Count a wait of 10 - 20 ms for the sticks only: if the tail halves, a 400 - 500 $ ceiling returns at the same fall. It needs the exits priced anew, the tables hold only 0 and 100 ms.
4. **A room by alarm.** The falls come when one alarm fills many coins at once. Test «at most N $ sent within one minute» against the plain 500 $: OD's 86 $ may come back without 13 May's fall.
5. **Longer sticks' life on slow roads.** At 6 and 8 ms the lots of 21 - 40 ms still earn 0.59 - 1.21 $ per 100 $. A label beside the frozen cell, no new choice.

Not checked: the lot tables themselves (the program's verifier has them), our orders' own effect on the tape, a loss over 10 % of an order (at 15 % one lot is 45 $ = 9 %), whether a cut order loses less per $ than a whole one (taken as equal).
