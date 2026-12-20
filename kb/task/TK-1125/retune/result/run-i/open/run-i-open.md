## Windows per class (cut by overlap with the month; a window that straddles a month boundary is in both months' contexts; `ran` = the windows that reached a cell with tape, Σ over the 3 blocks, from the live R3's `d_calls` at phase 0)

| class | Oct | Nov | Dec 1-18 | Σ blocks | ran (live R3, phase 0) |
|---|---|---|---|---|---|
| (i) kept by the stored rules (D7 + D4) | 1519 | 1639 | 1032 | 4190 | 4186 |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | 2199 | 2417 | 1839 | 6455 | 6449 |
| (iii) dropped by D4 (< 6 known bursts) | 1098 | 599 | 370 | 2067 | 2065 |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | 766 | 332 | 205 | 1303 | 1302 |
| the whole open set | 4816 | 4655 | 3241 | 12712 | 12700 |

## The coin floor of the window by the number of depths it comes from (`fl_n`, label; Σ over the 3 blocks; the stored rule had `nan` for every window with fewer than 5 known bursts)

| class | floor from 2 | from 3 | from 4 | from 5 + | no floor |
|---|---|---|---|---|---|
| (i) kept by the stored rules (D7 + D4) | 0 | 3 | 7 | 4180 | 0 |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | 0 | 10 | 25 | 6420 | 0 |
| (iii) dropped by D4 (< 6 known bursts) | 496 | 482 | 661 | 428 | 0 |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | 473 | 470 | 360 | 0 | 0 |
| the whole open set | 496 | 495 | 693 | 11028 | 0 |

## Money by class, cell and calendar month (each class run ALONE on its windows; median over the 4 phases; band = min … max of the month %; dd = realised drawdown % of D0; loss run median (max); D0 = 10 000 $)

