# TK-1125 H-564: USDC against USDT, a blind count, 1 October - 18 December 2026

## The gate

**Not met: the count is the answer.** Gate: at least 200 gaps of 0.5 % and more with the USDT contract stood and 500 $ or more printed at 0.5 % or farther, on at least 10 coins, no coin above a quarter.

| reading (the first row is the gate) | gaps | coins | top coin | gate |
|---|---|---|---|---|
| as fixed | 978 | 38 | PNUTUSDC 252 (25.8 %) | not met |
| stood by 8 ms alone | 1166 | 38 | PNUTUSDC 277 (23.8 %) | met |
| with BTC and ETH | 996 | 40 | PNUTUSDC 252 (25.3 %) | not met |
| standing difference carried past 5 empty minutes | 979 | 38 | PNUTUSDC 253 (25.8 %) | not met |
| without the 500 $ | 2278 | 38 | PNUTUSDC 1155 (50.7 %) | not met |
| without the stood condition | 2606 | 38 | WLFIUSDC 371 (14.2 %) | met |
| without gaps of one aggTrades row | 856 | 38 | PNUTUSDC 234 (27.3 %) | not met |
| without gaps where the USDT range reached D/4 inside the 100 ms | 872 | 38 | PNUTUSDC 245 (28.1 %) | not met |
| without the first 7 days of a listing | 969 | 38 | PNUTUSDC 252 (26.0 %) | not met |
| without the last two days of a contract that stopped trading (PNUTUSDC 2026-12-15, PNUTUSDC 2026-12-16) | 734 | 38 | WLFIUSDC 149 (20.3 %) | met |
| without those days, gaps of one aggTrades row too | 629 | 38 | WLFIUSDC 120 (19.1 %) | met |
| without gaps where the USDT contract had not printed for over 1 s | 816 | 38 | PNUTUSDC 156 (19.1 %) | met |
| fine price step alone (< 0.01 %) | 257 | 17 | WLFIUSDC 135 (52.5 %) | not met |
| coarse price step alone | 721 | 32 | PNUTUSDC 252 (35.0 %) | not met |
| without the top day 2026-12-16 | 834 | 38 | WLFIUSDC 149 (17.9 %) | met |
| without the top coin PNUTUSDC | 726 | 37 | WLFIUSDC 149 (20.5 %) | met |

## By D and who moved (BTC and ETH apart)

| coins | D % | who | gaps | 500 $+ % | $ median | one row % | one taker order % | back ms median | back ms worst tenth | never in 60 s % | USDT came, of 100 returned | cut by the tape |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| the rest | 0.3 | stood | 5338 | 50.9 | 528 | 42.5 | 76.3 | 230 | 28325 | 4.4 | 19.0 | 0 |
| the rest | 0.3 | deep first | 9750 | 56.4 | 744 | 35.0 | 72.8 | 1 | 97 | 0.4 | 60.9 | 0 |
| the rest | 0.5 | stood | 2278 | 42.9 | 281 | 38.8 | 64.5 | 863 | 44672 | 7.0 | 10.5 | 0 |
| the rest | 0.5 | deep first | 2711 | 60.1 | 920 | 30.4 | 68.4 | 1 | 208 | 0.7 | 60.1 | 0 |
| the rest | 1 | stood | 1051 | 35.1 | 178 | 39.5 | 54.3 | 5638 | never | 10.7 | 3.0 | 0 |
| the rest | 1 | deep first | 477 | 62.1 | 1125 | 25.8 | 65.2 | 2 | 2562 | 1.3 | 54.6 | 0 |
| the rest | 2 | stood | 510 | 35.1 | 176 | 36.1 | 42.7 | 7898 | never | 13.3 | 1.4 | 0 |
| the rest | 2 | deep first | 63 | 58.7 | 651 | 17.5 | 50.8 | 4 | 12517 | 1.6 | 45.2 | 0 |
| BTC, ETH | 0.3 | stood | 46 | 89.1 | 29556 | 43.5 | 78.3 | 6 | 33 | 0.0 | 4.3 | 0 |
| BTC, ETH | 0.3 | deep first | 181 | 90.6 | 28280 | 21.0 | 53.0 | 2 | 16 | 0.0 | 68.5 | 0 |
| BTC, ETH | 0.5 | stood | 18 | 100.0 | 84618 | 22.2 | 66.7 | 5 | 28 | 0.0 | 11.1 | 0 |
| BTC, ETH | 0.5 | deep first | 57 | 89.5 | 20605 | 28.1 | 56.1 | 2 | 6 | 0.0 | 78.9 | 0 |
| BTC, ETH | 1 | stood | 4 | 100.0 | 130445 | 0.0 | 50.0 | 1 | 4 | 0.0 | 25.0 | 0 |
| BTC, ETH | 1 | deep first | 8 | 75.0 | 47976 | 25.0 | 37.5 | 5 | 9 | 0.0 | 50.0 | 0 |
| BTC, ETH | 2 | stood | 0 | - | 0 | - | - | - | - | - | - | 0 |
| BTC, ETH | 2 | deep first | 0 | - | 0 | - | - | - | - | - | - | 0 |

