# TK-1125 retune run I — the drawdown, realised and marked (D1 – D7 of the turbo-critic list; tune months only)

Every number comes from the engine's `--marks` run of the books below (the kept windows of the stored rules, 4 phases, the tune months). **Each calendar month restarts at 0** (the owner: «не мы пока считаем по месяцам. с обнулением»); there is no continuous 79-day series in this document. D0 = 10 000 $; % of peak = on the book's OWN peak open notional (max over the 4 phases and 3 months). A position open across a month boundary keeps its marks in both months (its entry price stays the entry price). The engine marks at the 1-s close of the tape (D1 close) and at the worst print inside the second (D1 worst print: the lowest print of a long, the highest of a short).

Books: `2004` = run-H best (= run-I edge:0); `2010` = run-H rank 7 (run-H cell 18); `2012` = centre s2:3916; `0` = ctrl:0 (live R3); `1` = ctrl:1 (live R2); `2000` = run-I best (edge:36).

**Check against the book (600 s): the engine's realised drawdown at 1-s resolution against the book's `dd`: 72 of 72 (cell, phase, month) rows equal (positions and drawdown to 0.005 $); largest difference 0.0000 $** (the book's `dd` steps at each exit event, the marks' realised series at each second: two exits of opposite sign in one second may differ).

## D1 / D2 — the drawdown per calendar month, each month from 0 (% of D0 = 10 000 $; median over the 4 phases and the WORST phase)

Columns: D2 = realised drawdown (the series of closed positions at 1-s resolution; FIX 1: realised, median phase, each month from 0 — **a floor**); D1 close = the marked drawdown with every open lot marked at the 1-s close; D1 worst = the same with the worst print of the second. Worst phase = the phase with the largest D1 worst print drawdown of that month.

| book | peak open $ | October: D2 realised, median (worst phase) | October: D1 close, median (worst) | October: D1 worst print, median (worst phase) | October: D1 worst phase, % of peak open | November: D2 realised, median (worst phase) | November: D1 close, median (worst) | November: D1 worst print, median (worst phase) | November: D1 worst phase, % of peak open | Dec 1-18: D2 realised, median (worst phase) | Dec 1-18: D1 close, median (worst) | Dec 1-18: D1 worst print, median (worst phase) | Dec 1-18: D1 worst phase, % of peak open | the worst phase of the three months (D1 worst print) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `2004` run-H best (= run-I edge:0) | 5,000 | 9.68 (12.28, ph 750) | 23.39 (27.39) | 23.52 (27.56, ph 750) | 55.1 | 5.96 (6.55, ph 750) | 8.41 (10.51) | 8.82 (11.39, ph 750) | 22.8 | 4.60 (7.40, ph 750) | 5.75 (8.23) | 5.88 (8.24, ph 750) | 16.5 | 2,756 $ = 27.56 % of D0 = 55.1 % of peak (October, phase 750) |
| `2010` run-H rank 7 (run-H cell 18) | 5,000 | 10.96 (11.96, ph 750) | 21.10 (22.69) | 21.17 (22.79, ph 750) | 45.6 | 4.66 (5.31, ph 750) | 7.80 (8.59) | 8.44 (9.13, ph 500) | 18.3 | 4.21 (7.26, ph 0) | 4.66 (8.18) | 4.95 (8.35, ph 0) | 16.7 | 2,279 $ = 22.79 % of D0 = 45.6 % of peak (October, phase 750) |
| `2012` centre s2:3916 | 5,000 | 4.07 (4.94, ph 500) | 7.95 (8.73) | 9.04 (9.93, ph 0) | 19.9 | 3.65 (3.93, ph 750) | 8.11 (11.79) | 8.65 (12.47, ph 250) | 24.9 | 2.67 (5.48, ph 0) | 3.37 (6.79) | 3.53 (8.66, ph 0) | 17.3 | 1,247 $ = 12.47 % of D0 = 24.9 % of peak (November, phase 250) |
| `0` ctrl:0 (live R3) | 9,000 | 4.84 (5.41, ph 0) | 5.98 (6.19) | 6.47 (6.95, ph 500) | 7.7 | 6.58 (7.51, ph 250) | 8.55 (10.04) | 9.03 (10.53, ph 250) | 11.7 | 7.15 (10.14, ph 0) | 8.42 (11.40) | 9.26 (11.92, ph 0) | 13.2 | 1,192 $ = 11.92 % of D0 = 13.2 % of peak (Dec 1-18, phase 0) |
| `1` ctrl:1 (live R2) | 9,000 | 4.88 (5.01, ph 750) | 6.26 (7.26) | 7.10 (8.08, ph 500) | 9.0 | 8.24 (9.01, ph 0) | 10.55 (11.75) | 11.02 (12.38, ph 250) | 13.8 | 5.53 (8.78, ph 0) | 7.41 (10.04) | 8.38 (10.56, ph 0) | 11.7 | 1,238 $ = 12.38 % of D0 = 13.8 % of peak (November, phase 250) |
| `2000` run-I best (edge:36) | 8,000 | 22.98 (24.31, ph 500) | 52.13 (54.80) | 52.43 (55.12, ph 750) | 68.9 | 13.12 (14.44, ph 250) | 14.79 (16.92) | 15.25 (17.00, ph 250) | 21.3 | 11.62 (12.92, ph 0) | 12.61 (13.30) | 12.63 (13.32, ph 0) | 16.6 | 5,512 $ = 55.12 % of D0 = 68.9 % of peak (October, phase 750) |

