# TK-1125 trailing stops and exits at the live Kalman centre: the rule-level DETAIL (sums over all coins; NOT the result for a coin - the per-coin result is `exits-trail-report.md`)

Seen data 12.12.2025 - 13.11.2026, a description, nothing registered. Same 8 533 fills as `breaks.py`, frozen variant, 500 $, maker 1.4 / taker 3.5 bps, latency 4 ms. Sums and counts only.

Rules (written before the run, see the module docstring): targets at 10 / 25 / 50 / 75 % of the way to the live centre, at it, past it by 10 / 25 / 50 / 100 %; trails fix(x, Y) / centre(Z) / cross(Y) with age 0 / 1 / 3 / 10 / 30 s; combos = half at a target + rest on a trail. 760 options a horizon, 2 horizons = 1 520 rows (trials).

## Reconcile

| check | value |
|---|---|
| fills | 8 533 |
| tape ok (entry print found, path read) | 8 533 |
| path ends: episode end / tape end / gap | 8396 / 20 / 117 |
| filter warm-up < 1 h before the fill | 0 |
| base net recomputed from p_in / p_out / how: max |diff| bps | 0 |
| time-out fills (how 2): my 600-s print equals the stored exit time and price | 3127 of 3127 |
| fills with the best open profit >= +10 bps after fees that closed in minus (1 805 in breaks.py) | 1805, -31571.70 $ |
| fills that reached +10 bps after fees (8 222 in breaks.py) | 8 222 |
| resting fills: my live centre of the fill second equals the stored centre within 1 tick | 5840 of 5840 |
| resting fills: ... within 1e-6 of the price | 5831 of 5840 |
| virtual fills: ... within 1 tick (the decision second can be earlier) | 1824 of 2693 |
| fills without a way to the live centre at the fill (D <= 0: no x-trail, no target at arming) | 16 |
| earliest target exit after the fill, ms (>= 4 by construction) | 4 |
| earliest stop exit after the fill, ms (>= 8: the decision print >= 4 ms, the order 4 ms later) | 8 |
| target exits within 20 ms of the fill, all q: taker (marketable when placed) / maker | 3416 / 3841 |
| stop exits within 20 ms of the fill, all trails | 23 831 |
| base exits within 20 ms of the fill (600-s base: how 0 maker / how 1 taker) | 382 / 175 |
| target exits that were marketable when placed (taker) / maker, all q | 21991 / 51527 |
| target exits per q (maker + taker, within the path) | 0.1: 8435, 0.25: 8350, 0.5: 8265, 0.75: 8222, 1: 8192, 1.1: 8182, 1.25: 8148, 1.5: 8018, 2: 7706 |

## Horizon `h600`: 600-s time-out (as the base); reference 16766 $ (the 600-s base 16766 $)

### Targets (all 9)

| name | usd | d_ref | coins up | coins down | eps up | eps down | tail cut n | tail cut $ change | win cut n | win cut $ change | 1805 saved n | 1805 saved $ | base wins cut n | base wins cut $ | hold p90 s | peak open |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| target 10 % of the way to the live centre (short of it) | 8128 | -8638 | 27 | 72 | 172 | 386 | 1 058 | 28726 | 6 286 | -39464 | 1 636 | 30464 | 6 074 | -39993 | 38 | 7 |
| target 25 % of the way to the live centre (short of it) | 12335 | -4431 | 31 | 67 | 176 | 379 | 818 | 23191 | 6 279 | -30192 | 1 382 | 25711 | 5 894 | -31297 | 276 | 9 |
| target 50 % of the way to the live centre (short of it) | 16786 | 20 | 43 | 54 | 214 | 325 | 576 | 15058 | 5 672 | -17700 | 1 092 | 17648 | 4 928 | -19992 | 600 | 10 |
| target 75 % of the way to the live centre (short of it) | 18624 | 1858 | 54 | 44 | 267 | 285 | 489 | 12831 | 6 348 | -13305 | 986 | 15144 | 4 035 | -19496 | 600 | 13 |
| target at the live centre | 16896 | 130 | 51 | 47 | 281 | 271 | 431 | 10046 | 6 337 | -12102 | 923 | 12238 | 3 913 | -20257 | 600 | 18 |
| target past the live centre by 10 % of the way | 15737 | -1029 | 52 | 46 | 277 | 274 | 414 | 9512 | 6 384 | -12573 | 892 | 11550 | 3 852 | -21555 | 600 | 22 |
| target past the live centre by 25 % of the way | 15296 | -1470 | 55 | 43 | 282 | 266 | 387 | 8832 | 6 295 | -12251 | 855 | 10792 | 3 699 | -22922 | 600 | 24 |
| target past the live centre by 50 % of the way | 15209 | -1556 | 50 | 47 | 281 | 255 | 344 | 7518 | 6 142 | -10800 | 790 | 9254 | 3 533 | -24695 | 600 | 25 |
| target past the live centre by 100 % of the way | 14329 | -2437 | 47 | 50 | 256 | 267 | 288 | 5799 | 5 987 | -9594 | 696 | 7173 | 3 460 | -27508 | 601 | 25 |

### Trails by age (change against the reference, $; the same rule at 0 / 1 / 3 / 10 / 30 s)

