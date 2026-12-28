# TK-1125 critic: H-635, the brake on version 4 and the line at which the robot is switched off

Reviewed: `t3/tk1125-brake` @ 9c0a0a877, `kb/task/TK-1125/brake.md` with its tables and `looks/src/assembly/rows/brake/` (the page is the same at 1a3f4cc61). Verdict: **FIX, 5 must and 4 nice**. The brake stands. It is arithmetic, as the coordinator read it, and that is its strength.

Owner: «ну давай ещзе поищешь взлом для сокращения риска и наверно все будем думать над запуском в прод» · «13% просадка мне не нравится» · «меня интересует всегда просадка и риск ревард» · «таймер мне совсем не нравится» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии».

Every number: version 4 with a third off and the repaired stop, one 500 $ deposit, mean of the four grids, February - July | 1 October - 18 December 2026 (seen days), 4 ms unless said, LYNUSDT out. Fall = largest fall of closed $, % of 500 $. Bad case = one in twenty of the redraws of 3-day blocks is worse, the brake replayed in each. Stored lots, no engine run.

**Gate.** My own replay, written apart from the page's: version 4 4 614 / 10.1 / 1.96 | 1 475 / 9.5 / 2.12 (page 4 608 | 1 477); a1 4 424 / 7.1 / 1.98 | 1 410 / 7.1 / 2.15 (page 4 404 | 1 412). In February - July I halve 140 lots, the page 158: the state sits on its threshold, so a few cents move about 20 $. Bad case 10.8 -> 7.6 | 10.8 -> 7.6 (page 10.6 -> 7.4 | 10.7 -> 7.5).

Scope vs owner words: «просадка и риск ревард» -> every form as fall / risk-reward / $; «таймер мне совсем не нравится» -> no form here has a clock; «запуском в прод» -> one form, one definition of the fall, one switch-off line, each in words a programmer can code.
Speed first: stored lots and one small Rust program (srv `/tmp/tk1125-crit-br`, tmpfs); every count under 1 min, at most 3 threads; the page's own replay takes 1 597 s.
Drop basis: 3 conditions (the fall that trips, the fall that lets go, the size while on), 3 checked as detectors, 0 only label. No lot is thrown out, only made smaller.
False positive: "a1 passed a rule" is not a find: 95 of 100 histories with no memory at all pass it too (§2). Risk / reward does not improve (1.96 -> 1.98 | 2.12 -> 2.15); only the fall does.
False negative: a2 "does not pass" says little: in the world with no memory it passes both ranges in 39 of 100 histories. The brake's largest use is absent from the page: a broken edge (§1).
Axes: "the brake cuts the fall" = true plus, both ranges, both delays. "It found when lots are bad" = false plus. "Stopping altogether is worse" = true minus on February - July. "Too weak to pass from 6 %" = undecided, range too short.
Looks: 6 forms beside version 4 in the main table (a1, a2, the two asked for, and two of mine beyond the brief: the smooth form with a floor of a half, a quarter from 4 %), 7 thresholds as a curve, 9 straight lines, 30 settings of the money plan. All on seen days.

## The form for the launch (chosen on seen days)

**Two steps: half from a 4 % fall until it is under 2 %, a quarter from 7 % until it is under 3.5 %.**

| fall % / risk-reward / $ (bad case %) | 4 ms, Feb - Jul | 4 ms, Oct - Dec | 8 ms, Feb - Jul | 8 ms, Oct - Dec |
|---|---|---|---|---|
| version 4 | 10.1 / 1.96 / 4 614 (10.8) | 9.5 / 2.12 / 1 475 (10.8) | 18.1 / 1.63 / 2 794 (25.1) | 8.1 / 1.86 / 827 (11.9) |
| a1 | 7.1 / 1.98 / 4 424 (7.7) | 7.1 / 2.15 / 1 410 (7.6) | 12.5 / 1.72 / 2 562 (15.5) | 6.4 / 1.84 / 692 (8.3) |
| **two steps** | **7.1 / 1.97 / 4 385 (7.4)** | **7.1 / 2.15 / 1 370 (7.6)** | **10.2 / 1.75 / 2 330 (11.6)** | **6.4 / 1.84 / 692 (7.8)** |
| smooth, 1 - fall / 10 %, never under a quarter | 7.0 / 1.98 / 4 222 (7.4) | 7.0 / 2.12 / 1 323 (7.2) | 10.3 / 1.72 / 2 341 (11.4) | 6.8 / 1.85 / 679 (7.8) |

