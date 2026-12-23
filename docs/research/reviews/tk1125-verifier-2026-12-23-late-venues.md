# TK-1125 verifier: which exchange is the latest in Binance's burst (H-513), 23.12.2026

Object: `t3/tk1125-late-venues` @ 1df2434de90c3fabbd4d5587efbdb5ec26710f3e (16 files, note `kb/task/TK-1125/late-venues.md`).
**Verdict: LAND, with three texts to change.** The note's numbers are right. Its first lines say hindsight, but not that the line is parked nor that it needs a recorder of ours.
Scope vs owner words: «почему ты пошел вообще в межбирж если у нас нет ничего для этого?» - the line is parked, so this check was cut to the note's own numbers and first lines; «для того чтобы считать межбирж нужно учитывать задержки фидов на гео» - the distance to OKX is measured below, our own feed's delay is not.
Speed first: nine blows of three exchanges from raw files in 10 s; three OKX blows against OKX's history in 11 s; the distance script 100 s.
CI of the head SHA: GC success, Quality success.

## 1. The note's numbers
- Raw files of both exchanges, own code: 5 OKX blows (1404, 1452, 1584, 1727, 3329), 2 Bitget, 2 Aster (1639, 2224). Lag, standing difference and $ from + 4 / 5 / 8 ms equal on 9 of 9.
- Bybit's 164 / 135 / 93 are my own count of H-509.
- Blows with 500 $ and more at every offset, recounted from `per-blow.tsv`: equal for all six exchanges. The rows by month, without the largest coin, of the second window, the lag bins, the coverage and the feed: equal to the tables; the six tables are the files on srv (md5).

## 2. OKX's trade file (A.2)
Three blows (AKE 1404, IMX 1727, KGEN 3329) against OKX's public `history-trades`: 607 trades matched by id; `trade_time` less OKX's own `ts` is 0 ms on 607, price, size and taker side equal on 607. OKX states `ts` as the time of the fill. One trade a row, no id skipped (364 of 364, 228 of 228, 131 of 131). The contract sizes used (100, 1, 10 coins) are the ones of OKX's instrument list.

## 3. OKX's distance (A.3)
`/data/tk1125/geo/dist_okx.py` read and repeated: ETH, SOL, DOGE, 14:00 - 15:00 UTC of 13.11, 01.12, 10.12, 16.12, exchange clocks. OKX after Binance: 1 ms on all four days. Binance after OKX: 0 / 0 / 2 / 2 ms, with no separate peak farther out. Bitget 2 / 1 / 1 / 1 and 0.
- Can be said: a clock error moves the two answers in opposite ways and leaves their sum, so 1 - 3 ms for both ways together: OKX is not more than about 1.5 ms from Binance.
- Cannot be said: anything from the mode of 4 blows; a distance for the small coins from their lag (269 ms is the time OKX's price takes there); our own delay to any of these feeds.

## 4. A.1 is not counted
Whether Binance came back to the old price 100 ms, 1 s and 5 s later, or OKX went to Binance: dropped with the parking, no number exists. So 157 / 149 / 137 blows of OKX must not be read as «a late price»: they may as well be Binance's own hole.

## Exact texts for `kb/task/TK-1125/late-venues.md`
1. Directly under the title, before «**Every set here is chosen with hindsight**», add:
   «**Parked** (owner, 23.12: «почему ты пошел вообще в межбирж если у нас нет ничего для этого?»). Kept as a count, not as a step: «goes on» in the table is the page's old word, H-512 is not run. To open it again, first a recorder of our own beside the exchanges (the receive times here are the vendor's), then the count of what Binance did after each print: whether it came back to the old price or the other exchange went to it is not known.»
2. In the table of distances, row okx_futures, replace «4 / 32: **no real peak**» by:
   «4 / 32: too few to measure. From both sides on ETH, SOL and DOGE (one hour on 13.11, 01.12, 10.12 and 16.12, exchange clocks) OKX answers Binance after 1 ms and Binance answers OKX within 0 - 2 ms, so about 1 ms. The median of 269 ms is the time OKX's price takes on the small coins, not a distance».
3. Under the coverage table add: «Bybit's 0 % is by the choice of the set: only blows whose half Bybit made are in it.»

## Not checked
A.1; Hyperliquid and Lighter from raw files; the recorder's times from raw files; the cities.
