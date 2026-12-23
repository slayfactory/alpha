# TK-1125 verifier: where the stick ends (H-532, PS-1540), 24.12.2026

Object: `t3/tk1125-stick-end` @ 6d13b1d631066abe453d7a555d31548fe07db442 (25 files, +4 663).
**Verdict: RETURN.** The end of a stick is still read from one print, the last of its millisecond. Both POWERUSDT sticks of the hand check, the owner's cases, are «over» while the price is on its way, and one sentence about our lots turns round. The fix is one condition and a rerun of about 3 minutes.
**What stands, whatever the fix: step 2 stays shut.** None of the four tests comes near 1.4 under any of four readings of the end (best 1.17).
Scope vs owner words: «как взять палку ближе к ее концу, иссяканию ее инерции» and «надо как то придумать чтобы не втыкаться посередине палки если она еще летит» - the page asks it of the stick itself, the note answers with no mark to act on; in scope. The fault sits on his very question: whether a fill stands inside the stick.
Speed first: no engine run; own cut of the raw prints of 3 640 blows (92.6 M prints, 143 s, 3 threads), every table from it in under a minute. The rerun asked for is 108 s + 39 s by the note's own wall.
CI of the head SHA: GC success, Quality success (read, not rerun). No conflict with master or long-wait; still-flying and wall conflict in `kb/task/TK-1125.md`, volume-burst in `book/tests.rs`: keep both sides.

## 1. The fault: the last print of a millisecond is one print too
Inside a sweep the other side of the book stands far behind, so the last print of a ms is often a sale at a hollow bid. My reader, written apart from the branch's, gives the branch's table back with its rule (3 620 / 2 245 / 1 124 moments, 53.2 % passed, medians 0.12 / 0.15 / 0.18 / 0.19), so the difference below is the rule alone.

| hand stick | the branch: over at | what the tape does | our lots there |
|---|---|---|---|
| POWERUSDT 11 Dec 10:25:24 UTC | +1 ms, 5.90 % | 8.85 % at +3 ms, 13.20 % at +33 ms | filled at +6 ms, stopped 4 ms later, -2.88 R in each grid |
| POWERUSDT 7 Dec 01:23:03 UTC | 0 ms, 5.05 % (last print at 2.40 %, half is 2.52 %) | about 3.7 % for 25 ms, 12.4 % within 10 s, 14.24 % at 16 s | filled at +4.6 s, stopped in 6 ms, -1.84 R in each grid |

Both lots are booked as «after the stick's end». The other three sticks (UAIUSDT, BTWUSDT, PORTALUSDT) read the same under the ms-end rule and under both rules below it in the next table.

| reading of «back by half» | sticks' median way | `left` at 5 % / 10 %, median | passed at 5 % | bounce 2 %: nothing beyond / no pass | our lots inside the stick / after it, a grid |
|---|---|---|---|---|---|
| any print (first run) | 6.08 % | 0.03 / 0.17 | 41 % | 78 / 77 % | 90 (+0.34 R) / 316 (+0.58 R) |
| last print of a ms (the branch) | 6.58 % | 0.12 / 0.19 | 53 % | 59 / 66 % | 158 (+0.34 R) / 249 (+0.65 R) |
| **every print of a ms** | 6.98 % | 0.19 / 0.22 | 64 % | 48 / 56 % | **310 (+0.53 R) / 96 (+0.52 R)** |
| every print of 10 ms | 7.12 % | 0.22 / 0.24 | 68 % | 43 / 53 % | 368 (+0.56 R) / 38 (+0.26 R) |

- Against «every print of a ms» the branch cuts 706 of 3 620 sticks, 447 by more than a tenth of the way, 299 by more than a quarter, 72 by half or more.
- The step from the branch to a whole ms is large, the next one to 10 ms small: the whole ms is where the reading settles.
- «most fills are a later return to the price» is false under it: three of four fills stand inside the stick, and inside pays the same as after.

**The fix.** `stick_of` and `answer`: a return is a millisecond in which **every** print stands back by half of the way of the running extreme (the best print of the ms does), not its last print. One test: a ms whose last print is a far sale and whose best print is not back by half does not end the stick. Then rerun `paths` and `read`, and replace the numbers of the note, the tables, the chart. The rows of the four readings above may be copied into the note beside it.
**Said as a choice after a look?** Half: the note says that a first run read single prints and prints both numbers of the age row. Add: «the end's reading was changed after the first tables were seen; the four readings stand side by side».
The note's example is wrong as a fact: the millisecond does not end at 0.1750, its last print is 0.1678, and the stick still ends there after the change.