| class | cell | Oct pos | Oct net $ | Oct % of D0 | Oct band | Oct dd % | Oct wr % | Oct loss run | Nov pos | Nov net $ | Nov % of D0 | Nov band | Nov dd % | Nov wr % | Nov loss run | Dec 1-18 pos | Dec 1-18 net $ | Dec 1-18 % of D0 | Dec 1-18 band | Dec 1-18 dd % | Dec 1-18 wr % | Dec 1-18 loss run |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| (i) kept by the stored rules (D7 + D4) | ctrl:0 (live R3) | 592 | 2787 | 27.87 | 26.1 … 29.4 | 4.84 | 74.2 | 4 (7) | 688 | 1015 | 10.15 | 6.1 … 14.1 | 6.58 | 69.9 | 4 (6) | 359 | 532 | 5.32 | 3.3 … 13.4 | 7.15 | 71.4 | 4 (4) |
| (i) kept by the stored rules (D7 + D4) | ctrl:1 (live R2) | 644 | 3247 | 32.47 | 29.3 … 35.8 | 4.88 | 74.7 | 5 (6) | 752 | 603 | 6.03 | 2.0 … 7.8 | 8.24 | 69.3 | 4 (5) | 396 | 1055 | 10.55 | 6.9 … 17.5 | 5.53 | 72.5 | 4 (5) |
| (i) kept by the stored rules (D7 + D4) | edge:36 | 642 | 4831 | 48.31 | 43.2 … 69.3 | 22.98 | 74.2 | 5 (6) | 560 | 4457 | 44.57 | 44.0 … 45.5 | 13.12 | 72.7 | 4 (5) | 356 | 4069 | 40.69 | 36.1 … 48.0 | 11.62 | 76.0 | 4 (5) |
| (i) kept by the stored rules (D7 + D4) | edge:26 | 388 | 3844 | 38.44 | 33.9 … 46.5 | 9.64 | 76.8 | 3 (4) | 317 | 3185 | 31.85 | 30.1 … 33.1 | 5.91 | 73.6 | 4 (5) | 212 | 2544 | 25.44 | 22.8 … 37.7 | 5.57 | 76.4 | 4 (6) |
| (i) kept by the stored rules (D7 + D4) | edge:0 | 370 | 4082 | 40.82 | 36.4 … 48.6 | 9.68 | 76.7 | 4 (4) | 302 | 3097 | 30.97 | 29.2 … 33.1 | 5.96 | 74.4 | 4 (5) | 204 | 2343 | 23.43 | 22.7 … 33.1 | 4.60 | 77.2 | 4 (5) |
| (i) kept by the stored rules (D7 + D4) | edge:35 | 373 | 4209 | 42.09 | 36.0 … 51.2 | 9.68 | 77.1 | 3 (3) | 304 | 3091 | 30.91 | 27.0 … 33.4 | 6.28 | 73.4 | 4 (4) | 204 | 2522 | 25.22 | 24.5 … 32.9 | 4.64 | 76.9 | 4 (4) |
| (i) kept by the stored rules (D7 + D4) | edge:38 | 354 | 3900 | 39.00 | 32.0 … 50.5 | 9.56 | 76.3 | 4 (5) | 288 | 3081 | 30.81 | 24.6 … 34.6 | 5.91 | 77.0 | 4 (4) | 188 | 1982 | 19.82 | 19.4 … 31.2 | 4.83 | 74.9 | 4 (5) |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | ctrl:0 (live R3) | 0 | 0 | 0.00 | 0.0 … 0.0 | 0.00 | nan | 0 (0) | 0 | 0 | 0.00 | 0.0 … 0.0 | 0.00 | nan | 0 (0) | 0 | 0 | 0.00 | 0.0 … 0.0 | 0.00 | nan | 0 (0) |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | ctrl:1 (live R2) | 0 | 0 | 0.00 | 0.0 … 0.0 | 0.00 | nan | 0 (0) | 0 | 0 | 0.00 | 0.0 … 0.0 | 0.00 | nan | 0 (0) | 0 | 0 | 0.00 | 0.0 … 0.0 | 0.00 | nan | 0 (0) |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | edge:36 | 248 | 100 | 1.00 | -12.1 … 2.6 | 33.92 | 74.9 | 4 (5) | 376 | 1213 | 12.13 | 3.3 … 16.0 | 11.80 | 68.7 | 5 (6) | 171 | 1006 | 10.06 | -1.6 … 14.2 | 9.65 | 68.5 | 5 (5) |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | edge:26 | 145 | -212 | -2.12 | -10.3 … 0.3 | 22.27 | 73.3 | 4 (4) | 210 | 1002 | 10.02 | -0.8 … 11.9 | 6.39 | 70.3 | 4 (6) | 83 | 479 | 4.79 | -3.6 … 6.2 | 4.49 | 66.2 | 4 (5) |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | edge:0 | 142 | -260 | -2.60 | -10.3 … 0.4 | 22.15 | 73.0 | 4 (4) | 205 | 959 | 9.59 | -0.2 … 11.5 | 6.40 | 70.7 | 4 (6) | 80 | 559 | 5.59 | -1.8 … 7.5 | 2.95 | 66.9 | 4 (5) |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | edge:35 | 142 | -223 | -2.23 | -8.7 … 1.2 | 21.32 | 72.8 | 4 (4) | 210 | 790 | 7.90 | 0.6 … 12.3 | 6.05 | 70.4 | 4 (6) | 81 | 623 | 6.23 | -1.6 … 8.4 | 2.88 | 67.9 | 4 (5) |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | edge:38 | 134 | -1083 | -10.83 | -14.6 … -8.5 | 26.66 | 71.4 | 4 (6) | 186 | 687 | 6.87 | 0.2 … 11.0 | 5.41 | 69.3 | 3 (5) | 80 | 477 | 4.77 | 1.2 … 9.0 | 2.84 | 70.6 | 4 (5) |
| (iii) dropped by D4 (< 6 known bursts) | ctrl:0 (live R3) | 102 | -191 | -1.91 | -3.0 … -1.7 | 4.48 | 68.0 | 4 (6) | 38 | 144 | 1.44 | 1.0 … 1.7 | 0.35 | 79.3 | 2 (3) | 34 | 77 | 0.77 | 0.4 … 1.4 | 0.48 | 73.2 | 2 (3) |
| (iii) dropped by D4 (< 6 known bursts) | ctrl:1 (live R2) | 118 | -174 | -1.74 | -3.0 … -0.8 | 4.48 | 67.9 | 4 (5) | 40 | 155 | 1.55 | 1.0 … 1.9 | 0.35 | 80.3 | 2 (3) | 35 | 88 | 0.88 | 0.5 … 1.4 | 0.40 | 73.5 | 2 (3) |
| (iii) dropped by D4 (< 6 known bursts) | edge:36 | 152 | 7 | 0.07 | -5.5 … 7.0 | 13.60 | 70.6 | 5 (6) | 58 | 1371 | 13.71 | 11.1 … 14.9 | 1.59 | 83.8 | 2 (2) | 27 | 440 | 4.40 | 1.1 … 5.3 | 1.97 | 75.8 | 2 (2) |
| (iii) dropped by D4 (< 6 known bursts) | edge:26 | 88 | 188 | 1.88 | -3.0 … 5.4 | 5.40 | 67.5 | 4 (5) | 28 | 630 | 6.30 | 5.9 … 8.3 | 0.51 | 90.8 | 2 (3) | 14 | 142 | 1.42 | -0.3 … 2.1 | 0.29 | 72.8 | 2 (2) |
| (iii) dropped by D4 (< 6 known bursts) | edge:0 | 86 | 187 | 1.87 | -2.5 … 5.4 | 5.35 | 68.9 | 4 (5) | 26 | 554 | 5.54 | 5.1 … 7.4 | 0.51 | 90.2 | 2 (3) | 14 | 142 | 1.42 | -0.3 … 2.1 | 0.30 | 75.7 | 1 (2) |
| (iii) dropped by D4 (< 6 known bursts) | edge:35 | 87 | 184 | 1.84 | -3.3 … 5.7 | 5.78 | 69.5 | 4 (5) | 26 | 557 | 5.57 | 5.0 … 7.2 | 0.48 | 90.3 | 2 (3) | 14 | 138 | 1.38 | -0.4 … 1.9 | 0.35 | 72.8 | 1 (2) |
| (iii) dropped by D4 (< 6 known bursts) | edge:38 | 76 | 388 | 3.88 | -3.9 … 5.3 | 2.97 | 73.9 | 3 (4) | 28 | 586 | 5.86 | 4.8 … 7.6 | 0.53 | 88.2 | 2 (2) | 12 | 75 | 0.75 | -0.0 … 1.0 | 0.29 | 69.0 | 2 (2) |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | ctrl:0 (live R3) | 82 | -292 | -2.92 | -4.0 … -2.3 | 4.48 | 66.4 | 4 (6) | 26 | 126 | 1.26 | 1.0 … 1.3 | 0.04 | 86.8 | 1 (1) | 10 | 36 | 0.36 | 0.1 … 0.4 | 0.03 | 77.4 | 2 (2) |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | ctrl:1 (live R2) | 95 | -300 | -3.00 | -4.1 … -2.0 | 4.48 | 66.2 | 4 (5) | 28 | 138 | 1.38 | 1.0 … 1.5 | 0.04 | 87.2 | 1 (1) | 10 | 36 | 0.36 | 0.1 … 0.4 | 0.03 | 77.4 | 2 (2) |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | edge:36 | 76 | -411 | -4.11 | -8.3 … -1.2 | 10.13 | 66.9 | 4 (5) | 26 | 618 | 6.18 | 5.0 … 7.8 | 0.93 | 81.1 | 1 (2) | 10 | 32 | 0.32 | -1.2 … 1.9 | 1.64 | 75.0 | 2 (2) |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | edge:26 | 38 | -129 | -1.29 | -3.5 … 0.9 | 3.97 | 61.8 | 3 (5) | 14 | 409 | 4.09 | 3.2 … 4.7 | 0.30 | 91.2 | 1 (1) | 5 | 65 | 0.65 | -0.0 … 1.4 | 0.19 | 70.8 | 1 (2) |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | edge:0 | 37 | -142 | -1.42 | -3.0 … 1.3 | 3.85 | 61.3 | 4 (4) | 12 | 334 | 3.34 | 3.0 … 3.6 | 0.30 | 90.3 | 1 (1) | 5 | 65 | 0.65 | -0.0 … 1.4 | 0.19 | 77.5 | 1 (1) |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | edge:35 | 38 | -115 | -1.15 | -3.2 … 1.1 | 3.78 | 65.0 | 4 (4) | 12 | 338 | 3.38 | 3.2 … 3.7 | 0.30 | 90.8 | 1 (1) | 5 | 67 | 0.67 | -0.0 … 1.4 | 0.17 | 77.5 | 1 (1) |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | edge:38 | 37 | -49 | -0.49 | -3.1 … 3.6 | 2.70 | 66.2 | 3 (3) | 14 | 378 | 3.78 | 3.6 … 3.9 | 0.12 | 85.2 | 1 (1) | 4 | 20 | 0.20 | 0.2 … 0.4 | 0.20 | 66.7 | 1 (2) |
| the whole open set | ctrl:0 (live R3) | 698 | 2612 | 26.12 | 23.1 … 27.4 | 5.83 | 73.8 | 4 (7) | 726 | 1179 | 11.79 | 7.1 … 15.3 | 6.10 | 70.4 | 4 (6) | 394 | 646 | 6.46 | 3.6 … 14.1 | 7.07 | 71.6 | 4 (4) |
| the whole open set | ctrl:1 (live R2) | 764 | 3020 | 30.20 | 27.4 … 34.9 | 4.88 | 73.6 | 5 (6) | 792 | 783 | 7.83 | 3.0 … 9.2 | 7.73 | 69.7 | 4 (5) | 432 | 1163 | 11.63 | 7.9 … 18.0 | 5.50 | 72.6 | 4 (4) |
| the whole open set | edge:36 | 1040 | 4832 | 48.32 | 40.2 … 66.4 | 33.43 | 74.0 | 6 (6) | 989 | 6922 | 69.22 | 62.1 … 75.1 | 13.30 | 71.9 | 6 (6) | 554 | 5265 | 52.65 | 45.1 … 63.1 | 11.34 | 74.0 | 5 (6) |
| the whole open set | edge:26 | 616 | 3658 | 36.58 | 33.9 … 42.2 | 22.08 | 74.9 | 4 (5) | 554 | 4792 | 47.92 | 37.6 … 51.4 | 7.36 | 73.2 | 5 (5) | 304 | 2859 | 28.59 | 25.2 … 45.9 | 5.91 | 73.4 | 4 (5) |
| the whole open set | edge:0 | 592 | 3994 | 39.94 | 33.9 … 44.5 | 22.01 | 74.5 | 4 (5) | 534 | 4585 | 45.85 | 36.3 … 50.2 | 7.48 | 73.7 | 5 (5) | 292 | 2899 | 28.99 | 23.7 … 42.5 | 5.19 | 73.8 | 4 (5) |
| the whole open set | edge:35 | 600 | 4219 | 42.19 | 34.8 … 46.4 | 21.11 | 75.6 | 5 (5) | 544 | 4348 | 43.48 | 36.4 … 51.0 | 8.32 | 73.1 | 5 (6) | 294 | 3153 | 31.53 | 25.7 … 42.6 | 4.74 | 73.6 | 4 (5) |
| the whole open set | edge:38 | 561 | 3221 | 32.21 | 19.5 … 41.1 | 25.43 | 74.8 | 6 (6) | 506 | 4263 | 42.63 | 35.1 … 49.6 | 6.84 | 74.5 | 4 (6) | 280 | 2595 | 25.95 | 21.6 … 39.0 | 4.83 | 72.5 | 4 (6) |

