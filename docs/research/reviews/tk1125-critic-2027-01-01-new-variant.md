# TK-1125 critic: the variant marked new (C = version 4 + the 3 - 5 % sticks), its spec and its lots, 1.01.2027

Read: `kb/task/TK-1125/spec.md` v13 (section «C», 2 - 14, the table of origins), `double-set.md`, `small-sticks.md`, `dec31.md`, `double-2025.md`, `room-left.md`, the records of 30 - 31.12; `looks/lots/src/`, `looks/src/assembly/rows/sticks*`, `src/wickentry/blow.rs`, `bot/src/main_loop.rs`.

Owner: «последний вариант с маркировкой "новый" перепроверь спеку» · «выглядит на удивление очень хорошо» · «не забывай проверять себя в спеке на хуйню» · «надо доебаться» · «ты куда то не туда свернул. опять взлом системы за счет риска» · «меня интересует всегда просадка и риск ревард»

**Verdict: FIX, texts and one row of risk; the $ stand. 11 910 $ at 7.27 % / 1.85 is right to the dollar by my own replay, no lot needs the future, and it is not a larger bet. Two sentences under it are too good: «the same fall» holds at 4 ms only (6 ms: 13.5 against 8.3 %), and 91 % of the extra money is February - August (September - December: x 1.21).**

All figures: 1 February - 31 December 2026, one 500 $ deposit a grid, mean of four grids, launch brake, 4 ms, every sent order holding its room, largest fall % / risk-reward / $, unless said. The 3 / 6 / 8 ms rows end on 29 December and count filled orders only (no list of sent orders is stored there; at 4 ms this is worth +1 %). Stored lots = measured; «model» is marked. No engine run, no day of 2027, nothing of 2025 opened but its pages.

**Gate.** My replay, written from the rule in Python over the stored tables of `/dev/shm/tk1125-day31` (`tk1125-critic-2027-01-01-new-variant.py.txt`): version 4 7.17 / 2.01 / 7 158 / 2 612 lots, C 7.27 / 1.85 / 11 910 / 5 433: equal to the page. Both read one set of tables: an error in the tables is in both.

Scope vs owner words: «перепроверь спеку» -> sections 1, 2, 6; «выглядит на удивление очень хорошо» -> 3, 4; «взлом системы за счет риска» -> 3; «просадка и риск ревард» -> first in every table; no more than asked.
Speed first: stored tables only, base 1 s a row of a year on the PC, jobs in parallel, the longest pass about a minute; no engine.
Drop basis: 9 conditions, 3 checked as detectors, 0 only label; 6 reject unchecked (table in section 1).
False positive: C's gain over version 4: October - December 10 % of it, the best month (June) 27 %, April - August 84 %, the ten best stick lots 4 %, the ten best coins 31 %. Not carried by lots; carried by the season.
False negative: every stick at most 250 $ is steadier, 6.88 / 1.85 / 11 103, for 807 $ less; the still sticks alone 6.61 / 1.95 / 8 961, for 2 949 $ less; B (registered) 7.83 / 1.86 / 12 622 earns 712 $ more.
Axes: «the extra $ are real» = true plus. «The fall is the same» = true plus at 4 ms, false plus on a slower road. «x 1.66» as the rate to plan with = false plus: x 1.2 in the last four months, x 1.40 in 2025. «C is the riskier one in a crash» = false minus: on 4 September it is the safer one (section 5).
Looks: 31 neighbours, 15 sizes of version 4, 6 stresses, 3 stored roads, 11 mixtures of roads, 9 costs, 120 random drops, 10 rows of one evening; all on seen days, nothing chosen.

## Best working variant

| | fall % | risk-reward | $ | lots | Feb - Aug $ | Sep - Dec $ |
|---|---|---|---|---|---|---|
| **C** | 7.27 | 1.85 | **11 910** | 5 433 | 9 393 | 2 517 |
| version 4 | 7.17 | 2.01 | 7 158 | 2 612 | 5 088 | 2 070 |
| C over it | +0.10 | -0.16 | x 1.66 | x 2.1 | **x 1.85** | **x 1.21** |

