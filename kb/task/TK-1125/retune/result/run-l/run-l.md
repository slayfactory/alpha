# TK-1125 retune run L — the limit-ladder grid past the edges of run K (`ls` up, `lr` down; tune months only, Feb – Jul unread)

Cells 491 (centre re-run 1 + grid 490; 491 distinct base strings; 421 distinct books; phases × blocks 4 x 3; измерено). Amendment L-1060 to PS-1432, registered before the run. Axes: `ls` ladder scale, `lk` inner rungs dropped, `ln` rung count (clipped to 12 − `lk`), `lr` spacing (0 = the stored list, r = geometric), `cap` same-side cap (0 = none), `ihs` impulse-extreme stop (off in every cell). S = the reducer's score (SPEC § 6.2); S_own = S × D0 / peak open; D0 = 10 000 $. Under В-350 only (a), (e), (p) reject; (b), (c), (d), (h) are labels; section 3 prints the top books WITH and WITHOUT the rejecting bars. Every number below comes from `alpha-wickentry retune ladder-tables --run l` (TSV in this directory); a label, not a verdict.

## 0. Checks

| check | value |
|---|---|
| cells in the edge stage | 491 |
| phases x blocks per cell | 4 x 3 |
| distinct base strings | 491 |
| distinct books (fp_all of every phase and block) | 421 |
| S recomputed from book.tsv against the reducer's S, all cells: largest difference | 4.99e-5 |
| agree to 4 digits | yes |
| eligible cells (a, e, p) | 313 |
| cells with the stop off and a gated rung-second above 0 (must be 0) | 0 |
| cells with the stop on | 0 |
| cells with the stop on and a gated rung-second above 0 | 0 |

The re-run cells against the earlier books, column by column (row 0 = run J's `edge:0` = run K's cell 0; the other rows = run K's cells with the same base string; `S_run_l` is the reducer's S of this run, `S_ref_from_book` is recomputed from the reference book):

| run_l_cell | ref_run | ref_cell | rows | equal_rows | differing_columns | S_run_l | S_ref_from_book |
|---|---|---|---|---|---|---|---|
| edge:0 | run J | edge:0 | 12 | 3 | end_net: 3 rows, max abs diff 4.55e-13, net_bps_fill: 3 rows, max abs diff 1.42e-14, netted_net: 4 rows, max abs diff 1.14e-13 | 41.8515 | 41.8515 |
| edge:0 | run K | edge:0 | 12 | 2 | end_net: 5 rows, max abs diff 4.55e-13, net_bps_fill: 6 rows, max abs diff 2.84e-14, netted_net: 7 rows, max abs diff 2.27e-13 | 41.8515 | 41.8515 |
| edge:4 | run K | edge:2304 | 12 | 0 | end_net: 2 rows, max abs diff 4.55e-13, net_bps_fill: 7 rows, max abs diff 1.42e-14, netted_net: 8 rows, max abs diff 2.27e-13 | 47.5969 | 47.5969 |
| edge:9 | run K | edge:2319 | 12 | 0 | end_net: 6 rows, max abs diff 9.09e-13, net_bps_fill: 6 rows, max abs diff 2.13e-14, netted_net: 8 rows, max abs diff 2.27e-13 | 30.4677 | 30.4677 |
| edge:14 | run K | edge:2334 | 12 | 2 | end_net: 4 rows, max abs diff 4.55e-13, net_bps_fill: 7 rows, max abs diff 2.84e-14, netted_net: 7 rows, max abs diff 2.27e-13 | 56.0964 | 56.0964 |
| edge:19 | run K | edge:2349 | 12 | 1 | end_net: 6 rows, max abs diff 9.09e-13, net_bps_fill: 7 rows, max abs diff 2.84e-14, netted_net: 7 rows, max abs diff 2.27e-13 | 34.9522 | 34.9522 |
| edge:24 | run K | edge:2364 | 12 | 2 | end_net: 5 rows, max abs diff 9.09e-13, net_bps_fill: 5 rows, max abs diff 1.42e-14, netted_net: 6 rows, max abs diff 2.27e-13 | 58.7526 | 58.7526 |
| edge:29 | run K | edge:2379 | 12 | 2 | end_net: 6 rows, max abs diff 9.09e-13, net_bps_fill: 3 rows, max abs diff 1.42e-14, netted_net: 7 rows, max abs diff 2.27e-13 | 37.9546 | 37.9546 |
| edge:34 | run K | edge:2424 | 12 | 2 | end_net: 5 rows, max abs diff 4.55e-13, net_bps_fill: 5 rows, max abs diff 4.26e-14, netted_net: 7 rows, max abs diff 1.42e-13 | 53.9043 | 53.9043 |
| edge:39 | run K | edge:2439 | 12 | 0 | end_net: 7 rows, max abs diff 4.55e-13, net_bps_fill: 8 rows, max abs diff 4.26e-14, netted_net: 6 rows, max abs diff 1.14e-13 | 42.0864 | 42.0864 |
| edge:44 | run K | edge:2454 | 12 | 1 | end_net: 5 rows, max abs diff 4.55e-13, net_bps_fill: 6 rows, max abs diff 2.13e-14, netted_net: 7 rows, max abs diff 1.42e-13 | 59.3661 | 59.3661 |
| edge:49 | run K | edge:2469 | 12 | 1 | end_net: 7 rows, max abs diff 4.55e-13, net_bps_fill: 5 rows, max abs diff 2.84e-14, netted_net: 6 rows, max abs diff 1.14e-13 | 47.2191 | 47.2191 |
| edge:54 | run K | edge:2514 | 12 | 3 | end_net: 3 rows, max abs diff 2.27e-13, net_bps_fill: 7 rows, max abs diff 4.26e-14, netted_net: 4 rows, max abs diff 2.84e-14 | 50.8913 | 50.8913 |
| edge:59 | run K | edge:2529 | 12 | 7 | end_net: 2 rows, max abs diff 2.27e-13, net_bps_fill: 3 rows, max abs diff 4.26e-14, netted_net: 4 rows, max abs diff 2.84e-14 | 46.8339 | 46.8339 |
| edge:64 | run K | edge:2544 | 12 | 3 | end_net: 3 rows, max abs diff 2.27e-13, net_bps_fill: 6 rows, max abs diff 4.26e-14, netted_net: 4 rows, max abs diff 2.84e-14 | 52.5976 | 52.5976 |
| edge:69 | run K | edge:2559 | 12 | 4 | end_net: 2 rows, max abs diff 2.27e-13, net_bps_fill: 4 rows, max abs diff 2.84e-14, netted_net: 4 rows, max abs diff 2.84e-14 | 46.5606 | 46.5606 |
| edge:74 | run K | edge:2724 | 12 | 0 | end_net: 6 rows, max abs diff 4.55e-13, net_bps_fill: 6 rows, max abs diff 2.84e-14, netted_net: 6 rows, max abs diff 1.14e-13 | 46.4183 | 46.4183 |
| edge:79 | run K | edge:2739 | 12 | 1 | end_net: 5 rows, max abs diff 9.09e-13, net_bps_fill: 7 rows, max abs diff 2.84e-14, netted_net: 7 rows, max abs diff 2.27e-13 | 31.7608 | 31.7608 |
| edge:84 | run K | edge:2754 | 12 | 2 | end_net: 4 rows, max abs diff 2.27e-13, net_bps_fill: 8 rows, max abs diff 4.26e-14, netted_net: 8 rows, max abs diff 1.14e-13 | 57.8341 | 57.8341 |
| edge:89 | run K | edge:2769 | 12 | 2 | end_net: 3 rows, max abs diff 9.09e-13, net_bps_fill: 8 rows, max abs diff 1.42e-14, netted_net: 8 rows, max abs diff 1.14e-13 | 38.5723 | 38.5723 |
| edge:94 | run K | edge:2784 | 12 | 1 | end_net: 4 rows, max abs diff 4.55e-13, net_bps_fill: 5 rows, max abs diff 2.84e-14, netted_net: 8 rows, max abs diff 1.14e-13 | 60.7445 | 60.7445 |
| edge:99 | run K | edge:2799 | 12 | 1 | end_net: 3 rows, max abs diff 9.09e-13, net_bps_fill: 9 rows, max abs diff 2.84e-14, netted_net: 8 rows, max abs diff 1.14e-13 | 41.0070 | 41.0070 |
| edge:104 | run K | edge:2844 | 12 | 1 | end_net: 6 rows, max abs diff 4.55e-13, net_bps_fill: 7 rows, max abs diff 2.84e-14, netted_net: 4 rows, max abs diff 1.14e-13 | 51.0275 | 51.0275 |
| edge:109 | run K | edge:2859 | 12 | 1 | end_net: 7 rows, max abs diff 2.27e-13, net_bps_fill: 6 rows, max abs diff 2.84e-14, netted_net: 3 rows, max abs diff 1.14e-13 | 46.2915 | 46.2915 |
| edge:114 | run K | edge:2874 | 12 | 2 | end_net: 7 rows, max abs diff 4.55e-13, net_bps_fill: 3 rows, max abs diff 1.42e-14, netted_net: 4 rows, max abs diff 1.14e-13 | 55.6864 | 55.6864 |
| edge:119 | run K | edge:2889 | 12 | 2 | end_net: 7 rows, max abs diff 2.27e-13, net_bps_fill: 6 rows, max abs diff 2.84e-14, netted_net: 3 rows, max abs diff 1.14e-13 | 48.2179 | 48.2179 |
| edge:124 | run K | edge:2934 | 12 | 4 | end_net: 3 rows, max abs diff 2.27e-13, net_bps_fill: 5 rows, max abs diff 5.68e-14, netted_net: 1 rows, max abs diff 3.55e-15 | 42.9995 | 42.9995 |
| edge:129 | run K | edge:2949 | 12 | 4 | end_net: 3 rows, max abs diff 2.27e-13, net_bps_fill: 5 rows, max abs diff 5.68e-14, netted_net: 1 rows, max abs diff 3.55e-15 | 41.5099 | 41.5099 |
| edge:134 | run K | edge:2964 | 12 | 3 | end_net: 4 rows, max abs diff 2.27e-13, net_bps_fill: 8 rows, max abs diff 7.11e-14, netted_net: 1 rows, max abs diff 3.55e-15 | 43.0795 | 43.0795 |
| edge:139 | run K | edge:2979 | 12 | 4 | end_net: 3 rows, max abs diff 2.27e-13, net_bps_fill: 7 rows, max abs diff 5.68e-14, netted_net: 1 rows, max abs diff 3.55e-15 | 39.9997 | 39.9997 |

