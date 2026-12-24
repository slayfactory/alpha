# TK-1125 / H-537, page PS-1547: step 0 (blind: no R, no $)

1 October - 18 December 2026, seen days. 537 contracts (538 without LYNUSDT, one of them has no bound in exinfo of 22.12). All numbers measured. The coordinator read step 0 and said GO for steps 1 - 4; they follow below.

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

Sends and moves reach 3 293 in 10 s and 14 999 in 60 s against the exchange's 300 and 1 200, on 8 days. 63 of the 421 fills stand in such seconds and make 158 $ of the 1 739. With at most 5 orders at rest, nearest to the price first, 407 of the 421 fills stay (verifier). Resting orders need margin too; the 1x row does not count it.

## Stored rows (item 5)

`before-wall/bw-rows.tsv.gz`: every fill and touch of every wall and place (coin, side, arming and end ms, price, mark row, wall, fill print, stop, moves, mark walk, live rule). No R. The exits are not built as a reader output, so the mean square of R by coin-day is left to step 1.

## Ten fills by hand (item 6)

`tools/p42/tk1125/beforewall/hand.py`: ten fills of the true wall at 1.5 %, evenly spaced over the sorted rows, replayed beside the public aggTrades zips and the mark rows: **10 of 10 the same** (the 1 % move at the arming, the first print beyond the order, its time and price, the mark row, the stop). `before-wall/hand.txt`.

## As built, where the page leaves room

- Futures minute high / low for the hours are taken from the tick store (not from public klines).
- The MACD wave is anchored at the arming print and is not restarted by a new extreme.
- A refused move leaves the order at its old price (28 cases on the true wall, 1.5 %).
- The price step is the greatest common divisor of the whole day's prices, which reads ahead: the settlement prints of PUMPBTCUSDT and 1000000BOBUSDT on 5 October 09:00 UTC make the step of their 45 earlier fills too fine. 99 lots stand off the step in force; on it all still fill, 0.006 R a lot less (verifier).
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

## Steps 1 - 4: the reading (seen days, 1 October - 18 December)

**«Candidate on seen days, for the engine and new days»: yes.** **«The wall adds»: not decidable on these lots** (+0.27 R [-0.23; 0.60]; they see 0.78 - 0.93 R), and the page says beforehand that this is not a no. By the page's own naming: «a deep stick comes back, the wall is not shown».

- Main cell (1.5 % / 0.5 %), 421 lots: **+0.83 R a lot**, 95 % [0.45; 1.27] by 3-day blocks (the wider), [0.50; 1.16] by coin-days. Mean win **13.00 $** against mean loss **4.70 $**. Stopped 46 %.
- On the live rule's terms (exit at the book's mended price, size cut to what trades at our price in the next second) the same 421 lots give +0.63 R [0.30; 1.01], 1 163 $ plain, 1 006 $ on one deposit at 1x (drawdown 89 $). Without the 50 fills of the last half hour before a delisting and with the mark row known 250 ms after its stamp: 387 lots, +0.47 R [0.14; 0.95], 774 $ plain, 622 $ on one deposit (drawdown 125 $). The word «candidate» holds on both (verifier).
- The same sign and off zero in both halves (+1.13, +0.55), without IRYSUSDT (+0.79), without 4 December (+0.92). Without the 10 best lots +0.58 [0.24; 1.06].
- December is weaker: +0.46 against +1.13 in October and +1.07 in November.
- The true wall on the 15 % coins (313 lots, +0.72) stands **+0.27 R above the line of the false walls, [-0.23; 0.60]**: the band holds zero. The page said beforehand that this needs about 0.5 R (step 0 power: 0.78 - 0.93 R on these lots).

Tables: `before-wall/step1/` (`r-*.tsv`); every lot with R: `step1/lots.tsv.gz`. R is net of 0.049 % fees over the distance to the stop plus the fees; 5 $ of risk a lot.

### The owner's set (% of 500 $; `r-main.tsv`, `r-deposit.tsv`)