## 2. The marks: is every one there, is anything later than its print
- All eight marks and three baselines are there and read as the page says. `marks` gets the prints up to T only; `close` looks at `t_far`, which changes nothing inside a stick; `own_size` takes earlier days only. `bound` is the list of 22 December for all days: the note says so. **No look-ahead.** My own marks give the same fifths (`dear` at `ext` 1.09 / 1.04 / 1.05 / 0.96 / 0.87).
- `dear` puts all the money of a jump into the last third. Spread over the way it made, the fifths are the same (1.09 .. 0.86): the mark does not hang on it.
- The four tests, lowest fifth over all the passed, four readings: `dear` at `ext` 1.07 - 1.10, `dry` 0.99 - 1.09, `dear` at `bounce` 1 % 1.10 - 1.17, `answer` 0.97 - 1.02. With the return after the fill read on our own side's prints: no more than 1.16. **Step 2 shut: right.**
- «the best of the eight marks gives 1.09» is not what the tables say. 1.09 is `dear` at `ext`; `dear` at `bounce` 1 % has 1.11, `slow` at `bounce` 2 % 1.25.
- **One mark is missing in the note: `pause` at `bounce` 2 %, against the thesis.** In the branch's own table rho +0.080 [+0.033, +0.141], p 0.012; the longest pauses are stopped first 1.30 times as often as all. With a whole ms 1.45 [1.28, 1.65], halves 1.53 / 1.37, rises 1.49, falls 1.36. It is no step 2: a label, the wrong sign, one of some fifty looks, 1.23 [0.96, 1.48] without the block of 3 December, 1.33 when the return is read on our own side. It is the same side as H-529's `pace` on our lots (an older peak pays less), on the same days, so not a second proof.
- `climax`: «a big print at the end means the push goes on» does not stand. Inside level and fifth of age its rank correlation is +0.003 (`dear` keeps -0.063): it is the age, a stick of one ms has all its money in the last print.
- **The age row is mostly the flight.** In the youngest fifth 24 % of the passed are a quarter of the way beyond already at the print that fills (2 % in the three oldest). Without them the youngest fifth is stopped first 1.07 times as often, not 1.26. A post-only order would have been refused there: that is why our lots do not show the row.
- The page asks how much of `left` was over before T + 4 ms; the note does not say it. Among the passed: 14 % of the sum of the way left, some of it in 60 % of the moments.
- The 4 684 passed moments at `ext` are 4 205 different ones: a sweep through two levels is counted at both.

## 3. «The way left is shorter than the walk's»
0.41 is not a fair zero for this tape: a walk with no steps that stands at its extreme. I took each stick's own steps after T and gave them random signs (4 draws a stick), with the same half, the same 60 s, the same ticks.

| way left at 5 % / 10 % / 20 % | tape, median | walk of the same steps | tape p90 | walk p90 |
|---|---|---|---|---|
| best print of each ms | 0.18 / 0.21 / 0.15 | 0.39 / 0.36 / 0.31 | 1.29 / 1.10 / 0.72 | 1.95 / 1.64 / 1.34 |
| last print of the stick's own side | 0.14 / 0.20 / 0.17 | 0.29 / 0.29 / 0.27 | 1.22 / 1.09 / 0.74 | 1.82 / 1.45 / 1.25 |
| the branch's reading | 0.12 / 0.19 / 0.13 | 0.26 / 0.30 / 0.33 | | |

