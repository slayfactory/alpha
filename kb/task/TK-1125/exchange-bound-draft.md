# TK-1125 / H-503: a blow stops at the exchange's own bound of a market order (a count first)

Owner: «а ты разобрался что это за магические 5% и почему именно 5?» · «ну про механику рынка вопрос» · «нужно доебаться до структуры рынка, выяснить почему 5. Действительно ли  причина в магическом числе(я верю в них если что), может быть посмотреть круглые уровни».

**The mechanics.** Binance refuses to fill a market order further than `marketTakeBound` from the MARK price: 3 % for BTC and ETH, 5 % for the old large coins, 10 % or 15 % for most coins of our book. A sweep made by market orders cannot pass that price; what lies beyond is reached only by limit orders or when the mark price itself has moved. So the last price of such a sweep is known beforehand.
**What exists** (`new-highs.md`, seen days). No crowd of extremes at 5 % (ratio 1.02), none at round prices. One crowd: 31 blows against 75 beside, ratio 1.65, p 0.015, at the coin's own bound, measured from the PRICE 60 s before, not from the mark price. 27 of them on coins with 15 %, 4 with 10 %.

**Thesis.** Measured from the mark price the crowd is sharper than from the price 60 s before, because the bound is counted from the mark. Refuted if the ratio does not grow.

## Object
The 20 417 blows of `new-highs-bunching.tsv` (the same list), 1 Oct - 18 Dec 2026, LYNUSDT out, both sides apart. Bound: `exinfo-20261222.json` (one snapshot of 22 December: a bound changed since October is not seen; said so). Mark price: Binance's public one-minute mark-price candles, only for the coin-days of blows of 8 % and more; the value = the close of the minute BEFORE the blow (known at the blow); beside it the lowest and highest value of the blow's own minute, as the width of our error.

## Step 1: the count (no money read)
1. d = distance of the blow's extreme from the bound's price, in % of the price, sign plus = beyond. Counts in steps of 0.25 % from -4 to +4, long / short / all, bound 10 % and 15 % apart.
2. The test: the step just before and at the bound (-0.25 .. +0.25) against the steps from 0.5 to 2 on both sides, the ratio with its p by a draw of the days (3-day blocks). One test, all blows together.
3. The placebo: the same count at 10 % for the coins with 15 %, at 15 % for those with 10 %, and at 12.5 % for all.
4. How often a print lies beyond the bound at all, and who prints there: size, the first print beyond after how many ms, whether the mark price of the minute moved.
**Goes on to step 2 only if** the ratio is 2 or more with p < 0.01 and both placebos are under 1.3. Otherwise the row is closed as «not seen» and nothing is built.

## Step 2 (a look, only after step 1, no word)
The live rule's own lots by d of their blow (within 0.5 % of the bound / the rest): lots, R a lot, won, stops. And what a limit resting 0.1 % before the bound would have met: how many touches, how far the price came back within 1 and 10 s against how far it went on. No engine turn.

Seen days; the thesis was made on these 31 blows, so a yes here is a candidate for days not seen, never a rule.
Drop basis: none.
