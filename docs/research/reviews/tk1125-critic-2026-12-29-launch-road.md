# TK-1125 critic: the launch page at the 4 ms road

Reviewed: `kb/task/TK-1125/launch.md` @ 89417b66f (`t3/tk1125-launch-road`), with `delay-tail.md`, `spec-v10.md`, `brake/road-*.tsv`, `looks/src/assembly/rows/brake/road.rs`. Verdict: **FIX, 9 must and 2 nice, texts only. The variant, the brake and the fall of 8.6 % stand. Step (b) does not: «30 promised fast won, 19 filled» lets through a robot that never gets the first ms in 43 of 100 cases on February - July.**

Owner: «все будем думать над запуском в прод» · «кажется что входы внутри этих 4мс это фейки» · «меня интересует всегда просадка и риск ревард»

Row = largest fall % of 500 $ / risk-reward / $; February - July | 1 October - 18 December 2026, seen days, backtest, brake on, mean of four grids. My replay of the stored 4 ms lots gives 7.1 / 1.98 / 4 366 | 7.1 / 2.15 / 1 372, the page's row before R5.

**Best working variant: version 4, a third at +2.5 %, brake, 1x, 500 $: 7.1 / 1.98 / 4 362 | 7.1 / 2.15 / 1 366; plan 7.4 / 1.91 / 3 997 | 7.2 / 2.04 / 1 165.** It survives a refused first ms: 7.6 / 1.97 / 3 443 | 5.0 / 2.14 / 708 even if every such order is lost.

Scope vs owner words: «фейки» -> the count now asks about the first ms by itself, won and lost lots alike; «просадка и риск ревард» -> every refusal is a full row, not only $; «запуском в прод» -> §4 says what real orders do not need. No new version, no new sign.
Speed first: stored lots only, numpy on srv, no engine; the gate 8 s, each count 1 - 6 min on one thread, up to seven at a time beside another task's walk, 30 GB of RAM available.
Drop basis: 5 conditions (three counts of fills, the fall of 8.6 %, the cap of 100 small lots), 5 checked as detectors, 0 only label; none takes a trade out of the result.
False positive: the first ms alone holds 20 | 53 % of the $, so October - December leans on the one ms nobody has tested; its best month holds 54 % (6 ms, no brake).
False negative: a robot behind 5 000 $ at our price still earns 60 % of the $ on February - July (4 ms, no brake), and the page's count stops 9 | 6 of 100 such robots.
Axes: "19 of 30 separates fakes" = false plus on February - July. "Half of the first ms refused kills the version" = false minus. "8.6 % guards the deposit" = true plus. "Equal send by send = ready for orders" = false plus.

