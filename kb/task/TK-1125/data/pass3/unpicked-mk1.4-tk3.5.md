# TK-1125 pass 3: the pass-2 fills on UN-PICKED coin-days (uniform draw), state split (measured, seen data <= 2026-11-13, descriptive; fees maker 1.4 / taker 3.5 bps a side)

Draw: seed 1127, 1000 coin-days uniformly from the population of coin-days with >= 1 in-state minute (bars, range >= 10 %) = 8575 after the filters (8721 in-state coin-days in the window; 7 not in the tick store / under 20 000 bytes / coin under 60 days; 139 opened in pass 2), month-proportional allocation. Done 1000 of 1000 coin-days, wall 161 s, fills 124837, coin-days that hit the per-call event cap 0. In-state hours of the drawn coin-days on the tape: 1886.3 (1.89 a coin-day; pass 2's day-picked 159: 1462.1, 9.20 a coin-day).

Money: % of the notional of one limit (0.01 % = 1 bp) and $ at a 1 000 $ limit (0.01 % = 0.10 $); tiny size = one unit per fill, no capacity cap. Same fills and exits as pass 2 (exit armed at fill + L, no stop, time-out 600 s). Vessels: wins = exit at the centre; small = other exits with net > −D; big = net <= −D (D = the fill's own level → centre distance).

## 1. By the state at the fill (trailing 60-min range at the fill), L 4 ms; cuts: < 3 % · 3-10 % · 10-30 % · >= 30 % · in-state (>= 10 %) · all fills

| cut | fills | wins n × net | small n × net | big losses n × net | net / fill (% of the limit) | $ per 1 000 $ limit, tiny size | worst fill | positive coin-days | months > 0 |
|---|---|---|---|---|---|---|---|---|---|
| k 4 · buy under · n/a · L 4 ms | 147 | 83 × +0.65 % | 24 × -0.16 % | 40 × -1.95 % | -0.188 % | -1.88 $ | -9.4 % | 84 of 133 | 1 of 6 |
| k 4 · buy under · < 3 % · L 4 ms | 24366 | 14941 × +0.23 % | 3740 × -0.08 % | 5685 × -0.90 % | -0.079 % | -0.79 $ | -21.2 % | 345 of 971 | 0 of 6 |
| k 4 · buy under · 3-10 % · L 4 ms | 20478 | 13075 × +0.58 % | 2960 × -0.17 % | 4443 × -2.00 % | -0.091 % | -0.91 $ | -28.7 % | 417 of 978 | 0 of 6 |
| k 4 · buy under · 10-30 % · L 4 ms | 4563 | 3033 × +1.12 % | 601 × -0.36 % | 929 × -3.77 % | -0.071 % | -0.71 $ | -25.9 % | 419 of 743 | 1 of 6 |
| k 4 · buy under · >= 30 % · L 4 ms | 415 | 288 × +2.18 % | 60 × -0.61 % | 67 × -6.37 % | +0.395 % | +3.95 $ | -28.4 % | 81 of 119 | 5 of 6 |
| k 4 · buy under · in-state >= 10 % · L 4 ms | 4978 | 3321 × +1.21 % | 661 × -0.38 % | 996 × -3.95 % | -0.032 % | -0.32 $ | -28.4 % | 436 of 755 | 3 of 6 |
| k 4 · buy under · all fills · L 4 ms | 49969 | 31420 × +0.48 % | 7385 × -0.14 % | 11164 × -1.61 % | -0.080 % | -0.80 $ | -28.7 % | 303 of 1000 | 0 of 6 |
| k 4 · buy under · in-state >= 10 % · L 230 ms | 4978 | 3319 × +1.21 % | 661 × -0.38 % | 998 × -3.95 % | -0.034 % | -0.34 $ | -28.4 % | 436 of 755 | 3 of 6 |
| k 4 · buy under · >= 30 % · L 230 ms | 415 | 288 × +2.18 % | 60 × -0.61 % | 67 × -6.37 % | +0.394 % | +3.94 $ | -28.4 % | 81 of 119 | 5 of 6 |
| k 4 · sell over · n/a · L 4 ms | 204 | 119 × +0.56 % | 32 × -0.19 % | 53 × -1.38 % | -0.058 % | -0.58 $ | -6.7 % | 114 of 188 | 1 of 6 |
| k 4 · sell over · < 3 % · L 4 ms | 24539 | 14945 × +0.23 % | 3642 × -0.07 % | 5952 × -0.96 % | -0.104 % | -1.04 $ | -36.2 % | 274 of 979 | 0 of 6 |
| k 4 · sell over · 3-10 % · L 4 ms | 19652 | 12841 × +0.56 % | 2626 × -0.18 % | 4185 × -1.96 % | -0.075 % | -0.75 $ | -37.6 % | 411 of 972 | 0 of 6 |
| k 4 · sell over · 10-30 % · L 4 ms | 4261 | 2909 × +1.12 % | 552 × -0.39 % | 800 × -3.53 % | +0.051 % | +0.51 $ | -27.8 % | 436 of 711 | 4 of 6 |
| k 4 · sell over · >= 30 % · L 4 ms | 356 | 251 × +2.15 % | 47 × -0.73 % | 58 × -6.99 % | +0.281 % | +2.81 $ | -21.8 % | 76 of 111 | 4 of 6 |
| k 4 · sell over · in-state >= 10 % · L 4 ms | 4617 | 3160 × +1.20 % | 599 × -0.42 % | 858 × -3.76 % | +0.069 % | +0.69 $ | -27.8 % | 449 of 722 | 4 of 6 |
| k 4 · sell over · all fills · L 4 ms | 49012 | 31065 × +0.47 % | 6899 × -0.14 % | 11048 × -1.56 % | -0.076 % | -0.76 $ | -37.6 % | 310 of 1000 | 0 of 6 |
| k 4 · sell over · in-state >= 10 % · L 230 ms | 4617 | 3157 × +1.20 % | 600 × -0.42 % | 860 × -3.76 % | +0.067 % | +0.67 $ | -27.8 % | 449 of 722 | 4 of 6 |
| k 4 · sell over · >= 30 % · L 230 ms | 356 | 251 × +2.15 % | 47 × -0.73 % | 58 × -6.99 % | +0.281 % | +2.81 $ | -21.8 % | 76 of 111 | 4 of 6 |
| k 8 · buy under · n/a · L 4 ms | 36 | 7 × +1.08 % | 18 × -0.05 % | 11 × -1.92 % | -0.405 % | -4.05 $ | -2.5 % | 16 of 28 | 3 of 6 |
| k 8 · buy under · < 3 % · L 4 ms | 5314 | 2636 × +0.45 % | 1713 × -0.04 % | 965 × -1.66 % | -0.088 % | -0.88 $ | -31.9 % | 488 of 873 | 1 of 6 |
| k 8 · buy under · 3-10 % · L 4 ms | 4641 | 2171 × +1.10 % | 1555 × -0.10 % | 915 × -3.21 % | -0.154 % | -1.54 $ | -22.6 % | 480 of 889 | 0 of 6 |
| k 8 · buy under · 10-30 % · L 4 ms | 1164 | 631 × +2.21 % | 366 × -0.20 % | 167 × -5.56 % | +0.339 % | +3.39 $ | -23.5 % | 271 of 426 | 5 of 6 |
| k 8 · buy under · >= 30 % · L 4 ms | 92 | 56 × +3.83 % | 28 × -0.29 % | 8 × -8.81 % | +1.474 % | +14.74 $ | -21.3 % | 40 of 55 | 5 of 6 |
| k 8 · buy under · in-state >= 10 % · L 4 ms | 1256 | 687 × +2.34 % | 394 × -0.21 % | 175 × -5.71 % | +0.422 % | +4.22 $ | -23.5 % | 287 of 442 | 4 of 6 |
| k 8 · buy under · all fills · L 4 ms | 11247 | 5501 × +0.94 % | 3680 × -0.08 % | 2066 × -2.69 % | -0.059 % | -0.59 $ | -31.9 % | 491 of 990 | 1 of 6 |
| k 8 · buy under · in-state >= 10 % · L 230 ms | 1256 | 685 × +2.34 % | 395 × -0.21 % | 176 × -5.71 % | +0.413 % | +4.13 $ | -23.5 % | 286 of 442 | 4 of 6 |
| k 8 · buy under · >= 30 % · L 230 ms | 92 | 56 × +3.83 % | 28 × -0.29 % | 8 × -8.81 % | +1.474 % | +14.74 $ | -21.3 % | 40 of 55 | 5 of 6 |
| k 8 · sell over · n/a · L 4 ms | 41 | 18 × +1.04 % | 15 × -0.11 % | 8 × -1.61 % | +0.101 % | +1.01 $ | -4.8 % | 14 of 33 | 4 of 6 |
| k 8 · sell over · < 3 % · L 4 ms | 5221 | 2419 × +0.46 % | 1656 × -0.05 % | 1146 × -1.70 % | -0.177 % | -1.77 $ | -36.9 % | 394 of 865 | 0 of 6 |
| k 8 · sell over · 3-10 % · L 4 ms | 4221 | 2171 × +1.09 % | 1311 × -0.11 % | 739 × -3.09 % | -0.016 % | -0.16 $ | -37.3 % | 466 of 818 | 3 of 6 |
| k 8 · sell over · 10-30 % · L 4 ms | 887 | 487 × +2.07 % | 247 × -0.26 % | 153 × -4.84 % | +0.229 % | +2.29 $ | -21.5 % | 225 of 348 | 3 of 6 |
| k 8 · sell over · >= 30 % · L 4 ms | 71 | 41 × +3.53 % | 13 × -0.70 % | 17 × -6.48 % | +0.358 % | +3.58 $ | -13.4 % | 30 of 48 | 5 of 6 |
| k 8 · sell over · in-state >= 10 % · L 4 ms | 958 | 528 × +2.19 % | 260 × -0.29 % | 170 × -5.00 % | +0.239 % | +2.39 $ | -21.5 % | 231 of 356 | 3 of 6 |
| k 8 · sell over · all fills · L 4 ms | 10441 | 5136 × +0.90 % | 3242 × -0.09 % | 2063 × -2.47 % | -0.072 % | -0.72 $ | -37.3 % | 474 of 973 | 1 of 6 |
| k 8 · sell over · in-state >= 10 % · L 230 ms | 958 | 524 × +2.19 % | 261 × -0.29 % | 173 × -4.99 % | +0.218 % | +2.18 $ | -21.5 % | 230 of 356 | 3 of 6 |
| k 8 · sell over · >= 30 % · L 230 ms | 71 | 40 × +3.54 % | 13 × -0.70 % | 18 × -6.39 % | +0.246 % | +2.46 $ | -13.4 % | 29 of 48 | 4 of 6 |
| k 16 · buy under · n/a · L 4 ms | 11 | 2 × +0.75 % | 2 × +0.83 % | 7 × -2.37 % | -1.220 % | -12.20 $ | -2.4 % | 3 of 5 | 1 of 6 |
| k 16 · buy under · < 3 % · L 4 ms | 902 | 335 × +0.83 % | 434 × +0.10 % | 133 × -3.46 % | -0.154 % | -1.54 $ | -31.8 % | 289 of 464 | 1 of 6 |
| k 16 · buy under · 3-10 % · L 4 ms | 1073 | 366 × +2.21 % | 528 × +0.18 % | 179 × -4.95 % | +0.015 % | +0.15 $ | -21.2 % | 283 of 474 | 2 of 6 |
| k 16 · buy under · 10-30 % · L 4 ms | 243 | 112 × +4.36 % | 103 × +0.68 % | 28 × -8.17 % | +1.357 % | +13.57 $ | -19.3 % | 101 of 158 | 5 of 6 |
| k 16 · buy under · >= 30 % · L 4 ms | 11 | 6 × +4.18 % | 4 × +1.43 % | 1 × -4.01 % | +2.435 % | +24.35 $ | -4.0 % | 7 of 8 | 3 of 6 |
| k 16 · buy under · in-state >= 10 % · L 4 ms | 254 | 118 × +4.35 % | 107 × +0.71 % | 29 × -8.02 % | +1.404 % | +14.04 $ | -19.3 % | 106 of 163 | 5 of 6 |
| k 16 · buy under · all fills · L 4 ms | 2240 | 821 × +1.95 % | 1071 × +0.20 % | 348 × -4.59 % | +0.099 % | +0.99 $ | -31.8 % | 434 of 743 | 5 of 6 |
| k 16 · buy under · in-state >= 10 % · L 230 ms | 254 | 117 × +4.35 % | 107 × +0.71 % | 30 × -7.90 % | +1.370 % | +13.70 $ | -19.3 % | 106 of 163 | 5 of 6 |
| k 16 · buy under · >= 30 % · L 230 ms | 11 | 6 × +4.18 % | 4 × +1.43 % | 1 × -4.01 % | +2.435 % | +24.35 $ | -4.0 % | 7 of 8 | 3 of 6 |
| k 16 · sell over · n/a · L 4 ms | 14 | 9 × +0.31 % | 4 × -0.21 % | 1 × -2.90 % | -0.071 % | -0.71 $ | -2.9 % | 1 of 5 | 1 of 6 |
| k 16 · sell over · < 3 % · L 4 ms | 1002 | 301 × +0.86 % | 507 × +0.06 % | 194 × -3.75 % | -0.436 % | -4.36 $ | -36.2 % | 252 of 463 | 0 of 6 |
| k 16 · sell over · 3-10 % · L 4 ms | 746 | 286 × +1.88 % | 344 × +0.09 % | 116 × -4.86 % | +0.007 % | +0.07 $ | -36.8 % | 245 of 405 | 4 of 6 |
| k 16 · sell over · 10-30 % · L 4 ms | 155 | 56 × +3.64 % | 67 × -0.38 % | 32 × -5.80 % | -0.049 % | -0.49 $ | -18.7 % | 64 of 108 | 4 of 6 |
| k 16 · sell over · >= 30 % · L 4 ms | 11 | 2 × +7.57 % | 6 × -0.31 % | 3 × -8.11 % | -1.005 % | -10.05 $ | -9.6 % | 4 of 9 | 2 of 6 |
| k 16 · sell over · in-state >= 10 % · L 4 ms | 166 | 58 × +3.77 % | 73 × -0.38 % | 35 × -6.00 % | -0.112 % | -1.12 $ | -18.7 % | 66 of 111 | 4 of 6 |
| k 16 · sell over · all fills · L 4 ms | 1928 | 654 × +1.55 % | 928 × +0.04 % | 346 × -4.35 % | -0.234 % | -2.34 $ | -36.8 % | 366 of 678 | 2 of 6 |
| k 16 · sell over · in-state >= 10 % · L 230 ms | 166 | 58 × +3.77 % | 73 × -0.38 % | 35 × -6.00 % | -0.113 % | -1.13 $ | -18.7 % | 66 of 111 | 4 of 6 |
| k 16 · sell over · >= 30 % · L 230 ms | 11 | 2 × +7.57 % | 6 × -0.31 % | 3 × -8.11 % | -1.005 % | -10.05 $ | -9.6 % | 4 of 9 | 2 of 6 |

## 2. The same cuts on the day-picked set of pass 2 (pass 1's 159 coin-days: 20 a month by the day's own total + 40 random), L 4 ms

| cut | fills | wins n × net | small n × net | big losses n × net | net / fill (% of the limit) | $ per 1 000 $ limit, tiny size | worst fill | positive coin-days | months > 0 |
|---|---|---|---|---|---|---|---|---|---|
| day-picked · k 4 · buy under · < 3 % · L 4 ms | 1544 | 906 × +0.21 % | 247 × -0.07 % | 391 × -0.72 % | -0.069 % | -0.69 $ | -11.6 % | 31 of 98 | 0 of 6 |
| day-picked · k 4 · buy under · 3-10 % · L 4 ms | 3711 | 2570 × +0.80 % | 461 × -0.19 % | 680 × -2.83 % | +0.014 % | +0.14 $ | -28.8 % | 81 of 146 | 4 of 6 |
| day-picked · k 4 · buy under · 10-30 % · L 4 ms | 3470 | 2444 × +1.52 % | 420 × -0.49 % | 606 × -4.85 % | +0.166 % | +1.66 $ | -82.5 % | 80 of 124 | 5 of 6 |
| day-picked · k 4 · buy under · >= 30 % · L 4 ms | 790 | 562 × +2.92 % | 94 × -0.61 % | 134 × -9.83 % | +0.338 % | +3.38 $ | -61.5 % | 53 of 89 | 4 of 6 |
| day-picked · k 4 · buy under · in-state >= 10 % · L 4 ms | 4260 | 3006 × +1.78 % | 514 × -0.51 % | 740 × -5.75 % | +0.198 % | +1.98 $ | -82.5 % | 80 of 124 | 6 of 6 |
| day-picked · k 4 · buy under · all fills · L 4 ms | 9540 | 6494 × +1.18 % | 1229 × -0.30 % | 1817 × -3.57 % | +0.082 % | +0.82 $ | -82.5 % | 88 of 159 | 6 of 6 |
| day-picked · k 4 · sell over · < 3 % · L 4 ms | 1401 | 794 × +0.22 % | 252 × -0.07 % | 355 × -1.30 % | -0.218 % | -2.18 $ | -77.2 % | 35 of 104 | 0 of 6 |
| day-picked · k 4 · sell over · 3-10 % · L 4 ms | 3963 | 2680 × +0.80 % | 472 × -0.21 % | 811 × -3.07 % | -0.112 % | -1.12 $ | -35.5 % | 62 of 143 | 1 of 6 |
| day-picked · k 4 · sell over · 10-30 % · L 4 ms | 3532 | 2393 × +1.45 % | 391 × -0.56 % | 748 × -5.83 % | -0.315 % | -3.15 $ | -52.9 % | 64 of 123 | 1 of 6 |
| day-picked · k 4 · sell over · >= 30 % · L 4 ms | 702 | 466 × +2.87 % | 84 × -1.19 % | 152 × -10.84 % | -0.582 % | -5.82 $ | -59.7 % | 44 of 87 | 1 of 6 |
| day-picked · k 4 · sell over · in-state >= 10 % · L 4 ms | 4234 | 2859 × +1.68 % | 475 × -0.67 % | 900 × -6.67 % | -0.359 % | -3.59 $ | -59.7 % | 62 of 123 | 0 of 6 |
| day-picked · k 4 · sell over · all fills · L 4 ms | 9633 | 6351 × +1.13 % | 1207 × -0.36 % | 2075 × -4.35 % | -0.240 % | -2.40 $ | -77.2 % | 48 of 159 | 0 of 6 |
| day-picked · k 8 · buy under · < 3 % · L 4 ms | 319 | 140 × +0.40 % | 122 × -0.08 % | 57 × -1.13 % | -0.057 % | -0.57 $ | -10.8 % | 30 of 63 | 2 of 6 |
| day-picked · k 8 · buy under · 3-10 % · L 4 ms | 743 | 388 × +1.52 % | 252 × -0.06 % | 103 × -4.76 % | +0.116 % | +1.16 $ | -27.6 % | 80 of 135 | 3 of 6 |
| day-picked · k 8 · buy under · 10-30 % · L 4 ms | 708 | 390 × +2.71 % | 224 × -0.27 % | 94 × -8.23 % | +0.317 % | +3.17 $ | -82.7 % | 77 of 115 | 6 of 6 |
| day-picked · k 8 · buy under · >= 30 % · L 4 ms | 200 | 131 × +5.11 % | 47 × -0.27 % | 22 × -13.79 % | +1.770 % | +17.70 $ | -54.2 % | 42 of 62 | 5 of 6 |
| day-picked · k 8 · buy under · in-state >= 10 % · L 4 ms | 908 | 521 × +3.32 % | 271 × -0.27 % | 116 × -9.29 % | +0.637 % | +6.37 $ | -82.7 % | 79 of 119 | 5 of 6 |
| day-picked · k 8 · buy under · all fills · L 4 ms | 1973 | 1050 × +2.26 % | 647 × -0.15 % | 276 × -5.91 % | +0.328 % | +3.28 $ | -82.7 % | 97 of 154 | 5 of 6 |
| day-picked · k 8 · sell over · < 3 % · L 4 ms | 289 | 117 × +0.44 % | 102 × -0.01 % | 70 × -3.48 % | -0.668 % | -6.68 $ | -77.0 % | 28 of 63 | 0 of 6 |
| day-picked · k 8 · sell over · 3-10 % · L 4 ms | 887 | 473 × +1.56 % | 255 × -0.18 % | 159 × -4.64 % | -0.050 % | -0.50 $ | -30.5 % | 73 of 130 | 3 of 6 |
| day-picked · k 8 · sell over · 10-30 % · L 4 ms | 918 | 477 × +2.43 % | 230 × -0.26 % | 211 × -8.75 % | -0.814 % | -8.14 $ | -51.2 % | 57 of 119 | 3 of 6 |
| day-picked · k 8 · sell over · >= 30 % · L 4 ms | 197 | 102 × +4.53 % | 55 × -0.20 % | 40 × -15.73 % | -0.906 % | -9.06 $ | -99.3 % | 46 of 66 | 3 of 6 |
| day-picked · k 8 · sell over · in-state >= 10 % · L 4 ms | 1115 | 579 × +2.80 % | 285 × -0.25 % | 251 × -9.86 % | -0.830 % | -8.30 $ | -99.3 % | 64 of 119 | 1 of 6 |
| day-picked · k 8 · sell over · all fills · L 4 ms | 2300 | 1174 × +2.06 % | 644 × -0.18 % | 482 × -7.25 % | -0.516 % | -5.16 $ | -99.3 % | 67 of 150 | 1 of 6 |
| day-picked · k 16 · buy under · < 3 % · L 4 ms | 52 | 24 × +1.01 % | 23 × +0.02 % | 5 × -4.00 % | +0.088 % | +0.88 $ | -9.4 % | 21 of 31 | 4 of 6 |
| day-picked · k 16 · buy under · 3-10 % · L 4 ms | 98 | 29 × +2.85 % | 54 × +0.61 % | 15 × -7.29 % | +0.063 % | +0.63 $ | -23.6 % | 41 of 62 | 3 of 6 |
| day-picked · k 16 · buy under · 10-30 % · L 4 ms | 88 | 30 × +4.80 % | 52 × +0.07 % | 6 × -23.61 % | +0.069 % | +0.69 $ | -82.1 % | 34 of 52 | 4 of 6 |
| day-picked · k 16 · buy under · >= 30 % · L 4 ms | 21 | 12 × +7.90 % | 8 × -0.74 % | 1 × -6.23 % | +3.937 % | +39.37 $ | -10.5 % | 13 of 17 | 5 of 6 |
| day-picked · k 16 · buy under · in-state >= 10 % · L 4 ms | 109 | 42 × +5.68 % | 60 × -0.03 % | 7 × -21.13 % | +0.814 % | +8.14 $ | -82.1 % | 35 of 54 | 4 of 6 |
| day-picked · k 16 · buy under · all fills · L 4 ms | 259 | 95 × +3.64 % | 137 × +0.23 % | 27 × -10.27 % | +0.384 % | +3.84 $ | -82.1 % | 69 of 104 | 4 of 6 |
| day-picked · k 16 · sell over · < 3 % · L 4 ms | 56 | 16 × +1.07 % | 28 × +0.10 % | 12 × -13.56 % | -2.552 % | -25.52 $ | -76.7 % | 15 of 30 | 0 of 6 |
| day-picked · k 16 · sell over · 3-10 % · L 4 ms | 139 | 50 × +2.92 % | 75 × +0.18 % | 14 × -6.31 % | +0.513 % | +5.13 $ | -12.2 % | 42 of 72 | 4 of 6 |
| day-picked · k 16 · sell over · 10-30 % · L 4 ms | 213 | 92 × +3.92 % | 82 × +0.17 % | 39 × -8.45 % | +0.210 % | +2.10 $ | -48.5 % | 46 of 83 | 4 of 6 |
| day-picked · k 16 · sell over · >= 30 % · L 4 ms | 50 | 29 × +9.11 % | 14 × +1.44 % | 7 × -15.37 % | +3.537 % | +35.37 $ | -22.5 % | 13 of 21 | 4 of 6 |
| day-picked · k 16 · sell over · in-state >= 10 % · L 4 ms | 263 | 121 × +5.16 % | 96 × +0.35 % | 46 × -9.50 % | +0.843 % | +8.43 $ | -48.5 % | 46 of 86 | 4 of 6 |
| day-picked · k 16 · sell over · all fills · L 4 ms | 459 | 187 × +4.21 % | 200 × +0.22 % | 72 × -9.56 % | +0.316 % | +3.16 $ | -76.7 % | 74 of 121 | 4 of 6 |

## 3. By month, in-state (range >= 10 %) and >= 30 %: net sum in % of one limit (fills), L 4 ms | L 230 ms; months > 0 in the last column

| cut | 2026-06 | 2026-07 | 2026-08 | 2026-09 | 2026-10 | 2026-11 | months > 0 L 4 / L 230 |
|---|---|---|---|---|---|---|---|
| un-picked · range >= 10 % · k 4 · buy under | +32.0 / +23.4 (1110) | +102.4 / +103.0 (865) | +9.4 / +9.3 (935) | -57.3 / -57.2 (883) | -157.1 / -157.1 (924) | -88.3 / -91.9 (261) | 3 / 3 of 6 |
| day-picked · range >= 10 % · k 4 · buy under | +55.2 / +55.2 (700) | +161.8 / +161.8 (630) | +247.9 / +248.1 (787) | +79.8 / +79.7 (806) | +106.5 / +106.5 (727) | +191.2 / +191.1 (610) | 6 / 6 of 6 |
| un-picked · range >= 10 % · k 4 · sell over | +137.2 / +137.1 (1082) | +104.5 / +101.7 (727) | +206.4 / +206.0 (855) | -65.0 / -71.5 (964) | -108.4 / -108.4 (803) | +44.6 / +44.6 (186) | 4 / 4 of 6 |
| day-picked · range >= 10 % · k 4 · sell over | -57.0 / -57.0 (672) | -140.3 / -140.3 (699) | -726.1 / -748.6 (752) | -281.1 / -281.1 (782) | -84.9 / -86.5 (741) | -230.9 / -234.0 (588) | 0 / 0 of 6 |
| un-picked · range >= 10 % · k 8 · buy under | +95.0 / +86.4 (229) | +262.9 / +263.5 (250) | +176.4 / +176.3 (218) | -12.4 / -12.4 (205) | +8.9 / +8.9 (266) | -0.6 / -4.2 (88) | 4 / 4 of 6 |
| day-picked · range >= 10 % · k 8 · buy under | +110.7 / +106.1 (132) | -3.3 / -3.3 (97) | +250.7 / +251.0 (189) | +78.0 / +78.0 (200) | +44.1 / +44.1 (169) | +98.3 / +98.3 (121) | 5 / 5 of 6 |
| un-picked · range >= 10 % · k 8 · sell over | +78.7 / +70.7 (209) | +95.8 / +95.3 (141) | +105.0 / +103.4 (161) | -13.0 / -22.9 (245) | -36.6 / -36.6 (169) | -1.2 / -1.2 (33) | 3 / 3 of 6 |
| day-picked · range >= 10 % · k 8 · sell over | +64.1 / +64.1 (155) | -40.8 / -40.8 (160) | -541.7 / -563.9 (192) | -163.7 / -172.8 (216) | -120.8 / -130.4 (244) | -123.1 / -123.1 (148) | 1 / 1 of 6 |
| un-picked · range >= 10 % · k 16 · buy under | +35.3 / +26.6 (40) | +150.9 / +151.0 (60) | +157.4 / +157.3 (54) | +8.8 / +8.8 (38) | -0.4 / -0.4 (54) | +4.6 / +4.6 (8) | 5 / 5 of 6 |
| day-picked · range >= 10 % · k 16 · buy under | -1.8 / -1.8 (18) | -59.2 / -59.2 (7) | +28.8 / +28.8 (17) | +34.0 / +34.0 (30) | +43.5 / +43.5 (22) | +43.6 / +43.6 (15) | 4 / 4 of 6 |
| un-picked · range >= 10 % · k 16 · sell over | -5.7 / -5.7 (33) | +32.4 / +32.3 (34) | +11.3 / +11.3 (20) | +3.4 / +3.4 (41) | -62.7 / -62.7 (33) | +2.7 / +2.7 (5) | 4 / 4 of 6 |
| day-picked · range >= 10 % · k 16 · sell over | +17.9 / +17.9 (25) | +33.4 / +33.4 (39) | +199.1 / +198.9 (44) | -75.6 / -104.3 (34) | +102.6 / +93.2 (76) | -55.8 / -55.8 (45) | 4 / 4 of 6 |
| un-picked · range >= 30 % · k 4 · buy under | +47.1 / +47.1 (91) | +55.4 / +55.3 (73) | +25.3 / +25.3 (81) | +38.2 / +38.2 (94) | +8.9 / +8.9 (64) | -11.3 / -11.3 (12) | 5 / 5 of 6 |
| day-picked · range >= 30 % · k 4 · buy under | -10.4 / -10.4 (129) | +46.7 / +46.7 (109) | +181.2 / +181.5 (174) | +89.5 / +89.4 (151) | -67.5 / -67.5 (135) | +28.0 / +28.0 (92) | 4 / 4 of 6 |
| un-picked · range >= 30 % · k 4 · sell over | +24.8 / +24.8 (82) | +13.1 / +13.1 (51) | +76.2 / +76.1 (75) | -22.2 / -22.2 (71) | -7.0 / -7.0 (64) | +15.1 / +15.1 (13) | 4 / 4 of 6 |
| day-picked · range >= 30 % · k 4 · sell over | -100.3 / -100.3 (98) | -123.5 / -123.5 (100) | +61.3 / +61.3 (123) | -6.6 / -6.6 (132) | -75.1 / -76.8 (151) | -164.1 / -164.1 (98) | 1 / 1 of 6 |
| un-picked · range >= 30 % · k 8 · buy under | +30.8 / +30.8 (22) | +26.2 / +26.2 (15) | +47.9 / +47.9 (14) | +25.5 / +25.5 (21) | +7.9 / +7.9 (17) | -2.6 / -2.6 (3) | 5 / 5 of 6 |
| day-picked · range >= 30 % · k 8 · buy under | +91.6 / +87.0 (37) | -32.9 / -32.9 (19) | +186.5 / +186.8 (59) | +27.5 / +27.5 (27) | +28.2 / +28.3 (31) | +53.0 / +53.0 (27) | 5 / 5 of 6 |
| un-picked · range >= 30 % · k 8 · sell over | +2.2 / -5.7 (14) | +11.8 / +11.8 (9) | +13.5 / +13.5 (13) | +5.3 / +5.3 (15) | -14.5 / -14.5 (18) | +7.1 / +7.1 (2) | 5 / 4 of 6 |
| day-picked · range >= 30 % · k 8 · sell over | +6.1 / +6.1 (24) | -67.9 / -67.9 (28) | +51.8 / +51.8 (30) | -18.6 / -18.6 (29) | -153.9 / -153.9 (56) | +3.9 / +3.9 (30) | 3 / 3 of 6 |
| un-picked · range >= 30 % · k 16 · buy under | +0.0 / +0.0 (0) | +9.2 / +9.2 (3) | +14.0 / +14.0 (3) | +3.6 / +3.6 (5) | +0.0 / +0.0 (0) | +0.0 / +0.0 (0) | 3 / 3 of 6 |
| day-picked · range >= 30 % · k 16 · buy under | +27.9 / +27.9 (6) | +11.6 / +11.6 (2) | -4.1 / -4.1 (3) | +12.9 / +12.9 (2) | +11.2 / +11.2 (5) | +23.1 / +23.1 (3) | 5 / 5 of 6 |
| un-picked · range >= 30 % · k 16 · sell over | -9.1 / -9.1 (2) | -3.4 / -3.4 (2) | +1.7 / +1.7 (1) | +7.8 / +7.8 (3) | -8.1 / -8.1 (3) | +0.0 / +0.0 (0) | 2 / 2 of 6 |
| day-picked · range >= 30 % · k 16 · sell over | -20.3 / -20.3 (3) | +15.5 / +15.5 (4) | +185.0 / +184.8 (23) | -37.4 / -37.4 (5) | +33.1 / +33.1 (8) | +1.1 / +1.1 (7) | 4 / 4 of 6 |

## 4. Concentration of the in-state sum (range >= 10 % and >= 30 %), L 4 ms, un-picked set; shares only where the sum is > 0

| cut | fills | sum, % of one limit | best month share | best 5 coin-days share | top-10 fills share | net / fill without the best 5 coin-days | net / fill without the top 10 fills | worst fill | coin-days with a fill |
|---|---|---|---|---|---|---|---|---|---|
| range >= 10 % · k 4 · buy under | 4978 | -158.9 | n/a | n/a | n/a | -0.088 % | -0.046 % | -28.4 % | 755 |
| range >= 10 % · k 4 · sell over | 4617 | +319.3 | 65% | 75% | 25% | +0.018 % | +0.052 % | -27.8 % | 722 |
| range >= 10 % · k 8 · buy under | 1256 | +530.3 | 50% | 79% | 20% | +0.101 % | +0.340 % | -23.5 % | 442 |
| range >= 10 % · k 8 · sell over | 958 | +228.7 | 46% | 87% | 32% | +0.035 % | +0.165 % | -21.5 % | 356 |
| range >= 10 % · k 16 · buy under | 254 | +356.6 | 44% | 74% | 24% | +0.425 % | +1.114 % | -19.3 % | 163 |
| range >= 10 % · k 16 · sell over | 166 | -18.6 | n/a | n/a | n/a | -0.594 % | -0.567 % | -18.7 % | 111 |
| range >= 30 % · k 4 · buy under | 415 | +163.7 | 34% | 72% | 42% | +0.132 % | +0.236 % | -28.4 % | 119 |
| range >= 30 % · k 4 · sell over | 356 | +100.0 | 76% | 89% | 80% | +0.035 % | +0.059 % | -21.8 % | 111 |
| range >= 30 % · k 8 · buy under | 92 | +135.6 | 35% | 50% | 70% | +0.866 % | +0.499 % | -21.3 % | 55 |
| range >= 30 % · k 8 · sell over | 71 | +25.4 | 53% | 176% | 238% | -0.334 % | -0.574 % | -13.4 % | 48 |
| range >= 30 % · k 16 · buy under | 11 | +26.8 | 52% | 101% | 115% | -0.080 % | -4.012 % | -4.0 % | 8 |
| range >= 30 % · k 16 · sell over | 11 | -11.1 | n/a | n/a | n/a | -5.970 % | -9.628 % | -9.6 % | 9 |

### 4b. The best and the worst 5 coin-days of each cut by name (the turbo-critic's FIX: the table above prints shares, not names); twin = the time-shift twin's sum on the same fills

- range >= 10 % · k 4 · buy under: 4978 fills, sum -158.9 % of one limit, 755 coin-days, 161 dates, 316 coins
  - best 5 coin-days: AKEUSDT 2026-07-18 (119 fills, +145.9 %, share n/a, twin +146.5 %, in-state h 14.5); CHRUSDT 2026-09-22 (31 fills, +50.0 %, share n/a, twin -19.3 %, in-state h 2.2); JCTUSDT 2026-11-11 (35 fills, +26.7 %, share n/a, twin +2.6 %, in-state h 14.2); JCTUSDT 2026-06-13 (22 fills, +19.2 %, share n/a, twin +11.6 %, in-state h 9.6); AGTUSDT 2026-09-30 (19 fills, +17.1 %, share n/a, twin -6.7 %, in-state h 3.1)
  - worst 5 coin-days: GRIFFAINUSDT 2026-10-07 (22 fills, -26.4 %, share n/a, twin -1.3 %, in-state h 6.0); HFTUSDT 2026-08-04 (11 fills, -28.1 %, share n/a, twin +12.2 %, in-state h 5.4); BASUSDT 2026-07-02 (38 fills, -46.3 %, share n/a, twin +0.0 %, in-state h 12.9); 龙虾USDT 2026-09-22 (21 fills, -50.9 %, share n/a, twin +5.9 %, in-state h 6.1); IDOLUSDT 2026-11-02 (64 fills, -73.3 %, share n/a, twin -9.5 %, in-state h 10.4)
  - best 5 dates (n/a of the sum): 2026-07-18 +145.6, 2026-08-22 +66.4, 2026-08-07 +30.7, 2026-06-14 +27.9, 2026-09-30 +25.8; best 5 coins (n/a): AKEUSDT +148.2, CHRUSDT +45.5, VELVETUSDT +35.0, JCTUSDT +33.0, BANKUSDT +30.2
- range >= 10 % · k 4 · sell over: 4617 fills, sum +319.3 % of one limit, 722 coin-days, 160 dates, 300 coins
  - best 5 coin-days: USUSDT 2026-08-22 (45 fills, +71.2 %, share 22%, twin +69.0 %, in-state h 2.1); AKEUSDT 2026-07-18 (85 fills, +62.6 %, share 20%, twin -107.8 %, in-state h 14.5); HUSDT 2026-08-22 (8 fills, +40.4 %, share 13%, twin -2.2 %, in-state h 1.3); HUSDT 2026-06-11 (45 fills, +35.0 %, share 11%, twin -49.3 %, in-state h 12.3); HUSDT 2026-06-09 (56 fills, +29.0 %, share 9%, twin +8.2 %, in-state h 20.9)
  - worst 5 coin-days: FLOCKUSDT 2026-09-08 (20 fills, -28.7 %, share -9%, twin -6.4 %, in-state h 3.3); ESPORTSUSDT 2026-06-09 (27 fills, -29.5 %, share -9%, twin +13.6 %, in-state h 12.6); QNTUSDT 2026-09-26 (16 fills, -33.0 %, share -10%, twin -2.8 %, in-state h 1.8); MAGMAUSDT 2026-10-24 (31 fills, -50.4 %, share -16%, twin -13.1 %, in-state h 8.1); BULLAUSDT 2026-09-16 (61 fills, -81.7 %, share -26%, twin -17.7 %, in-state h 13.6)
  - best 5 dates (107% of the sum): 2026-08-22 +167.9, 2026-07-18 +68.6, 2026-07-23 +42.2, 2026-09-01 +34.3, 2026-06-03 +29.1; best 5 coins (96%): HUSDT +114.6, AKEUSDT +67.8, USUSDT +61.9, 龙虾USDT +37.0, BLESSUSDT +25.7
- range >= 10 % · k 8 · buy under: 1256 fills, sum +530.3 % of one limit, 442 coin-days, 152 dates, 211 coins
  - best 5 coin-days: AKEUSDT 2026-07-18 (82 fills, +254.7 %, share 48%, twin +247.8 %, in-state h 14.5); USUSDT 2026-08-22 (25 fills, +97.1 %, share 18%, twin -35.7 %, in-state h 2.1); BRUSDT 2026-10-19 (16 fills, +23.8 %, share 4%, twin +3.7 %, in-state h 5.6); SIRENUSDT 2026-06-14 (18 fills, +21.7 %, share 4%, twin +10.7 %, in-state h 16.9); BTRUSDT 2026-10-22 (6 fills, +20.9 %, share 4%, twin -2.6 %, in-state h 3.0)
  - worst 5 coin-days: BTRUSDT 2026-09-10 (4 fills, -17.9 %, share -3%, twin +4.3 %, in-state h 5.1); ARIAUSDT 2026-10-26 (3 fills, -18.2 %, share -3%, twin +3.4 %, in-state h 5.2); SIRENUSDT 2026-06-09 (2 fills, -20.0 %, share -4%, twin -11.4 %, in-state h 4.7); FOLKSUSDT 2026-09-23 (10 fills, -34.5 %, share -7%, twin +1.4 %, in-state h 4.6); MAGMAUSDT 2026-10-24 (2 fills, -37.6 %, share -7%, twin +2.3 %, in-state h 8.1)
  - best 5 dates (95% of the sum): 2026-07-18 +252.1, 2026-08-22 +157.1, 2026-06-14 +35.8, 2026-08-10 +34.5, 2026-10-22 +22.7; best 5 coins (85%): AKEUSDT +256.3, USUSDT +119.7, BRUSDT +26.8, VELVETUSDT +25.8, LABUSDT +20.6
- range >= 10 % · k 8 · sell over: 958 fills, sum +228.7 % of one limit, 356 coin-days, 146 dates, 178 coins
  - best 5 coin-days: AKEUSDT 2026-07-18 (40 fills, +91.6 %, share 40%, twin -64.8 %, in-state h 14.5); USUSDT 2026-08-22 (11 fills, +33.0 %, share 14%, twin +16.5 %, in-state h 2.1); IDOLUSDT 2026-07-23 (4 fills, +26.1 %, share 11%, twin +8.0 %, in-state h 3.2); PLAYUSDT 2026-06-03 (14 fills, +25.3 %, share 11%, twin -5.0 %, in-state h 6.4); FFUSDT 2026-09-01 (11 fills, +22.0 %, share 10%, twin +4.4 %, in-state h 2.8)
  - worst 5 coin-days: ONEUSDT 2026-09-18 (9 fills, -21.5 %, share -9%, twin -17.3 %, in-state h 12.7); MUSDT 2026-07-01 (8 fills, -23.3 %, share -10%, twin -10.3 %, in-state h 9.6); TRUTHUSDT 2026-10-14 (5 fills, -32.8 %, share -14%, twin +1.6 %, in-state h 4.2); QNTUSDT 2026-09-26 (16 fills, -47.4 %, share -21%, twin -53.6 %, in-state h 1.8); MAGMAUSDT 2026-10-24 (11 fills, -51.0 %, share -22%, twin +3.5 %, in-state h 8.1)
  - best 5 dates (96% of the sum): 2026-07-18 +93.1, 2026-08-22 +40.1, 2026-07-23 +39.0, 2026-06-03 +25.3, 2026-09-01 +22.7; best 5 coins (89%): AKEUSDT +88.6, USUSDT +49.0, IDOLUSDT +23.7, FFUSDT +22.0, HUSDT +20.4
- range >= 10 % · k 16 · buy under: 254 fills, sum +356.6 % of one limit, 163 coin-days, 100 dates, 103 coins
  - best 5 coin-days: AKEUSDT 2026-07-18 (20 fills, +135.5 %, share 38%, twin +36.3 %, in-state h 14.5); USUSDT 2026-08-22 (13 fills, +98.4 %, share 28%, twin -23.6 %, in-state h 2.1); NOMUSDT 2026-08-22 (1 fills, +11.7 %, share 3%, twin -0.4 %, in-state h 1.1); STORJUSDT 2026-08-25 (2 fills, +9.7 %, share 3%, twin +0.1 %, in-state h 2.7); PARTIUSDT 2026-07-11 (2 fills, +9.6 %, share 3%, twin +3.8 %, in-state h 2.7)
  - worst 5 coin-days: BTWUSDT 2026-08-25 (1 fills, -12.6 %, share -4%, twin -2.1 %, in-state h 3.5); FOLKSUSDT 2026-09-23 (5 fills, -15.6 %, share -4%, twin -1.9 %, in-state h 4.6); JCTUSDT 2026-06-13 (1 fills, -16.6 %, share -5%, twin -2.8 %, in-state h 9.6); LIGHTUSDT 2026-10-25 (1 fills, -19.3 %, share -5%, twin -4.8 %, in-state h 8.2); MAGMAUSDT 2026-10-24 (2 fills, -35.7 %, share -10%, twin +4.7 %, in-state h 8.1)
  - best 5 dates (92% of the sum): 2026-08-22 +146.3, 2026-07-18 +135.5, 2026-10-07 +16.3, 2026-06-14 +15.3, 2026-10-26 +14.0; best 5 coins (87%): AKEUSDT +135.0, USUSDT +123.1, PARTIUSDT +20.3, HUSDT +18.8, SIRENUSDT +13.1
- range >= 10 % · k 16 · sell over: 166 fills, sum -18.6 % of one limit, 111 coin-days, 81 dates, 77 coins
  - best 5 coin-days: AKEUSDT 2026-07-18 (7 fills, +41.2 %, share n/a, twin -14.5 %, in-state h 14.5); ACXUSDT 2026-08-05 (1 fills, +9.0 %, share n/a, twin -0.8 %, in-state h 2.6); GRIFFAINUSDT 2026-10-07 (2 fills, +7.3 %, share n/a, twin -8.5 %, in-state h 6.0); SYNUSDT 2026-07-06 (1 fills, +6.9 %, share n/a, twin +3.1 %, in-state h 2.3); AGTUSDT 2026-09-30 (5 fills, +6.1 %, share n/a, twin +0.1 %, in-state h 3.1)
  - worst 5 coin-days: ZEREBROUSDT 2026-10-15 (2 fills, -10.2 %, share n/a, twin +6.2 %, in-state h 9.9); STGUSDT 2026-06-08 (1 fills, -12.1 %, share n/a, twin +0.3 %, in-state h 2.0); ESPORTSUSDT 2026-07-30 (1 fills, -13.6 %, share n/a, twin +1.0 %, in-state h 2.5); TRUTHUSDT 2026-10-14 (2 fills, -17.5 %, share n/a, twin +2.0 %, in-state h 4.2); MAGMAUSDT 2026-10-24 (6 fills, -33.7 %, share n/a, twin +3.7 %, in-state h 8.1)
  - best 5 dates (n/a of the sum): 2026-07-18 +41.2, 2026-08-05 +9.0, 2026-10-07 +7.3, 2026-06-23 +7.0, 2026-07-06 +6.9; best 5 coins (n/a): AKEUSDT +38.6, AGTUSDT +10.3, ACXUSDT +9.0, GRIFFAINUSDT +7.4, SYNUSDT +6.9
- range >= 30 % · k 4 · buy under: 415 fills, sum +163.7 % of one limit, 119 coin-days, 79 dates, 91 coins
  - best 5 coin-days: CHRUSDT 2026-09-22 (27 fills, +48.5 %, share 30%, twin -22.4 %, in-state h 2.2); HUSDT 2026-06-09 (19 fills, +28.9 %, share 18%, twin +4.4 %, in-state h 20.9); BANKUSDT 2026-07-22 (3 fills, +13.7 %, share 8%, twin +11.2 %, in-state h 14.8); MAGMAUSDT 2026-10-24 (9 fills, +13.6 %, share 8%, twin +11.5 %, in-state h 8.1); FORMUSDT 2026-09-21 (5 fills, +12.5 %, share 8%, twin +1.6 %, in-state h 2.1)
  - worst 5 coin-days: MUSDT 2026-07-01 (6 fills, -12.1 %, share -7%, twin +3.3 %, in-state h 9.6); IDOLUSDT 2026-11-02 (3 fills, -12.3 %, share -8%, twin +3.1 %, in-state h 10.4); CAPUSDT 2026-09-19 (4 fills, -12.9 %, share -8%, twin +6.1 %, in-state h 4.5); HFTUSDT 2026-08-04 (2 fills, -15.1 %, share -9%, twin +1.6 %, in-state h 5.4); BLUAIUSDT 2026-06-06 (4 fills, -19.3 %, share -12%, twin +6.8 %, in-state h 10.4)
  - best 5 dates (83% of the sum): 2026-09-22 +52.0, 2026-06-09 +30.7, 2026-08-22 +23.8, 2026-07-23 +14.6, 2026-07-27 +14.3; best 5 coins (78%): CHRUSDT +48.5, HUSDT +35.5, JCTUSDT +16.6, BANKUSDT +13.7, BTRUSDT +13.5
- range >= 30 % · k 4 · sell over: 356 fills, sum +100.0 % of one limit, 111 coin-days, 74 dates, 86 coins
  - best 5 coin-days: HUSDT 2026-08-22 (8 fills, +40.4 %, share 40%, twin -2.2 %, in-state h 1.3); IDOLUSDT 2026-07-23 (12 fills, +13.3 %, share 13%, twin +17.1 %, in-state h 3.2); NOMUSDT 2026-08-22 (2 fills, +13.1 %, share 13%, twin +0.0 %, in-state h 1.1); CHRUSDT 2026-09-22 (7 fills, +12.3 %, share 12%, twin +12.4 %, in-state h 2.2); HUSDT 2026-06-09 (20 fills, +10.2 %, share 10%, twin +12.0 %, in-state h 20.9)
  - worst 5 coin-days: HUSDT 2026-06-25 (1 fills, -12.7 %, share -13%, twin +2.6 %, in-state h 15.5); LABUSDT 2026-07-09 (4 fills, -17.8 %, share -18%, twin +2.8 %, in-state h 14.5); ONEUSDT 2026-09-18 (3 fills, -19.1 %, share -19%, twin -2.8 %, in-state h 12.7); MUSDT 2026-07-01 (3 fills, -21.5 %, share -21%, twin -1.4 %, in-state h 9.6); BULLAUSDT 2026-09-16 (27 fills, -41.6 %, share -42%, twin -10.8 %, in-state h 13.6)
  - best 5 dates (122% of the sum): 2026-08-22 +59.8, 2026-07-23 +19.7, 2026-09-22 +17.6, 2026-06-28 +14.0, 2026-10-08 +10.7; best 5 coins (98%): HUSDT +37.9, IDOLUSDT +17.9, NOMUSDT +14.7, ONUSDT +14.3, PLAYUSDT +13.1
- range >= 30 % · k 8 · buy under: 92 fills, sum +135.6 % of one limit, 55 coin-days, 44 dates, 47 coins
  - best 5 coin-days: 4USDT 2026-08-22 (1 fills, +17.6 %, share 13%, twin -0.5 %, in-state h 1.4); VELVETUSDT 2026-08-14 (1 fills, +15.9 %, share 12%, twin +1.9 %, in-state h 10.3); ONEUSDT 2026-09-18 (3 fills, +13.0 %, share 10%, twin -12.1 %, in-state h 12.7); HUSDT 2026-06-09 (7 fills, +12.6 %, share 9%, twin +29.1 %, in-state h 20.9); SKYAIUSDT 2026-07-09 (2 fills, +9.0 %, share 7%, twin -1.1 %, in-state h 5.4)
  - worst 5 coin-days: RLCUSDT 2026-10-08 (1 fills, -3.8 %, share -3%, twin -0.4 %, in-state h 5.6); BULLAUSDT 2026-09-16 (9 fills, -4.1 %, share -3%, twin -27.2 %, in-state h 13.6); IDOLUSDT 2026-11-02 (2 fills, -5.3 %, share -4%, twin +4.1 %, in-state h 10.4); SOPHUSDT 2026-10-31 (1 fills, -6.5 %, share -5%, twin -2.1 %, in-state h 1.8); SIRENUSDT 2026-06-09 (1 fills, -11.2 %, share -8%, twin -13.2 %, in-state h 4.7)
  - best 5 dates (62% of the sum): 2026-08-22 +33.8, 2026-08-14 +15.9, 2026-07-09 +13.6, 2026-09-18 +13.2, 2026-09-19 +7.8; best 5 coins (53%): 4USDT +17.6, HUSDT +16.8, VELVETUSDT +15.9, ONEUSDT +13.0, SKYAIUSDT +9.0
- range >= 30 % · k 8 · sell over: 71 fills, sum +25.4 % of one limit, 48 coin-days, 41 dates, 42 coins
  - best 5 coin-days: IDOLUSDT 2026-07-23 (3 fills, +16.8 %, share 66%, twin +2.4 %, in-state h 3.2); BULLAUSDT 2026-09-16 (6 fills, +8.7 %, share 34%, twin -2.4 %, in-state h 13.6); BTWUSDT 2026-08-25 (1 fills, +7.7 %, share 30%, twin -1.1 %, in-state h 3.5); DEXEUSDT 2026-07-23 (1 fills, +6.8 %, share 27%, twin +0.8 %, in-state h 11.3); USUSDT 2026-10-02 (2 fills, +4.9 %, share 19%, twin -1.9 %, in-state h 9.6)
  - worst 5 coin-days: ARCUSDT 2026-10-14 (1 fills, -7.9 %, share -31%, twin -2.0 %, in-state h 4.6); MUSDT 2026-07-01 (1 fills, -11.5 %, share -45%, twin -2.0 %, in-state h 9.6); MAGMAUSDT 2026-10-24 (4 fills, -13.1 %, share -52%, twin -1.6 %, in-state h 8.1); BSBUSDT 2026-06-19 (1 fills, -13.4 %, share -53%, twin -3.5 %, in-state h 7.6); ONEUSDT 2026-09-18 (2 fills, -14.1 %, share -55%, twin -19.5 %, in-state h 12.7)
  - best 5 dates (198% of the sum): 2026-07-23 +23.6, 2026-09-16 +8.7, 2026-08-25 +7.7, 2026-06-28 +5.5, 2026-06-09 +5.0; best 5 coins (210%): IDOLUSDT +20.0, BTWUSDT +9.8, BULLAUSDT +8.7, EVAAUSDT +7.9, DEXEUSDT +6.8
- range >= 30 % · k 16 · buy under: 11 fills, sum +26.8 % of one limit, 8 coin-days, 7 dates, 8 coins
  - best 5 coin-days: HUSDT 2026-08-22 (1 fills, +8.8 %, share 33%, twin +0.1 %, in-state h 1.3); USUSDT 2026-07-27 (2 fills, +5.2 %, share 19%, twin +0.3 %, in-state h 1.4); BTWUSDT 2026-09-28 (2 fills, +5.1 %, share 19%, twin -6.7 %, in-state h 5.3); ESPORTSUSDT 2026-07-30 (1 fills, +4.0 %, share 15%, twin -0.4 %, in-state h 2.5); ONEUSDT 2026-09-18 (1 fills, +4.0 %, share 15%, twin +4.0 %, in-state h 12.7)
  - worst 5 coin-days: ESPORTSUSDT 2026-07-30 (1 fills, +4.0 %, share 15%, twin -0.4 %, in-state h 2.5); ONEUSDT 2026-09-18 (1 fills, +4.0 %, share 15%, twin +4.0 %, in-state h 12.7); 币安人生USDT 2026-08-22 (1 fills, +3.6 %, share 13%, twin -2.9 %, in-state h 1.2); KOMAUSDT 2026-08-02 (1 fills, +1.6 %, share 6%, twin -0.9 %, in-state h 8.9); BULLAUSDT 2026-09-16 (2 fills, -5.5 %, share -21%, twin +6.5 %, in-state h 13.6)
  - best 5 dates (115% of the sum): 2026-08-22 +12.4, 2026-07-27 +5.2, 2026-09-28 +5.1, 2026-07-30 +4.0, 2026-09-18 +4.0; best 5 coins (101%): HUSDT +8.8, USUSDT +5.2, BTWUSDT +5.1, ESPORTSUSDT +4.0, ONEUSDT +4.0
- range >= 30 % · k 16 · sell over: 11 fills, sum -11.1 % of one limit, 9 coin-days, 9 dates, 9 coins
  - best 5 coin-days: BULLAUSDT 2026-09-16 (2 fills, +15.1 %, share n/a, twin +0.9 %, in-state h 13.6); GRIFFAINUSDT 2026-10-07 (1 fills, +2.4 %, share n/a, twin -10.5 %, in-state h 6.0); XPINUSDT 2026-08-17 (1 fills, +1.7 %, share n/a, twin +3.7 %, in-state h 4.1); LABUSDT 2026-07-09 (1 fills, +1.3 %, share n/a, twin -2.4 %, in-state h 14.5); HUSDT 2026-06-09 (1 fills, -1.8 %, share n/a, twin -1.9 %, in-state h 20.9)
  - worst 5 coin-days: HUSDT 2026-06-09 (1 fills, -1.8 %, share n/a, twin -1.9 %, in-state h 20.9); MUSDT 2026-07-01 (1 fills, -4.6 %, share n/a, twin -1.4 %, in-state h 9.6); MANTAUSDT 2026-06-28 (1 fills, -7.3 %, share n/a, twin -0.0 %, in-state h 4.2); ONEUSDT 2026-09-18 (1 fills, -7.4 %, share n/a, twin -5.7 %, in-state h 12.7); MAGMAUSDT 2026-10-24 (2 fills, -10.5 %, share n/a, twin +0.2 %, in-state h 8.1)
  - best 5 dates (n/a of the sum): 2026-09-16 +15.1, 2026-10-07 +2.4, 2026-08-17 +1.7, 2026-07-09 +1.3, 2026-06-09 -1.8; best 5 coins (n/a): BULLAUSDT +15.1, GRIFFAINUSDT +2.4, XPINUSDT +1.7, LABUSDT +1.3, HUSDT -1.8

## 5. Money at a size, L 4 ms (модель: no queue, no impact, capacity = the notional printed in the sweep). Line A: size = min(X, capA), the exit always completes; line B: size = min(X, capA, capX) for wins, losses in full. $ per fill at a limit of X $; per 1 000 $ of the limit = $ per fill × 1 000 / X (equal at X = 1 000). Months > 0 on line B at 1 000 $ in the last column.

| cut | fills | tiny size: % per fill | tiny size: $ per 1 000 $ | A at 500 $ | A at 1 000 $ | B at 500 $ | B at 1 000 $ | B at 1 000 $, months > 0 | A at 1 000 $, months > 0 |
|---|---|---|---|---|---|---|---|---|---|
| un-picked · range >= 10 % · k 4 · buy under | 4978 | -0.032 % | -0.32 $ | -0.25 $ | -0.63 $ | -1.07 $ | -2.73 $ | 0 of 6 | 1 of 6 |
| un-picked · range >= 10 % · k 4 · sell over | 4617 | +0.069 % | +0.69 $ | +0.26 $ | +0.39 $ | -0.50 $ | -1.52 $ | 0 of 6 | 4 of 6 |
| un-picked · range >= 10 % · k 8 · buy under | 1256 | +0.422 % | +4.22 $ | +1.54 $ | +2.72 $ | +0.12 $ | -0.73 $ | 2 of 6 | 5 of 6 |
| un-picked · range >= 10 % · k 8 · sell over | 958 | +0.239 % | +2.39 $ | +1.07 $ | +1.89 $ | +0.16 $ | -0.57 $ | 3 of 6 | 5 of 6 |
| un-picked · range >= 10 % · k 16 · buy under | 254 | +1.404 % | +14.04 $ | +4.93 $ | +7.98 $ | +1.96 $ | +2.27 $ | 4 of 6 | 5 of 6 |
| un-picked · range >= 10 % · k 16 · sell over | 166 | -0.112 % | -1.12 $ | -0.11 $ | +0.47 $ | -1.03 $ | -1.95 $ | 3 of 6 | 4 of 6 |
| un-picked · range >= 30 % · k 4 · buy under | 415 | +0.395 % | +3.95 $ | +1.51 $ | +2.37 $ | +0.22 $ | -0.84 $ | 1 of 6 | 4 of 6 |
| un-picked · range >= 30 % · k 4 · sell over | 356 | +0.281 % | +2.81 $ | +1.11 $ | +1.74 $ | -0.18 $ | -1.51 $ | 3 of 6 | 4 of 6 |
| un-picked · range >= 30 % · k 8 · buy under | 92 | +1.474 % | +14.74 $ | +7.03 $ | +13.29 $ | +5.14 $ | +8.37 $ | 5 of 6 | 5 of 6 |
| un-picked · range >= 30 % · k 8 · sell over | 71 | +0.358 % | +3.58 $ | +1.68 $ | +2.63 $ | -0.01 $ | -1.28 $ | 3 of 6 | 4 of 6 |
| un-picked · range >= 30 % · k 16 · buy under | 11 | +2.435 % | +24.35 $ | +9.74 $ | +17.76 $ | +5.39 $ | +7.80 $ | 2 of 6 | 3 of 6 |
| un-picked · range >= 30 % · k 16 · sell over | 11 | -1.005 % | -10.05 $ | -3.15 $ | -3.65 $ | -4.45 $ | -5.68 $ | 3 of 6 | 3 of 6 |
| un-picked · range 3-10 % · k 4 · buy under | 20478 | -0.091 % | -0.91 $ | -0.41 $ | -0.81 $ | -0.92 $ | -2.06 $ | 0 of 6 | 0 of 6 |
| un-picked · range 3-10 % · k 4 · sell over | 19652 | -0.075 % | -0.75 $ | -0.34 $ | -0.70 $ | -0.84 $ | -1.88 $ | 0 of 6 | 1 of 6 |
| un-picked · range 3-10 % · k 8 · buy under | 4641 | -0.154 % | -1.54 $ | -0.63 $ | -1.21 $ | -1.25 $ | -2.80 $ | 0 of 6 | 0 of 6 |
| un-picked · range 3-10 % · k 8 · sell over | 4221 | -0.016 % | -0.16 $ | -0.14 $ | -0.39 $ | -0.75 $ | -1.91 $ | 0 of 6 | 2 of 6 |
| un-picked · range 3-10 % · k 16 · buy under | 1073 | +0.015 % | +0.15 $ | +0.18 $ | +0.24 $ | -0.40 $ | -1.44 $ | 2 of 6 | 3 of 6 |
| un-picked · range 3-10 % · k 16 · sell over | 746 | +0.007 % | +0.07 $ | -0.10 $ | -0.40 $ | -0.75 $ | -1.94 $ | 2 of 6 | 4 of 6 |
| day-picked · range >= 10 % · k 4 · buy under | 4260 | +0.198 % | +1.98 $ | +0.78 $ | +1.35 $ | -0.05 $ | -1.00 $ | 0 of 6 | 6 of 6 |
| day-picked · range >= 10 % · k 4 · sell over | 4234 | -0.359 % | -3.59 $ | -1.50 $ | -2.67 $ | -2.25 $ | -4.79 $ | 0 of 6 | 0 of 6 |
| day-picked · range >= 10 % · k 8 · buy under | 908 | +0.637 % | +6.37 $ | +2.88 $ | +5.50 $ | +1.73 $ | +2.21 $ | 4 of 6 | 5 of 6 |
| day-picked · range >= 10 % · k 8 · sell over | 1115 | -0.830 % | -8.30 $ | -3.02 $ | -5.20 $ | -3.93 $ | -7.96 $ | 0 of 6 | 1 of 6 |
| day-picked · range >= 10 % · k 16 · buy under | 109 | +0.814 % | +8.14 $ | +3.60 $ | +6.35 $ | +2.08 $ | +2.66 $ | 4 of 6 | 4 of 6 |
| day-picked · range >= 10 % · k 16 · sell over | 263 | +0.843 % | +8.43 $ | +3.88 $ | +7.31 $ | +3.40 $ | +5.08 $ | 4 of 6 | 4 of 6 |
| day-picked · range >= 30 % · k 4 · buy under | 790 | +0.338 % | +3.38 $ | +1.09 $ | +1.68 $ | +0.03 $ | -1.53 $ | 2 of 6 | 4 of 6 |
| day-picked · range >= 30 % · k 4 · sell over | 702 | -0.582 % | -5.82 $ | -2.77 $ | -5.40 $ | -3.94 $ | -8.61 $ | 1 of 6 | 1 of 6 |
| day-picked · range >= 30 % · k 8 · buy under | 200 | +1.770 % | +17.70 $ | +7.43 $ | +13.88 $ | +5.26 $ | +8.70 $ | 4 of 6 | 5 of 6 |
| day-picked · range >= 30 % · k 8 · sell over | 197 | -0.906 % | -9.06 $ | -3.70 $ | -6.50 $ | -5.07 $ | -10.38 $ | 2 of 6 | 2 of 6 |
| day-picked · range >= 30 % · k 16 · buy under | 21 | +3.937 % | +39.37 $ | +13.29 $ | +22.67 $ | +9.67 $ | +13.60 $ | 4 of 6 | 4 of 6 |
| day-picked · range >= 30 % · k 16 · sell over | 50 | +3.537 % | +35.37 $ | +16.00 $ | +30.47 $ | +14.97 $ | +23.32 $ | 4 of 6 | 4 of 6 |
| day-picked · range 3-10 % · k 4 · buy under | 3711 | +0.014 % | +0.14 $ | +0.05 $ | +0.01 $ | -0.43 $ | -1.30 $ | 0 of 6 | 3 of 6 |
| day-picked · range 3-10 % · k 4 · sell over | 3963 | -0.112 % | -1.12 $ | -0.55 $ | -1.11 $ | -1.01 $ | -2.34 $ | 0 of 6 | 1 of 6 |
| day-picked · range 3-10 % · k 8 · buy under | 743 | +0.116 % | +1.16 $ | +0.46 $ | +0.79 $ | -0.08 $ | -0.82 $ | 1 of 6 | 3 of 6 |
| day-picked · range 3-10 % · k 8 · sell over | 887 | -0.050 % | -0.50 $ | -0.22 $ | -0.58 $ | -0.71 $ | -1.96 $ | 0 of 6 | 2 of 6 |
| day-picked · range 3-10 % · k 16 · buy under | 98 | +0.063 % | +0.63 $ | +1.33 $ | +3.64 $ | +0.96 $ | +2.28 $ | 4 of 6 | 5 of 6 |
| day-picked · range 3-10 % · k 16 · sell over | 139 | +0.513 % | +5.13 $ | +2.18 $ | +3.86 $ | +1.63 $ | +2.06 $ | 4 of 6 | 4 of 6 |

## 6. The time-shift twin by state (the same fills replayed 3 600 s away, same distance and exits; the shift leaves the state, so it is the exit machinery's null, not an in-state twin), L 4 ms

| cut | fills | with a twin | real net / fill | twin net / fill | real − twin |
|---|---|---|---|---|---|
| un-picked · range >= 10 % · k 4 · buy under | 4978 | 4978 | -0.032 % | -0.015 % | -0.017 % |
| un-picked · range 10-30 % · k 4 · buy under | 4563 | 4563 | -0.071 % | -0.005 % | -0.066 % |
| un-picked · range >= 30 % · k 4 · buy under | 415 | 415 | +0.395 % | -0.131 % | +0.525 % |
| un-picked · range 3-10 % · k 4 · buy under | 20478 | 20478 | -0.091 % | -0.048 % | -0.043 % |
| un-picked · range < 3 % · k 4 · buy under | 24366 | 24330 | -0.079 % | -0.050 % | -0.029 % |
| un-picked · range >= 10 % · k 4 · sell over | 4617 | 4617 | +0.069 % | -0.063 % | +0.132 % |
| un-picked · range 10-30 % · k 4 · sell over | 4261 | 4261 | +0.051 % | -0.075 % | +0.127 % |
| un-picked · range >= 30 % · k 4 · sell over | 356 | 356 | +0.281 % | +0.086 % | +0.195 % |
| un-picked · range 3-10 % · k 4 · sell over | 19652 | 19648 | -0.075 % | -0.031 % | -0.043 % |
| un-picked · range < 3 % · k 4 · sell over | 24539 | 24497 | -0.104 % | -0.061 % | -0.043 % |
| un-picked · range >= 10 % · k 8 · buy under | 1256 | 1256 | +0.422 % | +0.204 % | +0.218 % |
| un-picked · range 10-30 % · k 8 · buy under | 1164 | 1164 | +0.339 % | +0.249 % | +0.090 % |
| un-picked · range >= 30 % · k 8 · buy under | 92 | 92 | +1.474 % | -0.365 % | +1.839 % |
| un-picked · range 3-10 % · k 8 · buy under | 4641 | 4641 | -0.154 % | -0.018 % | -0.135 % |
| un-picked · range < 3 % · k 8 · buy under | 5314 | 5305 | -0.088 % | -0.038 % | -0.050 % |
| un-picked · range >= 10 % · k 8 · sell over | 958 | 958 | +0.239 % | -0.208 % | +0.446 % |
| un-picked · range 10-30 % · k 8 · sell over | 887 | 887 | +0.229 % | -0.160 % | +0.390 % |
| un-picked · range >= 30 % · k 8 · sell over | 71 | 71 | +0.358 % | -0.797 % | +1.155 % |
| un-picked · range 3-10 % · k 8 · sell over | 4221 | 4220 | -0.016 % | -0.049 % | +0.033 % |
| un-picked · range < 3 % · k 8 · sell over | 5221 | 5215 | -0.177 % | -0.094 % | -0.083 % |
| un-picked · range >= 10 % · k 16 · buy under | 254 | 254 | +1.404 % | +0.327 % | +1.077 % |
| un-picked · range 10-30 % · k 16 · buy under | 243 | 243 | +1.357 % | +0.342 % | +1.016 % |
| un-picked · range >= 30 % · k 16 · buy under | 11 | 11 | +2.435 % | -0.005 % | +2.440 % |
| un-picked · range 3-10 % · k 16 · buy under | 1073 | 1073 | +0.015 % | +0.117 % | -0.102 % |
| un-picked · range < 3 % · k 16 · buy under | 902 | 902 | -0.154 % | -0.075 % | -0.079 % |
| un-picked · range >= 10 % · k 16 · sell over | 166 | 166 | -0.112 % | -0.092 % | -0.020 % |
| un-picked · range 10-30 % · k 16 · sell over | 155 | 155 | -0.049 % | +0.011 % | -0.060 % |
| un-picked · range >= 30 % · k 16 · sell over | 11 | 11 | -1.005 % | -1.544 % | +0.539 % |
| un-picked · range 3-10 % · k 16 · sell over | 746 | 746 | +0.007 % | -0.026 % | +0.034 % |
| un-picked · range < 3 % · k 16 · sell over | 1002 | 1001 | -0.437 % | -0.121 % | -0.316 % |
| day-picked · range >= 10 % · k 4 · buy under | 4260 | 4260 | +0.198 % | -0.047 % | +0.244 % |
| day-picked · range 10-30 % · k 4 · buy under | 3470 | 3470 | +0.166 % | +0.027 % | +0.139 % |
| day-picked · range >= 30 % · k 4 · buy under | 790 | 790 | +0.338 % | -0.368 % | +0.707 % |
| day-picked · range 3-10 % · k 4 · buy under | 3711 | 3711 | +0.014 % | +0.016 % | -0.002 % |
| day-picked · range < 3 % · k 4 · buy under | 1544 | 1536 | -0.070 % | -0.072 % | +0.002 % |
| day-picked · range >= 10 % · k 4 · sell over | 4234 | 4234 | -0.359 % | -0.205 % | -0.154 % |
| day-picked · range 10-30 % · k 4 · sell over | 3532 | 3532 | -0.315 % | -0.176 % | -0.139 % |
| day-picked · range >= 30 % · k 4 · sell over | 702 | 702 | -0.582 % | -0.351 % | -0.231 % |
| day-picked · range 3-10 % · k 4 · sell over | 3963 | 3962 | -0.112 % | -0.163 % | +0.051 % |
| day-picked · range < 3 % · k 4 · sell over | 1401 | 1397 | -0.218 % | -0.081 % | -0.138 % |
| day-picked · range >= 10 % · k 8 · buy under | 908 | 908 | +0.637 % | -0.171 % | +0.809 % |
| day-picked · range 10-30 % · k 8 · buy under | 708 | 708 | +0.317 % | +0.047 % | +0.270 % |
| day-picked · range >= 30 % · k 8 · buy under | 200 | 200 | +1.770 % | -0.945 % | +2.715 % |
| day-picked · range 3-10 % · k 8 · buy under | 743 | 743 | +0.116 % | +0.069 % | +0.046 % |
| day-picked · range < 3 % · k 8 · buy under | 319 | 319 | -0.057 % | +0.005 % | -0.062 % |
| day-picked · range >= 10 % · k 8 · sell over | 1115 | 1115 | -0.830 % | -0.313 % | -0.517 % |
| day-picked · range 10-30 % · k 8 · sell over | 918 | 918 | -0.814 % | -0.229 % | -0.585 % |
| day-picked · range >= 30 % · k 8 · sell over | 197 | 197 | -0.906 % | -0.704 % | -0.202 % |
| day-picked · range 3-10 % · k 8 · sell over | 887 | 887 | -0.050 % | -0.279 % | +0.229 % |
| day-picked · range < 3 % · k 8 · sell over | 289 | 288 | -0.671 % | -0.276 % | -0.395 % |
| day-picked · range >= 10 % · k 16 · buy under | 109 | 109 | +0.814 % | +0.567 % | +0.248 % |
| day-picked · range 10-30 % · k 16 · buy under | 88 | 88 | +0.069 % | +0.024 % | +0.046 % |
| day-picked · range >= 30 % · k 16 · buy under | 21 | 21 | +3.937 % | +2.842 % | +1.095 % |
| day-picked · range 3-10 % · k 16 · buy under | 98 | 98 | +0.063 % | -0.025 % | +0.088 % |
| day-picked · range < 3 % · k 16 · buy under | 52 | 52 | +0.088 % | +0.008 % | +0.080 % |
| day-picked · range >= 10 % · k 16 · sell over | 263 | 263 | +0.843 % | +0.570 % | +0.273 % |
| day-picked · range 10-30 % · k 16 · sell over | 213 | 213 | +0.210 % | +0.305 % | -0.095 % |
| day-picked · range >= 30 % · k 16 · sell over | 50 | 50 | +3.537 % | +1.699 % | +1.838 % |
| day-picked · range 3-10 % · k 16 · sell over | 139 | 139 | +0.513 % | -0.372 % | +0.885 % |
| day-picked · range < 3 % · k 16 · sell over | 56 | 56 | -2.552 % | -1.136 % | -1.416 % |

## 7. The state known IN ADVANCE: the same in-state fills by the trailing 60-min range 60 s / 600 s BEFORE the fill's bin (the tag without the fall that fills us), L 4 ms. Rows: tag at the fill >= 10 % AND the lagged tag >= 10 % (the state was already there) · tag at the fill >= 10 % with the lagged tag < 10 % (the fall made the state) · lagged tag >= 10 % whatever the tag at the fill

| cut | fills | wins n × net | small n × net | big losses n × net | net / fill (% of the limit) | $ per 1 000 $ limit, tiny size | worst fill | positive coin-days | months > 0 |
|---|---|---|---|---|---|---|---|---|---|
| un-picked · lag 60 s ≥ 10 % and tag ≥ 10 % · k 4 · buy under | 4871 | 3239 × +1.21 % | 652 × -0.38 % | 980 × -3.94 % | -0.039 % | -0.39 $ | -28.4 % | 431 of 747 | 2 of 6 |
| un-picked · lag 60 s < 10 % or n/a, tag ≥ 10 % · k 4 · buy under | 107 | 82 × +1.26 % | 9 × -0.23 % | 16 × -4.43 % | +0.282 % | +2.82 $ | -16.8 % | 58 of 79 | 4 of 6 |
| un-picked · lag 60 s ≥ 10 % (any tag at the fill) · k 4 · buy under | 4950 | 3293 × +1.20 % | 659 × -0.38 % | 998 × -3.92 % | -0.040 % | -0.40 $ | -28.4 % | 434 of 752 | 2 of 6 |
| un-picked · lag 60 s ≥ 10 % and tag ≥ 10 % · k 4 · sell over | 4436 | 3027 × +1.19 % | 581 × -0.42 % | 828 × -3.74 % | +0.059 % | +0.59 $ | -27.8 % | 442 of 714 | 4 of 6 |
| un-picked · lag 60 s < 10 % or n/a, tag ≥ 10 % · k 4 · sell over | 181 | 133 × +1.46 % | 18 × -0.33 % | 30 × -4.35 % | +0.321 % | +3.21 $ | -16.7 % | 70 of 100 | 4 of 6 |
| un-picked · lag 60 s ≥ 10 % (any tag at the fill) · k 4 · sell over | 4530 | 3088 × +1.18 % | 598 × -0.42 % | 844 × -3.73 % | +0.056 % | +0.56 $ | -27.8 % | 440 of 718 | 4 of 6 |
| un-picked · lag 60 s ≥ 10 % and tag ≥ 10 % · k 8 · buy under | 1159 | 622 × +2.29 % | 366 × -0.23 % | 171 × -5.68 % | +0.320 % | +3.20 $ | -23.5 % | 269 of 423 | 3 of 6 |
| un-picked · lag 60 s < 10 % or n/a, tag ≥ 10 % · k 8 · buy under | 97 | 65 × +2.83 % | 28 × +0.08 % | 4 × -6.72 % | +1.645 % | +16.45 $ | -9.3 % | 42 of 60 | 5 of 6 |
| un-picked · lag 60 s ≥ 10 % (any tag at the fill) · k 8 · buy under | 1178 | 632 × +2.28 % | 373 × -0.22 % | 173 × -5.65 % | +0.324 % | +3.24 $ | -23.5 % | 273 of 429 | 3 of 6 |
| un-picked · lag 60 s ≥ 10 % and tag ≥ 10 % · k 8 · sell over | 872 | 475 × +2.16 % | 238 × -0.30 % | 159 × -4.91 % | +0.199 % | +1.99 $ | -21.5 % | 209 of 330 | 4 of 6 |
| un-picked · lag 60 s < 10 % or n/a, tag ≥ 10 % · k 8 · sell over | 86 | 53 × +2.41 % | 22 × -0.16 % | 11 × -6.30 % | +0.641 % | +6.41 $ | -16.5 % | 37 of 62 | 3 of 6 |
| un-picked · lag 60 s ≥ 10 % (any tag at the fill) · k 8 · sell over | 888 | 486 × +2.15 % | 241 × -0.30 % | 161 × -4.90 % | +0.206 % | +2.06 $ | -21.5 % | 210 of 332 | 3 of 6 |
| un-picked · lag 60 s ≥ 10 % and tag ≥ 10 % · k 16 · buy under | 194 | 86 × +3.97 % | 82 × +0.19 % | 26 × -7.73 % | +0.807 % | +8.07 $ | -19.3 % | 80 of 130 | 4 of 6 |
| un-picked · lag 60 s < 10 % or n/a, tag ≥ 10 % · k 16 · buy under | 60 | 32 × +5.36 % | 25 × +2.41 % | 3 × -10.58 % | +3.336 % | +33.36 $ | -16.6 % | 35 of 45 | 5 of 6 |
| un-picked · lag 60 s ≥ 10 % (any tag at the fill) · k 16 · buy under | 196 | 86 × +3.97 % | 83 × +0.18 % | 27 × -7.52 % | +0.781 % | +7.81 $ | -19.3 % | 80 of 131 | 4 of 6 |
| un-picked · lag 60 s ≥ 10 % and tag ≥ 10 % · k 16 · sell over | 133 | 50 × +3.82 % | 58 × -0.50 % | 25 × -5.56 % | +0.173 % | +1.73 $ | -18.7 % | 54 of 85 | 4 of 6 |
| un-picked · lag 60 s < 10 % or n/a, tag ≥ 10 % · k 16 · sell over | 33 | 8 × +3.50 % | 15 × +0.10 % | 10 × -7.11 % | -1.261 % | -12.61 $ | -13.6 % | 17 of 32 | 1 of 6 |
| un-picked · lag 60 s ≥ 10 % (any tag at the fill) · k 16 · sell over | 135 | 50 × +3.82 % | 59 × -0.48 % | 26 × -5.51 % | +0.141 % | +1.41 $ | -18.7 % | 55 of 87 | 4 of 6 |
| un-picked · lag 600 s ≥ 10 % and tag ≥ 10 % · k 4 · buy under | 4386 | 2935 × +1.21 % | 560 × -0.39 % | 891 × -4.01 % | -0.054 % | -0.54 $ | -28.4 % | 420 of 718 | 1 of 6 |
| un-picked · lag 600 s < 10 % or n/a, tag ≥ 10 % · k 4 · buy under | 592 | 386 × +1.22 % | 101 × -0.32 % | 105 × -3.44 % | +0.132 % | +1.32 $ | -16.8 % | 226 of 347 | 4 of 6 |
| un-picked · lag 600 s ≥ 10 % (any tag at the fill) · k 4 · buy under | 5142 | 3430 × +1.15 % | 669 × -0.37 % | 1043 × -3.81 % | -0.052 % | -0.52 $ | -28.4 % | 435 of 761 | 2 of 6 |
| un-picked · lag 600 s ≥ 10 % and tag ≥ 10 % · k 4 · sell over | 3978 | 2749 × +1.16 % | 499 × -0.38 % | 730 × -3.61 % | +0.088 % | +0.88 $ | -23.0 % | 434 of 678 | 5 of 6 |
| un-picked · lag 600 s < 10 % or n/a, tag ≥ 10 % · k 4 · sell over | 639 | 411 × +1.51 % | 100 × -0.61 % | 128 × -4.62 % | -0.047 % | -0.47 $ | -27.8 % | 222 of 349 | 4 of 6 |
| un-picked · lag 600 s ≥ 10 % (any tag at the fill) · k 4 · sell over | 4738 | 3263 × +1.10 % | 604 × -0.36 % | 871 × -3.41 % | +0.081 % | +0.81 $ | -23.0 % | 472 of 748 | 5 of 6 |
| un-picked · lag 600 s ≥ 10 % and tag ≥ 10 % · k 8 · buy under | 1050 | 565 × +2.33 % | 326 × -0.23 % | 159 × -5.72 % | +0.315 % | +3.15 $ | -23.5 % | 243 of 386 | 3 of 6 |
| un-picked · lag 600 s < 10 % or n/a, tag ≥ 10 % · k 8 · buy under | 206 | 122 × +2.41 % | 68 × -0.09 % | 16 × -5.57 % | +0.967 % | +9.67 $ | -9.3 % | 88 of 135 | 5 of 6 |
| un-picked · lag 600 s ≥ 10 % (any tag at the fill) · k 8 · buy under | 1204 | 642 × +2.23 % | 374 × -0.24 % | 188 × -5.39 % | +0.275 % | +2.75 $ | -23.5 % | 264 of 419 | 3 of 6 |
| un-picked · lag 600 s ≥ 10 % and tag ≥ 10 % · k 8 · sell over | 805 | 447 × +2.13 % | 224 × -0.28 % | 134 × -4.80 % | +0.303 % | +3.03 $ | -21.5 % | 200 of 316 | 4 of 6 |
| un-picked · lag 600 s < 10 % or n/a, tag ≥ 10 % · k 8 · sell over | 153 | 81 × +2.52 % | 36 × -0.34 % | 36 × -5.75 % | -0.101 % | -1.01 $ | -16.5 % | 64 of 104 | 2 of 6 |
| un-picked · lag 600 s ≥ 10 % (any tag at the fill) · k 8 · sell over | 947 | 528 × +2.02 % | 269 × -0.27 % | 150 × -4.65 % | +0.310 % | +3.10 $ | -21.5 % | 233 of 358 | 6 of 6 |
| un-picked · lag 600 s ≥ 10 % and tag ≥ 10 % · k 16 · buy under | 174 | 69 × +4.51 % | 79 × +0.09 % | 26 × -7.81 % | +0.662 % | +6.62 $ | -19.3 % | 65 of 116 | 4 of 6 |
| un-picked · lag 600 s < 10 % or n/a, tag ≥ 10 % · k 16 · buy under | 80 | 49 × +4.12 % | 28 × +2.47 % | 3 × -9.88 % | +3.017 % | +30.17 $ | -16.6 % | 46 of 56 | 6 of 6 |
| un-picked · lag 600 s ≥ 10 % (any tag at the fill) · k 16 · buy under | 201 | 80 × +4.17 % | 87 × +0.09 % | 34 × -6.55 % | +0.593 % | +5.93 $ | -19.3 % | 74 of 130 | 4 of 6 |
| un-picked · lag 600 s ≥ 10 % and tag ≥ 10 % · k 16 · sell over | 124 | 49 × +3.81 % | 49 × -0.05 % | 26 × -5.62 % | +0.308 % | +3.08 $ | -18.7 % | 52 of 81 | 4 of 6 |
| un-picked · lag 600 s < 10 % or n/a, tag ≥ 10 % · k 16 · sell over | 42 | 9 × +3.55 % | 24 × -1.04 % | 9 × -7.11 % | -1.354 % | -13.54 $ | -13.6 % | 20 of 37 | 1 of 6 |
| un-picked · lag 600 s ≥ 10 % (any tag at the fill) · k 16 · sell over | 135 | 54 × +3.74 % | 55 × +0.02 % | 26 × -5.62 % | +0.422 % | +4.22 $ | -18.7 % | 60 of 89 | 4 of 6 |

## 8. The continuation (reverse) on the same fills: taker entry WITH the move at the first print later than fill + 4 ms, taker exit at the first print through the centre or at the first print later than 600 s; taker fee 3.5 bps a side both ways. Mirror model = minus the limit's gross on the same entered fills minus 2 taker fees (entry at the level price, exit at the centre price).

| cut | limit fills | no trade (already through the centre at the entry print) | entered | centre exit n × net | time-out n × net | open at day end | net / fill (measured) | $ per 1 000 $ | worst | months > 0 | mirror model net / fill |
|---|---|---|---|---|---|---|---|---|---|---|---|
| range >= 10 % · k 4 · buy under (continuation = sell over with the move) | 4978 | 53 | 4925 | 3268 × -1.38 % | 1649 × +2.35 % | 8 | -0.130 % | -1.30 $ | -17.6 % | 0 of 6 | -0.057 % |
| range >= 10 % · k 4 · sell over (continuation = buy under with the move) | 4617 | 74 | 4543 | 3086 × -1.32 % | 1450 × +2.19 % | 7 | -0.198 % | -1.98 $ | -11.6 % | 0 of 6 | -0.149 % |
| range >= 10 % · k 8 · buy under (continuation = sell over with the move) | 1256 | 37 | 1219 | 650 × -2.55 % | 566 × +1.77 % | 3 | -0.531 % | -5.31 $ | -18.1 % | 0 of 6 | -0.448 % |
| range >= 10 % · k 8 · sell over (continuation = buy under with the move) | 958 | 23 | 935 | 505 × -2.17 % | 428 × +1.97 % | 2 | -0.272 % | -2.72 $ | -11.3 % | 1 of 6 | -0.289 % |
| range >= 10 % · k 16 · buy under (continuation = sell over with the move) | 254 | 8 | 246 | 110 × -4.42 % | 134 × +1.38 % | 2 | -1.216 % | -12.16 $ | -16.5 % | 1 of 6 | -1.349 % |
| range >= 10 % · k 16 · sell over (continuation = buy under with the move) | 166 | 0 | 166 | 58 × -3.57 % | 108 × +2.24 % | 0 | +0.211 % | +2.11 $ | -11.1 % | 2 of 6 | +0.001 % |
| range >= 30 % · k 4 · buy under (continuation = sell over with the move) | 415 | 2 | 413 | 286 × -2.27 % | 127 × +3.59 % | 0 | -0.469 % | -4.69 $ | -9.1 % | 1 of 6 | -0.498 % |
| range >= 30 % · k 4 · sell over (continuation = buy under with the move) | 356 | 12 | 344 | 239 × -2.13 % | 104 × +4.20 % | 1 | -0.209 % | -2.09 $ | -9.5 % | 2 of 6 | -0.302 % |
| range >= 30 % · k 8 · buy under (continuation = sell over with the move) | 92 | 1 | 91 | 55 × -3.85 % | 36 × +2.05 % | 0 | -1.517 % | -15.17 $ | -18.1 % | 1 of 6 | -1.584 % |
| range >= 30 % · k 8 · sell over (continuation = buy under with the move) | 71 | 1 | 70 | 40 × -3.43 % | 30 × +3.82 % | 0 | -0.325 % | -3.25 $ | -10.9 % | 1 of 6 | -0.427 % |
| range >= 30 % · k 16 · buy under (continuation = sell over with the move) | 11 | 0 | 11 | 6 × -3.70 % | 5 × +0.41 % | 0 | -1.834 % | -18.34 $ | -9.1 % | 0 of 6 | -2.542 % |
| range >= 30 % · k 16 · sell over (continuation = buy under with the move) | 11 | 0 | 11 | 2 × -7.32 % | 9 × +3.19 % | 0 | +1.281 % | +12.81 $ | -11.1 % | 3 of 6 | +0.890 % |
| range 10-30 % · k 4 · buy under (continuation = sell over with the move) | 4563 | 51 | 4512 | 2982 × -1.30 % | 1522 × +2.24 % | 8 | -0.099 % | -0.99 $ | -17.6 % | 1 of 6 | -0.017 % |
| range 10-30 % · k 4 · sell over (continuation = buy under with the move) | 4261 | 62 | 4199 | 2847 × -1.25 % | 1346 × +2.03 % | 6 | -0.197 % | -1.97 $ | -11.6 % | 0 of 6 | -0.137 % |
| range 10-30 % · k 8 · buy under (continuation = sell over with the move) | 1164 | 36 | 1128 | 595 × -2.43 % | 530 × +1.75 % | 3 | -0.451 % | -4.51 $ | -16.5 % | 1 of 6 | -0.356 % |
| range 10-30 % · k 8 · sell over (continuation = buy under with the move) | 887 | 22 | 865 | 465 × -2.06 % | 398 × +1.83 % | 2 | -0.267 % | -2.67 $ | -11.3 % | 2 of 6 | -0.278 % |
| range 10-30 % · k 16 · buy under (continuation = sell over with the move) | 243 | 8 | 235 | 104 × -4.46 % | 129 × +1.41 % | 2 | -1.187 % | -11.87 $ | -16.5 % | 1 of 6 | -1.294 % |
| range 10-30 % · k 16 · sell over (continuation = buy under with the move) | 155 | 0 | 155 | 56 × -3.43 % | 99 × +2.15 % | 0 | +0.135 % | +1.35 $ | -7.7 % | 2 of 6 | -0.063 % |
| range 3-10 % · k 4 · buy under (continuation = sell over with the move) | 20478 | 65 | 20413 | 13010 × -0.71 % | 7349 × +1.07 % | 54 | -0.063 % | -0.63 $ | -7.6 % | 0 of 6 | -0.011 % |
| range 3-10 % · k 4 · sell over (continuation = buy under with the move) | 19652 | 153 | 19499 | 12688 × -0.69 % | 6758 × +1.10 % | 53 | -0.066 % | -0.66 $ | -4.5 % | 0 of 6 | -0.025 % |
| range 3-10 % · k 8 · buy under (continuation = sell over with the move) | 4641 | 18 | 4623 | 2153 × -1.20 % | 2455 × +1.07 % | 15 | +0.009 % | +0.09 $ | -12.5 % | 4 of 6 | +0.050 % |
| range 3-10 % · k 8 · sell over (continuation = buy under with the move) | 4221 | 46 | 4175 | 2125 × -1.16 % | 2035 × +1.05 % | 15 | -0.080 % | -0.80 $ | -5.9 % | 0 of 6 | -0.078 % |
| range 3-10 % · k 16 · buy under (continuation = sell over with the move) | 1073 | 14 | 1059 | 352 × -2.00 % | 702 × +1.05 % | 5 | +0.032 % | +0.32 $ | -12.5 % | 5 of 6 | -0.090 % |
| range 3-10 % · k 16 · sell over (continuation = buy under with the move) | 746 | 8 | 738 | 278 × -1.82 % | 455 × +1.05 % | 5 | -0.036 % | -0.36 $ | -5.5 % | 2 of 6 | -0.109 % |
| range < 3 % · k 4 · buy under (continuation = sell over with the move) | 24366 | 73 | 24292 | 14868 × -0.36 % | 9322 × +0.42 % | 102 | -0.060 % | -0.60 $ | -4.6 % | 0 of 6 | -0.027 % |
| range < 3 % · k 4 · sell over (continuation = buy under with the move) | 24539 | 83 | 24455 | 14862 × -0.36 % | 9445 × +0.44 % | 148 | -0.049 % | -0.49 $ | -4.0 % | 0 of 6 | -0.002 % |
| range < 3 % · k 8 · buy under (continuation = sell over with the move) | 5314 | 4 | 5310 | 2632 × -0.55 % | 2647 × +0.47 % | 31 | -0.037 % | -0.37 $ | -4.6 % | 1 of 6 | -0.020 % |
| range < 3 % · k 8 · sell over (continuation = buy under with the move) | 5221 | 5 | 5216 | 2414 × -0.57 % | 2753 × +0.50 % | 49 | -0.001 % | -0.01 $ | -4.0 % | 3 of 6 | +0.068 % |
| range < 3 % · k 16 · buy under (continuation = sell over with the move) | 902 | 1 | 901 | 334 × -0.92 % | 560 × +0.56 % | 7 | +0.010 % | +0.10 $ | -13.4 % | 3 of 6 | +0.043 % |
| range < 3 % · k 16 · sell over (continuation = buy under with the move) | 1002 | 0 | 1002 | 301 × -0.95 % | 684 × +0.63 % | 17 | +0.144 % | +1.44 $ | -5.3 % | 5 of 6 | +0.324 % |

## 9. Fills per in-state coin-hour (tape hours with range >= 10 %), un-picked against day-picked; the in-state hours of each set

| set | coin-days | in-state hours | in-state hours a coin-day | k 4 buy fills / hour | k 8 buy | k 16 buy | k 4 sell | k 8 sell | k 16 sell |
|---|---|---|---|---|---|---|---|---|---|
| un-picked | 1000 | 1886.3 | 1.89 | 2.64 | 0.67 | 0.13 | 2.45 | 0.51 | 0.09 |
| day-picked | 159 | 1462.1 | 9.20 | 2.91 | 0.62 | 0.07 | 2.90 | 0.76 | 0.18 |

## 10. Noise: 90 % bootstrap interval over the drawn coin-days (2 000 resamples of the 1 000 coin-days, ratio of sums: net per fill), un-picked set, in-state cuts, L 4 ms; line A / B at 1 000 $ per fill. A coin-day with no fill in the cut stays in the resample.

| cut | fills | coin-days with a fill | net / fill (% of the limit) [90 %] | A at 1 000 $ per fill [90 %] | B at 1 000 $ per fill [90 %] |
|---|---|---|---|---|---|
| range >= 10 % · k 4 · buy under | 4978 | 755 | -0.032 % [-0.113 %, +0.050 %] | -0.63 $ [-1.26 $, +0.01 $] | -2.73 $ [-3.34 $, -2.11 $] |
| range >= 10 % · k 4 · sell over | 4617 | 722 | +0.069 % [-0.003 %, +0.142 %] | +0.39 $ [-0.16 $, +0.96 $] | -1.52 $ [-2.06 $, -0.95 $] |
| range >= 10 % · k 8 · buy under | 1256 | 442 | +0.422 % [+0.095 %, +0.770 %] | +2.72 $ [+0.55 $, +5.02 $] | -0.73 $ [-2.59 $, +1.14 $] |
| range >= 10 % · k 8 · sell over | 958 | 356 | +0.239 % [-0.021 %, +0.494 %] | +1.89 $ [-0.07 $, +3.77 $] | -0.57 $ [-2.44 $, +1.25 $] |
| range >= 10 % · k 16 · buy under | 254 | 163 | +1.404 % [+0.389 %, +2.364 %] | +7.98 $ [+1.29 $, +14.13 $] | +2.27 $ [-2.71 $, +6.65 $] |
| range >= 10 % · k 16 · sell over | 166 | 111 | -0.112 % [-0.798 %, +0.603 %] | +0.47 $ [-4.74 $, +5.77 $] | -1.95 $ [-7.00 $, +3.25 $] |
| range >= 30 % · k 4 · buy under | 415 | 119 | +0.395 % [+0.079 %, +0.684 %] | +2.37 $ [-0.45 $, +4.95 $] | -0.84 $ [-3.36 $, +1.48 $] |
| range >= 30 % · k 4 · sell over | 356 | 111 | +0.281 % [-0.107 %, +0.677 %] | +1.74 $ [-1.58 $, +5.18 $] | -1.51 $ [-4.59 $, +1.69 $] |
| range >= 30 % · k 8 · buy under | 92 | 55 | +1.474 % [+0.784 %, +2.325 %] | +13.29 $ [+6.41 $, +21.88 $] | +8.37 $ [+1.94 $, +16.70 $] |
| range >= 30 % · k 8 · sell over | 71 | 48 | +0.358 % [-0.627 %, +1.261 %] | +2.63 $ [-6.72 $, +11.80 $] | -1.28 $ [-10.44 $, +7.61 $] |
| range >= 30 % · k 16 · buy under | 11 | 8 | +2.435 % [+0.499 %, +4.508 %] | +17.76 $ [+0.06 $, +39.58 $] | +7.80 $ [-5.57 $, +22.94 $] |
| range >= 30 % · k 16 · sell over | 11 | 9 | -1.005 % [-4.411 %, +2.404 %] | -3.65 $ [-33.52 $, +25.25 $] | -5.68 $ [-33.56 $, +20.65 $] |

## 11. The reading rule of the record's R3 (written before the run), decided by code; cell = 8 d buy under, range >= 10 % at the fill, un-picked set, L 4 ms

- net per fill, tiny size: +0.422 % (True); line B at 1 000 $ per fill: -0.73 $ (False); months > 0 on line B at 1 000 $: 2 of 6 (False, needs >= 4)
- other lines of the same cell: A at 1 000 $ +2.72 $, B at 500 $ +0.12 $; the >= 30 % cut, B at 1 000 $ +8.37 $ (92 fills)
- real − time-shift twin: see section 6 (the in-state twin of R3 is not counted)
- branch by the rule: 2 — the pre-registration of the smaller object (deep levels, >= 30 %, 500 $ a limit); provisional: the in-state twin is not counted and could only move 2 -> 3
