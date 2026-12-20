# TK-1125 retune report — reducer output

**carried centre `s2:3916` (R2): S = 7.28 % of D0 per 30 days (worst tune block November 2026, phase band 7.72 … 11.18); the same-base live control: S = 3.15. Tune score of ONE cell chosen among 44838 — a direction, not a result.**

Inputs: cells `ctrl/cells.tsv, s1/cells.tsv, s1b/cells.tsv, s2/cells.tsv, s2r3/cells.tsv, ring/cells.tsv, /data/tk1125/retune-i/edge/cells.tsv` (44838 cells), book `ctrl/book.tsv, s1/book.tsv, s1b/book.tsv, s2/book.tsv, s2r3/book.tsv, ring/book.tsv, /data/tk1125/retune-i/edge/book.tsv` (439752 rows, 0 outside the spans), D0 = 10000 $ (no leverage), tune 2026-10-01..2026-12-18 (October 2026 / November 2026 / December 1–18 2026), check none yet; exposure guards (h), net $ per 1 000 $ of mean open notional pooled over the tune blocks: R3 guard 197350 = 0.9 × the median 219277 of the live control `ctrl:0`'s 4 parts (0 181110 / 250 218431 / 500 279176 / 750 220124); R2 guard 189319 = 0.9 × the median 210354 of the live control `ctrl:1`'s 4 parts (0 185411 / 250 234465 / 500 231184 / 750 189524).

**Note: 6 profile cell(s) (`prof:<centre>`) have no resolvable varied axis (the centre is not a cell of the same file, or the cell differs from it on ≠ 1 axes): left out of § 5**

**Note: READING NOT REGISTERED: bar (b) is 0 positions per 30 days (registered 100; 0 = never rejects); label only, `pos30_min` / `pos30_med` of `cells-scored.tsv` hold the number per cell**

## 1. Funnel (§ 6.1 admission, per cell; (a) – (e) in every phase of the cell, (h) on the median over its phases, (p) every part the book header lists is there)

| stage | cells | with book rows | admitted | fail (a) month ≥ 0 | fail (b) positions | fail (c) no top-3 coins | fail (d) end of tape | fail (e) peak ≤ D0 | fail (h) exposure | fail (p) a phase of the header missing | conditions n/a (cell × condition) | marked windows not joined (f) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| ctrl | 3 | 3 | 3 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| edge | 40 | 40 | 0 | 9 | 0 | 0 | 40 | 1 | 40 | 0 | 0 | 0 |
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

Refusal counters: not in this book (schema < 3, or it lacks some of the `d_*` columns this reducer reads: a book of the first 26-column counter set).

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

Refusal counters: not in this book (schema < 3, or it lacks some of the `d_*` columns this reducer reads: a book of the first 26-column counter set).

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

Refusal counters: not in this book (schema < 3, or it lacks some of the `d_*` columns this reducer reads: a book of the first 26-column counter set).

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

Refusal counters: not in this book (schema < 3, or it lacks some of the `d_*` columns this reducer reads: a book of the first 26-column counter set).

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

Refusal counters: not in this book (schema < 3, or it lacks some of the `d_*` columns this reducer reads: a book of the first 26-column counter set).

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

Refusal counters: not in this book (schema < 3, or it lacks some of the `d_*` columns this reducer reads: a book of the first 26-column counter set).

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

Refusal counters: not in this book (schema < 3, or it lacks some of the `d_*` columns this reducer reads: a book of the first 26-column counter set).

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

Refusal counters: not in this book (schema < 3, or it lacks some of the `d_*` columns this reducer reads: a book of the first 26-column counter set).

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

Refusal counters: not in this book (schema < 3, or it lacks some of the `d_*` columns this reducer reads: a book of the first 26-column counter set).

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

Refusal counters: not in this book (schema < 3, or it lacks some of the `d_*` columns this reducer reads: a book of the first 26-column counter set).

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

Refusal counters: not in this book (schema < 3, or it lacks some of the `d_*` columns this reducer reads: a book of the first 26-column counter set).

Phase band, month % of D0 (min / median / max over the phases): October 2026 18.53 / 22.93 / 26.92; November 2026 2.72 / 6.56 / 9.34; December 1–18 2026 8.90 / 14.60 / 16.05; 

### `edge:0` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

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

