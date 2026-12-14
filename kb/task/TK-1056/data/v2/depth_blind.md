# TK-1056 D0 descriptive count, part 1 (blind: raw price only, no engine row)

Source: base `x_e25_cn` first-come rows, 615 trades, entries 01.08.2025–13.11.2026; dropped (path incomplete) 0; gate vs TK-1026 h4 max / min: PASS. Wall 216 s, one process.
Break = first print ≤ L × (1 − b) within 60 min of the fill (twin: pseudo-level H = highest print of the previous 60 min, first break within 90 min of a random start). Raw path, no stop / take / exit. Depth = (L − Rmax)/L, % (negative = back above the level).
Twin = 3 draws per real trade, same coin and calendar month, seed 1056 (measured; the pseudo-level is a recent high, not a pivot level).

## b = 1.0 %, W = 60 min (main): real breaks 439 (no break within 60 min: 176), twin breaks 1619

Distribution of the max return depth (percentiles over breaks; % of the level, and in NATR):

| group | n | p10 | p25 | p50 | p75 | p90 | p50 in NATR | p25 in NATR | p75 in NATR | NATR p50 % |
|---|---|---|---|---|---|---|---|---|---|---|
| real 2025 | 168 | -6.48 | -3.45 | -1.49 | -0.11 | 0.53 | -2.31 | -5.05 | -0.22 | 0.51 |
| real 2026 | 271 | -4.94 | -2.69 | -1.29 | -0.14 | 0.48 | -2.33 | -4.53 | -0.20 | 0.56 |
| real pooled | 439 | -5.68 | -2.98 | -1.32 | -0.13 | 0.50 | -2.32 | -4.72 | -0.20 | 0.54 |
| twin pooled | 1619 | -2.32 | -0.43 | 0.46 | 1.07 | 2.28 | 1.54 | -1.28 | 4.07 | 0.35 |

Reach curve S(d) = share of breaks whose max return got to depth d (L × (1 − d)) or above, % of breaks (d < b only; real 2025 / real 2026 / real pooled / twin) and the density in the step:

| d % below the level | real 2025 | real 2026 | real pooled | twin | real pooled − twin pp | real step mass % of breaks (S(d) − S(d_prev)) | twin step mass |
|---|---|---|---|---|---|---|---|
| -0.5 | 67.9 (168) | 66.4 (271) | 67.0 (439) | 24.5 (1619) | 42.5 | — | — |
| -0.2 | 73.2 (168) | 72.0 (271) | 72.4 (439) | 29.8 (1619) | 42.6 | 5.5 | 5.4 |
| 0 | 78.0 (168) | 77.5 (271) | 77.7 (439) | 33.5 (1619) | 44.1 | 5.2 | 3.7 |
| 0.1 | 80.4 (168) | 79.7 (271) | 80.0 (439) | 36.5 (1619) | 43.5 | 2.3 | 3.0 |
| 0.2 | 83.3 (168) | 81.2 (271) | 82.0 (439) | 39.5 (1619) | 42.5 | 2.1 | 3.0 |
| 0.3 | 86.9 (168) | 84.5 (271) | 85.4 (439) | 43.2 (1619) | 42.2 | 3.4 | 3.7 |
| 0.4 | 88.7 (168) | 87.5 (271) | 87.9 (439) | 46.9 (1619) | 41.0 | 2.5 | 3.7 |
| 0.5 | 89.3 (168) | 90.0 (271) | 89.7 (439) | 51.9 (1619) | 37.8 | 1.8 | 5.0 |
| 0.6 | 91.1 (168) | 93.0 (271) | 92.3 (439) | 56.6 (1619) | 35.6 | 2.5 | 4.7 |
| 0.75 | 94.6 (168) | 94.8 (271) | 94.8 (439) | 63.0 (1619) | 31.8 | 2.5 | 6.4 |
| 0.9 | 97.6 (168) | 98.9 (271) | 98.4 (439) | 68.8 (1619) | 29.6 | 3.6 | 5.8 |

Reach in NATR multiples (depth = k × NATR below the level; defined where k × NATR < b):

| k NATR | real pooled S % (n defined) | twin S % (n) | real − twin pp |
|---|---|---|---|
| 0 | 77.7 (439) | 33.5 (1618) | 44.2 |
| 0.1 | 78.6 (439) | 35.2 (1618) | 43.4 |
| 0.25 | 81.1 (438) | 36.1 (1614) | 45.0 |
| 0.5 | 84.5 (432) | 39.0 (1591) | 45.5 |
| 0.75 | 87.3 (417) | 41.0 (1541) | 46.3 |
| 1 | 90.1 (403) | 43.2 (1485) | 46.9 |
| 1.5 | 93.6 (313) | 46.2 (1306) | 47.4 |

Swing chain (zigzag turn 0.3 % after the break; peaks of the bounces): share with a first peak, depth of H1 and the lower-high gap H1 − H2 (% of the level), share of the second peaks at or above H1 − 0.1 % and above H1:

| group | breaks | with H1 % | H1 depth p25 / p50 / p75 | with H2 % | H1 − H2 gap p25 / p50 / p75 | H2 ≥ H1 − 0.1 % of the H2 | H2 above H1 % of the H2 |
|---|---|---|---|---|---|---|---|
| real | 439 | 100.0 | 0.41 / 0.65 / 0.84 | 100.0 | -0.08 / 0.00 / 0.15 | 67.7 | 37.4 |
| twin | 1619 | 99.9 | 0.69 / 1.14 / 2.19 | 98.8 | -0.23 / 0.00 / 0.21 | 64.4 | 48.8 |

Re-sell at first touch of the anchor (fill at the anchor on the first print strictly above it; raw 60 min forward; MAE / MFE in % of the fill; stop-first share of the resolved = stop / (stop + take) for stop s above the fill, take t below; a driftless walk gives t / (s + t) = 67 / 80 / 50 / 67 %; «L5» = the stop at L × 1.005):

