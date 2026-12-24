# TK-1125 / H-537, second page: can the order before the wall stand there

Page: `wall-stand-draft.md` (amends PS-1547). Object: the fills of the true wall at 1.5 % and 0.5 % before it, 1 October - 18 December 2026, LYNUSDT out, seen days. **Step 0 only, blind: no R, no $ of a result.** Step 1 waits for the coordinator's read and the verifier's record.

Code: `src/wickentry/beforewall/stand.rs` (`new-highs before-wall-stand`), the machine's timing and arming limit in `machine.rs`; launcher `tools/p42/tk1125/beforewall/run.sh`; tables `wall-stand/`.

## Step 0 as built, written before the numbers

- **One pass of the order machine per coin in eight settings**: the step of the page before it (mark + 95 ms, flight 4 ms); flight 20 and 100 ms; mark + 250 and + 500 ms; arming within 3, 5, 8 %.
- **Which fill is the same fill.** Coin, place, side and the millisecond of the fill. A fill of another setting that is not among the first setting's is counted as new.
- **a. At a fill.** The robot decides 4 ms before it (what it knew then; its message needs as long). Resting = every order of the same place decided to be sent and not yet gone, on all coins. Nearest first = the signed distance of the coin's last print to the wall of the last fresh mark row, on the blow's side; an order of a coin without a fresh row (an hour far from the wall) is last. Ties: the older order first.
- **Budget.** «Rest and stand» = open lots (kept fills, until their stored exit) and resting orders. Orders are taken nearest first while they fit; the fill is kept when its own order is among them. Size = 5 $ over the distance from the price to the stop with the fees (about 245 $ at 1.5 %, 470 $ at 0.5 %).
- Not modelled in a: an order sent again after a push-out being refused because a print already stood at its price (it then would not fill).
- **b. Arming.** The arming asks for both: the 1 % move of the page and the arming print within X % of the wall of the mark row known then (no fresh row = not armed). Because 5 and 8 % reach hours that step 0 did not fetch, the mark hours within 8 % of the true wall are fetched into a copy of the mark store; the three arming settings read that copy, everything else reads step 0's.
- **Messages** = send, move (every new price sent, also one overtaken on the way), cancel, stamped when decided. «A fill in such seconds» = the 10 s (or the minute) that ends at the fill holds more than 300 (1 200) of our messages. The first setting's messages leave out orders of far hours (no mark row there), so its counts are a lower bound.
- **c.** $ of the prints strictly beyond our price from the fill print to 1 s after it, either side's; «under size» = less than the order's size.
- **d.** A stop «touched before it stands» = a print at or beyond the stop within twice the flight after the fill (the fill is known one flight late, the stop flies another).

- **The second count of «the same fill»** (column `within_1s`, added **after** the first numbers were seen, because the same millisecond counts a fill taken a moment later as lost): a fill of the same coin, place and side within ±1 s of the first setting's fill. Both counts are shown; nothing else changed between the two runs (at-fill, printed and fill tables byte-equal).

## Step 0 read (no R, no $ of a result)

Fills: 421 (1.5 %) and 331 (0.5 %), equal to the stored ones.

### a. What rests at a fill, and what one 500 $ deposit holds

| place | resting orders med / p90 / max | notional med / p90 / max, $ | our rank med / p90 | kept at 1 000 $ | 2 500 $ | 5 000 $ |
|---|---|---|---|---|---|---|
| 1.5 % | 3 / 112 / 366 | 736 / 27 230 / 89 068 | 1 / 2 | 393 (93.3 %) | 404 (96.0 %) | 414 (98.3 %) |
| 0.5 % | 3 / 66 / 358 | 1 432 / 31 454 / 170 475 | 1 / 2 | 301 (90.9 %) | 313 (94.6 %) | 319 (96.4 %) |

At 2 500 $ the fill coin stood (median, 4 ms before the fill) 2.6 % from the wall for kept fills and 10.5 % for lost ones at 1.5 %; 1.6 % and 6.9 % at 0.5 %.

### b. Arming within X % of the wall (messages are ours: send, move, cancel)

