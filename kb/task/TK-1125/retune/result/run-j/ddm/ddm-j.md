# TK-1125 retune run J — the marked drawdown per calendar month and the margin label of the marks-pass books (tune months only, Feb – Jul unread)

Every series restarts at 0 at the first second of the calendar block (the owner: «не мы пока считаем по месяцам. с обнулением»); 4 phases (0 / 250 / 500 / 750 ms); the engine's 1-s close and the worst print of the second; the end-of-tape time 600 s (the engine's default). Realised = the book's own `dd`; marked = the realised sum plus the open marks. D0 = 10 000 $; the own peak open = the maximum over phases and blocks of the book's `peak_open`.

## 1. Drawdown per calendar month from 0: realised against marked at the worst print, % of D0 and % of the book's own peak open; every phase, the worst phase named

| book | S | S_own | peak open $ | month | realised dd % D0 (median phase · worst) | marked dd % D0 at the worst print: phase 0 / 250 / 500 / 750 | median · worst | worst % of own peak open | marked / realised (worst phase) | worst phase |
|---|---|---|---|---|---|---|---|---|---|---|
| edge:0 | 41.8515 | 52.3144 | 8,000 | October | 22.98 · 24.31 | 52.0 / 52.8 / 50.0 / 55.1 | 52.43 · 55.12 | 68.9 | 2.27 | phase 750 |
| edge:0 | 41.8515 | 52.3144 | 8,000 | November | 13.12 · 14.44 | 15.2 / 17.0 / 13.4 / 15.3 | 15.25 · 17.00 | 21.3 | 1.18 | phase 250 |
| edge:0 | 41.8515 | 52.3144 | 8,000 | Dec 1-18 | 11.62 · 12.92 | 13.3 / 12.3 / 13.0 / 11.6 | 12.63 · 13.32 | 16.6 | 1.03 | phase 0 |
| edge:27 | 40.3921 | 50.4901 | 8,000 | October | 22.25 · 25.24 | 52.0 / 53.1 / 50.3 / 56.8 | 52.55 · 56.84 | 71.0 | 2.25 | phase 750 |
| edge:27 | 40.3921 | 50.4901 | 8,000 | November | 13.33 · 14.43 | 15.4 / 17.1 / 13.4 / 15.3 | 15.33 · 17.15 | 21.4 | 1.19 | phase 250 |
| edge:27 | 40.3921 | 50.4901 | 8,000 | Dec 1-18 | 11.41 · 14.85 | 15.3 / 12.3 / 12.6 / 11.5 | 12.43 · 15.25 | 19.1 | 1.03 | phase 0 |
| edge:31 | 40.0763 | 50.0954 | 8,000 | October | 22.97 · 24.34 | 54.9 / 55.9 / 50.7 / 52.2 | 53.53 · 55.92 | 69.9 | 2.30 | phase 250 |
| edge:31 | 40.0763 | 50.0954 | 8,000 | November | 12.85 · 15.36 | 16.4 / 14.1 / 13.4 / 15.1 | 14.59 · 16.42 | 20.5 | 1.07 | phase 0 |
| edge:31 | 40.0763 | 50.0954 | 8,000 | Dec 1-18 | 11.35 · 11.70 | 13.2 / 12.2 / 12.8 / 11.5 | 12.53 · 13.20 | 16.5 | 1.13 | phase 0 |
| edge:23 | 37.7995 | 39.7889 | 9,500 | October | 27.74 · 29.45 | 56.3 / 64.8 / 61.1 / 67.0 | 62.98 · 66.95 | 70.5 | 2.27 | phase 750 |
| edge:23 | 37.7995 | 39.7889 | 9,500 | November | 15.53 · 16.33 | 16.9 / 18.5 / 15.6 / 17.5 | 17.20 · 18.49 | 19.5 | 1.13 | phase 250 |
| edge:23 | 37.7995 | 39.7889 | 9,500 | Dec 1-18 | 14.55 · 17.36 | 18.0 / 14.4 / 16.2 / 15.4 | 15.76 · 17.95 | 18.9 | 1.03 | phase 0 |
| edge:19 | 36.5367 | 38.4597 | 9,500 | October | 27.92 · 30.54 | 56.5 / 66.6 / 61.8 / 69.6 | 64.21 · 69.58 | 73.2 | 2.28 | phase 750 |
| edge:19 | 36.5367 | 38.4597 | 9,500 | November | 15.30 · 16.44 | 17.0 / 18.4 / 15.6 / 17.5 | 17.26 · 18.41 | 19.4 | 1.12 | phase 250 |
| edge:19 | 36.5367 | 38.4597 | 9,500 | Dec 1-18 | 14.49 · 19.04 | 19.6 / 14.4 / 16.1 / 15.3 | 15.70 · 19.64 | 20.7 | 1.03 | phase 0 |
| edge:32 | 29.0108 | 58.0216 | 5,000 | October | 9.68 · 12.28 | 23.6 / 23.4 / 23.5 / 27.6 | 23.52 · 27.56 | 55.1 | 2.25 | phase 750 |
| edge:32 | 29.0108 | 58.0216 | 5,000 | November | 5.96 · 6.55 | 8.4 / 8.5 / 9.1 / 11.4 | 8.82 · 11.39 | 22.8 | 1.74 | phase 750 |
| edge:32 | 29.0108 | 58.0216 | 5,000 | Dec 1-18 | 4.60 · 7.40 | 5.9 / 4.7 / 5.8 / 8.2 | 5.88 · 8.24 | 16.5 | 1.11 | phase 750 |

**The worst (phase, month) of each book by the marked drawdown at the worst print:** edge:0 55.1 % of D0 — October, phase 750; edge:27 56.8 % of D0 — October, phase 750; edge:31 55.9 % of D0 — October, phase 250; edge:23 67.0 % of D0 — October, phase 750; edge:19 69.6 % of D0 — October, phase 750; edge:32 27.6 % of D0 — October, phase 750.

## 2. Positions with an adverse move beyond −50 % / −100 % of notional

Two readings, both counts, nothing removed. (i) as in run I (D4): the engine's `mae` per position = the mean over its lots of the worst print against the entry before the exit, % of the entry notional. (ii) the position-level worst move of the margin step: the largest adverse move of its OPEN lots together at the worst print of a second, % of the open notional at that second (`margin.tsv` `beyond50`, `beyond100`). Sums over the 4 phases and the 3 months; the worst phase is the one with the most.

