# TK-1125 vol-cut step 0 FIX: positions and windows at ONE moment (tables from the dumps, no engine; `volcut_onemoment.py`)

Phase 0 tables below; the headline table per class and centre gives the median [min - max] over the 4 phases. A label, no verdict.

## class i, centre hbest (cell 1000), phase 0: positions and windows at ONE moment (positions unjoined to a window: 0)

### hbest, class i, Oct: 372 positions, 1508 armed windows, 270 windows with >= 1 position, 1238 armed windows with no position; distinct coin-days 117 by the day of the entry, 117 by the day of the close (step 0 used the close; a coin-day may sit in two bins, so the bin rows can add to more)

**A. at the FIRST FILL** (a position by its own first fill; a window with a position by its first position's first fill; a window with no position has no fill moment)

| NATR at the first fill | positions | % of positions | windows with >= 1 position | % of those windows | coin-days | positions per coin-day: mean / max | top-3 coin-days: positions (% of the bin) |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.18, 0.25] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.25, 0.35] | 5 | 1.3 | 5 | 1.9 | 5 | 1.00 / 1 | 1 + 1 + 1 = 3 (60 %) |
| (0.35, 0.5] | 23 | 6.2 | 22 | 8.1 | 18 | 1.28 / 2 | 2 + 2 + 2 = 6 (26 %) |
| (0.5, 0.71] | 52 | 14.0 | 48 | 17.8 | 43 | 1.21 / 3 | 3 + 3 + 2 = 8 (15 %) |
| (0.71, 1] | 82 | 22.0 | 59 | 21.9 | 53 | 1.55 / 6 | 6 + 5 + 4 = 15 (18 %) |
| (1, 1.5] | 85 | 22.8 | 64 | 23.7 | 50 | 1.70 / 4 | 4 + 4 + 4 = 12 (14 %) |
| (1.5, 2] | 56 | 15.1 | 37 | 13.7 | 34 | 1.65 / 7 | 7 + 5 + 3 = 15 (27 %) |
| > 2 | 69 | 18.5 | 35 | 13.0 | 19 | 3.63 / 9 | 9 + 8 + 7 = 24 (35 %) |
| unknown | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| all | 372 | 100.0 | 270 | 100.0 | 117 | 3.18 | |
| armed windows with no position (no fill moment) | 0 | | 1238 | | | | |

**B. at ARMING** (a window by the NATR at its first armed second; a position by the arming NATR of its own window)

| NATR at arming | armed windows | % of armed windows | % of armed seconds | windows with >= 1 position | % of the bin's windows that give a position | positions in these windows | % of positions |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.18, 0.25] | 2 | 0.1 | 0.1 | 1 | 50.0 | 1 | 0.3 |
| (0.25, 0.35] | 76 | 5.0 | 3.6 | 5 | 6.6 | 5 | 1.3 |
| (0.35, 0.5] | 329 | 21.8 | 17.5 | 26 | 7.9 | 31 | 8.3 |
| (0.5, 0.71] | 437 | 29.0 | 26.6 | 53 | 12.1 | 74 | 19.9 |
| (0.71, 1] | 331 | 21.9 | 22.2 | 66 | 19.9 | 82 | 22.0 |
| (1, 1.5] | 194 | 12.9 | 14.7 | 53 | 27.3 | 71 | 19.1 |
| (1.5, 2] | 76 | 5.0 | 7.8 | 33 | 43.4 | 50 | 13.4 |
| > 2 | 63 | 4.2 | 7.5 | 33 | 52.4 | 58 | 15.6 |
| unknown | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |

### hbest, class i, Nov: 312 positions, 1633 armed windows, 249 windows with >= 1 position, 1384 armed windows with no position; distinct coin-days 117 by the day of the entry, 117 by the day of the close (step 0 used the close; a coin-day may sit in two bins, so the bin rows can add to more)

**A. at the FIRST FILL** (a position by its own first fill; a window with a position by its first position's first fill; a window with no position has no fill moment)

| NATR at the first fill | positions | % of positions | windows with >= 1 position | % of those windows | coin-days | positions per coin-day: mean / max | top-3 coin-days: positions (% of the bin) |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.18, 0.25] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.25, 0.35] | 4 | 1.3 | 4 | 1.6 | 4 | 1.00 / 1 | 1 + 1 + 1 = 3 (75 %) |
| (0.35, 0.5] | 31 | 9.9 | 31 | 12.4 | 26 | 1.19 / 3 | 3 + 2 + 2 = 7 (23 %) |
| (0.5, 0.71] | 56 | 17.9 | 49 | 19.7 | 44 | 1.27 / 4 | 4 + 3 + 3 = 10 (18 %) |
| (0.71, 1] | 74 | 23.7 | 62 | 24.9 | 54 | 1.37 / 4 | 4 + 3 + 3 = 10 (14 %) |
| (1, 1.5] | 74 | 23.7 | 54 | 21.7 | 42 | 1.76 / 7 | 7 + 4 + 3 = 14 (19 %) |
| (1.5, 2] | 41 | 13.1 | 30 | 12.0 | 24 | 1.71 / 4 | 4 + 3 + 3 = 10 (24 %) |
| > 2 | 32 | 10.3 | 19 | 7.6 | 16 | 2.00 / 7 | 7 + 5 + 3 = 15 (47 %) |
| unknown | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| all | 312 | 100.0 | 249 | 100.0 | 117 | 2.67 | |
| armed windows with no position (no fill moment) | 0 | | 1384 | | | | |

**B. at ARMING** (a window by the NATR at its first armed second; a position by the arming NATR of its own window)

| NATR at arming | armed windows | % of armed windows | % of armed seconds | windows with >= 1 position | % of the bin's windows that give a position | positions in these windows | % of positions |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.18, 0.25] | 1 | 0.1 | 0.1 | 1 | 100.0 | 1 | 0.3 |
| (0.25, 0.35] | 96 | 5.9 | 4.7 | 5 | 5.2 | 5 | 1.6 |
| (0.35, 0.5] | 398 | 24.4 | 23.3 | 38 | 9.5 | 45 | 14.4 |
| (0.5, 0.71] | 460 | 28.2 | 26.7 | 49 | 10.7 | 56 | 17.9 |
| (0.71, 1] | 340 | 20.8 | 22.3 | 63 | 18.5 | 76 | 24.4 |
| (1, 1.5] | 192 | 11.8 | 12.8 | 46 | 24.0 | 65 | 20.8 |
| (1.5, 2] | 90 | 5.5 | 6.2 | 23 | 25.6 | 30 | 9.6 |
| > 2 | 56 | 3.4 | 4.0 | 24 | 42.9 | 34 | 10.9 |
| unknown | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |

### hbest, class i, Dec 1-18: 187 positions, 1019 armed windows, 152 windows with >= 1 position, 867 armed windows with no position; distinct coin-days 86 by the day of the entry, 86 by the day of the close (step 0 used the close; a coin-day may sit in two bins, so the bin rows can add to more)

