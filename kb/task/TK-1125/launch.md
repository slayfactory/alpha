# TK-1125: what a live robot of version 4 needs (28.12, brought to 29.12.2026; no order sent by this page)

Owner: «ну давай ещзе поищешь взлом для сокращения риска и наверно все будем думать над запуском в прод» · «ну давай сдеаем задержку 3 мс, что в целом тоже более менее реально» · «Да под реальнуб задержку» · «меня интересует всегда просадка и риск ревард» · «зачем тебе 50 нужны были? рассчет на то что после тестов я встану в колокацию. и 4мс даже длинная задержка для колокации»

**In five lines.**
1. The variant to launch: version 4 with a third at +2.5 % and the brake, 1x. At a 6 ms road, 500 $: fall 7.8 % / risk-reward 1.86 / 3 469 $ (February - July) | 8.0 % / 2.01 / 848 $ (1 October - 18 December); seen days, backtest. In 30 days: 322 $ in October - December, the poorer and later range, 575 $ in February - July. The unseen August - September at 4 ms, no brake: +1 340 $. **Fall to plan with: 107 $ (21 %)**, not 7.8 %: one lot on a still coin can lose 57 - 64 $ at once.
2. **At a fall over 8.6 % the orders go to 20 $ and the count goes on.** The brake's sum is kept on paper as if its quarter had been sent; back to the quarter when that fall is under 7 %; after 100 such small lots in all, off. A sound robot meets it in 7 | 5 % of half-years and loses about nothing by it; a robot with no edge costs 45 - 60 $ one time in twenty. The won share is a message, not a switch: as a switch it stops a sound robot in 66 % of half-years like October - December and saves no $ that the fall does not.
3. A robot that gets half of the fast fills still earns (1 448 | 766 $ in 180 days against 3 439 | 1 955): it is repaired, not switched off. It is seen by the live count, 30 promised fast won lots, not by won %. The count is step (b), at 20 $ an order and up to 100 $ on a sub-account, and it goes on at every later size (§5 (b)).
4. The exchange's ratio bans are not reached: at most 15 orders of one symbol in 10 minutes against 156 and more: N = 16 entries + 4 takes at most (§3). The nearer limit is 300 new orders in 10 s, 129 at most so far. Both belong to the account: the robot has a sub-account of its own.
5. Missing altogether: sending and cancelling orders, the account's own stream, the state after a restart, the position check, a live book (§2). First step, no key: a robot core fed from the stored tape and compared with the engine send by send (§5 (a)).

## The road this page stands on: 6 ms

**6 ms = the news (3.7 | 3.3 ms at the middle) + 3 ms for the order, read by $** (critic of the road, §2, `docs/research/reviews/tk1125-critic-2026-12-29-road-of-the-order.md` on `t3/tk1125-road-critic`). `В-396` (on `t3/tk1125-delay-tail`) reads the same words as 7 ms of the whole road; by $ the news' own spread makes it a 6 ms cell. 7 ms, a model mix of the 6 and 8 ms lots, one toss: 8.5 / 1.79 / 2 915 | 7.1 / 1.93 / 768.

Version 4 with a third, **with the brake**, 1x, 500 $; largest fall % / risk-reward / $ (bad case %: one in twenty redraws is worse); February - July | 1 October - 18 December 2026, seen days:

| road | February - July | October - December |
|---|---|---|
| 4 ms, the fast case | 7.1 / 1.98 / 4 366 (7.4) | 7.1 / 2.15 / 1 372 (7.5) |
| **6 ms, the road** | **7.8 / 1.86 / 3 469 (8.5)** | **8.0 / 2.01 / 848 (8.4)** |
| 8 ms, the hard case | 9.7 / 1.74 / 2 369 (10.2) | 6.2 / 1.84 / 699 (7.7) |
| 6 ms without the brake | 12.4 / 1.83 / 3 789 | 11.4 / 1.98 / 1 011 |

| measured on 29.12 | ms at the middle / 9 of 10 / 99 of 100 |
|---|---|
| order: send to the answer heard, AWS Tokyo, 60 post-only of ~6 $ (`delay-tail.md` on `t3/tk1125-delay-tail`) | 1.32 / 1.51 / 6.0; one way about 0.6 |
| news: raw `@trade`, exchange time to heard, the same minute, six coins | 2.4 / 6.9 / 13.1 |

**Not measured:** the order in a rush; an order at the touch; the robot's own work between the print and the send; the news of our own fill. The timed order that would answer the first: [timed-order.md](timed-order.md).