## D3 — the worst instant: U_min = the lowest sum of the marks of the open lots (unrealised result), the worst print of the second (each month from 0; the worst of 3 months × 4 phases per book)

| book | month, phase | second | coins (symbol:lots) | lots open | open notional $ | U_min $ | % of D0 | % of that notional | % of peak open |
|---|---|---|---|---|---|---|---|---|---|
| `2004` run-H best (= run-I edge:0) | October, phase 750 | 2026-10-23 19:23:56 UTC | AGTUSDT:1|IRYSUSDT:2|QUSDT:3|XNYUSDT:2 | 8 | 4,000 | -2,126 | -21.26 | -53.16 | -42.5 |
| `2010` run-H rank 7 (run-H cell 18) | October, phase 750 | 2026-10-23 19:23:56 UTC | IRYSUSDT:2|QUSDT:2|XNYUSDT:2 | 6 | 3,000 | -2,051 | -20.51 | -68.36 | -41.0 |
| `2012` centre s2:3916 | November, phase 250 | 2026-11-28 02:00:19 UTC | PORTALUSDT:8 | 8 | 4,000 | -1,234 | -12.34 | -30.84 | -24.7 |
| `0` ctrl:0 (live R3) | November, phase 250 | 2026-11-28 02:00:19 UTC | PORTALUSDT:5 | 5 | 2,500 | -755 | -7.55 | -30.20 | -8.4 |
| `1` ctrl:1 (live R2) | November, phase 250 | 2026-11-28 02:00:19 UTC | PORTALUSDT:7 | 7 | 3,500 | -1,102 | -11.02 | -31.49 | -12.2 |
| `2000` run-I best (edge:36) | October, phase 0 | 2026-10-23 19:23:56 UTC | AGTUSDT:3|IRYSUSDT:4|QUSDT:5|XNYUSDT:3 | 15 | 7,500 | -4,350 | -43.50 | -58.01 | -54.4 |

## D4 — the adverse move of each position (the engine's `mae`: the worst print against the entry before the exit, in % of the entry notional; a position's value = the mean over its lots, equal lots)

Counts of positions beyond −10 / −20 / −33 / −50 / −100 % of notional (≙ liquidated at an isolated 10× / 5× / 3× / 2× / 1×; maintenance margin ignored, so these are the earliest liquidation moves; for a short the −100 % is the price doubling). Median over the 4 phases; the worst phase is the one with the deepest single position.

| book | positions per phase (median) | p50 % | p90 % | p99 % | max % (the deepest position of the 4 phases) | deepest single lot % | beyond −10 % | beyond −20 % | beyond −33 % | beyond −50 % | beyond −100 % (a short at 1× isolated is gone) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| `2004` run-H best (= run-I edge:0) | 874 | -1.72 | -10.43 | -28.98 | -199.5 (phase 750) | -210.3 | 89 (96) | 26 (28) | 7 (9) | 4 (6) | 1 (1) |
| `2010` run-H rank 7 (run-H cell 18) | 828 | -1.68 | -8.81 | -27.03 | -199.5 (phase 750) | -210.3 | 70 (74) | 18 (19) | 6 (8) | 3 (5) | 1 (1) |
| `2012` centre s2:3916 | 607 | -1.38 | -7.36 | -19.55 | -44.4 (phase 250) | -44.4 | 36 (39) | 6 (6) | 1 (1) | 0 (0) | 0 (0) |
| `0` ctrl:0 (live R3) | 1654 | -0.69 | -4.40 | -17.16 | -38.2 (phase 250) | -39.4 | 50 (53) | 11 (11) | 2 (3) | 0 (0) | 0 (0) |
| `1` ctrl:1 (live R2) | 1804 | -0.72 | -4.47 | -15.25 | -38.2 (phase 250) | -39.4 | 55 (57) | 9 (11) | 2 (3) | 0 (0) | 0 (0) |
| `2000` run-I best (edge:36) | 1557 | -1.70 | -10.02 | -30.34 | -206.3 (phase 0) | -217.1 | 156 (157) | 42 (44) | 10 (12) | 5 (5) | 1 (1) |

