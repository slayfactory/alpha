## (a) The 19 stops (K5N pnl at ×1; raw size)

| sym | day | half | score | signs fired | size | pnl ×1 | pnl sized (raw) |
|---|---|---|---|---|---|---|---|
| CYBERUSDT | 2026-01-01 | A1 | +0 | OIup+quiet | ×1.0 | -32.4 | -32.4 |
| PIPPINUSDT | 2026-01-30 | A1 | +1 | R30+OIup+quiet | ×1.5 | -32.4 | -48.5 |
| SIRENUSDT | 2026-02-27 | A1 | -1 | OIdn | ×0.75 | -76.2 | -57.2 |
| BEATUSDT | 2026-03-20 | A1 | +0 | S1+OIdn | ×1.0 | -32.1 | -32.1 |
| ARIAUSDT | 2026-04-04 | A1 | +2 | R30+OIup | ×1.5 | -31.4 | -47.1 |
| REDUSDT | 2026-04-08 | A1 | -1 | old | ×0.75 | -32.4 | -24.3 |
| GWEIUSDT | 2026-04-28 | A1 | -1 | quiet | ×0.75 | -33.6 | -25.2 |
| AIOTUSDT | 2026-05-01 | A1 | +1 | OIup | ×1.5 | -31.2 | -46.8 |
| BSBUSDT | 2026-05-20 | A1 | +0 | R30+old | ×1.0 | -32.8 | -32.8 |
| STGUSDT | 2026-06-02 | A1 | +0 | - | ×1.0 | -33.5 | -33.5 |
| ALLOUSDT | 2026-06-13 | A1 | -2 | OIdn+quiet | ×0.5 | -32.9 | -16.5 |
| EDGEUSDT | 2026-06-13 | A1 | +1 | OIup | ×1.5 | -31.9 | -47.8 |
| VELVETUSDT | 2026-06-20 | A1 | -1 | R30+OIdn+quiet | ×0.75 | -29.0 | -21.8 |
| AKEUSDT | 2026-07-31 | A2 | -2 | OIdn+old | ×0.5 | -64.3 | -32.2 |
| TUTUSDT | 2026-08-16 | A2 | -1 | quiet | ×0.75 | -33.2 | -24.9 |
| PUMPUSDT | 2026-09-10 | A2 | -2 | OIdn+quiet | ×0.5 | -32.0 | -16.0 |
| BMTUSDT | 2026-10-29 | A2 | -3 | OIdn+quiet+old | ×0.5 | -33.0 | -16.5 |
| BLESSUSDT | 2026-11-25 | F | +0 | OIup+quiet | ×1.0 | -33.0 | -33.0 |
| USELESSUSDT | 2026-12-04 | F | -2 | OIdn+quiet | ×0.5 | -31.7 | -15.9 |

Stops Σ at ×1 -688.9 → raw -604.2; stops in levels ≥ +1: 4 · 0: 5 · −1: 5 · ≤ −2: 5.

## (b) ΔΣ of the raw score by level and by side (vs K5N)

| half | ≥ +1 (×1,5) | 0 | −1 (×0,75) | ≤ −2 (×0,5) | boost side | debuff side | total |
|---|---|---|---|---|---|---|---|
| A1 | +231.4 | +0.0 | +8.0 | -25.0 | +231.4 | -16.9 | +214.4 |
| A2 | +188.4 | +0.0 | -5.2 | +71.2 | +188.4 | +66.1 | +254.5 |
| ALL | +416.5 | +0.0 | +2.9 | +63.5 | +416.5 | +66.3 | +482.8 |

## (c) Boost-only and debuff-only lines (observation, raw, same signs; the owner's question «if there are boosts, are debuffs needed?»)

| line | Σ | Sharpe | dd $ | dd A1 / A2 | ΔΣ A1 / A2 | stops n·Σ | worst loss | mean size A1 / A2 |
|---|---|---|---|---|---|---|---|---|
| K5N | +1111.1 | 3.94 | 87.5 | 87.5 / 64.3 | +0.0 / +0.0 | 19·-688.9 | -76.2 | 1.00 / 1.00 |
| boost only (≥ +1 ×1,5, else ×1) | +1527.6 | 4.31 | 90.6 | 90.6 / 64.3 | +231.4 / +188.4 | 19·-752.4 | -76.2 | 1.20 / 1.20 |
| debuff only (−1 ×0,75, ≤ −2 ×0,5, else ×1) | +1177.4 | 4.60 | 67.2 | 67.2 / 32.2 | -16.9 / +66.1 | 19·-540.8 | -57.2 | 0.91 / 0.89 |
| boost + debuff = SCORE raw | +1593.9 | 4.78 | 70.3 | 70.3 / 38.7 | +214.4 / +254.5 | 19·-604.2 | -57.2 | 1.11 / 1.09 |

