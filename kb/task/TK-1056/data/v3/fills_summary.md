# TK-1056 v3: fills by line, fill time, flat-at-fill (a description of price paths after a 1.0 % / 2 NATR break; model money line; stored rows and ticks, no engine cell)

Lines: touch = first print strictly above the anchor; through2 = above the anchor + 2 bps; lat1 / lat5 = touch rule, order exists from 1 s / 5 s after the break print. Pairs P1 (s 1 %, t 1 %), P2 (0.5, 1), P3 (1, 2), P4 (0.5, 2); driftless take-first 50 / 33 / 33 / 20 %. Money per fill: bps of the position, take + t, stop − s, open = the 60-minute close, less 6 bps round trip (model). Band = 90 % of a 7-day block bootstrap.

## F1. Fill rate and fill time after the break print (touch line; b = 1.0 %, W = 60): share of the breaks that fill, and when

| anchor | group | breaks | filled | fills ≤ 1 s | fills ≤ 5 s | fills > 5 s | fill time p50 s |
|---|---|---|---|---|---|---|---|
| A0 level | real | 439 | 341 (78 %) | 22 (6 %) | 31 (9 %) | 310 | 162.5 |
| A0 level | twin | 1619 | 543 (34 %) | 0 (0 %) | 2 (0 %) | 541 | 1208.2 |
| A1 10 bps | real | 439 | 351 (80 %) | 33 (9 %) | 53 (15 %) | 298 | 115.1 |
| A1 10 bps | twin | 1619 | 591 (37 %) | 0 (0 %) | 2 (0 %) | 589 | 1188.6 |
| A2 30 bps | real | 439 | 375 (85 %) | 78 (21 %) | 108 (29 %) | 267 | 47.6 |
| A2 30 bps | twin | 1619 | 700 (43 %) | 2 (0 %) | 5 (1 %) | 695 | 929.4 |
| A3 50 bps | real | 439 | 394 (90 %) | 142 (36 %) | 174 (44 %) | 220 | 8.8 |
| A3 50 bps | twin | 1619 | 841 (52 %) | 6 (1 %) | 11 (1 %) | 830 | 726.4 |
| A4 75 bps | real | 439 | 416 (95 %) | 241 (58 %) | 287 (69 %) | 129 | 0.1 |
| A4 75 bps | twin | 1619 | 1020 (63 %) | 37 (4 %) | 55 (5 %) | 965 | 362.2 |

## F2. By fill line (real, b = 1.0 %): fills, P1 / P2 take-first share (win rate of the resolved; open apart), money per fill P1 (bps, model) with the band, and the twin's P1 take-first

