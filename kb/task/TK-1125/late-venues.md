# TK-1125 H-513: which exchange is the latest in Binance's burst

**Parked** (owner, 23.12: «почему ты пошел вообще в межбирж если у нас нет ничего для этого?»). Kept as a count, not as a step: «goes on» in the table is the page's old word, H-512 is not run (OKX alone goes on, as H-515 with orders 60 ms late, В-373). To open it again, first a recorder of our own beside the exchanges (the receive times here are the vendor's), then the count of what Binance did after each print: whether it came back to the old price or the other exchange went to it is not known.

**Every set here is chosen with hindsight**: a blow is known only after it was made, so at Binance's half nobody can tell these blows from moves that stop. The counts say how much others traded at an old price, not that it could have been known. Owner: «в общем мой адвайс такой - искать взлом рынка в другом месте».

Set: the 1 070 blows after Bybit moved (12.11 08:20 UTC to 18.12). Behind = a print of the blow's taker side, from Binance's half + k ms up to the exchange's own half, at a price 1 % or more behind Binance's last (standing difference taken out). Code `src/wickentry/otherex/late.rs` (`alpha-wickentry other late`), tables `late-venues/`.

## Result: blows with 500 $ or more printed behind

| exchange | + 4 / 5 / 8 ms | distance | distance + 4 / 8 / 12 | without largest coin (at + 4) | Nov / Dec (at + 4) | word |
|---|---|---|---|---|---|---|
| bybit | 164 / 135 / 93 | 1 ms | 135 / 86 / 65 | 117 (EVAAUSDT 18) | 42 / 93 | goes on |
| okx_futures | 166 / 160 / 149 | 2 ms | 157 / 147 / 147 | 123 (AKEUSDT 34) | 70 / 87 | goes on |
| bitget_futures | 110 / 74 / 43 | 2 ms | 57 / 36 / 28 | 50 (EVAAUSDT 7) | 20 / 37 | goes on |
| aster_futures | 174 / 174 / 172 (+ 60: 60) | not known | - | at fixed + 4: 142 (EVAAUSDT 32) | at fixed + 4: 64 / 110 | not decided |
| hyperliquid_futures | 54 / 54 / 54 (+ 60: 51) | not known | - | at fixed + 4: 46 (ACEUSDT 8) | at fixed + 4: 21 / 33 | not decided |
| lighter | 5 / 5 / 5 | not known | - | at fixed + 4: 3 (ASTERUSDT 2) | at fixed + 4: 2 / 3 | 5 at every offset: under 24 at any distance |

