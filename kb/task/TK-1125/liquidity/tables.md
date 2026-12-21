# Liquidity labels: 1681 lots, 83 coins, 0 lots with an unread look-back; our lot 500 $ (median of net $ / net bps = 500 $)

Ranking: median of `to_5m` over a coin's lots, coins with at least 5 lots. `focus` = LYNUSDT; `lowest` / `highest` = the five lowest / highest. All coins: `coins.tsv`.

## 1 Turnover ($ traded) around the entry: median / p10 over the coin's lots

| coin | set | lots | net $ | 1m median | 1m p10 | 5m median | 5m p10 | 15m median | 15m p10 | hold median | hold p10 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| LYNUSDT | focus | 50 | 878 | 49025 | 2134 | 136573 | 5528 | 358754 | 7718 | 96829 | 4507 |
| PLAYUSDT | lowest | 5 | 43 | 66218 | 58322 | 91716 | 83820 | 327121 | 319224 | 268501 | 116608 |
| PTBUSDT | lowest | 20 | 85 | 37367 | 16471 | 149686 | 66716 | 648490 | 143132 | 16132 | 14 |
| SHELLUSDT | lowest | 6 | 18 | 127648 | 87020 | 150235 | 109608 | 208215 | 167665 | 815167 | 338351 |
| TOWNSUSDT | lowest | 6 | 85 | 67889 | 55592 | 152557 | 79806 | 359097 | 100181 | 268415 | 87443 |
| IRYSUSDT | highest | 26 | -689 | 2627421 | 653278 | 8171165 | 2348705 | 28178401 | 4272443 | 21473077 | 1937867 |
| EDENUSDT | highest | 8 | 98 | 941710 | 858643 | 4974814 | 2463896 | 9524476 | 5456026 | 2421165 | 557790 |
| EVAAUSDT | highest | 72 | 303 | 1327535 | 577419 | 3422474 | 1427877 | 7971760 | 3435943 | 2989435 | 285142 |
| PIPPINUSDT | highest | 13 | 20 | 899657 | 487179 | 3112808 | 1231529 | 10976650 | 3411629 | 911539 | 609 |
| IOTXUSDT | highest | 10 | 52 | 1215573 | 631435 | 3093233 | 997277 | 7523715 | 3183965 | 7624026 | 3551683 |

## 1b LYNUSDT by month: turnover median / p10 ($) and the medians of the raggedness measures at the 5m window

| month | lots | net $ | 1m median | 1m p10 | 5m median | 5m p10 | 15m median | 15m p10 | hold median | hold p10 | e1s | e1m | flat | jmed_pct | jp90_pct | jmed_tk | jp90_tk | dist | tick % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Oct | 10 | 262 | 353505 | 150913 | 829505 | 478795 | 1144838 | 1039782 | 773523 | 202273 | 0.0466667 | 0 | 0 | 0.03885 | 0.0794407 | 1 | 2 | 37 | 0.0387467 |
| Nov | 11 | -172 | 144210 | 143482 | 640901 | 170206 | 879920 | 260632 | 1701027 | 849206 | 0.0866667 | 0 | 0 | 0.0455996 | 0.0917515 | 1 | 2 | 43 | 0.0467727 |
| Dec 1-18 | 29 | 788 | 2861 | 1675 | 6527 | 3751 | 33613 | 7007 | 20970 | 2955 | 0.896667 | 0 | 0 | 0.645161 | 1.31407 | 1 | 2.1 | 3 | 0.129366 |
| all | 50 | 878 | 49025 | 2134 | 136573 | 5528 | 358754 | 7718 | 96829 | 4507 | 0.27 | 0 | 0 | 0.0987215 | 0.161871 | 1 | 2 | 13 | 0.0466855 |

## 1c LYNUSDT lot by lot (UTC, entry price, net $, turnover $ of the windows, raggedness at the 5m window, the tick as % of the price)

