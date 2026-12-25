# TK-1127 / H-577: the second after a funding stamp, an order past the size of the move - a lead at predicted rates of 0.3 % and more (label: lead on the open half; a stop at the take's distance kills it; no verdict; read by a verifier and a critic, records in `docs/research/reviews/tk1127-*-2026-12-25-funding-second.md`)

Reader: `looks/src/fundsec/` (`alpha-look fund-sec`), tests beside it. Glue: `tools/p42/tk1127/funding_premium_fetch.py`. Tables: `funding-second/`. Page for the shut sample: `funding-second-draft.md`. Numbers are **measured** on the tick store's prints (the fills are a **model** on them: no book was read). Fees 0.014 % maker, 0.035 % taker.

Owner: «искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «либо где огромный винрейт типа 90%+» · «как взять палку ближе к ее концу, иссяканию ее инерции» · «если 5 стоп, тогда должна быть минимум 5 прибыль, а желатеьно соотношение 1к1.5 или 1к2» · «только если пробуешь не упарывайся жестко. сначала мвп собирай».

**Row.** Vessel «wins», an event of its own, not the stick strategy. **Thesis.** See: at a stamp T a coin pays a rate known before T, and after T the price moves by about that rate. Do: before T lay a post-only order k rates from the last price, on the side that takes the overshoot. Why: the holders for the payment leave together and the book gives way past the fair price for seconds. **If it is false,** a fill past one rate does not come back by more than the fees.

## What was run
- Open half only: blocks 1, 2, 3, 5, 6, 8, 10, 11, 12, 17, 21, 23, 26, 27 of 27 three-day blocks from 1 October 2026, days to 18 December (40 days). No price of the shut half after a stamp; no price of 2025.
- Rate: the exchange's formula on the 1-minute premium index, minutes closed by T - 60 s (TK-976 PRED), caps of today's `fundingInfo` (not the caps of the day: the later run holds 2 % for every coin, its figures are on the page). Stamps with |predicted| >= 0.1 %: **2 180** coin-stamps.
- Order: side and distance from the predicted rate; measured from the last print by T - 10 ms; in the book at T - 6 ms; price rounded away from the market on the day's own step; post-only; filled only by a print beyond it; cancelled at T + 5 s (+ 4 ms).
- Exit by market: the worst print of the 20 ms after it arrives (sent + 4 ms). A take needs a print beyond it. A stop is our own process: the trigger print, then a market order.
- Funding is not counted: the position is always the receiver, so charging it could only add.