| anchor | group | n filled | mean MAE | mean MFE | MAE ≥ 1 % share | MFE ≥ 1 % share | stop-first s0.5 t1.0 (open) | stop-first s0.5 t2.0 (open) | stop-first s1.0 t1.0 (open) | stop-first s1.0 t2.0 (open) | L5 t1 stop-first (open) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 % | real | 341 | 2.94 | 3.35 | 76 % | 72 % | 68 % (0) | 81 % (4) | 52 % (5) | 70 % (19) | 68 % (0) |
| 0 % | twin | 543 | 2.96 | 2.23 | 67 % | 67 % | 68 % (13) | 85 % (48) | 52 % (40) | 73 % (96) | 68 % (13) |
| 0.1 % | real | 351 | 2.95 | 3.40 | 76 % | 74 % | 63 % (0) | 78 % (6) | 50 % (4) | 68 % (21) | 61 % (0) |
| 0.1 % | twin | 591 | 2.85 | 2.15 | 64 % | 64 % | 68 % (25) | 85 % (58) | 52 % (59) | 73 % (119) | 64 % (29) |
| 0.2 % | real | 360 | 2.96 | 3.43 | 76 % | 73 % | 62 % (0) | 77 % (5) | 50 % (3) | 66 % (20) | 57 % (1) |
| 0.2 % | twin | 640 | 2.73 | 2.11 | 62 % | 62 % | 68 % (33) | 86 % (73) | 53 % (68) | 72 % (135) | 61 % (47) |
| 0.3 % | real | 375 | 2.93 | 3.47 | 75 % | 74 % | 61 % (0) | 77 % (6) | 47 % (3) | 65 % (21) | 51 % (1) |
| 0.3 % | twin | 700 | 2.56 | 2.05 | 59 % | 62 % | 67 % (34) | 84 % (88) | 52 % (82) | 70 % (164) | 57 % (64) |
| 0.4 % | real | 386 | 2.94 | 3.48 | 74 % | 74 % | 60 % (0) | 78 % (7) | 45 % (2) | 64 % (19) | 47 % (1) |
| 0.4 % | twin | 760 | 2.45 | 1.97 | 57 % | 61 % | 66 % (41) | 83 % (104) | 50 % (94) | 71 % (198) | 53 % (87) |
| 0.5 % | real | 394 | 2.97 | 3.48 | 76 % | 75 % | 60 % (0) | 76 % (7) | 44 % (0) | 64 % (15) | 44 % (1) |
| 0.5 % | twin | 841 | 2.32 | 1.93 | 55 % | 59 % | 65 % (52) | 80 % (119) | 49 % (129) | 69 % (235) | 49 % (129) |
| 0.6 % | real | 405 | 2.97 | 3.53 | 74 % | 73 % | 64 % (1) | 78 % (5) | 43 % (4) | 63 % (16) | 42 % (5) |
| 0.6 % | twin | 917 | 2.17 | 1.94 | 52 % | 59 % | 63 % (69) | 79 % (153) | 48 % (145) | 69 % (277) | 45 % (160) |
| 0.75 % | real | 416 | 3.03 | 3.53 | 76 % | 72 % | 67 % (0) | 80 % (5) | 45 % (3) | 63 % (17) | 41 % (5) |
| 0.75 % | twin | 1020 | 2.07 | 1.84 | 51 % | 56 % | 66 % (89) | 82 % (191) | 49 % (187) | 71 % (337) | 42 % (232) |
| 0.9 % | real | 432 | 3.07 | 3.50 | 78 % | 73 % | 69 % (0) | 83 % (4) | 49 % (2) | 66 % (16) | 39 % (6) |
| 0.9 % | twin | 1114 | 2.01 | 1.75 | 50 % | 54 % | 69 % (113) | 83 % (197) | 50 % (221) | 70 % (370) | 40 % (301) |

N5 = the time-shift null on the SAME setups: 5 entries per break at random times uniform in [break, break + 60 min] (fill = the print at that time, no bounce condition, the same 60 min forward and the same first-passage rules), grouped by the depth of the fill below the level (± 0.1 % around the anchor). The first-touch rows above are the entries that ARRIVE from below at that depth; N5 is any time at that depth after the break:

| depth of the fill % | group | n fills | stop-first s0.5 t1.0 (open) | stop-first s0.5 t2.0 (open) | stop-first s1.0 t1.0 (open) | stop-first s1.0 t2.0 (open) | L5 t1 stop-first (open) |
|---|---|---|---|---|---|---|---|
| 0.1 ± 0.1 | real N5 | 99 | 63 % (0) | 80 % (2) | 47 % (2) | 68 % (7) | 62 % (0) |
| 0.1 ± 0.1 | twin N5 | 193 | 59 % (7) | 80 % (32) | 45 % (27) | 66 % (61) | 55 % (15) |
| 0.3 ± 0.1 | real N5 | 82 | 66 % (0) | 86 % (4) | 52 % (0) | 79 % (10) | 55 % (0) |
| 0.3 ± 0.1 | twin N5 | 214 | 69 % (31) | 86 % (54) | 50 % (65) | 74 % (98) | 55 % (55) |
| 0.5 ± 0.1 | real N5 | 92 | 74 % (0) | 89 % (3) | 60 % (0) | 78 % (6) | 61 % (0) |
| 0.5 ± 0.1 | twin N5 | 333 | 64 % (44) | 82 % (71) | 48 % (85) | 67 % (128) | 47 % (87) |
| 0.75 ± 0.15 | real N5 | 151 | 64 % (0) | 83 % (2) | 52 % (2) | 69 % (7) | 45 % (6) |
| 0.75 ± 0.15 | twin N5 | 725 | 66 % (140) | 84 % (226) | 45 % (246) | 69 % (368) | 38 % (288) |

