# Cap 100 % against the fill-realism scaled-net model (TK-1125)

Model = `net_scaled_maker_fill` of `kb/task/TK-1125/fill-realism/coins.tsv` (measured net x min(1, 1 / participation of the maker fills in the fill second); nothing re-entered, taker exits not scaled). Engine = the pass of `fill_cap.sh` (the lot's weighted $ in the engine's own path: the capped lot changes what the book does next).

| book | measured net (model input) | model: scaled net | engine none | engine fs (side rules) | engine cap100 | cap100 - model | cap100 - fs | cap25 |
|---|---|---|---|---|---|---|---|---|
| off | 15338 | 12306 | 15338 | 15059 | 13518 | +1211 | -1542 | 11800 |
| stop | 9800 | 5027 | 9800 | 9937 | 8715 | +3688 | -1222 | 7596 |
| c2 | 5964 | 5193 | 5964 | 5881 | 5068 | -125 | -813 | 4721 |
| c4 | 5608 | 4878 | 5608 | 5518 | 4879 | +1 | -639 | 4560 |

## By coin: the coins where the engine's cap-100 net and the model differ most (per book, top 8 by |difference|; LYNUSDT and AKEUSDT always)

### off: sum of (engine - model) over 100 coins = +1211 $; sum of |difference| = 4204 $

| coin | net none | model scaled | engine cap100 | engine - model | lots none | lots cap100 |
|---|---|---|---|---|---|---|
| BULLAUSDT | 1176 | 1548 | 1200 | -348 | 213 | 209 |
| ACTUSDT | -342 | -26 | -351 | -325 | 8 | 8 |
| AIOTUSDT | 536 | 288 | 524 | +236 | 47 | 47 |
| AGTUSDT | 1780 | 1523 | 1736 | +213 | 325 | 325 |
| 1000RATSUSDT | 111 | -78 | 119 | +197 | 40 | 39 |
| IRYSUSDT | -1739 | -1545 | -1739 | -194 | 65 | 65 |
| AINUSDT | 2137 | 1996 | 2157 | +162 | 358 | 358 |
| BLESSUSDT | 226 | 57 | 217 | +160 | 60 | 60 |
| LYNUSDT | 1399 | 225 | 100 | -124 | 113 | 93 |
| AKEUSDT | 200 | 180 | 161 | -19 | 189 | 189 |

### stop: sum of (engine - model) over 100 coins = +3688 $; sum of |difference| = 3728 $

| coin | net none | model scaled | engine cap100 | engine - model | lots none | lots cap100 |
|---|---|---|---|---|---|---|
| LYNUSDT | 918 | -288 | 125 | +414 | 108 | 89 |
| UAIUSDT | 889 | 557 | 825 | +268 | 105 | 105 |
| BULLAUSDT | 736 | 512 | 761 | +250 | 189 | 187 |
| AGTUSDT | 222 | -23 | 224 | +247 | 317 | 317 |
| AINUSDT | 983 | 788 | 979 | +192 | 348 | 348 |
| AIOTUSDT | 112 | -59 | 112 | +171 | 47 | 47 |
| 1000RATSUSDT | 69 | -83 | 77 | +161 | 36 | 35 |
| AKEUSDT | 426 | 300 | 440 | +140 | 181 | 181 |

### c2: sum of (engine - model) over 100 coins = -125 $; sum of |difference| = 372 $

| coin | net none | model scaled | engine cap100 | engine - model | lots none | lots cap100 |
|---|---|---|---|---|---|---|
| AIOTUSDT | -13 | -23 | -62 | -39 | 67 | 67 |
| AKEUSDT | -129 | -127 | -95 | +33 | 259 | 259 |
| TAKEUSDT | 209 | 192 | 161 | -32 | 113 | 113 |
| PORTALUSDT | 26 | 26 | 4 | -23 | 114 | 114 |
| PARTIUSDT | -137 | -137 | -153 | -15 | 143 | 143 |
| UAIUSDT | 417 | 416 | 402 | -14 | 113 | 113 |
| HEIUSDT | 18 | 18 | 32 | +14 | 3 | 3 |
| AINUSDT | 649 | 641 | 629 | -12 | 424 | 424 |
| LYNUSDT | 442 | -151 | -162 | -11 | 151 | 131 |

### c4: sum of (engine - model) over 100 coins = +1 $; sum of |difference| = 489 $

| coin | net none | model scaled | engine cap100 | engine - model | lots none | lots cap100 |
|---|---|---|---|---|---|---|
| LYNUSDT | 230 | -216 | -123 | +93 | 151 | 131 |
| POWERUSDT | 650 | 562 | 607 | +45 | 155 | 155 |
| AIOTUSDT | -21 | -30 | -73 | -42 | 67 | 67 |
| UAIUSDT | 420 | 420 | 396 | -24 | 113 | 113 |
| PORTALUSDT | -12 | -11 | -31 | -19 | 114 | 114 |
| AINUSDT | 876 | 869 | 852 | -17 | 430 | 430 |
| ACEUSDT | 45 | 31 | 48 | +16 | 31 | 31 |
| TRUTHUSDT | 43 | 46 | 30 | -15 | 51 | 51 |
| AKEUSDT | -469 | -465 | -451 | +14 | 260 | 260 |

