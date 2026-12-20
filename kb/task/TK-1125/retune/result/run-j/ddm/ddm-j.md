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
| edge:0 | B2 | October | 3 / 4 / 3 / 4 | -2,216 | -3,308 | 63.0 / 15.8 / 28.1 / 27.7 | 48.3 | phase 250 (+28.1 pp) |
| edge:0 | B2 | November | 1 / 2 / 0 / 1 | -433 | -1,100 | 44.2 / 45.2 / 45.4 / 43.6 | 44.6 | phase 750 (+0.4 pp) |
| edge:0 | B2 | Dec 1-18 | 1 / 1 / 3 / 1 | -975 | -980 | 39.1 / 42.5 / 47.8 / 36.5 | 40.7 | phase 0 (+0.5 pp) |
| edge:0 | B3 | October | 5 / 6 / 6 / 6 | -2,681 | -3,039 | 69.4 / 29.2 / 29.0 / 42.9 | 48.3 | phase 250 (+14.7 pp) |
| edge:0 | B3 | November | 3 / 4 / 2 / 3 | -1,249 | -1,457 | 45.3 / 47.0 / 47.4 / 44.0 | 44.6 | phase 750 |
| edge:0 | B3 | Dec 1-18 | 3 / 3 / 6 / 4 | -1,888 | -1,472 | 43.4 / 45.9 / 51.3 / 40.6 | 40.7 | phase 500 |
| edge:0 | B5 | October | 17 / 18 / 21 / 20 | -4,380 | -5,510 | 50.0 / 20.4 / 21.3 / 42.1 | 48.3 | phase 250 (+23.4 pp) |
| edge:0 | B5 | November | 22 / 19 / 20 / 21 | -4,009 | -7,003 | 18.4 / 22.1 / 16.6 / 23.8 | 44.6 | phase 500 (+28.1 pp) |
| edge:0 | B5 | Dec 1-18 | 15 / 16 / 19 / 13 | -3,430 | -3,276 | 45.0 / 48.3 / 48.2 / 42.7 | 40.7 | phase 500 |
| edge:0 | B10 | October | 50 / 50 / 48 / 51 | -6,283 | -6,750 | 38.9 / 18.4 / 21.9 / 28.6 | 48.3 | phase 0 (+30.3 pp) |
| edge:0 | B10 | November | 80 / 78 / 67 / 80 | -6,812 | -10,682 | 25.6 / 16.6 / 14.4 / 5.9 | 44.6 | phase 750 (+38.1 pp) |
| edge:0 | B10 | Dec 1-18 | 56 / 60 / 65 / 59 | -4,915 | -7,353 | 29.4 / 26.1 / 34.2 / 31.7 | 40.7 | phase 250 (+15.7 pp) |
| edge:27 | B2 | October | 3 / 4 / 3 / 4 | -2,235 | -3,308 | 61.8 / 16.1 / 26.1 / 20.9 | 44.8 | phase 250 (+27.7 pp) |
| edge:27 | B2 | November | 1 / 2 / 0 / 1 | -431 | -1,099 | 43.8 / 42.4 / 41.7 / 42.2 | 42.7 | phase 500 (+1.0 pp) |
| edge:27 | B2 | Dec 1-18 | 1 / 1 / 3 / 1 | -975 | -980 | 39.8 / 45.8 / 52.6 / 37.3 | 42.7 | phase 0 (+0.5 pp) |
| edge:27 | B3 | October | 5 / 7 / 7 / 7 | -2,918 | -3,443 | 68.6 / 28.7 / 26.8 / 35.6 | 44.8 | phase 250 (+15.1 pp) |
| edge:27 | B3 | November | 3 / 4 / 2 / 3 | -1,232 | -1,517 | 44.8 / 44.2 / 43.7 / 42.6 | 42.7 | phase 750 |
| edge:27 | B3 | Dec 1-18 | 3 / 3 / 6 / 4 | -1,896 | -1,472 | 44.1 / 49.2 / 56.1 / 41.5 | 42.7 | phase 0 |
| edge:27 | B5 | October | 16 / 18 / 21 / 20 | -4,667 | -5,653 | 51.0 / 18.5 / 21.1 / 36.6 | 44.8 | phase 250 (+25.3 pp) |
| edge:27 | B5 | November | 21 / 18 / 20 / 20 | -3,915 | -7,187 | 18.0 / 15.8 / 13.3 / 20.1 | 42.7 | phase 500 (+29.3 pp) |
| edge:27 | B5 | Dec 1-18 | 16 / 17 / 19 / 14 | -3,990 | -3,844 | 46.5 / 51.1 / 51.0 / 44.4 | 42.7 | phase 500 (+1.1 pp) |
| edge:27 | B10 | October | 50 / 51 / 48 / 53 | -6,585 | -6,908 | 39.3 / 18.5 / 22.4 / 25.7 | 44.8 | phase 0 (+28.8 pp) |
| edge:27 | B10 | November | 78 / 75 / 71 / 75 | -7,248 | -10,880 | 22.1 / 20.5 / 9.9 / 2.9 | 42.7 | phase 750 (+39.6 pp) |
| edge:27 | B10 | Dec 1-18 | 55 / 66 / 70 / 65 | -4,995 | -8,345 | 27.3 / 18.7 / 27.5 / 32.0 | 42.7 | phase 250 (+26.3 pp) |
| edge:31 | B2 | October | 3 / 4 / 3 / 4 | -2,190 | -3,113 | 63.7 / 18.6 / 30.5 / 33.4 | 53.0 | phase 250 (+29.1 pp) |
| edge:31 | B2 | November | 1 / 2 / 0 / 1 | -422 | -1,100 | 38.0 / 45.1 / 46.3 / 42.2 | 43.9 | phase 250 (+0.7 pp) |
| edge:31 | B2 | Dec 1-18 | 1 / 1 / 2 / 1 | -883 | -980 | 42.0 / 46.5 / 48.2 / 40.5 | 45.0 | phase 0 (+1.5 pp) |
| edge:31 | B3 | October | 5 / 6 / 6 / 6 | -2,731 | -3,122 | 70.7 / 32.7 / 31.0 / 46.2 | 53.0 | phase 500 (+15.7 pp) |
| edge:31 | B3 | November | 4 / 3 / 1 / 3 | -1,035 | -1,565 | 38.7 / 46.8 / 47.1 / 41.5 | 43.9 | phase 750 (+1.1 pp) |
| edge:31 | B3 | Dec 1-18 | 3 / 3 / 5 / 4 | -1,794 | -1,471 | 46.3 / 50.0 / 51.7 / 44.5 | 45.0 | phase 500 |
| edge:31 | B5 | October | 15 / 17 / 19 / 18 | -4,544 | -5,275 | 53.1 / 31.5 / 24.6 / 44.8 | 53.0 | phase 500 (+22.1 pp) |
| edge:31 | B5 | November | 25 / 20 / 22 / 24 | -4,619 | -7,296 | 21.5 / 21.5 / 18.7 / 24.5 | 43.9 | phase 500 (+26.5 pp) |
| edge:31 | B5 | Dec 1-18 | 15 / 15 / 16 / 12 | -3,615 | -3,323 | 49.4 / 51.3 / 48.0 / 47.2 | 45.0 | phase 500 (+0.9 pp) |
| edge:31 | B10 | October | 45 / 47 / 50 / 52 | -6,384 | -6,548 | 44.3 / 27.4 / 25.7 / 29.1 | 53.0 | phase 750 (+29.2 pp) |
| edge:31 | B10 | November | 79 / 74 / 62 / 74 | -7,143 | -10,572 | 23.6 / 15.9 / 19.6 / 9.6 | 43.9 | phase 750 (+33.0 pp) |
| edge:31 | B10 | Dec 1-18 | 56 / 60 / 63 / 60 | -4,759 | -7,738 | 37.7 / 26.7 / 30.9 / 27.2 | 45.0 | phase 250 (+19.8 pp) |
| edge:23 | B2 | October | 3 / 4 / 3 / 4 | -2,613 | -3,552 | 61.0 / 17.5 / 23.4 / 30.9 | 49.6 | phase 250 (+25.1 pp) |
| edge:23 | B2 | November | 2 / 1 / 0 / 1 | -480 | -604 | 35.3 / 45.7 / 46.7 / 43.1 | 44.6 | phase 250 (+0.4 pp) |
| edge:23 | B2 | Dec 1-18 | 1 / 2 / 3 / 1 | -1,264 | -1,838 | 38.6 / 49.5 / 55.3 / 37.1 | 44.0 | phase 0 (+0.5 pp) |
| edge:23 | B3 | October | 6 / 6 / 5 / 7 | -3,556 | -3,718 | 61.2 / 35.8 / 30.4 / 41.0 | 49.6 | phase 750 (+14.8 pp) |
| edge:23 | B3 | November | 4 / 3 / 1 / 3 | -1,262 | -1,292 | 36.4 / 47.3 / 49.3 / 42.9 | 44.6 | phase 750 (+0.1 pp) |
| edge:23 | B3 | Dec 1-18 | 3 / 5 / 6 / 4 | -2,805 | -2,668 | 44.2 / 52.7 / 59.7 / 42.7 | 44.0 | phase 250 |
| edge:23 | B5 | October | 19 / 20 / 22 / 21 | -5,555 | -6,888 | 40.2 / 8.4 / 19.5 / 39.6 | 49.6 | phase 250 (+34.3 pp) |
| edge:23 | B5 | November | 27 / 21 / 24 / 23 | -5,328 | -8,741 | -1.3 / 21.1 / 13.4 / 15.6 | 44.6 | phase 0 (+36.7 pp) |
| edge:23 | B5 | Dec 1-18 | 20 / 20 / 20 / 20 | -5,285 | -5,747 | 46.7 / 53.2 / 53.9 / 42.0 | 44.0 | phase 500 (+0.7 pp) |
| edge:23 | B10 | October | 56 / 61 / 53 / 58 | -7,750 | -8,888 | 29.7 / 3.0 / 11.4 / 25.1 | 49.6 | phase 250 (+39.6 pp) |
| edge:23 | B10 | November | 92 / 88 / 77 / 80 | -8,871 | -12,991 | 12.8 / 17.2 / 10.9 / 1.2 | 44.6 | phase 750 (+41.8 pp) |
| edge:23 | B10 | Dec 1-18 | 57 / 69 / 69 / 71 | -6,666 | -9,310 | 35.7 / 28.1 / 35.0 / 33.7 | 44.0 | phase 250 (+20.9 pp) |
| edge:19 | B2 | October | 3 / 4 / 3 / 4 | -2,676 | -3,798 | 58.7 / 17.8 / 18.0 / 22.0 | 45.5 | phase 250 (+26.3 pp) |
| edge:19 | B2 | November | 2 / 1 / 0 / 1 | -439 | -602 | 37.6 / 45.0 / 48.7 / 44.7 | 45.7 | phase 250 (+0.9 pp) |
| edge:19 | B2 | Dec 1-18 | 1 / 2 / 3 / 1 | -1,241 | -1,838 | 40.5 / 48.9 / 56.4 / 33.9 | 44.7 | phase 0 (+0.5 pp) |
| edge:19 | B3 | October | 6 / 6 / 6 / 8 | -3,667 | -3,799 | 59.4 / 37.4 / 25.3 / 31.4 | 45.5 | phase 750 (+15.4 pp) |
| edge:19 | B3 | November | 4 / 4 / 1 / 3 | -1,146 | -1,840 | 38.7 / 27.7 / 51.4 / 44.6 | 45.7 | phase 250 (+18.2 pp) |
| edge:19 | B3 | Dec 1-18 | 3 / 5 / 6 / 4 | -2,782 | -2,668 | 46.1 / 52.1 / 60.7 / 39.5 | 44.7 | phase 250 |
| edge:19 | B5 | October | 19 / 20 / 22 / 20 | -5,887 | -6,982 | 29.2 / 13.5 / 8.0 / 23.9 | 45.5 | phase 0 (+35.2 pp) |
| edge:19 | B5 | November | 26 / 21 / 24 / 23 | -5,511 | -9,439 | 2.8 / 15.7 / 13.7 / 9.7 | 45.7 | phase 750 (+35.7 pp) |
| edge:19 | B5 | Dec 1-18 | 18 / 19 / 21 / 22 | -5,307 | -6,346 | 51.1 / 53.9 / 54.9 / 37.9 | 44.7 | phase 500 (+1.8 pp) |
| edge:19 | B10 | October | 56 / 61 / 55 / 60 | -8,191 | -9,248 | 32.9 / 5.5 / 7.8 / 18.6 | 45.5 | phase 250 (+38.6 pp) |
| edge:19 | B10 | November | 88 / 85 / 78 / 79 | -9,092 | -13,368 | 14.1 / 15.8 / 7.9 / -4.7 | 45.7 | phase 750 (+50.1 pp) |
| edge:19 | B10 | Dec 1-18 | 60 / 75 / 72 / 74 | -6,859 | -10,031 | 28.2 / 23.4 / 33.6 / 34.1 | 44.7 | phase 250 (+25.0 pp) |
| edge:32 | B2 | October | 2 / 2 / 2 / 4 | -823 | -1,225 | 45.2 / 23.9 / 25.6 / 26.9 | 40.8 | phase 750 (+16.5 pp) |
| edge:32 | B2 | November | 0 / 1 / 1 / 1 | -211 | -1,225 | 30.0 / 31.9 / 35.5 / 28.2 | 31.0 | phase 750 (+1.0 pp) |
| edge:32 | B2 | Dec 1-18 | 1 / 1 / 1 / 1 | -358 | -368 | 22.3 / 24.0 / 33.3 / 23.1 | 23.4 | phase 0 (+0.4 pp) |
| edge:32 | B3 | October | 4 / 3 / 3 / 5 | -1,045 | -1,212 | 47.4 / 29.0 / 29.3 / 37.7 | 40.8 | phase 250 (+9.2 pp) |
| edge:32 | B3 | November | 2 / 2 / 3 / 4 | -863 | -1,374 | 29.9 / 32.1 / 36.8 / 28.9 | 31.0 | phase 750 (+0.3 pp) |
| edge:32 | B3 | Dec 1-18 | 2 / 2 / 2 / 2 | -524 | -404 | 24.0 / 24.8 / 34.2 / 25.0 | 23.4 | phase 250 |
| edge:32 | B5 | October | 11 / 9 / 10 / 12 | -1,887 | -2,437 | 37.2 / 21.6 / 24.4 / 35.7 | 40.8 | phase 250 (+16.6 pp) |
| edge:32 | B5 | November | 13 / 10 / 13 / 13 | -1,596 | -3,317 | 13.7 / 24.6 / 24.5 / 18.8 | 31.0 | phase 0 (+16.3 pp) |
| edge:32 | B5 | Dec 1-18 | 5 / 8 / 7 / 5 | -911 | -807 | 27.2 / 24.0 / 30.0 / 25.7 | 23.4 | phase 500 (+3.1 pp) |
| edge:32 | B10 | October | 30 / 27 / 36 / 32 | -2,592 | -3,038 | 34.3 / 17.2 / 17.4 / 31.7 | 40.8 | phase 250 (+21.0 pp) |
| edge:32 | B10 | November | 47 / 42 / 41 / 43 | -2,431 | -4,756 | 12.7 / 14.3 / 18.7 / 18.1 | 31.0 | phase 250 (+17.7 pp) |
| edge:32 | B10 | Dec 1-18 | 25 / 34 / 32 / 33 | -1,441 | -3,064 | 10.3 / 16.5 / 17.5 / 14.9 | 23.4 | phase 500 (+15.7 pp) |