Refusal counters, phase `750` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 4 (0.3 %) | 1 (0.1 %) | 8 (0.8 %) | 13 (0.3 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212956 | 11209680 | 6735488 | 28158124 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10052149 (98.4 %) | 11041266 (98.5 %) | 6649696 (98.7 %) | 27743111 (98.5 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 16981 (10.6 %) | 17058 (10.1 %) | 9953 (11.6 %) | 43992 (10.6 %) |
| · left armed — of all selector seconds | 143826 (1.4 %) | 151356 (1.4 %) | 75839 (1.1 %) | 371021 (1.3 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7507122 (73.5 %) | 8229856 (73.4 %) | 4857885 (72.1 %) | 20594863 (73.1 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7358913 (98.0 %) | 8075950 (98.1 %) | 4779602 (98.4 %) | 20214465 (98.2 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 16020 (10.8 %) | 16227 (10.5 %) | 9483 (12.1 %) | 41730 (11.0 %) |
| · left armed — of selector seconds that hold a print | 132189 (1.8 %) | 137679 (1.7 %) | 68800 (1.4 %) | 338668 (1.6 %) |
| rung-seconds with a print (the lines below) | 2604041 | 2721822 | 1363273 | 6689136 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 933560 (35.9 %) | 1073202 (39.4 %) | 486258 (35.7 %) | 2493020 (37.3 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 14 (0.0 %) | 33 (0.0 %) | 36 (0.0 %) | 83 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1669707 (64.1 %) | 1647969 (60.5 %) | 876580 (64.3 %) | 4194256 (62.7 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 5 (0.0 %) | 4 (0.0 %) | 2 (0.0 %) | 11 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 755 (0.0 %) | 614 (0.0 %) | 397 (0.0 %) | 1766 (0.0 %) |
| fill attempts | 755 | 614 | 397 | 1766 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 3 (0.8 %) | 3 (0.2 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 755 (100.0 %) | 614 (100.0 %) | 394 (99.2 %) | 1763 (99.8 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 51 (6.8 %) | 44 (7.2 %) | 34 (8.6 %) | 129 (7.3 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 36.44 / 40.82 / 48.60; November 2026 29.19 / 30.97 / 33.10; December 1–18 2026 22.69 / 23.43 / 33.12; 

### `edge:1` — cell of stage edge (, base r2:45:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=952.3809523809523;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = -4.51 · v2 mean score 21.69 · lowest block November 2026 (per-block m %/30 d: October 2026 46.88, November 2026 6.69, December 1–18 2026 25.61) · phases 4 · net per 1 000 $ mean open 29366 (guard 189319) · coins traded 85 · netted 6.6 % of fills · admission a/b/c/d/e/h/p = FAIL/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4500 | 47.84% | 46.30% | 4784.26 | 1137.51 | 11.38% | 74.1 | 11.55 | 5 | 371 | 46 | ×8 (QUSDT) | 8 |
| November 2026 | 30 | 10000 | 5000 | 8.75% | 8.75% | 874.85 | 1920.03 | 19.20% | 67.8 | 1.65 | 4 | 332 | 39 | ×8 (AKEUSDT) | 27 |
| December 1–18 2026 | 18 | 10000 | 5000 | 6.51% | 10.85% | 651.10 | 1083.34 | 10.83% | 67.0 | 2.70 | 5 | 203 | 41 | ×10 (POWERUSDT) | 12 (open at the end) |
| all tune days | 79 | 10000 | 5000 | 63.10% | 23.96% | 6310.20 | 1920.03 | 19.20% | 70.2 | 5.23 | 5 | 906 | 85 | ×10 (POWERUSDT) | 27 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 449.31 | -871.21 | 275, 10936.73 | 96, -6152.47 | 39.77 | -64.09 | 0.62 | 3559.10 (35.59%) | 1805.65 (18.06%) | AINUSDT |
| November 2026 | 288.61 | -927.71 | 225, 7991.47 | 107, -7116.62 | 35.52 | -66.51 | 0.53 | 446.37 (4.46%) | -237.17 (-2.37%) | PORTALUSDT |
| December 1–18 2026 | 249.71 | -544.35 | 136, 4770.92 | 67, -4119.82 | 35.08 | -61.49 | 0.57 | 72.25 (0.72%) | -386.14 (-3.86%) | POWERUSDT |
| all tune days | 449.31 | -927.71 | 636, 23699.11 | 270, -17388.91 | 37.26 | -64.40 | 0.58 | 4847.04 (48.47%) | 3069.50 (30.69%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 795 | 24.53 | 86.55 | 8.05 | 1.33 | none | 0.00 | 0.45 | 0.30 | 40.0 | 20445 | 234.0 | 120.36 | 7 |
| November 2026 | 687 | 26.78 | 536.57 | 4.66 | 111.15 | none | 0.00 | 0.50 | 0.25 | 40.0 | 3884 | 225.3 | 25.47 | 14 |
| December 1–18 2026 | 428 | 24.53 | 514.91 | 5.61 | 21.05 | none | 0.00 | 0.50 | 0.20 | 50.0 | 2798 | 232.7 | 30.43 | 4 (open) |
| all tune days | 1910 | 25.34 | 193.14 | 6.28 | 14.24 | none | 0.00 | 0.50 | 0.30 | 50.0 | 27389 | 230.4 | 66.08 | 14 |

Refusal counters, phase `0` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 3 (0.2 %) | 0 (0.0 %) | 3 (0.3 %) | 6 (0.1 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 8 (0.5 %) | 2 (0.1 %) | 11 (1.1 %) | 21 (0.5 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10214358 | 11211216 | 6736404 | 28161978 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10068857 (98.6 %) | 11059958 (98.7 %) | 6658232 (98.8 %) | 27787047 (98.7 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 15041 (10.3 %) | 14991 (9.9 %) | 8922 (11.4 %) | 38954 (10.4 %) |
| · left armed — of all selector seconds | 130460 (1.3 %) | 136267 (1.2 %) | 69250 (1.0 %) | 335977 (1.2 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7501919 (73.4 %) | 8228016 (73.4 %) | 4853113 (72.0 %) | 20583048 (73.1 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7367605 (98.2 %) | 8089571 (98.3 %) | 4781748 (98.5 %) | 20238924 (98.3 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 14198 (10.6 %) | 14233 (10.3 %) | 8489 (11.9 %) | 36920 (10.7 %) |
| · left armed — of selector seconds that hold a print | 120116 (1.6 %) | 124212 (1.5 %) | 62876 (1.3 %) | 307204 (1.5 %) |
| rung-seconds with a print (the lines below) | 2349111 | 2438087 | 1237952 | 6025150 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 974043 (41.5 %) | 1089644 (44.7 %) | 507690 (41.0 %) | 2571377 (42.7 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 31 (0.0 %) | 35 (0.0 %) | 33 (0.0 %) | 99 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1374238 (58.5 %) | 1347719 (55.3 %) | 729786 (59.0 %) | 3451743 (57.3 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 2 (0.0 %) | 7 (0.0 %) | 6 (0.0 %) | 15 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 797 (0.0 %) | 682 (0.0 %) | 437 (0.0 %) | 1916 (0.0 %) |
| fill attempts | 797 | 682 | 437 | 1916 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 4 (0.9 %) | 4 (0.2 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 797 (100.0 %) | 682 (100.0 %) | 433 (99.1 %) | 1912 (99.8 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 346 (43.4 %) | 294 (43.1 %) | 172 (39.7 %) | 812 (42.5 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 41.52 / 48.45 / 49.24; November 2026 -8.20 / 6.69 / 14.19; December 1–18 2026 6.51 / 15.37 / 25.99; 

### `edge:2` — cell of stage edge (, base r2:45:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=952.3809523809523;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = -0.87 · v2 mean score 22.99 · lowest block November 2026 (per-block m %/30 d: October 2026 46.49, November 2026 7.41, December 1–18 2026 29.56) · phases 4 · net per 1 000 $ mean open 30127 (guard 189319) · coins traded 84 · netted 8.4 % of fills · admission a/b/c/d/e/h/p = FAIL/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4500 | 52.75% | 51.05% | 5275.15 | 1265.00 | 12.65% | 73.4 | 10.87 | 6 | 391 | 48 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 6000 | -4.27% | -4.27% | -427.42 | 2594.10 | 25.94% | 67.1 | -0.85 | 4 | 343 | 40 | ×8 (AKEUSDT) | 29 (open at the end) |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.02% | 28.36% | 1701.79 | 821.54 | 8.22% | 68.3 | 5.69 | 6 | 230 | 40 | ×7 (PORTALUSDT) | 12 |
| all tune days | 79 | 10000 | 6000 | 65.50% | 24.87% | 6549.53 | 2594.10 | 25.94% | 69.9 | 4.98 | 6 | 964 | 86 | ×8 (QUSDT) | 46 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 481.78 | -956.13 | 287, 11234.93 | 104, -5959.78 | 39.15 | -57.31 | 0.68 | 4054.59 (40.55%) | 2460.62 (24.61%) | AINUSDT |
| November 2026 | 331.76 | -855.53 | 230, 8672.22 | 113, -9099.64 | 37.71 | -80.53 | 0.47 | -838.19 (-8.38%) | -1366.47 (-13.66%) | AKEUSDT |
| December 1–18 2026 | 361.00 | -516.01 | 157, 6197.66 | 73, -4495.87 | 39.48 | -61.59 | 0.64 | 671.63 (6.72%) | -395.81 (-3.96%) | POWERUSDT |
| all tune days | 481.78 | -956.13 | 674, 26104.81 | 290, -19555.28 | 38.73 | -67.43 | 0.57 | 5147.57 (51.48%) | 3129.51 (31.30%) | AGTUSDT |

months ≥ 3 % of deposit: 2 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 853 | 24.97 | 74.82 | 12.90 | 10.55 | none | 0.00 | 0.45 | 0.30 | 40.0 | 21167 | 249.2 | 123.68 | 6 |
| November 2026 | 722 | 29.92 | 1498.76 | 4.43 | 314.93 | none | 0.00 | 0.60 | 0.30 | 40.0 | -1788 | 239.0 | -11.84 | 16 (open) |
| December 1–18 2026 | 460 | 24.57 | 192.45 | 6.52 | 37.95 | none | 0.00 | 0.50 | 0.30 | 35.0 | 6743 | 252.4 | 73.99 | 5 |
| all tune days | 2035 | 26.63 | 208.08 | 8.45 | 2.20 | none | 0.00 | 0.60 | 0.30 | 40.0 | 26618 | 246.1 | 64.37 | 33 |

Refusal counters, phase `750` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 4 (0.3 %) | 1 (0.1 %) | 8 (0.8 %) | 13 (0.3 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212956 | 11209680 | 6735488 | 28158124 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10052149 (98.4 %) | 11041266 (98.5 %) | 6649696 (98.7 %) | 27743111 (98.5 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 16981 (10.6 %) | 17058 (10.1 %) | 9953 (11.6 %) | 43992 (10.6 %) |
| · left armed — of all selector seconds | 143826 (1.4 %) | 151356 (1.4 %) | 75839 (1.1 %) | 371021 (1.3 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7507122 (73.5 %) | 8229856 (73.4 %) | 4857885 (72.1 %) | 20594863 (73.1 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7358913 (98.0 %) | 8075950 (98.1 %) | 4779602 (98.4 %) | 20214465 (98.2 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 16020 (10.8 %) | 16227 (10.5 %) | 9483 (12.1 %) | 41730 (11.0 %) |
| · left armed — of selector seconds that hold a print | 132189 (1.8 %) | 137679 (1.7 %) | 68800 (1.4 %) | 338668 (1.6 %) |
| rung-seconds with a print (the lines below) | 2577076 | 2699028 | 1348815 | 6624919 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 1074834 (41.7 %) | 1221531 (45.3 %) | 558528 (41.4 %) | 2854893 (43.1 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 21 (0.0 %) | 45 (0.0 %) | 37 (0.0 %) | 103 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1501362 (58.3 %) | 1476729 (54.7 %) | 789777 (58.6 %) | 3767868 (56.9 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 6 (0.0 %) | 4 (0.0 %) | 6 (0.0 %) | 16 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 853 (0.0 %) | 719 (0.0 %) | 467 (0.0 %) | 2039 (0.0 %) |
| fill attempts | 853 | 719 | 467 | 2039 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 4 (0.9 %) | 4 (0.2 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 853 (100.0 %) | 719 (100.0 %) | 463 (99.1 %) | 2035 (99.8 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 403 (47.2 %) | 343 (47.7 %) | 208 (44.9 %) | 954 (46.9 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 47.17 / 48.04 / 52.75; November 2026 -4.27 / 7.41 / 12.29; December 1–18 2026 8.82 / 17.73 / 25.51; 

### `edge:3` — cell of stage edge (, base r2:45:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=952.3809523809523;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = -4.02 · v2 mean score 24.64 · lowest block November 2026 (per-block m %/30 d: October 2026 50.04, November 2026 2.22, December 1–18 2026 26.15) · phases 4 · net per 1 000 $ mean open 30237 (guard 189319) · coins traded 84 · netted 9.7 % of fills · admission a/b/c/d/e/h/p = FAIL/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4500 | 62.13% | 60.13% | 6213.34 | 1058.84 | 10.59% | 72.9 | 13.06 | 6 | 406 | 48 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 6000 | -1.11% | -1.11% | -110.51 | 2310.46 | 23.10% | 65.8 | -0.22 | 6 | 351 | 41 | ×8 (AKEUSDT) | 29 (open at the end) |
| December 1–18 2026 | 18 | 10000 | 5000 | 12.71% | 21.18% | 1270.61 | 1154.29 | 11.54% | 69.4 | 4.27 | 9 | 235 | 40 | ×7 (PORTALUSDT) | 13 |
| all tune days | 79 | 10000 | 6000 | 73.73% | 28.00% | 7373.44 | 2310.46 | 23.10% | 69.6 | 5.64 | 9 | 992 | 87 | ×8 (QUSDT) | 46 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 492.09 | -805.79 | 296, 11551.01 | 110, -5337.68 | 39.02 | -48.52 | 0.80 | 5035.47 (50.35%) | 3307.98 (33.08%) | AINUSDT |
| November 2026 | 331.28 | -855.53 | 231, 8562.12 | 120, -8672.63 | 37.07 | -72.27 | 0.51 | -832.87 (-8.33%) | -1242.35 (-12.42%) | AKEUSDT |
| December 1–18 2026 | 377.87 | -624.03 | 163, 6088.38 | 72, -4817.77 | 37.35 | -66.91 | 0.56 | 290.03 (2.90%) | -877.15 (-8.77%) | POWERUSDT |
| all tune days | 492.09 | -855.53 | 690, 26201.52 | 302, -18828.07 | 37.97 | -62.34 | 0.61 | 6105.49 (61.05%) | 4142.99 (41.43%) | AGTUSDT |

months ≥ 3 % of deposit: 2 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 879 | 24.12 | 43.85 | 14.11 | 4.72 | none | 0.00 | 0.45 | 0.25 | 40.0 | 25246 | 246.1 | 141.37 | 4 |
| November 2026 | 724 | 29.28 | 5311.18 | 5.52 | 1258.40 | none | 0.00 | 0.60 | 0.25 | 40.0 | -483 | 228.9 | -3.05 | 16 (open) |
| December 1–18 2026 | 464 | 25.22 | 279.42 | 8.62 | 60.32 | none | 0.00 | 0.50 | 0.30 | 35.0 | 4992 | 254.5 | 54.77 | 6 |
| all tune days | 2067 | 26.17 | 164.70 | 9.87 | 4.49 | none | 0.00 | 0.60 | 0.30 | 40.0 | 30531 | 241.5 | 71.34 | 33 |

Refusal counters, phase `750` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 4 (0.3 %) | 1 (0.1 %) | 7 (0.7 %) | 12 (0.3 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212956 | 11209680 | 6735488 | 28158124 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10043016 (98.3 %) | 11031700 (98.4 %) | 6645155 (98.7 %) | 27719871 (98.4 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 18238 (10.7 %) | 18299 (10.3 %) | 10623 (11.8 %) | 47160 (10.8 %) |
| · left armed — of all selector seconds | 151702 (1.5 %) | 159681 (1.4 %) | 79710 (1.2 %) | 391093 (1.4 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7507122 (73.5 %) | 8229856 (73.4 %) | 4857885 (72.1 %) | 20594863 (73.1 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7350480 (97.9 %) | 8067203 (98.0 %) | 4775479 (98.3 %) | 20193162 (98.0 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 17202 (11.0 %) | 17394 (10.7 %) | 10111 (12.3 %) | 44707 (11.1 %) |
| · left armed — of selector seconds that hold a print | 139440 (1.9 %) | 145259 (1.8 %) | 72295 (1.5 %) | 356994 (1.7 %) |
| rung-seconds with a print (the lines below) | 2716006 | 2847712 | 1417271 | 6980989 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 1130783 (41.6 %) | 1289014 (45.3 %) | 586899 (41.4 %) | 3006696 (43.1 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 20 (0.0 %) | 43 (0.0 %) | 34 (0.0 %) | 97 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1584317 (58.3 %) | 1557926 (54.7 %) | 829856 (58.6 %) | 3972099 (56.9 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 7 (0.0 %) | 8 (0.0 %) | 10 (0.0 %) | 25 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 879 (0.0 %) | 721 (0.0 %) | 472 (0.0 %) | 2072 (0.0 %) |
| fill attempts | 879 | 721 | 472 | 2072 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 5 (1.1 %) | 5 (0.2 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 879 (100.0 %) | 721 (100.0 %) | 467 (98.9 %) | 2067 (99.8 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 431 (49.0 %) | 355 (49.2 %) | 220 (47.1 %) | 1006 (48.7 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 48.37 / 51.70 / 62.13; November 2026 -1.11 / 2.22 / 11.37; December 1–18 2026 11.79 / 15.69 / 19.66; 

### `edge:4` — cell of stage edge (, base r2:45:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=476.19047619047615;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = -1.36 · v2 mean score 33.47 · lowest block November 2026 (per-block m %/30 d: October 2026 60.83, November 2026 16.93, December 1–18 2026 45.10) · phases 4 · net per 1 000 $ mean open 70580 (guard 189319) · coins traded 85 · netted 4.4 % of fills · admission a/b/c/d/e/h/p = FAIL/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4500 | 69.57% | 67.32% | 6956.55 | 526.66 | 5.27% | 78.9 | 20.77 | 5 | 389 | 46 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4000 | 18.35% | 18.35% | 1834.79 | 1660.53 | 16.61% | 72.7 | 4.07 | 5 | 344 | 39 | ×8 (AKEUSDT) | 17 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.21% | 25.34% | 1520.61 | 1130.17 | 11.30% | 70.1 | 5.44 | 5 | 204 | 42 | ×10 (POWERUSDT) | 11 |
| all tune days | 79 | 10000 | 5000 | 103.12% | 39.16% | 10311.95 | 1660.53 | 16.61% | 74.7 | 9.29 | 5 | 937 | 85 | ×10 (POWERUSDT) | 17 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 251.90 | -444.31 | 307, 11088.69 | 82, -4132.14 | 36.12 | -50.39 | 0.72 | 5176.85 (51.77%) | 2672.67 (26.73%) | AGTUSDT |
| November 2026 | 283.16 | -859.36 | 250, 7909.47 | 94, -6074.68 | 31.64 | -64.62 | 0.49 | 1113.95 (11.14%) | 474.08 (4.74%) | PORTALUSDT |
| December 1–18 2026 | 345.45 | -544.35 | 143, 5027.61 | 61, -3507.00 | 35.16 | -57.49 | 0.61 | 989.64 (9.90%) | 234.69 (2.35%) | POWERUSDT |
| all tune days | 345.45 | -859.36 | 700, 24025.77 | 237, -13713.82 | 34.32 | -57.86 | 0.59 | 8406.73 (84.07%) | 5642.87 (56.43%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 815 | 8.47 | 24.02 | 4.91 | 6.01 | none | 0.00 | 0.45 | 0.20 | 40.0 | 49824 | 139.6 | 170.71 | 2 |
| November 2026 | 703 | 14.08 | 107.60 | 3.13 | 39.18 | none | 0.00 | 0.40 | 0.20 | 40.0 | 11594 | 158.3 | 52.20 | 14 |
| December 1–18 2026 | 424 | 10.61 | 135.03 | 4.72 | 5.82 | none | 0.00 | 0.50 | 0.20 | 50.0 | 10790 | 140.9 | 71.73 | 5 |
| all tune days | 1942 | 10.97 | 55.27 | 4.22 | 2.06 | none | 0.00 | 0.50 | 0.20 | 50.0 | 70151 | 147.0 | 106.20 | 14 |

Refusal counters, phase `0` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 3 (0.2 %) | 0 (0.0 %) | 3 (0.3 %) | 6 (0.1 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 8 (0.5 %) | 2 (0.1 %) | 11 (1.1 %) | 21 (0.5 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10214358 | 11211216 | 6736404 | 28161978 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10068857 (98.6 %) | 11059958 (98.7 %) | 6658232 (98.8 %) | 27787047 (98.7 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 15041 (10.3 %) | 14991 (9.9 %) | 8922 (11.4 %) | 38954 (10.4 %) |
| · left armed — of all selector seconds | 130460 (1.3 %) | 136267 (1.2 %) | 69250 (1.0 %) | 335977 (1.2 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7501919 (73.4 %) | 8228016 (73.4 %) | 4853113 (72.0 %) | 20583048 (73.1 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7367605 (98.2 %) | 8089571 (98.3 %) | 4781748 (98.5 %) | 20238924 (98.3 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 14198 (10.6 %) | 14233 (10.3 %) | 8489 (11.9 %) | 36920 (10.7 %) |
| · left armed — of selector seconds that hold a print | 120116 (1.6 %) | 124212 (1.5 %) | 62876 (1.3 %) | 307204 (1.5 %) |
| rung-seconds with a print (the lines below) | 2359043 | 2443618 | 1241542 | 6044203 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 978883 (41.5 %) | 1092243 (44.7 %) | 509594 (41.0 %) | 2580720 (42.7 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 33 (0.0 %) | 35 (0.0 %) | 33 (0.0 %) | 101 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1379302 (58.5 %) | 1350630 (55.3 %) | 731483 (58.9 %) | 3461415 (57.3 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 8 (0.0 %) | 7 (0.0 %) | 4 (0.0 %) | 19 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 817 (0.0 %) | 703 (0.0 %) | 428 (0.0 %) | 1948 (0.0 %) |
| fill attempts | 817 | 703 | 428 | 1948 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 4 (0.9 %) | 4 (0.2 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 817 (100.0 %) | 703 (100.0 %) | 424 (99.1 %) | 1944 (99.8 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 141 (17.3 %) | 162 (23.0 %) | 76 (17.9 %) | 379 (19.5 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 59.10 / 62.86 / 69.57; November 2026 -7.15 / 16.93 / 29.43; December 1–18 2026 15.21 / 27.06 / 32.05; 

### `edge:5` — cell of stage edge (, base r2:45:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=476.19047619047615;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 1.24 · v2 mean score 32.23 · lowest block November 2026 (per-block m %/30 d: October 2026 45.14, November 2026 16.10, December 1–18 2026 46.62) · phases 4 · net per 1 000 $ mean open 54682 (guard 189319) · coins traded 84 · netted 6.3 % of fills · admission a/b/c/d/e/h/p = FAIL/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4500 | 63.06% | 61.03% | 6306.47 | 1493.11 | 14.93% | 77.6 | 12.07 | 3 | 411 | 48 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 5000 | -2.01% | -2.01% | -201.26 | 2365.24 | 23.65% | 69.1 | -0.46 | 4 | 340 | 40 | ×8 (AKEUSDT) | 29 (open at the end) |
| December 1–18 2026 | 18 | 10000 | 5000 | 27.02% | 45.03% | 2701.78 | 516.01 | 5.16% | 73.7 | 12.71 | 5 | 228 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 88.07% | 33.44% | 8807.00 | 2365.24 | 23.65% | 73.7 | 7.15 | 5 | 979 | 86 | ×8 (QUSDT) | 32 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 300.22 | -956.13 | 319, 11382.85 | 92, -5076.38 | 35.68 | -55.18 | 0.65 | 4940.24 (49.40%) | 2560.97 (25.61%) | QUSDT |
| November 2026 | 352.45 | -855.53 | 235, 8461.48 | 105, -8662.74 | 36.01 | -82.50 | 0.44 | -549.17 (-5.49%) | -1068.92 (-10.69%) | THEUSDT |
| December 1–18 2026 | 273.92 | -516.01 | 168, 6048.73 | 60, -3346.94 | 36.00 | -55.78 | 0.65 | 1771.31 (17.71%) | 1038.34 (10.38%) | POWERUSDT |
| all tune days | 352.45 | -956.13 | 722, 25893.06 | 257, -17086.06 | 35.86 | -66.48 | 0.54 | 7260.44 (72.60%) | 4890.68 (48.91%) | AGTUSDT |

months ≥ 3 % of deposit: 2 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 887 | 10.15 | 40.86 | 9.47 | 6.51 | none | 0.00 | 0.45 | 0.25 | 40.0 | 37916 | 166.3 | 142.20 | 4 |
| November 2026 | 723 | 17.43 | 2083.64 | 4.43 | 699.34 | none | 0.00 | 0.50 | 0.20 | 40.0 | -1145 | 175.7 | -5.57 | 16 (open) |
| December 1–18 2026 | 461 | 9.54 | 63.59 | 3.47 | 1.23 | none | 0.00 | 0.50 | 0.20 | 35.0 | 16934 | 159.5 | 117.21 | 1 |
| all tune days | 2071 | 12.55 | 96.38 | 6.37 | 10.94 | none | 0.00 | 0.50 | 0.25 | 40.0 | 52316 | 168.3 | 85.05 | 19 |

Refusal counters, phase `750` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 4 (0.3 %) | 1 (0.1 %) | 8 (0.8 %) | 13 (0.3 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212956 | 11209680 | 6735488 | 28158124 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10052149 (98.4 %) | 11041266 (98.5 %) | 6649696 (98.7 %) | 27743111 (98.5 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 16981 (10.6 %) | 17058 (10.1 %) | 9953 (11.6 %) | 43992 (10.6 %) |
| · left armed — of all selector seconds | 143826 (1.4 %) | 151356 (1.4 %) | 75839 (1.1 %) | 371021 (1.3 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7507122 (73.5 %) | 8229856 (73.4 %) | 4857885 (72.1 %) | 20594863 (73.1 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7358913 (98.0 %) | 8075950 (98.1 %) | 4779602 (98.4 %) | 20214465 (98.2 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 16020 (10.8 %) | 16227 (10.5 %) | 9483 (12.1 %) | 41730 (11.0 %) |
| · left armed — of selector seconds that hold a print | 132189 (1.8 %) | 137679 (1.7 %) | 68800 (1.4 %) | 338668 (1.6 %) |
| rung-seconds with a print (the lines below) | 2586488 | 2704705 | 1356609 | 6647802 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 1079172 (41.7 %) | 1224137 (45.3 %) | 561197 (41.4 %) | 2864506 (43.1 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 22 (0.0 %) | 45 (0.0 %) | 37 (0.0 %) | 104 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1506398 (58.2 %) | 1479794 (54.7 %) | 794906 (58.6 %) | 3781098 (56.9 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 9 (0.0 %) | 6 (0.0 %) | 4 (0.0 %) | 19 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 887 (0.0 %) | 723 (0.0 %) | 465 (0.0 %) | 2075 (0.0 %) |
| fill attempts | 887 | 723 | 465 | 2075 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 4 (0.9 %) | 4 (0.2 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 887 (100.0 %) | 723 (100.0 %) | 461 (99.1 %) | 2071 (99.8 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 198 (22.3 %) | 207 (28.6 %) | 92 (20.0 %) | 497 (24.0 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 43.25 / 46.64 / 63.06; November 2026 -2.01 / 16.10 / 27.71; December 1–18 2026 17.05 / 27.97 / 34.31; 

### `edge:6` — cell of stage edge (, base r2:45:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=476.19047619047615;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 2.92 · v2 mean score 33.23 · lowest block November 2026 (per-block m %/30 d: October 2026 50.26, November 2026 13.57, December 1–18 2026 43.05) · phases 4 · net per 1 000 $ mean open 55379 (guard 189319) · coins traded 84 · netted 7.8 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4500 | 68.74% | 66.52% | 6874.02 | 1209.12 | 12.09% | 76.2 | 14.41 | 4 | 425 | 48 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 5000 | 4.98% | 4.98% | 498.06 | 1649.91 | 16.50% | 68.1 | 1.18 | 4 | 339 | 41 | ×8 (AKEUSDT) | 27 |
| December 1–18 2026 | 18 | 10000 | 5000 | 22.46% | 37.44% | 2246.10 | 743.26 | 7.43% | 74.0 | 9.59 | 5 | 231 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 96.18% | 36.52% | 9618.18 | 1649.91 | 16.50% | 73.0 | 8.13 | 5 | 995 | 87 | ×8 (QUSDT) | 27 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 318.15 | -805.79 | 324, 11348.00 | 101, -4473.98 | 35.02 | -44.30 | 0.79 | 5475.44 (54.75%) | 3231.87 (32.32%) | QUSDT |
| November 2026 | 368.88 | -855.53 | 231, 8493.26 | 108, -7995.20 | 36.77 | -74.03 | 0.50 | -50.98 (-0.51%) | -655.22 (-6.55%) | AKEUSDT |
| December 1–18 2026 | 272.81 | -624.03 | 171, 6123.35 | 60, -3877.25 | 35.81 | -64.62 | 0.55 | 1299.71 (13.00%) | 611.51 (6.12%) | POWERUSDT |
| all tune days | 368.88 | -855.53 | 726, 25964.61 | 269, -16346.43 | 35.76 | -60.77 | 0.59 | 8145.31 (81.45%) | 5747.79 (57.48%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 897 | 11.04 | 27.57 | 10.70 | 1.38 | none | 0.00 | 0.45 | 0.25 | 40.0 | 40573 | 169.4 | 153.27 | 3 |
| November 2026 | 720 | 18.33 | 811.65 | 5.56 | 291.53 | none | 0.00 | 0.50 | 0.20 | 40.0 | 2870 | 173.6 | 13.83 | 14 |
| December 1–18 2026 | 461 | 10.41 | 99.36 | 5.64 | 5.23 | none | 0.00 | 0.50 | 0.25 | 35.0 | 13223 | 169.9 | 97.44 | 3 |
| all tune days | 2078 | 13.43 | 84.94 | 7.80 | 12.89 | none | 0.00 | 0.50 | 0.25 | 40.0 | 56216 | 171.1 | 92.57 | 14 |

Refusal counters, phase `750` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 4 (0.3 %) | 1 (0.1 %) | 7 (0.7 %) | 12 (0.3 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212956 | 11209680 | 6735488 | 28158124 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10043016 (98.3 %) | 11031700 (98.4 %) | 6645155 (98.7 %) | 27719871 (98.4 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 18238 (10.7 %) | 18299 (10.3 %) | 10623 (11.8 %) | 47160 (10.8 %) |
| · left armed — of all selector seconds | 151702 (1.5 %) | 159681 (1.4 %) | 79710 (1.2 %) | 391093 (1.4 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7507122 (73.5 %) | 8229856 (73.4 %) | 4857885 (72.1 %) | 20594863 (73.1 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7350480 (97.9 %) | 8067203 (98.0 %) | 4775479 (98.3 %) | 20193162 (98.0 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 17202 (11.0 %) | 17394 (10.7 %) | 10111 (12.3 %) | 44707 (11.1 %) |
| · left armed — of selector seconds that hold a print | 139440 (1.9 %) | 145259 (1.8 %) | 72295 (1.5 %) | 356994 (1.7 %) |
| rung-seconds with a print (the lines below) | 2724900 | 2853793 | 1425147 | 7003840 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 1134996 (41.7 %) | 1291673 (45.3 %) | 589640 (41.4 %) | 3016309 (43.1 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 21 (0.0 %) | 43 (0.0 %) | 34 (0.0 %) | 98 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1588979 (58.3 %) | 1561351 (54.7 %) | 835001 (58.6 %) | 3985331 (56.9 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 7 (0.0 %) | 6 (0.0 %) | 6 (0.0 %) | 19 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 897 (0.0 %) | 720 (0.0 %) | 466 (0.0 %) | 2083 (0.0 %) |
| fill attempts | 897 | 720 | 466 | 2083 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 5 (1.1 %) | 5 (0.2 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 897 (100.0 %) | 720 (100.0 %) | 461 (98.9 %) | 2078 (99.8 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 234 (26.1 %) | 225 (31.2 %) | 105 (22.8 %) | 564 (27.1 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 43.84 / 51.94 / 68.74; November 2026 4.98 / 13.57 / 26.27; December 1–18 2026 17.16 / 25.83 / 30.94; 

### `edge:7` — cell of stage edge (, base r2:45:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 14.96 · v2 mean score 36.09 · lowest block November 2026 (per-block m %/30 d: October 2026 41.89, November 2026 21.60, December 1–18 2026 49.34) · phases 4 · net per 1 000 $ mean open 102829 (guard 189319) · coins traded 85 · netted 1.7 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4500 | 37.02% | 35.83% | 3702.27 | 961.99 | 9.62% | 73.8 | 9.62 | 3 | 382 | 45 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 26.19% | 26.19% | 2618.77 | 994.12 | 9.94% | 75.0 | 7.62 | 4 | 344 | 39 | ×9 (EVAAUSDT) | 13 |
| December 1–18 2026 | 18 | 10000 | 5000 | 31.54% | 52.57% | 3154.11 | 463.45 | 4.63% | 75.1 | 11.44 | 6 | 229 | 41 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 94.75% | 35.98% | 9475.15 | 994.12 | 9.94% | 74.6 | 9.41 | 6 | 955 | 88 | ×9 (EVAAUSDT) | 13 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 208.50 | -740.18 | 282, 9777.74 | 100, -6075.46 | 34.67 | -60.75 | 0.57 | 2637.33 (26.37%) | 1261.55 (12.62%) | AINUSDT |
| November 2026 | 282.71 | -371.26 | 258, 7576.37 | 86, -4957.60 | 29.37 | -57.65 | 0.51 | 1997.85 (19.98%) | 1173.11 (11.73%) | PORTALUSDT |
| December 1–18 2026 | 435.03 | -261.52 | 172, 5875.90 | 57, -2721.79 | 34.16 | -47.75 | 0.72 | 2162.93 (21.63%) | 1088.60 (10.89%) | POWERUSDT |
| all tune days | 435.03 | -740.18 | 712, 23230.00 | 243, -13754.85 | 32.63 | -56.60 | 0.58 | 8359.20 (83.59%) | 6390.35 (63.90%) | LYNUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 835 | 4.91 | 32.24 | 2.16 | 4.47 | none | 0.00 | 0.45 | 0.20 | 40.0 | 40326 | 91.8 | 88.68 | 2 |
| November 2026 | 716 | 2.65 | 7.89 | 1.68 | 3.16 | none | 0.00 | 0.45 | 0.20 | 45.0 | 29175 | 89.8 | 73.15 | 3 |
| December 1–18 2026 | 449 | 2.45 | 11.75 | 1.34 | 0.90 | none | 0.00 | 0.50 | 0.20 | 35.0 | 34459 | 91.5 | 140.49 | 1 |
| all tune days | 2000 | 3.55 | 18.69 | 1.80 | 2.92 | none | 0.00 | 0.50 | 0.20 | 45.0 | 104159 | 91.0 | 94.75 | 3 |

Refusal counters, phase `250` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 5 (0.3 %) | 1 (0.1 %) | 9 (0.9 %) | 15 (0.4 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212957 | 11209680 | 6735490 | 28158127 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10067539 (98.6 %) | 11058647 (98.7 %) | 6657753 (98.8 %) | 27783939 (98.7 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 14915 (10.3 %) | 14955 (9.9 %) | 8788 (11.3 %) | 38658 (10.3 %) |
| · left armed — of all selector seconds | 130503 (1.3 %) | 136078 (1.2 %) | 68949 (1.0 %) | 335530 (1.2 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7510116 (73.5 %) | 8236365 (73.5 %) | 4861784 (72.2 %) | 20608265 (73.2 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7375809 (98.2 %) | 8098005 (98.3 %) | 4790703 (98.5 %) | 20264517 (98.3 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 14108 (10.5 %) | 14204 (10.3 %) | 8372 (11.8 %) | 36684 (10.7 %) |
| · left armed — of selector seconds that hold a print | 120199 (1.6 %) | 124156 (1.5 %) | 62709 (1.3 %) | 307064 (1.5 %) |
| rung-seconds with a print (the lines below) | 2360470 | 2450122 | 1239667 | 6050259 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 979171 (41.5 %) | 1097301 (44.8 %) | 509630 (41.1 %) | 2586102 (42.7 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 30 (0.0 %) | 40 (0.0 %) | 48 (0.0 %) | 118 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1380431 (58.5 %) | 1352069 (55.2 %) | 729527 (58.8 %) | 3462027 (57.2 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 2 (0.0 %) | 1 (0.0 %) | 2 (0.0 %) | 5 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 836 (0.0 %) | 711 (0.0 %) | 460 (0.0 %) | 2007 (0.0 %) |
| fill attempts | 836 | 711 | 460 | 2007 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 1 (0.1 %) | 0 (0.0 %) | 6 (1.3 %) | 7 (0.3 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 835 (99.9 %) | 711 (100.0 %) | 454 (98.7 %) | 2000 (99.7 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 70 (8.4 %) | 34 (4.8 %) | 22 (4.8 %) | 126 (6.3 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 37.02 / 43.29 / 54.73; November 2026 12.92 / 21.60 / 26.19; December 1–18 2026 23.84 / 29.61 / 35.97; 

### `edge:8` — cell of stage edge (, base r2:45:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.06 · v2 mean score 37.45 · lowest block November 2026 (per-block m %/30 d: October 2026 42.75, November 2026 24.41, December 1–18 2026 50.93) · phases 4 · net per 1 000 $ mean open 104012 (guard 189319) · coins traded 84 · netted 2.6 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4500 | 49.76% | 48.16% | 4976.26 | 853.11 | 8.53% | 78.5 | 14.27 | 3 | 423 | 46 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4000 | 24.31% | 24.31% | 2430.97 | 969.62 | 9.70% | 71.4 | 6.79 | 4 | 353 | 39 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 27.18% | 45.29% | 2717.61 | 736.45 | 7.36% | 76.3 | 8.01 | 4 | 211 | 41 | ×10 (POWERUSDT) | 10 |
| all tune days | 79 | 10000 | 5000 | 101.25% | 38.45% | 10124.84 | 969.62 | 9.70% | 75.5 | 9.48 | 4 | 987 | 84 | ×10 (POWERUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 204.96 | -584.27 | 332, 9961.04 | 91, -4984.78 | 30.00 | -54.78 | 0.55 | 3608.79 (36.09%) | 1973.70 (19.74%) | AGTUSDT |
| November 2026 | 244.34 | -586.03 | 252, 7835.40 | 101, -5404.43 | 31.09 | -53.51 | 0.58 | 1714.39 (17.14%) | 698.21 (6.98%) | PORTALUSDT |
| December 1–18 2026 | 435.88 | -484.16 | 161, 5574.50 | 50, -2856.89 | 34.62 | -57.14 | 0.61 | 1817.37 (18.17%) | 888.75 (8.89%) | LYNUSDT |
| all tune days | 435.88 | -586.03 | 745, 23370.95 | 242, -13246.10 | 31.37 | -54.74 | 0.57 | 8662.85 (86.63%) | 6434.80 (64.35%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 866 | 4.04 | 15.24 | 2.31 | 0.90 | none | 0.00 | 0.45 | 0.20 | 40.0 | 53301 | 93.4 | 114.93 | 2 |
| November 2026 | 727 | 3.58 | 13.04 | 2.20 | 31.71 | none | 0.00 | 0.40 | 0.20 | 40.0 | 24365 | 99.8 | 66.88 | 2 |
| December 1–18 2026 | 432 | 5.56 | 35.54 | 3.70 | 2.34 | none | 0.00 | 0.50 | 0.20 | 50.0 | 31451 | 86.4 | 125.82 | 8 |
| all tune days | 2025 | 4.20 | 20.16 | 2.57 | 7.43 | none | 0.00 | 0.50 | 0.20 | 50.0 | 107469 | 94.2 | 100.00 | 2 |

Refusal counters, phase `0` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 3 (0.2 %) | 0 (0.0 %) | 3 (0.3 %) | 6 (0.1 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 8 (0.5 %) | 2 (0.1 %) | 10 (1.0 %) | 20 (0.5 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10214358 | 11211216 | 6736404 | 28161978 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10053083 (98.4 %) | 11042852 (98.5 %) | 6650113 (98.7 %) | 27746048 (98.5 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 17002 (10.5 %) | 17020 (10.1 %) | 10020 (11.6 %) | 44042 (10.6 %) |
| · left armed — of all selector seconds | 144273 (1.4 %) | 151344 (1.3 %) | 76271 (1.1 %) | 371888 (1.3 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7501919 (73.4 %) | 8228016 (73.4 %) | 4853113 (72.0 %) | 20583048 (73.1 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7353266 (98.0 %) | 8074171 (98.1 %) | 4774444 (98.4 %) | 20201881 (98.1 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 16021 (10.8 %) | 16127 (10.5 %) | 9516 (12.1 %) | 41664 (10.9 %) |
| · left armed — of selector seconds that hold a print | 132632 (1.8 %) | 137718 (1.7 %) | 69153 (1.4 %) | 339503 (1.6 %) |
| rung-seconds with a print (the lines below) | 2608161 | 2715600 | 1366997 | 6690758 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 1089050 (41.8 %) | 1223605 (45.1 %) | 566009 (41.4 %) | 2878664 (43.0 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 32 (0.0 %) | 40 (0.0 %) | 34 (0.0 %) | 106 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1518204 (58.2 %) | 1491224 (54.9 %) | 800511 (58.6 %) | 3809939 (56.9 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 7 (0.0 %) | 9 (0.0 %) | 2 (0.0 %) | 18 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 868 (0.0 %) | 722 (0.0 %) | 441 (0.0 %) | 2031 (0.0 %) |
| fill attempts | 868 | 722 | 441 | 2031 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 4 (0.9 %) | 4 (0.2 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 868 (100.0 %) | 722 (100.0 %) | 437 (99.1 %) | 2027 (99.8 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 81 (9.3 %) | 52 (7.2 %) | 36 (8.2 %) | 169 (8.3 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 37.05 / 44.17 / 49.76; November 2026 18.79 / 24.41 / 29.49; December 1–18 2026 26.14 / 30.56 / 39.94; 

### `edge:9` — cell of stage edge (, base r2:45:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 17.27 · v2 mean score 39.52 · lowest block November 2026 (per-block m %/30 d: October 2026 42.76, November 2026 23.33, December 1–18 2026 55.36) · phases 4 · net per 1 000 $ mean open 98714 (guard 189319) · coins traded 84 · netted 4.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `500` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 6000 | 34.35% | 33.24% | 3434.69 | 1092.30 | 10.92% | 75.1 | 8.45 | 4 | 453 | 47 | ×10 (1000000BOBUSDT) | 7 |
| November 2026 | 30 | 10000 | 4500 | 25.14% | 25.14% | 2513.69 | 760.49 | 7.60% | 72.2 | 7.79 | 5 | 338 | 42 | ×7 (EVAAUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 40.06% | 66.76% | 4005.56 | 325.69 | 3.26% | 75.6 | 13.45 | 3 | 250 | 43 | ×7 (AVAAIUSDT) | 2 |
| all tune days | 79 | 10000 | 6000 | 99.54% | 37.80% | 9953.94 | 1092.30 | 10.92% | 74.3 | 9.48 | 5 | 1041 | 90 | ×10 (1000000BOBUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 273.34 | -622.44 | 340, 10937.60 | 113, -7502.91 | 32.17 | -66.40 | 0.48 | 2266.72 (22.67%) | 1180.72 (11.81%) | AINUSDT |
| November 2026 | 267.67 | -760.49 | 244, 8325.28 | 94, -5811.59 | 34.12 | -61.83 | 0.55 | 2029.40 (20.29%) | 1414.62 (14.15%) | AKEUSDT |
| December 1–18 2026 | 436.31 | -243.55 | 189, 6567.08 | 61, -2561.53 | 34.75 | -41.99 | 0.83 | 2556.39 (25.56%) | 1666.73 (16.67%) | LYNUSDT |
| all tune days | 436.31 | -760.49 | 773, 25829.96 | 268, -15876.02 | 33.42 | -59.24 | 0.56 | 8349.85 (83.50%) | 6292.01 (62.92%) | LYNUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 977 | 4.81 | 43.44 | 4.50 | 5.10 | none | 0.00 | 0.60 | 0.20 | 50.0 | 29069 | 118.2 | 70.31 | 1 |
| November 2026 | 731 | 2.87 | 17.19 | 3.83 | 11.84 | none | 0.00 | 0.45 | 0.20 | 35.0 | 25228 | 99.6 | 68.77 | 4 |
| December 1–18 2026 | 476 | 4.41 | 10.76 | 2.52 | 1.84 | none | 0.00 | 0.50 | 0.20 | 35.0 | 40869 | 98.0 | 168.30 | 1 |
| all tune days | 2184 | 4.08 | 23.66 | 3.85 | 0.49 | none | 0.00 | 0.60 | 0.20 | 50.0 | 93434 | 106.5 | 91.15 | 4 |

Refusal counters, phase `500` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 5 (0.3 %) | 1 (0.1 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212957 | 11209680 | 6735489 | 28158126 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10042993 (98.3 %) | 11031739 (98.4 %) | 6645129 (98.7 %) | 27719861 (98.4 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 18016 (10.6 %) | 18214 (10.2 %) | 10545 (11.7 %) | 46775 (10.7 %) |
| · left armed — of all selector seconds | 151948 (1.5 %) | 159727 (1.4 %) | 79815 (1.2 %) | 391490 (1.4 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7518164 (73.6 %) | 8238220 (73.5 %) | 4861720 (72.2 %) | 20618104 (73.2 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7361117 (97.9 %) | 8075375 (98.0 %) | 4779459 (98.3 %) | 20215951 (98.0 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 17071 (10.9 %) | 17307 (10.6 %) | 10016 (12.2 %) | 44394 (11.0 %) |
| · left armed — of selector seconds that hold a print | 139976 (1.9 %) | 145538 (1.8 %) | 72245 (1.5 %) | 357759 (1.7 %) |
| rung-seconds with a print (the lines below) | 2743192 | 2870522 | 1427054 | 7040768 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 1146399 (41.8 %) | 1298091 (45.2 %) | 590541 (41.4 %) | 3035031 (43.1 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 32 (0.0 %) | 41 (0.0 %) | 43 (0.0 %) | 116 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1595778 (58.2 %) | 1571660 (54.8 %) | 835978 (58.6 %) | 4003416 (56.9 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 5 (0.0 %) | 4 (0.0 %) | 6 (0.0 %) | 15 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 978 (0.0 %) | 726 (0.0 %) | 486 (0.0 %) | 2190 (0.0 %) |
| fill attempts | 978 | 726 | 486 | 2190 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 1 (0.1 %) | 0 (0.0 %) | 5 (1.0 %) | 6 (0.3 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 977 (99.9 %) | 726 (100.0 %) | 481 (99.0 %) | 2184 (99.7 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 108 (11.1 %) | 59 (8.1 %) | 50 (10.4 %) | 217 (9.9 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.35 / 44.19 / 53.06; November 2026 18.45 / 23.33 / 30.58; December 1–18 2026 28.37 / 33.21 / 40.06; 

### `edge:10` — cell of stage edge (, base r2:60:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=952.3809523809523;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = -2.27 · v2 mean score 22.59 · lowest block November 2026 (per-block m %/30 d: October 2026 45.56, November 2026 9.90, December 1–18 2026 22.73) · phases 4 · net per 1 000 $ mean open 32620 (guard 189319) · coins traded 85 · netted 6.2 % of fills · admission a/b/c/d/e/h/p = FAIL/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4500 | 46.41% | 44.92% | 4641.48 | 1154.60 | 11.55% | 74.3 | 11.23 | 5 | 362 | 46 | ×8 (QUSDT) | 8 |
| November 2026 | 30 | 10000 | 5000 | 14.51% | 14.51% | 1450.70 | 1529.52 | 15.30% | 68.6 | 2.78 | 4 | 325 | 39 | ×8 (AKEUSDT) | 16 |
| December 1–18 2026 | 18 | 10000 | 5000 | 7.66% | 12.76% | 765.56 | 982.02 | 9.82% | 66.8 | 3.69 | 5 | 199 | 41 | ×10 (POWERUSDT) | 12 |
| all tune days | 79 | 10000 | 5000 | 68.58% | 26.04% | 6857.74 | 1529.52 | 15.30% | 70.5 | 5.90 | 5 | 886 | 85 | ×10 (POWERUSDT) | 16 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 449.31 | -871.21 | 269, 10551.42 | 93, -5909.95 | 39.22 | -63.55 | 0.62 | 3385.29 (33.85%) | 1587.48 (15.87%) | AINUSDT |
| November 2026 | 288.61 | -927.71 | 223, 7657.20 | 102, -6206.50 | 34.34 | -60.85 | 0.56 | 829.97 (8.30%) | 115.61 (1.16%) | AKEUSDT |
| December 1–18 2026 | 249.71 | -478.73 | 133, 4536.32 | 66, -3770.76 | 34.11 | -57.13 | 0.60 | 187.76 (1.88%) | -270.64 (-2.71%) | POWERUSDT |
| all tune days | 449.31 | -927.71 | 625, 22744.94 | 261, -15887.20 | 36.39 | -60.87 | 0.60 | 5214.92 (52.15%) | 3386.56 (33.87%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 767 | 24.38 | 86.07 | 8.08 | 1.89 | none | 0.00 | 0.45 | 0.30 | 40.0 | 20511 | 226.3 | 121.03 | 7 |
| November 2026 | 650 | 25.69 | 278.59 | 4.00 | 53.41 | none | 0.00 | 0.50 | 0.25 | 40.0 | 7130 | 203.5 | 44.64 | 12 |
| December 1–18 2026 | 414 | 24.88 | 404.64 | 4.83 | 14.96 | none | 0.00 | 0.50 | 0.20 | 50.0 | 3436 | 222.8 | 36.98 | 4 |
| all tune days | 1831 | 24.96 | 162.36 | 5.90 | 10.91 | none | 0.00 | 0.50 | 0.30 | 50.0 | 31628 | 216.8 | 74.91 | 12 |

Refusal counters, phase `0` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 3 (0.2 %) | 0 (0.0 %) | 3 (0.3 %) | 6 (0.1 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 8 (0.5 %) | 2 (0.1 %) | 11 (1.1 %) | 21 (0.5 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10214358 | 11211216 | 6736404 | 28161978 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10068857 (98.6 %) | 11059958 (98.7 %) | 6658232 (98.8 %) | 27787047 (98.7 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 15041 (10.3 %) | 14991 (9.9 %) | 8922 (11.4 %) | 38954 (10.4 %) |
| · left armed — of all selector seconds | 130460 (1.3 %) | 136267 (1.2 %) | 69250 (1.0 %) | 335977 (1.2 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7501919 (73.4 %) | 8228016 (73.4 %) | 4853113 (72.0 %) | 20583048 (73.1 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7367605 (98.2 %) | 8089571 (98.3 %) | 4781748 (98.5 %) | 20238924 (98.3 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 14198 (10.6 %) | 14233 (10.3 %) | 8489 (11.9 %) | 36920 (10.7 %) |
| · left armed — of selector seconds that hold a print | 120116 (1.6 %) | 124212 (1.5 %) | 62876 (1.3 %) | 307204 (1.5 %) |
| rung-seconds with a print (the lines below) | 2351112 | 2442169 | 1238956 | 6032237 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 940132 (40.0 %) | 1056453 (43.3 %) | 490551 (39.6 %) | 2487136 (41.2 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 30 (0.0 %) | 34 (0.0 %) | 30 (0.0 %) | 94 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1410179 (60.0 %) | 1385031 (56.7 %) | 747946 (60.4 %) | 3543156 (58.7 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 2 (0.0 %) | 6 (0.0 %) | 6 (0.0 %) | 14 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 769 (0.0 %) | 645 (0.0 %) | 423 (0.0 %) | 1837 (0.0 %) |
| fill attempts | 769 | 645 | 423 | 1837 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 4 (0.9 %) | 4 (0.2 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 769 (100.0 %) | 645 (100.0 %) | 419 (99.1 %) | 1833 (99.8 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 336 (43.7 %) | 273 (42.3 %) | 169 (40.3 %) | 778 (42.4 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 43.97 / 47.08 / 48.28; November 2026 -5.72 / 9.90 / 19.19; December 1–18 2026 7.66 / 13.64 / 24.40; 

### `edge:11` — cell of stage edge (, base r2:60:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=952.3809523809523;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = -0.69 · v2 mean score 23.11 · lowest block November 2026 (per-block m %/30 d: October 2026 46.01, November 2026 9.45, December 1–18 2026 25.06) · phases 4 · net per 1 000 $ mean open 32518 (guard 189319) · coins traded 84 · netted 7.8 % of fills · admission a/b/c/d/e/h/p = FAIL/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4500 | 45.86% | 44.38% | 4585.93 | 1260.86 | 12.61% | 74.7 | 9.81 | 6 | 375 | 46 | ×8 (QUSDT) | 8 |
| November 2026 | 30 | 10000 | 5000 | 12.70% | 12.70% | 1270.25 | 1784.51 | 17.85% | 67.3 | 2.14 | 4 | 333 | 39 | ×8 (AKEUSDT) | 27 |
| December 1–18 2026 | 18 | 10000 | 5500 | 9.69% | 16.16% | 969.40 | 916.92 | 9.17% | 66.7 | 4.87 | 4 | 210 | 41 | ×10 (POWERUSDT) | 12 |
| all tune days | 79 | 10000 | 5500 | 68.26% | 25.92% | 6825.57 | 1784.51 | 17.85% | 70.2 | 5.29 | 6 | 918 | 84 | ×10 (POWERUSDT) | 27 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 466.74 | -871.21 | 280, 10527.72 | 95, -5941.79 | 37.60 | -62.55 | 0.60 | 3310.24 (33.10%) | 1776.33 (17.76%) | AINUSDT |
| November 2026 | 287.93 | -927.71 | 224, 7930.70 | 109, -6660.45 | 35.40 | -61.11 | 0.58 | 697.12 (6.97%) | -224.15 (-2.24%) | AKEUSDT |
| December 1–18 2026 | 309.87 | -478.73 | 140, 4717.90 | 70, -3748.50 | 33.70 | -53.55 | 0.63 | 357.94 (3.58%) | -143.32 (-1.43%) | POWERUSDT |
| all tune days | 466.74 | -927.71 | 644, 23176.31 | 274, -16350.74 | 35.99 | -59.67 | 0.60 | 5020.66 (50.21%) | 3555.24 (35.55%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 785 | 25.73 | 82.87 | 10.45 | 3.38 | none | 0.00 | 0.45 | 0.25 | 40.0 | 20365 | 225.2 | 116.84 | 7 |
| November 2026 | 657 | 28.31 | 370.30 | 3.65 | 61.76 | none | 0.00 | 0.50 | 0.25 | 40.0 | 6143 | 206.8 | 38.67 | 14 |
| December 1–18 2026 | 415 | 26.27 | 315.55 | 7.23 | 47.97 | none | 0.00 | 0.55 | 0.25 | 50.0 | 4385 | 221.1 | 46.72 | 4 |
| all tune days | 1857 | 26.76 | 169.41 | 7.32 | 6.95 | none | 0.00 | 0.55 | 0.25 | 50.0 | 31417 | 217.3 | 73.51 | 14 |

Refusal counters, phase `0` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 3 (0.2 %) | 0 (0.0 %) | 3 (0.3 %) | 6 (0.1 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 8 (0.5 %) | 2 (0.1 %) | 10 (1.0 %) | 20 (0.5 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10214358 | 11211216 | 6736404 | 28161978 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10053083 (98.4 %) | 11042852 (98.5 %) | 6650113 (98.7 %) | 27746048 (98.5 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 17002 (10.5 %) | 17020 (10.1 %) | 10020 (11.6 %) | 44042 (10.6 %) |
| · left armed — of all selector seconds | 144273 (1.4 %) | 151344 (1.3 %) | 76271 (1.1 %) | 371888 (1.3 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7501919 (73.4 %) | 8228016 (73.4 %) | 4853113 (72.0 %) | 20583048 (73.1 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7353266 (98.0 %) | 8074171 (98.1 %) | 4774444 (98.4 %) | 20201881 (98.1 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 16021 (10.8 %) | 16127 (10.5 %) | 9516 (12.1 %) | 41664 (10.9 %) |
| · left armed — of selector seconds that hold a print | 132632 (1.8 %) | 137718 (1.7 %) | 69153 (1.4 %) | 339503 (1.6 %) |
| rung-seconds with a print (the lines below) | 2593997 | 2706634 | 1360395 | 6661026 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 1042102 (40.2 %) | 1179160 (43.6 %) | 542837 (39.9 %) | 2764099 (41.5 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 29 (0.0 %) | 38 (0.0 %) | 31 (0.0 %) | 98 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1551077 (59.8 %) | 1526778 (56.4 %) | 817099 (60.1 %) | 3894954 (58.5 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 2 (0.0 %) | 6 (0.0 %) | 4 (0.0 %) | 12 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 787 (0.0 %) | 652 (0.0 %) | 424 (0.0 %) | 1863 (0.0 %) |
| fill attempts | 787 | 652 | 424 | 1863 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 4 (0.9 %) | 4 (0.2 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 787 (100.0 %) | 652 (100.0 %) | 420 (99.1 %) | 1859 (99.8 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 385 (48.9 %) | 304 (46.6 %) | 200 (47.6 %) | 889 (47.8 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 45.86 / 47.54 / 50.80; November 2026 -3.32 / 9.45 / 16.95; December 1–18 2026 9.69 / 15.03 / 24.18; 

### `edge:12` — cell of stage edge (, base r2:60:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=952.3809523809523;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = -4.30 · v2 mean score 26.33 · lowest block November 2026 (per-block m %/30 d: October 2026 50.17, November 2026 3.06, December 1–18 2026 25.57) · phases 4 · net per 1 000 $ mean open 32221 (guard 189319) · coins traded 84 · netted 9.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 59.11% | 57.20% | 5910.84 | 1067.20 | 10.67% | 72.8 | 12.26 | 5 | 390 | 48 | ×8 (QUSDT) | 9 |
| November 2026 | 30 | 10000 | 6000 | 0.50% | 0.50% | 49.85 | 2208.78 | 22.09% | 65.3 | 0.10 | 6 | 346 | 40 | ×8 (AKEUSDT) | 29 (open at the end) |
| December 1–18 2026 | 18 | 10000 | 5000 | 13.58% | 22.63% | 1358.05 | 818.47 | 8.18% | 68.1 | 5.16 | 9 | 229 | 40 | ×7 (PORTALUSDT) | 15 |
| all tune days | 79 | 10000 | 6000 | 73.19% | 27.79% | 7318.73 | 2208.78 | 22.09% | 69.0 | 5.79 | 9 | 965 | 87 | ×8 (QUSDT) | 31 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 492.09 | -805.79 | 284, 11240.86 | 106, -5330.02 | 39.58 | -50.28 | 0.79 | 4677.61 (46.78%) | 2929.56 (29.30%) | AINUSDT |
| November 2026 | 331.28 | -855.53 | 226, 8181.40 | 120, -8131.55 | 36.20 | -67.76 | 0.53 | -673.50 (-6.74%) | -1081.85 (-10.82%) | AKEUSDT |
| December 1–18 2026 | 377.87 | -516.01 | 156, 5625.19 | 73, -4267.14 | 36.06 | -58.45 | 0.62 | 376.15 (3.76%) | -689.14 (-6.89%) | POWERUSDT |
| all tune days | 492.09 | -855.53 | 666, 25047.45 | 299, -17728.72 | 37.61 | -59.29 | 0.63 | 5994.75 (59.95%) | 4098.09 (40.98%) | AGTUSDT |

months ≥ 3 % of deposit: 2 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 836 | 24.04 | 49.65 | 13.64 | 3.47 | none | 0.00 | 0.40 | 0.25 | 40.0 | 25307 | 233.6 | 141.41 | 6 |
| November 2026 | 694 | 27.67 | 10932.03 | 5.76 | 2778.57 | none | 0.00 | 0.60 | 0.25 | 40.0 | 238 | 209.4 | 1.44 | 16 (open) |
| December 1–18 2026 | 444 | 25.68 | 224.36 | 7.66 | 40.87 | none | 0.00 | 0.50 | 0.30 | 35.0 | 5625 | 241.4 | 61.17 | 9 |
| all tune days | 1974 | 25.68 | 156.18 | 9.52 | 8.54 | none | 0.00 | 0.60 | 0.30 | 40.0 | 32360 | 226.2 | 74.15 | 18 |

Refusal counters, phase `750` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 4 (0.3 %) | 1 (0.1 %) | 7 (0.7 %) | 12 (0.3 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212956 | 11209680 | 6735488 | 28158124 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10043016 (98.3 %) | 11031700 (98.4 %) | 6645155 (98.7 %) | 27719871 (98.4 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 18238 (10.7 %) | 18299 (10.3 %) | 10623 (11.8 %) | 47160 (10.8 %) |
| · left armed — of all selector seconds | 151702 (1.5 %) | 159681 (1.4 %) | 79710 (1.2 %) | 391093 (1.4 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7507122 (73.5 %) | 8229856 (73.4 %) | 4857885 (72.1 %) | 20594863 (73.1 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7350480 (97.9 %) | 8067203 (98.0 %) | 4775479 (98.3 %) | 20193162 (98.0 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 17202 (11.0 %) | 17394 (10.7 %) | 10111 (12.3 %) | 44707 (11.1 %) |
| · left armed — of selector seconds that hold a print | 139440 (1.9 %) | 145259 (1.8 %) | 72295 (1.5 %) | 356994 (1.7 %) |
| rung-seconds with a print (the lines below) | 2719571 | 2851263 | 1418953 | 6989787 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 1089191 (40.1 %) | 1246190 (43.7 %) | 565473 (39.9 %) | 2900854 (41.5 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 18 (0.0 %) | 38 (0.0 %) | 33 (0.0 %) | 89 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1629522 (59.9 %) | 1604336 (56.3 %) | 852985 (60.1 %) | 4086843 (58.5 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 4 (0.0 %) | 8 (0.0 %) | 10 (0.0 %) | 22 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 836 (0.0 %) | 691 (0.0 %) | 452 (0.0 %) | 1979 (0.0 %) |
| fill attempts | 836 | 691 | 452 | 1979 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 5 (1.1 %) | 5 (0.3 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 836 (100.0 %) | 691 (100.0 %) | 447 (98.9 %) | 1974 (99.7 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 409 (48.9 %) | 332 (48.0 %) | 213 (47.7 %) | 954 (48.3 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 48.72 / 51.85 / 59.11; November 2026 0.03 / 3.06 / 14.76; December 1–18 2026 13.58 / 15.34 / 21.35; 

### `edge:13` — cell of stage edge (, base r2:60:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=476.19047619047615;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 0.08 · v2 mean score 34.35 · lowest block November 2026 (per-block m %/30 d: October 2026 62.04, November 2026 18.88, December 1–18 2026 42.17) · phases 4 · net per 1 000 $ mean open 75464 (guard 189319) · coins traded 85 · netted 4.1 % of fills · admission a/b/c/d/e/h/p = FAIL/pass/pass/FAIL/pass/FAIL/pass.

Phase `500` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 5000 | 61.99% | 59.99% | 6199.43 | 605.00 | 6.05% | 77.0 | 17.61 | 3 | 405 | 47 | ×8 (QUSDT) | 3 |
| November 2026 | 30 | 10000 | 4500 | 14.88% | 14.88% | 1488.32 | 1265.99 | 12.66% | 69.4 | 3.68 | 6 | 320 | 41 | ×7 (THEUSDT) | 15 |
| December 1–18 2026 | 18 | 10000 | 4500 | 29.34% | 48.90% | 2934.11 | 665.03 | 6.65% | 72.2 | 16.39 | 5 | 230 | 41 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 106.22% | 40.34% | 10621.86 | 1265.99 | 12.66% | 73.3 | 10.92 | 6 | 955 | 89 | ×8 (QUSDT) | 15 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 208.10 | -374.94 | 312, 10851.30 | 93, -4651.86 | 34.78 | -50.02 | 0.70 | 4935.52 (49.36%) | 3041.98 (30.42%) | AINUSDT |
| November 2026 | 304.14 | -855.53 | 222, 7968.24 | 98, -6479.92 | 35.89 | -66.12 | 0.54 | 1109.35 (11.09%) | 502.26 (5.02%) | IDOLUSDT |
| December 1–18 2026 | 307.64 | -560.28 | 166, 5705.99 | 64, -2771.88 | 34.37 | -43.31 | 0.79 | 2442.45 (24.42%) | 1761.96 (17.62%) | POWERUSDT |
| all tune days | 307.64 | -855.53 | 700, 24525.53 | 255, -13903.66 | 35.04 | -54.52 | 0.64 | 9422.41 (94.22%) | 7188.50 (71.88%) | QUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 836 | 9.09 | 28.86 | 5.50 | 8.45 | none | 0.00 | 0.50 | 0.20 | 40.0 | 44186 | 140.3 | 148.31 | 2 |
| November 2026 | 659 | 12.75 | 161.11 | 3.95 | 58.94 | none | 0.00 | 0.45 | 0.20 | 35.0 | 10448 | 142.5 | 45.17 | 6 |
| December 1–18 2026 | 443 | 10.84 | 24.14 | 1.81 | 2.63 | none | 0.00 | 0.45 | 0.25 | 35.0 | 19216 | 152.7 | 132.47 | 1 |
| all tune days | 1938 | 10.73 | 46.09 | 4.13 | 4.05 | none | 0.00 | 0.50 | 0.25 | 40.0 | 73793 | 143.9 | 109.62 | 6 |

Refusal counters, phase `500` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 5 (0.3 %) | 1 (0.1 %) | 9 (0.9 %) | 15 (0.4 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212957 | 11209680 | 6735489 | 28158126 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10067931 (98.6 %) | 11058996 (98.7 %) | 6657790 (98.8 %) | 27784717 (98.7 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 14868 (10.3 %) | 14954 (9.9 %) | 8781 (11.3 %) | 38603 (10.3 %) |
| · left armed — of all selector seconds | 130158 (1.3 %) | 135730 (1.2 %) | 68918 (1.0 %) | 334806 (1.2 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7518164 (73.6 %) | 8238220 (73.5 %) | 4861720 (72.2 %) | 20618104 (73.2 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7383984 (98.2 %) | 8100147 (98.3 %) | 4790899 (98.5 %) | 20275030 (98.3 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 14120 (10.5 %) | 14239 (10.3 %) | 8368 (11.8 %) | 36727 (10.7 %) |
| · left armed — of selector seconds that hold a print | 120060 (1.6 %) | 123834 (1.5 %) | 62453 (1.3 %) | 306347 (1.5 %) |
| rung-seconds with a print (the lines below) | 2353205 | 2440214 | 1233877 | 6027296 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 942266 (40.0 %) | 1057983 (43.4 %) | 488215 (39.6 %) | 2488464 (41.3 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 32 (0.0 %) | 39 (0.0 %) | 46 (0.0 %) | 117 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1410063 (59.9 %) | 1381530 (56.6 %) | 745163 (60.4 %) | 3536756 (58.7 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 7 (0.0 %) | 3 (0.0 %) | 5 (0.0 %) | 15 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 837 (0.0 %) | 659 (0.0 %) | 448 (0.0 %) | 1944 (0.0 %) |
| fill attempts | 837 | 659 | 448 | 1944 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 1 (0.1 %) | 0 (0.0 %) | 5 (1.1 %) | 6 (0.3 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 836 (99.9 %) | 659 (100.0 %) | 443 (98.9 %) | 1938 (99.7 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 162 (19.4 %) | 143 (21.7 %) | 81 (18.3 %) | 386 (19.9 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 59.41 / 64.11 / 68.66; November 2026 -4.36 / 18.88 / 33.23; December 1–18 2026 15.55 / 25.30 / 29.34; 

### `edge:14` — cell of stage edge (, base r2:60:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=476.19047619047615;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 2.03 · v2 mean score 33.35 · lowest block November 2026 (per-block m %/30 d: October 2026 46.00, November 2026 17.65, December 1–18 2026 44.60) · phases 4 · net per 1 000 $ mean open 58124 (guard 189319) · coins traded 84 · netted 6.0 % of fills · admission a/b/c/d/e/h/p = FAIL/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 62.85% | 60.82% | 6284.60 | 1462.71 | 14.63% | 77.9 | 12.02 | 4 | 399 | 48 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 5000 | -0.45% | -0.45% | -45.09 | 2212.58 | 22.13% | 68.7 | -0.11 | 4 | 329 | 39 | ×8 (AKEUSDT) | 29 (open at the end) |
| December 1–18 2026 | 18 | 10000 | 5000 | 26.83% | 44.72% | 2683.35 | 523.94 | 5.24% | 73.5 | 13.32 | 5 | 219 | 40 | ×7 (AVAAIUSDT) | 4 |
| all tune days | 79 | 10000 | 5000 | 89.23% | 33.88% | 8922.86 | 2212.58 | 22.13% | 73.7 | 7.39 | 5 | 947 | 86 | ×8 (QUSDT) | 31 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 300.22 | -956.13 | 311, 11105.22 | 88, -4820.62 | 35.71 | -54.78 | 0.65 | 4928.95 (49.29%) | 2400.28 (24.00%) | AINUSDT |
| November 2026 | 352.45 | -855.53 | 226, 8086.44 | 103, -8131.53 | 35.78 | -78.95 | 0.45 | -399.11 (-3.99%) | -990.99 (-9.91%) | AKEUSDT |
| December 1–18 2026 | 273.92 | -516.01 | 161, 5697.81 | 58, -3014.45 | 35.39 | -51.97 | 0.68 | 1770.27 (17.70%) | 1046.95 (10.47%) | POWERUSDT |
| all tune days | 352.45 | -956.13 | 698, 24889.47 | 249, -15966.60 | 35.66 | -64.12 | 0.56 | 7244.54 (72.45%) | 4887.58 (48.88%) | AGTUSDT |

months ≥ 3 % of deposit: 2 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 850 | 10.00 | 41.28 | 8.94 | 5.58 | none | 0.00 | 0.40 | 0.20 | 40.0 | 39738 | 158.2 | 147.87 | 4 |
| November 2026 | 685 | 17.37 | 8632.58 | 4.38 | 3099.39 | none | 0.00 | 0.50 | 0.20 | 40.0 | -275 | 164.1 | -1.32 | 16 (open) |
| December 1–18 2026 | 439 | 9.79 | 55.20 | 2.73 | 5.17 | none | 0.00 | 0.50 | 0.20 | 35.0 | 17817 | 150.6 | 122.25 | 2 |
| all tune days | 1974 | 12.51 | 89.30 | 5.98 | 13.29 | none | 0.00 | 0.50 | 0.20 | 40.0 | 56222 | 158.7 | 90.40 | 18 |

Refusal counters, phase `750` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 4 (0.3 %) | 1 (0.1 %) | 8 (0.8 %) | 13 (0.3 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212956 | 11209680 | 6735488 | 28158124 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10052149 (98.4 %) | 11041266 (98.5 %) | 6649696 (98.7 %) | 27743111 (98.5 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 16981 (10.6 %) | 17058 (10.1 %) | 9953 (11.6 %) | 43992 (10.6 %) |
| · left armed — of all selector seconds | 143826 (1.4 %) | 151356 (1.4 %) | 75839 (1.1 %) | 371021 (1.3 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7507122 (73.5 %) | 8229856 (73.4 %) | 4857885 (72.1 %) | 20594863 (73.1 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7358913 (98.0 %) | 8075950 (98.1 %) | 4779602 (98.4 %) | 20214465 (98.2 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 16020 (10.8 %) | 16227 (10.5 %) | 9483 (12.1 %) | 41730 (11.0 %) |
| · left armed — of selector seconds that hold a print | 132189 (1.8 %) | 137679 (1.7 %) | 68800 (1.4 %) | 338668 (1.6 %) |
| rung-seconds with a print (the lines below) | 2589377 | 2707801 | 1357784 | 6654962 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 1040638 (40.2 %) | 1184884 (43.8 %) | 541444 (39.9 %) | 2766966 (41.6 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 19 (0.0 %) | 38 (0.0 %) | 37 (0.0 %) | 94 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1547864 (59.8 %) | 1522188 (56.2 %) | 815857 (60.1 %) | 3885909 (58.4 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 6 (0.0 %) | 6 (0.0 %) | 3 (0.0 %) | 15 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 850 (0.0 %) | 685 (0.0 %) | 443 (0.0 %) | 1978 (0.0 %) |
| fill attempts | 850 | 685 | 443 | 1978 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 4 (0.9 %) | 4 (0.2 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 850 (100.0 %) | 685 (100.0 %) | 439 (99.1 %) | 1974 (99.8 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 189 (22.2 %) | 196 (28.6 %) | 88 (20.0 %) | 473 (24.0 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 43.32 / 47.53 / 62.85; November 2026 -0.45 / 17.65 / 30.80; December 1–18 2026 18.01 / 26.76 / 32.94; 

### `edge:15` — cell of stage edge (, base r2:60:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=476.19047619047615;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 3.53 · v2 mean score 35.66 · lowest block November 2026 (per-block m %/30 d: October 2026 51.15, November 2026 15.18, December 1–18 2026 43.04) · phases 4 · net per 1 000 $ mean open 60122 (guard 189319) · coins traded 84 · netted 7.3 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 67.07% | 64.91% | 6706.90 | 1177.58 | 11.78% | 76.2 | 14.30 | 4 | 408 | 48 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 5000 | 6.59% | 6.59% | 658.87 | 1557.52 | 15.58% | 67.7 | 1.62 | 4 | 334 | 40 | ×8 (AKEUSDT) | 23 |
| December 1–18 2026 | 18 | 10000 | 5000 | 24.72% | 41.20% | 2472.23 | 573.99 | 5.74% | 73.5 | 11.97 | 5 | 223 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 98.38% | 37.36% | 9838.01 | 1557.52 | 15.58% | 72.6 | 8.69 | 5 | 965 | 87 | ×8 (QUSDT) | 23 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 318.15 | -805.79 | 311, 11010.82 | 97, -4303.91 | 35.40 | -44.37 | 0.80 | 5346.41 (53.46%) | 2952.13 (29.52%) | QUSDT |
| November 2026 | 368.88 | -855.53 | 226, 8205.04 | 108, -7546.17 | 36.31 | -69.87 | 0.52 | 108.84 (1.09%) | -495.40 (-4.95%) | AKEUSDT |
| December 1–18 2026 | 272.81 | -516.01 | 164, 5777.64 | 59, -3305.41 | 35.23 | -56.02 | 0.63 | 1547.67 (15.48%) | 887.22 (8.87%) | POWERUSDT |
| all tune days | 368.88 | -855.53 | 701, 24993.50 | 264, -15155.49 | 35.65 | -57.41 | 0.62 | 8255.83 (82.56%) | 5896.48 (58.96%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 854 | 11.01 | 28.52 | 10.54 | 0.18 | none | 0.00 | 0.40 | 0.20 | 40.0 | 41916 | 160.0 | 157.07 | 3 |
| November 2026 | 690 | 18.26 | 587.18 | 5.80 | 219.53 | none | 0.00 | 0.50 | 0.20 | 40.0 | 4084 | 161.3 | 19.10 | 10 |
| December 1–18 2026 | 439 | 10.48 | 70.94 | 4.56 | 3.85 | none | 0.00 | 0.50 | 0.25 | 35.0 | 15452 | 160.0 | 112.63 | 3 |
| all tune days | 1983 | 13.41 | 76.59 | 7.56 | 15.55 | none | 0.00 | 0.50 | 0.25 | 40.0 | 61290 | 160.5 | 99.22 | 10 |

Refusal counters, phase `750` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 4 (0.3 %) | 1 (0.1 %) | 7 (0.7 %) | 12 (0.3 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212956 | 11209680 | 6735488 | 28158124 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10043016 (98.3 %) | 11031700 (98.4 %) | 6645155 (98.7 %) | 27719871 (98.4 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 18238 (10.7 %) | 18299 (10.3 %) | 10623 (11.8 %) | 47160 (10.8 %) |
| · left armed — of all selector seconds | 151702 (1.5 %) | 159681 (1.4 %) | 79710 (1.2 %) | 391093 (1.4 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7507122 (73.5 %) | 8229856 (73.4 %) | 4857885 (72.1 %) | 20594863 (73.1 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7350480 (97.9 %) | 8067203 (98.0 %) | 4775479 (98.3 %) | 20193162 (98.0 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 17202 (11.0 %) | 17394 (10.7 %) | 10111 (12.3 %) | 44707 (11.1 %) |
| · left armed — of selector seconds that hold a print | 139440 (1.9 %) | 145259 (1.8 %) | 72295 (1.5 %) | 356994 (1.7 %) |
| rung-seconds with a print (the lines below) | 2728154 | 2857051 | 1426582 | 7011787 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 1092893 (40.1 %) | 1248537 (43.7 %) | 567978 (39.8 %) | 2909408 (41.5 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 19 (0.0 %) | 38 (0.0 %) | 33 (0.0 %) | 90 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1634384 (59.9 %) | 1607780 (56.3 %) | 858122 (60.2 %) | 4100286 (58.5 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 4 (0.0 %) | 6 (0.0 %) | 5 (0.0 %) | 15 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 854 (0.0 %) | 690 (0.0 %) | 444 (0.0 %) | 1988 (0.0 %) |
| fill attempts | 854 | 690 | 444 | 1988 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 5 (1.1 %) | 5 (0.3 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 854 (100.0 %) | 690 (100.0 %) | 439 (98.9 %) | 1983 (99.7 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 223 (26.1 %) | 216 (31.3 %) | 99 (22.6 %) | 538 (27.1 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 45.86 / 52.85 / 67.07; November 2026 6.59 / 15.18 / 29.88; December 1–18 2026 20.43 / 25.83 / 32.23; 

### `edge:16` — cell of stage edge (, base r2:60:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 18.51 · v2 mean score 37.11 · lowest block November 2026 (per-block m %/30 d: October 2026 43.08, November 2026 26.81, December 1–18 2026 45.59) · phases 4 · net per 1 000 $ mean open 114069 (guard 189319) · coins traded 85 · netted 1.6 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `500` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 5000 | 41.46% | 40.12% | 4146.18 | 905.96 | 9.06% | 78.1 | 10.64 | 3 | 406 | 47 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 4500 | 22.29% | 22.29% | 2228.67 | 851.52 | 8.52% | 75.9 | 8.25 | 4 | 315 | 41 | ×7 (THEUSDT) | 11 |
| December 1–18 2026 | 18 | 10000 | 4500 | 34.61% | 57.69% | 3461.38 | 410.16 | 4.10% | 76.9 | 11.54 | 4 | 225 | 41 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 98.36% | 37.35% | 9836.23 | 905.96 | 9.06% | 77.1 | 9.93 | 4 | 946 | 89 | ×8 (QUSDT) | 11 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 267.70 | -542.70 | 317, 10080.57 | 89, -5934.38 | 31.80 | -66.68 | 0.48 | 3316.20 (33.16%) | 2075.69 (20.76%) | QUSDT |
| November 2026 | 266.76 | -851.52 | 239, 7561.71 | 76, -5333.04 | 31.64 | -70.17 | 0.45 | 1862.75 (18.63%) | 1254.42 (12.54%) | BULLAUSDT |
| December 1–18 2026 | 434.60 | -262.03 | 173, 6060.71 | 52, -2599.33 | 35.03 | -49.99 | 0.70 | 2306.65 (23.07%) | 1395.61 (13.96%) | LYNUSDT |
| all tune days | 434.60 | -851.52 | 729, 23702.98 | 217, -13866.75 | 32.51 | -63.90 | 0.51 | 8417.91 (84.18%) | 6561.12 (65.61%) | LYNUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 848 | 3.54 | 24.79 | 1.42 | 2.93 | none | 0.00 | 0.50 | 0.20 | 40.0 | 44536 | 93.1 | 97.79 | 4 |
| November 2026 | 668 | 2.54 | 5.91 | 0.90 | 9.78 | none | 0.00 | 0.45 | 0.20 | 35.0 | 25744 | 86.6 | 66.73 | 8 |
| December 1–18 2026 | 436 | 3.90 | 10.94 | 0.46 | 0.80 | none | 0.00 | 0.45 | 0.20 | 35.0 | 39837 | 86.9 | 158.78 | 1 |
| all tune days | 1952 | 3.28 | 15.64 | 1.02 | 1.26 | none | 0.00 | 0.50 | 0.20 | 40.0 | 110267 | 89.2 | 100.78 | 4 |

Refusal counters, phase `500` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 5 (0.3 %) | 1 (0.1 %) | 9 (0.9 %) | 15 (0.4 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212957 | 11209680 | 6735489 | 28158126 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10067931 (98.6 %) | 11058996 (98.7 %) | 6657790 (98.8 %) | 27784717 (98.7 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 14868 (10.3 %) | 14954 (9.9 %) | 8781 (11.3 %) | 38603 (10.3 %) |
| · left armed — of all selector seconds | 130158 (1.3 %) | 135730 (1.2 %) | 68918 (1.0 %) | 334806 (1.2 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7518164 (73.6 %) | 8238220 (73.5 %) | 4861720 (72.2 %) | 20618104 (73.2 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7383984 (98.2 %) | 8100147 (98.3 %) | 4790899 (98.5 %) | 20275030 (98.3 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 14120 (10.5 %) | 14239 (10.3 %) | 8368 (11.8 %) | 36727 (10.7 %) |
| · left armed — of selector seconds that hold a print | 120060 (1.6 %) | 123834 (1.5 %) | 62453 (1.3 %) | 306347 (1.5 %) |
| rung-seconds with a print (the lines below) | 2359927 | 2446485 | 1235334 | 6041746 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 945059 (40.0 %) | 1060161 (43.3 %) | 489054 (39.6 %) | 2494274 (41.3 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 32 (0.0 %) | 39 (0.0 %) | 47 (0.0 %) | 118 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1413980 (59.9 %) | 1385619 (56.6 %) | 745781 (60.4 %) | 3545380 (58.7 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 7 (0.0 %) | 3 (0.0 %) | 6 (0.0 %) | 16 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 849 (0.0 %) | 663 (0.0 %) | 446 (0.0 %) | 1958 (0.0 %) |
| fill attempts | 849 | 663 | 446 | 1958 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 1 (0.1 %) | 0 (0.0 %) | 5 (1.1 %) | 6 (0.3 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 848 (99.9 %) | 663 (100.0 %) | 441 (98.9 %) | 1952 (99.7 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 48 (5.7 %) | 29 (4.4 %) | 29 (6.6 %) | 106 (5.4 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 39.16 / 44.51 / 54.16; November 2026 15.85 / 26.81 / 32.44; December 1–18 2026 22.28 / 27.36 / 34.61; 

### `edge:17` — cell of stage edge (, base r2:60:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 22.66 · v2 mean score 37.90 · lowest block November 2026 (per-block m %/30 d: October 2026 42.99, November 2026 29.22, December 1–18 2026 47.93) · phases 4 · net per 1 000 $ mean open 112463 (guard 189319) · coins traded 84 · netted 2.4 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `500` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 6000 | 37.06% | 35.87% | 3706.44 | 1027.92 | 10.28% | 75.8 | 9.92 | 4 | 426 | 48 | ×10 (1000000BOBUSDT) | 7 |
| November 2026 | 30 | 10000 | 4500 | 25.45% | 25.45% | 2545.39 | 845.79 | 8.46% | 74.4 | 8.60 | 4 | 316 | 41 | ×8 (EVAAUSDT) | 6 |
| December 1–18 2026 | 18 | 10000 | 4500 | 38.13% | 63.56% | 3813.41 | 334.59 | 3.35% | 77.4 | 11.95 | 3 | 235 | 43 | ×7 (AVAAIUSDT) | 2 |
| all tune days | 79 | 10000 | 6000 | 100.65% | 38.22% | 10065.24 | 1027.92 | 10.28% | 75.7 | 9.86 | 4 | 977 | 91 | ×10 (1000000BOBUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 270.06 | -521.91 | 323, 10472.07 | 103, -6765.62 | 32.42 | -65.69 | 0.49 | 2581.35 (25.81%) | 1620.05 (16.20%) | AINUSDT |
| November 2026 | 267.67 | -845.79 | 235, 7911.87 | 81, -5366.48 | 33.67 | -66.25 | 0.51 | 2105.83 (21.06%) | 1551.02 (15.51%) | AKEUSDT |
| December 1–18 2026 | 435.88 | -267.42 | 182, 6464.35 | 53, -2650.94 | 35.52 | -50.02 | 0.71 | 2540.93 (25.41%) | 1583.46 (15.83%) | LYNUSDT |
| all tune days | 435.88 | -845.79 | 740, 24848.29 | 237, -14783.05 | 33.58 | -62.38 | 0.54 | 8525.15 (85.25%) | 6311.44 (63.11%) | LYNUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 908 | 3.74 | 29.68 | 2.64 | 3.84 | none | 0.00 | 0.60 | 0.20 | 50.0 | 35010 | 105.9 | 81.64 | 1 |
| November 2026 | 684 | 2.63 | 9.53 | 2.63 | 5.85 | none | 0.00 | 0.45 | 0.20 | 40.0 | 28628 | 88.9 | 74.43 | 3 |
| December 1–18 2026 | 456 | 4.17 | 10.03 | 2.19 | 1.03 | none | 0.00 | 0.45 | 0.20 | 35.0 | 42367 | 90.0 | 167.25 | 1 |
| all tune days | 2048 | 3.47 | 17.14 | 2.54 | 0.33 | none | 0.00 | 0.60 | 0.20 | 50.0 | 105048 | 95.8 | 98.29 | 3 |

Refusal counters, phase `500` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 5 (0.3 %) | 1 (0.1 %) | 7 (0.7 %) | 13 (0.3 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212957 | 11209680 | 6735489 | 28158126 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10052117 (98.4 %) | 11041530 (98.5 %) | 6649683 (98.7 %) | 27743330 (98.5 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 16798 (10.4 %) | 17029 (10.1 %) | 9869 (11.5 %) | 43696 (10.5 %) |
| · left armed — of all selector seconds | 144042 (1.4 %) | 151121 (1.3 %) | 75937 (1.1 %) | 371100 (1.3 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7518164 (73.6 %) | 8238220 (73.5 %) | 4861720 (72.2 %) | 20618104 (73.2 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7369554 (98.0 %) | 8084321 (98.1 %) | 4783575 (98.4 %) | 20237450 (98.2 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 15906 (10.7 %) | 16187 (10.5 %) | 9388 (12.0 %) | 41481 (10.9 %) |
| · left armed — of selector seconds that hold a print | 132704 (1.8 %) | 137712 (1.7 %) | 68757 (1.4 %) | 339173 (1.6 %) |
| rung-seconds with a print (the lines below) | 2606187 | 2719826 | 1359615 | 6685628 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 1050658 (40.3 %) | 1188268 (43.7 %) | 541464 (39.8 %) | 2780390 (41.6 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 30 (0.0 %) | 37 (0.0 %) | 45 (0.0 %) | 112 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1554584 (59.6 %) | 1530838 (56.3 %) | 817633 (60.1 %) | 3903055 (58.4 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 6 (0.0 %) | 4 (0.0 %) | 7 (0.0 %) | 17 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 909 (0.0 %) | 679 (0.0 %) | 466 (0.0 %) | 2054 (0.0 %) |
| fill attempts | 909 | 679 | 466 | 2054 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 1 (0.1 %) | 0 (0.0 %) | 5 (1.1 %) | 6 (0.3 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 908 (99.9 %) | 679 (100.0 %) | 461 (98.9 %) | 2048 (99.7 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 72 (7.9 %) | 40 (5.9 %) | 40 (8.7 %) | 152 (7.4 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 37.06 / 44.43 / 49.36; November 2026 21.05 / 29.22 / 34.18; December 1–18 2026 23.35 / 28.76 / 38.13; 

### `edge:18` — cell of stage edge (, base r2:60:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 19.86 · v2 mean score 38.58 · lowest block November 2026 (per-block m %/30 d: October 2026 43.72, November 2026 27.02, December 1–18 2026 51.61) · phases 4 · net per 1 000 $ mean open 106409 (guard 189319) · coins traded 84 · netted 3.7 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `500` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 6000 | 34.50% | 33.39% | 3450.05 | 1033.46 | 10.33% | 75.8 | 8.86 | 4 | 433 | 47 | ×10 (1000000BOBUSDT) | 7 |
| November 2026 | 30 | 10000 | 4500 | 25.49% | 25.49% | 2549.26 | 760.49 | 7.60% | 72.7 | 8.30 | 5 | 326 | 41 | ×7 (EVAAUSDT) | 6 |
| December 1–18 2026 | 18 | 10000 | 5000 | 38.00% | 63.34% | 3800.29 | 325.69 | 3.26% | 75.3 | 12.86 | 3 | 243 | 43 | ×7 (AVAAIUSDT) | 2 |
| all tune days | 79 | 10000 | 6000 | 98.00% | 37.21% | 9799.60 | 1033.46 | 10.33% | 74.7 | 9.66 | 5 | 1002 | 90 | ×10 (1000000BOBUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 273.34 | -469.14 | 328, 10503.49 | 105, -7053.44 | 32.02 | -67.18 | 0.48 | 2277.34 (22.77%) | 1426.99 (14.27%) | AINUSDT |
| November 2026 | 267.67 | -760.49 | 237, 8072.12 | 89, -5522.86 | 34.06 | -62.05 | 0.55 | 2087.50 (20.87%) | 1471.87 (14.72%) | AKEUSDT |
| December 1–18 2026 | 436.31 | -243.55 | 183, 6368.96 | 60, -2568.68 | 34.80 | -42.81 | 0.81 | 2384.61 (23.85%) | 1528.07 (15.28%) | LYNUSDT |
| all tune days | 436.31 | -760.49 | 748, 24944.58 | 254, -15144.98 | 33.35 | -59.63 | 0.56 | 8177.77 (81.78%) | 6128.33 (61.28%) | LYNUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 926 | 4.75 | 38.58 | 4.32 | 4.06 | none | 0.00 | 0.60 | 0.20 | 50.0 | 30804 | 112.0 | 74.52 | 1 |
| November 2026 | 694 | 3.03 | 16.73 | 3.75 | 11.63 | none | 0.00 | 0.45 | 0.20 | 35.0 | 27496 | 92.7 | 73.47 | 3 |
| December 1–18 2026 | 462 | 4.33 | 10.39 | 2.16 | 0.73 | none | 0.00 | 0.50 | 0.20 | 35.0 | 40038 | 94.9 | 164.51 | 1 |
| all tune days | 2082 | 4.08 | 21.96 | 3.65 | 1.31 | none | 0.00 | 0.60 | 0.20 | 50.0 | 97234 | 100.8 | 94.14 | 1 |

Refusal counters, phase `500` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 5 (0.3 %) | 1 (0.1 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212957 | 11209680 | 6735489 | 28158126 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10042993 (98.3 %) | 11031739 (98.4 %) | 6645129 (98.7 %) | 27719861 (98.4 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 18016 (10.6 %) | 18214 (10.2 %) | 10545 (11.7 %) | 46775 (10.7 %) |
| · left armed — of all selector seconds | 151948 (1.5 %) | 159727 (1.4 %) | 79815 (1.2 %) | 391490 (1.4 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7518164 (73.6 %) | 8238220 (73.5 %) | 4861720 (72.2 %) | 20618104 (73.2 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7361117 (97.9 %) | 8075375 (98.0 %) | 4779459 (98.3 %) | 20215951 (98.0 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 17071 (10.9 %) | 17307 (10.6 %) | 10016 (12.2 %) | 44394 (11.0 %) |
| · left armed — of selector seconds that hold a print | 139976 (1.9 %) | 145538 (1.8 %) | 72245 (1.5 %) | 357759 (1.7 %) |
| rung-seconds with a print (the lines below) | 2747203 | 2873537 | 1428077 | 7048817 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 1103698 (40.2 %) | 1254650 (43.7 %) | 568574 (39.8 %) | 2926922 (41.5 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 31 (0.0 %) | 38 (0.0 %) | 43 (0.0 %) | 112 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1642542 (59.8 %) | 1618155 (56.3 %) | 858982 (60.1 %) | 4119679 (58.4 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 5 (0.0 %) | 5 (0.0 %) | 6 (0.0 %) | 16 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 927 (0.0 %) | 689 (0.0 %) | 472 (0.0 %) | 2088 (0.0 %) |
| fill attempts | 927 | 689 | 472 | 2088 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 1 (0.1 %) | 0 (0.0 %) | 5 (1.1 %) | 6 (0.3 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 926 (99.9 %) | 689 (100.0 %) | 467 (98.9 %) | 2082 (99.7 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 99 (10.7 %) | 57 (8.3 %) | 48 (10.3 %) | 204 (9.8 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 34.50 / 45.18 / 52.26; November 2026 20.44 / 27.02 / 34.76; December 1–18 2026 25.97 / 30.96 / 38.00; 

### `edge:19` — cell of stage edge (, base r2:90:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=952.3809523809523;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 9.52 · v2 mean score 24.17 · lowest block December 1–18 2026 (per-block m %/30 d: October 2026 38.76, November 2026 22.26, December 1–18 2026 20.06) · phases 4 · net per 1 000 $ mean open 37892 (guard 189319) · coins traded 85 · netted 5.2 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4500 | 39.43% | 38.16% | 3943.37 | 1222.06 | 12.22% | 74.0 | 8.68 | 4 | 339 | 45 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 29.67% | 29.67% | 2966.61 | 567.94 | 5.68% | 67.5 | 7.77 | 5 | 302 | 39 | ×9 (EVAAUSDT) | 9 |
| December 1–18 2026 | 18 | 10000 | 5000 | 5.95% | 9.92% | 595.48 | 949.19 | 9.49% | 70.8 | 2.95 | 4 | 212 | 40 | ×8 (ICNTUSDT) | 10 |
| all tune days | 79 | 10000 | 5000 | 75.05% | 28.50% | 7505.46 | 1222.06 | 12.22% | 70.9 | 7.21 | 5 | 853 | 87 | ×9 (EVAAUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 358.02 | -1006.50 | 251, 9624.77 | 88, -5681.40 | 38.35 | -64.56 | 0.59 | 2771.17 (27.71%) | 1150.65 (11.51%) | AINUSDT |
| November 2026 | 344.24 | -475.59 | 204, 7236.80 | 98, -4270.19 | 35.47 | -43.57 | 0.81 | 2033.40 (20.33%) | 1100.85 (11.01%) | EVAAUSDT |
| December 1–18 2026 | 193.73 | -398.42 | 150, 4323.44 | 62, -3727.96 | 28.82 | -60.13 | 0.48 | -186.46 (-1.86%) | -721.65 (-7.22%) | POWERUSDT |
| all tune days | 358.02 | -1006.50 | 605, 21185.01 | 248, -13679.55 | 35.02 | -55.16 | 0.63 | 6128.41 (61.28%) | 3786.78 (37.87%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 719 | 20.86 | 108.02 | 6.95 | 5.00 | none | 0.00 | 0.45 | 0.25 | 40.0 | 20098 | 196.2 | 109.69 | 3 |
| November 2026 | 611 | 26.35 | 98.78 | 4.91 | 0.69 | none | 0.00 | 0.45 | 0.25 | 45.0 | 14881 | 199.4 | 97.11 | 5 |
| December 1–18 2026 | 411 | 25.30 | 522.35 | 3.41 | 32.15 | none | 0.00 | 0.50 | 0.30 | 40.0 | 2676 | 222.5 | 28.98 | 3 |
| all tune days | 1741 | 23.84 | 137.24 | 5.40 | 5.45 | none | 0.00 | 0.50 | 0.30 | 45.0 | 36899 | 203.4 | 86.22 | 3 |

Refusal counters, phase `250` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 5 (0.3 %) | 1 (0.1 %) | 9 (0.9 %) | 15 (0.4 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212957 | 11209680 | 6735490 | 28158127 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10067539 (98.6 %) | 11058647 (98.7 %) | 6657753 (98.8 %) | 27783939 (98.7 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 14915 (10.3 %) | 14955 (9.9 %) | 8788 (11.3 %) | 38658 (10.3 %) |
| · left armed — of all selector seconds | 130503 (1.3 %) | 136078 (1.2 %) | 68949 (1.0 %) | 335530 (1.2 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7510116 (73.5 %) | 8236365 (73.5 %) | 4861784 (72.2 %) | 20608265 (73.2 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7375809 (98.2 %) | 8098005 (98.3 %) | 4790703 (98.5 %) | 20264517 (98.3 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 14108 (10.5 %) | 14204 (10.3 %) | 8372 (11.8 %) | 36684 (10.7 %) |
| · left armed — of selector seconds that hold a print | 120199 (1.6 %) | 124156 (1.5 %) | 62709 (1.3 %) | 307064 (1.5 %) |
| rung-seconds with a print (the lines below) | 2351273 | 2445383 | 1238302 | 6034958 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 887215 (37.7 %) | 1004997 (41.1 %) | 463215 (37.4 %) | 2355427 (39.0 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 23 (0.0 %) | 37 (0.0 %) | 44 (0.0 %) | 104 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1463313 (62.2 %) | 1439737 (58.9 %) | 774613 (62.6 %) | 3677663 (60.9 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 3 (0.0 %) | 6 (0.0 %) | 10 (0.0 %) | 19 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 719 (0.0 %) | 606 (0.0 %) | 420 (0.0 %) | 1745 (0.0 %) |
| fill attempts | 719 | 606 | 420 | 1745 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 4 (1.0 %) | 4 (0.2 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 719 (100.0 %) | 606 (100.0 %) | 416 (99.0 %) | 1741 (99.8 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 293 (40.8 %) | 263 (43.4 %) | 163 (39.2 %) | 719 (41.3 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 39.43 / 40.05 / 41.79; November 2026 12.32 / 22.26 / 29.67; December 1–18 2026 5.95 / 12.03 / 24.71; 

### `edge:20` — cell of stage edge (, base r2:90:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=952.3809523809523;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 13.29 · v2 mean score 24.98 · lowest block November 2026 (per-block m %/30 d: October 2026 40.57, November 2026 20.41, December 1–18 2026 21.27) · phases 4 · net per 1 000 $ mean open 35911 (guard 189319) · coins traded 84 · netted 6.7 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 45.50% | 44.03% | 4550.12 | 1118.99 | 11.19% | 75.1 | 10.37 | 5 | 358 | 47 | ×8 (QUSDT) | 9 |
| November 2026 | 30 | 10000 | 6000 | 12.33% | 12.33% | 1232.57 | 1953.46 | 19.53% | 66.5 | 2.75 | 5 | 319 | 39 | ×8 (AKEUSDT) | 27 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.35% | 25.58% | 1534.65 | 732.98 | 7.33% | 69.0 | 5.49 | 6 | 213 | 40 | ×7 (PORTALUSDT) | 12 |
| all tune days | 79 | 10000 | 6000 | 73.17% | 27.79% | 7317.34 | 1953.46 | 19.53% | 70.6 | 6.27 | 6 | 890 | 85 | ×8 (QUSDT) | 27 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 482.01 | -786.14 | 269, 9896.30 | 89, -5346.18 | 36.79 | -60.07 | 0.61 | 3388.22 (33.88%) | 1930.38 (19.30%) | AINUSDT |
| November 2026 | 331.76 | -512.15 | 212, 7755.35 | 107, -6522.78 | 36.58 | -60.96 | 0.60 | 428.74 (4.29%) | -277.81 (-2.78%) | EVAAUSDT |
| December 1–18 2026 | 361.00 | -516.01 | 147, 5265.15 | 66, -3730.50 | 35.82 | -56.52 | 0.63 | 525.23 (5.25%) | -398.84 (-3.99%) | POWERUSDT |
| all tune days | 482.01 | -786.14 | 628, 22916.80 | 262, -15599.46 | 36.49 | -59.54 | 0.61 | 5957.28 (59.57%) | 4050.78 (40.51%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 758 | 24.93 | 81.56 | 10.82 | 5.85 | none | 0.00 | 0.40 | 0.25 | 40.0 | 20443 | 222.6 | 120.06 | 6 |
| November 2026 | 633 | 29.38 | 417.65 | 3.48 | 7.06 | none | 0.00 | 0.60 | 0.25 | 40.0 | 6213 | 198.4 | 38.94 | 21 |
| December 1–18 2026 | 407 | 26.04 | 174.39 | 4.91 | 34.76 | none | 0.00 | 0.50 | 0.30 | 35.0 | 6841 | 224.3 | 75.41 | 9 |
| all tune days | 1798 | 26.75 | 157.64 | 6.90 | 9.74 | none | 0.00 | 0.60 | 0.30 | 40.0 | 34226 | 213.8 | 81.39 | 21 |

Refusal counters, phase `750` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 4 (0.3 %) | 1 (0.1 %) | 8 (0.8 %) | 13 (0.3 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212956 | 11209680 | 6735488 | 28158124 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10052149 (98.4 %) | 11041266 (98.5 %) | 6649696 (98.7 %) | 27743111 (98.5 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 16981 (10.6 %) | 17058 (10.1 %) | 9953 (11.6 %) | 43992 (10.6 %) |
| · left armed — of all selector seconds | 143826 (1.4 %) | 151356 (1.4 %) | 75839 (1.1 %) | 371021 (1.3 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7507122 (73.5 %) | 8229856 (73.4 %) | 4857885 (72.1 %) | 20594863 (73.1 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7358913 (98.0 %) | 8075950 (98.1 %) | 4779602 (98.4 %) | 20214465 (98.2 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 16020 (10.8 %) | 16227 (10.5 %) | 9483 (12.1 %) | 41730 (11.0 %) |
| · left armed — of selector seconds that hold a print | 132189 (1.8 %) | 137679 (1.7 %) | 68800 (1.4 %) | 338668 (1.6 %) |
| rung-seconds with a print (the lines below) | 2584989 | 2707871 | 1352379 | 6645239 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 976904 (37.8 %) | 1120315 (41.4 %) | 507956 (37.6 %) | 2605175 (39.2 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 14 (0.0 %) | 40 (0.0 %) | 34 (0.0 %) | 88 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1607310 (62.2 %) | 1586882 (58.6 %) | 843969 (62.4 %) | 4038161 (60.8 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 3 (0.0 %) | 4 (0.0 %) | 7 (0.0 %) | 14 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 758 (0.0 %) | 630 (0.0 %) | 413 (0.0 %) | 1801 (0.0 %) |
| fill attempts | 758 | 630 | 413 | 1801 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 3 (0.7 %) | 3 (0.2 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 758 (100.0 %) | 630 (100.0 %) | 410 (99.3 %) | 1798 (99.8 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 355 (46.8 %) | 298 (47.3 %) | 188 (45.9 %) | 841 (46.8 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 37.14 / 41.92 / 45.50; November 2026 12.33 / 20.41 / 26.67; December 1–18 2026 9.15 / 12.76 / 21.61; 

### `edge:21` — cell of stage edge (, base r2:90:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=952.3809523809523;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 11.85 · v2 mean score 27.35 · lowest block November 2026 (per-block m %/30 d: October 2026 43.26, November 2026 17.45, December 1–18 2026 24.86) · phases 4 · net per 1 000 $ mean open 36950 (guard 189319) · coins traded 84 · netted 7.9 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `500` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 5500 | 44.76% | 43.31% | 4475.61 | 1032.04 | 10.32% | 72.8 | 9.72 | 3 | 382 | 46 | ×10 (1000000BOBUSDT) | 6 |
| November 2026 | 30 | 10000 | 5000 | 9.71% | 9.71% | 970.86 | 1945.44 | 19.45% | 65.1 | 2.23 | 5 | 315 | 41 | ×7 (EVAAUSDT) | 29 |
| December 1–18 2026 | 18 | 10000 | 5500 | 20.26% | 33.76% | 2025.68 | 857.33 | 8.57% | 72.0 | 13.82 | 4 | 232 | 41 | ×8 (ICNTUSDT) | 4 |
| all tune days | 79 | 10000 | 5500 | 74.72% | 28.38% | 7472.16 | 1945.44 | 19.45% | 70.0 | 6.97 | 5 | 929 | 88 | ×10 (1000000BOBUSDT) | 29 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 293.37 | -870.37 | 278, 10646.33 | 104, -6170.72 | 38.30 | -59.33 | 0.65 | 3188.50 (31.88%) | 2009.02 (20.09%) | AINUSDT |
| November 2026 | 276.49 | -910.08 | 205, 7789.03 | 110, -6818.17 | 38.00 | -61.98 | 0.61 | 539.37 (5.39%) | 34.43 (0.34%) | EVAAUSDT |
| December 1–18 2026 | 293.91 | -714.81 | 167, 5469.86 | 65, -3444.18 | 32.75 | -52.99 | 0.62 | 1524.40 (15.24%) | 776.82 (7.77%) | POWERUSDT |
| all tune days | 293.91 | -910.08 | 650, 23905.22 | 279, -16433.07 | 36.78 | -58.90 | 0.62 | 6391.12 (63.91%) | 4841.67 (48.42%) | BULLAUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 812 | 25.00 | 88.18 | 10.59 | 1.05 | none | 0.00 | 0.55 | 0.25 | 50.0 | 19430 | 230.3 | 110.24 | 5 |
| November 2026 | 635 | 28.35 | 496.35 | 6.30 | 30.17 | none | 0.00 | 0.50 | 0.25 | 35.0 | 4855 | 200.0 | 30.58 | 23 |
| December 1–18 2026 | 437 | 27.92 | 121.68 | 6.41 | 25.79 | none | 0.00 | 0.55 | 0.30 | 40.0 | 8983 | 225.5 | 92.71 | 1 |
| all tune days | 1884 | 26.80 | 150.29 | 8.17 | 3.70 | none | 0.00 | 0.55 | 0.30 | 50.0 | 34322 | 217.7 | 79.32 | 23 |

Refusal counters, phase `500` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 5 (0.3 %) | 1 (0.1 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212957 | 11209680 | 6735489 | 28158126 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10042993 (98.3 %) | 11031739 (98.4 %) | 6645129 (98.7 %) | 27719861 (98.4 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 18016 (10.6 %) | 18214 (10.2 %) | 10545 (11.7 %) | 46775 (10.7 %) |
| · left armed — of all selector seconds | 151948 (1.5 %) | 159727 (1.4 %) | 79815 (1.2 %) | 391490 (1.4 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7518164 (73.6 %) | 8238220 (73.5 %) | 4861720 (72.2 %) | 20618104 (73.2 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7361117 (97.9 %) | 8075375 (98.0 %) | 4779459 (98.3 %) | 20215951 (98.0 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 17071 (10.9 %) | 17307 (10.6 %) | 10016 (12.2 %) | 44394 (11.0 %) |
| · left armed — of selector seconds that hold a print | 139976 (1.9 %) | 145538 (1.8 %) | 72245 (1.5 %) | 357759 (1.7 %) |
| rung-seconds with a print (the lines below) | 2730882 | 2863440 | 1422284 | 7016606 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 1029442 (37.7 %) | 1180864 (41.2 %) | 531959 (37.4 %) | 2742265 (39.1 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 29 (0.0 %) | 34 (0.0 %) | 32 (0.0 %) | 95 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1700593 (62.3 %) | 1681905 (58.7 %) | 889835 (62.6 %) | 4272333 (60.9 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 6 (0.0 %) | 7 (0.0 %) | 13 (0.0 %) | 26 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 812 (0.0 %) | 630 (0.0 %) | 445 (0.0 %) | 1887 (0.0 %) |
| fill attempts | 812 | 630 | 445 | 1887 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 3 (0.7 %) | 3 (0.2 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 812 (100.0 %) | 630 (100.0 %) | 442 (99.3 %) | 1884 (99.8 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 391 (48.2 %) | 304 (48.3 %) | 214 (48.4 %) | 909 (48.2 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 39.76 / 44.70 / 53.08; November 2026 9.71 / 17.45 / 22.77; December 1–18 2026 10.54 / 14.91 / 20.26; 

### `edge:22` — cell of stage edge (, base r2:90:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=476.19047619047615;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 10.47 · v2 mean score 35.62 · lowest block November 2026 (per-block m %/30 d: October 2026 54.33, November 2026 27.58, December 1–18 2026 36.97) · phases 4 · net per 1 000 $ mean open 83904 (guard 189319) · coins traded 85 · netted 3.2 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4500 | 63.30% | 61.26% | 6330.02 | 509.46 | 5.09% | 79.3 | 21.66 | 5 | 363 | 46 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4000 | 31.50% | 31.50% | 3150.21 | 520.08 | 5.20% | 73.3 | 10.68 | 5 | 318 | 39 | ×8 (AKEUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 12.30% | 20.50% | 1229.71 | 985.50 | 9.86% | 70.7 | 5.37 | 5 | 188 | 42 | ×10 (POWERUSDT) | 11 |
| all tune days | 79 | 10000 | 5000 | 107.10% | 40.67% | 10709.94 | 985.50 | 9.86% | 75.3 | 12.68 | 5 | 869 | 85 | ×10 (POWERUSDT) | 11 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 251.90 | -444.31 | 288, 10074.44 | 75, -3744.43 | 34.98 | -49.93 | 0.70 | 4819.29 (48.19%) | 2615.23 (26.15%) | AGTUSDT |
| November 2026 | 283.16 | -271.12 | 233, 6842.62 | 85, -3692.41 | 29.37 | -43.44 | 0.68 | 2381.62 (23.82%) | 1277.91 (12.78%) | PORTALUSDT |
| December 1–18 2026 | 345.45 | -478.73 | 133, 4211.54 | 55, -2981.82 | 31.67 | -54.21 | 0.58 | 774.02 (7.74%) | 36.58 (0.37%) | POWERUSDT |
| all tune days | 345.45 | -478.73 | 654, 21128.60 | 215, -10418.66 | 32.31 | -48.46 | 0.67 | 9125.98 (91.26%) | 6484.57 (64.85%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 738 | 7.86 | 23.76 | 3.25 | 2.95 | none | 0.00 | 0.45 | 0.20 | 40.0 | 50740 | 124.8 | 171.55 | 2 |
| November 2026 | 602 | 13.95 | 46.72 | 1.33 | 0.34 | none | 0.00 | 0.40 | 0.20 | 40.0 | 24215 | 130.1 | 104.66 | 1 |
| December 1–18 2026 | 378 | 11.64 | 133.30 | 3.70 | 1.27 | none | 0.00 | 0.50 | 0.20 | 50.0 | 9684 | 127.0 | 65.06 | 5 |
| all tune days | 1718 | 10.83 | 43.09 | 2.68 | 1.70 | none | 0.00 | 0.50 | 0.20 | 50.0 | 84138 | 127.3 | 124.68 | 5 |

Refusal counters, phase `0` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 3 (0.2 %) | 0 (0.0 %) | 3 (0.3 %) | 6 (0.1 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 8 (0.5 %) | 2 (0.1 %) | 11 (1.1 %) | 21 (0.5 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10214358 | 11211216 | 6736404 | 28161978 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10068857 (98.6 %) | 11059958 (98.7 %) | 6658232 (98.8 %) | 27787047 (98.7 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 15041 (10.3 %) | 14991 (9.9 %) | 8922 (11.4 %) | 38954 (10.4 %) |
| · left armed — of all selector seconds | 130460 (1.3 %) | 136267 (1.2 %) | 69250 (1.0 %) | 335977 (1.2 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7501919 (73.4 %) | 8228016 (73.4 %) | 4853113 (72.0 %) | 20583048 (73.1 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7367605 (98.2 %) | 8089571 (98.3 %) | 4781748 (98.5 %) | 20238924 (98.3 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 14198 (10.6 %) | 14233 (10.3 %) | 8489 (11.9 %) | 36920 (10.7 %) |
| · left armed — of selector seconds that hold a print | 120116 (1.6 %) | 124212 (1.5 %) | 62876 (1.3 %) | 307204 (1.5 %) |
| rung-seconds with a print (the lines below) | 2363203 | 2451985 | 1243839 | 6059027 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 891672 (37.7 %) | 1005245 (41.0 %) | 464823 (37.4 %) | 2361740 (39.0 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 27 (0.0 %) | 31 (0.0 %) | 33 (0.0 %) | 91 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1470755 (62.2 %) | 1446102 (59.0 %) | 778597 (62.6 %) | 3695454 (61.0 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 9 (0.0 %) | 5 (0.0 %) | 4 (0.0 %) | 18 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 740 (0.0 %) | 602 (0.0 %) | 382 (0.0 %) | 1724 (0.0 %) |
| fill attempts | 740 | 602 | 382 | 1724 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 4 (1.0 %) | 4 (0.2 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 740 (100.0 %) | 602 (100.0 %) | 378 (99.0 %) | 1720 (99.8 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 124 (16.8 %) | 140 (23.3 %) | 70 (18.5 %) | 334 (19.4 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 53.63 / 56.14 / 63.30; November 2026 12.28 / 27.58 / 36.82; December 1–18 2026 12.30 / 22.18 / 28.99; 

### `edge:23` — cell of stage edge (, base r2:90:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=476.19047619047615;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 15.63 · v2 mean score 32.85 · lowest block November 2026 (per-block m %/30 d: October 2026 46.27, November 2026 26.19, December 1–18 2026 39.99) · phases 4 · net per 1 000 $ mean open 67841 (guard 189319) · coins traded 84 · netted 5.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 55.25% | 53.47% | 5525.02 | 1298.56 | 12.99% | 77.8 | 11.76 | 3 | 378 | 47 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 5000 | 14.50% | 14.50% | 1449.85 | 1368.06 | 13.68% | 69.1 | 4.30 | 5 | 317 | 39 | ×8 (AKEUSDT) | 19 |
| December 1–18 2026 | 18 | 10000 | 5000 | 26.01% | 43.34% | 2600.57 | 516.01 | 5.16% | 75.0 | 12.59 | 5 | 212 | 40 | ×7 (AVAAIUSDT) | 3 |
| all tune days | 79 | 10000 | 5000 | 95.75% | 36.36% | 9575.44 | 1368.06 | 13.68% | 74.1 | 9.20 | 5 | 907 | 85 | ×8 (QUSDT) | 19 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 300.50 | -786.14 | 294, 9983.79 | 84, -4458.77 | 33.96 | -53.08 | 0.64 | 4338.46 (43.38%) | 2188.71 (21.89%) | AINUSDT |
| November 2026 | 352.45 | -512.15 | 219, 7554.84 | 98, -6104.99 | 34.50 | -62.30 | 0.55 | 810.37 (8.10%) | -3.78 (-0.04%) | EVAAUSDT |
| December 1–18 2026 | 273.92 | -516.01 | 159, 5247.52 | 53, -2646.95 | 33.00 | -49.94 | 0.66 | 1690.93 (16.91%) | 970.58 (9.71%) | POWERUSDT |
| all tune days | 352.45 | -786.14 | 672, 22786.14 | 235, -13210.70 | 33.91 | -56.22 | 0.60 | 8018.85 (80.19%) | 5917.90 (59.18%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 790 | 9.37 | 42.41 | 7.85 | 2.62 | none | 0.00 | 0.40 | 0.20 | 40.0 | 37468 | 147.5 | 139.87 | 4 |
| November 2026 | 632 | 17.56 | 232.36 | 3.48 | 10.31 | none | 0.00 | 0.50 | 0.20 | 40.0 | 9836 | 147.4 | 45.88 | 7 |
| December 1–18 2026 | 410 | 9.27 | 48.54 | 1.46 | 3.02 | none | 0.00 | 0.50 | 0.20 | 35.0 | 18611 | 139.7 | 126.86 | 2 |
| all tune days | 1832 | 12.17 | 72.83 | 4.91 | 0.87 | none | 0.00 | 0.50 | 0.20 | 40.0 | 65731 | 145.7 | 104.54 | 4 |

Refusal counters, phase `750` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 4 (0.3 %) | 1 (0.1 %) | 8 (0.8 %) | 13 (0.3 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212956 | 11209680 | 6735488 | 28158124 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10052149 (98.4 %) | 11041266 (98.5 %) | 6649696 (98.7 %) | 27743111 (98.5 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 16981 (10.6 %) | 17058 (10.1 %) | 9953 (11.6 %) | 43992 (10.6 %) |
| · left armed — of all selector seconds | 143826 (1.4 %) | 151356 (1.4 %) | 75839 (1.1 %) | 371021 (1.3 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7507122 (73.5 %) | 8229856 (73.4 %) | 4857885 (72.1 %) | 20594863 (73.1 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7358913 (98.0 %) | 8075950 (98.1 %) | 4779602 (98.4 %) | 20214465 (98.2 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 16020 (10.8 %) | 16227 (10.5 %) | 9483 (12.1 %) | 41730 (11.0 %) |
| · left armed — of selector seconds that hold a print | 132189 (1.8 %) | 137679 (1.7 %) | 68800 (1.4 %) | 338668 (1.6 %) |
| rung-seconds with a print (the lines below) | 2593257 | 2712868 | 1359468 | 6665593 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 980057 (37.8 %) | 1122223 (41.4 %) | 509910 (37.5 %) | 2612190 (39.2 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 15 (0.0 %) | 41 (0.0 %) | 34 (0.0 %) | 90 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1612389 (62.2 %) | 1589966 (58.6 %) | 849108 (62.5 %) | 4051463 (60.8 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 6 (0.0 %) | 6 (0.0 %) | 3 (0.0 %) | 15 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 790 (0.0 %) | 632 (0.0 %) | 413 (0.0 %) | 1835 (0.0 %) |
| fill attempts | 790 | 632 | 413 | 1835 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 3 (0.7 %) | 3 (0.2 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 790 (100.0 %) | 632 (100.0 %) | 410 (99.3 %) | 1832 (99.8 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 167 (21.1 %) | 187 (29.6 %) | 80 (19.5 %) | 434 (23.7 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 42.70 / 47.81 / 55.25; November 2026 14.50 / 26.19 / 32.98; December 1–18 2026 14.63 / 24.00 / 31.97; 

### `edge:24` — cell of stage edge (, base r2:90:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=476.19047619047615;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 18.06 · v2 mean score 35.99 · lowest block November 2026 (per-block m %/30 d: October 2026 51.48, November 2026 23.45, December 1–18 2026 38.54) · phases 4 · net per 1 000 $ mean open 69590 (guard 189319) · coins traded 84 · netted 6.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 5500 | 47.43% | 45.90% | 4743.08 | 1319.85 | 13.20% | 79.4 | 10.93 | 2 | 354 | 46 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 32.28% | 32.28% | 3227.74 | 683.43 | 6.83% | 70.1 | 10.31 | 4 | 318 | 40 | ×8 (AKEUSDT) | 9 |
| December 1–18 2026 | 18 | 10000 | 5000 | 22.28% | 37.13% | 2227.80 | 450.51 | 4.51% | 74.6 | 10.06 | 3 | 213 | 41 | ×8 (ICNTUSDT) | 4 |
| all tune days | 79 | 10000 | 5500 | 101.99% | 38.73% | 10198.62 | 1319.85 | 13.20% | 74.9 | 10.55 | 4 | 885 | 87 | ×8 (QUSDT) | 9 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 279.56 | -1006.50 | 281, 10248.66 | 73, -5505.57 | 36.47 | -75.42 | 0.48 | 3027.99 (30.28%) | 1283.96 (12.84%) | AINUSDT |
| November 2026 | 337.81 | -382.50 | 223, 7187.62 | 95, -3959.89 | 32.23 | -41.68 | 0.77 | 2461.36 (24.61%) | 1443.12 (14.43%) | PORTALUSDT |
| December 1–18 2026 | 302.72 | -307.29 | 159, 5355.26 | 54, -3127.45 | 33.68 | -57.92 | 0.58 | 1576.90 (15.77%) | 753.09 (7.53%) | LYNUSDT |
| all tune days | 337.81 | -1006.50 | 663, 22791.54 | 222, -12592.91 | 34.38 | -56.72 | 0.61 | 8293.39 (82.93%) | 6111.38 (61.11%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 774 | 10.47 | 74.78 | 8.53 | 6.29 | none | 0.00 | 0.55 | 0.20 | 40.0 | 33077 | 143.4 | 122.56 | 3 |
| November 2026 | 642 | 15.73 | 65.37 | 4.67 | 4.23 | none | 0.00 | 0.40 | 0.25 | 40.0 | 21689 | 148.8 | 100.55 | 5 |
| December 1–18 2026 | 407 | 12.29 | 84.66 | 3.44 | 5.47 | none | 0.00 | 0.50 | 0.25 | 40.0 | 14633 | 152.2 | 109.47 | 1 |
| all tune days | 1823 | 12.73 | 73.96 | 6.03 | 2.78 | none | 0.00 | 0.55 | 0.25 | 40.0 | 69157 | 147.5 | 111.89 | 3 |

Refusal counters, phase `250` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 5 (0.3 %) | 1 (0.1 %) | 7 (0.7 %) | 13 (0.3 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212957 | 11209680 | 6735490 | 28158127 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10042688 (98.3 %) | 11031667 (98.4 %) | 6645073 (98.7 %) | 27719428 (98.4 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 18104 (10.6 %) | 18273 (10.3 %) | 10553 (11.7 %) | 46930 (10.7 %) |
| · left armed — of all selector seconds | 152165 (1.5 %) | 159740 (1.4 %) | 79864 (1.2 %) | 391769 (1.4 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7510116 (73.5 %) | 8236365 (73.5 %) | 4861784 (72.2 %) | 20608265 (73.2 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7352959 (97.9 %) | 8073610 (98.0 %) | 4779273 (98.3 %) | 20205842 (98.0 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 17101 (10.9 %) | 17294 (10.6 %) | 10026 (12.2 %) | 44421 (11.0 %) |
| · left armed — of selector seconds that hold a print | 140056 (1.9 %) | 145461 (1.8 %) | 72485 (1.5 %) | 358002 (1.7 %) |
| rung-seconds with a print (the lines below) | 2744736 | 2868858 | 1432694 | 7046288 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 1031871 (37.6 %) | 1180096 (41.1 %) | 536607 (37.5 %) | 2748574 (39.0 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 21 (0.0 %) | 40 (0.0 %) | 36 (0.0 %) | 97 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1712062 (62.4 %) | 1688069 (58.8 %) | 895636 (62.5 %) | 4295767 (61.0 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 8 (0.0 %) | 11 (0.0 %) | 3 (0.0 %) | 22 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 774 (0.0 %) | 642 (0.0 %) | 412 (0.0 %) | 1828 (0.0 %) |
| fill attempts | 774 | 642 | 412 | 1828 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 5 (1.2 %) | 5 (0.3 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 774 (100.0 %) | 642 (100.0 %) | 407 (98.8 %) | 1823 (99.7 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 184 (23.8 %) | 189 (29.4 %) | 86 (21.1 %) | 459 (25.2 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 47.43 / 53.20 / 60.88; November 2026 21.51 / 23.45 / 32.28; December 1–18 2026 17.92 / 23.13 / 30.84; 

### `edge:25` — cell of stage edge (, base r2:90:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 27.27 · v2 mean score 32.91 · lowest block November 2026 (per-block m %/30 d: October 2026 37.40, November 2026 30.88, December 1–18 2026 40.11) · phases 4 · net per 1 000 $ mean open 122569 (guard 189319) · coins traded 85 · netted 1.1 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4500 | 36.40% | 35.23% | 3640.47 | 797.59 | 7.98% | 75.6 | 10.66 | 3 | 348 | 45 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 31.83% | 31.83% | 3183.29 | 610.80 | 6.11% | 76.7 | 10.09 | 4 | 313 | 39 | ×9 (EVAAUSDT) | 11 |
| December 1–18 2026 | 18 | 10000 | 5000 | 24.70% | 41.17% | 2470.00 | 467.54 | 4.68% | 74.3 | 8.90 | 6 | 206 | 40 | ×7 (AVAAIUSDT) | 5 |
| all tune days | 79 | 10000 | 5000 | 92.94% | 35.29% | 9293.76 | 797.59 | 7.98% | 75.7 | 9.94 | 6 | 867 | 87 | ×9 (EVAAUSDT) | 11 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 208.50 | -551.12 | 263, 8766.93 | 85, -5126.47 | 33.33 | -60.31 | 0.55 | 2607.40 (26.07%) | 1276.30 (12.76%) | AINUSDT |
| November 2026 | 282.71 | -457.91 | 240, 6906.39 | 73, -3723.10 | 28.78 | -51.00 | 0.56 | 2546.58 (25.47%) | 1529.13 (15.29%) | BULLAUSDT |
| December 1–18 2026 | 488.25 | -261.52 | 153, 4969.14 | 53, -2499.14 | 32.48 | -47.15 | 0.69 | 1504.77 (15.05%) | 395.31 (3.95%) | LYNUSDT |
| all tune days | 488.25 | -551.12 | 656, 20642.46 | 211, -11348.70 | 31.47 | -53.79 | 0.59 | 8087.82 (80.88%) | 5979.72 (59.80%) | LYNUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 743 | 4.44 | 28.66 | 1.62 | 5.05 | none | 0.00 | 0.45 | 0.20 | 40.0 | 45430 | 80.1 | 97.99 | 2 |
| November 2026 | 633 | 2.53 | 6.24 | 1.26 | 2.72 | none | 0.00 | 0.45 | 0.20 | 45.0 | 42236 | 75.4 | 100.58 | 2 |
| December 1–18 2026 | 396 | 2.53 | 12.54 | 1.52 | 1.15 | none | 0.00 | 0.50 | 0.20 | 35.0 | 30319 | 81.5 | 124.75 | 2 |
| all tune days | 1772 | 3.33 | 16.70 | 1.47 | 3.22 | none | 0.00 | 0.50 | 0.20 | 45.0 | 118199 | 78.6 | 104.90 | 2 |

Refusal counters, phase `250` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 5 (0.3 %) | 1 (0.1 %) | 9 (0.9 %) | 15 (0.4 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212957 | 11209680 | 6735490 | 28158127 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10067539 (98.6 %) | 11058647 (98.7 %) | 6657753 (98.8 %) | 27783939 (98.7 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 14915 (10.3 %) | 14955 (9.9 %) | 8788 (11.3 %) | 38658 (10.3 %) |
| · left armed — of all selector seconds | 130503 (1.3 %) | 136078 (1.2 %) | 68949 (1.0 %) | 335530 (1.2 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7510116 (73.5 %) | 8236365 (73.5 %) | 4861784 (72.2 %) | 20608265 (73.2 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7375809 (98.2 %) | 8098005 (98.3 %) | 4790703 (98.5 %) | 20264517 (98.3 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 14108 (10.5 %) | 14204 (10.3 %) | 8372 (11.8 %) | 36684 (10.7 %) |
| · left armed — of selector seconds that hold a print | 120199 (1.6 %) | 124156 (1.5 %) | 62709 (1.3 %) | 307064 (1.5 %) |
| rung-seconds with a print (the lines below) | 2364703 | 2456105 | 1241765 | 6062573 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 892236 (37.7 %) | 1009501 (41.1 %) | 464878 (37.4 %) | 2366615 (39.0 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 22 (0.0 %) | 38 (0.0 %) | 44 (0.0 %) | 104 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1471700 (62.2 %) | 1445937 (58.9 %) | 776435 (62.5 %) | 3694072 (60.9 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 2 (0.0 %) | 1 (0.0 %) | 2 (0.0 %) | 5 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 743 (0.0 %) | 628 (0.0 %) | 406 (0.0 %) | 1777 (0.0 %) |
| fill attempts | 743 | 628 | 406 | 1777 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 5 (1.2 %) | 5 (0.3 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 743 (100.0 %) | 628 (100.0 %) | 401 (98.8 %) | 1772 (99.7 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 55 (7.4 %) | 30 (4.8 %) | 17 (4.2 %) | 102 (5.8 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 36.40 / 38.65 / 49.85; November 2026 24.67 / 30.88 / 31.89; December 1–18 2026 19.97 / 24.06 / 34.79; 

### `edge:26` — cell of stage edge (, base r2:90:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 30.48 · v2 mean score 34.54 · lowest block November 2026 (per-block m %/30 d: October 2026 37.20, November 2026 31.85, December 1–18 2026 42.40) · phases 4 · net per 1 000 $ mean open 119091 (guard 189319) · coins traded 84 · netted 1.9 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4500 | 37.64% | 36.42% | 3763.77 | 854.22 | 8.54% | 76.2 | 10.94 | 3 | 361 | 46 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 4500 | 32.52% | 32.52% | 3251.75 | 595.17 | 5.95% | 76.1 | 10.41 | 4 | 309 | 39 | ×9 (EVAAUSDT) | 8 |
| December 1–18 2026 | 18 | 10000 | 5000 | 26.91% | 44.86% | 2691.33 | 505.43 | 5.05% | 76.3 | 8.79 | 6 | 215 | 40 | ×7 (AVAAIUSDT) | 7 |
| all tune days | 79 | 10000 | 5000 | 97.07% | 36.86% | 9706.86 | 854.22 | 8.54% | 76.2 | 9.98 | 6 | 885 | 88 | ×9 (EVAAUSDT) | 8 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 224.09 | -520.33 | 275, 9145.31 | 86, -5381.54 | 33.26 | -62.58 | 0.53 | 2439.84 (24.40%) | 1043.83 (10.44%) | AINUSDT |
| November 2026 | 284.55 | -439.86 | 235, 6938.72 | 74, -3686.97 | 29.53 | -49.82 | 0.59 | 2603.16 (26.03%) | 1728.18 (17.28%) | PORTALUSDT |
| December 1–18 2026 | 489.12 | -266.66 | 164, 5303.16 | 51, -2611.83 | 32.34 | -51.21 | 0.63 | 1638.54 (16.39%) | 484.90 (4.85%) | LYNUSDT |
| all tune days | 489.12 | -520.33 | 674, 21387.20 | 211, -11680.34 | 31.73 | -55.36 | 0.57 | 8247.26 (82.47%) | 5988.41 (59.88%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 778 | 4.88 | 31.11 | 3.34 | 6.57 | none | 0.00 | 0.45 | 0.20 | 40.0 | 43577 | 86.4 | 96.76 | 2 |
| November 2026 | 639 | 2.50 | 9.78 | 1.88 | 3.33 | none | 0.00 | 0.45 | 0.20 | 45.0 | 41975 | 77.5 | 101.78 | 5 |
| December 1–18 2026 | 411 | 3.16 | 18.18 | 2.43 | 0.87 | none | 0.00 | 0.50 | 0.20 | 35.0 | 32147 | 83.7 | 130.97 | 6 |
| all tune days | 1828 | 3.67 | 20.38 | 2.63 | 3.90 | none | 0.00 | 0.50 | 0.20 | 45.0 | 117822 | 82.4 | 106.20 | 5 |

Refusal counters, phase `250` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 5 (0.3 %) | 1 (0.1 %) | 8 (0.8 %) | 14 (0.3 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212957 | 11209680 | 6735490 | 28158127 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10051868 (98.4 %) | 11041533 (98.5 %) | 6649662 (98.7 %) | 27743063 (98.5 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 16800 (10.4 %) | 17021 (10.1 %) | 9900 (11.5 %) | 43721 (10.5 %) |
| · left armed — of all selector seconds | 144289 (1.4 %) | 151126 (1.3 %) | 75928 (1.1 %) | 371343 (1.3 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7510116 (73.5 %) | 8236365 (73.5 %) | 4861784 (72.2 %) | 20608265 (73.2 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7361418 (98.0 %) | 8082560 (98.1 %) | 4783422 (98.4 %) | 20227400 (98.2 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 15872 (10.7 %) | 16124 (10.5 %) | 9410 (12.0 %) | 41406 (10.9 %) |
| · left armed — of selector seconds that hold a print | 132826 (1.8 %) | 137681 (1.7 %) | 68952 (1.4 %) | 339459 (1.6 %) |
| rung-seconds with a print (the lines below) | 2612565 | 2723552 | 1365104 | 6701221 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 987271 (37.8 %) | 1124673 (41.3 %) | 512675 (37.6 %) | 2624619 (39.2 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 21 (0.0 %) | 41 (0.0 %) | 39 (0.0 %) | 101 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1624489 (62.2 %) | 1598198 (58.7 %) | 851967 (62.4 %) | 4074654 (60.8 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 6 (0.0 %) | 6 (0.0 %) | 2 (0.0 %) | 14 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 778 (0.0 %) | 634 (0.0 %) | 421 (0.0 %) | 1833 (0.0 %) |
| fill attempts | 778 | 634 | 421 | 1833 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 5 (1.2 %) | 5 (0.3 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 778 (100.0 %) | 634 (100.0 %) | 416 (98.8 %) | 1828 (99.7 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 76 (9.8 %) | 40 (6.3 %) | 27 (6.5 %) | 143 (7.8 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 33.93 / 38.44 / 46.55; November 2026 30.09 / 31.85 / 33.07; December 1–18 2026 22.81 / 25.44 / 37.75; 

### `edge:27` — cell of stage edge (, base r2:90:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 26.82 · v2 mean score 36.17 · lowest block November 2026 (per-block m %/30 d: October 2026 38.17, November 2026 31.30, December 1–18 2026 45.26) · phases 4 · net per 1 000 $ mean open 112933 (guard 189319) · coins traded 84 · netted 2.9 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4500 | 36.19% | 35.02% | 3618.56 | 947.93 | 9.48% | 77.1 | 10.32 | 3 | 362 | 46 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 33.55% | 33.55% | 3355.37 | 544.85 | 5.45% | 75.2 | 11.89 | 3 | 314 | 40 | ×8 (AKEUSDT) | 7 |
| December 1–18 2026 | 18 | 10000 | 5000 | 28.23% | 47.06% | 2823.47 | 390.12 | 3.90% | 75.5 | 9.41 | 4 | 212 | 40 | ×7 (AVAAIUSDT) | 2 |
| all tune days | 79 | 10000 | 5000 | 97.97% | 37.21% | 9797.40 | 947.93 | 9.48% | 76.0 | 10.35 | 4 | 888 | 87 | ×8 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 226.04 | -475.50 | 279, 9273.31 | 83, -5654.75 | 33.24 | -68.13 | 0.49 | 2247.07 (22.47%) | 671.21 (6.71%) | AINUSDT |
| November 2026 | 286.39 | -351.37 | 236, 7138.10 | 78, -3782.74 | 30.25 | -48.50 | 0.62 | 2697.82 (26.98%) | 1865.17 (18.65%) | PORTALUSDT |
| December 1–18 2026 | 489.12 | -262.88 | 160, 5349.22 | 52, -2525.75 | 33.43 | -48.57 | 0.69 | 1755.92 (17.56%) | 702.04 (7.02%) | LYNUSDT |
| all tune days | 489.12 | -475.50 | 675, 21760.64 | 213, -11963.24 | 32.24 | -56.17 | 0.57 | 8352.55 (83.53%) | 6084.62 (60.85%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 782 | 6.27 | 52.76 | 3.58 | 6.55 | none | 0.00 | 0.45 | 0.20 | 40.0 | 39885 | 90.7 | 92.55 | 2 |
| November 2026 | 655 | 3.36 | 14.15 | 2.44 | 2.02 | none | 0.00 | 0.40 | 0.20 | 40.0 | 40545 | 82.8 | 102.45 | 4 |
| December 1–18 2026 | 405 | 3.21 | 17.33 | 2.47 | 0.83 | none | 0.00 | 0.50 | 0.20 | 35.0 | 32740 | 86.2 | 139.43 | 1 |
| all tune days | 1842 | 4.56 | 29.33 | 2.93 | 1.97 | none | 0.00 | 0.50 | 0.20 | 40.0 | 113033 | 86.7 | 106.38 | 4 |

Refusal counters, phase `250` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 5 (0.3 %) | 1 (0.1 %) | 7 (0.7 %) | 13 (0.3 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212957 | 11209680 | 6735490 | 28158127 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10042688 (98.3 %) | 11031667 (98.4 %) | 6645073 (98.7 %) | 27719428 (98.4 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 18104 (10.6 %) | 18273 (10.3 %) | 10553 (11.7 %) | 46930 (10.7 %) |
| · left armed — of all selector seconds | 152165 (1.5 %) | 159740 (1.4 %) | 79864 (1.2 %) | 391769 (1.4 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7510116 (73.5 %) | 8236365 (73.5 %) | 4861784 (72.2 %) | 20608265 (73.2 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7352959 (97.9 %) | 8073610 (98.0 %) | 4779273 (98.3 %) | 20205842 (98.0 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 17101 (10.9 %) | 17294 (10.6 %) | 10026 (12.2 %) | 44421 (11.0 %) |
| · left armed — of selector seconds that hold a print | 140056 (1.9 %) | 145461 (1.8 %) | 72485 (1.5 %) | 358002 (1.7 %) |
| rung-seconds with a print (the lines below) | 2753719 | 2876660 | 1434716 | 7065095 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 1034956 (37.6 %) | 1183461 (41.1 %) | 537541 (37.5 %) | 2755958 (39.0 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 21 (0.0 %) | 40 (0.0 %) | 37 (0.0 %) | 98 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1717956 (62.4 %) | 1692504 (58.8 %) | 896721 (62.5 %) | 4307181 (61.0 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 4 (0.0 %) | 5 (0.0 %) | 2 (0.0 %) | 11 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 782 (0.0 %) | 650 (0.0 %) | 415 (0.0 %) | 1847 (0.0 %) |
| fill attempts | 782 | 650 | 415 | 1847 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 5 (1.2 %) | 5 (0.3 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 782 (100.0 %) | 650 (100.0 %) | 410 (98.8 %) | 1842 (99.7 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 92 (11.8 %) | 57 (8.8 %) | 32 (7.8 %) | 181 (9.8 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.85 / 39.44 / 49.83; November 2026 26.31 / 31.30 / 33.55; December 1–18 2026 24.13 / 27.15 / 37.16; 

### `edge:28` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=952.3809523809523;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 10.61 · v2 mean score 24.52 · lowest block November 2026 (per-block m %/30 d: October 2026 38.83, November 2026 21.06, December 1–18 2026 21.19) · phases 4 · net per 1 000 $ mean open 39181 (guard 189319) · coins traded 84 · netted 4.6 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 44.24% | 42.82% | 4424.45 | 824.76 | 8.25% | 76.4 | 14.03 | 3 | 331 | 46 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 6000 | 14.42% | 14.42% | 1442.01 | 2023.89 | 20.24% | 67.0 | 3.47 | 4 | 294 | 39 | ×8 (AKEUSDT) | 23 |
| December 1–18 2026 | 18 | 10000 | 5000 | 17.54% | 29.23% | 1753.63 | 516.01 | 5.16% | 70.1 | 8.51 | 6 | 197 | 39 | ×7 (AVAAIUSDT) | 7 |
| all tune days | 79 | 10000 | 6000 | 76.20% | 28.94% | 7620.09 | 2023.89 | 20.24% | 71.5 | 8.02 | 6 | 822 | 85 | ×8 (QUSDT) | 23 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 447.06 | -786.14 | 253, 9355.76 | 78, -4931.30 | 36.98 | -63.22 | 0.58 | 3286.96 (32.87%) | 2160.04 (21.60%) | AINUSDT |
| November 2026 | 331.12 | -512.15 | 197, 6972.16 | 97, -5530.15 | 35.39 | -57.01 | 0.62 | 530.10 (5.30%) | -580.58 (-5.81%) | EVAAUSDT |
| December 1–18 2026 | 374.15 | -516.01 | 138, 4838.31 | 59, -3084.69 | 35.06 | -52.28 | 0.67 | 774.40 (7.74%) | 102.65 (1.03%) | POWERUSDT |
| all tune days | 447.06 | -786.14 | 588, 21166.23 | 234, -13546.14 | 36.00 | -57.89 | 0.62 | 6091.77 (60.92%) | 4092.76 (40.93%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 703 | 21.05 | 79.56 | 8.25 | 4.95 | none | 0.00 | 0.40 | 0.25 | 40.0 | 21528 | 205.5 | 125.87 | 4 |
| November 2026 | 593 | 27.82 | 297.42 | 2.70 | 14.11 | none | 0.00 | 0.60 | 0.25 | 40.0 | 7726 | 186.6 | 48.63 | 16 |
| December 1–18 2026 | 387 | 24.29 | 132.88 | 5.17 | 20.23 | none | 0.00 | 0.50 | 0.30 | 35.0 | 8468 | 207.1 | 90.63 | 2 |
| all tune days | 1683 | 24.18 | 133.06 | 5.59 | 10.20 | none | 0.00 | 0.60 | 0.30 | 40.0 | 38348 | 198.7 | 90.55 | 16 |

Refusal counters, phase `750` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 5 (0.3 %) | 1 (0.1 %) | 9 (0.9 %) | 15 (0.4 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212956 | 11209680 | 6735488 | 28158124 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10067807 (98.6 %) | 11058588 (98.7 %) | 6657686 (98.8 %) | 27784081 (98.7 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 14965 (10.3 %) | 14981 (9.9 %) | 8859 (11.4 %) | 38805 (10.4 %) |
| · left armed — of all selector seconds | 130184 (1.3 %) | 136111 (1.2 %) | 68943 (1.0 %) | 335238 (1.2 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7507122 (73.5 %) | 8229856 (73.4 %) | 4857885 (72.1 %) | 20594863 (73.1 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7373189 (98.2 %) | 8091582 (98.3 %) | 4786828 (98.5 %) | 20251599 (98.3 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 14146 (10.6 %) | 14276 (10.3 %) | 8455 (11.9 %) | 36877 (10.7 %) |
| · left armed — of selector seconds that hold a print | 119787 (1.6 %) | 123998 (1.5 %) | 62602 (1.3 %) | 306387 (1.5 %) |
| rung-seconds with a print (the lines below) | 2345548 | 2441331 | 1233753 | 6020632 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 841937 (35.9 %) | 959801 (39.3 %) | 439548 (35.6 %) | 2241286 (37.2 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 10 (0.0 %) | 34 (0.0 %) | 33 (0.0 %) | 77 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1502895 (64.1 %) | 1480905 (60.7 %) | 793773 (64.3 %) | 3777573 (62.7 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 3 (0.0 %) | 1 (0.0 %) | 6 (0.0 %) | 10 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 703 (0.0 %) | 590 (0.0 %) | 393 (0.0 %) | 1686 (0.0 %) |
| fill attempts | 703 | 590 | 393 | 1686 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 3 (0.8 %) | 3 (0.2 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 703 (100.0 %) | 590 (100.0 %) | 390 (99.2 %) | 1683 (99.8 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 280 (39.8 %) | 261 (44.2 %) | 155 (39.7 %) | 696 (41.4 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 37.96 / 40.13 / 44.24; November 2026 14.42 / 21.06 / 29.26; December 1–18 2026 5.98 / 12.71 / 25.26; 

### `edge:29` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=952.3809523809523;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 13.65 · v2 mean score 25.30 · lowest block November 2026 (per-block m %/30 d: October 2026 39.68, November 2026 19.63, December 1–18 2026 22.76) · phases 4 · net per 1 000 $ mean open 37882 (guard 189319) · coins traded 83 · netted 5.9 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 46.32% | 44.83% | 4631.93 | 1113.21 | 11.13% | 75.8 | 11.40 | 5 | 339 | 47 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 6000 | 13.08% | 13.08% | 1307.68 | 1956.64 | 19.57% | 66.9 | 2.94 | 4 | 308 | 39 | ×8 (AKEUSDT) | 27 |
| December 1–18 2026 | 18 | 10000 | 5000 | 15.99% | 26.65% | 1599.20 | 629.93 | 6.30% | 69.8 | 7.77 | 6 | 202 | 40 | ×7 (PORTALUSDT) | 6 |
| all tune days | 79 | 10000 | 6000 | 75.39% | 28.63% | 7538.81 | 1956.64 | 19.57% | 71.1 | 7.06 | 6 | 849 | 85 | ×8 (QUSDT) | 27 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 472.64 | -786.14 | 257, 9210.70 | 82, -4578.77 | 35.84 | -55.84 | 0.64 | 3384.87 (33.85%) | 1963.61 (19.64%) | AINUSDT |
| November 2026 | 331.76 | -512.15 | 206, 7250.10 | 102, -5942.41 | 35.19 | -58.26 | 0.60 | 543.98 (5.44%) | -328.73 (-3.29%) | EVAAUSDT |
| December 1–18 2026 | 340.29 | -516.01 | 141, 4862.15 | 61, -3262.95 | 34.48 | -53.49 | 0.64 | 596.46 (5.96%) | 27.62 (0.28%) | POWERUSDT |
| all tune days | 472.64 | -786.14 | 604, 21322.94 | 245, -13784.14 | 35.30 | -56.26 | 0.63 | 6035.54 (60.36%) | 4175.84 (41.76%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 718 | 25.07 | 66.52 | 9.19 | 5.18 | none | 0.00 | 0.40 | 0.25 | 40.0 | 21760 | 212.9 | 129.02 | 6 |
| November 2026 | 611 | 30.11 | 357.19 | 2.95 | 0.89 | none | 0.00 | 0.60 | 0.25 | 40.0 | 6873 | 190.3 | 42.80 | 21 |
| December 1–18 2026 | 387 | 26.36 | 141.21 | 5.17 | 33.38 | none | 0.00 | 0.50 | 0.30 | 35.0 | 7427 | 215.3 | 82.65 | 3 |
| all tune days | 1716 | 27.16 | 132.79 | 6.06 | 10.11 | none | 0.00 | 0.60 | 0.30 | 40.0 | 36802 | 204.8 | 87.86 | 21 |

Refusal counters, phase `750` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 4 (0.3 %) | 1 (0.1 %) | 8 (0.8 %) | 13 (0.3 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212956 | 11209680 | 6735488 | 28158124 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10052149 (98.4 %) | 11041266 (98.5 %) | 6649696 (98.7 %) | 27743111 (98.5 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 16981 (10.6 %) | 17058 (10.1 %) | 9953 (11.6 %) | 43992 (10.6 %) |
| · left armed — of all selector seconds | 143826 (1.4 %) | 151356 (1.4 %) | 75839 (1.1 %) | 371021 (1.3 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7507122 (73.5 %) | 8229856 (73.4 %) | 4857885 (72.1 %) | 20594863 (73.1 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7358913 (98.0 %) | 8075950 (98.1 %) | 4779602 (98.4 %) | 20214465 (98.2 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 16020 (10.8 %) | 16227 (10.5 %) | 9483 (12.1 %) | 41730 (11.0 %) |
| · left armed — of selector seconds that hold a print | 132189 (1.8 %) | 137679 (1.7 %) | 68800 (1.4 %) | 338668 (1.6 %) |
| rung-seconds with a print (the lines below) | 2587910 | 2710430 | 1353559 | 6651899 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 927953 (35.9 %) | 1069439 (39.5 %) | 483754 (35.7 %) | 2481146 (37.3 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 13 (0.0 %) | 33 (0.0 %) | 35 (0.0 %) | 81 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1659223 (64.1 %) | 1640346 (60.5 %) | 869370 (64.2 %) | 4168939 (62.7 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 3 (0.0 %) | 4 (0.0 %) | 7 (0.0 %) | 14 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 718 (0.0 %) | 608 (0.0 %) | 393 (0.0 %) | 1719 (0.0 %) |
| fill attempts | 718 | 608 | 393 | 1719 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 3 (0.8 %) | 3 (0.2 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 718 (100.0 %) | 608 (100.0 %) | 390 (99.2 %) | 1716 (99.8 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 335 (46.7 %) | 291 (47.9 %) | 181 (46.4 %) | 807 (47.0 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 37.06 / 41.00 / 46.32; November 2026 13.08 / 19.63 / 25.38; December 1–18 2026 10.30 / 13.66 / 22.73; 

### `edge:30` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=952.3809523809523;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 12.37 · v2 mean score 27.36 · lowest block November 2026 (per-block m %/30 d: October 2026 41.48, November 2026 16.98, December 1–18 2026 26.34) · phases 4 · net per 1 000 $ mean open 39046 (guard 189319) · coins traded 83 · netted 7.0 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 5500 | 39.29% | 38.02% | 3929.11 | 1165.56 | 11.66% | 73.8 | 9.23 | 5 | 340 | 46 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4500 | 24.37% | 24.37% | 2436.93 | 783.93 | 7.84% | 66.7 | 6.58 | 6 | 300 | 39 | ×8 (AKEUSDT) | 14 |
| December 1–18 2026 | 18 | 10000 | 5000 | 10.49% | 17.48% | 1048.88 | 852.34 | 8.52% | 70.6 | 5.70 | 6 | 214 | 40 | ×8 (ICNTUSDT) | 8 |
| all tune days | 79 | 10000 | 5500 | 74.15% | 28.16% | 7414.92 | 1165.56 | 11.66% | 70.5 | 7.56 | 6 | 854 | 86 | ×8 (QUSDT) | 14 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 408.08 | -957.07 | 251, 9295.94 | 89, -5366.83 | 37.04 | -60.30 | 0.61 | 2544.24 (25.44%) | 1242.65 (12.43%) | AINUSDT |
| November 2026 | 234.14 | -414.42 | 200, 6998.27 | 100, -4561.33 | 34.99 | -45.61 | 0.77 | 1748.38 (17.48%) | 891.99 (8.92%) | PORTALUSDT |
| December 1–18 2026 | 293.91 | -343.09 | 151, 4506.24 | 63, -3457.36 | 29.84 | -54.88 | 0.54 | 384.53 (3.85%) | -196.17 (-1.96%) | POWERUSDT |
| all tune days | 408.08 | -957.07 | 602, 20800.45 | 252, -13385.52 | 34.55 | -53.12 | 0.65 | 5800.52 (58.01%) | 3903.23 (39.03%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 716 | 23.74 | 89.78 | 9.22 | 3.36 | none | 0.00 | 0.55 | 0.25 | 40.0 | 19631 | 200.2 | 109.75 | 4 |
| November 2026 | 611 | 29.62 | 123.17 | 5.24 | 4.84 | none | 0.00 | 0.45 | 0.25 | 40.0 | 12188 | 199.9 | 79.77 | 10 |
| December 1–18 2026 | 393 | 25.95 | 259.14 | 4.58 | 35.08 | none | 0.00 | 0.50 | 0.30 | 40.0 | 5057 | 207.4 | 53.38 | 4 |
| all tune days | 1720 | 26.34 | 124.71 | 6.74 | 5.15 | none | 0.00 | 0.55 | 0.30 | 40.0 | 36757 | 201.7 | 86.22 | 4 |

Refusal counters, phase `250` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 5 (0.3 %) | 1 (0.1 %) | 7 (0.7 %) | 13 (0.3 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212957 | 11209680 | 6735490 | 28158127 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10042688 (98.3 %) | 11031667 (98.4 %) | 6645073 (98.7 %) | 27719428 (98.4 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 18104 (10.6 %) | 18273 (10.3 %) | 10553 (11.7 %) | 46930 (10.7 %) |
| · left armed — of all selector seconds | 152165 (1.5 %) | 159740 (1.4 %) | 79864 (1.2 %) | 391769 (1.4 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7510116 (73.5 %) | 8236365 (73.5 %) | 4861784 (72.2 %) | 20608265 (73.2 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7352959 (97.9 %) | 8073610 (98.0 %) | 4779273 (98.3 %) | 20205842 (98.0 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 17101 (10.9 %) | 17294 (10.6 %) | 10026 (12.2 %) | 44421 (11.0 %) |
| · left armed — of selector seconds that hold a print | 140056 (1.9 %) | 145461 (1.8 %) | 72485 (1.5 %) | 358002 (1.7 %) |
| rung-seconds with a print (the lines below) | 2740387 | 2865702 | 1428956 | 7035045 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 976371 (35.6 %) | 1123854 (39.2 %) | 509448 (35.7 %) | 2609673 (37.1 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 20 (0.0 %) | 34 (0.0 %) | 35 (0.0 %) | 89 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1763275 (64.3 %) | 1741201 (60.8 %) | 919058 (64.3 %) | 4423534 (62.9 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 5 (0.0 %) | 7 (0.0 %) | 13 (0.0 %) | 25 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 716 (0.0 %) | 606 (0.0 %) | 402 (0.0 %) | 1724 (0.0 %) |
| fill attempts | 716 | 606 | 402 | 1724 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 4 (1.0 %) | 4 (0.2 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 716 (100.0 %) | 606 (100.0 %) | 398 (99.0 %) | 1720 (99.8 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 339 (47.3 %) | 309 (51.0 %) | 185 (46.5 %) | 833 (48.4 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 39.29 / 42.86 / 54.07; November 2026 10.25 / 16.98 / 24.37; December 1–18 2026 10.49 / 15.81 / 21.55; 

### `edge:31` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=476.19047619047615;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 11.51 · v2 mean score 34.40 · lowest block November 2026 (per-block m %/30 d: October 2026 55.82, November 2026 25.52, December 1–18 2026 36.10) · phases 4 · net per 1 000 $ mean open 84609 (guard 189319) · coins traded 84 · netted 2.8 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4500 | 61.02% | 59.05% | 6102.17 | 515.85 | 5.16% | 79.4 | 18.88 | 5 | 345 | 46 | ×8 (QUSDT) | 4 |
| November 2026 | 30 | 10000 | 4000 | 27.38% | 27.38% | 2738.22 | 581.79 | 5.82% | 74.4 | 9.86 | 4 | 301 | 39 | ×8 (AKEUSDT) | 4 |
| December 1–18 2026 | 18 | 10000 | 5000 | 11.16% | 18.60% | 1115.90 | 919.76 | 9.20% | 70.7 | 5.19 | 5 | 184 | 42 | ×10 (POWERUSDT) | 11 |
| all tune days | 79 | 10000 | 5000 | 99.56% | 37.81% | 9956.29 | 919.76 | 9.20% | 75.7 | 11.80 | 5 | 830 | 84 | ×10 (POWERUSDT) | 11 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 210.72 | -444.31 | 274, 9462.73 | 71, -3360.56 | 34.54 | -47.33 | 0.73 | 4560.17 (45.60%) | 2218.97 (22.19%) | AGTUSDT |
| November 2026 | 233.73 | -271.12 | 224, 6382.48 | 77, -3644.26 | 28.49 | -47.33 | 0.60 | 1935.27 (19.35%) | 956.20 (9.56%) | PORTALUSDT |
| December 1–18 2026 | 345.45 | -478.73 | 130, 4004.30 | 54, -2888.40 | 30.80 | -53.49 | 0.58 | 651.55 (6.52%) | -9.62 (-0.10%) | POWERUSDT |
| all tune days | 345.45 | -478.73 | 628, 19849.52 | 202, -9893.22 | 31.61 | -48.98 | 0.65 | 8268.94 (82.69%) | 5724.24 (57.24%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 699 | 7.87 | 19.09 | 3.15 | 2.40 | none | 0.00 | 0.45 | 0.20 | 40.0 | 51110 | 119.4 | 174.60 | 2 |
| November 2026 | 566 | 13.78 | 60.96 | 1.06 | 2.49 | none | 0.00 | 0.40 | 0.20 | 40.0 | 22158 | 123.6 | 96.76 | 1 |
| December 1–18 2026 | 365 | 12.05 | 145.03 | 3.29 | 3.94 | none | 0.00 | 0.50 | 0.20 | 50.0 | 9036 | 123.5 | 61.15 | 5 |
| all tune days | 1630 | 10.86 | 44.72 | 2.45 | 1.71 | none | 0.00 | 0.50 | 0.20 | 50.0 | 81665 | 121.9 | 122.16 | 5 |

Refusal counters, phase `0` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 3 (0.2 %) | 0 (0.0 %) | 3 (0.3 %) | 6 (0.1 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 8 (0.5 %) | 2 (0.1 %) | 11 (1.1 %) | 21 (0.5 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10214358 | 11211216 | 6736404 | 28161978 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10068857 (98.6 %) | 11059958 (98.7 %) | 6658232 (98.8 %) | 27787047 (98.7 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 15041 (10.3 %) | 14991 (9.9 %) | 8922 (11.4 %) | 38954 (10.4 %) |
| · left armed — of all selector seconds | 130460 (1.3 %) | 136267 (1.2 %) | 69250 (1.0 %) | 335977 (1.2 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7501919 (73.4 %) | 8228016 (73.4 %) | 4853113 (72.0 %) | 20583048 (73.1 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7367605 (98.2 %) | 8089571 (98.3 %) | 4781748 (98.5 %) | 20238924 (98.3 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 14198 (10.6 %) | 14233 (10.3 %) | 8489 (11.9 %) | 36920 (10.7 %) |
| · left armed — of selector seconds that hold a print | 120116 (1.6 %) | 124212 (1.5 %) | 62876 (1.3 %) | 307204 (1.5 %) |
| rung-seconds with a print (the lines below) | 2364701 | 2453880 | 1244380 | 6062961 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 848995 (35.9 %) | 961499 (39.2 %) | 443461 (35.6 %) | 2253955 (37.2 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 19 (0.0 %) | 33 (0.0 %) | 32 (0.0 %) | 84 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1514979 (64.1 %) | 1491777 (60.8 %) | 800513 (64.3 %) | 3807269 (62.8 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 7 (0.0 %) | 5 (0.0 %) | 5 (0.0 %) | 17 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 701 (0.0 %) | 566 (0.0 %) | 369 (0.0 %) | 1636 (0.0 %) |
| fill attempts | 701 | 566 | 369 | 1636 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 4 (1.1 %) | 4 (0.2 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 701 (100.0 %) | 566 (100.0 %) | 365 (98.9 %) | 1632 (99.8 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 119 (17.0 %) | 130 (23.0 %) | 70 (19.2 %) | 319 (19.5 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 53.24 / 57.68 / 61.02; November 2026 12.57 / 25.52 / 34.68; December 1–18 2026 11.16 / 21.66 / 28.02; 

### `edge:32` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=476.19047619047615;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 14.21 · v2 mean score 31.85 · lowest block November 2026 (per-block m %/30 d: October 2026 44.82, November 2026 24.09, December 1–18 2026 39.28) · phases 4 · net per 1 000 $ mean open 70516 (guard 189319) · coins traded 83 · netted 4.5 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 5500 | 41.27% | 39.94% | 4127.42 | 1329.82 | 13.30% | 76.0 | 9.69 | 3 | 333 | 46 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 4500 | 33.08% | 33.08% | 3307.93 | 690.84 | 6.91% | 71.5 | 10.99 | 4 | 291 | 38 | ×9 (EVAAUSDT) | 9 |
| December 1–18 2026 | 18 | 10000 | 5000 | 19.92% | 33.20% | 1991.72 | 504.40 | 5.04% | 75.6 | 10.89 | 5 | 213 | 41 | ×8 (ICNTUSDT) | 9 |
| all tune days | 79 | 10000 | 5500 | 94.27% | 35.80% | 9427.07 | 1329.82 | 13.30% | 74.3 | 10.35 | 5 | 837 | 87 | ×9 (EVAAUSDT) | 9 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 236.38 | -957.07 | 253, 9430.35 | 80, -5302.92 | 37.27 | -66.29 | 0.56 | 2505.68 (25.06%) | 601.17 (6.01%) | AINUSDT |
| November 2026 | 231.04 | -372.94 | 208, 6780.80 | 83, -3472.87 | 32.60 | -41.84 | 0.78 | 2533.67 (25.34%) | 1492.70 (14.93%) | EVAAUSDT |
| December 1–18 2026 | 304.08 | -307.29 | 161, 4943.74 | 52, -2952.02 | 30.71 | -56.77 | 0.54 | 1373.28 (13.73%) | 524.00 (5.24%) | POWERUSDT |
| all tune days | 304.08 | -957.07 | 622, 21154.88 | 215, -11727.81 | 34.01 | -54.55 | 0.62 | 7624.30 (76.24%) | 5071.56 (50.72%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 718 | 9.61 | 77.12 | 7.24 | 3.81 | none | 0.00 | 0.55 | 0.20 | 40.0 | 31502 | 131.0 | 114.97 | 4 |
| November 2026 | 593 | 13.83 | 41.99 | 4.05 | 2.34 | none | 0.00 | 0.45 | 0.25 | 45.0 | 24829 | 133.2 | 111.57 | 5 |
| December 1–18 2026 | 398 | 11.06 | 85.43 | 3.02 | 5.24 | none | 0.00 | 0.50 | 0.20 | 40.0 | 14217 | 140.1 | 100.09 | 8 |
| all tune days | 1709 | 11.41 | 66.55 | 5.15 | 3.60 | none | 0.00 | 0.55 | 0.25 | 45.0 | 70390 | 133.9 | 110.32 | 4 |

Refusal counters, phase `250` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 5 (0.3 %) | 1 (0.1 %) | 8 (0.8 %) | 14 (0.3 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212957 | 11209680 | 6735490 | 28158127 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10051868 (98.4 %) | 11041533 (98.5 %) | 6649662 (98.7 %) | 27743063 (98.5 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 16800 (10.4 %) | 17021 (10.1 %) | 9900 (11.5 %) | 43721 (10.5 %) |
| · left armed — of all selector seconds | 144289 (1.4 %) | 151126 (1.3 %) | 75928 (1.1 %) | 371343 (1.3 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7510116 (73.5 %) | 8236365 (73.5 %) | 4861784 (72.2 %) | 20608265 (73.2 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7361418 (98.0 %) | 8082560 (98.1 %) | 4783422 (98.4 %) | 20227400 (98.2 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 15872 (10.7 %) | 16124 (10.5 %) | 9410 (12.0 %) | 41406 (10.9 %) |
| · left armed — of selector seconds that hold a print | 132826 (1.8 %) | 137681 (1.7 %) | 68952 (1.4 %) | 339459 (1.6 %) |
| rung-seconds with a print (the lines below) | 2607310 | 2718925 | 1363739 | 6689974 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 934999 (35.9 %) | 1071036 (39.4 %) | 487504 (35.7 %) | 2493539 (37.3 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 20 (0.0 %) | 37 (0.0 %) | 38 (0.0 %) | 95 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1671569 (64.1 %) | 1647250 (60.6 %) | 875791 (64.2 %) | 4194610 (62.7 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 4 (0.0 %) | 9 (0.0 %) | 3 (0.0 %) | 16 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 718 (0.0 %) | 593 (0.0 %) | 403 (0.0 %) | 1714 (0.0 %) |
| fill attempts | 718 | 593 | 403 | 1714 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 5 (1.2 %) | 5 (0.3 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 718 (100.0 %) | 593 (100.0 %) | 398 (98.8 %) | 1709 (99.7 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 152 (21.2 %) | 152 (25.6 %) | 75 (18.8 %) | 379 (22.2 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 41.27 / 46.31 / 57.88; November 2026 13.33 / 24.09 / 33.08; December 1–18 2026 14.53 / 23.57 / 31.67; 

### `edge:33` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=476.19047619047615;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 15.87 · v2 mean score 35.30 · lowest block November 2026 (per-block m %/30 d: October 2026 48.92, November 2026 22.36, December 1–18 2026 37.94) · phases 4 · net per 1 000 $ mean open 71205 (guard 189319) · coins traded 83 · netted 5.6 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `250` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 5500 | 45.67% | 44.20% | 4567.27 | 1241.92 | 12.42% | 78.1 | 10.91 | 3 | 333 | 46 | ×8 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 4000 | 33.34% | 33.34% | 3333.75 | 682.78 | 6.83% | 71.0 | 10.91 | 4 | 303 | 39 | ×8 (AKEUSDT) | 9 |
| December 1–18 2026 | 18 | 10000 | 5000 | 20.54% | 34.23% | 2053.72 | 489.60 | 4.90% | 75.8 | 10.45 | 5 | 207 | 41 | ×8 (ICNTUSDT) | 6 |
| all tune days | 79 | 10000 | 5500 | 99.55% | 37.80% | 9954.74 | 1241.92 | 12.42% | 75.0 | 10.83 | 5 | 843 | 86 | ×8 (QUSDT) | 9 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 279.56 | -957.07 | 260, 9680.02 | 73, -5112.76 | 37.23 | -70.04 | 0.53 | 2921.24 (29.21%) | 959.77 (9.60%) | AINUSDT |
| November 2026 | 231.04 | -382.50 | 215, 6915.91 | 88, -3582.16 | 32.17 | -40.71 | 0.79 | 2608.90 (26.09%) | 1523.97 (15.24%) | EVAAUSDT |
| December 1–18 2026 | 302.72 | -307.29 | 157, 5143.83 | 50, -3090.11 | 32.76 | -61.80 | 0.53 | 1475.55 (14.76%) | 634.63 (6.35%) | POWERUSDT |
| all tune days | 302.72 | -957.07 | 632, 21739.77 | 211, -11785.03 | 34.40 | -55.85 | 0.62 | 8142.49 (81.42%) | 5573.83 (55.74%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 720 | 10.69 | 70.28 | 7.78 | 3.82 | none | 0.00 | 0.55 | 0.20 | 40.0 | 33488 | 136.4 | 126.87 | 4 |
| November 2026 | 613 | 15.66 | 59.00 | 4.24 | 5.31 | none | 0.00 | 0.40 | 0.25 | 40.0 | 23447 | 142.2 | 108.77 | 5 |
| December 1–18 2026 | 388 | 12.11 | 89.00 | 2.58 | 4.40 | none | 0.00 | 0.50 | 0.25 | 40.0 | 14067 | 146.0 | 105.86 | 1 |
| all tune days | 1721 | 12.78 | 70.36 | 5.35 | 0.88 | none | 0.00 | 0.55 | 0.25 | 40.0 | 70713 | 140.8 | 115.69 | 4 |

Refusal counters, phase `250` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 5 (0.3 %) | 1 (0.1 %) | 7 (0.7 %) | 13 (0.3 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212957 | 11209680 | 6735490 | 28158127 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10042688 (98.3 %) | 11031667 (98.4 %) | 6645073 (98.7 %) | 27719428 (98.4 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 18104 (10.6 %) | 18273 (10.3 %) | 10553 (11.7 %) | 46930 (10.7 %) |
| · left armed — of all selector seconds | 152165 (1.5 %) | 159740 (1.4 %) | 79864 (1.2 %) | 391769 (1.4 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7510116 (73.5 %) | 8236365 (73.5 %) | 4861784 (72.2 %) | 20608265 (73.2 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7352959 (97.9 %) | 8073610 (98.0 %) | 4779273 (98.3 %) | 20205842 (98.0 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 17101 (10.9 %) | 17294 (10.6 %) | 10026 (12.2 %) | 44421 (11.0 %) |
| · left armed — of selector seconds that hold a print | 140056 (1.9 %) | 145461 (1.8 %) | 72485 (1.5 %) | 358002 (1.7 %) |
| rung-seconds with a print (the lines below) | 2748119 | 2871301 | 1433321 | 7052741 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 979100 (35.6 %) | 1125671 (39.2 %) | 510587 (35.6 %) | 2615358 (37.1 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 20 (0.0 %) | 35 (0.0 %) | 35 (0.0 %) | 90 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1768273 (64.3 %) | 1744971 (60.8 %) | 922303 (64.3 %) | 4435547 (62.9 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 6 (0.0 %) | 11 (0.0 %) | 3 (0.0 %) | 20 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 720 (0.0 %) | 613 (0.0 %) | 393 (0.0 %) | 1726 (0.0 %) |
| fill attempts | 720 | 613 | 393 | 1726 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 5 (1.3 %) | 5 (0.3 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 720 (100.0 %) | 613 (100.0 %) | 388 (98.7 %) | 1721 (99.7 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 165 (22.9 %) | 180 (29.4 %) | 80 (20.6 %) | 425 (24.7 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 45.67 / 50.55 / 62.36; November 2026 20.34 / 22.36 / 33.34; December 1–18 2026 17.31 / 22.76 / 30.72; 

### `edge:34` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=1.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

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

Refusal counters, phase `750` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 5 (0.3 %) | 1 (0.1 %) | 9 (0.9 %) | 15 (0.4 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212956 | 11209680 | 6735488 | 28158124 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10067807 (98.6 %) | 11058588 (98.7 %) | 6657686 (98.8 %) | 27784081 (98.7 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 14965 (10.3 %) | 14981 (9.9 %) | 8859 (11.4 %) | 38805 (10.4 %) |
| · left armed — of all selector seconds | 130184 (1.3 %) | 136111 (1.2 %) | 68943 (1.0 %) | 335238 (1.2 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7507122 (73.5 %) | 8229856 (73.4 %) | 4857885 (72.1 %) | 20594863 (73.1 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7373189 (98.2 %) | 8091582 (98.3 %) | 4786828 (98.5 %) | 20251599 (98.3 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 14146 (10.6 %) | 14276 (10.3 %) | 8455 (11.9 %) | 36877 (10.7 %) |
| · left armed — of selector seconds that hold a print | 119787 (1.6 %) | 123998 (1.5 %) | 62602 (1.3 %) | 306387 (1.5 %) |
| rung-seconds with a print (the lines below) | 2359730 | 2451971 | 1241203 | 6052904 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 846896 (35.9 %) | 963225 (39.3 %) | 441820 (35.6 %) | 2251941 (37.2 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 11 (0.0 %) | 34 (0.0 %) | 34 (0.0 %) | 79 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1512088 (64.1 %) | 1488113 (60.7 %) | 798968 (64.4 %) | 3799169 (62.8 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 5 (0.0 %) | 5 (0.0 %) | 1 (0.0 %) | 11 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 730 (0.0 %) | 594 (0.0 %) | 380 (0.0 %) | 1704 (0.0 %) |
| fill attempts | 730 | 594 | 380 | 1704 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 3 (0.8 %) | 3 (0.2 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 730 (100.0 %) | 594 (100.0 %) | 377 (99.2 %) | 1701 (99.8 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 39 (5.3 %) | 28 (4.7 %) | 26 (6.9 %) | 93 (5.5 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 37.83 / 40.79 / 48.84; November 2026 24.84 / 30.39 / 30.80; December 1–18 2026 17.79 / 22.72 / 30.00; 

### `edge:35` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2.5;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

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

Refusal counters, phase `750` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 4 (0.3 %) | 1 (0.1 %) | 7 (0.7 %) | 12 (0.3 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212956 | 11209680 | 6735488 | 28158124 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10043016 (98.3 %) | 11031700 (98.4 %) | 6645155 (98.7 %) | 27719871 (98.4 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 18238 (10.7 %) | 18299 (10.3 %) | 10623 (11.8 %) | 47160 (10.8 %) |
| · left armed — of all selector seconds | 151702 (1.5 %) | 159681 (1.4 %) | 79710 (1.2 %) | 391093 (1.4 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7507122 (73.5 %) | 8229856 (73.4 %) | 4857885 (72.1 %) | 20594863 (73.1 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7350480 (97.9 %) | 8067203 (98.0 %) | 4775479 (98.3 %) | 20193162 (98.0 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 17202 (11.0 %) | 17394 (10.7 %) | 10111 (12.3 %) | 44707 (11.1 %) |
| · left armed — of selector seconds that hold a print | 139440 (1.9 %) | 145259 (1.8 %) | 72295 (1.5 %) | 356994 (1.7 %) |
| rung-seconds with a print (the lines below) | 2745899 | 2871307 | 1432595 | 7049801 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 978268 (35.6 %) | 1127844 (39.3 %) | 508650 (35.5 %) | 2614762 (37.1 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 14 (0.0 %) | 33 (0.0 %) | 32 (0.0 %) | 79 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1766849 (64.3 %) | 1742808 (60.7 %) | 923512 (64.5 %) | 4433169 (62.9 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 5 (0.0 %) | 4 (0.0 %) | 5 (0.0 %) | 14 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 763 (0.0 %) | 618 (0.0 %) | 396 (0.0 %) | 1777 (0.0 %) |
| fill attempts | 763 | 618 | 396 | 1777 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 3 (0.8 %) | 3 (0.2 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 763 (100.0 %) | 618 (100.0 %) | 393 (99.2 %) | 1774 (99.8 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 65 (8.5 %) | 65 (10.5 %) | 34 (8.7 %) | 164 (9.2 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 35.98 / 42.09 / 51.20; November 2026 27.04 / 30.91 / 33.44; December 1–18 2026 24.50 / 25.22 / 32.90; 

### `edge:36` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.25;lk=2;ln=10, stage edge)

S = 41.85 · v2 mean score 50.30 · lowest block November 2026 (per-block m %/30 d: October 2026 46.75, November 2026 44.57, December 1–18 2026 67.81) · phases 4 · net per 1 000 $ mean open 72700 (guard 189319) · coins traded 100 · netted 4.8 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `750` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 7500 | 52.74% | 51.04% | 5273.82 | 2420.50 | 24.21% | 74.4 | 6.57 | 6 | 645 | 52 | ×10 (QUSDT) | 7 |
| November 2026 | 30 | 10000 | 7000 | 43.97% | 43.97% | 4396.69 | 1223.04 | 12.23% | 72.7 | 8.45 | 4 | 553 | 49 | ×10 (AKEUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 8000 | 36.12% | 60.20% | 3612.28 | 1035.72 | 10.36% | 75.9 | 7.68 | 4 | 348 | 48 | ×9 (PORTALUSDT) | 5 |
| all tune days | 79 | 10000 | 8000 | 132.83% | 50.44% | 13282.79 | 2420.50 | 24.21% | 74.1 | 7.38 | 6 | 1546 | 100 | ×10 (QUSDT) | 7 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 303.75 | -1263.14 | 480, 17611.69 | 165, -12337.87 | 36.69 | -74.77 | 0.49 | 3187.07 (31.87%) | 982.39 (9.82%) | AINUSDT |
| November 2026 | 343.69 | -624.46 | 402, 14209.70 | 151, -9813.01 | 35.35 | -64.99 | 0.54 | 3689.74 (36.90%) | 2558.26 (25.58%) | AGTUSDT |
| December 1–18 2026 | 366.34 | -1021.79 | 264, 10190.65 | 84, -6578.36 | 38.60 | -78.31 | 0.49 | 2358.44 (23.58%) | 1265.56 (12.66%) | POWERUSDT |
| all tune days | 366.34 | -1263.14 | 1146, 42012.03 | 400, -28729.24 | 36.66 | -71.82 | 0.51 | 11138.83 (111.39%) | 8168.17 (81.68%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 1714 | 3.15 | 24.64 | 5.37 | 13.59 | none | 0.00 | 0.75 | 0.30 | 50.0 | 26934 | 195.8 | 61.54 | 5 |
| November 2026 | 1447 | 3.11 | 11.53 | 5.11 | 11.78 | none | 0.00 | 0.70 | 0.30 | 50.0 | 24529 | 179.2 | 60.77 | 4 |
| December 1–18 2026 | 912 | 3.73 | 33.29 | 3.51 | 0.37 | none | 0.00 | 0.80 | 0.30 | 45.0 | 19742 | 183.0 | 79.22 | 4 |
| all tune days | 4073 | 3.27 | 22.65 | 4.86 | 9.40 | none | 0.00 | 0.80 | 0.30 | 50.0 | 71186 | 186.6 | 65.22 | 5 |

Refusal counters, phase `750` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 6 (0.4 %) | 0 (0.0 %) | 5 (0.5 %) | 11 (0.3 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 4 (0.3 %) | 1 (0.1 %) | 8 (0.8 %) | 13 (0.3 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10212956 | 11209680 | 6735488 | 28158124 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10052149 (98.4 %) | 11041266 (98.5 %) | 6649696 (98.7 %) | 27743111 (98.5 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 16981 (10.6 %) | 17058 (10.1 %) | 9953 (11.6 %) | 43992 (10.6 %) |
| · left armed — of all selector seconds | 143826 (1.4 %) | 151356 (1.4 %) | 75839 (1.1 %) | 371021 (1.3 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7507122 (73.5 %) | 8229856 (73.4 %) | 4857885 (72.1 %) | 20594863 (73.1 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7358913 (98.0 %) | 8075950 (98.1 %) | 4779602 (98.4 %) | 20214465 (98.2 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 16020 (10.8 %) | 16227 (10.5 %) | 9483 (12.1 %) | 41730 (11.0 %) |
| · left armed — of selector seconds that hold a print | 132189 (1.8 %) | 137679 (1.7 %) | 68800 (1.4 %) | 338668 (1.6 %) |
| rung-seconds with a print (the lines below) | 2559422 | 2684128 | 1344954 | 6588504 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 1312801 (51.3 %) | 1491707 (55.6 %) | 686897 (51.1 %) | 3491405 (53.0 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 32 (0.0 %) | 84 (0.0 %) | 83 (0.0 %) | 199 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1244863 (48.6 %) | 1190885 (44.4 %) | 657037 (48.9 %) | 3092785 (46.9 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 11 (0.0 %) | 8 (0.0 %) | 7 (0.0 %) | 26 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 1715 (0.1 %) | 1444 (0.1 %) | 930 (0.1 %) | 4089 (0.1 %) |
| fill attempts | 1715 | 1444 | 930 | 4089 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 1 (0.1 %) | 2 (0.1 %) | 13 (1.4 %) | 16 (0.4 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 1714 (99.9 %) | 1442 (99.9 %) | 917 (98.6 %) | 4073 (99.6 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 145 (8.5 %) | 122 (8.5 %) | 76 (8.3 %) | 343 (8.4 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 43.18 / 48.31 / 69.28; November 2026 43.97 / 44.57 / 45.55; December 1–18 2026 36.12 / 40.69 / 48.03; 

### `edge:37` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1800;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.75;lk=2;ln=10, stage edge)

S = 12.97 · v2 mean score 22.28 · lowest block November 2026 (per-block m %/30 d: October 2026 32.37, November 2026 16.37, December 1–18 2026 23.94) · phases 4 · net per 1 000 $ mean open 152501 (guard 189319) · coins traded 72 · netted 0.7 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 3000 | 34.78% | 33.66% | 3478.36 | 195.45 | 1.95% | 81.6 | 17.99 | 3 | 212 | 40 | ×6 (AGTUSDT) | 3 |
| November 2026 | 30 | 10000 | 3500 | 14.40% | 14.40% | 1440.13 | 713.81 | 7.14% | 71.4 | 4.91 | 5 | 161 | 34 | ×7 (AKEUSDT) | 10 |
| December 1–18 2026 | 18 | 10000 | 4000 | 15.65% | 26.08% | 1564.77 | 247.92 | 2.48% | 75.0 | 11.70 | 3 | 104 | 34 | ×8 (POWERUSDT) | 3 |
| all tune days | 79 | 10000 | 4000 | 64.83% | 24.62% | 6483.25 | 713.81 | 7.14% | 76.7 | 10.20 | 5 | 477 | 72 | ×8 (POWERUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 171.86 | -195.45 | 173, 4749.31 | 39, -1270.96 | 27.45 | -32.59 | 0.84 | 2602.58 (26.03%) | 1443.30 (14.43%) | AGTUSDT |
| November 2026 | 153.82 | -521.77 | 115, 3459.45 | 46, -2019.32 | 30.08 | -43.90 | 0.69 | 877.70 (8.78%) | 290.91 (2.91%) | PORTALUSDT |
| December 1–18 2026 | 287.84 | -220.30 | 78, 2303.94 | 26, -739.17 | 29.54 | -28.43 | 1.04 | 1061.52 (10.62%) | 638.88 (6.39%) | LYNUSDT |
| all tune days | 287.84 | -521.77 | 366, 10512.70 | 111, -4029.44 | 28.72 | -36.30 | 0.79 | 5587.65 (55.88%) | 4107.62 (41.08%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 363 | 3.31 | 2.39 | 0.55 | 0.64 | none | 0.00 | 0.30 | 0.10 | 30.0 | 96055 | 36.2 | 191.64 | 2 |
| November 2026 | 292 | 3.08 | 4.57 | 0.68 | 0.63 | none | 0.00 | 0.35 | 0.15 | 35.0 | 35637 | 40.4 | 98.64 | 9 |
| December 1–18 2026 | 190 | 7.89 | 8.18 | 1.05 | 0.09 | none | 0.00 | 0.40 | 0.15 | 40.0 | 39417 | 39.7 | 164.71 | 2 |
| all tune days | 845 | 4.26 | 4.27 | 0.71 | 0.18 | none | 0.00 | 0.40 | 0.15 | 40.0 | 167956 | 38.6 | 153.45 | 9 |

Refusal counters, phase `0` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 3 (0.2 %) | 0 (0.0 %) | 3 (0.3 %) | 6 (0.1 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 8 (0.5 %) | 2 (0.1 %) | 10 (1.0 %) | 20 (0.5 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10214358 | 11211216 | 6736404 | 28161978 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10053083 (98.4 %) | 11042852 (98.5 %) | 6650113 (98.7 %) | 27746048 (98.5 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 17002 (10.5 %) | 17020 (10.1 %) | 10020 (11.6 %) | 44042 (10.6 %) |
| · left armed — of all selector seconds | 144273 (1.4 %) | 151344 (1.3 %) | 76271 (1.1 %) | 371888 (1.3 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7501919 (73.4 %) | 8228016 (73.4 %) | 4853113 (72.0 %) | 20583048 (73.1 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7353266 (98.0 %) | 8074171 (98.1 %) | 4774444 (98.4 %) | 20201881 (98.1 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 16021 (10.8 %) | 16127 (10.5 %) | 9516 (12.1 %) | 41664 (10.9 %) |
| · left armed — of selector seconds that hold a print | 132632 (1.8 %) | 137718 (1.7 %) | 69153 (1.4 %) | 339503 (1.6 %) |
| rung-seconds with a print (the lines below) | 2634157 | 2739336 | 1376571 | 6750064 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 724150 (27.5 %) | 831645 (30.4 %) | 375724 (27.3 %) | 1931519 (28.6 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 12 (0.0 %) | 14 (0.0 %) | 13 (0.0 %) | 39 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1909632 (72.5 %) | 1907386 (69.6 %) | 1000639 (72.7 %) | 4817657 (71.4 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 0 (0.0 %) | 3 (0.0 %) | 1 (0.0 %) | 4 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 363 (0.0 %) | 288 (0.0 %) | 194 (0.0 %) | 845 (0.0 %) |
| fill attempts | 363 | 288 | 194 | 845 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 363 (100.0 %) | 288 (100.0 %) | 194 (100.0 %) | 845 (100.0 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 29 (8.0 %) | 15 (5.2 %) | 19 (9.8 %) | 63 (7.5 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 28.97 / 33.45 / 35.09; November 2026 14.40 / 16.37 / 21.21; December 1–18 2026 11.42 / 14.36 / 17.88; 

### `edge:38` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=1200;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 27.59 · v2 mean score 31.88 · lowest block November 2026 (per-block m %/30 d: October 2026 37.74, November 2026 30.81, December 1–18 2026 33.04) · phases 4 · net per 1 000 $ mean open 137514 (guard 189319) · coins traded 82 · netted 0.9 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/pass/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 50.49% | 48.86% | 5048.70 | 956.94 | 9.57% | 78.6 | 13.78 | 5 | 345 | 45 | ×8 (QUSDT) | 6 |
| November 2026 | 30 | 10000 | 4000 | 24.57% | 24.57% | 2456.90 | 583.01 | 5.83% | 77.0 | 8.21 | 2 | 287 | 39 | ×8 (AKEUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 5000 | 19.42% | 32.36% | 1941.89 | 542.29 | 5.42% | 75.3 | 9.02 | 5 | 182 | 41 | ×10 (POWERUSDT) | 10 |
| all tune days | 79 | 10000 | 5000 | 94.47% | 35.88% | 9447.49 | 956.94 | 9.57% | 77.3 | 10.67 | 5 | 814 | 82 | ×10 (POWERUSDT) | 10 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 165.18 | -612.46 | 271, 8545.34 | 74, -3496.64 | 31.53 | -47.25 | 0.67 | 3794.77 (37.95%) | 1781.59 (17.82%) | AGTUSDT |
| November 2026 | 205.83 | -345.65 | 221, 5800.55 | 66, -3343.65 | 26.25 | -50.66 | 0.52 | 1656.77 (16.57%) | 949.53 (9.50%) | PORTALUSDT |
| December 1–18 2026 | 328.06 | -507.58 | 137, 4340.11 | 45, -2398.22 | 31.68 | -53.29 | 0.59 | 1327.91 (13.28%) | 561.84 (5.62%) | LYNUSDT |
| all tune days | 328.06 | -612.46 | 629, 18685.99 | 185, -9238.51 | 29.71 | -49.94 | 0.59 | 7765.91 (77.66%) | 5439.90 (54.40%) | AGTUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 675 | 3.11 | 6.95 | 0.59 | 1.06 | none | 0.00 | 0.40 | 0.15 | 40.0 | 79810 | 63.3 | 149.59 | 2 |
| November 2026 | 525 | 1.90 | 6.71 | 0.00 | 0.00 | none | 0.00 | 0.40 | 0.15 | 40.0 | 38844 | 63.3 | 93.60 | 4 |
| December 1–18 2026 | 360 | 5.00 | 23.64 | 1.67 | 0.66 | none | 0.00 | 0.50 | 0.20 | 50.0 | 28565 | 68.0 | 107.88 | 8 |
| all tune days | 1560 | 3.14 | 10.32 | 0.64 | 0.70 | none | 0.00 | 0.50 | 0.20 | 50.0 | 146854 | 64.3 | 121.12 | 4 |

Refusal counters, phase `0` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 3 (0.2 %) | 0 (0.0 %) | 3 (0.3 %) | 6 (0.1 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 9 (0.6 %) | 1 (0.1 %) | 9 (0.9 %) | 19 (0.5 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10214358 | 11211216 | 6736404 | 28161978 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10059767 (98.5 %) | 11049654 (98.6 %) | 6653257 (98.8 %) | 27762678 (98.6 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 14719 (9.5 %) | 14597 (9.0 %) | 8529 (10.3 %) | 37845 (9.5 %) |
| · left armed — of all selector seconds | 139872 (1.4 %) | 146965 (1.3 %) | 74618 (1.1 %) | 361455 (1.3 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7501919 (73.4 %) | 8228016 (73.4 %) | 4853113 (72.0 %) | 20583048 (73.1 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7360486 (98.1 %) | 8081628 (98.2 %) | 4777962 (98.5 %) | 20220076 (98.2 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 13827 (9.8 %) | 13698 (9.4 %) | 8056 (10.7 %) | 35581 (9.8 %) |
| · left armed — of selector seconds that hold a print | 127606 (1.7 %) | 132690 (1.6 %) | 67095 (1.4 %) | 327391 (1.6 %) |
| rung-seconds with a print (the lines below) | 2524971 | 2633164 | 1331423 | 6489558 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 954619 (37.8 %) | 1087011 (41.3 %) | 498657 (37.5 %) | 2540287 (39.1 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 19 (0.0 %) | 35 (0.0 %) | 26 (0.0 %) | 80 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1569653 (62.2 %) | 1545596 (58.7 %) | 832369 (62.5 %) | 3947618 (60.8 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 3 (0.0 %) | 2 (0.0 %) | 2 (0.0 %) | 7 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 677 (0.0 %) | 520 (0.0 %) | 369 (0.0 %) | 1566 (0.0 %) |
| fill attempts | 677 | 520 | 369 | 1566 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 4 (1.1 %) | 4 (0.3 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 677 (100.0 %) | 520 (100.0 %) | 365 (98.9 %) | 1562 (99.7 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 33 (4.9 %) | 20 (3.8 %) | 24 (6.6 %) | 77 (4.9 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 32.05 / 39.00 / 50.49; November 2026 24.57 / 30.81 / 34.59; December 1–18 2026 19.42 / 19.82 / 31.24; 

### `edge:39` — cell of stage edge (, base r2:120:2.5:a0.275@2:10:1:1:2880:0;np=1;kg=0.035;cl=2;nw=3600;sf=0.0004;taux=228.57142857142856;topn=25;rg=1.75;dmax=0;ls=0.5;lk=2;ln=10, stage edge)

S = 30.48 · v2 mean score 39.68 · lowest block November 2026 (per-block m %/30 d: October 2026 58.82, November 2026 37.61, December 1–18 2026 42.63) · phases 4 · net per 1 000 $ mean open 116028 (guard 189319) · coins traded 89 · netted 2.9 % of fills · admission a/b/c/d/e/h/p = pass/pass/pass/FAIL/FAIL/FAIL/pass.

Phase `0` (the median phase by tune net; all phases in `calmonth-finalists.tsv`):

| month (UTC) | days | deposit $ (fixed) | month's own peak open notional $ | month % of deposit | % per 30 days | net $ | realised DD $ | DD % of deposit | WR % | Sharpe (daily) | losses in a row | positions | coins | add-on depth (max lots per coin) | перехай, days |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 31 | 10000 | 4000 | 66.04% | 63.91% | 6603.81 | 727.88 | 7.28% | 81.2 | 18.57 | 3 | 394 | 47 | ×8 (QUSDT) | 5 |
| November 2026 | 30 | 10000 | 4500 | 31.95% | 31.95% | 3195.32 | 571.67 | 5.72% | 73.7 | 8.19 | 5 | 331 | 41 | ×8 (AKEUSDT) | 5 |
| December 1–18 2026 | 18 | 10000 | 11500 | 18.84% | 31.40% | 1884.19 | 889.72 | 8.90% | 73.2 | 5.32 | 3 | 205 | 46 | ×10 (POWERUSDT) | 11 |
| all tune days | 79 | 10000 | 11500 | 116.83% | 44.37% | 11683.33 | 889.72 | 8.90% | 76.8 | 10.32 | 5 | 930 | 89 | ×10 (POWERUSDT) | 11 |

| month (UTC) | best position $ | worst position $ | wins (n, Σ $) | losses (n, Σ $) | avg win $ | avg loss $ | R:R (avg win / avg loss) | net without the best coin $ (% of deposit) | net without the top 3 coins $ (% of deposit) | best coin |
|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 290.42 | -466.20 | 320, 10407.96 | 74, -3804.14 | 32.52 | -51.41 | 0.63 | 4886.01 (48.86%) | 2394.99 (23.95%) | AINUSDT |
| November 2026 | 207.73 | -413.68 | 244, 7134.08 | 87, -3938.76 | 29.24 | -45.27 | 0.65 | 2298.71 (22.99%) | 1245.06 (12.45%) | PORTALUSDT |
| December 1–18 2026 | 345.45 | -462.23 | 150, 5187.38 | 55, -3303.18 | 34.58 | -60.06 | 0.58 | 810.35 (8.10%) | -105.63 (-1.06%) | LYNUSDT |
| all tune days | 345.45 | -466.20 | 714, 22729.41 | 216, -11046.09 | 31.83 | -51.14 | 0.62 | 9897.76 (98.98%) | 7190.26 (71.90%) | AINUSDT |

months ≥ 3 % of deposit: 3 of 3

| month | fills | end-of-tape % of fills | end-of-tape net % of |net| | netted % of fills (`how` 21) | netted net % of |net| | ties | windows not joined % | peak open ÷ D0 | p99 open ÷ D0 | pyramid depth % of D | net $ per 1 000 $ mean open | mean open $ | net bps per fill | recovery days (daily close) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| October 2026 | 780 | 4.62 | 20.03 | 3.33 | 0.43 | none | 0.00 | 0.40 | 0.20 | 40.0 | 65333 | 101.1 | 169.33 | 2 |
| November 2026 | 623 | 6.10 | 17.14 | 2.57 | 0.90 | none | 0.00 | 0.45 | 0.20 | 40.0 | 31758 | 100.6 | 102.58 | 4 |
| December 1–18 2026 | 410 | 8.78 | 60.00 | 2.93 | 0.19 | none | 0.00 | 1.15 | 0.20 | 50.0 | 17581 | 107.2 | 91.91 | 3 |
| all tune days | 1813 | 6.07 | 25.68 | 2.98 | 0.52 | none | 0.00 | 1.15 | 0.20 | 50.0 | 114216 | 102.3 | 128.88 | 3 |

Refusal counters, phase `0` (the windows of each block's own context; a share is of the base named on the line; descriptive, no bar reads them):

| counter | 2026-10 | 2026-11 | 2026-12 | tune, pooled |
|---|---|---|---|---|
| windows run through the cell | 1519 | 1635 | 1032 | 4186 |
| · no armed second: the selector arms none — of calls | 3 (0.2 %) | 0 (0.0 %) | 3 (0.3 %) | 6 (0.1 %) |
| · no armed second: the 1-s range gate leaves none (F3) — of calls | 7 (0.5 %) | 1 (0.1 %) | 8 (0.8 %) | 16 (0.4 %) |
| · no armed second: the R2 share mask leaves none (F4) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · arrays disagree (status 6, R4; expected 0) — of calls | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| seconds armed by the selector (every second of the grid, a print or not) | 10214358 | 11211216 | 6736404 | 28161978 |
| · refused by the 1-s range gate (F3) — of all selector seconds | 10037259 (98.3 %) | 11022636 (98.3 %) | 6639382 (98.6 %) | 27699277 (98.4 %) |
| · refused by the R2 approach-share mask (F4) — of all selector seconds less the range gate's | 21422 (12.1 %) | 22416 (11.9 %) | 13154 (13.6 %) | 56992 (12.3 %) |
| · left armed — of all selector seconds | 155677 (1.5 %) | 166164 (1.5 %) | 83868 (1.2 %) | 405709 (1.4 %) |
| selector seconds that hold a print (the seconds where an entry could happen) — of all selector seconds | 7501919 (73.4 %) | 8228016 (73.4 %) | 4853113 (72.0 %) | 20583048 (73.1 %) |
| · refused by the 1-s range gate (F3) — of selector seconds that hold a print | 7336602 (97.8 %) | 8052961 (97.9 %) | 4762990 (98.1 %) | 20152553 (97.9 %) |
| · refused by the R2 approach-share mask (F4) — of selector seconds that hold a print, less the range gate's | 20397 (12.3 %) | 21513 (12.3 %) | 12645 (14.0 %) | 54555 (12.7 %) |
| · left armed — of selector seconds that hold a print | 144920 (1.9 %) | 153542 (1.9 %) | 77478 (1.6 %) | 375940 (1.8 %) |
| rung-seconds with a print (the lines below) | 2843252 | 3019268 | 1525891 | 7388411 |
| · no unit / base / sigma: thin tape (G1) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · rung shallower than the coin's floor (G2) — of rung-seconds | 941232 (33.1 %) | 1093154 (36.2 %) | 506417 (33.2 %) | 2540803 (34.4 %) |
| · rung beyond the depth gate (G3) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · last print already through the level (G4) — of rung-seconds | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · touch, no print through the level (G5) — of rung-seconds | 18 (0.0 %) | 40 (0.0 %) | 39 (0.0 %) | 97 (0.0 %) |
| · no print reaches the level — of rung-seconds | 1901208 (66.9 %) | 1925448 (63.8 %) | 1019017 (66.8 %) | 4845673 (65.6 %) |
| · passed every gate, no print through the level (a restarted rung) — of rung-seconds | 12 (0.0 %) | 3 (0.0 %) | 3 (0.0 %) | 18 (0.0 %) |
| · an entry print (a fill attempt) — of rung-seconds | 782 (0.0 %) | 623 (0.0 %) | 415 (0.0 %) | 1820 (0.0 %) |
| fill attempts | 782 | 623 | 415 | 1820 |
| · refused: target guard (H1) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: approach-share gate at the fill, rung dead (H2, R3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · refused: one order per price (H3) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 5 (1.2 %) | 5 (0.3 %) |
| · refused: same-side cap (H4) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · no exit walked, rung closed (H6; expected 0) — of attempts | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) | 0 (0.0 %) |
| · filled — of attempts | 782 (100.0 %) | 623 (100.0 %) | 410 (98.8 %) | 1815 (99.7 %) |
| rungs dead after a gate refusal (H2) | 0 | 0 | 0 | 0 |
| rungs dead after a cap refusal, cap mode 0 (H4) | 0 | 0 | 0 | 0 |
| grid seconds the dead rungs stay closed | 0 | 0 | 0 | 0 |
| filled rungs not re-armed (H5: re-entry off, or the exit not at the centre) — of fills | 84 (10.7 %) | 77 (12.4 %) | 55 (13.4 %) | 216 (11.9 %) |

Phase band, month % of D0 (min / median / max over the phases): October 2026 53.37 / 60.78 / 66.04; November 2026 31.95 / 37.61 / 45.67; December 1–18 2026 18.84 / 25.58 / 35.96; 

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

Refusal counters: not in this book (schema < 3, or it lacks some of the `d_*` columns this reducer reads: a book of the first 26-column counter set).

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

Refusal counters: not in this book (schema < 3, or it lacks some of the `d_*` columns this reducer reads: a book of the first 26-column counter set).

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

Refusal counters: not in this book (schema < 3, or it lacks some of the `d_*` columns this reducer reads: a book of the first 26-column counter set).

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

Refusal counters: not in this book (schema < 3, or it lacks some of the `d_*` columns this reducer reads: a book of the first 26-column counter set).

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

Refusal counters: not in this book (schema < 3, or it lacks some of the `d_*` columns this reducer reads: a book of the first 26-column counter set).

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

Refusal counters: not in this book (schema < 3, or it lacks some of the `d_*` columns this reducer reads: a book of the first 26-column counter set).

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

Refusal counters: not in this book (schema < 3, or it lacks some of the `d_*` columns this reducer reads: a book of the first 26-column counter set).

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

Refusal counters: not in this book (schema < 3, or it lacks some of the `d_*` columns this reducer reads: a book of the first 26-column counter set).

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

Refusal counters: not in this book (schema < 3, or it lacks some of the `d_*` columns this reducer reads: a book of the first 26-column counter set).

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

Refusal counters: not in this book (schema < 3, or it lacks some of the `d_*` columns this reducer reads: a book of the first 26-column counter set).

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
- `edge:0` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (23.12 %); worst 3-month stretch 95.76 % of D0; best month October 2026 (4344.93 $) and the sum without it 5231.22 $ (total 9576.15 $); net without the best day 8733.49 $; перехай carried across the months: 2026-10 6, 2026-11 10, 2026-12 6.
- `edge:1` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (6.51 %); worst 3-month stretch 63.10 % of D0; best month October 2026 (4784.26 $) and the sum without it 1525.95 $ (total 6310.20 $); net without the best day 5381.13 $; перехай carried across the months: 2026-10 8, 2026-11 27, 2026-12 12 (open).
- `edge:2` phase 750 tune: months ≥ 0: 2 of 3; months ≥ 3 %: 2 of 3; worst month November 2026 (-4.27 %); worst 3-month stretch 65.50 % of D0; best month October 2026 (5275.15 $) and the sum without it 1274.37 $ (total 6549.53 $); net without the best day 5529.26 $; перехай carried across the months: 2026-10 7, 2026-11 29 (open), 2026-12 17.
- `edge:3` phase 750 tune: months ≥ 0: 2 of 3; months ≥ 3 %: 2 of 3; worst month November 2026 (-1.11 %); worst 3-month stretch 73.73 % of D0; best month October 2026 (6213.34 $) and the sum without it 1160.11 $ (total 7373.44 $); net without the best day 6347.99 $; перехай carried across the months: 2026-10 7, 2026-11 29 (open), 2026-12 17.
- `edge:4` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (15.21 %); worst 3-month stretch 103.12 % of D0; best month October 2026 (6956.55 $) and the sum without it 3355.40 $ (total 10311.95 $); net without the best day 9529.57 $; перехай carried across the months: 2026-10 4, 2026-11 17, 2026-12 11.
- `edge:5` phase 750 tune: months ≥ 0: 2 of 3; months ≥ 3 %: 2 of 3; worst month November 2026 (-2.01 %); worst 3-month stretch 88.07 % of D0; best month October 2026 (6306.47 $) and the sum without it 2500.53 $ (total 8807.00 $); net without the best day 8011.33 $; перехай carried across the months: 2026-10 7, 2026-11 29 (open), 2026-12 3.
- `edge:6` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (4.98 %); worst 3-month stretch 96.18 % of D0; best month October 2026 (6874.02 $) and the sum without it 2744.16 $ (total 9618.18 $); net without the best day 8761.34 $; перехай carried across the months: 2026-10 6, 2026-11 27, 2026-12 4.
- `edge:7` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (26.19 %); worst 3-month stretch 94.75 % of D0; best month October 2026 (3702.27 $) and the sum without it 5772.88 $ (total 9475.15 $); net without the best day 8298.64 $; перехай carried across the months: 2026-10 5, 2026-11 13, 2026-12 3.
- `edge:8` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (24.31 %); worst 3-month stretch 101.25 % of D0; best month October 2026 (4976.26 $) and the sum without it 5148.58 $ (total 10124.84 $); net without the best day 8755.17 $; перехай carried across the months: 2026-10 5, 2026-11 7, 2026-12 10.
- `edge:9` phase 500 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (25.14 %); worst 3-month stretch 99.54 % of D0; best month December 1–18 2026 (4005.56 $) and the sum without it 5948.38 $ (total 9953.94 $); net without the best day 8569.88 $; перехай carried across the months: 2026-10 7, 2026-11 7, 2026-12 2.
- `edge:10` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (7.66 %); worst 3-month stretch 68.58 % of D0; best month October 2026 (4641.48 $) and the sum without it 2216.26 $ (total 6857.74 $); net without the best day 5928.67 $; перехай carried across the months: 2026-10 8, 2026-11 16, 2026-12 12.
- `edge:11` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (9.69 %); worst 3-month stretch 68.26 % of D0; best month October 2026 (4585.93 $) and the sum without it 2239.65 $ (total 6825.57 $); net without the best day 5833.00 $; перехай carried across the months: 2026-10 8, 2026-11 27, 2026-12 12.
- `edge:12` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 2 of 3; worst month November 2026 (0.50 %); worst 3-month stretch 73.19 % of D0; best month October 2026 (5910.84 $) and the sum without it 1407.90 $ (total 7318.73 $); net without the best day 6306.43 $; перехай carried across the months: 2026-10 9, 2026-11 29 (open), 2026-12 15.
- `edge:13` phase 500 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (14.88 %); worst 3-month stretch 106.22 % of D0; best month October 2026 (6199.43 $) and the sum without it 4422.43 $ (total 10621.86 $); net without the best day 9805.23 $; перехай carried across the months: 2026-10 3, 2026-11 15, 2026-12 3.
- `edge:14` phase 750 tune: months ≥ 0: 2 of 3; months ≥ 3 %: 2 of 3; worst month November 2026 (-0.45 %); worst 3-month stretch 89.23 % of D0; best month October 2026 (6284.60 $) and the sum without it 2638.26 $ (total 8922.86 $); net without the best day 8134.40 $; перехай carried across the months: 2026-10 7, 2026-11 29 (open), 2026-12 4.
- `edge:15` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (6.59 %); worst 3-month stretch 98.38 % of D0; best month October 2026 (6706.90 $) and the sum without it 3131.11 $ (total 9838.01 $); net without the best day 8994.76 $; перехай carried across the months: 2026-10 6, 2026-11 23, 2026-12 5.
- `edge:16` phase 500 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (22.29 %); worst 3-month stretch 98.36 % of D0; best month October 2026 (4146.18 $) and the sum without it 5690.05 $ (total 9836.23 $); net without the best day 8506.13 $; перехай carried across the months: 2026-10 7, 2026-11 11, 2026-12 3.
- `edge:17` phase 500 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (25.45 %); worst 3-month stretch 100.65 % of D0; best month December 1–18 2026 (3813.41 $) and the sum without it 6251.83 $ (total 10065.24 $); net without the best day 8634.01 $; перехай carried across the months: 2026-10 7, 2026-11 6, 2026-12 2.
- `edge:18` phase 500 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (25.49 %); worst 3-month stretch 98.00 % of D0; best month December 1–18 2026 (3800.29 $) and the sum without it 5999.31 $ (total 9799.60 $); net without the best day 8435.42 $; перехай carried across the months: 2026-10 7, 2026-11 6, 2026-12 2.
- `edge:19` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (5.95 %); worst 3-month stretch 75.05 % of D0; best month October 2026 (3943.37 $) and the sum without it 3562.09 $ (total 7505.46 $); net without the best day 6709.84 $; перехай carried across the months: 2026-10 5, 2026-11 9, 2026-12 10.
- `edge:20` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (12.33 %); worst 3-month stretch 73.17 % of D0; best month October 2026 (4550.12 $) and the sum without it 2767.22 $ (total 7317.34 $); net without the best day 6392.85 $; перехай carried across the months: 2026-10 9, 2026-11 27, 2026-12 12.
- `edge:21` phase 500 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (9.71 %); worst 3-month stretch 74.72 % of D0; best month October 2026 (4475.61 $) and the sum without it 2996.54 $ (total 7472.16 $); net without the best day 6681.21 $; перехай carried across the months: 2026-10 6, 2026-11 29, 2026-12 4.
- `edge:22` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (12.30 %); worst 3-month stretch 107.10 % of D0; best month October 2026 (6330.02 $) and the sum without it 4379.93 $ (total 10709.94 $); net without the best day 10000.61 $; перехай carried across the months: 2026-10 4, 2026-11 4, 2026-12 11.
- `edge:23` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (14.50 %); worst 3-month stretch 95.75 % of D0; best month October 2026 (5525.02 $) and the sum without it 4050.42 $ (total 9575.44 $); net without the best day 8806.00 $; перехай carried across the months: 2026-10 7, 2026-11 19, 2026-12 3.
- `edge:24` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (22.28 %); worst 3-month stretch 101.99 % of D0; best month October 2026 (4743.08 $) and the sum without it 5455.54 $ (total 10198.62 $); net without the best day 9412.10 $; перехай carried across the months: 2026-10 6, 2026-11 9, 2026-12 4.
- `edge:25` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (24.70 %); worst 3-month stretch 92.94 % of D0; best month October 2026 (3640.47 $) and the sum without it 5653.30 $ (total 9293.76 $); net without the best day 8135.20 $; перехай carried across the months: 2026-10 6, 2026-11 11, 2026-12 5.
- `edge:26` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (26.91 %); worst 3-month stretch 97.07 % of D0; best month October 2026 (3763.77 $) and the sum without it 5943.09 $ (total 9706.86 $); net without the best day 8423.54 $; перехай carried across the months: 2026-10 7, 2026-11 8, 2026-12 7.
- `edge:27` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (28.23 %); worst 3-month stretch 97.97 % of D0; best month October 2026 (3618.56 $) and the sum without it 6178.84 $ (total 9797.40 $); net without the best day 8547.46 $; перехай carried across the months: 2026-10 6, 2026-11 7, 2026-12 2.
- `edge:28` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (14.42 %); worst 3-month stretch 76.20 % of D0; best month October 2026 (4424.45 $) and the sum without it 3195.64 $ (total 7620.09 $); net without the best day 6997.59 $; перехай carried across the months: 2026-10 5, 2026-11 23, 2026-12 7.
- `edge:29` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (13.08 %); worst 3-month stretch 75.39 % of D0; best month October 2026 (4631.93 $) and the sum without it 2906.88 $ (total 7538.81 $); net without the best day 6891.32 $; перехай carried across the months: 2026-10 7, 2026-11 27, 2026-12 6.
- `edge:30` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (10.49 %); worst 3-month stretch 74.15 % of D0; best month October 2026 (3929.11 $) and the sum without it 3485.81 $ (total 7414.92 $); net without the best day 6694.99 $; перехай carried across the months: 2026-10 6, 2026-11 14, 2026-12 8.
- `edge:31` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (11.16 %); worst 3-month stretch 99.56 % of D0; best month October 2026 (6102.17 $) and the sum without it 3854.12 $ (total 9956.29 $); net without the best day 9138.34 $; перехай carried across the months: 2026-10 4, 2026-11 4, 2026-12 11.
- `edge:32` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (19.92 %); worst 3-month stretch 94.27 % of D0; best month October 2026 (4127.42 $) and the sum without it 5299.65 $ (total 9427.07 $); net without the best day 8736.59 $; перехай carried across the months: 2026-10 7, 2026-11 9, 2026-12 9.
- `edge:33` phase 250 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (20.54 %); worst 3-month stretch 99.55 % of D0; best month October 2026 (4567.27 $) and the sum without it 5387.47 $ (total 9954.74 $); net without the best day 9247.61 $; перехай carried across the months: 2026-10 7, 2026-11 9, 2026-12 6.
- `edge:34` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (23.94 %); worst 3-month stretch 91.27 % of D0; best month October 2026 (4249.13 $) and the sum without it 4878.18 $ (total 9127.31 $); net without the best day 8382.33 $; перехай carried across the months: 2026-10 6, 2026-11 14, 2026-12 3.
- `edge:35` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (24.50 %); worst 3-month stretch 100.41 % of D0; best month October 2026 (4733.42 $) and the sum without it 5307.96 $ (total 10041.38 $); net without the best day 9206.60 $; перехай carried across the months: 2026-10 7, 2026-11 10, 2026-12 6.
- `edge:36` phase 750 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (36.12 %); worst 3-month stretch 132.83 % of D0; best month October 2026 (5273.82 $) and the sum without it 8008.97 $ (total 13282.79 $); net without the best day 11575.90 $; перехай carried across the months: 2026-10 7, 2026-11 5, 2026-12 5.
- `edge:37` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month November 2026 (14.40 %); worst 3-month stretch 64.83 % of D0; best month October 2026 (3478.36 $) and the sum without it 3004.90 $ (total 6483.25 $); net without the best day 5969.82 $; перехай carried across the months: 2026-10 3, 2026-11 10, 2026-12 5.
- `edge:38` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (19.42 %); worst 3-month stretch 94.47 % of D0; best month October 2026 (5048.70 $) and the sum without it 4398.79 $ (total 9447.49 $); net without the best day 8679.42 $; перехай carried across the months: 2026-10 6, 2026-11 5, 2026-12 10.
- `edge:39` phase 0 tune: months ≥ 0: 3 of 3; months ≥ 3 %: 3 of 3; worst month December 1–18 2026 (18.84 %); worst 3-month stretch 116.83 % of D0; best month October 2026 (6603.81 $) and the sum without it 5079.51 $ (total 11683.33 $); net without the best day 10258.87 $; перехай carried across the months: 2026-10 5, 2026-11 5, 2026-12 11.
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

Trial count of the registration: 67941 (stage 1 16 384 + 1b 492 + 2 46 875 + stage 3 4 190, SPEC § 2). Realised in `cells.tsv`: 44838 cells of the tune stages (s1, s1b, s2, ring, controls, edge), 0 of stage 3; distinct fill sets (hash of the `fp_in` series) among the tune cells: 41437; distinct `canon` strings (the same trial counted once): 44829. Label: «best of ≤ 3 carried, selected from 44838 tune cells (distinct fill sets: 41437)».