| book | positions per phase (median) | (i) beyond −50 %, phase 0 / 250 / 500 / 750 | (i) beyond −100 % | (i) deepest position % | (ii) beyond −50 % | (ii) beyond −100 % | worst phase by (i) |
|---|---|---|---|---|---|---|---|
| edge:0 | 1557 | 5 / 5 / 3 / 5 | 1 / 1 / 1 / 1 | -206.3 | 5 / 6 / 6 / 6 | 1 / 1 / 1 / 1 | phase 0 |
| edge:27 | 1593 | 5 / 6 / 3 / 5 | 1 / 1 / 1 / 1 | -206.5 | 5 / 7 / 6 / 6 | 1 / 1 / 1 / 1 | phase 250 |
| edge:31 | 1566 | 5 / 5 / 3 / 4 | 1 / 1 / 1 / 1 | -206.3 | 5 / 6 / 5 / 6 | 1 / 1 / 1 / 1 | phase 0 |
| edge:23 | 1756 | 6 / 6 / 3 / 5 | 1 / 1 / 1 / 1 | -172.3 | 6 / 7 / 6 / 6 | 1 / 1 / 1 / 1 | phase 0 |
| edge:19 | 1798 | 5 / 6 / 3 / 5 | 1 / 1 / 1 / 1 | -172.6 | 6 / 7 / 6 / 6 | 1 / 1 / 1 / 1 | phase 250 |
| edge:32 | 874 | 3 / 4 / 3 / 6 | 1 / 1 / 1 / 1 | -199.5 | 3 / 4 / 4 / 6 | 1 / 1 / 1 / 1 | phase 750 |

## 3. The margin label (a label: no position and no book is removed; the amendment L-1049 defines it)

Per book and calendar month: the labelled positions (counted by their close block), their net $ as the backtest closed them, their result at liquidation, and the month % of D0 with the labelled positions at liquidation instead of their backtest exit (`month % = (the block's realised net + delta) / D0`; the realised net itself is the book's). Cell = n · net $ → result at liquidation $ · month % with them at liquidation (the book's own month % in the last column); every phase listed in `margin-months.tsv`.

