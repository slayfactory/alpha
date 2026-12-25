# TK-1125, H-566: who is closed by force on the other exchanges while the stick flies (blind count)

Written and committed before anything is counted. Prices only: no $, no lot, no exit.

Owner: «ищи дальше взлом такого характера: / как взять палку ближе к ее концу, иссяканию ее инерции» · «в общем мой адвайс такой - искать взлом рынка в другом месте» · «поверхностные выводы ложно положителные ложноотрицательные не нужны» · «только если пробуешь не упарывайся жестко. сначала мвп собирай».

**Row.** Vessel «wins»: standing nearer to the end of the stick. **Thesis.** See: in a stick of 5 % on Binance, holders on OKX, Bybit and Bitget are closed by force as well, and each exchange prints its own liquidations. Do (later, not now): stand while nothing is being closed elsewhere, wait while it is. Why: a forced order has no price and no choice, so while such orders come the push has fuel; when they stop, it has none. Binance's own feed shows one liquidation a second at most, so the others may show what ours hides. **If it is false,** the share of sticks that go on is the same with and without them at an equal push on Binance.

**Tried before, not repeated:** Binance's own liquidations on breakouts (H-309, H-310 «не работает», H-189), inside the wild blow (H-491 «не ясно»: the liquidation comes about 1 s after our fill), after the mark's row (H-550 «не ясно»). New here: the other exchanges.

## Object
- Blows: every blow of 5 % of the study (3 970 on every contract, 1 October - 18 December 2026), less the 176 under the exchange's ban (`TK-1127/notice-trade-critic/ban.rs`), LYNUSDT out. **Only the open half** of the mark study's cut is read (blocks 1, 2, 3, 5, 6, 8, 10, 11, 12, 17, 21, 23, 26, 27 of 3 days from 1 October); of the other half only the number of blows and of liquidation rows.
- t = the ms at which the blow is known (the 2 % bounce of the live rule does not matter here: the question is asked at the first print 5 % away).
- Liquidations: the vendor's files of OKX, Bybit, Bitget, and Binance beside them. Clock: the exchange's own time of the row. A row counts for t only if it is **60 ms older than t for OKX (`В-373`), and the same 60 ms for the others**, so that nothing is read that a machine at Binance could not know. Bybit and Bitget may explain, they are no signal to trade on (`В-373`).
- Side: a holder closed in the stick's way (a short closed by buying in a rise, a long closed by selling in a fall). The meaning of the vendor's `side` is proved on each exchange by a stick up and a stick down, not taken from the docs.

## The label (fixed)
**Goes on** = after t the price makes a new extreme at least 1 % beyond the extreme at t before it turns 2 % back from its running extreme, within 60 s.

## Counted first (each may stop the page)
1. Of the blows of the open half: how many coins trade on each exchange that day, how many have at least one row of the stick's side in (t - 5 s, t - 60 ms], and the same 60 s before (the usual rate).
2. The vendor's holes: hours absent, exchanges whose rows stop, rows doubled; the vendor's clock against the exchange's: a liquidation of 100 000 $ and more must have its print on that exchange's own tape or in its candle.
3. **Under 100 blows with an OKX row and 100 without on coins that OKX trades, the word is not read** and the count is the answer.

## The word
**«Forced closing on OKX feeds the stick»** = among blows on coins that trade on OKX, the share that goes on is higher with an OKX row of the stick's side in (t - 5 s, t - 60 ms] than without, by 8 points and more, band above 0 (3-day blocks and coin-days, the wider; 4 000 draws, seed 1), at an equal push: cells = the size of the blow (thirds) x the $ the blow has eaten on Binance in the last 1 s against the coin's own hour (thirds), weighted by the blows with a row. The difference seen at 80 of 100 is said before the word is read.

## Rows without a word (eight)
The same with a Bybit row; a Bitget row; any of the three; Binance's own row (same 60 ms); $ of the rows of the three together by thirds; the last row under 0.5 s old against 0.5 - 5 s; the live list (price step under 0.01 %) alone; rises and falls apart.

## The end (a row of its own, only if the word can be read)
Moments inside a stick, from t to its extreme + 5 s, one a 100 ms: «no forced row anywhere for the last 0.5 s after there has been one» against the same silence of Binance's own prints at an equal way travelled: share of moments after which the extreme is not passed by over 0.5 % within 10 s.

## Traps named beforehand
- **A bigger stick has more of everything.** Without the cells this always says yes.
- **The others move after Binance:** their liquidations may be the stick's shadow, not its fuel. Told apart by order: rows whose own exchange had not yet moved 1 % when they came.
- **OKX prints liquidations late or in bundles:** its feed gives one row a second for a contract at the most by its documents (to be checked); the row's time is the time of the closing, not of the news. The delay from the closing to the news cannot be seen in these files: say so.
- **Coins that trade on OKX are the larger ones:** the answer does not speak for the rest.
- One night, one coin: the share of the largest day and coin beside each number.

Drop basis: the ban, LYNUSDT, coins the exchange does not trade, hours the vendor does not have; each counted with its cause. Tries: 1 word, 8 rows, 1 row of its own.
