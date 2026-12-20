## Windows per class (cut by overlap with the month; a window that straddles a month boundary is in both months' contexts; `ran` = the windows that reached a cell with tape, Σ over the 3 blocks, from the live R3's `d_calls` at phase 0)

| class | Oct | Nov | Dec 1-18 | Σ blocks | ran (live R3, phase 0) |
|---|---|---|---|---|---|
| (i) kept by the stored rules (D7 + D4) | 1519 | 1639 | 1032 | 4190 | 4186 |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | 2199 | 2417 | 1839 | 6455 | 6449 |
| (iii) dropped by D4 (< 6 known bursts) | 1098 | 599 | 370 | 2067 | 2065 |
| (iii) known bursts 2 | 211 | 64 | 28 | 303 | 303 |
| (iii) known bursts 3 | 266 | 78 | 84 | 428 | 428 |
| (iii) known bursts 4 | 289 | 190 | 93 | 572 | 571 |
| (iii) known bursts 5 | 332 | 267 | 165 | 764 | 763 |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | 766 | 332 | 205 | 1303 | 1302 |
| the whole open set | 4816 | 4655 | 3241 | 12712 | 12700 |

## The coin floor of the window by the number of depths it comes from (`fl_n`, label; Σ over the 3 blocks; the stored rule had `nan` for every window with fewer than 5 known bursts)

| class | floor from 2 | from 3 | from 4 | from 5 + | no floor |
|---|---|---|---|---|---|
| (iii) known bursts 2 | 303 | 0 | 0 | 0 | 0 |
| (iii) known bursts 3 | 144 | 284 | 0 | 0 | 0 |
| (iii) known bursts 4 | 26 | 186 | 360 | 0 | 0 |
| (iii) known bursts 5 | 23 | 12 | 301 | 428 | 0 |
| (i) kept by the stored rules (D7 + D4) | 0 | 3 | 7 | 4180 | 0 |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | 0 | 10 | 25 | 6420 | 0 |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | 473 | 470 | 360 | 0 | 0 |
| the whole open set | 496 | 495 | 693 | 11028 | 0 |

## Money by class, cell and calendar month (each class run ALONE on its windows; median over the 4 phases; band = min … max of the month %; dd = realised drawdown % of D0; loss run median (max); D0 = 10 000 $)

