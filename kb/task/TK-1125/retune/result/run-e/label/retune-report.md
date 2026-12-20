# TK-1125 retune report — reducer output

**carried centre `s2:3916` (R2): S = 7.28 % of D0 per 30 days (worst tune block November 2026, phase band 7.72 … 11.18); the same-base live control: S = 3.15. Tune score of ONE cell chosen among 44798 — a direction, not a result.**

Inputs: cells `ctrl/cells.tsv, s1/cells.tsv, s1b/cells.tsv, s2/cells.tsv, s2r3/cells.tsv, ring/cells.tsv` (44798 cells), book `ctrl/book.tsv, s1/book.tsv, s1b/book.tsv, s2/book.tsv, s2r3/book.tsv, ring/book.tsv` (439272 rows, 0 outside the spans), D0 = 10000 $ (no leverage), tune 2026-10-01..2026-12-18 (October 2026 / November 2026 / December 1–18 2026), check none yet; exposure guards (h), net $ per 1 000 $ of mean open notional pooled over the tune blocks: R3 guard 197350 = 0.9 × the median 219277 of the live control `ctrl:0`'s 4 parts (0 181110 / 250 218431 / 500 279176 / 750 220124); R2 guard 189319 = 0.9 × the median 210354 of the live control `ctrl:1`'s 4 parts (0 185411 / 250 234465 / 500 231184 / 750 189524).

**Note: 6 profile cell(s) (`prof:<centre>`) have no resolvable varied axis (the centre is not a cell of the same file, or the cell differs from it on ≠ 1 axes): left out of § 5**

**Note: READING NOT REGISTERED: bar (b) is 0 positions per 30 days (registered 100; 0 = never rejects); label only, `pos30_min` / `pos30_med` of `cells-scored.tsv` hold the number per cell**

## 1. Funnel (§ 6.1 admission, per cell; (a) – (e) in every phase of the cell, (h) on the median over its phases, (p) every part the book header lists is there)

| stage | cells | with book rows | admitted | fail (a) month ≥ 0 | fail (b) positions | fail (c) no top-3 coins | fail (d) end of tape | fail (e) peak ≤ D0 | fail (h) exposure | fail (p) a phase of the header missing | conditions n/a (cell × condition) | marked windows not joined (f) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| ctrl | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| ring | 57 | 57 | 56 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |
| s1 | 16384 | 16384 | 8385 | 6777 | 0 | 4500 | 369 | 83 | 2066 | 0 | 0 | 0 |
| s1b | 229 | 229 | 171 | 37 | 0 | 5 | 2 | 4 | 46 | 0 | 0 | 0 |
| s2 | 28125 | 28125 | 21364 | 3802 | 0 | 5134 | 0 | 0 | 77 | 0 | 0 | 0 |

The exposure guard (h): net $ per 1 000 $ of mean open notional pooled over the tune blocks ≥ 197350 (R3), 189319 (R2) — 0.9 × the median over the parts of the same-base live control (computed here from the book, not read from a file).

## 2. Controls first (the live R3 / R2 and the R2 best, calendar months on D0)

### `ctrl:0` — control live-r3 (live-r3, base r3:0.33:0:1:0:1440:1;np=1;kg=0.05;cl=4;nw=1800;sf=0.0002;taux=0;topn=20;rg=1.5;dmax=0;ls=1;lk=0;ln=10, stage ctrl)

