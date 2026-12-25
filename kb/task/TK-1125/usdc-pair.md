# TK-1125, H-564: two contracts of one coin, USDC against USDT (blind count)

**The end (25.12): put away, as real and too small; nothing runs after this. The page: `usdc-one-percent-draft.md`.**

Written and committed before anything was counted. No $ result, no lot, no exit.

Owner: «в общем мой адвайс такой - искать взлом рынка в другом месте» · «только если пробуешь не упарывайся жестко. сначала мвп собирай» · «проверь еще с ебаным шагом цены монеты» · «поверхностные выводы ложно положителные ложноотрицательные не нужны» · «не забывай проверять себя в спеке на хуйню».

Thesis. See: on Binance futures a coin has two contracts, a deep one in USDT and a thin one in USDC; an order sweeps the thin book while the deep price stands. Do (later, not now): a post-only limit in the USDC contract at a distance from the USDT contract's last price, moved with it; out when the gap has closed. Why: both are the same coin on the same exchange, arbitrage closes the gap at once, no second colocation is needed. If false: the gaps are too few or too small, or the thin contract is only hit when the deep one has just gone the same way.

## The gate (fixed now)

**Go on to a page with $ only if in the 79 days there are at least 200 gaps of 0.5 % and more in which the USDT contract stood and at least 500 $ were printed at 0.5 % or farther, on at least 10 coins, no coin above a quarter of them.** Below: the count is the answer.

Read on: D = 0.5 %, both ways together, «stood» in both columns (8 ms and 100 ms), a standing difference with at least one sample in its 5 minutes, BTC and ETH not counted. Shown beside it, not read by the gate: «stood» by 8 ms alone, BTC and ETH, the carried standing difference.

## Object

- Days 1 October - 18 December 2026 (UTC), 79 days; nothing before or after is read.
- Every USDT-M perpetual quoted in USDC with `underlyingType` COIN that has a public `aggTrades` file in those days, whose coin has a USDT perpetual in the tick store. Stocks, metals, currencies, indices are out (owner's decision В-175). BTC and ETH are counted and shown apart. Every contract and day left out is listed with its cause.
- The public archive lacks 27 October 00:02:46 - 00:30:06 UTC in all 38 contracts of that day; no gap lies there. The other coin-days equal the exchange's daily candles but for the prints of midnight and PNUTUSDC's settlement (verifier).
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

## The count (measured, 25 December; code `looks/src/usdcpair/`)

Tables: `kb/task/TK-1125/usdc-pair/` (`report.md`, `by_coin.tsv`, `clock.md`, `contracts.tsv`); every gap and coin-day: srv `/data/tk1125/usdc-pair/` (`gaps.tsv`, `coin_days.tsv`). 40 contracts, 3 066 coin-days, 241 million USDC rows, 486 billion $; tapes 3.3 GB in `/dev/shm/tk1125-usdc`; the count 138 s on 5 threads.

**The gate as fixed: not met.** 978 gaps (>= 200) on 38 coins (>= 10), but PNUTUSDC holds 252 = 25.8 %, over a quarter. The gate is read as written; it is not moved here.

| reading | gaps | coins | top coin | gate |
|---|---|---|---|---|
| as fixed | 978 | 38 | PNUTUSDC 25.8 % | not met |
| without PNUTUSDC on 15 and 16 December (delisted) | 734 | 38 | WLFIUSDC 20.3 % | would be met |
| also without WLFIUSDC on 28 November and the 2 minutes of the rate spike (arithmetic on `gaps.tsv`) | 604 | 38 | DATAIPUSDC 10.6 % | would be met |
| fine price step alone (< 0.01 %) | 257 | 17 | WLFIUSDC 52.5 % | not met |
| coarse price step alone | 721 | 32 | PNUTUSDC 35.0 % | not met |

**PNUT.** Binance announced the delisting on 15 December, the perpetuals stopped on 16 December 11:30 UTC. 244 of its 252 gate gaps are on those two days, and 1 136 of all 2 278 «stood» gaps of 0.5 %. Without them the «stood» gap of 0.5 % is back within D/3 in a median 5 ms and never (60 s) in 0.7 of 100, against 863 ms and 7.0 with them.

## The attack

- **One odd print:** 122 of the 978 gaps are one aggTrades row; without them 856, still not met (PNUT 27.3 %).
- **One night:** WLFIUSDC, 28 November, 100 gate gaps: WLFI fell from 0.035 to 0.016 between 04:00 and 06:00 UTC. A real crash, one night, one coin.
- **The rate:** the top hour (4 December 23:00, 46 gaps on 23 coins) holds a USDCUSDT spike: spot 1.00135 -> 1.02125 inside the minute 23:09; 30 gate gaps in 23:09-23:10. That is the rate, not the thin book. The top day (16 December) is PNUT; USDCUSDT moved 9 bps that day.
- **Stale deep price:** at 162 of the 978 the USDT contract had not printed for over 1 s; without them 816, PNUT 19.1 %, would be met.
- **Liquidation prints:** not checked. The archive has no `liquidationSnapshot` for BTCUSDC and `aggTrades` carries no mark.
- **First days of a listing:** 9 of 978. **A 5 % USDT stick in the same second:** 0 of the «stood» gaps.
- **Standing difference** at the gate's gaps: |sd - 1| median 16 bps, worst tenth 136, max 2 475 (PNUT).
- **No standing difference:** 2 833 prints of 241 million; carried, the gate has 979.
- **After a gap's end, before 10 s of quiet** (in no gap, the brief's rule): 25 246 rows and 43.9 million $ at 0.5 %.
- **The clocks:** SOLUSDT 10 October, 185 043 rows of the tick store equal the public `aggTrades` in transaction ms and price, all of them. SOLUSDC's answers to 76 USDT jumps peak at 0-4 ms after (31 prints a ms) against 0.23 a ms at 11-50 ms before (the 12 a ms at 1-10 ms before: a jump is stamped when its 10 ms reach 3 bps). No offset over about 10 ms is seen; the plain distance-by-lag table is flat and tells nothing.
- **Hand check:** two gaps (BIOUSDC 29 October, TRUMPUSDC 1 December) recounted from the raw public rows with awk: the same standing difference, U, rows and $.