| class | cell | Oct pos | Oct net $ | Oct % of D0 | Oct band | Oct dd % | Oct wr % | Oct loss run | Nov pos | Nov net $ | Nov % of D0 | Nov band | Nov dd % | Nov wr % | Nov loss run | Dec 1-18 pos | Dec 1-18 net $ | Dec 1-18 % of D0 | Dec 1-18 band | Dec 1-18 dd % | Dec 1-18 wr % | Dec 1-18 loss run |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| (i) kept by the stored rules (D7 + D4) | s2:3916 | 288 | 2402 | 24.02 | 21.0 … 33.6 | 4.07 | 79.1 | 3 (3) | 188 | 901 | 9.01 | 7.7 … 11.2 | 3.65 | 72.8 | 4 (5) | 130 | 1561 | 15.61 | 10.7 … 19.1 | 2.67 | 72.8 | 2 (3) |
| (i) kept by the stored rules (D7 + D4) | s2:3917 | 245 | 2419 | 24.19 | 18.7 … 27.8 | 3.71 | 78.2 | 3 (3) | 161 | 745 | 7.45 | 3.3 … 10.4 | 3.40 | 72.1 | 4 (5) | 116 | 1621 | 16.21 | 10.2 … 18.1 | 2.00 | 74.8 | 2 (2) |
| (i) kept by the stored rules (D7 + D4) | s2:3941 | 285 | 2346 | 23.46 | 20.6 … 33.2 | 4.19 | 78.6 | 3 (3) | 185 | 876 | 8.76 | 7.7 … 11.2 | 3.65 | 72.9 | 4 (5) | 128 | 1620 | 16.20 | 11.5 … 18.9 | 2.37 | 73.1 | 2 (3) |
| (i) kept by the stored rules (D7 + D4) | ctrl:0 (live R3) | 592 | 2787 | 27.87 | 26.1 … 29.4 | 4.84 | 74.2 | 4 (7) | 688 | 1015 | 10.15 | 6.1 … 14.1 | 6.58 | 69.9 | 4 (6) | 359 | 532 | 5.32 | 3.3 … 13.4 | 7.15 | 71.4 | 4 (4) |
| (i) kept by the stored rules (D7 + D4) | ctrl:1 (live R2) | 644 | 3247 | 32.47 | 29.3 … 35.8 | 4.88 | 74.7 | 5 (6) | 752 | 603 | 6.03 | 2.0 … 7.8 | 8.24 | 69.3 | 4 (5) | 396 | 1055 | 10.55 | 6.9 … 17.5 | 5.53 | 72.5 | 4 (5) |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | s2:3916 | 30 | 404 | 4.04 | 2.9 … 5.2 | 0.88 | 75.9 | 4 (4) | 22 | 314 | 3.14 | 1.8 … 3.8 | 0.29 | 73.2 | 2 (3) | 15 | 269 | 2.69 | 1.1 … 3.3 | 0.07 | 85.6 | 1 (2) |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | s2:3917 | 26 | 404 | 4.04 | 3.2 … 5.2 | 0.76 | 80.7 | 2 (3) | 20 | 301 | 3.01 | 1.6 … 3.7 | 0.28 | 72.5 | 2 (3) | 14 | 243 | 2.43 | 0.9 … 3.3 | 0.07 | 85.2 | 1 (2) |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | s2:3941 | 30 | 393 | 3.93 | 2.9 … 5.0 | 0.88 | 75.9 | 4 (4) | 22 | 314 | 3.14 | 1.8 … 4.1 | 0.29 | 73.2 | 2 (3) | 15 | 269 | 2.69 | 1.1 … 3.3 | 0.07 | 85.6 | 1 (2) |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | ctrl:0 (live R3) | 0 | 0 | 0.00 | 0.0 … 0.0 | 0.00 | nan | 0 (0) | 0 | 0 | 0.00 | 0.0 … 0.0 | 0.00 | nan | 0 (0) | 0 | 0 | 0.00 | 0.0 … 0.0 | 0.00 | nan | 0 (0) |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | ctrl:1 (live R2) | 0 | 0 | 0.00 | 0.0 … 0.0 | 0.00 | nan | 0 (0) | 0 | 0 | 0.00 | 0.0 … 0.0 | 0.00 | nan | 0 (0) | 0 | 0 | 0.00 | 0.0 … 0.0 | 0.00 | nan | 0 (0) |
| (iii) dropped by D4 (< 6 known bursts) | s2:3916 | 44 | -68 | -0.68 | -2.2 … 2.3 | 3.49 | 72.4 | 4 (5) | 8 | 77 | 0.77 | 0.2 … 1.1 | 0.19 | 86.6 | 1 (1) | 2 | -40 | -0.40 | -0.8 … -0.1 | 0.51 | 55.0 | 1 (2) |
| (iii) dropped by D4 (< 6 known bursts) | s2:3917 | 32 | -21 | -0.21 | -1.4 … 0.6 | 2.47 | 70.5 | 2 (5) | 6 | 74 | 0.74 | 0.4 … 1.1 | 0.19 | 86.6 | 1 (1) | 2 | -47 | -0.47 | -0.8 … -0.2 | 0.51 | 0.0 | 1 (2) |
| (iii) dropped by D4 (< 6 known bursts) | s2:3941 | 43 | -71 | -0.71 | -2.2 … 2.4 | 3.49 | 72.3 | 4 (5) | 8 | 77 | 0.77 | 0.2 … 1.1 | 0.19 | 86.6 | 1 (1) | 2 | -44 | -0.44 | -0.8 … -0.2 | 0.53 | 50.0 | 2 (2) |
| (iii) dropped by D4 (< 6 known bursts) | ctrl:0 (live R3) | 102 | -191 | -1.91 | -3.0 … -1.7 | 4.48 | 68.0 | 4 (6) | 38 | 144 | 1.44 | 1.0 … 1.7 | 0.35 | 79.3 | 2 (3) | 34 | 77 | 0.77 | 0.4 … 1.4 | 0.48 | 73.2 | 2 (3) |
| (iii) dropped by D4 (< 6 known bursts) | ctrl:1 (live R2) | 118 | -174 | -1.74 | -3.0 … -0.8 | 4.48 | 67.9 | 4 (5) | 40 | 155 | 1.55 | 1.0 … 1.9 | 0.35 | 80.3 | 2 (3) | 35 | 88 | 0.88 | 0.5 … 1.4 | 0.40 | 73.5 | 2 (3) |
| (iii) known bursts 2 | s2:3916 | 16 | -142 | -1.42 | -2.5 … -1.2 | 2.43 | 50.9 | 4 (5) | 2 | 22 | 0.22 | 0.1 … 0.4 | 0.00 | 100.0 | 0 (0) | 1 | -24 | -0.24 | -0.6 … 0.1 | 0.30 | 83.3 | 0 (1) |
| (iii) known bursts 2 | s2:3917 | 12 | -130 | -1.30 | -1.9 … -0.7 | 2.12 | 55.1 | 2 (5) | 1 | 19 | 0.19 | 0.1 … 0.4 | 0.00 | 100.0 | 0 (0) | 0 | -27 | -0.27 | -0.6 … 0.0 | 0.30 | nan | 0 (1) |
| (iii) known bursts 2 | s2:3941 | 15 | -139 | -1.39 | -2.5 … -1.2 | 2.43 | 50.9 | 4 (5) | 2 | 22 | 0.22 | 0.1 … 0.4 | 0.00 | 100.0 | 0 (0) | 0 | -27 | -0.27 | -0.6 … 0.0 | 0.30 | nan | 0 (1) |
| (iii) known bursts 2 | ctrl:0 (live R3) | 39 | 26 | 0.26 | -0.4 … 0.6 | 1.37 | 66.7 | 4 (6) | 4 | 25 | 0.25 | 0.2 … 0.3 | 0.01 | 75.0 | 1 (1) | 0 | 0 | 0.00 | 0.0 … 0.0 | 0.00 | nan | 0 (0) |
| (iii) known bursts 2 | ctrl:1 (live R2) | 44 | 42 | 0.42 | 0.1 … 0.7 | 1.37 | 68.9 | 4 (5) | 4 | 25 | 0.25 | 0.2 … 0.3 | 0.01 | 75.0 | 1 (1) | 0 | 0 | 0.00 | 0.0 … 0.0 | 0.00 | nan | 0 (0) |
| (iii) known bursts 3 | s2:3916 | 4 | -4 | -0.04 | -1.0 … 0.7 | 0.77 | 90.0 | 0 (1) | 0 | 0 | 0.00 | 0.0 … 0.0 | 0.00 | nan | 0 (0) | 0 | 0 | 0.00 | 0.0 … 0.1 | 0.00 | nan | 0 (0) |
| (iii) known bursts 3 | s2:3917 | 3 | -42 | -0.42 | -1.4 … 0.5 | 0.77 | 83.3 | 0 (1) | 0 | 0 | 0.00 | 0.0 … 0.0 | 0.00 | nan | 0 (0) | 0 | 0 | 0.00 | 0.0 … 0.1 | 0.00 | nan | 0 (0) |
| (iii) known bursts 3 | s2:3941 | 4 | -4 | -0.04 | -1.0 … 0.7 | 0.77 | 90.0 | 0 (1) | 0 | 0 | 0.00 | 0.0 … 0.0 | 0.00 | nan | 0 (0) | 0 | 0 | 0.00 | 0.0 … 0.1 | 0.00 | nan | 0 (0) |
| (iii) known bursts 3 | ctrl:0 (live R3) | 22 | -350 | -3.50 | -4.3 … -3.2 | 3.69 | 65.2 | 3 (4) | 6 | 31 | 0.31 | 0.2 … 0.3 | 0.00 | 100.0 | 0 (1) | 5 | 8 | 0.08 | 0.1 … 0.1 | 0.03 | 53.6 | 2 (2) |
| (iii) known bursts 3 | ctrl:1 (live R2) | 26 | -367 | -3.67 | -4.6 … -3.3 | 3.89 | 62.1 | 3 (4) | 6 | 37 | 0.37 | 0.2 … 0.6 | 0.00 | 100.0 | 0 (1) | 5 | 8 | 0.08 | 0.1 … 0.1 | 0.03 | 53.6 | 2 (2) |
| (iii) known bursts 4 | s2:3916 | 0 | 0 | 0.00 | 0.0 … 0.0 | 0.00 | nan | 0 (0) | 6 | 54 | 0.54 | 0.1 … 0.7 | 0.19 | 83.3 | 1 (1) | 2 | -21 | -0.21 | -0.2 … -0.2 | 0.23 | 25.0 | 1 (1) |
| (iii) known bursts 4 | s2:3917 | 0 | 0 | 0.00 | 0.0 … 0.0 | 0.00 | nan | 0 (0) | 6 | 55 | 0.55 | 0.3 … 0.7 | 0.19 | 83.3 | 1 (1) | 1 | -23 | -0.23 | -0.2 … -0.2 | 0.23 | 0.0 | 1 (1) |
| (iii) known bursts 4 | s2:3941 | 0 | 0 | 0.00 | 0.0 … 0.0 | 0.00 | nan | 0 (0) | 6 | 54 | 0.54 | 0.1 … 0.7 | 0.19 | 83.3 | 1 (1) | 2 | -21 | -0.21 | -0.2 … -0.2 | 0.23 | 25.0 | 1 (1) |
| (iii) known bursts 4 | ctrl:0 (live R3) | 22 | 35 | 0.35 | 0.1 … 0.8 | 0.36 | 70.8 | 2 (3) | 18 | 70 | 0.70 | 0.3 … 1.0 | 0.04 | 88.6 | 1 (1) | 6 | 28 | 0.28 | 0.0 … 0.4 | 0.00 | 100.0 | 0 (1) |
| (iii) known bursts 4 | ctrl:1 (live R2) | 26 | 40 | 0.40 | -0.2 … 0.9 | 0.47 | 70.5 | 2 (3) | 18 | 72 | 0.72 | 0.3 … 1.0 | 0.04 | 88.6 | 1 (1) | 6 | 28 | 0.28 | 0.0 … 0.4 | 0.00 | 100.0 | 0 (1) |
| (iii) known bursts 5 | s2:3916 | 24 | 178 | 1.78 | -1.7 … 3.7 | 0.55 | 78.3 | 2 (2) | 0 | 0 | 0.00 | 0.0 … 0.0 | 0.00 | nan | 0 (0) | 0 | 0 | 0.00 | 0.0 … 0.0 | 0.00 | nan | 0 (0) |
| (iii) known bursts 5 | s2:3917 | 17 | 100 | 1.00 | 0.5 … 3.1 | 0.48 | 79.5 | 2 (3) | 0 | 0 | 0.00 | 0.0 … 0.0 | 0.00 | nan | 0 (0) | 0 | 0 | 0.00 | 0.0 … 0.0 | 0.00 | nan | 0 (0) |
| (iii) known bursts 5 | s2:3941 | 24 | 178 | 1.78 | -1.7 … 3.7 | 0.55 | 78.0 | 2 (2) | 0 | 0 | 0.00 | 0.0 … 0.0 | 0.00 | nan | 0 (0) | 0 | 0 | 0.00 | 0.0 … 0.0 | 0.00 | nan | 0 (0) |
| (iii) known bursts 5 | ctrl:0 (live R3) | 21 | 93 | 0.93 | 0.4 … 1.4 | 0.03 | 79.8 | 2 (2) | 12 | 18 | 0.18 | -0.0 … 0.4 | 0.36 | 64.8 | 3 (5) | 25 | 35 | 0.35 | 0.2 … 1.1 | 0.48 | 74.0 | 2 (3) |
| (iii) known bursts 5 | ctrl:1 (live R2) | 22 | 98 | 0.98 | 0.5 … 2.4 | 0.03 | 79.6 | 2 (2) | 12 | 18 | 0.18 | 0.0 … 0.4 | 0.36 | 64.8 | 3 (4) | 26 | 60 | 0.60 | 0.0 … 1.1 | 0.40 | 74.5 | 2 (3) |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | s2:3916 | 20 | -155 | -1.55 | -3.2 … -0.5 | 2.80 | 61.0 | 4 (5) | 8 | 77 | 0.77 | 0.2 … 1.1 | 0.19 | 86.6 | 1 (1) | 2 | -40 | -0.40 | -0.8 … -0.1 | 0.51 | 55.0 | 1 (2) |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | s2:3917 | 16 | -140 | -1.40 | -3.3 … -0.8 | 2.47 | 61.6 | 2 (5) | 6 | 74 | 0.74 | 0.4 … 1.1 | 0.19 | 86.6 | 1 (1) | 2 | -47 | -0.47 | -0.8 … -0.2 | 0.51 | 0.0 | 1 (2) |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | s2:3941 | 19 | -151 | -1.51 | -3.2 … -0.5 | 2.80 | 61.0 | 4 (5) | 8 | 77 | 0.77 | 0.2 … 1.1 | 0.19 | 86.6 | 1 (1) | 2 | -44 | -0.44 | -0.8 … -0.2 | 0.53 | 50.0 | 2 (2) |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | ctrl:0 (live R3) | 82 | -292 | -2.92 | -4.0 … -2.3 | 4.48 | 66.4 | 4 (6) | 26 | 126 | 1.26 | 1.0 … 1.3 | 0.04 | 86.8 | 1 (1) | 10 | 36 | 0.36 | 0.1 … 0.4 | 0.03 | 77.4 | 2 (2) |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | ctrl:1 (live R2) | 95 | -300 | -3.00 | -4.1 … -2.0 | 4.48 | 66.2 | 4 (5) | 28 | 138 | 1.38 | 1.0 … 1.5 | 0.04 | 87.2 | 1 (1) | 10 | 36 | 0.36 | 0.1 … 0.4 | 0.03 | 77.4 | 2 (2) |
| the whole open set | s2:3916 | 362 | 2841 | 28.41 | 21.9 … 38.9 | 4.15 | 78.1 | 4 (5) | 219 | 1259 | 12.59 | 10.7 … 15.7 | 3.65 | 73.3 | 4 (5) | 148 | 1727 | 17.27 | 12.3 … 22.3 | 2.67 | 72.9 | 2 (3) |
| the whole open set | s2:3917 | 309 | 2758 | 27.58 | 23.2 … 31.7 | 3.87 | 78.0 | 3 (5) | 190 | 1081 | 10.81 | 6.4 … 14.8 | 3.40 | 72.7 | 4 (5) | 131 | 1759 | 17.59 | 11.8 … 20.8 | 2.00 | 74.4 | 2 (3) |
| the whole open set | s2:3941 | 358 | 2772 | 27.72 | 21.3 … 38.5 | 4.19 | 77.6 | 4 (5) | 214 | 1247 | 12.47 | 10.7 … 15.8 | 3.65 | 73.8 | 4 (5) | 146 | 1783 | 17.83 | 13.1 … 22.1 | 2.37 | 73.0 | 2 (3) |
| the whole open set | ctrl:0 (live R3) | 698 | 2612 | 26.12 | 23.1 … 27.4 | 5.83 | 73.8 | 4 (7) | 726 | 1179 | 11.79 | 7.1 … 15.3 | 6.10 | 70.4 | 4 (6) | 394 | 646 | 6.46 | 3.6 … 14.1 | 7.07 | 71.6 | 4 (4) |
| the whole open set | ctrl:1 (live R2) | 764 | 3020 | 30.20 | 27.4 … 34.9 | 4.88 | 73.6 | 5 (6) | 792 | 783 | 7.83 | 3.0 … 9.2 | 7.73 | 69.7 | 4 (5) | 432 | 1163 | 11.63 | 7.9 … 18.0 | 5.50 | 72.6 | 4 (4) |