By 3-day blocks (redrawn): the year +4 752 $ [3 659 .. 5 925], September - December +440 $ [23 .. 834], September - November +147 $ [-172 .. 475].

## 1. The spec of the sticks, sentence by sentence

Already proven, not repeated: all 13 rows of «What differs» against the code, the example PIEVERSEUSDT (verifier, `tk1125-verifier-2026-12-30-spec-c.md`).

1. Coins: the list, both sides; off the list a long only, on a coin quiet within 10 % over 240 minutes.
2. The price runs 3 % from the price of 1 s ago: a stick; 60 s of silence for that coin and side.
3. It turns back 2 %: a limit 0.05 % short of the extreme. If the extreme is 5 % by then, the stick is version 4's.
4. The order is version 4's size, then at most 300 $; it lives 40 ms at the exchange.
5. Stop a quarter of the blow, limit 100 ms, then market; list coins a third off at 2.5 %; the rest on the colour.
6. Both streams together at most 500 $; a stick waits for version 4's lot on its coin and side, version 4 waits for the stick.

| number | origin | one step away (fall / risk-reward / $) | what it is |
|---|---|---|---|
| sticks from 3 % | **invented**; found on October - December (H-539) | 3.25: 7.67 / 1.86 / 11 135; 3.5: 7.24 / 1.89 / 10 656; 4: 7.43 / 1.92 / 9 338; under 3: **not counted**, no cell | an edge of the data, not a top: the $ still grow towards 3 |
| under 5 % | **invented** with version 4; he: «ключевая задача — это убрать фиксированные 5%» | sticks end at 4.5: 7.33 / 1.89 / 11 315 (Sep - Dec 2 679 for 2 517); at 4: 6.63 / 1.88 / 9 853 | the last half per cent earns in summer and costs in autumn |
| 300 $ | **invented**, insurance, chosen on February - July | 250: 6.88 / 11 103; 350: 7.66 / 12 706; 400: 8.69 / 13 312; 500: 10.35 / 14 099 | a slope in $, 300 - 350 is where the fall begins to climb |
| 40 ms | **invented** by the critic after the $, then checked | 20: 7.38 / 11 753; 30: 7.38 / 11 822; 60: 7.24 / 11 921 | flat |
| 60 s quiet | **invented**, against his «таймер мне совсем не нравится» | 120: 7.17 / 11 785; 300: 7.17 / 11 534; 900: 7.17 / 11 091; shorter: not counted | flat above; it holds nothing up |
| 500 $ of room | his deposit, the sharing ours | 400: 7.17 / 11 798; 600: 7.32 / 12 010; 1 000: **10.71** / 12 082 | a real holder of the fall (section 5) |
| who goes first | **invented**: same ms, version 4 first | the stick first: 7.27 / 11 918 | nothing |
| who waits for whom | **invented** | version 4 beside the stick: B 7.83 / 12 622, A 8.70 / 13 104 | the dearest of them: 534 lots of version 4 |
| 1 s, 2 %, 0.05 %, a quarter, 2.5 %, still 10 % | version 4's, carried over | for the sticks **not counted** here, but still 5 / 7.5 / 15 % (critic, 30.12: smooth) | - |
| signal older than 1 s | 12.1 | only younger: 7.27 / 11 858 | nothing |

**Drop basis**

| condition | whose | checked as a detector | takes away, a grid and year |
|---|---|---|---|
| 3 % | ours | no | not counted (no cell under 3 %) |
| 60 s quiet | ours | no | not counted under 60 s |
| 40 ms | ours | yes (30.12: later lots pay less) | 82 filled at 41 - 60 ms |
| 10 % in 240 minutes | ours | yes, on the sticks themselves | not counted here |
| step under 0.01 % | ours, for his list | no (on sticks) | not counted |
| off the list longs only | ours | no | not counted |
| 500 $ of room | his deposit, our sharing | yes | 326 filled orders, +502 $ |
| **version 4 waits for the stick** | ours | no | **534 filled version 4 orders, +1 984 $** |
| `LYNUSDT` | his | no | not counted |

