# R4 facts (computed by wick_r4_analyse.py)

fills 1998, coins 56, net 275.7 $ (ex UAI 2836.3 $)
held > 120 s: 564 fills, -7934 $ | the rest: 1434 fills, 8210 $ (the critic's record: 564, -7 934 $, +8 210 $)
hold seconds: median of all 69.6, of the long 201, of the rest 48.2; p90 of all 240
episodes (60-s chain): 985; first fills held > 120 s: 221; fills of a long episode not first: 343
coins with >= 5 long and >= 5 rest FILLS: 19; with >= 5 long and >= 5 rest EPISODES: 12 (AGTUSDT, AINUSDT, AKEUSDT, BULLAUSDT, IDOLUSDT, LYNUSDT, PARTIUSDT, PTBUSDT, QUSDT, SIRENUSDT, TRUTHUSDT, UAIUSDT)
coins with at least one long fill: 37; long-held net by coin (top 6 negative): UAIUSDT -2923 $, QUSDT -1657 $, SIRENUSDT -608 $, LYNUSDT -513 $, IDOLUSDT -460 $, PTBUSDT -438 $
long-held fills of the 6 heaviest coins 339 of 564, their long-held net -5684 $ of -7934 $; UAI alone -2923 $
(the separation tables are re-read from the stored csv, not recomputed)

### episode level: the 10 features with the largest (coins in the pooled direction - coins in the opposite direction)
| feature | family | eligible | mean AUC | up | down | chance each way | p pooled | p net count | p family |
|---|---|---|---|---|---|---|---|---|---|
| reln_30 | speed | 12 | 0.601 | 4 | 0 | 0.3 | 0.010 | 0.000 | 0.007 |
| depth_pct | leg | 12 | 0.645 | 3 | 0 | 0.3 | 0.000 | 0.003 | 0.110 |
| reln_5 | speed | 12 | 0.532 | 2 | 0 | 0.3 | 0.360 | 0.017 | 0.743 |
| fade_n_5_30 | fade | 12 | 0.440 | 0 | 2 | 0.3 | 0.087 | 0.030 | 0.743 |
| dir_30 | flow | 12 | 0.448 | 0 | 2 | 0.3 | 0.093 | 0.030 | 0.743 |
| ap_1 | approach | 12 | 0.441 | 0 | 2 | 0.3 | 0.070 | 0.037 | 0.743 |
| u_1 | speed | 12 | 0.457 | 0 | 2 | 0.3 | 0.203 | 0.043 | 0.743 |
| fade_u_5_30 | fade | 12 | 0.422 | 0 | 2 | 0.3 | 0.023 | 0.043 | 0.743 |
| fade_peak | fade | 12 | 0.420 | 0 | 2 | 0.3 | 0.017 | 0.043 | 0.743 |
| fade_n_1_5 | fade | 12 | 0.450 | 0 | 2 | 0.3 | 0.170 | 0.060 | 0.743 |

### episode level, rank residual on depth removed: the 10 features with the largest (coins in the pooled direction - coins in the opposite direction)
| feature | family | eligible | mean AUC | up | down | chance each way | p pooled | p net count | p family |
|---|---|---|---|---|---|---|---|---|---|
| n_300 | speed | 12 | 0.455 | 0 | 3 | 0.3 | 0.193 | 0.000 | 0.140 |
| reln_30 | speed | 12 | 0.566 | 3 | 0 | 0.3 | 0.027 | 0.003 | 0.140 |
| reln_5 | speed | 12 | 0.525 | 2 | 0 | 0.3 | 0.483 | 0.027 | 0.787 |
| u_1 | speed | 12 | 0.421 | 0 | 2 | 0.3 | 0.030 | 0.033 | 0.787 |
| fade_peak | fade | 12 | 0.430 | 0 | 2 | 0.3 | 0.040 | 0.033 | 0.787 |
| u_300 | speed | 12 | 0.432 | 0 | 2 | 0.3 | 0.050 | 0.037 | 0.787 |
| fade_u_1_5 | fade | 12 | 0.466 | 0 | 2 | 0.3 | 0.347 | 0.037 | 0.787 |
| u_5 | speed | 12 | 0.407 | 0 | 2 | 0.3 | 0.000 | 0.040 | 0.787 |
| r10_pct | approach | 12 | 0.434 | 0 | 2 | 0.3 | 0.043 | 0.040 | 0.787 |
| n_1 | speed | 12 | 0.428 | 0 | 2 | 0.3 | 0.043 | 0.043 | 0.787 |

### episode level, rank residual on depth+share removed: the 10 features with the largest (coins in the pooled direction - coins in the opposite direction)
| feature | family | eligible | mean AUC | up | down | chance each way | p pooled | p net count | p family |
|---|---|---|---|---|---|---|---|---|---|
| n_1 | speed | 12 | 0.431 | 0 | 3 | 0.3 | 0.050 | 0.003 | 0.140 |
| reln_5 | speed | 12 | 0.530 | 3 | 0 | 0.3 | 0.430 | 0.007 | 0.140 |
| n_300 | speed | 12 | 0.435 | 0 | 3 | 0.3 | 0.053 | 0.017 | 0.140 |
| fade_u_1_5 | fade | 12 | 0.478 | 0 | 2 | 0.3 | 0.507 | 0.037 | 0.777 |
| ap_1 | approach | 12 | 0.437 | 0 | 2 | 0.3 | 0.057 | 0.037 | 0.777 |
| fade_peak | fade | 12 | 0.441 | 0 | 2 | 0.3 | 0.070 | 0.043 | 0.777 |
| u_1 | speed | 12 | 0.440 | 0 | 2 | 0.3 | 0.063 | 0.047 | 0.777 |
| reln_30 | speed | 12 | 0.546 | 2 | 0 | 0.3 | 0.187 | 0.050 | 0.777 |
| dir_1 | flow | 12 | 0.476 | 0 | 2 | 0.3 | 0.517 | 0.050 | 0.777 |
| u_300 | speed | 12 | 0.414 | 0 | 2 | 0.3 | 0.007 | 0.060 | 0.777 |

### fill level (fills of one episode are not independent: the shuffle null is too narrow here): the 10 features with the largest (coins in the pooled direction - coins in the opposite direction)
| feature | family | eligible | mean AUC | up | down | chance each way | p pooled | p net count | p family |
|---|---|---|---|---|---|---|---|---|---|
| reln_30 | speed | 19 | 0.636 | 8 | 0 | 0.5 | 0.000 | 0.000 | 0.000 |
| depth_V | leg | 19 | 0.609 | 7 | 0 | 0.5 | 0.000 | 0.000 | 0.000 |
| share_10_60 | approach | 19 | 0.388 | 0 | 6 | 0.5 | 0.000 | 0.000 | 0.000 |
| depth_pct | leg | 19 | 0.651 | 6 | 0 | 0.5 | 0.000 | 0.000 | 0.000 |
| rel_30 | speed | 19 | 0.598 | 6 | 1 | 0.5 | 0.000 | 0.000 | 0.003 |
| fade_u_5_30 | fade | 19 | 0.401 | 0 | 5 | 0.5 | 0.000 | 0.000 | 0.003 |
| dir_30 | flow | 19 | 0.421 | 0 | 5 | 0.5 | 0.000 | 0.000 | 0.003 |
| rel_1 | speed | 19 | 0.495 | 0 | 4 | 0.5 | 0.863 | 0.000 | 0.040 |
| fade_n_5_30 | fade | 19 | 0.407 | 0 | 4 | 0.5 | 0.000 | 0.000 | 0.040 |
| peak_age | fade | 19 | 0.572 | 4 | 0 | 0.5 | 0.000 | 0.000 | 0.040 |

### fill level, rank residual on depth removed (fills of one episode are not independent: the shuffle null is too narrow here): the 10 features with the largest (coins in the pooled direction - coins in the opposite direction)
| feature | family | eligible | mean AUC | up | down | chance each way | p pooled | p net count | p family |
|---|---|---|---|---|---|---|---|---|---|
| n_1 | speed | 19 | 0.426 | 1 | 8 | 0.5 | 0.000 | 0.000 | 0.000 |
| n_5 | speed | 19 | 0.435 | 1 | 8 | 0.5 | 0.007 | 0.000 | 0.000 |
| u_300 | speed | 19 | 0.436 | 1 | 8 | 0.5 | 0.003 | 0.000 | 0.000 |
| reln_30 | speed | 19 | 0.602 | 7 | 0 | 0.5 | 0.000 | 0.000 | 0.000 |
| u_1 | speed | 19 | 0.422 | 1 | 7 | 0.5 | 0.000 | 0.000 | 0.000 |
| n_300 | speed | 19 | 0.439 | 2 | 8 | 0.5 | 0.007 | 0.000 | 0.000 |
| rel_30 | speed | 19 | 0.572 | 6 | 0 | 0.5 | 0.000 | 0.000 | 0.000 |
| rng30 | approach | 19 | 0.466 | 0 | 6 | 0.5 | 0.140 | 0.000 | 0.000 |
| u_5 | speed | 19 | 0.411 | 1 | 6 | 0.5 | 0.000 | 0.000 | 0.003 |
| u_30 | speed | 19 | 0.432 | 1 | 6 | 0.5 | 0.000 | 0.000 | 0.003 |

### fill level, rank residual on depth+share removed (fills of one episode are not independent: the shuffle null is too narrow here): the 10 features with the largest (coins in the pooled direction - coins in the opposite direction)
| feature | family | eligible | mean AUC | up | down | chance each way | p pooled | p net count | p family |
|---|---|---|---|---|---|---|---|---|---|
| n_300 | speed | 19 | 0.418 | 1 | 8 | 0.5 | 0.000 | 0.000 | 0.000 |
| u_300 | speed | 19 | 0.424 | 1 | 8 | 0.5 | 0.000 | 0.000 | 0.000 |
| n_1 | speed | 19 | 0.446 | 0 | 5 | 0.5 | 0.030 | 0.000 | 0.003 |
| u_1 | speed | 19 | 0.432 | 0 | 5 | 0.5 | 0.003 | 0.000 | 0.003 |
| n_5 | speed | 19 | 0.454 | 1 | 6 | 0.5 | 0.070 | 0.000 | 0.003 |
| u_5 | speed | 19 | 0.421 | 1 | 6 | 0.5 | 0.000 | 0.000 | 0.003 |
| u_30 | speed | 19 | 0.423 | 0 | 5 | 0.5 | 0.000 | 0.000 | 0.003 |
| reln_5 | speed | 19 | 0.573 | 6 | 1 | 0.5 | 0.000 | 0.000 | 0.003 |
| n_30 | speed | 19 | 0.445 | 0 | 4 | 0.5 | 0.030 | 0.000 | 0.040 |
| reln_30 | speed | 19 | 0.579 | 5 | 1 | 0.5 | 0.000 | 0.000 | 0.040 |
the UAI 08.11 01:15-01:40 UTC stack: 10 fills, -1569 $, their hold seconds median 783, long-held 10

### filter cells: 216 on the base (36 scale-free features x hi / lo x q 10 / 20 / 30 %) + 198 on top of the depth <= 10 V gate; base: 1998 fills, largest dd 53.6 % (ex-UAI coins 22.6 %), long-held share 28.2 %, net 276 $, ex-UAI 2836 $
controls (the gates the spec carries; my machinery against the critic's record 1.3):
- control approach share >= 0.2: kept 1737, largest dd 16.9 % (ex-UAI coins 16.9 %), ex-UAI money 122 %, UAI -4.4 %, refused long 142 (lift 1.93), cut 47 % of the long-held loss, gave up 9 % of the rest's profit
- control approach share >= 0.33: kept 1357, largest dd 13.7 % (ex-UAI coins 13.7 %), ex-UAI money 91 %, UAI -1.2 %, refused long 266 (lift 1.47), cut 63 % of the long-held loss, gave up 34 % of the rest's profit
- control depth <= 10 V: kept 1794, largest dd 20.7 % (ex-UAI coins 20.7 %), ex-UAI money 95 %, UAI -5.6 %, refused long 143 (lift 2.48), cut 36 % of the long-held loss, gave up 9 % of the rest's profit
- control depth <= 15 V: kept 1919, largest dd 20.7 % (ex-UAI coins 20.7 %), ex-UAI money 103 %, UAI -14.9 %, refused long 69 (lift 3.09), cut 26 % of the long-held loss, gave up 2 % of the rest's profit
- control wick age <= 6 h: kept 722, largest dd 7.6 % (ex-UAI coins 7.6 %), ex-UAI money 67 %, UAI 1.6 %, refused long 366 (lift 1.02), cut 88 % of the long-held loss, gave up 64 % of the rest's profit

cells on the base: 216; keep >= 90 % of the ex-UAI money: 88; 'different' by the pre-written rule (among all): 0
| cell | refused | refused long (of 564) | lift (random p95) | cut % of the long loss (without the UAI stack) | gave up % of the rest profit | ex-UAI money % | largest dd % (ex-UAI coins) | UAI % (stack fills refused of 10) | above30 / below30 | diff30 exUAI / ex6 | dd beats random % |
|---|---|---|---|---|---|---|---|---|---|---|---|
| ap_1 lo 30% | 601 | 210 | 1.24 (1.09) | 51 (40) | 18 | 101 | 14.7 (14.7) | -0.7 (9) | 2 / 2 | -1 / -1 | 100 |
| fade_peak lo 20% | 402 | 155 | 1.37 (1.13) | 46 (35) | 18 | 95 | 15.6 (15.6) | -4.0 (9) | 2 / 0 | 1 / 0 | 100 |
| rel_1 lo 30% | 601 | 164 | 0.97 (1.09) | 47 (36) | 20 | 106 | 15.9 (14.6) | -12.4 (9) | 2 / 2 | -1 / -1 | 100 |
| ap_5 lo 20% | 400 | 152 | 1.35 (1.13) | 40 (27) | 11 | 109 | 16.1 (16.1) | -11.2 (9) | 2 / 0 | 1 / 1 | 100 |
| share_10_60 lo 30% | 600 | 251 | 1.48 (1.09) | 61 (52) | 31 | 93 | 16.1 (16.1) | -1.2 (10) | 3 / 2 | 0 / -1 | 100 |
| ap_5 lo 30% | 600 | 182 | 1.07 (1.09) | 45 (33) | 16 | 103 | 16.2 (16.2) | -7.9 (9) | 1 / 1 | -1 / 0 | 100 |
| ap_5 lo 10% | 205 | 102 | 1.76 (1.19) | 34 (20) | 6 | 109 | 16.5 (16.5) | -11.8 (9) | 1 / 0 | 0 / 0 | 100 |
| reln_1 lo 30% | 600 | 140 | 0.83 (1.09) | 42 (30) | 20 | 94 | 16.7 (15.8) | -13.8 (9) | 1 / 1 | -1 / 0 | 100 |
| fade_u_5_30 lo 10% | 201 | 102 | 1.80 (1.19) | 36 (22) | 9 | 98 | 16.8 (16.8) | -7.9 (9) | 2 / 0 | 1 / 0 | 100 |
| share_10_60 lo 10% | 200 | 126 | 2.23 (1.19) | 41 (29) | 5 | 125 | 16.9 (16.9) | -7.7 (9) | 2 / 0 | 1 / 0 | 100 |
| rel_1 lo 20% | 400 | 122 | 1.08 (1.13) | 42 (29) | 12 | 118 | 18.0 (14.6) | -14.5 (9) | 2 / 0 | 1 / 0 | 100 |
| share_10_60 lo 20% | 400 | 185 | 1.64 (1.13) | 53 (43) | 18 | 113 | 18.7 (18.7) | -4.3 (9) | 3 / 1 | 1 / 0 | 100 |

cells on top of depth <= 10 V (the reference: dd 20.7 %, ex-UAI 95 %): 198; keep >= 90 % of the ex-UAI money: 58; 'different' by the pre-written rule (among all): 0
| cell | refused | refused long (of 564) | lift (random p95) | cut % of the long loss (without the UAI stack) | gave up % of the rest profit | ex-UAI money % | largest dd % (ex-UAI coins) | UAI % (stack fills refused of 10) | above30 / below30 | diff30 exUAI / ex6 | dd beats random % |
|---|---|---|---|---|---|---|---|---|---|---|---|
| ap_1 lo 30% | on depth<=10V | 742 | 296 | 1.21 (nan) | 59 (49) | 25 | 101 | 13.5 (13.5) | 0.4 (10) | 2 / 1 | 0 / 0 | nan |
| ap_1 lo 20% | on depth<=10V | 564 | 258 | 1.36 (nan) | 56 (45) | 22 | 100 | 13.9 (13.9) | 0.7 (10) | 2 / 0 | 1 / 0 | nan |
| rel_1 lo 20% | on depth<=10V | 563 | 219 | 0.90 (nan) | 54 (43) | 20 | 106 | 14.3 (14.3) | -1.0 (10) | 2 / 1 | 0 / 0 | nan |
| rel_1 lo 30% | on depth<=10V | 742 | 248 | 0.83 (nan) | 58 (47) | 27 | 96 | 14.3 (14.3) | -1.1 (10) | 2 / 2 | -1 / -1 | nan |
| fade_peak lo 20% | on depth<=10V | 563 | 253 | 1.31 (nan) | 56 (45) | 26 | 91 | 14.3 (14.3) | -1.3 (10) | 2 / 0 | 1 / 0 | nan |
| ap_5 lo 30% | on depth<=10V | 744 | 250 | 0.84 (nan) | 51 (39) | 24 | 92 | 14.5 (14.5) | -4.3 (10) | 1 / 1 | -1 / 0 | nan |
| fade_peak lo 10% | on depth<=10V | 385 | 203 | 1.41 (nan) | 49 (36) | 15 | 104 | 15.0 (15.0) | -1.5 (10) | 2 / 0 | 1 / 0 | nan |
| ap_5 lo 10% | on depth<=10V | 384 | 197 | 1.28 (nan) | 44 (31) | 15 | 98 | 15.0 (15.0) | -3.7 (10) | 1 / 0 | 0 / 0 | nan |
| ap_5 lo 20% | on depth<=10V | 563 | 236 | 1.10 (nan) | 48 (36) | 19 | 98 | 15.1 (15.1) | -3.7 (10) | 2 / 0 | 1 / 1 | nan |
| rel_1 lo 10% | on depth<=10V | 384 | 185 | 0.99 (nan) | 48 (35) | 13 | 107 | 15.4 (15.4) | -1.0 (10) | 1 / 1 | -1 / 0 | nan |
| fade_n_30_300 lo 30% | on depth<=10V | 742 | 231 | 0.70 (nan) | 59 (49) | 27 | 98 | 15.4 (15.4) | -1.0 (10) | 4 / 2 | 1 / 1 | nan |
| r10_pct lo 30% | on depth<=10V | 743 | 234 | 0.72 (nan) | 51 (39) | 18 | 110 | 15.8 (15.8) | -6.0 (10) | 3 / 1 | 1 / 1 | nan |

### the best cell of each family on the base by the same rule (>= 90 % ex-UAI money, then the lowest largest drawdown)
- speed: rel_1 lo 30%: refused 601 (long 164, lift 0.97), cut 47 % of the long loss, gave up 20 % of the rest profit, ex-UAI money 106 %, largest dd 15.9 % (14.6 without UAI; base 53.6 / 22.6), above30 / below30 2 / 2, different: no
- fade: fade_peak lo 20%: refused 402 (long 155, lift 1.37), cut 46 % of the long loss, gave up 18 % of the rest profit, ex-UAI money 95 %, largest dd 15.6 % (15.6 without UAI; base 53.6 / 22.6), above30 / below30 2 / 0, different: no
- repeat: rep_5 lo 20%: refused 400 (long 114, lift 1.01), cut 41 % of the long loss, gave up 14 % of the rest profit, ex-UAI money 96 %, largest dd 22.6 % (22.6 without UAI; base 53.6 / 22.6), above30 / below30 1 / 2, different: no
- flow: dir_1 lo 20%: refused 397 (long 132, lift 1.18), cut 34 % of the long loss, gave up 16 % of the rest profit, ex-UAI money 93 %, largest dd 23.0 % (16.0 without UAI; base 53.6 / 22.6), above30 / below30 1 / 0, different: no
- approach: ap_1 lo 30%: refused 601 (long 210, lift 1.24), cut 51 % of the long loss, gave up 18 % of the rest profit, ex-UAI money 101 %, largest dd 14.7 % (14.7 without UAI; base 53.6 / 22.6), above30 / below30 2 / 2, different: no
- leg: depth_V hi 10%: refused 200 (long 142, lift 2.52), cut 36 % of the long loss, gave up 8 % of the rest profit, ex-UAI money 97 %, largest dd 20.7 % (20.7 without UAI; base 53.6 / 22.6), above30 / below30 1 / 0, different: no
- old: rung lo 20%: refused 646 (long 169, lift 0.93), cut 26 % of the long loss, gave up 25 % of the rest profit, ex-UAI money 91 %, largest dd 47.7 % (16.6 without UAI; base 53.6 / 22.6), above30 / below30 1 / 1, different: no

### the owner's three reactions and the leg, each feature on its own: the separation (fill and episode level, raw) and the filter cell on the side where the long-held fills concentrate (q 10 / 20 / 30 %; money against the base; the base cut / given-up shares are of -7 934 $ and +8 210 $)
| feature | family | episode: AUC / up / down of 12 | fill: AUC / up / down of 19 | side | q | refused (long) | lift | cut % of the long loss (without the UAI stack) | gave up % of the rest profit | ex-UAI money % | largest dd % | UAI % (stack refused) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| reln_30 | speed | 0.60 / 4 / 0 | 0.64 / 8 / 0 | hi | 10 | 200 (127) | 2.25 | 25 (21) | 14 | 78 | 24.6 | -22.3 (4) |
| reln_30 | speed | 0.60 / 4 / 0 | 0.64 / 8 / 0 | hi | 20 | 400 (204) | 1.81 | 42 (27) | 28 | 56 | 26.1 | -5.5 (10) |
| reln_30 | speed | 0.60 / 4 / 0 | 0.64 / 8 / 0 | hi | 30 | 600 (276) | 1.63 | 49 (36) | 41 | 36 | 25.2 | -4.9 (10) |
| reln_5 | speed | 0.53 / 2 / 0 | 0.55 / 3 / 2 | hi | 10 | 200 (99) | 1.75 | 10 (11) | 14 | 80 | 49.5 | -47.5 (1) |
| reln_5 | speed | 0.53 / 2 / 0 | 0.55 / 3 / 2 | hi | 20 | 400 (160) | 1.42 | 16 (18) | 29 | 58 | 49.6 | -48.6 (1) |
| reln_5 | speed | 0.53 / 2 / 0 | 0.55 / 3 / 2 | hi | 30 | 600 (227) | 1.34 | 21 (24) | 42 | 29 | 48.2 | -47.5 (1) |
| rel_30 | speed | 0.57 / 2 / 1 | 0.60 / 6 / 1 | hi | 10 | 200 (116) | 2.05 | 23 (17) | 13 | 80 | 26.3 | -24.1 (5) |
| rel_30 | speed | 0.57 / 2 / 1 | 0.60 / 6 / 1 | hi | 20 | 400 (188) | 1.66 | 32 (28) | 29 | 52 | 25.9 | -21.2 (5) |
| rel_30 | speed | 0.57 / 2 / 1 | 0.60 / 6 / 1 | hi | 30 | 601 (265) | 1.56 | 49 (36) | 43 | 34 | 21.8 | -6.7 (10) |
| rel_1 | speed | 0.47 / 0 / 2 | 0.50 / 0 / 4 | lo | 10 | 200 (55) | 0.97 | 17 (10) | 6 | 95 | 33.8 | -31.5 (4) |
| rel_1 | speed | 0.47 / 0 / 2 | 0.50 / 0 / 4 | lo | 20 | 400 (122) | 1.08 | 42 (29) | 12 | 118 | 18.0 | -14.5 (9) |
| rel_1 | speed | 0.47 / 0 / 2 | 0.50 / 0 / 4 | lo | 30 | 601 (164) | 0.97 | 47 (36) | 20 | 106 | 15.9 | -12.4 (9) |
| fade_n_5_30 | fade | 0.44 / 0 / 2 | 0.41 / 0 / 4 | lo | 10 | 200 (106) | 1.88 | 31 (15) | 12 | 73 | 18.8 | -7.3 (9) |
| fade_n_5_30 | fade | 0.44 / 0 / 2 | 0.41 / 0 / 4 | lo | 20 | 400 (169) | 1.50 | 44 (32) | 23 | 76 | 17.0 | -5.1 (9) |
| fade_n_5_30 | fade | 0.44 / 0 / 2 | 0.41 / 0 / 4 | lo | 30 | 600 (233) | 1.38 | 56 (47) | 31 | 77 | 17.0 | -0.3 (9) |
| fade_u_5_30 | fade | 0.42 / 0 / 2 | 0.40 / 0 / 5 | lo | 10 | 201 (102) | 1.80 | 36 (22) | 9 | 98 | 16.8 | -7.9 (9) |
| fade_u_5_30 | fade | 0.42 / 0 / 2 | 0.40 / 0 / 5 | lo | 20 | 400 (169) | 1.50 | 47 (36) | 21 | 88 | 16.9 | -4.8 (9) |
| fade_u_5_30 | fade | 0.42 / 0 / 2 | 0.40 / 0 / 5 | lo | 30 | 600 (230) | 1.36 | 55 (46) | 31 | 85 | 16.8 | -5.4 (9) |
| fade_n_1_5 | fade | 0.45 / 0 / 2 | 0.46 / 2 / 4 | lo | 10 | 200 (70) | 1.24 | 7 (9) | 8 | 89 | 47.8 | -45.5 (0) |
| fade_n_1_5 | fade | 0.45 / 0 / 2 | 0.46 / 2 / 4 | lo | 20 | 400 (142) | 1.26 | 30 (25) | 14 | 86 | 22.7 | -19.3 (5) |
| fade_n_1_5 | fade | 0.45 / 0 / 2 | 0.46 / 2 / 4 | lo | 30 | 600 (201) | 1.19 | 49 (38) | 26 | 81 | 16.6 | -5.4 (9) |
| fade_u_1_5 | fade | 0.45 / 0 / 2 | 0.46 / 1 / 4 | lo | 10 | 202 (73) | 1.28 | 18 (12) | 7 | 95 | 33.8 | -31.5 (4) |
| fade_u_1_5 | fade | 0.45 / 0 / 2 | 0.46 / 1 / 4 | lo | 20 | 400 (142) | 1.26 | 32 (29) | 15 | 96 | 27.3 | -22.0 (4) |
| fade_u_1_5 | fade | 0.45 / 0 / 2 | 0.46 / 1 / 4 | lo | 30 | 600 (198) | 1.17 | 47 (36) | 26 | 76 | 16.4 | -5.0 (9) |
| fade_peak | fade | 0.42 / 0 / 2 | 0.43 / 1 / 5 | lo | 10 | 200 (88) | 1.56 | 28 (24) | 6 | 107 | 24.0 | -20.7 (4) |
| fade_peak | fade | 0.42 / 0 / 2 | 0.43 / 1 / 5 | lo | 20 | 402 (155) | 1.37 | 46 (35) | 18 | 95 | 15.6 | -4.0 (9) |
| fade_peak | fade | 0.42 / 0 / 2 | 0.43 / 1 / 5 | lo | 30 | 602 (214) | 1.26 | 51 (41) | 30 | 72 | 16.2 | -3.2 (9) |
| peak_age | fade | 0.54 / 1 / 0 | 0.57 / 4 / 0 | hi | 10 | 208 (64) | 1.09 | 7 (9) | 13 | 75 | 49.3 | -47.2 (0) |
| peak_age | fade | 0.54 / 1 / 0 | 0.57 / 4 / 0 | hi | 20 | 406 (145) | 1.27 | 38 (24) | 22 | 68 | 24.3 | -8.8 (9) |
| peak_age | fade | 0.54 / 1 / 0 | 0.57 / 4 / 0 | hi | 30 | 642 (234) | 1.29 | 53 (43) | 36 | 66 | 16.3 | -7.1 (9) |
| rep_5 | repeat | 0.54 / 1 / 0 | 0.54 / 2 / 1 | hi | 10 | 201 (89) | 1.57 | 19 (24) | 21 | 93 | 53.6 | -51.2 (0) |
| rep_5 | repeat | 0.54 / 1 / 0 | 0.54 / 2 / 1 | hi | 20 | 400 (156) | 1.38 | 28 (35) | 34 | 80 | 53.6 | -51.2 (0) |
| rep_5 | repeat | 0.54 / 1 / 0 | 0.54 / 2 / 1 | hi | 30 | 600 (215) | 1.27 | 33 (41) | 44 | 65 | 53.6 | -51.2 (0) |
| rep_30 | repeat | 0.57 / 1 / 0 | 0.55 / 3 / 1 | hi | 10 | 200 (85) | 1.51 | 22 (27) | 23 | 95 | 53.6 | -51.2 (0) |
| rep_30 | repeat | 0.57 / 1 / 0 | 0.55 / 3 / 1 | hi | 20 | 400 (167) | 1.48 | 26 (33) | 35 | 74 | 53.6 | -51.2 (0) |
| rep_30 | repeat | 0.57 / 1 / 0 | 0.55 / 3 / 1 | hi | 30 | 600 (241) | 1.42 | 33 (41) | 46 | 54 | 50.8 | -48.4 (0) |
| top_30 | repeat | 0.54 / 0 / 1 | 0.48 / 2 / 5 | lo | 10 | 201 (71) | 1.25 | 27 (19) | 10 | 85 | 22.6 | -17.0 (6) |
| top_30 | repeat | 0.54 / 0 / 1 | 0.48 / 2 / 5 | lo | 20 | 401 (135) | 1.19 | 32 (26) | 18 | 78 | 22.3 | -17.4 (6) |
| top_30 | repeat | 0.54 / 0 / 1 | 0.48 / 2 / 5 | lo | 30 | 600 (198) | 1.17 | 41 (36) | 26 | 71 | 20.4 | -13.7 (6) |
| repu_30 | repeat | 0.54 / 0 / 0 | 0.52 / 4 / 1 | hi | 10 | 200 (75) | 1.33 | 22 (27) | 25 | 88 | 53.6 | -51.2 (0) |
| repu_30 | repeat | 0.54 / 0 / 0 | 0.52 / 4 / 1 | hi | 20 | 400 (159) | 1.41 | 26 (33) | 35 | 72 | 53.6 | -51.3 (0) |
| repu_30 | repeat | 0.54 / 0 / 0 | 0.52 / 4 / 1 | hi | 30 | 601 (232) | 1.37 | 33 (42) | 47 | 52 | 50.8 | -47.8 (0) |
| dir_30 | flow | 0.45 / 0 / 2 | 0.42 / 0 / 5 | lo | 10 | 200 (73) | 1.29 | 17 (22) | 7 | 110 | 43.0 | -40.6 (0) |
| dir_30 | flow | 0.45 / 0 / 2 | 0.42 / 0 / 5 | lo | 20 | 401 (132) | 1.17 | 23 (29) | 19 | 95 | 44.1 | -41.7 (0) |
| dir_30 | flow | 0.45 / 0 / 2 | 0.42 / 0 / 5 | lo | 30 | 604 (204) | 1.20 | 48 (47) | 30 | 97 | 26.5 | -23.5 (5) |
| dir_5 | flow | 0.45 / 0 / 1 | 0.42 / 2 / 6 | lo | 10 | 202 (92) | 1.61 | 18 (10) | 5 | 105 | 34.5 | -33.2 (5) |
| dir_5 | flow | 0.45 / 0 / 1 | 0.42 / 2 / 6 | lo | 20 | 401 (149) | 1.32 | 40 (27) | 19 | 81 | 13.9 | -8.0 (9) |
| dir_5 | flow | 0.45 / 0 / 1 | 0.42 / 2 / 6 | lo | 30 | 600 (204) | 1.20 | 49 (38) | 30 | 70 | 13.8 | -6.6 (9) |
| ap_1 | approach | 0.44 / 0 / 2 | 0.46 / 1 / 5 | lo | 10 | 200 (104) | 1.84 | 28 (23) | 8 | 105 | 25.8 | -21.9 (5) |
| ap_1 | approach | 0.44 / 0 / 2 | 0.46 / 1 / 5 | lo | 20 | 400 (157) | 1.39 | 37 (34) | 14 | 99 | 19.5 | -15.7 (5) |
| ap_1 | approach | 0.44 / 0 / 2 | 0.46 / 1 / 5 | lo | 30 | 601 (210) | 1.24 | 51 (40) | 18 | 101 | 14.7 | -0.7 (9) |
| ap_5 | approach | 0.48 / 0 / 1 | 0.47 / 0 / 3 | lo | 10 | 205 (102) | 1.76 | 34 (20) | 6 | 109 | 16.5 | -11.8 (9) |
| ap_5 | approach | 0.48 / 0 / 1 | 0.47 / 0 / 3 | lo | 20 | 400 (152) | 1.35 | 40 (27) | 11 | 109 | 16.1 | -11.2 (9) |
| ap_5 | approach | 0.48 / 0 / 1 | 0.47 / 0 / 3 | lo | 30 | 600 (182) | 1.07 | 45 (33) | 16 | 103 | 16.2 | -7.9 (9) |
| ap_30 | approach | 0.51 / 0 / 0 | 0.51 / 1 / 2 | hi | 10 | 200 (93) | 1.65 | 30 (25) | 25 | 61 | 25.9 | -22.1 (5) |
| ap_30 | approach | 0.51 / 0 / 0 | 0.51 / 1 / 2 | hi | 20 | 400 (172) | 1.52 | 40 (38) | 42 | 42 | 26.1 | -22.9 (5) |
| ap_30 | approach | 0.51 / 0 / 0 | 0.51 / 1 / 2 | hi | 30 | 601 (225) | 1.33 | 48 (48) | 57 | 21 | 26.1 | -22.9 (5) |
| gap_pct | approach | 0.55 / 1 / 0 | 0.48 / 4 / 4 | lo | 10 | 200 (54) | 0.96 | 5 (7) | 4 | 105 | 54.3 | -51.7 (0) |
| gap_pct | approach | 0.55 / 1 / 0 | 0.48 / 4 / 4 | lo | 20 | 400 (93) | 0.82 | 11 (12) | 8 | 102 | 50.1 | -47.5 (1) |
| gap_pct | approach | 0.55 / 1 / 0 | 0.48 / 4 / 4 | lo | 30 | 600 (130) | 0.77 | 20 (23) | 13 | 106 | 46.8 | -44.3 (1) |
| rng30 | approach | 0.57 / 1 / 0 | 0.55 / 2 / 1 | hi | 10 | 200 (108) | 1.91 | 33 (29) | 23 | 75 | 25.9 | -21.7 (5) |
| rng30 | approach | 0.57 / 1 / 0 | 0.55 / 2 / 1 | hi | 20 | 400 (177) | 1.57 | 45 (44) | 42 | 50 | 22.0 | -19.6 (5) |
| rng30 | approach | 0.57 / 1 / 0 | 0.55 / 2 / 1 | hi | 30 | 600 (244) | 1.44 | 52 (53) | 57 | 22 | 20.5 | -17.7 (5) |
| share_10_60 | approach | 0.44 / 0 / 1 | 0.39 / 0 / 6 | lo | 10 | 200 (126) | 2.23 | 41 (29) | 5 | 125 | 16.9 | -7.7 (9) |
| share_10_60 | approach | 0.44 / 0 / 1 | 0.39 / 0 / 6 | lo | 20 | 400 (185) | 1.64 | 53 (43) | 18 | 113 | 18.7 | -4.3 (9) |
| share_10_60 | approach | 0.44 / 0 / 1 | 0.39 / 0 / 6 | lo | 30 | 600 (251) | 1.48 | 61 (52) | 31 | 93 | 16.1 | -1.2 (10) |
| depth_pct | leg | 0.64 / 3 / 0 | 0.65 / 6 / 0 | hi | 10 | 200 (138) | 2.44 | 33 (35) | 19 | 88 | 27.6 | -22.8 (3) |
| depth_pct | leg | 0.64 / 3 / 0 | 0.65 / 6 / 0 | hi | 20 | 400 (233) | 2.06 | 55 (44) | 40 | 51 | 20.7 | -1.6 (10) |
| depth_pct | leg | 0.64 / 3 / 0 | 0.65 / 6 / 0 | hi | 30 | 600 (303) | 1.79 | 65 (56) | 57 | 27 | 21.4 | -1.3 (10) |
| depth_V | leg | 0.59 / 1 / 0 | 0.61 / 7 / 0 | hi | 10 | 200 (142) | 2.52 | 36 (20) | 8 | 97 | 20.7 | -5.6 (10) |
| depth_V | leg | 0.59 / 1 / 0 | 0.61 / 7 / 0 | hi | 20 | 400 (231) | 2.05 | 47 (34) | 22 | 81 | 20.8 | -2.1 (10) |
| depth_V | leg | 0.59 / 1 / 0 | 0.61 / 7 / 0 | hi | 30 | 600 (301) | 1.78 | 63 (54) | 35 | 84 | 17.9 | -0.2 (10) |
| v_pct | leg | 0.55 / 0 / 0 | 0.53 / 1 / 1 | hi | 10 | 201 (86) | 1.52 | 15 (19) | 21 | 80 | 51.5 | -49.7 (0) |
| v_pct | leg | 0.55 / 0 / 0 | 0.53 / 1 / 1 | hi | 20 | 400 (147) | 1.30 | 21 (26) | 40 | 36 | 49.2 | -46.6 (0) |
| v_pct | leg | 0.55 / 0 / 0 | 0.53 / 1 / 1 | hi | 30 | 600 (215) | 1.27 | 34 (43) | 55 | 23 | 45.3 | -42.8 (0) |

### how much does a random refusal of the same size do? (300 random refusals per size, all fills)
- refuse 10 % at random: lift p5 / p50 / p95 = 0.85 / 1.01 / 1.19; largest dd p5 / p50 / p95 = 41.5 / 48.9 / 53.6 %; ex-UAI money p5 / p50 / p95 = 79 / 89 / 102 %; largest dd of the coins without UAI p5 / p50 / p95 = 16.3 / 21.0 / 24.8 %
- refuse 20 % at random: lift p5 / p50 / p95 = 0.89 / 1.01 / 1.13; largest dd p5 / p50 / p95 = 35.2 / 43.6 / 50.1 %; ex-UAI money p5 / p50 / p95 = 65 / 81 / 95 %; largest dd of the coins without UAI p5 / p50 / p95 = 14.4 / 18.6 / 23.9 %
- refuse 30 % at random: lift p5 / p50 / p95 = 0.90 / 1.00 / 1.09; largest dd p5 / p50 / p95 = 28.6 / 37.2 / 45.6 %; ex-UAI money p5 / p50 / p95 = 53 / 70 / 88 %; largest dd of the coins without UAI p5 / p50 / p95 = 12.1 / 16.7 / 23.6 %
- cells of q 10 % with lift above the random p95: 36 of 72 (chance about 4); with a lower largest dd than 95 % of the random refusals: 26
- cells of q 20 % with lift above the random p95: 35 of 72 (chance about 4); with a lower largest dd than 95 % of the random refusals: 29
- cells of q 30 % with lift above the random p95: 32 of 72 (chance about 4); with a lower largest dd than 95 % of the random refusals: 29

### attack 1: the two halves of the month (14.10 - 29.10 / 30.10 - 13.11 UTC): the lift of the best cells in each half
cells with lift > 1.2 in BOTH halves: 49 of 216; with lift > 1.2 in all fills: 87; the same count of cells whose lift is < 0.83 (the opposite way) in both halves: 20
top by the smaller of the two halves: depth_V hi 10% 2.30/2.73; share_10_60 lo 10% 2.08/2.38; depth_pct hi 10% 1.98/3.06; depth_V hi 20% 1.87/2.21; fade_u_5_30 lo 10% 1.81/1.81; ap_5 lo 10% 1.77/1.83

### attack 2: the label threshold (episode level, pooled mean AUC of the top features, eligible coins as in the base label)
- hold > 60 s: reln_30 AUC 0.512 up 3 down 0 of 18; depth_pct AUC 0.552 up 4 down 0 of 18; reln_5 AUC 0.526 up 1 down 1 of 18; fade_n_5_30 AUC 0.513 up 1 down 0 of 18; dir_30 AUC 0.542 up 0 down 0 of 18; ap_1 AUC 0.497 up 0 down 2 of 18
- hold > 120 s: reln_30 AUC 0.601 up 4 down 0 of 12; depth_pct AUC 0.645 up 3 down 0 of 12; reln_5 AUC 0.532 up 2 down 0 of 12; fade_n_5_30 AUC 0.440 up 0 down 2 of 12; dir_30 AUC 0.447 up 0 down 2 of 12; ap_1 AUC 0.441 up 0 down 2 of 12
- hold > 300 s: reln_30 AUC 0.604 up 0 down 0 of 3; depth_pct AUC 0.614 up 1 down 0 of 3; reln_5 AUC 0.495 up 1 down 1 of 3; fade_n_5_30 AUC 0.462 up 0 down 1 of 3; dir_30 AUC 0.436 up 0 down 1 of 3; ap_1 AUC 0.456 up 0 down 0 of 3

### attack 3: the stack. rung 0 of the first fill, share of long fills by the fill's place in its episode
           fills  long_share      usd
pos_in_ep                            
0            985       0.224  215.264
1            495       0.297   95.684
2            265       0.328  276.345
3            133       0.368  342.123
4            120       0.500 -653.685

### attack 4: the clock. The label 'held over 120 s' is a TIME: a slow tape stretches every hold. The same separation with the label 'the fill ends at a loss' (net < 0; first fill of the episode / every fill), raw features, B = 150
- episode level, label net < 0, eligible coins 18: u_300 AUC 0.54 up 3 down 0 p_family 0.34; age_h AUC 0.57 up 2 down 0 p_family 0.89; depth_pct AUC 0.54 up 2 down 0 p_family 0.89; n_30 AUC 0.52 up 2 down 0 p_family 0.89; fade_u_1_5 AUC 0.50 up 0 down 2 p_family 0.89; n_300 AUC 0.53 up 2 down 0 p_family 0.89; rel_30 AUC 0.49 up 0 down 1 p_family 1.00; ap_5 AUC 0.48 up 0 down 1 p_family 1.00
- fill level, label net < 0, eligible coins 25: age_h AUC 0.56 up 6 down 0 p_family 0.00; rung AUC 0.40 up 0 down 6 p_family 0.00; rel_5 AUC 0.48 up 0 down 5 p_family 0.02; gap_pct AUC 0.38 up 1 down 6 p_family 0.02; n_300 AUC 0.54 up 5 down 1 p_family 0.13; share_10_60 AUC 0.45 up 2 down 6 p_family 0.13; fade_u_5_30 AUC 0.47 up 1 down 5 p_family 0.13; u_300 AUC 0.53 up 4 down 1 p_family 0.49

### overlap with the gates the spec already carries: the median over coins (>= 20 fills) of the within-coin rank correlation of each feature with the approach share (share_10_60) and with depth (%)
| feature | median rank corr with approach share | with depth % | coins |
|---|---|---|---|
| reln_30 | -0.38 | 0.35 | 24 |
| reln_5 | 0.32 | 0.20 | 24 |
| rel_30 | -0.22 | 0.17 | 24 |
| rel_1 | 0.39 | 0.03 | 24 |
| fade_n_5_30 | 0.74 | -0.14 | 24 |
| fade_u_5_30 | 0.66 | -0.12 | 24 |
| fade_n_1_5 | 0.15 | -0.13 | 24 |
| fade_u_1_5 | 0.13 | -0.10 | 24 |
| fade_peak | 0.36 | -0.02 | 24 |
| peak_age | -0.49 | 0.07 | 24 |
| rep_5 | 0.00 | 0.42 | 24 |
| rep_30 | -0.26 | 0.48 | 24 |
| top_30 | -0.11 | 0.00 | 24 |
| repu_30 | -0.27 | 0.54 | 24 |
| dir_30 | 0.40 | -0.27 | 24 |
| dir_5 | 0.25 | -0.29 | 24 |
| ap_1 | 0.18 | 0.29 | 24 |
| ap_5 | 0.38 | 0.46 | 24 |
| ap_30 | -0.03 | 0.69 | 24 |
| gap_pct | 0.09 | 0.40 | 24 |
| rng30 | -0.04 | 0.80 | 24 |
| share_10_60 | 1.00 | -0.15 | 24 |
| depth_pct | -0.15 | 1.00 | 24 |
| depth_V | -0.64 | 0.29 | 24 |
| v_pct | 0.39 | 0.58 | 24 |
