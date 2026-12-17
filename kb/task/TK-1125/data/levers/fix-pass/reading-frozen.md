# TK-1125 levers: the turbo-critic's L4 FIX list items 1 - 8 (seen data 12.12.2025 - 13.11.2026, measured; nothing registered)

FROZEN = the variant (resting / virtual, f 1 / 0.5) of every armed window is the base's choice, only the lever differs from the base (the row is read on this column); RE-CHOSEN = the variant of every window chosen again on the lever's own history money (the first run's way). `same count` = the changed episodes whose number of fills equals the base's; `other` = the changed episodes whose fill set changed. At a wick = a fill within 2 s of a catalogue wick extreme; far = farther than 10 min. Sums and counts only.


## 1. Every lever twice: the frozen column is the reading (item 1)

| lever | group | re-chosen $ | re-chosen change | frozen $ | frozen change | fills | episodes_up | episodes_down | coins_up | coins_down | share_best3_coins | note |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| base | base | 16 766 | 0 | 16 766 | 0 | 8 533 | 0 | 0 | 0 | 0 |  | the old assumption: 600-s time-out, no stop |
| exit to the centre | exit | 13 521 | -3 245 | 13 082 | -3 684 | 7 679 | 152 | 134 | 32 | 32 | 0.69 |  |
| exit half way | exit | 17 309 | 543 | 18 220 | 1 454 | 9 137 | 131 | 148 | 41 | 38 | 1.05 | carried by <= 3 coins |
| exit fixed 50 bps | exit | 17 083 | 317 | 17 839 | 1 073 | 14 417 | 227 | 325 | 47 | 51 | 1.97 | carried by <= 3 coins |
| exit fixed 100 bps | exit | 18 443 | 1 677 | 19 070 | 2 304 | 10 680 | 245 | 289 | 50 | 46 | 0.88 |  |
| exit fixed 200 bps | exit | 17 984 | 1 218 | 18 665 | 1 900 | 8 479 | 248 | 255 | 49 | 46 | 0.77 |  |
| time-out 30 s | exit | 13 889 | -2 876 | 12 809 | -3 957 | 11 630 | 199 | 321 | 42 | 56 | 0.63 |  |
| time-out 120 s | exit | 16 136 | -630 | 16 924 | 158 | 9 687 | 217 | 281 | 48 | 49 | 11.53 | carried by <= 3 coins |
| exit target on the live centre | exit | 16 043 | -723 | 17 385 | 620 | 9 422 | 223 | 319 | 52 | 46 | 2.25 | carried by <= 3 coins |
| hard stop 4 sigma | stop | -9 282 | -26 048 | -465 697 | -482 462 | 68 525 | 64 | 445 | 10 | 88 | 0.31 |  |
| hard stop 8 sigma | stop | -6 966 | -23 732 | -344 030 | -360 796 | 41 753 | 68 | 406 | 11 | 85 | 0.34 |  |
| hard stop 16 sigma | stop | -18 751 | -35 517 | -218 272 | -235 038 | 24 354 | 85 | 302 | 13 | 74 | 0.39 |  |
| far side off in a run | run | 11 633 | -5 133 | 11 571 | -5 195 | 6 402 | 123 | 254 | 29 | 57 | 0.37 |  |
| ladder x0.75 | depth | 20 215 | 3 449 | 22 332 | 5 566 | 15 615 | 396 | 254 | 60 | 42 | 0.43 |  |
| ladder x1.25 | depth | 14 332 | -2 434 | 13 464 | -3 302 | 5 358 | 213 | 350 | 35 | 64 | 0.30 |  |
| ladder x1.5 | depth | 10 731 | -6 035 | 10 464 | -6 302 | 3 535 | 186 | 375 | 35 | 64 | 0.31 |  |
| deepest 3 rungs only | depth | 6 014 | -10 752 | 6 544 | -10 222 | 1 524 | 159 | 402 | 28 | 71 | 0.29 |  |
| shallowest 3 rungs only | depth | 11 602 | -5 164 | 12 931 | -3 835 | 7 842 | 57 | 143 | 16 | 45 | 0.33 |  |
| cancel-and-exit 50 ms | cancel | -3 567 | -20 333 | -61 846 | -78 612 | 25 794 | 48 | 381 | 3 | 83 | 0.30 |  |
| cancel-and-exit 200 ms | cancel | -106 | -16 872 | -10 052 | -26 818 | 16 892 | 70 | 356 | 7 | 79 | 0.28 |  |
| cancel-and-exit 1000 ms | cancel | 7 420 | -9 346 | 7 854 | -8 912 | 12 415 | 108 | 314 | 20 | 67 | 0.37 |  |
| reaction: turn 10 % | reaction | 17 554 | 788 | 17 038 | 272 | 8 553 | 107 | 58 | 33 | 21 | 1.78 | carried by <= 3 coins |
| reaction: turn 50 % | reaction | 14 690 | -2 076 | 16 069 | -697 | 8 300 | 45 | 132 | 17 | 41 | 0.56 |  |
| reaction: volume repeat | reaction | 14 944 | -1 822 | 15 661 | -1 105 | 7 253 | 80 | 109 | 29 | 30 | 1.11 | carried by <= 3 coins |
| reaction: tape decay | reaction | 17 605 | 839 | 15 641 | -1 125 | 8 359 | 85 | 104 | 24 | 35 | 0.89 |  |
| latency 2 ms | latency | 24 811 | 8 045 | 20 349 | 3 583 | 8 962 | 176 | 130 | 47 | 33 | 0.47 |  |
| exit at 1 s if not back | exit2 | -3 622 | -20 388 | -3 269 | -20 035 | 23 536 | 149 | 393 | 20 | 78 | 0.27 |  |
| exit at 3 s if not back | exit2 | -11 | -16 777 | 1 477 | -15 289 | 18 783 | 159 | 381 | 25 | 73 | 0.30 |  |
| exit at 10 s if not back | exit2 | 5 752 | -11 013 | 6 858 | -9 908 | 14 529 | 181 | 353 | 30 | 68 | 0.38 |  |
| exit at 30 s if not back | exit2 | 12 980 | -3 786 | 12 603 | -4 163 | 11 790 | 198 | 322 | 41 | 57 | 0.60 |  |
| exit at the coin's own p50 return time | exit2 | -2 323 | -19 089 | -1 094 | -17 860 | 20 827 | 155 | 387 | 23 | 75 | 0.29 |  |
| exit at the coin's own p90 return time | exit2 | 5 937 | -10 828 | 6 633 | -10 133 | 14 523 | 174 | 359 | 29 | 69 | 0.37 |  |
| price stop 1 x the fill's own distance from the centre past the fill | exit2 | -27 799 | -44 565 | -149 411 | -166 177 | 19 550 | 76 | 286 | 14 | 75 | 0.39 |  |
| price stop 2 x the fill's own distance from the centre past the fill | exit2 | -27 653 | -44 419 | -62 464 | -79 230 | 12 524 | 59 | 182 | 16 | 58 | 0.47 |  |
| arm only the burst side (the side of the last wick) | assume | 7 139 | -9 627 | 9 599 | -7 167 | 4 694 | 118 | 327 | 23 | 65 | 0.37 |  |
| arm only while the coin moves (60-s range >= 30 sigma) | assume | 6 489 | -10 277 | 5 727 | -11 038 | 2 386 | 169 | 387 | 25 | 73 | 0.29 |  |
| arm only while the coin moves (60-s range >= 60 sigma) | assume | 2 386 | -14 380 | 3 127 | -13 639 | 740 | 153 | 409 | 26 | 73 | 0.30 |  |
| burst side only and moving (>= 30 sigma) | assume | 2 070 | -14 696 | 4 795 | -11 971 | 1 372 | 158 | 401 | 25 | 73 | 0.26 |  |
| Kalman gain 0.02 / sigma window 600 s | kalman | 7 415 | -9 351 | 6 935 | -9 831 | 3 916 | 183 | 388 | 30 | 70 | 0.34 |  |
| Kalman gain 0.02 / sigma window 1800 s | kalman | 13 792 | -2 974 | 11 935 | -4 831 | 3 940 | 199 | 364 | 32 | 67 | 0.31 |  |
| Kalman gain 0.02 / sigma window 3600 s | kalman | 12 768 | -3 998 | 13 207 | -3 559 | 4 077 | 223 | 348 | 45 | 54 | 0.59 |  |
| Kalman gain 0.05 / sigma window 600 s | kalman | 13 396 | -3 370 | 13 617 | -3 149 | 8 272 | 273 | 322 | 43 | 54 | 0.65 |  |
| Kalman gain 0.05 / sigma window 3600 s | kalman | 16 789 | 23 | 18 341 | 1 575 | 9 070 | 314 | 263 | 57 | 41 | 1.40 | carried by <= 3 coins |
| Kalman gain 0.1 / sigma window 600 s | kalman | 13 538 | -3 228 | 16 817 | 51 | 15 098 | 397 | 271 | 59 | 41 | 18.69 | carried by <= 3 coins |
| Kalman gain 0.1 / sigma window 1800 s | kalman | 19 231 | 2 465 | 20 098 | 3 332 | 15 736 | 383 | 278 | 57 | 43 | 0.63 |  |
| Kalman gain 0.1 / sigma window 3600 s | kalman | 15 141 | -1 624 | 21 630 | 4 864 | 16 708 | 413 | 238 | 67 | 34 | 0.57 |  |
| Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | kalman2 | 11 307 | -5 459 | 13 901 | -2 865 | 41 259 | 412 | 313 | 49 | 52 | 1.21 | carried by <= 3 coins |
| Kalman gain 0.02 / sigma window 1800 s, ladder in its own sigma | kalman2 | 14 157 | -2 609 | 17 853 | 1 087 | 10 968 | 326 | 281 | 57 | 43 | 1.20 | carried by <= 3 coins |
| Kalman gain 0.02 / sigma window 3600 s, ladder in its own sigma | kalman2 | 13 148 | -3 618 | 14 843 | -1 922 | 6 337 | 254 | 321 | 46 | 52 | 1.13 | carried by <= 3 coins |
| Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma | kalman2 | 12 316 | -4 450 | 17 255 | 489 | 28 446 | 414 | 288 | 61 | 41 | 3.11 | carried by <= 3 coins |
| Kalman gain 0.05 / sigma window 3600 s, ladder in its own sigma | kalman2 | 14 522 | -2 243 | 14 512 | -2 254 | 4 892 | 246 | 326 | 46 | 52 | 0.74 |  |
| Kalman gain 0.1 / sigma window 600 s, ladder in its own sigma | kalman2 | 13 112 | -3 654 | 16 902 | 136 | 25 236 | 408 | 289 | 60 | 42 | 10.11 | carried by <= 3 coins |
| Kalman gain 0.1 / sigma window 1800 s, ladder in its own sigma | kalman2 | 17 271 | 505 | 16 253 | -513 | 7 990 | 263 | 302 | 47 | 50 | 1.55 | carried by <= 3 coins |
| Kalman gain 0.1 / sigma window 3600 s, ladder in its own sigma | kalman2 | 13 764 | -3 002 | 14 168 | -2 598 | 4 575 | 250 | 326 | 46 | 52 | 0.58 |  |
| arm only while the 60-s range >= 0.5 x the distance of rung 1 | moving2 | 10 331 | -6 435 | 10 268 | -6 498 | 6 885 | 114 | 322 | 24 | 68 | 0.29 |  |
| arm only while the 60-s range >= 1 x the distance of rung 1 | moving2 | 6 916 | -9 850 | 7 527 | -9 239 | 5 707 | 158 | 372 | 28 | 69 | 0.26 |  |
| arm only while the 60-s range >= 3 x the coin's rest 60-s range | moving2 | 7 737 | -9 029 | 8 642 | -8 124 | 5 488 | 125 | 334 | 23 | 68 | 0.28 |  |
| arm only while the 60-s range >= 6 x the coin's rest 60-s range | moving2 | 6 892 | -9 874 | 7 034 | -9 732 | 3 474 | 160 | 371 | 26 | 71 | 0.26 |  |
| burst side only and the 60-s range >= 1 x the distance of rung 1 | moving2 | 1 281 | -15 485 | 4 324 | -12 442 | 3 155 | 151 | 400 | 22 | 76 | 0.30 |  |
| burst side only and the 60-s range >= 3 x the coin's rest 60-s range | moving2 | 3 648 | -13 118 | 5 040 | -11 726 | 3 061 | 140 | 385 | 19 | 77 | 0.29 |  |
| re-arm cool-down: a rung stays off 60 s after a break exit | rearm | 17 486 | 720 | 16 752 | -14 | 8 485 | 15 | 23 | 11 | 18 | 7.55 | carried by <= 3 coins |
| re-arm cool-down: a rung stays off 300 s after a break exit | rearm | 16 860 | 94 | 16 509 | -257 | 8 339 | 24 | 57 | 13 | 27 | 1.62 | carried by <= 3 coins |
| re-arm cool-down: a rung stays off until the price is back at the centre | rearm | 17 647 | 881 | 16 476 | -290 | 8 487 | 9 | 21 | 8 | 15 | 1.05 | carried by <= 3 coins |
| side stop at 1.25 x the depth of the deepest rung (from the centre) | sidestop | -42 060 | -58 826 | -82 146 | -98 912 | 13 714 | 40 | 102 | 12 | 45 | 0.43 |  |
| side stop at 1.5 x the depth of the deepest rung (from the centre) | sidestop | -26 325 | -43 091 | -49 568 | -66 334 | 11 492 | 31 | 72 | 7 | 42 | 0.60 |  |
| side stop at 1.5 x the deepest rung + the rung stays off until the price is back at the centre | sidestop | -5 523 | -22 289 | -13 064 | -29 830 | 9 495 | 40 | 77 | 17 | 38 | 0.80 |  |
| exit at 10 s if not back + the rung stays off until the price is back at the centre | rearm | 9 932 | -6 834 | 8 463 | -8 303 | 9 162 | 187 | 347 | 33 | 65 | 0.46 |  |
| exit at 30 s if not back + the rung stays off until the price is back at the centre | rearm | 12 462 | -4 304 | 12 834 | -3 932 | 9 253 | 196 | 324 | 39 | 59 | 0.64 |  |
| size A x2 | size | 18 286 | 1 520 | 18 286 | 1 520 | 8 533 | 39 | 14 | 14 | 2 | 0.78 |  |
| size B x0.5 | size | 16 766 | 0 | 16 766 | 0 | 8 533 | 0 | 0 | 0 | 0 |  |  |
| size B x0 | size | 16 766 | 0 | 16 766 | 0 | 8 533 | 0 | 0 | 0 | 0 |  |  |
| first fill of an episode only | fills | 1 141 | -15 625 | 1 141 | -15 625 | 563 | 135 | 361 | 20 | 75 | 0.30 |  |
| base (600-s time-out) + the side stands aside after a break exit | exit3 | 15 217 | -1 549 | 14 615 | -2 151 | 7 350 | 44 | 129 | 21 | 43 | 0.77 |  |
| exit at 1 s if not back + the side stands aside after a break exit | exit3 | 5 872 | -10 894 | 3 318 | -13 448 | 4 510 | 169 | 372 | 25 | 72 | 0.34 |  |
| exit at 3 s if not back + the side stands aside after a break exit | exit3 | 6 063 | -10 703 | 3 999 | -12 766 | 4 699 | 170 | 369 | 29 | 68 | 0.34 |  |
| exit at 10 s if not back + the side stands aside after a break exit | exit3 | 9 174 | -7 592 | 5 447 | -11 319 | 5 107 | 180 | 354 | 28 | 70 | 0.37 |  |
| exit at 30 s if not back + the side stands aside after a break exit | exit3 | 11 480 | -5 286 | 8 673 | -8 093 | 5 699 | 177 | 343 | 30 | 68 | 0.46 |  |
| exit at the coin's own p50 return time + the side stands aside after a break exit | exit3 | 7 122 | -9 644 | 3 470 | -13 296 | 4 581 | 172 | 369 | 28 | 69 | 0.34 |  |
| exit at the coin's own p90 return time + the side stands aside after a break exit | exit3 | 8 800 | -7 966 | 4 963 | -11 803 | 5 175 | 167 | 366 | 30 | 68 | 0.36 |  |
| price stop 1 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | exit3 | 3 328 | -13 438 | 4 282 | -12 484 | 6 096 | 97 | 276 | 21 | 70 | 0.37 |  |
| price stop 2 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | exit3 | 4 239 | -12 527 | 7 538 | -9 228 | 6 678 | 74 | 206 | 18 | 63 | 0.37 |  |
| no re-arm of a rung within the window (one fill per rung and window) | assume2 | 12 673 | -4 093 | 11 264 | -5 502 | 5 337 | 83 | 227 | 18 | 61 | 0.40 |  |
| one fill per side and window | assume2 | 2 592 | -14 174 | 2 951 | -13 815 | 2 840 | 110 | 356 | 21 | 72 | 0.30 |  |
| size grows with depth 1:2:3:4:5 (same notional for a full ladder) | assume2 | 11 518 | -5 248 | 13 320 | -3 446 | 8 533 | 187 | 374 | 33 | 66 | 0.32 |  |
| size grows with depth 1:4:9:16:25 (same notional for a full ladder) | assume2 | 10 427 | -6 339 | 11 237 | -5 529 | 8 533 | 182 | 379 | 33 | 66 | 0.32 |  |
| return reaction threshold fitted per coin (retrace 10 / 25 / 50 % for the virtual limits; 8 options) | assume2 | 14 082 | -2 684 |  |  |  |  |  |  |  |  |  |
| Kalman gain and sigma window fitted per coin (9 settings x 4 variants = 36 options) | assume2 | 16 698 | -68 |  |  |  |  |  |  |  |  |  |
| Kalman gain and sigma window fitted per coin, the ladder in each setting's own sigma (9 settings x 4 variants = 36 options) | assume2 | 15 335 | -1 431 |  |  |  |  |  |  |  |  |  |

## 1b. Where the change sits: at a wick / far / the same-count placebo (items 1 - 3)

| lever | frozen change | at_wick_fills | at_wick_usd | at_wick_delta | far_fills | far_usd | far_delta | fz same-count eps | fz same-count $ | fz other eps | fz other $ | rc same-count eps | rc same-count $ | rc other eps | rc other $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| base | 0 | 272 | 3 533 | 0 | 7 501 | 11 846 | 0 |  |  |  |  |  |  |  |  |
| exit to the centre | -3 684 | 238 | 3 383 | -150 | 6 850 | 8 913 | -2 933 | 137 | 480 | 149 | -4 164 | 121 | 521 | 175 | -3 766 |
| exit half way | 1 454 | 290 | 3 263 | -270 | 8 039 | 13 630 | 1 783 | 147 | -1 306 | 132 | 2 760 | 132 | -1 087 | 149 | 1 630 |
| exit fixed 50 bps | 1 073 | 493 | 2 150 | -1 383 | 12 049 | 13 490 | 1 644 | 139 | -286 | 413 | 1 359 | 119 | -190 | 485 | 507 |
| exit fixed 100 bps | 2 304 | 390 | 2 528 | -1 005 | 9 156 | 14 657 | 2 811 | 213 | -1 106 | 321 | 3 410 | 188 | -700 | 380 | 2 376 |
| exit fixed 200 bps | 1 900 | 298 | 2 895 | -638 | 7 461 | 14 376 | 2 530 | 270 | -386 | 233 | 2 286 | 241 | -549 | 300 | 1 767 |
| time-out 30 s | -3 957 | 278 | 3 193 | -340 | 10 223 | 9 817 | -2 029 | 185 | -405 | 335 | -3 552 | 147 | -1 111 | 557 | -1 765 |
| time-out 120 s | 158 | 280 | 3 671 | 137 | 8 510 | 12 876 | 1 029 | 288 | -1 052 | 210 | 1 209 | 258 | -1 160 | 369 | 529 |
| exit target on the live centre | 620 | 279 | 3 510 | -23 | 8 281 | 12 235 | 389 | 382 | -2 464 | 160 | 3 083 | 324 | -1 853 | 286 | 1 130 |
| hard stop 4 sigma | -482 462 | 2 894 | -23 023 | -26 556 | 55 776 | -380 098 | -391 944 | 39 | 5 | 470 | -482 467 | 42 | -225 | 686 | -25 824 |
| hard stop 8 sigma | -360 796 | 2 291 | -20 561 | -24 094 | 33 567 | -278 905 | -290 751 | 53 | -262 | 421 | -360 534 | 78 | -158 | 645 | -23 574 |
| hard stop 16 sigma | -235 038 | 1 337 | -13 111 | -16 644 | 19 547 | -176 607 | -188 453 | 45 | -404 | 342 | -234 635 | 102 | -900 | 571 | -34 617 |
| far side off in a run | -5 195 | 213 | 2 218 | -1 315 | 5 769 | 9 329 | -2 518 | 6 | 135 | 371 | -5 330 | 46 | 136 | 519 | -5 270 |
| ladder x0.75 | 5 566 | 339 | 3 850 | 317 | 14 199 | 16 531 | 4 685 | 20 | 136 | 630 | 5 430 | 22 | 169 | 645 | 3 280 |
| ladder x1.25 | -3 302 | 226 | 3 199 | -334 | 4 552 | 8 898 | -2 949 | 42 | 189 | 521 | -3 492 | 37 | 101 | 573 | -2 535 |
| ladder x1.5 | -6 302 | 183 | 2 646 | -887 | 2 896 | 6 585 | -5 262 | 13 | 259 | 548 | -6 561 | 14 | 82 | 625 | -6 116 |
| deepest 3 rungs only | -10 222 | 126 | 2 027 | -1 506 | 1 128 | 3 662 | -8 184 | 0 | 0 | 561 | -10 222 | 1 | 92 | 610 | -10 843 |
| shallowest 3 rungs only | -3 835 | 206 | 2 377 | -1 156 | 7 009 | 9 552 | -2 294 | 0 | 0 | 200 | -3 835 | 60 | -119 | 290 | -5 044 |
| cancel-and-exit 50 ms | -78 612 | 781 | -1 349 | -4 882 | 22 443 | -55 449 | -67 295 | 21 | -155 | 408 | -78 457 | 83 | -913 | 462 | -19 420 |
| cancel-and-exit 200 ms | -26 818 | 434 | 1 572 | -1 962 | 14 659 | -10 362 | -22 208 | 20 | -118 | 406 | -26 700 | 79 | -197 | 486 | -16 675 |
| cancel-and-exit 1000 ms | -8 912 | 299 | 2 364 | -1 169 | 10 883 | 4 516 | -7 331 | 36 | -245 | 386 | -8 667 | 59 | -535 | 505 | -8 811 |
| reaction: turn 10 % | 272 | 266 | 3 182 | -351 | 7 520 | 12 404 | 558 | 156 | 378 | 9 | -106 | 152 | 161 | 52 | 627 |
| reaction: turn 50 % | -697 | 260 | 3 255 | -278 | 7 294 | 11 158 | -688 | 96 | -1 325 | 81 | 628 | 129 | -824 | 240 | -1 251 |
| reaction: volume repeat | -1 105 | 210 | 2 790 | -743 | 6 364 | 12 087 | 240 | 28 | 6 | 161 | -1 111 | 96 | 227 | 211 | -2 049 |
| reaction: tape decay | -1 125 | 207 | 2 734 | -799 | 7 372 | 11 319 | -528 | 136 | 144 | 53 | -1 268 | 153 | 336 | 105 | 503 |
| latency 2 ms | 3 583 | 299 | 3 652 | 119 | 7 875 | 15 140 | 3 294 | 177 | -408 | 129 | 3 991 | 162 | 46 | 222 | 7 999 |
| exit at 1 s if not back | -20 035 | 343 | 990 | -2 543 | 20 606 | -2 935 | -14 782 | 89 | -649 | 453 | -19 386 | 58 | -524 | 681 | -19 864 |
| exit at 3 s if not back | -15 289 | 305 | 1 766 | -1 767 | 16 502 | 821 | -11 025 | 111 | -508 | 429 | -14 781 | 81 | -632 | 660 | -16 145 |
| exit at 10 s if not back | -9 908 | 286 | 2 294 | -1 239 | 12 765 | 5 092 | -6 754 | 137 | -409 | 397 | -9 499 | 103 | -513 | 651 | -10 500 |
| exit at 30 s if not back | -4 163 | 283 | 3 221 | -312 | 10 358 | 9 713 | -2 133 | 188 | -439 | 332 | -3 725 | 151 | -769 | 542 | -3 017 |
| exit at the coin's own p50 return time | -17 860 | 334 | 1 152 | -2 381 | 18 162 | -948 | -12 794 | 99 | -538 | 443 | -17 321 | 72 | -627 | 629 | -18 462 |
| exit at the coin's own p90 return time | -10 133 | 292 | 2 382 | -1 151 | 12 752 | 4 890 | -6 956 | 140 | -259 | 393 | -9 874 | 113 | -544 | 583 | -10 284 |
| price stop 1 x the fill's own distance from the centre past the fill | -166 177 | 840 | -6 670 | -10 203 | 16 313 | -122 970 | -134 816 | 57 | -195 | 305 | -165 982 | 123 | -459 | 438 | -44 106 |
| price stop 2 x the fill's own distance from the centre past the fill | -79 230 | 465 | -710 | -4 243 | 10 523 | -51 117 | -62 964 | 46 | -370 | 195 | -78 860 | 113 | -612 | 343 | -43 807 |
| arm only the burst side (the side of the last wick) | -7 167 | 196 | 2 950 | -584 | 4 035 | 5 395 | -6 451 | 0 | 0 | 445 | -7 167 | 38 | 142 | 805 | -9 769 |
| arm only while the coin moves (60-s range >= 30 sigma) | -11 038 | 57 | 1 132 | -2 402 | 1 787 | 2 594 | -9 252 | 24 | 114 | 532 | -11 152 | 22 | 266 | 607 | -10 543 |
| arm only while the coin moves (60-s range >= 60 sigma) | -13 639 | 11 | 143 | -3 390 | 415 | 1 615 | -10 231 | 1 | 344 | 561 | -13 983 | 1 | 352 | 607 | -14 732 |
| burst side only and moving (>= 30 sigma) | -11 971 | 42 | 843 | -2 690 | 1 012 | 1 883 | -9 963 | 9 | 41 | 550 | -12 012 | 9 | -69 | 697 | -14 627 |
| Kalman gain 0.02 / sigma window 600 s | -9 831 | 155 | 2 255 | -1 278 | 3 412 | 5 873 | -5 973 | 29 | 204 | 542 | -10 035 | 30 | 489 | 642 | -9 840 |
| Kalman gain 0.02 / sigma window 1800 s | -4 831 | 176 | 2 761 | -772 | 3 261 | 7 890 | -3 956 | 22 | 860 | 541 | -5 691 | 23 | 648 | 602 | -3 622 |
| Kalman gain 0.02 / sigma window 3600 s | -3 559 | 173 | 2 696 | -838 | 3 386 | 8 938 | -2 909 | 26 | 508 | 545 | -4 067 | 25 | 614 | 599 | -4 612 |
| Kalman gain 0.05 / sigma window 600 s | -3 149 | 254 | 3 182 | -351 | 7 509 | 11 152 | -694 | 105 | -249 | 490 | -2 900 | 90 | 289 | 577 | -3 659 |
| Kalman gain 0.05 / sigma window 3600 s | 1 575 | 280 | 3 633 | 99 | 7 911 | 13 385 | 1 538 | 111 | 175 | 466 | 1 400 | 99 | 207 | 521 | -184 |
| Kalman gain 0.1 / sigma window 600 s | 51 | 331 | 3 221 | -312 | 14 100 | 13 996 | 2 150 | 16 | -313 | 652 | 365 | 17 | -197 | 699 | -3 031 |
| Kalman gain 0.1 / sigma window 1800 s | 3 332 | 347 | 3 688 | 155 | 14 258 | 15 855 | 4 009 | 15 | -224 | 646 | 3 556 | 18 | -445 | 658 | 2 910 |
| Kalman gain 0.1 / sigma window 3600 s | 4 864 | 359 | 4 046 | 513 | 14 939 | 17 096 | 5 250 | 23 | -96 | 628 | 4 961 | 23 | 6 | 669 | -1 630 |
| Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | -2 865 | 273 | 2 942 | -591 | 40 052 | 12 924 | 1 078 | 12 | -39 | 713 | -2 826 | 13 | -442 | 720 | -5 016 |
| Kalman gain 0.02 / sigma window 1800 s, ladder in its own sigma | 1 087 | 282 | 3 717 | 184 | 9 882 | 12 653 | 807 | 102 | -214 | 505 | 1 301 | 91 | -294 | 550 | -2 315 |
| Kalman gain 0.02 / sigma window 3600 s, ladder in its own sigma | -1 922 | 236 | 3 386 | -147 | 5 420 | 9 237 | -2 610 | 55 | 743 | 520 | -2 665 | 55 | 285 | 579 | -3 902 |
| Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma | 489 | 288 | 3 353 | -180 | 27 370 | 15 600 | 3 754 | 27 | 173 | 675 | 316 | 24 | 298 | 703 | -4 748 |
| Kalman gain 0.05 / sigma window 3600 s, ladder in its own sigma | -2 254 | 233 | 2 966 | -567 | 3 971 | 9 685 | -2 161 | 46 | -254 | 526 | -2 000 | 47 | -162 | 592 | -2 081 |
| Kalman gain 0.1 / sigma window 600 s, ladder in its own sigma | 136 | 293 | 2 894 | -639 | 24 182 | 15 165 | 3 319 | 32 | 116 | 665 | 20 | 27 | 280 | 702 | -3 934 |
| Kalman gain 0.1 / sigma window 1800 s, ladder in its own sigma | -513 | 281 | 3 619 | 85 | 7 006 | 11 829 | -17 | 159 | -113 | 406 | -400 | 147 | 44 | 465 | 461 |
| Kalman gain 0.1 / sigma window 3600 s, ladder in its own sigma | -2 598 | 253 | 3 488 | -45 | 3 639 | 8 697 | -3 150 | 45 | 178 | 531 | -2 776 | 46 | 502 | 608 | -3 503 |
| arm only while the 60-s range >= 0.5 x the distance of rung 1 | -6 498 | 140 | 2 001 | -1 532 | 6 042 | 6 401 | -5 446 | 51 | 74 | 385 | -6 572 | 65 | 270 | 452 | -6 705 |
| arm only while the 60-s range >= 1 x the distance of rung 1 | -9 239 | 84 | 1 339 | -2 194 | 4 970 | 4 364 | -7 483 | 57 | 118 | 473 | -9 357 | 57 | 252 | 544 | -10 102 |
| arm only while the 60-s range >= 3 x the coin's rest 60-s range | -8 124 | 122 | 1 994 | -1 539 | 4 677 | 4 972 | -6 874 | 43 | 159 | 416 | -8 283 | 57 | 229 | 483 | -9 258 |
| arm only while the 60-s range >= 6 x the coin's rest 60-s range | -9 732 | 73 | 1 260 | -2 273 | 2 758 | 3 373 | -8 473 | 47 | 171 | 484 | -9 903 | 49 | 323 | 565 | -10 197 |
| burst side only and the 60-s range >= 1 x the distance of rung 1 | -12 442 | 62 | 990 | -2 543 | 2 706 | 1 666 | -10 180 | 19 | 43 | 532 | -12 484 | 17 | 269 | 814 | -15 754 |
| burst side only and the 60-s range >= 3 x the coin's rest 60-s range | -11 726 | 93 | 1 613 | -1 920 | 2 548 | 1 951 | -9 895 | 11 | 81 | 514 | -11 807 | 19 | 167 | 803 | -13 286 |
| re-arm cool-down: a rung stays off 60 s after a break exit | -14 | 272 | 3 533 | 0 | 7 459 | 11 902 | 55 | 9 | 86 | 29 | -100 | 20 | 60 | 47 | 661 |
| re-arm cool-down: a rung stays off 300 s after a break exit | -257 | 269 | 3 503 | -30 | 7 322 | 11 552 | -294 | 3 | 106 | 78 | -363 | 18 | 405 | 111 | -311 |
| re-arm cool-down: a rung stays off until the price is back at the centre | -290 | 272 | 3 533 | 0 | 7 465 | 11 832 | -14 | 5 | 169 | 25 | -459 | 11 | 160 | 41 | 721 |
| side stop at 1.25 x the depth of the deepest rung (from the centre) | -98 912 | 633 | -3 103 | -6 636 | 11 088 | -59 928 | -71 774 | 16 | 72 | 126 | -98 984 | 95 | -99 | 320 | -58 727 |
| side stop at 1.5 x the depth of the deepest rung (from the centre) | -66 334 | 470 | -623 | -4 157 | 9 575 | -37 155 | -49 001 | 14 | 33 | 89 | -66 367 | 77 | -266 | 299 | -42 825 |
| side stop at 1.5 x the deepest rung + the rung stays off until the price is back at the centre | -29 830 | 270 | 3 440 | -93 | 8 245 | -13 630 | -25 477 | 72 | -2 871 | 45 | -26 960 | 83 | -1 335 | 324 | -20 954 |
| exit at 10 s if not back + the rung stays off until the price is back at the centre | -8 303 | 278 | 2 222 | -1 311 | 8 116 | 6 814 | -5 033 | 376 | -5 259 | 158 | -3 044 | 261 | -2 916 | 558 | -3 918 |
| exit at 30 s if not back + the rung stays off until the price is back at the centre | -3 932 | 280 | 3 167 | -366 | 8 167 | 9 960 | -1 886 | 373 | -5 050 | 147 | 1 118 | 272 | -4 335 | 479 | 31 |
| size A x2 | 1 520 | 272 | 3 685 | 152 | 7 501 | 12 846 | 1 000 | 53 | 1 520 | 0 | 0 | 53 | 1 520 | 0 | 0 |
| size B x0.5 | 0 | 272 | 3 533 | 0 | 7 501 | 11 846 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| size B x0 | 0 | 272 | 3 533 | 0 | 7 501 | 11 846 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| first fill of an episode only | -15 625 | 11 | 104 | -3 429 | 459 | 1 023 | -10 824 | 0 | 0 | 496 | -15 625 | 0 | 0 | 496 | -15 625 |
| base (600-s time-out) + the side stands aside after a break exit | -2 151 | 243 | 3 120 | -413 | 6 383 | 10 155 | -1 691 | 0 | 0 | 173 | -2 151 | 35 | 46 | 280 | -1 595 |
| exit at 1 s if not back + the side stands aside after a break exit | -13 448 | 168 | 719 | -2 814 | 4 061 | 2 835 | -9 011 | 180 | -1 290 | 361 | -12 158 | 132 | -1 272 | 781 | -9 621 |
| exit at 3 s if not back + the side stands aside after a break exit | -12 766 | 172 | 1 075 | -2 458 | 4 216 | 3 565 | -8 281 | 193 | -1 270 | 346 | -11 496 | 142 | -435 | 770 | -10 268 |
| exit at 10 s if not back + the side stands aside after a break exit | -11 319 | 186 | 1 462 | -2 071 | 4 526 | 4 524 | -7 323 | 221 | -940 | 313 | -10 379 | 163 | -407 | 727 | -7 185 |
| exit at 30 s if not back + the side stands aside after a break exit | -8 093 | 195 | 2 204 | -1 329 | 5 019 | 7 302 | -4 545 | 245 | -567 | 275 | -7 526 | 185 | -493 | 648 | -4 793 |
| exit at the coin's own p50 return time + the side stands aside after a break exit | -13 296 | 168 | 765 | -2 768 | 4 126 | 3 022 | -8 824 | 180 | -988 | 361 | -12 308 | 142 | -256 | 688 | -9 388 |
| exit at the coin's own p90 return time + the side stands aside after a break exit | -11 803 | 183 | 1 412 | -2 121 | 4 597 | 4 535 | -7 311 | 220 | -820 | 313 | -10 982 | 179 | -450 | 631 | -7 516 |
| price stop 1 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | -12 484 | 203 | 1 409 | -2 124 | 5 472 | 3 499 | -8 348 | 83 | -570 | 290 | -11 915 | 116 | -358 | 571 | -13 080 |
| price stop 2 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | -9 228 | 224 | 2 241 | -1 292 | 5 952 | 5 769 | -6 077 | 57 | -369 | 223 | -8 859 | 95 | -788 | 475 | -11 740 |
| no re-arm of a rung within the window (one fill per rung and window) | -5 502 | 197 | 2 442 | -1 091 | 4 735 | 8 359 | -3 487 | 0 | 0 | 310 | -5 502 | 66 | -30 | 437 | -4 062 |
| one fill per side and window | -13 815 | 52 | 457 | -3 076 | 2 633 | 3 022 | -8 825 | 0 | 0 | 466 | -13 815 | 37 | -109 | 652 | -14 065 |
| size grows with depth 1:2:3:4:5 (same notional for a full ladder) | -3 446 | 272 | 3 315 | -218 | 7 501 | 8 641 | -3 206 | 561 | -3 446 | 0 | 0 | 500 | -2 479 | 101 | -2 769 |
| size grows with depth 1:4:9:16:25 (same notional for a full ladder) | -5 529 | 272 | 3 103 | -430 | 7 501 | 6 967 | -4 879 | 561 | -5 529 | 0 | 0 | 472 | -3 347 | 155 | -2 992 |
| return reaction threshold fitted per coin (retrace 10 / 25 / 50 % for the virtual limits; 8 options) |  |  |  |  |  |  |  |  |  |  |  | 123 | -568 | 196 | -2 116 |
| Kalman gain and sigma window fitted per coin (9 settings x 4 variants = 36 options) |  |  |  |  |  |  |  |  |  |  |  | 38 | -186 | 696 | 119 |
| Kalman gain and sigma window fitted per coin, the ladder in each setting's own sigma (9 settings x 4 variants = 36 options) |  |  |  |  |  |  |  |  |  |  |  | 57 | 544 | 636 | -1 975 |

## 1c. Exits within 10 s of the fill and the held part, per row (frozen; item 4)

| lever | frozen $ | exit_le10s_fills | exit_le10s_usd | held_gt10s_fills | held_gt10s_usd | held_eps_up | held_eps_down |
|---|---|---|---|---|---|---|---|
| base | 16 766 | 1 879 | 13 145 | 6 654 | 3 621 | 351 | 184 |
| exit to the centre | 13 082 | 396 | 4 403 | 7 283 | 8 679 | 372 | 188 |
| exit half way | 18 220 | 3 261 | 20 019 | 5 876 | -1 799 | 341 | 180 |
| exit fixed 50 bps | 17 839 | 10 012 | 29 524 | 4 405 | -11 685 | 250 | 199 |
| exit fixed 100 bps | 19 070 | 5 145 | 27 329 | 5 535 | -8 259 | 311 | 193 |
| exit fixed 200 bps | 18 665 | 1 907 | 19 387 | 6 572 | -722 | 365 | 183 |
| time-out 30 s | 12 809 | 2 219 | 15 301 | 9 411 | -2 492 | 313 | 219 |
| time-out 120 s | 16 924 | 2 033 | 14 100 | 7 654 | 2 823 | 353 | 181 |
| exit target on the live centre | 17 385 | 2 356 | 15 357 | 7 066 | 2 029 | 365 | 165 |
| hard stop 4 sigma | -465 697 | 61 488 | -485 535 | 7 037 | 19 839 | 399 | 123 |
| hard stop 8 sigma | -344 030 | 33 981 | -359 649 | 7 772 | 15 619 | 367 | 164 |
| hard stop 16 sigma | -218 272 | 16 599 | -229 135 | 7 755 | 10 863 | 367 | 167 |
| far side off in a run | 11 571 | 1 627 | 10 492 | 4 775 | 1 079 | 307 | 162 |
| ladder x0.75 | 22 332 | 3 528 | 20 476 | 12 087 | 1 856 | 397 | 233 |
| ladder x1.25 | 13 464 | 1 191 | 9 677 | 4 167 | 3 787 | 305 | 151 |
| ladder x1.5 | 10 464 | 741 | 6 214 | 2 794 | 4 249 | 255 | 121 |
| deepest 3 rungs only | 6 544 | 357 | 4 002 | 1 167 | 2 542 | 173 | 91 |
| shallowest 3 rungs only | 12 931 | 1 721 | 11 093 | 6 121 | 1 838 | 344 | 190 |
| cancel-and-exit 50 ms | -61 846 | 20 145 | -72 139 | 5 649 | 10 293 | 365 | 158 |
| cancel-and-exit 200 ms | -10 052 | 11 366 | -21 710 | 5 526 | 11 658 | 372 | 146 |
| cancel-and-exit 1000 ms | 7 854 | 7 083 | -3 575 | 5 332 | 11 429 | 373 | 143 |
| reaction: turn 10 % | 17 038 | 1 861 | 13 141 | 6 692 | 3 896 | 360 | 177 |
| reaction: turn 50 % | 16 069 | 1 970 | 12 898 | 6 330 | 3 172 | 337 | 192 |
| reaction: volume repeat | 15 661 | 1 542 | 11 814 | 5 711 | 3 847 | 338 | 170 |
| reaction: tape decay | 15 641 | 1 725 | 12 419 | 6 634 | 3 222 | 352 | 185 |
| latency 2 ms | 20 349 | 2 320 | 17 489 | 6 642 | 2 860 | 351 | 184 |
| exit at 1 s if not back | -3 269 | 23 512 | -3 260 | 24 | -9 | 2 | 8 |
| exit at 3 s if not back | 1 477 | 18 746 | 1 474 | 37 | 3 | 8 | 9 |
| exit at 10 s if not back | 6 858 | 2 394 | 16 708 | 12 135 | -9 850 | 275 | 260 |
| exit at 30 s if not back | 12 603 | 2 223 | 15 302 | 9 567 | -2 699 | 313 | 222 |
| exit at the coin's own p50 return time | -1 094 | 20 773 | -1 113 | 54 | 19 | 8 | 10 |
| exit at the coin's own p90 return time | 6 633 | 8 154 | 10 293 | 6 369 | -3 661 | 186 | 156 |
| price stop 1 x the fill's own distance from the centre past the fill | -149 411 | 11 805 | -156 238 | 7 745 | 6 827 | 349 | 185 |
| price stop 2 x the fill's own distance from the centre past the fill | -62 464 | 5 231 | -63 610 | 7 293 | 1 145 | 347 | 188 |
| arm only the burst side (the side of the last wick) | 9 599 | 1 045 | 6 903 | 3 649 | 2 696 | 291 | 139 |
| arm only while the coin moves (60-s range >= 30 sigma) | 5 727 | 420 | 2 604 | 1 966 | 3 124 | 213 | 112 |
| arm only while the coin moves (60-s range >= 60 sigma) | 3 127 | 261 | 1 247 | 479 | 1 881 | 77 | 37 |
| burst side only and moving (>= 30 sigma) | 4 795 | 249 | 1 761 | 1 123 | 3 034 | 169 | 70 |
| Kalman gain 0.02 / sigma window 600 s | 6 935 | 846 | 5 974 | 3 070 | 961 | 261 | 142 |
| Kalman gain 0.02 / sigma window 1800 s | 11 935 | 758 | 6 348 | 3 182 | 5 587 | 276 | 126 |
| Kalman gain 0.02 / sigma window 3600 s | 13 207 | 683 | 6 569 | 3 394 | 6 637 | 288 | 122 |
| Kalman gain 0.05 / sigma window 600 s | 13 617 | 1 969 | 12 566 | 6 303 | 1 050 | 346 | 196 |
| Kalman gain 0.05 / sigma window 3600 s | 18 341 | 1 925 | 14 857 | 7 145 | 3 483 | 353 | 180 |
| Kalman gain 0.1 / sigma window 600 s | 16 817 | 3 905 | 19 814 | 11 193 | -2 996 | 394 | 248 |
| Kalman gain 0.1 / sigma window 1800 s | 20 098 | 4 012 | 22 226 | 11 724 | -2 128 | 387 | 256 |
| Kalman gain 0.1 / sigma window 3600 s | 21 630 | 4 275 | 25 797 | 12 433 | -4 167 | 387 | 244 |
| Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 13 901 | 8 599 | 25 231 | 32 660 | -11 330 | 422 | 291 |
| Kalman gain 0.02 / sigma window 1800 s, ladder in its own sigma | 17 853 | 2 007 | 12 625 | 8 961 | 5 228 | 379 | 192 |
| Kalman gain 0.02 / sigma window 3600 s, ladder in its own sigma | 14 843 | 1 147 | 9 909 | 5 190 | 4 934 | 295 | 157 |
| Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma | 17 255 | 6 941 | 24 891 | 21 505 | -7 636 | 405 | 280 |
| Kalman gain 0.05 / sigma window 3600 s, ladder in its own sigma | 14 512 | 1 035 | 10 648 | 3 857 | 3 864 | 280 | 135 |
| Kalman gain 0.1 / sigma window 600 s, ladder in its own sigma | 16 902 | 6 909 | 25 316 | 18 327 | -8 414 | 393 | 279 |
| Kalman gain 0.1 / sigma window 1800 s, ladder in its own sigma | 16 253 | 2 001 | 14 029 | 5 989 | 2 224 | 331 | 183 |
| Kalman gain 0.1 / sigma window 3600 s, ladder in its own sigma | 14 168 | 1 056 | 11 424 | 3 519 | 2 744 | 276 | 140 |
| arm only while the 60-s range >= 0.5 x the distance of rung 1 | 10 268 | 1 139 | 6 724 | 5 746 | 3 545 | 319 | 181 |
| arm only while the 60-s range >= 1 x the distance of rung 1 | 7 527 | 818 | 4 866 | 4 889 | 2 661 | 294 | 166 |
| arm only while the 60-s range >= 3 x the coin's rest 60-s range | 8 642 | 821 | 5 395 | 4 667 | 3 248 | 310 | 179 |
| arm only while the 60-s range >= 6 x the coin's rest 60-s range | 7 034 | 537 | 3 585 | 2 937 | 3 449 | 281 | 143 |
| burst side only and the 60-s range >= 1 x the distance of rung 1 | 4 324 | 470 | 3 059 | 2 685 | 1 265 | 236 | 123 |
| burst side only and the 60-s range >= 3 x the coin's rest 60-s range | 5 040 | 481 | 3 247 | 2 580 | 1 794 | 252 | 134 |
| re-arm cool-down: a rung stays off 60 s after a break exit | 16 752 | 1 873 | 13 095 | 6 612 | 3 657 | 352 | 183 |
| re-arm cool-down: a rung stays off 300 s after a break exit | 16 509 | 1 848 | 12 958 | 6 491 | 3 551 | 352 | 183 |
| re-arm cool-down: a rung stays off until the price is back at the centre | 16 476 | 1 878 | 13 129 | 6 609 | 3 347 | 352 | 183 |
| side stop at 1.25 x the depth of the deepest rung (from the centre) | -82 146 | 6 696 | -84 206 | 7 018 | 2 060 | 350 | 185 |
| side stop at 1.5 x the depth of the deepest rung (from the centre) | -49 568 | 4 557 | -50 855 | 6 935 | 1 287 | 344 | 191 |
| side stop at 1.5 x the deepest rung + the rung stays off until the price is back at the centre | -13 064 | 3 018 | -15 348 | 6 477 | 2 284 | 346 | 185 |
| exit at 10 s if not back + the rung stays off until the price is back at the centre | 8 463 | 1 959 | 13 666 | 7 203 | -5 203 | 280 | 255 |
| exit at 30 s if not back + the rung stays off until the price is back at the centre | 12 834 | 2 002 | 13 821 | 7 251 | -987 | 314 | 221 |
| size A x2 | 18 286 | 1 879 | 14 655 | 6 654 | 3 630 | 351 | 184 |
| size B x0.5 | 16 766 | 1 879 | 13 145 | 6 654 | 3 621 | 351 | 184 |
| size B x0 | 16 766 | 1 879 | 13 145 | 6 654 | 3 621 | 351 | 184 |
| first fill of an episode only | 1 141 | 116 | 748 | 447 | 393 | 297 | 150 |
| base (600-s time-out) + the side stands aside after a break exit | 14 615 | 1 696 | 11 861 | 5 654 | 2 754 | 352 | 183 |
| exit at 1 s if not back + the side stands aside after a break exit | 3 318 | 4 508 | 3 317 | 2 | 1 | 2 | 0 |
| exit at 3 s if not back + the side stands aside after a break exit | 3 999 | 4 691 | 3 992 | 8 | 8 | 6 | 1 |
| exit at 10 s if not back + the side stands aside after a break exit | 5 447 | 1 197 | 8 797 | 3 910 | -3 350 | 283 | 252 |
| exit at 30 s if not back + the side stands aside after a break exit | 8 673 | 1 341 | 9 521 | 4 358 | -848 | 314 | 221 |
| exit at the coin's own p50 return time + the side stands aside after a break exit | 3 470 | 4 560 | 3 444 | 21 | 26 | 8 | 1 |
| exit at the coin's own p90 return time + the side stands aside after a break exit | 4 963 | 2 901 | 6 499 | 2 274 | -1 536 | 178 | 147 |
| price stop 1 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 4 282 | 2 111 | -357 | 3 985 | 4 639 | 329 | 199 |
| price stop 2 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 7 538 | 1 718 | 5 343 | 4 960 | 2 196 | 338 | 196 |
| no re-arm of a rung within the window (one fill per rung and window) | 11 264 | 994 | 7 578 | 4 343 | 3 686 | 339 | 178 |
| one fill per side and window | 2 951 | 568 | 3 164 | 2 272 | -213 | 306 | 206 |
| size grows with depth 1:2:3:4:5 (same notional for a full ladder) | 13 320 | 1 879 | 9 030 | 6 654 | 4 290 | 363 | 172 |
| size grows with depth 1:4:9:16:25 (same notional for a full ladder) | 11 237 | 1 879 | 6 862 | 6 654 | 4 375 | 375 | 160 |
| return reaction threshold fitted per coin (retrace 10 / 25 / 50 % for the virtual limits; 8 options) |  |  |  |  |  |  |  |
| Kalman gain and sigma window fitted per coin (9 settings x 4 variants = 36 options) |  |  |  |  |  |  |  |
| Kalman gain and sigma window fitted per coin, the ladder in each setting's own sigma (9 settings x 4 variants = 36 options) |  |  |  |  |  |  |  |

Latency 2 ms (item 2): re-chosen +8,045 $ = +46 $ on 162 episodes with the same number of fills + +7,999 $ on 222 episodes whose fill set changed; FROZEN +3,583 $ = -408 $ on 177 + +3,991 $ on 129. The owner's latency is 4 ms: this row is not a lever to combine.

## 2. The base fills by the distance to the nearest catalogue wick extreme and by the time since the coin's last wick (item 3)

| part | fills | usd | timeouts_below_zero_usd | losing_fills | coins | coins_up | coins_down | episodes | episodes_up | episodes_down |
|---|---|---|---|---|---|---|---|---|---|---|
| within 2 s of a wick extreme | 272 | 3 533 | -249 | 15 | 38 | 36 | 2 | 71 | 69 | 2 |
| 2-60 s | 222 | 1 083 | -947 | 46 | 37 | 28 | 9 | 67 | 50 | 17 |
| 1-10 min | 538 | 304 | -3 803 | 112 | 50 | 30 | 20 | 109 | 67 | 42 |
| farther than 10 min | 7501 | 11 846 | -30 660 | 1908 | 96 | 69 | 27 | 539 | 396 | 143 |
| no catalogue wick of the coin | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |


| part | fills | usd | timeouts_below_zero_usd | losing_fills | coins | coins_up | coins_down | episodes | episodes_up | episodes_down |
|---|---|---|---|---|---|---|---|---|---|---|
| since the last wick <= 1 h | 797 | 4 749 | -2 895 | 149 | 69 | 54 | 15 | 170 | 134 | 36 |
| since the last wick 1-6 h | 2720 | 5 094 | -9 560 | 628 | 93 | 66 | 27 | 389 | 290 | 99 |
| since the last wick 6-24 h | 5013 | 6 925 | -23 197 | 1303 | 81 | 57 | 24 | 385 | 275 | 110 |
| since the last wick > 24 h | 3 | -2 | -6 | 1 | 2 | 1 | 1 | 2 | 1 | 1 |

The arming wick itself is never traded (a wick is known at the close of its candle, the arming starts then): see the selector table for the bursts in armed time and those with a fill.

## 3. The 600-s hold (item 4): the exit within 10 s of the fill and what is held longer (base)

| part | fills | usd | episodes | coins |
|---|---|---|---|---|
| exit within 10 s of the fill (not a time-out) | 1879 | 13 145 | 289 | 68 |
| maker / arming exit after 10 s (slow return) | 3527 | 31 339 | 395 | 85 |
| time-out above zero | 1064 | 7 940 | 306 | 85 |
| time-out below zero (the tails) | 2063 | -35 658 | 381 | 88 |

Within 10 s (not a time-out): 1879 fills +13,145 $; held longer = slow wins + time-outs above zero + time-outs below zero = +31,339 +7,940 -35,658 = +3,621 $; the held part per episode: 351 episodes up (+17,600 $) / 184 down (-13,979 $); per coin 66 up / 32 down; the fast part per episode 289 up / 0 down, per coin 68 / 0.

## 4. The coin's own p50 / p90 return time (item 6)

Armed windows with a fit: 32272; with a rule (a time below 600 s): 11689; the p50 is at the 1-s floor on 5832 windows (quartiles of the p50 over the windows with a rule 1.0 / 1.0 / 2.8 s); the p90 quartiles 7.2 / 11.9 / 17.0 s; at 600 s (no rule): p50 0, p90 0 windows. The windows with a base fill only: 2174 windows, 2174 with a rule, p50 at the 1-s floor on 1148 (quartiles 1.0 / 1.0 / 2.8 s), p90 quartiles 7.1 / 10.7 / 15.7 s. The time is from the EXTREME to HALF back (`half_s`), the clock of the rule runs from the FILL to the FULL target (the centre for the f = 1 variants): a different quantity on a different clock.

## 5. The stops of the first run against the coin's own ladder (item 5)

Windows with a fill: 2174; median rung depths in sigma [17.0, 25.9, 37.2, 50.9, 67.1].
- hard stop 4 sigma past the fill: the rung-1 stop (rung-1 depth + 4) is shallower than rung 5 on 2174 of 2174 windows, shallower than rung 2 on 1891.
- hard stop 8 sigma past the fill: the rung-1 stop (rung-1 depth + 8) is shallower than rung 5 on 2174 of 2174 windows, shallower than rung 2 on 1186.
- hard stop 16 sigma past the fill: the rung-1 stop (rung-1 depth + 16) is shallower than rung 5 on 2160 of 2174 windows, shallower than rung 2 on 249.
- price stop 1 x the fill's OWN distance from the centre past the fill (the stop sits at 2 x the fill's depth): for rung 1 shallower than rung 5 on 2132 of 2174 windows, for rung 2 on 1807; shallower than rung 3 for rung 1 on 1325.
- price stop 2 x the fill's OWN distance from the centre past the fill (the stop sits at 3 x the fill's depth): for rung 1 shallower than rung 5 on 1710 of 2174 windows, for rung 2 on 751; shallower than rung 3 for rung 1 on 449.

