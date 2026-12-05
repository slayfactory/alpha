# Boundary burst before entry — static test on the 436 base trades (TK-872, H2) — v2, trigger print excluded

Date 05.12.2026 (corrected after verifier FAIL). Task card [[kb/task/TK-872.md]]. Code `tools/p42/tk872/` (`burst_feat.py` features, `burst_cells.py` tables); srv `/data/p42-tk872/` (v2 `feat.csv`, `cells.md`; retired v1 `*_v1_trigger_incl.*`; 200 ms diagnostic `*200_v1.*`; trade snapshot `trades-b25-index.json`).
Base = В-254 + s 2,5 % (В-255), lev 5 (2 500 $ position; $ = page `pnl` × 5), 436 trades of the page `trades-b25` (05.12), 431 with tape (the 5 live trades of 04.12 have no archive tape). Found on this data (24 h baseline, 01.01–03.12), no fresh data. Window: prints with time < `entry_ms − 4 ms` (the trigger print excluded).

**Answer: a taker-sell burst right before the entry does NOT separate paying breaks from returns / stops.** Fire rate on stops / returns / trails = 24 / 23 / 30 % at the centre cell W 5 s K 3 Z 0,6 %; AUC 0,46–0,52. The pre-registered rule «skip the not-fired (quiet) trades» loses money in every cell, in A1 and A2 (Δ −231 … −480 $ in A1, −243 … −400 $ in A2) because the quiet group holds most of the profit (skipped trails +1 376 $ at W5 K3). The reverse direction (skip fired, not pre-registered) is negative in A2 in all 5 cells and in A1 in 4 of 5.

Retired v1 (trigger print inside the window, centre cell): Δ A1 −574,1 / A2 −214,7, fire 38 / 39 / 36 % — same sign and verdict, higher fire rate because the trigger print is itself a burst.

## Summary of the 5 pre-registered cells (sell-aggressor burst, Z 0,6 %, A1 = 01.01–30.06, A2 = 01.07–24.11)

| cell | skipped n A1 / A2 | Δ A1 $ | Δ A2 $ | bootstrap A1+A2 [95 %] | fire rate stops / returns / trails % | AUC winner / non-stop | stop share not fired vs all A1 / A2 % | reverse Δ A1 / A2 (not pre-reg) | 200 ms post-entry Δ A1 / A2 (non-causal) |
|---|---|---|---|---|---|---|---|---|---|
| W5 K3 | 192 / 126 | -480.1 | -242.6 | [-1269.1; -178.8] | 24 / 23 / 30 | 0.476 / 0.518 | 7.8 vs 8.2 / 7.1 vs 6.7 | +43.8 / -164.7 | -376.8 / -126.6 |
| W3 K3 | 166 / 111 | -401.9 | -294.0 | [-1203.6; -209.7] | 35 / 34 / 36 | 0.475 / 0.492 | 8.4 vs 8.2 / 6.3 vs 6.7 | -34.5 / -113.3 | -249.4 / -65.4 |
| W10 K3 | 229 / 150 | -417.2 | -385.9 | [-1365.5; -257.1] | 9 / 9 / 14 | 0.462 / 0.463 | 8.7 vs 8.2 / 6.0 vs 6.7 | -19.1 / -21.4 | -486.9 / -163.1 |
| W5 K2 | 142 / 100 | -230.7 | -285.7 | [-967.4; -71.9] | 38 / 42 / 48 | 0.476 / 0.518 | 9.9 vs 8.2 / 6.0 vs 6.7 | -205.6 / -121.6 | -95.2 / -71.7 |
| W5 K5 | 233 / 156 | -413.5 | -399.7 | [-1402.4; -259.3] | 6 / 7 / 10 | 0.476 / 0.518 | 8.6 vs 8.2 / 6.4 vs 6.7 | -22.8 / -7.6 | -449.0 / -185.7 |

