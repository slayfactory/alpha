# TK-1125: what a live robot of version 4 needs (28.12.2026; read only, nothing run against an exchange)

Owner: «ну давай ещзе поищешь взлом для сокращения риска и наверно все будем думать над запуском в прод» · «зачем тебе 50 нужны были? рассчет на то что после тестов я встану в колокацию. и 4мс даже длинная задержка для колокации»

Version 4 = `spec-v9.md`. `$` = one 500 $ deposit, February - July | 1 October - 18 December 2026 (seen days), backtest. Code is under [src/wickentry](../../../src/wickentry) (**not** `breakout::tick`, which `docs/ARCHITECTURE.md` calls the only strategy) and [looks/src](../../../looks/src). `docs/ARCHITECTURE.md` does not describe it.

## 1. What the robot does

Coins: every USDT-M coin contract at once (still coins are any contract off the list; 576 | 529 coin contracts lived in the two ranges, `docs/research/reviews/tk1125-critic-2026-12-27-true-to-life.md:143`). List coins were 64 live ones on 26.12 (`tokyo-probe.md:59` on `t3/tk1125-brake`). Orders resting at once, at most: 8 | 16 (§3).

| step | reads | sends / cancels | must be known before the send | spec |
|---|---|---|---|---|
| 0 day start | all prints of D-1 | - | price step per coin (80 % rule) → the list (step / price < 0.0001) | 1.1 - 1.3 |
| 1 every print | trades | - | 1 040 s of 0.25-s bars per coin (both MACDs); the print 1 s back; 60 s quiet per coin and side | 2, 11.1 |
| 2 blow ≥ 5 % | trades, 240 closed minutes | - | still coin or not (long, range < 10 %) | 1.6, 2.2 |
| 3 bounce ≥ 2 %, the whole ms | trades | **GTX limit**, 0.05 % short of the extreme | extreme; size = min(500, 5 / (s + 0.00049)); list coins × min(1, book $ from extreme to stop / 35 425 long, 50 067 short); deposit free; ≤ 10 open a side, one a price | 4, 5.2, 8.1, 8.3, 7.2, 13.1 |
| 4 refused (-5022) | answer to the send | the same order at once if a bounce was seen since the last extreme | latest extreme | 6.3 - 6.5 |
| 5 not filled | trades | **cancel**: 1 s after arrival (list coins) or at the MACD 6/52/21 turn | arrival time | 12 |
| 6 fill (also partial) | own account stream | **reduce limit**, a third at +2.5 % (list coins) | fill price, filled quantity | 10 |
| 7 stop crossed | trades | limit at the stop, 100 ms → **cancel** → market; cancel the take | stop = fill × (1 ∓ s); robot-side, nothing rests at the exchange | 9 |
| 8 colour turns | 0.25-s bar ends **by the clock** | market for the rest; cancel the take | MACD 12/104/42 | 11 |
| 9 closed | account stream | - | deposit freed; result for the brake | 13 |

## 2. What exists, what does not

