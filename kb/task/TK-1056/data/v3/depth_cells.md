# TK-1056 D0 depth cells: where the return after a break lands, by month, quarter and coin group (a description of seen data; no trial, no engine cell)

Source: `depth_rows.csv` (depth.py, 615 first-come base setups of `x_e25_cn`, entries 01.08.2025–13.11.2026, no day after 13.11.2026 read) + stored causal scores `mask48.csv` (TK-1048 `score48.py --mask`). Setups found: 615; setups without a (month, coin) score row: 0. Groups: Y = age < 60 d at the month start or unscored; R = NATR30h ≥ the 80th percentile of the month's valid pool coins (not Y); C = the rest. All numbers measured on seen data; bps = 1/100 of a percent of the level.

## A. Counts: setups, breaks (a print ≤ L × (1 − 1.0 %) within 60 min of the fill) and the days they sit on

| group | setups | breaks | no break | share broken % | distinct coins | distinct days | 2025 setups | 2026 setups |
|---|---|---|---|---|---|---|---|---|
| Y | 181 | 131 | 50 | 72 | 93 | 130 | 127 | 54 |
| R | 236 | 174 | 62 | 74 | 124 | 179 | 60 | 176 |
| C | 198 | 134 | 64 | 68 | 150 | 161 | 60 | 138 |
| all | 615 | 439 | 176 | 71 | 290 | 342 | 247 | 368 |

## B. Pooled: how deep, how soon (b = 1.0 %, W = 60 min main). S(d) = share of breaks whose max return got to d; day-block 90 % band; times in minutes after the break print, p25 / p50 / p75 among the breaks that got there

| group | breaks | S(-50 bps above) | S(0 bps = the level) | S(30 bps below) | S(50 bps below) | S(75 bps below) |
|---|---|---|---|---|---|---|
| real Y | 131 | 61 [54, 68] (80/131, 46 blocks) | 71 [64, 77] (93/131, 46 blocks) | 84 [79, 89] (110/131, 46 blocks) | 89 [84, 93] (116/131, 46 blocks) | 94 [90, 97] (123/131, 46 blocks) |
| real R | 174 | 71 [65, 77] (123/174, 64 blocks) | 82 [77, 87] (143/174, 64 blocks) | 87 [83, 90] (151/174, 64 blocks) | 91 [88, 94] (159/174, 64 blocks) | 97 [95, 99] (169/174, 64 blocks) |
| real C | 134 | 68 [61, 75] (91/134, 50 blocks) | 78 [72, 84] (105/134, 50 blocks) | 85 [80, 90] (114/134, 50 blocks) | 89 [84, 93] (119/134, 50 blocks) | 93 [88, 96] (124/134, 50 blocks) |
| real all | 439 | 67 [63, 71] (294/439, 68 blocks) | 78 [74, 81] (341/439, 68 blocks) | 85 [83, 88] (375/439, 68 blocks) | 90 [87, 92] (394/439, 68 blocks) | 95 [93, 97] (416/439, 68 blocks) |
| twin Y | 504 | 26 [23, 30] (133/504, 49 blocks) | 35 [32, 39] (177/504, 49 blocks) | 45 [42, 49] (229/504, 49 blocks) | 52 [49, 56] (263/504, 49 blocks) | 60 [56, 63] (301/504, 49 blocks) |
| twin R | 654 | 27 [23, 30] (175/654, 64 blocks) | 36 [33, 39] (235/654, 64 blocks) | 44 [40, 48] (287/654, 64 blocks) | 53 [49, 56] (345/654, 64 blocks) | 63 [60, 66] (414/654, 64 blocks) |
| twin C | 461 | 19 [16, 22] (88/461, 60 blocks) | 28 [25, 32] (131/461, 60 blocks) | 40 [36, 43] (184/461, 60 blocks) | 51 [47, 54] (233/461, 60 blocks) | 66 [62, 70] (305/461, 60 blocks) |
| twin all | 1619 | 24 [23, 26] (396/1619, 68 blocks) | 34 [32, 35] (543/1619, 68 blocks) | 43 [41, 45] (700/1619, 68 blocks) | 52 [50, 54] (841/1619, 68 blocks) | 63 [61, 65] (1020/1619, 68 blocks) |

Time to the first print above the anchor (minutes, p25 / p50 / p75; real, pooled and by group):