| book | label | month | labelled positions: phase 0 / 250 / 500 / 750 | net $ (median phase) | result at liquidation $ (median phase) | month % of D0 with them at liquidation: phase 0 / 250 / 500 / 750 | the book's month % (median) | worst phase (largest drop) |
|---|---|---|---|---|---|---|---|---|
| edge:0 | B2 | October | 3 / 5 / 4 / 5 | -2,445 | -4,580 | 63.0 / 15.8 / 28.1 / 27.7 | 48.3 | phase 250 (+28.1 pp) |
| edge:0 | B2 | November | 1 / 1 / 1 / 0 | -355 | -368 | 44.2 / 45.3 / 44.7 / 44.0 | 44.6 | phase 250 (+0.3 pp) |
| edge:0 | B2 | Dec 1-18 | 1 / 1 / 1 / 1 | -867 | -858 | 39.1 / 42.5 / 48.7 / 36.5 | 40.7 | phase 0 (+0.5 pp) |
| edge:0 | B3 | October | 6 / 7 / 7 / 7 | -2,914 | -4,170 | 69.4 / 29.2 / 29.0 / 42.9 | 48.3 | phase 250 (+14.7 pp) |
| edge:0 | B3 | November | 2 / 3 / 3 / 3 | -1,066 | -970 | 45.5 / 47.1 / 46.7 / 44.4 | 44.6 | phase 750 |
| edge:0 | B3 | Dec 1-18 | 3 / 3 / 4 / 3 | -1,804 | -1,374 | 43.4 / 45.9 / 52.2 / 40.9 | 40.7 | phase 0 |
| edge:0 | B5 | October | 23 / 23 / 27 / 25 | -5,808 | -7,600 | 50.0 / 20.4 / 21.3 / 42.1 | 48.3 | phase 250 (+23.4 pp) |
| edge:0 | B5 | November | 20 / 18 / 22 / 19 | -3,660 | -5,890 | 20.3 / 22.7 / 17.5 / 24.5 | 44.6 | phase 500 (+27.1 pp) |
| edge:0 | B5 | Dec 1-18 | 11 / 12 / 12 / 10 | -3,157 | -2,636 | 46.5 / 49.0 / 48.5 / 44.3 | 40.7 | phase 500 |
| edge:0 | B10 | October | 80 / 83 / 78 / 81 | -9,170 | -11,655 | 38.9 / 18.4 / 21.9 / 28.6 | 48.3 | phase 0 (+30.3 pp) |
| edge:0 | B10 | November | 74 / 65 / 64 / 75 | -6,492 | -9,697 | 13.2 / 18.6 / 13.0 / 4.2 | 44.6 | phase 750 (+39.8 pp) |
| edge:0 | B10 | Dec 1-18 | 42 / 45 / 47 / 41 | -4,606 | -5,981 | 27.4 / 26.5 / 29.8 / 27.1 | 40.7 | phase 500 (+18.2 pp) |
| edge:27 | B2 | October | 3 / 5 / 4 / 5 | -2,464 | -4,580 | 61.8 / 16.1 / 26.1 / 20.9 | 44.8 | phase 250 (+27.7 pp) |
| edge:27 | B2 | November | 1 / 1 / 1 / 0 | -355 | -368 | 43.8 / 42.5 / 42.7 / 42.5 | 42.7 | phase 250 (+0.3 pp) |
| edge:27 | B2 | Dec 1-18 | 1 / 1 / 1 / 1 | -867 | -858 | 39.8 / 45.8 / 52.8 / 37.3 | 42.7 | phase 0 (+0.5 pp) |
| edge:27 | B3 | October | 6 / 8 / 8 / 8 | -3,152 | -4,574 | 68.6 / 28.7 / 26.8 / 35.6 | 44.8 | phase 250 (+15.1 pp) |
| edge:27 | B3 | November | 2 / 3 / 3 / 3 | -1,144 | -1,051 | 45.1 / 44.3 / 44.7 / 42.9 | 42.7 | phase 750 |
| edge:27 | B3 | Dec 1-18 | 3 / 3 / 4 / 3 | -1,804 | -1,374 | 44.1 / 49.2 / 56.3 / 41.7 | 42.7 | phase 0 |
| edge:27 | B5 | October | 22 / 23 / 27 / 25 | -6,185 | -8,075 | 51.0 / 18.5 / 21.1 / 36.6 | 44.8 | phase 250 (+25.3 pp) |
| edge:27 | B5 | November | 19 / 18 / 22 / 19 | -3,785 | -6,175 | 19.7 / 16.4 / 14.8 / 21.1 | 42.7 | phase 500 (+27.9 pp) |
| edge:27 | B5 | Dec 1-18 | 12 / 12 / 12 / 10 | -3,313 | -2,782 | 47.3 / 52.7 / 51.0 / 45.8 | 42.7 | phase 500 (+1.2 pp) |
| edge:27 | B10 | October | 79 / 85 / 80 / 83 | -9,807 | -12,082 | 39.3 / 18.5 / 22.4 / 25.7 | 44.8 | phase 0 (+28.8 pp) |
| edge:27 | B10 | November | 74 / 66 / 68 / 77 | -6,935 | -10,170 | 10.7 / 17.2 / 9.5 / 0.4 | 42.7 | phase 750 (+42.2 pp) |
| edge:27 | B10 | Dec 1-18 | 43 / 46 / 49 / 43 | -4,250 | -6,253 | 22.8 / 22.5 / 24.0 / 29.1 | 42.7 | phase 500 (+28.1 pp) |
| edge:31 | B2 | October | 3 / 5 / 4 / 5 | -2,392 | -4,263 | 63.7 / 18.6 / 30.5 / 33.4 | 53.0 | phase 250 (+29.1 pp) |
| edge:31 | B2 | November | 1 / 1 / 0 / 0 | -240 | -245 | 38.0 / 45.7 / 45.2 / 42.6 | 43.9 | phase 250 (+0.1 pp) |
| edge:31 | B2 | Dec 1-18 | 1 / 1 / 1 / 1 | -785 | -858 | 42.0 / 46.5 / 48.9 / 40.5 | 45.0 | phase 0 (+1.5 pp) |
| edge:31 | B3 | October | 6 / 7 / 7 / 7 | -3,067 | -4,220 | 70.7 / 32.7 / 31.0 / 46.2 | 53.0 | phase 500 (+15.7 pp) |
| edge:31 | B3 | November | 3 / 2 / 1 / 3 | -768 | -728 | 38.5 / 47.3 / 46.0 / 41.9 | 43.9 | phase 750 (+0.7 pp) |
| edge:31 | B3 | Dec 1-18 | 3 / 3 / 4 / 3 | -1,712 | -1,374 | 46.3 / 50.0 / 52.4 / 44.9 | 45.0 | phase 0 |
| edge:31 | B5 | October | 22 / 21 / 25 / 24 | -5,881 | -7,365 | 53.1 / 31.5 / 24.6 / 44.8 | 53.0 | phase 500 (+22.1 pp) |
| edge:31 | B5 | November | 21 / 19 / 23 / 21 | -4,231 | -6,175 | 19.7 / 22.6 / 15.5 / 25.4 | 43.9 | phase 500 (+29.7 pp) |
| edge:31 | B5 | Dec 1-18 | 12 / 12 / 11 / 9 | -3,037 | -2,724 | 50.7 / 52.3 / 49.4 / 48.9 | 45.0 | phase 500 |
| edge:31 | B10 | October | 75 / 76 / 79 / 80 | -8,706 | -11,182 | 44.3 / 27.4 / 25.7 / 29.1 | 53.0 | phase 750 (+29.2 pp) |
| edge:31 | B10 | November | 73 / 64 / 59 / 71 | -6,673 | -9,724 | 14.3 / 16.5 / 15.2 / 9.0 | 43.9 | phase 750 (+33.7 pp) |
| edge:31 | B10 | Dec 1-18 | 42 / 44 / 45 / 41 | -4,500 | -5,982 | 35.8 / 30.4 / 29.8 / 27.0 | 45.0 | phase 500 (+19.2 pp) |
| edge:23 | B2 | October | 3 / 5 / 4 / 5 | -3,017 | -5,268 | 61.0 / 17.5 / 23.4 / 30.9 | 49.6 | phase 250 (+25.1 pp) |
| edge:23 | B2 | November | 2 / 1 / 1 / 0 | -468 | -490 | 35.3 / 45.8 / 46.6 / 43.0 | 44.6 | phase 250 (+0.3 pp) |
| edge:23 | B2 | Dec 1-18 | 1 / 1 / 1 / 1 | -1,125 | -1,102 | 38.6 / 49.7 / 55.6 / 37.1 | 44.0 | phase 0 (+0.5 pp) |
| edge:23 | B3 | October | 7 / 7 / 6 / 8 | -3,834 | -4,453 | 61.2 / 35.8 / 30.4 / 41.0 | 49.6 | phase 750 (+14.8 pp) |
| edge:23 | B3 | November | 3 / 3 / 2 / 3 | -1,270 | -1,132 | 36.9 / 47.5 / 49.3 / 42.9 | 44.6 | phase 750 (+0.2 pp) |
| edge:23 | B3 | Dec 1-18 | 3 / 4 / 4 / 3 | -2,542 | -2,021 | 44.2 / 52.9 / 60.0 / 42.8 | 44.0 | phase 250 |
| edge:23 | B5 | October | 28 / 27 / 30 / 29 | -7,449 | -10,022 | 40.2 / 8.4 / 19.5 / 39.6 | 49.6 | phase 250 (+34.3 pp) |
| edge:23 | B5 | November | 24 / 22 / 23 / 22 | -5,167 | -8,218 | 2.3 / 22.5 / 15.1 / 13.7 | 44.6 | phase 0 (+33.2 pp) |
| edge:23 | B5 | Dec 1-18 | 14 / 13 / 14 / 15 | -3,984 | -3,712 | 47.8 / 55.2 / 54.5 / 42.5 | 44.0 | phase 500 (+0.2 pp) |
| edge:23 | B10 | October | 92 / 98 / 88 / 93 | -11,443 | -14,715 | 29.7 / 3.0 / 11.4 / 25.1 | 49.6 | phase 250 (+39.6 pp) |
| edge:23 | B10 | November | 76 / 76 / 71 / 79 | -8,433 | -12,015 | 12.7 / 17.0 / 8.0 / -2.7 | 44.6 | phase 750 (+45.7 pp) |
| edge:23 | B10 | Dec 1-18 | 44 / 49 / 49 / 47 | -5,904 | -7,050 | 33.5 / 32.7 / 34.8 / 30.4 | 44.0 | phase 500 (+19.9 pp) |
| edge:19 | B2 | October | 3 / 5 / 4 / 5 | -3,112 | -5,512 | 58.7 / 17.8 / 18.0 / 22.0 | 45.5 | phase 250 (+26.3 pp) |
| edge:19 | B2 | November | 2 / 1 / 1 / 0 | -474 | -490 | 37.6 / 45.7 / 48.7 / 45.4 | 45.7 | phase 250 (+0.3 pp) |
| edge:19 | B2 | Dec 1-18 | 1 / 1 / 1 / 1 | -1,125 | -1,102 | 40.5 / 49.1 / 57.6 / 33.9 | 44.7 | phase 0 (+0.5 pp) |
| edge:19 | B3 | October | 7 / 7 / 7 / 9 | -3,944 | -4,850 | 59.4 / 37.4 / 25.3 / 31.4 | 45.5 | phase 750 (+15.4 pp) |
| edge:19 | B3 | November | 3 / 4 / 2 / 3 | -1,131 | -1,212 | 39.2 / 28.3 / 51.3 / 45.2 | 45.7 | phase 250 (+17.6 pp) |
| edge:19 | B3 | Dec 1-18 | 3 / 4 / 4 / 3 | -2,542 | -2,021 | 46.1 / 52.3 / 62.0 / 39.7 | 44.7 | phase 250 |
| edge:19 | B5 | October | 29 / 26 / 31 / 28 | -7,905 | -10,790 | 29.2 / 13.5 / 8.0 / 23.9 | 45.5 | phase 0 (+35.2 pp) |
| edge:19 | B5 | November | 23 / 22 / 23 / 22 | -5,116 | -8,408 | 4.1 / 18.3 / 14.7 / 13.7 | 45.7 | phase 500 (+34.1 pp) |
| edge:19 | B5 | Dec 1-18 | 12 / 12 / 13 / 15 | -4,269 | -3,725 | 51.6 / 55.3 / 57.3 / 39.9 | 44.7 | phase 500 |
| edge:19 | B10 | October | 90 / 98 / 92 / 95 | -12,116 | -15,368 | 32.9 / 5.5 / 7.8 / 18.6 | 45.5 | phase 250 (+38.6 pp) |
| edge:19 | B10 | November | 76 / 75 / 72 / 80 | -8,831 | -12,442 | 10.6 / 21.7 / 7.8 / -4.8 | 45.7 | phase 750 (+50.2 pp) |
| edge:19 | B10 | Dec 1-18 | 45 / 50 / 51 / 47 | -5,580 | -7,428 | 27.7 / 26.9 / 28.3 / 27.7 | 44.7 | phase 500 (+28.4 pp) |
| edge:32 | B2 | October | 2 / 3 / 3 / 5 | -963 | -2,219 | 45.2 / 23.9 / 25.6 / 26.9 | 40.8 | phase 750 (+16.5 pp) |
| edge:32 | B2 | Dec 1-18 | 1 / 1 / 1 / 1 | -358 | -368 | 22.3 / 24.0 / 33.3 / 23.1 | 23.4 | phase 0 (+0.4 pp) |
| edge:32 | B3 | October | 5 / 4 / 4 / 6 | -1,177 | -1,954 | 47.4 / 29.0 / 29.3 / 37.7 | 40.8 | phase 250 (+9.2 pp) |
| edge:32 | B3 | November | 1 / 1 / 2 / 3 | -639 | -566 | 30.2 / 32.1 / 34.4 / 29.9 | 31.0 | phase 0 |
| edge:32 | B3 | Dec 1-18 | 2 / 2 / 2 / 2 | -524 | -404 | 24.0 / 24.8 / 34.2 / 25.0 | 23.4 | phase 250 |
| edge:32 | B5 | October | 15 / 13 / 14 / 14 | -2,344 | -3,562 | 37.2 / 21.6 / 24.4 / 35.7 | 40.8 | phase 250 (+16.6 pp) |
| edge:32 | B5 | November | 9 / 8 / 11 / 12 | -1,638 | -2,708 | 14.6 / 20.0 / 20.8 / 20.1 | 31.0 | phase 0 (+15.4 pp) |
| edge:32 | B5 | Dec 1-18 | 5 / 7 / 6 / 4 | -842 | -760 | 27.2 / 24.3 / 30.1 / 26.1 | 23.4 | phase 500 (+3.0 pp) |
| edge:32 | B10 | October | 45 / 49 / 51 / 45 | -3,451 | -5,085 | 34.3 / 17.2 / 17.4 / 31.7 | 40.8 | phase 250 (+21.0 pp) |
| edge:32 | B10 | November | 36 / 32 / 33 / 40 | -2,467 | -4,072 | 12.3 / 14.1 / 20.0 / 16.2 | 31.0 | phase 250 (+17.8 pp) |
| edge:32 | B10 | Dec 1-18 | 22 / 26 / 27 / 27 | -1,333 | -2,542 | 11.1 / 13.8 / 17.5 / 12.4 | 23.4 | phase 500 (+15.6 pp) |

