# TK-1125 pass 2: resting limits, no stop, exit armed at fill + L (measured, seen data, descriptive; fees maker 2 / taker 5.5 bps a side)

coin-days done 319 of 320 planned (old set of pass 1: 159, new random set: 160), wall 172 s, fills 37022; coin-days that hit the per-call event cap: 0

Assumptions (not measurements): no hard stop; time-out 600 s then taker at the next print; open at the day end = marked to the last print, taker; exit limit marketable at arm time (last print already through the centre) pays taker; one fill per rung (side, k) at a time; capacity = notional printed in the sweep, the queue ahead of us not seen; size has no market impact. Vessels: wins = exit at the centre; small = other exits with net > −D; big = net ≤ −D (D = the fill's own distance level → centre, bps).

## 0. Reconciliation of the first-passage line (L 0) with pass 1 is in `recon.md`

## 1. The four vessels per depth, side and latency (all 319 coin-days)

| cut | N | wins n x bps | small n x bps | big losses n x bps | net / fill | net sum, bps | worst fill | wins paying taker (marketable at arm) | open at day end | positive coin-days |
|---|---|---|---|---|---|---|---|---|---|---|
| k 4 · buy under · L 0 (instant, old first passage) | 14867 | 9647 x +86.1 | 1966 x -22.0 | 3254 x -221.6 | +4.5 | +66249 | -8251 | 0 | 53 | 118 of 317 |
| k 4 · buy under · L 2 ms | 14867 | 9576 x +85.7 | 1991 x -22.8 | 3300 x -227.1 | +1.7 | +25436 | -8251 | 87 | 54 | 116 of 317 |
| k 4 · buy under · L 4 ms | 14867 | 9568 x +85.6 | 1993 x -22.8 | 3306 x -228.0 | +1.4 | +20240 | -8251 | 63 | 54 | 116 of 317 |
| k 4 · buy under · L 230 ms | 14867 | 9556 x +85.6 | 1996 x -22.8 | 3315 x -228.3 | +1.1 | +16213 | -8251 | 75 | 54 | 116 of 317 |
| k 4 · sell over · L 0 (instant, old first passage) | 14748 | 9447 x +82.6 | 1862 x -27.5 | 3439 x -264.6 | -12.3 | -180730 | -7722 | 0 | 66 | 71 of 316 |
| k 4 · sell over · L 2 ms | 14748 | 9341 x +82.1 | 1892 x -27.2 | 3515 x -280.1 | -18.3 | -269167 | -7722 | 27 | 66 | 69 of 316 |
| k 4 · sell over · L 4 ms | 14748 | 9327 x +82.0 | 1893 x -27.2 | 3528 x -283.7 | -19.5 | -287264 | -7722 | 18 | 66 | 69 of 316 |
| k 4 · sell over · L 230 ms | 14748 | 9319 x +82.0 | 1895 x -27.2 | 3534 x -284.1 | -19.7 | -291161 | -7722 | 47 | 66 | 68 of 316 |
| k 8 · buy under · L 0 (instant, old first passage) | 3071 | 1550 x +165.5 | 1049 x -12.9 | 472 x -388.2 | +19.5 | +59824 | -8269 | 0 | 10 | 180 of 301 |
| k 8 · buy under · L 2 ms | 3071 | 1533 x +166.0 | 1061 x -12.6 | 477 x -391.9 | +17.6 | +54157 | -8269 | 23 | 10 | 179 of 301 |
| k 8 · buy under · L 4 ms | 3071 | 1533 x +166.0 | 1061 x -12.6 | 477 x -391.9 | +17.6 | +54154 | -8269 | 24 | 10 | 179 of 301 |
| k 8 · buy under · L 230 ms | 3071 | 1525 x +166.1 | 1067 x -12.5 | 479 x -392.6 | +16.9 | +51954 | -8269 | 5 | 10 | 178 of 301 |
| k 8 · sell over · L 0 (instant, old first passage) | 3268 | 1645 x +164.2 | 985 x -15.5 | 638 x -460.5 | -11.9 | -39045 | -9931 | 0 | 21 | 132 of 287 |
| k 8 · sell over · L 2 ms | 3268 | 1584 x +162.8 | 997 x -15.4 | 687 x -520.2 | -35.2 | -114924 | -9931 | 6 | 21 | 126 of 287 |
| k 8 · sell over · L 4 ms | 3268 | 1574 x +162.6 | 998 x -15.6 | 696 x -531.8 | -39.7 | -129717 | -9931 | 2 | 21 | 125 of 287 |
| k 8 · sell over · L 230 ms | 3268 | 1571 x +162.6 | 998 x -15.6 | 699 x -534.5 | -40.9 | -133817 | -9931 | 4 | 21 | 125 of 287 |
| k 16 · buy under · L 0 (instant, old first passage) | 452 | 161 x +256.4 | 241 x +17.5 | 50 x -643.3 | +29.5 | +13339 | -8214 | 0 | 3 | 127 of 191 |
| k 16 · buy under · L 2 ms | 452 | 155 x +257.2 | 243 x +17.2 | 54 x -650.6 | +19.7 | +8903 | -8214 | 1 | 3 | 125 of 191 |
| k 16 · buy under · L 4 ms | 452 | 155 x +257.2 | 243 x +17.2 | 54 x -650.6 | +19.7 | +8899 | -8214 | 2 | 3 | 125 of 191 |
| k 16 · buy under · L 230 ms | 452 | 153 x +257.6 | 244 x +16.6 | 55 x -652.3 | +16.8 | +7582 | -8214 | 1 | 3 | 125 of 191 |
| k 16 · sell over · L 0 (instant, old first passage) | 616 | 251 x +348.7 | 282 x +15.2 | 83 x -776.8 | +44.4 | +27334 | -7673 | 0 | 4 | 118 of 191 |
| k 16 · sell over · L 2 ms | 616 | 233 x +349.5 | 291 x +15.4 | 92 x -779.3 | +23.1 | +14232 | -7673 | 1 | 4 | 115 of 191 |
| k 16 · sell over · L 4 ms | 616 | 232 x +349.2 | 291 x +15.4 | 93 x -776.2 | +21.6 | +13323 | -7673 | 7 | 4 | 115 of 191 |
| k 16 · sell over · L 230 ms | 616 | 230 x +346.2 | 291 x +15.4 | 95 x -785.8 | +15.4 | +9469 | -7673 | 17 | 4 | 115 of 191 |

## 2. Old set (pass 1's 160) against new random set (160), buy under and sell over, L 4 ms and L 230 ms

| cut | N | wins n x bps | small n x bps | big losses n x bps | net / fill | net sum, bps | worst fill | wins paying taker (marketable at arm) | open at day end | positive coin-days |
|---|---|---|---|---|---|---|---|---|---|---|
| k 4 · buy under · old · L 4 ms | 9540 | 6494 x +116.4 | 1194 x -32.5 | 1852 x -353.3 | +6.6 | +62596 | -8251 | 55 | 36 | 84 of 159 |
| k 4 · buy under · old · L 230 ms | 9540 | 6489 x +116.4 | 1196 x -32.4 | 1855 x -353.0 | +6.5 | +61793 | -8251 | 56 | 36 | 84 of 159 |
| k 4 · buy under · new · L 4 ms | 5327 | 3074 x +20.7 | 799 x -8.3 | 1454 x -68.3 | -8.0 | -42356 | -1855 | 8 | 18 | 32 of 158 |
| k 4 · buy under · new · L 230 ms | 5327 | 3067 x +20.6 | 800 x -8.4 | 1460 x -69.8 | -8.6 | -45580 | -1855 | 19 | 18 | 32 of 158 |
| k 4 · sell over · old · L 4 ms | 9633 | 6351 x +111.3 | 1170 x -38.4 | 2112 x -430.7 | -25.7 | -247563 | -7722 | 11 | 34 | 44 of 159 |
| k 4 · sell over · old · L 230 ms | 9633 | 6345 x +111.3 | 1172 x -38.3 | 2116 x -431.3 | -26.1 | -251319 | -7722 | 27 | 34 | 43 of 159 |
| k 4 · sell over · new · L 4 ms | 5115 | 2976 x +19.5 | 723 x -9.0 | 1416 x -64.5 | -7.8 | -39701 | -1009 | 7 | 32 | 25 of 157 |
| k 4 · sell over · new · L 230 ms | 5115 | 2974 x +19.5 | 723 x -9.0 | 1418 x -64.4 | -7.8 | -39843 | -1009 | 20 | 32 | 25 of 157 |
| k 8 · buy under · old · L 4 ms | 1973 | 1050 x +225.1 | 643 x -17.4 | 280 x -586.3 | +30.9 | +60990 | -8269 | 22 | 6 | 94 of 154 |
| k 8 · buy under · old · L 230 ms | 1973 | 1047 x +225.1 | 646 x -17.2 | 280 x -586.3 | +30.6 | +60389 | -8269 | 3 | 6 | 94 of 154 |
| k 8 · buy under · new · L 4 ms | 1098 | 483 x +37.6 | 418 x -5.3 | 197 x -115.7 | -6.2 | -6837 | -1632 | 2 | 4 | 85 of 147 |
| k 8 · buy under · new · L 230 ms | 1098 | 478 x +36.8 | 421 x -5.1 | 199 x -119.9 | -7.7 | -8435 | -1632 | 2 | 4 | 84 of 147 |
| k 8 · sell over · old · L 4 ms | 2300 | 1174 x +205.2 | 638 x -20.3 | 488 x -719.3 | -53.5 | -123056 | -9931 | 0 | 7 | 64 of 150 |
| k 8 · sell over · old · L 230 ms | 2300 | 1171 x +205.2 | 638 x -20.3 | 491 x -722.1 | -55.3 | -127157 | -9931 | 2 | 7 | 64 of 150 |
| k 8 · sell over · new · L 4 ms | 968 | 400 x +37.7 | 360 x -7.3 | 208 x -91.9 | -6.9 | -6661 | -897 | 2 | 14 | 61 of 137 |
| k 8 · sell over · new · L 230 ms | 968 | 400 x +37.7 | 360 x -7.3 | 208 x -91.9 | -6.9 | -6661 | -897 | 2 | 14 | 61 of 137 |
| k 16 · buy under · old · L 4 ms | 259 | 95 x +362.5 | 137 x +20.2 | 27 x -1029.6 | +36.3 | +9413 | -8214 | 2 | 1 | 69 of 104 |
| k 16 · buy under · old · L 230 ms | 259 | 95 x +362.6 | 137 x +20.2 | 27 x -1029.6 | +36.4 | +9416 | -8214 | 1 | 1 | 69 of 104 |
| k 16 · buy under · new · L 4 ms | 193 | 60 x +90.4 | 106 x +13.2 | 27 x -271.6 | -2.7 | -513 | -1175 | 0 | 2 | 56 of 87 |
| k 16 · buy under · new · L 230 ms | 193 | 58 x +85.6 | 107 x +11.9 | 28 x -288.4 | -9.5 | -1834 | -1175 | 0 | 2 | 56 of 87 |
| k 16 · sell over · old · L 4 ms | 459 | 187 x +420.2 | 200 x +19.9 | 72 x -958.5 | +29.5 | +13543 | -7673 | 7 | 2 | 72 of 121 |
| k 16 · sell over · old · L 230 ms | 459 | 185 x +417.2 | 200 x +19.9 | 74 x -965.9 | +21.1 | +9690 | -7673 | 17 | 2 | 72 of 121 |
| k 16 · sell over · new · L 4 ms | 157 | 45 x +54.1 | 91 x +5.7 | 21 x -151.2 | -1.4 | -220 | -723 | 0 | 2 | 43 of 70 |
| k 16 · sell over · new · L 230 ms | 157 | 45 x +54.1 | 91 x +5.7 | 21 x -151.2 | -1.4 | -220 | -723 | 0 | 2 | 43 of 70 |

## 3. By month: net sum bps (fills) — L 4 ms | L 230 ms; months with a positive net sum in the last column

| cut | 2026-06 | 2026-07 | 2026-08 | 2026-09 | 2026-10 | 2026-11 | positive months L 4 / L 230 |
|---|---|---|---|---|---|---|---|
| k 4 · buy under · all | -3596 / -5443 (2606) | +9968 / +9961 (2378) | +15385 / +15352 (2647) | +6803 / +6682 (2750) | -10366 / -11071 (2359) | +2046 / +732 (2127) | 4 / 4 of 6 |
| k 4 · buy under · old | +6759 / +6749 (1718) | +14552 / +14555 (1432) | +18770 / +18804 (1551) | +11201 / +11094 (1723) | -2039 / -2741 (1583) | +13354 / +13333 (1533) | 5 / 5 of 6 |
| k 4 · buy under · new | -10355 / -12191 (888) | -4584 / -4594 (946) | -3385 / -3452 (1096) | -4398 / -4412 (1027) | -8327 / -8330 (776) | -11308 / -12601 (594) | 0 / 0 of 6 |
| k 4 · sell over · all | -18910 / -18920 (2504) | -40448 / -40508 (2489) | -108788 / -111127 (2609) | -41380 / -42086 (2700) | -40166 / -40341 (2373) | -37572 / -38180 (2073) | 0 / 0 of 6 |
| k 4 · sell over · old | -13903 / -13903 (1631) | -33917 / -33969 (1590) | -100558 / -102821 (1569) | -30446 / -31115 (1711) | -34809 / -34983 (1622) | -33929 / -34526 (1510) | 0 / 0 of 6 |
| k 4 · sell over · new | -5006 / -5017 (873) | -6531 / -6538 (899) | -8229 / -8306 (1040) | -10934 / -10970 (989) | -5357 / -5357 (751) | -3643 / -3654 (563) | 0 / 0 of 6 |
| k 8 · buy under · all | +11025 / +10275 (506) | -4037 / -4037 (446) | +26242 / +26298 (597) | +16745 / +16654 (600) | +2892 / +2780 (501) | +1288 / -16 (421) | 5 / 4 of 6 |
| k 8 · buy under · old | +10176 / +9717 (318) | -3302 / -3302 (256) | +26096 / +26148 (348) | +16103 / +16016 (400) | +3527 / +3419 (357) | +8391 / +8391 (294) | 5 / 5 of 6 |
| k 8 · buy under · new | +848 / +557 (188) | -735 / -735 (190) | +146 / +150 (249) | +642 / +638 (200) | -635 / -639 (144) | -7103 / -8407 (127) | 3 / 3 of 6 |
| k 8 · sell over · all | +2629 / +2626 (528) | -7241 / -7241 (580) | -58828 / -61054 (573) | -22862 / -23775 (591) | -24094 / -25056 (586) | -19320 / -19317 (410) | 1 / 1 of 6 |
| k 8 · sell over · old | +4606 / +4603 (357) | -6361 / -6361 (374) | -58163 / -60389 (359) | -21713 / -22622 (409) | -22920 / -23882 (475) | -18506 / -18506 (326) | 1 / 1 of 6 |
| k 8 · sell over · new | -1977 / -1977 (171) | -880 / -880 (206) | -665 / -665 (214) | -1149 / -1153 (182) | -1175 / -1175 (111) | -815 / -811 (84) | 0 / 0 of 6 |
| k 16 · buy under · all | +2002 / +2002 (67) | -7350 / -7350 (70) | +4681 / +4681 (84) | +5610 / +5614 (86) | +4359 / +4359 (70) | -402 / -1723 (75) | 4 / 4 of 6 |
| k 16 · buy under · old | -479 / -479 (39) | -7702 / -7702 (30) | +4429 / +4429 (37) | +5617 / +5621 (62) | +4123 / +4123 (51) | +3424 / +3424 (40) | 4 / 4 of 6 |
| k 16 · buy under · new | +2481 / +2481 (28) | +352 / +352 (40) | +252 / +252 (47) | -7 / -7 (24) | +235 / +235 (19) | -3827 / -5148 (35) | 4 / 4 of 6 |
| k 16 · sell over · all | +2263 / +2263 (97) | +4553 / +4553 (120) | +17580 / +17545 (96) | -10970 / -13844 (93) | +6339 / +5395 (123) | -6443 / -6443 (87) | 4 / 4 of 6 |
| k 16 · sell over · old | +3187 / +3187 (62) | +3678 / +3678 (76) | +17336 / +17301 (68) | -10381 / -13255 (65) | +6528 / +5583 (109) | -6804 / -6804 (79) | 4 / 4 of 6 |
| k 16 · sell over · new | -924 / -924 (35) | +875 / +875 (44) | +244 / +244 (28) | -589 / -589 (28) | -188 / -188 (14) | +361 / +361 (8) | 3 / 3 of 6 |

## 4. Capacity in $ per fill (notional of the prints; upper bounds, the queue is not seen)

| cut | fills | capT p50 | capT mean | capA p10 | capA p50 | capA p90 | capA mean | capA >= $100 | >= $1k | >= $10k | >= $100k | capA230 p50 | capX (L 4 ms, wins) p50 | capX p10 | sweep ms p50 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| k 4 · buy under | 14867 | 1,851 | 44,711 | 167 | 2,394 | 24,972 | 45,453 | 0.93 | 0.68 | 0.21 | 0.03 | 1,225 | 599 | 15 | 0 |
| k 4 · sell over | 14748 | 1,876 | 43,384 | 157 | 2,435 | 24,966 | 44,019 | 0.93 | 0.67 | 0.21 | 0.03 | 1,136 | 626 | 15 | 1 |
| k 8 · buy under | 3071 | 2,550 | 33,497 | 259 | 3,231 | 28,189 | 34,277 | 0.95 | 0.74 | 0.24 | 0.03 | 2,197 | 836 | 21 | 0 |
| k 8 · sell over | 3268 | 2,409 | 50,133 | 277 | 3,020 | 26,832 | 50,705 | 0.96 | 0.74 | 0.23 | 0.03 | 1,936 | 967 | 23 | 0 |
| k 16 · buy under | 452 | 2,884 | 17,733 | 362 | 3,452 | 28,952 | 18,455 | 0.98 | 0.77 | 0.24 | 0.03 | 2,477 | 1,051 | 54 | 0 |
| k 16 · sell over | 616 | 2,831 | 70,875 | 202 | 3,277 | 28,054 | 71,355 | 0.95 | 0.73 | 0.24 | 0.03 | 2,691 | 1,156 | 42 | 0 |

## 5. Money at a size (модель; net bps x size / 1e4; L 4 ms; no impact, no queue; sums over the sample). Line A: size = min(X, capA) — only the entry capacity limits the size, the exit always completes (optimistic for the exit). Line B: size = min(X, capA, capX) for exits at the centre — the part of a win that the exit capacity cannot take is dropped, losses stay in full (pessimistic). The truth lies between A and B.

| cut | fills | A at X = 1k | A at 10k | A at 100k | A at full capA | B at 1k | B at 10k | B at 100k | A per fill at 10k | A per coin-day at 10k (old set) | A per coin-day at 10k (new set) | A positive months at 10k | share of wins whose capX >= min(10k, capA) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| k 4 · buy under | 14867 | -255 | -32,847 | -304,009 | -21,531,040 | -18,280 | -232,756 | -883,739 | -2.21 | -42.9 | -162.7 | 0 of 6 | 0.33 |
| k 4 · sell over | 14748 | -23,693 | -165,108 | -786,412 | -47,081,034 | -40,389 | -356,968 | -1,383,746 | -11.20 | -845.6 | -191.7 | 0 of 6 | 0.33 |
| k 8 · buy under | 3071 | +4,451 | +8,070 | -88,089 | -987,303 | -783 | -53,863 | -266,316 | +2.63 | +94.6 | -43.6 | 4 of 6 | 0.33 |
| k 8 · sell over | 3268 | -9,174 | -57,819 | -351,626 | -29,895,763 | -14,361 | -121,485 | -514,188 | -17.69 | -332.9 | -30.5 | 0 of 6 | 0.36 |
| k 16 · buy under | 452 | +993 | +2,040 | -15,813 | -59,291 | +155 | -7,015 | -51,086 | +4.51 | +12.2 | +0.6 | 4 of 6 | 0.33 |
| k 16 · sell over | 616 | +878 | +277 | -102,458 | -20,099,908 | -120 | -20,492 | -192,580 | +0.45 | +10.6 | -8.8 | 3 of 6 | 0.39 |

## 6. Tail read, L 4 ms: farthest print against the fill before the exit, in units of the level distance (k d), and the exit timing

| cut | fills | worst fill, bps | worst 5 coin-days net sum | best 5 coin-days net sum | ext/(kd) p50 | p90 | p99 | share >= 2 | >= 5 | wins: exit within 1 s | within 60 s | time-outs | open at day end |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| k 4 · buy under | 14867 | -8251 | -39643 | +40972 | 1.03 | 4.21 | 11.64 | 0.30 | 0.07 | 0.03 | 0.34 | 5245 | 54 |
| k 4 · sell over | 14748 | -7722 | -115806 | +20264 | 1.09 | 4.91 | 14.41 | 0.32 | 0.10 | 0.02 | 0.33 | 5355 | 66 |
| k 8 · buy under | 3071 | -8269 | -29139 | +31312 | 0.73 | 2.88 | 8.99 | 0.18 | 0.04 | 0.04 | 0.25 | 1528 | 10 |
| k 8 · sell over | 3268 | -9931 | -99258 | +20758 | 0.92 | 3.95 | 11.08 | 0.26 | 0.07 | 0.02 | 0.28 | 1673 | 21 |
| k 16 · buy under | 452 | -8214 | -20191 | +9974 | 0.55 | 2.67 | 7.45 | 0.15 | 0.04 | 0.03 | 0.23 | 294 | 3 |
| k 16 · sell over | 616 | -7673 | -23848 | +34884 | 0.70 | 2.67 | 9.62 | 0.20 | 0.03 | 0.12 | 0.39 | 380 | 4 |

## 7. Selector: the causal trailing 60-min range at the fill (the tradable tag), L 4 ms, per side; and the last-10 key on returns later than L (outcomes visible only after L)

| cut | N | wins n x bps | small n x bps | big losses n x bps | net / fill | net sum, bps | worst fill | wins paying taker (marketable at arm) | open at day end | positive coin-days |
|---|---|---|---|---|---|---|---|---|---|---|
| k 4 · buy under · range n/a (first 10 min) · L 4 ms | 39 | 20 x +91.4 | 10 x -20.4 | 9 x -219.3 | -8.9 | -349 | -631 | 0 | 0 | 21 of 38 |
| k 4 · buy under · range < 3 % · L 4 ms | 6155 | 3543 x +15.9 | 895 x -7.7 | 1717 x -58.1 | -8.2 | -50464 | -1855 | 15 | 24 | 53 of 254 |
| k 4 · buy under · 3-10 % · L 4 ms | 4343 | 2957 x +75.0 | 565 x -19.4 | 821 x -265.0 | -1.6 | -6804 | -2886 | 11 | 18 | 119 of 221 |
| k 4 · buy under · 10-30 % · L 4 ms | 3537 | 2485 x +151.2 | 429 x -51.0 | 623 x -484.0 | +14.8 | +52333 | -8251 | 20 | 10 | 85 of 132 |
| k 4 · buy under · >= 30 % · L 4 ms | 793 | 563 x +290.9 | 94 x -58.8 | 136 x -975.8 | +32.2 | +25524 | -6148 | 17 | 2 | 54 of 91 |
| k 4 · sell over · range n/a (first 10 min) · L 4 ms | 49 | 28 x +99.2 | 9 x -49.0 | 12 x -590.1 | -96.8 | -4745 | -2766 | 0 | 0 | 31 of 48 |
| k 4 · sell over · range < 3 % · L 4 ms | 5880 | 3347 x +15.5 | 862 x -7.4 | 1671 x -69.5 | -12.0 | -70733 | -7722 | 9 | 39 | 55 of 259 |
| k 4 · sell over · 3-10 % · L 4 ms | 4519 | 3056 x +74.6 | 541 x -21.3 | 922 x -291.0 | -11.4 | -51683 | -3549 | 5 | 20 | 102 of 218 |
| k 4 · sell over · 10-30 % · L 4 ms | 3594 | 2426 x +143.4 | 397 x -57.8 | 771 x -576.1 | -33.2 | -119207 | -5291 | 3 | 6 | 63 of 133 |
| k 4 · sell over · >= 30 % · L 4 ms | 706 | 470 x +286.0 | 84 x -121.2 | 152 x -1086.4 | -57.9 | -40895 | -5977 | 1 | 1 | 46 of 89 |
| k 8 · buy under · range n/a (first 10 min) · L 4 ms | 6 | 3 x +135.0 | 3 x -16.0 | 0 | +59.5 | +357 | -72 | 0 | 0 | 5 of 6 |
| k 8 · buy under · range < 3 % · L 4 ms | 1277 | 566 x +30.0 | 476 x -7.0 | 235 x -100.7 | -7.8 | -9995 | -1632 | 5 | 4 | 101 of 205 |
| k 8 · buy under · 3-10 % · L 4 ms | 865 | 436 x +144.2 | 305 x -6.0 | 124 x -441.8 | +7.3 | +6284 | -2767 | 3 | 4 | 109 of 184 |
| k 8 · buy under · 10-30 % · L 4 ms | 722 | 397 x +270.6 | 229 x -29.6 | 96 x -813.6 | +31.2 | +22538 | -8269 | 0 | 1 | 82 of 121 |
| k 8 · buy under · >= 30 % · L 4 ms | 201 | 131 x +510.0 | 48 x -30.1 | 22 x -1381.4 | +174.0 | +34969 | -5422 | 16 | 1 | 42 of 63 |
| k 8 · sell over · range n/a (first 10 min) · L 4 ms | 15 | 9 x +129.7 | 3 x +60.7 | 3 x -1259.1 | -161.9 | -2428 | -2460 | 0 | 0 | 11 of 15 |
| k 8 · sell over · range < 3 % · L 4 ms | 1144 | 464 x +31.4 | 420 x -5.1 | 260 x -152.2 | -23.7 | -27124 | -7706 | 2 | 15 | 83 of 196 |
| k 8 · sell over · 3-10 % · L 4 ms | 983 | 519 x +149.7 | 283 x -18.3 | 181 x -432.3 | -5.8 | -5728 | -3050 | 0 | 5 | 97 of 169 |
| k 8 · sell over · 10-30 % · L 4 ms | 929 | 480 x +242.7 | 237 x -30.4 | 212 x -875.0 | -82.0 | -76219 | -5126 | 0 | 1 | 57 of 122 |
| k 8 · sell over · >= 30 % · L 4 ms | 197 | 102 x +451.5 | 55 x -22.4 | 40 x -1575.9 | -92.5 | -18218 | -9931 | 0 | 0 | 45 of 66 |
| k 16 · buy under · range n/a (first 10 min) · L 4 ms | 0 | | | | | | | | | | |
| k 16 · buy under · range < 3 % · L 4 ms | 211 | 72 x +74.7 | 109 x +6.4 | 30 x -298.5 | -13.6 | -2878 | -1175 | 1 | 1 | 69 of 109 |
| k 16 · buy under · 3-10 % · L 4 ms | 130 | 40 x +236.4 | 73 x +51.2 | 17 x -668.9 | +14.1 | +1828 | -2364 | 1 | 1 | 57 of 83 |
| k 16 · buy under · 10-30 % · L 4 ms | 90 | 31 x +501.8 | 53 x +6.5 | 6 x -2363.9 | +19.1 | +1719 | -8214 | 0 | 1 | 36 of 54 |
| k 16 · buy under · >= 30 % · L 4 ms | 21 | 12 x +788.9 | 8 x -76.4 | 1 x -625.6 | +391.9 | +8231 | -1057 | 0 | 0 | 13 of 17 |
| k 16 · sell over · range n/a (first 10 min) · L 4 ms | 1 | 0 | 1 x -527.4 | 0 | -527.4 | -527 | -527 | 0 | 0 | 0 of 1 |
| k 16 · sell over · range < 3 % · L 4 ms | 195 | 59 x +68.8 | 104 x +5.6 | 32 x -586.3 | -72.4 | -14122 | -7673 | 0 | 2 | 55 of 98 |
| k 16 · sell over · 3-10 % · L 4 ms | 156 | 52 x +281.1 | 89 x +14.1 | 15 x -640.0 | +40.2 | +6278 | -1223 | 0 | 2 | 47 of 81 |
| k 16 · sell over · 10-30 % · L 4 ms | 214 | 92 x +390.8 | 83 x +14.5 | 39 x -847.5 | +19.2 | +4107 | -4856 | 0 | 0 | 47 of 84 |
| k 16 · sell over · >= 30 % · L 4 ms | 50 | 29 x +909.8 | 14 x +141.5 | 7 x -1539.8 | +351.7 | +17586 | -2252 | 7 | 0 | 13 of 21 |
| k 4 · buy under · all sets · last-10 return share (later than 4 ms) < 0.5 · L 4 ms | 1550 | 968 x +75.5 | 210 x -17.2 | 372 x -192.7 | -1.4 | -2201 | -6148 | 11 | 7 | 106 of 209 |
| k 4 · buy under · all sets · last-10 return share (later than 4 ms) 0.5-0.7 · L 4 ms | 4314 | 2738 x +77.0 | 562 x -21.8 | 1014 x -205.0 | -2.1 | -9228 | -3213 | 14 | 20 | 122 of 279 |
| k 4 · buy under · all sets · last-10 return share (later than 4 ms) 0.7-0.8 · L 4 ms | 4818 | 3212 x +97.9 | 612 x -23.8 | 994 x -276.5 | +5.2 | +25170 | -8251 | 34 | 24 | 101 of 249 |
| k 4 · buy under · all sets · last-10 return share (later than 4 ms) >= 0.9 · L 4 ms | 1162 | 811 x +109.6 | 131 x -38.3 | 220 x -367.8 | +2.5 | +2958 | -2169 | 2 | 2 | 60 of 143 |
| k 4 · buy under · all sets · last-10 key n/a (< 10 visible outcomes) · L 4 ms | 3023 | 1839 x +71.7 | 478 x -20.9 | 706 x -167.6 | +1.2 | +3540 | -5084 | 2 | 1 | 140 of 317 |
| k 4 · sell over · all sets · last-10 return share (later than 4 ms) < 0.5 · L 4 ms | 1553 | 908 x +82.7 | 220 x -17.0 | 425 x -319.7 | -41.5 | -64484 | -5033 | 2 | 12 | 95 of 213 |
| k 4 · sell over · all sets · last-10 return share (later than 4 ms) 0.5-0.7 · L 4 ms | 4491 | 2877 x +80.6 | 579 x -28.7 | 1035 x -316.1 | -24.9 | -111745 | -5291 | 6 | 22 | 111 of 277 |
| k 4 · sell over · all sets · last-10 return share (later than 4 ms) 0.7-0.8 · L 4 ms | 4605 | 3063 x +89.1 | 518 x -32.1 | 1024 x -280.6 | -6.7 | -30997 | -7722 | 6 | 27 | 80 of 249 |
| k 4 · sell over · all sets · last-10 return share (later than 4 ms) >= 0.9 · L 4 ms | 1100 | 753 x +95.1 | 125 x -37.7 | 222 x -300.7 | +0.1 | +142 | -3084 | 0 | 4 | 60 of 146 |
| k 4 · sell over · all sets · last-10 key n/a (< 10 visible outcomes) · L 4 ms | 2999 | 1726 x +65.7 | 451 x -21.6 | 822 x -223.6 | -26.7 | -80179 | -4254 | 4 | 1 | 102 of 316 |
| k 8 · buy under · all sets · last-10 return share (later than 4 ms) < 0.5 · L 4 ms | 338 | 184 x +161.5 | 94 x -14.4 | 60 x -410.7 | +11.0 | +3723 | -5422 | 7 | 2 | 50 of 83 |
| k 8 · buy under · all sets · last-10 return share (later than 4 ms) 0.5-0.7 · L 4 ms | 310 | 154 x +146.8 | 108 x -23.9 | 48 x -420.0 | -0.4 | -126 | -1444 | 1 | 1 | 40 of 68 |
| k 8 · buy under · all sets · last-10 return share (later than 4 ms) 0.7-0.8 · L 4 ms | 148 | 87 x +249.3 | 48 x -0.1 | 13 x -612.5 | +92.7 | +13717 | -2160 | 0 | 2 | 29 of 42 |
| k 8 · buy under · all sets · last-10 return share (later than 4 ms) >= 0.9 · L 4 ms | 39 | 28 x +170.4 | 5 x -102.1 | 6 x -608.2 | +15.7 | +612 | -1463 | 0 | 0 | 3 of 6 |
| k 8 · buy under · all sets · last-10 key n/a (< 10 visible outcomes) · L 4 ms | 2236 | 1080 x +162.7 | 806 x -11.1 | 350 x -373.0 | +16.2 | +36228 | -8269 | 16 | 5 | 182 of 301 |
| k 8 · sell over · all sets · last-10 return share (later than 4 ms) < 0.5 · L 4 ms | 444 | 231 x +177.6 | 133 x -21.9 | 80 x -573.3 | -17.5 | -7748 | -9931 | 0 | 2 | 57 of 94 |
| k 8 · sell over · all sets · last-10 return share (later than 4 ms) 0.5-0.7 · L 4 ms | 402 | 196 x +185.8 | 126 x -11.8 | 80 x -530.6 | -18.7 | -7506 | -2586 | 0 | 6 | 45 of 87 |
| k 8 · sell over · all sets · last-10 return share (later than 4 ms) 0.7-0.8 · L 4 ms | 179 | 104 x +227.0 | 45 x -4.7 | 30 x -366.1 | +69.4 | +12414 | -1178 | 0 | 3 | 32 of 49 |
| k 8 · sell over · all sets · last-10 return share (later than 4 ms) >= 0.9 · L 4 ms | 60 | 43 x +191.0 | 12 x -87.5 | 5 x -390.1 | +86.9 | +5213 | -501 | 0 | 0 | 6 of 13 |
| k 8 · sell over · all sets · last-10 key n/a (< 10 visible outcomes) · L 4 ms | 2183 | 1000 x +146.7 | 682 x -14.5 | 501 x -536.7 | -60.5 | -132089 | -7706 | 2 | 10 | 127 of 287 |
| k 16 · buy under · all sets · last-10 return share (later than 4 ms) < 0.5 · L 4 ms | 3 | 2 x +184.3 | 1 x -104.0 | 0 | +88.2 | +265 | -104 | 0 | 0 | 1 of 1 |
| k 16 · buy under · all sets · last-10 return share (later than 4 ms) 0.5-0.7 · L 4 ms | 0 | | | | | | | | | | |
| k 16 · buy under · all sets · last-10 return share (later than 4 ms) 0.7-0.8 · L 4 ms | 2 | 0 | 2 x +62.7 | 0 | +62.7 | +125 | +15 | 0 | 0 | 1 of 1 |
| k 16 · buy under · all sets · last-10 return share (later than 4 ms) >= 0.9 · L 4 ms | 0 | | | | | | | | | | |
| k 16 · buy under · all sets · last-10 key n/a (< 10 visible outcomes) · L 4 ms | 447 | 153 x +258.1 | 240 x +17.3 | 54 x -650.6 | +19.0 | +8509 | -8214 | 2 | 3 | 125 of 191 |
| k 16 · sell over · all sets · last-10 return share (later than 4 ms) < 0.5 · L 4 ms | 17 | 8 x +614.5 | 8 x +154.6 | 1 x -851.2 | +311.9 | +5302 | -851 | 0 | 0 | 6 of 7 |
| k 16 · sell over · all sets · last-10 return share (later than 4 ms) 0.5-0.7 · L 4 ms | 2 | 2 x +175.7 | 0 | 0 | +175.7 | +351 | +139 | 0 | 0 | 1 of 1 |
| k 16 · sell over · all sets · last-10 return share (later than 4 ms) 0.7-0.8 · L 4 ms | 0 | | | | | | | | | | |
| k 16 · sell over · all sets · last-10 return share (later than 4 ms) >= 0.9 · L 4 ms | 4 | 4 x +247.2 | 0 | 0 | +247.2 | +989 | +198 | 0 | 0 | 1 of 1 |
| k 16 · sell over · all sets · last-10 key n/a (< 10 visible outcomes) · L 4 ms | 593 | 218 x +343.0 | 283 x +11.5 | 92 x -775.4 | +11.3 | +6681 | -7673 | 7 | 4 | 115 of 191 |
| k 4 · buy under · new set · last-10 return share (later than 4 ms) < 0.5 · L 4 ms | 765 | 434 x +18.0 | 121 x -6.3 | 210 x -53.6 | -5.5 | -4212 | -346 | 2 | 5 | 44 of 106 |
| k 4 · buy under · new set · last-10 return share (later than 4 ms) 0.5-0.7 · L 4 ms | 1712 | 982 x +22.3 | 235 x -8.1 | 495 x -76.7 | -10.5 | -17959 | -1301 | 2 | 6 | 32 of 127 |
| k 4 · buy under · new set · last-10 return share (later than 4 ms) 0.7-0.8 · L 4 ms | 1243 | 735 x +19.6 | 178 x -7.7 | 330 x -65.7 | -6.9 | -8621 | -1855 | 2 | 6 | 28 of 103 |
| k 4 · buy under · new set · last-10 return share (later than 4 ms) >= 0.9 · L 4 ms | 152 | 92 x +19.9 | 26 x -13.0 | 34 x -70.3 | -5.9 | -894 | -229 | 1 | 0 | 11 of 37 |
| k 4 · buy under · new set · last-10 key n/a (< 10 visible outcomes) · L 4 ms | 1455 | 831 x +21.2 | 239 x -9.5 | 385 x -67.6 | -7.3 | -10670 | -1853 | 1 | 1 | 52 of 158 |
| k 4 · sell over · new set · last-10 return share (later than 4 ms) < 0.5 · L 4 ms | 673 | 376 x +18.6 | 114 x -7.5 | 183 x -68.8 | -9.6 | -6438 | -803 | 2 | 6 | 45 of 106 |
| k 4 · sell over · new set · last-10 return share (later than 4 ms) 0.5-0.7 · L 4 ms | 1597 | 950 x +19.1 | 221 x -7.8 | 426 x -58.4 | -5.3 | -8457 | -539 | 1 | 14 | 40 of 125 |
| k 4 · sell over · new set · last-10 return share (later than 4 ms) 0.7-0.8 · L 4 ms | 1180 | 695 x +19.8 | 136 x -9.6 | 349 x -61.0 | -7.5 | -8829 | -801 | 4 | 11 | 14 of 102 |
| k 4 · sell over · new set · last-10 return share (later than 4 ms) >= 0.9 · L 4 ms | 228 | 156 x +21.1 | 22 x -16.3 | 50 x -70.9 | -2.7 | -614 | -439 | 0 | 0 | 17 of 41 |
| k 4 · sell over · new set · last-10 key n/a (< 10 visible outcomes) · L 4 ms | 1437 | 799 x +19.9 | 230 x -9.9 | 408 x -71.0 | -10.7 | -15364 | -1009 | 0 | 1 | 45 of 157 |
| k 8 · buy under · new set · last-10 return share (later than 4 ms) < 0.5 · L 4 ms | 103 | 58 x +48.3 | 26 x -22.6 | 19 x -127.5 | -2.0 | -208 | -654 | 1 | 1 | 17 of 28 |
| k 8 · buy under · new set · last-10 return share (later than 4 ms) 0.5-0.7 · L 4 ms | 84 | 30 x +31.9 | 37 x -3.3 | 17 x -315.6 | -53.9 | -4530 | -873 | 0 | 0 | 8 of 18 |
| k 8 · buy under · new set · last-10 return share (later than 4 ms) 0.7-0.8 · L 4 ms | 7 | 3 x +46.0 | 2 x +0.1 | 2 x -40.9 | +8.1 | +56 | -58 | 0 | 0 | 3 of 4 |
| k 8 · buy under · new set · last-10 return share (later than 4 ms) >= 0.9 · L 4 ms | 0 | | | | | | | | | | |
| k 8 · buy under · new set · last-10 key n/a (< 10 visible outcomes) · L 4 ms | 904 | 392 x +36.4 | 353 x -4.2 | 159 x -93.8 | -2.4 | -2155 | -1632 | 1 | 3 | 85 of 147 |
| k 8 · sell over · new set · last-10 return share (later than 4 ms) < 0.5 · L 4 ms | 100 | 44 x +37.0 | 31 x -5.6 | 25 x -78.4 | -5.1 | -508 | -228 | 0 | 2 | 10 of 21 |
| k 8 · sell over · new set · last-10 return share (later than 4 ms) 0.5-0.7 · L 4 ms | 53 | 27 x +40.1 | 18 x -1.4 | 8 x -128.0 | +0.7 | +35 | -267 | 0 | 2 | 8 of 13 |
| k 8 · sell over · new set · last-10 return share (later than 4 ms) 0.7-0.8 · L 4 ms | 3 | 0 | 2 x +24.8 | 1 x -64.3 | -4.9 | -15 | -64 | 0 | 0 | 1 of 3 |
| k 8 · sell over · new set · last-10 return share (later than 4 ms) >= 0.9 · L 4 ms | 1 | 0 | 1 x -12.0 | 0 | -12.0 | -12 | -12 | 0 | 0 | 0 of 1 |
| k 8 · sell over · new set · last-10 key n/a (< 10 visible outcomes) · L 4 ms | 811 | 329 x +37.6 | 308 x -8.0 | 174 x -92.3 | -7.6 | -6160 | -897 | 2 | 10 | 60 of 137 |
| k 16 · buy under · new set · last-10 return share (later than 4 ms) < 0.5 · L 4 ms | 3 | 2 x +184.3 | 1 x -104.0 | 0 | +88.2 | +265 | -104 | 0 | 0 | 1 of 1 |
| k 16 · buy under · new set · last-10 return share (later than 4 ms) 0.5-0.7 · L 4 ms | 0 | | | | | | | | | | |
| k 16 · buy under · new set · last-10 return share (later than 4 ms) 0.7-0.8 · L 4 ms | 0 | | | | | | | | | | |
| k 16 · buy under · new set · last-10 return share (later than 4 ms) >= 0.9 · L 4 ms | 0 | | | | | | | | | | |
| k 16 · buy under · new set · last-10 key n/a (< 10 visible outcomes) · L 4 ms | 190 | 58 x +87.1 | 105 x +14.3 | 27 x -271.6 | -4.1 | -778 | -1175 | 0 | 2 | 56 of 87 |
| k 16 · sell over · new set · last-10 return share (later than 4 ms) < 0.5 · L 4 ms | 0 | | | | | | | | | | |
| k 16 · sell over · new set · last-10 return share (later than 4 ms) 0.5-0.7 · L 4 ms | 0 | | | | | | | | | | |
| k 16 · sell over · new set · last-10 return share (later than 4 ms) 0.7-0.8 · L 4 ms | 0 | | | | | | | | | | |
| k 16 · sell over · new set · last-10 return share (later than 4 ms) >= 0.9 · L 4 ms | 0 | | | | | | | | | | |
| k 16 · sell over · new set · last-10 key n/a (< 10 visible outcomes) · L 4 ms | 157 | 45 x +54.1 | 91 x +5.7 | 21 x -151.2 | -1.4 | -220 | -723 | 0 | 2 | 43 of 70 |
| k 4 · buy under · all sets · last-10 return share (later than 230 ms) < 0.5 · L 230 ms | 1579 | 966 x +67.4 | 222 x -18.1 | 391 x -203.9 | -11.8 | -18691 | -6148 | 4 | 7 | 107 of 213 |
| k 4 · buy under · all sets · last-10 return share (later than 230 ms) 0.5-0.7 · L 230 ms | 4360 | 2769 x +77.8 | 568 x -20.7 | 1023 x -204.0 | -1.1 | -4954 | -3213 | 30 | 20 | 124 of 280 |
| k 4 · buy under · all sets · last-10 return share (later than 230 ms) 0.7-0.8 · L 230 ms | 4779 | 3200 x +99.6 | 601 x -24.9 | 978 x -275.4 | +7.2 | +34447 | -8251 | 27 | 24 | 102 of 248 |
| k 4 · buy under · all sets · last-10 return share (later than 230 ms) >= 0.9 · L 230 ms | 1125 | 783 x +111.6 | 126 x -38.0 | 216 x -371.9 | +2.0 | +2291 | -2169 | 5 | 2 | 59 of 140 |
| k 4 · buy under · all sets · last-10 key n/a (< 10 visible outcomes) · L 230 ms | 3024 | 1838 x +71.7 | 479 x -20.9 | 707 x -167.7 | +1.0 | +3120 | -5084 | 9 | 1 | 140 of 317 |
| k 4 · sell over · all sets · last-10 return share (later than 230 ms) < 0.5 · L 230 ms | 1605 | 936 x +81.6 | 227 x -16.9 | 442 x -312.7 | -40.9 | -65690 | -5033 | 1 | 12 | 97 of 217 |
| k 4 · sell over · all sets · last-10 return share (later than 230 ms) 0.5-0.7 · L 230 ms | 4543 | 2911 x +80.3 | 582 x -28.6 | 1050 x -316.2 | -25.3 | -114955 | -5291 | 14 | 23 | 111 of 277 |
| k 4 · sell over · all sets · last-10 return share (later than 230 ms) 0.7-0.8 · L 230 ms | 4559 | 3041 x +90.1 | 515 x -32.5 | 1003 x -285.0 | -6.3 | -28537 | -7722 | 21 | 26 | 82 of 249 |
| k 4 · sell over · all sets · last-10 return share (later than 230 ms) >= 0.9 · L 230 ms | 1041 | 706 x +94.9 | 120 x -37.7 | 215 x -297.5 | -1.4 | -1483 | -3084 | 2 | 4 | 59 of 143 |
| k 4 · sell over · all sets · last-10 key n/a (< 10 visible outcomes) · L 230 ms | 3000 | 1725 x +65.7 | 451 x -21.6 | 824 x -223.3 | -26.8 | -80496 | -4254 | 9 | 1 | 102 of 316 |
| k 8 · buy under · all sets · last-10 return share (later than 230 ms) < 0.5 · L 230 ms | 339 | 173 x +124.8 | 99 x -13.7 | 67 x -455.4 | -30.3 | -10281 | -5422 | 0 | 3 | 47 of 84 |
| k 8 · buy under · all sets · last-10 return share (later than 230 ms) 0.5-0.7 · L 230 ms | 296 | 145 x +149.2 | 108 x -24.9 | 43 x -357.5 | +12.0 | +3561 | -1444 | 0 | 0 | 39 of 67 |
| k 8 · buy under · all sets · last-10 return share (later than 230 ms) 0.7-0.8 · L 230 ms | 147 | 85 x +254.0 | 48 x -0.3 | 14 x -591.1 | +90.5 | +13296 | -2160 | 0 | 2 | 28 of 42 |
| k 8 · buy under · all sets · last-10 return share (later than 230 ms) >= 0.9 · L 230 ms | 36 | 27 x +172.8 | 4 x -119.6 | 5 x -667.3 | +23.6 | +851 | -1463 | 0 | 0 | 3 of 5 |
| k 8 · buy under · all sets · last-10 key n/a (< 10 visible outcomes) · L 230 ms | 2253 | 1095 x +167.9 | 808 x -10.8 | 350 x -373.0 | +19.8 | +44527 | -8269 | 5 | 5 | 182 of 301 |
| k 8 · sell over · all sets · last-10 return share (later than 230 ms) < 0.5 · L 230 ms | 452 | 236 x +176.0 | 136 x -22.2 | 80 x -573.3 | -16.3 | -7354 | -9931 | 0 | 2 | 58 of 95 |
| k 8 · sell over · all sets · last-10 return share (later than 230 ms) 0.5-0.7 · L 230 ms | 400 | 194 x +191.0 | 124 x -10.6 | 82 x -524.5 | -18.2 | -7280 | -2586 | 0 | 6 | 45 of 88 |
| k 8 · sell over · all sets · last-10 return share (later than 230 ms) 0.7-0.8 · L 230 ms | 178 | 105 x +220.5 | 45 x -8.6 | 28 x -372.1 | +69.4 | +12351 | -1178 | 0 | 3 | 30 of 47 |
| k 8 · sell over · all sets · last-10 return share (later than 230 ms) >= 0.9 · L 230 ms | 55 | 39 x +193.3 | 11 x -84.7 | 5 x -390.1 | +84.6 | +4656 | -501 | 0 | 0 | 5 of 11 |
| k 8 · sell over · all sets · last-10 key n/a (< 10 visible outcomes) · L 230 ms | 2183 | 997 x +146.6 | 682 x -14.5 | 504 x -540.5 | -62.4 | -136190 | -7706 | 4 | 10 | 127 of 287 |
| k 16 · buy under · all sets · last-10 return share (later than 230 ms) < 0.5 · L 230 ms | 3 | 2 x +184.3 | 1 x -104.0 | 0 | +88.2 | +265 | -104 | 0 | 0 | 1 of 1 |
| k 16 · buy under · all sets · last-10 return share (later than 230 ms) 0.5-0.7 · L 230 ms | 0 | | | | | | | | | | |
| k 16 · buy under · all sets · last-10 return share (later than 230 ms) 0.7-0.8 · L 230 ms | 2 | 0 | 2 x +62.7 | 0 | +62.7 | +125 | +15 | 0 | 0 | 1 of 1 |
| k 16 · buy under · all sets · last-10 return share (later than 230 ms) >= 0.9 · L 230 ms | 0 | | | | | | | | | | |
| k 16 · buy under · all sets · last-10 key n/a (< 10 visible outcomes) · L 230 ms | 447 | 151 x +258.5 | 241 x +16.7 | 55 x -652.3 | +16.1 | +7192 | -8214 | 1 | 3 | 125 of 191 |
| k 16 · sell over · all sets · last-10 return share (later than 230 ms) < 0.5 · L 230 ms | 17 | 8 x +614.5 | 8 x +154.6 | 1 x -851.2 | +311.9 | +5302 | -851 | 0 | 0 | 6 of 7 |
| k 16 · sell over · all sets · last-10 return share (later than 230 ms) 0.5-0.7 · L 230 ms | 2 | 2 x +175.7 | 0 | 0 | +175.7 | +351 | +139 | 0 | 0 | 1 of 1 |
| k 16 · sell over · all sets · last-10 return share (later than 230 ms) 0.7-0.8 · L 230 ms | 0 | | | | | | | | | | |
| k 16 · sell over · all sets · last-10 return share (later than 230 ms) >= 0.9 · L 230 ms | 4 | 4 x +247.2 | 0 | 0 | +247.2 | +989 | +198 | 0 | 0 | 1 of 1 |
| k 16 · sell over · all sets · last-10 key n/a (< 10 visible outcomes) · L 230 ms | 593 | 216 x +339.7 | 283 x +11.5 | 94 x -785.1 | +4.8 | +2827 | -7673 | 17 | 4 | 115 of 191 |
| k 4 · buy under · new set · last-10 return share (later than 230 ms) < 0.5 · L 230 ms | 819 | 459 x +18.3 | 131 x -6.9 | 229 x -84.2 | -14.4 | -11791 | -1301 | 2 | 5 | 43 of 109 |
| k 4 · buy under · new set · last-10 return share (later than 230 ms) 0.5-0.7 · L 230 ms | 1713 | 978 x +21.7 | 239 x -7.7 | 496 x -67.0 | -8.1 | -13850 | -933 | 5 | 6 | 36 of 128 |
| k 4 · buy under · new set · last-10 return share (later than 230 ms) 0.7-0.8 · L 230 ms | 1200 | 713 x +19.6 | 168 x -8.2 | 319 x -66.1 | -7.1 | -8470 | -1855 | 6 | 6 | 29 of 102 |
| k 4 · buy under · new set · last-10 return share (later than 230 ms) >= 0.9 · L 230 ms | 139 | 85 x +20.9 | 23 x -13.7 | 31 x -72.8 | -5.7 | -793 | -229 | 1 | 0 | 10 of 35 |
| k 4 · buy under · new set · last-10 key n/a (< 10 visible outcomes) · L 230 ms | 1456 | 832 x +21.2 | 239 x -9.5 | 385 x -67.6 | -7.3 | -10678 | -1853 | 5 | 1 | 52 of 158 |
| k 4 · sell over · new set · last-10 return share (later than 230 ms) < 0.5 · L 230 ms | 697 | 389 x +18.5 | 116 x -7.5 | 192 x -70.1 | -10.2 | -7126 | -803 | 0 | 6 | 44 of 107 |
| k 4 · sell over · new set · last-10 return share (later than 230 ms) 0.5-0.7 · L 230 ms | 1632 | 974 x +18.8 | 224 x -7.9 | 434 x -57.0 | -5.0 | -8215 | -539 | 5 | 14 | 41 of 125 |
| k 4 · sell over · new set · last-10 return share (later than 230 ms) 0.7-0.8 · L 230 ms | 1124 | 659 x +20.4 | 131 x -9.6 | 334 x -62.2 | -7.7 | -8602 | -801 | 10 | 11 | 16 of 102 |
| k 4 · sell over · new set · last-10 return share (later than 230 ms) >= 0.9 · L 230 ms | 224 | 153 x +21.4 | 22 x -16.3 | 49 x -69.6 | -2.2 | -496 | -439 | 0 | 0 | 17 of 40 |
| k 4 · sell over · new set · last-10 key n/a (< 10 visible outcomes) · L 230 ms | 1438 | 799 x +19.9 | 230 x -9.9 | 409 x -70.9 | -10.7 | -15403 | -1009 | 5 | 1 | 45 of 157 |
| k 8 · buy under · new set · last-10 return share (later than 230 ms) < 0.5 · L 230 ms | 112 | 58 x +50.3 | 29 x -21.2 | 25 x -306.4 | -47.9 | -5360 | -873 | 0 | 1 | 15 of 28 |
| k 8 · buy under · new set · last-10 return share (later than 230 ms) 0.5-0.7 · L 230 ms | 75 | 26 x +21.1 | 36 x -3.0 | 13 x -93.2 | -10.3 | -772 | -210 | 0 | 0 | 7 of 17 |
| k 8 · buy under · new set · last-10 return share (later than 230 ms) 0.7-0.8 · L 230 ms | 7 | 3 x +46.0 | 2 x +0.1 | 2 x -40.9 | +8.1 | +56 | -58 | 0 | 0 | 3 of 4 |
| k 8 · buy under · new set · last-10 return share (later than 230 ms) >= 0.9 · L 230 ms | 0 | | | | | | | | | | |
| k 8 · buy under · new set · last-10 key n/a (< 10 visible outcomes) · L 230 ms | 904 | 391 x +35.7 | 354 x -4.0 | 159 x -93.8 | -2.6 | -2359 | -1632 | 2 | 3 | 85 of 147 |
| k 8 · sell over · new set · last-10 return share (later than 230 ms) < 0.5 · L 230 ms | 102 | 45 x +36.7 | 32 x -5.0 | 25 x -78.4 | -4.6 | -468 | -228 | 0 | 2 | 11 of 22 |
| k 8 · sell over · new set · last-10 return share (later than 230 ms) 0.5-0.7 · L 230 ms | 52 | 26 x +40.7 | 18 x +1.1 | 8 x -128.0 | +1.0 | +53 | -267 | 0 | 2 | 8 of 13 |
| k 8 · sell over · new set · last-10 return share (later than 230 ms) 0.7-0.8 · L 230 ms | 2 | 0 | 1 x -9.2 | 1 x -64.3 | -36.7 | -73 | -64 | 0 | 0 | 0 of 2 |
| k 8 · sell over · new set · last-10 return share (later than 230 ms) >= 0.9 · L 230 ms | 1 | 0 | 1 x -12.0 | 0 | -12.0 | -12 | -12 | 0 | 0 | 0 of 1 |
| k 8 · sell over · new set · last-10 key n/a (< 10 visible outcomes) · L 230 ms | 811 | 329 x +37.6 | 308 x -8.0 | 174 x -92.3 | -7.6 | -6160 | -897 | 2 | 10 | 60 of 137 |
| k 16 · buy under · new set · last-10 return share (later than 230 ms) < 0.5 · L 230 ms | 3 | 2 x +184.3 | 1 x -104.0 | 0 | +88.2 | +265 | -104 | 0 | 0 | 1 of 1 |
| k 16 · buy under · new set · last-10 return share (later than 230 ms) 0.5-0.7 · L 230 ms | 0 | | | | | | | | | | |
| k 16 · buy under · new set · last-10 return share (later than 230 ms) 0.7-0.8 · L 230 ms | 0 | | | | | | | | | | |
| k 16 · buy under · new set · last-10 return share (later than 230 ms) >= 0.9 · L 230 ms | 0 | | | | | | | | | | |
| k 16 · buy under · new set · last-10 key n/a (< 10 visible outcomes) · L 230 ms | 190 | 56 x +82.1 | 106 x +13.0 | 28 x -288.4 | -11.0 | -2099 | -1175 | 0 | 2 | 56 of 87 |
| k 16 · sell over · new set · last-10 return share (later than 230 ms) < 0.5 · L 230 ms | 0 | | | | | | | | | | |
| k 16 · sell over · new set · last-10 return share (later than 230 ms) 0.5-0.7 · L 230 ms | 0 | | | | | | | | | | |
| k 16 · sell over · new set · last-10 return share (later than 230 ms) 0.7-0.8 · L 230 ms | 0 | | | | | | | | | | |
| k 16 · sell over · new set · last-10 return share (later than 230 ms) >= 0.9 · L 230 ms | 0 | | | | | | | | | | |
| k 16 · sell over · new set · last-10 key n/a (< 10 visible outcomes) · L 230 ms | 157 | 45 x +54.1 | 91 x +5.7 | 21 x -151.2 | -1.4 | -220 | -723 | 0 | 2 | 43 of 70 |

## 7b. The tradable selector by set: trailing 60-min range >= x % at the fill; old set (picked by same-day size, NOT tradable) against the new random set

| cut | N | wins n x bps | small n x bps | big losses n x bps | net / fill | net sum, bps | worst fill | wins paying taker (marketable at arm) | open at day end | positive coin-days |
|---|---|---|---|---|---|---|---|---|---|---|
| k 4 · buy under · range >= 10 % · old · L 4 ms | 4260 | 3006 x +177.2 | 512 x -53.6 | 742 x -576.7 | +18.1 | +77316 | -8251 | 37 | 12 | 80 of 124 |
| k 4 · buy under · range >= 10 % · old · L 230 ms | 4260 | 3006 x +177.2 | 512 x -53.6 | 742 x -576.7 | +18.2 | +77333 | -8251 | 32 | 12 | 80 of 124 |
| k 4 · buy under · range >= 10 % · new · L 4 ms | 70 | 42 x +161.8 | 11 x +5.8 | 17 x -371.6 | +7.7 | +541 | -816 | 0 | 0 | 5 of 8 |
| k 4 · buy under · range >= 10 % · new · L 230 ms | 70 | 42 x +161.7 | 11 x +5.8 | 17 x -371.6 | +7.7 | +537 | -816 | 1 | 0 | 5 of 8 |
| k 4 · sell over · range >= 10 % · old · L 4 ms | 4234 | 2859 x +166.8 | 471 x -68.7 | 904 x -667.6 | -37.6 | -159038 | -5977 | 3 | 7 | 62 of 123 |
| k 4 · sell over · range >= 10 % · old · L 230 ms | 4234 | 2856 x +166.9 | 472 x -68.6 | 906 x -668.8 | -38.2 | -161766 | -5977 | 4 | 7 | 62 of 123 |
| k 4 · sell over · range >= 10 % · new · L 4 ms | 66 | 37 x +147.9 | 10 x -75.8 | 19 x -304.2 | -16.1 | -1065 | -593 | 1 | 0 | 3 of 10 |
| k 4 · sell over · range >= 10 % · new · L 230 ms | 66 | 37 x +148.0 | 10 x -75.8 | 19 x -304.2 | -16.1 | -1062 | -593 | 0 | 0 | 3 of 10 |
| k 8 · buy under · range >= 10 % · old · L 4 ms | 908 | 521 x +330.6 | 270 x -29.0 | 117 x -924.7 | +61.9 | +56192 | -8269 | 16 | 2 | 79 of 119 |
| k 8 · buy under · range >= 10 % · old · L 230 ms | 908 | 520 x +330.5 | 271 x -29.2 | 117 x -924.7 | +61.4 | +55789 | -8269 | 0 | 2 | 79 of 119 |
| k 8 · buy under · range >= 10 % · new · L 4 ms | 15 | 7 x +286.0 | 7 x -54.7 | 1 x -303.6 | +87.7 | +1315 | -304 | 0 | 0 | 5 of 6 |
| k 8 · buy under · range >= 10 % · new · L 230 ms | 15 | 7 x +286.0 | 7 x -54.7 | 1 x -303.6 | +87.7 | +1315 | -304 | 0 | 0 | 5 of 6 |
| k 8 · sell over · range >= 10 % · old · L 4 ms | 1115 | 579 x +278.8 | 285 x -27.7 | 251 x -989.0 | -84.9 | -94687 | -9931 | 0 | 1 | 63 of 119 |
| k 8 · sell over · range >= 10 % · old · L 230 ms | 1115 | 576 x +279.3 | 285 x -27.7 | 254 x -991.2 | -88.6 | -98781 | -9931 | 0 | 1 | 63 of 119 |
| k 8 · sell over · range >= 10 % · new · L 4 ms | 11 | 3 x +360.8 | 7 x -78.0 | 1 x -286.8 | +22.7 | +250 | -287 | 0 | 0 | 1 of 3 |
| k 8 · sell over · range >= 10 % · new · L 230 ms | 11 | 3 x +360.8 | 7 x -78.0 | 1 x -286.8 | +22.7 | +250 | -287 | 0 | 0 | 1 of 3 |
| k 16 · buy under · range >= 10 % · old · L 4 ms | 109 | 42 x +567.2 | 60 x -6.0 | 7 x -2115.6 | +79.4 | +8653 | -8214 | 0 | 1 | 35 of 54 |
| k 16 · buy under · range >= 10 % · old · L 230 ms | 109 | 42 x +567.2 | 60 x -6.0 | 7 x -2115.6 | +79.4 | +8653 | -8214 | 0 | 1 | 35 of 54 |
| k 16 · buy under · range >= 10 % · new · L 4 ms | 2 | 1 x +1198.9 | 1 x +97.5 | 0 | +648.2 | +1296 | +98 | 0 | 0 | 2 of 2 |
| k 16 · buy under · range >= 10 % · new · L 230 ms | 2 | 1 x +1198.9 | 1 x +97.5 | 0 | +648.2 | +1296 | +98 | 0 | 0 | 2 of 2 |
| k 16 · sell over · range >= 10 % · old · L 4 ms | 263 | 121 x +515.2 | 96 x +32.6 | 46 x -952.8 | +82.3 | +21641 | -4856 | 7 | 0 | 46 of 86 |
| k 16 · sell over · range >= 10 % · old · L 230 ms | 263 | 119 x +512.2 | 96 x +32.6 | 48 x -964.3 | +67.6 | +17787 | -4856 | 17 | 0 | 46 of 86 |
| k 16 · sell over · range >= 10 % · new · L 4 ms | 1 | 0 | 1 x +53.0 | 0 | +53.0 | +53 | +53 | 0 | 0 | 1 of 1 |
| k 16 · sell over · range >= 10 % · new · L 230 ms | 1 | 0 | 1 x +53.0 | 0 | +53.0 | +53 | +53 | 0 | 0 | 1 of 1 |
| k 4 · buy under · range >= 30 % · old · L 4 ms | 790 | 562 x +290.9 | 93 x -61.9 | 135 x -980.0 | +32.2 | +25450 | -6148 | 17 | 2 | 53 of 89 |
| k 4 · buy under · range >= 30 % · old · L 230 ms | 790 | 562 x +291.0 | 93 x -61.9 | 135 x -980.0 | +32.3 | +25495 | -6148 | 4 | 2 | 53 of 89 |
| k 4 · buy under · range >= 30 % · new · L 4 ms | 3 | 1 x +260.3 | 1 x +234.3 | 1 x -420.1 | +24.8 | +75 | -420 | 0 | 0 | 1 of 2 |
| k 4 · buy under · range >= 30 % · new · L 230 ms | 3 | 1 x +260.3 | 1 x +234.3 | 1 x -420.1 | +24.8 | +75 | -420 | 0 | 0 | 1 of 2 |
| k 4 · sell over · range >= 30 % · old · L 4 ms | 702 | 466 x +286.1 | 84 x -121.2 | 152 x -1086.4 | -59.8 | -42010 | -5977 | 1 | 1 | 44 of 87 |
| k 4 · sell over · range >= 30 % · old · L 230 ms | 702 | 465 x +286.3 | 85 x -119.8 | 152 x -1086.4 | -60.1 | -42174 | -5977 | 0 | 1 | 44 of 87 |
| k 4 · sell over · range >= 30 % · new · L 4 ms | 4 | 4 x +278.5 | 0 | 0 | +278.5 | +1114 | +54 | 0 | 0 | 2 of 2 |
| k 4 · sell over · range >= 30 % · new · L 230 ms | 4 | 4 x +278.5 | 0 | 0 | +278.5 | +1114 | +54 | 0 | 0 | 2 of 2 |
| k 8 · buy under · range >= 30 % · old · L 4 ms | 200 | 131 x +510.0 | 47 x -29.3 | 22 x -1381.4 | +175.2 | +35036 | -5422 | 16 | 1 | 42 of 62 |
| k 8 · buy under · range >= 30 % · old · L 230 ms | 200 | 130 x +511.3 | 48 x -30.1 | 22 x -1381.4 | +173.2 | +34633 | -5422 | 0 | 1 | 42 of 62 |
| k 8 · buy under · range >= 30 % · new · L 4 ms | 1 | 0 | 1 x -66.6 | 0 | -66.6 | -67 | -67 | 0 | 0 | 0 of 1 |
| k 8 · buy under · range >= 30 % · new · L 230 ms | 1 | 0 | 1 x -66.6 | 0 | -66.6 | -67 | -67 | 0 | 0 | 0 of 1 |
| k 8 · sell over · range >= 30 % · old · L 4 ms | 197 | 102 x +451.5 | 55 x -22.4 | 40 x -1575.9 | -92.5 | -18218 | -9931 | 0 | 0 | 45 of 66 |
| k 8 · sell over · range >= 30 % · old · L 230 ms | 197 | 102 x +451.5 | 55 x -22.4 | 40 x -1575.9 | -92.5 | -18218 | -9931 | 0 | 0 | 45 of 66 |
| k 8 · sell over · range >= 30 % · new · L 4 ms | 0 | | | | | | | | | | |
| k 8 · sell over · range >= 30 % · new · L 230 ms | 0 | | | | | | | | | | |
| k 16 · buy under · range >= 30 % · old · L 4 ms | 21 | 12 x +788.9 | 8 x -76.4 | 1 x -625.6 | +391.9 | +8231 | -1057 | 0 | 0 | 13 of 17 |
| k 16 · buy under · range >= 30 % · old · L 230 ms | 21 | 12 x +788.9 | 8 x -76.4 | 1 x -625.6 | +391.9 | +8231 | -1057 | 0 | 0 | 13 of 17 |
| k 16 · buy under · range >= 30 % · new · L 4 ms | 0 | | | | | | | | | | |
| k 16 · buy under · range >= 30 % · new · L 230 ms | 0 | | | | | | | | | | |
| k 16 · sell over · range >= 30 % · old · L 4 ms | 50 | 29 x +909.8 | 14 x +141.5 | 7 x -1539.8 | +351.7 | +17586 | -2252 | 7 | 0 | 13 of 21 |
| k 16 · sell over · range >= 30 % · old · L 230 ms | 50 | 29 x +908.6 | 14 x +141.5 | 7 x -1539.8 | +351.0 | +17551 | -2252 | 17 | 0 | 13 of 21 |
| k 16 · sell over · range >= 30 % · new · L 4 ms | 0 | | | | | | | | | | |
| k 16 · sell over · range >= 30 % · new · L 230 ms | 0 | | | | | | | | | | |

## 7c. By month, trailing range >= x %: net sum bps (fills), L 4 ms | L 230 ms; positive months in the last column

| cut | 2026-06 | 2026-07 | 2026-08 | 2026-09 | 2026-10 | 2026-11 | positive months L 4 / L 230 |
|---|---|---|---|---|---|---|---|
| range >= 10 % · k 4 · buy under · all | +3837 / +3834 (747) | +15181 / +15181 (630) | +24163 / +24209 (804) | +6771 / +6764 (807) | +9486 / +9482 (727) | +18419 / +18402 (615) | 6 / 6 of 6 |
| range >= 10 % · k 4 · buy under · old | +4389 / +4389 (700) | +15181 / +15181 (630) | +23455 / +23500 (787) | +6662 / +6655 (806) | +9486 / +9482 (727) | +18144 / +18127 (610) | 6 / 6 of 6 |
| range >= 10 % · k 4 · buy under · new | -552 / -555 (47) | +0 / +0 (0) | +709 / +709 (17) | +110 / +110 (1) | +0 / +0 (0) | +275 / +275 (5) | 3 / 3 of 6 |
| range >= 10 % · k 4 · sell over · all | -7000 / -6996 (717) | -15189 / -15189 (699) | -74649 / -76898 (761) | -29522 / -29526 (783) | -10067 / -10234 (744) | -23676 / -23985 (596) | 0 / 0 of 6 |
| range >= 10 % · k 4 · sell over · old | -6801 / -6801 (672) | -15189 / -15189 (699) | -73912 / -76160 (752) | -29405 / -29408 (782) | -9683 / -9850 (741) | -24048 / -24357 (588) | 0 / 0 of 6 |
| range >= 10 % · k 4 · sell over · new | -198 / -195 (45) | +0 / +0 (0) | -738 / -738 (9) | -118 / -118 (1) | -384 / -384 (3) | +372 / +372 (8) | 1 / 1 of 6 |
| range >= 10 % · k 8 · buy under · all | +11474 / +11015 (141) | -496 / -496 (97) | +25055 / +25108 (193) | +7425 / +7425 (200) | +4097 / +4101 (169) | +9952 / +9952 (123) | 5 / 5 of 6 |
| range >= 10 % · k 8 · buy under · old | +10833 / +10374 (132) | -496 / -496 (97) | +24723 / +24775 (189) | +7425 / +7425 (200) | +4097 / +4101 (169) | +9610 / +9610 (121) | 5 / 5 of 6 |
| range >= 10 % · k 8 · buy under · new | +641 / +641 (9) | +0 / +0 (0) | +333 / +333 (4) | +0 / +0 (0) | +0 / +0 (0) | +342 / +342 (2) | 3 / 3 of 6 |
| range >= 10 % · k 8 · sell over · all | +6766 / +6766 (163) | -4382 / -4382 (160) | -54925 / -57151 (194) | -16779 / -17685 (216) | -12505 / -13466 (244) | -12612 / -12612 (149) | 1 / 1 of 6 |
| range >= 10 % · k 8 · sell over · old | +6121 / +6121 (155) | -4382 / -4382 (160) | -54555 / -56781 (192) | -16779 / -17685 (216) | -12505 / -13466 (244) | -12588 / -12588 (148) | 1 / 1 of 6 |
| range >= 10 % · k 8 · sell over · new | +644 / +644 (8) | +0 / +0 (0) | -370 / -370 (2) | +0 / +0 (0) | +0 / +0 (0) | -24 / -24 (1) | 1 / 1 of 6 |
| range >= 10 % · k 16 · buy under · all | +977 / +977 (19) | -5934 / -5934 (7) | +2937 / +2937 (18) | +3346 / +3346 (30) | +4302 / +4302 (22) | +4322 / +4322 (15) | 5 / 5 of 6 |
| range >= 10 % · k 16 · buy under · old | -222 / -222 (18) | -5934 / -5934 (7) | +2839 / +2839 (17) | +3346 / +3346 (30) | +4302 / +4302 (22) | +4322 / +4322 (15) | 4 / 4 of 6 |
| range >= 10 % · k 16 · buy under · new | +1199 / +1199 (1) | +0 / +0 (0) | +98 / +98 (1) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | 2 / 2 of 6 |
| range >= 10 % · k 16 · sell over · all | +1786 / +1786 (26) | +3257 / +3257 (39) | +19821 / +19786 (44) | -7632 / -10506 (34) | +10135 / +9190 (76) | -5672 / -5672 (45) | 4 / 4 of 6 |
| range >= 10 % · k 16 · sell over · old | +1733 / +1733 (25) | +3257 / +3257 (39) | +19821 / +19786 (44) | -7632 / -10506 (34) | +10135 / +9190 (76) | -5672 / -5672 (45) | 4 / 4 of 6 |
| range >= 10 % · k 16 · sell over · new | +53 / +53 (1) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | 1 / 1 of 6 |
| range >= 30 % · k 4 · buy under · all | -1407 / -1407 (131) | +4497 / +4497 (109) | +17840 / +17893 (174) | +8702 / +8695 (151) | -6989 / -6989 (135) | +2880 / +2880 (93) | 4 / 4 of 6 |
| range >= 30 % · k 4 · buy under · old | -1247 / -1247 (129) | +4497 / +4497 (109) | +17840 / +17893 (174) | +8702 / +8695 (151) | -6989 / -6989 (135) | +2646 / +2646 (92) | 4 / 4 of 6 |
| range >= 30 % · k 4 · buy under · new | -160 / -160 (2) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +234 / +234 (1) | 1 / 1 of 6 |
| range >= 30 % · k 4 · sell over · all | -9558 / -9558 (100) | -12524 / -12524 (100) | +5928 / +5928 (123) | -869 / -869 (132) | -7771 / -7935 (151) | -16102 / -16102 (100) | 1 / 1 of 6 |
| range >= 30 % · k 4 · sell over · old | -10197 / -10197 (98) | -12524 / -12524 (100) | +5928 / +5928 (123) | -869 / -869 (132) | -7771 / -7935 (151) | -16577 / -16577 (98) | 1 / 1 of 6 |
| range >= 30 % · k 4 · sell over · new | +640 / +640 (2) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +474 / +474 (2) | 2 / 2 of 6 |
| range >= 30 % · k 8 · buy under · all | +9029 / +8570 (38) | -3328 / -3328 (19) | +18545 / +18597 (59) | +2701 / +2701 (27) | +2765 / +2768 (31) | +5258 / +5258 (27) | 5 / 5 of 6 |
| range >= 30 % · k 8 · buy under · old | +9095 / +8636 (37) | -3328 / -3328 (19) | +18545 / +18597 (59) | +2701 / +2701 (27) | +2765 / +2768 (31) | +5258 / +5258 (27) | 5 / 5 of 6 |
| range >= 30 % · k 8 · buy under · new | -67 / -67 (1) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | 0 / 0 of 6 |
| range >= 30 % · k 8 · sell over · all | +565 / +565 (24) | -6845 / -6845 (28) | +5128 / +5128 (30) | -1915 / -1915 (29) | -15496 / -15496 (56) | +346 / +346 (30) | 3 / 3 of 6 |
| range >= 30 % · k 8 · sell over · old | +565 / +565 (24) | -6845 / -6845 (28) | +5128 / +5128 (30) | -1915 / -1915 (29) | -15496 / -15496 (56) | +346 / +346 (30) | 3 / 3 of 6 |
| range >= 30 % · k 8 · sell over · new | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | 0 / 0 of 6 |
| range >= 30 % · k 16 · buy under · all | +2781 / +2781 (6) | +1158 / +1158 (2) | -413 / -413 (3) | +1291 / +1291 (2) | +1111 / +1111 (5) | +2303 / +2303 (3) | 5 / 5 of 6 |
| range >= 30 % · k 16 · buy under · old | +2781 / +2781 (6) | +1158 / +1158 (2) | -413 / -413 (3) | +1291 / +1291 (2) | +1111 / +1111 (5) | +2303 / +2303 (3) | 5 / 5 of 6 |
| range >= 30 % · k 16 · buy under · new | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | 0 / 0 of 6 |
| range >= 30 % · k 16 · sell over · all | -2041 / -2041 (3) | +1537 / +1537 (4) | +18459 / +18424 (23) | -3754 / -3754 (5) | +3293 / +3293 (8) | +92 / +92 (7) | 4 / 4 of 6 |
| range >= 30 % · k 16 · sell over · old | -2041 / -2041 (3) | +1537 / +1537 (4) | +18459 / +18424 (23) | -3754 / -3754 (5) | +3293 / +3293 (8) | +92 / +92 (7) | 4 / 4 of 6 |
| range >= 30 % · k 16 · sell over · new | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | 0 / 0 of 6 |

## 8. Time-shift twin (null of the exit machinery: same fills replayed 3600 s away, entry = the print there, same target distance; no wick context) against the real fills, buy under / sell over

| cut | real fills | twin fills | real net / fill | twin net / fill | real − twin | twin wins n x bps | twin small n x bps | twin big n x bps |
|---|---|---|---|---|---|---|---|---|
| k 4 · buy under · L 4 ms | 14867 | 14824 | +1.4 | -5.4 | +6.8 | 8493 x +78.5 | 2938 x -25.8 | 3393 x -198.0 |
| k 4 · sell over · L 4 ms | 14748 | 14719 | -19.5 | -14.4 | -5.1 | 8464 x +76.5 | 2819 x -25.9 | 3436 x -228.9 |
| k 8 · buy under · L 4 ms | 3071 | 3063 | +17.7 | -6.4 | +24.1 | 1106 x +138.1 | 1444 x -21.2 | 513 x -276.1 |
| k 8 · sell over · L 4 ms | 3268 | 3263 | -39.7 | -24.7 | -15.0 | 1178 x +153.5 | 1457 x -26.4 | 628 x -355.1 |
| k 16 · buy under · L 4 ms | 452 | 450 | +19.7 | +14.1 | +5.6 | 86 x +261.5 | 333 x -14.6 | 31 x -363.9 |
| k 16 · sell over · L 4 ms | 616 | 616 | +21.6 | +3.9 | +17.7 | 160 x +330.9 | 394 x -27.9 | 62 x -637.7 |
| k 4 · buy under · L 230 ms | 14867 | 14824 | +1.1 | -5.4 | +6.6 | 8493 x +78.5 | 2938 x -25.8 | 3393 x -198.0 |
| k 4 · sell over · L 230 ms | 14748 | 14719 | -19.8 | -14.4 | -5.4 | 8462 x +76.5 | 2820 x -25.9 | 3437 x -228.9 |
| k 8 · buy under · L 230 ms | 3071 | 3063 | +17.0 | -6.4 | +23.4 | 1106 x +138.1 | 1444 x -21.2 | 513 x -276.1 |
| k 8 · sell over · L 230 ms | 3268 | 3263 | -41.0 | -24.7 | -16.3 | 1178 x +153.5 | 1457 x -26.4 | 628 x -355.1 |
| k 16 · buy under · L 230 ms | 452 | 450 | +16.7 | +14.1 | +2.6 | 86 x +261.5 | 333 x -14.6 | 31 x -363.9 |
| k 16 · sell over · L 230 ms | 616 | 616 | +15.4 | +3.9 | +11.5 | 160 x +330.9 | 394 x -27.9 | 62 x -637.7 |

## 9. Coin-hours of the sample in the causal states (for the ceiling in `ceiling.md`): hours with trailing 60-min range >= x % on the 100-ms grid

| set | coin-days | coin-hours >= 3 % | >= 10 % | >= 30 % |
|---|---|---|---|---|
| old | 159 | 2848.8 | 1462.1 | 241.4 |
| new | 160 | 374.7 | 34.3 | 1.9 |
