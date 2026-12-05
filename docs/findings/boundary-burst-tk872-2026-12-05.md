# Boundary burst before entry — static test on the 436 base trades (TK-872, H2)

Date 05.12.2026. Task card [[kb/task/TK-872.md]]. Code `tools/p42/tk872/` (`burst_feat.py` features, `burst_cells.py` tables); srv `/data/p42-tk872/` (`feat.csv`, `feat200.csv`, `cells.md`, `cells200.md`, trade snapshot `trades-b25-index.json`).
Base = В-254 + s 2,5 % (В-255), lev 5 (2 500 $ position; $ = page `pnl` × 5), 436 trades of the page `trades-b25` (05.12), 431 with tape (the 5 live trades of 04.12 have no archive tape). Found on this data (24 h baseline, 01.01–03.12), no fresh data.

**Answer: a taker-sell burst right before the entry does NOT separate paying breaks from returns / stops.** Fire rate on stops / returns / trails = 38 / 39 / 36 % at the centre cell W 5 s K 3 Z 0,6 %; stops are 7,9 % of fired and 7,9 % of not-fired trades. The pre-registered rule «skip the not-fired (quiet) trades» loses money in every cell, in A1 and A2 (Δ −355 … −583 $ in A1, −215 … −380 $ in A2) because the quiet group holds most of the profit (skipped trails +1 331 $ at W5 K3). The reverse direction (skip fired, not pre-registered) flips sign between A1 and A2 in 3 of 5 cells and is negative in A2 in all 5.

## Summary of the 5 pre-registered cells (sell-aggressor burst, Z 0,6 %, A1 = 01.01–30.06, A2 = 01.07–24.11)

| cell | skipped n A1 / A2 | Δ A1 $ | Δ A2 $ | Δ A1 / A2 w/o worst skipped | bootstrap A1+A2 [95 %] | fire rate stops / returns / trails % | AUC winner / non-stop | reverse Δ A1 / A2 (not pre-reg) | 200 ms Δ A1 / A2 |
|---|---|---|---|---|---|---|---|---|---|
| W5 K3 | 161 / 100 | -574.1 | -214.7 | -650.3 / -279.0 | [-1332.6; -242.2] | 38 / 39 / 36 | 0.457 / 0.548 | +137.7 / -192.7 | -376.8 / -126.6 |
| W3 K3 | 112 / 76 | -354.8 | -277.8 | -431.0 / -342.2 | [-1038.3; -216.6] | 50 / 57 / 48 | 0.454 / 0.533 | -81.5 / -129.5 | -249.4 / -65.4 |
| W10 K3 | 217 / 139 | -539.3 | -379.5 | -615.5 / -443.9 | [-1459.1; -386.1] | 18 / 16 / 14 | 0.448 / 0.494 | +103.0 / -27.8 | -486.9 / -163.1 |
| W5 K2 | 98 / 67 | -360.3 | -233.5 | -436.5 / -297.9 | [-1009.4; -185.2] | 53 / 63 / 53 | 0.457 / 0.548 | -76.0 / -173.8 | -95.2 / -71.7 |
| W5 K5 | 216 / 140 | -582.5 | -362.1 | -658.7 / -426.4 | [-1506.1; -399.6] | 18 / 16 / 12 | 0.457 / 0.548 | +146.2 / -45.3 | -449.0 / -185.7 |

Reading: Δ = −Σ $ of the skipped (not-fired) trades; negative = the skip loses that much. «w/o worst skipped» removes the largest-loss skipped trade (it only matters when Δ > 0; here it makes it worse). AUC = P(pace of winners > pace of non-winners) / P(non-stop > stop); 0,5 = no separation. 200 ms = the same features with the entry moment +196 ms (п. 45); the sign of Δ is unchanged in A1 and A2 for all 5 cells.