**Labelled positions, all three months, per phase (phase 0 / 250 / 500 / 750):**

| book | margin call (cross, mmr 1 %) | margin call (cross, mmr 2.5 %) | liquidated at 2× | liquidated at 3× | liquidated at 5× | liquidated at 10× |
|---|---|---|---|---|---|---|
| edge:0 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 | 5 / 7 / 6 / 6 | 11 / 13 / 14 / 13 | 54 / 53 / 61 / 54 | 196 / 193 / 189 / 197 |
| edge:27 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 | 5 / 7 / 6 / 6 | 11 / 14 / 15 / 14 | 53 / 53 / 61 / 54 | 196 / 197 / 197 / 203 |
| edge:31 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 | 5 / 7 / 5 / 6 | 12 / 12 / 12 / 13 | 55 / 52 / 59 / 54 | 190 / 184 / 183 / 192 |
| edge:23 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 | 6 / 7 / 6 / 6 | 13 / 14 / 12 / 14 | 66 / 62 / 67 / 66 | 212 / 223 / 208 / 219 |
| edge:19 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 | 6 / 7 / 6 / 6 | 13 / 15 / 13 / 15 | 64 / 60 / 67 / 65 | 211 / 223 / 215 / 222 |
| edge:32 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 | 3 / 4 / 4 / 6 | 8 / 7 / 8 / 11 | 29 / 28 / 31 / 30 | 103 / 107 / 111 / 112 |