Reading: Δ = −Σ $ of the skipped (not-fired) trades; negative = the skip loses that much. AUC = P(pace of winners > non-winners) / P(non-stop > stop); 0,5 = no separation. «stop share» = stops among the not-fired trades vs among all trades of the group. The 200 ms column (cells200_v1.md: window ends entry + 196 ms, trigger print included) uses POST-entry prints — non-causal diagnostic, not support.

Gradient of the continuous centre pace (W 5 s, A1+A2, 422 trades, quintiles; $ per trade): +2,80 / +0,26 / +3,53 / +2,17 / +1,24 (stops 6 / 11 / 3 / 6 / 6) — no gradient.

# Full tables (v2; centre / neighbour cells, both flavors, appendix)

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
| ALL | fired | 105 | +118.2 | 59·+9.29 | 46·-9.34 | 8·-324.8 | +73.5 |
| ALL | not fired | 326 | +650.7 | 185·+10.25 | 141·-8.84 | 26·-920.5 | +568.1 |
| A1 | fired | 65 | -43.8 | 34·+8.27 | 31·-10.48 | 6·-260.9 | -83.0 |
| A1 | not fired | 192 | +480.1 | 113·+10.55 | 79·-9.01 | 15·-530.7 | +426.8 |
| A2 | fired | 39 | +164.7 | 25·+10.67 | 14·-7.30 | 2·-63.9 | +120.0 |
| A2 | not fired | 126 | +242.6 | 71·+9.82 | 55·-8.27 | 9·-324.1 | +160.1 |
| F | fired | 1 | -2.7 | 0 | 1·-2.69 | 0·+0.0 | +0.0 |
| F | not fired | 8 | -72.1 | 1·+7.70 | 7·-11.39 | 2·-65.7 | -79.8 |

skip-not-fired Δ (pre-registered direction): A1: skipped 192, Δ -480.1 $, w/o worst skipped -556.3; A2: skipped 126, Δ -242.6 $, w/o worst skipped -307.0; ALL: skipped 318, Δ -722.7 $, w/o worst skipped -798.9; A1+A2 day-block bootstrap Δ [-1269.1; -178.8]
reverse (skip fired, NOT pre-registered, informational): A1: Δ +43.8 $; A2: Δ -164.7 $; ALL: Δ -120.9 $
kept = fired, A1+A2: n 104, Σ +120.9 $ (base +843.6), Sharpe 0.75 (base 2.70), max DD 137.0 $ (27.4 %) (base 111.7), days between highs longest 167 / mean 20.5 / p90 52 (base 67 / 5.3 / 13)
fire rate by exit: stop 34: fired 8 (24 %); rt 324: fired 75 (23 %); trail 73: fired 22 (30 %); winners 244: 24 %, non-winners 187: 25 %
AUC pace(winner > non-winner) 0.476; pace(non-stop > stop) 0.518
stop share per group (fired / not fired / all): A1 9.2 % / 7.8 % / 8.2 %; A2 5.1 % / 7.1 % / 6.7 %
skipped A1+A2 by exit: stop 24·-854.9, rt 243·+201.8, trail 51·+1375.7

## sell c1: W 3 s, K 3, Z 0.6 %

| group | set | n | Σ $ | wins n·avg | losses n·avg | stops n·Σ | Σ w/o best |
|---|---|---|---|---|---|---|---|
| ALL | fired | 148 | +108.5 | 80·+8.93 | 68·-8.91 | 12·-456.2 | +55.3 |
| ALL | not fired | 283 | +660.3 | 164·+10.55 | 119·-8.99 | 22·-789.2 | +577.8 |
| A1 | fired | 91 | +34.5 | 48·+8.67 | 43·-8.87 | 7·-293.5 | -18.8 |
| A1 | not fired | 166 | +401.9 | 99·+10.68 | 67·-9.78 | 14·-498.1 | +348.6 |
| A2 | fired | 54 | +113.3 | 32·+9.33 | 22·-8.42 | 4·-130.0 | +84.3 |
| A2 | not fired | 111 | +294.0 | 64·+10.40 | 47·-7.91 | 7·-258.0 | +211.4 |
| F | fired | 3 | -39.3 | 0 | 3·-13.09 | 1·-32.7 | -36.6 |
| F | not fired | 6 | -35.5 | 1·+7.70 | 5·-8.64 | 1·-33.0 | -43.2 |

