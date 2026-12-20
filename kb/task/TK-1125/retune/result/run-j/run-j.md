# TK-1125 retune run J — below E6 0.25 around run I's best book, scored on D0 and on the book's own peak open (tune months only, Feb – Jul unread)

Cells 33 = 32 (E6 {0.1, 0.15, 0.2, 0.25} × E1 {90, 120} s × K2 f {0.06, 0.125} × K3 {2, 2.5} σ; row 0 = run I's best `edge:36` re-run) + 1 (row 32 = run H's best, E6 0.5); 33 distinct base strings; 33 distinct books (the book's fingerprint `fp_all`; измерено). Units in words; S = the reducer's score (SPEC § 6.2); S_own = S × D0 / peak open; % of D0 = 10 000 $ per calendar block (October 31 d, November 30 d, Dec 1-18 18 d). Under В-350 only (a), (e), (p) reject; (b), (c), (d), (h) are labels.

## 0. Checks

**S recomputed from `book.tsv` (`net_pct30`, median over phases of the lowest block minus half the spread) against the reducer's S, all 33 cells: largest difference 4.88e-05** (the amendment: must agree to 4 digits: yes).

| run J cell | run I cell | book rows (part × block) | byte-equal rows | differing columns | S run J | S run I |
|---|---|---|---|---|---|---|
| edge:0 | edge:36 | 12 | 6 | netted_net: 3 rows, max abs diff 2.27e-13, net_bps_fill: 4 rows, max abs diff 2.13e-14, end_net: 1 rows, max abs diff 2.27e-13 | 41.8515 | 41.8515 |
| edge:32 | edge:0 | 12 | 3 | net_bps_fill: 7 rows, max abs diff 8.53e-14, end_net: 4 rows, max abs diff 1.14e-13 | 29.0108 | 29.0108 |

## 1. Which bars reject and which label, over the 33 cells

| bar | in this run | cells failing | the first 8 by S (cell ids) |
|---|---|---|---|
| (a) net $ < 0 in a tune block of some phase | REJECTS | 0 of 33 | — |
| (e) peak open notional above D0 = 10 000 $ | REJECTS | 22 of 33 | 11, 15, 16, 12, 8, 4, 10, 7 |
| (p) a phase the header lists has no rows | REJECTS | 0 of 33 | — |
| (b) positions per 30 days < 100 in some tune block of some phase | label | 0 of 33 | — |
| (c) net $ without the 3 best coins < 0 | label | 0 of 33 | — |
| (d) end-of-tape exits > 5 % of fills or > 10 % of |net| | label | 33 of 33 | 0, 27, 31, 23, 11, 15, 19, 28 |
| (h) net $ per 1 000 $ of mean open notional < 0.9 × the live control's | label | 33 of 33 | 0, 27, 31, 23, 11, 15, 19, 28 |

Rejected by (a) / (e) / (p): 22 of 33 cells (1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 21, 22, 26, 30); eligible 11. Peak open notional as a share of D0 (max over phases and blocks): min 0.50, median 1.05, max 2.00.

## 2. The top 5 distinct books by S among the cells that pass (a), (e), (p), the best on own peak open, and run H's best

The first 12 by S (eligible cells; cells with the same book are listed once in the marks pass):

| rank by S | cell | E6 s | E1 s | K2 f | K3 σ | S | lowest block | band % | peak open $ | peak / D0 | S_own | rank by S_own | positions | net $ | pos/30d min | labels failing |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | edge:0 (= run I's best) | 0.25 | 120 | 0.125 | 2 | 41.85 | November | 2.73 | 8,000 | 0.80 | 52.31 | 2 | 1557 | 13,433 | 546 | (d)(h) |
| 2 | edge:27 | 0.25 | 90 | 0.125 | 2 | 40.39 | November | 4.19 | 8,000 | 0.80 | 50.49 | 3 | 1593 | 13,387 | 560 | (d)(h) |
| 3 | edge:31 | 0.25 | 120 | 0.125 | 2.5 | 40.08 | November | 7.69 | 8,000 | 0.80 | 50.10 | 4 | 1566 | 14,137 | 548 | (d)(h) |
| 4 | edge:23 | 0.2 | 120 | 0.125 | 2 | 37.80 | November | 7.58 | 9,500 | 0.95 | 39.79 | 6 | 1756 | 13,952 | 626 | (d)(h) |
| 5 | edge:19 | 0.2 | 90 | 0.125 | 2 | 36.54 | October | 8.05 | 9,500 | 0.95 | 38.46 | 7 | 1798 | 14,056 | 638 | (d)(h) |
| 6 | edge:28 | 0.25 | 90 | 0.125 | 2.5 | 36.41 | November | 7.02 | 8,000 | 0.80 | 45.52 | 5 | 1606 | 13,579 | 561 | (d)(h) |
| 7 | edge:24 | 0.2 | 120 | 0.125 | 2.5 | 32.86 | November | 16.35 | 9,000 | 0.90 | 36.51 | 8 | 1778 | 14,530 | 623 | (d)(h) |
| 8 | edge:20 | 0.2 | 90 | 0.125 | 2.5 | 30.50 | November | 16.71 | 9,000 | 0.90 | 33.89 | 9 | 1818 | 14,227 | 637 | (d)(h) |
| 9 | edge:32 (= run H's best) | 0.5 | 120 | 0.125 | 2 | 29.01 | November | 3.91 | 5,000 | 0.50 | 58.02 | 1 | 874 | 9,853 | 288 | (d)(h) |
| 10 | edge:29 | 0.25 | 120 | 0.06 | 2 | 20.05 | November | 17.74 | 10,000 | 1.00 | 20.05 | 10 | 1514 | 11,984 | 532 | (d)(h) |
| 11 | edge:25 | 0.25 | 90 | 0.06 | 2 | 19.62 | November | 17.36 | 10,000 | 1.00 | 19.62 | 11 | 1546 | 11,578 | 542 | (d)(h) |

**Marks pass books (6): edge:0, edge:27, edge:31, edge:23, edge:19, edge:32.** Top 5 distinct by S: edge:0, edge:27, edge:31, edge:23, edge:19; the best S_own: edge:32 (S_own 58.02, S 29.01, peak open 5,000 $); run H's best: edge:32 (S 29.01, S_own 58.02, peak open 5,000 $).

## 3. The calendar months of the marks-pass books (positions · month % of D0 (min … max over the 4 phases) · month % of the book's own peak open · realised drawdown % of D0 (worst phase))

| book | peak open $ | S | S_own | October | November | Dec 1-18 |
|---|---|---|---|---|---|---|
| edge:0 | 8,000 | 41.85 | 52.31 | 642 · 48.31 (43.2 … 69.3) · 60.39 · 22.98 (24.31) | 560 · 44.57 (44.0 … 45.5) · 55.72 · 13.12 (14.44) | 356 · 40.69 (36.1 … 48.0) · 50.86 · 11.62 (12.92) |
| edge:27 | 8,000 | 40.39 | 50.49 | 665 · 44.85 (41.2 … 68.1) · 56.06 · 22.25 (25.24) | 568 · 42.73 (42.5 … 44.1) · 53.41 · 13.33 (14.43) | 368 · 42.70 (36.9 … 52.2) · 53.38 · 11.41 (14.85) |
| edge:31 | 8,000 | 40.08 | 50.10 | 652 · 53.00 (46.7 … 70.4) · 66.25 · 22.97 (24.34) | 556 · 43.92 (38.1 … 45.8) · 54.90 · 12.85 (15.36) | 358 · 45.00 (40.9 … 49.0) · 56.25 · 11.35 (11.70) |
| edge:23 | 9,500 | 37.80 | 39.79 | 726 · 49.56 (42.6 … 66.7) · 52.17 · 27.74 (29.45) | 633 · 44.57 (35.5 … 46.8) · 46.91 · 15.53 (16.33) | 406 · 44.04 (36.9 … 54.7) · 46.36 · 14.55 (17.36) |
| edge:19 | 9,500 | 36.54 | 38.46 | 737 · 45.47 (39.7 … 64.4) · 47.86 · 27.92 (30.54) | 646 · 45.67 (37.2 … 48.7) · 48.08 · 15.30 (16.44) | 416 · 44.68 (33.7 … 56.7) · 47.04 · 14.49 (19.04) |
| edge:32 (run H's best) | 5,000 | 29.01 | 58.02 | 370 · 40.82 (36.4 … 48.6) · 81.64 · 9.68 (12.28) | 302 · 30.97 (29.2 … 33.1) · 61.93 · 5.96 (6.55) | 204 · 23.43 (22.7 … 33.1) · 46.86 · 4.60 (7.40) |

## 4. S by E6 level: the best eligible cell per level on D0 and on the own peak open; does the gain over run H's best hold on the own peak open (rule 3 of the amendment; a label)

| E6 (s) | eligible cells | best by S | its S | its peak open $ | its S_own | best by S_own | its S_own | reading vs run H's best (E6 0.5) |
|---|---|---|---|---|---|---|---|---|
| 0.1 | 0 |  |  |  |  |  |  |  |
| 0.15 | 0 |  |  |  |  |  |  |  |
| 0.2 | 4 | edge:23 | 37.80 | 9,500 | 39.79 | edge:23 | 39.79 (S 37.80, peak 9,500) | improves on D0 / does not hold on own peak open (own gain -18.23, bar 7.98) |
| 0.25 | 6 | edge:0 | 41.85 | 8,000 | 52.31 | edge:0 | 52.31 (S 41.85, peak 8,000) | improves on D0 / does not hold on own peak open (own gain -5.71, bar 7.82) |
| 0.5 | 1 | edge:32 | 29.01 | 5,000 | 58.02 | edge:32 | 58.02 (S 29.01, peak 5,000) | no gain on D0 / does not hold on own peak open (own gain +0.00, bar 7.82) |

## 5. Does the best (by S) sit at an edge of this run's levels

| centre of the cross | axis | range in the grid (E6 without the 0.5 row) | level | sits at | one-axis neighbours (level: S / S_own, flags a e p) |
|---|---|---|---|---|---|
| edge:0 | E6 | 0.1 … 0.25 | 0.25 | high edge | 0.1: S 22.95 / S_own 18.36 101, 0.15: S 37.14 / S_own 35.37 101, 0.2: S 37.80 / S_own 39.79 111, 0.25: S 41.85 / S_own 52.31 111, 0.5: S 29.01 / S_own 58.02 111 |
| edge:0 | E1 | 90 … 120 | 120 | high edge | 90: S 40.39 / S_own 50.49 111, 120: S 41.85 / S_own 52.31 111 |
| edge:0 | K2 | 0.06 … 0.125 | 0.125 | high edge | 0.06: S 20.05 / S_own 20.05 111, 0.125: S 41.85 / S_own 52.31 111 |
| edge:0 | K3 | 2 … 2.5 | 2 | low edge | 2: S 41.85 / S_own 52.31 111, 2.5: S 40.08 / S_own 50.10 111 |

Against rule (2) of the amendment: the best S of this run 41.85 (edge:0) against run I's best 41.85: difference +0.00; larger phase band of the two 2.73 → «does not improve on run I's best» (a label, not a verdict).

## 6. S by level of each axis over the eligible cells (E6 0.5 row excluded; median and best S, and the same on the own peak open)

| axis | level | eligible cells | median S | best S | median S_own | best S_own | median peak open / D0 |
|---|---|---|---|---|---|---|---|
| E6 | 0.2 | 4 | 34.70 | 37.80 | 37.49 | 39.79 | 0.93 |
| E6 | 0.25 | 6 | 38.25 | 41.85 | 47.81 | 52.31 | 0.80 |
| E1 | 90 | 5 | 36.41 | 40.39 | 38.46 | 50.49 | 0.90 |
| E1 | 120 | 5 | 37.80 | 41.85 | 39.79 | 52.31 | 0.90 |
| K2 | 0.06 | 2 | 19.84 | 20.05 | 19.84 | 20.05 | 1.00 |
| K2 | 0.125 | 8 | 37.17 | 41.85 | 42.65 | 52.31 | 0.85 |
| K3 | 2 | 6 | 37.17 | 41.85 | 39.12 | 52.31 | 0.95 |
| K3 | 2.5 | 4 | 34.64 | 40.08 | 41.02 | 50.10 | 0.85 |