**Labelled positions, all three months, per phase (phase 0 / 250 / 500 / 750):**

| book | margin call (cross, mmr 1 %) | margin call (cross, mmr 2.5 %) | liquidated at 2× | liquidated at 3× | liquidated at 5× | liquidated at 10× |
|---|---|---|---|---|---|---|
| edge:0 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 | 5 / 7 / 6 / 6 | 11 / 13 / 14 / 13 | 54 / 53 / 60 / 54 | 186 / 188 / 180 / 190 |
| edge:27 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 | 5 / 7 / 6 / 6 | 11 / 14 / 15 / 14 | 53 / 53 / 60 / 54 | 183 / 192 / 189 / 193 |
| edge:31 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 | 5 / 7 / 5 / 6 | 12 / 12 / 12 / 13 | 55 / 52 / 57 / 54 | 180 / 181 / 175 / 186 |
| edge:23 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 | 6 / 7 / 6 / 6 | 13 / 14 / 12 / 14 | 66 / 61 / 66 / 64 | 205 / 218 / 199 / 209 |
| edge:19 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 | 6 / 7 / 6 / 6 | 13 / 15 / 13 / 15 | 63 / 60 / 67 / 65 | 204 / 221 / 205 / 213 |
| edge:32 | 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 | 3 / 4 / 4 / 6 | 8 / 7 / 8 / 11 | 29 / 27 / 30 / 30 | 102 / 103 / 109 / 108 |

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