| dropped | coin-stamps |
|---|---|
| LYNUSDT (owner's word) | 24 |
| coin not in the tick store (100 coins; no day file is missing for a coin that is in it) | 341 |
| under 90 % of the premium minutes | 6 |
| no print in the 60 s before | 8 |

List: `funding-second/drops.tsv`.

## 1. Is the input honest
| predicted against paid | n | same sign | predicted / paid p10 - p50 - p90 | gap, % of price p50 / p90 |
|---|---|---|---|---|
| \|predicted\| 0.1 - 0.3 % | 1 726 | 100 % | 0.977 - 1.000 - 1.021 | 0.002 / 0.005 |
| 0.3 % and more | 803 | 100 % | 0.989 - 0.999 - 1.011 | 0.003 / 0.010 |

- The order's distance from the paid rate is the same as from the predicted one to about 1 %. 64 stamps paid 0.1 % or more with a prediction under it (not traded). `funding-second/predicted-vs-paid.tsv`.
- Post-only refused: 1 of 2 180. **Fills before T: none**, at any k (`funding-second/before-T.tsv` is empty).

## 2. Tables (`funding-second/cells.tsv`: 6 k x 6 bands x 3 sides x 16 exits, every column asked)
Buys (negative rate), exit by market 10 s after the fill, mean % a fill after fees; in brackets the same with a stop 1 rate from the entry.

| k | 0.1 - 0.3 % | 0.3 - 0.5 % | 0.5 - 1 % | over 1 % | 0.3 % and more: fills |
|---|---|---|---|---|---|
| 0.75 | - 0.122 (- 0.135) | - 0.002 (- 0.045) | - 0.015 (- 0.115) | - 0.298 (- 0.379) | 607 |
| 1 | - 0.106 (- 0.125) | + 0.064 (+ 0.030) | + 0.064 (+ 0.008) | - 0.030 (- 0.078) | 469 |
| 1.25 | - 0.101 (- 0.124) | + 0.101 (+ 0.038) | + 0.187 (+ 0.137) | + 0.170 (+ 0.098) | 299 |
| 1.5 | - 0.082 (- 0.107) | + 0.094 (+ 0.033) | + 0.228 (+ 0.140) | + 0.211 (+ 0.057) | 174 |
| 2 | - 0.077 (- 0.099) | + 0.056 (- 0.151) | + 0.284 (+ 0.050) | + 0.350 (- 0.575) | 57 |
| 3 | + 0.024 (- 0.037) | + 0.466 (+ 0.604) | + 1.248 (+ 1.248) | + 3.035 (+ 3.035) | 12 |

**Under 0.3 % nothing pays**: the fees are the size of the overshoot.

k = 1.25, buys, 0.3 % and more (299 fills, 227 stamps), by exit:

| exit | won | mean % | 95 % band by stamp, low | worst % |
|---|---|---|---|---|
| 3 s | 60 | + 0.076 | + 0.020 | - 1.94 |
| **10 s** | 62 | **+ 0.150** | + 0.068 | - 2.40 |
| 30 s | 57 | + 0.106 | + 0.001 | - 3.89 |
| 60 s | 60 | + 0.060 | - 0.064 | - 4.66 |
| stall 0.5 s | 45 | - 0.001 | - 0.045 | - 3.35 |
| stall 2 s | 57 | + 0.095 | + 0.039 | - 1.55 |
| take at 1 rate | **88** | + 0.036 | - 0.015 | - 3.32 |
| take 1 rate, stop 1:1 | 55 | - 0.061 | - 0.100 | - 2.26 |
| take at 0.75 rate | 78 | + 0.063 | - 0.017 | - 3.32 |
| take 0.75, stop 1:1 | 55 | - 0.027 | - 0.089 | - 2.26 |
| 10 s, stop 1 rate (added) | 59 | + 0.091 | + 0.008 | - 2.16 |
| 10 s, stop 2 rates (added) | 62 | + 0.099 | + 0.014 | - 3.65 |

- **Every stop at the take's distance, half or two thirds of it makes the take trades lose**: the price goes further first (median 0.27 % against), then comes back. The two stops «10 s + 1 or 2 rates» were added after the take stops failed, to size by; say so wherever they are read.
- Short side (positive rate): 22 fills, mean + 0.06 % with 2-rate stop, - 7.3 % without the best stamp. Nothing can be read from it.

The page's candidate, k 1.25, 10 s, stop 2 rates, buys, 0.3 % and more:

| what | value |
|---|---|
| fills / stamps / won | 299 / 227 / 61.5 % |
| mean / sum / plus over minus | + 0.099 % / + 29.5 % / 1.46 |
| furthest for: median / most; against: median / most | 0.50 / 2.85 %; - 0.27 / - 3.60 % |
| without the best stamp / coin / day | + 25.9 / + 23.1 / + 22.8 % |
| October / November / December | + 20.5 / + 5.2 / + 3.8 % |
| price step under / over 0.01 % of price | 80 fills + 0.076 / 219 fills + 0.107 |
| hour of the stamp, UTC (`hours.tsv`) | 04: + 11.4 (40 fills), 02: + 5.5 (8), 14: + 4.3 (4), 00: + 2.9 (30), 08 and 12: + 0.3 and + 0.3 (36, 40); 15: - 3.3, 16: - 2.3 (33), 20: - 2.0 (22) |

To 14 December 250 fills, + 0.144 %; 15 - 18 December 49 fills, - 0.135 % (no stop + 0.197 and - 0.088). Without the best three coins the sum is + 12.5, without the best three blocks + 5.7.

## 3. Size (model: no book; a print beyond our price means our level was taken whole)
Position = 5 $ / stop distance, at most 500 $; deposit 500 $.

| | 10 s, stop 2 rates | 10 s, no stop (500 $ flat) |
|---|---|---|
| $ a month / % of the deposit, every position paid for (on one deposit: below) | 84 $ / 16.8 % | 168 $ / 33.7 % |
| largest fall of the running sum | 33 $ | 38 $ |
| Sharpe by day x sqrt(365), 40 days | 6.5 | 9.1 |

- The $ count every position in full, up to four at once. On one deposit of 500 $, first come: 68 $ a month with the stop, 138 $ without.
- Positions at one stamp: median 1, most 4; the stamp is the bet (four stops at once = 20 $).
- Traded in the first second after T: median 131 000 $; beyond our limit while it rested: median 20 600 $; 96 - 97 % of fills had at least our size beyond.
- A later cancel adds worse fills (k 1.25, 0.3 %+, both sides, 10 s): cancel at T + 0.5 / 1 / 2 / 5 / 10 / 30 / 60 s = 223 / 256 / 282 / 321 / 363 / 414 / 453 fills, + 0.192 / + 0.175 / + 0.145 / + 0.149 / + 0.094 / + 0.082 / + 0.076 % (`cancel.tsv`).

## 4. The settlement moment S (a count; `funding-second/moment.tsv`)
Jump of a coin = its first print 0.25 of its rate away. Stamps with 3 or more such coins: 277, 1 532 coin-stamps.

- The first twitch has no common ms (a quarter of the rate: 0.31 of the coins in the densest 10 ms, 0.27 by chance). **The main fall has one:** half a rate down, rates of 0.5 % and more, 0.60 against 0.38 by chance, 160 - 400 ms after T, another ms at each stamp.
- 0.25 of a small rate is one tick: the ms below are the first ticks. The bulk (steepest 10 ms, rates of 0.3 % and more) starts at 263 / 291 / 309 ms in October / November / December, median; on 8 - 24 October at 140 - 210 by the day. Two coins of a stamp fall within 10 ms of each other in 0.36 of the pairs against 0.16 by chance.
- First ticks: the densest 10 ms of a stamp hold 32 % of its coins (median); S (middle of those 10 ms) p10 / p50 / p90 = 12 / 52 / 312 ms; first to last coin, median 331 ms. The same-millisecond rows of the rough look were examples.
- S by month, median: October 67, November 41, December 41 ms. By hour: 34 ms (12) to 58 ms (00); no hour stands out.
- Coins that jump 20 ms or more after the first: 1 102 of 1 532; an order sent 4 ms after the first coin's jump still had 0.28 % of move to T + 1 s, + 0.197 % after two takers with a 500 ms exit. That set is picked by hindsight. The set a trader has (every coin not yet jumped 4 ms after the first, whatever it does later): **1 419 entries, + 0.144 %** (October + 0.20, November + 0.12, December + 0.10). A count; nothing was chosen from it and no band, coin or month rule was tried.
- The 1 419 come from stamps where three coins jump within 2 s; every stamp gives 1 590 entries, + 0.134 %. All of it is rates of 0.3 % and more (506, + 0.481; the rest - 0.027). 1 381 of the 1 419 are opened before the bulk of the fall: charged, they pay - 0.220 %.

## 5. The sale after the stamp as an account (`funding-second/sale.tsv`; sold with the move, out 500 ms later, two takers)
| \|predicted\| | sent | n | never charged | always charged | share of all entries that may be charged before the sum is zero, if the charge falls evenly |
|---|---|---|---|---|---|
| 0.1 - 0.3 % | T + 4 ms | 1 439 | - 0.014 | - 0.181 | below zero even uncharged |
| 0.3 % and more | T + 4 ms | 741 | + 0.470 | - 0.262 | 0.64 |
| 0.3 % and more | T + 100 ms | 741 | + 0.435 | - 0.296 | 0.59 |
| over 1 % | T + 4 ms | 156 | + 1.094 | - 0.389 | 0.74 |

739 of 741 entries at T + 4 ms stand before the bulk, and the exchange's own page says a position opened within 15 seconds after T can be charged: expect - 0.26 %. Between T and that moment the price has given 0.1 - 0.2 of the rate.

## 6. Attack on the candidate
- **Chance, the coins' ordinary overshoot**: the same order at the same distance every 10 s of the same coin-days, away from stamps, same exit: 27 745 fills, won 48 %, **- 0.097 %** (10 s without stop: - 0.062) against + 0.099 at the stamp (`ordinary-k1.25-stop2.tsv`).
- **T - 30 min / T + 30 min**: 18 / 12 fills, - 0.13 / + 0.12 %, bands -0.51..+0.26 and -0.10..+0.31: too few fills to compare (`cells-m30.tsv`, `cells-p30.tsv`). In the other cells of p30 one fill (PUMPBTCUSDT, 5 October 00:30) is - 59 % at 60 s.
- **One evening or one coin**: without the best of each the sum stays positive (table above). October holds two thirds of the sum; the hours after 15 UTC lose.
- **Neighbours of k** (10 s, stop 2 rates): 0.75 - 0.101, 1 + 0.004, 1.25 + 0.099, 1.5 + 0.121, 2 + 0.159 (57 fills), 3 + 1.096 (12). Without a stop: - 0.074, + 0.042, + 0.150, + 0.167, + 0.172. No single k carries it.
- **Flight 20 / 50 ms**: + 0.108 / + 0.126 % (the order still reaches the book near T; the price moves later).
- **Trials**: 1 728 cells and two added exits, all read on the open half. The candidate is the pick of that half; only the shut sample can say anything.
- **Not checked**: the book and our place in the queue (a print beyond the price is taken as a fill); the exchange's own live estimate (PRED is rebuilt from public files); Bybit; a position limit on a coin at a big rate; the 100 coins absent from the store.