| anchor | line | breaks | filled | P1 take-first | P2 take-first | P3 take-first | P4 take-first | money P1 bps | money P2 / P3 / P4 bps (means) | twin P1 take-first |
|---|---|---|---|---|---|---|---|---|---|---|
| A0 level | touch | 439 | 341 | 48 % (160/336; 5 open) | 32 % (110/341; 0 open) | 30 % (96/322; 19 open) | 19 % (63/337; 4 open) | -10.9 [-19.0, -2.7] | -7.6 / -14.1 / -8.7 | 48 % (243/503; 40 open) |
| A0 level | through2 | 439 | 340 | 47 % (157/335; 5 open) | 31 % (107/340; 0 open) | 29 % (94/321; 19 open) | 18 % (61/336; 4 open) | -12.4 [-20.5, -5.1] | -8.8 / -15.6 / -10.0 | 48 % (240/501; 39 open) |
| A0 level | lat1 | 439 | 339 | 47 % (157/333; 6 open) | 33 % (112/339; 0 open) | 29 % (91/318; 21 open) | 18 % (60/335; 4 open) | -11.8 [-18.6, -4.7] | -6.4 / -17.0 / -10.6 | 50 % (251/505; 38 open) |
| A0 level | lat5 | 439 | 335 | 47 % (153/329; 6 open) | 32 % (107/335; 0 open) | 28 % (89/314; 21 open) | 17 % (57/331; 4 open) | -13.0 [-21.1, -4.6] | -8.1 / -17.8 / -12.3 | 50 % (251/505; 38 open) |
| A1 10 bps | touch | 439 | 351 | 50 % (174/347; 4 open) | 37 % (129/351; 0 open) | 32 % (105/330; 21 open) | 22 % (76/345; 6 open) | -5.9 [-13.5, +1.5] | -0.9 / -8.4 / -0.4 | 48 % (257/532; 59 open) |
| A1 10 bps | through2 | 439 | 348 | 49 % (170/344; 4 open) | 36 % (124/348; 0 open) | 31 % (103/329; 19 open) | 22 % (74/344; 4 open) | -7.3 [-14.6, +0.5] | -2.6 / -10.4 / -2.1 | 47 % (248/526; 58 open) |
| A1 10 bps | lat1 | 439 | 348 | 47 % (162/344; 4 open) | 34 % (120/348; 0 open) | 29 % (96/327; 21 open) | 20 % (67/342; 6 open) | -11.9 [-19.6, -4.6] | -4.3 / -15.2 / -6.3 | 49 % (261/532; 59 open) |
| A1 10 bps | lat5 | 439 | 344 | 46 % (157/340; 4 open) | 33 % (113/344; 0 open) | 29 % (94/323; 21 open) | 19 % (65/338; 6 open) | -13.7 [-21.4, -5.7] | -6.7 / -15.9 / -7.2 | 49 % (261/532; 59 open) |
| A2 30 bps | touch | 439 | 375 | 53 % (197/372; 3 open) | 39 % (147/375; 0 open) | 35 % (123/354; 21 open) | 23 % (85/369; 6 open) | -0.3 [-8.3, +8.5] | +2.8 / -0.4 / +2.6 | 48 % (299/618; 82 open) |
| A2 30 bps | through2 | 439 | 372 | 51 % (190/370; 2 open) | 38 % (140/372; 0 open) | 33 % (118/353; 19 open) | 22 % (80/367; 5 open) | -3.4 [-12.1, +5.4] | +0.5 / -4.3 / -0.7 | 47 % (285/608; 78 open) |
| A2 30 bps | lat1 | 439 | 370 | 47 % (171/367; 3 open) | 33 % (123/370; 0 open) | 31 % (108/348; 22 open) | 20 % (73/364; 6 open) | -12.9 [-21.3, -4.8] | -6.1 / -10.9 / -4.7 | 49 % (302/617; 83 open) |
| A2 30 bps | lat5 | 439 | 365 | 46 % (168/362; 3 open) | 33 % (119/365; 0 open) | 31 % (107/343; 22 open) | 20 % (71/359; 6 open) | -13.3 [-21.2, -5.8] | -7.1 / -10.2 / -5.3 | 49 % (303/617; 83 open) |
| A3 50 bps | touch | 439 | 394 | 56 % (222/394; 0 open) | 40 % (157/394; 0 open) | 36 % (138/379; 15 open) | 24 % (91/387; 7 open) | +6.7 [-1.4, +14.5] | +3.8 / +4.6 / +3.7 | 51 % (360/712; 129 open) |
| A3 50 bps | through2 | 439 | 393 | 55 % (218/393; 0 open) | 39 % (152/393; 0 open) | 36 % (135/378; 15 open) | 23 % (87/386; 7 open) | +4.9 [-3.6, +13.0] | +2.0 / +2.6 / +1.3 | 49 % (346/702; 124 open) |
| A3 50 bps | lat1 | 439 | 384 | 47 % (179/384; 0 open) | 29 % (111/384; 0 open) | 30 % (110/369; 15 open) | 18 % (68/377; 7 open) | -12.8 [-21.5, -4.3] | -12.6 / -14.3 / -9.7 | 51 % (368/717; 123 open) |
| A3 50 bps | lat5 | 439 | 380 | 47 % (177/380; 0 open) | 29 % (111/380; 0 open) | 30 % (110/364; 16 open) | 18 % (68/373; 7 open) | -12.8 [-20.9, -4.0] | -12.2 / -13.0 / -9.2 | 51 % (369/717; 123 open) |
| A4 75 bps | touch | 439 | 416 | 55 % (226/413; 3 open) | 33 % (136/416; 0 open) | 37 % (147/399; 17 open) | 20 % (82/411; 5 open) | +3.6 [-3.6, +10.8] | -7.0 / +5.9 / -5.7 | 51 % (426/833; 187 open) |
| A4 75 bps | through2 | 439 | 415 | 54 % (223/412; 3 open) | 32 % (133/415; 0 open) | 37 % (146/398; 17 open) | 20 % (81/410; 5 open) | +2.4 [-5.1, +9.7] | -7.9 / +5.4 / -6.2 | 50 % (415/823; 184 open) |
| A4 75 bps | lat1 | 439 | 404 | 46 % (182/400; 4 open) | 29 % (119/404; 0 open) | 31 % (121/386; 18 open) | 18 % (71/398; 6 open) | -14.6 [-22.5, -7.3] | -11.8 / -9.8 / -10.5 | 52 % (431/834; 184 open) |
| A4 75 bps | lat5 | 439 | 402 | 45 % (180/399; 3 open) | 30 % (121/402; 0 open) | 32 % (122/383; 19 open) | 19 % (76/395; 7 open) | -15.4 [-21.7, -8.4] | -10.9 / -8.3 / -6.9 | 52 % (429/832; 184 open) |

