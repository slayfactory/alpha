# TK-1125 H-607 / H-608: the size of the bounce, and a small grid of limits around the extreme (В-384)

Owner: «поэкспериментируй с вот этими 2 процентами. попробуй поменять размер от 1 с небольшим шагом» · «попробуй вместо одной лимитки на двух процентах раскидывать сетку маленькую например 03-05-07 со входом заранее чтобы если уходило без нас но прям впритик к нам то забирало хотя бы одну лимитку или 2. В общем поэкспериментируй по разному чтобы сетка была внутри диапазона 2(или сколько выберешь процентов), либо чуть снаружи»

Added before any number: «кстати для того чтобы это протестить я думаю что можно попробовать развести лонг и шорт. глянь как по разному у них выглядят кривые, и возможно как раз вот эта штука - маленькая сетка поможет лонгу брать хотя бы микроприбыли» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии»

**So live is the ruler here, not the thing on trial.** The report opens with the best working variant for long, for short and for both, then why it pays, then one caveat. A row that pays by blows live never fills is a find even when its own $ are smaller: it can stand beside live (as a second order; see the result).

## Result (27.12; every row on seen days, the second step picked after the first $: a candidate, nothing is chosen for live)

Fine step, mean of four grids, one 500 $ deposit a grid. **FJ** = 1 February - 31 July, **OD** = 1 October - 18 December 2026. A difference is to live on the same side, with its 95 % band by coin-days.

**Best variant at the same risk (5 $ a blow): one limit 0.05 % short of the extreme, bounce 2 %. With the fill an exchange would likely give (post-only judged by the quote, live filled on a touch behind the queue), February - July: 2 857 $ / fall 77 against live's 2 013 / 78, +844 [621; 1 079]** (long +310 [163; 462], short +528 [355; 721]; live filled strictly: +888 [657; 1 133]). October - December: 801 against 757, +44 [-28; 121], not told apart.

**One caveat: the engine refuses post-only sends the exchange would take, so the levels of the rows below are not final.** Judged by the quote, live earns 6 % less on FJ and 21 % less on OD, the near limit 8 % and 22 %. About 115 - 120 orders a grid on FJ and 98 - 99 on OD (every contract, 4 ms; 219 / 231 on FJ at 8 ms) that the right rule fills have no stored exit and are left out (the quote's result below).

**And the quote test itself judged only the refusals the engine kept, the last 8 of an order** (live / near: 2 013 / 78 and 2 857 / 77 on FJ, 757 / 53 and 801 / 54 on OD, +844 and +44). A grid, every contract, 4 ms: of the near limit's refusals 427 of 603 were judged on FJ and 330 of 600 on OD; the other 176 (29 %) and 270 (45 %) were judged by no rule, all on 3 orders each, all filled near lots. At 8 ms: 561 of 696 and 292 of 363. Live forgets none. A forgotten send is earlier than the kept ones, at an equal or a worse entry: the error, if there is one, favours the near limit, so +844 and +44 may be high; its $ are not counted. **H-621's numbers replace this test:** there the engine itself refuses by the quote (`t3/tk1125-post-only`), and its lots are the ones to read.

**The rows below are the engine's print rule. The same setting for long and for short, so the mix row is the "both" row.**

| side | range | $ | % of 500 | largest fall | won % | R a trade | less live [95 %] | live: $ / fall / won / R |
|---|---|---|---|---|---|---|---|---|
| both | FJ | 3 095 | 619 | 68 | 57 | 0.50 | +954 [718; 1 214] | 2 141 / 68 / 54 / 0.38 |
| both | OD | 1 033 | 207 | 52 | 57 | 0.49 | +79 [-4; 165] | 954 / 52 / 56 / 0.47 |
| long | FJ | 1 285 | 257 | 68 | 56 | 0.46 | +352 [193; 520] | 933 / 80 / 53 / 0.36 |
| long | OD | 576 | 115 | 29 | 59 | 0.70 | +4 [-28; 33] | 572 / 33 / 59 / 0.71 |
| short | FJ | 1 785 | 357 | 59 | 58 | 0.52 | +593 [413; 792] | 1 192 / 57 / 54 / 0.39 |
| short | OD | 511 | 102 | 55 | 56 | 0.39 | +82 [6; 160] | 429 / 68 / 54 / 0.34 |

Beside OD's +79: PS-1515 read the same days first (0.1 % short, +61 $ [-45; +165], not told apart, without the three best coins -10), so OD is not an independent second range.

Every contract, both sides: FJ 6 766 $ against 5 026 (+1 741 [1 393; 2 110], fall 103 against 123); OD 1 442 against 1 263 (+179 [-16; 381], fall 123 against 143). There 25 - 30 % of the coarser-step orders stand at the extreme itself at 0.05 %; at 0.1 % short the row is 7 069 / 93 (FJ) and 1 532 / 99 (OD) against live's 5 026 / 123 and 1 263 / 143, and on OD a touch that fills live leaves +7 of those +263 $ (the critic's count, `bounce-grid-critic/`).