## 1. Which bars reject and which label

| bar | in this run | cells failing | the first 8 by S (cell ids) / note |
|---|---|---|---|
| (a) net $ < 0 in a tune block of some phase | REJECTS | 0 of 491 |  |
| (e) peak open notional above D0 = 10 000 $ | REJECTS | 178 of 491 | 371, 441, 302, 251, 232, 301, 181, 361 |
| (p) a phase the header lists has no rows | REJECTS | 0 of 491 |  |
| (b) positions per 30 days < 100 in some tune block of some phase | label | 0 of 491 |  |
| (c) net $ without the 3 best coins < 0 | label | 0 of 491 |  |
| (d) end-of-tape exits > 5 % of fills or > 10 % of |net| | label | 491 of 491 | 371, 441, 302, 251, 232, 301, 181, 361 |
| (h) net $ per 1 000 $ of mean open notional < 0.9 x the live control's | label | 491 of 491 | 371, 441, 302, 251, 232, 301, 181, 361 |
| rejected by (a), (e) or (p) | REJECTS | 178 of 491 | peak open / D0: min 0.45, median 0.90, max 2.05 |

## 2. The reading rules of L-1060 with run K's best (a label, not a verdict)

| item | value | detail |
|---|---|---|
| best_by_S | cell 373 S 62.6237 | ls 0.6, lk 1, ln 11, lr 1.2, cap 0, ihs 0; peak open 9500 $ = 0.95 of D0; S_own 65.92; band 2.446 |
| run_K_best | S 55.6864 | peak open 9000 $; S_own 61.87; band 4.256 |
| rule_2 | difference +6.94, larger band 4.26 | improves on run K's best |
| rule_3_vs_run_Ks_best | own gain +4.05, bar 4.73 | S_own of the best-by-S book 65.92 against run K's best 61.87: does not hold on the own peak open |
| rule_3_vs_run_Ks_best_by_S_own | own gain -0.06, bar 5.46 | S_own of the best-by-S book 65.92 against run K's best by S_own 65.98: does not hold on the own peak open |
| best_by_S_own | cell 245 S_own 66.97 | ls 0.45, lk 2, ln 8, lr 1.3, cap 0, ihs 0; S 40.18; peak open 6000 $; gain over run K's best +5.09, bar 7.51: does not hold |
| rule_5_thesis | best by S has ls 0.6 (reference 0.35) and lr 1.2 (reference 1.25) | KEEPS RISING: the best of rule 2 lies past the edge of the reference best |
| eligible_cells | 313 | cells that pass (a), (e), (p) |

## 3. The top distinct books by S

**WITH the bars: the cells that pass (a), (e), (p)**

