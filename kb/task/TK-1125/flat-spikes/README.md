# TK-1125 «flat with spikes»: the descriptive count on the stored one-position positions `wk-pa` / `wk-pb` (executor, 19.12.2026, В-346)

Owner words: «я вроде говорил что если идёт ровно и даёт пики это наше» · «как накидаешь пусть критик посмотрит на то как выглядит спека и на новые все штуки проверит». Spec: `SPEC.md` (§ 8 is the rule of this count, committed BEFORE the $ of the stored positions were read; the one later change of the rule text is the join key, § «Deviations»). A count over stored rows, **not a test**: no null, no z, no label, no average; one part per month; the critic has not read it («моё рассуждение, не вердикт»). Seen data only: a direction.

## Result (измерено; counts and $ of the stored rows; month A = `wk-pa`, entries 14.10 – 13.11.2026, part `A-r3-ph0`, 1 359 fills, 759 positions, month $ 2 531.79; month B = `wk-pb`, entries 14.09 – 13.10.2026, part `B-r3-ph0`, 1 108 fills, 633 positions, month $ 1 602.55; `$` = net after the stored fee of 2.8 bps, ONE exit order at the live centre, one position per coin)

**Correction of 19.12 (critic F1 / T1, decision В-346: the unit is the lot, not the position):** the first number below and the «7 of the 8» are on the POSITION unit (a position of mixed lots drops its flagged lots from an «all flagged» count). On the **lot** unit the loosest centre-form cell `FC-w30-q50-s1` flags 74 of 1 359 lots (5.4 %) in A with +216.47 $ = 8.6 % of the month's $ (ratio 1.57), and 50 of 1 108 lots (4.5 %) in B with +89.32 $ = 5.6 % (ratio 1.24); **the $ share beats the lot share in 4 of the 8 (cell, month) readings at `s = 1` of the centre form, not 7 of 8** — A 3 of 4 (`FC-w15-q50` 2.46, `FC-w30-q30` 2.77, `FC-w30-q50` 1.57; `FC-w15-q30` 0.99), B 1 of 4 (`FC-w30-q50` 1.24; `FC-w15-q50` 0.27, `FC-w15-q30` −2.14, `FC-w30-q30` −1.04) (`count/money-{A,B}.csv`, rows `lot / flagged`). The position-unit text below is kept as written (a second view).

**First number (position unit): in the loosest centre-form cell `FC-w30-q50-s1` the positions whose every lot opened in a «flat centre with spikes» moment are 36 of 759 (4.7 %) in A and hold +272.57 $ = 10.8 % of the month's $; 20 of 633 (3.2 %) in B, +161.34 $ = 10.1 %.** The conjunction is rare (3 – 5 % of positions); its $ share is above its position share in 7 of the 8 (cell, month) readings at `s = 1` of the centre form on the position unit (the exception: `FC-w15-q30-s1` in A, 1.8 % of positions, 1.2 % of $); **on the lot unit it is 4 of 8 (see the correction above)**. At `s = 3` the four centre-form cells flag 0 – 5 fills a part (A 0 – 5, B 1 – 2): empty / thin on one part, so they are not read.