Models in use: «as in life» here = the Tokyo feed by crowd + 0.6 ms, drawn by the second, a send later than 8 ms takes its 8 ms lot (kinder than the page's row: 7.4 / 1.95 / 4 127 | 6.8 / 2.11 / 1 272). «5 000 $ ahead» = that much must trade at our price before us; the hardest queue I can count, the real one is not known. 180 days = 60 blocks of 3 days of one range, 1 600 histories. Tables: `tk1125-critic-2026-12-29-launch-road-{live,line}.tsv`.

## 1. Step (b): the count

**At 4 ms the old bar has both errors over 1 in 20, and it is blind to the owner's doubt.** Of 100 counts, February - July | October - December:

| count, bar | stopped: sound | sound, 5 000 $ ahead | passed: half of all fast fills refused | half of the fast **won** missing | half of the first ms refused | the whole first ms refused |
|---|---|---|---|---|---|---|
| page: 30 fast won, 19 | 0 \| 0 | 9 \| 6 | 8 \| 5 | 7 \| 5 | **90 \| 29** | **43 \| 0** |
| 20 of the first ms, won and lost, 14 | 0 \| 0 | 3 \| 1 | 5 \| 4 | 60 \| 55 | 4 \| 4 | 0 \| 0 |
| 30 fast, won and lost, 20 | 0 \| 0 | 1 \| 0 | 3 \| 3 | 60 \| 63 | 84 \| 21 | 19 \| 0 |
| **both together** | **0 \| 0** | **8 \| 4** | **1 \| 2** | 38 \| 51 | **5 \| 3** | **0 \| 0** |
| 40 fast won, 25 | 0 \| 0 | 9 \| 1 | 4 \| 3 | **5 \| 5** | 91 \| 30 | 46 \| 0 |

- **Why won lots alone were the wrong object.** An order that never stood in the book misses won and lost lots alike. Only a queue takes the won ones first. So fakes are asked over all fast lots, sooner; the queue over won lots, later.
- **Two counts end (b), the third ends (c).** A robot without half of its fast won lots still earns 7.8 / 1.98 / 2 332 | 8.2 / 2.23 / 663 (page), so nothing is lost by seeing it later.
- **Days from any day** (middle / nine in ten / most): both counts 11 / 21 / 32 | 8 / 18 / 21. The page's 30 fast won: 10 / 21 / 30 | 14 / 24 / 27. 40 fast won: 13 / 26 / 37 | 18 / 30 / 33.
- **$ at 20 $ an order on 100 $:** worst lot -1.25 | -1.35, largest fall 4.1 | 4.2, never more than 3.4 under the start; 14 days +28 | +18 on the mean, +7 | +4 at the worst. No stretch of 30 fast won lots ends below zero on the seen days.
- **With 3 ms for the order** the hardest queue stops 16 | 15 of 100 in place of 8 | 4: a stop then means «road or queue», not «fake».

**The border of 4 ms stands, and needs a second one at 1 ms.** A robot 2 ms later than the replay still gets 94 | 84 % of the won lots of 2 - 4 ms, 77 | 74 % of those of the first ms and all of 5 - 8 ms. So a road up to 4 ms late loses nothing beyond that border. On the drawn road 96 | 94 % of the promised fast won lots are filled.

## 2. The switch-off line: 8.6 % stands, not redrawn

| 180 days, line at 8.6 % (20 $, count on, cap 100) | fall passed one time in 20 | crosses 8.6 % | $ without -> with the line | one in 20 worse than |
|---|---|---|---|---|
| sound, 4 ms | 7.4 \| 8.2 % | 0.0 \| 1.1 % | 4 387 \| 3 213, the same | 3 713 \| 2 613 |
| sound, as in life | 8.0 \| 8.1 % | 1.2 \| 0.4 % | 4 128 \| 2 906, the same | 3 462 \| 2 325 |
| half of the fast won gone | 8.7 \| 9.2 % | 6.6 \| 13.3 % | 2 371 -> 2 370 \| 1 499 -> 1 497 | 1 801 \| 1 032 |
| no edge | 34 \| 31 % | 100 %, at lot 109 \| 98 | 12 -> 10 \| 12 -> 5 | -122 -> **-50** \| -114 -> **-55** |
| edge minus half of today's | over 100 % | 100 %, at lot 40 \| 36 | -583 -> -43 \| -449 -> -45 | -61 \| -64 |

- **Where it stands hardly matters between 7.5 and 10 %.** The one-in-twenty result of a robot with no edge is -47 | -53 at 7.5 %, -50 | -55 at 8.6, -54 | -60 at 10. A false call costs 4 - 11 $, because the action is «20 $ and count on».
- A 1-in-20 line per half-year at 4 ms would be 7.4 | 8.2 %. That is a redraw on seen days for about 3 $: not worth it. 8.6 lies 0.4 above it on the worse range.
- **A still-coin jump does not end a sound robot.** With one lot of -57.5 or -64 $ put in, the line is crossed in 81 - 95 of 100 histories, the robot comes back after 33 - 46 small lots, ends off in 0.3 at most, and the line costs 15 - 26 $.

## 3. The first ms

| 4 ms, brake | February - July | October - December |
|---|---|---|
| not refused | 7.1 / 1.98 / 4 366 | 7.1 / 2.15 / 1 372 |
| **refused wholly, the order waits for the next prints** | **7.3 / 1.97 / 4 002** | **7.6 / 2.28 / 1 208** |
| half by chance, waits | 7.0 / 1.97 / 4 190 | 7.4 / 2.22 / 1 293 |
| refused wholly, the order is lost | 7.6 / 1.97 / 3 443 | 5.0 / 2.14 / 708 |
| half by chance, lost | 7.4 / 1.97 / 3 918 | 6.0 / 2.18 / 1 053 |
| bound: only the won ones lost, all \| half | 9.0 / 2.10 / 2 722 \| 7.6 / 2.01 / 3 578 | 9.1 / 2.17 / 271 \| 8.1 / 2.24 / 832 |

- **Others in front of us are the second row, not the fourth.** They take the first ms's prints, our order still stands, and in 89 | 88 of 100 cases later prints fill it before its exit. That costs 8 | 12 % of the $. The fourth row is an order that never got there.
- **It is about one ms of road.** The fixed 5 ms cell is 3 919 | 1 140 (mix). The measured road is 2.2 - 2.7 ms, so a whole lost ms still lies inside the 4 ms row (my reasoning; the robot's own work is not in it).
- **Can (b) see it?** The page's count: no on February - July. The first-ms count: yes, wholly and by half. A fill one ms later counts as filled in both and must be read from the log: fill ms - arrival ms.

## 4. The plan as a whole

**What can lose money and is not said:**
1. **The guard is not in the plan's $.** Steps (c) and (d) require the far stop, which costs 7 | 3 % and takes risk / reward from 1.98 | 2.15 to 1.79 | 2.08 at 3 distances. The plan with it is about 3 720 | 1 130 $ (arithmetic).
2. **(b) passes a road of up to 7.5 ms, the plan needs about 5.** At 7 ms it is 2 922 | 832 $.
3. **(c) has no end and no loss.** No edge: 25 - 28 $ one time in twenty; a still-coin lot 29 - 32 $ at once. At (d) twice that.
4. **(a2) is not «cents»** if the killed robot leaves a lot on a running coin: up to about 6 $, the page's own arithmetic.
5. **Margin at (b):** 16 resting + 5 open orders of 20 $ = 420 $ on a 100 $ account. At 1x orders are refused and look like fakes.

**Order of steps: right. Missing:** a far stop and a close under 5 $ in the drill. **Cannot be done as written:** a partial fill cannot be ordered at 20 $, so (a2) would never pass «all six».

**What may be cut so that the first real order comes sooner.** Step (b) sends a flat 20 $ and asks only «filled or not». It needs M1 - M4, signed orders, the account stream, cancel-all and close-all at a restart, the position check, filters, hedge mode. It does **not** need M5 (size, book, deposit, brake), the take and the 100 ms limit of M6, the exit prices of M7 and M8, the live book, the watcher or the far stop. Exits at (b): stop and colour turn, both by market. No blind spot if the full exits then run at 20 $ before (c). Steps (a) and (b) share the daily replay, so it comes first. Positions up to 1 000 $ are no launch question.

## 5. The module table: what «equal send by send» proves

**Proves:** the core repeats the engine's decisions one event at a time, without a later print. Needed, and enough for step (a).

**Does not prove:**
1. **That fills are real.** M7 is built from the engine's own functions (`fillcap`, `CapBook`, `through_tape`): the same assumption on both sides.
2. **The bar in life.** The core gets bar ends cut from the prints' stamps; in life the clock ends the bar while its last prints are still flying (9 of 10 within 2.2 ms, in a crowd 15). It is nowhere on the page. The cure is cheap: a colour exit 3 - 4 ms later costs about 0 $ (`delay-tail.md`).
3. **Refusals.** The simulator gets the engine's list.
4. **The brake.** Sizes are compared before the deposit, and the brake lives on what the deposit let in: it is compared nowhere.
5. **Exits, much.** The two days hold 22 | 23 lots of version 4 a grid, 8 | 5 of the first ms, 5 | 6 sold in more than one piece.
6. Partial fills, lost answers, doubled messages, a cancel that meets a fill, reconnects, the raw stream against the archive. (a) sees the last, (a2) some, the rest needs made-up messages fed to the core.

## 6. Ready texts, word for word

Must:

**T1. `launch.md:166` ->** «| **(b) the live count: is what the tape promises in the first 4 ms really filled?** | **20 $ an order**, flat; 10x for the margin only (16 resting + 5 open orders = 420 $, 42 $ of margin); **100 $ on a sub-account of its own, the most that can be lost**; stored 4 ms lots at 20 $: worst lot -1.35 $, largest fall 4.2 $, mean 14 days +28 \| +18 $ | **Two counts, won and lost lots alike: of 20 promised in the first ms after the arrival at least 14 filled, and of 30 promised within 4 ms at least 20.** Promised = the **4 ms** replay of the same day's tape; filled = the robot has a fill of the same coin and side within 2 s. Of 100 sound robots 0 are stopped, 8 \| 4 behind 5 000 $ at our price; 1 \| 2 pass with half of the fast fills refused, 5 \| 3 with half of the first ms, 0 with all of it (seen days). 11 \| 8 days at the middle, 21 \| 18 nine times in ten, 32 \| 21 at most. The road by $ from the robot's log: up to about 5 ms the plan row stands, from 5 to 7.5 the plan is that road's row | either count short: no larger size until the cause is found; the road over 7.5 ms |»

**T2. `launch.md:167` ->** «| (c) half: are larger orders filled as the small ones, do the exits cost what the replay says? | 250 $ working deposit; no edge: 25 - 28 $ one time in twenty; one still-coin lot 29 - 32 $ at once | **40 promised fast won lots since the first day of (b), at least 25 filled** (of 100: 9 \| 1 stopped behind 5 000 $, 5 \| 5 pass with half missing; 13 \| 18 days at the middle, 37 \| 33 at most); filled $ against ordered $ and exit price against the replay, lot by lot (bar set from the log of (b), before (c)); the line not crossed; watcher and far stop | under 25; the switch-off line |» In `:168` the size cell -> «500 $; no edge: 50 - 55 $ one time in twenty; one still-coin lot 57 - 64 $ at once».

**T3. `launch.md:170 - 171` ->** «- «Fast» = filled within 4 ms of the order's arrival on the replay of the same day's tape; «fast won» = with a result above zero. A robot 2 ms later than the replay still gets 94 \| 84 % of the won lots of 2 - 4 ms, 77 \| 74 % of the first ms and all of 5 - 8 ms.
- **If (b) falls short:** the size does not grow. The first ms wholly refused, the order lost: 7.6 / 1.97 / 3 443 \| 5.0 / 2.14 / 708; the order still standing and filled by later prints: 7.3 / 1.97 / 4 002 \| 7.6 / 2.28 / 1 208, which the count does not see: the log writes fill ms - arrival ms. Half of the fast won lots missing: 7.8 / 1.98 / 2 332 \| 8.2 / 2.23 / 663. The 3 - 5 % sticks stay off.»

**T4. `launch.md:142`** heading -> «### The switch-off line (drawn at 6 ms, read again at 4 ms: it stands)». **`:33`**, «rules of §5 counted on it» -> «the fall of 8.6 % was drawn on it». **`:156` ->** «- **At 4 ms over 180 days** (critic, `tk1125-critic-2026-12-29-launch-road.md` §2): a sound robot crosses 8.6 % in 0.0 \| 1.1 % of histories, as in life 1.2 \| 0.4; with half of the fast won lots gone in 6.6 \| 13.3 %, and it still earns 2 371 \| 1 499 $ against 4 387 \| 3 213; with no edge always, at lot 109 \| 98, and it loses 50 \| 55 $ one time in twenty (122 \| 114 without the line).» **`:157`, add:** «It does not end a sound robot: back after 33 - 46 small lots, 15 - 26 $ lost by the line.» **`:158` ->** «- Not redrawn: at 4 ms one sound half-year in twenty falls over 7.4 \| 8.2 %; a line anywhere from 7.5 to 10 % moves the one-in-twenty loss of a robot with no edge by 7 $.»

**T5. `launch.md:165` ->** «| **(a2) the drill, one quiet coin, 20 $:** a send and its cancel; a refused post-only; a long and a short at once; a close under 5 $ in hedge mode; a far stop set, moved and cancelled; the robot killed with a lot open and started again, the watcher closes it; own lots = the exchange's position after each. A partial fill cannot be ordered: made-up messages to the core | cents; up to about 6 $ if a lot is left on a running coin | all as written | any difference |»

**T6. `launch.md:164`**, «(coin, side, ms, price; ours)» -> «(coin, side, price, and the exchange's stamp of the bounce print, not the ms of our send; ours)».

**T7. `launch.md:180` ->** «| (b) | counted by the critic: the two counts, their errors, days, $ at 20 $ |». **`:181` ->** «| (c) | half of the 4 ms row by arithmetic: 2 181 \| 683 $, the same fall in % |». **`:182`**, end -> «not needed before (d)».

**T8. `launch.md:207`**, in (3) after «compare before the deposit» add «; the brake apart: the engine's closed pieces fed to M5, the share equal at every send». **After `:208` a new paragraph:** «**Equal does not prove:** that fills are real (M7 is made of the engine's own functions), refusals (the list is given), much of the exits (22 \| 23 lots of version 4 a grid on these days, 8 \| 5 of the first ms, 5 \| 6 in more than one piece: before (c) the core runs over all stored days), and the bar in life: the clock ends a bar while its last prints are still flying, 2.2 ms for 9 of 10, 15 in a crowd. The core closes a bar N ms after its end, N = 0 in the comparison; a colour exit 3 - 4 ms later costs about 0 $ (`delay-tail.md`).»

**T9. `launch.md:56`, add at the end:** «**The plan's $ do not hold the far stop:** at 3 distances about 3 720 \| 1 130 $ and risk / reward about 0.2 \| 0.1 lower (arithmetic).» **`:7`**, after «442 $, the poorer and later range» add «; with the far stop of steps (c) and (d) about 620 \| 430».

Nice:

**T10. After `launch.md:172` a new paragraph:** «**What the first real order needs:** M1 - M4, signed orders, the account stream, cancel-all and close-all at a restart, the position check, filters, hedge mode, the daily 4 ms replay. **Not before (c):** M5, the take and the 100 ms limit of M6, the exit prices of M7 and M8, the live book, the brake, the watcher, the far stop. At (b) the lot leaves by market at the stop or at the colour turn; the full exits run at 20 $ before (c).»

**T11. `launch.md:124`, a row after it:** «| 2a | the first ms after the arrival goes to others | the order still stands: -364 \| -164 (brake); the order is lost: -923 \| -664 | fill ms - arrival ms, promised first-ms lots filled |». After `:131`: «| 9a | the clock ends a bar before its last prints are heard | not known; exits 3 - 4 ms later about 0 | last print's arrival - bar end |».

## 7. Development

1. **What works and why.** The income does not hang on the first ms by itself but on standing in the book when the sweep comes; an order that waits one ms more keeps 92 | 88 %. So speed under 4 ms buys insurance against a queue, not only $.
2. **Next, cheapest: the first-ms count as soon as M4 and the order code exist.** 20 lots, 11 | 7 days at the middle; it answers the owner's doubt before the exits are written.
3. **The same count for lost lots beside won ones, every day.** Won missing and lost filled = a queue; both missing = the order was not there; both filled late = the road. Three causes, one table, no money.
4. **The far stop read in risk / reward:** 2 distances keep the lowest fall on October - December (6.1 / 1.99), 3 the best risk / reward. The outsider to try: the far stop on still coins only, where the 57 - 64 $ jump sits.
5. **Waiting N ms after a bar:** read the first-print loss on the robot's log of (a), no orders needed.

## Not checked

The real queue at our price; whether late seconds and refused orders come together (drawn apart here); fakes that come in runs of days; the cells of 2 and 3 ms (under check). A refused first-ms lot keeps its stored exit. The bars 14, 20 and 25 were picked among 28 looked at on both seen ranges. Page numbers and file pointers are the verifier's.

Looks: 8 robots x 28 bars and 3 pairs of bars; 6 robots x 4 lines x 2 roads; 7 forms of the first ms, with and without the brake; 2 jumps x 4 lines; 2 ranges; seen days; no version chosen. Scripts: srv `/dev/shm/tk1125-critic-road/` (gone at a reboot).
