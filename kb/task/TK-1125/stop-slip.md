# TK-1125 H-609: the loss beyond the planned stop

Owner: «поищи как  бороться с такими пидорасами как сирен. там же буквально случайные 63 сделки на фев-июль. Как бы суммарно плюс но просадку давало» (В-385)

Stored lots of live (cell 3404, one clock, 4 ms), the tick store read only around our sends and fills, the warm books, no engine run. Backtest, not live fills. $ and %, hours GMT+4.

## What came out (27.12, backtest; candidates, the days are seen)

**Best working variant: the risk set plus a limit at the stop (100 ms, then market).** At live's largest fall:

| row | Feb - Jul: $ / fall, at live's fall (68 $) | Oct - Dec: $ / fall, at live's fall (52 $) |
|---|---|---|
| live | 2 141 / 68 -> 2 141 | 954 / 52 -> 954 |
| limit at stop 100 ms (the named lever) | 2 196 / 61 -> **2 480** | 1 037 / 53 -> **1 031** |
| risk set | 2 012 / 53 -> 2 577 | 905 / 25 -> 1 543 |
| risk set + limit at stop | 2 054 / 50 -> **2 789** | 959 / 22 -> **1 650** |

The best row minus live, $ (bands by 3-day blocks; by coins):

| | Feb - Jul | Oct - Dec |
|---|---|---|
| at live's fall | +647 [343; 967]; [274; 1 079] | +696 [455; 955]; [340; 1 109] |
| the same without its 3 best coins | +383 [128; 658] | +395 [216; 585] |
| as is | -88 [-405; 230], fall -18 $ | +5 [-145; 152], fall -30 $ |

As is it does not earn more money than live: it earns the same with a smaller fall, and the gain is what that fall buys in size.

**Why it pays.** At the crossing the price is mostly a one-sided tooth: a market sale walks an emptied book (-642 $ Feb - Jul, -319 $ Oct - Dec), while the 4 ms on the way give money back (+920 / +332 $). A limit at the stop takes what stands there and waits inside the empty spread for the other side's takers. The risk set cuts the fall by size and fewer trades; the limit adds +212 / +107 $ on top of it at the same fall.

**The caveat that changes the decision.** As is (not at the fall) the named lever adds +55 $ Feb - Jul (band [-31; 144], not told apart) and +83 $ Oct - Dec ([41; 124]). On Feb - Jul the gain at live's fall comes mostly from the fall (68 -> 61), a path number. And these are backtest fills: the limit counts only takers strictly beyond it, for no more $ than printed.

**The named lever by the reading rule: pays** (both ranges, all, long and short).
- At live's fall, limit minus live: Feb - Jul +339 $ [219; 459] by 3-day blocks, [230; 463] by coins; without its 3 best coins +261 $. Oct - Dec +77 $ [35; 119]; without 3 coins +37 $ [-1; 81] (not told apart); without the 2 episodes +58 $.
- Every contract: 5 026 -> 5 681 $ at live's fall Feb - Jul, 1 262 -> 1 641 $ Oct - Dec.
- Worst lot unchanged on Feb - Jul (-23.7 $), -19.8 against -17.4 $ on Oct - Dec. Worst adverse excursion 7.93 against 7.73 % (Oct - Dec 7.03, unchanged).
- Calibration: the walk's sale at 4 ms differs from the stored one on 37 of 5 979 stopped lots Feb - Jul (+46 $ over four grids) and 39 of 2 724 Oct - Dec (+25 $). The X = 0 row returns the stored $.

