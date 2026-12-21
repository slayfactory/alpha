# Cap 100 % against the fill-realism scaled-net model (TK-1125)

Model = `net_scaled_maker_fill` of `kb/task/TK-1125/fill-realism/coins.tsv` (measured net x min(1, 1 / participation of the maker fills in the fill second); nothing re-entered, taker exits not scaled). Engine = the pass of `fill_cap.sh` (the lot's weighted $ in the engine's own path: the capped lot changes what the book does next).

| book | measured net (model input) | model: scaled net | engine none | engine fs (side rules) | engine cap100 | cap100 - model | cap100 - fs | cap25 |
|---|---|---|---|---|---|---|---|---|
| off | 15338 | 12306 | 15338 | 15059 | 13562 | +1255 | -1497 | 12146 |
| stop | 9800 | 5027 | 9800 | 9937 | 8717 | +3689 | -1221 | 7675 |
| c2 | 5964 | 5193 | 5964 | 5881 | 5068 | -125 | -813 | 4721 |
| c4 | 5608 | 4878 | 5608 | 5518 | 4879 | +2 | -638 | 4590 |

## By coin: the coins where the engine's cap-100 net and the model differ most (per book, top 8 by |difference|; LYNUSDT and AKEUSDT always)

### off: sum of (engine - model) over 100 coins = +1255 $; sum of |difference| = 3920 $

| coin | net none | model scaled | engine cap100 | engine - model | lots none | lots cap100 |
|---|---|---|---|---|---|---|
| ACTUSDT | -342 | -26 | -351 | -325 | 8 | 8 |
| BULLAUSDT | 1176 | 1548 | 1231 | -317 | 213 | 202 |
| AIOTUSDT | 536 | 288 | 517 | +230 | 47 | 47 |
| AGTUSDT | 1780 | 1523 | 1730 | +207 | 325 | 325 |
| IRYSUSDT | -1739 | -1545 | -1738 | -193 | 65 | 65 |
| 1000RATSUSDT | 111 | -78 | 115 | +193 | 40 | 36 |
| AINUSDT | 2137 | 1996 | 2158 | +162 | 358 | 358 |
| IDOLUSDT | 610 | 416 | 565 | +149 | 177 | 177 |
| LYNUSDT | 1399 | 225 | 181 | -44 | 113 | 93 |
| AKEUSDT | 200 | 180 | 159 | -21 | 189 | 189 |

### stop: sum of (engine - model) over 100 coins = +3689 $; sum of |difference| = 3729 $

| coin | net none | model scaled | engine cap100 | engine - model | lots none | lots cap100 |
|---|---|---|---|---|---|---|
| LYNUSDT | 918 | -288 | 85 | +373 | 108 | 89 |
| UAIUSDT | 889 | 557 | 872 | +315 | 105 | 104 |
| BULLAUSDT | 736 | 512 | 775 | +263 | 189 | 186 |
| AGTUSDT | 222 | -23 | 220 | +243 | 317 | 317 |
| AINUSDT | 983 | 788 | 979 | +192 | 348 | 348 |
| 1000RATSUSDT | 69 | -83 | 97 | +180 | 36 | 32 |
| AIOTUSDT | 112 | -59 | 105 | +164 | 47 | 47 |
| AKEUSDT | 426 | 300 | 439 | +138 | 181 | 181 |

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

### c4: sum of (engine - model) over 100 coins = +2 $; sum of |difference| = 490 $

| coin | net none | model scaled | engine cap100 | engine - model | lots none | lots cap100 |
|---|---|---|---|---|---|---|
| LYNUSDT | 230 | -216 | -123 | +94 | 151 | 131 |
| POWERUSDT | 650 | 562 | 607 | +45 | 155 | 155 |
| AIOTUSDT | -21 | -30 | -73 | -42 | 67 | 67 |
| UAIUSDT | 420 | 420 | 396 | -24 | 113 | 113 |
| PORTALUSDT | -12 | -11 | -31 | -19 | 114 | 114 |
| AINUSDT | 876 | 869 | 852 | -17 | 430 | 430 |
| ACEUSDT | 45 | 31 | 48 | +16 | 31 | 31 |
| TRUTHUSDT | 43 | 46 | 30 | -15 | 51 | 51 |
| AKEUSDT | -469 | -465 | -451 | +14 | 260 | 260 |

