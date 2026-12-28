# TK-1125 critic: H-623, a smaller bounce sent earlier, and what a millisecond is worth

> **Note added 2026-12-28 after the verifier; the record's text below is unchanged.** The long pair's risk / reward in «The best working variant first» (1.89 / 1.95 / 1.64 / 1.75) comes from mixing whole and half lots. Per order it is 1.70 / 1.81 / 1.51 / 1.70, below the 2 % order (1.76 / 1.92 / 1.53 / 1.81) in all four rows: the pair wins in the fall and in $ at an equal bad case, not in risk / reward.

Reviewed: `t3/tk1125-earlier-send` @ 19e76e76f (page and tables as at 424bc510b), `kb/task/TK-1125/earlier-send.md`. Verdict: **FIX, 7 texts**. The count stands; the page's "no" is right for its thesis and too wide for longs.

Owner: «поэкспериментируй с вот этими 2 процентами. попробуй поменять размер от 1 с небольшим шагом» · «сделать так, чтобы палки брались либо целиком, либо не брались, ну то есть, либо не входили с лимитками там, где палка ещё летит» · «Целиком слишком амбициозно, но хотяб верхнюю/нижнюю треть четверть» · «можно подумать над снижением до 2 мс если это чето даст» · «мы ищем взлом а не опровержение предыдущей версии» · «меня интересует всегда просадка и риск ревард».

Every number: version 4 with a third taken, one 500 $ deposit, a grid (sum of four / 4), written $ / largest fall, % of 500 $ / risk-reward; February - July | October - 18 December 2026 (seen days). **Bad case** = the largest fall that one in twenty of 4 000 redraws of whole 3-day blocks exceeds. Measured on stored lots unless marked "model". No other day was opened.

Scope vs owner words: «меня интересует всегда просадка и риск ревард» -> every bounce is read at an equal fall and an equal bad case (§1); «либо не входили … где палка ещё летит» and «верхнюю/нижнюю треть четверть» -> §3; «снижением до 2 мс» -> §4; «ищем взлом» -> Development.
Speed first: no engine run; lots dumped by the page's own reader on three threads, each reading over them under 2 min (base: 1 591 s for one range's walk).
Scripts and lot dumps: srv `/tmp/tk1125-crit4` (tmpfs, a reboot loses them).
Drop basis: 15 conditions (signs known at the send), 15 checked as detectors, 0 only label.

## The best working variant first

**On longs, two half orders: half on a 1 % bounce, half on 2 %.** Longs on their own deposit, better than 2 % alone at both delays on both ranges:

| longs only | 2 % whole | half 1 % + half 2 % | redrawn fall lower in | $ at the same bad case |
|---|---|---|---|---|
| Feb - Jul, 4 ms | 2 915 / 9.9 / 1.76, bad case 11.2 | **3 107 / 8.0 / 1.89, bad case 9.2** | 73 % | +863 [618; 1 118] |
| Oct - Dec, 4 ms | 815 / 9.2 / 1.92, bad case 11.6 | **802 / 7.2 / 1.95, bad case 9.7** | 91 % | +149 [66; 234] |
| Feb - Jul, 8 ms | 1 625 / 13.1 / 1.53, bad case 18.0 | **1 775 / 11.9 / 1.64, bad case 15.5** | 77 % | +435 [242; 620] |
| Oct - Dec, 8 ms | 543 / 10.1 / 1.81, bad case 14.3 | **554 / 6.5 / 1.75, bad case 11.5** | 80 % | +149 [55; 244] |

The gain is in the fall, not in the $ (at equal sizes +192, -12, +150, +11 $). The bands take the two bad cases as known, so they are too narrow. Risk-reward of a book with mixed sizes is not comparable to the letter. It is not mere halving: 2 % halved on the same sticks gives $ per bad case x1.09, 0.82, 1.13, 0.82 against x1.30, 1.18, 1.27, 1.27.

