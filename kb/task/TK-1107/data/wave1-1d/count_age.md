# COUNT-AGE (O20) — the age at which the price first prints below L, by class, at 30 s / 60 s / 5 min / 30 min

Source: `path_trades.csv` of the pass P-PATH (tick store, the 639 K0N + e first-come trades 01.08.2025 – 10.12.2026). Labels: **измерено** on seen data, not pre-registered; directions, no verdict. Money = stored engine net, % of the deposit, position = deposit, no leverage (fee: engine, VIP 3; delay 4 ms): the base outcome of the touched trades, not the P&L of an action. Counts and sums only.

Trades: seen 615 (stops 42 · small minuses 239 · wins 334); the 27 days 14.11 – 10.12: 24 (stops 4 · small 12 · wins 8); window complete to +24 h (`full24`): 636 of 639.

## 1. The facts of O20 as counts (life = from the entry to the exit)

| group · class | n | printed below L in life | never printed below L in life | never 10 bps our way in life | never 10 bps our way within 60 s of life |
|---|---|---|---|---|---|
| seen 615 · stop | 42 | 0 | 42 | 32 | 35 |
| seen 615 · small | 239 | 214 | 25 | 8 | 55 |
| seen 615 · win | 334 | 332 | 2 | 0 | 71 |
| 27 days · stop | 4 | 0 | 4 | 3 | 3 |
| 27 days · small | 12 | 10 | 2 | 1 | 8 |
| 27 days · win | 8 | 8 | 0 | 0 | 1 |

