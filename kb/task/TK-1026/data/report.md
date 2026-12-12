# TK-1026 — MFE / MAE (МПП / МПУ) of the TK-1024 base trades (measured, seen data; descriptive count, no engine run)

Source: engine rows have no high / low after entry → the price path is the proven tick store read by `ev_tape.Store.span` (days ≥ 14.11.2026 never opened; no store verify, no zip check). Base = cell `x_e25_cn` (stop 2,5 %, M 1), first-come rows of the TK-1024 reader, entries 01.08.2025–13.11.2026, short only. Units: MAE / MFE / end return = price move in % of the lot-0 entry fill (MAE = max move UP from entry, MFE = max move DOWN, both ≥ 0, a tick at the entry price counts as 0); P&L = % of the deposit at position = deposit, no leverage, net of fee 1,4 / 3,5 bps VIP 3, slip 1 bp, funding (engine fill line). Windows: own life = entry … exit of the base trade (stops at 2,5 %, take ladder M 1 — censored by the exit rule); raw 24 h and 4 h after entry with NO stop and NO take (the coin's own movement). Pairs `2025 · 2026`; pooled = 16 months, an extra column.

- 2025: 247 trades; complete windows life 247 · 24 h 247 · 4 h 247 (dropped = a day file missing or the window crosses the 14.11.2026 isolation line); random-time twin draws 732.
- 2026: 368 trades; complete windows life 368 · 24 h 367 · 4 h 368 (dropped = a day file missing or the window crosses the 14.11.2026 isolation line); random-time twin draws 1099.
- pooled: 615 trades; complete windows life 615 · 24 h 614 · 4 h 615 (dropped = a day file missing or the window crosses the 14.11.2026 isolation line); random-time twin draws 1831.
- Source check (the engine stop is at 2,5 % of the lot-0 fill): stops with own-life MAE < 2,45 %: 0 of 42; non-stop trades with own-life MAE ≥ 2,55 %: 0 of 573.

## A. Means: how far trades go into minus (MAE) and into plus (MFE)

mean MFE / mean MAE < 1 = the minus side is wider than the plus side. «log» = the same in 100 × ln(price / entry): a symmetric random walk gives equal log means, a simple-% MAE is mechanically a little larger than a simple-% MFE at the same log move. «MAE > MFE» = trades whose MAE exceeds their MFE (count). Twin = the same coin, random moments of the same calendar month (3 draws per trade, seed 1026), a short entered at a random tick: what the coin does by itself.

| period | window | n | mean MAE % | mean MFE % | mean MFE / mean MAE [90 %, 7-day blocks] | log mean MAE | log mean MFE | log MFE / MAE [90 %] | MAE > MFE n (%) | mean MAE · MFE without the top 3 of each |
|---|---|---|---|---|---|---|---|---|---|---|
| 2025 | own life (exit rule on) | 247 | 0,63 | 0,91 | 1,45 [1,20; 1,78] | 0,63 | 0,92 | 1,47 [1,22; 1,81] | 88 (35,6 %) | 0,60 · 0,86 |
| 2025 | raw 24 h (headline) | 247 | 16,09 | 10,87 | 0,68 [0,55; 0,83] | 13,10 | 12,70 | 0,97 [0,78; 1,19] | 121 (49,0 %) | 13,57 · 10,06 |
| 2025 | raw 4 h (side) | 247 | 5,11 | 5,43 | 1,06 [0,92; 1,23] | 4,83 | 6,05 | 1,25 [1,03; 1,53] | 132 (53,4 %) | 4,67 · 4,93 |
| 2025 | twin raw 24 h | 732 | 14,73 | 8,28 | 0,56 [0,45; 0,69] | 11,60 | 9,12 | 0,79 [0,67; 0,90] | 398 (54,4 %) | 13,30 · 8,07 |
| 2025 | twin raw 4 h | 732 | 4,40 | 3,59 | 0,82 [0,71; 0,92] | 4,11 | 3,75 | 0,91 [0,81; 1,01] | 383 (52,3 %) | 4,07 · 3,48 |
| 2026 | own life (exit rule on) | 368 | 0,56 | 0,90 | 1,60 [1,40; 1,83] | 0,56 | 0,91 | 1,63 [1,42; 1,86] | 113 (30,7 %) | 0,53 · 0,86 |
| 2026 | raw 24 h (headline) | 367 | 12,46 | 10,91 | 0,88 [0,73; 1,05] | 10,74 | 12,04 | 1,12 [0,96; 1,31] | 156 (42,5 %) | 11,34 · 10,57 |
| 2026 | raw 4 h (side) | 368 | 4,93 | 5,68 | 1,15 [0,96; 1,38] | 4,63 | 6,07 | 1,31 [1,10; 1,56] | 153 (41,6 %) | 4,56 · 5,39 |
| 2026 | twin raw 24 h | 1099 | 11,18 | 7,80 | 0,70 [0,64; 0,76] | 9,58 | 8,73 | 0,91 [0,84; 0,99] | 548 (49,9 %) | 10,54 · 7,62 |
| 2026 | twin raw 4 h | 1099 | 3,87 | 3,33 | 0,86 [0,79; 0,93] | 3,66 | 3,50 | 0,96 [0,88; 1,04] | 548 (49,9 %) | 3,73 · 3,24 |
| pooled | own life (exit rule on) | 615 | 0,59 | 0,91 | 1,54 [1,37; 1,72] | 0,59 | 0,92 | 1,56 [1,39; 1,75] | 201 (32,7 %) | 0,57 · 0,88 |
| pooled | raw 24 h (headline) | 614 | 13,92 | 10,89 | 0,78 [0,68; 0,90] | 11,69 | 12,31 | 1,05 [0,93; 1,20] | 277 (45,1 %) | 12,67 · 10,57 |
| pooled | raw 4 h (side) | 615 | 5,00 | 5,58 | 1,11 [0,99; 1,26] | 4,71 | 6,06 | 1,29 [1,13; 1,46] | 285 (46,3 %) | 4,74 · 5,32 |
| pooled | twin raw 24 h | 1831 | 12,60 | 7,99 | 0,63 [0,57; 0,71] | 10,39 | 8,89 | 0,86 [0,79; 0,92] | 946 (51,7 %) | 12,03 · 7,88 |
| pooled | twin raw 4 h | 1831 | 4,08 | 3,44 | 0,84 [0,78; 0,90] | 3,84 | 3,60 | 0,94 [0,88; 1,00] | 931 (50,8 %) | 3,94 · 3,38 |

## B. Tail shares: trades with MAE ≥ X and MFE ≥ X (n of the window, % of the window)

**2025** (n life / 24 h / 4 h / twin 24 h = 247 / 247 / 247 / 732)

| X % | life MAE | life MFE | 24 h MAE | 24 h MFE | 4 h MAE | 4 h MFE | twin 24 h MAE | twin 24 h MFE |
|---|---|---|---|---|---|---|---|---|
| 2,5 | 20 (8,1 %) | 19 (7,7 %) | 197 (79,8 %) | 212 (85,8 %) | 148 (59,9 %) | 157 (63,6 %) | 567 (77,5 %) | 563 (76,9 %) |
| 4 | 0 (0,0 %) | 4 (1,6 %) | 176 (71,3 %) | 193 (78,1 %) | 112 (45,3 %) | 109 (44,1 %) | 478 (65,3 %) | 464 (63,4 %) |
| 6 | 0 (0,0 %) | 1 (0,4 %) | 147 (59,5 %) | 162 (65,6 %) | 67 (27,1 %) | 68 (27,5 %) | 378 (51,6 %) | 370 (50,5 %) |
| 8 | 0 (0,0 %) | 0 (0,0 %) | 131 (53,0 %) | 129 (52,2 %) | 40 (16,2 %) | 45 (18,2 %) | 309 (42,2 %) | 297 (40,6 %) |
| 10 | 0 (0,0 %) | 0 (0,0 %) | 108 (43,7 %) | 97 (39,3 %) | 30 (12,1 %) | 32 (13,0 %) | 268 (36,6 %) | 225 (30,7 %) |
| 15 | 0 (0,0 %) | 0 (0,0 %) | 73 (29,6 %) | 50 (20,2 %) | 14 (5,7 %) | 11 (4,5 %) | 172 (23,5 %) | 100 (13,7 %) |
| 20 | 0 (0,0 %) | 0 (0,0 %) | 61 (24,7 %) | 27 (10,9 %) | 7 (2,8 %) | 6 (2,4 %) | 118 (16,1 %) | 57 (7,8 %) |
| 30 | 0 (0,0 %) | 0 (0,0 %) | 32 (13,0 %) | 11 (4,5 %) | 3 (1,2 %) | 1 (0,4 %) | 72 (9,8 %) | 17 (2,3 %) |

**2026** (n life / 24 h / 4 h / twin 24 h = 368 / 367 / 368 / 1099)

| X % | life MAE | life MFE | 24 h MAE | 24 h MFE | 4 h MAE | 4 h MFE | twin 24 h MAE | twin 24 h MFE |
|---|---|---|---|---|---|---|---|---|
| 2,5 | 22 (6,0 %) | 27 (7,3 %) | 289 (78,7 %) | 334 (91,0 %) | 207 (56,2 %) | 270 (73,4 %) | 801 (72,9 %) | 815 (74,2 %) |
| 4 | 1 (0,3 %) | 6 (1,6 %) | 250 (68,1 %) | 306 (83,4 %) | 149 (40,5 %) | 198 (53,8 %) | 649 (59,1 %) | 644 (58,6 %) |
| 6 | 1 (0,3 %) | 1 (0,3 %) | 187 (51,0 %) | 261 (71,1 %) | 83 (22,6 %) | 115 (31,2 %) | 495 (45,0 %) | 489 (44,5 %) |
| 8 | 0 (0,0 %) | 0 (0,0 %) | 153 (41,7 %) | 208 (56,7 %) | 54 (14,7 %) | 75 (20,4 %) | 384 (34,9 %) | 368 (33,5 %) |
| 10 | 0 (0,0 %) | 0 (0,0 %) | 126 (34,3 %) | 174 (47,4 %) | 41 (11,1 %) | 56 (15,2 %) | 316 (28,8 %) | 279 (25,4 %) |
| 15 | 0 (0,0 %) | 0 (0,0 %) | 98 (26,7 %) | 81 (22,1 %) | 23 (6,2 %) | 18 (4,9 %) | 223 (20,3 %) | 138 (12,6 %) |
| 20 | 0 (0,0 %) | 0 (0,0 %) | 67 (18,3 %) | 44 (12,0 %) | 15 (4,1 %) | 8 (2,2 %) | 162 (14,7 %) | 86 (7,8 %) |
| 30 | 0 (0,0 %) | 0 (0,0 %) | 33 (9,0 %) | 9 (2,5 %) | 3 (0,8 %) | 2 (0,5 %) | 96 (8,7 %) | 31 (2,8 %) |

**pooled** (n life / 24 h / 4 h / twin 24 h = 615 / 614 / 615 / 1831)

| X % | life MAE | life MFE | 24 h MAE | 24 h MFE | 4 h MAE | 4 h MFE | twin 24 h MAE | twin 24 h MFE |
|---|---|---|---|---|---|---|---|---|
| 2,5 | 42 (6,8 %) | 46 (7,5 %) | 486 (79,2 %) | 546 (88,9 %) | 355 (57,7 %) | 427 (69,4 %) | 1368 (74,7 %) | 1378 (75,3 %) |
| 4 | 1 (0,2 %) | 10 (1,6 %) | 426 (69,4 %) | 499 (81,3 %) | 261 (42,4 %) | 307 (49,9 %) | 1127 (61,6 %) | 1108 (60,5 %) |
| 6 | 1 (0,2 %) | 2 (0,3 %) | 334 (54,4 %) | 423 (68,9 %) | 150 (24,4 %) | 183 (29,8 %) | 873 (47,7 %) | 859 (46,9 %) |
| 8 | 0 (0,0 %) | 0 (0,0 %) | 284 (46,3 %) | 337 (54,9 %) | 94 (15,3 %) | 120 (19,5 %) | 693 (37,8 %) | 665 (36,3 %) |
| 10 | 0 (0,0 %) | 0 (0,0 %) | 234 (38,1 %) | 271 (44,1 %) | 71 (11,5 %) | 88 (14,3 %) | 584 (31,9 %) | 504 (27,5 %) |
| 15 | 0 (0,0 %) | 0 (0,0 %) | 171 (27,9 %) | 131 (21,3 %) | 37 (6,0 %) | 29 (4,7 %) | 395 (21,6 %) | 238 (13,0 %) |
| 20 | 0 (0,0 %) | 0 (0,0 %) | 128 (20,8 %) | 71 (11,6 %) | 22 (3,6 %) | 14 (2,3 %) | 280 (15,3 %) | 143 (7,8 %) |
| 30 | 0 (0,0 %) | 0 (0,0 %) | 65 (10,6 %) | 20 (3,3 %) | 6 (1,0 %) | 3 (0,5 %) | 168 (9,2 %) | 48 (2,6 %) |

## C. What a wider stop buys: MAE against how the trade ends

C1. Means of MAE and MFE by the sign of the end. Own life: end = the base trade's P&L (% of the deposit); raw 24 h: end = price move at the 24 h mark (% of entry, + = our favour). Wins n·mean / losses n·mean are counts and means of that window, never a median.

| period | window | end ≥ 0: n · mean MAE · mean MFE | end < 0: n · mean MAE · mean MFE | mean end of the ≥ 0 group · of the < 0 group |
|---|---|---|---|---|
| 2025 | own life, end = P&L % | 128 · 0,48 · 1,47 | 119 · 0,79 · 0,31 | +0,45 · -0,35 |
| 2025 | raw 24 h, end = move at 24 h % | 133 · 7,57 · 14,89 | 114 · 26,03 · 6,18 | +10,36 · -14,64 |
| 2026 | own life, end = P&L % | 206 · 0,37 · 1,37 | 162 · 0,81 · 0,30 | +0,43 · -0,33 |
| 2026 | raw 24 h, end = move at 24 h % | 229 · 5,85 · 13,63 | 138 · 23,44 · 6,40 | +8,29 · -11,94 |
| pooled | own life, end = P&L % | 334 · 0,41 · 1,41 | 281 · 0,80 · 0,31 | +0,43 · -0,34 |
| pooled | raw 24 h, end = move at 24 h % | 362 · 6,48 · 14,09 | 252 · 24,61 · 6,30 | +9,05 · -13,16 |

C2. Recovery: of the trades whose raw 24 h MAE reached X, how many end ≥ 0 at the 24 h mark (these are the trades a stop at X would have cut that later come back) and what the group ends at on average. «All base trades» = every base trade (many exit early on the round trip / take ladder; their later raw path is not a position we hold); «base stops» = the trades that ended on the 2,5 % stop (the population a wider stop acts on).

| period | group | X % | n (MAE ≥ X) | end ≥ 0 at 24 h n (%) | end < 0 n (%) | mean end % | mean MFE % |
|---|---|---|---|---|---|---|---|
| 2025 | all base trades | 2,5 | 197 | 86 (43,7 %) | 111 (56,3 %) | -4,00 | 10,03 |
| 2025 | all base trades | 4 | 176 | 69 (39,2 %) | 107 (60,8 %) | -5,55 | 9,52 |
| 2025 | all base trades | 6 | 147 | 44 (29,9 %) | 103 (70,1 %) | -8,32 | 8,48 |
| 2025 | all base trades | 8 | 131 | 33 (25,2 %) | 98 (74,8 %) | -10,16 | 8,07 |
| 2025 | all base trades | 10 | 108 | 21 (19,4 %) | 87 (80,6 %) | -13,11 | 7,60 |
| 2025 | all base trades | 15 | 73 | 12 (16,4 %) | 61 (83,6 %) | -17,99 | 7,76 |
| 2025 | all base trades | 20 | 61 | 10 (16,4 %) | 51 (83,6 %) | -20,45 | 8,11 |
| 2025 | all base trades | 30 | 32 | 4 (12,5 %) | 28 (87,5 %) | -29,86 | 10,91 |
| 2025 | base stops | 2,5 | 20 | 10 (50,0 %) | 10 (50,0 %) | +0,71 | 9,23 |
| 2025 | base stops | 4 | 18 | 8 (44,4 %) | 10 (55,6 %) | +0,27 | 9,64 |
| 2025 | base stops | 6 | 13 | 4 (30,8 %) | 9 (69,2 %) | -4,96 | 3,61 |
| 2025 | base stops | 8 | 12 | 3 (25,0 %) | 9 (75,0 %) | -5,60 | 3,40 |
| 2025 | base stops | 10 | 11 | 3 (27,3 %) | 8 (72,7 %) | -5,88 | 3,45 |
| 2025 | base stops | 15 | 9 | 3 (33,3 %) | 6 (66,7 %) | -6,20 | 3,98 |
| 2025 | base stops | 20 | 6 | 3 (50,0 %) | 3 (50,0 %) | -3,16 | 4,93 |
| 2025 | base stops | 30 | 2 | 1 (50,0 %) | 1 (50,0 %) | +0,18 | 5,94 |
| 2026 | all base trades | 2,5 | 289 | 153 (52,9 %) | 136 (47,1 %) | -2,16 | 9,45 |
| 2026 | all base trades | 4 | 250 | 116 (46,4 %) | 134 (53,6 %) | -3,63 | 9,11 |
| 2026 | all base trades | 6 | 187 | 63 (33,7 %) | 124 (66,3 %) | -6,49 | 8,43 |
| 2026 | all base trades | 8 | 153 | 42 (27,5 %) | 111 (72,5 %) | -8,33 | 8,35 |
| 2026 | all base trades | 10 | 126 | 29 (23,0 %) | 97 (77,0 %) | -10,30 | 8,18 |
| 2026 | all base trades | 15 | 98 | 19 (19,4 %) | 79 (80,6 %) | -13,21 | 8,25 |
| 2026 | all base trades | 20 | 67 | 12 (17,9 %) | 55 (82,1 %) | -16,85 | 8,42 |
| 2026 | all base trades | 30 | 33 | 4 (12,1 %) | 29 (87,9 %) | -26,15 | 8,38 |
| 2026 | base stops | 2,5 | 22 | 11 (50,0 %) | 11 (50,0 %) | -3,47 | 8,77 |
| 2026 | base stops | 4 | 17 | 6 (35,3 %) | 11 (64,7 %) | -8,84 | 6,02 |
| 2026 | base stops | 6 | 14 | 4 (28,6 %) | 10 (71,4 %) | -11,06 | 6,15 |
| 2026 | base stops | 8 | 13 | 3 (23,1 %) | 10 (76,9 %) | -12,80 | 5,60 |
| 2026 | base stops | 10 | 11 | 1 (9,1 %) | 10 (90,9 %) | -16,65 | 4,14 |
| 2026 | base stops | 15 | 10 | 1 (10,0 %) | 9 (90,0 %) | -18,01 | 3,42 |
| 2026 | base stops | 20 | 4 | 0 (0,0 %) | 4 (100,0 %) | -31,26 | 2,98 |
| 2026 | base stops | 30 | 2 | 0 (0,0 %) | 2 (100,0 %) | -52,17 | 0,37 |
| pooled | all base trades | 2,5 | 486 | 239 (49,2 %) | 247 (50,8 %) | -2,91 | 9,68 |
| pooled | all base trades | 4 | 426 | 185 (43,4 %) | 241 (56,6 %) | -4,42 | 9,28 |
| pooled | all base trades | 6 | 334 | 107 (32,0 %) | 227 (68,0 %) | -7,29 | 8,45 |
| pooled | all base trades | 8 | 284 | 75 (26,4 %) | 209 (73,6 %) | -9,17 | 8,22 |
| pooled | all base trades | 10 | 234 | 50 (21,4 %) | 184 (78,6 %) | -11,60 | 7,91 |
| pooled | all base trades | 15 | 171 | 31 (18,1 %) | 140 (81,9 %) | -15,25 | 8,04 |
| pooled | all base trades | 20 | 128 | 22 (17,2 %) | 106 (82,8 %) | -18,57 | 8,27 |
| pooled | all base trades | 30 | 65 | 8 (12,3 %) | 57 (87,7 %) | -27,98 | 9,62 |
| pooled | base stops | 2,5 | 42 | 21 (50,0 %) | 21 (50,0 %) | -1,48 | 8,99 |
| pooled | base stops | 4 | 35 | 14 (40,0 %) | 21 (60,0 %) | -4,16 | 7,88 |
| pooled | base stops | 6 | 27 | 8 (29,6 %) | 19 (70,4 %) | -8,12 | 4,93 |
| pooled | base stops | 8 | 25 | 6 (24,0 %) | 19 (76,0 %) | -9,35 | 4,54 |
| pooled | base stops | 10 | 22 | 4 (18,2 %) | 18 (81,8 %) | -11,27 | 3,79 |
| pooled | base stops | 15 | 19 | 4 (21,1 %) | 15 (78,9 %) | -12,42 | 3,68 |
| pooled | base stops | 20 | 10 | 3 (30,0 %) | 7 (70,0 %) | -14,40 | 4,15 |
| pooled | base stops | 30 | 4 | 1 (25,0 %) | 3 (75,0 %) | -26,00 | 3,15 |

## D. Worst 5 MAE (symbol, entry UTC)

| period | window | symbol | entry UTC | MAE % | MFE % | base kind | base P&L % of deposit | 24 h end % |
|---|---|---|---|---|---|---|---|---|
| 2025 | raw 24 h | HIPPOUSDT | 2025-11-06 06:36 | 373,26 | 9,23 | rt | +0,14 | -254,83 |
| 2025 | raw 24 h | ALPINEUSDT | 2025-09-30 12:55 | 173,29 | 80,19 | rt | -0,18 | +69,41 |
| 2025 | raw 24 h | GIGGLEUSDT | 2025-11-04 04:55 | 116,00 | 18,35 | trail | +2,57 | -73,22 |
| 2025 | raw 24 h | B2USDT | 2025-10-12 03:18 | 103,08 | 0,91 | rt | -0,17 | -48,05 |
| 2025 | raw 24 h | PIPPINUSDT | 2025-12-09 03:40 | 97,60 | 1,72 | trail | +0,33 | -82,65 |
| 2025 | own life | XNYUSDT | 2025-08-22 09:18 | 2,90 | 0,00 | stop | -1,42 | +0,71 |
| 2025 | own life | XPINUSDT | 2025-09-15 13:06 | 2,83 | 0,14 | stop | -1,25 | +2,69 |
| 2025 | own life | BLESSUSDT | 2025-10-16 16:03 | 2,77 | 0,00 | stop | -1,28 | -0,36 |
| 2025 | own life | AVNTUSDT | 2025-10-22 05:31 | 2,69 | 0,07 | stop | -1,35 | -4,25 |
| 2025 | own life | SQDUSDT | 2025-11-29 18:17 | 2,56 | 0,22 | stop | -2,65 | +3,75 |
| 2026 | raw 24 h | BSBUSDT | 2026-05-20 11:32 | 261,80 | 0,62 | stop | -1,30 | -18,37 |
| 2026 | raw 24 h | BSBUSDT | 2026-05-19 06:36 | 94,10 | 4,44 | rt | +0,03 | -17,50 |
| 2026 | raw 24 h | BSBUSDT | 2026-04-24 05:11 | 89,56 | 1,00 | rt | -0,07 | -27,33 |
| 2026 | raw 24 h | TUTUSDT | 2026-08-16 17:15 | 88,17 | 0,12 | stop | -1,30 | -85,97 |
| 2026 | raw 24 h | PIPPINUSDT | 2026-01-27 07:47 | 85,84 | 1,87 | rt | +0,08 | -63,15 |
| 2026 | own life | GUAUSDT | 2026-06-20 18:44 | 7,91 | 0,00 | stop | -3,05 | +16,61 |
| 2026 | own life | SIRENUSDT | 2026-02-27 00:13 | 3,11 | 0,10 | stop | -3,05 | -8,67 |
| 2026 | own life | NEIROUSDT | 2026-04-14 15:27 | 2,94 | 0,00 | stop | -2,73 | -11,18 |
| 2026 | own life | CYSUSDT | 2026-01-02 02:50 | 2,73 | 0,00 | stop | -1,36 | -3,05 |
| 2026 | own life | AKEUSDT | 2026-07-31 10:27 | 2,61 | 0,10 | stop | -2,62 | -10,86 |

## E. A wider stop on the 2,5 % stops: saved vs crossed (engine rows of the stop-alone cells `cn_s<S>_m1`, M 1 = the base take ladder)

Population = the base trades that ended on the 2,5 % stop (n per period below). For each S the matched trade of the stop-alone cell (same window / coin / level / signal) is read: **saved** = its own-life MAE is in [2,5; S), the stop at S did not fire; **crossed** = MAE ≥ S, the stop at S fired. End result = the matched trade's engine P&L, % of the deposit; «raw 24 h» = the move at the 24 h mark with no exit rule, % of entry. Σ = sum over the group; «base» = what the same setups made in the base cell. Rows S 4 / 6 / 8 / 10 are the task's; 5 / 15 / 25 extra («до бесконечности»).

| period | S % | base stops n | matched n | SAVED n | saved P&L mean % · Σ % | saved ≥ 0 n | saved raw 24 h end mean % | saved base P&L Σ % | CROSSED n | crossed avg loss % (P&L mean) · Σ % | crossed own-life MAE mean % | crossed raw 24 h end mean % | Σ saved + crossed % | base Σ same setups % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025 | 4 | 20 | 20 | 7 | +0,32 · +2,23 | 5 | +1,47 | -11,33 | 13 | -2,20 · -28,55 | 4,06 | +0,29 | -26,32 | -29,60 |
| 2025 | 5 (extra) | 20 | 20 | 11 | +0,27 · +3,02 | 8 | +4,44 | -16,51 | 9 | -2,83 · -25,43 | 5,05 | -3,85 | -22,41 | -29,60 |
| 2025 | 6 | 20 | 20 | 14 | +0,25 · +3,45 | 10 | +1,98 | -20,43 | 6 | -3,56 · -21,35 | 6,03 | -2,27 | -17,90 | -29,60 |
| 2025 | 8 | 20 | 20 | 16 | +0,18 · +2,83 | 10 | +1,51 | -22,98 | 4 | -5,10 · -20,41 | 8,13 | -2,50 | -17,58 | -29,60 |
| 2025 | 10 | 20 | 20 | 16 | +0,18 · +2,83 | 10 | +1,51 | -22,98 | 4 | -6,34 · -25,38 | 10,07 | -2,50 | -22,55 | -29,60 |
| 2025 | 15 (extra) | 20 | 20 | 17 | +0,17 · +2,86 | 11 | +1,15 | -24,27 | 3 | -10,09 · -30,28 | 15,04 | -1,78 | -27,42 | -29,60 |
| 2025 | 25 (extra) | 20 | 20 | 18 | +0,15 · +2,69 | 11 | +0,54 | -25,54 | 2 | -18,80 · -37,60 | 25,06 | +2,23 | -34,91 | -29,60 |
| 2026 | 4 | 22 | 22 | 10 | +0,06 · +0,64 | 5 | +3,54 | -17,39 | 12 | -2,29 · -27,48 | 4,40 | -9,32 | -26,85 | -35,70 |
| 2026 | 5 (extra) | 22 | 22 | 11 | +0,04 · +0,46 | 5 | +3,56 | -18,56 | 11 | -2,77 · -30,47 | 5,42 | -10,50 | -30,01 | -35,70 |
| 2026 | 6 | 22 | 22 | 14 | +0,08 · +1,16 | 7 | +1,49 | -23,76 | 8 | -3,06 · -24,45 | 6,40 | -12,16 | -23,29 | -35,70 |
| 2026 | 8 | 22 | 22 | 15 | +0,09 · +1,35 | 8 | +2,16 | -25,03 | 7 | -4,05 · -28,33 | 8,20 | -15,55 | -26,98 | -35,70 |
| 2026 | 10 | 22 | 22 | 17 | +0,08 · +1,36 | 9 | +3,05 | -29,35 | 5 | -4,96 · -24,82 | 10,10 | -25,64 | -23,46 | -35,70 |
| 2026 | 15 (extra) | 22 | 22 | 18 | +0,07 · +1,21 | 9 | +2,71 | -30,71 | 4 | -7,53 · -30,13 | 15,10 | -31,29 | -28,93 | -35,70 |
| 2026 | 25 (extra) | 22 | 21 | 20 | +0,06 · +1,12 | 9 | -0,35 | -31,36 | 1 | -12,53 · -12,53 | 25,00 | -85,97 | -11,41 | -32,65 |
| pooled | 4 | 42 | 42 | 17 | +0,17 · +2,86 | 10 | +2,69 | -28,73 | 25 | -2,24 · -56,04 | 4,22 | -4,32 | -53,17 | -65,31 |
| pooled | 5 (extra) | 42 | 42 | 22 | +0,16 · +3,48 | 13 | +4,00 | -35,07 | 20 | -2,80 · -55,90 | 5,26 | -7,51 | -52,42 | -65,31 |
| pooled | 6 | 42 | 42 | 28 | +0,16 · +4,62 | 17 | +1,74 | -44,18 | 14 | -3,27 · -45,80 | 6,24 | -7,92 | -41,19 | -65,31 |
| pooled | 8 | 42 | 42 | 31 | +0,13 · +4,18 | 18 | +1,83 | -48,01 | 11 | -4,43 · -48,74 | 8,18 | -10,80 | -44,56 | -65,31 |
| pooled | 10 | 42 | 42 | 33 | +0,13 · +4,19 | 19 | +2,30 | -52,33 | 9 | -5,58 · -50,20 | 10,09 | -15,36 | -46,01 | -65,31 |
| pooled | 15 (extra) | 42 | 42 | 35 | +0,12 · +4,06 | 20 | +1,95 | -54,99 | 7 | -8,63 · -60,41 | 15,07 | -18,65 | -56,35 | -65,31 |
| pooled | 25 (extra) | 42 | 41 | 38 | +0,10 · +3,81 | 20 | +0,07 | -56,90 | 3 | -16,71 · -50,13 | 25,04 | -27,17 | -46,32 | -62,25 |

E2. The same split by the raw path alone (no exit rule; MAE of the 24 h window of the base stops, in [2,5; S) vs ≥ S), counts and the move at 24 h:

| period | S % | base stops (24 h complete) | MAE24 in [2,5; S) n | their 24 h end ≥ 0 n · mean end % | MAE24 ≥ S n | their 24 h end mean % |
|---|---|---|---|---|---|---|
| 2025 | 4 | 20 | 2 | 2 · +4,62 | 18 | +0,27 |
| 2025 | 5 (extra) | 20 | 4 | 4 · +5,97 | 16 | -0,61 |
| 2025 | 6 | 20 | 7 | 6 · +11,23 | 13 | -4,96 |
| 2025 | 8 | 20 | 8 | 7 · +10,17 | 12 | -5,60 |
| 2025 | 10 | 20 | 9 | 7 · +8,76 | 11 | -5,88 |
| 2025 | 15 (extra) | 20 | 11 | 7 · +6,36 | 9 | -6,20 |
| 2025 | 25 (extra) | 20 | 16 | 8 · +1,73 | 4 | -3,39 |
| 2026 | 4 | 22 | 5 | 5 · +14,80 | 17 | -8,84 |
| 2026 | 5 (extra) | 22 | 6 | 6 · +12,95 | 16 | -9,63 |
| 2026 | 6 | 22 | 8 | 7 · +9,81 | 14 | -11,06 |
| 2026 | 8 | 22 | 9 | 8 · +10,01 | 13 | -12,80 |
| 2026 | 10 | 22 | 11 | 10 · +9,71 | 11 | -16,65 |
| 2026 | 15 (extra) | 22 | 12 | 10 · +8,64 | 10 | -18,01 |
| 2026 | 25 (extra) | 22 | 19 | 11 · +1,93 | 3 | -37,67 |
| pooled | 4 | 42 | 7 | 7 · +11,89 | 35 | -4,16 |
| pooled | 5 (extra) | 42 | 10 | 10 · +10,16 | 32 | -5,12 |
| pooled | 6 | 42 | 15 | 13 · +10,48 | 27 | -8,12 |
| pooled | 8 | 42 | 17 | 15 · +10,08 | 25 | -9,35 |
| pooled | 10 | 42 | 20 | 17 · +9,28 | 22 | -11,27 |
| pooled | 15 (extra) | 42 | 23 | 17 · +7,55 | 19 | -12,42 |
| pooled | 25 (extra) | 42 | 35 | 19 · +1,84 | 7 | -18,08 |