**The caveat that changes the decision:** in one deposit with the shorts at 2 % little is left, $ per bad case x1.07, 0.98, 1.11, 1.00 (rows in the table's order). Found after the look (about 40 looks: weights, bounces, sides), counted from two stored books, not run by the engine.

| question | answer | cell |
|---|---|---|
| 1. Is "no smaller bounce beats 2 %" a false negative | Not for both sides or shorts. For longs alone it is open | true minus; longs false minus |
| 2. Won back or a new trade | About 5 % of the $ the flight loses come back. The gain is fills at an earlier extreme | true minus for the thesis |
| 3. Where in the stick | About half the fills are in the last quarter; 1 % enters 1 - 3 points earlier, 0.5 % 3 - 5; no sign tells flying from finished | true minus |
| 4. The delay curve | Real, 83 - 98 % the entry; 2 ms is out of reach of the feed as measured | true plus, not reachable yet |
| 5. The counter | 0 - 30 $ a row, against us | holds |

## 1. Equal risk, by side

Gate: my dumps dealt again equal the page's `rows.tsv` in all 84 rows (14 cells, both ranges, both / long / short).

$ at the bad case of 2 %, less 2 % [95 %]:

| | bounce | 4 ms, Feb - Jul | 4 ms, Oct - Dec | 8 ms, Feb - Jul | 8 ms, Oct - Dec |
|---|---|---|---|---|---|
| both | 0.5 | -359 [-812; 103] | -381 [-711; -96] | +156 [-330; 664] | -318 [-602; -81] |
| both | 1 | -515 [-856; -171] | -186 [-437; 29] | +183 [-183; 574] | -163 [-394; 42] |
| both | 1.5 | -306 [-540; -59] | +113 [-19; 238] | -108 [-362; 149] | -33 [-142; 70] |
| long | 0.5 | +11 [-372; 421] | +64 [-128; 253] | +152 [-196; 508] | -55 [-233; 106] |
| long | 1 | -191 [-486; 100] | +208 [20; 392] | +200 [-103; 486] | +77 [-104; 244] |
| **long** | **1.5** | **+195 [-43; 448]** | **+131 [-8; 268]** | **+98 [-123; 310]** | **+16 [-88; 119]** |
| short | 0.5 | -603 [-878; -334] | -277 [-477; -108] | -486 [-750; -231] | -114 [-279; 30] |
| short | 1 | -521 [-760; -295] | -199 [-369; -47] | -380 [-609; -161] | -82 [-226; 55] |
| short | 1.5 | -317 [-471; -168] | +96 [-19; 198] | -409 [-573; -258] | -25 [-128; 72] |

- **The page's +511 and +430 $ (0.75 and 1 %, 4 ms, February - July) are paid by risk.** At 1 % the largest fall is 10.0 against 10.3 %, but the bad case 13.5 against 11.1 % and the redrawn fall larger in 83 of 100.
- **Shorts are what breaks it.** At 1 % the short fall goes 9.8 -> 17.3 and 8.4 -> 11.1 % at 4 ms.
- **Longs at 1.5 %** are above 2 % four times of four, every band holds zero. In one deposit with shorts at 2 % the sign goes: -292, +205, -28, -1 $.
- **A bounce of its own for each side does not carry.** Of 25 pairs, chosen on one range by $ over bad case and read on the other: 4 ms, long 0.5 / short 2 -> -18 $ and rank 12 of 25; long 1.5 / short 2 -> +134 $ [-109; 386] and rank 8. 8 ms: long 1 / short 0.75 -> -75 $ and rank 20; long 1.5 / short 2 -> +68 $ and rank 17.
- **What the reading rule could see: almost nothing.** Over redraws of the same days part (a) holds on both ranges in 1 - 2 of 100 for 0.5 - 1 %, 8 of 100 for 1.5 %. One range's largest fall at 8 ms runs from 11.5 to 20.3 % over redraws of the same 2 % book, so "does not raise the fall" is near a coin. The "no" rests on the equal-risk table, not on the rule.

## 2. Won back against another trade

Orders the 2 % send loses to the flight, and what a smaller bounce brings back:

| | lost: lots, $ | 1 % brings back: lots, $ at the fast 2 % -> $ here | 1.5 % |
|---|---|---|---|
| 4 -> 8 ms, Feb - Jul | 179, 1 377 | 16, 99 -> 72 | 10, 46 -> 38 |
| 4 -> 8 ms, Oct - Dec | 59, 513 | 5, 48 -> 32 | 3, 30 -> 15 |
| 2 -> 4 ms, Feb - Jul | 91, 711 | 11, 49 -> 32 | 7, 22 -> 12 |
| 2 -> 4 ms, Oct - Dec | 57, 464 | 5, 24 -> -8 | 3, 19 -> 11 |

**Why.** The bounce is one print, not a walk. Of the sticks with the same extreme 69 - 78 % are sent in the very same ms at 0.5 - 1.5 % as at 2 %: the first print 1 % off the extreme is already 2.05 - 2.16 % off at the median. Only 4 - 5 % win 1 - 4 ms.

The page's "won back" at 1 %, 8 ms, split (February - July 536 lots, +1 098 $ | October - December 145 lots, +295 $):

| class | Feb - Jul | Oct - Dec |
|---|---|---|
| new trade, a 2 % bounce never came | 59 lots, +18 $ | 32 lots, -7 $ |
| lost to the flight at 2 %, won here (the thesis) | 16 lots, +72 $ | 5 lots, +32 $ |
| 2 % sent and unfilled at both delays; filled here at an **earlier extreme** | 396 lots, +1 049 $ | 84 lots, +263 $ |
| 2 % filled, its lot out of the book (size, deposit) | -41 $ | +7 $ |

Against it stands the worse price on shared sticks: -848 | -327 $, of which -761 | -300 $ on sticks where 2 % won. So the smaller bounce is **another trade**: an order already resting at the earlier extreme needs no race, and it pays by standing too early on the good sticks. That is why it helps beside 2 % and not instead of it.

## 3. Where in the stick, and can flying be told from finished

Stick to go = the extreme of the 60 s after the fill. Share of filled lots in the last quarter / last third of the stick:

| | Feb - Jul | Oct - Dec |
|---|---|---|
| 2 ms, 2 % | 55 / 65 % | 47 / 59 % |
| 4 ms, 2 % | 53 / 63 % | 44 / 57 % |
| 4 ms, 1 % | 50 / 61 % | 42 / 55 % |
| 8 ms, 2 % | 49 / 60 % | 42 / 55 % |
| 8 ms, 1 % | 47 / 58 % | 41 / 54 % |

- **«Треть, четверть» is what version 4 already does in about half of its fills.** A smaller bounce moves away from it, a faster flight towards it.
- **The other half carries the losses.** Lots with over a quarter of the stick still to go: 44 | 51 % of the lots, about 90 % of all minuses (4 ms, 2 %: -1 112 | -444 $; 1 %: -1 982 | -725 $).
- **Flying at the arrival** (last print beyond our price) is a smaller matter: 12 | 24 % of the lots at 4 ms, 14 | 28 % of the minuses, and in sum they earn +271 | +249 $; at 8 ms 17 | 21 %, 25 | 28 % of the minuses, +133 | +9 $.
- **No sign known at the send tells them apart.** 15 signs (ms since the extreme, prints, gap, speed, $ printed, push, half time, turns, size, time since the blow ...): alone 0.43 - 0.56 with the direction turning between the ranges; all 15 fitted on one range and read on the other 0.49 - 0.53. Leaving out a fifth of the sends by any sign lifts $ per bad case on both ranges in 0 of 60 tries at 4 ms and 0 of 60 at 8 ms (best x1.23 on one, x0.65 on the other).
- Choosing 1 % or 2 % by a sign: both ranges up in 4 of 180 cuts at 4 ms (x1.03 at most) and 28 of 180 at 8 ms. The best of these takes 1 % where the longest silence between prints since the extreme is 5 - 7 ms or more: x1.14 on both at 8 ms, not seen at 4 ms. A hypothesis for 8 ms, no more.

## 4. The delay curve

| 2 -> 4 ms, change in $ | Feb - Jul | Oct - Dec |
|---|---|---|
| all | -1 199 [-1 529; -899] | -630 [-894; -397] |
| order never fills | -711 (91 lots) | -464 (57 lots) |
| same price, filled later | -277 | -117 |
| same fill, later stop exit | -202 | -12 |
| same fill, later turn exit | -6 | -1 |
| the rest | -3 | -36 |

- **It is the entry.** The exit's own delay is 17 | 2 %. From 4 to 8 ms the same: never fills -1 377 of -1 759 | -513 of -613 $.
- **It is not a few days or trades.** 2 ms is above 4 ms in all 9 months; best month 37 | 40 %, ten best sticks 15 | 28 % of the gain. The refusal lists do not make it: sends in doubt 3.8 % at 2 ms, 3.1 % at 4 ms (February - July).
- **The soft part is the first ms after the arrival.** Without fills in it 2 ms adds 553 of 1 199 | 133 of 630 $. In October - December 79 % of the gain rests on an exact arrival.
- **2 ms is not reachable by the feed as measured** (`feed-lateness.md`): the last print of the send's ms is heard after 3.7 | 3.3 ms at the median, after 6.0 | 7.2 ms in one of ten; the first print within 2 ms in 10 | 7 of 100. The page's 2 ms row would need the news and the order in less time than the news takes alone. That is one recorder in another cloud; a colocated place may hear sooner, not measured.

**Model, a robot on that feed** (lateness drawn for each stick, the order's own time added, over 8 ms no lot; 20 draws, 2 % bounce):

| the order's own time | Feb - Jul | Oct - Dec |
|---|---|---|
| 0 ms | 4 453 / 9.2 / 1.85 | 1 522 / 7.8 / 1.99 |
| 1 ms | 3 980 / 10.1 / 1.79 | 1 254 / 10.2 / 1.90 |
| 2 ms | 3 565 / 12.1 / 1.73 | 1 031 / 11.7 / 1.83 |
| 3 ms | 3 156 / 14.0 / 1.67 | 832 / 12.4 / 1.79 |

So the flat 4 ms row (4 404 | 1 377 $) is a robot whose own order takes 0 - 0.5 ms. Each ms off the robot's own time is worth 410 - 470 | 200 - 270 $ and 1 - 2 points of fall. No bounce, sign or refusal in this record brings that on both ranges.

## 5. The counter

- **Second-pass sends** (9 and 40): 0 - 5 lots a grid in any cell. Without them every row rises by 0 - 30 $ (0.75 %, 8 ms, February - July 2 867 -> 2 896), the falls stay. Against us, no order changes.
- **The still-coin long** at 2 % makes 1 628 | 390 $ at 4 ms, at 1 % 1 747 | 364 $: it does not decide between bounces.
- **Size by the book at an earlier send**: on sticks with the same price sizes are equal (278 against 278 $). The smaller bounce trades more: $ per 1 000 $ of turnover at 4 ms 10.50 -> 8.04 | 9.91 -> 7.04 at 1 %. So a fee or slip above the model hits it harder.
- **What a refusal saved**, the executor's open item: at 2 %, 4 ms it is in H-621's page, first pass against final: +8 | +38 $, fall 10.3 -> 10.3 | 9.5 -> 9.7 %. At 8 ms and for the smaller bounces: not computed.

## FIX: exact texts (`kb/task/TK-1125/earlier-send.md`)

1. Line 23, after the first sentence: "The rule could hardly pass any bounce: over redrawn 3-day blocks part (a) holds on both ranges in 1 - 2 of 100 for 0.5 - 1 % and in 8 of 100 for 1.5 %. At the bad case of 2 % (one in twenty of the redrawn falls) 1 % makes -515 and -186 $ at 4 ms, +183 and -163 $ at 8 ms." And after "+511 and +430 $ (above the noise band)": "paid by a larger bad case: at 1 % 13.5 against 11.1 %".
2. After line 51: "At the bad case of 2 % on a deposit of its own: shorts at 1 % -521 / -199 / -380 / -82 $ (4 ms, 8 ms; February - July, October - December in each); longs at 1.5 % +195 / +131 / +98 / +16 $, every band holding zero; in one deposit with shorts at 2 % -292 / +205 / -28 / -1 $."
3. Line 62, append: "Of it 711 and 464 $ are orders that never fill at 4 ms, 277 and 117 $ the same price filled later, 208 and 13 $ the later exit. Without fills in the first ms after the arrival 2 ms adds 553 and 133 $. 2 ms is not in reach of the feed as measured: the last print of the send's ms is heard after 3.7 and 3.3 ms at the median (`feed-lateness.md`)."
4. Line 75, replace "«Won back» also holds sticks ... is not measured by this table." with: "«Won back» at 1 %, 8 ms split: 59 and 32 lots where a 2 % bounce never came (+18 and -7 $); 16 and 5 lots that the flight took from 2 % (+72 and +32 $), about 5 % of the 1 377 and 513 $ the flight takes; 396 and 84 lots filled at an earlier extreme where 2 % sent and never filled (+1 049 and +263 $). The thesis does not hold: 69 - 78 % of sends at the same extreme leave in the same ms at any bounce."
5. Line 75, replace "What a refusal saved against a filled order is not computed here." with: "What a refusal saved at 2 %, 4 ms: +8 and +38 $ (`post-only.md`, first pass against final); at 8 ms not computed."
6. After line 75, for «верхнюю/нижнюю треть четверть»: "Filled in the last quarter / last third of the stick (60 s): 2 % at 4 ms 53 / 63 and 44 / 57 % of the lots, 1 % 50 / 61 and 42 / 55 %; at 2 ms 55 / 65 and 47 / 59 %. The lots with over a quarter to go hold about 90 % of the minuses."
7. Line 81, after "(second pass: 9 and 40 new sends against 293 and 571)": "; without their lots every row rises by 0 - 30 $, the falls stay".

## Errors of this record

Axes: bounce (5), delay (2, 3, 4, 6, 8 ms), range (2), side (2), measure of risk (largest fall, bad case), class of the stick, 15 signs, weight of the pair (7). Not examined: a bounce over 2 %, a distance other than 0.05 %, live fills, any unseen day.
False positive: the long pair's $ gain at 4 ms, February - July (192 $) is 54 % its ten best sticks, July alone gives 76 $, February - March are below 2 %; one of about 40 looks. What repeats four times of four is the lower fall. For 2 ms over 4 ms see §4.
False negative: at 8 ms the $ bands are about +-390 | +-215 $, so a true gain under that is not seen; the signs are the tape's own, the book's changes before the send were not among them; the 8 ms count of the refusal is missing.

## Development

1. **Best working variant: longs in two halves, 1 % and 2 %, shorts at 2 %.** Next: one engine cell that sends both halves itself (deposit, stop and exit shared), 4 and 8 ms, and longs on their own deposit beside the joint one. Rule fixed before the run: redrawn fall lower in over 70 of 100 on both ranges at $ not below 2 %. Then days after 18 December.
2. **Why the joint book eats the gain.** Longs and shorts share one deposit and the shorts' falls come on other days. Try the pair with a separate limit for each side (for example 300 / 200 $) before giving it up in one deposit.
3. **The robot's own milliseconds.** The dearest lever here: 410 - 470 | 200 - 270 $ a ms (model). Needed first: the order's own way measured by orders far from the price, and the news heard at a colocated place and on a second stream. Compare the median and the slow tenth.
4. **Hold less in the half that still flies, after the fill.** At the send nothing tells the two apart; after it the first prints might. 21 - 27 % of the lots go on by over a quarter within 1 s and hold 50 - 57 % of the minuses. Read the 5 - 100 ms after the fill as a detector of that group, on one range, and check it on the other.
5. **1 % where the longest silence between prints since the extreme is 5 - 7 ms or more, else 2 %**, 8 ms only (x1.14 on both ranges, one of 180 cuts): a hypothesis, no lever.