The five count columns: median over the phases (the most in any phase).

## D5 — the smallest deposit that never falls below the maintenance margin (profits are not a cushion: D_min = max over time of [−U(t) + mmr × N(t)], U = the marked result of the open lots at the worst print, N = the open notional)

| book | D_min at mmr 1 % $ | % of D0 | L_max = peak open / D_min × | D_min at mmr 2.5 % $ | % of D0 | L_max × |
|---|---|---|---|---|---|---|
| `2004` run-H best (= run-I edge:0) | 2,166 (October, ph 750) | 21.7 | 2.31 | 2,226 (October, ph 750) | 22.3 | 2.25 |
| `2010` run-H rank 7 (run-H cell 18) | 2,081 (October, ph 750) | 20.8 | 2.40 | 2,126 (October, ph 750) | 21.3 | 2.35 |
| `2012` centre s2:3916 | 1,274 (November, ph 250) | 12.7 | 3.93 | 1,334 (November, ph 250) | 13.3 | 3.75 |
| `0` ctrl:0 (live R3) | 780 (November, ph 250) | 7.8 | 11.54 | 817 (November, ph 250) | 8.2 | 11.01 |
| `1` ctrl:1 (live R2) | 1,137 (November, ph 250) | 11.4 | 7.91 | 1,190 (November, ph 250) | 11.9 | 7.57 |
| `2000` run-I best (edge:36) | 4,425 (October, ph 0) | 44.3 | 1.81 | 4,538 (October, ph 0) | 45.4 | 1.76 |

## D6 — the lots closed by the end of the tape (the engine's `how` 3), at the tape kept after a window's end of 600 s (the engine's TIMEOUT), 3 600 s and 21 600 s

| book | tape kept after the window end, s | end-of-tape lots (median phase) | their net $ (median phase) | net $ of the book (3 months, median phase) | seconds fill → forced close, p50 | min | net $ per lot, median | D1 worst print, worst month × phase, % of D0 |
|---|---|---|---|---|---|---|---|---|
| `2004` run-H best (= run-I edge:0) | 600 | 64 | -1,325 | 9,853 | 998 | 669 | -11.5 | 27.56 |
| `2004` run-H best (= run-I edge:0) | 3600 | 0 | 0 | 9,825 | — | — | — | 27.56 |
| `2004` run-H best (= run-I edge:0) | 21600 | 0 | 0 | 9,768 | — | — | — | 27.56 |
| `2010` run-H rank 7 (run-H cell 18) | 600 | 16 | -565 | 9,209 | 862 | 669 | -13.8 | 22.79 |
| `2010` run-H rank 7 (run-H cell 18) | 3600 | 0 | 0 | 9,147 | — | — | — | 22.79 |
| `2010` run-H rank 7 (run-H cell 18) | 21600 | 0 | 0 | 9,043 | — | — | — | 22.79 |
| `2012` centre s2:3916 | 600 | 0 | 0 | 5,213 | — | — | — | 12.47 |
| `2012` centre s2:3916 | 3600 | 0 | 0 | 5,213 | — | — | — | 12.47 |
| `2012` centre s2:3916 | 21600 | 0 | 0 | 5,135 | — | — | — | 12.47 |
| `0` ctrl:0 (live R3) | 600 | 0 | 0 | 4,408 | — | — | — | 11.92 |
| `0` ctrl:0 (live R3) | 3600 | 0 | 0 | 4,402 | — | — | — | 11.92 |
| `0` ctrl:0 (live R3) | 21600 | 0 | 0 | 4,375 | — | — | — | 11.92 |
| `1` ctrl:1 (live R2) | 600 | 0 | 0 | 5,003 | — | — | — | 12.38 |
| `1` ctrl:1 (live R2) | 3600 | 0 | 0 | 4,997 | — | — | — | 12.38 |
| `1` ctrl:1 (live R2) | 21600 | 0 | 0 | 4,935 | — | — | — | 12.38 |
| `2000` run-I best (edge:36) | 600 | 142 | -3,664 | 13,433 | 1,005 | 669 | -13.5 | 55.12 |
| `2000` run-I best (edge:36) | 3600 | 0 | 0 | 13,321 | — | — | — | 55.02 |
| `2000` run-I best (edge:36) | 21600 | 0 | 0 | 13,053 | — | — | — | 55.02 |