| rule | d_ref age 0 s | d_ref age 1 s | d_ref age 3 s | d_ref age 10 s | d_ref age 30 s |
|---|---|---|---|---|---|
| centre Z0.5 | 475 | 502 | 503 | 483 | 423 |
| centre Z1 | 886 | 921 | 928 | 911 | 979 |
| centre Z2 | 593 | 598 | 620 | 648 | 997 |
| cross Y0.25 | 62 | 64 | 64 | 45 | 103 |
| cross Y0.50 | 197 | 199 | 198 | 184 | 244 |
| cross Y0.75 | -206 | -203 | -205 | -180 | -170 |
| fix x0.10 Y0.25 | -10639 | -8782 | -7872 | -6046 | -2442 |
| fix x0.10 Y0.50 | -10257 | -8531 | -7486 | -5390 | -1694 |
| fix x0.10 Y0.75 | -10408 | -8482 | -7507 | -5244 | -2060 |
| fix x0.25 Y0.25 | -6837 | -5686 | -5188 | -3523 | -1344 |
| fix x0.25 Y0.50 | -6488 | -5341 | -4650 | -2765 | -592 |
| fix x0.25 Y0.75 | -6589 | -5456 | -4806 | -2686 | -1025 |
| fix x0.50 Y0.25 | -406 | 257 | 446 | 829 | 1200 |
| fix x0.50 Y0.50 | -86 | 522 | 716 | 1126 | 1532 |
| fix x0.50 Y0.75 | 118 | 579 | 810 | 1434 | 1754 |

### Trails: the 8 best by money (change against the reference)

| name | usd | d_ref | coins up | coins down | eps up | eps down | tail cut n | tail cut $ change | win cut n | win cut $ change | 1805 saved n | 1805 saved $ | base wins cut n | base wins cut $ | hold p90 s | peak open |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| trail: armed at 50 % of the way to the live centre, 75 % of the best profit given back, age >= 30 s | 18520 | 1754 | 34 | 55 | 126 | 202 | 377 | 8750 | 1 170 | -7479 | 605 | 9681 | 1 076 | -7594 | 600 | 13 |
| trail: armed at 50 % of the way to the live centre, 50 % of the best profit given back, age >= 30 s | 18298 | 1532 | 37 | 53 | 139 | 226 | 377 | 9264 | 1 643 | -8553 | 609 | 10528 | 1 428 | -9110 | 600 | 12 |
| trail: armed at 50 % of the way to the live centre, 75 % of the best profit given back, age >= 10 s | 18200 | 1434 | 36 | 53 | 124 | 213 | 377 | 9155 | 1 301 | -8382 | 624 | 10052 | 1 205 | -8514 | 600 | 13 |
| trail: armed at 50 % of the way to the live centre, 25 % of the best profit given back, age >= 30 s | 17966 | 1200 | 40 | 51 | 144 | 249 | 377 | 9574 | 2 202 | -9441 | 610 | 11084 | 1 865 | -10554 | 600 | 12 |
| trail: armed at 50 % of the way to the live centre, 50 % of the best profit given back, age >= 10 s | 17892 | 1126 | 35 | 56 | 134 | 244 | 377 | 9731 | 1 828 | -9619 | 628 | 10976 | 1 601 | -10210 | 600 | 12 |
| centre trail: armed on the return to within 2 sigma of the live centre, stop 2 sigma behind it (ratchet), age >= 30 s | 17762 | 997 | 44 | 51 | 202 | 294 | 597 | 12475 | 2 747 | -13209 | 1 038 | 14295 | 2 418 | -14513 | 600 | 11 |
| centre trail: armed on the return to within 1 sigma of the live centre, stop 1 sigma behind it (ratchet), age >= 30 s | 17745 | 979 | 45 | 50 | 197 | 299 | 579 | 12158 | 2 905 | -13033 | 1 047 | 14021 | 2 543 | -14344 | 600 | 11 |
| centre trail: armed on the return to within 1 sigma of the live centre, stop 1 sigma behind it (ratchet), age >= 3 s | 17694 | 928 | 49 | 46 | 197 | 302 | 585 | 12450 | 3 262 | -13434 | 1 050 | 14335 | 2 880 | -14820 | 600 | 11 |

### Combos: the 8 best by money

| name | usd | d_ref | coins up | coins down | eps up | eps down | tail cut n | tail cut $ change | win cut n | win cut $ change | 1805 saved n | 1805 saved $ | base wins cut n | base wins cut $ | hold p90 s | peak open |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| half at target 75 % of the way to the live centre (short of it) + rest on trail: armed at 50 % of the way to the live centre, 75 % of the best profit given back, age >= 30 s | 18422 | 1656 | 46 | 52 | 247 | 305 | 600 | 11856 | 6 356 | -11457 | 1 075 | 13516 | 4 196 | -14195 | 600 | 13 |
| half at target 75 % of the way to the live centre (short of it) + rest on trail: armed at 50 % of the way to the live centre, 50 % of the best profit given back, age >= 30 s | 18269 | 1504 | 46 | 52 | 245 | 307 | 600 | 12121 | 6 357 | -12045 | 1 075 | 13951 | 4 184 | -14965 | 600 | 13 |
| half at target 75 % of the way to the live centre (short of it) + rest on centre trail: armed on the return to within 1 sigma of the live centre, stop 1 sigma behind it (ratchet), age >= 30 s | 18127 | 1361 | 52 | 46 | 255 | 302 | 615 | 13254 | 6 357 | -13907 | 1 099 | 15269 | 4 129 | -17497 | 600 | 13 |
| half at target 75 % of the way to the live centre (short of it) + rest on centre trail: armed on the return to within 1 sigma of the live centre, stop 1 sigma behind it (ratchet), age >= 10 s | 18083 | 1317 | 52 | 46 | 255 | 302 | 616 | 13402 | 6 355 | -14131 | 1 100 | 15437 | 4 121 | -17748 | 600 | 13 |
| half at target 75 % of the way to the live centre (short of it) + rest on trail: armed at 50 % of the way to the live centre, 25 % of the best profit given back, age >= 30 s | 18076 | 1310 | 44 | 54 | 253 | 300 | 600 | 12286 | 6 357 | -12536 | 1 075 | 14249 | 4 168 | -15642 | 600 | 13 |
| half at target 75 % of the way to the live centre (short of it) + rest on centre trail: armed on the return to within 1 sigma of the live centre, stop 1 sigma behind it (ratchet), age >= 3 s | 18075 | 1310 | 52 | 46 | 255 | 302 | 617 | 13426 | 6 355 | -14163 | 1 101 | 15447 | 4 123 | -17787 | 600 | 13 |
| half at target 75 % of the way to the live centre (short of it) + rest on centre trail: armed on the return to within 1 sigma of the live centre, stop 1 sigma behind it (ratchet), age >= 1 s | 18070 | 1305 | 52 | 46 | 255 | 302 | 617 | 13426 | 6 355 | -14168 | 1 101 | 15448 | 4 123 | -17792 | 600 | 13 |
| half at target 75 % of the way to the live centre (short of it) + rest on centre trail: armed on the return to within 2 sigma of the live centre, stop 2 sigma behind it (ratchet), age >= 30 s | 18061 | 1295 | 52 | 46 | 251 | 305 | 621 | 13421 | 6 354 | -14066 | 1 089 | 15425 | 4 139 | -17660 | 600 | 13 |