Gradient of the continuous centre pace (W 5 s, A1+A2, 422 trades, quintiles): pace 0,2–1,2 +2,24 $/trade; 1,2–2,0 +4,51; 2,0–2,9 +1,88; 2,9–4,4 +1,76; 4,5–22 −0,37 (stops 9 / 7 / 4 / 5 / 7). Not monotonic; the top quintile is the weakest but c4 (K 5) reverse flips in A2 (−45 $).

# Full tables (centre / neighbour cells, both flavors, appendix)

# TK-872 burst static — 436 trades, tape for 431; no tape: [432, 433, 434, 435, 436]
median 24 h coverage 24.0 h; base Σ (tape set) +768.87 $, all +763.12 $

Groups: A1 = entries 01.01–30.06, A2 = 01.07–24.11, F = 25.11–05.12 (forward, report only).

## Base (tape set)

| group | n | Σ $ | wins n·avg | losses n·avg | stops n·Σ | Σ w/o best |
|---|---|---|---|---|---|---|
| ALL | 431 | +768.9 | 244·+10.02 | 187·-8.96 | 34·-1245.3 | +686.3 |
| A1 | 257 | +436.3 | 147·+10.02 | 110·-9.43 | 21·-791.6 | +383.0 |
| A2 | 165 | +407.3 | 96·+10.04 | 69·-8.07 | 11·-388.0 | +324.8 |
| F | 9 | -74.7 | 1·+7.70 | 8·-10.31 | 2·-65.7 | -82.4 |

A1+A2 base: n 422, Σ +843.6 $, Sharpe 2.70, max DD 111.7 $ (22.3 % of 500), days between highs longest 67 / mean 5.3 / p90 13


# Flavor: SELLER-AGGRESSOR prints (primary)

## sell c0: W 5 s, K 3, Z 0.6 %

| group | set | n | Σ $ | wins n·avg | losses n·avg | stops n·Σ | Σ w/o best |
|---|---|---|---|---|---|---|---|
| ALL | fired | 164 | +16.9 | 87·+7.90 | 77·-8.71 | 13·-486.6 | -27.7 |
| ALL | not fired | 267 | +751.9 | 157·+11.19 | 110·-9.14 | 21·-758.8 | +669.4 |
| A1 | fired | 96 | -137.7 | 47·+6.89 | 49·-9.42 | 9·-356.8 | -177.0 |
| A1 | not fired | 161 | +574.1 | 100·+11.50 | 61·-9.43 | 12·-434.9 | +520.8 |
| A2 | fired | 65 | +192.7 | 40·+9.10 | 25·-6.85 | 3·-97.1 | +148.0 |
| A2 | not fired | 100 | +214.7 | 56·+10.72 | 44·-8.76 | 8·-290.9 | +132.1 |
| F | fired | 3 | -38.0 | 0 | 3·-12.66 | 1·-32.7 | -35.4 |
| F | not fired | 6 | -36.8 | 1·+7.70 | 5·-8.89 | 1·-33.0 | -44.5 |

skip-not-fired Δ (pre-registered direction): A1: skipped 161, Δ -574.1 $, w/o worst skipped -650.3; A2: skipped 100, Δ -214.7 $, w/o worst skipped -279.0; ALL: skipped 261, Δ -788.7 $, w/o worst skipped -864.9; A1+A2 day-block bootstrap Δ [-1332.6; -242.2]
reverse (skip fired, NOT pre-registered, informational): A1: Δ +137.7 $; A2: Δ -192.7 $; ALL: Δ -54.9 $
kept = fired, A1+A2: n 161, Σ +54.9 $ (base +843.6), Sharpe 0.31 (base 2.70), max DD 210.7 $ (42.1 %) (base 111.7), days between highs longest 276 / mean 29.8 / p90 14 (base 67 / 5.3 / 13)
fire rate by exit: stop 34: fired 13 (38 %); rt 324: fired 125 (39 %); trail 73: fired 26 (36 %); winners 244: 36 %, non-winners 187: 41 %
AUC pace(winner > non-winner) 0.457; pace(non-stop > stop) 0.548
skipped A1+A2 by exit: stop 20·-725.8, rt 194·+183.8, trail 47·+1330.7

