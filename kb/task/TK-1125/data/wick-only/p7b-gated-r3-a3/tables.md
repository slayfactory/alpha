# TK-1125 round-2 P7b: R3's cap and the arm A3 on R0's gate cell (live centre exit), four grid phases (% of the coin's one capital, the E1 base's; $ last)

Cells: `live-nogate-capnone-reoff` = L0 the E1 base (control); `live-gate0.33-capnone-reoff` = L1 R0's gate cell (control, the reference); `capN` = N same-side positions of the coin open across windows, the refused rung re-armed; `capdrop` = the refused fill dropped (R3's flag model); `reon` = re-entry (a), a MEASURED column, never a recommended cell; `armWmKk` = the A3 arm: W minutes, K known wicks.

## A. per phase and cell: tail (realised, marked, own capital), episodes, book, money

| phase ms | cell | fills | same fills as L1 | coins | largest dd % realised (coin) | largest dd % marked 1 s (coin) | largest dd % of the cell's own capital (coin) | largest dd % without UAI (coin) | book dd % of book capital | episodes: all / < -2 % / < -2 % without UAI / < -5 % | ten worst episodes, loss pp (all / without UAI) | money without UAI, % of L1 same phase | money without UAI, % of L0 same phase | money without UAI $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | live-nogate-capnone-reoff | 1998 |  | 56 | 53.6 (UAI) | 57.5 (UAI) | 53.6 (UAI) | 22.6 (Q) | 33.0 | 971 / 33 / 29 / 9 | 117.0 / 76.9 | 110.0 | 100.0 | 2836 |
| 0 | live-gate0.33-capnone-reoff | 1357 | yes | 54 | 13.7 (LYN) | 19.9 (AGT) | 13.7 (LYN) | 13.7 (LYN) | 9.0 | 757 / 17 / 16 / 4 | 48.2 / 44.6 | 100.0 | 90.9 | 2578 |
| 0 | live-gate0.33-cap6-reoff | 1350 |  | 54 | 14.1 (Q) | 19.9 (AGT) | 18.8 (Q) | 14.1 (Q) | 11.6 | 757 / 17 / 16 / 4 | 48.2 / 44.6 | 95.0 | 86.4 | 2450 |
| 0 | live-gate0.33-cap4-reoff | 1313 |  | 54 | 14.0 (PTB) | 17.3 (PTB) | 27.1 (Q) | 14.0 (PTB) | 14.4 | 758 / 17 / 16 / 4 | 48.1 / 44.3 | 84.8 | 77.1 | 2187 |
| 0 | live-gate0.33-cap2-reoff | 1097 |  | 54 | 10.6 (PTB) | 12.0 (PTB) | 35.5 (Q) | 10.6 (PTB) | 15.8 | 767 / 14 / 13 / 1 | 35.2 / 32.8 | 63.7 | 57.9 | 1642 |
| 0 | live-gate0.33-cap6-reoff-capdrop | 1350 |  | 54 | 14.1 (Q) | 19.9 (AGT) | 18.8 (Q) | 14.1 (Q) | 11.6 | 757 / 17 / 16 / 4 | 48.2 / 44.6 | 95.0 | 86.4 | 2450 |
| 0 | live-gate0.33-cap4-reoff-capdrop | 1311 |  | 54 | 14.1 (Q) | 17.3 (PTB) | 28.1 (Q) | 14.1 (Q) | 14.9 | 757 / 17 / 16 / 4 | 48.1 / 44.3 | 83.9 | 76.3 | 2164 |
| 0 | live-gate0.33-cap2-reoff-capdrop | 1082 |  | 54 | 10.6 (PTB) | 12.0 (PTB) | 37.4 (Q) | 10.6 (PTB) | 16.5 | 757 / 14 / 13 / 1 | 35.2 / 32.8 | 60.7 | 55.1 | 1564 |
| 0 | live-gate0.33-capnone-reon | 1726 |  | 54 | 13.7 (LYN) | 20.0 (IRYS) | 13.7 (LYN) | 13.7 (LYN) | 8.4 | 959 / 19 / 18 / 4 | 48.7 / 45.2 | 138.5 | 125.9 | 3571 |
| 0 | live-gate0.33-cap6-reon | 1716 |  | 54 | 13.7 (LYN) | 20.0 (IRYS) | 17.4 (Q) | 13.7 (LYN) | 10.8 | 959 / 19 / 18 / 4 | 48.7 / 45.2 | 132.0 | 120.0 | 3402 |
| 0 | live-gate0.33-cap4-reon | 1665 |  | 54 | 14.1 (PTB) | 20.0 (IRYS) | 26.3 (Q) | 14.1 (PTB) | 13.9 | 959 / 19 / 18 / 4 | 48.7 / 45.1 | 118.9 | 108.1 | 3066 |
| 0 | live-gate0.33-cap2-reon | 1370 |  | 54 | 10.8 (PTB) | 14.4 (IRYS) | 34.5 (Q) | 10.8 (PTB) | 12.7 | 954 / 15 / 14 / 1 | 35.5 / 33.4 | 80.1 | 72.8 | 2066 |
| 0 | live-gate0.33-capnone-reoff-arm60m1k | 113 |  | 23 | 3.0 (ARIA) | 6.1 (AGT) | 10.8 (Q) | 3.0 (ARIA) | 4.5 | 67 / 2 / 2 / 0 | 9.2 / 9.2 | 11.8 | 10.8 | 305 |
| 0 | live-gate0.33-capnone-reoff-arm180m1k | 265 |  | 40 | 3.0 (ARIA) | 6.1 (AGT) | 5.9 (ARIA) | 3.0 (ARIA) | 5.2 | 160 / 3 / 3 / 0 | 13.7 / 13.7 | 30.9 | 28.1 | 797 |
| 0 | live-gate0.33-capnone-reoff-arm360m1k | 503 |  | 47 | 4.4 (LYN) | 19.9 (AGT) | 5.8 (ARIA) | 4.4 (LYN) | 4.3 | 290 / 5 / 5 / 0 | 21.8 / 21.8 | 52.7 | 47.9 | 1359 |
| 0 | live-gate0.33-capnone-reoff-arm720m1k | 885 |  | 51 | 9.0 (LYN) | 19.9 (AGT) | 16.6 (UAI) | 9.0 (LYN) | 7.0 | 488 / 10 / 9 / 1 | 31.6 / 26.7 | 90.0 | 81.8 | 2321 |
| 0 | live-gate0.33-capnone-reoff-arm4320m1k | 1399 |  | 54 | 13.7 (LYN) | 19.9 (AGT) | 13.7 (LYN) | 13.7 (LYN) | 6.8 | 784 / 17 / 16 / 4 | 48.2 / 44.6 | 116.2 | 105.6 | 2995 |
| 0 | live-gate0.33-capnone-reoff-arm1440m2k | 441 |  | 19 | 13.6 (PTB) | 19.9 (AGT) | 13.6 (PTB) | 13.6 (PTB) | 10.3 | 244 / 6 / 6 / 2 | 32.2 / 32.2 | 37.7 | 34.3 | 973 |
| 0 | live-gate0.33-capnone-reoff-arm1440m3k | 149 |  | 11 | 12.0 (PTB) | 19.9 (AGT) | 12.0 (PTB) | 12.0 (PTB) | 8.6 | 90 / 3 / 3 / 1 | 20.4 / 20.4 | 12.7 | 11.6 | 328 |
| 250 | live-nogate-capnone-reoff | 2073 |  | 54 | 55.3 (UAI) | 57.5 (UAI) | 55.3 (UAI) | 20.6 (Q) | 35.3 | 974 / 26 / 21 / 7 | 110.9 / 67.1 | 125.3 | 100.0 | 3816 |
| 250 | live-gate0.33-capnone-reoff | 1438 | yes | 52 | 15.7 (PTB) | 17.0 (PTB) | 16.2 (Q) | 15.7 (PTB) | 9.4 | 772 / 14 / 13 / 2 | 41.3 / 37.1 | 100.0 | 79.8 | 3044 |
| 250 | live-gate0.33-cap6-reoff | 1431 |  | 52 | 15.7 (PTB) | 17.0 (PTB) | 19.0 (Q) | 15.7 (PTB) | 10.3 | 772 / 14 / 13 / 2 | 41.3 / 37.1 | 96.7 | 77.1 | 2943 |
| 250 | live-gate0.33-cap4-reoff | 1395 |  | 52 | 16.2 (PTB) | 17.1 (PTB) | 27.6 (Q) | 16.2 (PTB) | 12.9 | 773 / 14 / 13 / 2 | 41.7 / 37.3 | 87.7 | 70.0 | 2670 |
| 250 | live-gate0.33-cap2-reoff | 1167 |  | 52 | 12.6 (PTB) | 13.2 (PTB) | 40.8 (Q) | 12.6 (PTB) | 14.5 | 794 / 11 / 10 / 0 | 32.3 / 29.7 | 52.4 | 41.8 | 1595 |
| 250 | live-gate0.33-cap6-reoff-capdrop | 1431 |  | 52 | 15.7 (PTB) | 17.0 (PTB) | 19.0 (Q) | 15.7 (PTB) | 10.3 | 772 / 14 / 13 / 2 | 41.3 / 37.1 | 96.7 | 77.1 | 2943 |
| 250 | live-gate0.33-cap4-reoff-capdrop | 1394 |  | 52 | 16.2 (PTB) | 17.1 (PTB) | 27.9 (Q) | 16.2 (PTB) | 12.9 | 772 / 14 / 13 / 2 | 41.7 / 37.3 | 87.3 | 69.6 | 2657 |
| 250 | live-gate0.33-cap2-reoff-capdrop | 1136 |  | 52 | 12.6 (PTB) | 13.2 (PTB) | 41.9 (Q) | 12.6 (PTB) | 15.0 | 772 / 11 / 10 / 0 | 32.3 / 29.7 | 50.2 | 40.1 | 1529 |
| 250 | live-gate0.33-capnone-reon | 1854 |  | 52 | 15.7 (PTB) | 17.0 (PTB) | 15.9 (Q) | 15.7 (PTB) | 8.4 | 985 / 14 / 13 / 3 | 46.4 / 42.1 | 117.9 | 94.1 | 3589 |
| 250 | live-gate0.33-cap6-reon | 1846 |  | 52 | 15.7 (PTB) | 17.0 (PTB) | 18.6 (Q) | 15.7 (PTB) | 9.2 | 985 / 14 / 13 / 3 | 46.4 / 42.1 | 114.2 | 91.1 | 3477 |
| 250 | live-gate0.33-cap4-reon | 1794 |  | 52 | 16.2 (PTB) | 17.1 (PTB) | 27.4 (Q) | 16.2 (PTB) | 11.6 | 984 / 14 / 13 / 3 | 45.1 / 40.8 | 102.3 | 81.6 | 3114 |
| 250 | live-gate0.33-cap2-reon | 1447 |  | 52 | 12.6 (PTB) | 13.2 (PTB) | 40.5 (Q) | 12.6 (PTB) | 15.0 | 982 / 11 / 10 / 0 | 32.5 / 29.9 | 59.4 | 47.4 | 1810 |
| 250 | live-gate0.33-capnone-reoff-arm60m1k | 127 |  | 23 | 2.8 (Q) | 6.1 (AGT) | 11.0 (Q) | 2.8 (Q) | 4.2 | 69 / 1 / 1 / 0 | 9.3 / 9.3 | 14.4 | 11.5 | 438 |
| 250 | live-gate0.33-capnone-reoff-arm180m1k | 274 |  | 38 | 3.9 (Q) | 6.1 (AGT) | 10.4 (Q) | 3.9 (Q) | 6.6 | 155 / 1 / 1 / 0 | 11.3 / 11.3 | 31.7 | 25.3 | 967 |
| 250 | live-gate0.33-capnone-reoff-arm360m1k | 516 |  | 46 | 4.7 (PTB) | 15.6 (AGT) | 7.0 (Q) | 4.7 (PTB) | 3.6 | 283 / 3 / 3 / 0 | 18.0 / 18.0 | 46.5 | 37.1 | 1414 |
| 250 | live-gate0.33-capnone-reoff-arm720m1k | 926 |  | 51 | 6.9 (UAI) | 15.6 (AGT) | 17.3 (UAI) | 4.9 (PTB) | 7.8 | 491 / 8 / 7 / 1 | 29.4 / 24.0 | 83.2 | 66.4 | 2532 |
| 250 | live-gate0.33-capnone-reoff-arm4320m1k | 1492 |  | 53 | 15.7 (PTB) | 17.0 (PTB) | 15.7 (PTB) | 15.7 (PTB) | 8.4 | 801 / 14 / 13 / 2 | 41.3 / 37.1 | 114.3 | 91.2 | 3478 |
| 250 | live-gate0.33-capnone-reoff-arm1440m2k | 466 |  | 21 | 15.7 (PTB) | 17.0 (PTB) | 15.7 (PTB) | 15.7 (PTB) | 9.1 | 258 / 6 / 6 / 1 | 30.6 / 30.6 | 34.0 | 27.1 | 1035 |
| 250 | live-gate0.33-capnone-reoff-arm1440m3k | 141 |  | 10 | 11.5 (PTB) | 15.6 (AGT) | 11.5 (PTB) | 11.5 (PTB) | 7.3 | 84 / 3 / 3 / 1 | 20.5 / 20.5 | 7.0 | 5.6 | 215 |
| 500 | live-nogate-capnone-reoff | 2105 |  | 54 | 56.6 (UAI) | 58.7 (UAI) | 56.6 (UAI) | 25.6 (Q) | 36.3 | 958 / 35 / 30 / 14 | 124.2 / 88.4 | 83.6 | 100.0 | 2780 |
| 500 | live-gate0.33-capnone-reoff | 1448 | yes | 54 | 14.5 (Q) | 20.4 (AGT) | 20.3 (LIGHT) | 14.5 (Q) | 9.6 | 764 / 16 / 15 / 3 | 45.2 / 43.8 | 100.0 | 119.6 | 3325 |
| 500 | live-gate0.33-cap6-reoff | 1440 |  | 54 | 14.6 (Q) | 20.4 (AGT) | 20.3 (LIGHT) | 14.6 (Q) | 10.7 | 764 / 16 / 15 / 3 | 44.7 / 43.2 | 98.4 | 117.7 | 3272 |
| 500 | live-gate0.33-cap4-reoff | 1399 |  | 54 | 13.7 (Q) | 16.6 (AGT) | 27.4 (Q) | 13.7 (Q) | 12.4 | 767 / 16 / 15 / 3 | 43.6 / 41.7 | 93.2 | 111.4 | 3097 |
| 500 | live-gate0.33-cap2-reoff | 1157 |  | 54 | 10.3 (PTB) | 11.9 (PTB) | 36.7 (Q) | 10.3 (PTB) | 17.4 | 780 / 12 / 11 / 1 | 39.1 / 36.8 | 58.4 | 69.9 | 1942 |
| 500 | live-gate0.33-cap6-reoff-capdrop | 1440 |  | 54 | 14.6 (Q) | 20.4 (AGT) | 20.3 (LIGHT) | 14.6 (Q) | 10.7 | 764 / 16 / 15 / 3 | 44.7 / 43.2 | 98.4 | 117.7 | 3272 |
| 500 | live-gate0.33-cap4-reoff-capdrop | 1395 |  | 54 | 13.7 (Q) | 16.6 (AGT) | 27.4 (Q) | 13.7 (Q) | 12.4 | 764 / 16 / 15 / 3 | 43.6 / 41.7 | 92.7 | 110.9 | 3082 |
| 500 | live-gate0.33-cap2-reoff-capdrop | 1131 |  | 54 | 10.3 (PTB) | 11.9 (PTB) | 37.4 (Q) | 10.3 (PTB) | 17.7 | 764 / 12 / 11 / 1 | 39.1 / 36.7 | 54.7 | 65.4 | 1817 |
| 500 | live-gate0.33-capnone-reon | 1914 |  | 54 | 14.1 (Q) | 20.4 (AGT) | 20.3 (LIGHT) | 14.1 (Q) | 8.4 | 1023 / 19 / 17 / 4 | 48.4 / 47.3 | 128.8 | 154.0 | 4281 |
| 500 | live-gate0.33-cap6-reon | 1904 |  | 54 | 14.1 (Q) | 20.4 (AGT) | 20.3 (LIGHT) | 14.1 (Q) | 10.3 | 1023 / 19 / 17 / 4 | 47.9 / 46.8 | 124.9 | 149.4 | 4154 |
| 500 | live-gate0.33-cap4-reon | 1844 |  | 54 | 13.3 (Q) | 16.6 (AGT) | 26.5 (Q) | 13.3 (Q) | 12.3 | 1023 / 19 / 17 / 4 | 47.4 / 45.8 | 113.7 | 136.1 | 3782 |
| 500 | live-gate0.33-cap2-reon | 1492 |  | 54 | 10.3 (PTB) | 11.9 (PTB) | 36.4 (Q) | 10.3 (PTB) | 16.6 | 1019 / 14 / 12 / 1 | 40.4 / 38.1 | 70.2 | 83.9 | 2333 |
| 500 | live-gate0.33-capnone-reoff-arm60m1k | 127 |  | 23 | 1.7 (AKE) | 8.3 (AGT) | 5.7 (TAG) | 1.7 (AKE) | 2.5 | 69 / 0 / 0 / 0 | 8.2 / 8.2 | 16.5 | 19.8 | 550 |
| 500 | live-gate0.33-capnone-reoff-arm180m1k | 282 |  | 37 | 3.1 (BTR) | 8.3 (AGT) | 5.7 (TAG) | 3.1 (BTR) | 3.0 | 157 / 1 / 1 / 0 | 13.5 / 13.5 | 34.2 | 40.9 | 1137 |
| 500 | live-gate0.33-capnone-reoff-arm360m1k | 535 |  | 47 | 3.2 (IDOL) | 20.4 (AGT) | 5.7 (TAG) | 3.2 (IDOL) | 3.6 | 288 / 3 / 3 / 0 | 19.1 / 19.1 | 55.6 | 66.5 | 1848 |
| 500 | live-gate0.33-capnone-reoff-arm720m1k | 944 |  | 52 | 5.1 (LIGHT) | 20.4 (AGT) | 20.3 (LIGHT) | 5.1 (LIGHT) | 5.7 | 490 / 8 / 7 / 1 | 29.5 / 26.4 | 92.4 | 110.5 | 3071 |
| 500 | live-gate0.33-capnone-reoff-arm4320m1k | 1494 |  | 55 | 14.4 (Q) | 20.4 (AGT) | 20.3 (LIGHT) | 14.4 (Q) | 8.8 | 789 / 16 / 15 / 3 | 45.2 / 43.8 | 107.1 | 128.0 | 3559 |
| 500 | live-gate0.33-capnone-reoff-arm1440m2k | 476 |  | 20 | 13.1 (PTB) | 20.4 (AGT) | 16.4 (PTB) | 13.1 (PTB) | 8.5 | 241 / 8 / 8 / 1 | 31.4 / 31.4 | 35.0 | 41.8 | 1162 |
| 500 | live-gate0.33-capnone-reoff-arm1440m3k | 153 |  | 11 | 11.4 (PTB) | 20.4 (AGT) | 14.3 (PTB) | 11.4 (PTB) | 7.7 | 88 / 5 / 5 / 1 | 22.6 / 22.6 | 6.5 | 7.8 | 218 |
| 750 | live-nogate-capnone-reoff | 2042 |  | 53 | 42.5 (UAI) | 45.4 (UAI) | 47.2 (UAI) | 24.3 (Q) | 29.4 | 968 / 32 / 29 / 10 | 104.5 / 74.6 | 114.4 | 100.0 | 3605 |
| 750 | live-gate0.33-capnone-reoff | 1428 | yes | 53 | 14.0 (PTB) | 18.2 (Q) | 20.4 (LIGHT) | 14.0 (PTB) | 8.4 | 767 / 19 / 18 / 4 | 45.3 / 42.9 | 100.0 | 87.4 | 3151 |
| 750 | live-gate0.33-cap6-reoff | 1419 |  | 53 | 14.8 (Q) | 17.7 (Q) | 20.4 (LIGHT) | 14.8 (Q) | 10.9 | 767 / 19 / 18 / 4 | 45.3 / 42.9 | 96.3 | 84.2 | 3035 |
| 750 | live-gate0.33-cap4-reoff | 1375 |  | 53 | 14.4 (Q) | 16.7 (AGT) | 28.9 (Q) | 14.4 (Q) | 13.5 | 768 / 19 / 18 / 4 | 45.1 / 42.7 | 88.2 | 77.1 | 2779 |
| 750 | live-gate0.33-cap2-reoff | 1143 |  | 53 | 10.9 (PTB) | 12.7 (PTB) | 38.1 (Q) | 10.9 (PTB) | 15.5 | 778 / 16 / 15 / 2 | 38.9 / 36.9 | 55.7 | 48.7 | 1755 |
| 750 | live-gate0.33-cap6-reoff-capdrop | 1419 |  | 53 | 14.8 (Q) | 17.7 (Q) | 20.4 (LIGHT) | 14.8 (Q) | 10.9 | 767 / 19 / 18 / 4 | 45.3 / 42.9 | 96.3 | 84.2 | 3035 |
| 750 | live-gate0.33-cap4-reoff-capdrop | 1373 |  | 53 | 14.7 (Q) | 16.7 (AGT) | 29.4 (Q) | 14.7 (Q) | 13.5 | 767 / 19 / 18 / 4 | 45.1 / 42.7 | 87.4 | 76.4 | 2756 |
| 750 | live-gate0.33-cap2-reoff-capdrop | 1118 |  | 53 | 10.9 (PTB) | 12.7 (PTB) | 39.9 (Q) | 10.9 (PTB) | 16.3 | 767 / 16 / 15 / 2 | 38.9 / 36.9 | 52.2 | 45.6 | 1644 |
| 750 | live-gate0.33-capnone-reon | 1858 |  | 53 | 14.0 (PTB) | 17.7 (Q) | 20.4 (LIGHT) | 14.0 (PTB) | 7.9 | 1004 / 21 / 20 / 5 | 48.8 / 46.6 | 118.3 | 103.4 | 3728 |
| 750 | live-gate0.33-cap6-reon | 1847 |  | 53 | 14.1 (Q) | 16.7 (PTB) | 20.4 (LIGHT) | 14.1 (Q) | 10.2 | 1004 / 21 / 20 / 5 | 48.8 / 46.6 | 112.2 | 98.0 | 3535 |
| 750 | live-gate0.33-cap4-reon | 1786 |  | 53 | 14.2 (Q) | 16.7 (AGT) | 28.5 (Q) | 14.2 (Q) | 12.9 | 1004 / 21 / 20 / 5 | 48.8 / 46.4 | 99.1 | 86.6 | 3124 |
| 750 | live-gate0.33-cap2-reon | 1451 |  | 53 | 10.9 (Q) | 12.7 (PTB) | 43.6 (Q) | 10.9 (Q) | 15.0 | 998 / 18 / 17 / 3 | 43.2 / 41.3 | 54.6 | 47.8 | 1722 |
| 750 | live-gate0.33-capnone-reoff-arm60m1k | 126 |  | 23 | 2.2 (Q) | 6.1 (AGT) | 9.0 (Q) | 2.2 (Q) | 3.4 | 69 / 1 / 1 / 0 | 10.2 / 10.2 | 11.9 | 10.4 | 376 |
| 750 | live-gate0.33-capnone-reoff-arm180m1k | 294 |  | 41 | 2.5 (BTR) | 6.1 (AGT) | 5.9 (Q) | 2.5 (BTR) | 4.9 | 166 / 2 / 2 / 0 | 14.5 / 14.5 | 28.2 | 24.7 | 889 |
| 750 | live-gate0.33-capnone-reoff-arm360m1k | 541 |  | 46 | 3.7 (IRYS) | 16.7 (AGT) | 5.7 (Q) | 3.7 (IRYS) | 3.5 | 295 / 4 / 4 / 0 | 20.8 / 20.8 | 52.3 | 45.7 | 1647 |
| 750 | live-gate0.33-capnone-reoff-arm720m1k | 925 |  | 50 | 5.9 (LYN) | 16.7 (AGT) | 20.4 (LIGHT) | 5.9 (LYN) | 6.0 | 493 / 10 / 9 / 2 | 33.0 / 29.4 | 87.8 | 76.7 | 2766 |
| 750 | live-gate0.33-capnone-reoff-arm4320m1k | 1465 |  | 53 | 14.0 (PTB) | 18.1 (Q) | 20.4 (LIGHT) | 14.0 (PTB) | 6.4 | 790 / 19 / 18 / 4 | 45.3 / 42.9 | 108.8 | 95.1 | 3429 |
| 750 | live-gate0.33-capnone-reoff-arm1440m2k | 462 |  | 19 | 14.0 (PTB) | 16.7 (PTB) | 14.0 (PTB) | 14.0 (PTB) | 10.2 | 249 / 7 / 7 / 1 | 29.7 / 29.7 | 39.6 | 34.6 | 1248 |
| 750 | live-gate0.33-capnone-reoff-arm1440m3k | 153 |  | 10 | 12.3 (PTB) | 16.7 (AGT) | 12.3 (PTB) | 12.3 (PTB) | 8.8 | 89 / 4 / 4 / 1 | 21.4 / 21.4 | 6.0 | 5.2 | 188 |

