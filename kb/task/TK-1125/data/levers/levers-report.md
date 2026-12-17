# TK-1125 levers on the per-coin fit (seen data 12.12.2025 - 13.11.2026, nothing registered)

- reconciliation of the fit-history windows under the base setting against the coin-fit run: 2655 windows compared, 2655 equal to the cent (max |difference| 0.000000 $), 0 windows of the old run missing here
- reading rule of the turbo-critic F4 applied by code: top 20 armed 24 h holds = True, armed 72 h holds = True -> holds

## Watchlist (rolling, from data before the hour)

| list | distinct_coins | on_at_once_min | on_at_once_max | events_on_list | events_on_list_fitted_coins | coins_with_wick_while_on_list |
|---|---|---|---|---|---|---|
| top 10 | 449 | 10 | 10 | 387 | 362 | 109 |
| top 20 | 465 | 20 | 20 | 1016 | 903 | 210 |
| top 40 | 476 | 40 | 40 | 2279 | 1984 | 311 |

Eligible coins per hour (a finite 3-h NATR and a trailing 24-h quote volume >= 1,000,000 $): min 341, median 440, max 526.


## Selectors (money of the chosen variant, $ at 500 $ a position, fees in)

| row | episodes_armed | episodes_with_fill | episodes_up | episodes_down | fills | usd | coins | up | down | flat | best3_usd | usd_without_best3 | best_month | best_month_usd | months_up | months_down | armed_coin_hours | bursts_in_armed_time | bursts_with_fill | coins_armed | armed_per_hour_median | armed_per_hour_max | fill_coins_per_hour_median | fill_coins_per_hour_max |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| all coins, armed 24 h (no list) | 1701 | 907 | 655 | 252 | 20880 | 28 136 | 102 | 77 | 25 | 0 | 6 529 | 21 607 | 2026-08 | 5 992 | 11 | 1 | 45 714 | 639 | 260 | 151 | 6 | 24 | 1 | 9 |
| top 20, armed 24 h | 1412 | 563 | 412 | 151 | 8533 | 16 766 | 99 | 76 | 23 | 0 | 4 817 | 11 949 | 2026-10 | 2 758 | 11 | 1 | 19 255 | 283 | 103 | 151 | 3 | 9 | 1 | 4 |
| top 20, armed 72 h | 1089 | 494 | 344 | 150 | 14636 | 25 674 | 101 | 73 | 28 | 0 | 6 819 | 18 855 | 2026-04 | 4 884 | 11 | 1 | 35 635 | 447 | 156 | 151 | 5 | 13 | 1 | 5 |
| top 20, armed 60 min | 1290 | 198 | 148 | 50 | 814 | 3 889 | 69 | 54 | 15 | 0 | 1 059 | 2 830 | 2026-10 | 1 219 | 9 | 2 | 974 | 46 | 13 | 134 | 1 | 6 | 1 | 2 |
| top 20, 2 wicks in 24 h | 419 | 176 | 136 | 40 | 3079 | 6 287 | 65 | 50 | 15 | 0 | 2 101 | 4 186 | 2026-10 | 2 268 | 8 | 3 | 5 248 | 103 | 40 | 113 | 1 | 6 | 1 | 3 |
| top 20, 3 wicks in 24 h | 131 | 54 | 43 | 11 | 1172 | 1 891 | 31 | 24 | 7 | 0 | 1 170 | 721 | 2026-06 | 992 | 6 | 5 | 1 499 | 34 | 12 | 67 | 1 | 3 | 1 | 2 |
| top 20, armed 24 h, own bursts mostly A | 156 | 53 | 39 | 14 | 443 | 1 520 | 16 | 14 | 2 | 0 | 1 190 | 330 | 2026-10 | 723 | 10 | 2 | 1 628 | 28 | 8 | 27 | 1 | 3 | 1 | 2 |
| top 20, armed 24 h, last wick returned | 1223 | 488 | 361 | 127 | 7325 | 15 391 | 97 | 72 | 25 | 0 | 4 678 | 10 713 | 2026-10 | 2 768 | 10 | 2 | 16 140 | 242 | 88 | 147 | 2 | 9 | 1 | 4 |
| top 10, armed 24 h | 1050 | 367 | 278 | 89 | 5083 | 10 245 | 90 | 64 | 26 | 0 | 3 525 | 6 719 | 2026-10 | 2 069 | 11 | 1 | 11 359 | 134 | 44 | 143 | 2 | 7 | 1 | 3 |
| top 40, armed 24 h | 1680 | 771 | 573 | 198 | 13113 | 23 760 | 100 | 77 | 23 | 0 | 5 865 | 17 896 | 2026-08 | 4 688 | 10 | 2 | 29 427 | 504 | 213 | 151 | 4 | 14 | 1 | 6 |

