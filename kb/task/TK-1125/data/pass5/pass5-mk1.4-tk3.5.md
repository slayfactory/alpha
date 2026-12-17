# TK-1125 pass 5: one position per rung at L 4 ms (measured, seen data <= 2026-11-13, 14.11 – 13.12.2026 unopened; fees maker 1.4 / taker 3.5 bps a side)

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
| D1 | 2531 (1168) | +0.874 % [+0.636, +1.128] | [+0.571, +1.173] | +8.74 $ | 883 × +5.78 % | 1367 × +0.29 % | 281 × -11.70 % | -58.1 % | 5 of 6 | +0.744 % [+0.451, +1.037] (1735) | +0.374 % |
| D1 first touch (the first fill per coin-day per rung) | 1637 (1168) | +0.769 % [+0.521, +1.020] | [+0.452, +1.087] | +7.69 $ | 506 × +5.56 % | 960 × +0.38 % | 171 × -11.21 % | -55.2 % | 5 of 6 | +0.699 % [+0.377, +1.007] (1051) | +0.379 % |
| D1 first fill of the coin-day | 1168 (1168) | +0.782 % [+0.525, +1.045] | [+0.438, +1.133] | +7.82 $ | 352 × +5.25 % | 702 × +0.49 % | 114 × -11.24 % | -55.2 % | 4 of 6 | +0.624 % [+0.278, +0.957] (718) | +0.395 % |
| D1, range 60 s before < 10 % | 722 (603) | +0.934 % [+0.641, +1.213] | [+0.453, +1.424] | +9.34 $ | 156 × +5.03 % | 517 × +0.79 % | 49 × -10.58 % | -53.7 % | 5 of 6 | +0.765 % [+0.418, +1.099] (424) | +0.435 % |
| D1, range 60 s before >= 10 % | 1783 (742) | +0.874 % [+0.563, +1.205] | [+0.524, +1.212] | +8.74 $ | 723 × +5.94 % | 832 × -0.03 % | 228 × -11.89 % | -58.1 % | 5 of 6 | +0.786 % [+0.427, +1.155] (1300) | +0.488 % |
| S 8 d, range >= 30 % 60 s before | 400 (233) | +0.710 % [+0.109, +1.271] | [+0.173, +1.248] | +7.10 $ | 229 × +4.13 % | 106 × -0.27 % | 65 × -9.73 % | -56.5 % | 5 of 6 | +0.689 % [-0.131, +1.460] (270) | +0.883 % |
| W 8 d, range >= 10 % at the fill | 5732 (2383) | +0.335 % [+0.253, +0.417] | [+0.246, +0.424] | +3.35 $ | 2903 × +2.31 % | 1967 × -0.12 % | 862 × -5.28 % | -56.5 % | 5 of 6 | +0.396 % [+0.288, +0.502] (3649) | +0.125 % |
| sell over, level >= 4 % (the mirror, one position per rung) | 1626 (808) | +0.463 % [+0.148, +0.775] | [+0.163, +0.758] | +4.63 $ | 657 × +5.57 % | 716 × +0.18 % | 253 × -11.99 % | -84.8 % | 5 of 6 | +0.336 % [-0.043, +0.704] (1072) | +0.476 % |

### 2. Money at a size and beside (latency, fees)

| cell | A at 500 $ per fill [90 %] | B at 500 $ per fill [90 %] | A at 1 000 $ | B at 1 000 $ [90 %] | per 1 000 $ of the limit: A / B at 500 $ | B at 500 $ months > 0 | B at 1 000 $ months > 0 | net / fill at L 2 ms / L 230 ms | fees 2 / 5.5 (VIP 0) net / fill |
|---|---|---|---|---|---|---|---|---|---|
| D1 | +3.79 [+2.63, +5.01] $ | +2.33 [+1.20, +3.52] $ | +6.80 [+4.58, +9.12] $ | +2.76 [+0.65, +4.98] $ | +7.57 / +4.67 $ | 5 of 6 | 5 of 6 | +0.885 % / +0.827 % | +0.853 % |
| D1 first touch (the first fill per coin-day per rung) | +3.14 [+1.90, +4.36] $ | +1.82 [+0.62, +3.01] $ | +5.54 [+3.11, +7.95] $ | +1.91 [-0.42, +4.22] $ | +6.27 / +3.63 $ | 4 of 6 | 4 of 6 | +0.786 % / +0.709 % | +0.747 % |
| D1 first fill of the coin-day | +3.23 [+1.98, +4.52] $ | +1.84 [+0.62, +3.10] $ | +5.77 [+3.30, +8.29] $ | +2.05 [-0.31, +4.47] $ | +6.46 / +3.69 $ | 4 of 6 | 4 of 6 | +0.799 % / +0.724 % | +0.760 % |
| D1, range 60 s before < 10 % | +4.08 [+2.64, +5.46] $ | +2.97 [+1.55, +4.33] $ | +7.63 [+4.75, +10.31] $ | +4.73 [+1.94, +7.34] $ | +8.16 / +5.93 $ | 5 of 6 | 5 of 6 | +0.963 % / +0.895 % | +0.911 % |
| D1, range 60 s before >= 10 % | +3.78 [+2.28, +5.35] $ | +2.20 [+0.77, +3.69] $ | +6.68 [+3.84, +9.64] $ | +2.19 [-0.49, +4.97] $ | +7.56 / +4.39 $ | 5 of 6 | 5 of 6 | +0.879 % / +0.827 % | +0.854 % |
| S 8 d, range >= 30 % 60 s before | +3.18 [+0.24, +5.94] $ | +1.76 [-1.05, +4.29] $ | +6.08 [+0.38, +11.51] $ | +1.79 [-3.56, +6.61] $ | +6.35 / +3.52 $ | 5 of 6 | 4 of 6 | +0.729 % / +0.711 % | +0.692 % |
| W 8 d, range >= 10 % at the fill | +1.56 [+1.16, +1.95] $ | +0.56 [+0.17, +0.94] $ | +2.83 [+2.05, +3.60] $ | +0.13 [-0.63, +0.85] $ | +3.12 / +1.12 $ | 4 of 6 | 3 of 6 | +0.340 % / +0.324 % | +0.316 % |
| sell over, level >= 4 % (the mirror, one position per rung) | +2.26 [+0.70, +3.81] $ | +0.76 [-0.76, +2.27] $ | +4.52 [+1.61, +7.47] $ | +0.36 [-2.47, +3.20] $ | +4.51 / +1.52 $ | 4 of 6 | 4 of 6 | +0.497 % / +0.439 % | +0.442 % |

### 3. Concentration and twins

