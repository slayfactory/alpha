# TK-1125 critic: Bybit's prints from the vendor's recording (`bybit-vendor-draft.md` @ 5cb068c7a, amends PS-1513, H-507), 23.12.2026

**FIX, 7 texts; PASS once they are in word for word. The source is good: 359 of 360 sample minutes equal Bybit's own candle to the unit, the hour with 40 blows and 1.56 M prints included. The test for holes is not: a hole of 5 s at a blow passes it in 39 of 40 cases. The one-minute candle, size equal to the unit, sees 40 of 40.**

Scope vs owner words: «Попробуй взять из hft какого то там подрядчика. У нас ключ есть сравни с бинансом» - followed: the source changes, the rule does not.
Speed first: two small Rust probes, seven held public days and six vendor hours in under a minute; 19 candle requests to `api.bybit.com`, none to `public.bybit.com`; no lock, no engine, no $.
Drop basis: «lots that touch a `holed` hour» is the wrong detector and the wrong size (97 % of lots live inside one hour, 2 - 3 minutes of it); text 7.
False positive: a hole after the entry hides a stop and lifts the $; text 5 charges every touched lot as a stop.
False negative: with the bare high and low of a minute candle 117 of 360 whole minutes would be called holed; text 3 takes the last close in.

Measured on the vendor's hours IRYSUSDT 01.10 00h, 23.10 19h, 10.11 05h, 18.12 23h, BTCUSDT 23.10 19h, SHIB1000USDT 05.11 10h (UTC) unless said otherwise.

## 1. Does a recording change the word, and which way
- **Whole where we could look.** Size by minute equal to the unit in 359 of 360 minutes; no print twice. The one short minute is the last of the IRYSUSDT hour: 28 300 of 531 128 140 coins.
- That is the file's edge: files are cut by the time the vendor received a print, 84 - 119 ms after the trade. Four prints of 71 and 38 ms before the hour lie in this hour's file, so its own last ones should lie in the next (that file was not read).
- Direction of a hole, my reasoning, not counted: after the entry it hides a stop (up); at the second touch it hides a fill, more often of a lot the price runs through (up); inside the blow it hides the blow (fewer lots) or brings the extreme nearer. The errors lean up, so a «Yes» needs the guard, not a «No».
- **`RPI` stays and cannot be told apart** (every row says `Market`). It is not small: 25, 33 and 44 % of the size on 3 of 7 held public days, none on the other 4. Bybit's candle counts it: with it the 7 days equal the daily candle, without it 56 - 75 %.
- For the rule it hardly matters: on the held days with `RPI` and blows (AKEUSDT 13.11, RLCUSDT 06.10) all 29 blows of 5 % stand at the same ms with and without it, 27 of 29 with the same extreme, two 29 and 67 bps farther out.
- An `RPI` print is 4 - 5 bps better for the taker in the minutes of the blows and is 8 % of the rows there: about 0.4 bps of a lot as a gift at the exit (model). An order by API never meets it.

## 2. What the hole test sees
A hole cut on purpose from each of the 40 blows of the IRYSUSDT hour on (5 % in 1 s, one a minute and side):

| hole | draft: hour under 99 % or another high / low | hour at 99.9 % | minute at 99 % | **minute equal to the unit** |
|---|---|---|---|---|
| 0.2 s | 0 of 40 | 5 | 23 | **40** |
| 1 s | 0 | 11 | 39 | **40** |
| 5 s | **1** | 33 | 40 | **40** |
| 10 s | 3 | 40 | 40 | **40** |
| 30 s | 23 | 40 | 40 | **40** |

- Five seconds at a blow are 0.2 % of the size of such an hour (median), 1.0 % at most.
- A candle of Bybit opens at the last close, and its high and low take it in. Bare prints then differ in 117 of 360 whole minutes; with the last close taken in, 333 of 333 are equal. The same trap stands in the hourly test (the open differs in 4 of 6 hours).
- Cost: one request gives 1 000 minutes, so one a blow is enough.

## 3. The bar «over 10 % holed: stop»
- It counts hours; the word is made of lots. On Binance's fine lots 10 % of the coin-hours carry 56 % of the sum with 17 % of the lots.
- If the hidden lots are all stops (-0.97 R), at 150 lots: 10 % hidden = 14.5 R = 0.57 standard errors, and 38 % of the «half of Binance's mean» that refutes; 5 % = 0.28 and 19 %; 2 % = 0.11 and 8 % (stored lots, blocks of 3 days; model for 150 lots).
- «Hours with a blow» is circular: a blow that fell into a hole is not on the tape, and its hour is counted as calm.