## Levers on the main selector (each alone against the base)

| lever | group | usd | delta | fills | episodes_changed | episodes_up | episodes_down | coins_up | coins_down | share_best3_coins | share_best_month | note |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| base | base | 16 765.91 | 0.00 | 8533 | 0 | 0 | 0 | 0 | 0 |  |  | the old assumption: 600-s time-out, no stop |
| exit to the centre | exit | 13 521.30 | -3 244.61 | 6872 | 296 | 134 | 162 | 29 | 36 | 0.63 | 0.39 |  |
| exit half way | exit | 17 308.96 | 543.05 | 8727 | 281 | 121 | 160 | 37 | 42 | 2.44 | 2.13 | carried by <= 3 coins |
| exit fixed 50 bps | exit | 17 083.40 | 317.49 | 15048 | 604 | 259 | 345 | 48 | 54 | 6.98 | 3.91 | carried by <= 3 coins |
| exit fixed 100 bps | exit | 18 442.61 | 1 676.70 | 10766 | 568 | 262 | 306 | 53 | 45 | 1.25 | 0.76 | carried by <= 3 coins |
| exit fixed 200 bps | exit | 17 983.73 | 1 217.82 | 8817 | 541 | 253 | 288 | 45 | 53 | 1.76 | 0.92 | carried by <= 3 coins |
| time-out 30 s | exit | 13 889.49 | -2 876.42 | 14620 | 704 | 312 | 392 | 53 | 60 | 0.99 | 0.37 |  |
| time-out 120 s | exit | 16 135.58 | -630.33 | 11271 | 627 | 301 | 326 | 52 | 53 | 4.24 | 3.13 | carried by <= 3 coins |
| exit target on the live centre | exit | 16 043.11 | -722.80 | 10003 | 610 | 262 | 348 | 55 | 50 | 2.92 | 1.56 | carried by <= 3 coins |
| hard stop 4 sigma | stop | -9 282.46 | -26 048.37 | 21479 | 728 | 213 | 515 | 19 | 93 | 0.23 | 0.20 |  |
| hard stop 8 sigma | stop | -6 965.81 | -23 731.72 | 16732 | 723 | 241 | 482 | 31 | 82 | 0.34 | 0.29 |  |
| hard stop 16 sigma | stop | -18 751.04 | -35 516.95 | 13741 | 673 | 237 | 436 | 26 | 82 | 0.44 | 0.35 |  |
| far side off in a run | run | 11 632.52 | -5 133.39 | 7462 | 565 | 237 | 328 | 45 | 62 | 0.57 | 0.43 |  |
| ladder x0.75 | depth | 20 215.01 | 3 449.10 | 14135 | 667 | 390 | 277 | 68 | 37 | 0.67 | 0.39 |  |
| ladder x1.25 | depth | 14 331.77 | -2 434.14 | 5648 | 610 | 264 | 346 | 41 | 62 | 0.63 | 0.43 |  |
| ladder x1.5 | depth | 10 731.04 | -6 034.87 | 3967 | 639 | 244 | 395 | 40 | 67 | 0.33 | 0.29 |  |
| deepest 3 rungs only | depth | 6 014.12 | -10 751.78 | 1746 | 611 | 190 | 421 | 30 | 74 | 0.29 | 0.17 |  |
| shallowest 3 rungs only | depth | 11 602.23 | -5 163.68 | 7336 | 350 | 112 | 238 | 22 | 61 | 0.47 | 0.28 |  |
| cancel-and-exit 50 ms | cancel | -3 567.39 | -20 333.30 | 11968 | 545 | 142 | 403 | 18 | 82 | 0.24 | 0.19 |  |
| cancel-and-exit 200 ms | cancel | -106.16 | -16 872.07 | 12617 | 565 | 175 | 390 | 20 | 80 | 0.32 | 0.17 |  |
| cancel-and-exit 1000 ms | cancel | 7 419.80 | -9 346.10 | 13278 | 564 | 203 | 361 | 23 | 76 | 0.33 | 0.22 |  |
| reaction: turn 10 % | reaction | 17 554.22 | 788.31 | 8457 | 204 | 126 | 78 | 41 | 21 | 0.74 | 0.44 |  |
| reaction: turn 50 % | reaction | 14 690.09 | -2 075.82 | 10161 | 369 | 150 | 219 | 39 | 50 | 0.73 | 0.33 |  |
| reaction: volume repeat | reaction | 14 944.22 | -1 821.69 | 8038 | 307 | 165 | 142 | 39 | 47 | 0.98 | 0.40 |  |
| reaction: tape decay | reaction | 17 604.73 | 838.82 | 8492 | 258 | 134 | 124 | 35 | 34 | 2.30 | 0.68 | carried by <= 3 coins |
| latency 2 ms | latency | 24 810.66 | 8 044.75 | 9916 | 384 | 254 | 130 | 57 | 30 | 0.58 | 0.23 |  |
| exit at 1 s if not back | exit2 | -3 622.32 | -20 388.23 | 22321 | 739 | 237 | 502 | 28 | 84 | 0.26 | 0.17 |  |
| exit at 3 s if not back | exit2 | -11.11 | -16 777.02 | 20605 | 741 | 260 | 481 | 32 | 84 | 0.29 | 0.19 |  |
| exit at 10 s if not back | exit2 | 5 752.46 | -11 013.45 | 19115 | 754 | 298 | 456 | 39 | 74 | 0.39 | 0.22 |  |
| exit at 30 s if not back | exit2 | 12 979.61 | -3 786.30 | 14364 | 693 | 310 | 383 | 53 | 60 | 0.75 | 0.27 |  |
| exit at the coin's own p50 return time | exit2 | -2 323.41 | -19 089.32 | 22648 | 701 | 222 | 479 | 27 | 75 | 0.28 | 0.17 |  |
| exit at the coin's own p90 return time | exit2 | 5 937.43 | -10 828.48 | 18002 | 696 | 276 | 420 | 38 | 64 | 0.39 | 0.28 |  |
| price stop 1 x the wick depth past the fill | exit2 | -27 799.14 | -44 565.05 | 12035 | 561 | 173 | 388 | 28 | 77 | 0.40 | 0.18 |  |
| price stop 2 x the wick depth past the fill | exit2 | -27 652.74 | -44 418.65 | 10566 | 456 | 144 | 312 | 20 | 76 | 0.53 | 0.28 |  |
| size A x2 | size | 18 285.52 | 1 519.61 | 8533 | 53 | 39 | 14 | 14 | 2 | 0.78 | 0.48 |  |
| size B x0.5 | size | 16 765.91 | 0.00 | 8533 | 0 | 0 | 0 | 0 | 0 |  |  |  |
| size B x0 | size | 16 765.91 | 0.00 | 8533 | 0 | 0 | 0 | 0 | 0 |  |  |  |
| first fill of an episode only | fills | 1 141.10 | -15 624.81 | 563 | 496 | 135 | 361 | 20 | 75 | 0.30 | 0.18 |  |
| base (600-s time-out) + the side stands aside after a break exit | exit3 | 15 217.18 | -1 548.73 | 9530 | 315 | 115 | 200 | 32 | 54 | 1.38 | 0.72 | carried by <= 3 coins |
| exit at 1 s if not back + the side stands aside after a break exit | exit3 | 5 872.21 | -10 893.70 | 7939 | 913 | 385 | 528 | 40 | 83 | 0.42 | 0.21 |  |
| exit at 3 s if not back + the side stands aside after a break exit | exit3 | 6 062.64 | -10 703.27 | 8534 | 912 | 406 | 506 | 47 | 77 | 0.40 | 0.20 |  |
| exit at 10 s if not back + the side stands aside after a break exit | exit3 | 9 173.54 | -7 592.37 | 9443 | 890 | 408 | 482 | 51 | 75 | 0.58 | 0.24 |  |
| exit at 30 s if not back + the side stands aside after a break exit | exit3 | 11 479.98 | -5 285.92 | 9759 | 833 | 385 | 448 | 49 | 74 | 0.70 | 0.28 |  |
| exit at the coin's own p50 return time + the side stands aside after a break exit | exit3 | 7 121.82 | -9 644.09 | 7893 | 830 | 348 | 482 | 41 | 74 | 0.45 | 0.22 |  |
| exit at the coin's own p90 return time + the side stands aside after a break exit | exit3 | 8 799.72 | -7 966.19 | 9648 | 810 | 351 | 459 | 44 | 72 | 0.55 | 0.22 |  |
| price stop 1 x the wick depth past the fill + the side stands aside after a break exit | exit3 | 3 328.02 | -13 437.89 | 8291 | 687 | 270 | 417 | 39 | 78 | 0.37 | 0.23 |  |
| price stop 2 x the wick depth past the fill + the side stands aside after a break exit | exit3 | 4 238.76 | -12 527.15 | 8134 | 570 | 221 | 349 | 35 | 74 | 0.33 | 0.24 |  |