**edge:0**: 744 labelled positions over the 4 phases (A1 0, A2.5 0, B2 24, B3 51, B5 221, B10 744); the 25 deepest by worst move (phase, month, coin, side, entry GMT+4, worst move %, backtest exit %, net $):

| phase | month | coin | side | entry GMT+4 | worst move % | backtest exit % | net $ | labels |
|---|---|---|---|---|---|---|---|---|
| 0 | October | IRYSUSDT | short | 2026-10-23 23:10:03 | 206.3 | -62.7 | -1,253.8 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 23:10:05 | 205.9 | -63.2 | -1,263.1 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 23:10:04 | 201.3 | -48.8 | -1,218.7 | B2,B3,B5,B10 |
| 500 | October | IRYSUSDT | short | 2026-10-23 23:10:05 | 199.3 | -59.1 | -1,181.4 | B2,B3,B5,B10 |
| 0 | November | EVAAUSDT | long | 2026-10-29 12:49:34 | 68.2 | -30.5 | -458.1 | B2,B3,B5,B10 |
| 250 | November | EVAAUSDT | long | 2026-10-31 06:51:33 | 68.1 | -30.7 | -461.1 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 20:18:14 | 66.9 | -26.8 | -536.4 | B2,B3,B5,B10 |
| 500 | Dec 1-18 | EVAAUSDT | short | 2026-10-29 10:01:01 | 65.0 | -5.0 | -247.3 | B2,B3,B5,B10 |
| 0 | October | IRYSUSDT | short | 2026-10-23 20:54:48 | 64.2 | -24.1 | -241.5 | B2,B3,B5,B10 |
| 500 | Dec 1-18 | AGTUSDT | short | 2026-10-17 04:35:20 | 60.0 | -5.8 | -491.0 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 20:54:51 | 59.9 | -20.9 | -417.6 | B2,B3,B5,B10 |
| 250 | November | AGTUSDT | short | 2026-10-17 04:35:20 | 59.7 | -9.0 | -449.7 | B2,B3,B5,B10 |
| 750 | November | AGTUSDT | short | 2026-10-17 04:35:20 | 59.2 | -7.4 | -407.2 | B2,B3,B5,B10 |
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
| 750 | Dec 1-18 | EVAAUSDT | short | 2026-10-29 10:05:01 | 48.4 | -4.2 | -166.1 | B3,B5,B10 |