| rank | cell | ls | lk | ln | lr | cap | ihs | S | lowest block | band | peak open $ | peak / D0 | S_own | rank by S_own | positions | net $ | pos/30d min | labels failing | gated % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 373 | 0.6 | 1 | 11 | 1.2 | 0 | 0 | 62.62 | November | 2.45 | 9500 | 0.95 | 65.92 | 4 | 1144 | 19358 | 387 | (d)(h) | 0.00 |
| 2 | 183 | 0.4 | 2 | 10 | 1.2 | 0 | 0 | 60.58 | November | 3.40 | 9500 | 0.95 | 63.77 | 11 | 1138 | 19054 | 384 | (d)(h) | 0.00 |
| 3 | 242 | 0.45 | 2 | 8 | 1.15 | 0 | 0 | 59.49 | November | 7.29 | 10000 | 1.00 | 59.49 | 41 | 983 | 19529 | 335 | (d)(h) | 0.00 |
| 4 | 122 | 0.35 | 3 | 8 | 1.15 | 0 | 0 | 59.47 | November | 4.77 | 10000 | 1.00 | 59.47 | 42 | 952 | 18592 | 319 | (d)(h) | 0.00 |
| 5 | 63 | 0.3 | 3 | 9 | 1.2 | 0 | 0 | 57.29 | November | 5.62 | 9500 | 0.95 | 60.31 | 35 | 1128 | 18549 | 382 | (d)(h) | 0.00 |
| 6 | 304 | 0.5 | 1 | 11 | 1.25 | 0 | 0 | 57.12 | November | 2.60 | 9500 | 0.95 | 60.12 | 37 | 1308 | 17799 | 445 | (d)(h) | 0.00 |
| 7 | 433 | 0.7 | 1 | 10 | 1.2 | 0 | 0 | 56.27 | November | 1.67 | 9000 | 0.90 | 62.53 | 18 | 974 | 17174 | 324 | (d)(h) | 0.00 |
| 8 | 294 | 0.5 | 1 | 10 | 1.25 | 0 | 0 | 55.97 | November | 5.65 | 9500 | 0.95 | 58.91 | 47 | 1303 | 17583 | 444 | (d)(h) | 0.00 |
| 9 | 114 | 0.35 | 2 | 10 | 1.25 | 0 | 0 | 55.69 | November | 4.26 | 9000 | 0.90 | 61.87 | 25 | 1252 | 17668 | 423 | (d)(h) | 0.00 |
| 10 | 253 | 0.45 | 2 | 10 | 1.2 | 0 | 0 | 55.15 | November | 4.95 | 9000 | 0.90 | 61.28 | 28 | 1010 | 17743 | 340 | (d)(h) | 0.00 |
| 11 | 443 | 0.7 | 1 | 11 | 1.2 | 0 | 0 | 54.74 | November | 4.14 | 9000 | 0.90 | 60.82 | 29 | 980 | 17417 | 326 | (d)(h) | 0.00 |
| 12 | 133 | 0.35 | 3 | 9 | 1.2 | 0 | 0 | 54.66 | November | 2.68 | 9000 | 0.90 | 60.74 | 30 | 968 | 16851 | 321 | (d)(h) | 0.00 |
| 13 | 165 | 0.4 | 1 | 11 | 1.3 | 0 | 0 | 54.11 | November | 3.45 | 9500 | 0.95 | 56.96 | 68 | 1528 | 17095 | 545 | (d)(h) | 0.00 |
| 14 | 53 | 0.3 | 3 | 8 | 1.2 | 0 | 0 | 54.06 | November | 6.46 | 9500 | 0.95 | 56.91 | 71 | 1117 | 17789 | 381 | (d)(h) | 0.00 |
| 15 | 202 | 0.4 | 3 | 9 | 1.15 | 0 | 0 | 52.83 | November | 10.46 | 9500 | 0.95 | 55.61 | 95 | 806 | 17366 | 276 | (d)(h) | 0.00 |
| 16 | 155 | 0.4 | 1 | 10 | 1.3 | 0 | 0 | 52.78 | November | 5.85 | 9500 | 0.95 | 55.56 | 96 | 1522 | 16899 | 541 | (d)(h) | 0.00 |
| 17 | 64 | 0.3 | 3 | 9 | 1.25 | 0 | 0 | 52.60 | November | 1.92 | 8000 | 0.80 | 65.75 | 5 | 1128 | 16271 | 384 | (d)(h) | 0.00 |
| 18 | 257 | 0.45 | 2 | 10 | 1.15 | 6 | 0 | 52.30 | November | 6.85 | 8500 | 0.85 | 61.53 | 27 | 1003 | 17149 | 340 | (d)(h) | 0.00 |
| 19 | 243 | 0.45 | 2 | 8 | 1.2 | 0 | 0 | 52.23 | November | 4.10 | 9000 | 0.90 | 58.04 | 53 | 994 | 16594 | 336 | (d)(h) | 0.00 |
| 20 | 123 | 0.35 | 3 | 8 | 1.2 | 0 | 0 | 51.49 | November | 4.40 | 9000 | 0.90 | 57.21 | 63 | 958 | 16264 | 320 | (d)(h) | 0.00 |

**WITHOUT the bars: every cell (В-350); the last column names the bars that reject the cell**

