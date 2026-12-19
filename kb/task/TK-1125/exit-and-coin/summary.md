# TK-1125 exit and coin audit: counts over the stored one-position walks (descriptive; no rule chosen)

Rules: `kb/task/TK-1125/exit-and-coin/RULES-fixed-before-run.md` (committed before this run). Categories by the gap of the average exit from the average entry: exit below entry / above entry, under fees / clear of fees; fees = 2.8 bps. `$` = the position's net after fees. Tercile edges of R (counts only, pooled positions with ≥ 5 earlier fills): 0.6711 / 0.7966.

Reconciliation (every episode's fills found, the count equals the row, every fill has a cache window; else the run stops):

| part | episodes | fills | first fill = t_open | positions with every fill at the centre |
|---|---|---|---|---|
| B | 633 | 1108 | 633 | 633 |
| A | 759 | 1359 | 759 | 759 |

## Part A

Positions 759; every fill at the centre «на цели» in 759; with a fill closed otherwise (taker at arrival, end of tape, reduced by an opposite fill): 0.

**(a) the exit price against the average entry** (part A)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ | all $ / position | below entry $ / position |
|---|---|---|---|---|---|---|---|---|---|---|
| exit below entry | 195 | -3738.10 | 195 | -3738.10 | 0 | 0.00 | 0 | 0.00 | -19.17 | -19.17 |
| above entry, under fees | 3 | -0.82 | 0 | 0.00 | 3 | -0.82 | 0 | 0.00 | -0.27 | – |
| clear of fees | 561 | 6270.71 | 0 | 0.00 | 0 | 0.00 | 561 | 6270.71 | 11.18 | – |

**(a) by the number of fills of the position** (part A)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ | all $ / position | below entry $ / position |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 fill | 434 | 1490.53 | 94 | -666.57 | 1 | -0.14 | 339 | 2157.23 | 3.43 | -7.09 |
| 2 fills | 170 | 1056.69 | 45 | -591.55 | 0 | 0.00 | 125 | 1648.24 | 6.22 | -13.15 |
| 3 fills | 81 | 480.07 | 28 | -570.98 | 1 | -0.12 | 52 | 1051.18 | 5.93 | -20.39 |
| 4 fills | 48 | -236.53 | 17 | -1000.97 | 1 | -0.56 | 30 | 765.00 | -4.93 | -58.88 |
| 5+ fills | 26 | -258.97 | 11 | -908.01 | 0 | 0.00 | 15 | 649.05 | -9.96 | -82.55 |

**(a) hold from the first fill to the exit** (part A)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ | all $ / position | below entry $ / position |
|---|---|---|---|---|---|---|---|---|---|---|
| < 60 s | 412 | 4334.86 | 22 | -28.64 | 3 | -0.82 | 387 | 4364.32 | 10.52 | -1.30 |
| 60 – 120 s | 213 | 1066.66 | 72 | -589.88 | 0 | 0.00 | 141 | 1656.54 | 5.01 | -8.19 |
| 120 – 300 s | 117 | -1466.24 | 89 | -1649.37 | 0 | 0.00 | 28 | 183.13 | -12.53 | -18.53 |
| 300 – 900 s | 17 | -1403.49 | 12 | -1470.21 | 0 | 0.00 | 5 | 66.72 | -82.56 | -122.52 |

**(a) mechanism: seconds from the first fill until the live Kalman centre sits on the losing side of the average entry (no value = never before the exit)** (part A)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ | all $ / position | below entry $ / position |
|---|---|---|---|---|---|---|---|---|---|---|
| < 30 s | 11 | -110.53 | 11 | -110.53 | 0 | 0.00 | 0 | 0.00 | -10.05 | -10.05 |
| 30 – 60 s | 53 | -476.17 | 51 | -475.47 | 2 | -0.70 | 0 | 0.00 | -8.98 | -9.32 |
| 60 – 120 s | 79 | -1075.16 | 79 | -1075.16 | 0 | 0.00 | 0 | 0.00 | -13.61 | -13.61 |
| 120 – 300 s | 51 | -1676.44 | 51 | -1676.44 | 0 | 0.00 | 0 | 0.00 | -32.87 | -32.87 |
| ≥ 300 s | 3 | -400.49 | 3 | -400.49 | 0 | 0.00 | 0 | 0.00 | -133.50 | -133.50 |
| no value | 562 | 6270.58 | 0 | 0.00 | 1 | -0.12 | 561 | 6270.71 | 11.16 | – |

**(b) worst adverse move from the first fill's price within the first 1 min (capped at the exit)** (part A)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ | all $ / position | below entry $ / position |
|---|---|---|---|---|---|---|---|---|---|---|
| < 0.25 % | 161 | 677.63 | 8 | -15.78 | 1 | -0.14 | 152 | 693.55 | 4.21 | -1.97 |
| 0.25 – 0.5 % | 115 | 571.58 | 17 | -57.07 | 1 | -0.56 | 97 | 629.20 | 4.97 | -3.36 |
| 0.5 – 1 % | 146 | 935.35 | 32 | -98.76 | 0 | 0.00 | 114 | 1034.11 | 6.41 | -3.09 |
| 1 – 2 % | 148 | 1103.36 | 44 | -356.32 | 1 | -0.12 | 103 | 1459.81 | 7.46 | -8.10 |
| 2 – 4 % | 108 | 783.29 | 44 | -647.59 | 0 | 0.00 | 64 | 1430.88 | 7.25 | -14.72 |
| ≥ 4 % | 81 | -1539.42 | 50 | -2562.58 | 0 | 0.00 | 31 | 1023.16 | -19.01 | -51.25 |

**(b) worst adverse move from the first fill's price within the first 2 min (capped at the exit)** (part A)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ | all $ / position | below entry $ / position |
|---|---|---|---|---|---|---|---|---|---|---|
| < 0.25 % | 153 | 682.48 | 2 | -1.20 | 1 | -0.14 | 150 | 683.82 | 4.46 | -0.60 |
| 0.25 – 0.5 % | 110 | 592.85 | 14 | -32.02 | 1 | -0.56 | 95 | 625.42 | 5.39 | -2.29 |
| 0.5 – 1 % | 138 | 979.93 | 25 | -39.82 | 0 | 0.00 | 113 | 1019.75 | 7.10 | -1.59 |
| 1 – 2 % | 153 | 1139.44 | 50 | -244.95 | 1 | -0.12 | 102 | 1384.51 | 7.45 | -4.90 |
| 2 – 4 % | 111 | 869.56 | 45 | -574.86 | 0 | 0.00 | 66 | 1444.42 | 7.83 | -12.77 |
| ≥ 4 % | 94 | -1732.46 | 59 | -2845.25 | 0 | 0.00 | 35 | 1112.79 | -18.43 | -48.22 |

**(b) worst adverse move from the first fill's price within the first 5 min (capped at the exit)** (part A)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ | all $ / position | below entry $ / position |
|---|---|---|---|---|---|---|---|---|---|---|
| < 0.25 % | 152 | 683.36 | 1 | -0.32 | 1 | -0.14 | 150 | 683.82 | 4.50 | -0.32 |
| 0.25 – 0.5 % | 108 | 615.84 | 12 | -9.03 | 1 | -0.56 | 95 | 625.42 | 5.70 | -0.75 |
| 0.5 – 1 % | 139 | 979.62 | 26 | -40.12 | 0 | 0.00 | 113 | 1019.75 | 7.05 | -1.54 |
| 1 – 2 % | 149 | 1173.16 | 47 | -206.09 | 1 | -0.12 | 101 | 1379.38 | 7.87 | -4.38 |
| 2 – 4 % | 110 | 1019.05 | 43 | -430.50 | 0 | 0.00 | 67 | 1449.55 | 9.26 | -10.01 |
| ≥ 4 % | 101 | -1939.24 | 66 | -3052.03 | 0 | 0.00 | 35 | 1112.79 | -19.20 | -46.24 |

**(b) the low before the exit, the whole hold** (part A)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ | all $ / position | below entry $ / position |
|---|---|---|---|---|---|---|---|---|---|---|
| < 0.25 % | 152 | 683.36 | 1 | -0.32 | 1 | -0.14 | 150 | 683.82 | 4.50 | -0.32 |
| 0.25 – 0.5 % | 108 | 615.84 | 12 | -9.03 | 1 | -0.56 | 95 | 625.42 | 5.70 | -0.75 |
| 0.5 – 1 % | 139 | 979.62 | 26 | -40.12 | 0 | 0.00 | 113 | 1019.75 | 7.05 | -1.54 |
| 1 – 2 % | 149 | 1173.16 | 47 | -206.09 | 1 | -0.12 | 101 | 1379.38 | 7.87 | -4.38 |
| 2 – 4 % | 110 | 1019.05 | 43 | -430.50 | 0 | 0.00 | 67 | 1449.55 | 9.26 | -10.01 |
| ≥ 4 % | 101 | -1939.24 | 66 | -3052.03 | 0 | 0.00 | 35 | 1112.79 | -19.20 | -46.24 |

**(c) distance of the first fill from the live Kalman centre (the exit rule's reading second)** (part A)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ | all $ / position | below entry $ / position |
|---|---|---|---|---|---|---|---|---|---|---|
| < 100 bps | 181 | 119.46 | 52 | -373.19 | 3 | -0.82 | 126 | 493.47 | 0.66 | -7.18 |
| 100 – 200 bps | 227 | 301.28 | 54 | -850.36 | 0 | 0.00 | 173 | 1151.63 | 1.33 | -15.75 |
| 200 – 400 bps | 213 | 979.38 | 50 | -1373.18 | 0 | 0.00 | 163 | 2352.56 | 4.60 | -27.46 |
| 400 – 800 bps | 110 | 821.94 | 30 | -861.02 | 0 | 0.00 | 80 | 1682.96 | 7.47 | -28.70 |
| ≥ 800 bps | 28 | 309.74 | 9 | -280.35 | 0 | 0.00 | 19 | 590.09 | 11.06 | -31.15 |

The stored `centre` of the first fill (its decision second) differs from the live centre at the fill's reading second by more than 0.01 bps in 0 of 759 positions.

**(c) mechanism: how far the exit price sits under the centre of the FIRST fill (centre at the first fill − average exit, on the position's side)** (part A)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ | all $ / position | below entry $ / position |
|---|---|---|---|---|---|---|---|---|---|---|
| exit above the first-fill centre | 5 | 63.17 | 0 | 0.00 | 0 | 0.00 | 5 | 63.17 | 12.63 | – |
| 0 – 100 bps | 330 | 2477.63 | 26 | -24.49 | 3 | -0.82 | 301 | 2502.94 | 7.51 | -0.94 |
| 100 – 200 bps | 168 | 1641.63 | 36 | -106.79 | 0 | 0.00 | 132 | 1748.42 | 9.77 | -2.97 |
| 200 – 400 bps | 145 | 791.92 | 58 | -513.95 | 0 | 0.00 | 87 | 1305.87 | 5.46 | -8.86 |
| 400 – 800 bps | 74 | -193.74 | 42 | -828.92 | 0 | 0.00 | 32 | 635.18 | -2.62 | -19.74 |
| ≥ 800 bps | 37 | -2248.82 | 33 | -2263.95 | 0 | 0.00 | 4 | 15.13 | -60.78 | -68.60 |

**(d) coin character from the coin's own earlier fills (N = 120 s, half way back to the decision centre)** (part A)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ | all $ / position | below entry $ / position |
|---|---|---|---|---|---|---|---|---|---|---|
| spike (R ≥ 0.5) | 644 | 2385.07 | 165 | -3030.25 | 3 | -0.82 | 476 | 5416.15 | 3.70 | -18.37 |
| stick (R < 0.5) | 25 | -189.12 | 11 | -411.26 | 0 | 0.00 | 14 | 222.14 | -7.56 | -37.39 |
| unknown (< 5 earlier fills) | 90 | 335.84 | 19 | -296.58 | 0 | 0.00 | 71 | 632.42 | 3.73 | -15.61 |

**(d) the same by terciles of R** (part A)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ | all $ / position | below entry $ / position |
|---|---|---|---|---|---|---|---|---|---|---|
| R tercile low (< 0.671) | 193 | 746.15 | 50 | -1626.26 | 2 | -0.70 | 141 | 2373.11 | 3.87 | -32.53 |
| R tercile mid (0.671 – 0.797) | 254 | 959.20 | 68 | -756.50 | 0 | 0.00 | 186 | 1715.70 | 3.78 | -11.12 |
| R tercile high (≥ 0.797) | 222 | 490.59 | 58 | -1058.76 | 1 | -0.12 | 163 | 1549.48 | 2.21 | -18.25 |
| unknown | 90 | 335.84 | 19 | -296.58 | 0 | 0.00 | 71 | 632.42 | 3.73 | -15.61 |

**T1 return count, floor = average entry + 2.8 + 0 bps (part A); touched = base exit under the floor; floor from the average entry at the base exit; `T1 $` = own lots only (at the floor: two maker fees; forced: maker in, taker out)**

| group | positions | base $ | T1 $ (own lots) | later same-window fills that would join | their base $ | lots at the close | longest hold beyond the base exit, s |
|---|---|---|---|---|---|---|---|
| back through the floor within 60 s of the base exit | 93 | -450.68 | 5.07 | 0 | 0.00 | 177 | 58 |
| 60 – 300 s | 30 | -483.45 | 1.27 | 0 | 0.00 | 52 | 266 |
| 300 – 900 s | 26 | -602.37 | 3.10 | 2 | -7.33 | 64 | 886 |
| 900 – 3600 s | 19 | -932.12 | 0.89 | 5 | 47.97 | 45 | 3221 |
| ≥ 3600 s | 1 | -39.63 | 0.03 | 0 | 0.00 | 5 | 5325 |
| never inside the window (forced taker close at the window's last print) | 29 | -1230.67 | -3338.26 | 1 | 3.96 | 67 | 7672 |
| **touched, all** | 198 | -3738.92 | -3327.90 | 8 | 44.61 | 410 | |

**T1 return count, floor = average entry + 2.8 + 5 bps (part A); touched = base exit under the floor; floor from the average entry at the base exit; `T1 $` = own lots only (at the floor: two maker fees; forced: maker in, taker out)**

| group | positions | base $ | T1 $ (own lots) | later same-window fills that would join | their base $ | lots at the close | longest hold beyond the base exit, s |
|---|---|---|---|---|---|---|---|
| back through the floor within 60 s of the base exit | 94 | -431.65 | 53.23 | 0 | 0.00 | 187 | 57 |
| 60 – 300 s | 35 | -485.06 | 15.78 | 0 | 0.00 | 56 | 266 |
| 300 – 900 s | 28 | -600.39 | 18.48 | 2 | -7.33 | 66 | 886 |
| 900 – 3600 s | 20 | -932.33 | 11.13 | 5 | 47.97 | 46 | 3221 |
| never inside the window (forced taker close at the window's last print) | 31 | -1287.16 | -3440.39 | 1 | 3.96 | 76 | 7672 |
| **touched, all** | 208 | -3736.58 | -3341.75 | 8 | 44.61 | 431 | |

**T1 return count, floor = average entry + 2.8 + 10 bps (part A); touched = base exit under the floor; floor from the average entry at the base exit; `T1 $` = own lots only (at the floor: two maker fees; forced: maker in, taker out)**

| group | positions | base $ | T1 $ (own lots) | later same-window fills that would join | their base $ | lots at the close | longest hold beyond the base exit, s |
|---|---|---|---|---|---|---|---|
| back through the floor within 60 s of the base exit | 116 | -402.67 | 122.71 | 0 | 0.00 | 232 | 55 |
| 60 – 300 s | 37 | -445.17 | 29.01 | 0 | 0.00 | 55 | 287 |
| 300 – 900 s | 29 | -598.81 | 35.07 | 0 | 0.00 | 65 | 886 |
| 900 – 3600 s | 21 | -934.46 | 21.57 | 7 | 40.64 | 49 | 3221 |
| never inside the window (forced taker close at the window's last print) | 33 | -1336.41 | -4968.99 | 3 | -18.26 | 83 | 7672 |
| **touched, all** | 236 | -3717.51 | -4760.64 | 10 | 22.39 | 484 | |

**T2 / T3 lot arithmetic, action «no more adds until the position closes» (part A); trigger fired = the condition met before the base exit; lots removed = filled more than 4 ms after the trigger; money change = − removed lots' stored `$`; the exit (the centre) does not change**

| cell | fired | fired with ≥ 2 fills | positions with a lot removed | lots removed | removed lots' base $ (money change = −this) | of those positions: below entry | their removed lots' base $ | base $ of the fired positions |
|---|---|---|---|---|---|---|---|---|
| T2 fall ≥ 0.5 % in 1 min | 483 | 277 | 108 | 184 | 827.45 | 42 | -562.42 | 1282.58 |
| T2 fall ≥ 1 % in 1 min | 337 | 214 | 63 | 104 | 636.40 | 30 | -249.83 | 347.23 |
| T2 fall ≥ 2 % in 1 min | 189 | 129 | 28 | 43 | 273.66 | 15 | -134.96 | -756.13 |
| T2 fall ≥ 0.5 % in 2 min | 496 | 280 | 108 | 184 | 827.45 | 42 | -562.42 | 1256.46 |
| T2 fall ≥ 1 % in 2 min | 358 | 218 | 64 | 107 | 660.51 | 30 | -249.83 | 276.53 |
| T2 fall ≥ 2 % in 2 min | 205 | 137 | 31 | 53 | 311.58 | 17 | -154.87 | -862.91 |
| T2 fall ≥ 0.5 % in 5 min | 499 | 281 | 109 | 186 | 821.43 | 43 | -568.44 | 1232.59 |
| T2 fall ≥ 1 % in 5 min | 360 | 219 | 65 | 109 | 654.50 | 31 | -255.84 | 252.97 |
| T2 fall ≥ 2 % in 5 min | 211 | 140 | 31 | 53 | 311.58 | 17 | -154.87 | -920.19 |
| T3 Dk ≥ 100 bps at the first fill | 578 | 256 | 153 | 259 | 923.67 | 53 | -924.98 | 2412.33 |
| T3 Dk ≥ 200 bps at the first fill | 351 | 150 | 98 | 170 | 820.55 | 33 | -683.78 | 2111.05 |
| T3 Dk ≥ 400 bps at the first fill | 138 | 45 | 33 | 50 | 323.04 | 14 | -223.15 | 1131.68 |
| T3 Dk ≥ 800 bps at the first fill | 28 | 5 | 4 | 5 | 104.70 | 1 | 6.70 | 309.74 |

**Window arithmetic, part A (critic N1): «rest of the window» for T2 / T3 triggers, «refuse the window» for T4; 494 windows, 759 positions, 1359 lots, base 2531.79 $.** A window's trigger = the earliest trigger of its positions; removed = every fill of the window filled more than 4 ms after it (a later position vanishes whole); money change = − removed `$`. R1 / R4: 500 draws per control, `z` = (control mean − removed `$`) / control sd (higher = smaller removal than random); bar = the 95th percentile of the best `z` over the 15 cells; «above» = `z` over both bars.

| cell | windows fired | positions in them | lots removed | lots that stay (≤ lat) | positions gone whole | removed lots' $ (money change = −this) | base $ of the fired windows | R1 mean / p5 | R4 mean / p5 | z R1 (bar) | z R4 (bar) | above both |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| T2 fall ≥ 0.5 % in 1 min | 375 | 610 | 436 | 85 | 171 | 1589.70 | 1894.10 | 1129.6 / 772.1 | 1138.7 / 740.9 | -2.01 (2.68) | -1.98 (2.72) | false |
| T2 fall ≥ 1 % in 1 min | 289 | 484 | 277 | 63 | 110 | 1262.85 | 1316.53 | 802.9 / 386.8 | 812.5 / 428.5 | -1.90 (2.68) | -1.94 (2.72) | false |
| T2 fall ≥ 2 % in 1 min | 171 | 284 | 136 | 27 | 55 | 466.94 | 14.09 | 490.3 / 142.2 | 496.0 / 159.9 | 0.11 (2.68) | 0.14 (2.72) | false |
| T2 fall ≥ 0.5 % in 2 min | 384 | 619 | 440 | 84 | 174 | 1623.55 | 1879.67 | 1099.3 / 744.9 | 1089.1 / 727.0 | -2.48 (2.68) | -2.47 (2.72) | false |
| T2 fall ≥ 1 % in 2 min | 302 | 504 | 291 | 63 | 119 | 1389.33 | 1274.81 | 865.9 / 500.1 | 859.3 / 464.0 | -2.30 (2.68) | -2.26 (2.72) | false |
| T2 fall ≥ 2 % in 2 min | 184 | 303 | 156 | 29 | 61 | 684.31 | -29.97 | 521.0 / 177.9 | 518.8 / 198.3 | -0.76 (2.68) | -0.86 (2.72) | false |
| T2 fall ≥ 0.5 % in 5 min | 386 | 621 | 442 | 84 | 174 | 1617.53 | 1857.60 | 1123.3 / 780.0 | 1100.8 / 747.6 | -2.33 (2.68) | -2.45 (2.72) | false |
| T2 fall ≥ 1 % in 5 min | 304 | 506 | 293 | 63 | 119 | 1383.31 | 1251.25 | 840.9 / 459.4 | 845.6 / 460.1 | -2.33 (2.68) | -2.35 (2.72) | false |
| T2 fall ≥ 2 % in 5 min | 190 | 310 | 157 | 31 | 62 | 694.57 | -77.00 | 513.9 / 160.9 | 531.0 / 220.7 | -0.86 (2.68) | -0.84 (2.72) | false |
| T3 Dk ≥ 100 bps | 427 | 654 | 514 | 130 | 184 | 1583.15 | 2525.26 | 1495.2 / 1243.0 | 1496.9 / 1250.5 | -0.52 (2.68) | -0.53 (2.72) | false |
| T3 Dk ≥ 200 bps | 281 | 417 | 289 | 83 | 87 | 1287.90 | 2370.51 | 1134.4 / 751.7 | 1142.5 / 757.5 | -0.65 (2.68) | -0.61 (2.72) | false |
| T3 Dk ≥ 400 bps | 114 | 176 | 88 | 25 | 31 | 587.32 | 1238.51 | 469.0 / 95.0 | 467.4 / 121.9 | -0.54 (2.68) | -0.58 (2.72) | false |
| T3 Dk ≥ 800 bps | 25 | 39 | 10 | 1 | 5 | 95.23 | 411.09 | 105.1 / -76.3 | 105.2 / -96.2 | 0.09 (2.68) | 0.09 (2.72) | false |
| T4 stick R < 0.5, ≥ 5 earlier fills | 18 | 25 | 40 | 0 | 25 | -189.12 | -189.12 | -244.6 / -478.7 | -269.3 / -483.6 | -0.34 (2.68) | -0.52 (2.72) | false |
| T4 stick R < 0.75, ≥ 5 earlier fills | 201 | 302 | 585 | 0 | 302 | 1022.79 | 1022.79 | 958.4 / 490.2 | 908.3 / 465.1 | -0.23 (2.68) | -0.45 (2.72) | false |

## Part B

Positions 633; every fill at the centre «на цели» in 633; with a fill closed otherwise (taker at arrival, end of tape, reduced by an opposite fill): 0.

**(a) the exit price against the average entry** (part B)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ | all $ / position | below entry $ / position |
|---|---|---|---|---|---|---|---|---|---|---|
| exit below entry | 179 | -2812.44 | 179 | -2812.44 | 0 | 0.00 | 0 | 0.00 | -15.71 | -15.71 |
| above entry, under fees | 11 | -0.91 | 0 | 0.00 | 11 | -0.91 | 0 | 0.00 | -0.08 | – |
| clear of fees | 443 | 4415.90 | 0 | 0.00 | 0 | 0.00 | 443 | 4415.90 | 9.97 | – |

**(a) by the number of fills of the position** (part B)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ | all $ / position | below entry $ / position |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 fill | 357 | 691.63 | 95 | -530.11 | 9 | -0.70 | 253 | 1222.45 | 1.94 | -5.58 |
| 2 fills | 169 | 562.64 | 51 | -1105.95 | 1 | -0.00 | 117 | 1668.59 | 3.33 | -21.69 |
| 3 fills | 58 | 317.43 | 16 | -387.66 | 0 | 0.00 | 42 | 705.09 | 5.47 | -24.23 |
| 4 fills | 30 | 74.20 | 10 | -381.40 | 1 | -0.20 | 19 | 455.81 | 2.47 | -38.14 |
| 5+ fills | 19 | -43.36 | 7 | -407.32 | 0 | 0.00 | 12 | 363.96 | -2.28 | -58.19 |

**(a) hold from the first fill to the exit** (part B)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ | all $ / position | below entry $ / position |
|---|---|---|---|---|---|---|---|---|---|---|
| < 60 s | 392 | 3212.25 | 40 | -72.38 | 9 | -0.77 | 343 | 3285.39 | 8.19 | -1.81 |
| 60 – 120 s | 152 | 401.93 | 72 | -437.50 | 1 | -0.07 | 79 | 839.49 | 2.64 | -6.08 |
| 120 – 300 s | 79 | -1242.86 | 58 | -1496.34 | 1 | -0.08 | 20 | 253.55 | -15.73 | -25.80 |
| 300 – 900 s | 10 | -768.76 | 9 | -806.22 | 0 | 0.00 | 1 | 37.46 | -76.88 | -89.58 |

**(a) mechanism: seconds from the first fill until the live Kalman centre sits on the losing side of the average entry (no value = never before the exit)** (part B)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ | all $ / position | below entry $ / position |
|---|---|---|---|---|---|---|---|---|---|---|
| < 30 s | 30 | -167.90 | 29 | -167.76 | 1 | -0.14 | 0 | 0.00 | -5.60 | -5.78 |
| 30 – 60 s | 72 | -587.91 | 71 | -587.77 | 1 | -0.14 | 0 | 0.00 | -8.17 | -8.28 |
| 60 – 120 s | 49 | -1094.65 | 49 | -1094.65 | 0 | 0.00 | 0 | 0.00 | -22.34 | -22.34 |
| 120 – 300 s | 27 | -717.62 | 27 | -717.62 | 0 | 0.00 | 0 | 0.00 | -26.58 | -26.58 |
| ≥ 300 s | 3 | -244.64 | 3 | -244.64 | 0 | 0.00 | 0 | 0.00 | -81.55 | -81.55 |
| no value | 452 | 4415.27 | 0 | 0.00 | 9 | -0.63 | 443 | 4415.90 | 9.77 | – |

**(b) worst adverse move from the first fill's price within the first 1 min (capped at the exit)** (part B)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ | all $ / position | below entry $ / position |
|---|---|---|---|---|---|---|---|---|---|---|
| < 0.25 % | 159 | 447.05 | 7 | -18.23 | 4 | -0.37 | 148 | 465.65 | 2.81 | -2.60 |
| 0.25 – 0.5 % | 98 | 426.37 | 25 | -38.33 | 2 | -0.12 | 71 | 464.81 | 4.35 | -1.53 |
| 0.5 – 1 % | 136 | 860.74 | 37 | -119.64 | 2 | -0.08 | 97 | 980.45 | 6.33 | -3.23 |
| 1 – 2 % | 111 | 540.43 | 42 | -395.61 | 2 | -0.28 | 67 | 936.32 | 4.87 | -9.42 |
| 2 – 4 % | 67 | 278.10 | 29 | -641.79 | 1 | -0.07 | 37 | 919.97 | 4.15 | -22.13 |
| ≥ 4 % | 62 | -950.14 | 39 | -1598.84 | 0 | 0.00 | 23 | 648.70 | -15.32 | -41.00 |

**(b) worst adverse move from the first fill's price within the first 2 min (capped at the exit)** (part B)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ | all $ / position | below entry $ / position |
|---|---|---|---|---|---|---|---|---|---|---|
| < 0.25 % | 156 | 462.63 | 5 | -1.67 | 4 | -0.37 | 147 | 464.67 | 2.97 | -0.33 |
| 0.25 – 0.5 % | 93 | 446.17 | 19 | -19.51 | 2 | -0.12 | 72 | 465.79 | 4.80 | -1.03 |
| 0.5 – 1 % | 132 | 891.65 | 35 | -79.08 | 2 | -0.08 | 95 | 970.80 | 6.75 | -2.26 |
| 1 – 2 % | 109 | 722.24 | 39 | -212.76 | 2 | -0.28 | 68 | 935.28 | 6.63 | -5.46 |
| 2 – 4 % | 69 | 531.57 | 31 | -394.34 | 1 | -0.07 | 37 | 925.98 | 7.70 | -12.72 |
| ≥ 4 % | 74 | -1451.72 | 50 | -2105.09 | 0 | 0.00 | 24 | 653.37 | -19.62 | -42.10 |

**(b) worst adverse move from the first fill's price within the first 5 min (capped at the exit)** (part B)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ | all $ / position | below entry $ / position |
|---|---|---|---|---|---|---|---|---|---|---|
| < 0.25 % | 156 | 462.63 | 5 | -1.67 | 4 | -0.37 | 147 | 464.67 | 2.97 | -0.33 |
| 0.25 – 0.5 % | 93 | 446.17 | 19 | -19.51 | 2 | -0.12 | 72 | 465.79 | 4.80 | -1.03 |
| 0.5 – 1 % | 131 | 897.85 | 34 | -72.87 | 2 | -0.08 | 95 | 970.80 | 6.85 | -2.14 |
| 1 – 2 % | 109 | 726.40 | 39 | -208.61 | 2 | -0.28 | 68 | 935.28 | 6.66 | -5.35 |
| 2 – 4 % | 67 | 563.96 | 29 | -361.95 | 1 | -0.07 | 37 | 925.98 | 8.42 | -12.48 |
| ≥ 4 % | 77 | -1494.47 | 53 | -2147.83 | 0 | 0.00 | 24 | 653.37 | -19.41 | -40.53 |

**(b) the low before the exit, the whole hold** (part B)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ | all $ / position | below entry $ / position |
|---|---|---|---|---|---|---|---|---|---|---|
| < 0.25 % | 156 | 462.63 | 5 | -1.67 | 4 | -0.37 | 147 | 464.67 | 2.97 | -0.33 |
| 0.25 – 0.5 % | 93 | 446.17 | 19 | -19.51 | 2 | -0.12 | 72 | 465.79 | 4.80 | -1.03 |
| 0.5 – 1 % | 131 | 897.85 | 34 | -72.87 | 2 | -0.08 | 95 | 970.80 | 6.85 | -2.14 |
| 1 – 2 % | 109 | 726.40 | 39 | -208.61 | 2 | -0.28 | 68 | 935.28 | 6.66 | -5.35 |
| 2 – 4 % | 67 | 563.96 | 29 | -361.95 | 1 | -0.07 | 37 | 925.98 | 8.42 | -12.48 |
| ≥ 4 % | 77 | -1494.47 | 53 | -2147.83 | 0 | 0.00 | 24 | 653.37 | -19.41 | -40.53 |

**(c) distance of the first fill from the live Kalman centre (the exit rule's reading second)** (part B)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ | all $ / position | below entry $ / position |
|---|---|---|---|---|---|---|---|---|---|---|
| < 100 bps | 251 | -27.74 | 81 | -490.99 | 9 | -0.77 | 161 | 464.02 | -0.11 | -6.06 |
| 100 – 200 bps | 156 | 346.37 | 39 | -616.27 | 1 | -0.08 | 116 | 962.71 | 2.22 | -15.80 |
| 200 – 400 bps | 153 | 507.71 | 42 | -1035.74 | 1 | -0.07 | 110 | 1543.52 | 3.32 | -24.66 |
| 400 – 800 bps | 57 | 707.36 | 12 | -362.46 | 0 | 0.00 | 45 | 1069.82 | 12.41 | -30.21 |
| ≥ 800 bps | 16 | 68.85 | 5 | -306.97 | 0 | 0.00 | 11 | 375.82 | 4.30 | -61.39 |

The stored `centre` of the first fill (its decision second) differs from the live centre at the fill's reading second by more than 0.01 bps in 0 of 633 positions.

**(c) mechanism: how far the exit price sits under the centre of the FIRST fill (centre at the first fill − average exit, on the position's side)** (part B)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ | all $ / position | below entry $ / position |
|---|---|---|---|---|---|---|---|---|---|---|
| exit above the first-fill centre | 2 | 6.26 | 0 | 0.00 | 0 | 0.00 | 2 | 6.26 | 3.13 | – |
| 0 – 100 bps | 345 | 2086.78 | 52 | -84.69 | 9 | -0.77 | 284 | 2172.24 | 6.05 | -1.63 |
| 100 – 200 bps | 124 | 1011.48 | 33 | -173.97 | 1 | -0.08 | 90 | 1185.53 | 8.16 | -5.27 |
| 200 – 400 bps | 93 | 196.10 | 46 | -463.58 | 1 | -0.07 | 46 | 659.74 | 2.11 | -10.08 |
| 400 – 800 bps | 41 | -366.61 | 27 | -606.24 | 0 | 0.00 | 14 | 239.63 | -8.94 | -22.45 |
| ≥ 800 bps | 28 | -1331.46 | 21 | -1483.95 | 0 | 0.00 | 7 | 152.49 | -47.55 | -70.66 |

**(d) coin character from the coin's own earlier fills (N = 120 s, half way back to the decision centre)** (part B)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ | all $ / position | below entry $ / position |
|---|---|---|---|---|---|---|---|---|---|---|
| spike (R ≥ 0.5) | 445 | 789.42 | 125 | -2088.64 | 10 | -0.84 | 310 | 2878.90 | 1.77 | -16.71 |
| stick (R < 0.5) | 36 | 56.33 | 8 | -143.66 | 0 | 0.00 | 28 | 199.99 | 1.56 | -17.96 |
| unknown (< 5 earlier fills) | 152 | 756.80 | 46 | -580.14 | 1 | -0.08 | 105 | 1337.01 | 4.98 | -12.61 |

**(d) the same by terciles of R** (part B)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ | all $ / position | below entry $ / position |
|---|---|---|---|---|---|---|---|---|---|---|
| R tercile low (< 0.671) | 189 | 308.78 | 54 | -867.27 | 2 | -0.16 | 133 | 1176.21 | 1.63 | -16.06 |
| R tercile mid (0.671 – 0.797) | 130 | -23.86 | 29 | -915.51 | 5 | -0.46 | 96 | 892.12 | -0.18 | -31.57 |
| R tercile high (≥ 0.797) | 162 | 560.82 | 50 | -449.52 | 3 | -0.22 | 109 | 1010.56 | 3.46 | -8.99 |
| unknown | 152 | 756.80 | 46 | -580.14 | 1 | -0.08 | 105 | 1337.01 | 4.98 | -12.61 |

**T1 return count, floor = average entry + 2.8 + 0 bps (part B); touched = base exit under the floor; floor from the average entry at the base exit; `T1 $` = own lots only (at the floor: two maker fees; forced: maker in, taker out)**

| group | positions | base $ | T1 $ (own lots) | later same-window fills that would join | their base $ | lots at the close | longest hold beyond the base exit, s |
|---|---|---|---|---|---|---|---|
| back through the floor within 60 s of the base exit | 83 | -352.29 | 5.88 | 0 | 0.00 | 143 | 56 |
| 60 – 300 s | 40 | -474.67 | 3.31 | 3 | 13.59 | 74 | 291 |
| 300 – 900 s | 27 | -248.76 | 2.10 | 1 | 1.03 | 48 | 889 |
| 900 – 3600 s | 11 | -338.39 | 1.37 | 4 | 4.57 | 34 | 2910 |
| ≥ 3600 s | 2 | -27.60 | 0.03 | 0 | 0.00 | 2 | 6254 |
| never inside the window (forced taker close at the window's last print) | 27 | -1371.64 | -3532.70 | 9 | -53.22 | 65 | 7669 |
| **touched, all** | 190 | -2813.35 | -3520.02 | 17 | -34.03 | 366 | |

**T1 return count, floor = average entry + 2.8 + 5 bps (part B); touched = base exit under the floor; floor from the average entry at the base exit; `T1 $` = own lots only (at the floor: two maker fees; forced: maker in, taker out)**

| group | positions | base $ | T1 $ (own lots) | later same-window fills that would join | their base $ | lots at the close | longest hold beyond the base exit, s |
|---|---|---|---|---|---|---|---|
| back through the floor within 60 s of the base exit | 87 | -340.03 | 44.17 | 0 | 0.00 | 148 | 53 |
| 60 – 300 s | 45 | -464.23 | 21.30 | 3 | 13.59 | 80 | 291 |
| 300 – 900 s | 25 | -227.91 | 14.54 | 1 | 1.03 | 45 | 854 |
| 900 – 3600 s | 15 | -358.91 | 11.01 | 7 | 15.01 | 45 | 2910 |
| ≥ 3600 s | 2 | -27.60 | 0.54 | 0 | 0.00 | 2 | 6254 |
| never inside the window (forced taker close at the window's last print) | 29 | -1392.48 | -3702.47 | 9 | -53.22 | 68 | 7795 |
| **touched, all** | 203 | -2811.17 | -3610.92 | 20 | -23.60 | 388 | |

**T1 return count, floor = average entry + 2.8 + 10 bps (part B); touched = base exit under the floor; floor from the average entry at the base exit; `T1 $` = own lots only (at the floor: two maker fees; forced: maker in, taker out)**

| group | positions | base $ | T1 $ (own lots) | later same-window fills that would join | their base $ | lots at the close | longest hold beyond the base exit, s |
|---|---|---|---|---|---|---|---|
| back through the floor within 60 s of the base exit | 93 | -308.86 | 83.61 | 0 | 0.00 | 153 | 57 |
| 60 – 300 s | 49 | -466.76 | 43.73 | 3 | 13.59 | 85 | 294 |
| 300 – 900 s | 29 | -231.63 | 27.31 | 1 | 1.03 | 50 | 854 |
| 900 – 3600 s | 16 | -360.63 | 21.40 | 8 | 17.49 | 47 | 2910 |
| ≥ 3600 s | 2 | -27.60 | 1.03 | 0 | 0.00 | 2 | 6414 |
| never inside the window (forced taker close at the window's last print) | 30 | -1408.49 | -3732.93 | 10 | -46.53 | 72 | 7795 |
| **touched, all** | 219 | -2803.98 | -3555.85 | 22 | -14.42 | 409 | |

**T2 / T3 lot arithmetic, action «no more adds until the position closes» (part B); trigger fired = the condition met before the base exit; lots removed = filled more than 4 ms after the trigger; money change = − removed lots' stored `$`; the exit (the centre) does not change**

| cell | fired | fired with ≥ 2 fills | positions with a lot removed | lots removed | removed lots' base $ (money change = −this) | of those positions: below entry | their removed lots' base $ | base $ of the fired positions |
|---|---|---|---|---|---|---|---|---|
| T2 fall ≥ 0.5 % in 1 min | 376 | 222 | 75 | 109 | 499.44 | 31 | -424.96 | 729.13 |
| T2 fall ≥ 1 % in 1 min | 240 | 156 | 50 | 73 | 328.83 | 23 | -324.91 | -131.61 |
| T2 fall ≥ 2 % in 1 min | 129 | 87 | 21 | 36 | 134.46 | 12 | -217.09 | -672.04 |
| T2 fall ≥ 0.5 % in 2 min | 384 | 224 | 75 | 109 | 499.44 | 31 | -424.96 | 693.75 |
| T2 fall ≥ 1 % in 2 min | 252 | 161 | 50 | 73 | 328.83 | 23 | -324.91 | -197.90 |
| T2 fall ≥ 2 % in 2 min | 143 | 96 | 24 | 41 | 147.13 | 15 | -204.42 | -920.15 |
| T2 fall ≥ 0.5 % in 5 min | 384 | 224 | 75 | 109 | 499.44 | 31 | -424.96 | 693.75 |
| T2 fall ≥ 1 % in 5 min | 253 | 162 | 50 | 73 | 328.83 | 23 | -324.91 | -204.11 |
| T2 fall ≥ 2 % in 5 min | 144 | 96 | 24 | 41 | 147.13 | 15 | -204.42 | -930.51 |
| T3 Dk ≥ 100 bps at the first fill | 382 | 173 | 95 | 149 | 578.83 | 37 | -624.76 | 1630.29 |
| T3 Dk ≥ 200 bps at the first fill | 226 | 104 | 62 | 96 | 393.16 | 25 | -470.49 | 1283.92 |
| T3 Dk ≥ 400 bps at the first fill | 73 | 35 | 24 | 31 | 219.50 | 7 | -262.30 | 776.21 |
| T3 Dk ≥ 800 bps at the first fill | 16 | 9 | 8 | 14 | 74.21 | 3 | -151.45 | 68.85 |

**Window arithmetic, part B (critic N1): «rest of the window» for T2 / T3 triggers, «refuse the window» for T4; 389 windows, 633 positions, 1108 lots, base 1602.55 $.** A window's trigger = the earliest trigger of its positions; removed = every fill of the window filled more than 4 ms after it (a later position vanishes whole); money change = − removed `$`. R1 / R4: 500 draws per control, `z` = (control mean − removed `$`) / control sd (higher = smaller removal than random); bar = the 95th percentile of the best `z` over the 15 cells; «above» = `z` over both bars.

| cell | windows fired | positions in them | lots removed | lots that stay (≤ lat) | positions gone whole | removed lots' $ (money change = −this) | base $ of the fired windows | R1 mean / p5 | R4 mean / p5 | z R1 (bar) | z R4 (bar) | above both |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| T2 fall ≥ 0.5 % in 1 min | 278 | 475 | 358 | 54 | 150 | 575.18 | 1091.26 | 312.6 / 18.4 | 298.9 / 5.9 | -1.44 (2.69) | -1.50 (2.80) | false |
| T2 fall ≥ 1 % in 1 min | 194 | 344 | 248 | 25 | 98 | 313.88 | 456.85 | 166.6 / -150.0 | 130.9 / -198.7 | -0.75 (2.69) | -0.90 (2.80) | false |
| T2 fall ≥ 2 % in 1 min | 111 | 195 | 117 | 14 | 48 | -74.54 | -204.41 | 75.9 / -222.3 | 80.5 / -231.4 | 0.83 (2.69) | 0.82 (2.80) | false |
| T2 fall ≥ 0.5 % in 2 min | 285 | 484 | 362 | 54 | 153 | 576.49 | 1059.56 | 306.3 / 19.5 | 267.4 / -15.1 | -1.48 (2.69) | -1.70 (2.80) | false |
| T2 fall ≥ 1 % in 2 min | 202 | 355 | 257 | 24 | 102 | 327.32 | 402.01 | 180.1 / -148.3 | 135.5 / -176.2 | -0.75 (2.69) | -0.95 (2.80) | false |
| T2 fall ≥ 2 % in 2 min | 124 | 213 | 125 | 15 | 51 | -55.25 | -395.66 | 87.8 / -234.3 | 77.4 / -226.8 | 0.74 (2.69) | 0.71 (2.80) | false |
| T2 fall ≥ 0.5 % in 5 min | 285 | 484 | 362 | 54 | 153 | 576.49 | 1059.56 | 314.4 / 39.7 | 272.8 / -19.0 | -1.46 (2.69) | -1.59 (2.80) | false |
| T2 fall ≥ 1 % in 5 min | 203 | 357 | 257 | 24 | 102 | 327.32 | 395.21 | 186.2 / -150.5 | 132.5 / -169.7 | -0.68 (2.69) | -1.01 (2.80) | false |
| T2 fall ≥ 2 % in 5 min | 125 | 214 | 125 | 15 | 51 | -55.25 | -406.02 | 84.0 / -206.0 | 88.1 / -213.0 | 0.76 (2.69) | 0.77 (2.80) | false |
| T3 Dk ≥ 100 bps | 287 | 453 | 327 | 80 | 115 | 550.26 | 1477.96 | 697.6 / 531.2 | 691.9 / 540.7 | 1.54 (2.69) | 1.59 (2.80) | false |
| T3 Dk ≥ 200 bps | 173 | 262 | 202 | 41 | 72 | 210.32 | 1108.69 | 449.7 / 174.9 | 430.5 / 153.1 | 1.41 (2.69) | 1.33 (2.80) | false |
| T3 Dk ≥ 400 bps | 65 | 100 | 54 | 13 | 16 | 175.29 | 505.22 | 170.8 / -119.8 | 144.7 / -150.5 | -0.03 (2.69) | -0.17 (2.80) | false |
| T3 Dk ≥ 800 bps | 16 | 26 | 22 | 3 | 3 | -32.00 | -92.73 | 48.5 / -158.3 | 41.5 / -162.2 | 0.73 (2.69) | 0.69 (2.80) | false |
| T4 stick R < 0.5, ≥ 5 earlier fills | 21 | 37 | 63 | 0 | 37 | 165.26 | 165.26 | 142.5 / 21.4 | 141.1 / 11.5 | -0.35 (2.69) | -0.36 (2.80) | false |
| T4 stick R < 0.75, ≥ 5 earlier fills | 154 | 256 | 448 | 0 | 256 | 690.32 | 690.32 | 403.0 / 57.3 | 387.4 / -2.1 | -1.35 (2.69) | -1.26 (2.80) | false |

**Coins with the most `$` lost on positions closed below the entry (part A; all coins in `by-coin.csv`)**

| coin | positions below entry | $ |
|---|---|---|
| QUSDT | 18 | -788.15 |
| IDOLUSDT | 43 | -523.16 |
| LYNUSDT | 7 | -382.86 |
| UAIUSDT | 4 | -371.84 |
| PTBUSDT | 6 | -347.52 |
| AINUSDT | 16 | -209.09 |
| BULLAUSDT | 11 | -158.46 |
| ARIAUSDT | 14 | -151.00 |
| IRYSUSDT | 5 | -136.88 |
| ICNTUSDT | 1 | -92.23 |
| BTRUSDT | 7 | -74.13 |
| XANUSDT | 2 | -69.92 |
| AKEUSDT | 7 | -68.36 |
| PARTIUSDT | 4 | -51.73 |
| AGTUSDT | 2 | -50.81 |

Coins with at least one such position: 38.

**Coins with the most `$` lost on positions closed below the entry (part B; all coins in `by-coin.csv`)**

| coin | positions below entry | $ |
|---|---|---|
| AKEUSDT | 20 | -659.52 |
| QUSDT | 12 | -524.83 |
| SAGAUSDT | 24 | -346.45 |
| AINUSDT | 6 | -336.60 |
| LUMIAUSDT | 6 | -153.24 |
| POWERUSDT | 2 | -89.94 |
| MOVRUSDT | 28 | -75.66 |
| FUSDT | 2 | -63.00 |
| MYXUSDT | 1 | -55.59 |
| IDOLUSDT | 8 | -55.17 |
| FLOCKUSDT | 3 | -52.58 |
| ONEUSDT | 8 | -43.89 |
| VTHOUSDT | 11 | -40.53 |
| ARPAUSDT | 7 | -32.80 |
| MUSDT | 2 | -32.62 |

Coins with at least one such position: 40.