| entry UTC | job | price | net $ | to 1m | to 5m | to 15m | to hold | e1s 5m | e1m 5m | dist 5m | jmed % 5m | tick % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2026-10-01 07:02 | Oct | 0.02674 | 9 | 154950 | 465250 | 728398 | 1036957 | 0.103333 | 0 | 34 | 0.0389712 | 0.0373972 |
| 2026-10-01 09:33 | Oct | 0.02494 | 36 | 374734 | 815635 | 1118660 | 510089 | 0.00666667 | 0 | 37 | 0.03885 | 0.0400962 |
| 2026-10-01 09:33 | Oct | 0.02486 | 37 | 374734 | 815635 | 1118660 | 510089 | 0.00666667 | 0 | 37 | 0.03885 | 0.0402253 |
| 2026-10-01 09:33 | Oct | 0.02469 | 41 | 402474 | 843375 | 1146400 | 482348 | 0.00666667 | 0 | 37 | 0.0388651 | 0.0405022 |
| 2026-10-03 14:53 | Oct | 0.02256 | 40 | 880627 | 2687718 | 2763928 | 6961434 | 0.27 | 0 | 166 | 0.0407166 | 0.0443262 |
| 2026-10-03 14:53 | Oct | 0.02231 | 46 | 1007630 | 2818544 | 2894754 | 6830608 | 0.27 | 0 | 166 | 0.0407332 | 0.0448229 |
| 2026-10-04 12:58 | Oct | 0.02864 | 7 | 114577 | 480300 | 1074380 | 1287416 | 0.0866667 | 0 | 25 | 0.034118 | 0.0349162 |
| 2026-10-04 12:58 | Oct | 0.02827 | 14 | 183352 | 546735 | 1143275 | 1217897 | 0.0966667 | 0 | 25 | 0.034188 | 0.0353732 |
| 2026-10-04 14:25 | Oct | 0.03098 | 16 | 319900 | 1152391 | 3218159 | 203510 | 0.00333333 | 0 | 65 | 0.030581 | 0.0322789 |
| 2026-10-04 14:25 | Oct | 0.03089 | 18 | 332276 | 1164768 | 3230535 | 191134 | 0.00333333 | 0 | 65 | 0.030581 | 0.0323729 |
| 2026-11-05 06:21 | Nov | 0.02087 | -50 | 144210 | 240643 | 472641 | 2738185 | 0.0866667 | 0 | 16 | 0.0462963 | 0.0479157 |
| 2026-11-05 06:21 | Nov | 0.02082 | -49 | 144210 | 240643 | 472641 | 2738185 | 0.0866667 | 0 | 16 | 0.0462963 | 0.0480307 |
| 2026-11-05 06:21 | Nov | 0.0207 | -47 | 171835 | 268267 | 500266 | 2710561 | 0.0866667 | 0 | 16 | 0.0463177 | 0.0483092 |
| 2026-11-08 04:04 | Nov | 0.02458 | 4 | 129277 | 640901 | 966048 | 1701027 | 0 | 0 | 58 | 0.0389712 | 0.0406835 |
| 2026-11-08 04:04 | Nov | 0.02452 | 5 | 143482 | 655106 | 980252 | 1686823 | 0 | 0 | 68 | 0.0389712 | 0.040783 |
| 2026-11-08 04:04 | Nov | 0.02439 | 8 | 143482 | 655106 | 980252 | 1686823 | 0 | 0 | 68 | 0.0389712 | 0.0410004 |
| 2026-11-08 04:04 | Nov | 0.02427 | 10 | 143482 | 655106 | 980252 | 1686823 | 0 | 0 | 68 | 0.0389712 | 0.0412031 |
| 2026-11-10 10:15 | Nov | 0.02146 | -24 | 165652 | 170206 | 260632 | 2274537 | 0.75 | 0 | 5 | 0.0455996 | 0.0465983 |
| 2026-11-10 10:15 | Nov | 0.02138 | -22 | 165652 | 170206 | 260632 | 2274537 | 0.75 | 0 | 5 | 0.0455996 | 0.0467727 |
| 2026-11-12 19:59 | Nov | 0.01962 | -4 | 268536 | 849385 | 879920 | 849206 | 0.226667 | 0 | 43 | 0.0530223 | 0.0509684 |
| 2026-11-12 19:59 | Nov | 0.01968 | -3 | 269423 | 850272 | 880807 | 848319 | 0.216667 | 0 | 43 | 0.0529942 | 0.050813 |
| 2026-12-03 11:07 | Dec 1-18 | 0.01684 | 3 | 267747 | 300370 | 379690 | 671535 | 0.476667 | 0 | 10 | 0.0628536 | 0.0593824 |
| 2026-12-09 11:05 | Dec 1-18 | 0.02091 | 17 | 55645 | 356028 | 465260 | 152008 | 0.0766667 | 0 | 39 | 0.0468604 | 0.047824 |
| 2026-12-09 11:05 | Dec 1-18 | 0.02088 | 17 | 55645 | 356028 | 465260 | 152008 | 0.0766667 | 0 | 39 | 0.0468604 | 0.0478927 |
| 2026-12-09 11:05 | Dec 1-18 | 0.0208 | 19 | 67504 | 367888 | 477119 | 140148 | 0.0766667 | 0 | 49 | 0.0469263 | 0.0480769 |
| 2026-12-15 12:28 | Dec 1-18 | 0.00763 | 7 | 38503 | 99097 | 357544 | 52065 | 0.196667 | 0 | 13 | 0.13459 | 0.131062 |
| 2026-12-15 12:28 | Dec 1-18 | 0.00765 | 8 | 38782 | 99376 | 357823 | 51786 | 0.196667 | 0 | 13 | 0.13459 | 0.130719 |
| 2026-12-15 12:28 | Dec 1-18 | 0.00769 | 11 | 40680 | 101141 | 359685 | 49888 | 0.23 | 0 | 13 | 0.13459 | 0.130039 |
| 2026-12-15 12:28 | Dec 1-18 | 0.00773 | 13 | 42405 | 102941 | 361485 | 48089 | 0.21 | 0 | 13 | 0.13459 | 0.129366 |
| 2026-12-15 15:47 | Dec 1-18 | 0.00632 | 7 | 10197 | 15682 | 53291 | 42287 | 0.373333 | 0 | 6 | 0.162866 | 0.158228 |
| 2026-12-16 10:46 | Dec 1-18 | 0.00348 | 8 | 2114 | 6527 | 34599 | 7260 | 0.873333 | 0 | 7 | 0.297619 | 0.287356 |
| 2026-12-16 10:46 | Dec 1-18 | 0.00349 | 10 | 2136 | 6548 | 34621 | 7238 | 0.866667 | 0 | 7 | 0.297619 | 0.286533 |
| 2026-12-16 10:46 | Dec 1-18 | 0.00352 | 14 | 2136 | 6548 | 34621 | 7238 | 0.866667 | 0 | 7 | 0.297619 | 0.284091 |
| 2026-12-16 13:28 | Dec 1-18 | 0.00175 | -100 | 360 | 1900 | 35799 | 47627 | 0.946667 | 0.2 | 2 | 0.552486 | 0.571429 |
| 2026-12-16 14:21 | Dec 1-18 | 0.00159 | 53 | 3318 | 13861 | 33613 | 13439 | 0.806667 | 0 | 8 | 0.724638 | 0.628931 |
| 2026-12-16 17:40 | Dec 1-18 | 0.00161 | -0 | 2185 | 3676 | 6072 | 23646 | 0.936667 | 0 | 2 | 0.645161 | 0.621118 |
| 2026-12-16 17:40 | Dec 1-18 | 0.00163 | 6 | 4860 | 6352 | 8747 | 20970 | 0.936667 | 0 | 2 | 0.645161 | 0.613497 |
| 2026-12-16 17:40 | Dec 1-18 | 0.00164 | 9 | 4860 | 6352 | 8747 | 20970 | 0.936667 | 0 | 2 | 0.645161 | 0.609756 |
| 2026-12-16 17:40 | Dec 1-18 | 0.00167 | 18 | 5580 | 7072 | 9467 | 20251 | 0.936667 | 0 | 2 | 0.641026 | 0.598802 |
| 2026-12-16 20:49 | Dec 1-18 | 0.00152 | 13 | 1487 | 1806 | 3674 | 3457 | 0.98 | 0.2 | 2 | 0.680272 | 0.657895 |
| 2026-12-17 06:25 | Dec 1-18 | 0.00087 | -17 | 1721 | 5533 | 7124 | 53510 | 0.966667 | 0 | 2 | 1.08696 | 0.0114943 |
| 2026-12-17 06:33 | Dec 1-18 | 0.00076 | 52 | 3594 | 9161 | 34045 | 25064 | 0.896667 | 0 | 3 | 1.21951 | 0.0131579 |
| 2026-12-17 07:45 | Dec 1-18 | 0.000555 | 34 | 2648 | 5479 | 6836 | 949 | 0.913333 | 0 | 3 | 1.72414 | 0.018018 |
| 2026-12-17 07:45 | Dec 1-18 | 0.00051 | 81 | 2861 | 5693 | 7049 | 735 | 0.913333 | 0 | 3 | 1.72414 | 0.0196078 |
| 2026-12-17 08:00 | Dec 1-18 | 0.0006925 | 50 | 2433 | 5558 | 7784 | 4507 | 0.94 | 0 | 3 | 1.5625 | 0.0144404 |
| 2026-12-17 08:00 | Dec 1-18 | 0.0007 | 55 | 2433 | 5558 | 7784 | 4507 | 0.94 | 0 | 3 | 1.5625 | 0.0142857 |
| 2026-12-17 08:00 | Dec 1-18 | 0.000715 | 64 | 2433 | 5558 | 7784 | 4507 | 0.94 | 0 | 3 | 1.5625 | 0.013986 |
| 2026-12-17 08:00 | Dec 1-18 | 0.00073 | 73 | 2433 | 5558 | 7784 | 4507 | 0.94 | 0 | 3 | 1.5625 | 0.0136986 |
| 2026-12-17 08:00 | Dec 1-18 | 0.00076 | 90 | 2433 | 5558 | 7784 | 4507 | 0.94 | 0 | 3 | 1.5625 | 0.0131579 |
| 2026-12-17 08:33 | Dec 1-18 | 0.000425 | 173 | 956 | 3770 | 13544 | 103 | 0.853333 | 0 | 8 | 3.30601 | 0.0235294 |

## 2.1 Raggedness over the 1m before the entry: median over the coin's lots (turnover beside it)

| coin | set | turnover $ | e1s | e1m | flat | jmed_pct | jp90_pct | jmed_tk | jp90_tk | dist | tick % |
|---|---|---|---|---|---|---|---|---|---|---|---|
| LYNUSDT | focus | 49025 | 0.233333 | 0 | 0 | 0.0982496 | 0.164167 | 1 | 2.3 | 33 | 0.0466855 |
| PLAYUSDT | lowest | 66218 | 0.35 | 0 | 0 | 0.0582751 | 0.116686 | 1 | 2 | 58 | 0.0595948 |
| PTBUSDT | lowest | 37367 | 0.0333333 | 0 | 0 | 0.0164609 | 0.0671478 | 1 | 5 | 262.5 | 0.0151757 |
| SHELLUSDT | lowest | 127648 | 0.7 | 0 | 0 | 0.0325503 | 0.0785765 | 1 | 2 | 90.5 | 0.0329548 |
| TOWNSUSDT | lowest | 67889 | 0.533333 | 0 | 0 | 0.0712378 | 0.160712 | 1 | 2.5 | 60.5 | 0.0695413 |
| IRYSUSDT | highest | 2627421 | 0 | 0 | 0 | 0.0136877 | 0.0521778 | 1 | 4 | 451 | 0.0134905 |
| EDENUSDT | highest | 941710 | 0 | 0 | 0 | 0.0113594 | 0.0366871 | 1 | 3 | 324 | 0.011611 |
| EVAAUSDT | highest | 1327535 | 0 | 0 | 0 | 0.00380713 | 0.0287848 | 1 | 9 | 1059.5 | 0.00371997 |
| PIPPINUSDT | highest | 899657 | 0 | 0 | 0 | 0.049554 | 0.10247 | 1 | 2 | 87 | 0.0510465 |
| IOTXUSDT | highest | 1215573 | 0 | 0 | 0 | 0.0235377 | 0.0704423 | 1 | 3 | 177 | 0.0238125 |

## 2.2 Raggedness over the 5m before the entry: median over the coin's lots (turnover beside it)