What the counts say, in order:
1. **The two halves separately.** Centre flat only (`ref-flat-w15-q50`, drift of the centre below the coin's own median): A 302 of 759 positions (39.8 %) hold 1 803.49 $ (71.2 %), B 279 of 633 (44.1 %) hold 1 174.19 $ (73.3 %) — the money of the stored positions sits mostly in moments when the centre was flat. Spikes only (`ref-spike-w15-s1`, ≥ 1 spike bar in the newest 15 minutes): A 136 (17.9 %) hold 865.72 $ (34.2 %), B 118 (18.6 %) hold 422.91 $ (26.4 %). Flat AND spikes together is the small set above.
2. **The price form flags almost nothing**, as § 1 of the spec predicted: `PF-w30-q50-s1` A 14 positions, +22.56 $ (0.9 %), B 14, +70.41 $ (4.4 %); `PF-*-s3`: 0 – 3 positions. The stored C8s result therefore rested on the unknown fills, not on the regime.
3. **The quiet form** `QF-w30-q50-s1` (quiet bars + spikes): A 39 positions +158.99 $ (6.3 %), B 36 positions +204.09 $ (12.7 %).
4. **Leave-one-coin-out** (descriptive, the «all flagged» positions of `FC-w30-q50-s1`): A 24 coins, +272.57 $; without the top coin (1000RATSUSDT +89.98) +182.59 $; without the top 3 +89.62 $. B 15 coins, +161.34 $; without the top coin (LYNUSDT +48.04) +113.30 $; without the top 3 +66.73 $. The sign survives; in `FC-w15-q50-s1` month B it does not (+59.92 $, of them LYNUSDT +57.52 $; without it about +2.4 $, without the top 3 −33.69 $): carried by one coin there.
5. **The one-fill losers** (positions with one lot and `$ < 0`; the audit `exit-and-coin` counts the exit-below-entry subset: A 94 at −666.57 $, B 95 at −530 $ per the brief): A 95 at −666.71 $ (the extra one is an exit above entry under fees), B 104 at −530.82 $. At `FC-w30-q50-s1` 6 of the A losers (−75.27 $) and 1 of the B losers (−0.07 $) are «all flagged»; 87 (−579.12 $) and 101 (−504.15 $) are «none»; 2 and 2 unclear. The flat-with-spikes flag does not remove the one-fill losers.
6. **The «flat true» approximation is exact on these parts**: `ref-flattrue-w15` / `-w30` have 0 unflagged fills in both months (no fill above the fit-period maximum), so the spikes-only part of the centre form is not distorted by the `q100` trick. 375 (A) / 16 (B) fills sit on coins with ≥ 1 unknown verdict (AINUSDT, BULLAUSDT, QUSDT, MITOUSDT, PTBUSDT in A; 1000000BOBUSDT, PUMPBTCUSDT in B): they are the «unclear» rows; the all-flagged $ of a cell is at most its «all» + «unclear» $ (e.g. `FC-w30-q50-s1` A 272.57 + 107.45 = 380.02 $), a bound, not a count.
7. **C0 holds**: the eight stored price-form cells re-run here keep no fill that the stored v6 gate refused (entered 0 of 16 cell-months); the fills that left the kept set are the fills of the listed source-fail coins now read (A 138 – 160 per cell, B 304 – 314).

## Tables (all cells, both months; the full CSV: `count/`)

### Month A (wk-pa, 759 positions, month $ 2 531.79): positions by status, $ and % of the month's $

Four statuses add up to the month. «all» = every lot flagged, «some» = mixed, «none» = no lot flagged, «unclear» = a lot on a coin with an unknown verdict (kept, cannot be split).

| flag cell | fills flagged / unflagged / unclear | positions all / some / none / unclear | $ all (% of month) | $ some | $ none | $ unclear |
|---|---|---|---|---|---|---|
| `FC-w15-q30-s1` | 19 / 1291 / 49 | 14 / 1 / 723 / 21 | 29.90 (1.18 %) | 95.95 | 2 289.41 | 116.52 |
| `FC-w15-q30-s3` | 0 / 1340 / 19 | 0 / 0 / 752 / 7 | 0.00 (0.00 %) | 0.00 | 2 476.55 | 55.23 |
| `FC-w15-q50-s1` | 51 / 1245 / 63 | 24 / 4 / 703 / 28 | 324.28 (12.81 %) | -38.55 | 1 927.09 | 318.97 |
| `FC-w15-q50-s3` | 5 / 1328 / 26 | 0 / 1 / 749 / 9 | 0.00 (0.00 %) | 95.95 | 2 312.76 | 123.08 |
| `FC-w30-q30-s1` | 38 / 1284 / 37 | 21 / 2 / 718 / 18 | 182.87 (7.22 %) | 8.63 | 2 176.33 | 163.95 |
| `FC-w30-q30-s3` | 0 / 1341 / 18 | 0 / 0 / 752 / 7 | 0.00 (0.00 %) | 0.00 | 2 422.25 | 109.53 |
| `FC-w30-q50-s1` | 74 / 1220 / 65 | 36 / 6 / 689 / 28 | 272.57 (10.77 %) | 91.50 | 2 060.26 | 107.45 |
| `FC-w30-q50-s3` | 0 / 1333 / 26 | 0 / 0 / 750 / 9 | 0.00 (0.00 %) | 0.00 | 2 408.71 | 123.08 |
| `PF-w15-q50-s1` | 14 / 1316 / 29 | 6 / 6 / 735 / 12 | 0.95 (0.04 %) | 55.60 | 2 463.46 | 11.78 |
| `PF-w15-q50-s3` | 2 / 1330 / 27 | 0 / 2 / 747 / 10 | 0.00 (0.00 %) | 42.47 | 2 354.22 | 135.10 |
| `PF-w30-q50-s1` | 17 / 1303 / 39 | 14 / 2 / 726 / 17 | 22.56 (0.89 %) | -10.31 | 2 527.46 | -7.91 |
| `PF-w30-q50-s3` | 3 / 1329 / 27 | 2 / 0 / 747 / 10 | 18.50 (0.73 %) | 0.00 | 2 378.18 | 135.10 |
| `QF-w15-q50-s1` | 60 / 1245 / 54 | 30 / 6 / 698 / 25 | 377.43 (14.91 %) | -199.90 | 2 259.61 | 94.65 |
| `QF-w15-q50-s3` | 2 / 1331 / 26 | 1 / 1 / 748 / 9 | 5.13 (0.20 %) | -110.79 | 2 514.37 | 123.08 |
| `QF-w30-q50-s1` | 81 / 1218 / 60 | 39 / 8 / 684 / 28 | 158.99 (6.28 %) | 29.94 | 2 621.49 | -278.63 |
| `QF-w30-q50-s3` | 6 / 1327 / 26 | 3 / 2 / 745 / 9 | 6.06 (0.24 %) | -242.70 | 2 645.35 | 123.08 |
| `ref-flat-w15-q30` | 331 / 1021 / 7 | 186 / 7 / 560 / 6 | 761.97 (30.10 %) | 9.53 | 1 801.84 | -41.56 |
| `ref-flat-w15-q50` | 569 / 782 / 8 | 302 / 8 / 442 / 7 | 1 803.49 (71.23 %) | -269.79 | 1 036.53 | -38.44 |
| `ref-flat-w30-q30` | 395 / 959 / 5 | 217 / 10 / 527 / 5 | 1 105.37 (43.66 %) | -229.27 | 1 655.54 | 0.14 |
| `ref-flat-w30-q50` | 636 / 716 / 7 | 346 / 9 / 397 / 7 | 1 606.16 (63.44 %) | -368.33 | 1 285.93 | 8.03 |
| `ref-spike-w15-s1` | 256 / 955 / 148 | 136 / 13 / 538 / 72 | 865.72 (34.19 %) | -339.76 | 2 190.71 | -184.88 |
| `ref-spike-w15-s3` | 43 / 1267 / 49 | 24 / 3 / 712 / 20 | 129.36 (5.11 %) | -146.76 | 2 597.84 | -48.66 |
| `ref-spike-w30-s1` | 268 / 939 / 152 | 144 / 13 / 527 / 75 | 868.83 (34.32 %) | -339.76 | 2 187.38 | -184.66 |
| `ref-spike-w30-s3` | 52 / 1252 / 55 | 30 / 3 / 702 / 24 | 169.02 (6.68 %) | -146.76 | 2 525.87 | -16.35 |
| `ref-flattrue-w15` | 984 / 0 / 375 | 572 / 0 / 0 / 187 | 1 897.31 (74.94 %) | 0.00 | 0.00 | 634.47 |
| `ref-flattrue-w30` | 984 / 0 / 375 | 572 / 0 / 0 / 187 | 1 897.31 (74.94 %) | 0.00 | 0.00 | 634.47 |

### Month B (wk-pb, 633 positions, month $ 1 602.55): positions by status, $ and % of the month's $

Four statuses add up to the month. «all» = every lot flagged, «some» = mixed, «none» = no lot flagged, «unclear» = a lot on a coin with an unknown verdict (kept, cannot be split).

| flag cell | fills flagged / unflagged / unclear | positions all / some / none / unclear | $ all (% of month) | $ some | $ none | $ unclear |
|---|---|---|---|---|---|---|
| `FC-w15-q30-s1` | 16 / 1086 / 6 | 10 / 3 / 617 / 3 | 89.93 (5.61 %) | -263.37 | 1 811.50 | -35.51 |
| `FC-w15-q30-s3` | 1 / 1101 / 6 | 1 / 0 / 629 / 3 | 5.23 (0.33 %) | 0.00 | 1 632.84 | -35.51 |
| `FC-w15-q50-s1` | 38 / 1064 / 6 | 16 / 9 / 605 / 3 | 59.92 (3.74 %) | -129.13 | 1 707.27 | -35.51 |
| `FC-w15-q50-s3` | 2 / 1100 / 6 | 1 / 1 / 628 / 3 | 5.23 (0.33 %) | 5.82 | 1 627.01 | -35.51 |
| `FC-w30-q30-s1` | 24 / 1078 / 6 | 11 / 6 / 613 / 3 | 67.02 (4.18 %) | -119.60 | 1 690.64 | -35.51 |
| `FC-w30-q30-s3` | 1 / 1101 / 6 | 1 / 0 / 629 / 3 | 5.23 (0.33 %) | 0.00 | 1 632.84 | -35.51 |
| `FC-w30-q50-s1` | 50 / 1052 / 6 | 20 / 12 / 598 / 3 | 161.34 (10.07 %) | -252.09 | 1 728.80 | -35.51 |
| `FC-w30-q50-s3` | 2 / 1100 / 6 | 1 / 1 / 628 / 3 | 5.23 (0.33 %) | 5.82 | 1 627.01 | -35.51 |
| `PF-w15-q50-s1` | 20 / 1082 / 6 | 9 / 8 / 613 / 3 | 53.85 (3.36 %) | 83.36 | 1 500.85 | -35.51 |
| `PF-w15-q50-s3` | 1 / 1101 / 6 | 1 / 0 / 629 / 3 | 30.75 (1.92 %) | 0.00 | 1 607.31 | -35.51 |
| `PF-w30-q50-s1` | 20 / 1082 / 6 | 14 / 4 / 612 / 3 | 70.41 (4.39 %) | 44.40 | 1 523.25 | -35.51 |
| `PF-w30-q50-s3` | 3 / 1099 / 6 | 3 / 0 / 627 / 3 | 33.48 (2.09 %) | 0.00 | 1 604.58 | -35.51 |
| `QF-w15-q50-s1` | 71 / 1031 / 6 | 26 / 10 / 594 / 3 | 20.35 (1.27 %) | 33.81 | 1 583.90 | -35.51 |
| `QF-w15-q50-s3` | 3 / 1099 / 6 | 0 / 2 / 628 / 3 | 0.00 (0.00 %) | 43.28 | 1 594.78 | -35.51 |
| `QF-w30-q50-s1` | 89 / 1012 / 7 | 36 / 11 / 582 / 4 | 204.09 (12.74 %) | -114.69 | 1 543.29 | -30.14 |
| `QF-w30-q50-s3` | 8 / 1093 / 7 | 3 / 2 / 624 / 4 | 39.44 (2.46 %) | -198.95 | 1 792.20 | -30.14 |
| `ref-flat-w15-q30` | 318 / 784 / 6 | 180 / 4 / 446 / 3 | 634.58 (39.60 %) | -244.71 | 1 248.19 | -35.51 |
| `ref-flat-w15-q50` | 499 / 600 / 9 | 279 / 8 / 341 / 5 | 1 174.19 (73.27 %) | -430.83 | 886.46 | -27.28 |
| `ref-flat-w30-q30` | 294 / 808 / 6 | 170 / 7 / 453 / 3 | 857.67 (53.52 %) | -322.09 | 1 102.49 | -35.51 |
| `ref-flat-w30-q50` | 527 / 575 / 6 | 293 / 8 / 329 / 3 | 1 011.69 (63.13 %) | -454.06 | 1 080.43 | -35.51 |
| `ref-spike-w15-s1` | 238 / 857 / 13 | 118 / 17 / 493 / 5 | 422.91 (26.39 %) | -172.76 | 1 361.10 | -8.70 |
| `ref-spike-w15-s3` | 54 / 1047 / 7 | 29 / 7 / 593 / 4 | 97.25 (6.07 %) | -169.29 | 1 704.73 | -30.14 |
| `ref-spike-w30-s1` | 254 / 841 / 13 | 131 / 16 / 481 / 5 | 573.64 (35.80 %) | -188.71 | 1 226.31 | -8.70 |
| `ref-spike-w30-s3` | 63 / 1038 / 7 | 35 / 8 / 586 / 4 | 220.70 (13.77 %) | -224.11 | 1 636.10 | -30.14 |
| `ref-flattrue-w15` | 1092 / 0 / 16 | 626 / 0 / 0 / 7 | 1 603.01 (100.03 %) | 0.00 | 0.00 | -0.46 |
| `ref-flattrue-w30` | 1092 / 0 / 16 | 626 / 0 / 0 / 7 | 1 603.01 (100.03 %) | 0.00 | 0.00 | -0.46 |

### Month A: winners and losers inside each status for the loosest cell of each form

| flag cell | status | positions (% of month) | $ | winners n / $ | losers n / $ |
|---|---|---|---|---|---|
| `FC-w30-q50-s1` | all | 36 (4.74 %) | 272.57 | 28 / 392.81 | 8 / -120.24 |
| `FC-w30-q50-s1` | some | 6 (0.79 %) | 91.50 | 5 / 223.41 | 1 / -131.91 |
| `FC-w30-q50-s1` | none | 689 (90.78 %) | 2 060.26 | 512 / 5 355.32 | 177 / -3 295.06 |
| `FC-w30-q50-s1` | unclear | 28 (3.69 %) | 107.45 | 16 / 299.16 | 12 / -191.72 |
| `PF-w30-q50-s1` | all | 14 (1.84 %) | 22.56 | 10 / 67.42 | 4 / -44.86 |
| `PF-w30-q50-s1` | some | 2 (0.26 %) | -10.31 | 0 / 0.00 | 2 / -10.31 |
| `PF-w30-q50-s1` | none | 726 (95.65 %) | 2 527.46 | 540 / 6 008.14 | 186 / -3 480.68 |
| `PF-w30-q50-s1` | unclear | 17 (2.24 %) | -7.91 | 11 / 195.15 | 6 / -203.07 |
| `QF-w30-q50-s1` | all | 39 (5.14 %) | 158.99 | 30 / 445.88 | 9 / -286.89 |
| `QF-w30-q50-s1` | some | 8 (1.05 %) | 29.94 | 6 / 144.74 | 2 / -114.80 |
| `QF-w30-q50-s1` | none | 684 (90.12 %) | 2 621.49 | 508 / 5 424.41 | 176 / -2 802.92 |
| `QF-w30-q50-s1` | unclear | 28 (3.69 %) | -278.63 | 17 / 255.68 | 11 / -534.31 |

### Month B: winners and losers inside each status for the loosest cell of each form

| flag cell | status | positions (% of month) | $ | winners n / $ | losers n / $ |
|---|---|---|---|---|---|
| `FC-w30-q50-s1` | all | 20 (3.16 %) | 161.34 | 17 / 182.40 | 3 / -21.06 |
| `FC-w30-q50-s1` | some | 12 (1.90 %) | -252.09 | 3 / 155.20 | 9 / -407.29 |
| `FC-w30-q50-s1` | none | 598 (94.47 %) | 1 728.80 | 423 / 4 078.30 | 175 / -2 349.50 |
| `FC-w30-q50-s1` | unclear | 3 (0.47 %) | -35.51 | 0 / 0.00 | 3 / -35.51 |
| `PF-w30-q50-s1` | all | 14 (2.21 %) | 70.41 | 8 / 90.19 | 6 / -19.77 |
| `PF-w30-q50-s1` | some | 4 (0.63 %) | 44.40 | 4 / 44.40 | 0 / 0.00 |
| `PF-w30-q50-s1` | none | 612 (96.68 %) | 1 523.25 | 431 / 4 281.31 | 181 / -2 758.06 |
| `PF-w30-q50-s1` | unclear | 3 (0.47 %) | -35.51 | 0 / 0.00 | 3 / -35.51 |
| `QF-w30-q50-s1` | all | 36 (5.69 %) | 204.09 | 25 / 493.66 | 11 / -289.57 |
| `QF-w30-q50-s1` | some | 11 (1.74 %) | -114.69 | 3 / 228.47 | 8 / -343.16 |
| `QF-w30-q50-s1` | none | 582 (91.94 %) | 1 543.29 | 414 / 3 688.40 | 168 / -2 145.10 |
| `QF-w30-q50-s1` | unclear | 4 (0.63 %) | -30.14 | 1 / 5.37 | 3 / -35.51 |

### By coin: `FC-w30-q50-s1`, month A (54 coins; listed = coins with a position all / some flagged or unclear; the others hold only «none»)

| coin | source-fail | positions | $ | all n / $ | some n / $ | unclear n / $ |
|---|---|---|---|---|---|---|
| AGTUSDT |  | 25 | 595.40 | 3 / 47.15 | 2 / 118.83 | 0 / 0.00 |
| AKEUSDT |  | 24 | 194.88 | 3 / 1.87 | 1 / 95.95 | 0 / 0.00 |
| 1000RATSUSDT | yes | 3 | 104.04 | 2 / 89.98 | 0 / 0.00 | 0 / 0.00 |
| ARCUSDT |  | 5 | 86.66 | 2 / 45.82 | 0 / 0.00 | 0 / 0.00 |
| ICNTUSDT | yes | 6 | -37.63 | 1 / 36.18 | 0 / 0.00 | 0 / 0.00 |
| IRYSUSDT | yes | 8 | -13.69 | 1 / 20.50 | 0 / 0.00 | 0 / 0.00 |
| JCTUSDT |  | 9 | 35.05 | 1 / 11.97 | 1 / 2.26 | 0 / 0.00 |
| GTCUSDT |  | 12 | 33.11 | 1 / 14.19 | 0 / 0.00 | 0 / 0.00 |
| FOLKSUSDT | yes | 3 | 28.47 | 1 / 12.66 | 0 / 0.00 | 0 / 0.00 |
| APRUSDT |  | 2 | 17.30 | 1 / 11.29 | 0 / 0.00 | 0 / 0.00 |
| EPICUSDT |  | 12 | 47.68 | 2 / 10.39 | 0 / 0.00 | 0 / 0.00 |
| BLUAIUSDT |  | 4 | 8.82 | 2 / 9.71 | 0 / 0.00 | 0 / 0.00 |
| ARIAUSDT |  | 43 | -20.24 | 2 / 8.37 | 0 / 0.00 | 0 / 0.00 |
| ZEREBROUSDT |  | 1 | 8.27 | 1 / 8.27 | 0 / 0.00 | 0 / 0.00 |
| EVAAUSDT |  | 19 | 112.34 | 1 / 7.36 | 0 / 0.00 | 0 / 0.00 |
| TSTUSDT | yes | 1 | 6.37 | 0 / 0.00 | 1 / 6.37 | 0 / 0.00 |
| UAIUSDT |  | 18 | -60.44 | 2 / 5.49 | 0 / 0.00 | 0 / 0.00 |
| IDOLUSDT |  | 161 | 173.77 | 2 / 3.68 | 0 / 0.00 | 0 / 0.00 |
| KOMAUSDT |  | 5 | 37.20 | 1 / 1.86 | 0 / 0.00 | 0 / 0.00 |
| CYBERUSDT | yes | 15 | -4.53 | 1 / 0.22 | 0 / 0.00 | 0 / 0.00 |
| AINUSDT |  | 55 | 320.19 | 0 / 0.00 | 0 / 0.00 | 10 / -39.80 |
| BULLAUSDT |  | 38 | 409.01 | 0 / 0.00 | 0 / 0.00 | 6 / 40.94 |
| MITOUSDT | yes | 1 | 5.48 | 0 / 0.00 | 0 / 0.00 | 1 / 5.48 |
| PTBUSDT |  | 12 | -319.17 | 0 / 0.00 | 0 / 0.00 | 1 / -9.18 |
| QUSDT |  | 81 | 218.97 | 0 / 0.00 | 0 / 0.00 | 10 / 110.01 |
| ONUSDT |  | 6 | 17.76 | 1 / -0.82 | 0 / 0.00 | 0 / 0.00 |
| BTRUSDT |  | 28 | 89.76 | 1 / -2.09 | 0 / 0.00 | 0 / 0.00 |
| SIRENUSDT |  | 16 | 46.82 | 2 / -2.22 | 0 / 0.00 | 0 / 0.00 |
| NILUSDT |  | 1 | -3.65 | 1 / -3.65 | 0 / 0.00 | 0 / 0.00 |
| XANUSDT |  | 8 | 51.08 | 1 / -65.61 | 0 / 0.00 | 0 / 0.00 |
| LYNUSDT |  | 12 | -343.00 | 0 / 0.00 | 1 / -131.91 | 0 / 0.00 |

### By coin: `FC-w30-q50-s1`, month B (57 coins; listed = coins with a position all / some flagged or unclear; the others hold only «none»)

| coin | source-fail | positions | $ | all n / $ | some n / $ | unclear n / $ |
|---|---|---|---|---|---|---|
| BRUSDT |  | 16 | 469.71 | 1 / 21.31 | 1 / 63.80 | 0 / 0.00 |
| AKEUSDT |  | 87 | 89.52 | 4 / 21.30 | 2 / 53.37 | 0 / 0.00 |
| LYNUSDT |  | 16 | 221.49 | 3 / 48.04 | 1 / -3.42 | 0 / 0.00 |
| AGTUSDT |  | 6 | 55.13 | 1 / 16.11 | 0 / 0.00 | 0 / 0.00 |
| CLOUSDT |  | 1 | 14.77 | 1 / 14.77 | 0 / 0.00 | 0 / 0.00 |
| 1000RATSUSDT | yes | 4 | 46.88 | 1 / 12.56 | 0 / 0.00 | 0 / 0.00 |
| PROMPTUSDT | yes | 7 | 16.52 | 1 / 9.58 | 0 / 0.00 | 0 / 0.00 |
| MOVRUSDT | yes | 80 | 81.39 | 0 / 0.00 | 1 / 5.38 | 0 / 0.00 |
| ERAUSDT |  | 2 | 5.15 | 1 / 5.23 | 0 / 0.00 | 0 / 0.00 |
| TAUSDT | yes | 6 | 97.17 | 1 / 4.95 | 0 / 0.00 | 0 / 0.00 |
| SAGAUSDT |  | 66 | -190.49 | 1 / 1.85 | 0 / 0.00 | 0 / 0.00 |
| GUSDT |  | 1 | 0.75 | 1 / 0.75 | 0 / 0.00 | 0 / 0.00 |
| FOLKSUSDT | yes | 3 | 37.81 | 1 / 0.62 | 0 / 0.00 | 0 / 0.00 |
| 1000000BOBUSDT | yes | 3 | -17.16 | 0 / 0.00 | 0 / 0.00 | 1 / -25.40 |
| PUMPBTCUSDT | yes | 4 | 16.70 | 0 / 0.00 | 0 / 0.00 | 2 / -10.11 |
| SOLVUSDT |  | 6 | 19.08 | 1 / -4.98 | 0 / 0.00 | 0 / 0.00 |
| MUSDT | yes | 4 | -18.58 | 1 / -16.01 | 0 / 0.00 | 0 / 0.00 |
| LUMIAUSDT |  | 14 | -58.96 | 0 / 0.00 | 2 / -38.68 | 0 / 0.00 |
| MYXUSDT |  | 1 | -55.59 | 0 / 0.00 | 1 / -55.59 | 0 / 0.00 |
| AINUSDT |  | 27 | -0.48 | 0 / 0.00 | 2 / -59.07 | 0 / 0.00 |
| QUSDT |  | 46 | 159.25 | 1 / 25.26 | 2 / -217.89 | 0 / 0.00 |

### By coin: `FC-w15-q30-s3`, month A (54 coins; listed = coins with a position all / some flagged or unclear; the others hold only «none»)

| coin | source-fail | positions | $ | all n / $ | some n / $ | unclear n / $ |
|---|---|---|---|---|---|---|
| AINUSDT |  | 55 | 320.19 | 0 / 0.00 | 0 / 0.00 | 1 / 8.74 |
| BULLAUSDT |  | 38 | 409.01 | 0 / 0.00 | 0 / 0.00 | 3 / 2.48 |
| MITOUSDT | yes | 1 | 5.48 | 0 / 0.00 | 0 / 0.00 | 1 / 5.48 |
| PTBUSDT |  | 12 | -319.17 | 0 / 0.00 | 0 / 0.00 | 1 / -9.18 |
| QUSDT |  | 81 | 218.97 | 0 / 0.00 | 0 / 0.00 | 1 / 47.71 |

### By coin: `FC-w15-q30-s3`, month B (57 coins; listed = coins with a position all / some flagged or unclear; the others hold only «none»)

| coin | source-fail | positions | $ | all n / $ | some n / $ | unclear n / $ |
|---|---|---|---|---|---|---|
| ERAUSDT |  | 2 | 5.15 | 1 / 5.23 | 0 / 0.00 | 0 / 0.00 |
| 1000000BOBUSDT | yes | 3 | -17.16 | 0 / 0.00 | 0 / 0.00 | 1 / -25.40 |
| PUMPBTCUSDT | yes | 4 | 16.70 | 0 / 0.00 | 0 / 0.00 | 2 / -10.11 |

## Algorithm

1. The v6 gate binary (`/data/tk1125/trend-filter-v6/bin/alpha-wickfit`, md5 in `count/run.txt`) `regime` on the two parts with `count-cells.tsv` (18 cells of existing kinds `k1`, `c8`, `c8q`, with new parameters), `--k42 /data/bars/k42 --g42 /data/bars/k42`, the v6 month windows, `--e1 50`, no `--price-unknown-syms`; wall 7.2 s (A), 6.3 s (B), under `flock /data/p42-engine.lock`, `systemd-run`, `MemoryMax 40G`. No walk, no null.
2. `tools/p42/tk1125/flat_spikes_count.py` (glue: set membership and sums): flag = kept by every component cell; statuses by the gate's per-coin `unknown` counts; positions from the stored `ep` index; `$` from the stored lots, checked against the episodes (5e-3). Stage `counts` does not store the `$`; stage `money` ran after the commit that fixed the rule.

## Deviations from the spec text

* **Join key.** The spec § 8 said key (`sym`, `t_in`); the stored fills are not unique under it (several rungs fill at one print: the script stopped on «duplicate (sym, t_in)»), so the key is (`sym`, `t_in`, entry `level`), checked unique and equal between the stored fills and the gate's base fills (`base set equal`, both months). Fixed before the money stage; SPEC § 8 carries the corrected key.
* **No `--price-unknown-syms`** (named in the spec): the 25 source-fail coins read like the others (thresholds from `m42`, verdicts from ticks).
* **Not done:** the count with the newest minute excluded (`Sx`, FS1 proper: new feature, not built); EK4 / EK2; a null of any kind; the critic's reading.

## Weak points

1. One part per month (`r3-ph0`) of 16: a flagged set of 0 – 74 fills (the loosest cell: A 74, B 50); the other seven parts per month and the other base `r2` are not counted here.
2. The spikes of the centre form include the newest minute (the fill's own wick); FS1 proper excludes it and will flag fewer fills.
3. No chance reference: the position-share against $-share comparison is descriptive; whether a random set of 36 positions would hold 10 % of the $ is what R1 answers in the run (not run). The centre-flat-only rows show the money is concentrated in flat-centre moments anyway (§ Result 1), so a high $ share of a subset of them is not a surprise by itself.
4. `unclear` bounds, not splits (per-fill verdicts are not in the gate files).
5. `$` are net of the stored fee, in $ of the 500 $ lots; per-coin capital % are not applied (this is a split of the stored $, not a per-coin performance table).

## Development paths (В-282: a direction, not a closure)

* **What works:** the centre as the «flat» measure — 40 – 44 % of positions in centre-flat moments hold 71 – 73 % of the $ (A, B); with ≥ 1 earlier spike the set is small (3 – 5 % of positions) but on the position unit its $ share is above its position share in 7 of 8 readings (2.3 – 12.8 % of the month's $ against 1.6 – 4.7 % of the positions), **on the lot unit in 4 of 8** (A 3 of 4, B 1 of 4); the sign survives without the top 1 and top 3 coins at `FC-w30-q50-s1`.
* **Why it may not be separation:** every flat-centre moment already holds most of the $, and the conjunction is small; the effect of spikes beyond the flat is what R1 / R4 must answer.
* **Next:** the critic reads spec and count; EK4 + EK2; build `Sx` + FS1 – FS3, run step 0 (count with the newest minute excluded, all 16 parts) before any walk; then the registered run (≈ 3 – 4 min); size-up first as the first-order line (m − 1) × the flagged $ above (on the lot unit +216.47 $ in A at m = 2 for `FC-w30-q50-s1`: a model, not a walk; the +272.57 $ is the position-unit figure).

## Files

`SPEC.md` · `count-cells.tsv` (the 18 gate cells) · `count/` (`counts-{A,B}.csv`, `money-{A,B}.csv`, `coin-{A,B}.csv`, `loser-{A,B}.csv`, `run.txt`) · `tools/p42/tk1125/flat_spikes_count.py` · srv `/data/tk1125/flat-spikes/` (gate outputs, logs).
