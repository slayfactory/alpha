# TK-1125 critic: H-639, the doubling (row f of `double-set.md`)

Reviewed: `t3/tk1125-double-set` @ b57acc0e0, `kb/task/TK-1125/double-set.md` with `double-set/join/`, the frame `double.md`, `double-gas.md`, `small-sticks.md`, `looks/src/assembly/rows/sticks/double.rs`. Item 9 of the page (926a69d1f, an order ceiling) was written after that commit and is not judged here; my ceiling rows are in section 4.

Owner: «выясни как удвоить прибыль без просадки или с малой просадкой» · «или приблизиться к удвоению» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии» · «кажется что входы внутри этих 4мс это фейки»

**Verdict: FIX, 9 texts (section 6). The $ of f stand: 10 687 | 2 255 recounted, x 2.45 | x 1.65, and they do not hang on its numbers. What does not stand is «the fall unchanged»: the doubled order brings its own bad lot, hidden behind TACUSDT's. The same row without the doubled order (d c without the coin brake, x 2.30 | x 1.52) is the cell to freeze.**

FJ = February - July, OD = 1 October - 18 December 2026 (seen days). $ on one 500 $ deposit a grid, mean of the four grids, launch brake, 4 ms unless said. «Per risk» = $ per 1 $ of bad case. «d c» in my rows is always without the coin brake. Stored lots are measured; a planted lot, a redraw and a road as in life are a model.

**Gate.** My own replay in Rust, written apart from the page's reader, over lots dumped anew from the engine's cells. Version 4 4 363 | 1 366 $ (page 4 362 | 1 366), f 10 687 | 2 255 (the same), d c without the coin brake 10 020 | 2 077 (page 10 000 | 2 077); falls and bad cases equal to 0.02 points. As in life on OD f 2 357 at 0.6 ms and 1 849 at 1.5 ms (page 2 393 and 1 865).

Scope vs owner words: «удвоить … с малой просадкой» -> what of the doubling stands and what it costs in fall, sections 1 - 4; «приблизиться к удвоению» -> OD, sections 1 and 7; «ищем взлом» -> sections 5 and 7; «входы внутри этих 4мс это фейки» -> section 2. No engine run, no day of 2025.
Speed first: stored lots only; base 1 069 s for one read of all roads on OD. The 4 ms lots of both ranges were dumped in parts by coin (4 GB, two threads, 2 - 6 min a part), every count over them took under 2 min.
Drop basis: 7 conditions, 3 checked as detectors, 2 only label, 2 reject and are not checked (section 8).
False positive: f's gain over version 4: last quarter of FJ (May - July) 72 %, best month (June) 35 %, ten best sticks 1 %; OD: October 63 %, 1 - 18 December 15 %, ten best sticks 6 %. The gain is wide in lots and leans on the strong months.
False negative: d c without the coin brake is steadier than f: fall without the two bad sticks 8.10 against 9.52 % on FJ, for 667 | 178 $ less (6 | 8 %). f with the still sticks at most 250 $: fall 9.01 | 7.54 %, for 989 | 94 $ less.
Axes: «f earns twice on FJ» = true plus. «f is near twice on OD» = true plus in $, thin (section 2). «The larger order leaves the fall unchanged» = false plus. «The fast fills carry OD» = half true: only the missed won lots do it, not the first ms.
Looks: 35 neighbours, 9 whole rows, 17 ways out, 9 sizes, 25 planted lots, 4 cuts of the sticks' edge, 11 shares of missed fills on 4 roads, 14 rows by hand; all on seen days, after the page.

## Best working variant