| coin | set | turnover $ | e1s | e1m | flat | jmed_pct | jp90_pct | jmed_tk | jp90_tk | dist | tick % |
|---|---|---|---|---|---|---|---|---|---|---|---|
| LYNUSDT | focus | 136573 | 0.27 | 0 | 0 | 0.0987215 | 0.161871 | 1 | 2 | 13 | 0.0466855 |
| PLAYUSDT | lowest | 91716 | 0.436667 | 0 | 0 | 0.0577367 | 0.115115 | 1 | 2 | 11 | 0.0595948 |
| PTBUSDT | lowest | 149686 | 0.0266667 | 0 | 0 | 0.0242446 | 0.0679342 | 2 | 5 | 142 | 0.0151757 |
| SHELLUSDT | lowest | 150235 | 0.586667 | 0 | 0 | 0.0322743 | 0.0717402 | 1 | 2 | 11 | 0.0329548 |
| TOWNSUSDT | lowest | 152557 | 0.55 | 0 | 0 | 0.0722022 | 0.144551 | 1 | 3 | 17 | 0.0695413 |
| IRYSUSDT | highest | 8171165 | 0 | 0 | 0 | 0.0140583 | 0.0525876 | 1 | 3.5 | 232 | 0.0134905 |
| EDENUSDT | highest | 4974814 | 0 | 0 | 0 | 0.0112408 | 0.0358916 | 1 | 3 | 177.5 | 0.011611 |
| EVAAUSDT | highest | 3422474 | 0 | 0 | 0 | 0.00385406 | 0.0229678 | 1 | 7.5 | 406.5 | 0.00371997 |
| PIPPINUSDT | highest | 3112808 | 0 | 0 | 0 | 0.0499251 | 0.0532765 | 1 | 1 | 43 | 0.0510465 |
| IOTXUSDT | highest | 3093233 | 0 | 0 | 0 | 0.0238382 | 0.0494254 | 1 | 2 | 52.5 | 0.0238125 |

## 2.3 Raggedness over the 15m before the entry: median over the coin's lots (turnover beside it)

| coin | set | turnover $ | e1s | e1m | flat | jmed_pct | jp90_pct | jmed_tk | jp90_tk | dist | tick % |
|---|---|---|---|---|---|---|---|---|---|---|---|
| LYNUSDT | focus | 358754 | 0.483333 | 0 | 0 | 0.0978819 | 0.161366 | 1 | 2 | 8.5 | 0.0466855 |
| PLAYUSDT | lowest | 327121 | 0.391111 | 0 | 0 | 0.0575871 | 0.115808 | 1 | 2 | 14 | 0.0595948 |
| PTBUSDT | lowest | 648490 | 0.0988889 | 0 | 0 | 0.0242881 | 0.0735551 | 2 | 6 | 160 | 0.0151757 |
| SHELLUSDT | lowest | 208215 | 0.617778 | 0 | 0 | 0.0317566 | 0.0651922 | 1 | 2 | 6 | 0.0329548 |
| TOWNSUSDT | lowest | 359097 | 0.435 | 0 | 0 | 0.0720721 | 0.143113 | 1 | 2 | 16 | 0.0695413 |
| IRYSUSDT | highest | 28178401 | 0 | 0 | 0 | 0.0146738 | 0.0541092 | 1 | 3 | 94 | 0.0134905 |
| EDENUSDT | highest | 9524476 | 0.00222222 | 0 | 0 | 0.011444 | 0.0360881 | 1 | 3 | 102 | 0.011611 |
| EVAAUSDT | highest | 7971760 | 0 | 0 | 0 | 0.00385671 | 0.0223476 | 1 | 7 | 331 | 0.00371997 |
| PIPPINUSDT | highest | 10976650 | 0.00111111 | 0 | 0 | 0.0500501 | 0.0526039 | 1 | 1 | 45 | 0.0510465 |
| IOTXUSDT | highest | 7523715 | 0.00166667 | 0 | 0 | 0.0241907 | 0.0500768 | 1 | 2 | 38.5 | 0.0238125 |

## 3 Detector curve per measure and bar (a LABEL, nothing removed): lots labelled / lots · coins with at least one labelled lot / coins (coins whose every lot is labelled) · net $ of the labelled lots · LYNUSDT labelled / its lots


### turnover, $ traded (`to`): labelled when the value is below the bar