## The pool over the three tune blocks (Oct + Nov + Dec 1 – 18 = 79 days; the drawdown and the loss run are pooled across the block boundaries; median over the 4 phases)

| class | cell | positions | net $ | % of D0 (3 months) | band | % per 30 d | dd % | wr % | loss run |
|---|---|---|---|---|---|---|---|---|---|
| (i) kept by the stored rules (D7 + D4) | s2:3916 | 607 | 5213 | 52.13 | 39.90 … 56.48 | 19.80 | 4.44 | 75.5 | 4 (5) |
| (i) kept by the stored rules (D7 + D4) | s2:3917 | 524 | 4471 | 44.71 | 43.08 … 51.81 | 16.98 | 3.92 | 75.7 | 4 (5) |
| (i) kept by the stored rules (D7 + D4) | s2:3941 | 597 | 5131 | 51.31 | 40.26 … 57.10 | 19.49 | 4.44 | 75.4 | 4 (5) |
| (i) kept by the stored rules (D7 + D4) | ctrl:0 (live R3) | 1654 | 4408 | 44.08 | 35.59 … 55.11 | 16.74 | 9.09 | 71.6 | 6 (7) |
| (i) kept by the stored rules (D7 + D4) | ctrl:1 (live R2) | 1804 | 5003 | 50.03 | 42.59 … 54.79 | 19.00 | 8.24 | 72.0 | 5 (6) |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | s2:3916 | 66 | 927 | 9.27 | 7.36 … 12.07 | 3.52 | 0.88 | 76.2 | 4 (4) |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | s2:3917 | 59 | 896 | 8.96 | 7.18 … 11.66 | 3.40 | 0.76 | 78.8 | 2 (3) |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | s2:3941 | 65 | 916 | 9.16 | 7.14 … 12.33 | 3.48 | 0.88 | 76.0 | 4 (4) |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | ctrl:0 (live R3) | 0 | 0 | 0.00 | 0.00 … 0.00 | 0.00 | 0.00 | nan | 0 (0) |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | ctrl:1 (live R2) | 0 | 0 | 0.00 | 0.00 … 0.00 | 0.00 | 0.00 | nan | 0 (0) |
| (iii) dropped by D4 (< 6 known bursts) | s2:3916 | 56 | -24 | -0.24 | -2.03 … 2.34 | -0.09 | 3.49 | 73.0 | 4 (5) |
| (iii) dropped by D4 (< 6 known bursts) | s2:3917 | 43 | -0 | -0.00 | -1.00 … 0.73 | -0.00 | 2.47 | 71.4 | 2 (5) |
| (iii) dropped by D4 (< 6 known bursts) | s2:3941 | 54 | -33 | -0.33 | -2.03 … 2.40 | -0.13 | 3.49 | 73.3 | 4 (5) |
| (iii) dropped by D4 (< 6 known bursts) | ctrl:0 (live R3) | 174 | 23 | 0.23 | -1.09 … 1.06 | 0.09 | 4.48 | 72.8 | 4 (6) |
| (iii) dropped by D4 (< 6 known bursts) | ctrl:1 (live R2) | 193 | 41 | 0.41 | -0.95 … 2.47 | 0.15 | 4.48 | 72.7 | 4 (5) |
| (iii) known bursts 2 | s2:3916 | 18 | -148 | -1.48 | -2.31 … -1.37 | -0.56 | 2.43 | 55.0 | 4 (5) |
| (iii) known bursts 2 | s2:3917 | 15 | -141 | -1.41 | -1.78 … -0.92 | -0.54 | 2.12 | 56.4 | 2 (5) |
| (iii) known bursts 2 | s2:3941 | 18 | -145 | -1.45 | -2.37 … -1.43 | -0.55 | 2.43 | 53.9 | 4 (5) |
| (iii) known bursts 2 | ctrl:0 (live R3) | 42 | 49 | 0.49 | -0.06 … 0.84 | 0.19 | 1.37 | 67.4 | 4 (6) |
| (iii) known bursts 2 | ctrl:1 (live R2) | 47 | 61 | 0.61 | 0.45 … 0.97 | 0.23 | 1.37 | 69.7 | 4 (5) |
| (iii) known bursts 3 | s2:3916 | 4 | -4 | -0.04 | -0.87 … 0.71 | -0.01 | 0.77 | 90.0 | 0 (1) |
| (iii) known bursts 3 | s2:3917 | 3 | -38 | -0.38 | -1.41 … 0.53 | -0.14 | 0.77 | 87.5 | 0 (1) |
| (iii) known bursts 3 | s2:3941 | 4 | -4 | -0.04 | -0.87 … 0.71 | -0.01 | 0.77 | 90.0 | 0 (1) |
| (iii) known bursts 3 | ctrl:0 (live R3) | 32 | -314 | -3.14 | -3.98 … -2.75 | -1.19 | 3.69 | 67.1 | 3 (4) |
| (iii) known bursts 3 | ctrl:1 (live R2) | 36 | -330 | -3.30 | -3.97 … -2.76 | -1.25 | 3.89 | 65.5 | 3 (4) |
| (iii) known bursts 4 | s2:3916 | 8 | 35 | 0.35 | -0.09 … 0.51 | 0.13 | 0.29 | 75.0 | 1 (2) |
| (iii) known bursts 4 | s2:3917 | 6 | 33 | 0.33 | 0.05 … 0.47 | 0.13 | 0.23 | 73.2 | 1 (1) |
| (iii) known bursts 4 | s2:3941 | 8 | 35 | 0.35 | -0.09 … 0.51 | 0.13 | 0.29 | 75.0 | 1 (2) |
| (iii) known bursts 4 | ctrl:0 (live R3) | 44 | 117 | 1.17 | 0.77 … 2.09 | 0.44 | 0.36 | 79.7 | 2 (3) |
| (iii) known bursts 4 | ctrl:1 (live R2) | 48 | 126 | 1.26 | 0.43 … 2.18 | 0.48 | 0.47 | 79.0 | 2 (3) |
| (iii) known bursts 5 | s2:3916 | 24 | 178 | 1.78 | -1.70 … 3.72 | 0.68 | 0.55 | 78.3 | 2 (2) |
| (iii) known bursts 5 | s2:3917 | 17 | 100 | 1.00 | 0.54 … 3.13 | 0.38 | 0.48 | 79.5 | 2 (3) |
| (iii) known bursts 5 | s2:3941 | 24 | 178 | 1.78 | -1.70 … 3.66 | 0.68 | 0.55 | 78.0 | 2 (2) |
| (iii) known bursts 5 | ctrl:0 (live R3) | 56 | 127 | 1.27 | 1.00 … 2.94 | 0.48 | 0.48 | 73.6 | 3 (5) |
| (iii) known bursts 5 | ctrl:1 (live R2) | 60 | 160 | 1.60 | 0.81 … 3.90 | 0.61 | 0.44 | 73.6 | 3 (4) |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | s2:3916 | 31 | -130 | -1.30 | -2.83 … -0.33 | -0.49 | 2.80 | 65.5 | 4 (5) |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | s2:3917 | 24 | -116 | -1.16 | -2.98 … -0.68 | -0.44 | 2.47 | 65.2 | 2 (5) |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | s2:3941 | 30 | -130 | -1.30 | -2.89 … -0.33 | -0.49 | 2.80 | 65.0 | 4 (5) |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | ctrl:0 (live R3) | 118 | -146 | -1.46 | -2.63 … -0.50 | -0.55 | 4.48 | 72.8 | 4 (6) |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | ctrl:1 (live R2) | 130 | -134 | -1.34 | -2.68 … -0.21 | -0.51 | 4.48 | 72.2 | 4 (5) |
| the whole open set | s2:3916 | 728 | 6284 | 62.84 | 45.22 … 67.55 | 23.86 | 4.40 | 75.7 | 5 (5) |
| the whole open set | s2:3917 | 622 | 5522 | 55.22 | 50.09 … 60.23 | 20.97 | 4.09 | 75.6 | 5 (5) |
| the whole open set | s2:3941 | 716 | 6195 | 61.95 | 45.38 … 68.23 | 23.52 | 4.44 | 75.5 | 5 (5) |
| the whole open set | ctrl:0 (live R3) | 1829 | 4459 | 44.59 | 34.50 … 55.61 | 16.93 | 8.12 | 71.9 | 6 (7) |
| the whole open set | ctrl:1 (live R2) | 1994 | 5044 | 50.44 | 41.64 … 57.26 | 19.15 | 7.73 | 71.9 | 5 (6) |

