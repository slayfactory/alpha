# TK-1125 / H-497: the delay curve of the live rule (PS-1518; rows, no word)

Owner: «почему 50мс. у нас же задержка 4мс расширенная и можно подумать над снижением до 2 мс если это чето даст» · «рассчет на то что после тестов я встану в колокацию. и 4мс даже длинная задержка для колокации» · «запрещено пользоваться пересидкой как взломом системы».

## Result (seen days 1 Oct - 18 Dec 2026, one 500 $ deposit, a grid; measured on the tape, model of the fill; rows, no word)
Fine step: **1 000 $ at 4 ms; 1 519 at 2 ms, 871 at 5, 575 at 8, 241 at 20**. The thesis holds: the entry's delay carries the loss (entry alone 2 / 8 / 20 ms: 1 512 / 597 / 266 $), the exit's much less (961 / 989 / 836 $).
The blows with 1 000 prints and more in 24 ms before the send give 172 of the 406 lots and 665 of the 1 000 $ at 4 ms: at 8 ms the sum falls to 670 $, at 20 ms to 338, with no lot at all to 335.
1 - 3 ms are best read as one row: 1 395 $ on average, +394 [+31 .. +812] over 4 ms. The 435 $ between 2 and 3 stand 362 [+15 .. +729] above the mean of the two steps beside them, but this step is the largest of three picked after the fact (p 0.10): at which of these milliseconds the money sits is not shown.

### Rows 1-3: $ by delay, d ms (bands 95 %, 3-day blocks, 4 000 draws, seed 1; the difference and the ratio are paired)
| cell | d | fine $ [band] | less 4 ms $ [band] | over 4 ms | every contract $ [band] | less 4 ms $ [band] |
|---|---|---|---|---|---|---|
| everywhere | 1 | 1 581 [987..2 288] | +580 [80..1 147] | 1.58 | 2 949 [2 188..3 789] | +1 616 [999..2 309] |
| everywhere | 2 | 1 519 [966..2 165] | +518 [112..964] | 1.52 | 2 552 [1 918..3 294] | +1 219 [781..1 687] |
| everywhere | 3 | 1 084 [640..1 653] | +83 [-178..397] | 1.08 | 1 767 [1 166..2 447] | +434 [95..801] |
| **everywhere** | **4** | **1 000 [614..1 444]** | 0 | 1 | **1 333 [760..1 941]** | 0 |
| everywhere | 5 | 871 [465..1 381] | -130 [-378..139] | 0.87 | 1 102 [515..1 747] | -231 [-567..130] |
| everywhere | 6 | 692 [325..1 119] | -308 [-577..-74] | 0.69 | 1 005 [436..1 610] | -328 [-637..-14] |
| everywhere | 8 | 575 [259..929] | -425 [-737..-154] | 0.57 | 855 [374..1 377] | -478 [-821..-146] |
| everywhere | 12 | 385 [101..701] | -615 [-951..-331] | 0.38 | 342 [-106..840] | -990 [-1 381..-604] |
| everywhere | 20 | 241 [-55..555] | -759 [-1 100..-454] | 0.24 | 187 [-288..688] | -1 146 [-1 573..-736] |
| everywhere | 40 | 235 [-49..554] | -765 [-1 132..-469] | 0.24 | 240 [-272..710] | -1 093 [-1 666..-616] |
| entry alone | 2 | 1 512 [952..2 174] | +512 [115..956] | 1.51 | 2 381 [1 754..3 070] | +1 049 [633..1 488] |
| entry alone | 8 | 597 [286..939] | -403 [-721..-128] | 0.60 | 937 [469..1 453] | -396 [-764..-57] |
| entry alone | 20 | 266 [-33..594] | -735 [-1 066..-432] | 0.27 | 352 [-65..793] | -981 [-1 373..-591] |
| stop and MACD exit | 2 | 961 [580..1 380] | -39 [-121..38] | 0.96 | 1 458 [925..2 031] | +125 [2..241] |
| stop and MACD exit | 8 | 989 [598..1 434] | -11 [-65..40] | 0.99 | 1 230 [655..1 854] | -103 [-213..-5] |
| stop and MACD exit | 20 | 836 [441..1 283] | -164 [-261..-78] | 0.84 | 1 021 [418..1 673] | -312 [-460..-176] |

