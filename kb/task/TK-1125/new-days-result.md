# The honest look: February - July 2026, one run (TK-1125, В-382)

Owner words: «ну давай глянем палки. если дед энд то поштормим куда идти» · «поверхностные выводы ложно положительные ложноотрицательные не нужны».

Rule, words and borders: `new-days-freeze.md`. Launcher: `new-days-ready.md`, `run.sh 2026-02-01 2026-07-31`, run once, exit 0, from master 314a52ce9. Readers `alpha-wickentry.b48be59a`, engine and walk the frozen files. Books of the new days: warm only. All $ are of one 500 $ deposit a grid, the four grids summed / 4. Backtest, not live fills.

## The three words (usual clock, fine step; § 3)

| word | value [95 % band] | lots a grid in / rest | answer |
|---|---|---|---|
| 1. the rule earns, $ | 2 225.6 [1 585.7 .. 2 918.6] | 1 119.75 | **yes** |
| 2. a deep book pays more, R | -0.119 [-0.344 .. 0.119] | 393 / 700 | **not told apart** (no yes) |
| 3. a first blow pays more than a repeated one, R | +0.295 [0.051 .. 0.555] | 721 / 407 | **not a word**: the door is shut after word 2; a row only |

Seen days, same readers: 1 000.7 $ yes; +0.545 yes; +0.406 yes. One clock, as rows (`one-clock/words.tsv`): 2 008.8 $; -0.133; +0.276.

By day this is the seen days again: 11.8 $ against 12.1 on the one clock (6.2 trades against 5.1, 0.38 R against 0.47). The 1 146 $ of the frozen page came from November - December alone.

## Read this before the tables