### Walk-forward per coin (the choice among a family, earlier closed fills of the coin only)

| family | margin | usd | d_ref | switched | coins up | coins down | eps up | eps down | tail cut n | tail cut $ change | win cut n | win cut $ change | 1805 saved n | 1805 saved $ | base wins cut n | base wins cut $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| targets | 0 | 19177 | 2411 | 5 653 | 29 | 27 | 158 | 174 | 330 | 9391 | 4 162 | -8233 | 615 | 10634 | 2 676 | -16756 |
| targets | 100 | 18522 | 1756 | 4 024 | 18 | 19 | 93 | 127 | 228 | 7393 | 3 005 | -6481 | 409 | 8249 | 1 967 | -13271 |
| trails | 0 | 17278 | 512 | 5 314 | 20 | 33 | 90 | 181 | 435 | 11268 | 1 803 | -11543 | 655 | 12375 | 1 687 | -11816 |
| trails | 100 | 16646 | -120 | 2 912 | 8 | 18 | 43 | 98 | 269 | 7689 | 1 099 | -8183 | 383 | 8266 | 1 037 | -8326 |
| combos | 0 | 16124 | -642 | 5 476 | 24 | 35 | 138 | 197 | 484 | 11479 | 4 089 | -13043 | 755 | 12857 | 2 964 | -16096 |
| combos | 100 | 16416 | -350 | 3 389 | 12 | 19 | 71 | 110 | 324 | 8578 | 2 535 | -9439 | 482 | 9459 | 1 849 | -11308 |
| everything | 0 | 17870 | 1104 | 6 133 | 30 | 29 | 153 | 198 | 408 | 10036 | 4 082 | -9918 | 687 | 11322 | 2 735 | -16903 |
| everything | 100 | 17875 | 1109 | 4 250 | 18 | 20 | 90 | 133 | 297 | 8290 | 2 934 | -7752 | 463 | 9117 | 1 946 | -13487 |

### At a wick vs far: change against the 600-s base, $ (within 2 s of a wick extreme / 2-60 s / 1-10 min / farther than 10 min; 272 / 222 / 538 / 7 501 fills)

| name | wick0 d_base600 $ | wick1 d_base600 $ | wick2 d_base600 $ | wick3 d_base600 $ |
|---|---|---|---|---|
| target 75 % of the way to the live centre (short of it) | 304 | -73 | 35 | 1591 |
| target at the live centre | 651 | -184 | -404 | 68 |
| target 50 % of the way to the live centre (short of it) | -675 | -405 | -34 | 1133 |
| trail: armed at 50 % of the way to the live centre, 75 % of the best profit given back, age >= 30 s | 141 | -241 | 36 | 1819 |
| trail: armed at 50 % of the way to the live centre, 50 % of the best profit given back, age >= 30 s | 87 | -316 | -140 | 1901 |
| trail: armed at 50 % of the way to the live centre, 75 % of the best profit given back, age >= 10 s | 18 | -345 | 51 | 1710 |
| half at target 75 % of the way to the live centre (short of it) + rest on trail: armed at 50 % of the way to the live centre, 75 % of the best profit given back, age >= 30 s | 204 | -249 | -73 | 1774 |
| half at target 75 % of the way to the live centre (short of it) + rest on trail: armed at 50 % of the way to the live centre, 50 % of the best profit given back, age >= 30 s | 166 | -300 | -121 | 1757 |
| half at target 75 % of the way to the live centre (short of it) + rest on centre trail: armed on the return to within 1 sigma of the live centre, stop 1 sigma behind it (ratchet), age >= 30 s | 87 | -107 | 72 | 1309 |
| walk-forward targets, margin 0 | -54 | -478 | 879 | 2064 |
| walk-forward targets, margin 100 | -214 | -468 | 506 | 1932 |
| walk-forward trails, margin 0 | -260 | -290 | 433 | 629 |
| walk-forward trails, margin 100 | -206 | -182 | 111 | 157 |
| walk-forward combos, margin 0 | -253 | -605 | 737 | -520 |
| walk-forward combos, margin 100 | -314 | -574 | 472 | 67 |
| walk-forward everything, margin 0 | -71 | -372 | 719 | 827 |
| walk-forward everything, margin 100 | -135 | -360 | 464 | 1139 |

### Concentration: the change against the reference without the best 3 coins / best 5 episodes