| cell | sum, % of one limit | best coin-day share | best date share | best month share | best 5 coin-days share | top-10 fills share | net / fill without the best 5 coin-days | fills per coin-day of the set | twins on the fills with one: same-depth / in-state / time-shift net per fill · real − same-depth twin |
|---|---|---|---|---|---|---|---|---|---|
| D1 | +2212.3 | 4% | 11% | 56% | 19% | 10% | +0.724 % | 0.385 | same-depth -0.422 % (2531) · in-state +0.051 % (2509) · time-shift +0.085 % (2531) · real − twin +1.296 % |
| D1 first touch (the first fill per coin-day per rung) | +1258.5 | 3% | 16% | 60% | 10% | 12% | +0.698 % | 0.249 | same-depth -0.193 % (1637) · in-state -0.042 % (1615) · time-shift +0.065 % (1637) · real − twin +0.962 % |
| D1 first fill of the coin-day | +912.9 | 2% | 21% | 50% | 7% | 13% | +0.727 % | 0.178 | same-depth -0.311 % (1168) · in-state -0.043 % (1147) · time-shift -0.008 % (1168) · real − twin +1.093 % |
| D1, range 60 s before < 10 % | +674.4 | 2% | 32% | 39% | 10% | 12% | +0.857 % | 0.110 | same-depth +0.103 % (722) · in-state +0.252 % (701) · time-shift +0.102 % (722) · real − twin +0.831 % |
| D1, range 60 s before >= 10 % | +1558.7 | 6% | 9% | 67% | 27% | 14% | +0.664 % | 0.271 | same-depth -0.633 % (1783) · in-state -0.035 % (1783) · time-shift +0.083 % (1783) · real − twin +1.507 % |
| S 8 d, range >= 30 % 60 s before | +284.2 | 19% | 22% | 73% | 58% | 47% | +0.318 % | 0.061 | same-depth -0.641 % (400) · in-state -0.609 % (400) · time-shift +0.389 % (400) · real − twin +1.352 % |
| W 8 d, range >= 10 % at the fill | +1917.7 | 3% | 7% | 60% | 13% | 8% | +0.295 % | 0.871 | same-depth -0.053 % (5717) · in-state -0.092 % (5732) · time-shift -0.006 % (5732) · real − twin +0.387 % |
| sell over, level >= 4 % (the mirror, one position per rung) | +752.1 | 16% | 20% | 34% | 46% | 20% | +0.262 % | 0.247 | same-depth n/a · in-state n/a · time-shift +0.052 % (1626) |

### 4. By name: the best and the worst 5 coin-days of D1 and of its first touch (twin = the time-shift twin's sum on the same fills), best dates and coins

- D1: 2531 fills, sum +2212.3 % of one limit, 1168 coin-days, 170 dates, 267 coins
  - best 5 coin-days: BROCCOLI714USDT 2025-12-31 (8 fills, +98.7 %, share 4%, twin -0.5 %, in-state h 4.1); POWERUSDT 2026-02-26 (14 fills, +94.5 %, share 4%, twin +30.7 %, in-state h 14.0); ARIAUSDT 2026-04-09 (14 fills, +82.2 %, share 4%, twin +56.8 %, in-state h 11.8); SIRENUSDT 2026-04-04 (26 fills, +82.1 %, share 4%, twin +17.6 %, in-state h 19.1); SKYAIUSDT 2026-04-20 (6 fills, +71.7 %, share 3%, twin +9.5 %, in-state h 6.1)
  - worst 5 coin-days: AIOTUSDT 2026-04-03 (37 fills, -53.7 %, share -2%, twin +3.8 %, in-state h 23.6); QUSDT 2026-03-04 (2 fills, -60.0 %, share -3%, twin -0.2 %, in-state h 2.3); LYNUSDT 2026-03-20 (4 fills, -66.2 %, share -3%, twin +4.2 %, in-state h 11.9); LIGHTUSDT 2026-01-01 (6 fills, -69.6 %, share -3%, twin -3.6 %, in-state h 17.0); BANUSDT 2026-03-18 (9 fills, -82.1 %, share -4%, twin -3.5 %, in-state h 10.1)
  - best 5 dates (36% of the sum): 2026-01-31 +250.8, 2026-04-04 +162.5, 2026-04-17 +129.9, 2026-04-09 +129.6, 2026-04-05 +117.1; best 5 coins (30%): SIRENUSDT +207.4, ARIAUSDT +138.3, BROCCOLI714USDT +116.9, BULLAUSDT +100.2, POWERUSDT +91.7
- D1 first touch (the first fill per coin-day per rung): 1637 fills, sum +1258.5 % of one limit, 1168 coin-days, 170 dates, 267 coins
  - best 5 coin-days: POWERUSDT 2026-02-26 (3 fills, +35.1 %, share 3%, twin +12.2 %, in-state h 14.0); KOMAUSDT 2026-04-05 (3 fills, +25.5 %, share 2%, twin +0.2 %, in-state h 11.2); ARIAUSDT 2026-04-09 (3 fills, +24.4 %, share 2%, twin +18.0 %, in-state h 11.8); TAKEUSDT 2026-04-17 (3 fills, +21.5 %, share 2%, twin +14.6 %, in-state h 12.3); GUAUSDT 2026-05-01 (3 fills, +20.3 %, share 2%, twin -4.8 %, in-state h 3.6)
  - worst 5 coin-days: SWARMSUSDT 2025-12-15 (2 fills, -46.1 %, share -4%, twin +5.5 %, in-state h 5.5); AIOTUSDT 2026-04-03 (3 fills, -46.2 %, share -4%, twin +15.6 %, in-state h 23.6); QUSDT 2026-03-28 (3 fills, -52.1 %, share -4%, twin -16.3 %, in-state h 6.3); TAKEUSDT 2025-12-30 (2 fills, -52.3 %, share -4%, twin +0.0 %, in-state h 4.3); QUSDT 2026-03-04 (2 fills, -60.0 %, share -5%, twin -0.2 %, in-state h 2.3)
  - best 5 dates (44% of the sum): 2026-01-31 +202.2, 2026-02-06 +108.5, 2026-04-05 +93.0, 2026-04-14 +78.5, 2026-04-09 +66.5; best 5 coins (26%): RAVEUSDT +73.0, ARIAUSDT +65.9, PTBUSDT +62.5, PIPPINUSDT +62.2, MYXUSDT +57.7

### 5. By month: net sum in % of one limit (fills); B at 500 $ sum in $ in brackets

