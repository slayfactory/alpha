# TK-1127 / H-577: a buy order past the size of a funding stamp's fall - read A of PS-1573: **does not pay**

Label: a lead on the open half that did not pay on the shut half of the same weeks. No vessel is closed; this says this rule on these 39 days. Page: `funding-second-draft.md` (PS-1573, at 311474249). Raw output of A, committed before this text: `funding-second/a/` (76fbd479d). Numbers are **measured** on stored prints; the fills and dollars are a **model** on them (no book was read). % of a position after fees.

Owner: «искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «только если пробуешь не упарывайся жестко. сначала мвп собирай».

## 1. A's word and row

The trade: buys at PRED <= - 0.3 %, 1.25 rates under the price, cancel at T + 0.5 s, out 10 s after the fill, stop 1 rate. Shut half of 1 October - 18 December 2026, 744 coin-stamps (PRED off the paid rate by over 10 % on none; the paid rate on the 2 % cap on 27).

| | open half (chosen on) | **A (shut half)** |
|---|---|---|
| fills / stamps | 208 / 181 | **216 / 194** |
| mean % a fill | + 0.167 | **- 0.032** |
| 95 % band, days drawn whole | + 0.055 .. + 0.261 | - 0.138 .. + 0.074 |
| won, % | 64 | 52 |
| mean win / mean loss, % | + 0.55 / - 0.52 | + 0.44 / - 0.54 |
| plus over minus | 1.90 | 0.88 |
| stopped, % | 18 | 26 |
| furthest for: median / most | 0.57 / 2.85 | 0.47 / 2.72 |
| furthest against: median / most | - 0.26 / - 2.21 | - 0.30 / - 3.34 |
| sum, % / without the best day / coin | + 34.8 / + 28.8 / + 27.7 | - 7.0 / - 11.6 / - 12.0 |
| one deposit of 500 $: fills, $ | 181, + 135 $ | 194, - 30 $ |
| $ a month / % of the deposit | + 101 / + 20 | - 23 / - 4.6 |
| largest fall, $ | 16 | 95 |
| Sharpe by day x sqrt(365) | 7.2 | - 1.7 |

The three bars of the page: mean + 0.050 or more - **no**; band above zero - **no**; above zero without the best day - **no**. PRED within 10 % of paid: the same 216 fills, the same word.

**Both halves joined, a plain line and no word:** 424 fills, sum + 27.8 %, mean + 0.066 %.

### By month, rate, period, price step (the trade; mean %, fills, won %, plus over minus)
| row | open half | A |
|---|---|---|
| October | + 0.134 (76; 66; 1.56) | + 0.015 (37; 62; 1.05) |
| November | + 0.162 (62; 65; 2.09) | + 0.066 (109; 62; 1.32) |
| December | + 0.208 (70; 63; 2.26) | **- 0.211** (70; 31; 0.34) |
| rate 0.3 - 0.5 % | + 0.066 (76; 57; 1.43) | - 0.010 (87; 49; 0.95) |
| rate 0.5 - 1 % | + 0.216 (86; 69; 2.27) | - 0.026 (84; 54; 0.89) |
| rate over 1 % | + 0.243 (46; 70; 1.90) | - 0.088 (45; 53; 0.79) |
| period 1 h | + 0.268 (97) | - 0.066 (98) |
| period 4 h | + 0.107 (103) | + 0.025 (107) |
| period 8 h | - 0.281 (8) | - 0.285 (11) |
| price step under 0.01 % | + 0.114 (56) | - 0.087 (43) |
| price step 0.01 % and over | + 0.187 (152) | - 0.019 (173) |

Furthest for / against (medians) by rate, A: 0.3 - 0.5 % 0.28 / - 0.22; 0.5 - 1 % 0.47 / - 0.32; over 1 % 0.95 / - 0.41. By month and by price step they are not in A's raw output.

### By k (same cancel, exit and stop)
| k | 0.75 | 1 | **1.25** | 1.5 | 2 | 3 |
|---|---|---|---|---|---|---|
| open half | - 0.156 (534) | + 0.018 (365) | + 0.167 (208) | + 0.247 (95) | - 0.011 (19) | + 2.021 (3) |
| A | - 0.253 (550) | - 0.120 (395) | - 0.032 (216) | - 0.004 (112) | - 0.209 (27) | + 0.627 (4) |

### By exit (the same fills; `cells-c0.5.tsv`)
| exit | open mean / won | A mean / won |
|---|---|---|
| 3 s, no stop | + 0.127 / 65 | + 0.062 / 60 |
| **10 s, no stop** | + 0.237 / 69 | **+ 0.018** / 56 |
| 30 s, no stop | + 0.238 / 63 | + 0.140 / 63 |
| 60 s, no stop | + 0.224 / 66 | + 0.170 / 58 |
| 10 s, stop 1 rate (the trade) | + 0.167 / 64 | - 0.032 / 52 |
| 10 s, stop 2 rates | + 0.189 / 68 | + 0.017 / 56 |
| stall 0.5 s / stall 2 s | + 0.032 / + 0.140 | + 0.009 / + 0.078 |
| take 1 rate, no stop | + 0.073 / 90 | + 0.063 / 86 |
| take 0.75 rate, no stop | + 0.139 / 83 | + 0.126 / 81 |
| take 1 rate, stop of its size | - 0.044 / 58 | - 0.119 / 46 |
| take 0.75 rate, stop of its size | + 0.010 / 58 | - 0.036 / 55 |