Windows the runs read (the engine drops a window whose tape need runs past the last readable day, so a longer kept tape drops more windows at the end of the tape, and their net leaves the book: part of any fall of the net below is that, not the tail): 600 s: 4190 windows in the three blocks, dropped at the end of the tape October 0, November 4, Dec 1-18 0 (total 4); 3600 s: 4190 windows in the three blocks, dropped at the end of the tape October 0, November 5, Dec 1-18 7 (total 12); 21600 s: 4190 windows in the three blocks, dropped at the end of the tape October 0, November 17, Dec 1-18 20 (total 37).

## D7 — the time under water: the share of the in-market seconds with the marked open result below −1 % / −5 % of D0 (worst print; each month from 0; median over the phases and the worst phase)

| book | October: U < −1 % of D0, % | October: U < −5 %, % | November: U < −1 % of D0, % | November: U < −5 %, % | Dec 1-18: U < −1 % of D0, % | Dec 1-18: U < −5 %, % |
|---|---|---|---|---|---|---|
| `2004` run-H best (= run-I edge:0) | 8.92 (10.23) | 0.52 (0.59) | 10.63 (12.19) | 0.09 (0.31) | 7.93 (9.71) | 0.02 (0.40) |
| `2010` run-H rank 7 (run-H cell 18) | 7.04 (8.95) | 0.75 (0.77) | 9.04 (11.10) | 0.06 (0.14) | 6.24 (8.69) | 0.01 (0.26) |
| `2012` centre s2:3916 | 10.51 (11.72) | 0.03 (0.37) | 8.53 (11.22) | 0.05 (0.79) | 3.14 (6.76) | 0.00 (0.01) |
| `0` ctrl:0 (live R3) | 7.03 (7.67) | 0.06 (0.21) | 4.41 (6.27) | 0.01 (0.03) | 8.06 (8.63) | 0.03 (2.21) |
| `1` ctrl:1 (live R2) | 7.30 (8.50) | 0.12 (0.24) | 6.24 (6.74) | 0.19 (0.32) | 7.81 (8.40) | 0.03 (1.97) |
| `2000` run-I best (edge:36) | 15.39 (16.13) | 1.17 (1.30) | 14.02 (15.36) | 0.48 (0.62) | 14.07 (15.02) | 1.48 (1.87) |

Each cell: median over the 4 phases (the worst phase).

## The read rule (written before the numbers; a label, no book is removed)

«the small drawdown holds marked» if D1 worst phase ≤ 2 × D2 and D4 max is better than −33 %; «the small drawdown is the realised measure's, the book carries an open tail» if D1 > 2 × D2, or D4 max is beyond −50 %, or D6 shows the net of the book at 3 600 / 21 600 s falling below its 600 s net by more than 322 $ (half of the 644 $ edge of run H's best book over rank 7). D1 = the largest marked drawdown at the worst print over the 3 months × 4 phases; D2 = the largest realised drawdown over the same; both each month from 0. A book that meets neither is «between».

| book | D1 worst phase $ | D2 worst phase $ | D1 / D2 | largest D1/D2 of one month × phase | D4 max % | D6: net at 3 600 / 21 600 s minus net at 600 s (the lower), $ | label |
|---|---|---|---|---|---|---|---|
| `2004` run-H best (= run-I edge:0) | 2,756 | 1,228 | 2.25 | 2.85 | -199.5 | -85 | the small drawdown is the realised measure's, the book carries an open tail |
| `2010` run-H rank 7 (run-H cell 18) | 2,279 | 1,196 | 1.91 | 2.12 | -199.5 | -167 | the small drawdown is the realised measure's, the book carries an open tail |
| `2012` centre s2:3916 | 1,247 | 548 | 2.27 | 3.61 | -44.4 | -78 | the small drawdown is the realised measure's, the book carries an open tail |
| `0` ctrl:0 (live R3) | 1,192 | 1,014 | 1.18 | 1.62 | -38.2 | -33 | between (neither rule fires) |
| `1` ctrl:1 (live R2) | 1,238 | 901 | 1.37 | 2.23 | -38.2 | -68 | between (neither rule fires) |
| `2000` run-I best (edge:36) | 5,512 | 2,431 | 2.27 | 2.48 | -206.3 | -380 | the small drawdown is the realised measure's, the book carries an open tail |