No stop past the deepest rung was tried in the first run; the rows `side stop at 1.25 / 1.5 x the depth of the deepest rung` of the item-9 run are the first.

## 6. The clock rules per coin and per episode, FROZEN column (item 8)

| rule | coins_better | coins_better_usd | coins_worse | coins_worse_usd | episodes_better | episodes_worse | on_base_up_episodes_usd | on_base_down_episodes_usd | coins_ge4_changed | kept_better_in_both_halves | kept_worse_in_both_halves |
|---|---|---|---|---|---|---|---|---|---|---|---|
| exit at 1 s if not back | 20 | 1 322 | 78 | -21 357 | 149 | 393 | -26 866 | 6 831 | 54 | 1 | 32 |
| exit at 3 s if not back | 25 | 1 489 | 73 | -16 779 | 159 | 381 | -22 680 | 7 391 | 54 | 1 | 26 |
| exit at 10 s if not back | 30 | 2 772 | 68 | -12 680 | 181 | 353 | -17 663 | 7 755 | 54 | 5 | 21 |
| exit at 30 s if not back | 41 | 4 731 | 57 | -8 895 | 198 | 322 | -12 405 | 8 241 | 53 | 5 | 17 |
| exit at the coin's own p50 return time | 23 | 1 451 | 75 | -19 311 | 155 | 387 | -25 076 | 7 217 | 54 | 1 | 32 |
| exit at the coin's own p90 return time | 29 | 2 654 | 69 | -12 787 | 174 | 359 | -18 079 | 7 946 | 54 | 4 | 25 |

