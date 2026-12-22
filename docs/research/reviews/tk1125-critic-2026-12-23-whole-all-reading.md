# TK-1125 critic: the reading of the `whole` robot on every contract (23.12.2026)

Object: `kb/task/TK-1125/all-coins.md` on `t3/tk1125-all-coins` @ a127690a7, protocols PS-1504 - PS-1507. My own reader over the raw walk (`/data/tk1125/all-coins/walk.tsv`, cell 1504; list = cell 504 of `/data/tk1125/line-wait/walk.tsv`), the orders of the runs and the tape: `/data/tk1125/critic-high/src/wal.rs`, `walmore.rs`, outputs `wal*.txt` beside them. 1 Oct - 18 Dec 2026, seen days, LYNUSDT out, four grids, one 500 $ deposit, bands by 3-day blocks, 4 000 draws.

**Verdict: FIX, 8 edits (§ 8). The sum stands: 1 351 $ [790..1937] in my count, 1 360 in the note. The word «all contracts are better» does not stand firmly: it is met by 4 $, and it is lost as soon as the robot cannot refuse a fill. The better reading of the same run is the price step: contracts with a step under 0.01 % of the price make 74 % of the money with 35 % of the trades and a drawdown of 42 $ in place of 156.**

Scope vs owner words: «проверь еще с ебаным шагом цены монеты» - § 4, the note's border of 0.05 % hides the answer; «500 одна лимитка» - § 2 and § 5; «почему худшая сделка такая большая. очень много 5.6%» - § 6; «и в случае с быстрым вариантом у тебя попадаются стопы в 5%?» - § 6; «меня че напрягает что ноябрь декабрь мелкий процент» - § 1.
Speed first: 5 271 lots on the tape in 50 s on 3 cores, every other count in seconds from stored tables; no engine run, no lock; two public requests for the exchange's limits.
Drop basis: 8 conditions, 8 checked as detectors, 0 only label (price of the exit, best coin, resting orders, $ beyond, step, volume, size of the lot, delay).
False positive: the border of 0.01 % was found here after about 20 groupings of one sample; its gap is 4.5 SE, so chance alone is unlikely (model), but the days are the same.
False negative: if all contracts really make 450 $ more than the list, its first condition sees it in 52 % of such samples (model, 2.8 SE 630 $).

## 1. The recount and the word of MAIN

