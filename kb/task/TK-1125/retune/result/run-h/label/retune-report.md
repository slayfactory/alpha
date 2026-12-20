# TK-1125 retune report — reducer output

**carried centre `s2:3916` (R2): S = 7.28 % of D0 per 30 days (worst tune block November 2026, phase band 7.72 … 11.18); the same-base live control: S = 3.15. Tune score of ONE cell chosen among 45039 — a direction, not a result.**

Inputs: cells `ctrl/cells.tsv, s1/cells.tsv, s1b/cells.tsv, s2/cells.tsv, s2r3/cells.tsv, ring/cells.tsv, /data/tk1125/retune-h/edge/cells.tsv` (45039 cells), book `ctrl/book.tsv, s1/book.tsv, s1b/book.tsv, s2/book.tsv, s2r3/book.tsv, ring/book.tsv, /data/tk1125/retune-h/edge/book.tsv` (442164 rows, 0 outside the spans), D0 = 10000 $ (no leverage), tune 2026-10-01..2026-12-18 (October 2026 / November 2026 / December 1–18 2026), check none yet; exposure guards (h), net $ per 1 000 $ of mean open notional pooled over the tune blocks: R3 guard 197350 = 0.9 × the median 219277 of the live control `ctrl:0`'s 4 parts (0 181110 / 250 218431 / 500 279176 / 750 220124); R2 guard 189319 = 0.9 × the median 210354 of the live control `ctrl:1`'s 4 parts (0 185411 / 250 234465 / 500 231184 / 750 189524).

**Note: 6 profile cell(s) (`prof:<centre>`) have no resolvable varied axis (the centre is not a cell of the same file, or the cell differs from it on ≠ 1 axes): left out of § 5**

**Note: READING NOT REGISTERED: bar (b) is 0 positions per 30 days (registered 100; 0 = never rejects); label only, `pos30_min` / `pos30_med` of `cells-scored.tsv` hold the number per cell**

## 1. Funnel (§ 6.1 admission, per cell; (a) – (e) in every phase of the cell, (h) on the median over its phases, (p) every part the book header lists is there)

| stage | cells | with book rows | admitted | fail (a) month ≥ 0 | fail (b) positions | fail (c) no top-3 coins | fail (d) end of tape | fail (e) peak ≤ D0 | fail (h) exposure | fail (p) a phase of the header missing | conditions n/a (cell × condition) | marked windows not joined (f) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| ctrl | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| edge | 241 | 241 | 141 | 0 | 0 | 0 | 60 | 0 | 100 | 0 | 0 | 0 |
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

### `edge:0` — cell of stage edge (, base r2:75:2.5:a0.275@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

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

### `edge:1` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 26.91 · v2 mean score 32.89 · lowest block November 2026 (per-block m %/30 d: October 2026 39.47, November 2026 30.39, December 1–18 2026 37.86) · phases 4 · net per 1 000 $ mean open 125080 (guard 189319) · coins traded 84 · netted 1.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 42.49% | 41.12% | 4249.13 | 969.25 | 9.69% | 79.1 | 11.11 | 3 | 354 | 46 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 5000 | 24.84% | 24.84% | 2484.14 | 1043.82 | 10.44% | 74.7 | 7.18 | 4 | 293 | 39 | ×8 (AKEUSDT) | 14 |
| December 1–18 2026 | 18 | 10000 | 5000 | 23.94% | 39.90% | 2394.04 | 493.98 | 4.94% | 78.1 | 12.29 | 2 | 187 | 39 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 91.27% | 34.66% | 9127.31 | 1043.82 | 10.44% | 77.3 | 9.93 | 4 | 834 | 85 | ×8 (QUSDT) | 14 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 253.05 | -616.45 | 280, 8724.94 | 74, -4475.81 | 31.16 | -60.48 | 0.52 | 3053.68 (30.54%) | 1408.70 (14.09%) | AINUSDT |
| November 2026 | 327.40 | -523.63 | 219, 7003.72 | 74, -4519.58 | 31.98 | -61.08 | 0.52 | 1750.96 (17.51%) | 743.48 (7.43%) | EVAAUSDT |
| December 1–18 2026 | 263.91 | -479.05 | 146, 4654.43 | 41, -2260.39 | 31.88 | -55.13 | 0.58 | 1537.25 (15.37%) | 920.64 (9.21%) | POWERUSDT |
| all tune days | 327.40 | -616.45 | 645, 20383.09 | 189, -11255.78 | 31.60 | -59.55 | 0.53 | 7818.16 (78.18%) | 5754.96 (57.55%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 730 | 2.33 | 4.38 | 1.37 | 0.53 | none | 0.00 | 0.40 | 0.20 | 40.0 | 51447 | 82.6 | 116.41 | 3 |
| November 2026 | 597 | 3.18 | 6.94 | 0.34 | 0.10 | none | 0.00 | 0.50 | 0.20 | 40.0 | 31831 | 78.0 | 83.22 | 8 |
| December 1–18 2026 | 374 | 4.28 | 13.74 | 1.07 | 1.45 | none | 0.00 | 0.50 | 0.15 | 35.0 | 33096 | 72.3 | 128.02 | 1 |
| all tune days | 1701 | 3.06 | 7.53 | 0.94 | 0.11 | none | 0.00 | 0.50 | 0.20 | 40.0 | 116231 | 78.5 | 107.32 | 8 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 37.83 / 40.79 / 48.84; November 2026 24.84 / 30.39 / 30.80; December 1–18 2026 17.79 / 22.72 / 30.00; 

### `edge:2` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 29.01 · v2 mean score 34.92 · lowest block November 2026 (per-block m %/30 d: October 2026 39.50, November 2026 30.97, December 1–18 2026 39.05) · phases 4 · net per 1 000 $ mean open 122090 (guard 189319) · coins traded 83 · netted 1.7 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 43.45% | 42.05% | 4344.93 | 1227.77 | 12.28% | 78.2 | 9.27 | 4 | 367 | 47 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 5000 | 29.19% | 29.19% | 2919.30 | 654.88 | 6.55% | 73.0 | 9.01 | 5 | 311 | 39 | ×8 (AKEUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 5000 | 23.12% | 38.53% | 2311.91 | 740.30 | 7.40% | 77.4 | 9.61 | 3 | 199 | 40 | ×7 (AVAAIUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 95.76% | 36.37% | 9576.15 | 1227.77 | 12.28% | 76.2 | 9.26 | 5 | 877 | 85 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 255.99 | -597.67 | 287, 8933.55 | 80, -4588.62 | 31.13 | -57.36 | 0.54 | 3064.91 (30.65%) | 954.70 (9.55%) | AINUSDT |
| November 2026 | 329.01 | -429.94 | 227, 7215.12 | 84, -4295.82 | 31.78 | -51.14 | 0.62 | 2384.94 (23.85%) | 1444.12 (14.44%) | AGTUSDT |
| December 1–18 2026 | 265.86 | -487.91 | 154, 4900.98 | 45, -2589.07 | 31.82 | -57.53 | 0.55 | 1405.20 (14.05%) | 685.28 (6.85%) | POWERUSDT |
| all tune days | 329.01 | -597.67 | 668, 21049.66 | 209, -11473.51 | 31.51 | -54.90 | 0.57 | 7898.82 (78.99%) | 5660.62 (56.61%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 755 | 2.91 | 6.08 | 2.12 | 6.88 | none | 0.00 | 0.40 | 0.20 | 40.0 | 49573 | 87.6 | 115.10 | 4 |
| November 2026 | 617 | 3.57 | 9.48 | 0.97 | 1.66 | none | 0.00 | 0.50 | 0.20 | 40.0 | 35454 | 82.3 | 94.63 | 2 |
| December 1–18 2026 | 391 | 4.60 | 14.40 | 1.02 | 1.48 | none | 0.00 | 0.50 | 0.20 | 35.0 | 28982 | 79.8 | 118.26 | 4 |
| all tune days | 1763 | 3.52 | 9.13 | 1.47 | 3.98 | none | 0.00 | 0.50 | 0.20 | 40.0 | 114224 | 83.8 | 108.63 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 36.44 / 40.82 / 48.60; November 2026 29.19 / 30.97 / 33.10; December 1–18 2026 22.69 / 23.43 / 33.12; 

### `edge:3` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 27.72 · v2 mean score 37.01 · lowest block November 2026 (per-block m %/30 d: October 2026 40.74, November 2026 30.91, December 1–18 2026 42.03) · phases 4 · net per 1 000 $ mean open 117144 (guard 189319) · coins traded 83 · netted 2.5 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 47.33% | 45.81% | 4733.42 | 1018.78 | 10.19% | 78.2 | 10.94 | 3 | 376 | 47 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 5000 | 28.58% | 28.58% | 2857.66 | 857.50 | 8.58% | 71.7 | 8.66 | 4 | 318 | 39 | ×8 (AKEUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 5000 | 24.50% | 40.84% | 2450.30 | 673.35 | 6.73% | 77.8 | 10.40 | 3 | 203 | 40 | ×7 (AVAAIUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 100.41% | 38.13% | 10041.38 | 1018.78 | 10.19% | 75.8 | 10.08 | 4 | 897 | 85 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 259.86 | -536.58 | 294, 9115.04 | 82, -4381.62 | 31.00 | -53.43 | 0.58 | 3451.41 (34.51%) | 1206.90 (12.07%) | AINUSDT |
| November 2026 | 329.66 | -426.22 | 228, 7416.72 | 90, -4559.06 | 32.53 | -50.66 | 0.64 | 2312.31 (23.12%) | 1408.32 (14.08%) | EVAAUSDT |
| December 1–18 2026 | 267.25 | -443.19 | 158, 4953.86 | 45, -2503.56 | 31.35 | -55.63 | 0.56 | 1589.02 (15.89%) | 796.33 (7.96%) | POWERUSDT |
| all tune days | 329.66 | -536.58 | 680, 21485.62 | 217, -11444.24 | 31.60 | -52.74 | 0.60 | 8437.41 (84.37%) | 6079.58 (60.80%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 763 | 3.54 | 10.86 | 3.67 | 6.25 | none | 0.00 | 0.40 | 0.20 | 40.0 | 52383 | 90.4 | 124.07 | 4 |
| November 2026 | 621 | 4.67 | 15.35 | 2.25 | 0.64 | none | 0.00 | 0.50 | 0.20 | 40.0 | 33515 | 85.3 | 92.03 | 4 |
| December 1–18 2026 | 390 | 4.62 | 13.59 | 1.03 | 1.32 | none | 0.00 | 0.50 | 0.20 | 35.0 | 29977 | 81.7 | 125.66 | 4 |
| all tune days | 1774 | 4.17 | 12.80 | 2.59 | 3.45 | none | 0.00 | 0.50 | 0.20 | 40.0 | 116136 | 86.5 | 113.21 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 35.98 / 42.09 / 51.20; November 2026 27.04 / 30.91 / 33.44; December 1–18 2026 24.50 / 25.22 / 32.90; 

### `edge:4` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 24.08 · v2 mean score 29.51 · lowest block November 2026 (per-block m %/30 d: October 2026 34.26, November 2026 30.44, December 1–18 2026 31.43) · phases 4 · net per 1 000 $ mean open 196056 (guard 189319) · coins traded 84 · netted 0.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 44.34% | 42.91% | 4433.87 | 1243.18 | 12.43% | 77.2 | 11.04 | 4 | 359 | 46 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 28.88% | 28.88% | 2887.82 | 557.93 | 5.58% | 78.9 | 11.16 | 4 | 298 | 39 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 13.57% | 22.62% | 1357.05 | 557.72 | 5.58% | 76.9 | 7.22 | 4 | 182 | 41 | ×10 (POWERUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 86.79% | 32.96% | 8678.74 | 1243.18 | 12.43% | 77.7 | 10.11 | 4 | 839 | 84 | ×10 (POWERUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 147.21 | -858.61 | 277, 8097.42 | 82, -3663.55 | 29.23 | -44.68 | 0.65 | 3229.64 (32.30%) | 1191.08 (11.91%) | AGTUSDT |
| November 2026 | 238.08 | -293.48 | 235, 6003.02 | 63, -3115.20 | 25.54 | -49.45 | 0.52 | 2030.06 (20.30%) | 1088.75 (10.89%) | PORTALUSDT |
| December 1–18 2026 | 304.41 | -443.16 | 140, 3535.88 | 42, -2178.83 | 25.26 | -51.88 | 0.49 | 819.00 (8.19%) | 188.31 (1.88%) | POWERUSDT |
| all tune days | 304.41 | -858.61 | 652, 17636.32 | 187, -8957.59 | 27.05 | -47.90 | 0.56 | 6861.15 (68.61%) | 4717.53 (47.18%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 712 | 0.28 | 3.79 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.15 | 40.0 | 100416 | 44.2 | 124.55 | 3 |
| November 2026 | 572 | 0.35 | 2.23 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 68221 | 42.3 | 100.97 | 3 |
| December 1–18 2026 | 360 | 1.67 | 21.19 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 50.0 | 28830 | 47.1 | 75.39 | 3 |
| all tune days | 1644 | 0.61 | 5.99 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 50.0 | 196678 | 44.1 | 105.58 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 30.41 / 35.40 / 44.34; November 2026 26.58 / 30.44 / 35.04; December 1–18 2026 13.57 / 18.86 / 29.36; 

### `edge:5` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 26.13 · v2 mean score 32.76 · lowest block November 2026 (per-block m %/30 d: October 2026 40.00, November 2026 32.66, December 1–18 2026 33.10) · phases 4 · net per 1 000 $ mean open 188843 (guard 189319) · coins traded 83 · netted 0.6 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 42.32% | 40.96% | 4232.42 | 1431.80 | 14.32% | 77.4 | 8.76 | 5 | 371 | 47 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 31.10% | 31.10% | 3110.33 | 648.26 | 6.48% | 75.8 | 11.90 | 4 | 306 | 39 | ×8 (AKEUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 5000 | 20.57% | 34.28% | 2057.04 | 516.04 | 5.16% | 78.4 | 9.36 | 2 | 199 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 94.00% | 35.70% | 9399.79 | 1431.80 | 14.32% | 77.1 | 9.57 | 5 | 876 | 85 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 261.51 | -905.30 | 287, 8509.39 | 84, -4276.97 | 29.65 | -50.92 | 0.58 | 2780.29 (27.80%) | 898.16 (8.98%) | QUSDT |
| November 2026 | 284.89 | -377.89 | 232, 6871.10 | 74, -3760.77 | 29.62 | -50.82 | 0.58 | 2122.97 (21.23%) | 1072.93 (10.73%) | AGTUSDT |
| December 1–18 2026 | 245.55 | -490.42 | 156, 4302.96 | 43, -2245.92 | 27.58 | -52.23 | 0.53 | 1311.49 (13.11%) | 598.67 (5.99%) | POWERUSDT |
| all tune days | 284.89 | -905.30 | 675, 19683.45 | 201, -10283.66 | 29.16 | -51.16 | 0.57 | 7864.32 (78.64%) | 5189.84 (51.90%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 761 | 0.00 | 0.00 | 1.05 | 0.73 | none | 0.00 | 0.40 | 0.15 | 40.0 | 81693 | 51.8 | 111.23 | 3 |
| November 2026 | 617 | 0.49 | 2.31 | 0.32 | 2.86 | none | 0.00 | 0.40 | 0.15 | 40.0 | 62725 | 49.6 | 100.82 | 4 |
| December 1–18 2026 | 394 | 2.28 | 15.79 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 35.0 | 41403 | 49.7 | 104.42 | 3 |
| all tune days | 1772 | 0.68 | 4.22 | 0.56 | 1.27 | none | 0.00 | 0.50 | 0.15 | 40.0 | 186206 | 50.5 | 106.09 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 29.30 / 41.34 / 42.46; November 2026 30.66 / 32.66 / 37.04; December 1–18 2026 14.83 / 19.86 / 31.02; 

### `edge:6` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 25.56 · v2 mean score 34.00 · lowest block November 2026 (per-block m %/30 d: October 2026 42.56, November 2026 29.49, December 1–18 2026 35.55) · phases 4 · net per 1 000 $ mean open 184438 (guard 189319) · coins traded 83 · netted 1.4 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `500` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.93% | 31.87% | 3293.39 | 1104.32 | 11.04% | 75.5 | 7.90 | 4 | 392 | 46 | ×8 (1000000BOBUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 29.94% | 29.94% | 2993.73 | 520.92 | 5.21% | 76.7 | 11.30 | 4 | 296 | 41 | ×7 (EVAAUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 31.99% | 53.32% | 3199.12 | 287.00 | 2.87% | 76.1 | 14.16 | 3 | 226 | 41 | ×7 (AVAAIUSDT) | 2 |
| all tune days | 79 | 10000 | 5000 | 94.86% | 36.02% | 9486.24 | 1104.32 | 11.04% | 76.0 | 10.31 | 4 | 914 | 88 | ×8 (1000000BOBUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 276.61 | -753.58 | 296, 8538.30 | 96, -5244.91 | 28.85 | -54.63 | 0.53 | 2011.58 (20.12%) | 494.63 (4.95%) | QUSDT |
| November 2026 | 255.81 | -318.03 | 227, 6492.40 | 69, -3498.66 | 28.60 | -50.71 | 0.56 | 2451.05 (24.51%) | 1509.73 (15.10%) | PORTALUSDT |
| December 1–18 2026 | 276.49 | -263.95 | 172, 4954.93 | 54, -1755.81 | 28.81 | -32.52 | 0.89 | 2214.39 (22.14%) | 1316.38 (13.16%) | LYNUSDT |
| all tune days | 276.61 | -753.58 | 695, 19985.63 | 219, -10499.39 | 28.76 | -47.94 | 0.60 | 8179.25 (81.79%) | 6211.49 (62.11%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 803 | 0.37 | 9.47 | 1.99 | 0.72 | none | 0.00 | 0.40 | 0.15 | 40.0 | 57957 | 56.8 | 82.03 | 2 |
| November 2026 | 614 | 0.49 | 2.88 | 1.95 | 4.93 | none | 0.00 | 0.45 | 0.15 | 35.0 | 63549 | 47.1 | 97.52 | 4 |
| December 1–18 2026 | 419 | 1.91 | 6.09 | 0.48 | 0.50 | none | 0.00 | 0.50 | 0.15 | 35.0 | 61440 | 52.1 | 152.70 | 1 |
| all tune days | 1836 | 0.76 | 6.25 | 1.63 | 1.14 | none | 0.00 | 0.50 | 0.15 | 40.0 | 182247 | 52.1 | 103.34 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.93 / 43.98 / 46.12; November 2026 26.75 / 29.49 / 35.79; December 1–18 2026 16.01 / 21.33 / 31.99; 

### `edge:7` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.35 · v2 mean score 25.51 · lowest block November 2026 (per-block m %/30 d: October 2026 36.98, November 2026 23.03, December 1–18 2026 31.97) · phases 4 · net per 1 000 $ mean open 303133 (guard 189319) · coins traded 84 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 37.93% | 36.71% | 3793.10 | 887.49 | 8.87% | 78.6 | 11.72 | 4 | 350 | 45 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 24.01% | 24.01% | 2400.66 | 310.64 | 3.11% | 77.0 | 15.88 | 3 | 296 | 38 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.47% | 27.45% | 1647.04 | 338.73 | 3.39% | 70.0 | 9.56 | 3 | 203 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 78.41% | 29.78% | 7840.80 | 887.49 | 8.87% | 76.0 | 11.67 | 4 | 849 | 86 | ×9 (EVAAUSDT) | 4 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.09 | -822.04 | 275, 7158.20 | 75, -3365.09 | 26.03 | -44.87 | 0.58 | 2840.58 (28.41%) | 1627.74 (16.28%) | AINUSDT |
| November 2026 | 172.44 | -280.71 | 228, 4936.82 | 68, -2536.16 | 21.65 | -37.30 | 0.58 | 1934.00 (19.34%) | 1098.07 (10.98%) | PORTALUSDT |
| December 1–18 2026 | 258.73 | -245.51 | 142, 3370.63 | 61, -1723.59 | 23.74 | -28.26 | 0.84 | 1061.13 (10.61%) | 300.90 (3.01%) | POWERUSDT |
| all tune days | 258.73 | -822.04 | 645, 15465.64 | 204, -7624.85 | 23.98 | -37.38 | 0.64 | 6659.74 (66.60%) | 4707.15 (47.07%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 722 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 142668 | 26.6 | 105.07 | 3 |
| November 2026 | 599 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 92979 | 25.8 | 80.16 | 1 |
| December 1–18 2026 | 381 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 60351 | 27.3 | 86.46 | 2 |
| all tune days | 1702 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 296373 | 26.5 | 92.14 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 37.93 / 38.21 / 40.48; November 2026 20.99 / 23.03 / 28.35; December 1–18 2026 13.63 / 19.18 / 28.99; 

### `edge:8` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 21.71 · v2 mean score 28.89 · lowest block November 2026 (per-block m %/30 d: October 2026 36.96, November 2026 26.56, December 1–18 2026 31.64) · phases 4 · net per 1 000 $ mean open 306908 (guard 189319) · coins traded 83 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 37.74% | 36.52% | 3773.78 | 841.29 | 8.41% | 78.0 | 10.34 | 4 | 368 | 46 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 27.60% | 27.60% | 2759.81 | 295.87 | 2.96% | 77.8 | 17.76 | 3 | 297 | 38 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.49% | 27.49% | 1649.14 | 513.09 | 5.13% | 71.3 | 7.83 | 3 | 209 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 81.83% | 31.07% | 8182.74 | 841.29 | 8.41% | 76.3 | 10.70 | 4 | 874 | 87 | ×9 (EVAAUSDT) | 5 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 163.80 | -728.98 | 287, 7478.28 | 81, -3704.50 | 26.06 | -45.73 | 0.57 | 2499.81 (25.00%) | 1182.61 (11.83%) | AINUSDT |
| November 2026 | 172.85 | -267.13 | 231, 5191.71 | 66, -2431.90 | 22.47 | -36.85 | 0.61 | 2217.32 (22.17%) | 1237.17 (12.37%) | AGTUSDT |
| December 1–18 2026 | 259.55 | -244.36 | 149, 3606.37 | 60, -1957.23 | 24.20 | -32.62 | 0.74 | 1021.42 (10.21%) | 223.25 (2.23%) | LYNUSDT |
| all tune days | 259.55 | -728.98 | 667, 16276.36 | 207, -8093.63 | 24.40 | -39.10 | 0.62 | 6879.00 (68.79%) | 4581.79 (45.82%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 754 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 132234 | 28.5 | 100.10 | 3 |
| November 2026 | 607 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 104429 | 26.4 | 90.93 | 1 |
| December 1–18 2026 | 395 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 56769 | 29.1 | 83.50 | 2 |
| all tune days | 1756 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 293777 | 27.9 | 93.20 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.94 / 38.19 / 46.65; November 2026 23.29 / 26.56 / 31.97; December 1–18 2026 13.38 / 18.98 / 26.33; 

### `edge:9` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 23.80 · v2 mean score 30.98 · lowest block November 2026 (per-block m %/30 d: October 2026 39.50, November 2026 30.50, December 1–18 2026 31.86) · phases 4 · net per 1 000 $ mean open 318171 (guard 189319) · coins traded 83 · netted 0.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 38.90% | 37.65% | 3890.15 | 772.24 | 7.72% | 77.9 | 11.19 | 5 | 366 | 46 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 32.29% | 32.29% | 3229.02 | 298.06 | 2.98% | 79.2 | 18.39 | 4 | 308 | 39 | ×8 (AKEUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.22% | 28.69% | 1721.66 | 441.26 | 4.41% | 73.5 | 8.58 | 3 | 204 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 88.41% | 33.57% | 8840.83 | 772.24 | 7.72% | 77.3 | 11.89 | 5 | 878 | 86 | ×8 (QUSDT) | 5 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 164.88 | -689.42 | 285, 7520.57 | 81, -3630.41 | 26.39 | -44.82 | 0.59 | 2590.45 (25.90%) | 1191.28 (11.91%) | AINUSDT |
| November 2026 | 163.60 | -284.31 | 244, 5548.29 | 64, -2319.27 | 22.74 | -36.24 | 0.63 | 2695.98 (26.96%) | 1677.51 (16.78%) | AGTUSDT |
| December 1–18 2026 | 260.37 | -240.62 | 150, 3665.21 | 54, -1943.55 | 24.43 | -35.99 | 0.68 | 1077.12 (10.77%) | 312.67 (3.13%) | POWERUSDT |
| all tune days | 260.37 | -689.42 | 679, 16734.07 | 199, -7893.24 | 24.65 | -39.66 | 0.62 | 7514.03 (75.14%) | 5167.16 (51.67%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 755 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 133632 | 29.1 | 103.05 | 3 |
| November 2026 | 630 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 119482 | 27.0 | 102.51 | 1 |
| December 1–18 2026 | 387 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 57835 | 29.8 | 88.97 | 2 |
| all tune days | 1772 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 310547 | 28.5 | 99.78 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 36.54 / 40.82 / 49.04; November 2026 25.03 / 30.50 / 32.45; December 1–18 2026 13.59 / 19.12 / 27.09; 

### `edge:10` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 22.45 · v2 mean score 30.26 · lowest block November 2026 (per-block m %/30 d: October 2026 41.17, November 2026 31.27, December 1–18 2026 32.52) · phases 4 · net per 1 000 $ mean open 311973 (guard 189319) · coins traded 84 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 43.06% | 41.67% | 4305.72 | 635.42 | 6.35% | 77.0 | 14.80 | 3 | 348 | 45 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 32.04% | 32.04% | 3204.29 | 295.93 | 2.96% | 79.0 | 18.67 | 3 | 295 | 38 | ×9 (EVAAUSDT) | 2 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.31% | 28.85% | 1730.98 | 408.67 | 4.09% | 74.3 | 9.87 | 3 | 202 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 92.41% | 35.09% | 9240.99 | 635.42 | 6.35% | 77.0 | 14.22 | 3 | 845 | 86 | ×9 (EVAAUSDT) | 4 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 170.30 | -598.93 | 268, 7347.02 | 80, -3041.29 | 27.41 | -38.02 | 0.72 | 3284.00 (32.84%) | 1727.85 (17.28%) | AINUSDT |
| November 2026 | 177.33 | -277.51 | 233, 5331.42 | 62, -2127.14 | 22.88 | -34.31 | 0.67 | 2663.03 (26.63%) | 1661.91 (16.62%) | AGTUSDT |
| December 1–18 2026 | 251.63 | -235.31 | 150, 3486.89 | 52, -1755.91 | 23.25 | -33.77 | 0.69 | 1104.71 (11.05%) | 378.27 (3.78%) | POWERUSDT |
| all tune days | 251.63 | -598.93 | 651, 16165.33 | 194, -6924.34 | 24.83 | -35.69 | 0.70 | 7899.61 (79.00%) | 5880.13 (58.80%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 720 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 144049 | 29.9 | 119.60 | 2 |
| November 2026 | 597 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 112471 | 28.5 | 107.35 | 1 |
| December 1–18 2026 | 380 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 56918 | 30.4 | 91.10 | 2 |
| all tune days | 1697 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 313493 | 29.5 | 108.91 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 41.08 / 42.55 / 43.53; November 2026 27.67 / 31.27 / 35.06; December 1–18 2026 12.38 / 19.51 / 26.38; 

### `edge:11` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 20.57 · v2 mean score 28.21 · lowest block November 2026 (per-block m %/30 d: October 2026 35.48, November 2026 24.64, December 1–18 2026 33.90) · phases 4 · net per 1 000 $ mean open 330013 (guard 189319) · coins traded 83 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 37.05% | 35.86% | 3705.04 | 875.71 | 8.76% | 77.6 | 9.97 | 4 | 370 | 46 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 24.52% | 24.52% | 2452.07 | 320.71 | 3.21% | 77.2 | 15.19 | 3 | 298 | 38 | ×9 (EVAAUSDT) | 2 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.84% | 29.74% | 1784.20 | 366.94 | 3.67% | 73.2 | 9.53 | 3 | 209 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 79.41% | 30.16% | 7941.30 | 875.71 | 8.76% | 76.4 | 10.57 | 4 | 877 | 87 | ×9 (EVAAUSDT) | 5 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.17 | -735.87 | 287, 7378.09 | 83, -3673.05 | 25.71 | -44.25 | 0.58 | 2517.04 (25.17%) | 1167.47 (11.67%) | AINUSDT |
| November 2026 | 166.66 | -276.32 | 230, 4987.02 | 68, -2534.96 | 21.68 | -37.28 | 0.58 | 1967.96 (19.68%) | 1180.59 (11.81%) | PORTALUSDT |
| December 1–18 2026 | 247.80 | -251.37 | 153, 3567.25 | 56, -1783.04 | 23.32 | -31.84 | 0.73 | 1091.50 (10.91%) | 297.97 (2.98%) | POWERUSDT |
| all tune days | 247.80 | -735.87 | 670, 15932.36 | 207, -7991.06 | 23.78 | -38.60 | 0.62 | 6785.50 (67.86%) | 4652.78 (46.53%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 756 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 141854 | 26.1 | 98.02 | 3 |
| November 2026 | 609 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 98073 | 25.0 | 80.53 | 1 |
| December 1–18 2026 | 395 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 67063 | 26.6 | 90.34 | 4 |
| all tune days | 1760 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 307736 | 25.8 | 90.24 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.50 / 36.66 / 46.89; November 2026 22.78 / 24.64 / 30.91; December 1–18 2026 13.71 / 20.34 / 27.87; 

### `edge:12` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.19 · v2 mean score 26.11 · lowest block November 2026 (per-block m %/30 d: October 2026 35.56, November 2026 24.98, December 1–18 2026 30.54) · phases 4 · net per 1 000 $ mean open 361645 (guard 189319) · coins traded 83 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 34.29% | 33.19% | 3429.25 | 990.44 | 9.90% | 76.5 | 9.27 | 5 | 371 | 46 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 4000 | 24.93% | 24.93% | 2492.69 | 347.68 | 3.48% | 76.4 | 14.49 | 5 | 309 | 39 | ×8 (AKEUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.82% | 28.03% | 1681.90 | 402.26 | 4.02% | 70.7 | 9.09 | 3 | 205 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 76.04% | 28.88% | 7603.84 | 990.44 | 9.90% | 75.1 | 10.12 | 5 | 885 | 86 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 132.01 | -885.84 | 284, 7290.08 | 87, -3860.83 | 25.67 | -44.38 | 0.58 | 2354.64 (23.55%) | 912.98 (9.13%) | AINUSDT |
| November 2026 | 149.37 | -293.10 | 236, 4982.29 | 73, -2489.60 | 21.11 | -34.10 | 0.62 | 2041.48 (20.41%) | 1280.64 (12.81%) | PORTALUSDT |
| December 1–18 2026 | 245.34 | -251.71 | 145, 3423.31 | 60, -1741.41 | 23.61 | -29.02 | 0.81 | 1053.50 (10.54%) | 314.34 (3.14%) | POWERUSDT |
| all tune days | 245.34 | -885.84 | 665, 15695.68 | 220, -8091.85 | 23.60 | -36.78 | 0.64 | 6409.94 (64.10%) | 4500.68 (45.01%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 762 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 153045 | 22.4 | 90.01 | 4 |
| November 2026 | 632 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 113061 | 22.0 | 78.88 | 1 |
| December 1–18 2026 | 388 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 71450 | 23.5 | 86.70 | 3 |
| all tune days | 1782 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 337522 | 22.5 | 85.34 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.86 / 36.74 / 44.70; November 2026 18.63 / 24.98 / 30.21; December 1–18 2026 11.52 / 18.33 / 26.18; 

### `edge:13` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 22.47 · v2 mean score 28.72 · lowest block November 2026 (per-block m %/30 d: October 2026 39.82, November 2026 26.82, December 1–18 2026 36.18) · phases 4 · net per 1 000 $ mean open 126492 (guard 189319) · coins traded 82 · netted 0.8 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 40.48% | 39.18% | 4048.48 | 829.77 | 8.30% | 78.9 | 11.22 | 3 | 331 | 45 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 5000 | 24.04% | 24.04% | 2403.75 | 889.50 | 8.90% | 76.6 | 7.39 | 4 | 274 | 39 | ×8 (AKEUSDT) | 14 |
| December 1–18 2026 | 18 | 10000 | 5000 | 23.39% | 38.98% | 2338.72 | 479.05 | 4.79% | 79.5 | 12.25 | 2 | 176 | 39 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 87.91% | 33.38% | 8790.94 | 889.50 | 8.90% | 78.2 | 10.08 | 4 | 781 | 84 | ×8 (QUSDT) | 14 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 253.05 | -616.45 | 261, 8229.47 | 70, -4180.99 | 31.53 | -59.73 | 0.53 | 2951.31 (29.51%) | 1383.22 (13.83%) | AINUSDT |
| November 2026 | 327.40 | -415.52 | 210, 6542.98 | 64, -4139.24 | 31.16 | -64.68 | 0.48 | 1669.07 (16.69%) | 741.32 (7.41%) | EVAAUSDT |
| December 1–18 2026 | 263.91 | -479.05 | 140, 4518.86 | 36, -2180.13 | 32.28 | -60.56 | 0.53 | 1478.76 (14.79%) | 862.15 (8.62%) | POWERUSDT |
| all tune days | 327.40 | -616.45 | 611, 19291.31 | 170, -10500.36 | 31.57 | -61.77 | 0.51 | 7635.70 (76.36%) | 5603.16 (56.03%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 678 | 2.51 | 4.18 | 1.18 | 0.27 | none | 0.00 | 0.40 | 0.15 | 40.0 | 52842 | 76.6 | 119.42 | 4 |
| November 2026 | 556 | 3.42 | 7.17 | 0.36 | 0.22 | none | 0.00 | 0.50 | 0.20 | 40.0 | 33215 | 72.4 | 86.47 | 8 |
| December 1–18 2026 | 355 | 4.23 | 14.48 | 1.13 | 1.46 | none | 0.00 | 0.50 | 0.15 | 35.0 | 34128 | 68.5 | 131.76 | 1 |
| all tune days | 1589 | 3.21 | 7.74 | 0.88 | 0.20 | none | 0.00 | 0.50 | 0.20 | 40.0 | 120160 | 73.2 | 110.65 | 8 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.48 / 41.14 / 43.08; November 2026 24.04 / 26.82 / 31.02; December 1–18 2026 16.65 / 21.71 / 28.95; 

### `edge:14` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 26.35 · v2 mean score 31.34 · lowest block November 2026 (per-block m %/30 d: October 2026 38.92, November 2026 29.22, December 1–18 2026 37.25) · phases 4 · net per 1 000 $ mean open 126301 (guard 189319) · coins traded 81 · netted 1.3 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 41.32% | 39.98% | 4131.73 | 1068.18 | 10.68% | 78.5 | 9.40 | 4 | 344 | 46 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 5000 | 28.92% | 28.92% | 2892.00 | 582.29 | 5.82% | 75.0 | 9.34 | 5 | 288 | 38 | ×8 (AKEUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 22.69% | 37.82% | 2268.94 | 730.83 | 7.31% | 80.0 | 9.55 | 2 | 185 | 40 | ×7 (AVAAIUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 92.93% | 35.29% | 9292.66 | 1068.18 | 10.68% | 77.6 | 9.43 | 5 | 817 | 83 | ×8 (QUSDT) | 6 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 255.99 | -597.67 | 270, 8471.99 | 74, -4340.26 | 31.38 | -58.65 | 0.53 | 2941.51 (29.42%) | 932.37 (9.32%) | QUSDT |
| November 2026 | 329.01 | -411.51 | 216, 6779.69 | 72, -3887.69 | 31.39 | -54.00 | 0.58 | 2356.95 (23.57%) | 1452.85 (14.53%) | EVAAUSDT |
| December 1–18 2026 | 265.86 | -487.91 | 148, 4784.72 | 37, -2515.78 | 32.33 | -67.99 | 0.48 | 1367.74 (13.68%) | 647.82 (6.48%) | POWERUSDT |
| all tune days | 329.01 | -597.67 | 634, 20036.40 | 183, -10743.73 | 31.60 | -58.71 | 0.54 | 7801.29 (78.01%) | 5586.71 (55.87%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 705 | 3.12 | 5.98 | 1.99 | 7.51 | none | 0.00 | 0.40 | 0.20 | 40.0 | 50734 | 81.4 | 117.21 | 4 |
| November 2026 | 574 | 3.83 | 9.57 | 1.05 | 1.21 | none | 0.00 | 0.50 | 0.20 | 40.0 | 38073 | 76.0 | 100.77 | 2 |
| December 1–18 2026 | 371 | 4.58 | 15.10 | 1.08 | 1.47 | none | 0.00 | 0.50 | 0.20 | 35.0 | 29762 | 76.2 | 122.31 | 4 |
| all tune days | 1650 | 3.70 | 9.33 | 1.45 | 4.07 | none | 0.00 | 0.50 | 0.20 | 40.0 | 118874 | 78.2 | 112.64 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.73 / 40.22 / 43.45; November 2026 27.71 / 29.22 / 33.46; December 1–18 2026 21.77 / 22.35 / 31.94; 

### `edge:15` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 24.85 · v2 mean score 33.07 · lowest block November 2026 (per-block m %/30 d: October 2026 40.41, November 2026 28.07, December 1–18 2026 40.90) · phases 4 · net per 1 000 $ mean open 123314 (guard 189319) · coins traded 81 · netted 2.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 44.87% | 43.42% | 4487.22 | 1030.87 | 10.31% | 79.4 | 13.20 | 3 | 340 | 45 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 26.16% | 26.16% | 2615.83 | 714.39 | 7.14% | 73.7 | 7.42 | 4 | 289 | 38 | ×8 (AKEUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 5000 | 24.68% | 41.13% | 2467.54 | 571.26 | 5.71% | 77.5 | 11.13 | 4 | 182 | 41 | ×8 (POWERUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 95.71% | 36.34% | 9570.59 | 1030.87 | 10.31% | 76.9 | 10.52 | 4 | 811 | 81 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 203.32 | -528.87 | 270, 8197.11 | 70, -3709.90 | 30.36 | -53.00 | 0.57 | 3413.66 (34.14%) | 1720.59 (17.21%) | AGTUSDT |
| November 2026 | 209.38 | -340.69 | 213, 6358.95 | 76, -3743.12 | 29.85 | -49.25 | 0.61 | 1743.06 (17.43%) | 1057.70 (10.58%) | PORTALUSDT |
| December 1–18 2026 | 332.93 | -482.52 | 141, 4612.77 | 41, -2145.23 | 32.71 | -52.32 | 0.63 | 1736.37 (17.36%) | 891.33 (8.91%) | POWERUSDT |
| all tune days | 332.93 | -528.87 | 624, 19168.83 | 187, -9598.24 | 30.72 | -51.33 | 0.60 | 8135.07 (81.35%) | 6163.37 (61.63%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 649 | 4.01 | 13.65 | 3.08 | 3.38 | none | 0.00 | 0.40 | 0.15 | 40.0 | 62706 | 71.6 | 138.28 | 3 |
| November 2026 | 554 | 4.15 | 8.62 | 1.08 | 4.12 | none | 0.00 | 0.40 | 0.20 | 40.0 | 33473 | 78.1 | 94.43 | 6 |
| December 1–18 2026 | 363 | 6.34 | 33.84 | 1.10 | 0.32 | none | 0.00 | 0.50 | 0.20 | 40.0 | 32093 | 76.9 | 135.95 | 3 |
| all tune days | 1566 | 4.60 | 17.48 | 1.92 | 2.79 | none | 0.00 | 0.50 | 0.20 | 40.0 | 127141 | 75.3 | 122.23 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.41 / 41.76 / 45.10; November 2026 26.16 / 28.07 / 32.59; December 1–18 2026 24.29 / 24.54 / 32.75; 

### `edge:16` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.64 · v2 mean score 25.50 · lowest block November 2026 (per-block m %/30 d: October 2026 31.84, November 2026 27.97, December 1–18 2026 29.19) · phases 4 · net per 1 000 $ mean open 187997 (guard 189319) · coins traded 82 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 40.07% | 38.78% | 4007.43 | 1240.05 | 12.40% | 77.7 | 10.29 | 5 | 328 | 45 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 25.84% | 25.84% | 2583.79 | 565.42 | 5.65% | 77.8 | 10.02 | 4 | 279 | 38 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 12.20% | 20.33% | 1219.57 | 588.95 | 5.89% | 77.4 | 7.62 | 4 | 168 | 41 | ×8 (POWERUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 78.11% | 29.66% | 7810.79 | 1240.05 | 12.40% | 77.7 | 9.55 | 5 | 775 | 82 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 163.99 | -858.61 | 255, 7243.85 | 73, -3236.41 | 28.41 | -44.33 | 0.64 | 2945.07 (29.45%) | 927.11 (9.27%) | AGTUSDT |
| November 2026 | 238.08 | -293.48 | 217, 5559.77 | 62, -2975.98 | 25.62 | -48.00 | 0.53 | 1784.00 (17.84%) | 798.37 (7.98%) | PORTALUSDT |
| December 1–18 2026 | 304.41 | -443.16 | 130, 3283.08 | 38, -2063.51 | 25.25 | -54.30 | 0.47 | 621.03 (6.21%) | 167.46 (1.67%) | POWERUSDT |
| all tune days | 304.41 | -858.61 | 602, 16086.69 | 173, -8275.90 | 26.72 | -47.84 | 0.56 | 6130.03 (61.30%) | 4046.25 (40.46%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 627 | 0.32 | 4.19 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 103105 | 38.9 | 127.83 | 3 |
| November 2026 | 536 | 0.37 | 2.49 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 63513 | 40.7 | 96.41 | 3 |
| December 1–18 2026 | 336 | 1.79 | 23.58 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 40.0 | 27565 | 44.2 | 72.59 | 2 |
| all tune days | 1499 | 0.67 | 6.66 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 40.0 | 191529 | 40.8 | 104.21 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.31 / 32.91 / 40.07; November 2026 25.20 / 27.97 / 32.06; December 1–18 2026 12.20 / 17.52 / 27.60; 

### `edge:17` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 25.68 · v2 mean score 29.69 · lowest block December 1–18 2026 (per-block m %/30 d: October 2026 36.93, November 2026 31.96, December 1–18 2026 31.12) · phases 4 · net per 1 000 $ mean open 194549 (guard 189319) · coins traded 81 · netted 0.5 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 35.86% | 34.71% | 3586.33 | 950.29 | 9.50% | 75.8 | 8.76 | 3 | 335 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 33.66% | 33.66% | 3365.95 | 471.44 | 4.71% | 80.4 | 16.61 | 4 | 275 | 38 | ×9 (EVAAUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.05% | 28.41% | 1704.56 | 436.05 | 4.36% | 77.7 | 8.95 | 3 | 193 | 40 | ×7 (AVAAIUSDT) | 7 |
| all tune days | 79 | 10000 | 5000 | 86.57% | 32.87% | 8656.84 | 950.29 | 9.50% | 77.8 | 10.52 | 4 | 803 | 85 | ×9 (EVAAUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.95 | -807.98 | 254, 7761.35 | 81, -4175.03 | 30.56 | -51.54 | 0.59 | 2133.65 (21.34%) | 206.41 (2.06%) | AINUSDT |
| November 2026 | 160.51 | -326.66 | 221, 5743.60 | 54, -2377.65 | 25.99 | -44.03 | 0.59 | 2671.10 (26.71%) | 1606.38 (16.06%) | AGTUSDT |
| December 1–18 2026 | 275.12 | -266.82 | 150, 3884.02 | 43, -2179.45 | 25.89 | -50.68 | 0.51 | 1019.73 (10.20%) | 310.86 (3.11%) | POWERUSDT |
| all tune days | 275.12 | -807.98 | 625, 17388.97 | 178, -8732.13 | 27.82 | -49.06 | 0.57 | 7285.58 (72.86%) | 5055.36 (50.55%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 686 | 0.73 | 9.17 | 0.87 | 0.13 | none | 0.00 | 0.40 | 0.15 | 40.0 | 78303 | 45.8 | 104.56 | 2 |
| November 2026 | 560 | 0.36 | 1.89 | 1.43 | 2.56 | none | 0.00 | 0.45 | 0.15 | 45.0 | 82638 | 40.7 | 120.21 | 4 |
| December 1–18 2026 | 373 | 1.34 | 10.93 | 1.07 | 1.32 | none | 0.00 | 0.50 | 0.15 | 35.0 | 34989 | 48.7 | 91.40 | 6 |
| all tune days | 1619 | 0.74 | 6.69 | 1.11 | 0.79 | none | 0.00 | 0.50 | 0.15 | 45.0 | 194361 | 44.5 | 106.94 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.06 / 38.16 / 40.99; November 2026 29.01 / 31.96 / 34.57; December 1–18 2026 13.90 / 18.67 / 29.46; 

### `edge:18` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 25.99 · v2 mean score 31.20 · lowest block November 2026 (per-block m %/30 d: October 2026 39.21, November 2026 29.60, December 1–18 2026 34.38) · phases 4 · net per 1 000 $ mean open 192877 (guard 189319) · coins traded 81 · netted 1.3 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 37.46% | 36.25% | 3746.09 | 909.28 | 9.09% | 74.6 | 9.47 | 4 | 334 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 33.21% | 33.21% | 3321.36 | 407.51 | 4.08% | 79.3 | 17.02 | 4 | 285 | 39 | ×8 (AKEUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 19.34% | 32.24% | 1934.38 | 358.80 | 3.59% | 78.4 | 10.41 | 3 | 190 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 90.02% | 34.18% | 9001.83 | 909.28 | 9.09% | 77.1 | 11.30 | 4 | 809 | 84 | ×8 (QUSDT) | 6 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.31 | -759.89 | 249, 7932.79 | 85, -4186.70 | 31.86 | -49.26 | 0.65 | 2270.02 (22.70%) | 380.76 (3.81%) | AINUSDT |
| November 2026 | 161.84 | -317.47 | 226, 5829.66 | 59, -2508.30 | 25.79 | -42.51 | 0.61 | 2770.96 (27.71%) | 1872.52 (18.73%) | PORTALUSDT |
| December 1–18 2026 | 275.94 | -263.82 | 149, 4006.02 | 41, -2071.64 | 26.89 | -50.53 | 0.53 | 1197.30 (11.97%) | 467.86 (4.68%) | POWERUSDT |
| all tune days | 275.94 | -759.89 | 624, 17768.47 | 185, -8766.64 | 28.48 | -47.39 | 0.60 | 7602.13 (76.02%) | 5351.30 (53.51%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 687 | 1.31 | 11.94 | 1.16 | 0.09 | none | 0.00 | 0.40 | 0.15 | 40.0 | 78639 | 47.6 | 109.06 | 2 |
| November 2026 | 585 | 0.34 | 1.91 | 2.39 | 3.07 | none | 0.00 | 0.40 | 0.15 | 40.0 | 75623 | 43.9 | 113.55 | 2 |
| December 1–18 2026 | 370 | 1.62 | 9.71 | 1.08 | 1.16 | none | 0.00 | 0.50 | 0.15 | 35.0 | 38114 | 50.8 | 104.56 | 2 |
| all tune days | 1642 | 1.04 | 7.76 | 1.58 | 1.42 | none | 0.00 | 0.50 | 0.15 | 40.0 | 191793 | 46.9 | 109.64 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.28 / 40.52 / 43.62; November 2026 25.03 / 29.60 / 33.21; December 1–18 2026 15.37 / 20.63 / 31.14; 

### `edge:19` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 15.49 · v2 mean score 23.07 · lowest block November 2026 (per-block m %/30 d: October 2026 35.96, November 2026 20.24, December 1–18 2026 30.49) · phases 4 · net per 1 000 $ mean open 304082 (guard 189319) · coins traded 82 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 35.76% | 34.61% | 3575.99 | 849.80 | 8.50% | 78.1 | 11.32 | 4 | 324 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 19.87% | 19.87% | 1986.94 | 332.55 | 3.33% | 77.3 | 14.03 | 3 | 278 | 38 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.68% | 24.46% | 1467.83 | 338.73 | 3.39% | 72.1 | 10.11 | 3 | 190 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 70.31% | 26.70% | 7030.76 | 849.80 | 8.50% | 76.4 | 11.15 | 4 | 792 | 84 | ×9 (EVAAUSDT) | 4 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.09 | -822.04 | 253, 6710.96 | 71, -3134.97 | 26.53 | -44.15 | 0.60 | 2668.79 (26.69%) | 1395.64 (13.96%) | AINUSDT |
| November 2026 | 176.22 | -280.71 | 215, 4536.69 | 63, -2549.76 | 21.10 | -40.47 | 0.52 | 1585.46 (15.85%) | 837.91 (8.38%) | BULLAUSDT |
| December 1–18 2026 | 258.73 | -245.51 | 137, 3114.47 | 53, -1646.63 | 22.73 | -31.07 | 0.73 | 913.27 (9.13%) | 310.33 (3.10%) | POWERUSDT |
| all tune days | 258.73 | -822.04 | 605, 14362.12 | 187, -7331.36 | 23.74 | -39.21 | 0.61 | 5920.58 (59.21%) | 4136.24 (41.36%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 661 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 145870 | 24.5 | 108.20 | 3 |
| November 2026 | 556 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 82096 | 24.2 | 71.47 | 1 |
| December 1–18 2026 | 360 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 56555 | 26.0 | 81.55 | 2 |
| all tune days | 1577 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 284368 | 24.7 | 89.17 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 35.76 / 37.16 / 38.43; November 2026 18.63 / 20.24 / 28.13; December 1–18 2026 12.44 / 18.29 / 27.76; 

### `edge:20` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 18.67 · v2 mean score 26.61 · lowest block November 2026 (per-block m %/30 d: October 2026 35.24, November 2026 24.42, December 1–18 2026 30.06) · phases 4 · net per 1 000 $ mean open 311053 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 34.91% | 33.78% | 3490.62 | 817.45 | 8.17% | 77.5 | 9.87 | 4 | 342 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 24.68% | 24.68% | 2467.57 | 321.04 | 3.21% | 77.8 | 15.60 | 3 | 279 | 38 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.42% | 24.04% | 1442.10 | 578.61 | 5.79% | 73.2 | 7.73 | 3 | 194 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 74.00% | 28.10% | 7400.30 | 817.45 | 8.17% | 76.6 | 10.19 | 4 | 815 | 85 | ×9 (EVAAUSDT) | 5 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 163.80 | -728.98 | 265, 7007.96 | 77, -3517.34 | 26.45 | -45.68 | 0.58 | 2278.36 (22.78%) | 886.94 (8.87%) | AINUSDT |
| November 2026 | 176.22 | -267.13 | 217, 4809.53 | 62, -2341.96 | 22.16 | -37.77 | 0.59 | 1903.32 (19.03%) | 1032.86 (10.33%) | AGTUSDT |
| December 1–18 2026 | 259.55 | -244.36 | 142, 3340.83 | 52, -1898.73 | 23.53 | -36.51 | 0.64 | 867.57 (8.68%) | 207.19 (2.07%) | POWERUSDT |
| all tune days | 259.55 | -728.98 | 624, 15158.33 | 191, -7758.03 | 24.29 | -40.62 | 0.60 | 6153.04 (61.53%) | 4029.10 (40.29%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 693 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 132058 | 26.4 | 100.74 | 3 |
| November 2026 | 563 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 99950 | 24.7 | 87.66 | 1 |
| December 1–18 2026 | 374 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 51806 | 27.8 | 77.12 | 2 |
| all tune days | 1630 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 283645 | 26.1 | 90.80 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.24 / 36.41 / 44.75; November 2026 21.26 / 24.42 / 31.43; December 1–18 2026 12.34 / 18.04 / 24.79; 

### `edge:21` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 21.21 · v2 mean score 28.75 · lowest block November 2026 (per-block m %/30 d: October 2026 37.77, November 2026 27.71, December 1–18 2026 30.66) · phases 4 · net per 1 000 $ mean open 323381 (guard 189319) · coins traded 81 · netted 0.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 36.26% | 35.09% | 3625.93 | 770.26 | 7.70% | 76.8 | 10.45 | 5 | 340 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 28.83% | 28.83% | 2882.94 | 323.23 | 3.23% | 79.5 | 15.88 | 3 | 292 | 39 | ×8 (AKEUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.47% | 25.79% | 1547.37 | 441.26 | 4.41% | 75.9 | 8.71 | 2 | 191 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 80.56% | 30.59% | 8056.24 | 770.26 | 7.70% | 77.5 | 11.16 | 5 | 823 | 84 | ×8 (QUSDT) | 5 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 164.88 | -689.42 | 261, 7038.85 | 79, -3412.91 | 26.97 | -43.20 | 0.62 | 2386.23 (23.86%) | 975.61 (9.76%) | AINUSDT |
| November 2026 | 176.22 | -284.31 | 232, 5169.23 | 60, -2286.29 | 22.28 | -38.10 | 0.58 | 2327.43 (23.27%) | 1422.23 (14.22%) | AGTUSDT |
| December 1–18 2026 | 260.37 | -240.62 | 145, 3437.55 | 46, -1890.18 | 23.71 | -41.09 | 0.58 | 924.46 (9.24%) | 317.53 (3.18%) | POWERUSDT |
| all tune days | 260.37 | -689.42 | 638, 15645.63 | 185, -7589.39 | 24.52 | -41.02 | 0.60 | 6804.91 (68.05%) | 4631.13 (46.31%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 693 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 134185 | 27.0 | 104.64 | 3 |
| November 2026 | 590 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 112475 | 25.6 | 97.73 | 1 |
| December 1–18 2026 | 371 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 53939 | 28.7 | 83.42 | 2 |
| all tune days | 1654 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 299784 | 26.9 | 97.42 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 36.26 / 39.02 / 47.59; November 2026 22.56 / 27.71 / 31.37; December 1–18 2026 12.85 / 18.40 / 25.98; 

### `edge:22` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 18.65 · v2 mean score 27.32 · lowest block November 2026 (per-block m %/30 d: October 2026 38.71, November 2026 27.67, December 1–18 2026 30.26) · phases 4 · net per 1 000 $ mean open 306615 (guard 189319) · coins traded 82 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 40.37% | 39.07% | 4037.03 | 610.26 | 6.10% | 76.6 | 14.02 | 3 | 321 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 27.40% | 27.40% | 2739.94 | 290.47 | 2.90% | 78.7 | 17.42 | 3 | 277 | 38 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.00% | 25.01% | 1500.40 | 408.67 | 4.09% | 75.7 | 10.22 | 3 | 189 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 82.77% | 31.43% | 8277.37 | 610.26 | 6.10% | 77.1 | 13.63 | 3 | 787 | 84 | ×9 (EVAAUSDT) | 4 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 170.30 | -598.93 | 246, 6856.94 | 75, -2819.92 | 27.87 | -37.60 | 0.74 | 2990.43 (29.90%) | 1548.33 (15.48%) | QUSDT |
| November 2026 | 177.33 | -277.51 | 218, 4881.40 | 59, -2141.46 | 22.39 | -36.30 | 0.62 | 2168.47 (21.68%) | 1302.99 (13.03%) | AGTUSDT |
| December 1–18 2026 | 251.63 | -235.31 | 143, 3197.46 | 46, -1697.06 | 22.36 | -36.89 | 0.61 | 933.69 (9.34%) | 376.71 (3.77%) | POWERUSDT |
| all tune days | 251.63 | -598.93 | 607, 14935.80 | 180, -6658.44 | 24.61 | -36.99 | 0.67 | 7011.60 (70.12%) | 5014.55 (50.15%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 658 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 146724 | 27.5 | 122.71 | 1 |
| November 2026 | 554 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 102795 | 26.7 | 98.91 | 1 |
| December 1–18 2026 | 359 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 51724 | 29.0 | 83.59 | 2 |
| all tune days | 1571 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 300689 | 27.5 | 105.38 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 39.55 / 40.00 / 41.24; November 2026 24.55 / 27.67 / 33.75; December 1–18 2026 10.87 / 18.15 / 23.93; 

### `edge:23` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 17.91 · v2 mean score 26.08 · lowest block November 2026 (per-block m %/30 d: October 2026 33.90, November 2026 22.63, December 1–18 2026 32.25) · phases 4 · net per 1 000 $ mean open 330380 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 34.31% | 33.20% | 3431.03 | 845.78 | 8.46% | 77.3 | 9.50 | 4 | 343 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 21.93% | 21.93% | 2193.25 | 356.31 | 3.56% | 77.5 | 13.52 | 3 | 280 | 38 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.84% | 26.41% | 1584.42 | 414.22 | 4.14% | 75.3 | 9.88 | 3 | 194 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 72.09% | 27.37% | 7208.70 | 845.78 | 8.46% | 76.9 | 10.13 | 4 | 817 | 85 | ×9 (EVAAUSDT) | 6 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.17 | -735.87 | 265, 6910.08 | 78, -3479.05 | 26.08 | -44.60 | 0.58 | 2295.98 (22.96%) | 921.08 (9.21%) | AINUSDT |
| November 2026 | 175.55 | -276.32 | 217, 4611.30 | 63, -2418.05 | 21.25 | -38.38 | 0.55 | 1767.57 (17.68%) | 1001.67 (10.02%) | PORTALUSDT |
| December 1–18 2026 | 247.80 | -251.37 | 146, 3298.59 | 48, -1714.17 | 22.59 | -35.71 | 0.63 | 917.53 (9.18%) | 289.58 (2.90%) | POWERUSDT |
| all tune days | 247.80 | -735.87 | 628, 14819.97 | 189, -7611.28 | 23.60 | -40.27 | 0.59 | 6134.46 (61.34%) | 4137.93 (41.38%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 694 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 142181 | 24.1 | 98.88 | 4 |
| November 2026 | 565 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 94004 | 23.3 | 77.64 | 1 |
| December 1–18 2026 | 374 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 62205 | 25.5 | 84.73 | 4 |
| all tune days | 1633 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 298709 | 24.1 | 88.29 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.18 / 35.03 / 44.30; November 2026 20.85 / 22.63 / 30.28; December 1–18 2026 12.84 / 19.35 / 26.29; 

### `edge:24` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 17.76 · v2 mean score 25.32 · lowest block November 2026 (per-block m %/30 d: October 2026 35.60, November 2026 23.50, December 1–18 2026 29.83) · phases 4 · net per 1 000 $ mean open 371180 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 33.62% | 32.54% | 3362.16 | 970.38 | 9.70% | 76.7 | 9.17 | 5 | 344 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 22.85% | 22.85% | 2285.09 | 383.84 | 3.84% | 76.8 | 12.48 | 5 | 293 | 39 | ×8 (AKEUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.53% | 25.89% | 1553.50 | 401.47 | 4.01% | 72.9 | 9.75 | 3 | 192 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 72.01% | 27.34% | 7200.75 | 970.38 | 9.70% | 75.9 | 9.87 | 5 | 829 | 84 | ×8 (QUSDT) | 6 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 131.84 | -885.84 | 264, 6903.37 | 80, -3541.20 | 26.15 | -44.27 | 0.59 | 2281.94 (22.82%) | 719.33 (7.19%) | AINUSDT |
| November 2026 | 170.24 | -293.10 | 225, 4649.83 | 68, -2364.74 | 20.67 | -34.78 | 0.59 | 1870.81 (18.71%) | 1103.19 (11.03%) | AGTUSDT |
| December 1–18 2026 | 245.34 | -251.71 | 140, 3218.67 | 52, -1665.17 | 22.99 | -32.02 | 0.72 | 912.22 (9.12%) | 332.98 (3.33%) | POWERUSDT |
| all tune days | 245.34 | -885.84 | 629, 14771.86 | 200, -7571.11 | 23.48 | -37.86 | 0.62 | 6025.11 (60.25%) | 4085.65 (40.86%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 698 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 162576 | 20.7 | 96.34 | 4 |
| November 2026 | 592 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 110087 | 20.8 | 77.20 | 1 |
| December 1–18 2026 | 372 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 68730 | 22.6 | 83.52 | 3 |
| all tune days | 1662 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 340499 | 21.1 | 86.65 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.15 / 36.79 / 43.16; November 2026 16.90 / 23.50 / 28.37; December 1–18 2026 10.89 / 17.90 / 25.37; 

### `edge:25` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 21.40 · v2 mean score 28.25 · lowest block November 2026 (per-block m %/30 d: October 2026 40.06, November 2026 24.90, December 1–18 2026 34.35) · phases 4 · net per 1 000 $ mean open 128893 (guard 189319) · coins traded 82 · netted 0.5 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 40.37% | 39.07% | 4037.12 | 836.88 | 8.37% | 77.7 | 11.72 | 3 | 314 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 5000 | 22.27% | 22.27% | 2227.31 | 1098.61 | 10.99% | 76.3 | 6.76 | 4 | 266 | 39 | ×8 (AKEUSDT) | 14 |
| December 1–18 2026 | 18 | 10000 | 5000 | 20.77% | 34.62% | 2077.46 | 438.54 | 4.39% | 78.4 | 11.47 | 2 | 162 | 39 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 83.42% | 31.68% | 8341.90 | 1098.61 | 10.99% | 77.4 | 9.80 | 4 | 742 | 83 | ×8 (QUSDT) | 14 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 253.05 | -616.45 | 244, 7999.92 | 70, -3962.80 | 32.79 | -56.61 | 0.58 | 2948.80 (29.49%) | 1418.05 (14.18%) | AINUSDT |
| November 2026 | 327.40 | -523.63 | 203, 6371.73 | 63, -4144.42 | 31.39 | -65.78 | 0.48 | 1507.72 (15.08%) | 673.95 (6.74%) | EVAAUSDT |
| December 1–18 2026 | 263.91 | -438.54 | 127, 4209.72 | 35, -2132.26 | 33.15 | -60.92 | 0.54 | 1355.44 (13.55%) | 738.83 (7.39%) | POWERUSDT |
| all tune days | 327.40 | -616.45 | 574, 18581.37 | 168, -10239.48 | 32.37 | -60.95 | 0.53 | 7325.49 (73.25%) | 5401.47 (54.01%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 642 | 2.49 | 4.29 | 0.93 | 0.03 | none | 0.00 | 0.40 | 0.15 | 40.0 | 55261 | 73.1 | 125.77 | 4 |
| November 2026 | 537 | 3.54 | 7.72 | 0.37 | 0.24 | none | 0.00 | 0.50 | 0.15 | 40.0 | 31978 | 69.7 | 82.95 | 8 |
| December 1–18 2026 | 328 | 4.57 | 16.30 | 0.61 | 0.38 | none | 0.00 | 0.50 | 0.15 | 35.0 | 31844 | 65.2 | 126.67 | 1 |
| all tune days | 1507 | 3.32 | 8.20 | 0.66 | 0.05 | none | 0.00 | 0.50 | 0.15 | 40.0 | 119201 | 70.0 | 110.71 | 8 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 35.20 / 41.40 / 43.22; November 2026 21.59 / 24.90 / 28.07; December 1–18 2026 15.88 / 20.61 / 26.38; 

### `edge:26` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 25.06 · v2 mean score 31.28 · lowest block November 2026 (per-block m %/30 d: October 2026 38.71, November 2026 27.86, December 1–18 2026 36.12) · phases 4 · net per 1 000 $ mean open 126926 (guard 189319) · coins traded 81 · netted 0.9 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 42.08% | 40.72% | 4207.94 | 1070.56 | 10.71% | 77.8 | 9.84 | 4 | 325 | 45 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 5000 | 27.28% | 27.28% | 2728.37 | 708.19 | 7.08% | 75.2 | 8.94 | 5 | 282 | 39 | ×8 (AKEUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 5000 | 20.94% | 34.90% | 2093.99 | 709.84 | 7.10% | 79.1 | 9.13 | 2 | 172 | 40 | ×7 (AVAAIUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 90.30% | 34.29% | 9030.30 | 1070.56 | 10.71% | 77.2 | 9.40 | 5 | 779 | 83 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 255.99 | -597.67 | 253, 8224.09 | 72, -4016.15 | 32.51 | -55.78 | 0.58 | 3034.08 (30.34%) | 1126.73 (11.27%) | AINUSDT |
| November 2026 | 329.01 | -429.94 | 212, 6628.47 | 70, -3900.11 | 31.27 | -55.72 | 0.56 | 2208.15 (22.08%) | 1303.67 (13.04%) | EVAAUSDT |
| December 1–18 2026 | 265.86 | -448.09 | 136, 4555.04 | 36, -2461.05 | 33.49 | -68.36 | 0.49 | 1332.55 (13.33%) | 608.29 (6.08%) | POWERUSDT |
| all tune days | 329.01 | -597.67 | 601, 19407.61 | 178, -10377.31 | 32.29 | -58.30 | 0.55 | 7727.86 (77.28%) | 5596.60 (55.97%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 662 | 2.87 | 4.72 | 1.21 | 0.22 | none | 0.00 | 0.40 | 0.15 | 40.0 | 54200 | 77.6 | 127.13 | 4 |
| November 2026 | 557 | 3.77 | 9.94 | 1.08 | 1.44 | none | 0.00 | 0.50 | 0.20 | 40.0 | 37222 | 73.3 | 97.97 | 4 |
| December 1–18 2026 | 347 | 4.90 | 16.36 | 0.58 | 0.37 | none | 0.00 | 0.50 | 0.20 | 35.0 | 28708 | 72.9 | 120.69 | 4 |
| all tune days | 1566 | 3.64 | 8.99 | 1.02 | 0.63 | none | 0.00 | 0.50 | 0.20 | 40.0 | 120531 | 74.9 | 115.33 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.87 / 40.00 / 42.90; November 2026 24.56 / 27.86 / 30.17; December 1–18 2026 20.72 / 21.67 / 29.11; 

### `edge:27` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 24.00 · v2 mean score 33.41 · lowest block November 2026 (per-block m %/30 d: October 2026 40.11, November 2026 26.00, December 1–18 2026 40.24) · phases 4 · net per 1 000 $ mean open 124312 (guard 189319) · coins traded 81 · netted 1.3 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 44.40% | 42.96% | 4439.70 | 1015.19 | 10.15% | 78.6 | 13.31 | 3 | 323 | 45 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 25.25% | 25.25% | 2525.49 | 908.07 | 9.08% | 73.7 | 7.01 | 4 | 281 | 38 | ×8 (AKEUSDT) | 14 |
| December 1–18 2026 | 18 | 10000 | 5000 | 23.84% | 39.74% | 2384.16 | 618.56 | 6.19% | 77.3 | 10.51 | 4 | 172 | 41 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 93.49% | 35.50% | 9349.35 | 1015.19 | 10.15% | 76.5 | 10.20 | 4 | 776 | 81 | ×8 (QUSDT) | 14 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 203.32 | -528.87 | 254, 8015.84 | 69, -3576.14 | 31.56 | -51.83 | 0.61 | 3419.74 (34.20%) | 1717.87 (17.18%) | AGTUSDT |
| November 2026 | 209.38 | -516.16 | 207, 6186.24 | 74, -3660.75 | 29.89 | -49.47 | 0.60 | 1653.45 (16.53%) | 783.01 (7.83%) | PORTALUSDT |
| December 1–18 2026 | 332.93 | -493.75 | 133, 4503.97 | 39, -2119.81 | 33.86 | -54.35 | 0.62 | 1640.67 (16.41%) | 731.69 (7.32%) | POWERUSDT |
| all tune days | 332.93 | -528.87 | 594, 18706.05 | 182, -9356.71 | 31.49 | -51.41 | 0.61 | 8114.77 (81.15%) | 6106.12 (61.06%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 606 | 3.96 | 12.55 | 1.32 | 0.03 | none | 0.00 | 0.40 | 0.15 | 40.0 | 64641 | 68.7 | 146.52 | 3 |
| November 2026 | 535 | 4.11 | 8.41 | 0.75 | 4.86 | none | 0.00 | 0.40 | 0.20 | 40.0 | 33847 | 74.6 | 94.41 | 10 |
| December 1–18 2026 | 336 | 4.17 | 34.33 | 1.19 | 0.33 | none | 0.00 | 0.50 | 0.15 | 35.0 | 33613 | 70.9 | 141.91 | 3 |
| all tune days | 1477 | 4.06 | 16.98 | 1.08 | 1.38 | none | 0.00 | 0.50 | 0.20 | 40.0 | 130856 | 71.4 | 126.60 | 10 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.51 / 41.45 / 46.52; November 2026 25.25 / 26.00 / 29.25; December 1–18 2026 22.72 / 24.14 / 30.01; 

### `edge:28` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.37 · v2 mean score 24.11 · lowest block November 2026 (per-block m %/30 d: October 2026 31.59, November 2026 24.45, December 1–18 2026 27.86) · phases 4 · net per 1 000 $ mean open 187267 (guard 189319) · coins traded 82 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 39.16% | 37.89% | 3915.56 | 1156.86 | 11.57% | 78.5 | 10.24 | 5 | 311 | 45 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 22.60% | 22.60% | 2260.44 | 733.73 | 7.34% | 77.6 | 8.11 | 4 | 268 | 38 | ×8 (AKEUSDT) | 12 |
| December 1–18 2026 | 18 | 10000 | 5000 | 11.18% | 18.64% | 1118.13 | 632.07 | 6.32% | 77.8 | 6.65 | 4 | 158 | 41 | ×7 (AVAAIUSDT) | 11 |
| all tune days | 79 | 10000 | 5000 | 72.94% | 27.70% | 7294.13 | 1156.86 | 11.57% | 78.0 | 8.73 | 5 | 737 | 82 | ×8 (QUSDT) | 12 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 163.99 | -858.61 | 244, 7000.52 | 67, -3084.97 | 28.69 | -46.04 | 0.62 | 2838.40 (28.38%) | 966.41 (9.66%) | QUSDT |
| November 2026 | 238.08 | -445.17 | 208, 5351.69 | 60, -3091.24 | 25.73 | -51.52 | 0.50 | 1461.41 (14.61%) | 601.73 (6.02%) | PORTALUSDT |
| December 1–18 2026 | 304.41 | -443.16 | 123, 3128.89 | 35, -2010.76 | 25.44 | -57.45 | 0.44 | 548.46 (5.48%) | 51.42 (0.51%) | POWERUSDT |
| all tune days | 304.41 | -858.61 | 575, 15481.10 | 162, -8186.97 | 26.92 | -50.54 | 0.53 | 5807.74 (58.08%) | 3744.49 (37.44%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 591 | 0.34 | 4.29 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 106033 | 36.9 | 132.51 | 3 |
| November 2026 | 514 | 0.39 | 2.85 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 57806 | 39.1 | 87.95 | 8 |
| December 1–18 2026 | 308 | 1.95 | 25.72 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 27899 | 40.1 | 72.61 | 8 |
| all tune days | 1413 | 0.71 | 7.13 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 189597 | 38.5 | 103.24 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.20 / 32.65 / 39.16; November 2026 22.20 / 24.45 / 28.21; December 1–18 2026 11.18 / 16.72 / 24.81; 

### `edge:29` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 24.14 · v2 mean score 28.40 · lowest block November 2026 (per-block m %/30 d: October 2026 35.83, November 2026 28.15, December 1–18 2026 30.42) · phases 4 · net per 1 000 $ mean open 192973 (guard 189319) · coins traded 81 · netted 0.4 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 34.67% | 33.56% | 3467.45 | 893.16 | 8.93% | 75.7 | 8.94 | 3 | 317 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 29.00% | 29.00% | 2899.74 | 668.46 | 6.68% | 80.5 | 13.00 | 3 | 262 | 38 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.71% | 29.52% | 1771.13 | 464.14 | 4.64% | 76.8 | 9.17 | 3 | 177 | 40 | ×7 (AVAAIUSDT) | 7 |
| all tune days | 79 | 10000 | 5000 | 81.38% | 30.91% | 8138.32 | 893.16 | 8.93% | 77.6 | 10.01 | 3 | 756 | 85 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.95 | -807.98 | 240, 7453.13 | 77, -3985.68 | 31.05 | -51.76 | 0.60 | 2064.96 (20.65%) | 104.30 (1.04%) | AINUSDT |
| November 2026 | 162.79 | -443.30 | 211, 5428.78 | 51, -2529.03 | 25.73 | -49.59 | 0.52 | 2305.74 (23.06%) | 1298.19 (12.98%) | AGTUSDT |
| December 1–18 2026 | 275.12 | -250.35 | 136, 3614.77 | 41, -1843.63 | 26.58 | -44.97 | 0.59 | 1136.27 (11.36%) | 302.15 (3.02%) | POWERUSDT |
| all tune days | 275.12 | -807.98 | 587, 16496.67 | 169, -8358.35 | 28.10 | -49.46 | 0.57 | 6720.56 (67.21%) | 4612.49 (46.12%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 652 | 0.77 | 9.48 | 0.92 | 0.14 | none | 0.00 | 0.40 | 0.15 | 40.0 | 78604 | 44.1 | 106.36 | 3 |
| November 2026 | 528 | 0.38 | 2.19 | 1.14 | 2.82 | none | 0.00 | 0.45 | 0.10 | 45.0 | 74600 | 38.9 | 109.84 | 5 |
| December 1–18 2026 | 346 | 1.45 | 10.52 | 1.16 | 1.27 | none | 0.00 | 0.50 | 0.15 | 35.0 | 39054 | 45.4 | 102.38 | 1 |
| all tune days | 1526 | 0.79 | 7.11 | 1.05 | 0.79 | none | 0.00 | 0.50 | 0.15 | 45.0 | 191923 | 42.4 | 106.66 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.07 / 37.03 / 39.72; November 2026 26.01 / 28.15 / 30.43; December 1–18 2026 13.22 / 18.25 / 26.64; 

### `edge:30` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 22.91 · v2 mean score 30.24 · lowest block November 2026 (per-block m %/30 d: October 2026 38.26, November 2026 26.29, December 1–18 2026 34.01) · phases 4 · net per 1 000 $ mean open 191401 (guard 189319) · coins traded 81 · netted 0.7 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 36.35% | 35.17% | 3634.73 | 853.07 | 8.53% | 75.5 | 9.64 | 3 | 314 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 29.20% | 29.20% | 2919.63 | 532.50 | 5.33% | 79.2 | 14.55 | 3 | 269 | 39 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 20.28% | 33.80% | 2027.86 | 357.66 | 3.58% | 77.8 | 10.85 | 3 | 176 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 85.82% | 32.59% | 8582.22 | 853.07 | 8.53% | 77.3 | 11.02 | 3 | 759 | 84 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.31 | -759.89 | 237, 7628.87 | 77, -3994.14 | 32.19 | -51.87 | 0.62 | 2211.37 (22.11%) | 239.33 (2.39%) | AINUSDT |
| November 2026 | 163.45 | -317.47 | 213, 5506.43 | 56, -2586.80 | 25.85 | -46.19 | 0.56 | 2405.14 (24.05%) | 1549.53 (15.50%) | PORTALUSDT |
| December 1–18 2026 | 275.94 | -249.67 | 137, 3768.03 | 39, -1740.17 | 27.50 | -44.62 | 0.62 | 1341.96 (13.42%) | 483.54 (4.84%) | POWERUSDT |
| all tune days | 275.94 | -759.89 | 587, 16903.32 | 172, -8321.10 | 28.80 | -48.38 | 0.60 | 7128.77 (71.29%) | 4962.77 (49.63%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 649 | 1.23 | 11.51 | 1.23 | 0.09 | none | 0.00 | 0.40 | 0.15 | 40.0 | 79618 | 45.7 | 112.01 | 3 |
| November 2026 | 550 | 0.36 | 2.18 | 2.55 | 6.54 | none | 0.00 | 0.40 | 0.15 | 40.0 | 69708 | 41.9 | 106.17 | 4 |
| December 1–18 2026 | 345 | 1.74 | 9.26 | 1.16 | 1.11 | none | 0.00 | 0.50 | 0.15 | 35.0 | 43066 | 47.1 | 117.56 | 2 |
| all tune days | 1544 | 1.04 | 7.81 | 1.68 | 2.53 | none | 0.00 | 0.50 | 0.15 | 40.0 | 192650 | 44.5 | 111.17 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.03 / 39.54 / 42.79; November 2026 22.44 / 26.29 / 29.20; December 1–18 2026 15.14 / 20.41 / 28.59; 

### `edge:31` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 13.75 · v2 mean score 22.80 · lowest block November 2026 (per-block m %/30 d: October 2026 34.89, November 2026 18.04, December 1–18 2026 30.94) · phases 4 · net per 1 000 $ mean open 307870 (guard 189319) · coins traded 82 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 34.29% | 33.19% | 3429.39 | 849.80 | 8.50% | 77.5 | 11.26 | 4 | 306 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 17.32% | 17.32% | 1731.68 | 497.55 | 4.98% | 77.4 | 11.23 | 3 | 265 | 38 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.86% | 26.43% | 1585.53 | 340.31 | 3.40% | 71.8 | 10.93 | 3 | 177 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 67.47% | 25.62% | 6746.61 | 849.80 | 8.50% | 76.1 | 10.79 | 4 | 748 | 84 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.09 | -822.04 | 237, 6380.15 | 69, -2950.75 | 26.92 | -42.76 | 0.63 | 2546.78 (25.47%) | 1157.19 (11.57%) | AINUSDT |
| November 2026 | 176.22 | -327.48 | 205, 4307.74 | 60, -2576.05 | 21.01 | -42.93 | 0.49 | 1352.46 (13.52%) | 676.35 (6.76%) | PORTALUSDT |
| December 1–18 2026 | 258.73 | -157.51 | 127, 2932.17 | 50, -1346.64 | 23.09 | -26.93 | 0.86 | 1036.28 (10.36%) | 418.60 (4.19%) | POWERUSDT |
| all tune days | 258.73 | -822.04 | 569, 13620.05 | 179, -6873.44 | 23.94 | -38.40 | 0.62 | 5755.68 (57.56%) | 3968.45 (39.68%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 626 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 144750 | 23.7 | 109.57 | 3 |
| November 2026 | 523 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 75744 | 22.9 | 66.22 | 5 |
| December 1–18 2026 | 337 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 65755 | 24.1 | 94.10 | 2 |
| all tune days | 1486 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 287424 | 23.5 | 90.80 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.29 / 36.06 / 37.77; November 2026 16.35 / 18.04 / 24.94; December 1–18 2026 12.74 / 18.56 / 26.02; 

### `edge:32` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 17.28 · v2 mean score 25.09 · lowest block November 2026 (per-block m %/30 d: October 2026 33.64, November 2026 21.70, December 1–18 2026 31.07) · phases 4 · net per 1 000 $ mean open 312242 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 33.72% | 32.63% | 3371.76 | 817.45 | 8.17% | 77.5 | 9.81 | 4 | 325 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 21.08% | 21.08% | 2107.71 | 474.51 | 4.75% | 77.8 | 12.38 | 3 | 266 | 38 | ×9 (EVAAUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.51% | 25.85% | 1551.18 | 443.33 | 4.43% | 72.6 | 8.29 | 3 | 179 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 70.31% | 26.70% | 7030.65 | 817.45 | 8.17% | 76.5 | 9.73 | 4 | 770 | 85 | ×9 (EVAAUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 163.80 | -728.98 | 252, 6703.33 | 73, -3331.57 | 26.60 | -45.64 | 0.58 | 2182.80 (21.83%) | 672.72 (6.73%) | AINUSDT |
| November 2026 | 176.22 | -312.53 | 207, 4548.61 | 59, -2440.91 | 21.97 | -41.37 | 0.53 | 1640.77 (16.41%) | 838.67 (8.39%) | AGTUSDT |
| December 1–18 2026 | 259.55 | -236.78 | 130, 3151.53 | 49, -1600.35 | 24.24 | -32.66 | 0.74 | 984.83 (9.85%) | 304.89 (3.05%) | POWERUSDT |
| all tune days | 259.55 | -728.98 | 589, 14403.47 | 181, -7372.82 | 24.45 | -40.73 | 0.60 | 5942.27 (59.42%) | 3855.14 (38.55%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 659 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 131624 | 25.6 | 102.33 | 4 |
| November 2026 | 532 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 89668 | 23.5 | 79.24 | 4 |
| December 1–18 2026 | 348 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 60127 | 25.8 | 89.15 | 2 |
| all tune days | 1539 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 282850 | 24.9 | 91.37 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.25 / 34.76 / 44.22; November 2026 19.23 / 21.70 / 28.07; December 1–18 2026 12.34 / 18.64 / 23.20; 

### `edge:33` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 20.79 · v2 mean score 27.69 · lowest block November 2026 (per-block m %/30 d: October 2026 36.33, November 2026 24.69, December 1–18 2026 31.92) · phases 4 · net per 1 000 $ mean open 322197 (guard 189319) · coins traded 81 · netted 0.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 35.24% | 34.11% | 3524.33 | 770.26 | 7.70% | 77.1 | 10.41 | 5 | 323 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 24.87% | 24.87% | 2487.37 | 462.92 | 4.63% | 79.1 | 13.34 | 3 | 277 | 39 | ×8 (AKEUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.89% | 28.15% | 1688.93 | 442.98 | 4.43% | 75.8 | 9.29 | 2 | 178 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 77.01% | 29.24% | 7700.63 | 770.26 | 7.70% | 77.5 | 10.70 | 5 | 778 | 84 | ×8 (QUSDT) | 6 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 164.88 | -689.42 | 249, 6748.99 | 74, -3224.66 | 27.10 | -43.58 | 0.62 | 2308.90 (23.09%) | 772.73 (7.73%) | AINUSDT |
| November 2026 | 176.22 | -297.59 | 219, 4865.83 | 58, -2378.46 | 22.22 | -41.01 | 0.54 | 2022.58 (20.23%) | 1196.23 (11.96%) | AGTUSDT |
| December 1–18 2026 | 260.37 | -236.10 | 135, 3256.07 | 43, -1567.14 | 24.12 | -36.45 | 0.66 | 1079.08 (10.79%) | 418.75 (4.19%) | POWERUSDT |
| all tune days | 260.37 | -689.42 | 603, 14870.89 | 175, -7170.26 | 24.66 | -40.97 | 0.60 | 6549.08 (65.49%) | 4407.63 (44.08%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 656 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 135578 | 26.0 | 107.45 | 4 |
| November 2026 | 556 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 101793 | 24.4 | 89.47 | 2 |
| December 1–18 2026 | 347 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 63459 | 26.6 | 97.34 | 3 |
| all tune days | 1559 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 301467 | 25.5 | 98.79 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.80 / 37.54 / 46.74; November 2026 20.64 / 24.69 / 28.43; December 1–18 2026 13.37 / 19.15 / 24.50; 

### `edge:34` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.99 · v2 mean score 27.04 · lowest block November 2026 (per-block m %/30 d: October 2026 37.67, November 2026 25.25, December 1–18 2026 30.67) · phases 4 · net per 1 000 $ mean open 309311 (guard 189319) · coins traded 82 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 39.04% | 37.78% | 3904.35 | 610.26 | 6.10% | 76.6 | 13.81 | 3 | 304 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 24.55% | 24.55% | 2455.29 | 433.47 | 4.33% | 78.4 | 14.47 | 3 | 264 | 38 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.48% | 27.46% | 1647.55 | 410.18 | 4.10% | 75.6 | 10.78 | 3 | 176 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 80.07% | 30.41% | 8007.19 | 610.26 | 6.10% | 77.0 | 13.01 | 3 | 744 | 84 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 170.30 | -598.93 | 233, 6574.96 | 71, -2670.61 | 28.22 | -37.61 | 0.75 | 2753.55 (27.54%) | 1355.16 (13.55%) | QUSDT |
| November 2026 | 177.33 | -284.51 | 207, 4663.64 | 57, -2208.36 | 22.53 | -38.74 | 0.58 | 1967.46 (19.67%) | 1133.20 (11.33%) | AGTUSDT |
| December 1–18 2026 | 251.63 | -161.58 | 133, 3029.55 | 43, -1382.00 | 22.78 | -32.14 | 0.71 | 1083.38 (10.83%) | 471.00 (4.71%) | POWERUSDT |
| all tune days | 251.63 | -598.93 | 573, 14268.16 | 171, -6260.97 | 24.90 | -36.61 | 0.68 | 6806.12 (68.06%) | 4816.00 (48.16%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 624 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 147289 | 26.5 | 125.14 | 2 |
| November 2026 | 521 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 97310 | 25.2 | 94.25 | 5 |
| December 1–18 2026 | 336 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 61297 | 26.9 | 98.07 | 2 |
| all tune days | 1481 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 306698 | 26.1 | 108.13 | 5 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 38.51 / 38.93 / 40.02; November 2026 22.28 / 25.25 / 30.30; December 1–18 2026 11.86 / 18.40 / 22.53; 

### `edge:35` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 16.26 · v2 mean score 24.82 · lowest block November 2026 (per-block m %/30 d: October 2026 32.36, November 2026 20.28, December 1–18 2026 32.91) · phases 4 · net per 1 000 $ mean open 333179 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.95% | 31.89% | 3295.32 | 851.34 | 8.51% | 76.9 | 9.36 | 4 | 325 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 18.90% | 18.90% | 1890.25 | 511.79 | 5.12% | 78.3 | 11.10 | 3 | 267 | 38 | ×9 (EVAAUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.61% | 27.69% | 1661.16 | 281.26 | 2.81% | 74.9 | 10.35 | 3 | 179 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 68.47% | 26.00% | 6846.73 | 851.34 | 8.51% | 76.9 | 9.69 | 4 | 771 | 85 | ×9 (EVAAUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.17 | -735.87 | 250, 6563.05 | 75, -3267.73 | 26.25 | -43.57 | 0.60 | 2175.28 (21.75%) | 692.79 (6.93%) | AINUSDT |
| November 2026 | 175.55 | -325.61 | 209, 4402.00 | 58, -2511.76 | 21.06 | -43.31 | 0.49 | 1465.03 (14.65%) | 813.93 (8.14%) | PORTALUSDT |
| December 1–18 2026 | 247.80 | -251.37 | 134, 3119.46 | 45, -1458.30 | 23.28 | -32.41 | 0.72 | 995.42 (9.95%) | 362.31 (3.62%) | POWERUSDT |
| all tune days | 247.80 | -735.87 | 593, 14084.52 | 178, -7237.78 | 23.75 | -40.66 | 0.58 | 5802.01 (58.02%) | 3840.68 (38.41%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 659 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 140897 | 23.4 | 100.01 | 4 |
| November 2026 | 534 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 85249 | 22.2 | 70.80 | 4 |
| December 1–18 2026 | 348 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 70336 | 23.6 | 95.47 | 4 |
| all tune days | 1541 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 297955 | 23.0 | 88.86 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.84 / 33.44 / 42.88; November 2026 18.90 / 20.28 / 26.94; December 1–18 2026 12.72 / 19.74 / 24.59; 

### `edge:36` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 15.42 · v2 mean score 24.56 · lowest block November 2026 (per-block m %/30 d: October 2026 33.88, November 2026 20.82, December 1–18 2026 30.76) · phases 4 · net per 1 000 $ mean open 366497 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 31.50% | 30.49% | 3150.26 | 970.38 | 9.70% | 76.7 | 8.71 | 5 | 326 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 19.33% | 19.33% | 1932.97 | 535.86 | 5.36% | 77.3 | 10.11 | 5 | 278 | 39 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.59% | 27.64% | 1658.61 | 300.03 | 3.00% | 73.6 | 10.57 | 2 | 178 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 67.42% | 25.60% | 6741.85 | 970.38 | 9.70% | 76.2 | 9.26 | 5 | 782 | 84 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 131.84 | -885.84 | 250, 6567.84 | 76, -3417.58 | 26.27 | -44.97 | 0.58 | 2098.78 (20.99%) | 544.69 (5.45%) | AINUSDT |
| November 2026 | 170.24 | -338.69 | 215, 4398.81 | 63, -2465.84 | 20.46 | -39.14 | 0.52 | 1546.18 (15.46%) | 898.37 (8.98%) | PORTALUSDT |
| December 1–18 2026 | 245.34 | -251.71 | 131, 3056.38 | 47, -1397.76 | 23.33 | -29.74 | 0.78 | 1016.22 (10.16%) | 425.28 (4.25%) | POWERUSDT |
| all tune days | 245.34 | -885.84 | 596, 14023.03 | 186, -7281.18 | 23.53 | -39.15 | 0.60 | 5692.57 (56.93%) | 3749.55 (37.50%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 659 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 157683 | 20.0 | 95.61 | 4 |
| November 2026 | 558 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 97844 | 19.8 | 69.28 | 4 |
| December 1–18 2026 | 347 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 78397 | 21.2 | 95.60 | 3 |
| all tune days | 1564 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 334379 | 20.2 | 86.21 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.50 / 35.01 / 41.33; November 2026 15.17 / 20.82 / 25.95; December 1–18 2026 10.73 / 18.46 / 23.88; 

### `edge:37` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 21.07 · v2 mean score 27.08 · lowest block November 2026 (per-block m %/30 d: October 2026 38.65, November 2026 23.56, December 1–18 2026 31.97) · phases 4 · net per 1 000 $ mean open 129728 (guard 189319) · coins traded 81 · netted 0.4 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 39.14% | 37.87% | 3913.56 | 829.54 | 8.30% | 77.6 | 11.66 | 3 | 299 | 43 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 5000 | 21.69% | 21.69% | 2168.65 | 1019.97 | 10.20% | 76.2 | 6.91 | 4 | 260 | 39 | ×8 (AKEUSDT) | 14 |
| December 1–18 2026 | 18 | 10000 | 5000 | 19.74% | 32.89% | 1973.65 | 459.89 | 4.60% | 77.7 | 10.34 | 3 | 157 | 39 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 80.56% | 30.59% | 8055.86 | 1019.97 | 10.20% | 77.1 | 9.64 | 4 | 716 | 83 | ×8 (QUSDT) | 14 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 253.05 | -616.45 | 232, 7745.57 | 67, -3832.01 | 33.39 | -57.19 | 0.58 | 2844.56 (28.45%) | 1358.19 (13.58%) | AINUSDT |
| November 2026 | 327.40 | -523.63 | 198, 6182.19 | 62, -4013.55 | 31.22 | -64.73 | 0.48 | 1434.27 (14.34%) | 609.88 (6.10%) | EVAAUSDT |
| December 1–18 2026 | 263.91 | -438.54 | 122, 4105.14 | 35, -2131.49 | 33.65 | -60.90 | 0.55 | 1284.05 (12.84%) | 681.00 (6.81%) | POWERUSDT |
| all tune days | 327.40 | -616.45 | 552, 18032.90 | 164, -9977.04 | 32.67 | -60.84 | 0.54 | 7055.23 (70.55%) | 5198.57 (51.99%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 611 | 2.62 | 4.43 | 0.98 | 0.03 | none | 0.00 | 0.40 | 0.15 | 40.0 | 55596 | 70.4 | 128.10 | 4 |
| November 2026 | 522 | 3.64 | 7.93 | 0.38 | 0.24 | none | 0.00 | 0.50 | 0.15 | 40.0 | 32182 | 67.4 | 83.09 | 8 |
| December 1–18 2026 | 315 | 4.44 | 17.75 | 0.63 | 0.40 | none | 0.00 | 0.50 | 0.15 | 35.0 | 30893 | 63.9 | 125.31 | 3 |
| all tune days | 1448 | 3.38 | 8.63 | 0.69 | 0.05 | none | 0.00 | 0.50 | 0.15 | 40.0 | 118872 | 67.8 | 111.27 | 8 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 36.31 / 39.94 / 42.09; November 2026 21.36 / 23.56 / 27.37; December 1–18 2026 14.71 / 19.18 / 25.59; 

### `edge:38` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 25.24 · v2 mean score 29.87 · lowest block November 2026 (per-block m %/30 d: October 2026 38.36, November 2026 26.61, December 1–18 2026 34.28) · phases 4 · net per 1 000 $ mean open 129534 (guard 189319) · coins traded 80 · netted 0.9 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 40.68% | 39.37% | 4068.35 | 913.39 | 9.13% | 78.5 | 13.84 | 3 | 302 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 27.28% | 27.28% | 2727.88 | 760.12 | 7.60% | 75.8 | 7.92 | 4 | 260 | 38 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 19.13% | 31.89% | 1913.10 | 487.49 | 4.87% | 76.3 | 8.94 | 4 | 156 | 40 | ×7 (AVAAIUSDT) | 10 |
| all tune days | 79 | 10000 | 5000 | 87.09% | 33.07% | 8709.34 | 913.39 | 9.13% | 77.0 | 10.27 | 4 | 718 | 80 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 204.96 | -583.40 | 237, 7335.59 | 65, -3267.23 | 30.95 | -50.27 | 0.62 | 3158.41 (31.58%) | 1459.41 (14.59%) | AGTUSDT |
| November 2026 | 208.49 | -521.77 | 197, 5831.63 | 63, -3103.75 | 29.60 | -49.27 | 0.60 | 1968.47 (19.68%) | 1008.63 (10.09%) | PORTALUSDT |
| December 1–18 2026 | 330.84 | -447.69 | 119, 3967.00 | 37, -2053.90 | 33.34 | -55.51 | 0.60 | 1131.39 (11.31%) | 302.70 (3.03%) | POWERUSDT |
| all tune days | 330.84 | -583.40 | 553, 17134.22 | 165, -8424.88 | 30.98 | -51.06 | 0.61 | 7514.29 (75.14%) | 5650.24 (56.50%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 571 | 3.85 | 10.51 | 1.05 | 0.13 | none | 0.00 | 0.40 | 0.15 | 40.0 | 65533 | 62.1 | 142.50 | 3 |
| November 2026 | 499 | 4.01 | 6.96 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.20 | 40.0 | 40717 | 67.0 | 109.33 | 6 |
| December 1–18 2026 | 300 | 4.00 | 33.68 | 0.67 | 0.38 | none | 0.00 | 0.50 | 0.15 | 35.0 | 30032 | 63.7 | 127.54 | 8 |
| all tune days | 1370 | 3.94 | 14.49 | 0.58 | 0.14 | none | 0.00 | 0.50 | 0.20 | 40.0 | 135413 | 64.3 | 127.14 | 6 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 36.48 / 39.64 / 40.76; November 2026 24.74 / 26.61 / 27.46; December 1–18 2026 19.13 / 20.57 / 29.08; 

### `edge:39` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 22.93 · v2 mean score 31.31 · lowest block November 2026 (per-block m %/30 d: October 2026 39.30, November 2026 24.42, December 1–18 2026 37.62) · phases 4 · net per 1 000 $ mean open 124060 (guard 189319) · coins traded 80 · netted 1.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 42.07% | 40.72% | 4207.40 | 1015.19 | 10.15% | 78.8 | 13.43 | 3 | 302 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 24.24% | 24.24% | 2423.95 | 899.97 | 9.00% | 74.6 | 6.80 | 4 | 260 | 38 | ×8 (AKEUSDT) | 14 |
| December 1–18 2026 | 18 | 10000 | 5000 | 22.21% | 37.01% | 2220.84 | 606.37 | 6.06% | 78.0 | 9.69 | 3 | 159 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 88.52% | 33.62% | 8852.19 | 1015.19 | 10.15% | 77.1 | 9.87 | 4 | 721 | 80 | ×8 (QUSDT) | 14 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 203.32 | -528.87 | 238, 7700.89 | 64, -3493.49 | 32.36 | -54.59 | 0.59 | 3200.52 (32.01%) | 1494.42 (14.94%) | AGTUSDT |
| November 2026 | 209.38 | -516.16 | 194, 5983.63 | 66, -3559.68 | 30.84 | -53.93 | 0.57 | 1647.21 (16.47%) | 813.94 (8.14%) | PORTALUSDT |
| December 1–18 2026 | 332.93 | -493.75 | 124, 4388.07 | 35, -2167.23 | 35.39 | -61.92 | 0.57 | 1468.48 (14.68%) | 578.08 (5.78%) | POWERUSDT |
| all tune days | 332.93 | -528.87 | 556, 18072.59 | 165, -9220.40 | 32.50 | -55.88 | 0.58 | 7642.42 (76.42%) | 5726.48 (57.26%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 568 | 4.23 | 13.24 | 1.06 | 0.12 | none | 0.00 | 0.40 | 0.15 | 40.0 | 64116 | 65.6 | 148.15 | 3 |
| November 2026 | 506 | 4.35 | 8.76 | 0.79 | 4.95 | none | 0.00 | 0.40 | 0.20 | 40.0 | 33521 | 72.3 | 95.81 | 10 |
| December 1–18 2026 | 317 | 4.10 | 36.95 | 0.63 | 0.33 | none | 0.00 | 0.50 | 0.15 | 35.0 | 31953 | 69.5 | 140.12 | 3 |
| all tune days | 1391 | 4.24 | 17.96 | 0.86 | 1.50 | none | 0.00 | 0.50 | 0.20 | 40.0 | 128205 | 69.0 | 127.28 | 10 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 35.66 / 40.61 / 44.07; November 2026 24.04 / 24.42 / 27.03; December 1–18 2026 22.06 / 22.57 / 29.99; 

### `edge:40` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.50 · v2 mean score 23.26 · lowest block November 2026 (per-block m %/30 d: October 2026 30.01, November 2026 24.00, December 1–18 2026 27.38) · phases 4 · net per 1 000 $ mean open 186576 (guard 189319) · coins traded 81 · netted 0.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 30.10% | 29.13% | 3009.60 | 1147.74 | 11.48% | 79.6 | 8.04 | 3 | 304 | 43 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 21.97% | 21.97% | 2196.74 | 798.09 | 7.98% | 75.9 | 9.34 | 3 | 257 | 39 | ×8 (AKEUSDT) | 11 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.73% | 27.88% | 1672.54 | 531.37 | 5.31% | 75.8 | 8.68 | 3 | 161 | 39 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 68.79% | 26.12% | 6878.89 | 1147.74 | 11.48% | 77.4 | 8.53 | 3 | 722 | 83 | ×8 (QUSDT) | 11 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 261.33 | -936.79 | 242, 7222.55 | 62, -4212.94 | 29.85 | -67.95 | 0.44 | 1711.33 (17.11%) | 160.09 (1.60%) | QUSDT |
| November 2026 | 282.31 | -445.17 | 195, 5651.85 | 62, -3455.11 | 28.98 | -55.73 | 0.52 | 1427.06 (14.27%) | 389.18 (3.89%) | AGTUSDT |
| December 1–18 2026 | 244.72 | -442.60 | 122, 3560.81 | 39, -1888.27 | 29.19 | -48.42 | 0.60 | 1075.29 (10.75%) | 519.92 (5.20%) | POWERUSDT |
| all tune days | 282.31 | -936.79 | 559, 16435.21 | 163, -9556.33 | 29.40 | -58.63 | 0.50 | 5567.05 (55.67%) | 3745.32 (37.45%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 612 | 0.16 | 1.52 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.15 | 40.0 | 70641 | 42.6 | 98.35 | 4 |
| November 2026 | 517 | 0.58 | 3.27 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.15 | 40.0 | 53355 | 41.2 | 84.98 | 5 |
| December 1–18 2026 | 317 | 2.21 | 17.91 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 40977 | 40.8 | 105.52 | 4 |
| all tune days | 1446 | 0.76 | 6.06 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 40.0 | 165146 | 41.7 | 95.14 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 30.10 / 31.01 / 35.44; November 2026 21.97 / 24.00 / 25.96; December 1–18 2026 10.45 / 16.43 / 23.63; 

### `edge:41` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 22.57 · v2 mean score 26.66 · lowest block November 2026 (per-block m %/30 d: October 2026 33.19, November 2026 26.69, December 1–18 2026 27.84) · phases 4 · net per 1 000 $ mean open 190633 (guard 189319) · coins traded 80 · netted 0.3 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.93% | 31.86% | 3292.58 | 875.99 | 8.76% | 77.0 | 8.90 | 3 | 300 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 29.02% | 29.02% | 2902.11 | 598.15 | 5.98% | 81.1 | 12.85 | 3 | 249 | 38 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.89% | 26.48% | 1588.99 | 504.94 | 5.05% | 75.4 | 8.24 | 3 | 167 | 40 | ×7 (AVAAIUSDT) | 9 |
| all tune days | 79 | 10000 | 5000 | 77.84% | 29.56% | 7783.68 | 875.99 | 8.76% | 78.1 | 9.80 | 3 | 716 | 85 | ×9 (EVAAUSDT) | 9 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.95 | -807.98 | 231, 7129.23 | 69, -3836.65 | 30.86 | -55.60 | 0.56 | 1917.63 (19.18%) | 43.27 (0.43%) | AINUSDT |
| November 2026 | 160.51 | -443.30 | 202, 5261.04 | 47, -2358.93 | 26.04 | -50.19 | 0.52 | 2316.57 (23.17%) | 1253.18 (12.53%) | AGTUSDT |
| December 1–18 2026 | 275.12 | -265.16 | 126, 3443.07 | 41, -1854.08 | 27.33 | -45.22 | 0.60 | 963.65 (9.64%) | 164.84 (1.65%) | POWERUSDT |
| all tune days | 275.12 | -807.98 | 559, 15833.34 | 157, -8049.66 | 28.32 | -51.27 | 0.55 | 6444.48 (64.44%) | 4282.87 (42.83%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 613 | 0.65 | 8.62 | 0.98 | 0.14 | none | 0.00 | 0.40 | 0.15 | 40.0 | 79160 | 41.6 | 107.43 | 3 |
| November 2026 | 501 | 0.40 | 2.19 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 77545 | 37.4 | 115.85 | 5 |
| December 1–18 2026 | 327 | 1.53 | 11.73 | 1.22 | 1.41 | none | 0.00 | 0.50 | 0.15 | 35.0 | 36189 | 43.9 | 97.19 | 3 |
| all tune days | 1441 | 0.76 | 6.86 | 0.69 | 0.23 | none | 0.00 | 0.50 | 0.15 | 45.0 | 192009 | 40.5 | 108.03 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 30.22 / 34.30 / 37.39; November 2026 25.66 / 26.69 / 29.02; December 1–18 2026 12.39 / 16.71 / 25.46; 

### `edge:42` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 21.39 · v2 mean score 28.16 · lowest block November 2026 (per-block m %/30 d: October 2026 35.50, November 2026 24.25, December 1–18 2026 31.27) · phases 4 · net per 1 000 $ mean open 185071 (guard 189319) · coins traded 80 · netted 0.5 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 34.52% | 33.41% | 3451.88 | 835.98 | 8.36% | 76.6 | 9.73 | 4 | 295 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 28.02% | 28.02% | 2802.02 | 565.88 | 5.66% | 79.6 | 12.94 | 3 | 255 | 39 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 18.52% | 30.87% | 1852.37 | 363.18 | 3.63% | 77.0 | 9.89 | 3 | 165 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 81.06% | 30.78% | 8106.26 | 835.98 | 8.36% | 77.8 | 10.61 | 4 | 715 | 84 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.31 | -759.89 | 226, 7248.68 | 69, -3796.80 | 32.07 | -55.03 | 0.58 | 2079.43 (20.79%) | 201.54 (2.02%) | AINUSDT |
| November 2026 | 161.84 | -323.05 | 203, 5262.33 | 52, -2460.31 | 25.92 | -47.31 | 0.55 | 2259.92 (22.60%) | 1399.92 (14.00%) | PORTALUSDT |
| December 1–18 2026 | 275.94 | -264.67 | 127, 3602.94 | 38, -1750.58 | 28.37 | -46.07 | 0.62 | 1175.80 (11.76%) | 352.66 (3.53%) | POWERUSDT |
| all tune days | 275.94 | -759.89 | 556, 16113.95 | 159, -8007.69 | 28.98 | -50.36 | 0.58 | 6739.27 (67.39%) | 4575.77 (45.76%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 608 | 1.15 | 10.82 | 1.32 | 0.10 | none | 0.00 | 0.40 | 0.15 | 40.0 | 80615 | 42.8 | 113.55 | 3 |
| November 2026 | 517 | 0.39 | 2.27 | 1.16 | 7.02 | none | 0.00 | 0.40 | 0.10 | 40.0 | 69823 | 40.1 | 108.40 | 4 |
| December 1–18 2026 | 326 | 1.84 | 10.14 | 1.23 | 1.21 | none | 0.00 | 0.50 | 0.15 | 35.0 | 40654 | 45.6 | 113.64 | 2 |
| all tune days | 1451 | 1.03 | 7.71 | 1.24 | 2.75 | none | 0.00 | 0.50 | 0.15 | 40.0 | 191080 | 42.4 | 111.73 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.40 / 36.68 / 39.36; November 2026 22.30 / 24.25 / 28.02; December 1–18 2026 14.35 / 18.76 / 27.44; 

### `edge:43` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 14.99 · v2 mean score 22.08 · lowest block November 2026 (per-block m %/30 d: October 2026 32.68, November 2026 17.97, December 1–18 2026 29.64) · phases 4 · net per 1 000 $ mean open 306769 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 31.63% | 30.61% | 3162.91 | 822.04 | 8.22% | 78.5 | 10.93 | 4 | 288 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 17.70% | 17.70% | 1769.58 | 497.66 | 4.98% | 78.1 | 10.95 | 3 | 251 | 38 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.22% | 25.37% | 1521.93 | 261.06 | 2.61% | 71.3 | 11.40 | 3 | 167 | 40 | ×7 (AVAAIUSDT) | 2 |
| all tune days | 79 | 10000 | 5000 | 64.54% | 24.51% | 6454.41 | 822.04 | 8.22% | 76.6 | 10.80 | 4 | 706 | 84 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.09 | -822.04 | 226, 6015.88 | 62, -2852.98 | 26.62 | -46.02 | 0.58 | 2334.74 (23.35%) | 1023.27 (10.23%) | AINUSDT |
| November 2026 | 176.22 | -327.48 | 196, 4094.71 | 55, -2325.14 | 20.89 | -42.28 | 0.49 | 1352.93 (13.53%) | 626.61 (6.27%) | PORTALUSDT |
| December 1–18 2026 | 258.73 | -157.51 | 119, 2795.35 | 48, -1273.43 | 23.49 | -26.53 | 0.89 | 995.83 (9.96%) | 416.71 (4.17%) | POWERUSDT |
| all tune days | 258.73 | -822.04 | 541, 12905.95 | 165, -6451.55 | 23.86 | -39.10 | 0.61 | 5476.77 (54.77%) | 3736.27 (37.36%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 586 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 140084 | 22.6 | 107.95 | 3 |
| November 2026 | 495 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 81419 | 21.7 | 71.50 | 5 |
| December 1–18 2026 | 319 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 65919 | 23.1 | 95.42 | 1 |
| all tune days | 1400 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 288479 | 22.4 | 92.21 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.63 / 33.77 / 36.13; November 2026 16.78 / 17.97 / 22.75; December 1–18 2026 12.14 / 17.78 / 25.17; 

### `edge:44` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 18.49 · v2 mean score 24.53 · lowest block November 2026 (per-block m %/30 d: October 2026 31.19, November 2026 21.50, December 1–18 2026 30.17) · phases 4 · net per 1 000 $ mean open 313264 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 31.08% | 30.08% | 3108.30 | 792.28 | 7.92% | 78.1 | 9.32 | 4 | 306 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 21.93% | 21.93% | 2193.06 | 404.31 | 4.04% | 79.0 | 12.25 | 3 | 252 | 38 | ×9 (EVAAUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.52% | 25.87% | 1552.18 | 341.26 | 3.41% | 71.6 | 9.30 | 3 | 169 | 40 | ×7 (AVAAIUSDT) | 7 |
| all tune days | 79 | 10000 | 5000 | 68.54% | 26.03% | 6853.54 | 792.28 | 7.92% | 76.9 | 9.89 | 4 | 727 | 85 | ×9 (EVAAUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 163.80 | -728.98 | 239, 6349.88 | 67, -3241.58 | 26.57 | -48.38 | 0.55 | 1988.97 (19.89%) | 564.90 (5.65%) | AINUSDT |
| November 2026 | 176.22 | -312.53 | 199, 4358.23 | 53, -2165.17 | 21.90 | -40.85 | 0.54 | 1741.44 (17.41%) | 880.18 (8.80%) | AGTUSDT |
| December 1–18 2026 | 259.55 | -255.35 | 121, 2984.74 | 48, -1432.56 | 24.67 | -29.84 | 0.83 | 1008.40 (10.08%) | 367.08 (3.67%) | POWERUSDT |
| all tune days | 259.55 | -728.98 | 559, 13692.85 | 168, -6839.31 | 24.50 | -40.71 | 0.60 | 5766.08 (57.66%) | 3776.92 (37.77%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 619 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 127143 | 24.4 | 100.43 | 4 |
| November 2026 | 505 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 97970 | 22.4 | 86.85 | 2 |
| December 1–18 2026 | 329 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 63317 | 24.5 | 94.36 | 6 |
| all tune days | 1453 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 289430 | 23.7 | 94.34 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.02 / 32.23 / 42.47; November 2026 19.80 / 21.50 / 25.83; December 1–18 2026 12.27 / 18.10 / 22.53; 

### `edge:45` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 21.16 · v2 mean score 27.12 · lowest block November 2026 (per-block m %/30 d: October 2026 34.09, November 2026 23.87, December 1–18 2026 30.88) · phases 4 · net per 1 000 $ mean open 322222 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.54% | 31.49% | 3253.67 | 744.98 | 7.45% | 78.5 | 10.03 | 4 | 302 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 24.72% | 24.72% | 2472.22 | 438.96 | 4.39% | 80.2 | 12.63 | 3 | 262 | 39 | ×8 (AKEUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.12% | 28.53% | 1712.00 | 298.02 | 2.98% | 75.4 | 10.55 | 2 | 167 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 74.38% | 28.25% | 7437.90 | 744.98 | 7.45% | 78.4 | 10.80 | 4 | 731 | 84 | ×8 (QUSDT) | 6 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 164.88 | -689.42 | 237, 6378.89 | 65, -3125.22 | 26.92 | -48.08 | 0.56 | 2133.51 (21.34%) | 673.97 (6.74%) | AINUSDT |
| November 2026 | 176.22 | -297.59 | 210, 4593.74 | 52, -2121.52 | 21.87 | -40.80 | 0.54 | 2023.48 (20.23%) | 1144.09 (11.44%) | PORTALUSDT |
| December 1–18 2026 | 260.37 | -254.86 | 126, 3113.56 | 41, -1401.56 | 24.71 | -34.18 | 0.72 | 1124.37 (11.24%) | 502.63 (5.03%) | POWERUSDT |
| all tune days | 260.37 | -689.42 | 573, 14086.20 | 158, -6648.30 | 24.58 | -42.08 | 0.58 | 6346.53 (63.47%) | 4311.35 (43.11%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 614 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 131618 | 24.7 | 105.98 | 4 |
| November 2026 | 523 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 106514 | 23.2 | 94.54 | 2 |
| December 1–18 2026 | 328 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 67847 | 25.2 | 104.39 | 2 |
| all tune days | 1465 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 306543 | 24.3 | 101.54 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.54 / 35.23 / 43.98; November 2026 20.95 / 23.87 / 26.37; December 1–18 2026 13.17 / 18.53 / 23.60; 

### `edge:46` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.25 · v2 mean score 25.78 · lowest block November 2026 (per-block m %/30 d: October 2026 36.28, November 2026 23.89, December 1–18 2026 29.71) · phases 4 · net per 1 000 $ mean open 307823 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 37.33% | 36.13% | 3733.10 | 598.93 | 5.99% | 78.4 | 13.88 | 3 | 287 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 23.19% | 23.19% | 2319.29 | 433.57 | 4.34% | 78.8 | 13.61 | 3 | 250 | 38 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.25% | 27.08% | 1625.02 | 288.72 | 2.89% | 74.7 | 11.85 | 3 | 166 | 40 | ×7 (AVAAIUSDT) | 2 |
| all tune days | 79 | 10000 | 5000 | 76.77% | 29.15% | 7677.41 | 598.93 | 5.99% | 77.7 | 13.15 | 3 | 703 | 84 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 170.30 | -598.93 | 225, 6266.95 | 62, -2533.85 | 27.85 | -40.87 | 0.68 | 2635.13 (26.35%) | 1263.80 (12.64%) | QUSDT |
| November 2026 | 177.33 | -284.51 | 197, 4406.25 | 53, -2086.96 | 22.37 | -39.38 | 0.57 | 1845.02 (18.45%) | 1006.05 (10.06%) | AGTUSDT |
| December 1–18 2026 | 251.63 | -161.58 | 124, 2888.88 | 42, -1263.86 | 23.30 | -30.09 | 0.77 | 1082.17 (10.82%) | 507.53 (5.08%) | POWERUSDT |
| all tune days | 251.63 | -598.93 | 546, 13562.09 | 157, -5884.67 | 24.84 | -37.48 | 0.66 | 6529.18 (65.29%) | 4598.58 (45.99%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 585 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 148708 | 25.1 | 127.63 | 2 |
| November 2026 | 493 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 95479 | 24.3 | 94.09 | 5 |
| December 1–18 2026 | 318 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 63132 | 25.7 | 102.20 | 1 |
| all tune days | 1396 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 307834 | 24.9 | 109.99 | 5 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 35.59 / 37.49 / 38.72; November 2026 21.61 / 23.89 / 27.79; December 1–18 2026 11.10 / 17.82 / 21.87; 

### `edge:47` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 16.51 · v2 mean score 23.74 · lowest block November 2026 (per-block m %/30 d: October 2026 30.05, November 2026 19.52, December 1–18 2026 31.68) · phases 4 · net per 1 000 $ mean open 329355 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 30.18% | 29.20% | 3017.68 | 851.34 | 8.51% | 77.1 | 8.81 | 3 | 306 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 19.20% | 19.20% | 1919.69 | 442.31 | 4.42% | 79.1 | 11.30 | 3 | 253 | 38 | ×9 (EVAAUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.10% | 26.84% | 1610.26 | 307.98 | 3.08% | 74.0 | 10.74 | 3 | 169 | 40 | ×7 (AVAAIUSDT) | 7 |
| all tune days | 79 | 10000 | 5000 | 65.48% | 24.86% | 6547.62 | 851.34 | 8.51% | 77.1 | 9.59 | 3 | 728 | 85 | ×9 (EVAAUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.17 | -735.87 | 236, 6214.90 | 70, -3197.22 | 26.33 | -45.67 | 0.58 | 1957.12 (19.57%) | 564.37 (5.64%) | AINUSDT |
| November 2026 | 175.55 | -325.61 | 200, 4227.30 | 53, -2307.61 | 21.14 | -43.54 | 0.49 | 1481.51 (14.82%) | 750.95 (7.51%) | PORTALUSDT |
| December 1–18 2026 | 247.80 | -265.90 | 125, 2962.04 | 44, -1351.78 | 23.70 | -30.72 | 0.77 | 966.81 (9.67%) | 370.19 (3.70%) | POWERUSDT |
| all tune days | 247.80 | -735.87 | 561, 13404.24 | 167, -6856.61 | 23.89 | -41.06 | 0.58 | 5492.90 (54.93%) | 3631.85 (36.32%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 619 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 135007 | 22.4 | 97.50 | 4 |
| November 2026 | 507 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 90594 | 21.2 | 75.73 | 2 |
| December 1–18 2026 | 329 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 71611 | 22.5 | 97.89 | 6 |
| all tune days | 1455 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 298415 | 21.9 | 90.00 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 30.18 / 31.05 / 41.23; November 2026 18.61 / 19.52 / 24.64; December 1–18 2026 12.19 / 19.01 / 23.89; 

### `edge:48` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 14.93 · v2 mean score 22.89 · lowest block November 2026 (per-block m %/30 d: October 2026 31.29, November 2026 19.71, December 1–18 2026 29.64) · phases 4 · net per 1 000 $ mean open 357776 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 28.13% | 27.22% | 2813.07 | 976.64 | 9.77% | 76.1 | 7.87 | 4 | 305 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 18.48% | 18.48% | 1848.19 | 509.78 | 5.10% | 77.2 | 9.71 | 5 | 263 | 39 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.44% | 27.41% | 1644.47 | 266.14 | 2.66% | 73.1 | 11.43 | 2 | 167 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 63.06% | 23.95% | 6305.73 | 976.64 | 9.77% | 75.8 | 8.89 | 5 | 735 | 84 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 131.84 | -885.84 | 232, 6163.05 | 73, -3349.98 | 26.56 | -45.89 | 0.58 | 1834.93 (18.35%) | 448.35 (4.48%) | AINUSDT |
| November 2026 | 170.24 | -338.69 | 203, 4134.87 | 60, -2286.68 | 20.37 | -38.11 | 0.53 | 1454.37 (14.54%) | 754.80 (7.55%) | PORTALUSDT |
| December 1–18 2026 | 245.34 | -266.14 | 122, 2913.91 | 45, -1269.44 | 23.88 | -28.21 | 0.85 | 1024.56 (10.25%) | 468.87 (4.69%) | POWERUSDT |
| all tune days | 245.34 | -885.84 | 557, 13211.83 | 178, -6906.10 | 23.72 | -38.80 | 0.61 | 5347.41 (53.47%) | 3508.13 (35.08%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 617 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 146468 | 19.2 | 91.19 | 4 |
| November 2026 | 525 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 97837 | 18.9 | 70.41 | 4 |
| December 1–18 2026 | 328 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 81937 | 20.1 | 100.27 | 3 |
| all tune days | 1470 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 327009 | 19.3 | 85.79 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 28.13 / 32.34 / 38.00; November 2026 14.63 / 19.71 / 24.21; December 1–18 2026 10.17 / 17.78 / 23.04; 

### `edge:49` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 18.90 · v2 mean score 26.64 · lowest block November 2026 (per-block m %/30 d: October 2026 39.41, November 2026 22.85, December 1–18 2026 29.72) · phases 4 · net per 1 000 $ mean open 130393 (guard 189319) · coins traded 80 · netted 0.4 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 41.34% | 40.00% | 4133.75 | 829.54 | 8.30% | 78.2 | 12.09 | 3 | 289 | 43 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 5000 | 19.10% | 19.10% | 1910.21 | 1039.53 | 10.40% | 75.6 | 6.15 | 4 | 246 | 39 | ×8 (AKEUSDT) | 15 |
| December 1–18 2026 | 18 | 10000 | 5000 | 18.03% | 30.04% | 1802.50 | 469.89 | 4.70% | 77.6 | 9.91 | 3 | 152 | 38 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 78.46% | 29.80% | 7846.46 | 1039.53 | 10.40% | 77.1 | 9.40 | 4 | 687 | 82 | ×8 (QUSDT) | 15 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 253.05 | -616.45 | 226, 7649.73 | 63, -3515.98 | 33.85 | -55.81 | 0.61 | 2871.03 (28.71%) | 1343.76 (13.44%) | QUSDT |
| November 2026 | 327.40 | -523.63 | 186, 5888.83 | 60, -3978.63 | 31.66 | -66.31 | 0.48 | 1261.66 (12.62%) | 502.29 (5.02%) | EVAAUSDT |
| December 1–18 2026 | 263.91 | -438.54 | 118, 3946.45 | 34, -2143.95 | 33.44 | -63.06 | 0.53 | 1122.74 (11.23%) | 565.61 (5.66%) | POWERUSDT |
| all tune days | 327.40 | -616.45 | 530, 17485.02 | 157, -9638.56 | 32.99 | -61.39 | 0.54 | 6588.56 (65.89%) | 4851.54 (48.52%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 588 | 2.55 | 4.04 | 0.68 | 0.85 | none | 0.00 | 0.40 | 0.15 | 40.0 | 60700 | 68.1 | 140.60 | 4 |
| November 2026 | 503 | 3.78 | 9.00 | 0.40 | 0.27 | none | 0.00 | 0.50 | 0.15 | 40.0 | 28969 | 65.9 | 75.95 | 9 |
| December 1–18 2026 | 307 | 4.56 | 19.43 | 0.65 | 0.42 | none | 0.00 | 0.50 | 0.15 | 35.0 | 28421 | 63.4 | 117.43 | 3 |
| all tune days | 1398 | 3.43 | 8.78 | 0.57 | 0.48 | none | 0.00 | 0.50 | 0.15 | 40.0 | 118501 | 66.2 | 112.25 | 9 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 37.25 / 40.72 / 41.34; November 2026 19.10 / 22.85 / 26.05; December 1–18 2026 13.08 / 17.83 / 23.53; 

### `edge:50` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 23.74 · v2 mean score 29.51 · lowest block November 2026 (per-block m %/30 d: October 2026 37.90, November 2026 25.45, December 1–18 2026 31.76) · phases 4 · net per 1 000 $ mean open 129802 (guard 189319) · coins traded 79 · netted 0.7 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 39.77% | 38.48% | 3976.73 | 912.67 | 9.13% | 78.5 | 13.42 | 3 | 284 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 26.25% | 26.25% | 2624.79 | 760.12 | 7.60% | 76.2 | 7.61 | 4 | 244 | 38 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.18% | 28.63% | 1718.08 | 482.52 | 4.83% | 75.7 | 8.70 | 4 | 148 | 39 | ×7 (AVAAIUSDT) | 10 |
| all tune days | 79 | 10000 | 5000 | 83.20% | 31.59% | 8319.61 | 912.67 | 9.13% | 77.1 | 9.97 | 4 | 676 | 79 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 204.96 | -583.40 | 223, 7112.93 | 61, -3136.19 | 31.90 | -51.41 | 0.62 | 3091.38 (30.91%) | 1404.47 (14.04%) | AINUSDT |
| November 2026 | 208.49 | -521.77 | 186, 5591.08 | 58, -2966.29 | 30.06 | -51.14 | 0.59 | 1909.73 (19.10%) | 894.93 (8.95%) | PORTALUSDT |
| December 1–18 2026 | 330.84 | -447.69 | 112, 3767.13 | 36, -2049.05 | 33.64 | -56.92 | 0.59 | 1018.65 (10.19%) | 241.07 (2.41%) | POWERUSDT |
| all tune days | 330.84 | -583.40 | 521, 16471.14 | 155, -8151.53 | 31.61 | -52.59 | 0.60 | 7137.46 (71.37%) | 5340.43 (53.40%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 541 | 4.07 | 10.75 | 0.74 | 0.45 | none | 0.00 | 0.40 | 0.15 | 40.0 | 65671 | 60.6 | 147.01 | 3 |
| November 2026 | 474 | 4.22 | 7.23 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.20 | 40.0 | 40370 | 65.0 | 110.75 | 6 |
| December 1–18 2026 | 288 | 4.17 | 37.51 | 0.69 | 0.42 | none | 0.00 | 0.50 | 0.15 | 35.0 | 27401 | 62.7 | 119.31 | 8 |
| all tune days | 1303 | 4.14 | 15.16 | 0.46 | 0.13 | none | 0.00 | 0.50 | 0.20 | 40.0 | 132606 | 62.7 | 127.70 | 6 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 37.90 / 39.16 / 45.75; November 2026 24.10 / 25.45 / 27.52; December 1–18 2026 17.18 / 19.06 / 26.84; 

### `edge:51` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 21.31 · v2 mean score 30.86 · lowest block November 2026 (per-block m %/30 d: October 2026 39.25, November 2026 23.99, December 1–18 2026 35.04) · phases 4 · net per 1 000 $ mean open 125594 (guard 189319) · coins traded 79 · netted 0.8 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 41.98% | 40.63% | 4198.47 | 1014.46 | 10.14% | 78.7 | 13.27 | 3 | 286 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 23.35% | 23.35% | 2335.25 | 903.91 | 9.04% | 75.3 | 6.50 | 3 | 243 | 38 | ×8 (AKEUSDT) | 14 |
| December 1–18 2026 | 18 | 10000 | 5000 | 20.22% | 33.71% | 2022.32 | 600.98 | 6.01% | 77.3 | 9.40 | 3 | 150 | 39 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 85.56% | 32.49% | 8556.04 | 1014.46 | 10.14% | 77.2 | 9.64 | 3 | 679 | 79 | ×8 (QUSDT) | 14 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 203.32 | -528.87 | 225, 7502.25 | 61, -3303.79 | 33.34 | -54.16 | 0.62 | 3257.63 (32.58%) | 1461.00 (14.61%) | AGTUSDT |
| November 2026 | 209.38 | -516.16 | 183, 5718.71 | 60, -3383.45 | 31.25 | -56.39 | 0.55 | 1603.66 (16.04%) | 694.34 (6.94%) | PORTALUSDT |
| December 1–18 2026 | 332.93 | -493.75 | 116, 4184.28 | 34, -2161.96 | 36.07 | -63.59 | 0.57 | 1351.52 (13.52%) | 509.12 (5.09%) | POWERUSDT |
| all tune days | 332.93 | -528.87 | 524, 17405.24 | 155, -8849.20 | 33.22 | -57.09 | 0.58 | 7461.16 (74.61%) | 5542.50 (55.42%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 539 | 4.27 | 12.86 | 0.74 | 0.42 | none | 0.00 | 0.40 | 0.15 | 40.0 | 65761 | 63.8 | 155.79 | 4 |
| November 2026 | 477 | 4.61 | 9.09 | 0.42 | 5.71 | none | 0.00 | 0.40 | 0.20 | 40.0 | 33415 | 69.9 | 97.91 | 10 |
| December 1–18 2026 | 304 | 4.28 | 40.58 | 0.66 | 0.36 | none | 0.00 | 0.50 | 0.15 | 35.0 | 29564 | 68.4 | 133.05 | 3 |
| all tune days | 1320 | 4.39 | 18.38 | 0.61 | 1.44 | none | 0.00 | 0.50 | 0.20 | 40.0 | 127364 | 67.2 | 129.64 | 10 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 37.00 / 40.56 / 47.99; November 2026 22.08 / 23.99 / 27.43; December 1–18 2026 20.22 / 21.03 / 27.75; 

### `edge:52` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 17.37 · v2 mean score 22.58 · lowest block November 2026 (per-block m %/30 d: October 2026 30.25, November 2026 22.69, December 1–18 2026 25.41) · phases 4 · net per 1 000 $ mean open 183678 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.94% | 31.88% | 3293.93 | 1138.85 | 11.39% | 80.6 | 8.45 | 3 | 294 | 43 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 20.09% | 20.09% | 2009.36 | 800.11 | 8.00% | 75.3 | 8.72 | 3 | 243 | 39 | ×8 (AKEUSDT) | 12 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.29% | 25.48% | 1529.00 | 541.40 | 5.41% | 75.6 | 8.10 | 3 | 156 | 38 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 68.32% | 25.95% | 6832.29 | 1138.85 | 11.39% | 77.6 | 8.34 | 3 | 693 | 82 | ×8 (QUSDT) | 12 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 261.33 | -936.79 | 237, 7150.14 | 57, -3856.22 | 30.17 | -67.65 | 0.45 | 1796.90 (17.97%) | 239.47 (2.39%) | QUSDT |
| November 2026 | 282.31 | -445.17 | 183, 5390.91 | 60, -3381.54 | 29.46 | -56.36 | 0.52 | 1326.98 (13.27%) | 379.68 (3.80%) | AGTUSDT |
| December 1–18 2026 | 244.72 | -442.60 | 118, 3447.68 | 38, -1918.68 | 29.22 | -50.49 | 0.58 | 945.36 (9.45%) | 476.76 (4.77%) | POWERUSDT |
| all tune days | 282.31 | -936.79 | 538, 15988.74 | 155, -9156.44 | 29.72 | -59.07 | 0.50 | 5321.70 (53.22%) | 3634.39 (36.34%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 591 | 0.17 | 1.38 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.15 | 40.0 | 81257 | 40.5 | 111.47 | 4 |
| November 2026 | 495 | 0.61 | 3.57 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.15 | 40.0 | 50190 | 40.0 | 81.19 | 6 |
| December 1–18 2026 | 309 | 2.27 | 19.59 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 35.0 | 37727 | 40.5 | 98.96 | 4 |
| all tune days | 1395 | 0.79 | 6.10 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 40.0 | 169349 | 40.3 | 97.95 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 29.37 / 31.26 / 35.32; November 2026 20.09 / 22.69 / 25.36; December 1–18 2026 9.32 / 15.25 / 22.12; 

### `edge:53` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.90 · v2 mean score 25.80 · lowest block November 2026 (per-block m %/30 d: October 2026 32.27, November 2026 25.59, December 1–18 2026 25.92) · phases 4 · net per 1 000 $ mean open 188344 (guard 189319) · coins traded 79 · netted 0.2 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.01% | 30.97% | 3200.74 | 853.74 | 8.54% | 76.0 | 8.71 | 3 | 287 | 43 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 27.56% | 27.56% | 2756.44 | 596.81 | 5.97% | 81.9 | 12.36 | 3 | 232 | 36 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.91% | 24.84% | 1490.54 | 536.01 | 5.36% | 74.5 | 8.02 | 3 | 161 | 40 | ×7 (AVAAIUSDT) | 9 |
| all tune days | 79 | 10000 | 5000 | 74.48% | 28.28% | 7447.72 | 853.74 | 8.54% | 77.6 | 9.52 | 3 | 680 | 83 | ×9 (EVAAUSDT) | 9 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.95 | -807.98 | 218, 6965.35 | 69, -3764.61 | 31.95 | -54.56 | 0.59 | 1852.58 (18.53%) | -25.20 (-0.25%) | AINUSDT |
| November 2026 | 160.51 | -443.30 | 190, 5016.52 | 42, -2260.07 | 26.40 | -53.81 | 0.49 | 2216.01 (22.16%) | 1192.02 (11.92%) | EVAAUSDT |
| December 1–18 2026 | 275.12 | -265.16 | 120, 3332.92 | 41, -1842.38 | 27.77 | -44.94 | 0.62 | 919.89 (9.20%) | 133.76 (1.34%) | POWERUSDT |
| all tune days | 275.12 | -807.98 | 528, 15314.79 | 152, -7867.06 | 29.01 | -51.76 | 0.56 | 6107.75 (61.08%) | 3974.78 (39.75%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 584 | 0.68 | 8.87 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.15 | 40.0 | 79170 | 40.4 | 109.61 | 3 |
| November 2026 | 474 | 0.42 | 2.31 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 76141 | 36.2 | 116.31 | 5 |
| December 1–18 2026 | 319 | 1.57 | 12.50 | 1.25 | 1.50 | none | 0.00 | 0.50 | 0.15 | 35.0 | 34150 | 43.6 | 93.45 | 3 |
| all tune days | 1377 | 0.80 | 7.17 | 0.29 | 0.30 | none | 0.00 | 0.50 | 0.15 | 45.0 | 188278 | 39.6 | 108.17 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 27.88 / 33.35 / 40.11; November 2026 23.79 / 25.59 / 27.56; December 1–18 2026 10.89 / 15.55 / 23.83; 

### `edge:54` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 20.17 · v2 mean score 26.95 · lowest block November 2026 (per-block m %/30 d: October 2026 34.91, November 2026 23.44, December 1–18 2026 29.40) · phases 4 · net per 1 000 $ mean open 185100 (guard 189319) · coins traded 79 · netted 0.3 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 33.54% | 32.46% | 3353.86 | 802.30 | 8.02% | 76.2 | 9.43 | 3 | 281 | 43 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 26.79% | 26.79% | 2679.36 | 564.55 | 5.65% | 80.0 | 12.28 | 3 | 240 | 38 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.54% | 29.23% | 1754.07 | 373.05 | 3.73% | 76.1 | 9.75 | 3 | 159 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 77.87% | 29.57% | 7787.29 | 802.30 | 8.02% | 77.5 | 10.26 | 3 | 680 | 83 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.31 | -759.89 | 214, 7064.19 | 67, -3710.33 | 33.01 | -55.38 | 0.60 | 2004.84 (20.05%) | 123.64 (1.24%) | AINUSDT |
| November 2026 | 161.84 | -323.05 | 192, 5042.47 | 48, -2363.10 | 26.26 | -49.23 | 0.53 | 2179.89 (21.80%) | 1307.12 (13.07%) | EVAAUSDT |
| December 1–18 2026 | 275.94 | -264.67 | 121, 3492.95 | 38, -1738.88 | 28.87 | -45.76 | 0.63 | 1132.62 (11.33%) | 322.16 (3.22%) | POWERUSDT |
| all tune days | 275.94 | -759.89 | 527, 15599.61 | 153, -7812.31 | 29.60 | -51.06 | 0.58 | 6419.52 (64.20%) | 4281.27 (42.81%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 578 | 1.21 | 11.13 | 0.35 | 0.24 | none | 0.00 | 0.40 | 0.15 | 40.0 | 80802 | 41.5 | 116.05 | 3 |
| November 2026 | 491 | 0.41 | 2.37 | 0.81 | 6.91 | none | 0.00 | 0.40 | 0.10 | 40.0 | 68799 | 38.9 | 109.14 | 4 |
| December 1–18 2026 | 318 | 1.89 | 10.71 | 1.26 | 1.28 | none | 0.00 | 0.50 | 0.15 | 35.0 | 38719 | 45.3 | 110.32 | 1 |
| all tune days | 1387 | 1.08 | 8.02 | 0.72 | 2.77 | none | 0.00 | 0.50 | 0.15 | 40.0 | 188103 | 41.4 | 112.29 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 28.98 / 36.07 / 41.06; November 2026 20.26 / 23.44 / 26.79; December 1–18 2026 12.71 / 17.64 / 25.87; 

### `edge:55` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 12.98 · v2 mean score 20.38 · lowest block November 2026 (per-block m %/30 d: October 2026 30.36, November 2026 16.40, December 1–18 2026 28.08) · phases 4 · net per 1 000 $ mean open 293514 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 29.51% | 28.55% | 2950.56 | 822.04 | 8.22% | 77.9 | 10.29 | 4 | 276 | 42 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 17.22% | 17.22% | 1721.88 | 496.34 | 4.96% | 78.8 | 10.10 | 3 | 236 | 36 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.50% | 24.17% | 1450.36 | 254.12 | 2.54% | 70.0 | 11.27 | 3 | 160 | 40 | ×7 (AVAAIUSDT) | 2 |
| all tune days | 79 | 10000 | 5000 | 61.23% | 23.25% | 6122.80 | 822.04 | 8.22% | 76.3 | 10.28 | 4 | 672 | 82 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.09 | -822.04 | 215, 5773.96 | 61, -2823.40 | 26.86 | -46.29 | 0.58 | 2146.13 (21.46%) | 843.59 (8.44%) | AINUSDT |
| November 2026 | 176.22 | -327.48 | 186, 3895.77 | 50, -2173.89 | 20.94 | -43.48 | 0.48 | 1338.12 (13.38%) | 640.98 (6.41%) | BULLAUSDT |
| December 1–18 2026 | 258.73 | -157.51 | 112, 2707.19 | 48, -1256.83 | 24.17 | -26.18 | 0.92 | 955.38 (9.55%) | 383.24 (3.83%) | POWERUSDT |
| all tune days | 258.73 | -822.04 | 513, 12376.92 | 159, -6254.12 | 24.13 | -39.33 | 0.61 | 5204.94 (52.05%) | 3526.14 (35.26%) | BULLAUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 562 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 134871 | 21.9 | 105.00 | 4 |
| November 2026 | 471 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 82366 | 20.9 | 73.12 | 5 |
| December 1–18 2026 | 311 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 63350 | 22.9 | 93.27 | 1 |
| all tune days | 1344 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 281640 | 21.7 | 91.11 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 29.51 / 31.38 / 35.64; November 2026 14.48 / 16.40 / 21.31; December 1–18 2026 11.29 / 16.85 / 24.22; 

### `edge:56` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 15.54 · v2 mean score 23.32 · lowest block November 2026 (per-block m %/30 d: October 2026 30.73, November 2026 19.27, December 1–18 2026 28.41) · phases 4 · net per 1 000 $ mean open 309321 (guard 189319) · coins traded 79 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 31.39% | 30.38% | 3138.85 | 792.28 | 7.92% | 77.7 | 9.73 | 4 | 291 | 43 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 20.30% | 20.30% | 2029.75 | 402.99 | 4.03% | 79.1 | 11.13 | 3 | 235 | 36 | ×9 (EVAAUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.70% | 24.50% | 1470.04 | 372.48 | 3.72% | 70.4 | 9.07 | 3 | 162 | 40 | ×7 (AVAAIUSDT) | 8 |
| all tune days | 79 | 10000 | 5000 | 66.39% | 25.21% | 6638.63 | 792.28 | 7.92% | 76.5 | 9.79 | 4 | 688 | 83 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 163.80 | -728.98 | 226, 6084.72 | 65, -2945.87 | 26.92 | -45.32 | 0.59 | 2053.83 (20.54%) | 622.70 (6.23%) | AINUSDT |
| November 2026 | 176.22 | -312.53 | 186, 4071.20 | 49, -2041.45 | 21.89 | -41.66 | 0.53 | 1624.69 (16.25%) | 846.16 (8.46%) | BULLAUSDT |
| December 1–18 2026 | 259.55 | -255.35 | 114, 2885.98 | 48, -1415.94 | 25.32 | -29.50 | 0.86 | 960.50 (9.61%) | 326.88 (3.27%) | POWERUSDT |
| all tune days | 259.55 | -728.98 | 526, 13041.90 | 162, -6403.26 | 24.79 | -39.53 | 0.63 | 5584.17 (55.84%) | 3684.28 (36.84%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 589 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 133636 | 23.5 | 106.58 | 4 |
| November 2026 | 478 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 93859 | 21.6 | 84.93 | 2 |
| December 1–18 2026 | 320 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 60512 | 24.3 | 91.88 | 2 |
| all tune days | 1387 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 289085 | 23.0 | 95.73 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 30.89 / 31.76 / 42.54; November 2026 17.00 / 19.27 / 24.45; December 1–18 2026 11.03 / 17.05 / 21.40; 

### `edge:57` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 17.41 · v2 mean score 25.52 · lowest block November 2026 (per-block m %/30 d: October 2026 33.63, November 2026 21.18, December 1–18 2026 29.12) · phases 4 · net per 1 000 $ mean open 319695 (guard 189319) · coins traded 79 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.99% | 31.93% | 3299.06 | 744.98 | 7.45% | 78.3 | 10.48 | 4 | 286 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4000 | 23.13% | 23.13% | 2312.56 | 437.64 | 4.38% | 80.5 | 11.61 | 3 | 246 | 38 | ×8 (AKEUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.29% | 27.15% | 1629.21 | 291.07 | 2.91% | 74.4 | 10.36 | 2 | 160 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 72.41% | 27.50% | 7240.83 | 744.98 | 7.45% | 78.2 | 10.72 | 4 | 692 | 83 | ×8 (QUSDT) | 5 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 164.88 | -689.42 | 224, 6110.74 | 62, -2811.68 | 27.28 | -45.35 | 0.60 | 2203.21 (22.03%) | 736.65 (7.37%) | AINUSDT |
| November 2026 | 176.22 | -297.59 | 198, 4315.46 | 48, -2002.90 | 21.80 | -41.73 | 0.52 | 1874.62 (18.75%) | 1063.50 (10.64%) | EVAAUSDT |
| December 1–18 2026 | 260.37 | -254.86 | 119, 3014.17 | 41, -1384.97 | 25.33 | -33.78 | 0.75 | 1076.75 (10.77%) | 462.71 (4.63%) | POWERUSDT |
| all tune days | 260.37 | -689.42 | 541, 13440.37 | 151, -6199.54 | 24.84 | -41.06 | 0.61 | 6172.45 (61.72%) | 4210.96 (42.11%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 583 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 139475 | 23.7 | 113.18 | 3 |
| November 2026 | 497 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 102944 | 22.5 | 93.06 | 2 |
| December 1–18 2026 | 319 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 65136 | 25.0 | 102.14 | 4 |
| all tune days | 1399 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 307971 | 23.5 | 103.51 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.89 / 34.75 / 43.74; November 2026 17.26 / 21.18 / 24.80; December 1–18 2026 11.74 / 17.47 / 22.34; 

### `edge:58` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 17.04 · v2 mean score 23.98 · lowest block November 2026 (per-block m %/30 d: October 2026 34.42, November 2026 21.80, December 1–18 2026 27.98) · phases 4 · net per 1 000 $ mean open 297944 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 35.53% | 34.39% | 3553.49 | 598.93 | 5.99% | 77.5 | 13.33 | 3 | 276 | 42 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 21.76% | 21.76% | 2176.08 | 432.25 | 4.32% | 79.1 | 12.45 | 3 | 235 | 36 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.55% | 25.92% | 1555.16 | 281.73 | 2.82% | 74.4 | 11.77 | 3 | 160 | 40 | ×7 (AVAAIUSDT) | 2 |
| all tune days | 79 | 10000 | 5000 | 72.85% | 27.66% | 7284.73 | 598.93 | 5.99% | 77.3 | 12.57 | 3 | 671 | 82 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 170.30 | -598.93 | 214, 6063.86 | 62, -2510.37 | 28.34 | -40.49 | 0.70 | 2454.75 (24.55%) | 1101.80 (11.02%) | QUSDT |
| November 2026 | 177.33 | -284.51 | 186, 4161.93 | 49, -1985.84 | 22.38 | -40.53 | 0.55 | 1754.54 (17.55%) | 946.24 (9.46%) | EVAAUSDT |
| December 1–18 2026 | 251.63 | -161.58 | 119, 2805.89 | 41, -1250.73 | 23.58 | -30.51 | 0.77 | 1049.53 (10.50%) | 484.02 (4.84%) | POWERUSDT |
| all tune days | 251.63 | -598.93 | 519, 13031.68 | 152, -5746.94 | 25.11 | -37.81 | 0.66 | 6135.73 (61.36%) | 4372.72 (43.73%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 562 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 145383 | 24.4 | 126.46 | 3 |
| November 2026 | 469 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 92266 | 23.6 | 92.80 | 5 |
| December 1–18 2026 | 311 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 60847 | 25.6 | 100.01 | 1 |
| all tune days | 1342 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 298911 | 24.4 | 108.57 | 5 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.38 / 35.56 / 38.19; November 2026 18.99 / 21.80 / 26.31; December 1–18 2026 10.07 / 16.79 / 20.63; 

### `edge:59` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 14.03 · v2 mean score 22.67 · lowest block November 2026 (per-block m %/30 d: October 2026 29.60, November 2026 17.77, December 1–18 2026 29.88) · phases 4 · net per 1 000 $ mean open 325592 (guard 189319) · coins traded 79 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 30.59% | 29.60% | 3059.15 | 831.85 | 8.32% | 76.6 | 9.26 | 3 | 291 | 43 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 18.52% | 18.52% | 1852.21 | 441.00 | 4.41% | 79.7 | 10.59 | 3 | 236 | 36 | ×9 (EVAAUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.34% | 25.57% | 1534.40 | 328.98 | 3.29% | 72.8 | 10.54 | 3 | 162 | 40 | ×7 (AVAAIUSDT) | 7 |
| all tune days | 79 | 10000 | 5000 | 64.46% | 24.48% | 6445.76 | 831.85 | 8.32% | 76.8 | 9.66 | 3 | 689 | 83 | ×9 (EVAAUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.17 | -735.87 | 223, 5951.92 | 68, -2892.77 | 26.69 | -42.54 | 0.63 | 2030.57 (20.31%) | 630.68 (6.31%) | AINUSDT |
| November 2026 | 175.55 | -325.61 | 188, 4021.28 | 48, -2169.06 | 21.39 | -45.19 | 0.47 | 1473.78 (14.74%) | 727.72 (7.28%) | EVAAUSDT |
| December 1–18 2026 | 247.80 | -265.90 | 118, 2869.55 | 44, -1335.16 | 24.32 | -30.34 | 0.80 | 923.55 (9.24%) | 333.20 (3.33%) | POWERUSDT |
| all tune days | 247.80 | -735.87 | 529, 12842.75 | 160, -6396.98 | 24.28 | -39.98 | 0.61 | 5421.70 (54.22%) | 3589.91 (35.90%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 589 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 142405 | 21.5 | 103.88 | 4 |
| November 2026 | 480 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 90960 | 20.4 | 77.18 | 2 |
| December 1–18 2026 | 320 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 68847 | 22.3 | 95.90 | 6 |
| all tune days | 1389 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 303466 | 21.2 | 92.81 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 29.57 / 30.59 / 41.21; November 2026 15.89 / 17.77 / 23.35; December 1–18 2026 10.80 / 17.93 / 22.77; 

### `edge:60` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 12.20 · v2 mean score 21.48 · lowest block November 2026 (per-block m %/30 d: October 2026 30.61, November 2026 17.92, December 1–18 2026 28.10) · phases 4 · net per 1 000 $ mean open 355398 (guard 189319) · coins traded 79 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 28.76% | 27.83% | 2876.20 | 976.64 | 9.77% | 76.5 | 8.13 | 3 | 289 | 43 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 17.95% | 17.95% | 1794.60 | 508.47 | 5.08% | 78.1 | 9.10 | 5 | 247 | 38 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.84% | 26.41% | 1584.49 | 266.14 | 2.66% | 71.9 | 11.30 | 2 | 160 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 62.55% | 23.75% | 6255.30 | 976.64 | 9.77% | 76.0 | 8.85 | 5 | 696 | 83 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 131.84 | -885.84 | 221, 5900.06 | 68, -3023.85 | 26.70 | -44.47 | 0.60 | 1913.39 (19.13%) | 590.05 (5.90%) | AINUSDT |
| November 2026 | 170.24 | -338.69 | 193, 3925.28 | 54, -2130.68 | 20.34 | -39.46 | 0.52 | 1447.83 (14.48%) | 765.08 (7.65%) | AGTUSDT |
| December 1–18 2026 | 245.34 | -266.14 | 115, 2837.31 | 45, -1252.82 | 24.67 | -27.84 | 0.89 | 988.11 (9.88%) | 435.84 (4.36%) | POWERUSDT |
| all tune days | 245.34 | -885.84 | 529, 12662.65 | 167, -6407.35 | 23.94 | -38.37 | 0.62 | 5329.29 (53.29%) | 3632.10 (36.32%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 586 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 156467 | 18.4 | 98.16 | 4 |
| November 2026 | 499 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 98896 | 18.1 | 71.93 | 4 |
| December 1–18 2026 | 319 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 79735 | 19.9 | 99.34 | 3 |
| all tune days | 1404 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 335727 | 18.6 | 89.11 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 28.35 / 31.64 / 37.70; November 2026 11.56 / 17.92 / 23.00; December 1–18 2026 8.77 / 16.86 / 21.98; 

### `edge:61` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 24.68 · v2 mean score 31.13 · lowest block November 2026 (per-block m %/30 d: October 2026 37.69, November 2026 28.43, December 1–18 2026 37.00) · phases 4 · net per 1 000 $ mean open 121422 (guard 189319) · coins traded 84 · netted 1.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 40.64% | 39.33% | 4064.46 | 969.25 | 9.69% | 78.9 | 10.62 | 3 | 351 | 46 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 5000 | 21.86% | 21.86% | 2185.79 | 1043.82 | 10.44% | 74.3 | 6.44 | 4 | 288 | 39 | ×8 (AKEUSDT) | 15 |
| December 1–18 2026 | 18 | 10000 | 5000 | 23.06% | 38.43% | 2306.05 | 493.98 | 4.94% | 78.0 | 11.54 | 2 | 186 | 39 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 85.56% | 32.49% | 8556.31 | 1043.82 | 10.44% | 77.1 | 9.32 | 4 | 825 | 85 | ×8 (QUSDT) | 15 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 253.05 | -616.45 | 277, 8540.27 | 74, -4475.81 | 30.83 | -60.48 | 0.51 | 2869.01 (28.69%) | 1330.31 (13.30%) | AINUSDT |
| November 2026 | 327.40 | -523.63 | 214, 6705.37 | 74, -4519.58 | 31.33 | -61.08 | 0.51 | 1452.62 (14.53%) | 597.96 (5.98%) | EVAAUSDT |
| December 1–18 2026 | 263.91 | -479.05 | 145, 4566.45 | 41, -2260.39 | 31.49 | -55.13 | 0.57 | 1449.26 (14.49%) | 832.65 (8.33%) | POWERUSDT |
| all tune days | 327.40 | -616.45 | 636, 19812.09 | 189, -11255.78 | 31.15 | -59.55 | 0.52 | 7492.86 (74.93%) | 5518.04 (55.18%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 719 | 2.36 | 4.58 | 1.39 | 0.55 | none | 0.00 | 0.40 | 0.20 | 40.0 | 49708 | 81.8 | 113.06 | 3 |
| November 2026 | 584 | 3.25 | 7.89 | 0.34 | 0.11 | none | 0.00 | 0.50 | 0.20 | 40.0 | 28749 | 76.0 | 74.86 | 9 |
| December 1–18 2026 | 370 | 4.32 | 14.27 | 1.08 | 1.51 | none | 0.00 | 0.50 | 0.15 | 35.0 | 31908 | 72.3 | 124.65 | 1 |
| all tune days | 1673 | 3.11 | 8.04 | 0.96 | 0.12 | none | 0.00 | 0.50 | 0.20 | 40.0 | 110511 | 77.4 | 102.29 | 9 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 35.71 / 38.94 / 47.20; November 2026 21.86 / 28.43 / 29.35; December 1–18 2026 17.79 / 22.20 / 29.86; 

### `edge:62` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 26.32 · v2 mean score 33.09 · lowest block November 2026 (per-block m %/30 d: October 2026 37.48, November 2026 29.08, December 1–18 2026 38.46) · phases 4 · net per 1 000 $ mean open 118673 (guard 189319) · coins traded 83 · netted 1.8 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 41.56% | 40.22% | 4156.34 | 1227.77 | 12.28% | 78.0 | 8.87 | 4 | 364 | 47 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 5000 | 26.13% | 26.13% | 2612.74 | 654.88 | 6.55% | 72.5 | 8.34 | 5 | 306 | 39 | ×8 (AKEUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 5000 | 22.24% | 37.07% | 2223.93 | 740.30 | 7.40% | 77.3 | 9.08 | 3 | 198 | 40 | ×7 (AVAAIUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 89.93% | 34.15% | 8993.01 | 1227.77 | 12.28% | 75.9 | 8.73 | 5 | 868 | 85 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 255.99 | -597.67 | 284, 8744.96 | 80, -4588.62 | 30.79 | -57.36 | 0.54 | 2876.31 (28.76%) | 892.94 (8.93%) | AINUSDT |
| November 2026 | 329.01 | -429.94 | 222, 6908.56 | 84, -4295.82 | 31.12 | -51.14 | 0.61 | 2099.94 (21.00%) | 1304.88 (13.05%) | EVAAUSDT |
| December 1–18 2026 | 265.86 | -487.91 | 153, 4813.00 | 45, -2589.07 | 31.46 | -57.53 | 0.55 | 1317.21 (13.17%) | 597.29 (5.97%) | POWERUSDT |
| all tune days | 329.01 | -597.67 | 659, 20466.52 | 209, -11473.51 | 31.06 | -54.90 | 0.57 | 7569.77 (75.70%) | 5331.58 (53.32%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 744 | 2.96 | 6.36 | 2.15 | 7.19 | none | 0.00 | 0.40 | 0.20 | 40.0 | 47873 | 86.8 | 111.73 | 4 |
| November 2026 | 604 | 3.64 | 10.60 | 0.99 | 1.85 | none | 0.00 | 0.50 | 0.20 | 40.0 | 32586 | 80.2 | 86.51 | 2 |
| December 1–18 2026 | 387 | 4.65 | 14.97 | 1.03 | 1.54 | none | 0.00 | 0.50 | 0.20 | 35.0 | 27902 | 79.7 | 114.93 | 4 |
| all tune days | 1735 | 3.57 | 9.72 | 1.50 | 4.24 | none | 0.00 | 0.50 | 0.20 | 40.0 | 108772 | 82.7 | 103.67 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.57 / 38.73 / 46.92; November 2026 26.13 / 29.08 / 31.66; December 1–18 2026 22.24 / 23.07 / 32.98; 

### `edge:63` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 24.81 · v2 mean score 35.05 · lowest block November 2026 (per-block m %/30 d: October 2026 38.70, November 2026 28.26, December 1–18 2026 41.80) · phases 4 · net per 1 000 $ mean open 113873 (guard 189319) · coins traded 83 · netted 2.6 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 45.43% | 43.97% | 4543.31 | 1018.78 | 10.19% | 78.0 | 10.43 | 3 | 373 | 47 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 5000 | 25.35% | 25.35% | 2534.79 | 857.50 | 8.58% | 71.2 | 7.92 | 4 | 313 | 39 | ×8 (AKEUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 5000 | 23.62% | 39.37% | 2362.32 | 673.35 | 6.73% | 77.7 | 9.84 | 3 | 202 | 40 | ×7 (AVAAIUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 94.40% | 35.85% | 9440.41 | 1018.78 | 10.19% | 75.6 | 9.47 | 4 | 888 | 85 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 259.86 | -536.58 | 291, 8924.92 | 82, -4381.62 | 30.67 | -53.43 | 0.57 | 3261.30 (32.61%) | 1143.65 (11.44%) | AINUSDT |
| November 2026 | 329.66 | -426.22 | 223, 7093.85 | 90, -4559.06 | 31.81 | -50.66 | 0.63 | 1989.44 (19.89%) | 1220.34 (12.20%) | EVAAUSDT |
| December 1–18 2026 | 267.25 | -443.19 | 157, 4865.88 | 45, -2503.56 | 30.99 | -55.63 | 0.56 | 1501.04 (15.01%) | 708.35 (7.08%) | POWERUSDT |
| all tune days | 329.66 | -536.58 | 671, 20884.65 | 217, -11444.24 | 31.12 | -52.74 | 0.59 | 8103.30 (81.03%) | 5839.81 (58.40%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 752 | 3.59 | 11.31 | 3.72 | 6.51 | none | 0.00 | 0.40 | 0.20 | 40.0 | 50745 | 89.5 | 120.83 | 4 |
| November 2026 | 608 | 4.77 | 17.30 | 2.30 | 0.72 | none | 0.00 | 0.50 | 0.20 | 40.0 | 30629 | 82.8 | 83.38 | 4 |
| December 1–18 2026 | 386 | 4.66 | 14.09 | 1.04 | 1.36 | none | 0.00 | 0.50 | 0.20 | 35.0 | 28923 | 81.7 | 122.40 | 4 |
| all tune days | 1746 | 4.24 | 13.62 | 2.63 | 3.67 | none | 0.00 | 0.50 | 0.20 | 40.0 | 110843 | 85.2 | 108.14 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.09 / 39.99 / 49.49; November 2026 24.87 / 28.26 / 31.77; December 1–18 2026 23.62 / 25.08 / 32.76; 

### `edge:64` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 23.08 · v2 mean score 28.00 · lowest block November 2026 (per-block m %/30 d: October 2026 32.75, November 2026 28.80, December 1–18 2026 30.60) · phases 4 · net per 1 000 $ mean open 191591 (guard 189319) · coins traded 84 · netted 0.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 43.28% | 41.88% | 4327.61 | 1243.18 | 12.43% | 77.5 | 10.77 | 4 | 356 | 46 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 27.07% | 27.07% | 2707.41 | 557.93 | 5.58% | 78.6 | 10.25 | 4 | 295 | 39 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 13.57% | 22.62% | 1357.05 | 557.72 | 5.58% | 76.9 | 7.22 | 4 | 182 | 41 | ×10 (POWERUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 83.92% | 31.87% | 8392.07 | 1243.18 | 12.43% | 77.8 | 9.72 | 4 | 833 | 84 | ×10 (POWERUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 147.21 | -858.61 | 276, 7971.99 | 80, -3644.38 | 28.88 | -45.55 | 0.63 | 3248.81 (32.49%) | 1210.25 (12.10%) | AGTUSDT |
| November 2026 | 238.08 | -293.48 | 232, 5822.61 | 63, -3115.20 | 25.10 | -49.45 | 0.51 | 1849.65 (18.50%) | 991.91 (9.92%) | PORTALUSDT |
| December 1–18 2026 | 304.41 | -443.16 | 140, 3535.88 | 42, -2178.83 | 25.26 | -51.88 | 0.49 | 819.00 (8.19%) | 188.31 (1.88%) | POWERUSDT |
| all tune days | 304.41 | -858.61 | 648, 17330.48 | 185, -8938.41 | 26.74 | -48.32 | 0.55 | 6783.49 (67.83%) | 4639.86 (46.40%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 699 | 0.29 | 3.88 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.15 | 40.0 | 99836 | 43.3 | 123.82 | 3 |
| November 2026 | 564 | 0.35 | 2.38 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 65067 | 41.6 | 96.01 | 3 |
| December 1–18 2026 | 360 | 1.67 | 21.19 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 50.0 | 28830 | 47.1 | 75.39 | 3 |
| all tune days | 1623 | 0.62 | 6.20 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 50.0 | 192762 | 43.5 | 103.41 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 29.03 / 33.84 / 43.28; November 2026 23.62 / 28.80 / 33.42; December 1–18 2026 13.57 / 18.36 / 29.24; 

### `edge:65` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 23.89 · v2 mean score 31.15 · lowest block November 2026 (per-block m %/30 d: October 2026 38.33, November 2026 30.76, December 1–18 2026 32.27) · phases 4 · net per 1 000 $ mean open 184561 (guard 189319) · coins traded 83 · netted 0.6 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 41.01% | 39.68% | 4100.72 | 1431.80 | 14.32% | 77.4 | 8.44 | 5 | 368 | 47 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 27.95% | 27.95% | 2795.17 | 648.26 | 6.48% | 75.7 | 10.57 | 4 | 301 | 39 | ×8 (AKEUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 5000 | 19.71% | 32.86% | 1971.43 | 516.04 | 5.16% | 78.3 | 9.11 | 2 | 198 | 40 | ×7 (AVAAIUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 88.67% | 33.67% | 8867.32 | 1431.80 | 14.32% | 77.0 | 9.00 | 5 | 867 | 85 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 261.51 | -905.30 | 285, 8364.99 | 83, -4264.27 | 29.35 | -51.38 | 0.57 | 2648.59 (26.49%) | 766.46 (7.66%) | QUSDT |
| November 2026 | 284.89 | -377.89 | 228, 6554.54 | 73, -3759.37 | 28.75 | -51.50 | 0.56 | 1927.24 (19.27%) | 877.20 (8.77%) | AGTUSDT |
| December 1–18 2026 | 245.55 | -490.42 | 155, 4217.36 | 43, -2245.92 | 27.21 | -52.23 | 0.52 | 1225.89 (12.26%) | 598.67 (5.99%) | POWERUSDT |
| all tune days | 284.89 | -905.30 | 668, 19136.88 | 199, -10269.56 | 28.65 | -51.61 | 0.56 | 7407.17 (74.07%) | 4895.70 (48.96%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 750 | 0.00 | 0.00 | 1.07 | 0.75 | none | 0.00 | 0.40 | 0.15 | 40.0 | 80098 | 51.2 | 109.35 | 3 |
| November 2026 | 604 | 0.50 | 2.57 | 0.33 | 3.18 | none | 0.00 | 0.40 | 0.15 | 40.0 | 57853 | 48.3 | 92.56 | 4 |
| December 1–18 2026 | 390 | 2.31 | 16.48 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 35.0 | 39732 | 49.6 | 101.10 | 3 |
| all tune days | 1744 | 0.69 | 4.47 | 0.57 | 1.35 | none | 0.00 | 0.50 | 0.15 | 40.0 | 178263 | 49.7 | 101.69 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 27.88 / 39.61 / 41.35; November 2026 27.95 / 30.76 / 35.32; December 1–18 2026 14.72 / 19.36 / 30.89; 

### `edge:66` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 22.98 · v2 mean score 32.70 · lowest block November 2026 (per-block m %/30 d: October 2026 40.88, November 2026 27.20, December 1–18 2026 34.71) · phases 4 · net per 1 000 $ mean open 179646 (guard 189319) · coins traded 83 · netted 1.4 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 44.17% | 42.74% | 4416.62 | 1273.19 | 12.73% | 77.4 | 9.31 | 4 | 385 | 47 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 5000 | 26.07% | 26.07% | 2607.30 | 530.67 | 5.31% | 73.9 | 9.83 | 6 | 306 | 39 | ×8 (AKEUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 4500 | 21.07% | 35.12% | 2107.15 | 509.25 | 5.09% | 77.6 | 9.80 | 3 | 205 | 40 | ×7 (AVAAIUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 91.31% | 34.67% | 9131.06 | 1273.19 | 12.73% | 76.2 | 9.38 | 6 | 896 | 85 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 261.88 | -835.06 | 298, 8545.25 | 87, -4128.63 | 28.68 | -47.46 | 0.60 | 2826.96 (28.27%) | 852.75 (8.53%) | QUSDT |
| November 2026 | 286.03 | -374.18 | 226, 6559.38 | 80, -3952.08 | 29.02 | -49.40 | 0.59 | 2029.83 (20.30%) | 983.05 (9.83%) | EVAAUSDT |
| December 1–18 2026 | 246.11 | -483.70 | 159, 4256.77 | 46, -2149.63 | 26.77 | -46.73 | 0.57 | 1350.40 (13.50%) | 699.89 (7.00%) | POWERUSDT |
| all tune days | 286.03 | -835.06 | 683, 19361.39 | 213, -10230.33 | 28.35 | -48.03 | 0.59 | 7532.70 (75.33%) | 5366.70 (53.67%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 759 | 0.00 | 0.00 | 2.11 | 6.91 | none | 0.00 | 0.40 | 0.15 | 40.0 | 83690 | 52.8 | 116.38 | 3 |
| November 2026 | 613 | 0.82 | 4.40 | 1.31 | 3.80 | none | 0.00 | 0.50 | 0.15 | 40.0 | 52909 | 49.3 | 85.07 | 4 |
| December 1–18 2026 | 391 | 2.30 | 15.42 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.15 | 35.0 | 41983 | 50.2 | 107.78 | 3 |
| all tune days | 1763 | 0.79 | 4.81 | 1.36 | 4.43 | none | 0.00 | 0.50 | 0.15 | 40.0 | 179540 | 50.9 | 103.59 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.50 / 42.25 / 44.98; November 2026 25.88 / 27.20 / 34.92; December 1–18 2026 15.90 / 20.83 / 31.86; 

### `edge:67` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 17.16 · v2 mean score 24.14 · lowest block November 2026 (per-block m %/30 d: October 2026 35.82, November 2026 20.94, December 1–18 2026 31.18) · phases 4 · net per 1 000 $ mean open 292298 (guard 189319) · coins traded 84 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 36.22% | 35.05% | 3621.74 | 887.49 | 8.87% | 78.2 | 11.26 | 4 | 344 | 45 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 22.27% | 22.27% | 2227.07 | 310.64 | 3.11% | 76.6 | 14.68 | 3 | 291 | 38 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.33% | 27.21% | 1632.83 | 338.73 | 3.39% | 69.8 | 9.49 | 3 | 202 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 74.82% | 28.41% | 7481.64 | 887.49 | 8.87% | 75.6 | 11.18 | 4 | 837 | 86 | ×9 (EVAAUSDT) | 4 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.09 | -822.04 | 269, 6986.83 | 75, -3365.09 | 25.97 | -44.87 | 0.58 | 2669.21 (26.69%) | 1526.45 (15.26%) | AINUSDT |
| November 2026 | 172.44 | -280.71 | 223, 4763.24 | 68, -2536.16 | 21.36 | -37.30 | 0.57 | 1760.42 (17.60%) | 1091.79 (10.92%) | PORTALUSDT |
| December 1–18 2026 | 258.73 | -245.51 | 141, 3356.41 | 61, -1723.59 | 23.80 | -28.26 | 0.84 | 1061.13 (10.61%) | 300.90 (3.01%) | POWERUSDT |
| all tune days | 258.73 | -822.04 | 633, 15106.48 | 204, -7624.85 | 23.86 | -37.38 | 0.64 | 6472.63 (64.73%) | 4608.65 (46.09%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 707 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 138553 | 26.1 | 102.45 | 3 |
| November 2026 | 590 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 88485 | 25.2 | 75.49 | 1 |
| December 1–18 2026 | 380 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 59882 | 27.3 | 85.94 | 2 |
| all tune days | 1677 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 287445 | 26.0 | 89.23 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 36.22 / 37.01 / 39.32; November 2026 19.20 / 20.94 / 26.77; December 1–18 2026 13.63 / 18.71 / 28.86; 

### `edge:68` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 20.04 · v2 mean score 27.48 · lowest block November 2026 (per-block m %/30 d: October 2026 35.67, November 2026 24.18, December 1–18 2026 30.85) · phases 4 · net per 1 000 $ mean open 298609 (guard 189319) · coins traded 83 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 35.77% | 34.62% | 3577.34 | 841.29 | 8.41% | 77.8 | 9.83 | 4 | 361 | 46 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 25.79% | 25.79% | 2578.95 | 295.87 | 2.96% | 77.4 | 16.45 | 3 | 292 | 38 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.35% | 27.25% | 1634.89 | 513.09 | 5.13% | 71.2 | 7.78 | 3 | 208 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 77.91% | 29.59% | 7791.18 | 841.29 | 8.41% | 76.1 | 10.21 | 4 | 861 | 87 | ×9 (EVAAUSDT) | 5 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 163.80 | -728.98 | 281, 7265.79 | 80, -3688.45 | 25.86 | -46.11 | 0.56 | 2303.36 (23.03%) | 1000.29 (10.00%) | AINUSDT |
| November 2026 | 172.85 | -267.13 | 226, 5010.85 | 66, -2431.90 | 22.17 | -36.85 | 0.60 | 2081.63 (20.82%) | 1228.09 (12.28%) | PORTALUSDT |
| December 1–18 2026 | 259.55 | -244.36 | 148, 3592.12 | 60, -1957.23 | 24.27 | -32.62 | 0.74 | 1007.16 (10.07%) | 223.25 (2.23%) | LYNUSDT |
| all tune days | 259.55 | -728.98 | 655, 15868.76 | 206, -8077.58 | 24.23 | -39.21 | 0.62 | 6574.12 (65.74%) | 4455.66 (44.56%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 736 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 127854 | 28.0 | 97.21 | 3 |
| November 2026 | 598 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 100057 | 25.8 | 86.25 | 1 |
| December 1–18 2026 | 394 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 56324 | 29.0 | 82.99 | 2 |
| all tune days | 1728 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 284547 | 27.4 | 90.18 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.82 / 36.86 / 45.60; November 2026 22.03 / 24.18 / 30.31; December 1–18 2026 13.27 / 18.51 / 26.20; 

### `edge:69` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 22.95 · v2 mean score 29.59 · lowest block November 2026 (per-block m %/30 d: October 2026 38.20, November 2026 28.11, December 1–18 2026 31.07) · phases 4 · net per 1 000 $ mean open 310713 (guard 189319) · coins traded 83 · netted 0.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 36.92% | 35.73% | 3691.94 | 772.24 | 7.72% | 77.7 | 10.61 | 5 | 359 | 46 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 30.51% | 30.51% | 3051.34 | 298.06 | 2.98% | 79.1 | 17.71 | 4 | 302 | 39 | ×8 (AKEUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.07% | 28.46% | 1707.37 | 441.26 | 4.41% | 73.4 | 8.52 | 3 | 203 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 84.51% | 32.09% | 8450.64 | 772.24 | 7.72% | 77.2 | 11.40 | 5 | 864 | 86 | ×8 (QUSDT) | 5 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 164.88 | -689.42 | 279, 7306.31 | 80, -3614.37 | 26.19 | -45.18 | 0.58 | 2392.24 (23.92%) | 1081.59 (10.82%) | AINUSDT |
| November 2026 | 163.60 | -284.31 | 239, 5365.81 | 63, -2314.47 | 22.45 | -36.74 | 0.61 | 2550.50 (25.51%) | 1671.17 (16.71%) | PORTALUSDT |
| December 1–18 2026 | 260.37 | -240.62 | 149, 3650.92 | 54, -1943.55 | 24.50 | -35.99 | 0.68 | 1077.12 (10.77%) | 312.67 (3.13%) | POWERUSDT |
| all tune days | 260.37 | -689.42 | 667, 16323.04 | 197, -7872.40 | 24.47 | -39.96 | 0.61 | 7170.78 (71.71%) | 5042.22 (50.42%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 737 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 129311 | 28.6 | 100.19 | 3 |
| November 2026 | 616 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 116779 | 26.1 | 99.07 | 1 |
| December 1–18 2026 | 386 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 57401 | 29.7 | 88.46 | 3 |
| all tune days | 1739 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 302856 | 27.9 | 97.19 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 35.41 / 39.47 / 47.98; November 2026 23.81 / 28.11 / 30.73; December 1–18 2026 13.48 / 18.64 / 26.96; 

### `edge:70` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 21.72 · v2 mean score 28.95 · lowest block November 2026 (per-block m %/30 d: October 2026 40.06, November 2026 29.07, December 1–18 2026 31.71) · phases 4 · net per 1 000 $ mean open 303918 (guard 189319) · coins traded 84 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 41.52% | 40.18% | 4151.85 | 635.42 | 6.35% | 76.9 | 14.38 | 3 | 342 | 45 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 30.43% | 30.43% | 3042.61 | 295.93 | 2.96% | 78.6 | 17.43 | 3 | 290 | 38 | ×9 (EVAAUSDT) | 2 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.17% | 28.62% | 1716.95 | 408.67 | 4.09% | 74.1 | 9.81 | 3 | 201 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 89.11% | 33.84% | 8911.41 | 635.42 | 6.35% | 76.8 | 13.74 | 3 | 833 | 86 | ×9 (EVAAUSDT) | 4 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 170.30 | -598.93 | 263, 7175.95 | 79, -3024.10 | 27.28 | -38.28 | 0.71 | 3130.13 (31.30%) | 1664.15 (16.64%) | AINUSDT |
| November 2026 | 177.33 | -277.51 | 228, 5169.75 | 62, -2127.14 | 22.67 | -34.31 | 0.66 | 2519.88 (25.20%) | 1606.09 (16.06%) | PORTALUSDT |
| December 1–18 2026 | 251.63 | -235.31 | 149, 3472.86 | 52, -1755.91 | 23.31 | -33.77 | 0.69 | 1104.71 (11.05%) | 378.27 (3.78%) | POWERUSDT |
| all tune days | 251.63 | -598.93 | 640, 15818.56 | 193, -6907.15 | 24.72 | -35.79 | 0.69 | 7738.85 (77.39%) | 5752.29 (57.52%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 705 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 141809 | 29.3 | 117.78 | 2 |
| November 2026 | 588 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 109482 | 27.8 | 103.49 | 1 |
| December 1–18 2026 | 379 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 56500 | 30.4 | 90.60 | 2 |
| all tune days | 1672 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 307648 | 29.0 | 106.60 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 39.91 / 41.40 / 42.41; November 2026 26.24 / 29.07 / 33.51; December 1–18 2026 12.38 / 19.03 / 26.25; 

### `edge:71` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 18.61 · v2 mean score 26.81 · lowest block November 2026 (per-block m %/30 d: October 2026 33.95, November 2026 22.44, December 1–18 2026 33.11) · phases 4 · net per 1 000 $ mean open 319481 (guard 189319) · coins traded 83 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 34.88% | 33.76% | 3488.12 | 875.71 | 8.76% | 77.1 | 9.42 | 4 | 363 | 46 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 22.90% | 22.90% | 2289.91 | 320.71 | 3.21% | 76.8 | 14.05 | 3 | 293 | 38 | ×9 (EVAAUSDT) | 3 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.70% | 29.50% | 1769.84 | 366.94 | 3.67% | 73.1 | 9.48 | 3 | 208 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 75.48% | 28.66% | 7547.87 | 875.71 | 8.76% | 76.0 | 10.07 | 4 | 864 | 87 | ×9 (EVAAUSDT) | 5 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.17 | -735.87 | 280, 7161.18 | 83, -3673.05 | 25.58 | -44.25 | 0.58 | 2300.13 (23.00%) | 1013.54 (10.14%) | AINUSDT |
| November 2026 | 166.66 | -276.32 | 225, 4824.87 | 68, -2534.96 | 21.44 | -37.28 | 0.58 | 1805.80 (18.06%) | 1131.07 (11.31%) | PORTALUSDT |
| December 1–18 2026 | 247.80 | -251.37 | 152, 3552.88 | 56, -1783.04 | 23.37 | -31.84 | 0.73 | 1091.50 (10.91%) | 297.97 (2.98%) | POWERUSDT |
| all tune days | 247.80 | -735.87 | 657, 15538.92 | 207, -7991.06 | 23.65 | -38.60 | 0.61 | 6392.07 (63.92%) | 4506.72 (45.07%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 738 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 135830 | 25.7 | 94.53 | 3 |
| November 2026 | 600 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 94017 | 24.4 | 76.33 | 1 |
| December 1–18 2026 | 394 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 66549 | 26.6 | 89.84 | 4 |
| all tune days | 1732 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 297327 | 25.4 | 87.16 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.20 / 35.08 / 45.75; November 2026 21.64 / 22.44 / 29.28; December 1–18 2026 13.59 / 19.87 / 27.74; 

### `edge:72` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 17.08 · v2 mean score 24.74 · lowest block November 2026 (per-block m %/30 d: October 2026 34.41, November 2026 22.72, December 1–18 2026 29.78) · phases 4 · net per 1 000 $ mean open 349703 (guard 189319) · coins traded 83 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.29% | 31.25% | 3228.85 | 990.44 | 9.90% | 76.1 | 8.72 | 5 | 364 | 46 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 4000 | 23.38% | 23.38% | 2338.36 | 347.68 | 3.48% | 76.2 | 13.77 | 5 | 303 | 39 | ×8 (AKEUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.68% | 27.80% | 1667.87 | 402.26 | 4.02% | 70.6 | 9.03 | 3 | 204 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 72.35% | 27.47% | 7235.08 | 990.44 | 9.90% | 74.9 | 9.65 | 5 | 871 | 86 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 132.01 | -885.84 | 277, 7089.68 | 87, -3860.83 | 25.59 | -44.38 | 0.58 | 2154.24 (21.54%) | 796.22 (7.96%) | AINUSDT |
| November 2026 | 149.37 | -293.10 | 231, 4799.22 | 72, -2460.86 | 20.78 | -34.18 | 0.61 | 1887.15 (18.87%) | 1268.00 (12.68%) | PORTALUSDT |
| December 1–18 2026 | 245.34 | -251.71 | 144, 3409.28 | 60, -1741.41 | 23.68 | -29.02 | 0.82 | 1053.50 (10.54%) | 314.34 (3.14%) | POWERUSDT |
| all tune days | 245.34 | -885.84 | 652, 15298.18 | 219, -8063.10 | 23.46 | -36.82 | 0.64 | 6197.98 (61.98%) | 4403.01 (44.03%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 744 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 146519 | 22.0 | 86.80 | 4 |
| November 2026 | 618 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 109905 | 21.3 | 75.68 | 1 |
| December 1–18 2026 | 387 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 70885 | 23.5 | 86.20 | 3 |
| all tune days | 1749 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 327555 | 22.1 | 82.73 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.29 / 35.55 / 43.76; November 2026 17.52 / 22.72 / 28.80; December 1–18 2026 11.42 / 17.87 / 26.05; 

### `edge:73` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 20.86 · v2 mean score 27.05 · lowest block November 2026 (per-block m %/30 d: October 2026 38.12, November 2026 24.86, December 1–18 2026 35.32) · phases 4 · net per 1 000 $ mean open 121781 (guard 189319) · coins traded 82 · netted 0.7 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 38.81% | 37.56% | 3881.12 | 829.77 | 8.30% | 78.7 | 10.78 | 3 | 329 | 45 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 5000 | 21.39% | 21.39% | 2139.20 | 889.50 | 8.90% | 76.2 | 6.66 | 4 | 269 | 39 | ×8 (AKEUSDT) | 15 |
| December 1–18 2026 | 18 | 10000 | 5000 | 22.51% | 37.51% | 2250.74 | 479.05 | 4.79% | 79.4 | 11.51 | 2 | 175 | 39 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 82.71% | 31.41% | 8271.05 | 889.50 | 8.90% | 78.0 | 9.47 | 4 | 773 | 84 | ×8 (QUSDT) | 15 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 253.05 | -616.45 | 259, 8062.11 | 70, -4180.99 | 31.13 | -59.73 | 0.52 | 2783.95 (27.84%) | 1226.87 (12.27%) | AINUSDT |
| November 2026 | 327.40 | -415.52 | 205, 6278.43 | 64, -4139.24 | 30.63 | -64.68 | 0.47 | 1404.52 (14.05%) | 629.54 (6.30%) | EVAAUSDT |
| December 1–18 2026 | 263.91 | -479.05 | 139, 4430.87 | 36, -2180.13 | 31.88 | -60.56 | 0.53 | 1390.78 (13.91%) | 774.17 (7.74%) | POWERUSDT |
| all tune days | 327.40 | -616.45 | 603, 18771.41 | 170, -10500.36 | 31.13 | -61.77 | 0.50 | 7248.84 (72.49%) | 5383.55 (53.84%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 668 | 2.54 | 4.36 | 1.20 | 0.28 | none | 0.00 | 0.40 | 0.15 | 40.0 | 51126 | 75.9 | 116.20 | 4 |
| November 2026 | 544 | 3.49 | 8.06 | 0.37 | 0.25 | none | 0.00 | 0.50 | 0.20 | 40.0 | 30295 | 70.6 | 78.65 | 9 |
| December 1–18 2026 | 351 | 4.27 | 15.05 | 1.14 | 1.51 | none | 0.00 | 0.50 | 0.15 | 35.0 | 32875 | 68.5 | 128.25 | 1 |
| all tune days | 1563 | 3.26 | 8.22 | 0.90 | 0.22 | none | 0.00 | 0.50 | 0.20 | 40.0 | 114553 | 72.2 | 105.84 | 9 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.36 / 39.39 / 41.36; November 2026 21.39 / 24.86 / 29.40; December 1–18 2026 16.65 / 21.19 / 28.81; 

### `edge:74` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 23.92 · v2 mean score 29.62 · lowest block November 2026 (per-block m %/30 d: October 2026 37.19, November 2026 26.98, December 1–18 2026 36.38) · phases 4 · net per 1 000 $ mean open 121904 (guard 189319) · coins traded 81 · netted 1.3 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 39.61% | 38.33% | 3960.73 | 1068.18 | 10.68% | 78.4 | 9.03 | 4 | 342 | 46 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 5000 | 26.21% | 26.21% | 2621.33 | 582.29 | 5.82% | 74.6 | 8.66 | 5 | 283 | 38 | ×8 (AKEUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 21.81% | 36.35% | 2180.95 | 730.83 | 7.31% | 79.9 | 9.03 | 2 | 184 | 40 | ×7 (AVAAIUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 87.63% | 33.28% | 8763.01 | 1068.18 | 10.68% | 77.4 | 8.91 | 5 | 809 | 83 | ×8 (QUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 255.99 | -597.67 | 268, 8300.99 | 74, -4340.26 | 30.97 | -58.65 | 0.53 | 2770.51 (27.71%) | 888.20 (8.88%) | QUSDT |
| November 2026 | 329.01 | -411.51 | 211, 6509.03 | 72, -3887.69 | 30.85 | -54.00 | 0.57 | 2086.28 (20.86%) | 1302.21 (13.02%) | EVAAUSDT |
| December 1–18 2026 | 265.86 | -487.91 | 147, 4696.73 | 37, -2515.78 | 31.95 | -67.99 | 0.47 | 1279.75 (12.80%) | 559.83 (5.60%) | POWERUSDT |
| all tune days | 329.01 | -597.67 | 626, 19506.75 | 183, -10743.73 | 31.16 | -58.71 | 0.53 | 7489.84 (74.90%) | 5351.50 (53.51%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 695 | 3.17 | 6.24 | 2.01 | 7.83 | none | 0.00 | 0.40 | 0.20 | 40.0 | 49058 | 80.7 | 113.98 | 4 |
| November 2026 | 562 | 3.91 | 10.56 | 1.07 | 1.33 | none | 0.00 | 0.50 | 0.20 | 40.0 | 35392 | 74.1 | 93.29 | 2 |
| December 1–18 2026 | 367 | 4.63 | 15.71 | 1.09 | 1.53 | none | 0.00 | 0.50 | 0.20 | 35.0 | 28632 | 76.2 | 118.85 | 4 |
| all tune days | 1624 | 3.76 | 9.89 | 1.48 | 4.32 | none | 0.00 | 0.50 | 0.20 | 40.0 | 113564 | 77.2 | 107.92 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.44 / 38.43 / 41.68; November 2026 25.74 / 26.98 / 31.85; December 1–18 2026 21.64 / 21.83 / 31.79; 

### `edge:75` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 22.04 · v2 mean score 31.22 · lowest block November 2026 (per-block m %/30 d: October 2026 38.64, November 2026 25.51, December 1–18 2026 40.66) · phases 4 · net per 1 000 $ mean open 119039 (guard 189319) · coins traded 81 · netted 2.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 43.38% | 41.98% | 4338.24 | 965.31 | 9.65% | 78.4 | 10.06 | 3 | 347 | 46 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 5000 | 24.67% | 24.67% | 2467.47 | 730.90 | 7.31% | 73.2 | 7.89 | 5 | 287 | 38 | ×8 (AKEUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 5000 | 23.41% | 39.01% | 2340.53 | 664.93 | 6.65% | 79.9 | 9.86 | 2 | 189 | 40 | ×7 (AVAAIUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 91.46% | 34.73% | 9146.24 | 965.31 | 9.65% | 76.9 | 9.31 | 5 | 823 | 83 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 259.86 | -536.58 | 272, 8485.07 | 75, -4146.84 | 31.20 | -55.29 | 0.56 | 3066.87 (30.67%) | 1059.70 (10.60%) | QUSDT |
| November 2026 | 329.66 | -371.02 | 210, 6688.44 | 77, -4220.97 | 31.85 | -54.82 | 0.58 | 1905.78 (19.06%) | 1194.76 (11.95%) | EVAAUSDT |
| December 1–18 2026 | 267.25 | -443.19 | 151, 4780.29 | 38, -2439.76 | 31.66 | -64.20 | 0.49 | 1467.08 (14.67%) | 674.39 (6.74%) | POWERUSDT |
| all tune days | 329.66 | -536.58 | 633, 19953.80 | 190, -10807.56 | 31.52 | -56.88 | 0.55 | 7847.33 (78.47%) | 5606.84 (56.07%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 702 | 3.99 | 11.00 | 3.42 | 6.41 | none | 0.00 | 0.40 | 0.20 | 40.0 | 52066 | 83.3 | 123.60 | 4 |
| November 2026 | 565 | 5.13 | 17.78 | 1.77 | 0.84 | none | 0.00 | 0.50 | 0.20 | 40.0 | 31799 | 77.6 | 87.34 | 4 |
| December 1–18 2026 | 367 | 4.63 | 14.64 | 1.09 | 1.33 | none | 0.00 | 0.50 | 0.20 | 35.0 | 29929 | 78.2 | 127.55 | 4 |
| all tune days | 1634 | 4.53 | 13.76 | 2.33 | 3.60 | none | 0.00 | 0.50 | 0.20 | 40.0 | 114354 | 80.0 | 111.95 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 30.10 / 39.93 / 43.38; November 2026 23.98 / 25.51 / 30.93; December 1–18 2026 23.41 / 24.40 / 32.61; 

### `edge:76` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 18.87 · v2 mean score 24.08 · lowest block November 2026 (per-block m %/30 d: October 2026 30.41, November 2026 26.26, December 1–18 2026 28.36) · phases 4 · net per 1 000 $ mean open 182971 (guard 189319) · coins traded 82 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 31.18% | 30.17% | 3117.94 | 949.87 | 9.50% | 76.0 | 8.27 | 3 | 312 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 28.48% | 28.48% | 2847.97 | 468.37 | 4.68% | 77.9 | 15.09 | 4 | 271 | 38 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.87% | 24.78% | 1486.68 | 608.75 | 6.09% | 75.9 | 8.51 | 3 | 187 | 40 | ×7 (AVAAIUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 74.53% | 28.30% | 7452.59 | 949.87 | 9.50% | 76.6 | 9.82 | 4 | 770 | 84 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.90 | -858.29 | 237, 7253.09 | 75, -4135.14 | 30.60 | -55.14 | 0.56 | 1918.34 (19.18%) | 215.66 (2.16%) | QUSDT |
| November 2026 | 158.74 | -293.48 | 211, 5284.11 | 60, -2436.14 | 25.04 | -40.60 | 0.62 | 2288.08 (22.88%) | 1354.34 (13.54%) | AGTUSDT |
| December 1–18 2026 | 274.03 | -263.21 | 142, 3593.42 | 45, -2106.74 | 25.31 | -46.82 | 0.54 | 808.86 (8.09%) | 194.45 (1.94%) | POWERUSDT |
| all tune days | 274.03 | -858.29 | 590, 16130.61 | 180, -8678.02 | 27.34 | -48.21 | 0.57 | 6233.44 (62.33%) | 4385.28 (43.85%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 638 | 0.31 | 5.37 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.15 | 40.0 | 74158 | 42.0 | 97.74 | 2 |
| November 2026 | 544 | 0.37 | 2.23 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 73742 | 38.6 | 104.70 | 5 |
| December 1–18 2026 | 358 | 1.40 | 12.53 | 0.56 | 0.39 | none | 0.00 | 0.50 | 0.15 | 35.0 | 32303 | 46.0 | 83.05 | 3 |
| all tune days | 1540 | 0.58 | 5.60 | 0.13 | 0.08 | none | 0.00 | 0.50 | 0.15 | 45.0 | 178930 | 41.7 | 96.79 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 30.92 / 31.43 / 38.93; November 2026 22.57 / 26.26 / 30.42; December 1–18 2026 12.20 / 17.02 / 27.47; 

### `edge:77` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 24.97 · v2 mean score 28.18 · lowest block November 2026 (per-block m %/30 d: October 2026 35.34, November 2026 29.70, December 1–18 2026 30.29) · phases 4 · net per 1 000 $ mean open 189482 (guard 189319) · coins traded 81 · netted 0.5 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 33.72% | 32.63% | 3372.04 | 950.29 | 9.50% | 75.6 | 8.32 | 3 | 328 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 31.94% | 31.94% | 3194.06 | 471.44 | 4.71% | 80.4 | 15.78 | 4 | 271 | 38 | ×9 (EVAAUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.91% | 28.18% | 1690.53 | 436.05 | 4.36% | 77.6 | 8.91 | 3 | 192 | 40 | ×7 (AVAAIUSDT) | 7 |
| all tune days | 79 | 10000 | 5000 | 82.57% | 31.35% | 8256.62 | 950.29 | 9.50% | 77.7 | 10.11 | 4 | 791 | 85 | ×9 (EVAAUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.95 | -807.98 | 248, 7545.35 | 80, -4173.31 | 30.42 | -52.17 | 0.58 | 1919.36 (19.19%) | -0.43 (-0.00%) | AINUSDT |
| November 2026 | 160.51 | -326.66 | 218, 5568.43 | 53, -2374.37 | 25.54 | -44.80 | 0.57 | 2602.79 (26.03%) | 1538.06 (15.38%) | AGTUSDT |
| December 1–18 2026 | 275.12 | -266.82 | 149, 3869.99 | 43, -2179.45 | 25.97 | -50.68 | 0.51 | 1019.73 (10.20%) | 310.86 (3.11%) | POWERUSDT |
| all tune days | 275.12 | -807.98 | 615, 16983.77 | 176, -8727.14 | 27.62 | -49.59 | 0.56 | 6885.36 (68.85%) | 4698.44 (46.98%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 668 | 0.75 | 9.75 | 0.90 | 0.14 | none | 0.00 | 0.40 | 0.15 | 40.0 | 75183 | 44.9 | 100.96 | 2 |
| November 2026 | 551 | 0.36 | 1.99 | 1.09 | 1.48 | none | 0.00 | 0.45 | 0.15 | 45.0 | 80325 | 39.8 | 115.94 | 4 |
| December 1–18 2026 | 372 | 1.34 | 11.02 | 1.08 | 1.33 | none | 0.00 | 0.50 | 0.15 | 35.0 | 34749 | 48.7 | 90.89 | 6 |
| all tune days | 1591 | 0.75 | 7.01 | 1.01 | 0.36 | none | 0.00 | 0.50 | 0.15 | 45.0 | 188573 | 43.8 | 103.79 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 29.64 / 36.52 / 39.80; November 2026 27.28 / 29.70 / 32.79; December 1–18 2026 13.79 / 18.18 / 29.34; 

### `edge:78` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 23.44 · v2 mean score 30.00 · lowest block November 2026 (per-block m %/30 d: October 2026 37.59, November 2026 27.37, December 1–18 2026 33.55) · phases 4 · net per 1 000 $ mean open 188238 (guard 189319) · coins traded 81 · netted 1.3 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 35.33% | 34.19% | 3532.57 | 909.28 | 9.09% | 74.3 | 9.00 | 4 | 327 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 32.34% | 32.34% | 3234.15 | 407.51 | 4.08% | 79.6 | 16.45 | 4 | 280 | 39 | ×8 (AKEUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 19.20% | 32.01% | 1920.32 | 358.80 | 3.59% | 78.3 | 10.37 | 3 | 189 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 86.87% | 32.99% | 8687.03 | 909.28 | 9.09% | 77.1 | 10.96 | 4 | 796 | 84 | ×8 (QUSDT) | 6 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.31 | -759.89 | 243, 7718.70 | 84, -4186.14 | 31.76 | -49.83 | 0.64 | 2056.50 (20.56%) | 174.86 (1.75%) | AINUSDT |
| November 2026 | 161.84 | -317.47 | 223, 5675.06 | 57, -2440.91 | 25.45 | -42.82 | 0.59 | 2683.75 (26.84%) | 1719.53 (17.20%) | PORTALUSDT |
| December 1–18 2026 | 275.94 | -263.82 | 148, 3991.96 | 41, -2071.64 | 26.97 | -50.53 | 0.53 | 1197.30 (11.97%) | 467.86 (4.68%) | POWERUSDT |
| all tune days | 275.94 | -759.89 | 614, 17385.73 | 182, -8698.69 | 28.32 | -47.80 | 0.59 | 7287.34 (72.87%) | 5081.63 (50.82%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 669 | 1.35 | 12.66 | 1.20 | 0.10 | none | 0.00 | 0.40 | 0.15 | 40.0 | 75708 | 46.7 | 105.61 | 2 |
| November 2026 | 571 | 0.35 | 1.97 | 2.10 | 4.36 | none | 0.00 | 0.40 | 0.15 | 40.0 | 76708 | 42.2 | 113.28 | 2 |
| December 1–18 2026 | 369 | 1.63 | 9.78 | 1.08 | 1.17 | none | 0.00 | 0.50 | 0.15 | 35.0 | 37886 | 50.7 | 104.08 | 2 |
| all tune days | 1609 | 1.06 | 8.04 | 1.49 | 1.92 | none | 0.00 | 0.50 | 0.15 | 40.0 | 189387 | 45.9 | 107.98 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.84 / 38.84 / 42.47; November 2026 24.15 / 27.37 / 32.34; December 1–18 2026 15.26 / 20.13 / 31.02; 

### `edge:79` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 13.52 · v2 mean score 21.79 · lowest block November 2026 (per-block m %/30 d: October 2026 34.76, November 2026 18.08, December 1–18 2026 29.69) · phases 4 · net per 1 000 $ mean open 294842 (guard 189319) · coins traded 82 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 34.05% | 32.95% | 3404.63 | 849.80 | 8.50% | 77.7 | 10.85 | 4 | 318 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 18.13% | 18.13% | 1813.29 | 332.55 | 3.33% | 76.9 | 13.05 | 3 | 273 | 38 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.54% | 24.23% | 1453.62 | 338.73 | 3.39% | 72.0 | 10.05 | 3 | 189 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 66.72% | 25.33% | 6671.53 | 849.80 | 8.50% | 76.0 | 10.66 | 4 | 780 | 84 | ×9 (EVAAUSDT) | 4 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.09 | -822.04 | 247, 6539.59 | 71, -3134.97 | 26.48 | -44.15 | 0.60 | 2497.43 (24.97%) | 1255.48 (12.55%) | AINUSDT |
| November 2026 | 176.22 | -280.71 | 210, 4363.05 | 63, -2549.76 | 20.78 | -40.47 | 0.51 | 1433.61 (14.34%) | 831.63 (8.32%) | PORTALUSDT |
| December 1–18 2026 | 258.73 | -245.51 | 136, 3100.25 | 53, -1646.63 | 22.80 | -31.07 | 0.73 | 913.27 (9.13%) | 310.33 (3.10%) | POWERUSDT |
| all tune days | 258.73 | -822.04 | 593, 14002.89 | 187, -7331.36 | 23.61 | -39.21 | 0.60 | 5733.40 (57.33%) | 4037.74 (40.38%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 646 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 141461 | 24.1 | 105.41 | 3 |
| November 2026 | 547 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 76990 | 23.6 | 66.30 | 1 |
| December 1–18 2026 | 359 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 56059 | 25.9 | 80.98 | 2 |
| all tune days | 1552 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 274591 | 24.3 | 85.97 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.05 / 35.92 / 37.49; November 2026 17.26 / 18.08 / 26.37; December 1–18 2026 12.44 / 17.82 / 27.63; 

### `edge:80` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 17.38 · v2 mean score 25.28 · lowest block November 2026 (per-block m %/30 d: October 2026 33.91, November 2026 22.17, December 1–18 2026 29.27) · phases 4 · net per 1 000 $ mean open 303324 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.94% | 31.88% | 3294.18 | 817.45 | 8.17% | 77.3 | 9.35 | 4 | 335 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 22.87% | 22.87% | 2286.65 | 321.04 | 3.21% | 77.4 | 14.57 | 3 | 274 | 38 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.28% | 23.80% | 1427.85 | 578.61 | 5.79% | 73.1 | 7.68 | 3 | 193 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 70.09% | 26.62% | 7008.68 | 817.45 | 8.17% | 76.3 | 9.70 | 4 | 802 | 85 | ×9 (EVAAUSDT) | 5 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 163.80 | -728.98 | 259, 6795.48 | 76, -3501.29 | 26.24 | -46.07 | 0.57 | 2081.92 (20.82%) | 695.73 (6.96%) | AINUSDT |
| November 2026 | 176.22 | -267.13 | 212, 4628.61 | 62, -2341.96 | 21.83 | -37.77 | 0.58 | 1807.81 (18.08%) | 1023.78 (10.24%) | AGTUSDT |
| December 1–18 2026 | 259.55 | -244.36 | 141, 3326.58 | 52, -1898.73 | 23.59 | -36.51 | 0.65 | 867.57 (8.68%) | 207.19 (2.07%) | POWERUSDT |
| all tune days | 259.55 | -728.98 | 612, 14750.67 | 190, -7741.99 | 24.10 | -40.75 | 0.59 | 5901.78 (59.02%) | 3902.98 (39.03%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 675 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 127318 | 25.9 | 97.61 | 3 |
| November 2026 | 554 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 95137 | 24.0 | 82.55 | 1 |
| December 1–18 2026 | 373 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 51337 | 27.8 | 76.56 | 2 |
| all tune days | 1602 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 273590 | 25.6 | 87.50 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.12 / 35.04 / 43.80; November 2026 19.99 / 22.17 / 29.59; December 1–18 2026 12.23 / 17.56 / 24.67; 

### `edge:81` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 20.58 · v2 mean score 27.43 · lowest block November 2026 (per-block m %/30 d: October 2026 36.84, November 2026 25.46, December 1–18 2026 29.87) · phases 4 · net per 1 000 $ mean open 316223 (guard 189319) · coins traded 81 · netted 0.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 34.28% | 33.17% | 3427.72 | 770.26 | 7.70% | 76.6 | 9.88 | 5 | 333 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 27.05% | 27.05% | 2705.18 | 323.23 | 3.23% | 79.4 | 15.39 | 3 | 286 | 39 | ×8 (AKEUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.33% | 25.55% | 1533.08 | 441.26 | 4.41% | 75.8 | 8.66 | 2 | 190 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 76.66% | 29.11% | 7665.99 | 770.26 | 7.70% | 77.4 | 10.69 | 5 | 809 | 84 | ×8 (QUSDT) | 5 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 164.88 | -689.42 | 255, 6824.59 | 78, -3396.87 | 26.76 | -43.55 | 0.61 | 2188.02 (21.88%) | 800.47 (8.00%) | AINUSDT |
| November 2026 | 176.22 | -284.31 | 227, 4986.68 | 59, -2281.50 | 21.97 | -38.67 | 0.57 | 2236.21 (22.36%) | 1415.89 (14.16%) | AGTUSDT |
| December 1–18 2026 | 260.37 | -240.62 | 144, 3423.26 | 46, -1890.18 | 23.77 | -41.09 | 0.58 | 924.46 (9.24%) | 317.53 (3.18%) | POWERUSDT |
| all tune days | 260.37 | -689.42 | 626, 15234.54 | 183, -7568.55 | 24.34 | -41.36 | 0.59 | 6493.45 (64.93%) | 4506.19 (45.06%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 675 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 129535 | 26.5 | 101.56 | 3 |
| November 2026 | 576 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 109363 | 24.7 | 93.93 | 1 |
| December 1–18 2026 | 370 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 53485 | 28.7 | 82.87 | 2 |
| all tune days | 1621 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 291393 | 26.3 | 94.58 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.28 / 38.07 / 46.63; November 2026 21.35 / 25.46 / 29.49; December 1–18 2026 12.74 / 17.92 / 25.85; 

### `edge:82` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 18.14 · v2 mean score 26.09 · lowest block November 2026 (per-block m %/30 d: October 2026 37.56, November 2026 25.60, December 1–18 2026 29.45) · phases 4 · net per 1 000 $ mean open 298126 (guard 189319) · coins traded 82 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 38.83% | 37.58% | 3883.16 | 610.26 | 6.10% | 76.5 | 13.59 | 3 | 315 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 25.78% | 25.78% | 2578.20 | 290.47 | 2.90% | 78.3 | 16.33 | 3 | 272 | 38 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.86% | 24.77% | 1486.37 | 408.67 | 4.09% | 75.5 | 10.17 | 3 | 188 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 79.48% | 30.18% | 7947.72 | 610.26 | 6.10% | 76.9 | 13.16 | 3 | 775 | 84 | ×9 (EVAAUSDT) | 4 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 170.30 | -598.93 | 241, 6685.88 | 74, -2802.73 | 27.74 | -37.87 | 0.73 | 2836.56 (28.37%) | 1417.86 (14.18%) | QUSDT |
| November 2026 | 177.33 | -277.51 | 213, 4719.66 | 59, -2141.46 | 22.16 | -36.30 | 0.61 | 2085.37 (20.85%) | 1219.88 (12.20%) | AGTUSDT |
| December 1–18 2026 | 251.63 | -235.31 | 142, 3183.43 | 46, -1697.06 | 22.42 | -36.89 | 0.61 | 933.69 (9.34%) | 376.71 (3.77%) | POWERUSDT |
| all tune days | 251.63 | -598.93 | 596, 14588.97 | 179, -6641.25 | 24.48 | -37.10 | 0.66 | 6850.77 (68.51%) | 4914.05 (49.14%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 643 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 144347 | 26.9 | 120.78 | 1 |
| November 2026 | 545 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 99332 | 26.0 | 94.61 | 1 |
| December 1–18 2026 | 358 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 51282 | 29.0 | 83.04 | 2 |
| all tune days | 1546 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 294177 | 27.0 | 102.82 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 38.37 / 38.82 / 40.22; November 2026 23.12 / 25.60 / 32.03; December 1–18 2026 10.87 / 17.67 / 23.80; 

### `edge:83` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 16.16 · v2 mean score 24.77 · lowest block November 2026 (per-block m %/30 d: October 2026 32.33, November 2026 20.55, December 1–18 2026 31.46) · phases 4 · net per 1 000 $ mean open 321830 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.14% | 31.10% | 3214.12 | 845.78 | 8.46% | 76.8 | 8.94 | 4 | 336 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 20.31% | 20.31% | 2031.02 | 356.31 | 3.56% | 77.1 | 12.57 | 3 | 275 | 38 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.70% | 26.17% | 1570.05 | 414.22 | 4.14% | 75.1 | 9.83 | 3 | 193 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 68.15% | 25.88% | 6815.20 | 845.78 | 8.46% | 76.5 | 9.62 | 4 | 804 | 85 | ×9 (EVAAUSDT) | 6 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.17 | -735.87 | 258, 6693.17 | 78, -3479.05 | 25.94 | -44.60 | 0.58 | 2079.07 (20.79%) | 709.93 (7.10%) | AINUSDT |
| November 2026 | 175.55 | -276.32 | 212, 4449.08 | 63, -2418.05 | 20.99 | -38.38 | 0.55 | 1605.35 (16.05%) | 967.38 (9.67%) | PORTALUSDT |
| December 1–18 2026 | 247.80 | -251.37 | 145, 3284.23 | 48, -1714.17 | 22.65 | -35.71 | 0.63 | 917.53 (9.18%) | 289.58 (2.90%) | POWERUSDT |
| all tune days | 247.80 | -735.87 | 615, 14426.47 | 189, -7611.28 | 23.46 | -40.27 | 0.58 | 5758.76 (57.59%) | 3981.48 (39.81%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 676 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 135657 | 23.7 | 95.09 | 4 |
| November 2026 | 556 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 89530 | 22.7 | 73.06 | 1 |
| December 1–18 2026 | 373 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 61666 | 25.5 | 84.19 | 4 |
| all tune days | 1605 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 287403 | 23.7 | 84.92 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.87 / 33.41 / 43.37; November 2026 19.71 / 20.55 / 28.49; December 1–18 2026 12.73 / 18.87 / 26.16; 

### `edge:84` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 15.91 · v2 mean score 24.06 · lowest block November 2026 (per-block m %/30 d: October 2026 34.39, November 2026 21.41, December 1–18 2026 29.06) · phases 4 · net per 1 000 $ mean open 359464 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 31.62% | 30.60% | 3161.77 | 970.38 | 9.70% | 76.3 | 8.64 | 5 | 337 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 21.31% | 21.31% | 2130.69 | 383.84 | 3.84% | 76.7 | 11.94 | 5 | 287 | 39 | ×8 (AKEUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.39% | 25.66% | 1539.47 | 401.47 | 4.01% | 72.8 | 9.69 | 3 | 191 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 68.32% | 25.94% | 6831.93 | 970.38 | 9.70% | 75.6 | 9.42 | 5 | 815 | 84 | ×8 (QUSDT) | 6 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 131.84 | -885.84 | 257, 6702.97 | 80, -3541.20 | 26.08 | -44.27 | 0.59 | 2081.54 (20.82%) | 602.57 (6.03%) | AINUSDT |
| November 2026 | 170.24 | -293.10 | 220, 4466.69 | 67, -2336.00 | 20.30 | -34.87 | 0.58 | 1743.44 (17.43%) | 1125.66 (11.26%) | PORTALUSDT |
| December 1–18 2026 | 245.34 | -251.71 | 139, 3204.64 | 52, -1665.17 | 23.05 | -32.02 | 0.72 | 912.22 (9.12%) | 332.98 (3.33%) | POWERUSDT |
| all tune days | 245.34 | -885.84 | 616, 14374.30 | 199, -7542.37 | 23.33 | -37.90 | 0.62 | 5828.68 (58.29%) | 3905.85 (39.06%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 680 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 155668 | 20.3 | 92.99 | 4 |
| November 2026 | 578 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 106609 | 20.0 | 73.73 | 1 |
| December 1–18 2026 | 371 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 68140 | 22.6 | 82.99 | 3 |
| all tune days | 1629 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 329926 | 20.7 | 83.88 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.62 / 35.54 / 42.43; November 2026 15.79 / 21.41 / 26.79; December 1–18 2026 10.78 / 17.44 / 25.24; 

### `edge:85` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 20.46 · v2 mean score 27.10 · lowest block November 2026 (per-block m %/30 d: October 2026 38.37, November 2026 23.36, December 1–18 2026 33.49) · phases 4 · net per 1 000 $ mean open 124905 (guard 189319) · coins traded 82 · netted 0.6 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 38.70% | 37.45% | 3869.76 | 836.88 | 8.37% | 77.6 | 11.25 | 3 | 312 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 5000 | 20.82% | 20.82% | 2081.83 | 1098.61 | 10.99% | 76.0 | 6.27 | 4 | 262 | 39 | ×8 (AKEUSDT) | 15 |
| December 1–18 2026 | 18 | 10000 | 5000 | 19.89% | 33.16% | 1989.48 | 438.54 | 4.39% | 78.3 | 10.61 | 2 | 161 | 39 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 79.41% | 30.16% | 7941.08 | 1098.61 | 10.99% | 77.1 | 9.24 | 4 | 735 | 83 | ×8 (QUSDT) | 15 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 253.05 | -616.45 | 242, 7832.56 | 70, -3962.80 | 32.37 | -56.61 | 0.57 | 2781.44 (27.81%) | 1250.69 (12.51%) | AINUSDT |
| November 2026 | 327.40 | -523.63 | 199, 6226.25 | 63, -4144.42 | 31.29 | -65.78 | 0.48 | 1362.24 (13.62%) | 563.88 (5.64%) | EVAAUSDT |
| December 1–18 2026 | 263.91 | -438.54 | 126, 4121.74 | 35, -2132.26 | 32.71 | -60.92 | 0.54 | 1267.45 (12.67%) | 650.85 (6.51%) | POWERUSDT |
| all tune days | 327.40 | -616.45 | 567, 18180.55 | 168, -10239.48 | 32.06 | -60.95 | 0.53 | 6924.67 (69.25%) | 5181.87 (51.82%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 632 | 2.53 | 4.48 | 0.95 | 0.03 | none | 0.00 | 0.40 | 0.15 | 40.0 | 53484 | 72.4 | 122.46 | 4 |
| November 2026 | 529 | 3.59 | 8.26 | 0.38 | 0.25 | none | 0.00 | 0.50 | 0.15 | 40.0 | 30236 | 68.9 | 78.71 | 9 |
| December 1–18 2026 | 324 | 4.63 | 17.02 | 0.62 | 0.39 | none | 0.00 | 0.50 | 0.15 | 35.0 | 30525 | 65.2 | 122.81 | 1 |
| all tune days | 1485 | 3.37 | 8.61 | 0.67 | 0.05 | none | 0.00 | 0.50 | 0.15 | 40.0 | 114444 | 69.4 | 106.95 | 9 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.08 / 39.64 / 41.50; November 2026 20.66 / 23.36 / 27.00; December 1–18 2026 15.88 / 20.10 / 26.24; 

### `edge:86` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 24.28 · v2 mean score 30.11 · lowest block November 2026 (per-block m %/30 d: October 2026 36.98, November 2026 26.72, December 1–18 2026 35.70) · phases 4 · net per 1 000 $ mean open 122921 (guard 189319) · coins traded 81 · netted 0.9 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 40.37% | 39.07% | 4036.94 | 1070.56 | 10.71% | 77.7 | 9.46 | 4 | 323 | 45 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 5000 | 25.85% | 25.85% | 2585.21 | 708.19 | 7.08% | 74.8 | 8.38 | 5 | 278 | 39 | ×8 (AKEUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 5000 | 20.06% | 33.43% | 2006.00 | 709.84 | 7.10% | 78.9 | 8.55 | 2 | 171 | 40 | ×7 (AVAAIUSDT) | 7 |
| all tune days | 79 | 10000 | 5000 | 86.28% | 32.77% | 8628.15 | 1070.56 | 10.71% | 76.9 | 8.91 | 5 | 772 | 83 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 255.99 | -597.67 | 251, 8053.10 | 72, -4016.15 | 32.08 | -55.78 | 0.58 | 2863.08 (28.63%) | 1082.56 (10.83%) | AINUSDT |
| November 2026 | 329.01 | -429.94 | 208, 6485.31 | 70, -3900.11 | 31.18 | -55.72 | 0.56 | 2064.99 (20.65%) | 1189.16 (11.89%) | EVAAUSDT |
| December 1–18 2026 | 265.86 | -448.09 | 135, 4467.06 | 36, -2461.05 | 33.09 | -68.36 | 0.48 | 1244.57 (12.45%) | 520.31 (5.20%) | POWERUSDT |
| all tune days | 329.01 | -597.67 | 594, 19005.47 | 178, -10377.31 | 32.00 | -58.30 | 0.55 | 7452.54 (74.53%) | 5354.05 (53.54%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 652 | 2.91 | 4.92 | 1.23 | 0.23 | none | 0.00 | 0.40 | 0.15 | 40.0 | 52472 | 76.9 | 123.83 | 4 |
| November 2026 | 549 | 3.83 | 10.49 | 1.09 | 1.52 | none | 0.00 | 0.50 | 0.20 | 40.0 | 35701 | 72.4 | 94.18 | 4 |
| December 1–18 2026 | 343 | 4.96 | 17.08 | 0.58 | 0.39 | none | 0.00 | 0.50 | 0.20 | 35.0 | 27526 | 72.9 | 116.97 | 5 |
| all tune days | 1544 | 3.69 | 9.41 | 1.04 | 0.65 | none | 0.00 | 0.50 | 0.20 | 40.0 | 116136 | 74.3 | 111.76 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.59 / 38.21 / 41.13; November 2026 23.68 / 26.72 / 28.56; December 1–18 2026 20.06 / 21.42 / 28.97; 

### `edge:87` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 23.04 · v2 mean score 32.17 · lowest block November 2026 (per-block m %/30 d: October 2026 38.34, November 2026 24.72, December 1–18 2026 40.01) · phases 4 · net per 1 000 $ mean open 120426 (guard 189319) · coins traded 81 · netted 1.3 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 42.61% | 41.24% | 4261.06 | 1015.19 | 10.15% | 78.8 | 12.83 | 3 | 320 | 45 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 24.22% | 24.22% | 2422.17 | 939.46 | 9.39% | 73.4 | 6.62 | 4 | 278 | 38 | ×8 (AKEUSDT) | 14 |
| December 1–18 2026 | 18 | 10000 | 5000 | 23.72% | 39.53% | 2371.66 | 618.56 | 6.19% | 77.2 | 10.46 | 4 | 171 | 41 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 90.55% | 34.39% | 9054.89 | 1015.19 | 10.15% | 76.5 | 9.83 | 4 | 769 | 81 | ×8 (QUSDT) | 14 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 203.32 | -528.87 | 252, 7837.07 | 68, -3576.02 | 31.10 | -52.59 | 0.59 | 3368.22 (33.68%) | 1672.63 (16.73%) | QUSDT |
| November 2026 | 209.38 | -516.16 | 204, 6082.92 | 74, -3660.75 | 29.82 | -49.47 | 0.60 | 1550.12 (15.50%) | 711.72 (7.12%) | PORTALUSDT |
| December 1–18 2026 | 332.93 | -493.75 | 132, 4491.48 | 39, -2119.81 | 34.03 | -54.35 | 0.63 | 1640.67 (16.41%) | 731.69 (7.32%) | POWERUSDT |
| all tune days | 332.93 | -528.87 | 588, 18411.47 | 181, -9356.58 | 31.31 | -51.69 | 0.61 | 7952.70 (79.53%) | 5945.06 (59.45%) | PORTALUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 593 | 4.05 | 13.07 | 1.35 | 0.04 | none | 0.00 | 0.40 | 0.15 | 40.0 | 63098 | 67.5 | 143.71 | 3 |
| November 2026 | 525 | 4.19 | 8.77 | 0.76 | 5.07 | none | 0.00 | 0.40 | 0.20 | 40.0 | 32945 | 73.5 | 92.27 | 10 |
| December 1–18 2026 | 335 | 4.18 | 34.51 | 1.19 | 0.33 | none | 0.00 | 0.50 | 0.15 | 35.0 | 33487 | 70.8 | 141.59 | 3 |
| all tune days | 1453 | 4.13 | 17.54 | 1.10 | 1.43 | none | 0.00 | 0.50 | 0.20 | 40.0 | 128337 | 70.6 | 124.64 | 10 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.20 / 39.61 / 44.80; November 2026 24.22 / 24.72 / 27.60; December 1–18 2026 21.84 / 24.00 / 29.87; 

### `edge:88` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.33 · v2 mean score 23.22 · lowest block November 2026 (per-block m %/30 d: October 2026 30.25, November 2026 23.66, December 1–18 2026 27.03) · phases 4 · net per 1 000 $ mean open 183318 (guard 189319) · coins traded 82 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 38.01% | 36.79% | 3801.29 | 1156.86 | 11.57% | 78.9 | 9.95 | 5 | 308 | 45 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 21.64% | 21.64% | 2163.60 | 733.73 | 7.34% | 77.4 | 7.57 | 4 | 266 | 38 | ×8 (AKEUSDT) | 12 |
| December 1–18 2026 | 18 | 10000 | 5000 | 11.18% | 18.64% | 1118.13 | 632.07 | 6.32% | 77.8 | 6.65 | 4 | 158 | 41 | ×7 (AVAAIUSDT) | 11 |
| all tune days | 79 | 10000 | 5000 | 70.83% | 26.90% | 7083.02 | 1156.86 | 11.57% | 78.1 | 8.43 | 5 | 732 | 82 | ×8 (QUSDT) | 12 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 163.99 | -858.61 | 243, 6875.09 | 65, -3073.80 | 28.29 | -47.29 | 0.60 | 2724.13 (27.24%) | 977.58 (9.78%) | QUSDT |
| November 2026 | 238.08 | -445.17 | 206, 5254.85 | 60, -3091.24 | 25.51 | -51.52 | 0.50 | 1364.57 (13.65%) | 504.89 (5.05%) | PORTALUSDT |
| December 1–18 2026 | 304.41 | -443.16 | 123, 3128.89 | 35, -2010.76 | 25.44 | -57.45 | 0.44 | 548.46 (5.48%) | 51.42 (0.51%) | POWERUSDT |
| all tune days | 304.41 | -858.61 | 572, 15258.83 | 160, -8175.81 | 26.68 | -51.10 | 0.52 | 5722.07 (57.22%) | 3658.81 (36.59%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 578 | 0.35 | 4.42 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 105241 | 36.1 | 131.53 | 3 |
| November 2026 | 509 | 0.39 | 2.98 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 55574 | 38.9 | 85.01 | 8 |
| December 1–18 2026 | 308 | 1.95 | 25.72 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 27899 | 40.1 | 72.61 | 8 |
| all tune days | 1395 | 0.72 | 7.34 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 185957 | 38.1 | 101.55 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 30.65 / 31.26 / 38.01; November 2026 20.90 / 23.66 / 26.56; December 1–18 2026 11.18 / 16.22 / 24.68; 

### `edge:89` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 23.71 · v2 mean score 27.44 · lowest block November 2026 (per-block m %/30 d: October 2026 34.24, November 2026 27.11, December 1–18 2026 29.59) · phases 4 · net per 1 000 $ mean open 188967 (guard 189319) · coins traded 81 · netted 0.4 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.53% | 31.48% | 3253.15 | 893.16 | 8.93% | 75.5 | 8.48 | 3 | 310 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 28.31% | 28.31% | 2831.43 | 668.46 | 6.68% | 80.7 | 12.60 | 3 | 259 | 38 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.57% | 29.29% | 1757.11 | 464.14 | 4.64% | 76.7 | 9.13 | 3 | 176 | 40 | ×7 (AVAAIUSDT) | 7 |
| all tune days | 79 | 10000 | 5000 | 78.42% | 29.78% | 7841.69 | 893.16 | 8.93% | 77.6 | 9.70 | 3 | 745 | 85 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.95 | -807.98 | 234, 7237.12 | 76, -3983.97 | 30.93 | -52.42 | 0.59 | 1850.67 (18.51%) | -102.54 (-1.03%) | AINUSDT |
| November 2026 | 162.79 | -443.30 | 209, 5357.18 | 50, -2525.76 | 25.63 | -50.52 | 0.51 | 2237.42 (22.37%) | 1229.88 (12.30%) | AGTUSDT |
| December 1–18 2026 | 275.12 | -250.35 | 135, 3600.74 | 41, -1843.63 | 26.67 | -44.97 | 0.59 | 1136.27 (11.36%) | 302.15 (3.02%) | POWERUSDT |
| all tune days | 275.12 | -807.98 | 578, 16195.05 | 167, -8353.36 | 28.02 | -50.02 | 0.56 | 6423.92 (64.24%) | 4359.15 (43.59%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 634 | 0.79 | 10.11 | 0.95 | 0.15 | none | 0.00 | 0.40 | 0.15 | 40.0 | 75369 | 43.2 | 102.62 | 3 |
| November 2026 | 522 | 0.38 | 2.25 | 0.77 | 1.50 | none | 0.00 | 0.45 | 0.10 | 45.0 | 73629 | 38.5 | 108.48 | 5 |
| December 1–18 2026 | 345 | 1.45 | 10.61 | 1.16 | 1.28 | none | 0.00 | 0.50 | 0.15 | 35.0 | 38802 | 45.3 | 101.86 | 1 |
| all tune days | 1501 | 0.80 | 7.38 | 0.93 | 0.32 | none | 0.00 | 0.50 | 0.15 | 45.0 | 187338 | 41.9 | 104.49 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 29.65 / 35.39 / 38.53; November 2026 25.15 / 27.11 / 28.65; December 1–18 2026 13.11 / 17.75 / 26.52; 

### `edge:90` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 21.24 · v2 mean score 29.52 · lowest block November 2026 (per-block m %/30 d: October 2026 36.67, November 2026 24.70, December 1–18 2026 33.18) · phases 4 · net per 1 000 $ mean open 185923 (guard 189319) · coins traded 81 · netted 0.7 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 34.21% | 33.11% | 3421.21 | 853.07 | 8.53% | 75.2 | 9.16 | 3 | 307 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 29.22% | 29.22% | 2921.60 | 532.50 | 5.33% | 79.6 | 14.07 | 3 | 265 | 39 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 20.14% | 33.56% | 2013.80 | 357.66 | 3.58% | 77.7 | 10.81 | 3 | 175 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 83.57% | 31.73% | 8356.61 | 853.07 | 8.53% | 77.4 | 10.73 | 3 | 747 | 84 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.31 | -759.89 | 231, 7414.78 | 76, -3993.57 | 32.10 | -52.55 | 0.61 | 1997.85 (19.98%) | 33.42 (0.33%) | AINUSDT |
| November 2026 | 163.45 | -317.47 | 211, 5441.01 | 54, -2519.41 | 25.79 | -46.66 | 0.55 | 2407.11 (24.07%) | 1485.72 (14.86%) | PORTALUSDT |
| December 1–18 2026 | 275.94 | -249.67 | 136, 3753.96 | 39, -1740.17 | 27.60 | -44.62 | 0.62 | 1341.96 (13.42%) | 483.54 (4.84%) | POWERUSDT |
| all tune days | 275.94 | -759.89 | 578, 16609.76 | 169, -8253.15 | 28.74 | -48.84 | 0.59 | 6903.15 (69.03%) | 4782.27 (47.82%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 631 | 1.27 | 12.23 | 1.27 | 0.10 | none | 0.00 | 0.40 | 0.15 | 40.0 | 76578 | 44.7 | 108.44 | 3 |
| November 2026 | 539 | 0.37 | 2.18 | 2.23 | 7.87 | none | 0.00 | 0.40 | 0.10 | 40.0 | 71577 | 40.8 | 108.41 | 4 |
| December 1–18 2026 | 344 | 1.74 | 9.33 | 1.16 | 1.11 | none | 0.00 | 0.50 | 0.15 | 35.0 | 42828 | 47.0 | 117.08 | 2 |
| all tune days | 1514 | 1.06 | 8.02 | 1.59 | 3.06 | none | 0.00 | 0.50 | 0.15 | 40.0 | 191030 | 43.7 | 110.39 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.60 / 37.89 / 41.59; November 2026 22.30 / 24.70 / 29.22; December 1–18 2026 15.03 / 19.91 / 28.47; 

### `edge:91` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 13.11 · v2 mean score 21.97 · lowest block November 2026 (per-block m %/30 d: October 2026 33.69, November 2026 16.87, December 1–18 2026 30.15) · phases 4 · net per 1 000 $ mean open 299751 (guard 189319) · coins traded 82 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.58% | 31.53% | 3258.03 | 849.80 | 8.50% | 77.0 | 10.78 | 4 | 300 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 16.42% | 16.42% | 1641.86 | 497.55 | 4.98% | 77.0 | 10.64 | 3 | 261 | 38 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.71% | 26.19% | 1571.32 | 340.31 | 3.40% | 71.6 | 10.87 | 3 | 176 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 64.71% | 24.57% | 6471.21 | 849.80 | 8.50% | 75.7 | 10.42 | 4 | 737 | 84 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.09 | -822.04 | 231, 6208.78 | 69, -2950.75 | 26.88 | -42.76 | 0.63 | 2375.42 (23.75%) | 1011.45 (10.11%) | AINUSDT |
| November 2026 | 176.22 | -327.48 | 201, 4217.91 | 60, -2576.05 | 20.98 | -42.93 | 0.49 | 1262.64 (12.63%) | 670.07 (6.70%) | PORTALUSDT |
| December 1–18 2026 | 258.73 | -157.51 | 126, 2917.95 | 50, -1346.64 | 23.16 | -26.93 | 0.86 | 1036.28 (10.36%) | 418.60 (4.19%) | POWERUSDT |
| all tune days | 258.73 | -822.04 | 558, 13344.65 | 179, -6873.44 | 23.92 | -38.40 | 0.62 | 5568.50 (55.69%) | 3869.95 (38.70%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 611 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 140163 | 23.2 | 106.65 | 3 |
| November 2026 | 517 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 72467 | 22.7 | 63.51 | 5 |
| December 1–18 2026 | 336 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 65229 | 24.1 | 93.53 | 2 |
| all tune days | 1464 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 278765 | 23.2 | 88.40 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.58 / 34.82 / 36.84; November 2026 15.67 / 16.87 / 23.18; December 1–18 2026 12.74 / 18.09 / 25.90; 

### `edge:92` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 16.68 · v2 mean score 24.44 · lowest block November 2026 (per-block m %/30 d: October 2026 32.32, November 2026 20.46, December 1–18 2026 30.28) · phases 4 · net per 1 000 $ mean open 306184 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 31.75% | 30.73% | 3175.32 | 817.45 | 8.17% | 77.4 | 9.27 | 4 | 318 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 20.12% | 20.12% | 2012.20 | 474.51 | 4.75% | 77.5 | 11.75 | 3 | 262 | 38 | ×9 (EVAAUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.37% | 25.62% | 1536.93 | 443.33 | 4.43% | 72.5 | 8.25 | 3 | 178 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 67.24% | 25.54% | 6724.44 | 817.45 | 8.17% | 76.3 | 9.34 | 4 | 758 | 85 | ×9 (EVAAUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 163.80 | -728.98 | 246, 6490.84 | 72, -3315.53 | 26.39 | -46.05 | 0.57 | 1986.36 (19.86%) | 481.52 (4.82%) | AINUSDT |
| November 2026 | 176.22 | -312.53 | 203, 4453.11 | 59, -2440.91 | 21.94 | -41.37 | 0.53 | 1545.27 (15.45%) | 829.59 (8.30%) | AGTUSDT |
| December 1–18 2026 | 259.55 | -236.78 | 129, 3137.27 | 49, -1600.35 | 24.32 | -32.66 | 0.74 | 984.83 (9.85%) | 304.89 (3.05%) | POWERUSDT |
| all tune days | 259.55 | -728.98 | 578, 14081.22 | 180, -7356.78 | 24.36 | -40.87 | 0.60 | 5637.56 (56.38%) | 3637.35 (36.37%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 641 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 126720 | 25.1 | 99.07 | 4 |
| November 2026 | 526 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 86369 | 23.3 | 76.51 | 4 |
| December 1–18 2026 | 347 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 59629 | 25.8 | 88.58 | 3 |
| all tune days | 1514 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 273876 | 24.6 | 88.83 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.12 / 33.39 / 43.27; November 2026 18.67 / 20.46 / 26.24; December 1–18 2026 12.23 / 18.17 / 23.07; 

### `edge:93` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 20.23 · v2 mean score 27.04 · lowest block November 2026 (per-block m %/30 d: October 2026 35.19, November 2026 23.45, December 1–18 2026 31.13) · phases 4 · net per 1 000 $ mean open 316968 (guard 189319) · coins traded 81 · netted 0.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 33.26% | 32.19% | 3326.12 | 770.26 | 7.70% | 76.9 | 9.83 | 5 | 316 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 23.96% | 23.96% | 2396.15 | 462.92 | 4.63% | 79.0 | 12.74 | 3 | 272 | 39 | ×8 (AKEUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.75% | 27.91% | 1674.64 | 442.98 | 4.43% | 75.7 | 9.24 | 2 | 177 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 73.97% | 28.09% | 7396.91 | 770.26 | 7.70% | 77.4 | 10.28 | 5 | 765 | 84 | ×8 (QUSDT) | 6 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 164.88 | -689.42 | 243, 6534.73 | 73, -3208.62 | 26.89 | -43.95 | 0.61 | 2110.69 (21.11%) | 579.92 (5.80%) | AINUSDT |
| November 2026 | 176.22 | -297.59 | 215, 4769.82 | 57, -2373.67 | 22.19 | -41.64 | 0.53 | 1931.36 (19.31%) | 1189.88 (11.90%) | AGTUSDT |
| December 1–18 2026 | 260.37 | -236.10 | 134, 3241.78 | 43, -1567.14 | 24.19 | -36.45 | 0.66 | 1079.08 (10.79%) | 418.75 (4.19%) | POWERUSDT |
| all tune days | 260.37 | -689.42 | 592, 14546.33 | 173, -7149.42 | 24.57 | -41.33 | 0.59 | 6245.36 (62.45%) | 4192.42 (41.92%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 638 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 130771 | 25.4 | 104.27 | 4 |
| November 2026 | 545 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 99904 | 24.0 | 87.93 | 2 |
| December 1–18 2026 | 346 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 62978 | 26.6 | 96.80 | 3 |
| all tune days | 1529 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 294142 | 25.1 | 96.75 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.26 / 36.36 / 45.77; November 2026 20.11 / 23.45 / 26.55; December 1–18 2026 13.26 / 18.68 / 24.37; 

### `edge:94` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.70 · v2 mean score 26.22 · lowest block November 2026 (per-block m %/30 d: October 2026 36.44, November 2026 24.10, December 1–18 2026 29.86) · phases 4 · net per 1 000 $ mean open 301853 (guard 189319) · coins traded 82 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 37.50% | 36.29% | 3750.48 | 610.26 | 6.10% | 76.5 | 13.37 | 3 | 298 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 23.72% | 23.72% | 2372.18 | 433.47 | 4.33% | 78.1 | 13.87 | 3 | 260 | 38 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.34% | 27.23% | 1633.52 | 410.18 | 4.10% | 75.4 | 10.73 | 3 | 175 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 77.56% | 29.45% | 7756.19 | 610.26 | 6.10% | 76.8 | 12.66 | 3 | 733 | 84 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 170.30 | -598.93 | 228, 6403.90 | 70, -2653.42 | 28.09 | -37.91 | 0.74 | 2599.67 (26.00%) | 1214.87 (12.15%) | QUSDT |
| November 2026 | 177.33 | -284.51 | 203, 4580.54 | 57, -2208.36 | 22.56 | -38.74 | 0.58 | 1884.35 (18.84%) | 1050.09 (10.50%) | AGTUSDT |
| December 1–18 2026 | 251.63 | -161.58 | 132, 3015.53 | 43, -1382.00 | 22.84 | -32.14 | 0.71 | 1083.38 (10.83%) | 471.00 (4.71%) | POWERUSDT |
| all tune days | 251.63 | -598.93 | 563, 13999.97 | 170, -6243.78 | 24.87 | -36.73 | 0.68 | 6555.11 (65.55%) | 4694.12 (46.94%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 609 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 144833 | 25.9 | 123.17 | 2 |
| November 2026 | 515 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 95013 | 25.0 | 92.12 | 5 |
| December 1–18 2026 | 335 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 60828 | 26.9 | 97.52 | 2 |
| all tune days | 1459 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 301078 | 25.8 | 106.32 | 5 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 37.50 / 37.65 / 38.99; November 2026 21.48 / 24.10 / 28.57; December 1–18 2026 11.86 / 17.91 / 22.41; 

### `edge:95` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 15.71 · v2 mean score 24.07 · lowest block November 2026 (per-block m %/30 d: October 2026 30.80, November 2026 19.27, December 1–18 2026 32.12) · phases 4 · net per 1 000 $ mean open 325205 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 30.78% | 29.79% | 3078.41 | 851.34 | 8.51% | 76.4 | 8.79 | 4 | 318 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 18.03% | 18.03% | 1803.22 | 511.79 | 5.12% | 77.9 | 10.52 | 3 | 263 | 38 | ×9 (EVAAUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.47% | 27.45% | 1646.80 | 281.26 | 2.81% | 74.7 | 10.30 | 3 | 178 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 65.28% | 24.79% | 6528.43 | 851.34 | 8.51% | 76.5 | 9.28 | 4 | 759 | 85 | ×9 (EVAAUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.17 | -735.87 | 243, 6346.14 | 75, -3267.73 | 26.12 | -43.57 | 0.60 | 1958.37 (19.58%) | 480.87 (4.81%) | AINUSDT |
| November 2026 | 175.55 | -325.61 | 205, 4314.98 | 58, -2511.76 | 21.05 | -43.31 | 0.49 | 1378.00 (13.78%) | 748.56 (7.49%) | PORTALUSDT |
| December 1–18 2026 | 247.80 | -251.37 | 133, 3105.10 | 45, -1458.30 | 23.35 | -32.41 | 0.72 | 995.42 (9.95%) | 362.31 (3.62%) | POWERUSDT |
| all tune days | 247.80 | -735.87 | 581, 13766.21 | 178, -7237.78 | 23.69 | -40.66 | 0.58 | 5483.71 (54.84%) | 3609.44 (36.09%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 641 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 134138 | 22.9 | 96.05 | 4 |
| November 2026 | 528 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 82118 | 22.0 | 68.30 | 4 |
| December 1–18 2026 | 347 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 69759 | 23.6 | 94.92 | 4 |
| all tune days | 1516 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 287302 | 22.7 | 86.13 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 30.53 / 31.82 / 41.94; November 2026 18.03 / 19.27 / 25.14; December 1–18 2026 12.61 / 19.27 / 24.46; 

### `edge:96` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 15.21 · v2 mean score 23.84 · lowest block November 2026 (per-block m %/30 d: October 2026 32.90, November 2026 19.91, December 1–18 2026 30.00) · phases 4 · net per 1 000 $ mean open 360037 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 29.50% | 28.55% | 2949.87 | 970.38 | 9.70% | 76.2 | 8.17 | 5 | 319 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 18.84% | 18.84% | 1883.95 | 535.86 | 5.36% | 77.3 | 9.73 | 5 | 273 | 39 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.45% | 27.41% | 1644.58 | 300.03 | 3.00% | 73.4 | 10.50 | 2 | 177 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 64.78% | 24.60% | 6478.40 | 970.38 | 9.70% | 75.9 | 8.91 | 5 | 769 | 84 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 131.84 | -885.84 | 243, 6367.44 | 76, -3417.58 | 26.20 | -44.97 | 0.58 | 1898.39 (18.98%) | 427.93 (4.28%) | AINUSDT |
| November 2026 | 170.24 | -338.69 | 211, 4321.05 | 62, -2437.10 | 20.48 | -39.31 | 0.52 | 1497.16 (14.97%) | 873.97 (8.74%) | PORTALUSDT |
| December 1–18 2026 | 245.34 | -251.71 | 130, 3042.35 | 47, -1397.76 | 23.40 | -29.74 | 0.79 | 1016.22 (10.16%) | 425.28 (4.25%) | POWERUSDT |
| all tune days | 245.34 | -885.84 | 584, 13730.84 | 185, -7252.44 | 23.51 | -39.20 | 0.60 | 5500.63 (55.01%) | 3569.75 (35.70%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 641 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 150436 | 19.6 | 92.04 | 4 |
| November 2026 | 547 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 97345 | 19.4 | 68.88 | 4 |
| December 1–18 2026 | 346 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 77771 | 21.1 | 95.06 | 3 |
| all tune days | 1534 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 326169 | 19.9 | 84.46 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 29.50 / 34.00 / 40.60; November 2026 14.96 / 19.91 / 24.37; December 1–18 2026 10.62 / 18.00 / 23.75; 

### `edge:97` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 20.25 · v2 mean score 25.90 · lowest block November 2026 (per-block m %/30 d: October 2026 37.01, November 2026 22.40, December 1–18 2026 31.06) · phases 4 · net per 1 000 $ mean open 126405 (guard 189319) · coins traded 81 · netted 0.4 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 37.46% | 36.25% | 3746.20 | 829.54 | 8.30% | 77.4 | 11.19 | 3 | 297 | 43 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 5000 | 20.21% | 20.21% | 2021.05 | 1019.97 | 10.20% | 75.8 | 6.38 | 4 | 256 | 39 | ×8 (AKEUSDT) | 15 |
| December 1–18 2026 | 18 | 10000 | 5000 | 18.80% | 31.34% | 1880.37 | 459.89 | 4.60% | 77.6 | 9.54 | 3 | 156 | 39 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 76.48% | 29.04% | 7647.62 | 1019.97 | 10.20% | 76.9 | 9.07 | 4 | 709 | 83 | ×8 (QUSDT) | 15 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 253.05 | -616.45 | 230, 7578.21 | 67, -3832.01 | 32.95 | -57.19 | 0.58 | 2677.20 (26.77%) | 1190.83 (11.91%) | AINUSDT |
| November 2026 | 327.40 | -523.63 | 194, 6034.60 | 62, -4013.55 | 31.11 | -64.73 | 0.48 | 1286.67 (12.87%) | 497.67 (4.98%) | EVAAUSDT |
| December 1–18 2026 | 263.91 | -438.54 | 121, 4011.86 | 35, -2131.49 | 33.16 | -60.90 | 0.54 | 1190.77 (11.91%) | 587.72 (5.88%) | POWERUSDT |
| all tune days | 327.40 | -616.45 | 545, 17624.66 | 164, -9977.04 | 32.34 | -60.84 | 0.53 | 6646.99 (66.47%) | 4973.67 (49.74%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 601 | 2.66 | 4.62 | 1.00 | 0.04 | none | 0.00 | 0.40 | 0.15 | 40.0 | 53754 | 69.7 | 124.67 | 4 |
| November 2026 | 514 | 3.70 | 8.51 | 0.39 | 0.26 | none | 0.00 | 0.50 | 0.15 | 40.0 | 30351 | 66.6 | 78.64 | 9 |
| December 1–18 2026 | 311 | 4.50 | 18.63 | 0.64 | 0.42 | none | 0.00 | 0.50 | 0.15 | 35.0 | 29463 | 63.8 | 120.92 | 3 |
| all tune days | 1426 | 3.44 | 9.09 | 0.70 | 0.05 | none | 0.00 | 0.50 | 0.15 | 40.0 | 113844 | 67.2 | 107.26 | 9 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.18 / 38.24 / 40.25; November 2026 20.21 / 22.40 / 26.30; December 1–18 2026 14.71 / 18.64 / 25.45; 

### `edge:98` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 24.15 · v2 mean score 28.66 · lowest block November 2026 (per-block m %/30 d: October 2026 36.60, November 2026 25.34, December 1–18 2026 33.38) · phases 4 · net per 1 000 $ mean open 126595 (guard 189319) · coins traded 80 · netted 0.9 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 39.05% | 37.79% | 3905.12 | 1067.96 | 10.68% | 77.8 | 9.41 | 4 | 306 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 5000 | 24.48% | 24.48% | 2448.22 | 669.82 | 6.70% | 76.2 | 8.39 | 5 | 260 | 39 | ×8 (AKEUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 5500 | 19.55% | 32.58% | 1954.79 | 649.26 | 6.49% | 77.0 | 8.21 | 3 | 165 | 40 | ×7 (AVAAIUSDT) | 6 |
| all tune days | 79 | 10000 | 5500 | 83.08% | 31.55% | 8308.12 | 1067.96 | 10.68% | 77.0 | 8.79 | 5 | 731 | 83 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 255.99 | -597.67 | 238, 7798.10 | 68, -3892.98 | 32.77 | -57.25 | 0.57 | 2744.75 (27.45%) | 960.34 (9.60%) | QUSDT |
| November 2026 | 329.01 | -429.94 | 198, 6231.48 | 62, -3783.27 | 31.47 | -61.02 | 0.52 | 1916.39 (19.16%) | 1048.03 (10.48%) | EVAAUSDT |
| December 1–18 2026 | 265.86 | -448.09 | 127, 4355.35 | 38, -2400.56 | 34.29 | -63.17 | 0.54 | 1225.28 (12.25%) | 518.92 (5.19%) | POWERUSDT |
| all tune days | 329.01 | -597.67 | 563, 18384.93 | 168, -10076.81 | 32.66 | -59.98 | 0.54 | 7146.01 (71.46%) | 5044.79 (50.45%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 618 | 3.07 | 5.08 | 1.29 | 0.21 | none | 0.00 | 0.40 | 0.15 | 40.0 | 52716 | 74.1 | 126.38 | 4 |
| November 2026 | 520 | 4.04 | 11.08 | 1.15 | 1.61 | none | 0.00 | 0.50 | 0.15 | 40.0 | 34974 | 70.0 | 94.16 | 4 |
| December 1–18 2026 | 330 | 4.85 | 18.12 | 0.61 | 0.40 | none | 0.00 | 0.55 | 0.20 | 35.0 | 27423 | 71.3 | 118.47 | 4 |
| all tune days | 1468 | 3.81 | 9.92 | 1.09 | 0.67 | none | 0.00 | 0.55 | 0.20 | 40.0 | 115563 | 71.9 | 113.19 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.19 / 37.82 / 39.05; November 2026 24.05 / 25.34 / 26.43; December 1–18 2026 19.01 / 20.03 / 28.94; 

### `edge:99` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 21.88 · v2 mean score 30.03 · lowest block November 2026 (per-block m %/30 d: October 2026 37.52, November 2026 23.47, December 1–18 2026 37.38) · phases 4 · net per 1 000 $ mean open 120918 (guard 189319) · coins traded 80 · netted 1.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 40.29% | 38.99% | 4028.75 | 1015.19 | 10.15% | 78.9 | 12.95 | 3 | 299 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 23.21% | 23.21% | 2320.63 | 931.35 | 9.31% | 74.3 | 6.41 | 4 | 257 | 38 | ×8 (AKEUSDT) | 14 |
| December 1–18 2026 | 18 | 10000 | 5000 | 22.08% | 36.81% | 2208.34 | 606.37 | 6.06% | 77.8 | 9.63 | 3 | 158 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 85.58% | 32.50% | 8557.72 | 1015.19 | 10.15% | 77.0 | 9.50 | 4 | 714 | 80 | ×8 (QUSDT) | 14 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 203.32 | -528.87 | 236, 7522.12 | 63, -3493.37 | 31.87 | -55.45 | 0.57 | 3133.34 (31.33%) | 1449.18 (14.49%) | QUSDT |
| November 2026 | 209.38 | -516.16 | 191, 5880.31 | 66, -3559.68 | 30.79 | -53.93 | 0.57 | 1543.89 (15.44%) | 742.65 (7.43%) | PORTALUSDT |
| December 1–18 2026 | 332.93 | -493.75 | 123, 4375.57 | 35, -2167.23 | 35.57 | -61.92 | 0.57 | 1468.48 (14.68%) | 578.08 (5.78%) | POWERUSDT |
| all tune days | 332.93 | -528.87 | 550, 17778.00 | 164, -9220.28 | 32.32 | -56.22 | 0.57 | 7481.36 (74.81%) | 5565.43 (55.65%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 555 | 4.32 | 13.83 | 1.08 | 0.13 | none | 0.00 | 0.40 | 0.15 | 40.0 | 62490 | 64.5 | 145.18 | 3 |
| November 2026 | 496 | 4.44 | 9.15 | 0.81 | 5.17 | none | 0.00 | 0.40 | 0.20 | 40.0 | 32585 | 71.2 | 93.57 | 10 |
| December 1–18 2026 | 316 | 4.11 | 37.16 | 0.63 | 0.33 | none | 0.00 | 0.50 | 0.15 | 35.0 | 31822 | 69.4 | 139.77 | 3 |
| all tune days | 1367 | 4.32 | 18.58 | 0.88 | 1.55 | none | 0.00 | 0.50 | 0.20 | 40.0 | 125562 | 68.2 | 125.20 | 10 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.35 / 38.77 / 42.35; November 2026 22.55 / 23.47 / 25.73; December 1–18 2026 21.12 / 22.43 / 29.85; 

### `edge:100` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 18.95 · v2 mean score 22.27 · lowest block November 2026 (per-block m %/30 d: October 2026 28.52, November 2026 23.15, December 1–18 2026 26.51) · phases 4 · net per 1 000 $ mean open 182492 (guard 189319) · coins traded 81 · netted 0.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 34.30% | 33.19% | 3429.83 | 1155.36 | 11.55% | 78.3 | 9.24 | 5 | 290 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 21.46% | 21.46% | 2146.35 | 735.84 | 7.36% | 77.6 | 7.55 | 4 | 250 | 38 | ×8 (AKEUSDT) | 13 |
| December 1–18 2026 | 18 | 10000 | 5000 | 10.45% | 17.41% | 1044.68 | 614.11 | 6.14% | 77.3 | 5.99 | 3 | 150 | 40 | ×7 (AVAAIUSDT) | 11 |
| all tune days | 79 | 10000 | 5000 | 66.21% | 25.14% | 6620.86 | 1155.36 | 11.55% | 77.8 | 7.98 | 5 | 690 | 81 | ×8 (QUSDT) | 13 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 163.99 | -858.61 | 227, 6430.79 | 63, -3000.95 | 28.33 | -47.63 | 0.59 | 2438.33 (24.38%) | 775.58 (7.76%) | QUSDT |
| November 2026 | 238.08 | -445.17 | 194, 5095.95 | 56, -2949.60 | 26.27 | -52.67 | 0.50 | 1400.42 (14.00%) | 487.71 (4.88%) | PORTALUSDT |
| December 1–18 2026 | 304.41 | -443.16 | 116, 3007.61 | 34, -1962.93 | 25.93 | -57.73 | 0.45 | 456.56 (4.57%) | -9.84 (-0.10%) | POWERUSDT |
| all tune days | 304.41 | -858.61 | 537, 14534.35 | 153, -7913.49 | 27.07 | -51.72 | 0.52 | 5303.65 (53.04%) | 3374.38 (33.74%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 545 | 0.37 | 4.89 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 99089 | 34.6 | 125.87 | 3 |
| November 2026 | 486 | 0.41 | 3.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 57264 | 37.5 | 88.33 | 9 |
| December 1–18 2026 | 291 | 2.06 | 27.52 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 26953 | 38.8 | 71.80 | 8 |
| all tune days | 1322 | 0.76 | 7.85 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 180663 | 36.6 | 100.16 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 28.85 / 29.47 / 34.30; November 2026 20.65 / 23.15 / 24.99; December 1–18 2026 10.45 / 15.90 / 23.51; 

### `edge:101` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 22.26 · v2 mean score 25.59 · lowest block November 2026 (per-block m %/30 d: October 2026 31.58, November 2026 25.64, December 1–18 2026 26.97) · phases 4 · net per 1 000 $ mean open 186420 (guard 189319) · coins traded 80 · netted 0.3 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 30.78% | 29.79% | 3078.29 | 875.99 | 8.76% | 76.8 | 8.42 | 3 | 293 | 43 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 28.34% | 28.34% | 2833.76 | 598.15 | 5.98% | 81.3 | 12.45 | 3 | 246 | 38 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.75% | 26.25% | 1574.96 | 504.94 | 5.05% | 75.3 | 8.20 | 3 | 166 | 40 | ×7 (AVAAIUSDT) | 9 |
| all tune days | 79 | 10000 | 5000 | 74.87% | 28.43% | 7487.01 | 875.99 | 8.76% | 78.0 | 9.49 | 3 | 705 | 85 | ×9 (EVAAUSDT) | 9 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.95 | -807.98 | 225, 6913.23 | 68, -3834.94 | 30.73 | -56.40 | 0.54 | 1703.33 (17.03%) | -163.57 (-1.64%) | AINUSDT |
| November 2026 | 160.51 | -443.30 | 200, 5189.41 | 46, -2355.65 | 25.95 | -51.21 | 0.51 | 2248.22 (22.48%) | 1184.83 (11.85%) | AGTUSDT |
| December 1–18 2026 | 275.12 | -265.16 | 125, 3429.04 | 41, -1854.08 | 27.43 | -45.22 | 0.61 | 963.65 (9.64%) | 164.84 (1.65%) | POWERUSDT |
| all tune days | 275.12 | -807.98 | 550, 15531.68 | 155, -8044.67 | 28.24 | -51.90 | 0.54 | 6147.80 (61.48%) | 4029.53 (40.30%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 595 | 0.67 | 9.22 | 1.01 | 0.15 | none | 0.00 | 0.40 | 0.15 | 40.0 | 75738 | 40.6 | 103.47 | 3 |
| November 2026 | 496 | 0.40 | 2.24 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 76568 | 37.0 | 114.26 | 5 |
| December 1–18 2026 | 326 | 1.53 | 11.83 | 1.23 | 1.42 | none | 0.00 | 0.50 | 0.15 | 35.0 | 35924 | 43.8 | 96.62 | 3 |
| all tune days | 1417 | 0.78 | 7.13 | 0.71 | 0.24 | none | 0.00 | 0.50 | 0.15 | 45.0 | 187211 | 40.0 | 105.67 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 28.80 / 32.63 / 36.25; November 2026 24.24 / 25.64 / 28.34; December 1–18 2026 12.28 / 16.18 / 25.33; 

### `edge:102` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 20.01 · v2 mean score 27.32 · lowest block November 2026 (per-block m %/30 d: October 2026 33.88, November 2026 22.94, December 1–18 2026 30.39) · phases 4 · net per 1 000 $ mean open 182093 (guard 189319) · coins traded 80 · netted 0.5 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 38.22% | 36.99% | 3822.14 | 1107.91 | 11.08% | 79.3 | 9.16 | 3 | 314 | 45 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 5000 | 22.45% | 22.45% | 2244.62 | 530.67 | 5.31% | 74.0 | 9.23 | 3 | 258 | 39 | ×8 (AKEUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 4500 | 18.09% | 30.15% | 1808.82 | 503.70 | 5.04% | 76.6 | 8.66 | 5 | 175 | 40 | ×7 (AVAAIUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 78.76% | 29.91% | 7875.58 | 1107.91 | 11.08% | 76.8 | 8.93 | 5 | 747 | 84 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 261.88 | -835.06 | 249, 7457.62 | 65, -3635.48 | 29.95 | -55.93 | 0.54 | 2336.65 (23.37%) | 594.66 (5.95%) | QUSDT |
| November 2026 | 286.03 | -374.18 | 191, 5788.64 | 67, -3544.02 | 30.31 | -52.90 | 0.57 | 1686.95 (16.87%) | 784.66 (7.85%) | EVAAUSDT |
| December 1–18 2026 | 246.11 | -443.55 | 134, 3765.52 | 41, -1956.69 | 28.10 | -47.72 | 0.59 | 1183.45 (11.83%) | 578.17 (5.78%) | POWERUSDT |
| all tune days | 286.03 | -835.06 | 574, 17011.78 | 173, -9136.19 | 29.64 | -52.81 | 0.56 | 6375.00 (63.75%) | 4537.47 (45.37%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 620 | 0.00 | 0.00 | 0.65 | 0.33 | none | 0.00 | 0.40 | 0.15 | 40.0 | 84422 | 45.3 | 123.29 | 4 |
| November 2026 | 519 | 0.96 | 5.11 | 0.39 | 3.96 | none | 0.00 | 0.50 | 0.15 | 40.0 | 50860 | 44.1 | 86.50 | 4 |
| December 1–18 2026 | 334 | 2.69 | 17.96 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.15 | 35.0 | 40511 | 44.6 | 108.31 | 4 |
| all tune days | 1473 | 0.95 | 5.58 | 0.41 | 1.29 | none | 0.00 | 0.50 | 0.15 | 40.0 | 176192 | 44.7 | 106.93 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 29.96 / 35.01 / 38.22; November 2026 22.16 / 22.94 / 28.02; December 1–18 2026 14.24 / 18.24 / 27.31; 

### `edge:103` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 14.14 · v2 mean score 21.17 · lowest block November 2026 (per-block m %/30 d: October 2026 31.48, November 2026 16.83, December 1–18 2026 28.80) · phases 4 · net per 1 000 $ mean open 298179 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 29.92% | 28.95% | 2991.54 | 822.04 | 8.22% | 78.0 | 10.42 | 4 | 282 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 16.89% | 16.89% | 1688.59 | 497.66 | 4.98% | 77.8 | 10.42 | 3 | 248 | 38 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.08% | 25.13% | 1507.71 | 261.06 | 2.61% | 71.1 | 11.34 | 3 | 166 | 40 | ×7 (AVAAIUSDT) | 2 |
| all tune days | 79 | 10000 | 5000 | 61.88% | 23.50% | 6187.84 | 822.04 | 8.22% | 76.3 | 10.41 | 4 | 696 | 84 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.09 | -822.04 | 220, 5844.52 | 62, -2852.98 | 26.57 | -46.02 | 0.58 | 2163.38 (21.63%) | 873.09 (8.73%) | AINUSDT |
| November 2026 | 176.22 | -327.48 | 193, 4013.73 | 55, -2325.14 | 20.80 | -42.28 | 0.49 | 1271.94 (12.72%) | 620.34 (6.20%) | PORTALUSDT |
| December 1–18 2026 | 258.73 | -157.51 | 118, 2781.14 | 48, -1273.43 | 23.57 | -26.53 | 0.89 | 995.83 (9.96%) | 416.71 (4.17%) | POWERUSDT |
| all tune days | 258.73 | -822.04 | 531, 12639.39 | 165, -6451.55 | 23.80 | -39.10 | 0.61 | 5298.43 (52.98%) | 3637.77 (36.38%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 571 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 135172 | 22.1 | 104.78 | 3 |
| November 2026 | 490 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 78415 | 21.5 | 68.92 | 5 |
| December 1–18 2026 | 318 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 65370 | 23.1 | 94.82 | 1 |
| all tune days | 1379 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 279777 | 22.1 | 89.74 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 29.92 / 32.53 / 35.20; November 2026 16.09 / 16.83 / 21.47; December 1–18 2026 12.14 / 17.28 / 25.04; 

### `edge:104` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 17.68 · v2 mean score 23.99 · lowest block November 2026 (per-block m %/30 d: October 2026 30.24, November 2026 20.30, December 1–18 2026 29.33) · phases 4 · net per 1 000 $ mean open 307839 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 29.12% | 28.18% | 2911.86 | 792.28 | 7.92% | 77.9 | 8.76 | 4 | 299 | 43 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 21.07% | 21.07% | 2106.58 | 404.31 | 4.04% | 78.7 | 11.69 | 3 | 249 | 38 | ×9 (EVAAUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.38% | 25.63% | 1537.93 | 341.26 | 3.41% | 71.4 | 9.25 | 3 | 168 | 40 | ×7 (AVAAIUSDT) | 8 |
| all tune days | 79 | 10000 | 5000 | 65.56% | 24.90% | 6556.36 | 792.28 | 7.92% | 76.7 | 9.49 | 4 | 716 | 85 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 163.80 | -728.98 | 233, 6137.40 | 66, -3225.54 | 26.34 | -48.87 | 0.54 | 1792.53 (17.93%) | 373.69 (3.74%) | AINUSDT |
| November 2026 | 176.22 | -312.53 | 196, 4271.75 | 53, -2165.17 | 21.79 | -40.85 | 0.53 | 1654.96 (16.55%) | 869.69 (8.70%) | AGTUSDT |
| December 1–18 2026 | 259.55 | -255.35 | 120, 2970.48 | 48, -1432.56 | 24.75 | -29.84 | 0.83 | 1008.40 (10.08%) | 367.08 (3.67%) | POWERUSDT |
| all tune days | 259.55 | -728.98 | 549, 13379.63 | 167, -6823.27 | 24.37 | -40.86 | 0.60 | 5468.90 (54.69%) | 3577.45 (35.77%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 601 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 121894 | 23.9 | 96.90 | 4 |
| November 2026 | 500 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 94967 | 22.2 | 84.26 | 2 |
| December 1–18 2026 | 328 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 62796 | 24.5 | 93.78 | 7 |
| all tune days | 1429 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 280452 | 23.4 | 91.76 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 29.12 / 31.24 / 41.52; November 2026 19.24 / 20.30 / 24.48; December 1–18 2026 12.16 / 17.60 / 22.40; 

### `edge:105` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 20.37 · v2 mean score 26.52 · lowest block November 2026 (per-block m %/30 d: October 2026 33.17, November 2026 22.65, December 1–18 2026 30.05) · phases 4 · net per 1 000 $ mean open 317636 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 30.55% | 29.57% | 3055.46 | 744.98 | 7.45% | 78.3 | 9.41 | 4 | 295 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 23.87% | 23.87% | 2386.87 | 438.96 | 4.39% | 80.2 | 12.08 | 3 | 258 | 39 | ×8 (AKEUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.98% | 28.30% | 1697.71 | 298.02 | 2.98% | 75.3 | 10.50 | 2 | 166 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 71.40% | 27.11% | 7140.04 | 744.98 | 7.45% | 78.3 | 10.36 | 4 | 719 | 84 | ×8 (QUSDT) | 6 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 164.88 | -689.42 | 231, 6164.64 | 64, -3109.18 | 26.69 | -48.58 | 0.55 | 1935.30 (19.35%) | 481.16 (4.81%) | AINUSDT |
| November 2026 | 176.22 | -297.59 | 207, 4503.59 | 51, -2116.73 | 21.76 | -41.50 | 0.52 | 1938.13 (19.38%) | 1109.27 (11.09%) | PORTALUSDT |
| December 1–18 2026 | 260.37 | -254.86 | 125, 3099.27 | 41, -1401.56 | 24.79 | -34.18 | 0.73 | 1124.37 (11.24%) | 502.63 (5.03%) | POWERUSDT |
| all tune days | 260.37 | -689.42 | 563, 13767.51 | 156, -6627.46 | 24.45 | -42.48 | 0.58 | 6048.68 (60.49%) | 4102.01 (41.02%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 596 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 126466 | 24.2 | 102.53 | 4 |
| November 2026 | 513 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 104814 | 22.8 | 93.06 | 2 |
| December 1–18 2026 | 327 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 67344 | 25.2 | 103.84 | 2 |
| all tune days | 1436 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 299093 | 23.9 | 99.44 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 30.55 / 34.27 / 43.02; November 2026 20.42 / 22.65 / 24.99; December 1–18 2026 13.06 / 18.03 / 23.47; 

### `edge:106` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 18.76 · v2 mean score 24.87 · lowest block November 2026 (per-block m %/30 d: October 2026 34.96, November 2026 22.76, December 1–18 2026 28.85) · phases 4 · net per 1 000 $ mean open 300007 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 35.79% | 34.64% | 3579.23 | 598.93 | 5.99% | 78.3 | 13.40 | 3 | 281 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 22.41% | 22.41% | 2240.69 | 433.57 | 4.34% | 78.5 | 13.06 | 3 | 247 | 38 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.11% | 26.85% | 1611.00 | 288.72 | 2.89% | 74.5 | 11.81 | 3 | 165 | 40 | ×7 (AVAAIUSDT) | 2 |
| all tune days | 79 | 10000 | 5000 | 74.31% | 28.22% | 7430.91 | 598.93 | 5.99% | 77.5 | 12.78 | 3 | 693 | 84 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 170.30 | -598.93 | 220, 6095.89 | 61, -2516.66 | 27.71 | -41.26 | 0.67 | 2481.26 (24.81%) | 1113.28 (11.13%) | QUSDT |
| November 2026 | 177.33 | -284.51 | 194, 4327.65 | 53, -2086.96 | 22.31 | -39.38 | 0.57 | 1766.42 (17.66%) | 928.52 (9.29%) | AGTUSDT |
| December 1–18 2026 | 251.63 | -161.58 | 123, 2874.85 | 42, -1263.86 | 23.37 | -30.09 | 0.78 | 1082.17 (10.82%) | 507.53 (5.08%) | POWERUSDT |
| all tune days | 251.63 | -598.93 | 537, 13298.39 | 156, -5867.48 | 24.76 | -37.61 | 0.66 | 6282.68 (62.83%) | 4472.02 (44.72%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 570 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 146146 | 24.5 | 125.59 | 2 |
| November 2026 | 488 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 93213 | 24.0 | 91.83 | 5 |
| December 1–18 2026 | 317 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 62643 | 25.7 | 101.64 | 1 |
| all tune days | 1375 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 302090 | 24.6 | 108.09 | 5 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.75 / 36.13 / 37.70; November 2026 20.81 / 22.76 / 26.51; December 1–18 2026 11.10 / 17.31 / 21.75; 

### `edge:107` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 15.73 · v2 mean score 23.09 · lowest block November 2026 (per-block m %/30 d: October 2026 28.90, November 2026 18.36, December 1–18 2026 30.85) · phases 4 · net per 1 000 $ mean open 320999 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 28.01% | 27.10% | 2800.77 | 851.34 | 8.51% | 76.6 | 8.21 | 3 | 299 | 43 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 18.37% | 18.37% | 1837.08 | 442.31 | 4.42% | 78.8 | 10.74 | 3 | 250 | 38 | ×9 (EVAAUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.96% | 26.60% | 1595.89 | 307.98 | 3.08% | 73.8 | 10.69 | 3 | 168 | 40 | ×7 (AVAAIUSDT) | 7 |
| all tune days | 79 | 10000 | 5000 | 62.34% | 23.67% | 6233.74 | 851.34 | 8.51% | 76.7 | 9.16 | 3 | 717 | 85 | ×9 (EVAAUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.17 | -735.87 | 229, 5997.98 | 70, -3197.22 | 26.19 | -45.67 | 0.57 | 1740.20 (17.40%) | 352.45 (3.52%) | AINUSDT |
| November 2026 | 175.55 | -325.61 | 197, 4144.70 | 53, -2307.61 | 21.04 | -43.54 | 0.48 | 1398.90 (13.99%) | 740.22 (7.40%) | PORTALUSDT |
| December 1–18 2026 | 247.80 | -265.90 | 124, 2947.67 | 44, -1351.78 | 23.77 | -30.72 | 0.77 | 966.81 (9.67%) | 370.19 (3.70%) | POWERUSDT |
| all tune days | 247.80 | -735.87 | 550, 13090.36 | 167, -6856.61 | 23.80 | -41.06 | 0.58 | 5179.03 (51.79%) | 3405.03 (34.05%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 601 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 127811 | 21.9 | 93.20 | 4 |
| November 2026 | 502 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 87532 | 21.0 | 73.19 | 2 |
| December 1–18 2026 | 328 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 71004 | 22.5 | 97.31 | 6 |
| all tune days | 1431 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 287401 | 21.7 | 87.12 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 28.01 / 29.86 / 40.30; November 2026 18.07 / 18.36 / 23.34; December 1–18 2026 12.08 / 18.51 / 23.76; 

### `edge:108` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 14.52 · v2 mean score 22.09 · lowest block November 2026 (per-block m %/30 d: October 2026 30.31, November 2026 18.84, December 1–18 2026 28.83) · phases 4 · net per 1 000 $ mean open 350470 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 26.13% | 25.28% | 2612.67 | 976.64 | 9.77% | 75.5 | 7.33 | 4 | 298 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 18.08% | 18.08% | 1807.93 | 509.78 | 5.10% | 77.2 | 9.38 | 5 | 259 | 39 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.30% | 27.17% | 1630.45 | 266.14 | 2.66% | 72.9 | 11.37 | 2 | 166 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 60.51% | 22.98% | 6051.05 | 976.64 | 9.77% | 75.5 | 8.53 | 5 | 723 | 84 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 131.84 | -885.84 | 225, 5962.65 | 73, -3349.98 | 26.50 | -45.89 | 0.58 | 1634.54 (16.35%) | 330.33 (3.30%) | AINUSDT |
| November 2026 | 170.24 | -338.69 | 200, 4065.87 | 59, -2257.94 | 20.33 | -38.27 | 0.53 | 1414.12 (14.14%) | 769.70 (7.70%) | PORTALUSDT |
| December 1–18 2026 | 245.34 | -266.14 | 121, 2899.89 | 45, -1269.44 | 23.97 | -28.21 | 0.85 | 1024.56 (10.25%) | 468.87 (4.69%) | POWERUSDT |
| all tune days | 245.34 | -885.84 | 546, 12928.41 | 177, -6877.35 | 23.68 | -38.86 | 0.61 | 5111.03 (51.11%) | 3337.09 (33.37%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 599 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 138704 | 18.8 | 87.23 | 4 |
| November 2026 | 515 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 97760 | 18.5 | 70.21 | 4 |
| December 1–18 2026 | 327 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 81279 | 20.1 | 99.72 | 3 |
| all tune days | 1441 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 318729 | 19.0 | 83.98 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 26.13 / 31.32 / 37.27; November 2026 14.42 / 18.84 / 23.06; December 1–18 2026 10.06 / 17.30 / 22.91; 

### `edge:109` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 18.44 · v2 mean score 25.46 · lowest block November 2026 (per-block m %/30 d: October 2026 37.69, November 2026 21.85, December 1–18 2026 28.82) · phases 4 · net per 1 000 $ mean open 126994 (guard 189319) · coins traded 80 · netted 0.4 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 39.66% | 38.38% | 3966.39 | 829.54 | 8.30% | 78.0 | 11.62 | 3 | 287 | 43 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 5000 | 17.63% | 17.63% | 1762.61 | 1039.53 | 10.40% | 75.2 | 5.62 | 4 | 242 | 39 | ×8 (AKEUSDT) | 15 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.09% | 28.49% | 1709.22 | 469.89 | 4.70% | 77.5 | 9.09 | 3 | 151 | 38 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 74.38% | 28.25% | 7438.22 | 1039.53 | 10.40% | 76.9 | 8.83 | 4 | 680 | 82 | ×8 (QUSDT) | 15 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 253.05 | -616.45 | 224, 7482.37 | 63, -3515.98 | 33.40 | -55.81 | 0.60 | 2703.67 (27.04%) | 1176.39 (11.76%) | QUSDT |
| November 2026 | 327.40 | -523.63 | 182, 5741.24 | 60, -3978.63 | 31.55 | -66.31 | 0.48 | 1114.07 (11.14%) | 442.46 (4.42%) | EVAAUSDT |
| December 1–18 2026 | 263.91 | -438.54 | 117, 3853.17 | 34, -2143.95 | 32.93 | -63.06 | 0.52 | 1029.46 (10.29%) | 472.33 (4.72%) | POWERUSDT |
| all tune days | 327.40 | -616.45 | 523, 17076.78 | 157, -9638.56 | 32.65 | -61.39 | 0.53 | 6180.32 (61.80%) | 4595.87 (45.96%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 578 | 2.60 | 4.22 | 0.69 | 0.89 | none | 0.00 | 0.40 | 0.15 | 40.0 | 58849 | 67.4 | 137.25 | 4 |
| November 2026 | 495 | 3.84 | 9.75 | 0.40 | 0.30 | none | 0.00 | 0.50 | 0.15 | 40.0 | 27058 | 65.1 | 71.22 | 9 |
| December 1–18 2026 | 303 | 4.62 | 20.49 | 0.66 | 0.44 | none | 0.00 | 0.50 | 0.15 | 35.0 | 26977 | 63.4 | 112.82 | 3 |
| all tune days | 1376 | 3.49 | 9.27 | 0.58 | 0.50 | none | 0.00 | 0.50 | 0.15 | 40.0 | 113351 | 65.6 | 108.11 | 9 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 35.13 / 38.94 / 39.66; November 2026 17.63 / 21.85 / 24.98; December 1–18 2026 13.08 / 17.29 / 23.39; 

### `edge:110` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 22.88 · v2 mean score 28.29 · lowest block November 2026 (per-block m %/30 d: October 2026 36.14, November 2026 24.69, December 1–18 2026 30.86) · phases 4 · net per 1 000 $ mean open 126802 (guard 189319) · coins traded 79 · netted 0.7 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 38.00% | 36.78% | 3800.17 | 912.67 | 9.13% | 78.6 | 12.97 | 3 | 281 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 25.40% | 25.40% | 2540.08 | 760.12 | 7.60% | 76.0 | 7.30 | 4 | 242 | 38 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.06% | 28.43% | 1705.74 | 482.52 | 4.83% | 75.5 | 8.64 | 4 | 147 | 39 | ×7 (AVAAIUSDT) | 10 |
| all tune days | 79 | 10000 | 5000 | 80.46% | 30.55% | 8045.99 | 912.67 | 9.13% | 77.0 | 9.65 | 4 | 670 | 79 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 204.96 | -583.40 | 221, 6935.38 | 60, -3135.21 | 31.38 | -52.25 | 0.60 | 2914.82 (29.15%) | 1361.28 (13.61%) | AINUSDT |
| November 2026 | 208.49 | -521.77 | 184, 5506.37 | 58, -2966.29 | 29.93 | -51.14 | 0.59 | 1825.02 (18.25%) | 839.07 (8.39%) | PORTALUSDT |
| December 1–18 2026 | 330.84 | -447.69 | 111, 3754.79 | 36, -2049.05 | 33.83 | -56.92 | 0.59 | 1018.65 (10.19%) | 241.07 (2.41%) | POWERUSDT |
| all tune days | 330.84 | -583.40 | 516, 16196.54 | 154, -8150.55 | 31.39 | -52.93 | 0.59 | 6863.85 (68.64%) | 5129.58 (51.30%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 528 | 4.17 | 11.25 | 0.76 | 0.47 | none | 0.00 | 0.40 | 0.15 | 40.0 | 63967 | 59.4 | 143.95 | 3 |
| November 2026 | 469 | 4.26 | 7.47 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.20 | 40.0 | 39303 | 64.6 | 108.32 | 6 |
| December 1–18 2026 | 287 | 4.18 | 37.78 | 0.70 | 0.43 | none | 0.00 | 0.50 | 0.15 | 35.0 | 27251 | 62.6 | 118.87 | 8 |
| all tune days | 1284 | 4.21 | 15.68 | 0.47 | 0.13 | none | 0.00 | 0.50 | 0.20 | 40.0 | 129531 | 62.1 | 125.33 | 6 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 35.61 / 37.34 / 44.04; November 2026 22.65 / 24.69 / 26.26; December 1–18 2026 17.06 / 18.51 / 26.70; 

### `edge:111` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 20.26 · v2 mean score 29.58 · lowest block November 2026 (per-block m %/30 d: October 2026 37.47, November 2026 23.03, December 1–18 2026 34.76) · phases 4 · net per 1 000 $ mean open 122225 (guard 189319) · coins traded 79 · netted 0.9 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 40.20% | 38.90% | 4019.82 | 1014.46 | 10.14% | 78.8 | 12.80 | 3 | 283 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 22.32% | 22.32% | 2231.93 | 935.19 | 9.35% | 75.0 | 6.11 | 3 | 240 | 38 | ×8 (AKEUSDT) | 14 |
| December 1–18 2026 | 18 | 10000 | 5000 | 20.10% | 33.50% | 2009.82 | 600.98 | 6.01% | 77.2 | 9.35 | 3 | 149 | 39 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 82.62% | 31.37% | 8261.58 | 1014.46 | 10.14% | 77.1 | 9.27 | 3 | 672 | 79 | ×8 (QUSDT) | 14 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 203.32 | -528.87 | 223, 7323.48 | 60, -3303.66 | 32.84 | -55.06 | 0.60 | 3079.64 (30.80%) | 1415.76 (14.16%) | QUSDT |
| November 2026 | 209.38 | -516.16 | 180, 5615.38 | 60, -3383.45 | 31.20 | -56.39 | 0.55 | 1500.34 (15.00%) | 623.05 (6.23%) | PORTALUSDT |
| December 1–18 2026 | 332.93 | -493.75 | 115, 4171.79 | 34, -2161.96 | 36.28 | -63.59 | 0.57 | 1351.52 (13.52%) | 509.12 (5.09%) | POWERUSDT |
| all tune days | 332.93 | -528.87 | 518, 17110.65 | 154, -8849.08 | 33.03 | -57.46 | 0.57 | 7296.73 (72.97%) | 5381.44 (53.81%) | PORTALUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 526 | 4.37 | 13.43 | 0.76 | 0.44 | none | 0.00 | 0.40 | 0.15 | 40.0 | 64119 | 62.7 | 152.84 | 4 |
| November 2026 | 467 | 4.71 | 9.51 | 0.43 | 5.98 | none | 0.00 | 0.40 | 0.20 | 40.0 | 32445 | 68.8 | 95.59 | 10 |
| December 1–18 2026 | 303 | 4.29 | 40.83 | 0.66 | 0.36 | none | 0.00 | 0.50 | 0.15 | 35.0 | 29428 | 68.3 | 132.66 | 3 |
| all tune days | 1296 | 4.48 | 19.04 | 0.62 | 1.49 | none | 0.00 | 0.50 | 0.20 | 40.0 | 124636 | 66.3 | 127.49 | 10 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.70 / 38.72 / 46.27; November 2026 20.58 / 23.03 / 26.12; December 1–18 2026 19.35 / 20.86 / 27.61; 

### `edge:112` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 16.98 · v2 mean score 21.59 · lowest block November 2026 (per-block m %/30 d: October 2026 29.03, November 2026 21.92, December 1–18 2026 24.54) · phases 4 · net per 1 000 $ mean open 179439 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 31.81% | 30.78% | 3181.04 | 1138.85 | 11.39% | 80.8 | 8.15 | 3 | 292 | 43 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 18.77% | 18.77% | 1877.28 | 800.11 | 8.00% | 75.3 | 7.88 | 3 | 239 | 39 | ×8 (AKEUSDT) | 12 |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.38% | 23.97% | 1438.11 | 541.40 | 5.41% | 75.5 | 7.77 | 3 | 155 | 38 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 64.96% | 24.67% | 6496.42 | 1138.85 | 11.39% | 77.7 | 7.90 | 3 | 686 | 82 | ×8 (QUSDT) | 12 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 261.33 | -936.79 | 236, 7031.38 | 56, -3850.34 | 29.79 | -68.76 | 0.43 | 1684.00 (16.84%) | 126.57 (1.27%) | QUSDT |
| November 2026 | 282.31 | -445.17 | 180, 5254.57 | 59, -3377.30 | 29.19 | -57.24 | 0.51 | 1194.90 (11.95%) | 247.59 (2.48%) | AGTUSDT |
| December 1–18 2026 | 244.72 | -442.60 | 117, 3356.79 | 38, -1918.68 | 28.69 | -50.49 | 0.57 | 854.47 (8.54%) | 385.93 (3.86%) | POWERUSDT |
| all tune days | 282.31 | -936.79 | 533, 15642.74 | 153, -9146.32 | 29.35 | -59.78 | 0.49 | 4985.83 (49.86%) | 3417.28 (34.17%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 581 | 0.17 | 1.43 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.15 | 40.0 | 79551 | 40.0 | 109.50 | 4 |
| November 2026 | 487 | 0.62 | 3.82 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.15 | 40.0 | 47415 | 39.6 | 77.10 | 6 |
| December 1–18 2026 | 305 | 2.30 | 20.82 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 35.0 | 35540 | 40.5 | 94.30 | 4 |
| all tune days | 1373 | 0.80 | 6.42 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 40.0 | 162630 | 39.9 | 94.63 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 27.54 / 30.00 / 34.18; November 2026 18.77 / 21.92 / 24.23; December 1–18 2026 9.32 / 14.72 / 21.99; 

### `edge:113` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.67 · v2 mean score 24.73 · lowest block November 2026 (per-block m %/30 d: October 2026 30.66, November 2026 24.55, December 1–18 2026 25.04) · phases 4 · net per 1 000 $ mean open 182621 (guard 189319) · coins traded 79 · netted 0.2 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 29.86% | 28.90% | 2986.44 | 853.74 | 8.54% | 75.7 | 8.21 | 3 | 280 | 42 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 26.88% | 26.88% | 2688.09 | 596.81 | 5.97% | 82.1 | 11.97 | 3 | 229 | 36 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.77% | 24.61% | 1476.52 | 536.01 | 5.36% | 74.4 | 7.98 | 3 | 160 | 40 | ×7 (AVAAIUSDT) | 9 |
| all tune days | 79 | 10000 | 5000 | 71.51% | 27.16% | 7151.05 | 853.74 | 8.54% | 77.6 | 9.20 | 3 | 669 | 83 | ×9 (EVAAUSDT) | 9 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.95 | -807.98 | 212, 6749.34 | 68, -3762.90 | 31.84 | -55.34 | 0.58 | 1638.28 (16.38%) | -232.04 (-2.32%) | AINUSDT |
| November 2026 | 160.51 | -443.30 | 188, 4944.89 | 41, -2256.80 | 26.30 | -55.04 | 0.48 | 2147.66 (21.48%) | 1123.67 (11.24%) | EVAAUSDT |
| December 1–18 2026 | 275.12 | -265.16 | 119, 3318.89 | 41, -1842.38 | 27.89 | -44.94 | 0.62 | 919.89 (9.20%) | 133.76 (1.34%) | POWERUSDT |
| all tune days | 275.12 | -807.98 | 519, 15013.13 | 150, -7862.07 | 28.93 | -52.41 | 0.55 | 5811.08 (58.11%) | 3721.44 (37.21%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 566 | 0.71 | 9.50 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.15 | 40.0 | 75646 | 39.5 | 105.53 | 3 |
| November 2026 | 469 | 0.43 | 2.37 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 75114 | 35.8 | 114.63 | 5 |
| December 1–18 2026 | 318 | 1.57 | 12.62 | 1.26 | 1.52 | none | 0.00 | 0.50 | 0.15 | 35.0 | 33880 | 43.6 | 92.86 | 3 |
| all tune days | 1353 | 0.81 | 7.46 | 0.30 | 0.31 | none | 0.00 | 0.50 | 0.15 | 45.0 | 183307 | 39.0 | 105.71 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 26.46 / 31.68 / 38.96; November 2026 22.36 / 24.55 / 26.88; December 1–18 2026 10.78 / 15.03 / 23.70; 

### `edge:114` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 18.80 · v2 mean score 26.11 · lowest block November 2026 (per-block m %/30 d: October 2026 33.29, November 2026 22.13, December 1–18 2026 28.52) · phases 4 · net per 1 000 $ mean open 179692 (guard 189319) · coins traded 79 · netted 0.4 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 31.40% | 30.39% | 3140.34 | 802.30 | 8.02% | 75.9 | 8.91 | 3 | 274 | 43 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 26.79% | 26.79% | 2679.23 | 564.55 | 5.65% | 80.5 | 11.95 | 3 | 236 | 38 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.40% | 29.00% | 1740.01 | 373.05 | 3.73% | 75.9 | 9.71 | 3 | 158 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 75.60% | 28.71% | 7559.58 | 802.30 | 8.02% | 77.5 | 9.97 | 3 | 668 | 83 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.31 | -759.89 | 208, 6850.10 | 66, -3709.76 | 32.93 | -56.21 | 0.59 | 1791.32 (17.91%) | -82.27 (-0.82%) | AINUSDT |
| November 2026 | 161.84 | -323.05 | 190, 4974.95 | 46, -2295.72 | 26.18 | -49.91 | 0.52 | 2113.98 (21.14%) | 1241.21 (12.41%) | EVAAUSDT |
| December 1–18 2026 | 275.94 | -264.67 | 120, 3478.89 | 38, -1738.88 | 28.99 | -45.76 | 0.63 | 1132.62 (11.33%) | 322.16 (3.22%) | POWERUSDT |
| all tune days | 275.94 | -759.89 | 518, 15303.94 | 150, -7744.36 | 29.54 | -51.63 | 0.57 | 6191.81 (61.92%) | 4100.78 (41.01%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 560 | 1.25 | 11.89 | 0.36 | 0.26 | none | 0.00 | 0.40 | 0.15 | 40.0 | 77480 | 40.5 | 112.16 | 3 |
| November 2026 | 481 | 0.42 | 2.37 | 0.83 | 6.91 | none | 0.00 | 0.40 | 0.10 | 40.0 | 70734 | 37.9 | 111.40 | 4 |
| December 1–18 2026 | 317 | 1.89 | 10.80 | 1.26 | 1.29 | none | 0.00 | 0.50 | 0.15 | 35.0 | 38465 | 45.2 | 109.78 | 1 |
| all tune days | 1358 | 1.10 | 8.27 | 0.74 | 2.85 | none | 0.00 | 0.50 | 0.15 | 40.0 | 186217 | 40.6 | 111.33 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 27.55 / 34.40 / 39.92; November 2026 20.12 / 22.13 / 26.79; December 1–18 2026 12.60 / 17.11 / 25.75; 

### `edge:115` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 12.14 · v2 mean score 19.47 · lowest block November 2026 (per-block m %/30 d: October 2026 29.16, November 2026 15.26, December 1–18 2026 27.24) · phases 4 · net per 1 000 $ mean open 283196 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 27.79% | 26.90% | 2779.19 | 822.04 | 8.22% | 77.4 | 9.76 | 4 | 270 | 42 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 16.41% | 16.41% | 1640.89 | 496.34 | 4.96% | 78.5 | 9.61 | 3 | 233 | 36 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.36% | 23.94% | 1436.14 | 254.12 | 2.54% | 69.8 | 11.21 | 3 | 159 | 40 | ×7 (AVAAIUSDT) | 2 |
| all tune days | 79 | 10000 | 5000 | 58.56% | 22.24% | 5856.23 | 822.04 | 8.22% | 76.0 | 9.89 | 4 | 662 | 82 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.09 | -822.04 | 209, 5602.59 | 61, -2823.40 | 26.81 | -46.29 | 0.58 | 1974.77 (19.75%) | 677.36 (6.77%) | AINUSDT |
| November 2026 | 176.22 | -327.48 | 183, 3814.78 | 50, -2173.89 | 20.85 | -43.48 | 0.48 | 1290.72 (12.91%) | 612.77 (6.13%) | PORTALUSDT |
| December 1–18 2026 | 258.73 | -157.51 | 111, 2692.98 | 48, -1256.83 | 24.26 | -26.18 | 0.93 | 955.38 (9.55%) | 383.24 (3.83%) | POWERUSDT |
| all tune days | 258.73 | -822.04 | 503, 12110.35 | 159, -6254.12 | 24.08 | -39.33 | 0.61 | 5018.22 (50.18%) | 3427.64 (34.28%) | BULLAUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 547 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 129689 | 21.4 | 101.62 | 4 |
| November 2026 | 466 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 79250 | 20.7 | 70.42 | 5 |
| December 1–18 2026 | 310 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 62794 | 22.9 | 92.65 | 1 |
| all tune days | 1323 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 272599 | 21.5 | 88.53 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 27.79 / 30.14 / 34.70; November 2026 13.80 / 15.26 / 20.03; December 1–18 2026 11.29 / 16.35 / 24.09; 

### `edge:116` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 14.73 · v2 mean score 22.78 · lowest block November 2026 (per-block m %/30 d: October 2026 29.57, November 2026 18.06, December 1–18 2026 27.58) · phases 4 · net per 1 000 $ mean open 299554 (guard 189319) · coins traded 79 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 29.42% | 28.47% | 2942.40 | 792.28 | 7.92% | 77.5 | 9.13 | 4 | 284 | 42 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 19.43% | 19.43% | 1943.27 | 402.99 | 4.03% | 78.9 | 10.60 | 3 | 232 | 36 | ×9 (EVAAUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.56% | 24.26% | 1455.79 | 372.48 | 3.72% | 70.2 | 9.02 | 3 | 161 | 40 | ×7 (AVAAIUSDT) | 8 |
| all tune days | 79 | 10000 | 5000 | 63.41% | 24.08% | 6341.46 | 792.28 | 7.92% | 76.2 | 9.37 | 4 | 677 | 83 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 163.80 | -728.98 | 220, 5872.23 | 64, -2929.83 | 26.69 | -45.78 | 0.58 | 1857.38 (18.57%) | 431.50 (4.31%) | AINUSDT |
| November 2026 | 176.22 | -312.53 | 183, 3984.72 | 49, -2041.45 | 21.77 | -41.66 | 0.52 | 1545.08 (15.45%) | 792.30 (7.92%) | EVAAUSDT |
| December 1–18 2026 | 259.55 | -255.35 | 113, 2871.73 | 48, -1415.94 | 25.41 | -29.50 | 0.86 | 960.50 (9.61%) | 326.88 (3.27%) | POWERUSDT |
| all tune days | 259.55 | -728.98 | 516, 12728.68 | 161, -6387.22 | 24.67 | -39.67 | 0.62 | 5286.99 (52.87%) | 3469.75 (34.70%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 571 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 128326 | 22.9 | 103.06 | 4 |
| November 2026 | 473 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 90709 | 21.4 | 82.17 | 2 |
| December 1–18 2026 | 319 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 59983 | 24.3 | 91.27 | 2 |
| all tune days | 1363 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 279819 | 22.7 | 93.05 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 29.42 / 30.56 / 41.59; November 2026 16.44 / 18.06 / 23.11; December 1–18 2026 10.92 / 16.55 / 21.27; 

### `edge:117` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 16.61 · v2 mean score 24.56 · lowest block November 2026 (per-block m %/30 d: October 2026 32.65, November 2026 19.96, December 1–18 2026 28.28) · phases 4 · net per 1 000 $ mean open 310261 (guard 189319) · coins traded 79 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 31.01% | 30.01% | 3100.85 | 744.98 | 7.45% | 78.1 | 9.82 | 4 | 279 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4000 | 22.27% | 22.27% | 2227.21 | 437.64 | 4.38% | 80.6 | 11.11 | 3 | 242 | 38 | ×8 (AKEUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.15% | 26.92% | 1614.91 | 291.07 | 2.91% | 74.2 | 10.31 | 2 | 159 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 69.43% | 26.37% | 6942.97 | 744.98 | 7.45% | 78.1 | 10.26 | 4 | 680 | 83 | ×8 (QUSDT) | 5 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 164.88 | -689.42 | 218, 5896.49 | 61, -2795.64 | 27.05 | -45.83 | 0.59 | 2005.00 (20.05%) | 543.84 (5.44%) | AINUSDT |
| November 2026 | 176.22 | -297.59 | 195, 4225.31 | 47, -1998.10 | 21.67 | -42.51 | 0.51 | 1784.47 (17.84%) | 1026.32 (10.26%) | EVAAUSDT |
| December 1–18 2026 | 260.37 | -254.86 | 118, 2999.88 | 41, -1384.97 | 25.42 | -33.78 | 0.75 | 1076.75 (10.77%) | 462.71 (4.63%) | POWERUSDT |
| all tune days | 260.37 | -689.42 | 531, 13121.68 | 149, -6178.71 | 24.71 | -41.47 | 0.60 | 5874.59 (58.75%) | 3997.51 (39.98%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 565 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 134275 | 23.1 | 109.76 | 3 |
| November 2026 | 487 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 101116 | 22.0 | 91.47 | 2 |
| December 1–18 2026 | 318 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 64626 | 25.0 | 101.57 | 4 |
| all tune days | 1370 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 300302 | 23.1 | 101.36 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.01 / 33.74 / 42.77; November 2026 16.73 / 19.96 / 23.42; December 1–18 2026 11.63 / 16.97 / 22.21; 

### `edge:118` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 16.55 · v2 mean score 23.07 · lowest block November 2026 (per-block m %/30 d: October 2026 33.10, November 2026 20.67, December 1–18 2026 27.12) · phases 4 · net per 1 000 $ mean open 289835 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 34.00% | 32.90% | 3399.62 | 598.93 | 5.99% | 77.4 | 12.85 | 3 | 270 | 42 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 20.97% | 20.97% | 2097.48 | 432.25 | 4.32% | 78.9 | 11.94 | 3 | 232 | 36 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.41% | 25.69% | 1541.13 | 281.73 | 2.82% | 74.2 | 11.73 | 3 | 159 | 40 | ×7 (AVAAIUSDT) | 2 |
| all tune days | 79 | 10000 | 5000 | 70.38% | 26.73% | 7038.23 | 598.93 | 5.99% | 77.2 | 12.21 | 3 | 661 | 82 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 170.30 | -598.93 | 209, 5892.80 | 61, -2493.18 | 28.20 | -40.87 | 0.69 | 2300.88 (23.01%) | 951.28 (9.51%) | QUSDT |
| November 2026 | 177.33 | -284.51 | 183, 4083.32 | 49, -1985.84 | 22.31 | -40.53 | 0.55 | 1675.94 (16.76%) | 867.64 (8.68%) | EVAAUSDT |
| December 1–18 2026 | 251.63 | -161.58 | 118, 2791.86 | 41, -1250.73 | 23.66 | -30.51 | 0.78 | 1049.53 (10.50%) | 484.02 (4.84%) | POWERUSDT |
| all tune days | 251.63 | -598.93 | 510, 12767.98 | 151, -5729.75 | 25.04 | -37.95 | 0.66 | 5889.23 (58.89%) | 4265.86 (42.66%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 547 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 142665 | 23.8 | 124.30 | 3 |
| November 2026 | 464 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 89897 | 23.3 | 90.41 | 5 |
| December 1–18 2026 | 310 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 60354 | 25.5 | 99.43 | 1 |
| all tune days | 1321 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 292904 | 24.0 | 106.56 | 5 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.54 / 34.20 / 37.17; November 2026 18.19 / 20.67 / 25.03; December 1–18 2026 10.07 / 16.27 / 20.50; 

### `edge:119` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 13.25 · v2 mean score 22.03 · lowest block November 2026 (per-block m %/30 d: October 2026 28.04, November 2026 16.61, December 1–18 2026 29.04) · phases 4 · net per 1 000 $ mean open 314114 (guard 189319) · coins traded 79 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 28.42% | 27.51% | 2842.24 | 831.85 | 8.32% | 76.1 | 8.62 | 3 | 284 | 42 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 17.70% | 17.70% | 1769.61 | 441.00 | 4.41% | 79.4 | 10.05 | 3 | 233 | 36 | ×9 (EVAAUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.20% | 25.33% | 1520.03 | 328.98 | 3.29% | 72.7 | 10.49 | 3 | 161 | 40 | ×7 (AVAAIUSDT) | 7 |
| all tune days | 79 | 10000 | 5000 | 61.32% | 23.29% | 6131.88 | 831.85 | 8.32% | 76.4 | 9.21 | 3 | 678 | 83 | ×9 (EVAAUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.17 | -735.87 | 216, 5735.01 | 68, -2892.77 | 26.55 | -42.54 | 0.62 | 1813.65 (18.14%) | 418.76 (4.19%) | AINUSDT |
| November 2026 | 175.55 | -325.61 | 185, 3938.67 | 48, -2169.06 | 21.29 | -45.19 | 0.47 | 1391.18 (13.91%) | 680.47 (6.80%) | EVAAUSDT |
| December 1–18 2026 | 247.80 | -265.90 | 117, 2855.18 | 44, -1335.16 | 24.40 | -30.34 | 0.80 | 923.55 (9.24%) | 333.20 (3.33%) | POWERUSDT |
| all tune days | 247.80 | -735.87 | 518, 12528.87 | 160, -6396.98 | 24.19 | -39.98 | 0.60 | 5107.83 (51.08%) | 3356.79 (33.57%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 571 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 135065 | 21.0 | 99.55 | 4 |
| November 2026 | 475 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 87776 | 20.2 | 74.51 | 2 |
| December 1–18 2026 | 319 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 68235 | 22.3 | 95.30 | 6 |
| all tune days | 1365 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 292145 | 21.0 | 89.84 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 28.27 / 28.97 / 40.28; November 2026 15.35 / 16.61 / 22.05; December 1–18 2026 10.68 / 17.43 / 22.64; 

### `edge:120` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:2880:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 11.80 · v2 mean score 20.68 · lowest block November 2026 (per-block m %/30 d: October 2026 29.43, November 2026 17.05, December 1–18 2026 27.29) · phases 4 · net per 1 000 $ mean open 345469 (guard 189319) · coins traded 79 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 26.76% | 25.89% | 2675.80 | 976.64 | 9.77% | 75.9 | 7.57 | 3 | 282 | 43 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 17.54% | 17.54% | 1754.35 | 508.47 | 5.08% | 78.2 | 8.82 | 5 | 243 | 38 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.70% | 26.17% | 1570.46 | 266.14 | 2.66% | 71.7 | 11.24 | 2 | 159 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 60.01% | 22.79% | 6000.62 | 976.64 | 9.77% | 75.7 | 8.49 | 5 | 684 | 83 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 131.84 | -885.84 | 214, 5699.66 | 68, -3023.85 | 26.63 | -44.47 | 0.60 | 1712.99 (17.13%) | 400.30 (4.00%) | AINUSDT |
| November 2026 | 170.24 | -338.69 | 190, 3856.28 | 53, -2101.93 | 20.30 | -39.66 | 0.51 | 1388.53 (13.89%) | 719.03 (7.19%) | EVAAUSDT |
| December 1–18 2026 | 245.34 | -266.14 | 114, 2823.28 | 45, -1252.82 | 24.77 | -27.84 | 0.89 | 988.11 (9.88%) | 435.84 (4.36%) | POWERUSDT |
| all tune days | 245.34 | -885.84 | 518, 12379.22 | 166, -6378.60 | 23.90 | -38.43 | 0.62 | 5074.61 (50.75%) | 3450.79 (34.51%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 568 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 148553 | 18.0 | 94.22 | 4 |
| November 2026 | 489 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 98839 | 17.7 | 71.75 | 4 |
| December 1–18 2026 | 318 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 79069 | 19.9 | 98.77 | 3 |
| all tune days | 1375 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 327295 | 18.3 | 87.28 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 26.76 / 30.41 / 36.97; November 2026 11.36 / 17.05 / 21.85; December 1–18 2026 8.66 / 16.37 / 21.86; 

### `edge:121` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 26.91 · v2 mean score 32.89 · lowest block November 2026 (per-block m %/30 d: October 2026 39.47, November 2026 30.39, December 1–18 2026 37.86) · phases 4 · net per 1 000 $ mean open 125080 (guard 189319) · coins traded 84 · netted 1.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 42.49% | 41.12% | 4249.13 | 969.25 | 9.69% | 79.1 | 11.11 | 3 | 354 | 46 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 5000 | 24.84% | 24.84% | 2484.14 | 1043.82 | 10.44% | 74.7 | 7.18 | 4 | 293 | 39 | ×8 (AKEUSDT) | 14 |
| December 1–18 2026 | 18 | 10000 | 5000 | 23.94% | 39.90% | 2394.04 | 493.98 | 4.94% | 78.1 | 12.29 | 2 | 187 | 39 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 91.27% | 34.66% | 9127.31 | 1043.82 | 10.44% | 77.3 | 9.93 | 4 | 834 | 85 | ×8 (QUSDT) | 14 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 253.05 | -616.45 | 280, 8724.94 | 74, -4475.81 | 31.16 | -60.48 | 0.52 | 3053.68 (30.54%) | 1408.70 (14.09%) | AINUSDT |
| November 2026 | 327.40 | -523.63 | 219, 7003.72 | 74, -4519.58 | 31.98 | -61.08 | 0.52 | 1750.96 (17.51%) | 743.48 (7.43%) | EVAAUSDT |
| December 1–18 2026 | 263.91 | -479.05 | 146, 4654.43 | 41, -2260.39 | 31.88 | -55.13 | 0.58 | 1537.25 (15.37%) | 920.64 (9.21%) | POWERUSDT |
| all tune days | 327.40 | -616.45 | 645, 20383.09 | 189, -11255.78 | 31.60 | -59.55 | 0.53 | 7818.16 (78.18%) | 5754.96 (57.55%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 730 | 2.33 | 4.38 | 1.37 | 0.53 | none | 0.00 | 0.40 | 0.20 | 40.0 | 51447 | 82.6 | 116.41 | 3 |
| November 2026 | 597 | 3.18 | 6.94 | 0.34 | 0.10 | none | 0.00 | 0.50 | 0.20 | 40.0 | 31831 | 78.0 | 83.22 | 8 |
| December 1–18 2026 | 374 | 4.28 | 13.74 | 1.07 | 1.45 | none | 0.00 | 0.50 | 0.15 | 35.0 | 33096 | 72.3 | 128.02 | 1 |
| all tune days | 1701 | 3.06 | 7.53 | 0.94 | 0.11 | none | 0.00 | 0.50 | 0.20 | 40.0 | 116231 | 78.5 | 107.32 | 8 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 37.83 / 40.79 / 48.84; November 2026 24.84 / 30.39 / 30.80; December 1–18 2026 17.79 / 22.72 / 30.00; 

### `edge:122` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 29.01 · v2 mean score 34.92 · lowest block November 2026 (per-block m %/30 d: October 2026 39.50, November 2026 30.97, December 1–18 2026 39.05) · phases 4 · net per 1 000 $ mean open 122090 (guard 189319) · coins traded 83 · netted 1.7 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 43.45% | 42.05% | 4344.93 | 1227.77 | 12.28% | 78.2 | 9.27 | 4 | 367 | 47 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 5000 | 29.19% | 29.19% | 2919.30 | 654.88 | 6.55% | 73.0 | 9.01 | 5 | 311 | 39 | ×8 (AKEUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 5000 | 23.12% | 38.53% | 2311.91 | 740.30 | 7.40% | 77.4 | 9.61 | 3 | 199 | 40 | ×7 (AVAAIUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 95.76% | 36.37% | 9576.15 | 1227.77 | 12.28% | 76.2 | 9.26 | 5 | 877 | 85 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 255.99 | -597.67 | 287, 8933.55 | 80, -4588.62 | 31.13 | -57.36 | 0.54 | 3064.91 (30.65%) | 954.70 (9.55%) | AINUSDT |
| November 2026 | 329.01 | -429.94 | 227, 7215.12 | 84, -4295.82 | 31.78 | -51.14 | 0.62 | 2384.94 (23.85%) | 1444.12 (14.44%) | AGTUSDT |
| December 1–18 2026 | 265.86 | -487.91 | 154, 4900.98 | 45, -2589.07 | 31.82 | -57.53 | 0.55 | 1405.20 (14.05%) | 685.28 (6.85%) | POWERUSDT |
| all tune days | 329.01 | -597.67 | 668, 21049.66 | 209, -11473.51 | 31.51 | -54.90 | 0.57 | 7898.82 (78.99%) | 5660.62 (56.61%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 755 | 2.91 | 6.08 | 2.12 | 6.88 | none | 0.00 | 0.40 | 0.20 | 40.0 | 49573 | 87.6 | 115.10 | 4 |
| November 2026 | 617 | 3.57 | 9.48 | 0.97 | 1.66 | none | 0.00 | 0.50 | 0.20 | 40.0 | 35454 | 82.3 | 94.63 | 2 |
| December 1–18 2026 | 391 | 4.60 | 14.40 | 1.02 | 1.48 | none | 0.00 | 0.50 | 0.20 | 35.0 | 28982 | 79.8 | 118.26 | 4 |
| all tune days | 1763 | 3.52 | 9.13 | 1.47 | 3.98 | none | 0.00 | 0.50 | 0.20 | 40.0 | 114224 | 83.8 | 108.63 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 36.44 / 40.82 / 48.60; November 2026 29.19 / 30.97 / 33.10; December 1–18 2026 22.69 / 23.43 / 33.12; 

### `edge:123` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 27.72 · v2 mean score 37.01 · lowest block November 2026 (per-block m %/30 d: October 2026 40.74, November 2026 30.91, December 1–18 2026 42.03) · phases 4 · net per 1 000 $ mean open 117144 (guard 189319) · coins traded 83 · netted 2.5 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 47.33% | 45.81% | 4733.42 | 1018.78 | 10.19% | 78.2 | 10.94 | 3 | 376 | 47 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 5000 | 28.58% | 28.58% | 2857.66 | 857.50 | 8.58% | 71.7 | 8.66 | 4 | 318 | 39 | ×8 (AKEUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 5000 | 24.50% | 40.84% | 2450.30 | 673.35 | 6.73% | 77.8 | 10.40 | 3 | 203 | 40 | ×7 (AVAAIUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 100.41% | 38.13% | 10041.38 | 1018.78 | 10.19% | 75.8 | 10.08 | 4 | 897 | 85 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 259.86 | -536.58 | 294, 9115.04 | 82, -4381.62 | 31.00 | -53.43 | 0.58 | 3451.41 (34.51%) | 1206.90 (12.07%) | AINUSDT |
| November 2026 | 329.66 | -426.22 | 228, 7416.72 | 90, -4559.06 | 32.53 | -50.66 | 0.64 | 2312.31 (23.12%) | 1408.32 (14.08%) | EVAAUSDT |
| December 1–18 2026 | 267.25 | -443.19 | 158, 4953.86 | 45, -2503.56 | 31.35 | -55.63 | 0.56 | 1589.02 (15.89%) | 796.33 (7.96%) | POWERUSDT |
| all tune days | 329.66 | -536.58 | 680, 21485.62 | 217, -11444.24 | 31.60 | -52.74 | 0.60 | 8437.41 (84.37%) | 6079.58 (60.80%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 763 | 3.54 | 10.86 | 3.67 | 6.25 | none | 0.00 | 0.40 | 0.20 | 40.0 | 52383 | 90.4 | 124.07 | 4 |
| November 2026 | 621 | 4.67 | 15.35 | 2.25 | 0.64 | none | 0.00 | 0.50 | 0.20 | 40.0 | 33515 | 85.3 | 92.03 | 4 |
| December 1–18 2026 | 390 | 4.62 | 13.59 | 1.03 | 1.32 | none | 0.00 | 0.50 | 0.20 | 35.0 | 29977 | 81.7 | 125.66 | 4 |
| all tune days | 1774 | 4.17 | 12.80 | 2.59 | 3.45 | none | 0.00 | 0.50 | 0.20 | 40.0 | 116136 | 86.5 | 113.21 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 35.98 / 42.09 / 51.20; November 2026 27.04 / 30.91 / 33.44; December 1–18 2026 24.50 / 25.22 / 32.90; 

### `edge:124` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 24.08 · v2 mean score 29.51 · lowest block November 2026 (per-block m %/30 d: October 2026 34.26, November 2026 30.44, December 1–18 2026 31.43) · phases 4 · net per 1 000 $ mean open 196056 (guard 189319) · coins traded 84 · netted 0.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 44.34% | 42.91% | 4433.87 | 1243.18 | 12.43% | 77.2 | 11.04 | 4 | 359 | 46 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 28.88% | 28.88% | 2887.82 | 557.93 | 5.58% | 78.9 | 11.16 | 4 | 298 | 39 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 13.57% | 22.62% | 1357.05 | 557.72 | 5.58% | 76.9 | 7.22 | 4 | 182 | 41 | ×10 (POWERUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 86.79% | 32.96% | 8678.74 | 1243.18 | 12.43% | 77.7 | 10.11 | 4 | 839 | 84 | ×10 (POWERUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 147.21 | -858.61 | 277, 8097.42 | 82, -3663.55 | 29.23 | -44.68 | 0.65 | 3229.64 (32.30%) | 1191.08 (11.91%) | AGTUSDT |
| November 2026 | 238.08 | -293.48 | 235, 6003.02 | 63, -3115.20 | 25.54 | -49.45 | 0.52 | 2030.06 (20.30%) | 1088.75 (10.89%) | PORTALUSDT |
| December 1–18 2026 | 304.41 | -443.16 | 140, 3535.88 | 42, -2178.83 | 25.26 | -51.88 | 0.49 | 819.00 (8.19%) | 188.31 (1.88%) | POWERUSDT |
| all tune days | 304.41 | -858.61 | 652, 17636.32 | 187, -8957.59 | 27.05 | -47.90 | 0.56 | 6861.15 (68.61%) | 4717.53 (47.18%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 712 | 0.28 | 3.79 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.15 | 40.0 | 100416 | 44.2 | 124.55 | 3 |
| November 2026 | 572 | 0.35 | 2.23 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 68221 | 42.3 | 100.97 | 3 |
| December 1–18 2026 | 360 | 1.67 | 21.19 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 50.0 | 28830 | 47.1 | 75.39 | 3 |
| all tune days | 1644 | 0.61 | 5.99 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 50.0 | 196678 | 44.1 | 105.58 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 30.41 / 35.40 / 44.34; November 2026 26.58 / 30.44 / 35.04; December 1–18 2026 13.57 / 18.86 / 29.36; 

### `edge:125` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 26.13 · v2 mean score 32.76 · lowest block November 2026 (per-block m %/30 d: October 2026 40.00, November 2026 32.66, December 1–18 2026 33.10) · phases 4 · net per 1 000 $ mean open 188843 (guard 189319) · coins traded 83 · netted 0.6 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 42.32% | 40.96% | 4232.42 | 1431.80 | 14.32% | 77.4 | 8.76 | 5 | 371 | 47 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 31.10% | 31.10% | 3110.33 | 648.26 | 6.48% | 75.8 | 11.90 | 4 | 306 | 39 | ×8 (AKEUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 5000 | 20.57% | 34.28% | 2057.04 | 516.04 | 5.16% | 78.4 | 9.36 | 2 | 199 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 94.00% | 35.70% | 9399.79 | 1431.80 | 14.32% | 77.1 | 9.57 | 5 | 876 | 85 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 261.51 | -905.30 | 287, 8509.39 | 84, -4276.97 | 29.65 | -50.92 | 0.58 | 2780.29 (27.80%) | 898.16 (8.98%) | QUSDT |
| November 2026 | 284.89 | -377.89 | 232, 6871.10 | 74, -3760.77 | 29.62 | -50.82 | 0.58 | 2122.97 (21.23%) | 1072.93 (10.73%) | AGTUSDT |
| December 1–18 2026 | 245.55 | -490.42 | 156, 4302.96 | 43, -2245.92 | 27.58 | -52.23 | 0.53 | 1311.49 (13.11%) | 598.67 (5.99%) | POWERUSDT |
| all tune days | 284.89 | -905.30 | 675, 19683.45 | 201, -10283.66 | 29.16 | -51.16 | 0.57 | 7864.32 (78.64%) | 5189.84 (51.90%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 761 | 0.00 | 0.00 | 1.05 | 0.73 | none | 0.00 | 0.40 | 0.15 | 40.0 | 81693 | 51.8 | 111.23 | 3 |
| November 2026 | 617 | 0.49 | 2.31 | 0.32 | 2.86 | none | 0.00 | 0.40 | 0.15 | 40.0 | 62725 | 49.6 | 100.82 | 4 |
| December 1–18 2026 | 394 | 2.28 | 15.79 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 35.0 | 41403 | 49.7 | 104.42 | 3 |
| all tune days | 1772 | 0.68 | 4.22 | 0.56 | 1.27 | none | 0.00 | 0.50 | 0.15 | 40.0 | 186206 | 50.5 | 106.09 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 29.30 / 41.34 / 42.46; November 2026 30.66 / 32.66 / 37.04; December 1–18 2026 14.83 / 19.86 / 31.02; 

### `edge:126` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 25.56 · v2 mean score 34.00 · lowest block November 2026 (per-block m %/30 d: October 2026 42.56, November 2026 29.49, December 1–18 2026 35.55) · phases 4 · net per 1 000 $ mean open 184438 (guard 189319) · coins traded 83 · netted 1.4 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `500` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.93% | 31.87% | 3293.39 | 1104.32 | 11.04% | 75.5 | 7.90 | 4 | 392 | 46 | ×8 (1000000BOBUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 29.94% | 29.94% | 2993.73 | 520.92 | 5.21% | 76.7 | 11.30 | 4 | 296 | 41 | ×7 (EVAAUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 31.99% | 53.32% | 3199.12 | 287.00 | 2.87% | 76.1 | 14.16 | 3 | 226 | 41 | ×7 (AVAAIUSDT) | 2 |
| all tune days | 79 | 10000 | 5000 | 94.86% | 36.02% | 9486.24 | 1104.32 | 11.04% | 76.0 | 10.31 | 4 | 914 | 88 | ×8 (1000000BOBUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 276.61 | -753.58 | 296, 8538.30 | 96, -5244.91 | 28.85 | -54.63 | 0.53 | 2011.58 (20.12%) | 494.63 (4.95%) | QUSDT |
| November 2026 | 255.81 | -318.03 | 227, 6492.40 | 69, -3498.66 | 28.60 | -50.71 | 0.56 | 2451.05 (24.51%) | 1509.73 (15.10%) | PORTALUSDT |
| December 1–18 2026 | 276.49 | -263.95 | 172, 4954.93 | 54, -1755.81 | 28.81 | -32.52 | 0.89 | 2214.39 (22.14%) | 1316.38 (13.16%) | LYNUSDT |
| all tune days | 276.61 | -753.58 | 695, 19985.63 | 219, -10499.39 | 28.76 | -47.94 | 0.60 | 8179.25 (81.79%) | 6211.49 (62.11%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 803 | 0.37 | 9.47 | 1.99 | 0.72 | none | 0.00 | 0.40 | 0.15 | 40.0 | 57957 | 56.8 | 82.03 | 2 |
| November 2026 | 614 | 0.49 | 2.88 | 1.95 | 4.93 | none | 0.00 | 0.45 | 0.15 | 35.0 | 63549 | 47.1 | 97.52 | 4 |
| December 1–18 2026 | 419 | 1.91 | 6.09 | 0.48 | 0.50 | none | 0.00 | 0.50 | 0.15 | 35.0 | 61440 | 52.1 | 152.70 | 1 |
| all tune days | 1836 | 0.76 | 6.25 | 1.63 | 1.14 | none | 0.00 | 0.50 | 0.15 | 40.0 | 182247 | 52.1 | 103.34 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.93 / 43.98 / 46.12; November 2026 26.75 / 29.49 / 35.79; December 1–18 2026 16.01 / 21.33 / 31.99; 

### `edge:127` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.35 · v2 mean score 25.51 · lowest block November 2026 (per-block m %/30 d: October 2026 36.98, November 2026 23.03, December 1–18 2026 31.97) · phases 4 · net per 1 000 $ mean open 303133 (guard 189319) · coins traded 84 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 37.93% | 36.71% | 3793.10 | 887.49 | 8.87% | 78.6 | 11.72 | 4 | 350 | 45 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 24.01% | 24.01% | 2400.66 | 310.64 | 3.11% | 77.0 | 15.88 | 3 | 296 | 38 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.47% | 27.45% | 1647.04 | 338.73 | 3.39% | 70.0 | 9.56 | 3 | 203 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 78.41% | 29.78% | 7840.80 | 887.49 | 8.87% | 76.0 | 11.67 | 4 | 849 | 86 | ×9 (EVAAUSDT) | 4 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.09 | -822.04 | 275, 7158.20 | 75, -3365.09 | 26.03 | -44.87 | 0.58 | 2840.58 (28.41%) | 1627.74 (16.28%) | AINUSDT |
| November 2026 | 172.44 | -280.71 | 228, 4936.82 | 68, -2536.16 | 21.65 | -37.30 | 0.58 | 1934.00 (19.34%) | 1098.07 (10.98%) | PORTALUSDT |
| December 1–18 2026 | 258.73 | -245.51 | 142, 3370.63 | 61, -1723.59 | 23.74 | -28.26 | 0.84 | 1061.13 (10.61%) | 300.90 (3.01%) | POWERUSDT |
| all tune days | 258.73 | -822.04 | 645, 15465.64 | 204, -7624.85 | 23.98 | -37.38 | 0.64 | 6659.74 (66.60%) | 4707.15 (47.07%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 722 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 142668 | 26.6 | 105.07 | 3 |
| November 2026 | 599 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 92979 | 25.8 | 80.16 | 1 |
| December 1–18 2026 | 381 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 60351 | 27.3 | 86.46 | 2 |
| all tune days | 1702 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 296373 | 26.5 | 92.14 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 37.93 / 38.21 / 40.48; November 2026 20.99 / 23.03 / 28.35; December 1–18 2026 13.63 / 19.18 / 28.99; 

### `edge:128` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 21.71 · v2 mean score 28.89 · lowest block November 2026 (per-block m %/30 d: October 2026 36.96, November 2026 26.56, December 1–18 2026 31.64) · phases 4 · net per 1 000 $ mean open 306908 (guard 189319) · coins traded 83 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 37.74% | 36.52% | 3773.78 | 841.29 | 8.41% | 78.0 | 10.34 | 4 | 368 | 46 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 27.60% | 27.60% | 2759.81 | 295.87 | 2.96% | 77.8 | 17.76 | 3 | 297 | 38 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.49% | 27.49% | 1649.14 | 513.09 | 5.13% | 71.3 | 7.83 | 3 | 209 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 81.83% | 31.07% | 8182.74 | 841.29 | 8.41% | 76.3 | 10.70 | 4 | 874 | 87 | ×9 (EVAAUSDT) | 5 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 163.80 | -728.98 | 287, 7478.28 | 81, -3704.50 | 26.06 | -45.73 | 0.57 | 2499.81 (25.00%) | 1182.61 (11.83%) | AINUSDT |
| November 2026 | 172.85 | -267.13 | 231, 5191.71 | 66, -2431.90 | 22.47 | -36.85 | 0.61 | 2217.32 (22.17%) | 1237.17 (12.37%) | AGTUSDT |
| December 1–18 2026 | 259.55 | -244.36 | 149, 3606.37 | 60, -1957.23 | 24.20 | -32.62 | 0.74 | 1021.42 (10.21%) | 223.25 (2.23%) | LYNUSDT |
| all tune days | 259.55 | -728.98 | 667, 16276.36 | 207, -8093.63 | 24.40 | -39.10 | 0.62 | 6879.00 (68.79%) | 4581.79 (45.82%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 754 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 132234 | 28.5 | 100.10 | 3 |
| November 2026 | 607 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 104429 | 26.4 | 90.93 | 1 |
| December 1–18 2026 | 395 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 56769 | 29.1 | 83.50 | 2 |
| all tune days | 1756 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 293777 | 27.9 | 93.20 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.94 / 38.19 / 46.65; November 2026 23.29 / 26.56 / 31.97; December 1–18 2026 13.38 / 18.98 / 26.33; 

### `edge:129` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 23.80 · v2 mean score 30.98 · lowest block November 2026 (per-block m %/30 d: October 2026 39.50, November 2026 30.50, December 1–18 2026 31.86) · phases 4 · net per 1 000 $ mean open 318171 (guard 189319) · coins traded 83 · netted 0.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 38.90% | 37.65% | 3890.15 | 772.24 | 7.72% | 77.9 | 11.19 | 5 | 366 | 46 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 32.29% | 32.29% | 3229.02 | 298.06 | 2.98% | 79.2 | 18.39 | 4 | 308 | 39 | ×8 (AKEUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.22% | 28.69% | 1721.66 | 441.26 | 4.41% | 73.5 | 8.58 | 3 | 204 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 88.41% | 33.57% | 8840.83 | 772.24 | 7.72% | 77.3 | 11.89 | 5 | 878 | 86 | ×8 (QUSDT) | 5 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 164.88 | -689.42 | 285, 7520.57 | 81, -3630.41 | 26.39 | -44.82 | 0.59 | 2590.45 (25.90%) | 1191.28 (11.91%) | AINUSDT |
| November 2026 | 163.60 | -284.31 | 244, 5548.29 | 64, -2319.27 | 22.74 | -36.24 | 0.63 | 2695.98 (26.96%) | 1677.51 (16.78%) | AGTUSDT |
| December 1–18 2026 | 260.37 | -240.62 | 150, 3665.21 | 54, -1943.55 | 24.43 | -35.99 | 0.68 | 1077.12 (10.77%) | 312.67 (3.13%) | POWERUSDT |
| all tune days | 260.37 | -689.42 | 679, 16734.07 | 199, -7893.24 | 24.65 | -39.66 | 0.62 | 7514.03 (75.14%) | 5167.16 (51.67%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 755 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 133632 | 29.1 | 103.05 | 3 |
| November 2026 | 630 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 119482 | 27.0 | 102.51 | 1 |
| December 1–18 2026 | 387 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 57835 | 29.8 | 88.97 | 2 |
| all tune days | 1772 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 310547 | 28.5 | 99.78 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 36.54 / 40.82 / 49.04; November 2026 25.03 / 30.50 / 32.45; December 1–18 2026 13.59 / 19.12 / 27.09; 

### `edge:130` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 22.45 · v2 mean score 30.26 · lowest block November 2026 (per-block m %/30 d: October 2026 41.17, November 2026 31.27, December 1–18 2026 32.52) · phases 4 · net per 1 000 $ mean open 311973 (guard 189319) · coins traded 84 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 43.06% | 41.67% | 4305.72 | 635.42 | 6.35% | 77.0 | 14.80 | 3 | 348 | 45 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 32.04% | 32.04% | 3204.29 | 295.93 | 2.96% | 79.0 | 18.67 | 3 | 295 | 38 | ×9 (EVAAUSDT) | 2 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.31% | 28.85% | 1730.98 | 408.67 | 4.09% | 74.3 | 9.87 | 3 | 202 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 92.41% | 35.09% | 9240.99 | 635.42 | 6.35% | 77.0 | 14.22 | 3 | 845 | 86 | ×9 (EVAAUSDT) | 4 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 170.30 | -598.93 | 268, 7347.02 | 80, -3041.29 | 27.41 | -38.02 | 0.72 | 3284.00 (32.84%) | 1727.85 (17.28%) | AINUSDT |
| November 2026 | 177.33 | -277.51 | 233, 5331.42 | 62, -2127.14 | 22.88 | -34.31 | 0.67 | 2663.03 (26.63%) | 1661.91 (16.62%) | AGTUSDT |
| December 1–18 2026 | 251.63 | -235.31 | 150, 3486.89 | 52, -1755.91 | 23.25 | -33.77 | 0.69 | 1104.71 (11.05%) | 378.27 (3.78%) | POWERUSDT |
| all tune days | 251.63 | -598.93 | 651, 16165.33 | 194, -6924.34 | 24.83 | -35.69 | 0.70 | 7899.61 (79.00%) | 5880.13 (58.80%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 720 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 144049 | 29.9 | 119.60 | 2 |
| November 2026 | 597 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 112471 | 28.5 | 107.35 | 1 |
| December 1–18 2026 | 380 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 56918 | 30.4 | 91.10 | 2 |
| all tune days | 1697 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 313493 | 29.5 | 108.91 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 41.08 / 42.55 / 43.53; November 2026 27.67 / 31.27 / 35.06; December 1–18 2026 12.38 / 19.51 / 26.38; 

### `edge:131` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 20.57 · v2 mean score 28.21 · lowest block November 2026 (per-block m %/30 d: October 2026 35.48, November 2026 24.64, December 1–18 2026 33.90) · phases 4 · net per 1 000 $ mean open 330013 (guard 189319) · coins traded 83 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 37.05% | 35.86% | 3705.04 | 875.71 | 8.76% | 77.6 | 9.97 | 4 | 370 | 46 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 24.52% | 24.52% | 2452.07 | 320.71 | 3.21% | 77.2 | 15.19 | 3 | 298 | 38 | ×9 (EVAAUSDT) | 2 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.84% | 29.74% | 1784.20 | 366.94 | 3.67% | 73.2 | 9.53 | 3 | 209 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 79.41% | 30.16% | 7941.30 | 875.71 | 8.76% | 76.4 | 10.57 | 4 | 877 | 87 | ×9 (EVAAUSDT) | 5 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.17 | -735.87 | 287, 7378.09 | 83, -3673.05 | 25.71 | -44.25 | 0.58 | 2517.04 (25.17%) | 1167.47 (11.67%) | AINUSDT |
| November 2026 | 166.66 | -276.32 | 230, 4987.02 | 68, -2534.96 | 21.68 | -37.28 | 0.58 | 1967.96 (19.68%) | 1180.59 (11.81%) | PORTALUSDT |
| December 1–18 2026 | 247.80 | -251.37 | 153, 3567.25 | 56, -1783.04 | 23.32 | -31.84 | 0.73 | 1091.50 (10.91%) | 297.97 (2.98%) | POWERUSDT |
| all tune days | 247.80 | -735.87 | 670, 15932.36 | 207, -7991.06 | 23.78 | -38.60 | 0.62 | 6785.50 (67.86%) | 4652.78 (46.53%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 756 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 141854 | 26.1 | 98.02 | 3 |
| November 2026 | 609 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 98073 | 25.0 | 80.53 | 1 |
| December 1–18 2026 | 395 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 67063 | 26.6 | 90.34 | 4 |
| all tune days | 1760 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 307736 | 25.8 | 90.24 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.50 / 36.66 / 46.89; November 2026 22.78 / 24.64 / 30.91; December 1–18 2026 13.71 / 20.34 / 27.87; 

### `edge:132` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.19 · v2 mean score 26.11 · lowest block November 2026 (per-block m %/30 d: October 2026 35.56, November 2026 24.98, December 1–18 2026 30.54) · phases 4 · net per 1 000 $ mean open 361645 (guard 189319) · coins traded 83 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 34.29% | 33.19% | 3429.25 | 990.44 | 9.90% | 76.5 | 9.27 | 5 | 371 | 46 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 4000 | 24.93% | 24.93% | 2492.69 | 347.68 | 3.48% | 76.4 | 14.49 | 5 | 309 | 39 | ×8 (AKEUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.82% | 28.03% | 1681.90 | 402.26 | 4.02% | 70.7 | 9.09 | 3 | 205 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 76.04% | 28.88% | 7603.84 | 990.44 | 9.90% | 75.1 | 10.12 | 5 | 885 | 86 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 132.01 | -885.84 | 284, 7290.08 | 87, -3860.83 | 25.67 | -44.38 | 0.58 | 2354.64 (23.55%) | 912.98 (9.13%) | AINUSDT |
| November 2026 | 149.37 | -293.10 | 236, 4982.29 | 73, -2489.60 | 21.11 | -34.10 | 0.62 | 2041.48 (20.41%) | 1280.64 (12.81%) | PORTALUSDT |
| December 1–18 2026 | 245.34 | -251.71 | 145, 3423.31 | 60, -1741.41 | 23.61 | -29.02 | 0.81 | 1053.50 (10.54%) | 314.34 (3.14%) | POWERUSDT |
| all tune days | 245.34 | -885.84 | 665, 15695.68 | 220, -8091.85 | 23.60 | -36.78 | 0.64 | 6409.94 (64.10%) | 4500.68 (45.01%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 762 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 153045 | 22.4 | 90.01 | 4 |
| November 2026 | 632 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 113061 | 22.0 | 78.88 | 1 |
| December 1–18 2026 | 388 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 71450 | 23.5 | 86.70 | 3 |
| all tune days | 1782 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 337522 | 22.5 | 85.34 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.86 / 36.74 / 44.70; November 2026 18.63 / 24.98 / 30.21; December 1–18 2026 11.52 / 18.33 / 26.18; 

### `edge:133` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 22.47 · v2 mean score 28.72 · lowest block November 2026 (per-block m %/30 d: October 2026 39.82, November 2026 26.82, December 1–18 2026 36.18) · phases 4 · net per 1 000 $ mean open 126492 (guard 189319) · coins traded 82 · netted 0.8 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 40.48% | 39.18% | 4048.48 | 829.77 | 8.30% | 78.9 | 11.22 | 3 | 331 | 45 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 5000 | 24.04% | 24.04% | 2403.75 | 889.50 | 8.90% | 76.6 | 7.39 | 4 | 274 | 39 | ×8 (AKEUSDT) | 14 |
| December 1–18 2026 | 18 | 10000 | 5000 | 23.39% | 38.98% | 2338.72 | 479.05 | 4.79% | 79.5 | 12.25 | 2 | 176 | 39 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 87.91% | 33.38% | 8790.94 | 889.50 | 8.90% | 78.2 | 10.08 | 4 | 781 | 84 | ×8 (QUSDT) | 14 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 253.05 | -616.45 | 261, 8229.47 | 70, -4180.99 | 31.53 | -59.73 | 0.53 | 2951.31 (29.51%) | 1383.22 (13.83%) | AINUSDT |
| November 2026 | 327.40 | -415.52 | 210, 6542.98 | 64, -4139.24 | 31.16 | -64.68 | 0.48 | 1669.07 (16.69%) | 741.32 (7.41%) | EVAAUSDT |
| December 1–18 2026 | 263.91 | -479.05 | 140, 4518.86 | 36, -2180.13 | 32.28 | -60.56 | 0.53 | 1478.76 (14.79%) | 862.15 (8.62%) | POWERUSDT |
| all tune days | 327.40 | -616.45 | 611, 19291.31 | 170, -10500.36 | 31.57 | -61.77 | 0.51 | 7635.70 (76.36%) | 5603.16 (56.03%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 678 | 2.51 | 4.18 | 1.18 | 0.27 | none | 0.00 | 0.40 | 0.15 | 40.0 | 52842 | 76.6 | 119.42 | 4 |
| November 2026 | 556 | 3.42 | 7.17 | 0.36 | 0.22 | none | 0.00 | 0.50 | 0.20 | 40.0 | 33215 | 72.4 | 86.47 | 8 |
| December 1–18 2026 | 355 | 4.23 | 14.48 | 1.13 | 1.46 | none | 0.00 | 0.50 | 0.15 | 35.0 | 34128 | 68.5 | 131.76 | 1 |
| all tune days | 1589 | 3.21 | 7.74 | 0.88 | 0.20 | none | 0.00 | 0.50 | 0.20 | 40.0 | 120160 | 73.2 | 110.65 | 8 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.48 / 41.14 / 43.08; November 2026 24.04 / 26.82 / 31.02; December 1–18 2026 16.65 / 21.71 / 28.95; 

### `edge:134` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 26.35 · v2 mean score 31.34 · lowest block November 2026 (per-block m %/30 d: October 2026 38.92, November 2026 29.22, December 1–18 2026 37.25) · phases 4 · net per 1 000 $ mean open 126301 (guard 189319) · coins traded 81 · netted 1.3 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 41.32% | 39.98% | 4131.73 | 1068.18 | 10.68% | 78.5 | 9.40 | 4 | 344 | 46 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 5000 | 28.92% | 28.92% | 2892.00 | 582.29 | 5.82% | 75.0 | 9.34 | 5 | 288 | 38 | ×8 (AKEUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 22.69% | 37.82% | 2268.94 | 730.83 | 7.31% | 80.0 | 9.55 | 2 | 185 | 40 | ×7 (AVAAIUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 92.93% | 35.29% | 9292.66 | 1068.18 | 10.68% | 77.6 | 9.43 | 5 | 817 | 83 | ×8 (QUSDT) | 6 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 255.99 | -597.67 | 270, 8471.99 | 74, -4340.26 | 31.38 | -58.65 | 0.53 | 2941.51 (29.42%) | 932.37 (9.32%) | QUSDT |
| November 2026 | 329.01 | -411.51 | 216, 6779.69 | 72, -3887.69 | 31.39 | -54.00 | 0.58 | 2356.95 (23.57%) | 1452.85 (14.53%) | EVAAUSDT |
| December 1–18 2026 | 265.86 | -487.91 | 148, 4784.72 | 37, -2515.78 | 32.33 | -67.99 | 0.48 | 1367.74 (13.68%) | 647.82 (6.48%) | POWERUSDT |
| all tune days | 329.01 | -597.67 | 634, 20036.40 | 183, -10743.73 | 31.60 | -58.71 | 0.54 | 7801.29 (78.01%) | 5586.71 (55.87%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 705 | 3.12 | 5.98 | 1.99 | 7.51 | none | 0.00 | 0.40 | 0.20 | 40.0 | 50734 | 81.4 | 117.21 | 4 |
| November 2026 | 574 | 3.83 | 9.57 | 1.05 | 1.21 | none | 0.00 | 0.50 | 0.20 | 40.0 | 38073 | 76.0 | 100.77 | 2 |
| December 1–18 2026 | 371 | 4.58 | 15.10 | 1.08 | 1.47 | none | 0.00 | 0.50 | 0.20 | 35.0 | 29762 | 76.2 | 122.31 | 4 |
| all tune days | 1650 | 3.70 | 9.33 | 1.45 | 4.07 | none | 0.00 | 0.50 | 0.20 | 40.0 | 118874 | 78.2 | 112.64 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.73 / 40.22 / 43.45; November 2026 27.71 / 29.22 / 33.46; December 1–18 2026 21.77 / 22.35 / 31.94; 

### `edge:135` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 24.85 · v2 mean score 33.07 · lowest block November 2026 (per-block m %/30 d: October 2026 40.41, November 2026 28.07, December 1–18 2026 40.90) · phases 4 · net per 1 000 $ mean open 123314 (guard 189319) · coins traded 81 · netted 2.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 44.87% | 43.42% | 4487.22 | 1030.87 | 10.31% | 79.4 | 13.20 | 3 | 340 | 45 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 26.16% | 26.16% | 2615.83 | 714.39 | 7.14% | 73.7 | 7.42 | 4 | 289 | 38 | ×8 (AKEUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 5000 | 24.68% | 41.13% | 2467.54 | 571.26 | 5.71% | 77.5 | 11.13 | 4 | 182 | 41 | ×8 (POWERUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 95.71% | 36.34% | 9570.59 | 1030.87 | 10.31% | 76.9 | 10.52 | 4 | 811 | 81 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 203.32 | -528.87 | 270, 8197.11 | 70, -3709.90 | 30.36 | -53.00 | 0.57 | 3413.66 (34.14%) | 1720.59 (17.21%) | AGTUSDT |
| November 2026 | 209.38 | -340.69 | 213, 6358.95 | 76, -3743.12 | 29.85 | -49.25 | 0.61 | 1743.06 (17.43%) | 1057.70 (10.58%) | PORTALUSDT |
| December 1–18 2026 | 332.93 | -482.52 | 141, 4612.77 | 41, -2145.23 | 32.71 | -52.32 | 0.63 | 1736.37 (17.36%) | 891.33 (8.91%) | POWERUSDT |
| all tune days | 332.93 | -528.87 | 624, 19168.83 | 187, -9598.24 | 30.72 | -51.33 | 0.60 | 8135.07 (81.35%) | 6163.37 (61.63%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 649 | 4.01 | 13.65 | 3.08 | 3.38 | none | 0.00 | 0.40 | 0.15 | 40.0 | 62706 | 71.6 | 138.28 | 3 |
| November 2026 | 554 | 4.15 | 8.62 | 1.08 | 4.12 | none | 0.00 | 0.40 | 0.20 | 40.0 | 33473 | 78.1 | 94.43 | 6 |
| December 1–18 2026 | 363 | 6.34 | 33.84 | 1.10 | 0.32 | none | 0.00 | 0.50 | 0.20 | 40.0 | 32093 | 76.9 | 135.95 | 3 |
| all tune days | 1566 | 4.60 | 17.48 | 1.92 | 2.79 | none | 0.00 | 0.50 | 0.20 | 40.0 | 127141 | 75.3 | 122.23 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.41 / 41.76 / 45.10; November 2026 26.16 / 28.07 / 32.59; December 1–18 2026 24.29 / 24.54 / 32.75; 

### `edge:136` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.64 · v2 mean score 25.50 · lowest block November 2026 (per-block m %/30 d: October 2026 31.84, November 2026 27.97, December 1–18 2026 29.19) · phases 4 · net per 1 000 $ mean open 187997 (guard 189319) · coins traded 82 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 40.07% | 38.78% | 4007.43 | 1240.05 | 12.40% | 77.7 | 10.29 | 5 | 328 | 45 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 25.84% | 25.84% | 2583.79 | 565.42 | 5.65% | 77.8 | 10.02 | 4 | 279 | 38 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 12.20% | 20.33% | 1219.57 | 588.95 | 5.89% | 77.4 | 7.62 | 4 | 168 | 41 | ×8 (POWERUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 78.11% | 29.66% | 7810.79 | 1240.05 | 12.40% | 77.7 | 9.55 | 5 | 775 | 82 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 163.99 | -858.61 | 255, 7243.85 | 73, -3236.41 | 28.41 | -44.33 | 0.64 | 2945.07 (29.45%) | 927.11 (9.27%) | AGTUSDT |
| November 2026 | 238.08 | -293.48 | 217, 5559.77 | 62, -2975.98 | 25.62 | -48.00 | 0.53 | 1784.00 (17.84%) | 798.37 (7.98%) | PORTALUSDT |
| December 1–18 2026 | 304.41 | -443.16 | 130, 3283.08 | 38, -2063.51 | 25.25 | -54.30 | 0.47 | 621.03 (6.21%) | 167.46 (1.67%) | POWERUSDT |
| all tune days | 304.41 | -858.61 | 602, 16086.69 | 173, -8275.90 | 26.72 | -47.84 | 0.56 | 6130.03 (61.30%) | 4046.25 (40.46%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 627 | 0.32 | 4.19 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 103105 | 38.9 | 127.83 | 3 |
| November 2026 | 536 | 0.37 | 2.49 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 63513 | 40.7 | 96.41 | 3 |
| December 1–18 2026 | 336 | 1.79 | 23.58 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 40.0 | 27565 | 44.2 | 72.59 | 2 |
| all tune days | 1499 | 0.67 | 6.66 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 40.0 | 191529 | 40.8 | 104.21 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.31 / 32.91 / 40.07; November 2026 25.20 / 27.97 / 32.06; December 1–18 2026 12.20 / 17.52 / 27.60; 

### `edge:137` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 25.68 · v2 mean score 29.69 · lowest block December 1–18 2026 (per-block m %/30 d: October 2026 36.93, November 2026 31.96, December 1–18 2026 31.12) · phases 4 · net per 1 000 $ mean open 194549 (guard 189319) · coins traded 81 · netted 0.5 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 35.86% | 34.71% | 3586.33 | 950.29 | 9.50% | 75.8 | 8.76 | 3 | 335 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 33.66% | 33.66% | 3365.95 | 471.44 | 4.71% | 80.4 | 16.61 | 4 | 275 | 38 | ×9 (EVAAUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.05% | 28.41% | 1704.56 | 436.05 | 4.36% | 77.7 | 8.95 | 3 | 193 | 40 | ×7 (AVAAIUSDT) | 7 |
| all tune days | 79 | 10000 | 5000 | 86.57% | 32.87% | 8656.84 | 950.29 | 9.50% | 77.8 | 10.52 | 4 | 803 | 85 | ×9 (EVAAUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.95 | -807.98 | 254, 7761.35 | 81, -4175.03 | 30.56 | -51.54 | 0.59 | 2133.65 (21.34%) | 206.41 (2.06%) | AINUSDT |
| November 2026 | 160.51 | -326.66 | 221, 5743.60 | 54, -2377.65 | 25.99 | -44.03 | 0.59 | 2671.10 (26.71%) | 1606.38 (16.06%) | AGTUSDT |
| December 1–18 2026 | 275.12 | -266.82 | 150, 3884.02 | 43, -2179.45 | 25.89 | -50.68 | 0.51 | 1019.73 (10.20%) | 310.86 (3.11%) | POWERUSDT |
| all tune days | 275.12 | -807.98 | 625, 17388.97 | 178, -8732.13 | 27.82 | -49.06 | 0.57 | 7285.58 (72.86%) | 5055.36 (50.55%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 686 | 0.73 | 9.17 | 0.87 | 0.13 | none | 0.00 | 0.40 | 0.15 | 40.0 | 78303 | 45.8 | 104.56 | 2 |
| November 2026 | 560 | 0.36 | 1.89 | 1.43 | 2.56 | none | 0.00 | 0.45 | 0.15 | 45.0 | 82638 | 40.7 | 120.21 | 4 |
| December 1–18 2026 | 373 | 1.34 | 10.93 | 1.07 | 1.32 | none | 0.00 | 0.50 | 0.15 | 35.0 | 34989 | 48.7 | 91.40 | 6 |
| all tune days | 1619 | 0.74 | 6.69 | 1.11 | 0.79 | none | 0.00 | 0.50 | 0.15 | 45.0 | 194361 | 44.5 | 106.94 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.06 / 38.16 / 40.99; November 2026 29.01 / 31.96 / 34.57; December 1–18 2026 13.90 / 18.67 / 29.46; 

### `edge:138` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 25.99 · v2 mean score 31.20 · lowest block November 2026 (per-block m %/30 d: October 2026 39.21, November 2026 29.60, December 1–18 2026 34.38) · phases 4 · net per 1 000 $ mean open 192877 (guard 189319) · coins traded 81 · netted 1.3 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 37.46% | 36.25% | 3746.09 | 909.28 | 9.09% | 74.6 | 9.47 | 4 | 334 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 33.21% | 33.21% | 3321.36 | 407.51 | 4.08% | 79.3 | 17.02 | 4 | 285 | 39 | ×8 (AKEUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 19.34% | 32.24% | 1934.38 | 358.80 | 3.59% | 78.4 | 10.41 | 3 | 190 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 90.02% | 34.18% | 9001.83 | 909.28 | 9.09% | 77.1 | 11.30 | 4 | 809 | 84 | ×8 (QUSDT) | 6 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.31 | -759.89 | 249, 7932.79 | 85, -4186.70 | 31.86 | -49.26 | 0.65 | 2270.02 (22.70%) | 380.76 (3.81%) | AINUSDT |
| November 2026 | 161.84 | -317.47 | 226, 5829.66 | 59, -2508.30 | 25.79 | -42.51 | 0.61 | 2770.96 (27.71%) | 1872.52 (18.73%) | PORTALUSDT |
| December 1–18 2026 | 275.94 | -263.82 | 149, 4006.02 | 41, -2071.64 | 26.89 | -50.53 | 0.53 | 1197.30 (11.97%) | 467.86 (4.68%) | POWERUSDT |
| all tune days | 275.94 | -759.89 | 624, 17768.47 | 185, -8766.64 | 28.48 | -47.39 | 0.60 | 7602.13 (76.02%) | 5351.30 (53.51%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 687 | 1.31 | 11.94 | 1.16 | 0.09 | none | 0.00 | 0.40 | 0.15 | 40.0 | 78639 | 47.6 | 109.06 | 2 |
| November 2026 | 585 | 0.34 | 1.91 | 2.39 | 3.07 | none | 0.00 | 0.40 | 0.15 | 40.0 | 75623 | 43.9 | 113.55 | 2 |
| December 1–18 2026 | 370 | 1.62 | 9.71 | 1.08 | 1.16 | none | 0.00 | 0.50 | 0.15 | 35.0 | 38114 | 50.8 | 104.56 | 2 |
| all tune days | 1642 | 1.04 | 7.76 | 1.58 | 1.42 | none | 0.00 | 0.50 | 0.15 | 40.0 | 191793 | 46.9 | 109.64 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.28 / 40.52 / 43.62; November 2026 25.03 / 29.60 / 33.21; December 1–18 2026 15.37 / 20.63 / 31.14; 

### `edge:139` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 15.49 · v2 mean score 23.07 · lowest block November 2026 (per-block m %/30 d: October 2026 35.96, November 2026 20.24, December 1–18 2026 30.49) · phases 4 · net per 1 000 $ mean open 304082 (guard 189319) · coins traded 82 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 35.76% | 34.61% | 3575.99 | 849.80 | 8.50% | 78.1 | 11.32 | 4 | 324 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 19.87% | 19.87% | 1986.94 | 332.55 | 3.33% | 77.3 | 14.03 | 3 | 278 | 38 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.68% | 24.46% | 1467.83 | 338.73 | 3.39% | 72.1 | 10.11 | 3 | 190 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 70.31% | 26.70% | 7030.76 | 849.80 | 8.50% | 76.4 | 11.15 | 4 | 792 | 84 | ×9 (EVAAUSDT) | 4 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.09 | -822.04 | 253, 6710.96 | 71, -3134.97 | 26.53 | -44.15 | 0.60 | 2668.79 (26.69%) | 1395.64 (13.96%) | AINUSDT |
| November 2026 | 176.22 | -280.71 | 215, 4536.69 | 63, -2549.76 | 21.10 | -40.47 | 0.52 | 1585.46 (15.85%) | 837.91 (8.38%) | BULLAUSDT |
| December 1–18 2026 | 258.73 | -245.51 | 137, 3114.47 | 53, -1646.63 | 22.73 | -31.07 | 0.73 | 913.27 (9.13%) | 310.33 (3.10%) | POWERUSDT |
| all tune days | 258.73 | -822.04 | 605, 14362.12 | 187, -7331.36 | 23.74 | -39.21 | 0.61 | 5920.58 (59.21%) | 4136.24 (41.36%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 661 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 145870 | 24.5 | 108.20 | 3 |
| November 2026 | 556 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 82096 | 24.2 | 71.47 | 1 |
| December 1–18 2026 | 360 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 56555 | 26.0 | 81.55 | 2 |
| all tune days | 1577 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 284368 | 24.7 | 89.17 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 35.76 / 37.16 / 38.43; November 2026 18.63 / 20.24 / 28.13; December 1–18 2026 12.44 / 18.29 / 27.76; 

### `edge:140` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 18.67 · v2 mean score 26.61 · lowest block November 2026 (per-block m %/30 d: October 2026 35.24, November 2026 24.42, December 1–18 2026 30.06) · phases 4 · net per 1 000 $ mean open 311053 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 34.91% | 33.78% | 3490.62 | 817.45 | 8.17% | 77.5 | 9.87 | 4 | 342 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 24.68% | 24.68% | 2467.57 | 321.04 | 3.21% | 77.8 | 15.60 | 3 | 279 | 38 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.42% | 24.04% | 1442.10 | 578.61 | 5.79% | 73.2 | 7.73 | 3 | 194 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 74.00% | 28.10% | 7400.30 | 817.45 | 8.17% | 76.6 | 10.19 | 4 | 815 | 85 | ×9 (EVAAUSDT) | 5 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 163.80 | -728.98 | 265, 7007.96 | 77, -3517.34 | 26.45 | -45.68 | 0.58 | 2278.36 (22.78%) | 886.94 (8.87%) | AINUSDT |
| November 2026 | 176.22 | -267.13 | 217, 4809.53 | 62, -2341.96 | 22.16 | -37.77 | 0.59 | 1903.32 (19.03%) | 1032.86 (10.33%) | AGTUSDT |
| December 1–18 2026 | 259.55 | -244.36 | 142, 3340.83 | 52, -1898.73 | 23.53 | -36.51 | 0.64 | 867.57 (8.68%) | 207.19 (2.07%) | POWERUSDT |
| all tune days | 259.55 | -728.98 | 624, 15158.33 | 191, -7758.03 | 24.29 | -40.62 | 0.60 | 6153.04 (61.53%) | 4029.10 (40.29%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 693 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 132058 | 26.4 | 100.74 | 3 |
| November 2026 | 563 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 99950 | 24.7 | 87.66 | 1 |
| December 1–18 2026 | 374 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 51806 | 27.8 | 77.12 | 2 |
| all tune days | 1630 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 283645 | 26.1 | 90.80 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.24 / 36.41 / 44.75; November 2026 21.26 / 24.42 / 31.43; December 1–18 2026 12.34 / 18.04 / 24.79; 

### `edge:141` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 21.21 · v2 mean score 28.75 · lowest block November 2026 (per-block m %/30 d: October 2026 37.77, November 2026 27.71, December 1–18 2026 30.66) · phases 4 · net per 1 000 $ mean open 323381 (guard 189319) · coins traded 81 · netted 0.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 36.26% | 35.09% | 3625.93 | 770.26 | 7.70% | 76.8 | 10.45 | 5 | 340 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 28.83% | 28.83% | 2882.94 | 323.23 | 3.23% | 79.5 | 15.88 | 3 | 292 | 39 | ×8 (AKEUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.47% | 25.79% | 1547.37 | 441.26 | 4.41% | 75.9 | 8.71 | 2 | 191 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 80.56% | 30.59% | 8056.24 | 770.26 | 7.70% | 77.5 | 11.16 | 5 | 823 | 84 | ×8 (QUSDT) | 5 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 164.88 | -689.42 | 261, 7038.85 | 79, -3412.91 | 26.97 | -43.20 | 0.62 | 2386.23 (23.86%) | 975.61 (9.76%) | AINUSDT |
| November 2026 | 176.22 | -284.31 | 232, 5169.23 | 60, -2286.29 | 22.28 | -38.10 | 0.58 | 2327.43 (23.27%) | 1422.23 (14.22%) | AGTUSDT |
| December 1–18 2026 | 260.37 | -240.62 | 145, 3437.55 | 46, -1890.18 | 23.71 | -41.09 | 0.58 | 924.46 (9.24%) | 317.53 (3.18%) | POWERUSDT |
| all tune days | 260.37 | -689.42 | 638, 15645.63 | 185, -7589.39 | 24.52 | -41.02 | 0.60 | 6804.91 (68.05%) | 4631.13 (46.31%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 693 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 134185 | 27.0 | 104.64 | 3 |
| November 2026 | 590 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 112475 | 25.6 | 97.73 | 1 |
| December 1–18 2026 | 371 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 53939 | 28.7 | 83.42 | 2 |
| all tune days | 1654 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 299784 | 26.9 | 97.42 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 36.26 / 39.02 / 47.59; November 2026 22.56 / 27.71 / 31.37; December 1–18 2026 12.85 / 18.40 / 25.98; 

### `edge:142` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 18.65 · v2 mean score 27.32 · lowest block November 2026 (per-block m %/30 d: October 2026 38.71, November 2026 27.67, December 1–18 2026 30.26) · phases 4 · net per 1 000 $ mean open 306615 (guard 189319) · coins traded 82 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 40.37% | 39.07% | 4037.03 | 610.26 | 6.10% | 76.6 | 14.02 | 3 | 321 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 27.40% | 27.40% | 2739.94 | 290.47 | 2.90% | 78.7 | 17.42 | 3 | 277 | 38 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.00% | 25.01% | 1500.40 | 408.67 | 4.09% | 75.7 | 10.22 | 3 | 189 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 82.77% | 31.43% | 8277.37 | 610.26 | 6.10% | 77.1 | 13.63 | 3 | 787 | 84 | ×9 (EVAAUSDT) | 4 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 170.30 | -598.93 | 246, 6856.94 | 75, -2819.92 | 27.87 | -37.60 | 0.74 | 2990.43 (29.90%) | 1548.33 (15.48%) | QUSDT |
| November 2026 | 177.33 | -277.51 | 218, 4881.40 | 59, -2141.46 | 22.39 | -36.30 | 0.62 | 2168.47 (21.68%) | 1302.99 (13.03%) | AGTUSDT |
| December 1–18 2026 | 251.63 | -235.31 | 143, 3197.46 | 46, -1697.06 | 22.36 | -36.89 | 0.61 | 933.69 (9.34%) | 376.71 (3.77%) | POWERUSDT |
| all tune days | 251.63 | -598.93 | 607, 14935.80 | 180, -6658.44 | 24.61 | -36.99 | 0.67 | 7011.60 (70.12%) | 5014.55 (50.15%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 658 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 146724 | 27.5 | 122.71 | 1 |
| November 2026 | 554 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 102795 | 26.7 | 98.91 | 1 |
| December 1–18 2026 | 359 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 51724 | 29.0 | 83.59 | 2 |
| all tune days | 1571 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 300689 | 27.5 | 105.38 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 39.55 / 40.00 / 41.24; November 2026 24.55 / 27.67 / 33.75; December 1–18 2026 10.87 / 18.15 / 23.93; 

### `edge:143` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 17.91 · v2 mean score 26.08 · lowest block November 2026 (per-block m %/30 d: October 2026 33.90, November 2026 22.63, December 1–18 2026 32.25) · phases 4 · net per 1 000 $ mean open 330380 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 34.31% | 33.20% | 3431.03 | 845.78 | 8.46% | 77.3 | 9.50 | 4 | 343 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 21.93% | 21.93% | 2193.25 | 356.31 | 3.56% | 77.5 | 13.52 | 3 | 280 | 38 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.84% | 26.41% | 1584.42 | 414.22 | 4.14% | 75.3 | 9.88 | 3 | 194 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 72.09% | 27.37% | 7208.70 | 845.78 | 8.46% | 76.9 | 10.13 | 4 | 817 | 85 | ×9 (EVAAUSDT) | 6 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.17 | -735.87 | 265, 6910.08 | 78, -3479.05 | 26.08 | -44.60 | 0.58 | 2295.98 (22.96%) | 921.08 (9.21%) | AINUSDT |
| November 2026 | 175.55 | -276.32 | 217, 4611.30 | 63, -2418.05 | 21.25 | -38.38 | 0.55 | 1767.57 (17.68%) | 1001.67 (10.02%) | PORTALUSDT |
| December 1–18 2026 | 247.80 | -251.37 | 146, 3298.59 | 48, -1714.17 | 22.59 | -35.71 | 0.63 | 917.53 (9.18%) | 289.58 (2.90%) | POWERUSDT |
| all tune days | 247.80 | -735.87 | 628, 14819.97 | 189, -7611.28 | 23.60 | -40.27 | 0.59 | 6134.46 (61.34%) | 4137.93 (41.38%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 694 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 142181 | 24.1 | 98.88 | 4 |
| November 2026 | 565 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 94004 | 23.3 | 77.64 | 1 |
| December 1–18 2026 | 374 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 62205 | 25.5 | 84.73 | 4 |
| all tune days | 1633 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 298709 | 24.1 | 88.29 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.18 / 35.03 / 44.30; November 2026 20.85 / 22.63 / 30.28; December 1–18 2026 12.84 / 19.35 / 26.29; 

### `edge:144` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 17.76 · v2 mean score 25.32 · lowest block November 2026 (per-block m %/30 d: October 2026 35.60, November 2026 23.50, December 1–18 2026 29.83) · phases 4 · net per 1 000 $ mean open 371180 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 33.62% | 32.54% | 3362.16 | 970.38 | 9.70% | 76.7 | 9.17 | 5 | 344 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 22.85% | 22.85% | 2285.09 | 383.84 | 3.84% | 76.8 | 12.48 | 5 | 293 | 39 | ×8 (AKEUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.53% | 25.89% | 1553.50 | 401.47 | 4.01% | 72.9 | 9.75 | 3 | 192 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 72.01% | 27.34% | 7200.75 | 970.38 | 9.70% | 75.9 | 9.87 | 5 | 829 | 84 | ×8 (QUSDT) | 6 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 131.84 | -885.84 | 264, 6903.37 | 80, -3541.20 | 26.15 | -44.27 | 0.59 | 2281.94 (22.82%) | 719.33 (7.19%) | AINUSDT |
| November 2026 | 170.24 | -293.10 | 225, 4649.83 | 68, -2364.74 | 20.67 | -34.78 | 0.59 | 1870.81 (18.71%) | 1103.19 (11.03%) | AGTUSDT |
| December 1–18 2026 | 245.34 | -251.71 | 140, 3218.67 | 52, -1665.17 | 22.99 | -32.02 | 0.72 | 912.22 (9.12%) | 332.98 (3.33%) | POWERUSDT |
| all tune days | 245.34 | -885.84 | 629, 14771.86 | 200, -7571.11 | 23.48 | -37.86 | 0.62 | 6025.11 (60.25%) | 4085.65 (40.86%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 698 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 162576 | 20.7 | 96.34 | 4 |
| November 2026 | 592 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 110087 | 20.8 | 77.20 | 1 |
| December 1–18 2026 | 372 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 68730 | 22.6 | 83.52 | 3 |
| all tune days | 1662 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 340499 | 21.1 | 86.65 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.15 / 36.79 / 43.16; November 2026 16.90 / 23.50 / 28.37; December 1–18 2026 10.89 / 17.90 / 25.37; 

### `edge:145` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 21.40 · v2 mean score 28.25 · lowest block November 2026 (per-block m %/30 d: October 2026 40.06, November 2026 24.90, December 1–18 2026 34.35) · phases 4 · net per 1 000 $ mean open 128893 (guard 189319) · coins traded 82 · netted 0.5 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 40.37% | 39.07% | 4037.12 | 836.88 | 8.37% | 77.7 | 11.72 | 3 | 314 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 5000 | 22.27% | 22.27% | 2227.31 | 1098.61 | 10.99% | 76.3 | 6.76 | 4 | 266 | 39 | ×8 (AKEUSDT) | 14 |
| December 1–18 2026 | 18 | 10000 | 5000 | 20.77% | 34.62% | 2077.46 | 438.54 | 4.39% | 78.4 | 11.47 | 2 | 162 | 39 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 83.42% | 31.68% | 8341.90 | 1098.61 | 10.99% | 77.4 | 9.80 | 4 | 742 | 83 | ×8 (QUSDT) | 14 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 253.05 | -616.45 | 244, 7999.92 | 70, -3962.80 | 32.79 | -56.61 | 0.58 | 2948.80 (29.49%) | 1418.05 (14.18%) | AINUSDT |
| November 2026 | 327.40 | -523.63 | 203, 6371.73 | 63, -4144.42 | 31.39 | -65.78 | 0.48 | 1507.72 (15.08%) | 673.95 (6.74%) | EVAAUSDT |
| December 1–18 2026 | 263.91 | -438.54 | 127, 4209.72 | 35, -2132.26 | 33.15 | -60.92 | 0.54 | 1355.44 (13.55%) | 738.83 (7.39%) | POWERUSDT |
| all tune days | 327.40 | -616.45 | 574, 18581.37 | 168, -10239.48 | 32.37 | -60.95 | 0.53 | 7325.49 (73.25%) | 5401.47 (54.01%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 642 | 2.49 | 4.29 | 0.93 | 0.03 | none | 0.00 | 0.40 | 0.15 | 40.0 | 55261 | 73.1 | 125.77 | 4 |
| November 2026 | 537 | 3.54 | 7.72 | 0.37 | 0.24 | none | 0.00 | 0.50 | 0.15 | 40.0 | 31978 | 69.7 | 82.95 | 8 |
| December 1–18 2026 | 328 | 4.57 | 16.30 | 0.61 | 0.38 | none | 0.00 | 0.50 | 0.15 | 35.0 | 31844 | 65.2 | 126.67 | 1 |
| all tune days | 1507 | 3.32 | 8.20 | 0.66 | 0.05 | none | 0.00 | 0.50 | 0.15 | 40.0 | 119201 | 70.0 | 110.71 | 8 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 35.20 / 41.40 / 43.22; November 2026 21.59 / 24.90 / 28.07; December 1–18 2026 15.88 / 20.61 / 26.38; 

### `edge:146` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 25.06 · v2 mean score 31.28 · lowest block November 2026 (per-block m %/30 d: October 2026 38.71, November 2026 27.86, December 1–18 2026 36.12) · phases 4 · net per 1 000 $ mean open 126926 (guard 189319) · coins traded 81 · netted 0.9 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 42.08% | 40.72% | 4207.94 | 1070.56 | 10.71% | 77.8 | 9.84 | 4 | 325 | 45 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 5000 | 27.28% | 27.28% | 2728.37 | 708.19 | 7.08% | 75.2 | 8.94 | 5 | 282 | 39 | ×8 (AKEUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 5000 | 20.94% | 34.90% | 2093.99 | 709.84 | 7.10% | 79.1 | 9.13 | 2 | 172 | 40 | ×7 (AVAAIUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 90.30% | 34.29% | 9030.30 | 1070.56 | 10.71% | 77.2 | 9.40 | 5 | 779 | 83 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 255.99 | -597.67 | 253, 8224.09 | 72, -4016.15 | 32.51 | -55.78 | 0.58 | 3034.08 (30.34%) | 1126.73 (11.27%) | AINUSDT |
| November 2026 | 329.01 | -429.94 | 212, 6628.47 | 70, -3900.11 | 31.27 | -55.72 | 0.56 | 2208.15 (22.08%) | 1303.67 (13.04%) | EVAAUSDT |
| December 1–18 2026 | 265.86 | -448.09 | 136, 4555.04 | 36, -2461.05 | 33.49 | -68.36 | 0.49 | 1332.55 (13.33%) | 608.29 (6.08%) | POWERUSDT |
| all tune days | 329.01 | -597.67 | 601, 19407.61 | 178, -10377.31 | 32.29 | -58.30 | 0.55 | 7727.86 (77.28%) | 5596.60 (55.97%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 662 | 2.87 | 4.72 | 1.21 | 0.22 | none | 0.00 | 0.40 | 0.15 | 40.0 | 54200 | 77.6 | 127.13 | 4 |
| November 2026 | 557 | 3.77 | 9.94 | 1.08 | 1.44 | none | 0.00 | 0.50 | 0.20 | 40.0 | 37222 | 73.3 | 97.97 | 4 |
| December 1–18 2026 | 347 | 4.90 | 16.36 | 0.58 | 0.37 | none | 0.00 | 0.50 | 0.20 | 35.0 | 28708 | 72.9 | 120.69 | 4 |
| all tune days | 1566 | 3.64 | 8.99 | 1.02 | 0.63 | none | 0.00 | 0.50 | 0.20 | 40.0 | 120531 | 74.9 | 115.33 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.87 / 40.00 / 42.90; November 2026 24.56 / 27.86 / 30.17; December 1–18 2026 20.72 / 21.67 / 29.11; 

### `edge:147` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 24.00 · v2 mean score 33.41 · lowest block November 2026 (per-block m %/30 d: October 2026 40.11, November 2026 26.00, December 1–18 2026 40.24) · phases 4 · net per 1 000 $ mean open 124312 (guard 189319) · coins traded 81 · netted 1.3 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 44.40% | 42.96% | 4439.70 | 1015.19 | 10.15% | 78.6 | 13.31 | 3 | 323 | 45 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 25.25% | 25.25% | 2525.49 | 908.07 | 9.08% | 73.7 | 7.01 | 4 | 281 | 38 | ×8 (AKEUSDT) | 14 |
| December 1–18 2026 | 18 | 10000 | 5000 | 23.84% | 39.74% | 2384.16 | 618.56 | 6.19% | 77.3 | 10.51 | 4 | 172 | 41 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 93.49% | 35.50% | 9349.35 | 1015.19 | 10.15% | 76.5 | 10.20 | 4 | 776 | 81 | ×8 (QUSDT) | 14 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 203.32 | -528.87 | 254, 8015.84 | 69, -3576.14 | 31.56 | -51.83 | 0.61 | 3419.74 (34.20%) | 1717.87 (17.18%) | AGTUSDT |
| November 2026 | 209.38 | -516.16 | 207, 6186.24 | 74, -3660.75 | 29.89 | -49.47 | 0.60 | 1653.45 (16.53%) | 783.01 (7.83%) | PORTALUSDT |
| December 1–18 2026 | 332.93 | -493.75 | 133, 4503.97 | 39, -2119.81 | 33.86 | -54.35 | 0.62 | 1640.67 (16.41%) | 731.69 (7.32%) | POWERUSDT |
| all tune days | 332.93 | -528.87 | 594, 18706.05 | 182, -9356.71 | 31.49 | -51.41 | 0.61 | 8114.77 (81.15%) | 6106.12 (61.06%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 606 | 3.96 | 12.55 | 1.32 | 0.03 | none | 0.00 | 0.40 | 0.15 | 40.0 | 64641 | 68.7 | 146.52 | 3 |
| November 2026 | 535 | 4.11 | 8.41 | 0.75 | 4.86 | none | 0.00 | 0.40 | 0.20 | 40.0 | 33847 | 74.6 | 94.41 | 10 |
| December 1–18 2026 | 336 | 4.17 | 34.33 | 1.19 | 0.33 | none | 0.00 | 0.50 | 0.15 | 35.0 | 33613 | 70.9 | 141.91 | 3 |
| all tune days | 1477 | 4.06 | 16.98 | 1.08 | 1.38 | none | 0.00 | 0.50 | 0.20 | 40.0 | 130856 | 71.4 | 126.60 | 10 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.51 / 41.45 / 46.52; November 2026 25.25 / 26.00 / 29.25; December 1–18 2026 22.72 / 24.14 / 30.01; 

### `edge:148` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.37 · v2 mean score 24.11 · lowest block November 2026 (per-block m %/30 d: October 2026 31.59, November 2026 24.45, December 1–18 2026 27.86) · phases 4 · net per 1 000 $ mean open 187267 (guard 189319) · coins traded 82 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 39.16% | 37.89% | 3915.56 | 1156.86 | 11.57% | 78.5 | 10.24 | 5 | 311 | 45 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 22.60% | 22.60% | 2260.44 | 733.73 | 7.34% | 77.6 | 8.11 | 4 | 268 | 38 | ×8 (AKEUSDT) | 12 |
| December 1–18 2026 | 18 | 10000 | 5000 | 11.18% | 18.64% | 1118.13 | 632.07 | 6.32% | 77.8 | 6.65 | 4 | 158 | 41 | ×7 (AVAAIUSDT) | 11 |
| all tune days | 79 | 10000 | 5000 | 72.94% | 27.70% | 7294.13 | 1156.86 | 11.57% | 78.0 | 8.73 | 5 | 737 | 82 | ×8 (QUSDT) | 12 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 163.99 | -858.61 | 244, 7000.52 | 67, -3084.97 | 28.69 | -46.04 | 0.62 | 2838.40 (28.38%) | 966.41 (9.66%) | QUSDT |
| November 2026 | 238.08 | -445.17 | 208, 5351.69 | 60, -3091.24 | 25.73 | -51.52 | 0.50 | 1461.41 (14.61%) | 601.73 (6.02%) | PORTALUSDT |
| December 1–18 2026 | 304.41 | -443.16 | 123, 3128.89 | 35, -2010.76 | 25.44 | -57.45 | 0.44 | 548.46 (5.48%) | 51.42 (0.51%) | POWERUSDT |
| all tune days | 304.41 | -858.61 | 575, 15481.10 | 162, -8186.97 | 26.92 | -50.54 | 0.53 | 5807.74 (58.08%) | 3744.49 (37.44%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 591 | 0.34 | 4.29 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 106033 | 36.9 | 132.51 | 3 |
| November 2026 | 514 | 0.39 | 2.85 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 57806 | 39.1 | 87.95 | 8 |
| December 1–18 2026 | 308 | 1.95 | 25.72 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 27899 | 40.1 | 72.61 | 8 |
| all tune days | 1413 | 0.71 | 7.13 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 189597 | 38.5 | 103.24 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.20 / 32.65 / 39.16; November 2026 22.20 / 24.45 / 28.21; December 1–18 2026 11.18 / 16.72 / 24.81; 

### `edge:149` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 24.14 · v2 mean score 28.40 · lowest block November 2026 (per-block m %/30 d: October 2026 35.83, November 2026 28.15, December 1–18 2026 30.42) · phases 4 · net per 1 000 $ mean open 192973 (guard 189319) · coins traded 81 · netted 0.4 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 34.67% | 33.56% | 3467.45 | 893.16 | 8.93% | 75.7 | 8.94 | 3 | 317 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 29.00% | 29.00% | 2899.74 | 668.46 | 6.68% | 80.5 | 13.00 | 3 | 262 | 38 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.71% | 29.52% | 1771.13 | 464.14 | 4.64% | 76.8 | 9.17 | 3 | 177 | 40 | ×7 (AVAAIUSDT) | 7 |
| all tune days | 79 | 10000 | 5000 | 81.38% | 30.91% | 8138.32 | 893.16 | 8.93% | 77.6 | 10.01 | 3 | 756 | 85 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.95 | -807.98 | 240, 7453.13 | 77, -3985.68 | 31.05 | -51.76 | 0.60 | 2064.96 (20.65%) | 104.30 (1.04%) | AINUSDT |
| November 2026 | 162.79 | -443.30 | 211, 5428.78 | 51, -2529.03 | 25.73 | -49.59 | 0.52 | 2305.74 (23.06%) | 1298.19 (12.98%) | AGTUSDT |
| December 1–18 2026 | 275.12 | -250.35 | 136, 3614.77 | 41, -1843.63 | 26.58 | -44.97 | 0.59 | 1136.27 (11.36%) | 302.15 (3.02%) | POWERUSDT |
| all tune days | 275.12 | -807.98 | 587, 16496.67 | 169, -8358.35 | 28.10 | -49.46 | 0.57 | 6720.56 (67.21%) | 4612.49 (46.12%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 652 | 0.77 | 9.48 | 0.92 | 0.14 | none | 0.00 | 0.40 | 0.15 | 40.0 | 78604 | 44.1 | 106.36 | 3 |
| November 2026 | 528 | 0.38 | 2.19 | 1.14 | 2.82 | none | 0.00 | 0.45 | 0.10 | 45.0 | 74600 | 38.9 | 109.84 | 5 |
| December 1–18 2026 | 346 | 1.45 | 10.52 | 1.16 | 1.27 | none | 0.00 | 0.50 | 0.15 | 35.0 | 39054 | 45.4 | 102.38 | 1 |
| all tune days | 1526 | 0.79 | 7.11 | 1.05 | 0.79 | none | 0.00 | 0.50 | 0.15 | 45.0 | 191923 | 42.4 | 106.66 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.07 / 37.03 / 39.72; November 2026 26.01 / 28.15 / 30.43; December 1–18 2026 13.22 / 18.25 / 26.64; 

### `edge:150` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 22.91 · v2 mean score 30.24 · lowest block November 2026 (per-block m %/30 d: October 2026 38.26, November 2026 26.29, December 1–18 2026 34.01) · phases 4 · net per 1 000 $ mean open 191401 (guard 189319) · coins traded 81 · netted 0.7 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 36.35% | 35.17% | 3634.73 | 853.07 | 8.53% | 75.5 | 9.64 | 3 | 314 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 29.20% | 29.20% | 2919.63 | 532.50 | 5.33% | 79.2 | 14.55 | 3 | 269 | 39 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 20.28% | 33.80% | 2027.86 | 357.66 | 3.58% | 77.8 | 10.85 | 3 | 176 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 85.82% | 32.59% | 8582.22 | 853.07 | 8.53% | 77.3 | 11.02 | 3 | 759 | 84 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.31 | -759.89 | 237, 7628.87 | 77, -3994.14 | 32.19 | -51.87 | 0.62 | 2211.37 (22.11%) | 239.33 (2.39%) | AINUSDT |
| November 2026 | 163.45 | -317.47 | 213, 5506.43 | 56, -2586.80 | 25.85 | -46.19 | 0.56 | 2405.14 (24.05%) | 1549.53 (15.50%) | PORTALUSDT |
| December 1–18 2026 | 275.94 | -249.67 | 137, 3768.03 | 39, -1740.17 | 27.50 | -44.62 | 0.62 | 1341.96 (13.42%) | 483.54 (4.84%) | POWERUSDT |
| all tune days | 275.94 | -759.89 | 587, 16903.32 | 172, -8321.10 | 28.80 | -48.38 | 0.60 | 7128.77 (71.29%) | 4962.77 (49.63%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 649 | 1.23 | 11.51 | 1.23 | 0.09 | none | 0.00 | 0.40 | 0.15 | 40.0 | 79618 | 45.7 | 112.01 | 3 |
| November 2026 | 550 | 0.36 | 2.18 | 2.55 | 6.54 | none | 0.00 | 0.40 | 0.15 | 40.0 | 69708 | 41.9 | 106.17 | 4 |
| December 1–18 2026 | 345 | 1.74 | 9.26 | 1.16 | 1.11 | none | 0.00 | 0.50 | 0.15 | 35.0 | 43066 | 47.1 | 117.56 | 2 |
| all tune days | 1544 | 1.04 | 7.81 | 1.68 | 2.53 | none | 0.00 | 0.50 | 0.15 | 40.0 | 192650 | 44.5 | 111.17 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.03 / 39.54 / 42.79; November 2026 22.44 / 26.29 / 29.20; December 1–18 2026 15.14 / 20.41 / 28.59; 

### `edge:151` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 13.75 · v2 mean score 22.80 · lowest block November 2026 (per-block m %/30 d: October 2026 34.89, November 2026 18.04, December 1–18 2026 30.94) · phases 4 · net per 1 000 $ mean open 307870 (guard 189319) · coins traded 82 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 34.29% | 33.19% | 3429.39 | 849.80 | 8.50% | 77.5 | 11.26 | 4 | 306 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 17.32% | 17.32% | 1731.68 | 497.55 | 4.98% | 77.4 | 11.23 | 3 | 265 | 38 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.86% | 26.43% | 1585.53 | 340.31 | 3.40% | 71.8 | 10.93 | 3 | 177 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 67.47% | 25.62% | 6746.61 | 849.80 | 8.50% | 76.1 | 10.79 | 4 | 748 | 84 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.09 | -822.04 | 237, 6380.15 | 69, -2950.75 | 26.92 | -42.76 | 0.63 | 2546.78 (25.47%) | 1157.19 (11.57%) | AINUSDT |
| November 2026 | 176.22 | -327.48 | 205, 4307.74 | 60, -2576.05 | 21.01 | -42.93 | 0.49 | 1352.46 (13.52%) | 676.35 (6.76%) | PORTALUSDT |
| December 1–18 2026 | 258.73 | -157.51 | 127, 2932.17 | 50, -1346.64 | 23.09 | -26.93 | 0.86 | 1036.28 (10.36%) | 418.60 (4.19%) | POWERUSDT |
| all tune days | 258.73 | -822.04 | 569, 13620.05 | 179, -6873.44 | 23.94 | -38.40 | 0.62 | 5755.68 (57.56%) | 3968.45 (39.68%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 626 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 144750 | 23.7 | 109.57 | 3 |
| November 2026 | 523 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 75744 | 22.9 | 66.22 | 5 |
| December 1–18 2026 | 337 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 65755 | 24.1 | 94.10 | 2 |
| all tune days | 1486 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 287424 | 23.5 | 90.80 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.29 / 36.06 / 37.77; November 2026 16.35 / 18.04 / 24.94; December 1–18 2026 12.74 / 18.56 / 26.02; 

### `edge:152` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 17.28 · v2 mean score 25.09 · lowest block November 2026 (per-block m %/30 d: October 2026 33.64, November 2026 21.70, December 1–18 2026 31.07) · phases 4 · net per 1 000 $ mean open 312242 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 33.72% | 32.63% | 3371.76 | 817.45 | 8.17% | 77.5 | 9.81 | 4 | 325 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 21.08% | 21.08% | 2107.71 | 474.51 | 4.75% | 77.8 | 12.38 | 3 | 266 | 38 | ×9 (EVAAUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.51% | 25.85% | 1551.18 | 443.33 | 4.43% | 72.6 | 8.29 | 3 | 179 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 70.31% | 26.70% | 7030.65 | 817.45 | 8.17% | 76.5 | 9.73 | 4 | 770 | 85 | ×9 (EVAAUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 163.80 | -728.98 | 252, 6703.33 | 73, -3331.57 | 26.60 | -45.64 | 0.58 | 2182.80 (21.83%) | 672.72 (6.73%) | AINUSDT |
| November 2026 | 176.22 | -312.53 | 207, 4548.61 | 59, -2440.91 | 21.97 | -41.37 | 0.53 | 1640.77 (16.41%) | 838.67 (8.39%) | AGTUSDT |
| December 1–18 2026 | 259.55 | -236.78 | 130, 3151.53 | 49, -1600.35 | 24.24 | -32.66 | 0.74 | 984.83 (9.85%) | 304.89 (3.05%) | POWERUSDT |
| all tune days | 259.55 | -728.98 | 589, 14403.47 | 181, -7372.82 | 24.45 | -40.73 | 0.60 | 5942.27 (59.42%) | 3855.14 (38.55%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 659 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 131624 | 25.6 | 102.33 | 4 |
| November 2026 | 532 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 89668 | 23.5 | 79.24 | 4 |
| December 1–18 2026 | 348 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 60127 | 25.8 | 89.15 | 2 |
| all tune days | 1539 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 282850 | 24.9 | 91.37 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.25 / 34.76 / 44.22; November 2026 19.23 / 21.70 / 28.07; December 1–18 2026 12.34 / 18.64 / 23.20; 

### `edge:153` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 20.79 · v2 mean score 27.69 · lowest block November 2026 (per-block m %/30 d: October 2026 36.33, November 2026 24.69, December 1–18 2026 31.92) · phases 4 · net per 1 000 $ mean open 322197 (guard 189319) · coins traded 81 · netted 0.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 35.24% | 34.11% | 3524.33 | 770.26 | 7.70% | 77.1 | 10.41 | 5 | 323 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 24.87% | 24.87% | 2487.37 | 462.92 | 4.63% | 79.1 | 13.34 | 3 | 277 | 39 | ×8 (AKEUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.89% | 28.15% | 1688.93 | 442.98 | 4.43% | 75.8 | 9.29 | 2 | 178 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 77.01% | 29.24% | 7700.63 | 770.26 | 7.70% | 77.5 | 10.70 | 5 | 778 | 84 | ×8 (QUSDT) | 6 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 164.88 | -689.42 | 249, 6748.99 | 74, -3224.66 | 27.10 | -43.58 | 0.62 | 2308.90 (23.09%) | 772.73 (7.73%) | AINUSDT |
| November 2026 | 176.22 | -297.59 | 219, 4865.83 | 58, -2378.46 | 22.22 | -41.01 | 0.54 | 2022.58 (20.23%) | 1196.23 (11.96%) | AGTUSDT |
| December 1–18 2026 | 260.37 | -236.10 | 135, 3256.07 | 43, -1567.14 | 24.12 | -36.45 | 0.66 | 1079.08 (10.79%) | 418.75 (4.19%) | POWERUSDT |
| all tune days | 260.37 | -689.42 | 603, 14870.89 | 175, -7170.26 | 24.66 | -40.97 | 0.60 | 6549.08 (65.49%) | 4407.63 (44.08%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 656 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 135578 | 26.0 | 107.45 | 4 |
| November 2026 | 556 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 101793 | 24.4 | 89.47 | 2 |
| December 1–18 2026 | 347 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 63459 | 26.6 | 97.34 | 3 |
| all tune days | 1559 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 301467 | 25.5 | 98.79 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.80 / 37.54 / 46.74; November 2026 20.64 / 24.69 / 28.43; December 1–18 2026 13.37 / 19.15 / 24.50; 

### `edge:154` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.99 · v2 mean score 27.04 · lowest block November 2026 (per-block m %/30 d: October 2026 37.67, November 2026 25.25, December 1–18 2026 30.67) · phases 4 · net per 1 000 $ mean open 309311 (guard 189319) · coins traded 82 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 39.04% | 37.78% | 3904.35 | 610.26 | 6.10% | 76.6 | 13.81 | 3 | 304 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 24.55% | 24.55% | 2455.29 | 433.47 | 4.33% | 78.4 | 14.47 | 3 | 264 | 38 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.48% | 27.46% | 1647.55 | 410.18 | 4.10% | 75.6 | 10.78 | 3 | 176 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 80.07% | 30.41% | 8007.19 | 610.26 | 6.10% | 77.0 | 13.01 | 3 | 744 | 84 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 170.30 | -598.93 | 233, 6574.96 | 71, -2670.61 | 28.22 | -37.61 | 0.75 | 2753.55 (27.54%) | 1355.16 (13.55%) | QUSDT |
| November 2026 | 177.33 | -284.51 | 207, 4663.64 | 57, -2208.36 | 22.53 | -38.74 | 0.58 | 1967.46 (19.67%) | 1133.20 (11.33%) | AGTUSDT |
| December 1–18 2026 | 251.63 | -161.58 | 133, 3029.55 | 43, -1382.00 | 22.78 | -32.14 | 0.71 | 1083.38 (10.83%) | 471.00 (4.71%) | POWERUSDT |
| all tune days | 251.63 | -598.93 | 573, 14268.16 | 171, -6260.97 | 24.90 | -36.61 | 0.68 | 6806.12 (68.06%) | 4816.00 (48.16%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 624 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 147289 | 26.5 | 125.14 | 2 |
| November 2026 | 521 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 97310 | 25.2 | 94.25 | 5 |
| December 1–18 2026 | 336 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 61297 | 26.9 | 98.07 | 2 |
| all tune days | 1481 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 306698 | 26.1 | 108.13 | 5 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 38.51 / 38.93 / 40.02; November 2026 22.28 / 25.25 / 30.30; December 1–18 2026 11.86 / 18.40 / 22.53; 

### `edge:155` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 16.26 · v2 mean score 24.82 · lowest block November 2026 (per-block m %/30 d: October 2026 32.36, November 2026 20.28, December 1–18 2026 32.91) · phases 4 · net per 1 000 $ mean open 333179 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.95% | 31.89% | 3295.32 | 851.34 | 8.51% | 76.9 | 9.36 | 4 | 325 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 18.90% | 18.90% | 1890.25 | 511.79 | 5.12% | 78.3 | 11.10 | 3 | 267 | 38 | ×9 (EVAAUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.61% | 27.69% | 1661.16 | 281.26 | 2.81% | 74.9 | 10.35 | 3 | 179 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 68.47% | 26.00% | 6846.73 | 851.34 | 8.51% | 76.9 | 9.69 | 4 | 771 | 85 | ×9 (EVAAUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.17 | -735.87 | 250, 6563.05 | 75, -3267.73 | 26.25 | -43.57 | 0.60 | 2175.28 (21.75%) | 692.79 (6.93%) | AINUSDT |
| November 2026 | 175.55 | -325.61 | 209, 4402.00 | 58, -2511.76 | 21.06 | -43.31 | 0.49 | 1465.03 (14.65%) | 813.93 (8.14%) | PORTALUSDT |
| December 1–18 2026 | 247.80 | -251.37 | 134, 3119.46 | 45, -1458.30 | 23.28 | -32.41 | 0.72 | 995.42 (9.95%) | 362.31 (3.62%) | POWERUSDT |
| all tune days | 247.80 | -735.87 | 593, 14084.52 | 178, -7237.78 | 23.75 | -40.66 | 0.58 | 5802.01 (58.02%) | 3840.68 (38.41%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 659 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 140897 | 23.4 | 100.01 | 4 |
| November 2026 | 534 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 85249 | 22.2 | 70.80 | 4 |
| December 1–18 2026 | 348 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 70336 | 23.6 | 95.47 | 4 |
| all tune days | 1541 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 297955 | 23.0 | 88.86 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.84 / 33.44 / 42.88; November 2026 18.90 / 20.28 / 26.94; December 1–18 2026 12.72 / 19.74 / 24.59; 

### `edge:156` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 15.42 · v2 mean score 24.56 · lowest block November 2026 (per-block m %/30 d: October 2026 33.88, November 2026 20.82, December 1–18 2026 30.76) · phases 4 · net per 1 000 $ mean open 366497 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 31.50% | 30.49% | 3150.26 | 970.38 | 9.70% | 76.7 | 8.71 | 5 | 326 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 19.33% | 19.33% | 1932.97 | 535.86 | 5.36% | 77.3 | 10.11 | 5 | 278 | 39 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.59% | 27.64% | 1658.61 | 300.03 | 3.00% | 73.6 | 10.57 | 2 | 178 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 67.42% | 25.60% | 6741.85 | 970.38 | 9.70% | 76.2 | 9.26 | 5 | 782 | 84 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 131.84 | -885.84 | 250, 6567.84 | 76, -3417.58 | 26.27 | -44.97 | 0.58 | 2098.78 (20.99%) | 544.69 (5.45%) | AINUSDT |
| November 2026 | 170.24 | -338.69 | 215, 4398.81 | 63, -2465.84 | 20.46 | -39.14 | 0.52 | 1546.18 (15.46%) | 898.37 (8.98%) | PORTALUSDT |
| December 1–18 2026 | 245.34 | -251.71 | 131, 3056.38 | 47, -1397.76 | 23.33 | -29.74 | 0.78 | 1016.22 (10.16%) | 425.28 (4.25%) | POWERUSDT |
| all tune days | 245.34 | -885.84 | 596, 14023.03 | 186, -7281.18 | 23.53 | -39.15 | 0.60 | 5692.57 (56.93%) | 3749.55 (37.50%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 659 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 157683 | 20.0 | 95.61 | 4 |
| November 2026 | 558 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 97844 | 19.8 | 69.28 | 4 |
| December 1–18 2026 | 347 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 78397 | 21.2 | 95.60 | 3 |
| all tune days | 1564 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 334379 | 20.2 | 86.21 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.50 / 35.01 / 41.33; November 2026 15.17 / 20.82 / 25.95; December 1–18 2026 10.73 / 18.46 / 23.88; 

### `edge:157` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 21.07 · v2 mean score 27.08 · lowest block November 2026 (per-block m %/30 d: October 2026 38.65, November 2026 23.56, December 1–18 2026 31.97) · phases 4 · net per 1 000 $ mean open 129728 (guard 189319) · coins traded 81 · netted 0.4 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 39.14% | 37.87% | 3913.56 | 829.54 | 8.30% | 77.6 | 11.66 | 3 | 299 | 43 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 5000 | 21.69% | 21.69% | 2168.65 | 1019.97 | 10.20% | 76.2 | 6.91 | 4 | 260 | 39 | ×8 (AKEUSDT) | 14 |
| December 1–18 2026 | 18 | 10000 | 5000 | 19.74% | 32.89% | 1973.65 | 459.89 | 4.60% | 77.7 | 10.34 | 3 | 157 | 39 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 80.56% | 30.59% | 8055.86 | 1019.97 | 10.20% | 77.1 | 9.64 | 4 | 716 | 83 | ×8 (QUSDT) | 14 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 253.05 | -616.45 | 232, 7745.57 | 67, -3832.01 | 33.39 | -57.19 | 0.58 | 2844.56 (28.45%) | 1358.19 (13.58%) | AINUSDT |
| November 2026 | 327.40 | -523.63 | 198, 6182.19 | 62, -4013.55 | 31.22 | -64.73 | 0.48 | 1434.27 (14.34%) | 609.88 (6.10%) | EVAAUSDT |
| December 1–18 2026 | 263.91 | -438.54 | 122, 4105.14 | 35, -2131.49 | 33.65 | -60.90 | 0.55 | 1284.05 (12.84%) | 681.00 (6.81%) | POWERUSDT |
| all tune days | 327.40 | -616.45 | 552, 18032.90 | 164, -9977.04 | 32.67 | -60.84 | 0.54 | 7055.23 (70.55%) | 5198.57 (51.99%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 611 | 2.62 | 4.43 | 0.98 | 0.03 | none | 0.00 | 0.40 | 0.15 | 40.0 | 55596 | 70.4 | 128.10 | 4 |
| November 2026 | 522 | 3.64 | 7.93 | 0.38 | 0.24 | none | 0.00 | 0.50 | 0.15 | 40.0 | 32182 | 67.4 | 83.09 | 8 |
| December 1–18 2026 | 315 | 4.44 | 17.75 | 0.63 | 0.40 | none | 0.00 | 0.50 | 0.15 | 35.0 | 30893 | 63.9 | 125.31 | 3 |
| all tune days | 1448 | 3.38 | 8.63 | 0.69 | 0.05 | none | 0.00 | 0.50 | 0.15 | 40.0 | 118872 | 67.8 | 111.27 | 8 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 36.31 / 39.94 / 42.09; November 2026 21.36 / 23.56 / 27.37; December 1–18 2026 14.71 / 19.18 / 25.59; 

### `edge:158` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 25.24 · v2 mean score 29.87 · lowest block November 2026 (per-block m %/30 d: October 2026 38.36, November 2026 26.61, December 1–18 2026 34.28) · phases 4 · net per 1 000 $ mean open 129534 (guard 189319) · coins traded 80 · netted 0.9 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 40.68% | 39.37% | 4068.35 | 913.39 | 9.13% | 78.5 | 13.84 | 3 | 302 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 27.28% | 27.28% | 2727.88 | 760.12 | 7.60% | 75.8 | 7.92 | 4 | 260 | 38 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 19.13% | 31.89% | 1913.10 | 487.49 | 4.87% | 76.3 | 8.94 | 4 | 156 | 40 | ×7 (AVAAIUSDT) | 10 |
| all tune days | 79 | 10000 | 5000 | 87.09% | 33.07% | 8709.34 | 913.39 | 9.13% | 77.0 | 10.27 | 4 | 718 | 80 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 204.96 | -583.40 | 237, 7335.59 | 65, -3267.23 | 30.95 | -50.27 | 0.62 | 3158.41 (31.58%) | 1459.41 (14.59%) | AGTUSDT |
| November 2026 | 208.49 | -521.77 | 197, 5831.63 | 63, -3103.75 | 29.60 | -49.27 | 0.60 | 1968.47 (19.68%) | 1008.63 (10.09%) | PORTALUSDT |
| December 1–18 2026 | 330.84 | -447.69 | 119, 3967.00 | 37, -2053.90 | 33.34 | -55.51 | 0.60 | 1131.39 (11.31%) | 302.70 (3.03%) | POWERUSDT |
| all tune days | 330.84 | -583.40 | 553, 17134.22 | 165, -8424.88 | 30.98 | -51.06 | 0.61 | 7514.29 (75.14%) | 5650.24 (56.50%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 571 | 3.85 | 10.51 | 1.05 | 0.13 | none | 0.00 | 0.40 | 0.15 | 40.0 | 65533 | 62.1 | 142.50 | 3 |
| November 2026 | 499 | 4.01 | 6.96 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.20 | 40.0 | 40717 | 67.0 | 109.33 | 6 |
| December 1–18 2026 | 300 | 4.00 | 33.68 | 0.67 | 0.38 | none | 0.00 | 0.50 | 0.15 | 35.0 | 30032 | 63.7 | 127.54 | 8 |
| all tune days | 1370 | 3.94 | 14.49 | 0.58 | 0.14 | none | 0.00 | 0.50 | 0.20 | 40.0 | 135413 | 64.3 | 127.14 | 6 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 36.48 / 39.64 / 40.76; November 2026 24.74 / 26.61 / 27.46; December 1–18 2026 19.13 / 20.57 / 29.08; 

### `edge:159` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 22.93 · v2 mean score 31.31 · lowest block November 2026 (per-block m %/30 d: October 2026 39.30, November 2026 24.42, December 1–18 2026 37.62) · phases 4 · net per 1 000 $ mean open 124060 (guard 189319) · coins traded 80 · netted 1.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 42.07% | 40.72% | 4207.40 | 1015.19 | 10.15% | 78.8 | 13.43 | 3 | 302 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 24.24% | 24.24% | 2423.95 | 899.97 | 9.00% | 74.6 | 6.80 | 4 | 260 | 38 | ×8 (AKEUSDT) | 14 |
| December 1–18 2026 | 18 | 10000 | 5000 | 22.21% | 37.01% | 2220.84 | 606.37 | 6.06% | 78.0 | 9.69 | 3 | 159 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 88.52% | 33.62% | 8852.19 | 1015.19 | 10.15% | 77.1 | 9.87 | 4 | 721 | 80 | ×8 (QUSDT) | 14 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 203.32 | -528.87 | 238, 7700.89 | 64, -3493.49 | 32.36 | -54.59 | 0.59 | 3200.52 (32.01%) | 1494.42 (14.94%) | AGTUSDT |
| November 2026 | 209.38 | -516.16 | 194, 5983.63 | 66, -3559.68 | 30.84 | -53.93 | 0.57 | 1647.21 (16.47%) | 813.94 (8.14%) | PORTALUSDT |
| December 1–18 2026 | 332.93 | -493.75 | 124, 4388.07 | 35, -2167.23 | 35.39 | -61.92 | 0.57 | 1468.48 (14.68%) | 578.08 (5.78%) | POWERUSDT |
| all tune days | 332.93 | -528.87 | 556, 18072.59 | 165, -9220.40 | 32.50 | -55.88 | 0.58 | 7642.42 (76.42%) | 5726.48 (57.26%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 568 | 4.23 | 13.24 | 1.06 | 0.12 | none | 0.00 | 0.40 | 0.15 | 40.0 | 64116 | 65.6 | 148.15 | 3 |
| November 2026 | 506 | 4.35 | 8.76 | 0.79 | 4.95 | none | 0.00 | 0.40 | 0.20 | 40.0 | 33521 | 72.3 | 95.81 | 10 |
| December 1–18 2026 | 317 | 4.10 | 36.95 | 0.63 | 0.33 | none | 0.00 | 0.50 | 0.15 | 35.0 | 31953 | 69.5 | 140.12 | 3 |
| all tune days | 1391 | 4.24 | 17.96 | 0.86 | 1.50 | none | 0.00 | 0.50 | 0.20 | 40.0 | 128205 | 69.0 | 127.28 | 10 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 35.66 / 40.61 / 44.07; November 2026 24.04 / 24.42 / 27.03; December 1–18 2026 22.06 / 22.57 / 29.99; 

### `edge:160` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.50 · v2 mean score 23.26 · lowest block November 2026 (per-block m %/30 d: October 2026 30.01, November 2026 24.00, December 1–18 2026 27.38) · phases 4 · net per 1 000 $ mean open 186576 (guard 189319) · coins traded 81 · netted 0.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 30.10% | 29.13% | 3009.60 | 1147.74 | 11.48% | 79.6 | 8.04 | 3 | 304 | 43 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 21.97% | 21.97% | 2196.74 | 798.09 | 7.98% | 75.9 | 9.34 | 3 | 257 | 39 | ×8 (AKEUSDT) | 11 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.73% | 27.88% | 1672.54 | 531.37 | 5.31% | 75.8 | 8.68 | 3 | 161 | 39 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 68.79% | 26.12% | 6878.89 | 1147.74 | 11.48% | 77.4 | 8.53 | 3 | 722 | 83 | ×8 (QUSDT) | 11 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 261.33 | -936.79 | 242, 7222.55 | 62, -4212.94 | 29.85 | -67.95 | 0.44 | 1711.33 (17.11%) | 160.09 (1.60%) | QUSDT |
| November 2026 | 282.31 | -445.17 | 195, 5651.85 | 62, -3455.11 | 28.98 | -55.73 | 0.52 | 1427.06 (14.27%) | 389.18 (3.89%) | AGTUSDT |
| December 1–18 2026 | 244.72 | -442.60 | 122, 3560.81 | 39, -1888.27 | 29.19 | -48.42 | 0.60 | 1075.29 (10.75%) | 519.92 (5.20%) | POWERUSDT |
| all tune days | 282.31 | -936.79 | 559, 16435.21 | 163, -9556.33 | 29.40 | -58.63 | 0.50 | 5567.05 (55.67%) | 3745.32 (37.45%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 612 | 0.16 | 1.52 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.15 | 40.0 | 70641 | 42.6 | 98.35 | 4 |
| November 2026 | 517 | 0.58 | 3.27 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.15 | 40.0 | 53355 | 41.2 | 84.98 | 5 |
| December 1–18 2026 | 317 | 2.21 | 17.91 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 40977 | 40.8 | 105.52 | 4 |
| all tune days | 1446 | 0.76 | 6.06 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 40.0 | 165146 | 41.7 | 95.14 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 30.10 / 31.01 / 35.44; November 2026 21.97 / 24.00 / 25.96; December 1–18 2026 10.45 / 16.43 / 23.63; 

### `edge:161` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 22.57 · v2 mean score 26.66 · lowest block November 2026 (per-block m %/30 d: October 2026 33.19, November 2026 26.69, December 1–18 2026 27.84) · phases 4 · net per 1 000 $ mean open 190633 (guard 189319) · coins traded 80 · netted 0.3 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.93% | 31.86% | 3292.58 | 875.99 | 8.76% | 77.0 | 8.90 | 3 | 300 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 29.02% | 29.02% | 2902.11 | 598.15 | 5.98% | 81.1 | 12.85 | 3 | 249 | 38 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.89% | 26.48% | 1588.99 | 504.94 | 5.05% | 75.4 | 8.24 | 3 | 167 | 40 | ×7 (AVAAIUSDT) | 9 |
| all tune days | 79 | 10000 | 5000 | 77.84% | 29.56% | 7783.68 | 875.99 | 8.76% | 78.1 | 9.80 | 3 | 716 | 85 | ×9 (EVAAUSDT) | 9 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.95 | -807.98 | 231, 7129.23 | 69, -3836.65 | 30.86 | -55.60 | 0.56 | 1917.63 (19.18%) | 43.27 (0.43%) | AINUSDT |
| November 2026 | 160.51 | -443.30 | 202, 5261.04 | 47, -2358.93 | 26.04 | -50.19 | 0.52 | 2316.57 (23.17%) | 1253.18 (12.53%) | AGTUSDT |
| December 1–18 2026 | 275.12 | -265.16 | 126, 3443.07 | 41, -1854.08 | 27.33 | -45.22 | 0.60 | 963.65 (9.64%) | 164.84 (1.65%) | POWERUSDT |
| all tune days | 275.12 | -807.98 | 559, 15833.34 | 157, -8049.66 | 28.32 | -51.27 | 0.55 | 6444.48 (64.44%) | 4282.87 (42.83%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 613 | 0.65 | 8.62 | 0.98 | 0.14 | none | 0.00 | 0.40 | 0.15 | 40.0 | 79160 | 41.6 | 107.43 | 3 |
| November 2026 | 501 | 0.40 | 2.19 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 77545 | 37.4 | 115.85 | 5 |
| December 1–18 2026 | 327 | 1.53 | 11.73 | 1.22 | 1.41 | none | 0.00 | 0.50 | 0.15 | 35.0 | 36189 | 43.9 | 97.19 | 3 |
| all tune days | 1441 | 0.76 | 6.86 | 0.69 | 0.23 | none | 0.00 | 0.50 | 0.15 | 45.0 | 192009 | 40.5 | 108.03 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 30.22 / 34.30 / 37.39; November 2026 25.66 / 26.69 / 29.02; December 1–18 2026 12.39 / 16.71 / 25.46; 

### `edge:162` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 21.39 · v2 mean score 28.16 · lowest block November 2026 (per-block m %/30 d: October 2026 35.50, November 2026 24.25, December 1–18 2026 31.27) · phases 4 · net per 1 000 $ mean open 185071 (guard 189319) · coins traded 80 · netted 0.5 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 34.52% | 33.41% | 3451.88 | 835.98 | 8.36% | 76.6 | 9.73 | 4 | 295 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 28.02% | 28.02% | 2802.02 | 565.88 | 5.66% | 79.6 | 12.94 | 3 | 255 | 39 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 18.52% | 30.87% | 1852.37 | 363.18 | 3.63% | 77.0 | 9.89 | 3 | 165 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 81.06% | 30.78% | 8106.26 | 835.98 | 8.36% | 77.8 | 10.61 | 4 | 715 | 84 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.31 | -759.89 | 226, 7248.68 | 69, -3796.80 | 32.07 | -55.03 | 0.58 | 2079.43 (20.79%) | 201.54 (2.02%) | AINUSDT |
| November 2026 | 161.84 | -323.05 | 203, 5262.33 | 52, -2460.31 | 25.92 | -47.31 | 0.55 | 2259.92 (22.60%) | 1399.92 (14.00%) | PORTALUSDT |
| December 1–18 2026 | 275.94 | -264.67 | 127, 3602.94 | 38, -1750.58 | 28.37 | -46.07 | 0.62 | 1175.80 (11.76%) | 352.66 (3.53%) | POWERUSDT |
| all tune days | 275.94 | -759.89 | 556, 16113.95 | 159, -8007.69 | 28.98 | -50.36 | 0.58 | 6739.27 (67.39%) | 4575.77 (45.76%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 608 | 1.15 | 10.82 | 1.32 | 0.10 | none | 0.00 | 0.40 | 0.15 | 40.0 | 80615 | 42.8 | 113.55 | 3 |
| November 2026 | 517 | 0.39 | 2.27 | 1.16 | 7.02 | none | 0.00 | 0.40 | 0.10 | 40.0 | 69823 | 40.1 | 108.40 | 4 |
| December 1–18 2026 | 326 | 1.84 | 10.14 | 1.23 | 1.21 | none | 0.00 | 0.50 | 0.15 | 35.0 | 40654 | 45.6 | 113.64 | 2 |
| all tune days | 1451 | 1.03 | 7.71 | 1.24 | 2.75 | none | 0.00 | 0.50 | 0.15 | 40.0 | 191080 | 42.4 | 111.73 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.40 / 36.68 / 39.36; November 2026 22.30 / 24.25 / 28.02; December 1–18 2026 14.35 / 18.76 / 27.44; 

### `edge:163` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 14.99 · v2 mean score 22.08 · lowest block November 2026 (per-block m %/30 d: October 2026 32.68, November 2026 17.97, December 1–18 2026 29.64) · phases 4 · net per 1 000 $ mean open 306769 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 31.63% | 30.61% | 3162.91 | 822.04 | 8.22% | 78.5 | 10.93 | 4 | 288 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 17.70% | 17.70% | 1769.58 | 497.66 | 4.98% | 78.1 | 10.95 | 3 | 251 | 38 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.22% | 25.37% | 1521.93 | 261.06 | 2.61% | 71.3 | 11.40 | 3 | 167 | 40 | ×7 (AVAAIUSDT) | 2 |
| all tune days | 79 | 10000 | 5000 | 64.54% | 24.51% | 6454.41 | 822.04 | 8.22% | 76.6 | 10.80 | 4 | 706 | 84 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.09 | -822.04 | 226, 6015.88 | 62, -2852.98 | 26.62 | -46.02 | 0.58 | 2334.74 (23.35%) | 1023.27 (10.23%) | AINUSDT |
| November 2026 | 176.22 | -327.48 | 196, 4094.71 | 55, -2325.14 | 20.89 | -42.28 | 0.49 | 1352.93 (13.53%) | 626.61 (6.27%) | PORTALUSDT |
| December 1–18 2026 | 258.73 | -157.51 | 119, 2795.35 | 48, -1273.43 | 23.49 | -26.53 | 0.89 | 995.83 (9.96%) | 416.71 (4.17%) | POWERUSDT |
| all tune days | 258.73 | -822.04 | 541, 12905.95 | 165, -6451.55 | 23.86 | -39.10 | 0.61 | 5476.77 (54.77%) | 3736.27 (37.36%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 586 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 140084 | 22.6 | 107.95 | 3 |
| November 2026 | 495 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 81419 | 21.7 | 71.50 | 5 |
| December 1–18 2026 | 319 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 65919 | 23.1 | 95.42 | 1 |
| all tune days | 1400 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 288479 | 22.4 | 92.21 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.63 / 33.77 / 36.13; November 2026 16.78 / 17.97 / 22.75; December 1–18 2026 12.14 / 17.78 / 25.17; 

### `edge:164` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 18.49 · v2 mean score 24.53 · lowest block November 2026 (per-block m %/30 d: October 2026 31.19, November 2026 21.50, December 1–18 2026 30.17) · phases 4 · net per 1 000 $ mean open 313264 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 31.08% | 30.08% | 3108.30 | 792.28 | 7.92% | 78.1 | 9.32 | 4 | 306 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 21.93% | 21.93% | 2193.06 | 404.31 | 4.04% | 79.0 | 12.25 | 3 | 252 | 38 | ×9 (EVAAUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.52% | 25.87% | 1552.18 | 341.26 | 3.41% | 71.6 | 9.30 | 3 | 169 | 40 | ×7 (AVAAIUSDT) | 7 |
| all tune days | 79 | 10000 | 5000 | 68.54% | 26.03% | 6853.54 | 792.28 | 7.92% | 76.9 | 9.89 | 4 | 727 | 85 | ×9 (EVAAUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 163.80 | -728.98 | 239, 6349.88 | 67, -3241.58 | 26.57 | -48.38 | 0.55 | 1988.97 (19.89%) | 564.90 (5.65%) | AINUSDT |
| November 2026 | 176.22 | -312.53 | 199, 4358.23 | 53, -2165.17 | 21.90 | -40.85 | 0.54 | 1741.44 (17.41%) | 880.18 (8.80%) | AGTUSDT |
| December 1–18 2026 | 259.55 | -255.35 | 121, 2984.74 | 48, -1432.56 | 24.67 | -29.84 | 0.83 | 1008.40 (10.08%) | 367.08 (3.67%) | POWERUSDT |
| all tune days | 259.55 | -728.98 | 559, 13692.85 | 168, -6839.31 | 24.50 | -40.71 | 0.60 | 5766.08 (57.66%) | 3776.92 (37.77%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 619 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 127143 | 24.4 | 100.43 | 4 |
| November 2026 | 505 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 97970 | 22.4 | 86.85 | 2 |
| December 1–18 2026 | 329 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 63317 | 24.5 | 94.36 | 6 |
| all tune days | 1453 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 289430 | 23.7 | 94.34 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.02 / 32.23 / 42.47; November 2026 19.80 / 21.50 / 25.83; December 1–18 2026 12.27 / 18.10 / 22.53; 

### `edge:165` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 21.16 · v2 mean score 27.12 · lowest block November 2026 (per-block m %/30 d: October 2026 34.09, November 2026 23.87, December 1–18 2026 30.88) · phases 4 · net per 1 000 $ mean open 322222 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.54% | 31.49% | 3253.67 | 744.98 | 7.45% | 78.5 | 10.03 | 4 | 302 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 24.72% | 24.72% | 2472.22 | 438.96 | 4.39% | 80.2 | 12.63 | 3 | 262 | 39 | ×8 (AKEUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.12% | 28.53% | 1712.00 | 298.02 | 2.98% | 75.4 | 10.55 | 2 | 167 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 74.38% | 28.25% | 7437.90 | 744.98 | 7.45% | 78.4 | 10.80 | 4 | 731 | 84 | ×8 (QUSDT) | 6 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 164.88 | -689.42 | 237, 6378.89 | 65, -3125.22 | 26.92 | -48.08 | 0.56 | 2133.51 (21.34%) | 673.97 (6.74%) | AINUSDT |
| November 2026 | 176.22 | -297.59 | 210, 4593.74 | 52, -2121.52 | 21.87 | -40.80 | 0.54 | 2023.48 (20.23%) | 1144.09 (11.44%) | PORTALUSDT |
| December 1–18 2026 | 260.37 | -254.86 | 126, 3113.56 | 41, -1401.56 | 24.71 | -34.18 | 0.72 | 1124.37 (11.24%) | 502.63 (5.03%) | POWERUSDT |
| all tune days | 260.37 | -689.42 | 573, 14086.20 | 158, -6648.30 | 24.58 | -42.08 | 0.58 | 6346.53 (63.47%) | 4311.35 (43.11%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 614 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 131618 | 24.7 | 105.98 | 4 |
| November 2026 | 523 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 106514 | 23.2 | 94.54 | 2 |
| December 1–18 2026 | 328 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 67847 | 25.2 | 104.39 | 2 |
| all tune days | 1465 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 306543 | 24.3 | 101.54 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.54 / 35.23 / 43.98; November 2026 20.95 / 23.87 / 26.37; December 1–18 2026 13.17 / 18.53 / 23.60; 

### `edge:166` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.25 · v2 mean score 25.78 · lowest block November 2026 (per-block m %/30 d: October 2026 36.28, November 2026 23.89, December 1–18 2026 29.71) · phases 4 · net per 1 000 $ mean open 307823 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 37.33% | 36.13% | 3733.10 | 598.93 | 5.99% | 78.4 | 13.88 | 3 | 287 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 23.19% | 23.19% | 2319.29 | 433.57 | 4.34% | 78.8 | 13.61 | 3 | 250 | 38 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.25% | 27.08% | 1625.02 | 288.72 | 2.89% | 74.7 | 11.85 | 3 | 166 | 40 | ×7 (AVAAIUSDT) | 2 |
| all tune days | 79 | 10000 | 5000 | 76.77% | 29.15% | 7677.41 | 598.93 | 5.99% | 77.7 | 13.15 | 3 | 703 | 84 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 170.30 | -598.93 | 225, 6266.95 | 62, -2533.85 | 27.85 | -40.87 | 0.68 | 2635.13 (26.35%) | 1263.80 (12.64%) | QUSDT |
| November 2026 | 177.33 | -284.51 | 197, 4406.25 | 53, -2086.96 | 22.37 | -39.38 | 0.57 | 1845.02 (18.45%) | 1006.05 (10.06%) | AGTUSDT |
| December 1–18 2026 | 251.63 | -161.58 | 124, 2888.88 | 42, -1263.86 | 23.30 | -30.09 | 0.77 | 1082.17 (10.82%) | 507.53 (5.08%) | POWERUSDT |
| all tune days | 251.63 | -598.93 | 546, 13562.09 | 157, -5884.67 | 24.84 | -37.48 | 0.66 | 6529.18 (65.29%) | 4598.58 (45.99%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 585 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 148708 | 25.1 | 127.63 | 2 |
| November 2026 | 493 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 95479 | 24.3 | 94.09 | 5 |
| December 1–18 2026 | 318 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 63132 | 25.7 | 102.20 | 1 |
| all tune days | 1396 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 307834 | 24.9 | 109.99 | 5 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 35.59 / 37.49 / 38.72; November 2026 21.61 / 23.89 / 27.79; December 1–18 2026 11.10 / 17.82 / 21.87; 

### `edge:167` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 16.51 · v2 mean score 23.74 · lowest block November 2026 (per-block m %/30 d: October 2026 30.05, November 2026 19.52, December 1–18 2026 31.68) · phases 4 · net per 1 000 $ mean open 329355 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 30.18% | 29.20% | 3017.68 | 851.34 | 8.51% | 77.1 | 8.81 | 3 | 306 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 19.20% | 19.20% | 1919.69 | 442.31 | 4.42% | 79.1 | 11.30 | 3 | 253 | 38 | ×9 (EVAAUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.10% | 26.84% | 1610.26 | 307.98 | 3.08% | 74.0 | 10.74 | 3 | 169 | 40 | ×7 (AVAAIUSDT) | 7 |
| all tune days | 79 | 10000 | 5000 | 65.48% | 24.86% | 6547.62 | 851.34 | 8.51% | 77.1 | 9.59 | 3 | 728 | 85 | ×9 (EVAAUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.17 | -735.87 | 236, 6214.90 | 70, -3197.22 | 26.33 | -45.67 | 0.58 | 1957.12 (19.57%) | 564.37 (5.64%) | AINUSDT |
| November 2026 | 175.55 | -325.61 | 200, 4227.30 | 53, -2307.61 | 21.14 | -43.54 | 0.49 | 1481.51 (14.82%) | 750.95 (7.51%) | PORTALUSDT |
| December 1–18 2026 | 247.80 | -265.90 | 125, 2962.04 | 44, -1351.78 | 23.70 | -30.72 | 0.77 | 966.81 (9.67%) | 370.19 (3.70%) | POWERUSDT |
| all tune days | 247.80 | -735.87 | 561, 13404.24 | 167, -6856.61 | 23.89 | -41.06 | 0.58 | 5492.90 (54.93%) | 3631.85 (36.32%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 619 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 135007 | 22.4 | 97.50 | 4 |
| November 2026 | 507 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 90594 | 21.2 | 75.73 | 2 |
| December 1–18 2026 | 329 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 71611 | 22.5 | 97.89 | 6 |
| all tune days | 1455 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 298415 | 21.9 | 90.00 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 30.18 / 31.05 / 41.23; November 2026 18.61 / 19.52 / 24.64; December 1–18 2026 12.19 / 19.01 / 23.89; 

### `edge:168` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 14.93 · v2 mean score 22.89 · lowest block November 2026 (per-block m %/30 d: October 2026 31.29, November 2026 19.71, December 1–18 2026 29.64) · phases 4 · net per 1 000 $ mean open 357776 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 28.13% | 27.22% | 2813.07 | 976.64 | 9.77% | 76.1 | 7.87 | 4 | 305 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 18.48% | 18.48% | 1848.19 | 509.78 | 5.10% | 77.2 | 9.71 | 5 | 263 | 39 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.44% | 27.41% | 1644.47 | 266.14 | 2.66% | 73.1 | 11.43 | 2 | 167 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 63.06% | 23.95% | 6305.73 | 976.64 | 9.77% | 75.8 | 8.89 | 5 | 735 | 84 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 131.84 | -885.84 | 232, 6163.05 | 73, -3349.98 | 26.56 | -45.89 | 0.58 | 1834.93 (18.35%) | 448.35 (4.48%) | AINUSDT |
| November 2026 | 170.24 | -338.69 | 203, 4134.87 | 60, -2286.68 | 20.37 | -38.11 | 0.53 | 1454.37 (14.54%) | 754.80 (7.55%) | PORTALUSDT |
| December 1–18 2026 | 245.34 | -266.14 | 122, 2913.91 | 45, -1269.44 | 23.88 | -28.21 | 0.85 | 1024.56 (10.25%) | 468.87 (4.69%) | POWERUSDT |
| all tune days | 245.34 | -885.84 | 557, 13211.83 | 178, -6906.10 | 23.72 | -38.80 | 0.61 | 5347.41 (53.47%) | 3508.13 (35.08%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 617 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 146468 | 19.2 | 91.19 | 4 |
| November 2026 | 525 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 97837 | 18.9 | 70.41 | 4 |
| December 1–18 2026 | 328 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 81937 | 20.1 | 100.27 | 3 |
| all tune days | 1470 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 327009 | 19.3 | 85.79 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 28.13 / 32.34 / 38.00; November 2026 14.63 / 19.71 / 24.21; December 1–18 2026 10.17 / 17.78 / 23.04; 

### `edge:169` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 18.90 · v2 mean score 26.64 · lowest block November 2026 (per-block m %/30 d: October 2026 39.41, November 2026 22.85, December 1–18 2026 29.72) · phases 4 · net per 1 000 $ mean open 130393 (guard 189319) · coins traded 80 · netted 0.4 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 41.34% | 40.00% | 4133.75 | 829.54 | 8.30% | 78.2 | 12.09 | 3 | 289 | 43 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 5000 | 19.10% | 19.10% | 1910.21 | 1039.53 | 10.40% | 75.6 | 6.15 | 4 | 246 | 39 | ×8 (AKEUSDT) | 15 |
| December 1–18 2026 | 18 | 10000 | 5000 | 18.03% | 30.04% | 1802.50 | 469.89 | 4.70% | 77.6 | 9.91 | 3 | 152 | 38 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 78.46% | 29.80% | 7846.46 | 1039.53 | 10.40% | 77.1 | 9.40 | 4 | 687 | 82 | ×8 (QUSDT) | 15 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 253.05 | -616.45 | 226, 7649.73 | 63, -3515.98 | 33.85 | -55.81 | 0.61 | 2871.03 (28.71%) | 1343.76 (13.44%) | QUSDT |
| November 2026 | 327.40 | -523.63 | 186, 5888.83 | 60, -3978.63 | 31.66 | -66.31 | 0.48 | 1261.66 (12.62%) | 502.29 (5.02%) | EVAAUSDT |
| December 1–18 2026 | 263.91 | -438.54 | 118, 3946.45 | 34, -2143.95 | 33.44 | -63.06 | 0.53 | 1122.74 (11.23%) | 565.61 (5.66%) | POWERUSDT |
| all tune days | 327.40 | -616.45 | 530, 17485.02 | 157, -9638.56 | 32.99 | -61.39 | 0.54 | 6588.56 (65.89%) | 4851.54 (48.52%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 588 | 2.55 | 4.04 | 0.68 | 0.85 | none | 0.00 | 0.40 | 0.15 | 40.0 | 60700 | 68.1 | 140.60 | 4 |
| November 2026 | 503 | 3.78 | 9.00 | 0.40 | 0.27 | none | 0.00 | 0.50 | 0.15 | 40.0 | 28969 | 65.9 | 75.95 | 9 |
| December 1–18 2026 | 307 | 4.56 | 19.43 | 0.65 | 0.42 | none | 0.00 | 0.50 | 0.15 | 35.0 | 28421 | 63.4 | 117.43 | 3 |
| all tune days | 1398 | 3.43 | 8.78 | 0.57 | 0.48 | none | 0.00 | 0.50 | 0.15 | 40.0 | 118501 | 66.2 | 112.25 | 9 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 37.25 / 40.72 / 41.34; November 2026 19.10 / 22.85 / 26.05; December 1–18 2026 13.08 / 17.83 / 23.53; 

### `edge:170` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 23.74 · v2 mean score 29.51 · lowest block November 2026 (per-block m %/30 d: October 2026 37.90, November 2026 25.45, December 1–18 2026 31.76) · phases 4 · net per 1 000 $ mean open 129802 (guard 189319) · coins traded 79 · netted 0.7 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 39.77% | 38.48% | 3976.73 | 912.67 | 9.13% | 78.5 | 13.42 | 3 | 284 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 26.25% | 26.25% | 2624.79 | 760.12 | 7.60% | 76.2 | 7.61 | 4 | 244 | 38 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.18% | 28.63% | 1718.08 | 482.52 | 4.83% | 75.7 | 8.70 | 4 | 148 | 39 | ×7 (AVAAIUSDT) | 10 |
| all tune days | 79 | 10000 | 5000 | 83.20% | 31.59% | 8319.61 | 912.67 | 9.13% | 77.1 | 9.97 | 4 | 676 | 79 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 204.96 | -583.40 | 223, 7112.93 | 61, -3136.19 | 31.90 | -51.41 | 0.62 | 3091.38 (30.91%) | 1404.47 (14.04%) | AINUSDT |
| November 2026 | 208.49 | -521.77 | 186, 5591.08 | 58, -2966.29 | 30.06 | -51.14 | 0.59 | 1909.73 (19.10%) | 894.93 (8.95%) | PORTALUSDT |
| December 1–18 2026 | 330.84 | -447.69 | 112, 3767.13 | 36, -2049.05 | 33.64 | -56.92 | 0.59 | 1018.65 (10.19%) | 241.07 (2.41%) | POWERUSDT |
| all tune days | 330.84 | -583.40 | 521, 16471.14 | 155, -8151.53 | 31.61 | -52.59 | 0.60 | 7137.46 (71.37%) | 5340.43 (53.40%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 541 | 4.07 | 10.75 | 0.74 | 0.45 | none | 0.00 | 0.40 | 0.15 | 40.0 | 65671 | 60.6 | 147.01 | 3 |
| November 2026 | 474 | 4.22 | 7.23 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.20 | 40.0 | 40370 | 65.0 | 110.75 | 6 |
| December 1–18 2026 | 288 | 4.17 | 37.51 | 0.69 | 0.42 | none | 0.00 | 0.50 | 0.15 | 35.0 | 27401 | 62.7 | 119.31 | 8 |
| all tune days | 1303 | 4.14 | 15.16 | 0.46 | 0.13 | none | 0.00 | 0.50 | 0.20 | 40.0 | 132606 | 62.7 | 127.70 | 6 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 37.90 / 39.16 / 45.75; November 2026 24.10 / 25.45 / 27.52; December 1–18 2026 17.18 / 19.06 / 26.84; 

### `edge:171` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 21.31 · v2 mean score 30.86 · lowest block November 2026 (per-block m %/30 d: October 2026 39.25, November 2026 23.99, December 1–18 2026 35.04) · phases 4 · net per 1 000 $ mean open 125594 (guard 189319) · coins traded 79 · netted 0.8 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 41.98% | 40.63% | 4198.47 | 1014.46 | 10.14% | 78.7 | 13.27 | 3 | 286 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 23.35% | 23.35% | 2335.25 | 903.91 | 9.04% | 75.3 | 6.50 | 3 | 243 | 38 | ×8 (AKEUSDT) | 14 |
| December 1–18 2026 | 18 | 10000 | 5000 | 20.22% | 33.71% | 2022.32 | 600.98 | 6.01% | 77.3 | 9.40 | 3 | 150 | 39 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 85.56% | 32.49% | 8556.04 | 1014.46 | 10.14% | 77.2 | 9.64 | 3 | 679 | 79 | ×8 (QUSDT) | 14 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 203.32 | -528.87 | 225, 7502.25 | 61, -3303.79 | 33.34 | -54.16 | 0.62 | 3257.63 (32.58%) | 1461.00 (14.61%) | AGTUSDT |
| November 2026 | 209.38 | -516.16 | 183, 5718.71 | 60, -3383.45 | 31.25 | -56.39 | 0.55 | 1603.66 (16.04%) | 694.34 (6.94%) | PORTALUSDT |
| December 1–18 2026 | 332.93 | -493.75 | 116, 4184.28 | 34, -2161.96 | 36.07 | -63.59 | 0.57 | 1351.52 (13.52%) | 509.12 (5.09%) | POWERUSDT |
| all tune days | 332.93 | -528.87 | 524, 17405.24 | 155, -8849.20 | 33.22 | -57.09 | 0.58 | 7461.16 (74.61%) | 5542.50 (55.42%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 539 | 4.27 | 12.86 | 0.74 | 0.42 | none | 0.00 | 0.40 | 0.15 | 40.0 | 65761 | 63.8 | 155.79 | 4 |
| November 2026 | 477 | 4.61 | 9.09 | 0.42 | 5.71 | none | 0.00 | 0.40 | 0.20 | 40.0 | 33415 | 69.9 | 97.91 | 10 |
| December 1–18 2026 | 304 | 4.28 | 40.58 | 0.66 | 0.36 | none | 0.00 | 0.50 | 0.15 | 35.0 | 29564 | 68.4 | 133.05 | 3 |
| all tune days | 1320 | 4.39 | 18.38 | 0.61 | 1.44 | none | 0.00 | 0.50 | 0.20 | 40.0 | 127364 | 67.2 | 129.64 | 10 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 37.00 / 40.56 / 47.99; November 2026 22.08 / 23.99 / 27.43; December 1–18 2026 20.22 / 21.03 / 27.75; 

### `edge:172` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 17.37 · v2 mean score 22.58 · lowest block November 2026 (per-block m %/30 d: October 2026 30.25, November 2026 22.69, December 1–18 2026 25.41) · phases 4 · net per 1 000 $ mean open 183678 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.94% | 31.88% | 3293.93 | 1138.85 | 11.39% | 80.6 | 8.45 | 3 | 294 | 43 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 20.09% | 20.09% | 2009.36 | 800.11 | 8.00% | 75.3 | 8.72 | 3 | 243 | 39 | ×8 (AKEUSDT) | 12 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.29% | 25.48% | 1529.00 | 541.40 | 5.41% | 75.6 | 8.10 | 3 | 156 | 38 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 68.32% | 25.95% | 6832.29 | 1138.85 | 11.39% | 77.6 | 8.34 | 3 | 693 | 82 | ×8 (QUSDT) | 12 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 261.33 | -936.79 | 237, 7150.14 | 57, -3856.22 | 30.17 | -67.65 | 0.45 | 1796.90 (17.97%) | 239.47 (2.39%) | QUSDT |
| November 2026 | 282.31 | -445.17 | 183, 5390.91 | 60, -3381.54 | 29.46 | -56.36 | 0.52 | 1326.98 (13.27%) | 379.68 (3.80%) | AGTUSDT |
| December 1–18 2026 | 244.72 | -442.60 | 118, 3447.68 | 38, -1918.68 | 29.22 | -50.49 | 0.58 | 945.36 (9.45%) | 476.76 (4.77%) | POWERUSDT |
| all tune days | 282.31 | -936.79 | 538, 15988.74 | 155, -9156.44 | 29.72 | -59.07 | 0.50 | 5321.70 (53.22%) | 3634.39 (36.34%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 591 | 0.17 | 1.38 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.15 | 40.0 | 81257 | 40.5 | 111.47 | 4 |
| November 2026 | 495 | 0.61 | 3.57 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.15 | 40.0 | 50190 | 40.0 | 81.19 | 6 |
| December 1–18 2026 | 309 | 2.27 | 19.59 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 35.0 | 37727 | 40.5 | 98.96 | 4 |
| all tune days | 1395 | 0.79 | 6.10 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 40.0 | 169349 | 40.3 | 97.95 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 29.37 / 31.26 / 35.32; November 2026 20.09 / 22.69 / 25.36; December 1–18 2026 9.32 / 15.25 / 22.12; 

### `edge:173` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.90 · v2 mean score 25.80 · lowest block November 2026 (per-block m %/30 d: October 2026 32.27, November 2026 25.59, December 1–18 2026 25.92) · phases 4 · net per 1 000 $ mean open 188344 (guard 189319) · coins traded 79 · netted 0.2 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.01% | 30.97% | 3200.74 | 853.74 | 8.54% | 76.0 | 8.71 | 3 | 287 | 43 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 27.56% | 27.56% | 2756.44 | 596.81 | 5.97% | 81.9 | 12.36 | 3 | 232 | 36 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.91% | 24.84% | 1490.54 | 536.01 | 5.36% | 74.5 | 8.02 | 3 | 161 | 40 | ×7 (AVAAIUSDT) | 9 |
| all tune days | 79 | 10000 | 5000 | 74.48% | 28.28% | 7447.72 | 853.74 | 8.54% | 77.6 | 9.52 | 3 | 680 | 83 | ×9 (EVAAUSDT) | 9 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.95 | -807.98 | 218, 6965.35 | 69, -3764.61 | 31.95 | -54.56 | 0.59 | 1852.58 (18.53%) | -25.20 (-0.25%) | AINUSDT |
| November 2026 | 160.51 | -443.30 | 190, 5016.52 | 42, -2260.07 | 26.40 | -53.81 | 0.49 | 2216.01 (22.16%) | 1192.02 (11.92%) | EVAAUSDT |
| December 1–18 2026 | 275.12 | -265.16 | 120, 3332.92 | 41, -1842.38 | 27.77 | -44.94 | 0.62 | 919.89 (9.20%) | 133.76 (1.34%) | POWERUSDT |
| all tune days | 275.12 | -807.98 | 528, 15314.79 | 152, -7867.06 | 29.01 | -51.76 | 0.56 | 6107.75 (61.08%) | 3974.78 (39.75%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 584 | 0.68 | 8.87 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.15 | 40.0 | 79170 | 40.4 | 109.61 | 3 |
| November 2026 | 474 | 0.42 | 2.31 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 76141 | 36.2 | 116.31 | 5 |
| December 1–18 2026 | 319 | 1.57 | 12.50 | 1.25 | 1.50 | none | 0.00 | 0.50 | 0.15 | 35.0 | 34150 | 43.6 | 93.45 | 3 |
| all tune days | 1377 | 0.80 | 7.17 | 0.29 | 0.30 | none | 0.00 | 0.50 | 0.15 | 45.0 | 188278 | 39.6 | 108.17 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 27.88 / 33.35 / 40.11; November 2026 23.79 / 25.59 / 27.56; December 1–18 2026 10.89 / 15.55 / 23.83; 

### `edge:174` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 20.17 · v2 mean score 26.95 · lowest block November 2026 (per-block m %/30 d: October 2026 34.91, November 2026 23.44, December 1–18 2026 29.40) · phases 4 · net per 1 000 $ mean open 185100 (guard 189319) · coins traded 79 · netted 0.3 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 33.54% | 32.46% | 3353.86 | 802.30 | 8.02% | 76.2 | 9.43 | 3 | 281 | 43 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 26.79% | 26.79% | 2679.36 | 564.55 | 5.65% | 80.0 | 12.28 | 3 | 240 | 38 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.54% | 29.23% | 1754.07 | 373.05 | 3.73% | 76.1 | 9.75 | 3 | 159 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 77.87% | 29.57% | 7787.29 | 802.30 | 8.02% | 77.5 | 10.26 | 3 | 680 | 83 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.31 | -759.89 | 214, 7064.19 | 67, -3710.33 | 33.01 | -55.38 | 0.60 | 2004.84 (20.05%) | 123.64 (1.24%) | AINUSDT |
| November 2026 | 161.84 | -323.05 | 192, 5042.47 | 48, -2363.10 | 26.26 | -49.23 | 0.53 | 2179.89 (21.80%) | 1307.12 (13.07%) | EVAAUSDT |
| December 1–18 2026 | 275.94 | -264.67 | 121, 3492.95 | 38, -1738.88 | 28.87 | -45.76 | 0.63 | 1132.62 (11.33%) | 322.16 (3.22%) | POWERUSDT |
| all tune days | 275.94 | -759.89 | 527, 15599.61 | 153, -7812.31 | 29.60 | -51.06 | 0.58 | 6419.52 (64.20%) | 4281.27 (42.81%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 578 | 1.21 | 11.13 | 0.35 | 0.24 | none | 0.00 | 0.40 | 0.15 | 40.0 | 80802 | 41.5 | 116.05 | 3 |
| November 2026 | 491 | 0.41 | 2.37 | 0.81 | 6.91 | none | 0.00 | 0.40 | 0.10 | 40.0 | 68799 | 38.9 | 109.14 | 4 |
| December 1–18 2026 | 318 | 1.89 | 10.71 | 1.26 | 1.28 | none | 0.00 | 0.50 | 0.15 | 35.0 | 38719 | 45.3 | 110.32 | 1 |
| all tune days | 1387 | 1.08 | 8.02 | 0.72 | 2.77 | none | 0.00 | 0.50 | 0.15 | 40.0 | 188103 | 41.4 | 112.29 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 28.98 / 36.07 / 41.06; November 2026 20.26 / 23.44 / 26.79; December 1–18 2026 12.71 / 17.64 / 25.87; 

### `edge:175` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 12.98 · v2 mean score 20.38 · lowest block November 2026 (per-block m %/30 d: October 2026 30.36, November 2026 16.40, December 1–18 2026 28.08) · phases 4 · net per 1 000 $ mean open 293514 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 29.51% | 28.55% | 2950.56 | 822.04 | 8.22% | 77.9 | 10.29 | 4 | 276 | 42 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 17.22% | 17.22% | 1721.88 | 496.34 | 4.96% | 78.8 | 10.10 | 3 | 236 | 36 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.50% | 24.17% | 1450.36 | 254.12 | 2.54% | 70.0 | 11.27 | 3 | 160 | 40 | ×7 (AVAAIUSDT) | 2 |
| all tune days | 79 | 10000 | 5000 | 61.23% | 23.25% | 6122.80 | 822.04 | 8.22% | 76.3 | 10.28 | 4 | 672 | 82 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.09 | -822.04 | 215, 5773.96 | 61, -2823.40 | 26.86 | -46.29 | 0.58 | 2146.13 (21.46%) | 843.59 (8.44%) | AINUSDT |
| November 2026 | 176.22 | -327.48 | 186, 3895.77 | 50, -2173.89 | 20.94 | -43.48 | 0.48 | 1338.12 (13.38%) | 640.98 (6.41%) | BULLAUSDT |
| December 1–18 2026 | 258.73 | -157.51 | 112, 2707.19 | 48, -1256.83 | 24.17 | -26.18 | 0.92 | 955.38 (9.55%) | 383.24 (3.83%) | POWERUSDT |
| all tune days | 258.73 | -822.04 | 513, 12376.92 | 159, -6254.12 | 24.13 | -39.33 | 0.61 | 5204.94 (52.05%) | 3526.14 (35.26%) | BULLAUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 562 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 134871 | 21.9 | 105.00 | 4 |
| November 2026 | 471 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 82366 | 20.9 | 73.12 | 5 |
| December 1–18 2026 | 311 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 63350 | 22.9 | 93.27 | 1 |
| all tune days | 1344 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 281640 | 21.7 | 91.11 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 29.51 / 31.38 / 35.64; November 2026 14.48 / 16.40 / 21.31; December 1–18 2026 11.29 / 16.85 / 24.22; 

### `edge:176` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 15.54 · v2 mean score 23.32 · lowest block November 2026 (per-block m %/30 d: October 2026 30.73, November 2026 19.27, December 1–18 2026 28.41) · phases 4 · net per 1 000 $ mean open 309321 (guard 189319) · coins traded 79 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 31.39% | 30.38% | 3138.85 | 792.28 | 7.92% | 77.7 | 9.73 | 4 | 291 | 43 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 20.30% | 20.30% | 2029.75 | 402.99 | 4.03% | 79.1 | 11.13 | 3 | 235 | 36 | ×9 (EVAAUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.70% | 24.50% | 1470.04 | 372.48 | 3.72% | 70.4 | 9.07 | 3 | 162 | 40 | ×7 (AVAAIUSDT) | 8 |
| all tune days | 79 | 10000 | 5000 | 66.39% | 25.21% | 6638.63 | 792.28 | 7.92% | 76.5 | 9.79 | 4 | 688 | 83 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 163.80 | -728.98 | 226, 6084.72 | 65, -2945.87 | 26.92 | -45.32 | 0.59 | 2053.83 (20.54%) | 622.70 (6.23%) | AINUSDT |
| November 2026 | 176.22 | -312.53 | 186, 4071.20 | 49, -2041.45 | 21.89 | -41.66 | 0.53 | 1624.69 (16.25%) | 846.16 (8.46%) | BULLAUSDT |
| December 1–18 2026 | 259.55 | -255.35 | 114, 2885.98 | 48, -1415.94 | 25.32 | -29.50 | 0.86 | 960.50 (9.61%) | 326.88 (3.27%) | POWERUSDT |
| all tune days | 259.55 | -728.98 | 526, 13041.90 | 162, -6403.26 | 24.79 | -39.53 | 0.63 | 5584.17 (55.84%) | 3684.28 (36.84%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 589 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 133636 | 23.5 | 106.58 | 4 |
| November 2026 | 478 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 93859 | 21.6 | 84.93 | 2 |
| December 1–18 2026 | 320 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 60512 | 24.3 | 91.88 | 2 |
| all tune days | 1387 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 289085 | 23.0 | 95.73 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 30.89 / 31.76 / 42.54; November 2026 17.00 / 19.27 / 24.45; December 1–18 2026 11.03 / 17.05 / 21.40; 

### `edge:177` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 17.41 · v2 mean score 25.52 · lowest block November 2026 (per-block m %/30 d: October 2026 33.63, November 2026 21.18, December 1–18 2026 29.12) · phases 4 · net per 1 000 $ mean open 319695 (guard 189319) · coins traded 79 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.99% | 31.93% | 3299.06 | 744.98 | 7.45% | 78.3 | 10.48 | 4 | 286 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4000 | 23.13% | 23.13% | 2312.56 | 437.64 | 4.38% | 80.5 | 11.61 | 3 | 246 | 38 | ×8 (AKEUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.29% | 27.15% | 1629.21 | 291.07 | 2.91% | 74.4 | 10.36 | 2 | 160 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 72.41% | 27.50% | 7240.83 | 744.98 | 7.45% | 78.2 | 10.72 | 4 | 692 | 83 | ×8 (QUSDT) | 5 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 164.88 | -689.42 | 224, 6110.74 | 62, -2811.68 | 27.28 | -45.35 | 0.60 | 2203.21 (22.03%) | 736.65 (7.37%) | AINUSDT |
| November 2026 | 176.22 | -297.59 | 198, 4315.46 | 48, -2002.90 | 21.80 | -41.73 | 0.52 | 1874.62 (18.75%) | 1063.50 (10.64%) | EVAAUSDT |
| December 1–18 2026 | 260.37 | -254.86 | 119, 3014.17 | 41, -1384.97 | 25.33 | -33.78 | 0.75 | 1076.75 (10.77%) | 462.71 (4.63%) | POWERUSDT |
| all tune days | 260.37 | -689.42 | 541, 13440.37 | 151, -6199.54 | 24.84 | -41.06 | 0.61 | 6172.45 (61.72%) | 4210.96 (42.11%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 583 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 139475 | 23.7 | 113.18 | 3 |
| November 2026 | 497 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 102944 | 22.5 | 93.06 | 2 |
| December 1–18 2026 | 319 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 65136 | 25.0 | 102.14 | 4 |
| all tune days | 1399 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 307971 | 23.5 | 103.51 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.89 / 34.75 / 43.74; November 2026 17.26 / 21.18 / 24.80; December 1–18 2026 11.74 / 17.47 / 22.34; 

### `edge:178` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 17.04 · v2 mean score 23.98 · lowest block November 2026 (per-block m %/30 d: October 2026 34.42, November 2026 21.80, December 1–18 2026 27.98) · phases 4 · net per 1 000 $ mean open 297944 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 35.53% | 34.39% | 3553.49 | 598.93 | 5.99% | 77.5 | 13.33 | 3 | 276 | 42 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 21.76% | 21.76% | 2176.08 | 432.25 | 4.32% | 79.1 | 12.45 | 3 | 235 | 36 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.55% | 25.92% | 1555.16 | 281.73 | 2.82% | 74.4 | 11.77 | 3 | 160 | 40 | ×7 (AVAAIUSDT) | 2 |
| all tune days | 79 | 10000 | 5000 | 72.85% | 27.66% | 7284.73 | 598.93 | 5.99% | 77.3 | 12.57 | 3 | 671 | 82 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 170.30 | -598.93 | 214, 6063.86 | 62, -2510.37 | 28.34 | -40.49 | 0.70 | 2454.75 (24.55%) | 1101.80 (11.02%) | QUSDT |
| November 2026 | 177.33 | -284.51 | 186, 4161.93 | 49, -1985.84 | 22.38 | -40.53 | 0.55 | 1754.54 (17.55%) | 946.24 (9.46%) | EVAAUSDT |
| December 1–18 2026 | 251.63 | -161.58 | 119, 2805.89 | 41, -1250.73 | 23.58 | -30.51 | 0.77 | 1049.53 (10.50%) | 484.02 (4.84%) | POWERUSDT |
| all tune days | 251.63 | -598.93 | 519, 13031.68 | 152, -5746.94 | 25.11 | -37.81 | 0.66 | 6135.73 (61.36%) | 4372.72 (43.73%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 562 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 145383 | 24.4 | 126.46 | 3 |
| November 2026 | 469 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 92266 | 23.6 | 92.80 | 5 |
| December 1–18 2026 | 311 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 60847 | 25.6 | 100.01 | 1 |
| all tune days | 1342 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 298911 | 24.4 | 108.57 | 5 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.38 / 35.56 / 38.19; November 2026 18.99 / 21.80 / 26.31; December 1–18 2026 10.07 / 16.79 / 20.63; 

### `edge:179` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 14.03 · v2 mean score 22.67 · lowest block November 2026 (per-block m %/30 d: October 2026 29.60, November 2026 17.77, December 1–18 2026 29.88) · phases 4 · net per 1 000 $ mean open 325592 (guard 189319) · coins traded 79 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 30.59% | 29.60% | 3059.15 | 831.85 | 8.32% | 76.6 | 9.26 | 3 | 291 | 43 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 18.52% | 18.52% | 1852.21 | 441.00 | 4.41% | 79.7 | 10.59 | 3 | 236 | 36 | ×9 (EVAAUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.34% | 25.57% | 1534.40 | 328.98 | 3.29% | 72.8 | 10.54 | 3 | 162 | 40 | ×7 (AVAAIUSDT) | 7 |
| all tune days | 79 | 10000 | 5000 | 64.46% | 24.48% | 6445.76 | 831.85 | 8.32% | 76.8 | 9.66 | 3 | 689 | 83 | ×9 (EVAAUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.17 | -735.87 | 223, 5951.92 | 68, -2892.77 | 26.69 | -42.54 | 0.63 | 2030.57 (20.31%) | 630.68 (6.31%) | AINUSDT |
| November 2026 | 175.55 | -325.61 | 188, 4021.28 | 48, -2169.06 | 21.39 | -45.19 | 0.47 | 1473.78 (14.74%) | 727.72 (7.28%) | EVAAUSDT |
| December 1–18 2026 | 247.80 | -265.90 | 118, 2869.55 | 44, -1335.16 | 24.32 | -30.34 | 0.80 | 923.55 (9.24%) | 333.20 (3.33%) | POWERUSDT |
| all tune days | 247.80 | -735.87 | 529, 12842.75 | 160, -6396.98 | 24.28 | -39.98 | 0.61 | 5421.70 (54.22%) | 3589.91 (35.90%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 589 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 142405 | 21.5 | 103.88 | 4 |
| November 2026 | 480 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 90960 | 20.4 | 77.18 | 2 |
| December 1–18 2026 | 320 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 68847 | 22.3 | 95.90 | 6 |
| all tune days | 1389 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 303466 | 21.2 | 92.81 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 29.57 / 30.59 / 41.21; November 2026 15.89 / 17.77 / 23.35; December 1–18 2026 10.80 / 17.93 / 22.77; 

### `edge:180` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:4320:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 12.20 · v2 mean score 21.48 · lowest block November 2026 (per-block m %/30 d: October 2026 30.61, November 2026 17.92, December 1–18 2026 28.10) · phases 4 · net per 1 000 $ mean open 355398 (guard 189319) · coins traded 79 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 28.76% | 27.83% | 2876.20 | 976.64 | 9.77% | 76.5 | 8.13 | 3 | 289 | 43 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 17.95% | 17.95% | 1794.60 | 508.47 | 5.08% | 78.1 | 9.10 | 5 | 247 | 38 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.84% | 26.41% | 1584.49 | 266.14 | 2.66% | 71.9 | 11.30 | 2 | 160 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 62.55% | 23.75% | 6255.30 | 976.64 | 9.77% | 76.0 | 8.85 | 5 | 696 | 83 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 131.84 | -885.84 | 221, 5900.06 | 68, -3023.85 | 26.70 | -44.47 | 0.60 | 1913.39 (19.13%) | 590.05 (5.90%) | AINUSDT |
| November 2026 | 170.24 | -338.69 | 193, 3925.28 | 54, -2130.68 | 20.34 | -39.46 | 0.52 | 1447.83 (14.48%) | 765.08 (7.65%) | AGTUSDT |
| December 1–18 2026 | 245.34 | -266.14 | 115, 2837.31 | 45, -1252.82 | 24.67 | -27.84 | 0.89 | 988.11 (9.88%) | 435.84 (4.36%) | POWERUSDT |
| all tune days | 245.34 | -885.84 | 529, 12662.65 | 167, -6407.35 | 23.94 | -38.37 | 0.62 | 5329.29 (53.29%) | 3632.10 (36.32%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 586 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 156467 | 18.4 | 98.16 | 4 |
| November 2026 | 499 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 98896 | 18.1 | 71.93 | 4 |
| December 1–18 2026 | 319 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 79735 | 19.9 | 99.34 | 3 |
| all tune days | 1404 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 335727 | 18.6 | 89.11 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 28.35 / 31.64 / 37.70; November 2026 11.56 / 17.92 / 23.00; December 1–18 2026 8.77 / 16.86 / 21.98; 

### `edge:181` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 26.91 · v2 mean score 32.89 · lowest block November 2026 (per-block m %/30 d: October 2026 39.47, November 2026 30.39, December 1–18 2026 37.86) · phases 4 · net per 1 000 $ mean open 125080 (guard 189319) · coins traded 84 · netted 1.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 42.49% | 41.12% | 4249.13 | 969.25 | 9.69% | 79.1 | 11.11 | 3 | 354 | 46 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 5000 | 24.84% | 24.84% | 2484.14 | 1043.82 | 10.44% | 74.7 | 7.18 | 4 | 293 | 39 | ×8 (AKEUSDT) | 14 |
| December 1–18 2026 | 18 | 10000 | 5000 | 23.94% | 39.90% | 2394.04 | 493.98 | 4.94% | 78.1 | 12.29 | 2 | 187 | 39 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 91.27% | 34.66% | 9127.31 | 1043.82 | 10.44% | 77.3 | 9.93 | 4 | 834 | 85 | ×8 (QUSDT) | 14 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 253.05 | -616.45 | 280, 8724.94 | 74, -4475.81 | 31.16 | -60.48 | 0.52 | 3053.68 (30.54%) | 1408.70 (14.09%) | AINUSDT |
| November 2026 | 327.40 | -523.63 | 219, 7003.72 | 74, -4519.58 | 31.98 | -61.08 | 0.52 | 1750.96 (17.51%) | 743.48 (7.43%) | EVAAUSDT |
| December 1–18 2026 | 263.91 | -479.05 | 146, 4654.43 | 41, -2260.39 | 31.88 | -55.13 | 0.58 | 1537.25 (15.37%) | 920.64 (9.21%) | POWERUSDT |
| all tune days | 327.40 | -616.45 | 645, 20383.09 | 189, -11255.78 | 31.60 | -59.55 | 0.53 | 7818.16 (78.18%) | 5754.96 (57.55%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 730 | 2.33 | 4.38 | 1.37 | 0.53 | none | 0.00 | 0.40 | 0.20 | 40.0 | 51447 | 82.6 | 116.41 | 3 |
| November 2026 | 597 | 3.18 | 6.94 | 0.34 | 0.10 | none | 0.00 | 0.50 | 0.20 | 40.0 | 31831 | 78.0 | 83.22 | 8 |
| December 1–18 2026 | 374 | 4.28 | 13.74 | 1.07 | 1.45 | none | 0.00 | 0.50 | 0.15 | 35.0 | 33096 | 72.3 | 128.02 | 1 |
| all tune days | 1701 | 3.06 | 7.53 | 0.94 | 0.11 | none | 0.00 | 0.50 | 0.20 | 40.0 | 116231 | 78.5 | 107.32 | 8 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 37.83 / 40.79 / 48.84; November 2026 24.84 / 30.39 / 30.80; December 1–18 2026 17.79 / 22.72 / 30.00; 

### `edge:182` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 29.01 · v2 mean score 34.92 · lowest block November 2026 (per-block m %/30 d: October 2026 39.50, November 2026 30.97, December 1–18 2026 39.05) · phases 4 · net per 1 000 $ mean open 122090 (guard 189319) · coins traded 83 · netted 1.7 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 43.45% | 42.05% | 4344.93 | 1227.77 | 12.28% | 78.2 | 9.27 | 4 | 367 | 47 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 5000 | 29.19% | 29.19% | 2919.30 | 654.88 | 6.55% | 73.0 | 9.01 | 5 | 311 | 39 | ×8 (AKEUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 5000 | 23.12% | 38.53% | 2311.91 | 740.30 | 7.40% | 77.4 | 9.61 | 3 | 199 | 40 | ×7 (AVAAIUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 95.76% | 36.37% | 9576.15 | 1227.77 | 12.28% | 76.2 | 9.26 | 5 | 877 | 85 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 255.99 | -597.67 | 287, 8933.55 | 80, -4588.62 | 31.13 | -57.36 | 0.54 | 3064.91 (30.65%) | 954.70 (9.55%) | AINUSDT |
| November 2026 | 329.01 | -429.94 | 227, 7215.12 | 84, -4295.82 | 31.78 | -51.14 | 0.62 | 2384.94 (23.85%) | 1444.12 (14.44%) | AGTUSDT |
| December 1–18 2026 | 265.86 | -487.91 | 154, 4900.98 | 45, -2589.07 | 31.82 | -57.53 | 0.55 | 1405.20 (14.05%) | 685.28 (6.85%) | POWERUSDT |
| all tune days | 329.01 | -597.67 | 668, 21049.66 | 209, -11473.51 | 31.51 | -54.90 | 0.57 | 7898.82 (78.99%) | 5660.62 (56.61%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 755 | 2.91 | 6.08 | 2.12 | 6.88 | none | 0.00 | 0.40 | 0.20 | 40.0 | 49573 | 87.6 | 115.10 | 4 |
| November 2026 | 617 | 3.57 | 9.48 | 0.97 | 1.66 | none | 0.00 | 0.50 | 0.20 | 40.0 | 35454 | 82.3 | 94.63 | 2 |
| December 1–18 2026 | 391 | 4.60 | 14.40 | 1.02 | 1.48 | none | 0.00 | 0.50 | 0.20 | 35.0 | 28982 | 79.8 | 118.26 | 4 |
| all tune days | 1763 | 3.52 | 9.13 | 1.47 | 3.98 | none | 0.00 | 0.50 | 0.20 | 40.0 | 114224 | 83.8 | 108.63 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 36.44 / 40.82 / 48.60; November 2026 29.19 / 30.97 / 33.10; December 1–18 2026 22.69 / 23.43 / 33.12; 

### `edge:183` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 27.72 · v2 mean score 37.01 · lowest block November 2026 (per-block m %/30 d: October 2026 40.74, November 2026 30.91, December 1–18 2026 42.03) · phases 4 · net per 1 000 $ mean open 117144 (guard 189319) · coins traded 83 · netted 2.5 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 47.33% | 45.81% | 4733.42 | 1018.78 | 10.19% | 78.2 | 10.94 | 3 | 376 | 47 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 5000 | 28.58% | 28.58% | 2857.66 | 857.50 | 8.58% | 71.7 | 8.66 | 4 | 318 | 39 | ×8 (AKEUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 5000 | 24.50% | 40.84% | 2450.30 | 673.35 | 6.73% | 77.8 | 10.40 | 3 | 203 | 40 | ×7 (AVAAIUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 100.41% | 38.13% | 10041.38 | 1018.78 | 10.19% | 75.8 | 10.08 | 4 | 897 | 85 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 259.86 | -536.58 | 294, 9115.04 | 82, -4381.62 | 31.00 | -53.43 | 0.58 | 3451.41 (34.51%) | 1206.90 (12.07%) | AINUSDT |
| November 2026 | 329.66 | -426.22 | 228, 7416.72 | 90, -4559.06 | 32.53 | -50.66 | 0.64 | 2312.31 (23.12%) | 1408.32 (14.08%) | EVAAUSDT |
| December 1–18 2026 | 267.25 | -443.19 | 158, 4953.86 | 45, -2503.56 | 31.35 | -55.63 | 0.56 | 1589.02 (15.89%) | 796.33 (7.96%) | POWERUSDT |
| all tune days | 329.66 | -536.58 | 680, 21485.62 | 217, -11444.24 | 31.60 | -52.74 | 0.60 | 8437.41 (84.37%) | 6079.58 (60.80%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 763 | 3.54 | 10.86 | 3.67 | 6.25 | none | 0.00 | 0.40 | 0.20 | 40.0 | 52383 | 90.4 | 124.07 | 4 |
| November 2026 | 621 | 4.67 | 15.35 | 2.25 | 0.64 | none | 0.00 | 0.50 | 0.20 | 40.0 | 33515 | 85.3 | 92.03 | 4 |
| December 1–18 2026 | 390 | 4.62 | 13.59 | 1.03 | 1.32 | none | 0.00 | 0.50 | 0.20 | 35.0 | 29977 | 81.7 | 125.66 | 4 |
| all tune days | 1774 | 4.17 | 12.80 | 2.59 | 3.45 | none | 0.00 | 0.50 | 0.20 | 40.0 | 116136 | 86.5 | 113.21 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 35.98 / 42.09 / 51.20; November 2026 27.04 / 30.91 / 33.44; December 1–18 2026 24.50 / 25.22 / 32.90; 

### `edge:184` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 24.08 · v2 mean score 29.51 · lowest block November 2026 (per-block m %/30 d: October 2026 34.26, November 2026 30.44, December 1–18 2026 31.43) · phases 4 · net per 1 000 $ mean open 196056 (guard 189319) · coins traded 84 · netted 0.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 44.34% | 42.91% | 4433.87 | 1243.18 | 12.43% | 77.2 | 11.04 | 4 | 359 | 46 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 28.88% | 28.88% | 2887.82 | 557.93 | 5.58% | 78.9 | 11.16 | 4 | 298 | 39 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 13.57% | 22.62% | 1357.05 | 557.72 | 5.58% | 76.9 | 7.22 | 4 | 182 | 41 | ×10 (POWERUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 86.79% | 32.96% | 8678.74 | 1243.18 | 12.43% | 77.7 | 10.11 | 4 | 839 | 84 | ×10 (POWERUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 147.21 | -858.61 | 277, 8097.42 | 82, -3663.55 | 29.23 | -44.68 | 0.65 | 3229.64 (32.30%) | 1191.08 (11.91%) | AGTUSDT |
| November 2026 | 238.08 | -293.48 | 235, 6003.02 | 63, -3115.20 | 25.54 | -49.45 | 0.52 | 2030.06 (20.30%) | 1088.75 (10.89%) | PORTALUSDT |
| December 1–18 2026 | 304.41 | -443.16 | 140, 3535.88 | 42, -2178.83 | 25.26 | -51.88 | 0.49 | 819.00 (8.19%) | 188.31 (1.88%) | POWERUSDT |
| all tune days | 304.41 | -858.61 | 652, 17636.32 | 187, -8957.59 | 27.05 | -47.90 | 0.56 | 6861.15 (68.61%) | 4717.53 (47.18%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 712 | 0.28 | 3.79 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.15 | 40.0 | 100416 | 44.2 | 124.55 | 3 |
| November 2026 | 572 | 0.35 | 2.23 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 68221 | 42.3 | 100.97 | 3 |
| December 1–18 2026 | 360 | 1.67 | 21.19 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 50.0 | 28830 | 47.1 | 75.39 | 3 |
| all tune days | 1644 | 0.61 | 5.99 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 50.0 | 196678 | 44.1 | 105.58 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 30.41 / 35.40 / 44.34; November 2026 26.58 / 30.44 / 35.04; December 1–18 2026 13.57 / 18.86 / 29.36; 

### `edge:185` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 26.13 · v2 mean score 32.76 · lowest block November 2026 (per-block m %/30 d: October 2026 40.00, November 2026 32.66, December 1–18 2026 33.10) · phases 4 · net per 1 000 $ mean open 188843 (guard 189319) · coins traded 83 · netted 0.6 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 42.32% | 40.96% | 4232.42 | 1431.80 | 14.32% | 77.4 | 8.76 | 5 | 371 | 47 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 31.10% | 31.10% | 3110.33 | 648.26 | 6.48% | 75.8 | 11.90 | 4 | 306 | 39 | ×8 (AKEUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 5000 | 20.57% | 34.28% | 2057.04 | 516.04 | 5.16% | 78.4 | 9.36 | 2 | 199 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 94.00% | 35.70% | 9399.79 | 1431.80 | 14.32% | 77.1 | 9.57 | 5 | 876 | 85 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 261.51 | -905.30 | 287, 8509.39 | 84, -4276.97 | 29.65 | -50.92 | 0.58 | 2780.29 (27.80%) | 898.16 (8.98%) | QUSDT |
| November 2026 | 284.89 | -377.89 | 232, 6871.10 | 74, -3760.77 | 29.62 | -50.82 | 0.58 | 2122.97 (21.23%) | 1072.93 (10.73%) | AGTUSDT |
| December 1–18 2026 | 245.55 | -490.42 | 156, 4302.96 | 43, -2245.92 | 27.58 | -52.23 | 0.53 | 1311.49 (13.11%) | 598.67 (5.99%) | POWERUSDT |
| all tune days | 284.89 | -905.30 | 675, 19683.45 | 201, -10283.66 | 29.16 | -51.16 | 0.57 | 7864.32 (78.64%) | 5189.84 (51.90%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 761 | 0.00 | 0.00 | 1.05 | 0.73 | none | 0.00 | 0.40 | 0.15 | 40.0 | 81693 | 51.8 | 111.23 | 3 |
| November 2026 | 617 | 0.49 | 2.31 | 0.32 | 2.86 | none | 0.00 | 0.40 | 0.15 | 40.0 | 62725 | 49.6 | 100.82 | 4 |
| December 1–18 2026 | 394 | 2.28 | 15.79 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 35.0 | 41403 | 49.7 | 104.42 | 3 |
| all tune days | 1772 | 0.68 | 4.22 | 0.56 | 1.27 | none | 0.00 | 0.50 | 0.15 | 40.0 | 186206 | 50.5 | 106.09 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 29.30 / 41.34 / 42.46; November 2026 30.66 / 32.66 / 37.04; December 1–18 2026 14.83 / 19.86 / 31.02; 

### `edge:186` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 25.56 · v2 mean score 34.00 · lowest block November 2026 (per-block m %/30 d: October 2026 42.56, November 2026 29.49, December 1–18 2026 35.55) · phases 4 · net per 1 000 $ mean open 184438 (guard 189319) · coins traded 83 · netted 1.4 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `500` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.93% | 31.87% | 3293.39 | 1104.32 | 11.04% | 75.5 | 7.90 | 4 | 392 | 46 | ×8 (1000000BOBUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 29.94% | 29.94% | 2993.73 | 520.92 | 5.21% | 76.7 | 11.30 | 4 | 296 | 41 | ×7 (EVAAUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 31.99% | 53.32% | 3199.12 | 287.00 | 2.87% | 76.1 | 14.16 | 3 | 226 | 41 | ×7 (AVAAIUSDT) | 2 |
| all tune days | 79 | 10000 | 5000 | 94.86% | 36.02% | 9486.24 | 1104.32 | 11.04% | 76.0 | 10.31 | 4 | 914 | 88 | ×8 (1000000BOBUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 276.61 | -753.58 | 296, 8538.30 | 96, -5244.91 | 28.85 | -54.63 | 0.53 | 2011.58 (20.12%) | 494.63 (4.95%) | QUSDT |
| November 2026 | 255.81 | -318.03 | 227, 6492.40 | 69, -3498.66 | 28.60 | -50.71 | 0.56 | 2451.05 (24.51%) | 1509.73 (15.10%) | PORTALUSDT |
| December 1–18 2026 | 276.49 | -263.95 | 172, 4954.93 | 54, -1755.81 | 28.81 | -32.52 | 0.89 | 2214.39 (22.14%) | 1316.38 (13.16%) | LYNUSDT |
| all tune days | 276.61 | -753.58 | 695, 19985.63 | 219, -10499.39 | 28.76 | -47.94 | 0.60 | 8179.25 (81.79%) | 6211.49 (62.11%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 803 | 0.37 | 9.47 | 1.99 | 0.72 | none | 0.00 | 0.40 | 0.15 | 40.0 | 57957 | 56.8 | 82.03 | 2 |
| November 2026 | 614 | 0.49 | 2.88 | 1.95 | 4.93 | none | 0.00 | 0.45 | 0.15 | 35.0 | 63549 | 47.1 | 97.52 | 4 |
| December 1–18 2026 | 419 | 1.91 | 6.09 | 0.48 | 0.50 | none | 0.00 | 0.50 | 0.15 | 35.0 | 61440 | 52.1 | 152.70 | 1 |
| all tune days | 1836 | 0.76 | 6.25 | 1.63 | 1.14 | none | 0.00 | 0.50 | 0.15 | 40.0 | 182247 | 52.1 | 103.34 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.93 / 43.98 / 46.12; November 2026 26.75 / 29.49 / 35.79; December 1–18 2026 16.01 / 21.33 / 31.99; 

### `edge:187` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.35 · v2 mean score 25.51 · lowest block November 2026 (per-block m %/30 d: October 2026 36.98, November 2026 23.03, December 1–18 2026 31.97) · phases 4 · net per 1 000 $ mean open 303133 (guard 189319) · coins traded 84 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 37.93% | 36.71% | 3793.10 | 887.49 | 8.87% | 78.6 | 11.72 | 4 | 350 | 45 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 24.01% | 24.01% | 2400.66 | 310.64 | 3.11% | 77.0 | 15.88 | 3 | 296 | 38 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.47% | 27.45% | 1647.04 | 338.73 | 3.39% | 70.0 | 9.56 | 3 | 203 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 78.41% | 29.78% | 7840.80 | 887.49 | 8.87% | 76.0 | 11.67 | 4 | 849 | 86 | ×9 (EVAAUSDT) | 4 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.09 | -822.04 | 275, 7158.20 | 75, -3365.09 | 26.03 | -44.87 | 0.58 | 2840.58 (28.41%) | 1627.74 (16.28%) | AINUSDT |
| November 2026 | 172.44 | -280.71 | 228, 4936.82 | 68, -2536.16 | 21.65 | -37.30 | 0.58 | 1934.00 (19.34%) | 1098.07 (10.98%) | PORTALUSDT |
| December 1–18 2026 | 258.73 | -245.51 | 142, 3370.63 | 61, -1723.59 | 23.74 | -28.26 | 0.84 | 1061.13 (10.61%) | 300.90 (3.01%) | POWERUSDT |
| all tune days | 258.73 | -822.04 | 645, 15465.64 | 204, -7624.85 | 23.98 | -37.38 | 0.64 | 6659.74 (66.60%) | 4707.15 (47.07%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 722 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 142668 | 26.6 | 105.07 | 3 |
| November 2026 | 599 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 92979 | 25.8 | 80.16 | 1 |
| December 1–18 2026 | 381 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 60351 | 27.3 | 86.46 | 2 |
| all tune days | 1702 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 296373 | 26.5 | 92.14 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 37.93 / 38.21 / 40.48; November 2026 20.99 / 23.03 / 28.35; December 1–18 2026 13.63 / 19.18 / 28.99; 

### `edge:188` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 21.71 · v2 mean score 28.89 · lowest block November 2026 (per-block m %/30 d: October 2026 36.96, November 2026 26.56, December 1–18 2026 31.64) · phases 4 · net per 1 000 $ mean open 306908 (guard 189319) · coins traded 83 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 37.74% | 36.52% | 3773.78 | 841.29 | 8.41% | 78.0 | 10.34 | 4 | 368 | 46 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 27.60% | 27.60% | 2759.81 | 295.87 | 2.96% | 77.8 | 17.76 | 3 | 297 | 38 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.49% | 27.49% | 1649.14 | 513.09 | 5.13% | 71.3 | 7.83 | 3 | 209 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 81.83% | 31.07% | 8182.74 | 841.29 | 8.41% | 76.3 | 10.70 | 4 | 874 | 87 | ×9 (EVAAUSDT) | 5 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 163.80 | -728.98 | 287, 7478.28 | 81, -3704.50 | 26.06 | -45.73 | 0.57 | 2499.81 (25.00%) | 1182.61 (11.83%) | AINUSDT |
| November 2026 | 172.85 | -267.13 | 231, 5191.71 | 66, -2431.90 | 22.47 | -36.85 | 0.61 | 2217.32 (22.17%) | 1237.17 (12.37%) | AGTUSDT |
| December 1–18 2026 | 259.55 | -244.36 | 149, 3606.37 | 60, -1957.23 | 24.20 | -32.62 | 0.74 | 1021.42 (10.21%) | 223.25 (2.23%) | LYNUSDT |
| all tune days | 259.55 | -728.98 | 667, 16276.36 | 207, -8093.63 | 24.40 | -39.10 | 0.62 | 6879.00 (68.79%) | 4581.79 (45.82%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 754 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 132234 | 28.5 | 100.10 | 3 |
| November 2026 | 607 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 104429 | 26.4 | 90.93 | 1 |
| December 1–18 2026 | 395 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 56769 | 29.1 | 83.50 | 2 |
| all tune days | 1756 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 293777 | 27.9 | 93.20 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.94 / 38.19 / 46.65; November 2026 23.29 / 26.56 / 31.97; December 1–18 2026 13.38 / 18.98 / 26.33; 

### `edge:189` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 23.80 · v2 mean score 30.98 · lowest block November 2026 (per-block m %/30 d: October 2026 39.50, November 2026 30.50, December 1–18 2026 31.86) · phases 4 · net per 1 000 $ mean open 318171 (guard 189319) · coins traded 83 · netted 0.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 38.90% | 37.65% | 3890.15 | 772.24 | 7.72% | 77.9 | 11.19 | 5 | 366 | 46 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 32.29% | 32.29% | 3229.02 | 298.06 | 2.98% | 79.2 | 18.39 | 4 | 308 | 39 | ×8 (AKEUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.22% | 28.69% | 1721.66 | 441.26 | 4.41% | 73.5 | 8.58 | 3 | 204 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 88.41% | 33.57% | 8840.83 | 772.24 | 7.72% | 77.3 | 11.89 | 5 | 878 | 86 | ×8 (QUSDT) | 5 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 164.88 | -689.42 | 285, 7520.57 | 81, -3630.41 | 26.39 | -44.82 | 0.59 | 2590.45 (25.90%) | 1191.28 (11.91%) | AINUSDT |
| November 2026 | 163.60 | -284.31 | 244, 5548.29 | 64, -2319.27 | 22.74 | -36.24 | 0.63 | 2695.98 (26.96%) | 1677.51 (16.78%) | AGTUSDT |
| December 1–18 2026 | 260.37 | -240.62 | 150, 3665.21 | 54, -1943.55 | 24.43 | -35.99 | 0.68 | 1077.12 (10.77%) | 312.67 (3.13%) | POWERUSDT |
| all tune days | 260.37 | -689.42 | 679, 16734.07 | 199, -7893.24 | 24.65 | -39.66 | 0.62 | 7514.03 (75.14%) | 5167.16 (51.67%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 755 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 133632 | 29.1 | 103.05 | 3 |
| November 2026 | 630 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 119482 | 27.0 | 102.51 | 1 |
| December 1–18 2026 | 387 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 57835 | 29.8 | 88.97 | 2 |
| all tune days | 1772 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 310547 | 28.5 | 99.78 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 36.54 / 40.82 / 49.04; November 2026 25.03 / 30.50 / 32.45; December 1–18 2026 13.59 / 19.12 / 27.09; 

### `edge:190` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 22.45 · v2 mean score 30.26 · lowest block November 2026 (per-block m %/30 d: October 2026 41.17, November 2026 31.27, December 1–18 2026 32.52) · phases 4 · net per 1 000 $ mean open 311973 (guard 189319) · coins traded 84 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 43.06% | 41.67% | 4305.72 | 635.42 | 6.35% | 77.0 | 14.80 | 3 | 348 | 45 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 32.04% | 32.04% | 3204.29 | 295.93 | 2.96% | 79.0 | 18.67 | 3 | 295 | 38 | ×9 (EVAAUSDT) | 2 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.31% | 28.85% | 1730.98 | 408.67 | 4.09% | 74.3 | 9.87 | 3 | 202 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 92.41% | 35.09% | 9240.99 | 635.42 | 6.35% | 77.0 | 14.22 | 3 | 845 | 86 | ×9 (EVAAUSDT) | 4 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 170.30 | -598.93 | 268, 7347.02 | 80, -3041.29 | 27.41 | -38.02 | 0.72 | 3284.00 (32.84%) | 1727.85 (17.28%) | AINUSDT |
| November 2026 | 177.33 | -277.51 | 233, 5331.42 | 62, -2127.14 | 22.88 | -34.31 | 0.67 | 2663.03 (26.63%) | 1661.91 (16.62%) | AGTUSDT |
| December 1–18 2026 | 251.63 | -235.31 | 150, 3486.89 | 52, -1755.91 | 23.25 | -33.77 | 0.69 | 1104.71 (11.05%) | 378.27 (3.78%) | POWERUSDT |
| all tune days | 251.63 | -598.93 | 651, 16165.33 | 194, -6924.34 | 24.83 | -35.69 | 0.70 | 7899.61 (79.00%) | 5880.13 (58.80%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 720 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 144049 | 29.9 | 119.60 | 2 |
| November 2026 | 597 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 112471 | 28.5 | 107.35 | 1 |
| December 1–18 2026 | 380 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 56918 | 30.4 | 91.10 | 2 |
| all tune days | 1697 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 313493 | 29.5 | 108.91 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 41.08 / 42.55 / 43.53; November 2026 27.67 / 31.27 / 35.06; December 1–18 2026 12.38 / 19.51 / 26.38; 

### `edge:191` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 20.57 · v2 mean score 28.21 · lowest block November 2026 (per-block m %/30 d: October 2026 35.48, November 2026 24.64, December 1–18 2026 33.90) · phases 4 · net per 1 000 $ mean open 330013 (guard 189319) · coins traded 83 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 37.05% | 35.86% | 3705.04 | 875.71 | 8.76% | 77.6 | 9.97 | 4 | 370 | 46 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 24.52% | 24.52% | 2452.07 | 320.71 | 3.21% | 77.2 | 15.19 | 3 | 298 | 38 | ×9 (EVAAUSDT) | 2 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.84% | 29.74% | 1784.20 | 366.94 | 3.67% | 73.2 | 9.53 | 3 | 209 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 79.41% | 30.16% | 7941.30 | 875.71 | 8.76% | 76.4 | 10.57 | 4 | 877 | 87 | ×9 (EVAAUSDT) | 5 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.17 | -735.87 | 287, 7378.09 | 83, -3673.05 | 25.71 | -44.25 | 0.58 | 2517.04 (25.17%) | 1167.47 (11.67%) | AINUSDT |
| November 2026 | 166.66 | -276.32 | 230, 4987.02 | 68, -2534.96 | 21.68 | -37.28 | 0.58 | 1967.96 (19.68%) | 1180.59 (11.81%) | PORTALUSDT |
| December 1–18 2026 | 247.80 | -251.37 | 153, 3567.25 | 56, -1783.04 | 23.32 | -31.84 | 0.73 | 1091.50 (10.91%) | 297.97 (2.98%) | POWERUSDT |
| all tune days | 247.80 | -735.87 | 670, 15932.36 | 207, -7991.06 | 23.78 | -38.60 | 0.62 | 6785.50 (67.86%) | 4652.78 (46.53%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 756 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 141854 | 26.1 | 98.02 | 3 |
| November 2026 | 609 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 98073 | 25.0 | 80.53 | 1 |
| December 1–18 2026 | 395 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 67063 | 26.6 | 90.34 | 4 |
| all tune days | 1760 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 307736 | 25.8 | 90.24 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.50 / 36.66 / 46.89; November 2026 22.78 / 24.64 / 30.91; December 1–18 2026 13.71 / 20.34 / 27.87; 

### `edge:192` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.19 · v2 mean score 26.11 · lowest block November 2026 (per-block m %/30 d: October 2026 35.56, November 2026 24.98, December 1–18 2026 30.54) · phases 4 · net per 1 000 $ mean open 361645 (guard 189319) · coins traded 83 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 34.29% | 33.19% | 3429.25 | 990.44 | 9.90% | 76.5 | 9.27 | 5 | 371 | 46 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 4000 | 24.93% | 24.93% | 2492.69 | 347.68 | 3.48% | 76.4 | 14.49 | 5 | 309 | 39 | ×8 (AKEUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.82% | 28.03% | 1681.90 | 402.26 | 4.02% | 70.7 | 9.09 | 3 | 205 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 76.04% | 28.88% | 7603.84 | 990.44 | 9.90% | 75.1 | 10.12 | 5 | 885 | 86 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 132.01 | -885.84 | 284, 7290.08 | 87, -3860.83 | 25.67 | -44.38 | 0.58 | 2354.64 (23.55%) | 912.98 (9.13%) | AINUSDT |
| November 2026 | 149.37 | -293.10 | 236, 4982.29 | 73, -2489.60 | 21.11 | -34.10 | 0.62 | 2041.48 (20.41%) | 1280.64 (12.81%) | PORTALUSDT |
| December 1–18 2026 | 245.34 | -251.71 | 145, 3423.31 | 60, -1741.41 | 23.61 | -29.02 | 0.81 | 1053.50 (10.54%) | 314.34 (3.14%) | POWERUSDT |
| all tune days | 245.34 | -885.84 | 665, 15695.68 | 220, -8091.85 | 23.60 | -36.78 | 0.64 | 6409.94 (64.10%) | 4500.68 (45.01%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 762 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 153045 | 22.4 | 90.01 | 4 |
| November 2026 | 632 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 113061 | 22.0 | 78.88 | 1 |
| December 1–18 2026 | 388 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 71450 | 23.5 | 86.70 | 3 |
| all tune days | 1782 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 337522 | 22.5 | 85.34 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.86 / 36.74 / 44.70; November 2026 18.63 / 24.98 / 30.21; December 1–18 2026 11.52 / 18.33 / 26.18; 

### `edge:193` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 22.47 · v2 mean score 28.72 · lowest block November 2026 (per-block m %/30 d: October 2026 39.82, November 2026 26.82, December 1–18 2026 36.18) · phases 4 · net per 1 000 $ mean open 126492 (guard 189319) · coins traded 82 · netted 0.8 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 40.48% | 39.18% | 4048.48 | 829.77 | 8.30% | 78.9 | 11.22 | 3 | 331 | 45 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 5000 | 24.04% | 24.04% | 2403.75 | 889.50 | 8.90% | 76.6 | 7.39 | 4 | 274 | 39 | ×8 (AKEUSDT) | 14 |
| December 1–18 2026 | 18 | 10000 | 5000 | 23.39% | 38.98% | 2338.72 | 479.05 | 4.79% | 79.5 | 12.25 | 2 | 176 | 39 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 87.91% | 33.38% | 8790.94 | 889.50 | 8.90% | 78.2 | 10.08 | 4 | 781 | 84 | ×8 (QUSDT) | 14 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 253.05 | -616.45 | 261, 8229.47 | 70, -4180.99 | 31.53 | -59.73 | 0.53 | 2951.31 (29.51%) | 1383.22 (13.83%) | AINUSDT |
| November 2026 | 327.40 | -415.52 | 210, 6542.98 | 64, -4139.24 | 31.16 | -64.68 | 0.48 | 1669.07 (16.69%) | 741.32 (7.41%) | EVAAUSDT |
| December 1–18 2026 | 263.91 | -479.05 | 140, 4518.86 | 36, -2180.13 | 32.28 | -60.56 | 0.53 | 1478.76 (14.79%) | 862.15 (8.62%) | POWERUSDT |
| all tune days | 327.40 | -616.45 | 611, 19291.31 | 170, -10500.36 | 31.57 | -61.77 | 0.51 | 7635.70 (76.36%) | 5603.16 (56.03%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 678 | 2.51 | 4.18 | 1.18 | 0.27 | none | 0.00 | 0.40 | 0.15 | 40.0 | 52842 | 76.6 | 119.42 | 4 |
| November 2026 | 556 | 3.42 | 7.17 | 0.36 | 0.22 | none | 0.00 | 0.50 | 0.20 | 40.0 | 33215 | 72.4 | 86.47 | 8 |
| December 1–18 2026 | 355 | 4.23 | 14.48 | 1.13 | 1.46 | none | 0.00 | 0.50 | 0.15 | 35.0 | 34128 | 68.5 | 131.76 | 1 |
| all tune days | 1589 | 3.21 | 7.74 | 0.88 | 0.20 | none | 0.00 | 0.50 | 0.20 | 40.0 | 120160 | 73.2 | 110.65 | 8 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.48 / 41.14 / 43.08; November 2026 24.04 / 26.82 / 31.02; December 1–18 2026 16.65 / 21.71 / 28.95; 

### `edge:194` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 26.35 · v2 mean score 31.34 · lowest block November 2026 (per-block m %/30 d: October 2026 38.92, November 2026 29.22, December 1–18 2026 37.25) · phases 4 · net per 1 000 $ mean open 126301 (guard 189319) · coins traded 81 · netted 1.3 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 41.32% | 39.98% | 4131.73 | 1068.18 | 10.68% | 78.5 | 9.40 | 4 | 344 | 46 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 5000 | 28.92% | 28.92% | 2892.00 | 582.29 | 5.82% | 75.0 | 9.34 | 5 | 288 | 38 | ×8 (AKEUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 22.69% | 37.82% | 2268.94 | 730.83 | 7.31% | 80.0 | 9.55 | 2 | 185 | 40 | ×7 (AVAAIUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 92.93% | 35.29% | 9292.66 | 1068.18 | 10.68% | 77.6 | 9.43 | 5 | 817 | 83 | ×8 (QUSDT) | 6 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 255.99 | -597.67 | 270, 8471.99 | 74, -4340.26 | 31.38 | -58.65 | 0.53 | 2941.51 (29.42%) | 932.37 (9.32%) | QUSDT |
| November 2026 | 329.01 | -411.51 | 216, 6779.69 | 72, -3887.69 | 31.39 | -54.00 | 0.58 | 2356.95 (23.57%) | 1452.85 (14.53%) | EVAAUSDT |
| December 1–18 2026 | 265.86 | -487.91 | 148, 4784.72 | 37, -2515.78 | 32.33 | -67.99 | 0.48 | 1367.74 (13.68%) | 647.82 (6.48%) | POWERUSDT |
| all tune days | 329.01 | -597.67 | 634, 20036.40 | 183, -10743.73 | 31.60 | -58.71 | 0.54 | 7801.29 (78.01%) | 5586.71 (55.87%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 705 | 3.12 | 5.98 | 1.99 | 7.51 | none | 0.00 | 0.40 | 0.20 | 40.0 | 50734 | 81.4 | 117.21 | 4 |
| November 2026 | 574 | 3.83 | 9.57 | 1.05 | 1.21 | none | 0.00 | 0.50 | 0.20 | 40.0 | 38073 | 76.0 | 100.77 | 2 |
| December 1–18 2026 | 371 | 4.58 | 15.10 | 1.08 | 1.47 | none | 0.00 | 0.50 | 0.20 | 35.0 | 29762 | 76.2 | 122.31 | 4 |
| all tune days | 1650 | 3.70 | 9.33 | 1.45 | 4.07 | none | 0.00 | 0.50 | 0.20 | 40.0 | 118874 | 78.2 | 112.64 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.73 / 40.22 / 43.45; November 2026 27.71 / 29.22 / 33.46; December 1–18 2026 21.77 / 22.35 / 31.94; 

### `edge:195` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 24.85 · v2 mean score 33.07 · lowest block November 2026 (per-block m %/30 d: October 2026 40.41, November 2026 28.07, December 1–18 2026 40.90) · phases 4 · net per 1 000 $ mean open 123314 (guard 189319) · coins traded 81 · netted 2.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 44.87% | 43.42% | 4487.22 | 1030.87 | 10.31% | 79.4 | 13.20 | 3 | 340 | 45 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 26.16% | 26.16% | 2615.83 | 714.39 | 7.14% | 73.7 | 7.42 | 4 | 289 | 38 | ×8 (AKEUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 5000 | 24.68% | 41.13% | 2467.54 | 571.26 | 5.71% | 77.5 | 11.13 | 4 | 182 | 41 | ×8 (POWERUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 95.71% | 36.34% | 9570.59 | 1030.87 | 10.31% | 76.9 | 10.52 | 4 | 811 | 81 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 203.32 | -528.87 | 270, 8197.11 | 70, -3709.90 | 30.36 | -53.00 | 0.57 | 3413.66 (34.14%) | 1720.59 (17.21%) | AGTUSDT |
| November 2026 | 209.38 | -340.69 | 213, 6358.95 | 76, -3743.12 | 29.85 | -49.25 | 0.61 | 1743.06 (17.43%) | 1057.70 (10.58%) | PORTALUSDT |
| December 1–18 2026 | 332.93 | -482.52 | 141, 4612.77 | 41, -2145.23 | 32.71 | -52.32 | 0.63 | 1736.37 (17.36%) | 891.33 (8.91%) | POWERUSDT |
| all tune days | 332.93 | -528.87 | 624, 19168.83 | 187, -9598.24 | 30.72 | -51.33 | 0.60 | 8135.07 (81.35%) | 6163.37 (61.63%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 649 | 4.01 | 13.65 | 3.08 | 3.38 | none | 0.00 | 0.40 | 0.15 | 40.0 | 62706 | 71.6 | 138.28 | 3 |
| November 2026 | 554 | 4.15 | 8.62 | 1.08 | 4.12 | none | 0.00 | 0.40 | 0.20 | 40.0 | 33473 | 78.1 | 94.43 | 6 |
| December 1–18 2026 | 363 | 6.34 | 33.84 | 1.10 | 0.32 | none | 0.00 | 0.50 | 0.20 | 40.0 | 32093 | 76.9 | 135.95 | 3 |
| all tune days | 1566 | 4.60 | 17.48 | 1.92 | 2.79 | none | 0.00 | 0.50 | 0.20 | 40.0 | 127141 | 75.3 | 122.23 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.41 / 41.76 / 45.10; November 2026 26.16 / 28.07 / 32.59; December 1–18 2026 24.29 / 24.54 / 32.75; 

### `edge:196` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.64 · v2 mean score 25.50 · lowest block November 2026 (per-block m %/30 d: October 2026 31.84, November 2026 27.97, December 1–18 2026 29.19) · phases 4 · net per 1 000 $ mean open 187997 (guard 189319) · coins traded 82 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 40.07% | 38.78% | 4007.43 | 1240.05 | 12.40% | 77.7 | 10.29 | 5 | 328 | 45 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 25.84% | 25.84% | 2583.79 | 565.42 | 5.65% | 77.8 | 10.02 | 4 | 279 | 38 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 12.20% | 20.33% | 1219.57 | 588.95 | 5.89% | 77.4 | 7.62 | 4 | 168 | 41 | ×8 (POWERUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 78.11% | 29.66% | 7810.79 | 1240.05 | 12.40% | 77.7 | 9.55 | 5 | 775 | 82 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 163.99 | -858.61 | 255, 7243.85 | 73, -3236.41 | 28.41 | -44.33 | 0.64 | 2945.07 (29.45%) | 927.11 (9.27%) | AGTUSDT |
| November 2026 | 238.08 | -293.48 | 217, 5559.77 | 62, -2975.98 | 25.62 | -48.00 | 0.53 | 1784.00 (17.84%) | 798.37 (7.98%) | PORTALUSDT |
| December 1–18 2026 | 304.41 | -443.16 | 130, 3283.08 | 38, -2063.51 | 25.25 | -54.30 | 0.47 | 621.03 (6.21%) | 167.46 (1.67%) | POWERUSDT |
| all tune days | 304.41 | -858.61 | 602, 16086.69 | 173, -8275.90 | 26.72 | -47.84 | 0.56 | 6130.03 (61.30%) | 4046.25 (40.46%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 627 | 0.32 | 4.19 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 103105 | 38.9 | 127.83 | 3 |
| November 2026 | 536 | 0.37 | 2.49 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 63513 | 40.7 | 96.41 | 3 |
| December 1–18 2026 | 336 | 1.79 | 23.58 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 40.0 | 27565 | 44.2 | 72.59 | 2 |
| all tune days | 1499 | 0.67 | 6.66 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 40.0 | 191529 | 40.8 | 104.21 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.31 / 32.91 / 40.07; November 2026 25.20 / 27.97 / 32.06; December 1–18 2026 12.20 / 17.52 / 27.60; 

### `edge:197` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 25.68 · v2 mean score 29.69 · lowest block December 1–18 2026 (per-block m %/30 d: October 2026 36.93, November 2026 31.96, December 1–18 2026 31.12) · phases 4 · net per 1 000 $ mean open 194549 (guard 189319) · coins traded 81 · netted 0.5 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 35.86% | 34.71% | 3586.33 | 950.29 | 9.50% | 75.8 | 8.76 | 3 | 335 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 33.66% | 33.66% | 3365.95 | 471.44 | 4.71% | 80.4 | 16.61 | 4 | 275 | 38 | ×9 (EVAAUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.05% | 28.41% | 1704.56 | 436.05 | 4.36% | 77.7 | 8.95 | 3 | 193 | 40 | ×7 (AVAAIUSDT) | 7 |
| all tune days | 79 | 10000 | 5000 | 86.57% | 32.87% | 8656.84 | 950.29 | 9.50% | 77.8 | 10.52 | 4 | 803 | 85 | ×9 (EVAAUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.95 | -807.98 | 254, 7761.35 | 81, -4175.03 | 30.56 | -51.54 | 0.59 | 2133.65 (21.34%) | 206.41 (2.06%) | AINUSDT |
| November 2026 | 160.51 | -326.66 | 221, 5743.60 | 54, -2377.65 | 25.99 | -44.03 | 0.59 | 2671.10 (26.71%) | 1606.38 (16.06%) | AGTUSDT |
| December 1–18 2026 | 275.12 | -266.82 | 150, 3884.02 | 43, -2179.45 | 25.89 | -50.68 | 0.51 | 1019.73 (10.20%) | 310.86 (3.11%) | POWERUSDT |
| all tune days | 275.12 | -807.98 | 625, 17388.97 | 178, -8732.13 | 27.82 | -49.06 | 0.57 | 7285.58 (72.86%) | 5055.36 (50.55%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 686 | 0.73 | 9.17 | 0.87 | 0.13 | none | 0.00 | 0.40 | 0.15 | 40.0 | 78303 | 45.8 | 104.56 | 2 |
| November 2026 | 560 | 0.36 | 1.89 | 1.43 | 2.56 | none | 0.00 | 0.45 | 0.15 | 45.0 | 82638 | 40.7 | 120.21 | 4 |
| December 1–18 2026 | 373 | 1.34 | 10.93 | 1.07 | 1.32 | none | 0.00 | 0.50 | 0.15 | 35.0 | 34989 | 48.7 | 91.40 | 6 |
| all tune days | 1619 | 0.74 | 6.69 | 1.11 | 0.79 | none | 0.00 | 0.50 | 0.15 | 45.0 | 194361 | 44.5 | 106.94 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.06 / 38.16 / 40.99; November 2026 29.01 / 31.96 / 34.57; December 1–18 2026 13.90 / 18.67 / 29.46; 

### `edge:198` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 25.99 · v2 mean score 31.20 · lowest block November 2026 (per-block m %/30 d: October 2026 39.21, November 2026 29.60, December 1–18 2026 34.38) · phases 4 · net per 1 000 $ mean open 192877 (guard 189319) · coins traded 81 · netted 1.3 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 37.46% | 36.25% | 3746.09 | 909.28 | 9.09% | 74.6 | 9.47 | 4 | 334 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 33.21% | 33.21% | 3321.36 | 407.51 | 4.08% | 79.3 | 17.02 | 4 | 285 | 39 | ×8 (AKEUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 19.34% | 32.24% | 1934.38 | 358.80 | 3.59% | 78.4 | 10.41 | 3 | 190 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 90.02% | 34.18% | 9001.83 | 909.28 | 9.09% | 77.1 | 11.30 | 4 | 809 | 84 | ×8 (QUSDT) | 6 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.31 | -759.89 | 249, 7932.79 | 85, -4186.70 | 31.86 | -49.26 | 0.65 | 2270.02 (22.70%) | 380.76 (3.81%) | AINUSDT |
| November 2026 | 161.84 | -317.47 | 226, 5829.66 | 59, -2508.30 | 25.79 | -42.51 | 0.61 | 2770.96 (27.71%) | 1872.52 (18.73%) | PORTALUSDT |
| December 1–18 2026 | 275.94 | -263.82 | 149, 4006.02 | 41, -2071.64 | 26.89 | -50.53 | 0.53 | 1197.30 (11.97%) | 467.86 (4.68%) | POWERUSDT |
| all tune days | 275.94 | -759.89 | 624, 17768.47 | 185, -8766.64 | 28.48 | -47.39 | 0.60 | 7602.13 (76.02%) | 5351.30 (53.51%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 687 | 1.31 | 11.94 | 1.16 | 0.09 | none | 0.00 | 0.40 | 0.15 | 40.0 | 78639 | 47.6 | 109.06 | 2 |
| November 2026 | 585 | 0.34 | 1.91 | 2.39 | 3.07 | none | 0.00 | 0.40 | 0.15 | 40.0 | 75623 | 43.9 | 113.55 | 2 |
| December 1–18 2026 | 370 | 1.62 | 9.71 | 1.08 | 1.16 | none | 0.00 | 0.50 | 0.15 | 35.0 | 38114 | 50.8 | 104.56 | 2 |
| all tune days | 1642 | 1.04 | 7.76 | 1.58 | 1.42 | none | 0.00 | 0.50 | 0.15 | 40.0 | 191793 | 46.9 | 109.64 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.28 / 40.52 / 43.62; November 2026 25.03 / 29.60 / 33.21; December 1–18 2026 15.37 / 20.63 / 31.14; 

### `edge:199` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 15.49 · v2 mean score 23.07 · lowest block November 2026 (per-block m %/30 d: October 2026 35.96, November 2026 20.24, December 1–18 2026 30.49) · phases 4 · net per 1 000 $ mean open 304082 (guard 189319) · coins traded 82 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 35.76% | 34.61% | 3575.99 | 849.80 | 8.50% | 78.1 | 11.32 | 4 | 324 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 19.87% | 19.87% | 1986.94 | 332.55 | 3.33% | 77.3 | 14.03 | 3 | 278 | 38 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.68% | 24.46% | 1467.83 | 338.73 | 3.39% | 72.1 | 10.11 | 3 | 190 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 70.31% | 26.70% | 7030.76 | 849.80 | 8.50% | 76.4 | 11.15 | 4 | 792 | 84 | ×9 (EVAAUSDT) | 4 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.09 | -822.04 | 253, 6710.96 | 71, -3134.97 | 26.53 | -44.15 | 0.60 | 2668.79 (26.69%) | 1395.64 (13.96%) | AINUSDT |
| November 2026 | 176.22 | -280.71 | 215, 4536.69 | 63, -2549.76 | 21.10 | -40.47 | 0.52 | 1585.46 (15.85%) | 837.91 (8.38%) | BULLAUSDT |
| December 1–18 2026 | 258.73 | -245.51 | 137, 3114.47 | 53, -1646.63 | 22.73 | -31.07 | 0.73 | 913.27 (9.13%) | 310.33 (3.10%) | POWERUSDT |
| all tune days | 258.73 | -822.04 | 605, 14362.12 | 187, -7331.36 | 23.74 | -39.21 | 0.61 | 5920.58 (59.21%) | 4136.24 (41.36%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 661 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 145870 | 24.5 | 108.20 | 3 |
| November 2026 | 556 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 82096 | 24.2 | 71.47 | 1 |
| December 1–18 2026 | 360 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 56555 | 26.0 | 81.55 | 2 |
| all tune days | 1577 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 284368 | 24.7 | 89.17 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 35.76 / 37.16 / 38.43; November 2026 18.63 / 20.24 / 28.13; December 1–18 2026 12.44 / 18.29 / 27.76; 

### `edge:200` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 18.67 · v2 mean score 26.61 · lowest block November 2026 (per-block m %/30 d: October 2026 35.24, November 2026 24.42, December 1–18 2026 30.06) · phases 4 · net per 1 000 $ mean open 311053 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 34.91% | 33.78% | 3490.62 | 817.45 | 8.17% | 77.5 | 9.87 | 4 | 342 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 24.68% | 24.68% | 2467.57 | 321.04 | 3.21% | 77.8 | 15.60 | 3 | 279 | 38 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.42% | 24.04% | 1442.10 | 578.61 | 5.79% | 73.2 | 7.73 | 3 | 194 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 74.00% | 28.10% | 7400.30 | 817.45 | 8.17% | 76.6 | 10.19 | 4 | 815 | 85 | ×9 (EVAAUSDT) | 5 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 163.80 | -728.98 | 265, 7007.96 | 77, -3517.34 | 26.45 | -45.68 | 0.58 | 2278.36 (22.78%) | 886.94 (8.87%) | AINUSDT |
| November 2026 | 176.22 | -267.13 | 217, 4809.53 | 62, -2341.96 | 22.16 | -37.77 | 0.59 | 1903.32 (19.03%) | 1032.86 (10.33%) | AGTUSDT |
| December 1–18 2026 | 259.55 | -244.36 | 142, 3340.83 | 52, -1898.73 | 23.53 | -36.51 | 0.64 | 867.57 (8.68%) | 207.19 (2.07%) | POWERUSDT |
| all tune days | 259.55 | -728.98 | 624, 15158.33 | 191, -7758.03 | 24.29 | -40.62 | 0.60 | 6153.04 (61.53%) | 4029.10 (40.29%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 693 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 132058 | 26.4 | 100.74 | 3 |
| November 2026 | 563 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 99950 | 24.7 | 87.66 | 1 |
| December 1–18 2026 | 374 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 51806 | 27.8 | 77.12 | 2 |
| all tune days | 1630 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 283645 | 26.1 | 90.80 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.24 / 36.41 / 44.75; November 2026 21.26 / 24.42 / 31.43; December 1–18 2026 12.34 / 18.04 / 24.79; 

### `edge:201` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 21.21 · v2 mean score 28.75 · lowest block November 2026 (per-block m %/30 d: October 2026 37.77, November 2026 27.71, December 1–18 2026 30.66) · phases 4 · net per 1 000 $ mean open 323381 (guard 189319) · coins traded 81 · netted 0.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 36.26% | 35.09% | 3625.93 | 770.26 | 7.70% | 76.8 | 10.45 | 5 | 340 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 28.83% | 28.83% | 2882.94 | 323.23 | 3.23% | 79.5 | 15.88 | 3 | 292 | 39 | ×8 (AKEUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.47% | 25.79% | 1547.37 | 441.26 | 4.41% | 75.9 | 8.71 | 2 | 191 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 80.56% | 30.59% | 8056.24 | 770.26 | 7.70% | 77.5 | 11.16 | 5 | 823 | 84 | ×8 (QUSDT) | 5 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 164.88 | -689.42 | 261, 7038.85 | 79, -3412.91 | 26.97 | -43.20 | 0.62 | 2386.23 (23.86%) | 975.61 (9.76%) | AINUSDT |
| November 2026 | 176.22 | -284.31 | 232, 5169.23 | 60, -2286.29 | 22.28 | -38.10 | 0.58 | 2327.43 (23.27%) | 1422.23 (14.22%) | AGTUSDT |
| December 1–18 2026 | 260.37 | -240.62 | 145, 3437.55 | 46, -1890.18 | 23.71 | -41.09 | 0.58 | 924.46 (9.24%) | 317.53 (3.18%) | POWERUSDT |
| all tune days | 260.37 | -689.42 | 638, 15645.63 | 185, -7589.39 | 24.52 | -41.02 | 0.60 | 6804.91 (68.05%) | 4631.13 (46.31%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 693 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 134185 | 27.0 | 104.64 | 3 |
| November 2026 | 590 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 112475 | 25.6 | 97.73 | 1 |
| December 1–18 2026 | 371 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 53939 | 28.7 | 83.42 | 2 |
| all tune days | 1654 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 299784 | 26.9 | 97.42 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 36.26 / 39.02 / 47.59; November 2026 22.56 / 27.71 / 31.37; December 1–18 2026 12.85 / 18.40 / 25.98; 

### `edge:202` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 18.65 · v2 mean score 27.32 · lowest block November 2026 (per-block m %/30 d: October 2026 38.71, November 2026 27.67, December 1–18 2026 30.26) · phases 4 · net per 1 000 $ mean open 306615 (guard 189319) · coins traded 82 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 40.37% | 39.07% | 4037.03 | 610.26 | 6.10% | 76.6 | 14.02 | 3 | 321 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 27.40% | 27.40% | 2739.94 | 290.47 | 2.90% | 78.7 | 17.42 | 3 | 277 | 38 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.00% | 25.01% | 1500.40 | 408.67 | 4.09% | 75.7 | 10.22 | 3 | 189 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 82.77% | 31.43% | 8277.37 | 610.26 | 6.10% | 77.1 | 13.63 | 3 | 787 | 84 | ×9 (EVAAUSDT) | 4 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 170.30 | -598.93 | 246, 6856.94 | 75, -2819.92 | 27.87 | -37.60 | 0.74 | 2990.43 (29.90%) | 1548.33 (15.48%) | QUSDT |
| November 2026 | 177.33 | -277.51 | 218, 4881.40 | 59, -2141.46 | 22.39 | -36.30 | 0.62 | 2168.47 (21.68%) | 1302.99 (13.03%) | AGTUSDT |
| December 1–18 2026 | 251.63 | -235.31 | 143, 3197.46 | 46, -1697.06 | 22.36 | -36.89 | 0.61 | 933.69 (9.34%) | 376.71 (3.77%) | POWERUSDT |
| all tune days | 251.63 | -598.93 | 607, 14935.80 | 180, -6658.44 | 24.61 | -36.99 | 0.67 | 7011.60 (70.12%) | 5014.55 (50.15%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 658 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 146724 | 27.5 | 122.71 | 1 |
| November 2026 | 554 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 102795 | 26.7 | 98.91 | 1 |
| December 1–18 2026 | 359 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 51724 | 29.0 | 83.59 | 2 |
| all tune days | 1571 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 300689 | 27.5 | 105.38 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 39.55 / 40.00 / 41.24; November 2026 24.55 / 27.67 / 33.75; December 1–18 2026 10.87 / 18.15 / 23.93; 

### `edge:203` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 17.91 · v2 mean score 26.08 · lowest block November 2026 (per-block m %/30 d: October 2026 33.90, November 2026 22.63, December 1–18 2026 32.25) · phases 4 · net per 1 000 $ mean open 330380 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 34.31% | 33.20% | 3431.03 | 845.78 | 8.46% | 77.3 | 9.50 | 4 | 343 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 21.93% | 21.93% | 2193.25 | 356.31 | 3.56% | 77.5 | 13.52 | 3 | 280 | 38 | ×9 (EVAAUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.84% | 26.41% | 1584.42 | 414.22 | 4.14% | 75.3 | 9.88 | 3 | 194 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 72.09% | 27.37% | 7208.70 | 845.78 | 8.46% | 76.9 | 10.13 | 4 | 817 | 85 | ×9 (EVAAUSDT) | 6 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.17 | -735.87 | 265, 6910.08 | 78, -3479.05 | 26.08 | -44.60 | 0.58 | 2295.98 (22.96%) | 921.08 (9.21%) | AINUSDT |
| November 2026 | 175.55 | -276.32 | 217, 4611.30 | 63, -2418.05 | 21.25 | -38.38 | 0.55 | 1767.57 (17.68%) | 1001.67 (10.02%) | PORTALUSDT |
| December 1–18 2026 | 247.80 | -251.37 | 146, 3298.59 | 48, -1714.17 | 22.59 | -35.71 | 0.63 | 917.53 (9.18%) | 289.58 (2.90%) | POWERUSDT |
| all tune days | 247.80 | -735.87 | 628, 14819.97 | 189, -7611.28 | 23.60 | -40.27 | 0.59 | 6134.46 (61.34%) | 4137.93 (41.38%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 694 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 142181 | 24.1 | 98.88 | 4 |
| November 2026 | 565 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 94004 | 23.3 | 77.64 | 1 |
| December 1–18 2026 | 374 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 62205 | 25.5 | 84.73 | 4 |
| all tune days | 1633 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 298709 | 24.1 | 88.29 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.18 / 35.03 / 44.30; November 2026 20.85 / 22.63 / 30.28; December 1–18 2026 12.84 / 19.35 / 26.29; 

### `edge:204` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 17.76 · v2 mean score 25.32 · lowest block November 2026 (per-block m %/30 d: October 2026 35.60, November 2026 23.50, December 1–18 2026 29.83) · phases 4 · net per 1 000 $ mean open 371180 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 33.62% | 32.54% | 3362.16 | 970.38 | 9.70% | 76.7 | 9.17 | 5 | 344 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 22.85% | 22.85% | 2285.09 | 383.84 | 3.84% | 76.8 | 12.48 | 5 | 293 | 39 | ×8 (AKEUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.53% | 25.89% | 1553.50 | 401.47 | 4.01% | 72.9 | 9.75 | 3 | 192 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 72.01% | 27.34% | 7200.75 | 970.38 | 9.70% | 75.9 | 9.87 | 5 | 829 | 84 | ×8 (QUSDT) | 6 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 131.84 | -885.84 | 264, 6903.37 | 80, -3541.20 | 26.15 | -44.27 | 0.59 | 2281.94 (22.82%) | 719.33 (7.19%) | AINUSDT |
| November 2026 | 170.24 | -293.10 | 225, 4649.83 | 68, -2364.74 | 20.67 | -34.78 | 0.59 | 1870.81 (18.71%) | 1103.19 (11.03%) | AGTUSDT |
| December 1–18 2026 | 245.34 | -251.71 | 140, 3218.67 | 52, -1665.17 | 22.99 | -32.02 | 0.72 | 912.22 (9.12%) | 332.98 (3.33%) | POWERUSDT |
| all tune days | 245.34 | -885.84 | 629, 14771.86 | 200, -7571.11 | 23.48 | -37.86 | 0.62 | 6025.11 (60.25%) | 4085.65 (40.86%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 698 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 162576 | 20.7 | 96.34 | 4 |
| November 2026 | 592 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 110087 | 20.8 | 77.20 | 1 |
| December 1–18 2026 | 372 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 68730 | 22.6 | 83.52 | 3 |
| all tune days | 1662 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 340499 | 21.1 | 86.65 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.15 / 36.79 / 43.16; November 2026 16.90 / 23.50 / 28.37; December 1–18 2026 10.89 / 17.90 / 25.37; 

### `edge:205` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 21.40 · v2 mean score 28.25 · lowest block November 2026 (per-block m %/30 d: October 2026 40.06, November 2026 24.90, December 1–18 2026 34.35) · phases 4 · net per 1 000 $ mean open 128893 (guard 189319) · coins traded 82 · netted 0.5 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 40.37% | 39.07% | 4037.12 | 836.88 | 8.37% | 77.7 | 11.72 | 3 | 314 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 5000 | 22.27% | 22.27% | 2227.31 | 1098.61 | 10.99% | 76.3 | 6.76 | 4 | 266 | 39 | ×8 (AKEUSDT) | 14 |
| December 1–18 2026 | 18 | 10000 | 5000 | 20.77% | 34.62% | 2077.46 | 438.54 | 4.39% | 78.4 | 11.47 | 2 | 162 | 39 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 83.42% | 31.68% | 8341.90 | 1098.61 | 10.99% | 77.4 | 9.80 | 4 | 742 | 83 | ×8 (QUSDT) | 14 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 253.05 | -616.45 | 244, 7999.92 | 70, -3962.80 | 32.79 | -56.61 | 0.58 | 2948.80 (29.49%) | 1418.05 (14.18%) | AINUSDT |
| November 2026 | 327.40 | -523.63 | 203, 6371.73 | 63, -4144.42 | 31.39 | -65.78 | 0.48 | 1507.72 (15.08%) | 673.95 (6.74%) | EVAAUSDT |
| December 1–18 2026 | 263.91 | -438.54 | 127, 4209.72 | 35, -2132.26 | 33.15 | -60.92 | 0.54 | 1355.44 (13.55%) | 738.83 (7.39%) | POWERUSDT |
| all tune days | 327.40 | -616.45 | 574, 18581.37 | 168, -10239.48 | 32.37 | -60.95 | 0.53 | 7325.49 (73.25%) | 5401.47 (54.01%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 642 | 2.49 | 4.29 | 0.93 | 0.03 | none | 0.00 | 0.40 | 0.15 | 40.0 | 55261 | 73.1 | 125.77 | 4 |
| November 2026 | 537 | 3.54 | 7.72 | 0.37 | 0.24 | none | 0.00 | 0.50 | 0.15 | 40.0 | 31978 | 69.7 | 82.95 | 8 |
| December 1–18 2026 | 328 | 4.57 | 16.30 | 0.61 | 0.38 | none | 0.00 | 0.50 | 0.15 | 35.0 | 31844 | 65.2 | 126.67 | 1 |
| all tune days | 1507 | 3.32 | 8.20 | 0.66 | 0.05 | none | 0.00 | 0.50 | 0.15 | 40.0 | 119201 | 70.0 | 110.71 | 8 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 35.20 / 41.40 / 43.22; November 2026 21.59 / 24.90 / 28.07; December 1–18 2026 15.88 / 20.61 / 26.38; 

### `edge:206` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 25.06 · v2 mean score 31.28 · lowest block November 2026 (per-block m %/30 d: October 2026 38.71, November 2026 27.86, December 1–18 2026 36.12) · phases 4 · net per 1 000 $ mean open 126926 (guard 189319) · coins traded 81 · netted 0.9 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 42.08% | 40.72% | 4207.94 | 1070.56 | 10.71% | 77.8 | 9.84 | 4 | 325 | 45 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 5000 | 27.28% | 27.28% | 2728.37 | 708.19 | 7.08% | 75.2 | 8.94 | 5 | 282 | 39 | ×8 (AKEUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 5000 | 20.94% | 34.90% | 2093.99 | 709.84 | 7.10% | 79.1 | 9.13 | 2 | 172 | 40 | ×7 (AVAAIUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 90.30% | 34.29% | 9030.30 | 1070.56 | 10.71% | 77.2 | 9.40 | 5 | 779 | 83 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 255.99 | -597.67 | 253, 8224.09 | 72, -4016.15 | 32.51 | -55.78 | 0.58 | 3034.08 (30.34%) | 1126.73 (11.27%) | AINUSDT |
| November 2026 | 329.01 | -429.94 | 212, 6628.47 | 70, -3900.11 | 31.27 | -55.72 | 0.56 | 2208.15 (22.08%) | 1303.67 (13.04%) | EVAAUSDT |
| December 1–18 2026 | 265.86 | -448.09 | 136, 4555.04 | 36, -2461.05 | 33.49 | -68.36 | 0.49 | 1332.55 (13.33%) | 608.29 (6.08%) | POWERUSDT |
| all tune days | 329.01 | -597.67 | 601, 19407.61 | 178, -10377.31 | 32.29 | -58.30 | 0.55 | 7727.86 (77.28%) | 5596.60 (55.97%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 662 | 2.87 | 4.72 | 1.21 | 0.22 | none | 0.00 | 0.40 | 0.15 | 40.0 | 54200 | 77.6 | 127.13 | 4 |
| November 2026 | 557 | 3.77 | 9.94 | 1.08 | 1.44 | none | 0.00 | 0.50 | 0.20 | 40.0 | 37222 | 73.3 | 97.97 | 4 |
| December 1–18 2026 | 347 | 4.90 | 16.36 | 0.58 | 0.37 | none | 0.00 | 0.50 | 0.20 | 35.0 | 28708 | 72.9 | 120.69 | 4 |
| all tune days | 1566 | 3.64 | 8.99 | 1.02 | 0.63 | none | 0.00 | 0.50 | 0.20 | 40.0 | 120531 | 74.9 | 115.33 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.87 / 40.00 / 42.90; November 2026 24.56 / 27.86 / 30.17; December 1–18 2026 20.72 / 21.67 / 29.11; 

### `edge:207` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 24.00 · v2 mean score 33.41 · lowest block November 2026 (per-block m %/30 d: October 2026 40.11, November 2026 26.00, December 1–18 2026 40.24) · phases 4 · net per 1 000 $ mean open 124312 (guard 189319) · coins traded 81 · netted 1.3 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 44.40% | 42.96% | 4439.70 | 1015.19 | 10.15% | 78.6 | 13.31 | 3 | 323 | 45 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 25.25% | 25.25% | 2525.49 | 908.07 | 9.08% | 73.7 | 7.01 | 4 | 281 | 38 | ×8 (AKEUSDT) | 14 |
| December 1–18 2026 | 18 | 10000 | 5000 | 23.84% | 39.74% | 2384.16 | 618.56 | 6.19% | 77.3 | 10.51 | 4 | 172 | 41 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 93.49% | 35.50% | 9349.35 | 1015.19 | 10.15% | 76.5 | 10.20 | 4 | 776 | 81 | ×8 (QUSDT) | 14 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 203.32 | -528.87 | 254, 8015.84 | 69, -3576.14 | 31.56 | -51.83 | 0.61 | 3419.74 (34.20%) | 1717.87 (17.18%) | AGTUSDT |
| November 2026 | 209.38 | -516.16 | 207, 6186.24 | 74, -3660.75 | 29.89 | -49.47 | 0.60 | 1653.45 (16.53%) | 783.01 (7.83%) | PORTALUSDT |
| December 1–18 2026 | 332.93 | -493.75 | 133, 4503.97 | 39, -2119.81 | 33.86 | -54.35 | 0.62 | 1640.67 (16.41%) | 731.69 (7.32%) | POWERUSDT |
| all tune days | 332.93 | -528.87 | 594, 18706.05 | 182, -9356.71 | 31.49 | -51.41 | 0.61 | 8114.77 (81.15%) | 6106.12 (61.06%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 606 | 3.96 | 12.55 | 1.32 | 0.03 | none | 0.00 | 0.40 | 0.15 | 40.0 | 64641 | 68.7 | 146.52 | 3 |
| November 2026 | 535 | 4.11 | 8.41 | 0.75 | 4.86 | none | 0.00 | 0.40 | 0.20 | 40.0 | 33847 | 74.6 | 94.41 | 10 |
| December 1–18 2026 | 336 | 4.17 | 34.33 | 1.19 | 0.33 | none | 0.00 | 0.50 | 0.15 | 35.0 | 33613 | 70.9 | 141.91 | 3 |
| all tune days | 1477 | 4.06 | 16.98 | 1.08 | 1.38 | none | 0.00 | 0.50 | 0.20 | 40.0 | 130856 | 71.4 | 126.60 | 10 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.51 / 41.45 / 46.52; November 2026 25.25 / 26.00 / 29.25; December 1–18 2026 22.72 / 24.14 / 30.01; 

### `edge:208` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.37 · v2 mean score 24.11 · lowest block November 2026 (per-block m %/30 d: October 2026 31.59, November 2026 24.45, December 1–18 2026 27.86) · phases 4 · net per 1 000 $ mean open 187267 (guard 189319) · coins traded 82 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 39.16% | 37.89% | 3915.56 | 1156.86 | 11.57% | 78.5 | 10.24 | 5 | 311 | 45 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 22.60% | 22.60% | 2260.44 | 733.73 | 7.34% | 77.6 | 8.11 | 4 | 268 | 38 | ×8 (AKEUSDT) | 12 |
| December 1–18 2026 | 18 | 10000 | 5000 | 11.18% | 18.64% | 1118.13 | 632.07 | 6.32% | 77.8 | 6.65 | 4 | 158 | 41 | ×7 (AVAAIUSDT) | 11 |
| all tune days | 79 | 10000 | 5000 | 72.94% | 27.70% | 7294.13 | 1156.86 | 11.57% | 78.0 | 8.73 | 5 | 737 | 82 | ×8 (QUSDT) | 12 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 163.99 | -858.61 | 244, 7000.52 | 67, -3084.97 | 28.69 | -46.04 | 0.62 | 2838.40 (28.38%) | 966.41 (9.66%) | QUSDT |
| November 2026 | 238.08 | -445.17 | 208, 5351.69 | 60, -3091.24 | 25.73 | -51.52 | 0.50 | 1461.41 (14.61%) | 601.73 (6.02%) | PORTALUSDT |
| December 1–18 2026 | 304.41 | -443.16 | 123, 3128.89 | 35, -2010.76 | 25.44 | -57.45 | 0.44 | 548.46 (5.48%) | 51.42 (0.51%) | POWERUSDT |
| all tune days | 304.41 | -858.61 | 575, 15481.10 | 162, -8186.97 | 26.92 | -50.54 | 0.53 | 5807.74 (58.08%) | 3744.49 (37.44%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 591 | 0.34 | 4.29 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 106033 | 36.9 | 132.51 | 3 |
| November 2026 | 514 | 0.39 | 2.85 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 57806 | 39.1 | 87.95 | 8 |
| December 1–18 2026 | 308 | 1.95 | 25.72 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 27899 | 40.1 | 72.61 | 8 |
| all tune days | 1413 | 0.71 | 7.13 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 189597 | 38.5 | 103.24 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.20 / 32.65 / 39.16; November 2026 22.20 / 24.45 / 28.21; December 1–18 2026 11.18 / 16.72 / 24.81; 

### `edge:209` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 24.14 · v2 mean score 28.40 · lowest block November 2026 (per-block m %/30 d: October 2026 35.83, November 2026 28.15, December 1–18 2026 30.42) · phases 4 · net per 1 000 $ mean open 192973 (guard 189319) · coins traded 81 · netted 0.4 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 34.67% | 33.56% | 3467.45 | 893.16 | 8.93% | 75.7 | 8.94 | 3 | 317 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 29.00% | 29.00% | 2899.74 | 668.46 | 6.68% | 80.5 | 13.00 | 3 | 262 | 38 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.71% | 29.52% | 1771.13 | 464.14 | 4.64% | 76.8 | 9.17 | 3 | 177 | 40 | ×7 (AVAAIUSDT) | 7 |
| all tune days | 79 | 10000 | 5000 | 81.38% | 30.91% | 8138.32 | 893.16 | 8.93% | 77.6 | 10.01 | 3 | 756 | 85 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.95 | -807.98 | 240, 7453.13 | 77, -3985.68 | 31.05 | -51.76 | 0.60 | 2064.96 (20.65%) | 104.30 (1.04%) | AINUSDT |
| November 2026 | 162.79 | -443.30 | 211, 5428.78 | 51, -2529.03 | 25.73 | -49.59 | 0.52 | 2305.74 (23.06%) | 1298.19 (12.98%) | AGTUSDT |
| December 1–18 2026 | 275.12 | -250.35 | 136, 3614.77 | 41, -1843.63 | 26.58 | -44.97 | 0.59 | 1136.27 (11.36%) | 302.15 (3.02%) | POWERUSDT |
| all tune days | 275.12 | -807.98 | 587, 16496.67 | 169, -8358.35 | 28.10 | -49.46 | 0.57 | 6720.56 (67.21%) | 4612.49 (46.12%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 652 | 0.77 | 9.48 | 0.92 | 0.14 | none | 0.00 | 0.40 | 0.15 | 40.0 | 78604 | 44.1 | 106.36 | 3 |
| November 2026 | 528 | 0.38 | 2.19 | 1.14 | 2.82 | none | 0.00 | 0.45 | 0.10 | 45.0 | 74600 | 38.9 | 109.84 | 5 |
| December 1–18 2026 | 346 | 1.45 | 10.52 | 1.16 | 1.27 | none | 0.00 | 0.50 | 0.15 | 35.0 | 39054 | 45.4 | 102.38 | 1 |
| all tune days | 1526 | 0.79 | 7.11 | 1.05 | 0.79 | none | 0.00 | 0.50 | 0.15 | 45.0 | 191923 | 42.4 | 106.66 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.07 / 37.03 / 39.72; November 2026 26.01 / 28.15 / 30.43; December 1–18 2026 13.22 / 18.25 / 26.64; 

### `edge:210` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 22.91 · v2 mean score 30.24 · lowest block November 2026 (per-block m %/30 d: October 2026 38.26, November 2026 26.29, December 1–18 2026 34.01) · phases 4 · net per 1 000 $ mean open 191401 (guard 189319) · coins traded 81 · netted 0.7 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 36.35% | 35.17% | 3634.73 | 853.07 | 8.53% | 75.5 | 9.64 | 3 | 314 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 29.20% | 29.20% | 2919.63 | 532.50 | 5.33% | 79.2 | 14.55 | 3 | 269 | 39 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 20.28% | 33.80% | 2027.86 | 357.66 | 3.58% | 77.8 | 10.85 | 3 | 176 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 85.82% | 32.59% | 8582.22 | 853.07 | 8.53% | 77.3 | 11.02 | 3 | 759 | 84 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.31 | -759.89 | 237, 7628.87 | 77, -3994.14 | 32.19 | -51.87 | 0.62 | 2211.37 (22.11%) | 239.33 (2.39%) | AINUSDT |
| November 2026 | 163.45 | -317.47 | 213, 5506.43 | 56, -2586.80 | 25.85 | -46.19 | 0.56 | 2405.14 (24.05%) | 1549.53 (15.50%) | PORTALUSDT |
| December 1–18 2026 | 275.94 | -249.67 | 137, 3768.03 | 39, -1740.17 | 27.50 | -44.62 | 0.62 | 1341.96 (13.42%) | 483.54 (4.84%) | POWERUSDT |
| all tune days | 275.94 | -759.89 | 587, 16903.32 | 172, -8321.10 | 28.80 | -48.38 | 0.60 | 7128.77 (71.29%) | 4962.77 (49.63%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 649 | 1.23 | 11.51 | 1.23 | 0.09 | none | 0.00 | 0.40 | 0.15 | 40.0 | 79618 | 45.7 | 112.01 | 3 |
| November 2026 | 550 | 0.36 | 2.18 | 2.55 | 6.54 | none | 0.00 | 0.40 | 0.15 | 40.0 | 69708 | 41.9 | 106.17 | 4 |
| December 1–18 2026 | 345 | 1.74 | 9.26 | 1.16 | 1.11 | none | 0.00 | 0.50 | 0.15 | 35.0 | 43066 | 47.1 | 117.56 | 2 |
| all tune days | 1544 | 1.04 | 7.81 | 1.68 | 2.53 | none | 0.00 | 0.50 | 0.15 | 40.0 | 192650 | 44.5 | 111.17 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.03 / 39.54 / 42.79; November 2026 22.44 / 26.29 / 29.20; December 1–18 2026 15.14 / 20.41 / 28.59; 

### `edge:211` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 13.75 · v2 mean score 22.80 · lowest block November 2026 (per-block m %/30 d: October 2026 34.89, November 2026 18.04, December 1–18 2026 30.94) · phases 4 · net per 1 000 $ mean open 307870 (guard 189319) · coins traded 82 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 34.29% | 33.19% | 3429.39 | 849.80 | 8.50% | 77.5 | 11.26 | 4 | 306 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 17.32% | 17.32% | 1731.68 | 497.55 | 4.98% | 77.4 | 11.23 | 3 | 265 | 38 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.86% | 26.43% | 1585.53 | 340.31 | 3.40% | 71.8 | 10.93 | 3 | 177 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 67.47% | 25.62% | 6746.61 | 849.80 | 8.50% | 76.1 | 10.79 | 4 | 748 | 84 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.09 | -822.04 | 237, 6380.15 | 69, -2950.75 | 26.92 | -42.76 | 0.63 | 2546.78 (25.47%) | 1157.19 (11.57%) | AINUSDT |
| November 2026 | 176.22 | -327.48 | 205, 4307.74 | 60, -2576.05 | 21.01 | -42.93 | 0.49 | 1352.46 (13.52%) | 676.35 (6.76%) | PORTALUSDT |
| December 1–18 2026 | 258.73 | -157.51 | 127, 2932.17 | 50, -1346.64 | 23.09 | -26.93 | 0.86 | 1036.28 (10.36%) | 418.60 (4.19%) | POWERUSDT |
| all tune days | 258.73 | -822.04 | 569, 13620.05 | 179, -6873.44 | 23.94 | -38.40 | 0.62 | 5755.68 (57.56%) | 3968.45 (39.68%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 626 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 144750 | 23.7 | 109.57 | 3 |
| November 2026 | 523 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 75744 | 22.9 | 66.22 | 5 |
| December 1–18 2026 | 337 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 65755 | 24.1 | 94.10 | 2 |
| all tune days | 1486 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 287424 | 23.5 | 90.80 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.29 / 36.06 / 37.77; November 2026 16.35 / 18.04 / 24.94; December 1–18 2026 12.74 / 18.56 / 26.02; 

### `edge:212` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 17.28 · v2 mean score 25.09 · lowest block November 2026 (per-block m %/30 d: October 2026 33.64, November 2026 21.70, December 1–18 2026 31.07) · phases 4 · net per 1 000 $ mean open 312242 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 33.72% | 32.63% | 3371.76 | 817.45 | 8.17% | 77.5 | 9.81 | 4 | 325 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 21.08% | 21.08% | 2107.71 | 474.51 | 4.75% | 77.8 | 12.38 | 3 | 266 | 38 | ×9 (EVAAUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.51% | 25.85% | 1551.18 | 443.33 | 4.43% | 72.6 | 8.29 | 3 | 179 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 70.31% | 26.70% | 7030.65 | 817.45 | 8.17% | 76.5 | 9.73 | 4 | 770 | 85 | ×9 (EVAAUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 163.80 | -728.98 | 252, 6703.33 | 73, -3331.57 | 26.60 | -45.64 | 0.58 | 2182.80 (21.83%) | 672.72 (6.73%) | AINUSDT |
| November 2026 | 176.22 | -312.53 | 207, 4548.61 | 59, -2440.91 | 21.97 | -41.37 | 0.53 | 1640.77 (16.41%) | 838.67 (8.39%) | AGTUSDT |
| December 1–18 2026 | 259.55 | -236.78 | 130, 3151.53 | 49, -1600.35 | 24.24 | -32.66 | 0.74 | 984.83 (9.85%) | 304.89 (3.05%) | POWERUSDT |
| all tune days | 259.55 | -728.98 | 589, 14403.47 | 181, -7372.82 | 24.45 | -40.73 | 0.60 | 5942.27 (59.42%) | 3855.14 (38.55%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 659 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 131624 | 25.6 | 102.33 | 4 |
| November 2026 | 532 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 89668 | 23.5 | 79.24 | 4 |
| December 1–18 2026 | 348 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 60127 | 25.8 | 89.15 | 2 |
| all tune days | 1539 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 282850 | 24.9 | 91.37 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.25 / 34.76 / 44.22; November 2026 19.23 / 21.70 / 28.07; December 1–18 2026 12.34 / 18.64 / 23.20; 

### `edge:213` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 20.79 · v2 mean score 27.69 · lowest block November 2026 (per-block m %/30 d: October 2026 36.33, November 2026 24.69, December 1–18 2026 31.92) · phases 4 · net per 1 000 $ mean open 322197 (guard 189319) · coins traded 81 · netted 0.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 35.24% | 34.11% | 3524.33 | 770.26 | 7.70% | 77.1 | 10.41 | 5 | 323 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 24.87% | 24.87% | 2487.37 | 462.92 | 4.63% | 79.1 | 13.34 | 3 | 277 | 39 | ×8 (AKEUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.89% | 28.15% | 1688.93 | 442.98 | 4.43% | 75.8 | 9.29 | 2 | 178 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 77.01% | 29.24% | 7700.63 | 770.26 | 7.70% | 77.5 | 10.70 | 5 | 778 | 84 | ×8 (QUSDT) | 6 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 164.88 | -689.42 | 249, 6748.99 | 74, -3224.66 | 27.10 | -43.58 | 0.62 | 2308.90 (23.09%) | 772.73 (7.73%) | AINUSDT |
| November 2026 | 176.22 | -297.59 | 219, 4865.83 | 58, -2378.46 | 22.22 | -41.01 | 0.54 | 2022.58 (20.23%) | 1196.23 (11.96%) | AGTUSDT |
| December 1–18 2026 | 260.37 | -236.10 | 135, 3256.07 | 43, -1567.14 | 24.12 | -36.45 | 0.66 | 1079.08 (10.79%) | 418.75 (4.19%) | POWERUSDT |
| all tune days | 260.37 | -689.42 | 603, 14870.89 | 175, -7170.26 | 24.66 | -40.97 | 0.60 | 6549.08 (65.49%) | 4407.63 (44.08%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 656 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 135578 | 26.0 | 107.45 | 4 |
| November 2026 | 556 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 101793 | 24.4 | 89.47 | 2 |
| December 1–18 2026 | 347 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 63459 | 26.6 | 97.34 | 3 |
| all tune days | 1559 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 301467 | 25.5 | 98.79 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.80 / 37.54 / 46.74; November 2026 20.64 / 24.69 / 28.43; December 1–18 2026 13.37 / 19.15 / 24.50; 

### `edge:214` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.99 · v2 mean score 27.04 · lowest block November 2026 (per-block m %/30 d: October 2026 37.67, November 2026 25.25, December 1–18 2026 30.67) · phases 4 · net per 1 000 $ mean open 309311 (guard 189319) · coins traded 82 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 39.04% | 37.78% | 3904.35 | 610.26 | 6.10% | 76.6 | 13.81 | 3 | 304 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 24.55% | 24.55% | 2455.29 | 433.47 | 4.33% | 78.4 | 14.47 | 3 | 264 | 38 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.48% | 27.46% | 1647.55 | 410.18 | 4.10% | 75.6 | 10.78 | 3 | 176 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 80.07% | 30.41% | 8007.19 | 610.26 | 6.10% | 77.0 | 13.01 | 3 | 744 | 84 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 170.30 | -598.93 | 233, 6574.96 | 71, -2670.61 | 28.22 | -37.61 | 0.75 | 2753.55 (27.54%) | 1355.16 (13.55%) | QUSDT |
| November 2026 | 177.33 | -284.51 | 207, 4663.64 | 57, -2208.36 | 22.53 | -38.74 | 0.58 | 1967.46 (19.67%) | 1133.20 (11.33%) | AGTUSDT |
| December 1–18 2026 | 251.63 | -161.58 | 133, 3029.55 | 43, -1382.00 | 22.78 | -32.14 | 0.71 | 1083.38 (10.83%) | 471.00 (4.71%) | POWERUSDT |
| all tune days | 251.63 | -598.93 | 573, 14268.16 | 171, -6260.97 | 24.90 | -36.61 | 0.68 | 6806.12 (68.06%) | 4816.00 (48.16%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 624 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 147289 | 26.5 | 125.14 | 2 |
| November 2026 | 521 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 97310 | 25.2 | 94.25 | 5 |
| December 1–18 2026 | 336 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 61297 | 26.9 | 98.07 | 2 |
| all tune days | 1481 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 306698 | 26.1 | 108.13 | 5 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 38.51 / 38.93 / 40.02; November 2026 22.28 / 25.25 / 30.30; December 1–18 2026 11.86 / 18.40 / 22.53; 

### `edge:215` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 16.26 · v2 mean score 24.82 · lowest block November 2026 (per-block m %/30 d: October 2026 32.36, November 2026 20.28, December 1–18 2026 32.91) · phases 4 · net per 1 000 $ mean open 333179 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.95% | 31.89% | 3295.32 | 851.34 | 8.51% | 76.9 | 9.36 | 4 | 325 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 18.90% | 18.90% | 1890.25 | 511.79 | 5.12% | 78.3 | 11.10 | 3 | 267 | 38 | ×9 (EVAAUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.61% | 27.69% | 1661.16 | 281.26 | 2.81% | 74.9 | 10.35 | 3 | 179 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 68.47% | 26.00% | 6846.73 | 851.34 | 8.51% | 76.9 | 9.69 | 4 | 771 | 85 | ×9 (EVAAUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.17 | -735.87 | 250, 6563.05 | 75, -3267.73 | 26.25 | -43.57 | 0.60 | 2175.28 (21.75%) | 692.79 (6.93%) | AINUSDT |
| November 2026 | 175.55 | -325.61 | 209, 4402.00 | 58, -2511.76 | 21.06 | -43.31 | 0.49 | 1465.03 (14.65%) | 813.93 (8.14%) | PORTALUSDT |
| December 1–18 2026 | 247.80 | -251.37 | 134, 3119.46 | 45, -1458.30 | 23.28 | -32.41 | 0.72 | 995.42 (9.95%) | 362.31 (3.62%) | POWERUSDT |
| all tune days | 247.80 | -735.87 | 593, 14084.52 | 178, -7237.78 | 23.75 | -40.66 | 0.58 | 5802.01 (58.02%) | 3840.68 (38.41%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 659 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 140897 | 23.4 | 100.01 | 4 |
| November 2026 | 534 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 85249 | 22.2 | 70.80 | 4 |
| December 1–18 2026 | 348 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 70336 | 23.6 | 95.47 | 4 |
| all tune days | 1541 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 297955 | 23.0 | 88.86 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.84 / 33.44 / 42.88; November 2026 18.90 / 20.28 / 26.94; December 1–18 2026 12.72 / 19.74 / 24.59; 

### `edge:216` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 15.42 · v2 mean score 24.56 · lowest block November 2026 (per-block m %/30 d: October 2026 33.88, November 2026 20.82, December 1–18 2026 30.76) · phases 4 · net per 1 000 $ mean open 366497 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 31.50% | 30.49% | 3150.26 | 970.38 | 9.70% | 76.7 | 8.71 | 5 | 326 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 19.33% | 19.33% | 1932.97 | 535.86 | 5.36% | 77.3 | 10.11 | 5 | 278 | 39 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.59% | 27.64% | 1658.61 | 300.03 | 3.00% | 73.6 | 10.57 | 2 | 178 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 67.42% | 25.60% | 6741.85 | 970.38 | 9.70% | 76.2 | 9.26 | 5 | 782 | 84 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 131.84 | -885.84 | 250, 6567.84 | 76, -3417.58 | 26.27 | -44.97 | 0.58 | 2098.78 (20.99%) | 544.69 (5.45%) | AINUSDT |
| November 2026 | 170.24 | -338.69 | 215, 4398.81 | 63, -2465.84 | 20.46 | -39.14 | 0.52 | 1546.18 (15.46%) | 898.37 (8.98%) | PORTALUSDT |
| December 1–18 2026 | 245.34 | -251.71 | 131, 3056.38 | 47, -1397.76 | 23.33 | -29.74 | 0.78 | 1016.22 (10.16%) | 425.28 (4.25%) | POWERUSDT |
| all tune days | 245.34 | -885.84 | 596, 14023.03 | 186, -7281.18 | 23.53 | -39.15 | 0.60 | 5692.57 (56.93%) | 3749.55 (37.50%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 659 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 157683 | 20.0 | 95.61 | 4 |
| November 2026 | 558 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 97844 | 19.8 | 69.28 | 4 |
| December 1–18 2026 | 347 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 78397 | 21.2 | 95.60 | 3 |
| all tune days | 1564 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 334379 | 20.2 | 86.21 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.50 / 35.01 / 41.33; November 2026 15.17 / 20.82 / 25.95; December 1–18 2026 10.73 / 18.46 / 23.88; 

### `edge:217` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 21.07 · v2 mean score 27.08 · lowest block November 2026 (per-block m %/30 d: October 2026 38.65, November 2026 23.56, December 1–18 2026 31.97) · phases 4 · net per 1 000 $ mean open 129728 (guard 189319) · coins traded 81 · netted 0.4 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 39.14% | 37.87% | 3913.56 | 829.54 | 8.30% | 77.6 | 11.66 | 3 | 299 | 43 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 5000 | 21.69% | 21.69% | 2168.65 | 1019.97 | 10.20% | 76.2 | 6.91 | 4 | 260 | 39 | ×8 (AKEUSDT) | 14 |
| December 1–18 2026 | 18 | 10000 | 5000 | 19.74% | 32.89% | 1973.65 | 459.89 | 4.60% | 77.7 | 10.34 | 3 | 157 | 39 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 80.56% | 30.59% | 8055.86 | 1019.97 | 10.20% | 77.1 | 9.64 | 4 | 716 | 83 | ×8 (QUSDT) | 14 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 253.05 | -616.45 | 232, 7745.57 | 67, -3832.01 | 33.39 | -57.19 | 0.58 | 2844.56 (28.45%) | 1358.19 (13.58%) | AINUSDT |
| November 2026 | 327.40 | -523.63 | 198, 6182.19 | 62, -4013.55 | 31.22 | -64.73 | 0.48 | 1434.27 (14.34%) | 609.88 (6.10%) | EVAAUSDT |
| December 1–18 2026 | 263.91 | -438.54 | 122, 4105.14 | 35, -2131.49 | 33.65 | -60.90 | 0.55 | 1284.05 (12.84%) | 681.00 (6.81%) | POWERUSDT |
| all tune days | 327.40 | -616.45 | 552, 18032.90 | 164, -9977.04 | 32.67 | -60.84 | 0.54 | 7055.23 (70.55%) | 5198.57 (51.99%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 611 | 2.62 | 4.43 | 0.98 | 0.03 | none | 0.00 | 0.40 | 0.15 | 40.0 | 55596 | 70.4 | 128.10 | 4 |
| November 2026 | 522 | 3.64 | 7.93 | 0.38 | 0.24 | none | 0.00 | 0.50 | 0.15 | 40.0 | 32182 | 67.4 | 83.09 | 8 |
| December 1–18 2026 | 315 | 4.44 | 17.75 | 0.63 | 0.40 | none | 0.00 | 0.50 | 0.15 | 35.0 | 30893 | 63.9 | 125.31 | 3 |
| all tune days | 1448 | 3.38 | 8.63 | 0.69 | 0.05 | none | 0.00 | 0.50 | 0.15 | 40.0 | 118872 | 67.8 | 111.27 | 8 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 36.31 / 39.94 / 42.09; November 2026 21.36 / 23.56 / 27.37; December 1–18 2026 14.71 / 19.18 / 25.59; 

### `edge:218` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 25.24 · v2 mean score 29.87 · lowest block November 2026 (per-block m %/30 d: October 2026 38.36, November 2026 26.61, December 1–18 2026 34.28) · phases 4 · net per 1 000 $ mean open 129534 (guard 189319) · coins traded 80 · netted 0.9 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 40.68% | 39.37% | 4068.35 | 913.39 | 9.13% | 78.5 | 13.84 | 3 | 302 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 27.28% | 27.28% | 2727.88 | 760.12 | 7.60% | 75.8 | 7.92 | 4 | 260 | 38 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 19.13% | 31.89% | 1913.10 | 487.49 | 4.87% | 76.3 | 8.94 | 4 | 156 | 40 | ×7 (AVAAIUSDT) | 10 |
| all tune days | 79 | 10000 | 5000 | 87.09% | 33.07% | 8709.34 | 913.39 | 9.13% | 77.0 | 10.27 | 4 | 718 | 80 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 204.96 | -583.40 | 237, 7335.59 | 65, -3267.23 | 30.95 | -50.27 | 0.62 | 3158.41 (31.58%) | 1459.41 (14.59%) | AGTUSDT |
| November 2026 | 208.49 | -521.77 | 197, 5831.63 | 63, -3103.75 | 29.60 | -49.27 | 0.60 | 1968.47 (19.68%) | 1008.63 (10.09%) | PORTALUSDT |
| December 1–18 2026 | 330.84 | -447.69 | 119, 3967.00 | 37, -2053.90 | 33.34 | -55.51 | 0.60 | 1131.39 (11.31%) | 302.70 (3.03%) | POWERUSDT |
| all tune days | 330.84 | -583.40 | 553, 17134.22 | 165, -8424.88 | 30.98 | -51.06 | 0.61 | 7514.29 (75.14%) | 5650.24 (56.50%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 571 | 3.85 | 10.51 | 1.05 | 0.13 | none | 0.00 | 0.40 | 0.15 | 40.0 | 65533 | 62.1 | 142.50 | 3 |
| November 2026 | 499 | 4.01 | 6.96 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.20 | 40.0 | 40717 | 67.0 | 109.33 | 6 |
| December 1–18 2026 | 300 | 4.00 | 33.68 | 0.67 | 0.38 | none | 0.00 | 0.50 | 0.15 | 35.0 | 30032 | 63.7 | 127.54 | 8 |
| all tune days | 1370 | 3.94 | 14.49 | 0.58 | 0.14 | none | 0.00 | 0.50 | 0.20 | 40.0 | 135413 | 64.3 | 127.14 | 6 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 36.48 / 39.64 / 40.76; November 2026 24.74 / 26.61 / 27.46; December 1–18 2026 19.13 / 20.57 / 29.08; 

### `edge:219` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 22.93 · v2 mean score 31.31 · lowest block November 2026 (per-block m %/30 d: October 2026 39.30, November 2026 24.42, December 1–18 2026 37.62) · phases 4 · net per 1 000 $ mean open 124060 (guard 189319) · coins traded 80 · netted 1.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 42.07% | 40.72% | 4207.40 | 1015.19 | 10.15% | 78.8 | 13.43 | 3 | 302 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 24.24% | 24.24% | 2423.95 | 899.97 | 9.00% | 74.6 | 6.80 | 4 | 260 | 38 | ×8 (AKEUSDT) | 14 |
| December 1–18 2026 | 18 | 10000 | 5000 | 22.21% | 37.01% | 2220.84 | 606.37 | 6.06% | 78.0 | 9.69 | 3 | 159 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 88.52% | 33.62% | 8852.19 | 1015.19 | 10.15% | 77.1 | 9.87 | 4 | 721 | 80 | ×8 (QUSDT) | 14 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 203.32 | -528.87 | 238, 7700.89 | 64, -3493.49 | 32.36 | -54.59 | 0.59 | 3200.52 (32.01%) | 1494.42 (14.94%) | AGTUSDT |
| November 2026 | 209.38 | -516.16 | 194, 5983.63 | 66, -3559.68 | 30.84 | -53.93 | 0.57 | 1647.21 (16.47%) | 813.94 (8.14%) | PORTALUSDT |
| December 1–18 2026 | 332.93 | -493.75 | 124, 4388.07 | 35, -2167.23 | 35.39 | -61.92 | 0.57 | 1468.48 (14.68%) | 578.08 (5.78%) | POWERUSDT |
| all tune days | 332.93 | -528.87 | 556, 18072.59 | 165, -9220.40 | 32.50 | -55.88 | 0.58 | 7642.42 (76.42%) | 5726.48 (57.26%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 568 | 4.23 | 13.24 | 1.06 | 0.12 | none | 0.00 | 0.40 | 0.15 | 40.0 | 64116 | 65.6 | 148.15 | 3 |
| November 2026 | 506 | 4.35 | 8.76 | 0.79 | 4.95 | none | 0.00 | 0.40 | 0.20 | 40.0 | 33521 | 72.3 | 95.81 | 10 |
| December 1–18 2026 | 317 | 4.10 | 36.95 | 0.63 | 0.33 | none | 0.00 | 0.50 | 0.15 | 35.0 | 31953 | 69.5 | 140.12 | 3 |
| all tune days | 1391 | 4.24 | 17.96 | 0.86 | 1.50 | none | 0.00 | 0.50 | 0.20 | 40.0 | 128205 | 69.0 | 127.28 | 10 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 35.66 / 40.61 / 44.07; November 2026 24.04 / 24.42 / 27.03; December 1–18 2026 22.06 / 22.57 / 29.99; 

### `edge:220` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.50 · v2 mean score 23.26 · lowest block November 2026 (per-block m %/30 d: October 2026 30.01, November 2026 24.00, December 1–18 2026 27.38) · phases 4 · net per 1 000 $ mean open 186576 (guard 189319) · coins traded 81 · netted 0.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 30.10% | 29.13% | 3009.60 | 1147.74 | 11.48% | 79.6 | 8.04 | 3 | 304 | 43 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 21.97% | 21.97% | 2196.74 | 798.09 | 7.98% | 75.9 | 9.34 | 3 | 257 | 39 | ×8 (AKEUSDT) | 11 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.73% | 27.88% | 1672.54 | 531.37 | 5.31% | 75.8 | 8.68 | 3 | 161 | 39 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 68.79% | 26.12% | 6878.89 | 1147.74 | 11.48% | 77.4 | 8.53 | 3 | 722 | 83 | ×8 (QUSDT) | 11 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 261.33 | -936.79 | 242, 7222.55 | 62, -4212.94 | 29.85 | -67.95 | 0.44 | 1711.33 (17.11%) | 160.09 (1.60%) | QUSDT |
| November 2026 | 282.31 | -445.17 | 195, 5651.85 | 62, -3455.11 | 28.98 | -55.73 | 0.52 | 1427.06 (14.27%) | 389.18 (3.89%) | AGTUSDT |
| December 1–18 2026 | 244.72 | -442.60 | 122, 3560.81 | 39, -1888.27 | 29.19 | -48.42 | 0.60 | 1075.29 (10.75%) | 519.92 (5.20%) | POWERUSDT |
| all tune days | 282.31 | -936.79 | 559, 16435.21 | 163, -9556.33 | 29.40 | -58.63 | 0.50 | 5567.05 (55.67%) | 3745.32 (37.45%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 612 | 0.16 | 1.52 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.15 | 40.0 | 70641 | 42.6 | 98.35 | 4 |
| November 2026 | 517 | 0.58 | 3.27 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.15 | 40.0 | 53355 | 41.2 | 84.98 | 5 |
| December 1–18 2026 | 317 | 2.21 | 17.91 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 40977 | 40.8 | 105.52 | 4 |
| all tune days | 1446 | 0.76 | 6.06 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 40.0 | 165146 | 41.7 | 95.14 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 30.10 / 31.01 / 35.44; November 2026 21.97 / 24.00 / 25.96; December 1–18 2026 10.45 / 16.43 / 23.63; 

### `edge:221` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 22.57 · v2 mean score 26.66 · lowest block November 2026 (per-block m %/30 d: October 2026 33.19, November 2026 26.69, December 1–18 2026 27.84) · phases 4 · net per 1 000 $ mean open 190633 (guard 189319) · coins traded 80 · netted 0.3 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.93% | 31.86% | 3292.58 | 875.99 | 8.76% | 77.0 | 8.90 | 3 | 300 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 29.02% | 29.02% | 2902.11 | 598.15 | 5.98% | 81.1 | 12.85 | 3 | 249 | 38 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.89% | 26.48% | 1588.99 | 504.94 | 5.05% | 75.4 | 8.24 | 3 | 167 | 40 | ×7 (AVAAIUSDT) | 9 |
| all tune days | 79 | 10000 | 5000 | 77.84% | 29.56% | 7783.68 | 875.99 | 8.76% | 78.1 | 9.80 | 3 | 716 | 85 | ×9 (EVAAUSDT) | 9 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.95 | -807.98 | 231, 7129.23 | 69, -3836.65 | 30.86 | -55.60 | 0.56 | 1917.63 (19.18%) | 43.27 (0.43%) | AINUSDT |
| November 2026 | 160.51 | -443.30 | 202, 5261.04 | 47, -2358.93 | 26.04 | -50.19 | 0.52 | 2316.57 (23.17%) | 1253.18 (12.53%) | AGTUSDT |
| December 1–18 2026 | 275.12 | -265.16 | 126, 3443.07 | 41, -1854.08 | 27.33 | -45.22 | 0.60 | 963.65 (9.64%) | 164.84 (1.65%) | POWERUSDT |
| all tune days | 275.12 | -807.98 | 559, 15833.34 | 157, -8049.66 | 28.32 | -51.27 | 0.55 | 6444.48 (64.44%) | 4282.87 (42.83%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 613 | 0.65 | 8.62 | 0.98 | 0.14 | none | 0.00 | 0.40 | 0.15 | 40.0 | 79160 | 41.6 | 107.43 | 3 |
| November 2026 | 501 | 0.40 | 2.19 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 77545 | 37.4 | 115.85 | 5 |
| December 1–18 2026 | 327 | 1.53 | 11.73 | 1.22 | 1.41 | none | 0.00 | 0.50 | 0.15 | 35.0 | 36189 | 43.9 | 97.19 | 3 |
| all tune days | 1441 | 0.76 | 6.86 | 0.69 | 0.23 | none | 0.00 | 0.50 | 0.15 | 45.0 | 192009 | 40.5 | 108.03 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 30.22 / 34.30 / 37.39; November 2026 25.66 / 26.69 / 29.02; December 1–18 2026 12.39 / 16.71 / 25.46; 

### `edge:222` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 21.39 · v2 mean score 28.16 · lowest block November 2026 (per-block m %/30 d: October 2026 35.50, November 2026 24.25, December 1–18 2026 31.27) · phases 4 · net per 1 000 $ mean open 185071 (guard 189319) · coins traded 80 · netted 0.5 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 34.52% | 33.41% | 3451.88 | 835.98 | 8.36% | 76.6 | 9.73 | 4 | 295 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 28.02% | 28.02% | 2802.02 | 565.88 | 5.66% | 79.6 | 12.94 | 3 | 255 | 39 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 18.52% | 30.87% | 1852.37 | 363.18 | 3.63% | 77.0 | 9.89 | 3 | 165 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 81.06% | 30.78% | 8106.26 | 835.98 | 8.36% | 77.8 | 10.61 | 4 | 715 | 84 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.31 | -759.89 | 226, 7248.68 | 69, -3796.80 | 32.07 | -55.03 | 0.58 | 2079.43 (20.79%) | 201.54 (2.02%) | AINUSDT |
| November 2026 | 161.84 | -323.05 | 203, 5262.33 | 52, -2460.31 | 25.92 | -47.31 | 0.55 | 2259.92 (22.60%) | 1399.92 (14.00%) | PORTALUSDT |
| December 1–18 2026 | 275.94 | -264.67 | 127, 3602.94 | 38, -1750.58 | 28.37 | -46.07 | 0.62 | 1175.80 (11.76%) | 352.66 (3.53%) | POWERUSDT |
| all tune days | 275.94 | -759.89 | 556, 16113.95 | 159, -8007.69 | 28.98 | -50.36 | 0.58 | 6739.27 (67.39%) | 4575.77 (45.76%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 608 | 1.15 | 10.82 | 1.32 | 0.10 | none | 0.00 | 0.40 | 0.15 | 40.0 | 80615 | 42.8 | 113.55 | 3 |
| November 2026 | 517 | 0.39 | 2.27 | 1.16 | 7.02 | none | 0.00 | 0.40 | 0.10 | 40.0 | 69823 | 40.1 | 108.40 | 4 |
| December 1–18 2026 | 326 | 1.84 | 10.14 | 1.23 | 1.21 | none | 0.00 | 0.50 | 0.15 | 35.0 | 40654 | 45.6 | 113.64 | 2 |
| all tune days | 1451 | 1.03 | 7.71 | 1.24 | 2.75 | none | 0.00 | 0.50 | 0.15 | 40.0 | 191080 | 42.4 | 111.73 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.40 / 36.68 / 39.36; November 2026 22.30 / 24.25 / 28.02; December 1–18 2026 14.35 / 18.76 / 27.44; 

### `edge:223` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 14.99 · v2 mean score 22.08 · lowest block November 2026 (per-block m %/30 d: October 2026 32.68, November 2026 17.97, December 1–18 2026 29.64) · phases 4 · net per 1 000 $ mean open 306769 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 31.63% | 30.61% | 3162.91 | 822.04 | 8.22% | 78.5 | 10.93 | 4 | 288 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 17.70% | 17.70% | 1769.58 | 497.66 | 4.98% | 78.1 | 10.95 | 3 | 251 | 38 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.22% | 25.37% | 1521.93 | 261.06 | 2.61% | 71.3 | 11.40 | 3 | 167 | 40 | ×7 (AVAAIUSDT) | 2 |
| all tune days | 79 | 10000 | 5000 | 64.54% | 24.51% | 6454.41 | 822.04 | 8.22% | 76.6 | 10.80 | 4 | 706 | 84 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.09 | -822.04 | 226, 6015.88 | 62, -2852.98 | 26.62 | -46.02 | 0.58 | 2334.74 (23.35%) | 1023.27 (10.23%) | AINUSDT |
| November 2026 | 176.22 | -327.48 | 196, 4094.71 | 55, -2325.14 | 20.89 | -42.28 | 0.49 | 1352.93 (13.53%) | 626.61 (6.27%) | PORTALUSDT |
| December 1–18 2026 | 258.73 | -157.51 | 119, 2795.35 | 48, -1273.43 | 23.49 | -26.53 | 0.89 | 995.83 (9.96%) | 416.71 (4.17%) | POWERUSDT |
| all tune days | 258.73 | -822.04 | 541, 12905.95 | 165, -6451.55 | 23.86 | -39.10 | 0.61 | 5476.77 (54.77%) | 3736.27 (37.36%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 586 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 140084 | 22.6 | 107.95 | 3 |
| November 2026 | 495 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 81419 | 21.7 | 71.50 | 5 |
| December 1–18 2026 | 319 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 65919 | 23.1 | 95.42 | 1 |
| all tune days | 1400 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 288479 | 22.4 | 92.21 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.63 / 33.77 / 36.13; November 2026 16.78 / 17.97 / 22.75; December 1–18 2026 12.14 / 17.78 / 25.17; 

### `edge:224` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 18.49 · v2 mean score 24.53 · lowest block November 2026 (per-block m %/30 d: October 2026 31.19, November 2026 21.50, December 1–18 2026 30.17) · phases 4 · net per 1 000 $ mean open 313264 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 31.08% | 30.08% | 3108.30 | 792.28 | 7.92% | 78.1 | 9.32 | 4 | 306 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 21.93% | 21.93% | 2193.06 | 404.31 | 4.04% | 79.0 | 12.25 | 3 | 252 | 38 | ×9 (EVAAUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.52% | 25.87% | 1552.18 | 341.26 | 3.41% | 71.6 | 9.30 | 3 | 169 | 40 | ×7 (AVAAIUSDT) | 7 |
| all tune days | 79 | 10000 | 5000 | 68.54% | 26.03% | 6853.54 | 792.28 | 7.92% | 76.9 | 9.89 | 4 | 727 | 85 | ×9 (EVAAUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 163.80 | -728.98 | 239, 6349.88 | 67, -3241.58 | 26.57 | -48.38 | 0.55 | 1988.97 (19.89%) | 564.90 (5.65%) | AINUSDT |
| November 2026 | 176.22 | -312.53 | 199, 4358.23 | 53, -2165.17 | 21.90 | -40.85 | 0.54 | 1741.44 (17.41%) | 880.18 (8.80%) | AGTUSDT |
| December 1–18 2026 | 259.55 | -255.35 | 121, 2984.74 | 48, -1432.56 | 24.67 | -29.84 | 0.83 | 1008.40 (10.08%) | 367.08 (3.67%) | POWERUSDT |
| all tune days | 259.55 | -728.98 | 559, 13692.85 | 168, -6839.31 | 24.50 | -40.71 | 0.60 | 5766.08 (57.66%) | 3776.92 (37.77%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 619 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 127143 | 24.4 | 100.43 | 4 |
| November 2026 | 505 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 97970 | 22.4 | 86.85 | 2 |
| December 1–18 2026 | 329 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 63317 | 24.5 | 94.36 | 6 |
| all tune days | 1453 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 289430 | 23.7 | 94.34 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.02 / 32.23 / 42.47; November 2026 19.80 / 21.50 / 25.83; December 1–18 2026 12.27 / 18.10 / 22.53; 

### `edge:225` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 21.16 · v2 mean score 27.12 · lowest block November 2026 (per-block m %/30 d: October 2026 34.09, November 2026 23.87, December 1–18 2026 30.88) · phases 4 · net per 1 000 $ mean open 322222 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.54% | 31.49% | 3253.67 | 744.98 | 7.45% | 78.5 | 10.03 | 4 | 302 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 24.72% | 24.72% | 2472.22 | 438.96 | 4.39% | 80.2 | 12.63 | 3 | 262 | 39 | ×8 (AKEUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.12% | 28.53% | 1712.00 | 298.02 | 2.98% | 75.4 | 10.55 | 2 | 167 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 74.38% | 28.25% | 7437.90 | 744.98 | 7.45% | 78.4 | 10.80 | 4 | 731 | 84 | ×8 (QUSDT) | 6 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 164.88 | -689.42 | 237, 6378.89 | 65, -3125.22 | 26.92 | -48.08 | 0.56 | 2133.51 (21.34%) | 673.97 (6.74%) | AINUSDT |
| November 2026 | 176.22 | -297.59 | 210, 4593.74 | 52, -2121.52 | 21.87 | -40.80 | 0.54 | 2023.48 (20.23%) | 1144.09 (11.44%) | PORTALUSDT |
| December 1–18 2026 | 260.37 | -254.86 | 126, 3113.56 | 41, -1401.56 | 24.71 | -34.18 | 0.72 | 1124.37 (11.24%) | 502.63 (5.03%) | POWERUSDT |
| all tune days | 260.37 | -689.42 | 573, 14086.20 | 158, -6648.30 | 24.58 | -42.08 | 0.58 | 6346.53 (63.47%) | 4311.35 (43.11%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 614 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 131618 | 24.7 | 105.98 | 4 |
| November 2026 | 523 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 106514 | 23.2 | 94.54 | 2 |
| December 1–18 2026 | 328 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 67847 | 25.2 | 104.39 | 2 |
| all tune days | 1465 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 306543 | 24.3 | 101.54 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.54 / 35.23 / 43.98; November 2026 20.95 / 23.87 / 26.37; December 1–18 2026 13.17 / 18.53 / 23.60; 

### `edge:226` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.25 · v2 mean score 25.78 · lowest block November 2026 (per-block m %/30 d: October 2026 36.28, November 2026 23.89, December 1–18 2026 29.71) · phases 4 · net per 1 000 $ mean open 307823 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 37.33% | 36.13% | 3733.10 | 598.93 | 5.99% | 78.4 | 13.88 | 3 | 287 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4500 | 23.19% | 23.19% | 2319.29 | 433.57 | 4.34% | 78.8 | 13.61 | 3 | 250 | 38 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.25% | 27.08% | 1625.02 | 288.72 | 2.89% | 74.7 | 11.85 | 3 | 166 | 40 | ×7 (AVAAIUSDT) | 2 |
| all tune days | 79 | 10000 | 5000 | 76.77% | 29.15% | 7677.41 | 598.93 | 5.99% | 77.7 | 13.15 | 3 | 703 | 84 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 170.30 | -598.93 | 225, 6266.95 | 62, -2533.85 | 27.85 | -40.87 | 0.68 | 2635.13 (26.35%) | 1263.80 (12.64%) | QUSDT |
| November 2026 | 177.33 | -284.51 | 197, 4406.25 | 53, -2086.96 | 22.37 | -39.38 | 0.57 | 1845.02 (18.45%) | 1006.05 (10.06%) | AGTUSDT |
| December 1–18 2026 | 251.63 | -161.58 | 124, 2888.88 | 42, -1263.86 | 23.30 | -30.09 | 0.77 | 1082.17 (10.82%) | 507.53 (5.08%) | POWERUSDT |
| all tune days | 251.63 | -598.93 | 546, 13562.09 | 157, -5884.67 | 24.84 | -37.48 | 0.66 | 6529.18 (65.29%) | 4598.58 (45.99%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 585 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 148708 | 25.1 | 127.63 | 2 |
| November 2026 | 493 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 95479 | 24.3 | 94.09 | 5 |
| December 1–18 2026 | 318 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 63132 | 25.7 | 102.20 | 1 |
| all tune days | 1396 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 307834 | 24.9 | 109.99 | 5 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 35.59 / 37.49 / 38.72; November 2026 21.61 / 23.89 / 27.79; December 1–18 2026 11.10 / 17.82 / 21.87; 

### `edge:227` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 16.51 · v2 mean score 23.74 · lowest block November 2026 (per-block m %/30 d: October 2026 30.05, November 2026 19.52, December 1–18 2026 31.68) · phases 4 · net per 1 000 $ mean open 329355 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 30.18% | 29.20% | 3017.68 | 851.34 | 8.51% | 77.1 | 8.81 | 3 | 306 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 19.20% | 19.20% | 1919.69 | 442.31 | 4.42% | 79.1 | 11.30 | 3 | 253 | 38 | ×9 (EVAAUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.10% | 26.84% | 1610.26 | 307.98 | 3.08% | 74.0 | 10.74 | 3 | 169 | 40 | ×7 (AVAAIUSDT) | 7 |
| all tune days | 79 | 10000 | 5000 | 65.48% | 24.86% | 6547.62 | 851.34 | 8.51% | 77.1 | 9.59 | 3 | 728 | 85 | ×9 (EVAAUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.17 | -735.87 | 236, 6214.90 | 70, -3197.22 | 26.33 | -45.67 | 0.58 | 1957.12 (19.57%) | 564.37 (5.64%) | AINUSDT |
| November 2026 | 175.55 | -325.61 | 200, 4227.30 | 53, -2307.61 | 21.14 | -43.54 | 0.49 | 1481.51 (14.82%) | 750.95 (7.51%) | PORTALUSDT |
| December 1–18 2026 | 247.80 | -265.90 | 125, 2962.04 | 44, -1351.78 | 23.70 | -30.72 | 0.77 | 966.81 (9.67%) | 370.19 (3.70%) | POWERUSDT |
| all tune days | 247.80 | -735.87 | 561, 13404.24 | 167, -6856.61 | 23.89 | -41.06 | 0.58 | 5492.90 (54.93%) | 3631.85 (36.32%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 619 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 135007 | 22.4 | 97.50 | 4 |
| November 2026 | 507 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 90594 | 21.2 | 75.73 | 2 |
| December 1–18 2026 | 329 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 71611 | 22.5 | 97.89 | 6 |
| all tune days | 1455 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 298415 | 21.9 | 90.00 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 30.18 / 31.05 / 41.23; November 2026 18.61 / 19.52 / 24.64; December 1–18 2026 12.19 / 19.01 / 23.89; 

### `edge:228` — cell of stage edge (, base r2:300:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 14.93 · v2 mean score 22.89 · lowest block November 2026 (per-block m %/30 d: October 2026 31.29, November 2026 19.71, December 1–18 2026 29.64) · phases 4 · net per 1 000 $ mean open 357776 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 28.13% | 27.22% | 2813.07 | 976.64 | 9.77% | 76.1 | 7.87 | 4 | 305 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 18.48% | 18.48% | 1848.19 | 509.78 | 5.10% | 77.2 | 9.71 | 5 | 263 | 39 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.44% | 27.41% | 1644.47 | 266.14 | 2.66% | 73.1 | 11.43 | 2 | 167 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 63.06% | 23.95% | 6305.73 | 976.64 | 9.77% | 75.8 | 8.89 | 5 | 735 | 84 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 131.84 | -885.84 | 232, 6163.05 | 73, -3349.98 | 26.56 | -45.89 | 0.58 | 1834.93 (18.35%) | 448.35 (4.48%) | AINUSDT |
| November 2026 | 170.24 | -338.69 | 203, 4134.87 | 60, -2286.68 | 20.37 | -38.11 | 0.53 | 1454.37 (14.54%) | 754.80 (7.55%) | PORTALUSDT |
| December 1–18 2026 | 245.34 | -266.14 | 122, 2913.91 | 45, -1269.44 | 23.88 | -28.21 | 0.85 | 1024.56 (10.25%) | 468.87 (4.69%) | POWERUSDT |
| all tune days | 245.34 | -885.84 | 557, 13211.83 | 178, -6906.10 | 23.72 | -38.80 | 0.61 | 5347.41 (53.47%) | 3508.13 (35.08%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 617 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 146468 | 19.2 | 91.19 | 4 |
| November 2026 | 525 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 97837 | 18.9 | 70.41 | 4 |
| December 1–18 2026 | 328 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 81937 | 20.1 | 100.27 | 3 |
| all tune days | 1470 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 327009 | 19.3 | 85.79 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 28.13 / 32.34 / 38.00; November 2026 14.63 / 19.71 / 24.21; December 1–18 2026 10.17 / 17.78 / 23.04; 

### `edge:229` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 18.90 · v2 mean score 26.64 · lowest block November 2026 (per-block m %/30 d: October 2026 39.41, November 2026 22.85, December 1–18 2026 29.72) · phases 4 · net per 1 000 $ mean open 130393 (guard 189319) · coins traded 80 · netted 0.4 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 41.34% | 40.00% | 4133.75 | 829.54 | 8.30% | 78.2 | 12.09 | 3 | 289 | 43 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 5000 | 19.10% | 19.10% | 1910.21 | 1039.53 | 10.40% | 75.6 | 6.15 | 4 | 246 | 39 | ×8 (AKEUSDT) | 15 |
| December 1–18 2026 | 18 | 10000 | 5000 | 18.03% | 30.04% | 1802.50 | 469.89 | 4.70% | 77.6 | 9.91 | 3 | 152 | 38 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 78.46% | 29.80% | 7846.46 | 1039.53 | 10.40% | 77.1 | 9.40 | 4 | 687 | 82 | ×8 (QUSDT) | 15 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 253.05 | -616.45 | 226, 7649.73 | 63, -3515.98 | 33.85 | -55.81 | 0.61 | 2871.03 (28.71%) | 1343.76 (13.44%) | QUSDT |
| November 2026 | 327.40 | -523.63 | 186, 5888.83 | 60, -3978.63 | 31.66 | -66.31 | 0.48 | 1261.66 (12.62%) | 502.29 (5.02%) | EVAAUSDT |
| December 1–18 2026 | 263.91 | -438.54 | 118, 3946.45 | 34, -2143.95 | 33.44 | -63.06 | 0.53 | 1122.74 (11.23%) | 565.61 (5.66%) | POWERUSDT |
| all tune days | 327.40 | -616.45 | 530, 17485.02 | 157, -9638.56 | 32.99 | -61.39 | 0.54 | 6588.56 (65.89%) | 4851.54 (48.52%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 588 | 2.55 | 4.04 | 0.68 | 0.85 | none | 0.00 | 0.40 | 0.15 | 40.0 | 60700 | 68.1 | 140.60 | 4 |
| November 2026 | 503 | 3.78 | 9.00 | 0.40 | 0.27 | none | 0.00 | 0.50 | 0.15 | 40.0 | 28969 | 65.9 | 75.95 | 9 |
| December 1–18 2026 | 307 | 4.56 | 19.43 | 0.65 | 0.42 | none | 0.00 | 0.50 | 0.15 | 35.0 | 28421 | 63.4 | 117.43 | 3 |
| all tune days | 1398 | 3.43 | 8.78 | 0.57 | 0.48 | none | 0.00 | 0.50 | 0.15 | 40.0 | 118501 | 66.2 | 112.25 | 9 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 37.25 / 40.72 / 41.34; November 2026 19.10 / 22.85 / 26.05; December 1–18 2026 13.08 / 17.83 / 23.53; 

### `edge:230` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 23.74 · v2 mean score 29.51 · lowest block November 2026 (per-block m %/30 d: October 2026 37.90, November 2026 25.45, December 1–18 2026 31.76) · phases 4 · net per 1 000 $ mean open 129802 (guard 189319) · coins traded 79 · netted 0.7 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 39.77% | 38.48% | 3976.73 | 912.67 | 9.13% | 78.5 | 13.42 | 3 | 284 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 26.25% | 26.25% | 2624.79 | 760.12 | 7.60% | 76.2 | 7.61 | 4 | 244 | 38 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.18% | 28.63% | 1718.08 | 482.52 | 4.83% | 75.7 | 8.70 | 4 | 148 | 39 | ×7 (AVAAIUSDT) | 10 |
| all tune days | 79 | 10000 | 5000 | 83.20% | 31.59% | 8319.61 | 912.67 | 9.13% | 77.1 | 9.97 | 4 | 676 | 79 | ×8 (QUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 204.96 | -583.40 | 223, 7112.93 | 61, -3136.19 | 31.90 | -51.41 | 0.62 | 3091.38 (30.91%) | 1404.47 (14.04%) | AINUSDT |
| November 2026 | 208.49 | -521.77 | 186, 5591.08 | 58, -2966.29 | 30.06 | -51.14 | 0.59 | 1909.73 (19.10%) | 894.93 (8.95%) | PORTALUSDT |
| December 1–18 2026 | 330.84 | -447.69 | 112, 3767.13 | 36, -2049.05 | 33.64 | -56.92 | 0.59 | 1018.65 (10.19%) | 241.07 (2.41%) | POWERUSDT |
| all tune days | 330.84 | -583.40 | 521, 16471.14 | 155, -8151.53 | 31.61 | -52.59 | 0.60 | 7137.46 (71.37%) | 5340.43 (53.40%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 541 | 4.07 | 10.75 | 0.74 | 0.45 | none | 0.00 | 0.40 | 0.15 | 40.0 | 65671 | 60.6 | 147.01 | 3 |
| November 2026 | 474 | 4.22 | 7.23 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.20 | 40.0 | 40370 | 65.0 | 110.75 | 6 |
| December 1–18 2026 | 288 | 4.17 | 37.51 | 0.69 | 0.42 | none | 0.00 | 0.50 | 0.15 | 35.0 | 27401 | 62.7 | 119.31 | 8 |
| all tune days | 1303 | 4.14 | 15.16 | 0.46 | 0.13 | none | 0.00 | 0.50 | 0.20 | 40.0 | 132606 | 62.7 | 127.70 | 6 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 37.90 / 39.16 / 45.75; November 2026 24.10 / 25.45 / 27.52; December 1–18 2026 17.18 / 19.06 / 26.84; 

### `edge:231` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 21.31 · v2 mean score 30.86 · lowest block November 2026 (per-block m %/30 d: October 2026 39.25, November 2026 23.99, December 1–18 2026 35.04) · phases 4 · net per 1 000 $ mean open 125594 (guard 189319) · coins traded 79 · netted 0.8 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 41.98% | 40.63% | 4198.47 | 1014.46 | 10.14% | 78.7 | 13.27 | 3 | 286 | 44 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 23.35% | 23.35% | 2335.25 | 903.91 | 9.04% | 75.3 | 6.50 | 3 | 243 | 38 | ×8 (AKEUSDT) | 14 |
| December 1–18 2026 | 18 | 10000 | 5000 | 20.22% | 33.71% | 2022.32 | 600.98 | 6.01% | 77.3 | 9.40 | 3 | 150 | 39 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 85.56% | 32.49% | 8556.04 | 1014.46 | 10.14% | 77.2 | 9.64 | 3 | 679 | 79 | ×8 (QUSDT) | 14 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 203.32 | -528.87 | 225, 7502.25 | 61, -3303.79 | 33.34 | -54.16 | 0.62 | 3257.63 (32.58%) | 1461.00 (14.61%) | AGTUSDT |
| November 2026 | 209.38 | -516.16 | 183, 5718.71 | 60, -3383.45 | 31.25 | -56.39 | 0.55 | 1603.66 (16.04%) | 694.34 (6.94%) | PORTALUSDT |
| December 1–18 2026 | 332.93 | -493.75 | 116, 4184.28 | 34, -2161.96 | 36.07 | -63.59 | 0.57 | 1351.52 (13.52%) | 509.12 (5.09%) | POWERUSDT |
| all tune days | 332.93 | -528.87 | 524, 17405.24 | 155, -8849.20 | 33.22 | -57.09 | 0.58 | 7461.16 (74.61%) | 5542.50 (55.42%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 539 | 4.27 | 12.86 | 0.74 | 0.42 | none | 0.00 | 0.40 | 0.15 | 40.0 | 65761 | 63.8 | 155.79 | 4 |
| November 2026 | 477 | 4.61 | 9.09 | 0.42 | 5.71 | none | 0.00 | 0.40 | 0.20 | 40.0 | 33415 | 69.9 | 97.91 | 10 |
| December 1–18 2026 | 304 | 4.28 | 40.58 | 0.66 | 0.36 | none | 0.00 | 0.50 | 0.15 | 35.0 | 29564 | 68.4 | 133.05 | 3 |
| all tune days | 1320 | 4.39 | 18.38 | 0.61 | 1.44 | none | 0.00 | 0.50 | 0.20 | 40.0 | 127364 | 67.2 | 129.64 | 10 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 37.00 / 40.56 / 47.99; November 2026 22.08 / 23.99 / 27.43; December 1–18 2026 20.22 / 21.03 / 27.75; 

### `edge:232` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 17.37 · v2 mean score 22.58 · lowest block November 2026 (per-block m %/30 d: October 2026 30.25, November 2026 22.69, December 1–18 2026 25.41) · phases 4 · net per 1 000 $ mean open 183678 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.94% | 31.88% | 3293.93 | 1138.85 | 11.39% | 80.6 | 8.45 | 3 | 294 | 43 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 20.09% | 20.09% | 2009.36 | 800.11 | 8.00% | 75.3 | 8.72 | 3 | 243 | 39 | ×8 (AKEUSDT) | 12 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.29% | 25.48% | 1529.00 | 541.40 | 5.41% | 75.6 | 8.10 | 3 | 156 | 38 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 68.32% | 25.95% | 6832.29 | 1138.85 | 11.39% | 77.6 | 8.34 | 3 | 693 | 82 | ×8 (QUSDT) | 12 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 261.33 | -936.79 | 237, 7150.14 | 57, -3856.22 | 30.17 | -67.65 | 0.45 | 1796.90 (17.97%) | 239.47 (2.39%) | QUSDT |
| November 2026 | 282.31 | -445.17 | 183, 5390.91 | 60, -3381.54 | 29.46 | -56.36 | 0.52 | 1326.98 (13.27%) | 379.68 (3.80%) | AGTUSDT |
| December 1–18 2026 | 244.72 | -442.60 | 118, 3447.68 | 38, -1918.68 | 29.22 | -50.49 | 0.58 | 945.36 (9.45%) | 476.76 (4.77%) | POWERUSDT |
| all tune days | 282.31 | -936.79 | 538, 15988.74 | 155, -9156.44 | 29.72 | -59.07 | 0.50 | 5321.70 (53.22%) | 3634.39 (36.34%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 591 | 0.17 | 1.38 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.15 | 40.0 | 81257 | 40.5 | 111.47 | 4 |
| November 2026 | 495 | 0.61 | 3.57 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.15 | 40.0 | 50190 | 40.0 | 81.19 | 6 |
| December 1–18 2026 | 309 | 2.27 | 19.59 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 35.0 | 37727 | 40.5 | 98.96 | 4 |
| all tune days | 1395 | 0.79 | 6.10 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.15 | 40.0 | 169349 | 40.3 | 97.95 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 29.37 / 31.26 / 35.32; November 2026 20.09 / 22.69 / 25.36; December 1–18 2026 9.32 / 15.25 / 22.12; 

### `edge:233` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.90 · v2 mean score 25.80 · lowest block November 2026 (per-block m %/30 d: October 2026 32.27, November 2026 25.59, December 1–18 2026 25.92) · phases 4 · net per 1 000 $ mean open 188344 (guard 189319) · coins traded 79 · netted 0.2 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.01% | 30.97% | 3200.74 | 853.74 | 8.54% | 76.0 | 8.71 | 3 | 287 | 43 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 27.56% | 27.56% | 2756.44 | 596.81 | 5.97% | 81.9 | 12.36 | 3 | 232 | 36 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.91% | 24.84% | 1490.54 | 536.01 | 5.36% | 74.5 | 8.02 | 3 | 161 | 40 | ×7 (AVAAIUSDT) | 9 |
| all tune days | 79 | 10000 | 5000 | 74.48% | 28.28% | 7447.72 | 853.74 | 8.54% | 77.6 | 9.52 | 3 | 680 | 83 | ×9 (EVAAUSDT) | 9 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.95 | -807.98 | 218, 6965.35 | 69, -3764.61 | 31.95 | -54.56 | 0.59 | 1852.58 (18.53%) | -25.20 (-0.25%) | AINUSDT |
| November 2026 | 160.51 | -443.30 | 190, 5016.52 | 42, -2260.07 | 26.40 | -53.81 | 0.49 | 2216.01 (22.16%) | 1192.02 (11.92%) | EVAAUSDT |
| December 1–18 2026 | 275.12 | -265.16 | 120, 3332.92 | 41, -1842.38 | 27.77 | -44.94 | 0.62 | 919.89 (9.20%) | 133.76 (1.34%) | POWERUSDT |
| all tune days | 275.12 | -807.98 | 528, 15314.79 | 152, -7867.06 | 29.01 | -51.76 | 0.56 | 6107.75 (61.08%) | 3974.78 (39.75%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 584 | 0.68 | 8.87 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.15 | 40.0 | 79170 | 40.4 | 109.61 | 3 |
| November 2026 | 474 | 0.42 | 2.31 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 76141 | 36.2 | 116.31 | 5 |
| December 1–18 2026 | 319 | 1.57 | 12.50 | 1.25 | 1.50 | none | 0.00 | 0.50 | 0.15 | 35.0 | 34150 | 43.6 | 93.45 | 3 |
| all tune days | 1377 | 0.80 | 7.17 | 0.29 | 0.30 | none | 0.00 | 0.50 | 0.15 | 45.0 | 188278 | 39.6 | 108.17 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 27.88 / 33.35 / 40.11; November 2026 23.79 / 25.59 / 27.56; December 1–18 2026 10.89 / 15.55 / 23.83; 

### `edge:234` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 20.17 · v2 mean score 26.95 · lowest block November 2026 (per-block m %/30 d: October 2026 34.91, November 2026 23.44, December 1–18 2026 29.40) · phases 4 · net per 1 000 $ mean open 185100 (guard 189319) · coins traded 79 · netted 0.3 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/FAIL/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 33.54% | 32.46% | 3353.86 | 802.30 | 8.02% | 76.2 | 9.43 | 3 | 281 | 43 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 26.79% | 26.79% | 2679.36 | 564.55 | 5.65% | 80.0 | 12.28 | 3 | 240 | 38 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.54% | 29.23% | 1754.07 | 373.05 | 3.73% | 76.1 | 9.75 | 3 | 159 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 77.87% | 29.57% | 7787.29 | 802.30 | 8.02% | 77.5 | 10.26 | 3 | 680 | 83 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.31 | -759.89 | 214, 7064.19 | 67, -3710.33 | 33.01 | -55.38 | 0.60 | 2004.84 (20.05%) | 123.64 (1.24%) | AINUSDT |
| November 2026 | 161.84 | -323.05 | 192, 5042.47 | 48, -2363.10 | 26.26 | -49.23 | 0.53 | 2179.89 (21.80%) | 1307.12 (13.07%) | EVAAUSDT |
| December 1–18 2026 | 275.94 | -264.67 | 121, 3492.95 | 38, -1738.88 | 28.87 | -45.76 | 0.63 | 1132.62 (11.33%) | 322.16 (3.22%) | POWERUSDT |
| all tune days | 275.94 | -759.89 | 527, 15599.61 | 153, -7812.31 | 29.60 | -51.06 | 0.58 | 6419.52 (64.20%) | 4281.27 (42.81%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 578 | 1.21 | 11.13 | 0.35 | 0.24 | none | 0.00 | 0.40 | 0.15 | 40.0 | 80802 | 41.5 | 116.05 | 3 |
| November 2026 | 491 | 0.41 | 2.37 | 0.81 | 6.91 | none | 0.00 | 0.40 | 0.10 | 40.0 | 68799 | 38.9 | 109.14 | 4 |
| December 1–18 2026 | 318 | 1.89 | 10.71 | 1.26 | 1.28 | none | 0.00 | 0.50 | 0.15 | 35.0 | 38719 | 45.3 | 110.32 | 1 |
| all tune days | 1387 | 1.08 | 8.02 | 0.72 | 2.77 | none | 0.00 | 0.50 | 0.15 | 40.0 | 188103 | 41.4 | 112.29 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 28.98 / 36.07 / 41.06; November 2026 20.26 / 23.44 / 26.79; December 1–18 2026 12.71 / 17.64 / 25.87; 

### `edge:235` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 12.98 · v2 mean score 20.38 · lowest block November 2026 (per-block m %/30 d: October 2026 30.36, November 2026 16.40, December 1–18 2026 28.08) · phases 4 · net per 1 000 $ mean open 293514 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 29.51% | 28.55% | 2950.56 | 822.04 | 8.22% | 77.9 | 10.29 | 4 | 276 | 42 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 17.22% | 17.22% | 1721.88 | 496.34 | 4.96% | 78.8 | 10.10 | 3 | 236 | 36 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.50% | 24.17% | 1450.36 | 254.12 | 2.54% | 70.0 | 11.27 | 3 | 160 | 40 | ×7 (AVAAIUSDT) | 2 |
| all tune days | 79 | 10000 | 5000 | 61.23% | 23.25% | 6122.80 | 822.04 | 8.22% | 76.3 | 10.28 | 4 | 672 | 82 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 161.09 | -822.04 | 215, 5773.96 | 61, -2823.40 | 26.86 | -46.29 | 0.58 | 2146.13 (21.46%) | 843.59 (8.44%) | AINUSDT |
| November 2026 | 176.22 | -327.48 | 186, 3895.77 | 50, -2173.89 | 20.94 | -43.48 | 0.48 | 1338.12 (13.38%) | 640.98 (6.41%) | BULLAUSDT |
| December 1–18 2026 | 258.73 | -157.51 | 112, 2707.19 | 48, -1256.83 | 24.17 | -26.18 | 0.92 | 955.38 (9.55%) | 383.24 (3.83%) | POWERUSDT |
| all tune days | 258.73 | -822.04 | 513, 12376.92 | 159, -6254.12 | 24.13 | -39.33 | 0.61 | 5204.94 (52.05%) | 3526.14 (35.26%) | BULLAUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 562 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 134871 | 21.9 | 105.00 | 4 |
| November 2026 | 471 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 82366 | 20.9 | 73.12 | 5 |
| December 1–18 2026 | 311 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 63350 | 22.9 | 93.27 | 1 |
| all tune days | 1344 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 281640 | 21.7 | 91.11 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 29.51 / 31.38 / 35.64; November 2026 14.48 / 16.40 / 21.31; December 1–18 2026 11.29 / 16.85 / 24.22; 

### `edge:236` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 15.54 · v2 mean score 23.32 · lowest block November 2026 (per-block m %/30 d: October 2026 30.73, November 2026 19.27, December 1–18 2026 28.41) · phases 4 · net per 1 000 $ mean open 309321 (guard 189319) · coins traded 79 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 31.39% | 30.38% | 3138.85 | 792.28 | 7.92% | 77.7 | 9.73 | 4 | 291 | 43 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 20.30% | 20.30% | 2029.75 | 402.99 | 4.03% | 79.1 | 11.13 | 3 | 235 | 36 | ×9 (EVAAUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.70% | 24.50% | 1470.04 | 372.48 | 3.72% | 70.4 | 9.07 | 3 | 162 | 40 | ×7 (AVAAIUSDT) | 8 |
| all tune days | 79 | 10000 | 5000 | 66.39% | 25.21% | 6638.63 | 792.28 | 7.92% | 76.5 | 9.79 | 4 | 688 | 83 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 163.80 | -728.98 | 226, 6084.72 | 65, -2945.87 | 26.92 | -45.32 | 0.59 | 2053.83 (20.54%) | 622.70 (6.23%) | AINUSDT |
| November 2026 | 176.22 | -312.53 | 186, 4071.20 | 49, -2041.45 | 21.89 | -41.66 | 0.53 | 1624.69 (16.25%) | 846.16 (8.46%) | BULLAUSDT |
| December 1–18 2026 | 259.55 | -255.35 | 114, 2885.98 | 48, -1415.94 | 25.32 | -29.50 | 0.86 | 960.50 (9.61%) | 326.88 (3.27%) | POWERUSDT |
| all tune days | 259.55 | -728.98 | 526, 13041.90 | 162, -6403.26 | 24.79 | -39.53 | 0.63 | 5584.17 (55.84%) | 3684.28 (36.84%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 589 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 133636 | 23.5 | 106.58 | 4 |
| November 2026 | 478 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 93859 | 21.6 | 84.93 | 2 |
| December 1–18 2026 | 320 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 60512 | 24.3 | 91.88 | 2 |
| all tune days | 1387 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 289085 | 23.0 | 95.73 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 30.89 / 31.76 / 42.54; November 2026 17.00 / 19.27 / 24.45; December 1–18 2026 11.03 / 17.05 / 21.40; 

### `edge:237` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=57.14285714285714;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 17.41 · v2 mean score 25.52 · lowest block November 2026 (per-block m %/30 d: October 2026 33.63, November 2026 21.18, December 1–18 2026 29.12) · phases 4 · net per 1 000 $ mean open 319695 (guard 189319) · coins traded 79 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.99% | 31.93% | 3299.06 | 744.98 | 7.45% | 78.3 | 10.48 | 4 | 286 | 43 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4000 | 23.13% | 23.13% | 2312.56 | 437.64 | 4.38% | 80.5 | 11.61 | 3 | 246 | 38 | ×8 (AKEUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.29% | 27.15% | 1629.21 | 291.07 | 2.91% | 74.4 | 10.36 | 2 | 160 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 72.41% | 27.50% | 7240.83 | 744.98 | 7.45% | 78.2 | 10.72 | 4 | 692 | 83 | ×8 (QUSDT) | 5 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 164.88 | -689.42 | 224, 6110.74 | 62, -2811.68 | 27.28 | -45.35 | 0.60 | 2203.21 (22.03%) | 736.65 (7.37%) | AINUSDT |
| November 2026 | 176.22 | -297.59 | 198, 4315.46 | 48, -2002.90 | 21.80 | -41.73 | 0.52 | 1874.62 (18.75%) | 1063.50 (10.64%) | EVAAUSDT |
| December 1–18 2026 | 260.37 | -254.86 | 119, 3014.17 | 41, -1384.97 | 25.33 | -33.78 | 0.75 | 1076.75 (10.77%) | 462.71 (4.63%) | POWERUSDT |
| all tune days | 260.37 | -689.42 | 541, 13440.37 | 151, -6199.54 | 24.84 | -41.06 | 0.61 | 6172.45 (61.72%) | 4210.96 (42.11%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 583 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 139475 | 23.7 | 113.18 | 3 |
| November 2026 | 497 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 102944 | 22.5 | 93.06 | 2 |
| December 1–18 2026 | 319 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 65136 | 25.0 | 102.14 | 4 |
| all tune days | 1399 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 307971 | 23.5 | 103.51 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.89 / 34.75 / 43.74; November 2026 17.26 / 21.18 / 24.80; December 1–18 2026 11.74 / 17.47 / 22.34; 

### `edge:238` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 17.04 · v2 mean score 23.98 · lowest block November 2026 (per-block m %/30 d: October 2026 34.42, November 2026 21.80, December 1–18 2026 27.98) · phases 4 · net per 1 000 $ mean open 297944 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 35.53% | 34.39% | 3553.49 | 598.93 | 5.99% | 77.5 | 13.33 | 3 | 276 | 42 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 21.76% | 21.76% | 2176.08 | 432.25 | 4.32% | 79.1 | 12.45 | 3 | 235 | 36 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.55% | 25.92% | 1555.16 | 281.73 | 2.82% | 74.4 | 11.77 | 3 | 160 | 40 | ×7 (AVAAIUSDT) | 2 |
| all tune days | 79 | 10000 | 5000 | 72.85% | 27.66% | 7284.73 | 598.93 | 5.99% | 77.3 | 12.57 | 3 | 671 | 82 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 170.30 | -598.93 | 214, 6063.86 | 62, -2510.37 | 28.34 | -40.49 | 0.70 | 2454.75 (24.55%) | 1101.80 (11.02%) | QUSDT |
| November 2026 | 177.33 | -284.51 | 186, 4161.93 | 49, -1985.84 | 22.38 | -40.53 | 0.55 | 1754.54 (17.55%) | 946.24 (9.46%) | EVAAUSDT |
| December 1–18 2026 | 251.63 | -161.58 | 119, 2805.89 | 41, -1250.73 | 23.58 | -30.51 | 0.77 | 1049.53 (10.50%) | 484.02 (4.84%) | POWERUSDT |
| all tune days | 251.63 | -598.93 | 519, 13031.68 | 152, -5746.94 | 25.11 | -37.81 | 0.66 | 6135.73 (61.36%) | 4372.72 (43.73%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 562 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 145383 | 24.4 | 126.46 | 3 |
| November 2026 | 469 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 92266 | 23.6 | 92.80 | 5 |
| December 1–18 2026 | 311 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 60847 | 25.6 | 100.01 | 1 |
| all tune days | 1342 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 298911 | 24.4 | 108.57 | 5 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.38 / 35.56 / 38.19; November 2026 18.99 / 21.80 / 26.31; December 1–18 2026 10.07 / 16.79 / 20.63; 

### `edge:239` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 14.03 · v2 mean score 22.67 · lowest block November 2026 (per-block m %/30 d: October 2026 29.60, November 2026 17.77, December 1–18 2026 29.88) · phases 4 · net per 1 000 $ mean open 325592 (guard 189319) · coins traded 79 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 30.59% | 29.60% | 3059.15 | 831.85 | 8.32% | 76.6 | 9.26 | 3 | 291 | 43 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 18.52% | 18.52% | 1852.21 | 441.00 | 4.41% | 79.7 | 10.59 | 3 | 236 | 36 | ×9 (EVAAUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.34% | 25.57% | 1534.40 | 328.98 | 3.29% | 72.8 | 10.54 | 3 | 162 | 40 | ×7 (AVAAIUSDT) | 7 |
| all tune days | 79 | 10000 | 5000 | 64.46% | 24.48% | 6445.76 | 831.85 | 8.32% | 76.8 | 9.66 | 3 | 689 | 83 | ×9 (EVAAUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 162.17 | -735.87 | 223, 5951.92 | 68, -2892.77 | 26.69 | -42.54 | 0.63 | 2030.57 (20.31%) | 630.68 (6.31%) | AINUSDT |
| November 2026 | 175.55 | -325.61 | 188, 4021.28 | 48, -2169.06 | 21.39 | -45.19 | 0.47 | 1473.78 (14.74%) | 727.72 (7.28%) | EVAAUSDT |
| December 1–18 2026 | 247.80 | -265.90 | 118, 2869.55 | 44, -1335.16 | 24.32 | -30.34 | 0.80 | 923.55 (9.24%) | 333.20 (3.33%) | POWERUSDT |
| all tune days | 247.80 | -735.87 | 529, 12842.75 | 160, -6396.98 | 24.28 | -39.98 | 0.61 | 5421.70 (54.22%) | 3589.91 (35.90%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 589 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 142405 | 21.5 | 103.88 | 4 |
| November 2026 | 480 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 45.0 | 90960 | 20.4 | 77.18 | 2 |
| December 1–18 2026 | 320 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 68847 | 22.3 | 95.90 | 6 |
| all tune days | 1389 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 45.0 | 303466 | 21.2 | 92.81 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 29.57 / 30.59 / 41.21; November 2026 15.89 / 17.77 / 23.35; December 1–18 2026 10.80 / 17.93 / 22.77; 

### `edge:240` — cell of stage edge (, base r2:360:2.5:a0.275@2:10:1:1:5760:1;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 12.20 · v2 mean score 21.48 · lowest block November 2026 (per-block m %/30 d: October 2026 30.61, November 2026 17.92, December 1–18 2026 28.10) · phases 4 · net per 1 000 $ mean open 355398 (guard 189319) · coins traded 79 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 28.76% | 27.83% | 2876.20 | 976.64 | 9.77% | 76.5 | 8.13 | 3 | 289 | 43 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 17.95% | 17.95% | 1794.60 | 508.47 | 5.08% | 78.1 | 9.10 | 5 | 247 | 38 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.84% | 26.41% | 1584.49 | 266.14 | 2.66% | 71.9 | 11.30 | 2 | 160 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 62.55% | 23.75% | 6255.30 | 976.64 | 9.77% | 76.0 | 8.85 | 5 | 696 | 83 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 131.84 | -885.84 | 221, 5900.06 | 68, -3023.85 | 26.70 | -44.47 | 0.60 | 1913.39 (19.13%) | 590.05 (5.90%) | AINUSDT |
| November 2026 | 170.24 | -338.69 | 193, 3925.28 | 54, -2130.68 | 20.34 | -39.46 | 0.52 | 1447.83 (14.48%) | 765.08 (7.65%) | AGTUSDT |
| December 1–18 2026 | 245.34 | -266.14 | 115, 2837.31 | 45, -1252.82 | 24.67 | -27.84 | 0.89 | 988.11 (9.88%) | 435.84 (4.36%) | POWERUSDT |
| all tune days | 245.34 | -885.84 | 529, 12662.65 | 167, -6407.35 | 23.94 | -38.37 | 0.62 | 5329.29 (53.29%) | 3632.10 (36.32%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 586 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 156467 | 18.4 | 98.16 | 4 |
| November 2026 | 499 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 98896 | 18.1 | 71.93 | 4 |
| December 1–18 2026 | 319 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 35.0 | 79735 | 19.9 | 99.34 | 3 |
| all tune days | 1404 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 40.0 | 335727 | 18.6 | 89.11 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 28.35 / 31.64 / 37.70; November 2026 11.56 / 17.92 / 23.00; December 1–18 2026 8.77 / 16.86 / 21.98; 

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
- `edge:0` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (11.18 %); worst 3-month stretch 50.83 % of D0; best month October 2026 (2355.98 $) and the sum without it 2727.21 $ (total 5083.19 $); net without the best day 4264.32 $; перехай carried across the months: 2026-10 13, 2026-11 4, 2026-12 10.
- `edge:1` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (23.94 %); worst 3-month stretch 91.27 % of D0; best month October 2026 (4249.13 $) and the sum without it 4878.18 $ (total 9127.31 $); net without the best day 8382.33 $; перехай carried across the months: 2026-10 6, 2026-11 14, 2026-12 3.
- `edge:2` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (23.12 %); worst 3-month stretch 95.76 % of D0; best month October 2026 (4344.93 $) and the sum without it 5231.22 $ (total 9576.15 $); net without the best day 8733.49 $; перехай carried across the months: 2026-10 6, 2026-11 10, 2026-12 6.
- `edge:3` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (24.50 %); worst 3-month stretch 100.41 % of D0; best month October 2026 (4733.42 $) and the sum without it 5307.96 $ (total 10041.38 $); net without the best day 9206.60 $; перехай carried across the months: 2026-10 7, 2026-11 10, 2026-12 6.
- `edge:4` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (13.57 %); worst 3-month stretch 86.79 % of D0; best month October 2026 (4433.87 $) and the sum without it 4244.87 $ (total 8678.74 $); net without the best day 7907.47 $; перехай carried across the months: 2026-10 5, 2026-11 7, 2026-12 6.
- `edge:5` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (20.57 %); worst 3-month stretch 94.00 % of D0; best month October 2026 (4232.42 $) and the sum without it 5167.37 $ (total 9399.79 $); net without the best day 8645.66 $; перехай carried across the months: 2026-10 6, 2026-11 10, 2026-12 5.
- `edge:6` phase 500 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (29.94 %); worst 3-month stretch 94.86 % of D0; best month October 2026 (3293.39 $) and the sum without it 6192.85 $ (total 9486.24 $); net without the best day 8478.41 $; перехай carried across the months: 2026-10 5, 2026-11 7, 2026-12 2.
- `edge:7` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.47 %); worst 3-month stretch 78.41 % of D0; best month October 2026 (3793.10 $) and the sum without it 4047.70 $ (total 7840.80 $); net without the best day 7156.00 $; перехай carried across the months: 2026-10 4, 2026-11 4, 2026-12 3.
- `edge:8` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.49 %); worst 3-month stretch 81.83 % of D0; best month October 2026 (3773.78 $) and the sum without it 4408.95 $ (total 8182.74 $); net without the best day 7406.71 $; перехай carried across the months: 2026-10 5, 2026-11 4, 2026-12 5.
- `edge:9` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.22 %); worst 3-month stretch 88.41 % of D0; best month October 2026 (3890.15 $) and the sum without it 4950.68 $ (total 8840.83 $); net without the best day 8124.99 $; перехай carried across the months: 2026-10 5, 2026-11 4, 2026-12 3.
- `edge:10` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.31 %); worst 3-month stretch 92.41 % of D0; best month October 2026 (4305.72 $) and the sum without it 4935.27 $ (total 9240.99 $); net without the best day 8579.96 $; перехай carried across the months: 2026-10 4, 2026-11 2, 2026-12 3.
- `edge:11` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.84 %); worst 3-month stretch 79.41 % of D0; best month October 2026 (3705.04 $) and the sum without it 4236.27 $ (total 7941.30 $); net without the best day 7195.34 $; перехай carried across the months: 2026-10 5, 2026-11 2, 2026-12 5.
- `edge:12` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.82 %); worst 3-month stretch 76.04 % of D0; best month October 2026 (3429.25 $) and the sum without it 4174.59 $ (total 7603.84 $); net without the best day 6891.66 $; перехай carried across the months: 2026-10 7, 2026-11 4, 2026-12 4.
- `edge:13` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (23.39 %); worst 3-month stretch 87.91 % of D0; best month October 2026 (4048.48 $) and the sum without it 4742.47 $ (total 8790.94 $); net without the best day 8044.53 $; перехай carried across the months: 2026-10 7, 2026-11 14, 2026-12 3.
- `edge:14` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (22.69 %); worst 3-month stretch 92.93 % of D0; best month October 2026 (4131.73 $) and the sum without it 5160.93 $ (total 9292.66 $); net without the best day 8448.57 $; перехай carried across the months: 2026-10 6, 2026-11 4, 2026-12 6.
- `edge:15` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (24.68 %); worst 3-month stretch 95.71 % of D0; best month October 2026 (4487.22 $) and the sum without it 5083.38 $ (total 9570.59 $); net without the best day 8712.33 $; перехай carried across the months: 2026-10 5, 2026-11 10, 2026-12 5.
- `edge:16` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (12.20 %); worst 3-month stretch 78.11 % of D0; best month October 2026 (4007.43 $) and the sum without it 3803.36 $ (total 7810.79 $); net without the best day 7056.35 $; перехай carried across the months: 2026-10 5, 2026-11 7, 2026-12 5.
- `edge:17` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.05 %); worst 3-month stretch 86.57 % of D0; best month October 2026 (3586.33 $) and the sum without it 5070.51 $ (total 8656.84 $); net without the best day 7980.27 $; перехай carried across the months: 2026-10 5, 2026-11 7, 2026-12 7.
- `edge:18` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (19.34 %); worst 3-month stretch 90.02 % of D0; best month October 2026 (3746.09 $) and the sum without it 5255.74 $ (total 9001.83 $); net without the best day 8292.21 $; перехай carried across the months: 2026-10 6, 2026-11 5, 2026-12 3.
- `edge:19` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.68 %); worst 3-month stretch 70.31 % of D0; best month October 2026 (3575.99 $) and the sum without it 3454.77 $ (total 7030.76 $); net without the best day 6495.09 $; перехай carried across the months: 2026-10 4, 2026-11 4, 2026-12 3.
- `edge:20` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.42 %); worst 3-month stretch 74.00 % of D0; best month October 2026 (3490.62 $) and the sum without it 3909.67 $ (total 7400.30 $); net without the best day 6773.62 $; перехай carried across the months: 2026-10 5, 2026-11 4, 2026-12 5.
- `edge:21` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.47 %); worst 3-month stretch 80.56 % of D0; best month October 2026 (3625.93 $) and the sum without it 4430.31 $ (total 8056.24 $); net without the best day 7399.59 $; перехай carried across the months: 2026-10 5, 2026-11 4, 2026-12 3.
- `edge:22` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.00 %); worst 3-month stretch 82.77 % of D0; best month October 2026 (4037.03 $) and the sum without it 4240.34 $ (total 8277.37 $); net without the best day 7713.64 $; перехай carried across the months: 2026-10 4, 2026-11 4, 2026-12 3.
- `edge:23` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.84 %); worst 3-month stretch 72.09 % of D0; best month October 2026 (3431.03 $) and the sum without it 3777.66 $ (total 7208.70 $); net without the best day 6586.66 $; перехай carried across the months: 2026-10 6, 2026-11 4, 2026-12 5.
- `edge:24` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.53 %); worst 3-month stretch 72.01 % of D0; best month October 2026 (3362.16 $) and the sum without it 3838.59 $ (total 7200.75 $); net without the best day 6585.81 $; перехай carried across the months: 2026-10 6, 2026-11 4, 2026-12 4.
- `edge:25` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (20.77 %); worst 3-month stretch 83.42 % of D0; best month October 2026 (4037.12 $) and the sum without it 4304.77 $ (total 8341.90 $); net without the best day 7686.23 $; перехай carried across the months: 2026-10 5, 2026-11 14, 2026-12 3.
- `edge:26` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (20.94 %); worst 3-month stretch 90.30 % of D0; best month October 2026 (4207.94 $) and the sum without it 4822.36 $ (total 9030.30 $); net without the best day 8280.55 $; перехай carried across the months: 2026-10 5, 2026-11 10, 2026-12 6.
- `edge:27` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (23.84 %); worst 3-month stretch 93.49 % of D0; best month October 2026 (4439.70 $) and the sum without it 4909.65 $ (total 9349.35 $); net without the best day 8482.27 $; перехай carried across the months: 2026-10 5, 2026-11 14, 2026-12 5.
- `edge:28` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (11.18 %); worst 3-month stretch 72.94 % of D0; best month October 2026 (3915.56 $) and the sum without it 3378.57 $ (total 7294.13 $); net without the best day 6570.29 $; перехай carried across the months: 2026-10 5, 2026-11 12, 2026-12 11.
- `edge:29` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.71 %); worst 3-month stretch 81.38 % of D0; best month October 2026 (3467.45 $) and the sum without it 4670.88 $ (total 8138.32 $); net without the best day 7466.74 $; перехай carried across the months: 2026-10 5, 2026-11 8, 2026-12 7.
- `edge:30` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (20.28 %); worst 3-month stretch 85.82 % of D0; best month October 2026 (3634.73 $) and the sum without it 4947.49 $ (total 8582.22 $); net without the best day 7877.72 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 4.
- `edge:31` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.86 %); worst 3-month stretch 67.47 % of D0; best month October 2026 (3429.39 $) and the sum without it 3317.22 $ (total 6746.61 $); net without the best day 6244.58 $; перехай carried across the months: 2026-10 4, 2026-11 8, 2026-12 3.
- `edge:32` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.51 %); worst 3-month stretch 70.31 % of D0; best month October 2026 (3371.76 $) and the sum without it 3658.89 $ (total 7030.65 $); net without the best day 6423.62 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 5.
- `edge:33` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.89 %); worst 3-month stretch 77.01 % of D0; best month October 2026 (3524.33 $) and the sum without it 4176.30 $ (total 7700.63 $); net without the best day 7052.51 $; перехай carried across the months: 2026-10 6, 2026-11 5, 2026-12 4.
- `edge:34` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.48 %); worst 3-month stretch 80.07 % of D0; best month October 2026 (3904.35 $) and the sum without it 4102.84 $ (total 8007.19 $); net without the best day 7447.55 $; перехай carried across the months: 2026-10 4, 2026-11 8, 2026-12 3.
- `edge:35` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.61 %); worst 3-month stretch 68.47 % of D0; best month October 2026 (3295.32 $) and the sum without it 3551.41 $ (total 6846.73 $); net without the best day 6229.45 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 5.
- `edge:36` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.59 %); worst 3-month stretch 67.42 % of D0; best month October 2026 (3150.26 $) and the sum without it 3591.58 $ (total 6741.85 $); net without the best day 6140.41 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 4.
- `edge:37` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (19.74 %); worst 3-month stretch 80.56 % of D0; best month October 2026 (3913.56 $) and the sum without it 4142.30 $ (total 8055.86 $); net without the best day 7399.00 $; перехай carried across the months: 2026-10 5, 2026-11 14, 2026-12 4.
- `edge:38` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (19.13 %); worst 3-month stretch 87.09 % of D0; best month October 2026 (4068.35 $) and the sum without it 4640.98 $ (total 8709.34 $); net without the best day 7839.01 $; перехай carried across the months: 2026-10 5, 2026-11 7, 2026-12 10.
- `edge:39` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (22.21 %); worst 3-month stretch 88.52 % of D0; best month October 2026 (4207.40 $) and the sum without it 4644.79 $ (total 8852.19 $); net without the best day 7977.80 $; перехай carried across the months: 2026-10 5, 2026-11 14, 2026-12 5.
- `edge:40` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.73 %); worst 3-month stretch 68.79 % of D0; best month October 2026 (3009.60 $) and the sum without it 3869.28 $ (total 6878.89 $); net without the best day 6274.21 $; перехай carried across the months: 2026-10 5, 2026-11 11, 2026-12 5.
- `edge:41` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.89 %); worst 3-month stretch 77.84 % of D0; best month October 2026 (3292.58 $) and the sum without it 4491.10 $ (total 7783.68 $); net without the best day 7106.30 $; перехай carried across the months: 2026-10 5, 2026-11 8, 2026-12 9.
- `edge:42` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (18.52 %); worst 3-month stretch 81.06 % of D0; best month October 2026 (3451.88 $) and the sum without it 4654.38 $ (total 8106.26 $); net without the best day 7420.71 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 4.
- `edge:43` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.22 %); worst 3-month stretch 64.54 % of D0; best month October 2026 (3162.91 $) and the sum without it 3291.50 $ (total 6454.41 $); net without the best day 5978.35 $; перехай carried across the months: 2026-10 4, 2026-11 8, 2026-12 2.
- `edge:44` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.52 %); worst 3-month stretch 68.54 % of D0; best month October 2026 (3108.30 $) and the sum without it 3745.24 $ (total 6853.54 $); net without the best day 6241.92 $; перехай carried across the months: 2026-10 6, 2026-11 5, 2026-12 7.
- `edge:45` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.12 %); worst 3-month stretch 74.38 % of D0; best month October 2026 (3253.67 $) and the sum without it 4184.22 $ (total 7437.90 $); net without the best day 6815.12 $; перехай carried across the months: 2026-10 6, 2026-11 5, 2026-12 3.
- `edge:46` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.25 %); worst 3-month stretch 76.77 % of D0; best month October 2026 (3733.10 $) and the sum without it 3944.31 $ (total 7677.41 $); net without the best day 7112.67 $; перехай carried across the months: 2026-10 4, 2026-11 8, 2026-12 2.
- `edge:47` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.10 %); worst 3-month stretch 65.48 % of D0; best month October 2026 (3017.68 $) and the sum without it 3529.94 $ (total 6547.62 $); net without the best day 5926.44 $; перехай carried across the months: 2026-10 6, 2026-11 5, 2026-12 7.
- `edge:48` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.44 %); worst 3-month stretch 63.06 % of D0; best month October 2026 (2813.07 $) and the sum without it 3492.66 $ (total 6305.73 $); net without the best day 5726.09 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 4.
- `edge:49` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (18.03 %); worst 3-month stretch 78.46 % of D0; best month October 2026 (4133.75 $) and the sum without it 3712.71 $ (total 7846.46 $); net without the best day 7192.95 $; перехай carried across the months: 2026-10 5, 2026-11 15, 2026-12 4.
- `edge:50` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.18 %); worst 3-month stretch 83.20 % of D0; best month October 2026 (3976.73 $) and the sum without it 4342.87 $ (total 8319.61 $); net without the best day 7559.65 $; перехай carried across the months: 2026-10 5, 2026-11 7, 2026-12 10.
- `edge:51` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (20.22 %); worst 3-month stretch 85.56 % of D0; best month October 2026 (4198.47 $) and the sum without it 4357.57 $ (total 8556.04 $); net without the best day 7792.42 $; перехай carried across the months: 2026-10 5, 2026-11 14, 2026-12 5.
- `edge:52` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.29 %); worst 3-month stretch 68.32 % of D0; best month October 2026 (3293.93 $) and the sum without it 3538.36 $ (total 6832.29 $); net without the best day 6223.32 $; перехай carried across the months: 2026-10 5, 2026-11 12, 2026-12 5.
- `edge:53` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.91 %); worst 3-month stretch 74.48 % of D0; best month October 2026 (3200.74 $) and the sum without it 4246.99 $ (total 7447.72 $); net without the best day 6783.32 $; перехай carried across the months: 2026-10 5, 2026-11 8, 2026-12 9.
- `edge:54` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.54 %); worst 3-month stretch 77.87 % of D0; best month October 2026 (3353.86 $) and the sum without it 4433.43 $ (total 7787.29 $); net without the best day 7097.29 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 4.
- `edge:55` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.50 %); worst 3-month stretch 61.23 % of D0; best month October 2026 (2950.56 $) and the sum without it 3172.24 $ (total 6122.80 $); net without the best day 5667.02 $; перехай carried across the months: 2026-10 5, 2026-11 8, 2026-12 2.
- `edge:56` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.70 %); worst 3-month stretch 66.39 % of D0; best month October 2026 (3138.85 $) and the sum without it 3499.79 $ (total 6638.63 $); net without the best day 6037.03 $; перехай carried across the months: 2026-10 5, 2026-11 5, 2026-12 8.
- `edge:57` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.29 %); worst 3-month stretch 72.41 % of D0; best month October 2026 (3299.06 $) and the sum without it 3941.77 $ (total 7240.83 $); net without the best day 6606.87 $; перехай carried across the months: 2026-10 4, 2026-11 5, 2026-12 5.
- `edge:58` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.55 %); worst 3-month stretch 72.85 % of D0; best month October 2026 (3553.49 $) and the sum without it 3731.24 $ (total 7284.73 $); net without the best day 6730.41 $; перехай carried across the months: 2026-10 6, 2026-11 8, 2026-12 2.
- `edge:59` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.34 %); worst 3-month stretch 64.46 % of D0; best month October 2026 (3059.15 $) and the sum without it 3386.61 $ (total 6445.76 $); net without the best day 5833.33 $; перехай carried across the months: 2026-10 5, 2026-11 5, 2026-12 7.
- `edge:60` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.84 %); worst 3-month stretch 62.55 % of D0; best month October 2026 (2876.20 $) and the sum without it 3379.10 $ (total 6255.30 $); net without the best day 5658.14 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 4.
- `edge:61` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (21.86 %); worst 3-month stretch 85.56 % of D0; best month October 2026 (4064.46 $) and the sum without it 4491.85 $ (total 8556.31 $); net without the best day 7811.33 $; перехай carried across the months: 2026-10 7, 2026-11 15, 2026-12 3.
- `edge:62` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (22.24 %); worst 3-month stretch 89.93 % of D0; best month October 2026 (4156.34 $) and the sum without it 4836.67 $ (total 8993.01 $); net without the best day 8150.35 $; перехай carried across the months: 2026-10 7, 2026-11 10, 2026-12 6.
- `edge:63` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (23.62 %); worst 3-month stretch 94.40 % of D0; best month October 2026 (4543.31 $) and the sum without it 4897.10 $ (total 9440.41 $); net without the best day 8605.62 $; перехай carried across the months: 2026-10 7, 2026-11 10, 2026-12 6.
- `edge:64` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (13.57 %); worst 3-month stretch 83.92 % of D0; best month October 2026 (4327.61 $) and the sum without it 4064.46 $ (total 8392.07 $); net without the best day 7620.81 $; перехай carried across the months: 2026-10 5, 2026-11 7, 2026-12 6.
- `edge:65` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (19.71 %); worst 3-month stretch 88.67 % of D0; best month October 2026 (4100.72 $) and the sum without it 4766.60 $ (total 8867.32 $); net without the best day 8113.19 $; перехай carried across the months: 2026-10 6, 2026-11 10, 2026-12 6.
- `edge:66` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (21.07 %); worst 3-month stretch 91.31 % of D0; best month October 2026 (4416.62 $) and the sum without it 4714.44 $ (total 9131.06 $); net without the best day 8360.34 $; перехай carried across the months: 2026-10 6, 2026-11 10, 2026-12 6.
- `edge:67` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.33 %); worst 3-month stretch 74.82 % of D0; best month October 2026 (3621.74 $) and the sum without it 3859.90 $ (total 7481.64 $); net without the best day 6796.84 $; перехай carried across the months: 2026-10 4, 2026-11 4, 2026-12 3.
- `edge:68` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.35 %); worst 3-month stretch 77.91 % of D0; best month October 2026 (3577.34 $) and the sum without it 4213.84 $ (total 7791.18 $); net without the best day 7015.15 $; перехай carried across the months: 2026-10 5, 2026-11 4, 2026-12 5.
- `edge:69` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.07 %); worst 3-month stretch 84.51 % of D0; best month October 2026 (3691.94 $) and the sum without it 4758.70 $ (total 8450.64 $); net without the best day 7734.80 $; перехай carried across the months: 2026-10 5, 2026-11 4, 2026-12 4.
- `edge:70` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.17 %); worst 3-month stretch 89.11 % of D0; best month October 2026 (4151.85 $) and the sum without it 4759.56 $ (total 8911.41 $); net without the best day 8250.38 $; перехай carried across the months: 2026-10 4, 2026-11 2, 2026-12 3.
- `edge:71` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.70 %); worst 3-month stretch 75.48 % of D0; best month October 2026 (3488.12 $) and the sum without it 4059.75 $ (total 7547.87 $); net without the best day 6801.91 $; перехай carried across the months: 2026-10 5, 2026-11 3, 2026-12 5.
- `edge:72` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.68 %); worst 3-month stretch 72.35 % of D0; best month October 2026 (3228.85 $) and the sum without it 4006.23 $ (total 7235.08 $); net without the best day 6522.90 $; перехай carried across the months: 2026-10 7, 2026-11 4, 2026-12 4.
- `edge:73` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (21.39 %); worst 3-month stretch 82.71 % of D0; best month October 2026 (3881.12 $) and the sum without it 4389.93 $ (total 8271.05 $); net without the best day 7524.64 $; перехай carried across the months: 2026-10 7, 2026-11 15, 2026-12 3.
- `edge:74` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (21.81 %); worst 3-month stretch 87.63 % of D0; best month October 2026 (3960.73 $) and the sum without it 4802.28 $ (total 8763.01 $); net without the best day 7918.92 $; перехай carried across the months: 2026-10 7, 2026-11 8, 2026-12 6.
- `edge:75` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (23.41 %); worst 3-month stretch 91.46 % of D0; best month October 2026 (4338.24 $) and the sum without it 4808.00 $ (total 9146.24 $); net without the best day 8310.02 $; перехай carried across the months: 2026-10 7, 2026-11 10, 2026-12 6.
- `edge:76` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.87 %); worst 3-month stretch 74.53 % of D0; best month October 2026 (3117.94 $) and the sum without it 4334.64 $ (total 7452.59 $); net without the best day 6874.11 $; перехай carried across the months: 2026-10 4, 2026-11 8, 2026-12 6.
- `edge:77` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.91 %); worst 3-month stretch 82.57 % of D0; best month October 2026 (3372.04 $) and the sum without it 4884.59 $ (total 8256.62 $); net without the best day 7580.05 $; перехай carried across the months: 2026-10 5, 2026-11 7, 2026-12 7.
- `edge:78` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (19.20 %); worst 3-month stretch 86.87 % of D0; best month October 2026 (3532.57 $) and the sum without it 5154.47 $ (total 8687.03 $); net without the best day 7977.42 $; перехай carried across the months: 2026-10 6, 2026-11 5, 2026-12 3.
- `edge:79` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.54 %); worst 3-month stretch 66.72 % of D0; best month October 2026 (3404.63 $) and the sum without it 3266.90 $ (total 6671.53 $); net without the best day 6135.86 $; перехай carried across the months: 2026-10 4, 2026-11 4, 2026-12 3.
- `edge:80` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.28 %); worst 3-month stretch 70.09 % of D0; best month October 2026 (3294.18 $) and the sum without it 3714.50 $ (total 7008.68 $); net without the best day 6382.01 $; перехай carried across the months: 2026-10 5, 2026-11 4, 2026-12 5.
- `edge:81` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.33 %); worst 3-month stretch 76.66 % of D0; best month October 2026 (3427.72 $) and the sum without it 4238.26 $ (total 7665.99 $); net without the best day 7009.34 $; перехай carried across the months: 2026-10 5, 2026-11 4, 2026-12 3.
- `edge:82` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.86 %); worst 3-month stretch 79.48 % of D0; best month October 2026 (3883.16 $) and the sum without it 4064.57 $ (total 7947.72 $); net without the best day 7384.00 $; перехай carried across the months: 2026-10 4, 2026-11 4, 2026-12 3.
- `edge:83` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.70 %); worst 3-month stretch 68.15 % of D0; best month October 2026 (3214.12 $) and the sum without it 3601.08 $ (total 6815.20 $); net without the best day 6193.16 $; перехай carried across the months: 2026-10 6, 2026-11 4, 2026-12 5.
- `edge:84` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.39 %); worst 3-month stretch 68.32 % of D0; best month October 2026 (3161.77 $) and the sum without it 3670.16 $ (total 6831.93 $); net without the best day 6216.99 $; перехай carried across the months: 2026-10 6, 2026-11 4, 2026-12 4.
- `edge:85` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (19.89 %); worst 3-month stretch 79.41 % of D0; best month October 2026 (3869.76 $) and the sum without it 4071.31 $ (total 7941.08 $); net without the best day 7285.41 $; перехай carried across the months: 2026-10 5, 2026-11 15, 2026-12 3.
- `edge:86` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (20.06 %); worst 3-month stretch 86.28 % of D0; best month October 2026 (4036.94 $) and the sum without it 4591.21 $ (total 8628.15 $); net without the best day 7878.40 $; перехай carried across the months: 2026-10 5, 2026-11 10, 2026-12 7.
- `edge:87` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (23.72 %); worst 3-month stretch 90.55 % of D0; best month October 2026 (4261.06 $) and the sum without it 4793.83 $ (total 9054.89 $); net without the best day 8187.80 $; перехай carried across the months: 2026-10 5, 2026-11 14, 2026-12 5.
- `edge:88` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (11.18 %); worst 3-month stretch 70.83 % of D0; best month October 2026 (3801.29 $) and the sum without it 3281.73 $ (total 7083.02 $); net without the best day 6359.18 $; перехай carried across the months: 2026-10 5, 2026-11 12, 2026-12 11.
- `edge:89` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.57 %); worst 3-month stretch 78.42 % of D0; best month October 2026 (3253.15 $) and the sum without it 4588.53 $ (total 7841.69 $); net without the best day 7170.10 $; перехай carried across the months: 2026-10 5, 2026-11 8, 2026-12 7.
- `edge:90` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (20.14 %); worst 3-month stretch 83.57 % of D0; best month October 2026 (3421.21 $) and the sum without it 4935.40 $ (total 8356.61 $); net without the best day 7652.10 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 4.
- `edge:91` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.71 %); worst 3-month stretch 64.71 % of D0; best month October 2026 (3258.03 $) and the sum without it 3213.18 $ (total 6471.21 $); net without the best day 5969.18 $; перехай carried across the months: 2026-10 4, 2026-11 8, 2026-12 3.
- `edge:92` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.37 %); worst 3-month stretch 67.24 % of D0; best month October 2026 (3175.32 $) and the sum without it 3549.13 $ (total 6724.44 $); net without the best day 6117.41 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 5.
- `edge:93` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.75 %); worst 3-month stretch 73.97 % of D0; best month October 2026 (3326.12 $) and the sum without it 4070.79 $ (total 7396.91 $); net without the best day 6748.78 $; перехай carried across the months: 2026-10 6, 2026-11 5, 2026-12 4.
- `edge:94` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.34 %); worst 3-month stretch 77.56 % of D0; best month October 2026 (3750.48 $) and the sum without it 4005.71 $ (total 7756.19 $); net without the best day 7196.55 $; перехай carried across the months: 2026-10 4, 2026-11 8, 2026-12 3.
- `edge:95` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.47 %); worst 3-month stretch 65.28 % of D0; best month October 2026 (3078.41 $) and the sum without it 3450.02 $ (total 6528.43 $); net without the best day 5911.14 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 5.
- `edge:96` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.45 %); worst 3-month stretch 64.78 % of D0; best month October 2026 (2949.87 $) and the sum without it 3528.54 $ (total 6478.40 $); net without the best day 5876.96 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 4.
- `edge:97` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (18.80 %); worst 3-month stretch 76.48 % of D0; best month October 2026 (3746.20 $) and the sum without it 3901.42 $ (total 7647.62 $); net without the best day 6990.76 $; перехай carried across the months: 2026-10 5, 2026-11 15, 2026-12 4.
- `edge:98` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (19.55 %); worst 3-month stretch 83.08 % of D0; best month October 2026 (3905.12 $) and the sum without it 4403.00 $ (total 8308.12 $); net without the best day 7557.18 $; перехай carried across the months: 2026-10 5, 2026-11 10, 2026-12 6.
- `edge:99` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (22.08 %); worst 3-month stretch 85.58 % of D0; best month October 2026 (4028.75 $) and the sum without it 4528.97 $ (total 8557.72 $); net without the best day 7683.34 $; перехай carried across the months: 2026-10 5, 2026-11 14, 2026-12 5.
- `edge:100` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (10.45 %); worst 3-month stretch 66.21 % of D0; best month October 2026 (3429.83 $) and the sum without it 3191.03 $ (total 6620.86 $); net without the best day 5897.02 $; перехай carried across the months: 2026-10 5, 2026-11 13, 2026-12 11.
- `edge:101` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.75 %); worst 3-month stretch 74.87 % of D0; best month October 2026 (3078.29 $) and the sum without it 4408.72 $ (total 7487.01 $); net without the best day 6809.63 $; перехай carried across the months: 2026-10 5, 2026-11 8, 2026-12 9.
- `edge:102` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (18.09 %); worst 3-month stretch 78.76 % of D0; best month October 2026 (3822.14 $) and the sum without it 4053.44 $ (total 7875.58 $); net without the best day 7154.08 $; перехай carried across the months: 2026-10 5, 2026-11 10, 2026-12 6.
- `edge:103` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.08 %); worst 3-month stretch 61.88 % of D0; best month October 2026 (2991.54 $) and the sum without it 3196.30 $ (total 6187.84 $); net without the best day 5711.79 $; перехай carried across the months: 2026-10 4, 2026-11 8, 2026-12 2.
- `edge:104` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.38 %); worst 3-month stretch 65.56 % of D0; best month October 2026 (2911.86 $) and the sum without it 3644.50 $ (total 6556.36 $); net without the best day 5944.74 $; перехай carried across the months: 2026-10 6, 2026-11 5, 2026-12 8.
- `edge:105` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.98 %); worst 3-month stretch 71.40 % of D0; best month October 2026 (3055.46 $) and the sum without it 4084.58 $ (total 7140.04 $); net without the best day 6517.27 $; перехай carried across the months: 2026-10 6, 2026-11 5, 2026-12 3.
- `edge:106` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.11 %); worst 3-month stretch 74.31 % of D0; best month October 2026 (3579.23 $) and the sum without it 3851.68 $ (total 7430.91 $); net without the best day 6866.17 $; перехай carried across the months: 2026-10 4, 2026-11 8, 2026-12 2.
- `edge:107` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.96 %); worst 3-month stretch 62.34 % of D0; best month October 2026 (2800.77 $) and the sum without it 3432.98 $ (total 6233.74 $); net without the best day 5612.57 $; перехай carried across the months: 2026-10 6, 2026-11 5, 2026-12 7.
- `edge:108` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.30 %); worst 3-month stretch 60.51 % of D0; best month October 2026 (2612.67 $) and the sum without it 3438.38 $ (total 6051.05 $); net without the best day 5471.41 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 4.
- `edge:109` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.09 %); worst 3-month stretch 74.38 % of D0; best month October 2026 (3966.39 $) and the sum without it 3471.83 $ (total 7438.22 $); net without the best day 6784.71 $; перехай carried across the months: 2026-10 5, 2026-11 15, 2026-12 4.
- `edge:110` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.06 %); worst 3-month stretch 80.46 % of D0; best month October 2026 (3800.17 $) and the sum without it 4245.82 $ (total 8045.99 $); net without the best day 7286.03 $; перехай carried across the months: 2026-10 5, 2026-11 7, 2026-12 10.
- `edge:111` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (20.10 %); worst 3-month stretch 82.62 % of D0; best month October 2026 (4019.82 $) and the sum without it 4241.75 $ (total 8261.58 $); net without the best day 7497.96 $; перехай carried across the months: 2026-10 5, 2026-11 14, 2026-12 5.
- `edge:112` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.38 %); worst 3-month stretch 64.96 % of D0; best month October 2026 (3181.04 $) and the sum without it 3315.39 $ (total 6496.42 $); net without the best day 5887.44 $; перехай carried across the months: 2026-10 5, 2026-11 12, 2026-12 5.
- `edge:113` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.77 %); worst 3-month stretch 71.51 % of D0; best month October 2026 (2986.44 $) and the sum without it 4164.61 $ (total 7151.05 $); net without the best day 6486.65 $; перехай carried across the months: 2026-10 5, 2026-11 8, 2026-12 9.
- `edge:114` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.40 %); worst 3-month stretch 75.60 % of D0; best month October 2026 (3140.34 $) and the sum without it 4419.24 $ (total 7559.58 $); net without the best day 6869.57 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 4.
- `edge:115` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.36 %); worst 3-month stretch 58.56 % of D0; best month October 2026 (2779.19 $) and the sum without it 3077.04 $ (total 5856.23 $); net without the best day 5400.46 $; перехай carried across the months: 2026-10 5, 2026-11 8, 2026-12 2.
- `edge:116` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.56 %); worst 3-month stretch 63.41 % of D0; best month October 2026 (2942.40 $) and the sum without it 3399.05 $ (total 6341.46 $); net without the best day 5739.85 $; перехай carried across the months: 2026-10 5, 2026-11 5, 2026-12 8.
- `edge:117` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.15 %); worst 3-month stretch 69.43 % of D0; best month October 2026 (3100.85 $) and the sum without it 3842.12 $ (total 6942.97 $); net without the best day 6309.02 $; перехай carried across the months: 2026-10 4, 2026-11 5, 2026-12 5.
- `edge:118` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.41 %); worst 3-month stretch 70.38 % of D0; best month October 2026 (3399.62 $) and the sum without it 3638.61 $ (total 7038.23 $); net without the best day 6483.91 $; перехай carried across the months: 2026-10 6, 2026-11 8, 2026-12 2.
- `edge:119` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.20 %); worst 3-month stretch 61.32 % of D0; best month October 2026 (2842.24 $) and the sum without it 3289.64 $ (total 6131.88 $); net without the best day 5519.45 $; перехай carried across the months: 2026-10 5, 2026-11 5, 2026-12 7.
- `edge:120` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.70 %); worst 3-month stretch 60.01 % of D0; best month October 2026 (2675.80 $) and the sum without it 3324.81 $ (total 6000.62 $); net without the best day 5403.46 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 4.
- `edge:121` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (23.94 %); worst 3-month stretch 91.27 % of D0; best month October 2026 (4249.13 $) and the sum without it 4878.18 $ (total 9127.31 $); net without the best day 8382.33 $; перехай carried across the months: 2026-10 6, 2026-11 14, 2026-12 3.
- `edge:122` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (23.12 %); worst 3-month stretch 95.76 % of D0; best month October 2026 (4344.93 $) and the sum without it 5231.22 $ (total 9576.15 $); net without the best day 8733.49 $; перехай carried across the months: 2026-10 6, 2026-11 10, 2026-12 6.
- `edge:123` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (24.50 %); worst 3-month stretch 100.41 % of D0; best month October 2026 (4733.42 $) and the sum without it 5307.96 $ (total 10041.38 $); net without the best day 9206.60 $; перехай carried across the months: 2026-10 7, 2026-11 10, 2026-12 6.
- `edge:124` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (13.57 %); worst 3-month stretch 86.79 % of D0; best month October 2026 (4433.87 $) and the sum without it 4244.87 $ (total 8678.74 $); net without the best day 7907.47 $; перехай carried across the months: 2026-10 5, 2026-11 7, 2026-12 6.
- `edge:125` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (20.57 %); worst 3-month stretch 94.00 % of D0; best month October 2026 (4232.42 $) and the sum without it 5167.37 $ (total 9399.79 $); net without the best day 8645.66 $; перехай carried across the months: 2026-10 6, 2026-11 10, 2026-12 5.
- `edge:126` phase 500 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (29.94 %); worst 3-month stretch 94.86 % of D0; best month October 2026 (3293.39 $) and the sum without it 6192.85 $ (total 9486.24 $); net without the best day 8478.41 $; перехай carried across the months: 2026-10 5, 2026-11 7, 2026-12 2.
- `edge:127` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.47 %); worst 3-month stretch 78.41 % of D0; best month October 2026 (3793.10 $) and the sum without it 4047.70 $ (total 7840.80 $); net without the best day 7156.00 $; перехай carried across the months: 2026-10 4, 2026-11 4, 2026-12 3.
- `edge:128` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.49 %); worst 3-month stretch 81.83 % of D0; best month October 2026 (3773.78 $) and the sum without it 4408.95 $ (total 8182.74 $); net without the best day 7406.71 $; перехай carried across the months: 2026-10 5, 2026-11 4, 2026-12 5.
- `edge:129` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.22 %); worst 3-month stretch 88.41 % of D0; best month October 2026 (3890.15 $) and the sum without it 4950.68 $ (total 8840.83 $); net without the best day 8124.99 $; перехай carried across the months: 2026-10 5, 2026-11 4, 2026-12 3.
- `edge:130` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.31 %); worst 3-month stretch 92.41 % of D0; best month October 2026 (4305.72 $) and the sum without it 4935.27 $ (total 9240.99 $); net without the best day 8579.96 $; перехай carried across the months: 2026-10 4, 2026-11 2, 2026-12 3.
- `edge:131` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.84 %); worst 3-month stretch 79.41 % of D0; best month October 2026 (3705.04 $) and the sum without it 4236.27 $ (total 7941.30 $); net without the best day 7195.34 $; перехай carried across the months: 2026-10 5, 2026-11 2, 2026-12 5.
- `edge:132` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.82 %); worst 3-month stretch 76.04 % of D0; best month October 2026 (3429.25 $) and the sum without it 4174.59 $ (total 7603.84 $); net without the best day 6891.66 $; перехай carried across the months: 2026-10 7, 2026-11 4, 2026-12 4.
- `edge:133` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (23.39 %); worst 3-month stretch 87.91 % of D0; best month October 2026 (4048.48 $) and the sum without it 4742.47 $ (total 8790.94 $); net without the best day 8044.53 $; перехай carried across the months: 2026-10 7, 2026-11 14, 2026-12 3.
- `edge:134` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (22.69 %); worst 3-month stretch 92.93 % of D0; best month October 2026 (4131.73 $) and the sum without it 5160.93 $ (total 9292.66 $); net without the best day 8448.57 $; перехай carried across the months: 2026-10 6, 2026-11 4, 2026-12 6.
- `edge:135` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (24.68 %); worst 3-month stretch 95.71 % of D0; best month October 2026 (4487.22 $) and the sum without it 5083.38 $ (total 9570.59 $); net without the best day 8712.33 $; перехай carried across the months: 2026-10 5, 2026-11 10, 2026-12 5.
- `edge:136` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (12.20 %); worst 3-month stretch 78.11 % of D0; best month October 2026 (4007.43 $) and the sum without it 3803.36 $ (total 7810.79 $); net without the best day 7056.35 $; перехай carried across the months: 2026-10 5, 2026-11 7, 2026-12 5.
- `edge:137` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.05 %); worst 3-month stretch 86.57 % of D0; best month October 2026 (3586.33 $) and the sum without it 5070.51 $ (total 8656.84 $); net without the best day 7980.27 $; перехай carried across the months: 2026-10 5, 2026-11 7, 2026-12 7.
- `edge:138` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (19.34 %); worst 3-month stretch 90.02 % of D0; best month October 2026 (3746.09 $) and the sum without it 5255.74 $ (total 9001.83 $); net without the best day 8292.21 $; перехай carried across the months: 2026-10 6, 2026-11 5, 2026-12 3.
- `edge:139` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.68 %); worst 3-month stretch 70.31 % of D0; best month October 2026 (3575.99 $) and the sum without it 3454.77 $ (total 7030.76 $); net without the best day 6495.09 $; перехай carried across the months: 2026-10 4, 2026-11 4, 2026-12 3.
- `edge:140` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.42 %); worst 3-month stretch 74.00 % of D0; best month October 2026 (3490.62 $) and the sum without it 3909.67 $ (total 7400.30 $); net without the best day 6773.62 $; перехай carried across the months: 2026-10 5, 2026-11 4, 2026-12 5.
- `edge:141` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.47 %); worst 3-month stretch 80.56 % of D0; best month October 2026 (3625.93 $) and the sum without it 4430.31 $ (total 8056.24 $); net without the best day 7399.59 $; перехай carried across the months: 2026-10 5, 2026-11 4, 2026-12 3.
- `edge:142` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.00 %); worst 3-month stretch 82.77 % of D0; best month October 2026 (4037.03 $) and the sum without it 4240.34 $ (total 8277.37 $); net without the best day 7713.64 $; перехай carried across the months: 2026-10 4, 2026-11 4, 2026-12 3.
- `edge:143` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.84 %); worst 3-month stretch 72.09 % of D0; best month October 2026 (3431.03 $) and the sum without it 3777.66 $ (total 7208.70 $); net without the best day 6586.66 $; перехай carried across the months: 2026-10 6, 2026-11 4, 2026-12 5.
- `edge:144` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.53 %); worst 3-month stretch 72.01 % of D0; best month October 2026 (3362.16 $) and the sum without it 3838.59 $ (total 7200.75 $); net without the best day 6585.81 $; перехай carried across the months: 2026-10 6, 2026-11 4, 2026-12 4.
- `edge:145` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (20.77 %); worst 3-month stretch 83.42 % of D0; best month October 2026 (4037.12 $) and the sum without it 4304.77 $ (total 8341.90 $); net without the best day 7686.23 $; перехай carried across the months: 2026-10 5, 2026-11 14, 2026-12 3.
- `edge:146` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (20.94 %); worst 3-month stretch 90.30 % of D0; best month October 2026 (4207.94 $) and the sum without it 4822.36 $ (total 9030.30 $); net without the best day 8280.55 $; перехай carried across the months: 2026-10 5, 2026-11 10, 2026-12 6.
- `edge:147` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (23.84 %); worst 3-month stretch 93.49 % of D0; best month October 2026 (4439.70 $) and the sum without it 4909.65 $ (total 9349.35 $); net without the best day 8482.27 $; перехай carried across the months: 2026-10 5, 2026-11 14, 2026-12 5.
- `edge:148` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (11.18 %); worst 3-month stretch 72.94 % of D0; best month October 2026 (3915.56 $) and the sum without it 3378.57 $ (total 7294.13 $); net without the best day 6570.29 $; перехай carried across the months: 2026-10 5, 2026-11 12, 2026-12 11.
- `edge:149` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.71 %); worst 3-month stretch 81.38 % of D0; best month October 2026 (3467.45 $) and the sum without it 4670.88 $ (total 8138.32 $); net without the best day 7466.74 $; перехай carried across the months: 2026-10 5, 2026-11 8, 2026-12 7.
- `edge:150` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (20.28 %); worst 3-month stretch 85.82 % of D0; best month October 2026 (3634.73 $) and the sum without it 4947.49 $ (total 8582.22 $); net without the best day 7877.72 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 4.
- `edge:151` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.86 %); worst 3-month stretch 67.47 % of D0; best month October 2026 (3429.39 $) and the sum without it 3317.22 $ (total 6746.61 $); net without the best day 6244.58 $; перехай carried across the months: 2026-10 4, 2026-11 8, 2026-12 3.
- `edge:152` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.51 %); worst 3-month stretch 70.31 % of D0; best month October 2026 (3371.76 $) and the sum without it 3658.89 $ (total 7030.65 $); net without the best day 6423.62 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 5.
- `edge:153` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.89 %); worst 3-month stretch 77.01 % of D0; best month October 2026 (3524.33 $) and the sum without it 4176.30 $ (total 7700.63 $); net without the best day 7052.51 $; перехай carried across the months: 2026-10 6, 2026-11 5, 2026-12 4.
- `edge:154` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.48 %); worst 3-month stretch 80.07 % of D0; best month October 2026 (3904.35 $) and the sum without it 4102.84 $ (total 8007.19 $); net without the best day 7447.55 $; перехай carried across the months: 2026-10 4, 2026-11 8, 2026-12 3.
- `edge:155` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.61 %); worst 3-month stretch 68.47 % of D0; best month October 2026 (3295.32 $) and the sum without it 3551.41 $ (total 6846.73 $); net without the best day 6229.45 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 5.
- `edge:156` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.59 %); worst 3-month stretch 67.42 % of D0; best month October 2026 (3150.26 $) and the sum without it 3591.58 $ (total 6741.85 $); net without the best day 6140.41 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 4.
- `edge:157` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (19.74 %); worst 3-month stretch 80.56 % of D0; best month October 2026 (3913.56 $) and the sum without it 4142.30 $ (total 8055.86 $); net without the best day 7399.00 $; перехай carried across the months: 2026-10 5, 2026-11 14, 2026-12 4.
- `edge:158` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (19.13 %); worst 3-month stretch 87.09 % of D0; best month October 2026 (4068.35 $) and the sum without it 4640.98 $ (total 8709.34 $); net without the best day 7839.01 $; перехай carried across the months: 2026-10 5, 2026-11 7, 2026-12 10.
- `edge:159` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (22.21 %); worst 3-month stretch 88.52 % of D0; best month October 2026 (4207.40 $) and the sum without it 4644.79 $ (total 8852.19 $); net without the best day 7977.80 $; перехай carried across the months: 2026-10 5, 2026-11 14, 2026-12 5.
- `edge:160` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.73 %); worst 3-month stretch 68.79 % of D0; best month October 2026 (3009.60 $) and the sum without it 3869.28 $ (total 6878.89 $); net without the best day 6274.21 $; перехай carried across the months: 2026-10 5, 2026-11 11, 2026-12 5.
- `edge:161` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.89 %); worst 3-month stretch 77.84 % of D0; best month October 2026 (3292.58 $) and the sum without it 4491.10 $ (total 7783.68 $); net without the best day 7106.30 $; перехай carried across the months: 2026-10 5, 2026-11 8, 2026-12 9.
- `edge:162` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (18.52 %); worst 3-month stretch 81.06 % of D0; best month October 2026 (3451.88 $) and the sum without it 4654.38 $ (total 8106.26 $); net without the best day 7420.71 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 4.
- `edge:163` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.22 %); worst 3-month stretch 64.54 % of D0; best month October 2026 (3162.91 $) and the sum without it 3291.50 $ (total 6454.41 $); net without the best day 5978.35 $; перехай carried across the months: 2026-10 4, 2026-11 8, 2026-12 2.
- `edge:164` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.52 %); worst 3-month stretch 68.54 % of D0; best month October 2026 (3108.30 $) and the sum without it 3745.24 $ (total 6853.54 $); net without the best day 6241.92 $; перехай carried across the months: 2026-10 6, 2026-11 5, 2026-12 7.
- `edge:165` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.12 %); worst 3-month stretch 74.38 % of D0; best month October 2026 (3253.67 $) and the sum without it 4184.22 $ (total 7437.90 $); net without the best day 6815.12 $; перехай carried across the months: 2026-10 6, 2026-11 5, 2026-12 3.
- `edge:166` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.25 %); worst 3-month stretch 76.77 % of D0; best month October 2026 (3733.10 $) and the sum without it 3944.31 $ (total 7677.41 $); net without the best day 7112.67 $; перехай carried across the months: 2026-10 4, 2026-11 8, 2026-12 2.
- `edge:167` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.10 %); worst 3-month stretch 65.48 % of D0; best month October 2026 (3017.68 $) and the sum without it 3529.94 $ (total 6547.62 $); net without the best day 5926.44 $; перехай carried across the months: 2026-10 6, 2026-11 5, 2026-12 7.
- `edge:168` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.44 %); worst 3-month stretch 63.06 % of D0; best month October 2026 (2813.07 $) and the sum without it 3492.66 $ (total 6305.73 $); net without the best day 5726.09 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 4.
- `edge:169` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (18.03 %); worst 3-month stretch 78.46 % of D0; best month October 2026 (4133.75 $) and the sum without it 3712.71 $ (total 7846.46 $); net without the best day 7192.95 $; перехай carried across the months: 2026-10 5, 2026-11 15, 2026-12 4.
- `edge:170` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.18 %); worst 3-month stretch 83.20 % of D0; best month October 2026 (3976.73 $) and the sum without it 4342.87 $ (total 8319.61 $); net without the best day 7559.65 $; перехай carried across the months: 2026-10 5, 2026-11 7, 2026-12 10.
- `edge:171` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (20.22 %); worst 3-month stretch 85.56 % of D0; best month October 2026 (4198.47 $) and the sum without it 4357.57 $ (total 8556.04 $); net without the best day 7792.42 $; перехай carried across the months: 2026-10 5, 2026-11 14, 2026-12 5.
- `edge:172` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.29 %); worst 3-month stretch 68.32 % of D0; best month October 2026 (3293.93 $) and the sum without it 3538.36 $ (total 6832.29 $); net without the best day 6223.32 $; перехай carried across the months: 2026-10 5, 2026-11 12, 2026-12 5.
- `edge:173` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.91 %); worst 3-month stretch 74.48 % of D0; best month October 2026 (3200.74 $) and the sum without it 4246.99 $ (total 7447.72 $); net without the best day 6783.32 $; перехай carried across the months: 2026-10 5, 2026-11 8, 2026-12 9.
- `edge:174` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.54 %); worst 3-month stretch 77.87 % of D0; best month October 2026 (3353.86 $) and the sum without it 4433.43 $ (total 7787.29 $); net without the best day 7097.29 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 4.
- `edge:175` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.50 %); worst 3-month stretch 61.23 % of D0; best month October 2026 (2950.56 $) and the sum without it 3172.24 $ (total 6122.80 $); net without the best day 5667.02 $; перехай carried across the months: 2026-10 5, 2026-11 8, 2026-12 2.
- `edge:176` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.70 %); worst 3-month stretch 66.39 % of D0; best month October 2026 (3138.85 $) and the sum without it 3499.79 $ (total 6638.63 $); net without the best day 6037.03 $; перехай carried across the months: 2026-10 5, 2026-11 5, 2026-12 8.
- `edge:177` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.29 %); worst 3-month stretch 72.41 % of D0; best month October 2026 (3299.06 $) and the sum without it 3941.77 $ (total 7240.83 $); net without the best day 6606.87 $; перехай carried across the months: 2026-10 4, 2026-11 5, 2026-12 5.
- `edge:178` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.55 %); worst 3-month stretch 72.85 % of D0; best month October 2026 (3553.49 $) and the sum without it 3731.24 $ (total 7284.73 $); net without the best day 6730.41 $; перехай carried across the months: 2026-10 6, 2026-11 8, 2026-12 2.
- `edge:179` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.34 %); worst 3-month stretch 64.46 % of D0; best month October 2026 (3059.15 $) and the sum without it 3386.61 $ (total 6445.76 $); net without the best day 5833.33 $; перехай carried across the months: 2026-10 5, 2026-11 5, 2026-12 7.
- `edge:180` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.84 %); worst 3-month stretch 62.55 % of D0; best month October 2026 (2876.20 $) and the sum without it 3379.10 $ (total 6255.30 $); net without the best day 5658.14 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 4.
- `edge:181` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (23.94 %); worst 3-month stretch 91.27 % of D0; best month October 2026 (4249.13 $) and the sum without it 4878.18 $ (total 9127.31 $); net without the best day 8382.33 $; перехай carried across the months: 2026-10 6, 2026-11 14, 2026-12 3.
- `edge:182` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (23.12 %); worst 3-month stretch 95.76 % of D0; best month October 2026 (4344.93 $) and the sum without it 5231.22 $ (total 9576.15 $); net without the best day 8733.49 $; перехай carried across the months: 2026-10 6, 2026-11 10, 2026-12 6.
- `edge:183` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (24.50 %); worst 3-month stretch 100.41 % of D0; best month October 2026 (4733.42 $) and the sum without it 5307.96 $ (total 10041.38 $); net without the best day 9206.60 $; перехай carried across the months: 2026-10 7, 2026-11 10, 2026-12 6.
- `edge:184` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (13.57 %); worst 3-month stretch 86.79 % of D0; best month October 2026 (4433.87 $) and the sum without it 4244.87 $ (total 8678.74 $); net without the best day 7907.47 $; перехай carried across the months: 2026-10 5, 2026-11 7, 2026-12 6.
- `edge:185` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (20.57 %); worst 3-month stretch 94.00 % of D0; best month October 2026 (4232.42 $) and the sum without it 5167.37 $ (total 9399.79 $); net without the best day 8645.66 $; перехай carried across the months: 2026-10 6, 2026-11 10, 2026-12 5.
- `edge:186` phase 500 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (29.94 %); worst 3-month stretch 94.86 % of D0; best month October 2026 (3293.39 $) and the sum without it 6192.85 $ (total 9486.24 $); net without the best day 8478.41 $; перехай carried across the months: 2026-10 5, 2026-11 7, 2026-12 2.
- `edge:187` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.47 %); worst 3-month stretch 78.41 % of D0; best month October 2026 (3793.10 $) and the sum without it 4047.70 $ (total 7840.80 $); net without the best day 7156.00 $; перехай carried across the months: 2026-10 4, 2026-11 4, 2026-12 3.
- `edge:188` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.49 %); worst 3-month stretch 81.83 % of D0; best month October 2026 (3773.78 $) and the sum without it 4408.95 $ (total 8182.74 $); net without the best day 7406.71 $; перехай carried across the months: 2026-10 5, 2026-11 4, 2026-12 5.
- `edge:189` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.22 %); worst 3-month stretch 88.41 % of D0; best month October 2026 (3890.15 $) and the sum without it 4950.68 $ (total 8840.83 $); net without the best day 8124.99 $; перехай carried across the months: 2026-10 5, 2026-11 4, 2026-12 3.
- `edge:190` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.31 %); worst 3-month stretch 92.41 % of D0; best month October 2026 (4305.72 $) and the sum without it 4935.27 $ (total 9240.99 $); net without the best day 8579.96 $; перехай carried across the months: 2026-10 4, 2026-11 2, 2026-12 3.
- `edge:191` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.84 %); worst 3-month stretch 79.41 % of D0; best month October 2026 (3705.04 $) and the sum without it 4236.27 $ (total 7941.30 $); net without the best day 7195.34 $; перехай carried across the months: 2026-10 5, 2026-11 2, 2026-12 5.
- `edge:192` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.82 %); worst 3-month stretch 76.04 % of D0; best month October 2026 (3429.25 $) and the sum without it 4174.59 $ (total 7603.84 $); net without the best day 6891.66 $; перехай carried across the months: 2026-10 7, 2026-11 4, 2026-12 4.
- `edge:193` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (23.39 %); worst 3-month stretch 87.91 % of D0; best month October 2026 (4048.48 $) and the sum without it 4742.47 $ (total 8790.94 $); net without the best day 8044.53 $; перехай carried across the months: 2026-10 7, 2026-11 14, 2026-12 3.
- `edge:194` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (22.69 %); worst 3-month stretch 92.93 % of D0; best month October 2026 (4131.73 $) and the sum without it 5160.93 $ (total 9292.66 $); net without the best day 8448.57 $; перехай carried across the months: 2026-10 6, 2026-11 4, 2026-12 6.
- `edge:195` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (24.68 %); worst 3-month stretch 95.71 % of D0; best month October 2026 (4487.22 $) and the sum without it 5083.38 $ (total 9570.59 $); net without the best day 8712.33 $; перехай carried across the months: 2026-10 5, 2026-11 10, 2026-12 5.
- `edge:196` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (12.20 %); worst 3-month stretch 78.11 % of D0; best month October 2026 (4007.43 $) and the sum without it 3803.36 $ (total 7810.79 $); net without the best day 7056.35 $; перехай carried across the months: 2026-10 5, 2026-11 7, 2026-12 5.
- `edge:197` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.05 %); worst 3-month stretch 86.57 % of D0; best month October 2026 (3586.33 $) and the sum without it 5070.51 $ (total 8656.84 $); net without the best day 7980.27 $; перехай carried across the months: 2026-10 5, 2026-11 7, 2026-12 7.
- `edge:198` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (19.34 %); worst 3-month stretch 90.02 % of D0; best month October 2026 (3746.09 $) and the sum without it 5255.74 $ (total 9001.83 $); net without the best day 8292.21 $; перехай carried across the months: 2026-10 6, 2026-11 5, 2026-12 3.
- `edge:199` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.68 %); worst 3-month stretch 70.31 % of D0; best month October 2026 (3575.99 $) and the sum without it 3454.77 $ (total 7030.76 $); net without the best day 6495.09 $; перехай carried across the months: 2026-10 4, 2026-11 4, 2026-12 3.
- `edge:200` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.42 %); worst 3-month stretch 74.00 % of D0; best month October 2026 (3490.62 $) and the sum without it 3909.67 $ (total 7400.30 $); net without the best day 6773.62 $; перехай carried across the months: 2026-10 5, 2026-11 4, 2026-12 5.
- `edge:201` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.47 %); worst 3-month stretch 80.56 % of D0; best month October 2026 (3625.93 $) and the sum without it 4430.31 $ (total 8056.24 $); net without the best day 7399.59 $; перехай carried across the months: 2026-10 5, 2026-11 4, 2026-12 3.
- `edge:202` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.00 %); worst 3-month stretch 82.77 % of D0; best month October 2026 (4037.03 $) and the sum without it 4240.34 $ (total 8277.37 $); net without the best day 7713.64 $; перехай carried across the months: 2026-10 4, 2026-11 4, 2026-12 3.
- `edge:203` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.84 %); worst 3-month stretch 72.09 % of D0; best month October 2026 (3431.03 $) and the sum without it 3777.66 $ (total 7208.70 $); net without the best day 6586.66 $; перехай carried across the months: 2026-10 6, 2026-11 4, 2026-12 5.
- `edge:204` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.53 %); worst 3-month stretch 72.01 % of D0; best month October 2026 (3362.16 $) and the sum without it 3838.59 $ (total 7200.75 $); net without the best day 6585.81 $; перехай carried across the months: 2026-10 6, 2026-11 4, 2026-12 4.
- `edge:205` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (20.77 %); worst 3-month stretch 83.42 % of D0; best month October 2026 (4037.12 $) and the sum without it 4304.77 $ (total 8341.90 $); net without the best day 7686.23 $; перехай carried across the months: 2026-10 5, 2026-11 14, 2026-12 3.
- `edge:206` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (20.94 %); worst 3-month stretch 90.30 % of D0; best month October 2026 (4207.94 $) and the sum without it 4822.36 $ (total 9030.30 $); net without the best day 8280.55 $; перехай carried across the months: 2026-10 5, 2026-11 10, 2026-12 6.
- `edge:207` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (23.84 %); worst 3-month stretch 93.49 % of D0; best month October 2026 (4439.70 $) and the sum without it 4909.65 $ (total 9349.35 $); net without the best day 8482.27 $; перехай carried across the months: 2026-10 5, 2026-11 14, 2026-12 5.
- `edge:208` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (11.18 %); worst 3-month stretch 72.94 % of D0; best month October 2026 (3915.56 $) and the sum without it 3378.57 $ (total 7294.13 $); net without the best day 6570.29 $; перехай carried across the months: 2026-10 5, 2026-11 12, 2026-12 11.
- `edge:209` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.71 %); worst 3-month stretch 81.38 % of D0; best month October 2026 (3467.45 $) and the sum without it 4670.88 $ (total 8138.32 $); net without the best day 7466.74 $; перехай carried across the months: 2026-10 5, 2026-11 8, 2026-12 7.
- `edge:210` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (20.28 %); worst 3-month stretch 85.82 % of D0; best month October 2026 (3634.73 $) and the sum without it 4947.49 $ (total 8582.22 $); net without the best day 7877.72 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 4.
- `edge:211` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.86 %); worst 3-month stretch 67.47 % of D0; best month October 2026 (3429.39 $) and the sum without it 3317.22 $ (total 6746.61 $); net without the best day 6244.58 $; перехай carried across the months: 2026-10 4, 2026-11 8, 2026-12 3.
- `edge:212` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.51 %); worst 3-month stretch 70.31 % of D0; best month October 2026 (3371.76 $) and the sum without it 3658.89 $ (total 7030.65 $); net without the best day 6423.62 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 5.
- `edge:213` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.89 %); worst 3-month stretch 77.01 % of D0; best month October 2026 (3524.33 $) and the sum without it 4176.30 $ (total 7700.63 $); net without the best day 7052.51 $; перехай carried across the months: 2026-10 6, 2026-11 5, 2026-12 4.
- `edge:214` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.48 %); worst 3-month stretch 80.07 % of D0; best month October 2026 (3904.35 $) and the sum without it 4102.84 $ (total 8007.19 $); net without the best day 7447.55 $; перехай carried across the months: 2026-10 4, 2026-11 8, 2026-12 3.
- `edge:215` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.61 %); worst 3-month stretch 68.47 % of D0; best month October 2026 (3295.32 $) and the sum without it 3551.41 $ (total 6846.73 $); net without the best day 6229.45 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 5.
- `edge:216` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.59 %); worst 3-month stretch 67.42 % of D0; best month October 2026 (3150.26 $) and the sum without it 3591.58 $ (total 6741.85 $); net without the best day 6140.41 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 4.
- `edge:217` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (19.74 %); worst 3-month stretch 80.56 % of D0; best month October 2026 (3913.56 $) and the sum without it 4142.30 $ (total 8055.86 $); net without the best day 7399.00 $; перехай carried across the months: 2026-10 5, 2026-11 14, 2026-12 4.
- `edge:218` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (19.13 %); worst 3-month stretch 87.09 % of D0; best month October 2026 (4068.35 $) and the sum without it 4640.98 $ (total 8709.34 $); net without the best day 7839.01 $; перехай carried across the months: 2026-10 5, 2026-11 7, 2026-12 10.
- `edge:219` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (22.21 %); worst 3-month stretch 88.52 % of D0; best month October 2026 (4207.40 $) and the sum without it 4644.79 $ (total 8852.19 $); net without the best day 7977.80 $; перехай carried across the months: 2026-10 5, 2026-11 14, 2026-12 5.
- `edge:220` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.73 %); worst 3-month stretch 68.79 % of D0; best month October 2026 (3009.60 $) and the sum without it 3869.28 $ (total 6878.89 $); net without the best day 6274.21 $; перехай carried across the months: 2026-10 5, 2026-11 11, 2026-12 5.
- `edge:221` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.89 %); worst 3-month stretch 77.84 % of D0; best month October 2026 (3292.58 $) and the sum without it 4491.10 $ (total 7783.68 $); net without the best day 7106.30 $; перехай carried across the months: 2026-10 5, 2026-11 8, 2026-12 9.
- `edge:222` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (18.52 %); worst 3-month stretch 81.06 % of D0; best month October 2026 (3451.88 $) and the sum without it 4654.38 $ (total 8106.26 $); net without the best day 7420.71 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 4.
- `edge:223` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.22 %); worst 3-month stretch 64.54 % of D0; best month October 2026 (3162.91 $) and the sum without it 3291.50 $ (total 6454.41 $); net without the best day 5978.35 $; перехай carried across the months: 2026-10 4, 2026-11 8, 2026-12 2.
- `edge:224` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.52 %); worst 3-month stretch 68.54 % of D0; best month October 2026 (3108.30 $) and the sum without it 3745.24 $ (total 6853.54 $); net without the best day 6241.92 $; перехай carried across the months: 2026-10 6, 2026-11 5, 2026-12 7.
- `edge:225` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.12 %); worst 3-month stretch 74.38 % of D0; best month October 2026 (3253.67 $) and the sum without it 4184.22 $ (total 7437.90 $); net without the best day 6815.12 $; перехай carried across the months: 2026-10 6, 2026-11 5, 2026-12 3.
- `edge:226` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.25 %); worst 3-month stretch 76.77 % of D0; best month October 2026 (3733.10 $) and the sum without it 3944.31 $ (total 7677.41 $); net without the best day 7112.67 $; перехай carried across the months: 2026-10 4, 2026-11 8, 2026-12 2.
- `edge:227` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.10 %); worst 3-month stretch 65.48 % of D0; best month October 2026 (3017.68 $) and the sum without it 3529.94 $ (total 6547.62 $); net without the best day 5926.44 $; перехай carried across the months: 2026-10 6, 2026-11 5, 2026-12 7.
- `edge:228` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.44 %); worst 3-month stretch 63.06 % of D0; best month October 2026 (2813.07 $) and the sum without it 3492.66 $ (total 6305.73 $); net without the best day 5726.09 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 4.
- `edge:229` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (18.03 %); worst 3-month stretch 78.46 % of D0; best month October 2026 (4133.75 $) and the sum without it 3712.71 $ (total 7846.46 $); net without the best day 7192.95 $; перехай carried across the months: 2026-10 5, 2026-11 15, 2026-12 4.
- `edge:230` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.18 %); worst 3-month stretch 83.20 % of D0; best month October 2026 (3976.73 $) and the sum without it 4342.87 $ (total 8319.61 $); net without the best day 7559.65 $; перехай carried across the months: 2026-10 5, 2026-11 7, 2026-12 10.
- `edge:231` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (20.22 %); worst 3-month stretch 85.56 % of D0; best month October 2026 (4198.47 $) and the sum without it 4357.57 $ (total 8556.04 $); net without the best day 7792.42 $; перехай carried across the months: 2026-10 5, 2026-11 14, 2026-12 5.
- `edge:232` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.29 %); worst 3-month stretch 68.32 % of D0; best month October 2026 (3293.93 $) and the sum without it 3538.36 $ (total 6832.29 $); net without the best day 6223.32 $; перехай carried across the months: 2026-10 5, 2026-11 12, 2026-12 5.
- `edge:233` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.91 %); worst 3-month stretch 74.48 % of D0; best month October 2026 (3200.74 $) and the sum without it 4246.99 $ (total 7447.72 $); net without the best day 6783.32 $; перехай carried across the months: 2026-10 5, 2026-11 8, 2026-12 9.
- `edge:234` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.54 %); worst 3-month stretch 77.87 % of D0; best month October 2026 (3353.86 $) and the sum without it 4433.43 $ (total 7787.29 $); net without the best day 7097.29 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 4.
- `edge:235` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.50 %); worst 3-month stretch 61.23 % of D0; best month October 2026 (2950.56 $) and the sum without it 3172.24 $ (total 6122.80 $); net without the best day 5667.02 $; перехай carried across the months: 2026-10 5, 2026-11 8, 2026-12 2.
- `edge:236` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.70 %); worst 3-month stretch 66.39 % of D0; best month October 2026 (3138.85 $) and the sum without it 3499.79 $ (total 6638.63 $); net without the best day 6037.03 $; перехай carried across the months: 2026-10 5, 2026-11 5, 2026-12 8.
- `edge:237` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.29 %); worst 3-month stretch 72.41 % of D0; best month October 2026 (3299.06 $) and the sum without it 3941.77 $ (total 7240.83 $); net without the best day 6606.87 $; перехай carried across the months: 2026-10 4, 2026-11 5, 2026-12 5.
- `edge:238` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.55 %); worst 3-month stretch 72.85 % of D0; best month October 2026 (3553.49 $) and the sum without it 3731.24 $ (total 7284.73 $); net without the best day 6730.41 $; перехай carried across the months: 2026-10 6, 2026-11 8, 2026-12 2.
- `edge:239` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.34 %); worst 3-month stretch 64.46 % of D0; best month October 2026 (3059.15 $) and the sum without it 3386.61 $ (total 6445.76 $); net without the best day 5833.33 $; перехай carried across the months: 2026-10 5, 2026-11 5, 2026-12 7.
- `edge:240` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.84 %); worst 3-month stretch 62.55 % of D0; best month October 2026 (2876.20 $) and the sum without it 3379.10 $ (total 6255.30 $); net without the best day 5658.14 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 4.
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

Trial count of the registration: 67941 (stage 1 16 384 + 1b 492 + 2 46 875 + stage 3 4 190, SPEC § 2). Realised in `cells.tsv`: 45039 cells of the tune stages (s1, s1b, s2, ring, controls, edge), 0 of stage 3; distinct fill sets (hash of the `fp_in` series) among the tune cells: 41517; distinct `canon` strings (the same trial counted once): 45029. Label: «best of ≤ 3 carried, selected from 45039 tune cells (distinct fill sets: 41517)».
