# TK-1125 pass 4: three fixed cells on never-opened coin-days (measured, seen data <= 2026-11-13, 14.11 – 13.12.2026 unopened; fees maker 1.4 / taker 3.5 bps a side)

Draw: seed 1128; facts {"in_state_coin_days_window_a_in_store": 8714, "opened_pass2_in_state": 139, "drawn_pass3_in_state": 1000, "set_a": 7575, "control_population": 77938, "set_b_population": 8580, "n_rows": 10575}; per month {"ctl": {"population": {"2026-06": 13667, "2026-07": 14893, "2026-08": 14232, "2026-09": 14240, "2026-10": 14633, "2026-11": 6273}, "drawn": {"2026-06": 175, "2026-07": 191, "2026-08": 183, "2026-09": 183, "2026-10": 188, "2026-11": 80}}, "b": {"population": {"2025-12": 807, "2026-01": 1833, "2026-02": 1697, "2026-04": 1755, "2026-05": 1297, "2026-03": 1191}, "drawn": {"2025-12": 188, "2026-01": 427, "2026-02": 396, "2026-04": 409, "2026-05": 302, "2026-03": 278}}}. Done 10574 of 10575 coin-days, wall 1745 s, fills 1276158, coin-days at the per-call event cap 0. Cells (trial counter 3, fixed before the run): D · S · W as in the header of `tools/p42/tk1125/pass4.py`; everything else is description. Money: % of the notional of one limit (0.01 % = 0.10 $ at a 1 000 $ limit), L 4 ms, line A: size = min(X, capA), the exit completes; line B: size = min(X, capA, capX) for wins, losses in full (модель: no queue, no impact, capacity = printed notional). Intervals: 90 % percentile bootstrap, 4 000 resamples, the unit named (coin-day = every coin-day of the set, fills or not). Twin = the same fill entered at a random print of the same coin-day (in-state twin: in an in-state bin; same-depth twin: where the fill's rung would put its level >= 4 % away).


## set a — 7575 never-opened in-state coin-days, 2026-06-01 … 11-13 (the one the rule reads)

months in the set: 2026-06, 2026-07, 2026-08, 2026-09, 2026-10, 2026-11; coin-days 7575, calendar dates 166

### 1. Result and noise

| cell | fills (coin-days with a fill) | net / fill, % of the limit [90 %, coin-day] | [90 %, calendar date] | $ per 1 000 $ limit, tiny size | wins n × net | small n × net | big losses n × net | worst fill | months > 0 (net) | last three months: net / fill [90 %] (fills) | the bar: 2.5 × SE |
|---|---|---|---|---|---|---|---|---|---|---|---|
| D · buy under, level >= 4 % from the centre, any state | 4368 (1840) | +0.475 % [-0.578, +1.404] | [-0.788, +1.661] | +4.75 $ | 1614 × +6.46 % | 2072 × +0.38 % | 682 × -13.39 % | -52.1 % | 3 of 6 | -0.942 % [-2.637, +0.727] (2079) | +1.506 % |
| S · buy under 8 d, range >= 30 % 60 s before the fill | 739 (360) | -0.363 % [-1.802, +1.006] | [-1.857, +1.047] | -3.63 $ | 420 × +3.88 % | 186 × -0.50 % | 133 × -13.57 % | -52.1 % | 3 of 6 | -1.842 % [-3.813, -0.028] (398) | +2.134 % |
| W · buy under 8 d, range >= 10 % at the fill | 9185 (3296) | -0.034 % [-0.375, +0.251] | [-0.402, +0.317] | -0.34 $ | 4770 × +2.35 % | 2828 × -0.12 % | 1587 × -7.04 % | -52.1 % | 3 of 6 | -0.525 % [-1.139, +0.019] (4510) | +0.475 % |
| sell over, level >= 4 % from the centre (the opposite row, a description) | 2385 (966) | +0.484 % [-0.771, +1.458] | [-1.017, +1.663] | +4.84 $ | 1124 × +5.51 % | 924 × +0.09 % | 337 × -15.18 % | -126.5 % | 5 of 6 | -1.371 % [-4.150, +0.798] (995) | +1.694 % |

### 2. Money at a size and beside (latency, fees)

| cell | A at 500 $ per fill [90 %] | B at 500 $ per fill [90 %] | A at 1 000 $ | B at 1 000 $ [90 %] | A / B at 100 $ | per 1 000 $ of the limit: A / B at 500 $ | B at 500 $ months > 0 | B at 1 000 $ months > 0 | net / fill at L 2 ms / L 230 ms | fees 2 / 5.5 (VIP 0) net / fill |
|---|---|---|---|---|---|---|---|---|---|---|
| D · buy under, level >= 4 % from the centre, any state | +2.16 [-1.26, +5.35] $ | -0.20 [-3.69, +2.97] $ | +4.38 [-1.31, +9.79] $ | -1.44 [-7.15, +3.81] $ | +0.41 / +0.17 $ | +4.32 / -0.40 $ | 2 of 6 | 2 of 6 | +1.113 % / -0.041 % | +0.454 % |
| S · buy under 8 d, range >= 30 % 60 s before the fill | -2.47 [-7.71, +2.39] $ | -4.03 [-9.14, +0.66] $ | -4.72 [-13.84, +3.81] $ | -8.48 [-17.36, -0.30] $ | -0.46 / -0.57 $ | -4.93 / -8.06 $ | 2 of 6 | 2 of 6 | -0.093 % / -0.465 % | -0.382 % |
| W · buy under 8 d, range >= 10 % at the fill | -0.02 [-1.22, +1.00] $ | -1.13 [-2.33, -0.11] $ | +0.09 [-1.92, +1.82] $ | -2.78 [-4.79, -1.07] $ | -0.03 / -0.13 $ | -0.03 / -2.25 $ | 1 of 6 | 1 of 6 | +0.142 % / -0.210 % | -0.052 % |
| sell over, level >= 4 % from the centre (the opposite row, a description) | +2.37 [-1.57, +5.63] $ | +0.34 [-3.45, +3.48] $ | +4.21 [-2.47, +9.89] $ | -1.06 [-7.42, +4.29] $ | +0.46 / +0.30 $ | +4.74 / +0.69 $ | 4 of 6 | 3 of 6 | +0.514 % / +0.360 % | +0.464 % |

### 3. Concentration and twins

| cell | sum, % of one limit | best coin-day share | best month share | best 5 coin-days share | top-10 fills share | net / fill without the best 5 coin-days | fills per coin-day of the set | twin: in-state / same-depth / time-shift net per fill (on the fills with the twin) · real − twin |
|---|---|---|---|---|---|---|---|---|
| D · buy under, level >= 4 % from the centre, any state | +2074.4 | 50% | 164% | 107% | 11% | -0.034 % | 0.577 | same-depth -0.139 % (4368) · real − twin +0.614 % · in-state -0.281 % (4321) · real − twin +0.727 % · time-shift -0.598 % (4368) · real − twin +1.073 % |
| S · buy under 8 d, range >= 30 % 60 s before the fill | -268.5 | n/a | n/a | n/a | n/a | -0.997 % | 0.098 | in-state -0.237 % (739) · real − twin -0.127 % · same-depth -0.285 % (739) · real − twin -0.079 % · time-shift -0.153 % (739) · real − twin -0.211 % |
| W · buy under 8 d, range >= 10 % at the fill | -308.8 | n/a | n/a | n/a | n/a | -0.119 % | 1.213 | in-state -0.186 % (9185) · real − twin +0.152 % · same-depth -0.063 % (9155) · real − twin +0.029 % · time-shift -0.148 % (9185) · real − twin +0.115 % |
| sell over, level >= 4 % from the centre (the opposite row, a description) | +1154.0 | 36% | 149% | 93% | 14% | +0.039 % | 0.315 | time-shift +0.106 % (2385) · real − twin +0.378 % |

### 4. By name: the best and the worst 5 coin-days of each cut (twin = the time-shift twin's sum on the same fills), best dates and coins

- D · buy under, level >= 4 % from the centre, any state: 4368 fills, sum +2074.4 % of one limit, 1840 coin-days, 166 dates, 364 coins
  - best 5 coin-days: HFTUSDT 2026-08-07 (88 fills, +1043.5 %, share 50%, twin -190.3 %, in-state h 8.8); MITOUSDT 2026-10-23 (86 fills, +583.8 %, share 28%, twin -216.8 %, in-state h 1.3); ONEUSDT 2026-09-23 (40 fills, +244.8 %, share 12%, twin +44.0 %, in-state h 4.5); TRIAUSDT 2026-08-22 (27 fills, +198.9 %, share 10%, twin +2.1 %, in-state h 1.3); SCRTUSDT 2026-08-22 (15 fills, +142.9 %, share 7%, twin -8.1 %, in-state h 1.6)
  - worst 5 coin-days: UAIUSDT 2026-11-07 (39 fills, -203.7 %, share -10%, twin -27.1 %, in-state h 2.4); BULLAUSDT 2026-10-27 (29 fills, -261.9 %, share -13%, twin +27.1 %, in-state h 15.9); BRUSDT 2026-09-03 (60 fills, -266.3 %, share -13%, twin -24.9 %, in-state h 2.2); UAIUSDT 2026-09-21 (90 fills, -1388.5 %, share -67%, twin +21.0 %, in-state h 5.2); 1000000BOBUSDT 2026-10-05 (151 fills, -1629.1 %, share -79%, twin -1907.4 %, in-state h 5.8)
  - best 5 dates (222% of the sum): 2026-08-22 +2299.2, 2026-08-07 +1094.6, 2026-10-23 +585.1, 2026-09-23 +414.1, 2026-10-07 +218.4; best 5 coins (111%): HFTUSDT +1046.1, MITOUSDT +616.2, ONEUSDT +219.2, ESPORTSUSDT +205.9, TRIAUSDT +205.7
- S · buy under 8 d, range >= 30 % 60 s before the fill: 739 fills, sum -268.5 % of one limit, 360 coin-days, 139 dates, 156 coins
  - best 5 coin-days: HFTUSDT 2026-08-07 (17 fills, +338.1 %, share n/a, twin -71.6 %, in-state h 8.8); QUSDT 2026-09-27 (8 fills, +27.0 %, share n/a, twin +4.9 %, in-state h 10.2); PUMPBTCUSDT 2026-10-05 (2 fills, +24.9 %, share n/a, twin +12.3 %, in-state h 8.9); BULLAUSDT 2026-09-05 (6 fills, +21.1 %, share n/a, twin +21.1 %, in-state h 16.0); BTWUSDT 2026-06-04 (4 fills, +20.4 %, share n/a, twin -1.1 %, in-state h 8.8)
  - worst 5 coin-days: STBLUSDT 2026-10-16 (14 fills, -108.4 %, share n/a, twin -12.6 %, in-state h 3.3); UAIUSDT 2026-11-03 (8 fills, -108.4 %, share n/a, twin +7.4 %, in-state h 3.9); BULLAUSDT 2026-10-27 (17 fills, -122.1 %, share n/a, twin +5.9 %, in-state h 15.9); AGTUSDT 2026-10-03 (9 fills, -123.0 %, share n/a, twin -2.7 %, in-state h 1.3); UAIUSDT 2026-09-21 (26 fills, -468.7 %, share n/a, twin -8.1 %, in-state h 5.2)
  - best 5 dates (n/a of the sum): 2026-08-07 +338.1, 2026-08-22 +80.8, 2026-06-04 +38.6, 2026-10-05 +34.1, 2026-09-27 +27.0; best 5 coins (n/a): HFTUSDT +338.1, QUSDT +61.8, BTWUSDT +57.1, ESPORTSUSDT +42.4, PUMPBTCUSDT +24.3
- W · buy under 8 d, range >= 10 % at the fill: 9185 fills, sum -308.8 % of one limit, 3296 coin-days, 166 dates, 443 coins
  - best 5 coin-days: HFTUSDT 2026-08-07 (17 fills, +338.1 %, share n/a, twin -71.6 %, in-state h 8.8); TRIAUSDT 2026-08-22 (31 fills, +164.0 %, share n/a, twin +1.5 %, in-state h 1.3); MITOUSDT 2026-10-23 (9 fills, +138.7 %, share n/a, twin -22.8 %, in-state h 1.3); NFPUSDT 2026-07-02 (21 fills, +73.2 %, share n/a, twin +16.7 %, in-state h 9.5); ZESTUSDT 2026-08-22 (19 fills, +60.3 %, share n/a, twin -0.3 %, in-state h 1.0)
  - worst 5 coin-days: AGTUSDT 2026-11-03 (34 fills, -181.6 %, share n/a, twin -219.0 %, in-state h 13.0); UAIUSDT 2026-11-03 (16 fills, -203.9 %, share n/a, twin +17.7 %, in-state h 3.9); BRUSDT 2026-09-03 (62 fills, -396.2 %, share n/a, twin -27.2 %, in-state h 2.2); 1000000BOBUSDT 2026-10-05 (86 fills, -1064.8 %, share n/a, twin -1081.3 %, in-state h 5.8); UAIUSDT 2026-09-21 (75 fills, -1112.8 %, share n/a, twin +108.0 %, in-state h 5.2)
  - best 5 dates (n/a of the sum): 2026-08-22 +1128.2, 2026-08-07 +358.1, 2026-10-23 +147.3, 2026-06-17 +93.8, 2026-09-23 +88.7; best 5 coins (n/a): HFTUSDT +352.0, TRIAUSDT +162.4, MITOUSDT +158.9, ESPORTSUSDT +118.4, 龙虾USDT +114.6
- sell over, level >= 4 % from the centre (the opposite row, a description): 2385 fills, sum +1154.0 % of one limit, 966 coin-days, 164 dates, 245 coins
  - best 5 coin-days: 1000000BOBUSDT 2026-10-05 (74 fills, +410.1 %, share 36%, twin +170.3 %, in-state h 5.8); TRIAUSDT 2026-08-22 (40 fills, +236.5 %, share 20%, twin -6.8 %, in-state h 1.3); COAIUSDT 2026-08-22 (26 fills, +209.6 %, share 18%, twin +8.6 %, in-state h 1.1); 龙虾USDT 2026-08-22 (21 fills, +108.5 %, share 9%, twin -21.3 %, in-state h 1.1); EVAAUSDT 2026-07-11 (24 fills, +103.1 %, share 9%, twin +96.4 %, in-state h 7.5)
  - worst 5 coin-days: AGTUSDT 2026-09-22 (14 fills, -101.7 %, share -9%, twin -6.5 %, in-state h 7.9); MAGMAUSDT 2026-10-22 (12 fills, -126.8 %, share -11%, twin -3.6 %, in-state h 7.1); AGTUSDT 2026-11-03 (11 fills, -130.5 %, share -11%, twin +0.6 %, in-state h 13.0); PUMPBTCUSDT 2026-10-05 (10 fills, -309.3 %, share -27%, twin -28.3 %, in-state h 8.9); UAIUSDT 2026-11-06 (61 fills, -1496.2 %, share -130%, twin +34.2 %, in-state h 15.5)
  - best 5 dates (160% of the sum): 2026-08-22 +1419.2, 2026-07-11 +127.9, 2026-10-05 +124.9, 2026-07-02 +93.0, 2026-10-23 +83.4; best 5 coins (106%): 1000000BOBUSDT +422.8, TRIAUSDT +236.5, COAIUSDT +222.0, 龙虾USDT +174.0, EVAAUSDT +164.9

### 5. By month: net sum in % of one limit (fills); B at 500 $ sum in $ in brackets

| cell | 2026-06 | 2026-07 | 2026-08 | 2026-09 | 2026-10 | 2026-11 |
|---|---|---|---|---|---|---|
| D · buy under, level >= 4 % from the centre, any state | +538.1 (726; +1444 $) | +87.9 (562; -543 $) | +3406.3 (1001; +9404 $) | -700.0 (869; -3843 $) | -1091.2 (931; -6482 $) | -166.7 (279; -847 $) |
| S · buy under 8 d, range >= 30 % 60 s before the fill | +39.9 (91; -15 $) | +37.1 (95; +46 $) | +387.4 (155; +518 $) | -357.5 (175; -1545 $) | -240.2 (166; -1233 $) | -135.3 (57; -748 $) |
| W · buy under 8 d, range >= 10 % at the fill | +443.3 (1710; -97 $) | +137.2 (1181; -754 $) | +1479.2 (1784; +2595 $) | -912.3 (2120; -4267 $) | -1094.5 (1721; -5598 $) | -361.8 (669; -2224 $) |
| sell over, level >= 4 % from the centre (the opposite row, a description) | +223.4 (407; +386 $) | +571.6 (368; +1941 $) | +1723.2 (615; +3745 $) | +41.3 (309; -191 $) | +267.8 (485; +151 $) | -1673.2 (201; -5212 $) |

### 6. Buy under, all rungs: the level's distance from the centre (% of price, known before the fill) × the range 60 s before the fill — net / fill % (fills); a description

| level from the centre | range < 3 % | 3–10 % | 10–30 % | ≥ 30 % | all four | months > 0 | best coin-day share | B at 500 $ per fill |
|---|---|---|---|---|---|---|---|---|
| 0–1 % | -0.085 (230253) | -0.078 (156364) | -0.034 (16903) | +0.222 (628) | -0.080 (404148) | 0 of 6 | nan% | -0.77 $ |
| 1–2 % | -0.247 (7088) | -0.087 (35283) | -0.074 (17235) | -0.027 (1118) | -0.101 (60724) | 0 of 6 | nan% | -1.21 $ |
| 2–4 % | -0.039 (1011) | -0.065 (7900) | -0.234 (7415) | -0.446 (1360) | -0.164 (17686) | 2 of 6 | nan% | -1.56 $ |
| 4–8 % | +2.773 (96) | +1.171 (1316) | -0.648 (1670) | -1.165 (614) | +0.003 (3696) | 3 of 6 | 3615% | -1.61 $ |
| 8–∞ % | +10.388 (3) | +7.475 (158) | +1.047 (271) | +2.447 (220) | +3.120 (652) | 3 of 6 | 50% | +7.60 $ |
| 4–∞ % | +3.004 (99) | +1.847 (1474) | -0.412 (1941) | -0.212 (834) | +0.470 (4348) | 3 of 6 | 51% | -0.23 $ |

### 7. The mode rows of the pre-registration (descriptions): levels 2–4 % gated by range >= 30 % 60 s before · by the coin's own last-10 key >= 0.5 · levels < 2 % (skip) · levels 2–4 % ungated

| row | fills (coin-days) | net / fill % | months > 0 | best coin-day share | B at 500 $ per fill | last three months |
|---|---|---|---|---|---|---|
| level 2–4 %, range >= 30 % 60 s before | 1360 (496) | -0.446 | 3 of 6 | nan% | -3.32 $ | -1.065 (682) |
| level 2–4 %, last-10 key >= 0.5 | 5394 (1922) | -0.061 | 3 of 6 | nan% | -1.44 $ | -0.376 (2364) |
| level 2–4 %, ungated | 17761 (4807) | -0.161 | 2 of 6 | nan% | -1.55 $ | -0.421 (7922) |
| level < 2 % (skip) | 466418 (7574) | -0.082 | 0 of 6 | nan% | -0.82 $ | -0.098 (193224) |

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
| D · buy under, level >= 4 % from the centre, any state | 764 (361) | +0.560 % [+0.105, +0.998] | [+0.093, +1.024] | +5.60 $ | 272 × +5.23 % | 407 × +0.21 % | 85 × -12.73 % | -61.3 % | 5 of 6 | +0.492 % [-0.142, +1.111] (483) | +0.679 % |
| S · buy under 8 d, range >= 30 % 60 s before the fill | 112 (65) | -0.024 % [-1.122, +0.941] | [-1.050, +0.917] | -0.24 $ | 60 × +3.34 % | 36 × -0.10 % | 16 × -12.48 % | -39.9 % | 3 of 6 | +0.242 % [-1.199, +1.597] (63) | +1.567 % |
| W · buy under 8 d, range >= 10 % at the fill | 1898 (735) | +0.256 % [+0.107, +0.399] | [+0.098, +0.402] | +2.56 $ | 979 × +2.15 % | 622 × -0.04 % | 297 × -5.38 % | -58.3 % | 4 of 6 | +0.344 % [+0.145, +0.548] (1125) | +0.222 % |
| sell over, level >= 4 % from the centre (the opposite row, a description) | 508 (237) | +1.058 % [+0.602, +1.488] | [+0.622, +1.463] | +10.58 $ | 211 × +5.40 % | 240 × +0.19 % | 57 × -11.34 % | -38.1 % | 6 of 6 | +0.940 % [+0.287, +1.555] (294) | +0.673 % |

### 2. Money at a size and beside (latency, fees)

| cell | A at 500 $ per fill [90 %] | B at 500 $ per fill [90 %] | A at 1 000 $ | B at 1 000 $ [90 %] | A / B at 100 $ | per 1 000 $ of the limit: A / B at 500 $ | B at 500 $ months > 0 | B at 1 000 $ months > 0 | net / fill at L 2 ms / L 230 ms | fees 2 / 5.5 (VIP 0) net / fill |
|---|---|---|---|---|---|---|---|---|---|---|
| D · buy under, level >= 4 % from the centre, any state | +2.52 [+0.41, +4.61] $ | +1.14 [-0.95, +3.23] $ | +4.56 [+0.39, +8.59] $ | +0.88 [-3.24, +4.91] $ | +0.56 / +0.45 $ | +5.05 / +2.29 $ | 4 of 6 | 3 of 6 | +0.560 % / +0.560 % | +0.539 % |
| S · buy under 8 d, range >= 30 % 60 s before the fill | +0.05 [-5.13, +4.60] $ | -1.35 [-6.47, +3.19] $ | +0.52 [-9.51, +9.44] $ | -3.57 [-13.34, +5.18] $ | +0.03 / -0.06 $ | +0.10 / -2.69 $ | 3 of 6 | 4 of 6 | -0.024 % / -0.024 % | -0.043 % |
| W · buy under 8 d, range >= 10 % at the fill | +1.21 [+0.49, +1.90] $ | +0.16 [-0.55, +0.86] $ | +2.22 [+0.86, +3.53] $ | -0.59 [-1.95, +0.72] $ | +0.26 / +0.19 $ | +2.42 / +0.33 $ | 3 of 6 | 3 of 6 | +0.257 % / +0.253 % | +0.237 % |
| sell over, level >= 4 % from the centre (the opposite row, a description) | +4.38 [+2.35, +6.34] $ | +3.11 [+1.14, +5.04] $ | +8.27 [+4.39, +12.06] $ | +4.52 [+0.91, +8.07] $ | +0.99 / +0.89 $ | +8.76 / +6.23 $ | 5 of 6 | 5 of 6 | +1.081 % / +1.048 % | +1.038 % |

### 3. Concentration and twins

| cell | sum, % of one limit | best coin-day share | best month share | best 5 coin-days share | top-10 fills share | net / fill without the best 5 coin-days | fills per coin-day of the set | twin: in-state / same-depth / time-shift net per fill (on the fills with the twin) · real − twin |
|---|---|---|---|---|---|---|---|---|
| D · buy under, level >= 4 % from the centre, any state | +427.8 | 17% | 42% | 41% | 22% | +0.350 % | 0.382 | same-depth -0.365 % (764) · real − twin +0.925 % · in-state -0.626 % (755) · real − twin +1.136 % · time-shift -0.223 % (764) · real − twin +0.782 % |
| S · buy under 8 d, range >= 30 % 60 s before the fill | -2.7 | n/a | n/a | n/a | n/a | -0.535 % | 0.056 | in-state -1.059 % (112) · real − twin +1.035 % · same-depth +0.047 % (112) · real − twin -0.071 % · time-shift -0.681 % (112) · real − twin +0.657 % |
| W · buy under 8 d, range >= 10 % at the fill | +485.7 | 15% | 55% | 34% | 16% | +0.174 % | 0.949 | in-state -0.264 % (1898) · real − twin +0.520 % · same-depth -0.206 % (1891) · real − twin +0.463 % · time-shift -0.079 % (1898) · real − twin +0.334 % |
| sell over, level >= 4 % from the centre (the opposite row, a description) | +537.6 | 7% | 23% | 30% | 22% | +0.834 % | 0.254 | time-shift -0.163 % (508) · real − twin +1.221 % |

### 4. By name: the best and the worst 5 coin-days of each cut (twin = the time-shift twin's sum on the same fills), best dates and coins

- D · buy under, level >= 4 % from the centre, any state: 764 fills, sum +427.8 % of one limit, 361 coin-days, 143 dates, 165 coins
  - best 5 coin-days: COLLECTUSDT 2026-03-11 (12 fills, +73.3 %, share 17%, twin -16.6 %, in-state h 4.6); ZKPUSDT 2026-02-01 (6 fills, +31.9 %, share 7%, twin +5.4 %, in-state h 6.9); FIGHTUSDT 2026-05-23 (5 fills, +28.7 %, share 7%, twin +4.2 %, in-state h 0.0); AIOTUSDT 2026-04-12 (10 fills, +20.8 %, share 5%, twin +17.9 %, in-state h 15.9); BULLAUSDT 2026-04-10 (10 fills, +20.6 %, share 5%, twin -11.0 %, in-state h 15.8)
  - worst 5 coin-days: LIGHTUSDT 2025-12-21 (10 fills, -36.8 %, share -9%, twin -56.8 %, in-state h 9.4); TRADOORUSDT 2026-04-24 (11 fills, -39.0 %, share -9%, twin +7.5 %, in-state h 6.6); BSBUSDT 2026-04-20 (3 fills, -45.3 %, share -11%, twin -8.3 %, in-state h 3.9); ARIAUSDT 2026-04-14 (14 fills, -53.7 %, share -13%, twin -61.4 %, in-state h 15.1); ESPORTSUSDT 2026-05-25 (8 fills, -103.7 %, share -24%, twin +0.2 %, in-state h 7.6)
  - best 5 dates (67% of the sum): 2026-03-11 +84.9, 2026-01-31 +78.1, 2026-04-12 +51.1, 2026-04-09 +36.4, 2026-04-18 +34.3; best 5 coins (63%): BULLAUSDT +83.7, COLLECTUSDT +79.1, ZKPUSDT +36.8, AIAUSDT +36.5, AIOTUSDT +34.2
- S · buy under 8 d, range >= 30 % 60 s before the fill: 112 fills, sum -2.7 % of one limit, 65 coin-days, 48 dates, 45 coins
  - best 5 coin-days: BULLAUSDT 2026-01-25 (5 fills, +13.2 %, share n/a, twin +6.3 %, in-state h 3.7); BULLAUSDT 2026-02-03 (2 fills, +10.5 %, share n/a, twin +3.3 %, in-state h 15.4); RAVEUSDT 2026-04-09 (1 fills, +9.3 %, share n/a, twin +1.5 %, in-state h 6.3); LIGHTUSDT 2025-12-31 (8 fills, +8.3 %, share n/a, twin +10.5 %, in-state h 12.3); MYXUSDT 2026-02-20 (1 fills, +6.8 %, share n/a, twin +0.8 %, in-state h 13.3)
  - worst 5 coin-days: FHEUSDT 2025-12-20 (1 fills, -13.8 %, share n/a, twin -1.0 %, in-state h 11.7); BLUAIUSDT 2026-02-17 (1 fills, -15.9 %, share n/a, twin -0.0 %, in-state h 2.6); BSBUSDT 2026-04-20 (1 fills, -16.4 %, share n/a, twin -3.9 %, in-state h 3.9); ARCUSDT 2026-02-25 (2 fills, -19.3 %, share n/a, twin -8.0 %, in-state h 11.8); ARIAUSDT 2026-04-14 (4 fills, -41.0 %, share n/a, twin -23.0 %, in-state h 15.1)
  - best 5 dates (n/a of the sum): 2026-04-09 +19.6, 2026-04-16 +15.9, 2026-01-25 +13.2, 2026-02-03 +10.5, 2026-04-05 +8.3; best 5 coins (n/a): BULLAUSDT +15.5, RAVEUSDT +12.6, AIOTUSDT +11.1, LIGHTUSDT +10.5, PLAYUSDT +7.5
- W · buy under 8 d, range >= 10 % at the fill: 1898 fills, sum +485.7 % of one limit, 735 coin-days, 167 dates, 244 coins
  - best 5 coin-days: COLLECTUSDT 2026-03-11 (15 fills, +74.1 %, share 15%, twin -22.1 %, in-state h 4.6); TAKEUSDT 2026-02-12 (10 fills, +26.7 %, share 5%, twin +0.3 %, in-state h 14.4); QUSDT 2026-04-22 (8 fills, +24.5 %, share 5%, twin -3.2 %, in-state h 4.6); BULLAUSDT 2026-01-25 (10 fills, +21.3 %, share 4%, twin +7.1 %, in-state h 3.7); LIGHTUSDT 2025-12-31 (26 fills, +20.9 %, share 4%, twin -37.0 %, in-state h 12.3)
  - worst 5 coin-days: AVAAIUSDT 2025-12-18 (1 fills, -25.9 %, share -5%, twin -0.0 %, in-state h 3.2); BULLAUSDT 2026-02-24 (33 fills, -27.1 %, share -6%, twin -21.2 %, in-state h 17.9); FHEUSDT 2025-12-20 (6 fills, -39.1 %, share -8%, twin -9.2 %, in-state h 11.7); ARIAUSDT 2026-04-14 (9 fills, -40.1 %, share -8%, twin -28.4 %, in-state h 15.1); ESPORTSUSDT 2026-05-25 (7 fills, -58.9 %, share -12%, twin -4.2 %, in-state h 7.6)
  - best 5 dates (52% of the sum): 2026-03-11 +93.0, 2026-04-08 +47.8, 2026-04-12 +44.0, 2026-04-22 +34.3, 2026-04-18 +32.6; best 5 coins (42%): COLLECTUSDT +55.8, AIOTUSDT +41.8, LIGHTUSDT +40.5, RAVEUSDT +33.7, BULLAUSDT +33.7
- sell over, level >= 4 % from the centre (the opposite row, a description): 508 fills, sum +537.6 % of one limit, 237 coin-days, 123 dates, 124 coins
  - best 5 coin-days: ARIAUSDT 2026-04-14 (9 fills, +37.2 %, share 7%, twin +39.2 %, in-state h 15.1); FIGHTUSDT 2026-05-23 (7 fills, +35.9 %, share 7%, twin -6.5 %, in-state h 0.0); TRADOORUSDT 2026-04-11 (7 fills, +32.7 %, share 6%, twin +6.3 %, in-state h 12.5); SIRENUSDT 2026-03-22 (22 fills, +29.9 %, share 6%, twin -73.6 %, in-state h 15.8); BRUSDT 2026-03-22 (15 fills, +28.0 %, share 5%, twin +9.9 %, in-state h 13.0)
  - worst 5 coin-days: RAVEUSDT 2026-04-09 (9 fills, -19.9 %, share -4%, twin -16.5 %, in-state h 6.3); GTCUSDT 2026-03-12 (2 fills, -21.2 %, share -4%, twin -4.1 %, in-state h 2.2); LIGHTUSDT 2025-12-31 (11 fills, -26.8 %, share -5%, twin -7.0 %, in-state h 12.3); AIOTUSDT 2026-05-28 (2 fills, -28.7 %, share -5%, twin +0.6 %, in-state h 2.2); LABUSDT 2026-04-25 (3 fills, -32.6 %, share -6%, twin -5.0 %, in-state h 5.0)
  - best 5 dates (44% of the sum): 2026-04-14 +64.8, 2026-03-22 +58.0, 2026-05-02 +43.9, 2026-05-23 +37.9, 2026-04-11 +32.7; best 5 coins (43%): BULLAUSDT +68.0, TRADOORUSDT +55.4, ARIAUSDT +41.2, FIGHTUSDT +35.9, BRUSDT +32.1

### 5. By month: net sum in % of one limit (fills); B at 500 $ sum in $ in brackets

| cell | 2025-12 | 2026-01 | 2026-02 | 2026-03 | 2026-04 | 2026-05 |
|---|---|---|---|---|---|---|
| D · buy under, level >= 4 % from the centre, any state | -46.4 (87; -253 $) | +148.7 (88; +576 $) | +88.0 (106; +233 $) | +36.2 (101; +27 $) | +181.8 (253; +470 $) | +19.5 (129; -178 $) |
| S · buy under 8 d, range >= 30 % 60 s before the fill | -2.7 (20; -1 $) | +18.1 (13; +83 $) | -33.4 (16; -132 $) | +11.1 (13; +24 $) | -0.8 (37; -144 $) | +5.0 (13; +19 $) |
| W · buy under 8 d, range >= 10 % at the fill | -47.1 (251; -272 $) | +138.3 (258; +404 $) | +7.4 (264; -224 $) | +134.3 (303; +258 $) | +265.5 (522; +474 $) | -12.6 (300; -328 $) |
| sell over, level >= 4 % from the centre (the opposite row, a description) | +51.4 (46; +191 $) | +84.7 (94; +308 $) | +125.0 (74; +468 $) | +119.8 (90; +419 $) | +48.9 (129; -55 $) | +107.8 (75; +252 $) |

### 6. Buy under, all rungs: the level's distance from the centre (% of price, known before the fill) × the range 60 s before the fill — net / fill % (fills); a description

| level from the centre | range < 3 % | 3–10 % | 10–30 % | ≥ 30 % | all four | months > 0 | best coin-day share | B at 500 $ per fill |
|---|---|---|---|---|---|---|---|---|
| 0–1 % | -0.050 (55650) | -0.042 (39139) | -0.049 (3683) | +0.288 (62) | -0.047 (98534) | 0 of 6 | nan% | -0.62 $ |
| 1–2 % | -0.008 (1479) | +0.043 (8404) | -0.002 (4215) | +0.255 (233) | +0.028 (14331) | 3 of 6 | 10% | -0.68 $ |
| 2–4 % | +0.096 (172) | +0.317 (1674) | +0.246 (1736) | -0.100 (276) | +0.245 (3858) | 5 of 6 | 6% | +0.02 $ |
| 4–8 % | +1.602 (14) | +0.788 (209) | +0.803 (339) | +0.075 (142) | +0.668 (704) | 5 of 6 | 16% | +1.63 $ |
| 8–∞ % | — | +3.589 (9) | -4.450 (20) | +0.465 (31) | -0.705 (60) | 4 of 6 | nan% | -4.57 $ |
| 4–∞ % | +1.602 (14) | +0.903 (218) | +0.510 (359) | +0.145 (173) | +0.560 (764) | 5 of 6 | 17% | +1.14 $ |

### 7. The mode rows of the pre-registration (descriptions): levels 2–4 % gated by range >= 30 % 60 s before · by the coin's own last-10 key >= 0.5 · levels < 2 % (skip) · levels 2–4 % ungated

| row | fills (coin-days) | net / fill % | months > 0 | best coin-day share | B at 500 $ per fill | last three months |
|---|---|---|---|---|---|---|
| level 2–4 %, range >= 30 % 60 s before | 276 (120) | -0.100 | 4 of 6 | nan% | -2.11 $ | -0.046 (166) |
| level 2–4 %, last-10 key >= 0.5 | 1251 (447) | +0.211 | 5 of 6 | 16% | -0.03 $ | +0.221 (804) |
| level 2–4 %, ungated | 3873 (1161) | +0.248 | 5 of 6 | 5% | +0.03 $ | +0.287 (2336) |
| level < 2 % (skip) | 113252 (1972) | -0.037 | 0 of 6 | nan% | -0.63 $ | -0.026 (62754) |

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
| 0–1 % | -0.037 (35743) | -0.025 (3050) | — | — | -0.036 (38793) | 0 of 6 | nan% | -0.41 $ |
| 1–2 % | +0.309 (221) | +0.140 (200) | — | — | +0.229 (421) | 6 of 6 | 5% | +0.31 $ |
| 2–4 % | +0.285 (14) | +0.983 (23) | — | — | +0.719 (37) | 6 of 6 | 38% | +3.09 $ |

### 7. The mode rows of the pre-registration (descriptions): levels 2–4 % gated by range >= 30 % 60 s before · by the coin's own last-10 key >= 0.5 · levels < 2 % (skip) · levels 2–4 % ungated

| row | fills (coin-days) | net / fill % | months > 0 | best coin-day share | B at 500 $ per fill | last three months |
|---|---|---|---|---|---|---|
| level 2–4 %, last-10 key >= 0.5 | 2 (2) | +2.296 | 1 of 6 | 56% | +9.91 $ | +2.296 (2) |
| level 2–4 %, ungated | 37 (32) | +0.719 | 6 of 6 | 38% | +3.09 $ | +0.773 (19) |
| level < 2 % (skip) | 39349 (989) | -0.033 | 0 of 6 | nan% | -0.41 $ | -0.035 (17473) |

### 9. Positions open at the fill and at once (a description; a position is open from its fill to its L 4 ms exit print; $ = positions × the limit)

| cell | fills | fills with >= 1 other position of the cell open on the coin-day | >= 3 others | mean others open | largest number open at once on one coin-day | largest number open at once over the set (UTC instant) | its sum at a 500 $ limit | at 1 000 $ |
|---|---|---|---|---|---|---|---|---|

## 8. The written reading rule (header of `pass4.py`), decided by code on set a

| cell | (1) net > 0 and 90 % lower end > 0 | (2) line B at 500 $ > 0 in >= 4 of 6 months | (3) last three months > 0 | (4) real above its twin | twin of the rule | label by the rule |
|---|---|---|---|---|---|---|
| D · buy under, level >= 4 % from the centre, any state | False (+0.475 %, lower end -0.578 %) | False (2 of 6) | False (-0.942 %) | True | same-depth | positive, (3) or (4) fails -> virtual |
| S · buy under 8 d, range >= 30 % 60 s before the fill | False (-0.363 %, lower end -1.802 %) | False (2 of 6) | False (-1.842 %) | False | in-state | out at this definition (net <= 0) |
| W · buy under 8 d, range >= 10 % at the fill | False (-0.034 %, lower end -0.375 %) | False (1 of 6) | False (-0.525 %) | True | in-state | out at this definition (net <= 0) |

- Selector of P3: **none — P4 of the record (the «virtual» side of his sentence, on 2025-12 … 2026-05)**; W (thesis cell) holds: False.
