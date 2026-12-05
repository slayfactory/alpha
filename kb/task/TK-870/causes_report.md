rt lots: 528 (after a take 194, before it 334); coins with a tick: 528
trigger → fill latency, ms: median 8, p90 669, share ≥ 100 ms 25.8%

| class | n | slip bps mean | median | p90 | slip ticks median | p90 | Σ slip $ | Σ taker fee $ | Σ fee saved if maker $ |
|---|---|---|---|---|---|---|---|---|---|
| after a take | 194 | -11.94 | -3.20 | 4.76 | -2.29 | 6.27 | -49.58 | 13.80 | 8.28 |
| before a take | 334 | -2.67 | 0.75 | 6.81 | 0.48 | 15.16 | -21.45 | 26.20 | 15.72 |
| all | 528 | -6.08 | -0.48 | 6.25 | -0.37 | 9.00 | -71.02 | 40.00 | 24.00 |

tape check: the engine exit price is reproduced by the tape rule (first exit-side trade ≥ trigger + 4 ms) in 98.3% of lots
marketable on arrival (the last trade before the order is live is already strictly through the limit → the market exit as the base): 219 of 528 (41.5%)
static upper bound (the 309 non-marketable rt lots filled AT the limit as maker, the limit = the threshold rounded down to the tick; the marketable lots Δ = 0): slippage +17.29 $ + fee +14.23 $ = +31.52 $ (+0.102 $ per lot); A1 +15.29 $, A2 +16.22 $; of which fee saved +14.23 $, slippage +17.29 $

| rm | rx % | no order | marketable | fill n (share) | give-up n (share) | no result n | Σ Δ$ | fills Σ Δ$ | give-ups Σ Δ$ | give-up mean Δ$ | A1 Σ Δ$ | A2 Σ Δ$ | fill median s | give median s |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 0.05 | 45 | 190 | 178 (33.7%) | 115 (21.8%) | 0 | -6.65 | +2.99 | -9.63 | -0.084 | -7.21 | +0.56 | 0.11 | 0.03 |
| 1 | 0.06 | 43 | 190 | 183 (34.7%) | 112 (21.2%) | 0 | -6.71 | +3.95 | -10.66 | -0.095 | -6.72 | +0.01 | 0.12 | 0.07 |
| 1 | 0.1 | 27 | 201 | 216 (40.9%) | 84 (15.9%) | 0 | -2.58 | +9.47 | -12.05 | -0.143 | -4.57 | +2.00 | 0.12 | 0.18 |
| 1 | 0.2 | 15 | 209 | 248 (47.0%) | 56 (10.6%) | 0 | -7.10 | +15.09 | -22.19 | -0.396 | -7.61 | +0.51 | 0.17 | 0.43 |
| 1 | 0.5 | 2 | 217 | 282 (53.4%) | 27 (5.1%) | 0 | -5.87 | +24.64 | -30.51 | -1.130 | -13.63 | +7.76 | 0.22 | 8.80 |
| 2 | 0.05 | 45 | 190 | 167 (31.6%) | 126 (23.9%) | 0 | -8.35 | +1.89 | -10.24 | -0.081 | -7.78 | -0.56 | 0.17 | 0.04 |
| 2 | 0.06 | 43 | 190 | 173 (32.8%) | 122 (23.1%) | 0 | -8.21 | +3.03 | -11.24 | -0.092 | -7.35 | -0.86 | 0.17 | 0.07 |
| 2 | 0.1 | 27 | 201 | 208 (39.4%) | 92 (17.4%) | 0 | -5.39 | +8.33 | -13.72 | -0.149 | -6.58 | +1.19 | 0.19 | 0.20 |
| 2 | 0.2 | 15 | 209 | 237 (44.9%) | 67 (12.7%) | 0 | -13.79 | +13.20 | -26.99 | -0.403 | -13.57 | -0.22 | 0.25 | 0.57 |
| 2 | 0.5 | 2 | 217 | 275 (52.1%) | 34 (6.4%) | 0 | -15.27 | +23.37 | -38.64 | -1.136 | -23.03 | +7.76 | 0.34 | 11.05 |

by depth (rm 1, rx 0.1 %): after a take: fill 34.5%, Σ Δ$ +1.54; before a take: fill 44.6%, Σ Δ$ -4.12
