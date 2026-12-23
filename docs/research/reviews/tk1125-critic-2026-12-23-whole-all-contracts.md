# TK-1125 critic: PS-1504 and PS-1505, the `whole` robot on every contract, before its money is read (23.12.2026)

Object: PS-1504 with the amendment PS-1505. My counts are on the **plain** order only (cell 401, already seen by the coordinator): `/data/tk1125/next-extreme/walk5.tsv` and the tape, Rust reader `/data/tk1125/critic-high/src/thin.rs`, output `thin.out`. 1 Oct – 18 Dec 2026, seen days, LYNUSDT out, four grids, one 500 $ deposit, bands by 3-day blocks. **I did not open the results of the new run.**

**Verdicts. PS-1504: FIX, 5 edits. PS-1505: FIX, 3 edits. With them the money may be read.** The sum behind it is right, the fills and the sales hold. MAIN is the right question, but it sees only a difference of about 770 $, and nothing for November and December apart.

Scope vs owner words: «меня че напрягает что ноябрь декабрь мелкий процент» - MAIN does not answer it, edit 3; «500 одна лимитка» - kept; «за лонги чтоли теперь минус в одном месяце?» - § 4.
Speed first: 6 095 stored lots against the tape in 55 s on 3 cores; no engine run, no download, no lock.
Drop basis: 6 conditions, 6 checked as detectors, 0 only label (cap, lot size, volume, best coin, list, side).
False positive: a cut by the sign of the sum (PS-1505) would throw the longs out in half of the cases where they earn exactly nothing (2.8 SE 561 $).
False negative: if `whole` gains as much as the plain order did, +655 $, MAIN says «better» in 67 % of the cases (model).

## 1. The quick sum
| own-side price | all contracts | the list |
|---|---|---|
| $ | **915** [321..1558] | 261 [−103..629] |
| trades, won, win / loss | 1 334, 47 %, 1.41 | 418, 44 %, 1.54 |
| drawdown, worst trade | 144, −31.5 | 97, −18.5 |
| Oct / Nov / Dec | 624 / 70 / 221 | 261 / −2 / 2 |
| longs | 493 / −70 / 72 | 223 / −22 / 23 |
| shorts | 131 / 140 / 149 | 38 / 20 / −21 |

- 944 against 915: the 15 exits a grid without a book. They cost 31 $; the quick sum left them out. The table of the executor has 922.
- **The cap is complete.** Of 1 509 exits a grid with a book, 1 427 have a print of our own side newer than the book; for 82 the book is the newest thing there is. In no case did the cap fall back to a print of the other side. The book is at most 50 ms old in 97 %.
- **It is strict, not kind.** The same $ sold into the next prints of our own side (found within 28 ms at the median, 554 ms at 90 %) make 1 869 $. At the worse of the two prices for every single exit: 775 [177..1420].
- Below the owner's bar (`В-369`): win / loss 1.41, not 1.5.

## 2. Can 500 $ be filled?
The engine gives the whole lot for any print beyond the price. Price goes before time: whoever trades beyond us must fill us first, so **all** $ beyond are ours up to our size, not a quarter.

| the lot is cut to | $ | of 915 |
|---|---|---|
| the $ beyond in the ms of the fill (26 % of the lots under our size) | 883 [323..1495] | 96 % |
| in 100 ms (10 % under) | 876 [301..1484] | 96 % |
| until the exit (2 % under) | 855 [272..1478] | 93 % |
| a quarter of 100 ms, as in row 1 | 639 [98..1198] | 70 % |
| lots under 1 in 100 ms thrown out | 719 [172..1281] | 79 % |

- **The thin fill does not kill it.** The six rows see it, but the quarter is too hard and hides the answer.
- The poorly filled lots are the better ones: 88 trades a grid with 196 $ of the 915. A hole with little $ in it closes. Throwing them out would be a cut in the wrong place.
- Thin is where the volume is under 20 M$ a day: 18 – 20 % of the lots under our size in 100 ms, and 9 – 19 % of the exits do not find 500 $ of our side within a second. From 70 M$ on: 4 % and 0 %.