After the max return (60 min raw forward from the peak; the peak is the maximum of the window, so this is hindsight): further fall share ≥ 1 % / ≥ 2.5 % and rise above the peak share ≥ 1 %, by depth bin (real / twin):

| depth bin of Rmax % | group | n | fall ≥ 1 % | fall ≥ 2.5 % | rise ≥ 1 % |
|---|---|---|---|---|---|
| < 0 (back above the level) | real | 341 | 98 % | 78 % | 19 % |
| < 0 (back above the level) | twin | 543 | 91 % | 59 % | 25 % |
| [0, 0.1) | real | 10 | 100 % | 80 % | 10 % |
| [0, 0.1) | twin | 48 | 73 % | 27 % | 21 % |
| [0.1, 0.2) | real | 9 | 100 % | 89 % | 11 % |
| [0.1, 0.2) | twin | 49 | 80 % | 37 % | 10 % |
| [0.2, 0.3) | real | 15 | 100 % | 87 % | 7 % |
| [0.2, 0.3) | twin | 60 | 82 % | 38 % | 10 % |
| [0.3, 0.5) | real | 19 | 100 % | 84 % | 5 % |
| [0.3, 0.5) | twin | 141 | 79 % | 30 % | 8 % |
| [0.5, 0.75) | real | 22 | 100 % | 82 % | 0 % |
| [0.5, 0.75) | twin | 179 | 79 % | 32 % | 6 % |
| [0.75, 1) | real | 20 | 100 % | 70 % | 5 % |
| [0.75, 1) | twin | 162 | 80 % | 31 % | 3 % |
| >= 1 | real | 3 | 100 % | 100 % | 0 % |
| >= 1 | twin | 437 | 95 % | 65 % | 10 % |

## b = 1.0 %, W = 15 min (side): real breaks 439 (no break within 60 min: 176), twin breaks 1619

Distribution of the max return depth (percentiles over breaks; % of the level, and in NATR):

| group | n | p10 | p25 | p50 | p75 | p90 | p50 in NATR | p25 in NATR | p75 in NATR | NATR p50 % |
|---|---|---|---|---|---|---|---|---|---|---|
| real 2025 | 168 | -2.77 | -1.51 | -0.40 | 0.19 | 0.76 | -0.66 | -2.14 | 0.33 | 0.51 |
| real 2026 | 271 | -2.57 | -1.28 | -0.30 | 0.26 | 0.64 | -0.57 | -2.24 | 0.51 | 0.56 |
| real pooled | 439 | -2.63 | -1.38 | -0.32 | 0.25 | 0.68 | -0.63 | -2.21 | 0.44 | 0.54 |
| twin pooled | 1619 | -0.39 | 0.41 | 0.84 | 1.58 | 3.00 | 3.16 | 1.09 | 5.48 | 0.35 |

Reach curve S(d) = share of breaks whose max return got to depth d (L × (1 − d)) or above, % of breaks (d < b only; real 2025 / real 2026 / real pooled / twin) and the density in the step:

| d % below the level | real 2025 | real 2026 | real pooled | twin | real pooled − twin pp | real step mass % of breaks (S(d) − S(d_prev)) | twin step mass |
|---|---|---|---|---|---|---|---|
| -0.5 | 45.8 (168) | 44.6 (271) | 45.1 (439) | 9.5 (1619) | 35.7 | — | — |
| -0.2 | 57.7 (168) | 55.0 (271) | 56.0 (439) | 11.6 (1619) | 44.5 | 10.9 | 2.1 |
| 0 | 66.1 (168) | 63.8 (271) | 64.7 (439) | 13.4 (1619) | 51.3 | 8.7 | 1.9 |
| 0.1 | 69.6 (168) | 68.3 (271) | 68.8 (439) | 15.5 (1619) | 53.3 | 4.1 | 2.1 |
| 0.2 | 75.0 (168) | 70.8 (271) | 72.4 (439) | 17.5 (1619) | 55.0 | 3.6 | 2.0 |
| 0.3 | 79.8 (168) | 77.5 (271) | 78.4 (439) | 21.3 (1619) | 57.1 | 5.9 | 3.8 |
| 0.4 | 81.0 (168) | 81.5 (271) | 81.3 (439) | 24.7 (1619) | 56.6 | 3.0 | 3.4 |
| 0.5 | 82.1 (168) | 84.9 (271) | 83.8 (439) | 28.6 (1619) | 55.2 | 2.5 | 3.9 |
| 0.6 | 85.1 (168) | 88.6 (271) | 87.2 (439) | 34.1 (1619) | 53.1 | 3.4 | 5.5 |
| 0.75 | 88.7 (168) | 93.0 (271) | 91.3 (439) | 43.7 (1619) | 47.6 | 4.1 | 9.6 |
| 0.9 | 95.8 (168) | 97.4 (271) | 96.8 (439) | 53.1 (1619) | 43.8 | 5.5 | 9.3 |

Reach in NATR multiples (depth = k × NATR below the level; defined where k × NATR < b):

| k NATR | real pooled S % (n defined) | twin S % (n) | real − twin pp |
|---|---|---|---|
| 0 | 64.7 (439) | 13.3 (1618) | 51.3 |
| 0.1 | 67.2 (439) | 14.2 (1618) | 53.0 |
| 0.25 | 70.8 (438) | 15.5 (1614) | 55.3 |
| 0.5 | 75.5 (432) | 18.2 (1591) | 57.3 |
| 0.75 | 81.3 (417) | 21.0 (1541) | 60.3 |
| 1 | 84.6 (403) | 22.6 (1485) | 62.0 |
| 1.5 | 89.1 (313) | 25.0 (1306) | 64.2 |

