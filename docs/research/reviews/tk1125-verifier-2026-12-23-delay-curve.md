# TK-1125 verifier: t3/tk1125-delay-curve @ 3ab1fa29290146ed3b4469002633abe285632847 (H-497, PS-1518, rows without a word)

Counted by my own scripts from the stored lots and orders of `/data/tk1125/delay/run`, the tick store and the stored book hours. No engine run, no engine lock, nothing downloaded.

Verdict: LAND. The money is right: my own book walker prices 5 169 of 5 169 comparable lots of the 4 ms cell to the cent (5 900.20 $ = 5 900.20 $), and every row of the curve comes out within 29 $ of the note on the fine step, the whole gap lying on lots whose book hours no longer exist on srv. Three sentences are worth adding to the note (§ 7); none changes a number.

## 1. The money, fine step (one 500 $ deposit a grid, first come first served, our own side's price of the real book)
| d, ms | note $ | mine $ | my band | drawdown, note / mine | trades, note / mine | deposit lots a grid without a book hour |
|---|---|---|---|---|---|---|
| 1 | 1 581 | 1 576 | 989 .. 2 276 | 56 / 56 | 472 / 472.25 | 30 |
| 2 | 1 519 | 1 491 | 944 .. 2 140 | 42 / 42 | 457 / 457.25 | 24 |
| 3 | 1 084 | 1 088 | 648 .. 1 647 | 49 / 47 | 423 / 423.25 | 14 |
| 4 | 1 000 | 1 000 | 615 .. 1 420 | 52 / 52 | 406 / 406.25 | 0 |
| 5 | 871 | 861 | 443 .. 1 378 | 48 / 48 | 394 / 393.75 | 8 |
| 6 | 692 | 679 | 321 .. 1 109 | 53 / 53 | 384 / 384.5 | 11 |
| 8 | 575 | 572 | 259 .. 927 | 50 / 50 | 363 / 362.75 | 9 |
| 12 | 385 | 380 | 95 .. 700 | 54 / 53 | 341 / 341 | 10 |
| 20 | 241 | 237 | -54 .. 558 | 85 / 88 | 322 / 322.5 | 8 |
| 40 | 235 | 232 | -46 .. 551 | 122 / 121 | 300 / 300.25 | 6 |
| entry alone 2 | 1 512 | 1 511 | 959 .. 2 169 | 47 / 47 | 457.25 / 457.25 | 24 |
| entry alone 8 | 597 | 604 | 297 .. 946 | 65 / 63 | 362.75 / 362.75 | 9 |
| entry alone 20 | 266 | 259 | -44 .. 589 | 98 / 101 | 323.5 / 323.5 | 8 |
| exit alone 2 / 8 / 20 | 961 / 989 / 836 | 960 / 989 / 835 | - | 48 / 52 / 63, mine 48 / 52 / 64 | 406.25 each | 0 |

- Every contract, 1 / 2 / 4 / 8 / 20 ms: mine 2 879 / 2 490 / 1 316 / 831 / 162 against 2 949 / 2 552 / 1 333 / 855 / 187; the trades are equal in every row, the gap is again the lots without a book hour (81 / 63 / 13 / 34 / 28 a grid).
- Those lots are charged by me at the model less the mean gap of their cell. What they really gave follows from the walk's printed sums less mine on the held hours: 1 782 $ over 269 lots at 2 ms, 2 339 $ over 341 lots at 1 ms (four grids, at the last print's price, which runs 13 - 15 % above our own side's), about 1 550 and 1 990 at our side's, where I charge 1 409 and 1 719. So the note's 1 519 and 1 581 are the fuller numbers. At the harshest charge the 2 ms row is 1 438 and the 1 ms row 1 492.
- 2 ms less 4 ms: mine +491 [+90 .. +939], the note +518 [+112 .. +964]. 8 less 4: -427 [-726 .. -152].
- Half of the 4 ms $: 9.5 ms, band 5.7 .. 16.8 (note 5.8 .. 18.4).
- **An artefact is gone.** The lot-by-lot walk (`/dev/shm/tk1125-delay-walk.tsv`, 82 649 rows) and the overlay with the newly fetched hours are deleted; srv keeps 975 of the 1 076 coin-hours, most of them in memory only. The $ of 15 cells rest on a table nobody can open. My walk of the held hours is kept as `delay-curve/own-walk.tsv.gz` in this session's scratchpad; the stage's own should be made again and stored beside `run/`.