| window | bar | Oct | Nov | Dec 1-18 | all |
|---|---|---|---|---|---|
| 1m | 1000 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 2/373 lots · 1/42 coins (0 whole) · 72 $ · LYN 2/29 | 2/1681 lots · 1/83 coins (0 whole) · 72 $ · LYN 2/50 |
| 1m | 2000 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 4/373 lots · 1/42 coins (0 whole) · 68 $ · LYN 4/29 | 4/1681 lots · 1/83 coins (0 whole) · 68 $ · LYN 4/50 |
| 1m | 5000 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 19/373 lots · 1/42 coins (0 whole) · 668 $ · LYN 19/29 | 19/1681 lots · 1/83 coins (0 whole) · 668 $ · LYN 19/50 |
| 1m | 10000 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 21/373 lots · 2/42 coins (0 whole) · 696 $ · LYN 20/29 | 21/1681 lots · 2/83 coins (0 whole) · 696 $ · LYN 20/50 |
| 1m | 20000 | 4/731 lots · 1/46 coins (0 whole) · -27 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 22/373 lots · 2/42 coins (0 whole) · 703 $ · LYN 21/29 | 26/1681 lots · 3/83 coins (0 whole) · 676 $ · LYN 21/50 |
| 1m | 50000 | 23/731 lots · 4/46 coins (2 whole) · 110 $ · LYN 0/10 | 3/577 lots · 2/39 coins (0 whole) · 3 $ · LYN 0/11 | 32/373 lots · 5/42 coins (1 whole) · 783 $ · LYN 25/29 | 58/1681 lots · 11/83 coins (3 whole) · 896 $ · LYN 25/50 |
| 1m | 100000 | 66/731 lots · 17/46 coins (5 whole) · 445 $ · LYN 0/10 | 30/577 lots · 11/39 coins (2 whole) · -213 $ · LYN 0/11 | 65/373 lots · 20/42 coins (6 whole) · 616 $ · LYN 28/29 | 161/1681 lots · 36/83 coins (6 whole) · 848 $ · LYN 28/50 |
| 1m | 200000 | 146/731 lots · 29/46 coins (10 whole) · 1047 $ · LYN 3/10 | 104/577 lots · 20/39 coins (6 whole) · 2 $ · LYN 9/11 | 124/373 lots · 29/42 coins (12 whole) · 650 $ · LYN 28/29 | 374/1681 lots · 55/83 coins (14 whole) · 1699 $ · LYN 40/50 |
| 1m | 500000 | 355/731 lots · 43/46 coins (20 whole) · 2223 $ · LYN 8/10 | 287/577 lots · 33/39 coins (16 whole) · 897 $ · LYN 11/11 | 241/373 lots · 36/42 coins (22 whole) · 1509 $ · LYN 29/29 | 883/1681 lots · 73/83 coins (32 whole) · 4629 $ · LYN 48/50 |
| 1m | 1e+06 | 542/731 lots · 46/46 coins (34 whole) · 3260 $ · LYN 9/10 | 452/577 lots · 37/39 coins (25 whole) · 2052 $ · LYN 11/11 | 314/373 lots · 40/42 coins (32 whole) · 2321 $ · LYN 29/29 | 1308/1681 lots · 80/83 coins (52 whole) · 7633 $ · LYN 49/50 |
| 5m | 1000 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 0/373 lots · 0/42 coins (0 whole) · 0 $ · LYN 0/29 | 0/1681 lots · 0/83 coins (0 whole) · 0 $ · LYN 0/50 |
| 5m | 2000 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 2/373 lots · 1/42 coins (0 whole) · -87 $ · LYN 2/29 | 2/1681 lots · 1/83 coins (0 whole) · -87 $ · LYN 2/50 |
| 5m | 5000 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 4/373 lots · 1/42 coins (0 whole) · 85 $ · LYN 4/29 | 4/1681 lots · 1/83 coins (0 whole) · 85 $ · LYN 4/50 |
| 5m | 10000 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 19/373 lots · 1/42 coins (0 whole) · 632 $ · LYN 19/29 | 19/1681 lots · 1/83 coins (0 whole) · 632 $ · LYN 19/50 |
| 5m | 20000 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 21/373 lots · 1/42 coins (0 whole) · 692 $ · LYN 21/29 | 21/1681 lots · 1/83 coins (0 whole) · 692 $ · LYN 21/50 |
| 5m | 50000 | 2/731 lots · 2/46 coins (0 whole) · 9 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 22/373 lots · 2/42 coins (0 whole) · 703 $ · LYN 21/29 | 24/1681 lots · 4/83 coins (0 whole) · 712 $ · LYN 21/50 |
| 5m | 100000 | 17/731 lots · 7/46 coins (0 whole) · 86 $ · LYN 0/10 | 3/577 lots · 2/39 coins (0 whole) · -77 $ · LYN 0/11 | 36/373 lots · 7/42 coins (2 whole) · 586 $ · LYN 23/29 | 56/1681 lots · 16/83 coins (1 whole) · 596 $ · LYN 23/50 |
| 5m | 200000 | 49/731 lots · 15/46 coins (2 whole) · 388 $ · LYN 0/10 | 30/577 lots · 15/39 coins (3 whole) · -66 $ · LYN 2/11 | 71/373 lots · 17/42 coins (7 whole) · 641 $ · LYN 25/29 | 150/1681 lots · 36/83 coins (5 whole) · 963 $ · LYN 27/50 |
| 5m | 500000 | 158/731 lots · 34/46 coins (10 whole) · 1132 $ · LYN 2/10 | 116/577 lots · 23/39 coins (7 whole) · -304 $ · LYN 5/11 | 141/373 lots · 30/42 coins (15 whole) · 853 $ · LYN 29/29 | 415/1681 lots · 60/83 coins (13 whole) · 1681 $ · LYN 36/50 |
| 5m | 1e+06 | 268/731 lots · 42/46 coins (14 whole) · 1833 $ · LYN 6/10 | 252/577 lots · 29/39 coins (10 whole) · 724 $ · LYN 11/11 | 211/373 lots · 36/42 coins (23 whole) · 1314 $ · LYN 29/29 | 731/1681 lots · 71/83 coins (23 whole) · 3871 $ · LYN 46/50 |
| 15m | 1000 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 0/373 lots · 0/42 coins (0 whole) · 0 $ · LYN 0/29 | 0/1681 lots · 0/83 coins (0 whole) · 0 $ · LYN 0/50 |
| 15m | 2000 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 0/373 lots · 0/42 coins (0 whole) · 0 $ · LYN 0/29 | 0/1681 lots · 0/83 coins (0 whole) · 0 $ · LYN 0/50 |
| 15m | 5000 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 1/373 lots · 1/42 coins (0 whole) · 13 $ · LYN 1/29 | 1/1681 lots · 1/83 coins (0 whole) · 13 $ · LYN 1/50 |
| 15m | 10000 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 13/373 lots · 1/42 coins (0 whole) · 475 $ · LYN 13/29 | 13/1681 lots · 1/83 coins (0 whole) · 475 $ · LYN 13/50 |
| 15m | 20000 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 14/373 lots · 1/42 coins (0 whole) · 647 $ · LYN 14/29 | 14/1681 lots · 1/83 coins (0 whole) · 647 $ · LYN 14/50 |
| 15m | 50000 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 20/373 lots · 1/42 coins (0 whole) · 685 $ · LYN 20/29 | 20/1681 lots · 1/83 coins (0 whole) · 685 $ · LYN 20/50 |
| 15m | 100000 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 24/373 lots · 3/42 coins (0 whole) · 721 $ · LYN 21/29 | 24/1681 lots · 3/83 coins (0 whole) · 721 $ · LYN 21/50 |
| 15m | 200000 | 17/731 lots · 7/46 coins (0 whole) · 158 $ · LYN 0/10 | 8/577 lots · 5/39 coins (1 whole) · -50 $ · LYN 0/11 | 39/373 lots · 10/42 coins (2 whole) · 747 $ · LYN 21/29 | 64/1681 lots · 20/83 coins (1 whole) · 854 $ · LYN 21/50 |
| 15m | 500000 | 62/731 lots · 20/46 coins (4 whole) · 542 $ · LYN 0/10 | 55/577 lots · 18/39 coins (3 whole) · -58 $ · LYN 4/11 | 97/373 lots · 21/42 coins (10 whole) · 721 $ · LYN 29/29 | 214/1681 lots · 47/83 coins (6 whole) · 1204 $ · LYN 33/50 |
| 15m | 1e+06 | 150/731 lots · 33/46 coins (11 whole) · 1134 $ · LYN 1/10 | 132/577 lots · 24/39 coins (8 whole) · -136 $ · LYN 11/11 | 132/373 lots · 29/42 coins (16 whole) · 735 $ · LYN 29/29 | 414/1681 lots · 60/83 coins (15 whole) · 1733 $ · LYN 41/50 |
| hold | 1000 | 12/731 lots · 7/46 coins (0 whole) · 1 $ · LYN 0/10 | 9/577 lots · 6/39 coins (0 whole) · -3 $ · LYN 0/11 | 7/373 lots · 4/42 coins (0 whole) · 288 $ · LYN 3/29 | 28/1681 lots · 15/83 coins (0 whole) · 286 $ · LYN 3/50 |
| hold | 2000 | 14/731 lots · 7/46 coins (0 whole) · -2 $ · LYN 0/10 | 12/577 lots · 6/39 coins (0 whole) · -6 $ · LYN 0/11 | 8/373 lots · 4/42 coins (0 whole) · 288 $ · LYN 3/29 | 34/1681 lots · 15/83 coins (0 whole) · 280 $ · LYN 3/50 |
| hold | 5000 | 14/731 lots · 7/46 coins (0 whole) · -2 $ · LYN 0/10 | 13/577 lots · 6/39 coins (0 whole) · -6 $ · LYN 0/11 | 16/373 lots · 6/42 coins (0 whole) · 633 $ · LYN 9/29 | 43/1681 lots · 17/83 coins (0 whole) · 625 $ · LYN 9/50 |
| hold | 10000 | 20/731 lots · 9/46 coins (0 whole) · 2 $ · LYN 0/10 | 15/577 lots · 8/39 coins (0 whole) · -1 $ · LYN 0/11 | 19/373 lots · 6/42 coins (0 whole) · 665 $ · LYN 12/29 | 54/1681 lots · 20/83 coins (0 whole) · 666 $ · LYN 12/50 |
| hold | 20000 | 26/731 lots · 10/46 coins (0 whole) · 18 $ · LYN 0/10 | 16/577 lots · 9/39 coins (0 whole) · 0 $ · LYN 0/11 | 21/373 lots · 7/42 coins (0 whole) · 719 $ · LYN 13/29 | 63/1681 lots · 23/83 coins (0 whole) · 738 $ · LYN 13/50 |
| hold | 50000 | 43/731 lots · 13/46 coins (0 whole) · 70 $ · LYN 0/10 | 26/577 lots · 12/39 coins (0 whole) · 4 $ · LYN 0/11 | 33/373 lots · 7/42 coins (0 whole) · 743 $ · LYN 22/29 | 102/1681 lots · 28/83 coins (0 whole) · 818 $ · LYN 22/50 |
| hold | 100000 | 57/731 lots · 16/46 coins (0 whole) · 195 $ · LYN 0/10 | 36/577 lots · 13/39 coins (0 whole) · 46 $ · LYN 0/11 | 47/373 lots · 10/42 coins (1 whole) · 870 $ · LYN 25/29 | 140/1681 lots · 33/83 coins (0 whole) · 1111 $ · LYN 25/50 |
| hold | 200000 | 70/731 lots · 21/46 coins (1 whole) · 327 $ · LYN 1/10 | 53/577 lots · 19/39 coins (0 whole) · 259 $ · LYN 0/11 | 63/373 lots · 13/42 coins (2 whole) · 1051 $ · LYN 28/29 | 186/1681 lots · 41/83 coins (1 whole) · 1637 $ · LYN 29/50 |
| hold | 500000 | 143/731 lots · 32/46 coins (7 whole) · 1481 $ · LYN 3/10 | 89/577 lots · 23/39 coins (2 whole) · 679 $ · LYN 0/11 | 100/373 lots · 22/42 coins (8 whole) · 1496 $ · LYN 28/29 | 332/1681 lots · 54/83 coins (7 whole) · 3656 $ · LYN 31/50 |
| hold | 1e+06 | 244/731 lots · 39/46 coins (11 whole) · 2734 $ · LYN 5/10 | 161/577 lots · 29/39 coins (6 whole) · 1666 $ · LYN 2/11 | 142/373 lots · 28/42 coins (15 whole) · 2010 $ · LYN 29/29 | 547/1681 lots · 66/83 coins (17 whole) · 6410 $ · LYN 36/50 |

### share of 1-s bins with no print (`e1s`): labelled when the value is at least the bar