| cell | 2025-12 | 2026-01 | 2026-02 | 2026-03 | 2026-04 | 2026-05 |
|---|---|---|---|---|---|---|
| D1 | +155.2 (223; +404 $) | +337.1 (277; +1005 $) | +429.8 (296; +1611 $) | -173.6 (268; -1245 $) | +1243.6 (1095; +3651 $) | +220.2 (372; +481 $) |
| D1 first touch (the first fill per coin-day per rung) | +1.2 (162; -181 $) | +316.6 (222; +936 $) | +206.1 (202; +602 $) | -130.9 (187; -961 $) | +750.2 (591; +2419 $) | +115.2 (273; +160 $) |
| D1 first fill of the coin-day | -3.7 (122; -161 $) | +312.3 (176; +970 $) | +156.6 (152; +436 $) | -131.3 (135; -865 $) | +455.5 (378; +1420 $) | +123.5 (205; +353 $) |
| D1, range 60 s before < 10 % | -67.8 (77; -402 $) | +260.6 (130; +760 $) | +157.4 (91; +514 $) | +57.7 (81; +221 $) | +243.5 (221; +1003 $) | +23.0 (122; +45 $) |
| D1, range 60 s before >= 10 % | +212.9 (144; +756 $) | +64.7 (140; +206 $) | +259.6 (199; +1060 $) | -231.3 (185; -1466 $) | +1051.3 (866; +2904 $) | +201.4 (249; +457 $) |
| S 8 d, range >= 30 % 60 s before | +14.9 (36; +2 $) | +18.1 (42; +20 $) | +65.1 (52; +249 $) | -75.3 (48; -413 $) | +206.2 (166; +580 $) | +55.2 (56; +265 $) |
| W 8 d, range >= 10 % at the fill | +50.6 (611; -285 $) | +220.5 (736; +453 $) | +201.6 (736; +145 $) | -56.8 (801; -1017 $) | +1160.1 (1932; +3076 $) | +341.6 (916; +836 $) |
| sell over, level >= 4 % (the mirror, one position per rung) | -23.5 (156; -387 $) | +170.8 (170; +518 $) | +244.9 (228; +629 $) | +82.1 (192; +101 $) | +253.0 (674; +388 $) | +24.8 (206; -17 $) |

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
| D1 | 3741 (1839) | +1.364 % [+0.982, +1.783] | [+0.564, +2.171] | +13.64 $ | 1378 × +6.33 % | 1967 × +0.52 % | 396 × -11.71 % | -52.1 % | 5 of 6 | +1.128 % [+0.604, +1.734] (1553) | +0.608 % |
| D1 first touch (the first fill per coin-day per rung) | 2497 (1839) | +0.963 % [+0.751, +1.175] | [+0.334, +1.676] | +9.63 $ | 740 × +5.93 % | 1501 × +0.61 % | 256 × -11.33 % | -47.4 % | 5 of 6 | +0.796 % [+0.456, +1.113] (1042) | +0.322 % |
| D1 first fill of the coin-day | 1839 (1839) | +0.951 % [+0.742, +1.161] | [+0.350, +1.599] | +9.51 $ | 521 × +5.68 % | 1138 × +0.66 % | 180 × -10.88 % | -47.4 % | 5 of 6 | +1.000 % [+0.669, +1.309] (785) | +0.318 % |
| D1, range 60 s before < 10 % | 1394 (1104) | +1.958 % [+1.679, +2.246] | [+0.792, +3.131] | +19.58 $ | 389 × +6.43 % | 916 × +1.17 % | 89 × -9.46 % | -28.3 % | 5 of 6 | +1.764 % [+1.388, +2.124] (517) | +0.430 % |
| D1, range 60 s before >= 10 % | 2327 (1046) | +1.007 % [+0.389, +1.663] | [+0.278, +1.731] | +10.07 $ | 980 × +6.30 % | 1042 × -0.06 % | 305 × -12.36 % | -52.1 % | 6 of 6 | +0.785 % [-0.022, +1.684] (1027) | +0.968 % |
| S 8 d, range >= 30 % 60 s before | 656 (361) | +0.767 % [+0.186, +1.449] | [+0.154, +1.431] | +7.67 $ | 399 × +3.69 % | 177 × -0.46 % | 80 × -11.06 % | -52.1 % | 5 of 6 | +0.559 % [+0.092, +1.013] (329) | +0.959 % |
| W 8 d, range >= 10 % at the fill | 8491 (3299) | +0.286 % [+0.203, +0.370] | [+0.127, +0.474] | +2.86 $ | 4406 × +2.29 % | 2764 × -0.12 % | 1321 × -5.55 % | -52.1 % | 5 of 6 | +0.188 % [+0.083, +0.300] (3950) | +0.127 % |
| sell over, level >= 4 % (the mirror, one position per rung) | 2120 (966) | +0.949 % [+0.552, +1.328] | [+0.193, +1.703] | +9.49 $ | 960 × +5.50 % | 893 × +0.11 % | 267 × -12.59 % | -126.5 % | 4 of 6 | -0.180 % [-0.995, +0.508] (804) | +0.590 % |

### 2. Money at a size and beside (latency, fees)