## 4. The account's cross margin per calendar month (D0 = 10 000 $ at the first second, the realised result of the month, the open marks at the worst print): the lowest equity and how near the lines it came

| book | month | lowest equity $ (worst phase) | % of D0 | worst phase | lowest equity / open notional | seconds below mmr 1 %: phase 0 / 250 / 500 / 750 | seconds below mmr 2.5 % |
|---|---|---|---|---|---|---|---|
| edge:0 | October | 7,835 | 78.4 | phase 250 | 1.07 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| edge:0 | November | 9,542 | 95.4 | phase 750 | 1.37 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| edge:0 | Dec 1-18 | 9,467 | 94.7 | phase 750 | 1.23 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| edge:27 | October | 7,536 | 75.4 | phase 750 | 1.00 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| edge:27 | November | 9,507 | 95.1 | phase 750 | 1.37 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| edge:27 | Dec 1-18 | 9,661 | 96.6 | phase 750 | 1.25 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| edge:31 | October | 8,100 | 81.0 | phase 250 | 1.10 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| edge:31 | November | 9,274 | 92.7 | phase 0 | 1.35 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| edge:31 | Dec 1-18 | 9,656 | 96.6 | phase 750 | 1.25 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| edge:23 | October | 6,504 | 65.0 | phase 250 | 0.75 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| edge:23 | November | 9,224 | 92.2 | phase 0 | 1.27 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| edge:23 | Dec 1-18 | 9,442 | 94.4 | phase 750 | 1.21 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| edge:19 | October | 6,551 | 65.5 | phase 750 | 0.69 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| edge:19 | November | 9,365 | 93.6 | phase 0 | 1.27 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| edge:19 | Dec 1-18 | 9,657 | 96.6 | phase 750 | 1.21 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| edge:32 | October | 9,123 | 91.2 | phase 250 | 1.97 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| edge:32 | November | 9,166 | 91.7 | phase 750 | 1.83 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |
| edge:32 | Dec 1-18 | 9,466 | 94.7 | phase 750 | 1.97 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 |

## 5. The labelled positions (coin, side, entry time GMT+4, worst move %, backtest exit %; `margin-positions-<cell>.tsv` lists every one with all six results at liquidation)

**edge:0**: 775 labelled positions over the 4 phases (A1 0, A2.5 0, B2 24, B3 51, B5 222, B10 775); the 25 deepest by worst move (phase, month, coin, side, entry GMT+4, worst move %, backtest exit %, net $):

| phase | month | coin | side | entry GMT+4 | worst move % | backtest exit % | net $ | labels |
|---|---|---|---|---|---|---|---|---|
| 0 | October | IRYSUSDT | short | 2026-10-23 23:10:03 | 206.3 | -62.7 | -1,253.8 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 23:10:05 | 205.9 | -63.2 | -1,263.1 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 23:10:04 | 201.3 | -48.8 | -1,218.7 | B2,B3,B5,B10 |
| 500 | October | IRYSUSDT | short | 2026-10-23 23:10:05 | 199.3 | -59.1 | -1,181.4 | B2,B3,B5,B10 |
| 0 | November | EVAAUSDT | short | 2026-11-14 18:10:59 | 68.2 | -46.2 | -462.5 | B2,B3,B5,B10 |
| 250 | November | EVAAUSDT | short | 2026-11-14 18:10:59 | 68.1 | -46.1 | -460.8 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 20:18:14 | 66.9 | -26.8 | -536.4 | B2,B3,B5,B10 |
| 500 | November | EVAAUSDT | short | 2026-11-14 18:10:53 | 65.0 | -12.4 | -248.3 | B2,B3,B5,B10 |
| 0 | October | IRYSUSDT | short | 2026-10-23 20:54:48 | 64.2 | -24.1 | -241.5 | B2,B3,B5,B10 |
| 500 | October | AGTUSDT | short | 2026-10-17 04:35:20 | 60.0 | -10.3 | -463.1 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 20:54:51 | 59.9 | -20.9 | -417.6 | B2,B3,B5,B10 |
| 250 | October | AGTUSDT | short | 2026-10-17 04:35:20 | 59.7 | -10.2 | -457.9 | B2,B3,B5,B10 |
| 750 | October | AGTUSDT | short | 2026-10-17 04:35:20 | 59.2 | -9.9 | -445.5 | B2,B3,B5,B10 |
| 500 | Dec 1-18 | AVAAIUSDT | long | 2026-12-07 03:32:43 | 58.9 | -53.6 | -804.5 | B2,B3,B5,B10 |
| 250 | Dec 1-18 | AVAAIUSDT | long | 2026-12-07 03:32:43 | 58.9 | -53.5 | -802.6 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 20:18:14 | 57.9 | -20.4 | -510.6 | B2,B3,B5,B10 |
| 500 | October | IRYSUSDT | short | 2026-10-23 20:54:53 | 57.7 | -19.3 | -192.9 | B2,B3,B5,B10 |
| 750 | Dec 1-18 | AVAAIUSDT | long | 2026-12-07 03:32:43 | 57.0 | -51.1 | -1,021.8 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 19:05:04 | 54.8 | -23.6 | -471.0 | B2,B3,B5,B10 |
| 0 | October | IRYSUSDT | short | 2026-10-23 19:05:04 | 53.7 | -22.7 | -568.3 | B2,B3,B5,B10 |
| 500 | October | IRYSUSDT | short | 2026-10-23 20:18:14 | 53.5 | -5.1 | -179.2 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 20:55:41 | 53.2 | -16.0 | -159.8 | B2,B3,B5,B10 |
| 0 | Dec 1-18 | AVAAIUSDT | long | 2026-12-07 03:33:18 | 52.9 | -46.5 | -929.1 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 19:05:04 | 49.3 | -19.2 | -480.1 | B2,B3,B5,B10 |
| 750 | November | EVAAUSDT | short | 2026-11-14 18:15:50 | 48.4 | -8.2 | -163.5 | B3,B5,B10 |

