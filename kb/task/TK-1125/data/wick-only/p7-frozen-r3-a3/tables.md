# TK-1125 round-2 P7: R3's cap and the arm A3 on the frozen-centre base (% of the coin's one capital, the E1 base's; $ last)

Cells: `live-*` = the live centre exit (L0 the E1 base, L1 R0's gate cell); `frz30-*` = the centre frozen 30 s before the decision second (F0 = the frozen-centre base); `cap N` = N same-side positions of the coin open across windows, the refused rung re-armed; `reon` = re-entry (a), a measured column; `armWmKk` = the A3 arm: W minutes, K known wicks.

## A. per phase and cell: tail (realised, marked, own capital), episodes, book, money

| phase ms | cell | fills | coins | closed at tape end % | largest dd % realised (coin) | largest dd % marked 1 s (coin) | largest dd % of the cell's own capital (coin) | largest dd % without UAI (coin) | book dd % of book capital | episodes: all / < -2 % / < -2 % without UAI / < -5 % | ten worst episodes, loss pp (all / without UAI) | money without UAI, % of F0 same phase | money without UAI, % of E1 base same phase | money without the 6 heaviest, % of F0 | money without UAI $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | live-nogate-capnone-reoff | 1998 | 56 | 0.0 | 53.6 (UAI) | 57.5 (UAI) | 53.6 (UAI) | 22.6 (Q) | 33.0 | 971 / 33 / 29 / 9 | 117.0 / 76.9 | 59.1 | 100.0 | 44.0 | 2836 |
| 0 | live-gate0.33-capnone-reoff | 1357 | 54 | 0.0 | 13.7 (LYN) | 19.9 (AGT) | 13.7 (LYN) | 13.7 (LYN) | 9.0 | 757 / 17 / 16 / 4 | 48.2 / 44.6 | 53.7 | 90.9 | 35.0 | 2578 |
| 0 | frz30-nogate-capnone-reoff | 1998 | 56 | 35.8 | 83.1 (UAI) | 140.5 (IRYS) | 83.1 (UAI) | 74.0 (IRYS) | 47.4 | 760 / 65 / 60 / 26 | 279.3 / 236.9 | 100.0 | 169.1 | 100.0 | 4797 |
| 0 | frz30-nogate-cap6-reoff | 1950 | 56 | 35.3 | 74.0 (IRYS) | 140.5 (IRYS) | 101.5 (UAI) | 74.0 (IRYS) | 44.1 | 760 / 65 / 60 / 26 | 254.3 / 230.7 | 94.3 | 159.4 | 92.5 | 4522 |
| 0 | frz30-nogate-cap4-reoff | 1832 | 56 | 35.5 | 74.0 (IRYS) | 140.5 (IRYS) | 108.8 (UAI) | 74.0 (IRYS) | 39.9 | 764 / 66 / 61 / 27 | 229.1 / 218.9 | 66.6 | 112.6 | 63.1 | 3193 |
| 0 | frz30-nogate-cap2-reoff | 1394 | 56 | 34.1 | 40.4 (AGT) | 105.2 (IRYS) | 116.2 (UAI) | 40.4 (AGT) | 34.3 | 776 / 57 / 52 / 16 | 127.6 / 126.2 | 50.6 | 85.6 | 52.8 | 2427 |
| 0 | frz30-nogate-capnone-reon | 2300 | 56 | 34.5 | 83.1 (UAI) | 140.5 (IRYS) | 83.1 (UAI) | 74.0 (IRYS) | 46.8 | 831 / 68 / 63 / 26 | 284.2 / 243.4 | 116.2 | 196.5 | 104.6 | 5573 |
| 0 | frz30-nogate-cap4-reon | 2102 | 56 | 34.1 | 74.0 (IRYS) | 140.5 (IRYS) | 108.8 (UAI) | 74.0 (IRYS) | 40.3 | 832 / 70 / 65 / 28 | 217.4 / 209.0 | 84.1 | 142.3 | 68.9 | 4035 |
| 0 | frz30-nogate-cap2-reon | 1574 | 56 | 32.6 | 40.4 (AGT) | 105.2 (IRYS) | 116.2 (UAI) | 40.4 (AGT) | 34.2 | 835 / 59 / 54 / 16 | 126.8 / 125.4 | 60.2 | 101.8 | 59.2 | 2886 |
| 0 | frz30-nogate-capnone-reoff-arm60m1k | 203 | 27 | 18.2 | 44.6 (AGT) | 47.3 (AGT) | 44.6 (AGT) | 44.6 (AGT) | 26.8 | 77 / 3 / 3 / 1 | 54.9 / 54.9 | 40.9 | 69.3 | 60.5 | 1964 |
| 0 | frz30-nogate-capnone-reoff-arm180m1k | 406 | 45 | 26.6 | 45.4 (AGT) | 49.6 (AGT) | 45.4 (AGT) | 45.4 (AGT) | 25.8 | 168 / 12 / 12 / 4 | 86.4 / 86.4 | 55.2 | 93.3 | 64.9 | 2647 |
| 0 | frz30-nogate-capnone-reoff-arm360m1k | 752 | 51 | 31.2 | 74.0 (IRYS) | 127.4 (IRYS) | 74.0 (IRYS) | 74.0 (IRYS) | 19.7 | 295 / 23 / 23 / 7 | 184.5 / 184.5 | 44.5 | 75.3 | 38.1 | 2135 |
| 0 | frz30-nogate-capnone-reoff-arm720m1k | 1300 | 53 | 34.4 | 78.8 (UAI) | 140.5 (IRYS) | 78.8 (UAI) | 74.0 (IRYS) | 43.3 | 484 / 40 / 36 / 16 | 246.8 / 195.3 | 82.9 | 140.2 | 68.9 | 3977 |
| 0 | frz30-nogate-capnone-reoff-arm4320m1k | 2066 | 56 | 36.2 | 232.8 (AGT) | 247.7 (AGT) | 139.7 (AGT) | 232.8 (AGT) | 93.5 | 789 / 66 / 61 / 27 | 451.0 / 412.4 | -4.8 | -8.2 | 89.5 | -231 |
| 0 | frz30-nogate-capnone-reoff-arm1440m2k | 683 | 22 | 34.8 | 62.6 (UAI) | 66.5 (UAI) | 62.6 (UAI) | 17.0 (AIN) | 64.2 | 251 / 24 / 21 / 7 | 124.6 / 72.1 | 85.1 | 144.0 | 68.3 | 4085 |
| 0 | frz30-nogate-capnone-reoff-arm1440m3k | 232 | 11 | 36.2 | 31.7 (UAI) | 35.5 (UAI) | 31.7 (UAI) | 17.0 (AIN) | 43.2 | 89 / 9 / 8 / 4 | 87.9 / 57.1 | 20.9 | 35.4 | 34.1 | 1005 |
| 0 | frz30-gate0.33-capnone-reoff | 1357 | 54 | 29.8 | 74.0 (IRYS) | 140.5 (IRYS) | 74.0 (IRYS) | 74.0 (IRYS) | 21.6 | 626 / 39 / 38 / 13 | 144.9 / 142.0 | 120.3 | 203.5 | 64.4 | 5771 |
| 0 | frz30-gate0.33-cap4-reoff | 1299 | 54 | 30.2 | 74.0 (IRYS) | 140.5 (IRYS) | 74.0 (IRYS) | 74.0 (IRYS) | 23.3 | 628 / 39 / 38 / 13 | 142.7 / 139.8 | 96.9 | 163.8 | 47.7 | 4647 |
| 0 | frz30-gate0.33-cap2-reoff | 1048 | 54 | 29.8 | 39.2 (IRYS) | 105.2 (IRYS) | 78.5 (IRYS) | 39.2 (IRYS) | 18.8 | 635 / 35 / 34 / 10 | 98.0 / 96.8 | 69.3 | 117.2 | 40.6 | 3324 |
| 0 | frz10-nogate-capnone-reoff | 1998 | 56 | 33.0 | 83.4 (UAI) | 140.5 (IRYS) | 83.4 (UAI) | 74.0 (IRYS) | 48.9 | 765 / 63 / 58 / 25 | 279.2 / 236.9 | 91.9 | 155.4 | 87.0 | 4409 |
| 0 | frz60-nogate-capnone-reoff | 1998 | 56 | 37.8 | 82.1 (UAI) | 140.5 (IRYS) | 82.1 (UAI) | 74.0 (IRYS) | 43.2 | 762 / 69 / 64 / 31 | 281.8 / 243.3 | 90.7 | 153.4 | 97.3 | 4350 |
| 250 | live-nogate-capnone-reoff | 2073 | 54 | 0.0 | 55.3 (UAI) | 57.5 (UAI) | 55.3 (UAI) | 20.6 (Q) | 35.3 | 974 / 26 / 21 / 7 | 110.9 / 67.1 | 148.8 | 100.0 | 121.5 | 3816 |
| 250 | live-gate0.33-capnone-reoff | 1438 | 52 | 0.0 | 15.7 (PTB) | 17.0 (PTB) | 16.2 (Q) | 15.7 (PTB) | 9.4 | 772 / 14 / 13 / 2 | 41.3 / 37.1 | 118.7 | 79.8 | 79.1 | 3044 |
| 250 | frz30-nogate-capnone-reoff | 2073 | 54 | 37.1 | 83.6 (UAI) | 129.2 (IRYS) | 69.7 (UAI) | 68.8 (IRYS) | 72.5 | 755 / 65 / 60 / 37 | 346.0 / 320.0 | 100.0 | 67.2 | 100.0 | 2565 |
| 250 | frz30-nogate-cap6-reoff | 2022 | 54 | 36.6 | 68.8 (IRYS) | 129.2 (IRYS) | 103.5 (UAI) | 68.8 (IRYS) | 64.2 | 757 / 68 / 63 / 36 | 309.9 / 302.4 | 113.9 | 76.6 | 96.4 | 2922 |
| 250 | frz30-nogate-cap4-reoff | 1900 | 54 | 36.2 | 68.8 (IRYS) | 129.2 (IRYS) | 112.4 (UAI) | 68.8 (IRYS) | 61.4 | 762 / 67 / 62 / 33 | 283.7 / 281.2 | 82.3 | 55.3 | 66.7 | 2111 |
| 250 | frz30-nogate-cap2-reoff | 1424 | 54 | 34.6 | 41.6 (AGT) | 93.7 (IRYS) | 124.7 (AGT) | 41.6 (AGT) | 55.7 | 775 / 56 / 51 / 23 | 172.3 / 172.3 | 50.8 | 34.2 | 54.8 | 1304 |
| 250 | frz30-nogate-capnone-reon | 2444 | 54 | 35.2 | 83.6 (UAI) | 129.2 (IRYS) | 69.7 (UAI) | 68.8 (IRYS) | 59.2 | 819 / 71 / 66 / 39 | 358.1 / 332.9 | 123.1 | 82.8 | 117.5 | 3158 |
| 250 | frz30-nogate-cap4-reon | 2219 | 54 | 34.1 | 68.8 (IRYS) | 129.2 (IRYS) | 112.4 (UAI) | 68.8 (IRYS) | 56.7 | 825 / 73 / 68 / 36 | 271.7 / 270.2 | 113.0 | 76.0 | 91.2 | 2899 |
| 250 | frz30-nogate-cap2-reon | 1620 | 54 | 32.2 | 41.6 (AGT) | 93.7 (IRYS) | 124.7 (AGT) | 41.6 (AGT) | 51.1 | 826 / 57 / 52 / 23 | 172.2 / 172.2 | 76.0 | 51.1 | 87.8 | 1950 |
| 250 | frz30-nogate-capnone-reoff-arm60m1k | 211 | 29 | 23.7 | 51.3 (ZEREBRO) | 79.5 (ZEREBRO) | 44.5 (AGT) | 51.3 (ZEREBRO) | 38.2 | 74 / 5 / 5 / 3 | 112.9 / 112.9 | 61.4 | 41.3 | 91.3 | 1574 |
| 250 | frz30-nogate-capnone-reoff-arm180m1k | 407 | 43 | 29.5 | 51.3 (ZEREBRO) | 79.5 (ZEREBRO) | 45.2 (AGT) | 51.3 (ZEREBRO) | 31.7 | 163 / 11 / 11 / 5 | 132.0 / 132.0 | 89.7 | 60.3 | 107.2 | 2301 |
| 250 | frz30-nogate-capnone-reoff-arm360m1k | 749 | 50 | 34.0 | 68.8 (IRYS) | 123.6 (IRYS) | 68.8 (IRYS) | 68.8 (IRYS) | 23.1 | 286 / 17 / 17 / 10 | 258.1 / 258.1 | 48.6 | 32.7 | 52.5 | 1248 |
| 250 | frz30-nogate-capnone-reoff-arm720m1k | 1333 | 53 | 37.1 | 84.4 (UAI) | 129.2 (IRYS) | 70.3 (UAI) | 68.8 (IRYS) | 72.7 | 476 / 39 / 34 / 24 | 319.1 / 281.3 | 75.5 | 50.7 | 56.0 | 1936 |
| 250 | frz30-nogate-capnone-reoff-arm4320m1k | 2162 | 55 | 37.7 | 231.4 (AGT) | 245.3 (AGT) | 138.8 (AGT) | 231.4 (AGT) | 114.8 | 781 / 68 / 63 / 39 | 517.9 / 494.4 | -110.0 | -74.0 | 70.0 | -2823 |
| 250 | frz30-nogate-capnone-reoff-arm1440m2k | 666 | 22 | 36.6 | 64.5 (UAI) | 66.4 (UAI) | 64.5 (UAI) | 33.8 (AIN) | 74.8 | 235 / 21 / 17 / 10 | 152.3 / 99.4 | 97.4 | 65.4 | 74.6 | 2497 |
| 250 | frz30-nogate-capnone-reoff-arm1440m3k | 211 | 11 | 40.8 | 33.8 (AIN) | 39.2 (AIN) | 33.8 (AIN) | 33.8 (AIN) | 59.4 | 78 / 9 / 8 / 6 | 116.9 / 88.8 | -25.8 | -17.4 | 15.1 | -663 |
| 250 | frz30-gate0.33-capnone-reoff | 1437 | 52 | 31.1 | 51.8 (IRYS) | 92.9 (IRYS) | 51.8 (IRYS) | 51.8 (IRYS) | 24.7 | 630 / 40 / 39 / 20 | 143.8 / 140.9 | 191.3 | 128.6 | 92.8 | 4906 |
| 250 | frz30-gate0.33-cap4-reoff | 1378 | 52 | 31.1 | 51.8 (IRYS) | 92.9 (IRYS) | 52.1 (AIN) | 51.8 (IRYS) | 24.5 | 631 / 40 / 39 / 18 | 141.3 / 137.9 | 165.5 | 111.2 | 79.8 | 4244 |
| 250 | frz30-gate0.33-cap2-reoff | 1099 | 52 | 30.8 | 35.5 (IRYS) | 62.7 (IRYS) | 71.0 (IRYS) | 35.5 (IRYS) | 29.9 | 638 / 33 / 32 / 13 | 112.3 / 111.6 | 90.8 | 61.0 | 37.9 | 2328 |
| 250 | frz10-nogate-capnone-reoff | 2073 | 54 | 33.9 | 83.6 (UAI) | 123.6 (IRYS) | 69.7 (UAI) | 68.8 (IRYS) | 72.7 | 761 / 63 / 58 / 37 | 346.0 / 319.8 | 88.9 | 59.7 | 82.5 | 2279 |
| 250 | frz60-nogate-capnone-reoff | 2073 | 54 | 38.8 | 82.6 (UAI) | 129.2 (IRYS) | 68.9 (UAI) | 68.8 (IRYS) | 70.9 | 753 / 69 / 64 / 38 | 346.0 / 319.9 | 81.4 | 54.7 | 109.5 | 2088 |
| 500 | live-nogate-capnone-reoff | 2105 | 54 | 0.0 | 56.6 (UAI) | 58.7 (UAI) | 56.6 (UAI) | 25.6 (Q) | 36.3 | 958 / 35 / 30 / 14 | 124.2 / 88.4 | 140.1 | 100.0 | 88.1 | 2780 |
| 500 | live-gate0.33-capnone-reoff | 1448 | 54 | 0.0 | 14.5 (Q) | 20.4 (AGT) | 20.3 (LIGHT) | 14.5 (Q) | 9.6 | 764 / 16 / 15 / 3 | 45.2 / 43.8 | 167.5 | 119.6 | 72.3 | 3325 |
| 500 | frz30-nogate-capnone-reoff | 2105 | 54 | 37.8 | 70.8 (UAI) | 111.5 (IRYS) | 70.8 (UAI) | 61.2 (AGT) | 64.2 | 750 / 69 / 64 / 36 | 289.5 / 258.4 | 100.0 | 71.4 | 100.0 | 1985 |
| 500 | frz30-nogate-cap6-reoff | 2050 | 54 | 37.4 | 60.5 (AGT) | 111.5 (IRYS) | 88.8 (UAI) | 60.5 (AGT) | 62.3 | 751 / 71 / 66 / 36 | 258.0 / 241.7 | 106.0 | 75.6 | 93.0 | 2103 |
| 500 | frz30-nogate-cap4-reoff | 1910 | 54 | 36.9 | 59.8 (AGT) | 111.5 (IRYS) | 102.6 (UAI) | 59.8 (AGT) | 56.4 | 753 / 72 / 67 / 31 | 218.1 / 212.7 | 85.1 | 60.8 | 82.1 | 1689 |
| 500 | frz30-nogate-cap2-reoff | 1412 | 54 | 35.3 | 39.0 (AGT) | 93.7 (IRYS) | 117.0 (AGT) | 39.0 (AGT) | 57.1 | 766 / 63 / 58 / 22 | 133.3 / 132.9 | 46.3 | 33.1 | 40.0 | 919 |
| 500 | frz30-nogate-capnone-reon | 2466 | 54 | 35.8 | 74.1 (UAI) | 111.5 (IRYS) | 74.1 (UAI) | 61.2 (AGT) | 60.5 | 833 / 72 / 67 / 39 | 311.3 / 279.8 | 103.3 | 73.7 | 109.8 | 2049 |
| 500 | frz30-nogate-cap4-reon | 2224 | 54 | 34.8 | 59.8 (AGT) | 111.5 (IRYS) | 103.7 (UAI) | 59.8 (AGT) | 53.4 | 837 / 76 / 71 / 35 | 210.8 / 205.4 | 99.3 | 70.9 | 82.1 | 1971 |
| 500 | frz30-nogate-cap2-reon | 1609 | 54 | 32.7 | 39.0 (AGT) | 93.7 (IRYS) | 117.0 (AGT) | 39.0 (AGT) | 45.5 | 838 / 64 / 59 / 21 | 133.2 / 133.1 | 68.0 | 48.6 | 73.1 | 1350 |
| 500 | frz30-nogate-capnone-reoff-arm60m1k | 212 | 28 | 26.4 | 43.9 (AGT) | 46.9 (AGT) | 43.9 (AGT) | 43.9 (AGT) | 38.9 | 75 / 4 / 4 / 2 | 63.5 / 63.5 | 75.9 | 54.2 | 71.9 | 1507 |
| 500 | frz30-nogate-capnone-reoff-arm180m1k | 419 | 43 | 30.8 | 44.7 (AGT) | 48.8 (AGT) | 44.7 (AGT) | 44.7 (AGT) | 32.0 | 159 / 13 / 13 / 5 | 91.3 / 91.3 | 115.8 | 82.7 | 100.5 | 2298 |
| 500 | frz30-nogate-capnone-reoff-arm360m1k | 787 | 49 | 34.6 | 52.6 (IRYS) | 93.4 (IRYS) | 70.1 (IRYS) | 52.6 (IRYS) | 26.7 | 282 / 20 / 20 / 10 | 187.2 / 187.2 | 86.7 | 61.9 | 69.7 | 1720 |
| 500 | frz30-nogate-capnone-reoff-arm720m1k | 1368 | 52 | 37.1 | 72.8 (UAI) | 111.5 (IRYS) | 72.8 (UAI) | 52.6 (IRYS) | 54.5 | 474 / 43 / 38 / 22 | 236.2 / 198.7 | 131.2 | 93.6 | 104.0 | 2603 |
| 500 | frz30-nogate-capnone-reoff-arm4320m1k | 2188 | 55 | 38.2 | 227.1 (AGT) | 241.4 (AGT) | 136.3 (AGT) | 227.1 (AGT) | 101.4 | 777 / 72 / 67 / 38 | 457.8 / 428.1 | -160.9 | -114.9 | 81.9 | -3194 |
| 500 | frz30-nogate-capnone-reoff-arm1440m2k | 699 | 21 | 35.8 | 54.6 (UAI) | 56.5 (UAI) | 54.6 (UAI) | 32.8 (AIN) | 55.1 | 240 / 20 / 16 / 11 | 144.8 / 103.1 | 125.5 | 89.6 | 77.0 | 2490 |
| 500 | frz30-nogate-capnone-reoff-arm1440m3k | 222 | 11 | 41.9 | 32.8 (AIN) | 40.8 (AIN) | 32.8 (AIN) | 32.8 (AIN) | 61.5 | 80 / 8 / 7 / 6 | 117.8 / 87.7 | -41.0 | -29.3 | 12.9 | -815 |
| 500 | frz30-gate0.33-capnone-reoff | 1448 | 54 | 30.5 | 22.2 (AIN) | 45.4 (IRYS) | 29.6 (AIN) | 22.2 (AIN) | 11.9 | 628 / 40 / 39 / 15 | 94.6 / 94.6 | 299.3 | 213.7 | 143.8 | 5940 |
| 500 | frz30-gate0.33-cap4-reoff | 1377 | 54 | 30.7 | 22.2 (AIN) | 45.4 (IRYS) | 35.5 (AIN) | 22.2 (AIN) | 12.9 | 630 / 41 / 40 / 13 | 91.0 / 90.7 | 259.9 | 185.6 | 127.7 | 5158 |
| 500 | frz30-gate0.33-cap2-reoff | 1096 | 54 | 31.2 | 19.0 (IRYS) | 45.4 (IRYS) | 38.0 (IRYS) | 19.0 (IRYS) | 20.0 | 639 / 36 / 35 / 12 | 82.7 / 82.0 | 139.3 | 99.4 | 65.1 | 2764 |
| 500 | frz10-nogate-capnone-reoff | 2105 | 54 | 34.5 | 71.2 (UAI) | 93.4 (IRYS) | 71.2 (UAI) | 58.5 (AGT) | 65.3 | 758 / 66 / 61 / 34 | 289.5 / 258.4 | 81.2 | 58.0 | 85.1 | 1612 |
| 500 | frz60-nogate-capnone-reoff | 2105 | 54 | 39.1 | 69.7 (UAI) | 111.5 (IRYS) | 69.7 (UAI) | 61.6 (AGT) | 65.6 | 745 / 74 / 69 / 37 | 289.5 / 258.5 | 88.3 | 63.1 | 106.2 | 1753 |
| 750 | live-nogate-capnone-reoff | 2042 | 53 | 0.0 | 42.5 (UAI) | 45.4 (UAI) | 47.2 (UAI) | 24.3 (Q) | 29.4 | 968 / 32 / 29 / 10 | 104.5 / 74.6 | 99.5 | 100.0 | 64.0 | 3605 |
| 750 | live-gate0.33-capnone-reoff | 1428 | 53 | 0.0 | 14.0 (PTB) | 18.2 (Q) | 20.4 (LIGHT) | 14.0 (PTB) | 8.4 | 767 / 19 / 18 / 4 | 45.3 / 42.9 | 86.9 | 87.4 | 43.0 | 3151 |
| 750 | frz30-nogate-capnone-reoff | 2041 | 53 | 36.6 | 58.3 (IRYS) | 101.7 (IRYS) | 61.7 (UAI) | 58.3 (IRYS) | 43.9 | 743 / 64 / 61 / 29 | 270.4 / 246.5 | 100.0 | 100.5 | 100.0 | 3625 |
| 750 | frz30-nogate-cap6-reoff | 1998 | 53 | 36.4 | 58.3 (IRYS) | 101.7 (IRYS) | 73.9 (UAI) | 58.3 (IRYS) | 44.1 | 744 / 65 / 62 / 29 | 243.0 / 230.2 | 103.7 | 104.2 | 95.8 | 3758 |
| 750 | frz30-nogate-cap4-reoff | 1872 | 53 | 36.3 | 58.3 (IRYS) | 101.7 (IRYS) | 87.6 (UAI) | 58.3 (IRYS) | 42.3 | 749 / 68 / 65 / 29 | 207.8 / 203.0 | 86.7 | 87.2 | 82.0 | 3143 |
| 750 | frz30-nogate-cap2-reoff | 1402 | 53 | 34.2 | 39.4 (IRYS) | 82.5 (IRYS) | 94.8 (UAI) | 39.4 (IRYS) | 39.6 | 761 / 59 / 56 / 21 | 136.9 / 136.9 | 50.8 | 51.0 | 46.7 | 1840 |
| 750 | frz30-nogate-capnone-reon | 2376 | 53 | 35.1 | 58.3 (IRYS) | 101.7 (IRYS) | 61.7 (UAI) | 58.3 (IRYS) | 34.5 | 819 / 68 / 65 / 30 | 285.1 / 262.1 | 109.3 | 109.9 | 115.2 | 3963 |
| 750 | frz30-nogate-cap4-reon | 2168 | 53 | 34.4 | 58.3 (IRYS) | 101.7 (IRYS) | 87.6 (UAI) | 58.3 (IRYS) | 42.0 | 822 / 72 / 69 / 29 | 208.3 / 204.7 | 99.6 | 100.1 | 91.7 | 3608 |
| 750 | frz30-nogate-cap2-reon | 1600 | 53 | 32.0 | 39.4 (IRYS) | 82.5 (IRYS) | 94.8 (UAI) | 39.4 (IRYS) | 35.0 | 825 / 60 / 57 / 21 | 136.6 / 136.5 | 61.2 | 61.5 | 57.8 | 2219 |
| 750 | frz30-nogate-capnone-reoff-arm60m1k | 216 | 29 | 24.5 | 44.5 (AGT) | 47.2 (AGT) | 44.5 (AGT) | 44.5 (AGT) | 26.7 | 77 / 5 / 5 / 1 | 64.4 / 64.4 | 45.6 | 45.8 | 41.4 | 1653 |
| 750 | frz30-nogate-capnone-reoff-arm180m1k | 435 | 46 | 29.7 | 45.1 (AGT) | 49.5 (AGT) | 45.1 (AGT) | 45.1 (AGT) | 30.5 | 170 / 13 / 13 / 6 | 100.3 / 100.3 | 61.4 | 61.8 | 52.2 | 2227 |
| 750 | frz30-nogate-capnone-reoff-arm360m1k | 793 | 48 | 32.0 | 58.3 (IRYS) | 99.1 (IRYS) | 77.8 (IRYS) | 58.3 (IRYS) | 29.3 | 291 / 19 / 19 / 9 | 195.9 / 195.9 | 56.5 | 56.8 | 48.3 | 2047 |
| 750 | frz30-nogate-capnone-reoff-arm720m1k | 1307 | 51 | 35.6 | 58.3 (IRYS) | 101.7 (IRYS) | 61.7 (UAI) | 58.3 (IRYS) | 40.8 | 467 / 37 / 34 / 18 | 236.6 / 208.1 | 81.7 | 82.1 | 66.9 | 2960 |
| 750 | frz30-nogate-capnone-reoff-arm4320m1k | 2112 | 53 | 37.3 | 224.7 (AGT) | 233.3 (AGT) | 134.8 (AGT) | 224.7 (AGT) | 95.4 | 772 / 67 / 64 / 30 | 446.0 / 423.4 | -45.9 | -46.2 | 81.4 | -1665 |
| 750 | frz30-nogate-capnone-reoff-arm1440m2k | 673 | 21 | 35.5 | 37.3 (UAI) | 40.5 (UAI) | 46.7 (UAI) | 33.0 (AIN) | 37.7 | 242 / 21 / 19 / 8 | 133.0 / 102.3 | 80.8 | 81.2 | 55.6 | 2929 |
| 750 | frz30-nogate-capnone-reoff-arm1440m3k | 225 | 10 | 40.0 | 33.4 (AIN) | 41.5 (AIN) | 33.4 (AIN) | 33.4 (AIN) | 69.9 | 81 / 10 / 9 / 6 | 114.4 / 89.8 | -12.8 | -12.9 | 15.0 | -464 |
| 750 | frz30-gate0.33-capnone-reoff | 1427 | 53 | 31.2 | 58.3 (IRYS) | 99.1 (IRYS) | 58.3 (IRYS) | 58.3 (IRYS) | 19.4 | 620 / 39 / 38 / 16 | 180.7 / 180.6 | 119.1 | 119.7 | 59.3 | 4316 |
| 750 | frz30-gate0.33-cap4-reoff | 1350 | 53 | 31.5 | 58.3 (IRYS) | 99.1 (IRYS) | 67.8 (AGT) | 58.3 (IRYS) | 25.8 | 625 / 39 / 38 / 15 | 176.0 / 175.4 | 92.8 | 93.3 | 48.2 | 3362 |
| 750 | frz30-gate0.33-cap2-reoff | 1077 | 53 | 31.0 | 39.4 (IRYS) | 66.6 (IRYS) | 91.7 (AGT) | 39.4 (IRYS) | 27.9 | 631 / 35 / 34 / 12 | 131.6 / 131.1 | 53.9 | 54.2 | 28.5 | 1953 |
| 750 | frz10-nogate-capnone-reoff | 2041 | 53 | 33.7 | 58.3 (IRYS) | 99.1 (IRYS) | 61.8 (UAI) | 58.3 (IRYS) | 46.8 | 751 / 60 / 57 / 29 | 270.4 / 246.4 | 86.1 | 86.6 | 86.7 | 3121 |
| 750 | frz60-nogate-capnone-reoff | 2041 | 53 | 39.0 | 58.6 (AGT) | 101.7 (IRYS) | 60.9 (UAI) | 58.6 (AGT) | 52.4 | 745 / 68 / 65 / 31 | 272.4 / 249.3 | 76.3 | 76.7 | 93.3 | 2765 |

## B. the reading by cell (rule in the script's docstring; counts over the four phases)

| cell | ref | reading | reaches_R0_tail | LOWER (episode null), without UAI | LOWER (episode null), without the reference's worst coin | LOWER (fill null), without UAI | LOWER (fill null), without the worst coin | money above the null's p95 | realised dd below the reference | marked dd below the reference | realised dd <= R0 gate cell | marked dd <= R0 gate cell | realised dd % by phase 0/250/500/750 | marked dd % by phase | money without UAI % of the reference by phase | fills by phase |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| live-gate0.33-capnone-reoff | live-nogate-capnone-reoff | CHANGES THE TAIL | yes | 4 of 4 | 4 of 4 | 4 of 4 | 4 of 4 | 1 of 4 | 4 of 4 | 4 of 4 | 4 of 4 | 4 of 4 | 13.7 / 15.7 / 14.5 / 14.0 | 19.9 / 17.0 / 20.4 / 18.2 | 91 / 80 / 120 / 87 | 1357 / 1438 / 1448 / 1428 |
| frz30-nogate-cap6-reoff | frz30-nogate-capnone-reoff | mixed | no | 0 of 4 | 1 of 4 | 0 of 4 | 1 of 4 | 0 of 4 | 3 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 74.0 / 68.8 / 60.5 / 58.3 | 140.5 / 129.2 / 111.5 / 101.7 | 94 / 114 / 106 / 104 | 1950 / 2022 / 2050 / 1998 |
| frz30-nogate-cap4-reoff | frz30-nogate-capnone-reoff | mixed | no | 0 of 4 | 1 of 4 | 1 of 4 | 1 of 4 | 0 of 4 | 3 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 74.0 / 68.8 / 59.8 / 58.3 | 140.5 / 129.2 / 111.5 / 101.7 | 67 / 82 / 85 / 87 | 1832 / 1900 / 1910 / 1872 |
| frz30-nogate-cap2-reoff | frz30-nogate-capnone-reoff | mixed | no | 2 of 4 | 3 of 4 | 4 of 4 | 4 of 4 | 0 of 4 | 4 of 4 | 4 of 4 | 0 of 4 | 0 of 4 | 40.4 / 41.6 / 39.0 / 39.4 | 105.2 / 93.7 / 93.7 / 82.5 | 51 / 51 / 46 / 51 | 1394 / 1424 / 1412 / 1402 |
| frz30-nogate-capnone-reon | frz30-nogate-capnone-reoff | no null: tail not below F0 at 4 of 4 | no | no null | no null | no null | no null | no null | 0 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 83.1 / 83.6 / 74.1 / 58.3 | 140.5 / 129.2 / 111.5 / 101.7 | 116 / 123 / 103 / 109 | 2300 / 2444 / 2466 / 2376 |
| frz30-nogate-cap4-reon | frz30-nogate-capnone-reoff | no null: tail not below F0 at 4 of 4 | no | no null | no null | no null | no null | no null | 3 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 74.0 / 68.8 / 59.8 / 58.3 | 140.5 / 129.2 / 111.5 / 101.7 | 84 / 113 / 99 / 100 | 2102 / 2219 / 2224 / 2168 |
| frz30-nogate-cap2-reon | frz30-nogate-capnone-reoff | CHANGES THE TAIL | no | 4 of 4 | 4 of 4 | 4 of 4 | 4 of 4 | 0 of 4 | 4 of 4 | 4 of 4 | 0 of 4 | 0 of 4 | 40.4 / 41.6 / 39.0 / 39.4 | 105.2 / 93.7 / 93.7 / 82.5 | 60 / 76 / 68 / 61 | 1574 / 1620 / 1609 / 1600 |
| frz30-nogate-capnone-reoff-arm60m1k | frz30-nogate-capnone-reoff | mixed | no | 0 of 4 | 0 of 4 | 2 of 4 | 3 of 4 | 1 of 4 | 4 of 4 | 4 of 4 | 0 of 4 | 0 of 4 | 44.6 / 51.3 / 43.9 / 44.5 | 47.3 / 79.5 / 46.9 / 47.2 | 41 / 61 / 76 / 46 | 203 / 211 / 212 / 216 |
| frz30-nogate-capnone-reoff-arm180m1k | frz30-nogate-capnone-reoff | mixed | no | 0 of 4 | 0 of 4 | 0 of 4 | 1 of 4 | 0 of 4 | 4 of 4 | 4 of 4 | 0 of 4 | 0 of 4 | 45.4 / 51.3 / 44.7 / 45.1 | 49.6 / 79.5 / 48.8 / 49.5 | 55 / 90 / 116 / 61 | 406 / 407 / 419 / 435 |
| frz30-nogate-capnone-reoff-arm360m1k | frz30-nogate-capnone-reoff | mixed | no | 0 of 4 | 0 of 4 | 3 of 4 | 3 of 4 | 0 of 4 | 3 of 4 | 4 of 4 | 0 of 4 | 0 of 4 | 74.0 / 68.8 / 52.6 / 58.3 | 127.4 / 123.6 / 93.4 / 99.1 | 45 / 49 / 87 / 56 | 752 / 749 / 787 / 793 |
| frz30-nogate-capnone-reoff-arm720m1k | frz30-nogate-capnone-reoff | mixed | no | 0 of 4 | 0 of 4 | 4 of 4 | 4 of 4 | 0 of 4 | 1 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 78.8 / 84.4 / 72.8 / 58.3 | 140.5 / 129.2 / 111.5 / 101.7 | 83 / 75 / 131 / 82 | 1300 / 1333 / 1368 / 1307 |
| frz30-nogate-capnone-reoff-arm4320m1k | frz30-nogate-capnone-reoff | no null: tail not below F0 at 4 of 4 | no | no null | no null | no null | no null | no null | 0 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 232.8 / 231.4 / 227.1 / 224.7 | 247.7 / 245.3 / 241.4 / 233.3 | -5 / -110 / -161 / -46 | 2066 / 2162 / 2188 / 2112 |
| frz30-nogate-capnone-reoff-arm1440m2k | frz30-nogate-capnone-reoff | mixed | no | 0 of 4 | 0 of 4 | 3 of 4 | 3 of 4 | 0 of 4 | 4 of 4 | 4 of 4 | 0 of 4 | 0 of 4 | 62.6 / 64.5 / 54.6 / 37.3 | 66.5 / 66.4 / 56.5 / 40.5 | 85 / 97 / 125 / 81 | 683 / 666 / 699 / 673 |
| frz30-nogate-capnone-reoff-arm1440m3k | frz30-nogate-capnone-reoff | mixed | no | 0 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 4 of 4 | 4 of 4 | 0 of 4 | 0 of 4 | 31.7 / 33.8 / 32.8 / 33.4 | 35.5 / 39.2 / 40.8 / 41.5 | 21 / -26 / -41 / -13 | 232 / 211 / 222 / 225 |
| frz30-gate0.33-capnone-reoff | frz30-nogate-capnone-reoff | ONLY ADDS MONEY | no | 2 of 4 | 3 of 4 | 3 of 4 | 3 of 4 | 3 of 4 | 3 of 4 | 3 of 4 | 0 of 4 | 0 of 4 | 74.0 / 51.8 / 22.2 / 58.3 | 140.5 / 92.9 / 45.4 / 99.1 | 120 / 191 / 299 / 119 | 1357 / 1437 / 1448 / 1427 |
| frz30-gate0.33-cap4-reoff | frz30-nogate-capnone-reoff | mixed | no | 2 of 4 | 3 of 4 | 3 of 4 | 3 of 4 | 1 of 4 | 3 of 4 | 3 of 4 | 0 of 4 | 0 of 4 | 74.0 / 51.8 / 22.2 / 58.3 | 140.5 / 92.9 / 45.4 / 99.1 | 97 / 165 / 260 / 93 | 1299 / 1378 / 1377 / 1350 |
| frz30-gate0.33-cap2-reoff | frz30-nogate-capnone-reoff | mixed | no | 2 of 4 | 3 of 4 | 2 of 4 | 3 of 4 | 0 of 4 | 4 of 4 | 4 of 4 | 0 of 4 | 0 of 4 | 39.2 / 35.5 / 19.0 / 39.4 | 105.2 / 62.7 / 45.4 / 66.6 | 69 / 91 / 139 / 54 | 1048 / 1099 / 1096 / 1077 |
| frz10-nogate-capnone-reoff | frz30-nogate-capnone-reoff | no null: tail not below F0 at 4 of 4 | no | no null | no null | no null | no null | no null | 0 of 4 | 3 of 4 | 0 of 4 | 0 of 4 | 83.4 / 83.6 / 71.2 / 58.3 | 140.5 / 123.6 / 93.4 / 99.1 | 92 / 89 / 81 / 86 | 1998 / 2073 / 2105 / 2041 |
| frz60-nogate-capnone-reoff | frz30-nogate-capnone-reoff | no null: tail not below F0 at 4 of 4 | no | no null | no null | no null | no null | no null | 3 of 4 | 0 of 4 | 0 of 4 | 0 of 4 | 82.1 / 82.6 / 69.7 / 58.6 | 140.5 / 129.2 / 111.5 / 101.7 | 91 / 81 / 88 / 76 | 1998 / 2073 / 2105 / 2041 |

## C. the tail rule per phase and cell (episode-level null; «LOWER» = below the null's p5 on (i) or (ii) without the coin named)

| phase ms | cell | reference | without | refused | (i) episodes < -2 %: obs / p5 / p50 | (ii) ten worst, pp: obs / p5 / p50 | LOWER | (iii) book dd %: obs / p5 / p50 | money $: obs / p95 | money above p95 |
|---|---|---|---|---|---|---|---|---|---|---|
| 0 | live-gate0.33-capnone-reoff | live-nogate-capnone-reoff | UAI | 32.1 % | 16 / 16 / 20 | 44.6 / 46.8 / 64.3 | yes | 9.0 / 10.6 / 29.6 | 2578 / 3001 | no |
| 0 | frz30-nogate-cap6-reoff | frz30-nogate-capnone-reoff | UAI | 2.4 % | 60 / 57 / 59 | 230.7 / 210.5 / 236.9 | no | 44.1 / 38.6 / 47.9 | 4522 / 5763 | no |
| 0 | frz30-nogate-cap4-reoff | frz30-nogate-capnone-reoff | UAI | 8.3 % | 61 / 51 / 55 | 218.9 / 169.6 / 234.7 | no | 39.9 / 30.2 / 47.9 | 3193 / 6123 | no |
| 0 | frz30-nogate-cap2-reoff | frz30-nogate-capnone-reoff | UAI | 30.2 % | 52 / 36 / 42 | 126.2 / 113.4 / 191.0 | no | 34.3 / 21.6 / 43.3 | 2427 / 5745 | no |
| 0 | frz30-nogate-capnone-reon | F0 | - | no null (more fills than the reference) |  |  |  |  |  |  |
| 0 | frz30-nogate-cap4-reon | F0 | - | no null (more fills than the reference) |  |  |  |  |  |  |
| 0 | frz30-nogate-cap2-reon | frz30-nogate-capnone-reoff | UAI | 21.2 % | 54 / 42 / 47 | 125.4 / 131.7 / 210.5 | yes | 34.2 / 23.0 / 45.1 | 2886 / 6085 | no |
| 0 | frz30-nogate-capnone-reoff-arm60m1k | frz30-nogate-capnone-reoff | UAI | 89.8 % | 3 / 2 / 6 | 54.9 / 15.8 / 37.3 | no | 26.8 / 4.4 / 18.0 | 1964 / 1865 | yes |
| 0 | frz30-nogate-capnone-reoff-arm180m1k | frz30-nogate-capnone-reoff | UAI | 79.7 % | 12 / 7 / 12 | 86.4 / 36.5 / 71.3 | no | 25.8 / 7.2 / 28.6 | 2647 / 2878 | no |
| 0 | frz30-nogate-capnone-reoff-arm360m1k | frz30-nogate-capnone-reoff | UAI | 62.4 % | 23 / 16 / 23 | 184.5 / 61.7 / 121.0 | no | 19.7 / 13.9 / 37.1 | 2135 / 4293 | no |
| 0 | frz30-nogate-capnone-reoff-arm720m1k | frz30-nogate-capnone-reoff | UAI | 34.9 % | 36 / 33 / 39 | 195.3 / 100.5 / 182.9 | no | 43.3 / 21.2 / 43.0 | 3977 / 5621 | no |
| 0 | frz30-nogate-capnone-reoff-arm4320m1k | F0 | - | no null (more fills than the reference) |  |  |  |  |  |  |
| 0 | frz30-nogate-capnone-reoff-arm1440m2k | frz30-nogate-capnone-reoff | UAI | 65.8 % | 21 / 14 / 21 | 72.1 / 56.0 / 111.4 | no | 64.2 / 12.1 / 35.3 | 4085 / 4140 | no |
| 0 | frz30-nogate-capnone-reoff-arm1440m3k | frz30-nogate-capnone-reoff | UAI | 88.4 % | 8 / 3 / 7 | 57.1 / 19.0 / 42.2 | no | 43.2 / 4.9 / 21.4 | 1005 / 2042 | no |
| 0 | frz30-gate0.33-capnone-reoff | frz30-nogate-capnone-reoff | UAI | 32.1 % | 38 / 35 / 41 | 142.0 / 105.6 / 188.8 | no | 21.6 / 21.4 / 43.4 | 5771 / 5704 | yes |
| 0 | frz30-gate0.33-cap4-reoff | frz30-nogate-capnone-reoff | UAI | 35.0 % | 38 / 33 / 39 | 139.8 / 100.5 / 182.9 | no | 23.3 / 21.2 / 42.9 | 4647 / 5630 | no |
| 0 | frz30-gate0.33-cap2-reoff | frz30-nogate-capnone-reoff | UAI | 47.5 % | 34 / 25 / 31 | 96.8 / 83.1 / 154.1 | no | 18.8 / 20.0 / 39.1 | 3324 / 5248 | no |
| 0 | frz10-nogate-capnone-reoff | F0 | - | no null (more fills than the reference) |  |  |  |  |  |  |
| 0 | frz60-nogate-capnone-reoff | F0 | - | no null (more fills than the reference) |  |  |  |  |  |  |
| 250 | live-gate0.33-capnone-reoff | live-nogate-capnone-reoff | UAI | 30.6 % | 13 / 11 / 15 | 37.1 / 40.2 / 56.9 | yes | 9.4 / 12.0 / 32.3 | 3044 / 3652 | no |
| 250 | frz30-nogate-cap6-reoff | frz30-nogate-capnone-reoff | UAI | 2.5 % | 63 / 56 / 59 | 302.4 / 280.3 / 320.0 | no | 64.2 / 60.4 / 72.7 | 2922 / 3623 | no |
| 250 | frz30-nogate-cap4-reoff | frz30-nogate-capnone-reoff | UAI | 8.3 % | 62 / 52 / 55 | 281.2 / 252.6 / 316.0 | no | 61.4 / 52.6 / 70.2 | 2111 / 4187 | no |
| 250 | frz30-nogate-cap2-reoff | frz30-nogate-capnone-reoff | UAI | 31.3 % | 51 / 35 / 41 | 172.3 / 177.4 / 255.0 | yes | 55.7 / 33.6 / 61.4 | 1304 / 4485 | no |
| 250 | frz30-nogate-capnone-reon | F0 | - | no null (more fills than the reference) |  |  |  |  |  |  |
| 250 | frz30-nogate-cap4-reon | F0 | - | no null (more fills than the reference) |  |  |  |  |  |  |
| 250 | frz30-nogate-cap2-reon | frz30-nogate-capnone-reoff | UAI | 21.9 % | 52 / 42 / 47 | 172.2 / 209.1 / 277.9 | yes | 51.1 / 38.9 / 64.9 | 1950 / 4632 | no |
| 250 | frz30-nogate-capnone-reoff-arm60m1k | frz30-nogate-capnone-reoff | UAI | 89.8 % | 5 / 2 / 6 | 112.9 / 18.4 / 53.4 | no | 38.2 / 5.3 / 25.7 | 1574 / 1806 | no |
| 250 | frz30-nogate-capnone-reoff-arm180m1k | frz30-nogate-capnone-reoff | UAI | 80.4 % | 11 / 7 / 12 | 132.0 / 43.0 / 100.5 | no | 31.7 / 9.2 / 34.4 | 2301 / 2625 | no |
| 250 | frz30-nogate-capnone-reoff-arm360m1k | frz30-nogate-capnone-reoff | UAI | 63.9 % | 17 / 16 / 22 | 258.1 / 86.0 / 161.1 | no | 23.1 / 19.9 / 45.2 | 1248 / 3609 | no |
| 250 | frz30-nogate-capnone-reoff-arm720m1k | frz30-nogate-capnone-reoff | UAI | 35.7 % | 34 / 33 / 38 | 281.3 / 168.2 / 244.3 | no | 72.7 / 30.3 / 59.4 | 1936 / 4387 | no |
| 250 | frz30-nogate-capnone-reoff-arm4320m1k | F0 | - | no null (more fills than the reference) |  |  |  |  |  |  |
| 250 | frz30-nogate-capnone-reoff-arm1440m2k | frz30-nogate-capnone-reoff | UAI | 67.9 % | 17 / 14 / 19 | 99.4 / 75.6 / 149.3 | no | 74.8 / 18.7 / 42.7 | 2497 / 3448 | no |
| 250 | frz30-nogate-capnone-reoff-arm1440m3k | frz30-nogate-capnone-reoff | UAI | 89.8 % | 8 / 2 / 6 | 88.8 / 18.4 / 53.4 | no | 59.4 / 5.3 / 25.7 | -663 / 1806 | no |
| 250 | frz30-gate0.33-capnone-reoff | frz30-nogate-capnone-reoff | UAI | 30.7 % | 39 / 36 / 42 | 140.9 / 177.8 / 256.4 | yes | 24.7 / 33.6 / 61.6 | 4906 / 4589 | yes |
| 250 | frz30-gate0.33-cap4-reoff | frz30-nogate-capnone-reoff | UAI | 33.5 % | 39 / 34 / 40 | 137.9 / 174.2 / 249.7 | yes | 24.5 / 30.8 / 60.1 | 4244 / 4440 | no |
| 250 | frz30-gate0.33-cap2-reoff | frz30-nogate-capnone-reoff | UAI | 47.0 % | 32 / 26 / 32 | 111.6 / 133.5 / 211.9 | yes | 29.9 / 25.1 / 54.0 | 2328 / 4210 | no |
| 250 | frz10-nogate-capnone-reoff | F0 | - | no null (more fills than the reference) |  |  |  |  |  |  |
| 250 | frz60-nogate-capnone-reoff | F0 | - | no null (more fills than the reference) |  |  |  |  |  |  |
| 500 | live-gate0.33-capnone-reoff | live-nogate-capnone-reoff | UAI | 31.2 % | 15 / 16 / 21 | 43.8 / 57.7 / 73.9 | yes | 9.6 / 15.6 / 35.0 | 3325 / 2902 | yes |
| 500 | frz30-nogate-cap6-reoff | frz30-nogate-capnone-reoff | UAI | 2.6 % | 66 / 60 / 63 | 241.7 / 224.7 / 258.4 | no | 62.3 / 53.1 / 64.7 | 2103 / 3094 | no |
| 500 | frz30-nogate-cap4-reoff | frz30-nogate-capnone-reoff | UAI | 9.3 % | 67 / 54 / 58 | 212.7 / 199.8 / 255.9 | no | 56.4 / 46.0 / 64.8 | 1689 / 3681 | no |
| 500 | frz30-nogate-cap2-reoff | frz30-nogate-capnone-reoff | UAI | 32.9 % | 58 / 37 / 43 | 132.9 / 141.9 / 201.4 | yes | 57.1 / 30.2 / 57.3 | 919 / 4104 | no |
| 500 | frz30-nogate-capnone-reon | F0 | - | no null (more fills than the reference) |  |  |  |  |  |  |
| 500 | frz30-nogate-cap4-reon | F0 | - | no null (more fills than the reference) |  |  |  |  |  |  |
| 500 | frz30-nogate-cap2-reon | frz30-nogate-capnone-reoff | UAI | 23.6 % | 59 / 43 / 49 | 133.1 / 160.1 / 222.9 | yes | 45.5 / 35.7 / 60.7 | 1350 / 4089 | no |
| 500 | frz30-nogate-capnone-reoff-arm60m1k | frz30-nogate-capnone-reoff | UAI | 89.9 % | 4 / 3 / 6 | 63.5 / 18.6 / 47.4 | no | 38.9 / 4.8 / 22.7 | 1507 / 1715 | no |
| 500 | frz30-nogate-capnone-reoff-arm180m1k | frz30-nogate-capnone-reoff | UAI | 80.1 % | 13 / 8 / 13 | 91.3 / 43.2 / 90.2 | no | 32.0 / 9.6 / 32.9 | 2298 / 2384 | no |
| 500 | frz30-nogate-capnone-reoff-arm360m1k | frz30-nogate-capnone-reoff | UAI | 62.6 % | 20 / 18 / 24 | 187.2 / 74.8 / 139.5 | no | 26.7 / 18.0 / 43.9 | 1720 / 3412 | no |
| 500 | frz30-nogate-capnone-reoff-arm720m1k | frz30-nogate-capnone-reoff | UAI | 35.0 % | 38 / 36 / 42 | 198.7 / 136.1 / 196.7 | no | 54.5 / 28.4 / 56.7 | 2603 / 4123 | no |
| 500 | frz30-nogate-capnone-reoff-arm4320m1k | F0 | - | no null (more fills than the reference) |  |  |  |  |  |  |
| 500 | frz30-nogate-capnone-reoff-arm1440m2k | frz30-nogate-capnone-reoff | UAI | 66.8 % | 16 / 15 / 21 | 103.1 / 69.6 / 128.0 | no | 55.1 / 17.5 / 41.1 | 2490 / 3144 | no |
| 500 | frz30-nogate-capnone-reoff-arm1440m3k | frz30-nogate-capnone-reoff | UAI | 89.5 % | 7 / 3 / 7 | 87.7 / 19.9 / 49.6 | no | 61.5 / 4.9 / 23.8 | -815 / 1731 | no |
| 500 | frz30-gate0.33-capnone-reoff | frz30-nogate-capnone-reoff | UAI | 31.2 % | 39 / 38 / 44 | 94.6 / 146.3 / 204.7 | yes | 11.9 / 30.8 / 57.6 | 5940 / 4110 | yes |
| 500 | frz30-gate0.33-cap4-reoff | frz30-nogate-capnone-reoff | UAI | 34.6 % | 40 / 36 / 42 | 90.7 / 136.4 / 197.5 | yes | 12.9 / 28.8 / 56.7 | 5158 / 4160 | yes |
| 500 | frz30-gate0.33-cap2-reoff | frz30-nogate-capnone-reoff | UAI | 47.9 % | 35 / 27 / 33 | 82.0 / 109.8 / 171.7 | yes | 20.0 / 22.1 / 50.8 | 2764 / 3801 | no |
| 500 | frz10-nogate-capnone-reoff | F0 | - | no null (more fills than the reference) |  |  |  |  |  |  |
| 500 | frz60-nogate-capnone-reoff | F0 | - | no null (more fills than the reference) |  |  |  |  |  |  |
| 750 | live-gate0.33-capnone-reoff | live-nogate-capnone-reoff | UAI | 30.1 % | 18 / 16 / 20 | 42.9 / 49.6 / 64.7 | yes | 8.4 / 12.4 / 28.5 | 3151 / 3495 | no |
| 750 | frz30-nogate-cap6-reoff | frz30-nogate-capnone-reoff | UAI | 2.1 % | 62 / 58 / 60 | 230.2 / 224.2 / 246.5 | no | 44.1 / 37.5 / 44.7 | 3758 / 4499 | no |
| 750 | frz30-nogate-cap6-reoff | frz30-nogate-capnone-reoff | IRYS | 2.1 % | 64 / 60 / 62 | 195.8 / 201.9 / 223.3 | yes | 44.1 / 37.5 / 44.7 | 2389 / 2785 | no |
| 750 | frz30-nogate-cap4-reoff | frz30-nogate-capnone-reoff | UAI | 8.3 % | 65 / 52 / 56 | 203.0 / 197.8 / 245.5 | no | 42.3 / 30.0 / 45.9 | 3143 / 4947 | no |
| 750 | frz30-nogate-cap4-reoff | frz30-nogate-capnone-reoff | IRYS | 8.3 % | 67 / 54 / 58 | 159.9 / 187.3 / 222.4 | yes | 42.3 / 30.0 / 45.9 | 2176 / 3477 | no |
| 750 | frz30-nogate-cap2-reoff | frz30-nogate-capnone-reoff | UAI | 31.3 % | 56 / 36 / 42 | 136.9 / 134.5 / 199.5 | no | 39.6 / 24.3 / 44.5 | 1840 / 5330 | no |
| 750 | frz30-nogate-cap2-reoff | frz30-nogate-capnone-reoff | IRYS | 31.3 % | 58 / 37 / 43 | 104.2 / 135.6 / 186.1 | yes | 39.6 / 24.3 / 44.5 | 1189 / 4078 | no |
| 750 | frz30-nogate-capnone-reon | F0 | - | no null (more fills than the reference) |  |  |  |  |  |  |
| 750 | frz30-nogate-cap4-reon | F0 | - | no null (more fills than the reference) |  |  |  |  |  |  |
| 750 | frz30-nogate-cap2-reon | frz30-nogate-capnone-reoff | UAI | 21.6 % | 57 / 42 / 48 | 136.5 / 157.8 / 214.3 | yes | 35.0 / 27.5 / 46.0 | 2219 / 5328 | no |
| 750 | frz30-nogate-cap2-reon | frz30-nogate-capnone-reoff | IRYS | 21.6 % | 59 / 44 / 50 | 103.8 / 153.2 / 200.0 | yes | 35.0 / 27.5 / 46.0 | 1567 / 3966 | no |
| 750 | frz30-nogate-capnone-reoff-arm60m1k | frz30-nogate-capnone-reoff | UAI | 89.4 % | 5 / 3 / 6 | 64.4 / 18.5 / 46.1 | no | 26.7 / 5.1 / 22.9 | 1653 / 1991 | no |
| 750 | frz30-nogate-capnone-reoff-arm60m1k | frz30-nogate-capnone-reoff | IRYS | 89.4 % | 5 / 3 / 7 | 64.4 / 19.9 / 50.6 | no | 26.7 / 5.1 / 22.9 | 1725 / 1847 | no |
| 750 | frz30-nogate-capnone-reoff-arm180m1k | frz30-nogate-capnone-reoff | UAI | 78.7 % | 13 / 8 / 13 | 100.3 / 45.2 / 91.9 | no | 30.5 / 8.5 / 30.9 | 2227 / 2899 | no |
| 750 | frz30-nogate-capnone-reoff-arm180m1k | frz30-nogate-capnone-reoff | IRYS | 78.7 % | 13 / 8 / 13 | 100.3 / 48.3 / 91.0 | no | 30.5 / 8.5 / 30.9 | 2270 / 2706 | no |
| 750 | frz30-nogate-capnone-reoff-arm360m1k | frz30-nogate-capnone-reoff | UAI | 61.1 % | 19 / 17 / 24 | 195.9 / 73.7 / 136.4 | no | 29.3 / 18.2 / 38.0 | 2047 / 4227 | no |
| 750 | frz30-nogate-capnone-reoff-arm360m1k | frz30-nogate-capnone-reoff | IRYS | 61.1 % | 18 / 18 / 24 | 142.2 / 83.5 / 132.8 | no | 29.3 / 18.2 / 38.0 | 3385 / 3553 | no |
| 750 | frz30-nogate-capnone-reoff-arm720m1k | frz30-nogate-capnone-reoff | UAI | 36.0 % | 34 / 33 / 39 | 208.1 / 126.0 / 190.4 | no | 40.8 / 22.8 / 44.0 | 2960 / 5045 | no |
| 750 | frz30-nogate-capnone-reoff-arm720m1k | frz30-nogate-capnone-reoff | IRYS | 36.0 % | 36 / 34 / 40 | 187.9 / 127.5 / 180.2 | no | 40.8 / 22.8 / 44.0 | 1324 / 3984 | no |
| 750 | frz30-nogate-capnone-reoff-arm4320m1k | F0 | - | no null (more fills than the reference) |  |  |  |  |  |  |
| 750 | frz30-nogate-capnone-reoff-arm1440m2k | frz30-nogate-capnone-reoff | UAI | 67.0 % | 19 / 14 / 20 | 102.3 / 65.8 / 123.1 | no | 37.7 / 13.7 / 36.3 | 2929 / 3875 | no |
| 750 | frz30-nogate-capnone-reoff-arm1440m2k | frz30-nogate-capnone-reoff | IRYS | 67.0 % | 21 / 15 / 21 | 133.0 / 73.4 / 120.2 | no | 37.7 / 13.7 / 36.3 | 1186 / 3403 | no |
| 750 | frz30-nogate-capnone-reoff-arm1440m3k | frz30-nogate-capnone-reoff | UAI | 89.0 % | 9 / 3 / 7 | 89.8 / 19.2 / 48.0 | no | 69.9 / 5.2 / 23.1 | -464 / 2005 | no |
| 750 | frz30-nogate-capnone-reoff-arm1440m3k | frz30-nogate-capnone-reoff | IRYS | 89.0 % | 10 / 3 / 7 | 114.4 / 21.5 / 52.2 | no | 69.9 / 5.2 / 23.1 | -1772 / 1888 | no |
| 750 | frz30-gate0.33-capnone-reoff | frz30-nogate-capnone-reoff | UAI | 30.1 % | 38 / 36 / 43 | 180.6 / 134.6 / 202.7 | no | 19.4 / 24.9 / 44.7 | 4316 / 5354 | no |
| 750 | frz30-gate0.33-capnone-reoff | frz30-nogate-capnone-reoff | IRYS | 30.1 % | 38 / 38 / 44 | 129.7 / 136.6 / 187.0 | yes | 19.4 / 24.9 / 44.7 | 5066 / 4117 | yes |
| 750 | frz30-gate0.33-cap4-reoff | frz30-nogate-capnone-reoff | UAI | 33.9 % | 38 / 35 / 40 | 175.4 / 129.2 / 194.4 | no | 25.8 / 23.2 / 44.4 | 3362 / 5155 | no |
| 750 | frz30-gate0.33-cap4-reoff | frz30-nogate-capnone-reoff | IRYS | 33.9 % | 38 / 36 / 42 | 124.6 / 131.9 / 183.5 | yes | 25.8 / 23.2 / 44.4 | 4048 / 4006 | yes |
| 750 | frz30-gate0.33-cap2-reoff | frz30-nogate-capnone-reoff | UAI | 47.2 % | 34 / 26 / 32 | 131.1 / 105.6 / 170.6 | no | 27.9 / 20.7 / 41.7 | 1953 / 4893 | no |
| 750 | frz30-gate0.33-cap2-reoff | frz30-nogate-capnone-reoff | IRYS | 47.2 % | 34 / 27 / 33 | 97.5 / 107.4 / 161.0 | yes | 27.9 / 20.7 / 41.7 | 2323 / 3976 | no |
| 750 | frz10-nogate-capnone-reoff | F0 | - | no null (more fills than the reference) |  |  |  |  |  |  |
| 750 | frz60-nogate-capnone-reoff | F0 | - | no null (more fills than the reference) |  |  |  |  |  |  |

## D. the five worst episodes of every cell and phase (net of the episode in % of the coin's capital, start UTC, fills)

| phase ms | cell | five worst episodes |
|---|---|---|
| 0 | live-nogate-capnone-reoff | UAI 08.11 01:20 -31.4 % (10); Q 27.10 06:28 -16.8 % (6); UAI 05.11 02:40 -12.0 % (8); LIGHT 25.10 08:44 -12.0 % (4); SIREN 16.10 08:10 -11.6 % (10) |
| 0 | live-gate0.33-capnone-reoff | PTB 22.10 08:35 -8.1 % (5); UAI 05.11 02:40 -6.6 % (4); Q 18.10 10:37 -6.4 % (5); LYN 10.11 10:15 -5.3 % (5); LYN 12.11 19:55 -4.4 % (4) |
| 0 | frz30-nogate-capnone-reoff | IRYS 23.10 15:18 -74.0 % (4); AGT 11.11 08:13 -44.6 % (3); Q 27.10 06:26 -34.1 % (7); UAI 08.11 01:20 -31.7 % (10); UAI 03.11 13:59 -20.7 % (10) |
| 0 | frz30-nogate-cap6-reoff | IRYS 23.10 15:18 -74.0 % (4); AGT 11.11 08:13 -44.6 % (3); Q 27.10 06:26 -31.5 % (7); UAI 08.11 01:20 -20.0 % (6); UAI 03.11 13:59 -16.9 % (6) |
| 0 | frz30-nogate-cap4-reoff | IRYS 23.10 15:18 -74.0 % (4); AGT 11.11 08:13 -44.6 % (3); Q 27.10 06:26 -26.4 % (7); AKE 13.11 05:24 -16.4 % (4); UAI 08.11 01:20 -13.4 % (4) |
| 0 | frz30-nogate-cap2-reoff | IRYS 23.10 15:18 -39.2 % (2); AGT 11.11 08:13 -29.9 % (2); ESPORTS 03.11 04:57 -10.4 % (1); AKE 13.11 05:24 -8.4 % (2); EPIC 16.10 17:24 -7.3 % (2) |
| 0 | frz30-nogate-capnone-reon | IRYS 23.10 15:18 -74.0 % (4); AGT 11.11 08:13 -44.6 % (3); Q 27.10 05:05 -39.0 % (16); UAI 08.11 01:20 -31.7 % (10); UAI 03.11 13:59 -20.7 % (10) |
| 0 | frz30-nogate-cap4-reon | IRYS 23.10 15:18 -74.0 % (4); AGT 11.11 08:13 -44.6 % (3); AKE 13.11 05:24 -16.4 % (4); UAI 08.11 01:20 -13.4 % (4); Q 27.10 05:05 -12.5 % (10) |
| 0 | frz30-nogate-cap2-reon | IRYS 23.10 15:18 -39.2 % (2); AGT 11.11 08:13 -29.9 % (2); ESPORTS 03.11 04:57 -10.4 % (1); AKE 13.11 05:24 -8.4 % (2); EPIC 16.10 17:24 -7.3 % (2) |
| 0 | frz30-nogate-capnone-reoff-arm60m1k | AGT 11.11 08:13 -44.6 % (3); TAG 25.10 08:42 -4.7 % (1); AIN 06.11 04:54 -3.2 % (5); PARTI 29.10 16:38 -0.7 % (2); IDOL 11.11 20:50 -0.7 % (2) |
| 0 | frz30-nogate-capnone-reoff-arm180m1k | AGT 11.11 08:13 -44.6 % (3); IDOL 02.11 11:52 -6.5 % (4); BULLA 13.11 22:45 -6.2 % (3); XNY 23.10 19:15 -5.2 % (2); TRUTH 14.10 03:56 -4.8 % (1) |
| 0 | frz30-nogate-capnone-reoff-arm360m1k | IRYS 23.10 15:18 -74.0 % (4); AGT 11.11 08:13 -44.6 % (3); AIN 26.10 20:15 -17.0 % (8); AGT 16.10 23:15 -12.0 % (5); ESPORTS 03.11 04:57 -10.4 % (1) |
| 0 | frz30-nogate-capnone-reoff-arm720m1k | IRYS 23.10 15:18 -74.0 % (4); AGT 11.11 08:13 -44.6 % (3); UAI 08.11 01:20 -31.7 % (10); UAI 03.11 13:59 -20.7 % (10); AIN 26.10 20:15 -17.0 % (8) |
| 0 | frz30-nogate-capnone-reoff-arm4320m1k | AGT 11.11 08:07 -213.5 % (10); IRYS 23.10 15:18 -74.0 % (4); Q 27.10 06:26 -34.1 % (7); UAI 08.11 01:20 -31.7 % (10); UAI 03.11 13:59 -20.7 % (10) |
| 0 | frz30-nogate-capnone-reoff-arm1440m2k | UAI 08.11 01:20 -31.7 % (10); UAI 03.11 13:59 -21.6 % (8); AIN 26.10 20:15 -17.0 % (8); AKE 31.10 06:41 -12.0 % (5); AGT 16.10 23:15 -12.0 % (5) |
| 0 | frz30-nogate-capnone-reoff-arm1440m3k | UAI 08.11 01:20 -31.7 % (10); AIN 26.10 20:15 -17.0 % (8); AKE 31.10 06:41 -12.0 % (5); AGT 16.10 23:15 -12.0 % (5); AIN 05.11 23:34 -3.5 % (4) |
| 0 | frz30-gate0.33-capnone-reoff | IRYS 23.10 15:18 -74.0 % (4); AGT 16.10 23:15 -12.0 % (5); ESPORTS 03.11 04:57 -10.4 % (1); UAI 05.11 02:40 -9.1 % (4); AIN 07.11 00:37 -6.8 % (4) |
| 0 | frz30-gate0.33-cap4-reoff | IRYS 23.10 15:18 -74.0 % (4); ESPORTS 03.11 04:57 -10.4 % (1); AGT 16.10 23:15 -9.7 % (4); UAI 05.11 02:40 -9.1 % (4); AIN 07.11 00:37 -6.8 % (4) |
| 0 | frz30-gate0.33-cap2-reoff | IRYS 23.10 15:18 -39.2 % (2); ESPORTS 03.11 04:57 -10.4 % (1); EPIC 16.10 17:24 -7.3 % (2); Q 27.10 06:20 -7.0 % (3); AIN 05.11 23:34 -6.5 % (1) |
| 0 | frz10-nogate-capnone-reoff | IRYS 23.10 15:18 -74.0 % (4); AGT 11.11 08:13 -44.6 % (3); Q 27.10 06:26 -34.1 % (7); UAI 08.11 01:20 -31.7 % (10); UAI 03.11 13:59 -20.7 % (10) |
| 0 | frz60-nogate-capnone-reoff | IRYS 23.10 15:18 -74.0 % (4); AGT 11.11 08:13 -44.6 % (3); Q 27.10 06:26 -34.1 % (7); UAI 08.11 01:20 -31.7 % (10); UAI 03.11 13:59 -20.7 % (10) |
| 250 | live-nogate-capnone-reoff | UAI 08.11 01:20 -29.4 % (10); UAI 05.11 02:40 -15.9 % (10); Q 27.10 06:28 -14.6 % (7); SIREN 16.10 08:09 -12.0 % (10); BULLA 27.10 06:21 -10.0 % (5) |
| 250 | live-gate0.33-capnone-reoff | PTB 22.10 08:35 -7.2 % (5); UAI 05.11 02:40 -6.9 % (4); Q 26.10 04:51 -4.0 % (4); PTB 22.10 08:28 -3.7 % (2); LYN 10.11 10:15 -3.6 % (4) |
| 250 | frz30-nogate-capnone-reoff | IRYS 23.10 15:18 -68.8 % (4); ZEREBRO 16.10 02:33 -51.3 % (3); AGT 11.11 08:13 -44.5 % (3); Q 27.10 06:26 -40.0 % (8); AIN 26.10 20:11 -33.8 % (8) |
| 250 | frz30-nogate-cap6-reoff | IRYS 23.10 15:18 -68.8 % (4); ZEREBRO 16.10 02:33 -51.3 % (3); AGT 11.11 08:13 -44.5 % (3); Q 27.10 06:26 -30.5 % (6); AIN 26.10 20:11 -25.7 % (6) |
| 250 | frz30-nogate-cap4-reoff | IRYS 23.10 15:18 -68.8 % (4); ZEREBRO 16.10 02:33 -51.3 % (3); AGT 11.11 08:13 -44.5 % (3); Q 27.10 06:20 -26.1 % (8); ESPORTS 03.11 04:57 -21.2 % (2) |
| 250 | frz30-nogate-cap2-reoff | IRYS 23.10 15:18 -36.0 % (2); ZEREBRO 16.10 02:33 -34.7 % (2); AGT 11.11 08:13 -29.8 % (2); ESPORTS 03.11 04:57 -21.2 % (2); AIN 05.11 23:34 -12.0 % (3) |
| 250 | frz30-nogate-capnone-reon | IRYS 23.10 15:18 -68.8 % (4); ZEREBRO 16.10 02:33 -51.3 % (3); Q 27.10 06:20 -50.2 % (13); AGT 11.11 08:13 -44.5 % (3); AIN 26.10 20:11 -33.8 % (8) |
| 250 | frz30-nogate-cap4-reon | IRYS 23.10 15:18 -68.8 % (4); ZEREBRO 16.10 02:33 -51.3 % (3); AGT 11.11 08:13 -44.5 % (3); ESPORTS 03.11 04:57 -21.2 % (2); AIN 26.10 20:11 -17.3 % (4) |
| 250 | frz30-nogate-cap2-reon | IRYS 23.10 15:18 -36.0 % (2); ZEREBRO 16.10 02:33 -34.7 % (2); AGT 11.11 08:13 -29.8 % (2); ESPORTS 03.11 04:57 -21.2 % (2); AIN 05.11 23:34 -12.0 % (3) |
| 250 | frz30-nogate-capnone-reoff-arm60m1k | ZEREBRO 16.10 02:33 -51.3 % (3); AGT 11.11 08:13 -44.5 % (3); TAG 25.10 08:42 -5.2 % (1); AIN 06.11 04:54 -3.2 % (5); BULLA 13.11 20:40 -2.4 % (5) |
| 250 | frz30-nogate-capnone-reoff-arm180m1k | ZEREBRO 16.10 02:33 -51.3 % (3); AGT 11.11 08:13 -44.5 % (3); BULLA 13.11 22:45 -8.3 % (4); IDOL 12.11 03:39 -8.1 % (6); TAG 25.10 08:42 -5.2 % (1) |
| 250 | frz30-nogate-capnone-reoff-arm360m1k | IRYS 23.10 15:18 -68.8 % (4); ZEREBRO 16.10 02:33 -51.3 % (3); AGT 11.11 08:13 -44.5 % (3); AIN 26.10 20:11 -33.8 % (8); ESPORTS 03.11 04:57 -21.2 % (2) |
| 250 | frz30-nogate-capnone-reoff-arm720m1k | IRYS 23.10 15:18 -68.8 % (4); ZEREBRO 16.10 02:33 -51.3 % (3); AGT 11.11 08:13 -44.5 % (3); AIN 26.10 20:11 -33.8 % (8); UAI 08.11 01:20 -28.8 % (10) |
| 250 | frz30-nogate-capnone-reoff-arm4320m1k | AGT 11.11 08:07 -213.5 % (10); IRYS 23.10 15:18 -68.8 % (4); ZEREBRO 16.10 02:33 -51.3 % (3); Q 27.10 06:26 -40.0 % (8); AIN 26.10 20:11 -33.8 % (8) |
| 250 | frz30-nogate-capnone-reoff-arm1440m2k | AIN 26.10 20:11 -33.8 % (8); UAI 08.11 01:20 -28.8 % (10); UAI 03.11 13:59 -21.6 % (8); AKE 31.10 06:41 -14.5 % (6); AGT 16.10 23:15 -11.6 % (5) |
| 250 | frz30-nogate-capnone-reoff-arm1440m3k | AIN 26.10 20:11 -33.8 % (8); UAI 08.11 01:20 -28.8 % (10); AKE 31.10 06:41 -14.5 % (6); AGT 16.10 23:15 -11.6 % (5); AIN 05.11 23:34 -11.0 % (4) |
| 250 | frz30-gate0.33-capnone-reoff | IRYS 23.10 15:18 -51.8 % (3); ESPORTS 03.11 04:57 -21.2 % (2); AIN 05.11 23:34 -12.0 % (3); UAI 05.11 02:40 -9.4 % (4); EPIC 16.10 17:24 -9.3 % (4) |
| 250 | frz30-gate0.33-cap4-reoff | IRYS 23.10 15:18 -51.8 % (3); ESPORTS 03.11 04:57 -21.2 % (2); AIN 05.11 23:34 -12.0 % (3); UAI 05.11 02:40 -9.4 % (4); EPIC 16.10 17:24 -9.3 % (4) |
| 250 | frz30-gate0.33-cap2-reoff | IRYS 23.10 15:18 -35.5 % (2); ESPORTS 03.11 04:57 -21.2 % (2); AIN 05.11 23:34 -12.0 % (3); INIT 28.10 11:02 -7.3 % (2); EPIC 16.10 17:24 -7.2 % (2) |
| 250 | frz10-nogate-capnone-reoff | IRYS 23.10 15:18 -68.8 % (4); ZEREBRO 16.10 02:33 -51.3 % (3); AGT 11.11 08:13 -44.5 % (3); Q 27.10 06:26 -40.0 % (8); AIN 26.10 20:11 -33.8 % (8) |
| 250 | frz60-nogate-capnone-reoff | IRYS 23.10 15:18 -68.8 % (4); ZEREBRO 16.10 02:33 -51.3 % (3); AGT 11.11 08:13 -44.5 % (3); Q 27.10 06:26 -40.0 % (8); AIN 26.10 20:11 -33.8 % (8) |
| 500 | live-nogate-capnone-reoff | UAI 08.11 01:20 -30.8 % (10); Q 27.10 06:28 -15.6 % (7); LIGHT 25.10 08:44 -13.7 % (4); UAI 05.11 02:40 -13.6 % (9); BULLA 27.10 06:21 -11.3 % (5) |
| 500 | live-gate0.33-capnone-reoff | PTB 22.10 08:35 -6.7 % (3); Q 18.10 10:37 -5.4 % (3); LIGHT 25.10 08:44 -5.1 % (1); UAI 05.11 02:40 -4.6 % (2); EVAA 07.11 13:37 -4.5 % (2) |
| 500 | frz30-nogate-capnone-reoff | IRYS 23.10 15:18 -52.6 % (3); AGT 11.11 08:12 -43.9 % (3); Q 27.10 06:28 -37.1 % (7); AKE 13.11 05:23 -34.7 % (7); AIN 26.10 20:11 -32.8 % (8) |
| 500 | frz30-nogate-cap6-reoff | IRYS 23.10 15:18 -52.6 % (3); AGT 11.11 08:12 -43.9 % (3); Q 27.10 06:28 -32.4 % (6); AKE 13.11 05:23 -30.0 % (6); AIN 26.10 20:11 -25.6 % (6) |
| 500 | frz30-nogate-cap4-reoff | IRYS 23.10 15:18 -52.6 % (3); AGT 11.11 08:12 -43.9 % (3); Q 27.10 06:20 -26.1 % (8); AKE 13.11 05:23 -20.3 % (4); AIN 26.10 20:11 -17.2 % (4) |
| 500 | frz30-nogate-cap2-reoff | IRYS 23.10 15:18 -35.9 % (2); AGT 11.11 08:12 -29.2 % (2); AIN 05.11 23:34 -11.0 % (4); ESPORTS 03.11 04:57 -10.4 % (1); AKE 13.11 05:23 -10.2 % (2) |
| 500 | frz30-nogate-capnone-reon | Q 27.10 06:20 -54.7 % (14); IRYS 23.10 15:18 -52.6 % (3); AGT 11.11 08:12 -43.9 % (3); AKE 13.11 05:23 -34.7 % (7); AIN 26.10 20:11 -32.8 % (8) |
| 500 | frz30-nogate-cap4-reon | IRYS 23.10 15:18 -52.6 % (3); AGT 11.11 08:12 -43.9 % (3); AKE 13.11 05:23 -20.3 % (4); AIN 26.10 20:11 -17.2 % (4); Q 27.10 06:20 -14.0 % (6) |
| 500 | frz30-nogate-cap2-reon | IRYS 23.10 15:18 -35.9 % (2); AGT 11.11 08:12 -29.2 % (2); AIN 05.11 23:34 -11.0 % (4); ESPORTS 03.11 04:57 -10.4 % (1); AKE 13.11 05:23 -10.2 % (2) |
| 500 | frz30-nogate-capnone-reoff-arm60m1k | AGT 11.11 08:12 -43.9 % (3); TAG 25.10 08:42 -5.2 % (1); AIN 06.11 04:54 -3.4 % (5); IDOL 02.11 11:04 -2.8 % (1); LYN 08.11 03:37 -1.9 % (1) |
| 500 | frz30-nogate-capnone-reoff-arm180m1k | AGT 11.11 08:12 -43.9 % (3); BULLA 13.11 22:45 -8.4 % (4); IDOL 12.11 03:39 -7.9 % (6); XNY 23.10 19:15 -5.2 % (2); TAG 25.10 08:42 -5.2 % (1) |
| 500 | frz30-nogate-capnone-reoff-arm360m1k | IRYS 23.10 15:18 -52.6 % (3); AGT 11.11 08:12 -43.9 % (3); AIN 26.10 20:11 -32.8 % (8); AGT 16.10 23:15 -14.7 % (6); ESPORTS 03.11 04:57 -10.4 % (1) |
| 500 | frz30-nogate-capnone-reoff-arm720m1k | IRYS 23.10 15:18 -52.6 % (3); AGT 11.11 08:12 -43.9 % (3); AIN 26.10 20:11 -32.8 % (8); UAI 08.11 01:20 -31.2 % (10); UAI 05.11 02:40 -19.0 % (9) |
| 500 | frz30-nogate-capnone-reoff-arm4320m1k | AGT 11.11 08:07 -209.8 % (10); IRYS 23.10 15:18 -52.6 % (3); Q 27.10 06:28 -37.1 % (7); AKE 13.11 05:23 -34.7 % (7); AIN 26.10 20:11 -32.8 % (8) |
| 500 | frz30-nogate-capnone-reoff-arm1440m2k | AIN 26.10 20:11 -32.8 % (8); UAI 08.11 01:20 -31.2 % (10); AGT 16.10 23:15 -14.7 % (6); UAI 03.11 13:59 -12.4 % (6); AKE 31.10 07:32 -12.1 % (4) |
| 500 | frz30-nogate-capnone-reoff-arm1440m3k | AIN 26.10 20:11 -32.8 % (8); UAI 08.11 01:20 -31.2 % (10); AGT 16.10 23:15 -14.7 % (6); AKE 31.10 07:32 -12.1 % (4); AIN 05.11 23:34 -10.0 % (5) |
| 500 | frz30-gate0.33-capnone-reoff | IRYS 23.10 15:18 -19.0 % (1); AGT 16.10 23:15 -12.2 % (5); AIN 05.11 23:34 -11.9 % (3); ESPORTS 03.11 04:57 -10.4 % (1); BULLA 13.11 22:45 -8.4 % (4) |
| 500 | frz30-gate0.33-cap4-reoff | IRYS 23.10 15:18 -19.0 % (1); AIN 05.11 23:34 -11.9 % (3); ESPORTS 03.11 04:57 -10.4 % (1); AGT 16.10 23:15 -9.9 % (4); BULLA 13.11 22:45 -8.4 % (4) |
| 500 | frz30-gate0.33-cap2-reoff | IRYS 23.10 15:18 -19.0 % (1); AIN 05.11 23:34 -11.9 % (3); ESPORTS 03.11 04:57 -10.4 % (1); INIT 28.10 11:02 -7.3 % (2); AKE 31.10 07:32 -6.2 % (2) |
| 500 | frz10-nogate-capnone-reoff | IRYS 23.10 15:18 -52.6 % (3); AGT 11.11 08:12 -43.9 % (3); Q 27.10 06:28 -37.1 % (7); AKE 13.11 05:23 -34.7 % (7); AIN 26.10 20:11 -32.8 % (8) |
| 500 | frz60-nogate-capnone-reoff | IRYS 23.10 15:18 -52.6 % (3); AGT 11.11 08:12 -43.9 % (3); Q 27.10 06:28 -37.1 % (7); AKE 13.11 05:23 -34.7 % (7); AIN 26.10 20:11 -32.8 % (8) |
| 750 | live-nogate-capnone-reoff | UAI 08.11 01:20 -25.9 % (8); Q 27.10 06:28 -17.1 % (7); UAI 05.11 02:40 -13.4 % (9); BULLA 27.10 06:21 -10.7 % (5); LIGHT 25.10 08:44 -7.2 % (3) |
| 750 | live-gate0.33-capnone-reoff | PTB 22.10 08:35 -5.9 % (5); Q 18.10 10:37 -5.9 % (4); UAI 05.11 02:40 -5.6 % (3); LIGHT 25.10 08:44 -5.1 % (1); EVAA 07.11 13:37 -4.3 % (2) |
| 750 | frz30-nogate-capnone-reoff | IRYS 23.10 15:18 -58.3 % (3); AGT 11.11 08:13 -44.5 % (3); Q 27.10 06:20 -41.8 % (10); AIN 26.10 20:11 -31.9 % (8); UAI 08.11 01:20 -26.1 % (8) |
| 750 | frz30-nogate-cap6-reoff | IRYS 23.10 15:18 -58.3 % (3); AGT 11.11 08:13 -44.5 % (3); Q 27.10 06:20 -31.9 % (9); AIN 26.10 20:11 -25.6 % (6); UAI 08.11 01:20 -19.9 % (6) |
| 750 | frz30-nogate-cap4-reoff | IRYS 23.10 15:18 -58.3 % (3); AGT 11.11 08:13 -44.5 % (3); AIN 26.10 20:11 -17.2 % (4); Q 27.10 06:20 -13.9 % (5); UAI 08.11 01:20 -13.4 % (4) |
| 750 | frz30-nogate-cap2-reoff | IRYS 23.10 15:18 -39.4 % (2); AGT 11.11 08:13 -29.8 % (2); AIN 05.11 23:34 -12.3 % (3); ESPORTS 03.11 04:57 -10.5 % (1); AIN 26.10 20:11 -8.7 % (2) |
| 750 | frz30-nogate-capnone-reon | IRYS 23.10 15:18 -58.3 % (3); Q 27.10 05:05 -54.6 % (19); AGT 11.11 08:13 -44.5 % (3); AIN 26.10 20:11 -31.9 % (8); UAI 08.11 01:20 -26.1 % (8) |
| 750 | frz30-nogate-cap4-reon | IRYS 23.10 15:18 -58.3 % (3); AGT 11.11 08:13 -44.5 % (3); AIN 26.10 20:11 -17.2 % (4); UAI 08.11 01:20 -13.4 % (4); IDOL 02.11 21:11 -13.3 % (14) |
| 750 | frz30-nogate-cap2-reon | IRYS 23.10 15:18 -39.4 % (2); AGT 11.11 08:13 -29.8 % (2); AIN 05.11 23:34 -12.3 % (3); ESPORTS 03.11 04:57 -10.5 % (1); AIN 26.10 20:11 -8.7 % (2) |
| 750 | frz30-nogate-capnone-reoff-arm60m1k | AGT 11.11 08:13 -44.5 % (3); TAG 25.10 08:42 -4.6 % (1); LYN 08.11 03:37 -3.8 % (2); AIN 06.11 04:54 -3.2 % (5); IDOL 02.11 11:04 -2.8 % (1) |
| 750 | frz30-nogate-capnone-reoff-arm180m1k | AGT 11.11 08:13 -44.5 % (3); IDOL 02.11 11:04 -10.5 % (7); BULLA 13.11 22:45 -8.5 % (4); IDOL 12.11 03:39 -8.3 % (5); LYN 08.11 03:37 -6.0 % (4) |
| 750 | frz30-nogate-capnone-reoff-arm360m1k | IRYS 23.10 15:18 -58.3 % (3); AGT 11.11 08:13 -44.5 % (3); AIN 26.10 20:11 -31.9 % (8); AGT 16.10 23:15 -12.5 % (5); IDOL 02.11 11:04 -10.5 % (7) |
| 750 | frz30-nogate-capnone-reoff-arm720m1k | IRYS 23.10 15:18 -58.3 % (3); AGT 11.11 08:13 -44.5 % (3); AIN 26.10 20:11 -31.9 % (8); UAI 08.11 01:20 -26.1 % (8); UAI 05.11 02:40 -18.8 % (9) |
| 750 | frz30-nogate-capnone-reoff-arm4320m1k | AGT 11.11 08:07 -212.2 % (10); IRYS 23.10 15:18 -58.3 % (3); Q 27.10 06:20 -41.8 % (10); AIN 26.10 20:11 -31.9 % (8); UAI 08.11 01:20 -26.1 % (8) |
| 750 | frz30-nogate-capnone-reoff-arm1440m2k | AIN 26.10 20:11 -31.9 % (8); UAI 08.11 01:20 -26.1 % (8); AKE 31.10 07:32 -12.7 % (4); AGT 16.10 23:15 -12.5 % (5); AIN 05.11 23:34 -12.3 % (3) |
| 750 | frz30-nogate-capnone-reoff-arm1440m3k | AIN 26.10 20:11 -31.9 % (8); UAI 08.11 01:20 -26.1 % (8); AKE 31.10 07:32 -12.7 % (4); AGT 16.10 23:15 -12.5 % (5); AIN 05.11 23:34 -12.3 % (3) |
| 750 | frz30-gate0.33-capnone-reoff | IRYS 23.10 15:18 -58.3 % (3); AGT 11.11 08:13 -44.5 % (3); AIN 05.11 23:34 -12.3 % (3); IDOL 02.11 11:04 -10.5 % (7); ESPORTS 03.11 04:57 -10.5 % (1) |
| 750 | frz30-gate0.33-cap4-reoff | IRYS 23.10 15:18 -58.3 % (3); AGT 11.11 08:13 -44.5 % (3); AIN 05.11 23:34 -12.3 % (3); ESPORTS 03.11 04:57 -10.5 % (1); AGT 16.10 23:15 -10.1 % (4) |
| 750 | frz30-gate0.33-cap2-reoff | IRYS 23.10 15:18 -39.4 % (2); AGT 11.11 08:13 -29.8 % (2); AIN 05.11 23:34 -12.3 % (3); ESPORTS 03.11 04:57 -10.5 % (1); INIT 28.10 11:02 -7.4 % (2) |
| 750 | frz10-nogate-capnone-reoff | IRYS 23.10 15:18 -58.3 % (3); AGT 11.11 08:13 -44.5 % (3); Q 27.10 06:20 -41.9 % (10); AIN 26.10 20:11 -31.9 % (8); UAI 08.11 01:20 -26.1 % (8) |
| 750 | frz60-nogate-capnone-reoff | IRYS 23.10 15:18 -58.3 % (3); AGT 11.11 08:13 -44.5 % (3); Q 27.10 06:20 -41.8 % (10); AIN 26.10 20:11 -31.9 % (8); UAI 08.11 01:20 -26.1 % (8) |

## E. per coin, by phase (0 / 250 / 500 / 750 ms) for the reference cells and the frozen base: largest drawdown % realised / marked, net %

| coin | E1 trades | dd live-nogate-capnone-reoff | mtm live-nogate-capnone-reoff | net live-nogate-capnone-reoff | dd live-gate0.33-capnone-reoff | mtm live-gate0.33-capnone-reoff | net live-gate0.33-capnone-reoff | dd frz30-nogate-capnone-reoff | mtm frz30-nogate-capnone-reoff | net frz30-nogate-capnone-reoff |
|---|---|---|---|---|---|---|---|---|---|---|
| AGT | 109 | 2.3 / 1.6 / 6.6 / 6.6 | 19.9 / 19.5 / 24.4 / 20.6 | 37.2 / 37.8 / 28.4 / 29.2 | 1.7 / 1.2 / 2.9 / 1.9 | 19.9 / 15.6 / 20.4 / 16.7 | 19.8 / 20.2 / 20.4 / 22.2 | 62.6 / 61.0 / 61.2 / 57.0 | 77.5 / 75.0 / 75.4 / 65.5 | -28.7 / -29.4 / -33.3 / -29.4 |
| AIN | 168 | 4.2 / 3.6 / 4.8 / 4.3 | 10.5 / 10.2 / 10.5 / 10.5 | 15.8 / 16.8 / 14.6 / 14.8 | 3.2 / 4.4 / 1.6 / 1.1 | 4.2 / 5.4 / 3.1 / 3.8 | 8.0 / 5.3 / 9.4 / 9.8 | 23.4 / 33.8 / 33.0 / 33.4 | 31.5 / 39.2 / 39.8 / 45.6 | -2.3 / -21.8 / -27.1 / -27.6 |
| AKE | 65 | 4.1 / 5.0 / 4.0 / 4.2 | 5.0 / 5.9 / 5.2 / 6.5 | 8.4 / 7.3 / 9.6 / 6.6 | 1.4 / 1.8 / 2.4 / 1.8 | 3.5 / 2.6 / 4.8 / 4.6 | 6.5 / 4.6 / 4.9 / 4.3 | 18.0 / 19.7 / 35.5 / 20.6 | 36.9 / 36.9 / 68.5 / 29.9 | -2.7 / -3.6 / -23.4 / -3.7 |
| ARIA | 90 | 2.8 / 1.1 / 4.4 / 1.2 | 4.7 / 3.3 / 8.9 / 2.3 | 2.2 / 3.2 / -0.8 / 5.2 | 3.1 / 1.5 / 5.0 / 1.5 | 5.0 / 3.7 / 9.4 / 2.5 | -0.7 / -0.6 / -3.7 / 2.0 | 1.3 / 10.5 / 8.1 / 10.6 | 6.9 / 13.1 / 14.6 / 12.9 | 20.8 / 14.3 / 17.8 / 14.3 |
| BTR | 66 | 4.0 / 1.7 / 3.1 / 2.5 | 5.8 / 4.9 / 6.3 / 5.7 | 1.4 / 7.0 / 2.8 / 4.7 | 2.5 / 1.1 / 2.8 / 2.5 | 5.8 / 4.3 / 5.7 / 5.8 | 4.5 / 5.8 / 2.2 / 4.9 | 2.6 / 2.1 / 7.5 / 2.0 | 7.6 / 5.8 / 15.0 / 5.7 | 11.2 / 18.1 / 10.3 / 16.2 |
| BULLA | 115 | 3.9 / 10.3 / 11.7 / 11.2 | 7.0 / 11.9 / 13.1 / 13.3 | 17.3 / 9.9 / 6.1 / 14.6 | 2.1 / 3.5 / 1.4 / 2.4 | 4.8 / 7.1 / 3.3 / 4.8 | 11.7 / 11.4 / 11.5 / 11.1 | 8.5 / 13.2 / 11.3 / 11.9 | 10.6 / 15.8 / 17.1 / 16.5 | 22.1 / 15.6 / 5.2 / 12.4 |
| CYBER | 34 | 0.7 / 0.7 / 0.3 / 0.6 | 1.0 / 1.2 / 1.0 / 0.7 | -0.1 / 0.5 / 0.0 / -0.0 | 0.7 / 0.6 / 0.4 / 0.4 | 1.0 / 0.9 / 0.9 / 0.6 | -0.2 / 0.6 / 0.0 / 0.1 | 1.5 / 1.8 / 4.8 / 4.5 | 3.1 / 4.1 / 5.7 / 5.2 | 0.8 / 2.1 / -3.3 / -2.3 |
| EVAA | 44 | 1.3 / 1.9 / 6.7 / 5.4 | 2.6 / 3.1 / 7.8 / 6.3 | 9.9 / 8.0 / 6.5 / 6.3 | 0.4 / 0.3 / 4.6 / 4.3 | 1.7 / 1.1 / 5.1 / 4.8 | 7.5 / 5.2 / 1.6 / 1.7 | 3.4 / 5.2 / 11.7 / 8.6 | 9.2 / 11.6 / 13.0 / 9.7 | 7.0 / 2.8 / 2.7 / 15.4 |
| IDOL | 359 | 5.6 / 5.7 / 3.6 / 3.2 | 6.6 / 6.7 / 4.7 / 4.5 | 0.9 / 1.9 / 7.3 / 6.0 | 4.0 / 3.5 / 3.2 / 1.6 | 4.4 / 4.7 / 4.7 / 3.0 | 3.9 / 6.9 / 8.2 / 8.0 | 12.6 / 26.2 / 12.1 / 21.1 | 20.3 / 31.6 / 16.2 / 25.6 | 12.1 / -13.5 / -3.5 / -4.9 |
| IRYS | 17 | 4.5 / 1.5 / 0.9 / 3.5 | 11.3 / 7.3 / 5.5 / 7.3 | -0.3 / 11.3 / 13.3 / 4.8 | 4.5 / 0.9 / 0.9 / 3.5 | 11.3 / 5.5 / 2.5 / 7.3 | -0.7 / 9.7 / 8.4 / 0.4 | 74.0 / 68.8 / 52.6 / 58.3 | 140.5 / 129.2 / 111.5 / 101.7 | -45.2 / -35.5 / -18.8 / -29.5 |
| LYN | 42 | 16.9 / 3.8 / 16.2 / 13.3 | 19.0 / 7.2 / 19.5 / 15.9 | -16.9 / -3.1 / -16.2 / -13.3 | 13.7 / 7.2 / 6.7 / 11.1 | 15.6 / 8.7 / 10.7 / 13.8 | -13.7 / -7.2 / -6.4 / -11.1 | 13.9 / 8.2 / 13.5 / 13.6 | 17.2 / 10.7 / 17.7 / 16.7 | -10.9 / 4.0 / -12.3 / -8.8 |
| PARTI | 47 | 1.0 / 1.1 / 1.6 / 0.8 | 2.0 / 2.3 / 2.5 / 2.0 | 8.1 / 7.5 / 7.1 / 7.8 | 0.6 / 0.9 / 0.8 / 0.2 | 2.0 / 2.3 / 2.5 / 2.0 | 4.9 / 5.4 / 5.4 / 6.0 | 7.0 / 6.0 / 4.3 / 7.9 | 11.7 / 10.8 / 9.6 / 14.7 | 3.6 / 4.9 / 7.5 / 7.6 |
| PTB | 38 | 15.4 / 15.8 / 14.2 / 13.3 | 21.8 / 22.5 / 25.6 / 24.0 | -10.9 / -15.5 / -9.9 / -8.3 | 13.6 / 15.7 / 13.1 / 14.0 | 17.3 / 17.0 / 15.6 / 16.7 | -12.8 / -14.1 / -11.2 / -11.2 | 10.1 / 9.6 / 12.4 / 12.2 | 17.2 / 15.8 / 21.0 / 20.9 | 3.1 / 3.4 / 15.0 / 17.3 |
| Q | 233 | 22.6 / 20.6 / 25.6 / 24.3 | 26.3 / 24.8 / 29.7 / 28.6 | -7.4 / 1.7 / -6.9 / -7.5 | 12.9 / 14.2 / 14.5 / 13.8 | 15.9 / 16.4 / 18.3 / 18.2 | 5.5 / 12.7 / 10.1 / 6.3 | 34.1 / 41.5 / 37.1 / 42.1 | 34.7 / 42.1 / 37.6 / 43.2 | 39.4 / 36.3 / 32.1 / 29.2 |
| SIREN | 57 | 12.2 / 12.7 / 11.7 / 7.6 | 13.4 / 13.7 / 13.1 / 8.4 | -9.3 / -10.1 / -6.1 / -2.9 | 0.7 / 2.1 / 0.7 / 0.6 | 1.9 / 2.9 / 1.6 / 2.1 | 0.9 / -1.0 / 2.4 / 1.2 | 5.6 / 5.2 / 4.4 / 3.3 | 13.0 / 13.3 / 12.6 / 8.0 | 11.6 / 11.8 / 13.1 / 15.5 |
| TA | 35 | 0.5 / 0.3 / 0.4 / 0.6 | 2.8 / 1.1 / 1.1 / 3.6 | 3.1 / 3.4 / 3.7 / 5.7 | 0.4 / 0.1 / 0.4 / 0.6 | 2.3 / 1.1 / 1.1 / 3.6 | 3.2 / 2.4 / 2.5 / 4.5 | 0.1 / 4.4 / 4.5 / 3.9 | 3.4 / 6.4 / 6.7 / 7.2 | 12.6 / 3.0 / 3.1 / 15.1 |
| THE | 39 | 0.6 / 0.5 / 0.8 / 0.6 | 1.0 / 1.5 / 4.3 / 4.3 | 3.0 / 1.1 / 7.4 / 10.0 | 0.6 / 0.5 / 0.5 / 0.6 | 1.0 / 1.4 / 4.3 / 4.3 | 2.6 / 0.9 / 7.4 / 9.7 | 0.3 / 3.4 / 3.5 / 0.0 | 3.6 / 4.0 / 4.3 / 4.3 | 5.9 / 2.0 / 12.0 / 17.2 |
| UAI | 83 | 53.6 / 55.3 / 56.6 / 42.5 | 57.5 / 57.5 / 58.7 / 45.4 | -51.2 / -54.8 / -54.4 / -35.5 | 6.6 / 6.9 / 5.0 / 5.6 | 8.9 / 9.2 / 6.8 / 7.6 | -1.2 / 0.4 / 1.1 / 2.1 | 83.1 / 83.6 / 70.8 / 55.5 | 87.5 / 85.8 / 72.7 / 58.7 | -79.1 / -80.7 / -65.6 / -50.4 |
| ZEREBRO | 1 | 0.0 / 0.0 / - / - | 1.2 / 2.3 / - / - | 1.7 / 15.7 / - / - | 0.0 / - / - / - | 1.2 / - / - / - | 1.7 / - / - / - | 0.0 / 51.3 / - / - | 1.6 / 79.5 / - / - | 4.8 / -51.3 / - / - |
