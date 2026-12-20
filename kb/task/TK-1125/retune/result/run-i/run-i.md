# TK-1125 retune run I — the edges of run H's best book (tune months only, Feb – Jul unread)

Cells 40 = 1 re-run of run H's best book + 35 grid cells (E1 {45, 60, 90, 120} s × K2 f {0.03, 0.06, 0.125} × K3 {1.5, 2, 2.5} σ, E11 0) + 4 one-axis cells (E6 0.25 / 0.75, K4 1 200 / 3 600 s); 40 distinct base strings, **40 distinct books** (the book's fingerprint `fp_all` over every part and block; измерено). Units in words; S = the reducer's score (SPEC § 6.2); % of D0 = 10 000 $ for the calendar block (October 31 d, November 30 d, Dec 1-18 18 d). Under В-350 only (a), (e), (p) reject; (b), (c), (d), (h) are labels.

## 0. Equality: the cells that re-run a cell of run H (matched by the base string; all book columns except the cell id)

Compared: 53 columns present in both books; run I is book schema v3, run H wrote v2, so the 31 refusal counters (d_calls, d_st5_sel, d_st5_rg …) exist only in run I.

| run I cell | run H cell | book rows (part × block) | byte-equal rows | differing columns | S run I | S run H |
|---|---|---|---|---|---|---|
| edge:0 | edge:2 | 12 | 5 | net_bps_fill: 4 rows, max abs diff 4.26e-14, end_net: 3 rows, max abs diff 5.68e-14 | 29.0108 | 29.0108 |
| edge:34 | edge:1 | 12 | 5 | net_bps_fill: 7 rows, max abs diff 4.26e-14, end_net: 4 rows, max abs diff 1.14e-13 | 26.9113 | 26.9113 |
| edge:35 | edge:3 | 12 | 3 | net_bps_fill: 6 rows, max abs diff 5.68e-14, end_net: 4 rows, max abs diff 1.14e-13 | 27.7164 | 27.7164 |

## 1. Which bars reject and which label (В-350), over the 40 cells

| bar | in this run | cells failing | positions in those cells (3 tune months, median phase) | net $ in those cells (tune; alternatives, a size indicator) | the first 6 by S (cell ids) | highest S among them |
|---|---|---|---|---|---|---|
| (a) net $ < 0 in a tune block of some phase | REJECTS | 9 of 40 | 8484 of 36756 | 75,531 of 370,780 | 14, 5, 13, 11, 2, 4 | 2.03 |
| (e) peak open notional above D0 = 10 000 $ | REJECTS | 1 of 40 | 947 of 36756 | 12,285 of 370,780 | 39 | 30.48 |
| (p) a phase the header lists has no rows | REJECTS | 0 of 40 | 0 of 36756 | 0 of 370,780 | — | — |
| (b) positions per 30 days < 100 in some tune block of some phase | label | 0 of 40 | 0 of 36756 | 0 of 370,780 | — | — |
| (c) net $ without the 3 best coins < 0 | label | 0 of 40 | 0 of 36756 | 0 of 370,780 | — | — |
| (d) end-of-tape exits > 5 % of fills or > 10 % of |net| | label | 40 of 40 | 36756 of 36756 | 370,780 of 370,780 | 36, 26, 39, 0, 35, 38 | 41.85 |
| (h) net $ per 1 000 $ of mean open notional < 0.9 × the live control's | label | 40 of 40 | 36756 of 36756 | 370,780 of 370,780 | 36, 26, 39, 0, 35, 38 | 41.85 |

Rejected by (a) / (e) / (p): 10 of 40 cells (1, 10, 11, 13, 14, 2, 3, 39, 4, 5); eligible 30. Peak open notional as a share of D0 (max over phases and blocks): min 0.40, median 0.60, max 1.35.

## 2. The top 5 distinct books by S among the cells that pass (a), (e), (p)

Row 0 re-runs run H's best book (E11 0, E12 2 880, E1 120, K2 0.125, K3 2, E6 0.5, K4 1 800); a run-I cell above it by more than the larger phase band of the lowest block is «improves on run H's best» (rule written in the amendment, a label).

