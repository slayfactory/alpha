# Exit family: which tails each exit rule cuts and which wins it loses (main selector, base = the 600-s time-out, no stop = the old assumption)

Owner: «что значит висели 600 секунд?))) зачем?)» - the 600-s hold without a stop was our assumption, never his. A fill = one limit order that was hit (window, side, rung, entry time); the same fill is matched between the base and the rule. Vessels: win = the fill nets > 0 $; small minus = 0 to -5 $; tail = loses more than 5 $ (500 $ a position, fees in). Sums and counts only. Seen data, nothing registered.


## The base fills by the time from the fill to the exit (how long the wins take)

| fill_to_exit | win n | win usd | small minus n | small minus usd | tail n | tail usd | all n | all usd |
|---|---|---|---|---|---|---|---|---|
| <= 1 s | 1038 | 8 039 | 17 | -15 | 0 | 0 | 1055 | 8 024 |
| 1-3 s | 275 | 1 587 | 0 | 0 | 0 | 0 | 275 | 1 587 |
| 3-10 s | 549 | 3 534 | 0 | 0 | 0 | 0 | 549 | 3 534 |
| 10-30 s | 804 | 6 048 | 0 | 0 | 0 | 0 | 804 | 6 048 |
| 30-120 s | 1287 | 11 128 | 1 | -0 | 0 | 0 | 1288 | 11 128 |
| 120-600 s | 1435 | 14 163 | 0 | 0 | 0 | 0 | 1435 | 14 163 |
| 600 s (the time-out) | 1064 | 7 940 | 716 | -1 639 | 1347 | -34 019 | 3127 | -27 718 |

## Per rule: the tails and the wins of the base under each exit-type rule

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

## exit at 1 s if not back

- total -3,622 $ against the base +16,766 $ (delta -20,388 $); episodes changed 739, episodes with a tail cut 153, episodes with a win lost 220.
- tails of the base 1347 (-34,019 $): the same fill under the rule 713, cut to a small minus or a win 583, still a tail but smaller 104, unchanged 0, worse 26; their $ -18,594 -> -1,734.
- wins of the base 6452 (+52,439 $): the same fill 3167, kept 1926 (cut short 1417), lost (rule nets <= 0) 1241 (-13,551 $); their $ +27,639 -> +4,576.
- fills only in the base 4248 (+8,602 $), only under the rule 18036 (-6,105 $).

Episodes where the rule cuts the most (every one is in the episodes csv): episode | base $ | rule $ | tails cut n / $ | wins lost n / $
- BRUSDT|21 | +964 | +84 | 4 / +101 | 27 / -545
- SIRENUSDT|10 | +757 | +0 | 0 / +0 | 0 / +0
- IRYSUSDT|13 | +511 | -186 | 4 / +447 | 9 / -446
- FHEUSDT|5 | +474 | -143 | 0 / +0 | 6 / -228
- ARIAUSDT|12 | +362 | -254 | 24 / +305 | 64 / -476
- TRADOORUSDT|6 | +577 | +14 | 1 / +16 | 3 / -44
- BULLAUSDT|35 | +0 | -515 | 0 / +0 | 0 / +0
- AKEUSDT|21 | +479 | +0 | 0 / +0 | 0 / +0
- ESPORTSUSDT|12 | +401 | -65 | 3 / +62 | 9 / -157
- ESPORTSUSDT|20 | +291 | -163 | 0 / +0 | 0 / +0

Episodes where the rule loses the most:
- ESPORTSUSDT|9 | -491 | -38 | 13 / +679 | 18 / -153
- AKEUSDT|10 | -387 | -38 | 2 / +120 | 2 / -14
- POWERUSDT|6 | -578 | -253 | 11 / +500 | 3 / -27
- AINUSDT|41 | -316 | +0 | 0 / +0 | 0 / +0
- UAIUSDT|16 | -298 | -1 | 0 / +0 | 0 / +0
- ESPORTSUSDT|23 | -256 | +31 | 0 / +0 | 0 / +0
- ESPORTSUSDT|10 | -266 | +8 | 0 / +0 | 0 / +0
- AGTUSDT|58 | +0 | +241 | 0 / +0 | 0 / +0
- AKEUSDT|23 | -232 | +0 | 0 / +0 | 0 / +0
- LABUSDT|6 | -322 | -91 | 0 / +0 | 8 / -242

## exit at 3 s if not back

- total -11 $ against the base +16,766 $ (delta -16,777 $); episodes changed 741, episodes with a tail cut 172, episodes with a win lost 235.
- tails of the base 1347 (-34,019 $): the same fill under the rule 790, cut to a small minus or a win 603, still a tail but smaller 139, unchanged 0, worse 48; their $ -20,340 -> -2,516.
- wins of the base 6452 (+52,439 $): the same fill 3608, kept 2391 (cut short 1632), lost (rule nets <= 0) 1217 (-14,099 $); their $ +30,680 -> +6,730.
- fills only in the base 3727 (+7,295 $), only under the rule 15799 (-3,846 $).

Episodes where the rule cuts the most (every one is in the episodes csv): episode | base $ | rule $ | tails cut n / $ | wins lost n / $
- BRUSDT|21 | +964 | +177 | 4 / +94 | 27 / -552
- SIRENUSDT|10 | +757 | +25 | 2 / +60 | 4 / -46
- BULLAUSDT|35 | +0 | -616 | 0 / +0 | 0 / +0
- TACUSDT|8 | +403 | -142 | 2 / +37 | 9 / -370
- FHEUSDT|5 | +474 | -24 | 0 / +0 | 2 / -42
- ARIAUSDT|12 | +362 | -102 | 21 / +258 | 52 / -353
- TRADOORUSDT|6 | +577 | +151 | 2 / +214 | 3 / -39
- ESPORTSUSDT|20 | +291 | -135 | 0 / +0 | 2 / -72
- ESPORTSUSDT|12 | +401 | +9 | 3 / +60 | 7 / -131
- KOMAUSDT|13 | +265 | -124 | 1 / +1 | 9 / -262