| place | arming | orders / moves / cancels a day | most in 10 s / 60 s (limits 300 / 1 200) | fills in seconds over a limit | fills | first run's fills kept, same ms | within 1 s |
|---|---|---|---|---|---|---|---|
| 1.5 % | none | 2 429 / 12 577 / 2 416 | 4 203 / 18 276 | 65 | 421 | 100 % | 100 % |
| 1.5 % | 3 % | 19 / 20 / 5 | 90 / 175 | 0 | 405 | 67.5 % | 86.5 % |
| 1.5 % | 5 % | 26 / 64 / 14 | 90 / 339 | 0 | 416 | 83.6 % | 94.3 % |
| 1.5 % | 8 % | 79 / 322 / 67 | 230 / 1 041 | 0 | 417 | 91.0 % | 97.2 % |
| 0.5 % | none | 2 425 / 12 587 / 2 418 | 4 201 / 18 301 | 43 | 331 | 100 % | 100 % |
| 0.5 % | 3 % | 13 / 28 / 7 | 91 / 162 | 0 | 316 | 75.8 % | 90.3 % |
| 0.5 % | 5 % | 22 / 73 / 16 | 99 / 363 | 0 | 318 | 85.5 % | 93.7 % |
| 0.5 % | 8 % | 76 / 332 / 69 | 235 / 1 076 | 0 | 320 | 90.9 % | 94.9 % |

By the page's rule («the narrowest that keeps 95 %, else the widest») the arming is **8 %** under either count: by the same millisecond none keeps 95 %; within 1 s only 1.5 % at 8 % does (97.2 %), 0.5 % none. At 8 % both message maxima are under the limits.

### c. Printed beyond our price, fill to + 1 s

| place | $ p10 / med / p90 | our size, med $ | fills with less than our size |
|---|---|---|---|
| 1.5 % | 1 158 / 31 671 / 242 681 | 240 | 4.3 % |
| 0.5 % | 606 / 11 711 / 122 425 | 474 | 8.5 % |

### d. Slower flight, later mark

| place | setting | fills | of the first run's, same ms | within 1 s | stop touched before it stands |
|---|---|---|---|---|---|
| 1.5 % | mark + 95 ms, flight 4 ms | 421 | 100 % | 100 % | 0.7 % |
| 1.5 % | flight 20 ms | 385 | 72.7 % | 86.9 % | 0.8 % |
| 1.5 % | flight 100 ms | 360 | 57.7 % | 77.0 % | 1.4 % |
| 1.5 % | mark + 250 ms | 437 | 85.5 % | 95.7 % | 3.2 % |
| 1.5 % | mark + 500 ms | 465 | 72.0 % | 91.4 % | 6.9 % |
| 0.5 % | mark + 95 ms, flight 4 ms | 331 | 100 % | 100 % | 1.5 % |
| 0.5 % | flight 20 ms | 312 | 76.7 % | 89.1 % | 2.6 % |
| 0.5 % | flight 100 ms | 286 | 58.0 % | 76.7 % | 4.5 % |
| 0.5 % | mark + 250 ms | 353 | 84.3 % | 94.3 % | 6.5 % |
| 0.5 % | mark + 500 ms | 383 | 72.8 % | 91.5 % | 11.5 % |

A setting also takes fills the first run did not (e.g. 162 of 465 at 1.5 %, mark + 500 ms, by the same millisecond).

### Checked by hand

Five kept and five lost fills at 1.5 % / 2 500 $, rebuilt from public trades and mark rows (`hand_stand.py`, `wall-stand/hand_stand.txt`): the distances of the fill coin and of the nearer orders, the open lots, the budget sum and the verdict agree on **10 of 10**.

### Not counted

- Messages of the pushed-out and re-sent orders of a. are not in the message counts of b.
- Without arming, orders of hours far from the wall have no mark row, so those message counts are a lower bound.
- A re-sent order refused because a print already stood at its price is not modelled.
- The arming settings needed wider mark hours than step 0 had: 41 530 coin-hours within 8 % fetched into a copy of the store (none missing).

## Step 1 read (seen days, 1 October - 18 December 2026)

**By the page's rule yes at 4 ms and a row known after 250 ms: +0.38 R [0.09; 0.85], 89 % of the allowed fills (64 % of the page's 421 by the ms, 79 % within a second). Not proven slower: with 20 ms of flight or a row at 500 ms the band is on zero. On every contract it adds nothing beside live.** 367 lots, **+0.38 R a lot** [0.09; 0.85] by 3-day blocks (the wider), [0.11; 0.66] by coin-days; 589 $ plain; on one 500 $ deposit at 1x 347 lots, 554 $, drawdown 126 $. Fills kept: 89 %.

Code: `src/wickentry/beforewall/held.rs`, `heldread.rs` (`new-highs before-wall-held`, `book walk --beyond-after`, `before-wall-held-read`), launcher modes `held | walk | held-read`; tables `wall-stand/step1/`.

### The main cell, as built

