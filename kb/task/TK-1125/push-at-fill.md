# TK-1125 H-605: does the push still run when a late fill comes

Owner: «надо как то придумать чтобы не втыкаться посередине палки если она еще летит» · «как взять палку ближе к ее концу, иссяканию ее инерции» · «ключевая задача — это убрать фиксированные 5% и сделать так, чтобы палки брались либо целиком, либо не брались, ну то есть, либо не входили с лимитками там, где палка ещё летит» · «таймер мне совсем не нравится» · «оч сильно изучи… поверхностные выводы ложно положительные ложноотрицательные не нужны»

## Written before any number

**Thesis.** See: at a fill 50 ms and more after the blow the last prints still press against us (or have stopped). Do: keep the limit only while the press is over. Why: what comes back to our limit late is another push (the critic of H-602: these lots are 53 - 54 % of the minuses and 9 / 20 % of the $); if that push has force the stick is not over. **False if** the marks do not split the late lots on both ranges; then H-602's clocks stay as they are.

Nothing is dropped and nothing is chosen for live: a mark on stored lots. Backtest.

**Lots.** Cell 3404 (one clock, 4 ms), as H-602 reads it: four grids / 4, one 500 $ deposit a grid, fine step and every contract. «Late» = filled 50 ms and more after the blow (`t_in - t_blow >= 50`); the lots filled sooner stand beside as a check. The BABYUSDT lot is out and shown apart. Ranges: 1 February - 31 July («new») and 1 October - 18 December («seen»). No day after 25 December.

**The moment T** a mark is read at. Main: fill less 4 ms (the last moment a cancel could still leave). Beside: fill less 10 ms. Ceiling: the fill. A mark uses only prints stamped before T. As the engine does for the entry, the robot is taken to know a print at its stamp; a feed delay is not modelled.

**«Against us»** = a taker's trade in the blow's direction (a short: a taker's buy; a long: a taker's sell).

| mark | what | the thesis says worse when |
|---|---|---|
| **A100 (main)** | share of the $ against us among all $ of the last 100 ms | high |
| A20 | the same, 20 ms | high |
| A300 | the same, 300 ms | high |
| Q | ms since the last new extreme of the return | low (the push is running) |
| V | speed of the return, % a second | high |
| M | $ traded since the bounce / $ traded in the stick | high |

- **The return:** it starts at the print since the bounce that stood furthest our way (the deepest point of the bounce). Its extreme is the furthest print since then in the blow's direction; a new extreme is a print strictly beyond it. V = the move from the start to the extreme, over the time between them (1 ms at least).
- **The bounce** = the print that sent the filled order. **The stick** = the $ of every print from 1 s before the 5 % print to the bounce.
- A window with no print has no share: such lots are their own group, outside the thirds. No print between the bounce and T: no Q, V, M, the same group.

**Borders:** the values at one third and two thirds of the seen days' late lots, for each set and each T, carried unchanged to the new days. High = at or over the upper border; low = not high and at or under the lower one; the rest is the middle. With many equal values a third can be empty; it is said.

**For each mark:** lots, R a lot (the stored $ before the deposit, 5 $ = 1 R), $ and minuses in the three groups, both ranges; R high less R low with its 2.5 .. 97.5 % band by 3-day blocks (4 000 draws); the same difference inside equal time from the blow to the fill (50-100-200-500 ms-1-3 s and over) and inside equal size of the stick (5-5.5-6.5-8 % and over), so that a clock under another name is seen. Long / short and months for the main mark.

**Reading rule.** The main mark at fill less 4 ms, fine step, late lots, **splits** when R high less R low has one sign on both ranges and its band leaves zero out on one of them at least. The thesis's sign is minus. Whether the split is more than a clock is read from the difference inside equal time, and said beside. The other five marks and the other two moments are described; none of them can take the main's place after the numbers.

**Only if it splits with the thesis's sign:** one rule as a cancel. From the send and from 50 ms after the blow, at every print: A100 at or over its upper border - the limit is taken back, 4 ms on the way; a fill up to then stays. The 50 ms is a clock, said as such. Read beside live, rule Z and the 1 s life: $, fall, minuses, trades on one deposit, months and sides; as many late lots dropped at random; live made smaller to the same fall.

**Count of rules read on these days:** 40 before this page (H-602). This page adds 6 marks at 3 moments (18 readings, one of them named) and at most one rule.

## What came out (27.12, read after the above was pushed)

**The main mark does not split the late lots on the fine step: R high less R low +0.06 [-0.42 .. +0.59] on the seen days, -0.27 [-0.71 .. +0.13] on February - July. Two signs. The thesis is not carried there; no cancel rule is run, H-602's clocks stay as they are.** Not one of the six marks, at any of the three moments, has one sign on both ranges with its band off zero on both.

**Plain words: what the late minuses are made of.** Before their fill they look like the late pluses. Median share of $ against us in the last 100 ms: minus lots 67 % against 71 % (seen), 67 % against 69 % (new). The speed of the return 9.9 against 8.7 %/s and 9.2 against 9.5. The $ since the bounce against the stick 0.51 against 0.50 and 0.38 against 0.35. The time since the last new extreme 131 against 77 ms, then 58 against 114: it turns round. These marks do not see which late fill will lose.