Episodes where the rule loses the most:
- ESPORTSUSDT|9 | -491 | +0 | 0 / +0 | 0 / +0
- AKEUSDT|10 | -387 | -40 | 1 / +70 | 2 / -14
- POWERUSDT|6 | -578 | -260 | 11 / +470 | 6 / -69
- UAIUSDT|16 | -298 | +0 | 0 / +0 | 0 / +0
- UAIUSDT|32 | -389 | -99 | 6 / +574 | 3 / -128
- AGTUSDT|24 | +0 | +241 | 0 / +0 | 0 / +0
- AINUSDT|41 | -316 | -85 | 10 / +323 | 15 / -109
- EPICUSDT|5 | -237 | -13 | 4 / +206 | 1 / -9
- ARIAUSDT|8 | -392 | -173 | 34 / +1132 | 30 / -448
- BULLAUSDT|13 | -213 | +0 | 0 / +0 | 0 / +0

## exit at 10 s if not back

- total +5,752 $ against the base +16,766 $ (delta -11,013 $); episodes changed 754, episodes with a tail cut 182, episodes with a win lost 239.
- tails of the base 1347 (-34,019 $): the same fill under the rule 944, cut to a small minus or a win 638, still a tail but smaller 227, unchanged 3, worse 76; their $ -24,419 -> -3,920.
- wins of the base 6452 (+52,439 $): the same fill 4120, kept 2907 (cut short 1773), lost (rule nets <= 0) 1213 (-15,255 $); their $ +35,494 -> +10,464.
- fills only in the base 2976 (+6,765 $), only under the rule 13558 (-321 $).

Episodes where the rule cuts the most (every one is in the episodes csv): episode | base $ | rule $ | tails cut n / $ | wins lost n / $
- SIRENUSDT|10 | +757 | -215 | 5 / +122 | 4 / -229
- BRUSDT|21 | +964 | +256 | 3 / +65 | 19 / -565
- TRADOORUSDT|6 | +577 | -76 | 2 / +222 | 38 / -555
- SOLVUSDT|3 | +0 | -520 | 0 / +0 | 0 / +0
- AKEUSDT|21 | +479 | -37 | 0 / +0 | 1 / -20
- PTBUSDT|26 | +216 | -275 | 11 / +296 | 10 / -180
- ESPORTSUSDT|12 | +401 | -81 | 0 / +0 | 26 / -415
- FHEUSDT|5 | +474 | +8 | 0 / +0 | 1 / -24
- AKEUSDT|31 | +177 | -205 | 0 / +0 | 0 / +0
- BULLAUSDT|35 | +0 | -379 | 0 / +0 | 0 / +0

Episodes where the rule loses the most:
- ESPORTSUSDT|9 | -491 | -27 | 11 / +609 | 15 / -203
- ARIAUSDT|8 | -392 | +19 | 30 / +874 | 30 / -571
- UAIUSDT|32 | -389 | +15 | 7 / +732 | 3 / -127
- BULLAUSDT|13 | -213 | +168 | 9 / +475 | 1 / -15
- AKEUSDT|10 | -387 | -38 | 2 / +118 | 2 / -14
- BRUSDT|2 | -161 | +139 | 4 / +89 | 9 / -161
- AKEUSDT|4 | +39 | +310 | 4 / +94 | 2 / -35
- UAIUSDT|16 | -298 | -37 | 4 / +101 | 2 / -47
- AGTUSDT|24 | +0 | +250 | 0 / +0 | 0 / +0
- POWERUSDT|6 | -578 | -332 | 9 / +349 | 3 / -28

## exit at 30 s if not back

- total +12,980 $ against the base +16,766 $ (delta -3,786 $); episodes changed 693, episodes with a tail cut 170, episodes with a win lost 243.
- tails of the base 1347 (-34,019 $): the same fill under the rule 959, cut to a small minus or a win 558, still a tail but smaller 287, unchanged 1, worse 113; their $ -24,118 -> -6,134.
- wins of the base 6452 (+52,439 $): the same fill 4396, kept 3408 (cut short 1670), lost (rule nets <= 0) 988 (-13,680 $); their $ +38,223 -> +16,563.
- fills only in the base 2681 (+3,789 $), only under the rule 8512 (+3,297 $).

Episodes where the rule cuts the most (every one is in the episodes csv): episode | base $ | rule $ | tails cut n / $ | wins lost n / $
- SIRENUSDT|10 | +757 | +85 | 3 / +35 | 17 / -377
- PTBUSDT|26 | +216 | -297 | 8 / +199 | 14 / -194
- FHEUSDT|5 | +474 | -21 | 0 / +0 | 7 / -218
- BANKUSDT|7 | +116 | -289 | 5 / +161 | 5 / -383
- BRUSDT|21 | +964 | +576 | 1 / +41 | 13 / -331
- AKEUSDT|31 | +177 | -198 | 0 / +0 | 0 / +0
- TUTUSDT|4 | +210 | -122 | 0 / +0 | 2 / -305
- LABUSDT|14 | -18 | -349 | 2 / +52 | 4 / -194
- KOMAUSDT|13 | +265 | -66 | 2 / +24 | 4 / -209
- UAIUSDT|26 | +146 | -178 | 0 / +0 | 0 / +0

