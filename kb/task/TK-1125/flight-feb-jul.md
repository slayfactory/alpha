# TK-1125: the flight curve on 1 February - 31 July 2026 (order's flight 2 - 8 ms, lives live and 1 s)

**Not false: at 8 ms the engine, moving its own orders, leaves 1 505 $ of 2 141 $ (1 411 $ without one BABYUSDT fill), above the half, 1 070 $.** Fine step, one clock, one 500 $ deposit a grid, mean of four grids. Backtest; nothing was chosen from these tables; August and September not touched.

**Thesis (written before the run):** the look's 2 141 $ is at 4 ms on one clock; it is false as a strategy for a slower line if 8 ms leaves less than half of it by the engine's own refill. The critic's two estimates before the run: 1 177 $ by the ratio of the seen days, 927 $ as a floor with nothing refilled.

**Run:** engine `alpha-wickentry.1ac79503` (frozen), reader `alpha-wickentry.b48be59a`, the look's contexts, warm books and charge pool; one pass of new cells 2005 / 2006 / 1808 (live at 5 / 6 / 8 ms) and 3755 / 3765 / 3785 (1 s at 5 / 6 / 8 ms) beside 1504. `bf` = `ml` = the flight, `book stop-news` at the same flight, mended exits, LYNUSDT out. Charge for a lot without a walked exit: cell 1504's walked lots, as `one-clock-live` (the lots it touches are counted below). Tables beside: `flight-feb-jul/`; glue `tools/p42/tk1125/flight-feb-jul/srv.sh`, counts `flight-feb-jul/counts.rs`.

**Gate:** 4 ms live = 2 141.19 $ / 1 119.75 trades / fall 68.06 $, equal to `one-clock-live`.

Columns: "mean win / mean loss" is the spec's plus / minus; "all plus / all minus" is the sum of won lots over the sum of lost ones.

## Reading

- The curve is flat from 4 to 6 ms (2 141 / 2 092 / 2 133 $) and drops at 8 ms (1 505 $). 2 ms gives 2 801 $, +660 $ on 4 ms: on the seen days (usual clock) 2 ms was worth much more in proportion (1 519 against 955 $ on one clock).
- The 1 s order earns 70 - 130 $ less than live at every flight on 33 - 37 % fewer trades; its fall is higher at 4 ms (74 against 68 $) and a little lower at 5, 6, 8 (73 / 85, 70 / 76, 81 / 82). The seen days' "smaller fall in every row" is not repeated.
- At the worst of the three exit prices 8 ms keeps 1 055 $ fine step (211 %).

## Where the dollars sit in time

In February - July 16 of 100 $ are filled in the first ms our order can fill (seen days 51), 56 within 4 ms (74), 82 under 10 ms (82): by 10 ms the two ranges are the same, inside them the second push comes later. The stored columns of the stick and of the turn do not move (size 6.02 against 6.08 %, fastest second 5.9 against 5.9 %, print to arrival 7 against 8 ms); the coins do: 100 coins against 53, the five busiest hold 28 % of the lots against 49, the coin's day before 91 against 141 M$. One reading, not tested: a wider and thinner list of coins turns slower. The gap between prints is not stored. The $ of the lateness table use cell 3404's own charge pool (2 142.2 $ against 2 141.2 $).

## Fine step (the book)