**edge:27**: 757 labelled positions over the 4 phases (A1 0, A2.5 0, B2 24, B3 54, B5 220, B10 757); the 25 deepest by worst move (phase, month, coin, side, entry GMT+4, worst move %, backtest exit %, net $):

| phase | month | coin | side | entry GMT+4 | worst move % | backtest exit % | net $ | labels |
|---|---|---|---|---|---|---|---|---|
| 0 | October | IRYSUSDT | short | 2026-10-23 23:10:03 | 206.5 | -62.8 | -1,255.7 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 23:10:05 | 206.2 | -63.3 | -1,266.5 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 23:10:04 | 201.4 | -48.8 | -1,220.7 | B2,B3,B5,B10 |
| 500 | October | IRYSUSDT | short | 2026-10-23 23:10:05 | 199.3 | -59.1 | -1,182.0 | B2,B3,B5,B10 |
| 0 | November | EVAAUSDT | long | 2026-10-29 12:49:34 | 68.2 | -22.7 | -454.6 | B2,B3,B5,B10 |
| 250 | November | EVAAUSDT | short | 2026-10-31 06:15:20 | 68.1 | -15.0 | -449.5 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 20:18:14 | 66.9 | -26.8 | -536.4 | B2,B3,B5,B10 |
| 500 | Dec 1-18 | EVAAUSDT | short | 2026-10-29 10:01:01 | 65.0 | -5.0 | -247.3 | B2,B3,B5,B10 |
| 0 | October | IRYSUSDT | short | 2026-10-23 20:54:48 | 64.2 | -24.1 | -241.5 | B2,B3,B5,B10 |
| 500 | Dec 1-18 | AGTUSDT | short | 2026-10-17 04:35:20 | 60.0 | -4.8 | -387.1 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 20:54:51 | 59.9 | -20.9 | -417.6 | B2,B3,B5,B10 |
| 250 | November | AGTUSDT | short | 2026-10-17 04:35:20 | 59.7 | -9.0 | -449.7 | B2,B3,B5,B10 |
| 750 | November | AGTUSDT | short | 2026-10-17 04:35:20 | 59.2 | -7.4 | -407.2 | B2,B3,B5,B10 |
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
| 750 | Dec 1-18 | EVAAUSDT | short | 2026-10-29 10:05:01 | 48.4 | -5.2 | -183.3 | B3,B5,B10 |