| book | lots | $ | % of 500 $ | drawdown $ | Sharpe | won % | plus / minus | mean win / loss $ | worst $ |
|---|---|---|---|---|---|---|---|---|---|
| plain sum | 421 | 1 739 | 348 | 101 | 6.57 | 49.9 | 2.75 | 13.00 / -4.70 | -14.99 |
| one deposit, 1x | 391 | 1 596 | 319 | 76 | 6.35 | 49.4 | 2.74 | 13.01 / -4.63 | -10.52 |
| one deposit, 2x | 402 | 1 582 | 316 | 76 | 6.34 | 49.0 | 2.64 | 12.92 / -4.70 | -14.99 |

МПП median 5.09 %, the largest 47.8 %; МПУ median -1.82 %, 90th of 100 -2.84 %, the worst -6.59 %. Long 194, short 227.

| slice | lots | R a lot [3-day blocks] | $ | drawdown $ |
|---|---|---|---|---|
| all | 421 | +0.83 [0.45; 1.27] | 1 739 | 101 |
| falls (we buy) | 194 | +0.75 [0.29; 1.49] | 730 | 90 |
| rises (we sell) | 227 | +0.89 [0.46; 1.30] | 1 009 | 50 |
| 1 Oct - 8 Nov | 202 | +1.13 [0.41; 1.61] | 1 139 | 101 |
| 9 Nov - 18 Dec | 219 | +0.55 [0.31; 1.13] | 600 | 63 |
| fine step | 132 | +0.82 [0.36; 1.14] | 540 | 48 |
| other step | 289 | +0.83 [0.35; 1.39] | 1 198 | 121 |
| with the live rule's 60 s of quiet | 256 | +0.92 [0.49; 1.42] | 1 177 | 48 |
| without fills of a refused move | 416 | +0.84 [0.46; 1.29] | 1 743 | 101 |
| without the 10 best lots | 411 | +0.58 [0.24; 1.06] | 1 183 | 101 |

### Stops (`r-stops.tsv`)

195 of 421 stopped. R of the stopped lots: median -1.02, 90th of 100 -1.37, worst -3.00 (SYNUSDT, filled 4 % beyond its stop). 40 lots were filled beyond the stop by over 0.5 %.

### The line of the false walls (`r-line.tsv`, coins of the 15 % bound, each wall on its own hours)

| wall, % from the mark | 9 | 10 | 11 | 12 | 13 | **15 (true)** |
|---|---|---|---|---|---|---|
| lots | 1 507 | 1 096 | 812 | 640 | 547 | 313 |
| R a lot | +0.14 | +0.28 | +0.22 | +0.20 | +0.43 | **+0.72** |
| stopped % | 61 | 62 | 70 | 69 | 72 | **52** |
| median blow % | 10.3 | 11.0 | 12.1 | 13.1 | 13.8 | 15.0 |

- R: the line at 15 % reads +0.45; the true wall is +0.27 above it, [-0.23; 0.60] (blocks), [-0.10; 0.58] (coin-days).
- Stopped share: the line reads 79 %, the true wall 52 %: -26 points [-39; -13]. A row, not the word: a price cannot print through the true wall until the mark moves, and can through a false one.

Row, after R (critic): at the false walls 33 - 45 % of the stopped lots leave better than the stop by over 0.5 %, about 7 ms after the touch; at the true wall 22 %. With no stop filled better than its price: false walls -0.07 .. -0.25 R, the true one +0.62, +0.89 above the line [0.36; 1.38]. The truth lies between +0.27 and +0.89. Where the wall works: stopped within 0.1 s 1 % against 35 % at the false wall of 13 %, within 1 s 14 % against 54 %; the lots that live earn the same, 4.85 against 4.55 %.

### Neighbours and the other exit (rows; the same touches, they prove nothing)

| row | lots | R a lot [blocks] | $ | drawdown $ | won % | stopped % |
|---|---|---|---|---|---|---|
| **main 1.5 % / 0.5 %** | 421 | +0.83 [0.45; 1.27] | 1 739 | 101 | 50 | 46 |
| place 0.5 % | 331 | +1.98 [1.13; 2.92] | 3 285 | 125 | 48 | 56 |
| place 1 % | 359 | +1.22 [0.68; 1.79] | 2 185 | 100 | 49 | 53 |
| place 2 % | 454 | +0.62 [0.34; 0.91] | 1 402 | 108 | 52 | 41 |
| stop 0.25 % | 421 | +0.91 [0.50; 1.39] | 1 912 | 115 | 47 | 51 |
| stop 1 % | 421 | +0.69 [0.38; 1.07] | 1 462 | 63 | 54 | 40 |
| half-way target instead of MACD | 421 | +0.95 [0.64; 1.35] | 2 011 | 51 | 65 | 35 |