Depth below L reached in life (bps of L; positive = below L), by class — counts in bins and the quartiles 25 / 50 / 75 (the «middle of the spread» of the critic's count; seen 615):

| class | n | never below L | 0 – 10 | 10 – 30 | 30 – 100 | ≥ 100 | quartiles 25 / 50 / 75 |
|---|---|---|---|---|---|---|---|
| stop | 42 | 42 | 0 | 0 | 0 | 0 | -18 / -15 / -9 |
| small | 239 | 25 | 88 | 81 | 44 | 1 | 4 / 10 / 23 |
| win | 334 | 2 | 7 | 25 | 141 | 159 | 52 / 92 / 159 |

Age of the first print below L (24 h window from the entry, after the exit too), seen 615, counts by class:

| class | ≤ 30 s | 30 – 60 s | 1 – 5 min | 5 – 30 min | 30 min – 24 h | never in 24 h |
|---|---|---|---|---|---|---|
| stop | 0 | 1 | 0 | 5 | 30 | 6 |
| small | 127 | 24 | 41 | 35 | 12 | 0 |
| win | 212 | 23 | 51 | 39 | 9 | 0 |

Checks against the plan and the critic (seen 615): stops that reached +250 bps against the entry in life (the engine's 2.5 % stop was hit by a print): 42 of 42; touched at the first 5 min / 30 min / 1 h close (open at the close, to the ms): 5m 227 · 30m 79 · 1h 43; with a 1 s margin (open more than 1 s after the close): 5m 222 · 30m 79 · 1h 43 (the plan's 222 / 79 / 43 are the 1 s margin at 5 min and the exact count at 30 min / 1 h: five 5-min trades exit 27 – 640 ms after the close).

## 2. The age table — the 615 seen trades

Cell = n · Σ pnl % of the deposit of the trades the form touches (base outcome). «of 100 firings on stops» = stops ÷ all fired × 100; base = stops ÷ all trades of the group.

| T | class | n | open at T (no price condition) | printed below L by T | fire L: not below L by T | twin tw0: above the entry at T | twin tw10: never 10 bps our way by T |
|---|---|---|---|---|---|---|---|
| 30s | stop | 42 | 40 · -62.79 | 0 | 40 · -62.79 | 40 · -62.79 | 35 · -55.13 |
| 30s | small | 239 | 119 · -12.39 | 15 | 104 · -11.01 | 82 · -8.32 | 72 · -7.76 |
| 30s | win | 334 | 173 · +89.24 | 52 | 121 · +53.39 | 112 · +53.56 | 90 · +41.06 |
| 30s | all | 615 | 332 · +14.06; stops of 100 open 12.0 | 67 | 265 · -20.41; stops of 100 firings 15.1 (base 6.8) | 234 · -17.55; 17.1 | 197 · -21.83; 17.8 |
| 60s | stop | 42 | 39 · -61.43 | 0 | 39 · -61.43 | 38 · -60.18 | 33 · -52.52 |
| 60s | small | 239 | 96 · -9.79 | 13 | 83 · -8.50 | 75 · -7.59 | 53 · -5.32 |
| 60s | win | 334 | 145 · +72.92 | 47 | 98 · +43.94 | 94 · +42.75 | 71 · +31.94 |
| 60s | all | 615 | 280 · +1.69; stops of 100 open 13.9 | 60 | 220 · -26.00; stops of 100 firings 17.7 (base 6.8) | 207 · -25.02; 18.4 | 157 · -25.90; 21.0 |
| 5m | stop | 42 | 35 · -55.06 | 0 | 35 · -55.06 | 35 · -55.06 | 29 · -44.36 |
| 5m | small | 239 | 45 · -5.06 | 1 | 44 · -5.04 | 40 · -4.28 | 28 · -3.08 |
| 5m | win | 334 | 64 · +35.29 | 17 | 47 · +23.11 | 46 · +21.82 | 29 · +15.03 |
| 5m | all | 615 | 144 · -24.84; stops of 100 open 24.3 | 18 | 126 · -36.99; stops of 100 firings 27.8 (base 6.8) | 121 · -37.51; 28.9 | 86 · -32.42; 33.7 |
| 30m | stop | 42 | 9 · -14.18 | 0 | 9 · -14.18 | 9 · -14.18 | 6 · -8.97 |
| 30m | small | 239 | 10 · -1.43 | 1 | 9 · -1.24 | 9 · -1.24 | 6 · -0.93 |
| 30m | win | 334 | 11 · +4.26 | 3 | 8 · +3.25 | 7 · +2.28 | 3 · +1.53 |
| 30m | all | 615 | 30 · -11.35; stops of 100 open 30.0 | 4 | 26 · -12.17; stops of 100 firings 34.6 (base 6.8) | 25 · -13.13; 36.0 | 15 · -8.37; 40.0 |

## 3. The age table — the 24 trades of the 27 read days 14.11 – 10.12 (apart; a count, no cut is chosen on them)

Cell = n · Σ pnl % of the deposit of the trades the form touches (base outcome). «of 100 firings on stops» = stops ÷ all fired × 100; base = stops ÷ all trades of the group.

| T | class | n | open at T (no price condition) | printed below L by T | fire L: not below L by T | twin tw0: above the entry at T | twin tw10: never 10 bps our way by T |
|---|---|---|---|---|---|---|---|
| 30s | stop | 4 | 4 · -6.35 | 0 | 4 · -6.35 | 4 · -6.35 | 3 · -3.73 |
| 30s | small | 12 | 11 · -1.26 | 2 | 9 · -1.01 | 9 · -1.01 | 9 · -1.01 |
| 30s | win | 8 | 4 · +0.91 | 2 | 2 · +0.40 | 2 · +0.40 | 1 · +0.10 |
| 30s | all | 24 | 19 · -6.70; stops of 100 open 21.1 | 4 | 15 · -6.96; stops of 100 firings 26.7 (base 16.7) | 15 · -6.96; 26.7 | 13 · -4.64; 23.1 |
| 60s | stop | 4 | 4 · -6.35 | 0 | 4 · -6.35 | 4 · -6.35 | 3 · -3.73 |
| 60s | small | 12 | 10 · -1.02 | 1 | 9 · -1.01 | 8 · -0.83 | 8 · -0.83 |
| 60s | win | 8 | 3 · +0.65 | 1 | 2 · +0.40 | 2 · +0.40 | 1 · +0.10 |
| 60s | all | 24 | 17 · -6.72; stops of 100 open 23.5 | 2 | 15 · -6.96; stops of 100 firings 26.7 (base 16.7) | 14 · -6.78; 28.6 | 12 · -4.46; 25.0 |
| 5m | stop | 4 | 2 · -3.87 | 0 | 2 · -3.87 | 2 · -3.87 | 1 · -1.26 |
| 5m | small | 12 | 5 · -0.60 | 0 | 5 · -0.60 | 5 · -0.60 | 4 · -0.42 |
| 5m | win | 8 | 1 · +0.10 | 0 | 1 · +0.10 | 1 · +0.10 | 1 · +0.10 |
| 5m | all | 24 | 8 · -4.37; stops of 100 open 25.0 | 0 | 8 · -4.37; stops of 100 firings 25.0 (base 16.7) | 8 · -4.37; 25.0 | 6 · -1.57; 16.7 |
| 30m | stop | 4 | 0 · +0.00 | 0 | 0 · +0.00 | 0 · +0.00 | 0 · +0.00 |
| 30m | small | 12 | 0 · +0.00 | 0 | 0 · +0.00 | 0 · +0.00 | 0 · +0.00 |
| 30m | win | 8 | 1 · +0.10 | 0 | 1 · +0.10 | 1 · +0.10 | 0 · +0.00 |
| 30m | all | 24 | 1 · +0.10; stops of 100 open 0.0 | 0 | 1 · +0.10; stops of 100 firings 0.0 (base 16.7) | 1 · +0.10; 0.0 | 0 · +0.00; — |

## 4. The first closed bar after the entry (clock bars) — the touched trades and the forms at the close

`touched` = the position is open at the first bar close after the entry (plan: 222 / 79 / 43 on the 615: stops 35 · 18 · 10, small 75 · 25 · 16, wins 112 · 36 · 17). Cell = n · Σ pnl %.

| group | bar | class | n | touched | close not below L (bcL0) | not ≥ 0.5 ATR below L (bcL05) | not ≥ 1 ATR below L (bcL1) | twin: close above the entry (bctw0) | twin: close ≥ 10 bps above the entry (bctw10) |
|---|---|---|---|---|---|---|---|---|---|
| seen 615 | 5m | stop | 42 | 36 · -56.33 | 36 · -56.33 | 36 · -56.33 | 36 · -56.33 | 35 · -53.28 | 34 · -52.01 |
| seen 615 | 5m | small | 239 | 78 · -8.58 | 72 · -8.04 | 78 · -8.58 | 78 · -8.58 | 60 · -6.36 | 55 · -6.07 |
| seen 615 | 5m | win | 334 | 113 · +60.01 | 77 · +36.04 | 94 · +42.00 | 109 · +53.60 | 70 · +33.40 | 62 · +27.85 |
| seen 615 | 5m | all | 615 | 227 · -4.90 | 185 · -28.33 | 208 · -22.91 | 223 · -11.31 | 165 · -26.24 | 151 · -30.23 |
| seen 615 | 30m | stop | 42 | 18 · -27.13 | 18 · -27.13 | 18 · -27.13 | 18 · -27.13 | 18 · -27.13 | 18 · -27.13 |
| seen 615 | 30m | small | 239 | 25 · -2.83 | 25 · -2.83 | 25 · -2.83 | 25 · -2.83 | 21 · -2.29 | 21 · -2.29 |
| seen 615 | 30m | win | 334 | 36 · +17.42 | 27 · +10.74 | 34 · +12.74 | 36 · +17.42 | 27 · +10.74 | 23 · +7.59 |
| seen 615 | 30m | all | 615 | 79 · -12.55 | 70 · -19.23 | 77 · -17.23 | 79 · -12.55 | 66 · -18.69 | 62 · -21.84 |
| seen 615 | 1h | stop | 42 | 10 · -15.47 | 10 · -15.47 | 10 · -15.47 | 10 · -15.47 | 10 · -15.47 | 10 · -15.47 |
| seen 615 | 1h | small | 239 | 16 · -1.95 | 16 · -1.95 | 16 · -1.95 | 16 · -1.95 | 14 · -1.60 | 14 · -1.60 |
| seen 615 | 1h | win | 334 | 17 · +6.55 | 12 · +3.01 | 17 · +6.55 | 17 · +6.55 | 12 · +3.01 | 10 · +2.42 |
| seen 615 | 1h | all | 615 | 43 · -10.87 | 38 · -14.41 | 43 · -10.87 | 43 · -10.87 | 36 · -14.06 | 34 · -14.66 |
| 27 days | 5m | stop | 4 | 3 · -5.14 | 3 · -5.14 | 3 · -5.14 | 3 · -5.14 | 3 · -5.14 | 3 · -5.14 |
| 27 days | 5m | small | 12 | 6 · -0.67 | 6 · -0.67 | 6 · -0.67 | 6 · -0.67 | 6 · -0.67 | 5 · -0.60 |
| 27 days | 5m | win | 8 | 1 · +0.10 | 1 · +0.10 | 1 · +0.10 | 1 · +0.10 | 1 · +0.10 | 1 · +0.10 |
| 27 days | 5m | all | 24 | 10 · -5.71 | 10 · -5.71 | 10 · -5.71 | 10 · -5.71 | 10 · -5.71 | 9 · -5.63 |
| 27 days | 30m | stop | 4 | 0 · +0.00 | 0 · +0.00 | 0 · +0.00 | 0 · +0.00 | 0 · +0.00 | 0 · +0.00 |
| 27 days | 30m | small | 12 | 2 · -0.19 | 2 · -0.19 | 2 · -0.19 | 2 · -0.19 | 2 · -0.19 | 2 · -0.19 |
| 27 days | 30m | win | 8 | 1 · +0.10 | 1 · +0.10 | 1 · +0.10 | 1 · +0.10 | 1 · +0.10 | 1 · +0.10 |
| 27 days | 30m | all | 24 | 3 · -0.09 | 3 · -0.09 | 3 · -0.09 | 3 · -0.09 | 3 · -0.09 | 3 · -0.09 |
| 27 days | 1h | stop | 4 | 0 · +0.00 | 0 · +0.00 | 0 · +0.00 | 0 · +0.00 | 0 · +0.00 | 0 · +0.00 |
| 27 days | 1h | small | 12 | 2 · -0.19 | 2 · -0.19 | 2 · -0.19 | 2 · -0.19 | 2 · -0.19 | 2 · -0.19 |
| 27 days | 1h | win | 8 | 1 · +0.10 | 1 · +0.10 | 1 · +0.10 | 1 · +0.10 | 1 · +0.10 | 1 · +0.10 |
| 27 days | 1h | all | 24 | 3 · -0.09 | 3 · -0.09 | 3 · -0.09 | 3 · -0.09 | 3 · -0.09 | 3 · -0.09 |

## 5. By year and month (entry month; counts stop · small · win; fire L = not below L by age T)

| month | trades S · s · W | fire L 30s S · s · W | fire L 60s S · s · W | fire L 5m S · s · W | fire L 30m S · s · W | printed below L in life S · s · W |
|---|---|---|---|---|---|---|
| 2025-08 | 5 · 12 · 13 | 5 · 6 · 5 | 5 · 4 · 5 | 4 · 2 · 5 | 0 · 0 · 3 | 0 · 8 · 13 |
| 2025-09 | 4 · 18 · 19 | 4 · 8 · 8 | 4 · 7 · 8 | 2 · 3 · 4 | 0 · 0 · 0 | 0 · 16 · 19 |
| 2025-10 | 7 · 31 · 38 | 6 · 18 · 15 | 6 · 14 · 13 | 6 · 11 · 6 | 2 · 2 · 2 | 0 · 26 · 38 |
| 2025-11 | 2 · 21 · 37 | 2 · 9 · 17 | 2 · 7 · 13 | 2 · 3 · 7 | 1 · 1 · 2 | 0 · 20 · 37 |
| 2025-12 | 2 · 17 · 21 | 2 · 6 · 8 | 2 · 5 · 6 | 2 · 1 · 3 | 1 · 0 · 0 | 0 · 16 · 21 |
| **2025** (5 buckets) | 20 · 99 · 128 | 19 · 47 · 53 | 19 · 37 · 45 | 16 · 20 · 25 | 4 · 3 · 7 | 0 · 86 · 128 |
| 2026-01 | 4 · 11 · 18 | 4 · 6 · 6 | 3 · 6 · 3 | 3 · 4 · 2 | 0 · 1 · 0 | 0 · 10 · 18 |
| 2026-02 | 1 · 13 · 24 | 1 · 8 · 6 | 1 · 7 · 5 | 1 · 6 · 2 | 0 · 2 · 0 | 0 · 13 · 23 |
| 2026-03 | 2 · 15 · 13 | 1 · 6 · 9 | 1 · 5 · 6 | 1 · 3 · 4 | 0 · 0 · 0 | 0 · 14 · 13 |
| 2026-04 | 3 · 13 · 22 | 3 · 4 · 10 | 3 · 1 · 7 | 3 · 0 · 2 | 2 · 0 · 0 | 0 · 13 · 22 |
| 2026-05 | 2 · 17 · 27 | 2 · 6 · 8 | 2 · 6 · 7 | 1 · 3 · 1 | 0 · 1 · 1 | 0 · 14 · 27 |
| 2026-06 | 4 · 18 · 22 | 4 · 7 · 8 | 4 · 4 · 7 | 4 · 1 · 4 | 1 · 0 · 0 | 0 · 17 · 22 |
| 2026-07 | 2 · 11 · 18 | 2 · 3 · 6 | 2 · 2 · 5 | 2 · 1 · 0 | 1 · 0 · 0 | 0 · 10 · 17 |
| 2026-08 | 2 · 15 · 19 | 2 · 7 · 2 | 2 · 6 · 2 | 2 · 3 · 1 | 1 · 2 · 0 | 0 · 13 · 19 |
| 2026-09 | 1 · 10 · 20 | 1 · 4 · 8 | 1 · 4 · 8 | 1 · 1 · 4 | 0 · 0 · 0 | 0 · 9 · 20 |
| 2026-10 | 1 · 13 · 17 | 1 · 4 · 3 | 1 · 4 · 1 | 1 · 1 · 1 | 0 · 0 · 0 | 0 · 11 · 17 |
| 2026-11 | 0 · 4 · 6 | 0 · 2 · 2 | 0 · 1 · 2 | 0 · 1 · 1 | 0 · 0 · 0 | 0 · 4 · 6 |
| **2026** (11 buckets) | 22 · 140 · 206 | 21 · 57 · 68 | 20 · 46 · 53 | 19 · 24 · 22 | 5 · 6 · 1 | 0 · 128 · 204 |
| **27 days 14.11 – 10.12** (apart) | 4 · 12 · 8 | 4 · 9 · 2 | 4 · 9 · 2 | 2 · 5 · 1 | 0 · 0 · 1 | 0 · 10 · 8 |

The same by month for the twins and the money of every cell: `count_age_long.csv` (group, month, form, age, class, n, Σ pnl %).

## 6. The 42 stops named (seen 615)

| id | day | class · kind | pnl % | life s | entry vs L bps | first print below L (24 h) ms | below L in life | depth below L in life bps | best move our way in life bps | fire L 60 s | fire L 5 min | fire L 30 min |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| CFXUSDT-1754039707964 | 2025-08-01 | stop · stop | -1.30 | 724.8 | 23.8 | 16162456 | no | -16.0 | 7.7 | yes | yes | no |
| BBUSDT-1754642120068 | 2025-08-08 | stop · stop | -1.27 | 651.0 | 23.5 | 2499887 | no | -17.6 | 5.9 | yes | yes | no |
| PLAYUSDT-1754799786257 | 2025-08-10 | stop · stop | -1.17 | 1265.7 | 10.1 | 2050786 | no | -11.1 | -1.0 | yes | yes | no |
| XNYUSDT-1755854327028 | 2025-08-22 | stop · stop | -1.42 | 954.8 | 23.1 | 81776999 | no | -27.4 | -4.3 | yes | yes | no |
| MYXUSDT-1756086605312 | 2025-08-25 | stop · stop | -1.27 | 295.2 | 19.3 | 12248422 | no | -10.1 | 9.1 | yes | no | no |
| QUSDT-1757606469055 | 2025-09-11 | stop · stop | -1.30 | 226.3 | 20.6 | 4503275 | no | -8.6 | 11.9 | yes | no | no |
| HOLOUSDT-1757771475348 | 2025-09-13 | stop · stop | -1.30 | 1689.3 | 16.1 | never | no | -9.8 | 6.3 | yes | yes | no |
| XPINUSDT-1757941605032 | 2025-09-15 | stop · stop | -1.25 | 715.1 | 19.5 | 5184061 | no | -5.8 | 13.7 | yes | yes | no |
| SUNUSDT-1759062348582 | 2025-09-28 | stop · stop | -2.50 | 88.4 | 11.9 | 75174848 | no | -0.8 | 11.1 | yes | no | no |
| ZECUSDT-1759457363984 | 2025-10-03 | stop · stop | -2.54 | 361.8 | 23.8 | 3536508 | no | -2.3 | 21.5 | yes | yes | no |
| STBLUSDT-1759825309307 | 2025-10-07 | stop · stop | -1.30 | 941.4 | 20.5 | 20397332 | no | -6.1 | 14.4 | yes | yes | no |
| USELESSUSDT-1760065557612 | 2025-10-10 | stop · stop | -1.27 | 887.6 | 15.6 | 4374787 | no | -24.9 | -9.3 | yes | yes | no |
| TURBOUSDT-1760315936046 | 2025-10-13 | stop · stop | -1.27 | 7984.0 | 23.8 | never | no | -9.1 | 14.7 | yes | yes | yes |
| BLESSUSDT-1760630607105 | 2025-10-16 | stop · stop | -1.28 | 14.4 | 19.4 | 48955 | no | -20.4 | -1.0 | no | no | no |
| AVNTUSDT-1761111087164 | 2025-10-22 | stop · stop | -1.35 | 2024.0 | 23.9 | 10218328 | no | -16.6 | 7.3 | yes | yes | yes |
| YBUSDT-1761634555308 | 2025-10-28 | stop · stop | -1.28 | 1575.7 | 20.5 | 9964271 | no | -16.1 | 4.4 | yes | yes | no |
| EVAAUSDT-1762106948039 | 2025-11-02 | stop · stop | -1.30 | 1279.0 | 16.9 | 5064258 | no | -8.2 | 8.8 | yes | yes | no |
| SQDUSDT-1764440256569 | 2025-11-29 | stop · stop | -2.65 | 5657.3 | 23.9 | 52934802 | no | -1.7 | 22.2 | yes | yes | yes |
| PTBUSDT-1766475727557 | 2025-12-23 | stop · stop | -1.31 | 711.4 | 7.9 | 5097851 | no | -11.8 | -3.9 | yes | yes | no |
| NILUSDT-1766826962418 | 2025-12-27 | stop · stop | -1.27 | 7708.6 | 23.1 | 18526942 | no | -5.1 | 18.0 | yes | yes | yes |
| CYBERUSDT-1767226909884 | 2026-01-01 | stop · stop | -1.28 | 954.7 | 23.1 | 1586222 | no | -14.7 | 8.3 | yes | yes | no |
| CYSUSDT-1767322258376 | 2026-01-02 | stop · stop | -1.36 | 53.2 | 16.4 | 36601029 | no | -17.4 | -1.0 | no | no | no |
| HUSDT-1768459209442 | 2026-01-15 | stop · stop | -1.30 | 361.1 | 23.0 | never | no | -18.5 | 4.6 | yes | yes | no |
| PIPPINUSDT-1769731573977 | 2026-01-30 | stop · stop | -1.28 | 682.2 | 23.5 | 1471933 | no | -14.1 | 9.4 | yes | yes | no |
| SIRENUSDT-1772151213606 | 2026-02-27 | stop · stop | -3.05 | 911.6 | 13.0 | 1640166 | no | -2.8 | 10.2 | yes | yes | no |
| SPACEUSDT-1772901039175 | 2026-03-07 | stop · stop | -1.23 | 6.7 | 21.3 | never | no | -36.7 | -15.4 | no | no | no |
| BEATUSDT-1773997382388 | 2026-03-20 | stop · stop | -1.28 | 1663.3 | 23.7 | 11055447 | no | -30.0 | -6.3 | yes | yes | no |
| REDUSDT-1775635490569 | 2026-04-08 | stop · stop | -1.29 | 358.1 | 19.9 | 2371863 | no | -15.7 | 4.2 | yes | yes | no |
| NEIROUSDT-1776180453353 | 2026-04-14 | stop · stop | -2.73 | 3809.9 | 3.2 | 11928303 | no | -20.8 | -17.6 | yes | yes | yes |
| GWEIUSDT-1777363710555 | 2026-04-28 | stop · stop | -1.29 | 4480.9 | 21.1 | 28863760 | no | -22.1 | -1.0 | yes | yes | yes |
| AIOTUSDT-1777608716219 | 2026-05-01 | stop · stop | -1.27 | 633.7 | 23.4 | 9425180 | no | -15.5 | 7.9 | yes | yes | no |
| BSBUSDT-1779276720663 | 2026-05-20 | stop · stop | -1.30 | 101.2 | 17.3 | 2447534 | no | -13.0 | 4.3 | yes | no | no |
| EDGEUSDT-1781366626505 | 2026-06-13 | stop · stop | -1.27 | 1540.2 | 20.8 | 35518036 | no | -16.9 | 3.8 | yes | yes | no |
| VELVETUSDT-1781929641203 | 2026-06-20 | stop · stop | -1.16 | 2385.1 | 8.2 | never | no | -6.9 | 1.3 | yes | yes | yes |
| GUAUSDT-1781981072462 | 2026-06-20 | stop · stop | -3.05 | 843.6 | 19.8 | 6888767 | no | -42.8 | -23.0 | yes | yes | no |
| ARXUSDT-1782606898142 | 2026-06-28 | stop · stop | -2.55 | 600.9 | 2.5 | 2972593 | no | -24.7 | -22.1 | yes | yes | no |
| UBUSDT-1783325882151 | 2026-07-06 | stop · stop | -1.29 | 2007.8 | 19.9 | 4802966 | no | -8.5 | 11.3 | yes | yes | yes |
| AKEUSDT-1785493630973 | 2026-07-31 | stop · stop | -2.62 | 838.2 | 10.1 | 4176603 | no | -0.5 | 9.5 | yes | yes | no |
| TUTUSDT-1786900500470 | 2026-08-16 | stop · stop | -1.30 | 549.6 | 21.0 | never | no | -18.9 | 2.1 | yes | yes | no |
| ETHFIUSDT-1787579391856 | 2026-08-24 | stop · stop | -1.17 | 2027.5 | 23.5 | 13294236 | no | -14.7 | 8.8 | yes | yes | yes |
| MAGMAUSDT-1788685319431 | 2026-09-06 | stop · stop | -1.31 | 494.4 | 21.9 | 1692311 | no | -17.4 | 4.5 | yes | yes | no |
| BMTUSDT-1793233270138 | 2026-10-29 | stop · stop | -1.30 | 340.5 | 13.4 | 683323 | no | -14.4 | -1.0 | yes | yes | no |

## 7. The 4 stops of the 27 read days named (apart)

| id | day | class · kind | pnl % | life s | entry vs L bps | first print below L (24 h) ms | below L in life | depth below L in life bps | best move our way in life bps | fire L 60 s | fire L 5 min | fire L 30 min |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| BILLUSDT-1796275819208 | 2026-12-03 | stop · stop | -1.21 | 67.3 | 17.9 | 1135422 | no | -13.3 | 4.7 | yes | no | no |
| USELESSUSDT-1796407352184 | 2026-12-04 | stop · stop | -1.26 | 1325.6 | 21.1 | 2592856 | no | -22.1 | -1.0 | yes | yes | no |
| RIVERUSDT-1796896817153 | 2026-12-10 | stop · stop | -2.62 | 549.3 | 23.1 | never | no | -4.8 | 18.3 | yes | yes | no |
| IOTXUSDT-1796915226350 | 2026-12-10 | stop · stop | -1.26 | 194.7 | 20.5 | never | no | -26.9 | -6.4 | yes | no | no |

## 8. The 79 touched trades at the first 30-min bar close named (seen 615; close = next multiple of 30 min after the entry)

| id | day | class · kind | pnl % | life s | entry vs L bps | first print below L (24 h) ms | below L in life | depth below L in life bps | best move our way in life bps | bar close vs L bps | bar close below L (ATR) | fire bcL0 | fire bcL05 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| ENAUSDT-1754319312082 | 2025-08-04 | win · trail | +0.16 | 9629.4 | 23.6 | 9114941 | yes | 93.6 | 117.0 | 50.9 | -0.25 | yes | yes |
| PUMPUSDT-1754482632734 | 2025-08-06 | win · trail | +0.33 | 7938.6 | 22.9 | 7604947 | yes | 101.4 | 124.0 | 134.2 | -0.54 | yes | yes |
| PLAYUSDT-1754799786257 | 2025-08-10 | stop · stop | -1.17 | 1265.7 | 10.1 | 2050786 | no | -11.1 | -1.0 | 117.6 | -0.36 | yes | yes |
| PLAYUSDT-1754931243032 | 2025-08-11 | small · rt | -0.15 | 1380.0 | 20.9 | 1383996 | no | 0.0 | 20.9 | 70.1 | -0.20 | yes | yes |
| ALPINEUSDT-1755132556815 | 2025-08-14 | win · rt | +0.06 | 873.9 | 16.5 | 838630 | yes | 59.2 | 75.6 | 21.9 | -0.11 | yes | yes |
| TRBUSDT-1755785381813 | 2025-08-21 | win · trail | +0.96 | 2238.6 | 22.7 | 1821808 | yes | 188.3 | 210.5 | 170.7 | -1.30 | yes | yes |
| XNYUSDT-1755854327028 | 2025-08-22 | stop · stop | -1.42 | 954.8 | 23.1 | 81776999 | no | -27.4 | -4.3 | 207.4 | -0.55 | yes | yes |
| PLAYUSDT-1755975063155 | 2025-08-23 | small · rt | -0.05 | 1718.4 | 22.9 | 1718386 | yes | 1.8 | 24.7 | 53.3 | -0.16 | yes | yes |
| HEMIUSDT-1756688303419 | 2025-09-01 | win · rt | +0.07 | 130.6 | 13.2 | 130605 | yes | 35.6 | 48.8 | 74.4 | -0.14 | yes | yes |
| HOLOUSDT-1757771475348 | 2025-09-13 | stop · stop | -1.30 | 1689.3 | 16.1 | never | no | -9.8 | 6.3 | 173.2 | -0.96 | yes | yes |
| TAUSDT-1758131999401 | 2025-09-17 | small · rt | -0.19 | 2.0 | 22.0 | 1522 | yes | 0.9 | 22.8 | 7.4 | -0.02 | yes | yes |
| IPUSDT-1758587100403 | 2025-09-23 | small · rt | -0.19 | 1931.0 | 11.6 | 1650522 | yes | 10.4 | 22.0 | 25.2 | -0.14 | yes | yes |
| AVNTUSDT-1758797302475 | 2025-09-25 | win · trail | +0.49 | 783.1 | 22.5 | 481320 | yes | 122.1 | 144.3 | -76.6 | 0.24 | no | yes |
| STBLUSDT-1759063686812 | 2025-09-28 | win · rt | +0.16 | 774.4 | 19.3 | 767217 | yes | 44.1 | 63.2 | 70.5 | -0.20 | yes | yes |
| ALPINEUSDT-1759282200376 | 2025-10-01 | small · rt | -0.23 | 2546.7 | 6.3 | 6823459 | no | 0.0 | 6.3 | 22.4 | -0.04 | yes | yes |
| STBLUSDT-1759825309307 | 2025-10-07 | stop · stop | -1.30 | 941.4 | 20.5 | 20397332 | no | -6.1 | 14.4 | 166.3 | -0.59 | yes | yes |
| TUTUSDT-1759829428077 | 2025-10-07 | small · rt | -0.16 | 2042.2 | 22.9 | 2030612 | yes | 7.2 | 30.0 | 38.2 | -0.37 | yes | yes |
| STBLUSDT-1760198562349 | 2025-10-11 | win · trail | +0.26 | 2258.9 | 15.8 | 1997925 | yes | 118.2 | 133.7 | 78.5 | -0.18 | yes | yes |
| TURBOUSDT-1760315936046 | 2025-10-13 | stop · stop | -1.27 | 7984.0 | 23.8 | never | no | -9.1 | 14.7 | 94.8 | -0.57 | yes | yes |
| PTBUSDT-1760383449041 | 2025-10-13 | win · trail | +1.03 | 419.2 | 0.5 | 414020 | yes | 205.5 | 205.9 | 63.1 | -0.15 | yes | yes |
| B2USDT-1760536933821 | 2025-10-15 | win · rt | +0.12 | 2815.3 | 22.6 | 2771543 | yes | 76.9 | 99.2 | 127.7 | -0.58 | yes | yes |
| 4USDT-1761103699123 | 2025-10-22 | win · rt | +0.13 | 150.9 | 22.0 | 42906 | yes | 69.0 | 90.7 | -52.2 | 0.12 | no | yes |
| AVNTUSDT-1761111087164 | 2025-10-22 | stop · stop | -1.35 | 2024.0 | 23.9 | 10218328 | no | -16.6 | 7.3 | 124.5 | -0.47 | yes | yes |
| PORT3USDT-1761225875776 | 2025-10-23 | small · rt | -0.19 | 629.1 | 17.0 | 567792 | yes | 12.9 | 29.8 | 7.7 | -0.03 | yes | yes |
| DOODUSDT-1761447136907 | 2025-10-26 | small · rt | -0.13 | 496.7 | 23.6 | 490357 | yes | 14.3 | 37.8 | 40.2 | -0.16 | yes | yes |
| YBUSDT-1761634555308 | 2025-10-28 | stop · stop | -1.28 | 1575.7 | 20.5 | 9964271 | no | -16.1 | 4.4 | 39.4 | -0.12 | yes | yes |
| GIGGLEUSDT-1761644706815 | 2025-10-28 | win · trail | +0.54 | 1870.3 | 23.5 | 1658817 | yes | 122.3 | 145.4 | 26.2 | -0.12 | yes | yes |
| UBUSDT-1761895659779 | 2025-10-31 | win · rt | +0.08 | 778.3 | 19.4 | 778210 | yes | 56.6 | 75.9 | 139.4 | -0.61 | yes | yes |
| EVAAUSDT-1762106948039 | 2025-11-02 | stop · stop | -1.30 | 1279.0 | 16.9 | 5064258 | no | -8.2 | 8.8 | 208.7 | -0.56 | yes | yes |
| ZENUSDT-1762130460011 | 2025-11-03 | win · rt | +0.07 | 1231.9 | 21.9 | 1106865 | yes | 69.8 | 91.5 | -29.9 | 0.14 | no | yes |
| ALTUSDT-1762153682613 | 2025-11-03 | win · rt | +0.16 | 1984.5 | 23.9 | 1939483 | yes | 119.6 | 143.2 | 79.7 | -0.21 | yes | yes |
| PIPPINUSDT-1762173486953 | 2025-11-03 | win · trail | +0.30 | 1329.3 | 21.7 | 1085581 | yes | 90.6 | 112.1 | -68.0 | 0.25 | no | yes |
| GIGGLEUSDT-1762232105217 | 2025-11-04 | win · trail | +2.57 | 459.8 | 9.3 | 25973 | yes | 468.4 | 477.3 | -203.2 | 0.53 | no | no |
| APRUSDT-1762610395713 | 2025-11-08 | win · rt | +0.03 | 70.4 | 16.8 | 33897 | yes | 44.9 | 61.6 | 40.7 | -0.19 | yes | yes |
| ESPORTSUSDT-1763404096182 | 2025-11-17 | small · rt | -0.00 | 147.1 | 23.3 | 121735 | yes | 28.2 | 51.4 | 20.1 | -0.08 | yes | yes |
| TRBUSDT-1763477527049 | 2025-11-18 | small · rt | -0.16 | 697.6 | 23.1 | 571754 | yes | 13.3 | 36.3 | 13.7 | -0.11 | yes | yes |
| SOLVUSDT-1763540316043 | 2025-11-19 | win · trail | +0.16 | 2310.2 | 5.2 | 1646631 | yes | 118.2 | 123.4 | 56.0 | -0.31 | yes | yes |
| SENTUSDT-1763830624854 | 2025-11-22 | small · rt | -0.01 | 244.7 | 21.8 | 224539 | yes | 34.2 | 55.8 | 45.6 | -0.11 | yes | yes |
| DYMUSDT-1763976569291 | 2025-11-24 | win · trail | +0.20 | 192.9 | 22.4 | 80105 | yes | 141.4 | 163.4 | 91.1 | -0.24 | yes | yes |
| APRUSDT-1764157923038 | 2025-11-26 | win · rt | +0.14 | 4443.0 | 21.0 | 4442992 | yes | 13.8 | 34.7 | 101.2 | -0.32 | yes | yes |
| SQDUSDT-1764440256569 | 2025-11-29 | stop · stop | -2.65 | 5657.3 | 23.9 | 52934802 | no | -1.7 | 22.2 | 129.4 | -0.53 | yes | yes |
| PIEVERSEUSDT-1764491467380 | 2025-11-30 | small · rt | -0.04 | 1891.6 | 23.8 | 1882904 | yes | 9.3 | 33.0 | 83.6 | -0.29 | yes | yes |
| ZECUSDT-1765553775570 | 2025-12-12 | win · rt | +0.23 | 1752.5 | 23.2 | 1747004 | yes | 59.9 | 82.9 | 132.5 | -0.84 | yes | yes |
| CYSUSDT-1765785780882 | 2025-12-15 | win · trail | +1.62 | 1713.1 | 22.2 | 1696392 | yes | 285.6 | 307.2 | 26.6 | -0.10 | yes | yes |
| ACTUSDT-1766292949061 | 2025-12-21 | small · rt | -0.03 | 851.4 | 22.2 | 826454 | yes | 38.7 | 60.8 | 79.9 | -0.24 | yes | yes |
| RAVEUSDT-1766708903393 | 2025-12-26 | small · rt | -0.07 | 282.6 | 15.6 | 275603 | yes | 17.1 | 32.6 | 31.5 | -0.12 | yes | yes |
| NILUSDT-1766826962418 | 2025-12-27 | stop · stop | -1.27 | 7708.6 | 23.1 | 18526942 | no | -5.1 | 18.0 | 129.6 | -0.51 | yes | yes |
| CYBERUSDT-1767226909884 | 2026-01-01 | stop · stop | -1.28 | 954.7 | 23.1 | 1586222 | no | -14.7 | 8.3 | 88.2 | -0.37 | yes | yes |
| GUNUSDT-1768075005195 | 2026-01-10 | win · rt | +0.11 | 197.5 | 22.8 | 59245 | yes | 83.2 | 105.7 | -31.7 | 0.10 | no | yes |
| GUNUSDT-1768457622045 | 2026-01-15 | win · trail | +2.11 | 981.4 | 22.1 | 28083 | yes | 357.0 | 378.3 | -281.0 | 0.77 | no | no |
| DOLOUSDT-1768630461142 | 2026-01-17 | small · rt | -0.17 | 2828.9 | 20.0 | 3359724 | no | 0.0 | 20.0 | 93.1 | -0.58 | yes | yes |
| SPACEUSDT-1769437466520 | 2026-01-26 | small · rt | -0.04 | 801.5 | 22.6 | 800434 | yes | 15.1 | 37.7 | 124.7 | -0.50 | yes | yes |
| AVAXUSDT-1770316374985 | 2026-02-05 | small · rt | -0.11 | 4570.9 | 23.1 | 4451312 | yes | 10.3 | 33.3 | 206.5 | -0.85 | yes | yes |
| COLLECTUSDT-1770546065667 | 2026-02-08 | win · trail | +0.83 | 681.9 | 23.5 | 474470 | yes | 171.6 | 194.7 | -33.3 | 0.12 | no | yes |
| MORPHOUSDT-1771119541644 | 2026-02-15 | small · rt | -0.21 | 3334.6 | 10.0 | 3162303 | yes | 18.3 | 28.2 | 55.6 | -0.37 | yes | yes |
| ALLOUSDT-1771233573960 | 2026-02-16 | small · rt | -0.12 | 1081.9 | 22.7 | 1062082 | yes | 3.4 | 26.0 | 76.8 | -0.24 | yes | yes |
| SAHARAUSDT-1772549466888 | 2026-03-03 | win · rt | +0.08 | 842.1 | 16.7 | 840456 | yes | 49.6 | 66.2 | 117.0 | -0.31 | yes | yes |
| BEATUSDT-1773997382388 | 2026-03-20 | stop · stop | -1.28 | 1663.3 | 23.7 | 11055447 | no | -30.0 | -6.3 | 225.7 | -0.70 | yes | yes |
| APTUSDT-1774333200107 | 2026-03-24 | small · rt | -0.20 | 1270.1 | 17.3 | 1258694 | yes | 5.8 | 23.0 | 108.9 | -0.60 | yes | yes |
| ROBOUSDT-1774585264324 | 2026-03-27 | win · rt | +0.08 | 601.1 | 10.9 | 601078 | yes | 67.2 | 77.9 | 67.2 | -0.30 | yes | yes |
| ENJUSDT-1775978666844 | 2026-04-12 | win · trail | +0.31 | 1803.7 | 18.3 | 1637004 | yes | 122.3 | 140.4 | 167.4 | -0.57 | yes | yes |
| NEIROUSDT-1776180453353 | 2026-04-14 | stop · stop | -2.73 | 3809.9 | 3.2 | 11928303 | no | -20.8 | -17.6 | 105.4 | -0.52 | yes | yes |
| GWEIUSDT-1777363710555 | 2026-04-28 | stop · stop | -1.29 | 4480.9 | 21.1 | 28863760 | no | -22.1 | -1.0 | 149.5 | -0.58 | yes | yes |
| ONUSDT-1777705173938 | 2026-05-02 | win · trail | +0.47 | 167.2 | 5.0 | 90721 | yes | 230.6 | 235.5 | 63.8 | -0.11 | yes | yes |
| GENIUSUSDT-1777863960711 | 2026-05-04 | win · trail | +1.11 | 3199.5 | 23.5 | 3155730 | yes | 195.9 | 218.9 | 117.6 | -0.52 | yes | yes |
| BSBUSDT-1778041799899 | 2026-05-06 | win · trail | +0.93 | 177.0 | 21.5 | 176896 | yes | 275.3 | 296.2 | 29.3 | -0.16 | yes | yes |
| VVVUSDT-1778582024372 | 2026-05-12 | small · rt | -0.21 | 1840.4 | 17.2 | 1836486 | yes | 0.6 | 17.8 | 71.1 | -0.19 | yes | yes |
| CLOUSDT-1781670337517 | 2026-06-17 | win · rt | +0.33 | 786.9 | 22.5 | 720549 | yes | 144.9 | 167.1 | 69.8 | -0.15 | yes | yes |
| VELVETUSDT-1781929641203 | 2026-06-20 | stop · stop | -1.16 | 2385.1 | 8.2 | never | no | -6.9 | 1.3 | 127.1 | -0.50 | yes | yes |
| TACUSDT-1783245296813 | 2026-07-05 | small · rt | -0.01 | 423.4 | 23.8 | 423360 | yes | 10.4 | 34.1 | 52.9 | -0.24 | yes | yes |
| UBUSDT-1783325882151 | 2026-07-06 | stop · stop | -1.29 | 2007.8 | 19.9 | 4802966 | no | -8.5 | 11.3 | 82.5 | -0.31 | yes | yes |
| AKEUSDT-1785493630973 | 2026-07-31 | stop · stop | -2.62 | 838.2 | 10.1 | 4176603 | no | -0.5 | 9.5 | 111.6 | -0.24 | yes | yes |
| KAITOUSDT-1785693660514 | 2026-08-02 | small · rt | -0.01 | 2384.3 | 23.7 | 2344565 | yes | 18.1 | 41.7 | 85.6 | -0.26 | yes | yes |
| AKEUSDT-1786977775738 | 2026-08-17 | small · rt | -0.09 | 2963.9 | 23.4 | 2962117 | yes | 19.3 | 42.6 | 158.5 | -0.55 | yes | yes |
| ETHFIUSDT-1787579391856 | 2026-08-24 | stop · stop | -1.17 | 2027.5 | 23.5 | 13294236 | no | -14.7 | 8.8 | 127.5 | -0.60 | yes | yes |
| ARBUSDT-1788485346574 | 2026-09-04 | win · rt | +0.07 | 73.1 | 0.5 | 1 | yes | 114.1 | 114.6 | -42.4 | 0.13 | no | yes |
| USELESSUSDT-1791478793904 | 2026-10-08 | win · trail | +0.74 | 19.5 | 22.7 | 18751 | yes | 153.6 | 175.9 | 35.0 | -0.11 | yes | yes |
| BATUSDT-1791944770670 | 2026-10-14 | small · rt | -0.07 | 292.3 | 5.2 | 291838 | yes | 5.2 | 10.4 | 113.5 | -0.26 | yes | yes |
| AKEUSDT-1792599749757 | 2026-10-21 | win · rt | +0.37 | 1471.3 | 18.9 | 1471319 | yes | 177.2 | 195.8 | 130.8 | -0.17 | yes | yes |