S = 2.38 · v2 mean score 11.21 · lowest block December 1–18 2026 (per-block m %/30 d: October 2026 26.97, November 2026 10.15, December 1–18 2026 8.86) · phases 4 · net per 1 000 $ mean open 219277 (guard 197350) · coins traded 95 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 5500 | 29.36% | 28.41% | 2936.03 | 372.29 | 3.72% | 74.3 | 10.66 | 4 | 596 | 50 | ×8 (PARTIUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 6.90% | 6.90% | 690.02 | 751.06 | 7.51% | 68.2 | 2.68 | 5 | 704 | 51 | ×9 (AKEUSDT) | 6 |
| December 1–18 2026 | 18 | 10000 | 6000 | 7.16% | 11.93% | 715.88 | 801.79 | 8.02% | 73.5 | 3.68 | 4 | 359 | 45 | ×9 (AVAAIUSDT) | 13 |
| all tune days | 79 | 10000 | 6000 | 43.42% | 16.49% | 4341.92 | 945.83 | 9.46% | 71.5 | 5.92 | 5 | 1659 | 96 | ×9 (AKEUSDT) | 20 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 118.29 | -180.14 | 443, 5803.56 | 153, -2867.54 | 13.10 | -18.74 | 0.70 | 2439.46 (24.39%) | 1627.09 (16.27%) | AGTUSDT |
| November 2026 | 130.42 | -346.80 | 480, 4318.60 | 224, -3628.58 | 9.00 | -16.20 | 0.56 | 494.20 (4.94%) | 203.01 (2.03%) | BULLAUSDT |
| December 1–18 2026 | 189.69 | -454.24 | 264, 3391.82 | 95, -2675.95 | 12.85 | -28.17 | 0.46 | 193.11 (1.93%) | -88.26 (-0.88%) | LYNUSDT |
| all tune days | 189.69 | -454.24 | 1187, 13513.98 | 472, -9172.07 | 11.38 | -19.43 | 0.59 | 3552.22 (35.52%) | 2440.56 (24.41%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 1109 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.55 | 0.05 | 40.0 | 161662 | 18.2 | 52.95 | 1 |
| November 2026 | 1239 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 34940 | 19.7 | 11.14 | 1 (open) |
| December 1–18 2026 | 684 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.60 | 0.10 | 45.0 | 31059 | 23.0 | 20.93 | 9 |
| all tune days | 3032 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.60 | 0.10 | 45.0 | 218431 | 19.9 | 28.64 | 9 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 26.06 / 27.87 / 29.36; November 2026 6.06 / 10.15 / 14.07; December 1–18 2026 3.28 / 5.32 / 13.37; 

### `ctrl:1` — control live-r2 (live-r2, base r2:10:p15:a0.33@1:0:1:0:1440:1;np=1;kg=0.05;cl=4;nw=1800;sf=0.0002;taux=0;topn=20;rg=1.5;dmax=0;ls=1;lk=0;ln=10, stage ctrl)

S = 3.15 · v2 mean score 15.47 · lowest block November 2026 (per-block m %/30 d: October 2026 31.42, November 2026 6.03, December 1–18 2026 17.59) · phases 4 · net per 1 000 $ mean open 210354 (guard 189319) · coins traded 96 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 6000 | 29.33% | 28.39% | 2933.44 | 500.64 | 5.01% | 75.2 | 11.45 | 6 | 656 | 51 | ×10 (1000000BOBUSDT) | 9 |
| November 2026 | 30 | 10000 | 5000 | 7.80% | 7.80% | 779.78 | 776.18 | 7.76% | 69.6 | 3.15 | 5 | 753 | 53 | ×9 (PORTALUSDT) | 11 |
| December 1–18 2026 | 18 | 10000 | 6500 | 8.20% | 13.67% | 820.42 | 494.39 | 4.94% | 71.4 | 4.74 | 5 | 391 | 45 | ×10 (POWERUSDT) | 7 |
| all tune days | 79 | 10000 | 6500 | 45.34% | 17.22% | 4533.63 | 776.18 | 7.76% | 72.0 | 6.66 | 6 | 1800 | 99 | ×10 (1000000BOBUSDT) | 23 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 295.15 | -235.07 | 493, 6487.17 | 163, -3553.73 | 13.16 | -21.80 | 0.60 | 2483.55 (24.84%) | 1662.96 (16.63%) | AGTUSDT |
| November 2026 | 143.88 | -455.25 | 524, 5287.25 | 229, -4507.47 | 10.09 | -19.68 | 0.51 | 519.17 (5.19%) | 46.48 (0.46%) | BULLAUSDT |
| December 1–18 2026 | 166.16 | -243.39 | 279, 3637.36 | 112, -2816.95 | 13.04 | -25.15 | 0.52 | 567.79 (5.68%) | 235.86 (2.36%) | LYNUSDT |
| all tune days | 295.15 | -455.25 | 1296, 15411.78 | 504, -10878.15 | 11.89 | -21.58 | 0.55 | 3704.51 (37.05%) | 2629.91 (26.30%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 1245 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.60 | 0.10 | 50.0 | 132104 | 22.2 | 47.12 | 4 |
| November 2026 | 1366 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 31599 | 24.7 | 11.42 | 1 (open) |
| December 1–18 2026 | 754 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.65 | 0.10 | 50.0 | 32029 | 25.6 | 21.76 | 3 |
| all tune days | 3365 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.65 | 0.10 | 50.0 | 189524 | 23.9 | 26.95 | 18 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 29.33 / 32.47 / 35.78; November 2026 2.03 / 6.03 / 7.80; December 1–18 2026 6.89 / 10.55 / 17.50; 

### `ctrl:2` — control best-r2-w60 (best-r2-w60, base r2:60:2:a0.33@0:0:1:0:1440:1;np=1;kg=0.05;cl=4;nw=1800;sf=0.0002;taux=0;topn=20;rg=1.5;dmax=0;ls=1;lk=0;ln=10, stage ctrl)

S = 13.33 · v2 mean score 18.63 · lowest block November 2026 (per-block m %/30 d: October 2026 24.96, November 2026 14.53, December 1–18 2026 18.19) · phases 4 · net per 1 000 $ mean open 271604 (guard 189319) · coins traded 101 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 5000 | 21.81% | 21.11% | 2180.88 | 625.25 | 6.25% | 73.3 | 9.41 | 7 | 744 | 51 | ×10 (1000000BOBUSDT) | 7 |
| November 2026 | 30 | 10000 | 4000 | 20.18% | 20.18% | 2018.39 | 608.29 | 6.08% | 72.5 | 7.73 | 5 | 661 | 50 | ×8 (AKEUSDT) | 6 |
| December 1–18 2026 | 18 | 10000 | 5000 | 9.22% | 15.37% | 922.39 | 334.91 | 3.35% | 71.1 | 7.18 | 5 | 415 | 48 | ×10 (POWERUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 51.22% | 19.45% | 5121.66 | 625.25 | 6.25% | 72.5 | 8.31 | 7 | 1820 | 100 | ×10 (1000000BOBUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 252.90 | -313.86 | 545, 8002.04 | 199, -5821.16 | 14.68 | -29.25 | 0.50 | 1582.77 (15.83%) | 942.21 (9.42%) | AGTUSDT |
| November 2026 | 160.30 | -349.90 | 479, 5943.21 | 182, -3924.82 | 12.41 | -21.56 | 0.58 | 1657.80 (16.58%) | 1089.34 (10.89%) | AGTUSDT |
| December 1–18 2026 | 202.50 | -269.09 | 295, 3923.12 | 120, -3000.74 | 13.30 | -25.01 | 0.53 | 719.62 (7.20%) | 371.42 (3.71%) | AGTUSDT |
| all tune days | 252.90 | -349.90 | 1319, 17868.37 | 501, -12746.71 | 13.55 | -25.44 | 0.53 | 3960.19 (39.60%) | 2843.06 (28.43%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 1281 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 50.0 | 110778 | 19.7 | 34.05 | 2 |
| November 2026 | 1081 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 40.0 | 108837 | 18.5 | 37.34 | 2 (open) |
| December 1–18 2026 | 728 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 50.0 | 43789 | 21.1 | 25.34 | 5 |
| all tune days | 3090 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 50.0 | 261747 | 19.6 | 33.15 | 6 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 17.05 / 25.79 / 30.56; November 2026 12.97 / 14.53 / 20.18; December 1–18 2026 9.22 / 10.91 / 14.24; 


## 3. Sensitivity of S to every axis (one at a time AND all at once)

- all stage-1 points: rows 16384 (all analysed axes active); linear R² singles 0.077 / with the 190 products 0.172; tree R² 0.208 (depth 4, leaf ≥ 30).
- R2 points only: rows 8192 (all analysed axes active); linear R² singles 0.085 / with the 190 products 0.281; tree R² 0.436 (depth 4, leaf ≥ 30).
- R3 points only: rows 8192 (all analysed axes active); linear R² singles 0.140 / with the 190 products 0.325; tree R² 0.307 (depth 4, leaf ≥ 30).

S is the score of § 6.2 (worst tune block, per 30 days of D0, ½ phase range). `eta2` = the share of the variance of S that the LEVELS of ONE axis explain (one-hot first-order effect, the primary view); `tree` = regression-tree importance; `beta` = standardised coefficient of the level index with ALL axes in the linear model at once; E1 / E2 / E4 are read on the R2 points only (inert on R3).

| axis | levels | eta2 all | eta2 R2 | eta2 R3 | tree (all) | beta (all) | level means of S (all points; R2 for inert axes) | best level → worst level |
|---|---|---|---|---|---|---|---|---|
| E11 | 3 | 0.0699 | 0.0578 | 0.1105 | 0.0689 | -0.236 | 0:2.47 1:-0.14 2:-0.54 | 0 (2.47) → 2 (-0.54) |
| E2 | 9 | R2 only | 0.0573 | inert | — | — | 0:-3.06 1:-0.24 2:1.95 3:1.50 4:1.80 5:1.68 6:1.15 7:1.13 8:0.47 | 2 (1.95) → 0 (-3.06) |
| E1 | 9 | R2 only | 0.0249 | inert | — | — | 0:-0.76 1:0.92 2:1.45 3:0.01 4:1.13 5:-0.20 6:2.04 7:-0.13 8:2.03 | 6 (2.04) → 0 (-0.76) |
| E3 | 9 | 0.0145 | 0.0105 | 0.0715 | 0.0258 | 0.038 | 0:-0.33 1:-0.14 2:1.41 3:0.75 4:0.37 5:0.89 6:1.56 7:0.67 8:0.21 | 6 (1.56) → 0 (-0.33) |
| E9 | 7 | 0.0104 | 0.0168 | 0.0059 | 0.0000 | 0.000 | 0:0.81 1:0.10 2:0.26 3:1.66 4:0.04 5:0.62 6:0.69 | 3 (1.66) → 4 (0.04) |
| E13 | 6 | 0.0067 | 0.0127 | 0.0050 | 0.0369 | -0.058 | 0:0.65 1:1.40 2:0.67 3:0.50 4:0.07 5:0.30 | 1 (1.40) → 4 (0.07) |
| E14 | 6 | 0.0041 | 0.0091 | 0.0128 | 0.0109 | -0.003 | 0:1.06 1:0.55 2:0.19 3:0.37 4:0.42 5:1.00 | 0 (1.06) → 2 (0.19) |
| K3 | 5 | 0.0035 | 0.0018 | 0.0101 | 0.0000 | -0.016 | 0:1.01 1:0.83 2:0.32 3:0.23 4:0.58 | 0 (1.01) → 3 (0.23) |
| K2 | 3 | 0.0029 | 0.0020 | 0.0056 | 0.0000 | -0.044 | 0:0.83 1:0.73 2:0.20 | 0 (0.83) → 2 (0.20) |
| E16 | 2 | 0.0027 | 0.0063 | 0.0001 | 0.0000 | 0.061 | 0:0.33 1:0.86 | 1 (0.86) → 0 (0.33) |
| E12 | 4 | 0.0025 | 0.0028 | 0.0034 | 0.0000 | 0.038 | 0:0.46 1:0.50 2:0.41 3:1.03 | 3 (1.03) → 2 (0.41) |
| K4 | 4 | 0.0022 | 0.0003 | 0.0144 | 0.0000 | 0.040 | 0:0.24 1:0.53 2:0.80 3:0.83 | 3 (0.83) → 0 (0.24) |
| E5 | 6 | 0.0022 | 0.0048 | 0.0038 | 0.0038 | 0.022 | 0:0.20 1:0.80 2:0.79 3:0.45 4:0.84 5:0.50 | 4 (0.84) → 0 (0.20) |
| K1 | 6 | 0.0016 | 0.0021 | 0.0025 | 0.0000 | -0.019 | 0:0.40 1:0.68 2:1.01 3:0.54 4:0.61 5:0.40 | 2 (1.01) → 5 (0.40) |
| K5 | 3 | 0.0015 | 0.0006 | 0.0052 | 0.0000 | -0.033 | 0:0.80 1:0.66 2:0.32 | 0 (0.80) → 2 (0.32) |
| E6 | 6 | 0.0014 | 0.0053 | 0.0140 | 0.0112 | 0.004 | 0:0.60 1:0.42 2:0.66 3:0.86 4:0.74 5:0.31 | 3 (0.86) → 5 (0.31) |
| E7 | 4 | 0.0014 | 0.0040 | 0.0068 | 0.0506 | 0.039 | 0:0.29 1:0.70 2:0.78 3:0.63 | 2 (0.78) → 0 (0.29) |
| E4 | 3 | R2 only | 0.0011 | inert | — | — | 0:0.47 1:0.96 2:0.72 | 1 (0.96) → 0 (0.47) |
| B0 | 2 | 0.0005 | — | inert | 0.0000 | 0.025 | 0:0.48 1:0.72 | 1 (0.72) → 0 (0.48) |
| E8 | 4 | 0.0005 | 0.0033 | 0.0039 | 0.0000 | 0.008 | 0:0.45 1:0.68 2:0.72 3:0.54 | 2 (0.72) → 0 (0.45) |

The six axes of stage 2 (eta2 order, at most 2 filter axes — F5b): **E11, E2, E1, E3, E9, E13**; skipped filter axes: none. R3 region (from the R3 points): E11, E3, K4, E6, E14, K3. Tune blocks: October 2026, November 2026, December 1–18 2026.

The 20 largest two-way products of the joint linear model (standardised; the products are read beside, not instead of, the single axes):

| axis A | axis B | beta of A × B |
|---|---|---|
| E6 | E8 | -0.1077 |
| E11 | E12 | -0.0686 |
| E3 | E6 | -0.0652 |
| E5 | E12 | -0.0640 |
| E11 | K4 | -0.0624 |
| E5 | E11 | -0.0588 |
| B0 | E14 | -0.0552 |
| E3 | E11 | 0.0548 |
| E12 | E13 | -0.0541 |
| E3 | E12 | 0.0530 |
| E8 | E9 | 0.0523 |
| E6 | E12 | -0.0505 |
| E3 | E8 | -0.0490 |
| E6 | E7 | -0.0487 |
| E6 | E11 | 0.0486 |
| E6 | K4 | -0.0478 |
| E13 | E16 | -0.0472 |
| E6 | E13 | -0.0464 |
| E6 | E16 | -0.0450 |
| E8 | K4 | -0.0447 |

## 4. Stage 1: the seeds

Seed score = the median S over the filter points of ONE entry point (H2: a robustness-over-filters screen, NOT an entry-neighbourhood plateau); a seed is a candidate only if ≥ 25 of its filter points are admitted; stage-2 centres = the top ≤ 3 candidates ≥ 3 half-steps (L1) apart on the six axes; the centre is the entry point at its lower-median filter point.

| rank | entry | base | filter points | admitted | seed score S (median) | candidate | stage-2 centre | centre cell | centre S |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 456 | R2 | 32 | 19 | 18.24 | no |  | s1:14599 | 18.15 |
| 2 | 308 | R2 | 32 | 5 | 17.78 | no |  | s1:9884 | 17.44 |
| 3 | 242 | R2 | 32 | 31 | 11.75 | yes | **picked** | s1:7758 | 11.68 |
| 4 | 268 | R2 | 32 | 31 | 11.50 | yes | **picked** | s1:8600 | 11.47 |
| 5 | 150 | R2 | 32 | 23 | 11.22 | no |  | s1:4807 | 11.02 |
| 6 | 354 | R2 | 32 | 24 | 11.18 | no |  | s1:11329 | 10.58 |
| 7 | 90 | R2 | 32 | 32 | 10.68 | yes | **picked** | s1:2892 | 10.67 |
| 8 | 472 | R2 | 32 | 29 | 10.63 | yes |  | s1:15123 | 10.53 |
| 9 | 248 | R2 | 32 | 28 | 10.53 | yes |  | s1:7961 | 10.19 |
| 10 | 422 | R2 | 32 | 32 | 10.44 | yes |  | s1:13531 | 10.39 |
| 11 | 346 | R2 | 32 | 28 | 10.27 | yes |  | s1:11091 | 10.22 |
| 12 | 294 | R2 | 32 | 22 | 10.14 | no |  | s1:9417 | 9.93 |
| 13 | 177 | R3 | 32 | 12 | 9.88 | no |  | s1:5688 | 9.76 |
| 14 | 215 | R3 | 32 | 26 | 9.27 | yes |  | s1:6901 | 8.88 |
| 15 | 112 | R2 | 32 | 30 | 9.08 | yes |  | s1:3590 | 8.87 |
| 16 | 82 | R2 | 32 | 18 | 9.07 | no |  | s1:2653 | 8.32 |
| 17 | 448 | R2 | 32 | 32 | 9.02 | yes |  | s1:14350 | 8.98 |
| 18 | 328 | R2 | 32 | 31 | 8.24 | yes |  | s1:10517 | 8.12 |
| 19 | 52 | R2 | 32 | 28 | 8.23 | yes |  | s1:1690 | 8.18 |
| 20 | 202 | R2 | 32 | 30 | 8.18 | yes |  | s1:6481 | 8.03 |
| 21 | 100 | R2 | 32 | 26 | 7.53 | yes |  | s1:3223 | 7.38 |
| 22 | 259 | R3 | 32 | 29 | 7.52 | yes |  | s1:8314 | 7.27 |
| 23 | 106 | R2 | 32 | 32 | 7.50 | yes |  | s1:3402 | 7.25 |
| 24 | 283 | R3 | 32 | 27 | 7.32 | yes |  | s1:9063 | 7.32 |
| 25 | 385 | R3 | 32 | 19 | 7.32 | no |  | s1:12334 | 7.32 |

## 5. Stage 1b: one-axis-at-a-time profiles

One axis at a time, the other axes fixed at the centre (the owner's «тоже», beside the joint sample): S per level, ✓ = admitted.

| centre | centre S | axis | S by level |
|---|---|---|---|
| ctrl:0 | 2.38 | E11 | 1: 3.88✓ · 2: -0.98 |
| ctrl:0 | 2.38 | E12 | 0: -0.94 · 1: -0.48 · 3: 5.44✓ |
| ctrl:0 | 2.38 | E13 | 0: 1.64 · 1: 2.39✓ · 3: 4.40✓ · 4: 6.77✓ · 5: 1.12✓ |
| ctrl:0 | 2.38 | E14 | 1: -0.44 · 2: 1.60 · 3: 1.51✓ · 4: 1.44✓ · 5: 2.38✓ |
| ctrl:0 | 2.38 | E16 | 1: 7.71✓ |
| ctrl:0 | 2.38 | E3 | 0: -19.05 · 1: 1.60 · 2: 0.04 · 3: 1.87 · 4: 6.10✓ · 6: 3.50✓ · 7: 1.24 · 8: -3.44 |
| ctrl:0 | 2.38 | E5 | 1: 4.64✓ · 2: 0.55✓ · 3: 1.80✓ · 4: 2.27✓ · 5: 2.93✓ |
| ctrl:0 | 2.38 | E6 | 0: -4.48 · 1: 3.43 · 3: 1.90✓ · 4: 5.86✓ · 5: 3.94✓ |
| ctrl:0 | 2.38 | E7 | 0: -0.98✓ · 1: -0.18✓ · 3: 2.72✓ |
| ctrl:0 | 2.38 | E8 | 1: 5.45✓ · 2: 5.03✓ · 3: 3.88✓ |
| ctrl:0 | 2.38 | E9 | 0: 1.77✓ · 1: 3.33✓ · 2: 4.83✓ · 4: -1.49✓ · 5: -0.03 · 6: -4.58 |
| ctrl:0 | 2.38 | K1 | 0: 1.74✓ · 1: -5.03✓ · 3: 1.18✓ · 4: -1.67✓ · 5: -0.32 |
| ctrl:0 | 2.38 | K2 | 0: 3.88 · 2: -0.14 |
| ctrl:0 | 2.38 | K3 | 0: -0.13 · 1: 1.11 · 3: 0.40✓ · 4: 3.66✓ |
| ctrl:0 | 2.38 | K4 | 0: -0.37 · 1: 5.28✓ · 3: 7.67 |
| ctrl:0 | 2.38 | K5 | 0: 2.37✓ · 2: 2.50✓ |
| ctrl:1 | 3.15 | E1 | 0: -5.28 · 2: 1.91✓ · 3: 1.39 · 4: 5.44✓ · 5: 7.92✓ · 6: 6.84✓ · 7: 5.45✓ · 8: 5.48✓ |
| ctrl:1 | 3.15 | E11 | 1: 0.36✓ · 2: -2.90 |
| ctrl:1 | 3.15 | E12 | 0: 2.43 · 1: 3.76✓ · 3: 4.27✓ |
| ctrl:1 | 3.15 | E13 | 0: 0.86 · 1: 1.97✓ · 3: 3.92✓ · 4: 0.69✓ · 5: -1.49✓ |
| ctrl:1 | 3.15 | E14 | 1: 0.09 · 2: 1.19 · 3: 2.95✓ · 4: 2.96✓ · 5: 3.15✓ |
| ctrl:1 | 3.15 | E16 | 1: 6.71✓ |
| ctrl:1 | 3.15 | E2 | 0: -6.11 · 1: -1.77 · 2: 5.41 · 3: 10.27✓ · 4: 6.89✓ · 5: 7.97✓ · 6: 5.81✓ · 7: 6.83✓ · 8: 7.27✓ |
| ctrl:1 | 3.15 | E3 | 0: -19.05 · 1: -13.05 · 2: -11.72 · 3: -6.65 · 4: 4.71✓ · 6: 1.30✓ · 7: 2.45 · 8: -3.91 |
| ctrl:1 | 3.15 | E4 | 0: -5.05 · 2: 0.18 |
| ctrl:1 | 3.15 | E5 | 1: 5.41✓ · 2: 4.48✓ · 3: 4.08✓ · 4: 2.88✓ · 5: 2.24✓ |
| ctrl:1 | 3.15 | E6 | 0: -0.46 · 1: 0.42 · 3: 1.95✓ · 4: 3.86✓ · 5: 2.16✓ |
| ctrl:1 | 3.15 | E7 | 0: 3.20✓ · 1: 3.13✓ · 3: 3.31✓ |
| ctrl:1 | 3.15 | E8 | 1: 4.20✓ · 2: 4.26✓ · 3: 2.10✓ |
| ctrl:1 | 3.15 | E9 | 0: 3.47✓ · 1: 1.02✓ · 2: 2.74✓ · 4: 7.33✓ · 5: 6.34✓ · 6: 7.01 |
| ctrl:1 | 3.15 | K1 | 0: 2.00 · 1: -1.99✓ · 3: 4.61✓ · 4: 3.03✓ · 5: 2.39 |
| ctrl:1 | 3.15 | K2 | 0: 7.65 · 2: 2.65✓ |
| ctrl:1 | 3.15 | K3 | 0: 0.29 · 1: 2.26 · 3: 1.26✓ · 4: 5.07✓ |
| ctrl:1 | 3.15 | K4 | 0: -1.89✓ · 1: -0.39 · 3: 4.75 |
| ctrl:1 | 3.15 | K5 | 0: 3.20✓ · 2: 3.07✓ |
| ctrl:2 | 13.33 | E1 | 0: 3.44✓ · 1: 5.44✓ · 2: 4.82✓ · 3: 5.08✓ · 4: 9.29✓ · 5: 9.89✓ · 7: 10.58✓ · 8: 8.06✓ |
| ctrl:2 | 13.33 | E11 | 1: 3.72✓ · 2: -0.28 |
| ctrl:2 | 13.33 | E12 | 0: 1.03✓ · 1: 10.91✓ · 3: 12.66✓ |
| ctrl:2 | 13.33 | E13 | 0: 6.71✓ · 1: 7.67✓ · 3: 9.32✓ · 4: 3.26✓ · 5: 1.02 |
| ctrl:2 | 13.33 | E14 | 1: 5.11✓ · 2: 8.86✓ · 3: 10.82✓ · 4: 12.98✓ · 5: 13.33✓ |
| ctrl:2 | 13.33 | E16 | 1: 18.63✓ |
| ctrl:2 | 13.33 | E2 | 0: -9.42 · 1: -7.73 · 2: 1.82 · 3: 10.63✓ · 5: 13.01✓ · 6: 10.53✓ · 7: 5.46✓ · 8: 7.54✓ |
| ctrl:2 | 13.33 | E3 | 0: 6.15✓ · 1: 6.18✓ · 2: 5.62✓ · 3: 5.30✓ · 4: 10.50✓ · 6: 8.60✓ · 7: 3.04✓ · 8: 5.08✓ |
| ctrl:2 | 13.33 | E4 | 1: 12.39✓ · 2: 11.63✓ |
| ctrl:2 | 13.33 | E5 | 1: 11.29✓ · 2: 12.52✓ · 3: 13.00✓ · 4: 13.31✓ · 5: 13.33✓ |
| ctrl:2 | 13.33 | E6 | 0: 14.53 · 1: 14.71✓ · 3: 9.72✓ · 4: 11.54✓ · 5: 6.39✓ |
| ctrl:2 | 13.33 | E7 | 0: 11.90✓ · 1: 12.31✓ · 3: 13.58✓ |
| ctrl:2 | 13.33 | E8 | 1: 10.78✓ · 2: 7.45✓ · 3: 2.52✓ |
| ctrl:2 | 13.33 | E9 | 0: 8.34✓ · 1: 7.42✓ · 2: 8.54✓ · 4: 12.75✓ · 5: 13.31✓ · 6: 12.28✓ |
| ctrl:2 | 13.33 | K1 | 0: 14.04✓ · 1: 6.33✓ · 3: 7.71✓ · 4: 5.64✓ · 5: 12.71✓ |
| ctrl:2 | 13.33 | K2 | 0: 17.18 · 2: 9.85✓ |
| ctrl:2 | 13.33 | K3 | 0: 12.91✓ · 1: 9.21✓ · 3: 11.54✓ · 4: 9.98✓ |
| ctrl:2 | 13.33 | K4 | 0: 13.04✓ · 1: 13.56✓ · 3: 10.84✓ |
| ctrl:2 | 13.33 | K5 | 0: 13.33✓ · 2: 13.27✓ |

## 6. Stage 2: plateau, ring, carried centres

Plateau score = p25 of S over the cell's 3^k block (k = the axes that vary in its region); a candidate qualifies when ≥ 90 % of the block is admitted, the plateau score > 0, its own S ≤ 1.5 × the block's median S and the ring is positive (p25 of S over the ring cells > 0). Cells with an incomplete block: 0.

| # | cell | region | own S | plateau (p25) | block | admitted % | block median S | spike test | qualifies before the ring | ring | carried |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | s2:3916 | R1 | 7.28 | 4.45 | 729 | 99.3 | 6.82 | pass | pass | positive (p25 4.34 of 19) | **carried** |
| 2 | s2:3917 | R1 | 3.89 | 4.40 | 729 | 99.3 | 6.63 | pass | pass | positive (p25 1.96 of 19) | **carried** |
| 3 | s2:3941 | R1 | 6.98 | 4.24 | 729 | 99.5 | 6.39 | pass | pass | positive (p25 4.24 of 19) | **carried** |
| 4 | s2:5416 | R1 | 8.10 | 4.13 | 729 | 99.6 | 6.85 | pass | pass | not run |  |
| 5 | s2:4042 | R1 | 3.25 | 4.12 | 729 | 99.3 | 6.43 | pass | pass | not run |  |
| 6 | s2:3942 | R1 | 3.81 | 4.12 | 729 | 99.5 | 6.39 | pass | pass | not run |  |
| 7 | s2:3966 | R1 | 6.87 | 4.12 | 729 | 99.6 | 6.29 | pass | pass | not run |  |
| 8 | s2:4041 | R1 | 6.63 | 4.11 | 729 | 99.3 | 6.50 | pass | pass | not run |  |
| 9 | s2:4167 | R1 | 2.99 | 4.09 | 729 | 99.3 | 6.45 | pass | pass | not run |  |
| 10 | s2:4166 | R1 | 6.37 | 4.07 | 729 | 99.3 | 6.50 | pass | pass | not run |  |
| 11 | s2:5166 | R1 | 8.05 | 4.04 | 729 | 99.6 | 6.81 | pass | pass | not run |  |
| 12 | s2:4191 | R1 | 6.02 | 3.98 | 729 | 99.5 | 6.27 | pass | pass | not run |  |
| 13 | s2:4216 | R1 | 5.96 | 3.98 | 729 | 99.6 | 6.15 | pass | pass | not run |  |
| 14 | s2:4542 | R1 | 4.30 | 3.97 | 729 | 99.3 | 6.29 | pass | pass | not run |  |
| 15 | s2:3967 | R1 | 3.70 | 3.96 | 729 | 99.6 | 6.17 | pass | pass | not run |  |
| 16 | s2:4066 | R1 | 6.29 | 3.96 | 729 | 99.5 | 6.17 | pass | pass | not run |  |
| 17 | s2:5441 | R1 | 7.93 | 3.95 | 729 | 99.6 | 6.51 | pass | pass | not run |  |
| 18 | s2:4091 | R1 | 6.23 | 3.95 | 729 | 99.6 | 6.06 | pass | pass | not run |  |
| 19 | s2:4541 | R1 | 7.10 | 3.93 | 729 | 99.3 | 6.49 | pass | pass | not run |  |
| 20 | s2:5417 | R1 | 4.18 | 3.93 | 729 | 99.6 | 6.02 | pass | pass | not run |  |
| 21 | s2:5466 | R1 | 7.22 | 3.92 | 729 | 99.6 | 6.41 | pass | pass | not run |  |
| 22 | s2:4192 | R1 | 2.80 | 3.92 | 729 | 99.5 | 6.22 | pass | pass | not run |  |
| 23 | s2:5291 | R1 | 7.35 | 3.91 | 729 | 99.6 | 6.64 | pass | pass | not run |  |
| 24 | s2:3918 | R1 | 7.23 | 3.89 | 729 | 99.3 | 5.52 | pass | pass | not run |  |
| 25 | s2:4217 | R1 | 2.74 | 3.87 | 729 | 99.6 | 6.13 | pass | pass | not run |  |
| 26 | s2:4067 | R1 | 3.07 | 3.86 | 729 | 99.5 | 6.15 | pass | pass | not run |  |
| 27 | s2:4792 | R1 | 3.84 | 3.86 | 729 | 99.3 | 6.09 | pass | pass | not run |  |
| 28 | s2:4791 | R1 | 6.52 | 3.84 | 729 | 99.3 | 6.45 | pass | pass | not run |  |
| 29 | s2:5216 | R1 | 7.91 | 3.83 | 729 | 99.6 | 6.46 | pass | pass | not run |  |
| 30 | s2:5191 | R1 | 7.85 | 3.83 | 729 | 99.6 | 6.49 | pass | pass | not run |  |
| 31 | s2:5167 | R1 | 3.89 | 3.83 | 729 | 99.6 | 5.83 | pass | pass | not run |  |
| 32 | s2:4092 | R1 | 3.01 | 3.81 | 729 | 99.6 | 6.00 | pass | pass | not run |  |
| 33 | s2:4567 | R1 | 4.08 | 3.78 | 729 | 99.5 | 5.97 | pass | pass | not run |  |
| 34 | s2:4667 | R1 | 3.43 | 3.78 | 729 | 99.3 | 5.93 | pass | pass | not run |  |
| 35 | s2:4566 | R1 | 6.71 | 3.75 | 729 | 99.5 | 6.18 | pass | pass | not run |  |
| 36 | s2:4591 | R1 | 6.59 | 3.73 | 729 | 99.6 | 6.08 | pass | pass | not run |  |
| 37 | s2:4666 | R1 | 6.18 | 3.73 | 729 | 99.3 | 6.29 | pass | pass | not run |  |
| 38 | s2:5442 | R1 | 3.98 | 3.72 | 729 | 99.6 | 5.90 | pass | pass | not run |  |
| 39 | s2:5341 | R1 | 7.23 | 3.72 | 729 | 99.6 | 6.12 | pass | pass | not run |  |
| 40 | s2:5316 | R1 | 7.15 | 3.72 | 729 | 99.6 | 6.39 | pass | pass | not run |  |

Rings still to run (qualifying candidates in plateau order, cap 10): 10; list in `rings-to-run.tsv`.

## 7. Leave-one-month-out of the whole selection

The whole selection (S, admission, seeds, plateau) is redone on the other two blocks; the left-out block is then read for the picks and for the controls (median over phases, % of D0 per 30 days). `drop` = the picks' S on the remaining blocks minus their left-out value.

| left out | what | cell | base | S on the other blocks | left-out m %/30 d | drop |
|---|---|---|---|---|---|---|
| October 2026 | seed centre | s1:8604 | R2 | 11.49 | 16.94 | -5.45 |
| October 2026 | seed centre | s1:14350 | R2 | 8.98 | 18.25 | -9.27 |
| October 2026 | seed centre | s1:9687 | R2 | 7.19 | 10.61 | -3.42 |
| October 2026 | seed centre | s1:1497 | R2 | 6.26 | 9.29 | -3.04 |
| October 2026 | seed centre | s1:8349 | R2 | 5.60 | 5.05 | 0.54 |
| October 2026 | control live-r3 (R3) | ctrl:0 | R3 | 2.38 | 26.97 | -24.59 |
| October 2026 | control live-r2 (R2) | ctrl:1 | R2 | 3.15 | 31.42 | -28.27 |
| October 2026 | control best-r2-w60 (R2) | ctrl:2 | R2 | 13.33 | 24.96 | -11.63 |
| November 2026 | seed centre | s1:11354 | R2 | 26.19 | 9.62 | 16.57 |
| November 2026 | seed centre | s1:15113 | R2 | 18.93 | 19.55 | -0.62 |
| November 2026 | seed centre | s1:2908 | R2 | 18.82 | 10.07 | 8.75 |
| November 2026 | seed centre | s1:7744 | R2 | 18.31 | 4.07 | 14.24 |
| November 2026 | seed centre | s1:1845 | R3 | 15.30 | 7.08 | 8.22 |
| November 2026 | stage-2 candidate | s2:4591 | R2 | 22.77 | 8.05 | 14.71 |
| November 2026 | stage-2 candidate | s2:4592 | R2 | 18.65 | 6.89 | 11.76 |
| November 2026 | stage-2 candidate | s2:3966 | R2 | 19.12 | 8.40 | 10.72 |
| November 2026 | stage-2 candidate | s2:5217 | R2 | 15.59 | 6.73 | 8.87 |
| November 2026 | stage-2 candidate | s2:5216 | R2 | 17.13 | 9.40 | 7.74 |
| November 2026 | control live-r3 (R3) | ctrl:0 | R3 | 0.45 | 10.15 | -9.69 |
| November 2026 | control live-r2 (R2) | ctrl:1 | R2 | 8.75 | 6.03 | 2.72 |
| November 2026 | control best-r2-w60 (R2) | ctrl:2 | R2 | 14.96 | 14.53 | 0.43 |
| December 1–18 2026 | seed centre | s1:8577 | R2 | 16.41 | 10.96 | 5.45 |
| December 1–18 2026 | seed centre | s1:14350 | R2 | 15.62 | 11.55 | 4.07 |
| December 1–18 2026 | seed centre | s1:1685 | R2 | 12.77 | 4.17 | 8.60 |
| December 1–18 2026 | seed centre | s1:7768 | R2 | 12.27 | 23.23 | -10.96 |
| December 1–18 2026 | seed centre | s1:15120 | R2 | 11.17 | 26.39 | -15.23 |
| December 1–18 2026 | control live-r3 (R3) | ctrl:0 | R3 | 6.14 | 8.86 | -2.72 |
| December 1–18 2026 | control live-r2 (R2) | ctrl:1 | R2 | 3.15 | 17.59 | -14.44 |
| December 1–18 2026 | control best-r2-w60 (R2) | ctrl:2 | R2 | 10.93 | 18.19 | -7.26 |

Bar before the check (G5 b, ours; the pipeline's first pick against the same-base live control, same block): the pick is ≤ the control on the left-out block in **2 of 3** blocks; label «no gain out of month» when ≥ 2 of 3.

H6: the lowest block is `December 1–18 2026` for 0 of the top 5 admitted cells and for 1 of 3 controls (the 18-day block has ≈ 1.29 × the noise of a 30-day block, so the minimum falls on it more often by chance).

## 8. Calendar-month tables of the finalists (tune months, and the check months when the book has them)

### `s2:3916` — carried centre (, base r2:75:2.5:a0.275@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage s2)

S = 7.28 · v2 mean score 17.84 · lowest block November 2026 (per-block m %/30 d: October 2026 23.24, November 2026 9.01, December 1–18 2026 26.01) · phases 4 · net per 1 000 $ mean open 559243 (guard 189319) · coins traded 42 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 23.56% | 22.80% | 2355.98 | 333.61 | 3.34% | 78.9 | 9.75 | 3 | 270 | 21 | ×8 (QUSDT) | 13 |
| November 2026 | 30 | 10000 | 4000 | 11.18% | 11.18% | 1118.08 | 345.68 | 3.46% | 72.3 | 7.49 | 5 | 188 | 22 | ×8 (PORTALUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 3500 | 16.09% | 26.82% | 1609.14 | 229.22 | 2.29% | 72.2 | 8.70 | 3 | 133 | 18 | ×6 (ICNTUSDT) | 5 |
| all tune days | 79 | 10000 | 4000 | 50.83% | 19.30% | 5083.19 | 345.68 | 3.46% | 75.3 | 8.53 | 5 | 591 | 47 | ×8 (QUSDT) | 13 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 145.95 | -278.39 | 213, 4762.86 | 57, -2406.88 | 22.36 | -42.23 | 0.53 | 1679.42 (16.79%) | 700.70 (7.01%) | AGTUSDT |
| November 2026 | 121.32 | -308.64 | 136, 2619.17 | 52, -1501.10 | 19.26 | -28.87 | 0.67 | 811.37 (8.11%) | 475.75 (4.76%) | AKEUSDT |
| December 1–18 2026 | 407.28 | -189.29 | 96, 2531.95 | 37, -922.81 | 26.37 | -24.94 | 1.06 | 851.26 (8.51%) | 534.83 (5.35%) | LYNUSDT |
| all tune days | 407.28 | -308.64 | 445, 9913.98 | 146, -4830.79 | 22.28 | -33.09 | 0.67 | 4206.64 (42.07%) | 2806.29 (28.06%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 550 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 238230 | 9.9 | 85.67 | 11 |
| November 2026 | 388 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 136271 | 8.2 | 57.63 | 1 (open) |
| December 1–18 2026 | 252 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.35 | 0.00 | 30.0 | 198513 | 8.1 | 127.71 | 4 |
| all tune days | 1190 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 574802 | 8.8 | 85.43 | 11 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 21.02 / 24.02 / 33.64; November 2026 7.72 / 9.01 / 11.18; December 1–18 2026 10.70 / 15.61 / 19.12; 

### `s2:3917` — carried centre (, base r2:75:2.5:a0.275@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=2;dmax=0;ls=0.5;lk=2;ln=10, stage s2)

S = 3.89 · v2 mean score 15.91 · lowest block November 2026 (per-block m %/30 d: October 2026 23.41, November 2026 7.45, December 1–18 2026 27.01) · phases 4 · net per 1 000 $ mean open 571688 (guard 189319) · coins traded 41 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `500` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 18.65% | 18.05% | 1865.09 | 527.74 | 5.28% | 78.0 | 6.96 | 3 | 250 | 24 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 7.23% | 7.23% | 723.02 | 355.98 | 3.56% | 72.8 | 4.94 | 3 | 158 | 19 | ×6 (AGTUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 4500 | 17.80% | 29.66% | 1779.53 | 166.87 | 1.67% | 75.0 | 9.28 | 2 | 132 | 19 | ×6 (CLOUSDT) | 5 |
| all tune days | 79 | 10000 | 4500 | 43.68% | 16.59% | 4367.64 | 527.74 | 5.28% | 75.7 | 6.88 | 3 | 540 | 45 | ×8 (QUSDT) | 13 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 205.47 | -360.20 | 195, 4423.77 | 55, -2558.68 | 22.69 | -46.52 | 0.49 | 1283.75 (12.84%) | 628.93 (6.29%) | AINUSDT |
| November 2026 | 109.86 | -351.76 | 115, 2155.67 | 43, -1432.65 | 18.74 | -33.32 | 0.56 | 447.27 (4.47%) | 120.60 (1.21%) | AINUSDT |
| December 1–18 2026 | 405.97 | -166.87 | 99, 2666.06 | 33, -886.53 | 26.93 | -26.86 | 1.00 | 888.90 (8.89%) | 494.19 (4.94%) | LYNUSDT |
| all tune days | 405.97 | -360.20 | 409, 9245.50 | 131, -4877.86 | 22.61 | -37.24 | 0.61 | 3510.56 (35.11%) | 2284.47 (22.84%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 508 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 185315 | 10.1 | 73.43 | 2 |
| November 2026 | 311 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 30.0 | 98544 | 7.3 | 46.50 | 3 |
| December 1–18 2026 | 247 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.00 | 30.0 | 231462 | 7.7 | 144.09 | 3 |
| all tune days | 1066 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.00 | 40.0 | 514610 | 8.5 | 81.94 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 18.65 / 24.19 / 27.80; November 2026 3.33 / 7.45 / 10.45; December 1–18 2026 10.24 / 16.21 / 18.13; 

### `s2:3941` — carried centre (, base r2:75:2.5:a0.3@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage s2)

S = 6.98 · v2 mean score 17.49 · lowest block November 2026 (per-block m %/30 d: October 2026 22.71, November 2026 8.76, December 1–18 2026 27.00) · phases 4 · net per 1 000 $ mean open 560064 (guard 189319) · coins traded 42 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 22.64% | 21.91% | 2264.16 | 333.61 | 3.34% | 78.1 | 9.19 | 3 | 265 | 21 | ×8 (QUSDT) | 13 |
| November 2026 | 30 | 10000 | 4000 | 11.22% | 11.22% | 1121.62 | 345.68 | 3.46% | 72.6 | 7.51 | 5 | 186 | 22 | ×8 (PORTALUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 3500 | 16.20% | 26.99% | 1619.52 | 229.22 | 2.29% | 72.5 | 8.71 | 3 | 131 | 18 | ×6 (ICNTUSDT) | 5 |
| all tune days | 79 | 10000 | 4000 | 50.05% | 19.01% | 5005.30 | 345.68 | 3.46% | 75.1 | 8.32 | 5 | 582 | 47 | ×8 (QUSDT) | 13 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 145.95 | -278.39 | 207, 4696.77 | 58, -2432.61 | 22.69 | -41.94 | 0.54 | 1587.61 (15.88%) | 643.94 (6.44%) | AGTUSDT |
| November 2026 | 121.32 | -308.64 | 135, 2606.70 | 51, -1485.07 | 19.31 | -29.12 | 0.66 | 798.90 (7.99%) | 463.27 (4.63%) | AKEUSDT |
| December 1–18 2026 | 407.28 | -189.29 | 95, 2515.59 | 36, -896.07 | 26.48 | -24.89 | 1.06 | 861.65 (8.62%) | 545.22 (5.45%) | LYNUSDT |
| all tune days | 407.28 | -308.64 | 437, 9819.06 | 145, -4813.76 | 22.47 | -33.20 | 0.68 | 4128.76 (41.29%) | 2750.82 (27.51%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 539 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 233697 | 9.7 | 84.01 | 11 |
| November 2026 | 384 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 138550 | 8.1 | 58.42 | 1 (open) |
| December 1–18 2026 | 249 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.35 | 0.00 | 30.0 | 203518 | 8.0 | 130.08 | 4 |
| all tune days | 1172 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 576041 | 8.7 | 85.41 | 11 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 20.58 / 23.46 / 33.23; November 2026 7.67 / 8.76 / 11.22; December 1–18 2026 11.50 / 16.20 / 18.95; 

### `s1:7758` — stage-2 seed centre (, base r2:120:4:a0.3@2:10:1:1:2880:1;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=20;rg=2;dmax=0;ls=0.5;lk=2;ln=10, stage s1)

S = 11.68 · v2 mean score 18.65 · lowest block November 2026 (per-block m %/30 d: October 2026 25.26, November 2026 12.79, December 1–18 2026 22.97) · phases 2 · net per 1 000 $ mean open 793595 (guard 189319) · coins traded 57 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 2500 | 25.42% | 24.60% | 2542.32 | 542.18 | 5.42% | 78.4 | 10.95 | 3 | 167 | 30 | ×5 (AINUSDT) | 6 |
| November 2026 | 30 | 10000 | 3500 | 11.68% | 11.68% | 1168.26 | 276.88 | 2.77% | 75.4 | 9.53 | 4 | 122 | 27 | ×6 (AKEUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 3500 | 11.79% | 19.66% | 1179.50 | 142.77 | 1.43% | 65.0 | 9.32 | 3 | 80 | 26 | ×7 (POWERUSDT) | 8 |
| all tune days | 79 | 10000 | 3500 | 48.90% | 18.57% | 4890.08 | 542.18 | 5.42% | 74.5 | 9.84 | 4 | 369 | 57 | ×7 (POWERUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 222.31 | -264.70 | 131, 4029.72 | 36, -1487.39 | 30.76 | -41.32 | 0.74 | 1842.07 (18.42%) | 1013.30 (10.13%) | QUSDT |
| November 2026 | 121.79 | -158.15 | 92, 2321.34 | 30, -1153.08 | 25.23 | -38.44 | 0.66 | 937.89 (9.38%) | 613.31 (6.13%) | BULLAUSDT |
| December 1–18 2026 | 262.67 | -95.24 | 52, 1648.63 | 28, -469.13 | 31.70 | -16.75 | 1.89 | 661.98 (6.62%) | 411.96 (4.12%) | LYNUSDT |
| all tune days | 262.67 | -264.70 | 275, 7999.68 | 94, -3109.60 | 29.09 | -33.08 | 0.88 | 4174.93 (41.75%) | 2904.40 (29.04%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 286 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.25 | 0.00 | 25.0 | 410681 | 6.2 | 177.78 | 4 |
| November 2026 | 222 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.35 | 0.00 | 30.0 | 207737 | 5.6 | 105.25 | 2 |
| December 1–18 2026 | 139 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.35 | 0.00 | 35.0 | 177098 | 6.7 | 169.71 | 5 |
| all tune days | 647 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.35 | 0.00 | 35.0 | 803988 | 6.1 | 151.16 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 25.42 / 26.10 / 26.78; November 2026 11.68 / 12.79 / 13.90; December 1–18 2026 11.79 / 13.78 / 15.77; 

### `s1:8600` — stage-2 seed centre (, base r2:120:1.5:a0.25@2:0:1:1:360:1;np=1;kg=0.035;cl=4;nw=1800;sf=0.0002;taux=0;topn=20;rg=1.25;dmax=15;ls=0.5;lk=3;ln=9, stage s1)

S = 11.47 · v2 mean score 14.38 · lowest block December 1–18 2026 (per-block m %/30 d: October 2026 19.26, November 2026 17.32, December 1–18 2026 11.98) · phases 2 · net per 1 000 $ mean open 613549 (guard 189319) · coins traded 92 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 18.59% | 17.99% | 1859.23 | 215.83 | 2.16% | 79.5 | 12.82 | 3 | 298 | 45 | ×8 (AGTUSDT) | 3 |
| November 2026 | 30 | 10000 | 3000 | 13.68% | 13.68% | 1368.37 | 139.77 | 1.40% | 75.5 | 14.13 | 3 | 216 | 44 | ×6 (ICNTUSDT) | 6 |
| December 1–18 2026 | 18 | 10000 | 3500 | 6.88% | 11.47% | 687.93 | 190.70 | 1.91% | 72.3 | 5.88 | 3 | 148 | 40 | ×7 (AVAAIUSDT) | 6 |
| all tune days | 79 | 10000 | 4000 | 39.16% | 14.87% | 3915.53 | 215.83 | 2.16% | 76.6 | 10.64 | 3 | 662 | 92 | ×8 (AGTUSDT) | 6 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 109.72 | -215.83 | 237, 3493.94 | 61, -1634.71 | 14.74 | -26.80 | 0.55 | 1383.03 (13.83%) | 938.55 (9.39%) | QUSDT |
| November 2026 | 126.76 | -112.82 | 163, 2219.96 | 53, -851.59 | 13.62 | -16.07 | 0.85 | 1035.44 (10.35%) | 620.47 (6.20%) | AGTUSDT |
| December 1–18 2026 | 229.55 | -133.81 | 107, 1777.64 | 41, -1089.71 | 16.61 | -26.58 | 0.63 | 221.49 (2.21%) | 18.31 (0.18%) | LYNUSDT |
| all tune days | 229.55 | -215.83 | 507, 7491.55 | 155, -3576.02 | 14.78 | -23.07 | 0.64 | 3313.87 (33.14%) | 2256.72 (22.57%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 541 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 251717 | 7.4 | 68.73 | 1 |
| November 2026 | 349 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.30 | 0.00 | 30.0 | 249993 | 5.5 | 78.42 | 4 |
| December 1–18 2026 | 272 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.35 | 0.00 | 35.0 | 70291 | 9.8 | 50.58 | 2 |
| all tune days | 1162 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 543302 | 7.2 | 67.39 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 18.59 / 19.90 / 21.21; November 2026 13.68 / 17.32 / 20.96; December 1–18 2026 6.88 / 7.19 / 7.49; 

### `s1:2892` — stage-2 seed centre (, base r2:10:3:a0.2@0:0:1:1:720:1;np=1;kg=0.025;cl=2.5;nw=1200;sf=0.0004;taux=0;topn=60;rg=1.25;dmax=20;ls=1.25;lk=1;ln=11, stage s1)

S = 10.67 · v2 mean score 18.35 · lowest block November 2026 (per-block m %/30 d: October 2026 18.87, November 2026 11.41, December 1–18 2026 29.32) · phases 2 · net per 1 000 $ mean open 298728 (guard 189319) · coins traded 75 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 5000 | 14.31% | 13.85% | 1431.33 | 1178.44 | 11.78% | 79.7 | 3.55 | 3 | 231 | 42 | ×7 (AGTUSDT) | 8 |
| November 2026 | 30 | 10000 | 3500 | 12.16% | 12.16% | 1216.02 | 595.60 | 5.96% | 75.0 | 4.62 | 4 | 180 | 31 | ×6 (EVAAUSDT) | 11 |
| December 1–18 2026 | 18 | 10000 | 3500 | 17.42% | 29.03% | 1741.80 | 587.31 | 5.87% | 72.5 | 8.81 | 4 | 138 | 36 | ×7 (POWERUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 43.89% | 16.67% | 4389.15 | 1178.44 | 11.78% | 76.3 | 5.04 | 4 | 549 | 75 | ×7 (AGTUSDT) | 11 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 206.57 | -1130.39 | 184, 4304.75 | 47, -2873.42 | 23.40 | -61.14 | 0.38 | 815.23 (8.15%) | -113.93 (-1.14%) | QUSDT |
| November 2026 | 207.34 | -325.52 | 135, 3204.91 | 45, -1988.89 | 23.74 | -44.20 | 0.54 | 817.60 (8.18%) | 119.93 (1.20%) | AKEUSDT |
| December 1–18 2026 | 224.14 | -497.76 | 100, 3090.53 | 38, -1348.73 | 30.91 | -35.49 | 0.87 | 1259.42 (12.59%) | 683.81 (6.84%) | LYNUSDT |
| all tune days | 224.14 | -1130.39 | 419, 10600.19 | 130, -6211.04 | 25.30 | -47.78 | 0.53 | 3272.88 (32.73%) | 2009.20 (20.09%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 428 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 35.0 | 86779 | 16.5 | 66.88 | 7 |
| November 2026 | 339 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.35 | 0.05 | 30.0 | 82722 | 14.7 | 71.74 | 7 |
| December 1–18 2026 | 274 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.35 | 0.05 | 35.0 | 89423 | 19.5 | 127.14 | 4 |
| all tune days | 1041 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 35.0 | 266126 | 16.5 | 84.33 | 7 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 14.31 / 19.50 / 24.68; November 2026 10.67 / 11.41 / 12.16; December 1–18 2026 17.42 / 17.59 / 17.76; 

### `s2:5416` — top plateau #4 (block admitted 99.6 %, qualifies yes) (, base r2:105:4:a0.275@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage s2)

S = 8.10 · v2 mean score 14.01 · lowest block November 2026 (per-block m %/30 d: October 2026 18.17, November 2026 8.56, December 1–18 2026 15.55) · phases 4 · net per 1 000 $ mean open 841499 (guard 189319) · coins traded 34 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 2500 | 18.28% | 17.69% | 1827.75 | 333.61 | 3.34% | 78.7 | 9.98 | 2 | 127 | 16 | ×5 (AGTUSDT) | 8 |
| November 2026 | 30 | 10000 | 4000 | 8.90% | 8.90% | 889.97 | 156.54 | 1.57% | 72.8 | 12.05 | 2 | 81 | 14 | ×5 (AGTUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 2000 | 9.97% | 16.62% | 997.21 | 286.12 | 2.86% | 69.0 | 6.14 | 5 | 71 | 17 | ×4 (ICNTUSDT) | 11 |
| all tune days | 79 | 10000 | 4000 | 37.15% | 14.11% | 3714.93 | 333.61 | 3.34% | 74.6 | 8.07 | 5 | 279 | 35 | ×5 (AGTUSDT) | 11 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 145.95 | -259.19 | 100, 2887.99 | 27, -1060.24 | 28.88 | -39.27 | 0.74 | 1201.50 (12.02%) | 255.46 (2.55%) | QUSDT |
| November 2026 | 118.48 | -143.04 | 59, 1595.38 | 22, -705.41 | 27.04 | -32.06 | 0.84 | 676.36 (6.76%) | 362.78 (3.63%) | AINUSDT |
| December 1–18 2026 | 286.71 | -165.84 | 49, 1487.41 | 22, -490.19 | 30.36 | -22.28 | 1.36 | 335.95 (3.36%) | 88.78 (0.89%) | LYNUSDT |
| all tune days | 286.71 | -259.19 | 208, 5970.77 | 71, -2255.85 | 28.71 | -31.77 | 0.90 | 2928.05 (29.28%) | 1700.79 (17.01%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 219 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.25 | 0.00 | 25.0 | 375392 | 4.9 | 166.92 | 4 |
| November 2026 | 163 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 25.0 | 202666 | 4.4 | 109.20 | 1 (open) |
| December 1–18 2026 | 110 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.20 | 0.00 | 20.0 | 230634 | 4.3 | 181.31 | 9 |
| all tune days | 492 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 25.0 | 814081 | 4.6 | 151.01 | 9 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 17.17 / 18.78 / 23.95; November 2026 8.12 / 8.56 / 9.04; December 1–18 2026 7.67 / 9.33 / 12.47; 

### `s2:4042` — top plateau #5 (block admitted 99.3 %, qualifies yes) (, base r2:90:2.5:a0.275@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=2;dmax=0;ls=0.5;lk=2;ln=10, stage s2)

S = 3.25 · v2 mean score 15.03 · lowest block November 2026 (per-block m %/30 d: October 2026 22.19, November 2026 6.56, December 1–18 2026 24.33) · phases 4 · net per 1 000 $ mean open 542294 (guard 189319) · coins traded 41 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `500` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 18.53% | 17.94% | 1853.35 | 527.74 | 5.28% | 77.8 | 7.35 | 3 | 248 | 24 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 6.98% | 6.98% | 697.63 | 355.98 | 3.56% | 73.5 | 4.71 | 3 | 155 | 19 | ×6 (AGTUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 4500 | 16.05% | 26.75% | 1604.85 | 190.03 | 1.90% | 72.6 | 8.39 | 4 | 124 | 18 | ×6 (CLOUSDT) | 10 |
| all tune days | 79 | 10000 | 4500 | 41.56% | 15.78% | 4155.84 | 527.74 | 5.28% | 75.3 | 6.74 | 4 | 527 | 44 | ×8 (QUSDT) | 14 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 205.47 | -360.20 | 193, 4337.11 | 55, -2483.76 | 22.47 | -45.16 | 0.50 | 1209.45 (12.09%) | 599.59 (6.00%) | AINUSDT |
| November 2026 | 109.86 | -351.76 | 114, 2093.63 | 41, -1396.00 | 18.37 | -34.05 | 0.54 | 415.98 (4.16%) | 89.30 (0.89%) | AINUSDT |
| December 1–18 2026 | 405.97 | -166.87 | 90, 2477.14 | 34, -872.28 | 27.52 | -25.66 | 1.07 | 723.62 (7.24%) | 365.97 (3.66%) | LYNUSDT |
| all tune days | 405.97 | -360.20 | 397, 8907.88 | 130, -4752.04 | 22.44 | -36.55 | 0.61 | 3230.28 (32.30%) | 2031.92 (20.32%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 493 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 188784 | 9.8 | 75.19 | 2 |
| November 2026 | 304 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 30.0 | 96774 | 7.2 | 45.90 | 3 |
| December 1–18 2026 | 231 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.00 | 30.0 | 219101 | 7.3 | 138.95 | 4 |
| all tune days | 1028 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.00 | 40.0 | 503199 | 8.3 | 80.85 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 18.53 / 22.93 / 26.92; November 2026 2.72 / 6.56 / 9.34; December 1–18 2026 8.90 / 14.60 / 16.05; 

### `s1:14623` — top admitted s1 (, base r2:5:1:a0.2@0:4:1:1:1440:1;np=1;kg=0.14;cl=5;nw=3600;sf=0.0002;taux=0;topn=16;rg=1.25;dmax=10;ls=1;lk=1;ln=8, stage s1)

S = 32.37 · v2 mean score 40.12 · lowest block November 2026 (per-block m %/30 d: October 2026 41.38, November 2026 32.85, December 1–18 2026 52.34) · phases 2 · net per 1 000 $ mean open 304370 (guard 189319) · coins traded 112 · netted 0.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `500` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4500 | 39.79% | 38.51% | 3979.20 | 2253.71 | 22.54% | 73.6 | 6.63 | 8 | 5228 | 57 | ×4 (1000000BOBUSDT) | 10 |
| November 2026 | 30 | 10000 | 4000 | 33.33% | 33.33% | 3333.14 | 1473.05 | 14.73% | 72.9 | 6.28 | 6 | 4491 | 58 | ×4 (ACEUSDT) | 9 |
| December 1–18 2026 | 18 | 10000 | 5000 | 29.12% | 48.53% | 2911.71 | 1163.34 | 11.63% | 72.4 | 8.68 | 6 | 2759 | 61 | ×4 (AGTUSDT) | 7 |
| all tune days | 79 | 10000 | 5000 | 102.24% | 38.83% | 10224.06 | 2253.71 | 22.54% | 73.1 | 7.05 | 8 | 12478 | 113 | ×4 (1000000BOBUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 124.24 | -504.86 | 3848, 29811.95 | 1380, -25832.75 | 7.75 | -18.72 | 0.41 | 2583.36 (25.83%) | 1043.14 (10.43%) | QUSDT |
| November 2026 | 70.61 | -406.10 | 3276, 22369.67 | 1215, -19036.53 | 6.83 | -15.67 | 0.44 | 2031.73 (20.32%) | 490.87 (4.91%) | AGTUSDT |
| December 1–18 2026 | 254.30 | -305.98 | 1997, 15186.39 | 762, -12274.68 | 7.60 | -16.11 | 0.47 | 1918.87 (19.19%) | 797.03 (7.97%) | LYNUSDT |
| all tune days | 254.30 | -504.86 | 9121, 67368.01 | 3357, -57143.95 | 7.39 | -17.02 | 0.43 | 8132.51 (81.33%) | 5446.62 (54.47%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 10057 | 0.00 | 0.00 | 0.18 | 3.50 | none | 0.00 | 0.45 | 0.15 | 20.0 | 105945 | 37.6 | 7.91 | 5 |
| November 2026 | 8338 | 0.00 | 0.00 | 0.12 | 1.90 | none | 0.00 | 0.40 | 0.15 | 20.0 | 100668 | 33.1 | 8.00 | 5 |
| December 1–18 2026 | 5214 | 0.00 | 0.00 | 0.04 | 1.16 | none | 0.00 | 0.50 | 0.15 | 20.0 | 79329 | 36.7 | 11.17 | 4 |
| all tune days | 23609 | 0.00 | 0.00 | 0.13 | 2.31 | none | 0.00 | 0.50 | 0.15 | 20.0 | 286589 | 35.7 | 8.66 | 5 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 39.79 / 42.76 / 45.72; November 2026 32.37 / 32.85 / 33.33; December 1–18 2026 29.12 / 31.40 / 33.69; 

### `s1:14603` — top admitted s1 (, base r2:5:1:a0.2@0:4:1:1:1440:1;np=1;kg=0.14;cl=2.5;nw=600;sf=0.0001;taux=14.285714285714285;topn=16;rg=1.25;dmax=10;ls=1;lk=1;ln=8, stage s1)

S = 29.53 · v2 mean score 56.41 · lowest block November 2026 (per-block m %/30 d: October 2026 81.56, November 2026 30.94, December 1–18 2026 63.64) · phases 2 · net per 1 000 $ mean open 274887 (guard 189319) · coins traded 109 · netted 0.3 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 90.45% | 87.53% | 9044.93 | 501.49 | 5.01% | 75.8 | 14.53 | 5 | 3956 | 57 | ×4 (1000000BOBUSDT) | 3 |
| November 2026 | 30 | 10000 | 4500 | 29.53% | 29.53% | 2952.68 | 1188.80 | 11.89% | 75.2 | 4.74 | 5 | 3400 | 61 | ×4 (ACEUSDT) | 9 |
| December 1–18 2026 | 18 | 10000 | 5000 | 31.30% | 52.17% | 3130.33 | 736.31 | 7.36% | 73.4 | 11.44 | 7 | 2160 | 58 | ×4 (AGTUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 151.28% | 57.45% | 15127.94 | 1188.80 | 11.89% | 75.0 | 9.74 | 7 | 9516 | 109 | ×4 (1000000BOBUSDT) | 9 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 123.70 | -378.71 | 2997, 27810.61 | 959, -18765.68 | 9.28 | -19.57 | 0.47 | 6680.95 (66.81%) | 4008.31 (40.08%) | QUSDT |
| November 2026 | 70.01 | -454.53 | 2557, 20619.72 | 843, -17667.04 | 8.06 | -20.96 | 0.38 | 1463.92 (14.64%) | 599.06 (5.99%) | AGTUSDT |
| December 1–18 2026 | 221.85 | -316.19 | 1586, 13159.66 | 574, -10029.33 | 8.30 | -17.47 | 0.47 | 2336.39 (23.36%) | 1523.03 (15.23%) | ATUSDT |
| all tune days | 221.85 | -454.53 | 7140, 61589.99 | 2376, -46462.05 | 8.63 | -19.55 | 0.44 | 12715.86 (127.16%) | 8737.76 (87.38%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 7715 | 0.00 | 0.00 | 0.34 | 1.67 | none | 0.00 | 0.40 | 0.20 | 20.0 | 158747 | 57.0 | 23.45 | 2 |
| November 2026 | 6527 | 0.00 | 0.00 | 0.28 | 0.21 | none | 0.00 | 0.45 | 0.15 | 20.0 | 54439 | 54.2 | 9.05 | 1 (open) |
| December 1–18 2026 | 4052 | 0.00 | 0.00 | 0.15 | 1.14 | none | 0.00 | 0.50 | 0.15 | 20.0 | 56325 | 55.6 | 15.45 | 2 |
| all tune days | 18294 | 0.00 | 0.00 | 0.27 | 0.81 | none | 0.00 | 0.50 | 0.20 | 20.0 | 271999 | 55.6 | 16.54 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 78.11 / 84.28 / 90.45; November 2026 29.53 / 30.94 / 32.36; December 1–18 2026 31.30 / 38.19 / 45.07; 

### `s1:14617` — top admitted s1 (, base r2:5:1:a0.2@0:4:1:1:1440:1;np=1;kg=0.1;cl=2.5;nw=600;sf=0.0004;taux=20;topn=16;rg=1.25;dmax=10;ls=1;lk=1;ln=8, stage s1)

S = 27.73 · v2 mean score 55.81 · lowest block November 2026 (per-block m %/30 d: October 2026 73.96, November 2026 29.92, December 1–18 2026 70.03) · phases 2 · net per 1 000 $ mean open 240585 (guard 189319) · coins traded 109 · netted 0.3 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 78.05% | 75.53% | 7804.68 | 508.28 | 5.08% | 76.5 | 12.45 | 4 | 3310 | 56 | ×4 (1000000BOBUSDT) | 3 |
| November 2026 | 30 | 10000 | 4500 | 32.10% | 32.10% | 3210.19 | 923.82 | 9.24% | 74.9 | 5.80 | 5 | 2843 | 61 | ×5 (PORTALUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 7000 | 35.89% | 59.81% | 3588.61 | 568.79 | 5.69% | 74.4 | 16.46 | 6 | 1786 | 58 | ×4 (AGTUSDT) | 3 |
| all tune days | 79 | 10000 | 7000 | 146.03% | 55.46% | 14603.48 | 923.82 | 9.24% | 75.5 | 10.22 | 6 | 7939 | 109 | ×5 (PORTALUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 114.09 | -380.84 | 2532, 24710.99 | 778, -16906.31 | 9.76 | -21.73 | 0.45 | 5822.28 (58.22%) | 3209.69 (32.10%) | QUSDT |
| November 2026 | 71.79 | -390.95 | 2130, 18578.10 | 713, -15367.91 | 8.72 | -21.55 | 0.40 | 1718.66 (17.19%) | 789.17 (7.89%) | AGTUSDT |
| December 1–18 2026 | 222.93 | -308.76 | 1329, 11728.85 | 457, -8140.24 | 8.83 | -17.81 | 0.50 | 2989.71 (29.90%) | 2053.78 (20.54%) | POWERUSDT |
| all tune days | 222.93 | -390.95 | 5991, 55017.94 | 1948, -40414.46 | 9.18 | -20.75 | 0.44 | 12031.17 (120.31%) | 8482.86 (84.83%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 6542 | 0.00 | 0.00 | 0.24 | 2.38 | none | 0.00 | 0.40 | 0.20 | 20.0 | 123223 | 63.3 | 23.86 | 2 |
| November 2026 | 5537 | 0.00 | 0.00 | 0.40 | 2.37 | none | 0.00 | 0.45 | 0.20 | 25.0 | 53566 | 59.9 | 11.60 | 6 |
| December 1–18 2026 | 3347 | 0.00 | 0.00 | 0.30 | 0.38 | none | 0.00 | 0.70 | 0.15 | 20.0 | 61247 | 58.6 | 21.44 | 1 |
| all tune days | 15426 | 0.00 | 0.00 | 0.31 | 1.89 | none | 0.00 | 0.70 | 0.20 | 25.0 | 239550 | 61.0 | 18.93 | 6 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 74.80 / 76.42 / 78.05; November 2026 27.73 / 29.92 / 32.10; December 1–18 2026 35.89 / 42.02 / 48.15; 

### `s1:11337` — top admitted s1 (, base r2:5:2:a0.2@1:6:1:1:720:1;np=1;kg=0.1;cl=6;nw=3600;sf=0.0001;taux=0;topn=20;rg=1.5;dmax=30;ls=0.5;lk=3;ln=8, stage s1)

S = 26.87 · v2 mean score 35.27 · lowest block November 2026 (per-block m %/30 d: October 2026 34.80, November 2026 28.04, December 1–18 2026 45.56) · phases 2 · net per 1 000 $ mean open 632626 (guard 189319) · coins traded 101 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `500` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 6000 | 33.04% | 31.98% | 3304.24 | 900.25 | 9.00% | 75.9 | 7.84 | 7 | 1043 | 54 | ×6 (1000000BOBUSDT) | 9 |
| November 2026 | 30 | 10000 | 5500 | 29.21% | 29.21% | 2921.43 | 783.53 | 7.84% | 74.4 | 7.92 | 5 | 858 | 45 | ×6 (ACEUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 7000 | 26.77% | 44.61% | 2676.58 | 563.59 | 5.64% | 74.9 | 8.39 | 4 | 642 | 50 | ×6 (AGTUSDT) | 6 |
| all tune days | 79 | 10000 | 7000 | 89.02% | 33.81% | 8902.26 | 900.25 | 9.00% | 75.1 | 8.03 | 7 | 2543 | 100 | ×6 (1000000BOBUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 234.33 | -473.87 | 792, 11840.88 | 251, -8536.64 | 14.95 | -34.01 | 0.44 | 2290.65 (22.91%) | 929.65 (9.30%) | QUSDT |
| November 2026 | 102.52 | -655.68 | 638, 8854.40 | 220, -5932.97 | 13.88 | -26.97 | 0.51 | 2112.79 (21.13%) | 964.93 (9.65%) | EVAAUSDT |
| December 1–18 2026 | 251.87 | -283.22 | 481, 7648.32 | 161, -4971.74 | 15.90 | -30.88 | 0.51 | 1724.65 (17.25%) | 902.12 (9.02%) | LYNUSDT |
| all tune days | 251.87 | -655.68 | 1911, 28343.60 | 632, -19441.34 | 14.83 | -30.76 | 0.48 | 7551.43 (75.51%) | 5492.56 (54.93%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 2077 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.60 | 0.05 | 30.0 | 236705 | 14.0 | 31.82 | 4 |
| November 2026 | 1687 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.55 | 0.05 | 30.0 | 222771 | 13.1 | 34.63 | 9 |
| December 1–18 2026 | 1315 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.70 | 0.05 | 30.0 | 145219 | 18.4 | 40.71 | 2 |
| all tune days | 5079 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.70 | 0.05 | 30.0 | 607361 | 14.7 | 35.06 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.04 / 35.96 / 38.87; November 2026 26.87 / 28.04 / 29.21; December 1–18 2026 26.77 / 27.34 / 27.90; 

### `s1:14609` — top admitted s1 (, base r2:5:1:a0.2@0:4:1:1:1440:1;np=1;kg=0.07;cl=4;nw=1200;sf=0.0002;taux=7.142857142857142;topn=16;rg=1.25;dmax=10;ls=1;lk=1;ln=8, stage s1)

S = 26.24 · v2 mean score 36.84 · lowest block November 2026 (per-block m %/30 d: October 2026 34.47, November 2026 27.32, December 1–18 2026 50.03) · phases 2 · net per 1 000 $ mean open 449581 (guard 189319) · coins traded 113 · netted 0.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `500` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 33.60% | 32.52% | 3360.30 | 1085.72 | 10.86% | 73.3 | 8.83 | 6 | 3522 | 57 | ×4 (1000000BOBUSDT) | 7 |
| November 2026 | 30 | 10000 | 4000 | 28.40% | 28.40% | 2839.76 | 783.71 | 7.84% | 71.8 | 7.62 | 6 | 3059 | 60 | ×4 (ACEUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5500 | 29.75% | 49.59% | 2975.47 | 535.93 | 5.36% | 73.0 | 14.80 | 6 | 1732 | 61 | ×4 (AGTUSDT) | 4 |
| all tune days | 79 | 10000 | 5500 | 91.76% | 34.84% | 9175.54 | 1085.72 | 10.86% | 72.7 | 9.66 | 6 | 8313 | 113 | ×4 (1000000BOBUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 173.19 | -288.41 | 2583, 19074.47 | 939, -15714.17 | 7.38 | -16.74 | 0.44 | 2332.00 (23.32%) | 1042.36 (10.42%) | QUSDT |
| November 2026 | 66.70 | -230.83 | 2196, 14413.36 | 863, -11573.60 | 6.56 | -13.41 | 0.49 | 2130.34 (21.30%) | 1250.30 (12.50%) | AGTUSDT |
| December 1–18 2026 | 227.60 | -283.36 | 1264, 9301.22 | 468, -6325.75 | 7.36 | -13.52 | 0.54 | 2336.26 (23.36%) | 1375.91 (13.76%) | ATUSDT |
| all tune days | 227.60 | -288.41 | 6043, 42789.05 | 2270, -33613.52 | 7.08 | -14.81 | 0.48 | 8119.58 (81.20%) | 6776.90 (67.77%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 6845 | 0.00 | 0.00 | 0.06 | 0.85 | none | 0.00 | 0.40 | 0.10 | 20.0 | 148592 | 22.6 | 9.82 | 2 |
| November 2026 | 5618 | 0.00 | 0.00 | 0.04 | 0.40 | none | 0.00 | 0.40 | 0.10 | 20.0 | 144156 | 19.7 | 10.11 | 1 (open) |
| December 1–18 2026 | 3192 | 0.00 | 0.00 | 0.13 | 1.91 | none | 0.00 | 0.55 | 0.10 | 20.0 | 146953 | 20.2 | 18.64 | 2 |
| all tune days | 15655 | 0.00 | 0.00 | 0.06 | 1.06 | none | 0.00 | 0.55 | 0.10 | 20.0 | 437595 | 21.0 | 11.72 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.60 / 35.62 / 37.64; November 2026 26.24 / 27.32 / 28.40; December 1–18 2026 29.75 / 30.02 / 30.28; 

### `s2:20` — top admitted s2 (, base r2:60:2:a0.25@2:10:1:1:2880:1;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=30;rg=1.5;dmax=0;ls=0.5;lk=2;ln=10, stage s2)

S = 24.49 · v2 mean score 32.47 · lowest block November 2026 (per-block m %/30 d: October 2026 43.24, November 2026 30.80, December 1–18 2026 34.53) · phases 4 · net per 1 000 $ mean open 413354 (guard 189319) · coins traded 97 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 6500 | 40.88% | 39.56% | 4087.82 | 882.17 | 8.82% | 76.8 | 10.04 | 3 | 736 | 51 | ×8 (AINUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 28.51% | 28.51% | 2850.59 | 741.51 | 7.42% | 74.4 | 9.86 | 4 | 624 | 46 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5500 | 19.96% | 33.26% | 1995.83 | 788.89 | 7.89% | 72.1 | 7.82 | 3 | 402 | 49 | ×10 (POWERUSDT) | 10 |
| all tune days | 79 | 10000 | 6500 | 89.34% | 33.93% | 8934.24 | 882.17 | 8.82% | 74.9 | 9.38 | 4 | 1762 | 100 | ×10 (POWERUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 131.31 | -509.05 | 565, 10594.30 | 171, -6506.48 | 18.75 | -38.05 | 0.49 | 3372.07 (33.72%) | 2131.88 (21.32%) | AINUSDT |
| November 2026 | 134.36 | -354.48 | 464, 7362.69 | 160, -4512.10 | 15.87 | -28.20 | 0.56 | 2421.70 (24.22%) | 1683.97 (16.84%) | AGTUSDT |
| December 1–18 2026 | 355.79 | -432.27 | 290, 5183.73 | 112, -3187.90 | 17.87 | -28.46 | 0.63 | 1242.02 (12.42%) | 803.81 (8.04%) | LYNUSDT |
| all tune days | 355.79 | -509.05 | 1319, 23140.71 | 443, -14206.47 | 17.54 | -32.07 | 0.55 | 7596.24 (75.96%) | 5871.70 (58.72%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 1538 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.65 | 0.10 | 40.0 | 172737 | 23.7 | 53.16 | 2 |
| November 2026 | 1253 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 128680 | 22.2 | 45.50 | 1 (open) |
| December 1–18 2026 | 805 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.55 | 0.10 | 50.0 | 79246 | 25.2 | 49.59 | 6 |
| all tune days | 3596 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.65 | 0.10 | 50.0 | 381202 | 23.4 | 49.69 | 6 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 40.67 / 44.68 / 56.41; November 2026 23.02 / 30.80 / 35.66; December 1–18 2026 14.20 / 20.72 / 29.17; 

### `s2:10` — top admitted s2 (, base r2:60:2:a0.25@2:10:1:1:2880:1;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=20;rg=1.5;dmax=0;ls=0.5;lk=2;ln=10, stage s2)

S = 23.74 · v2 mean score 30.45 · lowest block November 2026 (per-block m %/30 d: October 2026 40.07, November 2026 28.56, December 1–18 2026 34.51) · phases 4 · net per 1 000 $ mean open 409152 (guard 189319) · coins traded 95 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4500 | 37.90% | 36.68% | 3790.44 | 882.17 | 8.82% | 76.8 | 9.86 | 3 | 717 | 50 | ×8 (AINUSDT) | 7 |
| November 2026 | 30 | 10000 | 4500 | 25.80% | 25.80% | 2579.77 | 741.51 | 7.42% | 74.0 | 8.82 | 4 | 599 | 43 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5500 | 19.89% | 33.16% | 1989.39 | 790.22 | 7.90% | 72.8 | 7.98 | 3 | 383 | 45 | ×10 (POWERUSDT) | 10 |
| all tune days | 79 | 10000 | 5500 | 83.60% | 31.75% | 8359.61 | 882.17 | 8.82% | 74.9 | 9.04 | 4 | 1699 | 96 | ×10 (POWERUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 125.80 | -509.05 | 551, 10184.15 | 166, -6393.71 | 18.48 | -38.52 | 0.48 | 3123.77 (31.24%) | 2026.75 (20.27%) | AGTUSDT |
| November 2026 | 134.36 | -354.48 | 443, 6899.34 | 156, -4319.57 | 15.57 | -27.69 | 0.56 | 2051.69 (20.52%) | 1352.69 (13.53%) | AGTUSDT |
| December 1–18 2026 | 355.79 | -432.27 | 279, 4985.44 | 104, -2996.04 | 17.87 | -28.81 | 0.62 | 1235.58 (12.36%) | 788.51 (7.89%) | LYNUSDT |
| all tune days | 355.79 | -509.05 | 1273, 22068.93 | 426, -13709.32 | 17.34 | -32.18 | 0.54 | 6993.97 (69.94%) | 5268.06 (52.68%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 1496 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 40.0 | 168842 | 22.4 | 50.67 | 2 |
| November 2026 | 1194 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 123039 | 21.0 | 43.21 | 1 (open) |
| December 1–18 2026 | 767 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.55 | 0.10 | 50.0 | 85406 | 23.3 | 51.87 | 6 |
| all tune days | 3457 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.55 | 0.10 | 50.0 | 378623 | 22.1 | 48.36 | 5 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 37.33 / 41.41 / 53.47; November 2026 21.75 / 28.56 / 31.40; December 1–18 2026 14.99 / 20.71 / 29.05; 

### `s2:15` — top admitted s2 (, base r2:60:2:a0.25@2:10:1:1:2880:1;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.5;dmax=0;ls=0.5;lk=2;ln=10, stage s2)

S = 23.55 · v2 mean score 31.86 · lowest block November 2026 (per-block m %/30 d: October 2026 41.78, November 2026 29.85, December 1–18 2026 34.49) · phases 4 · net per 1 000 $ mean open 412277 (guard 189319) · coins traded 97 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4500 | 39.26% | 37.99% | 3925.96 | 889.54 | 8.90% | 76.8 | 9.69 | 3 | 730 | 51 | ×8 (AINUSDT) | 7 |
| November 2026 | 30 | 10000 | 4500 | 27.54% | 27.54% | 2753.69 | 741.51 | 7.42% | 74.3 | 9.50 | 4 | 618 | 46 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5500 | 19.93% | 33.22% | 1993.31 | 788.89 | 7.89% | 72.7 | 8.01 | 3 | 392 | 48 | ×10 (POWERUSDT) | 10 |
| all tune days | 79 | 10000 | 5500 | 86.73% | 32.94% | 8672.96 | 889.54 | 8.90% | 75.0 | 9.19 | 4 | 1740 | 100 | ×10 (POWERUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 125.80 | -509.05 | 561, 10408.70 | 169, -6482.75 | 18.55 | -38.36 | 0.48 | 3231.52 (32.32%) | 1986.04 (19.86%) | AINUSDT |
| November 2026 | 134.36 | -354.48 | 459, 7213.55 | 159, -4459.86 | 15.72 | -28.05 | 0.56 | 2324.80 (23.25%) | 1587.07 (15.87%) | AGTUSDT |
| December 1–18 2026 | 355.79 | -432.27 | 285, 5047.18 | 107, -3053.86 | 17.71 | -28.54 | 0.62 | 1239.50 (12.40%) | 817.17 (8.17%) | LYNUSDT |
| all tune days | 355.79 | -509.05 | 1305, 22669.44 | 435, -13996.48 | 17.37 | -32.18 | 0.54 | 7383.03 (73.83%) | 5653.19 (56.53%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 1520 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 40.0 | 168898 | 23.2 | 51.66 | 2 |
| November 2026 | 1241 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 126021 | 21.9 | 44.38 | 1 (open) |
| December 1–18 2026 | 782 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.55 | 0.10 | 50.0 | 82068 | 24.3 | 50.98 | 6 |
| all tune days | 3543 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.55 | 0.10 | 50.0 | 377853 | 23.0 | 48.96 | 5 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 39.26 / 43.17 / 54.88; November 2026 21.75 / 29.85 / 34.35; December 1–18 2026 15.44 / 20.70 / 28.82; 

### `s2:45` — top admitted s2 (, base r2:60:2:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=30;rg=1.5;dmax=0;ls=0.5;lk=2;ln=10, stage s2)

S = 23.40 · v2 mean score 31.25 · lowest block November 2026 (per-block m %/30 d: October 2026 42.32, November 2026 29.84, December 1–18 2026 34.67) · phases 4 · net per 1 000 $ mean open 407926 (guard 189319) · coins traded 96 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 6500 | 40.86% | 39.54% | 4086.24 | 908.29 | 9.08% | 76.7 | 10.08 | 3 | 729 | 51 | ×8 (AINUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 26.88% | 26.88% | 2688.04 | 741.51 | 7.42% | 74.4 | 9.41 | 4 | 616 | 46 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5500 | 20.01% | 33.35% | 2000.77 | 776.15 | 7.76% | 71.9 | 8.41 | 3 | 395 | 49 | ×10 (POWERUSDT) | 9 |
| all tune days | 79 | 10000 | 6500 | 87.75% | 33.32% | 8775.05 | 908.29 | 9.08% | 74.8 | 9.44 | 4 | 1740 | 100 | ×10 (POWERUSDT) | 9 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 131.31 | -509.05 | 559, 10581.21 | 170, -6494.97 | 18.93 | -38.21 | 0.50 | 3340.09 (33.40%) | 2101.61 (21.02%) | AGTUSDT |
| November 2026 | 134.36 | -354.48 | 458, 7195.65 | 158, -4507.60 | 15.71 | -28.53 | 0.55 | 2268.57 (22.69%) | 1663.37 (16.63%) | UAIUSDT |
| December 1–18 2026 | 355.79 | -432.27 | 284, 5045.29 | 111, -3044.52 | 17.77 | -27.43 | 0.65 | 1300.57 (13.01%) | 863.04 (8.63%) | LYNUSDT |
| all tune days | 355.79 | -509.05 | 1301, 22822.15 | 439, -14047.10 | 17.54 | -32.00 | 0.55 | 7493.72 (74.94%) | 5820.03 (58.20%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 1524 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.65 | 0.10 | 40.0 | 173900 | 23.5 | 53.63 | 2 |
| November 2026 | 1238 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 123049 | 21.8 | 43.43 | 1 (open) |
| December 1–18 2026 | 785 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.55 | 0.10 | 50.0 | 81734 | 24.5 | 50.97 | 5 |
| all tune days | 3547 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.65 | 0.10 | 50.0 | 379975 | 23.1 | 49.48 | 5 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 40.56 / 43.73 / 55.74; November 2026 20.81 / 29.84 / 33.68; December 1–18 2026 13.99 / 20.80 / 28.99; 

### `s2:70` — top admitted s2 (, base r2:60:2:a0.3@2:10:1:1:2880:1;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=30;rg=1.5;dmax=0;ls=0.5;lk=2;ln=10, stage s2)

S = 23.31 · v2 mean score 32.23 · lowest block November 2026 (per-block m %/30 d: October 2026 44.60, November 2026 29.30, December 1–18 2026 34.44) · phases 4 · net per 1 000 $ mean open 423163 (guard 189319) · coins traded 96 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 6500 | 44.22% | 42.79% | 4421.68 | 791.76 | 7.92% | 76.9 | 10.89 | 3 | 709 | 51 | ×8 (AINUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 26.89% | 26.89% | 2688.70 | 686.39 | 6.86% | 74.4 | 9.55 | 4 | 609 | 46 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5500 | 19.89% | 33.15% | 1988.89 | 776.15 | 7.76% | 72.1 | 8.39 | 3 | 387 | 49 | ×10 (POWERUSDT) | 8 |
| all tune days | 79 | 10000 | 6500 | 90.99% | 34.55% | 9099.27 | 791.76 | 7.92% | 74.9 | 9.80 | 4 | 1705 | 100 | ×10 (POWERUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 131.31 | -509.05 | 545, 10414.77 | 164, -5993.09 | 19.11 | -36.54 | 0.52 | 3671.98 (36.72%) | 2514.72 (25.15%) | AGTUSDT |
| November 2026 | 134.36 | -354.48 | 453, 7143.27 | 156, -4454.58 | 15.77 | -28.55 | 0.55 | 2269.23 (22.69%) | 1678.78 (16.79%) | UAIUSDT |
| December 1–18 2026 | 355.79 | -432.27 | 279, 4982.60 | 108, -2993.71 | 17.86 | -27.72 | 0.64 | 1302.00 (13.02%) | 857.03 (8.57%) | LYNUSDT |
| all tune days | 355.79 | -509.05 | 1277, 22540.64 | 428, -13441.38 | 17.65 | -31.41 | 0.56 | 7814.40 (78.14%) | 6151.75 (61.52%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 1475 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.65 | 0.10 | 40.0 | 195243 | 22.6 | 59.95 | 3 |
| November 2026 | 1219 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 125932 | 21.4 | 44.11 | 1 (open) |
| December 1–18 2026 | 774 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.55 | 0.10 | 50.0 | 82305 | 24.2 | 51.39 | 4 |
| all tune days | 3468 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.65 | 0.10 | 50.0 | 404403 | 22.5 | 52.48 | 5 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 41.73 / 46.09 / 55.48; November 2026 20.43 / 29.30 / 32.40; December 1–18 2026 14.48 / 20.67 / 28.76; 


## 9. Robustness block (median phase)

- `ctrl:0` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (6.90 %); worst 3-month stretch 43.42 % of D0; best month October 2026 (2936.03 $) and the sum without it 1405.89 $ (total 4341.92 $); net without the best day 3714.91 $; перехай carried across the months: 2026-10 6, 2026-11 6, 2026-12 17.
- `ctrl:1` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (7.80 %); worst 3-month stretch 45.34 % of D0; best month October 2026 (2933.44 $) and the sum without it 1600.20 $ (total 4533.63 $); net without the best day 4105.45 $; перехай carried across the months: 2026-10 9, 2026-11 11, 2026-12 17.
- `ctrl:2` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (9.22 %); worst 3-month stretch 51.22 % of D0; best month October 2026 (2180.88 $) and the sum without it 2940.78 $ (total 5121.66 $); net without the best day 4776.35 $; перехай carried across the months: 2026-10 7, 2026-11 6, 2026-12 6.
- `s2:3916` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (11.18 %); worst 3-month stretch 50.83 % of D0; best month October 2026 (2355.98 $) and the sum without it 2727.21 $ (total 5083.19 $); net without the best day 4264.32 $; перехай carried across the months: 2026-10 13, 2026-11 4, 2026-12 10.
- `s2:3917` phase 500 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (7.23 %); worst 3-month stretch 43.68 % of D0; best month October 2026 (1865.09 $) and the sum without it 2502.55 $ (total 4367.64 $); net without the best day 3529.42 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 10.
- `s2:3941` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (11.22 %); worst 3-month stretch 50.05 % of D0; best month October 2026 (2264.16 $) and the sum without it 2741.14 $ (total 5005.30 $); net without the best day 4186.43 $; перехай carried across the months: 2026-10 13, 2026-11 4, 2026-12 10.
- `s1:7758` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (11.68 %); worst 3-month stretch 48.90 % of D0; best month October 2026 (2542.32 $) and the sum without it 2347.76 $ (total 4890.08 $); net without the best day 4318.92 $; перехай carried across the months: 2026-10 6, 2026-11 5, 2026-12 8.
- `s1:8600` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (6.88 %); worst 3-month stretch 39.16 % of D0; best month October 2026 (1859.23 $) and the sum without it 2056.30 $ (total 3915.53 $); net without the best day 3406.40 $; перехай carried across the months: 2026-10 3, 2026-11 6, 2026-12 6.
- `s1:2892` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (12.16 %); worst 3-month stretch 43.89 % of D0; best month December 1–18 2026 (1741.80 $) and the sum without it 2647.35 $ (total 4389.15 $); net without the best day 3639.19 $; перехай carried across the months: 2026-10 8, 2026-11 11, 2026-12 6.
- `s2:5416` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (8.90 %); worst 3-month stretch 37.15 % of D0; best month October 2026 (1827.75 $) and the sum without it 1887.18 $ (total 3714.93 $); net without the best day 3043.14 $; перехай carried across the months: 2026-10 8, 2026-11 5, 2026-12 11.
- `s2:4042` phase 500 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (6.98 %); worst 3-month stretch 41.56 % of D0; best month October 2026 (1853.35 $) and the sum without it 2302.49 $ (total 4155.84 $); net without the best day 3327.90 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 11.
- `s1:14623` phase 500 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (29.12 %); worst 3-month stretch 102.24 % of D0; best month October 2026 (3979.20 $) and the sum without it 6244.86 $ (total 10224.06 $); net without the best day 9190.71 $; перехай carried across the months: 2026-10 10, 2026-11 9, 2026-12 7.
- `s1:14603` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (29.53 %); worst 3-month stretch 151.28 % of D0; best month October 2026 (9044.93 $) and the sum without it 6083.01 $ (total 15127.94 $); net without the best day 13649.59 $; перехай carried across the months: 2026-10 3, 2026-11 9, 2026-12 4.
- `s1:14617` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (32.10 %); worst 3-month stretch 146.03 % of D0; best month October 2026 (7804.68 $) and the sum without it 6798.80 $ (total 14603.48 $); net without the best day 12886.39 $; перехай carried across the months: 2026-10 3, 2026-11 7, 2026-12 3.
- `s1:11337` phase 500 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (26.77 %); worst 3-month stretch 89.02 % of D0; best month October 2026 (3304.24 $) and the sum without it 5598.02 $ (total 8902.26 $); net without the best day 7864.47 $; перехай carried across the months: 2026-10 9, 2026-11 10, 2026-12 6.
- `s1:14609` phase 500 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (28.40 %); worst 3-month stretch 91.76 % of D0; best month October 2026 (3360.30 $) and the sum without it 5815.23 $ (total 9175.54 $); net without the best day 8377.91 $; перехай carried across the months: 2026-10 7, 2026-11 4, 2026-12 5.
- `s2:20` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (19.96 %); worst 3-month stretch 89.34 % of D0; best month October 2026 (4087.82 $) and the sum without it 4846.42 $ (total 8934.24 $); net without the best day 7990.85 $; перехай carried across the months: 2026-10 6, 2026-11 4, 2026-12 10.
- `s2:10` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (19.89 %); worst 3-month stretch 83.60 % of D0; best month October 2026 (3790.44 $) and the sum without it 4569.17 $ (total 8359.61 $); net without the best day 7416.22 $; перехай carried across the months: 2026-10 7, 2026-11 4, 2026-12 10.
- `s2:15` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (19.93 %); worst 3-month stretch 86.73 % of D0; best month October 2026 (3925.96 $) and the sum without it 4747.00 $ (total 8672.96 $); net without the best day 7729.56 $; перехай carried across the months: 2026-10 7, 2026-11 4, 2026-12 10.
- `s2:45` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (20.01 %); worst 3-month stretch 87.75 % of D0; best month October 2026 (4086.24 $) and the sum without it 4688.81 $ (total 8775.05 $); net without the best day 7893.25 $; перехай carried across the months: 2026-10 6, 2026-11 4, 2026-12 9.
- `s2:70` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (19.89 %); worst 3-month stretch 90.99 % of D0; best month October 2026 (4421.68 $) and the sum without it 4677.59 $ (total 9099.27 $); net without the best day 8217.47 $; перехай carried across the months: 2026-10 6, 2026-11 4, 2026-12 8.

## 10. Trial count and the label

Trial count of the registration: 67941 (stage 1 16 384 + 1b 492 + 2 46 875 + stage 3 4 190, SPEC § 2). Realised in `cells.tsv`: 44798 cells of the tune stages (s1, s1b, s2, ring, controls), 0 of stage 3; distinct fill sets (hash of the `fp_in` series) among the tune cells: 41397; distinct `canon` strings (the same trial counted once): 44789. Label: «best of ≤ 3 carried, selected from 44798 tune cells (distinct fill sets: 41397)».