skip-not-fired Δ (pre-registered direction): A1: skipped 166, Δ -401.9 $, w/o worst skipped -478.1; A2: skipped 111, Δ -294.0 $, w/o worst skipped -358.3; ALL: skipped 277, Δ -695.8 $, w/o worst skipped -772.0; A1+A2 day-block bootstrap Δ [-1203.6; -209.7]
reverse (skip fired, NOT pre-registered, informational): A1: Δ -34.5 $; A2: Δ -113.3 $; ALL: Δ -147.8 $
kept = fired, A1+A2: n 145, Σ +147.8 $ (base +843.6), Sharpe 0.90 (base 2.70), max DD 130.7 $ (26.1 %) (base 111.7), days between highs longest 140 / mean 23.4 / p90 82 (base 67 / 5.3 / 13)
fire rate by exit: stop 34: fired 12 (35 %); rt 324: fired 110 (34 %); trail 73: fired 26 (36 %); winners 244: 33 %, non-winners 187: 36 %
AUC pace(winner > non-winner) 0.475; pace(non-stop > stop) 0.492
stop share per group (fired / not fired / all): A1 7.7 % / 8.4 % / 8.2 %; A2 7.4 % / 6.3 % / 6.7 %
skipped A1+A2 by exit: stop 21·-756.1, rt 209·+159.4, trail 47·+1292.6

## sell c2: W 10 s, K 3, Z 0.6 %

| group | set | n | Σ $ | wins n·avg | losses n·avg | stops n·Σ | Σ w/o best |
|---|---|---|---|---|---|---|---|
| ALL | fired | 43 | +40.6 | 20·+9.13 | 23·-6.18 | 3·-94.5 | +11.6 |
| ALL | not fired | 388 | +728.3 | 224·+10.10 | 164·-9.35 | 31·-1150.9 | +645.8 |
| A1 | fired | 28 | +19.1 | 11·+7.63 | 17·-3.81 | 1·-30.8 | -9.8 |
| A1 | not fired | 229 | +417.2 | 136·+10.21 | 93·-10.45 | 20·-760.8 | +363.9 |
| A2 | fired | 15 | +21.4 | 9·+10.96 | 6·-12.88 | 2·-63.7 | -0.7 |
| A2 | not fired | 150 | +385.9 | 87·+9.95 | 63·-7.61 | 9·-324.3 | +303.4 |
| F | fired | 0 | +0.0 | 0 | 0 | 0·+0.0 | +0.0 |
| F | not fired | 9 | -74.7 | 1·+7.70 | 8·-10.31 | 2·-65.7 | -82.4 |

skip-not-fired Δ (pre-registered direction): A1: skipped 229, Δ -417.2 $, w/o worst skipped -493.4; A2: skipped 150, Δ -385.9 $, w/o worst skipped -450.2; ALL: skipped 379, Δ -803.1 $, w/o worst skipped -879.3; A1+A2 day-block bootstrap Δ [-1365.5; -257.1]
reverse (skip fired, NOT pre-registered, informational): A1: Δ -19.1 $; A2: Δ -21.4 $; ALL: Δ -40.6 $
kept = fired, A1+A2: n 43, Σ +40.6 $ (base +843.6), Sharpe 0.55 (base 2.70), max DD 50.2 $ (10.0 %) (base 111.7), days between highs longest 118 / mean 65.6 / p90 112 (base 67 / 5.3 / 13)
fire rate by exit: stop 34: fired 3 (9 %); rt 324: fired 30 (9 %); trail 73: fired 10 (14 %); winners 244: 8 %, non-winners 187: 12 %
AUC pace(winner > non-winner) 0.462; pace(non-stop > stop) 0.463
stop share per group (fired / not fired / all): A1 3.6 % / 8.7 % / 8.2 %; A2 13.3 % / 6.0 % / 6.7 %
skipped A1+A2 by exit: stop 29·-1085.2, rt 287·+247.5, trail 63·+1640.8