## What turned
- **The way back by 10 s:** + 0.24 without a stop on the open half, + 0.02 on A. Later exits on A read higher (30 s + 0.14, 60 s + 0.17), their bands by stamp include zero, and they were read after the fact.
- **k 1:** + 0.018 on the open half (the note's first form: + 0.004), - 0.120 on A. Every k from 0.75 to 2 is below zero on A.
- **December:** - 0.211 on 70 fills, 31 % won, 36 % stopped.
- **Three of 18 exits keep a band by stamp above zero on both halves:** a take at 0.75 rate without a stop (+ 0.139 and + 0.126), a take at 1 rate without a stop (+ 0.073 and + 0.063), stall 2 s (+ 0.140 and + 0.078). Picked after the read, 18 exits looked at. Take 0.75: won 83 and 81 %, on A mean win + 0.32 against mean loss - 0.68, December + 0.016, furthest against - 5.04 and - 4.96 %; with a stop of its own size it is - 0.036 on A. Rows seen, not findings: they need days nobody has read.

## The neighbours, and the attack (`a/trade.tsv`)
| row, A | fills | mean % |
|---|---|---|
| the page's first form (cancel 5 s, stop 2 rates) | 319 | - 0.045 |
| no stop | 216 | + 0.018 |
| exit never above the last seller's print / at the first seller's print | 216 | - 0.057 / + 0.024 |
| cancel at T + 60 s | 502 | - 0.094 |
| flight 20 ms / 50 ms | 217 / 220 | - 0.009 / - 0.002 |
| stamps on the cap | 4 | - 0.786 |
| positive rates, mirrored | 14 | - 0.419 |
| T - 30 min / T + 30 min | 2 / 1 | - 1.10 / - 0.75 (too few to compare) |
| filled 0 - 100 ms after T (cancel 60 s) | 3 | + 1.33 |
| filled 100 - 200 / 200 - 500 ms | 7 / 204 | - 0.07 / - 0.05 |

None of the neighbours reaches the bar on a sample that could carry it. Orders refused: none of 2 628 (12 at a flight of 50 ms); fills before T: none. Without the best day and the best coin the sum gets worse (table of section 1).

## Deviations
- **A ran with a50322321, not 311474249:** the page's commit fails CI on one clippy lint; a50322321 adds a type alias only (the coordinator read the diff); on the open half 25 of 25 output files are the same byte for byte.
- **Read B (2025) is not run** (the coordinator, after A): by the page, A not and B paying would read «paid, not seen now», no order, so no answer of B changes what is done; the sale's own fills on 2025 are unread, but 2025 is not unseen for it: TK-976 read the mean way after these stamps there (4 ms - 16 s; for rates of 1 % and more - 0.34 % by + 100 ms, - 0.54 % by + 250 ms). No file of 2025 was fetched for it. The gate of the public-file reader was stopped with it.
- The sale account below needed a mode of the reader that places no order (`fund-sec --sale`, fb1f3d275), run after A. Its `sale.tsv` and `moment.tsv` on the shut half equal A's raw output byte for byte.
- A was read from the tick store: `drops-a.tsv` names what it lacks (311 coin-stamps of coins or days not in it, 4 LYNUSDT, 2 without a print before T; both signs, rates of 0.1 % and more).
- The verifier's 49 fills of the open half's last days are 15 - 18 December, not 16 - 18.

## 2. The sale as an account, both halves (no trade, no verdict)

At the stamp a market order goes with the fall (sells at a negative rate, buys at a positive one), sent at T + 4 or T + 100 ms, in the book 4 ms later, out by market 500 ms after it was sent, two taker fees. Every coin-stamp of |PRED| 0.1 % and more. «Never» - the position pays no funding; «always» - it pays the paid rate. Tables: `funding-second/sale-open/`, `funding-second/sale-shut/` (`sale-account.tsv`, `sale-bulk.tsv`).

| \|PRED\| | sent | half | n | never: mean / won % | always: mean / won % |
|---|---|---|---|---|---|
| 0.1 - 0.3 % | T + 4 | open | 1 447 | - 0.014 / 35 | - 0.181 / 4 |
| | | shut | 1 856 | - 0.012 / 38 | - 0.179 / 5 |
| 0.3 - 0.5 % | T + 4 | open | 308 | + 0.186 / 89 | - 0.195 / 12 |
| | | shut | 348 | + 0.154 / 84 | - 0.229 / 8 |
| | T + 100 | open | 308 | + 0.138 / 83 | - 0.243 / 7 |
| | | shut | 348 | + 0.129 / 82 | - 0.254 / 5 |
| 0.5 - 1 % | T + 4 | open | 278 | + 0.432 / 95 | - 0.265 / 15 |
| | | shut | 285 | + 0.419 / 95 | - 0.292 / 13 |
| | T + 100 | open | 278 | + 0.396 / 95 | - 0.301 / 9 |
| | | shut | 285 | + 0.402 / 96 | - 0.309 / 10 |
| over 1 % | T + 4 | open | 156 | + 1.094 / 97 | - 0.389 / 17 |
| | | shut | 139 | + 1.023 / 98 | - 0.475 / 12 |
| | T + 100 | open | 156 | + 1.089 / 96 | - 0.394 / 17 |
| | | shut | 139 | + 1.122 / 99 | - 0.376 / 13 |
| **0.3 % and more** | T + 4 | open | 742 | **+ 0.469 / 93** | **- 0.262 / 14** |
| | | shut | 772 | **+ 0.408 / 90** | **- 0.296 / 11** |
| | T + 100 | open | 742 | + 0.435 / 90 | - 0.297 / 10 |
| | | shut | 772 | + 0.408 / 90 | - 0.296 / 8 |

The entry is the worst print from the last one before the arrival to 20 ms after it; at T + 4 in 18 (open) and 11 (shut) of 100 nothing prints in those 20 ms and the price is from before the order. Priced never better than the last print of the side it hits (verifier), T + 4: never + 0.382 / + 0.354, always - 0.349 / - 0.350.

0.3 % and more, by month (never / always, mean %):

| month | T + 4 open | T + 4 shut | T + 100 open | T + 100 shut |
|---|---|---|---|---|
| October | + 0.492 / - 0.192 (309) | + 0.533 / - 0.183 (126) | + 0.460 / - 0.224 | + 0.489 / - 0.227 |
| November | + 0.459 / - 0.272 (189) | + 0.389 / - 0.315 (373) | + 0.397 / - 0.335 | + 0.393 / - 0.311 |
| December | + 0.448 / - 0.342 (244) | + 0.377 / - 0.323 (273) | + 0.432 / - 0.359 | + 0.392 / - 0.308 |

0.3 % and more, sums in % (all / without the best day / without the best coin):

| | open | shut |
|---|---|---|
| never, T + 4 | + 348 / + 321 / + 314 | + 315 / + 292 / + 292 |
| always, T + 4 | - 194 / - 196 / - 200 | - 229 / - 230 / - 230 |
| never, T + 100 | + 322 / + 295 / + 295 | + 315 / + 291 / + 291 |
| always, T + 100 | - 220 / - 225 / - 229 | - 229 / - 230 / - 230 |

**Where the bulk of a stamp's fall starts** (the steepest 10 ms of the mean move over rate of its coins of 0.3 % and more), ms after T, p10 / p25 / median / p75 / p90:

| month | open (stamps) | shut (stamps) |
|---|---|---|
| October | 56 / 161 / 273 / 312 / 346 (144) | 75 / 159 / 231 / 332 / 367 (58) |
| November | 243 / 271 / 292 / 311 / 332 (97) | 233 / 263 / 283 / 309 / 330 (193) |
| December | 238 / 281 / 309 / 331 / 350 (115) | 282 / 304 / 325 / 344 / 378 (144) |
| all | 150 / 239 / 293 / 318 / 345 (356) | 180 / 266 / 301 / 329 / 357 (395) |

- Entries of 0.3 % and more in the book before the bulk: all of them at T + 4 ms, 95 - 96 % at T + 100. If exactly those are charged, the account is - 0.261 / - 0.296 (T + 4, open / shut) and - 0.275 / - 0.274 (T + 100).
- The share of all entries that may be charged before the sum is zero, if the charge falls evenly: 0.64 open, 0.58 shut (T + 4). It need not fall evenly: it may fall by time, and then by the line above nothing is left.
- TK-976 («Weak points» 2) quotes the exchange's page: «There is a 15-second deviation in the actual funding fee transaction time. For example, when you open a position at 08:00:05 (UTC), the funding fee could still apply».

**What one live test must show,** on one stamp with a position of the smallest size, opened between T + 4 and T + 100 ms and closed within seconds:
1. the ms at which the exchange filled the entry (its own trade time);
2. the ms at which the bulk of that stamp's fall started (public prints), and so whether the entry stood before it;
3. whether a funding payment was booked to the position, and the ms of that booking (the income record).

Not charged with the entry before the bulk: the account above is the one to study. Charged: the sale is - 0.3 % a time. One stamp answers for one stamp's timing only.

## 3. What was not checked
- The book and our place in the queue (a print beyond the price is taken as a fill); the exchange's answer time in the crowd's ms; the stop as an order at the exchange (counted as our own process).
- Whether a position opened after T is charged.
- 2025 (read B) and January - September 2026 (shut by the owner's word on the main strategy).
- Coins the tick store does not hold.
- The coins' ordinary overshoot on the shut half (read on the open half only: - 0.097 %).
- Furthest for and against by month and by price step on A.
- The public-file reader against the store on real files (unit tests only).
- Another venue; a position limit on a coin at a big rate.