## What each cell did with the windows of the class (phase 0, Σ over the 3 blocks; `no armed second` = status 5: the cell's own selector arms none / the 1-s range gate leaves none / the R2 share mask leaves none; attempts and accepted fills are the engine's counters)

| class | cell | windows through the cell | no armed second: selector | range gate | share mask | no armed second % | windows armed | fill attempts | fills accepted |
|---|---|---|---|---|---|---|---|---|---|
| (i) kept by the stored rules (D7 + D4) | s2:3916 | 4186 | 2170 | 11 | 0 | 52.1 | 2005 | 1131 | 1127 |
| (i) kept by the stored rules (D7 + D4) | s2:3917 | 4186 | 2170 | 14 | 0 | 52.2 | 2002 | 974 | 970 |
| (i) kept by the stored rules (D7 + D4) | s2:3941 | 4186 | 2170 | 11 | 0 | 52.1 | 2005 | 1111 | 1107 |
| (i) kept by the stored rules (D7 + D4) | ctrl:0 (live R3) | 4186 | 6 | 35 | 0 | 1.0 | 4145 | 4259 | 2901 |
| (i) kept by the stored rules (D7 + D4) | ctrl:1 (live R2) | 4186 | 6 | 35 | 1 | 1.0 | 4144 | 3241 | 3241 |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | s2:3916 | 6449 | 5830 | 9 | 0 | 90.5 | 610 | 133 | 133 |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | s2:3917 | 6449 | 5830 | 12 | 0 | 90.6 | 607 | 116 | 116 |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | s2:3941 | 6449 | 5830 | 9 | 0 | 90.5 | 610 | 131 | 131 |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | ctrl:0 (live R3) | 6449 | 6449 | 0 | 0 | 100.0 | 0 | 0 | 0 |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | ctrl:1 (live R2) | 6449 | 6449 | 0 | 0 | 100.0 | 0 | 0 | 0 |
| (iii) dropped by D4 (< 6 known bursts) | s2:3916 | 2065 | 1841 | 3 | 0 | 89.3 | 221 | 80 | 80 |
| (iii) dropped by D4 (< 6 known bursts) | s2:3917 | 2065 | 1841 | 3 | 0 | 89.3 | 221 | 66 | 66 |
| (iii) dropped by D4 (< 6 known bursts) | s2:3941 | 2065 | 1841 | 3 | 0 | 89.3 | 221 | 80 | 80 |
| (iii) dropped by D4 (< 6 known bursts) | ctrl:0 (live R3) | 2065 | 1425 | 5 | 0 | 69.2 | 635 | 409 | 285 |
| (iii) dropped by D4 (< 6 known bursts) | ctrl:1 (live R2) | 2065 | 1425 | 5 | 0 | 69.2 | 635 | 323 | 323 |
| (iii) known bursts 2 | s2:3916 | 303 | 267 | 0 | 0 | 88.1 | 36 | 29 | 29 |
| (iii) known bursts 2 | s2:3917 | 303 | 267 | 0 | 0 | 88.1 | 36 | 25 | 25 |
| (iii) known bursts 2 | s2:3941 | 303 | 267 | 0 | 0 | 88.1 | 36 | 29 | 29 |
| (iii) known bursts 2 | ctrl:0 (live R3) | 303 | 208 | 0 | 0 | 68.6 | 95 | 94 | 75 |
| (iii) known bursts 2 | ctrl:1 (live R2) | 303 | 208 | 0 | 0 | 68.6 | 95 | 87 | 87 |
| (iii) known bursts 3 | s2:3916 | 428 | 387 | 1 | 0 | 90.7 | 40 | 5 | 5 |
| (iii) known bursts 3 | s2:3917 | 428 | 387 | 1 | 0 | 90.7 | 40 | 3 | 3 |
| (iii) known bursts 3 | s2:3941 | 428 | 387 | 1 | 0 | 90.7 | 40 | 5 | 5 |
| (iii) known bursts 3 | ctrl:0 (live R3) | 428 | 286 | 1 | 0 | 67.1 | 141 | 108 | 56 |
| (iii) known bursts 3 | ctrl:1 (live R2) | 428 | 286 | 1 | 0 | 67.1 | 141 | 69 | 69 |
| (iii) known bursts 4 | s2:3916 | 571 | 471 | 1 | 0 | 82.7 | 99 | 11 | 11 |
| (iii) known bursts 4 | s2:3917 | 571 | 471 | 1 | 0 | 82.7 | 99 | 11 | 11 |
| (iii) known bursts 4 | s2:3941 | 571 | 471 | 1 | 0 | 82.7 | 99 | 11 | 11 |
| (iii) known bursts 4 | ctrl:0 (live R3) | 571 | 380 | 2 | 0 | 66.9 | 189 | 87 | 68 |
| (iii) known bursts 4 | ctrl:1 (live R2) | 571 | 380 | 2 | 0 | 66.9 | 189 | 75 | 75 |
| (iii) known bursts 5 | s2:3916 | 763 | 716 | 1 | 0 | 94.0 | 46 | 35 | 35 |
| (iii) known bursts 5 | s2:3917 | 763 | 716 | 1 | 0 | 94.0 | 46 | 27 | 27 |
| (iii) known bursts 5 | s2:3941 | 763 | 716 | 1 | 0 | 94.0 | 46 | 35 | 35 |
| (iii) known bursts 5 | ctrl:0 (live R3) | 763 | 551 | 2 | 0 | 72.5 | 210 | 120 | 86 |
| (iii) known bursts 5 | ctrl:1 (live R2) | 763 | 551 | 2 | 0 | 72.5 | 210 | 92 | 92 |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | s2:3916 | 1302 | 1125 | 2 | 0 | 86.6 | 175 | 45 | 45 |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | s2:3917 | 1302 | 1125 | 2 | 0 | 86.6 | 175 | 39 | 39 |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | s2:3941 | 1302 | 1125 | 2 | 0 | 86.6 | 175 | 45 | 45 |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | ctrl:0 (live R3) | 1302 | 874 | 3 | 0 | 67.4 | 425 | 289 | 199 |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | ctrl:1 (live R2) | 1302 | 874 | 3 | 0 | 67.4 | 425 | 231 | 231 |
| the whole open set | s2:3916 | 12700 | 9841 | 23 | 0 | 77.7 | 2836 | 1344 | 1340 |
| the whole open set | s2:3917 | 12700 | 9841 | 29 | 0 | 77.7 | 2830 | 1156 | 1152 |
| the whole open set | s2:3941 | 12700 | 9841 | 23 | 0 | 77.7 | 2836 | 1322 | 1318 |
| the whole open set | ctrl:0 (live R3) | 12700 | 7880 | 40 | 0 | 62.4 | 4780 | 4668 | 3186 |
| the whole open set | ctrl:1 (live R2) | 12700 | 7880 | 40 | 1 | 62.4 | 4779 | 3564 | 3564 |