**edge:31**: 722 labelled positions over the 4 phases (A1 0, A2.5 0, B2 23, B3 49, B5 218, B10 722); the 25 deepest by worst move (phase, month, coin, side, entry GMT+4, worst move %, backtest exit %, net $):

| phase | month | coin | side | entry GMT+4 | worst move % | backtest exit % | net $ | labels |
|---|---|---|---|---|---|---|---|---|
| 0 | October | IRYSUSDT | short | 2026-10-23 23:10:03 | 206.3 | -57.1 | -1,141.8 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 23:10:05 | 205.9 | -56.9 | -1,138.4 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 23:10:04 | 201.3 | -45.9 | -1,146.6 | B2,B3,B5,B10 |
| 500 | October | IRYSUSDT | short | 2026-10-23 23:10:05 | 199.3 | -53.5 | -1,071.1 | B2,B3,B5,B10 |
| 0 | October | IRYSUSDT | short | 2026-10-23 20:37:09 | 86.6 | -40.1 | -601.4 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 20:37:15 | 72.6 | -29.9 | -447.7 | B2,B3,B5,B10 |
| 0 | November | EVAAUSDT | long | 2026-10-29 12:49:34 | 68.2 | -31.8 | -476.6 | B2,B3,B5,B10 |
| 250 | November | EVAAUSDT | long | 2026-10-29 12:48:32 | 68.1 | -32.0 | -480.1 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 20:18:14 | 66.0 | -6.7 | -233.7 | B2,B3,B5,B10 |
| 500 | October | IRYSUSDT | short | 2026-10-23 20:37:15 | 63.7 | -22.9 | -229.4 | B2,B3,B5,B10 |
| 500 | Dec 1-18 | AGTUSDT | short | 2026-10-17 04:35:20 | 60.0 | -6.2 | -463.6 | B2,B3,B5,B10 |
| 250 | November | AGTUSDT | short | 2026-10-17 04:35:20 | 59.7 | -6.0 | -362.6 | B2,B3,B5,B10 |
| 750 | November | AGTUSDT | short | 2026-10-17 04:35:20 | 59.2 | -6.7 | -366.5 | B2,B3,B5,B10 |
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
| 750 | Dec 1-18 | EVAAUSDT | short | 2026-10-29 10:05:01 | 48.4 | -4.1 | -164.2 | B3,B5,B10 |
| 500 | October | IRYSUSDT | short | 2026-10-23 19:05:04 | 47.4 | -16.4 | -409.5 | B3,B5,B10 |