## The three tune blocks together (Oct + Nov + Dec 1 – 18 = 79 days: positions, net and win rate are sums; the drawdown is the largest of the three months, each from 0, realised, a floor; the loss run is carried across the block boundaries; median over the 4 phases)

| class | cell | positions | net $ | % of D0 (3 months) | band | % per 30 d | dd %, the largest month (each month from 0, realised, median phase) | wr % | loss run |
|---|---|---|---|---|---|---|---|---|---|
| (i) kept by the stored rules (D7 + D4) | ctrl:0 (live R3) | 1654 | 4408 | 44.08 | 35.59 … 55.11 | 16.74 | 7.15 | 71.6 | 6 (7) |
| (i) kept by the stored rules (D7 + D4) | ctrl:1 (live R2) | 1804 | 5003 | 50.03 | 42.59 … 54.79 | 19.00 | 8.24 | 72.0 | 5 (6) |
| (i) kept by the stored rules (D7 + D4) | edge:36 | 1557 | 13433 | 134.33 | 131.22 … 153.38 | 51.01 | 22.98 | 74.3 | 5 (6) |
| (i) kept by the stored rules (D7 + D4) | edge:26 | 915 | 9938 | 99.38 | 92.15 … 104.74 | 37.74 | 9.64 | 76.0 | 6 (6) |
| (i) kept by the stored rules (D7 + D4) | edge:0 | 874 | 9853 | 98.53 | 93.84 … 102.66 | 37.42 | 9.68 | 76.1 | 5 (5) |
| (i) kept by the stored rules (D7 + D4) | edge:35 | 884 | 10127 | 101.27 | 95.74 … 103.23 | 38.46 | 9.68 | 75.8 | 4 (4) |
| (i) kept by the stored rules (D7 + D4) | edge:38 | 830 | 9506 | 95.06 | 83.64 … 97.88 | 36.10 | 9.56 | 76.3 | 4 (5) |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | ctrl:0 (live R3) | 0 | 0 | 0.00 | 0.00 … 0.00 | 0.00 | 0.00 | nan | 0 (0) |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | ctrl:1 (live R2) | 0 | 0 | 0.00 | 0.00 … 0.00 | 0.00 | 0.00 | nan | 0 (0) |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | edge:36 | 790 | 1792 | 17.92 | 5.39 … 27.63 | 6.80 | 33.92 | 70.9 | 5 (6) |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | edge:26 | 436 | 789 | 7.89 | -4.92 … 18.26 | 3.00 | 22.27 | 70.5 | 4 (6) |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | edge:0 | 422 | 806 | 8.06 | -2.94 … 19.15 | 3.06 | 22.15 | 70.8 | 4 (6) |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | edge:35 | 432 | 836 | 8.36 | 0.36 … 18.93 | 3.17 | 21.32 | 70.3 | 4 (6) |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | edge:38 | 396 | -82 | -0.82 | -6.21 … 7.83 | -0.31 | 26.66 | 70.2 | 5 (6) |
| (iii) dropped by D4 (< 6 known bursts) | ctrl:0 (live R3) | 174 | 23 | 0.23 | -1.09 … 1.06 | 0.09 | 4.48 | 72.8 | 4 (6) |
| (iii) dropped by D4 (< 6 known bursts) | ctrl:1 (live R2) | 193 | 41 | 0.41 | -0.95 … 2.47 | 0.15 | 4.48 | 72.7 | 4 (5) |
| (iii) dropped by D4 (< 6 known bursts) | edge:36 | 240 | 1888 | 18.88 | 9.43 … 23.05 | 7.17 | 13.60 | 74.2 | 5 (6) |
| (iii) dropped by D4 (< 6 known bursts) | edge:26 | 129 | 962 | 9.62 | 4.97 … 13.35 | 3.65 | 5.40 | 72.6 | 4 (5) |
| (iii) dropped by D4 (< 6 known bursts) | edge:0 | 126 | 898 | 8.98 | 4.40 … 12.46 | 3.41 | 5.35 | 73.4 | 4 (5) |
| (iii) dropped by D4 (< 6 known bursts) | edge:35 | 126 | 859 | 8.59 | 3.67 … 12.97 | 3.26 | 5.78 | 74.3 | 4 (5) |
| (iii) dropped by D4 (< 6 known bursts) | edge:38 | 116 | 1062 | 10.62 | 1.80 … 12.72 | 4.03 | 2.97 | 76.7 | 3 (4) |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | ctrl:0 (live R3) | 118 | -146 | -1.46 | -2.63 … -0.50 | -0.55 | 4.48 | 72.8 | 4 (6) |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | ctrl:1 (live R2) | 130 | -134 | -1.34 | -2.68 … -0.21 | -0.51 | 4.48 | 72.2 | 4 (5) |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | edge:36 | 112 | 242 | 2.42 | -0.33 … 4.20 | 0.92 | 10.13 | 70.3 | 4 (5) |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | edge:26 | 56 | 337 | 3.37 | 2.38 … 4.45 | 1.28 | 3.97 | 70.5 | 3 (5) |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | edge:0 | 54 | 285 | 2.85 | 1.16 … 4.67 | 1.08 | 3.85 | 70.0 | 4 (4) |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | edge:35 | 53 | 276 | 2.76 | 1.79 … 4.63 | 1.05 | 3.78 | 71.5 | 4 (4) |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | edge:38 | 53 | 342 | 3.42 | 1.21 … 7.56 | 1.30 | 2.70 | 71.8 | 3 (3) |
| the whole open set | ctrl:0 (live R3) | 1829 | 4459 | 44.59 | 34.50 … 55.61 | 16.93 | 7.07 | 71.9 | 6 (7) |
| the whole open set | ctrl:1 (live R2) | 1994 | 5044 | 50.44 | 41.64 … 57.26 | 19.15 | 7.73 | 71.9 | 5 (6) |
| the whole open set | edge:36 | 2588 | 17301 | 173.01 | 160.39 … 185.95 | 65.70 | 33.43 | 73.3 | 6 (6) |
| the whole open set | edge:26 | 1468 | 11282 | 112.82 | 100.58 … 136.12 | 42.84 | 22.08 | 74.0 | 5 (5) |
| the whole open set | edge:0 | 1412 | 11074 | 110.74 | 105.28 … 133.96 | 42.05 | 22.01 | 74.2 | 5 (5) |
| the whole open set | edge:35 | 1430 | 11466 | 114.66 | 107.98 … 134.03 | 43.54 | 21.11 | 74.2 | 5 (6) |
| the whole open set | edge:38 | 1340 | 10035 | 100.35 | 89.24 … 117.44 | 38.11 | 25.43 | 74.5 | 6 (6) |