| group | -50 bps above | 0 bps (the level) | 30 bps below | 50 bps below | 75 bps below |
|---|---|---|---|---|---|
| real Y | 1.8 / 5.9 / 18.9 | 0.8 / 2.7 / 10.5 | 0.1 / 1.1 / 5.6 | 0.0 / 0.1 / 1.5 | 0.0 / 0.0 / 0.2 |
| real R | 2.3 / 6.4 / 19.7 | 0.5 / 2.4 / 7.6 | 0.0 / 0.7 / 4.1 | 0.0 / 0.2 / 1.7 | 0.0 / 0.0 / 0.2 |
| real C | 2.5 / 9.9 / 21.1 | 0.4 / 2.8 / 10.6 | 0.0 / 0.7 / 4.6 | 0.0 / 0.1 / 2.1 | 0.0 / 0.0 / 0.2 |
| real all | 2.2 / 6.8 / 20.7 | 0.5 / 2.7 / 8.8 | 0.0 / 0.8 / 4.9 | 0.0 / 0.1 / 1.8 | 0.0 / 0.0 / 0.2 |

## C. Where the return lands (real, b = 1.0 %, W = 60): the first bounce peak H1 (zigzag turn 0.3 % from the break print) and the max return Rmax of the window, by bps from the level; count (share of the breaks with that peak)


first bounce peak H1:

| group | n | above the level by > 100 | above by 50–100 | above by 0–50 | 0–25 below | 25–50 below | 50–75 below | 75–100 below | ≥ 100 below |
|---|---|---|---|---|---|---|---|---|---|
| real Y | 131 | 0 (0 %) | 2 (2 %) | 4 (3 %) | 5 (4 %) | 31 (24 %) | 38 (29 %) | 30 (23 %) | 21 (16 %) |
| real R | 174 | 0 (0 %) | 1 (1 %) | 5 (3 %) | 15 (9 %) | 37 (21 %) | 56 (32 %) | 42 (24 %) | 18 (10 %) |
| real C | 134 | 1 (1 %) | 0 (0 %) | 4 (3 %) | 15 (11 %) | 22 (16 %) | 52 (39 %) | 24 (18 %) | 16 (12 %) |
| real all | 439 | 1 (0 %) | 3 (1 %) | 13 (3 %) | 35 (8 %) | 90 (21 %) | 146 (33 %) | 96 (22 %) | 55 (13 %) |
| twin Y | 504 | 0 (0 %) | 1 (0 %) | 6 (1 %) | 21 (4 %) | 24 (5 %) | 80 (16 %) | 53 (11 %) | 319 (63 %) |
| twin R | 653 | 1 (0 %) | 3 (0 %) | 9 (1 %) | 23 (4 %) | 44 (7 %) | 101 (15 %) | 98 (15 %) | 374 (57 %) |
| twin C | 461 | 2 (0 %) | 1 (0 %) | 7 (2 %) | 20 (4 %) | 43 (9 %) | 89 (19 %) | 78 (17 %) | 221 (48 %) |
| twin all | 1618 | 3 (0 %) | 5 (0 %) | 22 (1 %) | 64 (4 %) | 111 (7 %) | 270 (17 %) | 229 (14 %) | 914 (56 %) |

max return Rmax:

| group | n | above the level by > 100 | above by 50–100 | above by 0–50 | 0–25 below | 25–50 below | 50–75 below | 75–100 below | ≥ 100 below |
|---|---|---|---|---|---|---|---|---|---|
| real Y | 131 | 66 (50 %) | 14 (11 %) | 13 (10 %) | 11 (8 %) | 12 (9 %) | 7 (5 %) | 7 (5 %) | 1 (1 %) |
| real R | 174 | 111 (64 %) | 12 (7 %) | 20 (11 %) | 8 (5 %) | 8 (5 %) | 10 (6 %) | 3 (2 %) | 2 (1 %) |
| real C | 134 | 75 (56 %) | 16 (12 %) | 14 (10 %) | 8 (6 %) | 6 (4 %) | 5 (4 %) | 10 (7 %) | 0 (0 %) |
| real all | 439 | 252 (57 %) | 42 (10 %) | 47 (11 %) | 27 (6 %) | 26 (6 %) | 22 (5 %) | 20 (5 %) | 3 (1 %) |
| twin Y | 504 | 109 (22 %) | 24 (5 %) | 44 (9 %) | 44 (9 %) | 42 (8 %) | 38 (8 %) | 35 (7 %) | 168 (33 %) |
| twin R | 654 | 131 (20 %) | 44 (7 %) | 60 (9 %) | 35 (5 %) | 75 (11 %) | 69 (11 %) | 72 (11 %) | 168 (26 %) |
| twin C | 461 | 59 (13 %) | 29 (6 %) | 43 (9 %) | 43 (9 %) | 59 (13 %) | 72 (16 %) | 55 (12 %) | 101 (22 %) |
| twin all | 1619 | 299 (18 %) | 97 (6 %) | 147 (9 %) | 122 (8 %) | 176 (11 %) | 179 (11 %) | 162 (10 %) | 437 (27 %) |