| cell | A at 500 $ per fill [90 %] | B at 500 $ per fill [90 %] | A at 1 000 $ | B at 1 000 $ [90 %] | per 1 000 $ of the limit: A / B at 500 $ | B at 500 $ months > 0 | B at 1 000 $ months > 0 | net / fill at L 2 ms / L 230 ms | fees 2 / 5.5 (VIP 0) net / fill |
|---|---|---|---|---|---|---|---|---|---|
| D1 | +5.46 [+4.04, +7.01] $ | +3.37 [+2.10, +4.72] $ | +9.91 [+7.33, +12.74] $ | +4.52 [+2.24, +6.91] $ | +10.92 / +6.74 $ | 5 of 6 | 5 of 6 | +1.422 % / +1.241 % | +1.343 % |
| D1 first touch (the first fill per coin-day per rung) | +4.34 [+3.33, +5.35] $ | +2.70 [+1.74, +3.67] $ | +8.24 [+6.32, +10.20] $ | +3.85 [+1.99, +5.69] $ | +8.68 / +5.40 $ | 5 of 6 | 4 of 6 | +1.005 % / +0.866 % | +0.941 % |
| D1 first fill of the coin-day | +4.20 [+3.21, +5.20] $ | +2.57 [+1.62, +3.54] $ | +8.03 [+6.14, +9.93] $ | +3.68 [+1.88, +5.49] $ | +8.41 / +5.14 $ | 5 of 6 | 5 of 6 | +0.984 % / +0.847 % | +0.929 % |
| D1, range 60 s before < 10 % | +8.72 [+7.51, +9.93] $ | +6.78 [+5.69, +7.91] $ | +16.27 [+13.99, +18.51] $ | +11.40 [+9.40, +13.42] $ | +17.44 / +13.57 $ | 5 of 6 | 5 of 6 | +1.988 % / +1.903 % | +1.936 % |
| D1, range 60 s before >= 10 % | +3.49 [+1.22, +5.89] $ | +1.30 [-0.65, +3.40] $ | +6.08 [+1.97, +10.40] $ | +0.37 [-3.14, +4.01] $ | +6.99 / +2.61 $ | 5 of 6 | 2 of 6 | +1.082 % / +0.841 % | +0.987 % |
| S 8 d, range >= 30 % 60 s before | +2.62 [+0.14, +5.21] $ | +1.03 [-1.32, +3.37] $ | +4.23 [-0.41, +8.78] $ | +0.32 [-4.14, +4.71] $ | +5.24 / +2.05 $ | 4 of 6 | 2 of 6 | +0.872 % / +0.653 % | +0.749 % |
| W 8 d, range >= 10 % at the fill | +1.17 [+0.82, +1.52] $ | +0.10 [-0.23, +0.43] $ | +2.07 [+1.39, +2.72] $ | -0.74 [-1.38, -0.12] $ | +2.35 / +0.21 $ | 2 of 6 | 2 of 6 | +0.306 % / +0.241 % | +0.267 % |
| sell over, level >= 4 % (the mirror, one position per rung) | +3.60 [+1.78, +5.24] $ | +1.54 [-0.25, +3.11] $ | +6.10 [+2.57, +9.28] $ | +0.81 [-2.69, +3.85] $ | +7.19 / +3.07 $ | 3 of 6 | 3 of 6 | +0.979 % / +0.821 % | +0.929 % |

### 3. Concentration and twins

| cell | sum, % of one limit | best coin-day share | best date share | best month share | best 5 coin-days share | top-10 fills share | net / fill without the best 5 coin-days | fills per coin-day of the set | twins on the fills with one: same-depth / in-state / time-shift net per fill · real − same-depth twin |
|---|---|---|---|---|---|---|---|---|---|
| D1 | +5103.4 | 14% | 41% | 56% | 32% | 4% | +0.977 % | 0.494 | same-depth -0.084 % (3741) · in-state -0.226 % (3699) · time-shift -0.165 % (3741) · real − twin +1.448 % |
| D1 first touch (the first fill per coin-day per rung) | +2404.4 | 1% | 49% | 53% | 6% | 8% | +0.906 % | 0.330 | same-depth -0.028 % (2497) · in-state -0.121 % (2456) · time-shift -0.077 % (2497) · real − twin +0.990 % |
| D1 first fill of the coin-day | +1748.3 | 1% | 45% | 45% | 5% | 9% | +0.903 % | 0.243 | same-depth -0.051 % (1839) · in-state -0.104 % (1798) · time-shift -0.024 % (1839) · real − twin +1.001 % |
| D1, range 60 s before < 10 % | +2730.0 | 3% | 54% | 57% | 14% | 6% | +1.748 % | 0.184 | same-depth +0.358 % (1394) · in-state +0.259 % (1352) · time-shift +0.020 % (1394) · real − twin +1.601 % |
| D1, range 60 s before >= 10 % | +2343.3 | 30% | 31% | 54% | 64% | 10% | +0.388 % | 0.307 | same-depth -0.338 % (2327) · in-state -0.501 % (2327) · time-shift -0.268 % (2327) · real − twin +1.345 % |
| S 8 d, range >= 30 % 60 s before | +503.1 | 42% | 42% | 50% | 60% | 44% | +0.327 % | 0.087 | same-depth -0.397 % (656) · in-state -0.386 % (656) · time-shift -0.195 % (656) · real − twin +1.164 % |
| W 8 d, range >= 10 % at the fill | +2426.0 | 9% | 38% | 48% | 22% | 9% | +0.224 % | 1.121 | same-depth -0.067 % (8462) · in-state -0.176 % (8491) · time-shift -0.031 % (8491) · real − twin +0.353 % |
| sell over, level >= 4 % (the mirror, one position per rung) | +2012.1 | 10% | 59% | 74% | 28% | 8% | +0.712 % | 0.280 | same-depth n/a · in-state n/a · time-shift -0.033 % (2120) |

### 4. By name: the best and the worst 5 coin-days of D1 and of its first touch (twin = the time-shift twin's sum on the same fills), best dates and coins

- D1: 3741 fills, sum +5103.4 % of one limit, 1839 coin-days, 166 dates, 364 coins
  - best 5 coin-days: HFTUSDT 2026-08-07 (61 fills, +692.1 %, share 14%, twin -94.0 %, in-state h 8.8); MITOUSDT 2026-10-23 (83 fills, +567.2 %, share 11%, twin -209.2 %, in-state h 1.3); SCRTUSDT 2026-08-22 (14 fills, +134.6 %, share 3%, twin -7.4 %, in-state h 1.6); TRIAUSDT 2026-08-22 (16 fills, +129.3 %, share 3%, twin +0.9 %, in-state h 1.3); RAVEUSDT 2026-08-22 (16 fills, +112.2 %, share 2%, twin +7.1 %, in-state h 1.0)
  - worst 5 coin-days: XANUSDT 2026-09-08 (3 fills, -53.5 %, share -1%, twin +1.9 %, in-state h 1.4); ARIAUSDT 2026-08-27 (4 fills, -55.4 %, share -1%, twin -4.1 %, in-state h 5.3); BULLAUSDT 2026-10-27 (20 fills, -99.2 %, share -2%, twin -10.0 %, in-state h 15.9); HUSDT 2026-06-08 (12 fills, -125.8 %, share -2%, twin -100.1 %, in-state h 7.0); VELVETUSDT 2026-08-24 (16 fills, -180.6 %, share -4%, twin -195.3 %, in-state h 10.9)
  - best 5 dates (75% of the sum): 2026-08-22 +2080.5, 2026-08-07 +743.2, 2026-10-23 +569.4, 2026-10-07 +218.4, 2026-09-23 +199.9; best 5 coins (35%): HFTUSDT +694.7, MITOUSDT +599.6, AKEUSDT +200.7, ESPORTSUSDT +141.7, TRIAUSDT +136.1