The row `base` is the 600-s time-out with no stop: the old assumption, not the owner's. The rows of group exit2 are the owner's exit family (the 4 ms counted in the time-out exit); the rows of group exit3 are the same rules with the side standing aside after its first break exit in the window.


## The base fills by the time from the fill to the exit

| fill_to_exit | win n | win usd | small minus n | small minus usd | tail n | tail usd | all n | all usd |
|---|---|---|---|---|---|---|---|---|
| <= 1 s | 1038 | 8 039 | 17 | -15 | 0 | 0 | 1055 | 8 024 |
| 1-3 s | 275 | 1 587 | 0 | 0 | 0 | 0 | 275 | 1 587 |
| 3-10 s | 549 | 3 534 | 0 | 0 | 0 | 0 | 549 | 3 534 |
| 10-30 s | 804 | 6 048 | 0 | 0 | 0 | 0 | 804 | 6 048 |
| 30-120 s | 1287 | 11 128 | 1 | -0 | 0 | 0 | 1288 | 11 128 |
| 120-600 s | 1435 | 14 163 | 0 | 0 | 0 | 0 | 1435 | 14 163 |
| 600 s (the time-out) | 1064 | 7 940 | 716 | -1 639 | 1347 | -34 019 | 3127 | -27 718 |

## Tails and wins of the base under each exit-type rule (same fill matched)