| window | bar | Oct | Nov | Dec 1-18 | all |
|---|---|---|---|---|---|
| 1m | 0.5 | 17/731 lots · 8/46 coins (0 whole) · 224 $ · LYN 0/10 | 6/577 lots · 4/39 coins (1 whole) · -59 $ · LYN 2/11 | 40/373 lots · 8/42 coins (3 whole) · 582 $ · LYN 20/29 | 63/1681 lots · 18/83 coins (1 whole) · 747 $ · LYN 22/50 |
| 1m | 0.75 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 20/373 lots · 1/42 coins (0 whole) · 685 $ · LYN 20/29 | 20/1681 lots · 1/83 coins (0 whole) · 685 $ · LYN 20/50 |
| 1m | 0.9 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 14/373 lots · 1/42 coins (0 whole) · 321 $ · LYN 14/29 | 14/1681 lots · 1/83 coins (0 whole) · 321 $ · LYN 14/50 |
| 1m | 0.95 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 3/373 lots · 1/42 coins (0 whole) · -105 $ · LYN 3/29 | 3/1681 lots · 1/83 coins (0 whole) · -105 $ · LYN 3/50 |
| 5m | 0.5 | 27/731 lots · 9/46 coins (1 whole) · 425 $ · LYN 0/10 | 10/577 lots · 6/39 coins (1 whole) · -100 $ · LYN 2/11 | 48/373 lots · 10/42 coins (4 whole) · 617 $ · LYN 20/29 | 85/1681 lots · 23/83 coins (3 whole) · 943 $ · LYN 22/50 |
| 5m | 0.75 | 4/731 lots · 2/46 coins (0 whole) · 46 $ · LYN 0/10 | 2/577 lots · 1/39 coins (0 whole) · -46 $ · LYN 2/11 | 20/373 lots · 1/42 coins (0 whole) · 685 $ · LYN 20/29 | 26/1681 lots · 3/83 coins (0 whole) · 685 $ · LYN 22/50 |
| 5m | 0.9 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 14/373 lots · 1/42 coins (0 whole) · 374 $ · LYN 14/29 | 14/1681 lots · 1/83 coins (0 whole) · 374 $ · LYN 14/50 |
| 5m | 0.95 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 2/373 lots · 1/42 coins (0 whole) · -4 $ · LYN 2/29 | 2/1681 lots · 1/83 coins (0 whole) · -4 $ · LYN 2/50 |
| 15m | 0.5 | 34/731 lots · 11/46 coins (2 whole) · 385 $ · LYN 0/10 | 19/577 lots · 9/39 coins (2 whole) · -66 $ · LYN 2/11 | 48/373 lots · 11/42 coins (5 whole) · 668 $ · LYN 21/29 | 101/1681 lots · 29/83 coins (6 whole) · 987 $ · LYN 23/50 |
| 15m | 0.75 | 11/731 lots · 3/46 coins (0 whole) · 177 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 21/373 lots · 2/42 coins (0 whole) · 717 $ · LYN 20/29 | 32/1681 lots · 5/83 coins (0 whole) · 894 $ · LYN 20/50 |
| 15m | 0.9 | 8/731 lots · 1/46 coins (0 whole) · 140 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 15/373 lots · 1/42 coins (0 whole) · 427 $ · LYN 15/29 | 23/1681 lots · 2/83 coins (0 whole) · 567 $ · LYN 15/50 |
| 15m | 0.95 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 2/373 lots · 1/42 coins (0 whole) · -4 $ · LYN 2/29 | 2/1681 lots · 1/83 coins (0 whole) · -4 $ · LYN 2/50 |

### share of 1-min bins with no print (`e1m`): labelled when the value is at least the bar

| window | bar | Oct | Nov | Dec 1-18 | all |
|---|---|---|---|---|---|
| 1m | 0.1 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 0/373 lots · 0/42 coins (0 whole) · 0 $ · LYN 0/29 | 0/1681 lots · 0/83 coins (0 whole) · 0 $ · LYN 0/50 |
| 1m | 0.25 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 0/373 lots · 0/42 coins (0 whole) · 0 $ · LYN 0/29 | 0/1681 lots · 0/83 coins (0 whole) · 0 $ · LYN 0/50 |
| 1m | 0.5 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 0/373 lots · 0/42 coins (0 whole) · 0 $ · LYN 0/29 | 0/1681 lots · 0/83 coins (0 whole) · 0 $ · LYN 0/50 |
| 1m | 0.75 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 0/373 lots · 0/42 coins (0 whole) · 0 $ · LYN 0/29 | 0/1681 lots · 0/83 coins (0 whole) · 0 $ · LYN 0/50 |
| 5m | 0.1 | 8/731 lots · 1/46 coins (0 whole) · 140 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 2/373 lots · 1/42 coins (0 whole) · -87 $ · LYN 2/29 | 10/1681 lots · 2/83 coins (0 whole) · 53 $ · LYN 2/50 |
| 5m | 0.25 | 8/731 lots · 1/46 coins (0 whole) · 140 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 0/373 lots · 0/42 coins (0 whole) · 0 $ · LYN 0/29 | 8/1681 lots · 1/83 coins (0 whole) · 140 $ · LYN 0/50 |
| 5m | 0.5 | 8/731 lots · 1/46 coins (0 whole) · 140 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 0/373 lots · 0/42 coins (0 whole) · 0 $ · LYN 0/29 | 8/1681 lots · 1/83 coins (0 whole) · 140 $ · LYN 0/50 |
| 5m | 0.75 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 0/373 lots · 0/42 coins (0 whole) · 0 $ · LYN 0/29 | 0/1681 lots · 0/83 coins (0 whole) · 0 $ · LYN 0/50 |
| 15m | 0.1 | 9/731 lots · 1/46 coins (0 whole) · 153 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 1/373 lots · 1/42 coins (0 whole) · 13 $ · LYN 1/29 | 10/1681 lots · 2/83 coins (0 whole) · 166 $ · LYN 1/50 |
| 15m | 0.25 | 8/731 lots · 1/46 coins (0 whole) · 140 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 0/373 lots · 0/42 coins (0 whole) · 0 $ · LYN 0/29 | 8/1681 lots · 1/83 coins (0 whole) · 140 $ · LYN 0/50 |
| 15m | 0.5 | 8/731 lots · 1/46 coins (0 whole) · 140 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 0/373 lots · 0/42 coins (0 whole) · 0 $ · LYN 0/29 | 8/1681 lots · 1/83 coins (0 whole) · 140 $ · LYN 0/50 |
| 15m | 0.75 | 8/731 lots · 1/46 coins (0 whole) · 140 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 0/373 lots · 0/42 coins (0 whole) · 0 $ · LYN 0/29 | 8/1681 lots · 1/83 coins (0 whole) · 140 $ · LYN 0/50 |

### share of 1-min bins with prints that have high = low (`flat`): labelled when the value is at least the bar

| window | bar | Oct | Nov | Dec 1-18 | all |
|---|---|---|---|---|---|
| 1m | 0.25 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 0/373 lots · 0/42 coins (0 whole) · 0 $ · LYN 0/29 | 0/1681 lots · 0/83 coins (0 whole) · 0 $ · LYN 0/50 |
| 1m | 0.5 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 0/373 lots · 0/42 coins (0 whole) · 0 $ · LYN 0/29 | 0/1681 lots · 0/83 coins (0 whole) · 0 $ · LYN 0/50 |
| 1m | 0.75 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 0/373 lots · 0/42 coins (0 whole) · 0 $ · LYN 0/29 | 0/1681 lots · 0/83 coins (0 whole) · 0 $ · LYN 0/50 |
| 1m | 0.9 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 0/373 lots · 0/42 coins (0 whole) · 0 $ · LYN 0/29 | 0/1681 lots · 0/83 coins (0 whole) · 0 $ · LYN 0/50 |
| 5m | 0.25 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 2/373 lots · 1/42 coins (0 whole) · -4 $ · LYN 2/29 | 2/1681 lots · 1/83 coins (0 whole) · -4 $ · LYN 2/50 |
| 5m | 0.5 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 0/373 lots · 0/42 coins (0 whole) · 0 $ · LYN 0/29 | 0/1681 lots · 0/83 coins (0 whole) · 0 $ · LYN 0/50 |
| 5m | 0.75 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 0/373 lots · 0/42 coins (0 whole) · 0 $ · LYN 0/29 | 0/1681 lots · 0/83 coins (0 whole) · 0 $ · LYN 0/50 |
| 5m | 0.9 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 0/373 lots · 0/42 coins (0 whole) · 0 $ · LYN 0/29 | 0/1681 lots · 0/83 coins (0 whole) · 0 $ · LYN 0/50 |
| 15m | 0.25 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 10/373 lots · 1/42 coins (0 whole) · 494 $ · LYN 10/29 | 10/1681 lots · 1/83 coins (0 whole) · 494 $ · LYN 10/50 |
| 15m | 0.5 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 1/373 lots · 1/42 coins (0 whole) · -17 $ · LYN 1/29 | 1/1681 lots · 1/83 coins (0 whole) · -17 $ · LYN 1/50 |
| 15m | 0.75 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 0/373 lots · 0/42 coins (0 whole) · 0 $ · LYN 0/29 | 0/1681 lots · 0/83 coins (0 whole) · 0 $ · LYN 0/50 |
| 15m | 0.9 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 0/373 lots · 0/42 coins (0 whole) · 0 $ · LYN 0/29 | 0/1681 lots · 0/83 coins (0 whole) · 0 $ · LYN 0/50 |

