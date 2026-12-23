# TK-1125 / H-537, page PS-1547: step 0 (blind: no R, no $)

1 October - 18 December 2026, seen days. 537 contracts (538 without LYNUSDT, one of them has no bound in exinfo of 22.12). All numbers measured. Stop here: the coordinator reads this before step 1.

Code: `src/wickentry/beforewall/` (`new-highs before-wall-hours`, `new-highs before-wall`), launcher `tools/p42/tk1125/beforewall/run.sh`. Tables: `before-wall/`; on srv `/data/tk1125/beforewall/`.

## Hours (counted before the fetch)

| wall | coins | near coin-minutes | coin-hours | not held before the fetch |
|---|---|---|---|---|
| true | 319 | 345 284 | 7 491 | 6 127 |
| false, bound - 6 % | 381 | 18 705 | 5 858 | 1 343 |
| false, bound - 5 % | 358 | 12 353 | 4 207 | 657 |
| false, bound - 4 % | 323 | 8 449 | 3 100 | 324 |
| false, bound - 3 % | 293 | 6 063 | 2 348 | 150 |
| false, bound - 2 % | 270 | 4 472 | 1 824 | 83 |
| union | | | 12 175 | 7 452 |

The union was under 20 000, so all of it was fetched: 7 452 mark hours asked, 7 452 got, 0 empty. Recorder delay p50 / p90 / p99 = 204 / 222 / 244 ms. Minute candles: 61.8 M mark minutes, one coin without any (AERGOUSDT); 0 traded coin-minutes without a mark candle.

## The order at 1.5 % before the wall, falls and rises together

| wall | armed (prints) | orders sent | priced | refused | moved orders | moves | touched | filled | at the price only | fills / coins / days / coin-days | largest coin | largest day | live rule there |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| true | 2 345 831 | 279 559 | 191 877 | 569 | 189 346 | 993 017 | 423 | **421** | 2 | 421 / 102 / 56 / 165 | IRYSUSDT 40 | 4 Dec 64 | 189 (196 on any grid) |
| false - 6 | 2 034 790 | 244 835 | 171 547 | 7 091 | 162 319 | 848 233 | 1 524 | 1 507 | 17 | 1 507 / 178 / 77 / 481 | IRYSUSDT 133 | 4 Dec 326 | 480 (498) |
| false - 5 | 2 034 790 | 243 371 | 170 083 | 5 629 | 162 488 | 850 266 | 1 111 | 1 096 | 15 | 1 096 / 153 / 75 / 375 | IRYSUSDT 115 | 4 Dec 241 | 414 (429) |
| false - 4 | 2 034 790 | 242 101 | 168 813 | 4 315 | 162 684 | 851 867 | 820 | 812 | 8 | 812 / 131 / 73 / 280 | IRYSUSDT 101 | 4 Dec 176 | 346 (363) |
| false - 3 | 2 034 790 | 241 006 | 167 718 | 3 229 | 162 750 | 852 842 | 649 | 640 | 9 | 640 / 118 / 71 / 227 | IRYSUSDT 86 | 4 Dec 132 | 272 (288) |
| false - 2 | 2 034 790 | 239 931 | 166 643 | 2 116 | 162 802 | 853 355 | 550 | 547 | 3 | 547 / 104 / 62 / 188 | IRYSUSDT 78 | 23 Oct 101 | 252 (263) |

- False walls exist on the 15 % coins only. Like for like (15 % coins), the true wall has 313 fills of 238 239 orders.
- «Live rule there» = the live lot (cell 1504) on the same coin and side is open or closed less than 60 s ago, first grid (any of the four grids).
- «Priced» = a mark row was known; the other orders are in hours far from the wall and cannot fill.
- Time from the arming to the fill, true wall: p10 / median / p90 = 9 / 574 / 5 637 ms (false walls: median 264 - 622 ms). Mark walk between them: median 0.00 %, p90 2.51 % (false: p90 1.9 - 2.1 %).

True wall by place (both sides) and, at 1.5 %, by side and bound:

| row | orders sent | refused | filled | at the price only |
|---|---|---|---|---|
| place 0.5 % | 279 264 | 193 | 331 | 2 |
| place 1 % | 279 367 | 330 | 359 | 6 |
| **place 1.5 %** | 279 559 | 569 | **421** | 2 |
| place 2 % | 279 913 | 990 | 454 | 2 |
| falls (we buy) | 148 964 | 142 | 194 | 2 |
| rises (we sell) | 130 595 | 427 | 227 | 0 |
| bound 10 % | 11 475 | | 43 | |
| bound 15 % | 238 239 | | 313 | |
| other bounds | 29 845 | | 65 | |

## Orders resting at once (all coins and hours, arming only)