## What each cell did with the windows of the class (phase 0, Σ over the 3 blocks; `no armed second` = status 5: the cell's own selector arms none / the 1-s range gate leaves none / the R2 share mask leaves none; attempts and accepted fills are the engine's counters)

| class | cell | windows through the cell | no armed second: selector | range gate | share mask | no armed second % | windows armed | fill attempts | fills accepted |
|---|---|---|---|---|---|---|---|---|---|
| (i) kept by the stored rules (D7 + D4) | ctrl:0 (live R3) | 4186 | 6 | 35 | 0 | 1.0 | 4145 | 4259 | 2901 |
| (i) kept by the stored rules (D7 + D4) | ctrl:1 (live R2) | 4186 | 6 | 35 | 1 | 1.0 | 4144 | 3241 | 3241 |
| (i) kept by the stored rules (D7 + D4) | edge:36 | 4186 | 6 | 20 | 0 | 0.6 | 4160 | 4021 | 4008 |
| (i) kept by the stored rules (D7 + D4) | edge:26 | 4186 | 6 | 20 | 0 | 0.6 | 4160 | 1782 | 1778 |
| (i) kept by the stored rules (D7 + D4) | edge:0 | 4186 | 6 | 20 | 0 | 0.6 | 4160 | 1687 | 1683 |
| (i) kept by the stored rules (D7 + D4) | edge:35 | 4186 | 6 | 18 | 0 | 0.6 | 4162 | 1703 | 1699 |
| (i) kept by the stored rules (D7 + D4) | edge:38 | 4186 | 6 | 19 | 0 | 0.6 | 4161 | 1566 | 1562 |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | ctrl:0 (live R3) | 6449 | 6449 | 0 | 0 | 100.0 | 0 | 0 | 0 |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | ctrl:1 (live R2) | 6449 | 6449 | 0 | 0 | 100.0 | 0 | 0 | 0 |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | edge:36 | 6449 | 2992 | 21 | 0 | 46.7 | 3436 | 1954 | 1951 |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | edge:26 | 6449 | 2992 | 21 | 0 | 46.7 | 3436 | 850 | 850 |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | edge:0 | 6449 | 2992 | 21 | 0 | 46.7 | 3436 | 820 | 820 |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | edge:35 | 6449 | 2992 | 20 | 0 | 46.7 | 3437 | 814 | 814 |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | edge:38 | 6449 | 2992 | 22 | 0 | 46.7 | 3435 | 777 | 777 |
| (iii) dropped by D4 (< 6 known bursts) | ctrl:0 (live R3) | 2065 | 1425 | 5 | 0 | 69.2 | 635 | 409 | 285 |
| (iii) dropped by D4 (< 6 known bursts) | ctrl:1 (live R2) | 2065 | 1425 | 5 | 0 | 69.2 | 635 | 323 | 323 |
| (iii) dropped by D4 (< 6 known bursts) | edge:36 | 2065 | 927 | 10 | 0 | 45.4 | 1128 | 541 | 539 |
| (iii) dropped by D4 (< 6 known bursts) | edge:26 | 2065 | 927 | 10 | 0 | 45.4 | 1128 | 215 | 215 |
| (iii) dropped by D4 (< 6 known bursts) | edge:0 | 2065 | 927 | 10 | 0 | 45.4 | 1128 | 200 | 200 |
| (iii) dropped by D4 (< 6 known bursts) | edge:35 | 2065 | 927 | 10 | 0 | 45.4 | 1128 | 207 | 207 |
| (iii) dropped by D4 (< 6 known bursts) | edge:38 | 2065 | 927 | 11 | 0 | 45.4 | 1127 | 182 | 182 |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | ctrl:0 (live R3) | 1302 | 874 | 3 | 0 | 67.4 | 425 | 289 | 199 |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | ctrl:1 (live R2) | 1302 | 874 | 3 | 0 | 67.4 | 425 | 231 | 231 |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | edge:36 | 1302 | 637 | 4 | 0 | 49.2 | 661 | 235 | 235 |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | edge:26 | 1302 | 637 | 4 | 0 | 49.2 | 661 | 87 | 87 |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | edge:0 | 1302 | 637 | 4 | 0 | 49.2 | 661 | 82 | 82 |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | edge:35 | 1302 | 637 | 4 | 0 | 49.2 | 661 | 86 | 86 |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | edge:38 | 1302 | 637 | 5 | 0 | 49.3 | 660 | 87 | 87 |
| the whole open set | ctrl:0 (live R3) | 12700 | 7880 | 40 | 0 | 62.4 | 4780 | 4668 | 3186 |
| the whole open set | ctrl:1 (live R2) | 12700 | 7880 | 40 | 1 | 62.4 | 4779 | 3564 | 3564 |
| the whole open set | edge:36 | 12700 | 3925 | 51 | 0 | 31.3 | 8724 | 6516 | 6498 |
| the whole open set | edge:26 | 12700 | 3925 | 51 | 0 | 31.3 | 8724 | 2847 | 2843 |
| the whole open set | edge:0 | 12700 | 3925 | 51 | 0 | 31.3 | 8724 | 2707 | 2703 |
| the whole open set | edge:35 | 12700 | 3925 | 48 | 0 | 31.3 | 8727 | 2724 | 2720 |
| the whole open set | edge:38 | 12700 | 3925 | 52 | 0 | 31.3 | 8723 | 2525 | 2521 |