### median jump between consecutive distinct print prices, % of price (`jmed_pct`): labelled when the value is at least the bar

| window | bar | Oct | Nov | Dec 1-18 | all |
|---|---|---|---|---|---|
| 1m | 0.02 | 154/731 lots · 21/46 coins (16 whole) · 1343 $ · LYN 10/10 | 282/577 lots · 25/39 coins (20 whole) · 2298 $ · LYN 11/11 | 172/373 lots · 24/42 coins (21 whole) · 1332 $ · LYN 29/29 | 608/1681 lots · 53/83 coins (32 whole) · 4973 $ · LYN 50/50 |
| 1m | 0.05 | 42/731 lots · 6/46 coins (4 whole) · 318 $ · LYN 0/10 | 91/577 lots · 9/39 coins (2 whole) · 514 $ · LYN 2/11 | 53/373 lots · 7/42 coins (4 whole) · 982 $ · LYN 26/29 | 186/1681 lots · 19/83 coins (5 whole) · 1815 $ · LYN 28/50 |
| 1m | 0.1 | 11/731 lots · 2/46 coins (0 whole) · 37 $ · LYN 0/10 | 18/577 lots · 2/39 coins (0 whole) · -89 $ · LYN 0/11 | 34/373 lots · 3/42 coins (1 whole) · 701 $ · LYN 25/29 | 63/1681 lots · 7/83 coins (0 whole) · 649 $ · LYN 25/50 |
| 1m | 0.2 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 2/577 lots · 1/39 coins (0 whole) · 27 $ · LYN 0/11 | 20/373 lots · 1/42 coins (0 whole) · 685 $ · LYN 20/29 | 22/1681 lots · 2/83 coins (0 whole) · 712 $ · LYN 20/50 |
| 5m | 0.02 | 160/731 lots · 21/46 coins (16 whole) · 1357 $ · LYN 10/10 | 282/577 lots · 24/39 coins (20 whole) · 2294 $ · LYN 11/11 | 173/373 lots · 24/42 coins (21 whole) · 1342 $ · LYN 29/29 | 615/1681 lots · 52/83 coins (32 whole) · 4994 $ · LYN 50/50 |
| 5m | 0.05 | 42/731 lots · 6/46 coins (4 whole) · 318 $ · LYN 0/10 | 92/577 lots · 9/39 coins (2 whole) · 565 $ · LYN 2/11 | 53/373 lots · 7/42 coins (4 whole) · 982 $ · LYN 26/29 | 187/1681 lots · 19/83 coins (5 whole) · 1866 $ · LYN 28/50 |
| 5m | 0.1 | 10/731 lots · 2/46 coins (0 whole) · 31 $ · LYN 0/10 | 19/577 lots · 2/39 coins (0 whole) · -68 $ · LYN 0/11 | 34/373 lots · 3/42 coins (1 whole) · 701 $ · LYN 25/29 | 63/1681 lots · 7/83 coins (0 whole) · 664 $ · LYN 25/50 |
| 5m | 0.2 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 2/577 lots · 1/39 coins (0 whole) · 27 $ · LYN 0/11 | 20/373 lots · 1/42 coins (0 whole) · 685 $ · LYN 20/29 | 22/1681 lots · 2/83 coins (0 whole) · 712 $ · LYN 20/50 |
| 15m | 0.02 | 164/731 lots · 21/46 coins (16 whole) · 1363 $ · LYN 10/10 | 282/577 lots · 24/39 coins (20 whole) · 2294 $ · LYN 11/11 | 175/373 lots · 25/42 coins (21 whole) · 1473 $ · LYN 29/29 | 621/1681 lots · 53/83 coins (32 whole) · 5131 $ · LYN 50/50 |
| 15m | 0.05 | 42/731 lots · 6/46 coins (4 whole) · 318 $ · LYN 0/10 | 93/577 lots · 9/39 coins (2 whole) · 452 $ · LYN 2/11 | 53/373 lots · 7/42 coins (4 whole) · 982 $ · LYN 26/29 | 188/1681 lots · 19/83 coins (5 whole) · 1752 $ · LYN 28/50 |
| 15m | 0.1 | 11/731 lots · 2/46 coins (0 whole) · 43 $ · LYN 0/10 | 18/577 lots · 2/39 coins (0 whole) · -89 $ · LYN 0/11 | 34/373 lots · 3/42 coins (1 whole) · 701 $ · LYN 25/29 | 63/1681 lots · 7/83 coins (0 whole) · 654 $ · LYN 25/50 |
| 15m | 0.2 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 2/577 lots · 1/39 coins (0 whole) · 27 $ · LYN 0/11 | 20/373 lots · 1/42 coins (0 whole) · 685 $ · LYN 20/29 | 22/1681 lots · 2/83 coins (0 whole) · 712 $ · LYN 20/50 |

### p90 jump between consecutive distinct print prices, % of price (`jp90_pct`): labelled when the value is at least the bar

| window | bar | Oct | Nov | Dec 1-18 | all |
|---|---|---|---|---|---|
| 1m | 0.1 | 98/731 lots · 20/46 coins (6 whole) · 1292 $ · LYN 6/10 | 150/577 lots · 24/39 coins (2 whole) · 1600 $ · LYN 2/11 | 120/373 lots · 26/42 coins (11 whole) · 1466 $ · LYN 29/29 | 368/1681 lots · 51/83 coins (9 whole) · 4358 $ · LYN 37/50 |
| 1m | 0.2 | 28/731 lots · 8/46 coins (0 whole) · 353 $ · LYN 0/10 | 35/577 lots · 10/39 coins (0 whole) · 725 $ · LYN 0/11 | 47/373 lots · 10/42 coins (2 whole) · 978 $ · LYN 24/29 | 110/1681 lots · 24/83 coins (0 whole) · 2056 $ · LYN 24/50 |
| 1m | 0.5 | 7/731 lots · 3/46 coins (0 whole) · 116 $ · LYN 0/10 | 13/577 lots · 6/39 coins (0 whole) · 321 $ · LYN 0/11 | 24/373 lots · 3/42 coins (0 whole) · 771 $ · LYN 20/29 | 44/1681 lots · 12/83 coins (0 whole) · 1209 $ · LYN 20/50 |
| 1m | 1 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 5/577 lots · 3/39 coins (0 whole) · 180 $ · LYN 0/11 | 19/373 lots · 3/42 coins (0 whole) · 708 $ · LYN 16/29 | 24/1681 lots · 6/83 coins (0 whole) · 888 $ · LYN 16/50 |
| 5m | 0.1 | 88/731 lots · 19/46 coins (7 whole) · 957 $ · LYN 4/10 | 97/577 lots · 16/39 coins (2 whole) · 1333 $ · LYN 2/11 | 100/373 lots · 22/42 coins (10 whole) · 1256 $ · LYN 29/29 | 285/1681 lots · 45/83 coins (10 whole) · 3545 $ · LYN 35/50 |
| 5m | 0.2 | 21/731 lots · 6/46 coins (0 whole) · 274 $ · LYN 0/10 | 19/577 lots · 6/39 coins (0 whole) · 441 $ · LYN 0/11 | 34/373 lots · 4/42 coins (1 whole) · 690 $ · LYN 24/29 | 74/1681 lots · 14/83 coins (0 whole) · 1405 $ · LYN 24/50 |
| 5m | 0.5 | 1/731 lots · 1/46 coins (0 whole) · 33 $ · LYN 0/10 | 6/577 lots · 2/39 coins (0 whole) · 117 $ · LYN 0/11 | 20/373 lots · 1/42 coins (0 whole) · 685 $ · LYN 20/29 | 27/1681 lots · 4/83 coins (0 whole) · 836 $ · LYN 20/50 |
| 5m | 1 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 2/577 lots · 2/39 coins (0 whole) · 63 $ · LYN 0/11 | 17/373 lots · 1/42 coins (0 whole) · 653 $ · LYN 17/29 | 19/1681 lots · 3/83 coins (0 whole) · 716 $ · LYN 17/50 |
| 15m | 0.1 | 74/731 lots · 16/46 coins (5 whole) · 753 $ · LYN 3/10 | 72/577 lots · 11/39 coins (1 whole) · 713 $ · LYN 2/11 | 79/373 lots · 18/42 coins (9 whole) · 1096 $ · LYN 29/29 | 225/1681 lots · 36/83 coins (8 whole) · 2562 $ · LYN 34/50 |
| 15m | 0.2 | 11/731 lots · 2/46 coins (0 whole) · 43 $ · LYN 0/10 | 10/577 lots · 3/39 coins (0 whole) · 240 $ · LYN 0/11 | 28/373 lots · 2/42 coins (0 whole) · 778 $ · LYN 24/29 | 49/1681 lots · 7/83 coins (0 whole) · 1060 $ · LYN 24/50 |
| 15m | 0.5 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 1/577 lots · 1/39 coins (0 whole) · 45 $ · LYN 0/11 | 20/373 lots · 1/42 coins (0 whole) · 685 $ · LYN 20/29 | 21/1681 lots · 2/83 coins (0 whole) · 730 $ · LYN 20/50 |
| 15m | 1 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 17/373 lots · 1/42 coins (0 whole) · 653 $ · LYN 17/29 | 17/1681 lots · 1/83 coins (0 whole) · 653 $ · LYN 17/50 |