## sell c1: W 3 s, K 3, Z 0.6 %

| group | set | n | Σ $ | wins n·avg | losses n·avg | stops n·Σ | Σ w/o best |
|---|---|---|---|---|---|---|---|
| ALL | fired | 238 | +169.1 | 123·+8.60 | 115·-7.73 | 17·-617.0 | +115.9 |
| ALL | not fired | 193 | +599.7 | 121·+11.46 | 72·-10.93 | 17·-628.4 | +517.2 |
| A1 | fired | 145 | +81.5 | 73·+9.49 | 72·-8.49 | 12·-454.4 | +28.3 |
| A1 | not fired | 112 | +354.8 | 74·+10.54 | 38·-11.19 | 9·-337.3 | +301.5 |
| A2 | fired | 89 | +129.5 | 50·+7.30 | 39·-6.04 | 4·-130.0 | +100.4 |
| A2 | not fired | 76 | +277.8 | 46·+13.02 | 30·-10.70 | 7·-258.0 | +195.3 |
| F | fired | 4 | -41.9 | 0 | 4·-10.47 | 1·-32.7 | -39.3 |
| F | not fired | 5 | -32.9 | 1·+7.70 | 4·-10.14 | 1·-33.0 | -40.6 |

skip-not-fired Δ (pre-registered direction): A1: skipped 112, Δ -354.8 $, w/o worst skipped -431.0; A2: skipped 76, Δ -277.8 $, w/o worst skipped -342.2; ALL: skipped 188, Δ -632.6 $, w/o worst skipped -708.8; A1+A2 day-block bootstrap Δ [-1038.3; -216.6]
reverse (skip fired, NOT pre-registered, informational): A1: Δ -81.5 $; A2: Δ -129.5 $; ALL: Δ -211.0 $
kept = fired, A1+A2: n 234, Σ +211.0 $ (base +843.6), Sharpe 1.12 (base 2.70), max DD 109.7 $ (21.9 %) (base 111.7), days between highs longest 129 / mean 14.3 / p90 32 (base 67 / 5.3 / 13)
fire rate by exit: stop 34: fired 17 (50 %); rt 324: fired 186 (57 %); trail 73: fired 35 (48 %); winners 244: 50 %, non-winners 187: 61 %
AUC pace(winner > non-winner) 0.454; pace(non-stop > stop) 0.533
skipped A1+A2 by exit: stop 16·-595.3, rt 134·+135.3, trail 38·+1092.6

## sell c2: W 10 s, K 3, Z 0.6 %

| group | set | n | Σ $ | wins n·avg | losses n·avg | stops n·Σ | Σ w/o best |
|---|---|---|---|---|---|---|---|
| ALL | fired | 67 | -77.9 | 35·+7.09 | 32·-10.19 | 6·-258.8 | -106.8 |
| ALL | not fired | 364 | +846.8 | 209·+10.51 | 155·-8.71 | 28·-986.6 | +764.2 |
| A1 | fired | 40 | -103.0 | 18·+5.67 | 22·-9.32 | 3·-162.8 | -131.9 |
| A1 | not fired | 217 | +539.3 | 129·+10.63 | 88·-9.45 | 18·-628.8 | +486.0 |
| A2 | fired | 26 | +27.8 | 17·+8.59 | 9·-13.14 | 3·-95.9 | +5.7 |
| A2 | not fired | 139 | +379.5 | 79·+10.36 | 60·-7.31 | 8·-292.1 | +297.0 |
| F | fired | 1 | -2.7 | 0 | 1·-2.69 | 0·+0.0 | +0.0 |
| F | not fired | 8 | -72.1 | 1·+7.70 | 7·-11.39 | 2·-65.7 | -79.8 |