Version 4 = `spec-v9.md`. `$` = one 500 $ deposit, February - July | 1 October - 18 December 2026 (seen days), backtest. Code is under [src/wickentry](../../../src/wickentry) (**not** `breakout::tick`, which `docs/ARCHITECTURE.md` calls the only strategy) and [looks/src](../../../looks/src). `docs/ARCHITECTURE.md` does not describe it.

## 1. What the robot does

Coins: every USDT-M coin contract at once except `LYNUSDT` (`В-356`: «лин не может быть в выборке. это неторгуемо») (still coins are any contract off the list; 576 | 529 coin contracts lived in the two ranges, `docs/research/reviews/tk1125-critic-2026-12-27-true-to-life.md:143`). List coins were 64 live ones on 26.12 (`tokyo-probe.md:59` on `t3/tk1125-brake`). Orders resting at once, at most: 8 | 16 over every contract, 7 | 11 on version 4's own coins (§3). The bar grid: the $ are the mean of four starts of the 0.25-s bar (125, 187, 0, 62 ms past the quarter second, spec 0.4); the robot is given one.

| step | reads | sends / cancels | must be known before the send | spec |
|---|---|---|---|---|
| 0 day start | all prints of D-1 | - | price step per coin (80 % rule) → the list (step / price < 0.0001) | 1.1 - 1.3 |
| 1 every print | trades: raw `@trade` on `/public`, several connections, the first heard wins (below) | - | 1 040 s of 0.25-s bars per coin (both MACDs); the print 1 s back; 60 s quiet per coin and side. After a start, 1 040 s of prints and 240 closed minutes a coin come from the exchange's history, or the coin waits 17 minutes (still coins 4 hours) | 2, 11.1 |
| 2 blow ≥ 5 % | trades, 240 closed minutes | - | still coin or not (long, range < 10 %) | 1.6, 2.2 |
| 3 bounce ≥ 2 %, the whole ms | trades | **GTX limit**, 0.05 % short of the extreme | extreme; size = min(500, 5 / (s + 0.00049)); list coins × min(1, book $ from extreme to stop / 35 425 long, 50 067 short); deposit free; ≤ 10 open a side, one a price (the backtest judges both at the **fill**, not before the send: 7.2, 13.1). No book, or a stop over 10 % from the best price: **full size**, so a lost depth feed sends full orders; what the robot does then: not decided | 4, 5.2, 8.1, 8.3, 7.2, 13.1 |
| 4 refused (-5022) | answer to the send | **a new order** at the latest extreme: at once if a bounce was seen since it, else at the next ms that shows one; only while the order's life lasts | latest extreme | 6.3 - 6.5 |
| 5 not filled | trades | **cancel**: 1 s after arrival (list coins) or at the MACD 6/52/21 turn | arrival time | 12 |
| 6 fill (also partial) | own account stream | **reduce limit**, a third at +2.5 % (list coins) | fill price, filled quantity | 10 |
| 7 stop crossed | trades | limit at the stop, 100 ms → **cancel** → market; cancel the take | stop = fill × (1 ∓ s); robot-side, nothing rests at the exchange. **Armed by the print that fills us** (below), not by the exchange's fill message | 9 |
| 8 colour turns | 0.25-s bar ends **by the clock** | market for the rest; cancel the take | MACD 12/104/42: first the histogram must cross into our favour after the fill, then its first weaker bar | 11 |
| 9 closed | account stream | - | deposit freed; result for the brake | 13 |