**And the fast fills come into a full push.** Lots filled sooner than 50 ms: median share against us 93 % in minuses and pluses alike; 203 of 215 (seen) and 599 of 629 (new) stand in the high third, and they earn +0.68 and +0.63 R. A press against us at the fill is how the earning lot looks; it is no sign by itself that the stick runs on.

**What pays, and what to try next** (the verifier's sentence and count, fine step, $ before the deposit). The money is the fill inside 50 ms of the blow, into a push of 93 %: 215 lots a grid at 0.74 R on the seen days and 629 at 0.62 R on February - July, 78 and 91 % of the $; the late lots hold the rest at 0.22 and 0.08 R. So the next step is not another filter on the late lots but more fills of the fast kind: read H-607 / H-608 (the bounce from 1 %, the small grid of limits around the extreme, `В-384`) first by how many new lots fill inside 50 ms and what those pay. Second, as its own rule written in advance and read on days not used here: the main mark as a cancel on the coarse contracts alone, where high less low is -0.35 [-0.68; +0.23] on the seen days and -0.31 [-0.53; -0.09] on February - July.

Fine step, late lots (198 a grid seen, 499 new, 54 % of the minuses on both), fill less 4 ms, borders 0.55 and 0.79 of the seen days:

| share of $ against, last 100 ms | seen lots | R | minuses $ | new lots | R | minuses $ |
|---|---|---|---|---|---|---|
| low (to 0.55) | 66 | +0.31 | -190 | 155 | +0.28 | -472 |
| middle | 64 | -0.03 | -218 | 166 | -0.03 | -461 |
| high (0.79 and over) | 66 | +0.37 | -131 | 171 | +0.01 | -458 |
| no print | 3 | +0.38 | -6 | 7 | -0.06 | -14 |

The middle third earns nothing on both ranges, and the low third earns more than the rest on both. Both were seen after the numbers; neither was the question.

R high less R low, fine step, late lots, fill less 4 ms [2.5 .. 97.5 %]; the thesis's sign is given:

| mark | thesis | seen | new | seen, inside equal time | new, inside equal time |
|---|---|---|---|---|---|
| **A100** | minus | +0.06 [-0.42; +0.59] | -0.27 [-0.71; +0.13] | +0.10 | -0.22 |
| A20 | minus | -0.01 [-0.44; +0.55] | -0.08 [-0.52; +0.38] | -0.04 | -0.05 |
| A300 | minus | -0.08 [-0.48; +0.36] | -0.12 [-0.44; +0.21] | -0.03 | -0.18 |
| Q | plus | -0.29 [-0.69; +0.20] | +0.41 [+0.10; +0.73] | -0.20 | +0.49 |
| V | minus | +0.02 [-0.57; +0.50] | +0.45 [+0.06; +0.80] | -0.22 | +0.39 |
| M | minus | -0.01 [-0.41; +0.58] | -0.09 [-0.36; +0.20] | +0.28 | 0.00 |

- V on February - July is against the thesis (a fast return earns more) and is nothing on the seen days; inside equal time it changes sign there. Q turns round between the ranges.
- The other moments say the same: fill less 10 ms A100 +0.18 / -0.31 (A20 seen +0.44 [+0.06; +0.98], new -0.14); at the fill A100 -0.20 / -0.01. Inside equal size of the stick the numbers hardly move (`*/splits.tsv`).
- Main mark by side (seen / new): long -0.63 / -0.23, short +0.59 / -0.34. By month: seen October +0.05, November +0.45, December -0.11; new February -0.06, March +0.02, April -0.29, May -0.44, June -0.51, July -0.30.

**Every contract (the row beside) leans the thesis's way, and it must be said.** Late lots, the main mark, borders 0.57 and 0.83: R low / middle / high +0.31 / +0.10 / -0.04 (seen), +0.17 / -0.01 / -0.08 (new), in order on both; high less low -0.35 [-0.65; +0.12] seen, **-0.26 [-0.45; -0.07] new**; inside equal time -0.26 / -0.28; below zero in 7 of 9 months and on both sides of both ranges. The reading rule names the fine step, so this opens no rule: it would be a rule picked after the numbers. It says where the mark may work, on the coarse contracts.

**BABYUSDT's lot** (5 June, short) filled 18 ms after the blow: a fast lot by this page, with every $ of the last 300 ms against us, like most fast lots. No mark here would have told it apart.

**Count.** 40 rules were read on these days by H-602; this page adds none. It adds 18 readings of marks (6 x 3 moments), one named in advance, on two sets and on late and sooner lots.

**Not checked.** A feed delay (the robot is taken to know a print at its stamp; fill less 10 ms covers 6 ms of it for the share marks, and they say the same). The book at T: resting $ at our price and beyond it is not in these marks. No engine run. 1 October - 18 December is read for the third time or more by this family of questions.

**Gates and run.** Live rows reproduced before the reading: new 2 141.19 $ / 1 119.75 / 68.06, seen 954.36 / 406.25 / 52.41. Reader `alpha-look fast-turn --push` (`looks/src/fastturn/push.rs`), binary b5426ca5 on srv built from 8c576ef1c; `tools/p42/tk1125/push-at-fill/run.sh seen`, then `new`. Tables `push-at-fill/seen/`, `push-at-fill/new/` (lots with their marks: srv `/data/tk1125/push-at-fill/*/lots.tsv`).