## B. the reading by cell (rule in the script's docstring; counts over the four phases; the reference is L1 unless the column says L0)

| cell | reading | LOWER than L1 (episode null), without UAI | LOWER than L1 (episode null), without L1's worst coin | LOWER than L1 (fill null), without UAI | LOWER than L1 (fill null), without L1's worst coin | money above the null's p95 | realised dd below L1 | marked dd below L1 | realised dd % by phase 0/250/500/750 | L1 realised dd % | marked dd % by phase | L1 marked dd % | largest-dd coin by phase | money without UAI % of L1 by phase | money >= 90 % of L1 at 4 of 4 | fills by phase | LOWER than L0 (episode null), without UAI | LOWER than L0 (episode null), without L0's worst coin | realised dd <= L0 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| live-gate0.33-cap6-reoff | mixed | 1 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 1 of 4 | 14.1 / 15.7 / 14.6 / 14.8 | 13.7 / 15.7 / 14.5 / 14.0 | 19.9 / 17.0 / 20.4 / 17.7 | 19.9 / 17.0 / 20.4 / 18.2 | Q / PTB / Q / Q | 95 / 97 / 98 / 96 | yes | 1350 / 1431 / 1440 / 1419 | 4 of 4 | 4 of 4 | 4 of 4 |
| live-gate0.33-cap4-reoff | mixed | 0 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 1 of 4 | 3 of 4 | 14.0 / 16.2 / 13.7 / 14.4 | 13.7 / 15.7 / 14.5 / 14.0 | 17.3 / 17.1 / 16.6 / 16.7 | 19.9 / 17.0 / 20.4 / 18.2 | PTB / PTB / Q / Q | 85 / 88 / 93 / 88 | no | 1313 / 1395 / 1399 / 1375 | 4 of 4 | 4 of 4 | 4 of 4 |
| live-gate0.33-cap2-reoff | BELOW R0'S TAIL, not LOWER than a random refusal | 1 of 4 | 0 of 4 | 1 of 4 | 0 of 4 | 0 of 4 | 4 of 4 | 4 of 4 | 10.6 / 12.6 / 10.3 / 10.9 | 13.7 / 15.7 / 14.5 / 14.0 | 12.0 / 13.2 / 11.9 / 12.7 | 19.9 / 17.0 / 20.4 / 18.2 | PTB / PTB / PTB / PTB | 64 / 52 / 58 / 56 | no | 1097 / 1167 / 1157 / 1143 | 4 of 4 | 4 of 4 | 4 of 4 |
| live-gate0.33-cap6-reoff-capdrop | mixed | 1 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 1 of 4 | 14.1 / 15.7 / 14.6 / 14.8 | 13.7 / 15.7 / 14.5 / 14.0 | 19.9 / 17.0 / 20.4 / 17.7 | 19.9 / 17.0 / 20.4 / 18.2 | Q / PTB / Q / Q | 95 / 97 / 98 / 96 | yes | 1350 / 1431 / 1440 / 1419 | 4 of 4 | 4 of 4 | 4 of 4 |
| live-gate0.33-cap4-reoff-capdrop | mixed | 0 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 1 of 4 | 3 of 4 | 14.1 / 16.2 / 13.7 / 14.7 | 13.7 / 15.7 / 14.5 / 14.0 | 17.3 / 17.1 / 16.6 / 16.7 | 19.9 / 17.0 / 20.4 / 18.2 | Q / PTB / Q / Q | 84 / 87 / 93 / 87 | no | 1311 / 1394 / 1395 / 1373 | 4 of 4 | 4 of 4 | 4 of 4 |
| live-gate0.33-cap2-reoff-capdrop | BELOW R0'S TAIL, not LOWER than a random refusal | 1 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 4 of 4 | 4 of 4 | 10.6 / 12.6 / 10.3 / 10.9 | 13.7 / 15.7 / 14.5 / 14.0 | 12.0 / 13.2 / 11.9 / 12.7 | 19.9 / 17.0 / 20.4 / 18.2 | PTB / PTB / PTB / PTB | 61 / 50 / 55 / 52 | no | 1082 / 1136 / 1131 / 1118 | 4 of 4 | 4 of 4 | 4 of 4 |
| live-gate0.33-capnone-reon | no null (more fills than L1): tail not below R0's at 4 of 4 | no null | no null | no null | no null | no null | 1 of 4 | 1 of 4 | 13.7 / 15.7 / 14.1 / 14.0 | 13.7 / 15.7 / 14.5 / 14.0 | 20.0 / 17.0 / 20.4 / 17.7 | 19.9 / 17.0 / 20.4 / 18.2 | LYN / PTB / Q / PTB | 139 / 118 / 129 / 118 | yes | 1726 / 1854 / 1914 / 1858 | 4 of 4 | 4 of 4 | 4 of 4 |
| live-gate0.33-cap6-reon | no null (more fills than L1): tail not below R0's at 4 of 4 | no null | no null | no null | no null | no null | 1 of 4 | 1 of 4 | 13.7 / 15.7 / 14.1 / 14.1 | 13.7 / 15.7 / 14.5 / 14.0 | 20.0 / 17.0 / 20.4 / 16.7 | 19.9 / 17.0 / 20.4 / 18.2 | LYN / PTB / Q / Q | 132 / 114 / 125 / 112 | yes | 1716 / 1846 / 1904 / 1847 | 4 of 4 | 4 of 4 | 4 of 4 |
| live-gate0.33-cap4-reon | no null (more fills than L1): tail not below R0's at 4 of 4 | no null | no null | no null | no null | no null | 1 of 4 | 2 of 4 | 14.1 / 16.2 / 13.3 / 14.2 | 13.7 / 15.7 / 14.5 / 14.0 | 20.0 / 17.1 / 16.6 / 16.7 | 19.9 / 17.0 / 20.4 / 18.2 | PTB / PTB / Q / Q | 119 / 102 / 114 / 99 | yes | 1665 / 1794 / 1844 / 1786 | 4 of 4 | 4 of 4 | 4 of 4 |
| live-gate0.33-cap2-reon | no null (more fills than L1): BELOW R0'S TAIL | no null | no null | no null | no null | no null | 4 of 4 | 4 of 4 | 10.8 / 12.6 / 10.3 / 10.9 | 13.7 / 15.7 / 14.5 / 14.0 | 14.4 / 13.2 / 11.9 / 12.7 | 19.9 / 17.0 / 20.4 / 18.2 | PTB / PTB / PTB / Q | 80 / 59 / 70 / 55 | no | 1370 / 1447 / 1492 / 1451 | 4 of 4 | 4 of 4 | 4 of 4 |
| live-gate0.33-capnone-reoff-arm60m1k | BELOW R0'S TAIL, not LOWER than a random refusal | 0 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 4 of 4 | 4 of 4 | 3.0 / 2.8 / 1.7 / 2.2 | 13.7 / 15.7 / 14.5 / 14.0 | 6.1 / 6.1 / 8.3 / 6.1 | 19.9 / 17.0 / 20.4 / 18.2 | ARIA / Q / AKE / Q | 12 / 14 / 17 / 12 | no | 113 / 127 / 127 / 126 | 0 of 4 | 0 of 4 | 4 of 4 |
| live-gate0.33-capnone-reoff-arm180m1k | BELOW R0'S TAIL, not LOWER than a random refusal | 0 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 1 of 4 | 4 of 4 | 4 of 4 | 3.0 / 3.9 / 3.1 / 2.5 | 13.7 / 15.7 / 14.5 / 14.0 | 6.1 / 6.1 / 8.3 / 6.1 | 19.9 / 17.0 / 20.4 / 18.2 | ARIA / Q / BTR / BTR | 31 / 32 / 34 / 28 | no | 265 / 274 / 282 / 294 | 0 of 4 | 0 of 4 | 4 of 4 |
| live-gate0.33-capnone-reoff-arm360m1k | mixed | 0 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 1 of 4 | 4 of 4 | 2 of 4 | 4.4 / 4.7 / 3.2 / 3.7 | 13.7 / 15.7 / 14.5 / 14.0 | 19.9 / 15.6 / 20.4 / 16.7 | 19.9 / 17.0 / 20.4 / 18.2 | LYN / PTB / IDOL / IRYS | 53 / 46 / 56 / 52 | no | 503 / 516 / 535 / 541 | 2 of 4 | 2 of 4 | 4 of 4 |
| live-gate0.33-capnone-reoff-arm720m1k | ONLY ADDS MONEY | 4 of 4 | 0 of 4 | 1 of 4 | 0 of 4 | 4 of 4 | 4 of 4 | 2 of 4 | 9.0 / 6.9 / 5.1 / 5.9 | 13.7 / 15.7 / 14.5 / 14.0 | 19.9 / 15.6 / 20.4 / 16.7 | 19.9 / 17.0 / 20.4 / 18.2 | LYN / UAI / LIGHT / LYN | 90 / 83 / 92 / 88 | no | 885 / 926 / 944 / 925 | 4 of 4 | 4 of 4 | 4 of 4 |
| live-gate0.33-capnone-reoff-arm4320m1k | no null (more fills than L1): tail not below R0's at 4 of 4 | no null | no null | no null | no null | no null | 1 of 4 | 1 of 4 | 13.7 / 15.7 / 14.4 / 14.0 | 13.7 / 15.7 / 14.5 / 14.0 | 19.9 / 17.0 / 20.4 / 18.1 | 19.9 / 17.0 / 20.4 / 18.2 | LYN / PTB / Q / PTB | 116 / 114 / 107 / 109 | yes | 1399 / 1492 / 1494 / 1465 | 4 of 4 | 4 of 4 | 4 of 4 |
| live-gate0.33-capnone-reoff-arm1440m2k | mixed | 0 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 2 of 4 | 1 of 4 | 13.6 / 15.7 / 13.1 / 14.0 | 13.7 / 15.7 / 14.5 / 14.0 | 19.9 / 17.0 / 20.4 / 16.7 | 19.9 / 17.0 / 20.4 / 18.2 | PTB / PTB / PTB / PTB | 38 / 34 / 35 / 40 | no | 441 / 466 / 476 / 462 | 0 of 4 | 0 of 4 | 4 of 4 |
| live-gate0.33-capnone-reoff-arm1440m3k | mixed | 0 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 4 of 4 | 2 of 4 | 12.0 / 11.5 / 11.4 / 12.3 | 13.7 / 15.7 / 14.5 / 14.0 | 19.9 / 15.6 / 20.4 / 16.7 | 19.9 / 17.0 / 20.4 / 18.2 | PTB / PTB / PTB / PTB | 13 / 7 / 7 / 6 | no | 149 / 141 / 153 / 153 | 0 of 4 | 0 of 4 | 4 of 4 |