### median jump between consecutive distinct print prices, ticks (`jmed_tk`): labelled when the value is at least the bar

| window | bar | Oct | Nov | Dec 1-18 | all |
|---|---|---|---|---|---|
| 1m | 2 | 300/731 lots · 9/46 coins (3 whole) · 2475 $ · LYN 0/10 | 171/577 lots · 8/39 coins (2 whole) · 608 $ · LYN 0/11 | 45/373 lots · 10/42 coins (5 whole) · 164 $ · LYN 10/29 | 516/1681 lots · 18/83 coins (3 whole) · 3247 $ · LYN 10/50 |
| 1m | 5 | 92/731 lots · 4/46 coins (1 whole) · 909 $ · LYN 0/10 | 103/577 lots · 5/39 coins (2 whole) · 755 $ · LYN 0/11 | 34/373 lots · 5/42 coins (2 whole) · 773 $ · LYN 10/29 | 229/1681 lots · 9/83 coins (1 whole) · 2437 $ · LYN 10/50 |
| 1m | 10 | 73/731 lots · 2/46 coins (1 whole) · 722 $ · LYN 0/10 | 99/577 lots · 4/39 coins (1 whole) · 730 $ · LYN 0/11 | 22/373 lots · 3/42 coins (0 whole) · 784 $ · LYN 10/29 | 194/1681 lots · 6/83 coins (0 whole) · 2236 $ · LYN 10/50 |
| 1m | 20 | 1/731 lots · 1/46 coins (0 whole) · 36 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 10/373 lots · 1/42 coins (0 whole) · 654 $ · LYN 10/29 | 11/1681 lots · 2/83 coins (0 whole) · 690 $ · LYN 10/50 |
| 5m | 2 | 309/731 lots · 10/46 coins (3 whole) · 2425 $ · LYN 0/10 | 167/577 lots · 7/39 coins (2 whole) · 481 $ · LYN 0/11 | 45/373 lots · 10/42 coins (5 whole) · 164 $ · LYN 10/29 | 521/1681 lots · 18/83 coins (3 whole) · 3070 $ · LYN 10/50 |
| 5m | 5 | 91/731 lots · 4/46 coins (1 whole) · 850 $ · LYN 0/10 | 103/577 lots · 5/39 coins (2 whole) · 755 $ · LYN 0/11 | 34/373 lots · 5/42 coins (2 whole) · 773 $ · LYN 10/29 | 228/1681 lots · 9/83 coins (1 whole) · 2378 $ · LYN 10/50 |
| 5m | 10 | 73/731 lots · 2/46 coins (1 whole) · 722 $ · LYN 0/10 | 99/577 lots · 4/39 coins (1 whole) · 730 $ · LYN 0/11 | 22/373 lots · 3/42 coins (0 whole) · 784 $ · LYN 10/29 | 194/1681 lots · 6/83 coins (0 whole) · 2236 $ · LYN 10/50 |
| 5m | 20 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 10/373 lots · 1/42 coins (0 whole) · 654 $ · LYN 10/29 | 10/1681 lots · 1/83 coins (0 whole) · 654 $ · LYN 10/50 |
| 15m | 2 | 297/731 lots · 9/46 coins (3 whole) · 2349 $ · LYN 0/10 | 161/577 lots · 7/39 coins (2 whole) · 699 $ · LYN 0/11 | 45/373 lots · 10/42 coins (5 whole) · 261 $ · LYN 10/29 | 503/1681 lots · 17/83 coins (3 whole) · 3309 $ · LYN 10/50 |
| 15m | 5 | 90/731 lots · 4/46 coins (1 whole) · 988 $ · LYN 0/10 | 103/577 lots · 5/39 coins (2 whole) · 755 $ · LYN 0/11 | 34/373 lots · 5/42 coins (2 whole) · 773 $ · LYN 10/29 | 227/1681 lots · 9/83 coins (1 whole) · 2515 $ · LYN 10/50 |
| 15m | 10 | 73/731 lots · 2/46 coins (1 whole) · 722 $ · LYN 0/10 | 99/577 lots · 4/39 coins (1 whole) · 730 $ · LYN 0/11 | 22/373 lots · 3/42 coins (0 whole) · 784 $ · LYN 10/29 | 194/1681 lots · 6/83 coins (0 whole) · 2236 $ · LYN 10/50 |
| 15m | 20 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 10/373 lots · 1/42 coins (0 whole) · 654 $ · LYN 10/29 | 10/1681 lots · 1/83 coins (0 whole) · 654 $ · LYN 10/50 |

### p90 jump between consecutive distinct print prices, ticks (`jp90_tk`): labelled when the value is at least the bar

| window | bar | Oct | Nov | Dec 1-18 | all |
|---|---|---|---|---|---|
| 1m | 10 | 347/731 lots · 15/46 coins (2 whole) · 3066 $ · LYN 0/10 | 183/577 lots · 13/39 coins (2 whole) · 1476 $ · LYN 0/11 | 65/373 lots · 15/42 coins (6 whole) · 472 $ · LYN 10/29 | 595/1681 lots · 33/83 coins (2 whole) · 5014 $ · LYN 10/50 |
| 1m | 25 | 183/731 lots · 5/46 coins (1 whole) · 1693 $ · LYN 0/10 | 74/577 lots · 9/39 coins (0 whole) · 491 $ · LYN 0/11 | 35/373 lots · 8/42 coins (1 whole) · 742 $ · LYN 10/29 | 292/1681 lots · 15/83 coins (0 whole) · 2926 $ · LYN 10/50 |
| 1m | 50 | 59/731 lots · 3/46 coins (0 whole) · 654 $ · LYN 0/10 | 20/577 lots · 5/39 coins (0 whole) · -3 $ · LYN 0/11 | 15/373 lots · 3/42 coins (0 whole) · 743 $ · LYN 10/29 | 94/1681 lots · 8/83 coins (0 whole) · 1395 $ · LYN 10/50 |
| 1m | 100 | 8/731 lots · 2/46 coins (0 whole) · 240 $ · LYN 0/10 | 3/577 lots · 3/39 coins (0 whole) · -3 $ · LYN 0/11 | 12/373 lots · 2/42 coins (0 whole) · 719 $ · LYN 10/29 | 23/1681 lots · 5/83 coins (0 whole) · 957 $ · LYN 10/50 |
| 5m | 10 | 324/731 lots · 10/46 coins (2 whole) · 2787 $ · LYN 0/10 | 142/577 lots · 9/39 coins (2 whole) · 863 $ · LYN 0/11 | 46/373 lots · 12/42 coins (5 whole) · 832 $ · LYN 10/29 | 512/1681 lots · 21/83 coins (2 whole) · 4483 $ · LYN 10/50 |
| 5m | 25 | 168/731 lots · 4/46 coins (1 whole) · 1264 $ · LYN 0/10 | 61/577 lots · 6/39 coins (0 whole) · 282 $ · LYN 0/11 | 24/373 lots · 4/42 coins (0 whole) · 706 $ · LYN 10/29 | 253/1681 lots · 8/83 coins (0 whole) · 2253 $ · LYN 10/50 |
| 5m | 50 | 58/731 lots · 3/46 coins (0 whole) · 733 $ · LYN 0/10 | 6/577 lots · 3/39 coins (0 whole) · 81 $ · LYN 0/11 | 13/373 lots · 2/42 coins (0 whole) · 678 $ · LYN 10/29 | 77/1681 lots · 6/83 coins (0 whole) · 1491 $ · LYN 10/50 |
| 5m | 100 | 2/731 lots · 1/46 coins (0 whole) · 8 $ · LYN 0/10 | 1/577 lots · 1/39 coins (0 whole) · 18 $ · LYN 0/11 | 10/373 lots · 1/42 coins (0 whole) · 654 $ · LYN 10/29 | 13/1681 lots · 3/83 coins (0 whole) · 680 $ · LYN 10/50 |
| 15m | 10 | 300/731 lots · 10/46 coins (2 whole) · 2353 $ · LYN 0/10 | 133/577 lots · 8/39 coins (2 whole) · 806 $ · LYN 0/11 | 44/373 lots · 10/42 coins (5 whole) · 791 $ · LYN 10/29 | 477/1681 lots · 18/83 coins (2 whole) · 3950 $ · LYN 10/50 |
| 15m | 25 | 155/731 lots · 5/46 coins (1 whole) · 1156 $ · LYN 0/10 | 56/577 lots · 4/39 coins (0 whole) · 110 $ · LYN 0/11 | 15/373 lots · 4/42 coins (0 whole) · 701 $ · LYN 10/29 | 226/1681 lots · 9/83 coins (0 whole) · 1967 $ · LYN 10/50 |
| 15m | 50 | 58/731 lots · 3/46 coins (0 whole) · 887 $ · LYN 0/10 | 1/577 lots · 1/39 coins (0 whole) · 81 $ · LYN 0/11 | 13/373 lots · 2/42 coins (0 whole) · 678 $ · LYN 10/29 | 72/1681 lots · 6/83 coins (0 whole) · 1647 $ · LYN 10/50 |
| 15m | 100 | 2/731 lots · 1/46 coins (0 whole) · 8 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 10/373 lots · 1/42 coins (0 whole) · 654 $ · LYN 10/29 | 12/1681 lots · 2/83 coins (0 whole) · 662 $ · LYN 10/50 |