## Concentration and load (phase 0 for the coins and `n_ov`; `peak_open` = the most notional $ open at one instant over all coins, the largest of the 3 blocks, median over phases; `max_lots` = the most lots of ONE coin open at one instant × 500 $, the largest over blocks and phases; `n_ov` = share of fills that lie in a window overlapping another window of the same coin: the windows are not joined, F11)

| class | cell | coins with a position | best coin: net $ | best 3 coins: net $ of the class net $ (phase 0) | fills in overlapping windows % | peak open notional $ (D0 = 10 000) | max lots of one coin |
|---|---|---|---|---|---|---|---|
| (i) kept by the stored rules (D7 + D4) | s2:3916 | 42 | AGTUSDT 786 | 1958 of 3990 | 0.0 | 4750 | 10 |
| (i) kept by the stored rules (D7 + D4) | s2:3917 | 41 | AINUSDT 878 | 2356 of 4308 | 0.0 | 4500 | 10 |
| (i) kept by the stored rules (D7 + D4) | s2:3941 | 42 | AGTUSDT 786 | 1954 of 4026 | 0.0 | 4750 | 10 |
| (i) kept by the stored rules (D7 + D4) | ctrl:0 (live R3) | 95 | AGTUSDT 814 | 1797 of 3559 | 0.0 | 6250 | 9 |
| (i) kept by the stored rules (D7 + D4) | ctrl:1 (live R2) | 96 | AGTUSDT 945 | 2127 of 4259 | 0.0 | 6250 | 10 |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | s2:3916 | 22 | AINUSDT 276 | 489 of 736 | 0.0 | 3000 | 6 |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | s2:3917 | 21 | AINUSDT 236 | 453 of 718 | 0.0 | 3000 | 6 |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | s2:3941 | 22 | AINUSDT 254 | 468 of 714 | 0.0 | 3000 | 6 |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | ctrl:0 (live R3) | 0 | - | 0 of 0 |  | 0 | 0 |
| (ii) dropped by D7 only (>= 6 known, selector does not arm) | ctrl:1 (live R2) | 0 | - | 0 of 0 |  | 0 | 0 |
| (iii) dropped by D4 (< 6 known bursts) | s2:3916 | 12 | ALPINEUSDT 47 | 111 of -203 | 0.0 | 2250 | 5 |
| (iii) dropped by D4 (< 6 known bursts) | s2:3917 | 11 | ORDERUSDT 86 | 166 of -16 | 0.0 | 2250 | 5 |
| (iii) dropped by D4 (< 6 known bursts) | s2:3941 | 12 | ALPINEUSDT 47 | 111 of -203 | 0.0 | 2250 | 5 |
| (iii) dropped by D4 (< 6 known bursts) | ctrl:0 (live R3) | 44 | XAIUSDT 56 | 150 of -109 | 0.0 | 2750 | 6 |
| (iii) dropped by D4 (< 6 known bursts) | ctrl:1 (live R2) | 44 | ALPINEUSDT 57 | 161 of -95 | 0.0 | 3000 | 6 |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | s2:3916 | 11 | ORDERUSDT 69 | 149 of -33 | 0.0 | 2000 | 4 |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | s2:3917 | 10 | ALPINEUSDT 47 | 120 of -71 | 0.0 | 2000 | 4 |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | s2:3941 | 11 | ORDERUSDT 69 | 149 of -33 | 0.0 | 2000 | 4 |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | ctrl:0 (live R3) | 30 | XAIUSDT 57 | 126 of -263 | 0.0 | 2750 | 6 |
| (iv) floor from 2 - 4 bursts (stored floor: nan) | ctrl:1 (live R2) | 30 | ALPINEUSDT 57 | 134 of -268 | 0.0 | 3000 | 6 |
| the whole open set | s2:3916 | 55 | AGTUSDT 803 | 2181 of 4522 | 0.0 | 4750 | 10 |
| the whole open set | s2:3917 | 54 | AINUSDT 1114 | 2609 of 5009 | 0.0 | 4500 | 10 |
| the whole open set | s2:3941 | 55 | AGTUSDT 803 | 2164 of 4538 | 0.0 | 4750 | 10 |
| the whole open set | ctrl:0 (live R3) | 132 | AGTUSDT 814 | 1797 of 3450 | 0.0 | 6250 | 9 |
| the whole open set | ctrl:1 (live R2) | 133 | AGTUSDT 945 | 2127 of 4164 | 0.0 | 6250 | 10 |

