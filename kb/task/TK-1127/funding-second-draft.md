# TK-1127 / H-577: a buy order past the size of a funding stamp's fall, on a shut half of this autumn and, apart, on 2025 (page; no price of either sample read)

**Seen before:** TK-976 read the mean way of the price after the same stamps (2025: 4 ms - 16 s; 12.12.2025 - 7.12.2026: 1 - 300 s). No order past the rate was filled there.

Read before the run: critic `docs/research/reviews/tk1127-critic-2026-12-25-funding-second.md` (FIX, eleven texts), verifier `docs/research/reviews/tk1127-verifier-2026-12-25-funding-second.md` (RETURN: one rule, five texts). Both are in. The open half the trade was chosen on: `funding-second.md`.

Owner: «искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «если 5 стоп, тогда должна быть минимум 5 прибыль, а желатеьно соотношение 1к1.5 или 1к2» · «только если пробуешь не упарывайся жестко. сначала мвп собирай».

**Row.** Vessel «wins», an event of its own. **Thesis.** See: a coin's funding rate at T is - 0.3 % or lower, known before T, and after T the price falls by about that. Do: lay a buy 1.25 rates under the price only while the crowd leaves, sell 10 s after the fill. Why: the holders for the payment sell together and the book gives way past the fair price, then returns. **If it is false,** the mean fill after fees is not above zero.

## The trade
| step | rule |
|---|---|
| Universe | USDT-perpetuals listed on the day; LYNUSDT out (owner). No coin list |
| Rate | PRED at T - 1 s: the exchange's formula on the 1-minute premium index, minutes closed by T - 60 s; period = the distance to the coin's previous stamp; under 90 % of the minutes = no trade. Cut by the caps below |
| Trade only | PRED <= - 0.300 % (buys). Positive rates are not traded |
| Reference | the last print at or before T - 10 ms, not older than 60 s |
| Price | reference x (1 - 1.25 x \|PRED\|), rounded down to the coin's step (greatest common step of the day's prints before T, under 2 000 prints the exchange's `tickSize`) |
| Order | post-only, sent T - 10 ms, in the book T - 6 ms; refused if the last price is already under it |
| Fill | only by a print below the price, after it is in the book, up to **T + 0.5 s** + 4 ms. Reason: the crowd comes at one moment 0.16 - 0.4 s after T; on the open half the 92 fills after T + 0.5 s made - 0.10 % |
| Exit | market, reduce-only, sent 10 s after the fill; given the lowest print of the 20 ms after it arrives (+ 4 ms). The stop and the timed exit are one order, never two |
| Stop | **1 x \|PRED\|** under the entry, our own process, armed 4 ms after the fill: a print at or below it sends that one sale at once (same worst-print rule) |
| Size | min(500 $, 5 $ / stop distance); **one deposit of 500 $, first come first served**: a position that does not fit whole is not taken |
| Fees | 0.014 % maker in, 0.035 % taker out. Funding not counted (the position receives) |

**Caps.** No cap of today's `fundingInfo` anywhere.
- 1 October - 18 December 2026: 2 % for every coin.
- 2025: by coin and calendar month, from the paid rates alone: the largest paid size of the month, when 3 stamps or more stand exactly on it and it is 0.3 % or more; else no cap. The whole month is used, stamps after T included: the cap itself was public on the day.
- Counted beside: the stamps whose paid rate stands on the cap. Stamps whose PRED differs from the paid rate by more than 10 % are counted and shown apart, and the word is also given without them.

Code: `alpha-look fund-sec --trade` (`looks/src/fundsec/`): `trade.txt` holds the words, `trade.tsv` every row. A test holds the cancel and the stop, another a rate over the cap.

## The shut sample
Two reads, two words.
- **A (main):** the shut half of 1 October - 18 December 2026 (blocks 4, 7, 9, 13, 14, 15, 16, 18, 19, 20, 22, 24, 25), about 800 coin-stamps, about 215 fills (**model**). Read from the tick store: a coin it does not hold is counted as missing (on the open half 341 of 2 559 coin-stamps).
- **B:** 2025, by quarter, about 4 800 coin-stamps. B never changes A's word. Expected for B, written before: few fills by T + 0.5 s and no pay, for in 2025 only half of the rate was given back in the first second (0.9 now). Contracts listed on the day, those taken off since included: the list from the public bucket, not from `fundingInfo`; the 2025 names of H-575 (`futures-delist-critic/pairs.tsv`) must all be found in it or named as missing. Read from the public aggTrades day files; that reader must first reproduce the open half's fills on the store.

