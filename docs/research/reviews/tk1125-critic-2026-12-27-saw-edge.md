# TK-1125 critic: the saw's edge and the limit at the stop (H-612, H-613, H-609)

Read: `kb/task/TK-1125/ms-saw.md` and `kb/task/TK-1125/stop-slip.md` @ d54c22f26 with their tables, `looks/src/fastturn/saw/`, `looks/src/fastturn/slip/`. Own count: the page's reader with one more output, a table of lots with the prints that may fill each take by ms, then sums over it. All gates and the page's rows come out to the dollar. No engine run, no day after 18 December, no closed month.

**FIX, 13 texts. The best working variant is not the take: it is the limit at the stop (100 ms, then market) on the risk set, with the still-in-the-last-4-hours long line beside it in the same 500 $ deposit.** Same size, nothing scaled:

| $ / largest fall | February - July | October - 18 December |
|---|---|---|
| live | 2 141 / 68 | 954 / 52 |
| risk set + limit at the stop (the page) | 2 054 / 50 | 959 / 22 |
| the same + the line, its stops by the limit too | **3 307 / 46** | **1 284 / 29** |
| less live, bands by 3-day blocks | +1 166 [841 .. 1 497] | +330 [115 .. 571] |

Why it pays: the line brings new trades, the risk set takes away the size where the fall comes from, and the limit does not sell into the hole its own stop has made. Every month is ahead of live, SIRENUSDT on February - July goes from +6 to +76 $.
**The caveat that decides:** the line and the limit were both chosen after these days were read. Only new days can say it.
**The take at the edge:** at the moment our order can really stand it pays on February - July (+382 $) and is not shown on October - December (-45 $).

Scope vs owner words: «а реально че стоп то выше» - answered by the limit at the stop. «просто поищи как бороться с такими пидорасами как сирен» - yes, by the risk set and the limit. «либо где огромный винрейт типа 90%+» - 79 and 83 % at a stand we can have, not 90.
Speed first: three passes over the stored tape at 2 threads, about two minutes each, no lock; every sum under a minute.
Drop basis: 5 conditions, 3 checked as detectors, 2 only label. Checked: 4+ turns (item 1), the order's life with the turns (item 3), the 1 s life of the risk set (item 5). Label: LYNUSDT, the BABYUSDT lot.
False positive: the take's +60 $ on October - December and all 80 - 91 % cells: they stand 4 ms before live's own stop can act.
False negative: «as is it does not earn more money than live» is true of the page's row and false of the same row with the line beside it.

Axes: "the take at the edge pays on both ranges" = February - July holds, October - December not shown. "80 - 91 % won" = real as a share, not at a stand we can have. "The limit at the stop pays" = October - December holds, February - July not told from zero in $.

## 1. The take's fill

- **The edge is known.** It ends with the bounce's own ms, the order goes out then, the take is later than that by 8 ms at least. No look-ahead.
- **The stand is not live's stand.** Live never sells before fill + 8 ms: 4 ms for the news of the fill, 4 ms for the order. On 372 of 4 479 lots (four grids) and 165 of 1 625 its stop leaves exactly then. `risk-set.md:23` puts its own take at fill + 8 for the same reason. The page's take stands at fill + 4, so it saves lots from a stop that is not yet allowed to act.
- **How much sits in these 4 ms:** of all touches of «half way» 42 % and 47 % come in ms 4 - 7 after the fill (edge 12 and 17 %). Half way loses 599 and 275 $ with them, on 78 and 28 lots a grid.

| $ / fall, take stands at fill + | 4 ms | 8 | 10 | 16 |
|---|---|---|---|---|
| edge, 4+ turns, February - July (live 2 141 / 68) | 2 664 / 53 | **2 523 / 54** | 2 506 / 67 | 2 421 / 67 |
| edge, October - December (live 954 / 52) | 1 014 / 45 | **909 / 45** | 866 / 45 | 847 / 45 |
| half way, all lots, February - July | 2 923 / 31 | **2 324 / 46** | 2 090 / 52 | 1 998 / 52 |
| half way, all lots, October - December | 950 / 41 | **675 / 41** | 582 / 41 | 528 / 41 |

- **Edge at + 8 less live:** +382 [188 .. 585] and -45 [-152 .. 66]. At live's fall +904 [656 .. 1 164] and +97 [-21 .. 222].
- «3 045 at live's fall» is one path: two ms later the $ are the same (2 506) and the fall is 67, so it is 2 559.
- **The size is no question.** 93 - 95 % of the takes that fill have ten times our $ printed beyond the edge. Asked for two steps beyond: 2 512 and 909 $, the same. A print beyond our price has eaten our level, so our order would only have taken from it.
- **Does the price really come back?** With no memory it would touch the edge before the stop in 34 and 33 % of lots, half way in 49 and 50 %. At + 8 it does in 38 and 35 %, half way in 62 and 62 %. The pull is real and near: 12 - 13 points half way, 2 - 3 at the edge.