## The whole open set against the kept set (class i → the open run; pool of the 3 tune blocks, median over phases) and the sum of the classes i + ii + iii run ALONE against the joint open run

| cell | positions | net $ | % of D0 | dd % | wr % | loss run | positions: Σ(i, ii, iii) vs open | net $: Σ(i, ii, iii) vs open |
|---|---|---|---|---|---|---|---|---|
| s2:3916 | 607 → 728 | 5213 → 6284 | 52.13 → 62.84 | 4.44 → 4.40 | 75.5 → 75.7 | 4 → 5 | 728 vs 728 | 6284 vs 6284 |
| s2:3917 | 524 → 622 | 4471 → 5522 | 44.71 → 55.22 | 3.92 → 4.09 | 75.7 → 75.6 | 4 → 5 | 622 vs 622 | 5522 vs 5522 |
| s2:3941 | 597 → 716 | 5131 → 6195 | 51.31 → 61.95 | 4.44 → 4.44 | 75.4 → 75.5 | 4 → 5 | 716 vs 716 | 6195 vs 6195 |
| ctrl:0 (live R3) | 1654 → 1829 | 4408 → 4459 | 44.08 → 44.59 | 9.09 → 8.12 | 71.6 → 71.9 | 6 → 6 | 1829 vs 1829 | 4459 vs 4459 |
| ctrl:1 (live R2) | 1804 → 1994 | 5003 → 5044 | 50.03 → 50.44 | 8.24 → 7.73 | 72.0 → 71.9 | 5 → 5 | 1994 vs 1994 | 5044 vs 5044 |