The same on the re-chosen column:

| rule | coins_better | coins_better_usd | coins_worse | coins_worse_usd | episodes_better | episodes_worse | on_base_up_episodes_usd | on_base_down_episodes_usd | coins_ge4_changed | kept_better_in_both_halves | kept_worse_in_both_halves |
|---|---|---|---|---|---|---|---|---|---|---|---|
| exit at 1 s if not back | 28 | 2 372 | 84 | -22 760 | 237 | 502 | -27 487 | 7 099 | 68 | 6 | 46 |
| exit at 3 s if not back | 32 | 2 274 | 84 | -19 051 | 260 | 481 | -24 595 | 7 818 | 67 | 6 | 35 |
| exit at 10 s if not back | 39 | 4 435 | 74 | -15 449 | 298 | 456 | -19 748 | 8 735 | 68 | 8 | 31 |
| exit at 30 s if not back | 53 | 5 876 | 60 | -9 662 | 310 | 383 | -15 363 | 11 577 | 66 | 12 | 20 |
| exit at the coin's own p50 return time | 27 | 2 237 | 75 | -21 327 | 222 | 479 | -26 380 | 7 291 | 64 | 4 | 38 |
| exit at the coin's own p90 return time | 38 | 3 176 | 64 | -14 005 | 276 | 420 | -20 714 | 9 886 | 64 | 5 | 24 |