- D1 first touch (the first fill per coin-day per rung): 2497 fills, sum +2404.4 % of one limit, 1839 coin-days, 166 dates, 364 coins
  - best 5 coin-days: MAVIAUSDT 2026-08-22 (2 fills, +35.8 %, share 1%, twin -0.0 %, in-state h 1.1); AKEUSDT 2026-08-26 (3 fills, +33.9 %, share 1%, twin +1.4 %, in-state h 4.5); FHEUSDT 2026-08-22 (3 fills, +30.8 %, share 1%, twin -1.2 %, in-state h 1.1); SCRTUSDT 2026-08-22 (2 fills, +26.8 %, share 1%, twin -1.2 %, in-state h 1.6); PIEVERSEUSDT 2026-08-22 (2 fills, +25.0 %, share 1%, twin -0.6 %, in-state h 1.1)
  - worst 5 coin-days: DOSUSDT 2026-10-12 (1 fills, -47.4 %, share -2%, twin -1.5 %, in-state h 3.9); XANUSDT 2026-09-08 (3 fills, -53.5 %, share -2%, twin +1.9 %, in-state h 1.4); ARIAUSDT 2026-08-27 (3 fills, -53.8 %, share -2%, twin -4.7 %, in-state h 5.3); BULLAUSDT 2026-10-27 (3 fills, -59.9 %, share -2%, twin +3.1 %, in-state h 15.9); HUSDT 2026-06-08 (3 fills, -76.7 %, share -3%, twin -15.5 %, in-state h 7.0)
  - best 5 dates (74% of the sum): 2026-08-22 +1171.0, 2026-10-07 +218.4, 2026-09-23 +189.0, 2026-06-04 +96.4, 2026-10-29 +94.2; best 5 coins (16%): AKEUSDT +130.5, VELVETUSDT +78.3, LYNUSDT +56.7, BTWUSDT +56.2, HANAUSDT +51.3

### 5. By month: net sum in % of one limit (fills); B at 500 $ sum in $ in brackets

| cell | 2026-06 | 2026-07 | 2026-08 | 2026-09 | 2026-10 | 2026-11 |
|---|---|---|---|---|---|---|
| D1 | +521.4 (715; +1377 $) | -2.5 (530; -505 $) | +2833.0 (943; +8388 $) | +652.1 (601; +1961 $) | +960.4 (727; +860 $) | +139.1 (225; +527 $) |
| D1 first touch (the first fill per coin-day per rung) | +409.5 (491; +1269 $) | -117.7 (341; -838 $) | +1282.9 (623; +4270 $) | +495.5 (442; +1538 $) | +206.9 (462; +81 $) | +127.2 (138; +421 $) |
| D1 first fill of the coin-day | +285.5 (363; +854 $) | -109.3 (235; -719 $) | +787.0 (456; +2388 $) | +434.4 (346; +1312 $) | +231.0 (341; +404 $) | +119.8 (98; +488 $) |
| D1, range 60 s before < 10 % | +322.4 (261; +1158 $) | -58.7 (180; -418 $) | +1554.3 (436; +5155 $) | +381.0 (225; +1513 $) | +424.4 (230; +1605 $) | +106.6 (62; +444 $) |
| D1, range 60 s before >= 10 % | +196.7 (451; +208 $) | +74.8 (347; +6 $) | +1265.3 (502; +3178 $) | +248.7 (369; +359 $) | +532.0 (496; -766 $) | +25.9 (162; +50 $) |
| S 8 d, range >= 30 % 60 s before | +38.2 (89; -14 $) | +29.8 (90; +22 $) | +251.1 (148; +429 $) | +120.1 (136; +376 $) | +81.7 (142; +63 $) | -17.8 (51; -203 $) |
| W 8 d, range >= 10 % at the fill | +413.2 (1669; -181 $) | +105.4 (1151; -731 $) | +1166.4 (1721; +2177 $) | +465.8 (1828; +837 $) | +313.7 (1513; -490 $) | -38.5 (609; -741 $) |
| sell over, level >= 4 % (the mirror, one position per rung) | +213.8 (403; +331 $) | +462.8 (342; +1595 $) | +1480.5 (571; +3447 $) | +61.4 (281; -83 $) | -32.5 (377; -1068 $) | -173.9 (146; -962 $) |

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
| D1 | 743 (361) | +0.447 % [+0.018, +0.852] | [-0.003, +0.890] | +4.47 $ | 254 × +5.21 % | 404 × +0.23 % | 85 × -12.73 % | -61.3 % | 4 of 6 | +0.314 % [-0.304, +0.875] (466) | +0.634 % |
| D1 first touch (the first fill per coin-day per rung) | 494 (361) | +0.729 % [+0.261, +1.177] | [+0.258, +1.189] | +7.29 $ | 164 × +5.17 % | 281 × +0.42 % | 49 × -12.34 % | -58.3 % | 5 of 6 | +0.551 % [-0.104, +1.159] (299) | +0.696 % |
| D1 first fill of the coin-day | 361 (361) | +0.960 % [+0.479, +1.405] | [+0.457, +1.440] | +9.60 $ | 119 × +5.05 % | 209 × +0.45 % | 33 × -10.59 % | -47.6 % | 6 of 6 | +0.580 % [-0.092, +1.205] (211) | +0.704 % |
| D1, range 60 s before < 10 % | 228 (187) | +0.890 % [+0.362, +1.359] | [+0.194, +1.537] | +8.90 $ | 52 × +5.01 % | 162 × +0.60 % | 14 × -11.08 % | -47.6 % | 6 of 6 | +0.338 % [-0.469, +1.040] (129) | +0.757 % |
| D1, range 60 s before >= 10 % | 515 (234) | +0.251 % [-0.333, +0.780] | [-0.319, +0.787] | +2.51 $ | 202 × +5.26 % | 242 × -0.03 % | 71 × -13.06 % | -61.3 % | 3 of 6 | +0.305 % [-0.507, +1.042] (337) | +0.845 % |
| S 8 d, range >= 30 % 60 s before | 111 (65) | -0.034 % [-1.092, +0.912] | [-1.067, +0.916] | -0.34 $ | 59 × +3.38 % | 36 × -0.10 % | 16 × -12.48 % | -39.9 % | 3 of 6 | +0.230 % [-1.214, +1.655] (62) | +1.523 % |
| W 8 d, range >= 10 % at the fill | 1855 (736) | +0.216 % [+0.078, +0.345] | [+0.072, +0.349] | +2.16 $ | 942 × +2.13 % | 619 × -0.04 % | 294 × -5.39 % | -58.3 % | 4 of 6 | +0.279 % [+0.095, +0.449] (1094) | +0.203 % |
| sell over, level >= 4 % (the mirror, one position per rung) | 500 (237) | +1.026 % [+0.561, +1.442] | [+0.595, +1.432] | +10.26 $ | 206 × +5.40 % | 237 × +0.20 % | 57 × -11.34 % | -38.1 % | 6 of 6 | +0.868 % [+0.198, +1.461] (289) | +0.670 % |