## sell c3: W 5 s, K 2, Z 0.6 %

| group | set | n | Σ $ | wins n·avg | losses n·avg | stops n·Σ | Σ w/o best |
|---|---|---|---|---|---|---|---|
| ALL | fired | 183 | +287.9 | 99·+9.67 | 84·-7.97 | 13·-489.2 | +234.7 |
| ALL | not fired | 248 | +481.0 | 145·+10.26 | 103·-9.77 | 21·-756.2 | +398.4 |
| A1 | fired | 115 | +205.6 | 63·+9.65 | 52·-7.73 | 7·-293.5 | +152.3 |
| A1 | not fired | 142 | +230.7 | 84·+10.30 | 58·-10.94 | 14·-498.1 | +177.4 |
| A2 | fired | 65 | +121.6 | 36·+9.72 | 29·-7.87 | 5·-163.0 | +76.9 |
| A2 | not fired | 100 | +285.7 | 60·+10.24 | 40·-8.22 | 6·-225.0 | +203.2 |
| F | fired | 3 | -39.3 | 0 | 3·-13.09 | 1·-32.7 | -36.6 |
| F | not fired | 6 | -35.5 | 1·+7.70 | 5·-8.64 | 1·-33.0 | -43.2 |

skip-not-fired Δ (pre-registered direction): A1: skipped 142, Δ -230.7 $, w/o worst skipped -307.0; A2: skipped 100, Δ -285.7 $, w/o worst skipped -350.0; ALL: skipped 242, Δ -516.4 $, w/o worst skipped -592.7; A1+A2 day-block bootstrap Δ [-967.4; -71.9]
reverse (skip fired, NOT pre-registered, informational): A1: Δ -205.6 $; A2: Δ -121.6 $; ALL: Δ -327.2 $
kept = fired, A1+A2: n 180, Σ +327.2 $ (base +843.6), Sharpe 1.70 (base 2.70), max DD 93.2 $ (18.6 %) (base 111.7), days between highs longest 71 / mean 13.7 / p90 38 (base 67 / 5.3 / 13)
fire rate by exit: stop 34: fired 13 (38 %); rt 324: fired 135 (42 %); trail 73: fired 35 (48 %); winners 244: 41 %, non-winners 187: 45 %
AUC pace(winner > non-winner) 0.476; pace(non-stop > stop) 0.518
stop share per group (fired / not fired / all): A1 6.1 % / 9.9 % / 8.2 %; A2 7.7 % / 6.0 % / 6.7 %
skipped A1+A2 by exit: stop 20·-723.1, rt 184·+177.5, trail 38·+1062.1

## sell c4: W 5 s, K 5, Z 0.6 %

| group | set | n | Σ $ | wins n·avg | losses n·avg | stops n·Σ | Σ w/o best |
|---|---|---|---|---|---|---|---|
| ALL | fired | 33 | +30.4 | 19·+6.50 | 14·-6.65 | 2·-62.4 | +1.4 |
| ALL | not fired | 398 | +738.5 | 225·+10.32 | 173·-9.15 | 32·-1182.9 | +656.0 |
| A1 | fired | 24 | +22.8 | 13·+5.94 | 11·-4.94 | 1·-30.8 | -6.2 |
| A1 | not fired | 233 | +413.5 | 134·+10.42 | 99·-9.92 | 20·-760.8 | +360.2 |
| A2 | fired | 9 | +7.6 | 6·+7.72 | 3·-12.93 | 1·-31.6 | -11.0 |
| A2 | not fired | 156 | +399.7 | 90·+10.20 | 66·-7.85 | 10·-356.4 | +317.2 |
| F | fired | 0 | +0.0 | 0 | 0 | 0·+0.0 | +0.0 |
| F | not fired | 9 | -74.7 | 1·+7.70 | 8·-10.31 | 2·-65.7 | -82.4 |

