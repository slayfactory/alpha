# TK-1125 retune report — reducer output

**не посчитано: no cell is admitted among 153 tune cells (the funnel below says which condition removes them).**

Inputs: cells `s1/cells.tsv, s1b/cells.tsv, s2/cells.tsv` (153 cells), book `s1/book.tsv, s1b/book.tsv, s2/book.tsv` (3672 rows, 0 outside the spans), D0 = 10000 $ (no leverage), tune 2026-10-01..2026-12-18 (October 2026 / November 2026 / December 1–18 2026), check none yet; guards given: R3 197350, R2 189319.

No `coin3.tsv`: admission (c) reads the SUM over the tune blocks of the book's own `no_top3` (net without each block's three best coins) — it never exceeds the pooled number, so a pass is a pass and a fail may be a false fail; coins traded = the most coins of one block; the `all tune days` row has no best coin.

## 1. Funnel (§ 6.1 admission, per cell; (a) – (e) in every phase of the cell, (h) on the median over its phases)

| stage | cells | with book rows | admitted | fail (a) month ≥ 0 | fail (b) positions | fail (c) no top-3 coins | fail (d) end of tape | fail (e) peak ≤ D0 | fail (h) exposure | conditions n/a (cell × condition) | marked windows not joined (f) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| ctrl | 3 | 3 | 0 | 3 | 3 | 1 | 2 | 0 | 3 | 0 | 0 |
| s1 | 12 | 12 | 0 | 9 | 3 | 2 | 9 | 0 | 12 | 0 | 0 |
| s1b | 13 | 13 | 0 | 10 | 6 | 4 | 12 | 0 | 13 | 0 | 0 |
| s2 | 125 | 125 | 0 | 106 | 73 | 35 | 107 | 0 | 125 | 0 | 0 |

The exposure guard (h): net $ per 1 000 $ of mean open notional pooled over the tune blocks ≥ 197350 (R3), 189319 (R2) — 0.9 × the same-base live control's median over its phases.

## 2. Controls first (the live R3 / R2 and the R2 best, calendar months on D0)

### `s1:900` — control live-r3 (live-r3, base r3:0.33:2:1:1;np=1;kg=0.05, stage ctrl)

S = -1.91 · v2 mean score 1.36 · lowest block October 2026 (per-block m %/30 d: October 2026 2.26, November 2026 2.61, December 1–18 2026 2.90) · phases 8 · net per 1 000 $ mean open 290 (guard 197350) · coins traded 23 · netted 1.6 % of fills · admission a/b/c/d/e/h = FAIL/FAIL/pass/FAIL/pass/FAIL.