**A. at the FIRST FILL** (a position by its own first fill; a window with a position by its first position's first fill; a window with no position has no fill moment)

| NATR at the first fill | positions | % of positions | windows with >= 1 position | % of those windows | coin-days | positions per coin-day: mean / max | top-3 coin-days: positions (% of the bin) |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.18, 0.25] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.25, 0.35] | 1 | 0.5 | 1 | 0.7 | 1 | 1.00 / 1 | 1 = 1 (100 %) |
| (0.35, 0.5] | 14 | 7.5 | 13 | 8.6 | 11 | 1.27 / 3 | 3 + 2 + 1 = 6 (43 %) |
| (0.5, 0.71] | 39 | 20.9 | 32 | 21.1 | 31 | 1.26 / 2 | 2 + 2 + 2 = 6 (15 %) |
| (0.71, 1] | 33 | 17.6 | 31 | 20.4 | 28 | 1.18 / 3 | 3 + 2 + 2 = 7 (21 %) |
| (1, 1.5] | 47 | 25.1 | 35 | 23.0 | 28 | 1.68 / 6 | 6 + 4 + 3 = 13 (28 %) |
| (1.5, 2] | 27 | 14.4 | 21 | 13.8 | 18 | 1.50 / 6 | 6 + 3 + 3 = 12 (44 %) |
| > 2 | 26 | 13.9 | 19 | 12.5 | 14 | 1.86 / 4 | 4 + 3 + 3 = 10 (38 %) |
| unknown | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| all | 187 | 100.0 | 152 | 100.0 | 86 | 2.17 | |
| armed windows with no position (no fill moment) | 0 | | 867 | | | | |

**B. at ARMING** (a window by the NATR at its first armed second; a position by the arming NATR of its own window)

| NATR at arming | armed windows | % of armed windows | % of armed seconds | windows with >= 1 position | % of the bin's windows that give a position | positions in these windows | % of positions |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.18, 0.25] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.25, 0.35] | 26 | 2.6 | 2.0 | 1 | 3.8 | 1 | 0.5 |
| (0.35, 0.5] | 154 | 15.1 | 13.9 | 14 | 9.1 | 19 | 10.2 |
| (0.5, 0.71] | 294 | 28.9 | 29.0 | 37 | 12.6 | 42 | 22.5 |
| (0.71, 1] | 244 | 23.9 | 23.9 | 30 | 12.3 | 35 | 18.7 |
| (1, 1.5] | 172 | 16.9 | 18.2 | 34 | 19.8 | 45 | 24.1 |
| (1.5, 2] | 82 | 8.0 | 8.1 | 19 | 23.2 | 22 | 11.8 |
| > 2 | 47 | 4.6 | 4.8 | 17 | 36.2 | 23 | 12.3 |
| unknown | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |

## class i, centre hr7 (cell 2000), phase 0: positions and windows at ONE moment (positions unjoined to a window: 0)

### hr7, class i, Oct: 343 positions, 1509 armed windows, 255 windows with >= 1 position, 1254 armed windows with no position; distinct coin-days 115 by the day of the entry, 116 by the day of the close (step 0 used the close; a coin-day may sit in two bins, so the bin rows can add to more)

**A. at the FIRST FILL** (a position by its own first fill; a window with a position by its first position's first fill; a window with no position has no fill moment)

| NATR at the first fill | positions | % of positions | windows with >= 1 position | % of those windows | coin-days | positions per coin-day: mean / max | top-3 coin-days: positions (% of the bin) |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.18, 0.25] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.25, 0.35] | 5 | 1.5 | 5 | 2.0 | 5 | 1.00 / 1 | 1 + 1 + 1 = 3 (60 %) |
| (0.35, 0.5] | 20 | 5.8 | 19 | 7.5 | 15 | 1.33 / 2 | 2 + 2 + 2 = 6 (30 %) |
| (0.5, 0.71] | 55 | 16.0 | 50 | 19.6 | 44 | 1.25 / 3 | 3 + 3 + 2 = 8 (15 %) |
| (0.71, 1] | 78 | 22.7 | 56 | 22.0 | 51 | 1.53 / 6 | 6 + 4 + 4 = 14 (18 %) |
| (1, 1.5] | 74 | 21.6 | 58 | 22.7 | 43 | 1.72 / 5 | 5 + 4 + 4 = 13 (18 %) |
| (1.5, 2] | 49 | 14.3 | 31 | 12.2 | 32 | 1.53 / 5 | 5 + 5 + 3 = 13 (27 %) |
| > 2 | 62 | 18.1 | 36 | 14.1 | 19 | 3.26 / 8 | 8 + 6 + 6 = 20 (32 %) |
| unknown | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| all | 343 | 100.0 | 255 | 100.0 | 115 | 2.98 | |
| armed windows with no position (no fill moment) | 0 | | 1254 | | | | |

**B. at ARMING** (a window by the NATR at its first armed second; a position by the arming NATR of its own window)

| NATR at arming | armed windows | % of armed windows | % of armed seconds | windows with >= 1 position | % of the bin's windows that give a position | positions in these windows | % of positions |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.18, 0.25] | 2 | 0.1 | 0.1 | 1 | 50.0 | 1 | 0.3 |
| (0.25, 0.35] | 76 | 5.0 | 3.5 | 5 | 6.6 | 5 | 1.5 |
| (0.35, 0.5] | 330 | 21.9 | 17.5 | 25 | 7.6 | 30 | 8.7 |
| (0.5, 0.71] | 437 | 29.0 | 26.4 | 51 | 11.7 | 70 | 20.4 |
| (0.71, 1] | 331 | 21.9 | 22.4 | 65 | 19.6 | 82 | 23.9 |
| (1, 1.5] | 194 | 12.9 | 14.8 | 46 | 23.7 | 58 | 16.9 |
| (1.5, 2] | 76 | 5.0 | 7.8 | 30 | 39.5 | 45 | 13.1 |
| > 2 | 63 | 4.2 | 7.5 | 32 | 50.8 | 52 | 15.2 |
| unknown | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |

### hr7, class i, Nov: 291 positions, 1633 armed windows, 240 windows with >= 1 position, 1393 armed windows with no position; distinct coin-days 114 by the day of the entry, 115 by the day of the close (step 0 used the close; a coin-day may sit in two bins, so the bin rows can add to more)

**A. at the FIRST FILL** (a position by its own first fill; a window with a position by its first position's first fill; a window with no position has no fill moment)

| NATR at the first fill | positions | % of positions | windows with >= 1 position | % of those windows | coin-days | positions per coin-day: mean / max | top-3 coin-days: positions (% of the bin) |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.18, 0.25] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.25, 0.35] | 4 | 1.4 | 4 | 1.7 | 4 | 1.00 / 1 | 1 + 1 + 1 = 3 (75 %) |
| (0.35, 0.5] | 29 | 10.0 | 29 | 12.1 | 24 | 1.21 / 3 | 3 + 2 + 2 = 7 (24 %) |
| (0.5, 0.71] | 48 | 16.5 | 45 | 18.8 | 42 | 1.14 / 2 | 2 + 2 + 2 = 6 (12 %) |
| (0.71, 1] | 71 | 24.4 | 63 | 26.2 | 53 | 1.34 / 4 | 4 + 3 + 3 = 10 (14 %) |
| (1, 1.5] | 68 | 23.4 | 50 | 20.8 | 39 | 1.74 / 4 | 4 + 4 + 3 = 11 (16 %) |
| (1.5, 2] | 38 | 13.1 | 29 | 12.1 | 23 | 1.65 / 5 | 5 + 3 + 3 = 11 (29 %) |
| > 2 | 33 | 11.3 | 20 | 8.3 | 15 | 2.20 / 7 | 7 + 6 + 5 = 18 (55 %) |
| unknown | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| all | 291 | 100.0 | 240 | 100.0 | 114 | 2.55 | |
| armed windows with no position (no fill moment) | 0 | | 1393 | | | | |

