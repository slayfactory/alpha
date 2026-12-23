# TK-1125 / H-528: hold the order back after the signal, 20 ms to 5 s (rows, no word)

Owner: «попробуй повводить различные задержки от сигнала  до входа / посмотри все вообще сделки, сколько времени от сигнала до входа у всех. поделай выводы сообщи результат».

**What exists.** PS-1518 (`delay-curve.md`): the delay of the order 1 - 40 ms, 1 000 $ at 4 ms, 241 at 20, 235 at 40. Never counted on this book: anything over 40 ms. H-467 (150 ms - 1 s) belongs to the older rule with several orders and a stop that sleeps; its sum is not carried over.
**What the stored lots say (seen days, fine step, 406 lots a grid; fill less send, the 4 ms flight inside; after the fact).** Median 14 ms, three quarters within 978 ms, the longest 13.1 s. Within 20 ms 208 lots +162.9 R; later 198 lots +37 R: longs 89 lots +38.0 R, shorts 110 lots -0.8 R.

**Thesis.** The money is in the second hit of the same burst, so a hold of 50 ms and more leaves at most the late lots (about 37 R of 200) plus the returns the first order would have caught earlier. What would refute it: a hold whose $ at an equal drawdown stand above the 4 ms row with the band of the paired difference above zero.

## The key
`bh` = the hold in ms, off by default (0 = today's book byte for byte). The signal stays the end of the ms of the bounce; the order leaves `bh` ms later, at the extreme known then, if the life by MACD 6/52/21 is not over. A new extreme inside the hold voids the bounce: the next bounce starts a new hold (the rule as it is). Flight 4 ms for the order, the cancel, the stop and the exit: **`bf` is not used for this, it would send the cancel late as well.** Decisions read only prints up to the send.

## Rows (fine step and every contract; long / short / all; four grids / 4; one 500 $ deposit; the walk through the real book with honest exit prices)
1. Hold 0, 16, 50, 100, 250, 500, 1 000, 2 000, 5 000 ms: $ and %, the band (3-day blocks, 4 000 draws, seed 1), the paired difference to hold 0 with its band, $ at the drawdown of hold 0, drawdown, Sharpe, trades, won, plus / minus, worst trade, МПП / МПУ in R, Oct / Nov / Dec.
2. Against hold 0: lots kept / new / lost and their R, as in PS-1518.
3. Time from the signal to the entry of every lot at hold 0, long / short apart, in the classes ≤ 5, 6-8, 9-20, 21-50, 51-100, 101-250, 251-500 ms, 0.5-1, 1-2, 2-5, > 5 s: lots, R, R a lot with the band, won, stops.
4. The order taken back when it was not hit within 20, 50, 100, 250, 1 000 ms of its arrival: all, shorts alone, longs alone. From the stored lots (the lot is dropped, nothing replaces it; said so in the note). The border 20 ms for shorts was seen before this page: it gets no word here, only new days can give one.
5. An entry at the market 0, 100, 500, 1 000 ms after the signal, stop beyond the extreme by the same quarter of the blow, risk 5 $, 0.035 % both ways: only if the engine already does it by a key; otherwise the row is dropped and said so.

**Gates.** `bh=0` = the stored fills byte for byte on four grids; `bh=16` beside PS-1518's entry-alone 20 ms row (266 $): every differing lot explained by the cancel's 16 ms or a new extreme inside the hold. Six lots by hand from the tape.
**Reading.** Rows, no word; seen days; 8 holds are 8 tries, the best of them is named with that count. No other hold is added after the look.
Drop basis: none.