**edge:23**: 831 labelled positions over the 4 phases (A1 0, A2.5 0, B2 25, B3 53, B5 257, B10 831); the 25 deepest by worst move (phase, month, coin, side, entry GMT+4, worst move %, backtest exit %, net $):

| phase | month | coin | side | entry GMT+4 | worst move % | backtest exit % | net $ | labels |
|---|---|---|---|---|---|---|---|---|
| 0 | October | IRYSUSDT | short | 2026-10-23 23:10:03 | 213.9 | -55.0 | -1,375.1 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 23:10:05 | 206.8 | -54.3 | -1,628.0 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 23:10:04 | 198.7 | -43.4 | -1,519.0 | B2,B3,B5,B10 |
| 500 | October | IRYSUSDT | short | 2026-10-23 23:10:05 | 197.0 | -49.5 | -1,485.7 | B2,B3,B5,B10 |
| 0 | November | EVAAUSDT | short | 2026-10-29 12:43:15 | 68.4 | -22.4 | -447.2 | B2,B3,B5,B10 |
| 250 | November | EVAAUSDT | short | 2026-10-29 16:19:56 | 68.3 | -30.8 | -462.0 | B2,B3,B5,B10 |
| 0 | October | IRYSUSDT | short | 2026-10-23 20:54:48 | 64.2 | -24.2 | -362.4 | B2,B3,B5,B10 |
| 500 | Dec 1-18 | EVAAUSDT | short | 2026-10-29 10:01:01 | 63.0 | -6.7 | -471.4 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 20:18:14 | 61.4 | -22.6 | -566.1 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 20:18:14 | 60.9 | -22.7 | -567.3 | B2,B3,B5,B10 |
| 500 | Dec 1-18 | AGTUSDT | short | 2026-10-17 04:35:20 | 60.6 | -7.1 | -534.1 | B2,B3,B5,B10 |
| 250 | Dec 1-18 | AGTUSDT | short | 2026-10-17 04:35:20 | 60.6 | -6.8 | -479.3 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 20:54:51 | 60.4 | -21.3 | -425.3 | B2,B3,B5,B10 |
| 750 | November | AGTUSDT | short | 2026-10-17 04:35:20 | 59.9 | -9.0 | -497.2 | B2,B3,B5,B10 |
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