skip-not-fired Δ (pre-registered direction): A1: skipped 217, Δ -539.3 $, w/o worst skipped -615.5; A2: skipped 139, Δ -379.5 $, w/o worst skipped -443.9; ALL: skipped 356, Δ -918.8 $, w/o worst skipped -995.1; A1+A2 day-block bootstrap Δ [-1459.1; -386.1]
reverse (skip fired, NOT pre-registered, informational): A1: Δ +103.0 $; A2: Δ -27.8 $; ALL: Δ +75.2 $
kept = fired, A1+A2: n 66, Σ -75.2 $ (base +843.6), Sharpe -0.62 (base 2.70), max DD 146.3 $ (29.3 %) (base 111.7), days between highs longest 301 / mean 164.0 / p90 274 (base 67 / 5.3 / 13)
fire rate by exit: stop 34: fired 6 (18 %); rt 324: fired 51 (16 %); trail 73: fired 10 (14 %); winners 244: 14 %, non-winners 187: 17 %
AUC pace(winner > non-winner) 0.448; pace(non-stop > stop) 0.494
skipped A1+A2 by exit: stop 26·-920.9, rt 267·+198.9, trail 63·+1640.8

## sell c3: W 5 s, K 2, Z 0.6 %

| group | set | n | Σ $ | wins n·avg | losses n·avg | stops n·Σ | Σ w/o best |
|---|---|---|---|---|---|---|---|
| ALL | fired | 261 | +207.9 | 135·+8.50 | 126·-7.46 | 18·-650.0 | +154.6 |
| ALL | not fired | 170 | +561.0 | 109·+11.90 | 61·-12.07 | 16·-595.3 | +478.5 |
| A1 | fired | 159 | +76.0 | 80·+8.82 | 79·-7.97 | 12·-454.4 | +22.7 |
| A1 | not fired | 98 | +360.3 | 67·+11.46 | 31·-13.15 | 9·-337.3 | +307.0 |
| A2 | fired | 98 | +173.8 | 55·+8.05 | 43·-6.25 | 5·-163.0 | +129.1 |
| A2 | not fired | 67 | +233.5 | 41·+12.72 | 26·-11.08 | 6·-225.0 | +151.0 |
| F | fired | 4 | -41.9 | 0 | 4·-10.47 | 1·-32.7 | -39.3 |
| F | not fired | 5 | -32.9 | 1·+7.70 | 4·-10.14 | 1·-33.0 | -40.6 |

skip-not-fired Δ (pre-registered direction): A1: skipped 98, Δ -360.3 $, w/o worst skipped -436.5; A2: skipped 67, Δ -233.5 $, w/o worst skipped -297.9; ALL: skipped 165, Δ -593.9 $, w/o worst skipped -670.1; A1+A2 day-block bootstrap Δ [-1009.4; -185.2]
reverse (skip fired, NOT pre-registered, informational): A1: Δ -76.0 $; A2: Δ -173.8 $; ALL: Δ -249.8 $
kept = fired, A1+A2: n 257, Σ +249.8 $ (base +843.6), Sharpe 1.20 (base 2.70), max DD 128.4 $ (25.7 %) (base 111.7), days between highs longest 104 / mean 11.3 / p90 28 (base 67 / 5.3 / 13)
fire rate by exit: stop 34: fired 18 (53 %); rt 324: fired 204 (63 %); trail 73: fired 39 (53 %); winners 244: 55 %, non-winners 187: 67 %
AUC pace(winner > non-winner) 0.457; pace(non-stop > stop) 0.548
skipped A1+A2 by exit: stop 15·-562.3, rt 116·+160.0, trail 34·+996.2

## sell c4: W 5 s, K 5, Z 0.6 %