Swing chain (zigzag turn 0.3 % after the break; peaks of the bounces): share with a first peak, depth of H1 and the lower-high gap H1 − H2 (% of the level), share of the second peaks at or above H1 − 0.1 % and above H1:

| group | breaks | with H1 % | H1 depth p25 / p50 / p75 | with H2 % | H1 − H2 gap p25 / p50 / p75 | H2 ≥ H1 − 0.1 % of the H2 | H2 above H1 % of the H2 |
|---|---|---|---|---|---|---|---|
| real | 439 | 100.0 | 0.41 / 0.65 / 0.84 | 99.8 | -0.08 / 0.00 / 0.15 | 67.8 | 37.4 |
| twin | 1619 | 97.3 | 0.71 / 1.16 / 2.21 | 82.8 | -0.21 / 0.00 / 0.20 | 65.0 | 48.8 |

Re-sell at first touch of the anchor (fill at the anchor on the first print strictly above it; raw 60 min forward; MAE / MFE in % of the fill; stop-first share of the resolved = stop / (stop + take) for stop s above the fill, take t below; a driftless walk gives t / (s + t) = 67 / 80 / 50 / 67 %; «L5» = the stop at L × 1.005):

| anchor | group | n filled | mean MAE | mean MFE | MAE ≥ 1 % share | MFE ≥ 1 % share | stop-first s0.5 t1.0 (open) | stop-first s0.5 t2.0 (open) | stop-first s1.0 t1.0 (open) | stop-first s1.0 t2.0 (open) | L5 t1 stop-first (open) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 % | real | 284 | 3.02 | 3.56 | 78 % | 73 % | 67 % (0) | 81 % (4) | 52 % (4) | 72 % (16) | 67 % (0) |
| 0 % | twin | 217 | 3.36 | 2.72 | 77 % | 74 % | 71 % (1) | 87 % (6) | 57 % (5) | 75 % (15) | 71 % (1) |
| 0.1 % | real | 302 | 3.09 | 3.55 | 79 % | 74 % | 63 % (0) | 79 % (5) | 51 % (3) | 71 % (17) | 61 % (0) |
| 0.1 % | twin | 251 | 3.22 | 2.56 | 75 % | 72 % | 71 % (4) | 87 % (13) | 56 % (8) | 74 % (24) | 66 % (4) |
| 0.2 % | real | 318 | 3.10 | 3.51 | 79 % | 73 % | 63 % (0) | 79 % (4) | 51 % (2) | 69 % (16) | 57 % (1) |
| 0.2 % | twin | 283 | 3.03 | 2.46 | 69 % | 70 % | 69 % (8) | 85 % (19) | 55 % (14) | 72 % (35) | 62 % (10) |
| 0.3 % | real | 344 | 2.99 | 3.55 | 76 % | 74 % | 62 % (0) | 78 % (5) | 48 % (3) | 67 % (19) | 51 % (1) |
| 0.3 % | twin | 345 | 2.76 | 2.35 | 65 % | 68 % | 67 % (9) | 81 % (27) | 52 % (20) | 69 % (54) | 57 % (16) |
| 0.4 % | real | 357 | 2.99 | 3.55 | 76 % | 74 % | 61 % (0) | 79 % (5) | 46 % (2) | 65 % (17) | 47 % (1) |
| 0.4 % | twin | 400 | 2.69 | 2.26 | 62 % | 67 % | 66 % (10) | 82 % (36) | 50 % (30) | 70 % (79) | 53 % (28) |
| 0.5 % | real | 368 | 3.02 | 3.54 | 77 % | 74 % | 61 % (0) | 78 % (4) | 45 % (0) | 65 % (12) | 44 % (1) |
| 0.5 % | twin | 463 | 2.63 | 2.13 | 60 % | 62 % | 66 % (18) | 79 % (49) | 52 % (51) | 69 % (102) | 52 % (51) |
| 0.6 % | real | 383 | 3.00 | 3.59 | 75 % | 73 % | 64 % (1) | 78 % (4) | 44 % (4) | 64 % (13) | 43 % (5) |
| 0.6 % | twin | 552 | 2.36 | 2.05 | 55 % | 61 % | 63 % (30) | 79 % (75) | 50 % (78) | 69 % (148) | 47 % (85) |
| 0.75 % | real | 401 | 3.03 | 3.57 | 77 % | 72 % | 67 % (0) | 81 % (5) | 46 % (3) | 64 % (16) | 41 % (5) |
| 0.75 % | twin | 708 | 2.07 | 1.88 | 52 % | 57 % | 64 % (57) | 80 % (124) | 49 % (125) | 69 % (218) | 42 % (161) |
| 0.9 % | real | 425 | 3.08 | 3.51 | 79 % | 73 % | 69 % (0) | 83 % (4) | 49 % (2) | 66 % (15) | 40 % (6) |
| 0.9 % | twin | 859 | 1.94 | 1.73 | 50 % | 53 % | 69 % (86) | 83 % (153) | 50 % (176) | 70 % (289) | 40 % (239) |

After the max return (60 min raw forward from the peak; the peak is the maximum of the window, so this is hindsight): further fall share ≥ 1 % / ≥ 2.5 % and rise above the peak share ≥ 1 %, by depth bin (real / twin):

