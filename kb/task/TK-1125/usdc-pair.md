# TK-1125, H-564: two contracts of one coin, USDC against USDT (blind count)

Written and committed before anything was counted. No $ result, no lot, no exit.

Owner: «в общем мой адвайс такой - искать взлом рынка в другом месте» · «только если пробуешь не упарывайся жестко. сначала мвп собирай» · «проверь еще с ебаным шагом цены монеты» · «поверхностные выводы ложно положителные ложноотрицательные не нужны» · «не забывай проверять себя в спеке на хуйню».

Thesis. See: on Binance futures a coin has two contracts, a deep one in USDT and a thin one in USDC; an order sweeps the thin book while the deep price stands. Do (later, not now): a post-only limit in the USDC contract at a distance from the USDT contract's last price, moved with it; out when the gap has closed. Why: both are the same coin on the same exchange, arbitrage closes the gap at once, no second colocation is needed. If false: the gaps are too few or too small, or the thin contract is only hit when the deep one has just gone the same way.

## The gate (fixed now)

**Go on to a page with $ only if in the 79 days there are at least 200 gaps of 0.5 % and more in which the USDT contract stood and at least 500 $ were printed at 0.5 % or farther, on at least 10 coins, no coin above a quarter of them.** Below: the count is the answer.

Read on: D = 0.5 %, both ways together, «stood» in both columns (8 ms and 100 ms), a standing difference with at least one sample in its 5 minutes, BTC and ETH not counted. Shown beside it, not read by the gate: «stood» by 8 ms alone, BTC and ETH, the carried standing difference.

## Object

- Days 1 October - 18 December 2026 (UTC), 79 days; nothing before or after is read.
- Every USDT-M perpetual quoted in USDC with `underlyingType` COIN that has a public `aggTrades` file in those days, whose coin has a USDT perpetual in the tick store. Stocks, metals, currencies, indices are out (owner's decision В-175). BTC and ETH are counted and shown apart. Every contract and day left out is listed with its cause.
- Prints: `data.binance.vision`, `data/futures/um/daily/aggTrades`; the USDT side from `/data/p42-tk599/tick-store` (built from the same archive; the equality of the two clocks is proved on one coin-day before the count is read). $ = price x quantity, 1 USDC taken as 1 $.

## Definitions

- **U(x)**: the price of the last USDT print with transaction time <= x (ms).
- **Standing difference** at a USDC print in second s: a sample per second that has a USDC print (the last one of that second, its price / U at its time); the median of the samples of seconds s-300 … s-1. No sample: the print has no standing difference; it is counted, and a second pass that carries the last known median is shown beside.
- **Fair**: U x standing difference. `dev` = USDC price / fair - 1.
- **Gap** (per D = 0.3, 0.5, 1, 2 % and per way): down (`dev` <= -D, the thin contract is below) or up (`dev` >= +D). It opens at a print at D or farther when the last such print of that way was at least 10 s earlier (quiet). Its standing difference is frozen at the open. It ends at the first of: a USDC print back within D/3 (down: `dev` > -D/3); the last USDC print back within D/3 of the moving fair for 1 s; 60 s without a print at D or farther. A print at D or farther after the end and before 10 s of quiet belongs to no gap; such prints and their $ are counted.
- **$ of a gap**: the $ of its prints at D or farther while it is open. **One taker order**: all of them carry one transaction ms and one taker side.
- **Who moved**, at the gap's first print (time t): move8 = |U(t)/U(t-8 ms) - 1|, move100 = |U(t)/U(t-100 ms) - 1|. **Stood** = move8 < D/4 and move100 < D/4 (both columns shown). Check beside it: the USDT high-low inside the 100 ms reached D/4 although the two ends did not.
- **The other kind** (the deep one went first): the move's moment = the first USDT print in (t-100, t] at least D/4 from U(t-100) (else in (t-8, t] from U(t-8)); $ of the gap's prints more than 4 / 8 / 20 ms after it.
- **Way back**: the first moment within 60 s of t when a USDC print, or a USDT print moving the fair to the last USDC print, puts the USDC price back within D/3; else «never». **Who came to whom** (price only): the fair's way towards the thin price against the thin price's way towards the fair from t to that moment; «USDT came» when the first is the larger.
- **Price step**: the contract's `tickSize` / the gap's first price; fine < 0.01 %, else coarse.
- **USDT stick**: the USDT high / low - 1 >= 5 % inside the 1 000 ms that end at t (ours).
- **First days**: the gap falls in the first 7 days after the USDC contract's listing.

## Attack, after the count

One odd print (one row, or under 500 $); a stale standing difference after a USDC rate move (the USDCUSDT rate on the day of the largest cluster); liquidation prints of the USDC contract; first days after a listing; one night (the top day and hour); one coin. Fees of the USDC contracts for an ordinary account stand beside the gate as a share of D.