| group | set | n | Σ $ | wins n·avg | losses n·avg | stops n·Σ | Σ w/o best |
|---|---|---|---|---|---|---|---|
| ALL | fired | 67 | -103.6 | 36·+6.54 | 31·-10.94 | 6·-259.3 | -132.7 |
| ALL | not fired | 364 | +872.5 | 208·+10.62 | 156·-8.57 | 28·-986.1 | +790.0 |
| A1 | fired | 41 | -146.2 | 19·+5.02 | 22·-10.98 | 4·-195.4 | -175.2 |
| A1 | not fired | 216 | +582.5 | 128·+10.76 | 88·-9.04 | 17·-596.3 | +529.2 |
| A2 | fired | 25 | +45.3 | 17·+8.24 | 8·-11.86 | 2·-63.9 | +16.2 |
| A2 | not fired | 140 | +362.1 | 79·+10.43 | 61·-7.57 | 9·-324.1 | +279.5 |
| F | fired | 1 | -2.7 | 0 | 1·-2.69 | 0·+0.0 | +0.0 |
| F | not fired | 8 | -72.1 | 1·+7.70 | 7·-11.39 | 2·-65.7 | -79.8 |

skip-not-fired Δ (pre-registered direction): A1: skipped 216, Δ -582.5 $, w/o worst skipped -658.7; A2: skipped 140, Δ -362.1 $, w/o worst skipped -426.4; ALL: skipped 356, Δ -944.6 $, w/o worst skipped -1020.8; A1+A2 day-block bootstrap Δ [-1506.1; -399.6]
reverse (skip fired, NOT pre-registered, informational): A1: Δ +146.2 $; A2: Δ -45.3 $; ALL: Δ +101.0 $
kept = fired, A1+A2: n 66, Σ -101.0 $ (base +843.6), Sharpe -0.82 (base 2.70), max DD 178.5 $ (35.7 %) (base 111.7), days between highs longest 328 / mean 328.0 / p90 328 (base 67 / 5.3 / 13)
fire rate by exit: stop 34: fired 6 (18 %); rt 324: fired 52 (16 %); trail 73: fired 9 (12 %); winners 244: 15 %, non-winners 187: 17 %
AUC pace(winner > non-winner) 0.457; pace(non-stop > stop) 0.548
skipped A1+A2 by exit: stop 26·-920.4, rt 266·+220.4, trail 64·+1644.5


# Flavor: ALL prints (secondary, extra 5 looks)

## all c0: W 5 s, K 3, Z 0.6 %

| group | set | n | Σ $ | wins n·avg | losses n·avg | stops n·Σ | Σ w/o best |
|---|---|---|---|---|---|---|---|
| ALL | fired | 82 | +94.3 | 47·+9.43 | 35·-9.97 | 6·-259.3 | +49.6 |
| ALL | not fired | 349 | +674.6 | 197·+10.16 | 152·-8.73 | 28·-986.1 | +592.1 |
| A1 | fired | 47 | -29.7 | 26·+8.06 | 21·-11.39 | 4·-195.4 | -69.0 |
| A1 | not fired | 210 | +466.1 | 121·+10.44 | 89·-8.96 | 17·-596.3 | +412.8 |
| A2 | fired | 34 | +126.7 | 21·+11.14 | 13·-8.25 | 2·-63.9 | +82.0 |
| A2 | not fired | 131 | +280.6 | 75·+9.74 | 56·-8.03 | 9·-324.1 | +198.1 |
| F | fired | 1 | -2.7 | 0 | 1·-2.69 | 0·+0.0 | +0.0 |
| F | not fired | 8 | -72.1 | 1·+7.70 | 7·-11.39 | 2·-65.7 | -79.8 |