H1 depth and time, real, p25 / p50 / p75 (bps below the level; minutes after the break print), and the NATR scale (Rmax depth in NATR of the 30 min before the break, p50):

| group | breaks | H1 depth bps | time to H1 min | Rmax depth bps | time to Rmax min | Rmax depth NATR p50 | NATR of the 30 min p50 % |
|---|---|---|---|---|---|---|---|
| real Y | 131 | 42 / 69 / 83 | 0.0 / 0.0 / 0.0 | -256 / -108 / 10 | 2.5 / 17.9 / 42.7 | -1.9 | 0.5 |
| real R | 174 | 41 / 64 / 86 | 0.0 / 0.0 / 0.0 | -330 / -169 / -21 | 8.4 / 23.5 / 42.3 | -2.9 | 0.6 |
| real C | 134 | 39 / 64 / 77 | 0.0 / 0.0 / 0.2 | -284 / -123 / -12 | 7.2 / 23.4 / 45.9 | -2.2 | 0.5 |
| real all | 439 | 41 / 66 / 84 | 0.0 / 0.0 / 0.1 | -298 / -132 / -13 | 5.5 / 22.5 / 44.1 | -2.3 | 0.5 |
| twin Y | 504 | 72 / 141 / 265 | 0.5 / 1.4 / 3.7 | -58 / 45 / 145 | 6.8 / 25.8 / 45.3 | 1.1 | 0.5 |
| twin R | 654 | 71 / 115 / 225 | 0.5 / 1.8 / 5.5 | -55 / 45 / 102 | 8.3 / 23.0 / 47.9 | 1.4 | 0.4 |
| twin C | 461 | 66 / 96 / 152 | 1.2 / 4.0 / 8.8 | -19 / 50 / 92 | 5.6 / 27.6 / 47.1 | 2.3 | 0.2 |
| twin all | 1619 | 69 / 114 / 219 | 0.6 / 2.1 / 5.6 | -43 / 46 / 107 | 7.2 / 24.8 / 46.9 | 1.5 | 0.3 |

## D. By month (entry month of the setup; all groups): setups, breaks, S at the anchors (naive Wilson 90 % in brackets, trades treated as independent), H1 and Rmax p50 in bps, real and twin