## 2. The jump from 2 to 3 ms
Mine 403 $ [132 .. 702] between 85 [-147 .. 328] and 88 [-172 .. 399].
- **Not October alone**: October / November / December give 177 / 70 / 187 $ by the note's own months; 20 of 27 three-day blocks are on its side. December falls most, 284 to 97.
- **Not a pile in one ms**: the fills of each ms after the send fall evenly: ms 2, 3, 4, 5, 6 hold 182 / 173 / 153 / 123 / 103 lots a grid and 724 / 744 / 541 / 514 / 398 $. Joined prints would pile up; nothing does.
- **It is the replacements.** The lots that fall out cost 407 / 514 / 315 $ at the three steps. What comes in their place (new lots and later fills of the same blows) gives back 336 / 123 / 246 $. The step 2 to 3 got back the least. One coin, POWERUSDT, is 158 of the 403.
- The step less the mean of its two neighbours: +316 [-27 .. +675]. A cliff at 2 - 3 ms is not shown.
- **For the reader, one sentence:** take 1 - 3 ms as one row, 1 385 $ [885 .. 1 993], +385 [+33 .. +797] over 4 ms; that quicker is better is shown, at which of these milliseconds the money sits is not.
- How to set a measured delay against the rows: an order's fills start only after the whole ms of its arrival, so a server whose stamps differ by k ms lies between the rows k - 1 and k. The entry rows lean to the careful side by about half a ms.

## 3. The rush, row 4 (b)
- The count is mine from the tick store: 1 000 prints and more in the 24 ms up to the send, 301 of 3 331 blows. 172 lots and 665 $ of the 1 000; at 8 ms 669 [359 .. 1 025], at 20 ms 334, with no lot 335. Every contract 199 lots, 698 $.
- **Known at the send only: yes.** The window ends with the ms of the send, and the rule sends after it has read that whole ms (`br=w`). Without that ms the row is the same: 277 blows, 162 lots, 657 $; 674 / 339 / 342.
- **What the note does not say and a server's price needs.** The gain from 4 to 2 ms, split by the rush (fine step, mine, after the fact, no word):

| the 301 rush blows at | the rest at | $ | less the 4 ms row |
|---|---|---|---|
| 4 ms | 4 ms | 1 000 | 0 |
| 2 | 2 | 1 491 | +491 [+90 .. +939] |
| 4 | 2 | 1 358 | +359 [+110 .. +648] |
| 8 | 2 | 1 028 | +29 [-411 .. +502] |
| 2 | 4 | 1 134 | +135 [-103 .. +368] |
| 8 | 4 | 669 | -330 [-638 .. -52] |

  A 2 ms server whose feed is 8 ms late in a rush earns what 4 ms everywhere earns. What a server does in the rush weighs as much as its ping. On every contract the same row keeps +651 [+162 .. +1 155].

## 4. `d` as written
- Entry: arrival = send + d in all orders with a send of all 16 cells; no fill at or before the arrival.
- Refusal: the robot learns of it d after the arrival and never sends earlier: 0 of 6 549 orders of seven cells, the least gap is exactly d in each, 484 - 604 orders send at that very ms.
- Cancel: the same order let go at 1 / 2 / 3 / 8 / 20 / 40 ms leaves the book exactly 3 / 2 / 1 ms earlier and 4 / 16 / 36 ms later than at 4 ms (6 823 - 7 478 orders a row, no other value).
- Two small unevennesses, no number moves: the entry skips the prints of its arrival ms, the stop takes them (first print at trigger + d or later); and the fill is known at once while the refusal is known after d (§ 5).

## 5. The stop that fires before we know of the fill
625 of 2 724 stop lots of the 4 ms cell: equal, by my own search of the trigger; every one of the 16 008 stop exits of six cells is re-found to the ms.
| cell | early stops | fine $ now | stop sent at fill + d, arrives fill + 2d | first own-side print after fill + d |
|---|---|---|---|---|
| 2 ms | 449 | 1 491 | 1 468, -23 [-92 .. +35] | 1 488 |
| 3 ms | 617 | 1 088 | 1 099, +11 [-32 .. +64] | 1 096 |
| **4 ms** | **625** | **1 000** | **951, -48 [-99 .. -6]** | **941, -59 [-139 .. +10]** |
| 8 ms | 672 | 572 | 521, -52 [-109 .. -5] | 567 |
| 20 ms | 540 | 237 | 265, +28 [-7 .. +72] | 228 |