| rank | E1 (s) | K2 (f) | K3 (σ) | E6 (s) | K4 (s) | S | lowest block | phase band of it, % | positions (3 tune months) | net $ (tune) | pos/30d min | October | November | Dec 1-18 | labels failing | peak open / D0 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1: edge:36 | 120 | 0.125 | 2 | 0.25 | 1800 | 41.85 | November | 2.73 | 1557 | 13433 | 546 | 642 · 48.31 · 22.98 (24.31) · 74.2 · 5 | 560 · 44.57 · 13.12 (14.44) · 72.7 · 4 | 356 · 40.69 · 11.62 (12.92) · 76.0 · 4 | (d) (h) | 0.80 |
| 2: edge:26 | 90 | 0.125 | 2 | 0.5 | 1800 | 30.48 | November | 2.74 | 915 | 9938 | 300 | 388 · 38.44 · 9.64 (12.22) · 76.8 · 3 | 317 · 31.85 · 5.91 (6.42) · 73.6 · 4 | 212 · 25.44 · 5.57 (7.62) · 76.4 · 4 | (d) (h) | 0.60 |
| 3: edge:0 (= run H's best) | 120 | 0.125 | 2 | 0.5 | 1800 | 29.01 | November | 3.91 | 874 | 9853 | 288 | 370 · 40.82 · 9.68 (12.28) · 76.7 · 4 | 302 · 30.97 · 5.96 (6.55) · 74.4 · 4 | 204 · 23.43 · 4.60 (7.40) · 77.2 · 4 | (d) (h) | 0.50 |
| 4: edge:35 | 120 | 0.125 | 2.5 | 0.5 | 1800 | 27.72 | November | 6.39 | 884 | 10127 | 293 | 373 · 42.09 · 9.68 (10.19) · 77.1 · 3 | 304 · 30.91 · 6.28 (8.57) · 73.4 · 4 | 204 · 25.22 · 4.64 (6.73) · 76.9 · 4 | (d) (h) | 0.50 |
| 5: edge:38 | 120 | 0.125 | 2 | 0.5 | 1200 | 27.59 | November | 6.44 | 830 | 9506 | 281 | 354 · 39.00 · 9.56 (10.77) · 76.3 · 4 | 288 · 30.81 · 5.91 (7.85) · 77.0 · 4 | 188 · 19.82 · 4.83 (5.80) · 74.9 · 4 | (d) (h) | 0.55 |
| ctrl:0 (live R3) | — | — | — | — | — | 2.38 | December | 7.93 |  | 4408 | 560 | 592 · 27.87 · 4.84 (5.41) · 74.2 · 4 | 688 · 10.15 · 6.58 (7.51) · 69.9 · 4 | 359 · 5.32 · 7.15 (10.14) · 71.4 · 4 |  |  |
| ctrl:1 (live R2) | — | — | — | — | — | 3.15 | November | 5.76 |  | 5003 | 618 | 644 · 32.47 · 4.88 (5.01) · 74.7 · 5 | 752 · 6.03 · 8.24 (9.01) · 69.3 · 4 | 396 · 10.55 · 5.53 (8.78) · 72.5 · 4 |  |  |
| `s2:3916` (the centre of run H) | — | — | — | — | — | 7.28 | November | 3.46 |  | 5213 | 180 | 288 · 24.02 · 4.07 (4.94) · 79.1 · 3 | 188 · 9.01 · 3.65 (3.93) · 72.8 · 4 | 130 · 15.61 · 2.67 (5.48) · 72.8 · 2 |  |  |

Month cell = positions · % of D0 · realised drawdown % of D0 (median phase) · win rate % · longest loss run (median over the 4 phases). The drawdown here is **realised, median phase, each month from 0 — a floor**; the worst phase and the marked measures are in the drawdown section.

## 3. The calendar months in full (% of D0 with the min … max over the 4 phases; dd = realised drawdown, median phase (worst phase), % of D0 and % of the book's own peak open notional)

| cell | peak open $ (max) | October positions | October % of D0 (band) | October % of peak open | dd % D0 (worst phase) | dd % peak open | wr % | loss run | November positions | November % of D0 (band) | November % of peak open | dd % D0 (worst phase) | dd % peak open | wr % | loss run | Dec 1-18 positions | Dec 1-18 % of D0 (band) | Dec 1-18 % of peak open | dd % D0 (worst phase) | dd % peak open | wr % | loss run |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1: edge:36 | 8,000 | 642 | 48.31 (43.2 … 69.3) | 60.4 | 22.98 (24.31) | 28.73 | 74.2 | 5 (6) | 560 | 44.57 (44.0 … 45.5) | 55.7 | 13.12 (14.44) | 16.40 | 72.7 | 4 (5) | 356 | 40.69 (36.1 … 48.0) | 50.9 | 11.62 (12.92) | 14.53 | 76.0 | 4 (5) |
| 2: edge:26 | 6,000 | 388 | 38.44 (33.9 … 46.5) | 64.1 | 9.64 (12.22) | 16.06 | 76.8 | 3 (4) | 317 | 31.85 (30.1 … 33.1) | 53.1 | 5.91 (6.42) | 9.85 | 73.6 | 4 (5) | 212 | 25.44 (22.8 … 37.7) | 42.4 | 5.57 (7.62) | 9.28 | 76.4 | 4 (6) |
| 3: edge:0 | 5,000 | 370 | 40.82 (36.4 … 48.6) | 81.6 | 9.68 (12.28) | 19.36 | 76.7 | 4 (4) | 302 | 30.97 (29.2 … 33.1) | 61.9 | 5.96 (6.55) | 11.92 | 74.4 | 4 (5) | 204 | 23.43 (22.7 … 33.1) | 46.9 | 4.60 (7.40) | 9.20 | 77.2 | 4 (5) |
| 4: edge:35 | 5,000 | 373 | 42.09 (36.0 … 51.2) | 84.2 | 9.68 (10.19) | 19.35 | 77.1 | 3 (3) | 304 | 30.91 (27.0 … 33.4) | 61.8 | 6.28 (8.57) | 12.56 | 73.4 | 4 (4) | 204 | 25.22 (24.5 … 32.9) | 50.4 | 4.64 (6.73) | 9.28 | 76.9 | 4 (4) |
| 5: edge:38 | 5,500 | 354 | 39.00 (32.0 … 50.5) | 70.9 | 9.56 (10.77) | 17.39 | 76.3 | 4 (5) | 288 | 30.81 (24.6 … 34.6) | 56.0 | 5.91 (7.85) | 10.75 | 77.0 | 4 (4) | 188 | 19.82 (19.4 … 31.2) | 36.0 | 4.83 (5.80) | 8.78 | 74.9 | 4 (5) |
| ctrl:0 |  | 592 | 27.87 (26.1 … 29.4) |  | 4.84 (5.41) |  | 74.2 | 4 (7) | 688 | 10.15 (6.1 … 14.1) |  | 6.58 (7.51) |  | 69.9 | 4 (6) | 359 | 5.32 (3.3 … 13.4) |  | 7.15 (10.14) |  | 71.4 | 4 (4) |
| ctrl:1 |  | 644 | 32.47 (29.3 … 35.8) |  | 4.88 (5.01) |  | 74.7 | 5 (6) | 752 | 6.03 (2.0 … 7.8) |  | 8.24 (9.01) |  | 69.3 | 4 (5) | 396 | 10.55 (6.9 … 17.5) |  | 5.53 (8.78) |  | 72.5 | 4 (5) |
| s2:3916 |  | 288 | 24.02 (21.0 … 33.6) |  | 4.07 (4.94) |  | 79.1 | 3 (3) | 188 | 9.01 (7.7 … 11.2) |  | 3.65 (3.93) |  | 72.8 | 4 (5) | 130 | 15.61 (10.7 … 19.1) |  | 2.67 (5.48) |  | 72.8 | 2 (3) |

**The gain over run H's best, on D0 and on each book's own peak open notional** (month net, median phase): on D0 = 10 000 $ October +7.5 pp, November +13.6 pp, Dec 1-18 +17.3 pp; on the own peak open (8,000 $ against 5,000 $) October -21.2 pp, November -6.2 pp, Dec 1-18 +4.0 pp. The best cell carries 1.60 × the peak open notional of run H's best; part of its gain on D0 is more money at risk, not more money per unit at risk.

run H rank 7 (E1 180, K2 0.25, K3 2.5; run H cell 18): S 25.99, lowest block November, peak open 5,000 $ (0.50 of D0); months (positions · % · dd · wr · loss run): October 352 · 40.52 · 10.96 (11.96) · 77.3 · 4; November 286 · 29.60 · 4.66 (5.31) · 75.7 · 4; Dec 1-18 193 · 20.63 · 4.21 (7.26) · 77.9 · 3.

## 4. Is the best still at an edge?

| centre of the cross | axis | range tried in this run | level at the centre | sits at | the cells that differ from the centre in this axis only (level: S, flags a e p; 1 = pass) |
|---|---|---|---|---|---|
| edge:36 (best cell) | E1 — burst window W (s) | 45 … 120 (4 levels) | 120 | high edge | not run (the one-axis cells of this run are cut at the row-0 plane: E6 0.5, K4 1 800) |
| edge:36 (best cell) | K2 — exit-memory factor f | 0.03 … 0.125 (3 levels) | 0.125 | high edge | not run (the one-axis cells of this run are cut at the row-0 plane: E6 0.5, K4 1 800) |
| edge:36 (best cell) | K3 — innovation clip (sigma) | 1.5 … 2.5 (3 levels) | 2 | interior | not run (the one-axis cells of this run are cut at the row-0 plane: E6 0.5, K4 1 800) |
| edge:36 (best cell) | E6 — ladder scale s | 0.25 … 0.75 (3 levels) | 0.25 | low edge | 0.25: S 41.85 111, 0.5: S 29.01 111, 0.75: S 12.97 111 |
| edge:36 (best cell) | K4 — sigma window NW (s) | 1200 … 3600 (3 levels) | 1800 | interior | not run (the one-axis cells of this run are cut at the row-0 plane: E6 0.5, K4 1 800) |
| edge:0 (run H's best, row 0) | E1 — burst window W (s) | 45 … 120 (4 levels) | 120 | high edge | 45: S 19.06 111, 60: S 22.66 111, 90: S 30.48 111, 120: S 29.01 111 |
| edge:0 (run H's best, row 0) | K2 — exit-memory factor f | 0.03 … 0.125 (3 levels) | 0.125 | high edge | 0.03: S 13.65 111, 0.06: S 14.21 111, 0.125: S 29.01 111 |
| edge:0 (run H's best, row 0) | K3 — innovation clip (sigma) | 1.5 … 2.5 (3 levels) | 2 | interior | 1.5: S 26.91 111, 2: S 29.01 111, 2.5: S 27.72 111 |
| edge:0 (run H's best, row 0) | E6 — ladder scale s | 0.25 … 0.75 (3 levels) | 0.5 | interior | 0.25: S 41.85 111, 0.5: S 29.01 111, 0.75: S 12.97 111 |
| edge:0 (run H's best, row 0) | K4 — sigma window NW (s) | 1200 … 3600 (3 levels) | 1800 | interior | 1200: S 27.59 111, 1800: S 29.01 111, 3600: S 30.48 101 |

Against the rule of the amendment: the best cell improves on run H's best: S 41.85 against 29.01, difference +12.84; phase band of the lowest block 2.73 (best) / 3.91 (run H's best). A label, not a verdict.

## 5. S by level of each axis of the 3-axis grid (eligible cells of the 36: the re-run + 35; median and best S)

| axis | level | eligible cells | median S | best S | best cell id |
|---|---|---|---|---|---|
| E1 | 45 | 4 | 16.12 | 19.06 | 8 |
| E1 | 60 | 5 | 18.51 | 22.66 | 17 |
| E1 | 90 | 9 | 15.63 | 30.48 | 26 |
| E1 | 120 | 9 | 14.21 | 29.01 | 0 |
| K2 | 0.03 | 7 | 11.85 | 13.65 | 29 |
| K2 | 0.06 | 8 | 12.86 | 18.06 | 24 |
| K2 | 0.125 | 12 | 24.74 | 30.48 | 26 |
| K3 | 1.5 | 8 | 13.24 | 27.27 | 25 |
| K3 | 2 | 8 | 17.34 | 30.48 | 26 |
| K3 | 2.5 | 11 | 15.87 | 27.72 | 35 |

## 6. The labels (d) and (h) of the top 5 and the controls: end-of-tape exits and money per open notional (3 tune months, median phase)

| book | fills | end-of-tape exits | % of fills | net $ | net $ of the end-of-tape exits | % of |net| | net $ per 1 000 $ of mean open notional | labels (d) (h) |
|---|---|---|---|---|---|---|---|---|
| 1: edge:36 | 4054 | 142 | 3.5 | 13,433 | -3,664 | 27.3 | 72,700 | (d)(h) |
| 2: edge:26 | 1839 | 67 | 3.6 | 9,938 | -1,606 | 16.2 | 119,091 | (d)(h) |
| 3: edge:0 | 1746 | 64 | 3.7 | 9,853 | -1,325 | 13.4 | 122,090 | (d)(h) |
| 4: edge:35 | 1754 | 76 | 4.4 | 10,127 | -1,663 | 16.4 | 117,144 | (d)(h) |
| 5: edge:38 | 1669 | 38 | 2.3 | 9,506 | -1,006 | 10.6 | 137,514 | (d)(h) |
| ctrl:0 |  |  |  |  |  |  | 219,277 |  |
| ctrl:1 |  |  |  |  |  |  | 210,354 |  |

## 6c. The N = 20 twin beside every finalist (E9 = topn 20 instead of 25; his notion is «топ 20», 25 is ours; every other axis equal)

Twin cells: every base string equals the finalist's with `topn=20` in place of `topn=25`: yes (checked for the 6 finalists whose base string this run holds). The reducer pass over the twins only: srv `/data/tk1125/retune-i/n20/(registered, label)` (the same pool and bars as the main pass; the twins are the only cells of the `edge` stage there).

| finalist | S (N = 25) | S (N = 20) | difference | net $ N = 25 | net $ N = 20 | pos/30d min (N = 20) | lowest block (N = 20) | October (N = 20) | November (N = 20) | Dec 1-18 (N = 20) | labels failing (N = 20) | (a)(e)(p) at N = 20, 1 = pass |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| edge:36 | 41.85 | 36.99 | -4.86 | 13433 | 12956 | 533 | October | 628 · 43.32 · 22.98 (25.00) · 73.8 · 5 | 546 · 44.87 · 13.41 (14.85) · 73.1 · 4 | 346 · 41.08 · 11.58 (12.49) · 76.6 · 4 | (d) (h) | 111 |
| edge:26 | 30.48 | 29.08 | -1.40 | 9938 | 9640 | 289 | November | 380 · 35.35 · 10.00 (12.22) · 76.5 · 3 | 308 · 31.29 · 6.22 (6.65) · 74.0 · 4 | 208 · 25.69 · 5.54 (7.62) · 77.1 · 4 | (d) (h) | 111 |
| edge:0 | 29.01 | 28.30 | -0.71 | 9853 | 9549 | 277 | November | 363 · 38.31 · 9.69 (12.28) · 76.4 · 4 | 292 · 30.43 · 6.25 (6.78) · 74.8 · 4 | 200 · 23.62 · 4.60 (7.40) · 78.2 · 4 | (d) (h) | 111 |
| edge:35 | 27.72 | 26.83 | -0.89 | 10127 | 9749 | 281 | November | 366 · 39.56 · 9.69 (10.19) · 76.8 · 3 | 295 · 29.80 · 6.45 (8.81) · 73.4 · 4 | 199 · 25.39 · 4.62 (6.73) · 77.3 · 4 | (d) (h) | 111 |
| edge:38 | 27.59 | 26.35 | -1.24 | 9506 | 9238 | 268 | November | 348 · 36.78 · 9.56 (11.01) · 75.8 · 4 | 278 · 30.23 · 6.07 (8.22) · 77.9 · 4 | 184 · 20.22 · 4.76 (5.80) · 75.5 · 4 | (d) (h) | 111 |
| run H rank 7 (run H cell 18) | 25.99 | 24.60 | -1.39 | 9209 | 8860 | 266 | November | 346 · 38.11 · 11.18 (11.96) · 77.1 · 4 | 277 · 28.35 · 4.66 (5.31) · 75.6 · 4 | 188 · 20.92 · 4.21 (7.22) · 78.5 · 2 | none | 111 |
| `s2:3916` | 7.28 | 6.53 | -0.75 | 5213 | 4893 | 171 | November | 280 · 21.94 · 4.13 (4.97) · 79.1 · 3 | 180 · 8.24 · 3.65 (4.48) · 72.4 · 4 | 129 · 15.87 · 2.67 (5.48) · 73.3 · 2 | none | 111 |

Order of the five run-I finalists by S: N = 25 edge:36 > edge:26 > edge:0 > edge:35 > edge:38; N = 20 edge:36 > edge:26 > edge:0 > edge:35 > edge:38; **same order**.