## 4. Moved without being said
1. The step: PS-1513 takes the last day before with 1 000 prints or more (the program looks up to 14 days back); the draft asks only for the day before.
2. The bar of 1 M$: the program summed it without `RPI`; the hourly candle has it in, up to 1.8 times more. The 1 000 prints too.
3. The gate cannot pass as written: 4 321, 25 952 and 1 606 547 are joined prints with `RPI` out; the vendor's have it in. And none of the three days is chosen for a blow.
4. Three of the 551 contracts are not in the vendor's list: FUNUSDT, PUMPUSDT, ZKJUSDT.
5. A contract without candles «is asked for whole» in PS-1513; the draft says nothing, and without candles there is no hole test.

## Texts, word for word
1. **Point 1**, added: «The step is taken as in PS-1513: the last day before with 1 000 prints or more, up to 14 days back; the days with too few prints are passed over. A file is cut by the time the vendor received the print, so the file of the next hour is read too and every print is put into its hour by its trade time. All lots come from this one source; what was fetched from the public files is used in the gate only. FUNUSDT, PUMPUSDT and ZKJUSDT are not in the vendor's list: missing, printed. A contract without candles is a row and not in the word.»
2. **Point 2**, whole: «`RPI` prints are in these files and cannot be told apart; they stay, in the rule, in the 1 000 prints of the step and in the turnover. On seven held public days they are 25 - 44 % of the size on three and none on four; the 29 blows of 5 % there are the same ms for ms without them, the extreme is the same in 27 (critic's count). The turnover from the candles has them in, up to 1.8 times PS-1513's: the bar stays 1 M$, a row at 1.8 M$ stands beside.»
3. **Point 3**, from «Every hour read» to «differs»: «Every minute from 5 minutes before a blow to the minute after the exit (without a lot: after the end of the order's life) is held against Bybit's own ONE-MINUTE candle: the size summed by trade time is equal to the unit, the high and the low are equal once the last close is taken into both. A minute that differs in anything is `holed`; a file that is absent while the candle has size makes its minutes `holed`. The hour's sum is printed too and decides nothing.»
4. **Point 3**, the share: «The minutes of the blows are named by the candles, not by the tape: one-minute candles, alone or with the one before, that span 5 % or more, in the hours asked for. Printed by month: such minutes, how many of them are `holed`, how many hold no blow on the tape; the same share for the other minutes; blows, orders without a fill and lots that touch a `holed` minute, by kind.»
5. **Point 3**, the bar: «Over 5 % of the minutes of the blows, or of the `own` blows of the fine step, `holed`: stop, the coordinator decides before any $. At 5 % or under the touched lots are a row and not in the word, and a "Yes" stands only if the lower edge stays above zero with every touched lot, and every touched order without a fill, entered as a full stop (-5 $).»
6. **Point 4**, whole: «Gate before the counts, on public days we hold with `RPI` left IN (`/data/bybit-tape/raw`): AKEUSDT 13.11 (25 blows of 5 %, `RPI` 25 % of the size), ESPORTSUSDT 01.11 (17, none), RLCUSDT 06.10 (4, 33 %), the hours with blows and one calm hour each: rows, joined prints, first, last, high, low, size, the order inside a millisecond, the list of blows and their extremes, all equal; any difference is named by its cause. `public.bybit.com` is not asked.»
7. **Drop basis**, first row: «lots that touch a `holed` minute, out of the word only | ours: a missing print hides a fill or a stop | size not equal to the one-minute candle, or another high / low with the last close taken in | tried by the critic: holes of 0.2 to 30 s cut into 40 blows, 40 of 40 seen; whole minutes called holed 0 of 333 by price, 1 of 360 by size (the file's edge) | printed in the blind stage, kept as a row».

«And nothing else is changed» holds once texts 1 and 2 are in.

Development: with the candle as the witness the gate is cheap for any venue. The Bitget and OKX tapes named in the draft can get the same one-minute test before anybody plans a page on them.

## Not checked
- One vendor hour with blows, one contract. Whether other rushes were recorded as well is what the blind stage will tell.
- The vendor's hour against a public file of the same hour, row for row: none is held for the sample hours; the candle stood in for it.
- That the 28 300 coins lie in the next hour's file; the order of prints inside a millisecond.
- How much a hole would move the $ on Bybit: not scored, no $ was joined.

## Reproduce
srv `/data/tk1125/critic-recheck/bybit-probe/`: `src/main.rs` (vendor hour against candles, holes cut in), `src/bin/public.rs` (public day, `RPI`), candles `k_*.json`, `d_*.json`, outputs `o_*.txt`, `r_*.txt`; `../v1.py`, `../v1.txt` (stored Binance lots). The probes are a crate of their own beside the repository, not under `src/`.
