# TK-1125 / H-550: who is thrown out by the mark (the page before the count)

Owner, 24.12.2026: «оч сильно изучи марк. поверхностные выводы ложно положителные ложноотрицательные не нужны. нужно прям исследование» · «ивент дривен марк даже гипотеза похож на взлом?». Earlier: «может быть посмотреть круглые уровни».

**Row.** Gauge for «wins» and «size». **Thesis.** See: a printed row of the mark of 1 % and more, a burst of one side + 50 .. 250 ms after it. Do: nothing yet. Why: a liquidation is called by the mark, and so is a stop order whose owner chose the mark. The liquidations of the next row cannot be foretold from public data (nobody shows the prices of others' positions); stops can, if they stand at round prices. If the burst is liquidations only, the size of the next push is foretold by the size of the row and nothing else.

**What is known.** 79 of 100 vendor liquidations stand + 50 .. 250 ms after the whole second (`mark-mechanics.md` M4). A liquidation of the row's side is there in 46 % of the rows of 1 - 2.9 % and in 66 % of the capped ones (`mark-event-draft.md`): **in 34 - 54 of 100 seconds a big row has no liquidation row at all**. Nobody has looked at whether these seconds have a burst.

## Blind
Counts and dollars of prints only. No price after + 300 ms of a row is opened, no profit, no lot. The closed half of the study stays spent for every lot against the wave: whatever this page finds may choose lots on new days only.

## Object
- **Big row:** the mark moved 1 % and more from the row before, 1 October - 10 December 20:00 UTC (the end of the vendor's liquidations), LYNUSDT and the last half hour before a delisting out. Beside: rows 0.3 - 1 %.
- **Forced side:** buyers when the row went up, sellers when it went down. `W` = $ of the forced side's prints in [+ 40; + 300) ms.
- **Quiet twin:** the quiet second of PS-1564 (row under 0.05 %, every quiet second of the days, no hindsight), matched on its five things: speed 1 s / 250 / 100 ms, the gap, $ of the last second. **Excess** = `W` less the twins' `W`, the same side.
- **Second with a liquidation (L1):** a vendor row of the coin and the forced side, trade time in [0; 1 000) ms of that second. **Without (L0):** no such row while some row of any coin stands within 60 s before; else «feed silent», counted apart.

## Step 0. Is the vendor's list whole enough for L0 to mean anything (before any other number)
Binance says it publishes at most one liquidation of a coin a second, so the $ of a liquidation row are a lower bound; the question is asked by seconds, not by $.
- a: the most vendor rows of one coin, one side in one second; the share of seconds with 2 and more.
- b: every vendor row looked for in the exchange's own prints (coin, side, price, trade time ± 5 ms): the share found, the shift in ms.
- c: hours in which the vendor has no row of any coin while over 20 coins have a big row: listed, out of L0.
If b is under 90 of 100 found, or the shift is not one number: stop, report, no words below.

## Question 1. Somebody else besides the liquidated
`S0` = the excess $ in L0 seconds / the excess $ in all big rows. 95 % bands by the 3-day blocks, resampled 2 000 times.
- **Others are thrown out by the mark too:** the excess in L0 is above 0 (band) **and** the part of it in [+ 40; + 90) ms is above 0 (band). Nobody outside has the row before + 90 ms (it reaches us at + 95), so what comes earlier is called inside the exchange.
- **People who read the row:** the excess in L0 is above 0, the part before + 90 ms is not.
- **Liquidations only:** the upper end of the excess in L0 is under 10 % of the excess in L1.
- Else not decidable, with the size it could see.
Shown without a word: the excess by 10 ms from - 200 to + 1 000 for L1 and L0, by the size of the row, by up / down, by the month, by the price step (under 0.01 % and the rest), one vote a coin-day; the count and median size of the forced side's prints.

**The rival story, and what tells it apart.** A missed liquidation looks like L0. Then the L0 burst has the L1 burst's shape in every way, only smaller, and its share does not depend on round prices. Hence question 2.

## Question 2. Stops at round prices
A mark row that goes through a price which the last price had passed 1 s ago or earlier can set off only orders that look at the mark.
- **Round price:** a multiple of 1 % .. 10 % of the price with one figure in front: for a price in [10^k; 10^(k+1)) the multiples of 10^k / 10; beside, the multiples of 10^k / 2.
- **Crossed:** the round price lies between the row before and this row, and the last price stood beyond it for all of the second before the stamp.
- **Statistic:** the mean of log(1 + excess $ / $ of the last minute) in big rows that crossed one, less the same in big rows that crossed none, inside bins of the row's size (1 - 1.5, 1.5 - 2, 2 - 2.9, cap).
- **Zero:** the whole grid of round prices moved by a dealt part of its step (0.1 .. 0.9), 500 deals, all in one pass.
- **Word «stops by the mark stand at round prices»:** above 488 of 500 deals (one-sided 2.5 %), in L0 and in L1 + L0 both, Holm over the two. The other way: not seen, with the smallest difference the zero would have shown.

## What for
If question 2 says yes: the next push is foretold by the foretold row **and** the round prices in its way; a page for new days, one rule: the lot against the wave only after rows that crossed one. If question 1 says «others» and question 2 «not seen»: stops stand elsewhere (the last hour's high and low are the next guess, not counted here). If «liquidations only»: the size of the row is all there is, H-550 is answered.

## Drops
Rows outside the vendor's days; feed silent; LYNUSDT (not tradable, his word); the last half hour before a delisting; a big row without a twin. Each counted, each with its $ beside.
