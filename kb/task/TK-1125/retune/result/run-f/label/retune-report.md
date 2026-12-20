# TK-1125 retune report — reducer output

**carried centre `s2:3916` (R2): S = 7.28 % of D0 per 30 days (worst tune block November 2026, phase band 7.72 … 11.18); the same-base live control: S = 3.15. Tune score of ONE cell chosen among 44849 — a direction, not a result.**

Inputs: cells `ctrl/cells.tsv, s1/cells.tsv, s1b/cells.tsv, s2/cells.tsv, s2r3/cells.tsv, ring/cells.tsv, /data/tk1125/retune-f/edge/cells.tsv` (44849 cells), book `ctrl/book.tsv, s1/book.tsv, s1b/book.tsv, s2/book.tsv, s2r3/book.tsv, ring/book.tsv, /data/tk1125/retune-f/edge/book.tsv` (439884 rows, 0 outside the spans), D0 = 10000 $ (no leverage), tune 2026-10-01..2026-12-18 (October 2026 / November 2026 / December 1–18 2026), check none yet; exposure guards (h), net $ per 1 000 $ of mean open notional pooled over the tune blocks: R3 guard 197350 = 0.9 × the median 219277 of the live control `ctrl:0`'s 4 parts (0 181110 / 250 218431 / 500 279176 / 750 220124); R2 guard 189319 = 0.9 × the median 210354 of the live control `ctrl:1`'s 4 parts (0 185411 / 250 234465 / 500 231184 / 750 189524).

**Note: 6 profile cell(s) (`prof:<centre>`) have no resolvable varied axis (the centre is not a cell of the same file, or the cell differs from it on ≠ 1 axes): left out of § 5**

**Note: READING NOT REGISTERED: bar (b) is 0 positions per 30 days (registered 100; 0 = never rejects); label only, `pos30_min` / `pos30_med` of `cells-scored.tsv` hold the number per cell**

## 1. Funnel (§ 6.1 admission, per cell; (a) – (e) in every phase of the cell, (h) on the median over its phases, (p) every part the book header lists is there)

| stage | cells | with book rows | admitted | fail (a) month ≥ 0 | fail (b) positions | fail (c) no top-3 coins | fail (d) end of tape | fail (e) peak ≤ D0 | fail (h) exposure | fail (p) a phase of the header missing | conditions n/a (cell × condition) | marked windows not joined (f) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| ctrl | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| edge | 51 | 51 | 48 | 0 | 0 | 0 | 3 | 0 | 0 | 0 | 0 | 0 |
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