**B. at ARMING** (a window by the NATR at its first armed second; a position by the arming NATR of its own window)

| NATR at arming | armed windows | % of armed windows | % of armed seconds | windows with >= 1 position | % of the bin's windows that give a position | positions in these windows | % of positions |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.18, 0.25] | 1 | 0.1 | 0.1 | 1 | 100.0 | 1 | 0.3 |
| (0.25, 0.35] | 95 | 5.8 | 4.6 | 4 | 4.2 | 4 | 1.4 |
| (0.35, 0.5] | 402 | 24.6 | 23.4 | 36 | 9.0 | 39 | 13.4 |
| (0.5, 0.71] | 456 | 27.9 | 26.4 | 47 | 10.3 | 53 | 18.2 |
| (0.71, 1] | 341 | 20.9 | 22.5 | 62 | 18.2 | 72 | 24.7 |
| (1, 1.5] | 191 | 11.7 | 12.7 | 44 | 23.0 | 59 | 20.3 |
| (1.5, 2] | 92 | 5.6 | 6.3 | 24 | 26.1 | 32 | 11.0 |
| > 2 | 55 | 3.4 | 3.9 | 22 | 40.0 | 31 | 10.7 |
| unknown | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |

### hr7, class i, Dec 1-18: 178 positions, 1020 armed windows, 147 windows with >= 1 position, 873 armed windows with no position; distinct coin-days 85 by the day of the entry, 85 by the day of the close (step 0 used the close; a coin-day may sit in two bins, so the bin rows can add to more)

**A. at the FIRST FILL** (a position by its own first fill; a window with a position by its first position's first fill; a window with no position has no fill moment)

| NATR at the first fill | positions | % of positions | windows with >= 1 position | % of those windows | coin-days | positions per coin-day: mean / max | top-3 coin-days: positions (% of the bin) |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.18, 0.25] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.25, 0.35] | 1 | 0.6 | 1 | 0.7 | 1 | 1.00 / 1 | 1 = 1 (100 %) |
| (0.35, 0.5] | 15 | 8.4 | 14 | 9.5 | 12 | 1.25 / 3 | 3 + 2 + 1 = 6 (40 %) |
| (0.5, 0.71] | 36 | 20.2 | 29 | 19.7 | 28 | 1.29 / 2 | 2 + 2 + 2 = 6 (17 %) |
| (0.71, 1] | 32 | 18.0 | 28 | 19.0 | 27 | 1.19 / 2 | 2 + 2 + 2 = 6 (19 %) |
| (1, 1.5] | 46 | 25.8 | 36 | 24.5 | 28 | 1.64 / 6 | 6 + 4 + 2 = 12 (26 %) |
| (1.5, 2] | 26 | 14.6 | 22 | 15.0 | 18 | 1.44 / 4 | 4 + 3 + 2 = 9 (35 %) |
| > 2 | 22 | 12.4 | 17 | 11.6 | 12 | 1.83 / 3 | 3 + 3 + 3 = 9 (41 %) |
| unknown | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| all | 178 | 100.0 | 147 | 100.0 | 85 | 2.09 | |
| armed windows with no position (no fill moment) | 0 | | 873 | | | | |

**B. at ARMING** (a window by the NATR at its first armed second; a position by the arming NATR of its own window)

| NATR at arming | armed windows | % of armed windows | % of armed seconds | windows with >= 1 position | % of the bin's windows that give a position | positions in these windows | % of positions |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.18, 0.25] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.25, 0.35] | 26 | 2.5 | 2.0 | 1 | 3.8 | 1 | 0.6 |
| (0.35, 0.5] | 156 | 15.3 | 14.2 | 14 | 9.0 | 19 | 10.7 |
| (0.5, 0.71] | 292 | 28.6 | 28.7 | 34 | 11.6 | 41 | 23.0 |
| (0.71, 1] | 245 | 24.0 | 24.0 | 28 | 11.4 | 32 | 18.0 |
| (1, 1.5] | 172 | 16.9 | 18.2 | 35 | 20.3 | 44 | 24.7 |
| (1.5, 2] | 82 | 8.0 | 8.0 | 18 | 22.0 | 20 | 11.2 |
| > 2 | 47 | 4.6 | 4.8 | 17 | 36.2 | 21 | 11.8 |
| unknown | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |

## class i, centre ctrl1 (cell 3000), phase 0: positions and windows at ONE moment (positions unjoined to a window: 0)

### ctrl1, class i, Oct: 647 positions, 1503 armed windows, 414 windows with >= 1 position, 1089 armed windows with no position; distinct coin-days 148 by the day of the entry, 149 by the day of the close (step 0 used the close; a coin-day may sit in two bins, so the bin rows can add to more)

**A. at the FIRST FILL** (a position by its own first fill; a window with a position by its first position's first fill; a window with no position has no fill moment)

| NATR at the first fill | positions | % of positions | windows with >= 1 position | % of those windows | coin-days | positions per coin-day: mean / max | top-3 coin-days: positions (% of the bin) |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.18, 0.25] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.25, 0.35] | 15 | 2.3 | 12 | 2.9 | 12 | 1.25 / 3 | 3 + 2 + 1 = 6 (40 %) |
| (0.35, 0.5] | 84 | 13.0 | 66 | 15.9 | 49 | 1.71 / 9 | 9 + 8 + 4 = 21 (25 %) |
| (0.5, 0.71] | 186 | 28.7 | 124 | 30.0 | 78 | 2.38 / 24 | 24 + 8 + 7 = 39 (21 %) |
| (0.71, 1] | 132 | 20.4 | 85 | 20.5 | 67 | 1.97 / 8 | 8 + 8 + 6 = 22 (17 %) |
| (1, 1.5] | 112 | 17.3 | 68 | 16.4 | 48 | 2.33 / 16 | 16 + 9 + 5 = 30 (27 %) |
| (1.5, 2] | 62 | 9.6 | 32 | 7.7 | 25 | 2.48 / 8 | 8 + 5 + 4 = 17 (27 %) |
| > 2 | 56 | 8.7 | 27 | 6.5 | 18 | 3.11 / 9 | 9 + 7 + 6 = 22 (39 %) |
| unknown | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| all | 647 | 100.0 | 414 | 100.0 | 148 | 4.37 | |
| armed windows with no position (no fill moment) | 0 | | 1089 | | | | |

**B. at ARMING** (a window by the NATR at its first armed second; a position by the arming NATR of its own window)