$ per $ of bad case: a1 115 | 37.3 | 33.1 | 16.7; two steps 118 | 36.3 | 40.3 | 17.7; smooth 114 | 37.0 | 41.0 | 17.5; version 4 86 | 27.4 | 22.3 | 13.9.

- **Why two steps.** At 4 ms it is a1 for 1 - 3 % of the $. When the robot is slower or its edge is broken it holds as well as the smooth form (§1). The smooth form costs 5 - 6 % more than a1 at 4 ms, because it cuts 836 of 1 486 lots at every small fall.
- The three starts of the 3-day blocks keep the picture: two steps against a1, $ per $ bad 118 / 123 / 114 against 115 / 124 / 108, October - December 36.3 / 34.2 / 34.6 against 37.3 / 34.6 / 35.6.
- «until it is under 3.5 %» is mine: the same half of the threshold as in a1. Not tuned.
- Beyond the brief and not advised: a quarter from 4 % gives fall 5.7 | 6.0, bad 6.2 | 6.2, 4 113 | 1 347 $, but at 8 ms October - December it leaves 522 of 827 $.
- At 8 ms in October - December every brake costs much: a1 16 % of the $. a1 passes the page's 80 % rule there on one block start of three (51 / 82 / 71).

## 1. Is it arithmetic

**Two thirds of it, 56 - 66 %.** Lots drawn one by one on the range's own moments of sending, so that nothing remembers anything:

| bad case, version 4 -> a1 | Feb - Jul | Oct - Dec |
|---|---|---|
| lots one by one, no memory | 9.4 -> 7.3 | 8.5 -> 6.7 |
| blocks of 3 days, as lived | 10.8 -> 7.6 | 10.8 -> 7.6 |

- The rest is there because losses come in the same days: version 4's own bad case is 1.4 | 2.3 points deeper than with no memory, and the brake cuts just that part. Blocks of 1, 5 and 10 days give the same ratio, x0.69 - 0.72.
- «4 + 6.6 / 2 = 7.3» is close and a little kind: 10.8 gives 7.4, counted 7.6; at 8 ms 25.1 gives 14.6, counted 15.5.
- «The price is half the income of the lots sent inside deep falls»: yes, but there are more of them than version 4 shows. At half speed the hole takes longer to fill: 140 | 50 lots sent at half against 95 | 27 sent inside version 4's own 4 % falls.

**Are lots after a loss as good as others?** Nearly. Inside a 4 % fall a lot earns 0.87 against 1.12 % of its size | 0.84 against 1.07. That is a fifth less and still far above zero. In February - July it is just past chance (one in 20 of the shuffles is under -0.22, seen -0.25), in October - December inside it. At 8 ms the two ranges disagree (0.38 against 0.88 | 1.00 against 0.67). So no sign to trade on.

**The break-even is the other way round from the question.** Worse lots inside a fall make the brake pay more. It stops paying only if they are better:

| lots inside a fall earn, x the usual | 0 | 0.5 | 1 | 1.5 | 2 | 3 |
|---|---|---|---|---|---|---|
| a1 has more $ per $ of fall, % of draws, Feb - Jul | 100 | 100 | 100 | 89 | 50 | 11 |
| the same, Oct - Dec | 100 | 100 | 97 | 78 | 34 | 6 |

Seen: 0.78 on both ranges. The brake turns into a cost only if a fall is the best time to trade, about twice as good as usual.

**A broken edge: here the brake is worth most.** The same lots, a constant part of the size taken off each, the first 300 lots (37 - 50 days), % of the 500 $:

| | version 4 | a1 | **two steps** | smooth |
|---|---|---|---|---|
| mean at zero: one-in-20 fall | 52 / 51 | 31 / 29 | **19 / 18** | 19 / 18 |
| mean at minus half of today's: median result | -87 / -89 | -48 / -49 | **-27 / -28** | -27 / -28 |
| the same: one-in-20 result | -130 | -70 | **-38** | -38 |

With no brake a robot whose edge turned to minus half loses nearly nine tenths of the deposit in 300 lots. a1 leaves half of it, two steps leaves three quarters. A flat 0.95 of the size gives a fall of 50 / 49 and a result of -83 / -86. In February - July a queue that drops 57 % of the winners at 8 ms: bad case 127 -> 69 -> 38 %.

## 2. More than a smaller size, more than chance

- **More than a smaller size: yes.** A flat share moves $ and fall together, so its $ per $ of fall is version 4's by construction; the paired share against version 4 already is the test against a smaller size.
- **86.8 against 80 is not a narrow escape.** Other block starts 97.5 and 98.1; blocks of 1, 5, 10 days 90.5, 96.5, 86.8.
- **Four tried, one kept: no luck needed, and no find either.** I made 120 histories with no memory and read the page's rule on each: a1 passes both ranges in 95 of 100, a2 in 39.
- **The threshold is a slope, not a peak.** $ per $ of bad case from 2 / 3 / 4 / 5 / 6 / 7 / 8 %: 112 / 116 / 116 / 98 / 100 / 101 / 95 | 39 / 38 / 38 / 33 / 32 / 31 / 27. Lower trips earlier and costs more $: from 2 % 4 149 | 1 278 $. 4 % is a fair corner.

## 3. The fall a live robot reads

**Open lots do not need to be counted.**
- At most 4 lots are open at once in a grid; all their stops together are 3 % of the deposit. 44 | 36 lots a grid are sent with another open.
- Counted at their stops in the brake's state: 142 halved lots instead of 140 and 4 422 $ instead of 4 424; October - December and 8 ms unchanged.
- The fall itself with open lots at their stops: version 4 10.7 | 9.6, a1 7.4 | 7.2. At their worst single print 12.4 with and without the brake: one 8 ms wick on COSUSDT, a lot that closed at -0.8 $.
- What this does not see: a stop sold far past its price with several lots open.

**% of what.** Three bases, my linear count of the money plan (below):

| base | what goes wrong |
|---|---|
| 500 $ for ever | once the deposit has grown, one or two losses trip it: 324 of 1 512 lots cut in place of 0, -12 | -11 % of $ |
| the peak of the deposit, profits not put back | it falls asleep: orders stay 500 $, the peak grows, 8 lots cut in place of 155 |
| **the working deposit** | the same protection at any size; counted with all, half and none of the profit put back; a withdrawal does not touch it by construction |

**The definition, for the code:**
«Keep a running sum I. When a piece closes, add its result with fees divided by W, where W is the working deposit from which that order's size was computed (500 $ while the deposit is fixed). Fall = the highest I so far less I now. The size of the next order: full; half from a fall of 4 % until it is under 2 %; a quarter from 7 % until it is under 3.5 %. I, its highest and the two marks are written to disk and survive a restart. No clock; open lots are not counted.»
At a fixed 500 $ this is the page's brake to the dollar (4 379 = 4 379, 1 416 = 1 416 in the plan's counter).

## 4. The smooth form

In the table on top. It protects as well as two steps and costs 3 - 4 % more $ at 4 ms. With a floor of a half in place of a quarter it is worse at 8 ms (bad 14.9 against 11.4).

## 5. The switch-off table

**The lines are of a robot without the brake.** With it the $ and the fall are other numbers; won % does not move. One look, one in 20, both ranges:

| after | won under, % | $ under: no brake -> two steps | fall over, %: no brake -> two steps |
|---|---|---|---|
| 20 lots | 40 | 4 -> -2 | 6.6 -> 5.5 |
| 50 | 48 | 74 -> 62 | 7.5 -> 5.9 |
| 100 | 51 | 194 -> 163 | 8.7 -> 6.4 |
| 200 | 54 | 457 -> 406 | 8.7 -> 6.5 |
| 300 | 56 | 726 -> 657 | 9.0 -> 6.7 |