**It stands, smaller:** a stick goes on 0.4 - 0.75 as far as its own steps with random signs, at every level (the row of the branch's reading is without the 60 s rule).
- May be said: «after a new extreme the stick goes on about half as far as a walk of its own steps (0.18 of the way against 0.39 at 5 %); on these days nothing in the way left looks like inertia, the price comes back more often than by chance».
- May not be said: «0.12 against 0.41» as the size; that the end can be told from inside (step 1 says no); that an entry at a new extreme earns: among the passed the stop comes first in 48.5 %, the way back in 46.7 %, money was not asked; that long ways are gone: at 5 - 10 % one stick in ten goes on by more than its whole way again, and those are the lots of -1.8 .. -2.9 R; that inertia dies with the level: the medians are flat from 6 to 15 %.

## 4. Our lots by the age of the stick: right
Own join from the stored lots and orders: 1 625 of 1 625 matched; every row of the table comes out equal (76 / 86.25 / 82.25 / 80.5 / 81.25 lots a grid, +0.59 / +0.56 / +0.72 / +0.58 / +0.21 R). The youngest less the rest: +0.07 [-0.33, +0.46]. The age does not use the end, so the fix leaves this table alone.
- At once less later +0.60 R [+0.33, +0.91]. «inside every fifth» holds for the means; the band is off zero in fifth 2 only.
- **The oldest fifth is a row of the first half.** It earns 0.40 R less than the rest [-0.68, -0.08]: +0.15 against +0.72 by 8 November, +0.34 against +0.43 after. Among the lots filled later it is -0.12 [-0.41, +0.23]: most of it is that 90 % of the old ones fill late.

## 5. The five hand checks
The branch's five frames equal mine under its own rule (start, farthest price, its time, end, cause). So the awk check proves the code, not the rule: it repeats the rule. See section 1 for the two that fail as sticks.

## Texts (after the rerun; `<..>` = the new number)
1. Choices, «End»: «the first millisecond in which **every** print stands back by half of the way, or 60 s without a new extreme. One print is not a return, and the last print of a millisecond is one print: inside a sweep it is often a sale at a hollow bid (POWERUSDT 11 Dec 10:25:24 UTC: the ms after the blow has its best print at 0.1750 and its last at 0.1678; 0.1799 follows two ms later, 0.1871 at 33 ms). The reading was changed twice after tables had been seen; all readings stand side by side.»
2. Result: «The bar was 1.4 times; of the four tests the best gives <1.15> (`dear` at `bounce` 1 %), under every reading of the end tried under 1.2.»
3. Inertia: the walk column from section 3 beside 0.41, and the sentence «about half as far as a walk of its own steps».
4. Labels: «`climax` has the opposite sign at `ext`; inside the age of the stick nothing is left of it (+0.003). `pause` at `bounce` 2 % has the opposite sign too: the longest pauses are stopped first <1.45> times as often as all, 1.23 [0.96, 1.48] without the block of 3 December; a row, the same side as H-529's `pace`, the same days.»
5. Baselines: «`since`: the youngest fifth is stopped first <1.21> times as often; 22 - 24 % of it stands a quarter beyond already at the fill print, without those 1.03 - 1.07: it is the flight of the order.» In «How the two go together» the same cause takes the place of «The objects differ ..».
6. Our lots: «Filled inside the stick <310> a grid (<+0.53> R a lot), after its end <96> (<+0.52> R)»; «most fills are a later return to the price» goes out.
7. Step 0: «Of the way left at `ext` <14 - 15 %> was over before T + 4 ms.»
8. Where next, 2: «The oldest fifth is weak in the first half only (+0.15 against +0.72, then +0.34 against +0.43) and mostly because it fills late: no candidate by itself.» In its place: `pause` at the 2 % bounce, an order's life in the stick's own pace, on new days.
9. Checks: 9 tests, not 8.

## Not checked
The 2.5 % list (20 417 blows) and the table of the way back; prints later than 200 s after the blow (29 of 3 620 sticks still run there); the order of prints inside one ms is the store's.

## 7. The delta, `t3/tk1125-stick-end` @ faae669d8 - LAND; `t3/tk1125-records-5` @ 80f02dd4b - RETURN, one conflict

Scope vs owner words: «надо как то придумать чтобы не втыкаться посередине палки если она еще летит» - the notes give marks and ages, no rule is claimed. In scope.
Speed first: no engine run and no new pass; the new tables are held against the stored marks of section 1.

**stick-end.** GC and Quality success on the head. The end is now read from every print of the ms (`Ms::feed`), the test holds a far sale at the end of a ms. The tables equal my reading: `left` 0.188 / 0.221, passed 63.7 / 74.1 %, no pass 56.0 %, lots 310.5 inside / 95.75 after, `dear` at `bounce` 1 % 1.15. 1.4 is not reached there, step 2 stays shut. That POWERUSDT of 11 December still ends at +5 ms (8.85 %, 13.2 % follows) is said in the note. Nothing of a parent is lost. Three texts, no number of a decision:
1. `stick-end.md`, «Not checked»: «The walk's numbers are the continuous ones; no walk with this tape's steps and sweeps was run.» -> «The walk of the tape's own steps is the verifier's count; the reader does not hold it.»
2. `stick-end.md`, «Where next» 1: «stopped first 42 % against 49 %» -> «stopped first 40 % against 46 %» (the old run's numbers; the table has 39.5 and 45.6).
3. `explosion.md`, «Blind»: «the verifier's count, not `read::inside`: see» -> «the count of `read::inside`; the verifier's is in» (228 / 49 / 129 are the reader's own).

**records-5.** GC and Quality success. All 22 pages, PS-1526 - PS-1547, equal the Chronicle line by line; every critic and verifier record equals its branch; the sentences added to `exchange-bound.md`, `back-inside.md`, `bybit-alone.md`, `bybit-venue.md`, `okx-late.md` and `spec-v8-draft.md` are those of the records; the numbers of card items 25 and 26 have their sources (61 of 406 = 49.25 + 11.75 lots); the site's head «К депозиту» is the asked one; `kb.py check` 0 errors.
**The fault:** `kb/task/TK-1125.md` conflicts with master 8404b5613 and with stick-end: both sides add an item 25. Merge master after stick-end has landed, keep all three: 25 = «23.12, night», 26 = master's «24.12. Delays, pauses, the life of the order», 27 = «24.12, night: where the stick ends». In 27 «at the verifier» is over for H-530 and H-531 (both LAND, on master): -> «verified».