| option | change | best3_coins | change_without_best3_coins | best5_episodes | change_without_best5_episodes | coins_up | coins_down | episodes_up | episodes_down |
|---|---|---|---|---|---|---|---|---|---|
| target 10 % of the way to the live centre (short of it) | -8638 | 1468 | -10105 | 2033 | -10671 | 27 | 72 | 172 | 386 |
| target 25 % of the way to the live centre (short of it) | -4431 | 1681 | -6112 | 2082 | -6513 | 31 | 67 | 176 | 379 |
| target 50 % of the way to the live centre (short of it) | 20 | 1485 | -1465 | 2036 | -2016 | 43 | 54 | 214 | 325 |
| target 75 % of the way to the live centre (short of it) | 1858 | 1571 | 287 | 2162 | -304 | 54 | 44 | 267 | 285 |
| target at the live centre | 130 | 898 | -768 | 1672 | -1542 | 51 | 47 | 281 | 271 |
| target past the live centre by 10 % of the way | -1029 | 1003 | -2033 | 1738 | -2767 | 52 | 46 | 277 | 274 |
| target past the live centre by 25 % of the way | -1470 | 1038 | -2508 | 1888 | -3358 | 55 | 43 | 282 | 266 |
| target past the live centre by 50 % of the way | -1556 | 1452 | -3009 | 2153 | -3709 | 50 | 47 | 281 | 255 |
| target past the live centre by 100 % of the way | -2437 | 2013 | -4449 | 2473 | -4910 | 47 | 50 | 256 | 267 |
| best trail #78: trail: armed at 50 % of the way to the live centre, 75 % of the best profit given back, age >= 30 s | 1754 | 2137 | -383 | 2203 | -449 | 34 | 55 | 126 | 202 |
| best trail #77: trail: armed at 50 % of the way to the live centre, 50 % of the best profit given back, age >= 30 s | 1532 | 2138 | -606 | 2285 | -753 | 37 | 53 | 139 | 226 |
| best trail #63: trail: armed at 50 % of the way to the live centre, 75 % of the best profit given back, age >= 10 s | 1434 | 2155 | -722 | 2239 | -805 | 36 | 53 | 124 | 213 |
| best combo #378: half at target 75 % of the way to the live centre (short of it) + rest on trail: armed at 50 % of the way to the live centre, 75 % of the best profit given back, age >= 30 s | 1656 | 2157 | -502 | 2303 | -647 | 46 | 52 | 247 | 305 |
| best combo #377: half at target 75 % of the way to the live centre (short of it) + rest on trail: armed at 50 % of the way to the live centre, 50 % of the best profit given back, age >= 30 s | 1504 | 2143 | -639 | 2341 | -838 | 46 | 52 | 245 | 307 |
| best combo #380: half at target 75 % of the way to the live centre (short of it) + rest on centre trail: armed on the return to within 1 sigma of the live centre, stop 1 sigma behind it (ratchet), age >= 30 s | 1361 | 1296 | 65 | 1911 | -550 | 52 | 46 | 255 | 302 |
| walk-forward targets margin 0 | 2411 | 1870 | 541 | 2232 | 179 | 29 | 27 | 158 | 174 |
| walk-forward targets margin 100 | 1756 | 1963 | -207 | 2197 | -441 | 18 | 19 | 93 | 127 |
| walk-forward trails margin 0 | 512 | 2153 | -1641 | 2434 | -1923 | 20 | 33 | 90 | 181 |
| walk-forward trails margin 100 | -120 | 2023 | -2143 | 2035 | -2155 | 8 | 18 | 43 | 98 |
| walk-forward combos margin 0 | -642 | 1973 | -2614 | 2270 | -2912 | 24 | 35 | 138 | 197 |
| walk-forward combos margin 100 | -350 | 1956 | -2307 | 2003 | -2353 | 12 | 19 | 71 | 110 |
| walk-forward everything margin 0 | 1104 | 1986 | -883 | 2694 | -1590 | 30 | 29 | 153 | 198 |
| walk-forward everything margin 100 | 1109 | 2142 | -1033 | 2642 | -1534 | 18 | 20 | 90 | 133 |
| trail #76: trail: armed at 50 % of the way to the live centre, 25 % of the best profit given back, age >= 30 s | 1200 | 2042 | -842 | 2376 | -1176 | 40 | 51 | 144 | 249 |
| trail #62: trail: armed at 50 % of the way to the live centre, 50 % of the best profit given back, age >= 10 s | 1126 | 2029 | -903 | 2307 | -1181 | 35 | 56 | 134 | 244 |
| trail #81: centre trail: armed on the return to within 2 sigma of the live centre, stop 2 sigma behind it (ratchet), age >= 30 s | 997 | 1273 | -276 | 1779 | -782 | 44 | 51 | 202 | 294 |
| trail #80: centre trail: armed on the return to within 1 sigma of the live centre, stop 1 sigma behind it (ratchet), age >= 30 s | 979 | 1368 | -389 | 1728 | -749 | 45 | 50 | 197 | 299 |
| trail #50: centre trail: armed on the return to within 1 sigma of the live centre, stop 1 sigma behind it (ratchet), age >= 3 s | 928 | 1377 | -449 | 1722 | -794 | 49 | 46 | 197 | 302 |
| combo #365: half at target 75 % of the way to the live centre (short of it) + rest on centre trail: armed on the return to within 1 sigma of the live centre, stop 1 sigma behind it (ratchet), age >= 10 s | 1317 | 1304 | 13 | 1913 | -596 | 52 | 46 | 255 | 302 |
| combo #376: half at target 75 % of the way to the live centre (short of it) + rest on trail: armed at 50 % of the way to the live centre, 25 % of the best profit given back, age >= 30 s | 1310 | 2104 | -794 | 2374 | -1064 | 44 | 54 | 253 | 300 |
| combo #350: half at target 75 % of the way to the live centre (short of it) + rest on centre trail: armed on the return to within 1 sigma of the live centre, stop 1 sigma behind it (ratchet), age >= 3 s | 1310 | 1310 | -1 | 1906 | -597 | 52 | 46 | 255 | 302 |
| combo #335: half at target 75 % of the way to the live centre (short of it) + rest on centre trail: armed on the return to within 1 sigma of the live centre, stop 1 sigma behind it (ratchet), age >= 1 s | 1305 | 1310 | -5 | 1907 | -602 | 52 | 46 | 255 | 302 |
| combo #381: half at target 75 % of the way to the live centre (short of it) + rest on centre trail: armed on the return to within 2 sigma of the live centre, stop 2 sigma behind it (ratchet), age >= 30 s | 1295 | 1279 | 16 | 1953 | -658 | 52 | 46 | 251 | 305 |