## 3. MAIN
- **Right comparison.** Every lot of the list is in the run of all contracts (1 690 of 1 690); the common deposit refuses only 7 of them a grid (28 $). So «all less the list» is «what do the other contracts add»: +655 [136..1202]; alone on their own deposit 601 [116..1122].
- **Power:** 2.8 SE is 768 $ on the plain order. The seen difference is smaller than that.
- **November and December:** +296 [−93..737], 2.8 SE 602. Not to be told on 48 days. October is still 68 % of the sum.
- **«Without the best coin» is lopsided:** it takes 267 $ (BTWUSDT) from one side only.
- The worst of three prices is right, but for a difference it must be said which one that is.

## 4. PS-1505
**Told honestly: yes, but «upper guess» is wrong.** The parts already say that the third book is the smaller one: 760 $ from the coordinator's own months against 944. On one deposit, plain order: all 915; longs of the list with shorts of all **630** [124..1154]; the mirror 504 [31..974]; the list 262. Third less all: −285 [−714..102].
**The mirror is no control of the choice.** It is the opposite choice and shares half of its trades with each neighbour; third less mirror +126 [−386..614]. The control of a choice is to choose on two months and read the third: that takes «all contracts» three times of three.
**The reading rule: three months together is right, the sign is not.** Longs outside the list: +247 [−127..658] over the three months, November −52 [−192..79]. So nothing is cut on the plain order, by either wording. But with 2.8 SE of 561 $ the sign of a sum is a coin.
**November:** no few coins: 46 coins, 30 below zero, the worst −24 $; by ten days +22 / −78 / +4. The answer to the owner's question: the minus of one month is inside the noise of one month.
**«By list» must not mean the day of the coin.** 98 lots a grid are on a coin-day of the list, but not in the list's own run (likely the coin came later that day or its window was closed; not looked at one by one). By coin-day they would count as ours after the fact.

## 5. Edits
1. **PS-1504, row 1** → "the sum with each lot cut to **all** the $ beyond our price in the ms of the fill, and in 100 ms (price goes before time); beside them a quarter of it as the hard row. Lots under 1 are shown as a group with their $, not thrown out."
2. **PS-1504, MAIN, the word** → "«All contracts are better»: the band is above zero, **and the difference without the coin that adds most to it is above zero.**"
3. **PS-1504, MAIN, add** → "Expected 2.8 SE about 770 $ (plain order: +655 [136..1202]). November and December apart are printed with their band and no word; the plain order shows +296 [−93..737]."
4. **PS-1504, the price** → "the word is read at that one of the three prices whose **lower edge of the difference** is the lowest."
5. **PS-1504, row 5 and PS-1505, rows 5 and 7** → "«list» = the lot is in the list's own run (same grid, coin, ms of the fill), not the coin-day."
6. **PS-1505, row 7** → "… its parts were seen; on the plain order it makes **less** than all contracts (630 against 915 $). Beside it: the four books (longs of all or list, shorts of all or list), and the choice made on two months, read on the third." The mirror stays as one of the four.
7. **PS-1505, reading** → "A cut of the longs to the list is proposed only if the **upper edge** of the band of the longs outside the list, three months together, is below zero. Otherwise: «not seen», nothing is cut."
8. **PS-1505, seen before, add** → "The critic has seen on the plain order: the four books, the longs outside +247 [−127..658], November by coin."

## Development
**Best working variant: all contracts, both sides, one deposit.** What adds is the shorts outside the list, +392 $ [76..733] on 450 trades a grid: the only one of the four parts with a band above zero, and it earns in each month.
**The one count after this run:** does the hole explain it? The $ beyond our price in the ms of the fill over our size, under 2 against above, shorts and longs apart, on the `whole` run. Known at the fill, not before, so it is a mark for the hold and not for the entry. Power: about 35 % of 1 334 trades fall under 2; at 8 – 9 $ of swing a trade 2.8 SE is about 1.4 $ together and 2.0 $ a side (model); seen on the plain order 2.2 $ against 0.6 $ for under 1 in 100 ms. Together it can just be seen, by side not.

## Not checked
The new run itself; the other two prices for § 2 – § 4; how much our own 500 $ would hold the price at the extreme (the cut lot is a stand-in for it).