| NATR at arming | armed windows | % of armed windows | % of armed seconds | windows with >= 1 position | % of the bin's windows that give a position | positions in these windows | % of positions |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.18, 0.25] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.25, 0.35] | 65 | 4.3 | 2.3 | 10 | 15.4 | 10 | 1.5 |
| (0.35, 0.5] | 321 | 21.4 | 15.7 | 68 | 21.2 | 97 | 15.0 |
| (0.5, 0.71] | 443 | 29.5 | 26.6 | 117 | 26.4 | 180 | 27.8 |
| (0.71, 1] | 338 | 22.5 | 24.3 | 93 | 27.5 | 139 | 21.5 |
| (1, 1.5] | 197 | 13.1 | 16.0 | 62 | 31.5 | 101 | 15.6 |
| (1.5, 2] | 77 | 5.1 | 8.0 | 35 | 45.5 | 58 | 9.0 |
| > 2 | 62 | 4.1 | 7.2 | 29 | 46.8 | 62 | 9.6 |
| unknown | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |

### ctrl1, class i, Nov: 733 positions, 1621 armed windows, 450 windows with >= 1 position, 1171 armed windows with no position; distinct coin-days 169 by the day of the entry, 169 by the day of the close (step 0 used the close; a coin-day may sit in two bins, so the bin rows can add to more)

**A. at the FIRST FILL** (a position by its own first fill; a window with a position by its first position's first fill; a window with no position has no fill moment)

| NATR at the first fill | positions | % of positions | windows with >= 1 position | % of those windows | coin-days | positions per coin-day: mean / max | top-3 coin-days: positions (% of the bin) |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.18, 0.25] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.25, 0.35] | 27 | 3.7 | 19 | 4.2 | 20 | 1.35 / 4 | 4 + 2 + 2 = 8 (30 %) |
| (0.35, 0.5] | 125 | 17.1 | 93 | 20.7 | 74 | 1.69 / 7 | 7 + 6 + 6 = 19 (15 %) |
| (0.5, 0.71] | 214 | 29.2 | 120 | 26.7 | 79 | 2.71 / 24 | 24 + 11 + 10 = 45 (21 %) |
| (0.71, 1] | 187 | 25.5 | 109 | 24.2 | 77 | 2.43 / 12 | 12 + 9 + 8 = 29 (16 %) |
| (1, 1.5] | 104 | 14.2 | 66 | 14.7 | 48 | 2.17 / 13 | 13 + 8 + 6 = 27 (26 %) |
| (1.5, 2] | 45 | 6.1 | 25 | 5.6 | 21 | 2.14 / 7 | 7 + 5 + 4 = 16 (36 %) |
| > 2 | 31 | 4.2 | 18 | 4.0 | 12 | 2.58 / 6 | 6 + 6 + 3 = 15 (48 %) |
| unknown | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| all | 733 | 100.0 | 450 | 100.0 | 169 | 4.34 | |
| armed windows with no position (no fill moment) | 0 | | 1171 | | | | |

**B. at ARMING** (a window by the NATR at its first armed second; a position by the arming NATR of its own window)

| NATR at arming | armed windows | % of armed windows | % of armed seconds | windows with >= 1 position | % of the bin's windows that give a position | positions in these windows | % of positions |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.18, 0.25] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.25, 0.35] | 73 | 4.5 | 2.3 | 14 | 19.2 | 23 | 3.1 |
| (0.35, 0.5] | 386 | 23.8 | 19.3 | 82 | 21.2 | 123 | 16.8 |
| (0.5, 0.71] | 477 | 29.4 | 27.9 | 122 | 25.6 | 200 | 27.3 |
| (0.71, 1] | 347 | 21.4 | 24.7 | 120 | 34.6 | 191 | 26.1 |
| (1, 1.5] | 192 | 11.8 | 14.4 | 65 | 33.9 | 119 | 16.2 |
| (1.5, 2] | 92 | 5.7 | 7.3 | 25 | 27.2 | 36 | 4.9 |
| > 2 | 54 | 3.3 | 4.1 | 22 | 40.7 | 41 | 5.6 |
| unknown | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |

### ctrl1, class i, Dec 1-18: 371 positions, 1020 armed windows, 269 windows with >= 1 position, 751 armed windows with no position; distinct coin-days 105 by the day of the entry, 106 by the day of the close (step 0 used the close; a coin-day may sit in two bins, so the bin rows can add to more)

**A. at the FIRST FILL** (a position by its own first fill; a window with a position by its first position's first fill; a window with no position has no fill moment)

| NATR at the first fill | positions | % of positions | windows with >= 1 position | % of those windows | coin-days | positions per coin-day: mean / max | top-3 coin-days: positions (% of the bin) |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.18, 0.25] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.25, 0.35] | 5 | 1.3 | 4 | 1.5 | 5 | 1.00 / 1 | 1 + 1 + 1 = 3 (60 %) |
| (0.35, 0.5] | 43 | 11.6 | 39 | 14.5 | 31 | 1.39 / 5 | 5 + 3 + 3 = 11 (26 %) |
| (0.5, 0.71] | 103 | 27.8 | 73 | 27.1 | 50 | 2.06 / 9 | 9 + 7 + 7 = 23 (22 %) |
| (0.71, 1] | 92 | 24.8 | 66 | 24.5 | 53 | 1.74 / 6 | 6 + 5 + 4 = 15 (16 %) |
| (1, 1.5] | 73 | 19.7 | 48 | 17.8 | 38 | 1.92 / 6 | 6 + 5 + 5 = 16 (22 %) |
| (1.5, 2] | 26 | 7.0 | 18 | 6.7 | 15 | 1.73 / 8 | 8 + 5 + 1 = 14 (54 %) |
| > 2 | 29 | 7.8 | 21 | 7.8 | 11 | 2.64 / 4 | 4 + 4 + 3 = 11 (38 %) |
| unknown | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| all | 371 | 100.0 | 269 | 100.0 | 105 | 3.53 | |
| armed windows with no position (no fill moment) | 0 | | 751 | | | | |

**B. at ARMING** (a window by the NATR at its first armed second; a position by the arming NATR of its own window)

| NATR at arming | armed windows | % of armed windows | % of armed seconds | windows with >= 1 position | % of the bin's windows that give a position | positions in these windows | % of positions |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.18, 0.25] | 1 | 0.1 | 0.0 | 0 | 0.0 | 0 | 0.0 |
| (0.25, 0.35] | 21 | 2.1 | 0.9 | 1 | 4.8 | 1 | 0.3 |
| (0.35, 0.5] | 143 | 14.0 | 11.0 | 31 | 21.7 | 39 | 10.5 |
| (0.5, 0.71] | 302 | 29.6 | 27.5 | 80 | 26.5 | 114 | 30.7 |
| (0.71, 1] | 251 | 24.6 | 26.4 | 65 | 25.9 | 81 | 21.8 |
| (1, 1.5] | 172 | 16.9 | 19.6 | 48 | 27.9 | 76 | 20.5 |
| (1.5, 2] | 87 | 8.5 | 9.6 | 23 | 26.4 | 31 | 8.4 |
| > 2 | 43 | 4.2 | 5.0 | 21 | 48.8 | 29 | 7.8 |
| unknown | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |

## class open, centre hbest (cell 1000), phase 0: positions and windows at ONE moment (positions unjoined to a window: 0)

