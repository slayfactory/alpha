# TK-1125 critic: H-632, one more order at the stick's further extreme

Reviewed: `t3/tk1125-second-order`, `kb/task/TK-1125/second-order.md` @ 12aab9770; line numbers below are of f1c29203b (the verifier's facts added, tables the same). Verdict: **FIX, 3 must and 4 nice**. "No row is kept" stands. The largest find is not H-632: version 4's stop is charged past its own limit.

Owner: «где купить в конце палки так чтобы ебало себе не сломать если что» · «да если был новый импульс мы пока такое рассматриваем» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии» · «меня интересует всегда просадка и риск ревард».

Every number: version 4 with a third off, 4 ms unless said, one 500 $ deposit, a grid (sum of four / 4), $ / largest fall, % of 500 $ / risk-reward; February - July | October - 18 December 2026 (seen days). Bad case = the page's: the largest fall one in twenty of 4 000 redraws of 3-day blocks exceeds. Second lots enter my deposit as one exit each (the third's own time is not in the table): sets differ from the page by 0 - 8 $. Counted on stored tables and by a small tape tool; no engine run.

Scope vs owner words: «ебало себе не сломать» and «просадка и риск ревард» -> every row at an equal bad case, and the stop's charge (§3); «новый импульс» -> row B with and without row A's lots (§2); «ищем взлом» -> what the second lots give back (§4), Development.
Scripts, tape tool and its tables: srv `/tmp/tk1125-crit5` (tmpfs, a reboot loses them).
Speed first: each reading under 2 min; the tape tool reads both ranges in 74 s on one thread each, in place of the page's 952 s of tables.
Drop basis: 4 conditions (distance past the first extreme, time from the blow, time to the fill, stop width), 4 checked as detectors, 0 only label.

## The best working variant first

**Version 4 with a third off, its stop charged as the limit it is:** 4 614 / 10.1 / 1.96 | 1 475 / 9.5 / 2.12 instead of 4 404 / 10.3 / 1.78 | 1 377 / 9.7 / 1.87. This is a repair of the count, not a lever (§3).

**Beside it, a candidate: row B with the whole second lot taken at +2.5 %.** Second lots +311 | +109 $ instead of +239 | +62 $, above zero in all nine months. Set 4 715 / 9.4 / 1.67 | 1 477 / 11.1 / 1.69 (stop as stored). February - July passes the rule by 424 $; October - December still misses by 160 $. Found after the look.

| question | answer | cell |
|---|---|---|
| 1. Is the control fair | **Yes.** It is too kind by 17 - 26 $; no verdict turns | true minus holds |
| 2. Row B | February - July is broad, not a burst. The autumn miss rests on 6 lots of three days. Together the lever is small: +301 $ of 5 781 | small, not disproved |
| 3. EDEN | **112 and 53 lots a grid of version 4, +210 and +98 $, all against us** | false minus in every version 4 table |
| 4. What works | The second rebound comes and is given back by the colour exit | open: the whole take |

## 1. The control

Takers at our price or better in the second after the fill, counted again from the tape. Check: the 28 | 13 lots a grid that this ceiling already cuts equal my sum (ratio 1.00).

| | February - July | October - December |
|---|---|---|
| lots at the takers' ceiling at x1.18 (x1.25) | 33 (35) of 1 484 | 16 (17) of 474 |
| lots at 500 $ at x1.18 - 1.25 | 0 | 0 |
| x1.18: the page's control -> with the ceiling | 5 182 -> 5 156 $ | 1 585 -> 1 572 $ |
| x1.25 | 5 489 -> 5 451 $ | 1 667 -> 1 647 $ |
| set less control, rows A / B / C, with the ceiling | -410 / **+163** / -299 | -291 / -186 / -335 |

- The stop is about 1.5 % wide, so a lot is about 290 $; the 500 $ ceiling starts to bind only near x1.5 (642 | 213 lots). The book weight is a share and scales with the lot.
- Not counted: a stop sale 1.25 times as large walks deeper into the book. The control is too kind by that much more.
- **The start of the 3-day blocks moves the bad case by 1 - 3 points.** On the three possible starts row B reads +162, +538, +253 | -203, -219, -114 $. The sign holds on each range.

## 2. Row B

**February - July is not a burst.** 177 lots are 158 separate events on 79 days and 64 coins, 91 of them up. The best event is 18 $, the best ten 129 of 239 $; without the best five 167 $. SIREN gives 58 $, HUSDT 43 $. By events the sum is [123; 357] (90 %).

**October - December, $.** +62 $ on 61 events, [-4; 128]; above zero in 94 of 100 redraws. So the lots earn; the miss is in the fall.

**October - December, fall.** The second lots raise the bad case from 11.4 to 13.9 %, which asks for about 300 $ more; they bring 50. That rise is **three days**: 9, 10 and 18 December, 6 lots a grid, -15 $ (POWER, CVC, EDEN), on days when the first lots lose too.