## Horizon `hend`: no time-out: hold to the target or to the end of the armed episode (mark to the last print); reference 8932 $ (the 600-s base 16766 $)

### Targets (all 9)

| name | usd | d_ref | coins up | coins down | eps up | eps down | tail cut n | tail cut $ change | win cut n | win cut $ change | 1805 saved n | 1805 saved $ | base wins cut n | base wins cut $ | hold p90 s | peak open |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| target 10 % of the way to the live centre (short of it) | 6403 | -2530 | 17 | 82 | 107 | 453 | 531 | 59437 | 7 706 | -61994 | 1 756 | 33213 | 6 072 | -40022 | 38 | 9 |
| target 25 % of the way to the live centre (short of it) | 5997 | -2935 | 19 | 80 | 103 | 457 | 457 | 48739 | 7 702 | -51744 | 1 687 | 32936 | 5 891 | -31439 | 276 | 14 |
| target 50 % of the way to the live centre (short of it) | 9593 | 661 | 27 | 71 | 111 | 433 | 380 | 39689 | 7 102 | -39152 | 1 619 | 30791 | 4 920 | -19960 | 979 | 17 |
| target 75 % of the way to the live centre (short of it) | 9541 | 608 | 31 | 68 | 173 | 387 | 355 | 37454 | 7 784 | -37018 | 1 604 | 29786 | 4 022 | -21180 | 1523 | 21 |
| target at the live centre | 8023 | -910 | 32 | 67 | 182 | 380 | 343 | 35747 | 7 771 | -36833 | 1 599 | 28860 | 3 893 | -22827 | 1990 | 24 |
| target past the live centre by 10 % of the way | 6733 | -2199 | 34 | 65 | 183 | 379 | 339 | 35310 | 7 824 | -37685 | 1 594 | 28556 | 3 832 | -24412 | 2188 | 26 |
| target past the live centre by 25 % of the way | 5087 | -3846 | 33 | 66 | 193 | 368 | 328 | 34059 | 7 825 | -38073 | 1 584 | 28065 | 3 770 | -26952 | 3430 | 26 |
| target past the live centre by 50 % of the way | 3874 | -5058 | 39 | 60 | 194 | 366 | 319 | 30441 | 7 835 | -35612 | 1 575 | 27246 | 3 881 | -33968 | 8130 | 26 |
| target past the live centre by 100 % of the way | 10824 | 1892 | 38 | 61 | 184 | 377 | 304 | 27979 | 7 842 | -26160 | 1 562 | 26527 | 4 355 | -46250 | 23487 | 31 |

### Trails by age (change against the reference, $; the same rule at 0 / 1 / 3 / 10 / 30 s)

| rule | d_ref age 0 s | d_ref age 1 s | d_ref age 3 s | d_ref age 10 s | d_ref age 30 s |
|---|---|---|---|---|---|
| centre Z0.5 | 4700 | 4727 | 4728 | 4727 | 4789 |
| centre Z1 | 4459 | 4494 | 4501 | 4498 | 4642 |
| centre Z2 | 3932 | 3979 | 4000 | 4042 | 4500 |
| cross Y0.25 | 4467 | 4469 | 4470 | 4451 | 4567 |
| cross Y0.50 | 4679 | 4682 | 4680 | 4666 | 4786 |
| cross Y0.75 | 4163 | 4166 | 4164 | 4189 | 4257 |
| fix x0.10 Y0.25 | -4203 | -2346 | -1436 | 390 | 3993 |
| fix x0.10 Y0.50 | -3748 | -2060 | -1014 | 1032 | 4815 |
| fix x0.10 Y0.75 | -3982 | -2056 | -1112 | 1195 | 4493 |
| fix x0.25 Y0.25 | -5321 | -4170 | -3672 | -2007 | 171 |
| fix x0.25 Y0.50 | -4746 | -3637 | -2950 | -1124 | 1107 |
| fix x0.25 Y0.75 | -4671 | -3508 | -2925 | -792 | 870 |
| fix x0.50 Y0.25 | 2168 | 2832 | 3020 | 3403 | 3773 |
| fix x0.50 Y0.50 | 2436 | 3025 | 3223 | 3606 | 4024 |
| fix x0.50 Y0.75 | 2542 | 2997 | 3211 | 3845 | 4195 |

### Trails: the 8 best by money (change against the reference)