**With more risk: live stays and a second limit of its own 5 $ stands 0.15 % short of the extreme, one deposit.** **It is a way to take more risk, not a better entry:** the near limit twice makes the same (at 0.05 %: FJ 3 863 / 78 against 3 782 / 70, live + near less near twice -80 [-213; +46]; OD 1 293 / 68 against 1 272 / 69, -21 [-84; +37]; not run at 0.15 %, its lots are deleted). 0.05 - 0.3 % are a plateau (FJ 3 782 - 3 823 $, OD 1 272 - 1 397 $). The control below is the same added size at the extreme itself. 500 $ hold both lots in one blow of five (88 of 432 on OD, 220 of 1 114 two live lots on FJ); in the rest the model gives the room to the first fill and forgets the other resting order.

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

**The fill rule of live.** The model fills live only when a print goes a step beyond its price; an exchange queue sometimes fills it on a touch. Counted from the tape and the stored book (the touch test below), near limit less live, both sides, fine step:

| live's order fills | FJ, 4 ms [95 %] | OD, 4 ms | FJ, 8 ms | OD, 8 ms |
|---|---|---|---|---|
| never on a touch (as above) | +954 [718; 1 214] | +79 [-4; 165] | +539 [310; 780] | +82 [12; 155] |
| on a touch, behind the queue at its price | +910 [677; 1 164] | +77 [-5; 162] | +515 [288; 756] | +82 [12; 155] |
| the same, the queue part that really had to trade (model) | +821 [604; 1 056] | +71 [-9; 155] | +417 [210; 639] | +64 [-1; 130] |
| on every touch | +326 [151; 511] | +49 [-31; 133] | +137 [-51; 336] | +48 [-17; 112] |