**edge:27**: 793 labelled positions over the 4 phases (A1 0, A2.5 0, B2 24, B3 54, B5 221, B10 793); the 25 deepest by worst move (phase, month, coin, side, entry GMT+4, worst move %, backtest exit %, net $):

| phase | month | coin | side | entry GMT+4 | worst move % | backtest exit % | net $ | labels |
|---|---|---|---|---|---|---|---|---|
| 0 | October | IRYSUSDT | short | 2026-10-23 23:10:03 | 206.5 | -62.8 | -1,255.7 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 23:10:05 | 206.2 | -63.3 | -1,266.5 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 23:10:04 | 201.4 | -48.8 | -1,220.7 | B2,B3,B5,B10 |
| 500 | October | IRYSUSDT | short | 2026-10-23 23:10:05 | 199.3 | -59.1 | -1,182.0 | B2,B3,B5,B10 |
| 0 | November | EVAAUSDT | short | 2026-11-14 18:10:59 | 68.2 | -46.2 | -462.5 | B2,B3,B5,B10 |
| 250 | November | EVAAUSDT | short | 2026-11-14 18:10:59 | 68.1 | -46.1 | -460.8 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 20:18:14 | 66.9 | -26.8 | -536.4 | B2,B3,B5,B10 |
| 500 | November | EVAAUSDT | short | 2026-11-14 18:10:53 | 65.0 | -12.4 | -248.3 | B2,B3,B5,B10 |
| 0 | October | IRYSUSDT | short | 2026-10-23 20:54:48 | 64.2 | -24.1 | -241.5 | B2,B3,B5,B10 |
| 500 | October | AGTUSDT | short | 2026-10-17 04:35:20 | 60.0 | -10.3 | -463.1 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 20:54:51 | 59.9 | -20.9 | -417.6 | B2,B3,B5,B10 |
| 250 | October | AGTUSDT | short | 2026-10-17 04:35:20 | 59.7 | -10.2 | -457.9 | B2,B3,B5,B10 |
| 750 | October | AGTUSDT | short | 2026-10-17 04:35:20 | 59.2 | -9.9 | -445.5 | B2,B3,B5,B10 |
| 500 | Dec 1-18 | AVAAIUSDT | long | 2026-12-07 03:32:43 | 58.9 | -53.6 | -804.5 | B2,B3,B5,B10 |
| 250 | Dec 1-18 | AVAAIUSDT | long | 2026-12-07 03:32:43 | 58.9 | -53.5 | -802.6 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 20:18:14 | 57.9 | -20.4 | -510.6 | B2,B3,B5,B10 |
| 500 | October | IRYSUSDT | short | 2026-10-23 20:54:53 | 57.7 | -19.3 | -192.9 | B2,B3,B5,B10 |
| 750 | Dec 1-18 | AVAAIUSDT | long | 2026-12-07 03:32:43 | 57.0 | -51.1 | -1,021.8 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 19:05:04 | 54.8 | -23.6 | -471.0 | B2,B3,B5,B10 |
| 0 | October | IRYSUSDT | short | 2026-10-23 19:05:04 | 53.7 | -22.7 | -568.3 | B2,B3,B5,B10 |
| 500 | October | IRYSUSDT | short | 2026-10-23 20:18:14 | 53.5 | -5.1 | -179.2 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 20:55:41 | 53.2 | -16.0 | -159.8 | B2,B3,B5,B10 |
| 0 | Dec 1-18 | AVAAIUSDT | long | 2026-12-07 03:33:18 | 52.9 | -46.5 | -929.1 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 19:05:04 | 51.0 | -20.5 | -513.4 | B2,B3,B5,B10 |
| 750 | November | EVAAUSDT | short | 2026-11-14 18:15:50 | 48.4 | -8.2 | -163.5 | B3,B5,B10 |

**edge:31**: 749 labelled positions over the 4 phases (A1 0, A2.5 0, B2 23, B3 49, B5 220, B10 749); the 25 deepest by worst move (phase, month, coin, side, entry GMT+4, worst move %, backtest exit %, net $):

| phase | month | coin | side | entry GMT+4 | worst move % | backtest exit % | net $ | labels |
|---|---|---|---|---|---|---|---|---|
| 0 | October | IRYSUSDT | short | 2026-10-23 23:10:03 | 206.3 | -57.1 | -1,141.8 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 23:10:05 | 205.9 | -56.9 | -1,138.4 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 23:10:04 | 201.3 | -45.9 | -1,146.6 | B2,B3,B5,B10 |
| 500 | October | IRYSUSDT | short | 2026-10-23 23:10:05 | 199.3 | -53.5 | -1,071.1 | B2,B3,B5,B10 |
| 0 | October | IRYSUSDT | short | 2026-10-23 20:37:09 | 86.6 | -40.1 | -601.4 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 20:37:15 | 72.6 | -29.9 | -447.7 | B2,B3,B5,B10 |
| 0 | November | EVAAUSDT | short | 2026-11-14 18:10:59 | 68.2 | -48.1 | -480.8 | B2,B3,B5,B10 |
| 250 | November | EVAAUSDT | short | 2026-11-14 18:10:59 | 68.1 | -48.0 | -479.6 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 20:18:14 | 66.0 | -6.7 | -233.7 | B2,B3,B5,B10 |
| 500 | October | IRYSUSDT | short | 2026-10-23 20:37:15 | 63.7 | -22.9 | -229.4 | B2,B3,B5,B10 |
| 500 | October | AGTUSDT | short | 2026-10-17 04:35:20 | 60.0 | -9.4 | -422.8 | B2,B3,B5,B10 |
| 250 | October | AGTUSDT | short | 2026-10-17 04:35:20 | 59.7 | -9.3 | -417.4 | B2,B3,B5,B10 |
| 750 | October | AGTUSDT | short | 2026-10-17 04:35:20 | 59.2 | -9.0 | -404.8 | B2,B3,B5,B10 |
| 500 | Dec 1-18 | AVAAIUSDT | long | 2026-12-07 03:32:43 | 58.9 | -48.9 | -733.1 | B2,B3,B5,B10 |
| 250 | Dec 1-18 | AVAAIUSDT | long | 2026-12-07 03:32:43 | 58.9 | -49.3 | -740.2 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 20:18:14 | 57.9 | -20.5 | -513.4 | B2,B3,B5,B10 |
| 750 | Dec 1-18 | AVAAIUSDT | long | 2026-12-07 03:32:43 | 57.0 | -46.8 | -936.4 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 19:05:04 | 54.8 | -22.1 | -441.1 | B2,B3,B5,B10 |
| 0 | October | IRYSUSDT | short | 2026-10-23 19:05:04 | 53.7 | -21.2 | -530.2 | B2,B3,B5,B10 |
| 500 | October | IRYSUSDT | short | 2026-10-23 20:18:14 | 53.5 | -5.2 | -181.3 | B2,B3,B5,B10 |
| 0 | Dec 1-18 | AVAAIUSDT | long | 2026-12-07 03:33:18 | 52.9 | -41.5 | -829.1 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 20:38:48 | 52.8 | -14.7 | -293.6 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 19:05:04 | 49.3 | -17.8 | -444.5 | B2,B3,B5,B10 |
| 750 | November | EVAAUSDT | short | 2026-11-14 18:15:50 | 48.4 | -8.2 | -163.5 | B3,B5,B10 |
| 500 | October | IRYSUSDT | short | 2026-10-23 19:05:04 | 47.4 | -16.4 | -409.5 | B3,B5,B10 |