| name | usd | d_ref | coins up | coins down | eps up | eps down | tail cut n | tail cut $ change | win cut n | win cut $ change | 1805 saved n | 1805 saved $ | base wins cut n | base wins cut $ | hold p90 s | peak open |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| trail: armed at 10 % of the way to the live centre, 50 % of the best profit given back, age >= 30 s | 13747 | 4815 | 21 | 77 | 112 | 393 | 553 | 58293 | 4 519 | -53594 | 1 520 | 26106 | 2 949 | -25956 | 118 | 9 |
| centre trail: armed on the return to within 0.5 sigma of the live centre, stop 0.5 sigma behind it (ratchet), age >= 30 s | 13722 | 4789 | 29 | 68 | 105 | 396 | 400 | 41853 | 4 228 | -37248 | 1 545 | 26499 | 2 608 | -14368 | 727 | 16 |
| cross trail: armed when the live centre is crossed, 50 % of the best profit given back, age >= 30 s | 13718 | 4786 | 28 | 68 | 102 | 390 | 399 | 42071 | 3 975 | -37423 | 1 611 | 26488 | 2 363 | -14175 | 906 | 16 |
| centre trail: armed on the return to within 0.5 sigma of the live centre, stop 0.5 sigma behind it (ratchet), age >= 3 s | 13660 | 4728 | 28 | 69 | 104 | 398 | 400 | 41921 | 4 513 | -37377 | 1 546 | 26711 | 2 877 | -14715 | 718 | 16 |
| centre trail: armed on the return to within 0.5 sigma of the live centre, stop 0.5 sigma behind it (ratchet), age >= 10 s | 13660 | 4727 | 28 | 69 | 104 | 398 | 400 | 41896 | 4 456 | -37353 | 1 545 | 26705 | 2 830 | -14688 | 719 | 16 |
| centre trail: armed on the return to within 0.5 sigma of the live centre, stop 0.5 sigma behind it (ratchet), age >= 1 s | 13659 | 4727 | 28 | 69 | 104 | 398 | 400 | 41922 | 4 520 | -37380 | 1 546 | 26711 | 2 884 | -14716 | 718 | 16 |
| centre trail: armed on the return to within 0.5 sigma of the live centre, stop 0.5 sigma behind it (ratchet), age >= 0 s | 13632 | 4700 | 28 | 69 | 104 | 398 | 400 | 41923 | 4 535 | -37407 | 1 546 | 26713 | 2 898 | -14749 | 718 | 16 |
| cross trail: armed when the live centre is crossed, 50 % of the best profit given back, age >= 1 s | 13614 | 4682 | 28 | 68 | 102 | 391 | 399 | 42111 | 4 040 | -37567 | 1 610 | 26531 | 2 425 | -14351 | 896 | 16 |

### Combos: the 8 best by money

| name | usd | d_ref | coins up | coins down | eps up | eps down | tail cut n | tail cut $ change | win cut n | win cut $ change | 1805 saved n | 1805 saved $ | base wins cut n | base wins cut $ | hold p90 s | peak open |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| half at target 75 % of the way to the live centre (short of it) + rest on trail: armed at 10 % of the way to the live centre, 50 % of the best profit given back, age >= 30 s | 13847 | 4914 | 23 | 76 | 151 | 409 | 556 | 58913 | 7 793 | -54146 | 1 531 | 26700 | 4 446 | -28516 | 118 | 11 |
| half at target 50 % of the way to the live centre (short of it) + rest on trail: armed at 10 % of the way to the live centre, 50 % of the best profit given back, age >= 30 s | 13820 | 4888 | 22 | 76 | 117 | 428 | 556 | 59107 | 7 103 | -54349 | 1 544 | 27127 | 5 180 | -27408 | 118 | 9 |
| half at target 75 % of the way to the live centre (short of it) + rest on trail: armed at 50 % of the way to the live centre, 75 % of the best profit given back, age >= 30 s | 13767 | 4835 | 28 | 71 | 156 | 404 | 401 | 35469 | 7 788 | -30743 | 1 521 | 28975 | 4 094 | -15198 | 4503 | 22 |
| half at target 75 % of the way to the live centre (short of it) + rest on trail: armed at 10 % of the way to the live centre, 75 % of the best profit given back, age >= 30 s | 13713 | 4780 | 23 | 76 | 154 | 406 | 556 | 58572 | 7 791 | -53924 | 1 523 | 26012 | 4 390 | -27890 | 209 | 11 |
| half at target 75 % of the way to the live centre (short of it) + rest on trail: armed at 50 % of the way to the live centre, 50 % of the best profit given back, age >= 30 s | 13651 | 4718 | 26 | 73 | 153 | 407 | 401 | 35813 | 7 789 | -31225 | 1 522 | 29446 | 4 092 | -15630 | 4047 | 22 |
| half at target 50 % of the way to the live centre (short of it) + rest on trail: armed at 10 % of the way to the live centre, 75 % of the best profit given back, age >= 30 s | 13623 | 4691 | 22 | 76 | 117 | 428 | 556 | 58789 | 7 103 | -54216 | 1 538 | 26498 | 5 178 | -26804 | 209 | 9 |
| half at target 75 % of the way to the live centre (short of it) + rest on centre trail: armed on the return to within 0.5 sigma of the live centre, stop 0.5 sigma behind it (ratchet), age >= 30 s | 13608 | 4675 | 31 | 68 | 160 | 401 | 408 | 42569 | 7 784 | -38104 | 1 568 | 27036 | 4 125 | -17679 | 883 | 19 |
| half at target 75 % of the way to the live centre (short of it) + rest on centre trail: armed on the return to within 0.5 sigma of the live centre, stop 0.5 sigma behind it (ratchet), age >= 10 s | 13564 | 4632 | 31 | 68 | 160 | 401 | 408 | 42590 | 7 784 | -38169 | 1 567 | 27139 | 4 123 | -17854 | 871 | 19 |