**So February - July does not hang on the fill rule at 4 ms: the near limit stays ahead even if the exchange fills live on every touch**, and behind the queue it keeps 95 % of the gain. The two live rows bound the truth. The critic's model before the count: half of the touches +510 .. +640, all +65 .. +325. At 8 ms both rows lose a third or more (FJ live 1 411, near 1 950; OD 521, 602), and the every-touch band reaches zero. Also leaning on the model: a send refused as post-only is sent again; on OD, every contract, 0.1 % short, that is 637 refusals a grid against live's 252, and without the second send OD gives -6 $ (the critic's count).

**Next:** the engine judges post-only by the quote (an engine change and one pass, lots kept), then a real post-only order of the least size at the extreme on real blows (the only true answer to a touch and to a refusal), then days not yet seen.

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

From -0.05 outwards short of the extreme each further step loses; beyond the extreme it falls at every step on FJ and from 0.3 % on OD (0.15 beyond: 976 against 954). The jump is between 0 and -0.05. On February - July most of it is the exact touches (live with every touch filled makes 2 769 of near's 3 095 $); on October - December touches are a small part (29 of 79 $ at 0.05 %, 28 of 193 $ on the new blows at 0.1 %).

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

The near ones are mostly fast (within 50 ms of the blow), the farther ones slower. By month and side: `tables.md`. These counts include the prints of the arrival's own ms, which the engine takes as before the arrival: **touched after the arrival is 73 on FJ (not 86) and 6 on OD (not 19)**, so of the 136 new blows of the 0.05 % limit on FJ 73 at most are exact touches.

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
| $ of fills in the first 1 ms after arrival | 572 | 342 | 534 | 484 |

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

1. Real orders: a post-only order of the least size at the extreme, marked filled / touched / left. It is the one true answer to the touch question.
2. The 0.05 % limit on days not yet seen.
3. Speed: 4 against 8 ms is a third of either row's $; the robot's own flight decides which column above is its own.
4. Every contract at 0.1 % short (the page's largest $), with its own touch test.
5. A common stop for G2 / G5.

### Files

`bounce-grid/tables.md` (every row: fall, minuses, trades, win / loss, R, Sharpe, worst, new / shared / lost, months in the TSVs; surfaces; beside; takes; near misses) · `bounce-grid/{fj,oct,fj2,oct2}/*.tsv` · `bounce-grid/touch/` (rows from the assembly's lots, the touch counts, the three rules, every touched order at 4 ms) · server side `tools/p42/tk1125/bounce-grid/{srv.sh,read.sh,second.txt,tables.py,touch.sh,asm.sh}` · reader `looks/src/bgrid/`.

The February - July lots of the two first passes are deleted (they were in `/dev/shm`): the 0.15 % rows cannot be recounted by lots. Kept, gzipped: live (1504, 3404, 3408) and 0.05 % short at 4 and 8 ms (7101, 7108), both ranges, `/data/tk1125/bounce-grid/lots/{fj,oct}` on the server (30 MB).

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

## The touch test: result (27.12; reading rule above)

Lots of the assembly's engine pass (live 3404 / 3408, near 7101 / 7108), walked here; no engine run of this task. Gates: live 2 141.191 $ / 1 119.75 / 68.059 and 954.358 $ / 406.25 / 52.408; the walk rows of 1504 and 3404 equal the stored look's on both ranges (but the book's age column).

**The touched orders, a grid (4 ms).**

| | FJ fine | FJ every | OD fine | OD every |
|---|---|---|---|---|
| touched after the arrival | 72.75 | 295.75 | 6 | 85.5 |
| with a book picture | 69.75 | 287 | 5 | 84.5 |
| level empty at the arrival | 2.25 | 32.75 | 0 | 12.75 |
| filled behind the queue | 5.25 | 49.25 | 1 | 12.75 |
| the same, the planned rule | 3.25 | 39.25 | 1 | 9.75 |
| model (survived queue) | 15.4 | 81.4 | 2.1 | 25.2 |
| median $ traded at the tip by the other side | 2 058 | 880 | 1 880 | 374 |
| median $ ahead of us | 6 872 | 3 599 | 16 191 | 1 141 |
| median age of the picture, ms | 18 | 35 | 6 | 22 |

Against our 300 $ the takers hit the tip for many times more, **and the queue ahead is larger still**: the price stops at the tip where something stands.

**Long and short apart, near less live, 4 ms:** FJ long +352 / +340 / +128 [5; 255], short +593 / +561 / +197 [62; 342] (strict / queue / every touch); OD long +4 / +4 / +0.5, short +82 / +80 / +56 [-16; 133]. Every contract, both sides: FJ +1 741 / +1 555 / +384 [127; 641], OD +179 / +198 / +65 [-71; 220]. All rows with $ / fall / won: `bounce-grid/touch/*-three.tsv`.

**The near limit under the same rule** (it can only gain). On the fine step its own price is merely touched once a grid (an empty level, no fill): nothing to add. Every contract: where the two limits are one price a touch is the same for both, and the rows leave it out of both, so the difference does not move; at a price of its own the near limit is touched 95 (FJ) and 32 (OD) times a grid, of which 31 and 6 pass the queue (planned rule) - at the mean of its new fine-step lots about +260 and +35 $ to the near side (model).

**Checks of the method.**
- The exit taken from the near lot: on the blows both fill, the two lots end within 1 ms in 93 %; live's own $ 4 966 against 4 767 by the near lot's exit on FJ, 1 359 against 1 358 on OD (four grids, every contract). The touch fills of the live rows are valued a few per cent low at most.
- The queue rule on sure fills (the price passed beyond the order; grid 0, fine step, FJ 1 099 with a picture): the median share of the queue that traded at the price before it passed is 1.00, so most of what stands there does not just leave. With our 300 $ on top the rule says «filled» for 178 only: a level the price jumps through holds no more than what rests on it, so this check cannot judge the last step.
- The model row takes each touched order's queue times the shares of the sure fills of the same age (to 50 ms, to 1 s, later). The share is an upper bound of what had to trade before us, so the model leans against live.
- Not judged (no book picture): 3 of 73 touches a grid on FJ, 1 of 6 on OD; the queue rows count them as not filled, the every-touch row as filled.
- Both queue rows see no cancellation ahead of us and no order added between the picture and our arrival.

**Against the prediction:** touched 73 and 6 (said 70 - 80 and under 10); the queue passes 8 %, not 40 - 70 %; near less live (queue) +910 on FJ, not +500 (+300 .. +700); OD within noise as said. By the reading rule the near limit stands (above zero, 95 % of the strict gain left).

**Deviations from the plan.** The queue is less what traded at the price between the book picture and our arrival (the planned rule, the picture's $ as they are, is its own row: +937 on FJ). The model row and the check on sure fills were added after the first counts.

## The quote at the arrival: is a post-only send refused by what the print does not say (rule and reading, written before its numbers)

Owner: «не забывай проверять себя в спеке на хуйню» · «чтобы если уходило без нас но прям впритик к нам то забирало хотя бы одну лимитку или 2». The model refuses a post-only send when the last print before its arrival is beyond the order's price; the exchange refuses it when the other side's **best quote** crosses or equals it. The near limit stands on the side the price has just left by 2 %; this asks whether its sends would really rest.

**Sends judged.** Every send of live's order (3404 / 3408) and of the 0.05 % one (7101 / 7108) in the assembly's pass, 4 and 8 ms, both ranges, fine step and every contract: the final one and every refused one the engine stored. The 0.1 % limit has no stored run on these terms (the assembly's pass does not walk it): its refusals are counted on the 0.05 % order's own sends re-priced to 0.1 %, marked derived, with no $ rows.

**The quote.** The stored book's best price of the other side after the last message at or before the arrival, then corrected by the prints since it, the arrival's own ms included: a print under a bid (over an offer) has cleared that level. Refused = the corrected best crosses or equals our price. No picture: the print decides, as now, and the send is counted as not judged. The picture's age is given (half, 90 %).

**When the quote decides.** The first stored send the quote passes is the one that rests. The stored final one: nothing changes. An earlier one (the print had refused it): filled by the first print a step beyond it. None: the engine's resend is replayed on the prints - the robot learns of the refusal one flight later and sends again at once if the 2 % bounce still stands, at the next bounce if a new extreme came - and judged the same way. **No engine runs:** a moved fill keeps the stored lot's exit, stop and size, the entry moved to its price; no fill before that exit = the lot is lost. An order with no stored lot that would now fill has no exit: counted, left out.

**Rows.** Live and the 0.05 % limit, each one 500 $ deposit dealt again: $ / fall / won, long and short apart, near less live with its band by coin-days: strict and behind the queue (the touch test's fills, only where the quote lets the order stand). The new blows (those live never fills) that go away. **Taker fills:** the near limit's stored fills whose arrival the quote crosses - their count and $.

**Reading rule.** The number is **near less live, both judged by the quote**, February - July at 4 ms, behind the queue and strict. Above zero with half or more of the print rule's gain (+910 / +954) left: the near limit stands. Above zero with under half: it stands smaller. Band over zero: the gain was the print rule's. October - December and 8 ms are read beside it.

**Prediction:** the quote refuses the near limit's sends about as often as the print does (between half and twice), since both need the price back at the order within a flight; near less live (queue) on February - July stays at +700 .. +950; taker fills under 5 % of the near limit's lots.

## The quote at the arrival: result (27.12; reading rule above)

**The print rule refuses sends the exchange would take.** Where the book has a picture, the quote overturns 92 - 100 % of the print's refusals. A print beyond our price before the arrival was almost always a taker on our own side (a buyer lifting offers at our sell's price or over it), which says nothing about the best bid. It is not the picture's age: with pictures 0 - 2 ms old, of live's sends the print refused the quote refuses 0 of 18 (FJ) and 1 of 21 (OD), every contract.

**Sends, a grid, fine step, both sides.** "By the quote" counts sends with a picture; without one the print decides.

| | sends | refused by the print | by the quote | by either | no picture |
|---|---|---|---|---|---|
| FJ live, 4 ms | 2 536 | 119 | 0 | 119 | 55 |
| FJ near | 2 584 | 168 | 4 | 168 | 64 |
| OD live | 999.5 | 120 | 1 | 120 | 4 |
| OD near | 1 019.5 | 139 | 10 | 139 | 4 |
| FJ live, 8 ms | 2 568 | 154 | 0 | 154 | 52 |
| FJ near | 2 612 | 200 | 2 | 200 | 62 |
| OD live | 978.5 | 100 | 3 | 102 | 4 |
| OD near | 994.5 | 115 | 10 | 116 | 4 |

Every contract, 4 ms, by print / by quote: FJ live 317 / 0, near 427 / 12; OD live 256 / 1, near 330 / 18. The 0.1 % limit (derived, no $): fine step FJ 173 / 4, OD 142 / 10.

**These rows count the kept refusals only.** The engine counted 603 (FJ) and 600 (OD) for the near limit against the 427 and 330 here; live's 317 and 256 are all kept (`blow.rs` `DROPS_KEPT` = 8). The fine-step rows of the table above are short by the same rule; by how much for them alone is not counted. The reader now prints the count (`forgotten`, `orders_cut` in `sends.tsv`, a line in `said.txt`); the stored tables are from before it.

**Age of the pictures used** (all judged sends): half 23 ms and 90 % 229 ms on FJ, 17 and 74 on OD; 22 / 208 and 16 / 71 at 8 ms. Each is corrected by the prints since it.

**Money, fine step, both sides, near limit less live [95 % by coin-days].**

| | FJ, 4 ms | OD, 4 ms | FJ, 8 ms | OD, 8 ms |
|---|---|---|---|---|
| print rule, live strict | +954 [718; 1 214] | +79 [-4; 165] | +539 [310; 780] | +82 [12; 155] |
| print rule, live behind the queue | +910 [677; 1 164] | +77 [-5; 162] | +515 [288; 756] | +82 [12; 155] |
| quote, live strict | +888 [657; 1 133] | +45 [-27; 123] | +563 [371; 775] | +34 [-29; 97] |
| **quote, live behind the queue** | **+844 [621; 1 079]** | **+44 [-28; 121]** | **+539 [349; 749]** | **+34 [-29; 97]** |
| live $ / fall (quote, queue) | 2 013 / 78 | 757 / 53 | 1 196 / 104 | 367 / 74 |
| near $ / fall (quote) | 2 857 / 77 | 801 / 54 | 1 735 / 110 | 401 / 66 |
| live / near $ under the print rule, strict | 2 141 / 3 095 | 954 / 1 033 | 1 411 / 1 950 | 521 / 602 |
| long: live → near, difference (quote, queue) | 868 → 1 178, +310 [163; 462] | 483 → 488, +5 [-27; 35] | 459 → 672, +213 [80; 354] | 283 → 298, +15 [-20; 47] |
| short, the same | 1 126 → 1 654, +528 [355; 721] | 321 → 367, +46 [-21; 115] | 728 → 1 056, +327 [171; 500] | 131 → 157, +26 [-32; 86] |
| every contract, both: live / near, difference | 4 664 / 6 177, +1 513 [1 192; 1 839] | 807 / 920, +113 [-47; 276] | 1 589 / 2 575, +986 [709; 1 273] | 354 / 506, +152 [15; 308] |

Won, FJ 4 ms: live 53 %, near 57 %; OD 53 and 54. By the reading rule **the near limit stands**: above zero with 93 % of the print rule's gain left, both behind the queue and strict. October - December stays within noise.

**Why the levels fall.** An earlier send the print had refused now rests, at an extreme no further than the stored one: its entry is no better, and its exit is the stored lot's. Fine near lots moved so: 82 of 1 254 (FJ), 58 of 431 (OD). It touches live the same way, so the difference holds far better than the levels.

**New blows** (those live never fills): 133.5 a grid on FJ (+1 134 $), 20.75 on OD (+125 $); **none goes away** in any of the four readings.

**Taker fills** (near's stored fills whose arrival the quote crosses): none at 4 ms on both ranges and none on FJ at 8 ms; OD at 8 ms one a grid, 9.6 $. No touch fill stands on a send the quote refuses.

**What the rows cannot say.**
- The near rows judge kept refusals only (above): 3 orders a grid are judged from their ninth-last refusal on, not from their first.
- Orders with no stored lot that an earlier send now fills take the other limit's exit where it filled the same blow (a grid, every contract: live / near 10 / 19 on FJ 4 ms, 7 / 5 on OD); the rest have no exit and are left out: 115 / 120 (FJ 4), 98 / 99 (OD 4), 219 / 231 (FJ 8), 98 / 99 (OD 8).
- No engine ran: a moved fill keeps the stored exit and stop, though the engine might have stopped a lower entry earlier.
- The book's timestamps are the vendor's; a send without a picture is judged by the print.
- A second correction of the picture (a level a later print's taker hit is there) barely moves the difference: +840 (FJ 4), +48 (OD 4), behind the queue.

**Against the prediction:** the quote refuses 2 - 10 % of what the print does on the near limit, not half to twice as many (wrong); near less live behind the queue +844, inside +700 .. +950; taker fills 0, under 5 %.

**The same rule sits under other rows.** The print test of post-only is the engine's (`src/wickentry/blow.rs` `flight_fill`), so every П-42 reading made with it carries these false refusals.

**Deviations.** The borrowed exit, the second correction and the age split were added to the plan's rows. OD was read by the build of `e30edf561`, FJ by `5c2130c3d` (the same rule, less memory after FJ ran out of 12 GB); OD asks a missing arrival at most twice.

Tables: `bounce-grid/quote/quote{4,8}-{fj,oct}-{money,sends,age,near-quote,near-seen}.tsv`, `-said.txt`; reader `looks/src/bgrid/quote.rs`, run `tools/p42/tk1125/bounce-grid/quote.sh`.