## Fees (beside the gate)

USDC-margined perpetuals, ordinary account: maker 0.0000 %, taker 0.0400 % (0.036 % paid in BNB). Secondary sources only ([Coinperps](https://www.coinperps.com/learn/best-usdc-margined-perpetual-exchanges), [KK Investing](https://kkinvesting.io/en/posts/binance-futures-trading-tutorial/), [Cipher](https://cipher-intelligence.io/blog/dex-vs-cex-trading-fees-comparison/), the last calls it a promotion); Binance's own fee page was not read. A post-only entry and a taker exit cost 0.04 % = 13 / 8 / 4 / 2 % of D = 0.3 / 0.5 / 1 / 2 %.

## Drop basis

| condition | whose | what it removes, with and without |
|---|---|---|
| «stood» (under D/4 in 8 ms and in 100 ms) | the brief | gate table, «without the stood condition» 2 606 |
| 500 $ at D or farther | the brief | «without the 500 $» 2 278 |
| 10 s of quiet | the brief | rows and $ in no gap, above |
| a sample in the 5 minutes | the brief | «carried» 979 |
| BTC, ETH apart | the brief | «with BTC and ETH» 996 |
| stocks, metals, currencies | В-175 | 13 contracts, not downloaded |
| every «without ...» row of the report | ours | labels only; nothing is dropped from the answer |

## What to try next

- **What shows:** a thin USDC print 0.5 % and more away while the USDT price stands happens on most coins and on 74 of 79 days, and usually the USDC price is the one that comes back (USDT came in about 15 of 100 without PNUT). Why: a taker walks a thin book; arbitrage refills it in milliseconds.
- **The question a $ page must answer first:** of the gaps, those where a resting order moved with the USDT price would be filled and then closes (the back-within-100 ms kind, 495 of the 604) against those where the fill is the start of the move.
- Delisting days, rate spikes (watch USDCUSDT) and crash nights are to be counted apart from the ordinary day.
- Coarse-step coins hold most of the gaps but small $ (median of «stood» 202 $ against 2 148 $ on fine step): the step is to be a column of any $ page.

## The pierced order (link 2): blind, before the word

The critic's next step (`usdc-pair-trade-draft.md`, first lines). Code: `looks/src/usdcpair/{pierce,episodes,books,word,wordtables}.rs`, `alpha-look usdcpair --pierce blind|word`. Blind counts: `usdc-pair/pierce_blind.md`; every episode: `usdc-pair/pierce_episodes.tsv`.

Owner: «поверхностные выводы ложно положителные ложноотрицательные не нужны» · «только если пробуешь не упарывайся жестко. сначала мвп собирай».

Fixed before any quote is compared with our price:

- The critic's order machine as it is: D 1 % (and 0.5 %), moved at D / 5, 4 ms, one lot a coin, the open half (blocks 1, 2, 3, 5, 6, 8, 10, 11, 12, 17, 21, 23, 26, 27), no listing week, PNUTUSDC out from 15 December 11:15 UTC. His counts come back exactly: D 1 %: 269 / 61 / **208**, 232 fills, 114 good and 25 gone; D 0.5 %: 1 604 / 583 / **1 021**, 1 970 fills.
- **Window:** from the first USDT ms at which the fair stands beyond our price, 4 ms. The state of the book standing then, and every state stamped inside the window.
- **Hit:** the best opposite quote at our price or through it. **No book:** no book message in the 1 s before; such an episode is not a hit and stays in the 208.
- **The word:** «the stale order is hit» = hit in more than half of the 208; share with its band over coin-days (4 000 draws, seed 1). D 0.5 %: 300 of the 1 021 drawn with seed 1.
- **Books:** the vendor's hour files (`CRYPTOHFTDATA_API_KEY`), 360 coin-hour files of 35 contracts, none absent, 1.1 GB in `/dev/shm/tk1125-usdc-books`. Between two messages: median 38 ms, 10th percentile 15, 1st 3 (not a 100 ms batch); no chain break. Age of the book at the pass: median 26 ms, 90th 129. No book in the 1 s before: 15 of 208 and 14 of 300.

## The pierced order: the word (measured; `usdc-pair/pierce_word.md`)

**The stale order is not hit.** D 1 %, 4 ms: the best opposite quote stood at our price or through it in **5 of 208** episodes, 2.4 % (band 0.5 … 4.5 over coin-days); 2.6 % of the 193 with a book; with all 15 no-book episodes counted as hits 9.6 %. By the critic's rule a $ page for D 1 % may be written.

| D % | episodes | no book | hit in 4 ms | 8 ms | 20 ms | 100 ms |
|---|---|---|---|---|---|---|
| 1 | 208 | 15 | 2.4 % | 2.4 % | 4.3 % | 14.9 % |
| 0.5 (300 of 1 021, seed 1) | 300 | 14 | 7.0 % (3.6 … 10.4) | 8.3 % | 12.7 % | 30.3 % |

- All 5 were in the book standing at the pass, and in all 5 our order was set (0 - 5 ms before) after that book (14 - 129 ms old): a post-only order would have been refused. The 4 ms are mostly a blank: 20 of 208 have a state inside them, 173 have none, 15 have no book. By the first state after the pass (17 ms at the middle) the quote stood at our price in 17 of 208 (8.2 %, band 3.9 … 13.2; verifier). $ at our price or better on a hit: median 92 thousand.
- **The book of the same hours** (a look a second): spread median 4.3 bps, worst tenth 13.5; $ within 0.1 % of the best a side 5 213 (worst tenth 920), within 0.3 % 28 135 (6 589); the best quote has stood 776 ms at the middle.
- **After the 114 good fills** (bps from the fair at the fill, our way positive; the side we leave to). The state used is stamped after the sweep in 16 / 24 / 69 / 110 of 114 at 4 / 8 / 20 / 100 ms: the first two columns are the book before it. The first state after the sweep (111 fills, 17 ms at the middle): - 49.7 (band - 69 … - 39), worst tenth - 157, at our own price or beyond it in 41 of 111; at 100 ms - 41.2, in 30 of 110. $ within 0.3 % at 100 ms: 5 044. In the table made again (states older than 1 s out, 111 of 114) that $ is 4 841, and 5 004 at the first state after. Book states, no result of a lot.

### Attack

- **What the quote test cannot see:** a faster taker who would sell into our bid because it is there. Our price would have been first on its side in 26 of 193 (a taker of that side printed within 4 ms in 3, within 100 ms in 9); no print at our very price. At D 0.5 %: 41 of 286, 11 and 20. The ceiling, up to the first state after the pass: 70 of 208 (33.7 %, band 26 … 41) with the quote at our price, our price first on its side, takers who could have eaten every better quote, and no book; 87 (41.8 %, band 33 … 49) if better quotes of under 500 $ are taken as none. Under half in every reading. On the 25 bad fills that did happen the same test finds 2 within 4 ms and 10 by the first state, so about 42 of 208 is the estimate (model; verifier).
- **The vendor's book is coarser than the tape:** messages 38 ms apart at the middle, so a quote that comes and goes between two of them is not in it. This is the weakest point of a 4 ms claim; the standing book, which decided all 5 hits, is 26 ms old at the middle. The next message comes within 4 ms of a print in 27 of 100, within 38 in 96: bundles, so silence is a blank. 35 of 360 files hold a second snapshot (80 restarts).
- **Its clock:** the first print of a taker's millisecond meets the best quote of the book at T - 1 most often at lag 0 (64 %; 62 % at -4 ms, 57 % at +4 ms, 30 % at +20 ms): no lag over a few ms. At lag 0, 14 % print inside the spread and 22 % past the best: what happened between two messages.
- **Crossed book:** 0 of 6.5 million states. No chain break, no hour absent.
- **Not checked:** the queue our order would have had at a price the quote only reached; books of the other 721 episodes at D 0.5 %; the shut half.

The page is put away (critic: real and too small, `usdc-one-percent-draft.md`); the line below holds for the day it is opened again.

**What to try next:** The $ page for D 1 % with: an order refused when the last known book stands through its price (5 of the 208, 24 of the 232 fills, 8 of the 114 good ones); the pierced orders in two rows, 42 and 87 of 208 hit (by the critic's 350 $ for all 208 about 71 $ and 146 $ of the plan's 317 $, model); the way out from the first book stamped after the fill and our delay, so from - 50 and not from - 12.