| October - December, row B | bad case, % | set | bigger first |
|---|---|---|---|
| as it is | 13.9 | 1 427 | 1 630 |
| less 10 December (3 lots, -4 $) | 12.5 | 1 431 | 1 506 |
| less the three days (6 lots, -15 $) | 11.5 | 1 443 | 1 389 |

Taking out the worst days is no reading, only the weight of 6 lots. With the second lots' days moved against the first lots' (78 shifts) the bad case is 11.8 % at the median and as high as 13.9 % in 1 of 100. So the meeting is rare as chance; it also has a cause: 45 of the 70 lots follow a first order that was stopped, and the daily results go together (0.40 against 0.07 in February - July).

**What the rule could see.** With the days moved, row B passes in 75 | 58 of 100 shifts, both in about 43. The difference it reads swings from -642 to +967 | -93 to +256 $ (90 % of the shifts). A lever of +239 | +62 $ is inside that. The "no" says "not shown", it does not say "does not work".

**Together.** By a judge that does not hang on the tail, the $ over their own daily swing: version 4 alone 13.6, with row B 13.6, at half size 13.7; the best weight is about half. So even the best size of the second lots as they are adds about 1 %.

| second lots at half size | February - July | October - December |
|---|---|---|
| set | 4 523 / 9.1 / 1.82, bad 12.0 | 1 407 / 10.3 / 1.83, bad 12.5 |
| less the bigger first order, three starts | +60, +483, +153 | -90, -81, -42 |

**The new impulse.** Row B without row A's lots: 60 | 28 lots, +45 [-25; 117] | +34 [-21; 87] $, 0.75 | 1.20 $ a lot against 2.97 | 2.91 of a first lot. The shared 117 | 42 lots bring +193 | +28 $. «Новый импульс» on its own is not shown and not refuted.

## 3. EDEN: the stop is charged past its own limit

`looks/src/assembly/read.rs:298`: if the exit's own print is better than the stop, the reader decides that the limit takes at once, and returns the stored exit. The stored exit is the book's price. The book's picture is 12 ms old at the median, 47 ms in one of ten. When it is worse than the stop, the lot is charged a price that a limit cannot pay.

Version 4's dealt lots at 4 ms:

| exit's print against the stop, book's price against the stop | lots a grid | effect of the limit's own price |
|---|---|---|
| better, better | 301 \| 102 | none, consistent |
| **better, worse (EDEN)** | **112 \| 53** | **+210 \| +98 $** |
| worse, better | 7 \| 10 | at most +30 \| +31 $ |
| worse, worse | 192 \| 66 | none, the limit waits 100 ms and then the market |

- **Always against us**: a limit never pays past its price. The tape agrees: from the arrival on, takers fill the whole lot at the stop within the 100 ms in 93 | 94 of 100 such lots, nothing in 4. With the tape's shares version 4 reads 4 596 | 1 477 $.
- **Not a few lots**: the ten largest (of four grids) are 42 of 210 and 26 of 98 $; 65 longs and 47 shorts | 19 and 34.
- If the limit never filled and the market came 100 ms later the $ would still rise (+70 | +37), but the bad case too (13.3 | 12.6 %). The tape says this is the rare case.

| repaired | February - July | October - December |
|---|---|---|
| 4 ms, stored | 4 404 / 10.3 / 1.78, bad 11.8 | 1 377 / 9.7 / 1.87, bad 11.4 |
| **4 ms, repaired** | **4 614 / 10.1 / 1.96, bad 10.8** | **1 475 / 9.5 / 2.12, bad 10.8** |
| 4 ms, long; short | 3 070 / 9.9; 1 544 / 8.4 | 857 / 7.3; 618 / 5.2 |
| 8 ms, stored | 2 645 / 18.1 / 1.53 | 764 / 10.4 / 1.73 |
| **8 ms, repaired** (94 \| 40 lots) | **2 794 / 18.1 / 1.63** | **827 / 8.1 / 1.86** |
| row B, second lots; set less control | +243; +192 | +77; -108 |
| row A | +366; -521 | +56; -161 |

It turns no verdict of H-632. It moves every version 4 number since the limit at the stop came in: post-only, size plan, earlier send, the site.

## 4. What works, why, what costs for nothing

- **Works: the end of the second leg is bought.** 53 | 58 of 100 second lots win, the best run is about 4.0 % against 3.1 % for a first lot (medians in R times the median stop).
- **Why it pays half**: the stop is a quarter of the whole way, 2.9 % against 1.5 %. The rebound does not grow with it: 1.38 | 1.34 R of best run against 2.08 | 2.31. So 0.27 | 0.18 R a lot against 0.59 | 0.58.
- **Given back by the exit.** A whole take resting from 8 ms after the fill, filled only by real takers a step beyond it:

| row B, whole take at | February - July | October - December |
|---|---|---|
| as stored (a third at 2.5 %, the rest on the colour) | 239 $, won 53 % | 62 $, won 58 % |
| 2 % | 249, 77 % | 114, 81 % |
| **2.5 %** | **311, 74 %** | **109, 75 %** |
| 3 % | 321, 68 % | 93, 69 % |
| 4 % | 287, 59 % | 116, 65 % |
| 6 % | 257, 52 % | 100, 60 % |

  Eight levels were looked at (also 1.5 %, 1 R, 1.5 R): autumn gains at all eight, February - July at seven. The gain at 2.5 % by events is +73 [-25; 173] | +47 [-13; 112]: not shown on one range alone. On the **first** lots the same whole take at 2.5 % loses 309 | 115 $, so this is the second lots' own trait.
- **Dead cost: a narrower stop.** At 0.75, 0.5 of it, a quarter or a half of the second leg row B makes 159 - 252 | 9 - 69 $ and no version passes in autumn; row A falls below zero there.
- **Dead cost: row C and row A as they are**: autumn -5 and +34 $ while they push 60 and 56 $ of first lots out of the deposit.
- **Dead cost: 8 ms for these rows**, until 4 ms passes.
- **Dead cost: sorting row B by one sign.** Distance past the first extreme, time from the blow, time to the fill, stop width: no cut keeps its order on both ranges.

## FIX: exact texts (`kb/task/TK-1125/second-order.md`)

**Must**

1. Line 71, replace the EDEN bullet with: "EDEN: the exit's own print (0.12106) is better than the stop, so the reader takes the limit as filled at once, yet charges the book's price (0.128), which a limit at 0.1247 cannot pay (`looks/src/assembly/read.rs:298`). Version 4's own lots: 112 and 53 a grid at 4 ms, 94 and 40 at 8 ms, always against us. Charged at the limit version 4 reads 4 614 $ / 10.1 % / 1.96 and 1 475 / 9.5 / 2.12 at 4 ms, 2 794 / 18.1 / 1.63 and 827 / 8.1 / 1.86 at 8 ms (critic's count, the reader not yet repaired). No row's verdict turns: B +192 and -108 $."
2. Line 7, append: "The autumn miss of row B rests on three days (9, 10, 18 December; 6 lots a grid, -15 $): without them the set earns 1 443 against 1 389 $. With the second lots' days moved against the first lots' the rule passes row B on both ranges in about 43 of 100: it cannot see a lever of this size, so 'not kept' means not shown."
3. Line 13, replace "Not tried: the second order at a smaller size than the risk rule gives." with: "At half size: 4 523 $ / 9.1 % and 1 407 / 10.3 %, +60 and -90 $ against the bigger first order: still no pass. $ over their daily swing for the nine months: version 4 13.6, with row B 13.6, at half 13.7."

**Nice**

4. After the tables: "The control is fair: with the takers of the fill's second as a ceiling x1.18 makes 5 156 instead of 5 182 and x1.25 makes 1 647 instead of 1 667 $; no lot reaches 500 $."
5. After line 13: "Row B is 158 events on 79 days and 64 coins in February - July; its best event is 18 $."
6. After line 15: "Row B's lots that are not row A's: 60 and 28, +45 and +34 $, both bands hold zero."
7. New bullet at the end of the result: "Found after the look (critic): row B's second lot taken whole at +2.5 % makes +311 and +109 $ instead of +239 and +62, won 74 and 75 %; the set passes February - July by 424 $ and misses October - December by 160 $. A candidate."

Axes: row (3), range (2), first order's fate, start of the blocks (3), size (1, 0.5, 0.25), stop width (4), take (8 levels), delay (4 and 8 ms for §3 only). Not examined: the impulse measured from the first order's end alone, a live fill, any unseen day.
False positive: the whole take is one of 8 levels on 3 rows, on seen days, with bands that hold zero on each range; July and June give 178 of its 311 $. §3 is a rule of the order, not a choice; its size rests on the book's stored picture being the one that priced the exit.
False negative: the day-moving test breaks the real tie between a stopped first order and the second, so it is kinder to the row than life; the stop's narrower widths were read off the worst run, without the 100 ms of the limit.

## Development

1. **Repair the stop's charge first** (one line in the reader, one test, one pass of tables, no engine run): in the case "print better, book worse" charge the limit's price, or let the limit wait its 100 ms as in the other branch. Then every version 4 table is read again, the base of all rows with it. Worth +210 | +98 $ and 0.2 points of the fall.
2. **Row B with a whole take at 2.5 - 3 %**, in the repaired reader, the rule fixed before: set above the bigger first order on both ranges at three starts of the blocks, second lots above zero each month. No new engine pass: the lots are stored. If it passes, days after 18 December.
3. **Second orders only while the day is not red**: 3 days carry the autumn miss, and 45 of 70 lots follow a stopped first order. One rule, fixed before the run: no second order after two stops in the last 24 h on the deposit.
4. **The impulse from the first order's end alone**: cheap to generate (6 min), but its ceiling is a part of row B's +239 | +62 $. After 1 and 2.