## «Stood», each column (BTC and ETH apart)

| D % | gaps | stood by 8 ms | stood by 100 ms | both | both and 500 $+ | USDT range reached D/4 among both |
|---|---|---|---|---|---|---|
| 0.3 | 15088 | 6599 | 5455 | 5338 | 2715 | 439 |
| 0.5 | 4989 | 2639 | 2321 | 2278 | 978 | 161 |
| 1 | 1528 | 1141 | 1058 | 1051 | 369 | 24 |
| 2 | 573 | 527 | 510 | 510 | 179 | 9 |

## The same without the stopped contract's last two days (BTC and ETH apart)

| D % | gaps: all / without | stood: all / without | stood 500 $+: all / without | of the stood without them: $ median | back ms median | never % | USDT came of 100 |
|---|---|---|---|---|---|---|---|
| 0.3 | 15088 / 13469 | 5338 / 4048 | 2715 / 2445 | 1131 | 20 | 1.9 | 21.5 |
| 0.5 | 4989 / 3619 | 2278 / 1142 | 978 / 734 | 1626 | 5 | 0.7 | 14.7 |
| 1 | 1528 / 656 | 1051 / 261 | 369 / 174 | 2112 | 6 | 1.1 | 6.6 |
| 2 | 573 / 91 | 510 / 51 | 179 / 30 | 808 | 104 | 2.0 | 4.0 |

## D x way x month (coin by coin: `by_coin.tsv`)

Each cell: gaps / stood / stood with 500 $+.

| D % | way | 2026-10 | 2026-11 | 2026-12 (18 days) | BTC, ETH, all months |
|---|---|---|---|---|---|
| 0.3 | down | 2261 / 695 / 580 | 1826 / 625 / 383 | 2964 / 1527 / 594 | 115 / 28 / 25 |
| 0.3 | up | 2917 / 445 / 372 | 2015 / 499 / 276 | 3105 / 1547 / 510 | 112 / 18 / 16 |
| 0.5 | down | 590 / 183 / 158 | 541 / 212 / 135 | 1225 / 810 / 274 | 32 / 8 / 8 |
| 0.5 | up | 762 / 102 / 92 | 564 / 153 / 96 | 1307 / 818 / 223 | 43 / 10 / 10 |
| 1 | down | 82 / 34 / 28 | 115 / 46 / 39 | 524 / 445 / 143 | 5 / 2 / 2 |
| 1 | up | 120 / 14 / 12 | 104 / 34 / 28 | 583 / 478 / 119 | 7 / 2 / 2 |
| 2 | down | 9 / 6 / 5 | 12 / 6 / 6 | 263 / 250 / 80 | 0 / 0 / 0 |
| 2 | up | 19 / 3 / 3 | 8 / 3 / 3 | 262 / 242 / 82 | 0 / 0 / 0 |

## Coin by coin