**edge:23**: 862 labelled positions over the 4 phases (A1 0, A2.5 0, B2 25, B3 53, B5 261, B10 862); the 25 deepest by worst move (phase, month, coin, side, entry GMT+4, worst move %, backtest exit %, net $):

| phase | month | coin | side | entry GMT+4 | worst move % | backtest exit % | net $ | labels |
|---|---|---|---|---|---|---|---|---|
| 0 | October | IRYSUSDT | short | 2026-10-23 23:10:03 | 213.9 | -55.0 | -1,375.1 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 23:10:05 | 206.8 | -54.3 | -1,628.0 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 23:10:04 | 198.7 | -43.4 | -1,519.0 | B2,B3,B5,B10 |
| 500 | October | IRYSUSDT | short | 2026-10-23 23:10:05 | 197.0 | -49.5 | -1,485.7 | B2,B3,B5,B10 |
| 0 | November | EVAAUSDT | short | 2026-11-14 18:10:59 | 68.4 | -46.4 | -464.4 | B2,B3,B5,B10 |
| 250 | November | EVAAUSDT | short | 2026-11-14 18:10:59 | 68.3 | -46.2 | -462.4 | B2,B3,B5,B10 |
| 0 | October | IRYSUSDT | short | 2026-10-23 20:54:48 | 64.2 | -24.2 | -362.4 | B2,B3,B5,B10 |
| 500 | November | EVAAUSDT | short | 2026-11-14 18:10:53 | 63.0 | -11.8 | -474.2 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 20:18:14 | 61.4 | -22.6 | -566.1 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 20:18:14 | 60.9 | -22.7 | -567.3 | B2,B3,B5,B10 |
| 500 | October | AGTUSDT | short | 2026-10-17 04:35:20 | 60.6 | -10.1 | -507.1 | B2,B3,B5,B10 |
| 250 | October | AGTUSDT | short | 2026-10-17 04:35:20 | 60.6 | -10.2 | -508.4 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 20:54:51 | 60.4 | -21.3 | -425.3 | B2,B3,B5,B10 |
| 750 | October | AGTUSDT | short | 2026-10-17 04:35:20 | 59.9 | -9.8 | -489.7 | B2,B3,B5,B10 |
| 250 | Dec 1-18 | AVAAIUSDT | long | 2026-12-07 03:32:43 | 59.0 | -53.6 | -803.9 | B2,B3,B5,B10 |
| 500 | Dec 1-18 | AVAAIUSDT | long | 2026-12-07 03:32:43 | 59.0 | -53.6 | -1,072.9 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 19:05:04 | 58.3 | -26.4 | -527.7 | B2,B3,B5,B10 |
| 500 | October | IRYSUSDT | short | 2026-10-23 20:54:53 | 58.0 | -9.0 | -134.9 | B2,B3,B5,B10 |
| 0 | October | IRYSUSDT | short | 2026-10-23 19:05:04 | 56.7 | -25.1 | -628.0 | B2,B3,B5,B10 |
| 750 | Dec 1-18 | AVAAIUSDT | long | 2026-12-07 03:32:43 | 55.8 | -49.8 | -1,245.3 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 19:05:04 | 55.8 | -24.4 | -609.9 | B2,B3,B5,B10 |
| 0 | November | PORTALUSDT | long | 2026-11-28 06:46:25 | 53.8 | -51.0 | -255.0 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 20:55:41 | 53.6 | -16.3 | -163.3 | B2,B3,B5,B10 |
| 0 | Dec 1-18 | AVAAIUSDT | long | 2026-12-07 03:33:18 | 53.5 | -47.1 | -1,177.0 | B2,B3,B5,B10 |
| 500 | October | IRYSUSDT | short | 2026-10-23 19:05:04 | 52.2 | -21.5 | -537.9 | B2,B3,B5,B10 |

**edge:19**: 871 labelled positions over the 4 phases (A1 0, A2.5 0, B2 25, B3 56, B5 256, B10 871); the 25 deepest by worst move (phase, month, coin, side, entry GMT+4, worst move %, backtest exit %, net $):