Episodes where the rule loses the most:
- ARIAUSDT|8 | -392 | +350 | 28 / +818 | 24 / -506
- ESPORTSUSDT|9 | -491 | +156 | 11 / +645 | 11 / -159
- UAIUSDT|32 | -389 | +53 | 4 / +487 | 1 / -78
- BULLAUSDT|13 | -213 | +219 | 8 / +391 | 1 / -14
- ESPORTSUSDT|10 | -266 | +111 | 0 / +0 | 0 / +0
- POWERUSDT|6 | -578 | -226 | 12 / +422 | 1 / -16
- LUMIAUSDT|8 | -22 | +294 | 0 / +0 | 0 / +0
- IRYSUSDT|13 | +511 | +827 | 4 / +462 | 4 / -195
- TAKEUSDT|4 | -293 | -3 | 4 / +366 | 4 / -18
- BULLAUSDT|5 | +0 | +269 | 0 / +0 | 0 / +0

## exit at the coin's own p50 return time

- total -2,323 $ against the base +16,766 $ (delta -19,089 $); episodes changed 701, episodes with a tail cut 176, episodes with a win lost 243.
- tails of the base 1347 (-34,019 $): the same fill under the rule 832, cut to a small minus or a win 644, still a tail but smaller 137, unchanged 0, worse 51; their $ -20,168 -> -2,516.
- wins of the base 6452 (+52,439 $): the same fill 3861, kept 2463 (cut short 1744), lost (rule nets <= 0) 1398 (-15,097 $); their $ +31,906 -> +6,271.
- fills only in the base 3339 (+6,114 $), only under the rule 17454 (-5,654 $).

Episodes where the rule cuts the most (every one is in the episodes csv): episode | base $ | rule $ | tails cut n / $ | wins lost n / $
- BRUSDT|21 | +964 | +84 | 4 / +101 | 27 / -545
- SIRENUSDT|10 | +757 | +21 | 2 / +60 | 4 / -47
- IRYSUSDT|13 | +511 | -186 | 4 / +447 | 9 / -446
- FHEUSDT|5 | +474 | -143 | 0 / +0 | 6 / -228
- TRADOORUSDT|6 | +577 | +14 | 1 / +16 | 3 / -44
- BULLAUSDT|35 | +0 | -515 | 0 / +0 | 0 / +0
- AKEUSDT|21 | +479 | +0 | 0 / +0 | 0 / +0
- TACUSDT|8 | +403 | -72 | 2 / +37 | 14 / -437
- ESPORTSUSDT|5 | +0 | -471 | 0 / +0 | 0 / +0
- ESPORTSUSDT|20 | +291 | -163 | 0 / +0 | 0 / +0

Episodes where the rule loses the most:
- ESPORTSUSDT|9 | -491 | +0 | 0 / +0 | 0 / +0
- ARIAUSDT|8 | -392 | -2 | 31 / +885 | 33 / -608
- AKEUSDT|10 | -387 | -38 | 2 / +120 | 2 / -14
- POWERUSDT|6 | -578 | -233 | 9 / +360 | 7 / -91
- AINUSDT|41 | -316 | +0 | 0 / +0 | 0 / +0
- UAIUSDT|16 | -298 | -1 | 0 / +0 | 0 / +0
- AKEUSDT|4 | +39 | +334 | 10 / +269 | 0 / +0
- ESPORTSUSDT|23 | -256 | +31 | 0 / +0 | 0 / +0
- AGTUSDT|58 | +0 | +241 | 0 / +0 | 0 / +0
- AKEUSDT|23 | -232 | +0 | 0 / +0 | 0 / +0

## exit at the coin's own p90 return time

- total +5,937 $ against the base +16,766 $ (delta -10,828 $); episodes changed 696, episodes with a tail cut 185, episodes with a win lost 247.
- tails of the base 1347 (-34,019 $): the same fill under the rule 982, cut to a small minus or a win 660, still a tail but smaller 224, unchanged 2, worse 96; their $ -24,502 -> -4,738.
- wins of the base 6452 (+52,439 $): the same fill 4568, kept 3210 (cut short 1923), lost (rule nets <= 0) 1358 (-16,560 $); their $ +37,489 -> +10,764.
- fills only in the base 2441 (+4,971 $), only under the rule 11910 (+361 $).

Episodes where the rule cuts the most (every one is in the episodes csv): episode | base $ | rule $ | tails cut n / $ | wins lost n / $
- SIRENUSDT|10 | +757 | +25 | 2 / +57 | 3 / -41
- BRUSDT|21 | +964 | +233 | 3 / +65 | 20 / -587
- FHEUSDT|5 | +474 | -143 | 0 / +0 | 6 / -228
- ESPORTSUSDT|12 | +401 | -148 | 0 / +0 | 26 / -439
- PTBUSDT|26 | +216 | -290 | 11 / +287 | 15 / -234
- IRYSUSDT|13 | +511 | +38 | 3 / +430 | 9 / -464
- AKEUSDT|21 | +479 | +41 | 0 / +0 | 2 / -29
- AKEUSDT|31 | +177 | -243 | 0 / +0 | 0 / +0
- BULLAUSDT|35 | +0 | -372 | 0 / +0 | 0 / +0
- ARIAUSDT|12 | +362 | -7 | 21 / +274 | 45 / -399

Episodes where the rule loses the most:
- ARIAUSDT|8 | -392 | +194 | 28 / +824 | 24 / -533
- ESPORTSUSDT|9 | -491 | +87 | 11 / +616 | 15 / -191
- UAIUSDT|32 | -389 | +135 | 6 / +693 | 2 / -101
- ESPORTSUSDT|10 | -266 | +146 | 0 / +0 | 0 / +0
- POWERUSDT|6 | -578 | -233 | 9 / +372 | 3 / -30
- AKEUSDT|4 | +39 | +383 | 11 / +326 | 0 / +0
- AGTUSDT|58 | +0 | +302 | 0 / +0 | 0 / +0
- BULLAUSDT|13 | -213 | +85 | 0 / +0 | 0 / +0
- AGTUSDT|24 | +0 | +273 | 0 / +0 | 0 / +0
- AKEUSDT|10 | -387 | -137 | 0 / +0 | 0 / +0

## price stop 1 x the wick depth past the fill

