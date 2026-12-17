# TK-1125 window: buy limits resting >= 4 % under the 30-s centre, one position per rung, at most 25 positions open at once (measured; read 171 dates 2025-12-12 … 2026-05-31 (test filter on the coin-day groups ['i']); fees maker 1.4 / taker 3.5 bps a side)

Protocol: Chronicle section «The window 14.11 – 13.12.2026» (`kb/task/TK-1125/prereg-window-2026-12-17.md`), read rule section 11. Run directories /data/tk1125/out-p5: done 11225 of 11225 coin-days, wall 2075 s (sum over the directories), coin-days of the read 6580 on 171 dates (510 coins), one-position fills 767445, stacked-line fills 775797, coin-days at the per-call event cap 0. Code (md5 of the LF form): pass5.py 70c1e34ae39e99fe106e467e4b3cdc82, wick_armed.py acc07cd3c9121ae42c936c12ed15b819, wick_sample.py 7b27bdfdf0859e81deb069f871439872, pass4.py 3b228167395fc1e1b4decc0e2166349e, unpicked.py 4483dc2f4f3871d359531b0c056e66a6, critic_pass5.py 55d296825cc4acd67e2c8425b522e8ca, window.py 605212f444c7afa685840d4c4617b4db. Money: % of the notional of one limit, L 4 ms; line A: size = min(X, capA), the exit completes; line B: size = min(X, capA, capX) for wins, losses in full (модель: no queue, no impact, capacity = printed notional, Binance tape). Intervals: 90 % percentile bootstrap, 4 000 resamples, ratio of sums, the unit named: coin-day = every coin-day of the read (fills or not), date = every calendar date of the read. The cap: the fills of the row in time order, a fill at t is taken when fewer than K taken positions satisfy fill + 2 L <= t < exit print + 2 L (`critic_pass5.cap_admit`); every row beside is capped on its own fills.

## 0. Reconciliation before any number