| month | setups | breaks | S(-50) | S(0) | S(30) | S(50) | S(75) | H1 p50 bps | Rmax p50 bps | time to the level p50 min | twin breaks | twin S(0) | twin S(50) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-08 | 30 | 21 | 71 % (15/21) [54, 84] | 81 % (17/21) [64, 91] | 90 % (19/21) [75, 97] | 90 % (19/21) [75, 97] | 90 % (19/21) [75, 97] | 70 | -117 | 4.9 | 74 | 31 % (23/74) | 54 % (40/74) |
| 2025-09 | 41 | 25 | 60 % (15/25) [44, 74] | 68 % (17/25) [52, 81] | 80 % (20/25) [64, 90] | 80 % (20/25) [64, 90] | 84 % (21/25) [69, 93] | 64 | -91 | 4.4 | 112 | 42 % (47/112) | 52 % (58/112) |
| 2025-10 | 76 | 52 | 65 % (34/52) [54, 75] | 77 % (40/52) [66, 85] | 88 % (46/52) [79, 94] | 92 % (48/52) [84, 97] | 98 % (51/52) [92, 100] | 69 | -114 | 2.2 | 211 | 31 % (66/211) | 47 % (100/211) |
| 2025-11 | 60 | 41 | 63 % (26/41) [51, 75] | 80 % (33/41) [69, 89] | 85 % (35/41) [74, 92] | 90 % (37/41) [80, 96] | 95 % (39/41) [86, 98] | 65 | -124 | 2.3 | 163 | 32 % (52/163) | 54 % (88/163) |
| 2025-12 | 40 | 29 | 83 % (24/29) [69, 91] | 83 % (24/29) [69, 91] | 90 % (26/29) [77, 96] | 90 % (26/29) [77, 96] | 100 % (29/29) [91, 100] | 74 | -198 | 2.0 | 104 | 28 % (29/104) | 45 % (47/104) |
| 2026-01 | 33 | 26 | 42 % (11/26) [28, 58] | 62 % (16/26) [45, 75] | 62 % (16/26) [45, 75] | 69 % (18/26) [53, 82] | 88 % (23/26) [74, 95] | 79 | -31 | 3.0 | 85 | 33 % (28/85) | 55 % (47/85) |
| 2026-02 | 38 | 26 | 54 % (14/26) [38, 69] | 65 % (17/26) [49, 79] | 81 % (21/26) [65, 90] | 88 % (23/26) [74, 95] | 92 % (24/26) [79, 97] | 67 | -170 | 1.7 | 100 | 35 % (35/100) | 60 % (60/100) |
| 2026-03 | 30 | 19 | 68 % (13/19) [50, 83] | 84 % (16/19) [66, 94] | 95 % (18/19) [80, 99] | 100 % (19/19) [88, 100] | 100 % (19/19) [88, 100] | 65 | -122 | 3.8 | 79 | 27 % (21/79) | 53 % (42/79) |
| 2026-04 | 38 | 31 | 74 % (23/31) [60, 85] | 74 % (23/31) [60, 85] | 90 % (28/31) [78, 96] | 94 % (29/31) [82, 98] | 97 % (30/31) [87, 99] | 67 | -230 | 1.5 | 94 | 40 % (38/94) | 54 % (51/94) |
| 2026-05 | 46 | 34 | 65 % (22/34) [51, 77] | 71 % (24/34) [57, 82] | 74 % (25/34) [60, 84] | 88 % (30/34) [76, 95] | 91 % (31/34) [80, 96] | 61 | -101 | 2.4 | 117 | 32 % (37/117) | 47 % (55/117) |
| 2026-06 | 44 | 33 | 73 % (24/33) [59, 83] | 79 % (26/33) [65, 88] | 85 % (28/33) [72, 92] | 85 % (28/33) [72, 92] | 91 % (30/33) [79, 96] | 67 | -184 | 6.4 | 117 | 34 % (40/117) | 55 % (64/117) |
| 2026-07 | 31 | 22 | 73 % (16/22) [55, 85] | 77 % (17/22) [60, 88] | 86 % (19/22) [70, 94] | 91 % (20/22) [76, 97] | 91 % (20/22) [76, 97] | 55 | -143 | 9.0 | 82 | 29 % (24/82) | 44 % (36/82) |
| 2026-08 | 36 | 27 | 74 % (20/27) [58, 85] | 89 % (24/27) [75, 95] | 93 % (25/27) [80, 98] | 96 % (26/27) [85, 99] | 100 % (27/27) [91, 100] | 53 | -169 | 2.3 | 95 | 40 % (38/95) | 57 % (54/95) |
| 2026-09 | 31 | 24 | 75 % (18/24) [58, 86] | 88 % (21/24) [73, 95] | 96 % (23/24) [83, 99] | 100 % (24/24) [90, 100] | 100 % (24/24) [90, 100] | 72 | -135 | 1.7 | 79 | 32 % (25/79) | 53 % (42/79) |
| 2026-10 | 31 | 20 | 65 % (13/20) [47, 80] | 90 % (18/20) [74, 97] | 90 % (18/20) [74, 97] | 95 % (19/20) [80, 99] | 100 % (20/20) [88, 100] | 63 | -151 | 1.0 | 79 | 38 % (30/79) | 54 % (43/79) |
| 2026-11 ⚑ | 10 | 9 | 67 % (6/9) [40, 86] | 89 % (8/9) [62, 97] | 89 % (8/9) [62, 97] | 89 % (8/9) [62, 97] | 100 % (9/9) [77, 100] | 55 | -121 | 3.0 | 28 | 36 % (10/28) | 50 % (14/28) |

