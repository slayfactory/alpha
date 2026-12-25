# TK-1127 / H-577: a buy order past the size of a funding stamp's fall, on days nobody here has looked at (page, nothing of it has been run)

No critic has read this page. The open half it was chosen on: `funding-second.md`.

Owner: «искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «если 5 стоп, тогда должна быть минимум 5 прибыль, а желатеьно соотношение 1к1.5 или 1к2» · «только если пробуешь не упарывайся жестко. сначала мвп собирай».

**Row.** Vessel «wins», an event of its own. **Thesis.** See: a coin's funding rate at T is - 0.3 % or lower, known before T, and after T the price falls by about that. Do: lay a buy 1.25 rates under the price, sell 10 s after the fill. Why: the holders for the payment sell together and the book gives way past the fair price, then returns. **If it is false,** the mean fill after fees is not above zero.

**The trade does not meet the owner's ratio**: it has no take; its stop is 2 rates, its typical win is smaller than the stop. Every take with a stop of the same size, half or two thirds lost on the open half.

## The trade
| step | rule |
|---|---|
| Universe | every USDT-perpetual with a public aggTrades day file for the day; LYNUSDT out (owner). No coin list |
| Rate | PRED at T - 1 s: the exchange's formula on the 1-minute premium index, minutes closed by T - 60 s; period = the distance to the coin's previous stamp; under 90 % of the minutes = no trade. Caps as `fundingInfo` of the day of the run |
| Trade only | PRED <= - 0.300 % (buys). Positive rates are not traded |
| Reference | the last print at or before T - 10 ms, not older than 60 s |
| Price | reference x (1 - 1.25 x \|PRED\|), rounded down to the coin's step (greatest common step of the day's prints before T, under 2 000 prints the exchange's `tickSize`) |
| Order | post-only, sent T - 10 ms, in the book T - 6 ms; refused if the last price is already under it |
| Fill | only by a print below the price, after it is in the book, up to T + 5 s + 4 ms |
| Exit | market, sent 10 s after the fill; given the lowest print of the 20 ms after it arrives (+ 4 ms) |
| Stop | 2 x \|PRED\| under the entry, our own process, armed 4 ms after the fill: a print at or below it sends the market sale at once (same worst-print rule) |
| Size | min(500 $, 5 $ / stop distance); deposit 500 $ |
| Fees | 0.014 % maker in, 0.035 % taker out. Funding not counted (the position receives) |

Code: `alpha-look fund-sec` (`looks/src/fundsec/`); for the days outside the tick store the tape is read from the public aggTrades day files (same columns: ms, price, quantity). That reader is not written yet, and it must reproduce the open half's fills on the store before the shut sample is read.

## The shut sample
1. The shut half of 1 October - 18 December 2026: blocks 4, 7, 9, 13, 14, 15, 16, 18, 19, 20, 22, 24, 25.
2. Every stamp of 2025 with PRED <= - 0.300 %.

One pooled read, once. **Said plainly:** TK-976 read prints of 2025 after stamps of 50 bps and more (its exits of a position opened before T); no order past the rate was ever filled or read there.

Size of the sample, from paid rates only (awk over the public funding files, no price): negative paid <= - 0.3 %, shut half 800 coin-stamps (open half 762); 2025: **4 765** coin-stamps, 288 coins, 347 days, 2 672 stamp-hours (coins that are listed today only: a lower count). At the open half's fill share (299 fills and 227 stamps on 762): about 2 200 fills on about 1 650 stamps, **model**.

## The word and its bar
**«The order pays»**, on the pooled shut sample, all three:
1. mean % a fill after fees is **+ 0.050 or more**;
2. the 95 % band of that mean, stamps drawn whole (2 000 draws, seed 1), lies above zero;
3. without the best day the sum is still above zero.

Otherwise the word is «does not pay». Either way no vessel is closed; a «does not pay» says this rule, these years.

**Power** (**model**, from the open half's spread: standard error 0.042 % on 227 stamps, so 0.016 % on 1 650, stamps taken as independent): at a true + 0.099 % the bar is passed almost always; at a true + 0.05 % about half the time (bar 1 is the limit, bar 2 would pass in about 9 of 10); at zero about never (bar 1 is 3 standard errors up). Days are not independent, so the real band will be wider. The 2026 shut half alone (about 240 stamps) cannot carry the word.

## Printed beside, chosen by nothing
- 2026 shut half and 2025 apart; by month, hour of the stamp, price step under / over 0.01 %; without the best stamp and coin.
- The same fills without a stop; stop 1 rate; take at 1 rate (share won); k = 1, 1.5, 2.
- Positive rates, the mirrored order.
- The same order at T - 30 and T + 30 min; the coins' ordinary overshoot every 10 s.
- Flight 20 and 50 ms; cancel at T + 0.5 and T + 60 s; count of fills before T and of refused orders.
- $ a month, largest fall, Sharpe by day, positions at one stamp; dollars traded beyond the price.