| depth bin of Rmax % | group | n | fall ≥ 1 % | fall ≥ 2.5 % | rise ≥ 1 % |
|---|---|---|---|---|---|
| < 0 (back above the level) | real | 284 | 96 % | 60 % | 43 % |
| < 0 (back above the level) | twin | 217 | 94 % | 65 % | 44 % |
| [0, 0.1) | real | 18 | 94 % | 78 % | 67 % |
| [0, 0.1) | twin | 34 | 74 % | 32 % | 47 % |
| [0.1, 0.2) | real | 16 | 94 % | 56 % | 38 % |
| [0.1, 0.2) | twin | 32 | 75 % | 38 % | 19 % |
| [0.2, 0.3) | real | 26 | 92 % | 77 % | 19 % |
| [0.2, 0.3) | twin | 62 | 71 % | 31 % | 35 % |
| [0.3, 0.5) | real | 24 | 100 % | 71 % | 29 % |
| [0.3, 0.5) | twin | 118 | 75 % | 32 % | 28 % |
| [0.5, 0.75) | real | 33 | 100 % | 73 % | 12 % |
| [0.5, 0.75) | twin | 245 | 64 % | 23 % | 19 % |
| [0.75, 1) | real | 33 | 100 % | 67 % | 21 % |
| [0.75, 1) | twin | 276 | 63 % | 20 % | 19 % |
| >= 1 | real | 5 | 100 % | 100 % | 0 % |
| >= 1 | twin | 635 | 83 % | 46 % | 34 % |

## b = 0.3 %, W = 60 min (side): real breaks 536 (no break within 60 min: 79), twin breaks 1833

Distribution of the max return depth (percentiles over breaks; % of the level, and in NATR):

| group | n | p10 | p25 | p50 | p75 | p90 | p50 in NATR | p25 in NATR | p75 in NATR | NATR p50 % |
|---|---|---|---|---|---|---|---|---|---|---|
| real 2025 | 213 | -6.46 | -4.02 | -1.93 | -0.69 | -0.03 | -3.58 | -7.26 | -1.33 | 0.50 |
| real 2026 | 323 | -5.13 | -3.07 | -1.68 | -0.54 | -0.08 | -2.88 | -5.42 | -0.83 | 0.53 |
| real pooled | 536 | -5.88 | -3.46 | -1.74 | -0.59 | -0.07 | -3.10 | -5.98 | -1.10 | 0.52 |
| twin pooled | 1833 | -2.35 | -0.68 | 0.17 | 0.91 | 2.11 | 0.63 | -2.39 | 3.03 | 0.31 |

Reach curve S(d) = share of breaks whose max return got to depth d (L × (1 − d)) or above, % of breaks (d < b only; real 2025 / real 2026 / real pooled / twin) and the density in the step:

| d % below the level | real 2025 | real 2026 | real pooled | twin | real pooled − twin pp | real step mass % of breaks (S(d) − S(d_prev)) | twin step mass |
|---|---|---|---|---|---|---|---|
| -0.5 | 79.8 (213) | 75.2 (323) | 77.1 (536) | 28.5 (1833) | 48.6 | — | — |
| -0.2 | 85.9 (213) | 83.6 (323) | 84.5 (536) | 37.8 (1833) | 46.7 | 7.5 | 9.3 |
| 0 | 90.1 (213) | 92.3 (323) | 91.4 (536) | 43.1 (1833) | 48.3 | 6.9 | 5.3 |
| 0.1 | 95.3 (213) | 94.1 (323) | 94.6 (536) | 47.1 (1833) | 47.5 | 3.2 | 4.0 |
| 0.2 | 98.1 (213) | 96.6 (323) | 97.2 (536) | 51.5 (1833) | 45.7 | 2.6 | 4.4 |

Reach in NATR multiples (depth = k × NATR below the level; defined where k × NATR < b):

| k NATR | real pooled S % (n defined) | twin S % (n) | real − twin pp |
|---|---|---|---|
| 0 | 91.4 (536) | 43.1 (1832) | 48.4 |
| 0.1 | 93.4 (533) | 44.8 (1824) | 48.6 |
| 0.25 | 95.7 (512) | 46.3 (1739) | 49.4 |
| 0.5 | 97.8 (361) | 47.5 (1452) | 50.3 |
| 0.75 | 97.1 (34) | 50.0 (1135) | 47.0 |
| 1 | 100.0 (3) | 53.3 (891) | 46.7 |
| 1.5 | — (0) | 59.7 (523) | — |

Swing chain (zigzag turn 0.3 % after the break; peaks of the bounces): share with a first peak, depth of H1 and the lower-high gap H1 − H2 (% of the level), share of the second peaks at or above H1 − 0.1 % and above H1:

| group | breaks | with H1 % | H1 depth p25 / p50 / p75 | with H2 % | H1 − H2 gap p25 / p50 / p75 | H2 ≥ H1 − 0.1 % of the H2 | H2 above H1 % of the H2 |
|---|---|---|---|---|---|---|---|
| real | 536 | 100.0 | -0.09 / 0.05 / 0.24 | 100.0 | -0.06 / 0.03 / 0.18 | 63.6 | 36.6 |
| twin | 1833 | 99.6 | 0.27 / 0.89 / 1.93 | 96.6 | -0.23 / 0.00 / 0.20 | 64.9 | 49.3 |

Re-sell at first touch of the anchor (fill at the anchor on the first print strictly above it; raw 60 min forward; MAE / MFE in % of the fill; stop-first share of the resolved = stop / (stop + take) for stop s above the fill, take t below; a driftless walk gives t / (s + t) = 67 / 80 / 50 / 67 %; «L5» = the stop at L × 1.005):