Phase `125` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 3255 | 0.75% | 74.80 | 222.12 | 2.22% | 57.1 | 2.15 | 6 | 212 | 32 | ×3 (SOLUSDT) | 24 |
| November 2026 | 30 | 10000 | 9000 | 5.41% | 541.10 | 373.04 | 3.73% | 45.2 | 10.68 | 9 | 155 | 13 | ×2 (ADAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 3061 | 0.93% | 93.10 | 367.22 | 3.67% | 58.7 | 2.63 | 4 | 63 | 20 | ×2 (ADAUSDT) | 6 |
| all tune days | 79 | 10000 | 9000 | 7.09% | 709.00 | 373.04 | 3.73% | 53.0 | 5.64 | 9 | 430 | 32 | ×3 (SOLUSDT) | 24 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 87.04 | -49.62 | 121, 393.18 | 91, -318.38 | 3.25 | -3.50 | 0.93 | 50.37 (0.50%) | 21.25 (0.21%) | ETHUSDT |
| November 2026 | 29.92 | -98.13 | 70, 1782.78 | 85, -1241.68 | 25.47 | -14.61 | 1.74 | 332.02 (3.32%) | 180.14 (1.80%) | ETHUSDT |
| December 1–18 2026 | 41.11 | -138.85 | 37, 677.86 | 26, -584.75 | 18.32 | -22.49 | 0.81 | 77.57 (0.78%) | 64.68 (0.65%) | DOGEUSDT |
| all tune days | 87.04 | -138.85 | 228, 2853.81 | 202, -2144.81 | 12.52 | -10.62 | 1.18 | 459.97 (4.60%) | 266.08 (2.66%) |  |

months ≥ 3 % of deposit: 1 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 424 | 1.18 | 17.49 | 2.12 | 28.42 | none | 0.71 | 0.33 | 0.30 | 15.0 | 41 | 1816.9 | 3.53 | 15 |
| November 2026 | 310 | 0.65 | 1.49 | 0.65 | 0.02 | none | 1.29 | 0.90 | 0.82 | 10.0 | 132 | 4094.8 | 34.91 | 4 |
| December 1–18 2026 | 126 | 0.00 | 7.76 | 0.00 | 20.92 | none | 0.00 | 0.31 | 0.25 | 10.0 | 63 | 1466.6 | 14.78 | 0 (open) |
| all tune days | 860 | 0.81 | 1.97 | 1.28 | 0.27 | none | 0.81 | 0.90 | 0.82 | 15.0 | 272 | 2602.1 | 16.49 | 15 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 0.75 / 2.34 / 5.41; November 2026 0.26 / 2.61 / 5.41; December 1–18 2026 -1.97 / 1.74 / 3.76; 

### `s1:901` — control live-r2 (live-r2, base r2:10:p15:a0.33@1;np=1;kg=0.05, stage ctrl)

S = -1.01 · v2 mean score 1.02 · lowest block December 1–18 2026 (per-block m %/30 d: October 2026 2.83, November 2026 3.32, December 1–18 2026 2.61) · phases 8 · net per 1 000 $ mean open 242 (guard 189319) · coins traded 34 · netted 2.0 % of fills · admission a/b/c/d/e/h = FAIL/FAIL/pass/FAIL/pass/FAIL.

Phase `125` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 6570 | 3.32% | 332.43 | 85.78 | 0.86% | 61.9 | 8.49 | 13 | 197 | 37 | ×4 (XRPUSDT) | 8 |
| November 2026 | 30 | 10000 | 5901 | 1.57% | 157.06 | 201.95 | 2.02% | 47.1 | 3.55 | 14 | 119 | 39 | ×6 (SOLUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 9000 | 2.16% | 215.74 | 413.88 | 4.14% | 50.4 | 8.14 | 12 | 121 | 27 | ×1 (XRPUSDT) | 5 |
| all tune days | 79 | 10000 | 9000 | 7.05% | 705.23 | 413.88 | 4.14% | 54.7 | 6.44 | 14 | 437 | 39 | ×6 (SOLUSDT) | 11 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 50.72 | -130.55 | 122, 1291.00 | 75, -958.57 | 10.58 | -12.78 | 0.83 | 236.55 (2.37%) | 160.41 (1.60%) | ETHUSDT |
| November 2026 | 46.18 | -43.80 | 56, 847.22 | 63, -690.16 | 15.13 | -10.95 | 1.38 | 123.83 (1.24%) | 85.50 (0.85%) | DOGEUSDT |
| December 1–18 2026 | 57.69 | -159.78 | 61, 809.54 | 60, -593.80 | 13.27 | -9.90 | 1.34 | 135.06 (1.35%) | 72.14 (0.72%) | XRPUSDT |
| all tune days | 57.69 | -159.78 | 239, 2947.76 | 198, -2242.53 | 12.33 | -11.33 | 1.09 | 495.44 (4.95%) | 318.05 (3.18%) |  |

months ≥ 3 % of deposit: 1 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 394 | 2.54 | 5.57 | 1.78 | 3.58 | none | 1.02 | 0.66 | 0.43 | 20.0 | 118 | 2819.2 | 16.87 | 2 |
| November 2026 | 238 | 2.10 | 0.74 | 3.36 | 18.32 | none | 0.00 | 0.59 | 0.61 | 30.0 | 56 | 2807.0 | 13.20 | 2 |
| December 1–18 2026 | 242 | 0.00 | 4.90 | 0.83 | 1.31 | none | 0.00 | 0.90 | 0.82 | 5.0 | 56 | 3841.1 | 17.83 | 1 |
| all tune days | 874 | 1.72 | 0.96 | 1.95 | 6.17 | none | 0.46 | 0.90 | 0.82 | 30.0 | 231 | 3047.4 | 16.14 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 -1.39 / 2.92 / 5.55; November 2026 0.79 / 3.32 / 7.16; December 1–18 2026 -0.21 / 1.57 / 2.99; 

### `s1:902` — control ctrl-902 (ctrl-902, base r2:10:p15:a0.33@1;np=1;kg=0.05, stage ctrl)

S = -0.72 · v2 mean score 2.56 · lowest block December 1–18 2026 (per-block m %/30 d: October 2026 4.69, November 2026 3.45, December 1–18 2026 2.97) · phases 8 · net per 1 000 $ mean open 435 (guard 189319) · coins traded 21 · netted 2.0 % of fills · admission a/b/c/d/e/h = FAIL/FAIL/FAIL/pass/pass/FAIL.

Phase `625` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 3663 | 5.39% | 538.74 | 185.75 | 1.86% | 60.2 | 9.25 | 12 | 103 | 16 | ×2 (SOLUSDT) | 5 |
| November 2026 | 30 | 10000 | 3000 | 3.63% | 363.31 | 386.96 | 3.87% | 68.4 | 5.76 | 11 | 158 | 19 | ×4 (DOGEUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 8279 | 0.33% | 33.02 | 215.62 | 2.16% | 50.0 | 1.29 | 12 | 66 | 33 | ×1 (BTCUSDT) | 7 |
| all tune days | 79 | 10000 | 8279 | 9.35% | 935.06 | 386.96 | 3.87% | 62.1 | 6.29 | 12 | 327 | 33 | ×4 (DOGEUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 89.45 | -34.43 | 62, 2016.11 | 41, -1477.37 | 32.52 | -36.03 | 0.90 | 380.68 (3.81%) | 230.43 (2.30%) | BTCUSDT |
| November 2026 | 82.32 | -87.18 | 108, 1408.35 | 50, -1045.04 | 13.04 | -20.90 | 0.62 | 269.20 (2.69%) | 156.56 (1.57%) | ETHUSDT |
| December 1–18 2026 | 41.60 | -71.40 | 33, 401.86 | 33, -368.84 | 12.18 | -11.18 | 1.09 | 26.68 (0.27%) | 21.55 (0.22%) | XRPUSDT |
| all tune days | 89.45 | -87.18 | 203, 3826.32 | 124, -2891.25 | 18.85 | -23.32 | 0.81 | 676.57 (6.77%) | 408.53 (4.09%) |  |

months ≥ 3 % of deposit: 2 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 206 | 2.91 | 3.25 | 0.97 | 3.26 | none | 0.00 | 0.37 | 0.49 | 10.0 | 248 | 2168.6 | 52.30 | 1 (open) |
| November 2026 | 316 | 2.53 | 0.69 | 2.53 | 7.03 | none | 0.32 | 0.30 | 0.24 | 20.0 | 289 | 1255.8 | 22.99 | 2 |
| December 1–18 2026 | 132 | 0.76 | 64.23 | 0.00 | 72.00 | none | 0.00 | 0.83 | 0.61 | 5.0 | 9 | 3858.5 | 5.00 | 0 (open) |
| all tune days | 654 | 2.29 | 4.41 | 1.53 | 2.07 | none | 0.15 | 0.83 | 0.61 | 20.0 | 424 | 2207.0 | 28.60 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 1.87 / 4.84 / 6.41; November 2026 -1.72 / 3.45 / 4.46; December 1–18 2026 0.33 / 1.78 / 3.72; 


## 3. Sensitivity of S to every axis (one at a time AND all at once)

- all stage-1 points: rows 12 (all analysed axes active); linear R² singles 0.997 / with the 190 products 1.000; tree R² 0.000 (depth 4, leaf ≥ 30).
- R2 points only: rows 8 (all analysed axes active); linear R² singles 1.000 / with the 190 products 1.000; tree R² 0.000 (depth 4, leaf ≥ 30).
- R3 points only: rows 4 (all analysed axes active); linear R² singles 1.000 / with the 190 products 1.000; tree R² 0.000 (depth 4, leaf ≥ 30).

S is the score of § 6.2 (worst tune block, per 30 days of D0, ½ phase range). `eta2` = the share of the variance of S that the LEVELS of ONE axis explain (one-hot first-order effect, the primary view); `tree` = regression-tree importance; `beta` = standardised coefficient of the level index with ALL axes in the linear model at once; E1 / E2 / E4 are read on the R2 points only (inert on R3).

| axis | levels | eta2 all | eta2 R2 | eta2 R3 | tree (all) | beta (all) | level means of S (all points; R2 for inert axes) | best level → worst level |
|---|---|---|---|---|---|---|---|---|
| E1 | 9 | R2 only | 0.9989 | inert | — | — | 0:-0.65 1:-0.05 2:0.13 3:-0.53 4:none 5:-0.43 6:none 7:-0.98 8:0.70 | 8 (0.70) → 7 (-0.98) |
| E2 | 9 | R2 only | 0.9989 | inert | — | — | 0:-0.65 1:-0.05 2:0.13 3:-0.53 4:none 5:-0.43 6:none 7:-0.98 8:0.70 | 8 (0.70) → 7 (-0.98) |
| K3 | 5 | 0.4401 | 0.8871 | 1.0000 | 0.0000 | -0.042 | 0:-0.26 1:0.22 2:-0.87 3:-0.20 4:-0.44 | 1 (0.22) → 2 (-0.87) |
| E9 | 7 | 0.4378 | 0.9104 | 1.0000 | 0.0000 | 0.425 | 0:-0.69 1:-0.20 2:-0.87 3:-0.05 4:-0.08 5:-0.50 6:0.32 | 6 (0.32) → 2 (-0.87) |
| E3 | 9 | 0.3263 | 0.9989 | 1.0000 | 0.0000 | 0.142 | 0:-0.65 1:-0.05 2:-0.48 3:-0.53 4:-0.29 5:-0.43 6:0.32 7:-0.98 8:-0.20 | 6 (0.32) → 7 (-0.98) |
| E4 | 3 | R2 only | 0.3123 | inert | — | — | 0:-0.59 1:-0.51 2:-0.01 | 2 (-0.01) → 0 (-0.59) |
| E5 | 6 | 0.2252 | 0.5944 | 1.0000 | 0.0000 | 0.101 | 0:-0.11 1:-0.98 2:-0.47 3:-0.65 4:-0.17 5:-0.17 | 0 (-0.11) → 1 (-0.98) |
| E6 | 6 | 0.2252 | 0.5944 | 1.0000 | 0.0000 | 0.000 | 0:-0.11 1:-0.98 2:-0.47 3:-0.65 4:-0.17 5:-0.17 | 0 (-0.11) → 1 (-0.98) |
| K1 | 6 | 0.2252 | 0.5944 | 1.0000 | 0.0000 | 0.037 | 0:-0.11 1:-0.98 2:-0.47 3:-0.65 4:-0.17 5:-0.17 | 0 (-0.11) → 1 (-0.98) |
| E13 | 6 | 0.2252 | 0.5944 | 1.0000 | 0.0000 | 0.130 | 0:-0.17 1:-0.11 2:-0.98 3:-0.47 4:-0.65 5:-0.17 | 1 (-0.11) → 2 (-0.98) |
| E14 | 6 | 0.2252 | 0.5944 | 1.0000 | 0.0000 | 0.000 | 0:-0.17 1:-0.11 2:-0.98 3:-0.47 4:-0.65 5:-0.17 | 1 (-0.11) → 2 (-0.98) |
| B0 | 2 | 0.0515 | — | inert | 0.0000 | 0.289 | 0:-0.54 1:-0.28 | 1 (-0.28) → 0 (-0.54) |
| E7 | 4 | 0.0308 | 0.2432 | 0.0648 | 0.0000 | -0.060 | 0:-0.30 1:-0.55 2:-0.31 3:-0.43 | 0 (-0.30) → 1 (-0.55) |
| E8 | 4 | 0.0308 | 0.2432 | 0.0648 | 0.0000 | 0.000 | 0:-0.30 1:-0.55 2:-0.31 3:-0.43 | 0 (-0.30) → 1 (-0.55) |
| E12 | 4 | 0.0308 | 0.2432 | 0.0648 | 0.0000 | 0.113 | 0:-0.43 1:-0.30 2:-0.55 3:-0.31 | 1 (-0.30) → 2 (-0.55) |
| K4 | 4 | 0.0308 | 0.2432 | 0.0648 | 0.0000 | 0.142 | 0:-0.30 1:-0.55 2:-0.31 3:-0.43 | 0 (-0.30) → 1 (-0.55) |
| E16 | 2 | 0.0260 | 0.1850 | inert | 0.0000 | 0.202 | 0:-0.49 1:-0.31 | 1 (-0.31) → 0 (-0.49) |
| E11 | 3 | 0.0097 | 0.3123 | 1.0000 | 0.0000 | -0.051 | 0:-0.37 1:-0.29 2:-0.44 | 1 (-0.29) → 2 (-0.44) |
| K2 | 3 | 0.0097 | 0.3123 | 1.0000 | 0.0000 | 0.026 | 0:-0.29 1:-0.44 2:-0.37 | 0 (-0.29) → 1 (-0.44) |
| K5 | 3 | 0.0097 | 0.3123 | 1.0000 | 0.0000 | -0.014 | 0:-0.29 1:-0.44 2:-0.37 | 0 (-0.29) → 1 (-0.44) |

The six axes of stage 2 (eta2 order, at most 2 filter axes — F5b): **E1, E2, K3, E9, E3, E4**; skipped filter axes: none. R3 region (from the R3 points): E9, K3, E3, E5, E6, E11. Tune blocks: October 2026, November 2026, December 1–18 2026.

The 20 largest two-way products of the joint linear model (standardised; the products are read beside, not instead of, the single axes):

| axis A | axis B | beta of A × B |
|---|---|---|
| B0 | E9 | -0.4371 |
| E3 | E7 | -0.3633 |
| B0 | E11 | -0.2931 |
| E3 | E5 | -0.2896 |
| B0 | E3 | 0.2667 |
| B0 | E16 | 0.2210 |
| E3 | E16 | 0.1909 |
| B0 | E5 | 0.1861 |
| E3 | E9 | -0.1544 |
| B0 | E7 | -0.1424 |
| E3 | K2 | 0.1139 |
| E5 | E12 | 0.1130 |
| B0 | K3 | -0.1011 |
| B0 | E13 | 0.0979 |
| E3 | K1 | 0.0942 |
| E3 | E11 | 0.0800 |
| E7 | E9 | 0.0795 |
| E3 | E12 | 0.0735 |
| E5 | E6 | 0.0726 |
| E7 | E8 | 0.0723 |

## 4. Stage 1: the seeds

Seed score = the median S over the filter points of ONE entry point (H2: a robustness-over-filters screen, NOT an entry-neighbourhood plateau); a seed is a candidate only if ≥ 3 of its filter points are admitted; stage-2 centres = the top ≤ 3 candidates ≥ 3 half-steps (L1) apart on the six axes; the centre is the entry point at its lower-median filter point.

| rank | entry | base | filter points | admitted | seed score S (median) | candidate | stage-2 centre | centre cell | centre S |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 2 | R2 | 4 | 0 | -0.22 | no |  | s1:11 | -0.40 |
| 2 | 1 | R2 | 4 | 0 | -0.55 | no |  | s1:6 | -0.65 |
| 3 | 0 | R3 | 4 | 0 | -0.69 | no |  | s1:0 | -1.09 |

## 5. Stage 1b: one-axis-at-a-time profiles

One axis at a time, the other axes fixed at the centre (the owner's «тоже», beside the joint sample): S per level, ✓ = admitted.

| centre | centre S | axis | S by level |
|---|---|---|---|
| s1:5 | -0.98 | E7 | 0: -0.80 · 1: -0.52 · 2: -1.89 |
| s1:5 | -0.98 | E9 | 1: -0.24 · 2: 0.38 · 3: -2.39 · 4: -0.04 · 5: -0.13 · 6: -1.07 |
| s1:5 | -0.98 | K3 | 0: -0.88 · 1: -0.60 · 3: 0.06 · 4: -0.97 |

## 6. Stage 2: plateau, ring, carried centres

Plateau score = p25 of S over the cell's 3^k block (k = the axes that vary in its region); a candidate qualifies when ≥ 90 % of the block is admitted, the plateau score > 0, its own S ≤ 1.5 × the block's median S and the ring is positive (p25 of S over the ring cells > 0). Cells with an incomplete block: 0.

| # | cell | region | own S | plateau (p25) | block | admitted % | block median S | spike test | qualifies before the ring | ring | carried |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | s2:31 | A | -0.78 | -0.84 | 27 | 0.0 | -0.72 | FAIL | FAIL | not run |  |
| 2 | s2:41 | A | -0.95 | -0.84 | 27 | 0.0 | -0.68 | FAIL | FAIL | not run |  |
| 3 | s2:66 | A | -0.73 | -0.88 | 27 | 0.0 | -0.63 | FAIL | FAIL | not run |  |
| 4 | s2:32 | A | -1.56 | -0.89 | 27 | 0.0 | -0.78 | pass | FAIL | not run |  |
| 5 | s2:82 | A | -1.40 | -0.91 | 27 | 0.0 | -0.69 | pass | FAIL | not run |  |
| 6 | s2:56 | A | -1.16 | -0.92 | 27 | 0.0 | -0.72 | pass | FAIL | not run |  |
| 7 | s2:36 | A | -0.56 | -0.93 | 27 | 0.0 | -0.81 | FAIL | FAIL | not run |  |
| 8 | s2:81 | A | -0.89 | -0.94 | 27 | 0.0 | -0.72 | FAIL | FAIL | not run |  |
| 9 | s2:61 | A | 0.03 | -0.95 | 27 | 0.0 | -0.78 | FAIL | FAIL | not run |  |
| 10 | s2:91 | A | -1.07 | -0.96 | 27 | 0.0 | -0.63 | pass | FAIL | not run |  |
| 11 | s2:57 | A | -0.94 | -0.97 | 27 | 0.0 | -0.74 | FAIL | FAIL | not run |  |
| 12 | s2:33 | A | -0.74 | -0.99 | 27 | 0.0 | -0.80 | FAIL | FAIL | not run |  |
| 13 | s2:83 | A | -0.13 | -1.01 | 27 | 0.0 | -0.69 | FAIL | FAIL | not run |  |
| 14 | s2:86 | A | 0.02 | -1.01 | 27 | 0.0 | -0.80 | FAIL | FAIL | not run |  |
| 15 | s2:87 | A | -1.01 | -1.01 | 27 | 0.0 | -0.69 | FAIL | FAIL | not run |  |
| 16 | s2:88 | A | -0.69 | -1.01 | 27 | 0.0 | -0.67 | FAIL | FAIL | not run |  |
| 17 | s2:92 | A | 0.81 | -1.01 | 27 | 0.0 | -0.68 | FAIL | FAIL | not run |  |
| 18 | s2:42 | A | -0.37 | -1.01 | 27 | 0.0 | -0.78 | FAIL | FAIL | not run |  |
| 19 | s2:67 | A | -1.17 | -1.04 | 27 | 0.0 | -0.72 | pass | FAIL | not run |  |
| 20 | s2:62 | A | -0.85 | -1.04 | 27 | 0.0 | -0.83 | FAIL | FAIL | not run |  |
| 21 | s2:37 | A | -0.83 | -1.06 | 27 | 0.0 | -0.83 | FAIL | FAIL | not run |  |
| 22 | s2:38 | A | -1.34 | -1.06 | 27 | 0.0 | -0.83 | pass | FAIL | not run |  |
| 23 | s2:93 | A | -0.07 | -1.07 | 27 | 0.0 | -0.69 | FAIL | FAIL | not run |  |
| 24 | s2:63 | A | -0.83 | -1.09 | 27 | 0.0 | -0.74 | FAIL | FAIL | not run |  |
| 25 | s2:58 | A | 0.62 | -1.09 | 27 | 0.0 | -0.74 | FAIL | FAIL | not run |  |
| 26 | s2:68 | A | -1.64 | -1.12 | 27 | 0.0 | -0.72 | pass | FAIL | not run |  |
| 27 | s2:43 | A | -0.72 | -1.14 | 27 | 0.0 | -0.72 | FAIL | FAIL | not run |  |

Rings still to run (qualifying candidates in plateau order, cap 10): 0; list in `rings-to-run.tsv`.

## 7. Leave-one-month-out of the whole selection

The whole selection (S, admission, seeds, plateau) is redone on the other two blocks; the left-out block is then read for the picks and for the controls (median over phases, % of D0 per 30 days). `drop` = the picks' S on the remaining blocks minus their left-out value.

| left out | what | cell | base | S on the other blocks | left-out m %/30 d | drop |
|---|---|---|---|---|---|---|
| October 2026 | control live-r3 (R3) | s1:900 | R3 | -2.18 | 2.26 | -4.44 |
| October 2026 | control live-r2 (R2) | s1:901 | R2 | -1.01 | 2.83 | -3.84 |
| October 2026 | control ctrl-902 (R2) | s1:902 | R2 | -0.83 | 4.69 | -5.52 |
| November 2026 | control live-r3 (R3) | s1:900 | R3 | -1.86 | 2.61 | -4.47 |
| November 2026 | control live-r2 (R2) | s1:901 | R2 | -0.92 | 3.32 | -4.24 |
| November 2026 | control ctrl-902 (R2) | s1:902 | R2 | 0.43 | 3.45 | -3.02 |
| December 1–18 2026 | control live-r3 (R3) | s1:900 | R3 | -0.13 | 2.90 | -3.03 |
| December 1–18 2026 | control live-r2 (R2) | s1:901 | R2 | -0.56 | 2.61 | -3.17 |
| December 1–18 2026 | control ctrl-902 (R2) | s1:902 | R2 | -0.06 | 2.97 | -3.03 |

Bar before the check (G5 b, ours; the pipeline's first pick against the same-base live control, same block): the pick is ≤ the control on the left-out block in **0 of 0** blocks; label «no gain out of month» when ≥ 2 of 3.

H6: the lowest block is `December 1–18 2026` for 0 of the top 5 admitted cells and for 2 of 3 controls (the 18-day block has ≈ 1.29 × the noise of a 30-day block, so the minimum falls on it more often by chance).

## 8. Calendar-month tables of the finalists (tune months, and the check months when the book has them)


## 9. Robustness block (median phase)

- `s1:900` phase 125 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 1 of 3; worst month October 2026 (0.75 %); worst 3-month stretch 7.09 % of D0; best month November 2026 (541.10 $) and the sum without it 167.90 $ (total 709.00 $); net without the best day 618.93 $; перехай carried across the months: 2026-10 24, 2026-11 8, 2026-12 6.
- `s1:901` phase 125 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 1 of 3; worst month November 2026 (1.57 %); worst 3-month stretch 7.05 % of D0; best month October 2026 (332.43 $) and the sum without it 372.80 $ (total 705.23 $); net without the best day 643.34 $; перехай carried across the months: 2026-10 8, 2026-11 7, 2026-12 6.
- `s1:902` phase 625 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 2 of 3; worst month December 1–18 2026 (0.33 %); worst 3-month stretch 9.35 % of D0; best month October 2026 (538.74 $) and the sum without it 396.33 $ (total 935.06 $); net without the best day 830.08 $; перехай carried across the months: 2026-10 5, 2026-11 8, 2026-12 7.

## 10. Trial count and the label

Trial count of the registration: 67941 (stage 1 16 384 + 1b 492 + 2 46 875 + stage 3 4 190, SPEC § 2). Realised in `cells.tsv`: 153 cells of the tune stages (s1, s1b, s2, ring, controls), 0 of stage 3; distinct fill sets (hash of the `fp_in` series) among the tune cells: 153; distinct `canon` strings (the same trial counted once): 153. Label: «best of ≤ 3 carried, selected from 153 tune cells (distinct fill sets: 153)».
