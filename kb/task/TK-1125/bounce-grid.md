# TK-1125 H-607 / H-608: the size of the bounce, and a small grid of limits around the extreme (В-384)

Owner: «поэкспериментируй с вот этими 2 процентами. попробуй поменять размер от 1 с небольшим шагом» · «попробуй вместо одной лимитки на двух процентах раскидывать сетку маленькую например 03-05-07 со входом заранее чтобы если уходило без нас но прям впритик к нам то забирало хотя бы одну лимитку или 2. В общем поэкспериментируй по разному чтобы сетка была внутри диапазона 2(или сколько выберешь процентов), либо чуть снаружи»

Added before any number: «кстати для того чтобы это протестить я думаю что можно попробовать развести лонг и шорт. глянь как по разному у них выглядят кривые, и возможно как раз вот эта штука - маленькая сетка поможет лонгу брать хотя бы микроприбыли» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии»

**So live is the ruler here, not the thing on trial.** The report opens with the best working variant for long, for short and for both, then why it pays, then one caveat. A row that pays by blows live never fills is a find even when its own $ are smaller: it can stand beside live.

## Result (27.12; every row on seen days, the second step picked after the first $: a candidate, nothing is chosen for live)

Fine step, mean of four grids, one 500 $ deposit a grid. **FJ** = 1 February - 31 July, **OD** = 1 October - 18 December 2026. A difference is to live on the same side, with its 95 % band by coin-days.

**Best variant at the same risk (5 $ a blow): one limit 0.05 % short of the extreme, bounce 2 %. The same setting for long and for short, so the mix row is the "both" row.**

| side | range | $ | % of 500 | largest fall | won % | R a trade | less live [95 %] | live: $ / fall / won / R |
|---|---|---|---|---|---|---|---|---|
| both | FJ | 3 095 | 619 | 68 | 57 | 0.50 | +954 [718; 1 214] | 2 141 / 68 / 54 / 0.38 |
| both | OD | 1 033 | 207 | 52 | 57 | 0.49 | +79 [-4; 165] | 954 / 52 / 56 / 0.47 |
| long | FJ | 1 285 | 257 | 68 | 56 | 0.46 | +352 [193; 520] | 933 / 80 / 53 / 0.36 |
| long | OD | 576 | 115 | 29 | 59 | 0.70 | +4 [-28; 33] | 572 / 33 / 59 / 0.71 |
| short | FJ | 1 785 | 357 | 59 | 58 | 0.52 | +593 [413; 792] | 1 192 / 57 / 54 / 0.39 |
| short | OD | 511 | 102 | 55 | 56 | 0.39 | +82 [6; 160] | 429 / 68 / 54 / 0.34 |

Every contract, both sides: FJ 6 766 $ against 5 026 (+1 741 [1 393; 2 110], fall 103 against 123); OD 1 442 against 1 263 (+179 [-16; 381], fall 123 against 143).

**With more risk: live stays and a second limit of its own 5 $ stands 0.15 % short of the extreme, one deposit.** 0.05 - 0.3 % are a plateau (FJ 3 782 - 3 823 $, OD 1 272 - 1 397 $). The control is the same added size at the extreme itself.

| side | range | $ | % of 500 | fall | won % | R | more than the same size at the extreme [95 %] | the control: $ / fall |
|---|---|---|---|---|---|---|---|---|
| both | FJ | 3 823 | 765 | 71 | 58 | 0.59 | +1 140 [856; 1 430] | 2 684 / 77 |
| both | OD | 1 384 | 277 | 70 | 58 | 0.63 | +230 [95; 376] | 1 154 / 71 |
| long | FJ | 1 658 | 332 | 81 | 57 | 0.57 | +458 [289; 648] | 1 200 / 87 |
| long | OD | 775 | 155 | 42 | 60 | 0.91 | +31 [-31; 94] | 744 / 39 |
| short | FJ | 2 144 | 429 | 66 | 59 | 0.60 | +674 [463; 890] | 1 470 / 78 |
| short | OD | 666 | 133 | 73 | 58 | 0.48 | +197 [73; 331] | 469 / 95 |

**Why it pays.** The price often comes back exactly to the extreme, or a few hundredths short, and turns; live's order needs a print a step beyond it and is left behind.