## 2. Look-ahead and artefacts

| question | answer |
|---|---|
| anything known only after the send | no new one. The whole ms of the bounce (closed by the rule of 4.2, 73 - 121 $ on October - December) and the size cut by the second after the fill stand on the page; the room is honest here (sent orders hold) |
| the 5 % border | 0 of the stored sticks are outside 3 - 5 % at their own send |
| a fill too early | arrival = send + 4 ms on all 25 503 lots; the earliest fill is the ms **after** the arrival, never the same ms |
| both signals in one ms | 49.5 pairs a grid on one coin and side; the order of dealing moves the year by 8 $ |
| one blow traded twice | 129 times a grid: the stick is over, version 4 goes within 60 s. Stick -179 $, version 4 +450 $; both lose 40 times, -230 $ in all, worst pair -10.0 $ of 500. Allowed by the text, harmless |
| **a stick that grows to 5 %** | **1 181 of 3 371 sticks: 38 % won, -161 $. The other 2 190: 77 % won, +6 672 $.** Nobody knows which at the send (hindsight, a label): all the sticks' money is from blows that stopped growing |
| a coin's step | the day before's for both streams; the first listing days stand on the page for version 4 (+75 \| +14 $), not counted for C |
| exit sooner than we can hear | none: no stick leaves within 4 ms of its fill |

**One sentence of the spec is false as it stands:** «Version 4's orders go unchanged» (`spec.md:252`). Of version 4's 2 612 lots C takes 2 062: **550 a grid (21 %) do not happen, and version 4 earns 5 399 $ in place of 7 158.**

## 3. Where the +4 752 $ comes from

**The sticks bring +6 511 $ and take 1 759 $ away from version 4.** Mostly so: the stick is bought at 3 - 5 %, the price goes on, version 4's better order is turned away because the stick is out. 527 such pairs: the stick -593 $ (30 % won), the lot refused +1 860 $ (64 % won).

| part of the gain | $ |
|---|---|
| list longs \| list shorts \| still longs | +1 875 \| +1 193 \| +1 685 |
| months, C - version 4: Feb \| Mar \| Apr \| May \| Jun \| Jul | +85 \| +209 \| +792 \| +814 \| +1 260 \| +624 |
| Aug \| **Sep** \| Oct \| **Nov** \| Dec | +521 \| **-16** \| +150 \| **+16** \| +292 |
| ten best coins; coins up \| down | 31 %; 267 \| 101; MAGMAUSDT +282 is the first |

| sticks by | lots, $, $ per 100 $ of order |
|---|---|
| blow at the send 3 - 3.5 \| 3.5 - 4 \| 4 - 4.5 \| 4.5 - 5 % | 1 152, 1 597, 0.53 \| 981, 1 749, 0.67 \| 699, 1 944, 1.01 \| 539, 1 221, 0.84 |
| fill after the arrival 1 \| 2 \| 3 - 4 \| 5 - 10 \| 11 - 40 ms | 1 295, 1 463, 0.41 \| 509, 1 303, 0.96 \| 792, 1 906, 0.92 \| 571, 1 464, 0.98 \| 203, 375, about 0.75 |
| list \| still | 2 483, 4 287, 0.66 \| 888, 2 224, 0.87 |
| beside: version 4 alone, list \| still | 1 949, 4 684, 0.94 \| 664, 2 474, 1.34 |

**The ten best events of C** make 251 $, 2.1 % (version 4: 283 $, 4.0 %): MEMEUSDT 02.12 +34.2, NXPCUSDT 15.10 +26.3 (stick), SKYAIUSDT 20.04 +25.4, IOTXUSDT 09.12 +24.5 (stick), BOBUSDT 28.04 +24.1, FIGHTUSDT 30.11 +23.8, KAIAUSDT 09.10 +23.7, BSBUSDT 20.05 +23.5, GENIUSUSDT 22.05 +23.2, AIOUSDT 31.07 +22.6. Eight of the ten are version 4's own. Best coin: MAGMAUSDT 559 $ (4.7 %).