(My lines without the brake are the page's within 7 $ and 0.1 point.) A braked robot read by the page's fall line, 8.9 %, is called too late.

**One look is not how a robot is watched.** The page's lines read after every lot from 20 to 300 call a sound robot in 33 % (won), 26 % ($) and 20 % (fall) of the draws; at the five counts alone 19, 16 and 17 %.

**The line for a robot looked at after every lot,** one in 20 over the first 300 lots (5.5 % on fresh draws), two numbers, nothing to look up:

**Switch off when, from the 20th lot on, won lots are fewer than 0.575 x lots - 13.6, or the fall is over 7.2 %.** (50 lots: under 16 won; 100: under 44; 200: under 102; 300: under 159.) Without the brake: 13.3 and 9.7 %.

| two steps: called by 50 / 100 / 200 / 300 lots, % (median lot) | queue, 70 % of fills | queue, 85 % of fills | 8 ms |
|---|---|---|---|
| **won line or fall line** | 30 / 81 / 100 / 100 (67) | 3 / 14 / 47 / 68 (212) | 15 / 33 / 57 / 74 (166) |
| won line alone, less 11.2 | 32 / 88 / 100 / 100 (62) | 1 / 19 / 53 / 72 (192) | 1 / 10 / 28 / 42 (over 300) |
| $ alone, under 2.2 x lots - 109 | 34 / 82 / 99 / 100 (62) | 4 / 20 / 43 / 56 (248) | 9 / 29 / 56 / 70 (173) |
| fall alone, over 6.7 % | 34 / 62 / 86 / 95 (76) | 6 / 14 / 29 / 41 (over 300) | 20 / 40 / 66 / 82 (133) |

- **«Won % first, $ beside»: won first stands, $ beside does not add.** With a queue at 85 % one look needs 165 lots for half and 360 for 80 % by won, 165 and 382 by $: five to six times later than the page's 30 / 60. Beside won the fall is the better partner: it sees a slow robot, which won does not, and with two steps it costs no $ line that changes with every size plan.
- So a milder queue is not seen in the first ten days. It is seen in a month or more, and the fall at that call is about 6 - 7 % of the deposit.
- The delay is not to be read from results at all: the robot has its own timestamps (the page says so too).
- The lines rest on the same seen days. A season with a lower share of won lots crosses them with the robot sound.

## 6. With H-624's money plan

**First, the units.** H-624's 4.6 | 6.1 % is of the deposit's peak, H-635's 10.1 | 9.5 % is of 500 $. In H-624's unit version 4 at a fixed 500 $ and 1x is 4.6 | 4.7 %, bad 6.6 | 7.3. The two pages must not be put side by side.

My count of the plan is linear in the order's size (no fill share, no walk through the book): 5 922 $ / 3.7 % / bad 5.7 | 2 037 / 4.6 / 4.7 against H-624's 4 475 / 4.6 / 6.7 | 1 473 / 6.1 / 7.8, whose stop was not yet repaired. Read the differences only. Fall and bad case in % of the peak:

| all profit back, 0.5 % of the book | 4 ms $ / bad | 8 ms $ / bad |
|---|---|---|
| 0.7x | 5 922 / 5.7, 2 037 / 4.7 | 3 631 / 11.3, 817 / 7.2 |
| **0.7x with two steps** | 5 922 / 5.0, 1 990 / 4.6 | 3 410 / 7.6, 761 / 5.8 |
| 0.6x, no brake | 5 544 / 5.0, 1 716 / 4.5 | 3 327 / 10.4, 685 / 6.3 |
| 1x with two steps | 6 601 / 6.0, 2 645 / 5.2 | 3 820 / 8.3, 1 091 / 7.1 |

- **They add up, in different weather.** At 4 ms the plan has done most of the work: 0 and 9 lots are cut, 0 and 2 % of $. At 8 ms the brake takes a further third and a fifth off the bad case for 6 - 7 %.
- **It is not the same thing twice:** at about the same bad case, or a smaller one, the brake leaves more $ than a smaller leverage in all four cells (5 922 against 5 544, 1 990 against 1 716, 3 410 against 3 327, 761 against 685).

## FIX

Must:
1. `brake.md:11` -> add after the first sentence of the block: «**For the launch (the critic, chosen on seen days): two steps, half from 4 % until under 2 %, a quarter from 7 % until under 3.5 %: 7.1 / 1.97 / 4 385 | 7.1 / 2.15 / 1 370 at 4 ms, 10.2 / 1.75 / 2 330 | 6.4 / 1.84 / 692 at 8 ms, where a1 gives 12.5 / 1.72 / 2 562 | 6.4 / 1.84 / 692. With the edge at zero the one-in-20 fall of the first 300 lots is 19 %, a1 31, version 4 52.**»
2. `brake.md:42` -> replace the paragraph by: «**Why it pays (the critic's count).** Arithmetic: past 4 % a fall grows at half speed. With the lots drawn one by one, no memory left, the bad case still goes 9.4 -> 7.3 and 8.5 -> 6.7, 56 - 66 % of the gain; the rest is that losses come in the same days. 95 of 100 histories with no memory pass our rule, so the pass is no find. Lots inside a fall earn a fifth less than others and still earn; the brake would turn into a cost only if they earned about twice the usual.»
3. `brake.md:46` -> replace «A live robot is worse than the backtest in only one draw of 20 / of 100 if:» by «**Version 4 without the brake, one look.** With two steps on: $ under -2 / 62 / 163 / 406 / 657, fall over 5.5 / 5.9 / 6.4 / 6.5 / 6.7 % after 20 / 50 / 100 / 200 / 300 lots; won % the same. A live robot is worse than the backtest in only one draw of 20 / of 100 if:»
4. `brake.md:73` -> replace the bullet by: «**On the launch page, looked at after every lot from the 20th: switch off when won lots < 0.575 x lots - 13.6, or the fall > 7.2 % (two steps on). One sound robot in 20 is called within 300 lots.** It calls the 70 % queue at a median of 67 lots, an 85 % queue at 212, 8 ms at 166. $ adds nothing beside won and changes with every size plan.»
5. `brake.md:7` -> add at the end: «**Fall here is % of 500 $; H-624's is % of the deposit's peak, where version 4 reads 4.6 | 4.7 %. Live: a running sum of closed result / the working deposit the order was sized from.**»

Nice:
6. `brake.md:79` -> replace by: «Closed $ is enough for the brake: at most 4 lots are open, 3 % of the deposit to their stops; counting them changes 2 lots of 1 484. Not seen: a stop sold far past its price with several open.»
7. `brake.md:80` -> replace by: «At 8 ms a1 costs 8 | 16 % of $ and passes the 80 % rule in October - December on one block start of three. Not run on new days.»
8. `brake.md:81` -> replace «far more often than once in 20 (not measured)» by «in 33 % (won), 26 % ($), 20 % (fall) of the draws within 300 lots».
9. `brake.md:82` -> replace «a milder queue takes more lots to see (not measured)» by «with 85 % of the fills one look needs 165 lots for half and 360 for 80 % by won %, 165 and 382 by $».

## Development

- **1x under the brake in the money plan:** 6 601 / 6.0 | 2 645 / 5.2 against 0.7x without it 5 922 / 5.7 | 2 037 / 4.7, and at 8 ms a smaller bad case with more $. This is the income side the page's «Next» asks for. It needs H-624's own counter (fill share, the book's walk).
- **The brake in the clean reading of 2025.** It has no fitted sign, so one row with two steps beside version 4 costs one reading; what to expect: fall x0.7 - 0.8 for 5 - 7 % of $.
- **The switch-off on version 4's own paper size:** the won line needs no size, so the robot can go on counting it while the orders are at a quarter.
- **A step for a slow robot by its own timestamps** (send to answer over 6 ms on the last 20 orders -> half): it sees the delay at once, where results take 130 - 170 lots. Not counted.

## Not checked

Long and short apart for the two new forms (the page has a1's). New days. The brake inside H-624's own counter. A stop far past its price with several lots open. The let-go at 3.5 % against other values.