- Identity check: the one-position events (`rearm = 2`) equal the stacked events (`rearm = 0`, all 36 event columns) on 48 of 48 seeded coin-days (seed 1131) with fills and no stacked fill; on all 3932 such coin-days of the read: 3932; not equal: [].
- Stacked fills (the same rung's earlier position still open at L 4 ms) among the 767445 one-position fills: 0 (the property of the machine: 0). Stacked-line fills that were refills of a busy rung: 9666 of 775797.
- Fills of the one-position line that the stacked list did not hold: 1110 of 767445; planned coin-days not in the events (skipped by `prep_day` — no tape or too short — or cut by the deadline): 0 (the run logs list them).

## 1. The deciding row: D1 under at most 25 positions open at once, line B at a 500 $ limit

**Net $ a fill on line B at 500 $: +2.33 $ [+1.20, +3.52] over coin-days, [+1.03, +3.65] over dates (2531 fills). Outcome 1 by the rule of section 11: «plus on unseen days at 500 $ a limit and 25 positions at once».**

- Same-depth twin beside: real − twin +1.296 % a fill over 2531 fills with a twin (twin alone -0.422 %). Real above the twin: no label beside.
- Fills 2531; coin-days with a fill 1168 of 6580; dates with a fill 170 of 171. Net % of one limit a fill +0.874 % [+0.636, +1.128] over coin-days, [+0.571, +1.173] over dates.
- Wins 883 × +5.78 %; small losses (time-out or day end, loss < the distance) 1367 × +0.29 %; big losses (net <= −distance) 281 × -11.70 %; worst fill -58.1 %.
- Sum +2212.3 % of one limit; line B at 500 $ sum +5,906 $ = +47.2% of 12,500 $ (модель: capacity = printed notional, no queue).

| size | A per fill [coin-days] | A sum | B per fill [coin-days] | B sum |
|---|---|---|---|---|
| 100 $ | +0.85 $ [+0.61, +1.10] | +2,149 $ | +0.74 $ [+0.51, +0.99] | +1,881 $ |
| 500 $ | +3.79 $ [+2.63, +5.01] | +9,583 $ | +2.33 $ [+1.20, +3.52] | +5,906 $ |
| 1000 $ | +6.80 $ [+4.58, +9.12] | +17,211 $ | +2.76 $ [+0.65, +4.98] | +6,997 $ |

- Concentration (share of the sum in %): best coin-day 4%, best date 11% (its share of line B 13%), best 5 coin-days 19%, top-10 fills 10%; without the best 5 coin-days +0.724 % a fill.
- D1 under the cap: 2531 fills, sum +2212.3 % of one limit, 1168 coin-days, 170 dates, 267 coins
  - best 5 coin-days: BROCCOLI714USDT 2025-12-31 (8 fills, +98.7 %, share 4%, twin -0.5 %, in-state h 4.1); POWERUSDT 2026-02-26 (14 fills, +94.5 %, share 4%, twin +30.7 %, in-state h 14.0); ARIAUSDT 2026-04-09 (14 fills, +82.2 %, share 4%, twin +56.8 %, in-state h 11.8); SIRENUSDT 2026-04-04 (26 fills, +82.1 %, share 4%, twin +17.6 %, in-state h 19.1); SKYAIUSDT 2026-04-20 (6 fills, +71.7 %, share 3%, twin +9.5 %, in-state h 6.1)
  - worst 5 coin-days: AIOTUSDT 2026-04-03 (37 fills, -53.7 %, share -2%, twin +3.8 %, in-state h 23.6); QUSDT 2026-03-04 (2 fills, -60.0 %, share -3%, twin -0.2 %, in-state h 2.3); LYNUSDT 2026-03-20 (4 fills, -66.2 %, share -3%, twin +4.2 %, in-state h 11.9); LIGHTUSDT 2026-01-01 (6 fills, -69.6 %, share -3%, twin -3.6 %, in-state h 17.0); BANUSDT 2026-03-18 (9 fills, -82.1 %, share -4%, twin -3.5 %, in-state h 10.1)
  - best 5 dates (36% of the sum): 2026-01-31 +250.8, 2026-04-04 +162.5, 2026-04-17 +129.9, 2026-04-09 +129.6, 2026-04-05 +117.1; best 5 coins (30%): SIRENUSDT +207.4, ARIAUSDT +138.3, BROCCOLI714USDT +116.9, BULLAUSDT +100.2, POWERUSDT +91.7
  - best 5 dates with their same-depth twins: 2026-01-31 +250.8 % (64 fills, B +766 $, twin +68.3 %); 2026-04-04 +162.5 % (50 fills, B +626 $, twin -2.1 %); 2026-04-17 +129.9 % (79 fills, B +573 $, twin -30.5 %); 2026-04-09 +129.6 % (23 fills, B +520 $, twin +35.4 %); 2026-04-05 +117.1 % (38 fills, B +468 $, twin -53.6 %)
  - worst 5 dates with their twins: 2026-04-18 -62.1 % (63 fills, B -438 $, twin -129.0 %); 2026-05-28 -63.4 % (24 fills, B -330 $, twin +35.5 %); 2026-01-01 -65.7 % (9 fills, B -280 $, twin -30.0 %); 2026-03-20 -75.3 % (13 fills, B -306 $, twin -29.2 %); 2026-03-18 -83.6 % (17 fills, B -399 $, twin -22.3 %)
- Worst fill: LIGHTUSDT 2026-01-01 -58.1 % of the limit (B -226.6 $).

| week | dates | fills | net sum, % | net / fill | B at 500 $ sum | B / fill |
|---|---|---|---|---|---|---|
| 2025-W50 | 3 | 38 | +56.8 | +1.495 % | +180 $ | +4.74 $ |
| 2025-W51 | 7 | 112 | +1.9 | +0.017 % | -116 $ | -1.04 $ |
| 2025-W52 | 7 | 36 | +13.4 | +0.372 % | +26 $ | +0.71 $ |
| 2026-W01 | 7 | 78 | +3.4 | +0.044 % | -65 $ | -0.83 $ |
| 2026-W02 | 7 | 23 | +41.5 | +1.804 % | +204 $ | +8.86 $ |
| 2026-W03 | 7 | 37 | -15.0 | -0.406 % | -81 $ | -2.20 $ |
| 2026-W04 | 7 | 75 | +89.7 | +1.196 % | +340 $ | +4.54 $ |
| 2026-W05 | 7 | 132 | +351.1 | +2.660 % | +1,126 $ | +8.53 $ |
| 2026-W06 | 7 | 104 | +154.9 | +1.490 % | +369 $ | +3.55 $ |
| 2026-W07 | 7 | 49 | +63.5 | +1.296 % | +289 $ | +5.89 $ |
| 2026-W08 | 7 | 25 | +37.4 | +1.496 % | +166 $ | +6.63 $ |
| 2026-W09 | 7 | 91 | +134.6 | +1.479 % | +629 $ | +6.91 $ |
| 2026-W10 | 7 | 42 | -66.4 | -1.581 % | -349 $ | -8.30 $ |
| 2026-W11 | 7 | 36 | -60.9 | -1.692 % | -327 $ | -9.08 $ |
| 2026-W12 | 7 | 61 | -159.7 | -2.618 % | -726 $ | -11.90 $ |
| 2026-W13 | 7 | 110 | +65.0 | +0.591 % | -49 $ | -0.45 $ |
| 2026-W14 | 7 | 268 | +357.9 | +1.335 % | +1,163 $ | +4.34 $ |
| 2026-W15 | 7 | 166 | +342.1 | +2.061 % | +1,298 $ | +7.82 $ |
| 2026-W16 | 7 | 427 | +291.8 | +0.683 % | +462 $ | +1.08 $ |
| 2026-W17 | 7 | 193 | +275.8 | +1.429 % | +888 $ | +4.60 $ |
| 2026-W18 | 7 | 123 | +93.8 | +0.762 % | +292 $ | +2.38 $ |
| 2026-W19 | 7 | 91 | +44.1 | +0.485 % | +79 $ | +0.87 $ |
| 2026-W20 | 7 | 41 | +40.5 | +0.987 % | +89 $ | +2.16 $ |
| 2026-W21 | 7 | 59 | -2.9 | -0.049 % | -51 $ | -0.86 $ |
| 2026-W22 | 7 | 114 | +58.0 | +0.509 % | +70 $ | +0.61 $ |

- Line B at 500 $ by date: sum +5,906 $, dates above / below zero 109 / 61 (of 171), largest draw-down -1,492 $ (ends 2026-03-28), longest run below the earlier high 37 dates, worst date 2026-04-18 -438 $, best date 2026-01-31 +766 $.

| date | fills | net sum, % | B at 500 $ sum | coins |
|---|---|---|---|---|
| 2025-12-12 | 4 | -20.0 | -100 $ | 3 |
| 2025-12-13 | 8 | +27.5 | +118 $ | 4 |
| 2025-12-14 | 26 | +49.3 | +162 $ | 8 |
| 2025-12-15 | 22 | -26.3 | -177 $ | 13 |
| 2025-12-16 | 23 | +23.3 | +61 $ | 13 |
| 2025-12-17 | 16 | +41.0 | +179 $ | 9 |
| 2025-12-18 | 15 | -15.1 | -75 $ | 9 |
| 2025-12-19 | 10 | -19.6 | -74 $ | 4 |
| 2025-12-20 | 10 | -12.3 | -68 $ | 7 |
| 2025-12-21 | 16 | +10.9 | +38 $ | 7 |
| 2025-12-22 | 7 | +17.7 | +67 $ | 4 |
| 2025-12-23 | 10 | +0.2 | -20 $ | 7 |
| 2025-12-24 | 2 | +9.1 | +45 $ | 2 |
| 2025-12-25 | 8 | -1.5 | -6 $ | 5 |
| 2025-12-26 | 1 | +1.7 | +8 $ | 1 |
| 2025-12-27 | 3 | -9.7 | -49 $ | 3 |
| 2025-12-28 | 5 | -4.0 | -20 $ | 4 |
| 2025-12-29 | 7 | +14.0 | +70 $ | 5 |
| 2025-12-30 | 4 | -38.7 | -229 $ | 1 |
| 2025-12-31 | 26 | +107.7 | +473 $ | 13 |
| 2026-01-01 | 9 | -65.7 | -280 $ | 4 |
| 2026-01-02 | 10 | +17.9 | +82 $ | 4 |
| 2026-01-03 | 11 | -19.3 | -123 $ | 4 |
| 2026-01-04 | 11 | -12.5 | -58 $ | 5 |
| 2026-01-05 | 7 | +11.3 | +57 $ | 6 |
| 2026-01-06 | 3 | +3.2 | +13 $ | 3 |
| 2026-01-07 | 8 | +16.3 | +81 $ | 6 |
| 2026-01-08 | 2 | +5.2 | +26 $ | 1 |
| 2026-01-09 | 0 | +0.0 | +0 $ | 0 |
| 2026-01-10 | 2 | +3.8 | +19 $ | 1 |
| 2026-01-11 | 1 | +1.6 | +8 $ | 1 |
| 2026-01-12 | 1 | +5.2 | +26 $ | 1 |
| 2026-01-13 | 8 | -15.6 | -68 $ | 6 |
| 2026-01-14 | 7 | -15.4 | -77 $ | 5 |
| 2026-01-15 | 9 | +4.6 | +26 $ | 6 |
| 2026-01-16 | 8 | -11.0 | -55 $ | 6 |
| 2026-01-17 | 3 | +13.8 | +50 $ | 3 |
| 2026-01-18 | 1 | +3.4 | +17 $ | 1 |
| 2026-01-19 | 9 | +39.2 | +144 $ | 5 |
| 2026-01-20 | 12 | +16.7 | +71 $ | 4 |
| 2026-01-21 | 6 | +11.7 | +59 $ | 4 |
| 2026-01-22 | 18 | +12.8 | +61 $ | 8 |
| 2026-01-23 | 12 | +15.0 | +58 $ | 6 |
| 2026-01-24 | 11 | -19.7 | -95 $ | 6 |
| 2026-01-25 | 7 | +14.1 | +43 $ | 5 |
| 2026-01-26 | 4 | -3.6 | -18 $ | 3 |
| 2026-01-27 | 5 | +11.7 | +36 $ | 2 |
| 2026-01-28 | 6 | +25.8 | +84 $ | 5 |
| 2026-01-29 | 12 | -1.0 | -6 $ | 7 |
| 2026-01-30 | 10 | +16.9 | +59 $ | 8 |
| 2026-01-31 | 64 | +250.8 | +766 $ | 50 |
| 2026-02-01 | 31 | +50.6 | +205 $ | 8 |
| 2026-02-02 | 24 | +18.7 | +16 $ | 4 |
| 2026-02-03 | 8 | +1.1 | +6 $ | 7 |
| 2026-02-04 | 6 | -2.2 | -11 $ | 4 |
| 2026-02-05 | 9 | +1.3 | -13 $ | 8 |
| 2026-02-06 | 28 | +108.5 | +311 $ | 25 |
| 2026-02-07 | 17 | +63.0 | +238 $ | 3 |
| 2026-02-08 | 12 | -35.5 | -178 $ | 4 |
| 2026-02-09 | 4 | +4.6 | +4 $ | 3 |
| 2026-02-10 | 4 | +1.3 | +6 $ | 4 |
| 2026-02-11 | 9 | +18.8 | +94 $ | 4 |
| 2026-02-12 | 10 | +9.6 | +22 $ | 6 |
| 2026-02-13 | 7 | +21.7 | +111 $ | 4 |
| 2026-02-14 | 6 | -9.2 | -21 $ | 5 |
| 2026-02-15 | 9 | +16.8 | +72 $ | 7 |
| 2026-02-16 | 7 | +8.3 | +41 $ | 4 |
| 2026-02-17 | 4 | +8.2 | +39 $ | 4 |
| 2026-02-18 | 1 | +4.1 | +1 $ | 1 |
| 2026-02-19 | 4 | -1.0 | -5 $ | 3 |
| 2026-02-20 | 1 | +4.7 | +23 $ | 1 |
| 2026-02-21 | 5 | +8.8 | +44 $ | 3 |
| 2026-02-22 | 3 | +4.3 | +22 $ | 3 |
| 2026-02-23 | 14 | -23.6 | -127 $ | 9 |
| 2026-02-24 | 8 | +27.3 | +136 $ | 4 |
| 2026-02-25 | 13 | -5.4 | +4 $ | 4 |
| 2026-02-26 | 35 | +107.8 | +503 $ | 9 |
| 2026-02-27 | 12 | +19.7 | +77 $ | 8 |
| 2026-02-28 | 5 | -2.5 | -12 $ | 3 |
| 2026-03-01 | 4 | +11.2 | +47 $ | 2 |
| 2026-03-02 | 7 | -4.0 | +13 $ | 3 |
| 2026-03-03 | 10 | -23.7 | -123 $ | 4 |
| 2026-03-04 | 11 | -55.7 | -280 $ | 5 |
| 2026-03-05 | 3 | +4.6 | +1 $ | 3 |
| 2026-03-06 | 4 | +5.3 | +26 $ | 3 |
| 2026-03-07 | 4 | +2.4 | +12 $ | 4 |
| 2026-03-08 | 3 | +4.6 | +2 $ | 2 |
| 2026-03-09 | 1 | +1.8 | +9 $ | 1 |
| 2026-03-10 | 7 | -9.9 | -72 $ | 4 |
| 2026-03-11 | 4 | +4.4 | +22 $ | 4 |
| 2026-03-12 | 7 | -14.5 | -69 $ | 3 |
| 2026-03-13 | 4 | -36.6 | -183 $ | 3 |
| 2026-03-14 | 5 | +24.0 | +120 $ | 3 |
| 2026-03-15 | 8 | -30.0 | -154 $ | 5 |
| 2026-03-16 | 2 | +8.3 | +41 $ | 2 |
| 2026-03-17 | 6 | +14.2 | +71 $ | 4 |
| 2026-03-18 | 17 | -83.6 | -399 $ | 8 |
| 2026-03-19 | 10 | +7.4 | +37 $ | 7 |
| 2026-03-20 | 13 | -75.3 | -306 $ | 8 |
| 2026-03-21 | 1 | -1.9 | -10 $ | 1 |
| 2026-03-22 | 12 | -28.7 | -160 $ | 5 |
| 2026-03-23 | 31 | +36.2 | +58 $ | 8 |
| 2026-03-24 | 24 | +19.5 | -4 $ | 6 |
| 2026-03-25 | 4 | +16.1 | +58 $ | 3 |
| 2026-03-26 | 8 | +0.8 | -81 $ | 7 |
| 2026-03-27 | 11 | +21.7 | +113 $ | 4 |
| 2026-03-28 | 24 | -38.1 | -222 $ | 8 |
| 2026-03-29 | 8 | +8.7 | +28 $ | 6 |
| 2026-03-30 | 4 | -0.9 | -16 $ | 3 |
| 2026-03-31 | 11 | +38.2 | +176 $ | 6 |
| 2026-04-01 | 22 | +22.9 | +87 $ | 9 |
| 2026-04-02 | 83 | +38.2 | -6 $ | 19 |
| 2026-04-03 | 60 | -20.1 | -170 $ | 16 |
| 2026-04-04 | 50 | +162.5 | +626 $ | 8 |
| 2026-04-05 | 38 | +117.1 | +468 $ | 11 |
| 2026-04-06 | 17 | +39.1 | +149 $ | 9 |
| 2026-04-07 | 14 | -7.5 | -38 $ | 9 |
| 2026-04-08 | 7 | -6.1 | -34 $ | 6 |
| 2026-04-09 | 23 | +129.6 | +520 $ | 6 |
| 2026-04-10 | 30 | +62.6 | +297 $ | 11 |
| 2026-04-11 | 49 | +78.5 | +208 $ | 13 |
| 2026-04-12 | 26 | +45.8 | +196 $ | 11 |
| 2026-04-13 | 45 | +63.4 | +244 $ | 14 |
| 2026-04-14 | 86 | +41.7 | -78 $ | 24 |
| 2026-04-15 | 51 | +11.9 | +48 $ | 13 |
| 2026-04-16 | 63 | +105.5 | +229 $ | 25 |
| 2026-04-17 | 79 | +129.9 | +573 $ | 26 |
| 2026-04-18 | 63 | -62.1 | -438 $ | 24 |
| 2026-04-19 | 40 | +1.6 | -116 $ | 12 |
| 2026-04-20 | 41 | +114.6 | +360 $ | 13 |
| 2026-04-21 | 41 | +47.1 | +180 $ | 13 |
| 2026-04-22 | 27 | +16.3 | +39 $ | 11 |
| 2026-04-23 | 29 | -9.6 | -114 $ | 9 |
| 2026-04-24 | 20 | +25.3 | +111 $ | 14 |
| 2026-04-25 | 21 | +58.6 | +216 $ | 13 |
| 2026-04-26 | 14 | +23.5 | +96 $ | 8 |
| 2026-04-27 | 16 | -26.6 | -134 $ | 7 |
| 2026-04-28 | 6 | -0.4 | +3 $ | 6 |
| 2026-04-29 | 23 | +52.4 | +211 $ | 10 |
| 2026-04-30 | 11 | -12.0 | -81 $ | 8 |
| 2026-05-01 | 14 | +30.6 | +150 $ | 11 |
| 2026-05-02 | 10 | +17.9 | +66 $ | 5 |
| 2026-05-03 | 43 | +32.0 | +77 $ | 12 |
| 2026-05-04 | 19 | -12.6 | -125 $ | 10 |
| 2026-05-05 | 10 | +24.1 | +121 $ | 7 |
| 2026-05-06 | 10 | +3.5 | +2 $ | 6 |
| 2026-05-07 | 13 | +30.4 | +125 $ | 9 |
| 2026-05-08 | 13 | -1.8 | -33 $ | 8 |
| 2026-05-09 | 14 | -8.0 | -53 $ | 9 |
| 2026-05-10 | 12 | +8.5 | +43 $ | 8 |
| 2026-05-11 | 4 | +17.8 | +52 $ | 3 |
| 2026-05-12 | 5 | +12.2 | +48 $ | 5 |
| 2026-05-13 | 6 | -2.7 | -14 $ | 4 |
| 2026-05-14 | 11 | -1.0 | -5 $ | 5 |
| 2026-05-15 | 8 | +10.2 | +1 $ | 6 |
| 2026-05-16 | 3 | -0.3 | -1 $ | 3 |
| 2026-05-17 | 4 | +4.3 | +9 $ | 4 |
| 2026-05-18 | 4 | -3.7 | -18 $ | 4 |
| 2026-05-19 | 12 | -14.3 | -64 $ | 6 |
| 2026-05-20 | 9 | -23.6 | -131 $ | 3 |
| 2026-05-21 | 13 | +24.4 | +92 $ | 6 |
| 2026-05-22 | 12 | +5.3 | +27 $ | 9 |
| 2026-05-23 | 4 | -1.9 | -10 $ | 3 |
| 2026-05-24 | 5 | +10.9 | +54 $ | 5 |
| 2026-05-25 | 9 | +6.4 | +14 $ | 5 |
| 2026-05-26 | 14 | +12.9 | +56 $ | 7 |
| 2026-05-27 | 12 | +32.7 | +89 $ | 3 |
| 2026-05-28 | 24 | -63.4 | -330 $ | 9 |
| 2026-05-29 | 24 | +26.6 | +73 $ | 11 |
| 2026-05-30 | 20 | +30.2 | +105 $ | 10 |
| 2026-05-31 | 11 | +12.6 | +63 $ | 9 |

| coins filled in the same 10 minutes (capped row) | buckets | fills | net / fill | B at 500 $ sum |
|---|---|---|---|---|
| 1 | 1860 | 2003 | +0.864 % | +5,127 $ |
| 2 – 4 | 179 | 437 | +0.297 % | -281 $ |
| 5 – 9 | 4 | 21 | +2.364 % | +188 $ |
| >= 10 | 3 | 70 | +4.324 % | +873 $ |

- Largest number of positions open at once without the cap: 25 = 12,500 $ at 500 $ (2026-01-31 17:13:14); with the cap: 25.

## 2. Rows beside (described; the cap is applied to the row's own fills)

| row | cap | fills | coin-days / dates with a fill | net / fill [coin-days] | [dates] | B at 500 $ / fill [coin-days] | [dates] | B at 500 $ sum | peak open at once | real − same-depth twin |
|---|---|---|---|---|---|---|---|---|---|---|
| D1 (the deciding row) | 25 | 2531 | 1168 / 170 | +0.874 % [+0.636, +1.128] | [+0.571, +1.173] | +2.33 $ [+1.20, +3.52] | [+1.03, +3.65] | +5,906 $ | 25 | +1.296 % |
| D1, no cap | none | 2531 | 1168 / 170 | +0.874 % [+0.636, +1.128] | [+0.571, +1.173] | +2.33 $ [+1.20, +3.52] | [+1.03, +3.65] | +5,906 $ | 25 | +1.296 % |
| D1, 10 positions | 10 | 2496 | 1140 / 170 | +0.817 % [+0.577, +1.073] | [+0.536, +1.092] | +2.16 $ [+1.04, +3.34] | [+0.89, +3.44] | +5,396 $ | 10 | +1.262 % |
| D1 first fill per rung per coin-day | 25 | 1637 | 1168 / 170 | +0.769 % [+0.521, +1.020] | [+0.452, +1.087] | +1.82 $ [+0.62, +3.01] | [+0.50, +3.15] | +2,974 $ | 23 | +0.962 % |
| D1 first fill of the coin-day | 25 | 1168 | 1168 / 170 | +0.782 % [+0.525, +1.045] | [+0.438, +1.133] | +1.84 $ [+0.62, +3.10] | [+0.41, +3.28] | +2,153 $ | 21 | +1.093 % |
| D1, range 60 s before < 10 % | 25 | 722 | 603 / 155 | +0.934 % [+0.641, +1.213] | [+0.453, +1.424] | +2.97 $ [+1.55, +4.33] | [+1.18, +4.70] | +2,141 $ | 23 | +0.831 % |
| D1, range 60 s before >= 10 % | 25 | 1783 | 742 / 165 | +0.874 % [+0.563, +1.205] | [+0.524, +1.212] | +2.20 $ [+0.77, +3.69] | [+0.63, +3.76] | +3,917 $ | 6 | +1.507 % |
| D1 at L 2 ms (net only) | 25 | 2531 | 1168 / 170 | +0.885 % [+0.648, +1.137] | [+0.584, +1.184] | n/a | n/a | n/a | 25 | +1.307 % |
| D1 at L 230 ms (net only) | 25 | 2531 | 1168 / 170 | +0.827 % [+0.583, +1.086] | [+0.519, +1.130] | n/a | n/a | n/a | 25 | +1.249 % |
| D1 at fees 2 / 5.5 (net only) | 25 | 2531 | 1168 / 170 | +0.853 % [+0.615, +1.107] | [+0.550, +1.151] | n/a | n/a | n/a | 25 | +1.275 % |
| sell over, level >= 4 % (the mirror) | 25 | 1626 | 808 / 166 | +0.463 % [+0.148, +0.775] | [+0.163, +0.758] | +0.76 $ [-0.76, +2.27] | [-0.63, +2.11] | +1,232 $ | 5 | n/a |

- The uncapped row against the capped one: line B at 500 $ sum +5,906 $ against +5,906 $ (gap +0 $); the uncapped fills outside the moments with >= 10 coins filled in the same 10 minutes sum +5,033 $ (70 of 2531 fills are in such moments, 3 moments, their sum +873 $). No: the uncapped row is not above the capped one only through such moments (or is not above it).

- The continuation with a taker entry on the 2531 capped D1 fills (taker entry WITH the move at the first print later than the fill + 4 ms, taker exit at the first print through the centre or after 600 s, taker fee 3.5 bps both ways): entered 2526, no trade 5, net -0.693 % an entered fill, sum -1749.7 % of one limit, = -8,748 $ at 500 $ with no capacity cut (модель).

## 3. «Virtual» (described, no real order): the refill of a busy rung on the stacked machine (`rearm = 0`), reactions known before its print

Stacked line, D fills (buy under, level >= 4 %): 2644, net +0.843 % a fill; of them refills of a busy rung 128 at -0.326 % a fill (sum -41.7 % of one limit); free-rung fills 2516 at +0.903 %; the one-position line on the same read: 2531 D1 fills at +0.874 %.

| reaction | skipped refills | net / fill | sum, % of one limit | B at 500 $ per fill | dates |
|---|---|---|---|---|---|
| all skipped refills | 128 | -0.326 % | -41.7 | -2.40 $ | 22 |
| decay (last 500 ms <= 25 % of its peak since the earlier fill) | 2 | -3.635 % | -7.3 | -36.59 $ | 2 |
| no decay | 126 | -0.273 % | -34.4 | -1.85 $ | 20 |
| flip (>= 5 prints and with-us share >= 60 % in the last 1 s) | 2 | +5.612 % | +11.2 | +17.51 $ | 1 |
| no flip | 126 | -0.420 % | -52.9 | -2.71 $ | 21 |
| turn (retrace >= 25 % of the way to the centre) | 76 | +0.358 % | +27.2 | +1.63 $ | 15 |
| no turn | 52 | -1.325 % | -68.9 | -8.28 $ | 13 |
| ... 0.25 – 1 | 2 | -6.900 % | -13.8 | -34.50 $ | 2 |
| ... >= 1 | 126 | -0.221 % | -27.9 | -1.89 $ | 21 |
| ... 0.5 – 1 | 2 | -6.900 % | -13.8 | -34.50 $ | 2 |
| ... >= 1 | 126 | -0.221 % | -27.9 | -1.89 $ | 21 |

## 4. Bybit tape companion

- not on srv: `/data/bybit-tape` holds the earlier 20 coin-days only and no date of this read; nothing was downloaded in this task. No sentence about Bybit.
