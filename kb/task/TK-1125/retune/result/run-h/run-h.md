# TK-1125 retune run H — the joint grid around `s2:3916` (tune months only, Feb – Jul unread)

Cells 241 = 1 re-run of the centre + 240 grid cells (241 distinct base strings). Units in words; S = the reducer's score (SPEC § 6.2), % of D0 = 10 000 $ for the calendar block (October 31 d, November 30 d, Dec 1-18 18 d); month cell = positions · % of D0 · realised drawdown % of D0 · win rate % · longest loss run (median over the 4 phases). Under В-350 only (a), (e), (p) reject; (b), (c), (d), (h) are labels.

**Distinct results among the 240 grid cells (измерено, the book's fingerprints `fp_in` / `fp_all` over every part and block): 120 distinct fill sets, 120 distinct books.** Two cells with the same book are one trial, not two.

### Is E11 = 1 the same as E11 = 0 at a long arming window? (cells paired by the other three axes E1, K2, K3)

| cells | pairs | same fill set as the E11 = 0 cell | same book as the E11 = 0 cell |
|---|---|---|---|
| E11 = 1, E12 = 2880 min | 60 | 0 of 60 | 0 of 60 |
| E11 = 1, E12 = 4320 min | 60 | 60 of 60 | 60 of 60 |
| E11 = 1, E12 = 5760 min | 60 | 60 of 60 | 60 of 60 |

## 0. Equality: the re-run centre cell against the stored stage-2 rows (all book columns except the cell id)

| re-run cell | stored cell | book rows (part x block) | byte-equal rows | differing columns | S re-run | S stored |
|---|---|---|---|---|---|---|
| edge:0 | s2:3916 | 12 | 6 | net_bps_fill: 6 rows, max abs diff 2.84e-14 | 7.2814 | 7.2814 |

## 1. Which bars reject and which label (В-350), over the grid cells

| bar | in this run | cells failing | positions in those cells (3 tune months, median phase) | net $ in those cells (tune; alternatives, a size indicator) | highest S among them |
|---|---|---|---|---|---|
| (a) net $ < 0 in a tune block of some phase (owner «not minus» per month; every phase / block is ours) | REJECTS | 0 of 240 | 0 of 186088 | 0 of 1,956,486 | — |
| (e) peak open notional above D0 = 10 000 $ (his «без плеча», our value) | REJECTS | 0 of 240 | 0 of 186088 | 0 of 1,956,486 | — |
| (p) a phase the header lists has no rows (structural) | REJECTS | 0 of 240 | 0 of 186088 | 0 of 1,956,486 | — |
| (b) positions per 30 days < 100 in some tune block of some phase (ours) | label | 0 of 240 | 0 of 186088 | 0 of 1,956,486 | — |
| (c) net $ without the 3 best coins < 0 (ours) | label | 0 of 240 | 0 of 186088 | 0 of 1,956,486 | — |
| (d) end-of-tape exits too many: > 5 % of fills or > 10 % of |net| (levels ours, F10; MOVED to a label in this run) | label | 60 of 240 | 45964 of 186088 | 535,923 of 1,956,486 | 29.01 |
| (h) net $ per 1 000 $ of mean open notional < 0.9 x the live control's (ours) | label | 100 of 240 | 76274 of 186088 | 853,340 of 1,956,486 | 29.01 |

Rejected by (a) / (e) / (p): 0 of 240 cells; eligible for the top 10: 240. Peak open notional over the grid cells, max over phases and blocks, as a share of D0: min 0.50, median 0.50, max 0.55; cells above 1.00: 0; the centre 0.50, ctrl:0 0.90, ctrl:1 0.90.

## 2. Top 10 by S among the cells that pass (a), (e), (p), against the centre and both live controls

The literal first 10 cells by S are 4 distinct books (equal cells repeat the same trade list), so the table gives the **top 10 distinct books**; the cells that repeat a row are named in its last column (E11 · E12 of the equal cells; ids in `cells-joint-scored.tsv`).

| rank | E11 (wicks) | E12 (min) | E1 (s) | K2 (f) | K3 (sigma) | S | lowest block | phase band of it, % | positions (3 tune months) | net $ (tune) | pos/30d min | October | November | Dec 1-18 | labels failing | peak open / D0 | equal cells (E11·E12) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 0 | 2880 | 120 | 0.125 | 2 | 29.01 | November | 3.91 | 874 | 9853 | 288 | 370 · 40.82 · 9.68 · 76.7 · 4 | 302 · 30.97 · 5.96 · 74.4 · 4 | 204 · 23.43 · 4.60 · 77.2 · 4 | (d) (h) | 0.50 | 1·4320, 1·5760 |
| 2 | 0 | 2880 | 120 | 0.125 | 2.5 | 27.72 | November | 6.39 | 884 | 10127 | 293 | 373 · 42.09 · 9.68 · 77.1 · 3 | 304 · 30.91 · 6.28 · 73.4 · 4 | 204 · 25.22 · 4.64 · 76.9 · 4 | (d) (h) | 0.50 | 1·4320, 1·5760 |
| 3 | 0 | 2880 | 120 | 0.125 | 1.5 | 26.91 | November | 5.96 | 832 | 9427 | 282 | 354 · 40.79 · 8.68 · 78.8 · 3 | 293 · 30.39 · 6.17 · 76.9 · 4 | 194 · 22.72 · 4.35 · 76.2 · 4 | (d) (h) | 0.50 | 1·4320, 1·5760 |
| 4 | 0 | 2880 | 180 | 0.125 | 2 | 26.35 | November | 5.75 | 814 | 9383 | 270 | 342 · 40.22 · 9.94 · 77.7 · 3 | 281 · 29.22 · 5.74 · 75.6 · 4 | 191 · 22.35 · 4.51 · 78.0 · 4 | (d) (h) | 0.50 | 1·4320, 1·5760 |
| 5 | 1 | 2880 | 120 | 0.125 | 2 | 26.32 | November | 5.53 | 866 | 9382 | 284 | 366 · 38.73 · 9.68 · 76.5 · 4 | 297 · 29.08 · 5.96 · 74.1 · 4 | 203 · 23.07 · 4.60 · 77.1 · 4 | (d) (h) | 0.50 | — |
| 6 | 0 | 2880 | 120 | 0.25 | 2 | 26.13 | November | 7.20 | 873 | 9426 | 292 | 372 · 41.34 · 13.00 · 76.9 · 4 | 300 · 32.66 · 4.57 · 77.2 · 4 | 204 · 19.86 · 4.68 · 77.6 · 3 | (h) | 0.50 | 1·4320, 1·5760 |
| 7 | 0 | 2880 | 180 | 0.25 | 2.5 | 25.99 | November | 7.21 | 828 | 9209 | 276 | 352 · 40.52 · 10.96 · 77.3 · 4 | 286 · 29.60 · 4.66 · 75.7 · 4 | 193 · 20.63 · 4.21 · 77.9 · 3 | none | 0.50 | 1·4320, 1·5760 |
| 8 | 0 | 2880 | 180 | 0.25 | 2 | 25.68 | December | 7.10 | 815 | 8880 | 271 | 346 · 38.16 · 12.30 · 77.5 · 4 | 280 · 31.96 · 4.59 · 77.6 · 4 | 190 · 18.67 · 4.63 · 77.9 · 3 | none | 0.50 | 1·4320, 1·5760 |
| 9 | 0 | 2880 | 120 | 0.25 | 2.5 | 25.56 | November | 7.86 | 890 | 9566 | 296 | 380 · 43.98 · 11.28 · 75.6 · 4 | 308 · 29.49 · 4.95 · 76.0 · 4 | 206 · 21.33 · 4.34 · 77.4 · 3 | (h) | 0.50 | 1·4320, 1·5760 |
| 10 | 0 | 2880 | 300 | 0.125 | 2 | 25.24 | November | 2.72 | 728 | 8714 | 242 | 305 · 39.64 · 9.59 · 77.4 · 4 | 255 · 26.61 · 7.15 · 76.7 · 4 | 167 · 20.57 · 4.69 · 76.7 · 4 | (d) (h) | 0.55 | 1·4320, 1·5760 |
| centre `s2:3916` (re-run) | 2 | 2880 | 75 | 1 | 5 | 7.28 | November | 3.46 | 607 | 5213 | 180 | 288 · 24.02 · 4.07 · 79.1 · 3 | 188 · 9.01 · 3.65 · 72.8 · 4 | 130 · 15.61 · 2.67 · 72.8 · 2 | none | 0.50 | — |
| ctrl:0 (live R3) | — | — | — | — | — | 2.38 | December | 7.93 |  | 4408 | 560 | 592 · 27.87 · 4.84 · 74.2 · 4 | 688 · 10.15 · 6.58 · 69.9 · 4 | 359 · 5.32 · 7.15 · 71.4 · 4 | none | 0.90 | — |
| ctrl:1 (live R2) | — | — | — | — | — | 3.15 | November | 5.76 |  | 5003 | 618 | 644 · 32.47 · 4.88 · 74.7 · 5 | 752 · 6.03 · 8.24 · 69.3 · 4 | 396 · 10.55 · 5.53 · 72.5 · 4 | none | 0.90 | — |

### The calendar months of the top 10 in full (% of D0 with the min … max over the 4 phases; dd = realised drawdown % of D0; wr = win rate %; loss run = longest run of losing positions, median (max))

| cell | E11 · E12 · E1 · K2 · K3 | October positions | October % of D0 (band) | dd % | wr % | loss run | November positions | November % of D0 (band) | dd % | wr % | loss run | Dec 1-18 positions | Dec 1-18 % of D0 (band) | dd % | wr % | loss run |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 0·2880·120·0.125·2 | 370 | 40.82 (36.4 … 48.6) | 9.68 | 76.7 | 4 (4) | 302 | 30.97 (29.2 … 33.1) | 5.96 | 74.4 | 4 (5) | 204 | 23.43 (22.7 … 33.1) | 4.60 | 77.2 | 4 (5) |
| 2 | 0·2880·120·0.125·2.5 | 373 | 42.09 (36.0 … 51.2) | 9.68 | 77.1 | 3 (3) | 304 | 30.91 (27.0 … 33.4) | 6.28 | 73.4 | 4 (4) | 204 | 25.22 (24.5 … 32.9) | 4.64 | 76.9 | 4 (4) |
| 3 | 0·2880·120·0.125·1.5 | 354 | 40.79 (37.8 … 48.8) | 8.68 | 78.8 | 3 (4) | 293 | 30.39 (24.8 … 30.8) | 6.17 | 76.9 | 4 (4) | 194 | 22.72 (17.8 … 30.0) | 4.35 | 76.2 | 4 (5) |
| 4 | 0·2880·180·0.125·2 | 342 | 40.22 (34.7 … 43.4) | 9.94 | 77.7 | 3 (4) | 281 | 29.22 (27.7 … 33.5) | 5.74 | 75.6 | 4 (5) | 191 | 22.35 (21.8 … 31.9) | 4.51 | 78.0 | 4 (5) |
| 5 | 1·2880·120·0.125·2 | 366 | 38.73 (34.6 … 46.9) | 9.68 | 76.5 | 4 (4) | 297 | 29.08 (26.1 … 31.7) | 5.96 | 74.1 | 4 (5) | 203 | 23.07 (22.2 … 33.0) | 4.60 | 77.1 | 4 (5) |
| 6 | 0·2880·120·0.25·2 | 372 | 41.34 (29.3 … 42.5) | 13.00 | 76.9 | 4 (5) | 300 | 32.66 (30.7 … 37.0) | 4.57 | 77.2 | 4 (4) | 204 | 19.86 (14.8 … 31.0) | 4.68 | 77.6 | 3 (4) |
| 7 | 0·2880·180·0.25·2.5 | 352 | 40.52 (33.3 … 43.6) | 10.96 | 77.3 | 4 (4) | 286 | 29.60 (25.0 … 33.2) | 4.66 | 75.7 | 4 (5) | 193 | 20.63 (15.4 … 31.1) | 4.21 | 77.9 | 3 (3) |
| 8 | 0·2880·180·0.25·2 | 346 | 38.16 (31.1 … 41.0) | 12.30 | 77.5 | 4 (5) | 280 | 31.96 (29.0 … 34.6) | 4.59 | 77.6 | 4 (4) | 190 | 18.67 (13.9 … 29.5) | 4.63 | 77.9 | 3 (4) |
| 9 | 0·2880·120·0.25·2.5 | 380 | 43.98 (32.9 … 46.1) | 11.28 | 75.6 | 4 (4) | 308 | 29.49 (26.8 … 35.8) | 4.95 | 76.0 | 4 (7) | 206 | 21.33 (16.0 … 32.0) | 4.34 | 77.4 | 3 (3) |
| 10 | 0·2880·300·0.125·2 | 305 | 39.64 (36.5 … 40.8) | 9.59 | 77.4 | 4 (4) | 255 | 26.61 (24.7 … 27.5) | 7.15 | 76.7 | 4 (5) | 167 | 20.57 (19.1 … 29.1) | 4.69 | 76.7 | 4 (5) |
| centre | 2·2880·75·1·5 | 288 | 24.02 (21.0 … 33.6) | 4.07 | 79.1 | 3 (3) | 188 | 9.01 (7.7 … 11.2) | 3.65 | 72.8 | 4 (5) | 130 | 15.61 (10.7 … 19.1) | 2.67 | 72.8 | 2 (3) |
| ctrl:0 | live | 592 | 27.87 (26.1 … 29.4) | 4.84 | 74.2 | 4 (7) | 688 | 10.15 (6.1 … 14.1) | 6.58 | 69.9 | 4 (6) | 359 | 5.32 (3.3 … 13.4) | 7.15 | 71.4 | 4 (4) |
| ctrl:1 | live | 644 | 32.47 (29.3 … 35.8) | 4.88 | 74.7 | 5 (6) | 752 | 6.03 (2.0 … 7.8) | 8.24 | 69.3 | 4 (5) | 396 | 10.55 (6.9 … 17.5) | 5.53 | 72.5 | 4 (5) |

## 3. Does the best sit at an edge of the new ranges?

| axis | range of this grid (low … high) | level of the best cell | the best cell sits at | top 10: levels at edge / interior | levels present in the top 10 |
|---|---|---|---|---|---|
| E11 — known wicks to arm (count) | 0 … 1 (2 levels) | 0 | low edge | 1 high edge, 9 low edge | 0, 1 |
| E12 — arming window (min) | 2880 … 5760 (3 levels) | 2880 | low edge | 10 low edge | 2880 |
| E1 — burst window W (s) | 120 … 360 (5 levels) | 120 | low edge | 4 interior, 6 low edge | 120, 180, 300 |
| K2 — exit-memory factor f | 0.125 … 1 (4 levels) | 0.125 | low edge | 4 interior, 6 low edge | 0.125, 0.25 |
| K3 — innovation clip (sigma) | 1.5 … 2.5 (3 levels) | 2 | interior | 3 high edge, 6 interior, 1 low edge | 1.5, 2, 2.5 |

## 4. S by level of each axis (eligible cells; median and best S, number of cells and distinct books; E12 only over E11 = 1)

| axis | level | eligible cells | distinct books | median S | best S | best cell id | cells with S above run F's best single (18.91) |
|---|---|---|---|---|---|---|---|
| E11 | 0 | 60 | 60 | 20.37 | 29.01 | 2 | 39 |
| E11 | 1 | 180 | 120 | 20.03 | 29.01 | 122 | 111 |
| E12 | 2880 | 60 | 60 | 19.68 | 26.32 | 62 | 33 |
| E12 | 4320 | 60 | 60 | 20.37 | 29.01 | 122 | 39 |
| E12 | 5760 | 60 | 60 | 20.37 | 29.01 | 182 | 39 |
| E1 | 120 | 48 | 24 | 23.80 | 29.01 | 2 | 45 |
| E1 | 180 | 48 | 24 | 20.11 | 26.35 | 14 | 27 |
| E1 | 240 | 48 | 24 | 20.11 | 25.06 | 26 | 32 |
| E1 | 300 | 48 | 24 | 19.76 | 25.24 | 38 | 31 |
| E1 | 360 | 48 | 24 | 17.37 | 23.74 | 50 | 15 |
| K2 | 0.125 | 60 | 30 | 23.83 | 29.01 | 2 | 56 |
| K2 | 0.25 | 60 | 30 | 22.42 | 26.13 | 5 | 54 |
| K2 | 0.5 | 60 | 30 | 17.54 | 23.80 | 9 | 23 |
| K2 | 1 | 60 | 30 | 17.06 | 22.45 | 10 | 17 |
| K3 | 1.5 | 80 | 40 | 19.34 | 26.91 | 1 | 45 |
| K3 | 2 | 80 | 40 | 20.57 | 29.01 | 2 | 47 |
| K3 | 2.5 | 80 | 40 | 21.21 | 27.72 | 3 | 58 |

### E11 x E12 (E12 is inert at E11 = 0, so E11 = 0 has one row)

| E11 | E12 (min) | eligible cells | distinct books | median S | best S |
|---|---|---|---|---|---|
| 0 | 2880 (inert, the centre's) | 60 | 60 | 20.37 | 29.01 |
| 1 | 2880 | 60 | 60 | 19.68 | 26.32 |
| 1 | 4320 | 60 | 60 | 20.37 | 29.01 |
| 1 | 5760 | 60 | 60 | 20.37 | 29.01 |

## 5. Does the combination add? Run F's single-axis cells at the same centre against the best grid cell

| run F single-axis cell at `s2:3916` | S | lowest block | phase band, % | net $ (tune) | pos/30d min |
|---|---|---|---|---|---|
| E11 = 0 | 18.91 | November | 7.06 | 8504 | 344 |
| E12 = 4320 | 15.10 | November | 4.07 | 6658 | 222 |
| K2 = 0.25 | 13.71 | November | 11.32 | 7070 | 170 |
| E12 = 5760 | 11.95 | November | 5.57 | 6461 | 237 |
| K3 = 2 | 10.41 | November | 10.93 | 6010 | 167 |
| E1 = 240 | 9.56 | November | 2.22 | 4736 | 149 |
| centre (run F re-run) | 7.28 | November |  |  |  |

Best grid cell S 29.01 against run F's best single-axis cell S 18.91 (E11 = 0): difference +10.10; phase band of the lowest block 3.91 (grid) / 7.06 (run F); rule written before the numbers: «the combination adds» = the difference above the larger band → **yes** (a label, not a verdict). Grid cells with S above the centre's 7.28: 240 of 240; above run F's best single 18.91: 150 of 240; S over the grid: min 11.80, median 20.11, max 29.01.

## 6. Where the gain sits: the lowest block of the centre, the top 10 against the centre (3 best coins of the block taken out; median phase)

| cell (E11·E12·E1·K2·K3) | block | positions | net $ | net $ without the 3 best coins | share of net held by the 3 best coins, % |
|---|---|---|---|---|---|
| centre | 2026-11 | 188 | 901 | 307 | 66 |
| 1: 0·2880·120·0.125·2 | 2026-11 | 302 | 3,097 | 1,604 | 48 |
| 2: 0·2880·120·0.125·2.5 | 2026-11 | 304 | 3,091 | 1,654 | 46 |
| 3: 0·2880·120·0.125·1.5 | 2026-11 | 293 | 3,039 | 1,403 | 54 |
| 4: 0·2880·180·0.125·2 | 2026-11 | 281 | 2,922 | 1,497 | 49 |
| 5: 1·2880·120·0.125·2 | 2026-11 | 297 | 2,908 | 1,480 | 49 |
| 6: 0·2880·120·0.25·2 | 2026-11 | 300 | 3,266 | 1,437 | 56 |
| 7: 0·2880·180·0.25·2.5 | 2026-11 | 286 | 2,960 | 1,452 | 51 |
| 8: 0·2880·180·0.25·2 | 2026-11 | 280 | 3,196 | 1,331 | 58 |
| 9: 0·2880·120·0.25·2.5 | 2026-11 | 308 | 2,949 | 1,344 | 54 |
| 10: 0·2880·300·0.125·2 | 2026-11 | 255 | 2,661 | 1,260 | 53 |

## 6b. The labels (d) and (h) of the top 10 books: end-of-tape exits and money per open notional (3 tune months, median phase; the live control's guard for (h) is 0.9 x its median)

| rank | E11·E12·E1·K2·K3 | fills | end-of-tape exits | % of fills | net $ | net $ of the end-of-tape exits | % of |net| | net $ per 1 000 $ of mean open notional | labels (d) (h) |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 0·2880·120·0.125·2 | 1746 | 64 | 3.7 | 9,853 | -1,325 | 13.4 | 122,090 | (d)(h) |
| 2 | 0·2880·120·0.125·2.5 | 1754 | 76 | 4.4 | 10,127 | -1,663 | 16.4 | 117,144 | (d)(h) |
| 3 | 0·2880·120·0.125·1.5 | 1688 | 56 | 3.3 | 9,427 | -1,153 | 12.2 | 125,080 | (d)(h) |
| 4 | 0·2880·180·0.125·2 | 1626 | 62 | 3.8 | 9,383 | -1,210 | 12.9 | 126,301 | (d)(h) |
| 5 | 1·2880·120·0.125·2 | 1718 | 64 | 3.7 | 9,382 | -1,325 | 14.1 | 118,673 | (d)(h) |
| 6 | 0·2880·120·0.25·2 | 1760 | 12 | 0.7 | 9,426 | -579 | 6.1 | 188,843 | (h) |
| 7 | 0·2880·180·0.25·2.5 | 1656 | 16 | 0.9 | 9,209 | -565 | 6.1 | 192,877 |  |
| 8 | 0·2880·180·0.25·2 | 1635 | 12 | 0.7 | 8,880 | -545 | 6.1 | 194,549 |  |
| 9 | 0·2880·120·0.25·2.5 | 1778 | 16 | 0.9 | 9,566 | -647 | 6.8 | 184,438 | (h) |
| 10 | 0·2880·300·0.125·2 | 1454 | 56 | 3.8 | 8,714 | -1,182 | 13.6 | 129,534 | (d)(h) |
| ctrl:0 | live |  |  |  |  |  |  | 219,277 |  |
| ctrl:1 | live |  |  |  |  |  |  | 210,354 |  |
| centre | 2·2880·75·1·5 | 1190 | 0 | 0.0 | 5,213 | 0 | 0.0 | 559,243 |  |

## 7. Grid cells that fail a rejecting bar (a), (e), (p) (registered reading of the flags)

None: 0 of 240 grid cells fail (a), (e) or (p); the labelled cells are in § 1 and § 6b, every cell with its flags in `cells-joint-scored.tsv`.

