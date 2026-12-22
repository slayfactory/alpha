# TK-1125: the line waits N ms without a new extreme before the send (PS-1491 as amended by PS-1492)

Seen days 1 Oct – 18 Dec 2026, old list, LYNUSDT out: a direction for the spec, no proof. Tables only; not read by the critic or the verifier.

## Result
- MAIN (source 4 %, N = 2 ms against N = 0, 4 ms, real price): **«still hangs on the ms»**. Spread between the two ties 176 $ (0.26 of the worse sum) against 106 $ (0.15) at N = 0; the worse sum 677 $ [231..1189].
- Money of patience at MAIN: engine tie −21 $ [−315..257] (2.8 SE 408), after tie +48 $ [−350..437] (2.8 SE 561). No word.
- For the spec (smallest N from which on the spread stays under half of N = 0's): source 4 % N = 4 (worse 555 $ [204..929] against 698 at N = 0, spread 30 $), source 5 % N = 1 (527 $ [172..938] against 378, spread 2 $). Neither difference to N = 0 is outside its band.
- The same pair on source 5 % (not MAIN) reads «no longer hangs on the ms»: spread 114 $ against 256 $.
- The choice price: the chosen N jumps between months (4, 0, 20 on source 4 %); read on the third month it gives 634 $ against 592 $ for the mean of all N (source 5 %: 505 against 422).
- The entry delay moves the sum more than N does: source 4 %, N = 0: 1620 / 698 / 244 $ at 2 / 4 / 8 ms.
- At a 2 ms entry waiting costs: N = 8 against N = 0 is below zero under both ties, both robots; N = 2 too on source 4 % at the model price.

## What was run
- Engine keys: `bn=N` (ms) for `bx=2`: the order is sent at the first print at which the bounce has been seen since the last new extreme and N ms have passed since that extreme printed; no condition on the price at the send but beyond the extreme. `bi=1`: the prints of the arrival millisecond stand after the order (the «after» tie). Both off by default. Unit tests: `src/wickentry/blow_tests.rs`, `bn_*`, `bi_*`.
- 66 cells, one pass, 4 grids, one deposit of 500 $; real price = the capped walk (`book walk`, tape cap), tables `book wait`. No own cancel (`bx=3`) in any cell. Unknown exits are not in the real sum (1.2 – 1.8 % of exits).
- Gate: **pass**. N = 0 under the engine's tie equals the stored cells 421 and 401: `fills` and `blow-orders` without one differing row.
- One asymmetry: at N = 0 a rejected order is sent again when the robot learns of the rejection (as the stored cells do); at N ≥ 1 at the first print from then on (PS-1492 point 3).

## Every row, real price ($ a 500 $ deposit, mean of 4 grids, band by 3-day blocks)
«worse» is the cell's number; N−0 is taken under one tie, its 2.8 SE first; «differ» = trades a grid whose fill differs between the ties; «5 ms» = the arrival 1 ms later.

| robot | entry | N | worse | engine | after | spread (share) | differ | engine: 2.8SE; N−0 | after: 2.8SE; N−0 | 5 ms |
|---|---|---|---|---|---|---|---|---|---|---|
| 4pc | 2 | 0 | **1620** [891..2487] | 1620 [891..2487] | 2038 [1285..2918] | 418 (0.26) | 448 | – | – | – |
| 4pc | 2 | 2 | **1251** [696..1899] | 1251 [696..1899] | 1263 [691..1926] | 12 (0.01) | 214 | 581; -368 [-785..35] | 597; -775 [-1197..-368] | – |
| 4pc | 2 | 8 | **417** [71..781] | 417 [71..781] | 459 [131..801] | 41 (0.10) | 11 | 980; -1202 [-1933..-561] | 997; -1579 [-2321..-938] | – |
| 4pc | 4 | 0 | **698** [176..1297] | 698 [176..1297] | 804 [262..1370] | 106 (0.15) | 323 | – | – | 547 |
| 4pc | 4 | whole | **878** [438..1353] | 878 [438..1353] | 1158 [651..1704] | 280 (0.32) | 210 | 448; +179 [-134..489] | 571; +353 [-47..765] | 956 |
| 4pc | 4 | 1 | **840** [381..1324] | 840 [381..1324] | 988 [398..1648] | 148 (0.18) | 257 | 402; +142 [-152..405] | 416; +184 [-86..492] | 943 |
| 4pc | 4 | 2 | **677** [231..1189] | 677 [231..1189] | 853 [411..1383] | 176 (0.26) | 137 | 408; -21 [-315..257] | 561; +48 [-350..437] | 693 |
| 4pc | 4 | 4 | **555** [204..929] | 555 [204..929] | 585 [229..959] | 30 (0.05) | 39 | 575; -143 [-567..257] | 684; -219 [-699..256] | 470 |
| 4pc | 4 | 8 | **406** [57..768] | 430 [117..764] | 406 [57..768] | 24 (0.06) | 8 | 581; -269 [-685..136] | 742; -399 [-931..112] | 416 |
| 4pc | 4 | 20 | **379** [87..691] | 384 [85..713] | 379 [87..691] | 5 (0.01) | 4 | 575; -314 [-724..89] | 739; -426 [-958..95] | 392 |
| 4pc | 8 | 0 | **244** [-113..585] | 244 [-113..585] | 302 [-31..594] | 58 (0.24) | 178 | – | – | – |
| 4pc | 8 | 2 | **447** [20..936] | 447 [20..936] | 502 [74..965] | 56 (0.12) | 85 | 401; +202 [-67..490] | 485; +200 [-109..562] | – |
| 4pc | 8 | 8 | **344** [32..666] | 361 [47..683] | 344 [32..666] | 16 (0.05) | 10 | 418; +117 [-169..410] | 394; +42 [-218..325] | – |
| 5pc | 2 | 0 | **1070** [549..1637] | 1070 [549..1637] | 1328 [729..1977] | 257 (0.24) | 290 | – | – | – |
| 5pc | 2 | 2 | **828** [445..1278] | 828 [445..1278] | 920 [481..1411] | 92 (0.11) | 154 | 397; -242 [-534..13] | 382; -407 [-692..-157] | – |
| 5pc | 2 | 8 | **327** [83..596] | 327 [83..596] | 358 [125..621] | 31 (0.10) | 7 | 658; -744 [-1229..-299] | 755; -970 [-1532..-460] | – |
| 5pc | 4 | 0 | **378** [-7..780] | 378 [-7..780] | 634 [229..1085] | 256 (0.68) | 203 | – | – | 566 |
| 5pc | 4 | whole | **660** [356..1010] | 660 [356..1010] | 810 [406..1300] | 150 (0.23) | 141 | 348; +282 [51..535] | 450; +176 [-151..495] | 724 |
| 5pc | 4 | 1 | **527** [172..938] | 527 [172..938] | 529 [187..926] | 2 (0.00) | 168 | 344; +149 [-88..391] | 398; -105 [-394..164] | 552 |
| 5pc | 4 | 2 | **529** [240..854] | 529 [240..854] | 643 [299..1064] | 114 (0.22) | 93 | 471; +151 [-186..467] | 513; +9 [-375..334] | 514 |
| 5pc | 4 | 4 | **457** [196..763] | 457 [196..763] | 511 [253..803] | 54 (0.12) | 26 | 565; +79 [-314..476] | 528; -123 [-499..244] | 370 |
| 5pc | 4 | 8 | **326** [85..600] | 338 [101..607] | 326 [85..600] | 12 (0.04) | 3 | 587; -39 [-448..374] | 613; -308 [-751..114] | 337 |
| 5pc | 4 | 20 | **313** [76..580] | 313 [76..580] | 313 [76..580] | 0 (0.00) | 1 | 577; -65 [-466..350] | 608; -321 [-760..104] | 322 |
| 5pc | 8 | 0 | **315** [31..601] | 315 [31..601] | 422 [151..695] | 107 (0.34) | 123 | – | – | – |
| 5pc | 8 | 2 | **297** [72..543] | 297 [72..543] | 331 [106..580] | 34 (0.11) | 55 | 326; -18 [-237..220] | 378; -91 [-358..163] | – |
| 5pc | 8 | 8 | **283** [54..540] | 287 [57..548] | 283 [54..540] | 3 (0.01) | 11 | 340; -28 [-254..219] | 348; -139 [-376..109] | – |

`whole` = the older reading of the whole millisecond; it is no point of the row of N.

## Beside: other prices (entry 4 ms; all rows in `line-wait-table.tsv`)
`cut_own` = the price capped at our own side's print; `after_book` = the next book stamped strictly after the moment.

| robot | entry | N | price | worse | engine | after | spread (share) |
|---|---|---|---|---|---|---|---|
| 4pc | 4 | 0 | model | 1033 [435..1728] | 1033 | 1253 | 220 (0.21) |
| 4pc | 4 | 2 | model | 952 [493..1499] | 952 | 1152 | 200 (0.21) |
| 4pc | 4 | 8 | model | 630 [279..1017] | 652 | 630 | 23 (0.04) |
| 4pc | 4 | 0 | cut_own | 483 [-55..1080] | 483 | 541 | 57 (0.12) |
| 4pc | 4 | 2 | cut_own | 586 [155..1070] | 586 | 720 | 134 (0.23) |
| 4pc | 4 | 8 | cut_own | 368 [21..727] | 391 | 368 | 23 (0.06) |
| 4pc | 4 | 0 | after_book | 564 [28..1152] | 564 | 705 | 142 (0.25) |
| 4pc | 4 | 2 | after_book | 627 [186..1131] | 627 | 788 | 161 (0.26) |
| 4pc | 4 | 8 | after_book | 406 [62..766] | 426 | 406 | 20 (0.05) |
| 5pc | 4 | 0 | model | 578 [178..1030] | 578 | 863 | 286 (0.49) |
| 5pc | 4 | 2 | model | 669 [326..1072] | 669 | 801 | 132 (0.20) |
| 5pc | 4 | 8 | model | 439 [172..760] | 450 | 439 | 12 (0.03) |
| 5pc | 4 | 0 | cut_own | 255 [-115..627] | 255 | 486 | 231 (0.91) |
| 5pc | 4 | 2 | cut_own | 497 [212..819] | 497 | 592 | 95 (0.19) |
| 5pc | 4 | 8 | cut_own | 309 [70..581] | 321 | 309 | 12 (0.04) |
| 5pc | 4 | 0 | after_book | 336 [-43..719] | 336 | 563 | 228 (0.68) |
| 5pc | 4 | 2 | after_book | 520 [224..859] | 520 | 625 | 105 (0.20) |
| 5pc | 4 | 8 | after_book | 315 [77..577] | 326 | 315 | 12 (0.04) |

## Full metrics, entry 4 ms, real price (all N in `line-wait-metrics.tsv`)
| robot | N | tie | $ | trades | wins | win/loss | dd mean / worst | Sharpe | worst | chain $ (lots) | MFE / MAE bps | Oct / Nov / Dec | long / short | without 10 best | without 2 coins | fill by the wait ≤10 / ≤50 / ≤1000 ms / later, $ (trades) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 4pc | 0 | engine | 698 | 649 | 311 | 1.51 | 157 / 158 | 5.6 | -21 | -61 (7) | 265 / -144 | 255 / 343 / 101 | 344 / 354 | 436 | 355 | 588 (303) / -6 (44) / 90 (156) / 26 (146) |
| 4pc | 0 | after | 804 | 684 | 336 | 1.46 | 165 / 166 | 6.3 | -21 | -61 (7) | 276 / -145 | 311 / 323 / 170 | 390 / 414 | 544 | 412 | 676 (364) / -20 (36) / 86 (150) / 62 (134) |
| 4pc | whole | engine | 878 | 524 | 270 | 1.56 | 66 / 69 | 7.6 | -18 | -35 (5) | 296 / -146 | 487 / 268 / 123 | 418 / 460 | 621 | 517 | 684 (200) / -66 (34) / 147 (128) / 113 (162) |
| 4pc | whole | after | 1158 | 543 | 292 | 1.62 | 65 / 68 | 9.0 | -18 | -35 (5) | 308 / -142 | 606 / 318 / 234 | 581 / 577 | 902 | 742 | 953 (232) / -56 (31) / 161 (124) / 100 (155) |
| 4pc | 2 | engine | 677 | 526 | 261 | 1.52 | 91 / 93 | 6.6 | -18 | -39 (7) | 273 / -142 | 342 / 189 / 146 | 310 / 367 | 432 | 442 | 482 (156) / -31 (34) / 160 (162) / 65 (173) |
| 4pc | 2 | after | 853 | 544 | 274 | 1.58 | 78 / 88 | 7.9 | -18 | -39 (7) | 280 / -142 | 428 / 224 / 201 | 358 / 494 | 592 | 550 | 612 (181) / -37 (33) / 177 (158) / 101 (171) |
| 4pc | 4 | engine | 555 | 439 | 214 | 1.55 | 78 / 78 | 6.3 | -18 | -39 (7) | 265 / -146 | 229 / 203 / 123 | 202 / 353 | 271 | 376 | 231 (50) / -30 (32) / 220 (166) / 134 (190) |
| 4pc | 4 | after | 585 | 451 | 218 | 1.58 | 78 / 78 | 6.7 | -18 | -39 (7) | 266 / -144 | 271 / 186 / 128 | 221 / 365 | 301 | 388 | 265 (61) / -33 (30) / 204 (168) / 150 (192) |
| 5pc | 0 | engine | 378 | 418 | 191 | 1.59 | 79 / 80 | 4.0 | -19 | -32 (3) | 303 / -162 | 320 / 32 / 26 | 264 / 114 | 120 | 122 | 246 (197) / -51 (30) / 180 (104) / 3 (86) |
| 5pc | 0 | after | 634 | 428 | 211 | 1.62 | 60 / 66 | 6.2 | -19 | -32 (3) | 325 / -159 | 388 / 193 / 53 | 332 / 302 | 373 | 289 | 488 (224) / -47 (26) / 176 (102) / 17 (76) |
| 5pc | whole | engine | 660 | 365 | 186 | 1.68 | 43 / 46 | 8.3 | -18 | -20 (6) | 341 / -160 | 435 / 125 / 100 | 410 / 250 | 403 | 345 | 439 (143) / -65 (24) / 164 (100) / 121 (98) |
| 5pc | whole | after | 810 | 373 | 198 | 1.70 | 44 / 48 | 7.8 | -18 | -20 (6) | 349 / -157 | 514 / 162 / 134 | 476 / 334 | 550 | 433 | 592 (159) / -49 (20) / 172 (98) / 96 (96) |
| 5pc | 2 | engine | 529 | 353 | 172 | 1.69 | 61 / 63 | 7.0 | -17 | -31 (3) | 315 / -159 | 310 / 114 / 105 | 386 / 143 | 279 | 254 | 292 (105) / -11 (23) / 175 (119) / 72 (106) |
| 5pc | 2 | after | 643 | 363 | 182 | 1.72 | 50 / 53 | 6.9 | -17 | -31 (3) | 323 / -158 | 392 / 118 / 134 | 420 / 223 | 380 | 336 | 396 (125) / -17 (22) / 175 (113) / 90 (103) |
| 5pc | 4 | engine | 457 | 304 | 150 | 1.66 | 37 / 40 | 6.8 | -17 | -31 (3) | 299 / -163 | 255 / 131 / 71 | 305 / 152 | 203 | 246 | 169 (38) / 10 (22) / 192 (124) / 87 (120) |
| 5pc | 4 | after | 511 | 312 | 156 | 1.69 | 37 / 40 | 7.4 | -17 | -31 (3) | 301 / -160 | 292 / 125 / 94 | 330 / 181 | 258 | 243 | 220 (43) / 2 (21) / 184 (126) / 105 (122) |

## How much rests on the first 10 ms
MAIN's pair, source 4 %, engine tie: of 698 $ at N = 0, 588 $ come from fills within 10 ms of the arrival (303 of 649 trades); of 677 $ at N = 2, 482 $ (156 of 526).

## Blows bought without the wait and not with it (entry 4 ms, a grid, real $)
| robot | N | tie | bought at N = 0 only: blows, $ | bought with the wait only: blows, $ |
|---|---|---|---|---|
| 4pc | whole | engine | 156.2, 598 | 29.0, 138 |
| 4pc | 1 | engine | 70.5, 277 | 37.0, 208 |
| 4pc | 2 | engine | 143.2, 651 | 20.8, 136 |
| 4pc | 4 | engine | 211.8, 935 | 2.0, 21 |
| 4pc | 8 | engine | 234.8, 983 | 0.0, 0 |
| 4pc | 20 | engine | 251.0, 1009 | 0.0, 0 |
| 4pc | whole | after | 170.0, 591 | 26.8, 176 |
| 4pc | 1 | after | 83.0, 398 | 39.8, 208 |
| 4pc | 2 | after | 161.2, 850 | 19.8, 110 |
| 4pc | 4 | after | 236.8, 1040 | 3.0, 21 |
| 4pc | 8 | after | 269.5, 1176 | 0.0, 0 |
| 4pc | 20 | after | 286.0, 1175 | 0.0, 0 |
| 5pc | whole | engine | 68.2, 301 | 13.8, 118 |
| 5pc | 1 | engine | 39.0, 198 | 21.8, 108 |
| 5pc | 2 | engine | 76.8, 334 | 12.0, 103 |
| 5pc | 4 | engine | 115.2, 485 | 1.0, 12 |
| 5pc | 8 | engine | 132.0, 552 | 0.0, 0 |
| 5pc | 20 | engine | 141.8, 545 | 0.0, 0 |
| 5pc | whole | after | 70.8, 334 | 15.0, 137 |
| 5pc | 1 | after | 49.5, 289 | 24.0, 105 |
| 5pc | 2 | after | 77.8, 453 | 13.0, 136 |
| 5pc | 4 | after | 117.8, 584 | 2.0, 21 |
| 5pc | 8 | after | 141.5, 757 | 0.0, 0 |
| 5pc | 20 | after | 151.2, 779 | 0.0, 0 |

## The choice price (N chosen on two months by the spec's rule, read on the third; worse tie)
| robot | price | Oct: N, $ | Nov: N, $ | Dec: N, $ | sum | mean of all N |
|---|---|---|---|---|---|---|
| 4pc | real | 4, 229 | 0, 323 | 20, 82 | 634 | 592 |
| 4pc | cut_own | 0, 124 | 0, 286 | 20, 65 | 475 | 500 |
| 4pc | after_book | 0, 217 | 0, 263 | 8, 89 | 570 | 550 |
| 5pc | real | 0, 319 | 8, 93 | 1, 92 | 505 | 422 |
| 5pc | cut_own | 0, 254 | 8, 87 | 1, 65 | 406 | 371 |
| 5pc | after_book | 0, 300 | 8, 81 | 1, 126 | 506 | 405 |

## Files
`macd-exit/line-wait-table.tsv`, `-metrics.tsv`, `-blows.tsv`, `-choice.tsv`; srv `/data/tk1125/line-wait/` (`run-wait.sh`, cells, fills, `walk.tsv`).