## 2. 8 ms everywhere

Live's own 8 ms lots (cell 3408 on February - July; on October - December the stored 8 ms lots joined to the same sticks, 84 of 370 a grid have none and keep their exit; for a fifth of the lots the prints end with the 4 ms lot, so a late take may be missed). One clock: the take stands at fill + 16.

| 8 ms line, $ / fall | February - July | October - December |
|---|---|---|
| live | 1 411 / 82 | 528 / 52 |
| edge, 4+ turns | **1 808 / 84**, +397 [184 .. 621] | 487 / 54, -42 [-95 .. 11] |
| half way, all lots | 1 428 / 75, +18 [-258 .. 299] | 356 / 49, **-173 [-302 .. -45]** |

- **Half way on October - December is below live for good.** At 4 ms, stand + 8: -279 [-490 .. -73]. 18 coins up, 32 down; without its three worst coins still -116, without its three worst days -173. It saves 639 $ on 94 lots and cuts 950 $ on 156.
- On February - July it is +183 [-110 .. 482], and below live without its three best coins (-81).
- The edge takes less from the large lots: October - December -45, without the three worst coins +32. It is even, not harmful.

## 3. The high share of won

- **It is not luck of the pick.** Turns, life and bounce drawn again between lots, the best of the 420 fine-step cells taken each time, 300 draws: 77 % [75 .. 80] on both ranges. Real: 89 %.
- **But it is the 4 ms.** At + 8 the best cell holds 79 % on both (drawn 73 [71 .. 76]). Cells with 80 % on both ranges: 18 at + 4, **none** at + 8.

| stand + 8, half way, February - July then October - December | trades | won % | needs to be even | $ / fall | win / loss, $ | worst | losing sticks in a row | without 3 best coins |
|---|---|---|---|---|---|---|---|---|
| all lots | 1 127, 411 | 71, 70 | 50, 54 | 2 324 / 46, 675 / 41 | 4.9 / 5.0, 4.7 / 5.6 | -24, -17 | 7, 4 | 1 886, 401 |
| order lives 250 ms | 758, 249 | 76, 78 | 49, 53 | 2 132 / 46, 686 / 28 | 5.3 / 5.0, 5.1 / 5.8 | -24, -17 | 5, 3 | 1 752, 431 |
| 50 ms | 674, 223 | 77, 78 | 47, 53 | 2 067 / 46, 637 / 28 | 5.5 / 4.8, 5.3 / 6.0 | -24, -17 | 5, 3 | 1 688, 403 |
| 20+ turns, 50 ms | 367, 184 | 78, 80 | 49, 55 | 1 034 / 40, 546 / 28 | 4.9 / 4.8, 5.2 / 6.3 | -24, -15 | 4, 4 | 850, 352 |
| 20+ turns, 10 ms | 317, 171 | 79, 83 | 50, 54 | 922 / 38, 559 / 31 | 5.0 / 5.0, 5.3 / 6.1 | -24, -15 | 4, 3 | 747, 365 |

- **An honest high share:** a loss is 1.0 - 1.2 times a win, not five times it. Every month is above zero.
- **It does not add money to the same lots.** 20+ turns, 10 ms with live's own exit: 798 / 43 and 773 / 31 (won 58 and 68 %).
- Half way over the risk set with the limit wins 74 % on both ranges: 2 099 / 48 and 747 / 24. If he wants the share itself, this is the row, and on October - December it costs 212 $ against the same row without it.

## 4. The limit at the stop

- **Only the sale changes.** The same 4 479 and 1 625 lots are dealt, no free deposit is won: 184 and 70 stopped lots a grid sell otherwise.
- **The arrival ms is not the trick.** Fills only from the next ms on: +47 and +80 $ (page +55 and +83). Ten times our $ asked: +13 and +75. Both: +5 [-73 .. 81] and **+71 [40 .. 106]**.
- **October - December holds each way, February - July is not told from zero in $**, and its smaller fall goes with the harder question: 69 - 70 instead of 61, so 2 112 and 2 083 $ at live's fall, under live.
- **It does hold losers.** 54 and 19 lots a grid are not filled in 100 ms and are sold later: -85 and -31 $. One POWERUSDT stick loses 12 $ more. The largest move against us in the wait is 7.9 and 6.7 %; the worst lot -24 and -20 $. The 20 worst lots together: -101 → -104 and -75 → -84. It trims the usual stop, not the tail.
- **The crossing against the stored exit:** the reader's trigger is a ms or more before the stored exit's on 181 of 533 and 53 of 187 stopped lots a grid, mostly 1 - 2 ms. On October - December that is worth 12 $. On February - July one stick, A2ZUSDT, where the stored exit comes 1.4 s after the reader's trigger, makes 24 of the 55 $; why it comes so late I did not look for.
- The limit stands at the stop's price as computed, not on the price step; on the fine step this is under 0.01 %.