| life, flight ms | days | $ | % of 500 $ | largest fall $ | trades | won % | mean win / mean loss | all plus / all minus | Sharpe | worst $ | R a trade | long / short $ | months $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **live, 2** | Feb - Jul | **2 801** | 560 | **67** | 1 153.00 | 56.7 | 1.65 | 2.15 | 12.1 | -22.4 | 0.486 | 1 427 / 1 374 | 257 / 222 / 863 / 469 / 590 / 399 |
| | Oct - Dec, usual clock (`delay-curve.md`) | 1 519 | 304 | 42 | 457 | 61 | 1.66 | 2.60 | 12.1 | -20 | 0.665 | 648 / 872 | 934 / 302 / 284 |
| **live, 4** | Feb - Jul | **2 141** | 428 | **68** | 1 119.75 | 53.6 | 1.57 | 1.82 | 9.7 | -23.7 | 0.382 | 945 / 1 196 | 127 / 38 / 653 / 461 / 520 / 343 |
| | Oct - Dec | 955 | 191 | 52 | 406 | 56.1 | 1.53 | 1.95 | 9.9 | -17.4 | 0.470 | 526 / 429 | 569 / 271 / 114 |
| **live, 5** | Feb - Jul | **2 092** | 418 | **85** | 1 111.00 | 53.6 | 1.55 | 1.79 | 9.8 | -20.0 | 0.377 | 887 / 1 205 | 114 / 31 / 656 / 438 / 563 / 290 |
| | Oct - Dec | 814 | 163 | 48 | 394 | 54.9 | 1.51 | 1.83 | 7.8 | -18.5 | 0.413 | 518 / 296 | 501 / 215 / 98 |
| **live, 6** | Feb - Jul | **2 133** | 427 | **76** | 1 094.50 | 52.9 | 1.61 | 1.81 | 9.1 | -29.9 | 0.390 | 950 / 1 183 | 87 / 52 / 628 / 441 / 624 / 301 |
| | Oct - Dec | 651 | 130 | 53 | 384 | 51.6 | 1.53 | 1.63 | 7.1 | -16.6 | 0.339 | 370 / 281 | 465 / 173 / 13 |
| **live, 8** | Feb - Jul | **1 505** | 301 | **82** | 1 024.25 | 50.6 | 1.53 | 1.57 | 7.6 | -20.0 | 0.294 | 531 / 974 | 93 / -13 / 523 / 305 / 423 / 174 |
| | Oct - Dec | 524 | 105 | 52 | 363 | 50.9 | 1.47 | 1.52 | 6.0 | -19.1 | 0.289 | 306 / 217 | 346 / 123 / 55 |
| **1 s, 4** | Feb - Jul | **2 047** | 409 | **74** | 820.50 | 56.8 | 1.62 | 2.13 | 9.9 | -23.7 | 0.499 | 1 018 / 1 029 | 80 / 58 / 668 / 462 / 473 / 305 |
| | Oct - Dec | 891 | 178 | 41 | 286 | 60.6 | 1.55 | 2.38 | 10.4 | -17.4 | 0.623 | 449 / 443 | 491 / 262 / 138 |
| **1 s, 5** | Feb - Jul | **1 969** | 394 | **73** | 798.00 | 56.9 | 1.59 | 2.09 | 10.0 | -20.0 | 0.493 | 929 / 1 039 | 76 / 55 / 625 / 434 / 516 / 263 |
| | Oct - Dec | 723 | 145 | 38 | 268 | 59.3 | 1.49 | 2.18 | 8.1 | -18.5 | 0.539 | 416 / 307 | 409 / 204 / 109 |
| **1 s, 6** | Feb - Jul | **2 039** | 408 | **70** | 785.50 | 55.9 | 1.70 | 2.15 | 9.2 | -29.9 | 0.519 | 1 021 / 1 018 | 44 / 81 / 613 / 438 / 581 / 283 |
| | Oct - Dec | 633 | 127 | 45 | 257 | 56.0 | 1.57 | 2.01 | 7.8 | -16.6 | 0.493 | 303 / 330 | 403 / 191 / 39 |
| **1 s, 8** | Feb - Jul | **1 373** | 275 | **81** | 703.00 | 53.0 | 1.57 | 1.77 | 7.2 | -20.0 | 0.391 | 622 / 751 | 45 / -10 / 520 / 302 / 366 / 150 |
| | Oct - Dec | 508 | 102 | 37 | 226 | 55.0 | 1.54 | 1.88 | 6.8 | -13.9 | 0.450 | 225 / 283 | 281 / 142 / 85 |

**The one lot inside the 6 and 8 ms rows of the fine step.** At 6 and 8 ms the BABYUSDT short of 5 June fills at 0.32 against a market of 0.0137 (its ask side was empty), so by its own price it is a fine-step lot, and its exit at 0.01388 pays +94.7 $ a grid. The table above holds it, as the rule reads it. Without it: live 6 ms **2 038 $**, live 8 ms **1 411 $** (281 %), 1 s 6 ms 1 945 $, 1 s 8 ms 1 278 $; falls unchanged. At 2, 4 and 5 ms the fine step does not change.

## Every contract, February - July without the BABYUSDT lot