skip-not-fired Δ (pre-registered direction): A1: skipped 210, Δ -466.1 $, w/o worst skipped -542.3; A2: skipped 131, Δ -280.6 $, w/o worst skipped -344.9; ALL: skipped 341, Δ -746.6 $, w/o worst skipped -822.9; A1+A2 day-block bootstrap Δ [-1288.7; -215.0]
reverse (skip fired, NOT pre-registered, informational): A1: Δ +29.7 $; A2: Δ -126.7 $; ALL: Δ -97.0 $
kept = fired, A1+A2: n 81, Σ +97.0 $ (base +843.6), Sharpe 0.64 (base 2.70), max DD 108.7 $ (21.7 %) (base 111.7), days between highs longest 172 / mean 32.8 / p90 85 (base 67 / 5.3 / 13)
fire rate by exit: stop 34: fired 6 (18 %); rt 324: fired 61 (19 %); trail 73: fired 15 (21 %); winners 244: 19 %, non-winners 187: 19 %
AUC pace(winner > non-winner) 0.473; pace(non-stop > stop) 0.526
skipped A1+A2 by exit: stop 26·-920.4, rt 257·+189.6, trail 58·+1477.5

## all c1: W 3 s, K 3, Z 0.6 %

| group | set | n | Σ $ | wins n·avg | losses n·avg | stops n·Σ | Σ w/o best |
|---|---|---|---|---|---|---|---|
| ALL | fired | 148 | +57.1 | 84·+7.52 | 64·-8.98 | 11·-420.5 | +3.8 |
| ALL | not fired | 283 | +711.8 | 160·+11.33 | 123·-8.95 | 23·-824.9 | +629.2 |
| A1 | fired | 87 | -15.4 | 49·+7.22 | 38·-9.71 | 7·-290.7 | -68.6 |
| A1 | not fired | 170 | +451.7 | 98·+11.42 | 72·-9.28 | 14·-501.0 | +398.4 |
| A2 | fired | 58 | +110.4 | 35·+7.95 | 23·-7.29 | 3·-97.1 | +81.3 |
| A2 | not fired | 107 | +296.9 | 61·+11.25 | 46·-8.46 | 8·-290.9 | +214.4 |
| F | fired | 3 | -38.0 | 0 | 3·-12.66 | 1·-32.7 | -35.4 |
| F | not fired | 6 | -36.8 | 1·+7.70 | 5·-8.89 | 1·-33.0 | -44.5 |

skip-not-fired Δ (pre-registered direction): A1: skipped 170, Δ -451.7 $, w/o worst skipped -527.9; A2: skipped 107, Δ -296.9 $, w/o worst skipped -361.2; ALL: skipped 277, Δ -748.6 $, w/o worst skipped -824.8; A1+A2 day-block bootstrap Δ [-1250.7; -242.8]
reverse (skip fired, NOT pre-registered, informational): A1: Δ +15.4 $; A2: Δ -110.4 $; ALL: Δ -95.1 $
kept = fired, A1+A2: n 145, Σ +95.1 $ (base +843.6), Sharpe 0.60 (base 2.70), max DD 140.3 $ (28.1 %) (base 111.7), days between highs longest 114 / mean 23.4 / p90 74 (base 67 / 5.3 / 13)
fire rate by exit: stop 34: fired 11 (32 %); rt 324: fired 113 (35 %); trail 73: fired 24 (33 %); winners 244: 34 %, non-winners 187: 34 %
AUC pace(winner > non-winner) 0.470; pace(non-stop > stop) 0.523
skipped A1+A2 by exit: stop 22·-791.9, rt 206·+167.8, trail 49·+1372.6

## all c2: W 10 s, K 3, Z 0.6 %