- total -27,799 $ against the base +16,766 $ (delta -44,565 $); episodes changed 560, episodes with a tail cut 21, episodes with a win lost 90.
- tails of the base 1347 (-34,019 $): the same fill under the rule 546, cut to a small minus or a win 41, still a tail but smaller 225, unchanged 125, worse 155; their $ -13,744 -> -9,907.
- wins of the base 6452 (+52,439 $): the same fill 2321, kept 1951 (cut short 59), lost (rule nets <= 0) 370 (-5,799 $); their $ +18,671 -> +13,267.
- fills only in the base 5332 (+12,557 $), only under the rule 8834 (-29,622 $).

Episodes where the rule cuts the most (every one is in the episodes csv): episode | base $ | rule $ | tails cut n / $ | wins lost n / $
- POWERUSDT|6 | -578 | -7084 | 2 / +93 | 2 / -20
- AKEUSDT|19 | +307 | -4263 | 3 / +43 | 43 / -239
- ZEREBROUSDT|8 | +2 | -4464 | 0 / +0 | 2 / -56
- AGTUSDT|51 | -202 | -4315 | 1 / +6 | 2 / -22
- BASUSDT|12 | +79 | -1992 | 0 / +0 | 5 / -151
- 1000000BOBUSDT|6 | -29 | -1987 | 0 / +0 | 0 / +0
- VELVETUSDT|23 | +0 | -1128 | 0 / +0 | 0 / +0
- SIRENUSDT|10 | +757 | -48 | 0 / +0 | 0 / +0
- BRUSDT|21 | +964 | +192 | 0 / +0 | 2 / -51
- FORMUSDT|5 | +0 | -769 | 0 / +0 | 0 / +0

Episodes where the rule loses the most:
- LABUSDT|6 | -322 | -4 | 0 / +0 | 0 / +0
- AKEUSDT|10 | -387 | -105 | 0 / +0 | 0 / +0
- BTRUSDT|5 | -210 | +62 | 0 / +0 | 0 / +0
- EPICUSDT|5 | -237 | +0 | 0 / +0 | 0 / +0
- AKEUSDT|23 | -232 | +0 | 0 / +0 | 0 / +0
- PLAYUSDT|25 | +0 | +231 | 0 / +0 | 0 / +0
- PLAYUSDT|24 | +0 | +224 | 0 / +0 | 0 / +0
- ARIAUSDT|4 | +0 | +185 | 0 / +0 | 0 / +0
- ESPORTSUSDT|23 | -256 | -79 | 0 / +0 | 0 / +0
- TACUSDT|11 | -156 | +0 | 0 / +0 | 0 / +0

## price stop 2 x the wick depth past the fill

- total -27,653 $ against the base +16,766 $ (delta -44,419 $); episodes changed 456, episodes with a tail cut 5, episodes with a win lost 53.
- tails of the base 1347 (-34,019 $): the same fill under the rule 655, cut to a small minus or a win 9, still a tail but smaller 144, unchanged 362, worse 140; their $ -16,804 -> -15,726.
- wins of the base 6452 (+52,439 $): the same fill 2834, kept 2623 (cut short 126), lost (rule nets <= 0) 211 (-3,826 $); their $ +23,421 -> +19,999.
- fills only in the base 4646 (+10,990 $), only under the rule 6679 (-30,710 $).

Episodes where the rule cuts the most (every one is in the episodes csv): episode | base $ | rule $ | tails cut n / $ | wins lost n / $
- TRADOORUSDT|6 | +577 | -7886 | 0 / +0 | 30 / -540
- POWERUSDT|6 | -578 | -7119 | 0 / +0 | 2 / -31
- AKEUSDT|19 | +307 | -2777 | 0 / +0 | 28 / -263
- TRADOORUSDT|11 | +16 | -2390 | 0 / +0 | 3 / -45
- QUSDT|18 | +187 | -2083 | 1 / +5 | 16 / -350
- AKEUSDT|17 | +0 | -2015 | 0 / +0 | 0 / +0
- ZEREBROUSDT|8 | +2 | -1827 | 0 / +0 | 0 / +0
- 1000000BOBUSDT|6 | -29 | -1413 | 0 / +0 | 0 / +0
- VELVETUSDT|23 | +0 | -1277 | 0 / +0 | 0 / +0
- BASUSDT|12 | +79 | -1133 | 0 / +0 | 3 / -94

Episodes where the rule loses the most:
- ARIAUSDT|6 | +0 | +295 | 0 / +0 | 0 / +0
- PLAYUSDT|24 | +0 | +243 | 0 / +0 | 0 / +0
- PLAYUSDT|25 | +0 | +239 | 0 / +0 | 0 / +0
- ARIAUSDT|4 | +0 | +219 | 0 / +0 | 0 / +0
- VELVETUSDT|12 | +0 | +195 | 0 / +0 | 0 / +0
- ESPORTSUSDT|23 | -256 | -97 | 0 / +0 | 0 / +0
- TACUSDT|11 | -156 | +0 | 0 / +0 | 0 / +0
- 1000RATSUSDT|7 | -9 | +144 | 0 / +0 | 0 / +0
- ESPORTSUSDT|18 | -89 | +50 | 0 / +0 | 0 / +0
- ARIAUSDT|3 | +0 | +134 | 0 / +0 | 0 / +0

## base (600-s time-out) + the side stands aside after a break exit

- total +15,217 $ against the base +16,766 $ (delta -1,549 $); episodes changed 315, episodes with a tail cut 14, episodes with a win lost 13.
- tails of the base 1347 (-34,019 $): the same fill under the rule 999, cut to a small minus or a win 56, still a tail but smaller 0, unchanged 943, worse 0; their $ -25,242 -> -23,870.
- wins of the base 6452 (+52,439 $): the same fill 4722, kept 4694 (cut short 402), lost (rule nets <= 0) 28 (-296 $); their $ +37,392 -> +36,030.
- fills only in the base 2315 (+5,724 $), only under the rule 3312 (+3,998 $).