| 4 ms, FJ \| OD | $ | over version 4 | fall % | bad case % | per risk | fall % without the two bad sticks |
|---|---|---|---|---|---|---|
| version 4 | 4 363 \| 1 366 | - | 7.11 \| 7.14 | 7.35 \| 7.53 | 119 \| 36 | 7.11 \| 7.14 |
| **d c without the coin brake** | **10 020 \| 2 077** | **x 2.30 \| x 1.52** | 10.35 \| 7.87 | 10.35 \| 8.43 | 194 \| 49 | **8.10 \| 7.87** |
| f = the same + version 4's order x 2 | 10 687 \| 2 255 | x 2.45 \| x 1.65 | 10.35 \| 7.87 | 10.35 \| 8.61 | 207 \| 52 | 9.52 \| 7.87 |
| f, still sticks at most 250 $ | 9 698 \| 2 161 | x 2.22 \| x 1.58 | 9.01 \| 7.54 | 9.01 \| 8.46 | 215 \| 51 | not counted |

## 1. What is chosen where

| number of f | who chose it, on which days | the test left for it | f at its neighbours, $ FJ \| OD |
|---|---|---|---|
| sticks from 3 % | H-539 on OD | FJ, for S | from 3.25 % 9 691 \| 2 146; 3.5 % 9 056 \| 2 139; 4 % 7 462 \| 1 743 |
| an order lives 20 ms | H-539 on OD | FJ, for S | 10 ms 10 418 \| 2 103; 30 ms 10 754 \| 2 286; 40 ms 10 824 \| 2 344; 60 ms 10 841 \| 2 372 |
| still 10 % over 240 minutes | a critic among 60 rules on 5 % sticks, both ranges seen | the 3 - 5 % sticks on both: the border was carried over, not picked there | 5 % 9 459 \| 2 149; 7.5 % 10 263 \| 2 187; 15 % 11 069 \| 2 197; 30 % 11 455 \| 2 198 |
| order x 2 under a 1 % fall | each range by itself, after the twin's repair (before it FJ chose x 1.25) | paired 72 \| 89 % | x 1.5 10 593 \| 2 193; x 3 10 802 \| 2 309; under 2 % 10 813 \| 2 250 |
| 1 000 $ of room | written before the $ | both | 500 $ 10 843 \| 2 118; 1 500 $ 10 635 \| 2 277 |
| no coin brake | after seeing: f stood «beside», the named cell was e | none | e 10 525 \| 2 134 |

- **All numbers taken from the other range at once:** the best OD values (60 ms, 10 %, x 4, 1 500 $) give FJ 10 763 $, x 2.47, fall 11.81 %. The best FJ values (60 ms, 30 %, x 3, 500 $) give OD 2 176 $, x 1.59, fall 10.21 %. So x 2.47 | x 1.59 of x 2.45 | x 1.65 is left: **the numbers are not the source of the gain.**
- **What is a fit:** the choice of rows (S kept, c kept, f over e). The most it can be worth here is f over e, 162 | 121 $. The honest name of the page's result is e: x 2.41 | x 1.56, 92 % of near on OD.
- **What is a test:** S on FJ (+3 412 $ alone), c on both ranges (+2 245 | +224 $ inside d c). The still border sorts the new sticks by itself, R a lot at 0 - 5 / 5 - 10 / 10 - 15 / 15 - 20 / 20 - 30 %: 0.99 / 0.89 / 0.61 / 0.52 / 0.49 on FJ, 0.84 / 0.61 / -0.10 / 0.13 / 0.26 on OD.
- Under 3 % nothing can be said: no engine cell.

## 2. The $ that need the exchange's kindness

| share of f's gain over version 4 (6 324 \| 889 $) | FJ | OD |
|---|---|---|
| filled in the first ms after the arrival | 16 % | 42 % |
| filled in the first 4 ms | 69 % | 80 % |
| filled behind a print already at our price or past it at the arrival | 2 % | 12 % |
| **needs the limit at the stop to fill as the tape says** | **18 %** | **66 %** |

- **The still coins apart (c, 2 388 | 216 $ inside f):** first ms 13 | 13 %, first 4 ms 73 | 68 %, behind a passed print 1 | 10 %.
- **Lots behind a passed print are the weak ones, not the gift.** Without them f makes 10 637 | 2 124 $ against version 4's 4 215 | 1 189 (x 2.52 | x 1.79); OD's fall goes 7.87 -> 5.63 %.
- **Won fast fills missed, the level with version 4:**