### Walk-forward per coin (the choice among a family, earlier closed fills of the coin only)

| family | margin | usd | d_ref | switched | coins up | coins down | eps up | eps down | tail cut n | tail cut $ change | win cut n | win cut $ change | 1805 saved n | 1805 saved $ | base wins cut n | base wins cut $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| targets | 0 | 19333 | 10401 | 3 728 | 18 | 28 | 74 | 146 | 136 | 14085 | 3 459 | -3734 | 1 465 | 31574 | 1 967 | -23064 |
| targets | 100 | 23036 | 14104 | 3 023 | 15 | 18 | 57 | 112 | 119 | 13337 | 2 789 | 724 | 1 456 | 32165 | 1 628 | -18730 |
| trails | 0 | 8636 | -296 | 2 768 | 6 | 23 | 28 | 98 | 136 | 14271 | 1 239 | -14575 | 1 408 | 30724 | 907 | -14658 |
| trails | 100 | 8826 | -107 | 1 787 | 3 | 15 | 18 | 70 | 103 | 12456 | 972 | -12566 | 1 398 | 31029 | 724 | -14161 |
| combos | 0 | 7467 | -1466 | 3 485 | 8 | 31 | 56 | 144 | 170 | 15946 | 3 197 | -17434 | 1 425 | 30105 | 1 998 | -18160 |
| combos | 100 | 8779 | -153 | 2 624 | 6 | 21 | 38 | 100 | 138 | 14424 | 2 397 | -14588 | 1 415 | 30638 | 1 548 | -16637 |
| everything | 0 | 9970 | 1038 | 4 021 | 18 | 29 | 78 | 157 | 161 | 14799 | 3 548 | -13820 | 1 447 | 30104 | 2 014 | -23396 |
| everything | 100 | 13745 | 4813 | 3 262 | 13 | 20 | 63 | 121 | 136 | 13530 | 2 938 | -8769 | 1 436 | 30625 | 1 683 | -19206 |

### At a wick vs far: change against the 600-s base, $ (within 2 s of a wick extreme / 2-60 s / 1-10 min / farther than 10 min; 272 / 222 / 538 / 7 501 fills)

| name | wick0 d_base600 $ | wick1 d_base600 $ | wick2 d_base600 $ | wick3 d_base600 $ |
|---|---|---|---|---|
| target past the live centre by 100 % of the way | 2314 | -1226 | 2380 | -9410 |
| target 50 % of the way to the live centre (short of it) | -664 | -1520 | 1201 | -6190 |
| target 75 % of the way to the live centre (short of it) | 315 | -1121 | 1330 | -7748 |
| trail: armed at 10 % of the way to the live centre, 50 % of the best profit given back, age >= 30 s | 3 | -1741 | -801 | -480 |
| centre trail: armed on the return to within 0.5 sigma of the live centre, stop 0.5 sigma behind it (ratchet), age >= 30 s | 33 | -594 | 997 | -3481 |
| cross trail: armed when the live centre is crossed, 50 % of the best profit given back, age >= 30 s | 125 | -480 | 1053 | -3746 |
| half at target 75 % of the way to the live centre (short of it) + rest on trail: armed at 10 % of the way to the live centre, 50 % of the best profit given back, age >= 30 s | 79 | -1759 | -549 | -690 |
| half at target 50 % of the way to the live centre (short of it) + rest on trail: armed at 10 % of the way to the live centre, 50 % of the best profit given back, age >= 30 s | -363 | -1818 | -485 | -279 |
| half at target 75 % of the way to the live centre (short of it) + rest on trail: armed at 50 % of the way to the live centre, 75 % of the best profit given back, age >= 30 s | 237 | -521 | 306 | -3020 |
| walk-forward targets, margin 0 | 4815 | 1057 | 254 | -3558 |
| walk-forward targets, margin 100 | 4728 | 1005 | 326 | 211 |
| walk-forward trails, margin 0 | 265 | -235 | -659 | -7500 |
| walk-forward trails, margin 100 | 290 | -214 | -818 | -7197 |
| walk-forward combos, margin 0 | 222 | -564 | -614 | -8344 |
| walk-forward combos, margin 100 | 229 | -464 | -631 | -7120 |
| walk-forward everything, margin 0 | 518 | 75 | -68 | -7320 |
| walk-forward everything, margin 100 | 445 | 30 | -65 | -3430 |

### Concentration: the change against the reference without the best 3 coins / best 5 episodes