**Three additions of 29.12.**
1. **Hear `@trade` on `/public`, not `@aggTrade` on `/market`:** the latter comes 130 - 150 ms late, `@trade` 3.8 ms at the middle (outside, not ours: nautilus_trader [issue 5629](https://github.com/nautechsystems/nautilus_trader/issues/5629), 9 - 10.11.2026, Google Tokyo).
2. **Arm the stop by the print that fills us** (a print past our price after the order's answer), and set it right from the fill message when that comes. The engine lets a stop's print count one road after the fill and sells one road later; in life the fill's print is itself the news. Re-read on the stored walks (model, critic §8), 8 ms with the brake: **2 369 → 2 654 $ (+285) | 699 → 831 $ (+132)**, risk / reward 1.74 → 1.79 | 1.84 → 1.93, bad case 10.2 → 9.6 | 7.7 → 7.6 %; 7 ms, October - December: 768 → 862 $. Not counted at 6 ms. In no $ of the tables here.
3. **Several connections racing for the news,** each print taken from the one that brings it first (by trade id). It aims at the tail (2.4 ms at the middle, 13.1 at 99 of 100, one line). The gain: **not counted**, the 29.12 reading heard one line.

## 2. What exists, what does not

| part | code | verdict |
|---|---|---|
| price step | `blowlist.rs:198` | once a day over D-1 (it takes a whole day's prints; on a coin's first day the backtest uses that same day, a look at later data, spec: «a few lots»): a coin with no D-1 is not traded, or gets a rule |
| MACD state, bar clock, quiet time, blow test, order price, lot size, stop test | `macd.rs:310-379`, `blow.rs:398-410`, `blow.rs:736`, `riskexit.rs:247`, `walk.rs:166` | take as is (one value at a time), but `f64`: `mod.rs` calls it a research pass, the hot-path rule bans `f64` for price and size |
| brake (half / quarter) | `looks/sitecount/src/brake.rs`, 220 lines, in master | take as is |
| entry, resend, order life | `blow.rs:1072-1345` (`flight_fill`), `Life` at `blow.rs:330`, `whole_ms` `blow.rs:957` | **rewrite**: walks a slice of a stored file (not look-ahead, see under the table) |
| lots, caps, exits | `engine.rs` 2 961 lines, `macd.rs` 2 031, `walk.rs` 790 | **rewrite** as a per-event state machine |
| 1 s of life, still coin, take, size by book, stop limit, deposit | `looks/src/assembly/{rows,read}.rs` 1 568, `longline/still.rs` 916, `riskset/{books,money,walk}.rs` 1 072 | **rewrite**: a second pass over finished lots, minute-bar and book files |
| websocket transport, kept-alive request line | `src/collector/{net,reactor,session,shard,binance}.rs` 3 670 lines, `probe/lines.rs` 476 (Linux) | reuse the transport |
| live trades | `src/collector/binance.rs:3` takes `aggTrade` | **wrong stream** (take raw `@trade` on `/public`, §1): documented at 100 ms batches ([connector](https://github.com/binance/binance-connector-python/blob/master/clients/derivatives_trading_usds_futures/src/binance_sdk_derivatives_trading_usds_futures/websocket_streams/streams/market_api.py), `aggregate_trade_streams`); 30 s of measurement on BTC and ETH: event time behind the trade 61 ms at 75 of 100, 150 at 90, raw `@trade` 1 ms (between the exchange's own two stamps, so not the road to srv) (`tokyo-probe.md` on `t3/tk1125-brake`), but no futures documentation for raw `@trade` was found |
| live book behind the price | none (the collector keeps no depth, В-115) | **missing**: diff depth is 100 / 250 / 500 ms ([connector](https://github.com/binance/binance-connector-python/blob/master/clients/derivatives_trading_usds_futures/src/binance_sdk_derivatives_trading_usds_futures/websocket_streams/streams/public_api.py)); the backtest reads a vendor's book stamped before send - 1 ms |
| signed order path (send, cancel, errors, rate counters) | 0 lines | **missing** |
| own account stream (fills, listen key or WS session) | 0 lines | **missing** |
| state on disk after a restart (open lots, stops, takes, deposit, brake sum); 1 040 s of prints and 240 closed minutes a coin refetched from the exchange's history, or a wait (17 minutes; still coins 4 hours) | 0 lines | **missing** |
| robot's lots against the exchange's position and open orders | 0 lines | **missing** |
| exchange filters (tick, quantity step, min notional, price band), leverage, position mode | 0 lines | **missing** |
| silent-robot guard (countdown cancel, a far stop at the exchange) | 0 lines | **missing** |

**Not look-ahead: a way of walking the file.** The code computes the end of the wave from later bars, but uses it only once the print in hand is past that end (`blow.rs`, `Life::over`). A second engine without that shortcut makes the same trades on 99 % of the sticks and decides the same on cut tapes (134 023 and 62 876 decisions, 0 differ); the stored engine itself was not run on a cut tape. What the $ do use afterwards: the size is cut to what printed in the second after the fill, the 1 s is judged at the fill, the deposit is dealt in the order of fills (`spec-v9.md`, «Known only afterwards»).

## 3. What the exchange allows

Binance's documentation pages answered this machine with HTTP 202 and no text. Used instead: Binance's own connector on GitHub and search extracts. No live endpoint was called. Filters: public `exchangeInfo` of 28.12.2026 09:39 UTC: smallest order 5 $ on every contract of our lots, 200 orders a contract, price band 10 - 40 %. Today's `tickSize` differs from the engine's step in 31 | 23 % of the lots: round prices by `tickSize`, take the list from the 80 % rule only. The file: `/box/offload-srv-2026-12-28/tk1125-exinfo.json` on the Storage Box.

| what | allows | source |
|---|---|---|
| new orders | 300 in 10 s, 1 200 a minute per account; 200 resting a contract | [FAQ](https://www.binance.com/en/support/faq/281596e222414cdd9051664ea621cdc3) (dated 12.2024), critic `true-to-life.md:142` |
| cancels against that count | by the connector's text a cancel does not count against the orders (IP weight 1); the header of one cancel confirms | [connector](https://github.com/binance/binance-connector-python/blob/master/clients/derivatives_trading_usds_futures/src/binance_sdk_derivatives_trading_usds_futures/rest_api/api/trade_api.py): `new_order` «1 on 10s order rate limit», `cancel_order` only «Weight(IP): 1» |
| post-only | `timeInForce = GTX`; refused -5022 if it would take; a refused order appears in no history and no stream, only in the answer | [change log](https://developers.binance.com/docs/derivatives/usds-margined-futures/change-log) via search |
| order over WebSocket | `ws-fapi` `order.place`; IP weight 0; shares the order count with REST (search extract of the ws general info, **not shown** in the linked file) | [connector](https://github.com/binance/binance-connector-python/blob/master/clients/derivatives_trading_usds_futures/src/binance_sdk_derivatives_trading_usds_futures/websocket_api/api/trade_api.py) |
| which is faster from Tokyo | not known: the probe of `tokyo-probe.md` has not run (В-383) | |
| position mode | one-way nets a long and a short of one coin; version 4 holds both at once (on every contract 31 - 36 of 3 505 fills, 21 - 24 of 1 478 a grid; on version 4's list 19 - 21 of 1 708 and 4 - 5 of 674) → **hedge mode**; `reduceOnly` cannot be sent in hedge mode, the close goes by `positionSide` | [connector](https://github.com/binance/binance-connector-python/blob/master/clients/derivatives_trading_usds_futures/src/binance_sdk_derivatives_trading_usds_futures/rest_api/api/trade_api.py), `new_order` |
| smallest order | 5 $ on every contract of our lots (`exchangeInfo`, above); **reduce-only** closing orders exempt, and reduce-only cannot be sent in hedge mode, so for the take: **not known in hedge mode**. It decides step (b): the take is a third, so an entry under 15 $ gives a take under 5 $ (fills under 15 $ on every contract today: 8 \| 13 a grid). Fills under 5 $: 4 of 3 505, 2 of 1 478; lot step and 5 $ cost -7 \| -1 $ | [search](https://dev.binance.vision/t/code-4164-msg-orders-notional-must-be-no-smaller-than-100-unless-you-choose-reduce-only/17535), `true-to-life.md:141` |
| price step on our coins | `tickSize` of the filters above differs from the engine's step in 31 \| 23 % of the lots: round prices by `tickSize`, take the list from the 80 % rule only | `/box/offload-srv-2026-12-28/tk1125-exinfo.json` on the Storage Box |
| leverage and margin | ≤ 20x in an account's first 30 days; resting orders hold margin. 16 × 500 $ + 500 $ open = 8 500 $ → 425 $ at 20x, **850 $ at 10x, more than the deposit** (arithmetic); the top leverage of our small coins is not known (brackets by contract). On version 4's own coins at most 7 \| 11 orders rest at once, not 8 \| 16. At 1 000 $ positions twice that | [FAQ](https://www.binance.com/en/support/faq/360033162192) via search |
| silent robot | `countdownCancelAll`, per contract, weight 10, heartbeat (their example 30 s / 120 s), checked every ~10 ms. It cancels orders, **not positions**: a dead robot leaves lots with no stop. Only on contracts with a resting order: 16 x 10 x 2 = 320 weight a minute of 2 400; on every contract it would be 11 220 | [connector](https://github.com/binance/binance-connector-python/blob/master/clients/derivatives_trading_usds_futures/src/binance_sdk_derivatives_trading_usds_futures/rest_api/api/trade_api.py), `auto_cancel_all_open_orders` |

**What version 4 sends** (entry orders, cell 6101, every contract before the list, so an upper edge; srv `/tmp/tk1125-po/{fj,oct}/new4/run/p*/blow-orders.tsv`, `/tmp` can be wiped):

| a grid | Feb - Jul | Oct - Dec |
|---|---|---|
| sends | 7 291 - 7 307 | 3 306 - 3 315 |
| most in any 10 s / 1 min | 16 / 30 | 63 / 155 |
| resting at once, most | 8 | 16 |
| all new orders, counted: every contract / version 4's own coins at most | 32 / 58 · 27 / 41 | **129 / 336** of 300 / 1 200 · **78 / 195** |
| with cancels, every contract | 43 / 82 | 178 / 446 |

New orders = a send and its refused ones, a take for a filled list lot, a market order at each exit, a limit before it at each stop (the verifier's count, grid 0; busiest 10 s 4 December 22:47 UTC; «list» there is by the decimals of prices, near, not the 80 % rule). If every send had four: 64 / 120 | 252 / 620. The critic's «2 | 1 windows over 300» with cancels on every contract (`true-to-life.md:142`) is not reproduced: at most 282 with a limit and a market order at every exit.

### The quantitative rules (ratio bans): version 4 is far under them

Read 29.12.2026 on the exchange's page [Binance Futures Trading Quantitative Rules](https://www.binance.com/en/support/faq/4f462ebe6ff445d4a170be7d9e897272) (last updated 31.08.2026), regular and VIP 1 - 3 accounts. Checked **per symbol**, fixed 10-minute windows (00:00 - 00:10, ...). Rejected orders do not count, reduce-only orders do.

| ratio | recorded from, orders of the symbol in the window | restricted at |
|---|---|---|
| unfilled: 1 − executed quantity / quantity of all orders placed in the window | 10 000 / 1.2^(N−1) | ≥ 0.99 |
| invalid cancel: GTC, GTX, GTD, RPI cancelled within 5 s / all of them | 5 000 / 1.2^(N−1) | ≥ 0.99 |
| expired IOC / FOK (we send none) | 5 000 / 1.2^(N−1) | ≥ 0.99 |
| dust, orders under 50 $ | 10 000 / 1.2^(N−1) | ≥ 0.9 |
| bans counted over 24 h | - | ≥ 10 |

N = symbols with open orders, long and short counted twice; an order filled or cancelled inside the window does not count in N (the page's answer 3). A violation: no opening or adding on that symbol for 5 minutes (error -4400); 10 in 24 h: 2 hours; 10 symbols restricted at once: the whole account, 2 hours, reduce-only. `GET /fapi/v1/apiTradingStatus` shows it. Also: with open orders or positions on 50 contracts the exchange may set the account reduce-only.

**Version 4's own numbers** (stored sends at 6 ms, cell 8506, every contract before the list, entry limits; a take and the exits come only with a fill and lower the ratios; a grid):

| | February - July | October - December |
|---|---|---|
| orders / fills / cancels | 7 290 - 7 306 / 3 382 - 3 389 / 3 901 - 3 917 | 3 306 - 3 315 / 1 414 - 1 424 / 1 890 - 1 895 |
| most in one window: orders of one symbol / of all | 15 / 37 | 15 / 263 |
| symbol-windows with no fill (their cancel ratio is taken as 1.0, the upper edge: under 5 s are 1 767 - 1 792 of about 3 900 stored cancels in February - July) | 2 950 - 2 958 | 1 355 - 1 359 |
| over a threshold, N = what rests | 0 | 0 |
| over, if N were every side with an order in the window (against answer 3) | 0 | 54 - 55 |

- **With N as the page defines it we are never recorded:** 15 orders of one symbol at most in 10 minutes, against 156 and more: N = 16 entries + 4 takes at most (5 000 / 1.2^19). The nearer limit is 300 new orders in 10 s, 129 at most so far. Both belong to the account: the robot has a sub-account of its own.
- The robot still reads `apiTradingStatus` and takes -4400 as «this coin is closed for 5 minutes».

## Unseen days (August - September, 4 ms, read once; `docs/research/reviews/tk1125-critic-2026-12-27-aug-sep-reading.md`)

Version 4 with a third +1 340 $, fall 35 $ (7 %), risk / reward 1.72; version 1 +603 / 106 $ / 1.47. As in life +1 182 / 34 / 1.67. **The fall to plan with is about 107 $ (21 %):** one still-coin long (ROBOUSDT, 4 September) loses 57.5 $, 64 by the book, and was left out only because the deposit was busy. Before the stop's repair.

## 4. Where backtest and live can differ, by $ at stake

Rows 1 - 14 were counted on the 4 ms lots and are not re-counted at 6 ms.

Base 4 404 \| 1 377 $ (`earlier-send.md`, before the stop-charge repair); critic rows against 4 405 \| 1 388 $ on the old post-only rule. Rows do not add up.

**All at once** (the refusal rule of H-621, before the stop's repair; `true-to-life.md` §A.3): as in life **3 781 \| 1 162 $** (fall 11 \| 12 % of 500 $), worst sensible **1 857 \| 627 $** (14 \| 18 %), of the engine's 4 396 \| 1 339. 59 \| 66 % of version 4's $ is filled in the first 4 ms after the arrival.

| # | difference | $ F-J \| O-D | the robot writes, per lot or send |
|---|---|---|---|
| 1 | delay: 2 / 3 / 4 / 6 / 8 ms give 5 603 / 4 958 / 4 404 / 3 616 / 2 645 \| 2 007 / 1 617 / 1 377 / 911 / 764 (fall % of 500: 9.7 / 8.1 / 10.3 / 14.0 / 18.1 \| 6.4 / 7.3 / 9.7 / 13.6 / 10.4) | at 8 ms **-1 759 \| -613**; after the stop's repair 4 ms 4 608 \| 1 477, 8 ms 2 802 \| 830: **-1 806 \| -647** (fall 10.1 → 17.6 \| 9.5 → 8.1 %, `post-only.md`). 2, 3, 6 ms: old ruler only | exchange T of the bounce print, its arrival, send, answer, `transactTime` |
| 1a | **the road is 6 ms, not 4** (with the brake, rows of the road above): 4 → 6 ms **-897 \| -524**; 6 → 8 ms -1 100 \| -149 | in the headline | the same |
| 2 | share of the prints past our price: others stand with us (queue) | a tenth: **-797 \| -257**; a quarter: -371 \| -165 (`true-to-life.md:132`) | $ at our price at send and fill; prints past it in 100 ms and 1 s; filled / ordered |
| 3 | exit book eaten by the crowd (worst of three books) | **-654 \| -99** | book at send of the exit, fill price against the walk |
| 4 | feed lateness in Tokyo (inside row 1): the news alone is at 5 ms and later in 17 of 100 sends; over 4 ms about 25 of 100 in the three autumn days, 37 in the nine days of November; order way 1.5 / 3 ms on top | -578 \| -183 / -1 225 \| -325 (`true-to-life.md:128`) | arrival − T of every print |
| 5 | market order past the exchange's price band | -80 \| -25 | rejects, partial fills of the market order |
| 6 | stop's limit of 100 ms filled only by later prints, behind a queue | -3 \| -3; ten times our $: -82 \| -12 | limit's filled quantity, market's price |
| 7 | 1 s of life at 1 s: the queue ahead; the backtest drops late fills afterwards, a robot's cancel flies | not known: fills between 1 000 ms and the cancel's arrival | cancel send, answer, fill T − arrival |
| 8 | a touch may fill live | errs against the backtest, +97 \| +40 | fills with no print past our price |
| 9 | «the whole ms» of the bounce: live does not know the ms is over until a later print or a wait | not known: ms from the last print of that ms to the decision | decision stamp − arrival of that print |
| 10 | book for the size is up to 100 ms old live | not known: lots whose factor changes on a 100 ms old book (stored books can count it, no orders) | book age at send, factor |
| 11 | live tape is raw or aggregated, the backtest's is the `aggTrade` archive | not known: sends that differ between the two on one day | record both |
| 12 | resting orders hold nothing in the model; several can fill before the others are cancelled | not known: moments where resting + open > deposit × leverage (lots refused in the model: 23 \| 24 a grid) | margin in use at every send |
| 13 | tick: the engine's step comes from prints, the exchange's `tickSize` may be finer | they differ today in 31 \| 23 % of the lots (the filters of §3) | both, per coin and day |
| 14 | funding: none in the backtest; 4.75 \| 1 lots a grid stand over a mark (`true-to-life.md:140`) | 11 \| 4 $ at a rate of 1 % | funding paid, per lot |

## 5. Ladder

About 8 | 5 lots a day a grid (6 ms, February - July | October - December).

### The switch-off line at the road

**The line: a fall over 8.6 %, looked at after every closed piece, from the 20th lot, brake on. Action: 20 $ an order, count on; back to the quarter under 7 % on paper; after 100 small lots in all, off.** The won line 0.540 x lots - 13.6 is written to the log only. It replaces 0.575 / 7.5 %, which was drawn at 4 ms. The form stays, the slope and the fall move. The rule of the two numbers, written before the count: at 6 ms each line alone calls the same share of sound histories, the two together at most 1 in 20 (`looks/src/assembly/rows/brake/road.rs`, stored lots of 4 / 6 / 8 ms, 4 000 histories a grid of 3-day blocks; `tools/p42/tk1125/brake/road.sh`; tables `brake/road-*.tsv`).

The tables and the caveat below were counted for the two-part form (won or fall). The adopted fall line alone calls within 300 lots at 6 ms a sound robot in 2.4 % of histories of both ranges and a half-filled one in 20.3 % (`brake/road-called.tsv`).

**Calls within 300 lots, % of histories** (both ranges together; mean of four grids):

| robot | road | 0.575 / 7.5 (old) | **0.540 / 8.6** | 0.495 / 7.9 (drawn on October - December alone) |
|---|---|---|---|---|
| sound | 4 ms | 3.7 | **0.2** | 0.2 |
| sound | **6 ms** | 25.1 | **4.9** (grids 4.8 - 5.0) | 8.2 |
| sound | 8 ms | 63.8 | **31.4** | 39.5 |
| half of the fast fills | 4 ms | 67.6 | **29.8** | 12.4 |
| half of the fast fills | **6 ms** | 93.8 | **70.7** | 48.6 |
| half of the fast fills | 8 ms | 97.7 | **83.9** | 71.9 |

**The 4.9 % is of histories that mix both ranges. A season lived whole: 3.0 or 25.3 %, 9.8 % by days; over 180 days 7.4 | 66.3 %, the fall alone 6.8 | 5.0 %** (critic, `tk1125-critic-2026-12-29-launch-page.md` §1, with the $ of each action).

**Half of the fast fills missing** (each fill ≤ 4 ms after the arrival that won is gone with chance 1/2, losers kept, the deposit dealt again), 6 ms:

| line | called within 50 / 100 / 300 / 600 lots, % | half are called by lot | 8 in 10 by lot |
|---|---|---|---|
| 0.575 / 7.5 | 10 / 36 / 94 / 100 | 126 | 207 |
| **0.540 / 8.6** | 2 / 14 / 71 / 95 | **205** | 366 |
| 0.495 / 7.9 | 6 / 15 / 49 / 75 | 311 | 707 |

**The one caveat that changes the decision: the line is 1 in 20 over both ranges, not in each.** By range at 6 ms a sound robot is called within 300 lots: **3.0 % in February - July, 25.3 % in October - December** (the old line: 18.0 and 64.0 %). October - December won 52.7 % at 6 ms against 59.4 % in February - July, under the line's slope: **its own stored path is called by 0.540 / 8.6 at lot 163 on all four grids** (the old line: lot 122). A line drawn by the same rule on October - December alone is 0.495 / 7.9 %: it calls 4.3 % there and 8.5 % in February - July, but it is slow on the fakes (half of the histories only by lot 311, past the 300 the line has a count for).

- The fall line has a count for 180 days: 6.8 | 5.0 %. The unseen days' one lot (57.5 $, 64 by the book) is 11 - 13 % of 500 $: **at full size it alone crosses the 8.6 % line of a sound robot.**
- At 8 ms the line calls a sound robot in 31 % of histories: a road that slow is stopped by the delay the robot reads from its own stamps (step (a)), not by this line.
- The fall line now stands above the brake's quarter (7 %): the quarter lives from 7 to 8.6 %.
- The lines are drawn on the same seen days the version was built on.

### The steps

| step, its question | size, the most it loses | goes on | stops |
|---|---|---|---|
| (a) no orders: does the robot decide what the engine decides on the same day's archive? | 0 $ | the first 100 sends, none unexplained (coin, side, ms, price; ours); the road by $ ([timed-order.md](timed-order.md)) up to 7.5 ms | the road by $ over 7.5 ms: beyond 8 ms no $ were counted |
| **(a2) the drill, one coin, 20 $:** a send and its cancel; a refused post-only; a partial fill; a long and a short at once; the robot killed with a lot open and started again; own lots = the exchange's position after each | cents | all six as written | any difference |
| **(b) the live count of the fast fills: is what the tape promises in the first 4 ms really filled?** | **20 $ an order**, flat (at 15 $ the take is under 5 $ in 70 \| 75 % of the list lots); **100 $ on a sub-account of its own, the most that can be lost**; stored 6 ms lots at 20 $: worst lot -1.47 $, mean 14 days +22 \| +13 $ | **30 promised fast won lots, at least 19 of them filled.** Promised = the 6 ms replay of the same day's tape; filled = the robot has a fill of the same coin and side within 2 s. Of 100 sound robots 2 - 4 fail even with the hardest queue, of 100 with half fakes 4 pass. One to five weeks | under 19: no larger size until the cause is found |
| (c) half: do the $ per lot hold as the orders grow? | 250 $ working deposit | the line not crossed; a $ mark: **not counted**; the last 30 promised fast won lots at 19 or more; a far stop at the exchange for every open lot | the switch-off line |
| (d) the plan («частичный компаунд», В-390) | 500 $ | runs while the line is not crossed | the switch-off line; the line with positions up to 1 000 $: **not counted** |

- **If (b) stays under 19:** the size does not grow; what such a robot earns: 8.9 / 1.84 / 1 438 | 8.8 / 2.04 / 361 (`small-sticks.md`); the 3 - 5 % sticks stay off.
- Fast (of a promised lot) = filled within 4 ms of the order's arrival, result above zero, on the replay of the same day's tape; the exchange's own ms of acceptance, refusal and fill are written to the log.

The share of the prints (row 2) is **not** decided by (b): it appears only when our $ are large against what prints past our price.

### The first step: the core on the stored tape (no key, no account, no connection)

| | |
|---|---|
| replaces | the walk over a window's slice: `flight_fill`, `Life`, `whole_ms` (`blow.rs`), lots and caps (`engine.rs`), the MACD scanner over slices (`macd.rs`; `MacdState` and the bar clock stay), `walk.rs`; the second passes over finished lots: `looks/src/assembly/{rows,read}.rs`, `riskset/{books,money,walk}.rs`, `longline/still.rs` |
| takes in, one at a time | prints in tape order; the bar ends and the 1-s cancel as clock events cut from the prints' own stamps; before the day: D-1 prints (step), 240 closed minutes, 1 040 s of warm-up; the stored book at each send and exit |
| the tape plays the exchange | a small fill simulator beside the core applies spec 6, 7, 9.4, 9.5, 10.2, 11.4 and tells the core «refused», «filled», «stopped»; the core never reads a later print |
| prints for comparison, one row each | **send**: grid, coin, side, ms, price, size $ before the print cap, attempt number; **cancel**: ms, reason (1 s, wave, extreme); **refused**: ms; **fill**: ms, price, coins; **exit**: part (take, stop limit, market, colour), send ms, price, coins |
| equal means | sends, prices, sizes, cancels, exits **exact** (ms equal; price and size to the price and lot step) against the engine's run of the same day, coin and grid, no «close enough» |
| named allowed differences, each counted apart | (1) the engine cuts size by the prints of the second after the fill: compare before the cut; (2) it drops a list lot filled over 1 s after arrival, the core cancels at arrival + 1 000 ms + 4; (3) it deals the 500 $ in fill order, the core holds it at the send or lets all through (compare before the deposit); (4) refused sends come to the engine from a list: the core's simulator gets the same list; (5) a coin's first day takes its own day's step; (6) `LYNUSDT` out, the hand-removed BABYUSDT fill; (7) `f64` against integers on an exact 2 % or 5 % (spec R1) and off-grid prices (R2). Anything else is a fault in one of the two |
| days (seen only) | **14 April 2026** and **4 December 2026**, the busiest send days of their ranges (grid 0, cell 6101, every contract: 155 sends, 82 filled; 434 and 229; a median day 33 and 35). 4 December is a crash day, so a quiet day beside it is the next to add |

## 6. From the owner (only what is open; each only with their word)

| what is asked | cost |
|---|---|
| word for step (b), real orders of 20 $ | up to 100 $ on the account |
| the robot's machine in AWS Tokyo: `В-378` says AWS is closed to the owner («я заблокирован там»), while the 29.12 timing ran on a t3.micro there; whether the robot may live on such a machine is not on our pages | 0.0054 - 0.0136 $/h (t4g.nano - t3.micro) + 0.005 $/h address: about 8 - 14 $ a month |
| the three days of timed orders at blows ([timed-order.md](timed-order.md)) | about 0.75 $; orders of ~6 $ that do not fill |
| a trading key (futures only, no withdrawal, bound to the machine's address, through the private card only); hedge mode, leverage set | free |