For the three with a distance, at distance + 4: printed behind (others' turnover, all blows with any) bybit 1.386 M$, median 626 $ a blow, 69 coins with 500 $; okx 2.540 M$, 2 316 $, 63; bitget 0.410 M$, 890 $, 41. The second window (up to the half or 1 s): 134 / 182 / 66. For Bybit the + 4 / 5 / 8 counts equal the verifier's 164 / 135 / 93 (its + 0 row is over 441 blows, not 1 070).

## The distance

Rule: the most frequent lag of the exchange's half behind Binance's in the first 100 ms, plus 4 ms of ours. A server beside Binance gets the news at 0 and its order travels one distance; a server beside the other exchange gets the news after one distance and its order travels 0: the same sum. The measured lag also holds the other book's own reaction, so it is not the cable alone.

| exchange | city | trade time | lag: blows (1 ms bins, top) | blows at the mode / in 0-99 ms |
|---|---|---|---|---|
| Binance | Tokyo (AWS) | engine | reference | |
| bybit | Tokyo since 12.11 | engine, 1 ms | 1:157 2:152 3:101 4:73 5:53 | 157 / 826 |
| okx_futures | Tokyo, third-party probes ([1](https://www.tronweekly.com/okx-moves-trading-infrastructure-to-tokyo-with/)), not an OKX source | engine, 1 ms | 2:4 3:4 0:2 1:2 4:2 | 4 / 32: too few to measure. From both sides on ETH, SOL and DOGE (one hour on 13.11, 01.12, 10.12 and 16.12, exchange clocks) OKX answers Binance after 1 ms and Binance answers OKX within 0 - 2 ms, so about 1 ms. The median of 269 ms is the time OKX's price takes on the small coins, not a distance |
| bitget_futures | not confirmed (a vendor blog says Tokyo, [2](https://cloud.zenlayer.com/blog/crypto-trading-latency-tokyo)) | engine, 1 ms | 2:121 1:109 3:91 4:76 5:50 | 121 / 659 |
| aster_futures | not found | BTC 1 ms, the set's alt coins on a 50 ms grid | 73:14 78:13 83:13 | 14 / 409 |
| hyperliquid_futures | validators in Tokyo ([3](https://invezz.com/en-ae/news/2026/03/30/hyperliquid-traders-in-tokyo-gain-200ms-edge-over-global-rivals/)) | block time (no steps under 20 ms) | 87:1 | 1 / 1 |
| lighter | Tokyo per Tardis ([4](https://docs.tardis.dev/historical-data-details/lighter)) | 1 ms; engine or not is not documented | none | 0 / 0 |

OKX's word does not hang on its distance: 149 blows at + 8 and 137 at + 60. Aster's counts carry the grid: Binance's price is read at a stamp up to 50 ms off, either way not known.

## Coverage and the half

| exchange | coins listed (of 186) | blows covered | file missing / not listed | never made half | its half - Binance's, median / 90 % ms |
|---|---|---|---|---|---|
| bybit | 186 | 1065 | 0 / 0 | 0 % | 3 / 126 |
| okx_futures | 85 | 339 | 6 / 714 | 15.6 % | 269 / 585 |
| bitget_futures | 178 | 839 | 186 / 29 | 4.8 % | 3 / 76 |
| aster_futures | 161 | 872 | 56 / 65 | 15.9 % | 86 / 402 |
| hyperliquid_futures | 43 | 106 | 8 / 953 | 20.8 % | 322 / 959 |
| lighter | 29 | 62 | 70 / 916 | 35.5 % | 407 / 673 |

Bybit's 0 % is by the choice of the set: only blows whose half Bybit made are in it. The rest: another asset under the name (bybit 5, okx 10, bitget 6, aster 12, hyperliquid 3, lighter 13), no print before the blow (aster 65, bitget 10, lighter 9), price finer than 8 decimals (okx 1, SATS). Months: `summary.tsv`. A missing file makes bitget's counts a floor.

## Feed: recorder's time less the exchange's

| exchange | calm, median ms | first 100 ms after Binance's half | difference | 90 %: calm / rush | median of blows' own difference |
|---|---|---|---|---|---|
| bybit | 121.4 | 130.7 | 9.4 | 134 / 287 | 0.7 |
| okx_futures | 132.8 | 133.7 | 0.9 | 139 / 151 | 0.4 |
| bitget_futures | 129.9 | 133.6 | 3.7 | 151 / 176 | 3.4 |
| aster_futures (grid) | 176.1 | 181.4 | 5.2 | 197 / 208 | 2.2 |
| hyperliquid_futures (block, 28 blows) | 373.8 | 410.5 | 36.7 | 628 / 543 | 13.9 |
| lighter (3 blows) | 171.7 | 187.2 | 15.4 | 265 / 194 | 4.0 |
| Binance | not done: the pass reads no vendor file of Binance | | | | |

The level is the vendor recorder's path and clock, not ours; only the difference carries over. At the median it is under 10 ms for bybit, okx and bitget; bybit's slowest tenth goes from 134 to 287 ms.

## Units and check

- Price: the power of ten between the two last prints before the blow, then the standing difference within 5 %.
- Size: whole hours of quantity x contract size against the exchange's public 1 h candle (`late_units_check.py`): bybit 5/5, bitget 5/5, aster 4/4 (one 0.9991), hyperliquid 3/3 quantity (0.9993 to 1.0000; the candle has no $), okx 3/3 quantity (SATS' $ is lost to the 8-decimal cut: the excluded blow), lighter **not checked** (no candle returned). OKX contract sizes from its public instruments; 13 coins without one are dropped.
- Independent recompute (`late_check.py`, raw vendor files and Binance's dumped prints) of bitget blows 1202, 1467, 1630, 1647, 1797: lag, standing difference and $ from + 4 / 5 / 8 all the same.

Run (srv): `other_exchange.sh late`, 97 s, 1.64 GB from the vendor, peak 4.0 GB.
