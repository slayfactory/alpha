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

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ |
|---|---|---|---|---|---|---|---|---|
| exit below entry | 195 | -3738.10 | 195 | -3738.10 | 0 | 0.00 | 0 | 0.00 |
| above entry, under fees | 3 | -0.82 | 0 | 0.00 | 3 | -0.82 | 0 | 0.00 |
| clear of fees | 561 | 6270.71 | 0 | 0.00 | 0 | 0.00 | 561 | 6270.71 |

**(a) by the number of fills of the position** (part A)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ |
|---|---|---|---|---|---|---|---|---|
| 1 fill | 434 | 1490.53 | 94 | -666.57 | 1 | -0.14 | 339 | 2157.23 |
| 2 fills | 170 | 1056.69 | 45 | -591.55 | 0 | 0.00 | 125 | 1648.24 |
| 3 fills | 81 | 480.07 | 28 | -570.98 | 1 | -0.12 | 52 | 1051.18 |
| 4 fills | 48 | -236.53 | 17 | -1000.97 | 1 | -0.56 | 30 | 765.00 |
| 5+ fills | 26 | -258.97 | 11 | -908.01 | 0 | 0.00 | 15 | 649.05 |

**(a) hold from the first fill to the exit** (part A)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ |
|---|---|---|---|---|---|---|---|---|
| < 60 s | 412 | 4334.86 | 22 | -28.64 | 3 | -0.82 | 387 | 4364.32 |
| 60 – 120 s | 213 | 1066.66 | 72 | -589.88 | 0 | 0.00 | 141 | 1656.54 |
| 120 – 300 s | 117 | -1466.24 | 89 | -1649.37 | 0 | 0.00 | 28 | 183.13 |
| 300 – 900 s | 17 | -1403.49 | 12 | -1470.21 | 0 | 0.00 | 5 | 66.72 |

**(a) mechanism: seconds from the first fill until the live Kalman centre sits on the losing side of the average entry (no value = never before the exit)** (part A)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ |
|---|---|---|---|---|---|---|---|---|
| < 30 s | 11 | -110.53 | 11 | -110.53 | 0 | 0.00 | 0 | 0.00 |
| 30 – 60 s | 53 | -476.17 | 51 | -475.47 | 2 | -0.70 | 0 | 0.00 |
| 60 – 120 s | 79 | -1075.16 | 79 | -1075.16 | 0 | 0.00 | 0 | 0.00 |
| 120 – 300 s | 51 | -1676.44 | 51 | -1676.44 | 0 | 0.00 | 0 | 0.00 |
| ≥ 300 s | 3 | -400.49 | 3 | -400.49 | 0 | 0.00 | 0 | 0.00 |
| no value | 562 | 6270.58 | 0 | 0.00 | 1 | -0.12 | 561 | 6270.71 |

**(b) worst adverse move from the first fill's price within the first 1 min (capped at the exit)** (part A)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ |
|---|---|---|---|---|---|---|---|---|
| < 0.25 % | 161 | 677.63 | 8 | -15.78 | 1 | -0.14 | 152 | 693.55 |
| 0.25 – 0.5 % | 115 | 571.58 | 17 | -57.07 | 1 | -0.56 | 97 | 629.20 |
| 0.5 – 1 % | 146 | 935.35 | 32 | -98.76 | 0 | 0.00 | 114 | 1034.11 |
| 1 – 2 % | 148 | 1103.36 | 44 | -356.32 | 1 | -0.12 | 103 | 1459.81 |
| 2 – 4 % | 108 | 783.29 | 44 | -647.59 | 0 | 0.00 | 64 | 1430.88 |
| ≥ 4 % | 81 | -1539.42 | 50 | -2562.58 | 0 | 0.00 | 31 | 1023.16 |