- Mark row known 250 ms after its stamp; armed within 8 % of the true wall; place 1.5 %, flight 4 ms.
- 5x margin (2 500 $): resting orders and open lots together, nearest to its wall first, on this cell's own orders and fills.
- Size = min(5 $ / risk, 500 $), then cut to what takers of the other side traded at our price or beyond from the fill's millisecond to 1 s later (the live rule's `fc=100`, the verifier's cut). Those later prints are what a resting order would have been filled with as they came (a partial fill); no decision is read from them.
- Exit at the book's mended price (`own_px`, the verifier's column); a frozen or missing book keeps the tape's price. **0 lots of the main cell** have no book (they sat in the last half hour before a delisting).
- Price step: the day before's divisor, or today's earlier prints when coarser (from 1 000 prints at 20 prices). Lots with no earlier print: 0.
- Out: LYNUSDT (the owner's word: «лин не может быть в выборке. это неторгуемо»); fills of the last 30 min before a delisting, 51 of the 429 fills (the verifier's rule; Binance shut new positions earlier for some: PTBUSDT and MITOUSDT 47.5 hours before, GUAUSDT 45.75. 6 of the 367 lots stand there; without them 361 lots, +0.37 R [0.06; 0.85], 577 $).
- Delisting is read from the tape (the contract's last print at 09:00 UTC and none after): 1000000BOB, GUA, HEI, MITO, MOVR, PROMPT, PTB, PUMPBTC, VELODROME (`h-ended.tsv`). The verifier counted four of them.

### Gates

| row | lots | R a lot | $ plain | 500 $ 1x (drawdown) | verifier |
|---|---|---|---|---|---|
| 95 ms, no arming limit, cut, book | 421 | +0.63 | 1 163 | 1 006 (89) | 421, +0.63, 1 163, 1 006 (89) |
| 250 ms, without the last half hour, his four contracts | 387 | +0.47 | 776 | 624 (125) | 387, +0.47, 774, 622 (125) |
| the same, nine contracts (GUAUSDT 17.12 also out) | 386 | +0.44 | 770 | 618 (125) | |

### Fills kept

| of what | kept | share |
|---|---|---|
| the verifier's strict set, same millisecond (386 here) | 344 | 89.1 % |
| the same set, within 1 s | 363 | 94.0 % |
| this cell's own fills before the budget (378) | 367 | 97.1 % |
| the page's own 421 fills, same millisecond / within 1 s | 271 / 331 | 64.4 % / 78.6 % |
| the same without the last half hour before a delisting (370) | 271 / 331 | 73.2 % / 89.5 % |

The 150 lost make +1.04 R a lot, the 271 kept +0.41 (verifier).

Of his 387 the same-millisecond share is 88.9 %. The lowest of the first three is above 70 %. 96 of the 367 lots are not among the first page's fills.

### The set (`h-main.tsv`)

| set | lots | R a lot [3-day blocks] | $ |
|---|---|---|---|
| all | 367 | +0.38 [0.09; 0.85] | 589 |
| October / November / December | 134 / 45 / 188 | +0.67 / +0.93 / +0.05 | 440 / 174 / -25 |
| falls (we buy) | 198 | +0.23 [-0.13; 0.90] | 127 |
| - October / November / December | 61 / 19 / 118 | +0.39 / +1.05 / +0.01 | 114 / 66 / -52 |
| rises (we sell) | 169 | +0.57 [0.23; 1.02] | 462 |
| - October / November / December | 73 / 26 / 70 | +0.89 / +0.83 / +0.14 | 326 / 108 / 27 |
| without the 3 best coin-days (the «events») | 291 | +0.29 [0.01; 0.79] | 309 |
| without IRYSUSDT | 324 | +0.32 [0.06; 0.85] | 415 |
| without 4 December | 298 | +0.49 [0.12; 0.92] | 630 |
| price step under 0.01 % of the price | 127 | +0.76 [0.32; 1.04] | 456 |
| price step 0.01 % or more | 240 | +0.19 [-0.10; 0.84] | 133 |

Plain sum: won 41 %, mean win / mean loss 11.44 / -5.35 $, plus / minus 1 739 / -1 150 $ (1.51), drawdown 142 $, worst trade -11.86 $, МПП median 4.15 %, МПУ median -2.06 %.

15 of the 367 lots are cut, 10 of them by more than half; 2 218 $ of planned size did not trade. 3 of them to 0 $ (GUAUSDT 2, STARUSDT 1): nobody could have filled them. Without them 364 lots, +0.37 R [0.07; 0.86], the same $ (verifier).

### Rows, no verdict (`h-rows.tsv`; same terms unless said)

| row | lots | R a lot [3-day blocks] | $ plain | drawdown $ |
|---|---|---|---|---|
| main | 367 | +0.38 [0.09; 0.85] | 589 | 142 |
| the same lots at the tape's price | 367 | +0.52 [0.24; 0.93] | 819 | 111 |
| the same, the walk's `real_px` | 367 | +0.43 [0.16; 0.87] | 680 | 111 |
| mark row known after 95 ms | 354 | +0.44 [0.19; 0.81] | 654 | 106 |
| mark row known after 500 ms | 395 | +0.27 [-0.02; 0.71] | 445 | 188 |
| flight 20 ms | 336 | +0.20 [-0.07; 0.62] | 231 | 205 |
| flight 100 ms | 305 | +0.33 [0.03; 0.78] | 389 | 132 |
| place 0.5 %, the same terms | 280 | +0.68 [-0.09; 1.68] | 821 | 258 |
| at most 5 orders at rest | 365 | +0.40 [0.10; 0.85] | 605 | 142 |
| with the last half hour before a delisting | 418 | +0.47 [0.13; 0.89] | 772 | 142 |
| without the last 60 min | 367 | the main cell: no fill between 30 and 60 min | | |
| before the budget | 378 | +0.43 [0.11; 0.91] | 703 | 153 |

Place 0.5 %: +1.98 R of the first page was the tape without the cut; on these terms it is +0.68 with the band on zero, won 33 %.

### Messages (main cell, `h-msgs.tsv`)

237 in the worst 10 s against 300, 1 066 in the worst minute against 1 200; 485 a day. No fill stands in a second over a limit. With the budget's push-outs and re-sends it is at most 427 in 10 s and 1 820 in 60 s, over the limits on 4 December only; 21 fills stand there (verifier, upper bound).

### Beside the live rule 1504 (its book exits; `h-joint.tsv`, `h-pairs.tsv`; one deposit at 1x, its four grids)

| | live alone | H-537 alone | both | both at live's drawdown |
|---|---|---|---|---|
| $ | 1 306 - 1 352 | 554 | 1 612 - 1 693 | 1 278 - 1 338 |
| drawdown $ | 147 - 153 | 126 | 188 - 198 | |

At live's drawdown the joint book makes 3 - 47 $ **less** than live alone. 173 - 177 of the 367 fills are of a coin and side live holds, or held under 60 s ago; our price is the better one in 169 - 172 of them (median 7.8 - 8.1 %); there ours make +231 to +251 $, the live lots -373 to -71 $.

**Row, no verdict, chosen after the numbers were seen:** live trades the fine step only. The wall's 127 fine-step lots beside it (one deposit at 1x, live 954 $ at a drawdown of 52 $): 1 235 $ at 55 $, at live's drawdown +221 $ (198 - 242 by grid), better in 0.92 of the draws of 3-day blocks. Without IRYSUSDT in either book +110 $, without the wall's 3 best coin-days +3 $. October +193, November +19, December +69 $ plain (verifier).

### Five lots by hand

Five lots of the main cell (`hand_held.py`, `step1/hand_held.txt`), rebuilt from the public aggTrades, the raw mark rows and the book store's files: one cut in size (IOTXUSDT 09.12, 33 of 246 $), two new to the first page (MEMEUSDT 02.12, IRYSUSDT 23.10). Price, fill, arming, stop, way out, tape exit, size and book price (within 1.3 bps) agree on **5 of 5**. A first run of the script read the last print of the arming millisecond in place of the print that armed and showed one difference; the script was corrected, not the reader.

## What contradicts it

- On these terms R is under half the first page's (+0.83 to +0.38), $ a third (1 739 to 589).
- Beside live at equal drawdown it adds nothing (-47 to -3 $).
- The band reaches zero with the mark row at 500 ms and with a flight of 20 ms. Flight 100 ms reads above 20 ms: the rows move by more than the delay itself explains, so the path of the fills is noise of this size.
- December, the largest month (188 of 367 lots): +0.05 R, -25 $.
- Falls alone (+0.23) and the coins of a price step of 0.01 % or more (+0.19, 240 lots) have the band on zero; without the 3 best coin-days the lower edge is 0.01.

## Not checked

- A re-sent order refused because the price was already there.
- The rest of a cut order left resting after the second (its margin is freed here).
- Our own order's effect on the book.
- Binance's delisting notices for the nine contracts.
- New days: every number is from days seen before both pages.
- The false walls were not run on these terms.
