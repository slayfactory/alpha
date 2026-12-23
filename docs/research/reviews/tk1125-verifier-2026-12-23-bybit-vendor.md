# TK-1125 verifier: t3/tk1125-bybit-vendor @ d6b120618ee70ad8b86df8268dbadaa8cdc8c462 (H-507, PS-1513 as amended by PS-1516), blind stage of November

Counted by my own scripts from the stored Bybit tape (`/dev/shm/tk1125-bybit/store`), the Binance tick store and the cached candles. No $ and no R was read, no print downloaded, no engine run, no host asked.

Verdict: LAND. Every count I recounted is equal. The decision (October and 1 - 18 December not run, the word not read) stands with room.

## 1. Kinds
- My detector finds the stage's 622 blows: 620 at the same ms, 2 (AKEUSDT, HANAUSDT) 9 and 154 ms earlier, only because I let a move of 4.9999999 % count as 5 %. Kinds of the 620: `both` 496, `near` 97, `own` 24, no tape 3; the two left are one `own` (AKEUSDT) and one `both` (HANAUSDT). So 25 / 97 / 497 / 3.
- Lots by kind and step a grid: `own` 2.0 fine (TAUSDT, two blows, both under 1 M$) + 2.0 other; `near` 13.0 + 19.75; `both` 50.5 + 155.5. Fine and 1 M$ under `own`: 0.
- Wrong clock: Bybit moved by -30, -5, +5, +30 s against Binance gives 23, 24, 25, 27 `own` of 620. With the window cut from 60 s to 2 s: 42 `own`, 16 of them fine, 8 fine and 1 M$. The clock and the window cannot hide 100.
- Wrong name: the price of each blow against Binance's one second before is 1 (or 1 000 for 1000TAGUSDT / TAGUSDT, the only name that differs among the blows). No pair of different coins.
- Wrong side: 10 of the 24 `own` have a Binance move of 2.5 % or more the OTHER way in the window. They stay `own` by the rule.
- Missing Binance day: only PUFFERUSDT (3 blows, 2 lots a grid). Its Binance tape ends on 8 April 2026, so it is not a coin with a Binance twin in November. It changes nothing.
- The step rule is right: a plain common divisor of the prices would call 235 blows fine instead of 170, through 1 - 224 prints a day off the grid (at most 0.09 % of the prints).
- Beside the brief: 9 of the 24 `own` blows START 2 % or more away from Binance's price and fall TOWARDS it (EIGENUSDT, XNYUSDT, INITUSDT ...). They are the way back of Bybit's own spike, not a break from the common price. 15 start at Binance's price.

## 2. October and 1 - 18 December
An `own` blow leaves a mark on the hourly candles: Bybit's high or low sticks out of Binance's (scaled by the close). 20 of November's 24 `own` blows sit in a pair hour that sticks out by 2 % or more.

| | October | November | 1 - 18 December |
|---|---|---|---|
| pair hours of 5 % | 21 596 | 18 718 | 18 930 |
| stick out by 2 % or more | 96 | 102 | 117 |
| of them fine step and 1 M$ | 21 | 39 | 13 |

- By that ratio all days would hold about 77 `own` blows and 12 lots a grid of every step, about 6 of the fine step (model: November's lots x 315 / 102).
- The generous cap: 73 such hours over all days, 88 with the 4 of 24 the mark misses, even if every hour held an `own` blow and every order filled. Under 100.
- From the tape itself: November has 7 `own` blows of the fine step and 1 M$, none with a fill. The decision does not change.

## 3. The clocks row
- Recounted from the tapes: 225 / 25 / 246 of 496 (stage 226 / 25 / 246 of 497). Right.
- **The three counts are RAW: the median of the day is not taken off them** (`set_clock` counts before the correction exists). With it off: Binance first 145, Bybit first 26, within 325. The fall is an artefact of the 30 ms line, not a weaker lead: the second hump stands at 33 - 39 ms, just over the line, and two of the 21 daily "medians" are 17 and 26 ms, which are single slow blows and no clock.
- Binance's half is taken from the FIRST 5 % blow of the 60 s window; from the nearest one the row is 214 / 25 / 259.
- The shape decides, both exchanges timed from one common start to 2.5 %: two humps, 0 to +12 ms (202 blows, top at +1) and +28 to +50 ms (193, top at +35). The mirror place, -50 to -28 ms, holds 11.
- Lead of the exchange or of the clocks: of the exchange. A clock error would move both humps together, and the clocks agree: after a round minute the prints of both exchanges rise in the same 5 ms step (438 contract-days). The gap between the humps is about the flight Tokyo - Singapore (my knowledge, not measured here).
- So: in about 4 of 10 common blows Bybit follows Binance by one flight; in about 4 of 10 both move inside 12 ms, too fast for one to have caused the other; Bybit leads in about 1 of 20.
- **Concentrated:** UAIUSDT gives 84 of the 221 blows with Binance 20 ms or more ahead, 6 November alone 59. Without UAIUSDT 137 / 242 / 27 (ahead / same / behind, line at 20 ms). Each contract weighted equally: 24 % / 67 % / 9 %. Ahead less behind, contracts redrawn, 90 %: +0.18 to +0.55. The sign holds, the size is a few coins'.
- A new question should use a line at 20 ms, the nearest blow, no daily correction, and counts by contract.

## 4. Code and tests
- The hole test recounted on 50 contracts, 310 031 minutes: 3 994 named minutes, 12 holed, the same 12 as the stage. The file gives 11 071 named, 48 holed, as the note says.
- No code asks `public.bybit.com` (two comments name it). Hosts asked: `api.cryptohftdata.com`, `api.bybit.com`. The key: environment only, marked sensitive, sent in a header to the vendor's host only, in no url and no message. The client is `book::fetch`'s.
- Shared files: `Detector::default()` keeps the old move and windows, `url()` gives the same text. Nothing stored changes.
- Tests notice a broken joining, order, side, double row, missing or short hour, hour chooser, page cover, half-way print and exit side.
- **Not noticed by a test, not a RETURN:** (a) `gap()` between two runs of read hours (`coin.rs`, `run_of`). Without it the first print after a pause is held against one from hours before: 25 more blows, 24 of them `own`, twice the deciding kind. (b) the 2.5 % and 5 % lines of `kind()`. My recount covers both for November; a run of other days needs the tests first.
- CI on the head: GC and Quality success. Merges cleanly into master 8629d71f8 (22 files, `stophole` kept).

## 5. AKEUSDT 13 November
- 3 947 087 public rows, 2 253 759 joined prints against 2 253 059 in the store. The missing ones lie in two minutes, 06:42 and 09:00. Both are marked `holed`.
- 06:42: 421 prints, high and low equal, the nearest blow 576 s later. 09:00: 279 prints, the low 0.004968 instead of 0.00496, 2 374 s after the nearest blow.
- So 22 of 22 blows equal and 1 622 missing rows fit together: no hole touches a blow, its reference or its extreme.

Scope vs owner words: «сравни с бинансом» is answered for November (4 % of Bybit's blows are its own); «искать взлом рынка в другом месте» - this place holds too few trades of its own by a wide margin.
Speed first: every script under a minute but one check of 95 s at most, at most 3 niced processes; no engine lock.
Not checked: the vendor's files themselves (only the stored tape), `bybit price` (not run by the stage), the counts of fetched hours and bytes, no mutant built in CI.

LAND t3/tk1125-bybit-vendor d6b120618ee70ad8b86df8268dbadaa8cdc8c462