- **One lot breaks the «every contract» rows of the one clock.** BABYUSDT, a short of 5 June 2026, fill 0.01369: the walk took its exit at 0.9298 in the warm book (68 times the fill), -9 372.8 $ on 140 $ of notional; the engine's own number for it is -2.42 $. At the usual clock the same lot is -230.9 $ (walked at 0.03625; engine -151.18 $). It is not a fine-step lot. Nothing was removed or repaired. The book was not broken: its ask side was empty for some 26 ms and buyers printed 0.9298 and 1.3 (raw prints). In the ms of our exit they paid from 0.0139 to 0.9298, so the loss is not known; the deposit bounds it at 500 $, and the row is then 4 526 $.
- **Two one-clock readings.** The set below is `one-clock-live/` (cell 3404, an exit without a book charged from cell 1504's lots; the row the ready page calls «one clock»): 2 141.2 $ fine step. `one-clock/` charges from cell 3404's own lots, the BABYUSDT lot among them: 2 008.8 $ fine step, and its every-contract rows are lower still. By § 2a the charge is taken from cell 1504, so `one-clock-live/` is the reading. In `one-clock/` one lot, AGTUSDT long of 9 April, is charged -121.9 $ because BABYUSDT stands in the pool; by raw prints it made 14.9 $. The fall of 178.6 $ is that lot.

## Counts of § 5 (pushed before $ was joined, 4601a7066)

| count | Feb - Jul | stop at | seen days (rehearsal, warm) |
|---|---|---|---|
| archive contract-days read by the engine | 96 277 of 96 277; 573 names, 44 not in the listing table, 0 unread | under 99 % or a name unread | all |
| blows of the engine against the raw ones | 7 965 / 7 965 | over 1 % apart | 3 639 / 3 641 |
| lots without a walked exit | 4.30 % | over 15 % | 1.00 % |
| lots without a book before the blow | 4.55 % | over 15 % (word 2 by $ taken) | 0.87 % |
| prints outside the vendor's bid / ask | 38.9 % | over 73.3 % (a weak check) | 36.7 % |
| lots on a warm-up with a break | 14.4 % | no stop | 4.6 % |

Books: 2 568 coin-hours built of 2 618 asked, 50 without a vendor file; 828 of 5 778 windows with a chain break in the warm-up, 198 uncrossed (`warm.tsv`). Gate of § 2 before the new days: 1 000.70 $ / 406 / 52.4 $ passed; the seen tables came out as committed.

### The set, live cell, 1 February - 31 July (one 500 $ deposit a grid, sums of the four grids / 4)

| clock | contracts | side | $ (95 % band) | % of 500 $ | largest fall $ (%) | trades | won % | all plus / all minus | Sharpe | worst trade $ | MPP / MPU % (median) | R a trade | months above 0 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| one (3404) | fine step | all | 2 141 (1 494 .. 2 834) | 428 | 68 (14) | 1 119.75 | 53.6 | 1.82 | 9.68 | -23.7 | 2.91 / -1.38 | 0.382 | 6/6 |
| one (3404) | fine step | long | 945 (537 .. 1 395) | 189 | 76 (15) | 514.50 | 53.1 | 1.78 | 6.42 | -23.7 | 2.97 / -1.41 | 0.367 | 5/6 |
| one (3404) | fine step | short | 1 196 (808 .. 1 611) | 239 | 57 (11) | 605.25 | 54.1 | 1.85 | 8.69 | -20.0 | 2.82 / -1.35 | 0.395 | 6/6 |
| one (3404) | every | all | -4 347 (-23 593 .. 5 893) | -869 | 9 373 (1 875) | 3 055.75 | 52.7 | 0.74 | -0.66 | -9 372.8 | 2.76 / -1.42 | -0.284 | 5/6 |
| one (3404) | every | long | 2 879 (2 069 .. 3 702) | 576 | 137 (27) | 1 694.25 | 52.7 | 1.68 | 10.46 | -33.3 | 2.79 / -1.40 | 0.340 | 6/6 |
| one (3404) | every | short | -7 225 (-26 359 .. 2 711) | -1 445 | 9 376 (1 875) | 1 361.50 | 52.6 | 0.44 | -1.09 | -9 372.8 | 2.73 / -1.44 | -1.061 | 5/6 |
| usual (1504) | fine step | all | 2 226 (1 586 .. 2 919) | 445 | 74 (15) | 1 119.75 | 54.6 | 1.86 | 10.00 | -20.8 | 2.91 / -1.38 | 0.398 | 6/6 |
| usual (1504) | fine step | long | 974 (560 .. 1 436) | 195 | 83 (17) | 514.50 | 53.9 | 1.81 | 6.55 | -20.8 | 2.97 / -1.41 | 0.379 | 5/6 |
| usual (1504) | fine step | short | 1 251 (876 .. 1 648) | 250 | 54 (11) | 605.25 | 55.2 | 1.90 | 9.08 | -20.0 | 2.82 / -1.35 | 0.413 | 6/6 |
| usual (1504) | every | all | 4 974 (3 774 .. 6 254) | 995 | 231 (46) | 3 057.75 | 53.3 | 1.64 | 12.53 | -230.9 | 2.76 / -1.42 | 0.325 | 6/6 |
| usual (1504) | every | long | 3 020 (2 221 .. 3 843) | 604 | 106 (21) | 1 696.25 | 53.5 | 1.73 | 10.92 | -33.3 | 2.77 / -1.40 | 0.356 | 6/6 |
| usual (1504) | every | short | 1 954 (1 159 .. 2 767) | 391 | 231 (46) | 1 361.50 | 53.0 | 1.54 | 7.44 | -230.9 | 2.72 / -1.44 | 0.287 | 6/6 |

«All plus / all minus» is the sum of the pluses over the sum of the minuses (1.82 on one clock, fine step). The spec's 1.53 is another measure, a mean win over a mean loss: by that February - July gives 1.57.

### By month: $ / trades a grid / R a trade

| clock | contracts | side | Feb | Mar | Apr | May | Jun | Jul | Oct (seen) | Nov (seen) | Dec 1-18 (seen) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| one | fine step | all | 127 / 96 / 0.27 | 38 / 104 / 0.07 | 653 / 356 / 0.37 | 461 / 119 / 0.78 | 520 / 268 / 0.39 | 343 / 179 / 0.38 | 569 / 220 / 0.52 | 271 / 84 / 0.65 | 114 / 102 / 0.22 |
| one | fine step | long | 38 / 33 / 0.23 | -48 / 32 / -0.30 | 275 / 190 / 0.29 | 264 / 54 / 0.98 | 312 / 124 / 0.50 | 103 / 82 / 0.25 | 393 / 97 / 0.81 | 48 / 27 / 0.36 | 84 / 30 / 0.55 |
| one | fine step | short | 89 / 63 / 0.28 | 86 / 72 / 0.24 | 378 / 166 / 0.46 | 196 / 65 / 0.60 | 207 / 144 / 0.29 | 240 / 97 / 0.50 | 176 / 124 / 0.28 | 223 / 57 / 0.78 | 30 / 72 / 0.08 |
| one | every | all | 298 / 284 / 0.21 | 411 / 345 / 0.24 | 1 371 / 1 010 / 0.27 | 923 / 338 / 0.55 | -8 222 / 570 / -2.88 | 872 / 508 / 0.34 | 706 / 458 / 0.31 | 379 / 302 / 0.25 | 179 / 381 / 0.09 |
| one | every | long | 148 / 123 / 0.24 | 265 / 158 / 0.33 | 733 / 586 / 0.25 | 624 / 201 / 0.62 | 715 / 329 / 0.43 | 393 / 296 / 0.27 | 590 / 240 / 0.49 | 191 / 150 / 0.25 | 68 / 174 / 0.08 |
| one | every | short | 150 / 161 / 0.19 | 146 / 187 / 0.16 | 639 / 424 / 0.30 | 298 / 137 / 0.44 | -8 937 / 241 / -7.42 | 479 / 211 / 0.45 | 116 / 218 / 0.11 | 188 / 152 / 0.25 | 111 / 206 / 0.11 |
| usual | fine step | all | 142 / 96 / 0.30 | 57 / 104 / 0.11 | 634 / 356 / 0.36 | 459 / 119 / 0.77 | 572 / 268 / 0.43 | 362 / 179 / 0.40 | 615 / 220 / 0.56 | 277 / 84 / 0.66 | 108 / 102 / 0.21 |
| usual | fine step | long | 39 / 33 / 0.23 | -54 / 32 / -0.34 | 274 / 190 / 0.29 | 265 / 54 / 0.99 | 332 / 124 / 0.54 | 118 / 82 / 0.29 | 409 / 97 / 0.85 | 48 / 27 / 0.36 | 87 / 30 / 0.57 |
| usual | fine step | short | 104 / 63 / 0.33 | 111 / 72 / 0.31 | 360 / 166 / 0.43 | 194 / 65 / 0.60 | 240 / 144 / 0.33 | 244 / 97 / 0.50 | 206 / 124 / 0.33 | 229 / 57 / 0.80 | 21 / 72 / 0.06 |
| usual | every | all | 301 / 284 / 0.21 | 429 / 346 / 0.25 | 1 345 / 1 010 / 0.27 | 915 / 339 / 0.54 | 1 031 / 570 / 0.36 | 953 / 508 / 0.38 | 782 / 458 / 0.34 | 390 / 302 / 0.26 | 162 / 381 / 0.09 |
| usual | every | long | 139 / 123 / 0.23 | 258 / 160 / 0.32 | 754 / 586 / 0.26 | 616 / 202 / 0.61 | 793 / 329 / 0.48 | 461 / 296 / 0.31 | 630 / 240 / 0.52 | 191 / 150 / 0.25 | 45 / 174 / 0.05 |
| usual | every | short | 162 / 161 / 0.20 | 171 / 187 / 0.18 | 592 / 424 / 0.28 | 299 / 137 / 0.44 | 239 / 241 / 0.20 | 492 / 211 / 0.47 | 153 / 218 / 0.14 | 199 / 152 / 0.26 | 117 / 206 / 0.11 |

### Blows of 5 % by month (every order row of cell 1504, filled or not, one a coin, side and print)

| Feb | Mar | Apr | May | Jun | Jul | Oct (seen) | Nov (seen) | Dec 1-18 (seen) | Feb - Jul | 1 Oct - 18 Dec |
|---|---|---|---|---|---|---|---|---|---|---|
| 883 | 971 | 2 361 | 921 | 1 627 | 1 202 | 1 321 | 981 | 1 337 | 7 965 | 3 639 |

### Rows of § 4: the other cells, all sides, $ (largest fall $; trades); less live [95 % band]

| row | table | fine step | less live | every | less live |
|---|---|---|---|---|---|
| 2 ms in and out (9402) | read | 2 856 (54; 1 153.00) | 631 [348 .. 919] | 7 415 (137; 3 190.25) | 2 440 [1 708 .. 3 240] |
| 2 ms in and out (9402) | mended | 2 856 (54; 1 153.00) | 625 [344 .. 915] | 7 404 (146; 3 190.25) | 2 436 [1 702 .. 3 242] |
| P13 (9413) | read | 2 067 (79; 1 247.50) | -159 [-295 .. -38] | 4 490 (231; 3 434.00) | -485 [-763 .. -213] |
| P13 (9413) | mended | 2 072 (76; 1 247.50) | -159 [-295 .. -38] | 4 486 (239; 3 434.00) | -482 [-758 .. -210] |
| order's life 1 s (9430) | read | 2 132 (80; 820.50) | -94 [-276 .. 95] | 4 993 (237; 2 189.00) | 18 [-335 .. 380] |
| order's life 1 s (9430) | mended | 2 137 (80; 820.50) | -94 [-276 .. 95] | 4 987 (254; 2 189.00) | 19 [-334 .. 380] |
| one clock (3404) | one-clock-live | 2 141 (68; 1 119.75) | -90 [-173 .. -7] | -4 347 (9 373; 3 055.75) | -9 315 [-27 731 .. -43] |

### Rows of § 4, usual clock (`read/rows.tsv`): value [95 % band]; lots a grid in / rest

| row | fine step | every | off the fine step |
|---|---|---|---|
| $ on one deposit, blocks of 13 days | 2 226 [1 465 .. 3 015]; 1 120 | 4 974 [3 617 .. 6 531]; 3 058 | - |
| $ at the model's price (the same lots) | 3 058 [2 351 .. 3 807]; 1 120 | 7 013 [5 736 .. 8 434]; 3 058 | - |
| $ at the worst of the three prices (the same lots) | 1 541 [963 .. 2 164]; 1 120 | 2 956 [1 894 .. 4 144]; 3 058 | - |
| $ without LABUSDT | 2 044 [1 431 .. 2 706]; 1 088 | - | - |
| R, a book on a warm-up with a break less the rest | -0.123 [-0.371 .. 0.217]; 161 / 967 | -0.064 [-0.213 .. 0.098]; 448 / 2 664 | - |
| R, $ taken by the blow 413 000 and more less the rest | -0.163 [-0.350 .. 0.051]; 412 / 716 | -0.119 [-0.243 .. 0.021]; 724 / 2 387 | - |
| R, 100 000 $ in the book less the rest | -0.119 [-0.344 .. 0.119]; 393 / 700 | -0.065 [-0.196 .. 0.082]; 731 / 2 239 | - |
| R, 50 000 $ in the book less the rest | 0.055 [-0.129 .. 0.248]; 632 / 461 | 0.063 [-0.072 .. 0.214]; 1 384 / 1 585 | - |
| R, 200 000 $ in the book less the rest | -0.137 [-0.361 .. 0.089]; 194 / 899 | -0.142 [-0.322 .. 0.043]; 306 / 2 664 | - |
| R, first less repeated, rises alone | 0.208 [-0.072 .. 0.489]; 405 / 206 | 0.116 [-0.111 .. 0.341]; 820 / 560 | - |
| R, first less repeated | 0.295 [0.051 .. 0.555]; 721 / 407 | 0.232 [0.069 .. 0.402]; 1 961 / 1 150 | - |
| R, the day before over 850 M$ less the rest | -0.197 [-0.516 .. 0.185]; 128 / 1 000 | -0.057 [-0.310 .. 0.308]; 178 / 2 933 | - |
| R, the day before under 70 M$ less the rest | 0.100 [-0.147 .. 0.327]; 527 / 601 | -0.028 [-0.184 .. 0.117]; 1 970 / 1 141 | - |
| $ with the day before over 850 M$ | 144 [-43 .. 373]; 127 | 243 [34 .. 496]; 178 | - |
| $ with the day before under 70 M$ | 1 184 [677 .. 1 713]; 525 | 3 058 [2 024 .. 4 159]; 1 930 | - |
| $ with the day before 70 - 850 M$ | 879 [501 .. 1 282]; 451 | 1 601 [1 054 .. 2 149]; 917 | - |
| $ without the lots over 850 M$ | 2 038 [1 443 .. 2 684]; 974 | 4 640 [3 407 .. 5 958]; 2 843 | - |
| R, filled up to 1 s from the first print less later, before the deposit | 0.453 [0.270 .. 0.632]; 825 / 303 | 0.452 [0.344 .. 0.575]; 2 222 / 890 | 0.447 [0.282 .. 0.624]; 1 397 / 586 |
| $ without ESPORTSUSDT | - | 4 678 [3 537 .. 5 911]; 2 915 | - |

The 1 541 $ at the worst of the three prices is of the usual clock. On one clock with live's charge (cell 1504) the worst price gives 1 517 $; the 1 384 $ of the table below is charged from cell 3404's own lots.

### Rows of § 4, one clock (`one-clock/rows.tsv`; no-book charge from 3404's own lots, see above): value [95 % band]; lots a grid in / rest

By § 2a the charge is taken from cell 1504, so `one-clock-live/` is the reading. In `one-clock/` one lot, AGTUSDT long of 9 April, is charged -121.9 $ because BABYUSDT stands in the pool; by raw prints it made 14.9 $. The fall of 178.6 $ is that lot.

| row | fine step | every | off the fine step |
|---|---|---|---|
| $ on one deposit, blocks of 13 days | 2 009 [1 323 .. 2 748]; 1 120 | -6 189 [-24 965 .. 4 132]; 3 056 | - |
| $ at the model's price (the same lots) | 2 958 [2 257 .. 3 702]; 1 120 | 6 901 [5 641 .. 8 313]; 3 056 | - |
| $ at the worst of the three prices (the same lots) | 1 384 [747 .. 2 056]; 1 120 | -7 984 [-27 608 .. 2 743]; 3 056 | - |
| $ without LABUSDT | 1 827 [1 138 .. 2 534]; 1 088 | - | - |
| R, $ taken by the blow 413 000 and more less the rest | -0.112 [-0.329 .. 0.124]; 412 / 716 | 0.760 [-0.182 .. 2.541]; 724 / 2 387 | - |
| R, 100 000 $ in the book less the rest | -0.133 [-0.358 .. 0.113]; 393 / 700 | 0.721 [-0.233 .. 2.657]; 731 / 2 239 | - |
| R, 50 000 $ in the book less the rest | 0.045 [-0.136 .. 0.239]; 632 / 461 | 1.218 [-0.064 .. 3.854]; 1 384 / 1 585 | - |
| R, 200 000 $ in the book less the rest | -0.143 [-0.367 .. 0.089]; 194 / 899 | 0.485 [-0.411 .. 2.135]; 306 / 2 664 | - |
| R, first less repeated, rises alone | 0.243 [-0.090 .. 0.607]; 405 / 206 | -2.114 [-7.180 .. 0.363]; 820 / 560 | - |
| R, first less repeated | 0.276 [0.031 .. 0.545]; 721 / 407 | -0.705 [-2.789 .. 0.406]; 1 961 / 1 150 | - |
| R, the day before over 850 M$ less the rest | -0.136 [-0.464 .. 0.266]; 128 / 1 000 | 0.711 [-0.181 .. 2.360]; 178 / 2 933 | - |
| R, the day before under 70 M$ less the rest | -0.010 [-0.322 .. 0.263]; 527 / 601 | -1.146 [-3.318 .. -0.031]; 1 970 / 1 141 | - |
| $ with the day before over 850 M$ | 144 [-42 .. 372]; 127 | 242 [34 .. 497]; 178 | - |
| $ with the day before under 70 M$ | 979 [388 .. 1 549]; 525 | -8 007 [-27 715 .. 2 640]; 1 928 | - |
| $ with the day before 70 - 850 M$ | 859 [470 .. 1 267]; 451 | 1 496 [950 .. 2 039]; 917 | - |
| $ without the lots over 850 M$ | 1 814 [1 152 .. 2 508]; 974 | -6 531 [-26 296 .. 4 303]; 2 841 | - |
| R, filled up to 1 s from the first print less later, before the deposit | 0.462 [0.272 .. 0.656]; 825 / 303 | -0.393 [-2.222 .. 0.565]; 2 222 / 890 | -0.907 [-3.888 .. 0.625]; 1 397 / 586 |
| $ without ESPORTSUSDT | - | -6 433 [-26 044 .. 4 244]; 2 913 | - |

MPP / MPU: median of the engine's best and worst excursion of a lot, %. Month = the month of the exit, GMT+4. R = 5 $. Trades a month: `months.tsv`, `months-seen.tsv` (`tools/p42/tk1125/new-days/months.py`: counts only, the deposit's taking repeated; its totals equal the reader's for every side and set, its blows equal `counts.tsv`; it repeats the deposit's rule in Python, and В-367 asks Rust for a reading: its counts are right by the verifier's Rust, the next use goes into the reader); R a trade of a month = the reader's month $ / those trades / 5.

## The sentence (critic, 27.12; the 8 ms figure now measured, `flight-feb-jul.md`)

**May be told:**

> «Нет, это не дед энд: за февраль – июль, по замороженным заранее правилам, бэктест даёт +428 % от депозита 500 $, плюс во всех шести месяцах. По худшей цене выхода остаётся 303 %, при задержке 8 мс вместо 4 — около 280 – 300 % (движок сам переставил заявки; по пропорции октября – декабря было бы около 235 %). Декабрь слабый, но не слом: 6 $ в день, в феврале было 4,5, в марте 1,2. Просадка 14 %, в плохом полугодии ждать 20 – 35 %. Живьём не проверено главное: успевает ли наша заявка в рывке.»

**May not be said:** "six months nobody had looked at" (true: "the rule's numbers were not chosen on them"); "it earns" without "on a backtest"; 14 % as the fall to expect; "December is only noise"; "the queue eats it", "take all coins", "leverage is safe because the fall is 14 %"; 1 541 / 2 856 / 3 058 $ beside 2 141 $ (another clock).

## Not read, and why

- The set month by month beyond $, trades and R (fall, won %, Sharpe per month): the reader gives none.
- § 4 rows outside the launcher: «Список» (no tables), size by the money behind (H-540), H-571, H-549, H-561, H-568, H-581, the orders' life and fills by tips, the $ without live's largest fall; the two struck rows.
- «Three risk levers in one book» (H-601): its stage is on `t3/tk1125-risk-row`, not on master. Not read here. Another unit, `tk1125-newdays-2026-02-01_2026-07-31-risk` (`risk-srv.sh`), was running over this chain at 22:28 UTC; its tables are its owner's to report.
- Which coins, days or blows make a month: not examined (the next reader's work).

## What is now seen

1 February - 31 July 2026: opened by this run, read once, no second run. Seen before: 1 October - 18 December, and 19 - 25 December (В-380). This task touched no other day.

## The run (UTC, 26.12)

Risk row's push 21:05:48 · opening page on master seen 21:12 · launcher start 21:16:03 · new-range stage 21:35:14 (archive file names) · first read of a new day's trades 21:42:55 (engine lock) · counts pushed 22:17:58 · words committed and pushed 22:25:41 · end 22:25:48. 70 min.

Departures: the launcher's two commits (4601a7066, a4c0924ce) carry no `Co-Authored-By` line. Dry check of the coverage stage: a name without files stops with exit 1 but says nothing (the `grep` of an empty listing ends the script before its message); a broken link stops with exit 6 and curl's message. No run can reach the first case (names come from the listed files); not repaired.