| part | code | verdict |
|---|---|---|
| price step, MACD state, bar clock, quiet time, blow test, order price, lot size, stop test | `blowlist.rs:198`, `macd.rs:310-379`, `blow.rs:398-410`, `blow.rs:736`, `riskexit.rs:247`, `walk.rs:166` | take as is (one value at a time), but `f64`: `mod.rs` calls it a research pass, the hot-path rule bans `f64` for price and size |
| brake (half / quarter) | `looks/sitecount/src/brake.rs`, 220 lines, branch `t3/tk1125-brake` | take as is once landed |
| entry, resend, order life | `blow.rs:1072-1345` (`flight_fill`), `Life` at `blow.rs:330`, `whole_ms` `blow.rs:957` | **rewrite**: walks a slice of the file ahead of the print, the wave end is computed from later bars |
| lots, caps, exits | `engine.rs` 2 961 lines, `macd.rs` 2 031, `walk.rs` 790 | **rewrite** as a per-event state machine |
| 1 s of life, still coin, take, size by book, stop limit, deposit | `looks/src/assembly/{rows,read}.rs` 1 568, `longline/still.rs` 916, `riskset/{books,money,walk}.rs` 1 072 | **rewrite**: a second pass over finished lots, minute-bar and book files |
| websocket transport, kept-alive request line | `src/collector/{net,reactor,session,shard,binance}.rs` 3 670 lines, `probe/lines.rs` 476 (Linux) | reuse the transport |
| live trades | `src/collector/binance.rs:3` takes `aggTrade` | **wrong stream**: documented at 100 ms batches ([connector](https://github.com/binance/binance-connector-python/blob/master/clients/derivatives_trading_usds_futures/src/binance_sdk_derivatives_trading_usds_futures/websocket_streams/streams/market_api.py), `aggregate_trade_streams`); measured from srv on BTC and ETH: 61 ms behind the trade at 75 of 100, 150 at 90; raw `@trade` 1 ms (`tokyo-probe.md` on `t3/tk1125-brake`), but no futures documentation for raw `@trade` was found |
| live book behind the price | none (the collector keeps no depth, В-115) | **missing**: diff depth is 100 / 250 / 500 ms ([connector](https://github.com/binance/binance-connector-python/blob/master/clients/derivatives_trading_usds_futures/src/binance_sdk_derivatives_trading_usds_futures/websocket_streams/streams/public_api.py)); the backtest reads a vendor's book stamped before send - 1 ms |
| signed order path (send, cancel, errors, rate counters) | 0 lines | **missing** |
| own account stream (fills, listen key or WS session) | 0 lines | **missing** |
| state on disk after a restart (open lots, stops, takes, deposit, brake sum) | 0 lines | **missing** |
| robot's lots against the exchange's position and open orders | 0 lines | **missing** |
| exchange filters (tick, quantity step, min notional, price band), leverage, position mode | 0 lines | **missing** |
| silent-robot guard (countdown cancel, a far stop at the exchange) | 0 lines | **missing** |

## 3. What the exchange allows

Binance's documentation pages answered this machine with HTTP 202 and no text. Used instead: Binance's own connector on GitHub and search extracts. No live endpoint was called, so **per-contract filters are not known: `GET /fapi/v1/exchangeInfo` decides**.

| what | allows | source |
|---|---|---|
| new orders | 300 in 10 s, 1 200 a minute per account; 200 resting a contract | [FAQ](https://www.binance.com/en/support/faq/281596e222414cdd9051664ea621cdc3) (dated 12.2024), critic `true-to-life.md:142` |
| cancels against that count | not known: the `X-MBX-ORDER-COUNT` header of one cancel | no futures statement found |
| post-only | `timeInForce = GTX`; refused -5022 if it would take; a refused order appears in no history and no stream, only in the answer | [change log](https://developers.binance.com/docs/derivatives/usds-margined-futures/change-log) via search |
| order over WebSocket | `ws-fapi` `order.place`; shares the order count with REST; IP weight 0 | [connector](https://github.com/binance/binance-connector-python/blob/master/clients/derivatives_trading_usds_futures/src/binance_sdk_derivatives_trading_usds_futures/websocket_api/api/trade_api.py) |
| which is faster from Tokyo | not known: the probe of `tokyo-probe.md` has not run (В-383) | |
| position mode | one-way nets a long and a short of one coin; version 4 holds both at once (31 - 36 of 3 505 lots, 21 - 24 of 1 478 a grid) → **hedge mode**; `reduceOnly` cannot be sent in hedge mode, the close goes by `positionSide` | [connector](https://github.com/binance/binance-connector-python/blob/master/clients/derivatives_trading_usds_futures/src/binance_sdk_derivatives_trading_usds_futures/rest_api/api/trade_api.py), `new_order` |
| smallest order | 5 $ on most small coins, per contract; closing orders exempt. Version 4 lots under 5 $: 4 of 3 505, 2 of 1 478; lot step and 5 $ cost -7 \| -1 $ | [search](https://dev.binance.vision/t/code-4164-msg-orders-notional-must-be-no-smaller-than-100-unless-you-choose-reduce-only/17535), `true-to-life.md:139` |
| quantity and price step on our coins | not known: `exchangeInfo` | |
| leverage and margin | ≤ 20x in an account's first 30 days; resting orders hold margin. 16 × 500 $ + 500 $ open = 8 500 $ → 425 $ at 20x (arithmetic); at 1 000 $ positions twice that | [FAQ](https://www.binance.com/en/support/faq/360033162192) via search |
| silent robot | `countdownCancelAll`, per contract, weight 10, heartbeat (their example 30 s / 120 s), checked every ~10 ms. It cancels orders, **not positions**: a dead robot leaves lots with no stop | [connector](https://github.com/binance/binance-connector-python/blob/master/clients/derivatives_trading_usds_futures/src/binance_sdk_derivatives_trading_usds_futures/rest_api/api/trade_api.py), `auto_cancel_all_open_orders` |

**What version 4 sends** (entry orders, cell 6101, every contract before the list, so an upper edge; srv `/tmp/tk1125-po/{fj,oct}/new4/run/p*/blow-orders.tsv`, `/tmp` can be wiped):

| a grid | Feb - Jul | Oct - Dec |
|---|---|---|
| sends | 7 291 - 7 307 | 3 306 - 3 315 |
| most in any 10 s / 1 min | 16 / 30 | 63 / 155 |
| resting at once, most | 8 | 16 |
| all new orders at most (× 4: entry, take, stop limit, market), arithmetic | 64 / 120 | **252 of 300** / 620 of 1 200 |

## 4. Where backtest and live can differ, by $ at stake

Base 4 404 \| 1 377 $ (`earlier-send.md`, before the stop-charge repair); critic rows against 4 405 \| 1 388 $ on the old post-only rule. Rows do not add up.

| # | difference | $ F-J \| O-D | the robot writes, per lot or send |
|---|---|---|---|
| 1 | delay: 2 / 3 / 4 / 6 / 8 ms give 5 603 / 4 958 / 4 404 / 3 616 / 2 645 \| 2 007 / 1 617 / 1 377 / 911 / 764 (fall % of 500: 9.7 / 8.1 / 10.3 / 14.0 / 18.1 \| 6.4 / 7.3 / 9.7 / 13.6 / 10.4) | at 8 ms **-1 759 \| -613** | exchange T of the bounce print, its arrival, send, answer, `transactTime` |
| 2 | share of the prints past our price: others stand with us (queue) | a tenth: **-797 \| -257**; a quarter: -371 \| -165 (`true-to-life.md:132`) | $ at our price at send and fill; prints past it in 100 ms and 1 s; filled / ordered |
| 3 | exit book eaten by the crowd (worst of three books) | **-654 \| -99** | book at send of the exit, fill price against the walk |
| 4 | feed lateness in Tokyo (inside row 1): the news alone is over 4 ms in 17 of 100 sends; order way 1.5 / 3 ms on top | -578 \| -183 / -1 225 \| -325 (`true-to-life.md:128`) | arrival − T of every print |
| 5 | market order past the exchange's price band | -80 \| -25 | rejects, partial fills of the market order |
| 6 | stop's limit of 100 ms filled only by later prints, behind a queue | -3 \| -3; ten times our $: -82 \| -12 | limit's filled quantity, market's price |
| 7 | 1 s of life at 1 s: the queue ahead; the backtest drops late fills afterwards, a robot's cancel flies | not known: fills between 1 000 ms and the cancel's arrival | cancel send, answer, fill T − arrival |
| 8 | a touch may fill live | errs against the backtest, +97 \| +40 | fills with no print past our price |
| 9 | «the whole ms» of the bounce: live does not know the ms is over until a later print or a wait | not known: ms from the last print of that ms to the decision | decision stamp − arrival of that print |
| 10 | book for the size is up to 100 ms old live | not known: lots whose factor changes on a 100 ms old book (stored books can count it, no orders) | book age at send, factor |
| 11 | live tape is raw or aggregated, the backtest's is the `aggTrade` archive | not known: sends that differ between the two on one day | record both |
| 12 | resting orders hold nothing in the model; several can fill before the others are cancelled | not known: moments where resting + open > deposit × leverage (lots refused in the model: 23 \| 24 a grid) | margin in use at every send |
| 13 | tick: the engine's step comes from prints, the exchange's `tickSize` may be finer | not known: coins where they differ | both, per coin and day |

## 5. Ladder

About 6 - 8 sticks a day a grid, so ten days are 60 - 80 lots. Won % line and brake: the critic of H-635 (`docs/research/reviews/tk1125-critic-2026-12-28-brake.md` §3, §5, branch `t3/tk1125-brake-critic`): with two steps on (half from a 4 % fall until under 2 %, a quarter from 7 % until under 3.5 %), **switch off when, from the 20th lot, won < 0.575 × lots − 13.6, or the fall > 7.2 %** (50 lots: under 16 won; 100: under 44). One sound robot in 20 is called within 300 lots. It calls a 70 % queue at a median of 67 lots, 85 % at 212, 8 ms at 166.

| step, its question | goes on | stops |
|---|---|---|
| (a) no orders: does the robot decide what the engine decides on the same day's archive? | match of sends, prices, sizes, cancels: **not counted** (no threshold on our pages). Order's way (unsigned round trip): half < 1.5 ms and one in ten < 3 (`true-to-life.md` §6) | half > 3 ms or one in ten > 8 |
| (b) smallest orders: does a real order get in and fill as the engine says? | the won line not crossed; ten days see a 70 % queue about half the time, **not** an 85 % one | won line; the fall line is **not counted** at this size. Delay is read from the robot's stamps, marks of (a) |
| (c) half: do the $ per lot hold as the orders grow? | won line not crossed; a $ mark: **not counted** | won line; fall line at half size: **not counted** |
| (d) the plan («частичный компаунд», В-390) | runs while neither line is crossed | won < 0.575 × lots − 13.6, or fall > 7.2 % of the working deposit; the line with positions up to 1 000 $: **not counted** |

The share of the prints (row 2) is **not** decided by (b): it appears only when our $ are large against what prints past our price.

## 6. From the owner (each only with their word)

| what | price |
|---|---|
| word to go live: В-383 holds live orders and the Tokyo probe until they return to them | - |
| machine in AWS Tokyo (`ap-northeast-1`), e.g. c7i.large | about 0.11 $/h, ~82 $ a month, third-party [listing](https://www.doit.com/compute/spot/ap-northeast-1/c7i.large); disk and traffic extra |
| (optional, before it) the Google Cloud Tokyo probe, ready, up to 72 h | about 0.125 $/h, ~9 $ [listing](https://gcloud-compute.com/asia-northeast1/n2-standard-2.html) |
| Binance account with USD-M futures on, hedge mode, leverage set | free |
| API key (Ed25519), futures trading only, no withdrawal, bound to the machine's IP, through the private card only | free |
| deposit | 500 $ (В-364) |