⚑ = fewer than 10 breaks: read as a count, not a share. Anchors in the header are in tenths-of-a-percent units of the grid: S(−50) = 50 bps above the level, S(0) = the level, S(30) / S(50) / S(75) = 30 / 50 / 75 bps below it.

## D2. Is the depth steady from month to month, or carried by one month? (months with ≥ 10 breaks only; value = the metric of that month's breaks; real, twin, and the real − twin gap)

| series | months | pooled | mean of months | sd | min (month) | max (month) | months > 10 pp below the pooled | leave-one-month-out range of the pooled |
|---|---|---|---|---|---|---|---|---|
| real S(50 above), % | 15 | 67.0 | 67.1 | 9.8 | 42.3 (2026-01) | 82.8 (2025-12) | 2 | 65.9 – 68.5 |
| real S(level), % | 15 | 77.7 | 77.8 | 8.6 | 61.5 (2026-01) | 90.0 (2026-10) | 2 | 76.9 – 78.7 |
| real S(30 below), % | 15 | 85.4 | 85.6 | 8.9 | 61.5 (2026-01) | 95.8 (2026-09) | 2 | 84.8 – 86.9 |
| real S(50 below), % | 15 | 89.7 | 89.9 | 7.8 | 69.2 (2026-01) | 100.0 (2026-03) | 1 | 89.2 – 91.0 |
| real S(75 below), % | 15 | 94.8 | 94.5 | 5.2 | 84.0 (2025-09) | 100.0 (2025-12) | 1 | 94.3 – 95.4 |
| real max-return depth p50, bps (negative = above L; the 10 pp rule does not apply) | 15 | -131.6 | -138.7 | 48.5 | -230.0 (2026-04) | -31.2 (2026-01) | — | -145.7 – -124.8 |
| real minutes to the level p50 (the 10 pp rule does not apply) | 15 | 2.7 | 3.2 | 2.2 | 1.0 (2026-10) | 9.0 (2026-07) | — | 2.5 – 2.8 |
| twin S(level), % | 16 | 33.5 | 33.7 | 4.5 | 26.6 (2026-03) | 42.0 (2025-09) | 0 | 32.9 – 33.9 |
| real S(level), group Y, % | 4 | 71.0 | 73.0 | 9.9 | 62.5 (2025-09) | 85.7 (2025-08) | 0 | 69.2 – 72.2 |
| real S(50 below), group Y, % | 4 | 88.5 | 87.0 | 11.1 | 75.0 (2025-09) | 100.0 (2025-08) | 1 | 87.2 – 90.4 |
| real S(level), group R, % | 10 | 82.2 | 81.7 | 11.6 | 64.3 (2026-01) | 100.0 (2025-12) | 2 | 80.5 – 83.8 |
| real S(50 below), group R, % | 10 | 91.4 | 91.8 | 8.7 | 71.4 (2026-01) | 100.0 (2025-11) | 1 | 90.6 – 93.1 |
| real S(level), group C, % | 9 | 78.4 | 81.7 | 11.8 | 60.0 (2026-04) | 93.3 (2026-10) | 1 | 76.5 – 79.8 |
| real S(50 below), group C, % | 9 | 88.8 | 93.4 | 5.3 | 85.7 (2026-06) | 100.0 (2026-08) | 0 | 87.4 – 89.2 |
| real S(level) − twin S(level), pp | 15 | 44.1 | 44.2 | 10.3 | 26.0 (2025-09) | 57.6 (2026-03) | — | — |

A month cell of fewer than 10 breaks is excluded from the series (counts in D). The 10 pp mark is a printed yardstick, not a pass line. These are steadiness numbers of a description of price paths, not of a P&L.

## C2. Reach is not a retest (real, b = 1.0 %, W = 60): what the max return did at the level, by group and by period (counts of breaks; share of the group's breaks)

A «reach» = the max return got to the level (S(0)). Split by how far it ran: through = more than 50 bps above the level (a failed break); touch and turn = the max return within ± 50 bps of the level (100 bps window); stops below = the max return stayed more than 50 bps below the level; the in-between rows are the 0–50 bps ones.