January - September 2026 stays shut by the owner's word on the main strategy.

## The word and its bar
The word for each: mean + 0.050 % a fill or more after fees; the 95 % band, **days** drawn whole (2 000 draws, seed 1), above zero; above zero without the best day. A pays, B not: «pays now», next step new days. B pays, A not: «paid, not seen now», no order. Neither: «does not pay». Either way no vessel is closed.

**Power** (**model**). A: error 0.05 % on about 215 fills. At a true + 0.16 % passed in about 9 of 10, at + 0.10 % (the open half's figure cut by the pick) in about half, at zero in 1 of 40. A miss of A is weak evidence and is said so.

## The open half by this code (chosen on; no word)
`kb/task/TK-1127/funding-second/trade.tsv` (every row), `trade.txt`, `trade-fills.tsv`. 701 coin-stamps at PRED <= - 0.300 %; the paid rate stands on the cap on 21, PRED is off it by over 10 % on 1 (no fill).

| row | fills | mean % | 95 % by day | won | $ on one deposit, 40 days |
|---|---|---|---|---|---|
| **the trade** | 208 (181 stamps) | **+ 0.167** | + 0.055 .. + 0.261 | 64 | 181 fills, + 135 $ (101 $ a month), largest fall 16 $ |
| the page's first form (cancel 5 s, stop 2 rates) | 301 | + 0.106 | + 0.019 .. + 0.201 | 62 | 234 fills, + 98 $ |
| the trade, no stop | 208 | + 0.237 | + 0.120 .. + 0.340 | 69 | 181 fills, + 209 $ |
| exit never above the last seller's print / at the first seller's print | 208 | + 0.146 / + 0.209 | above zero | 63 / 64 | |
| the trade to 14 December | 179 | + 0.176 | + 0.068 .. + 0.284 | 67 | |
| the trade, **15 - 18 December** | 29 | **+ 0.116** | - 0.64 .. + 0.25 | 48 | |
| first form, 15 - 18 December | 49 | - 0.135 | - 0.66 .. + 0.02 | 37 | |
| first form, 15 - 18 December, filled by T + 0.5 s | 29 | + 0.074 | - 0.80 .. + 0.22 | 48 | |
| first form, 15 - 18 December, filled after T + 0.5 s | 20 | - 0.438 | - 0.57 .. - 0.23 | 20 | |

- **The loss of the last days is the late fills** (rows above); the cancel at T + 0.5 s leaves them out. The last days are still weaker than the rest (29 fills: too few to say more). The 49 fills of the verifier's record are 15 - 18 December (four days), not 16 - 18.
- Mean win + 0.55 %, mean loss - 0.52 %, stop 1 rate (0.75 % on average, the critic's count), 18 of 100 stopped. **One to 0.7:** under the owner's one to one. It pays by the share won.
- Months: October + 0.134 (76 fills), November + 0.162 (62), December + 0.208 (70).
- With the caps of today's `fundingInfo`, as the critic ran it: 207 fills, + 0.164 %, won 64, by day + 0.052 .. + 0.258 (his + 0.061 .. + 0.252: the same days, other random draws; 100 000 draws give + 0.058 .. + 0.260).

## Printed beside, chosen by nothing
- The page's first form (cancel 5 s, stop 2 rates); no stop; k 0.75, 1, 1.5, 2, 3; rates 0.3 - 0.5, 0.5 - 1, over 1 % apart; period of 1 / 4 / 8 hours; the fills by ms after T; the exit never above the last seller's print and at the first seller's print.
- By month (A) and quarter (B); price step under / over 0.01 %; stamps on the cap; without the best day and coin; take at 1 rate with a stop of its size.
- Positive rates, the mirrored order. The same order at T - 30 and T + 30 min; flight 20 and 50 ms; cancel at T + 60 s.
- $ on the one deposit, largest fall (`trade.tsv`); Sharpe by day, positions at one stamp, dollars traded beyond the price (`cells-c0.5.tsv`); fills before T and refused orders (`orders.tsv`).