**(b) worst adverse move from the first fill's price within the first 2 min (capped at the exit)** (part A)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ |
|---|---|---|---|---|---|---|---|---|
| < 0.25 % | 153 | 682.48 | 2 | -1.20 | 1 | -0.14 | 150 | 683.82 |
| 0.25 – 0.5 % | 110 | 592.85 | 14 | -32.02 | 1 | -0.56 | 95 | 625.42 |
| 0.5 – 1 % | 138 | 979.93 | 25 | -39.82 | 0 | 0.00 | 113 | 1019.75 |
| 1 – 2 % | 153 | 1139.44 | 50 | -244.95 | 1 | -0.12 | 102 | 1384.51 |
| 2 – 4 % | 111 | 869.56 | 45 | -574.86 | 0 | 0.00 | 66 | 1444.42 |
| ≥ 4 % | 94 | -1732.46 | 59 | -2845.25 | 0 | 0.00 | 35 | 1112.79 |

**(b) worst adverse move from the first fill's price within the first 5 min (capped at the exit)** (part A)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ |
|---|---|---|---|---|---|---|---|---|
| < 0.25 % | 152 | 683.36 | 1 | -0.32 | 1 | -0.14 | 150 | 683.82 |
| 0.25 – 0.5 % | 108 | 615.84 | 12 | -9.03 | 1 | -0.56 | 95 | 625.42 |
| 0.5 – 1 % | 139 | 979.62 | 26 | -40.12 | 0 | 0.00 | 113 | 1019.75 |
| 1 – 2 % | 149 | 1173.16 | 47 | -206.09 | 1 | -0.12 | 101 | 1379.38 |
| 2 – 4 % | 110 | 1019.05 | 43 | -430.50 | 0 | 0.00 | 67 | 1449.55 |
| ≥ 4 % | 101 | -1939.24 | 66 | -3052.03 | 0 | 0.00 | 35 | 1112.79 |

**(b) the low before the exit, the whole hold** (part A)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ |
|---|---|---|---|---|---|---|---|---|
| < 0.25 % | 152 | 683.36 | 1 | -0.32 | 1 | -0.14 | 150 | 683.82 |
| 0.25 – 0.5 % | 108 | 615.84 | 12 | -9.03 | 1 | -0.56 | 95 | 625.42 |
| 0.5 – 1 % | 139 | 979.62 | 26 | -40.12 | 0 | 0.00 | 113 | 1019.75 |
| 1 – 2 % | 149 | 1173.16 | 47 | -206.09 | 1 | -0.12 | 101 | 1379.38 |
| 2 – 4 % | 110 | 1019.05 | 43 | -430.50 | 0 | 0.00 | 67 | 1449.55 |
| ≥ 4 % | 101 | -1939.24 | 66 | -3052.03 | 0 | 0.00 | 35 | 1112.79 |

