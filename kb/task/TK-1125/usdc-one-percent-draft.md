# TK-1125 / H-564: against the thin twin at 1 %, the page before the $

**Draft, not registered; no $ of a lot has been opened.** It follows the page stopped at 0.5 % (`usdc-pair-trade-draft.md`, the critic's record of 25.12) and the count of the pierced order (`usdc-pair.md`, link 2). D is 1 % because the count of fills left only that distance alive, not because of any $.

Owner: «в общем мой адвайс такой - искать взлом рынка в другом месте» · «либо где огромный винрейт типа 90%+» · «таймер мне совсем не нравится» · «если 5 стоп, тогда должна быть минимум 5 прибыль, а желатеьно соотношение 1к1.5 или 1к2 или даже 1к3» (`В-368`) · «500 одна лимитка» · «только если пробуешь не упарывайся жестко. сначала мвп собирай».

**Row.** Vessel «wins», a trade of its own beside the stick strategy. **Thesis.** See: a coin has two contracts on Binance futures, a deep one in USDT and a thin one in USDC; now and then a market order sweeps the thin book by 1 % while the deep price stands. Do: rest a post-only limit in the thin contract 1 % from the deep price, moved with it, and leave as soon as the thin book is whole again. Why: it is one coin on one exchange, others refill the hole within milliseconds, and he who rests at its edge is paid. **If it is false,** the hole is refilled at prices that leave nothing after the way out: the side we sell into is the very side that was swept.

**Seen before (blind of $).** Open half, 40 days, 38 contracts, 4 ms: 232 fills; of 500 $ and more 114 with the deep price not gone half of D and 25 with it gone; our price 0.96 % from the fair where the deep price stood. The late order is hit in 5 of 208 (blanks counted as hits: 20). The side we leave to stands 0.12 / 0.32 / 0.41 % short of the fair 4 / 20 / 100 ms after the good fills at the middle, 1.2 - 1.5 % in the worst tenth. **Not seen:** any $ of a lot; the shut half.

## Object
The 38 crypto contracts in USDC of the count (BTC and ETH a row), 1 October - 18 December 2026, the **open half** of the mark study's cut (blocks 1, 2, 3, 5, 6, 8, 10, 11, 12, 17, 21, 23, 26, 27). The shut half waits for one reading of the same rule after a yes. Out: a contract from the minute the exchange forbade new positions; the first 7 days of a listing.

## The rule
- **Fair price** F = last print of the USDT contract x the standing ratio of the two (median of the last 5 minutes).
- **Orders:** post-only, buy at F x 0.99 and sell at F x 1.01, moved when F has gone 0.2 % from where they were set; a print of the deep contract acts at the exchange 4 ms later, news and flight together (`В-372`).
- **Fill:** a print of the USDC contract strictly beyond the price of the order that stood at that ms; 500 $, at most what was printed beyond our price in that sweep. **The late order that is hit in the book** (the 5, and the 15 blanks as if hit) is a lot too: filled at our price for 500 $ or the $ that stood there.
- **Way out, no clock, by market.** Take: the best quote of the side we leave to is within 0.33 % of F, or gives our price + 1 %, whichever comes first, and lies on the gaining side of our price + the fee. Stop: F has gone past our price by the distance the take had at the fill. A fill with F already nearer than 0.5 % to our price is closed at once.
- **Only a book stamped after the sweep may say «whole again».** The vendor's states come 38 ms apart at the middle: the last state before the sweep still shows the quotes that were eaten. The decision is taken on the first state after the sweep that meets the take, the order is at the exchange 4 ms later and is filled by the state standing THEN or the next one, the worse of the two, walked by levels for our size.
- **Costs:** taker 0.04 % of the USDC contract, maker 0; funding if held over the stamp.

## Counted before the $ (each may stop the page)
1. The 232 fills and the 20 late ones reproduced, each with a book after the sweep: how many, how old it is.
2. The difference that can be seen at 80 of 100, from the spread of $ a lot of the same exits at a random minute. No word if it is over 2.50 $ a lot (half of D on 500 $).

## The word
**«The twin pays at 1 %»** = on the open half $ a lot after all costs above 0 with its band (3-day blocks and coin-days, the wider, 4 000 draws, seed 1), and above 0 without its best coin and without its best day. One word. Then, and only then, the shut half once, the same rule.

## Rows without a word (ten)
8 ms in place of 4; the way out by a post-only limit at F x (1 - 0.33 %) for a buy, filled by prints strictly beyond it (the stop stays by market); the lot closed 4 ms after the fill whatever the book; the deep contract sold against it at the fill and both closed at the return; all 26 orders that stood first on their side counted as hit; deep price stood / gone; fine price step (under 0.01 %) and coarse; buys / sells; month; **what one account can do:** the 20 contracts of the largest turnover of the day before, one move a coin in 4 ms, all orders down over 300 in 10 s, at the first fill every other order down.
For the headline and the last row the owner's set: $, % of the deposit, with reinvestment, furthest fall, Sharpe, lots, won, plus over minus, worst lot, МПП, МПУ.

## Traps named beforehand
- **The swept side is the side we leave to.** A quote read from a book older than the sweep makes this trade a gold mine; it is the first thing to check in any good number.
- **The return by prints is not a return for us:** the count's «back in 5 ms» may be a buyer's print at the ask while the bids are still empty.
- **The tape is without us:** in 134 of 505 good fills at 0.5 % we alone would have ended the sweep; ten others may rest where we do.
- **The place is small:** in the last row about 51 fills in 40 days are left (critic's count), the plan there 80 $ before the way out is paid (model). A yes would be a side income of a robot that already stands beside the exchange, not a strategy to replace the live one.
- **One night, one coin:** fills are worth 62 coin-days and 7 blocks, not 232.

Drop basis: the exchange's ban, the listing week; each counted with its cause. Tries: 1 word, 10 rows. The gate of the first count stays missed as fixed (PNUTUSDC 25.8 % against 25 %); the page goes on by decision, as the stopped one said. Critic: not read yet.