| group | set | n | Σ $ | wins n·avg | losses n·avg | stops n·Σ | Σ w/o best |
|---|---|---|---|---|---|---|---|
| ALL | fired | 33 | +3.1 | 17·+6.46 | 16·-6.67 | 2·-62.4 | -15.5 |
| ALL | not fired | 398 | +765.8 | 227·+10.29 | 171·-9.18 | 32·-1182.9 | +683.3 |
| A1 | fired | 17 | -32.2 | 7·+3.39 | 10·-5.60 | 1·-30.8 | -40.7 |
| A1 | not fired | 240 | +468.5 | 140·+10.35 | 100·-9.81 | 20·-760.8 | +415.2 |
| A2 | fired | 16 | +35.3 | 10·+8.61 | 6·-8.46 | 1·-31.6 | +16.7 |
| A2 | not fired | 149 | +372.0 | 86·+10.21 | 63·-8.03 | 10·-356.4 | +289.5 |
| F | fired | 0 | +0.0 | 0 | 0 | 0·+0.0 | +0.0 |
| F | not fired | 9 | -74.7 | 1·+7.70 | 8·-10.31 | 2·-65.7 | -82.4 |

skip-not-fired Δ (pre-registered direction): A1: skipped 240, Δ -468.5 $, w/o worst skipped -544.8; A2: skipped 149, Δ -372.0 $, w/o worst skipped -436.3; ALL: skipped 389, Δ -840.5 $, w/o worst skipped -916.8; A1+A2 day-block bootstrap Δ [-1412.7; -298.4]
reverse (skip fired, NOT pre-registered, informational): A1: Δ +32.2 $; A2: Δ -35.3 $; ALL: Δ -3.1 $
kept = fired, A1+A2: n 33, Σ +3.1 $ (base +843.6), Sharpe 0.06 (base 2.70), max DD 49.5 $ (9.9 %) (base 111.7), days between highs longest 290 / mean 109.3 / p90 239 (base 67 / 5.3 / 13)
fire rate by exit: stop 34: fired 2 (6 %); rt 324: fired 24 (7 %); trail 73: fired 7 (10 %); winners 244: 7 %, non-winners 187: 9 %
AUC pace(winner > non-winner) 0.467; pace(non-stop > stop) 0.475
skipped A1+A2 by exit: stop 30·-1117.2, rt 293·+259.4, trail 66·+1698.4

## all c3: W 5 s, K 2, Z 0.6 %

| group | set | n | Σ $ | wins n·avg | losses n·avg | stops n·Σ | Σ w/o best |
|---|---|---|---|---|---|---|---|
| ALL | fired | 164 | +116.2 | 91·+8.48 | 73·-8.97 | 13·-486.9 | +71.6 |
| ALL | not fired | 267 | +652.6 | 153·+10.94 | 114·-8.96 | 21·-758.4 | +570.1 |
| A1 | fired | 97 | -0.3 | 53·+7.86 | 44·-9.47 | 8·-324.1 | -39.5 |
| A1 | not fired | 160 | +436.6 | 94·+11.24 | 66·-9.39 | 13·-467.5 | +383.3 |
| A2 | fired | 64 | +154.5 | 38·+9.33 | 26·-7.70 | 4·-130.1 | +109.8 |
| A2 | not fired | 101 | +252.8 | 58·+10.51 | 43·-8.30 | 7·-257.9 | +170.3 |
| F | fired | 3 | -38.0 | 0 | 3·-12.66 | 1·-32.7 | -35.4 |
| F | not fired | 6 | -36.8 | 1·+7.70 | 5·-8.89 | 1·-33.0 | -44.5 |

skip-not-fired Δ (pre-registered direction): A1: skipped 160, Δ -436.6 $, w/o worst skipped -512.8; A2: skipped 101, Δ -252.8 $, w/o worst skipped -317.1; ALL: skipped 261, Δ -689.4 $, w/o worst skipped -765.6; A1+A2 day-block bootstrap Δ [-1203.1; -196.5]
reverse (skip fired, NOT pre-registered, informational): A1: Δ +0.3 $; A2: Δ -154.5 $; ALL: Δ -154.2 $
kept = fired, A1+A2: n 161, Σ +154.2 $ (base +843.6), Sharpe 0.83 (base 2.70), max DD 127.3 $ (25.5 %) (base 111.7), days between highs longest 102 / mean 18.2 / p90 55 (base 67 / 5.3 / 13)
fire rate by exit: stop 34: fired 13 (38 %); rt 324: fired 123 (38 %); trail 73: fired 28 (38 %); winners 244: 37 %, non-winners 187: 39 %
AUC pace(winner > non-winner) 0.473; pace(non-stop > stop) 0.526
skipped A1+A2 by exit: stop 20·-725.4, rt 196·+170.1, trail 45·+1244.7