## F3. The fill-time split (touch line, real, b = 1.0 %): fills ≤ 5 s after the break print (the wick) against > 5 s; take-first shares and money per fill P1

| anchor | split | fills | P1 take-first | P2 take-first | P3 take-first | P4 take-first | money P1 bps | 60-min close of the short, mean % |
|---|---|---|---|---|---|---|---|---|
| A0 level | ≤ 5 s | 31 | 71 % (22/31; 0 open) | 61 % (19/31; 0 open) | 55 % (17/31; 0 open) | 48 % (15/31; 0 open) | +35.9 [+5.1, +63.2] | +2.12 |
| A0 level | > 5 s | 310 | 45 % (138/305; 5 open) | 29 % (91/310; 0 open) | 27 % (79/291; 19 open) | 16 % (48/306; 4 open) | -15.6 [-24.1, -6.6] | -0.16 |
| A1 10 bps | ≤ 5 s | 53 | 75 % (40/53; 0 open) | 64 % (34/53; 0 open) | 52 % (27/52; 1 open) | 40 % (21/53; 0 open) | +44.9 [+24.8, +63.8] | +1.06 |
| A1 10 bps | > 5 s | 298 | 46 % (134/294; 4 open) | 32 % (95/298; 0 open) | 28 % (78/278; 20 open) | 19 % (55/292; 6 open) | -15.0 [-23.2, -6.6] | -0.16 |
| A2 30 bps | ≤ 5 s | 108 | 74 % (80/108; 0 open) | 60 % (65/108; 0 open) | 46 % (48/105; 3 open) | 31 % (34/108; 0 open) | +42.1 [+28.7, +55.6] | +0.46 |
| A2 30 bps | > 5 s | 267 | 44 % (117/264; 3 open) | 31 % (82/267; 0 open) | 30 % (75/249; 18 open) | 20 % (51/261; 6 open) | -17.5 [-27.1, -8.1] | -0.14 |
| A3 50 bps | ≤ 5 s | 174 | 67 % (117/174; 0 open) | 51 % (88/174; 0 open) | 42 % (73/172; 2 open) | 27 % (47/172; 2 open) | +28.5 [+17.6, +40.7] | +0.09 |
| A3 50 bps | > 5 s | 220 | 48 % (105/220; 0 open) | 31 % (69/220; 0 open) | 31 % (65/207; 13 open) | 20 % (44/215; 5 open) | -10.5 [-21.5, -0.7] | -0.12 |
| A4 75 bps | ≤ 5 s | 287 | 59 % (168/286; 1 open) | 34 % (99/287; 0 open) | 39 % (108/279; 8 open) | 21 % (59/285; 2 open) | +11.5 [+2.9, +20.1] | +0.03 |
| A4 75 bps | > 5 s | 129 | 46 % (58/127; 2 open) | 29 % (37/129; 0 open) | 32 % (39/120; 9 open) | 18 % (23/126; 3 open) | -14.0 [-27.3, -1.1] | -0.14 |