| life, flight ms | days | $ | % of 500 $ | largest fall $ | trades | won % | mean win / mean loss | all plus / all minus | Sharpe | worst $ | R a trade | long / short $ | months $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **live, 2** | Feb - Jul | **7 292** | 1 458 | **92** | 3 186.25 | 56.0 | 1.61 | 2.05 | 16.9 | -33.3 | 0.458 | 4 370 / 2 922 | 661 / 974 / 2 344 / 1 086 / 1 318 / 910 |
| | Oct - Dec, usual clock (`delay-curve.md`) | 2 552 | 510 | - | - | - | - | - | - | - | - | - | - |
| **live, 4** | Feb - Jul | **5 026** | 1 005 | **123** | 3 054.75 | 52.7 | 1.49 | 1.66 | 13.1 | -33.3 | 0.329 | 2 879 / 2 147 | 298 / 411 / 1 371 / 923 / 1 151 / 872 |
| | Oct - Dec | 1 264 | 253 | 143 | 1 142 | 48.8 | 1.48 | 1.41 | 8.4 | -26.2 | 0.221 | 850 / 414 | 706 / 379 / 179 |
| **live, 5** | Feb - Jul | **4 567** | 913 | **163** | 3 025.50 | 52.3 | 1.44 | 1.58 | 11.9 | -33.3 | 0.302 | 2 602 / 1 965 | 197 / 378 / 1 252 / 857 / 1 156 / 727 |
| | Oct - Dec | 1 057 | 211 | 168 | 1 119 | 48.4 | 1.44 | 1.34 | 6.9 | -26.2 | 0.189 | 795 / 262 | 604 / 373 / 80 |
| **live, 6** | Feb - Jul | **4 068** | 814 | **130** | 2 950.75 | 51.5 | 1.43 | 1.52 | 11.6 | -33.3 | 0.276 | 2 210 / 1 859 | 199 / 338 / 1 073 / 843 / 918 / 697 |
| | Oct - Dec | 865 | 173 | 190 | 1 111 | 47.3 | 1.41 | 1.27 | 5.8 | -61.0 | 0.156 | 669 / 196 | 548 / 304 / 13 |
| **live, 8** | Feb - Jul | **2 350** | 470 | **175** | 2 737.75 | 49.3 | 1.34 | 1.30 | 7.7 | -36.3 | 0.172 | 1 149 / 1 201 | 176 / 84 / 622 / 523 / 580 / 365 |
| | Oct - Dec | 787 | 157 | 164 | 1 072 | 47.0 | 1.41 | 1.25 | 5.7 | -61.0 | 0.147 | 571 / 216 | 450 / 224 / 114 |
| **1 s, 4** | Feb - Jul | **5 058** | 1 012 | **95** | 2 186.00 | 55.7 | 1.58 | 1.99 | 14.8 | -27.5 | 0.463 | 3 068 / 1 990 | 339 / 441 / 1 389 / 897 / 1 141 / 851 |
| | Oct - Dec | 1 215 | 243 | 98 | 745 | 50.7 | 1.57 | 1.61 | 9.7 | -26.2 | 0.326 | 729 / 486 | 615 / 359 / 242 |
| **1 s, 5** | Feb - Jul | **4 574** | 915 | **139** | 2 137.00 | 55.3 | 1.51 | 1.87 | 13.5 | -26.9 | 0.428 | 2 764 / 1 809 | 256 / 414 / 1 206 / 828 / 1 149 / 721 |
| | Oct - Dec | 917 | 183 | 120 | 710 | 49.6 | 1.49 | 1.46 | 7.7 | -26.2 | 0.258 | 640 / 277 | 486 / 335 / 96 |
| **1 s, 6** | Feb - Jul | **4 196** | 839 | **97** | 2 062.50 | 54.5 | 1.52 | 1.82 | 13.6 | -33.0 | 0.407 | 2 452 / 1 743 | 239 / 382 / 1 103 / 804 / 942 / 726 |
| | Oct - Dec | 846 | 169 | 117 | 701 | 48.9 | 1.48 | 1.41 | 6.5 | -61.0 | 0.242 | 585 / 261 | 480 / 325 / 41 |
| **1 s, 8** | Feb - Jul | **2 463** | 493 | **148** | 1 815.25 | 51.5 | 1.40 | 1.48 | 8.8 | -36.3 | 0.271 | 1 431 / 1 032 | 220 / 109 / 657 / 500 / 582 / 394 |
| | Oct - Dec | 741 | 148 | 92 | 644 | 48.0 | 1.50 | 1.39 | 6.8 | -61.0 | 0.230 | 458 / 282 | 371 / 234 / 136 |