| rank | cell | ls | lk | ln | lr | cap | ihs | S | lowest block | band | peak open $ | peak / D0 | S_own | rank by S_own (eligible) | positions | net $ | pos/30d min | labels failing | gated % | rejected by |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 371 | 0.6 | 1 | 11 | 1.1 | 0 | 0 | 81.04 | November | 14.85 | 15500 | 1.55 | 52.29 |  | 1112 | 28296 | 383 | (d)(h) | 0.00 | (e) |
| 2 | 441 | 0.7 | 1 | 11 | 1.1 | 0 | 0 | 77.59 | November | 12.23 | 14000 | 1.40 | 55.42 |  | 955 | 26211 | 324 | (d)(h) | 0.00 | (e) |
| 3 | 302 | 0.5 | 1 | 11 | 1.15 | 0 | 0 | 76.57 | November | 6.33 | 14500 | 1.45 | 52.80 |  | 1303 | 24979 | 448 | (d)(h) | 0.00 | (e) |
| 4 | 251 | 0.45 | 2 | 10 | 1.1 | 0 | 0 | 75.00 | November | 13.91 | 13500 | 1.35 | 55.55 |  | 980 | 25708 | 335 | (d)(h) | 0.00 | (e) |
| 5 | 232 | 0.45 | 1 | 11 | 1.15 | 0 | 0 | 73.92 | October | 12.66 | 15000 | 1.50 | 49.28 |  | 1404 | 25734 | 498 | (d)(h) | 0.00 | (e) |
| 6 | 301 | 0.5 | 1 | 11 | 1.1 | 0 | 0 | 73.38 | October | 19.59 | 18500 | 1.85 | 39.66 |  | 1273 | 29087 | 443 | (d)(h) | 0.00 | (e) |
| 7 | 181 | 0.4 | 2 | 10 | 1.1 | 0 | 0 | 73.13 | October | 15.71 | 15000 | 1.50 | 48.75 |  | 1098 | 26710 | 381 | (d)(h) | 0.00 | (e) |
| 8 | 431 | 0.7 | 1 | 10 | 1.1 | 0 | 0 | 72.65 | November | 13.37 | 13000 | 1.30 | 55.89 |  | 944 | 25017 | 322 | (d)(h) | 0.00 | (e) |
| 9 | 321 | 0.5 | 2 | 10 | 1.1 | 0 | 0 | 71.81 | November | 13.02 | 13000 | 1.30 | 55.24 |  | 874 | 23700 | 292 | (d)(h) | 0.00 | (e) |
| 10 | 372 | 0.6 | 1 | 11 | 1.15 | 0 | 0 | 71.26 | November | 6.88 | 12500 | 1.25 | 57.01 |  | 1134 | 23191 | 386 | (d)(h) | 0.00 | (e) |
| 11 | 292 | 0.5 | 1 | 10 | 1.15 | 0 | 0 | 70.88 | November | 6.12 | 14000 | 1.40 | 50.63 |  | 1294 | 23859 | 447 | (d)(h) | 0.00 | (e) |
| 12 | 233 | 0.45 | 1 | 11 | 1.2 | 0 | 0 | 69.88 | November | 4.40 | 12000 | 1.20 | 58.23 |  | 1418 | 22126 | 498 | (d)(h) | 0.00 | (e) |
| 13 | 231 | 0.45 | 1 | 11 | 1.1 | 0 | 0 | 69.20 | October | 20.62 | 19500 | 1.95 | 35.49 |  | 1376 | 28777 | 484 | (d)(h) | 0.00 | (e) |
| 14 | 163 | 0.4 | 1 | 11 | 1.2 | 0 | 0 | 68.91 | November | 5.80 | 13500 | 1.35 | 51.05 |  | 1534 | 23024 | 548 | (d)(h) | 0.00 | (e) |
| 15 | 111 | 0.35 | 2 | 10 | 1.1 | 0 | 0 | 68.83 | October | 15.19 | 16500 | 1.65 | 41.71 |  | 1206 | 26965 | 417 | (d)(h) | 0.00 | (e) |
| 16 | 442 | 0.7 | 1 | 11 | 1.15 | 0 | 0 | 68.32 | November | 6.37 | 11000 | 1.10 | 62.11 |  | 982 | 21036 | 327 | (d)(h) | 0.00 | (e) |
| 17 | 303 | 0.5 | 1 | 11 | 1.2 | 0 | 0 | 68.29 | November | 3.37 | 11000 | 1.10 | 62.08 |  | 1321 | 20961 | 450 | (d)(h) | 0.00 | (e) |
| 18 | 42 | 0.3 | 2 | 10 | 1.15 | 0 | 0 | 68.27 | October | 11.21 | 15000 | 1.50 | 45.51 |  | 1394 | 24596 | 497 | (d)(h) | 0.00 | (e) |
| 19 | 162 | 0.4 | 1 | 11 | 1.15 | 0 | 0 | 68.25 | October | 13.77 | 16500 | 1.65 | 41.36 |  | 1518 | 26192 | 549 | (d)(h) | 0.00 | (e) |
| 20 | 182 | 0.4 | 2 | 10 | 1.15 | 0 | 0 | 67.92 | November | 6.60 | 12500 | 1.25 | 54.34 |  | 1123 | 22341 | 384 | (d)(h) | 0.00 | (e) |

## 4. The top distinct books by S_own (the cells that pass (a), (e), (p))

| rank | cell | ls | lk | ln | lr | cap | ihs | S | lowest block | band | peak open $ | peak / D0 | S_own | rank by S_own | positions | net $ | pos/30d min | labels failing | gated % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 245 | 0.45 | 2 | 8 | 1.3 | 0 | 0 | 40.18 | November | 4.51 | 6000 | 0.60 | 66.97 | 1 | 998 | 13397 | 337 | (d)(h) | 0.00 |
| 2 | 285 | 0.5 | 1 | 8 | 1.3 | 0 | 0 | 49.78 | November | 3.12 | 7500 | 0.75 | 66.38 | 2 | 1299 | 15283 | 443 | (d)(h) | 0.00 |
| 3 | 314 | 0.5 | 2 | 8 | 1.25 | 0 | 0 | 43.05 | November | 5.14 | 6500 | 0.65 | 66.24 | 3 | 888 | 13990 | 293 | (d)(h) | 0.00 |
| 4 | 373 | 0.6 | 1 | 11 | 1.2 | 0 | 0 | 62.62 | November | 2.45 | 9500 | 0.95 | 65.92 | 4 | 1144 | 19358 | 387 | (d)(h) | 0.00 |
| 5 | 64 | 0.3 | 3 | 9 | 1.25 | 0 | 0 | 52.60 | November | 1.92 | 8000 | 0.80 | 65.75 | 5 | 1128 | 16271 | 384 | (d)(h) | 0.00 |
| 6 | 105 | 0.35 | 2 | 8 | 1.3 | 0 | 0 | 49.08 | November | 2.36 | 7500 | 0.75 | 65.44 | 6 | 1242 | 15173 | 427 | (d)(h) | 0.00 |
| 7 | 295 | 0.5 | 1 | 10 | 1.3 | 0 | 0 | 49.07 | November | 4.99 | 7500 | 0.75 | 65.43 | 7 | 1312 | 15762 | 449 | (d)(h) | 0.00 |
| 8 | 115 | 0.35 | 2 | 10 | 1.3 | 0 | 0 | 48.67 | November | 4.83 | 7500 | 0.75 | 64.90 | 8 | 1255 | 15574 | 433 | (d)(h) | 0.00 |
| 9 | 184 | 0.4 | 2 | 10 | 1.25 | 0 | 0 | 51.27 | November | 4.35 | 8000 | 0.80 | 64.09 | 9 | 1134 | 16507 | 385 | (d)(h) | 0.00 |
| 10 | 183 | 0.4 | 2 | 10 | 1.2 | 0 | 0 | 60.58 | November | 3.40 | 9500 | 0.95 | 63.77 | 11 | 1138 | 19054 | 384 | (d)(h) | 0.00 |
| 11 | 54 | 0.3 | 3 | 8 | 1.25 | 0 | 0 | 50.89 | November | 2.53 | 8000 | 0.80 | 63.61 | 13 | 1120 | 15787 | 381 | (d)(h) | 0.00 |
| 12 | 250 | 0.45 | 2 | 8 | 1.3 | 6 | 0 | 37.94 | November | 6.59 | 6000 | 0.60 | 63.23 | 16 | 998 | 12970 | 337 | (d)(h) | 0.00 |

## 5. The calendar months of the best books (positions · month % of D0 (lowest … highest phase) · % of the book's own peak open · realised drawdown % of D0 (worst phase))