Twin, same split (touch line, P1 take-first, fills):

| anchor | ≤ 5 s | > 5 s |
|---|---|---|
| A0 level | 2: 50 % (1/2; 0 open) | 541: 48 % (242/501; 40 open) |
| A1 10 bps | 2: 50 % (1/2; 0 open) | 589: 48 % (256/530; 59 open) |
| A2 30 bps | 5: 60 % (3/5; 0 open) | 695: 48 % (296/613; 82 open) |
| A3 50 bps | 11: 44 % (4/9; 2 open) | 830: 51 % (356/703; 127 open) |
| A4 75 bps | 55: 53 % (26/49; 6 open) | 965: 51 % (400/784; 181 open) |

## F4. Flat at the fill (the engine is one position, first-come): share of fills that fall AFTER the base trade has closed (break print + fill time ≥ the base exit); real, b = 1.0 %

| anchor | line | fills | flat at the fill | open: base still in the trade | fills ≤ 5 s that are flat |
|---|---|---|---|---|---|
| A0 level | touch | 341 | 323 (95 %) | 18 | 23 of 31 |
| A0 level | lat1 | 339 | 327 (96 %) | 12 | 20 of 22 |
| A1 10 bps | touch | 351 | 320 (91 %) | 31 | 36 of 53 |
| A1 10 bps | lat1 | 348 | 325 (93 %) | 23 | 27 of 35 |
| A2 30 bps | touch | 375 | 303 (81 %) | 72 | 64 of 108 |
| A2 30 bps | lat1 | 370 | 323 (87 %) | 47 | 44 of 58 |
| A3 50 bps | touch | 394 | 295 (75 %) | 99 | 101 of 174 |
| A3 50 bps | lat1 | 384 | 325 (85 %) | 59 | 77 of 103 |
| A4 75 bps | touch | 416 | 288 (69 %) | 128 | 180 of 287 |
| A4 75 bps | lat1 | 404 | 328 (81 %) | 76 | 142 of 192 |

Base trade exit against the break print (real breaks 439): the base trade is already closed when the break print arrives in 286 breaks (65 %); minutes from the break print to the base exit p25 / p50 / p75: -5.9 / -0.2 / 0.0.

## F5. Side family: the 2 NATR break (real and twin, touch line, P1): fills, ≤ 5 s share, P1 take-first, money per fill

| anchor | group | breaks | filled | ≤ 5 s | P1 take-first | money P1 bps |
|---|---|---|---|---|---|---|
| A0 level | real | 436 | 326 | 23 | 48 % (152/320; 6 open) | -11.3 [-19.6, -3.1] |
| A0 level | twin | 1802 | 730 | 2 | 49 % (298/611; 119 open) | -7.2 [-13.4, -1.6] |
| A1 10 bps | real | 436 | 338 | 38 | 48 % (161/333; 5 open) | -9.6 [-16.4, -1.8] |
| A1 10 bps | twin | 1797 | 801 | 3 | 49 % (316/648; 153 open) | -6.8 [-12.4, -1.5] |
| A2 30 bps | real | 436 | 361 | 78 | 51 % (183/357; 4 open) | -3.5 [-12.0, +4.9] |
| A2 30 bps | twin | 1501 | 766 | 18 | 49 % (330/669; 97 open) | -6.1 [-12.5, +0.1] |
| A3 50 bps | real | 436 | 383 | 145 | 55 % (209/383; 0 open) | +3.1 [-5.2, +12.2] |
| A3 50 bps | twin | 1095 | 592 | 26 | 51 % (287/566; 26 open) | -4.8 [-11.9, +1.4] |
| A4 75 bps | real | 436 | 410 | 256 | 54 % (218/407; 3 open) | +1.3 [-6.6, +9.0] |
| A4 75 bps | twin | 722 | 407 | 24 | 49 % (198/402; 5 open) | -7.4 [-16.6, +1.0] |
| N1 0.5 NATR | real | 436 | 361 | 75 | 54 % (193/358; 3 open) | +1.6 [-7.1, +10.6] |
| N1 0.5 NATR | twin | 1802 | 827 | 4 | 47 % (326/687; 140 open) | -9.2 [-14.5, -4.2] |
| N2 1.0 NATR | real | 435 | 391 | 152 | 53 % (207/389; 2 open) | +0.4 [-7.0, +8.8] |
| N2 1.0 NATR | twin | 1796 | 925 | 7 | 49 % (368/753; 172 open) | -6.9 [-12.6, -1.7] |