### hbest, class open, Oct: 590 positions, 3275 armed windows, 449 windows with >= 1 position, 2826 armed windows with no position; distinct coin-days 192 by the day of the entry, 193 by the day of the close (step 0 used the close; a coin-day may sit in two bins, so the bin rows can add to more)

**A. at the FIRST FILL** (a position by its own first fill; a window with a position by its first position's first fill; a window with no position has no fill moment)

| NATR at the first fill | positions | % of positions | windows with >= 1 position | % of those windows | coin-days | positions per coin-day: mean / max | top-3 coin-days: positions (% of the bin) |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.18, 0.25] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.25, 0.35] | 7 | 1.2 | 7 | 1.6 | 7 | 1.00 / 1 | 1 + 1 + 1 = 3 (43 %) |
| (0.35, 0.5] | 40 | 6.8 | 38 | 8.5 | 33 | 1.21 / 2 | 2 + 2 + 2 = 6 (15 %) |
| (0.5, 0.71] | 98 | 16.6 | 91 | 20.3 | 77 | 1.27 / 3 | 3 + 3 + 3 = 9 (9 %) |
| (0.71, 1] | 140 | 23.7 | 112 | 24.9 | 92 | 1.52 / 6 | 6 + 5 + 4 = 15 (11 %) |
| (1, 1.5] | 131 | 22.2 | 96 | 21.4 | 74 | 1.77 / 5 | 5 + 4 + 4 = 13 (10 %) |
| (1.5, 2] | 73 | 12.4 | 51 | 11.4 | 49 | 1.49 / 7 | 7 + 5 + 3 = 15 (21 %) |
| > 2 | 101 | 17.1 | 54 | 12.0 | 28 | 3.61 / 11 | 11 + 10 + 9 = 30 (30 %) |
| unknown | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| all | 590 | 100.0 | 449 | 100.0 | 192 | 3.07 | |
| armed windows with no position (no fill moment) | 0 | | 2826 | | | | |

**B. at ARMING** (a window by the NATR at its first armed second; a position by the arming NATR of its own window)

| NATR at arming | armed windows | % of armed windows | % of armed seconds | windows with >= 1 position | % of the bin's windows that give a position | positions in these windows | % of positions |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.18, 0.25] | 9 | 0.3 | 0.1 | 1 | 11.1 | 1 | 0.2 |
| (0.25, 0.35] | 265 | 8.1 | 5.1 | 8 | 3.0 | 8 | 1.4 |
| (0.35, 0.5] | 864 | 26.4 | 21.3 | 45 | 5.2 | 51 | 8.6 |
| (0.5, 0.71] | 940 | 28.7 | 28.0 | 100 | 10.6 | 128 | 21.7 |
| (0.71, 1] | 621 | 19.0 | 20.6 | 110 | 17.7 | 133 | 22.5 |
| (1, 1.5] | 352 | 10.7 | 13.3 | 86 | 24.4 | 113 | 19.2 |
| (1.5, 2] | 127 | 3.9 | 6.2 | 51 | 40.2 | 73 | 12.4 |
| > 2 | 97 | 3.0 | 5.4 | 48 | 49.5 | 83 | 14.1 |
| unknown | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |

### hbest, class open, Nov: 534 positions, 3411 armed windows, 427 windows with >= 1 position, 2984 armed windows with no position; distinct coin-days 182 by the day of the entry, 182 by the day of the close (step 0 used the close; a coin-day may sit in two bins, so the bin rows can add to more)

**A. at the FIRST FILL** (a position by its own first fill; a window with a position by its first position's first fill; a window with no position has no fill moment)

| NATR at the first fill | positions | % of positions | windows with >= 1 position | % of those windows | coin-days | positions per coin-day: mean / max | top-3 coin-days: positions (% of the bin) |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.18, 0.25] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.25, 0.35] | 6 | 1.1 | 6 | 1.4 | 6 | 1.00 / 1 | 1 + 1 + 1 = 3 (50 %) |
| (0.35, 0.5] | 45 | 8.4 | 44 | 10.3 | 37 | 1.22 / 3 | 3 + 2 + 2 = 7 (16 %) |
| (0.5, 0.71] | 103 | 19.3 | 94 | 22.0 | 78 | 1.32 / 4 | 4 + 4 + 3 = 11 (11 %) |
| (0.71, 1] | 124 | 23.2 | 106 | 24.8 | 84 | 1.48 / 5 | 5 + 4 + 4 = 13 (10 %) |
| (1, 1.5] | 130 | 24.3 | 91 | 21.3 | 67 | 1.94 / 7 | 7 + 6 + 6 = 19 (15 %) |
| (1.5, 2] | 73 | 13.7 | 52 | 12.2 | 37 | 1.97 / 6 | 6 + 5 + 4 = 15 (21 %) |
| > 2 | 53 | 9.9 | 34 | 8.0 | 25 | 2.12 / 7 | 7 + 7 + 5 = 19 (36 %) |
| unknown | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| all | 534 | 100.0 | 427 | 100.0 | 182 | 2.93 | |
| armed windows with no position (no fill moment) | 0 | | 2984 | | | | |

**B. at ARMING** (a window by the NATR at its first armed second; a position by the arming NATR of its own window)

| NATR at arming | armed windows | % of armed windows | % of armed seconds | windows with >= 1 position | % of the bin's windows that give a position | positions in these windows | % of positions |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.18, 0.25] | 10 | 0.3 | 0.1 | 1 | 10.0 | 1 | 0.2 |
| (0.25, 0.35] | 259 | 7.6 | 5.0 | 6 | 2.3 | 8 | 1.5 |
| (0.35, 0.5] | 933 | 27.4 | 24.8 | 60 | 6.4 | 71 | 13.3 |
| (0.5, 0.71] | 949 | 27.8 | 27.3 | 92 | 9.7 | 101 | 18.9 |
| (0.71, 1] | 647 | 19.0 | 20.9 | 101 | 15.6 | 123 | 23.0 |
| (1, 1.5] | 368 | 10.8 | 13.0 | 83 | 22.6 | 117 | 21.9 |
| (1.5, 2] | 149 | 4.4 | 5.4 | 46 | 30.9 | 60 | 11.2 |
| > 2 | 96 | 2.8 | 3.5 | 38 | 39.6 | 53 | 9.9 |
| unknown | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |

### hbest, class open, Dec 1-18: 281 positions, 2038 armed windows, 234 windows with >= 1 position, 1804 armed windows with no position; distinct coin-days 134 by the day of the entry, 134 by the day of the close (step 0 used the close; a coin-day may sit in two bins, so the bin rows can add to more)