### `edge:1` — cell of stage edge (, base r2:150:2.5:a0.275@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 8.11 · v2 mean score 14.17 · lowest block November 2026 (per-block m %/30 d: October 2026 23.37, November 2026 10.18, December 1–18 2026 17.39) · phases 4 · net per 1 000 $ mean open 587827 (guard 189319) · coins traded 42 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 23.69% | 22.93% | 2369.25 | 333.61 | 3.34% | 80.6 | 10.52 | 3 | 227 | 20 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 11.93% | 11.93% | 1192.95 | 230.12 | 2.30% | 74.1 | 10.95 | 4 | 166 | 21 | ×6 (AGTUSDT) | 6 |
| December 1–18 2026 | 18 | 10000 | 3500 | 9.01% | 15.01% | 900.79 | 220.53 | 2.21% | 71.2 | 8.84 | 3 | 111 | 18 | ×6 (ICNTUSDT) | 6 |
| all tune days | 79 | 10000 | 4000 | 44.63% | 16.95% | 4463.00 | 333.61 | 3.34% | 76.4 | 9.84 | 4 | 504 | 45 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 145.95 | -259.19 | 183, 4117.63 | 44, -1748.38 | 22.50 | -39.74 | 0.57 | 1800.19 (18.00%) | 765.61 (7.66%) | AINUSDT |
| November 2026 | 143.01 | -230.12 | 123, 2302.29 | 43, -1109.33 | 18.72 | -25.80 | 0.73 | 990.19 (9.90%) | 649.70 (6.50%) | AINUSDT |
| December 1–18 2026 | 236.60 | -189.29 | 79, 1696.83 | 32, -796.04 | 21.48 | -24.88 | 0.86 | 543.35 (5.43%) | 232.38 (2.32%) | LYNUSDT |
| all tune days | 236.60 | -259.19 | 385, 8116.75 | 119, -3653.75 | 21.08 | -30.70 | 0.69 | 3676.98 (36.77%) | 2385.20 (23.85%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 447 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 287922 | 8.2 | 106.01 | 4 |
| November 2026 | 332 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 30.0 | 168320 | 7.1 | 71.86 | 1 |
| December 1–18 2026 | 204 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.35 | 0.00 | 30.0 | 124811 | 7.2 | 88.31 | 5 |
| all tune days | 983 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 589962 | 7.6 | 90.80 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 22.19 / 24.15 / 33.29; November 2026 7.79 / 10.18 / 11.93; December 1–18 2026 6.64 / 10.43 / 12.71; 

### `edge:2` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 8.84 · v2 mean score 14.63 · lowest block November 2026 (per-block m %/30 d: October 2026 22.88, November 2026 10.17, December 1–18 2026 17.54) · phases 4 · net per 1 000 $ mean open 595809 (guard 189319) · coins traded 41 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 23.54% | 22.78% | 2353.57 | 333.61 | 3.34% | 81.1 | 10.63 | 3 | 217 | 20 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 11.20% | 11.20% | 1120.14 | 230.12 | 2.30% | 73.6 | 10.40 | 4 | 159 | 20 | ×6 (AGTUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 3500 | 9.32% | 15.53% | 931.97 | 197.07 | 1.97% | 71.6 | 9.35 | 3 | 109 | 18 | ×5 (ICNTUSDT) | 6 |
| all tune days | 79 | 10000 | 4000 | 44.06% | 16.73% | 4405.68 | 333.61 | 3.34% | 76.5 | 9.87 | 4 | 485 | 44 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 145.95 | -259.19 | 176, 4013.90 | 41, -1660.33 | 22.81 | -40.50 | 0.56 | 1789.60 (17.90%) | 700.62 (7.01%) | AGTUSDT |
| November 2026 | 143.01 | -230.12 | 117, 2220.81 | 42, -1100.67 | 18.98 | -26.21 | 0.72 | 919.82 (9.20%) | 598.76 (5.99%) | AINUSDT |
| December 1–18 2026 | 236.60 | -165.84 | 78, 1692.92 | 31, -760.95 | 21.70 | -24.55 | 0.88 | 572.94 (5.73%) | 255.26 (2.55%) | LYNUSDT |
| all tune days | 236.60 | -259.19 | 371, 7927.63 | 114, -3521.95 | 21.37 | -30.89 | 0.69 | 3615.39 (36.15%) | 2326.09 (23.26%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 424 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 297771 | 7.9 | 111.02 | 4 |
| November 2026 | 320 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 30.0 | 162062 | 6.9 | 70.01 | 1 |
| December 1–18 2026 | 201 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.35 | 0.00 | 25.0 | 132382 | 7.0 | 92.73 | 5 |
| all tune days | 945 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 601019 | 7.3 | 93.24 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 22.08 / 23.64 / 32.48; November 2026 8.54 / 10.17 / 11.20; December 1–18 2026 7.90 / 10.53 / 12.96; 

### `edge:3` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 9.56 · v2 mean score 15.84 · lowest block November 2026 (per-block m %/30 d: October 2026 22.96, November 2026 10.67, December 1–18 2026 18.85) · phases 4 · net per 1 000 $ mean open 657483 (guard 189319) · coins traded 41 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 22.91% | 22.17% | 2291.41 | 333.61 | 3.34% | 81.0 | 10.95 | 3 | 200 | 19 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 11.09% | 11.09% | 1109.00 | 349.90 | 3.50% | 76.2 | 9.16 | 4 | 151 | 20 | ×6 (AGTUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 3500 | 10.86% | 18.10% | 1086.10 | 70.89 | 0.71% | 73.5 | 11.96 | 2 | 102 | 18 | ×5 (ATUSDT) | 4 |
| all tune days | 79 | 10000 | 4000 | 44.87% | 17.04% | 4486.51 | 349.90 | 3.50% | 77.7 | 10.39 | 4 | 453 | 43 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 145.95 | -259.19 | 162, 3816.67 | 38, -1525.26 | 23.56 | -40.14 | 0.59 | 1704.57 (17.05%) | 642.40 (6.42%) | QUSDT |
| November 2026 | 143.01 | -349.90 | 115, 2233.65 | 36, -1124.66 | 19.42 | -31.24 | 0.62 | 913.09 (9.13%) | 576.47 (5.76%) | AINUSDT |
| December 1–18 2026 | 236.60 | -61.65 | 75, 1615.38 | 27, -529.28 | 21.54 | -19.60 | 1.10 | 734.91 (7.35%) | 406.98 (4.07%) | LYNUSDT |
| all tune days | 236.60 | -349.90 | 352, 7665.71 | 101, -3179.20 | 21.78 | -31.48 | 0.69 | 3738.21 (37.38%) | 2418.98 (24.19%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 391 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 302436 | 7.6 | 117.21 | 4 |
| November 2026 | 301 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 30.0 | 169287 | 6.6 | 73.69 | 4 |
| December 1–18 2026 | 185 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.35 | 0.00 | 25.0 | 172894 | 6.3 | 117.42 | 1 |
| all tune days | 877 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 650965 | 6.9 | 102.31 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 22.91 / 23.72 / 32.24; November 2026 8.90 / 10.67 / 11.12; December 1–18 2026 8.75 / 11.31 / 14.52; 

### `edge:4` — cell of stage edge (, base r2:75:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 18.91 · v2 mean score 26.87 · lowest block November 2026 (per-block m %/30 d: October 2026 38.06, November 2026 22.45, December 1–18 2026 33.03) · phases 4 · net per 1 000 $ mean open 554514 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 36.71% | 35.53% | 3671.41 | 400.38 | 4.00% | 77.1 | 12.82 | 4 | 432 | 46 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 20.87% | 20.87% | 2087.38 | 617.60 | 6.18% | 75.0 | 8.82 | 7 | 344 | 40 | ×8 (AKEUSDT) | 3 (open at the end) |
| December 1–18 2026 | 18 | 10000 | 5000 | 20.72% | 34.53% | 2071.86 | 495.46 | 4.95% | 73.5 | 10.12 | 3 | 234 | 40 | ×7 (AVAAIUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 78.31% | 29.74% | 7830.65 | 617.60 | 6.18% | 75.5 | 10.71 | 7 | 1010 | 85 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 187.28 | -278.39 | 333, 7469.63 | 99, -3798.22 | 22.43 | -38.37 | 0.58 | 2808.40 (28.08%) | 1696.78 (16.97%) | AGTUSDT |
| November 2026 | 122.39 | -308.64 | 258, 4881.65 | 86, -2794.27 | 18.92 | -32.49 | 0.58 | 1752.13 (17.52%) | 1187.23 (11.87%) | EVAAUSDT |
| December 1–18 2026 | 407.28 | -259.69 | 172, 3685.39 | 62, -1613.53 | 21.43 | -26.02 | 0.82 | 1313.99 (13.14%) | 866.88 (8.67%) | LYNUSDT |
| all tune days | 407.28 | -308.64 | 763, 16036.67 | 247, -8206.02 | 21.02 | -33.22 | 0.63 | 6559.67 (65.60%) | 4940.11 (49.40%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 872 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 40.0 | 237971 | 15.4 | 84.21 | 3 |
| November 2026 | 693 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 40.0 | 148775 | 14.0 | 60.24 | 2 (open) |
| December 1–18 2026 | 437 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 35.0 | 135404 | 15.3 | 94.82 | 3 |
| all tune days | 2002 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 40.0 | 526664 | 14.9 | 78.23 | 6 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 35.45 / 39.32 / 48.91; November 2026 20.16 / 22.45 / 26.17; December 1–18 2026 11.47 / 19.82 / 23.66; 

### `edge:5` — cell of stage edge (, base r2:75:2.5:a0.275@2:10:1:1:4320:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 15.10 · v2 mean score 22.60 · lowest block November 2026 (per-block m %/30 d: October 2026 28.24, November 2026 17.13, December 1–18 2026 28.55) · phases 4 · net per 1 000 $ mean open 614402 (guard 189319) · coins traded 47 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 27.98% | 27.07% | 2797.65 | 333.61 | 3.34% | 79.3 | 11.82 | 3 | 299 | 27 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 18.21% | 18.21% | 1821.10 | 370.10 | 3.70% | 72.8 | 10.47 | 5 | 232 | 24 | ×8 (PORTALUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.59% | 29.31% | 1758.55 | 221.71 | 2.22% | 71.8 | 9.37 | 3 | 149 | 22 | ×7 (POWERUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 63.77% | 24.22% | 6377.30 | 370.10 | 3.70% | 75.4 | 10.48 | 5 | 680 | 53 | ×8 (QUSDT) | 5 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 145.95 | -278.39 | 237, 5262.10 | 62, -2464.45 | 22.20 | -39.75 | 0.56 | 2014.90 (20.15%) | 985.72 (9.86%) | AGTUSDT |
| November 2026 | 122.39 | -308.64 | 169, 3569.56 | 63, -1748.46 | 21.12 | -27.75 | 0.76 | 1476.09 (14.76%) | 962.20 (9.62%) | AKEUSDT |
| December 1–18 2026 | 407.28 | -189.29 | 107, 2757.77 | 42, -999.22 | 25.77 | -23.79 | 1.08 | 1000.68 (10.01%) | 586.22 (5.86%) | LYNUSDT |
| all tune days | 407.28 | -308.64 | 513, 11589.44 | 167, -5212.14 | 22.59 | -31.21 | 0.72 | 5204.80 (52.05%) | 3682.49 (36.82%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 608 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 254444 | 11.0 | 92.03 | 4 |
| November 2026 | 480 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 183546 | 9.9 | 75.88 | 1 (open) |
| December 1–18 2026 | 286 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.00 | 35.0 | 178770 | 9.8 | 122.98 | 3 |
| all tune days | 1374 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.00 | 40.0 | 617737 | 10.3 | 92.83 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 27.95 / 29.18 / 40.33; November 2026 14.14 / 17.13 / 18.21; December 1–18 2026 12.28 / 17.13 / 21.06; 

### `edge:6` — cell of stage edge (, base r2:75:2.5:a0.275@2:10:1:1:5760:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 11.95 · v2 mean score 20.51 · lowest block November 2026 (per-block m %/30 d: October 2026 30.31, November 2026 14.74, December 1–18 2026 25.47) · phases 4 · net per 1 000 $ mean open 557952 (guard 189319) · coins traded 49 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 30.79% | 29.80% | 3079.39 | 333.61 | 3.34% | 79.7 | 12.36 | 3 | 305 | 28 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 15.04% | 15.04% | 1504.04 | 610.46 | 6.10% | 72.5 | 6.76 | 6 | 258 | 27 | ×8 (AKEUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.70% | 26.17% | 1570.48 | 392.41 | 3.92% | 71.8 | 7.89 | 3 | 156 | 23 | ×7 (POWERUSDT) | 7 |
| all tune days | 79 | 10000 | 5000 | 61.54% | 23.37% | 6153.91 | 610.46 | 6.10% | 75.4 | 9.10 | 6 | 719 | 56 | ×8 (QUSDT) | 17 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 145.95 | -278.39 | 243, 5543.85 | 62, -2464.45 | 22.81 | -39.75 | 0.57 | 2296.64 (22.97%) | 1120.02 (11.20%) | AGTUSDT |
| November 2026 | 122.39 | -308.64 | 187, 3855.02 | 71, -2350.99 | 20.62 | -33.11 | 0.62 | 1231.84 (12.32%) | 792.26 (7.92%) | AGTUSDT |
| December 1–18 2026 | 407.28 | -259.69 | 112, 2840.23 | 44, -1269.75 | 25.36 | -28.86 | 0.88 | 812.61 (8.13%) | 384.98 (3.85%) | LYNUSDT |
| all tune days | 407.28 | -308.64 | 542, 12239.10 | 177, -6085.19 | 22.58 | -34.38 | 0.66 | 4970.11 (49.70%) | 3361.60 (33.62%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 629 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 276121 | 11.2 | 97.91 | 4 |
| November 2026 | 541 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 40.0 | 133012 | 11.3 | 55.60 | 1 (open) |
| December 1–18 2026 | 301 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 35.0 | 145002 | 10.8 | 104.35 | 4 |
| all tune days | 1471 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 40.0 | 552515 | 11.1 | 83.67 | 15 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 29.50 / 31.32 / 41.96; November 2026 10.55 / 14.74 / 16.13; December 1–18 2026 7.77 / 15.28 / 19.70; 

### `edge:7` — cell of stage edge (, base r2:75:2.5:a0.275@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 13.71 · v2 mean score 25.78 · lowest block November 2026 (per-block m %/30 d: October 2026 30.50, November 2026 19.37, December 1–18 2026 33.66) · phases 4 · net per 1 000 $ mean open 231306 (guard 189319) · coins traded 42 · netted 3.8 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/pass/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.01% | 30.98% | 3201.22 | 444.70 | 4.45% | 79.0 | 15.81 | 4 | 262 | 23 | ×8 (QUSDT) | 3 |
| November 2026 | 30 | 10000 | 3500 | 21.42% | 21.42% | 2141.70 | 331.18 | 3.31% | 73.5 | 8.79 | 4 | 181 | 18 | ×7 (PORTALUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 13.83% | 23.05% | 1383.10 | 633.38 | 6.33% | 77.8 | 4.64 | 3 | 117 | 18 | ×10 (POWERUSDT) | 11 |
| all tune days | 79 | 10000 | 5000 | 67.26% | 25.54% | 6726.02 | 633.38 | 6.33% | 77.0 | 8.46 | 4 | 560 | 42 | ×10 (POWERUSDT) | 11 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 154.13 | -375.19 | 207, 5622.73 | 55, -2421.51 | 27.16 | -44.03 | 0.62 | 2410.12 (24.10%) | 1128.97 (11.29%) | QUSDT |
| November 2026 | 234.87 | -198.06 | 133, 4001.32 | 48, -1859.61 | 30.09 | -38.74 | 0.78 | 1363.75 (13.64%) | 480.30 (4.80%) | PORTALUSDT |
| December 1–18 2026 | 435.58 | -557.10 | 91, 3015.77 | 26, -1632.67 | 33.14 | -62.79 | 0.53 | 531.44 (5.31%) | 122.90 (1.23%) | LYNUSDT |
| all tune days | 435.58 | -557.10 | 431, 12639.82 | 129, -5913.80 | 29.33 | -45.84 | 0.64 | 5703.98 (57.04%) | 4083.04 (40.83%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 503 | 1.19 | 14.36 | 4.37 | 1.49 | none | 0.00 | 0.40 | 0.10 | 40.0 | 104675 | 30.6 | 127.28 | 0 |
| November 2026 | 347 | 2.02 | 3.32 | 4.61 | 12.99 | none | 0.00 | 0.35 | 0.10 | 35.0 | 78728 | 27.2 | 123.44 | 4 |
| December 1–18 2026 | 233 | 6.87 | 32.14 | 1.72 | 0.66 | none | 0.00 | 0.50 | 0.10 | 50.0 | 43480 | 31.8 | 118.72 | 10 |
| all tune days | 1083 | 2.68 | 14.50 | 3.88 | 4.71 | none | 0.00 | 0.50 | 0.10 | 50.0 | 227392 | 29.6 | 124.21 | 10 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 22.95 / 31.52 / 37.85; November 2026 13.91 / 19.37 / 25.22; December 1–18 2026 13.83 / 20.20 / 29.10; 

### `edge:8` — cell of stage edge (, base r2:75:2.5:a0.275@2:10:1:1:2880:2;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 10.41 · v2 mean score 21.90 · lowest block November 2026 (per-block m %/30 d: October 2026 27.99, November 2026 15.87, December 1–18 2026 29.32) · phases 4 · net per 1 000 $ mean open 371817 (guard 189319) · coins traded 44 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `500` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 5000 | 23.52% | 22.76% | 2351.98 | 689.16 | 6.89% | 80.1 | 7.43 | 4 | 271 | 25 | ×10 (1000000BOBUSDT) | 4 |
| November 2026 | 30 | 10000 | 4000 | 13.90% | 13.90% | 1390.41 | 344.66 | 3.45% | 76.9 | 8.40 | 3 | 169 | 21 | ×6 (AGTUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 4500 | 22.18% | 36.96% | 2217.53 | 201.77 | 2.02% | 76.6 | 8.76 | 2 | 137 | 20 | ×6 (CLOUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 59.60% | 22.63% | 5959.91 | 689.16 | 6.89% | 78.3 | 7.67 | 4 | 577 | 49 | ×10 (1000000BOBUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 221.48 | -355.56 | 217, 5734.68 | 54, -3382.71 | 26.43 | -62.64 | 0.42 | 1579.48 (15.79%) | 449.98 (4.50%) | AINUSDT |
| November 2026 | 153.03 | -327.48 | 130, 3144.93 | 39, -1754.53 | 24.19 | -44.99 | 0.54 | 1089.42 (10.89%) | 527.71 (5.28%) | AGTUSDT |
| December 1–18 2026 | 449.51 | -197.09 | 105, 3221.16 | 32, -1003.63 | 30.68 | -31.36 | 0.98 | 1095.41 (10.95%) | 673.00 (6.73%) | LYNUSDT |
| all tune days | 449.51 | -355.56 | 452, 12100.77 | 125, -6140.86 | 26.77 | -49.13 | 0.54 | 4866.81 (48.67%) | 3150.99 (31.51%) | LYNUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 579 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 50.0 | 110672 | 21.3 | 81.24 | 1 |
| November 2026 | 348 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 30.0 | 92472 | 15.0 | 79.91 | 5 |
| December 1–18 2026 | 257 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.05 | 30.0 | 149664 | 14.8 | 172.57 | 3 |
| all tune days | 1184 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.10 | 50.0 | 342029 | 17.4 | 100.67 | 5 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 23.52 / 28.92 / 33.29; November 2026 8.53 / 15.87 / 19.46; December 1–18 2026 14.06 / 17.59 / 22.18; 

### `edge:9` — cell of stage edge (, base r2:75:2.5:a0.275@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=5400;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 7.76 · v2 mean score 18.95 · lowest block November 2026 (per-block m %/30 d: October 2026 31.94, November 2026 12.01, December 1–18 2026 15.59) · phases 4 · net per 1 000 $ mean open 409587 (guard 189319) · coins traded 48 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 3000 | 34.77% | 33.65% | 3477.06 | 761.49 | 7.61% | 77.5 | 10.38 | 4 | 374 | 26 | ×6 (AGTUSDT) | 4 |
| November 2026 | 30 | 10000 | 4000 | 12.56% | 12.56% | 1255.79 | 436.25 | 4.36% | 75.7 | 5.66 | 4 | 239 | 21 | ×6 (AGTUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 4500 | 7.51% | 12.52% | 751.39 | 532.81 | 5.33% | 72.6 | 3.42 | 3 | 168 | 22 | ×5 (AGTUSDT) | 7 |
| all tune days | 79 | 10000 | 4500 | 54.84% | 20.83% | 5484.24 | 761.49 | 7.61% | 75.9 | 6.91 | 4 | 781 | 51 | ×6 (AGTUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 210.53 | -622.56 | 290, 6530.36 | 84, -3053.30 | 22.52 | -36.35 | 0.62 | 2263.82 (22.64%) | 951.07 (9.51%) | QUSDT |
| November 2026 | 143.65 | -323.74 | 181, 3571.26 | 58, -2315.47 | 19.73 | -39.92 | 0.49 | 888.74 (8.89%) | 438.72 (4.39%) | AINUSDT |
| December 1–18 2026 | 211.06 | -419.87 | 122, 2765.72 | 46, -2014.33 | 22.67 | -43.79 | 0.52 | 256.68 (2.57%) | -123.31 (-1.23%) | LYNUSDT |
| all tune days | 211.06 | -622.56 | 593, 12867.34 | 188, -7383.10 | 21.70 | -39.27 | 0.55 | 4271.00 (42.71%) | 2344.40 (23.44%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 728 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.30 | 0.05 | 30.0 | 264419 | 13.1 | 95.52 | 3 |
| November 2026 | 474 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 30.0 | 94414 | 13.3 | 52.99 | 6 |
| December 1–18 2026 | 310 | 0.32 | 24.44 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.05 | 25.0 | 56428 | 13.3 | 48.48 | 1 |
| all tune days | 1512 | 0.07 | 3.35 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.05 | 30.0 | 414060 | 13.2 | 72.54 | 1 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 27.46 / 33.01 / 39.13; November 2026 7.16 / 12.01 / 12.56; December 1–18 2026 5.07 / 9.36 / 14.80; 

### `edge:10` — cell of stage edge (, base r2:75:2.5:a0.275@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=7200;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 9.23 · v2 mean score 19.55 · lowest block November 2026 (per-block m %/30 d: October 2026 34.38, November 2026 11.84, December 1–18 2026 17.23) · phases 4 · net per 1 000 $ mean open 368928 (guard 189319) · coins traded 51 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 5000 | 40.22% | 38.92% | 4022.22 | 375.25 | 3.75% | 81.9 | 11.67 | 3 | 375 | 25 | ×10 (AINUSDT) | 4 |
| November 2026 | 30 | 10000 | 3500 | 10.36% | 10.36% | 1035.72 | 485.01 | 4.85% | 74.2 | 5.15 | 4 | 256 | 20 | ×7 (AINUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 5000 | 7.34% | 12.23% | 734.09 | 970.42 | 9.70% | 73.8 | 2.78 | 4 | 164 | 23 | ×10 (POWERUSDT) | 13 |
| all tune days | 79 | 10000 | 5000 | 57.92% | 22.00% | 5792.03 | 970.42 | 9.70% | 77.7 | 6.79 | 4 | 795 | 51 | ×10 (AINUSDT) | 13 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 169.25 | -313.31 | 307, 6609.72 | 68, -2587.50 | 21.53 | -38.05 | 0.57 | 2656.86 (26.57%) | 1213.19 (12.13%) | QUSDT |
| November 2026 | 156.27 | -251.52 | 190, 4115.09 | 66, -3079.37 | 21.66 | -46.66 | 0.46 | 578.22 (5.78%) | -50.09 (-0.50%) | AKEUSDT |
| December 1–18 2026 | 435.58 | -417.22 | 121, 3064.84 | 43, -2330.75 | 25.33 | -54.20 | 0.47 | 127.52 (1.28%) | -299.45 (-2.99%) | LYNUSDT |
| all tune days | 435.58 | -417.22 | 618, 13789.65 | 177, -7997.62 | 22.31 | -45.18 | 0.49 | 4426.67 (44.27%) | 2281.63 (22.82%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 744 | 0.13 | 1.25 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 50.0 | 298684 | 13.5 | 108.12 | 1 |
| November 2026 | 519 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.35 | 0.05 | 35.0 | 65833 | 15.7 | 39.91 | 6 |
| December 1–18 2026 | 336 | 0.30 | 22.70 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 50.0 | 39447 | 18.6 | 43.70 | 2 |
| all tune days | 1599 | 0.13 | 3.74 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 50.0 | 373708 | 15.5 | 72.45 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 26.10 / 35.52 / 40.22; November 2026 9.13 / 11.84 / 14.35; December 1–18 2026 7.34 / 10.34 / 15.78; 

### `edge:11` — cell of stage edge (, base r2:75:2.5:a0.275@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.00005;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 7.32 · v2 mean score 18.15 · lowest block November 2026 (per-block m %/30 d: October 2026 24.16, November 2026 9.04, December 1–18 2026 26.01) · phases 4 · net per 1 000 $ mean open 549205 (guard 189319) · coins traded 43 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 7000 | 24.66% | 23.87% | 2466.48 | 333.61 | 3.34% | 79.0 | 9.76 | 3 | 271 | 22 | ×8 (QUSDT) | 13 |
| November 2026 | 30 | 10000 | 4000 | 11.21% | 11.21% | 1120.79 | 345.68 | 3.46% | 72.3 | 7.50 | 5 | 188 | 22 | ×8 (PORTALUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 3500 | 16.09% | 26.82% | 1609.14 | 229.22 | 2.29% | 72.2 | 8.70 | 3 | 133 | 18 | ×6 (ICNTUSDT) | 5 |
| all tune days | 79 | 10000 | 7000 | 51.96% | 19.73% | 5196.40 | 345.68 | 3.46% | 75.3 | 8.55 | 5 | 592 | 48 | ×8 (QUSDT) | 13 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 145.95 | -278.39 | 214, 4873.36 | 57, -2406.88 | 22.77 | -42.23 | 0.54 | 1789.93 (17.90%) | 740.00 (7.40%) | AGTUSDT |
| November 2026 | 121.32 | -308.64 | 136, 2621.88 | 52, -1501.10 | 19.28 | -28.87 | 0.67 | 814.08 (8.14%) | 478.45 (4.78%) | AKEUSDT |
| December 1–18 2026 | 407.28 | -189.29 | 96, 2531.95 | 37, -922.81 | 26.37 | -24.94 | 1.06 | 851.26 (8.51%) | 534.83 (5.35%) | LYNUSDT |
| all tune days | 407.28 | -308.64 | 446, 10027.19 | 146, -4830.79 | 22.48 | -33.09 | 0.68 | 4319.86 (43.20%) | 2919.59 (29.20%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 556 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.70 | 0.00 | 40.0 | 218820 | 11.3 | 88.72 | 11 |
| November 2026 | 388 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 136601 | 8.2 | 57.77 | 1 (open) |
| December 1–18 2026 | 252 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.35 | 0.00 | 30.0 | 198513 | 8.1 | 127.71 | 4 |
| all tune days | 1196 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.70 | 0.00 | 40.0 | 553647 | 9.4 | 86.90 | 11 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 22.12 / 24.97 / 34.79; November 2026 7.75 / 9.04 / 11.21; December 1–18 2026 10.70 / 15.61 / 19.12; 

### `edge:12` — cell of stage edge (, base r2:75:2.5:a0.275@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0008;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 6.87 · v2 mean score 17.58 · lowest block November 2026 (per-block m %/30 d: October 2026 23.04, November 2026 8.74, December 1–18 2026 25.97) · phases 4 · net per 1 000 $ mean open 571984 (guard 189319) · coins traded 42 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 23.20% | 22.46% | 2320.37 | 333.61 | 3.34% | 78.7 | 9.53 | 3 | 268 | 21 | ×7 (AINUSDT) | 13 |
| November 2026 | 30 | 10000 | 4000 | 11.07% | 11.07% | 1107.26 | 345.68 | 3.46% | 72.5 | 7.43 | 5 | 189 | 22 | ×8 (PORTALUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 3500 | 16.09% | 26.81% | 1608.67 | 229.22 | 2.29% | 72.2 | 8.69 | 3 | 133 | 18 | ×6 (ICNTUSDT) | 5 |
| all tune days | 79 | 10000 | 4000 | 50.36% | 19.13% | 5036.30 | 345.68 | 3.46% | 75.3 | 8.42 | 5 | 590 | 47 | ×8 (PORTALUSDT) | 13 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 145.95 | -278.39 | 211, 4751.55 | 57, -2431.18 | 22.52 | -42.65 | 0.53 | 1643.79 (16.44%) | 684.97 (6.85%) | AGTUSDT |
| November 2026 | 121.52 | -308.64 | 137, 2587.33 | 52, -1480.07 | 18.89 | -28.46 | 0.66 | 801.30 (8.01%) | 465.84 (4.66%) | AKEUSDT |
| December 1–18 2026 | 407.28 | -189.29 | 96, 2531.73 | 37, -923.07 | 26.37 | -24.95 | 1.06 | 850.80 (8.51%) | 534.37 (5.34%) | LYNUSDT |
| all tune days | 407.28 | -308.64 | 444, 9870.62 | 146, -4834.32 | 22.23 | -33.11 | 0.67 | 4159.73 (41.60%) | 2740.41 (27.40%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 545 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 35.0 | 250209 | 9.3 | 85.15 | 4 |
| November 2026 | 389 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 135969 | 8.1 | 56.93 | 1 (open) |
| December 1–18 2026 | 252 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.35 | 0.00 | 30.0 | 198460 | 8.1 | 127.67 | 4 |
| all tune days | 1186 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 587092 | 8.6 | 84.93 | 11 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 20.52 / 23.81 / 33.26; November 2026 7.35 / 8.74 / 11.07; December 1–18 2026 10.66 / 15.58 / 19.11; 

### `edge:13` — cell of stage edge (, base r2:75:2.5:a0.275@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.25;lk=2;ln=10, stage edge)

S = 5.24 · v2 mean score 25.81 · lowest block November 2026 (per-block m %/30 d: October 2026 48.65, November 2026 7.34, December 1–18 2026 30.89) · phases 4 · net per 1 000 $ mean open 378566 (guard 189319) · coins traded 52 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 6000 | 47.45% | 45.92% | 4745.08 | 581.63 | 5.82% | 79.6 | 10.53 | 5 | 509 | 26 | ×10 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 6000 | 10.71% | 10.71% | 1071.31 | 628.04 | 6.28% | 71.6 | 4.01 | 9 | 348 | 26 | ×10 (PORTALUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 6500 | 18.01% | 30.01% | 1800.64 | 672.95 | 6.73% | 70.8 | 5.58 | 6 | 236 | 21 | ×8 (ICNTUSDT) | 8 |
| all tune days | 79 | 10000 | 6500 | 76.17% | 28.93% | 7617.04 | 898.34 | 8.98% | 75.1 | 7.03 | 9 | 1093 | 55 | ×10 (QUSDT) | 20 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 160.68 | -400.53 | 405, 10427.05 | 104, -5681.97 | 25.75 | -54.63 | 0.47 | 3235.39 (32.35%) | 1751.05 (17.51%) | AINUSDT |
| November 2026 | 166.64 | -421.85 | 249, 5074.20 | 99, -4002.89 | 20.38 | -40.43 | 0.50 | 745.81 (7.46%) | 308.10 (3.08%) | AKEUSDT |
| December 1–18 2026 | 483.65 | -524.67 | 167, 4871.47 | 69, -3070.82 | 29.17 | -44.50 | 0.66 | 538.26 (5.38%) | 18.38 (0.18%) | LYNUSDT |
| all tune days | 483.65 | -524.67 | 821, 20372.72 | 272, -12755.68 | 24.81 | -46.90 | 0.53 | 6062.96 (60.63%) | 3832.25 (38.32%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 1284 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.60 | 0.10 | 50.0 | 222974 | 21.3 | 73.91 | 4 |
| November 2026 | 866 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.60 | 0.05 | 50.0 | 59288 | 18.1 | 24.74 | 1 (open) |
| December 1–18 2026 | 605 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.65 | 0.10 | 40.0 | 90533 | 19.9 | 59.53 | 6 |
| all tune days | 2755 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.65 | 0.10 | 50.0 | 385782 | 19.7 | 55.30 | 11 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 47.45 / 50.28 / 58.58; November 2026 6.52 / 7.34 / 10.71; December 1–18 2026 13.83 / 18.53 / 20.05; 

### `edge:14` — cell of stage edge (, base r2:150:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 17.71 · v2 mean score 23.31 · lowest block November 2026 (per-block m %/30 d: October 2026 35.21, November 2026 23.66, December 1–18 2026 27.38) · phases 4 · net per 1 000 $ mean open 582239 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 34.48% | 33.36% | 3447.71 | 345.48 | 3.45% | 77.7 | 12.94 | 4 | 368 | 45 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 22.41% | 22.41% | 2241.20 | 409.69 | 4.10% | 77.2 | 12.07 | 6 | 303 | 40 | ×8 (AKEUSDT) | 3 (open at the end) |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.62% | 24.37% | 1461.92 | 421.16 | 4.21% | 73.8 | 12.53 | 3 | 206 | 40 | ×7 (AVAAIUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 71.51% | 27.16% | 7150.83 | 421.16 | 4.21% | 76.6 | 12.48 | 6 | 877 | 84 | ×8 (QUSDT) | 6 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 187.28 | -259.19 | 286, 6464.83 | 82, -3017.12 | 22.60 | -36.79 | 0.61 | 2699.63 (27.00%) | 1552.84 (15.53%) | AGTUSDT |
| November 2026 | 143.01 | -240.36 | 234, 4427.76 | 69, -2186.57 | 18.92 | -31.69 | 0.60 | 1882.19 (18.82%) | 1271.20 (12.71%) | BULLAUSDT |
| December 1–18 2026 | 236.60 | -201.50 | 152, 2803.14 | 54, -1341.22 | 18.44 | -24.84 | 0.74 | 1051.62 (10.52%) | 577.95 (5.78%) | POWERUSDT |
| all tune days | 236.60 | -259.19 | 672, 13695.73 | 205, -6544.90 | 20.38 | -31.93 | 0.64 | 5998.08 (59.98%) | 4284.66 (42.85%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 724 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 40.0 | 260155 | 13.3 | 95.24 | 3 |
| November 2026 | 604 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 40.0 | 185293 | 12.1 | 74.21 | 2 (open) |
| December 1–18 2026 | 380 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 35.0 | 102609 | 14.2 | 76.94 | 3 |
| all tune days | 1708 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 40.0 | 548383 | 13.0 | 83.73 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.14 / 36.38 / 44.78; November 2026 16.06 / 23.66 / 26.36; December 1–18 2026 8.67 / 16.43 / 19.42; 

### `edge:15` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 18.54 · v2 mean score 22.90 · lowest block November 2026 (per-block m %/30 d: October 2026 32.95, November 2026 22.78, December 1–18 2026 27.65) · phases 4 · net per 1 000 $ mean open 573514 (guard 189319) · coins traded 79 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.27% | 31.23% | 3227.14 | 534.93 | 5.35% | 77.6 | 11.90 | 4 | 353 | 45 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 20.90% | 20.90% | 2090.38 | 409.69 | 4.10% | 77.0 | 11.30 | 6 | 296 | 40 | ×8 (AKEUSDT) | 3 (open at the end) |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.93% | 24.89% | 1493.40 | 387.84 | 3.88% | 74.0 | 12.88 | 3 | 200 | 40 | ×7 (AVAAIUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 68.11% | 25.86% | 6810.92 | 534.93 | 5.35% | 76.6 | 11.82 | 6 | 849 | 84 | ×8 (QUSDT) | 6 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 187.28 | -259.19 | 274, 6157.39 | 79, -2930.25 | 22.47 | -37.09 | 0.61 | 2476.73 (24.77%) | 1316.67 (13.17%) | AGTUSDT |
| November 2026 | 143.01 | -240.36 | 228, 4266.54 | 68, -2176.16 | 18.71 | -32.00 | 0.58 | 1760.57 (17.61%) | 1157.39 (11.57%) | BULLAUSDT |
| December 1–18 2026 | 236.60 | -201.50 | 148, 2777.87 | 52, -1284.47 | 18.77 | -24.70 | 0.76 | 1073.24 (10.73%) | 597.99 (5.98%) | POWERUSDT |
| all tune days | 236.60 | -259.19 | 650, 13201.80 | 199, -6390.88 | 20.31 | -32.11 | 0.63 | 5653.79 (56.54%) | 3988.65 (39.89%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 691 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 40.0 | 251584 | 12.8 | 93.41 | 4 |
| November 2026 | 587 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 40.0 | 176230 | 11.9 | 71.22 | 2 (open) |
| December 1–18 2026 | 373 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 35.0 | 106800 | 14.0 | 80.07 | 3 |
| all tune days | 1651 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 40.0 | 535283 | 12.7 | 82.51 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.27 / 34.05 / 44.61; November 2026 16.60 / 22.78 / 25.10; December 1–18 2026 10.10 / 16.59 / 20.49; 

### `edge:16` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 17.04 · v2 mean score 23.22 · lowest block November 2026 (per-block m %/30 d: October 2026 33.99, November 2026 21.24, December 1–18 2026 29.43) · phases 4 · net per 1 000 $ mean open 600319 (guard 189319) · coins traded 79 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 31.73% | 30.70% | 3172.81 | 515.65 | 5.16% | 77.3 | 12.16 | 4 | 331 | 44 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 18.70% | 18.70% | 1870.00 | 386.47 | 3.86% | 77.9 | 10.78 | 4 | 281 | 40 | ×8 (AKEUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.57% | 27.62% | 1657.23 | 217.05 | 2.17% | 74.9 | 14.10 | 3 | 187 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 67.00% | 25.44% | 6700.05 | 515.65 | 5.16% | 77.0 | 12.01 | 4 | 799 | 83 | ×8 (QUSDT) | 6 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 187.28 | -259.19 | 256, 5915.00 | 75, -2742.19 | 23.11 | -36.56 | 0.63 | 2476.60 (24.77%) | 1259.55 (12.60%) | AGTUSDT |
| November 2026 | 143.01 | -349.90 | 219, 4089.24 | 62, -2219.24 | 18.67 | -35.79 | 0.52 | 1568.05 (15.68%) | 1067.16 (10.67%) | EVAAUSDT |
| December 1–18 2026 | 236.60 | -201.50 | 140, 2685.05 | 47, -1027.82 | 19.18 | -21.87 | 0.88 | 1225.20 (12.25%) | 703.86 (7.04%) | POWERUSDT |
| all tune days | 236.60 | -349.90 | 615, 12689.29 | 184, -5989.25 | 20.63 | -32.55 | 0.63 | 5721.09 (57.21%) | 4086.14 (40.86%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 649 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 40.0 | 256495 | 12.4 | 97.78 | 4 |
| November 2026 | 550 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 40.0 | 167287 | 11.2 | 68.00 | 2 |
| December 1–18 2026 | 348 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 35.0 | 127495 | 13.0 | 95.24 | 2 |
| all tune days | 1547 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 40.0 | 555530 | 12.1 | 86.62 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.73 / 35.13 / 44.90; November 2026 15.42 / 21.24 / 23.82; December 1–18 2026 10.66 / 17.66 / 21.47; 

### `edge:30` — cell of stage edge (, base r2:75:2.5:a0.275@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=2;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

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

### `edge:31` — cell of stage edge (, base r2:150:2.5:a0.275@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=2;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 5.29 · v2 mean score 14.01 · lowest block November 2026 (per-block m %/30 d: October 2026 23.60, November 2026 8.02, December 1–18 2026 18.06) · phases 4 · net per 1 000 $ mean open 615083 (guard 189319) · coins traded 41 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 25.55% | 24.73% | 2554.93 | 298.34 | 2.98% | 82.0 | 12.20 | 3 | 206 | 21 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 3500 | 8.06% | 8.06% | 806.05 | 230.12 | 2.30% | 72.8 | 6.62 | 5 | 151 | 17 | ×6 (AGTUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 5.50% | 9.17% | 550.27 | 374.50 | 3.75% | 71.9 | 5.55 | 2 | 89 | 18 | ×10 (POWERUSDT) | 12 |
| all tune days | 79 | 10000 | 5000 | 39.11% | 14.85% | 3911.25 | 374.50 | 3.75% | 76.9 | 8.72 | 5 | 446 | 41 | ×10 (POWERUSDT) | 12 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 222.31 | -264.70 | 169, 3754.85 | 37, -1199.92 | 22.22 | -32.43 | 0.69 | 1893.66 (18.94%) | 835.23 (8.35%) | QUSDT |
| November 2026 | 143.01 | -230.12 | 110, 2280.07 | 41, -1474.01 | 20.73 | -35.95 | 0.58 | 625.12 (6.25%) | 288.80 (2.89%) | AINUSDT |
| December 1–18 2026 | 262.67 | -215.14 | 64, 1444.88 | 25, -894.62 | 22.58 | -35.78 | 0.63 | 216.66 (2.17%) | -8.33 (-0.08%) | LYNUSDT |
| all tune days | 262.67 | -264.70 | 343, 7479.80 | 103, -3568.55 | 21.81 | -34.65 | 0.63 | 3153.09 (31.53%) | 1788.94 (17.89%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 372 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 400043 | 6.4 | 137.36 | 4 |
| November 2026 | 283 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.35 | 0.00 | 30.0 | 121760 | 6.6 | 56.96 | 2 |
| December 1–18 2026 | 179 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.00 | 50.0 | 74114 | 7.4 | 61.48 | 5 |
| all tune days | 834 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.00 | 50.0 | 582746 | 6.7 | 93.80 | 5 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 17.58 / 24.38 / 29.19; November 2026 5.76 / 8.02 / 11.22; December 1–18 2026 5.50 / 10.84 / 11.30; 

### `edge:32` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=2;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 5.61 · v2 mean score 14.17 · lowest block November 2026 (per-block m %/30 d: October 2026 23.73, November 2026 7.95, December 1–18 2026 18.03) · phases 4 · net per 1 000 $ mean open 641506 (guard 189319) · coins traded 41 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 25.52% | 24.69% | 2551.59 | 298.34 | 2.98% | 83.2 | 12.61 | 3 | 196 | 21 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 3500 | 8.21% | 8.21% | 821.23 | 230.12 | 2.30% | 73.5 | 6.77 | 5 | 147 | 17 | ×6 (AGTUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 5.97% | 9.95% | 596.76 | 326.79 | 3.27% | 70.6 | 5.88 | 2 | 85 | 18 | ×8 (POWERUSDT) | 12 |
| all tune days | 79 | 10000 | 5000 | 39.70% | 15.07% | 3969.58 | 326.79 | 3.27% | 77.3 | 8.99 | 5 | 428 | 41 | ×8 (QUSDT) | 12 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 222.31 | -264.70 | 163, 3703.71 | 33, -1152.11 | 22.72 | -34.91 | 0.65 | 1881.31 (18.81%) | 860.95 (8.61%) | QUSDT |
| November 2026 | 143.01 | -230.12 | 108, 2239.52 | 39, -1418.30 | 20.74 | -36.37 | 0.57 | 627.60 (6.28%) | 291.04 (2.91%) | AINUSDT |
| December 1–18 2026 | 262.67 | -215.14 | 60, 1385.52 | 25, -788.77 | 23.09 | -31.55 | 0.73 | 263.15 (2.63%) | 38.16 (0.38%) | LYNUSDT |
| all tune days | 262.67 | -264.70 | 331, 7328.76 | 97, -3359.18 | 22.14 | -34.63 | 0.64 | 3212.42 (32.12%) | 1853.91 (18.54%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 354 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 419816 | 6.1 | 144.16 | 4 |
| November 2026 | 276 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.35 | 0.00 | 30.0 | 126646 | 6.5 | 59.51 | 2 |
| December 1–18 2026 | 170 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.00 | 40.0 | 85672 | 7.0 | 70.21 | 10 |
| all tune days | 800 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.00 | 40.0 | 616918 | 6.4 | 99.24 | 10 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 17.28 / 24.52 / 28.28; November 2026 5.95 / 7.95 / 10.62; December 1–18 2026 5.97 / 10.82 / 11.25; 

### `edge:33` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=2;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 6.53 · v2 mean score 14.74 · lowest block November 2026 (per-block m %/30 d: October 2026 23.74, November 2026 8.10, December 1–18 2026 17.58) · phases 4 · net per 1 000 $ mean open 704417 (guard 189319) · coins traded 41 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 25.70% | 24.87% | 2569.72 | 296.94 | 2.97% | 85.6 | 13.25 | 2 | 180 | 21 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 8.76% | 8.76% | 876.02 | 349.90 | 3.50% | 73.4 | 6.32 | 5 | 143 | 17 | ×6 (AGTUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 6.77% | 11.28% | 677.02 | 321.04 | 3.21% | 74.7 | 5.83 | 2 | 79 | 18 | ×5 (LYNUSDT) | 11 |
| all tune days | 79 | 10000 | 5000 | 41.23% | 15.66% | 4122.76 | 349.90 | 3.50% | 79.1 | 8.98 | 5 | 402 | 41 | ×8 (QUSDT) | 11 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 222.31 | -263.31 | 154, 3594.80 | 26, -1025.08 | 23.34 | -39.43 | 0.59 | 1819.17 (18.19%) | 826.16 (8.26%) | QUSDT |
| November 2026 | 143.01 | -349.90 | 105, 2236.56 | 38, -1360.54 | 21.30 | -35.80 | 0.59 | 571.02 (5.71%) | 161.09 (1.61%) | PORTALUSDT |
| December 1–18 2026 | 262.67 | -215.14 | 59, 1352.86 | 20, -675.84 | 22.93 | -33.79 | 0.68 | 320.29 (3.20%) | 59.94 (0.60%) | LYNUSDT |
| all tune days | 262.67 | -349.90 | 318, 7184.22 | 84, -3061.46 | 22.59 | -36.45 | 0.62 | 3372.21 (33.72%) | 1950.04 (19.50%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 325 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 464178 | 5.5 | 158.14 | 3 |
| November 2026 | 269 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 30.0 | 141323 | 6.2 | 65.13 | 4 |
| December 1–18 2026 | 150 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.00 | 25.0 | 119891 | 5.6 | 90.27 | 9 |
| all tune days | 744 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.00 | 40.0 | 709235 | 5.8 | 110.83 | 9 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 18.10 / 24.53 / 28.42; November 2026 7.25 / 8.10 / 10.38; December 1–18 2026 6.77 / 10.55 / 12.77; 

### `edge:34` — cell of stage edge (, base r2:75:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=2;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 16.01 · v2 mean score 24.91 · lowest block November 2026 (per-block m %/30 d: October 2026 36.05, November 2026 18.00, December 1–18 2026 31.56) · phases 4 · net per 1 000 $ mean open 558900 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 35.69% | 34.53% | 3568.54 | 468.28 | 4.68% | 75.7 | 13.49 | 4 | 367 | 45 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 16.34% | 16.34% | 1633.58 | 600.55 | 6.01% | 74.3 | 7.51 | 6 | 292 | 37 | ×8 (AKEUSDT) | 3 (open at the end) |
| December 1–18 2026 | 18 | 10000 | 5000 | 21.17% | 35.28% | 2116.85 | 385.92 | 3.86% | 74.8 | 10.37 | 4 | 202 | 39 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 73.19% | 27.79% | 7318.98 | 600.55 | 6.01% | 75.0 | 10.49 | 6 | 861 | 81 | ×8 (QUSDT) | 9 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 187.28 | -259.19 | 278, 6633.18 | 89, -3064.64 | 23.86 | -34.43 | 0.69 | 2583.76 (25.84%) | 1411.23 (14.11%) | AINUSDT |
| November 2026 | 133.16 | -308.64 | 217, 4127.44 | 75, -2493.86 | 19.02 | -33.25 | 0.57 | 1363.83 (13.64%) | 854.75 (8.55%) | BULLAUSDT |
| December 1–18 2026 | 407.28 | -259.69 | 151, 3399.67 | 51, -1282.82 | 22.51 | -25.15 | 0.90 | 1335.38 (13.35%) | 811.54 (8.12%) | LYNUSDT |
| all tune days | 407.28 | -308.64 | 646, 14160.29 | 215, -6841.31 | 21.92 | -31.82 | 0.69 | 6192.43 (61.92%) | 4217.45 (42.17%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 735 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 40.0 | 267659 | 13.3 | 97.10 | 3 |
| November 2026 | 584 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 40.0 | 128143 | 12.7 | 55.94 | 2 (open) |
| December 1–18 2026 | 379 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 35.0 | 155578 | 13.6 | 111.71 | 3 |
| all tune days | 1698 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 40.0 | 555606 | 13.2 | 86.21 | 8 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 35.64 / 37.26 / 40.05; November 2026 15.75 / 18.00 / 19.73; December 1–18 2026 10.44 / 18.94 / 23.66; 

### `edge:35` — cell of stage edge (, base r2:75:2.5:a0.275@2:10:1:1:4320:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=2;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 11.76 · v2 mean score 21.74 · lowest block November 2026 (per-block m %/30 d: October 2026 28.45, November 2026 13.64, December 1–18 2026 29.43) · phases 4 · net per 1 000 $ mean open 647191 (guard 189319) · coins traded 46 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `500` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 24.46% | 23.67% | 2446.16 | 527.74 | 5.28% | 79.3 | 8.66 | 3 | 280 | 28 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 13.92% | 13.92% | 1392.28 | 355.98 | 3.56% | 73.9 | 8.45 | 3 | 199 | 20 | ×6 (AGTUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 4500 | 19.68% | 32.79% | 1967.57 | 166.87 | 1.67% | 75.2 | 10.01 | 3 | 149 | 23 | ×6 (CLOUSDT) | 4 |
| all tune days | 79 | 10000 | 4500 | 58.06% | 22.05% | 5806.00 | 527.74 | 5.28% | 76.6 | 8.74 | 3 | 628 | 49 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 205.47 | -360.20 | 222, 5035.16 | 58, -2589.00 | 22.68 | -44.64 | 0.51 | 1816.85 (18.17%) | 977.31 (9.77%) | AINUSDT |
| November 2026 | 139.32 | -351.76 | 147, 3055.91 | 52, -1663.64 | 20.79 | -31.99 | 0.65 | 1116.53 (11.17%) | 667.74 (6.68%) | AINUSDT |
| December 1–18 2026 | 405.97 | -166.87 | 112, 2914.23 | 37, -946.67 | 26.02 | -25.59 | 1.02 | 1058.21 (10.58%) | 553.07 (5.53%) | LYNUSDT |
| all tune days | 405.97 | -360.20 | 481, 11005.31 | 147, -5199.31 | 22.88 | -35.37 | 0.65 | 4900.92 (49.01%) | 3389.84 (33.90%) | LYNUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 568 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 219514 | 11.1 | 86.13 | 2 |
| November 2026 | 405 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 30.0 | 155739 | 8.9 | 68.75 | 6 |
| December 1–18 2026 | 287 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.00 | 30.0 | 210083 | 9.4 | 137.11 | 3 |
| all tune days | 1260 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.00 | 40.0 | 586371 | 9.9 | 92.16 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 24.46 / 29.40 / 34.10; November 2026 11.93 / 13.64 / 15.69; December 1–18 2026 11.56 / 17.66 / 19.68; 

### `edge:36` — cell of stage edge (, base r2:75:2.5:a0.275@2:10:1:1:5760:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=2;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 10.22 · v2 mean score 20.13 · lowest block November 2026 (per-block m %/30 d: October 2026 30.51, November 2026 11.17, December 1–18 2026 25.76) · phases 4 · net per 1 000 $ mean open 570005 (guard 189319) · coins traded 47 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `500` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 25.93% | 25.10% | 2593.30 | 527.74 | 5.28% | 79.5 | 8.92 | 3 | 283 | 28 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 11.61% | 11.61% | 1160.72 | 355.98 | 3.56% | 72.7 | 6.99 | 3 | 216 | 22 | ×6 (AGTUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 4500 | 20.30% | 33.84% | 2030.12 | 189.97 | 1.90% | 75.5 | 10.39 | 3 | 155 | 23 | ×6 (CLOUSDT) | 4 |
| all tune days | 79 | 10000 | 4500 | 57.84% | 21.97% | 5784.14 | 527.74 | 5.28% | 76.3 | 8.55 | 3 | 654 | 50 | ×8 (QUSDT) | 13 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 205.47 | -360.20 | 225, 5182.30 | 58, -2589.00 | 23.03 | -44.64 | 0.52 | 1924.14 (19.24%) | 1019.69 (10.20%) | AINUSDT |
| November 2026 | 139.32 | -351.76 | 157, 3200.46 | 59, -2039.74 | 20.39 | -34.57 | 0.59 | 884.98 (8.85%) | 463.98 (4.64%) | AINUSDT |
| December 1–18 2026 | 405.97 | -166.87 | 117, 3048.20 | 38, -1018.08 | 26.05 | -26.79 | 0.97 | 1120.76 (11.21%) | 603.82 (6.04%) | LYNUSDT |
| all tune days | 405.97 | -360.20 | 499, 11430.96 | 155, -5646.82 | 22.91 | -36.43 | 0.63 | 4836.68 (48.37%) | 3214.94 (32.15%) | LYNUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 578 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 231018 | 11.2 | 89.73 | 2 |
| November 2026 | 440 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 30.0 | 119054 | 9.7 | 52.76 | 4 |
| December 1–18 2026 | 300 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.05 | 30.0 | 200549 | 10.1 | 135.34 | 3 |
| all tune days | 1318 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.05 | 40.0 | 555433 | 10.4 | 87.77 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 25.93 / 31.52 / 35.68; November 2026 9.92 / 11.17 / 11.83; December 1–18 2026 7.06 / 15.46 / 20.30; 

### `edge:37` — cell of stage edge (, base r2:75:2.5:a0.275@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=2;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 11.47 · v2 mean score 22.31 · lowest block November 2026 (per-block m %/30 d: October 2026 29.59, November 2026 16.88, December 1–18 2026 34.40) · phases 4 · net per 1 000 $ mean open 231907 (guard 189319) · coins traded 41 · netted 3.6 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/pass/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 33.63% | 32.55% | 3363.37 | 470.54 | 4.71% | 81.3 | 14.49 | 4 | 225 | 21 | ×8 (QUSDT) | 3 |
| November 2026 | 30 | 10000 | 3500 | 18.00% | 18.00% | 1800.23 | 360.56 | 3.61% | 74.4 | 7.07 | 3 | 164 | 18 | ×7 (PORTALUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 12.28% | 20.47% | 1228.13 | 723.90 | 7.24% | 80.4 | 4.41 | 3 | 102 | 18 | ×10 (POWERUSDT) | 11 |
| all tune days | 79 | 10000 | 5000 | 63.92% | 24.27% | 6391.73 | 723.90 | 7.24% | 78.8 | 8.02 | 4 | 491 | 41 | ×10 (POWERUSDT) | 11 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 154.13 | -375.19 | 183, 5145.61 | 42, -1782.23 | 28.12 | -42.43 | 0.66 | 2535.78 (25.36%) | 921.91 (9.22%) | QUSDT |
| November 2026 | 234.87 | -360.56 | 122, 3610.45 | 42, -1810.23 | 29.59 | -43.10 | 0.69 | 1022.28 (10.22%) | 237.97 (2.38%) | PORTALUSDT |
| December 1–18 2026 | 435.58 | -440.85 | 82, 2657.27 | 20, -1429.14 | 32.41 | -71.46 | 0.45 | 362.36 (3.62%) | -19.32 (-0.19%) | LYNUSDT |
| all tune days | 435.58 | -440.85 | 387, 11413.33 | 104, -5021.60 | 29.49 | -48.28 | 0.61 | 5285.97 (52.86%) | 3537.24 (35.37%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 424 | 1.42 | 13.67 | 3.77 | 0.89 | none | 0.00 | 0.40 | 0.10 | 40.0 | 125704 | 26.8 | 158.65 | 2 |
| November 2026 | 307 | 2.28 | 3.95 | 3.26 | 5.18 | none | 0.00 | 0.35 | 0.10 | 35.0 | 69859 | 25.8 | 117.28 | 4 |
| December 1–18 2026 | 203 | 7.88 | 36.19 | 1.97 | 0.74 | none | 0.00 | 0.50 | 0.10 | 50.0 | 41851 | 29.3 | 121.00 | 3 |
| all tune days | 934 | 3.10 | 15.26 | 3.21 | 1.78 | none | 0.00 | 0.50 | 0.10 | 50.0 | 236981 | 27.0 | 136.87 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 22.06 / 30.58 / 33.63; November 2026 14.11 / 16.88 / 24.92; December 1–18 2026 12.28 / 20.64 / 25.26; 

### `edge:38` — cell of stage edge (, base r2:75:2.5:a0.275@2:10:1:1:2880:2;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=0;topn=25;rg=2;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 8.66 · v2 mean score 19.50 · lowest block November 2026 (per-block m %/30 d: October 2026 28.70, November 2026 14.64, December 1–18 2026 30.38) · phases 4 · net per 1 000 $ mean open 401986 (guard 189319) · coins traded 44 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 29.86% | 28.90% | 2986.37 | 377.29 | 3.77% | 79.5 | 14.45 | 3 | 229 | 22 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4000 | 6.45% | 6.45% | 645.29 | 530.66 | 5.31% | 72.1 | 3.70 | 3 | 147 | 19 | ×6 (AGTUSDT) | 14 |
| December 1–18 2026 | 18 | 10000 | 4500 | 16.25% | 27.08% | 1624.66 | 335.36 | 3.35% | 77.7 | 8.39 | 3 | 103 | 18 | ×6 (CLOUSDT) | 6 |
| all tune days | 79 | 10000 | 4500 | 52.56% | 19.96% | 5256.31 | 530.66 | 5.31% | 76.8 | 8.71 | 3 | 479 | 43 | ×8 (QUSDT) | 14 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 206.48 | -306.27 | 182, 4784.46 | 47, -1798.09 | 26.29 | -38.26 | 0.69 | 2123.84 (21.24%) | 955.75 (9.56%) | QUSDT |
| November 2026 | 226.88 | -327.48 | 106, 2658.97 | 41, -2013.68 | 25.08 | -49.11 | 0.51 | 301.94 (3.02%) | -257.35 (-2.57%) | AGTUSDT |
| December 1–18 2026 | 218.30 | -285.44 | 80, 2493.17 | 23, -868.52 | 31.16 | -37.76 | 0.83 | 989.67 (9.90%) | 637.93 (6.38%) | LYNUSDT |
| all tune days | 226.88 | -327.48 | 368, 9936.60 | 111, -4680.29 | 27.00 | -42.16 | 0.64 | 4393.79 (43.94%) | 2714.30 (27.14%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 466 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 40.0 | 183737 | 16.3 | 128.17 | 1 |
| November 2026 | 309 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 30.0 | 42906 | 15.0 | 41.77 | 8 |
| December 1–18 2026 | 195 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.05 | 30.0 | 134116 | 12.1 | 166.63 | 4 |
| all tune days | 970 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.05 | 40.0 | 353978 | 14.8 | 108.38 | 8 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 17.15 / 29.65 / 33.74; November 2026 6.45 / 14.64 / 18.41; December 1–18 2026 11.65 / 18.23 / 22.31; 

### `edge:39` — cell of stage edge (, base r2:75:2.5:a0.275@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=5400;sf=0.0004;taux=0;topn=25;rg=2;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 2.32 · v2 mean score 15.38 · lowest block November 2026 (per-block m %/30 d: October 2026 28.33, November 2026 9.98, December 1–18 2026 14.50) · phases 4 · net per 1 000 $ mean open 396245 (guard 189319) · coins traded 48 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 3000 | 30.35% | 29.37% | 3035.21 | 809.70 | 8.10% | 77.8 | 9.67 | 4 | 325 | 26 | ×6 (AGTUSDT) | 4 |
| November 2026 | 30 | 10000 | 4000 | 8.26% | 8.26% | 825.86 | 481.05 | 4.81% | 75.5 | 4.28 | 4 | 208 | 21 | ×6 (AGTUSDT) | 11 |
| December 1–18 2026 | 18 | 10000 | 4500 | 7.24% | 12.06% | 723.61 | 536.09 | 5.36% | 73.0 | 3.53 | 3 | 148 | 22 | ×5 (AGTUSDT) | 6 |
| all tune days | 79 | 10000 | 4500 | 45.85% | 17.41% | 4584.68 | 809.70 | 8.10% | 76.1 | 6.26 | 4 | 681 | 51 | ×6 (AGTUSDT) | 11 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 210.53 | -622.56 | 253, 5784.81 | 72, -2749.60 | 22.86 | -38.19 | 0.60 | 1961.98 (19.62%) | 748.20 (7.48%) | QUSDT |
| November 2026 | 143.65 | -323.74 | 157, 3062.57 | 51, -2236.72 | 19.51 | -43.86 | 0.44 | 602.55 (6.03%) | 191.14 (1.91%) | AKEUSDT |
| December 1–18 2026 | 211.06 | -419.87 | 108, 2582.07 | 40, -1858.46 | 23.91 | -46.46 | 0.51 | 208.09 (2.08%) | -177.45 (-1.77%) | LYNUSDT |
| all tune days | 211.06 | -622.56 | 518, 11429.45 | 163, -6844.78 | 22.06 | -41.99 | 0.53 | 3511.45 (35.11%) | 1866.17 (18.66%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 636 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.30 | 0.05 | 30.0 | 252624 | 12.0 | 95.45 | 3 |
| November 2026 | 405 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 30.0 | 68088 | 12.1 | 40.78 | 5 |
| December 1–18 2026 | 274 | 0.36 | 25.38 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.05 | 25.0 | 57935 | 12.5 | 52.82 | 1 |
| all tune days | 1315 | 0.08 | 4.01 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.05 | 30.0 | 376826 | 12.2 | 69.73 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 22.30 / 29.27 / 33.35; November 2026 4.70 / 9.98 / 13.37; December 1–18 2026 2.03 / 8.70 / 13.91; 

### `edge:40` — cell of stage edge (, base r2:75:2.5:a0.275@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=7200;sf=0.0004;taux=0;topn=25;rg=2;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 2.67 · v2 mean score 15.33 · lowest block November 2026 (per-block m %/30 d: October 2026 29.01, November 2026 9.79, December 1–18 2026 14.88) · phases 4 · net per 1 000 $ mean open 333285 (guard 189319) · coins traded 50 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 31.48% | 30.47% | 3148.36 | 673.14 | 6.73% | 77.0 | 11.53 | 3 | 343 | 26 | ×8 (AINUSDT) | 4 |
| November 2026 | 30 | 10000 | 4000 | 7.91% | 7.91% | 790.54 | 627.50 | 6.27% | 74.3 | 3.95 | 4 | 230 | 23 | ×6 (AGTUSDT) | 14 |
| December 1–18 2026 | 18 | 10000 | 4500 | 7.25% | 12.09% | 725.47 | 754.16 | 7.54% | 76.7 | 2.90 | 2 | 146 | 22 | ×6 (ATUSDT) | 12 |
| all tune days | 79 | 10000 | 4500 | 46.64% | 17.71% | 4664.36 | 754.16 | 7.54% | 76.1 | 6.16 | 4 | 719 | 52 | ×8 (AINUSDT) | 14 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 169.25 | -569.59 | 264, 6042.59 | 79, -2894.24 | 22.89 | -36.64 | 0.62 | 1960.19 (19.60%) | 584.32 (5.84%) | QUSDT |
| November 2026 | 157.72 | -336.82 | 171, 3439.97 | 59, -2649.43 | 20.12 | -44.91 | 0.45 | 509.11 (5.09%) | 99.92 (1.00%) | AKEUSDT |
| December 1–18 2026 | 213.01 | -531.90 | 112, 2744.75 | 34, -2019.28 | 24.51 | -59.39 | 0.41 | 192.04 (1.92%) | -244.65 (-2.45%) | LYNUSDT |
| all tune days | 213.01 | -569.59 | 547, 12227.31 | 172, -7562.95 | 22.35 | -43.97 | 0.51 | 3474.40 (34.74%) | 1784.16 (17.84%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 685 | 0.29 | 3.25 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 40.0 | 228082 | 13.8 | 91.92 | 2 |
| November 2026 | 444 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 30.0 | 53975 | 14.6 | 35.61 | 8 |
| December 1–18 2026 | 289 | 0.35 | 25.32 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.05 | 30.0 | 43912 | 16.5 | 50.21 | 1 |
| all tune days | 1418 | 0.21 | 6.13 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.05 | 40.0 | 316385 | 14.7 | 65.79 | 1 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 24.90 / 29.98 / 32.48; November 2026 5.38 / 9.79 / 12.62; December 1–18 2026 2.24 / 8.93 / 12.71; 

### `edge:41` — cell of stage edge (, base r2:75:2.5:a0.275@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.00005;taux=0;topn=25;rg=2;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 3.92 · v2 mean score 16.24 · lowest block November 2026 (per-block m %/30 d: October 2026 24.48, November 2026 7.48, December 1–18 2026 27.01) · phases 4 · net per 1 000 $ mean open 548206 (guard 189319) · coins traded 42 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `500` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4500 | 19.45% | 18.82% | 1945.20 | 527.74 | 5.28% | 78.1 | 7.06 | 3 | 251 | 25 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 7.26% | 7.26% | 726.40 | 355.98 | 3.56% | 72.8 | 4.95 | 3 | 158 | 19 | ×6 (AGTUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 4500 | 17.80% | 29.66% | 1779.53 | 166.87 | 1.67% | 75.0 | 9.28 | 2 | 132 | 19 | ×6 (CLOUSDT) | 5 |
| all tune days | 79 | 10000 | 4500 | 44.51% | 16.90% | 4451.13 | 527.74 | 5.28% | 75.8 | 6.92 | 3 | 541 | 46 | ×8 (QUSDT) | 13 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 205.47 | -360.20 | 196, 4503.88 | 55, -2558.68 | 22.98 | -46.52 | 0.49 | 1363.86 (13.64%) | 633.49 (6.33%) | AINUSDT |
| November 2026 | 113.24 | -351.76 | 115, 2159.05 | 43, -1432.65 | 18.77 | -33.32 | 0.56 | 450.65 (4.51%) | 120.60 (1.21%) | AINUSDT |
| December 1–18 2026 | 405.97 | -166.87 | 99, 2666.06 | 33, -886.53 | 26.93 | -26.86 | 1.00 | 888.90 (8.89%) | 494.19 (4.94%) | LYNUSDT |
| all tune days | 405.97 | -360.20 | 410, 9328.99 | 131, -4877.86 | 22.75 | -37.24 | 0.61 | 3594.05 (35.94%) | 2292.41 (22.92%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 509 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.00 | 40.0 | 186960 | 10.4 | 76.43 | 2 |
| November 2026 | 311 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 30.0 | 99004 | 7.3 | 46.71 | 3 |
| December 1–18 2026 | 247 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.00 | 30.0 | 231462 | 7.7 | 144.09 | 3 |
| all tune days | 1067 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.00 | 40.0 | 516332 | 8.6 | 83.43 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 19.45 / 25.30 / 28.95; November 2026 3.36 / 7.48 / 10.47; December 1–18 2026 10.24 / 16.21 / 18.13; 

### `edge:42` — cell of stage edge (, base r2:75:2.5:a0.275@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0008;taux=0;topn=25;rg=2;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 3.60 · v2 mean score 15.64 · lowest block November 2026 (per-block m %/30 d: October 2026 23.19, November 2026 7.29, December 1–18 2026 26.97) · phases 4 · net per 1 000 $ mean open 578666 (guard 189319) · coins traded 41 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `500` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 18.76% | 18.15% | 1875.91 | 543.36 | 5.43% | 78.0 | 6.92 | 3 | 250 | 24 | ×6 (AGTUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 6.95% | 6.95% | 695.48 | 355.98 | 3.56% | 72.8 | 4.84 | 3 | 158 | 19 | ×6 (AGTUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 4500 | 17.79% | 29.65% | 1778.89 | 166.87 | 1.67% | 75.0 | 9.27 | 2 | 132 | 19 | ×6 (CLOUSDT) | 5 |
| all tune days | 79 | 10000 | 4500 | 43.50% | 16.52% | 4350.28 | 543.36 | 5.43% | 75.7 | 6.83 | 3 | 540 | 45 | ×6 (AGTUSDT) | 13 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 205.47 | -360.20 | 195, 4439.50 | 55, -2563.59 | 22.77 | -46.61 | 0.49 | 1303.20 (13.03%) | 624.96 (6.25%) | AINUSDT |
| November 2026 | 98.59 | -351.76 | 115, 2115.45 | 43, -1419.97 | 18.40 | -33.02 | 0.56 | 419.88 (4.20%) | 114.36 (1.14%) | AINUSDT |
| December 1–18 2026 | 405.97 | -166.87 | 99, 2665.10 | 33, -886.21 | 26.92 | -26.85 | 1.00 | 888.25 (8.88%) | 493.55 (4.94%) | LYNUSDT |
| all tune days | 405.97 | -360.20 | 409, 9220.04 | 131, -4869.76 | 22.54 | -37.17 | 0.61 | 3501.97 (35.02%) | 2232.64 (22.33%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 506 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 30.0 | 197372 | 9.5 | 74.15 | 2 |
| November 2026 | 311 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 30.0 | 95663 | 7.3 | 44.73 | 6 |
| December 1–18 2026 | 247 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.00 | 30.0 | 231352 | 7.7 | 144.04 | 3 |
| all tune days | 1064 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.00 | 30.0 | 527795 | 8.2 | 81.77 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 18.76 / 23.97 / 27.41; November 2026 2.96 / 7.29 / 10.34; December 1–18 2026 10.21 / 16.18 / 18.13; 

### `edge:43` — cell of stage edge (, base r2:75:2.5:a0.275@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=2;dmax=0;ls=0.25;lk=2;ln=10, stage edge)

S = 2.31 · v2 mean score 23.84 · lowest block November 2026 (per-block m %/30 d: October 2026 45.64, November 2026 6.30, December 1–18 2026 29.03) · phases 4 · net per 1 000 $ mean open 410271 (guard 189319) · coins traded 50 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 6000 | 50.19% | 48.57% | 5019.24 | 617.48 | 6.17% | 77.6 | 11.29 | 5 | 456 | 25 | ×10 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 5500 | 2.30% | 2.30% | 230.36 | 718.01 | 7.18% | 69.2 | 0.86 | 6 | 302 | 24 | ×8 (AGTUSDT) | 22 |
| December 1–18 2026 | 18 | 10000 | 7500 | 18.27% | 30.45% | 1826.98 | 549.49 | 5.49% | 74.1 | 7.00 | 3 | 212 | 22 | ×8 (CLOUSDT) | 7 |
| all tune days | 79 | 10000 | 7500 | 70.77% | 26.87% | 7076.58 | 718.01 | 7.18% | 74.2 | 6.92 | 6 | 970 | 54 | ×10 (QUSDT) | 22 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 187.41 | -305.92 | 354, 9694.95 | 102, -4675.71 | 27.39 | -45.84 | 0.60 | 3488.10 (34.88%) | 1625.24 (16.25%) | AINUSDT |
| November 2026 | 127.56 | -293.46 | 209, 4449.82 | 93, -4219.46 | 21.29 | -45.37 | 0.47 | 37.73 (0.38%) | -254.85 (-2.55%) | BULLAUSDT |
| December 1–18 2026 | 316.64 | -475.90 | 157, 4448.42 | 55, -2621.44 | 28.33 | -47.66 | 0.59 | 971.00 (9.71%) | 420.48 (4.20%) | LYNUSDT |
| all tune days | 316.64 | -475.90 | 720, 18593.19 | 250, -11516.61 | 25.82 | -46.07 | 0.56 | 5652.50 (56.52%) | 3590.76 (35.91%) | AINUSDT |

months ≥ 3 % of deposit: 2 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 1152 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.60 | 0.05 | 50.0 | 260141 | 19.3 | 87.14 | 1 |
| November 2026 | 741 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.55 | 0.05 | 40.0 | 13444 | 17.1 | 6.22 | 13 |
| December 1–18 2026 | 519 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.75 | 0.10 | 40.0 | 106654 | 17.1 | 70.40 | 4 |
| all tune days | 2412 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.75 | 0.10 | 50.0 | 393550 | 18.0 | 58.68 | 13 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 41.56 / 47.16 / 51.56; November 2026 2.30 / 6.30 / 10.28; December 1–18 2026 13.23 / 17.42 / 22.59; 

### `edge:44` — cell of stage edge (, base r2:150:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=2;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 14.14 · v2 mean score 21.68 · lowest block November 2026 (per-block m %/30 d: October 2026 33.77, November 2026 18.81, December 1–18 2026 26.15) · phases 4 · net per 1 000 $ mean open 570516 (guard 189319) · coins traded 78 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 33.38% | 32.30% | 3337.89 | 417.44 | 4.17% | 76.7 | 13.09 | 4 | 318 | 44 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 4000 | 17.69% | 17.69% | 1769.21 | 409.69 | 4.10% | 75.8 | 10.28 | 6 | 260 | 35 | ×8 (AKEUSDT) | 3 (open at the end) |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.50% | 24.17% | 1450.11 | 257.94 | 2.58% | 73.5 | 12.24 | 4 | 181 | 39 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 65.57% | 24.90% | 6557.21 | 417.44 | 4.17% | 75.6 | 11.86 | 6 | 759 | 78 | ×8 (QUSDT) | 9 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 187.28 | -259.19 | 244, 5807.52 | 74, -2469.63 | 23.80 | -33.37 | 0.71 | 2448.03 (24.48%) | 1363.86 (13.64%) | AINUSDT |
| November 2026 | 143.01 | -240.36 | 197, 3706.55 | 63, -1937.34 | 18.81 | -30.75 | 0.61 | 1443.74 (14.44%) | 958.53 (9.59%) | BULLAUSDT |
| December 1–18 2026 | 236.60 | -201.50 | 133, 2540.14 | 48, -1090.03 | 19.10 | -22.71 | 0.84 | 1058.86 (10.59%) | 565.77 (5.66%) | POWERUSDT |
| all tune days | 236.60 | -259.19 | 574, 12054.21 | 185, -5497.00 | 21.00 | -29.71 | 0.71 | 5518.68 (55.19%) | 3711.98 (37.12%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 618 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 40.0 | 286400 | 11.7 | 108.02 | 4 |
| November 2026 | 511 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 40.0 | 159346 | 11.1 | 69.25 | 2 (open) |
| December 1–18 2026 | 331 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 35.0 | 113419 | 12.8 | 87.62 | 3 |
| all tune days | 1460 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 40.0 | 560312 | 11.7 | 89.82 | 8 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.48 / 34.89 / 38.60; November 2026 12.73 / 18.81 / 21.36; December 1–18 2026 7.21 / 15.69 / 19.43; 

### `edge:45` — cell of stage edge (, base r2:180:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=2;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 13.30 · v2 mean score 20.88 · lowest block November 2026 (per-block m %/30 d: October 2026 32.70, November 2026 17.58, December 1–18 2026 26.32) · phases 4 · net per 1 000 $ mean open 557147 (guard 189319) · coins traded 77 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 31.68% | 30.66% | 3168.19 | 581.32 | 5.81% | 76.8 | 12.10 | 4 | 306 | 44 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 4000 | 16.36% | 16.36% | 1636.25 | 409.69 | 4.10% | 75.6 | 9.41 | 6 | 254 | 35 | ×8 (AKEUSDT) | 3 (open at the end) |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.66% | 24.44% | 1466.36 | 254.53 | 2.55% | 73.9 | 12.42 | 4 | 176 | 39 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 62.71% | 23.81% | 6270.79 | 581.32 | 5.81% | 75.7 | 11.17 | 6 | 736 | 78 | ×8 (QUSDT) | 9 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 187.28 | -259.19 | 235, 5565.90 | 71, -2397.72 | 23.68 | -33.77 | 0.70 | 2300.72 (23.01%) | 1189.44 (11.89%) | AINUSDT |
| November 2026 | 143.01 | -240.36 | 192, 3562.47 | 62, -1926.23 | 18.55 | -31.07 | 0.60 | 1339.98 (13.40%) | 851.63 (8.52%) | BULLAUSDT |
| December 1–18 2026 | 236.60 | -201.50 | 130, 2523.09 | 46, -1056.74 | 19.41 | -22.97 | 0.84 | 1065.25 (10.65%) | 575.93 (5.76%) | POWERUSDT |
| all tune days | 236.60 | -259.19 | 557, 11651.47 | 179, -5380.68 | 20.92 | -30.06 | 0.70 | 5221.31 (52.21%) | 3450.57 (34.51%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 591 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 40.0 | 281688 | 11.2 | 107.21 | 4 |
| November 2026 | 496 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 40.0 | 150292 | 10.9 | 65.98 | 2 (open) |
| December 1–18 2026 | 325 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 35.0 | 116848 | 12.5 | 90.24 | 3 |
| all tune days | 1412 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 40.0 | 549727 | 11.4 | 88.82 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 29.17 / 33.79 / 37.84; November 2026 12.63 / 17.58 / 21.19; December 1–18 2026 7.92 / 15.79 / 19.33; 

### `edge:46` — cell of stage edge (, base r2:240:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=2;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 11.27 · v2 mean score 20.79 · lowest block November 2026 (per-block m %/30 d: October 2026 33.07, November 2026 15.85, December 1–18 2026 25.83) · phases 4 · net per 1 000 $ mean open 578299 (guard 189319) · coins traded 77 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 31.09% | 30.09% | 3109.15 | 602.62 | 6.03% | 76.8 | 11.94 | 4 | 285 | 43 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 4000 | 14.08% | 14.08% | 1407.71 | 349.90 | 3.50% | 76.2 | 8.75 | 4 | 240 | 35 | ×8 (AKEUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.65% | 24.42% | 1465.06 | 227.03 | 2.27% | 74.5 | 12.15 | 4 | 165 | 39 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 59.82% | 22.72% | 5981.92 | 602.62 | 6.03% | 76.1 | 10.80 | 4 | 690 | 77 | ×8 (QUSDT) | 9 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 187.28 | -259.19 | 219, 5365.58 | 66, -2256.44 | 24.50 | -34.19 | 0.72 | 2227.54 (22.28%) | 1091.77 (10.92%) | AINUSDT |
| November 2026 | 143.01 | -349.90 | 183, 3379.88 | 57, -1972.17 | 18.47 | -34.60 | 0.53 | 1140.70 (11.41%) | 744.84 (7.45%) | BULLAUSDT |
| December 1–18 2026 | 236.60 | -201.50 | 123, 2431.82 | 42, -966.76 | 19.77 | -23.02 | 0.86 | 1050.54 (10.51%) | 537.82 (5.38%) | POWERUSDT |
| all tune days | 236.60 | -349.90 | 525, 11177.28 | 165, -5195.36 | 21.29 | -31.49 | 0.68 | 4958.51 (49.59%) | 3331.20 (33.31%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 556 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 40.0 | 286673 | 10.8 | 111.84 | 4 |
| November 2026 | 463 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 136999 | 10.3 | 60.81 | 2 (open) |
| December 1–18 2026 | 302 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 35.0 | 125414 | 11.7 | 97.02 | 3 |
| all tune days | 1321 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 40.0 | 552879 | 10.8 | 90.57 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 29.38 / 34.18 / 38.63; November 2026 11.90 / 15.85 / 21.07; December 1–18 2026 8.43 / 15.50 / 20.27; 

### `edge:60` — cell of stage edge (, base r2:75:2.5:a0.3@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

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

### `edge:61` — cell of stage edge (, base r2:150:2.5:a0.3@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 7.81 · v2 mean score 14.05 · lowest block November 2026 (per-block m %/30 d: October 2026 23.03, November 2026 9.95, December 1–18 2026 18.27) · phases 4 · net per 1 000 $ mean open 591045 (guard 189319) · coins traded 42 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 23.13% | 22.38% | 2312.90 | 333.61 | 3.34% | 80.3 | 10.10 | 3 | 223 | 20 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 12.09% | 12.09% | 1208.98 | 230.12 | 2.30% | 74.5 | 11.11 | 4 | 165 | 21 | ×6 (AGTUSDT) | 6 |
| December 1–18 2026 | 18 | 10000 | 3500 | 9.13% | 15.21% | 912.71 | 220.53 | 2.21% | 71.8 | 8.98 | 3 | 110 | 18 | ×6 (ICNTUSDT) | 6 |
| all tune days | 79 | 10000 | 4000 | 44.35% | 16.84% | 4434.58 | 333.61 | 3.34% | 76.5 | 9.70 | 4 | 498 | 45 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 145.95 | -259.19 | 179, 4067.73 | 44, -1754.84 | 22.72 | -39.88 | 0.57 | 1743.83 (17.44%) | 709.25 (7.09%) | AINUSDT |
| November 2026 | 143.01 | -230.12 | 123, 2302.29 | 42, -1093.31 | 18.72 | -26.03 | 0.72 | 1006.21 (10.06%) | 649.70 (6.50%) | AINUSDT |
| December 1–18 2026 | 236.60 | -189.29 | 79, 1696.83 | 31, -784.12 | 21.48 | -25.29 | 0.85 | 555.27 (5.55%) | 244.30 (2.44%) | LYNUSDT |
| all tune days | 236.60 | -259.19 | 381, 8066.85 | 117, -3632.27 | 21.17 | -31.05 | 0.68 | 3648.57 (36.49%) | 2387.06 (23.87%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 440 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 284044 | 8.1 | 105.13 | 4 |
| November 2026 | 330 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 30.0 | 172904 | 7.0 | 73.27 | 1 |
| December 1–18 2026 | 203 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.35 | 0.00 | 30.0 | 127714 | 7.1 | 89.92 | 5 |
| all tune days | 973 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 592951 | 7.5 | 91.15 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 21.84 / 23.80 / 32.83; November 2026 7.81 / 9.95 / 12.09; December 1–18 2026 7.67 / 10.96 / 12.96; 

### `edge:62` — cell of stage edge (, base r2:180:2.5:a0.3@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 8.59 · v2 mean score 14.81 · lowest block November 2026 (per-block m %/30 d: October 2026 22.54, November 2026 9.99, December 1–18 2026 19.13) · phases 4 · net per 1 000 $ mean open 598577 (guard 189319) · coins traded 41 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 22.97% | 22.23% | 2297.15 | 333.61 | 3.34% | 80.8 | 10.20 | 3 | 214 | 20 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 11.36% | 11.36% | 1136.17 | 230.12 | 2.30% | 74.1 | 10.55 | 4 | 158 | 20 | ×6 (AGTUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 3500 | 9.44% | 15.73% | 943.89 | 197.07 | 1.97% | 72.2 | 9.49 | 3 | 108 | 18 | ×5 (ICNTUSDT) | 6 |
| all tune days | 79 | 10000 | 4000 | 43.77% | 16.62% | 4377.21 | 333.61 | 3.34% | 76.7 | 9.73 | 4 | 480 | 44 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 145.95 | -259.19 | 173, 3963.95 | 41, -1666.79 | 22.91 | -40.65 | 0.56 | 1733.19 (17.33%) | 644.20 (6.44%) | AGTUSDT |
| November 2026 | 143.01 | -230.12 | 117, 2220.81 | 41, -1084.65 | 18.98 | -26.45 | 0.72 | 935.85 (9.36%) | 598.76 (5.99%) | AINUSDT |
| December 1–18 2026 | 236.60 | -165.84 | 78, 1692.92 | 30, -749.03 | 21.70 | -24.97 | 0.87 | 584.86 (5.85%) | 267.17 (2.67%) | LYNUSDT |
| all tune days | 236.60 | -259.19 | 368, 7877.68 | 112, -3500.47 | 21.41 | -31.25 | 0.68 | 3586.92 (35.87%) | 2297.62 (22.98%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 418 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 292636 | 7.8 | 109.91 | 4 |
| November 2026 | 318 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 30.0 | 166676 | 6.8 | 71.46 | 1 |
| December 1–18 2026 | 200 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.35 | 0.00 | 25.0 | 135435 | 7.0 | 94.39 | 5 |
| all tune days | 936 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 603183 | 7.3 | 93.53 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 21.63 / 23.29 / 32.02; November 2026 8.56 / 9.99 / 11.36; December 1–18 2026 9.44 / 11.48 / 13.05; 

### `edge:63` — cell of stage edge (, base r2:240:2.5:a0.3@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 9.40 · v2 mean score 15.69 · lowest block November 2026 (per-block m %/30 d: October 2026 22.67, November 2026 10.53, December 1–18 2026 20.83) · phases 4 · net per 1 000 $ mean open 673801 (guard 189319) · coins traded 41 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 22.35% | 21.63% | 2235.00 | 333.61 | 3.34% | 80.7 | 10.49 | 3 | 197 | 19 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 11.25% | 11.25% | 1125.02 | 349.90 | 3.50% | 76.7 | 9.29 | 4 | 150 | 20 | ×6 (AGTUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 3500 | 10.96% | 18.27% | 1096.17 | 69.99 | 0.70% | 74.3 | 12.12 | 2 | 101 | 18 | ×5 (ATUSDT) | 4 |
| all tune days | 79 | 10000 | 4000 | 44.56% | 16.92% | 4456.19 | 349.90 | 3.50% | 77.9 | 10.23 | 4 | 448 | 43 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 145.95 | -259.19 | 159, 3766.72 | 38, -1531.72 | 23.69 | -40.31 | 0.59 | 1648.15 (16.48%) | 585.99 (5.86%) | QUSDT |
| November 2026 | 143.01 | -349.90 | 115, 2233.65 | 35, -1108.63 | 19.42 | -31.68 | 0.61 | 929.12 (9.29%) | 576.47 (5.76%) | AINUSDT |
| December 1–18 2026 | 236.60 | -61.65 | 75, 1615.38 | 26, -519.21 | 21.54 | -19.97 | 1.08 | 744.98 (7.45%) | 417.05 (4.17%) | LYNUSDT |
| all tune days | 236.60 | -349.90 | 349, 7615.75 | 99, -3159.56 | 21.82 | -31.91 | 0.68 | 3707.89 (37.08%) | 2388.66 (23.89%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 385 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 297111 | 7.5 | 116.10 | 4 |
| November 2026 | 299 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 30.0 | 174266 | 6.5 | 75.25 | 4 |
| December 1–18 2026 | 184 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.35 | 0.00 | 25.0 | 176485 | 6.2 | 119.15 | 1 |
| all tune days | 868 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 653535 | 6.8 | 102.68 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 22.35 / 23.42 / 31.78; November 2026 8.98 / 10.53 / 11.25; December 1–18 2026 10.96 / 12.50 / 14.60; 

### `edge:64` — cell of stage edge (, base r2:75:2.5:a0.3@2:10:1:1:2880:0;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.41 · v2 mean score 27.12 · lowest block November 2026 (per-block m %/30 d: October 2026 37.58, November 2026 22.15, December 1–18 2026 34.03) · phases 4 · net per 1 000 $ mean open 554457 (guard 189319) · coins traded 81 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 35.80% | 34.64% | 3579.58 | 405.79 | 4.06% | 76.7 | 12.31 | 4 | 425 | 46 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 20.59% | 20.59% | 2059.13 | 617.60 | 6.18% | 74.8 | 8.70 | 7 | 341 | 40 | ×8 (AKEUSDT) | 3 (open at the end) |
| December 1–18 2026 | 18 | 10000 | 5000 | 20.82% | 34.70% | 2082.25 | 495.46 | 4.95% | 73.7 | 10.16 | 3 | 232 | 40 | ×7 (AVAAIUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 77.21% | 29.32% | 7720.96 | 617.60 | 6.18% | 75.4 | 10.50 | 7 | 998 | 85 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 187.28 | -278.39 | 326, 7398.13 | 99, -3818.55 | 22.69 | -38.57 | 0.59 | 2716.58 (27.17%) | 1657.63 (16.58%) | AGTUSDT |
| November 2026 | 122.39 | -308.64 | 255, 4850.49 | 86, -2791.36 | 19.02 | -32.46 | 0.59 | 1736.35 (17.36%) | 1181.36 (11.81%) | EVAAUSDT |
| December 1–18 2026 | 407.28 | -259.69 | 171, 3669.04 | 61, -1586.79 | 21.46 | -26.01 | 0.82 | 1324.37 (13.24%) | 877.26 (8.77%) | LYNUSDT |
| all tune days | 407.28 | -308.64 | 752, 15917.66 | 246, -8196.71 | 21.17 | -33.32 | 0.64 | 6449.97 (64.50%) | 4852.83 (48.53%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 857 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 40.0 | 236400 | 15.1 | 83.54 | 3 |
| November 2026 | 687 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 40.0 | 148464 | 13.9 | 59.95 | 2 (open) |
| December 1–18 2026 | 434 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 35.0 | 137415 | 15.2 | 95.96 | 3 |
| all tune days | 1978 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 40.0 | 526621 | 14.7 | 78.07 | 6 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.53 / 38.83 / 48.37; November 2026 19.75 / 22.15 / 25.24; December 1–18 2026 12.27 / 20.42 / 23.38; 

### `edge:65` — cell of stage edge (, base r2:75:2.5:a0.3@2:10:1:1:4320:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 14.57 · v2 mean score 22.16 · lowest block November 2026 (per-block m %/30 d: October 2026 27.92, November 2026 16.57, December 1–18 2026 29.54) · phases 4 · net per 1 000 $ mean open 614527 (guard 189319) · coins traded 47 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 27.06% | 26.19% | 2705.83 | 333.61 | 3.34% | 78.6 | 11.20 | 3 | 294 | 27 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 17.93% | 17.93% | 1792.85 | 370.10 | 3.70% | 72.5 | 10.33 | 5 | 229 | 24 | ×8 (PORTALUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.69% | 29.48% | 1768.94 | 221.71 | 2.22% | 72.1 | 9.40 | 3 | 147 | 22 | ×7 (POWERUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 62.68% | 23.80% | 6267.62 | 370.10 | 3.70% | 75.1 | 10.21 | 5 | 670 | 53 | ×8 (QUSDT) | 5 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 145.95 | -278.39 | 231, 5196.02 | 63, -2490.19 | 22.49 | -39.53 | 0.57 | 1923.08 (19.23%) | 928.96 (9.29%) | AGTUSDT |
| November 2026 | 122.39 | -308.64 | 166, 3538.40 | 63, -1745.56 | 21.32 | -27.71 | 0.77 | 1431.81 (14.32%) | 930.40 (9.30%) | AKEUSDT |
| December 1–18 2026 | 407.28 | -189.29 | 106, 2741.42 | 41, -972.48 | 25.86 | -23.72 | 1.09 | 1011.06 (10.11%) | 596.60 (5.97%) | LYNUSDT |
| all tune days | 407.28 | -308.64 | 503, 11475.84 | 167, -5208.22 | 22.81 | -31.19 | 0.73 | 5095.12 (50.95%) | 3595.22 (35.95%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 597 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 250677 | 10.8 | 90.65 | 4 |
| November 2026 | 474 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 183676 | 9.8 | 75.65 | 1 (open) |
| December 1–18 2026 | 283 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.00 | 35.0 | 182579 | 9.7 | 125.01 | 3 |
| all tune days | 1354 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.00 | 40.0 | 617507 | 10.1 | 92.58 | 3 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 27.06 / 28.85 / 39.92; November 2026 13.93 / 16.57 / 17.93; December 1–18 2026 13.08 / 17.73 / 20.89; 

### `edge:66` — cell of stage edge (, base r2:75:2.5:a0.3@2:10:1:1:5760:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 11.89 · v2 mean score 20.05 · lowest block November 2026 (per-block m %/30 d: October 2026 29.78, November 2026 14.43, December 1–18 2026 26.46) · phases 4 · net per 1 000 $ mean open 557156 (guard 189319) · coins traded 49 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 29.88% | 28.91% | 2987.58 | 333.61 | 3.34% | 79.0 | 11.76 | 3 | 300 | 28 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 14.76% | 14.76% | 1475.79 | 610.46 | 6.10% | 72.2 | 6.65 | 6 | 255 | 27 | ×8 (AKEUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.81% | 26.35% | 1580.86 | 392.41 | 3.92% | 72.1 | 7.92 | 3 | 154 | 23 | ×7 (POWERUSDT) | 7 |
| all tune days | 79 | 10000 | 5000 | 60.44% | 22.95% | 6044.23 | 610.46 | 6.10% | 75.0 | 8.88 | 6 | 709 | 56 | ×8 (QUSDT) | 17 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 145.95 | -278.39 | 237, 5477.76 | 63, -2490.19 | 23.11 | -39.53 | 0.58 | 2204.83 (22.05%) | 1063.26 (10.63%) | AGTUSDT |
| November 2026 | 122.39 | -308.64 | 184, 3823.86 | 71, -2348.08 | 20.78 | -33.07 | 0.63 | 1203.59 (12.04%) | 784.60 (7.85%) | AGTUSDT |
| December 1–18 2026 | 407.28 | -259.69 | 111, 2823.87 | 43, -1243.01 | 25.44 | -28.91 | 0.88 | 822.99 (8.23%) | 395.36 (3.95%) | LYNUSDT |
| all tune days | 407.28 | -308.64 | 532, 12125.50 | 177, -6081.27 | 22.79 | -34.36 | 0.66 | 4860.43 (48.60%) | 3274.33 (32.74%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 618 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 272807 | 11.0 | 96.69 | 4 |
| November 2026 | 535 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 132397 | 11.1 | 55.17 | 1 (open) |
| December 1–18 2026 | 298 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.00 | 35.0 | 147987 | 10.7 | 106.10 | 4 |
| all tune days | 1451 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.00 | 40.0 | 551268 | 11.0 | 83.31 | 15 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 29.06 / 30.77 / 41.55; November 2026 10.25 / 14.43 / 15.33; December 1–18 2026 8.57 / 15.88 / 19.54; 

### `edge:67` — cell of stage edge (, base r2:75:2.5:a0.3@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=114.28571428571428;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 12.82 · v2 mean score 26.53 · lowest block November 2026 (per-block m %/30 d: October 2026 31.41, November 2026 19.47, December 1–18 2026 35.18) · phases 4 · net per 1 000 $ mean open 248169 (guard 189319) · coins traded 42 · netted 3.8 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/pass/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 32.99% | 31.92% | 3298.56 | 444.70 | 4.45% | 80.0 | 15.88 | 4 | 260 | 23 | ×8 (QUSDT) | 3 |
| November 2026 | 30 | 10000 | 3500 | 21.83% | 21.83% | 2182.56 | 331.18 | 3.31% | 73.4 | 8.88 | 4 | 177 | 18 | ×7 (PORTALUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.87% | 24.78% | 1486.63 | 491.20 | 4.91% | 77.4 | 5.27 | 3 | 115 | 18 | ×10 (POWERUSDT) | 11 |
| all tune days | 79 | 10000 | 5000 | 69.68% | 26.46% | 6967.74 | 491.20 | 4.91% | 77.4 | 8.99 | 4 | 552 | 42 | ×10 (POWERUSDT) | 11 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 154.13 | -375.19 | 208, 5628.68 | 52, -2330.12 | 27.06 | -44.81 | 0.60 | 2456.70 (24.57%) | 1175.56 (11.76%) | QUSDT |
| November 2026 | 234.87 | -198.06 | 130, 3933.14 | 47, -1750.58 | 30.25 | -37.25 | 0.81 | 1404.60 (14.05%) | 416.57 (4.17%) | PORTALUSDT |
| December 1–18 2026 | 435.58 | -405.16 | 89, 2967.35 | 26, -1480.73 | 33.34 | -56.95 | 0.59 | 634.96 (6.35%) | 226.43 (2.26%) | LYNUSDT |
| all tune days | 435.58 | -405.16 | 427, 12529.17 | 125, -5561.43 | 29.34 | -44.49 | 0.66 | 5945.70 (59.46%) | 4278.80 (42.79%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 498 | 1.20 | 13.94 | 4.42 | 1.45 | none | 0.00 | 0.40 | 0.10 | 40.0 | 111989 | 29.5 | 132.47 | 0 |
| November 2026 | 339 | 2.06 | 3.26 | 4.72 | 12.75 | none | 0.00 | 0.35 | 0.10 | 35.0 | 83885 | 26.0 | 128.76 | 4 |
| December 1–18 2026 | 229 | 6.99 | 29.90 | 0.87 | 0.06 | none | 0.00 | 0.50 | 0.10 | 50.0 | 47678 | 31.2 | 129.84 | 10 |
| all tune days | 1066 | 2.72 | 14.00 | 3.75 | 4.66 | none | 0.00 | 0.50 | 0.10 | 50.0 | 244115 | 28.5 | 130.73 | 10 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 23.38 / 32.46 / 38.69; November 2026 12.93 / 19.47 / 26.24; December 1–18 2026 14.87 / 21.11 / 28.60; 

### `edge:68` — cell of stage edge (, base r2:75:2.5:a0.3@2:10:1:1:2880:2;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 9.71 · v2 mean score 23.06 · lowest block November 2026 (per-block m %/30 d: October 2026 28.52, November 2026 15.35, December 1–18 2026 30.32) · phases 4 · net per 1 000 $ mean open 403009 (guard 189319) · coins traded 44 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 34.27% | 33.17% | 3427.37 | 377.29 | 3.77% | 80.7 | 15.05 | 4 | 264 | 23 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4000 | 8.63% | 8.63% | 863.43 | 517.59 | 5.18% | 72.6 | 4.88 | 3 | 164 | 19 | ×6 (AGTUSDT) | 13 |
| December 1–18 2026 | 18 | 10000 | 4500 | 17.75% | 29.58% | 1774.94 | 236.55 | 2.37% | 78.0 | 8.66 | 2 | 118 | 18 | ×6 (CLOUSDT) | 6 |
| all tune days | 79 | 10000 | 4500 | 60.66% | 23.03% | 6065.75 | 517.59 | 5.18% | 77.7 | 9.46 | 4 | 546 | 43 | ×8 (QUSDT) | 13 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 206.48 | -306.27 | 213, 5376.37 | 51, -1949.00 | 25.24 | -38.22 | 0.66 | 2452.12 (24.52%) | 1179.47 (11.79%) | AINUSDT |
| November 2026 | 226.88 | -327.48 | 119, 2928.10 | 45, -2064.67 | 24.61 | -45.88 | 0.54 | 440.66 (4.41%) | -179.55 (-1.80%) | AGTUSDT |
| December 1–18 2026 | 218.30 | -196.57 | 92, 2693.70 | 26, -918.76 | 29.28 | -35.34 | 0.83 | 1063.11 (10.63%) | 598.38 (5.98%) | LYNUSDT |
| all tune days | 226.88 | -327.48 | 424, 10998.17 | 122, -4932.43 | 25.94 | -40.43 | 0.64 | 5094.99 (50.95%) | 3257.60 (32.58%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 535 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.10 | 40.0 | 191941 | 17.9 | 128.13 | 2 |
| November 2026 | 342 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 30.0 | 54882 | 15.7 | 50.49 | 7 |
| December 1–18 2026 | 225 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.05 | 30.0 | 134573 | 13.2 | 157.77 | 2 |
| all tune days | 1102 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.45 | 0.10 | 40.0 | 379428 | 16.0 | 110.09 | 7 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 24.05 / 29.47 / 34.27; November 2026 8.63 / 15.35 / 19.92; December 1–18 2026 16.63 / 18.19 / 21.91; 

### `edge:69` — cell of stage edge (, base r2:75:2.5:a0.3@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=5400;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 7.32 · v2 mean score 19.68 · lowest block November 2026 (per-block m %/30 d: October 2026 35.37, November 2026 11.13, December 1–18 2026 15.28) · phases 4 · net per 1 000 $ mean open 449799 (guard 189319) · coins traded 48 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 3000 | 38.34% | 37.10% | 3833.86 | 256.54 | 2.57% | 81.5 | 12.13 | 3 | 335 | 25 | ×6 (AGTUSDT) | 4 |
| November 2026 | 30 | 10000 | 3500 | 11.08% | 11.08% | 1108.42 | 421.42 | 4.21% | 76.0 | 5.50 | 4 | 242 | 18 | ×6 (AGTUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 5.95% | 9.92% | 595.18 | 825.32 | 8.25% | 70.8 | 2.81 | 4 | 144 | 21 | ×10 (POWERUSDT) | 13 |
| all tune days | 79 | 10000 | 5000 | 55.37% | 21.03% | 5537.45 | 825.32 | 8.25% | 77.5 | 7.31 | 4 | 721 | 48 | ×10 (POWERUSDT) | 13 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 190.91 | -254.75 | 273, 6011.83 | 62, -2177.97 | 22.02 | -35.13 | 0.63 | 2661.25 (26.61%) | 1238.38 (12.38%) | QUSDT |
| November 2026 | 149.64 | -215.22 | 184, 3675.03 | 58, -2566.61 | 19.97 | -44.25 | 0.45 | 802.70 (8.03%) | 374.56 (3.75%) | AKEUSDT |
| December 1–18 2026 | 443.41 | -307.38 | 102, 2701.38 | 42, -2106.20 | 26.48 | -50.15 | 0.53 | 10.06 (0.10%) | -317.47 (-3.17%) | LYNUSDT |
| all tune days | 443.41 | -307.38 | 559, 12388.24 | 162, -6850.78 | 22.16 | -42.29 | 0.52 | 4225.83 (42.26%) | 2442.70 (24.43%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 659 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.30 | 0.05 | 30.0 | 358655 | 10.7 | 116.35 | 1 |
| November 2026 | 480 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.35 | 0.05 | 30.0 | 83029 | 13.3 | 46.18 | 6 |
| December 1–18 2026 | 293 | 0.34 | 27.99 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 50.0 | 43731 | 13.6 | 40.63 | 2 |
| all tune days | 1432 | 0.07 | 3.01 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 50.0 | 447827 | 12.4 | 77.34 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.78 / 36.55 / 39.73; November 2026 5.64 / 11.13 / 12.10; December 1–18 2026 5.95 / 9.17 / 14.60; 

### `edge:70` — cell of stage edge (, base r2:75:2.5:a0.3@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=7200;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 8.41 · v2 mean score 20.41 · lowest block November 2026 (per-block m %/30 d: October 2026 38.66, November 2026 11.26, December 1–18 2026 17.18) · phases 4 · net per 1 000 $ mean open 401659 (guard 189319) · coins traded 51 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 5000 | 40.52% | 39.21% | 4051.83 | 375.25 | 3.75% | 82.2 | 11.35 | 3 | 370 | 25 | ×10 (AINUSDT) | 4 |
| November 2026 | 30 | 10000 | 3500 | 9.69% | 9.69% | 968.87 | 485.01 | 4.85% | 74.0 | 4.85 | 4 | 250 | 20 | ×7 (AINUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 5000 | 8.75% | 14.58% | 874.96 | 814.99 | 8.15% | 73.3 | 3.53 | 4 | 161 | 23 | ×10 (POWERUSDT) | 12 |
| all tune days | 79 | 10000 | 5000 | 58.96% | 22.39% | 5895.65 | 814.99 | 8.15% | 77.7 | 6.97 | 4 | 781 | 51 | ×10 (AINUSDT) | 12 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 169.25 | -313.31 | 304, 6557.45 | 66, -2505.62 | 21.57 | -37.96 | 0.57 | 2607.10 (26.07%) | 1154.11 (11.54%) | QUSDT |
| November 2026 | 156.27 | -251.52 | 185, 4022.61 | 65, -3053.74 | 21.74 | -46.98 | 0.46 | 490.34 (4.90%) | -127.40 (-1.27%) | AKEUSDT |
| December 1–18 2026 | 435.58 | -396.81 | 118, 3030.08 | 43, -2155.12 | 25.68 | -50.12 | 0.51 | 268.39 (2.68%) | -158.58 (-1.59%) | LYNUSDT |
| all tune days | 435.58 | -396.81 | 607, 13610.13 | 174, -7714.48 | 22.42 | -44.34 | 0.51 | 4450.93 (44.51%) | 2307.14 (23.07%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 733 | 0.14 | 1.24 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 50.0 | 315213 | 12.9 | 110.55 | 1 |
| November 2026 | 503 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.35 | 0.05 | 35.0 | 63015 | 15.4 | 38.52 | 6 |
| December 1–18 2026 | 331 | 0.30 | 19.04 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 50.0 | 48187 | 18.2 | 52.87 | 1 |
| all tune days | 1567 | 0.13 | 3.68 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 50.0 | 392522 | 15.0 | 75.25 | 1 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 30.56 / 39.95 / 40.52; November 2026 7.53 / 11.26 / 13.22; December 1–18 2026 8.75 / 10.31 / 15.59; 

### `edge:71` — cell of stage edge (, base r2:75:2.5:a0.3@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.00005;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 7.02 · v2 mean score 17.80 · lowest block November 2026 (per-block m %/30 d: October 2026 23.63, November 2026 8.79, December 1–18 2026 27.00) · phases 4 · net per 1 000 $ mean open 549819 (guard 189319) · coins traded 43 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 7000 | 23.75% | 22.98% | 2374.67 | 333.61 | 3.34% | 78.2 | 9.23 | 3 | 266 | 22 | ×8 (QUSDT) | 13 |
| November 2026 | 30 | 10000 | 4000 | 11.24% | 11.24% | 1124.33 | 345.68 | 3.46% | 72.6 | 7.52 | 5 | 186 | 22 | ×8 (PORTALUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 3500 | 16.20% | 26.99% | 1619.52 | 229.22 | 2.29% | 72.5 | 8.71 | 3 | 131 | 18 | ×6 (ICNTUSDT) | 5 |
| all tune days | 79 | 10000 | 7000 | 51.19% | 19.44% | 5118.52 | 345.68 | 3.46% | 75.1 | 8.34 | 5 | 583 | 48 | ×8 (QUSDT) | 13 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 145.95 | -278.39 | 208, 4807.28 | 58, -2432.61 | 23.11 | -41.94 | 0.55 | 1698.11 (16.98%) | 683.24 (6.83%) | AGTUSDT |
| November 2026 | 121.32 | -308.64 | 135, 2609.41 | 51, -1485.07 | 19.33 | -29.12 | 0.66 | 801.60 (8.02%) | 465.98 (4.66%) | AKEUSDT |
| December 1–18 2026 | 407.28 | -189.29 | 95, 2515.59 | 36, -896.07 | 26.48 | -24.89 | 1.06 | 861.65 (8.62%) | 545.22 (5.45%) | LYNUSDT |
| all tune days | 407.28 | -308.64 | 438, 9932.28 | 145, -4813.76 | 22.68 | -33.20 | 0.68 | 4241.97 (42.42%) | 2864.12 (28.64%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 545 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.70 | 0.00 | 40.0 | 214500 | 11.1 | 87.14 | 11 |
| November 2026 | 384 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 138885 | 8.1 | 58.56 | 1 (open) |
| December 1–18 2026 | 249 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.35 | 0.00 | 30.0 | 203518 | 8.0 | 130.08 | 4 |
| all tune days | 1178 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.70 | 0.00 | 40.0 | 554460 | 9.2 | 86.90 | 11 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 21.68 / 24.42 / 34.38; November 2026 7.70 / 8.79 / 11.24; December 1–18 2026 11.50 / 16.20 / 18.95; 

### `edge:72` — cell of stage edge (, base r2:75:2.5:a0.3@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0008;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 6.58 · v2 mean score 17.35 · lowest block November 2026 (per-block m %/30 d: October 2026 22.51, November 2026 8.48, December 1–18 2026 26.97) · phases 4 · net per 1 000 $ mean open 573061 (guard 189319) · coins traded 42 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 22.29% | 21.57% | 2228.56 | 333.61 | 3.34% | 77.9 | 8.97 | 3 | 263 | 21 | ×7 (AINUSDT) | 13 |
| November 2026 | 30 | 10000 | 4000 | 11.11% | 11.11% | 1110.81 | 345.68 | 3.46% | 72.7 | 7.44 | 5 | 187 | 22 | ×8 (PORTALUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 3500 | 16.19% | 26.98% | 1619.05 | 229.22 | 2.29% | 72.5 | 8.70 | 3 | 131 | 18 | ×6 (ICNTUSDT) | 5 |
| all tune days | 79 | 10000 | 4000 | 49.58% | 18.83% | 4958.41 | 345.68 | 3.46% | 75.0 | 8.21 | 5 | 581 | 47 | ×8 (PORTALUSDT) | 13 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 145.95 | -278.39 | 205, 4685.47 | 58, -2456.92 | 22.86 | -42.36 | 0.54 | 1551.97 (15.52%) | 628.21 (6.28%) | AGTUSDT |
| November 2026 | 121.52 | -308.64 | 136, 2574.86 | 51, -1464.05 | 18.93 | -28.71 | 0.66 | 788.82 (7.89%) | 453.37 (4.53%) | AKEUSDT |
| December 1–18 2026 | 407.28 | -189.29 | 95, 2515.38 | 36, -896.33 | 26.48 | -24.90 | 1.06 | 861.18 (8.61%) | 544.75 (5.45%) | LYNUSDT |
| all tune days | 407.28 | -308.64 | 436, 9775.71 | 145, -4817.29 | 22.42 | -33.22 | 0.67 | 4081.84 (40.82%) | 2684.94 (26.85%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 534 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 35.0 | 245634 | 9.1 | 83.47 | 4 |
| November 2026 | 385 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 138262 | 8.0 | 57.70 | 1 (open) |
| December 1–18 2026 | 249 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.35 | 0.00 | 30.0 | 203464 | 8.0 | 130.04 | 4 |
| all tune days | 1168 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.00 | 40.0 | 588595 | 8.4 | 84.90 | 11 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 20.00 / 23.26 / 32.84; November 2026 7.29 / 8.48 / 11.11; December 1–18 2026 11.46 / 16.18 / 18.94; 

### `edge:73` — cell of stage edge (, base r2:75:2.5:a0.3@2:10:1:1:2880:2;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.25;lk=2;ln=10, stage edge)

S = 4.79 · v2 mean score 25.18 · lowest block November 2026 (per-block m %/30 d: October 2026 47.73, November 2026 7.37, December 1–18 2026 30.53) · phases 4 · net per 1 000 $ mean open 381209 (guard 189319) · coins traded 51 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 6000 | 45.85% | 44.37% | 4584.85 | 581.63 | 5.82% | 79.6 | 10.22 | 5 | 500 | 26 | ×10 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 6000 | 10.87% | 10.87% | 1086.96 | 628.04 | 6.28% | 71.5 | 4.05 | 9 | 344 | 26 | ×10 (PORTALUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 6500 | 17.91% | 29.85% | 1790.71 | 684.32 | 6.84% | 70.8 | 5.54 | 6 | 233 | 21 | ×8 (ICNTUSDT) | 8 |
| all tune days | 79 | 10000 | 6500 | 74.63% | 28.34% | 7462.53 | 909.70 | 9.10% | 75.1 | 6.90 | 9 | 1077 | 55 | ×10 (QUSDT) | 20 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 160.68 | -400.53 | 398, 10265.06 | 102, -5680.21 | 25.79 | -55.69 | 0.46 | 3097.57 (30.98%) | 1673.29 (16.73%) | AINUSDT |
| November 2026 | 166.64 | -421.85 | 246, 5052.78 | 98, -3965.81 | 20.54 | -40.47 | 0.51 | 728.26 (7.28%) | 290.55 (2.91%) | AKEUSDT |
| December 1–18 2026 | 483.65 | -524.67 | 165, 4813.10 | 68, -3022.39 | 29.17 | -44.45 | 0.66 | 541.64 (5.42%) | 21.76 (0.22%) | LYNUSDT |
| all tune days | 483.65 | -524.67 | 809, 20130.94 | 268, -12668.41 | 24.88 | -47.27 | 0.53 | 5930.86 (59.31%) | 3713.77 (37.14%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 1260 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.60 | 0.10 | 50.0 | 219893 | 20.9 | 72.78 | 4 |
| November 2026 | 855 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.60 | 0.05 | 50.0 | 61097 | 17.8 | 25.43 | 1 (open) |
| December 1–18 2026 | 597 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.65 | 0.10 | 40.0 | 91229 | 19.6 | 59.99 | 6 |
| all tune days | 2712 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.65 | 0.10 | 50.0 | 384464 | 19.4 | 55.03 | 11 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 45.85 / 49.32 / 57.76; November 2026 5.72 / 7.37 / 10.87; December 1–18 2026 15.28 / 18.32 / 21.62; 

### `edge:74` — cell of stage edge (, base r2:150:2.5:a0.3@2:10:1:1:2880:0;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 18.58 · v2 mean score 22.97 · lowest block November 2026 (per-block m %/30 d: October 2026 34.89, November 2026 23.35, December 1–18 2026 28.39) · phases 4 · net per 1 000 $ mean open 582172 (guard 189319) · coins traded 80 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 33.83% | 32.74% | 3382.89 | 353.94 | 3.54% | 77.4 | 12.50 | 4 | 363 | 45 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 22.14% | 22.14% | 2214.24 | 409.69 | 4.10% | 77.1 | 11.97 | 6 | 301 | 40 | ×8 (AKEUSDT) | 3 (open at the end) |
| December 1–18 2026 | 18 | 10000 | 5000 | 14.74% | 24.56% | 1473.84 | 421.16 | 4.21% | 74.1 | 12.67 | 3 | 205 | 40 | ×7 (AVAAIUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 70.71% | 26.85% | 7070.96 | 421.16 | 4.21% | 76.5 | 12.26 | 6 | 869 | 84 | ×8 (QUSDT) | 6 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 187.28 | -259.19 | 281, 6406.47 | 82, -3023.58 | 22.80 | -36.87 | 0.62 | 2634.81 (26.35%) | 1518.29 (15.18%) | AGTUSDT |
| November 2026 | 143.01 | -240.36 | 232, 4397.89 | 69, -2183.66 | 18.96 | -31.65 | 0.60 | 1876.32 (18.76%) | 1265.33 (12.65%) | BULLAUSDT |
| December 1–18 2026 | 236.60 | -201.50 | 152, 2803.14 | 53, -1329.30 | 18.44 | -25.08 | 0.74 | 1063.54 (10.64%) | 589.87 (5.90%) | POWERUSDT |
| all tune days | 236.60 | -259.19 | 665, 13607.49 | 204, -6536.53 | 20.46 | -32.04 | 0.64 | 5918.22 (59.18%) | 4256.16 (42.56%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 715 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 40.0 | 258218 | 13.1 | 94.63 | 3 |
| November 2026 | 599 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 40.0 | 185380 | 11.9 | 73.93 | 2 (open) |
| December 1–18 2026 | 379 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 35.0 | 103961 | 14.2 | 77.78 | 3 |
| all tune days | 1693 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 40.0 | 547847 | 12.9 | 83.53 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.27 / 36.05 / 44.16; November 2026 15.80 / 23.35 / 25.33; December 1–18 2026 9.71 / 17.03 / 19.39; 

### `edge:75` — cell of stage edge (, base r2:180:2.5:a0.3@2:10:1:1:2880:0;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 18.38 · v2 mean score 22.87 · lowest block November 2026 (per-block m %/30 d: October 2026 32.47, November 2026 22.46, December 1–18 2026 28.66) · phases 4 · net per 1 000 $ mean open 573730 (guard 189319) · coins traded 79 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 31.62% | 30.60% | 3162.27 | 543.40 | 5.43% | 77.4 | 11.49 | 4 | 349 | 45 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 4000 | 20.74% | 20.74% | 2073.64 | 409.69 | 4.10% | 76.9 | 11.23 | 6 | 294 | 40 | ×8 (AKEUSDT) | 3 (open at the end) |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.05% | 25.09% | 1505.32 | 387.84 | 3.88% | 74.4 | 13.02 | 3 | 199 | 40 | ×7 (AVAAIUSDT) | 6 |
| all tune days | 79 | 10000 | 5000 | 67.41% | 25.60% | 6741.22 | 543.40 | 5.43% | 76.5 | 11.62 | 6 | 842 | 84 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 187.28 | -259.19 | 270, 6098.98 | 79, -2936.70 | 22.59 | -37.17 | 0.61 | 2411.85 (24.12%) | 1260.26 (12.60%) | AGTUSDT |
| November 2026 | 143.01 | -240.36 | 226, 4246.89 | 68, -2173.25 | 18.79 | -31.96 | 0.59 | 1754.70 (17.55%) | 1151.52 (11.52%) | BULLAUSDT |
| December 1–18 2026 | 236.60 | -201.50 | 148, 2777.87 | 51, -1272.55 | 18.77 | -24.95 | 0.75 | 1085.16 (10.85%) | 609.91 (6.10%) | POWERUSDT |
| all tune days | 236.60 | -259.19 | 644, 13123.73 | 198, -6382.51 | 20.38 | -32.23 | 0.63 | 5584.09 (55.84%) | 3960.10 (39.60%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 683 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 40.0 | 248847 | 12.7 | 92.60 | 2 |
| November 2026 | 583 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 40.0 | 177008 | 11.7 | 71.14 | 2 (open) |
| December 1–18 2026 | 372 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 35.0 | 108200 | 13.9 | 80.93 | 3 |
| all tune days | 1638 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 40.0 | 534798 | 12.6 | 82.31 | 2 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.60 / 33.56 / 44.00; November 2026 16.34 / 22.46 / 24.50; December 1–18 2026 12.33 / 17.20 / 20.46; 

### `edge:76` — cell of stage edge (, base r2:240:2.5:a0.3@2:10:1:1:2880:0;np=1;kg=0.035;cl=5;nw=1800;sf=0.0004;taux=0;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 16.39 · v2 mean score 22.85 · lowest block November 2026 (per-block m %/30 d: October 2026 33.53, November 2026 20.68, December 1–18 2026 31.39) · phases 4 · net per 1 000 $ mean open 602391 (guard 189319) · coins traded 79 · netted 0.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/pass/pass/pass/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 31.08% | 30.08% | 3107.94 | 524.11 | 5.24% | 77.1 | 11.73 | 4 | 327 | 44 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 4000 | 18.46% | 18.46% | 1845.81 | 386.47 | 3.86% | 78.1 | 10.68 | 4 | 279 | 40 | ×8 (AKEUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 16.67% | 27.79% | 1667.30 | 217.05 | 2.17% | 75.3 | 14.24 | 3 | 186 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 66.21% | 25.14% | 6621.05 | 524.11 | 5.24% | 77.0 | 11.79 | 4 | 792 | 83 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 187.28 | -259.19 | 252, 5856.59 | 75, -2748.65 | 23.24 | -36.65 | 0.63 | 2411.72 (24.12%) | 1203.14 (12.03%) | AGTUSDT |
| November 2026 | 143.01 | -349.90 | 218, 4049.02 | 61, -2203.21 | 18.57 | -36.12 | 0.51 | 1543.86 (15.44%) | 1042.97 (10.43%) | EVAAUSDT |
| December 1–18 2026 | 236.60 | -201.50 | 140, 2685.05 | 46, -1017.75 | 19.18 | -22.12 | 0.87 | 1235.27 (12.35%) | 713.94 (7.14%) | POWERUSDT |
| all tune days | 236.60 | -349.90 | 610, 12590.66 | 182, -5969.61 | 20.64 | -32.80 | 0.63 | 5642.10 (56.42%) | 4037.42 (40.37%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 641 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 40.0 | 253704 | 12.3 | 96.97 | 4 |
| November 2026 | 546 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.05 | 40.0 | 167969 | 11.0 | 67.61 | 2 |
| December 1–18 2026 | 347 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 35.0 | 128972 | 12.9 | 96.10 | 2 |
| all tune days | 1534 | 0.00 | 0.00 | 0.00 | 0.00 | none | 0.00 | 0.50 | 0.05 | 40.0 | 555194 | 11.9 | 86.32 | 4 |

Phase band, month % of D0 (min / median / max over the phases): October 2026 31.08 / 34.65 / 44.29; November 2026 15.04 / 20.68 / 23.61; December 1–18 2026 12.89 / 18.83 / 21.44; 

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
- `edge:1` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (9.01 %); worst 3-month stretch 44.63 % of D0; best month October 2026 (2369.25 $) and the sum without it 2093.74 $ (total 4463.00 $); net without the best day 4016.42 $; перехай carried across the months: 2026-10 6, 2026-11 6, 2026-12 6.
- `edge:2` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (9.32 %); worst 3-month stretch 44.06 % of D0; best month October 2026 (2353.57 $) and the sum without it 2052.11 $ (total 4405.68 $); net without the best day 3976.28 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 6.
- `edge:3` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (10.86 %); worst 3-month stretch 44.87 % of D0; best month October 2026 (2291.41 $) and the sum without it 2195.10 $ (total 4486.51 $); net without the best day 4080.62 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 4.
- `edge:4` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (20.72 %); worst 3-month stretch 78.31 % of D0; best month October 2026 (3671.41 $) and the sum without it 4159.24 $ (total 7830.65 $); net without the best day 6943.54 $; перехай carried across the months: 2026-10 6, 2026-11 3 (open), 2026-12 6.
- `edge:5` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.59 %); worst 3-month stretch 63.77 % of D0; best month October 2026 (2797.65 $) and the sum without it 3579.65 $ (total 6377.30 $); net without the best day 5529.84 $; перехай carried across the months: 2026-10 5, 2026-11 4, 2026-12 4.
- `edge:6` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (15.04 %); worst 3-month stretch 61.54 % of D0; best month October 2026 (3079.39 $) and the sum without it 3074.52 $ (total 6153.91 $); net without the best day 5306.45 $; перехай carried across the months: 2026-10 5, 2026-11 4, 2026-12 14.
- `edge:7` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (13.83 %); worst 3-month stretch 67.26 % of D0; best month October 2026 (3201.22 $) and the sum without it 3524.80 $ (total 6726.02 $); net without the best day 5594.51 $; перехай carried across the months: 2026-10 3, 2026-11 7, 2026-12 11.
- `edge:8` phase 500 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (13.90 %); worst 3-month stretch 59.60 % of D0; best month October 2026 (2351.98 $) and the sum without it 3607.94 $ (total 5959.91 $); net without the best day 4845.62 $; перехай carried across the months: 2026-10 4, 2026-11 8, 2026-12 5.
- `edge:9` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (7.51 %); worst 3-month stretch 54.84 % of D0; best month October 2026 (3477.06 $) and the sum without it 2007.18 $ (total 5484.24 $); net without the best day 4785.47 $; перехай carried across the months: 2026-10 4, 2026-11 10, 2026-12 7.
- `edge:10` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (7.34 %); worst 3-month stretch 57.92 % of D0; best month October 2026 (4022.22 $) and the sum without it 1769.81 $ (total 5792.03 $); net without the best day 4997.31 $; перехай carried across the months: 2026-10 4, 2026-11 10, 2026-12 13.
- `edge:11` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (11.21 %); worst 3-month stretch 51.96 % of D0; best month October 2026 (2466.48 $) and the sum without it 2729.92 $ (total 5196.40 $); net without the best day 4377.53 $; перехай carried across the months: 2026-10 13, 2026-11 4, 2026-12 10.
- `edge:12` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (11.07 %); worst 3-month stretch 50.36 % of D0; best month October 2026 (2320.37 $) and the sum without it 2715.93 $ (total 5036.30 $); net without the best day 4217.43 $; перехай carried across the months: 2026-10 13, 2026-11 4, 2026-12 10.
- `edge:13` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (10.71 %); worst 3-month stretch 76.17 % of D0; best month October 2026 (4745.08 $) and the sum without it 2871.95 $ (total 7617.04 $); net without the best day 6385.63 $; перехай carried across the months: 2026-10 5, 2026-11 10, 2026-12 17.
- `edge:14` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.62 %); worst 3-month stretch 71.51 % of D0; best month October 2026 (3447.71 $) and the sum without it 3703.12 $ (total 7150.83 $); net without the best day 6617.29 $; перехай carried across the months: 2026-10 6, 2026-11 3 (open), 2026-12 6.
- `edge:15` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.93 %); worst 3-month stretch 68.11 % of D0; best month October 2026 (3227.14 $) and the sum without it 3583.78 $ (total 6810.92 $); net without the best day 6294.56 $; перехай carried across the months: 2026-10 6, 2026-11 3 (open), 2026-12 6.
- `edge:16` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.57 %); worst 3-month stretch 67.00 % of D0; best month October 2026 (3172.81 $) and the sum without it 3527.23 $ (total 6700.05 $); net without the best day 6206.95 $; перехай carried across the months: 2026-10 6, 2026-11 4, 2026-12 3.
- `edge:30` phase 500 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (7.23 %); worst 3-month stretch 43.68 % of D0; best month October 2026 (1865.09 $) and the sum without it 2502.55 $ (total 4367.64 $); net without the best day 3529.42 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 10.
- `edge:31` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (5.50 %); worst 3-month stretch 39.11 % of D0; best month October 2026 (2554.93 $) and the sum without it 1356.32 $ (total 3911.25 $); net without the best day 3474.34 $; перехай carried across the months: 2026-10 6, 2026-11 5, 2026-12 12.
- `edge:32` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (5.97 %); worst 3-month stretch 39.70 % of D0; best month October 2026 (2551.59 $) and the sum without it 1417.98 $ (total 3969.58 $); net without the best day 3540.03 $; перехай carried across the months: 2026-10 6, 2026-11 5, 2026-12 12.
- `edge:33` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (6.77 %); worst 3-month stretch 41.23 % of D0; best month October 2026 (2569.72 $) and the sum without it 1553.04 $ (total 4122.76 $); net without the best day 3667.88 $; перехай carried across the months: 2026-10 6, 2026-11 5, 2026-12 11.
- `edge:34` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (16.34 %); worst 3-month stretch 73.19 % of D0; best month October 2026 (3568.54 $) and the sum without it 3750.44 $ (total 7318.98 $); net without the best day 6467.11 $; перехай carried across the months: 2026-10 6, 2026-11 3 (open), 2026-12 6.
- `edge:35` phase 500 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (13.92 %); worst 3-month stretch 58.06 % of D0; best month October 2026 (2446.16 $) and the sum without it 3359.84 $ (total 5806.00 $); net without the best day 4931.64 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 4.
- `edge:36` phase 500 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (11.61 %); worst 3-month stretch 57.84 % of D0; best month October 2026 (2593.30 $) and the sum without it 3190.84 $ (total 5784.14 $); net without the best day 4909.78 $; перехай carried across the months: 2026-10 6, 2026-11 5, 2026-12 10.
- `edge:37` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (12.28 %); worst 3-month stretch 63.92 % of D0; best month October 2026 (3363.37 $) and the sum without it 3028.35 $ (total 6391.73 $); net without the best day 5312.34 $; перехай carried across the months: 2026-10 3, 2026-11 7, 2026-12 11.
- `edge:38` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (6.45 %); worst 3-month stretch 52.56 % of D0; best month October 2026 (2986.37 $) and the sum without it 2269.94 $ (total 5256.31 $); net without the best day 4471.86 $; перехай carried across the months: 2026-10 4, 2026-11 14, 2026-12 6.
- `edge:39` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (7.24 %); worst 3-month stretch 45.85 % of D0; best month October 2026 (3035.21 $) and the sum without it 1549.47 $ (total 4584.68 $); net without the best day 3950.86 $; перехай carried across the months: 2026-10 4, 2026-11 11, 2026-12 6.
- `edge:40` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (7.25 %); worst 3-month stretch 46.64 % of D0; best month October 2026 (3148.36 $) and the sum without it 1516.01 $ (total 4664.36 $); net without the best day 3891.23 $; перехай carried across the months: 2026-10 4, 2026-11 14, 2026-12 12.
- `edge:41` phase 500 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (7.26 %); worst 3-month stretch 44.51 % of D0; best month October 2026 (1945.20 $) and the sum without it 2505.93 $ (total 4451.13 $); net without the best day 3612.92 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 10.
- `edge:42` phase 500 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (6.95 %); worst 3-month stretch 43.50 % of D0; best month October 2026 (1875.91 $) and the sum without it 2474.37 $ (total 4350.28 $); net without the best day 3512.07 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 10.
- `edge:43` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 2 of 3; worst month November 2026 (2.30 %); worst 3-month stretch 70.77 % of D0; best month October 2026 (5019.24 $) and the sum without it 2057.34 $ (total 7076.58 $); net without the best day 6076.73 $; перехай carried across the months: 2026-10 7, 2026-11 22, 2026-12 11.
- `edge:44` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.50 %); worst 3-month stretch 65.57 % of D0; best month October 2026 (3337.89 $) and the sum without it 3219.32 $ (total 6557.21 $); net without the best day 6076.11 $; перехай carried across the months: 2026-10 7, 2026-11 3 (open), 2026-12 6.
- `edge:45` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.66 %); worst 3-month stretch 62.71 % of D0; best month October 2026 (3168.19 $) and the sum without it 3102.61 $ (total 6270.79 $); net without the best day 5812.41 $; перехай carried across the months: 2026-10 7, 2026-11 3 (open), 2026-12 6.
- `edge:46` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (14.08 %); worst 3-month stretch 59.82 % of D0; best month October 2026 (3109.15 $) and the sum without it 2872.77 $ (total 5981.92 $); net without the best day 5550.99 $; перехай carried across the months: 2026-10 7, 2026-11 4, 2026-12 6.
- `edge:60` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (11.22 %); worst 3-month stretch 50.05 % of D0; best month October 2026 (2264.16 $) and the sum without it 2741.14 $ (total 5005.30 $); net without the best day 4186.43 $; перехай carried across the months: 2026-10 13, 2026-11 4, 2026-12 10.
- `edge:61` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (9.13 %); worst 3-month stretch 44.35 % of D0; best month October 2026 (2312.90 $) and the sum without it 2121.69 $ (total 4434.58 $); net without the best day 3988.00 $; перехай carried across the months: 2026-10 6, 2026-11 6, 2026-12 6.
- `edge:62` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (9.44 %); worst 3-month stretch 43.77 % of D0; best month October 2026 (2297.15 $) and the sum without it 2080.05 $ (total 4377.21 $); net without the best day 3947.81 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 6.
- `edge:63` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (10.96 %); worst 3-month stretch 44.56 % of D0; best month October 2026 (2235.00 $) and the sum without it 2221.19 $ (total 4456.19 $); net without the best day 4050.30 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 4.
- `edge:64` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (20.59 %); worst 3-month stretch 77.21 % of D0; best month October 2026 (3579.58 $) and the sum without it 4141.37 $ (total 7720.96 $); net without the best day 6833.84 $; перехай carried across the months: 2026-10 6, 2026-11 3 (open), 2026-12 6.
- `edge:65` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (17.69 %); worst 3-month stretch 62.68 % of D0; best month October 2026 (2705.83 $) and the sum without it 3561.78 $ (total 6267.62 $); net without the best day 5420.15 $; перехай carried across the months: 2026-10 5, 2026-11 4, 2026-12 4.
- `edge:66` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (14.76 %); worst 3-month stretch 60.44 % of D0; best month October 2026 (2987.58 $) and the sum without it 3056.65 $ (total 6044.23 $); net without the best day 5196.76 $; перехай carried across the months: 2026-10 5, 2026-11 4, 2026-12 14.
- `edge:67` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.87 %); worst 3-month stretch 69.68 % of D0; best month October 2026 (3298.56 $) and the sum without it 3669.18 $ (total 6967.74 $); net without the best day 5836.24 $; перехай carried across the months: 2026-10 3, 2026-11 7, 2026-12 11.
- `edge:68` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (8.63 %); worst 3-month stretch 60.66 % of D0; best month October 2026 (3427.37 $) and the sum without it 2638.37 $ (total 6065.75 $); net without the best day 5212.71 $; перехай carried across the months: 2026-10 4, 2026-11 13, 2026-12 6.
- `edge:69` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (5.95 %); worst 3-month stretch 55.37 % of D0; best month October 2026 (3833.86 $) and the sum without it 1703.60 $ (total 5537.45 $); net without the best day 4773.16 $; перехай carried across the months: 2026-10 4, 2026-11 7, 2026-12 13.
- `edge:70` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (8.75 %); worst 3-month stretch 58.96 % of D0; best month October 2026 (4051.83 $) and the sum without it 1843.82 $ (total 5895.65 $); net without the best day 5100.94 $; перехай carried across the months: 2026-10 4, 2026-11 10, 2026-12 12.
- `edge:71` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (11.24 %); worst 3-month stretch 51.19 % of D0; best month October 2026 (2374.67 $) and the sum without it 2743.85 $ (total 5118.52 $); net without the best day 4299.65 $; перехай carried across the months: 2026-10 13, 2026-11 4, 2026-12 10.
- `edge:72` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (11.11 %); worst 3-month stretch 49.58 % of D0; best month October 2026 (2228.56 $) and the sum without it 2729.86 $ (total 4958.41 $); net without the best day 4139.54 $; перехай carried across the months: 2026-10 13, 2026-11 4, 2026-12 10.
- `edge:73` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (10.87 %); worst 3-month stretch 74.63 % of D0; best month October 2026 (4584.85 $) and the sum without it 2877.68 $ (total 7462.53 $); net without the best day 6231.12 $; перехай carried across the months: 2026-10 5, 2026-11 10, 2026-12 17.
- `edge:74` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (14.74 %); worst 3-month stretch 70.71 % of D0; best month October 2026 (3382.89 $) and the sum without it 3688.07 $ (total 7070.96 $); net without the best day 6537.42 $; перехай carried across the months: 2026-10 6, 2026-11 3 (open), 2026-12 6.
- `edge:75` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.05 %); worst 3-month stretch 67.41 % of D0; best month October 2026 (3162.27 $) and the sum without it 3578.95 $ (total 6741.22 $); net without the best day 6224.87 $; перехай carried across the months: 2026-10 7, 2026-11 3 (open), 2026-12 6.
- `edge:76` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (16.67 %); worst 3-month stretch 66.21 % of D0; best month October 2026 (3107.94 $) and the sum without it 3513.11 $ (total 6621.05 $); net without the best day 6127.96 $; перехай carried across the months: 2026-10 7, 2026-11 4, 2026-12 3.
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

Trial count of the registration: 67941 (stage 1 16 384 + 1b 492 + 2 46 875 + stage 3 4 190, SPEC § 2). Realised in `cells.tsv`: 44849 cells of the tune stages (s1, s1b, s2, ring, controls, edge), 0 of stage 3; distinct fill sets (hash of the `fp_in` series) among the tune cells: 41445; distinct `canon` strings (the same trial counted once): 44837. Label: «best of ≤ 3 carried, selected from 44849 tune cells (distinct fill sets: 41445)».