skip-not-fired Δ (pre-registered direction): A1: skipped 233, Δ -413.5 $, w/o worst skipped -489.7; A2: skipped 156, Δ -399.7 $, w/o worst skipped -464.1; ALL: skipped 389, Δ -813.3 $, w/o worst skipped -889.5; A1+A2 day-block bootstrap Δ [-1402.4; -259.3]
reverse (skip fired, NOT pre-registered, informational): A1: Δ -22.8 $; A2: Δ -7.6 $; ALL: Δ -30.4 $
kept = fired, A1+A2: n 33, Σ +30.4 $ (base +843.6), Sharpe 0.53 (base 2.70), max DD 45.3 $ (9.1 %) (base 111.7), days between highs longest 108 / mean 32.8 / p90 100 (base 67 / 5.3 / 13)
fire rate by exit: stop 34: fired 2 (6 %); rt 324: fired 24 (7 %); trail 73: fired 7 (10 %); winners 244: 8 %, non-winners 187: 7 %
AUC pace(winner > non-winner) 0.476; pace(non-stop > stop) 0.518
stop share per group (fired / not fired / all): A1 4.2 % / 8.6 % / 8.2 %; A2 11.1 % / 6.4 % / 6.7 %
skipped A1+A2 by exit: stop 30·-1117.2, rt 293·+239.9, trail 66·+1690.6


# Flavor: ALL prints (secondary, extra 5 looks)

## all c0: W 5 s, K 3, Z 0.6 %

| group | set | n | Σ $ | wins n·avg | losses n·avg | stops n·Σ | Σ w/o best |
|---|---|---|---|---|---|---|---|
| ALL | fired | 46 | +100.2 | 27·+8.05 | 19·-6.16 | 2·-62.4 | +61.0 |
| ALL | not fired | 385 | +668.6 | 217·+10.27 | 168·-9.28 | 32·-1182.9 | +586.1 |
| A1 | fired | 29 | +73.4 | 17·+7.75 | 12·-4.86 | 1·-30.8 | +34.2 |
| A1 | not fired | 228 | +362.9 | 130·+10.32 | 98·-9.99 | 20·-760.8 | +309.6 |
| A2 | fired | 17 | +26.8 | 10·+8.56 | 7·-8.40 | 1·-31.6 | +8.2 |
| A2 | not fired | 148 | +380.5 | 86·+10.22 | 62·-8.03 | 10·-356.4 | +298.0 |
| F | fired | 0 | +0.0 | 0 | 0 | 0·+0.0 | +0.0 |
| F | not fired | 9 | -74.7 | 1·+7.70 | 8·-10.31 | 2·-65.7 | -82.4 |

skip-not-fired Δ (pre-registered direction): A1: skipped 228, Δ -362.9 $, w/o worst skipped -439.1; A2: skipped 148, Δ -380.5 $, w/o worst skipped -444.8; ALL: skipped 376, Δ -743.4 $, w/o worst skipped -819.6; A1+A2 day-block bootstrap Δ [-1294.3; -206.0]
reverse (skip fired, NOT pre-registered, informational): A1: Δ -73.4 $; A2: Δ -26.8 $; ALL: Δ -100.2 $
kept = fired, A1+A2: n 46, Σ +100.2 $ (base +843.6), Sharpe 1.37 (base 2.70), max DD 39.4 $ (7.9 %) (base 111.7), days between highs longest 105 / mean 27.3 / p90 60 (base 67 / 5.3 / 13)
fire rate by exit: stop 34: fired 2 (6 %); rt 324: fired 34 (10 %); trail 73: fired 10 (14 %); winners 244: 11 %, non-winners 187: 10 %
AUC pace(winner > non-winner) 0.492; pace(non-stop > stop) 0.498
stop share per group (fired / not fired / all): A1 3.4 % / 8.8 % / 8.2 %; A2 5.9 % / 6.8 % / 6.7 %
skipped A1+A2 by exit: stop 30·-1117.2, rt 283·+233.4, trail 63·+1627.1