**Is it a larger bet in disguise? At 4 ms no.**

| | fall % | risk-reward | $ |
|---|---|---|---|
| **C** | 7.27 | 1.85 | 11 910 |
| version 4, orders x 1.05, at most 500 $ | 7.44 | 2.01 | 7 473 |
| x 1.25 | 8.79 | 2.02 | 8 607 |
| x 1.66 | 9.68 | 2.03 | 10 088 |
| x 2, nothing holds the order (room 1 000 $, stored prices) | 13.61 | 2.06 | 12 763 |
| no brake: C \| version 4 | 8.49 \| 10.12 | 1.84 \| 1.98 | 12 264 \| 7 664 |

- At C's fall a larger version 4 makes about 7 300 $; C's 11 910 $ would cost it a fall of about 12 % (between x 1.66 and x 2 with nothing holding the order). Without the brake C falls less than version 4 itself: the spreading is real.
- What did double: money turned over 1 437 000 against 682 000 $ (x 2.1), $ x hours held x 2.0. **Each 100 $ of order earns 0.83 against 1.05 $.** So C has less to spare per order.
- With a tenth of all coin-seconds lost at random (120 draws) the fall is 7.4 and 7.4 % at the middle, 8.8 against 8.1 at 19 of 20, C deeper in 57 of 100.

## 4. What flatters C more than version 4

| | C: fall / rr / $ | version 4 | C is x |
|---|---|---|---|
| as the page | 7.27 / 1.85 / 11 910 | 7.17 / 2.01 / 7 158 | 1.66 |
| first-ms fills missed | 7.21 / 1.85 / 8 930 | 7.61 / 1.97 / 4 986 | 1.79 |
| only the won ones of them missed | 11.45 / 2.07 / 6 252 | 9.09 / 2.10 / 3 407 | 1.83 |
| half of the fast won lots (4 ms and under) missed, 12 draws | **9.54** / 1.91 / 5 528 | 8.34 / 2.00 / 3 691 | 1.50 |
| 70 % of them missed | **13.03** / 1.99 / 3 007 | 9.02 / 1.99 / 2 253 | 1.33 |
| every stop at the market at once | **10.43** / 1.50 / 9 799 | 7.65 / 1.68 / 6 197 | 1.58 |
| 3 ms | 7.16 / 1.92 / 14 085 | 6.06 / 2.05 / 8 345 | 1.69 |
| **6 ms** | **13.52** / 1.78 / 8 301 | 8.34 / 1.89 / 5 228 | 1.59 |
| 7 ms (6 and 8 ms lots by chance, model) | **12.19** / 1.71 / 6 725 | 10.32 / 1.82 / 4 394 | 1.53 |
| 8 ms | **12.45** / 1.66 / 5 341 | 10.88 / 1.77 / 3 628 | 1.47 |
| 10 \| 20 \| 30 bps dearer a round trip | 10 322 \| 8 681 \| 6 855 $, fall 7.6 \| 8.9 \| 10.5 | 6 395 \| 5 591 \| 4 712 $, 7.6 \| 8.1 \| 8.5 | 1.61 \| 1.55 \| 1.46 |