**(c) distance of the first fill from the live Kalman centre (the exit rule's reading second)** (part A)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ |
|---|---|---|---|---|---|---|---|---|
| < 100 bps | 181 | 119.46 | 52 | -373.19 | 3 | -0.82 | 126 | 493.47 |
| 100 – 200 bps | 227 | 301.28 | 54 | -850.36 | 0 | 0.00 | 173 | 1151.63 |
| 200 – 400 bps | 213 | 979.38 | 50 | -1373.18 | 0 | 0.00 | 163 | 2352.56 |
| 400 – 800 bps | 110 | 821.94 | 30 | -861.02 | 0 | 0.00 | 80 | 1682.96 |
| ≥ 800 bps | 28 | 309.74 | 9 | -280.35 | 0 | 0.00 | 19 | 590.09 |

The stored `centre` of the first fill (its decision second) differs from the live centre at the fill's reading second by more than 0.01 bps in 0 of 759 positions.

**(c) mechanism: how far the exit price sits under the centre of the FIRST fill (centre at the first fill − average exit, on the position's side)** (part A)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ |
|---|---|---|---|---|---|---|---|---|
| exit above the first-fill centre | 5 | 63.17 | 0 | 0.00 | 0 | 0.00 | 5 | 63.17 |
| 0 – 100 bps | 330 | 2477.63 | 26 | -24.49 | 3 | -0.82 | 301 | 2502.94 |
| 100 – 200 bps | 168 | 1641.63 | 36 | -106.79 | 0 | 0.00 | 132 | 1748.42 |
| 200 – 400 bps | 145 | 791.92 | 58 | -513.95 | 0 | 0.00 | 87 | 1305.87 |
| 400 – 800 bps | 74 | -193.74 | 42 | -828.92 | 0 | 0.00 | 32 | 635.18 |
| ≥ 800 bps | 37 | -2248.82 | 33 | -2263.95 | 0 | 0.00 | 4 | 15.13 |

**(d) coin character from the coin's own earlier fills (N = 120 s, half way back to the decision centre)** (part A)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ |
|---|---|---|---|---|---|---|---|---|
| spike (R ≥ 0.5) | 644 | 2385.07 | 165 | -3030.25 | 3 | -0.82 | 476 | 5416.15 |
| stick (R < 0.5) | 25 | -189.12 | 11 | -411.26 | 0 | 0.00 | 14 | 222.14 |
| unknown (< 5 earlier fills) | 90 | 335.84 | 19 | -296.58 | 0 | 0.00 | 71 | 632.42 |

**(d) the same by terciles of R** (part A)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ |
|---|---|---|---|---|---|---|---|---|
| R tercile low (< 0.671) | 193 | 746.15 | 50 | -1626.26 | 2 | -0.70 | 141 | 2373.11 |
| R tercile mid (0.671 – 0.797) | 254 | 959.20 | 68 | -756.50 | 0 | 0.00 | 186 | 1715.70 |
| R tercile high (≥ 0.797) | 222 | 490.59 | 58 | -1058.76 | 1 | -0.12 | 163 | 1549.48 |
| unknown | 90 | 335.84 | 19 | -296.58 | 0 | 0.00 | 71 | 632.42 |

## Part B

Positions 633; every fill at the centre «на цели» in 633; with a fill closed otherwise (taker at arrival, end of tape, reduced by an opposite fill): 0.

**(a) the exit price against the average entry** (part B)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ |
|---|---|---|---|---|---|---|---|---|
| exit below entry | 179 | -2812.44 | 179 | -2812.44 | 0 | 0.00 | 0 | 0.00 |
| above entry, under fees | 11 | -0.91 | 0 | 0.00 | 11 | -0.91 | 0 | 0.00 |
| clear of fees | 443 | 4415.90 | 0 | 0.00 | 0 | 0.00 | 443 | 4415.90 |

**(a) by the number of fills of the position** (part B)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ |
|---|---|---|---|---|---|---|---|---|
| 1 fill | 357 | 691.63 | 95 | -530.11 | 9 | -0.70 | 253 | 1222.45 |
| 2 fills | 169 | 562.64 | 51 | -1105.95 | 1 | -0.00 | 117 | 1668.59 |
| 3 fills | 58 | 317.43 | 16 | -387.66 | 0 | 0.00 | 42 | 705.09 |
| 4 fills | 30 | 74.20 | 10 | -381.40 | 1 | -0.20 | 19 | 455.81 |
| 5+ fills | 19 | -43.36 | 7 | -407.32 | 0 | 0.00 | 12 | 363.96 |

**(a) hold from the first fill to the exit** (part B)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ |
|---|---|---|---|---|---|---|---|---|
| < 60 s | 392 | 3212.25 | 40 | -72.38 | 9 | -0.77 | 343 | 3285.39 |
| 60 – 120 s | 152 | 401.93 | 72 | -437.50 | 1 | -0.07 | 79 | 839.49 |
| 120 – 300 s | 79 | -1242.86 | 58 | -1496.34 | 1 | -0.08 | 20 | 253.55 |
| 300 – 900 s | 10 | -768.76 | 9 | -806.22 | 0 | 0.00 | 1 | 37.46 |

**(a) mechanism: seconds from the first fill until the live Kalman centre sits on the losing side of the average entry (no value = never before the exit)** (part B)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ |
|---|---|---|---|---|---|---|---|---|
| < 30 s | 30 | -167.90 | 29 | -167.76 | 1 | -0.14 | 0 | 0.00 |
| 30 – 60 s | 72 | -587.91 | 71 | -587.77 | 1 | -0.14 | 0 | 0.00 |
| 60 – 120 s | 49 | -1094.65 | 49 | -1094.65 | 0 | 0.00 | 0 | 0.00 |
| 120 – 300 s | 27 | -717.62 | 27 | -717.62 | 0 | 0.00 | 0 | 0.00 |
| ≥ 300 s | 3 | -244.64 | 3 | -244.64 | 0 | 0.00 | 0 | 0.00 |
| no value | 452 | 4415.27 | 0 | 0.00 | 9 | -0.63 | 443 | 4415.90 |

**(b) worst adverse move from the first fill's price within the first 1 min (capped at the exit)** (part B)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ |
|---|---|---|---|---|---|---|---|---|
| < 0.25 % | 159 | 447.05 | 7 | -18.23 | 4 | -0.37 | 148 | 465.65 |
| 0.25 – 0.5 % | 98 | 426.37 | 25 | -38.33 | 2 | -0.12 | 71 | 464.81 |
| 0.5 – 1 % | 136 | 860.74 | 37 | -119.64 | 2 | -0.08 | 97 | 980.45 |
| 1 – 2 % | 111 | 540.43 | 42 | -395.61 | 2 | -0.28 | 67 | 936.32 |
| 2 – 4 % | 67 | 278.10 | 29 | -641.79 | 1 | -0.07 | 37 | 919.97 |
| ≥ 4 % | 62 | -950.14 | 39 | -1598.84 | 0 | 0.00 | 23 | 648.70 |

**(b) worst adverse move from the first fill's price within the first 2 min (capped at the exit)** (part B)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ |
|---|---|---|---|---|---|---|---|---|
| < 0.25 % | 156 | 462.63 | 5 | -1.67 | 4 | -0.37 | 147 | 464.67 |
| 0.25 – 0.5 % | 93 | 446.17 | 19 | -19.51 | 2 | -0.12 | 72 | 465.79 |
| 0.5 – 1 % | 132 | 891.65 | 35 | -79.08 | 2 | -0.08 | 95 | 970.80 |
| 1 – 2 % | 109 | 722.24 | 39 | -212.76 | 2 | -0.28 | 68 | 935.28 |
| 2 – 4 % | 69 | 531.57 | 31 | -394.34 | 1 | -0.07 | 37 | 925.98 |
| ≥ 4 % | 74 | -1451.72 | 50 | -2105.09 | 0 | 0.00 | 24 | 653.37 |

**(b) worst adverse move from the first fill's price within the first 5 min (capped at the exit)** (part B)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ |
|---|---|---|---|---|---|---|---|---|
| < 0.25 % | 156 | 462.63 | 5 | -1.67 | 4 | -0.37 | 147 | 464.67 |
| 0.25 – 0.5 % | 93 | 446.17 | 19 | -19.51 | 2 | -0.12 | 72 | 465.79 |
| 0.5 – 1 % | 131 | 897.85 | 34 | -72.87 | 2 | -0.08 | 95 | 970.80 |
| 1 – 2 % | 109 | 726.40 | 39 | -208.61 | 2 | -0.28 | 68 | 935.28 |
| 2 – 4 % | 67 | 563.96 | 29 | -361.95 | 1 | -0.07 | 37 | 925.98 |
| ≥ 4 % | 77 | -1494.47 | 53 | -2147.83 | 0 | 0.00 | 24 | 653.37 |

**(b) the low before the exit, the whole hold** (part B)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ |
|---|---|---|---|---|---|---|---|---|
| < 0.25 % | 156 | 462.63 | 5 | -1.67 | 4 | -0.37 | 147 | 464.67 |
| 0.25 – 0.5 % | 93 | 446.17 | 19 | -19.51 | 2 | -0.12 | 72 | 465.79 |
| 0.5 – 1 % | 131 | 897.85 | 34 | -72.87 | 2 | -0.08 | 95 | 970.80 |
| 1 – 2 % | 109 | 726.40 | 39 | -208.61 | 2 | -0.28 | 68 | 935.28 |
| 2 – 4 % | 67 | 563.96 | 29 | -361.95 | 1 | -0.07 | 37 | 925.98 |
| ≥ 4 % | 77 | -1494.47 | 53 | -2147.83 | 0 | 0.00 | 24 | 653.37 |

**(c) distance of the first fill from the live Kalman centre (the exit rule's reading second)** (part B)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ |
|---|---|---|---|---|---|---|---|---|
| < 100 bps | 251 | -27.74 | 81 | -490.99 | 9 | -0.77 | 161 | 464.02 |
| 100 – 200 bps | 156 | 346.37 | 39 | -616.27 | 1 | -0.08 | 116 | 962.71 |
| 200 – 400 bps | 153 | 507.71 | 42 | -1035.74 | 1 | -0.07 | 110 | 1543.52 |
| 400 – 800 bps | 57 | 707.36 | 12 | -362.46 | 0 | 0.00 | 45 | 1069.82 |
| ≥ 800 bps | 16 | 68.85 | 5 | -306.97 | 0 | 0.00 | 11 | 375.82 |

The stored `centre` of the first fill (its decision second) differs from the live centre at the fill's reading second by more than 0.01 bps in 0 of 633 positions.

**(c) mechanism: how far the exit price sits under the centre of the FIRST fill (centre at the first fill − average exit, on the position's side)** (part B)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ |
|---|---|---|---|---|---|---|---|---|
| exit above the first-fill centre | 2 | 6.26 | 0 | 0.00 | 0 | 0.00 | 2 | 6.26 |
| 0 – 100 bps | 345 | 2086.78 | 52 | -84.69 | 9 | -0.77 | 284 | 2172.24 |
| 100 – 200 bps | 124 | 1011.48 | 33 | -173.97 | 1 | -0.08 | 90 | 1185.53 |
| 200 – 400 bps | 93 | 196.10 | 46 | -463.58 | 1 | -0.07 | 46 | 659.74 |
| 400 – 800 bps | 41 | -366.61 | 27 | -606.24 | 0 | 0.00 | 14 | 239.63 |
| ≥ 800 bps | 28 | -1331.46 | 21 | -1483.95 | 0 | 0.00 | 7 | 152.49 |

**(d) coin character from the coin's own earlier fills (N = 120 s, half way back to the decision centre)** (part B)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ |
|---|---|---|---|---|---|---|---|---|
| spike (R ≥ 0.5) | 445 | 789.42 | 125 | -2088.64 | 10 | -0.84 | 310 | 2878.90 |
| stick (R < 0.5) | 36 | 56.33 | 8 | -143.66 | 0 | 0.00 | 28 | 199.99 |
| unknown (< 5 earlier fills) | 152 | 756.80 | 46 | -580.14 | 1 | -0.08 | 105 | 1337.01 |

**(d) the same by terciles of R** (part B)

| band | all n | all $ | below entry n | below entry $ | above, under fees n | above, under fees $ | clear of fees n | clear of fees $ |
|---|---|---|---|---|---|---|---|---|
| R tercile low (< 0.671) | 189 | 308.78 | 54 | -867.27 | 2 | -0.16 | 133 | 1176.21 |
| R tercile mid (0.671 – 0.797) | 130 | -23.86 | 29 | -915.51 | 5 | -0.46 | 96 | 892.12 |
| R tercile high (≥ 0.797) | 162 | 560.82 | 50 | -449.52 | 3 | -0.22 | 109 | 1010.56 |
| unknown | 152 | 756.80 | 46 | -580.14 | 1 | -0.08 | 105 | 1337.01 |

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