**A. at the FIRST FILL** (a position by its own first fill; a window with a position by its first position's first fill; a window with no position has no fill moment)

| NATR at the first fill | positions | % of positions | windows with >= 1 position | % of those windows | coin-days | positions per coin-day: mean / max | top-3 coin-days: positions (% of the bin) |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.18, 0.25] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.25, 0.35] | 2 | 0.7 | 2 | 0.9 | 2 | 1.00 / 1 | 1 + 1 = 2 (100 %) |
| (0.35, 0.5] | 18 | 6.4 | 16 | 6.8 | 14 | 1.29 / 3 | 3 + 2 + 2 = 7 (39 %) |
| (0.5, 0.71] | 62 | 22.1 | 55 | 23.5 | 51 | 1.22 / 3 | 3 + 2 + 2 = 7 (11 %) |
| (0.71, 1] | 53 | 18.9 | 51 | 21.8 | 44 | 1.20 / 3 | 3 + 3 + 2 = 8 (15 %) |
| (1, 1.5] | 75 | 26.7 | 61 | 26.1 | 45 | 1.67 / 6 | 6 + 4 + 3 = 13 (17 %) |
| (1.5, 2] | 38 | 13.5 | 25 | 10.7 | 24 | 1.58 / 6 | 6 + 3 + 3 = 12 (32 %) |
| > 2 | 33 | 11.7 | 24 | 10.3 | 18 | 1.83 / 4 | 4 + 3 + 3 = 10 (30 %) |
| unknown | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| all | 281 | 100.0 | 234 | 100.0 | 134 | 2.10 | |
| armed windows with no position (no fill moment) | 0 | | 1804 | | | | |

**B. at ARMING** (a window by the NATR at its first armed second; a position by the arming NATR of its own window)

| NATR at arming | armed windows | % of armed windows | % of armed seconds | windows with >= 1 position | % of the bin's windows that give a position | positions in these windows | % of positions |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.18, 0.25] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.25, 0.35] | 65 | 3.2 | 2.1 | 1 | 1.5 | 1 | 0.4 |
| (0.35, 0.5] | 375 | 18.4 | 15.8 | 22 | 5.9 | 28 | 10.0 |
| (0.5, 0.71] | 654 | 32.1 | 31.9 | 54 | 8.3 | 64 | 22.8 |
| (0.71, 1] | 439 | 21.5 | 22.8 | 54 | 12.3 | 60 | 21.4 |
| (1, 1.5] | 306 | 15.0 | 16.8 | 56 | 18.3 | 68 | 24.2 |
| (1.5, 2] | 130 | 6.4 | 6.8 | 27 | 20.8 | 34 | 12.1 |
| > 2 | 69 | 3.4 | 4.0 | 20 | 29.0 | 26 | 9.3 |
| unknown | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |

## class open, centre hr7 (cell 2000), phase 0: positions and windows at ONE moment (positions unjoined to a window: 0)

### hr7, class open, Oct: 553 positions, 3276 armed windows, 432 windows with >= 1 position, 2844 armed windows with no position; distinct coin-days 188 by the day of the entry, 189 by the day of the close (step 0 used the close; a coin-day may sit in two bins, so the bin rows can add to more)

**A. at the FIRST FILL** (a position by its own first fill; a window with a position by its first position's first fill; a window with no position has no fill moment)

| NATR at the first fill | positions | % of positions | windows with >= 1 position | % of those windows | coin-days | positions per coin-day: mean / max | top-3 coin-days: positions (% of the bin) |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.18, 0.25] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.25, 0.35] | 7 | 1.3 | 7 | 1.6 | 7 | 1.00 / 1 | 1 + 1 + 1 = 3 (43 %) |
| (0.35, 0.5] | 38 | 6.9 | 36 | 8.3 | 31 | 1.23 / 2 | 2 + 2 + 2 = 6 (16 %) |
| (0.5, 0.71] | 98 | 17.7 | 91 | 21.1 | 76 | 1.29 / 3 | 3 + 3 + 3 = 9 (9 %) |
| (0.71, 1] | 134 | 24.2 | 108 | 25.0 | 89 | 1.51 / 6 | 6 + 4 + 4 = 14 (10 %) |
| (1, 1.5] | 117 | 21.2 | 90 | 20.8 | 66 | 1.77 / 5 | 5 + 5 + 4 = 14 (12 %) |
| (1.5, 2] | 68 | 12.3 | 46 | 10.6 | 47 | 1.45 / 5 | 5 + 5 + 3 = 13 (19 %) |
| > 2 | 91 | 16.5 | 54 | 12.5 | 28 | 3.25 / 10 | 10 + 8 + 7 = 25 (27 %) |
| unknown | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| all | 553 | 100.0 | 432 | 100.0 | 188 | 2.94 | |
| armed windows with no position (no fill moment) | 0 | | 2844 | | | | |

**B. at ARMING** (a window by the NATR at its first armed second; a position by the arming NATR of its own window)

| NATR at arming | armed windows | % of armed windows | % of armed seconds | windows with >= 1 position | % of the bin's windows that give a position | positions in these windows | % of positions |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.18, 0.25] | 9 | 0.3 | 0.1 | 1 | 11.1 | 1 | 0.2 |
| (0.25, 0.35] | 264 | 8.1 | 5.1 | 9 | 3.4 | 9 | 1.6 |
| (0.35, 0.5] | 866 | 26.4 | 21.3 | 45 | 5.2 | 51 | 9.2 |
| (0.5, 0.71] | 941 | 28.7 | 28.0 | 98 | 10.4 | 122 | 22.1 |
| (0.71, 1] | 621 | 19.0 | 20.6 | 105 | 16.9 | 128 | 23.1 |
| (1, 1.5] | 351 | 10.7 | 13.3 | 79 | 22.5 | 98 | 17.7 |
| (1.5, 2] | 127 | 3.9 | 6.2 | 49 | 38.6 | 72 | 13.0 |
| > 2 | 97 | 3.0 | 5.4 | 46 | 47.4 | 72 | 13.0 |
| unknown | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |

### hr7, class open, Nov: 493 positions, 3411 armed windows, 396 windows with >= 1 position, 3015 armed windows with no position; distinct coin-days 178 by the day of the entry, 179 by the day of the close (step 0 used the close; a coin-day may sit in two bins, so the bin rows can add to more)

**A. at the FIRST FILL** (a position by its own first fill; a window with a position by its first position's first fill; a window with no position has no fill moment)

| NATR at the first fill | positions | % of positions | windows with >= 1 position | % of those windows | coin-days | positions per coin-day: mean / max | top-3 coin-days: positions (% of the bin) |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.18, 0.25] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.25, 0.35] | 6 | 1.2 | 6 | 1.5 | 6 | 1.00 / 1 | 1 + 1 + 1 = 3 (50 %) |
| (0.35, 0.5] | 43 | 8.7 | 42 | 10.6 | 35 | 1.23 / 3 | 3 + 2 + 2 = 7 (16 %) |
| (0.5, 0.71] | 92 | 18.7 | 86 | 21.7 | 76 | 1.21 / 2 | 2 + 2 + 2 = 6 (7 %) |
| (0.71, 1] | 112 | 22.7 | 99 | 25.0 | 81 | 1.38 / 4 | 4 + 4 + 4 = 12 (11 %) |
| (1, 1.5] | 118 | 23.9 | 83 | 21.0 | 63 | 1.87 / 6 | 6 + 6 + 4 = 16 (14 %) |
| (1.5, 2] | 67 | 13.6 | 46 | 11.6 | 33 | 2.03 / 7 | 7 + 6 + 5 = 18 (27 %) |
| > 2 | 55 | 11.2 | 34 | 8.6 | 23 | 2.39 / 8 | 8 + 7 + 6 = 21 (38 %) |
| unknown | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| all | 493 | 100.0 | 396 | 100.0 | 178 | 2.77 | |
| armed windows with no position (no fill moment) | 0 | | 3015 | | | | |