| option | change | best3_coins | change_without_best3_coins | best5_episodes | change_without_best5_episodes | coins_up | coins_down | episodes_up | episodes_down |
|---|---|---|---|---|---|---|---|---|---|
| target 10 % of the way to the live centre (short of it) | -2530 | 12961 | -15491 | 16108 | -18637 | 17 | 82 | 107 | 453 |
| target 25 % of the way to the live centre (short of it) | -2935 | 12949 | -15884 | 13814 | -16749 | 19 | 80 | 103 | 457 |
| target 50 % of the way to the live centre (short of it) | 661 | 10576 | -9915 | 12182 | -11522 | 27 | 71 | 111 | 433 |
| target 75 % of the way to the live centre (short of it) | 608 | 10746 | -10138 | 12548 | -11939 | 31 | 68 | 173 | 387 |
| target at the live centre | -910 | 10341 | -11251 | 12371 | -13281 | 32 | 67 | 182 | 380 |
| target past the live centre by 10 % of the way | -2199 | 10303 | -12502 | 11994 | -14193 | 34 | 65 | 183 | 379 |
| target past the live centre by 25 % of the way | -3846 | 10151 | -13996 | 11715 | -15561 | 33 | 66 | 193 | 368 |
| target past the live centre by 50 % of the way | -5058 | 9054 | -14112 | 9563 | -14621 | 39 | 60 | 194 | 366 |
| target past the live centre by 100 % of the way | 1892 | 13911 | -12020 | 15078 | -13186 | 38 | 61 | 184 | 377 |
| best trail #71: trail: armed at 10 % of the way to the live centre, 50 % of the best profit given back, age >= 30 s | 4815 | 14442 | -9627 | 17622 | -12807 | 21 | 77 | 112 | 393 |
| best trail #79: centre trail: armed on the return to within 0.5 sigma of the live centre, stop 0.5 sigma behind it (ratchet), age >= 30 s | 4789 | 12333 | -7544 | 13420 | -8631 | 29 | 68 | 105 | 396 |
| best trail #83: cross trail: armed when the live centre is crossed, 50 % of the best profit given back, age >= 30 s | 4786 | 12279 | -7494 | 13436 | -8650 | 28 | 68 | 102 | 390 |
| best combo #371: half at target 75 % of the way to the live centre (short of it) + rest on trail: armed at 10 % of the way to the live centre, 50 % of the best profit given back, age >= 30 s | 4914 | 14236 | -9322 | 17507 | -12593 | 23 | 76 | 151 | 409 |
| best combo #296: half at target 50 % of the way to the live centre (short of it) + rest on trail: armed at 10 % of the way to the live centre, 50 % of the best profit given back, age >= 30 s | 4888 | 14420 | -9532 | 17580 | -12692 | 22 | 76 | 117 | 428 |
| best combo #378: half at target 75 % of the way to the live centre (short of it) + rest on trail: armed at 50 % of the way to the live centre, 75 % of the best profit given back, age >= 30 s | 4835 | 11477 | -6643 | 12556 | -7722 | 28 | 71 | 156 | 404 |
| walk-forward targets margin 0 | 10401 | 13382 | -2982 | 15387 | -4986 | 18 | 28 | 74 | 146 |
| walk-forward targets margin 100 | 14104 | 13510 | 594 | 15405 | -1301 | 15 | 18 | 57 | 112 |
| walk-forward trails margin 0 | -296 | 6261 | -6557 | 6570 | -6867 | 6 | 23 | 28 | 98 |
| walk-forward trails margin 100 | -107 | 6019 | -6126 | 6570 | -6677 | 3 | 15 | 18 | 70 |
| walk-forward combos margin 0 | -1466 | 6918 | -8384 | 7087 | -8553 | 8 | 31 | 56 | 144 |
| walk-forward combos margin 100 | -153 | 6831 | -6984 | 7087 | -7240 | 6 | 21 | 38 | 100 |
| walk-forward everything margin 0 | 1038 | 8063 | -7026 | 6896 | -5858 | 18 | 29 | 78 | 157 |
| walk-forward everything margin 100 | 4813 | 8126 | -3313 | 6896 | -2083 | 13 | 20 | 63 | 121 |
| trail #49: centre trail: armed on the return to within 0.5 sigma of the live centre, stop 0.5 sigma behind it (ratchet), age >= 3 s | 4728 | 12252 | -7525 | 13379 | -8651 | 28 | 69 | 104 | 398 |
| trail #64: centre trail: armed on the return to within 0.5 sigma of the live centre, stop 0.5 sigma behind it (ratchet), age >= 10 s | 4727 | 12256 | -7529 | 13383 | -8655 | 28 | 69 | 104 | 398 |
| trail #34: centre trail: armed on the return to within 0.5 sigma of the live centre, stop 0.5 sigma behind it (ratchet), age >= 1 s | 4727 | 12252 | -7525 | 13379 | -8652 | 28 | 69 | 104 | 398 |
| trail #19: centre trail: armed on the return to within 0.5 sigma of the live centre, stop 0.5 sigma behind it (ratchet), age >= 0 s | 4700 | 12252 | -7552 | 13379 | -8679 | 28 | 69 | 104 | 398 |
| trail #38: cross trail: armed when the live centre is crossed, 50 % of the best profit given back, age >= 1 s | 4682 | 12257 | -7575 | 13429 | -8747 | 28 | 68 | 102 | 391 |
| combo #372: half at target 75 % of the way to the live centre (short of it) + rest on trail: armed at 10 % of the way to the live centre, 75 % of the best profit given back, age >= 30 s | 4780 | 14124 | -9344 | 17411 | -12630 | 23 | 76 | 154 | 406 |
| combo #377: half at target 75 % of the way to the live centre (short of it) + rest on trail: armed at 50 % of the way to the live centre, 50 % of the best profit given back, age >= 30 s | 4718 | 11610 | -6892 | 12697 | -7979 | 26 | 73 | 153 | 407 |
| combo #297: half at target 50 % of the way to the live centre (short of it) + rest on trail: armed at 10 % of the way to the live centre, 75 % of the best profit given back, age >= 30 s | 4691 | 14310 | -9619 | 17493 | -12802 | 22 | 76 | 117 | 428 |
| combo #379: half at target 75 % of the way to the live centre (short of it) + rest on centre trail: armed on the return to within 0.5 sigma of the live centre, stop 0.5 sigma behind it (ratchet), age >= 30 s | 4675 | 12078 | -7403 | 13290 | -8614 | 31 | 68 | 160 | 401 |
| combo #364: half at target 75 % of the way to the live centre (short of it) + rest on centre trail: armed on the return to within 0.5 sigma of the live centre, stop 0.5 sigma behind it (ratchet), age >= 10 s | 4632 | 12036 | -7404 | 13271 | -8639 | 31 | 68 | 160 | 401 |