| anchor | group | n filled | mean MAE | mean MFE | MAE ≥ 1 % share | MFE ≥ 1 % share | stop-first s0.5 t1.0 (open) | stop-first s0.5 t2.0 (open) | stop-first s1.0 t1.0 (open) | stop-first s1.0 t2.0 (open) | L5 t1 stop-first (open) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 % | real | 490 | 2.76 | 3.26 | 73 % | 74 % | 59 % (0) | 74 % (4) | 44 % (4) | 64 % (21) | 59 % (0) |
| 0 % | twin | 790 | 2.39 | 1.89 | 57 % | 60 % | 67 % (67) | 85 % (138) | 50 % (119) | 73 % (232) | 67 % (67) |
| 0.1 % | real | 507 | 2.76 | 3.38 | 73 % | 76 % | 55 % (0) | 71 % (5) | 42 % (3) | 61 % (21) | 52 % (0) |
| 0.1 % | twin | 863 | 2.30 | 1.81 | 54 % | 57 % | 69 % (85) | 86 % (156) | 51 % (156) | 74 % (276) | 64 % (106) |
| 0.2 % | real | 521 | 2.78 | 3.47 | 73 % | 77 % | 54 % (0) | 73 % (4) | 40 % (1) | 61 % (21) | 47 % (1) |
| 0.2 % | twin | 944 | 2.18 | 1.76 | 52 % | 53 % | 70 % (107) | 87 % (175) | 52 % (196) | 73 % (315) | 61 % (156) |

After the max return (60 min raw forward from the peak; the peak is the maximum of the window, so this is hindsight): further fall share ≥ 1 % / ≥ 2.5 % and rise above the peak share ≥ 1 %, by depth bin (real / twin):

| depth bin of Rmax % | group | n | fall ≥ 1 % | fall ≥ 2.5 % | rise ≥ 1 % |
|---|---|---|---|---|---|
| < 0 (back above the level) | real | 490 | 98 % | 77 % | 17 % |
| < 0 (back above the level) | twin | 790 | 85 % | 48 % | 20 % |
| [0, 0.1) | real | 17 | 100 % | 100 % | 0 % |
| [0, 0.1) | twin | 73 | 70 % | 21 % | 12 % |
| [0.1, 0.2) | real | 14 | 100 % | 100 % | 0 % |
| [0.1, 0.2) | twin | 81 | 67 % | 28 % | 6 % |
| [0.2, 0.3) | real | 11 | 100 % | 100 % | 0 % |
| [0.2, 0.3) | twin | 102 | 72 % | 20 % | 6 % |
| [0.3, 0.5) | real | 4 | 100 % | 100 % | 0 % |
| [0.3, 0.5) | twin | 148 | 75 % | 29 % | 6 % |
| [0.5, 0.75) | twin | 119 | 82 % | 35 % | 9 % |
| [0.75, 1) | twin | 91 | 85 % | 37 % | 3 % |
| >= 1 | twin | 429 | 95 % | 66 % | 10 % |

## b = 0.3 %, W = 15 min (side): real breaks 536 (no break within 60 min: 79), twin breaks 1833

Distribution of the max return depth (percentiles over breaks; % of the level, and in NATR):

| group | n | p10 | p25 | p50 | p75 | p90 | p50 in NATR | p25 in NATR | p75 in NATR | NATR p50 % |
|---|---|---|---|---|---|---|---|---|---|---|
| real 2025 | 213 | -3.46 | -1.93 | -0.96 | -0.21 | 0.05 | -1.73 | -3.40 | -0.43 | 0.50 |
| real 2026 | 323 | -2.67 | -1.58 | -0.73 | -0.19 | 0.07 | -1.23 | -2.71 | -0.35 | 0.53 |
| real pooled | 536 | -2.95 | -1.75 | -0.81 | -0.20 | 0.05 | -1.50 | -2.89 | -0.38 | 0.52 |
| twin pooled | 1833 | -0.66 | 0.07 | 0.52 | 1.38 | 2.75 | 2.06 | 0.30 | 4.48 | 0.31 |

Reach curve S(d) = share of breaks whose max return got to depth d (L × (1 − d)) or above, % of breaks (d < b only; real 2025 / real 2026 / real pooled / twin) and the density in the step:

| d % below the level | real 2025 | real 2026 | real pooled | twin | real pooled − twin pp | real step mass % of breaks (S(d) − S(d_prev)) | twin step mass |
|---|---|---|---|---|---|---|---|
| -0.5 | 62.4 (213) | 59.4 (323) | 60.6 (536) | 11.7 (1833) | 48.9 | — | — |
| -0.2 | 75.6 (213) | 74.3 (323) | 74.8 (536) | 16.7 (1833) | 58.1 | 14.2 | 5.0 |
| 0 | 86.4 (213) | 87.6 (323) | 87.1 (536) | 21.5 (1833) | 65.6 | 12.3 | 4.8 |
| 0.1 | 92.5 (213) | 91.6 (323) | 92.0 (536) | 26.2 (1833) | 65.8 | 4.9 | 4.6 |
| 0.2 | 97.2 (213) | 96.0 (323) | 96.5 (536) | 31.4 (1833) | 65.1 | 4.5 | 5.2 |

Reach in NATR multiples (depth = k × NATR below the level; defined where k × NATR < b):

| k NATR | real pooled S % (n defined) | twin S % (n) | real − twin pp |
|---|---|---|---|
| 0 | 87.1 (536) | 21.5 (1832) | 65.6 |
| 0.1 | 90.2 (533) | 23.2 (1824) | 67.0 |
| 0.25 | 93.4 (512) | 24.8 (1739) | 68.6 |
| 0.5 | 97.2 (361) | 25.8 (1452) | 71.4 |
| 0.75 | 91.2 (34) | 28.4 (1135) | 62.8 |
| 1 | 100.0 (3) | 30.3 (891) | 69.7 |
| 1.5 | — (0) | 36.9 (523) | — |

Swing chain (zigzag turn 0.3 % after the break; peaks of the bounces): share with a first peak, depth of H1 and the lower-high gap H1 − H2 (% of the level), share of the second peaks at or above H1 − 0.1 % and above H1:

| group | breaks | with H1 % | H1 depth p25 / p50 / p75 | with H2 % | H1 − H2 gap p25 / p50 / p75 | H2 ≥ H1 − 0.1 % of the H2 | H2 above H1 % of the H2 |
|---|---|---|---|---|---|---|---|
| real | 536 | 100.0 | -0.09 / 0.05 / 0.24 | 100.0 | -0.06 / 0.03 / 0.18 | 63.6 | 36.6 |
| twin | 1833 | 93.2 | 0.32 / 0.97 / 2.11 | 75.0 | -0.22 / 0.00 / 0.19 | 66.1 | 49.9 |

Re-sell at first touch of the anchor (fill at the anchor on the first print strictly above it; raw 60 min forward; MAE / MFE in % of the fill; stop-first share of the resolved = stop / (stop + take) for stop s above the fill, take t below; a driftless walk gives t / (s + t) = 67 / 80 / 50 / 67 %; «L5» = the stop at L × 1.005):

| anchor | group | n filled | mean MAE | mean MFE | MAE ≥ 1 % share | MFE ≥ 1 % share | stop-first s0.5 t1.0 (open) | stop-first s0.5 t2.0 (open) | stop-first s1.0 t1.0 (open) | stop-first s1.0 t2.0 (open) | L5 t1 stop-first (open) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 % | real | 467 | 2.81 | 3.30 | 74 % | 74 % | 59 % (0) | 74 % (4) | 45 % (3) | 64 % (19) | 59 % (0) |
| 0 % | twin | 395 | 2.42 | 2.11 | 60 % | 63 % | 68 % (20) | 85 % (48) | 52 % (44) | 73 % (95) | 68 % (20) |
| 0.1 % | real | 493 | 2.80 | 3.42 | 74 % | 76 % | 55 % (0) | 71 % (5) | 42 % (2) | 61 % (19) | 52 % (0) |
| 0.1 % | twin | 480 | 2.23 | 1.92 | 56 % | 58 % | 71 % (42) | 87 % (79) | 53 % (79) | 74 % (142) | 65 % (51) |
| 0.2 % | real | 517 | 2.80 | 3.47 | 73 % | 76 % | 54 % (0) | 73 % (4) | 41 % (1) | 61 % (21) | 47 % (1) |
| 0.2 % | twin | 575 | 2.02 | 1.77 | 51 % | 53 % | 71 % (67) | 87 % (107) | 52 % (125) | 73 % (194) | 61 % (99) |

After the max return (60 min raw forward from the peak; the peak is the maximum of the window, so this is hindsight): further fall share ≥ 1 % / ≥ 2.5 % and rise above the peak share ≥ 1 %, by depth bin (real / twin):

| depth bin of Rmax % | group | n | fall ≥ 1 % | fall ≥ 2.5 % | rise ≥ 1 % |
|---|---|---|---|---|---|
| < 0 (back above the level) | real | 467 | 94 % | 59 % | 42 % |
| < 0 (back above the level) | twin | 395 | 80 % | 45 % | 32 % |
| [0, 0.1) | real | 26 | 100 % | 85 % | 27 % |
| [0, 0.1) | twin | 85 | 53 % | 16 % | 24 % |
| [0.1, 0.2) | real | 24 | 92 % | 79 % | 21 % |
| [0.1, 0.2) | twin | 95 | 54 % | 18 % | 14 % |
| [0.2, 0.3) | real | 15 | 100 % | 80 % | 7 % |
| [0.2, 0.3) | twin | 132 | 56 % | 14 % | 21 % |
| [0.3, 0.5) | real | 4 | 100 % | 100 % | 0 % |
| [0.3, 0.5) | twin | 194 | 61 % | 25 % | 20 % |
| [0.5, 0.75) | twin | 175 | 68 % | 23 % | 21 % |
| [0.75, 1) | twin | 141 | 67 % | 27 % | 24 % |
| >= 1 | twin | 616 | 83 % | 47 % | 34 % |

## b = 2 NATR (min(2 × NATR of the 30 min before the fill, 5 %); the twin: before the pseudo-level start), W = 60 min (side): real breaks 436 (no break within 60 min: 179), twin breaks 1802

Distribution of the max return depth (percentiles over breaks; % of the level, and in NATR):

| group | n | p10 | p25 | p50 | p75 | p90 | p50 in NATR | p25 in NATR | p75 in NATR | NATR p50 % |
|---|---|---|---|---|---|---|---|---|---|---|
| real 2025 | 165 | -6.01 | -2.87 | -1.22 | 0.04 | 0.57 | -2.21 | -5.05 | 0.09 | 0.51 |
| real 2026 | 271 | -4.69 | -2.53 | -1.22 | -0.00 | 0.56 | -2.25 | -4.48 | -0.00 | 0.55 |
| real pooled | 436 | -5.48 | -2.56 | -1.22 | 0.02 | 0.57 | -2.22 | -4.79 | 0.04 | 0.53 |
| twin pooled | 1802 | -2.10 | -0.55 | 0.22 | 0.96 | 2.14 | 0.87 | -2.01 | 3.05 | 0.30 |

Reach in NATR multiples (depth = k × NATR below the level; defined where k × NATR < b):

| k NATR | real pooled S % (n defined) | twin S % (n) | real − twin pp |
|---|---|---|---|
| 0 | 74.8 (436) | 40.5 (1802) | 34.3 |
| 0.1 | 76.1 (436) | 42.1 (1802) | 34.1 |
| 0.25 | 79.1 (436) | 43.0 (1802) | 36.1 |
| 0.5 | 82.8 (436) | 45.9 (1802) | 36.9 |
| 0.75 | 86.0 (436) | 48.7 (1801) | 37.3 |
| 1 | 89.9 (435) | 51.5 (1796) | 38.4 |
| 1.5 | 95.1 (426) | 58.8 (1792) | 36.3 |

Swing chain (zigzag turn 0.3 % after the break; peaks of the bounces): share with a first peak, depth of H1 and the lower-high gap H1 − H2 (% of the level), share of the second peaks at or above H1 − 0.1 % and above H1:

| group | breaks | with H1 % | H1 depth p25 / p50 / p75 | with H2 % | H1 − H2 gap p25 / p50 / p75 | H2 ≥ H1 − 0.1 % of the H2 | H2 above H1 % of the H2 |
|---|---|---|---|---|---|---|---|
| real | 436 | 100.0 | 0.47 / 0.70 / 1.03 | 100.0 | -0.09 / 0.00 / 0.17 | 67.2 | 37.6 |
| twin | 1802 | 99.6 | 0.36 / 0.99 / 2.08 | 96.5 | -0.23 / 0.00 / 0.20 | 64.5 | 48.8 |

Re-sell at first touch of the anchor (fill at the anchor on the first print strictly above it; raw 60 min forward; MAE / MFE in % of the fill; stop-first share of the resolved = stop / (stop + take) for stop s above the fill, take t below; a driftless walk gives t / (s + t) = 67 / 80 / 50 / 67 %; «L5» = the stop at L × 1.005):

| anchor | group | n filled | mean MAE | mean MFE | MAE ≥ 1 % share | MFE ≥ 1 % share | stop-first s0.5 t1.0 (open) | stop-first s0.5 t2.0 (open) | stop-first s1.0 t1.0 (open) | stop-first s1.0 t2.0 (open) | L5 t1 stop-first (open) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 NATR | real | 326 | 2.88 | 2.85 | 75 % | 71 % | 69 % (0) | 81 % (4) | 52 % (6) | 71 % (20) | 69 % (0) |
| 0 NATR | twin | 730 | 2.37 | 1.78 | 57 % | 59 % | 67 % (68) | 87 % (138) | 51 % (119) | 75 % (226) | 67 % (68) |
| 0.1 NATR | real | 332 | 2.90 | 2.89 | 75 % | 72 % | 66 % (0) | 79 % (4) | 51 % (6) | 70 % (21) | 65 % (0) |
| 0.1 NATR | twin | 758 | 2.34 | 1.79 | 56 % | 59 % | 66 % (72) | 86 % (145) | 50 % (126) | 75 % (240) | 65 % (75) |
| 0.25 NATR | real | 345 | 2.88 | 3.06 | 74 % | 73 % | 61 % (0) | 74 % (6) | 50 % (4) | 66 % (21) | 59 % (0) |
| 0.25 NATR | twin | 775 | 2.36 | 1.77 | 56 % | 58 % | 66 % (75) | 87 % (152) | 51 % (131) | 75 % (245) | 64 % (80) |
| 0.5 NATR | real | 361 | 2.89 | 3.36 | 73 % | 75 % | 59 % (0) | 74 % (7) | 46 % (3) | 65 % (20) | 50 % (1) |
| 0.5 NATR | twin | 827 | 2.29 | 1.79 | 56 % | 57 % | 69 % (81) | 86 % (153) | 53 % (140) | 74 % (256) | 60 % (94) |
| 0.75 NATR | real | 375 | 2.92 | 3.38 | 71 % | 73 % | 62 % (0) | 79 % (7) | 45 % (5) | 63 % (23) | 47 % (1) |
| 0.75 NATR | twin | 877 | 2.27 | 1.77 | 54 % | 56 % | 68 % (87) | 85 % (170) | 51 % (159) | 74 % (291) | 57 % (115) |
| 1 NATR | real | 391 | 2.93 | 3.39 | 72 % | 73 % | 64 % (0) | 78 % (7) | 47 % (2) | 63 % (21) | 44 % (1) |
| 1 NATR | twin | 925 | 2.20 | 1.79 | 53 % | 55 % | 67 % (88) | 84 % (171) | 51 % (172) | 74 % (313) | 54 % (129) |
| 1.5 NATR | real | 405 | 2.94 | 3.25 | 75 % | 70 % | 71 % (0) | 83 % (4) | 49 % (2) | 65 % (17) | 42 % (5) |
| 1.5 NATR | twin | 1053 | 2.07 | 1.84 | 51 % | 55 % | 67 % (96) | 83 % (191) | 50 % (195) | 70 % (351) | 48 % (168) |

After the max return (60 min raw forward from the peak; the peak is the maximum of the window, so this is hindsight): further fall share ≥ 1 % / ≥ 2.5 % and rise above the peak share ≥ 1 %, by depth bin (real / twin):

| depth bin of Rmax % | group | n | fall ≥ 1 % | fall ≥ 2.5 % | rise ≥ 1 % |
|---|---|---|---|---|---|
| < 0 (back above the level) | real | 326 | 98 % | 75 % | 19 % |
| < 0 (back above the level) | twin | 730 | 84 % | 46 % | 21 % |
| [0, 0.1) | real | 12 | 100 % | 92 % | 8 % |
| [0, 0.1) | twin | 72 | 71 % | 22 % | 14 % |
| [0.1, 0.2) | real | 10 | 100 % | 80 % | 0 % |
| [0.1, 0.2) | twin | 79 | 62 % | 25 % | 6 % |
| [0.2, 0.3) | real | 13 | 100 % | 92 % | 15 % |
| [0.2, 0.3) | twin | 107 | 74 % | 23 % | 7 % |
| [0.3, 0.5) | real | 22 | 100 % | 82 % | 5 % |
| [0.3, 0.5) | twin | 157 | 78 % | 28 % | 7 % |
| [0.5, 0.75) | real | 27 | 100 % | 89 % | 0 % |
| [0.5, 0.75) | twin | 125 | 82 % | 38 % | 9 % |
| [0.75, 1) | real | 15 | 100 % | 73 % | 7 % |
| [0.75, 1) | twin | 95 | 85 % | 39 % | 4 % |
| >= 1 | real | 11 | 91 % | 73 % | 9 % |
| >= 1 | twin | 437 | 95 % | 66 % | 10 % |
