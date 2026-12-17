# TK-1125 pass 2: resting limits, no stop, exit armed at fill + L (measured, seen data, descriptive; fees maker 1.4 / taker 3.5 bps a side)

coin-days done 319 of 320 planned (old set of pass 1: 159, new random set: 160), wall 172 s, fills 37022; coin-days that hit the per-call event cap: 0

Assumptions (not measurements): no hard stop; time-out 600 s then taker at the next print; open at the day end = marked to the last print, taker; exit limit marketable at arm time (last print already through the centre) pays taker; one fill per rung (side, k) at a time; capacity = notional printed in the sweep, the queue ahead of us not seen; size has no market impact. Vessels: wins = exit at the centre; small = other exits with net > −D; big = net ≤ −D (D = the fill's own distance level → centre, bps).

## 0. Reconciliation of the first-passage line (L 0) with pass 1 is in `recon.md`

## 1. The four vessels per depth, side and latency (all 319 coin-days)

| cut | N | wins n x bps | small n x bps | big losses n x bps | net / fill | net sum, bps | worst fill | wins paying taker (marketable at arm) | open at day end | positive coin-days |
|---|---|---|---|---|---|---|---|---|---|---|
| k 4 · buy under · L 0 (instant, old first passage) | 14867 | 9647 x +87.3 | 2096 x -19.7 | 3124 x -227.2 | +6.1 | +91398 | -8248 | 0 | 53 | 131 of 317 |
| k 4 · buy under · L 2 ms | 14867 | 9576 x +86.9 | 2121 x -20.4 | 3170 x -232.7 | +3.4 | +50806 | -8248 | 87 | 54 | 129 of 317 |
| k 4 · buy under · L 4 ms | 14867 | 9568 x +86.8 | 2123 x -20.4 | 3176 x -233.6 | +3.1 | +45587 | -8248 | 63 | 54 | 128 of 317 |
| k 4 · buy under · L 230 ms | 14867 | 9556 x +86.9 | 2126 x -20.4 | 3185 x -233.9 | +2.8 | +41594 | -8248 | 75 | 54 | 128 of 317 |
| k 4 · sell over · L 0 (instant, old first passage) | 14748 | 9447 x +83.8 | 1980 x -24.9 | 3321 x -270.4 | -10.6 | -155611 | -7720 | 0 | 66 | 87 of 316 |
| k 4 · sell over · L 2 ms | 14748 | 9341 x +83.3 | 2011 x -24.6 | 3396 x -286.3 | -16.5 | -243862 | -7720 | 27 | 66 | 84 of 316 |
| k 4 · sell over · L 4 ms | 14748 | 9327 x +83.2 | 2012 x -24.6 | 3409 x -290.0 | -17.8 | -261952 | -7720 | 18 | 66 | 84 of 316 |
| k 4 · sell over · L 230 ms | 14748 | 9319 x +83.2 | 2014 x -24.6 | 3415 x -290.5 | -18.0 | -265797 | -7720 | 47 | 66 | 83 of 316 |
| k 8 · buy under · L 0 (instant, old first passage) | 3071 | 1550 x +166.7 | 1067 x -10.6 | 454 x -399.7 | +21.4 | +65639 | -8266 | 0 | 10 | 189 of 301 |
| k 8 · buy under · L 2 ms | 3071 | 1533 x +167.2 | 1079 x -10.4 | 459 x -403.4 | +19.5 | +60028 | -8266 | 23 | 10 | 189 of 301 |
| k 8 · buy under · L 4 ms | 3071 | 1533 x +167.2 | 1079 x -10.4 | 459 x -403.4 | +19.5 | +60026 | -8266 | 24 | 10 | 189 of 301 |
| k 8 · buy under · L 230 ms | 3071 | 1525 x +167.3 | 1085 x -10.2 | 461 x -404.0 | +18.8 | +57811 | -8266 | 5 | 10 | 188 of 301 |
| k 8 · sell over · L 0 (instant, old first passage) | 3268 | 1645 x +165.4 | 1002 x -13.5 | 621 x -469.2 | -10.1 | -32851 | -9928 | 0 | 21 | 138 of 287 |
| k 8 · sell over · L 2 ms | 3268 | 1584 x +164.0 | 1015 x -13.4 | 669 x -530.3 | -33.2 | -108636 | -9928 | 6 | 21 | 133 of 287 |
| k 8 · sell over · L 4 ms | 3268 | 1574 x +163.8 | 1016 x -13.6 | 678 x -542.1 | -37.8 | -123421 | -9928 | 2 | 21 | 132 of 287 |
| k 8 · sell over · L 230 ms | 3268 | 1571 x +163.8 | 1016 x -13.6 | 681 x -544.8 | -39.0 | -127514 | -9928 | 4 | 21 | 132 of 287 |
| k 16 · buy under · L 0 (instant, old first passage) | 452 | 161 x +257.6 | 242 x +19.9 | 49 x -653.2 | +31.6 | +14289 | -8212 | 0 | 3 | 129 of 191 |
| k 16 · buy under · L 2 ms | 452 | 155 x +258.4 | 244 x +19.6 | 53 x -659.7 | +21.8 | +9862 | -8212 | 1 | 3 | 127 of 191 |
| k 16 · buy under · L 4 ms | 452 | 155 x +258.4 | 244 x +19.6 | 53 x -659.7 | +21.8 | +9860 | -8212 | 2 | 3 | 127 of 191 |
| k 16 · buy under · L 230 ms | 452 | 153 x +258.8 | 245 x +19.0 | 54 x -661.1 | +18.9 | +8544 | -8212 | 1 | 3 | 127 of 191 |
| k 16 · sell over · L 0 (instant, old first passage) | 616 | 251 x +349.9 | 282 x +17.8 | 83 x -774.2 | +46.4 | +28584 | -7671 | 0 | 4 | 123 of 191 |
| k 16 · sell over · L 2 ms | 616 | 233 x +350.7 | 291 x +18.0 | 92 x -776.7 | +25.2 | +15508 | -7671 | 1 | 4 | 120 of 191 |
| k 16 · sell over · L 4 ms | 616 | 232 x +350.5 | 291 x +18.0 | 93 x -773.6 | +23.7 | +14609 | -7671 | 7 | 4 | 120 of 191 |
| k 16 · sell over · L 230 ms | 616 | 230 x +347.5 | 291 x +18.0 | 95 x -783.2 | +17.5 | +10773 | -7671 | 17 | 4 | 120 of 191 |

## 2. Old set (pass 1's 160) against new random set (160), buy under and sell over, L 4 ms and L 230 ms

| cut | N | wins n x bps | small n x bps | big losses n x bps | net / fill | net sum, bps | worst fill | wins paying taker (marketable at arm) | open at day end | positive coin-days |
|---|---|---|---|---|---|---|---|---|---|---|
| k 4 · buy under · old · L 4 ms | 9540 | 6494 x +117.6 | 1229 x -30.1 | 1817 x -356.7 | +8.2 | +78385 | -8248 | 55 | 36 | 88 of 159 |
| k 4 · buy under · old · L 230 ms | 9540 | 6489 x +117.6 | 1231 x -30.0 | 1820 x -356.4 | +8.1 | +77591 | -8248 | 56 | 36 | 88 of 159 |
| k 4 · buy under · new · L 4 ms | 5327 | 3074 x +21.9 | 894 x -7.1 | 1359 x -69.0 | -6.2 | -32799 | -1852 | 8 | 18 | 40 of 158 |
| k 4 · buy under · new · L 230 ms | 5327 | 3067 x +21.8 | 895 x -7.2 | 1365 x -70.6 | -6.8 | -35997 | -1852 | 19 | 18 | 40 of 158 |
| k 4 · sell over · old · L 4 ms | 9633 | 6351 x +112.5 | 1207 x -36.0 | 2075 x -434.9 | -24.0 | -231393 | -7720 | 11 | 34 | 48 of 159 |
| k 4 · sell over · old · L 230 ms | 9633 | 6345 x +112.5 | 1209 x -35.9 | 2079 x -435.6 | -24.4 | -235118 | -7720 | 27 | 34 | 47 of 159 |
| k 4 · sell over · new · L 4 ms | 5115 | 2976 x +20.7 | 805 x -7.5 | 1334 x -64.7 | -6.0 | -30559 | -1006 | 7 | 32 | 36 of 157 |
| k 4 · sell over · new · L 230 ms | 5115 | 2974 x +20.7 | 805 x -7.5 | 1336 x -64.6 | -6.0 | -30679 | -1006 | 20 | 32 | 36 of 157 |
| k 8 · buy under · old · L 4 ms | 1973 | 1050 x +226.3 | 647 x -15.2 | 276 x -591.1 | +32.8 | +64681 | -8266 | 22 | 6 | 97 of 154 |
| k 8 · buy under · old · L 230 ms | 1973 | 1047 x +226.3 | 650 x -15.0 | 276 x -591.1 | +32.5 | +64057 | -8266 | 3 | 6 | 97 of 154 |
| k 8 · buy under · new · L 4 ms | 1098 | 483 x +38.8 | 432 x -3.2 | 183 x -120.2 | -4.2 | -4655 | -1629 | 2 | 4 | 92 of 147 |
| k 8 · buy under · new · L 230 ms | 1098 | 478 x +38.0 | 435 x -3.0 | 185 x -124.7 | -5.7 | -6246 | -1629 | 2 | 4 | 91 of 147 |
| k 8 · sell over · old · L 4 ms | 2300 | 1174 x +206.4 | 644 x -18.3 | 482 x -724.6 | -51.6 | -118720 | -9928 | 0 | 7 | 67 of 150 |
| k 8 · sell over · old · L 230 ms | 2300 | 1171 x +206.4 | 644 x -18.3 | 485 x -727.4 | -53.4 | -122813 | -9928 | 2 | 7 | 67 of 150 |
| k 8 · sell over · new · L 4 ms | 968 | 400 x +38.9 | 372 x -5.4 | 196 x -93.2 | -4.9 | -4701 | -894 | 2 | 14 | 65 of 137 |
| k 8 · sell over · new · L 230 ms | 968 | 400 x +38.9 | 372 x -5.4 | 196 x -93.2 | -4.9 | -4701 | -894 | 2 | 14 | 65 of 137 |
| k 16 · buy under · old · L 4 ms | 259 | 95 x +363.8 | 137 x +22.8 | 27 x -1027.0 | +38.4 | +9956 | -8212 | 2 | 1 | 69 of 104 |
| k 16 · buy under · old · L 230 ms | 259 | 95 x +363.8 | 137 x +22.8 | 27 x -1027.0 | +38.4 | +9958 | -8212 | 1 | 1 | 69 of 104 |
| k 16 · buy under · new · L 4 ms | 193 | 60 x +91.6 | 107 x +15.4 | 26 x -278.2 | -0.5 | -96 | -1172 | 0 | 2 | 58 of 87 |
| k 16 · buy under · new · L 230 ms | 193 | 58 x +86.8 | 108 x +14.1 | 27 x -295.3 | -7.3 | -1414 | -1172 | 0 | 2 | 58 of 87 |
| k 16 · sell over · old · L 4 ms | 459 | 187 x +421.5 | 200 x +22.5 | 72 x -955.9 | +31.6 | +14484 | -7671 | 7 | 2 | 74 of 121 |
| k 16 · sell over · old · L 230 ms | 459 | 185 x +418.6 | 200 x +22.5 | 74 x -963.3 | +23.2 | +10648 | -7671 | 17 | 2 | 74 of 121 |
| k 16 · sell over · new · L 4 ms | 157 | 45 x +55.3 | 91 x +8.3 | 21 x -148.6 | +0.8 | +125 | -720 | 0 | 2 | 46 of 70 |
| k 16 · sell over · new · L 230 ms | 157 | 45 x +55.3 | 91 x +8.3 | 21 x -148.6 | +0.8 | +125 | -720 | 0 | 2 | 46 of 70 |

## 3. By month: net sum bps (fills) — L 4 ms | L 230 ms; months with a positive net sum in the last column

| cut | 2026-06 | 2026-07 | 2026-08 | 2026-09 | 2026-10 | 2026-11 | positive months L 4 / L 230 |
|---|---|---|---|---|---|---|---|
| k 4 · buy under · all | +836 / -998 (2606) | +14017 / +14013 (2378) | +19992 / +19950 (2647) | +11399 / +11291 (2750) | -6335 / -7035 (2359) | +5677 / +4374 (2127) | 5 / 4 of 6 |
| k 4 · buy under · old | +9593 / +9587 (1718) | +16897 / +16899 (1432) | +21410 / +21430 (1551) | +14020 / +13920 (1723) | +554 / -144 (1583) | +15911 / +15899 (1533) | 6 / 5 of 6 |
| k 4 · buy under · new | -8758 / -10585 (888) | -2880 / -2887 (946) | -1418 / -1480 (1096) | -2621 / -2629 (1027) | -6889 / -6891 (776) | -10234 / -11525 (594) | 0 / 0 of 6 |
| k 4 · sell over · all | -14617 / -14623 (2504) | -36120 / -36171 (2489) | -104174 / -106503 (2609) | -36793 / -37486 (2700) | -36145 / -36316 (2373) | -34102 / -34698 (2073) | 0 / 0 of 6 |
| k 4 · sell over · old | -11161 / -11161 (1631) | -31218 / -31264 (1590) | -97780 / -100035 (1569) | -27651 / -28313 (1711) | -32133 / -32303 (1622) | -31451 / -32041 (1510) | 0 / 0 of 6 |
| k 4 · sell over · new | -3456 / -3463 (873) | -4902 / -4907 (899) | -6395 / -6467 (1040) | -9142 / -9173 (989) | -4012 / -4012 (751) | -2651 / -2657 (563) | 0 / 0 of 6 |
| k 8 · buy under · all | +12003 / +11257 (506) | -3186 / -3186 (446) | +27395 / +27429 (597) | +17845 / +17755 (600) | +3857 / +3745 (501) | +2111 / +810 (421) | 5 / 5 of 6 |
| k 8 · buy under · old | +10775 / +10317 (318) | -2838 / -2838 (256) | +26750 / +26781 (348) | +16821 / +16732 (400) | +4205 / +4095 (357) | +8969 / +8969 (294) | 5 / 5 of 6 |
| k 8 · buy under · new | +1228 / +940 (188) | -347 / -347 (190) | +645 / +647 (249) | +1025 / +1023 (200) | -348 / -350 (144) | -6858 / -8159 (127) | 3 / 3 of 6 |
| k 8 · sell over · all | +3660 / +3658 (528) | -6097 / -6097 (580) | -57695 / -59920 (573) | -21726 / -22635 (591) | -23041 / -24002 (586) | -18522 / -18520 (410) | 1 / 1 of 6 |
| k 8 · sell over · old | +5278 / +5276 (357) | -5648 / -5648 (374) | -57443 / -59668 (359) | -20941 / -21847 (409) | -22089 / -23050 (475) | -17876 / -17876 (326) | 1 / 1 of 6 |
| k 8 · sell over · new | -1618 / -1618 (171) | -449 / -449 (206) | -252 / -252 (214) | -785 / -787 (182) | -952 / -952 (111) | -645 / -643 (84) | 0 / 0 of 6 |
| k 16 · buy under · all | +2138 / +2138 (67) | -7188 / -7188 (70) | +4859 / +4859 (84) | +5789 / +5791 (86) | +4504 / +4504 (70) | -242 / -1561 (75) | 4 / 4 of 6 |
| k 16 · buy under · old | -399 / -399 (39) | -7635 / -7635 (30) | +4506 / +4506 (37) | +5739 / +5741 (62) | +4231 / +4231 (51) | +3514 / +3514 (40) | 4 / 4 of 6 |
| k 16 · buy under · new | +2537 / +2537 (28) | +447 / +447 (40) | +353 / +353 (47) | +50 / +50 (24) | +274 / +274 (19) | -3757 / -5075 (35) | 5 / 5 of 6 |
| k 16 · sell over · all | +2477 / +2477 (97) | +4812 / +4812 (120) | +17785 / +17764 (96) | -10770 / -13643 (93) | +6560 / +5617 (123) | -6255 / -6255 (87) | 4 / 4 of 6 |
| k 16 · sell over · old | +3319 / +3319 (62) | +3842 / +3842 (76) | +17478 / +17457 (68) | -10240 / -13112 (65) | +6717 / +5774 (109) | -6631 / -6631 (79) | 4 / 4 of 6 |
| k 16 · sell over · new | -841 / -841 (35) | +970 / +970 (44) | +307 / +307 (28) | -530 / -530 (28) | -157 / -157 (14) | +377 / +377 (8) | 3 / 3 of 6 |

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
| k 4 · buy under | 14867 | +1,797 | -22,229 | -276,293 | -21,375,493 | -16,582 | -224,944 | -863,402 | -1.50 | +0.8 | -139.7 | 2 of 6 | 0.33 |
| k 4 · sell over | 14748 | -21,653 | -154,480 | -758,543 | -46,935,886 | -38,680 | -348,993 | -1,363,290 | -10.47 | -800.6 | -169.9 | 0 of 6 | 0.33 |
| k 8 · buy under | 3071 | +4,948 | +10,766 | -81,321 | -964,518 | -343 | -51,659 | -260,839 | +3.51 | +105.7 | -37.8 | 4 of 6 | 0.33 |
| k 8 · sell over | 3268 | -8,639 | -54,991 | -344,457 | -29,856,912 | -13,878 | -119,121 | -508,194 | -16.83 | -320.0 | -25.7 | 0 of 6 | 0.36 |
| k 16 · buy under | 452 | +1,077 | +2,494 | -14,681 | -57,388 | +234 | -6,611 | -50,095 | +5.52 | +13.8 | +1.8 | 4 of 6 | 0.33 |
| k 16 · sell over | 616 | +984 | +853 | -101,016 | -20,089,357 | -20 | -19,978 | -191,318 | +1.39 | +13.4 | -7.9 | 3 of 6 | 0.39 |

## 6. Tail read, L 4 ms: farthest print against the fill before the exit, in units of the level distance (k d), and the exit timing

| cut | fills | worst fill, bps | worst 5 coin-days net sum | best 5 coin-days net sum | ext/(kd) p50 | p90 | p99 | share >= 2 | >= 5 | wins: exit within 1 s | within 60 s | time-outs | open at day end |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| k 4 · buy under | 14867 | -8248 | -38950 | +41579 | 1.03 | 4.21 | 11.64 | 0.30 | 0.07 | 0.03 | 0.34 | 5245 | 54 |
| k 4 · sell over | 14748 | -7720 | -115027 | +20780 | 1.09 | 4.91 | 14.41 | 0.32 | 0.10 | 0.02 | 0.33 | 5355 | 66 |
| k 8 · buy under | 3071 | -8266 | -28965 | +31535 | 0.73 | 2.88 | 8.99 | 0.18 | 0.04 | 0.04 | 0.25 | 1528 | 10 |
| k 8 · sell over | 3268 | -9928 | -98940 | +20986 | 0.92 | 3.95 | 11.08 | 0.26 | 0.07 | 0.02 | 0.28 | 1673 | 21 |
| k 16 · buy under | 452 | -8212 | -20128 | +10005 | 0.55 | 2.67 | 7.45 | 0.15 | 0.04 | 0.03 | 0.23 | 294 | 3 |
| k 16 · sell over | 616 | -7671 | -23767 | +35015 | 0.70 | 2.67 | 9.62 | 0.20 | 0.03 | 0.12 | 0.39 | 380 | 4 |

## 7. Selector: the causal trailing 60-min range at the fill (the tradable tag), L 4 ms, per side; and the last-10 key on returns later than L (outcomes visible only after L)

| cut | N | wins n x bps | small n x bps | big losses n x bps | net / fill | net sum, bps | worst fill | wins paying taker (marketable at arm) | open at day end | positive coin-days |
|---|---|---|---|---|---|---|---|---|---|---|
| k 4 · buy under · range n/a (first 10 min) · L 4 ms | 39 | 20 x +92.6 | 10 x -17.8 | 9 x -216.7 | -7.1 | -275 | -628 | 0 | 0 | 24 of 38 |
| k 4 · buy under · range < 3 % · L 4 ms | 6155 | 3543 x +17.1 | 1006 x -6.3 | 1606 x -58.3 | -6.4 | -39400 | -1852 | 15 | 24 | 68 of 254 |
| k 4 · buy under · 3-10 % · L 4 ms | 4343 | 2957 x +76.2 | 581 x -17.8 | 805 x -266.5 | +0.1 | +363 | -2883 | 11 | 18 | 124 of 221 |
| k 4 · buy under · 10-30 % · L 4 ms | 3537 | 2485 x +152.4 | 431 x -48.9 | 621 x -482.5 | +16.4 | +58078 | -8248 | 20 | 10 | 85 of 132 |
| k 4 · buy under · >= 30 % · L 4 ms | 793 | 563 x +292.1 | 95 x -57.4 | 135 x -979.1 | +33.8 | +26822 | -6145 | 17 | 2 | 54 of 91 |
| k 4 · sell over · range n/a (first 10 min) · L 4 ms | 49 | 28 x +100.4 | 9 x -46.4 | 12 x -587.5 | -95.0 | -4657 | -2764 | 0 | 0 | 31 of 48 |
| k 4 · sell over · range < 3 % · L 4 ms | 5880 | 3347 x +16.7 | 968 x -6.1 | 1565 x -70.3 | -10.2 | -60118 | -7720 | 9 | 39 | 64 of 259 |
| k 4 · sell over · 3-10 % · L 4 ms | 4519 | 3056 x +75.8 | 550 x -19.4 | 913 x -290.6 | -9.8 | -44205 | -3546 | 5 | 20 | 107 of 218 |
| k 4 · sell over · 10-30 % · L 4 ms | 3594 | 2426 x +144.6 | 401 x -56.1 | 767 x -575.8 | -31.5 | -113255 | -5289 | 3 | 6 | 65 of 133 |
| k 4 · sell over · >= 30 % · L 4 ms | 706 | 470 x +287.2 | 84 x -118.6 | 152 x -1083.8 | -56.3 | -39716 | -5974 | 1 | 1 | 46 of 89 |
| k 8 · buy under · range n/a (first 10 min) · L 4 ms | 6 | 3 x +136.2 | 3 x -13.4 | 0 | +61.4 | +369 | -69 | 0 | 0 | 5 of 6 |
| k 8 · buy under · range < 3 % · L 4 ms | 1277 | 566 x +31.2 | 492 x -4.8 | 219 x -103.9 | -5.8 | -7460 | -1629 | 5 | 4 | 115 of 205 |
| k 8 · buy under · 3-10 % · L 4 ms | 865 | 436 x +145.4 | 306 x -3.6 | 123 x -442.1 | +9.2 | +7927 | -2764 | 3 | 4 | 113 of 184 |
| k 8 · buy under · 10-30 % · L 4 ms | 722 | 397 x +271.8 | 230 x -27.6 | 95 x -817.8 | +33.0 | +23860 | -8266 | 0 | 1 | 83 of 121 |
| k 8 · buy under · >= 30 % · L 4 ms | 201 | 131 x +511.3 | 48 x -27.5 | 22 x -1378.8 | +175.8 | +35331 | -5419 | 16 | 1 | 42 of 63 |
| k 8 · sell over · range n/a (first 10 min) · L 4 ms | 15 | 9 x +130.9 | 3 x +63.3 | 3 x -1256.5 | -160.1 | -2402 | -2458 | 0 | 0 | 11 of 15 |
| k 8 · sell over · range < 3 % · L 4 ms | 1144 | 464 x +32.6 | 433 x -3.2 | 247 x -156.1 | -21.7 | -24796 | -7704 | 2 | 15 | 92 of 196 |
| k 8 · sell over · 3-10 % · L 4 ms | 983 | 519 x +150.9 | 288 x -17.1 | 176 x -439.3 | -4.0 | -3899 | -3047 | 0 | 5 | 98 of 169 |
| k 8 · sell over · 10-30 % · L 4 ms | 929 | 480 x +243.9 | 237 x -27.8 | 212 x -872.4 | -80.2 | -74476 | -5123 | 0 | 1 | 58 of 122 |
| k 8 · sell over · >= 30 % · L 4 ms | 197 | 102 x +452.7 | 55 x -19.8 | 40 x -1573.3 | -90.6 | -17849 | -9928 | 0 | 0 | 46 of 66 |
| k 16 · buy under · range n/a (first 10 min) · L 4 ms | 0 | | | | | | | | | | |
| k 16 · buy under · range < 3 % · L 4 ms | 211 | 72 x +76.0 | 110 x +8.6 | 29 x -305.0 | -11.5 | -2429 | -1172 | 1 | 1 | 70 of 109 |
| k 16 · buy under · 3-10 % · L 4 ms | 130 | 40 x +237.7 | 73 x +53.8 | 17 x -666.3 | +16.2 | +2111 | -2361 | 1 | 1 | 57 of 83 |
| k 16 · buy under · 10-30 % · L 4 ms | 90 | 31 x +503.0 | 53 x +9.1 | 6 x -2361.3 | +21.2 | +1909 | -8212 | 0 | 1 | 36 of 54 |
| k 16 · buy under · >= 30 % · L 4 ms | 21 | 12 x +790.1 | 8 x -73.8 | 1 x -623.0 | +393.7 | +8269 | -1054 | 0 | 0 | 13 of 17 |
| k 16 · sell over · range n/a (first 10 min) · L 4 ms | 1 | 0 | 1 x -524.8 | 0 | -524.8 | -525 | -525 | 0 | 0 | 0 of 1 |
| k 16 · sell over · range < 3 % · L 4 ms | 195 | 59 x +70.0 | 104 x +8.2 | 32 x -583.7 | -70.2 | -13698 | -7671 | 0 | 2 | 59 of 98 |
| k 16 · sell over · 3-10 % · L 4 ms | 156 | 52 x +282.3 | 89 x +16.7 | 15 x -637.4 | +42.4 | +6611 | -1220 | 0 | 2 | 47 of 81 |
| k 16 · sell over · 10-30 % · L 4 ms | 214 | 92 x +392.0 | 83 x +17.1 | 39 x -844.9 | +21.2 | +4535 | -4853 | 0 | 0 | 47 of 84 |
| k 16 · sell over · >= 30 % · L 4 ms | 50 | 29 x +911.3 | 14 x +144.1 | 7 x -1537.2 | +353.7 | +17685 | -2250 | 7 | 0 | 13 of 21 |
| k 4 · buy under · all sets · last-10 return share (later than 4 ms) < 0.5 · L 4 ms | 1550 | 968 x +76.7 | 226 x -14.6 | 356 x -198.0 | +0.3 | +489 | -6145 | 11 | 7 | 113 of 209 |
| k 4 · buy under · all sets · last-10 return share (later than 4 ms) 0.5-0.7 · L 4 ms | 4314 | 2738 x +78.2 | 602 x -19.8 | 974 x -209.6 | -0.4 | -1825 | -3210 | 14 | 20 | 131 of 279 |
| k 4 · buy under · all sets · last-10 return share (later than 4 ms) 0.7-0.8 · L 4 ms | 4818 | 3212 x +99.1 | 652 x -21.4 | 954 x -284.3 | +6.9 | +33248 | -8248 | 34 | 24 | 110 of 249 |
| k 4 · buy under · all sets · last-10 return share (later than 4 ms) >= 0.9 · L 4 ms | 1162 | 811 x +110.8 | 135 x -36.7 | 216 x -370.7 | +4.2 | +4847 | -2166 | 2 | 2 | 63 of 143 |
| k 4 · buy under · all sets · last-10 key n/a (< 10 visible outcomes) · L 4 ms | 3023 | 1839 x +72.9 | 508 x -18.2 | 676 x -171.6 | +2.9 | +8828 | -5082 | 2 | 1 | 154 of 317 |
| k 4 · sell over · all sets · last-10 return share (later than 4 ms) < 0.5 · L 4 ms | 1553 | 908 x +84.0 | 236 x -14.7 | 409 x -328.8 | -39.7 | -61715 | -5030 | 2 | 12 | 101 of 213 |
| k 4 · sell over · all sets · last-10 return share (later than 4 ms) 0.5-0.7 · L 4 ms | 4491 | 2877 x +81.8 | 620 x -26.0 | 994 x -325.4 | -23.2 | -104088 | -5289 | 6 | 22 | 122 of 277 |
| k 4 · sell over · all sets · last-10 return share (later than 4 ms) 0.7-0.8 · L 4 ms | 4605 | 3063 x +90.3 | 545 x -29.5 | 997 x -284.7 | -5.1 | -23304 | -7720 | 6 | 27 | 92 of 249 |
| k 4 · sell over · all sets · last-10 return share (later than 4 ms) >= 0.9 · L 4 ms | 1100 | 753 x +96.3 | 130 x -35.2 | 217 x -304.1 | +1.8 | +1947 | -3081 | 0 | 4 | 69 of 146 |
| k 4 · sell over · all sets · last-10 key n/a (< 10 visible outcomes) · L 4 ms | 2999 | 1726 x +66.9 | 481 x -19.1 | 792 x -228.6 | -24.9 | -74793 | -4251 | 4 | 1 | 109 of 316 |
| k 8 · buy under · all sets · last-10 return share (later than 4 ms) < 0.5 · L 4 ms | 338 | 184 x +162.8 | 97 x -12.0 | 57 x -428.7 | +12.9 | +4354 | -5419 | 7 | 2 | 53 of 83 |
| k 8 · buy under · all sets · last-10 return share (later than 4 ms) 0.5-0.7 · L 4 ms | 310 | 154 x +148.0 | 108 x -21.3 | 48 x -417.4 | +1.5 | +466 | -1442 | 1 | 1 | 42 of 68 |
| k 8 · buy under · all sets · last-10 return share (later than 4 ms) 0.7-0.8 · L 4 ms | 148 | 87 x +250.5 | 48 x +2.5 | 13 x -609.9 | +94.5 | +13980 | -2157 | 0 | 2 | 29 of 42 |
| k 8 · buy under · all sets · last-10 return share (later than 4 ms) >= 0.9 · L 4 ms | 39 | 28 x +171.6 | 5 x -99.5 | 6 x -605.6 | +17.3 | +674 | -1461 | 0 | 0 | 3 of 6 |
| k 8 · buy under · all sets · last-10 key n/a (< 10 visible outcomes) · L 4 ms | 2236 | 1080 x +163.9 | 821 x -9.0 | 335 x -385.4 | +18.1 | +40552 | -8266 | 16 | 5 | 192 of 301 |
| k 8 · sell over · all sets · last-10 return share (later than 4 ms) < 0.5 · L 4 ms | 444 | 231 x +178.8 | 134 x -19.3 | 79 x -577.8 | -15.6 | -6917 | -9928 | 0 | 2 | 57 of 94 |
| k 8 · sell over · all sets · last-10 return share (later than 4 ms) 0.5-0.7 · L 4 ms | 402 | 196 x +187.0 | 128 x -9.8 | 78 x -540.3 | -16.8 | -6735 | -2583 | 0 | 6 | 45 of 87 |
| k 8 · sell over · all sets · last-10 return share (later than 4 ms) 0.7-0.8 · L 4 ms | 179 | 104 x +228.2 | 45 x -2.1 | 30 x -363.5 | +71.1 | +12734 | -1175 | 0 | 3 | 33 of 49 |
| k 8 · sell over · all sets · last-10 return share (later than 4 ms) >= 0.9 · L 4 ms | 60 | 43 x +192.2 | 12 x -84.9 | 5 x -387.5 | +88.5 | +5308 | -498 | 0 | 0 | 6 of 13 |
| k 8 · sell over · all sets · last-10 key n/a (< 10 visible outcomes) · L 4 ms | 2183 | 1000 x +147.9 | 697 x -12.7 | 486 x -549.2 | -58.5 | -127811 | -7704 | 2 | 10 | 133 of 287 |
| k 16 · buy under · all sets · last-10 return share (later than 4 ms) < 0.5 · L 4 ms | 3 | 2 x +185.5 | 1 x -101.4 | 0 | +89.9 | +270 | -101 | 0 | 0 | 1 of 1 |
| k 16 · buy under · all sets · last-10 return share (later than 4 ms) 0.5-0.7 · L 4 ms | 0 | | | | | | | | | | |
| k 16 · buy under · all sets · last-10 return share (later than 4 ms) 0.7-0.8 · L 4 ms | 2 | 0 | 2 x +65.3 | 0 | +65.3 | +131 | +17 | 0 | 0 | 1 of 1 |
| k 16 · buy under · all sets · last-10 return share (later than 4 ms) >= 0.9 · L 4 ms | 0 | | | | | | | | | | |
| k 16 · buy under · all sets · last-10 key n/a (< 10 visible outcomes) · L 4 ms | 447 | 153 x +259.3 | 241 x +19.7 | 53 x -659.7 | +21.2 | +9460 | -8212 | 2 | 3 | 127 of 191 |
| k 16 · sell over · all sets · last-10 return share (later than 4 ms) < 0.5 · L 4 ms | 17 | 8 x +615.7 | 8 x +157.2 | 1 x -848.6 | +313.8 | +5335 | -849 | 0 | 0 | 6 of 7 |
| k 16 · sell over · all sets · last-10 return share (later than 4 ms) 0.5-0.7 · L 4 ms | 2 | 2 x +176.9 | 0 | 0 | +176.9 | +354 | +141 | 0 | 0 | 1 of 1 |
| k 16 · sell over · all sets · last-10 return share (later than 4 ms) 0.7-0.8 · L 4 ms | 0 | | | | | | | | | | |
| k 16 · sell over · all sets · last-10 return share (later than 4 ms) >= 0.9 · L 4 ms | 4 | 4 x +248.4 | 0 | 0 | +248.4 | +994 | +199 | 0 | 0 | 1 of 1 |
| k 16 · sell over · all sets · last-10 key n/a (< 10 visible outcomes) · L 4 ms | 593 | 218 x +344.2 | 283 x +14.1 | 92 x -772.8 | +13.4 | +7927 | -7671 | 7 | 4 | 120 of 191 |
| k 4 · buy under · new set · last-10 return share (later than 4 ms) < 0.5 · L 4 ms | 765 | 434 x +19.2 | 134 x -4.6 | 197 x -53.5 | -3.7 | -2828 | -343 | 2 | 5 | 50 of 106 |
| k 4 · buy under · new set · last-10 return share (later than 4 ms) 0.5-0.7 · L 4 ms | 1712 | 982 x +23.5 | 261 x -7.0 | 469 x -77.0 | -8.7 | -14880 | -1298 | 2 | 6 | 38 of 127 |
| k 4 · buy under · new set · last-10 return share (later than 4 ms) 0.7-0.8 · L 4 ms | 1243 | 735 x +20.8 | 209 x -7.6 | 299 x -67.4 | -5.2 | -6415 | -1852 | 2 | 6 | 33 of 103 |
| k 4 · buy under · new set · last-10 return share (later than 4 ms) >= 0.9 · L 4 ms | 152 | 92 x +21.1 | 27 x -10.5 | 33 x -69.3 | -4.1 | -626 | -227 | 1 | 0 | 13 of 37 |
| k 4 · buy under · new set · last-10 key n/a (< 10 visible outcomes) · L 4 ms | 1455 | 831 x +22.4 | 263 x -7.8 | 361 x -68.3 | -5.5 | -8049 | -1851 | 1 | 1 | 62 of 158 |
| k 4 · sell over · new set · last-10 return share (later than 4 ms) < 0.5 · L 4 ms | 673 | 376 x +19.9 | 126 x -5.7 | 171 x -70.0 | -7.7 | -5212 | -801 | 2 | 6 | 49 of 106 |
| k 4 · sell over · new set · last-10 return share (later than 4 ms) 0.5-0.7 · L 4 ms | 1597 | 950 x +20.3 | 246 x -6.2 | 401 x -58.4 | -3.5 | -5633 | -536 | 1 | 14 | 49 of 125 |
| k 4 · sell over · new set · last-10 return share (later than 4 ms) 0.7-0.8 · L 4 ms | 1180 | 695 x +21.0 | 155 x -8.0 | 330 x -60.9 | -5.7 | -6728 | -798 | 4 | 11 | 23 of 102 |
| k 4 · sell over · new set · last-10 return share (later than 4 ms) >= 0.9 · L 4 ms | 228 | 156 x +22.3 | 24 x -15.9 | 48 x -69.4 | -1.1 | -240 | -436 | 0 | 0 | 21 of 41 |
| k 4 · sell over · new set · last-10 key n/a (< 10 visible outcomes) · L 4 ms | 1437 | 799 x +21.1 | 254 x -8.5 | 384 x -71.5 | -8.9 | -12746 | -1006 | 0 | 1 | 51 of 157 |
| k 8 · buy under · new set · last-10 return share (later than 4 ms) < 0.5 · L 4 ms | 103 | 58 x +49.5 | 28 x -19.9 | 17 x -137.4 | -0.2 | -20 | -652 | 1 | 1 | 17 of 28 |
| k 8 · buy under · new set · last-10 return share (later than 4 ms) 0.5-0.7 · L 4 ms | 84 | 30 x +33.1 | 37 x -0.7 | 17 x -313.0 | -51.8 | -4354 | -870 | 0 | 0 | 9 of 18 |
| k 8 · buy under · new set · last-10 return share (later than 4 ms) 0.7-0.8 · L 4 ms | 7 | 3 x +47.2 | 2 x +2.7 | 2 x -38.3 | +10.1 | +70 | -55 | 0 | 0 | 3 of 4 |
| k 8 · buy under · new set · last-10 return share (later than 4 ms) >= 0.9 · L 4 ms | 0 | | | | | | | | | | |
| k 8 · buy under · new set · last-10 key n/a (< 10 visible outcomes) · L 4 ms | 904 | 392 x +37.6 | 365 x -2.2 | 147 x -97.0 | -0.4 | -352 | -1629 | 1 | 3 | 91 of 147 |
| k 8 · sell over · new set · last-10 return share (later than 4 ms) < 0.5 · L 4 ms | 100 | 44 x +38.2 | 32 x -3.4 | 24 x -78.4 | -3.1 | -310 | -226 | 0 | 2 | 10 of 21 |
| k 8 · sell over · new set · last-10 return share (later than 4 ms) 0.5-0.7 · L 4 ms | 53 | 27 x +41.3 | 20 x -3.7 | 6 x -151.2 | +2.5 | +135 | -265 | 0 | 2 | 8 of 13 |
| k 8 · sell over · new set · last-10 return share (later than 4 ms) 0.7-0.8 · L 4 ms | 3 | 0 | 2 x +27.4 | 1 x -61.7 | -2.3 | -7 | -62 | 0 | 0 | 1 of 3 |
| k 8 · sell over · new set · last-10 return share (later than 4 ms) >= 0.9 · L 4 ms | 1 | 0 | 1 x -9.4 | 0 | -9.4 | -9 | -9 | 0 | 0 | 0 of 1 |
| k 8 · sell over · new set · last-10 key n/a (< 10 visible outcomes) · L 4 ms | 811 | 329 x +38.8 | 317 x -5.9 | 165 x -93.4 | -5.6 | -4510 | -894 | 2 | 10 | 64 of 137 |
| k 16 · buy under · new set · last-10 return share (later than 4 ms) < 0.5 · L 4 ms | 3 | 2 x +185.5 | 1 x -101.4 | 0 | +89.9 | +270 | -101 | 0 | 0 | 1 of 1 |
| k 16 · buy under · new set · last-10 return share (later than 4 ms) 0.5-0.7 · L 4 ms | 0 | | | | | | | | | | |
| k 16 · buy under · new set · last-10 return share (later than 4 ms) 0.7-0.8 · L 4 ms | 0 | | | | | | | | | | |
| k 16 · buy under · new set · last-10 return share (later than 4 ms) >= 0.9 · L 4 ms | 0 | | | | | | | | | | |
| k 16 · buy under · new set · last-10 key n/a (< 10 visible outcomes) · L 4 ms | 190 | 58 x +88.3 | 106 x +16.5 | 26 x -278.2 | -1.9 | -365 | -1172 | 0 | 2 | 58 of 87 |
| k 16 · sell over · new set · last-10 return share (later than 4 ms) < 0.5 · L 4 ms | 0 | | | | | | | | | | |
| k 16 · sell over · new set · last-10 return share (later than 4 ms) 0.5-0.7 · L 4 ms | 0 | | | | | | | | | | |
| k 16 · sell over · new set · last-10 return share (later than 4 ms) 0.7-0.8 · L 4 ms | 0 | | | | | | | | | | |
| k 16 · sell over · new set · last-10 return share (later than 4 ms) >= 0.9 · L 4 ms | 0 | | | | | | | | | | |
| k 16 · sell over · new set · last-10 key n/a (< 10 visible outcomes) · L 4 ms | 157 | 45 x +55.3 | 91 x +8.3 | 21 x -148.6 | +0.8 | +125 | -720 | 0 | 2 | 46 of 70 |
| k 4 · buy under · all sets · last-10 return share (later than 230 ms) < 0.5 · L 230 ms | 1579 | 966 x +68.6 | 238 x -15.4 | 375 x -209.3 | -10.1 | -15933 | -6145 | 4 | 7 | 116 of 213 |
| k 4 · buy under · all sets · last-10 return share (later than 230 ms) 0.5-0.7 · L 230 ms | 4360 | 2769 x +79.0 | 608 x -18.8 | 983 x -208.4 | +0.6 | +2548 | -3210 | 30 | 20 | 132 of 280 |
| k 4 · buy under · all sets · last-10 return share (later than 230 ms) 0.7-0.8 · L 230 ms | 4779 | 3200 x +100.8 | 641 x -22.4 | 938 x -283.3 | +8.9 | +42430 | -8248 | 27 | 24 | 105 of 248 |
| k 4 · buy under · all sets · last-10 return share (later than 230 ms) >= 0.9 · L 230 ms | 1125 | 783 x +112.9 | 130 x -36.4 | 212 x -375.0 | +3.7 | +4127 | -2166 | 5 | 2 | 62 of 140 |
| k 4 · buy under · all sets · last-10 key n/a (< 10 visible outcomes) · L 230 ms | 3024 | 1838 x +72.9 | 509 x -18.2 | 677 x -171.7 | +2.8 | +8421 | -5082 | 9 | 1 | 154 of 317 |
| k 4 · sell over · all sets · last-10 return share (later than 230 ms) < 0.5 · L 230 ms | 1605 | 936 x +82.8 | 243 x -14.6 | 426 x -321.0 | -39.1 | -62826 | -5030 | 1 | 12 | 103 of 217 |
| k 4 · sell over · all sets · last-10 return share (later than 230 ms) 0.5-0.7 · L 230 ms | 4543 | 2911 x +81.5 | 623 x -25.9 | 1009 x -325.3 | -23.6 | -107199 | -5289 | 14 | 23 | 123 of 277 |
| k 4 · sell over · all sets · last-10 return share (later than 230 ms) 0.7-0.8 · L 230 ms | 4559 | 3041 x +91.3 | 542 x -29.9 | 976 x -289.4 | -4.6 | -20912 | -7720 | 21 | 26 | 94 of 249 |
| k 4 · sell over · all sets · last-10 return share (later than 230 ms) >= 0.9 · L 230 ms | 1041 | 706 x +96.1 | 125 x -35.2 | 210 x -301.1 | +0.2 | +238 | -3081 | 2 | 4 | 65 of 143 |
| k 4 · sell over · all sets · last-10 key n/a (< 10 visible outcomes) · L 230 ms | 3000 | 1725 x +66.9 | 481 x -19.1 | 794 x -228.3 | -25.0 | -75099 | -4251 | 9 | 1 | 109 of 316 |
| k 8 · buy under · all sets · last-10 return share (later than 230 ms) < 0.5 · L 230 ms | 339 | 173 x +126.0 | 102 x -11.3 | 64 x -473.2 | -28.4 | -9642 | -5419 | 0 | 3 | 50 of 84 |
| k 8 · buy under · all sets · last-10 return share (later than 230 ms) 0.5-0.7 · L 230 ms | 296 | 145 x +150.4 | 108 x -22.3 | 43 x -354.9 | +13.9 | +4127 | -1442 | 0 | 0 | 40 of 67 |
| k 8 · buy under · all sets · last-10 return share (later than 230 ms) 0.7-0.8 · L 230 ms | 147 | 85 x +255.2 | 48 x +2.3 | 14 x -588.5 | +92.2 | +13559 | -2157 | 0 | 2 | 28 of 42 |
| k 8 · buy under · all sets · last-10 return share (later than 230 ms) >= 0.9 · L 230 ms | 36 | 27 x +174.0 | 4 x -117.0 | 5 x -664.7 | +25.2 | +907 | -1461 | 0 | 0 | 3 of 5 |
| k 8 · buy under · all sets · last-10 key n/a (< 10 visible outcomes) · L 230 ms | 2253 | 1095 x +169.1 | 823 x -8.7 | 335 x -385.4 | +21.7 | +48859 | -8266 | 5 | 5 | 192 of 301 |
| k 8 · sell over · all sets · last-10 return share (later than 230 ms) < 0.5 · L 230 ms | 452 | 236 x +177.2 | 137 x -19.6 | 79 x -577.8 | -14.4 | -6509 | -9928 | 0 | 2 | 58 of 95 |
| k 8 · sell over · all sets · last-10 return share (later than 230 ms) 0.5-0.7 · L 230 ms | 400 | 194 x +192.2 | 126 x -8.6 | 80 x -533.7 | -16.3 | -6511 | -2583 | 0 | 6 | 45 of 88 |
| k 8 · sell over · all sets · last-10 return share (later than 230 ms) 0.7-0.8 · L 230 ms | 178 | 105 x +221.7 | 45 x -6.0 | 28 x -369.5 | +71.2 | +12666 | -1175 | 0 | 3 | 31 of 47 |
| k 8 · sell over · all sets · last-10 return share (later than 230 ms) >= 0.9 · L 230 ms | 55 | 39 x +194.5 | 11 x -82.1 | 5 x -387.5 | +86.3 | +4744 | -498 | 0 | 0 | 5 of 11 |
| k 8 · sell over · all sets · last-10 key n/a (< 10 visible outcomes) · L 230 ms | 2183 | 997 x +147.8 | 697 x -12.7 | 489 x -553.0 | -60.4 | -131904 | -7704 | 4 | 10 | 133 of 287 |
| k 16 · buy under · all sets · last-10 return share (later than 230 ms) < 0.5 · L 230 ms | 3 | 2 x +185.5 | 1 x -101.4 | 0 | +89.9 | +270 | -101 | 0 | 0 | 1 of 1 |
| k 16 · buy under · all sets · last-10 return share (later than 230 ms) 0.5-0.7 · L 230 ms | 0 | | | | | | | | | | |
| k 16 · buy under · all sets · last-10 return share (later than 230 ms) 0.7-0.8 · L 230 ms | 2 | 0 | 2 x +65.3 | 0 | +65.3 | +131 | +17 | 0 | 0 | 1 of 1 |
| k 16 · buy under · all sets · last-10 return share (later than 230 ms) >= 0.9 · L 230 ms | 0 | | | | | | | | | | |
| k 16 · buy under · all sets · last-10 key n/a (< 10 visible outcomes) · L 230 ms | 447 | 151 x +259.7 | 242 x +19.1 | 54 x -661.1 | +18.2 | +8144 | -8212 | 1 | 3 | 127 of 191 |
| k 16 · sell over · all sets · last-10 return share (later than 230 ms) < 0.5 · L 230 ms | 17 | 8 x +615.7 | 8 x +157.2 | 1 x -848.6 | +313.8 | +5335 | -849 | 0 | 0 | 6 of 7 |
| k 16 · sell over · all sets · last-10 return share (later than 230 ms) 0.5-0.7 · L 230 ms | 2 | 2 x +176.9 | 0 | 0 | +176.9 | +354 | +141 | 0 | 0 | 1 of 1 |
| k 16 · sell over · all sets · last-10 return share (later than 230 ms) 0.7-0.8 · L 230 ms | 0 | | | | | | | | | | |
| k 16 · sell over · all sets · last-10 return share (later than 230 ms) >= 0.9 · L 230 ms | 4 | 4 x +248.4 | 0 | 0 | +248.4 | +994 | +199 | 0 | 0 | 1 of 1 |
| k 16 · sell over · all sets · last-10 key n/a (< 10 visible outcomes) · L 230 ms | 593 | 216 x +341.0 | 283 x +14.1 | 94 x -782.5 | +6.9 | +4091 | -7671 | 17 | 4 | 120 of 191 |
| k 4 · buy under · new set · last-10 return share (later than 230 ms) < 0.5 · L 230 ms | 819 | 459 x +19.5 | 144 x -5.1 | 216 x -85.8 | -12.6 | -10301 | -1298 | 2 | 5 | 52 of 109 |
| k 4 · buy under · new set · last-10 return share (later than 230 ms) 0.5-0.7 · L 230 ms | 1713 | 978 x +22.9 | 265 x -6.6 | 470 x -66.8 | -6.3 | -10758 | -930 | 5 | 6 | 41 of 128 |
| k 4 · buy under · new set · last-10 return share (later than 230 ms) 0.7-0.8 · L 230 ms | 1200 | 713 x +20.8 | 199 x -8.2 | 288 x -68.0 | -5.3 | -6339 | -1852 | 6 | 6 | 30 of 102 |
| k 4 · buy under · new set · last-10 return share (later than 230 ms) >= 0.9 · L 230 ms | 139 | 85 x +22.1 | 24 x -11.2 | 30 x -72.1 | -3.9 | -549 | -227 | 1 | 0 | 12 of 35 |
| k 4 · buy under · new set · last-10 key n/a (< 10 visible outcomes) · L 230 ms | 1456 | 832 x +22.4 | 263 x -7.8 | 361 x -68.3 | -5.5 | -8050 | -1851 | 5 | 1 | 62 of 158 |
| k 4 · sell over · new set · last-10 return share (later than 230 ms) < 0.5 · L 230 ms | 697 | 389 x +19.7 | 128 x -5.6 | 180 x -71.2 | -8.4 | -5859 | -801 | 0 | 6 | 48 of 107 |
| k 4 · sell over · new set · last-10 return share (later than 230 ms) 0.5-0.7 · L 230 ms | 1632 | 974 x +20.0 | 249 x -6.2 | 409 x -56.9 | -3.3 | -5329 | -536 | 5 | 14 | 50 of 125 |
| k 4 · sell over · new set · last-10 return share (later than 230 ms) 0.7-0.8 · L 230 ms | 1124 | 659 x +21.6 | 150 x -8.0 | 315 x -62.2 | -5.9 | -6588 | -798 | 10 | 11 | 24 of 102 |
| k 4 · sell over · new set · last-10 return share (later than 230 ms) >= 0.9 · L 230 ms | 224 | 153 x +22.6 | 24 x -15.9 | 47 x -68.1 | -0.6 | -128 | -436 | 0 | 0 | 20 of 40 |
| k 4 · sell over · new set · last-10 key n/a (< 10 visible outcomes) · L 230 ms | 1438 | 799 x +21.1 | 254 x -8.5 | 385 x -71.4 | -8.9 | -12776 | -1006 | 5 | 1 | 51 of 157 |
| k 8 · buy under · new set · last-10 return share (later than 230 ms) < 0.5 · L 230 ms | 112 | 58 x +51.5 | 31 x -18.6 | 23 x -328.6 | -46.0 | -5150 | -870 | 0 | 1 | 15 of 28 |
| k 8 · buy under · new set · last-10 return share (later than 230 ms) 0.5-0.7 · L 230 ms | 75 | 26 x +22.3 | 36 x -0.4 | 13 x -90.6 | -8.2 | -614 | -208 | 0 | 0 | 8 of 17 |
| k 8 · buy under · new set · last-10 return share (later than 230 ms) 0.7-0.8 · L 230 ms | 7 | 3 x +47.2 | 2 x +2.7 | 2 x -38.3 | +10.1 | +70 | -55 | 0 | 0 | 3 of 4 |
| k 8 · buy under · new set · last-10 return share (later than 230 ms) >= 0.9 · L 230 ms | 0 | | | | | | | | | | |
| k 8 · buy under · new set · last-10 key n/a (< 10 visible outcomes) · L 230 ms | 904 | 391 x +37.0 | 366 x -2.0 | 147 x -97.0 | -0.6 | -553 | -1629 | 2 | 3 | 91 of 147 |
| k 8 · sell over · new set · last-10 return share (later than 230 ms) < 0.5 · L 230 ms | 102 | 45 x +37.9 | 33 x -2.8 | 24 x -78.4 | -2.6 | -265 | -226 | 0 | 2 | 11 of 22 |
| k 8 · sell over · new set · last-10 return share (later than 230 ms) 0.5-0.7 · L 230 ms | 52 | 26 x +41.9 | 20 x -1.5 | 6 x -151.2 | +2.9 | +152 | -265 | 0 | 2 | 8 of 13 |
| k 8 · sell over · new set · last-10 return share (later than 230 ms) 0.7-0.8 · L 230 ms | 2 | 0 | 1 x -6.6 | 1 x -61.7 | -34.1 | -68 | -62 | 0 | 0 | 0 of 2 |
| k 8 · sell over · new set · last-10 return share (later than 230 ms) >= 0.9 · L 230 ms | 1 | 0 | 1 x -9.4 | 0 | -9.4 | -9 | -9 | 0 | 0 | 0 of 1 |
| k 8 · sell over · new set · last-10 key n/a (< 10 visible outcomes) · L 230 ms | 811 | 329 x +38.8 | 317 x -5.9 | 165 x -93.4 | -5.6 | -4510 | -894 | 2 | 10 | 64 of 137 |
| k 16 · buy under · new set · last-10 return share (later than 230 ms) < 0.5 · L 230 ms | 3 | 2 x +185.5 | 1 x -101.4 | 0 | +89.9 | +270 | -101 | 0 | 0 | 1 of 1 |
| k 16 · buy under · new set · last-10 return share (later than 230 ms) 0.5-0.7 · L 230 ms | 0 | | | | | | | | | | |
| k 16 · buy under · new set · last-10 return share (later than 230 ms) 0.7-0.8 · L 230 ms | 0 | | | | | | | | | | |
| k 16 · buy under · new set · last-10 return share (later than 230 ms) >= 0.9 · L 230 ms | 0 | | | | | | | | | | |
| k 16 · buy under · new set · last-10 key n/a (< 10 visible outcomes) · L 230 ms | 190 | 56 x +83.3 | 107 x +15.2 | 27 x -295.3 | -8.9 | -1683 | -1172 | 0 | 2 | 58 of 87 |
| k 16 · sell over · new set · last-10 return share (later than 230 ms) < 0.5 · L 230 ms | 0 | | | | | | | | | | |
| k 16 · sell over · new set · last-10 return share (later than 230 ms) 0.5-0.7 · L 230 ms | 0 | | | | | | | | | | |
| k 16 · sell over · new set · last-10 return share (later than 230 ms) 0.7-0.8 · L 230 ms | 0 | | | | | | | | | | |
| k 16 · sell over · new set · last-10 return share (later than 230 ms) >= 0.9 · L 230 ms | 0 | | | | | | | | | | |
| k 16 · sell over · new set · last-10 key n/a (< 10 visible outcomes) · L 230 ms | 157 | 45 x +55.3 | 91 x +8.3 | 21 x -148.6 | +0.8 | +125 | -720 | 0 | 2 | 46 of 70 |

## 7b. The tradable selector by set: trailing 60-min range >= x % at the fill; old set (picked by same-day size, NOT tradable) against the new random set

| cut | N | wins n x bps | small n x bps | big losses n x bps | net / fill | net sum, bps | worst fill | wins paying taker (marketable at arm) | open at day end | positive coin-days |
|---|---|---|---|---|---|---|---|---|---|---|
| k 4 · buy under · range >= 10 % · old · L 4 ms | 4260 | 3006 x +178.4 | 514 x -51.4 | 740 x -575.3 | +19.8 | +84235 | -8248 | 37 | 12 | 80 of 124 |
| k 4 · buy under · range >= 10 % · old · L 230 ms | 4260 | 3006 x +178.4 | 514 x -51.4 | 740 x -575.3 | +19.8 | +84246 | -8248 | 32 | 12 | 80 of 124 |
| k 4 · buy under · range >= 10 % · new · L 4 ms | 70 | 42 x +163.0 | 12 x -8.8 | 16 x -379.7 | +9.5 | +664 | -814 | 0 | 0 | 5 of 8 |
| k 4 · buy under · range >= 10 % · new · L 230 ms | 70 | 42 x +162.9 | 12 x -8.8 | 16 x -379.7 | +9.5 | +662 | -814 | 1 | 0 | 5 of 8 |
| k 4 · sell over · range >= 10 % · old · L 4 ms | 4234 | 2859 x +168.0 | 475 x -66.8 | 900 x -667.4 | -35.9 | -152028 | -5974 | 3 | 7 | 62 of 123 |
| k 4 · sell over · range >= 10 % · old · L 230 ms | 4234 | 2856 x +168.1 | 476 x -66.6 | 902 x -668.6 | -36.5 | -154751 | -5974 | 4 | 7 | 62 of 123 |
| k 4 · sell over · range >= 10 % · new · L 4 ms | 66 | 37 x +149.1 | 10 x -73.2 | 19 x -301.6 | -14.3 | -944 | -591 | 1 | 0 | 3 of 10 |
| k 4 · sell over · range >= 10 % · new · L 230 ms | 66 | 37 x +149.2 | 10 x -73.2 | 19 x -301.6 | -14.3 | -942 | -591 | 0 | 0 | 3 of 10 |
| k 8 · buy under · range >= 10 % · old · L 4 ms | 908 | 521 x +331.8 | 271 x -26.9 | 116 x -928.6 | +63.7 | +57846 | -8266 | 16 | 2 | 79 of 119 |
| k 8 · buy under · range >= 10 % · old · L 230 ms | 908 | 520 x +331.7 | 272 x -27.1 | 116 x -928.6 | +63.2 | +57422 | -8266 | 0 | 2 | 79 of 119 |
| k 8 · buy under · range >= 10 % · new · L 4 ms | 15 | 7 x +287.2 | 7 x -52.1 | 1 x -301.0 | +89.6 | +1345 | -301 | 0 | 0 | 6 of 6 |
| k 8 · buy under · range >= 10 % · new · L 230 ms | 15 | 7 x +287.2 | 7 x -52.1 | 1 x -301.0 | +89.6 | +1345 | -301 | 0 | 0 | 6 of 6 |
| k 8 · sell over · range >= 10 % · old · L 4 ms | 1115 | 579 x +280.0 | 285 x -25.1 | 251 x -986.4 | -83.0 | -92599 | -9928 | 0 | 1 | 64 of 119 |
| k 8 · sell over · range >= 10 % · old · L 230 ms | 1115 | 576 x +280.5 | 285 x -25.1 | 254 x -988.6 | -86.7 | -96688 | -9928 | 0 | 1 | 64 of 119 |
| k 8 · sell over · range >= 10 % · new · L 4 ms | 11 | 3 x +362.0 | 7 x -75.4 | 1 x -284.2 | +24.9 | +274 | -284 | 0 | 0 | 1 of 3 |
| k 8 · sell over · range >= 10 % · new · L 230 ms | 11 | 3 x +362.0 | 7 x -75.4 | 1 x -284.2 | +24.9 | +274 | -284 | 0 | 0 | 1 of 3 |
| k 16 · buy under · range >= 10 % · old · L 4 ms | 109 | 42 x +568.4 | 60 x -3.4 | 7 x -2113.0 | +81.4 | +8878 | -8212 | 0 | 1 | 35 of 54 |
| k 16 · buy under · range >= 10 % · old · L 230 ms | 109 | 42 x +568.4 | 60 x -3.4 | 7 x -2113.0 | +81.4 | +8878 | -8212 | 0 | 1 | 35 of 54 |
| k 16 · buy under · range >= 10 % · new · L 4 ms | 2 | 1 x +1200.1 | 1 x +100.1 | 0 | +650.1 | +1300 | +100 | 0 | 0 | 2 of 2 |
| k 16 · buy under · range >= 10 % · new · L 230 ms | 2 | 1 x +1200.1 | 1 x +100.1 | 0 | +650.1 | +1300 | +100 | 0 | 0 | 2 of 2 |
| k 16 · sell over · range >= 10 % · old · L 4 ms | 263 | 121 x +516.5 | 96 x +35.2 | 46 x -950.2 | +84.3 | +22165 | -4853 | 7 | 0 | 46 of 86 |
| k 16 · sell over · range >= 10 % · old · L 230 ms | 263 | 119 x +513.6 | 96 x +35.2 | 48 x -961.7 | +69.7 | +18328 | -4853 | 17 | 0 | 46 of 86 |
| k 16 · sell over · range >= 10 % · new · L 4 ms | 1 | 0 | 1 x +55.6 | 0 | +55.6 | +56 | +56 | 0 | 0 | 1 of 1 |
| k 16 · sell over · range >= 10 % · new · L 230 ms | 1 | 0 | 1 x +55.6 | 0 | +55.6 | +56 | +56 | 0 | 0 | 1 of 1 |
| k 4 · buy under · range >= 30 % · old · L 4 ms | 790 | 562 x +292.2 | 94 x -60.6 | 134 x -983.3 | +33.8 | +26741 | -6145 | 17 | 2 | 53 of 89 |
| k 4 · buy under · range >= 30 % · old · L 230 ms | 790 | 562 x +292.2 | 94 x -60.6 | 134 x -983.3 | +33.9 | +26768 | -6145 | 4 | 2 | 53 of 89 |
| k 4 · buy under · range >= 30 % · new · L 4 ms | 3 | 1 x +261.5 | 1 x +236.9 | 1 x -417.5 | +27.0 | +81 | -418 | 0 | 0 | 1 of 2 |
| k 4 · buy under · range >= 30 % · new · L 230 ms | 3 | 1 x +261.5 | 1 x +236.9 | 1 x -417.5 | +27.0 | +81 | -418 | 0 | 0 | 1 of 2 |
| k 4 · sell over · range >= 30 % · old · L 4 ms | 702 | 466 x +287.3 | 84 x -118.6 | 152 x -1083.8 | -58.2 | -40835 | -5974 | 1 | 1 | 44 of 87 |
| k 4 · sell over · range >= 30 % · old · L 230 ms | 702 | 465 x +287.5 | 85 x -117.2 | 152 x -1083.8 | -58.4 | -41000 | -5974 | 0 | 1 | 44 of 87 |
| k 4 · sell over · range >= 30 % · new · L 4 ms | 4 | 4 x +279.7 | 0 | 0 | +279.7 | +1119 | +55 | 0 | 0 | 2 of 2 |
| k 4 · sell over · range >= 30 % · new · L 230 ms | 4 | 4 x +279.7 | 0 | 0 | +279.7 | +1119 | +55 | 0 | 0 | 2 of 2 |
| k 8 · buy under · range >= 30 % · old · L 4 ms | 200 | 131 x +511.3 | 47 x -26.7 | 22 x -1378.8 | +177.0 | +35395 | -5419 | 16 | 1 | 42 of 62 |
| k 8 · buy under · range >= 30 % · old · L 230 ms | 200 | 130 x +512.5 | 48 x -27.5 | 22 x -1378.8 | +174.9 | +34971 | -5419 | 0 | 1 | 42 of 62 |
| k 8 · buy under · range >= 30 % · new · L 4 ms | 1 | 0 | 1 x -64.0 | 0 | -64.0 | -64 | -64 | 0 | 0 | 0 of 1 |
| k 8 · buy under · range >= 30 % · new · L 230 ms | 1 | 0 | 1 x -64.0 | 0 | -64.0 | -64 | -64 | 0 | 0 | 0 of 1 |
| k 8 · sell over · range >= 30 % · old · L 4 ms | 197 | 102 x +452.7 | 55 x -19.8 | 40 x -1573.3 | -90.6 | -17849 | -9928 | 0 | 0 | 46 of 66 |
| k 8 · sell over · range >= 30 % · old · L 230 ms | 197 | 102 x +452.7 | 55 x -19.8 | 40 x -1573.3 | -90.6 | -17849 | -9928 | 0 | 0 | 46 of 66 |
| k 8 · sell over · range >= 30 % · new · L 4 ms | 0 | | | | | | | | | | |
| k 8 · sell over · range >= 30 % · new · L 230 ms | 0 | | | | | | | | | | |
| k 16 · buy under · range >= 30 % · old · L 4 ms | 21 | 12 x +790.1 | 8 x -73.8 | 1 x -623.0 | +393.7 | +8269 | -1054 | 0 | 0 | 13 of 17 |
| k 16 · buy under · range >= 30 % · old · L 230 ms | 21 | 12 x +790.1 | 8 x -73.8 | 1 x -623.0 | +393.7 | +8269 | -1054 | 0 | 0 | 13 of 17 |
| k 16 · buy under · range >= 30 % · new · L 4 ms | 0 | | | | | | | | | | |
| k 16 · buy under · range >= 30 % · new · L 230 ms | 0 | | | | | | | | | | |
| k 16 · sell over · range >= 30 % · old · L 4 ms | 50 | 29 x +911.3 | 14 x +144.1 | 7 x -1537.2 | +353.7 | +17685 | -2250 | 7 | 0 | 13 of 21 |
| k 16 · sell over · range >= 30 % · old · L 230 ms | 50 | 29 x +910.6 | 14 x +144.1 | 7 x -1537.2 | +353.3 | +17664 | -2250 | 17 | 0 | 13 of 21 |
| k 16 · sell over · range >= 30 % · new · L 4 ms | 0 | | | | | | | | | | |
| k 16 · sell over · range >= 30 % · new · L 230 ms | 0 | | | | | | | | | | |

## 7c. By month, trailing range >= x %: net sum bps (fills), L 4 ms | L 230 ms; positive months in the last column

| cut | 2026-06 | 2026-07 | 2026-08 | 2026-09 | 2026-10 | 2026-11 | positive months L 4 / L 230 |
|---|---|---|---|---|---|---|---|
| range >= 10 % · k 4 · buy under · all | +5044 / +5042 (747) | +16185 / +16185 (630) | +25527 / +25555 (804) | +8088 / +8084 (807) | +10649 / +10647 (727) | +19406 / +19396 (615) | 6 / 6 of 6 |
| range >= 10 % · k 4 · buy under · old | +5516 / +5516 (700) | +16185 / +16185 (630) | +24787 / +24814 (787) | +7977 / +7973 (806) | +10649 / +10647 (727) | +19121 / +19111 (610) | 6 / 6 of 6 |
| range >= 10 % · k 4 · buy under · new | -472 / -474 (47) | +0 / +0 (0) | +740 / +740 (17) | +111 / +111 (1) | +0 / +0 (0) | +285 / +285 (5) | 3 / 3 of 6 |
| range >= 10 % · k 4 · sell over · all | -5813 / -5811 (717) | -14034 / -14034 (699) | -73333 / -75580 (761) | -28224 / -28226 (783) | -8862 / -9028 (744) | -22706 / -23014 (596) | 0 / 0 of 6 |
| range >= 10 % · k 4 · sell over · old | -5697 / -5697 (672) | -14034 / -14034 (699) | -72612 / -74859 (752) | -28109 / -28111 (782) | -8485 / -8652 (741) | -23090 / -23398 (588) | 0 / 0 of 6 |
| range >= 10 % · k 4 · sell over · new | -116 / -114 (45) | +0 / +0 (0) | -721 / -721 (9) | -115 / -115 (1) | -376 / -376 (3) | +384 / +384 (8) | 1 / 1 of 6 |
| range >= 10 % · k 8 · buy under · all | +11726 / +11268 (141) | -330 / -330 (97) | +25414 / +25446 (193) | +7797 / +7797 (200) | +4410 / +4413 (169) | +10174 / +10174 (123) | 5 / 5 of 6 |
| range >= 10 % · k 8 · buy under · old | +11067 / +10610 (132) | -330 / -330 (97) | +25073 / +25104 (189) | +7797 / +7797 (200) | +4410 / +4413 (169) | +9829 / +9829 (121) | 5 / 5 of 6 |
| range >= 10 % · k 8 · buy under · new | +658 / +658 (9) | +0 / +0 (0) | +342 / +342 (4) | +0 / +0 (0) | +0 / +0 (0) | +344 / +344 (2) | 3 / 3 of 6 |
| range >= 10 % · k 8 · sell over · all | +7075 / +7075 (163) | -4082 / -4082 (160) | -54531 / -56756 (194) | -16373 / -17277 (216) | -12082 / -13042 (244) | -12331 / -12331 (149) | 1 / 1 of 6 |
| range >= 10 % · k 8 · sell over · old | +6414 / +6414 (155) | -4082 / -4082 (160) | -54167 / -56391 (192) | -16373 / -17277 (216) | -12082 / -13042 (244) | -12309 / -12309 (148) | 1 / 1 of 6 |
| range >= 10 % · k 8 · sell over · new | +661 / +661 (8) | +0 / +0 (0) | -365 / -365 (2) | +0 / +0 (0) | +0 / +0 (0) | -22 / -22 (1) | 1 / 1 of 6 |
| range >= 10 % · k 16 · buy under · all | +1015 / +1015 (19) | -5919 / -5919 (7) | +2977 / +2977 (18) | +3404 / +3404 (30) | +4345 / +4345 (22) | +4355 / +4355 (15) | 5 / 5 of 6 |
| range >= 10 % · k 16 · buy under · old | -185 / -185 (18) | -5919 / -5919 (7) | +2876 / +2876 (17) | +3404 / +3404 (30) | +4345 / +4345 (22) | +4355 / +4355 (15) | 4 / 4 of 6 |
| range >= 10 % · k 16 · buy under · new | +1200 / +1200 (1) | +0 / +0 (0) | +100 / +100 (1) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | 2 / 2 of 6 |
| range >= 10 % · k 16 · sell over · all | +1844 / +1844 (26) | +3339 / +3339 (39) | +19909 / +19888 (44) | -7559 / -10432 (34) | +10265 / +9322 (76) | -5576 / -5576 (45) | 4 / 4 of 6 |
| range >= 10 % · k 16 · sell over · old | +1788 / +1788 (25) | +3339 / +3339 (39) | +19909 / +19888 (44) | -7559 / -10432 (34) | +10265 / +9322 (76) | -5576 / -5576 (45) | 4 / 4 of 6 |
| range >= 10 % · k 16 · sell over · new | +56 / +56 (1) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | 1 / 1 of 6 |
| range >= 30 % · k 4 · buy under · all | -1193 / -1193 (131) | +4673 / +4673 (109) | +18116 / +18148 (174) | +8945 / +8941 (151) | -6754 / -6754 (135) | +3034 / +3034 (93) | 4 / 4 of 6 |
| range >= 30 % · k 4 · buy under · old | -1037 / -1037 (129) | +4673 / +4673 (109) | +18116 / +18148 (174) | +8945 / +8941 (151) | -6754 / -6754 (135) | +2797 / +2797 (92) | 4 / 4 of 6 |
| range >= 30 % · k 4 · buy under · new | -156 / -156 (2) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +237 / +237 (1) | 1 / 1 of 6 |
| range >= 30 % · k 4 · sell over · all | -9393 / -9393 (100) | -12351 / -12351 (100) | +6129 / +6129 (123) | -657 / -657 (132) | -7513 / -7677 (151) | -15932 / -15932 (100) | 1 / 1 of 6 |
| range >= 30 % · k 4 · sell over · old | -10035 / -10035 (98) | -12351 / -12351 (100) | +6129 / +6129 (123) | -657 / -657 (132) | -7513 / -7677 (151) | -16409 / -16409 (98) | 1 / 1 of 6 |
| range >= 30 % · k 4 · sell over · new | +642 / +642 (2) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +477 / +477 (2) | 2 / 2 of 6 |
| range >= 30 % · k 8 · buy under · all | +9094 / +8636 (38) | -3291 / -3291 (19) | +18650 / +18682 (59) | +2749 / +2749 (27) | +2824 / +2826 (31) | +5305 / +5305 (27) | 5 / 5 of 6 |
| range >= 30 % · k 8 · buy under · old | +9158 / +8700 (37) | -3291 / -3291 (19) | +18650 / +18682 (59) | +2749 / +2749 (27) | +2824 / +2826 (31) | +5305 / +5305 (27) | 5 / 5 of 6 |
| range >= 30 % · k 8 · buy under · new | -64 / -64 (1) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | 0 / 0 of 6 |
| range >= 30 % · k 8 · sell over · all | +613 / +613 (24) | -6788 / -6788 (28) | +5182 / +5182 (30) | -1861 / -1861 (29) | -15389 / -15389 (56) | +394 / +394 (30) | 3 / 3 of 6 |
| range >= 30 % · k 8 · sell over · old | +613 / +613 (24) | -6788 / -6788 (28) | +5182 / +5182 (30) | -1861 / -1861 (29) | -15389 / -15389 (56) | +394 / +394 (30) | 3 / 3 of 6 |
| range >= 30 % · k 8 · sell over · new | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | 0 / 0 of 6 |
| range >= 30 % · k 16 · buy under · all | +2790 / +2790 (6) | +1163 / +1163 (2) | -406 / -406 (3) | +1295 / +1295 (2) | +1121 / +1121 (5) | +2306 / +2306 (3) | 5 / 5 of 6 |
| range >= 30 % · k 16 · buy under · old | +2790 / +2790 (6) | +1163 / +1163 (2) | -406 / -406 (3) | +1295 / +1295 (2) | +1121 / +1121 (5) | +2306 / +2306 (3) | 5 / 5 of 6 |
| range >= 30 % · k 16 · buy under · new | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | 0 / 0 of 6 |
| range >= 30 % · k 16 · sell over · all | -2033 / -2033 (3) | +1546 / +1546 (4) | +18501 / +18480 (23) | -3744 / -3744 (5) | +3310 / +3310 (8) | +106 / +106 (7) | 4 / 4 of 6 |
| range >= 30 % · k 16 · sell over · old | -2033 / -2033 (3) | +1546 / +1546 (4) | +18501 / +18480 (23) | -3744 / -3744 (5) | +3310 / +3310 (8) | +106 / +106 (7) | 4 / 4 of 6 |
| range >= 30 % · k 16 · sell over · new | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | +0 / +0 (0) | 0 / 0 of 6 |

## 8. Time-shift twin (null of the exit machinery: same fills replayed 3600 s away, entry = the print there, same target distance; no wick context) against the real fills, buy under / sell over

| cut | real fills | twin fills | real net / fill | twin net / fill | real − twin | twin wins n x bps | twin small n x bps | twin big n x bps |
|---|---|---|---|---|---|---|---|---|
| k 4 · buy under · L 4 ms | 14867 | 14824 | +3.1 | -3.6 | +6.7 | 8493 x +79.7 | 3083 x -23.4 | 3248 x -202.9 |
| k 4 · sell over · L 4 ms | 14748 | 14719 | -17.8 | -12.6 | -5.2 | 8464 x +77.7 | 2991 x -23.7 | 3264 x -236.6 |
| k 8 · buy under · L 4 ms | 3071 | 3063 | +19.6 | -4.3 | +23.9 | 1106 x +139.3 | 1478 x -19.1 | 479 x -290.1 |
| k 8 · sell over · L 4 ms | 3268 | 3263 | -37.8 | -22.6 | -15.2 | 1178 x +154.7 | 1488 x -24.3 | 597 x -368.4 |
| k 16 · buy under · L 4 ms | 452 | 450 | +21.8 | +16.4 | +5.3 | 86 x +262.7 | 334 x -12.1 | 30 x -372.3 |
| k 16 · sell over · L 4 ms | 616 | 616 | +23.7 | +6.1 | +17.6 | 160 x +332.1 | 395 x -25.8 | 61 x -642.2 |
| k 4 · buy under · L 230 ms | 14867 | 14824 | +2.8 | -3.6 | +6.5 | 8493 x +79.7 | 3083 x -23.4 | 3248 x -202.9 |
| k 4 · sell over · L 230 ms | 14748 | 14719 | -18.1 | -12.6 | -5.5 | 8462 x +77.8 | 2992 x -23.7 | 3265 x -236.6 |
| k 8 · buy under · L 230 ms | 3071 | 3063 | +18.9 | -4.3 | +23.2 | 1106 x +139.3 | 1478 x -19.1 | 479 x -290.1 |
| k 8 · sell over · L 230 ms | 3268 | 3263 | -39.1 | -22.6 | -16.5 | 1178 x +154.7 | 1488 x -24.3 | 597 x -368.4 |
| k 16 · buy under · L 230 ms | 452 | 450 | +18.9 | +16.4 | +2.4 | 86 x +262.7 | 334 x -12.1 | 30 x -372.3 |
| k 16 · sell over · L 230 ms | 616 | 616 | +17.5 | +6.1 | +11.4 | 160 x +332.1 | 395 x -25.8 | 61 x -642.2 |

## 9. Coin-hours of the sample in the causal states (for the ceiling in `ceiling.md`): hours with trailing 60-min range >= x % on the 100-ms grid

| set | coin-days | coin-hours >= 3 % | >= 10 % | >= 30 % |
|---|---|---|---|---|
| old | 159 | 2848.8 | 1462.1 | 241.4 |
| new | 160 | 374.7 | 34.3 | 1.9 |