## all c1: W 3 s, K 3, Z 0.6 %

| group | set | n | Σ $ | wins n·avg | losses n·avg | stops n·Σ | Σ w/o best |
|---|---|---|---|---|---|---|---|
| ALL | fired | 80 | +26.5 | 49·+7.89 | 31·-11.62 | 8·-293.5 | -7.9 |
| ALL | not fired | 351 | +742.4 | 195·+10.56 | 156·-8.44 | 26·-951.9 | +659.8 |
| A1 | fired | 46 | +5.3 | 30·+6.65 | 16·-12.13 | 4·-163.7 | -29.1 |
| A1 | not fired | 211 | +431.0 | 117·+10.89 | 94·-8.97 | 17·-628.0 | +377.7 |
| A2 | fired | 32 | +56.6 | 19·+9.86 | 13·-10.06 | 3·-97.1 | +27.5 |
| A2 | not fired | 133 | +350.7 | 77·+10.09 | 56·-7.61 | 8·-290.9 | +268.2 |
| F | fired | 2 | -35.4 | 0 | 2·-17.68 | 1·-32.7 | -32.7 |
| F | not fired | 7 | -39.4 | 1·+7.70 | 6·-7.85 | 1·-33.0 | -47.1 |

skip-not-fired Δ (pre-registered direction): A1: skipped 211, Δ -431.0 $, w/o worst skipped -507.2; A2: skipped 133, Δ -350.7 $, w/o worst skipped -415.1; ALL: skipped 344, Δ -781.8 $, w/o worst skipped -858.0; A1+A2 day-block bootstrap Δ [-1351.7; -229.0]
reverse (skip fired, NOT pre-registered, informational): A1: Δ -5.3 $; A2: Δ -56.6 $; ALL: Δ -61.9 $
kept = fired, A1+A2: n 78, Σ +61.9 $ (base +843.6), Sharpe 0.48 (base 2.70), max DD 155.5 $ (31.1 %) (base 111.7), days between highs longest 276 / mean 36.4 / p90 77 (base 67 / 5.3 / 13)
fire rate by exit: stop 34: fired 8 (24 %); rt 324: fired 53 (16 %); trail 73: fired 19 (26 %); winners 244: 20 %, non-winners 187: 17 %
AUC pace(winner > non-winner) 0.491; pace(non-stop > stop) 0.486
stop share per group (fired / not fired / all): A1 8.7 % / 8.1 % / 8.2 %; A2 9.4 % / 6.0 % / 6.7 %
skipped A1+A2 by exit: stop 25·-918.8, rt 265·+213.8, trail 54·+1486.8

## all c2: W 10 s, K 3, Z 0.6 %

| group | set | n | Σ $ | wins n·avg | losses n·avg | stops n·Σ | Σ w/o best |
|---|---|---|---|---|---|---|---|
| ALL | fired | 22 | +2.9 | 11·+5.80 | 11·-5.53 | 1·-31.6 | -15.6 |
| ALL | not fired | 409 | +765.9 | 233·+10.22 | 176·-9.18 | 33·-1213.7 | +683.4 |
| A1 | fired | 14 | -7.6 | 6·+2.54 | 8·-2.85 | 0·+0.0 | -13.6 |
| A1 | not fired | 243 | +443.9 | 141·+10.34 | 102·-9.94 | 21·-791.6 | +390.6 |
| A2 | fired | 8 | +10.5 | 5·+9.71 | 3·-12.68 | 1·-31.6 | -8.1 |
| A2 | not fired | 157 | +396.8 | 91·+10.06 | 66·-7.86 | 10·-356.4 | +314.3 |
| F | fired | 0 | +0.0 | 0 | 0 | 0·+0.0 | +0.0 |
| F | not fired | 9 | -74.7 | 1·+7.70 | 8·-10.31 | 2·-65.7 | -82.4 |