| road | FJ | OD |
|---|---|---|
| 4 ms, in $ | none: at 100 % missed 838 against 415 $ | **48 %** |
| 4 ms, per risk | not reached at 50 % (page: 89 against 54) | **about 43 %** (at 40 % 21.4 against 20.4, at 50 % 13.5 against 16.4) |
| as in life, the order's way 0.6 ms, in $ | not counted, 4 ms never turns | **about 52 %** (f 2 357 against 1 358 $ with none missed) |
| as in life, 1.5 ms | not counted | **about 45 %** (1 849 against 1 171) |
| the owner's road, news + 3 ms for the order | not counted | **30 %** (1 266 against 940) |

- **The first ms is not what turns OD.** With every fill of the first ms missed f makes 9 050 | 1 367 $ against 3 437 | 702 (the page's own table): x 2.63 | x 1.95, better than unstressed. Line 33 of the page says the opposite.
- **The page has no stress on the way out, and there lies OD's softest part.** With every stop sold at the market at once: version 4 3 909 | 1 105 $, f 9 073 | 1 411 (x 2.32 | x 1.28), risk-reward 1.51 | 1.49, fall 12.37 | 10.20 %. Of what the sticks' limits earn over the market, 85 | 80 % is filled within 5 ms, 56 | 47 % in the very ms of the limit's arrival. It is version 4's own rule, but the sticks lean on it more: their stop is at most 1.25 % wide, version 4's list stops start there.

## 3. The size

- **Against the prints.** An order is over a tenth of the $ printed past our price in 100 ms in 17 | 14 % of the S lots and in **34 | 36 % of the still ones** (version 4 14 | 16, its still longs 26 | 32). With the sticks held to that tenth f makes 9 122 | 1 993 $ (x 2.09 | x 1.46) at risk-reward 1.67 | 1.92; c falls from 2 388 | 216 to 1 515 | 87 $.
- **The walk out of still coins** is not the weak side by the stored books: the order is 1.8 | 1.6 % of the book behind the stop at the middle, 5.2 | 6.4 % in one lot of ten. If their market sale is 0.20 % dearer: f 9 990 | 2 146 $. If all sticks' is: 8 933 | 1 681.
- **The same second.** 99 | 98 % of the seconds with a lot hold one coin, and they carry all the $ on FJ and 93 % on OD. Two coins and more share a second 22 | 15 times a grid; over 1 000 $ sent within one second 5 | 3 times, the most 2 827 | 1 583 $. So the lots are not one event and the room is hardly ever used twice. **The dear exception is two coins in one second:** 9 April, FIOUSDT (doubled) and FUNUSDT, 933 $ out, -45.3 $: f's next fall after TACUSDT's.
- **The room is dealt at the fill, a robot has to deal it at the send.** Refused for room 14 | 35 lots a grid; live they would fill. Taken all the same: 10 539 | 2 282 $, fall 10.49 | 8.17 %. No harm.

## 4. The fall

- **10.35 % is one lot on top of a small fall:** TACUSDT, 46.3 of 51.8 $. Version 4 alone holds the same blow: 276 $ with a 1.76 % stop, -15.2 $. The stick took its place with 482 $ behind a 0.99 % stop.
- **The next such lot at 500 $ costs 48 $ (9.6 % of the order, as TACUSDT) to 52 $ (10.4 %, as PIEVERSEUSDT).** The brake holds the order whole until a 4 % fall, so one such lot ends at up to about 14 % (model).
- **How often:** 2 lots a grid in about 2 050 + 500 taken sticks: 1 in 1 000 on FJ, none on OD, 0.8 in 1 000 together. OD has none, so its 7.87 | 8.61 % is a range without the lot, not a safer row.
- **What the bad case does not see.** On FJ it is the lot itself (10.35 = 10.35): any redraw that holds that block stops there. It does not see the lot at 500 $, on top of another fall, on OD, or on version 4's doubled orders.
- **The two bad sticks hide what the doubled order costs.** Without them (both, not TACUSDT alone as in item 6): d c 10 246 $, fall 8.10, bad case 8.10 %; f 10 848 $, **9.52 / 9.52**. f's next fall is version 4's own still long of 9 April, FIOUSDT, made 497 $ from 343: -30.1 in place of -20.6 $, in one second with a still stick's -15.2. On FJ f cannot be a small fall even with luck, d c can.

| per risk, such a lot planted at 0.8 in 1 000 | version 4 | a SET | d c | SET + k 2 | f |
|---|---|---|---|---|---|
| none planted; the sticks that lost over 5 % taken out (4 \| 1 a grid) | 119 \| 37.2 | 207 \| 45.8 | **271** \| 49.5 | 204 \| 50.3 | 229 \| **51.6** |
| 9.6 % of the order, sticks only | 119 \| 37.2 | 136 \| 33.1 | 171 \| 35.6 | 141 \| 35.8 | **175 \| 37.3** |
| 9.6 %, version 4's lots too | 96 \| 32.8 | 135 \| 32.7 | 170 \| 35.2 | 138 \| 34.9 | **173 \| 36.8** |
| bad case % in the last row | 8.96 \| 8.39 | 11.42 \| 11.12 | 11.87 \| 11.50 | 11.76 \| 11.36 | 12.26 \| 11.67 |

- **f and d c are level once the lot comes again** (173 against 170, 36.8 against 35.2), a is behind on both ranges. On OD every row is then level with version 4 to within 12 %: there the $ grow as the risk does.
- **What makes the lot is the wait.** Both bad sticks were sold after the limit at the stop had waited its 100 ms: at the market at once they lose 24.1 and 11.6 $ in place of 46.3 and 42.2. But selling at once is not the cure: other sticks then lose 45.2 (BTWUSDT) and 37.9 $ (ROBOUSDT), lots over 5 % go from 4 to 9 a grid on FJ, and f falls to 9 633 | 1 502 $. The lever is a shorter wait (section 7).

## 5. The one cell for the unseen days of 2025

**Cell D4 = d c without the coin brake:** version 4 as frozen (every order x 1) + S + the still longs, one 500 $ deposit, up to 1 000 $ out, an order at most 500 $, the launch brake. A stick: blow 3 to under 5 % at the send, the order lives 20 ms from its arrival; list coins both sides, off the list a long only with the 240 minute closes within 10 %; one lot a coin and side between the streams.

**Why not f:** the same engine cell and the same sticks (89 | 80 % of f's gain is theirs), one number less, level per risk, and a small fall on FJ without the bad lot. The doubled order is read beside it as a label: it needs version 4's lots only.

**Road:** 4 ms gives the word, as for version 4 in `clean-2025.md`; 7 ms is the hard row, read after it. OD's seen lots with every order at 6 ms: version 4 840, D4 1 069 $ (per risk 21.5 and 24.7); at 8 ms 685 and 628 (17.6 and 12.9). So the sticks pay on OD to about 7 ms: a keep at 4 ms is worth a launch only for a road under that at a blow. It is read once, together with the condition the plan already has: the robot's own road timed at a blow.

Seen lots redrawn to 166 days (model, 5 / 50 / 95 %): D4's own $ 7 797 / 9 259 / 10 811 | 3 561 / 4 305 / 5 106; over version 4 +4 148 / +5 207 / +6 306 | +952 / +1 373 / +1 815; ratio 2.06 / 2.29 / 2.54 | 1.32 / 1.47 / 1.64; fall at 95 % 10.3 | 8.4 %.

| read against version 4 with the brake on the same days | mark |
|---|---|
| keep | D4 >= 1.30 x version 4's $ **and** the difference >= +430 $ (OD's half-width) **and** a largest fall of 14.5 % or less |
| «twice» may be said | D4 >= 2.0 x; «near twice» >= 1.7 x |
| **no** | D4 under 1.15 x version 4's $, **or** a largest fall over 14.5 % (a 4 % fall at full size and one lot of 10.4 %) |
| between | too few to say; not read again on these days |

- Both ways, with and without 10 - 11 October 2025, as the plan's other marks.
- Printed, no mark: $ per $ of bad case and risk-reward (one bad lot in 166 days moves the first by a third), the 2025 share of missed won fast fills at which D4 falls to version 4, the row with every stop at the market at once, the lots losing over 8 % of the order, months, long and short, f and a.
- **How often the marks fall which way** (model, 166-day histories, the bad lot planted at 0.8 in 1 000 in both streams):

| the sticks keep of their seen edge | ratio, middle, FJ \| OD | keep % | no % |
|---|---|---|---|
| all | 2.34 \| 1.47 | 100 \| 95 | 0 \| 0 |
| half | 1.50 \| **0.97** | 98 \| 0 | 0 \| 97 |
| a quarter | 1.04 \| 0.74 | 1 \| 0 | 82 \| 100 |

- **The sticks do not only add.** They take version 4's places and pull its brake, so on OD half of their edge is the level with version 4, not zero.

## 6. Texts to change in `kb/task/TK-1125/double-set.md` @ b57acc0e0

1. **:13** after «of near).**» add: «f was picked after seeing; the cell named before its $ is e: 10 525 | 2 134 $, x 2.41 | x 1.56, 92 % of near.»
2. **:27** «The larger order near the top adds $ with the fall unchanged» -> «The larger order near the top adds $; the fall stays only because TACUSDT's lot covers it. Without the two bad sticks (TACUSDT, PIEVERSEUSDT) d c without the coin brake falls 8.10 % on FJ and f 9.52 %: FIOUSDT, version 4's own long, doubled to 497 $, -30.1 $ (critic).» Drop «So the join does not only add falls».
3. **:29** «And on OD the fast fills carry it: with half …» -> «On OD the won fast fills carry it: f is level with version 4 at 48 % of them missed (per $ of bad case at about 43 %; critic), at half it makes 635 against 657 $. FJ stays above at any share.»
4. **:33** «how many of the sticks' first-ms fills we really get: on OD that stress alone puts f behind version 4» -> «how many of the won fills inside 4 ms we really get: half of them missed puts f behind version 4 on OD. Every first-ms fill missed does not: 1 367 against 702 $, x 1.95.»
5. **:45, below the road table** add: «The road the owner set on 29.12, news + 3 ms for the order (`small-sticks.md`), is not in this table. OD there (critic, 24 - 40 draws): version 4 951, d c without the coin brake 1 223, f 1 272 $ (x 1.34, bad case 8.3 / 9.0 / 9.3 %); every order at 6 ms 840 / 1 069 / 1 104, at 8 ms 685 / 628 / 660: f pays on OD to about 7 ms. February - July there: not counted for the still sticks.»
6. **:54, below the stress table** add: «Every stop sold at the market at once, no limit at the stop (critic): version 4 3 909 | 1 105 $, f 9 073 | 1 411, x 2.32 | x 1.28, risk-reward 1.51 | 1.49. On OD 66 % of f's gain needs that limit to fill.»
7. **:79** add: «OD's none in 493 is chance: at FJ's rate (1 in 1 000) half a lot was due. Planted at 0.8 in 1 000, 9.6 % of the order, the bad case is 12.3 | 11.7 % for f and 11.9 | 11.5 for d c (critic, model).»
8. **:81** add: «Both were sold after the limit's 100 ms at the stop: at the market at once -24.1 and -11.6 $. Selling every stick at once is no cure: BTWUSDT would lose 45.2, ROBOUSDT 37.9, f 9 633 | 1 502 $.»
9. **:83** «OD chose S's 3 % and 20 ms, …» add: «the still 10 % was found on 5 % sticks with both ranges seen, x 2 under 1 % on each range, f over e after seeing. With every number taken from the other range f is x 2.47 | x 1.59 (critic). 34 | 36 % of the still sticks' orders are over a tenth of the $ printed past our price; held to a tenth, f makes 9 122 | 1 993 $.»