## C. the tail rule per phase and cell (episode-level null; «LOWER» = below the null's p5 on (i) or (ii) without the coin named; reference L1 then L0)

| phase ms | cell | reference | without | refused | (i) episodes < -2 %: obs / p5 / p50 | (ii) ten worst, pp: obs / p5 / p50 | LOWER | (iii) book dd %: obs / p5 / p50 | money $: obs / p95 | money above p95 |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | live-gate0.33-cap6-reoff | L1 | UAI | 0.5 % | 16 / 15 / 16 | 44.6 / 44.1 / 44.6 | no | 11.6 / 8.8 / 9.0 | 2450 / 2651 | no |
| 0 | live-gate0.33-cap6-reoff | L1 | LYN | 0.5 % | 14 / 13 / 14 | 43.0 / 42.4 / 43.0 | no | 11.6 / 8.8 / 9.0 | 2733 / 2930 | no |
| 0 | live-gate0.33-cap6-reoff | L0 | UAI | 32.4 % | 16 / 15 / 20 | 44.6 / 46.7 / 64.0 | yes | 11.6 / 10.6 / 29.5 | 2450 / 2993 | no |
| 0 | live-gate0.33-cap4-reoff | L1 | UAI | 3.2 % | 16 / 14 / 16 | 44.3 / 40.7 / 44.6 | no | 14.4 / 7.7 / 9.0 | 2187 / 2706 | no |
| 0 | live-gate0.33-cap4-reoff | L1 | LYN | 3.2 % | 14 / 12 / 14 | 42.7 / 38.8 / 43.0 | no | 14.4 / 7.7 / 9.0 | 2436 / 3001 | no |
| 0 | live-gate0.33-cap4-reoff | L0 | UAI | 34.3 % | 16 / 15 / 19 | 44.3 / 45.9 / 63.4 | yes | 14.4 / 10.6 / 29.1 | 2187 / 2952 | no |
| 0 | live-gate0.33-cap2-reoff | L1 | UAI | 19.2 % | 13 / 10 / 13 | 32.8 / 34.2 / 41.4 | yes | 15.8 / 5.9 / 9.0 | 1642 / 2551 | no |
| 0 | live-gate0.33-cap2-reoff | L1 | LYN | 19.2 % | 11 / 9 / 11 | 32.5 / 31.4 / 39.7 | no | 15.8 / 5.9 / 9.0 | 1836 / 2816 | no |
| 0 | live-gate0.33-cap2-reoff | L0 | UAI | 45.1 % | 13 / 12 / 16 | 32.8 / 39.2 / 57.4 | yes | 15.8 / 9.7 / 26.5 | 1642 / 2602 | no |
| 0 | live-gate0.33-cap6-reoff-capdrop | L1 | UAI | 0.5 % | 16 / 15 / 16 | 44.6 / 44.1 / 44.6 | no | 11.6 / 8.8 / 9.0 | 2450 / 2651 | no |
| 0 | live-gate0.33-cap6-reoff-capdrop | L1 | LYN | 0.5 % | 14 / 13 / 14 | 43.0 / 42.4 / 43.0 | no | 11.6 / 8.8 / 9.0 | 2733 / 2930 | no |
| 0 | live-gate0.33-cap6-reoff-capdrop | L0 | UAI | 32.4 % | 16 / 15 / 20 | 44.6 / 46.7 / 64.0 | yes | 11.6 / 10.6 / 29.5 | 2450 / 2993 | no |
| 0 | live-gate0.33-cap4-reoff-capdrop | L1 | UAI | 3.4 % | 16 / 14 / 16 | 44.3 / 40.7 / 44.6 | no | 14.9 / 7.7 / 9.0 | 2164 / 2706 | no |
| 0 | live-gate0.33-cap4-reoff-capdrop | L1 | LYN | 3.4 % | 14 / 12 / 14 | 42.7 / 38.7 / 43.0 | no | 14.9 / 7.7 / 9.0 | 2414 / 3007 | no |
| 0 | live-gate0.33-cap4-reoff-capdrop | L0 | UAI | 34.4 % | 16 / 15 / 19 | 44.3 / 45.9 / 63.4 | yes | 14.9 / 10.6 / 29.1 | 2164 / 2947 | no |
| 0 | live-gate0.33-cap2-reoff-capdrop | L1 | UAI | 20.3 % | 13 / 10 / 13 | 32.8 / 33.7 / 41.2 | yes | 16.5 / 5.8 / 9.0 | 1564 / 2531 | no |
| 0 | live-gate0.33-cap2-reoff-capdrop | L1 | LYN | 20.3 % | 11 / 9 / 11 | 32.5 / 31.1 / 39.0 | no | 16.5 / 5.8 / 9.0 | 1757 / 2791 | no |
| 0 | live-gate0.33-cap2-reoff-capdrop | L0 | UAI | 45.8 % | 13 / 12 / 16 | 32.8 / 38.7 / 56.9 | yes | 16.5 / 9.9 / 26.0 | 1564 / 2570 | no |
| 0 | live-gate0.33-capnone-reon | L1 | - | no null (no fewer fills than the reference) |  |  |  |  |  |  |
| 0 | live-gate0.33-capnone-reon | L0 | UAI | 13.6 % | 18 / 22 / 25 | 45.2 / 57.7 / 74.3 | yes | 8.4 / 14.4 / 32.6 | 3571 / 3250 | yes |
| 0 | live-gate0.33-cap6-reon | L1 | - | no null (no fewer fills than the reference) |  |  |  |  |  |  |
| 0 | live-gate0.33-cap6-reon | L0 | UAI | 14.1 % | 18 / 22 / 25 | 45.2 / 56.7 / 74.3 | yes | 10.8 / 14.4 / 32.6 | 3402 / 3238 | yes |
| 0 | live-gate0.33-cap4-reon | L1 | - | no null (no fewer fills than the reference) |  |  |  |  |  |  |
| 0 | live-gate0.33-cap4-reon | L0 | UAI | 16.7 % | 18 / 21 / 24 | 45.1 / 55.2 / 72.7 | yes | 13.9 / 12.1 / 32.4 | 3066 / 3219 | no |
| 0 | live-gate0.33-cap2-reon | L1 | - | no null (no fewer fills than the reference) |  |  |  |  |  |  |
| 0 | live-gate0.33-cap2-reon | L0 | UAI | 31.4 % | 14 / 16 / 20 | 33.4 / 47.2 / 64.5 | yes | 12.7 / 10.6 / 29.7 | 2066 / 3033 | no |
| 0 | live-gate0.33-capnone-reoff-arm60m1k | L1 | UAI | 91.7 % | 2 / 0 / 1 | 9.2 / 2.9 / 7.7 | no | 4.5 / 1.3 / 4.2 | 305 / 503 | no |
| 0 | live-gate0.33-capnone-reoff-arm60m1k | L1 | LYN | 91.7 % | 2 / 0 / 1 | 9.2 / 2.5 / 7.2 | no | 4.5 / 1.3 / 4.2 | 310 / 536 | no |
| 0 | live-gate0.33-capnone-reoff-arm60m1k | L0 | UAI | 94.3 % | 2 / 0 / 1 | 9.2 / 2.6 / 8.9 | no | 4.5 / 1.2 / 5.6 | 305 / 539 | no |
| 0 | live-gate0.33-capnone-reoff-arm180m1k | L1 | UAI | 80.5 % | 3 / 1 / 3 | 13.7 / 9.1 / 17.3 | no | 5.2 / 2.3 / 6.4 | 797 / 933 | no |
| 0 | live-gate0.33-capnone-reoff-arm180m1k | L1 | LYN | 80.5 % | 3 / 0 / 3 | 13.7 / 8.2 / 15.7 | no | 5.2 / 2.3 / 6.4 | 807 / 993 | no |
| 0 | live-gate0.33-capnone-reoff-arm180m1k | L0 | UAI | 86.7 % | 3 / 1 / 4 | 13.7 / 9.5 / 21.1 | no | 5.2 / 3.0 / 10.7 | 797 / 1010 | no |
| 0 | live-gate0.33-capnone-reoff-arm360m1k | L1 | UAI | 62.9 % | 5 / 3 / 6 | 21.8 / 17.4 / 27.1 | no | 4.3 / 3.2 / 8.4 | 1359 / 1504 | no |
| 0 | live-gate0.33-capnone-reoff-arm360m1k | L1 | LYN | 62.9 % | 4 / 2 / 5 | 18.3 / 16.1 / 25.3 | no | 4.3 / 3.2 / 8.4 | 1528 / 1635 | no |
| 0 | live-gate0.33-capnone-reoff-arm360m1k | L0 | UAI | 74.8 % | 5 / 4 / 7 | 21.8 / 20.3 / 35.2 | no | 4.3 / 4.9 / 15.4 | 1359 / 1578 | no |
| 0 | live-gate0.33-capnone-reoff-arm720m1k | L1 | UAI | 34.8 % | 9 / 7 / 10 | 26.7 / 28.9 / 37.2 | yes | 7.0 / 4.7 / 8.9 | 2321 / 2264 | yes |
| 0 | live-gate0.33-capnone-reoff-arm720m1k | L1 | LYN | 34.8 % | 8 / 6 / 9 | 27.0 / 26.1 / 35.2 | no | 7.0 / 4.7 / 8.9 | 2372 / 2469 | no |
| 0 | live-gate0.33-capnone-reoff-arm720m1k | L0 | UAI | 55.7 % | 9 / 8 / 13 | 26.7 / 33.4 / 50.6 | yes | 7.0 / 8.4 / 22.0 | 2321 / 2286 | yes |
| 0 | live-gate0.33-capnone-reoff-arm4320m1k | L1 | - | no null (no fewer fills than the reference) |  |  |  |  |  |  |
| 0 | live-gate0.33-capnone-reoff-arm4320m1k | L0 | UAI | 30.0 % | 16 / 16 / 20 | 44.6 / 47.5 / 65.5 | yes | 6.8 / 10.7 / 30.1 | 2995 / 3058 | no |
| 0 | live-gate0.33-capnone-reoff-arm1440m2k | L1 | UAI | 67.5 % | 6 / 2 / 5 | 32.2 / 15.6 / 24.9 | no | 10.3 / 3.0 / 8.0 | 973 / 1353 | no |
| 0 | live-gate0.33-capnone-reoff-arm1440m2k | L1 | LYN | 67.5 % | 5 / 2 / 4 | 27.9 / 14.3 / 23.1 | no | 10.3 / 3.0 / 8.0 | 1207 / 1494 | no |
| 0 | live-gate0.33-capnone-reoff-arm1440m2k | L0 | UAI | 77.9 % | 6 / 3 / 6 | 32.2 / 17.9 / 32.2 | no | 10.3 / 4.3 / 14.8 | 973 / 1405 | no |
| 0 | live-gate0.33-capnone-reoff-arm1440m3k | L1 | UAI | 89.0 % | 3 / 0 / 2 | 20.4 / 4.1 / 10.4 | no | 8.6 / 1.5 / 4.8 | 328 / 616 | no |
| 0 | live-gate0.33-capnone-reoff-arm1440m3k | L1 | LYN | 89.0 % | 3 / 0 / 1 | 20.4 / 3.5 / 9.6 | no | 8.6 / 1.5 / 4.8 | 341 / 684 | no |
| 0 | live-gate0.33-capnone-reoff-arm1440m3k | L0 | UAI | 92.5 % | 3 / 0 / 2 | 20.4 / 4.1 / 12.2 | no | 8.6 / 1.8 / 6.6 | 328 / 673 | no |
| 250 | live-gate0.33-cap6-reoff | L1 | UAI | 0.5 % | 13 / 12 / 13 | 37.1 / 37.1 / 37.1 | no | 10.3 / 9.3 / 9.4 | 2943 / 3106 | no |
| 250 | live-gate0.33-cap6-reoff | L1 | PTB | 0.5 % | 11 / 10 / 11 | 35.2 / 35.2 / 35.2 | no | 10.3 / 9.3 / 9.4 | 3313 / 3471 | no |
| 250 | live-gate0.33-cap6-reoff | L0 | UAI | 31.0 % | 13 / 11 / 15 | 37.1 / 40.0 / 56.7 | yes | 10.3 / 12.0 / 31.9 | 2943 / 3634 | no |
| 250 | live-gate0.33-cap4-reoff | L1 | UAI | 3.0 % | 13 / 11 / 13 | 37.3 / 35.0 / 37.1 | no | 12.9 / 7.9 / 9.4 | 2670 / 3153 | no |
| 250 | live-gate0.33-cap4-reoff | L1 | PTB | 3.0 % | 11 / 9 / 11 | 35.0 / 32.8 / 35.2 | no | 12.9 / 7.9 / 9.4 | 2976 / 3536 | no |
| 250 | live-gate0.33-cap4-reoff | L0 | UAI | 32.7 % | 13 / 11 / 14 | 37.3 / 39.4 / 55.7 | yes | 12.9 / 11.7 / 31.1 | 2670 / 3563 | no |
| 250 | live-gate0.33-cap2-reoff | L1 | UAI | 18.8 % | 10 / 8 / 11 | 29.7 / 29.1 / 35.1 | no | 14.5 / 5.9 / 9.2 | 1595 / 2901 | no |
| 250 | live-gate0.33-cap2-reoff | L1 | PTB | 18.8 % | 9 / 7 / 9 | 27.5 / 27.0 / 32.9 | no | 14.5 / 5.9 / 9.2 | 1834 / 3266 | no |
| 250 | live-gate0.33-cap2-reoff | L0 | UAI | 43.7 % | 10 / 8 / 12 | 29.7 / 34.1 / 50.9 | yes | 14.5 / 9.8 / 27.4 | 1595 / 3158 | no |
| 250 | live-gate0.33-cap6-reoff-capdrop | L1 | UAI | 0.5 % | 13 / 12 / 13 | 37.1 / 37.1 / 37.1 | no | 10.3 / 9.3 / 9.4 | 2943 / 3106 | no |
| 250 | live-gate0.33-cap6-reoff-capdrop | L1 | PTB | 0.5 % | 11 / 10 / 11 | 35.2 / 35.2 / 35.2 | no | 10.3 / 9.3 / 9.4 | 3313 / 3471 | no |
| 250 | live-gate0.33-cap6-reoff-capdrop | L0 | UAI | 31.0 % | 13 / 11 / 15 | 37.1 / 40.0 / 56.7 | yes | 10.3 / 12.0 / 31.9 | 2943 / 3634 | no |
| 250 | live-gate0.33-cap4-reoff-capdrop | L1 | UAI | 3.1 % | 13 / 11 / 13 | 37.3 / 35.0 / 37.1 | no | 12.9 / 7.9 / 9.4 | 2657 / 3153 | no |
| 250 | live-gate0.33-cap4-reoff-capdrop | L1 | PTB | 3.1 % | 11 / 9 / 11 | 35.0 / 32.8 / 35.2 | no | 12.9 / 7.9 / 9.4 | 2962 / 3531 | no |
| 250 | live-gate0.33-cap4-reoff-capdrop | L0 | UAI | 32.8 % | 13 / 11 / 14 | 37.3 / 39.4 / 55.7 | yes | 12.9 / 11.7 / 30.9 | 2657 / 3563 | no |
| 250 | live-gate0.33-cap2-reoff-capdrop | L1 | UAI | 21.0 % | 10 / 8 / 10 | 29.7 / 28.3 / 34.7 | no | 15.0 / 5.4 / 9.1 | 1529 / 2838 | no |
| 250 | live-gate0.33-cap2-reoff-capdrop | L1 | PTB | 21.0 % | 9 / 6 / 9 | 27.5 / 26.6 / 32.5 | no | 15.0 / 5.4 / 9.1 | 1768 / 3194 | no |
| 250 | live-gate0.33-cap2-reoff-capdrop | L0 | UAI | 45.2 % | 10 / 8 / 12 | 29.7 / 33.6 / 49.9 | yes | 15.0 / 9.8 / 26.7 | 1529 / 3097 | no |
| 250 | live-gate0.33-capnone-reon | L1 | - | no null (no fewer fills than the reference) |  |  |  |  |  |  |
| 250 | live-gate0.33-capnone-reon | L0 | UAI | 10.6 % | 13 / 16 / 19 | 42.1 / 53.8 / 66.5 | yes | 8.4 / 18.0 / 36.0 | 3589 / 4160 | no |
| 250 | live-gate0.33-cap6-reon | L1 | - | no null (no fewer fills than the reference) |  |  |  |  |  |  |
| 250 | live-gate0.33-cap6-reon | L0 | UAI | 11.0 % | 13 / 16 / 19 | 42.1 / 52.9 / 66.5 | yes | 9.2 / 18.1 / 36.0 | 3477 / 4155 | no |
| 250 | live-gate0.33-cap4-reon | L1 | - | no null (no fewer fills than the reference) |  |  |  |  |  |  |
| 250 | live-gate0.33-cap4-reon | L0 | UAI | 13.5 % | 13 / 15 / 18 | 40.8 / 51.2 / 65.8 | yes | 11.6 / 17.4 / 35.7 | 3114 / 4067 | no |
| 250 | live-gate0.33-cap2-reon | L1 | - | no null (no fewer fills than the reference) |  |  |  |  |  |  |
| 250 | live-gate0.33-cap2-reon | L0 | UAI | 30.2 % | 10 / 11 / 15 | 29.9 / 40.9 / 56.9 | yes | 15.0 / 13.1 / 32.3 | 1810 / 3669 | no |
| 250 | live-gate0.33-capnone-reoff-arm60m1k | L1 | UAI | 91.2 % | 1 / 0 / 1 | 9.3 / 3.5 / 8.3 | no | 4.2 / 1.2 / 4.2 | 438 / 565 | no |
| 250 | live-gate0.33-capnone-reoff-arm60m1k | L1 | PTB | 91.2 % | 1 / 0 / 1 | 9.3 / 3.3 / 7.6 | no | 4.2 / 1.2 / 4.2 | 438 / 621 | no |
| 250 | live-gate0.33-capnone-reoff-arm60m1k | L0 | UAI | 93.9 % | 1 / 0 / 1 | 9.3 / 2.6 / 8.3 | no | 4.2 / 1.0 / 5.8 | 438 / 644 | no |
| 250 | live-gate0.33-capnone-reoff-arm180m1k | L1 | UAI | 80.9 % | 1 / 0 / 2 | 11.3 / 8.6 / 15.5 | no | 6.6 / 2.2 / 5.7 | 967 / 1009 | no |
| 250 | live-gate0.33-capnone-reoff-arm180m1k | L1 | PTB | 80.9 % | 1 / 0 / 2 | 11.3 / 8.0 / 14.1 | no | 6.6 / 2.2 / 5.7 | 955 / 1116 | no |
| 250 | live-gate0.33-capnone-reoff-arm180m1k | L0 | UAI | 86.8 % | 1 / 0 / 3 | 11.3 / 8.4 / 17.6 | no | 6.6 / 2.6 / 11.2 | 967 / 1129 | no |
| 250 | live-gate0.33-capnone-reoff-arm360m1k | L1 | UAI | 64.1 % | 3 / 2 / 5 | 18.0 / 15.8 / 23.1 | no | 3.6 / 3.2 / 7.7 | 1414 / 1609 | no |
| 250 | live-gate0.33-capnone-reoff-arm360m1k | L1 | PTB | 64.1 % | 2 / 1 / 4 | 15.5 / 14.1 / 21.3 | no | 3.6 / 3.2 / 7.7 | 1535 / 1770 | no |
| 250 | live-gate0.33-capnone-reoff-arm360m1k | L0 | UAI | 75.1 % | 3 / 2 / 5 | 18.0 / 17.0 / 30.3 | no | 3.6 / 5.0 / 15.5 | 1414 / 1708 | no |
| 250 | live-gate0.33-capnone-reoff-arm720m1k | L1 | UAI | 35.6 % | 7 / 5 / 8 | 24.0 / 24.6 / 31.6 | yes | 7.8 / 4.4 / 9.0 | 2532 / 2464 | yes |
| 250 | live-gate0.33-capnone-reoff-arm720m1k | L1 | PTB | 35.6 % | 7 / 5 / 7 | 28.0 / 23.0 / 29.2 | no | 7.8 / 4.4 / 9.0 | 2489 / 2801 | no |
| 250 | live-gate0.33-capnone-reoff-arm720m1k | L0 | UAI | 55.3 % | 7 / 6 / 9 | 24.0 / 28.1 / 44.2 | yes | 7.8 / 9.0 / 23.3 | 2532 / 2657 | no |
| 250 | live-gate0.33-capnone-reoff-arm4320m1k | L1 | - | no null (no fewer fills than the reference) |  |  |  |  |  |  |
| 250 | live-gate0.33-capnone-reoff-arm4320m1k | L0 | UAI | 28.0 % | 13 / 12 / 15 | 37.1 / 41.9 / 57.7 | yes | 8.4 / 14.0 / 33.0 | 3478 / 3701 | no |
| 250 | live-gate0.33-capnone-reoff-arm1440m2k | L1 | UAI | 67.6 % | 6 / 2 / 4 | 30.6 / 14.4 / 21.9 | no | 9.1 / 3.1 / 7.4 | 1035 / 1463 | no |
| 250 | live-gate0.33-capnone-reoff-arm1440m2k | L1 | PTB | 67.6 % | 3 / 1 / 4 | 19.0 / 13.1 / 20.0 | no | 9.1 / 3.1 / 7.4 | 1509 / 1657 | no |
| 250 | live-gate0.33-capnone-reoff-arm1440m2k | L0 | UAI | 77.5 % | 6 / 2 / 5 | 30.6 / 15.0 / 27.7 | no | 9.1 / 4.4 / 14.7 | 1035 / 1637 | no |
| 250 | live-gate0.33-capnone-reoff-arm1440m3k | L1 | UAI | 90.2 % | 3 / 0 / 1 | 20.5 / 4.2 / 9.2 | no | 7.3 / 1.3 / 4.5 | 215 / 599 | no |
| 250 | live-gate0.33-capnone-reoff-arm1440m3k | L1 | PTB | 90.2 % | 1 / 0 / 1 | 10.2 / 3.8 / 8.4 | no | 7.3 / 1.3 / 4.5 | 469 / 668 | no |
| 250 | live-gate0.33-capnone-reoff-arm1440m3k | L0 | UAI | 93.2 % | 3 / 0 / 1 | 20.5 / 3.1 / 9.3 | no | 7.3 / 1.2 / 6.1 | 215 / 693 | no |
| 500 | live-gate0.33-cap6-reoff | L1 | UAI | 0.6 % | 15 / 14 / 15 | 43.2 / 43.4 / 43.8 | yes | 10.7 / 9.2 / 9.6 | 3272 / 3403 | no |
| 500 | live-gate0.33-cap6-reoff | L1 | Q | 0.6 % | 13 / 12 / 13 | 40.3 / 40.2 / 40.8 | no | 10.7 / 9.2 / 9.6 | 2950 / 3044 | no |
| 500 | live-gate0.33-cap6-reoff | L0 | UAI | 31.6 % | 15 / 16 / 20 | 43.2 / 57.2 / 73.7 | yes | 10.7 / 14.9 / 35.0 | 3272 / 2926 | yes |
| 500 | live-gate0.33-cap4-reoff | L1 | UAI | 3.4 % | 15 / 13 / 15 | 41.7 / 40.3 / 43.8 | no | 12.4 / 6.5 / 9.6 | 3097 / 3420 | no |
| 500 | live-gate0.33-cap4-reoff | L1 | Q | 3.4 % | 13 / 11 / 13 | 39.0 / 37.6 / 40.8 | no | 12.4 / 6.5 / 9.6 | 2709 / 3075 | no |
| 500 | live-gate0.33-cap4-reoff | L0 | UAI | 33.5 % | 15 / 16 / 20 | 41.7 / 55.7 / 72.6 | yes | 12.4 / 13.7 / 34.7 | 3097 / 2872 | yes |
| 500 | live-gate0.33-cap2-reoff | L1 | UAI | 20.1 % | 11 / 9 / 12 | 36.8 / 34.5 / 40.9 | no | 17.4 / 5.8 / 9.1 | 1942 / 3117 | no |
| 500 | live-gate0.33-cap2-reoff | L1 | Q | 20.1 % | 10 / 8 / 10 | 36.7 / 30.4 / 37.5 | no | 17.4 / 5.8 / 9.1 | 1681 / 2824 | no |
| 500 | live-gate0.33-cap2-reoff | L0 | UAI | 45.0 % | 11 / 12 / 16 | 36.8 / 48.6 / 65.3 | yes | 17.4 / 11.8 / 30.8 | 1942 / 2595 | no |
| 500 | live-gate0.33-cap6-reoff-capdrop | L1 | UAI | 0.6 % | 15 / 14 / 15 | 43.2 / 43.4 / 43.8 | yes | 10.7 / 9.2 / 9.6 | 3272 / 3403 | no |
| 500 | live-gate0.33-cap6-reoff-capdrop | L1 | Q | 0.6 % | 13 / 12 / 13 | 40.3 / 40.2 / 40.8 | no | 10.7 / 9.2 / 9.6 | 2950 / 3044 | no |
| 500 | live-gate0.33-cap6-reoff-capdrop | L0 | UAI | 31.6 % | 15 / 16 / 20 | 43.2 / 57.2 / 73.7 | yes | 10.7 / 14.9 / 35.0 | 3272 / 2926 | yes |
| 500 | live-gate0.33-cap4-reoff-capdrop | L1 | UAI | 3.7 % | 15 / 13 / 15 | 41.7 / 40.0 / 43.8 | no | 12.4 / 6.5 / 9.6 | 3082 / 3427 | no |
| 500 | live-gate0.33-cap4-reoff-capdrop | L1 | Q | 3.7 % | 13 / 11 / 13 | 39.0 / 37.1 / 40.8 | no | 12.4 / 6.5 / 9.6 | 2702 / 3076 | no |
| 500 | live-gate0.33-cap4-reoff-capdrop | L0 | UAI | 33.7 % | 15 / 16 / 20 | 41.7 / 55.5 / 72.5 | yes | 12.4 / 13.7 / 34.5 | 3082 / 2871 | yes |
| 500 | live-gate0.33-cap2-reoff-capdrop | L1 | UAI | 21.9 % | 11 / 9 / 12 | 36.7 / 33.8 / 40.2 | no | 17.7 / 5.7 / 8.9 | 1817 / 3068 | no |
| 500 | live-gate0.33-cap2-reoff-capdrop | L1 | Q | 21.9 % | 10 / 7 / 10 | 36.6 / 29.7 / 37.0 | no | 17.7 / 5.7 / 8.9 | 1594 / 2787 | no |
| 500 | live-gate0.33-cap2-reoff-capdrop | L0 | UAI | 46.3 % | 11 / 12 / 16 | 36.7 / 47.4 / 64.5 | yes | 17.7 / 11.8 / 30.6 | 1817 / 2569 | no |
| 500 | live-gate0.33-capnone-reon | L1 | - | no null (no fewer fills than the reference) |  |  |  |  |  |  |
| 500 | live-gate0.33-capnone-reon | L0 | UAI | 9.1 % | 17 / 24 / 27 | 47.3 / 74.9 / 87.0 | yes | 8.4 / 18.0 / 37.1 | 4281 / 3264 | yes |
| 500 | live-gate0.33-cap6-reon | L1 | - | no null (no fewer fills than the reference) |  |  |  |  |  |  |
| 500 | live-gate0.33-cap6-reon | L0 | UAI | 9.5 % | 17 / 24 / 27 | 46.8 / 73.9 / 86.7 | yes | 10.3 / 18.5 / 37.1 | 4154 / 3296 | yes |
| 500 | live-gate0.33-cap4-reon | L1 | - | no null (no fewer fills than the reference) |  |  |  |  |  |  |
| 500 | live-gate0.33-cap4-reon | L0 | UAI | 12.4 % | 17 / 23 / 26 | 45.8 / 70.5 / 85.0 | yes | 12.3 / 18.1 / 37.3 | 3782 / 3213 | yes |
| 500 | live-gate0.33-cap2-reon | L1 | - | no null (no fewer fills than the reference) |  |  |  |  |  |  |
| 500 | live-gate0.33-cap2-reon | L0 | UAI | 29.1 % | 12 / 17 / 21 | 38.1 / 58.5 / 75.1 | yes | 16.6 / 15.7 / 35.5 | 2333 / 3007 | no |
| 500 | live-gate0.33-capnone-reoff-arm60m1k | L1 | UAI | 91.2 % | 0 / 0 / 1 | 8.2 / 3.4 / 8.7 | no | 2.5 / 1.1 / 4.3 | 550 / 613 | no |
| 500 | live-gate0.33-capnone-reoff-arm60m1k | L1 | Q | 91.2 % | 0 / 0 / 1 | 7.3 / 2.7 / 7.4 | no | 2.5 / 1.1 / 4.3 | 569 / 547 | yes |
| 500 | live-gate0.33-capnone-reoff-arm60m1k | L0 | UAI | 94.0 % | 0 / 0 / 2 | 8.2 / 2.8 / 10.7 | no | 2.5 / 1.3 / 6.7 | 550 / 602 | no |
| 500 | live-gate0.33-capnone-reoff-arm180m1k | L1 | UAI | 80.5 % | 1 / 1 / 3 | 13.5 / 8.9 / 17.1 | no | 3.0 / 2.1 / 6.0 | 1137 / 1101 | yes |
| 500 | live-gate0.33-capnone-reoff-arm180m1k | L1 | Q | 80.5 % | 1 / 0 / 2 | 12.5 / 7.8 / 14.9 | no | 3.0 / 2.1 / 6.0 | 1059 / 998 | yes |
| 500 | live-gate0.33-capnone-reoff-arm180m1k | L0 | UAI | 86.6 % | 1 / 1 / 4 | 13.5 / 11.2 / 23.9 | no | 3.0 / 3.8 / 12.5 | 1137 / 1015 | yes |
| 500 | live-gate0.33-capnone-reoff-arm360m1k | L1 | UAI | 63.1 % | 3 / 3 / 5 | 19.1 / 18.0 / 26.6 | no | 3.6 / 3.5 / 7.1 | 1848 / 1772 | yes |
| 500 | live-gate0.33-capnone-reoff-arm360m1k | L1 | Q | 63.1 % | 3 / 2 / 5 | 18.9 / 15.7 / 24.0 | no | 3.6 / 3.5 / 7.1 | 1572 / 1590 | no |
| 500 | live-gate0.33-capnone-reoff-arm360m1k | L0 | UAI | 74.6 % | 3 / 4 / 8 | 19.1 / 24.1 / 41.0 | yes | 3.6 / 7.4 / 18.5 | 1848 / 1564 | yes |
| 500 | live-gate0.33-capnone-reoff-arm720m1k | L1 | UAI | 34.8 % | 7 / 7 / 10 | 26.4 / 28.8 / 37.3 | yes | 5.7 / 5.3 / 8.4 | 3071 / 2719 | yes |
| 500 | live-gate0.33-capnone-reoff-arm720m1k | L1 | Q | 34.8 % | 8 / 6 / 8 | 29.5 / 25.8 / 33.8 | no | 5.7 / 5.3 / 8.4 | 2266 / 2452 | no |
| 500 | live-gate0.33-capnone-reoff-arm720m1k | L0 | UAI | 55.2 % | 7 / 9 / 13 | 26.4 / 40.6 / 58.6 | yes | 5.7 / 11.3 / 27.1 | 3071 / 2199 | yes |
| 500 | live-gate0.33-capnone-reoff-arm4320m1k | L1 | - | no null (no fewer fills than the reference) |  |  |  |  |  |  |
| 500 | live-gate0.33-capnone-reoff-arm4320m1k | L0 | UAI | 29.0 % | 15 / 17 / 21 | 43.8 / 58.6 / 75.1 | yes | 8.8 / 15.7 / 35.5 | 3559 / 3017 | yes |
| 500 | live-gate0.33-capnone-reoff-arm1440m2k | L1 | UAI | 67.1 % | 8 / 2 / 5 | 31.4 / 16.2 / 24.7 | no | 8.5 / 3.3 / 7.0 | 1162 / 1616 | no |
| 500 | live-gate0.33-capnone-reoff-arm1440m2k | L1 | Q | 67.1 % | 7 / 2 / 4 | 28.8 / 14.2 / 22.4 | no | 8.5 / 3.3 / 7.0 | 960 / 1440 | no |
| 500 | live-gate0.33-capnone-reoff-arm1440m2k | L0 | UAI | 77.4 % | 8 / 3 / 7 | 31.4 / 20.0 / 37.2 | no | 8.5 / 6.5 / 17.3 | 1162 / 1467 | no |
| 500 | live-gate0.33-capnone-reoff-arm1440m3k | L1 | UAI | 89.4 % | 5 / 0 / 1 | 22.6 / 4.5 / 10.3 | no | 7.7 / 1.4 / 4.8 | 218 / 702 | no |
| 500 | live-gate0.33-capnone-reoff-arm1440m3k | L1 | Q | 89.4 % | 5 / 0 / 1 | 22.1 / 3.7 / 8.8 | no | 7.7 / 1.4 / 4.8 | 216 / 633 | no |
| 500 | live-gate0.33-capnone-reoff-arm1440m3k | L0 | UAI | 92.7 % | 5 / 0 / 2 | 22.6 / 4.2 / 12.9 | no | 7.7 / 1.9 / 7.9 | 218 / 689 | no |
| 750 | live-gate0.33-cap6-reoff | L1 | UAI | 0.6 % | 18 / 17 / 18 | 42.9 / 42.5 / 42.9 | no | 10.9 / 8.3 / 8.4 | 3035 / 3225 | no |
| 750 | live-gate0.33-cap6-reoff | L1 | PTB | 0.6 % | 16 / 15 / 16 | 42.6 / 42.3 / 42.6 | no | 10.9 / 8.3 / 8.4 | 3418 / 3601 | no |
| 750 | live-gate0.33-cap6-reoff | L0 | UAI | 30.5 % | 18 / 16 / 20 | 42.9 / 49.3 / 64.2 | yes | 10.9 / 12.4 / 28.5 | 3035 / 3459 | no |
| 750 | live-gate0.33-cap4-reoff | L1 | UAI | 3.7 % | 18 / 16 / 18 | 42.7 / 40.2 / 42.9 | no | 13.5 / 5.8 / 8.5 | 2779 / 3281 | no |
| 750 | live-gate0.33-cap4-reoff | L1 | PTB | 3.7 % | 16 / 14 / 16 | 41.8 / 40.1 / 42.6 | no | 13.5 / 5.8 / 8.5 | 3097 / 3672 | no |
| 750 | live-gate0.33-cap4-reoff | L0 | UAI | 32.7 % | 18 / 15 / 20 | 42.7 / 48.2 / 63.7 | yes | 13.5 / 12.4 / 27.3 | 2779 / 3391 | no |
| 750 | live-gate0.33-cap2-reoff | L1 | UAI | 20.0 % | 15 / 12 / 14 | 36.9 / 36.2 / 40.8 | no | 15.5 / 5.5 / 8.4 | 1755 / 3004 | no |
| 750 | live-gate0.33-cap2-reoff | L1 | PTB | 20.0 % | 14 / 10 / 13 | 35.8 / 35.5 / 40.5 | no | 15.5 / 5.5 / 8.4 | 1996 / 3335 | no |
| 750 | live-gate0.33-cap2-reoff | L0 | UAI | 44.0 % | 15 / 12 / 16 | 36.9 / 41.8 / 58.1 | yes | 15.5 / 8.5 / 24.1 | 1755 / 3069 | no |
| 750 | live-gate0.33-cap6-reoff-capdrop | L1 | UAI | 0.6 % | 18 / 17 / 18 | 42.9 / 42.5 / 42.9 | no | 10.9 / 8.3 / 8.4 | 3035 / 3225 | no |
| 750 | live-gate0.33-cap6-reoff-capdrop | L1 | PTB | 0.6 % | 16 / 15 / 16 | 42.6 / 42.3 / 42.6 | no | 10.9 / 8.3 / 8.4 | 3418 / 3601 | no |
| 750 | live-gate0.33-cap6-reoff-capdrop | L0 | UAI | 30.5 % | 18 / 16 / 20 | 42.9 / 49.3 / 64.2 | yes | 10.9 / 12.4 / 28.5 | 3035 / 3459 | no |
| 750 | live-gate0.33-cap4-reoff-capdrop | L1 | UAI | 3.9 % | 18 / 16 / 17 | 42.7 / 40.2 / 42.9 | no | 13.5 / 5.8 / 8.5 | 2756 / 3274 | no |
| 750 | live-gate0.33-cap4-reoff-capdrop | L1 | PTB | 3.9 % | 16 / 14 / 16 | 41.8 / 40.1 / 42.6 | no | 13.5 / 5.8 / 8.5 | 3074 / 3672 | no |
| 750 | live-gate0.33-cap4-reoff-capdrop | L0 | UAI | 32.8 % | 18 / 15 / 20 | 42.7 / 48.2 / 63.6 | yes | 13.5 / 12.4 / 27.3 | 2756 / 3379 | no |
| 750 | live-gate0.33-cap2-reoff-capdrop | L1 | UAI | 21.7 % | 15 / 11 / 14 | 36.9 / 35.7 / 40.4 | no | 16.3 / 5.2 / 8.3 | 1644 / 2959 | no |
| 750 | live-gate0.33-cap2-reoff-capdrop | L1 | PTB | 21.7 % | 14 / 10 / 13 | 35.8 / 34.8 / 40.2 | no | 16.3 / 5.2 / 8.3 | 1886 / 3255 | no |
| 750 | live-gate0.33-cap2-reoff-capdrop | L0 | UAI | 45.2 % | 15 / 12 / 16 | 36.9 / 41.5 / 57.5 | yes | 16.3 / 8.4 / 24.1 | 1644 / 3057 | no |
| 750 | live-gate0.33-capnone-reon | L1 | - | no null (no fewer fills than the reference) |  |  |  |  |  |  |
| 750 | live-gate0.33-capnone-reon | L0 | UAI | 9.0 % | 20 / 24 / 27 | 46.6 / 60.9 / 73.3 | yes | 7.9 / 17.2 / 29.7 | 3728 / 3926 | no |
| 750 | live-gate0.33-cap6-reon | L1 | - | no null (no fewer fills than the reference) |  |  |  |  |  |  |
| 750 | live-gate0.33-cap6-reon | L0 | UAI | 9.5 % | 20 / 24 / 26 | 46.6 / 60.8 / 73.3 | yes | 10.2 / 17.2 / 29.7 | 3535 / 3924 | no |
| 750 | live-gate0.33-cap4-reon | L1 | - | no null (no fewer fills than the reference) |  |  |  |  |  |  |
| 750 | live-gate0.33-cap4-reon | L0 | UAI | 12.5 % | 20 / 22 / 26 | 46.4 / 58.7 / 72.7 | yes | 12.9 / 17.2 / 29.7 | 3124 / 3880 | no |
| 750 | live-gate0.33-cap2-reon | L1 | - | no null (no fewer fills than the reference) |  |  |  |  |  |  |
| 750 | live-gate0.33-cap2-reon | L0 | UAI | 28.9 % | 17 / 17 / 21 | 41.3 / 50.7 / 65.2 | yes | 15.0 / 12.4 / 28.8 | 1722 / 3518 | no |
| 750 | live-gate0.33-capnone-reoff-arm60m1k | L1 | UAI | 91.2 % | 1 / 0 / 1 | 10.2 / 2.8 / 8.8 | no | 3.4 / 1.1 / 4.1 | 376 / 592 | no |
| 750 | live-gate0.33-capnone-reoff-arm60m1k | L1 | PTB | 91.2 % | 1 / 0 / 1 | 10.2 / 2.7 / 8.1 | no | 3.4 / 1.1 / 4.1 | 393 / 639 | no |
| 750 | live-gate0.33-capnone-reoff-arm60m1k | L0 | UAI | 93.8 % | 1 / 0 / 2 | 10.2 / 3.3 / 10.3 | no | 3.4 / 1.5 / 5.7 | 376 / 615 | no |
| 750 | live-gate0.33-capnone-reoff-arm180m1k | L1 | UAI | 79.4 % | 2 / 1 / 3 | 14.5 / 9.6 / 18.5 | no | 4.9 / 2.1 / 6.0 | 889 / 1113 | no |
| 750 | live-gate0.33-capnone-reoff-arm180m1k | L1 | PTB | 79.4 % | 2 / 1 / 3 | 14.5 / 8.6 / 17.1 | no | 4.9 / 2.1 / 6.0 | 895 / 1206 | no |
| 750 | live-gate0.33-capnone-reoff-arm180m1k | L0 | UAI | 85.6 % | 2 / 1 / 4 | 14.5 / 10.8 / 23.5 | no | 4.9 / 3.2 / 10.8 | 889 / 1124 | no |
| 750 | live-gate0.33-capnone-reoff-arm360m1k | L1 | UAI | 62.1 % | 4 / 3 / 7 | 20.8 / 18.6 / 28.6 | no | 3.5 / 3.2 / 7.5 | 1647 / 1756 | no |
| 750 | live-gate0.33-capnone-reoff-arm360m1k | L1 | PTB | 62.1 % | 4 / 3 / 6 | 20.3 / 17.8 / 27.2 | no | 3.5 / 3.2 / 7.5 | 1737 / 1927 | no |
| 750 | live-gate0.33-capnone-reoff-arm360m1k | L0 | UAI | 73.5 % | 4 / 4 / 8 | 20.8 / 21.3 / 37.8 | yes | 3.5 / 5.0 / 16.6 | 1647 / 1849 | no |
| 750 | live-gate0.33-capnone-reoff-arm720m1k | L1 | UAI | 35.2 % | 9 / 8 / 12 | 29.4 / 31.1 / 37.8 | yes | 6.0 / 4.7 / 7.9 | 2766 / 2620 | yes |
| 750 | live-gate0.33-capnone-reoff-arm720m1k | L1 | PTB | 35.2 % | 9 / 7 / 10 | 32.5 / 29.6 / 36.9 | no | 6.0 / 4.7 / 7.9 | 2760 / 2878 | no |
| 750 | live-gate0.33-capnone-reoff-arm720m1k | L0 | UAI | 54.7 % | 9 / 9 / 13 | 29.4 / 36.1 / 51.6 | yes | 6.0 / 7.1 / 22.3 | 2766 / 2668 | yes |
| 750 | live-gate0.33-capnone-reoff-arm4320m1k | L1 | - | no null (no fewer fills than the reference) |  |  |  |  |  |  |
| 750 | live-gate0.33-capnone-reoff-arm4320m1k | L0 | UAI | 28.3 % | 18 / 17 / 21 | 42.9 / 50.7 / 65.3 | yes | 6.4 / 12.4 / 28.8 | 3429 / 3546 | no |
| 750 | live-gate0.33-capnone-reoff-arm1440m2k | L1 | UAI | 67.6 % | 7 / 2 / 6 | 29.7 / 16.2 / 25.8 | no | 10.2 / 2.9 / 7.3 | 1248 / 1566 | no |
| 750 | live-gate0.33-capnone-reoff-arm1440m2k | L1 | PTB | 67.6 % | 4 / 2 / 5 | 20.3 / 15.1 / 24.4 | no | 10.2 / 2.9 / 7.3 | 1738 / 1738 | yes |
| 750 | live-gate0.33-capnone-reoff-arm1440m2k | L0 | UAI | 77.4 % | 7 / 3 / 7 | 29.7 / 18.5 / 33.5 | no | 10.2 / 4.5 / 15.4 | 1248 / 1594 | no |
| 750 | live-gate0.33-capnone-reoff-arm1440m3k | L1 | UAI | 89.3 % | 4 / 0 / 2 | 21.4 / 4.4 / 10.7 | no | 8.8 / 1.4 / 4.5 | 188 / 703 | no |
| 750 | live-gate0.33-capnone-reoff-arm1440m3k | L1 | PTB | 89.3 % | 1 / 0 / 1 | 11.2 / 4.1 / 9.8 | no | 8.8 / 1.4 / 4.5 | 479 / 740 | no |
| 750 | live-gate0.33-capnone-reoff-arm1440m3k | L0 | UAI | 92.5 % | 4 / 0 / 2 | 21.4 / 4.4 / 12.9 | no | 8.8 / 1.7 / 6.6 | 188 / 719 | no |