Episodes where the rule cuts the most (every one is in the episodes csv): episode | base $ | rule $ | tails cut n / $ | wins lost n / $
- BLUAIUSDT|31 | +0 | -582 | 0 / +0 | 0 / +0
- IRYSUSDT|13 | +511 | -20 | 0 / +0 | 0 / +0
- SIRENUSDT|10 | +757 | +410 | 0 / +0 | 4 / -49
- BLUAIUSDT|30 | +0 | -333 | 0 / +0 | 0 / +0
- AINUSDT|37 | +286 | -4 | 0 / +0 | 0 / +0
- KOMAUSDT|13 | +265 | +0 | 0 / +0 | 0 / +0
- ESPORTSUSDT|20 | +291 | +33 | 0 / +0 | 0 / +0
- SWARMSUSDT|10 | +0 | -242 | 0 / +0 | 0 / +0
- APRUSDT|5 | +0 | -239 | 0 / +0 | 0 / +0
- SIRENUSDT|23 | +140 | -47 | 0 / +0 | 0 / +0

Episodes where the rule loses the most:
- BULLAUSDT|4 | +0 | +754 | 0 / +0 | 0 / +0
- BULLAUSDT|5 | +0 | +712 | 0 / +0 | 0 / +0
- ARIAUSDT|8 | -392 | +283 | 15 / +342 | 0 / +0
- AINUSDT|28 | +0 | +429 | 0 / +0 | 0 / +0
- VICUSDT|12 | +0 | +423 | 0 / +0 | 0 / +0
- ARIAUSDT|6 | +0 | +320 | 0 / +0 | 0 / +0
- ARIAUSDT|4 | +0 | +308 | 0 / +0 | 0 / +0
- AGTUSDT|51 | -202 | +92 | 0 / +0 | 0 / +0
- UAIUSDT|16 | -298 | -70 | 0 / +0 | 0 / +0
- ESPORTSUSDT|23 | -256 | -48 | 0 / +0 | 0 / +0

## exit at 1 s if not back + the side stands aside after a break exit

- total +5,872 $ against the base +16,766 $ (delta -10,894 $); episodes changed 913, episodes with a tail cut 152, episodes with a win lost 215.
- tails of the base 1347 (-34,019 $): the same fill under the rule 452, cut to a small minus or a win 327, still a tail but smaller 85, unchanged 0, worse 40; their $ -11,136 -> -2,114.
- wins of the base 6452 (+52,439 $): the same fill 1973, kept 1368 (cut short 889), lost (rule nets <= 0) 605 (-6,624 $); their $ +16,278 -> +4,949.
- fills only in the base 5877 (+12,109 $), only under the rule 5283 (+3,183 $).

Episodes where the rule cuts the most (every one is in the episodes csv): episode | base $ | rule $ | tails cut n / $ | wins lost n / $
- BRUSDT|21 | +964 | +147 | 1 / +53 | 13 / -176
- SIRENUSDT|10 | +757 | +49 | 6 / +178 | 4 / -39
- TRADOORUSDT|6 | +577 | -108 | 1 / +202 | 11 / -237
- IRYSUSDT|13 | +511 | -64 | 2 / +414 | 2 / -137
- ESPORTSUSDT|20 | +291 | -219 | 0 / +0 | 0 / +0
- ESPORTSUSDT|12 | +401 | -45 | 2 / +55 | 6 / -87
- TACUSDT|8 | +403 | -38 | 0 / +0 | 8 / -252
- ARIAUSDT|12 | +362 | -24 | 6 / +100 | 9 / -61
- AKEUSDT|21 | +479 | +107 | 0 / +0 | 4 / -51
- SIRENUSDT|12 | +228 | -119 | 0 / +0 | 1 / -21

Episodes where the rule loses the most:
- UAIUSDT|32 | -389 | +125 | 2 / +284 | 1 / -24
- ESPORTSUSDT|9 | -491 | +3 | 0 / +0 | 0 / +0
- POWERUSDT|6 | -578 | -109 | 2 / +191 | 0 / +0
- ARIAUSDT|8 | -392 | +7 | 2 / +44 | 6 / -59
- AINUSDT|41 | -316 | +60 | 4 / +105 | 10 / -73
- AGTUSDT|58 | +0 | +371 | 0 / +0 | 0 / +0
- LABUSDT|6 | -322 | +37 | 0 / +0 | 0 / +0
- AKEUSDT|10 | -387 | -40 | 0 / +0 | 2 / -14
- BULLAUSDT|24 | +0 | +345 | 0 / +0 | 0 / +0
- UAIUSDT|16 | -298 | -1 | 0 / +0 | 0 / +0

## exit at 3 s if not back + the side stands aside after a break exit

- total +6,063 $ against the base +16,766 $ (delta -10,703 $); episodes changed 912, episodes with a tail cut 150, episodes with a win lost 219.
- tails of the base 1347 (-34,019 $): the same fill under the rule 489, cut to a small minus or a win 332, still a tail but smaller 115, unchanged 0, worse 42; their $ -12,127 -> -2,492.
- wins of the base 6452 (+52,439 $): the same fill 2148, kept 1520 (cut short 933), lost (rule nets <= 0) 628 (-7,195 $); their $ +16,753 -> +5,123.
- fills only in the base 5656 (+12,653 $), only under the rule 5657 (+3,683 $).