**edge:19**: 843 labelled positions over the 4 phases (A1 0, A2.5 0, B2 25, B3 56, B5 255, B10 843); the 25 deepest by worst move (phase, month, coin, side, entry GMT+4, worst move %, backtest exit %, net $):

| phase | month | coin | side | entry GMT+4 | worst move % | backtest exit % | net $ | labels |
|---|---|---|---|---|---|---|---|---|
| 0 | October | IRYSUSDT | short | 2026-10-23 23:10:03 | 214.2 | -55.1 | -1,377.4 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 23:10:05 | 207.1 | -54.4 | -1,632.3 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 23:10:04 | 203.4 | -45.2 | -1,581.3 | B2,B3,B5,B10 |
| 500 | October | IRYSUSDT | short | 2026-10-23 23:10:05 | 197.0 | -49.5 | -1,486.3 | B2,B3,B5,B10 |
| 250 | November | EVAAUSDT | long | 2026-10-29 12:49:34 | 68.3 | -30.6 | -458.5 | B2,B3,B5,B10 |
| 0 | November | EVAAUSDT | short | 2026-10-29 12:43:15 | 68.2 | -20.0 | -499.8 | B2,B3,B5,B10 |
| 0 | October | IRYSUSDT | short | 2026-10-23 20:54:48 | 64.2 | -24.2 | -362.4 | B2,B3,B5,B10 |
| 500 | Dec 1-18 | EVAAUSDT | short | 2026-10-29 10:01:01 | 63.1 | -6.9 | -482.7 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 20:18:14 | 61.4 | -22.6 | -566.1 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 20:18:14 | 60.9 | -22.7 | -567.3 | B2,B3,B5,B10 |
| 500 | Dec 1-18 | AGTUSDT | short | 2026-10-17 04:35:20 | 60.6 | -5.8 | -434.0 | B2,B3,B5,B10 |
| 250 | Dec 1-18 | AGTUSDT | short | 2026-10-17 04:35:20 | 60.6 | -5.4 | -433.6 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 20:54:51 | 60.4 | -21.3 | -425.3 | B2,B3,B5,B10 |
| 750 | November | AGTUSDT | short | 2026-10-17 04:35:20 | 59.9 | -7.0 | -420.1 | B2,B3,B5,B10 |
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