### distinct prices per 1-min bin (median over the bins) (`dist`): labelled when the value is below the bar

| window | bar | Oct | Nov | Dec 1-18 | all |
|---|---|---|---|---|---|
| 1m | 2 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 0/373 lots · 0/42 coins (0 whole) · 0 $ · LYN 0/29 | 0/1681 lots · 0/83 coins (0 whole) · 0 $ · LYN 0/50 |
| 1m | 5 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 1/373 lots · 1/42 coins (0 whole) · 13 $ · LYN 1/29 | 1/1681 lots · 1/83 coins (0 whole) · 13 $ · LYN 1/50 |
| 1m | 10 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 14/373 lots · 1/42 coins (0 whole) · 575 $ · LYN 14/29 | 14/1681 lots · 1/83 coins (0 whole) · 575 $ · LYN 14/50 |
| 1m | 20 | 0/731 lots · 0/46 coins (0 whole) · 0 $ · LYN 0/10 | 2/577 lots · 1/39 coins (0 whole) · 20 $ · LYN 0/11 | 20/373 lots · 1/42 coins (0 whole) · 685 $ · LYN 20/29 | 22/1681 lots · 2/83 coins (0 whole) · 706 $ · LYN 20/50 |
| 5m | 2 | 8/731 lots · 1/46 coins (0 whole) · 140 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 0/373 lots · 0/42 coins (0 whole) · 0 $ · LYN 0/29 | 8/1681 lots · 1/83 coins (0 whole) · 140 $ · LYN 0/50 |
| 5m | 5 | 10/731 lots · 2/46 coins (0 whole) · 157 $ · LYN 0/10 | 4/577 lots · 2/39 coins (0 whole) · 44 $ · LYN 0/11 | 15/373 lots · 1/42 coins (0 whole) · 427 $ · LYN 15/29 | 29/1681 lots · 5/83 coins (0 whole) · 628 $ · LYN 15/50 |
| 5m | 10 | 18/731 lots · 4/46 coins (0 whole) · 313 $ · LYN 0/10 | 45/577 lots · 11/39 coins (2 whole) · -157 $ · LYN 2/11 | 34/373 lots · 5/42 coins (2 whole) · 737 $ · LYN 21/29 | 97/1681 lots · 16/83 coins (2 whole) · 893 $ · LYN 23/50 |
| 5m | 20 | 49/731 lots · 14/46 coins (2 whole) · 636 $ · LYN 0/10 | 93/577 lots · 15/39 coins (2 whole) · 1 $ · LYN 5/11 | 81/373 lots · 15/42 coins (6 whole) · 530 $ · LYN 26/29 | 223/1681 lots · 35/83 coins (4 whole) · 1167 $ · LYN 31/50 |
| 15m | 2 | 8/731 lots · 1/46 coins (0 whole) · 140 $ · LYN 0/10 | 0/577 lots · 0/39 coins (0 whole) · 0 $ · LYN 0/11 | 1/373 lots · 1/42 coins (0 whole) · -17 $ · LYN 1/29 | 9/1681 lots · 2/83 coins (0 whole) · 123 $ · LYN 1/50 |
| 15m | 5 | 12/731 lots · 3/46 coins (0 whole) · 203 $ · LYN 0/10 | 5/577 lots · 1/39 coins (0 whole) · 58 $ · LYN 0/11 | 18/373 lots · 1/42 coins (0 whole) · 613 $ · LYN 18/29 | 35/1681 lots · 5/83 coins (0 whole) · 874 $ · LYN 18/50 |
| 15m | 10 | 24/731 lots · 5/46 coins (0 whole) · 466 $ · LYN 3/10 | 48/577 lots · 8/39 coins (1 whole) · 82 $ · LYN 4/11 | 38/373 lots · 7/42 coins (3 whole) · 848 $ · LYN 22/29 | 110/1681 lots · 16/83 coins (3 whole) · 1396 $ · LYN 29/50 |
| 15m | 20 | 84/731 lots · 20/46 coins (6 whole) · 971 $ · LYN 8/10 | 131/577 lots · 19/39 coins (5 whole) · 380 $ · LYN 7/11 | 88/373 lots · 17/42 coins (9 whole) · 686 $ · LYN 29/29 | 303/1681 lots · 42/83 coins (11 whole) · 2037 $ · LYN 44/50 |

### tick as % of the entry price (`tick_pct`): labelled when the value is at least the bar

| window | bar | Oct | Nov | Dec 1-18 | all |
|---|---|---|---|---|---|
| entry | 0.01 | 277/731 lots · 31/46 coins (27 whole) · 1924 $ · LYN 10/10 | 258/577 lots · 32/39 coins (24 whole) · 1997 $ · LYN 11/11 | 255/373 lots · 37/42 coins (31 whole) · 1837 $ · LYN 29/29 | 790/1681 lots · 70/83 coins (53 whole) · 5758 $ · LYN 50/50 |
| entry | 0.02 | 148/731 lots · 20/46 coins (16 whole) · 1646 $ · LYN 10/10 | 183/577 lots · 22/39 coins (18 whole) · 1372 $ · LYN 11/11 | 138/373 lots · 20/42 coins (15 whole) · 782 $ · LYN 20/29 | 469/1681 lots · 46/83 coins (30 whole) · 3800 $ · LYN 41/50 |
| entry | 0.05 | 41/731 lots · 6/46 coins (4 whole) · 264 $ · LYN 0/10 | 64/577 lots · 8/39 coins (2 whole) · 141 $ · LYN 2/11 | 43/373 lots · 7/42 coins (4 whole) · 328 $ · LYN 16/29 | 148/1681 lots · 17/83 coins (5 whole) · 733 $ · LYN 18/50 |
| entry | 0.1 | 10/731 lots · 1/46 coins (0 whole) · -3 $ · LYN 0/10 | 18/577 lots · 2/39 coins (0 whole) · -89 $ · LYN 0/11 | 26/373 lots · 4/42 coins (1 whole) · 130 $ · LYN 15/29 | 54/1681 lots · 7/83 coins (0 whole) · 38 $ · LYN 15/50 |

## 4 Fill realism: our 500 $ lot against the window's turnover (share = lot / turnover; no print in the window = inf)

| window | lots | median | p90 | p99 | > 1 % | > 10 % | > 50 % | > 100 % |
|---|---|---|---|---|---|---|---|---|
| 1m (our lot / turnover) | 1681 | 0.0010819 | 0.00494599 | 0.110127 | 58 | 19 | 2 | 1 |
| 5m (our lot / turnover) | 1681 | 0.000406776 | 0.00222453 | 0.0718328 | 24 | 4 | 0 | 0 |
| 15m (our lot / turnover) | 1681 | 0.000187974 | 0.00121026 | 0.014444 | 20 | 1 | 0 | 0 |
| hold (our lot / turnover) | 1681 | 0.000252543 | 0.00314826 | 9.8887 | 102 | 43 | 28 | 21 |
| hold (the position's lots / turnover) | 1681 | 0.000632317 | 0.00656644 | 9.8887 | 138 | 54 | 35 | 23 |