| set | breaks | reach (≥ level) | of which through (> 50 bps above) | of which 0–50 bps above | touch and turn (± 50 bps) | below the level by > 50 bps | never reached the level (below, any depth) |
|---|---|---|---|---|---|---|---|
| all | 439 | 341 (78 %) | 294 (67 %; 86 % of the reaches) | 47 | 100 (23 %) | 45 | 98 (22 %) |
| group Y | 131 | 93 (71 %) | 80 (61 %; 86 % of the reaches) | 13 | 36 (27 %) | 15 | 38 (29 %) |
| group R | 174 | 143 (82 %) | 123 (71 %; 86 % of the reaches) | 20 | 36 (21 %) | 15 | 31 (18 %) |
| group C | 134 | 105 (78 %) | 91 (68 %; 87 % of the reaches) | 14 | 28 (21 %) | 15 | 29 (22 %) |
| 2025-08 … 2026-07 | 359 | 270 (75 %) | 237 (66 %; 88 % of the reaches) | 33 | 80 (22 %) | 42 | 89 (25 %) |
| 2026-08 … 2026-11 | 80 | 71 (89 %) | 57 (71 %; 80 % of the reaches) | 14 | 20 (25 %) | 3 | 9 (11 %) |
| twin all | 1619 | 556 (34 %) | 396 (24 %; 71 % of the reaches) | 160 | 445 (27 %) | 778 | 1063 (66 %) |
| 2N break, real | 436 | 326 (75 %) | 279 (64 %; 86 % of the reaches) | 47 | 104 (24 %) | 53 | 110 (25 %) |

## D3. The share of breaks that never get back to the level, by period (real, b = 1.0 %, W = 60) and a permutation scan of the step (found after the look: the split point was chosen on these data)

| month | breaks | never reached the level | share % |
|---|---|---|---|
| 2025-08 | 21 | 4 | 19 |
| 2025-09 | 25 | 8 | 32 |
| 2025-10 | 52 | 12 | 23 |
| 2025-11 | 41 | 8 | 20 |
| 2025-12 | 29 | 5 | 17 |
| 2026-01 | 26 | 10 | 38 |
| 2026-02 | 26 | 9 | 35 |
| 2026-03 | 19 | 3 | 16 |
| 2026-04 | 31 | 8 | 26 |
| 2026-05 | 34 | 10 | 29 |
| 2026-06 | 33 | 7 | 21 |
| 2026-07 | 22 | 5 | 23 |
| 2026-08 | 27 | 3 | 11 |
| 2026-09 | 24 | 3 | 12 |
| 2026-10 | 20 | 2 | 10 |
| 2026-11 | 9 | 1 | 11 |

| period | breaks | never reached the level | share % |
|---|---|---|---|
| 2025-Q3 | 46 | 12 | 26.1 |
| 2025-Q4 | 122 | 25 | 20.5 |
| 2026-Q1 | 71 | 22 | 31.0 |
| 2026-Q2 | 98 | 25 | 25.5 |
| 2026-Q3 | 73 | 11 | 15.1 |
| 2026-Q4 | 29 | 3 | 10.3 |
| 2025-08 … 2026-03 (first 8 months) | 239 | 59 | 24.7 |
| 2026-04 … 2026-11 (last 8 months) | 200 | 39 | 19.5 |
| 2025-08 … 2026-07 (first 12) | 359 | 89 | 24.8 |
| 2026-08 … 2026-11 (last 4) | 80 | 9 | 11.2 |
| group Y | 131 | 38 | 29.0 |
| group R | 174 | 31 | 17.8 |
| group C | 134 | 29 | 21.6 |
| 2N break: first 12 months | 355 | 95 | 26.8 |
| 2N break: last 4 months | 81 | 15 | 18.5 |

Permutation scan (20 000 shuffles of the 16 month units, statistic = the largest absolute gap in the never-reached share between the last k = 3 … 6 months and the earlier ones; observed 13.5 pp): p = 0.0050 (model: months exchangeable; the split point and k are chosen on the same data, so this is a size of the step, not a test passed). S(level) of the last four months 89, 88, 90, 89 % against the highest of the earlier twelve months with ≥ 10 breaks 84 %.

## E. Month × coin group: breaks n, S(the level) %, S(50 bps below) % (a cell with fewer than 10 breaks shows the count only)