| exit price | all | the list | difference | without BTWUSDT |
|---|---|---|---|---|
| last print | 1 524 | 658 | +866 [422..1297] | +637 [198..1074] |
| our own side | 1 351 [790..1937] | 609 | +742 [300..1192] | +515 [76..958] |
| **first book after (the rule's)** | 1 352 [770..1963] | 670 | **+682 [250..1125]** | **+436 [7..879]** |
| worst of the three, lot by lot | 827 [243..1442] | 494 | +334 [-95..768] | +119 [-320..562] |

- **The second condition is a coin toss.** Twenty other seeds of 20 000 draws put the lower edge between -11 and +5 $. Blocks that start a day later: -172 and -12; blocks of two days: +10 and -93. By the letter the word is met, by 4 of 448 $.
- For it: taking out the best coin after seeing it always pushes down. Against it: five coins carry 552 of the 682 $; 102 of 198 coins are above zero.
- Months, all contracts, our own side: October +772 [497..1079], November +390 [62..805], December +189 [-43..415]. At the worst of three December makes +3.

## 2. The deposit: a resting order cannot be refused
The model lets every order rest and refuses the FILL when the 500 $ are taken. The exchange does not do that. 3 305 orders a grid are sent, 1 318 are filled; an order rests 3.3 s (median).

| what the robot does | all, own side | difference to the list, first book after | without BTWUSDT |
|---|---|---|---|
| the note: a fill is refused | 1 351 | +682 [250..1125] | +436 [7..879] |
| **orders rest side by side, a fill without room takes the others back in 4 ms, none is sent while there is no room** | **1 232 [639..1838]** | **+581 [150..1014]** | **+338 [-101..778]** |
| a resting order holds its $ too (no borrowed margin) | 1 137 [530..1742] | +442 [-35..890] | +215 [-275..681] |
| the same at the worst of three | 632 [-21..1270] | +140 [-360..601] (worst of three) | -56 |

- The second row is the robot that can be built. The money stays; the word is lost. December falls from +189 to +68.
- It needs margin for more than 500 $: at most 22 orders rest at once, 4 743 $ (13 Oct, 15:20 UTC). If the others are not taken back, 20 lots of 5 989 $ would have been open on 4 Dec at 22:47 UTC.
- Taking back in 20 - 100 ms costs nothing more: 1 255 $, over 500 $ once a grid, 592 $ at most. A whole second: ten times, up to 963 $.

## 3. Fills and exits
- Each lot cut to the $ beyond our price in the ms of the fill: 1 335 [794..1897]; to a quarter of it at the worst of three: 667 [149..1200].
- The worst of three, lot by lot, is 827 [243..1442]; the coordinator's 840 [207..1491] is right. With the cut as well: 848 [308..1417].
- It is a strict floor, not the expected value. The next prints of our own side after the exit take the whole lot within 1 s in 94.5 % and would pay 2 028 $ [1360..2732]. So the honest range is 830 to 2 030, with 1 350 in the middle.
- Volume of the 24 h before the trade under 5 M$: 152 trades, -39 $ [-264..188], the exit is not taken within 1 s in 13 % (1 % at 70 M$ and more). Our size is not covered in 37 %.
- 70 - 850 M$ by the same 24 h: +0.20 $ a trade against the rest [-0.74..+1.23]. «Not told apart» stands.

## 4. The price step: the note's border hides it
Step of the engine's own table over the price, 4 ms, the granted book:

| step, % of the price | trades | $ | $ a trade | at the worst of three | 2 ms / 8 ms | Oct / Nov / Dec |
|---|---|---|---|---|---|---|
| under 0.005 | 190 | 547 | **+2.87** | +2.40 | +3.42 / +1.83 | 354 / 157 / 36 |
| 0.005 - 0.01 | 203 | 456 | **+2.24** | +1.78 | +3.26 / +1.48 | 276 / 120 / 60 |
| 0.01 - 0.02 | 245 | 113 | +0.46 | +0.11 | +1.73 / +0.58 | 35 / 80 / -2 |
| 0.02 - 0.05 | 298 | 267 | +0.90 | +0.35 | +1.67 / +0.54 | 148 / 84 / 35 |
| 0.05 and more | 202 | -32 | -0.16 | -0.60 | +0.50 / +0.07 | -41 / -52 / 61 |

- **Under 0.01 % less the rest: +2.08 $ a trade [+1.19..+2.98]**; at the worst of three +2.07 [1.11..3.02]; at 2 ms +1.96, at 8 ms +1.22, all bands above zero.
- **Other blows, 4 - 5 %, not used to find it:** +1.17 [-0.24..+2.55], the same sign, not proven.
- **Only these contracts, own deposit:** 1 031 $ [615..1487], 402 trades, won 57 %, win / loss 1.55, drawdown 42, worst -17.5, 645 / 277 / 108 by month. At the worst of three 831 [415..1285]: the same $ as all contracts (827) with a drawdown of 57 against 209.
- **It fits the deposit:** 868 orders a grid in place of 3 305. With every resting order holding its $ it still makes 1 025 [639..1438]. Less the list: +422 [125..709], at the worst of three +337 [25..640].
- 53 coins, 39 above zero; without BTWUSDT 791, without the best five 450. The rest, 175 coins: 349 $, without the best five -25.
- On the list too: fine step 471 $ on 166 trades, coarser 162 $ on 200.
- Why (guess): a fine step leaves empty prices in the book, a blow runs through them and comes back; with a coarse step we stand at a price where many stand.

## 5. The whole market at once
- **Worst minute -50 $** (13 Oct, 15:20 UTC, 10 lots), worst hour -73 $ (5 Dec, 06:00, 13 lots), worst day -94 $ or 19 % of the deposit (5 Dec, 38 lots).
- Seven minutes hold 68 trades a grid and make +53 $; 928 quiet minutes hold 921 trades and make 1 287 $. The bursts are not where the money is.
- In those minutes 4 ms must hold under load: 50 437 prints in the busiest second (13 Oct), 798 049 in one minute (4 Dec), up to 902 in 4 ms over 522 coins. 8 ms makes 882 $ in place of 1 351, 2 ms 2 565.

## 6. The losses over 5 % of the deposit
Two in 79 days: AIOTUSDT short, 13 Oct 15:20 UTC, -31.5 $, and BULLAUSDT long, 15 Nov 01:22 UTC, -25.9 $.
- **It is not a slow stop.** Our order is filled by the first prints of the next push and the stop is touched in the same 4 ms. AIOT: stop 1.3 % away, out 8.7 % away. At the first book after they are -18.7 and -17.3: a third of the loss or more is the choice of the price.
- In the mean stops do not slip: 311 are worse than their price (-643 $), 252 are better (+635 $). The big ones cost: 36 losses over 10 $ a grid make -492 $, a sixth of all losses.
- **A smaller lot does not help the ratio:** half the size gives 696 $, worst -15.7, drawdown 78, win / loss 1.50 as before. The fine step has none of them: worst -17.5 (3.5 %).
- **The fast variant (2 ms): none over 25 $,** worst -24.8; over 15 $ 4 a grid (7 at 4 ms).

## 7. What must be true live
| | state |
|---|---|
| **a market exit far from the mark price** | **not checked.** The exchange fills a market order only within a bound of the mark price (15 % on most contracts, 3 - 10 % on others). If the mark does not follow the blow, 31 exits a grid, 27 of them stops, lie beyond it: the position stays open. They make -131 $ in the count |
| orders | fits: limit 300 in 10 s and 1 200 a minute; our most is 30 in a second, 151 in a minute |
| smallest order | fits: 5 $ on 511 of 517 contracts; one lot a grid is under 5 $, 11 under 20 $ |
| funding | fits: no lot lives over a full hour mark; median 6 s, longest 58 s |
| new contracts | not in the sample: 2 of 504 began after 30 September. Nothing is known about first days |
| streams | the number is no problem, the load of the bursts (§ 5) is; not measured |

## 8. Edits
1. Results, MAIN → "«All contracts are better» by the letter of the rule: without BTWUSDT the lower edge is +4 $, and other seeds put it between -11 and +5. Read it as: more money (+694 [257..1150]), at the border of the second condition."
2. MAIN, add → "The model refuses a fill when the deposit is full; the exchange does not. A robot that takes the other orders back 4 ms after a fill makes 1 232 $ [639..1838], +581 [150..1014] over the list at `after`, without BTWUSDT +338 [-101..778]: the word is not met."
3. The books, add → "At the worst of the three prices lot by lot 827 $ [243..1442], December +3; sold into our side's next prints 2 028. The sum is known as 830 to 2 030 $."
4. Rows, price step, add → "Under 0.01 %: 393 trades, +2.55 $ a trade; the rest 746 trades, +0.47; difference +2.08 [1.19..2.98]. Own deposit 1 031 $ [615..1487], drawdown 42. The border was found after the sums: a candidate."
5. New row, bursts → "At most 22 orders rest at once (4 743 $); worst minute -50 $, worst day -94 $ (19 % of the deposit)."
6. New row, big losses → "Two trades lose more than 25 $, both filled and stopped within 4 ms by one push; at `after` -18.7 and -17.3. At 2 ms none. Half the lot halves the money too, win / loss stays 1.50."
7. «One trade the owner can open» → add "Its loss is between -7.1 and -25.9 $ by the price taken."
8. Not checked, add → "The exchange's bound on market orders against the mark price (31 exits a grid could be refused); contracts in their first days; the reader's delay at 50 000 prints a second."

## Development
1. **Best working variant:** `whole` on all contracts with a price step under 0.01 % of the price: 1 031 $ [615..1487], 402 trades, drawdown 42, win / loss 1.55 (the bar of `В-369` is 1.5; at the worst of three 1.41). It holds on one 500 $ deposit even if resting orders keep their margin. Put it on the site beside «all contracts», marked «border found on these days».
2. **Register it before the next days:** MAIN = under 0.01 % less the rest, $ a trade, own side, counted forward from 19 December. At about 5 trades a day against 9.5 a gap of 2 $ is seen in some 5 weeks with a chance of 80 % (model).
3. **Speed is the larger lever:** 2 ms makes 1 524 $ on the fine step, 1 256 at the worst of three. The delay of the live robot in the busiest second decides more than any filter.
4. **Before any live order:** the mark price in the stored blows against the bound of each coin, and an exit by a limit order at the bound where a market order would be refused.
5. **The engine's deposit:** build the second row of § 2 into `book flight`, so the site shows a robot that exists.

## Addition: the books at equal drawdown (23.12.2026)

Owner: «ты куда то не туда свернул. опять взлом системы за счет риска». He is right about the sum: the step from the list to all contracts buys 2.2 times the money with 3.1 times the trades and 3.1 times the drawdown. No frozen row is edited here. Own side's price; outputs `waleq.txt`, `waleq2.txt`, `walheld.txt`.

| book, one 500 $ deposit | $ | drawdown | **$ at a drawdown of 50** | losses over wins | Sharpe a day |
|---|---|---|---|---|---|
| the list | 606 | 50 | **600** | 0.60 | 0.40 |
| all contracts | 1 351 | 156 | **433** (460 when the lot itself is cut to a third) | 0.69 | 0.47 |
| outside the list | 701 | 178 | 197 | 0.76 | 0.33 |
| list, 70 - 850 M$ of the day before | 443 | 38 | 580 | 0.57 | 0.34 |
| the same by the 24 h before the trade | 314 | 67 | 233 | 0.64 | 0.27 |
| step under 0.01 % | 1 031 | 42 | **1 224** | 0.48 | 0.52 |
| list, step under 0.01 % | 471 | 34 | 695 | 0.47 | 0.39 |

**1. The order of the list and all contracts is not told apart.** Whole days drawn again 4 000 times, the same days for both books, list against all:

| measure | list / all | 95 % | the list is better in |
|---|---|---|---|
| $ a $ of the largest drawdown | 1.38 | 0.33 .. 2.71 | **49 %** |
| $ / ulcer | 1.04 | 0.27 .. 2.91 | 42 % |
| $ / worst week | 2.29 | 0.08 .. 10.25 | 44 % |
| Sharpe squared (what equal drawdown comes to over a long time) | 0.72 | 0.28 .. 1.89 | 22 % |
| **wins / losses** | **1.15** | 0.96 .. 1.38 | **94 %** |

- **One drawdown over 79 days is too thin.** The same trades in another order of days give all contracts a drawdown of 116 $ [66..214] and the list 52 [35..99]. By month the order turns: October 9.8 against 11.5 $ a $ of drawdown, November 2.2 against 5.0, December 2.7 against 1.2. The whole order hangs on one fall in December.
- **Sturdier:** wins over losses. Its spread is six times smaller (0.09 against 0.53 in the log). It speaks of the quality of a trade; it does not see that many trades smooth each other. Sharpe squared sees that, and it leans the other way. The worst week is the worst of all measures (1.22).
- 70 - 850 M$ inside the list: against the list better in 23 %. It also hangs on the clock of the volume: 580 $ by the day before, 233 by the last 24 h. Not a lever.
- The list is no accident: as many trades drawn from all contracts by whole coin-days make 5.0 $ a $ of drawdown [1.2..13.2]; as good as the list's 12.0 in 4 % of the draws.
- The rest is not worthless either, it is too large: its days hardly move with the list's (correlation 0.08). List in full, the rest at a tenth of the lot: 690 $, drawdown 40, 861 at 50; better than the list by drawdown in 94 % of the draws, by Sharpe in 98 %. The share was picked on these days.

**2. The fall of 5 - 11 December is like any largest fall.** My count: 110 trades, -148 $; closed within 1 s 38 trades, -215 $; longer 72, +67 $.
- The largest falls of 4 000 redrawn histories hold 37 % quick stops [26..55], and these carry 1.10 of the fall [0.55..2.54]; 78 % of their trades are outside the list [59..91]. The December fall: 34 %, about 1.35, 79 %. Nothing special in any of the three.
- **The split at 1 s says only that losers stop fast.** Everything closed within 1 s is a stop (100 %) and 88 % lose on the other days as well: -4.32 $ each on 28 % of the trades. In December -5.71 on 34 %.
- **It cannot be traded.** The 802 lots a grid that live over 1 s make +2 851 $. The same lots entered 1 s after the fill at the price of that moment make **-26 $ [-392..286]**. The whole gain is made in the first second, together with the stops.

**3. The word.** «All contracts» stands as SIZE, not as quality. More money at more risk is shown; more money at the same risk is not: 433 against 600 $, with a coin toss of 49 to 51. The trades outside the list are worse one by one (0.90 $ against 1.66, losses over wins 0.76 against 0.60, 96 % of the draws). The step under 0.01 % is the only cut here that is better by quality: against all contracts wins over losses 1.44 times [1.21..1.73], against the list 1.25 times [1.01..1.63 by 3-day blocks]; by drawdown better in 86 % and 83 %, not proven. It was found on the same days.