| cell | S | S_own | peak open $ | block | positions · % of D0 (min … max) · % of own peak · dd % of D0 (worst) |
|---|---|---|---|---|---|
| 373 | 62.62 | 65.92 | 9500 | 2026-10 | 473 · 76.11 (66.47 … 95.14) · 80.12 · 21.26 (24.25) |
| 373 | 62.62 | 65.92 | 9500 | 2026-11 | 404 · 63.85 (61.88 … 70.35) · 67.21 · 11.46 (13.75) |
| 373 | 62.62 | 65.92 | 9500 | 2026-12 | 264 · 47.66 (41.85 … 61.95) · 50.17 · 10.56 (17.98) |
| 183 | 60.58 | 63.77 | 9500 | 2026-10 | 472 · 73.82 (64.90 … 92.44) · 77.70 · 21.26 (24.25) |
| 183 | 60.58 | 63.77 | 9500 | 2026-11 | 402 · 63.10 (61.04 … 68.90) · 66.42 · 11.04 (13.45) |
| 183 | 60.58 | 63.77 | 9500 | 2026-12 | 264 · 47.18 (41.15 … 61.20) · 49.66 · 10.67 (17.59) |
| 242 | 59.49 | 59.49 | 10000 | 2026-10 | 404 · 72.31 (62.48 … 87.05) · 72.31 · 24.38 (27.21) |
| 242 | 59.49 | 59.49 | 10000 | 2026-11 | 349 · 66.46 (61.97 … 70.41) · 66.46 · 11.25 (13.85) |
| 242 | 59.49 | 59.49 | 10000 | 2026-12 | 227 · 49.40 (39.45 … 66.03) · 49.40 · 11.06 (17.55) |
| 122 | 59.47 | 59.47 | 10000 | 2026-10 | 392 · 67.74 (63.64 … 85.41) · 67.74 · 22.10 (25.14) |
| 122 | 59.47 | 59.47 | 10000 | 2026-11 | 333 · 64.94 (57.61 … 68.43) · 64.94 · 10.32 (13.35) |
| 122 | 59.47 | 59.47 | 10000 | 2026-12 | 222 · 45.71 (39.61 … 64.31) · 45.71 · 10.80 (15.39) |
| 63 | 57.29 | 60.31 | 9500 | 2026-10 | 466 · 70.08 (62.21 … 88.59) · 73.77 · 21.45 (24.54) |
| 63 | 57.29 | 60.31 | 9500 | 2026-11 | 399 · 62.04 (58.47 … 66.34) · 65.31 · 10.60 (13.34) |
| 63 | 57.29 | 60.31 | 9500 | 2026-12 | 262 · 46.09 (41.30 … 61.36) · 48.52 · 10.52 (16.69) |
| 245 | 40.18 | 66.97 | 6000 | 2026-10 | 419 · 53.61 (47.98 … 64.53) · 89.36 · 12.44 (15.05) |
| 245 | 40.18 | 66.97 | 6000 | 2026-11 | 349 · 44.83 (42.29 … 50.74) · 74.71 · 7.11 (8.48) |
| 245 | 40.18 | 66.97 | 6000 | 2026-12 | 228 · 33.06 (25.16 … 41.16) · 55.10 · 6.38 (10.69) |
| 0 | 41.85 | 52.31 | 8000 | 2026-10 | 642 · 48.31 (43.18 … 69.28) · 60.39 · 22.98 (24.31) |
| 0 | 41.85 | 52.31 | 8000 | 2026-11 | 560 · 44.57 (43.97 … 45.55) · 55.72 · 13.12 (14.44) |
| 0 | 41.85 | 52.31 | 8000 | 2026-12 | 356 · 40.69 (36.12 … 48.03) · 50.86 · 11.62 (12.92) |

## 6. S and peak / D0 by level of each axis (all cells of the level; S statistics over the eligible cells; peak / D0 over all cells)

**ls (ladder scale)**

| level | cells | eligible | peak ≤ D0 | median S | best S | best cell | median S_own | best S_own | median peak / D0 | min peak / D0 |
|---|---|---|---|---|---|---|---|---|---|---|
| 0.3 | 70 | 20 | 20 | 46.24 | 57.29 | 63 | 54.89 | 65.75 | 1.15 | 0.75 |
| 0.35 | 70 | 30 | 30 | 45.31 | 59.47 | 122 | 56.51 | 65.44 | 1.05 | 0.65 |
| 0.4 | 70 | 41 | 41 | 42.72 | 60.58 | 183 | 54.02 | 64.09 | 0.95 | 0.55 |
| 0.45 | 70 | 45 | 45 | 42.09 | 59.49 | 242 | 49.70 | 66.97 | 0.90 | 0.55 |
| 0.5 | 70 | 51 | 51 | 40.25 | 57.12 | 304 | 48.12 | 66.38 | 0.82 | 0.55 |
| 0.6 | 70 | 60 | 60 | 28.15 | 62.62 | 373 | 43.33 | 65.92 | 0.75 | 0.45 |
| 0.7 | 70 | 65 | 65 | 18.63 | 59.47 | 422 | 29.04 | 62.53 | 0.70 | 0.45 |

**lr (geometric spacing)**

| level | cells | eligible | peak ≤ D0 | median S | best S | best cell | median S_own | best S_own | median peak / D0 | min peak / D0 |
|---|---|---|---|---|---|---|---|---|---|---|
| 1.1 | 98 | 33 | 33 | 42.48 | 51.36 | 261 | 45.81 | 55.77 | 1.15 | 0.60 |
| 1.15 | 98 | 47 | 47 | 35.31 | 59.49 | 242 | 46.34 | 61.53 | 1.05 | 0.55 |
| 1.2 | 98 | 65 | 65 | 45.42 | 62.62 | 373 | 53.09 | 65.92 | 0.90 | 0.55 |
| 1.25 | 98 | 78 | 78 | 41.51 | 57.12 | 304 | 53.42 | 66.24 | 0.75 | 0.50 |
| 1.3 | 98 | 89 | 89 | 38.09 | 54.11 | 165 | 52.71 | 66.97 | 0.75 | 0.45 |

**lk (inner rungs dropped)**

| level | cells | eligible | peak ≤ D0 | median S | best S | best cell | median S_own | best S_own | median peak / D0 | min peak / D0 |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 210 | 82 | 82 | 45.87 | 62.62 | 373 | 54.30 | 66.38 | 1.10 | 0.65 |
| 2 | 140 | 102 | 102 | 41.40 | 60.58 | 183 | 51.18 | 66.97 | 0.85 | 0.50 |
| 3 | 140 | 128 | 128 | 27.15 | 59.47 | 122 | 42.01 | 65.75 | 0.70 | 0.45 |

**ln (rung count, clipped to 12 − lk)**