## D. the five worst episodes of every cell and phase (net of the episode in % of the coin's capital, start UTC, fills)

| phase ms | cell | five worst episodes |
|---|---|---|
| 0 | live-nogate-capnone-reoff | UAI 08.11 01:20 -31.4 % (10); Q 27.10 06:28 -16.8 % (6); UAI 05.11 02:40 -12.0 % (8); LIGHT 25.10 08:44 -12.0 % (4); SIREN 16.10 08:10 -11.6 % (10) |
| 0 | live-gate0.33-capnone-reoff | PTB 22.10 08:35 -8.1 % (5); UAI 05.11 02:40 -6.6 % (4); Q 18.10 10:37 -6.4 % (5); LYN 10.11 10:15 -5.3 % (5); LYN 12.11 19:55 -4.4 % (4) |
| 0 | live-gate0.33-cap6-reoff | PTB 22.10 08:35 -8.1 % (5); UAI 05.11 02:40 -6.6 % (4); Q 18.10 10:37 -6.4 % (5); LYN 10.11 10:15 -5.3 % (5); LYN 12.11 19:55 -4.4 % (4) |
| 0 | live-gate0.33-cap4-reoff | PTB 22.10 08:35 -8.6 % (4); UAI 05.11 02:40 -6.6 % (4); Q 18.10 10:37 -5.9 % (4); LYN 10.11 10:15 -5.3 % (4); LYN 12.11 19:55 -4.4 % (4) |
| 0 | live-gate0.33-cap2-reoff | PTB 22.10 08:35 -5.2 % (2); UAI 05.11 02:40 -4.6 % (2); Q 18.10 10:37 -4.6 % (2); LYN 10.11 10:15 -3.6 % (2); PTB 22.10 08:29 -3.4 % (2) |
| 0 | live-gate0.33-cap6-reoff-capdrop | PTB 22.10 08:35 -8.1 % (5); UAI 05.11 02:40 -6.6 % (4); Q 18.10 10:37 -6.4 % (5); LYN 10.11 10:15 -5.3 % (5); LYN 12.11 19:55 -4.4 % (4) |
| 0 | live-gate0.33-cap4-reoff-capdrop | PTB 22.10 08:35 -8.6 % (4); UAI 05.11 02:40 -6.6 % (4); Q 18.10 10:37 -5.9 % (4); LYN 10.11 10:15 -5.3 % (4); LYN 12.11 19:55 -4.4 % (4) |
| 0 | live-gate0.33-cap2-reoff-capdrop | PTB 22.10 08:35 -5.2 % (2); UAI 05.11 02:40 -4.6 % (2); Q 18.10 10:37 -4.6 % (2); LYN 10.11 10:15 -3.6 % (2); PTB 22.10 08:29 -3.4 % (2) |
| 0 | live-gate0.33-capnone-reon | PTB 22.10 08:35 -8.1 % (5); UAI 05.11 02:40 -6.6 % (4); Q 18.10 10:37 -6.4 % (5); LYN 10.11 10:15 -5.3 % (5); LYN 12.11 19:55 -4.4 % (4) |
| 0 | live-gate0.33-cap6-reon | PTB 22.10 08:35 -8.1 % (5); UAI 05.11 02:40 -6.6 % (4); Q 18.10 10:37 -6.4 % (5); LYN 10.11 10:15 -5.3 % (5); LYN 12.11 19:55 -4.4 % (4) |
| 0 | live-gate0.33-cap4-reon | PTB 22.10 08:35 -8.6 % (4); UAI 05.11 02:40 -6.6 % (4); Q 18.10 10:37 -5.9 % (4); LYN 10.11 10:15 -5.3 % (4); LYN 12.11 19:55 -4.4 % (4) |
| 0 | live-gate0.33-cap2-reon | PTB 22.10 08:35 -5.2 % (2); UAI 05.11 02:40 -4.6 % (2); Q 18.10 10:37 -4.6 % (2); LYN 10.11 10:15 -3.6 % (2); PTB 22.10 08:29 -3.4 % (2) |
| 0 | live-gate0.33-capnone-reoff-arm60m1k | ARIA 02.11 09:25 -2.6 % (3); Q 26.10 17:47 -2.1 % (1); TAG 25.10 08:42 -0.9 % (1); IDOL 02.11 21:25 -0.8 % (3); ARIA 23.10 09:02 -0.8 % (3) |
| 0 | live-gate0.33-capnone-reoff-arm180m1k | ARIA 02.11 09:25 -2.6 % (3); BTR 22.10 19:31 -2.5 % (2); Q 26.10 17:47 -2.1 % (1); BLESS 29.10 18:07 -1.6 % (3); TAG 25.10 08:42 -0.9 % (1) |
| 0 | live-gate0.33-capnone-reoff-arm360m1k | LYN 12.11 19:55 -4.4 % (4); ARIA 02.11 09:25 -2.6 % (3); BTR 22.10 19:31 -2.5 % (2); IRYS 23.10 15:18 -2.4 % (4); Q 26.10 17:47 -2.1 % (1) |
| 0 | live-gate0.33-capnone-reoff-arm720m1k | UAI 05.11 02:40 -6.6 % (4); LYN 12.11 19:55 -4.4 % (4); LYN 05.11 06:21 -3.6 % (3); XAN 28.10 04:01 -3.3 % (1); ARIA 02.11 09:25 -2.6 % (3) |
| 0 | live-gate0.33-capnone-reoff-arm4320m1k | PTB 22.10 08:35 -8.1 % (5); UAI 05.11 02:40 -6.6 % (4); Q 18.10 10:37 -6.4 % (5); LYN 10.11 10:15 -5.3 % (5); LYN 12.11 19:55 -4.4 % (4) |
| 0 | live-gate0.33-capnone-reoff-arm1440m2k | PTB 22.10 08:35 -8.1 % (5); LYN 10.11 10:15 -5.3 % (5); Q 26.10 04:51 -4.0 % (4); PTB 22.10 08:29 -3.4 % (2); XAN 28.10 04:01 -3.3 % (1) |
| 0 | live-gate0.33-capnone-reoff-arm1440m3k | PTB 22.10 08:35 -8.1 % (5); PTB 22.10 08:29 -3.4 % (2); XAN 28.10 04:01 -3.3 % (1); AGT 16.10 23:15 -1.7 % (5); AKE 31.10 07:32 -1.4 % (1) |
| 250 | live-nogate-capnone-reoff | UAI 08.11 01:20 -29.4 % (10); UAI 05.11 02:40 -15.9 % (10); Q 27.10 06:28 -14.6 % (7); SIREN 16.10 08:09 -12.0 % (10); BULLA 27.10 06:21 -10.0 % (5) |
| 250 | live-gate0.33-capnone-reoff | PTB 22.10 08:35 -7.2 % (5); UAI 05.11 02:40 -6.9 % (4); Q 26.10 04:51 -4.0 % (4); PTB 22.10 08:28 -3.7 % (2); LYN 10.11 10:15 -3.6 % (4) |
| 250 | live-gate0.33-cap6-reoff | PTB 22.10 08:35 -7.2 % (5); UAI 05.11 02:40 -6.9 % (4); Q 26.10 04:51 -4.0 % (4); PTB 22.10 08:28 -3.7 % (2); LYN 10.11 10:15 -3.6 % (4) |
| 250 | live-gate0.33-cap4-reoff | PTB 22.10 08:35 -7.7 % (4); UAI 05.11 02:40 -6.9 % (4); Q 26.10 04:51 -4.0 % (4); PTB 22.10 08:28 -3.7 % (2); LYN 10.11 10:15 -3.6 % (4) |
| 250 | live-gate0.33-cap2-reoff | PTB 22.10 08:35 -4.9 % (2); UAI 05.11 02:40 -4.6 % (2); PTB 22.10 08:28 -3.7 % (2); LYN 10.11 10:15 -3.6 % (2); XAN 28.10 04:01 -3.2 % (1) |
| 250 | live-gate0.33-cap6-reoff-capdrop | PTB 22.10 08:35 -7.2 % (5); UAI 05.11 02:40 -6.9 % (4); Q 26.10 04:51 -4.0 % (4); PTB 22.10 08:28 -3.7 % (2); LYN 10.11 10:15 -3.6 % (4) |
| 250 | live-gate0.33-cap4-reoff-capdrop | PTB 22.10 08:35 -7.7 % (4); UAI 05.11 02:40 -6.9 % (4); Q 26.10 04:51 -4.0 % (4); PTB 22.10 08:28 -3.7 % (2); LYN 10.11 10:15 -3.6 % (4) |
| 250 | live-gate0.33-cap2-reoff-capdrop | PTB 22.10 08:35 -4.9 % (2); UAI 05.11 02:40 -4.6 % (2); PTB 22.10 08:28 -3.7 % (2); LYN 10.11 10:15 -3.6 % (2); XAN 28.10 04:01 -3.2 % (1) |
| 250 | live-gate0.33-capnone-reon | IDOL 02.11 13:36 -8.2 % (5); PTB 22.10 08:35 -7.2 % (5); UAI 05.11 02:40 -6.9 % (4); Q 26.10 04:51 -4.0 % (4); PTB 22.10 08:28 -3.7 % (2) |
| 250 | live-gate0.33-cap6-reon | IDOL 02.11 13:36 -8.2 % (5); PTB 22.10 08:35 -7.2 % (5); UAI 05.11 02:40 -6.9 % (4); Q 26.10 04:51 -4.0 % (4); PTB 22.10 08:28 -3.7 % (2) |
| 250 | live-gate0.33-cap4-reon | PTB 22.10 08:35 -7.7 % (4); UAI 05.11 02:40 -6.9 % (4); IDOL 02.11 13:36 -6.6 % (4); Q 26.10 04:51 -4.0 % (4); PTB 22.10 08:28 -3.7 % (2) |
| 250 | live-gate0.33-cap2-reon | PTB 22.10 08:35 -4.9 % (2); UAI 05.11 02:40 -4.6 % (2); PTB 22.10 08:28 -3.7 % (2); LYN 10.11 10:15 -3.6 % (2); IDOL 02.11 13:36 -3.4 % (2) |
| 250 | live-gate0.33-capnone-reoff-arm60m1k | Q 26.10 17:47 -2.1 % (1); NIL 31.10 07:46 -1.5 % (1); TAG 25.10 08:42 -1.5 % (1); ARIA 23.10 09:02 -1.0 % (4); ARIA 02.11 09:25 -0.7 % (2) |
| 250 | live-gate0.33-capnone-reoff-arm180m1k | Q 26.10 17:47 -2.1 % (1); NIL 31.10 07:46 -1.5 % (1); TAG 25.10 08:42 -1.5 % (1); BTR 22.10 19:31 -1.1 % (2); Q 23.10 18:01 -1.0 % (2) |
| 250 | live-gate0.33-capnone-reoff-arm360m1k | IDOL 02.11 13:36 -3.2 % (2); PTB 22.10 13:55 -2.7 % (4); Q 26.10 17:47 -2.1 % (1); PTB 21.10 14:38 -1.8 % (2); XAN 27.10 23:31 -1.5 % (2) |
| 250 | live-gate0.33-capnone-reoff-arm720m1k | UAI 05.11 02:40 -6.9 % (4); XAN 28.10 04:01 -3.2 % (1); BULLA 27.10 06:23 -3.2 % (3); IDOL 02.11 13:36 -3.2 % (2); PTB 22.10 13:55 -2.7 % (4) |
| 250 | live-gate0.33-capnone-reoff-arm4320m1k | PTB 22.10 08:35 -7.2 % (5); UAI 05.11 02:40 -6.9 % (4); Q 26.10 04:51 -4.0 % (4); PTB 22.10 08:28 -3.7 % (2); LYN 10.11 10:15 -3.6 % (4) |
| 250 | live-gate0.33-capnone-reoff-arm1440m2k | PTB 22.10 08:35 -7.2 % (5); Q 26.10 04:51 -4.0 % (4); PTB 22.10 08:28 -3.7 % (2); LYN 10.11 10:15 -3.6 % (4); XAN 28.10 04:01 -3.2 % (1) |
| 250 | live-gate0.33-capnone-reoff-arm1440m3k | PTB 22.10 08:35 -7.2 % (5); PTB 22.10 08:28 -3.7 % (2); XAN 28.10 04:01 -3.2 % (1); AKE 31.10 07:32 -1.8 % (2); XAN 27.10 23:31 -1.5 % (2) |
| 500 | live-nogate-capnone-reoff | UAI 08.11 01:20 -30.8 % (10); Q 27.10 06:28 -15.6 % (7); LIGHT 25.10 08:44 -13.7 % (4); UAI 05.11 02:40 -13.6 % (9); BULLA 27.10 06:21 -11.3 % (5) |
| 500 | live-gate0.33-capnone-reoff | PTB 22.10 08:35 -6.7 % (3); Q 18.10 10:37 -5.4 % (3); LIGHT 25.10 08:44 -5.1 % (1); UAI 05.11 02:40 -4.6 % (2); EVAA 07.11 13:37 -4.5 % (2) |
| 500 | live-gate0.33-cap6-reoff | PTB 22.10 08:35 -6.7 % (3); Q 18.10 10:37 -5.4 % (3); LIGHT 25.10 08:44 -5.1 % (1); UAI 05.11 02:40 -4.6 % (2); EVAA 07.11 13:37 -4.5 % (2) |
| 500 | live-gate0.33-cap4-reoff | PTB 22.10 08:35 -6.7 % (3); Q 18.10 10:37 -5.4 % (3); LIGHT 25.10 08:44 -5.1 % (1); UAI 05.11 02:40 -4.6 % (2); EVAA 07.11 13:37 -4.5 % (2) |
| 500 | live-gate0.33-cap2-reoff | LIGHT 25.10 08:44 -5.1 % (1); PTB 22.10 08:35 -4.8 % (2); Q 18.10 10:37 -4.7 % (2); UAI 05.11 02:40 -4.6 % (2); EVAA 07.11 13:37 -4.5 % (2) |
| 500 | live-gate0.33-cap6-reoff-capdrop | PTB 22.10 08:35 -6.7 % (3); Q 18.10 10:37 -5.4 % (3); LIGHT 25.10 08:44 -5.1 % (1); UAI 05.11 02:40 -4.6 % (2); EVAA 07.11 13:37 -4.5 % (2) |
| 500 | live-gate0.33-cap4-reoff-capdrop | PTB 22.10 08:35 -6.7 % (3); Q 18.10 10:37 -5.4 % (3); LIGHT 25.10 08:44 -5.1 % (1); UAI 05.11 02:40 -4.6 % (2); EVAA 07.11 13:37 -4.5 % (2) |
| 500 | live-gate0.33-cap2-reoff-capdrop | LIGHT 25.10 08:44 -5.1 % (1); PTB 22.10 08:35 -4.8 % (2); Q 18.10 10:37 -4.7 % (2); UAI 05.11 02:40 -4.6 % (2); EVAA 07.11 13:37 -4.5 % (2) |
| 500 | live-gate0.33-capnone-reon | PTB 22.10 08:35 -6.7 % (3); IDOL 02.11 13:36 -6.5 % (4); Q 18.10 10:37 -5.4 % (3); LIGHT 25.10 08:44 -5.1 % (1); UAI 05.11 02:40 -4.6 % (2) |
| 500 | live-gate0.33-cap6-reon | PTB 22.10 08:35 -6.7 % (3); IDOL 02.11 13:36 -6.5 % (4); Q 18.10 10:37 -5.4 % (3); LIGHT 25.10 08:44 -5.1 % (1); UAI 05.11 02:40 -4.6 % (2) |
| 500 | live-gate0.33-cap4-reon | PTB 22.10 08:35 -6.7 % (3); IDOL 02.11 13:36 -6.5 % (4); Q 18.10 10:37 -5.4 % (3); LIGHT 25.10 08:44 -5.1 % (1); UAI 05.11 02:40 -4.6 % (2) |
| 500 | live-gate0.33-cap2-reon | LIGHT 25.10 08:44 -5.1 % (1); PTB 22.10 08:35 -4.8 % (2); Q 18.10 10:37 -4.7 % (2); UAI 05.11 02:40 -4.6 % (2); EVAA 07.11 13:37 -4.5 % (2) |
| 500 | live-gate0.33-capnone-reoff-arm60m1k | AKE 12.11 08:40 -1.7 % (3); NIL 31.10 07:46 -1.5 % (1); TAG 25.10 08:42 -1.4 % (1); Q 14.10 02:32 -1.0 % (2); ARIA 02.11 09:25 -0.7 % (2) |
| 500 | live-gate0.33-capnone-reoff-arm180m1k | BTR 22.10 19:31 -2.8 % (2); AKE 12.11 08:40 -1.7 % (3); NIL 31.10 07:46 -1.5 % (1); TAG 25.10 08:42 -1.4 % (1); BLESS 29.10 18:07 -1.3 % (2) |
| 500 | live-gate0.33-capnone-reoff-arm360m1k | IDOL 02.11 13:36 -3.2 % (2); AGT 16.10 23:15 -2.9 % (5); BTR 22.10 19:31 -2.8 % (2); PTB 21.10 14:38 -1.8 % (2); AKE 12.11 08:40 -1.7 % (3) |
| 500 | live-gate0.33-capnone-reoff-arm720m1k | LIGHT 25.10 08:44 -5.1 % (1); UAI 05.11 02:40 -4.6 % (2); XAN 28.10 04:01 -3.3 % (1); IDOL 02.11 13:36 -3.2 % (2); AGT 16.10 23:15 -2.9 % (5) |
| 500 | live-gate0.33-capnone-reoff-arm4320m1k | PTB 22.10 08:35 -6.7 % (3); Q 18.10 10:37 -5.4 % (3); LIGHT 25.10 08:44 -5.1 % (1); UAI 05.11 02:40 -4.6 % (2); EVAA 07.11 13:37 -4.5 % (2) |
| 500 | live-gate0.33-capnone-reoff-arm1440m2k | PTB 22.10 08:35 -6.7 % (3); Q 26.10 04:51 -4.0 % (4); LYN 10.11 10:15 -3.9 % (5); XAN 28.10 04:01 -3.3 % (1); AGT 16.10 23:15 -2.9 % (5) |
| 500 | live-gate0.33-capnone-reoff-arm1440m3k | PTB 22.10 08:35 -6.7 % (3); XAN 28.10 04:01 -3.3 % (1); AGT 16.10 23:15 -2.9 % (5); PTB 22.10 08:29 -2.6 % (2); PTB 22.10 01:38 -2.0 % (4) |
| 750 | live-nogate-capnone-reoff | UAI 08.11 01:20 -25.9 % (8); Q 27.10 06:28 -17.1 % (7); UAI 05.11 02:40 -13.4 % (9); BULLA 27.10 06:21 -10.7 % (5); LIGHT 25.10 08:44 -7.2 % (3) |
| 750 | live-gate0.33-capnone-reoff | PTB 22.10 08:35 -5.9 % (5); Q 18.10 10:37 -5.9 % (4); UAI 05.11 02:40 -5.6 % (3); LIGHT 25.10 08:44 -5.1 % (1); EVAA 07.11 13:37 -4.3 % (2) |
| 750 | live-gate0.33-cap6-reoff | PTB 22.10 08:35 -5.9 % (5); Q 18.10 10:37 -5.9 % (4); UAI 05.11 02:40 -5.6 % (3); LIGHT 25.10 08:44 -5.1 % (1); EVAA 07.11 13:37 -4.3 % (2) |
| 750 | live-gate0.33-cap4-reoff | PTB 22.10 08:35 -6.5 % (4); Q 18.10 10:37 -5.9 % (4); UAI 05.11 02:40 -5.6 % (3); LIGHT 25.10 08:44 -5.1 % (1); EVAA 07.11 13:37 -4.3 % (2) |
| 750 | live-gate0.33-cap2-reoff | PTB 22.10 08:35 -5.2 % (2); LIGHT 25.10 08:44 -5.1 % (1); Q 18.10 10:37 -4.6 % (2); UAI 05.11 02:40 -4.6 % (2); EVAA 07.11 13:37 -4.3 % (2) |
| 750 | live-gate0.33-cap6-reoff-capdrop | PTB 22.10 08:35 -5.9 % (5); Q 18.10 10:37 -5.9 % (4); UAI 05.11 02:40 -5.6 % (3); LIGHT 25.10 08:44 -5.1 % (1); EVAA 07.11 13:37 -4.3 % (2) |
| 750 | live-gate0.33-cap4-reoff-capdrop | PTB 22.10 08:35 -6.5 % (4); Q 18.10 10:37 -5.9 % (4); UAI 05.11 02:40 -5.6 % (3); LIGHT 25.10 08:44 -5.1 % (1); EVAA 07.11 13:37 -4.3 % (2) |
| 750 | live-gate0.33-cap2-reoff-capdrop | PTB 22.10 08:35 -5.2 % (2); LIGHT 25.10 08:44 -5.1 % (1); Q 18.10 10:37 -4.6 % (2); UAI 05.11 02:40 -4.6 % (2); EVAA 07.11 13:37 -4.3 % (2) |
| 750 | live-gate0.33-capnone-reon | Q 27.10 06:27 -7.0 % (2); PTB 22.10 08:35 -5.9 % (5); Q 18.10 10:37 -5.9 % (4); UAI 05.11 02:40 -5.6 % (3); LIGHT 25.10 08:44 -5.1 % (1) |
| 750 | live-gate0.33-cap6-reon | Q 27.10 06:27 -7.0 % (2); PTB 22.10 08:35 -5.9 % (5); Q 18.10 10:37 -5.9 % (4); UAI 05.11 02:40 -5.6 % (3); LIGHT 25.10 08:44 -5.1 % (1) |
| 750 | live-gate0.33-cap4-reon | Q 27.10 06:27 -7.0 % (2); PTB 22.10 08:35 -6.5 % (4); Q 18.10 10:37 -5.9 % (4); UAI 05.11 02:40 -5.6 % (3); LIGHT 25.10 08:44 -5.1 % (1) |
| 750 | live-gate0.33-cap2-reon | Q 27.10 06:27 -7.0 % (2); PTB 22.10 08:35 -5.2 % (2); LIGHT 25.10 08:44 -5.1 % (1); Q 18.10 10:37 -4.6 % (2); UAI 05.11 02:40 -4.6 % (2) |
| 750 | live-gate0.33-capnone-reoff-arm60m1k | Q 26.10 17:47 -2.2 % (1); NIL 31.10 07:46 -2.0 % (1); AKE 12.11 08:40 -1.7 % (3); AIN 06.11 04:54 -1.0 % (2); TAG 25.10 08:42 -0.8 % (1) |
| 750 | live-gate0.33-capnone-reoff-arm180m1k | BTR 22.10 19:31 -2.5 % (2); Q 26.10 17:47 -2.2 % (1); NIL 31.10 07:46 -2.0 % (1); AKE 12.11 08:40 -1.7 % (3); BLESS 29.10 18:07 -1.3 % (2) |
| 750 | live-gate0.33-capnone-reoff-arm360m1k | IRYS 23.10 15:18 -3.5 % (3); LYN 12.11 19:55 -3.1 % (3); BTR 22.10 19:31 -2.5 % (2); Q 26.10 17:47 -2.2 % (1); NIL 31.10 07:46 -2.0 % (1) |
| 750 | live-gate0.33-capnone-reoff-arm720m1k | UAI 05.11 02:40 -5.6 % (3); LIGHT 25.10 08:44 -5.1 % (1); IRYS 23.10 15:18 -3.5 % (3); XAN 28.10 04:01 -3.3 % (1); LYN 05.11 06:21 -3.2 % (3) |
| 750 | live-gate0.33-capnone-reoff-arm4320m1k | PTB 22.10 08:35 -5.9 % (5); Q 18.10 10:37 -5.9 % (4); UAI 05.11 02:40 -5.6 % (3); LIGHT 25.10 08:44 -5.1 % (1); EVAA 07.11 13:37 -4.3 % (2) |
| 750 | live-gate0.33-capnone-reoff-arm1440m2k | PTB 22.10 08:35 -5.9 % (5); LYN 10.11 10:15 -4.1 % (4); Q 26.10 04:52 -3.7 % (4); XAN 28.10 04:01 -3.3 % (1); PTB 22.10 08:29 -2.9 % (2) |
| 750 | live-gate0.33-capnone-reoff-arm1440m3k | PTB 22.10 08:35 -5.9 % (5); XAN 28.10 04:01 -3.3 % (1); PTB 22.10 08:29 -2.9 % (2); PTB 22.10 01:38 -2.5 % (5); AGT 16.10 23:15 -1.7 % (4) |