## Equality: class i against the stored books (run E / the stored controls)

```
class i (the stored rules' windows) against the stored books /data/tk1125/retune/ctrl/book.tsv:0,1, /data/tk1125/retune/s2/book.tsv:3916,3917,3941:
rows compared (cell × phase × block): 60; rows of class i without a stored row: 0
values compared (the 54 columns of schema v2 per row; net_bps_fill with the book-schema's 1e-12 relative tolerance, every other value as text): 3240
of them net_bps_fill (a derived float): 60, equal as text 30, the rest differ by at most 6.2e-16 relative
differences: 0
values per stored file: {'/data/tk1125/retune/ctrl/book.tsv': 1296, '/data/tk1125/retune/s2/book.tsv': 1944}
```

## The classes add up (each class run alone against the run of their union)

```
i + ii + iii = open: 300 values compared (5 columns n_pos, n_fills, net, n_win, n_loss x 60 rows cell x phase x block), differing 0
iii-nk2 + nk3 + nk4 + nk5 = iii: 300 values compared (5 columns n_pos, n_fills, net, n_win, n_loss x 60 rows cell x phase x block), differing 0
iii-nk2 + nk3 + nk4 = iv: 300 values compared (5 columns n_pos, n_fills, net, n_win, n_loss x 60 rows cell x phase x block), differing 0
total 900 values, 0 differing (net $ with 1e-7 relative tolerance; the counts exactly)
```

