# TK-1125 / H-564: against the thin twin, the page before any $

Owner: «в общем мой адвайс такой - искать взлом рынка в другом месте» · «либо где огромный винрейт типа 90%+» · «таймер мне совсем не нравится» · «если 5 стоп, тогда должна быть минимум 5 прибыль, а желатеьно соотношение 1к1.5 или 1к2 или даже 1к3» (В-368) · «500 одна лимитка» · «только если пробуешь не упарывайся жестко. сначала мвп собирай».

**Row.** Vessel «wins», a trade of its own, beside the stick strategy. **Thesis.** See: a coin has two contracts on Binance futures, a deep one in USDT and a thin one in USDC; a market order sweeps the thin book while the deep price stands. Do: hold a post-only limit in the USDC contract at a distance D from the deep price on both sides, moved with it; leave when the thin price is back. Why: it is the same coin on the same exchange, others close the gap within milliseconds, and he who rests at the edge is paid for the hole in the book. **If it is false,** the order is filled mostly when the deep price has just gone the same way, and those fills cost what the others bring.

**Seen before this page (blind of $):** `usdc-pair.md`, all days. At D 0.5 %: 2 278 gaps with the deep contract standing, 978 of them with 500 $ and more printed at 0.5 % or farther, 38 coins; without the last two days of PNUTUSDC 1 142 / 734, back inside a third of D in 5 ms at the middle, never within 60 s in 0.7 of 100, the deep price came to the thin one in 15 of 100. 2 711 gaps more in which the deep one went first. **The count's gate was not met as written:** PNUTUSDC held 25.8 % against a quarter. Its last two days are out here by a rule that is not ours: on 15 December at 11:15 UTC the exchange forbade new positions in it (`docs/research/reviews/tk1127-critic-2026-12-25-notice-trade.md` § 2). With them out the gate is met (WLFIUSDC 20.3 %). The critic judges whether that is allowed. **Not seen:** any $, any fill of a resting order, any book of a USDC contract, the way of the price after a fill.

## Object
The 38 crypto contracts in USDC of the count (BTC and ETH a row of their own), 1 October - 18 December 2026. Out: a contract from the minute new positions are forbidden; the first 7 days of a listing; a minute in which the deep contract has not printed for over 1 s (no order rests then). The $ are read on the **open half** of the mark study's cut (blocks 1, 2, 3, 5, 6, 8, 10, 11, 12, 17, 21, 23, 26, 27); the other half stays shut for one reading of the rule as it stands after a yes.

## The rule
- **Fair price** F = last print of the USDT contract x the standing ratio of the two (median of the last 5 minutes, known before).
- **Orders:** post-only, buy at F x (1 - D), sell at F x (1 + D), **D = 0.5 %**. An order is moved when F has gone D / 5 from where it was set. A print of the deep contract acts on the order at the exchange **8 ms later** (4 ms of news, 4 ms of flight); till then the old order stands and is filled.
- **Fill:** only by a print of the USDC contract strictly beyond the price of the order that stood at that ms. Size: 500 $, at most what printed beyond our price in that sweep. One lot a coin; at most 500 $ in open lots on the one deposit, the rest is counted as not taken.
- **Way out, no clock:** (a) the thin price is back within D / 3 of F: market, by the first book of the USDC contract 8 ms after that print; (b) F has gone D against the lot since the fill: the same way. Loss planned = gain planned.
- **Costs:** maker and taker fee of the USDC contracts for an ordinary account (the count's note, § costs), the book walked by levels, funding if the lot stands over the stamp.

## Counted before $ (each may stop the page)
1. Fills of the open half by kind, known at the fill: F stood in the last 8 / 100 ms; F had gone against us; how many fall into one second across coins.
2. **Orders a second.** The exchange takes 300 orders in 10 s and 1 200 a minute from one account: how many moves the rule makes with 38 coins, at the 50th, 99th and busiest minute. Over the limit: the page is read with the widest step of moving that fits, fixed on this count alone.
3. **Margin of resting orders.** 38 coins x 500 $ rest at once on a deposit of 500 $: which leverage it needs, by the brackets of today; if over 20x, the largest set of coins that fits, chosen by the turnover of the day before.
4. What can be seen: the spread of $ a lot of the same order at a random minute; the difference seen at 80 of 100. No reading if it is over half of D x 500 $.
5. Books: share of fills with a USDC book in the 1 s before the exit.

## The word
**«The twin pays»** = on the open half $ a lot after all costs stands above 0 with its band (3-day blocks and coin-days, the wider, 4 000 draws, seed 1), and without its best coin, and without its best day. One word, D = 0.5 %, 8 ms. Then, and only then, the shut half once, the same rule.

## Rows without a word
D 0.3 and 1 %; 4 and 20 ms in place of 8, 100 ms; out by a post-only limit at F in place of the market order; the lot closed at once by the opposite order in the USDT contract and both opened at the return; F stood / F went; fine price step (under 0.01 %) and coarse; down / up; month; BTC and ETH; every coin; in the second of a USDT stick of 5 % and outside; the owner's set: $, % of the deposit, with reinvestment, fall, Sharpe, lots, won, plus over minus, worst lot, МПП, МПУ; beside live: hours in which both hold a lot.

## Traps named beforehand
- **The queue is not the trap, the others are.** A print beyond our price proves the fill, but a resting maker sees the same hole: if ten of us rest at 0.5 %, the sweep stops earlier. Our 500 $ are taken off what printed beyond, theirs are in the tape already.
- **A sweep we stop does not run on:** the return we measure is that of a deeper hole than ours would be.
- **The gap may be right:** the thin contract heard something first (15 of 100), or the USDC rate moved; F's ratio is 5 minutes old then.
- **One night, one coin:** WLFIUSDC has 123 of its 149 in November, DATAIPUSDC 50 of 65 in December.
- **The deep price itself jumps:** in the second of a stick the order is 8 ms late; that is where the losses must sit.
- Eight ms and 38 coins are a machine beside the exchange that we do not have; nothing here says that it can be had.
- Chosen on seen counts: D 0.5 is the count's own gate, not the best of the four.

Drop basis: the exchange's ban, the listing week, the silent deep contract; each is counted with its cause. Tries: 1 word, about 25 rows. Critic: to come.