Episodes where the rule cuts the most (every one is in the episodes csv): episode | base $ | rule $ | tails cut n / $ | wins lost n / $
- BRUSDT|21 | +964 | +213 | 3 / +73 | 15 / -247
- SIRENUSDT|10 | +757 | +22 | 2 / +60 | 2 / -23
- TRADOORUSDT|6 | +577 | -105 | 1 / +199 | 11 / -231
- TACUSDT|8 | +403 | -172 | 1 / +22 | 7 / -333
- IRYSUSDT|13 | +511 | -4 | 3 / +454 | 2 / -141
- ESPORTSUSDT|20 | +291 | -202 | 0 / +0 | 2 / -72
- FHEUSDT|5 | +474 | -6 | 0 / +0 | 2 / -42
- ESPORTSUSDT|12 | +401 | -5 | 2 / +53 | 4 / -85
- ARIAUSDT|12 | +362 | -42 | 4 / +66 | 11 / -67
- AKEUSDT|21 | +479 | +126 | 1 / +34 | 3 / -43

Episodes where the rule loses the most:
- UAIUSDT|32 | -389 | +162 | 2 / +286 | 2 / -46
- POWERUSDT|6 | -578 | -116 | 3 / +225 | 1 / -9
- ESPORTSUSDT|9 | -491 | -30 | 0 / +0 | 0 / +0
- ARIAUSDT|8 | -392 | -1 | 3 / +54 | 6 / -79
- BULLAUSDT|24 | +0 | +377 | 0 / +0 | 0 / +0
- AINUSDT|41 | -316 | +59 | 3 / +60 | 11 / -76
- AKEUSDT|10 | -387 | -27 | 0 / +0 | 2 / -14
- AGTUSDT|58 | +0 | +360 | 0 / +0 | 0 / +0
- LABUSDT|6 | -322 | +25 | 0 / +0 | 0 / +0
- UAIUSDT|16 | -298 | -2 | 4 / +101 | 1 / -12

## exit at 10 s if not back + the side stands aside after a break exit

- total +9,174 $ against the base +16,766 $ (delta -7,592 $); episodes changed 890, episodes with a tail cut 161, episodes with a win lost 206.
- tails of the base 1347 (-34,019 $): the same fill under the rule 561, cut to a small minus or a win 378, still a tail but smaller 126, unchanged 0, worse 57; their $ -13,066 -> -2,512.
- wins of the base 6452 (+52,439 $): the same fill 2493, kept 1845 (cut short 1030), lost (rule nets <= 0) 648 (-7,708 $); their $ +20,152 -> +7,477.
- fills only in the base 5205 (+10,285 $), only under the rule 6115 (+4,537 $).

Episodes where the rule cuts the most (every one is in the episodes csv): episode | base $ | rule $ | tails cut n / $ | wins lost n / $
- SIRENUSDT|10 | +757 | +39 | 7 / +180 | 3 / -26
- TRADOORUSDT|6 | +577 | -130 | 1 / +205 | 12 / -247
- BRUSDT|21 | +964 | +297 | 2 / +57 | 12 / -245
- ESPORTSUSDT|20 | +291 | -218 | 0 / +0 | 0 / +0
- AKEUSDT|21 | +479 | +28 | 1 / +16 | 3 / -49
- KOMAUSDT|13 | +265 | -126 | 0 / +0 | 0 / +0
- ARIAUSDT|12 | +362 | -15 | 8 / +84 | 10 / -70
- IRYSUSDT|13 | +511 | +151 | 4 / +62 | 1 / -25
- ESPORTSUSDT|12 | +401 | +55 | 2 / +50 | 3 / -64
- TACUSDT|8 | +403 | +75 | 2 / +23 | 6 / -133

Episodes where the rule loses the most:
- UAIUSDT|32 | -389 | +242 | 4 / +503 | 3 / -67
- POWERUSDT|6 | -578 | -68 | 3 / +255 | 1 / -11
- ESPORTSUSDT|9 | -491 | -58 | 0 / +0 | 0 / +0
- LABUSDT|6 | -322 | +95 | 0 / +0 | 0 / +0
- AGTUSDT|58 | +0 | +416 | 0 / +0 | 0 / +0
- ESPORTSUSDT|10 | -266 | +129 | 0 / +0 | 0 / +0
- ARIAUSDT|8 | -392 | -68 | 5 / +106 | 11 / -255
- AKEUSDT|10 | -387 | -64 | 1 / +70 | 2 / -14
- TAKEUSDT|4 | -293 | +29 | 4 / +361 | 4 / -38
- BULLAUSDT|13 | -213 | +104 | 5 / +264 | 0 / +0

## exit at 30 s if not back + the side stands aside after a break exit

- total +11,480 $ against the base +16,766 $ (delta -5,286 $); episodes changed 833, episodes with a tail cut 145, episodes with a win lost 200.
- tails of the base 1347 (-34,019 $): the same fill under the rule 617, cut to a small minus or a win 363, still a tail but smaller 168, unchanged 0, worse 86; their $ -15,367 -> -4,111.
- wins of the base 6452 (+52,439 $): the same fill 2745, kept 2182 (cut short 1044), lost (rule nets <= 0) 563 (-7,269 $); their $ +22,440 -> +10,912.
- fills only in the base 4865 (+10,382 $), only under the rule 6091 (+5,028 $).

Episodes where the rule cuts the most (every one is in the episodes csv): episode | base $ | rule $ | tails cut n / $ | wins lost n / $
- SIRENUSDT|10 | +757 | -85 | 4 / +64 | 10 / -242
- TRADOORUSDT|6 | +577 | -140 | 1 / +227 | 11 / -324
- BRUSDT|21 | +964 | +478 | 1 / +53 | 9 / -143
- FHEUSDT|5 | +474 | +0 | 0 / +0 | 2 / -60
- AKEUSDT|31 | +177 | -278 | 0 / +0 | 0 / +0
- ARIAUSDT|12 | +362 | -27 | 12 / +162 | 11 / -101
- ESPORTSUSDT|20 | +291 | -27 | 0 / +0 | 0 / +0
- BRUSDT|18 | +260 | -55 | 0 / +0 | 2 / -26
- TACUSDT|5 | +306 | +6 | 0 / +0 | 1 / -59
- TUTUSDT|4 | +210 | -70 | 0 / +0 | 0 / +0