### 2. Money at a size and beside (latency, fees)

| cell | A at 500 $ per fill [90 %] | B at 500 $ per fill [90 %] | A at 1 000 $ | B at 1 000 $ [90 %] | per 1 000 $ of the limit: A / B at 500 $ | B at 500 $ months > 0 | B at 1 000 $ months > 0 | net / fill at L 2 ms / L 230 ms | fees 2 / 5.5 (VIP 0) net / fill |
|---|---|---|---|---|---|---|---|---|---|
| D1 | +2.04 [+0.03, +3.96] $ | +0.68 [-1.27, +2.60] $ | +3.74 [-0.23, +7.51] $ | +0.10 [-3.73, +3.87] $ | +4.08 / +1.37 $ | 3 of 6 | 3 of 6 | +0.447 % / +0.447 % | +0.426 % |
| D1 first touch (the first fill per coin-day per rung) | +3.34 [+1.07, +5.51] $ | +2.13 [-0.08, +4.28] $ | +5.95 [+1.47, +10.24] $ | +2.68 [-1.67, +6.96] $ | +6.68 / +4.26 $ | 5 of 6 | 4 of 6 | +0.729 % / +0.729 % | +0.708 % |
| D1 first fill of the coin-day | +4.85 [+2.48, +7.03] $ | +3.44 [+1.13, +5.57] $ | +8.98 [+4.37, +13.27] $ | +5.20 [+0.77, +9.32] $ | +9.70 / +6.88 $ | 6 of 6 | 6 of 6 | +0.960 % / +0.960 % | +0.938 % |
| D1, range 60 s before < 10 % | +4.22 [+1.68, +6.45] $ | +3.14 [+0.59, +5.35] $ | +7.77 [+2.65, +12.20] $ | +4.81 [-0.17, +9.13] $ | +8.45 / +6.29 $ | 5 of 6 | 5 of 6 | +0.889 % / +0.889 % | +0.867 % |
| D1, range 60 s before >= 10 % | +1.07 [-1.67, +3.61] $ | -0.40 [-3.08, +2.10] $ | +1.95 [-3.49, +6.95] $ | -1.98 [-7.29, +2.95] $ | +2.15 / -0.81 $ | 3 of 6 | 3 of 6 | +0.251 % / +0.251 % | +0.231 % |
| S 8 d, range >= 30 % 60 s before | +0.00 [-4.95, +4.46] $ | -1.38 [-6.22, +3.14] $ | +0.43 [-9.31, +9.07] $ | -3.62 [-12.99, +4.95] $ | +0.01 / -2.76 $ | 3 of 6 | 4 of 6 | -0.033 % / -0.033 % | -0.052 % |
| W 8 d, range >= 10 % at the fill | +1.05 [+0.38, +1.68] $ | +0.00 [-0.68, +0.65] $ | +1.96 [+0.66, +3.17] $ | -0.86 [-2.19, +0.40] $ | +2.10 / +0.01 $ | 2 of 6 | 2 of 6 | +0.216 % / +0.213 % | +0.197 % |
| sell over, level >= 4 % (the mirror, one position per rung) | +4.43 [+2.32, +6.35] $ | +3.15 [+1.08, +5.03] $ | +8.34 [+4.29, +12.10] $ | +4.59 [+0.78, +8.10] $ | +8.85 / +6.30 $ | 5 of 6 | 5 of 6 | +1.049 % / +1.015 % | +1.006 % |

### 3. Concentration and twins

| cell | sum, % of one limit | best coin-day share | best date share | best month share | best 5 coin-days share | top-10 fills share | net / fill without the best 5 coin-days | fills per coin-day of the set | twins on the fills with one: same-depth / in-state / time-shift net per fill · real − same-depth twin |
|---|---|---|---|---|---|---|---|---|---|
| D1 | +332.2 | 10% | 24% | 52% | 32% | 28% | +0.316 % | 0.371 | same-depth -0.380 % (743) · in-state -0.673 % (737) · time-shift -0.176 % (743) · real − twin +0.827 % |
| D1 first touch (the first fill per coin-day per rung) | +360.1 | 5% | 20% | 39% | 21% | 24% | +0.595 % | 0.247 | same-depth -0.335 % (494) · in-state -0.193 % (489) · time-shift -0.038 % (494) · real − twin +1.064 % |
| D1 first fill of the coin-day | +346.4 | 3% | 21% | 39% | 12% | 22% | +0.854 % | 0.180 | same-depth -0.319 % (361) · in-state +0.051 % (356) · time-shift +0.031 % (361) · real − twin +1.279 % |
| D1, range 60 s before < 10 % | +202.8 | 7% | 37% | 54% | 26% | 34% | +0.703 % | 0.114 | same-depth -0.328 % (228) · in-state +0.322 % (222) · time-shift -0.013 % (228) · real − twin +1.218 % |
| D1, range 60 s before >= 10 % | +129.4 | 21% | 35% | 133% | 77% | 71% | +0.060 % | 0.258 | same-depth -0.403 % (515) · in-state -1.103 % (515) · time-shift -0.247 % (515) · real − twin +0.655 % |
| S 8 d, range >= 30 % 60 s before | -3.7 | n/a | n/a | n/a | n/a | n/a | -0.552 % | 0.056 | same-depth -0.177 % (111) · in-state -0.711 % (111) · time-shift -0.680 % (111) · real − twin +0.143 % |
| W 8 d, range >= 10 % at the fill | +399.9 | 7% | 12% | 64% | 28% | 19% | +0.161 % | 0.927 | same-depth -0.273 % (1848) · in-state -0.222 % (1855) · time-shift -0.065 % (1855) · real − twin +0.489 % |
| sell over, level >= 4 % (the mirror, one position per rung) | +512.9 | 7% | 13% | 24% | 30% | 23% | +0.811 % | 0.250 | same-depth n/a · in-state n/a · time-shift -0.152 % (500) |

### 4. By name: the best and the worst 5 coin-days of D1 and of its first touch (twin = the time-shift twin's sum on the same fills), best dates and coins