## $ at the worst of the three exit prices, February - July

| life, flight ms | fine step $ (BABYUSDT out) | the same at own price | every contract $ (BABYUSDT out) | the same at own price |
|---|---|---|---|---|
| live, 4 | 1 517 | 2 141 | 3 231 | 5 026 |
| live, 8 | 1 055 | 1 411 | 1 359 | 2 350 |
| 1 s, 4 | 1 533 | 2 047 | 3 591 | 5 058 |
| 1 s, 8 | 1 019 | 1 278 | 1 757 | 2 463 |

## Lots that carry a charge (no walked exit), a grid

| life, flight ms | fine step: of the deposit's lots | every contract: of the deposit's lots |
|---|---|---|
| live, 2 | 38.50 of 1 153.00 (3.3 %) | 145.00 of 3 187.25 (4.5 %) |
| live, 4 | 36.50 of 1 119.75 (3.3 %) | 132.00 of 3 055.75 (4.3 %) |
| live, 5 | 35.50 of 1 111.00 (3.2 %) | 132.00 of 3 025.50 (4.4 %) |
| live, 6 | 34.50 of 1 094.50 (3.2 %) | 129.00 of 2 951.75 (4.4 %) |
| live, 8 | 33.50 of 1 024.25 (3.3 %) | 121.00 of 2 738.75 (4.4 %) |
| 1 s, 4 | 28.00 of 820.50 (3.4 %) | 90.00 of 2 187.00 (4.1 %) |
| 1 s, 5 | 26.00 of 798.00 (3.3 %) | 89.00 of 2 137.00 (4.2 %) |
| 1 s, 6 | 25.00 of 785.50 (3.2 %) | 84.00 of 2 063.50 (4.1 %) |
| 1 s, 8 | 23.00 of 703.00 (3.3 %) | 75.00 of 1 816.25 (4.1 %) |

## When the lots of 4 ms live filled, fine step (one clock)

| filled after the order's arrival | Oct - Dec: of 100 lots / of 100 $ | Feb - Jul: of 100 lots / of 100 $ |
|---|---|---|
| in the first ms (1 ms) | 30 / 51 | 15 / 16 |
| 2 ms | 39 / 62 | 22 / 26 |
| 4 ms | 45 / 74 | 37 / 56 |
| under 10 ms | 50 / 82 | 51 / 82 |

| stored column of those lots | Oct - Dec | Feb - Jul |
|---|---|---|
| stick: blow_pct, % (median) | 6.081 | 6.020 |
| stick: its fastest 1 s, max1s_pct (median) | 5.901 | 5.905 |
| ms from the 5 % print to the order's arrival (median) | 8 | 7 |
| the coin's $ of the day before, M$ (median) | 141.4 | 90.7 |
| coins / share of lots of the five busiest, % | 53 / 49 | 100 / 28 |
| ms from the arrival to the fill (median) | 10 | 9 |

Feb-Jul: 1119.75 lots a grid, 2142.2 $, earliest fill 1 ms after the arrival.

seen: 406.25 lots a grid, 954.8 $, earliest fill 1 ms after the arrival.

## Checks, and what differs

- Engine: cell 1504's fills are byte-equal to the look's on all four grids.
- Walk: the rows of cells 1504 and 3404 (12 445 each) equal the look's in every column but the book age of one SIRENUSDT lot without a book (2 254 against 2 255 ms, four grids); no $ differ.
- `counts.rs` takes the 500 $ deposit again and its lots equal the reader's `trades` in every row.
- The walk ran on a link farm of the look's warm store; 1 088 coin-hours the new exits asked for were built (25 566 MB down, 153 MB kept), 49 have no vendor file. The look's files were not written.
- The BABYUSDT lot is taken out of every one-clock cell for the every-contract rows (28 walk rows). Other lots off the fine step can be as odd (2 ms live: one lot -148 $).
- The seen days' 2 ms row is the usual clock (`delay-curve.md`), its "all plus / all minus" is derived from mean win / loss and the share won.
- Walls: engine 239 / 190 / 197 / 190 s a grid (base 181 s for 4 cells; 7 cells here), stop-news 42 s, warm books 331 s, walk 120 s, readings 317 s.
