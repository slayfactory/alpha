# TK-1125 / H-507: PS-1513 amended - where Bybit's prints come from (draft, before any count)

**Why.** `public.bybit.com` answered 403 to our server after about 125 of 551 contracts, twice (23.12). A refusal by the source is not gone round. No blow of Bybit is counted yet, no $ is joined.

**Owner words.** «Попробуй взять из hft какого то там подрядчика. У нас ключ есть сравни с бинансом» · «пока продолжай покать перекапывать»

**The new source.** CryptoHFTData's own recording of Bybit's public trade stream (exchange id `bybit`, 1 644 names), the vendor whose Binance books we already read. One file an hour: trade time in ms, price, size, taker side. Probed 23.12: hours of 1 and 23 October, 5 and 10 November, 18 December are there; IRYSUSDT 23.10 19:00 UTC holds 1 555 462 prints.

**What it changes in PS-1513, and nothing else is changed:**
1. **Files.** An hour is asked for only if it lies in what the engine reads around two neighbouring hourly candles that span 5 % or more; the day before (step, 1 000 prints) only for a coin-day with a blow of 5 %. The turnover of the day before is Bybit's own, from its hourly candles.
2. **`RPI` is not in these files.** Such prints stay. Their share, and the blows of 5 % with and without them, are printed on the coin-days whose public file we hold.
3. **A recording can have holes, and they sit where prints rush: in the hours of the blows.** Every hour read is held against Bybit's own hourly candle: size summed, high, low. An hour is `holed` with under 99 % of the candle's size, or a high or low that differs. A lot whose window from 60 s before the blow to its exit touches a `holed` hour is a row and not in the word. The share of `holed` hours is printed for all hours read and for the hours with a blow apart, by month. Over 10 % of the hours with a blow: stop, the coordinator decides before any $.
4. **Gate before the counts.** PIPPINUSDT 12.11, SHIB1000USDT 05.11, ETHUSDT 20.11 against the public files already read (4 321, 25 952, 1 606 547 prints): prints, first, last, high, low, size, joined rows; any difference is named by its cause.
5. **Clock.** The trade time is the exchange's own ms, as in the public file; the time the vendor received a print is not used.

**What it opens.** The same vendor holds Bybit's books of the same hours: on «Yes» the real price of the lots can be read at once. Bitget (1 275 names) and OKX (685) are there too: a third tape for the same frozen rule, a page of its own.

## Drop basis
| what goes | whose notion | formula | checked as a detector | count removed |
|---|---|---|---|---|
| lots that touch a `holed` hour, out of the word only | ours: a missing print makes a fill or a stop unseen | under 99 % of the candle's size, or another high or low | hours with and without a blow side by side | printed in the blind stage, kept as a row |
| all rows of PS-1513's own table | as there | as there | as there | as there, `RPI` apart (point 2) |
