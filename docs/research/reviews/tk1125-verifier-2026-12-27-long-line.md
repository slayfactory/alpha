# TK-1125 verifier, H-610 / H-611 / H-614 / H-615: a long outside the list on a coin that stood still

`t3/tk1125-long-line` @ 699cf4efbf27068ebbfedf8d8faf6ecbc67ce34c, page `kb/task/TK-1125/long-line.md`, reader `looks/src/longline/`.

**Verdict: LAND. Every number of the brief comes out of my own count, there is no look-ahead, the merge is clean.** Four text repairs, none turns a sign.

Scope vs owner words: «я думаю что можно попробовать развести лонг и шорт» is answered by a line for longs alone; «просто поищи как бороться с такими пидорасами как сирен» by the size row (SIRENUSDT's own fall 79 to 52 $, the page's number); «в общем держим правило шага цены не двигаем верно?» is kept: the list and its rule stay, the line is named as needing the owner's word. That fourth quote is not in the page's owner line.
Speed first: stored lots, bars and the tick store on two threads, 76 s and 5.5 min; no engine, no lock.

## Text repairs

1. **At 8 ms the fall is missing.** The page gives $ alone: the line earns 609, not 1 268. The table has the rest: live 1 389 / fall 82, with the line 1 999 / fall 106, at live's fall 1 554. So the line is worth +12 % there, not +46 %. This is the largest thing that breaks it on February - July; say it in «What breaks it».
2. **«At live's fall» uses one factor a range, and the page does not say so.** The formula is there, and «the deposit is not dealt again» stands only in the older section. One size has to be set before the range is known. With the smaller of the two factors for both ranges:

| $ at live's fall, February - July / October - December | one factor a range (page) | one factor for both |
|---|---|---|
| live | 2 102 / 954 | 2 102 / 954 |
| live + still 4 h | 3 062 / 1 211 | 3 062 / 1 129 |
| LST + the line | 3 701 / 1 996 | 3 701 / 1 379 |
| LST alone | 2 523 / 1 496 | 2 523 / 1 172 |
| size at 40 % | 2 284 / 1 179 | 2 284 / 991 |

   Every row still beats live on both ranges; «+27 %» becomes +18 %, and 1 996 becomes 1 379.
3. **30 September.** The 4-hour windows of 12 grid lots of 1 October begin there. It is an open day, and none of the 12 changes a row. One line beside «lots of 1 February are out».
4. **167 lots without minute bars** are all the outside longs of those 37 coins. The ones that pass 10 % and «add 64 $» are 41 (363.50 less 322.25). Say 41 of 167.

## My count against the page

$ / fall, mean of four grids, lots of 1 February out.

| | February - July: mine | page | October - 18 December: mine | page |
|---|---|---|---|---|
| live, 1 February in | 2 141.19 / 68.06 | 2 141.19 / 68.06 | 954.20 / 52.41 | the same |
| live | 2 102.0 / 68.1 | 2 102 / 68 | 954.2 / 52.4 | 954 / 52 |
| live + still 4 h | 3 370.0 / 74.9 | 3 370 / 75 | 1 241.9 / 53.7 | 1 242 / 54 |
| the line: lots, R, coins up / down | 363.5, 0.698, 108 / 48 | 364, 0.70, 108 / 48 | 78.75, 0.744, 32 / 20 | 79, 0.74, 32 / 20 |
| the line without its ten best coins | 856.4 | 856 | 50.7 | 51 |
| coins with minute bars alone | 3 305.6 / 64.6 | 3 306 / 65 | 1 241.9 / 53.7 | 1 242 / 54 |
| LST | 1 964.9 / 53.0 | 1 965 / 53 | 912.4 / 32.0 | 912 / 32 |
| LST + the line | 3 267.9 / 60.1 | 3 268 / 60 | 1 217.8 / 32.0 | 1 218 / 32 |
| size, 40 % | 1 870.3 / 55.7 | 1 870 / 56 | 811.3 / 36.1 | 811 / 36 |
| size, 20 % | 1 606.9 / 53.4 | 1 607 / 53 | 663.9 / 42.3 | 664 / 42 |
| the line at 8 ms | 609.4 | 609 | not recounted | 303 |
| borders 5 / 15 / 20 %, at live's fall | 2 703 / 3 342 / 2 746 | 2 704 / 3 342 / 2 747 | 1 148 / 1 064 / 946 | the same |

Not recounted: the 8 ms row of October - December, the other windows of the grid, the 32 combinations of the assembly (its rows «live» and «line» agree), the week of 19 - 25 December.

## Look-ahead, windows, closed days

- **The stick's minute is outside the range.** The code takes the 240 minutes before the minute of the blow; my own window built that way gives the page's rows exactly. With the stick's minute let in, the line would read R 1.11 / 1.03 instead of 0.70 / 0.74: the leak would show, and it is not there. A window that ends one minute earlier still gives 3 333 / 72 and 1 231 / 55.
- A stick that crosses a minute border can leave its start in the last closed minute. That is known before the order and only widens the range.
- **The range from prints is the same object.** 16 289 grid lots have both: none falls on another side of 10 %, the largest gap is 0.16 points. All windows from prints alone give the same rows to the cent.
- **The list and the line never hold one coin at once:** 0 pairs on both ranges. Live itself has 26 and 4 pairs inside the list; the line adds none.
- 31 January is not read: the floor is 1 February for bars, prints and the day's step. August and 1 - 13 September are not read. Days 19 - 25 December are read for the week alone.
- «Found by the critic after seeing both ranges, among 60 rules: a candidate, only new days can say it» and «it needs the owner's word before it trades» stand on the first screen.

## The critic's eleven texts

All in: 1 best row «not told from zero», the 4-hour row on top · 2 what is left of the evening line, p 0.22 · 3 the half was chosen on October - December · 4 «stood still before the stick», with the R classes · 5 the half costs the line 78 $ · 6 lots without bars, R 0.17 · 7 80 of 246 lots on one evening · 8 97 % within 10 ms, 54 % against 34 % lost at 8 ms · 9 size against the book, dies at 1.7 times · 10 «falls alone» R 0.07 against 0.22 · 11 31 January.

## Diff, gate, merge

- GC and Quality are green on 699cf4efb. The merge with master 8546d895e is clean. `kb.py check`: 0 errors. No Python.
- **Not only own files:** `fastturn/load.rs` (a run without cell 1504 takes the pooled charge), `riskset/money.rs` (the deposit with a cap), `stepchange/bars.rs`, `stepchange/steps.rs`, visibility in three more. The branch's binary, run again: `step-change` on both ranges 9 of 9 tables byte for byte, `fast-turn` on October - December 23 of 23. No stored number moved. `risk-set` was read, not run: without a cap the rule is the old one.
- Own code and outputs: `kb/task/TK-1125/long-line-verify/`.

LAND t3/tk1125-long-line 699cf4efbf27068ebbfedf8d8faf6ecbc67ce34c
