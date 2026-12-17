# TK-1125 pass 5: one position per rung at L 4 ms (measured, seen data <= 2026-11-13, 14.11 – 13.12.2026 unopened; fees maker 2 / taker 5.5 bps a side)

Draw: seed 1129, facts {"stacked_coin_days_a": 3772, "stacked_coin_days_b": 825, "stacked_fills_a": 21787, "stacked_fills_b": 2627, "unstacked_with_fills_a": 3803, "unstacked_with_fills_b": 1160, "unstacked_a_all": 3803, "in_state_population_b_window": 8580, "set_b_rows": 2000, "set_i": 6580, "n_rows": 11225}. Done 11225 of 11225 coin-days, wall 2075 s, fills of the one-position line in the new run 1438361, of the stacked line 1469028, coin-days at the per-call event cap 0. Machine, cell D1 and the reading rule: header of `tools/p42/tk1125/pass5.py` (written before the run). Money: % of the notional of one limit (0.01 % = 0.10 $ at a 1 000 $ limit), L 4 ms, line A: size = min(X, capA), the exit completes; line B: size = min(X, capA, capX) for wins, losses in full (модель: no queue, no impact, capacity = printed notional). Intervals: 90 % percentile bootstrap, 4 000 resamples, the unit named (coin-day = every coin-day of the set, fills or not). Twin = the same fill entered at a random print of the same coin-day (same-depth twin: where the fill's rung would put its level >= 4 % away). The stacked-line and the one-position numbers of the same coin-days sit side by side where named.

## 0. Reconciliation and the property of the machine

- The stacked line (`rearm = 0`) of this run equals the stored pass-4 events (all 36 event columns) on 4597 of 4597 stacked coin-days; not equal: [].
- Identity check on 48 coin-days with fills and no stacked fill: one-position events = stacked events = stored pass-4 events, and the columns X (continuation, lagged tags, both twins) equal the stored ones, on 48 of 48; not equal: [].
- Property: stacked fills (the same rung's earlier position still open at L 4 ms, the critic's rule) among the 1438361 one-position fills: 0; among the 1469028 stacked-line fills of the same coin-days: 34080.
- Fills of the one-position line that the stacked (L 0) list did not hold: 2970 of 1438361 (D1 fills: 73 of 5559); on the coin-days with no stacked fill 0.
- Coin-days of the corrected sets: a 7575, b 2000, i 6580; the last date opened 2026-11-13.


## set i — 6580 never-opened in-state coin-days, 2025-12-12 … 2026-05-31 (the deciding set)

months in the set: 2025-12, 2026-01, 2026-02, 2026-03, 2026-04, 2026-05; coin-days 6580, calendar dates 171

### 1. Result and noise

| cell | fills (coin-days with a fill) | net / fill, % of the limit [90 %, coin-day] | [90 %, date] | $ per 1 000 $ limit, tiny size | wins n × net | small n × net | big losses n × net | worst fill | months > 0 (net) | last three months: net / fill [90 %] (fills) | the bar: 2.5 × SE |
|---|---|---|---|---|---|---|---|---|---|---|---|
| D1 | 2531 (1168) | +0.853 % [+0.615, +1.107] | [+0.550, +1.151] | +8.53 $ | 883 × +5.76 % | 1366 × +0.27 % | 282 × -11.70 % | -58.1 % | 5 of 6 | +0.722 % [+0.429, +1.016] (1735) | +0.374 % |
| D1 first touch (the first fill per coin-day per rung) | 1637 (1168) | +0.747 % [+0.499, +0.999] | [+0.430, +1.066] | +7.47 $ | 506 × +5.54 % | 959 × +0.36 % | 172 × -11.19 % | -55.2 % | 4 of 6 | +0.677 % [+0.355, +0.985] (1051) | +0.379 % |
| D1 first fill of the coin-day | 1168 (1168) | +0.760 % [+0.503, +1.023] | [+0.416, +1.112] | +7.60 $ | 352 × +5.24 % | 702 × +0.47 % | 114 × -11.27 % | -55.2 % | 4 of 6 | +0.601 % [+0.255, +0.935] (718) | +0.395 % |
| D1, range 60 s before < 10 % | 722 (603) | +0.911 % [+0.618, +1.190] | [+0.429, +1.402] | +9.11 $ | 156 × +5.02 % | 517 × +0.76 % | 49 × -10.60 % | -53.8 % | 5 of 6 | +0.741 % [+0.394, +1.075] (424) | +0.435 % |
| D1, range 60 s before >= 10 % | 1783 (742) | +0.854 % [+0.543, +1.185] | [+0.503, +1.192] | +8.54 $ | 723 × +5.93 % | 831 × -0.05 % | 229 × -11.88 % | -58.1 % | 5 of 6 | +0.765 % [+0.407, +1.135] (1300) | +0.488 % |
| S 8 d, range >= 30 % 60 s before | 400 (233) | +0.692 % [+0.091, +1.253] | [+0.155, +1.230] | +6.92 $ | 229 × +4.11 % | 106 × -0.29 % | 65 × -9.75 % | -56.5 % | 5 of 6 | +0.671 % [-0.150, +1.442] (270) | +0.883 % |
| W 8 d, range >= 10 % at the fill | 5732 (2383) | +0.316 % [+0.234, +0.398] | [+0.227, +0.405] | +3.16 $ | 2903 × +2.30 % | 1959 × -0.14 % | 870 × -5.28 % | -56.5 % | 5 of 6 | +0.377 % [+0.270, +0.483] (3649) | +0.125 % |
| sell over, level >= 4 % (the mirror, one position per rung) | 1626 (808) | +0.442 % [+0.128, +0.754] | [+0.143, +0.738] | +4.42 $ | 657 × +5.56 % | 716 × +0.15 % | 253 × -12.02 % | -84.9 % | 5 of 6 | +0.315 % [-0.063, +0.684] (1072) | +0.476 % |

### 2. Money at a size and beside (latency, fees)

| cell | A at 500 $ per fill [90 %] | B at 500 $ per fill [90 %] | A at 1 000 $ | B at 1 000 $ [90 %] | per 1 000 $ of the limit: A / B at 500 $ | B at 500 $ months > 0 | B at 1 000 $ months > 0 | net / fill at L 2 ms / L 230 ms | fees 2 / 5.5 (VIP 0) net / fill |
|---|---|---|---|---|---|---|---|---|---|
| D1 | +3.69 [+2.53, +4.91] $ | +2.24 [+1.10, +3.42] $ | +6.61 [+4.39, +8.93] $ | +2.58 [+0.47, +4.80] $ | +7.37 / +4.47 $ | 5 of 6 | 5 of 6 | +0.864 % / +0.806 % | +0.853 % |
| D1 first touch (the first fill per coin-day per rung) | +3.03 [+1.80, +4.26] $ | +1.72 [+0.52, +2.91] $ | +5.34 [+2.92, +7.75] $ | +1.72 [-0.61, +4.03] $ | +6.07 / +3.44 $ | 4 of 6 | 3 of 6 | +0.764 % / +0.688 % | +0.747 % |
| D1 first fill of the coin-day | +3.13 [+1.88, +4.42] $ | +1.74 [+0.52, +3.01] $ | +5.57 [+3.11, +8.09] $ | +1.86 [-0.50, +4.28] $ | +6.25 / +3.49 $ | 4 of 6 | 4 of 6 | +0.777 % / +0.702 % | +0.760 % |
| D1, range 60 s before < 10 % | +3.97 [+2.53, +5.35] $ | +2.86 [+1.44, +4.22] $ | +7.42 [+4.54, +10.10] $ | +4.52 [+1.74, +7.14] $ | +7.95 / +5.72 $ | 5 of 6 | 5 of 6 | +0.940 % / +0.872 % | +0.911 % |
| D1, range 60 s before >= 10 % | +3.68 [+2.18, +5.25] $ | +2.10 [+0.68, +3.60] $ | +6.50 [+3.66, +9.46] $ | +2.02 [-0.67, +4.80] $ | +7.37 / +4.21 $ | 5 of 6 | 5 of 6 | +0.858 % / +0.806 % | +0.854 % |
| S 8 d, range >= 30 % 60 s before | +3.09 [+0.15, +5.86] $ | +1.68 [-1.14, +4.21] $ | +5.92 [+0.21, +11.35] $ | +1.64 [-3.72, +6.46] $ | +6.18 / +3.35 $ | 4 of 6 | 4 of 6 | +0.711 % / +0.693 % | +0.692 % |
| W 8 d, range >= 10 % at the fill | +1.47 [+1.07, +1.86] $ | +0.48 [+0.09, +0.86] $ | +2.66 [+1.88, +3.43] $ | -0.03 [-0.78, +0.70] $ | +2.94 / +0.95 $ | 4 of 6 | 3 of 6 | +0.321 % / +0.305 % | +0.316 % |
| sell over, level >= 4 % (the mirror, one position per rung) | +2.16 [+0.61, +3.71] $ | +0.67 [-0.85, +2.18] $ | +4.34 [+1.43, +7.29] $ | +0.19 [-2.64, +3.03] $ | +4.32 / +1.33 $ | 4 of 6 | 3 of 6 | +0.477 % / +0.419 % | +0.442 % |

### 3. Concentration and twins

| cell | sum, % of one limit | best coin-day share | best date share | best month share | best 5 coin-days share | top-10 fills share | net / fill without the best 5 coin-days | fills per coin-day of the set | twins on the fills with one: same-depth / in-state / time-shift net per fill · real − same-depth twin |
|---|---|---|---|---|---|---|---|---|---|
| D1 | +2158.8 | 5% | 12% | 57% | 20% | 10% | +0.703 % | 0.385 | same-depth -0.444 % (2531) · in-state +0.028 % (2509) · time-shift +0.061 % (2531) · real − twin +1.297 % |
| D1 first touch (the first fill per coin-day per rung) | +1223.0 | 3% | 16% | 60% | 10% | 13% | +0.676 % | 0.249 | same-depth -0.216 % (1637) · in-state -0.065 % (1615) · time-shift +0.040 % (1637) · real − twin +0.963 % |
| D1 first fill of the coin-day | +887.4 | 2% | 21% | 50% | 8% | 13% | +0.705 % | 0.178 | same-depth -0.335 % (1168) · in-state -0.067 % (1147) · time-shift -0.033 % (1168) · real − twin +1.094 % |
| D1, range 60 s before < 10 % | +657.8 | 2% | 33% | 39% | 10% | 12% | +0.834 % | 0.110 | same-depth +0.078 % (722) · in-state +0.228 % (701) · time-shift +0.077 % (722) · real − twin +0.833 % |
| D1, range 60 s before >= 10 % | +1522.4 | 6% | 9% | 68% | 27% | 14% | +0.643 % | 0.271 | same-depth -0.655 % (1783) · in-state -0.057 % (1783) · time-shift +0.059 % (1783) · real − twin +1.509 % |
| S 8 d, range >= 30 % 60 s before | +276.9 | 20% | 23% | 73% | 60% | 49% | +0.300 % | 0.061 | same-depth -0.662 % (400) · in-state -0.630 % (400) · time-shift +0.367 % (400) · real − twin +1.354 % |
| W 8 d, range >= 10 % at the fill | +1809.1 | 3% | 7% | 62% | 14% | 8% | +0.276 % | 0.871 | same-depth -0.073 % (5717) · in-state -0.112 % (5732) · time-shift -0.028 % (5732) · real − twin +0.387 % |
| sell over, level >= 4 % (the mirror, one position per rung) | +719.0 | 17% | 21% | 33% | 48% | 21% | +0.241 % | 0.247 | same-depth n/a · in-state n/a · time-shift +0.028 % (1626) |

### 4. By name: the best and the worst 5 coin-days of D1 and of its first touch (twin = the time-shift twin's sum on the same fills), best dates and coins

- D1: 2531 fills, sum +2158.8 % of one limit, 1168 coin-days, 170 dates, 267 coins
  - best 5 coin-days: BROCCOLI714USDT 2025-12-31 (8 fills, +98.6 %, share 5%, twin -0.7 %, in-state h 4.1); POWERUSDT 2026-02-26 (14 fills, +94.3 %, share 4%, twin +30.4 %, in-state h 14.0); ARIAUSDT 2026-04-09 (14 fills, +82.0 %, share 4%, twin +56.5 %, in-state h 11.8); SIRENUSDT 2026-04-04 (26 fills, +81.6 %, share 4%, twin +17.1 %, in-state h 19.1); SKYAIUSDT 2026-04-20 (6 fills, +71.7 %, share 3%, twin +9.4 %, in-state h 6.1)
  - worst 5 coin-days: AIOTUSDT 2026-04-03 (37 fills, -54.5 %, share -3%, twin +3.0 %, in-state h 23.6); QUSDT 2026-03-04 (2 fills, -60.1 %, share -3%, twin -0.2 %, in-state h 2.3); LYNUSDT 2026-03-20 (4 fills, -66.3 %, share -3%, twin +4.1 %, in-state h 11.9); LIGHTUSDT 2026-01-01 (6 fills, -69.7 %, share -3%, twin -3.7 %, in-state h 17.0); BANUSDT 2026-03-18 (9 fills, -82.4 %, share -4%, twin -3.7 %, in-state h 10.1)
  - best 5 dates (36% of the sum): 2026-01-31 +249.7, 2026-04-04 +161.6, 2026-04-09 +129.2, 2026-04-17 +128.2, 2026-04-05 +116.4; best 5 coins (30%): SIRENUSDT +205.4, ARIAUSDT +137.7, BROCCOLI714USDT +116.6, BULLAUSDT +98.3, POWERUSDT +90.7
- D1 first touch (the first fill per coin-day per rung): 1637 fills, sum +1223.0 % of one limit, 1168 coin-days, 170 dates, 267 coins
  - best 5 coin-days: POWERUSDT 2026-02-26 (3 fills, +35.1 %, share 3%, twin +12.1 %, in-state h 14.0); KOMAUSDT 2026-04-05 (3 fills, +25.4 %, share 2%, twin +0.1 %, in-state h 11.2); ARIAUSDT 2026-04-09 (3 fills, +24.3 %, share 2%, twin +17.9 %, in-state h 11.8); TAKEUSDT 2026-04-17 (3 fills, +21.4 %, share 2%, twin +14.5 %, in-state h 12.3); GUAUSDT 2026-05-01 (3 fills, +20.3 %, share 2%, twin -4.8 %, in-state h 3.6)
  - worst 5 coin-days: SWARMSUSDT 2025-12-15 (2 fills, -46.2 %, share -4%, twin +5.4 %, in-state h 5.5); AIOTUSDT 2026-04-03 (3 fills, -46.3 %, share -4%, twin +15.6 %, in-state h 23.6); QUSDT 2026-03-28 (3 fills, -52.1 %, share -4%, twin -16.4 %, in-state h 6.3); TAKEUSDT 2025-12-30 (2 fills, -52.3 %, share -4%, twin -0.0 %, in-state h 4.3); QUSDT 2026-03-04 (2 fills, -60.1 %, share -5%, twin -0.2 %, in-state h 2.3)
  - best 5 dates (45% of the sum): 2026-01-31 +201.3, 2026-02-06 +108.0, 2026-04-05 +92.6, 2026-04-14 +77.8, 2026-04-09 +66.3; best 5 coins (26%): RAVEUSDT +72.1, ARIAUSDT +65.5, PTBUSDT +62.0, PIPPINUSDT +61.5, MYXUSDT +57.2

### 5. By month: net sum in % of one limit (fills); B at 500 $ sum in $ in brackets

| cell | 2025-12 | 2026-01 | 2026-02 | 2026-03 | 2026-04 | 2026-05 |
|---|---|---|---|---|---|---|
| D1 | +150.3 (223; +381 $) | +331.4 (277; +979 $) | +423.8 (296; +1583 $) | -179.4 (268; -1271 $) | +1220.7 (1095; +3547 $) | +212.0 (372; +443 $) |
| D1 first touch (the first fill per coin-day per rung) | -2.3 (162; -197 $) | +312.0 (222; +915 $) | +201.9 (202; +582 $) | -135.1 (187; -980 $) | +737.4 (591; +2361 $) | +109.1 (273; +130 $) |
| D1 first fill of the coin-day | -6.4 (122; -173 $) | +308.7 (176; +954 $) | +153.4 (152; +421 $) | -134.4 (135; -879 $) | +447.3 (378; +1383 $) | +118.8 (205; +330 $) |
| D1, range 60 s before < 10 % | -69.7 (77; -411 $) | +257.9 (130; +749 $) | +155.5 (91; +505 $) | +55.8 (81; +212 $) | +238.2 (221; +978 $) | +20.1 (122; +31 $) |
| D1, range 60 s before >= 10 % | +210.0 (144; +742 $) | +61.7 (140; +192 $) | +255.7 (199; +1042 $) | -235.1 (185; -1483 $) | +1033.9 (866; +2826 $) | +196.2 (249; +433 $) |
| S 8 d, range >= 30 % 60 s before | +14.2 (36; -1 $) | +17.4 (42; +17 $) | +64.1 (52; +245 $) | -76.1 (48; -417 $) | +203.2 (166; +566 $) | +54.2 (56; +261 $) |
| W 8 d, range >= 10 % at the fill | +38.8 (611; -339 $) | +206.3 (736; +391 $) | +187.5 (736; +83 $) | -72.1 (801; -1084 $) | +1124.4 (1932; +2922 $) | +324.2 (916; +758 $) |
| sell over, level >= 4 % (the mirror, one position per rung) | -26.8 (156; -402 $) | +167.3 (170; +502 $) | +240.3 (228; +608 $) | +78.2 (192; +84 $) | +239.2 (674; +326 $) | +20.8 (206; -35 $) |

### 6. Positions open at the fill and at once (a position is open from its fill to its L 4 ms exit print; $ = positions × the limit; a description)

| cell | fills | fills with >= 1 other position of the cell open on the coin-day | >= 3 others | mean others open | largest number open at once on one coin-day | largest number open at once over the set (UTC instant) | its sum at a 500 $ limit | at 1 000 $ |
|---|---|---|---|---|---|---|---|---|
| D1 | 2531 | 6.9% | 0.0% | 0.072 | 3 (UAIUSDT 2026-02-26) | 25 (2026-01-31 17:13:14) | 12,500 $ | 25,000 $ |
| D1 first touch (the first fill per coin-day per rung) | 1637 | 4.8% | 0.0% | 0.048 | 3 (AIOTUSDT 2026-04-03) | 23 (2026-01-31 17:12:38) | 11,500 $ | 23,000 $ |
| sell over, level >= 4 % (the mirror, one position per rung) | 1626 | 6.5% | 0.0% | 0.066 | 3 (BSBUSDT 2026-05-20) | 5 (2026-04-01 13:35:24) | 2,500 $ | 5,000 $ |

## corrected set a — 7575 in-state coin-days, 2026-06-01 … 11-13 (the stored events of the unstacked coin-days + the new events of the 3772 stacked ones)

months in the set: 2026-06, 2026-07, 2026-08, 2026-09, 2026-10, 2026-11; coin-days 7575, calendar dates 166

### 1. Result and noise

| cell | fills (coin-days with a fill) | net / fill, % of the limit [90 %, coin-day] | [90 %, date] | $ per 1 000 $ limit, tiny size | wins n × net | small n × net | big losses n × net | worst fill | months > 0 (net) | last three months: net / fill [90 %] (fills) | the bar: 2.5 × SE |
|---|---|---|---|---|---|---|---|---|---|---|---|
| D1 | 3741 (1839) | +1.343 % [+0.961, +1.762] | [+0.542, +2.151] | +13.43 $ | 1378 × +6.32 % | 1967 × +0.49 % | 396 × -11.74 % | -52.1 % | 5 of 6 | +1.107 % [+0.582, +1.713] (1553) | +0.609 % |
| D1 first touch (the first fill per coin-day per rung) | 2497 (1839) | +0.941 % [+0.729, +1.153] | [+0.312, +1.654] | +9.41 $ | 740 × +5.92 % | 1501 × +0.59 % | 256 × -11.36 % | -47.4 % | 5 of 6 | +0.774 % [+0.434, +1.091] (1042) | +0.322 % |
| D1 first fill of the coin-day | 1839 (1839) | +0.929 % [+0.720, +1.139] | [+0.328, +1.577] | +9.29 $ | 521 × +5.67 % | 1138 × +0.63 % | 180 × -10.90 % | -47.4 % | 5 of 6 | +0.978 % [+0.647, +1.287] (785) | +0.318 % |
| D1, range 60 s before < 10 % | 1394 (1104) | +1.936 % [+1.657, +2.224] | [+0.768, +3.110] | +19.36 $ | 389 × +6.42 % | 916 × +1.14 % | 89 × -9.49 % | -28.4 % | 5 of 6 | +1.741 % [+1.365, +2.101] (517) | +0.431 % |
| D1, range 60 s before >= 10 % | 2327 (1046) | +0.987 % [+0.369, +1.643] | [+0.258, +1.711] | +9.87 $ | 980 × +6.29 % | 1042 × -0.08 % | 305 × -12.39 % | -52.1 % | 6 of 6 | +0.765 % [-0.043, +1.665] (1027) | +0.969 % |
| S 8 d, range >= 30 % 60 s before | 656 (361) | +0.749 % [+0.169, +1.431] | [+0.136, +1.414] | +7.49 $ | 399 × +3.67 % | 177 × -0.49 % | 80 × -11.09 % | -52.1 % | 5 of 6 | +0.542 % [+0.073, +0.996] (329) | +0.960 % |
| W 8 d, range >= 10 % at the fill | 8491 (3299) | +0.267 % [+0.184, +0.351] | [+0.108, +0.456] | +2.67 $ | 4406 × +2.27 % | 2752 × -0.13 % | 1333 × -5.54 % | -52.1 % | 5 of 6 | +0.169 % [+0.064, +0.281] (3950) | +0.127 % |
| sell over, level >= 4 % (the mirror, one position per rung) | 2120 (966) | +0.929 % [+0.532, +1.309] | [+0.173, +1.684] | +9.29 $ | 960 × +5.48 % | 892 × +0.09 % | 268 × -12.58 % | -126.6 % | 4 of 6 | -0.201 % [-1.015, +0.488] (804) | +0.590 % |

### 2. Money at a size and beside (latency, fees)

| cell | A at 500 $ per fill [90 %] | B at 500 $ per fill [90 %] | A at 1 000 $ | B at 1 000 $ [90 %] | per 1 000 $ of the limit: A / B at 500 $ | B at 500 $ months > 0 | B at 1 000 $ months > 0 | net / fill at L 2 ms / L 230 ms | fees 2 / 5.5 (VIP 0) net / fill |
|---|---|---|---|---|---|---|---|---|---|
| D1 | +5.36 [+3.94, +6.91] $ | +3.28 [+2.01, +4.63] $ | +9.73 [+7.14, +12.56] $ | +4.35 [+2.07, +6.74] $ | +10.73 / +6.55 $ | 5 of 6 | 5 of 6 | +1.401 % / +1.219 % | +1.343 % |
| D1 first touch (the first fill per coin-day per rung) | +4.24 [+3.23, +5.25] $ | +2.60 [+1.64, +3.57] $ | +8.05 [+6.12, +10.00] $ | +3.66 [+1.80, +5.50] $ | +8.47 / +5.20 $ | 5 of 6 | 4 of 6 | +0.983 % / +0.844 % | +0.941 % |
| D1 first fill of the coin-day | +4.10 [+3.11, +5.09] $ | +2.47 [+1.52, +3.44] $ | +7.83 [+5.94, +9.73] $ | +3.49 [+1.69, +5.30] $ | +8.20 / +4.94 $ | 5 of 6 | 5 of 6 | +0.962 % / +0.825 % | +0.929 % |
| D1, range 60 s before < 10 % | +8.62 [+7.40, +9.83] $ | +6.68 [+5.59, +7.82] $ | +16.07 [+13.79, +18.32] $ | +11.21 [+9.21, +13.23] $ | +17.23 / +13.37 $ | 5 of 6 | 5 of 6 | +1.966 % / +1.881 % | +1.936 % |
| D1, range 60 s before >= 10 % | +3.40 [+1.13, +5.80] $ | +1.22 [-0.75, +3.31] $ | +5.91 [+1.79, +10.22] $ | +0.21 [-3.30, +3.84] $ | +6.80 / +2.43 $ | 4 of 6 | 2 of 6 | +1.062 % / +0.821 % | +0.987 % |
| S 8 d, range >= 30 % 60 s before | +2.54 [+0.06, +5.13] $ | +0.95 [-1.39, +3.30] $ | +4.07 [-0.56, +8.63] $ | +0.18 [-4.28, +4.58] $ | +5.08 / +1.90 $ | 4 of 6 | 2 of 6 | +0.854 % / +0.635 % | +0.749 % |
| W 8 d, range >= 10 % at the fill | +1.09 [+0.73, +1.43] $ | +0.02 [-0.32, +0.34] $ | +1.91 [+1.23, +2.56] $ | -0.89 [-1.53, -0.27] $ | +2.17 / +0.04 $ | 2 of 6 | 2 of 6 | +0.287 % / +0.222 % | +0.267 % |
| sell over, level >= 4 % (the mirror, one position per rung) | +3.51 [+1.69, +5.16] $ | +1.45 [-0.34, +3.03] $ | +5.94 [+2.40, +9.12] $ | +0.66 [-2.85, +3.70] $ | +7.01 / +2.91 $ | 3 of 6 | 2 of 6 | +0.959 % / +0.801 % | +0.929 % |

### 3. Concentration and twins

| cell | sum, % of one limit | best coin-day share | best date share | best month share | best 5 coin-days share | top-10 fills share | net / fill without the best 5 coin-days | fills per coin-day of the set | twins on the fills with one: same-depth / in-state / time-shift net per fill · real − same-depth twin |
|---|---|---|---|---|---|---|---|---|---|
| D1 | +5025.2 | 14% | 41% | 56% | 32% | 5% | +0.955 % | 0.494 | same-depth -0.107 % (3741) · in-state -0.250 % (3699) · time-shift -0.189 % (3741) · real − twin +1.450 % |
| D1 first touch (the first fill per coin-day per rung) | +2349.7 | 2% | 50% | 54% | 6% | 8% | +0.884 % | 0.330 | same-depth -0.051 % (2497) · in-state -0.145 % (2456) · time-shift -0.102 % (2497) · real − twin +0.992 % |
| D1 first fill of the coin-day | +1707.7 | 1% | 46% | 46% | 5% | 10% | +0.881 % | 0.243 | same-depth -0.074 % (1839) · in-state -0.128 % (1798) · time-shift -0.049 % (1839) · real − twin +1.003 % |
| D1, range 60 s before < 10 % | +2699.1 | 3% | 55% | 57% | 14% | 6% | +1.725 % | 0.184 | same-depth +0.334 % (1394) · in-state +0.235 % (1352) · time-shift -0.006 % (1394) · real − twin +1.603 % |
| D1, range 60 s before >= 10 % | +2296.3 | 30% | 31% | 55% | 66% | 10% | +0.368 % | 0.307 | same-depth -0.361 % (2327) · in-state -0.524 % (2327) · time-shift -0.292 % (2327) · real − twin +1.347 % |
| S 8 d, range >= 30 % 60 s before | +491.5 | 42% | 42% | 51% | 61% | 45% | +0.309 % | 0.087 | same-depth -0.417 % (656) · in-state -0.406 % (656) · time-shift -0.217 % (656) · real − twin +1.166 % |
| W 8 d, range >= 10 % at the fill | +2266.3 | 9% | 41% | 50% | 24% | 10% | +0.206 % | 1.121 | same-depth -0.086 % (8462) · in-state -0.196 % (8491) · time-shift -0.053 % (8491) · real − twin +0.353 % |
| sell over, level >= 4 % (the mirror, one position per rung) | +1970.1 | 11% | 60% | 75% | 29% | 8% | +0.692 % | 0.280 | same-depth n/a · in-state n/a · time-shift -0.057 % (2120) |

### 4. By name: the best and the worst 5 coin-days of D1 and of its first touch (twin = the time-shift twin's sum on the same fills), best dates and coins

- D1: 3741 fills, sum +5025.2 % of one limit, 1839 coin-days, 166 dates, 364 coins
  - best 5 coin-days: HFTUSDT 2026-08-07 (61 fills, +691.2 %, share 14%, twin -95.4 %, in-state h 8.8); MITOUSDT 2026-10-23 (83 fills, +566.2 %, share 11%, twin -211.4 %, in-state h 1.3); SCRTUSDT 2026-08-22 (14 fills, +134.5 %, share 3%, twin -7.7 %, in-state h 1.6); TRIAUSDT 2026-08-22 (16 fills, +129.1 %, share 3%, twin +0.5 %, in-state h 1.3); RAVEUSDT 2026-08-22 (16 fills, +112.0 %, share 2%, twin +6.7 %, in-state h 1.0)
  - worst 5 coin-days: XANUSDT 2026-09-08 (3 fills, -53.5 %, share -1%, twin +1.8 %, in-state h 1.4); ARIAUSDT 2026-08-27 (4 fills, -55.5 %, share -1%, twin -4.2 %, in-state h 5.3); BULLAUSDT 2026-10-27 (20 fills, -99.6 %, share -2%, twin -10.5 %, in-state h 15.9); HUSDT 2026-06-08 (12 fills, -126.1 %, share -3%, twin -100.4 %, in-state h 7.0); VELVETUSDT 2026-08-24 (16 fills, -180.9 %, share -4%, twin -195.7 %, in-state h 10.9)
  - best 5 dates (76% of the sum): 2026-08-22 +2075.6, 2026-08-07 +741.8, 2026-10-23 +567.7, 2026-10-07 +217.2, 2026-09-23 +198.5; best 5 coins (35%): HFTUSDT +693.7, MITOUSDT +598.5, AKEUSDT +198.2, ESPORTSUSDT +138.6, TRIAUSDT +135.7
- D1 first touch (the first fill per coin-day per rung): 2497 fills, sum +2349.7 % of one limit, 1839 coin-days, 166 dates, 364 coins
  - best 5 coin-days: MAVIAUSDT 2026-08-22 (2 fills, +35.8 %, share 2%, twin -0.1 %, in-state h 1.1); AKEUSDT 2026-08-26 (3 fills, +33.8 %, share 1%, twin +1.4 %, in-state h 4.5); FHEUSDT 2026-08-22 (3 fills, +30.7 %, share 1%, twin -1.3 %, in-state h 1.1); SCRTUSDT 2026-08-22 (2 fills, +26.8 %, share 1%, twin -1.3 %, in-state h 1.6); PIEVERSEUSDT 2026-08-22 (2 fills, +25.0 %, share 1%, twin -0.7 %, in-state h 1.1)
  - worst 5 coin-days: DOSUSDT 2026-10-12 (1 fills, -47.4 %, share -2%, twin -1.5 %, in-state h 3.9); XANUSDT 2026-09-08 (3 fills, -53.5 %, share -2%, twin +1.8 %, in-state h 1.4); ARIAUSDT 2026-08-27 (3 fills, -53.9 %, share -2%, twin -4.7 %, in-state h 5.3); BULLAUSDT 2026-10-27 (3 fills, -60.0 %, share -3%, twin +3.1 %, in-state h 15.9); HUSDT 2026-06-08 (3 fills, -76.8 %, share -3%, twin -15.6 %, in-state h 7.0)
  - best 5 dates (75% of the sum): 2026-08-22 +1167.7, 2026-10-07 +217.2, 2026-09-23 +187.7, 2026-06-04 +95.8, 2026-10-29 +93.6; best 5 coins (16%): AKEUSDT +128.8, VELVETUSDT +77.2, LYNUSDT +56.2, BTWUSDT +54.9, HANAUSDT +51.0

### 5. By month: net sum in % of one limit (fills); B at 500 $ sum in $ in brackets

| cell | 2026-06 | 2026-07 | 2026-08 | 2026-09 | 2026-10 | 2026-11 |
|---|---|---|---|---|---|---|
| D1 | +505.7 (715; +1306 $) | -14.1 (530; -559 $) | +2814.7 (943; +8310 $) | +639.1 (601; +1902 $) | +945.5 (727; +796 $) | +134.3 (225; +505 $) |
| D1 first touch (the first fill per coin-day per rung) | +398.6 (491; +1219 $) | -125.3 (341; -874 $) | +1269.9 (623; +4212 $) | +485.7 (442; +1494 $) | +196.7 (462; +34 $) | +124.1 (138; +407 $) |
| D1 first fill of the coin-day | +277.4 (363; +817 $) | -114.8 (235; -744 $) | +777.4 (456; +2345 $) | +426.7 (346; +1278 $) | +223.4 (341; +369 $) | +117.6 (98; +478 $) |
| D1, range 60 s before < 10 % | +316.5 (261; +1131 $) | -63.0 (180; -439 $) | +1545.6 (436; +5118 $) | +375.8 (225; +1489 $) | +419.1 (230; +1581 $) | +105.1 (62; +437 $) |
| D1, range 60 s before >= 10 % | +187.1 (451; +165 $) | +67.6 (347; -27 $) | +1255.8 (502; +3138 $) | +241.0 (369; +324 $) | +522.4 (496; -805 $) | +22.5 (162; +34 $) |
| S 8 d, range >= 30 % 60 s before | +36.6 (89; -20 $) | +28.2 (90; +15 $) | +248.5 (148; +418 $) | +117.8 (136; +366 $) | +79.3 (142; +52 $) | -18.8 (51; -207 $) |
| W 8 d, range >= 10 % at the fill | +381.6 (1669; -315 $) | +83.4 (1151; -829 $) | +1133.8 (1721; +2037 $) | +431.8 (1828; +690 $) | +285.8 (1513; -611 $) | -50.0 (609; -791 $) |
| sell over, level >= 4 % (the mirror, one position per rung) | +205.4 (403; +295 $) | +456.0 (342; +1564 $) | +1470.0 (571; +3408 $) | +55.5 (281; -109 $) | -39.8 (377; -1100 $) | -177.0 (146; -976 $) |

### 6. Positions open at the fill and at once (a position is open from its fill to its L 4 ms exit print; $ = positions × the limit; a description)

| cell | fills | fills with >= 1 other position of the cell open on the coin-day | >= 3 others | mean others open | largest number open at once on one coin-day | largest number open at once over the set (UTC instant) | its sum at a 500 $ limit | at 1 000 $ |
|---|---|---|---|---|---|---|---|---|
| D1 | 3741 | 8.4% | 0.0% | 0.088 | 3 (DEXEUSDT 2026-08-22) | 144 (2026-08-22 05:11:52) | 72,000 $ | 144,000 $ |
| D1 first touch (the first fill per coin-day per rung) | 2497 | 5.9% | 0.0% | 0.062 | 3 (DEXEUSDT 2026-08-22) | 127 (2026-08-22 05:11:52) | 63,500 $ | 127,000 $ |
| sell over, level >= 4 % (the mirror, one position per rung) | 2120 | 6.6% | 0.0% | 0.068 | 3 (MMTUSDT 2026-07-31) | 41 (2026-08-22 05:19:41) | 20,500 $ | 41,000 $ |

## corrected set b — 2000 in-state coin-days, 2025-12-12 … 2026-05-31 (the same, 825 stacked ones new)

months in the set: 2025-12, 2026-01, 2026-02, 2026-03, 2026-04, 2026-05; coin-days 2000, calendar dates 171

### 1. Result and noise

| cell | fills (coin-days with a fill) | net / fill, % of the limit [90 %, coin-day] | [90 %, date] | $ per 1 000 $ limit, tiny size | wins n × net | small n × net | big losses n × net | worst fill | months > 0 (net) | last three months: net / fill [90 %] (fills) | the bar: 2.5 × SE |
|---|---|---|---|---|---|---|---|---|---|---|---|
| D1 | 743 (361) | +0.426 % [-0.004, +0.831] | [-0.024, +0.869] | +4.26 $ | 254 × +5.20 % | 404 × +0.20 % | 85 × -12.76 % | -61.4 % | 4 of 6 | +0.293 % [-0.325, +0.854] (466) | +0.634 % |
| D1 first touch (the first fill per coin-day per rung) | 494 (361) | +0.708 % [+0.240, +1.155] | [+0.236, +1.168] | +7.08 $ | 164 × +5.16 % | 281 × +0.39 % | 49 × -12.37 % | -58.3 % | 5 of 6 | +0.530 % [-0.126, +1.138] (299) | +0.695 % |
| D1 first fill of the coin-day | 361 (361) | +0.938 % [+0.457, +1.385] | [+0.435, +1.419] | +9.38 $ | 119 × +5.04 % | 209 × +0.43 % | 33 × -10.62 % | -47.6 % | 6 of 6 | +0.559 % [-0.115, +1.184] (211) | +0.705 % |
| D1, range 60 s before < 10 % | 228 (187) | +0.867 % [+0.339, +1.336] | [+0.171, +1.515] | +8.67 $ | 52 × +5.00 % | 162 × +0.57 % | 14 × -11.10 % | -47.6 % | 6 of 6 | +0.314 % [-0.493, +1.016] (129) | +0.758 % |
| D1, range 60 s before >= 10 % | 515 (234) | +0.231 % [-0.354, +0.759] | [-0.339, +0.767] | +2.31 $ | 202 × +5.25 % | 242 × -0.05 % | 71 × -13.08 % | -61.4 % | 3 of 6 | +0.284 % [-0.527, +1.022] (337) | +0.846 % |
| S 8 d, range >= 30 % 60 s before | 111 (65) | -0.052 % [-1.112, +0.894] | [-1.087, +0.897] | -0.52 $ | 59 × +3.37 % | 36 × -0.13 % | 16 × -12.50 % | -39.9 % | 3 of 6 | +0.211 % [-1.234, +1.639] (62) | +1.524 % |
| W 8 d, range >= 10 % at the fill | 1855 (736) | +0.197 % [+0.059, +0.327] | [+0.053, +0.330] | +1.97 $ | 942 × +2.12 % | 618 × -0.06 % | 295 × -5.41 % | -58.3 % | 4 of 6 | +0.260 % [+0.075, +0.431] (1094) | +0.203 % |
| sell over, level >= 4 % (the mirror, one position per rung) | 500 (237) | +1.006 % [+0.540, +1.422] | [+0.574, +1.412] | +10.06 $ | 206 × +5.39 % | 237 × +0.17 % | 57 × -11.37 % | -38.2 % | 6 of 6 | +0.848 % [+0.177, +1.442] (289) | +0.670 % |

### 2. Money at a size and beside (latency, fees)

| cell | A at 500 $ per fill [90 %] | B at 500 $ per fill [90 %] | A at 1 000 $ | B at 1 000 $ [90 %] | per 1 000 $ of the limit: A / B at 500 $ | B at 500 $ months > 0 | B at 1 000 $ months > 0 | net / fill at L 2 ms / L 230 ms | fees 2 / 5.5 (VIP 0) net / fill |
|---|---|---|---|---|---|---|---|---|---|
| D1 | +1.94 [-0.07, +3.87] $ | +0.59 [-1.37, +2.51] $ | +3.55 [-0.42, +7.32] $ | -0.08 [-3.91, +3.69] $ | +3.88 / +1.18 $ | 3 of 6 | 3 of 6 | +0.426 % / +0.426 % | +0.426 % |
| D1 first touch (the first fill per coin-day per rung) | +3.24 [+0.97, +5.41] $ | +2.03 [-0.18, +4.18] $ | +5.75 [+1.27, +10.05] $ | +2.50 [-1.86, +6.78] $ | +6.48 / +4.06 $ | 5 of 6 | 4 of 6 | +0.708 % / +0.708 % | +0.708 % |
| D1 first fill of the coin-day | +4.75 [+2.38, +6.93] $ | +3.34 [+1.03, +5.47] $ | +8.79 [+4.17, +13.08] $ | +5.01 [+0.59, +9.14] $ | +9.49 / +6.68 $ | 6 of 6 | 6 of 6 | +0.938 % / +0.938 % | +0.938 % |
| D1, range 60 s before < 10 % | +4.12 [+1.57, +6.35] $ | +3.04 [+0.48, +5.24] $ | +7.57 [+2.44, +11.99] $ | +4.62 [-0.37, +8.92] $ | +8.24 / +6.08 $ | 5 of 6 | 5 of 6 | +0.866 % / +0.866 % | +0.867 % |
| D1, range 60 s before >= 10 % | +0.98 [-1.77, +3.52] $ | -0.50 [-3.18, +2.00] $ | +1.77 [-3.68, +6.76] $ | -2.16 [-7.47, +2.78] $ | +1.96 / -0.99 $ | 3 of 6 | 3 of 6 | +0.231 % / +0.231 % | +0.231 % |
| S 8 d, range >= 30 % 60 s before | -0.08 [-5.04, +4.38] $ | -1.46 [-6.30, +3.07] $ | +0.27 [-9.48, +8.92] $ | -3.76 [-13.15, +4.81] $ | -0.16 / -2.91 $ | 3 of 6 | 4 of 6 | -0.052 % / -0.052 % | -0.052 % |
| W 8 d, range >= 10 % at the fill | +0.96 [+0.29, +1.59] $ | -0.08 [-0.76, +0.57] $ | +1.79 [+0.49, +3.00] $ | -1.01 [-2.33, +0.25] $ | +1.92 / -0.16 $ | 2 of 6 | 2 of 6 | +0.197 % / +0.194 % | +0.197 % |
| sell over, level >= 4 % (the mirror, one position per rung) | +4.33 [+2.22, +6.26] $ | +3.06 [+0.99, +4.94] $ | +8.17 [+4.11, +11.92] $ | +4.42 [+0.61, +7.94] $ | +8.66 / +6.12 $ | 5 of 6 | 5 of 6 | +1.029 % / +0.995 % | +1.006 % |

### 3. Concentration and twins

| cell | sum, % of one limit | best coin-day share | best date share | best month share | best 5 coin-days share | top-10 fills share | net / fill without the best 5 coin-days | fills per coin-day of the set | twins on the fills with one: same-depth / in-state / time-shift net per fill · real − same-depth twin |
|---|---|---|---|---|---|---|---|---|---|
| D1 | +316.4 | 10% | 25% | 53% | 33% | 30% | +0.295 % | 0.371 | same-depth -0.403 % (743) · in-state -0.697 % (737) · time-shift -0.200 % (743) · real − twin +0.829 % |
| D1 first touch (the first fill per coin-day per rung) | +349.6 | 5% | 20% | 39% | 21% | 24% | +0.574 % | 0.247 | same-depth -0.358 % (494) · in-state -0.216 % (489) · time-shift -0.062 % (494) · real − twin +1.066 % |
| D1 first fill of the coin-day | +338.7 | 3% | 21% | 39% | 12% | 23% | +0.833 % | 0.180 | same-depth -0.343 % (361) · in-state +0.027 % (356) · time-shift +0.006 % (361) · real − twin +1.281 % |
| D1, range 60 s before < 10 % | +197.6 | 7% | 38% | 55% | 27% | 35% | +0.679 % | 0.114 | same-depth -0.353 % (228) · in-state +0.298 % (222) · time-shift -0.038 % (228) · real − twin +1.219 % |
| D1, range 60 s before >= 10 % | +118.8 | 23% | 38% | 142% | 84% | 77% | +0.039 % | 0.258 | same-depth -0.426 % (515) · in-state -1.125 % (515) · time-shift -0.271 % (515) · real − twin +0.656 % |
| S 8 d, range >= 30 % 60 s before | -5.8 | n/a | n/a | n/a | n/a | n/a | -0.571 % | 0.056 | same-depth -0.197 % (111) · in-state -0.732 % (111) · time-shift -0.703 % (111) · real − twin +0.145 % |
| W 8 d, range >= 10 % at the fill | +364.7 | 7% | 13% | 67% | 30% | 21% | +0.142 % | 0.927 | same-depth -0.292 % (1848) · in-state -0.242 % (1855) · time-shift -0.087 % (1855) · real − twin +0.490 % |
| sell over, level >= 4 % (the mirror, one position per rung) | +502.8 | 7% | 13% | 25% | 30% | 24% | +0.790 % | 0.250 | same-depth n/a · in-state n/a · time-shift -0.176 % (500) |

### 4. By name: the best and the worst 5 coin-days of D1 and of its first touch (twin = the time-shift twin's sum on the same fills), best dates and coins

- D1: 743 fills, sum +316.4 % of one limit, 361 coin-days, 143 dates, 165 coins
  - best 5 coin-days: ZKPUSDT 2026-02-01 (6 fills, +31.8 %, share 10%, twin +5.2 %, in-state h 6.9); AIOTUSDT 2026-04-12 (10 fills, +20.6 %, share 7%, twin +17.7 %, in-state h 15.9); NOMUSDT 2026-04-02 (4 fills, +18.7 %, share 6%, twin +16.9 %, in-state h 14.1); QUSDT 2026-04-22 (4 fills, +17.4 %, share 6%, twin -5.9 %, in-state h 4.6); RAVEUSDT 2026-04-09 (4 fills, +17.0 %, share 5%, twin +7.2 %, in-state h 6.3)
  - worst 5 coin-days: LIGHTUSDT 2025-12-21 (10 fills, -37.0 %, share -12%, twin -57.0 %, in-state h 9.4); TRADOORUSDT 2026-04-24 (11 fills, -39.2 %, share -12%, twin +7.3 %, in-state h 6.6); BSBUSDT 2026-04-20 (3 fills, -45.4 %, share -14%, twin -8.4 %, in-state h 3.9); ARIAUSDT 2026-04-14 (14 fills, -54.1 %, share -17%, twin -61.8 %, in-state h 15.1); ESPORTSUSDT 2026-05-25 (8 fills, -103.8 %, share -33%, twin -0.0 %, in-state h 7.6)
  - best 5 dates (73% of the sum): 2026-01-31 +77.8, 2026-04-12 +50.6, 2026-04-09 +36.1, 2026-04-18 +33.8, 2026-02-01 +31.8; best 5 coins (66%): BULLAUSDT +74.4, ZKPUSDT +36.7, AIAUSDT +36.3, AIOTUSDT +33.7, PLAYUSDT +29.2
- D1 first touch (the first fill per coin-day per rung): 494 fills, sum +349.6 % of one limit, 361 coin-days, 143 dates, 165 coins
  - best 5 coin-days: GENIUSUSDT 2026-04-18 (3 fills, +16.2 %, share 5%, twin +1.5 %, in-state h 10.2); LYNUSDT 2026-01-10 (2 fills, +15.4 %, share 4%, twin -4.0 %, in-state h 3.7); AIAUSDT 2026-05-31 (3 fills, +14.7 %, share 4%, twin +4.5 %, in-state h 5.7); RAVEUSDT 2026-04-09 (2 fills, +13.8 %, share 4%, twin +6.1 %, in-state h 6.3); BULLAUSDT 2026-03-10 (3 fills, +13.5 %, share 4%, twin -2.8 %, in-state h 11.9)
  - worst 5 coin-days: AVAAIUSDT 2025-12-18 (1 fills, -24.1 %, share -7%, twin -0.1 %, in-state h 3.2); TRADOORUSDT 2026-04-24 (3 fills, -35.9 %, share -10%, twin -12.8 %, in-state h 6.6); ARIAUSDT 2026-04-14 (3 fills, -39.6 %, share -11%, twin -28.0 %, in-state h 15.1); BSBUSDT 2026-04-20 (2 fills, -40.9 %, share -12%, twin -7.8 %, in-state h 3.9); ESPORTSUSDT 2026-05-25 (3 fills, -52.4 %, share -15%, twin +1.0 %, in-state h 7.6)
  - best 5 dates (55% of the sum): 2026-01-31 +70.9, 2026-04-09 +34.0, 2026-02-06 +30.3, 2026-04-08 +28.4, 2026-04-18 +27.5; best 5 coins (60%): BULLAUSDT +83.7, AIAUSDT +38.0, SIRENUSDT +37.0, PLAYUSDT +27.9, RAVEUSDT +22.3

### 5. By month: net sum in % of one limit (fills); B at 500 $ sum in $ in brackets

| cell | 2025-12 | 2026-01 | 2026-02 | 2026-03 | 2026-04 | 2026-05 |
|---|---|---|---|---|---|---|
| D1 | -53.4 (84; -287 $) | +147.6 (87; +572 $) | +85.8 (106; +223 $) | -32.9 (90; -278 $) | +168.6 (251; +430 $) | +0.8 (125; -223 $) |
| D1 first touch (the first fill per coin-day per rung) | -31.7 (52; -184 $) | +138.0 (71; +583 $) | +84.9 (72; +224 $) | +39.0 (55; +164 $) | +100.2 (163; +204 $) | +19.1 (81; +13 $) |
| D1 first fill of the coin-day | +10.9 (35; +29 $) | +133.3 (64; +584 $) | +76.6 (51; +227 $) | +10.6 (37; +46 $) | +64.1 (111; +187 $) | +43.2 (63; +133 $) |
| D1, range 60 s before < 10 % | +20.7 (22; +98 $) | +108.4 (41; +445 $) | +27.9 (36; +105 $) | +22.7 (19; +115 $) | +0.2 (64; -111 $) | +17.6 (46; +41 $) |
| D1, range 60 s before >= 10 % | -74.1 (62; -385 $) | +39.2 (46; +127 $) | +57.8 (70; +118 $) | -55.6 (71; -393 $) | +168.4 (187; +541 $) | -16.9 (79; -264 $) |
| S 8 d, range >= 30 % 60 s before | -3.0 (20; -2 $) | +17.8 (13; +82 $) | -33.7 (16; -134 $) | +10.8 (13; +23 $) | -2.5 (36; -149 $) | +4.8 (13; +19 $) |
| W 8 d, range >= 10 % at the fill | -49.6 (242; -277 $) | +127.5 (255; +372 $) | +2.4 (264; -245 $) | +54.4 (281; -74 $) | +245.3 (513; +417 $) | -15.2 (300; -337 $) |
| sell over, level >= 4 % (the mirror, one position per rung) | +50.4 (46; +186 $) | +83.7 (91; +303 $) | +123.5 (74; +461 $) | +118.0 (90; +411 $) | +46.3 (129; -66 $) | +80.7 (70; +234 $) |

### 6. Positions open at the fill and at once (a position is open from its fill to its L 4 ms exit print; $ = positions × the limit; a description)

| cell | fills | fills with >= 1 other position of the cell open on the coin-day | >= 3 others | mean others open | largest number open at once on one coin-day | largest number open at once over the set (UTC instant) | its sum at a 500 $ limit | at 1 000 $ |
|---|---|---|---|---|---|---|---|---|
| D1 | 743 | 5.0% | 0.0% | 0.050 | 2 (4USDT 2025-12-29) | 12 (2026-01-31 17:12:29) | 6,000 $ | 12,000 $ |
| D1 first touch (the first fill per coin-day per rung) | 494 | 3.2% | 0.0% | 0.032 | 2 (4USDT 2025-12-29) | 12 (2026-01-31 17:12:29) | 6,000 $ | 12,000 $ |
| sell over, level >= 4 % (the mirror, one position per rung) | 500 | 5.0% | 0.0% | 0.052 | 3 (SIRENUSDT 2026-03-22) | 5 (2026-04-09 22:36:33) | 2,500 $ | 5,000 $ |

## 7. The written reading rule (header of `pass5.py`), decided by code: D1 on every set, S and W of pass 4 under the same machine (the rule of pass 4 again, on the corrected set a)

| cell · set | (1) net > 0 and 90 % lower end > 0 | (2) line B at 500 $ > 0 in >= 4 of 6 months | (3) last three months > 0 | (4) real above its twin (D1: same-depth, S and W: in-state) | label on this set |
|---|---|---|---|---|---|
| D1 · i | True (+0.853 %, lower end +0.615 %) | True (5 of 6) | True (+0.722 %) | True | HOLDS |
| D1 · a | True (+1.343 %, lower end +0.961 %) | True (5 of 6) | True (+1.107 %) | True | HOLDS |
| D1 · b | False (+0.426 %, lower end -0.004 %) | False (3 of 6) | True (+0.293 %) | True | positive, (3) and (4) true, but (1) and (2) fails: NOT defined by the written rule |
| S · a | True (+0.749 %, lower end +0.169 %) | True (4 of 6) | True (+0.542 %) | True | HOLDS |
| W · a | True (+0.267 %, lower end +0.184 %) | False (2 of 6) | True (+0.169 %) | True | positive, (3) and (4) true, but (2) fails: NOT defined by the written rule |
| S · i | True (+0.692 %, lower end +0.091 %) | True (4 of 6) | True (+0.671 %) | True | HOLDS |
| W · i | True (+0.316 %, lower end +0.234 %) | True (4 of 6) | True (+0.377 %) | True | HOLDS |
| S · b | False (-0.052 %, lower end -1.112 %) | False (3 of 6) | True (+0.211 %) | True | out at this definition (net <= 0) |
| W · b | True (+0.197 %, lower end +0.059 %) | False (2 of 6) | True (+0.260 %) | True | positive, (3) and (4) true, but (2) fails: NOT defined by the written rule |

- Label of D1 by the written rule: **D1 HOLDS on set i AND on the corrected set a -> the deciding cell of P3, row «rest in advance»**. Set i: HOLDS; corrected set a: HOLDS.

## 8. Beside: the stacked line (his «сколько угодно много»), the critic's rung-free approximation, the skipped refills

| coin-days | line | D fills | net / fill | sum, % of one limit | stacked fills (rung busy) | net / fill of the stacked fills | net / fill of the free-rung fills |
|---|---|---|---|---|---|---|---|
| set i (6 580) | stacked (L 0 re-arm) | 2644 | +0.822 % | +2174.0 | 128 | -0.348 % | +0.882 % |
| set i (6 580) | one position per rung | 2531 | +0.853 % | +2158.8 | 0 | n/a | +0.853 % |
| stacked coin-days of a | stacked (L 0 re-arm) | 3184 | +0.113 % | +360.6 | 698 | -4.230 % | +1.333 % |
| stacked coin-days of a | one position per rung | 2557 | +1.331 % | +3403.3 | 0 | n/a | +1.331 % |
| stacked coin-days of b | stacked (L 0 re-arm) | 483 | +0.142 % | +68.3 | 21 | +4.535 % | -0.058 % |
| stacked coin-days of b | one position per rung | 462 | -0.058 % | -26.9 | 0 | n/a | -0.058 % |

The critic's approximation (the stacked fills of the stored list removed, the rest left as it was) against the exact machine, D buy under level >= 4 %, whole sets:

| set | stored list, all D fills | approximation: free-rung fills of the stored list | exact one-position fills (corrected set) | exact − approximation |
|---|---|---|---|---|
| a | 4368 fills, +0.454 % | 3670 fills, +1.345 % | 3741 fills, +1.343 % | -0.001 points |
| b | 764 fills, +0.539 % | 743 fills, +0.426 % | 743 fills, +0.426 % | -0.000 points |

Skipped refills of the stacked line (cell D, buy under, level >= 4 %, the rung's earlier position still open at L 4 ms), by the reactions known before the print (description columns `R0`; the stacked line's own L 4 ms outcome; **not** a trial, **not** a gate):

| reaction | skipped refills | net / fill | sum, % of one limit | B at 500 $ per fill |
|---|---|---|---|---|
| **set i** |||||
| all skipped refills | 128 | -0.348 % | -44.6 | -2.48 $ |
| decay (last 500 ms <= 25 % of its peak since the earlier fill) | 2 | -3.654 % | -7.3 | -36.66 $ |
| no decay | 126 | -0.296 % | -37.3 | -1.94 $ |
| flip (>= 5 prints and with-us share >= 60 % in the last 1 s) | 2 | +5.600 % | +11.2 | +17.47 $ |
| no flip | 126 | -0.443 % | -55.8 | -2.80 $ |
| turn (retrace >= 25 % of the way to the centre) | 76 | +0.336 % | +25.5 | +1.55 $ |
| no turn | 52 | -1.349 % | -70.1 | -8.38 $ |
| ... 0.25 – 1 | 2 | -6.926 % | -13.9 | -34.63 $ |
| ... >= 1 | 126 | -0.244 % | -30.8 | -1.97 $ |
| ... 0.5 – 1 | 2 | -6.926 % | -13.9 | -34.63 $ |
| ... >= 1 | 126 | -0.244 % | -30.8 | -1.97 $ |
| **sets a + b (stacked coin-days)** |||||
| all skipped refills | 719 | -3.974 % | -2857.4 | -18.70 $ |
| decay (last 500 ms <= 25 % of its peak since the earlier fill) | 9 | +5.507 % | +49.6 | +6.94 $ |
| no decay | 710 | -4.094 % | -2907.0 | -19.02 $ |
| flip (>= 5 prints and with-us share >= 60 % in the last 1 s) | 18 | +6.247 % | +112.4 | +18.93 $ |
| no flip | 701 | -4.237 % | -2969.9 | -19.66 $ |
| turn (retrace >= 25 % of the way to the centre) | 336 | -4.702 % | -1579.9 | -18.41 $ |
| no turn | 383 | -3.336 % | -1277.6 | -18.95 $ |
| repeating volume: last 500 ms / the earlier fill's 500 ms < 0.25 | 8 | +5.807 % | +46.5 | +7.31 $ |
| ... 0.25 – 1 | 42 | +6.480 % | +272.2 | +11.06 $ |
| ... >= 1 | 669 | -4.747 % | -3176.0 | -20.88 $ |
| tape speed: prints in the last 1 s / at the earlier fill < 0.5 | 13 | +8.369 % | +108.8 | +6.72 $ |
| ... 0.5 – 1 | 31 | +6.368 % | +197.4 | +18.08 $ |
| ... >= 1 | 675 | -4.687 % | -3163.6 | -20.87 $ |