| phase | month | coin | side | entry GMT+4 | worst move % | backtest exit % | net $ | labels |
|---|---|---|---|---|---|---|---|---|
| 0 | October | IRYSUSDT | short | 2026-10-23 23:10:03 | 214.2 | -55.1 | -1,377.4 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 23:10:05 | 207.1 | -54.4 | -1,632.3 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 23:10:04 | 203.4 | -45.2 | -1,581.3 | B2,B3,B5,B10 |
| 500 | October | IRYSUSDT | short | 2026-10-23 23:10:05 | 197.0 | -49.5 | -1,486.3 | B2,B3,B5,B10 |
| 250 | November | EVAAUSDT | short | 2026-11-14 18:10:59 | 68.3 | -46.2 | -462.4 | B2,B3,B5,B10 |
| 0 | November | EVAAUSDT | short | 2026-11-14 18:10:59 | 68.2 | -34.5 | -517.0 | B2,B3,B5,B10 |
| 0 | October | IRYSUSDT | short | 2026-10-23 20:54:48 | 64.2 | -24.2 | -362.4 | B2,B3,B5,B10 |
| 500 | November | EVAAUSDT | short | 2026-11-14 18:10:53 | 63.1 | -12.1 | -485.5 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 20:18:14 | 61.4 | -22.6 | -566.1 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 20:18:14 | 60.9 | -22.7 | -567.3 | B2,B3,B5,B10 |
| 500 | October | AGTUSDT | short | 2026-10-17 04:35:20 | 60.6 | -10.1 | -507.1 | B2,B3,B5,B10 |
| 250 | October | AGTUSDT | short | 2026-10-17 04:35:20 | 60.6 | -10.2 | -508.4 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 20:54:51 | 60.4 | -21.3 | -425.3 | B2,B3,B5,B10 |
| 750 | October | AGTUSDT | short | 2026-10-17 04:35:20 | 59.9 | -9.8 | -489.7 | B2,B3,B5,B10 |
| 250 | Dec 1-18 | AVAAIUSDT | long | 2026-12-07 03:32:43 | 59.0 | -53.6 | -803.9 | B2,B3,B5,B10 |
| 500 | Dec 1-18 | AVAAIUSDT | long | 2026-12-07 03:32:43 | 59.0 | -53.6 | -1,072.9 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 19:05:04 | 58.3 | -26.4 | -527.7 | B2,B3,B5,B10 |
| 500 | October | IRYSUSDT | short | 2026-10-23 20:54:53 | 58.0 | -9.0 | -134.9 | B2,B3,B5,B10 |
| 0 | October | IRYSUSDT | short | 2026-10-23 19:05:04 | 56.7 | -25.1 | -628.0 | B2,B3,B5,B10 |
| 750 | Dec 1-18 | AVAAIUSDT | long | 2026-12-07 03:32:43 | 55.8 | -49.8 | -1,245.3 | B2,B3,B5,B10 |
| 0 | November | PORTALUSDT | long | 2026-11-28 06:46:25 | 53.8 | -51.0 | -255.0 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 20:55:41 | 53.6 | -16.3 | -163.3 | B2,B3,B5,B10 |
| 0 | Dec 1-18 | AVAAIUSDT | long | 2026-12-07 03:33:18 | 53.5 | -47.1 | -1,177.0 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 19:05:04 | 53.3 | -22.4 | -672.6 | B2,B3,B5,B10 |
| 500 | October | IRYSUSDT | short | 2026-10-23 19:05:04 | 50.4 | -20.1 | -601.7 | B2,B3,B5,B10 |

**edge:32**: 433 labelled positions over the 4 phases (A1 0, A2.5 0, B2 17, B3 34, B5 118, B10 433); the 25 deepest by worst move (phase, month, coin, side, entry GMT+4, worst move %, backtest exit %, net $):

| phase | month | coin | side | entry GMT+4 | worst move % | backtest exit % | net $ | labels |
|---|---|---|---|---|---|---|---|---|
| 750 | October | IRYSUSDT | short | 2026-10-23 23:10:05 | 199.5 | -59.8 | -597.7 | B2,B3,B5,B10 |
| 0 | October | IRYSUSDT | short | 2026-10-23 23:10:05 | 198.1 | -58.3 | -583.4 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 23:10:20 | 186.9 | -52.0 | -520.3 | B2,B3,B5,B10 |
| 500 | October | IRYSUSDT | short | 2026-10-23 23:10:20 | 186.3 | -52.2 | -521.9 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 20:18:14 | 66.3 | -26.4 | -263.9 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 20:54:51 | 59.0 | -20.2 | -202.4 | B2,B3,B5,B10 |
| 500 | Dec 1-18 | AVAAIUSDT | long | 2026-12-07 03:32:43 | 58.8 | -53.5 | -267.4 | B2,B3,B5,B10 |
| 250 | Dec 1-18 | AVAAIUSDT | long | 2026-12-07 03:32:43 | 58.7 | -53.3 | -266.7 | B2,B3,B5,B10 |
| 500 | October | AGTUSDT | short | 2026-10-17 04:35:20 | 58.7 | -10.7 | -267.8 | B2,B3,B5,B10 |
| 250 | October | AGTUSDT | short | 2026-10-17 04:35:20 | 58.2 | -10.5 | -263.1 | B2,B3,B5,B10 |
| 750 | October | AGTUSDT | short | 2026-10-17 04:35:20 | 58.2 | -10.5 | -263.5 | B2,B3,B5,B10 |
| 750 | Dec 1-18 | AVAAIUSDT | long | 2026-12-07 03:32:43 | 54.9 | -48.8 | -487.9 | B2,B3,B5,B10 |
| 500 | October | IRYSUSDT | short | 2026-10-23 20:18:15 | 53.5 | -7.5 | -111.8 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 20:20:08 | 52.2 | -16.1 | -241.1 | B2,B3,B5,B10 |
| 0 | Dec 1-18 | AVAAIUSDT | long | 2026-12-07 03:34:02 | 51.5 | -44.8 | -447.7 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 19:18:30 | 50.9 | -20.5 | -204.9 | B2,B3,B5,B10 |
| 0 | October | IRYSUSDT | short | 2026-10-23 19:18:30 | 50.4 | -20.1 | -301.6 | B2,B3,B5,B10 |
| 500 | November | PORTALUSDT | long | 2026-11-28 06:51:08 | 44.5 | -41.3 | -412.6 | B3,B5,B10 |
| 750 | November | PORTALUSDT | long | 2026-11-28 06:51:08 | 44.5 | -41.1 | -411.5 | B3,B5,B10 |
| 0 | October | AGTUSDT | short | 2026-10-17 04:38:23 | 43.5 | -0.3 | -1.3 | B3,B5,B10 |
| 500 | October | IRYSUSDT | short | 2026-10-23 19:22:31 | 41.1 | -12.6 | -189.6 | B3,B5,B10 |
| 750 | Dec 1-18 | ATUSDT | long | 2026-12-13 11:50:40 | 40.6 | -36.7 | -183.7 | B3,B5,B10 |
| 500 | November | UAIUSDT | short | 2026-11-05 06:40:26 | 40.0 | -34.8 | -521.8 | B3,B5,B10 |
| 0 | November | UAIUSDT | short | 2026-11-05 06:40:26 | 39.6 | -34.4 | -344.4 | B3,B5,B10 |
| 250 | November | UAIUSDT | short | 2026-11-05 06:40:26 | 39.6 | -34.4 | -344.4 | B3,B5,B10 |