**Waits and offsets** (at live's fall, Feb - Jul / Oct - Dec):
- 20 ms 2 149 / 1 035; 100 ms 2 480 / 1 031; 500 ms 2 490 / 1 019. At 500 ms the worst lot on Oct - Dec is -34 $ and the excursion 9.7 %: that is holding a loser.
- 2 s: **not counted**. The books reach 2 s past the trigger for 857 of 5 983 and 592 of 2 724 stopped lots only.
- Limit nearer to us: 0.25 % 2 645 / 1 074 (best on Feb - Jul, picked after the numbers); 0.5 % 2 083 / 1 087 and 1 % 2 101 / 1 124 lose on Feb - Jul.
- Limit farther from us: 0.25 - 1 % 2 225 - 2 453 / 983 - 1 005.
- **By the spread at the crossing** (narrow - market at once, wide - limit; border 0.30 %): 2 226 / 973. It pays less than the clock: the narrow-spread lots gain from the limit too.

**The other levers: none pays.**
- **Size by a mark known at the send** (8 marks): at live's fall 2 087 - 2 166 against 2 141 on Feb - Jul, 952 - 988 against 954 on Oct - Dec. The named G: 2 131 / 952.
- **Resting stop at the exchange** (no 4 ms): next print 1 651 / 1 200, ceiling 1 305 / 998. As is it makes 2 342 $ Feb - Jul, but the fall is 117 against 68 and the worst lot -52 $: it sells the bottom of the tooth.
- **Leave at half the stop on a jumping print**: 2 061 / 932.

**The slip itself** (stopped lots, four grids / 4, fine step; negative = lost beyond the stop):

| | net | jump | 4 ms way | book walk | loss beyond 5 $ |
|---|---|---|---|---|---|
| Feb - Jul (533 lots) | +252 $ | -27 | +920 | -642 | -523 |
| Oct - Dec (187 lots) | -12 $ | -25 | +332 | -319 | -240 |

- On average the stop is not where money is lost beyond the plan; the loss beyond 5 $ is a tail.
- Stops within 4 ms of the fill leave better than the stop (+276 $ Feb - Jul); stops 0.1 s and later leave worse (-150 $).
- **The thesis is dead**: the jump is the smallest part (-0.02 % Feb - Jul). Book behind the stop orders it the same way on both ranges, but sizing by it does not beat live.
- My predictions that failed: the jump the largest part, G ordering it, the resting stop paying.

**SIRENUSDT** (Feb - Jul; no lot Oct - Dec), $ / its own fall:

| live | limit 100 ms | limit 0.25 % nearer | risk set | risk set + limit |
|---|---|---|---|---|
| +6 / 79 | +24 / 64 | +45 / 52 | +71 / 39 | **+84 / 29** |

Its slip: jump -1 $, way +74 $, book -103 $. Resting stop on it: -29 $ / 121.

Not checked: the limit's fill against live's own orders; queue ahead of us inside the spread (takers strictly beyond only); a second reader.

Tables: `stop-slip/{seen,new}/` (`slip.tsv`, `marks.tsv`, `levers.tsv`, `attack.tsv`, `calibration.tsv`).

## Written before any new number

**Known before this page** (the coordinator's quick count, one grid of the site's book; not blind): loss beyond 5 $ in all 510 $ February - July, 310 $ October - December; 20 + 20 trades with 5 $ and more over make 190 + 202 $ of it. No minus over 5 $ (a ceiling, not a rule): 2 223 $ / fall 68 -> 2 733 / 42 and 976 / 109 -> 1 287 / 41; with the risk set 2 027 / 53 -> 2 247 / 28 and 919 / 32 -> 1 023 / 16. SIRENUSDT 93 trades +19 $, 12 of its 60 minuses over 7.5 $; with the risk set 63 trades +81 $, its own fall 78 -> 29. A cap of trades a coin, the coin's past money and past slips do not carry on both ranges and are not tried again; without SIRENUSDT the fall stays (67.6).

**Thesis.** See: the price passes the stop in one jump, so the lot loses more than planned. Do: size by the whole likely loss (stop + expected jump), not by the stop alone; or leave in a way that does not wait 4 ms. Why: the jump is a property of the emptied book of this stick and is seen before the send. **False if** no mark known at the send orders the jump the same way on both ranges, and no lever beats live at live's fall on both.

**1. The slip.** For every stopped lot (four grids / 4, fine step and every contract) the net of the lot less the net it would have had at the stop price, split into three parts that add up:
- **jump**: from the stop price to the first print at or beyond it after the fill;
- **way**: from that print to the engine's exit price (4 ms later; a stop crossed before we knew of the fill is here too);
- **book**: the stored walk of our size through the book less the engine's exit price.
In % of price and in $. By coin (SIRENUSDT, RAVEUSDT, POWERUSDT, IRYSUSDT, AGTUSDT beside all), side, ms from the fill to the stop, stop width.

**2. Marks known at the send**, terciles with borders from October - December carried to February - July:
- **G (named)**: the widest step between two neighbour prints of this stick (from 1 s before the 5 % print to the bounce), % of price;
- R: the largest return step inside one millisecond; BS: $ in the book from the extreme to our stop; BB: $ in the next stop's width behind the stop (warm books where they exist); turns (0.5 %, 100 ms); stick size; stop width; minutes since the coin's last blow with an order.

**3. Levers**, raw and at live's fall (every size times one factor, the deposit dealt again):
- **e (NAMED, added on the owner's word «а реально че стоп то выше», before any number of this page's code)**: at the crossing of the stop send a LIMIT at the stop price (at arrival, 4 ms later, it takes whatever stands better, as the stored exit does; the rest waits inside the emptied spread and is filled only by the other side's takers strictly beyond it, for no more $ than printed after the arrival); not filled in X ms - the market order, 4 ms more on the way. X = 20 / **100** / 500 / 2 000 ms; beside, the limit 0.25 / 0.5 / 1 % nearer to us. The late market order is priced by the same book walk as the stored exits (a print-only price is too kind: -1 487 against -1 880 $ at the same moment), with a calibration line: X = 0 must return the stored $. Every row shows its worst lot and adverse excursion; X of 2 s and more is holding a loser and is said so.
- **e-spread**: the same with no clock: the spread at the crossing narrow - the market order at once, wide - the limit (stored quotes where they exist; the border is the upper tercile of the spread on October - December).
- **a (by G)**: size = 5 $ / (stop + fee + the mean jump of G's tercile on October - December); the other marks beside;
- **b**: a stop resting at the exchange: filled at the first print at or beyond the stop (ceiling), at the next print after it (honest); the stored book cost of the lot's exit is added to both, no 4 ms;
- **c**: leave when half the stop is crossed by a print that jumped more than x (x = the upper tercile of that jump on October - December): the price is the first print 4 ms later, the lot's stored book cost added;
- **d**: each on top of the risk set (life 1 s, size by the book, take on half at 2.5 %);
- **4.** SIRENUSDT alone under every lever: trades, $, its own fall; and the whole book.

**Reading rule.** A lever **pays** when at live's fall its $ are above live's on both ranges, fine step, all sides. Live is the ruler, not the thing on trial.

Known before this (the coordinator's quick count, one grid, prints only, not blind): 274 of 525 stops leave worse than the stop by 0.01 % and more (stored -1 880 $); 5 ms after the exit the price is back on our side of the stop in 59 % of the stops, 5 s after in 70 %; at the stop price 100 ms: 75 % filled, about +170 $ and fall 68 -> ~54; 500 ms: 84 %, ~+190 $, fall ~50.

**Prediction (a guess).** The way and the book are each a smaller part than the jump; G orders the jump on both ranges; lever a lowers $ and fall alike and does not clearly beat live at live's fall; b (ceiling) does, its honest version less.