| 0.05 % short, a grid | blows live never fills: n / $ | shared blows: n / $ (live's $ on them) | live's blows lost: n / $ |
|---|---|---|---|
| FJ | 136 / +1 133 | 1 108 / 1 963 (2 132) | 12 / 10 |
| OD | 20 / +117 | 402 / 916 (946) | 4 / 9 |

A new blow pays 8 $ on FJ against live's 2 $ a position; the worse price costs 169 $ on the shared ones.

**One caveat.** The gain leans on the fill rule and on a 4 ms flight. Of the 136 new blows on FJ up to 86 are exact touches (the price reached the extreme and stopped): the model never fills a live order there, an exchange queue sometimes would. And 856 of their 1 134 $ come from fills within 50 ms of the blow (`tables.md`, near misses); no slower flight was run here.

**The bar, as information:** at the same risk short passes on both ranges (band above live); both sides together miss it on OD by 4 $; long does not (OD is level with live).

### The bounce itself, one limit at the extreme ($ / fall)

| bounce % | 1 | 1.2 | 1.4 | 1.6 | 1.8 | 2 (live) | 2.2 | 2.5 | 3 |
|---|---|---|---|---|---|---|---|---|---|
| FJ | 2 341 / 122 | 2 324 / 94 | 2 240 / 95 | 2 247 / 82 | 2 189 / 91 | 2 141 / 68 | 2 123 / 81 | 2 016 / 77 | 1 786 / 57 |
| OD | 963 / 85 | 939 / 95 | 979 / 59 | 1 030 / 65 | 980 / 63 | 954 / 52 | 952 / 40 | 760 / 42 | 755 / 45 |

Flat in $ from 1 to 2.2 %, lower from 2.5 %. Under 2 % the extra blows bring no sure $ and cost a larger fall and larger minuses (1 %: -3 861 against -2 613 on FJ): 2 % stays the point for an order at the extreme. With the limit short of the extreme an earlier send adds some $ on FJ (1 % / 0.15 short: 3 294, fall 103) and not on OD (991, fall 79).

### The distance, bounce 2 % ($ of one limit, both sides)

| offset % (under 0 = short) | -1.5 | -1 | -0.7 | -0.5 | -0.3 | -0.2 | -0.15 | -0.1 | -0.05 | 0 | +0.15 | +0.3 | +0.5 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| FJ | -780 | 838 | 1 764 | 2 400 | 2 661 | 2 811 | 2 907 | 3 024 | 3 095 | 2 141 | 2 066 | 1 876 | 1 624 |
| OD | -124 | 282 | 611 | 641 | 894 | 1 002 | 1 008 | 1 013 | 1 033 | 954 | 976 | 841 | 728 |

From -0.05 outwards short of the extreme each further step loses; beyond the extreme it falls at every step on FJ and from 0.3 % on OD (0.15 beyond: 976 against 954). The jump is between 0 and -0.05: the exact touches.

### His grids against live, both sides ($ / fall; all parts together = 5 $)

| grid, bounce 2 % | FJ | FJ less live | OD | OD less live |
|---|---|---|---|---|
| G1: 0.3 / 0.5 / 0.7 short | 2 281 / 75 | +140 [-319; 565] | 743 / 59 | -211 [-462; 28] |
| G2: extreme + his three | 2 244 / 69 | +103 [-246; 423] | 807 / 50 | -147 [-331; 30] |
| G3: 0.3 short / extreme / 0.3 beyond | 2 222 / 79 | +80 [-106; 263] | 939 / 49 | -15 [-138; 109] |
| G5: half extreme, half 0.3 short | 2 403 / 74 | +262 [57; 467] | 961 / 54 | +7 [-105; 117] |
| G6: half extreme, half 0.15 short | 2 522 / 75 | +381 [225; 535] | 1 016 / 53 | +61 [-33; 163] |
| the whole lot 0.15 short | 2 907 / 84 | +766 [458; 1 071] | 1 008 / 53 | +53 [-110; 218] |

His grid does what he asked (it takes the blows that leave without us: G1 FJ 437 new blows a grid, 2 108 $) but pays for it on the shared blows by the far price; the near limit keeps most of the price and most of the new money. Long apart: G1 1 159 / 409 and G2 1 102 / 451 against long live 933 / 572 (FJ / OD). Short: G1 1 100 / 349 and G2 1 123 / 372 against 1 192 / 429. Grids at bounce 1, 1.5 and 3 %: `tables.md`. Each part keeps its own stop and exit.

### Live's unfilled orders that the price turned just before (a grid)

| the price stayed within | 0 (touched) | 0.05 % | 0.15 % | 0.3 % | 0.5 % | 0.7 % | 1 % | 1.5 % |
|---|---|---|---|---|---|---|---|---|
| FJ, orders of 1 289 unfilled | 86 | 155 | 198 | 273 | 357 | 459 | 591 | 861 |
| FJ, $ of the limit that far short on them | - | 1 134 | 1 404 | 1 737 | 2 167 | 2 373 | 2 531 | 2 229 |
| of it filled in 50 ms | - | 856 | 987 | 1 112 | 1 317 | 1 404 | 1 463 | 1 127 |
| OD, orders of 467 unfilled | 19 | 35 | 54 | 75 | 105 | 146 | 209 | 297 |
| OD, $ | - | 125 | 288 | 367 | 567 | 775 | 968 | 1 023 |
| of it filled in 50 ms | - | 80 | 140 | 139 | 205 | 253 | 338 | 430 |

The near ones are mostly fast (within 50 ms of the blow), the farther ones slower. By month and side: `tables.md`.

### Long alone: why its curve is flat from November

| OD, long, a grid | October | November | 1 - 18 December |
|---|---|---|---|
| sticks / orders sent | 249 / 230 | 88 / 79 | 69 / 63 |
| orders a day | 7.4 | 2.6 | 3.5 |
| filled / unfilled | 100 / 130 | 28 / 51 | 33 / 30 |
| unfilled within 0.15 % / 0.7 % | 13 / 39 | 2 / 15 | 2 / 4 |
| live $ | 423 | 44 | 105 |
| 0.05 short, $ | 423 | 46 | 107 |
| live + second 0.15 short, $ | 602 | 53 | 119 |

Flat mostly because hardly an order is sent, not because we miss by a little: the near limit adds 2 $ in November and 2 $ in December, the second order 9 $ and 14 $. No limit of this page repairs November.

### «Микроприбыли»: a take on the inner parts (half of the part at the target, the rest by the live exit; from stored lots, no new walk)

| the whole lot 0.15 short, $ / fall | live exit | take 0.5 % | 1 % | 1.5 % | 2.5 % |
|---|---|---|---|---|---|
| both, FJ | 2 907 / 84 | 1 832 / 70 | 2 284 / 60 | 2 651 / 58 | 2 929 / 77 |
| long, FJ | 1 225 / 85 | 776 / 56 | 977 / 43 | 1 130 / 39 | 1 249 / 46 |
| long, OD | 586 / 35 | 335 / 25 | 381 / 27 | 432 / 26 | 503 / 30 |

A take of 0.5 - 1.5 % lowers the fall and gives up $. The one that works is the far one, for long on FJ: 2.5 % keeps the $ (1 249 against 1 225) and nearly halves the fall (46 against 85); on OD long loses 83 $ and the fall goes from 35 to 30, so it is one range's finding.

### Attack

| 0.05 short against live, both sides | FJ | FJ live | OD | OD live |
|---|---|---|---|---|
| without the three best coins | 2 490 | 1 620 | 630 | 565 |
| without 23.10 19:55 - 24.10 01:30 and 5.06 BABYUSDT | 3 095 | 2 141 | 1 080 | 1 002 |
| $ of fills in the first 1 ms after arrival | 539 | 336 | 534 | 484 |

- Months: above live in all six months of FJ and all three of OD.
- Neighbours: 0.05, 0.1, 0.15 and 0.2 short are all above live on both ranges and both sides (long on OD by 4 - 14 $: level).
- Long on OD is level with live at the same risk: there the finding is February - July's only.
- Rows read: about 150 named rows on each range for both, long and short, and the every-contract set. All days are seen. Nothing here was held out.
- «blows live never fills» as a row of its own (live + only the new blows of an inner order) cannot be traded: the inner order fills first, before anybody knows whether live will. It is in `tables.md` as a split of the sum. Added by the inner order 0.15 short, 5 $, both sides: FJ +1 422 [1 161; 1 705], OD +261 [137; 393]; 2.5 $: +715, +143. 0.7 short: +2 387, +742.

### Prediction against outcome

Right: beyond the extreme earns less; long is flat by the count of orders; from 0.5 short outwards one limit is under live on OD. Wrong: 0.15 short was to be level with live (FJ +766); the flat part of the bounce curve was to start at 1.4 % (it starts at 1 %); G1 was to be under live on both (FJ +140, within noise); G2 was to make 0.9 - 1.0 of live (FJ 1.05, OD 0.85); long G2 was not to be above long live (FJ +169).

### Deviations

- Engine `alpha-wickentry.86e118ae`, not the frozen `1ac79503` (it refuses `bo` under zero); cell 1504 equal to the stored fills on every grid.
- October - December short of the extreme is a second look (PS-1515 read 0.1 - 1 % there).
- February - July, first step: with 29 cells the book warm-up is longer and 11 walked exits of 12 445 differ from the look's by 2.4 $ of the raw sum (live row 2 141.220 against 2 141.191); the second step's walk is equal to the cent.
- Item 3's common stop for a grid was not run: the stop lives in the engine's cell, so it needs a new pass. Each part has its own stop.
- After the first $ were read: the second step's 8 cells, grids G6 / G7, the control row (a second lot at the extreme), the exact-touch count.

### Next

1. The same 0.05 / 0.15 short against live with a flight of 8 and 16 ms (one engine pass): the gain is in fast fills.
2. In the robot's own logs or a queue model: how often a limit at the extreme fills on a touch.
3. The candidate on days not yet seen.
4. A common stop for G2 / G5.

### Files

`bounce-grid/tables.md` (every row: fall, minuses, trades, win / loss, R, Sharpe, worst, new / shared / lost, months in the TSVs; surfaces; beside; takes; near misses) · `bounce-grid/{fj,oct,fj2,oct2}/*.tsv` · server side `tools/p42/tk1125/bounce-grid/{srv.sh,read.sh,second.txt,tables.py}` · reader `looks/src/bgrid/`.

## Plan, written before any $ of these rows

**Thesis.** See: live waits exactly at the extreme, and a return that turns just before it leaves us with nothing. Do: send at a smaller or larger bounce, and stand a little short of the extreme (or a little beyond it) with a small grid. Why: the blows that turn early are the good ones (`deeper-limit.md`: the 188 blows a grid that turn before 1 % beyond earn 1 515 $, 7 of 100 stopped). **If false:** the new blows bring less than what the shared blows lose by the worse price and the farther stop.

**Known before.** `bounce-flight.md`: bounce 0.5 - 3 % on 1 Oct - 18 Dec. `short-of-extreme.md` (PS-1515, the same days): one limit 0.1 % short +61 $ (not told apart), 0.3 % -96 $ [-299; +87], 0.5 % -349, 1.0 % -707, fine step; PS-1515 named no second pass with another X on these days. The owner's order В-384 asks for it; so on October - December these rows are a second look. New here: the small steps, February - July, grids, long and short apart.

**Cells.** 4 ms in and out, all else as live (1504). `bb` = the bounce, `bo` = the limit's offset, % beyond the extreme, under zero short of it.

| set | bounce, % | offset, % |
|---|---|---|
| a | 1.0, 1.2, 1.4, 1.6, 1.8, 2.0, 2.2, 2.5, 3.0 | 0 |
| b | 2.0 | -1.5, -1.0, -0.7, -0.5, -0.3, -0.15, +0.15, +0.3, +0.5 |
| c | 1.0, 1.5, 3.0 | -0.7, -0.5, -0.3, +0.3 |

Engine `alpha-wickentry.86e118ae` (PS-1515's build, commit 8cbdf80ab): the frozen `1ac79503` refuses a `bo` under zero; cell 1504 of the used one is gated against the stored fills. One clock (`book stop-news` 4 / 4), warm books, the walk and charge of the honest look. 1 February - 31 July and 1 October - 18 December 2026, four grids. **Gates:** cell 1504 equal to the stored fills on every grid; one clock 2 141 $ / fall 68 and 954 $ / 52. Before any $: two blows of the prints by hand, that a negative `bo` stands, is refused and fills where it should.

**Grids** = sums of single cells in one 500 $ deposit a grid of the mean of four; all parts filled and stopped = 5 $ with fees. Each part has its own stop and exit (that is what the cells give).

| name | offsets, % (equal parts) | bounce, % |
|---|---|---|
| G1 (his) | -0.3, -0.5, -0.7 | 1.0, 1.5, 2.0, 3.0 |
| **G2 (named row, bounce 2)** | 0, -0.3, -0.5, -0.7 | 1.0, 1.5, 2.0, 3.0 |
| G3 | -0.3, 0, +0.3 | 1.0, 1.5, 2.0, 3.0 |
| G4 | 0, +0.15, +0.3, +0.5 | 2.0 |
| G5 | 0 (half), -0.3 (half) | 2.0 |

**Long and short are two strategies:** every surface and grid also for long alone and short alone, each with its own 500 $ deposit, against that side's live row. The named row for long is G2 at bounce 2 %, as for all.

**Beside live** (what an inner order adds): live, plus a part at each short offset standing beside it with its own risk, 2.5 $ and 5 $, in one deposit. Two readings: the order as it would really stand (it fills on shared blows too), and only the blows live never fills (a split of the money, not a rule: at the fill it is not known).

**Rows' columns:** $, % of 500 $, largest fall, sum of minuses, trades (positions, not parts), won %, mean win / mean loss, R a trade, Sharpe by days, worst, months; difference to live with its 95 % band by coin-days; fine step (the book) and every contract. New, shared and lost blows, count and $.

**Near misses.** Live's orders never filled: how many came within 0.15 / 0.3 / 0.5 / 0.7 / 1.0 / 1.5 % of the price while the order stood; what paid from there = the lots of the cell that stands that far short, on those blows, split by filled within 50 ms of the blow or later.

**Long's flat stretch (early November - mid December).** First the counts by month and side: sticks, orders sent, filled, never filled within 0.15 / 0.3 / 0.5 / 0.7 / 1.0 %, and what paid. Few orders sent = no grid helps; orders missed by a little = the inner limits show new blows in just those months.

**Takes on the inner parts** (long first): half of each inner part taken at 0.5 / 1.0 / 1.5 / 2.5 % from its own price, the rest by the live exit; from the stored lots and their prints, no new walk.

**Mix row:** the best-explained long setting with the best-explained short one in one deposit. Both picked on these days by me: a candidate at most.

**Second step:** then at most 8 further cells around the best place, one line each written here before they run.

**Attack:** without the three best coins; without 23.10 19:55 - 24.10 01:30; the BABYUSDT lot of 5 June (its loss is not known) out of every row; how much of a gain sits in fills within 1 ms of the order's arrival; the neighbour step's sign; the count of rows read.

**The bar, as an information line:** a row is better than live when its band to live is above zero on both ranges, or it keeps 0.95 of live's $ with the fall or the minuses smaller by a quarter on both. It is not the report's conclusion.

**Prediction** (fine step, before any number of these rows):
- Bounce curve: flat from 1.4 to 2.5 %; 1.0 % under it; 3.0 % fewer trades and fewer $.
- One limit short: -0.15 about live's $; from -0.5 clearly under, on both ranges.
- G1 under live on both ranges. G2 at 0.9 - 1.0 of live's $, its band crossing zero; not above by the bar.
- Beyond the extreme (+) under live.
- Long alone: G2 not above long live; its new blows add a little on every contract, about nothing on the fine step. Short alone: the same, with less added.
- Long's flat stretch: fewer blows against us (rises) are sent in those weeks; the count of orders, not the misses, explains most of it.

## Hand check before any $ (cell 6012: bounce 2 %, 0.5 % short of the extreme; prints of grid 0, October - December)

| blow (1000000BOBUSDT short) | order | what the prints show |
|---|---|---|
| 1790828192222 | 0.015000, extreme 0.01507 (0.46 % short after the tick) | arrives 6 ms after the blow above the market (last 0.01488), rests; the high stays at 0.01499 or under for 181 ms; fills 622 ms later on a print of 0.01502. Live's order at 0.01507 was never filled (`wave`) |
| 1791183848972 | 0.027860, extreme 0.028 (0.50 % short) | the first send was crossed in flight and refused; the second arrives 12 ms after the blow (last print of that ms 0.02597), rests, fills 1 ms later on the way to 0.02868 |

So a `bo` under zero stands, is refused when the price is already past it, and fills only on a print a step beyond it.

## Second step, written before its run (after the first step's $ were read, so picked on seen days)

Best place of the first step: the limit 0.15 % short of the extreme at bounce 2 % (above live on both ranges, long and short). Eight further cells around it, one line each:

| id | bounce | offset | why |
|---|---|---|---|
| 6101 | 2.0 | -0.05 | is the gain a slope from the extreme or a step |
| 6102 | 2.0 | -0.10 | the same; PS-1515's own offset |
| 6103 | 2.0 | -0.20 | between -0.15 and -0.3 |
| 6104 | 1.0 | -0.15 | the far end of the bounce curve |
| 6105 | 1.5 | -0.15 | an earlier send at the best offset |
| 6106 | 1.6 | -0.15 | the bounce with the most $ at the extreme on October - December |
| 6107 | 1.8 | -0.15 | between |
| 6108 | 2.2 | -0.15 | a later send |

And two grids of stored cells, no run of their own: G6 = half at the extreme, half 0.15 % short; G7 = the whole lot 0.15 % short; each with the takes of 0.5 / 1 / 1.5 / 2.5 % on the inner part. Control row of the first step: live plus a second lot at the extreme (`live+0:5$:beside`), what the added size alone does.

## The touch test: does an order at the extreme fill when the price only touches it (plan, written before any of its numbers)

The critic's first text (`docs/research/reviews/tk1125-critic-2026-12-27-bounce-grid.md`, Development 1). Owner: «чтобы если уходило без нас но прям впритик к нам то забирало хотя бы одну лимитку или 2».

**The touched order.** A live order (cell 1504 / 3404, stored `blow-orders.tsv`, four grids, both ranges) that the strict rule did not fill (`wave` / `clock`) although a print stood exactly at its price **after** its arrival: a print of the arrival's own ms is before the arrival, as the engine takes it; the order's end is included.

**Per touched order.**
1. $ traded at exactly that price by the other side's takers between the arrival and the order's end (a short's limit is lifted by buyers, a long's is hit by sellers).
2. The queue: $ resting at that price on our side in the stored book after the last message at or before the arrival (the picture's age named). All of it is ahead of us; what comes later is behind. Level empty: we are first. No book picture at the arrival: not judged.

**Three rules for live's row, one deposit.** strict (as now) · **queue**: a touch fills when the $ traded there after our arrival exceed the queue ahead + our size, at the print that exceeds it · every touch fills, at the first touch.

**Exit, stop and size of a touch fill.** No engine runs: the lot is taken from the near limit's lot on the same blow (0.05 % short, the assembly's pass, stored), which the same stretch of prints has already filled; its exit, its stop and its size, the entry moved to live's price (so the result differs by the price only). The check of this shortcut, printed with the rows: on the blows both fill, how often the two lots end in the same ms, and how far the moved result is from live's own. A touched order with no near lot (a coarse step, where both limits stand at one price) is not judged.

**The near limit under the same rule** (it can only gain fills): its own touched orders are counted the same way; no lot stored carries their exit, so they are priced at the mean of the near limit's new lots and marked as a model.

**Rows.** $ / largest fall / won %, long and short apart, both ranges, fine step and every contract, 4 ms; 8 ms from the same pass (live 3408, near 7108, the orders of the 8 ms cell).

**Reading rule.** The number is **near (strict) less live (queue)**, band by coin-days: the near limit gets no touch fills, live gets the queue's. Above zero on February - July with half or more of the strict gain left: the near limit stands. Above zero with under half left: it stands smaller. Band over zero: the February - July gain is the fill rule's. October - December is read beside it and confirms nothing (PS-1515 read it first). The share of touches not judged is given with both ends (none of them fills / all fill). The queue rule ignores cancellations ahead of us, so it leans against live: the truth lies between the queue row and the every-touch row.

**Prediction** (before any of these numbers): 70 - 80 touches a grid on February - July and under 10 on October - December (the critic's count from the tape); the queue rule passes 40 - 70 % of them, since the tip of a blow trades far above our few hundred $; near less live (queue) on February - July about +500 (+300 .. +700), on October - December within noise.