| month | Y n / S(0) / S(50) | R n / S(0) / S(50) | C n / S(0) / S(50) |
|---|---|---|---|
| 2025-08 | 14 / 86 / 100 | 2 (n < 10) | 5 (n < 10) |
| 2025-09 | 16 / 62 / 75 | 7 (n < 10) | 2 (n < 10) |
| 2025-10 | 36 / 75 / 92 | 4 (n < 10) | 12 / 83 / 92 |
| 2025-11 | 16 / 69 / 81 | 11 / 91 / 100 | 14 / 86 / 93 |
| 2025-12 | 9 (n < 10) | 15 / 100 / 100 | 5 (n < 10) |
| 2026-01 | 7 (n < 10) | 14 / 64 / 71 | 5 (n < 10) |
| 2026-02 | 7 (n < 10) | 14 / 79 / 93 | 5 (n < 10) |
| 2026-03 | 4 (n < 10) | 11 / 73 / 100 | 4 (n < 10) |
| 2026-04 | 6 (n < 10) | 15 / 93 / 93 | 10 / 60 / 90 |
| 2026-05 | 9 (n < 10) | 15 / 67 / 93 | 10 / 90 / 90 |
| 2026-06 | 0 (n < 10) | 19 / 84 / 84 | 14 / 71 / 86 |
| 2026-07 | 2 (n < 10) | 10 / 80 / 90 | 10 / 70 / 90 |
| 2026-08 | 2 (n < 10) | 15 / 87 / 93 | 10 / 90 / 100 |
| 2026-09 | 3 (n < 10) | 9 (n < 10) | 12 / 92 / 100 |
| 2026-10 | 0 (n < 10) | 5 (n < 10) | 15 / 93 / 100 |
| 2026-11 | 0 (n < 10) | 8 (n < 10) | 1 (n < 10) |

## F. Quarter × coin group (2025-Q3 = Aug–Sep, 2026-Q4 = Oct–Nov 13: partial quarters): breaks n | S(the level) | S(50 bps below) | H1 p50 bps

| quarter | all | Y | R | C |
|---|---|---|---|---|
| 2025-Q3 | 46 | 74 % | 85 % | 67 | 30 | 73 % | 87 % | 72 | 9 (n < 10) | 7 (n < 10) |
| 2025-Q4 | 122 | 80 % | 91 % | 68 | 61 | 72 % | 89 % | 64 | 30 | 93 % | 100 % | 78 | 31 | 81 % | 87 % | 65 |
| 2026-Q1 | 71 | 69 % | 85 % | 68 | 18 | 67 % | 89 % | 68 | 39 | 72 % | 87 % | 67 | 14 | 64 % | 71 % | 69 |
| 2026-Q2 | 98 | 74 % | 89 % | 64 | 15 | 53 % | 87 % | 70 | 49 | 82 % | 90 % | 59 | 34 | 74 % | 88 % | 63 |
| 2026-Q3 | 73 | 85 % | 96 % | 59 | 7 (n < 10) | 34 | 82 % | 94 % | 60 | 32 | 84 % | 97 % | 54 |
| 2026-Q4 | 29 | 90 % | 93 % | 60 | 0 (n < 10) | 13 | 85 % | 85 % | 56 | 16 | 94 % | 100 % | 62 |

## G. Side readings (pooled by group; b = 0.3 % has anchors only above 30 bps; W = 15 min is the TK-1029 / `rrw` default; 2N = a break scaled by the coin's own 30-minute NATR): breaks, S at the anchors, H1 p50. H1 is a tick-noise bounce here (see the card), read S and Rmax instead


b = 1.0 %, W = 15 min:

| group | breaks | S(-50) | S(0) | S(30) | S(50) | S(75) | H1 p50 bps | Rmax p50 bps |
|---|---|---|---|---|---|---|---|---|
| real Y | 131 | 42 % (55/131) | 59 % (77/131) | 76 % (99/131) | 83 % (109/131) | 90 % (118/131) | 69 | -29 |
| real R | 174 | 49 % (85/174) | 70 % (122/174) | 81 % (141/174) | 86 % (150/174) | 94 % (163/174) | 64 | -45 |
| real C | 134 | 43 % (58/134) | 63 % (85/134) | 78 % (104/134) | 81 % (109/134) | 90 % (120/134) | 64 | -29 |
| real all | 439 | 45 % (198/439) | 65 % (284/439) | 78 % (344/439) | 84 % (368/439) | 91 % (401/439) | 66 | -32 |
| twin Y | 504 | 11 % (53/504) | 15 % (78/504) | 24 % (120/504) | 32 % (159/504) | 44 % (223/504) | 141 | 90 |
| twin R | 654 | 12 % (76/654) | 15 % (101/654) | 23 % (151/654) | 30 % (196/654) | 44 % (291/654) | 116 | 83 |
| twin C | 461 | 5 % (24/461) | 8 % (38/461) | 16 % (74/461) | 23 % (108/461) | 42 % (194/461) | 100 | 83 |
| twin all | 1619 | 9 % (153/1619) | 13 % (217/1619) | 21 % (345/1619) | 29 % (463/1619) | 44 % (708/1619) | 116 | 84 |

b = 0.3 %, W = 60 min:

| group | breaks | S(-50) | S(0) | H1 p50 bps | Rmax p50 bps |
|---|---|---|---|---|---|
| real Y | 157 | 73 % (114/157) | 86 % (135/157) | 6 | -152 |
| real R | 206 | 78 % (160/206) | 92 % (190/206) | 7 | -187 |
| real C | 173 | 80 % (139/173) | 95 % (165/173) | 1 | -178 |
| real all | 536 | 77 % (413/536) | 91 % (490/536) | 5 | -174 |
| twin Y | 531 | 31 % (164/531) | 42 % (222/531) | 128 | 24 |
| twin R | 708 | 30 % (214/708) | 43 % (306/708) | 97 | 21 |
| twin C | 594 | 24 % (144/594) | 44 % (262/594) | 54 | 9 |
| twin all | 1833 | 28 % (522/1833) | 43 % (790/1833) | 89 | 17 |

b = 2N (min(2 × NATR of the 30 min before the fill, 5 %): an anchor is defined only where it is above the break depth; the count shown is the defined set), W = 60 min:

| group | breaks | S(-50) | S(0) | S(30) | S(50) | S(75) | H1 p50 bps | Rmax p50 bps |
|---|---|---|---|---|---|---|---|---|
| real Y | 129 | 58 % (75/129) | 67 % (86/129) | 80 % (103/129) | 86 % (111/129) | 93 % (120/129) | 71 | -91 |
| real R | 173 | 68 % (118/173) | 80 % (138/173) | 86 % (148/173) | 90 % (156/173) | 97 % (167/173) | 71 | -155 |
| real C | 134 | 64 % (86/134) | 76 % (102/134) | 82 % (110/134) | 87 % (116/134) | 92 % (123/134) | 66 | -110 |
| real all | 436 | 64 % (279/436) | 75 % (326/436) | 83 % (361/436) | 88 % (383/436) | 94 % (410/436) | 70 | -122 |
| twin Y | 520 | 28 % (145/520) | 38 % (200/520) | 48 % (238/499) | 52 % (219/423) | 54 % (166/308) | 142 | 35 |
| twin R | 698 | 29 % (201/698) | 41 % (284/698) | 51 % (312/610) | 56 % (256/460) | 61 % (183/302) | 106 | 25 |
| twin C | 584 | 22 % (129/584) | 42 % (246/584) | 55 % (216/392) | 55 % (117/212) | 52 % (58/112) | 63 | 13 |
| twin all | 1802 | 26 % (475/1802) | 41 % (730/1802) | 51 % (766/1501) | 54 % (592/1095) | 56 % (407/722) | 99 | 22 |

## H. The base trade's own outcome against the depth the window reached (real, b = 1.0 %, W = 60; the trade's exit kind from the stored rows; pp = % of the deposit, position = deposit; a join of two descriptions, Rmax is hindsight)

| Rmax reached | breaks | stop | rt / be | trail | other | base Σ pp |
|---|---|---|---|---|---|---|
| the level or above (S(0)) | 341 | 6 | 242 | 93 | 0 | +67.99 |
| below the level, ≥ 50 bps below (reached 50 not 0) | 53 | 1 | 33 | 19 | 0 | +22.86 |
| never above 50 bps below | 45 | 0 | 31 | 14 | 0 | +18.49 |
| no break within 60 min | 176 | 35 | 135 | 6 | 0 | -58.88 |