- The cost at 4 ms is 5 - 6 % of the $; every contract -77 [-157 .. -4]. The curve keeps its shape: 2 less 4 ms goes from +491 to +517 (mine).
- In 59 % of the early stops of the 4 ms cell the price is back on the good side of the stop when we learn of the fill. A robot that then leaves the stop alone is a different exit; that needs the engine and is not bounded here.

## 6. H-510: the time from half of the blow to the send, as a scale (all lots of the 4 ms cell; R a doubling of the ms; no word)
| | all | long | short | Oct | Nov | Dec |
|---|---|---|---|---|---|---|
| fine step, lots a grid | 413 | 160 | 253 | 224.25 | 84.75 | 104 |
| R a doubling | -0.045 | -0.031 | -0.060 | -0.044 | -0.140 | -0.010 |
| band | -0.097 .. -0.004 | -0.114 .. +0.032 | -0.119 .. -0.002 | -0.111 .. +0.014 | -0.272 .. -0.021 | -0.107 .. +0.036 |
| under 35 ms less over | +0.44 | +0.32 | +0.59 | +0.48 | +0.98 | -0.02 |
| every contract, R a doubling | -0.006 | +0.008 | -0.018 | +0.010 | -0.017 | -0.012 |
| band | -0.028 .. +0.020 | -0.026 .. +0.048 | -0.051 .. +0.021 | -0.037 .. +0.051 | -0.052 .. +0.011 | -0.034 .. +0.041 |

- A weak slope on the fine step, none on every contract, none in December. It is not a scale: R by time is 0.48 under 10 ms, 0.87 at 10 - 20, 0.63 at 20 - 35, about 0 at 35 - 120, 0.80 at 120 - 300, 0.1 beyond.
- With side, risk and the prints in the 24 ms held, the slope is -0.011 [-0.076 .. +0.043]: most of it is the rush of § 3 under another name.
- The cut decides: at 10 ms the difference is -0.05, at 20 +0.34, at 35 +0.44, at 70 +0.38. My 35 ms was the way between two exchanges, met on these same lots, so its band is not a test. If H-510 is taken on: new days, 35 ms fixed now, the prints in 24 ms held.

## 7. Sentences worth adding (not a condition of the LAND)
1. To «Result»: "1 - 3 ms are one row: 1 385 $ on average, +385 [+33 .. +797] over 4 ms; the 435 $ between 2 and 3 is not told apart from its neighbours."
2. To row 4 (b): "If the 301 rush blows still arrive at 8 ms and the rest at 2, the sum is 1 028 $: the whole gain of 2 ms is gone."
3. To «Not checked»: "A stop sent only once the fill is known costs 48 - 59 $ of the 1 000 at 4 ms." The line "no verifier ... read these numbers yet" can go. The worst of the three prices stands in `delay-books.tsv` and not in the note: 1 250 / 800 / 419 at 2 / 4 / 8 ms.

## 8. Code, gates, registration
- CI on the head: GC and Quality success. The merge with the present master has no conflict.
- `delay.rs` is Rust, both shell files are glue with their `# Glue:` line. The shared files change by one empty list of cells that leaves the old readers as they were.
- The blind counts were pushed before the $; the rows follow PS-1518 and carry no word; the headline stays 4 ms.

Scope vs owner words: «почему 50мс. у нас же задержка 4мс расширенная и можно подумать над снижением до 2 мс если это чето даст» - answered: 2 ms gives +518 $ a 500 $ deposit over 79 seen days, if the rush is served as fast as the calm. «4мс даже длинная задержка для колокации» - the rows stand on both sides of 4. «запрещено пользоваться пересидкой как взломом системы» - no exit is changed; the stop fires in every cell.
Speed first: 82 649 lots re-priced in three independent parts of 65 - 79 s, no engine turn; the stage's own walk took 187 s.
Not checked: the books of the 101 coin-hours that are gone; who is first in the queue; the exchange's refusals in a rush; the real feed's lateness, which only a server shows.

LAND t3/tk1125-delay-curve 3ab1fa29290146ed3b4469002633abe285632847