**edge:32**: 422 labelled positions over the 4 phases (A1 0, A2.5 0, B2 17, B3 34, B5 116, B10 422); the 25 deepest by worst move (phase, month, coin, side, entry GMT+4, worst move %, backtest exit %, net $):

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
| 500 | November | AGTUSDT | short | 2026-10-17 04:35:20 | 58.7 | -10.2 | -510.9 | B2,B3,B5,B10 |
| 250 | November | AGTUSDT | short | 2026-10-17 04:35:20 | 58.2 | -4.7 | -260.3 | B2,B3,B5,B10 |
| 750 | November | AGTUSDT | short | 2026-10-17 04:35:20 | 58.2 | -3.2 | -161.8 | B2,B3,B5,B10 |
| 750 | Dec 1-18 | AVAAIUSDT | long | 2026-12-07 03:32:43 | 54.9 | -48.8 | -487.9 | B2,B3,B5,B10 |
| 500 | October | IRYSUSDT | short | 2026-10-23 20:18:15 | 53.5 | -7.5 | -111.8 | B2,B3,B5,B10 |
| 250 | October | IRYSUSDT | short | 2026-10-23 20:20:08 | 52.2 | -16.1 | -241.1 | B2,B3,B5,B10 |
| 0 | Dec 1-18 | AVAAIUSDT | long | 2026-12-07 03:34:02 | 51.5 | -44.8 | -447.7 | B2,B3,B5,B10 |
| 750 | October | IRYSUSDT | short | 2026-10-23 19:18:30 | 50.9 | -20.5 | -204.9 | B2,B3,B5,B10 |
| 0 | October | IRYSUSDT | short | 2026-10-23 19:18:30 | 50.4 | -20.1 | -301.6 | B2,B3,B5,B10 |
| 500 | November | PORTALUSDT | long | 2026-11-28 06:51:08 | 44.5 | -41.3 | -412.6 | B3,B5,B10 |
| 750 | November | PORTALUSDT | long | 2026-11-28 06:51:08 | 44.5 | -41.1 | -411.5 | B3,B5,B10 |
| 0 | November | AGTUSDT | short | 2026-10-17 04:38:23 | 43.5 | 3.3 | 32.9 | B3,B5,B10 |
| 500 | October | IRYSUSDT | short | 2026-10-23 19:22:31 | 41.1 | -12.6 | -189.6 | B3,B5,B10 |
| 750 | Dec 1-18 | ATUSDT | long | 2026-12-13 11:50:40 | 40.6 | -36.7 | -183.7 | B3,B5,B10 |
| 500 | November | UAIUSDT | short | 2026-11-05 06:40:26 | 40.0 | -34.8 | -521.8 | B3,B5,B10 |
| 0 | November | UAIUSDT | short | 2026-11-05 06:40:26 | 39.6 | -34.4 | -344.4 | B3,B5,B10 |
| 250 | November | UAIUSDT | short | 2026-11-05 06:40:26 | 39.6 | -34.4 | -344.4 | B3,B5,B10 |