Episodes where the rule loses the most:
- UAIUSDT|32 | -389 | +180 | 2 / +279 | 0 / +0
- ESPORTSUSDT|9 | -491 | +38 | 0 / +0 | 0 / +0
- AGTUSDT|58 | +0 | +505 | 0 / +0 | 0 / +0
- POWERUSDT|6 | -578 | -80 | 7 / +346 | 1 / -16
- ARIAUSDT|8 | -392 | +53 | 7 / +122 | 12 / -248
- ESPORTSUSDT|10 | -266 | +164 | 0 / +0 | 0 / +0
- BULLAUSDT|13 | -213 | +143 | 7 / +326 | 1 / -14
- LABUSDT|6 | -322 | +22 | 0 / +0 | 0 / +0
- TAKEUSDT|4 | -293 | +21 | 4 / +366 | 4 / -18
- UAIUSDT|16 | -298 | -12 | 2 / +17 | 0 / +0

## exit at the coin's own p50 return time + the side stands aside after a break exit

- total +7,122 $ against the base +16,766 $ (delta -9,644 $); episodes changed 830, episodes with a tail cut 163, episodes with a win lost 233.
- tails of the base 1347 (-34,019 $): the same fill under the rule 519, cut to a small minus or a win 357, still a tail but smaller 112, unchanged 0, worse 50; their $ -12,758 -> -2,321.
- wins of the base 6452 (+52,439 $): the same fill 2237, kept 1567 (cut short 995), lost (rule nets <= 0) 670 (-7,395 $); their $ +18,403 -> +5,878.
- fills only in the base 5515 (+11,675 $), only under the rule 4875 (+3,782 $).

Episodes where the rule cuts the most (every one is in the episodes csv): episode | base $ | rule $ | tails cut n / $ | wins lost n / $
- BRUSDT|21 | +964 | +147 | 1 / +53 | 13 / -176
- SIRENUSDT|10 | +757 | +5 | 6 / +149 | 4 / -37
- TRADOORUSDT|6 | +577 | -142 | 1 / +202 | 11 / -237
- IRYSUSDT|13 | +511 | -64 | 2 / +414 | 2 / -137
- TACUSDT|8 | +403 | -121 | 1 / +21 | 12 / -398
- ESPORTSUSDT|20 | +291 | -219 | 0 / +0 | 0 / +0
- ARIAUSDT|12 | +362 | -48 | 5 / +67 | 9 / -59
- ESPORTSUSDT|12 | +401 | +0 | 2 / +55 | 6 / -87
- AKEUSDT|21 | +479 | +107 | 0 / +0 | 4 / -51
- BULLAUSDT|10 | +225 | -100 | 1 / +10 | 11 / -245

Episodes where the rule loses the most:
- UAIUSDT|32 | -389 | +125 | 2 / +284 | 1 / -24
- POWERUSDT|6 | -578 | -97 | 2 / +189 | 1 / -8
- ESPORTSUSDT|9 | -491 | -28 | 0 / +0 | 0 / +0
- AINUSDT|41 | -316 | +60 | 4 / +105 | 10 / -73
- AGTUSDT|58 | +0 | +371 | 0 / +0 | 0 / +0
- LABUSDT|6 | -322 | +30 | 0 / +0 | 0 / +0
- AKEUSDT|10 | -387 | -40 | 0 / +0 | 2 / -14
- BULLAUSDT|24 | +0 | +345 | 0 / +0 | 0 / +0
- ARIAUSDT|8 | -392 | -56 | 4 / +92 | 12 / -251
- TAKEUSDT|4 | -293 | +22 | 4 / +356 | 4 / -41

## exit at the coin's own p90 return time + the side stands aside after a break exit

- total +8,800 $ against the base +16,766 $ (delta -7,966 $); episodes changed 810, episodes with a tail cut 164, episodes with a win lost 214.
- tails of the base 1347 (-34,019 $): the same fill under the rule 587, cut to a small minus or a win 377, still a tail but smaller 148, unchanged 0, worse 62; their $ -13,657 -> -3,250.
- wins of the base 6452 (+52,439 $): the same fill 2660, kept 1998 (cut short 1077), lost (rule nets <= 0) 662 (-7,676 $); their $ +20,903 -> +8,199.
- fills only in the base 4983 (+10,195 $), only under the rule 6098 (+4,105 $).

Episodes where the rule cuts the most (every one is in the episodes csv): episode | base $ | rule $ | tails cut n / $ | wins lost n / $
- SIRENUSDT|10 | +757 | +26 | 2 / +57 | 1 / -7
- TRADOORUSDT|6 | +577 | -134 | 1 / +205 | 14 / -306
- BRUSDT|21 | +964 | +278 | 2 / +57 | 13 / -270
- IRYSUSDT|13 | +511 | -29 | 2 / +418 | 2 / -140
- ESPORTSUSDT|20 | +291 | -227 | 0 / +0 | 2 / -37
- ESPORTSUSDT|12 | +401 | -37 | 1 / +41 | 3 / -65
- AKEUSDT|31 | +177 | -245 | 1 / +36 | 5 / -69
- AKEUSDT|21 | +479 | +73 | 1 / +21 | 3 / -56
- ARIAUSDT|12 | +362 | -16 | 10 / +131 | 10 / -101
- BULLAUSDT|10 | +225 | -104 | 0 / +0 | 0 / +0

