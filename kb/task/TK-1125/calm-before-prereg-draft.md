### The fine step and a calm market before the blow, on the lots of the live entry (before the look; TK-1125)

**Thesis.** A blow of 5 % that comes out of a quiet market is one large order that ran through a thin book: the price has a reason to come back. A blow inside a market that has already been running wild for ten minutes is one more step of that run: it has no such reason. So with a fine price step the limit at the extreme earns after a calm approach and does not after a wild one.

**Owner words.** «проверь еще с ебаным шагом цены монеты» and «то есть глобально нам надо отделить … рост с обычным импульсным подходом / рост со зверским импульсным подходом».

**Where it comes from.** The critic's reading of the second model (`docs/research/reviews/tk1125-critic-2026-12-23-meta-reading.md`, § 3): the range of the ten minutes before the blow was the largest of 20 looks inside the fine step (chance 0.026). In that pool the calm two thirds made +986 $ on 690 events, the wild third -4 $ on 346. Same days, and the blows of 5 % are the same blows: this look cannot prove the mark, it can only show whether it carries over to the live entry.

**Object.** The filled lots of cell 1504 (all contracts, `bl=w`, `br=w`, 4 ms in and out), four grids, 1 October - 18 December 2026, LYNUSDT out, exit at the own-side price cut at the tape's last print, 0.014 % / 0.035 %.
- Fine step: the exchange's step of that UTC day (`ctx/*/ticks.tsv`) divided by the price at `ref`, under 0.01 %. Not feature 4 of the second model.
- The mark: feature 6 of PS-1498, unchanged: high less low of all prints of the ten minutes ending at the print of `ref`, in % of the low. `ref` is the engine's own; no print after it enters.
- **Border 14.6 %, frozen.** It is the critic's upper third of the pool. No other border is read before the word; 10, 12, 17 and 20 % are printed after it, without a word.

**MAIN, one test.** Mean R a lot, calm (under 14.6 %) less wild, fine step only, both sides together, four grids. Interval: whole blocks of three days drawn again, 4 000 draws, seed 1509; beside it whole coins drawn again. One-sided p from the shuffle of the mark inside month x size of the blow (5 - 7 %, 7 % and more), whole blows moved together over the four grids, 4 000 shuffles, seed 1509.

**The fresh part.** Lots of cell 1504 whose blow (coin, side, UTC second of the send) is not among the 2 447 events of the second model's pool. The same difference on them alone, with their number. It is the only part these days have not shown yet.

**Before the money.** The number of lots, blows, coins and days in calm and wild, by month and side, and 2.8 standard errors of the difference in R from the spread of all fine-step lots together. Above 0.6 R: the test is told as «not decidable here» and only the table of the books is printed.

**The word.**
- «кандидат»: p < 0.05, the difference above zero in October and in November - December, and not below zero on the fresh part (when it has at least 30 blows on each side).
- «не ясно»: everything between.
- «does not carry over»: the difference at or under zero.
No higher word on these days. Whatever the word, the mark does not enter the engine before days that did not find it.

**Tables after the word.** One 500 $ deposit, for all fine-step lots, the calm and the wild ones: profit in $ and % of the deposit, largest drawdown, profit at a drawdown of 50 $, wins over losses, trades, won %, Sharpe, worst trade, median and worst MAE and MFE, weeks under zero, October / November / December, long / short. The same rows for cells 1522 (2 ms) and 1528 (8 ms). The coarse step beside it (in the pool its sign was the other way round).

**What would refute the thesis.** The wild lots earning as much as the calm ones in R; or the whole difference standing in one coin (printed without the best coin).

**Trials.** One test here; 20 looks and three borders stand behind it in the critic's record.

**Cost.** Stored tables and the ten minutes of prints before each blow: no engine run, no lock.
