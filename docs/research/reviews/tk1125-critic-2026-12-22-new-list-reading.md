# TK-1125 critic: the reading of the added list, PS-1480 / PS-1481 (22.12.2026)

Object: `kb/task/TK-1125/macd-exit/new-list-reading.md` @ 900116d35 (below «nr»), tables `new-list-res-*.tsv`. Recount from the stored orders of PS-1477, `/data/tk1125/new-list/walk.tsv` and the wick table, my scripts in `/data/tk1125/critic-newlist/`. My rows have no fill rule: added 233 trades +214 $ (page's own row 237, +207), old 219.

**Verdict: FIX, 8 edits.** The label is the registered one and the numbers agree. Three sentences are larger than their numbers (half of an old trade, pays where the old list was thin, a rule of the days), one cost is overstated, and the 1 405 $ needs its price beside it: **more than half of that gain comes from leaving out C.**

Scope vs owner words: «проверь еще с ебаным шагом цены монеты» - answered, with one wrong reason (§ 4); «А ты используешь щас фильтр по обьему?» - the numbers told are right, no filter follows from them (§ 4).
Speed first: stored tables, six scripts of under two minutes, no tape, no book, no engine.
Drop basis: 4 conditions, 3 checked as detectors, 1 only label (checked: A, B, C, by shuffled wick ages and by month; label: the fill rule, never compared with a real fill).
False positive: a cut chosen among 25 on shuffled ages gives +102 $ by chance; ours gives +167 to +188 in the model.
False negative: 4 trades a grid filled in part count as 0; whole they are +35 $ on X3 and +57 on `a`.

$ a grid = four grids / 4.

## 1. The label
- Right: both sums are above 0. But **the two cells are one test**: 99 % of the added X3 trades are the same blow in `a`, the $ correlate 0.85.
- «Brings half of an old one»: added less old −0.50 $ a trade [−1.43..0.54]. Not shown.
- «Ten trades carry the whole sum» is true, and of the old `a` too (−25). It is what an exit with rare large wins looks like, not a mark of this list.
- **The entry cost, 50 $, sits on 5 trades a grid, the same in all four.** One is not filled (+16 $). Four are filled in part (+35 $) and are taken as nothing. So added is between +159 and +193 on X3, between +152 and +209 on `a`.

## 2. How much is selection?
**About half may be; not all of it.** X3, model, one deposit of everything outside the old list (478 trades, +40 $), the ages of the last wick shuffled over the 284 coin-days:

| | X3 | `a` |
|---|---|---|
| our cut (out: 1 – 30 days) against chance | +167 against +21; as large in 3.2 % | +248 against +8; 3.6 % |
| best of 25 cuts against the best by chance | +179 against **+102**; 11 % | +333 against **+139**; 3 % |
| our cut against the best by chance | 15 % | 16 % |
| cut chosen on two months, $ in the third (Oct / Nov / Dec) | +13 / +31 / +113 | +43 / +109 / +195 |
| everything outside in the same months | −21 / +50 / +10 | −65 / +36 / +45 |

- The other borders give nearly the same: 25 cuts +85 to +219 on X3. So the borders 1 and 30 are not tuned; the hole itself is what was found.
- Five of the six beat «everything», one does not (three months; the two cells are the same blows). A or B less C: +1.56 $ a trade [0.56..2.46] by days, [0.07..2.86] by coins.
- By month, added / C a trade: October +0.22 / −0.37, November +1.52 / −0.10, December +1.61 / −0.95. The same sign three times.
- 25 cuts is a small count: I had looked at about 60 before this one was written.
- **In the deposit that reinvests:** old and added 1 612 $ in my rows (no fill rule); with C put back **1 005 $**, Sharpe 4.2 for 7.5, drawdown 19 for 10 %. Of 1 112 $ of gain 607 hang on leaving out C.

## 3. B in crowds
- Behind 178 trades stand **117 moments** (an hour and more apart), 75 at six hours, 55 days, 86 coins. The largest: 4 December 22:46, 25 orders, +60 $. A third of the trades stand in moments of three and more and bring +32 $ of B's sum: the crowds do not carry it.
- The 3-day blocks hold the clusters for B: error 105 $ against 116 by moments and 111 by days. **For the added list they are lucky:** 97 against 127 by moments, 122 by days. A fair band is about 30 % wider: not −0.10 but about −0.4 $ a trade at the lower end.

## 4. Step, volume, coin
Old list, real price, $ / trades:

| step | under 5 M$ | 5 – 20 | 20 – 70 | 70 and more |
|---|---|---|---|---|
| under 0.01 % | −2 / 2 | 19 / 2 | 17 / 4 | **208 / 81** |
| 0.01 – 0.03 % | 42 / 30 | −27 / 8 | 22 / 7 | 36 / 37 |
| 0.03 – 0.1 % | 15 / 9 | 12 / 5 | 12 / 11 | −22 / 19 |
| 0.1 % and more | 4 / 1 | −11 / 2 | −3 / 1 | −10 / 2 |

- **It is the step, not the volume, on 14 coins.** Finest step less the rest +2.33 $ a trade [0.29..4.59], coins redrawn; inside 70 M$ and more +2.69 [0.03..5.31]. Volume alone +0.30 [−1.35..2.22].
- Three coins hold 173 of the 242 $ (IRYSUSDT, POWERUSDT, EVAAUSDT); the other eleven +68 on 40 trades.
- **The second list does not repeat it:** +0.41 [−2.55..2.65]. So a lead on a few coins, no rule.
- «The paper does not flatter them» has another half: our fill asks for a print **beyond** the price, on a coarse coin that is a whole step of 0.1 % against us. The paper there is strict by construction. Not counted.
- To his volume question: the four numbers he was told are right. They support no filter: 70 M$ and more brings 1.58 $ a trade, the rest 1.06, the difference is noise.

## 5. The deposit that reinvests: what stands beside it
- 79 days. The same days redrawn (my rows, no fill rule): end **864 to 2 877 $**, Sharpe 4.1 to 10.8, drawdown up to 19 %. Without the ten best trades a grid 989 $.
- That is only the luck of the days. The choice of the cell, of the 5 % and of the list on these same days is not in it.
- The money is held from the fill: every order waits for free. By the answer's own queue the added list has 29 trades and 43 $ less; the joint row by that queue is not printed.
- Four grids are one sample, so «lowest and highest grid» is not a band.

## 6. Next, and what must not be concluded
- In PS-1482 the added list is a second set of **coins**, not of days: 110 of its 233 trades come within an hour of a blow on the old list.
- **«A rule that helps on one and hurts on the other is a rule of the days» is wrong at this size.** A true effect as large as its own error on both lists shows opposite signs in 27 % of cases. Opposite signs mean «не видно».
- Not to be concluded: that the lists add up to 1 405 $; that B is a rule; that A works outside the old list (+19 $ on 56 trades); a filter by step or volume; anything for size.

## Edits, exact text
1. **nr:15** → «**Both sums are above zero, both bands cross it.** The two cells are one test (99 % the same blows). It says «the book does not eat them», not «they earn». Whether an added trade is worse than an old one is not visible: −0.50 $ [−1.43..0.54]. Win / loss 1.26 – 1.34 against 1.5.»
2. **nr:16**, end → «Of the added 87 $ on X3: stops 34, exits by signal 3, entry 50. The entry part is 5 trades a grid: one not filled (16 $), four filled in part and counted as nothing (35 $). So added is +159 to +193 $, `a` +152 to +209.»
3. **nr:17**, add → «177 trades are about 117 separate moments on 55 days; the largest (4 December 22:46) has 25 orders. The crowds do not carry the sum. The band of the added list is about 30 % too narrow for them.»
4. **nr:18**, last sentence → «Three months do not show that one list fills the gaps of the other.»
5. **nr:29** → «Coarse steps give nothing even on paper; our fill asks for a print one step beyond the price, which is strict on them. On the old list the finest step brings 2.33 $ a trade more than the rest [0.29..4.59], inside the large coins as well, so it is not volume; but it is 14 coins, three of them hold 173 of 242 $, and the added list does not repeat it. No filter by step or volume follows.»
6. **nr:38**, add → «The same days redrawn end between 860 and 2 880 $, Sharpe 4 to 11 (before the fill rule). With C put back the end is about 1 000 instead of 1 600 $: more than half of the gain is the choice of the list on these days.»
7. **nr:43** → «**The lists were cut on these days.** Shuffled wick ages give a cut as good in 3 % of cases, but the best of 25 cuts by chance already gives +102 $ of our +167. A cut chosen on two months beat «everything outside» in the third in five cases of six. So something is there; about half of the sum may be the choice.»
8. **nr:50** → «The base of the search stays the old list. The added one is a second set of coins on the same days: the same sign on both strengthens a rule a little, opposite signs mean «не видно».»

## Development
- **Site:** mark A, B **and C**. C is the control: if C earns there as well, the list is dead and the 5 % stays; without it the forward days cannot tell.
- **How long:** the added trades alone at 0.68 $ need about 690 trades for 2.8 SE, eight months at 2.9 a day. «A or B less C» at +1.56 $ is quicker: about 380 trades of all three, two months.
- One reason worth a look on stored rows, no run: the hole at 1 – 7 days after a wick. If a second blow there follows the first in the same direction, C is a trend and not a wick, and the cut gets a reason.