| lever | base tails n | base tails usd | tails same fill n | tails same fill usd base | tails same fill usd lever | tails cut to small or win n | tails smaller n | tails unchanged n | tails worse n | base wins n | base wins usd | wins same fill n | wins same fill usd base | wins same fill usd lever | wins kept n | wins cut short n | wins lost n (lever <= 0) | wins lost usd | base small minuses n | base small minuses usd | small minuses same fill n | small minuses same fill usd base | small minuses same fill usd lever | base fills with no same fill under the lever n | base fills with no same fill under the lever usd | lever fills with no same fill in the base n | lever fills with no same fill in the base usd | check: delta total | check: delta of the parts |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| exit to the centre | 1347 | -34 019 | 1091 | -26 777 | -26 777 | 0 | 0 | 1091 | 0 | 6452 | 52 439 | 4800 | 40 743 | 40 866 | 4431 | 273 | 369 | -7 368 | 734 | -1 654 | 631 | -1 415 | -1 445 | 2011 | 4 215 | 350 | 877 | -3 245 | -3 245 |
| exit half way | 1347 | -34 019 | 1247 | -31 919 | -24 619 | 238 | 2 | 1007 | 0 | 6452 | 52 439 | 6009 | 48 402 | 40 724 | 5986 | 1709 | 23 | -169 | 734 | -1 654 | 633 | -1 398 | -145 | 644 | 1 680 | 838 | 1 349 | 543 | 543 |
| exit fixed 50 bps | 1347 | -34 019 | 1011 | -26 103 | -7 462 | 602 | 4 | 404 | 1 | 6452 | 52 439 | 4779 | 39 335 | 14 981 | 4690 | 3776 | 89 | -993 | 734 | -1 654 | 512 | -1 172 | 111 | 2231 | 4 706 | 8746 | 9 454 | 317 | 317 |
| exit fixed 100 bps | 1347 | -34 019 | 1042 | -27 113 | -12 607 | 402 | 2 | 638 | 0 | 6452 | 52 439 | 4630 | 39 482 | 21 587 | 4440 | 2812 | 190 | -1 965 | 734 | -1 654 | 514 | -1 148 | 41 | 2347 | 5 544 | 4580 | 9 421 | 1 677 | 1 677 |
| exit fixed 200 bps | 1347 | -34 019 | 1025 | -26 239 | -18 264 | 185 | 2 | 838 | 0 | 6452 | 52 439 | 4377 | 40 017 | 30 076 | 4018 | 1672 | 359 | -4 550 | 734 | -1 654 | 490 | -1 081 | -237 | 2641 | 4 069 | 2925 | 6 409 | 1 218 | 1 218 |
| time-out 30 s | 1347 | -34 019 | 939 | -23 393 | -6 148 | 549 | 282 | 1 | 107 | 6452 | 52 439 | 4364 | 37 986 | 16 629 | 3393 | 1657 | 971 | -13 433 | 734 | -1 654 | 487 | -1 118 | -717 | 2743 | 3 291 | 8830 | 4 126 | -2 876 | -2 876 |
| time-out 120 s | 1347 | -34 019 | 1009 | -25 518 | -13 064 | 405 | 394 | 2 | 208 | 6452 | 52 439 | 4773 | 40 236 | 26 273 | 4077 | 1181 | 696 | -10 448 | 734 | -1 654 | 510 | -1 138 | -976 | 2241 | 3 186 | 4979 | 3 903 | -630 | -630 |
| exit target on the live centre | 1347 | -34 019 | 1154 | -29 256 | -14 446 | 563 | 220 | 262 | 109 | 6452 | 52 439 | 5313 | 44 293 | 27 722 | 4653 | 3228 | 660 | -8 141 | 734 | -1 654 | 570 | -1 275 | -233 | 1496 | 3 004 | 2966 | 3 000 | -723 | -723 |
| hard stop 4 sigma | 1347 | -34 019 | 367 | -7 660 | -1 677 | 286 | 65 | 0 | 16 | 6452 | 52 439 | 1659 | 11 828 | 1 302 | 739 | 88 | 920 | -10 351 | 734 | -1 654 | 300 | -644 | -783 | 6207 | 13 242 | 19153 | -8 125 | -26 048 | -26 048 |
| hard stop 8 sigma | 1347 | -34 019 | 401 | -9 239 | -2 928 | 177 | 177 | 4 | 43 | 6452 | 52 439 | 1732 | 12 872 | 3 558 | 1052 | 48 | 680 | -9 630 | 734 | -1 654 | 305 | -646 | -1 231 | 6095 | 13 779 | 14294 | -6 365 | -23 732 | -23 732 |
| hard stop 16 sigma | 1347 | -34 019 | 492 | -11 376 | -6 061 | 44 | 260 | 57 | 131 | 6452 | 52 439 | 1980 | 15 360 | 8 378 | 1566 | 64 | 414 | -7 393 | 734 | -1 654 | 343 | -745 | -1 719 | 5718 | 13 527 | 10926 | -19 350 | -35 517 | -35 517 |
| cancel-and-exit 50 ms | 1347 | -34 019 | 498 | -12 436 | -6 562 | 173 | 55 | 250 | 20 | 6452 | 52 439 | 2303 | 18 663 | 9 761 | 1582 | 67 | 721 | -8 778 | 734 | -1 654 | 335 | -750 | -939 | 5397 | 11 289 | 8832 | -5 828 | -20 333 | -20 333 |
| cancel-and-exit 200 ms | 1347 | -34 019 | 617 | -14 980 | -8 018 | 260 | 63 | 262 | 32 | 6452 | 52 439 | 2925 | 24 496 | 12 987 | 1950 | 128 | 975 | -11 671 | 734 | -1 654 | 395 | -878 | -944 | 4596 | 8 129 | 8680 | -4 131 | -16 872 | -16 872 |
| cancel-and-exit 1000 ms | 1347 | -34 019 | 969 | -23 730 | -12 973 | 379 | 129 | 414 | 47 | 6452 | 52 439 | 4584 | 38 353 | 20 945 | 3061 | 105 | 1523 | -17 666 | 734 | -1 654 | 512 | -1 152 | -1 252 | 2468 | 3 296 | 7213 | 701 | -9 346 | -9 346 |
| exit at 1 s if not back | 1347 | -34 019 | 713 | -18 594 | -1 734 | 583 | 104 | 0 | 26 | 6452 | 52 439 | 3167 | 27 639 | 4 576 | 1926 | 1417 | 1241 | -13 551 | 734 | -1 654 | 405 | -881 | -359 | 4248 | 8 602 | 18036 | -6 105 | -20 388 | -20 388 |
| exit at 3 s if not back | 1347 | -34 019 | 790 | -20 340 | -2 516 | 603 | 139 | 0 | 48 | 6452 | 52 439 | 3608 | 30 680 | 6 730 | 2391 | 1632 | 1217 | -14 099 | 734 | -1 654 | 408 | -869 | -379 | 3727 | 7 295 | 15799 | -3 846 | -16 777 | -16 777 |
| exit at 10 s if not back | 1347 | -34 019 | 944 | -24 419 | -3 920 | 638 | 227 | 3 | 76 | 6452 | 52 439 | 4120 | 35 494 | 10 464 | 2907 | 1773 | 1213 | -15 255 | 734 | -1 654 | 493 | -1 074 | -471 | 2976 | 6 765 | 13558 | -321 | -11 013 | -11 013 |
| exit at 30 s if not back | 1347 | -34 019 | 959 | -24 118 | -6 134 | 558 | 287 | 1 | 113 | 6452 | 52 439 | 4396 | 38 223 | 16 563 | 3408 | 1670 | 988 | -13 680 | 734 | -1 654 | 497 | -1 129 | -746 | 2681 | 3 789 | 8512 | 3 297 | -3 786 | -3 786 |
| exit at the coin's own p50 return time | 1347 | -34 019 | 832 | -20 168 | -2 516 | 644 | 137 | 0 | 51 | 6452 | 52 439 | 3861 | 31 906 | 6 271 | 2463 | 1744 | 1398 | -15 097 | 734 | -1 654 | 501 | -1 085 | -425 | 3339 | 6 114 | 17454 | -5 654 | -19 089 | -19 089 |
| exit at the coin's own p90 return time | 1347 | -34 019 | 982 | -24 502 | -4 738 | 660 | 224 | 2 | 96 | 6452 | 52 439 | 4568 | 37 489 | 10 764 | 3210 | 1923 | 1358 | -16 560 | 734 | -1 654 | 542 | -1 193 | -449 | 2441 | 4 971 | 11910 | 361 | -10 828 | -10 828 |
| price stop 1 x the wick depth past the fill | 1347 | -34 019 | 546 | -13 744 | -9 907 | 41 | 225 | 125 | 155 | 6452 | 52 439 | 2321 | 18 671 | 13 267 | 1951 | 59 | 370 | -5 799 | 734 | -1 654 | 334 | -719 | -1 537 | 5332 | 12 557 | 8834 | -29 622 | -44 565 | -44 565 |
| price stop 2 x the wick depth past the fill | 1347 | -34 019 | 655 | -16 804 | -15 726 | 9 | 144 | 362 | 140 | 6452 | 52 439 | 2834 | 23 421 | 19 999 | 2623 | 126 | 211 | -3 826 | 734 | -1 654 | 398 | -842 | -1 215 | 4646 | 10 990 | 6679 | -30 710 | -44 419 | -44 419 |
| base (600-s time-out) + the side stands aside after a break exit | 1347 | -34 019 | 999 | -25 242 | -23 870 | 56 | 0 | 943 | 0 | 6452 | 52 439 | 4722 | 37 392 | 36 030 | 4694 | 402 | 28 | -296 | 734 | -1 654 | 497 | -1 107 | -941 | 2315 | 5 724 | 3312 | 3 998 | -1 549 | -1 549 |
| exit at 1 s if not back + the side stands aside after a break exit | 1347 | -34 019 | 452 | -11 136 | -2 114 | 327 | 85 | 0 | 40 | 6452 | 52 439 | 1973 | 16 278 | 4 949 | 1368 | 889 | 605 | -6 624 | 734 | -1 654 | 231 | -485 | -146 | 5877 | 12 109 | 5283 | 3 183 | -10 894 | -10 894 |
| exit at 3 s if not back + the side stands aside after a break exit | 1347 | -34 019 | 489 | -12 127 | -2 492 | 332 | 115 | 0 | 42 | 6452 | 52 439 | 2148 | 16 753 | 5 123 | 1520 | 933 | 628 | -7 195 | 734 | -1 654 | 240 | -512 | -251 | 5656 | 12 653 | 5657 | 3 683 | -10 703 | -10 703 |
| exit at 10 s if not back + the side stands aside after a break exit | 1347 | -34 019 | 561 | -13 066 | -2 512 | 378 | 126 | 0 | 57 | 6452 | 52 439 | 2493 | 20 152 | 7 477 | 1845 | 1030 | 648 | -7 708 | 734 | -1 654 | 274 | -605 | -328 | 5205 | 10 285 | 6115 | 4 537 | -7 592 | -7 592 |
| exit at 30 s if not back + the side stands aside after a break exit | 1347 | -34 019 | 617 | -15 367 | -4 111 | 363 | 168 | 0 | 86 | 6452 | 52 439 | 2745 | 22 440 | 10 912 | 2182 | 1044 | 563 | -7 269 | 734 | -1 654 | 306 | -690 | -349 | 4865 | 10 382 | 6091 | 5 028 | -5 286 | -5 286 |
| exit at the coin's own p50 return time + the side stands aside after a break exit | 1347 | -34 019 | 519 | -12 758 | -2 321 | 357 | 112 | 0 | 50 | 6452 | 52 439 | 2237 | 18 403 | 5 878 | 1567 | 995 | 670 | -7 395 | 734 | -1 654 | 262 | -554 | -218 | 5515 | 11 675 | 4875 | 3 782 | -9 644 | -9 644 |
| exit at the coin's own p90 return time + the side stands aside after a break exit | 1347 | -34 019 | 587 | -13 657 | -3 250 | 377 | 148 | 0 | 62 | 6452 | 52 439 | 2660 | 20 903 | 8 199 | 1998 | 1077 | 662 | -7 676 | 734 | -1 654 | 303 | -675 | -254 | 4983 | 10 195 | 6098 | 4 105 | -7 966 | -7 966 |
| price stop 1 x the wick depth past the fill + the side stands aside after a break exit | 1347 | -34 019 | 468 | -13 081 | -7 894 | 46 | 203 | 90 | 129 | 6452 | 52 439 | 1863 | 16 747 | 12 077 | 1612 | 124 | 251 | -4 719 | 734 | -1 654 | 233 | -478 | -917 | 5969 | 13 579 | 5727 | 62 | -13 438 | -13 438 |
| price stop 2 x the wick depth past the fill + the side stands aside after a break exit | 1347 | -34 019 | 602 | -15 631 | -12 725 | 45 | 157 | 285 | 115 | 6452 | 52 439 | 2471 | 21 575 | 18 339 | 2336 | 279 | 135 | -2 692 | 734 | -1 654 | 304 | -693 | -807 | 5156 | 11 514 | 4757 | -569 | -12 527 | -12 527 |