- D1: 743 fills, sum +332.2 % of one limit, 361 coin-days, 143 dates, 165 coins
  - best 5 coin-days: ZKPUSDT 2026-02-01 (6 fills, +31.9 %, share 10%, twin +5.4 %, in-state h 6.9); AIOTUSDT 2026-04-12 (10 fills, +20.8 %, share 6%, twin +17.9 %, in-state h 15.9); NOMUSDT 2026-04-02 (4 fills, +18.8 %, share 6%, twin +17.0 %, in-state h 14.1); QUSDT 2026-04-22 (4 fills, +17.5 %, share 5%, twin -5.8 %, in-state h 4.6); RAVEUSDT 2026-04-09 (4 fills, +17.0 %, share 5%, twin +7.3 %, in-state h 6.3)
  - worst 5 coin-days: LIGHTUSDT 2025-12-21 (10 fills, -36.8 %, share -11%, twin -56.8 %, in-state h 9.4); TRADOORUSDT 2026-04-24 (11 fills, -39.0 %, share -12%, twin +7.5 %, in-state h 6.6); BSBUSDT 2026-04-20 (3 fills, -45.3 %, share -14%, twin -8.3 %, in-state h 3.9); ARIAUSDT 2026-04-14 (14 fills, -53.7 %, share -16%, twin -61.4 %, in-state h 15.1); ESPORTSUSDT 2026-05-25 (8 fills, -103.7 %, share -31%, twin +0.2 %, in-state h 7.6)
  - best 5 dates (70% of the sum): 2026-01-31 +78.1, 2026-04-12 +51.1, 2026-04-09 +36.4, 2026-04-18 +34.3, 2026-02-01 +31.9; best 5 coins (64%): BULLAUSDT +75.8, ZKPUSDT +36.8, AIAUSDT +36.5, AIOTUSDT +34.2, PLAYUSDT +29.5
- D1 first touch (the first fill per coin-day per rung): 494 fills, sum +360.1 % of one limit, 361 coin-days, 143 dates, 165 coins
  - best 5 coin-days: GENIUSUSDT 2026-04-18 (3 fills, +16.2 %, share 5%, twin +1.5 %, in-state h 10.2); LYNUSDT 2026-01-10 (2 fills, +15.5 %, share 4%, twin -3.9 %, in-state h 3.7); AIAUSDT 2026-05-31 (3 fills, +14.7 %, share 4%, twin +4.6 %, in-state h 5.7); RAVEUSDT 2026-04-09 (2 fills, +13.9 %, share 4%, twin +6.1 %, in-state h 6.3); BULLAUSDT 2026-03-10 (3 fills, +13.6 %, share 4%, twin -2.8 %, in-state h 11.9)
  - worst 5 coin-days: AVAAIUSDT 2025-12-18 (1 fills, -24.1 %, share -7%, twin -0.0 %, in-state h 3.2); TRADOORUSDT 2026-04-24 (3 fills, -35.9 %, share -10%, twin -12.7 %, in-state h 6.6); ARIAUSDT 2026-04-14 (3 fills, -39.6 %, share -11%, twin -27.9 %, in-state h 15.1); BSBUSDT 2026-04-20 (2 fills, -40.8 %, share -11%, twin -7.8 %, in-state h 3.9); ESPORTSUSDT 2026-05-25 (3 fills, -52.3 %, share -15%, twin +1.1 %, in-state h 7.6)
  - best 5 dates (53% of the sum): 2026-01-31 +71.3, 2026-04-09 +34.2, 2026-02-06 +30.4, 2026-04-08 +28.5, 2026-04-18 +27.8; best 5 coins (58%): BULLAUSDT +84.3, AIAUSDT +38.2, SIRENUSDT +37.2, PLAYUSDT +28.0, RAVEUSDT +22.3

### 5. By month: net sum in % of one limit (fills); B at 500 $ sum in $ in brackets

| cell | 2025-12 | 2026-01 | 2026-02 | 2026-03 | 2026-04 | 2026-05 |
|---|---|---|---|---|---|---|
| D1 | -51.5 (84; -278 $) | +149.4 (87; +579 $) | +88.0 (106; +233 $) | -31.0 (90; -268 $) | +173.8 (251; +454 $) | +3.5 (125; -210 $) |
| D1 first touch (the first fill per coin-day per rung) | -30.5 (52; -178 $) | +139.4 (71; +589 $) | +86.5 (72; +230 $) | +40.3 (55; +170 $) | +103.6 (163; +219 $) | +20.9 (81; +22 $) |
| D1 first fill of the coin-day | +11.7 (35; +33 $) | +134.6 (64; +589 $) | +77.7 (51; +232 $) | +11.5 (37; +50 $) | +66.4 (111; +197 $) | +44.7 (63; +140 $) |
| D1, range 60 s before < 10 % | +21.2 (22; +100 $) | +109.2 (41; +448 $) | +28.8 (36; +109 $) | +23.1 (19; +117 $) | +1.7 (64; -104 $) | +18.8 (46; +46 $) |
| D1, range 60 s before >= 10 % | -72.7 (62; -379 $) | +40.1 (46; +131 $) | +59.2 (70; +124 $) | -54.1 (71; -386 $) | +172.1 (187; +558 $) | -15.3 (79; -257 $) |
| S 8 d, range >= 30 % 60 s before | -2.7 (20; -1 $) | +18.1 (13; +83 $) | -33.4 (16; -132 $) | +11.1 (13; +24 $) | -1.8 (36; -146 $) | +5.0 (13; +19 $) |
| W 8 d, range >= 10 % at the fill | -44.9 (242; -256 $) | +132.3 (255; +393 $) | +7.4 (264; -224 $) | +59.7 (281; -52 $) | +255.1 (513; +458 $) | -9.5 (300; -313 $) |
| sell over, level >= 4 % (the mirror, one position per rung) | +51.4 (46; +191 $) | +85.7 (91; +312 $) | +125.0 (74; +468 $) | +119.8 (90; +419 $) | +48.9 (129; -55 $) | +82.1 (70; +240 $) |

### 6. Positions open at the fill and at once (a position is open from its fill to its L 4 ms exit print; $ = positions × the limit; a description)

| cell | fills | fills with >= 1 other position of the cell open on the coin-day | >= 3 others | mean others open | largest number open at once on one coin-day | largest number open at once over the set (UTC instant) | its sum at a 500 $ limit | at 1 000 $ |
|---|---|---|---|---|---|---|---|---|
| D1 | 743 | 5.0% | 0.0% | 0.050 | 2 (4USDT 2025-12-29) | 12 (2026-01-31 17:12:29) | 6,000 $ | 12,000 $ |
| D1 first touch (the first fill per coin-day per rung) | 494 | 3.2% | 0.0% | 0.032 | 2 (4USDT 2025-12-29) | 12 (2026-01-31 17:12:29) | 6,000 $ | 12,000 $ |
| sell over, level >= 4 % (the mirror, one position per rung) | 500 | 5.0% | 0.0% | 0.052 | 3 (SIRENUSDT 2026-03-22) | 5 (2026-04-09 22:36:33) | 2,500 $ | 5,000 $ |