## 5. Do they add

- **Different lots.** The edge is touched on 1 025 and 457 lots, the limit works on 735 and 279, both on 54 and 16. So the money simply adds.

| one deposit, takes at fill + 8, $ / fall | February - July | October - December |
|---|---|---|
| edge + limit | 2 578 / 52 | 991 / 47 |
| risk set | 2 012 / 53 | 905 / 25 |
| risk set + limit | 2 054 / 50 | **959 / 22** |
| the same, the other half at the edge on 4+ turns | **2 154 / 46** | 929 / 21 |
| less risk set + limit | +100 [22 .. 176] | -30 [-89 .. 28] |
| risk set + limit, the line beside | **3 307 / 46** | **1 284 / 29** |
| the same, the limit asked the hard way of item 4 | 3 244 / 47 | 1 270 / 30 |

- The limit on top of the risk set, $ per $ of fall, the 3-day blocks drawn again: 1.12 times [0.93 .. 1.70] and 1.17 [1.03 .. 1.39].
- **«At live's fall» hides the size:** risk set + limit is made 1.36 times larger on February - July and 3.54 times on October - December. Nobody can trade two sizes. At one size, 1.36 times: 2 784 / 68 and 1 289 / 30 (live as is 2 141 / 68 and 954 / 52).
- The best row at one size, 1.5 times: 4 788 / 68 and 1 815 / 43.

## FIX

1. `ms-saw.md:9` and the table `:14`, `:16`: the take stands at fill + 8, as live's own orders do: 2 523 / 54 and 909 / 45, at live's fall 3 045 and 1 051. The + 4 row goes beside, as a faster line.
2. `ms-saw.md:9`: «makes ... on both» → pays on February - July; on October - December not shown (-45 [-152 .. 66]; at live's fall +97 [-21 .. 222]).
3. `ms-saw.md:23`: 3 045 is one path; at fill + 9 it is 2 700, at + 10 2 559.
4. `ms-saw.md:23`: the 8 ms line by live's own 8 ms lots: 1 808 / 84 against 1 411 / 82, 487 / 54 against 528 / 52.
5. `ms-saw.md:18`: beside 39 and 75 % say what a price without memory does: 34 and 50 %.
6. `ms-saw.md:29`: half way: 42 and 47 % of its touches are in ms 4 - 7 after the fill; at + 8 on all lots -279 [-490 .. -73] on October - December.
7. `ms-saw.md:37`: the table of the high share at fill + 8 (item 3), with win, loss and the share needed.
8. `ms-saw.md:43`: drawn labels: 77 % against 89 %; at + 8 no cell holds 80 % on both ranges.
9. `stop-slip.md:14` and `:32`: February - July pays only by the fall; ten times our $ asked, 2 112 $ at live's fall, under live.
10. `stop-slip.md:28`: «+212 / +107 $ at the same fall»: by redrawn paths 1.12 [0.93 .. 1.70] and 1.17 [1.03 .. 1.39]; February - July not told apart.
11. `stop-slip.md:36`: the calibration compares the price, not the moment: 181 of 533 and 53 of 187 lots cross earlier than the stored exit; A2ZUSDT alone is 24 of 55 $.
12. `stop-slip.md:9`: write the size beside «at live's fall» (1.36 and 3.54 times) and the row at one size.
13. `kb/task/TK-1125.md`, the line of 27.12: «pays at live's fall on both ranges» → on February - July; October - December not shown at fill + 8.

## Development

- **What works now:** the risk set, the limit at the stop, the line; three levers on three kinds of lots, no lever eats another.
- **Next, first:** pre-register this one row, sizes and all, and read it once on days nobody has read. That needs the coordinator's word on which days open.
- **Second:** an engine run of the limit at the stop, so that a later sale moves live's own next orders; and the order pair itself: the limit must be cancelled before the market order goes, reduce-only, or a lot is sold twice.
- **Third, the take:** it is a question of our ms. On October - December the edge loses about 25 $ and half way about 70 $ for each ms between fill + 4 and + 8. Measure on the live robot how long the news of a fill and the take's order need. Under 6 ms the edge is worth its own row again; over 10 ms it is a February - July lever only.
- **For the high share:** the pull is near, so ask a nearer take for a part of the lot, a third at half way and the rest by the colour, on 20+ turns. Name it before the numbers.
- Not looked at: the queue at the stop's price, the robot's real order limits, books behind the 2 s wait.

My tables and the reader's patch: srv `/data/tk1125/saw-critic/`.
