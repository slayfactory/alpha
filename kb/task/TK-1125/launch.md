# TK-1125: what a live robot of version 4 needs (28.12.2026; read only, nothing run against an exchange)

Owner: «ну давай ещзе поищешь взлом для сокращения риска и наверно все будем думать над запуском в прод» · «зачем тебе 50 нужны были? рассчет на то что после тестов я встану в колокацию. и 4мс даже длинная задержка для колокации»

**In five lines.**
1. The engine does not look into the future: it walks a stored file, so a live robot needs the same rules rewritten to take one event at a time (§2).
2. Missing altogether: sending and cancelling orders, the account's own stream, the state after a restart, the check against the exchange's position, a live order book.
3. The largest $ at stake is the delay: 8 ms in place of 4 costs 1 806 | 647 $ of 4 608 | 1 477 (§4).
4. The machine: AWS, where the exchange stands, is closed to the owner («я заблокирован там», `В-378`); what Google Tokyo would add over a place there, in ms: not known, the count that decides is an order's round trip timed from both places.
5. First step, needing no key and no account: a robot core that takes one event at a time, fed from the stored tape and compared with the engine send by send (§5, step (a) on the archive).

Version 4 = `spec-v9.md`. `$` = one 500 $ deposit, February - July | 1 October - 18 December 2026 (seen days), backtest. Code is under [src/wickentry](../../../src/wickentry) (**not** `breakout::tick`, which `docs/ARCHITECTURE.md` calls the only strategy) and [looks/src](../../../looks/src). `docs/ARCHITECTURE.md` does not describe it.

## 1. What the robot does

Coins: every USDT-M coin contract at once except `LYNUSDT` (`В-356`: «лин не может быть в выборке. это неторгуемо») (still coins are any contract off the list; 576 | 529 coin contracts lived in the two ranges, `docs/research/reviews/tk1125-critic-2026-12-27-true-to-life.md:143`). List coins were 64 live ones on 26.12 (`tokyo-probe.md:59` on `t3/tk1125-brake`). Orders resting at once, at most: 8 | 16 over every contract, 7 | 11 on version 4's own coins (§3). The bar grid: the $ are the mean of four starts of the 0.25-s bar (125, 187, 0, 62 ms past the quarter second, spec 0.4); the robot is given one.

| step | reads | sends / cancels | must be known before the send | spec |
|---|---|---|---|---|
| 0 day start | all prints of D-1 | - | price step per coin (80 % rule) → the list (step / price < 0.0001) | 1.1 - 1.3 |
| 1 every print | trades | - | 1 040 s of 0.25-s bars per coin (both MACDs); the print 1 s back; 60 s quiet per coin and side. After a start, 1 040 s of prints and 240 closed minutes a coin come from the exchange's history, or the coin waits 17 minutes (still coins 4 hours) | 2, 11.1 |
| 2 blow ≥ 5 % | trades, 240 closed minutes | - | still coin or not (long, range < 10 %) | 1.6, 2.2 |
| 3 bounce ≥ 2 %, the whole ms | trades | **GTX limit**, 0.05 % short of the extreme | extreme; size = min(500, 5 / (s + 0.00049)); list coins × min(1, book $ from extreme to stop / 35 425 long, 50 067 short); deposit free; ≤ 10 open a side, one a price (the backtest judges both at the **fill**, not before the send: 7.2, 13.1). No book, or a stop over 10 % from the best price: **full size**, so a lost depth feed sends full orders; what the robot does then: not decided | 4, 5.2, 8.1, 8.3, 7.2, 13.1 |
| 4 refused (-5022) | answer to the send | **a new order** at the latest extreme: at once if a bounce was seen since it, else at the next ms that shows one; only while the order's life lasts | latest extreme | 6.3 - 6.5 |
| 5 not filled | trades | **cancel**: 1 s after arrival (list coins) or at the MACD 6/52/21 turn | arrival time | 12 |
| 6 fill (also partial) | own account stream | **reduce limit**, a third at +2.5 % (list coins) | fill price, filled quantity | 10 |
| 7 stop crossed | trades | limit at the stop, 100 ms → **cancel** → market; cancel the take | stop = fill × (1 ∓ s); robot-side, nothing rests at the exchange | 9 |
| 8 colour turns | 0.25-s bar ends **by the clock** | market for the rest; cancel the take | MACD 12/104/42: first the histogram must cross into our favour after the fill, then its first weaker bar | 11 |
| 9 closed | account stream | - | deposit freed; result for the brake | 13 |