## 7. The written reading rule (header of `pass5.py`), decided by code: D1 on every set, S and W of pass 4 under the same machine (the rule of pass 4 again, on the corrected set a)

| cell · set | (1) net > 0 and 90 % lower end > 0 | (2) line B at 500 $ > 0 in >= 4 of 6 months | (3) last three months > 0 | (4) real above its twin (D1: same-depth, S and W: in-state) | label on this set |
|---|---|---|---|---|---|
| D1 · i | True (+0.874 %, lower end +0.636 %) | True (5 of 6) | True (+0.744 %) | True | HOLDS |
| D1 · a | True (+1.364 %, lower end +0.982 %) | True (5 of 6) | True (+1.128 %) | True | HOLDS |
| D1 · b | True (+0.447 %, lower end +0.018 %) | False (3 of 6) | True (+0.314 %) | True | positive, (3) and (4) true, but (2) fails: NOT defined by the written rule |
| S · a | True (+0.767 %, lower end +0.186 %) | True (4 of 6) | True (+0.559 %) | True | HOLDS |
| W · a | True (+0.286 %, lower end +0.203 %) | False (2 of 6) | True (+0.188 %) | True | positive, (3) and (4) true, but (2) fails: NOT defined by the written rule |
| S · i | True (+0.710 %, lower end +0.109 %) | True (5 of 6) | True (+0.689 %) | True | HOLDS |
| W · i | True (+0.335 %, lower end +0.253 %) | True (4 of 6) | True (+0.396 %) | True | HOLDS |
| S · b | False (-0.034 %, lower end -1.092 %) | False (3 of 6) | True (+0.230 %) | True | out at this definition (net <= 0) |
| W · b | True (+0.216 %, lower end +0.078 %) | False (2 of 6) | True (+0.279 %) | True | positive, (3) and (4) true, but (2) fails: NOT defined by the written rule |

- Label of D1 by the written rule: **D1 HOLDS on set i AND on the corrected set a -> the deciding cell of P3, row «rest in advance»**. Set i: HOLDS; corrected set a: HOLDS.

## 8. Beside: the stacked line (his «сколько угодно много»), the critic's rung-free approximation, the skipped refills

| coin-days | line | D fills | net / fill | sum, % of one limit | stacked fills (rung busy) | net / fill of the stacked fills | net / fill of the free-rung fills |
|---|---|---|---|---|---|---|---|
| set i (6 580) | stacked (L 0 re-arm) | 2644 | +0.843 % | +2230.1 | 128 | -0.326 % | +0.903 % |
| set i (6 580) | one position per rung | 2531 | +0.874 % | +2212.3 | 0 | n/a | +0.874 % |
| stacked coin-days of a | stacked (L 0 re-arm) | 3184 | +0.134 % | +426.8 | 698 | -4.209 % | +1.353 % |
| stacked coin-days of a | one position per rung | 2557 | +1.352 % | +3455.8 | 0 | n/a | +1.352 % |
| stacked coin-days of b | stacked (L 0 re-arm) | 483 | +0.163 % | +78.7 | 21 | +4.550 % | -0.037 % |
| stacked coin-days of b | one position per rung | 462 | -0.037 % | -16.9 | 0 | n/a | -0.037 % |

The critic's approximation (the stacked fills of the stored list removed, the rest left as it was) against the exact machine, D buy under level >= 4 %, whole sets:

| set | stored list, all D fills | approximation: free-rung fills of the stored list | exact one-position fills (corrected set) | exact − approximation |
|---|---|---|---|---|
| a | 4368 fills, +0.475 % | 3670 fills, +1.366 % | 3741 fills, +1.364 % | -0.001 points |
| b | 764 fills, +0.560 % | 743 fills, +0.447 % | 743 fills, +0.447 % | -0.000 points |

Skipped refills of the stacked line (cell D, buy under, level >= 4 %, the rung's earlier position still open at L 4 ms), by the reactions known before the print (description columns `R0`; the stacked line's own L 4 ms outcome; **not** a trial, **not** a gate):

| reaction | skipped refills | net / fill | sum, % of one limit | B at 500 $ per fill |
|---|---|---|---|---|
| **set i** |||||
| all skipped refills | 128 | -0.326 % | -41.7 | -2.40 $ |
| decay (last 500 ms <= 25 % of its peak since the earlier fill) | 2 | -3.635 % | -7.3 | -36.59 $ |
| no decay | 126 | -0.273 % | -34.4 | -1.85 $ |
| flip (>= 5 prints and with-us share >= 60 % in the last 1 s) | 2 | +5.612 % | +11.2 | +17.51 $ |
| no flip | 126 | -0.420 % | -52.9 | -2.71 $ |
| turn (retrace >= 25 % of the way to the centre) | 76 | +0.358 % | +27.2 | +1.63 $ |
| no turn | 52 | -1.325 % | -68.9 | -8.28 $ |
| ... 0.25 – 1 | 2 | -6.900 % | -13.8 | -34.50 $ |
| ... >= 1 | 126 | -0.221 % | -27.9 | -1.89 $ |
| ... 0.5 – 1 | 2 | -6.900 % | -13.8 | -34.50 $ |
| ... >= 1 | 126 | -0.221 % | -27.9 | -1.89 $ |
| **sets a + b (stacked coin-days)** |||||
| all skipped refills | 719 | -3.953 % | -2842.1 | -18.63 $ |
| decay (last 500 ms <= 25 % of its peak since the earlier fill) | 9 | +5.524 % | +49.7 | +6.97 $ |
| no decay | 710 | -4.073 % | -2891.8 | -18.95 $ |
| flip (>= 5 prints and with-us share >= 60 % in the last 1 s) | 18 | +6.260 % | +112.7 | +18.97 $ |
| no flip | 701 | -4.215 % | -2954.8 | -19.60 $ |
| turn (retrace >= 25 % of the way to the centre) | 336 | -4.681 % | -1572.9 | -18.35 $ |
| no turn | 383 | -3.314 % | -1269.2 | -18.88 $ |
| repeating volume: last 500 ms / the earlier fill's 500 ms < 0.25 | 8 | +5.823 % | +46.6 | +7.34 $ |
| ... 0.25 – 1 | 42 | +6.496 % | +272.9 | +11.10 $ |
| ... >= 1 | 669 | -4.726 % | -3161.5 | -20.81 $ |
| tape speed: prints in the last 1 s / at the earlier fill < 0.5 | 13 | +8.383 % | +109.0 | +6.74 $ |
| ... 0.5 – 1 | 31 | +6.385 % | +197.9 | +18.14 $ |
| ... >= 1 | 675 | -4.665 % | -3149.0 | -20.81 $ |