## 7. Development

**What works and why.** The gain is new events: 2.3 | 2.0 times as many lots, almost every one alone in its second, at a risk-reward of 1.9 | 2.0. OD lacks 475 $ to twice and 65 $ to near.

1. **A longer life, 40 ms, for all small sticks: the first row to near twice on both ranges.** f 10 824 | 2 344 $ (x 2.48 | x 1.72), D4 10 154 | 2 234, OD's fall 7.87 -> 7.46 (D4 5.80 %). The $ rise with the life on both ranges, and the lots filled at 21 - 40 ms are the ones that need no kindness: R 0.90 | 1.34 for S, 0.86 | 1.80 for the still ones. Past 40 ms S's R falls to 0.42 | 0.56. Seen after, 45 | 31 lots a grid: write it as H-NNN with 40 ms before the next range is opened, stored lots suffice.
2. **The wait at the stop, 20 ms in place of 100.** By 20 ms the limits have earned 91 | 86 % of all they earn; the sticks whose wait ran out lose 82 $ on FJ against the market at once (OD +19). It aims at the two lots that made the fall. Needs the price of a sale at 20 ms: one read of the tape for about 107 | 43 lots a grid, no engine. H-622 tried a rule by the distance on version 4 and could not tell on 12.5 | 6 lots; this one goes by time.
3. **The still sticks at most 250 $ as an insurance:** the fall 10.35 -> 9.01 and the best per risk on FJ (215), 94 $ less on OD. The cap belongs where the order is large against the prints, not on S: both streams at 250 $ cost 2 248 | 352 $.
4. **A size by the prints:** a tenth of the $ that passed our price in the last such blows of the coin, known before the send. It cuts the still orders the tape could not feed.
5. **Live, at the smallest order, two counts, not one:** won fast fills (level 48 % on OD) and the limit at the stop (66 % of OD's gain). The robot already sends that limit for version 4, so the second count needs no stick at all and can start with the launch.
6. **Not to try for OD:** a wider still border (on OD R is -0.10 .. 0.26 past 10 %), shorts on still coins off the list (308 | -36 $ on 5 % sticks, `long-line.md`), a larger k (x 3 and x 4 add 54 - 81 $ on OD and move FJ's fall by the same doubled lots).

## 8. Drop basis

| condition | whose | formula | checked as a detector | lots it removes, a grid |
|---|---|---|---|---|
| small stick | ours (H-539) | blow at the send 3 to under 5 % | yes: R 0.91 / 0.80 / 0.88 / 0.75 on FJ, 0.33 / 0.66 / 0.72 / 0.43 on OD by half a % | under 3 % not in the cell |
| short life | ours (H-539) | filled within 20 ms of the arrival | yes: section 7.1 | 72 \| 48 up to 60 ms |
| still coin | ours (a critic, H-614) | 240 minute closes within 10 % | yes: section 1 | 572 \| 121 up to 30 % |
| one lot a coin and side | ours | no stick while version 4 holds the coin and side, and back | label | about 173 \| 70, most of them version 4's own |
| room | ours | up to 1 000 $ out at the fill | label | 14 \| 35 |
| a long only off the list | ours | no short on a still coin | no | not stored |
| `LYNUSDT` out | his, `В-356` | the coin is not traded | no | not stored |

The larger order, the brake and the 500 $ ceiling change sizes and remove no lot.

Not checked: days of 2025; FJ at 3, 6 and 8 ms and as in life (the page's own tables stand); the 3 - 5 % sticks at a 7 ms cell; our order's effect on the tape; the real queue of the limit at the stop.