The last two columns: of the coins with at least 4 changed episodes, those whose earlier half and later half (of their changed episodes in time order) are both better / both worse than the base.

## 7. Exit rules: the same fill matched (window, side, rung, entry), FROZEN column (item 7)

| rule | same_fills | same_fills_change_usd | base_only_fills | base_only_usd | rule_only_fills | rule_only_usd | check |
|---|---|---|---|---|---|---|---|
| exit to the centre | 7619 | -421 | 914 | 3 095 | 60 | -168 | 0 |
| exit half way | 8471 | 709 | 62 | 74 | 666 | 818 | 0 |
| exit fixed 50 bps | 7755 | -6 779 | 778 | 1 104 | 6662 | 8 957 | -0 |
| exit fixed 100 bps | 7822 | -4 079 | 711 | 1 436 | 2858 | 7 818 | 0 |
| exit fixed 200 bps | 7584 | -1 585 | 949 | 1 298 | 895 | 4 782 | -0 |
| time-out 30 s | 8419 | -4 937 | 114 | -860 | 3211 | 120 | -0 |
| time-out 120 s | 8484 | -983 | 49 | -485 | 1203 | 655 | 0 |
| exit target on the live centre | 8507 | -412 | 26 | -45 | 915 | 986 | 0 |
| hard stop 4 sigma | 8421 | -12 353 | 112 | -78 | 60104 | -470 188 | -0 |
| hard stop 8 sigma | 8444 | -11 487 | 89 | -395 | 33309 | -349 704 | 0 |
| hard stop 16 sigma | 8454 | -7 978 | 79 | -606 | 15900 | -227 666 | 0 |
| cancel-and-exit 50 ms | 8515 | -8 206 | 18 | 15 | 17279 | -70 391 | 0 |
| cancel-and-exit 200 ms | 8513 | -8 034 | 20 | 7 | 8379 | -18 778 | 0 |
| cancel-and-exit 1000 ms | 8506 | -7 968 | 27 | -41 | 3909 | -985 | 0 |
| exit at 1 s if not back | 8528 | -12 113 | 5 | -31 | 15008 | -7 953 | 0 |
| exit at 3 s if not back | 8530 | -11 271 | 3 | -271 | 10253 | -4 290 | 0 |
| exit at 10 s if not back | 8526 | -8 517 | 7 | -228 | 6003 | -1 618 | 0 |
| exit at 30 s if not back | 8518 | -4 293 | 15 | -100 | 3272 | 30 | 0 |
| exit at the coin's own p50 return time | 8529 | -11 918 | 4 | -269 | 12298 | -6 211 | 0 |
| exit at the coin's own p90 return time | 8526 | -9 219 | 7 | -261 | 5997 | -1 175 | 0 |
| price stop 1 x the fill's own distance from the centre past the fill | 8490 | -7 184 | 43 | -395 | 11060 | -159 388 | 0 |
| price stop 2 x the fill's own distance from the centre past the fill | 8490 | -5 803 | 43 | 42 | 4034 | -73 385 | 0 |
| re-arm cool-down: a rung stays off 60 s after a break exit | 8456 | 0 | 77 | 96 | 29 | 82 | 0 |
| re-arm cool-down: a rung stays off 300 s after a break exit | 8311 | 0 | 222 | 276 | 28 | 19 | 0 |
| re-arm cool-down: a rung stays off until the price is back at the centre | 8478 | 0 | 55 | 271 | 9 | -19 | 0 |
| side stop at 1.25 x the depth of the deepest rung (from the centre) | 8499 | -4 774 | 34 | 91 | 5215 | -94 047 | 0 |
| side stop at 1.5 x the depth of the deepest rung (from the centre) | 8506 | -3 534 | 27 | 129 | 2986 | -62 671 | 0 |
| side stop at 1.5 x the deepest rung + the rung stays off until the price is back at the centre | 8450 | -3 606 | 83 | 240 | 1045 | -25 983 | 0 |
| exit at 10 s if not back + the rung stays off until the price is back at the centre | 8363 | -7 637 | 170 | 721 | 799 | 55 | 0 |
| exit at 30 s if not back + the rung stays off until the price is back at the centre | 8469 | -3 868 | 64 | 352 | 784 | 288 | 0 |
| base (600-s time-out) + the side stands aside after a break exit | 7350 | 0 | 1183 | 2 151 | 0 | 0 | 0 |
| exit at 1 s if not back + the side stands aside after a break exit | 4441 | -3 595 | 4092 | 9 726 | 69 | -126 | 0 |
| exit at 3 s if not back + the side stands aside after a break exit | 4649 | -3 411 | 3884 | 9 353 | 50 | -2 | 0 |
| exit at 10 s if not back + the side stands aside after a break exit | 5095 | -3 792 | 3438 | 7 531 | 12 | 5 | 0 |
| exit at 30 s if not back + the side stands aside after a break exit | 5691 | -2 131 | 2842 | 6 097 | 8 | 135 | -0 |
| exit at the coin's own p50 return time + the side stands aside after a break exit | 4530 | -3 646 | 4003 | 9 564 | 51 | -86 | 0 |
| exit at the coin's own p90 return time + the side stands aside after a break exit | 5155 | -4 344 | 3378 | 7 455 | 20 | -4 | 0 |
| price stop 1 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 5831 | -2 887 | 2702 | 7 685 | 265 | -1 912 | 0 |
| price stop 2 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 6562 | -2 746 | 1971 | 5 009 | 116 | -1 473 | 0 |

rule total - base total = the change on the same fills - the base-only $ (lost) + the rule-only $ (`check` = 0). The `break exit` of the 'side stands aside' filter counts every time-out exit, including 1064 time-outs above zero (+7,940 $) of the base; the side stays aside to the end of the armed window (a window is at most 120 min: median 120 min, quartiles 120 / 120), with the fills entered before the break exit kept.
