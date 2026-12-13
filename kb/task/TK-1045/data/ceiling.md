# TK-1045 ceiling count (descriptive; seen data; no lever P&L)

Base 615 trades: stops 42 (avg -1.555 %), small minuses 239 (avg -0.123 %), wins 334 (avg 0.435 %); months 15.46. BTC minute data complete for 615 of 615 trades.

- life stop: median 841 s, share > 60 s 93 % (n 42), share > 600 s 69 %
- life small: median 30 s, share > 60 s 40 % (n 239), share > 600 s 12 %
- life win: median 35 s, share > 60 s 43 % (n 334), share > 600 s 11 %

## H-407: trades the BTC trigger fires on while open (n of class; stops / small minuses / wins; 2025 | 2026 of all)

| D bps (drop since entry) | X bps (bounce off the low) | fires n | stops fired / 42 | small minuses / 239 | wins / 334 | median age at fire s | stop ceiling pp a month (n_stops × avg stop / months) | win cost pp a month (n_wins × avg win / months) | 2025 | 2026 |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 5 | 174 | 33 | 57 | 84 | 142 | 3.32 | 2.36 | 80 | 94 |
| 0 | 10 | 115 | 22 | 37 | 56 | 213 | 2.21 | 1.58 | 52 | 63 |
| 0 | 20 | 57 | 11 | 18 | 28 | 440 | 1.11 | 0.79 | 31 | 26 |
| 0 | 30 | 27 | 4 | 9 | 14 | 544 | 0.40 | 0.39 | 11 | 16 |
| 30 | 5 | 28 | 4 | 7 | 17 | 647 | 0.40 | 0.48 | 12 | 16 |
| 30 | 10 | 24 | 4 | 6 | 14 | 1097 | 0.40 | 0.39 | 11 | 13 |
| 30 | 20 | 11 | 0 | 3 | 8 | 1560 | 0.00 | 0.23 | 6 | 5 |
| 30 | 30 | 9 | 0 | 3 | 6 | 1078 | 0.00 | 0.17 | 4 | 5 |
| 60 | 5 | 14 | 1 | 3 | 10 | 1377 | 0.10 | 0.28 | 8 | 6 |
| 60 | 10 | 13 | 1 | 2 | 10 | 1424 | 0.10 | 0.28 | 8 | 5 |
| 60 | 20 | 5 | 0 | 1 | 4 | 2037 | 0.00 | 0.11 | 3 | 2 |
| 60 | 30 | 3 | 0 | 1 | 2 | 2579 | 0.00 | 0.06 | 1 | 2 |
| 100 | 5 | 5 | 0 | 0 | 5 | 1177 | 0.00 | 0.14 | 3 | 2 |
| 100 | 10 | 4 | 0 | 0 | 4 | 1331 | 0.00 | 0.11 | 3 | 1 |
| 100 | 20 | 1 | 0 | 0 | 1 | 1560 | 0.00 | 0.03 | 1 | 0 |
| 100 | 30 | 0 | 0 | 0 | 0 | nan | 0.00 | 0.00 | 0 | 0 |

Twin by price alone (the coin's own minute close >= Y bps above its own low since entry; no BTC):

| Y bps | fires n | stops fired / 42 | small minuses | wins | median age s |
|---|---|---|---|---|---|
| 30 | 146 | 38 | 46 | 62 | 127 |
| 60 | 100 | 38 | 28 | 34 | 232 |
| 100 | 69 | 37 | 12 | 20 | 362 |

Liquidation hour files (union of the three roots) present for the fire hour and the hour before at cell D 60 / X 10: 13 of 13 fires.

Opposite direction (hold, not cover): base exits that happen while BTC is >= D bps below its high since the entry reference AND within 5 bps of its low since then (BTC still making lows), by the base's exit kind:

| D bps | trades in state | rt exits | trail exits | stops | small minuses | small wins/wins |
|---|---|---|---|---|---|---|
| 30 | 20 | 15 | 4 | 1 | 9 | 10 |
| 60 | 5 | 4 | 1 | 0 | 0 | 5 |

Liquidation context at the fires of D 30 / X 10 (24 fires): BTC liquidation notional in the 10 min before the fire — hour file missing for 0; of 24 covered: >= $1 M 2, >= $5 M 1, >= $20 M 0, median $239,975.

## H-383: raw 24 h coin path from the lot-0 fill (R = 2,5 %), reach +kR before an insurance stop S; per year n | n of 614 complete windows

| S % (None = no stop) | k (+kR) | price % | reach n (2025 · 2026) | share of complete windows % | of which the base's own life reaches it |
|---|---|---|---|---|---|
| 2.5 | 3 | 7.5 | 183 (70 · 113) | 30 | 0 |
| 2.5 | 4 | 10.0 | 139 (49 · 90) | 23 | 0 |
| 2.5 | 6 | 15.0 | 66 (24 · 42) | 11 | 0 |
| 6.0 | 3 | 7.5 | 278 (102 · 176) | 45 | 0 |
| 6.0 | 4 | 10.0 | 216 (74 · 142) | 35 | 0 |
| 6.0 | 6 | 15.0 | 105 (37 · 68) | 17 | 0 |
| 10.0 | 3 | 7.5 | 320 (124 · 196) | 52 | 0 |
| 10.0 | 4 | 10.0 | 247 (89 · 158) | 40 | 0 |
| 10.0 | 6 | 15.0 | 122 (47 · 75) | 20 | 0 |
| None | 3 | 7.5 | 352 (135 · 217) | 57 | 0 |
| None | 4 | 10.0 | 271 (97 · 174) | 44 | 0 |
| None | 6 | 15.0 | 131 (50 · 81) | 21 | 0 |

Own life of the base: MFE >= 6 %: 2, >= 7,5 %: 0, >= 10 %: 0, >= 15 %: 0 of 615.

SMA20 state at the first 1-h bar close after the touch (no stop, S None), and hours from the touch to the first close >= SMA20:

| k | reach n | hold ON | exit at the first close | no history (< 20 bars) | exits by SMA inside the 24 h cap n | median hours touch -> exit | touch age median h |
|---|---|---|---|---|---|---|---|
| 3 | 352 | 342 | 4 | 0 | 195 | 9.4 | 6.3 |
| 4 | 271 | 262 | 4 | 0 | 140 | 9.6 | 8.0 |
| 6 | 131 | 127 | 2 | 0 | 57 | 10.1 | 9.8 |

Hindsight size bound (24 h trough from the lot-0 fill, % of price) for trades that reach +6R with no stop: mean / sum, and the same for all 614 windows (always-fires beside it):

- reach +6R: n 131, mean trough 24.0 %, sum 3144 %; all windows: n 614, mean trough 10.9 %, sum 6689 % (sum of % of price over trades, not pp of the deposit; hindsight, never an estimate)
- coin history < 20 hourly bars before the entry: 0 of 615 trades (the SMA20 warm-up would be short)