## E. per coin, by phase (0 / 250 / 500 / 750 ms): largest drawdown % realised / marked, net %, for L0, L1 and the gate + cap 2 cell

| coin | E1 trades | dd live-nogate-capnone-reoff | mtm live-nogate-capnone-reoff | net live-nogate-capnone-reoff | dd live-gate0.33-capnone-reoff | mtm live-gate0.33-capnone-reoff | net live-gate0.33-capnone-reoff | dd live-gate0.33-cap2-reoff | mtm live-gate0.33-cap2-reoff | net live-gate0.33-cap2-reoff |
|---|---|---|---|---|---|---|---|---|---|---|
| AGT | 109 | 2.3 / 1.6 / 6.6 / 6.6 | 19.9 / 19.5 / 24.4 / 20.6 | 37.2 / 37.8 / 28.4 / 29.2 | 1.7 / 1.2 / 2.9 / 1.9 | 19.9 / 15.6 / 20.4 / 16.7 | 19.8 / 20.2 / 20.4 / 22.2 | 0.9 / 0.9 / 1.5 / 1.3 | 8.6 / 8.6 / 8.6 / 8.7 | 14.0 / 14.0 / 14.3 / 15.2 |
| AIN | 168 | 4.2 / 3.6 / 4.8 / 4.3 | 10.5 / 10.2 / 10.5 / 10.5 | 15.8 / 16.8 / 14.6 / 14.8 | 3.2 / 4.4 / 1.6 / 1.1 | 4.2 / 5.4 / 3.1 / 3.8 | 8.0 / 5.3 / 9.4 / 9.8 | 3.6 / 3.6 / 1.8 / 1.5 | 3.9 / 4.3 / 2.4 / 2.4 | 5.4 / 5.3 / 7.2 / 7.2 |
| AKE | 65 | 4.1 / 5.0 / 4.0 / 4.2 | 5.0 / 5.9 / 5.2 / 6.5 | 8.4 / 7.3 / 9.6 / 6.6 | 1.4 / 1.8 / 2.4 / 1.8 | 3.5 / 2.6 / 4.8 / 4.6 | 6.5 / 4.6 / 4.9 / 4.3 | 1.4 / 1.8 / 2.4 / 1.6 | 3.0 / 2.6 / 3.5 / 3.3 | 1.0 / 0.9 / 0.6 / -0.2 |
| ARIA | 90 | 2.8 / 1.1 / 4.4 / 1.2 | 4.7 / 3.3 / 8.9 / 2.3 | 2.2 / 3.2 / -0.8 / 5.2 | 3.1 / 1.5 / 5.0 / 1.5 | 5.0 / 3.7 / 9.4 / 2.5 | -0.7 / -0.6 / -3.7 / 2.0 | 2.3 / 1.7 / 2.1 / 1.5 | 3.3 / 2.4 / 3.0 / 2.5 | -0.4 / -0.4 / -1.1 / 1.6 |
| BTR | 66 | 4.0 / 1.7 / 3.1 / 2.5 | 5.8 / 4.9 / 6.3 / 5.7 | 1.4 / 7.0 / 2.8 / 4.7 | 2.5 / 1.1 / 2.8 / 2.5 | 5.8 / 4.3 / 5.7 / 5.8 | 4.5 / 5.8 / 2.2 / 4.9 | 2.5 / 1.1 / 2.8 / 2.5 | 5.8 / 4.3 / 5.7 / 5.8 | 2.4 / 3.5 / -0.2 / 3.4 |
| BULLA | 115 | 3.9 / 10.3 / 11.7 / 11.2 | 7.0 / 11.9 / 13.1 / 13.3 | 17.3 / 9.9 / 6.1 / 14.6 | 2.1 / 3.5 / 1.4 / 2.4 | 4.8 / 7.1 / 3.3 / 4.8 | 11.7 / 11.4 / 11.5 / 11.1 | 2.1 / 2.8 / 1.4 / 2.4 | 4.8 / 4.7 / 2.8 / 4.8 | 5.0 / 3.8 / 6.1 / 4.7 |
| CYBER | 34 | 0.7 / 0.7 / 0.3 / 0.6 | 1.0 / 1.2 / 1.0 / 0.7 | -0.1 / 0.5 / 0.0 / -0.0 | 0.7 / 0.6 / 0.4 / 0.4 | 1.0 / 0.9 / 0.9 / 0.6 | -0.2 / 0.6 / 0.0 / 0.1 | 0.8 / 0.6 / 0.4 / 0.4 | 0.8 / 0.9 / 0.6 / 0.6 | -0.5 / -0.2 / -0.1 / 0.1 |
| EVAA | 44 | 1.3 / 1.9 / 6.7 / 5.4 | 2.6 / 3.1 / 7.8 / 6.3 | 9.9 / 8.0 / 6.5 / 6.3 | 0.4 / 0.3 / 4.6 / 4.3 | 1.7 / 1.1 / 5.1 / 4.8 | 7.5 / 5.2 / 1.6 / 1.7 | 0.4 / 0.3 / 4.6 / 4.3 | 1.7 / 0.9 / 5.1 / 4.8 | 6.2 / 4.4 / 0.8 / 0.6 |
| IDOL | 359 | 5.6 / 5.7 / 3.6 / 3.2 | 6.6 / 6.7 / 4.7 / 4.5 | 0.9 / 1.9 / 7.3 / 6.0 | 4.0 / 3.5 / 3.2 / 1.6 | 4.4 / 4.7 / 4.7 / 3.0 | 3.9 / 6.9 / 8.2 / 8.0 | 2.5 / 4.0 / 3.3 / 1.4 | 2.9 / 4.7 / 4.7 / 1.9 | 2.2 / 1.1 / 4.3 / 5.3 |
| IRYS | 17 | 4.5 / 1.5 / 0.9 / 3.5 | 11.3 / 7.3 / 5.5 / 7.3 | -0.3 / 11.3 / 13.3 / 4.8 | 4.5 / 0.9 / 0.9 / 3.5 | 11.3 / 5.5 / 2.5 / 7.3 | -0.7 / 9.7 / 8.4 / 0.4 | 4.6 / 0.9 / 0.9 / 2.6 | 10.8 / 3.7 / 2.5 / 5.0 | -2.1 / 7.6 / 7.1 / -0.1 |
| LIGHT | 4 | 12.0 / 1.5 / 13.7 / 8.2 | 24.7 / 6.7 / 26.3 / 14.4 | -12.0 / 0.9 / -13.7 / -7.2 | - / - / 5.1 / 5.1 | - / - / 8.1 / 8.1 | - / - / -5.1 / -5.1 | - / - / 5.1 / 5.1 | - / - / 8.1 / 8.1 | - / - / -5.1 / -5.1 |
| LYN | 42 | 16.9 / 3.8 / 16.2 / 13.3 | 19.0 / 7.2 / 19.5 / 15.9 | -16.9 / -3.1 / -16.2 / -13.3 | 13.7 / 7.2 / 6.7 / 11.1 | 15.6 / 8.7 / 10.7 / 13.8 | -13.7 / -7.2 / -6.4 / -11.1 | 9.2 / 7.4 / 6.7 / 9.8 | 10.2 / 8.8 / 8.4 / 10.9 | -9.2 / -7.4 / -6.7 / -9.8 |
| PARTI | 47 | 1.0 / 1.1 / 1.6 / 0.8 | 2.0 / 2.3 / 2.5 / 2.0 | 8.1 / 7.5 / 7.1 / 7.8 | 0.6 / 0.9 / 0.8 / 0.2 | 2.0 / 2.3 / 2.5 / 2.0 | 4.9 / 5.4 / 5.4 / 6.0 | 0.6 / 0.9 / 0.8 / 0.2 | 1.1 / 1.2 / 1.3 / 1.1 | 3.4 / 3.6 / 3.7 / 4.5 |
| PTB | 38 | 15.4 / 15.8 / 14.2 / 13.3 | 21.8 / 22.5 / 25.6 / 24.0 | -10.9 / -15.5 / -9.9 / -8.3 | 13.6 / 15.7 / 13.1 / 14.0 | 17.3 / 17.0 / 15.6 / 16.7 | -12.8 / -14.1 / -11.2 / -11.2 | 10.6 / 12.6 / 10.3 / 10.9 | 12.0 / 13.2 / 11.9 / 12.7 | -9.9 / -11.1 / -8.5 / -9.1 |
| Q | 233 | 22.6 / 20.6 / 25.6 / 24.3 | 26.3 / 24.8 / 29.7 / 28.6 | -7.4 / 1.7 / -6.9 / -7.5 | 12.9 / 14.2 / 14.5 / 13.8 | 15.9 / 16.4 / 18.3 / 18.2 | 5.5 / 12.7 / 10.1 / 6.3 | 8.9 / 10.2 / 9.2 / 9.5 | 10.3 / 11.7 / 10.4 / 11.0 | 5.1 / 5.7 / 4.1 / 3.2 |
| SIREN | 57 | 12.2 / 12.7 / 11.7 / 7.6 | 13.4 / 13.7 / 13.1 / 8.4 | -9.3 / -10.1 / -6.1 / -2.9 | 0.7 / 2.1 / 0.7 / 0.6 | 1.9 / 2.9 / 1.6 / 2.1 | 0.9 / -1.0 / 2.4 / 1.2 | 0.7 / 2.1 / 0.5 / 0.5 | 1.5 / 2.9 / 1.2 / 1.2 | 0.8 / -1.0 / 2.3 / 0.6 |
| TA | 35 | 0.5 / 0.3 / 0.4 / 0.6 | 2.8 / 1.1 / 1.1 / 3.6 | 3.1 / 3.4 / 3.7 / 5.7 | 0.4 / 0.1 / 0.4 / 0.6 | 2.3 / 1.1 / 1.1 / 3.6 | 3.2 / 2.4 / 2.5 / 4.5 | 0.3 / 0.1 / 0.4 / 0.4 | 1.4 / 1.1 / 1.1 / 1.7 | 2.5 / 2.0 / 2.2 / 2.5 |
| THE | 39 | 0.6 / 0.5 / 0.8 / 0.6 | 1.0 / 1.5 / 4.3 / 4.3 | 3.0 / 1.1 / 7.4 / 10.0 | 0.6 / 0.5 / 0.5 / 0.6 | 1.0 / 1.4 / 4.3 / 4.3 | 2.6 / 0.9 / 7.4 / 9.7 | 0.4 / 0.4 / 0.4 / 0.4 | 0.6 / 0.7 / 4.1 / 4.1 | 2.8 / 0.8 / 1.4 / 3.9 |
| UAI | 83 | 53.6 / 55.3 / 56.6 / 42.5 | 57.5 / 57.5 / 58.7 / 45.4 | -51.2 / -54.8 / -54.4 / -35.5 | 6.6 / 6.9 / 5.0 / 5.6 | 8.9 / 9.2 / 6.8 / 7.6 | -1.2 / 0.4 / 1.1 / 2.1 | 4.6 / 4.6 / 5.0 / 4.6 | 6.0 / 6.0 / 6.4 / 6.0 | -0.7 / -0.8 / -1.9 / 0.3 |