Episodes where the rule loses the most:
- UAIUSDT|32 | -389 | +225 | 3 / +433 | 1 / -22
- ESPORTSUSDT|9 | -491 | +5 | 0 / +0 | 0 / +0
- ESPORTSUSDT|10 | -266 | +215 | 0 / +0 | 0 / +0
- POWERUSDT|6 | -578 | -101 | 3 / +212 | 1 / -11
- AGTUSDT|58 | +0 | +418 | 0 / +0 | 0 / +0
- ARIAUSDT|8 | -392 | -19 | 7 / +122 | 12 / -263
- LABUSDT|6 | -322 | +44 | 0 / +0 | 0 / +0
- BULLAUSDT|13 | -213 | +102 | 5 / +231 | 0 / +0
- AINUSDT|41 | -316 | -9 | 3 / +64 | 7 / -24
- AKEUSDT|10 | -387 | -84 | 0 / +0 | 2 / -15

## price stop 1 x the wick depth past the fill + the side stands aside after a break exit

- total +3,328 $ against the base +16,766 $ (delta -13,438 $); episodes changed 687, episodes with a tail cut 28, episodes with a win lost 110.
- tails of the base 1347 (-34,019 $): the same fill under the rule 468, cut to a small minus or a win 46, still a tail but smaller 203, unchanged 90, worse 129; their $ -13,081 -> -7,894.
- wins of the base 6452 (+52,439 $): the same fill 1863, kept 1612 (cut short 124), lost (rule nets <= 0) 251 (-4,719 $); their $ +16,747 -> +12,077.
- fills only in the base 5969 (+13,579 $), only under the rule 5727 (+62 $).

Episodes where the rule cuts the most (every one is in the episodes csv): episode | base $ | rule $ | tails cut n / $ | wins lost n / $
- SIRENUSDT|10 | +757 | +30 | 0 / +0 | 0 / +0
- BRUSDT|21 | +964 | +242 | 0 / +0 | 4 / -81
- TRADOORUSDT|6 | +577 | -85 | 0 / +0 | 12 / -371
- ESPORTSUSDT|20 | +291 | -307 | 0 / +0 | 0 / +0
- ESPORTSUSDT|12 | +401 | -150 | 0 / +0 | 4 / -80
- AGTUSDT|52 | +301 | -243 | 0 / +0 | 9 / -406
- AKEUSDT|21 | +479 | -11 | 0 / +0 | 0 / +0
- IRYSUSDT|13 | +511 | +64 | 0 / +0 | 1 / -60
- AKEUSDT|31 | +177 | -233 | 0 / +0 | 1 / -20
- ARIAUSDT|12 | +362 | -36 | 0 / +0 | 0 / +0

Episodes where the rule loses the most:
- UAIUSDT|32 | -389 | +48 | 0 / +0 | 0 / +0
- POWERUSDT|6 | -578 | -150 | 2 / +93 | 1 / -13
- LABUSDT|6 | -322 | -0 | 0 / +0 | 0 / +0
- NFPUSDT|8 | -180 | +131 | 0 / +0 | 4 / -54
- ESPORTSUSDT|10 | -266 | +45 | 6 / +291 | 1 / -53
- AINUSDT|41 | -316 | -11 | 2 / +5 | 0 / +0
- PARTIUSDT|7 | +0 | +300 | 0 / +0 | 0 / +0
- UAIUSDT|16 | -298 | +0 | 0 / +0 | 0 / +0
- AKEUSDT|10 | -387 | -126 | 0 / +0 | 1 / -6
- EPICUSDT|5 | -237 | +0 | 0 / +0 | 0 / +0

## price stop 2 x the wick depth past the fill + the side stands aside after a break exit

- total +4,239 $ against the base +16,766 $ (delta -12,527 $); episodes changed 570, episodes with a tail cut 19, episodes with a win lost 60.
- tails of the base 1347 (-34,019 $): the same fill under the rule 602, cut to a small minus or a win 45, still a tail but smaller 157, unchanged 285, worse 115; their $ -15,631 -> -12,725.
- wins of the base 6452 (+52,439 $): the same fill 2471, kept 2336 (cut short 279), lost (rule nets <= 0) 135 (-2,692 $); their $ +21,575 -> +18,339.
- fills only in the base 5156 (+11,514 $), only under the rule 4757 (-569 $).

Episodes where the rule cuts the most (every one is in the episodes csv): episode | base $ | rule $ | tails cut n / $ | wins lost n / $
- SIRENUSDT|10 | +757 | +15 | 0 / +0 | 0 / +0
- TRADOORUSDT|6 | +577 | -53 | 0 / +0 | 10 / -174
- AINUSDT|31 | +112 | -509 | 0 / +0 | 0 / +0
- AKEUSDT|21 | +479 | -41 | 0 / +0 | 0 / +0
- ESPORTSUSDT|12 | +401 | -62 | 1 / +14 | 1 / -28
- LIGHTUSDT|2 | +0 | -462 | 0 / +0 | 0 / +0
- FHEUSDT|5 | +474 | +35 | 0 / +0 | 0 / +0
- IRYSUSDT|13 | +511 | +73 | 0 / +0 | 0 / +0
- ARIAUSDT|12 | +362 | -58 | 9 / +162 | 5 / -77
- SIRENUSDT|8 | +124 | -271 | 2 / +23 | 5 / -169

Episodes where the rule loses the most:
- ARIAUSDT|8 | -392 | +112 | 0 / +0 | 0 / +0
- ESPORTSUSDT|9 | -491 | +0 | 0 / +0 | 0 / +0
- AINUSDT|28 | +0 | +392 | 0 / +0 | 0 / +0
- NFPUSDT|8 | -180 | +177 | 3 / +186 | 0 / +0
- POWERUSDT|6 | -578 | -228 | 0 / +0 | 1 / -20
- UAIUSDT|16 | -298 | -4 | 0 / +0 | 0 / +0
- VELVETUSDT|23 | +0 | +294 | 0 / +0 | 0 / +0
- ESPORTSUSDT|10 | -266 | -17 | 6 / +291 | 0 / +0
- PARTIUSDT|7 | +0 | +242 | 0 / +0 | 0 / +0
- AKEUSDT|23 | -232 | +0 | 0 / +0 | 0 / +0