- **The $ are robust, the fall is not.** Under every stress C still earns more over the year; under most of them its fall runs away from version 4's by 1 - 5 points. One lot makes most of the 6 ms row: ROBOUSDT, without the coin 9.82 against 8.34 %.
- **The late months live on the road.** September - 29 December, C over version 4: 3 ms x 1.33, 4 ms x 1.20 (+392 $), **6 ms x 0.92 (-101 $ [-431 .. 215])**, 8 ms x 1.00. September, October and November are each under version 4 at 6 ms.
- **The first ms is not C's gift:** 22 % of the sticks' $ against 31 % of version 4's. The first 4 ms are: 72 against 63 %. In September - December the first ms carries 40 % of the sticks' $ and 51 % of version 4's.
- **Fees and small wins are not it either.** Lots that grossed under 1 R above zero make 9 % of the sticks' $ (version 4 12 %); 0.014 + 0.035 % take 6.3 % of the sticks' gross (4.5 %). At 0.02 / 0.05 % C makes 11 579 $, x 1.66.
- **Thin books:** a thin book or the prints after the fill cut the order in 40 % of the list sticks, 36 % of their $ (version 4's list lots 22 and 11 %); still sticks 6 %. An order over a tenth of the $ printed in 100 ms: still sticks 34 - 36 % of lots, list sticks 14 - 17, version 4 14 - 16 (critic 30.12; the tables of the sticks hold no such column).

## 5. The weak spots he would see himself

| | C | version 4 |
|---|---|---|
| September: fall / rr / $ | 6.74 / 1.61 / 500 | 5.57 / 1.80 / 516 |
| September longs \| shorts, $ | 254 \| 245 | 303 \| 213 |
| November, $ | 426 | 410 |
| November, longs | 180 | 211 |
| 2025 (29 June - 11 December) | 10.23 / 1.77 / 2 951 | 9.10 / 1.84 / 2 107 |
| longest losing run, lots | 11 | 10 |
| worst lot taken | -31.2 $ (PIEVERSEUSDT, 20.04) | -20.6 $ (FIOUSDT, 09.04) |
| sticks or lots that lost over 5 % of the order | 9 of 3 371 | 11 of 2 612 |
| weeks \| 30 days under version 4 | 13 \| 7 % of the windows, worst -69 \| -104 $ | - |
| a losing month | none | none |

- In September the sticks made 220 $ and cost version 4 236. November: 233 and 217. There the stick is a swap, not an addition.
- **The largest lot of the year is in neither table.** 4 September 12:30:11 UTC, the US jobs hour: ROBOUSDT long, -15.1 % of a 380 $ order = -57.5 $ for version 4, -12.1 % of 300 $ = -36.2 $ for C's stick. Both were refused on all four grids because CFGUSDT held 366 of the 500 $. Known for version 4 since 27.12; C's section and its year table do not say it.

| had the room been free in those 11 s | fall % | rr | $ | worst lot |
|---|---|---|---|---|
| **C** | **9.34** | 1.84 | 11 819 | -36.2 |
| version 4 | **13.21** | 2.01 | 7 045 | -57.5 |
| C, every stick at most 250 $ | 8.07 | 1.84 | 11 037 | -30.2 |

**So C is the safer one in that second:** its stick comes 13 ms earlier, with 300 $, and keeps version 4's 380 $ out. **Plan with 9 - 10 % for C (2025: 10.23), not with 7.27; and with 13 for version 4, not with 7.17.**

## 6. On the two axes, and before the bot

**Holds (true plus):** the $ of the year and that they are not size; no look-ahead; the numbers 300 $, 40 ms, 60 s, same-ms order are flat or a slope, none is a needle; not carried by lots, coins or the first ms; the positive sign in 2025 (x 1.40).
**Does not hold as written (false plus):** «the same fall» off 4 ms; x 1.66 as a rate.

| # | file:line -> change | 
|---|---|
| F1 | `spec.md:252` «Version 4's orders go unchanged» -> "Version 4's rules are unchanged; 550 of its 2 612 lots a grid are not taken beside the sticks (5 399 $ for 7 158)" |
| F2 | `spec.md:242` -> the year row to 31.12 (7.27 / 1.85 / 11 910 against 7.17 / 2.01 / 7 158) with the split February - August x 1.85, September - December x 1.21 |
| F3 | `spec.md:242` -> one line: «the fall equals version 4's at 3 - 4 ms only; 6 ms 13.5 against 8.3 %, every stop at the market 10.4 against 7.7» (at 3 ms 7.2 against 6.1) |
| F4 | `spec.md:282`, the list «Known only afterwards, C» -> a row: ROBOUSDT 4 September refused for room; taken: C 9.34, version 4 13.21 % |
| F5 | `spec.md:310`, the table of origins has no row of C -> six rows: 3 %, 300 $, 40 ms, 60 s of the sticks, 500 $ shared, who waits for whom (section 1 above); beside 3 %, 60 s, the coin's step and «longs only off the list» the words «not checked as a detector» |
| F6 | `spec.md:266`, version 4 waits for the stick: ours, unchecked, drops 534 filled orders worth +1 984 $ -> keep C frozen, print B (registered) beside it in every table of C, as `dec31.md`'s chain already counts it |
| F7 | before any order of C: **a blind rebuild of C from its section alone**, five seen days, as version 4 had (68 of 68 lots). C's text was only compared with its code; the robot of today has the sticks' signal and no order: no ceiling, 40 ms cancel, shared room or refusal (`bot/src/main_loop.rs:739-747`) |

**The one cheapest check on the trial day.** The bot already writes every stick it sees, unsent (`note Stick`, with its own ns stamp and the ms of the turn): about 47 a day. **For each: bot's stamp - the ms of the turn + the order's own way as measured that day = the ms it would have arrived.** One number: the share that arrives 5 ms and later. No order, no new code; all 47 count, filled or not (one day: +- 14 points at 50 %). The bot's clock offset of that day has to be taken off first. It notes sticks of every coin; the ones C would not trade count for the time as well, but apart.

| share late (6 ms in place of 4; model, 8 draws) | C over version 4, Sep - Dec | fall of the year, C \| version 4 |
|---|---|---|
| 1 in 4 | x 1.16 | 7.9 \| 7.6 |
| 1 in 2 | x 1.07 | 9.1 \| 7.7 |
| 3 in 4 | x 0.99 | 11.4 \| 8.4 |

Under 1 in 4: the table of C stands. Over 1 in 2: C's fall is no longer version 4's and the last months' gain is gone. The feed at a blow (3.3 ms at the middle, 7.2 at 9 of 10, `feed-lateness.md`) with 0.6 ms for the order points near 1 in 5 (my reading, not counted). A quiet day does not answer it: count the sticks of busy seconds apart. It says nothing of whether a fast fill is real: that is the live count of version 4's own orders.

## Development

- **What works and why:** short sticks are other minutes and other coins (65 % of them have no version 4 lot on the coin within an hour), so the fall without the brake shrinks. The late months say how much: about a fifth on top, not two thirds.
- **First next:** B (version 4 beside the stick, the pair at its own risk) is the repair of the 1 759 $ the sticks take; it is registered and too few on 2025. Read it on every new day beside C.
- **The stick that grows:** a third of the sticks lose 161 $ together and cost version 4's order. Not a filter (nobody knows at the send), but a move after the fill: what if the stick is let go at the moment the blow passes 5 %, and version 4's order goes by its own rule? A count on stored lots and prints, not run.
- **The upper border:** sticks up to 4.5 % and nothing between 4.5 and 5: 7.33 / 1.89 / 11 315, September - December 2 679 against 2 517. Seen after the $, a hypothesis for new days.
- **The ceiling as the dial of fear:** 250 $ holds the jobs second at 8.07 % for 807 $ a year. If he wants the fall first, this is the cheapest step.
- **Outsider kept alive:** the still sticks alone, 6.61 / 1.95 / 8 961: the smallest fall and the best risk-reward of all rows here, x 1.25 of version 4 with 752 more lots, not 2 821.
- **Under 3 %:** the $ still grow towards the border; a cell at 2.5 % would say whether 3 is an edge or a habit. Needs an engine pass.

## Not checked

The engine's passes and the tables behind both replays; the sticks' tape (prints in 100 ms) after 18 December; bad cases on 6 - 8 ms for the year; 60 s and shorter; the still border on the year; any lot of 2025 (its page's figures are quoted); the 7 ms cell (a mixture stands in).