## Concentration and load (phase 0 for the coins and `n_ov`; `peak_open` = the most notional $ open at one instant over all coins, the largest of the 3 blocks, median over phases; `max_lots` = the most lots of ONE coin open at one instant × 500 $, the largest over blocks and phases; `n_ov` = share of fills that lie in a window overlapping another window of the same coin: the windows are not joined, F11)

| class | cell | coins with a position | best coin: net $ | best 3 coins: net $ of the class net $ (phase 0) | fills in overlapping windows % | peak open notional $ (D0 = 10 000) | max lots of one coin |
|---|---|---|---|---|---|---|---|
| (i) kept by the stored rules (D7 + D4) | ctrl:0 (live R3) | 95 | AGTUSDT 814 | 1797 of 3559 | 0.0 | 6250 | 9 |
| (i) kept by the stored rules (D7 + D4) | ctrl:1 (live R2) | 96 | AGTUSDT 945 | 2127 of 4259 | 0.0 | 6250 | 10 |
| (i) kept by the stored rules (D7 + D4) | edge:36 | 100 | AINUSDT 2137 | 5316 of 15338 | 0.0 | 8000 | 10 |
| (i) kept by the stored rules (D7 + D4) | edge:26 | 84 | AINUSDT 1347 | 3725 of 10170 | 0.0 | 5000 | 10 |
| (i) kept by the stored rules (D7 + D4) | edge:0 | 83 | AGTUSDT 1382 | 3746 of 10131 | 0.0 | 5000 | 10 |
| (i) kept by the stored rules (D7 + D4) | edge:35 | 83 | AGTUSDT 1583 | 3799 of 10323 | 0.0 | 5000 | 10 |
| (i) kept by the stored rules (D7 + D4) | edge:38 | 82 | AGTUSDT 1682 | 4008 of 9447 | 0.0 | 5000 | 10 |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | ctrl:0 (live R3) | 0 | - | 0 of 0 |  | 0 | 0 |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | ctrl:1 (live R2) | 0 | - | 0 of 0 |  | 0 | 0 |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | edge:36 | 73 | BULLAUSDT 979 | 2271 of 2193 | 0.0 | 5750 | 9 |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | edge:26 | 64 | JCTUSDT 672 | 1599 of 838 | 0.0 | 4250 | 8 |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | edge:0 | 64 | JCTUSDT 684 | 1610 of 817 | 0.0 | 4000 | 7 |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | edge:35 | 64 | JCTUSDT 685 | 1647 of 814 | 0.0 | 4000 | 7 |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | edge:38 | 62 | JCTUSDT 579 | 1211 of -621 | 0.0 | 4000 | 7 |
| (iii) dropped by D4 (< 6 known bursts) | ctrl:0 (live R3) | 44 | XAIUSDT 56 | 150 of -109 | 0.0 | 2750 | 6 |
| (iii) dropped by D4 (< 6 known bursts) | ctrl:1 (live R2) | 44 | ALPINEUSDT 57 | 161 of -95 | 0.0 | 3000 | 6 |
| (iii) dropped by D4 (< 6 known bursts) | edge:36 | 49 | LISTAUSDT 294 | 688 of 943 | 0.0 | 4000 | 8 |
| (iii) dropped by D4 (< 6 known bursts) | edge:26 | 37 | LISTAUSDT 162 | 365 of 612 | 0.0 | 3000 | 7 |
| (iii) dropped by D4 (< 6 known bursts) | edge:0 | 36 | LISTAUSDT 162 | 365 of 581 | 0.0 | 3000 | 7 |
| (iii) dropped by D4 (< 6 known bursts) | edge:35 | 36 | LISTAUSDT 166 | 364 of 500 | 0.0 | 3000 | 6 |
| (iii) dropped by D4 (< 6 known bursts) | edge:38 | 35 | ORDERUSDT 165 | 453 of 952 | 0.0 | 3500 | 7 |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | ctrl:0 (live R3) | 30 | XAIUSDT 57 | 126 of -263 | 0.0 | 2750 | 6 |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | ctrl:1 (live R2) | 30 | ALPINEUSDT 57 | 134 of -268 | 0.0 | 3000 | 6 |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | edge:36 | 33 | BLURUSDT 215 | 442 of 271 | 0.0 | 3250 | 7 |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | edge:26 | 25 | COOKIEUSDT 104 | 245 of 445 | 0.0 | 3000 | 7 |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | edge:0 | 25 | COOKIEUSDT 104 | 245 of 467 | 0.0 | 3000 | 7 |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | edge:35 | 25 | COOKIEUSDT 105 | 247 of 463 | 0.0 | 3000 | 6 |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | edge:38 | 27 | COOKIEUSDT 116 | 267 of 756 | 0.0 | 3500 | 7 |
| the whole open set | ctrl:0 (live R3) | 132 | AGTUSDT 814 | 1797 of 3450 | 0.0 | 6250 | 9 |
| the whole open set | ctrl:1 (live R2) | 133 | AGTUSDT 945 | 2127 of 4164 | 0.0 | 6250 | 10 |
| the whole open set | edge:36 | 150 | AINUSDT 2784 | 6474 of 18475 | 0.0 | 11000 | 10 |
| the whole open set | edge:26 | 125 | AINUSDT 1818 | 4360 of 11620 | 0.0 | 6500 | 10 |
| the whole open set | edge:0 | 124 | AINUSDT 1848 | 4368 of 11529 | 0.0 | 6000 | 10 |
| the whole open set | edge:35 | 124 | AINUSDT 1494 | 4229 of 11638 | 0.0 | 5750 | 10 |
| the whole open set | edge:38 | 122 | AINUSDT 1579 | 4404 of 9778 | 0.0 | 5750 | 10 |

