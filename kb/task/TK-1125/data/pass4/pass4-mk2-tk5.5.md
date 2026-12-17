# TK-1125 pass 4: three fixed cells on never-opened coin-days (measured, seen data <= 2026-11-13, 14.11 – 13.12.2026 unopened; fees maker 2 / taker 5.5 bps a side)

Draw: seed 1128; facts {"in_state_coin_days_window_a_in_store": 8714, "opened_pass2_in_state": 139, "drawn_pass3_in_state": 1000, "set_a": 7575, "control_population": 77938, "set_b_population": 8580, "n_rows": 10575}; per month {"ctl": {"population": {"2026-06": 13667, "2026-07": 14893, "2026-08": 14232, "2026-09": 14240, "2026-10": 14633, "2026-11": 6273}, "drawn": {"2026-06": 175, "2026-07": 191, "2026-08": 183, "2026-09": 183, "2026-10": 188, "2026-11": 80}}, "b": {"population": {"2025-12": 807, "2026-01": 1833, "2026-02": 1697, "2026-04": 1755, "2026-05": 1297, "2026-03": 1191}, "drawn": {"2025-12": 188, "2026-01": 427, "2026-02": 396, "2026-04": 409, "2026-05": 302, "2026-03": 278}}}. Done 10574 of 10575 coin-days, wall 1745 s, fills 1276158, coin-days at the per-call event cap 0. Cells (trial counter 3, fixed before the run): D · S · W as in the header of `tools/p42/tk1125/pass4.py`; everything else is description. Money: % of the notional of one limit (0.01 % = 0.10 $ at a 1 000 $ limit), L 4 ms, line A: size = min(X, capA), the exit completes; line B: size = min(X, capA, capX) for wins, losses in full (модель: no queue, no impact, capacity = printed notional). Intervals: 90 % percentile bootstrap, 4 000 resamples, the unit named (coin-day = every coin-day of the set, fills or not). Twin = the same fill entered at a random print of the same coin-day (in-state twin: in an in-state bin; same-depth twin: where the fill's rung would put its level >= 4 % away).


## set a — 7575 never-opened in-state coin-days, 2026-06-01 … 11-13 (the one the rule reads)

months in the set: 2026-06, 2026-07, 2026-08, 2026-09, 2026-10, 2026-11; coin-days 7575, calendar dates 166

### 1. Result and noise

| cell | fills (coin-days with a fill) | net / fill, % of the limit [90 %, coin-day] | [90 %, calendar date] | $ per 1 000 $ limit, tiny size | wins n × net | small n × net | big losses n × net | worst fill | months > 0 (net) | last three months: net / fill [90 %] (fills) | the bar: 2.5 × SE |
|---|---|---|---|---|---|---|---|---|---|---|---|
| D · buy under, level >= 4 % from the centre, any state | 4368 (1840) | +0.454 % [-0.599, +1.383] | [-0.810, +1.640] | +4.54 $ | 1614 × +6.45 % | 2072 × +0.35 % | 682 × -13.41 % | -52.1 % | 3 of 6 | -0.963 % [-2.659, +0.706] (2079) | +1.506 % |
| S · buy under 8 d, range >= 30 % 60 s before the fill | 739 (360) | -0.382 % [-1.821, +0.988] | [-1.876, +1.029] | -3.82 $ | 420 × +3.86 % | 180 × -0.48 % | 139 × -13.09 % | -52.1 % | 3 of 6 | -1.860 % [-3.832, -0.046] (398) | +2.135 % |
| W · buy under 8 d, range >= 10 % at the fill | 9185 (3296) | -0.052 % [-0.394, +0.232] | [-0.421, +0.298] | -0.52 $ | 4770 × +2.33 % | 2809 × -0.13 % | 1606 × -7.01 % | -52.1 % | 3 of 6 | -0.544 % [-1.158, +0.000] (4510) | +0.475 % |
| sell over, level >= 4 % from the centre (the opposite row, a description) | 2385 (966) | +0.464 % [-0.791, +1.439] | [-1.037, +1.644] | +4.64 $ | 1124 × +5.50 % | 923 × +0.06 % | 338 × -15.18 % | -126.6 % | 5 of 6 | -1.391 % [-4.170, +0.779] (995) | +1.694 % |

### 2. Money at a size and beside (latency, fees)

| cell | A at 500 $ per fill [90 %] | B at 500 $ per fill [90 %] | A at 1 000 $ | B at 1 000 $ [90 %] | A / B at 100 $ | per 1 000 $ of the limit: A / B at 500 $ | B at 500 $ months > 0 | B at 1 000 $ months > 0 | net / fill at L 2 ms / L 230 ms | fees 2 / 5.5 (VIP 0) net / fill |
|---|---|---|---|---|---|---|---|---|---|---|
| D · buy under, level >= 4 % from the centre, any state | +2.07 [-1.35, +5.26] $ | -0.29 [-3.78, +2.88] $ | +4.20 [-1.49, +9.61] $ | -1.60 [-7.31, +3.65] $ | +0.39 / +0.15 $ | +4.14 / -0.58 $ | 2 of 6 | 2 of 6 | +1.093 % / -0.062 % | +0.454 % |
| S · buy under 8 d, range >= 30 % 60 s before the fill | -2.55 [-7.79, +2.31] $ | -4.11 [-9.21, +0.59] $ | -4.87 [-14.00, +3.66] $ | -8.62 [-17.50, -0.43] $ | -0.48 / -0.59 $ | -5.10 / -8.21 $ | 2 of 6 | 1 of 6 | -0.111 % / -0.483 % | -0.382 % |
| W · buy under 8 d, range >= 10 % at the fill | -0.10 [-1.30, +0.92] $ | -1.21 [-2.41, -0.19] $ | -0.07 [-2.08, +1.66] $ | -2.93 [-4.94, -1.22] $ | -0.05 / -0.14 $ | -0.21 / -2.41 $ | 1 of 6 | 1 of 6 | +0.123 % / -0.229 % | -0.052 % |
| sell over, level >= 4 % from the centre (the opposite row, a description) | +2.28 [-1.65, +5.54] $ | +0.26 [-3.53, +3.40] $ | +4.05 [-2.63, +9.73] $ | -1.21 [-7.57, +4.15] $ | +0.44 / +0.28 $ | +4.56 / +0.52 $ | 4 of 6 | 3 of 6 | +0.494 % / +0.339 % | +0.464 % |

### 3. Concentration and twins

| cell | sum, % of one limit | best coin-day share | best month share | best 5 coin-days share | top-10 fills share | net / fill without the best 5 coin-days | fills per coin-day of the set | twin: in-state / same-depth / time-shift net per fill (on the fills with the twin) · real − twin |
|---|---|---|---|---|---|---|---|---|
| D · buy under, level >= 4 % from the centre, any state | +1982.5 | 53% | 171% | 111% | 12% | -0.055 % | 0.577 | same-depth -0.162 % (4368) · real − twin +0.616 % · in-state -0.305 % (4321) · real − twin +0.730 % · time-shift -0.623 % (4368) · real − twin +1.077 % |
| S · buy under 8 d, range >= 30 % 60 s before the fill | -282.0 | n/a | n/a | n/a | n/a | -1.015 % | 0.098 | in-state -0.257 % (739) · real − twin -0.125 % · same-depth -0.304 % (739) · real − twin -0.077 % · time-shift -0.175 % (739) · real − twin -0.207 % |
| W · buy under 8 d, range >= 10 % at the fill | -482.1 | n/a | n/a | n/a | n/a | -0.138 % | 1.213 | in-state -0.206 % (9185) · real − twin +0.153 % · same-depth -0.082 % (9155) · real − twin +0.029 % · time-shift -0.170 % (9185) · real − twin +0.118 % |
| sell over, level >= 4 % from the centre (the opposite row, a description) | +1106.8 | 37% | 155% | 96% | 15% | +0.019 % | 0.315 | time-shift +0.082 % (2385) · real − twin +0.382 % |

### 4. By name: the best and the worst 5 coin-days of each cut (twin = the time-shift twin's sum on the same fills), best dates and coins

- D · buy under, level >= 4 % from the centre, any state: 4368 fills, sum +1982.5 % of one limit, 1840 coin-days, 166 dates, 364 coins
  - best 5 coin-days: HFTUSDT 2026-08-07 (88 fills, +1042.1 %, share 53%, twin -192.4 %, in-state h 8.8); MITOUSDT 2026-10-23 (86 fills, +582.7 %, share 29%, twin -219.1 %, in-state h 1.3); ONEUSDT 2026-09-23 (40 fills, +244.2 %, share 12%, twin +42.9 %, in-state h 4.5); TRIAUSDT 2026-08-22 (27 fills, +198.6 %, share 10%, twin +1.4 %, in-state h 1.3); SCRTUSDT 2026-08-22 (15 fills, +142.6 %, share 7%, twin -8.5 %, in-state h 1.6)
  - worst 5 coin-days: UAIUSDT 2026-11-07 (39 fills, -204.7 %, share -10%, twin -28.1 %, in-state h 2.4); BULLAUSDT 2026-10-27 (29 fills, -262.6 %, share -13%, twin +26.5 %, in-state h 15.9); BRUSDT 2026-09-03 (60 fills, -267.8 %, share -14%, twin -26.4 %, in-state h 2.2); UAIUSDT 2026-09-21 (90 fills, -1390.7 %, share -70%, twin +18.7 %, in-state h 5.2); 1000000BOBUSDT 2026-10-05 (151 fills, -1632.5 %, share -82%, twin -1911.3 %, in-state h 5.8)
  - best 5 dates (232% of the sum): 2026-08-22 +2293.8, 2026-08-07 +1092.8, 2026-10-23 +583.1, 2026-09-23 +412.1, 2026-10-07 +217.2; best 5 coins (115%): HFTUSDT +1044.7, MITOUSDT +615.0, ONEUSDT +218.2, TRIAUSDT +205.2, ESPORTSUSDT +202.6
- S · buy under 8 d, range >= 30 % 60 s before the fill: 739 fills, sum -282.0 % of one limit, 360 coin-days, 139 dates, 156 coins
  - best 5 coin-days: HFTUSDT 2026-08-07 (17 fills, +337.8 %, share n/a, twin -72.0 %, in-state h 8.8); QUSDT 2026-09-27 (8 fills, +26.9 %, share n/a, twin +4.7 %, in-state h 10.2); PUMPBTCUSDT 2026-10-05 (2 fills, +24.8 %, share n/a, twin +12.2 %, in-state h 8.9); BULLAUSDT 2026-09-05 (6 fills, +21.0 %, share n/a, twin +21.0 %, in-state h 16.0); BTWUSDT 2026-06-04 (4 fills, +20.3 %, share n/a, twin -1.2 %, in-state h 8.8)
  - worst 5 coin-days: UAIUSDT 2026-11-03 (8 fills, -108.7 %, share n/a, twin +7.2 %, in-state h 3.9); STBLUSDT 2026-10-16 (14 fills, -108.7 %, share n/a, twin -13.0 %, in-state h 3.3); BULLAUSDT 2026-10-27 (17 fills, -122.5 %, share n/a, twin +5.6 %, in-state h 15.9); AGTUSDT 2026-10-03 (9 fills, -123.3 %, share n/a, twin -3.0 %, in-state h 1.3); UAIUSDT 2026-09-21 (26 fills, -469.3 %, share n/a, twin -8.8 %, in-state h 5.2)
  - best 5 dates (n/a of the sum): 2026-08-07 +337.8, 2026-08-22 +79.9, 2026-06-04 +38.5, 2026-10-05 +34.0, 2026-09-27 +26.9; best 5 coins (n/a): HFTUSDT +337.8, QUSDT +61.3, BTWUSDT +56.8, ESPORTSUSDT +41.8, PUMPBTCUSDT +24.2
- W · buy under 8 d, range >= 10 % at the fill: 9185 fills, sum -482.1 % of one limit, 3296 coin-days, 166 dates, 443 coins
  - best 5 coin-days: HFTUSDT 2026-08-07 (17 fills, +337.8 %, share n/a, twin -72.0 %, in-state h 8.8); TRIAUSDT 2026-08-22 (31 fills, +163.6 %, share n/a, twin +0.7 %, in-state h 1.3); MITOUSDT 2026-10-23 (9 fills, +138.5 %, share n/a, twin -23.1 %, in-state h 1.3); NFPUSDT 2026-07-02 (21 fills, +72.9 %, share n/a, twin +16.3 %, in-state h 9.5); ZESTUSDT 2026-08-22 (19 fills, +60.0 %, share n/a, twin -0.8 %, in-state h 1.0)
  - worst 5 coin-days: AGTUSDT 2026-11-03 (34 fills, -182.2 %, share n/a, twin -219.9 %, in-state h 13.0); UAIUSDT 2026-11-03 (16 fills, -204.2 %, share n/a, twin +17.3 %, in-state h 3.9); BRUSDT 2026-09-03 (62 fills, -397.7 %, share n/a, twin -28.8 %, in-state h 2.2); 1000000BOBUSDT 2026-10-05 (86 fills, -1066.8 %, share n/a, twin -1083.5 %, in-state h 5.8); UAIUSDT 2026-09-21 (75 fills, -1114.5 %, share n/a, twin +106.7 %, in-state h 5.2)
  - best 5 dates (n/a of the sum): 2026-08-22 +1122.8, 2026-08-07 +357.0, 2026-10-23 +146.2, 2026-06-17 +92.6, 2026-09-23 +86.8; best 5 coins (n/a): HFTUSDT +351.6, TRIAUSDT +161.3, MITOUSDT +158.6, ESPORTSUSDT +114.3, 龙虾USDT +110.8
- sell over, level >= 4 % from the centre (the opposite row, a description): 2385 fills, sum +1106.8 % of one limit, 966 coin-days, 164 dates, 245 coins
  - best 5 coin-days: 1000000BOBUSDT 2026-10-05 (74 fills, +409.0 %, share 37%, twin +169.0 %, in-state h 5.8); TRIAUSDT 2026-08-22 (40 fills, +235.7 %, share 21%, twin -7.9 %, in-state h 1.3); COAIUSDT 2026-08-22 (26 fills, +209.3 %, share 19%, twin +7.9 %, in-state h 1.1); 龙虾USDT 2026-08-22 (21 fills, +108.1 %, share 10%, twin -21.9 %, in-state h 1.1); EVAAUSDT 2026-07-11 (24 fills, +102.6 %, share 9%, twin +95.7 %, in-state h 7.5)
  - worst 5 coin-days: AGTUSDT 2026-09-22 (14 fills, -102.1 %, share -9%, twin -6.8 %, in-state h 7.9); MAGMAUSDT 2026-10-22 (12 fills, -127.1 %, share -11%, twin -4.0 %, in-state h 7.1); AGTUSDT 2026-11-03 (11 fills, -130.8 %, share -12%, twin +0.4 %, in-state h 13.0); PUMPBTCUSDT 2026-10-05 (10 fills, -309.6 %, share -28%, twin -28.6 %, in-state h 8.9); UAIUSDT 2026-11-06 (61 fills, -1497.7 %, share -135%, twin +32.8 %, in-state h 15.5)
  - best 5 dates (166% of the sum): 2026-08-22 +1414.4, 2026-07-11 +127.4, 2026-10-05 +123.4, 2026-07-02 +92.3, 2026-10-23 +83.2; best 5 coins (110%): 1000000BOBUSDT +421.7, TRIAUSDT +235.7, COAIUSDT +221.7, 龙虾USDT +172.0, EVAAUSDT +163.7

### 5. By month: net sum in % of one limit (fills); B at 500 $ sum in $ in brackets

| cell | 2026-06 | 2026-07 | 2026-08 | 2026-09 | 2026-10 | 2026-11 |
|---|---|---|---|---|---|---|
| D · buy under, level >= 4 % from the centre, any state | +522.2 (726; +1373 $) | +75.8 (562; -598 $) | +3387.1 (1001; +9324 $) | -718.9 (869; -3921 $) | -1110.9 (931; -6560 $) | -172.8 (279; -875 $) |
| S · buy under 8 d, range >= 30 % 60 s before the fill | +38.3 (91; -22 $) | +35.4 (95; +38 $) | +384.7 (155; +507 $) | -360.7 (175; -1558 $) | -243.3 (166; -1246 $) | -136.4 (57; -753 $) |
| W · buy under 8 d, range >= 10 % at the fill | +411.0 (1710; -232 $) | +114.6 (1181; -853 $) | +1445.6 (1784; +2453 $) | -952.3 (2120; -4436 $) | -1126.7 (1721; -5734 $) | -374.3 (669; -2278 $) |
| sell over, level >= 4 % from the centre (the opposite row, a description) | +214.9 (407; +348 $) | +564.3 (368; +1909 $) | +1711.7 (615; +3705 $) | +34.8 (309; -220 $) | +258.8 (485; +113 $) | -1677.7 (201; -5230 $) |

### 6. Buy under, all rungs: the level's distance from the centre (% of price, known before the fill) × the range 60 s before the fill — net / fill % (fills); a description

| level from the centre | range < 3 % | 3–10 % | 10–30 % | ≥ 30 % | all four | months > 0 | best coin-day share | B at 500 $ per fill |
|---|---|---|---|---|---|---|---|---|
| 0–1 % | -0.103 (230253) | -0.095 (156364) | -0.050 (16903) | +0.207 (628) | -0.097 (404148) | 0 of 6 | nan% | -0.83 $ |
| 1–2 % | -0.269 (7088) | -0.106 (35283) | -0.091 (17235) | -0.043 (1118) | -0.120 (60724) | 0 of 6 | nan% | -1.29 $ |
| 2–4 % | -0.062 (1011) | -0.087 (7900) | -0.253 (7415) | -0.463 (1360) | -0.184 (17686) | 2 of 6 | nan% | -1.65 $ |
| 4–8 % | +2.753 (96) | +1.149 (1316) | -0.669 (1670) | -1.184 (614) | -0.019 (3696) | 3 of 6 | nan% | -1.70 $ |
| 8–∞ % | +10.376 (3) | +7.456 (158) | +1.026 (271) | +2.428 (220) | +3.100 (652) | 3 of 6 | 50% | +7.52 $ |
| 4–∞ % | +2.984 (99) | +1.825 (1474) | -0.433 (1941) | -0.231 (834) | +0.449 (4348) | 3 of 6 | 53% | -0.32 $ |

### 7. The mode rows of the pre-registration (descriptions): levels 2–4 % gated by range >= 30 % 60 s before · by the coin's own last-10 key >= 0.5 · levels < 2 % (skip) · levels 2–4 % ungated

| row | fills (coin-days) | net / fill % | months > 0 | best coin-day share | B at 500 $ per fill | last three months |
|---|---|---|---|---|---|---|
| level 2–4 %, range >= 30 % 60 s before | 1360 (496) | -0.463 | 3 of 6 | nan% | -3.39 $ | -1.083 (682) |
| level 2–4 %, last-10 key >= 0.5 | 5394 (1922) | -0.080 | 3 of 6 | nan% | -1.52 $ | -0.395 (2364) |
| level 2–4 %, ungated | 17761 (4807) | -0.181 | 2 of 6 | nan% | -1.64 $ | -0.442 (7922) |
| level < 2 % (skip) | 466418 (7574) | -0.100 | 0 of 6 | nan% | -0.89 $ | -0.116 (193224) |

### 9. Positions open at the fill and at once (a description; a position is open from its fill to its L 4 ms exit print; $ = positions × the limit)

| cell | fills | fills with >= 1 other position of the cell open on the coin-day | >= 3 others | mean others open | largest number open at once on one coin-day | largest number open at once over the set (UTC instant) | its sum at a 500 $ limit | at 1 000 $ |
|---|---|---|---|---|---|---|---|---|
| D · buy under, level >= 4 % from the centre, any state | 4368 | 21.9% | 13.0% | 4.052 | 106 (1000000BOBUSDT 2026-10-05) | 148 (2026-08-22 05:12:11) | 74,000 $ | 148,000 $ |
| S · buy under 8 d, range >= 30 % 60 s before the fill | 739 | 13.0% | 8.3% | 0.792 | 23 (UAIUSDT 2026-09-21) | 23 (2026-09-21 16:56:05) | 11,500 $ | 23,000 $ |
| W · buy under 8 d, range >= 10 % at the fill | 9185 | 8.2% | 5.1% | 0.928 | 60 (BRUSDT 2026-09-03) | 61 (2026-09-03 15:19:09) | 30,500 $ | 61,000 $ |
| sell over, level >= 4 % from the centre (the opposite row, a description) | 2385 | 17.5% | 9.6% | 1.349 | 34 (UAIUSDT 2026-11-06) | 41 (2026-08-22 05:19:41) | 20,500 $ | 41,000 $ |

## set b (pass 4b) — 2000 in-state coin-days, 2025-12-12 … 2026-05-31 (the time axis)

months in the set: 2025-12, 2026-01, 2026-02, 2026-03, 2026-04, 2026-05; coin-days 2000, calendar dates 171

### 1. Result and noise

| cell | fills (coin-days with a fill) | net / fill, % of the limit [90 %, coin-day] | [90 %, calendar date] | $ per 1 000 $ limit, tiny size | wins n × net | small n × net | big losses n × net | worst fill | months > 0 (net) | last three months: net / fill [90 %] (fills) | the bar: 2.5 × SE |
|---|---|---|---|---|---|---|---|---|---|---|---|
| D · buy under, level >= 4 % from the centre, any state | 764 (361) | +0.539 % [+0.084, +0.977] | [+0.072, +1.003] | +5.39 $ | 272 × +5.22 % | 407 × +0.19 % | 85 × -12.76 % | -61.4 % | 5 of 6 | +0.471 % [-0.163, +1.091] (483) | +0.679 % |
| S · buy under 8 d, range >= 30 % 60 s before the fill | 112 (65) | -0.043 % [-1.141, +0.923] | [-1.070, +0.899] | -0.43 $ | 60 × +3.33 % | 36 × -0.13 % | 16 × -12.50 % | -39.9 % | 3 of 6 | +0.224 % [-1.219, +1.580] (63) | +1.569 % |
| W · buy under 8 d, range >= 10 % at the fill | 1898 (735) | +0.237 % [+0.087, +0.380] | [+0.079, +0.383] | +2.37 $ | 979 × +2.14 % | 621 × -0.06 % | 298 × -5.40 % | -58.3 % | 4 of 6 | +0.325 % [+0.126, +0.529] (1125) | +0.223 % |
| sell over, level >= 4 % from the centre (the opposite row, a description) | 508 (237) | +1.038 % [+0.581, +1.468] | [+0.601, +1.442] | +10.38 $ | 211 × +5.38 % | 240 × +0.16 % | 57 × -11.37 % | -38.2 % | 6 of 6 | +0.921 % [+0.267, +1.536] (294) | +0.674 % |

### 2. Money at a size and beside (latency, fees)

| cell | A at 500 $ per fill [90 %] | B at 500 $ per fill [90 %] | A at 1 000 $ | B at 1 000 $ [90 %] | A / B at 100 $ | per 1 000 $ of the limit: A / B at 500 $ | B at 500 $ months > 0 | B at 1 000 $ months > 0 | net / fill at L 2 ms / L 230 ms | fees 2 / 5.5 (VIP 0) net / fill |
|---|---|---|---|---|---|---|---|---|---|---|
| D · buy under, level >= 4 % from the centre, any state | +2.43 [+0.31, +4.51] $ | +1.05 [-1.04, +3.14] $ | +4.37 [+0.20, +8.41] $ | +0.70 [-3.42, +4.73] $ | +0.54 / +0.43 $ | +4.85 / +2.10 $ | 4 of 6 | 3 of 6 | +0.539 % / +0.539 % | +0.539 % |
| S · buy under 8 d, range >= 30 % 60 s before the fill | -0.04 [-5.22, +4.52] $ | -1.42 [-6.55, +3.11] $ | +0.36 [-9.68, +9.28] $ | -3.71 [-13.49, +5.05] $ | +0.01 / -0.08 $ | -0.07 / -2.85 $ | 3 of 6 | 4 of 6 | -0.043 % / -0.043 % | -0.043 % |
| W · buy under 8 d, range >= 10 % at the fill | +1.12 [+0.40, +1.81] $ | +0.08 [-0.63, +0.78] $ | +2.06 [+0.69, +3.37] $ | -0.74 [-2.10, +0.57] $ | +0.25 / +0.17 $ | +2.24 / +0.17 $ | 3 of 6 | 3 of 6 | +0.238 % / +0.234 % | +0.237 % |
| sell over, level >= 4 % from the centre (the opposite row, a description) | +4.28 [+2.26, +6.25] $ | +3.02 [+1.05, +4.95] $ | +8.09 [+4.21, +11.89] $ | +4.36 [+0.73, +7.91] $ | +0.97 / +0.87 $ | +8.57 / +6.05 $ | 5 of 6 | 5 of 6 | +1.061 % / +1.028 % | +1.038 % |

### 3. Concentration and twins

| cell | sum, % of one limit | best coin-day share | best month share | best 5 coin-days share | top-10 fills share | net / fill without the best 5 coin-days | fills per coin-day of the set | twin: in-state / same-depth / time-shift net per fill (on the fills with the twin) · real − twin |
|---|---|---|---|---|---|---|---|---|
| D · buy under, level >= 4 % from the centre, any state | +411.7 | 18% | 43% | 42% | 23% | +0.329 % | 0.382 | same-depth -0.388 % (764) · real − twin +0.927 % · in-state -0.649 % (755) · real − twin +1.138 % · time-shift -0.247 % (764) · real − twin +0.786 % |
| S · buy under 8 d, range >= 30 % 60 s before the fill | -4.8 | n/a | n/a | n/a | n/a | -0.554 % | 0.056 | in-state -1.081 % (112) · real − twin +1.038 % · same-depth +0.028 % (112) · real − twin -0.070 % · time-shift -0.704 % (112) · real − twin +0.661 % |
| W · buy under 8 d, range >= 10 % at the fill | +449.8 | 16% | 57% | 37% | 17% | +0.153 % | 0.949 | in-state -0.284 % (1898) · real − twin +0.521 % · same-depth -0.226 % (1891) · real − twin +0.464 % · time-shift -0.100 % (1898) · real − twin +0.337 % |
| sell over, level >= 4 % from the centre (the opposite row, a description) | +527.3 | 7% | 23% | 31% | 23% | +0.814 % | 0.254 | time-shift -0.187 % (508) · real − twin +1.225 % |

### 4. By name: the best and the worst 5 coin-days of each cut (twin = the time-shift twin's sum on the same fills), best dates and coins

- D · buy under, level >= 4 % from the centre, any state: 764 fills, sum +411.7 % of one limit, 361 coin-days, 143 dates, 165 coins
  - best 5 coin-days: COLLECTUSDT 2026-03-11 (12 fills, +73.1 %, share 18%, twin -16.9 %, in-state h 4.6); ZKPUSDT 2026-02-01 (6 fills, +31.8 %, share 8%, twin +5.2 %, in-state h 6.9); FIGHTUSDT 2026-05-23 (5 fills, +28.6 %, share 7%, twin +4.0 %, in-state h 0.0); AIOTUSDT 2026-04-12 (10 fills, +20.6 %, share 5%, twin +17.7 %, in-state h 15.9); BULLAUSDT 2026-04-10 (10 fills, +20.4 %, share 5%, twin -11.2 %, in-state h 15.8)
  - worst 5 coin-days: LIGHTUSDT 2025-12-21 (10 fills, -37.0 %, share -9%, twin -57.0 %, in-state h 9.4); TRADOORUSDT 2026-04-24 (11 fills, -39.2 %, share -10%, twin +7.3 %, in-state h 6.6); BSBUSDT 2026-04-20 (3 fills, -45.4 %, share -11%, twin -8.4 %, in-state h 3.9); ARIAUSDT 2026-04-14 (14 fills, -54.1 %, share -13%, twin -61.8 %, in-state h 15.1); ESPORTSUSDT 2026-05-25 (8 fills, -103.8 %, share -25%, twin -0.0 %, in-state h 7.6)
  - best 5 dates (69% of the sum): 2026-03-11 +84.6, 2026-01-31 +77.8, 2026-04-12 +50.6, 2026-04-09 +36.1, 2026-04-18 +33.8; best 5 coins (65%): BULLAUSDT +82.4, COLLECTUSDT +78.8, ZKPUSDT +36.7, AIAUSDT +36.3, AIOTUSDT +33.7
- S · buy under 8 d, range >= 30 % 60 s before the fill: 112 fills, sum -4.8 % of one limit, 65 coin-days, 48 dates, 45 coins
  - best 5 coin-days: BULLAUSDT 2026-01-25 (5 fills, +13.1 %, share n/a, twin +6.1 %, in-state h 3.7); BULLAUSDT 2026-02-03 (2 fills, +10.5 %, share n/a, twin +3.3 %, in-state h 15.4); RAVEUSDT 2026-04-09 (1 fills, +9.3 %, share n/a, twin +1.5 %, in-state h 6.3); LIGHTUSDT 2025-12-31 (8 fills, +8.1 %, share n/a, twin +10.3 %, in-state h 12.3); MYXUSDT 2026-02-20 (1 fills, +6.8 %, share n/a, twin +0.7 %, in-state h 13.3)
  - worst 5 coin-days: FHEUSDT 2025-12-20 (1 fills, -13.8 %, share n/a, twin -1.0 %, in-state h 11.7); BLUAIUSDT 2026-02-17 (1 fills, -16.0 %, share n/a, twin -0.1 %, in-state h 2.6); BSBUSDT 2026-04-20 (1 fills, -16.4 %, share n/a, twin -3.9 %, in-state h 3.9); ARCUSDT 2026-02-25 (2 fills, -19.4 %, share n/a, twin -8.1 %, in-state h 11.8); ARIAUSDT 2026-04-14 (4 fills, -41.1 %, share n/a, twin -23.1 %, in-state h 15.1)
  - best 5 dates (n/a of the sum): 2026-04-09 +19.5, 2026-04-16 +15.7, 2026-01-25 +13.1, 2026-02-03 +10.5, 2026-04-05 +8.2; best 5 coins (n/a): BULLAUSDT +15.1, RAVEUSDT +12.6, AIOTUSDT +11.1, LIGHTUSDT +10.3, PLAYUSDT +7.5
- W · buy under 8 d, range >= 10 % at the fill: 1898 fills, sum +449.8 % of one limit, 735 coin-days, 167 dates, 244 coins
  - best 5 coin-days: COLLECTUSDT 2026-03-11 (15 fills, +73.9 %, share 16%, twin -22.4 %, in-state h 4.6); TAKEUSDT 2026-02-12 (10 fills, +26.6 %, share 6%, twin +0.1 %, in-state h 14.4); QUSDT 2026-04-22 (8 fills, +24.4 %, share 5%, twin -3.4 %, in-state h 4.6); BULLAUSDT 2026-01-25 (10 fills, +21.1 %, share 5%, twin +6.9 %, in-state h 3.7); BRUSDT 2026-03-25 (10 fills, +20.7 %, share 5%, twin +9.5 %, in-state h 10.9)
  - worst 5 coin-days: AVAAIUSDT 2025-12-18 (1 fills, -25.9 %, share -6%, twin -0.1 %, in-state h 3.2); BULLAUSDT 2026-02-24 (33 fills, -27.6 %, share -6%, twin -21.8 %, in-state h 17.9); FHEUSDT 2025-12-20 (6 fills, -39.3 %, share -9%, twin -9.3 %, in-state h 11.7); ARIAUSDT 2026-04-14 (9 fills, -40.3 %, share -9%, twin -28.6 %, in-state h 15.1); ESPORTSUSDT 2026-05-25 (7 fills, -59.0 %, share -13%, twin -4.3 %, in-state h 7.6)
  - best 5 dates (55% of the sum): 2026-03-11 +92.4, 2026-04-08 +47.2, 2026-04-12 +43.3, 2026-04-22 +34.0, 2026-04-18 +31.7; best 5 coins (45%): COLLECTUSDT +55.1, AIOTUSDT +40.7, LIGHTUSDT +39.9, RAVEUSDT +33.3, RIVERUSDT +32.7
- sell over, level >= 4 % from the centre (the opposite row, a description): 508 fills, sum +527.3 % of one limit, 237 coin-days, 123 dates, 124 coins
  - best 5 coin-days: ARIAUSDT 2026-04-14 (9 fills, +37.1 %, share 7%, twin +39.1 %, in-state h 15.1); FIGHTUSDT 2026-05-23 (7 fills, +35.8 %, share 7%, twin -6.7 %, in-state h 0.0); TRADOORUSDT 2026-04-11 (7 fills, +32.6 %, share 6%, twin +6.1 %, in-state h 12.5); SIRENUSDT 2026-03-22 (22 fills, +29.5 %, share 6%, twin -74.1 %, in-state h 15.8); BRUSDT 2026-03-22 (15 fills, +27.8 %, share 5%, twin +9.6 %, in-state h 13.0)
  - worst 5 coin-days: RAVEUSDT 2026-04-09 (9 fills, -20.1 %, share -4%, twin -16.8 %, in-state h 6.3); GTCUSDT 2026-03-12 (2 fills, -21.3 %, share -4%, twin -4.2 %, in-state h 2.2); LIGHTUSDT 2025-12-31 (11 fills, -27.1 %, share -5%, twin -7.3 %, in-state h 12.3); AIOTUSDT 2026-05-28 (2 fills, -28.7 %, share -5%, twin +0.5 %, in-state h 2.2); LABUSDT 2026-04-25 (3 fills, -32.7 %, share -6%, twin -5.1 %, in-state h 5.0)
  - best 5 dates (45% of the sum): 2026-04-14 +64.6, 2026-03-22 +57.3, 2026-05-02 +43.5, 2026-05-23 +37.7, 2026-04-11 +32.6; best 5 coins (44%): BULLAUSDT +67.6, TRADOORUSDT +55.1, ARIAUSDT +41.0, FIGHTUSDT +35.8, BRUSDT +31.8

### 5. By month: net sum in % of one limit (fills); B at 500 $ sum in $ in brackets

| cell | 2025-12 | 2026-01 | 2026-02 | 2026-03 | 2026-04 | 2026-05 |
|---|---|---|---|---|---|---|
| D · buy under, level >= 4 % from the centre, any state | -48.4 (87; -262 $) | +146.9 (88; +568 $) | +85.8 (106; +223 $) | +34.1 (101; +17 $) | +176.6 (253; +447 $) | +16.7 (129; -191 $) |
| S · buy under 8 d, range >= 30 % 60 s before the fill | -3.0 (20; -2 $) | +17.8 (13; +82 $) | -33.7 (16; -134 $) | +10.8 (13; +23 $) | -1.5 (37; -147 $) | +4.8 (13; +19 $) |
| W · buy under 8 d, range >= 10 % at the fill | -52.0 (251; -294 $) | +133.4 (258; +383 $) | +2.4 (264; -245 $) | +128.7 (303; +235 $) | +255.5 (522; +432 $) | -18.3 (300; -352 $) |
| sell over, level >= 4 % from the centre (the opposite row, a description) | +50.4 (46; +186 $) | +82.6 (94; +298 $) | +123.5 (74; +461 $) | +118.0 (90; +411 $) | +46.3 (129; -66 $) | +106.3 (75; +246 $) |

### 6. Buy under, all rungs: the level's distance from the centre (% of price, known before the fill) × the range 60 s before the fill — net / fill % (fills); a description

| level from the centre | range < 3 % | 3–10 % | 10–30 % | ≥ 30 % | all four | months > 0 | best coin-day share | B at 500 $ per fill |
|---|---|---|---|---|---|---|---|---|
| 0–1 % | -0.068 (55650) | -0.059 (39139) | -0.066 (3683) | +0.273 (62) | -0.064 (98534) | 0 of 6 | nan% | -0.68 $ |
| 1–2 % | -0.030 (1479) | +0.024 (8404) | -0.019 (4215) | +0.239 (233) | +0.009 (14331) | 3 of 6 | 30% | -0.76 $ |
| 2–4 % | +0.074 (172) | +0.296 (1674) | +0.227 (1736) | -0.117 (276) | +0.226 (3858) | 5 of 6 | 6% | -0.06 $ |
| 4–8 % | +1.581 (14) | +0.765 (209) | +0.782 (339) | +0.057 (142) | +0.647 (704) | 5 of 6 | 16% | +1.54 $ |
| 8–∞ % | — | +3.568 (9) | -4.474 (20) | +0.444 (31) | -0.727 (60) | 4 of 6 | nan% | -4.67 $ |
| 4–∞ % | +1.581 (14) | +0.880 (218) | +0.489 (359) | +0.126 (173) | +0.539 (764) | 5 of 6 | 18% | +1.05 $ |

### 7. The mode rows of the pre-registration (descriptions): levels 2–4 % gated by range >= 30 % 60 s before · by the coin's own last-10 key >= 0.5 · levels < 2 % (skip) · levels 2–4 % ungated

| row | fills (coin-days) | net / fill % | months > 0 | best coin-day share | B at 500 $ per fill | last three months |
|---|---|---|---|---|---|---|
| level 2–4 %, range >= 30 % 60 s before | 276 (120) | -0.117 | 4 of 6 | nan% | -2.18 $ | -0.063 (166) |
| level 2–4 %, last-10 key >= 0.5 | 1251 (447) | +0.192 | 5 of 6 | 17% | -0.11 $ | +0.203 (804) |
| level 2–4 %, ungated | 3873 (1161) | +0.228 | 5 of 6 | 6% | -0.05 $ | +0.267 (2336) |
| level < 2 % (skip) | 113252 (1972) | -0.055 | 0 of 6 | nan% | -0.69 $ | -0.044 (62754) |

### 9. Positions open at the fill and at once (a description; a position is open from its fill to its L 4 ms exit print; $ = positions × the limit)

| cell | fills | fills with >= 1 other position of the cell open on the coin-day | >= 3 others | mean others open | largest number open at once on one coin-day | largest number open at once over the set (UTC instant) | its sum at a 500 $ limit | at 1 000 $ |
|---|---|---|---|---|---|---|---|---|
| D · buy under, level >= 4 % from the centre, any state | 764 | 7.9% | 1.7% | 0.194 | 12 (COLLECTUSDT 2026-03-11) | 12 (2026-01-31 17:12:29) | 6,000 $ | 12,000 $ |
| S · buy under 8 d, range >= 30 % 60 s before the fill | 112 | 0.9% | 0.0% | 0.009 | 2 (DRIFTUSDT 2026-04-16) | 2 (2026-04-14 16:16:44) | 1,000 $ | 2,000 $ |
| W · buy under 8 d, range >= 10 % at the fill | 1898 | 2.4% | 0.6% | 0.074 | 12 (COLLECTUSDT 2026-03-11) | 12 (2026-03-11 11:26:06) | 6,000 $ | 12,000 $ |
| sell over, level >= 4 % from the centre (the opposite row, a description) | 508 | 6.3% | 0.6% | 0.083 | 5 (FIGHTUSDT 2026-05-23) | 5 (2026-04-09 22:36:33) | 2,500 $ | 5,000 $ |

## control — 999 coin-days with no in-state minute, 2026-06-01 … 11-13

months in the set: 2026-06, 2026-07, 2026-08, 2026-09, 2026-10, 2026-11; coin-days 999, calendar dates 165

### 1. Result and noise

| cell | fills (coin-days with a fill) | net / fill, % of the limit [90 %, coin-day] | [90 %, calendar date] | $ per 1 000 $ limit, tiny size | wins n × net | small n × net | big losses n × net | worst fill | months > 0 (net) | last three months: net / fill [90 %] (fills) | the bar: 2.5 × SE |
|---|---|---|---|---|---|---|---|---|---|---|---|
| D · buy under, level >= 4 % from the centre, any state | 0 | | | | | | | | | | |
| S · buy under 8 d, range >= 30 % 60 s before the fill | 0 | | | | | | | | | | |
| W · buy under 8 d, range >= 10 % at the fill | 0 | | | | | | | | | | |
| sell over, level >= 4 % from the centre (the opposite row, a description) | 0 | | | | | | | | | | |

### 2. Money at a size and beside (latency, fees)

| cell | A at 500 $ per fill [90 %] | B at 500 $ per fill [90 %] | A at 1 000 $ | B at 1 000 $ [90 %] | A / B at 100 $ | per 1 000 $ of the limit: A / B at 500 $ | B at 500 $ months > 0 | B at 1 000 $ months > 0 | net / fill at L 2 ms / L 230 ms | fees 2 / 5.5 (VIP 0) net / fill |
|---|---|---|---|---|---|---|---|---|---|---|
| D · buy under, level >= 4 % from the centre, any state | 0 | | | | | | | | | |
| S · buy under 8 d, range >= 30 % 60 s before the fill | 0 | | | | | | | | | |
| W · buy under 8 d, range >= 10 % at the fill | 0 | | | | | | | | | |
| sell over, level >= 4 % from the centre (the opposite row, a description) | 0 | | | | | | | | | |

### 3. Concentration and twins

| cell | sum, % of one limit | best coin-day share | best month share | best 5 coin-days share | top-10 fills share | net / fill without the best 5 coin-days | fills per coin-day of the set | twin: in-state / same-depth / time-shift net per fill (on the fills with the twin) · real − twin |
|---|---|---|---|---|---|---|---|---|
| D · buy under, level >= 4 % from the centre, any state | 0 | | | | | | | |
| S · buy under 8 d, range >= 30 % 60 s before the fill | 0 | | | | | | | |
| W · buy under 8 d, range >= 10 % at the fill | 0 | | | | | | | |
| sell over, level >= 4 % from the centre (the opposite row, a description) | 0 | | | | | | | |

### 4. By name: the best and the worst 5 coin-days of each cut (twin = the time-shift twin's sum on the same fills), best dates and coins


### 5. By month: net sum in % of one limit (fills); B at 500 $ sum in $ in brackets

| cell | 2026-06 | 2026-07 | 2026-08 | 2026-09 | 2026-10 | 2026-11 |
|---|---|---|---|---|---|---|
| D · buy under, level >= 4 % from the centre, any state | +0.0 (0; +0 $) | +0.0 (0; +0 $) | +0.0 (0; +0 $) | +0.0 (0; +0 $) | +0.0 (0; +0 $) | +0.0 (0; +0 $) |
| S · buy under 8 d, range >= 30 % 60 s before the fill | +0.0 (0; +0 $) | +0.0 (0; +0 $) | +0.0 (0; +0 $) | +0.0 (0; +0 $) | +0.0 (0; +0 $) | +0.0 (0; +0 $) |
| W · buy under 8 d, range >= 10 % at the fill | +0.0 (0; +0 $) | +0.0 (0; +0 $) | +0.0 (0; +0 $) | +0.0 (0; +0 $) | +0.0 (0; +0 $) | +0.0 (0; +0 $) |
| sell over, level >= 4 % from the centre (the opposite row, a description) | +0.0 (0; +0 $) | +0.0 (0; +0 $) | +0.0 (0; +0 $) | +0.0 (0; +0 $) | +0.0 (0; +0 $) | +0.0 (0; +0 $) |

### 6. Buy under, all rungs: the level's distance from the centre (% of price, known before the fill) × the range 60 s before the fill — net / fill % (fills); a description

| level from the centre | range < 3 % | 3–10 % | 10–30 % | ≥ 30 % | all four | months > 0 | best coin-day share | B at 500 $ per fill |
|---|---|---|---|---|---|---|---|---|
| 0–1 % | -0.056 (35743) | -0.042 (3050) | — | — | -0.055 (38793) | 0 of 6 | nan% | -0.48 $ |
| 1–2 % | +0.287 (221) | +0.118 (200) | — | — | +0.207 (421) | 5 of 6 | 6% | +0.22 $ |
| 2–4 % | +0.259 (14) | +0.960 (23) | — | — | +0.695 (37) | 6 of 6 | 40% | +2.97 $ |

### 7. The mode rows of the pre-registration (descriptions): levels 2–4 % gated by range >= 30 % 60 s before · by the coin's own last-10 key >= 0.5 · levels < 2 % (skip) · levels 2–4 % ungated

| row | fills (coin-days) | net / fill % | months > 0 | best coin-day share | B at 500 $ per fill | last three months |
|---|---|---|---|---|---|---|
| level 2–4 %, last-10 key >= 0.5 | 2 (2) | +2.284 | 1 of 6 | 56% | +9.86 $ | +2.284 (2) |
| level 2–4 %, ungated | 37 (32) | +0.695 | 6 of 6 | 40% | +2.97 $ | +0.750 (19) |
| level < 2 % (skip) | 39349 (989) | -0.052 | 0 of 6 | nan% | -0.47 $ | -0.053 (17473) |

### 9. Positions open at the fill and at once (a description; a position is open from its fill to its L 4 ms exit print; $ = positions × the limit)

| cell | fills | fills with >= 1 other position of the cell open on the coin-day | >= 3 others | mean others open | largest number open at once on one coin-day | largest number open at once over the set (UTC instant) | its sum at a 500 $ limit | at 1 000 $ |
|---|---|---|---|---|---|---|---|---|

## 8. The written reading rule (header of `pass4.py`), decided by code on set a

| cell | (1) net > 0 and 90 % lower end > 0 | (2) line B at 500 $ > 0 in >= 4 of 6 months | (3) last three months > 0 | (4) real above its twin | twin of the rule | label by the rule |
|---|---|---|---|---|---|---|
| D · buy under, level >= 4 % from the centre, any state | False (+0.454 %, lower end -0.599 %) | False (2 of 6) | False (-0.963 %) | True | same-depth | positive, (3) or (4) fails -> virtual |
| S · buy under 8 d, range >= 30 % 60 s before the fill | False (-0.382 %, lower end -1.821 %) | False (2 of 6) | False (-1.860 %) | False | in-state | out at this definition (net <= 0) |
| W · buy under 8 d, range >= 10 % at the fill | False (-0.052 %, lower end -0.394 %) | False (1 of 6) | False (-0.544 %) | True | in-state | out at this definition (net <= 0) |

- Selector of P3: **none — P4 of the record (the «virtual» side of his sentence, on 2025-12 … 2026-05)**; W (thesis cell) holds: False.