## 2. What exists, what does not

| part | code | verdict |
|---|---|---|
| price step | `blowlist.rs:198` | once a day over D-1 (it takes a whole day's prints; on a coin's first day the backtest uses that same day, a look at later data, spec: «a few lots»): a coin with no D-1 is not traded, or gets a rule |
| MACD state, bar clock, quiet time, blow test, order price, lot size, stop test | `macd.rs:310-379`, `blow.rs:398-410`, `blow.rs:736`, `riskexit.rs:247`, `walk.rs:166` | take as is (one value at a time), but `f64`: `mod.rs` calls it a research pass, the hot-path rule bans `f64` for price and size |
| brake (half / quarter) | `looks/sitecount/src/brake.rs`, 220 lines, branch `t3/tk1125-brake` | take as is once landed |
| entry, resend, order life | `blow.rs:1072-1345` (`flight_fill`), `Life` at `blow.rs:330`, `whole_ms` `blow.rs:957` | **rewrite**: walks a slice of a stored file (not look-ahead, see under the table) |
| lots, caps, exits | `engine.rs` 2 961 lines, `macd.rs` 2 031, `walk.rs` 790 | **rewrite** as a per-event state machine |
| 1 s of life, still coin, take, size by book, stop limit, deposit | `looks/src/assembly/{rows,read}.rs` 1 568, `longline/still.rs` 916, `riskset/{books,money,walk}.rs` 1 072 | **rewrite**: a second pass over finished lots, minute-bar and book files |
| websocket transport, kept-alive request line | `src/collector/{net,reactor,session,shard,binance}.rs` 3 670 lines, `probe/lines.rs` 476 (Linux) | reuse the transport |
| live trades | `src/collector/binance.rs:3` takes `aggTrade` | **wrong stream**: documented at 100 ms batches ([connector](https://github.com/binance/binance-connector-python/blob/master/clients/derivatives_trading_usds_futures/src/binance_sdk_derivatives_trading_usds_futures/websocket_streams/streams/market_api.py), `aggregate_trade_streams`); 30 s of measurement on BTC and ETH: event time behind the trade 61 ms at 75 of 100, 150 at 90, raw `@trade` 1 ms (between the exchange's own two stamps, so not the road to srv) (`tokyo-probe.md` on `t3/tk1125-brake`), but no futures documentation for raw `@trade` was found. **29.12: the robot hears `@trade` on `/public`, never `@aggTrade` on `/market`** (outside measure from Google Tokyo, 9 - 10.11.2026: 130 - 150 ms late there against 3.8 ms; [nautilus_trader 5629](https://github.com/nautechsystems/nautilus_trader/issues/5629); not measured by us) |
| live book behind the price | none (the collector keeps no depth, В-115) | **missing**: diff depth is 100 / 250 / 500 ms ([connector](https://github.com/binance/binance-connector-python/blob/master/clients/derivatives_trading_usds_futures/src/binance_sdk_derivatives_trading_usds_futures/websocket_streams/streams/public_api.py)); the backtest reads a vendor's book stamped before send - 1 ms |
| signed order path (send, cancel, errors, rate counters) | 0 lines | **missing** |
| own account stream (fills, listen key or WS session) | 0 lines | **missing** |
| state on disk after a restart (open lots, stops, takes, deposit, brake sum); 1 040 s of prints and 240 closed minutes a coin refetched from the exchange's history, or a wait (17 minutes; still coins 4 hours) | 0 lines | **missing** |
| robot's lots against the exchange's position and open orders | 0 lines | **missing** |
| exchange filters (tick, quantity step, min notional, price band), leverage, position mode | 0 lines | **missing** |
| silent-robot guard (countdown cancel, a far stop at the exchange) | 0 lines | **missing** |

**Not look-ahead: a way of walking the file.** The code computes the end of the wave from later bars, but uses it only once the print in hand is past that end (`blow.rs`, `Life::over`). A second engine without that shortcut makes the same trades on 99 % of the sticks and decides the same on cut tapes (134 023 and 62 876 decisions, 0 differ); the stored engine itself was not run on a cut tape. What the $ do use afterwards: the size is cut to what printed in the second after the fill, the 1 s is judged at the fill, the deposit is dealt in the order of fills (`spec-v9.md`, «Known only afterwards»).

## 3. What the exchange allows

Binance's documentation pages answered this machine with HTTP 202 and no text. Used instead: Binance's own connector on GitHub and search extracts. No live endpoint was called, so **per-contract filters are not known: `GET /fapi/v1/exchangeInfo` decides**.

| what | allows | source |
|---|---|---|
| new orders | 300 in 10 s, 1 200 a minute per account; 200 resting a contract | [FAQ](https://www.binance.com/en/support/faq/281596e222414cdd9051664ea621cdc3) (dated 12.2024), critic `true-to-life.md:142` |
| cancels against that count | by the connector's text a cancel does not count against the orders (IP weight 1); the header of one cancel confirms | [connector](https://github.com/binance/binance-connector-python/blob/master/clients/derivatives_trading_usds_futures/src/binance_sdk_derivatives_trading_usds_futures/rest_api/api/trade_api.py): `new_order` «1 on 10s order rate limit», `cancel_order` only «Weight(IP): 1» |
| post-only | `timeInForce = GTX`; refused -5022 if it would take; a refused order appears in no history and no stream, only in the answer | [change log](https://developers.binance.com/docs/derivatives/usds-margined-futures/change-log) via search |
| order over WebSocket | `ws-fapi` `order.place`; IP weight 0; shares the order count with REST (search extract of the ws general info, **not shown** in the linked file) | [connector](https://github.com/binance/binance-connector-python/blob/master/clients/derivatives_trading_usds_futures/src/binance_sdk_derivatives_trading_usds_futures/websocket_api/api/trade_api.py) |
| which is faster from Tokyo | not known: the probe of `tokyo-probe.md` has not run (В-383) | |
| position mode | one-way nets a long and a short of one coin; version 4 holds both at once (on every contract 31 - 36 of 3 505 fills, 21 - 24 of 1 478 a grid; on version 4's list 19 - 21 of 1 708 and 4 - 5 of 674) → **hedge mode**; `reduceOnly` cannot be sent in hedge mode, the close goes by `positionSide` | [connector](https://github.com/binance/binance-connector-python/blob/master/clients/derivatives_trading_usds_futures/src/binance_sdk_derivatives_trading_usds_futures/rest_api/api/trade_api.py), `new_order` |
| smallest order | 5 $ on most small coins, per contract; **reduce-only** closing orders exempt, and reduce-only cannot be sent in hedge mode, so for the take: **not known in hedge mode**. It decides step (b): the take is a third, so an entry under 15 $ gives a take under 5 $ (fills under 15 $ on every contract today: 8 \| 13 a grid). Fills under 5 $: 4 of 3 505, 2 of 1 478; lot step and 5 $ cost -7 \| -1 $ | [search](https://dev.binance.vision/t/code-4164-msg-orders-notional-must-be-no-smaller-than-100-unless-you-choose-reduce-only/17535), `true-to-life.md:141` |
| quantity and price step on our coins | not known: `exchangeInfo` | |
| leverage and margin | ≤ 20x in an account's first 30 days; resting orders hold margin. 16 × 500 $ + 500 $ open = 8 500 $ → 425 $ at 20x, **850 $ at 10x, more than the deposit** (arithmetic); the top leverage of our small coins is not known (brackets by contract). On version 4's own coins at most 7 \| 11 orders rest at once, not 8 \| 16. At 1 000 $ positions twice that | [FAQ](https://www.binance.com/en/support/faq/360033162192) via search |
| silent robot | `countdownCancelAll`, per contract, weight 10, heartbeat (their example 30 s / 120 s), checked every ~10 ms. It cancels orders, **not positions**: a dead robot leaves lots with no stop | [connector](https://github.com/binance/binance-connector-python/blob/master/clients/derivatives_trading_usds_futures/src/binance_sdk_derivatives_trading_usds_futures/rest_api/api/trade_api.py), `auto_cancel_all_open_orders` |

**What version 4 sends** (entry orders, cell 6101, every contract before the list, so an upper edge; srv `/tmp/tk1125-po/{fj,oct}/new4/run/p*/blow-orders.tsv`, `/tmp` can be wiped):

| a grid | Feb - Jul | Oct - Dec |
|---|---|---|
| sends | 7 291 - 7 307 | 3 306 - 3 315 |
| most in any 10 s / 1 min | 16 / 30 | 63 / 155 |
| resting at once, most | 8 | 16 |
| all new orders, counted: every contract / version 4's own coins at most | 32 / 58 · 27 / 41 | **129 / 336** of 300 / 1 200 · **78 / 195** |
| with cancels, every contract | 43 / 82 | 178 / 446 |

New orders = a send and its refused ones, a take for a filled list lot, a market order at each exit, a limit before it at each stop (the verifier's count, grid 0; busiest 10 s 4 December 22:47 UTC; «list» there is by the decimals of prices, near, not the 80 % rule). If every send had four: 64 / 120 | 252 / 620. The critic's «2 | 1 windows over 300» with cancels on every contract (`true-to-life.md:142`) is not reproduced: at most 282 with a limit and a market order at every exit.

## Unseen days (August - September, read once; `docs/research/reviews/tk1125-critic-2026-12-27-aug-sep-reading.md`)

Version 4 with a third +1 340 $, fall 35 $ (7 %), risk / reward 1.72; version 1 +603 / 106 $ / 1.47. As in life +1 182 / 34 / 1.67. **The fall to plan with is about 107 $ (21 %):** one still-coin long (ROBOUSDT, 4 September) loses 57.5 $, 64 by the book, and was left out only because the deposit was busy. Before the stop's repair.

## 4. Where backtest and live can differ, by $ at stake

Base 4 404 \| 1 377 $ (`earlier-send.md`, before the stop-charge repair); critic rows against 4 405 \| 1 388 $ on the old post-only rule. Rows do not add up.

**All at once** (the refusal rule of H-621, before the stop's repair; `true-to-life.md` §A.3): as in life **3 781 \| 1 162 $** (fall 11 \| 12 % of 500 $), worst sensible **1 857 \| 627 $** (14 \| 18 %), of the engine's 4 396 \| 1 339. 59 \| 66 % of version 4's $ is filled in the first 4 ms after the arrival.

| # | difference | $ F-J \| O-D | the robot writes, per lot or send |
|---|---|---|---|
| 1 | delay: 2 / 3 / 4 / 6 / 8 ms give 5 603 / 4 958 / 4 404 / 3 616 / 2 645 \| 2 007 / 1 617 / 1 377 / 911 / 764 (fall % of 500: 9.7 / 8.1 / 10.3 / 14.0 / 18.1 \| 6.4 / 7.3 / 9.7 / 13.6 / 10.4) | at 8 ms **-1 759 \| -613**; after the stop's repair 4 ms 4 608 \| 1 477, 8 ms 2 802 \| 830: **-1 806 \| -647** (fall 10.1 → 17.6 \| 9.5 → 8.1 %, `post-only.md`). 2, 3, 6 ms: old ruler only | exchange T of the bounce print, its arrival, send, answer, `transactTime` |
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
| 13 | tick: the engine's step comes from prints, the exchange's `tickSize` may be finer | not known: coins where they differ | both, per coin and day |
| 14 | funding: none in the backtest; 4.75 \| 1 lots a grid stand over a mark (`true-to-life.md:140`) | 11 \| 4 $ at a rate of 1 % | funding paid, per lot |

## 5. Ladder

About 6 - 8 sticks a day a grid, so ten days are 60 - 80 lots. Won % line and brake: the critic of H-635 (`docs/research/reviews/tk1125-critic-2026-12-28-brake.md` §3, §5, branch `t3/tk1125-brake-critic`): with two steps on (half from a 4 % fall until under 2 %, a quarter from 7 % until under 3.5 %), **switch off when, from the 20th lot, won < 0.575 × lots − 13.6, or the fall > 7.5 %** (50 lots: under 16 won; 100: under 44). One sound robot in 20 is called within 300 lots on the counter's lots now in master (at 7.2 % it is 13.6 %, on the critic's lots 4.5 %; verifier of H-635). After lot 300 the line has no count (`brake.md`). With the fall line at 7.2 % it calls a 70 % queue at a median of 67 lots, 85 % at 212, 8 ms at 166 (not counted again at 7.5 %). The unseen days' one lot (57.5 $, 64 by the book) is 11 - 13 % of 500 $: **at full size it alone crosses the 7.5 % line of a sound robot.**

| step, its question | goes on | stops |
|---|---|---|
| (a) no orders: does the robot decide what the engine decides on the same day's archive? | match of sends, prices, sizes, cancels: **not counted** (no threshold on our pages). Order's way = **half** of an unsigned round trip (a lower edge): the median under 1.5 ms and one in ten over 3 at most (`true-to-life.md` §6) | the median over 3 ms or one in ten over 8 |
| (b) smallest orders: does a real order get in and fill as the engine says? | the won line not crossed; ten days see a 70 % queue about half the time, **not** an 85 % one | won line; the fall line is **not counted** at this size. Delay is read from the robot's stamps, marks of (a) |
| (c) half: do the $ per lot hold as the orders grow? | won line not crossed; a $ mark: **not counted** | won line; fall line at half size: **not counted** |
| (d) the plan («частичный компаунд», В-390) | runs while neither line is crossed | won < 0.575 × lots − 13.6, or fall > 7.5 % of the working deposit; the line with positions up to 1 000 $: **not counted** |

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

## 6. From the owner (each only with their word)

| what | price |
|---|---|
| word to go live: the talk is open again (`В-394`); no live order, purchase or sign-up without the owner's word | - |
| machine beside the exchange: the exchange stands in AWS Tokyo, and AWS is closed to the owner («я заблокирован там», `В-378`). Another way in (a host or reseller with machines in that region) is **not looked for yet** | no price |
| Google Cloud Tokyo, the owner has it; the probe was agreed in `В-378`, put off by `В-383`. Known from there: the last print of our send's ms is heard 3.3 ms late at the middle, 4.0 at 75 of 100, 7.2 at 90 (autumn, 106 sends); 3.7 / 4.6 / 6.0 (February - July, 358 sends) (`feed-lateness.md`). What Google adds over a place in AWS is **not counted**: at most the 2.6 ms after the exchange's own stamp, in which its sending, the road and the recorder are not parted. The order's way from there: not measured | ~0.125 $/h, ~9 $ for 72 h ([listing](https://gcloud-compute.com/asia-northeast1/n2-standard-2.html)) |
| Binance account with USD-M futures on, hedge mode, leverage set | free |
| API key (Ed25519), futures trading only, no withdrawal, bound to the machine's IP, through the private card only | free |
| deposit | 500 $ (В-364) |