| coin | price step % (median of days' gaps) | days | prints | $ a day, thousands | gaps 0.3 / 0.5 / 1 / 2 | 0.5 stood down / up | 0.5 stood 500 $+: Oct / Nov / Dec | gate share % |
|---|---|---|---|---|---|---|---|---|
| 1000BONKUSDC | 0.0328 | 79 | 938772 | 1800 | 193 / 42 / 8 / 3 | 8 / 2 | 3 / 3 / 1 | 0.7 |
| 1000PEPEUSDC | 0.0022 | 79 | 10202534 | 19359 | 541 / 157 / 13 / 0 | 16 / 9 | 13 / 1 / 4 | 1.8 |
| 1000SHIBUSDC | 0.0209 | 79 | 1102958 | 2104 | 123 / 29 / 2 / 0 | 10 / 9 | 10 / 4 / 5 | 1.9 |
| AAVEUSDC | 0.0086 | 79 | 3907149 | 7517 | 174 / 34 / 5 / 0 | 4 / 7 | 7 / 2 / 1 | 1.0 |
| ADAUSDC | 0.0571 | 79 | 1124170 | 7577 | 81 / 23 / 2 / 0 | 9 / 1 | 2 / 0 / 6 | 0.8 |
| ARBUSDC | 0.0059 | 79 | 5456007 | 7471 | 375 / 104 / 17 / 2 | 10 / 10 | 3 / 1 / 2 | 0.6 |
| AVAXUSDC | 0.0119 | 79 | 2957511 | 7336 | 125 / 40 / 8 / 1 | 8 / 4 | 2 / 1 / 3 | 0.6 |
| BCHUSDC | 0.0037 | 79 | 3771933 | 6226 | 241 / 80 / 14 / 0 | 13 / 6 | 4 / 5 / 7 | 1.6 |
| BIOUSDC | 0.0750 | 79 | 644992 | 1049 | 484 / 148 / 39 / 8 | 38 / 28 | 11 / 7 / 21 | 4.0 |
| BNBUSDC | 0.0018 | 79 | 12206856 | 68566 | 67 / 28 / 6 / 0 | 7 / 2 | 5 / 0 / 3 | 0.8 |
| BOMEUSDC | 0.0148 | 79 | 1334912 | 1820 | 359 / 136 / 24 / 1 | 29 / 12 | 17 / 5 / 2 | 2.5 |
| BTCUSDC | 0.0002 | 79 | 48908912 | 3222742 | 125 / 38 / 3 / 0 | 4 / 4 | 0 / 0 / 8 | apart |
| CRVUSDC | 0.0328 | 79 | 1186145 | 2600 | 303 / 51 / 5 / 0 | 16 / 3 | 8 / 2 / 4 | 1.4 |
| DATAIPUSDC | 0.0150 | 79 | 545964 | 930 | 1269 / 273 / 63 / 16 | 81 / 73 | 9 / 6 / 50 | 6.6 |
| DOGEUSDC | 0.0185 | 79 | 3540111 | 24080 | 95 / 34 / 10 / 3 | 6 / 4 | 2 / 0 / 1 | 0.3 |
| ENAUSDC | 0.0059 | 79 | 8908185 | 17649 | 487 / 132 / 18 / 2 | 28 / 19 | 6 / 3 / 6 | 1.5 |
| ETHFIUSDC | 0.0172 | 79 | 1625164 | 1946 | 548 / 154 / 21 / 2 | 26 / 20 | 15 / 8 / 7 | 3.1 |
| ETHUSDC | 0.0007 | 79 | 49602098 | 2223545 | 102 / 37 / 9 / 0 | 4 / 6 | 2 / 0 / 8 | apart |
| FILUSDC | 0.0120 | 79 | 3792941 | 8344 | 318 / 90 / 17 / 3 | 13 / 5 | 4 / 0 / 5 | 0.9 |
| HBARUSDC | 0.0182 | 79 | 1538295 | 2992 | 126 / 32 / 13 / 3 | 5 / 5 | 5 / 1 / 2 | 0.8 |
| HYPEUSDC | 0.0017 | 33 | 2354150 | 16560 | 137 / 29 / 4 / 1 | 10 / 8 | 0 / 3 / 10 | 1.3 |
| KAITOUSDC | 0.0782 | 79 | 802909 | 1447 | 271 / 64 / 18 / 8 | 20 / 5 | 6 / 2 / 7 | 1.5 |
| LINKUSDC | 0.0124 | 79 | 3356703 | 7827 | 70 / 11 / 1 / 0 | 0 / 3 | 0 / 0 / 3 | 0.3 |
| LTCUSDC | 0.0241 | 79 | 1959901 | 6522 | 85 / 22 / 6 / 0 | 5 / 6 | 1 / 1 / 5 | 0.7 |
| NEARUSDC | 0.0231 | 79 | 4836863 | 33421 | 806 / 180 / 21 / 2 | 26 / 25 | 25 / 3 / 5 | 3.4 |
| NEOUSDC | 0.0470 | 79 | 477208 | 849 | 296 / 85 / 18 / 1 | 18 / 11 | 11 / 7 / 1 | 1.9 |
| ORDIUSDC | 0.0315 | 79 | 831266 | 1273 | 133 / 35 / 2 / 0 | 16 / 7 | 10 / 2 / 2 | 1.4 |
| PENGUUSDC | 0.0141 | 79 | 2349411 | 3248 | 274 / 71 / 11 / 1 | 6 / 4 | 3 / 0 / 2 | 0.5 |
| PNUTUSDC | 0.0719 | 77 | 578434 | 789 | 1866 / 1429 / 885 / 483 | 537 / 618 | 0 / 5 / 247 | 25.8 |
| SOLUSDC | 0.0176 | 79 | 7154593 | 227431 | 66 / 27 / 9 / 0 | 3 / 1 | 0 / 0 / 4 | 0.4 |
| SUIUSDC | 0.0121 | 79 | 4526916 | 12572 | 185 / 57 / 9 / 1 | 18 / 9 | 6 / 1 / 3 | 1.0 |
| TIAUSDC | 0.0187 | 79 | 2792883 | 6381 | 836 / 257 / 53 / 9 | 32 / 27 | 33 / 14 / 8 | 5.6 |
| TRUMPUSDC | 0.0112 | 79 | 1069947 | 6077 | 637 / 184 / 21 / 4 | 18 / 19 | 1 / 4 / 28 | 3.4 |
| TRXUSDC | 0.0036 | 33 | 118959 | 912 | 70 / 28 / 4 / 0 | 17 / 7 | 0 / 7 / 4 | 1.1 |
| UNIUSDC | 0.0143 | 79 | 4657762 | 18637 | 280 / 76 / 14 / 0 | 14 / 7 | 9 / 2 / 5 | 1.6 |
| WIFUSDC | 0.0825 | 79 | 712598 | 1913 | 188 / 39 / 8 / 1 | 19 / 7 | 3 / 4 / 4 | 1.1 |
| WLDUSDC | 0.0219 | 79 | 2720874 | 9379 | 425 / 128 / 27 / 4 | 18 / 4 | 8 / 2 / 3 | 1.3 |
| WLFIUSDC | 0.0058 | 79 | 1169555 | 4215 | 1897 / 556 / 118 / 13 | 92 / 83 | 6 / 123 / 20 | 15.2 |
| XRPUSDC | 0.0110 | 79 | 6295152 | 79366 | 50 / 19 / 1 / 0 | 4 / 0 | 1 / 0 / 2 | 0.3 |
| ZECUSDC | 0.0011 | 79 | 28998596 | 93086 | 607 / 105 / 13 / 1 | 5 / 3 | 1 / 2 / 4 | 0.7 |

## Fine and coarse price step (BTC and ETH apart)

| D % | step | gaps | stood | stood 500 $+ | coins | $ median of stood |
|---|---|---|---|---|---|---|
| 0.3 | fine (< 0.01 %) | 4809 | 1122 | 774 | 19 | 2079 |
| 0.3 | coarse | 10279 | 4216 | 1941 | 32 | 351 |
| 0.5 | fine (< 0.01 %) | 1381 | 364 | 257 | 17 | 2148 |
| 0.5 | coarse | 3608 | 1914 | 721 | 32 | 202 |
| 1 | fine (< 0.01 %) | 228 | 73 | 60 | 13 | 2834 |
| 1 | coarse | 1300 | 978 | 309 | 30 | 150 |
| 2 | fine (< 0.01 %) | 24 | 9 | 9 | 4 | 3165 |
| 2 | coarse | 549 | 501 | 170 | 14 | 172 |

## Hours (UTC), stood with 500 $+, BTC and ETH apart

| hour | 0.3 % | 0.5 % | 1 % | 2 % |
|---|---|---|---|---|
| 0 | 172 | 72 | 14 | 3 |
| 1 | 77 | 22 | 7 | 3 |
| 2 | 137 | 50 | 14 | 3 |
| 3 | 105 | 22 | 2 | 0 |
| 4 | 83 | 19 | 10 | 2 |
| 5 | 98 | 48 | 26 | 5 |
| 6 | 121 | 76 | 43 | 20 |
| 7 | 119 | 69 | 35 | 20 |
| 8 | 112 | 48 | 22 | 17 |
| 9 | 73 | 20 | 4 | 2 |
| 10 | 95 | 15 | 2 | 0 |
| 11 | 68 | 14 | 2 | 1 |
| 12 | 121 | 32 | 6 | 2 |
| 13 | 130 | 38 | 12 | 7 |
| 14 | 118 | 32 | 5 | 3 |
| 15 | 132 | 35 | 6 | 1 |
| 16 | 101 | 29 | 6 | 1 |
| 17 | 101 | 30 | 11 | 6 |
| 18 | 119 | 40 | 15 | 10 |
| 19 | 75 | 30 | 23 | 27 |
| 20 | 142 | 59 | 36 | 29 |
| 21 | 88 | 33 | 7 | 0 |
| 22 | 160 | 77 | 34 | 10 |
| 23 | 168 | 68 | 27 | 7 |

## A USDT stick of 5 % in the same second (the 1 000 ms before the gap), BTC and ETH apart

| D % | stick | gaps | stood | stood 500 $+ |
|---|---|---|---|---|
| 0.3 | yes | 4 | 0 | 0 |
| 0.3 | no | 15084 | 5338 | 2715 |
| 0.5 | yes | 3 | 0 | 0 |
| 0.5 | no | 4986 | 2278 | 978 |
| 1 | yes | 2 | 0 | 0 |
| 1 | no | 1526 | 1051 | 369 |
| 2 | yes | 1 | 0 | 0 |
| 2 | no | 572 | 510 | 179 |

## The other kind: the deep one went first (BTC and ETH apart)

$ at D or farther printed later than the lag after the USDT move began.

| D % | gaps | with a move found | all their $ | $ later than 4 ms | 8 ms | 20 ms | gaps with 500 $+ later than 20 ms |
|---|---|---|---|---|---|---|---|
| 0.3 | 9750 | 9750 | 48381913 | 21735808 | 15805887 | 10391202 | 1181 |
| 0.5 | 2711 | 2711 | 16625824 | 7820171 | 5907628 | 3910904 | 394 |
| 1 | 477 | 477 | 3057122 | 1771199 | 1307630 | 1054248 | 79 |
| 2 | 63 | 63 | 824220 | 687252 | 379628 | 47095 | 8 |

## The attack on the gate's set (978 gaps)

- One aggTrades row only: 122 (12.5 %).
- USDT range reached D/4 inside the 100 ms although its ends did not: 106.
- In the first 7 days after the USDC listing: 9.
- The USDT contract had not printed for over 100 ms: 453; over 1 s: 162.
- Standing difference at these gaps, |sd - 1| bps: median 16.2, worst tenth 135.6, max 2474.9; under 10 samples in its 5 minutes: 30.
- Days with a gap: 74 of 79; the top five: 2026-12-16 144, 2026-12-15 111, 2026-11-28 103, 2026-12-04 93, 2026-10-29 45.
- Top hour: 2026-12-04 23:00 UTC, 46 gaps (4.7 %) on 23 coins.
- Distinct minutes with a gap: 767; distinct coin-days: 343.
- Top coins: PNUTUSDC 252, WLFIUSDC 149, DATAIPUSDC 65, TIAUSDC 55, BIOUSDC 39, NEARUSDC 33, TRUMPUSDC 33, ETHFIUSDC 30.

## Left out, each with its cause

### Contracts

- no file in the days: 1 (IPUSDC).
- not a coin (?), B-175: 1 (MATICUSDC).
- not a coin (COMMODITY), B-175: 2 (XAGUSDC, XAUUSDC).
- not a coin (EQUITY), B-175: 8 (INTCUSDC, KORUUSDC, MUUSDC, NVDAUSDC, SKHYUSDC, SNDKUSDC, SOXLUSDC, SPCXUSDC).
- not a coin (FX), B-175: 3 (EURUSDUSDC, GBPUSDUSDC, USDJPYUSDC).
- ok: 40 (counted).

### Coin-days (79 a kept contract; `coin_days.tsv`)

- no USDC file: 94 coin-days, $ 0 million of USDC prints.
- read: 3066 coin-days, $ 486432 million of USDC prints.
- Prints whose price is no multiple of today's tickSize: 199 (the step column is today's).

### Prints

- Fed to the count: 241060289 rows, $ 486432 million.
- No USDT print yet at their moment: 2.
- No sample of the standing difference in the 5 minutes before: 2833 rows (0.001 %), $ 1.3 million (0.000 %); the «carried» row of the gate reads them.
- D = 0.3 %: at D or farther after their gap had ended and before 10 s of quiet, in no gap: 75535 rows, $ 122634708.
- D = 0.5 %: at D or farther after their gap had ended and before 10 s of quiet, in no gap: 25246 rows, $ 43890888.
- D = 1 %: at D or farther after their gap had ended and before 10 s of quiet, in no gap: 4645 rows, $ 7737455.
- D = 2 %: at D or farther after their gap had ended and before 10 s of quiet, in no gap: 1291 rows, $ 701413.