$ lost a millisecond between neighbours, fine step (band): 1→2 62 [-198..323] · 2→3 435 [167..716] · 3→4 84 [-178..397] · 4→5 130 [-139..378] · 5→6 179 [-18..388] · 6→8 59 [-29..148] · 8→12 48 [11..83] · 12→20 18 [-2..40] · 20→40 0 [-8..9] (every contract: `delay-curve/delay-steps.tsv`).
Half of the 4 ms $ is reached between **5.8 and 18.4 ms** on the fine step (21 draws of 4 000 not by 40 ms), 5.8 - 12.1 ms on every contract. PS-1518 quoted 7.0 - 15.8 from the three stored cells.

### Fine step, the owner's set (`delay-curve/delay-books.tsv`; every contract there too)
| d | $ / % | drawdown $ | Sharpe | trades | won | plus / minus | worst $ | МПП / МПУ, R | Oct / Nov / Dec $ | long / short $ | kept / new / lost | R kept (at 4) / new / lost |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1581 / 316 | 56 | 11.0 | 472 | 61 % | 1.61 | -19 | 2.38 / -0.70 | 909 / 295 / 377 | 700 / 881 | 380 / 92 / 26 | 153 (172) / 162 / 27 |
| 2 | 1519 / 304 | 42 | 12.1 | 457 | 61 % | 1.66 | -20 | 2.31 / -0.76 | 934 / 302 / 284 | 648 / 872 | 381 / 76 / 25 | 164 (173) / 139 / 26 |
| 3 | 1084 / 217 | 49 | 9.4 | 423 | 56 % | 1.65 | -15 | 2.18 / -0.84 | 757 / 231 / 97 | 479 / 605 | 376 / 46 / 29 | 154 (171) / 62 / 28 |
| 4 | 1000 / 200 | 52 | 10.4 | 406 | 57 % | 1.53 | -18 | 2.09 / -0.87 | 615 / 277 / 108 | 545 / 456 | - | - |
| 5 | 871 / 174 | 48 | 8.0 | 394 | 56 % | 1.53 | -18 | 1.97 / -0.91 | 550 / 216 / 104 | 542 / 329 | 365 / 28 / 40 | 131 (141) / 42 / 58 |
| 6 | 692 / 138 | 53 | 7.7 | 384 | 53 % | 1.49 | -17 | 1.91 / -0.95 | 497 / 158 / 37 | 380 / 312 | 352 / 32 / 53 | 93 (116) / 44 / 83 |
| 8 | 575 / 115 | 50 | 6.7 | 363 | 52 % | 1.48 | -17 | 1.81 / -1.00 | 360 / 127 / 88 | 319 / 256 | 337 / 25 / 68 | 80 (94) / 34 / 105 |
| 12 | 385 / 77 | 54 | 5.4 | 341 | 50 % | 1.41 | -24 | 1.66 / -0.98 | 282 / 40 / 62 | 172 / 212 | 317 / 24 / 89 | 37 (71) / 39 / 128 |
| 20 | 241 / 48 | 85 | 3.4 | 322 | 48 % | 1.35 | -27 | 1.62 / -1.00 | 222 / 14 / 5 | 221 / 20 | 299 / 23 / 106 | 9 (38) / 38 / 161 |
| 40 | 235 / 47 | 122 | 3.4 | 300 | 48 % | 1.37 | -19 | 1.52 / -0.99 | 262 / -55 / 28 | 202 / 33 | 283 / 17 / 123 | 24 (23) / 22 / 176 |

Entry alone and exit alone: the same columns in `delay-books.tsv` and `delay-rows.tsv`.