## all c4: W 5 s, K 5, Z 0.6 %

| group | set | n | Σ $ | wins n·avg | losses n·avg | stops n·Σ | Σ w/o best |
|---|---|---|---|---|---|---|---|
| ALL | fired | 27 | +1.6 | 16·+5.76 | 11·-8.22 | 2·-62.4 | -16.9 |
| ALL | not fired | 404 | +767.2 | 228·+10.32 | 176·-9.01 | 32·-1182.9 | +684.7 |
| A1 | fired | 13 | -24.9 | 7·+2.58 | 6·-7.16 | 1·-30.8 | -30.9 |
| A1 | not fired | 244 | +461.2 | 140·+10.39 | 104·-9.56 | 20·-760.8 | +407.9 |
| A2 | fired | 14 | +26.5 | 9·+8.22 | 5·-9.50 | 1·-31.6 | +7.9 |
| A2 | not fired | 151 | +380.8 | 87·+10.23 | 64·-7.96 | 10·-356.4 | +298.3 |
| F | fired | 0 | +0.0 | 0 | 0 | 0·+0.0 | +0.0 |
| F | not fired | 9 | -74.7 | 1·+7.70 | 8·-10.31 | 2·-65.7 | -82.4 |

skip-not-fired Δ (pre-registered direction): A1: skipped 244, Δ -461.2 $, w/o worst skipped -537.4; A2: skipped 151, Δ -380.8 $, w/o worst skipped -445.1; ALL: skipped 395, Δ -842.0 $, w/o worst skipped -918.2; A1+A2 day-block bootstrap Δ [-1392.6; -276.8]
reverse (skip fired, NOT pre-registered, informational): A1: Δ +24.9 $; A2: Δ -26.5 $; ALL: Δ -1.6 $
kept = fired, A1+A2: n 27, Σ +1.6 $ (base +843.6), Sharpe 0.03 (base 2.70), max DD 46.6 $ (9.3 %) (base 111.7), days between highs longest 327 / mean 164.0 / p90 294 (base 67 / 5.3 / 13)
fire rate by exit: stop 34: fired 2 (6 %); rt 324: fired 20 (6 %); trail 73: fired 5 (7 %); winners 244: 7 %, non-winners 187: 6 %
AUC pace(winner > non-winner) 0.473; pace(non-stop > stop) 0.526
skipped A1+A2 by exit: stop 30·-1117.2, rt 297·+241.4, trail 68·+1717.7


# Appendix — descriptive, not cells

## Quintiles of the centre pace (sell, W 5 s, Z 0.6 %), A1+A2

| quintile | pace range | n | Σ $ | $ per trade | stops n·Σ |
|---|---|---|---|---|---|
| 1 | 0.2–1.2 | 85 | +190.6 | +2.24 | 9·-337.6 |
| 2 | 1.2–2.0 | 84 | +378.6 | +4.51 | 7·-260.3 |
| 3 | 2.0–2.9 | 84 | +157.5 | +1.88 | 4·-127.8 |
| 4 | 2.9–4.4 | 84 | +148.1 | +1.76 | 5·-162.8 |
| 5 | 4.5–22.2 | 85 | -31.3 | -0.37 | 7·-291.1 |

Buyer-aggressor pace (W 5 s, Z 0.6 %): AUC(non-stop > stop) 0.480; AUC(winner > non-winner) 0.529; fired at K 3: stops 2 of 34, others 24 of 397
Sell c0 fire rate A1 37 %, A2 39 %, F 33 %