skip-not-fired Δ (pre-registered direction): A1: skipped 243, Δ -443.9 $, w/o worst skipped -520.1; A2: skipped 157, Δ -396.8 $, w/o worst skipped -461.1; ALL: skipped 400, Δ -840.7 $, w/o worst skipped -916.9; A1+A2 day-block bootstrap Δ [-1411.8; -286.0]
reverse (skip fired, NOT pre-registered, informational): A1: Δ +7.6 $; A2: Δ -10.5 $; ALL: Δ -2.9 $
kept = fired, A1+A2: n 22, Σ +2.9 $ (base +843.6), Sharpe 0.07 (base 2.70), max DD 39.2 $ (7.8 %) (base 111.7), days between highs longest 327 / mean 164.0 / p90 294 (base 67 / 5.3 / 13)
fire rate by exit: stop 34: fired 1 (3 %); rt 324: fired 17 (5 %); trail 73: fired 4 (5 %); winners 244: 5 %, non-winners 187: 6 %
AUC pace(winner > non-winner) 0.480; pace(non-stop > stop) 0.456
stop share per group (fired / not fired / all): A1 0.0 % / 8.6 % / 8.2 %; A2 12.5 % / 6.4 % / 6.7 %
skipped A1+A2 by exit: stop 31·-1148.0, rt 300·+262.4, trail 69·+1726.4

## all c3: W 5 s, K 2, Z 0.6 %

| group | set | n | Σ $ | wins n·avg | losses n·avg | stops n·Σ | Σ w/o best |
|---|---|---|---|---|---|---|---|
| ALL | fired | 104 | +243.0 | 61·+9.86 | 43·-8.33 | 8·-258.5 | +198.3 |
| ALL | not fired | 327 | +525.9 | 183·+10.07 | 144·-9.15 | 26·-986.9 | +443.4 |
| A1 | fired | 62 | +146.5 | 37·+8.93 | 25·-7.36 | 4·-128.9 | +107.3 |
| A1 | not fired | 195 | +289.8 | 110·+10.39 | 85·-10.03 | 17·-662.8 | +236.5 |
| A2 | fired | 40 | +131.8 | 24·+11.29 | 16·-8.69 | 3·-96.9 | +87.2 |
| A2 | not fired | 125 | +275.5 | 72·+9.63 | 53·-7.88 | 8·-291.1 | +192.9 |
| F | fired | 2 | -35.4 | 0 | 2·-17.68 | 1·-32.7 | -32.7 |
| F | not fired | 7 | -39.4 | 1·+7.70 | 6·-7.85 | 1·-33.0 | -47.1 |

skip-not-fired Δ (pre-registered direction): A1: skipped 195, Δ -289.8 $, w/o worst skipped -366.0; A2: skipped 125, Δ -275.5 $, w/o worst skipped -339.8; ALL: skipped 320, Δ -565.3 $, w/o worst skipped -641.5; A1+A2 day-block bootstrap Δ [-1092.5; -56.2]
reverse (skip fired, NOT pre-registered, informational): A1: Δ -146.5 $; A2: Δ -131.8 $; ALL: Δ -278.3 $
kept = fired, A1+A2: n 102, Σ +278.3 $ (base +843.6), Sharpe 1.94 (base 2.70), max DD 72.1 $ (14.4 %) (base 111.7), days between highs longest 105 / mean 14.3 / p90 33 (base 67 / 5.3 / 13)
fire rate by exit: stop 34: fired 8 (24 %); rt 324: fired 73 (23 %); trail 73: fired 23 (32 %); winners 244: 25 %, non-winners 187: 23 %
AUC pace(winner > non-winner) 0.492; pace(non-stop > stop) 0.498
stop share per group (fired / not fired / all): A1 6.5 % / 8.7 % / 8.2 %; A2 7.5 % / 6.4 % / 6.7 %
skipped A1+A2 by exit: stop 25·-953.9, rt 245·+196.1, trail 50·+1323.0