| level | cells | eligible | peak ≤ D0 | median S | best S | best cell | median S_own | best S_own | median peak / D0 | min peak / D0 |
|---|---|---|---|---|---|---|---|---|---|---|
| 8 | 210 | 145 | 145 | 40.25 | 59.49 | 242 | 49.57 | 66.97 | 0.85 | 0.45 |
| 9 | 70 | 63 | 63 | 26.67 | 57.29 | 63 | 41.03 | 65.75 | 0.70 | 0.45 |
| 10 | 140 | 77 | 77 | 44.67 | 60.58 | 183 | 53.21 | 65.43 | 0.95 | 0.50 |
| 11 | 70 | 27 | 27 | 46.18 | 62.62 | 373 | 53.98 | 65.92 | 1.10 | 0.65 |

**cap (0 = none)**

| level | cells | eligible | peak ≤ D0 | median S | best S | best cell | median S_own | best S_own | median peak / D0 | min peak / D0 |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 245 | 135 | 135 | 38.26 | 62.62 | 373 | 53.18 | 66.97 | 0.95 | 0.45 |
| 6 | 245 | 177 | 177 | 41.04 | 52.30 | 257 | 49.08 | 63.23 | 0.85 | 0.45 |

## 7. The best S at each pair of levels (best S of the cells at the pair (cells at the pair, peak / D0 of that cell); «-» = none)

**`ls` (rows) × `lr` (columns), the cells that pass (a), (e), (p)**

| ls\lr | 1.1 | 1.15 | 1.2 | 1.25 | 1.3 |
|---|---|---|---|---|---|
| 0.3 | - | 42.08 (2 cells, peak 0.95) | 57.29 (4 cells, peak 0.95) | 52.60 (6 cells, peak 0.80) | 48.96 (8 cells, peak 0.90) |
| 0.35 | 45.30 (2 cells, peak 0.95) | 59.47 (3 cells, peak 1.00) | 54.66 (6 cells, peak 0.90) | 55.69 (8 cells, peak 0.90) | 49.08 (11 cells, peak 0.75) |
| 0.4 | 47.40 (2 cells, peak 0.85) | 52.83 (6 cells, peak 0.95) | 60.58 (8 cells, peak 0.95) | 51.27 (11 cells, peak 0.80) | 54.11 (14 cells, peak 0.95) |
| 0.45 | 51.36 (5 cells, peak 1.00) | 59.49 (7 cells, peak 1.00) | 55.15 (8 cells, peak 0.90) | 47.22 (11 cells, peak 0.95) | 49.26 (14 cells, peak 0.90) |
| 0.5 | 46.39 (6 cells, peak 0.90) | 48.59 (6 cells, peak 0.90) | 48.07 (11 cells, peak 0.80) | 57.12 (14 cells, peak 0.95) | 49.78 (14 cells, peak 0.75) |
| 0.6 | 51.36 (7 cells, peak 1.00) | 46.48 (11 cells, peak 0.95) | 62.62 (14 cells, peak 0.95) | 51.27 (14 cells, peak 0.80) | 42.72 (14 cells, peak 0.75) |
| 0.7 | 46.84 (11 cells, peak 0.95) | 59.47 (12 cells, peak 1.00) | 56.27 (14 cells, peak 0.90) | 43.00 (14 cells, peak 0.75) | 37.86 (14 cells, peak 0.65) |

**`ls` × `lr`, every cell (WITHOUT the bars)**

| ls\lr | 1.1 | 1.15 | 1.2 | 1.25 | 1.3 |
|---|---|---|---|---|---|
| 0.3 | 63.26 (14 cells, peak 1.45) | 68.27 (14 cells, peak 1.50) | 65.13 (14 cells, peak 1.20) | 59.37 (14 cells, peak 1.05) | 52.80 (14 cells, peak 1.15) |
| 0.35 | 68.83 (14 cells, peak 1.65) | 66.12 (14 cells, peak 1.30) | 65.89 (14 cells, peak 1.40) | 60.74 (14 cells, peak 1.20) | 49.64 (14 cells, peak 1.05) |
| 0.4 | 73.13 (14 cells, peak 1.50) | 68.25 (14 cells, peak 1.65) | 68.91 (14 cells, peak 1.35) | 58.33 (14 cells, peak 1.10) | 54.11 (14 cells, peak 0.95) |
| 0.45 | 75.00 (14 cells, peak 1.35) | 73.92 (14 cells, peak 1.50) | 69.88 (14 cells, peak 1.20) | 59.37 (14 cells, peak 1.05) | 49.26 (14 cells, peak 0.90) |
| 0.5 | 73.38 (14 cells, peak 1.85) | 76.57 (14 cells, peak 1.45) | 68.29 (14 cells, peak 1.10) | 57.12 (14 cells, peak 0.95) | 49.78 (14 cells, peak 0.75) |
| 0.6 | 81.04 (14 cells, peak 1.55) | 71.26 (14 cells, peak 1.25) | 62.62 (14 cells, peak 0.95) | 51.27 (14 cells, peak 0.80) | 42.72 (14 cells, peak 0.75) |
| 0.7 | 77.59 (14 cells, peak 1.40) | 68.32 (14 cells, peak 1.10) | 56.27 (14 cells, peak 0.90) | 43.00 (14 cells, peak 0.75) | 37.86 (14 cells, peak 0.65) |

**`lk` × `ln`, the cells that pass (a), (e), (p)**

| lk\ln | 8 | 9 | 10 | 11 |
|---|---|---|---|---|
| 1 | 59.47 (28 cells, peak 1.00) | - | 60.58 (27 cells, peak 0.95) | 62.62 (27 cells, peak 0.95) |
| 2 | 59.49 (52 cells, peak 1.00) | - | 60.58 (50 cells, peak 0.95) | - |
| 3 | 59.47 (65 cells, peak 1.00) | 57.29 (63 cells, peak 0.95) | - | - |

**`lk` × `ln`, every cell (WITHOUT the bars)**

| lk\ln | 8 | 9 | 10 | 11 |
|---|---|---|---|---|
| 1 | 59.47 (70 cells, peak 1.00) | - | 73.13 (70 cells, peak 1.50) | 81.04 (70 cells, peak 1.55) |
| 2 | 60.67 (70 cells, peak 1.25) | - | 75.00 (70 cells, peak 1.35) | - |
| 3 | 59.47 (70 cells, peak 1.00) | 67.47 (70 cells, peak 1.20) | - | - |

## 8. Which axes are still on an edge (rule 4; the best by S, then the best by S_own; «not varied» = one level)

**the best by S**