**B. at ARMING** (a window by the NATR at its first armed second; a position by the arming NATR of its own window)

| NATR at arming | armed windows | % of armed windows | % of armed seconds | windows with >= 1 position | % of the bin's windows that give a position | positions in these windows | % of positions |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.18, 0.25] | 10 | 0.3 | 0.1 | 1 | 10.0 | 1 | 0.2 |
| (0.25, 0.35] | 258 | 7.6 | 4.9 | 5 | 1.9 | 7 | 1.4 |
| (0.35, 0.5] | 937 | 27.5 | 24.9 | 57 | 6.1 | 64 | 13.0 |
| (0.5, 0.71] | 945 | 27.7 | 27.1 | 87 | 9.2 | 96 | 19.5 |
| (0.71, 1] | 648 | 19.0 | 21.0 | 95 | 14.7 | 111 | 22.5 |
| (1, 1.5] | 366 | 10.7 | 12.9 | 73 | 19.9 | 102 | 20.7 |
| (1.5, 2] | 152 | 4.5 | 5.5 | 43 | 28.3 | 62 | 12.6 |
| > 2 | 95 | 2.8 | 3.5 | 35 | 36.8 | 50 | 10.1 |
| unknown | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |

### hr7, class open, Dec 1-18: 267 positions, 2040 armed windows, 226 windows with >= 1 position, 1814 armed windows with no position; distinct coin-days 133 by the day of the entry, 133 by the day of the close (step 0 used the close; a coin-day may sit in two bins, so the bin rows can add to more)

**A. at the FIRST FILL** (a position by its own first fill; a window with a position by its first position's first fill; a window with no position has no fill moment)

| NATR at the first fill | positions | % of positions | windows with >= 1 position | % of those windows | coin-days | positions per coin-day: mean / max | top-3 coin-days: positions (% of the bin) |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.18, 0.25] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.25, 0.35] | 2 | 0.7 | 2 | 0.9 | 2 | 1.00 / 1 | 1 + 1 = 2 (100 %) |
| (0.35, 0.5] | 18 | 6.7 | 16 | 7.1 | 14 | 1.29 / 3 | 3 + 2 + 2 = 7 (39 %) |
| (0.5, 0.71] | 60 | 22.5 | 51 | 22.6 | 47 | 1.28 / 3 | 3 + 2 + 2 = 7 (12 %) |
| (0.71, 1] | 54 | 20.2 | 50 | 22.1 | 44 | 1.23 / 3 | 3 + 2 + 2 = 7 (13 %) |
| (1, 1.5] | 74 | 27.7 | 60 | 26.5 | 46 | 1.61 / 6 | 6 + 4 + 3 = 13 (18 %) |
| (1.5, 2] | 32 | 12.0 | 26 | 11.5 | 24 | 1.33 / 4 | 4 + 3 + 2 = 9 (28 %) |
| > 2 | 27 | 10.1 | 21 | 9.3 | 15 | 1.80 / 3 | 3 + 3 + 3 = 9 (33 %) |
| unknown | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| all | 267 | 100.0 | 226 | 100.0 | 133 | 2.01 | |
| armed windows with no position (no fill moment) | 0 | | 1814 | | | | |

**B. at ARMING** (a window by the NATR at its first armed second; a position by the arming NATR of its own window)

| NATR at arming | armed windows | % of armed windows | % of armed seconds | windows with >= 1 position | % of the bin's windows that give a position | positions in these windows | % of positions |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.18, 0.25] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.25, 0.35] | 64 | 3.1 | 2.0 | 1 | 1.6 | 1 | 0.4 |
| (0.35, 0.5] | 378 | 18.5 | 15.9 | 20 | 5.3 | 27 | 10.1 |
| (0.5, 0.71] | 655 | 32.1 | 31.8 | 52 | 7.9 | 61 | 22.8 |
| (0.71, 1] | 441 | 21.6 | 22.9 | 53 | 12.0 | 60 | 22.5 |
| (1, 1.5] | 303 | 14.9 | 16.7 | 56 | 18.5 | 67 | 25.1 |
| (1.5, 2] | 130 | 6.4 | 6.7 | 24 | 18.5 | 27 | 10.1 |
| > 2 | 69 | 3.4 | 4.0 | 20 | 29.0 | 24 | 9.0 |
| unknown | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |

## class open, centre ctrl1 (cell 3000), phase 0: positions and windows at ONE moment (positions unjoined to a window: 0)

### ctrl1, class open, Oct: 765 positions, 1825 armed windows, 482 windows with >= 1 position, 1343 armed windows with no position; distinct coin-days 179 by the day of the entry, 180 by the day of the close (step 0 used the close; a coin-day may sit in two bins, so the bin rows can add to more)

**A. at the FIRST FILL** (a position by its own first fill; a window with a position by its first position's first fill; a window with no position has no fill moment)

| NATR at the first fill | positions | % of positions | windows with >= 1 position | % of those windows | coin-days | positions per coin-day: mean / max | top-3 coin-days: positions (% of the bin) |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.18, 0.25] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.25, 0.35] | 17 | 2.2 | 14 | 2.9 | 14 | 1.21 / 3 | 3 + 2 + 1 = 6 (35 %) |
| (0.35, 0.5] | 101 | 13.2 | 80 | 16.6 | 60 | 1.68 / 9 | 9 + 8 + 4 = 21 (21 %) |
| (0.5, 0.71] | 223 | 29.2 | 146 | 30.3 | 92 | 2.42 / 24 | 24 + 8 + 8 = 40 (18 %) |
| (0.71, 1] | 161 | 21.0 | 99 | 20.5 | 80 | 2.01 / 8 | 8 + 8 + 7 = 23 (14 %) |
| (1, 1.5] | 127 | 16.6 | 77 | 16.0 | 56 | 2.27 / 16 | 16 + 9 + 7 = 32 (25 %) |
| (1.5, 2] | 71 | 9.3 | 36 | 7.5 | 28 | 2.54 / 8 | 8 + 5 + 5 = 18 (25 %) |
| > 2 | 65 | 8.5 | 30 | 6.2 | 20 | 3.25 / 9 | 9 + 8 + 7 = 24 (37 %) |
| unknown | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| all | 765 | 100.0 | 482 | 100.0 | 179 | 4.27 | |
| armed windows with no position (no fill moment) | 0 | | 1343 | | | | |

**B. at ARMING** (a window by the NATR at its first armed second; a position by the arming NATR of its own window)

