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