### Row 4: a delay that jumps
(a) A tenth of the blows, any tenth, at d (0.9 x the sum at 4 ms + 0.1 x the sum at d):
| d | fine $ [band] | less 4 ms $ [band] | every contract $ | less 4 ms $ [band] |
|---|---|---|---|---|
| 8 | 958 [588..1 382] | -43 [-74..-15] | 1 285 | -48 [-82..-15] |
| 20 | 925 [558..1 347] | -76 [-110..-45] | 1 218 | -115 [-157..-74] |
| 40 | 924 [560..1 343] | -77 [-113..-47] | 1 224 | -109 [-167..-62] |

(b) The crowd: 301 of 3 331 blows with a send have 1 000 prints and more in 24 ms (the send's ms included); joined by grid, coin, side and ms of the blow, then the deposit:
| rule, fine step | lots / $ of those blows at 4 ms | $ / % [band] | less 4 ms $ [band] | drawdown $ | Sharpe | trades | won | plus / minus | worst $ | МПП / МПУ, R | Oct / Nov / Dec $ | long / short $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| at 8 ms | 172 / 665 | 670 / 134 [360..1 029] | -331 [-658..-67] | 53 | 8.1 | 381 | 53 % | 1.50 | -18 | 1.94 / -0.96 | 377 / 162 / 132 | 377 / 292 |
| at 20 ms (invented) | 172 / 665 | 338 / 68 [25..656] | -662 [-988..-396] | 86 | 4.6 | 353 | 50 % | 1.35 | -25 | 1.80 / -1.00 | 235 / 79 / 24 | 257 / 81 |
| no lot at all | 172 / 665 | 335 / 67 [130..537] | -665 [-1 046..-367] | 55 | 6.2 | 234 | 52 % | 1.43 | -18 | 1.91 / -0.94 | 221 / 39 / 76 | 301 / 34 |
| the tenth with most prints in 100 ms, at 20 ms (invented) | 177 / 685 | 327 / 65 [4..664] | -673 [-1 004..-391] | 85 | 4.5 | 352 | 49 % | 1.34 | -25 | 1.80 / -1.01 | 276 / 44 / 7 | 253 / 75 |

Every contract: 199 of 1 142 lots, 698 of 1 333 $; at 8 ms 951 $, at 20 ms 602, no lot 635, the tenth 595 (`delay-curve/delay-jump.tsv`).

If the 301 rush blows still arrive at 8 ms and the rest at 2, the sum is 1 056 $, +56 [-391 .. +533] over the 4 ms row: of the +518 of 2 ms nearly nothing is left.

The verifier's rows, counted from the stored table (fine step; after the fact, no word; `docs/research/reviews/tk1125-verifier-2026-12-23-delay-note.md` § 2):

| the 301 rush blows at | the rest at | $ | less the 4 ms row |
|---|---|---|---|
| 4 ms | 4 ms | 1 000 | 0 |
| 2 | 2 | 1 519 | +518 [+112 .. +964] |
| 4 | 2 | 1 387 | +386 [+129 .. +682] |
| 8 | 2 | 1 056 | +56 [-391 .. +533] |
| 2 | 4 | 1 135 | +135 [-104 .. +368] |
| 8 | 4 | 670 | -331 [-638 .. -53] |

The rush by lateness instead of a border (each blow at 4 ms + the median lateness of its class of prints in 24 ms, classes by tenths): **not counted**. No lateness by class is on disk. There is the critic's lateness of 33 recorded blows one by one (`/data/tk1125/critic-lat/lag.txt`, by raw trades of the recorder, not by prints of the tape) and two numbers of it: 3.5 ms at the median in 19 blows of 1 000 and more, 0.0 ms in small ones. No new collection.

## Gates and blind counts (pushed before any $, commit 90790f395)
- Engine: 16 cells, four grids, binary `f5bb494f`; cell 1504 = `thin-window/run-db` byte for byte on 4 of 4 grids (1 325 / 1 317 / 1 323 / 1 318 lots). Walk 187 s, 82 649 rows. Reader of the tables: binary `27b4f4dc`.
- The blows are the same 3 639 a grid in all 16 cells. Orders, fills, refusals, kept / new / lost by cell: `delay-curve/delay-blind-orders.tsv`, `delay-blind-lots.tsv`.

## The lot-by-lot table behind the $
On srv: `/data/tk1125/delay/walk.tsv.gz` (82 649 rows, 10 485 184 bytes, md5 `f443e7c386b44f8ed0e445fa3c8a4c79`), the coin-hours fetched for it `fetched-hours.txt` beside it (680 of the 1 076 asked were not in the book store; the hours themselves are not kept), the log `walk-again.log`.
Made again with `tools/p42/tk1125/delay/walk_again.sh` (binary `27b4f4dc`, walk 197 s): the six money tables are byte-equal to those above, 32 books with no difference of a cent.

## What d is, and what is not modelled (as in PS-1518)
- d = the exchange's own time at which our order arrives less the trade time of the print that sends it: the feed, the program and the way in together. It is not the ping nor half of it. A server shows it only by orders: their time at the exchange less the trade time of the bounce print. Listening alone shows the feed's part.
- Our stamps are whole milliseconds: neighbours at 1, 2 and 3 ms are not told apart by this tape. These rows are never quoted as what the rule earns; the headline stays 4 ms.
- Not modelled: who is first in the queue at our price; the refusal of an order by the exchange in a rush; a delay that differs between the order and its cancel; the feed's lateness in a rush, but for row 4 (b). One print of the tape joins fills of up to 100 ms under the time of the first, so a fill after our arrival may be missing at any d. A longer delay also filters blows whose extreme does not stand; the curve does not part the two.
- No word: seen days, no choice is made by these rows, no trial is added to the bar of the search. Which delay is good enough for a paid server is the owner's border, from the table.

## Which key moves which delay (from the code)
| delay | key of the cell | where |
|---|---|---|
| entry order (arrival, the learning of a refusal, the cancel) | `bf` | parsed `src/wickentry/run.rs:551`; a send arrives `at + bf`, `src/wickentry/blow.rs:796` |
| stop and MACD exit, one key for both | `ml` | `run.rs:419`; the live cell's exit is `riskexit::walk` (`rx=b`), `src/wickentry/riskexit.rs:504` |
| stop only, on top of `ml` (not used) | `sl` | `run.rs:422`, `riskexit.rs:506` |

- **The stop waits for our way**: it does not rest at the exchange. The trigger is the first print through the level, the order fills at the first print of its own side `ml` later. Row 3 is «stop and MACD exit at d, entry at 4 ms».
- **The stop is watched from the fill's own print** (`riskexit.rs`, the scan starts at the fill): we are taken to know of the fill at once, in every cell and at every d. A stop that triggers within `bf` of the fill (625 of 2 724 stop lots of the 4 ms cell, four grids) is earlier than a robot would know it holds a lot. Not moved by any key.
- The engine's 4 ms `LAT` (`run.rs:53`) is not on this exit path.

## The delays on the tape (every lot of every cell, four grids; `delay-curve/delay-blind-arrive.tsv`)
- Entry: arrival = send + `bf` on every order with a send, 0 mismatches; 0 fills at or before the arrival; 0 prints of the fill's side beyond the price between arrival and fill.
- Stop: 100 % of stop lots leave at the first print of their side from trigger + `ml`; none earlier, none without a trigger.
- MACD: 100 % of signal exits are the first such print from a 250 ms bar boundary + `ml`.
- One lot by hand, `delay-curve/delay-hand.tsv` (1000000BOBUSDT, long): send ...440, arrival ...441 / ...444 / ...480 at d = 1 / 4 / 40; stop trigger ...357, exit ...379 / ...379 / ...412 (no print of its side between).

## Commands
`tools/p42/tk1125/delay/run.sh` (engine, gate, blind), then `money.sh` (walk, tables), both on srv under `/data/tk1125/delay/`.

## Not checked / read with care
- The stop is watched from the fill's print itself (above): a real robot learns of its fill later. No row moves it.
- Lots without a book are charged as in cell 1504 (its walked lots), in every cell.
- `msd_less_base` of `delay-books.tsv` and the two-row bands are bootstrap bands on 27 blocks of seen days; no critic read these numbers yet.
- The fine-step class is by the price of each lot's own order, so a lot can change class between cells.
- A stop sent only once the fill is known costs 48 - 59 $ of the 1 000 at 4 ms.