| NATR at arming | armed windows | % of armed windows | % of armed seconds | windows with >= 1 position | % of the bin's windows that give a position | positions in these windows | % of positions |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.18, 0.25] | 1 | 0.1 | 0.0 | 0 | 0.0 | 0 | 0.0 |
| (0.25, 0.35] | 83 | 4.5 | 2.3 | 11 | 13.3 | 11 | 1.4 |
| (0.35, 0.5] | 397 | 21.8 | 16.3 | 81 | 20.4 | 117 | 15.3 |
| (0.5, 0.71] | 549 | 30.1 | 27.5 | 140 | 25.5 | 221 | 28.9 |
| (0.71, 1] | 392 | 21.5 | 23.5 | 105 | 26.8 | 157 | 20.5 |
| (1, 1.5] | 237 | 13.0 | 15.7 | 72 | 30.4 | 116 | 15.2 |
| (1.5, 2] | 93 | 5.1 | 7.8 | 40 | 43.0 | 70 | 9.2 |
| > 2 | 73 | 4.0 | 6.9 | 33 | 45.2 | 73 | 9.5 |
| unknown | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |

### ctrl1, class open, Nov: 764 positions, 1807 armed windows, 473 windows with >= 1 position, 1334 armed windows with no position; distinct coin-days 184 by the day of the entry, 184 by the day of the close (step 0 used the close; a coin-day may sit in two bins, so the bin rows can add to more)

**A. at the FIRST FILL** (a position by its own first fill; a window with a position by its first position's first fill; a window with no position has no fill moment)

| NATR at the first fill | positions | % of positions | windows with >= 1 position | % of those windows | coin-days | positions per coin-day: mean / max | top-3 coin-days: positions (% of the bin) |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.18, 0.25] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.25, 0.35] | 29 | 3.8 | 20 | 4.2 | 22 | 1.32 / 4 | 4 + 2 + 2 = 8 (28 %) |
| (0.35, 0.5] | 135 | 17.7 | 100 | 21.1 | 78 | 1.73 / 7 | 7 + 6 + 6 = 19 (14 %) |
| (0.5, 0.71] | 228 | 29.8 | 130 | 27.5 | 88 | 2.59 / 24 | 24 + 11 + 10 = 45 (20 %) |
| (0.71, 1] | 189 | 24.7 | 111 | 23.5 | 79 | 2.39 / 12 | 12 + 9 + 8 = 29 (15 %) |
| (1, 1.5] | 105 | 13.7 | 67 | 14.2 | 49 | 2.14 / 13 | 13 + 8 + 6 = 27 (26 %) |
| (1.5, 2] | 47 | 6.2 | 27 | 5.7 | 23 | 2.04 / 7 | 7 + 5 + 4 = 16 (34 %) |
| > 2 | 31 | 4.1 | 18 | 3.8 | 12 | 2.58 / 6 | 6 + 6 + 3 = 15 (48 %) |
| unknown | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| all | 764 | 100.0 | 473 | 100.0 | 184 | 4.15 | |
| armed windows with no position (no fill moment) | 0 | | 1334 | | | | |

**B. at ARMING** (a window by the NATR at its first armed second; a position by the arming NATR of its own window)

| NATR at arming | armed windows | % of armed windows | % of armed seconds | windows with >= 1 position | % of the bin's windows that give a position | positions in these windows | % of positions |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.18, 0.25] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.25, 0.35] | 81 | 4.5 | 2.3 | 15 | 18.5 | 24 | 3.1 |
| (0.35, 0.5] | 441 | 24.4 | 19.4 | 88 | 20.0 | 133 | 17.4 |
| (0.5, 0.71] | 529 | 29.3 | 28.2 | 132 | 25.0 | 214 | 28.0 |
| (0.71, 1] | 382 | 21.1 | 24.5 | 124 | 32.5 | 195 | 25.5 |
| (1, 1.5] | 214 | 11.8 | 14.4 | 66 | 30.8 | 120 | 15.7 |
| (1.5, 2] | 101 | 5.6 | 7.2 | 26 | 25.7 | 37 | 4.8 |
| > 2 | 59 | 3.3 | 4.0 | 22 | 37.3 | 41 | 5.4 |
| unknown | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |

### ctrl1, class open, Dec 1-18: 415 positions, 1147 armed windows, 296 windows with >= 1 position, 851 armed windows with no position; distinct coin-days 118 by the day of the entry, 119 by the day of the close (step 0 used the close; a coin-day may sit in two bins, so the bin rows can add to more)

**A. at the FIRST FILL** (a position by its own first fill; a window with a position by its first position's first fill; a window with no position has no fill moment)

| NATR at the first fill | positions | % of positions | windows with >= 1 position | % of those windows | coin-days | positions per coin-day: mean / max | top-3 coin-days: positions (% of the bin) |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.18, 0.25] | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| (0.25, 0.35] | 5 | 1.2 | 4 | 1.4 | 5 | 1.00 / 1 | 1 + 1 + 1 = 3 (60 %) |
| (0.35, 0.5] | 47 | 11.3 | 43 | 14.5 | 34 | 1.38 / 5 | 5 + 3 + 3 = 11 (23 %) |
| (0.5, 0.71] | 122 | 29.4 | 84 | 28.4 | 58 | 2.10 / 9 | 9 + 8 + 7 = 24 (20 %) |
| (0.71, 1] | 97 | 23.4 | 70 | 23.6 | 57 | 1.70 / 6 | 6 + 5 + 4 = 15 (15 %) |
| (1, 1.5] | 82 | 19.8 | 53 | 17.9 | 41 | 2.00 / 6 | 6 + 6 + 5 = 17 (21 %) |
| (1.5, 2] | 29 | 7.0 | 20 | 6.8 | 16 | 1.81 / 8 | 8 + 5 + 3 = 16 (55 %) |
| > 2 | 33 | 8.0 | 22 | 7.4 | 13 | 2.54 / 4 | 4 + 4 + 3 = 11 (33 %) |
| unknown | 0 | 0.0 | 0 | 0.0 | 0 |  / 0 |  |
| all | 415 | 100.0 | 296 | 100.0 | 118 | 3.52 | |
| armed windows with no position (no fill moment) | 0 | | 851 | | | | |

**B. at ARMING** (a window by the NATR at its first armed second; a position by the arming NATR of its own window)

| NATR at arming | armed windows | % of armed windows | % of armed seconds | windows with >= 1 position | % of the bin's windows that give a position | positions in these windows | % of positions |
|---|---|---|---|---|---|---|---|
| (0, 0.18] | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
| (0.18, 0.25] | 1 | 0.1 | 0.0 | 0 | 0.0 | 0 | 0.0 |
| (0.25, 0.35] | 21 | 1.8 | 0.8 | 1 | 4.8 | 1 | 0.2 |
| (0.35, 0.5] | 162 | 14.1 | 11.1 | 33 | 20.4 | 41 | 9.9 |
| (0.5, 0.71] | 360 | 31.4 | 28.8 | 92 | 25.6 | 134 | 32.3 |
| (0.71, 1] | 273 | 23.8 | 25.6 | 69 | 25.3 | 85 | 20.5 |
| (1, 1.5] | 189 | 16.5 | 19.3 | 53 | 28.0 | 86 | 20.7 |
| (1.5, 2] | 96 | 8.4 | 9.5 | 26 | 27.1 | 38 | 9.2 |
| > 2 | 45 | 3.9 | 4.9 | 22 | 48.9 | 30 | 7.2 |
| unknown | 0 | 0.0 | 0.0 | 0 |  | 0 | 0.0 |