| centre of the cross | axis | range in the grid | level | sits at | one-axis neighbours (level: S / S_own, flags a e p) |
|---|---|---|---|---|---|
| cell 373 | ls | 0.3 ... 0.7 | 0.6 | interior | 0.3: S 64.06 / S_own 40.04 101, 0.35: S 65.89 / S_own 47.06 101, 0.4: S 68.91 / S_own 51.05 101, 0.45: S 69.88 / S_own 58.23 101, 0.5: S 68.29 / S_own 62.08 101, 0.6: S 62.62 / S_own 65.92 111, 0.7: S 54.74 / S_own 60.82 111 |
| cell 373 | lk | 1 ... 3 | 1 | low edge | 1: S 62.62 / S_own 65.92 111 |
| cell 373 | ln | 8 ... 11 | 11 | high edge | 8: S 54.06 / S_own 56.91 111, 10: S 60.58 / S_own 63.77 111, 11: S 62.62 / S_own 65.92 111 |
| cell 373 | lr | 1.1 ... 1.3 | 1.2 | interior | 1.1: S 81.04 / S_own 52.29 101, 1.15: S 71.26 / S_own 57.01 101, 1.2: S 62.62 / S_own 65.92 111, 1.25: S 49.36 / S_own 61.70 111, 1.3: S 42.20 / S_own 56.27 111 |
| cell 373 | cap | 0 ... 6 | 0 | low edge | 0: S 62.62 / S_own 65.92 111, 6: S 47.75 / S_own 56.17 111 |
| cell 373 | ihs | 0 ... 0 | 0 | not varied | 0: S 62.62 / S_own 65.92 111 |

**the best by S_own**

| centre of the cross | axis | range in the grid | level | sits at | one-axis neighbours (level: S / S_own, flags a e p) |
|---|---|---|---|---|---|
| cell 245 | ls | 0.3 ... 0.7 | 0.45 | interior | 0.3: S 47.86 / S_own 53.18 111, 0.35: S 49.08 / S_own 65.44 111, 0.4: S 41.54 / S_own 55.38 111, 0.45: S 40.18 / S_own 66.97 111, 0.5: S 33.80 / S_own 52.01 111, 0.6: S 22.90 / S_own 41.63 111, 0.7: S 15.63 / S_own 28.43 111 |
| cell 245 | lk | 1 ... 3 | 2 | interior | 1: S 47.86 / S_own 53.18 111, 2: S 40.18 / S_own 66.97 111, 3: S 22.90 / S_own 41.63 111 |
| cell 245 | ln | 8 ... 11 | 8 | low edge | 8: S 40.18 / S_own 66.97 111, 10: S 38.26 / S_own 58.87 111 |
| cell 245 | lr | 1.1 ... 1.3 | 1.3 | high edge | 1.1: S 60.67 / S_own 48.54 101, 1.15: S 59.49 / S_own 59.49 111, 1.2: S 52.23 / S_own 58.04 111, 1.25: S 44.11 / S_own 58.82 111, 1.3: S 40.18 / S_own 66.97 111 |
| cell 245 | cap | 0 ... 6 | 0 | low edge | 0: S 40.18 / S_own 66.97 111, 6: S 37.94 / S_own 63.23 111 |
| cell 245 | ihs | 0 ... 0 | 0 | not varied | 0: S 40.18 / S_own 66.97 111 |

## 9. The dump pass: lots per rung index (mean per phase; rung 0 = the innermost rung used)

**Lots per rung index per phase** (`cell`, the axes, the phases, all lots, then rung 0 … 11):

| cell | ls | lk | ln | lr | cap | ihs | phases | lots_per_phase | rung0 | rung1 | rung2 | rung3 | rung4 | rung5 | rung6 | rung7 | rung8 | rung9 | rung10 | rung11 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 0.25 | 2 | 10 | 0 | 10 | 0 | 4 | 4057.5 | 1277.2 | 1045.2 | 712.5 | 479.0 | 241.0 | 147.5 | 71.2 | 40.5 | 28.2 | 15.0 |  |  |
| 63 | 0.3 | 3 | 9 | 1.2 | 0 | 0 | 4 | 3675.8 | 911.0 | 746.2 | 590.0 | 452.5 | 327.5 | 244.5 | 172.8 | 133.0 | 98.2 |  |  |  |
| 114 | 0.35 | 2 | 10 | 1.25 | 0 | 0 | 4 | 3801.2 | 1003.5 | 827.2 | 628.0 | 459.8 | 313.5 | 211.0 | 144.5 | 105.5 | 66.5 | 41.8 |  |  |
| 122 | 0.35 | 3 | 8 | 1.15 | 0 | 0 | 4 | 3370.5 | 780.5 | 643.0 | 530.5 | 437.2 | 339.2 | 269.8 | 207.8 | 162.5 |  |  |  |  |
| 133 | 0.35 | 3 | 9 | 1.2 | 0 | 0 | 4 | 2959.0 | 780.5 | 612.2 | 467.5 | 347.0 | 255.5 | 183.8 | 138.5 | 105.2 | 68.8 |  |  |  |
| 183 | 0.4 | 2 | 10 | 1.2 | 0 | 0 | 4 | 3742.5 | 911.0 | 746.2 | 590.0 | 452.5 | 327.5 | 244.5 | 172.8 | 133.0 | 98.2 | 66.8 |  |  |
| 242 | 0.45 | 2 | 8 | 1.15 | 0 | 0 | 4 | 3546.8 | 809.8 | 675.5 | 561.2 | 458.2 | 367.8 | 282.5 | 219.8 | 172.0 |  |  |  |  |
| 245 | 0.45 | 2 | 8 | 1.3 | 0 | 0 | 4 | 2383.0 | 809.8 | 574.2 | 388.8 | 246.2 | 157.5 | 105.5 | 63.0 | 38.0 |  |  |  |  |
| 253 | 0.45 | 2 | 10 | 1.2 | 0 | 0 | 4 | 3173.8 | 809.8 | 636.8 | 491.5 | 376.2 | 272.5 | 197.0 | 144.2 | 113.5 | 77.5 | 54.8 |  |  |
| 294 | 0.5 | 1 | 10 | 1.25 | 0 | 0 | 4 | 4052.2 | 1053.2 | 871.0 | 672.2 | 488.2 | 341.8 | 233.0 | 158.8 | 116.2 | 72.0 | 45.8 |  |  |
| 302 | 0.5 | 1 | 11 | 1.15 | 0 | 0 | 4 | 5768.0 | 1053.2 | 940.0 | 813.0 | 695.0 | 574.2 | 469.0 | 378.8 | 291.0 | 232.0 | 178.8 | 143.0 |  |
| 304 | 0.5 | 1 | 11 | 1.25 | 0 | 0 | 4 | 4085.2 | 1053.2 | 871.0 | 672.2 | 488.2 | 341.8 | 233.0 | 158.8 | 116.2 | 72.0 | 45.8 | 33.0 |  |
| 371 | 0.6 | 1 | 11 | 1.1 | 0 | 0 | 4 | 5776.8 | 911.0 | 814.5 | 733.8 | 646.8 | 570.2 | 491.5 | 438.2 | 374.2 | 308.8 | 266.2 | 221.5 |  |
| 373 | 0.6 | 1 | 11 | 1.2 | 0 | 0 | 4 | 3788.0 | 911.0 | 746.2 | 590.0 | 452.5 | 327.5 | 244.5 | 172.8 | 133.0 | 98.2 | 66.8 | 45.5 |  |
| 433 | 0.7 | 1 | 10 | 1.2 | 0 | 0 | 4 | 3007.5 | 780.5 | 612.2 | 467.5 | 347.0 | 255.5 | 183.8 | 138.5 | 105.2 | 68.8 | 48.5 |  |  |
| 441 | 0.7 | 1 | 11 | 1.1 | 0 | 0 | 4 | 4654.2 | 780.5 | 682.8 | 599.8 | 523.2 | 460.0 | 392.2 | 327.5 | 280.0 | 238.8 | 201.2 | 168.2 |  |
| 443 | 0.7 | 1 | 11 | 1.2 | 0 | 0 | 4 | 3044.0 | 780.5 | 612.2 | 467.5 | 347.0 | 255.5 | 183.8 | 138.5 | 105.2 | 68.8 | 48.5 | 36.5 |  |