## (d) Stop enrichment of the warning levels (score ≤ −1)

| half | trades in level | share of trades | stops in level of all stops | enrichment | P(X ≥ k) | stop share in level vs rest |
|---|---|---|---|---|---|---|
| A1 ≤ −1 | 57 | 29.7 % | 5 of 13 | 1.30× | 0.333 | 8.8 % vs 5.9 % |
| A1 ≤ −2 | 13 | 6.8 % | 1 of 13 | 1.14× | 0.610 | 7.7 % vs 6.7 % |
| A2 ≤ −1 | 41 | 32.5 % | 4 of 4 | 3.07× | 0.010 | 9.8 % vs 0.0 % |
| A2 ≤ −2 | 13 | 10.3 % | 3 of 4 | 7.27× | 0.003 | 23.1 % vs 0.9 % |
| ALL ≤ −1 | 100 | 30.6 % | 10 of 19 | 1.72× | 0.033 | 10.0 % vs 4.0 % |
| ALL ≤ −2 | 28 | 8.6 % | 5 of 19 | 3.07× | 0.016 | 17.9 % vs 4.7 % |

## (e) A1 bottom level (score ≤ −2), row by row

| sym | day | score | signs | kind | pnl ×1 |
|---|---|---|---|---|---|
| AVAAIUSDT | 2026-02-03 | -2 | quiet+old | rt | +2.1 |
| STABLEUSDT | 2026-02-06 | -2 | OIdn+quiet | rt | -2.8 |
| COLLECTUSDT | 2026-02-08 | -2 | OIdn+quiet | trail | +20.8 |
| RIVERUSDT | 2026-03-20 | -2 | OIdn+quiet | rt | +3.9 |
| BSBUSDT | 2026-03-31 | -3 | OIdn+quiet+old | trail | +29.3 |
| QUSDT | 2026-05-15 | -2 | OIdn+quiet | rt | +1.8 |
| BEATUSDT | 2026-05-29 | -2 | OIdn+quiet | rt | -0.4 |
| JTOUSDT | 2026-06-05 | -2 | OIdn+quiet | rt | -3.8 |
| 币安人生USDT | 2026-06-09 | -2 | OIdn+quiet | rt | +3.0 |
| ALLOUSDT | 2026-06-13 | -2 | OIdn+quiet | stop | -32.9 |
| BLESSUSDT | 2026-06-24 | -2 | OIdn+quiet | rt | -3.0 |
| HUSDT | 2026-06-27 | -2 | quiet+old | trail | +13.4 |
| HEIUSDT | 2026-06-28 | -2 | OIdn+old | trail | +18.5 |

## (f) Signs: mean $/trade of the flagged set vs the rest at ×1 — all halves (descriptive, after the decision)

| sign | half | set n | set mean | rest mean | set stops | rest stops |
|---|---|---|---|---|---|---|
| S1 | A1 | 39 | +7.80 | +2.27 | 1 | 12 |
| S1 | A2 | 28 | +7.28 | +3.06 | 0 | 4 |
| R30 | A1 | 57 | +4.33 | +2.99 | 4 | 9 |
| R30 | A2 | 23 | +12.55 | +2.09 | 0 | 4 |
| OIup | A1 | 103 | +4.41 | +2.21 | 5 | 8 |
| OIup | A2 | 71 | +7.06 | +0.04 | 0 | 4 |
| OIdn | A1 | 43 | -0.11 | +4.40 | 4 | 9 |
| OIdn | A2 | 27 | -2.55 | +5.78 | 3 | 1 |
| quiet | A1 | 87 | +2.19 | +4.38 | 5 | 8 |
| quiet | A2 | 59 | +2.23 | +5.55 | 3 | 1 |
| old | A1 | 28 | +2.35 | +3.57 | 2 | 11 |
| old | A2 | 22 | -0.20 | +4.88 | 2 | 2 |