## all c4: W 5 s, K 5, Z 0.6 %

| group | set | n | Σ $ | wins n·avg | losses n·avg | stops n·Σ | Σ w/o best |
|---|---|---|---|---|---|---|---|
| ALL | fired | 15 | -41.0 | 8·+4.46 | 7·-10.95 | 2·-62.4 | -48.6 |
| ALL | not fired | 416 | +809.9 | 236·+10.21 | 180·-8.89 | 32·-1182.9 | +727.3 |
| A1 | fired | 9 | -27.7 | 4·+3.54 | 5·-8.37 | 1·-30.8 | -33.7 |
| A1 | not fired | 248 | +464.0 | 143·+10.20 | 105·-9.48 | 20·-760.8 | +410.7 |
| A2 | fired | 6 | -13.2 | 4·+5.39 | 2·-17.40 | 1·-31.6 | -20.8 |
| A2 | not fired | 159 | +420.6 | 92·+10.25 | 67·-7.79 | 10·-356.4 | +338.0 |
| F | fired | 0 | +0.0 | 0 | 0 | 0·+0.0 | +0.0 |
| F | not fired | 9 | -74.7 | 1·+7.70 | 8·-10.31 | 2·-65.7 | -82.4 |

skip-not-fired Δ (pre-registered direction): A1: skipped 248, Δ -464.0 $, w/o worst skipped -540.3; A2: skipped 159, Δ -420.6 $, w/o worst skipped -484.9; ALL: skipped 407, Δ -884.6 $, w/o worst skipped -960.8; A1+A2 day-block bootstrap Δ [-1435.1; -319.1]
reverse (skip fired, NOT pre-registered, informational): A1: Δ +27.7 $; A2: Δ +13.2 $; ALL: Δ +41.0 $
kept = fired, A1+A2: n 15, Σ -41.0 $ (base +843.6), Sharpe -0.92 (base 2.70), max DD 62.5 $ (12.5 %) (base 111.7), days between highs longest 328 / mean 328.0 / p90 328 (base 67 / 5.3 / 13)
fire rate by exit: stop 34: fired 2 (6 %); rt 324: fired 10 (3 %); trail 73: fired 3 (4 %); winners 244: 3 %, non-winners 187: 4 %
AUC pace(winner > non-winner) 0.492; pace(non-stop > stop) 0.498
stop share per group (fired / not fired / all): A1 11.1 % / 8.1 % / 8.2 %; A2 16.7 % / 6.3 % / 6.7 %
skipped A1+A2 by exit: stop 30·-1117.2, rt 307·+248.5, trail 70·+1753.3


# Appendix — descriptive, not cells

## Quintiles of the centre pace (sell, W 5 s, Z 0.6 %), A1+A2

| quintile | pace range | n | Σ $ | $ per trade | stops n·Σ |
|---|---|---|---|---|---|
| 1 | 0.0–0.7 | 85 | +237.7 | +2.80 | 6·-193.3 |
| 2 | 0.7–1.3 | 84 | +22.0 | +0.26 | 11·-430.5 |
| 3 | 1.3–2.1 | 84 | +296.2 | +3.53 | 3·-99.4 |
| 4 | 2.1–3.3 | 84 | +182.5 | +2.17 | 6·-227.5 |
| 5 | 3.3–15.8 | 85 | +105.2 | +1.24 | 6·-229.0 |

Buyer-aggressor pace (W 5 s, Z 0.6 %): AUC(non-stop > stop) 0.475; AUC(winner > non-winner) 0.531; fired at K 3: stops 2 of 34, others 21 of 397
Sell c0 fire rate A1 25 %, A2 24 %, F 11 %