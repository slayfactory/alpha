### The re-check of the whole pool: one change at a time around the live entry (before the run; TK-1125)

**Owner words.** «в общем настало время чекнуть спеку, перепроверить заново весь пул чем у нас есть по этой страте и за работу» · «ты куда то не туда свернул. опять взлом системы за счет риска» · «запрещено пользоваться пересидкой как взломом системы. в анализе используй мпп и мпу тоже» · «ну и если у нас 5% стоп у нас должна быть сниженная позиция».

**Thesis.** The entry pays because a hole in the book closes: we stand at its bottom and leave when the return breaks. If that is the source, the money must stand on a plateau around each of our numbers, and a rule that has nothing to do with the hole (a clock, a second MACD) can go without a loss. A number that pays alone among its neighbours is a fit.

**Base.** Cell 1504 (every contract; the contracts of «Список» are read inside it), key string as in `spec-v7-draft.md`. 5 $ at the stop, at most 500 $, 4 ms in and out, four grids = one sample, 1 Oct - 18 Dec 2026, LYNUSDT out, seen days.

**Changes, one a cell.**

| ids | rule | values (base) |
|---|---|---|
| P01 - P04 | blow `be` | 3, 4, 6, 8 % (5) |
| P05, P06 | its window `bw` | 300, 3 000 ms (1 000) |
| P07, P08 | bounce `bb` | 1, 3 % (2) |
| P09, P10 | quiet `bq` | 15, 300 s (60) |
| P11, P12 | place of the order `bo` | 0.1, 0.3 % beyond the extreme (0) |
| P13 | life of the order `wf/ws/wg` | 12/104/42, one MACD for both (6/52/21) |
| P14 - P18 | exit periods | 2/39/15 (his), 6/52/21, 8/70/28, 18/156/63, 24/208/84 (12/104/42) |
| P19 - P21 | stop, share of the blow `rs` | 0.15, 0.35, 0.5 (0.25) |
| P22 | stop | 1 % of the price instead of a share |
| P23, P24 | target `rx=t` | 2, 3 risks (none) |
| P25 | `rx=r;rt=1` | after +1 risk the stop goes to the entry, the next break leaves |
| P26, P27 | `rx=s` | `rw=1:0` alone; the same with three weaker bars in minus (`rn3=3`) |
| P28 | two MACD settings (his) | the wider one after the middle; if the engine refuses it, «not run» |

**Read for each cell.** Every lot taken: lots, mean R, sum R, share won, win / loss, MFE and MAE in R, sides, months. One 500 $ deposit, every contract and «Список»: $, drawdown, $ for each $ of drawdown, Sharpe, worst trade. Price: our own side of the book; lots without a book are counted and take the model price less the mean cost of their size. R in every cell = 5 $, so a wider stop is a smaller lot, not a bigger risk.

**MAIN 1, a word for each rule.** D = sum of R of the changed cell less the base, the same coin-days, 3-day blocks, 4 000 draws, four grids together. 2.8 SE of D is printed first.
- «Carries»: D of every neighbour that removes or weakens the rule is below zero by its band.
- «Goes»: no neighbour is told apart from the base; then the form that is his, or simpler, takes its place (P13 for the second MACD, P09 for the minute).
- «Better without»: D above zero by its band after Holm over the 28 cells, the same sign on both sides and in October and in November - December, above zero without the best coin, and the $ for each $ of drawdown not lower on «Список». The word is «candidate»; it is never taken because it is the highest of the map.
- A plateau or a peak: for `be`, `bb`, `rs` and the exit periods the sign of mean R of both neighbours is written beside the base.

**MAIN 2, a rise after a bounce (H-500, the critic's candidate).** Shorts of the base. «After a bounce» = in the minute before our blow a blow of 2.5 % and more on the same side was followed by a bounce of 2 % before the new extreme; all of it known at the send. Mean R after a bounce less one run, coin-days. It was found on these days, so the only words are «stands under the late send» or «does not». Beside: longs, 4 - 5 % (P02), how many of its lots `wx=2` also holds, $ and drawdown of one deposit without the one-run shorts of 4 - 5 %.

**Labels on the lots of the base, a table without words:** list / outside; day volume under 5, 5 - 70, 70 - 850 M$ and above; first three minutes of a quarter hour; the extreme beyond the high / low of 24 h and of 7 days; spot market yes / no; the stop past the exchange's bound of a market order (`marketTakeBound` of today, against the price 1 s before).

**What would refute the whole.** Mean R of the base's neighbours in `be`, `bb`, `rs` and the periods is not above zero on both sides: then the live result is a peak, and the owner hears that first.

**Drop basis.** No lot is dropped but LYNUSDT's. **Not in the map:** the bar of 0.25 s (his), delays of 2 and 8 ms (read), the ladder, timers. **Cost.** One engine turn over four grids and one walk through the books. **Gate.** The base of this run equals cell 1504 of `/data/tk1125/all-coins/run` in every byte of `fills.tsv`, also with the dead keys taken out of the string.
