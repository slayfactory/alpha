# TK-1125 critic: H-619, the forward of the levers

Read: `kb/task/TK-1125/forward.md` @ 98580e6b0, its tables, `looks/src/assembly/{forward,read,rows}.rs`; CI of that SHA: GC and Quality green. Own count: `kb/task/TK-1125/forward-critic/` (`reader.patch` dumps every stored lot with each stop's sale and each early take beside it; `fw.py` deals the deposit and takes the fall by its own code; `a1` - `a8` are the tables, outputs beside them). Seen days only: 2 February - 31 July, 1 October - 18 December 2026. No engine run. Every cell is **$ / largest fall / risk-reward**, one 500 $ deposit, fees 0.014 / 0.035 %.

**Verdict: FIX (11 texts). The number stands to the cent: 3 618.3 / 65.9 / 1.50. No dollar is an artefact. Three readings change:**
1. **Four fifths of the gain is one lever, the still coin** (+1 223 of +1 501 $), and that lever was found on 27 December with both ranges open.
2. **The choice inside the autumn hangs on one second** (13 October, 15:20:17). Without it the same rule picks another stop and another take, and seven other cuts of the autumn still make 3 462 - 4 467 $ on February - July. The $ are firm, the cell and the fall are not.
3. **The limit at the stop is not a brake on February - July:** it brings +175 $ and raises the set's fall from 51 to 66.

**Best to build on: version 4 with its limit at the stop 0.25 % better.**

| | February - July | October - December |
|---|---|---|
| live | 2 118 / 69 / 1.52 | 911 / 71 / 1.50 |
| the autumn's choice | 3 618 / 66 / 1.50 | 1 500 / 50 / 1.66, fitted |
| version 4 | 4 404 / 51 / 1.78 | 1 377 / 48 / 1.87 |
| **version 4, limit 0.25 % better** | **4 494 / 49 / 1.79** | **1 405 / 47 / 1.83** |
| version 4, short sold whole at 1.5 R | 4 425 / 46 / 1.59 | 1 444 / 41 / 1.67 |

Over version 4 the second-last row is +91 [30, 154] and +27 [-17, 77]. **Caveat:** picked among about 70 sets I looked at after the page, on seen days: a candidate, not a result.

Scope vs owner words: «подогнать на октябрь декабрь и форвард сделать на февраль июль» - done as he said, by code, with the mirror; «просадка и риск ревард» - first in every table; «ищем взлом» - the page does not say which lever carries the money (text 1).
Speed first: stored lots only, no engine run, no lock; two walks of the stopped lots 341 and 682 s beside each other, one build 765 s on Sofia, one dump 639 s, every table one to two minutes, the ranges side by side.
Drop basis: 6 conditions, 1 checked as a detector (the still line: R falls as the coin gets less still, section 1), 0 only label, 5 reject (the list by the price step: 8 161 of 12 773 and 3 822 of 5 662 grid-lots stand outside it; 1 February with the four broken lots: 174; the 500 $ deposit: 30.5 and 29.5 lots a grid worth -8 and +105 $; the order life, in version 4 alone; lots of size 0). The page has no such section (text 9).
False positive: on February - July the ten best lots hold 2.6 % of the set's $, the ten best sticks 6.3 %, the best month (April) 25 %, the last quarter 24 %; the gain over live is up in 9 months of 9, its best month (June) 26 %. On October - December the ten best sticks hold 19 %, October 54 %. The fall is the weak number: 42 .. 62 .. 76 $ when the 3-day blocks are redrawn (live 54 .. 68 .. 109, version 4 37 .. 44 .. 53).
False negative: the page puts version 4 beside the choice and does not say that it beats it: +785 $ [404, 1 191] on February - July, less fall, risk / reward 1.78 against 1.50; on October - December, where the choice was fitted, they are level (-122 [-381, 134]). The near limit, «past the stop», adds +1 079 $ [813, 1 362] to the chosen set on February - July and takes its fall from 66 to 60.

## 1. Which levers survive both directions

$ each lever adds when it is put in last, inside the autumn's set (the near limit: added to it):

| lever | February - July | October - December | the fall of the set with / without it | unseen days (August - September, version 4, read once on 27.12) |
|---|---|---|---|---|
| **still coin, long** | +1 227 [887, 1 581] | +314 [116, 543] | 66 / 56 · 50 / 49 | +494 $ |
| **near limit 0.05 %** | +1 079 [813, 1 362] | +71 [-10, 155] | 60 / 66 · 55 / 50 | +142 [36, 259] |
| **limit at the stop** (1 %) | +175 [21, 333] | +203 [104, 307] | 66 / 51 · 50 / 64 | about +120 $ at the stop's own price (that record gives «+170, +120, +76» for the three ranges; my count of the two seen ones: 170 and 79) |
| **short sold early** (whole, 1.5 R) | +29 [-256, 305] | +105 [-114, 305] | 66 / 74 · 50 / 66 | not read at 1.5 R |
| long sold early (5 places tried) | +26 .. +264 | -173 .. -1 | 57 - 66 / 66 · no change | not read apart |

So: **two levers make money (still coin, near limit), one repairs the exit (the limit), one is a brake (the short's take).**

**Still coin.**
- Mechanism, measured: outside the list a long pays more the stiller the coin was, a short does not. R of the longs by the 8 h range, under 5 / 5 - 10 / 10 - 15 %: +0.71 / +0.84 / +0.23 and +0.88 / +0.65 / +0.16. Shorts there: +0.27 / +0.12 / +0.27 and -0.85 / -0.55 / -0.24. So the lever is one-sided.
- Reading (a guess): nobody was positioned in a coin that stood; one second of selling is not followed, and the price comes back.
- The money sits under 10 %. The autumn's 15 % border buys the 10 - 15 % band, which pays a quarter to a third of that on both ranges.

**Near limit.**
- Mechanism, measured: 131 lots a grid on February - July and 18 on October - December turn inside the last 0.05 % and never reach live's order. They pay +1.9 R and +1.4 R, +1 097 and +98 $ before the deposit; on the lots both orders catch the worse price costs 217 and 54 $.
- They pay by construction: a stick that turned before the tip never went against us. The question is only how many there are.
- Open: whether live's order at the tip fills on a touch. On the older lots, with every touch filled for both, the gain is +340 and +49 $ (`assembly.md`). Only live orders can say it.

**Limit at the stop.**
- Mechanism, measured: the engine's sale 4 ms after the crossing is already 0.6 % better than the stop on average: the stop is touched by a spike. In the next 100 ms the price is back at the stop in 93 of 100 lots and 1 % above in 53 - 58.
- **Waiting alone loses:** all stopped lots of the list sold at the market 108 ms late make -385 and -41 $. The limit pays because it sells into the upper side of that tremble; 22 - 24 % of the 1 % limits fill whole.
- All nine limits, from 1 % worse to 1 % better, add $ inside the set on both ranges (+68 .. +220 and +31 .. +203). The nearer ones are steadier on February - July: 0.25 % better +220 $ [87, 358].
- Tail: a cascade punishes the wait. TACUSDT, 7 July 15:09 - 15:12, makes the set's largest fall on all four grids, 62 - 69 $; sold at the market the same minutes cost 47 - 53. With 0.25 % better 59 - 66.

**Resting stop, the next print (the mirror's).** +303 $ [118, 498] and +156 [6, 319] inside the set: more than any limit on February - July, less than the 1 % one on October - December. But its worst lot is -51.8 $ against -27.6, and it asks the exchange to trigger within a millisecond; `held-stop.md`: that speed «was not measured and is not promised». Leave it out until measured.

**Short sold early.**
- Mechanism, measured: half of the listed shorts get their take filled, the middle one 0.2 - 0.3 s after the fill. It is right in 45 - 48 % of them: +918 against -821 $ and +509 against -407. About even in $; what goes is the big give-back: the short side's fall 54 to 29 and 87 to 47 $.
- 43 of the 46 variants beat live's score on both ranges, 34 of 46 its $. The price is risk / reward: 1.79 to 1.41 and 1.84 to 1.46.
- For longs it is not a lever of both ranges: 0 of 46 beat live's score on October - December, 46 of 46 on February - July. A long that got to 1.5 R early was worth keeping in the autumn (-195 $) and about even in the spring (+88).

**The two older levers of version 4.** The size by the book is a brake: it costs 286 $ [139, 448] on February - July, adds 63 [8, 146] on October - December and takes the fall from 60 to 51 and from 88 to 48. The order life adds nothing in $ (-62 [-218, 90] and -84 [-201, 24]); its fall 49 to 51 and 58 to 48.

## 2. Is any dollar an artefact

| check | result |
|---|---|
| my own dealing against the page | live 2 117.6 / 69.4 / 1.52 and 910.7 / 71.0 / 1.50; chosen, no stop, mirror, version 4: equal to the last printed digit on both ranges |
| the choice sees only the fit range | yes: `path` reads one window. One exception, harmless here: Ke on October - December knows the coins coarsened in February - July (9 coins), and Ke is past the stop |
| scale constants | the size borders come from October - December (`behind.md`), so the mirror could see them; neither chosen set uses the size |
| lots over the border of a range | none: fills and exits on 2 February - 31 July and 1 October - 18 December |
| order of the deposit | fills in time order in every grid; at most 496 of 500 $ held at once |
| the fall of one account | each grid is one account in exit order. Chosen: 62, 69, 62, 69 $. Live: 56, 71, 75, 76: its 69 is a mean, the four added up read 56 |
| the repaired post-only lots | yes: `new4` of H-621, and `versions.tsv` returns to the cent |
| the walk of the later sales | made again: 6 168 and 12 862 stopped lots, s4 and s108 equal to the stored walk in every one |
| the mended join of the stick's move | right now: the order file's time is the bounce plus the 4 ms of flight = the lot's arrival; 0 of 12 947, 14 031, 5 662 and 5 910 lots miss it. It does not touch the chosen set |

**Where the choice hangs.** The score lays every set at live's fall on October - December, 71 $. 59 of the 71 are three shorts stopped in one second, 13 October 15:20:17 (`我踏马来了USDT` -32.6, KOMAUSDT -16.8, BTWUSDT -9.4). The 1 % limit saves 14.5 $ on KOMAUSDT and so leads the path. The page's own rule on other cuts of the same autumn, read on February - July:

| the autumn without | chosen | February - July |
|---|---|---|
| nothing | limit 1 % better, short 1.5 R whole, still 8 h < 15 % | 3 618 / 66 / 1.50 |
| 13 October | next print, still 8 h < 15 %, short 3 % whole | 3 734 / 76 / 1.44 |
| its worst coin | next print, still 1 h < 5 %, short 2 % two thirds, size | 3 519 / 59 / 1.38 |
| 23 - 25 October | size, still 1 h < 5 %, limit 0.5 % better | 3 462 / 65 / 1.68 |
| October | limit at the stop 20 ms, still 1 h < 5 %, short 3 % whole | 3 529 / 74 / 1.51 |
| November | the page's three, size, long at the saw's edge | 3 510 / 45 / 1.50 |
| December | size, still 1 h < 20 %, next print | 4 467 / 87 / 1.50 |
| nothing, scored by $ alone | still 4 h < 10 %, next print | 3 795 / 72 / 1.52 |

**A still coin and another sale at the stop are chosen in 8 of 8, the short's take in 5 of 8.** Every choice beats live by +1 345 $ and more, every band off zero. This is the strongest sentence the page can carry, and it is not there.

## 3. The recount

Autumn's set, February - July, from the stored lots: **3 618.3 / 65.9 / 1.50**, 1 540.5 lots a grid, won 59.3 %. **Long 2 250.1 / 51.3 / 1.58, short 1 368.2 / 29.2 / 1.41.** Over live +1 501 [1 051, 1 973]: long +1 261 [897, 1 646], short +240 [-35, 517]. On the still line outside the list: 392 lots, 1 226.8 / 41.7 / 1.48.

## 4. The still coin's share, the plateau, the stopping rule

- **Alone: +1 223 $ [888, 1 573] of the 1 501, 81 %.** Put in last: 1 227. The rest is 175 (limit), 29 (short) and 70 of overlap.
- **It is a plateau in $.** All 20 lines beat live alone on both ranges: +116 .. +2 040 (middle one +1 306) and +29 .. +293. Inside the chosen set all 20 beat «no line». The autumn's 8 h < 15 % is 12th of 20 on February - July: the choice of the line gave nothing over a blind draw, the family gives it.
- The edges of the plateau: 24 h < 5 % has too few lots (35 a grid); 1 h under 15 and 20 % bring the most $ and the largest falls (104 and 99 $).
- **The stopping rule was fixed before the numbers.** Commit bb429ba6a, 27.12 15:59, holds «stops at the first step whose best gain's lower edge is at or below 0» and «the path without the stop … is printed too»; the first numbers on these lots are of 28.12 01:33. The stop fell by a hair, the edge is -1.3 $ (-4 with my draws). So 4 810 / 59 / 1.57 is an honest second reading of the same rule, not a set found after.

## 5. What the caveat is worth, and clean days

**Worth, by lever.** The choice among the 127 is worth little: 8 cuts give 3 462 - 4 467 $. What was seen is the list itself. February - July was opened on 27.12 at 01:05:

| lever | first written | on which days |
|---|---|---|
| limit short of the extreme | 23.12 (0.1 - 1 %) | October - December; the 0.05 % on 27.12, after both |
| order life · size by the book | 23.12 · 24.12 | October - December: a true forward, and neither adds $ on February - July |
| resting stop · part at 2.5 % | 26.12 | October - December |
| limit at the stop | 27.12 06:47 | both open |
| **still coin** | **27.12, the critic, `long-line.md`** | **both open** |
| places in R, by the stick, better / worse limits | 27.12 15:59, this page | both open |

So 81 % of the gain rests on a lever without a forward **on these two ranges**. It has one elsewhere: August - September, read once on 27.12 for version 4, unseen then: still coins +494 $, near limit +142, limit at the stop +120, version 4 1 340 / 35 / 1.72 against live's 603 / 106 / 1.47. The page only says these days are closed.

**Clean days without buying or recording:**
1. **28 June - 11 December 2025, 167 days: the best.** The prints lie on srv (`/data/tk901/tick-store`, 561 contracts, first and last day checked by name), no file of TK-1125 names them. The vendor's books begin on 28.06.2025 and come on the key we hold; like February - July they need `book warm`. One frozen reading would see a difference from live of about 445 $ and more (model, the spread of February - July); the set's own pace is about 1 390 $. Wall about 46 minutes for engine, books and walk (model, by days from the August - September plan), the lists apart. Other work (П-42 breakouts) has used these months; this strategy has not. It needs his word: «пока не надо делать форвард на другие месяцы» (`В-358`).
2. 12 December 2025 - 31 January 2026, 51 days: ticks held, a closed reserve, and early passes of this task read those months for other wick ideas. Weaker and shorter.
3. From 26 December 2026: clean for everything, but it is three days old. No sooner than two or three months.
4. August - September: a second frozen set could be read there, but no longer as unseen days.

Not checked: from which day of 2025 the minute bars of the still line begin (without them the reader takes the ticks); how many of the vendor's book hours of 2025 are missing; funding.

## FIX: exact texts for `kb/task/TK-1125/forward.md`

1. **After «It beats live by 1 501 $ (…)», add:** "Four fifths of it is the still coin: alone over live +1 223 $ [888, 1 573], put in last +1 227 [887, 1 581]. The limit at the stop adds 175 [21, 333], the early sale of the short 29 [-256, 305]; that one is a brake: the short side's fall 54 -> 29 $."
2. **«Thesis: holds for the choice.» ->** "**Thesis: holds for the $, not for the fall.** Sizes as they are the gain over live is 7.5 $ a day on October - December and 8.3 on February - July, up in 9 months of 9. The fall is 66 $ against live's 69, risk / reward 1.50 against 1.52. At live's fall the gain is 15.0 and 9.3 $ a day, but that score hangs on one second (below)."
3. **New section after it, «Where the choice hangs»:** "59 of live's 71 $ of fall on October - December are three shorts stopped at 13 October 15:20:17. Without that day the same rule takes the next print at the stop, still 8 h under 15 % and the short whole at 3 %. Seven other cuts of the autumn choose sets that make 3 462 - 4 467 $ on February - July, fall 45 - 87 $, risk / reward 1.38 - 1.68: a still coin and another sale at the stop in all eight, the short's early sale in five. The families hold, the exact cell does not."
4. **«One caveat.» ->** "**One caveat.** Only the choice is a forward. The still coin, 81 % of the gain, was found on 27.12 with both ranges open; so were the limit at the stop and the places in R. Their clean reading is August - September, read once on 27.12 for version 4 (`docs/research/reviews/tk1125-critic-2026-12-27-aug-sep-reading.md`): still coins +494 $, near limit +142, limit at the stop +120."
5. **Table «Which levers», row «limit at the stop» ->** "yes, 1 % better than the stop. On February - July it brings +175 $ [21, 333] and raises the set's fall from 51 to 66 $ (TACUSDT, 7 July 15:09 - 15:12); 0.25 % better brings +220 [87, 358]."
6. **After the sets' table, add:** "Version 4 beats the autumn's choice on February - July by 785 $ [404, 1 191] with less fall and a better risk / reward; on October - December they are level."
7. **«its resting stop and 1 h still line are the summer's own» ->** "its fall on October - December is 13 October: without that day 1 571 / 57 / 1.45. The resting stop is not the summer's own: without that day the autumn takes it too. It needs a trigger within a millisecond, which was not measured (`held-stop.md`); its worst lot in the autumn's set is -51.8 $ against -27.6."
8. **«August - September (closed for any choice, not opened)» ->** "August - September (closed for any choice; not opened by this page, read once on 27.12 for version 4)".
9. **New section «Drop basis»:** "Outside the list by the price step: 8 161 of 12 773 and 3 822 of 5 662 grid-lots (ours: the 0.01 % rule), of them taken back by the still line 392 and 115.5 a grid. 1 February and four broken lots: 174. Refused by the 500 $ deposit: 30.5 and 29.5 a grid, -8 and +105 $. The order life: version 4 and the calm sets alone."
10. **The table «Born when», promised by the rule and missing:** section 5 of the record above, six rows.
11. **Table «Which levers», row «near limit 0.05 %», add:** "On February - July it adds +1 079 $ [813, 1 362] to the chosen set. Its gain is the sticks that turn inside the last 0.05 %: 131 lots a grid there, 18 on October - December. If live's order fills on a touch, about a third of it stays (`assembly.md`)."

## Development

- **What works and why:** one stick, two places where others do not stand. A still coin has no one to follow the push; the last 0.05 % has the sticks that never reach the tip. Both add lots, not size.
- **First next step:** freeze four sets now (live, version 4, version 4 with the limit 0.25 % better, the autumn's set) with their marks, and read 28 June - 11 December 2025 once, on his word. It is the only clean answer for the still coin, the limit and the takes together.
- **The still border at 10 %:** the 10 - 15 % band pays a quarter to a third of what is under it on both ranges (by the 8 h range). Read size by stillness (whole under 10 %, half to 15 %) in place of a hard border.
- **The limit with a way out:** when the price at our arrival is already far below the stop, sell at once. TACUSDT here and ROBOUSDT on 4 September are the same case; the distance is to be set on seen days.
- **Three shorts in one second:** 13 October is one market event taken three times. A cap on the $ standing on one side in one second is a brake that costs no lever; not counted.
- **Outsiders kept alive:** the resting stop (+303 and +156 $) if the exchange's trigger is measured with an order of the least size; shorts on still coins outside the list paid on February - July (+0.27 R under 5 %) and lost on October - December (-0.85): not a rule, a question of regime; the long's whole sale at 3 R, +264 and -41 $.
- **A score that does not hang on one second:** the fall of redrawn blocks (the middle of 1 000 draws) in place of the single largest one, for any next choice by code.