Place 0.5 % on one 500 $ deposit at 1x: 288 of 331 lots, 2 564 $, drawdown 90 $ (main: 1 596 $, 76 $). With the same 470 $ in every lot all four places earn the same, 3 180 - 3 360 $, at a drawdown of 125 / 147 / 194 / 260 $: the nearer place halves the risk and does not add money. Of the step from +0.56 to +2.11 R on the 256 common fills, 0.54 is the smaller distance and 1.01 the better price.

### With the live rule on one 500 $ deposit (`r-joint.tsv`, `r-pairs.tsv`; cell 1504, mended exits, each of its four grids)

| 1x deposit | live alone | H-537 alone | both | both at live's drawdown |
|---|---|---|---|---|
| $ | 1 306 - 1 352 | 1 596 | 2 665 - 2 721 | 2 837 - 3 087 |
| drawdown $ | 147 - 153 | 76 | 134 - 143 | |
| Sharpe | 8.44 - 8.99 | 6.35 | 8.78 - 8.89 | |

Both hold, or held within 60 s, a lot of one coin and side at 188 - 195 of the 421 fills. Our price is the better one in 177 - 181 pairs of 188 - 195, by 7.6 - 8.1 % (median); the live lot entered first, 3.7 s earlier (median). In those pairs our lots made +644 to +700 $, the live lots -264 to +134 $.

Live is charged the book here, H-537 the tape. On equal terms both make 2 142 - 2 174 $ at a drawdown of 168 - 179 $; without the last half hour before a delisting and with the row at 250 ms 1 678 - 1 746 $ at 188 - 199 $. At live's drawdown that is 501 - 616 $ and -9 .. +35 $ more than live alone (verifier).

### After the fill, the touch, the refusal (rows, after the reading; `r-after.tsv`; true wall 1.5 %, move our way from our price, median / mean %)

| row | n | 1 s | 10 s | 60 s |
|---|---|---|---|---|
| filled on a strict pass | 421 | +0.48 / +1.67 | +1.54 / +1.54 | +3.79 / +2.07 |
| turned at the price | 2 | +6.8 / +5.9 | +15.5 / +11.5 | +16.7 / +13.6 |
| refused at arrival | 569 | -1.18 / -0.11 | -1.49 / -1.28 | +2.84 / +6.67 |

### Ten lots by hand (`before-wall/step1/hand_exits.txt`, times GMT+4)

**10 of 10 the same** beside the public aggTrades zips and the mark rows (stop level, touch, exit print, R), the five largest losses among them: SYNUSDT 05.12 03:10 (-3.00 R), KOMAUSDT 05.12 02:47 (-2.10), TAKEUSDT 05.12 03:08 (-2.03), AGTUSDT 02.12 07:41 (-1.85), SAPIENUSDT 07.12 11:30 (-1.84). The MACD bar's close is the reader's; the rest is redone.

### Not checked

- The size is not cut to the traded $, unlike the live rule's: 20 lots are too large and carry 312 $ of the 1 739. A market exit refused by the price bound: 5 of 195 stops, 27 $ (verifier).
- Our own order's effect on the book.
- New days: every number here is from days whose rows were seen before the page was written.
- Orders resting at the ms of a fill, and their margin: the deposit book takes lots when they are filled, not when they are sent. $ printed beyond our price. A flight longer than 4 ms inside a blow. 3 538 orders and 12 569 moves a day for 5.3 fills.
- The candidate bar was passed by a cell chosen after its own 8 levels x 3 horizons on these days.
- 50 fills (396 $ of the 1 739) stand in the last half hour before a delisting at 09:00 UTC (PUMPBTCUSDT 27, 1000000BOBUSDT 16, MITOUSDT 6, PROMPTUSDT 1), when Binance as a rule takes no new positions; its notices for these four are not read (verifier).

### Time

Step 0 again 135 s, exits 29 s, reading 1 s (srv, 5 threads).