True wall, 1.5 %: 278 990 spans; of the time when any order rests, more than two rest in **4.4 %** (the page's limit is 5 %, so the arming is not changed); 95th of 100 = 2, most = 402. Other places 4.44 - 4.45 %, most 402 - 403; false walls 3.24 - 3.32 %, 95th 2, most 312 - 326.

## Stored rows (item 5)

`before-wall/bw-rows.tsv.gz`: every fill and touch of every wall and place (coin, side, arming and end ms, price, mark row, wall, fill print, stop, moves, mark walk, live rule). No R. The exits are not built as a reader output, so the mean square of R by coin-day is left to step 1.

## Ten fills by hand (item 6)

`tools/p42/tk1125/beforewall/hand.py`: ten fills of the true wall at 1.5 %, evenly spaced over the sorted rows, replayed beside the public aggTrades zips and the mark rows: **10 of 10 the same** (the 1 % move at the arming, the first print beyond the order, its time and price, the mark row, the stop). `before-wall/hand.txt`.

## As built, where the page leaves room

- Futures minute high / low for the hours are taken from the tick store (not from public klines).
- The MACD wave is anchored at the arming print and is not restarted by a new extreme.
- A refused move leaves the order at its old price (28 cases on the true wall, 1.5 %).
- The price step is the greatest common divisor of the day's prices.
- After a fill the coin and side are busy until the stop touch or the MACD 12/104/42 exit.
- Bounds are those of 22.12; 1 190 coin-days of the 537 coins have no tape.

## Time

Hours 136 s; mark candles 332 s; fetch 85 s; reader 166 s on 5 threads (a build ran beside). Build 20 m 27 s.

## As built (steps 1 - 4), written before any R

The coordinator's four decisions, word for word:

a. The main book is as step 0 built it: after a close the coin and side may arm again at once. Beside it as a row, no word: the live rule's 60 s of quiet per coin and side. First print the blind count: how many of the 421 fills come within 60 s of the close of the lot before on the same coin and side.
b. A refused move leaves the order where it stood: kept (28 cases). A row without those fills.
c. Knowledge of a fill comes 4 ms after it. The stop is held the live way; whatever is SENT after the fill stands 8 ms after it at the earliest (a verifier's finding on H-533). MACD exits: own side's print, 4 ms after the bar has closed.
d. Money: beside the plain sum, one 500 $ deposit in which a lot is taken only while the open notional fits, at 1x and at 2x (a lot is about 250 $; 4 December holds 64 fills). The owner's set is given for the plain sum and for the 1x deposit.

The executor's readings where neither the page nor these four say:

- The exits walk the fills stored by step 0; the arming is not decided again. So the stop neighbours (0.25, 1 %) and the half-way target keep the fills and the busy-side times of the 0.5 % stop.
- The stop is watched from the fill's own print; the market order is sent at the touch (or when the fill is known, if later), arrives 4 ms later, and fills at the first print of our side from there.
- Half-way target: a limit resting from fill + 8 ms at half the way back to the price 1 s before the arming print, filled by a print beyond it, IN PLACE OF the MACD exit; the stop stays.
- A lot with neither is closed 1 h after its fill.
- R = net / (distance from the entry to the stop + 0.049 % of fees), net after 0.049 % (the live rule's round trip); size = 5 $ over that, at most 500 $.
- Fine step: the price step of the day before under 0.01 % of the order's price (1 October: its own).
- Size of the blow: from the print 1 s before the arming to the furthest print its way, from the arming until the lot's close (at least 10 s after the fill).
- Halves: 1 October - 8 November and 9 November - 18 December. Bands: 95 %, 5 000 draws, seed 1493, by 3-day blocks and by coin-days; the wider one is the word.
- Step 0's pass is run once more for two columns (refused moves of an order, the time of the first print at the price) and the refused orders; its counts must come out the same.

## Power, written before any R (`before-wall/power.tsv`)

Mean square of R summed by cluster, without the sign; «seen» = 2.8 standard errors of R a lot.

| set | clusters | fills | n clusters | mean square | standard error | seen |
|---|---|---|---|---|---|---|
| true wall 1.5 % | coin-day | 421 | 165 | 54.85 | 0.23 | **0.63 R** |
| | 3-day block | 421 | 25 | 713.58 | 0.32 | **0.89 R** |
| the same, coins of the 15 % bound | coin-day | 313 | 131 | 58.55 | 0.28 | 0.78 R |
| | 3-day block | 313 | 25 | 434.21 | 0.33 | 0.93 R |

The page hoped for 0.31 - 0.40 R by the live lots' spread: the fills cluster (4 December, IRYSUSDT), so a smaller R than 0.6 - 0.9 is not seen here. The word «the wall adds» compares two such numbers and sees less still.

Blind counts of the two rows: **180 of the 421 fills** come within 60 s of the close of the lot before on the same coin and side (by the arming and by the fill alike); 5 fills are of an order one of whose moves was refused.

The second pass of step 0 gave the same counts, the same orders at once, the same by-bound table and the same rows in the old columns.