**Net $ per rung index per phase:**

| cell | ls | lk | ln | lr | cap | ihs | phases | net_usd_per_phase | rung0 | rung1 | rung2 | rung3 | rung4 | rung5 | rung6 | rung7 | rung8 | rung9 | rung10 | rung11 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | 0.25 | 2 | 10 | 0 | 10 | 0 | 4 | 13831.6 | 1666.4 | 2335.8 | 2963.0 | 2636.5 | 1792.4 | 1162.9 | 611.6 | 361.7 | 183.9 | 117.4 |  |  |
| 63 | 0.3 | 3 | 9 | 1.2 | 0 | 0 | 4 | 18367.4 | 2393.4 | 2837.1 | 3115.4 | 2785.1 | 2175.6 | 1849.9 | 1330.2 | 1078.4 | 802.2 |  |  |  |
| 114 | 0.35 | 2 | 10 | 1.25 | 0 | 0 | 4 | 17246.3 | 2153.2 | 2731.3 | 2979.8 | 2741.1 | 2069.0 | 1541.7 | 1205.5 | 880.3 | 580.8 | 363.5 |  |  |
| 122 | 0.35 | 3 | 8 | 1.15 | 0 | 0 | 4 | 18395.1 | 2750.9 | 2984.8 | 3059.7 | 2696.2 | 2283.0 | 1882.4 | 1540.3 | 1197.7 |  |  |  |  |
| 133 | 0.35 | 3 | 9 | 1.2 | 0 | 0 | 4 | 16751.4 | 2749.1 | 3138.8 | 2628.8 | 2294.1 | 1958.9 | 1386.5 | 1096.0 | 879.1 | 620.2 |  |  |  |
| 183 | 0.4 | 2 | 10 | 1.2 | 0 | 0 | 4 | 18945.6 | 2393.4 | 2837.1 | 3115.4 | 2785.1 | 2175.6 | 1849.9 | 1330.2 | 1078.4 | 802.2 | 578.2 |  |  |
| 242 | 0.45 | 2 | 8 | 1.15 | 0 | 0 | 4 | 19093.2 | 2842.4 | 3121.0 | 3092.4 | 2714.0 | 2516.1 | 1868.9 | 1626.3 | 1312.1 |  |  |  |  |
| 245 | 0.45 | 2 | 8 | 1.3 | 0 | 0 | 4 | 13371.6 | 2843.0 | 3166.5 | 2539.1 | 1863.4 | 1282.3 | 879.9 | 545.2 | 252.2 |  |  |  |  |
| 253 | 0.45 | 2 | 10 | 1.2 | 0 | 0 | 4 | 17621.8 | 2842.1 | 2960.2 | 2720.2 | 2506.1 | 1812.2 | 1481.3 | 1193.6 | 937.4 | 697.9 | 470.8 |  |  |
| 294 | 0.5 | 1 | 10 | 1.25 | 0 | 0 | 4 | 17670.3 | 2201.1 | 2474.6 | 3021.4 | 2719.2 | 2285.9 | 1792.4 | 1220.7 | 934.6 | 639.3 | 381.1 |  |  |
| 302 | 0.5 | 1 | 11 | 1.15 | 0 | 0 | 4 | 24611.2 | 2221.6 | 2183.3 | 2709.1 | 3052.4 | 3140.8 | 2622.8 | 2522.1 | 1841.3 | 1786.5 | 1324.5 | 1206.8 |  |
| 304 | 0.5 | 1 | 11 | 1.25 | 0 | 0 | 4 | 17876.6 | 2201.1 | 2474.6 | 3021.4 | 2719.2 | 2285.9 | 1792.4 | 1220.7 | 934.6 | 639.3 | 381.1 | 206.3 |  |
| 371 | 0.6 | 1 | 11 | 1.1 | 0 | 0 | 4 | 27573.4 | 2383.2 | 2756.2 | 2878.7 | 2945.4 | 3077.8 | 2722.9 | 2711.2 | 2514.4 | 1988.4 | 1950.7 | 1644.4 |  |
| 373 | 0.6 | 1 | 11 | 1.2 | 0 | 0 | 4 | 19322.2 | 2393.4 | 2837.1 | 3115.4 | 2785.1 | 2175.6 | 1849.9 | 1330.2 | 1078.4 | 802.2 | 578.2 | 376.6 |  |
| 433 | 0.7 | 1 | 10 | 1.2 | 0 | 0 | 4 | 17152.9 | 2749.1 | 3138.8 | 2628.8 | 2294.1 | 1958.9 | 1386.5 | 1096.0 | 879.1 | 620.2 | 401.5 |  |  |
| 441 | 0.7 | 1 | 11 | 1.1 | 0 | 0 | 4 | 25591.5 | 2766.9 | 3104.9 | 3049.4 | 2983.3 | 2698.0 | 2421.6 | 2178.4 | 1832.9 | 1814.2 | 1474.7 | 1267.3 |  |
| 443 | 0.7 | 1 | 11 | 1.2 | 0 | 0 | 4 | 17407.0 | 2749.1 | 3138.8 | 2628.8 | 2294.1 | 1958.9 | 1386.5 | 1096.0 | 879.1 | 620.2 | 401.5 | 254.0 |  |

## 10. Speed

Base: run H, 162 s for 241 cells (8 threads, srv). `ratio_to_base` = seconds per cell of this stage ÷ the base seconds per cell; `threads_busy_pct` = CPU seconds ÷ (wall × threads). One engine pass over all cells, 8 threads.

| stage | wall_s | cells | cells_per_s | s_per_cell | cpu_s | threads_busy_pct | base_s_per_cell | ratio_to_base |
|---|---|---|---|---|---|---|---|---|
| engine | 359.9 | 491 | 1.364 | 0.7330 | 2680.7 | 93.1 | 0.6722 | 1.09 |
| dump | 203.9 | 17 | 0.083 | 11.9941 |  |  |  |  |