## F6. Month by month (real, b = 1.0 %, P1; months with ≥ 10 fills; entry month of the setup): the monthly money per fill, the count of negative months against what a CONSTANT edge would give by sampling alone, and a heterogeneity test (the spread of the monthly means against the spread sampling alone gives)

Null: every month's fills are centred on the pooled mean and resampled within the month (2000 draws): same within-month spread, no month-to-month difference. «negative months, null» = the mean count of months below zero under that null (and the share of draws with at least the observed count); «heterogeneity p» = the share of draws whose sum of n_m × (monthly mean − pooled mean)² is at least the observed.

| anchor | line | months read | fills | pooled mean bps | negative months (observed) | negative months, null mean [share of draws ≥ observed] | worst month bps | best month share of the sum of monthly means | win rate (P1 take-first) months ≥ 50 % | heterogeneity p |
|---|---|---|---|---|---|---|---|---|---|---|
| A0 level | touch | 15 | 333 | -10.4 | 10 | 10.3 [68 %] | -47 (2026-02) | 49 % | 8 of 15 | 0.48 |
| A0 level | lat1 | 15 | 331 | -11.3 | 12 | 10.3 [26 %] | -47 (2026-02) | 60 % | 6 of 15 | 0.58 |
| A1 10 bps | touch | 15 | 343 | -5.9 | 9 | 9.0 [60 %] | -32 (2026-02) | 35 % | 9 of 15 | 0.66 |
| A1 10 bps | lat1 | 15 | 340 | -11.5 | 11 | 10.8 [57 %] | -39 (2026-04) | 44 % | 6 of 15 | 0.58 |
| A2 30 bps | touch | 15 | 367 | -1.3 | 7 | 8.6 [86 %] | -52 (2025-12) | 35 % | 10 of 15 | 0.21 |
| A2 30 bps | lat1 | 15 | 362 | -13.1 | 12 | 11.2 [45 %] | -52 (2025-12) | 55 % | 7 of 15 | 0.78 |
| A3 50 bps | touch | 15 | 386 | +7.0 | 5 | 5.6 [73 %] | -52 (2025-12) | 25 % | 13 of 15 | 0.02 |
| A3 50 bps | lat1 | 15 | 376 | -12.4 | 12 | 11.2 [45 %] | -52 (2025-12) | 34 % | 6 of 15 | 0.47 |
| A4 75 bps | touch | 15 | 407 | +3.6 | 6 | 6.2 [64 %] | -23 (2025-12) | 23 % | 11 of 15 | 0.80 |
| A4 75 bps | lat1 | 15 | 396 | -14.2 | 14 | 11.4 [9 %] | -39 (2026-04) | 100 % | 6 of 15 | 0.93 |

The null column moves with the pooled mean: a constant +7 bps edge gives about 6 negative months of 15 by sampling alone, a constant −12 bps about 11; a count of negative months is read against its own null column, never against a fixed number.