## The whole open set against the kept set (class i → the open run; pool of the 3 tune blocks, median over phases) and the sum of the classes i + ii + iii run ALONE against the joint open run

| cell | positions | net $ | % of D0 | dd %, the largest month | wr % | loss run | positions: Σ(i, ii, iii) vs open | net $: Σ(i, ii, iii) vs open |
|---|---|---|---|---|---|---|---|---|
| ctrl:0 (live R3) | 1654 → 1829 | 4408 → 4459 | 44.08 → 44.59 | 7.15 → 7.07 | 71.6 → 71.9 | 6 → 6 | 1829 vs 1829 | 4459 vs 4459 |
| ctrl:1 (live R2) | 1804 → 1994 | 5003 → 5044 | 50.03 → 50.44 | 8.24 → 7.73 | 72.0 → 71.9 | 5 → 5 | 1994 vs 1994 | 5044 vs 5044 |
| edge:36 | 1557 → 2588 | 13433 → 17301 | 134.33 → 173.01 | 22.98 → 33.43 | 74.3 → 73.3 | 5 → 6 | 2588 vs 2588 | 17301 vs 17301 |
| edge:26 | 915 → 1468 | 9938 → 11282 | 99.38 → 112.82 | 9.64 → 22.08 | 76.0 → 74.0 | 6 → 5 | 1468 vs 1468 | 11282 vs 11282 |
| edge:0 | 874 → 1412 | 9853 → 11074 | 98.53 → 110.74 | 9.68 → 22.01 | 76.1 → 74.2 | 5 → 5 | 1412 vs 1412 | 11074 vs 11074 |
| edge:35 | 884 → 1430 | 10127 → 11466 | 101.27 → 114.66 | 9.68 → 21.11 | 75.8 → 74.2 | 4 → 5 | 1430 vs 1430 | 11466 vs 11466 |
| edge:38 | 830 → 1340 | 9506 → 10035 | 95.06 → 100.35 | 9.56 → 25.43 | 76.3 → 74.5 | 4 → 6 | 1340 vs 1340 | 10035 vs 10035 |

## Equality: class i against the stored books (the run-I stage `edge` and the stored live controls)

```
class i (the stored rules' windows) against the stored books srv /data/tk1125/retune/ctrl/book.tsv:0=0,1=1, srv /data/tk1125/retune-i/edge/book.tsv:1036=36,1026=26,1000=0,1035=35,1038=38:
rows compared (cell x phase x block): 84; rows of class i without a stored row: 0
values compared (every column both books have except the cell id; net_bps_fill, end_net and netted_net (float sums) with the book-schema's 1e-12 relative tolerance, every other value as text): 6312
of them the float sums (net_bps_fill, end_net, netted_net): 252, equal as text 204, the rest differ by at most 5.8e-16 relative
differences: 0
values per stored file: {'srv /data/tk1125/retune/ctrl/book.tsv': 1272, 'srv /data/tk1125/retune-i/edge/book.tsv': 5040}
```

## The classes add up (each class run alone against the run of their union)

```
i + ii + iii = open: 420 values compared (5 columns n_pos, n_fills, net, n_win, n_loss x 84 rows cell x phase x block), differing 0
total 420 values, 0 differing (net $ with 1e-7 relative tolerance; the counts exactly)
```

