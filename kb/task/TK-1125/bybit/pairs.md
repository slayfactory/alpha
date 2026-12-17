# TK-1125 Bybit tape pass, supplement: the same events on the two tapes? (measured, L = 0, seen data; fees maker 1.4 / taker 3.5)

A Binance fill and a Bybit fill of the same coin-day, k and side are a pair when their fill times are within 1 s (nearest). The levels come from each tape's own centre, so a pair is the same wick, not the same order.

| k · side | Binance fills | Bybit fills | Binance matched | Bybit matched | pairs: same outcome | pairs: net Binance / Bybit | pairs: sign of net equal |
|---|---|---|---|---|---|---|---|
| k 4 · buy under | 1170 | 1096 | 737 (0.63) | 727 (0.66) | 713 of 737 (0.97) | +8.5 / +10.3 | 713 of 737 (0.97) |
| k 4 · sell over | 1258 | 1180 | 784 (0.62) | 765 (0.65) | 748 of 784 (0.95) | -54.4 / -55.7 | 752 of 784 (0.96) |
| k 8 · buy under | 247 | 233 | 167 (0.68) | 166 (0.71) | 163 of 167 (0.98) | +60.9 / +60.6 | 161 of 167 (0.96) |
| k 8 · sell over | 317 | 293 | 219 (0.69) | 208 (0.71) | 207 of 219 (0.95) | -26.3 / -22.9 | 211 of 219 (0.96) |
| k 16 · buy under | 25 | 24 | 15 (0.60) | 15 (0.62) | 14 of 15 (0.93) | +114.7 / +161.3 | 13 of 15 (0.87) |
| k 16 · sell over | 57 | 53 | 43 (0.75) | 38 (0.72) | 41 of 43 (0.95) | -79.4 / -75.3 | 40 of 43 (0.93) |

## How fast the returns come (L = 0): share of returns resolved within

| k · tape | returns | ≤ 4 ms | ≤ 100 ms | ≤ 1 s | ≤ 10 s | ≤ 60 s | median s |
|---|---|---|---|---|---|---|---|
| k 4 · Binance | 1677 | 0.030 | 0.032 | 0.040 | 0.098 | 0.374 | 95.6 |
| k 4 · Bybit | 1532 | 0.001 | 0.004 | 0.012 | 0.065 | 0.354 | 102.5 |
| k 8 · Binance | 316 | 0.041 | 0.044 | 0.066 | 0.104 | 0.310 | 118.2 |
| k 8 · Bybit | 285 | 0.000 | 0.000 | 0.011 | 0.060 | 0.281 | 135.9 |
| k 16 · Binance | 28 | 0.107 | 0.143 | 0.179 | 0.250 | 0.393 | 120.9 |
| k 16 · Bybit | 27 | 0.000 | 0.000 | 0.000 | 0.074 | 0.185 | 229.2 |
