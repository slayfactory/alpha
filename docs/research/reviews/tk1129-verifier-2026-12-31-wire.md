# TK-1129, verifier: `bot/wire` @ 8313ed075 (branch `t3/tk1129-wire`)

**Not ready.** The bytes of the orders are right (20 000 of 20 000) and each fact comes out once (317 115 orders of arrival). Not ready because three roads leave a living order that the bot holds for dead, that is a fill without a stop: points 1 - 3. Nothing was repaired. No key, no signed request, no order.

CI of the head: GC and Quality green (runs 53008616009, 53008615906), read by me. The probe: `kb/task/TK-1129/wire-probe.rs.txt`, its output `wire-probe.log`, the reader of the bytes `wire-check-bytes.py`; run on srv in `/root/tk1129-wire-verify`. Letters **G W U E C** = the sources of `wire.md`, each opened by me; **L** = [change log](https://developers.binance.com/en/docs/products/derivatives-trading-usds-futures/change-log.md).

## Faults, money first

1. **A refused cancel is taken for a dead order (today's core).** `bot/wire/src/hear.rs:440-444` gives every refusal of a cancel as `Rejected{code}`; `bot/src/exits.rs:306-310` counts three of any code as «there is no such order». Sample, three times: `{"id":"x5","status":429,"error":{"code":-1003}}` → the lot is done after 0.11 s, the entry rests at the exchange, its fill finds no lot and no stop. The same with -1001, -1015, -1021. *Only -2011 and -2013 say the order is gone; for the others the mouth should say nothing or `Ask`, or the core must read the code.*
2. **A refused question is taken for a refused order (from the day the core asks; it does not yet).** Same lines: `{"id":"q5","status":429,"error":{"code":-1003}}` after `NEW` → `Rejected{-1003}`, the word of an order's own death (`types.rs:118-122`), `exits.rs:313-314` closes the lot at the first one. So with every code but -2013, -1000, -1006, -1007, -4116 (33 of the 38 tried). *At a question all but -2013 should be `Ask`.*
3. **After a restart nothing can cancel the order of the run before.** `send.rs:183-195` writes this run's number only. The order is heard (`Foreign{start: 6, n: 5}`), the cancel goes for `r7-5`. A second `Writer` with the old number is a trap: its reply `x5` comes out as `Cancelled` for this run's own number 5, which rests. *A cancel by the whole `ClientId`, with a letter of its own; an entry left by a crash fills without a stop.*
4. **Unknown execution taken for a refusal.** `hear.rs:424-428` looks at the status only when there is no code. `{"id":"n5","status":408,"error":{"code":-1}}` and `503` with code 0 and G's own text «Unknown error, please check your request or try again later» → `Rejected`, dead. `{"id":"n5","status":408}` → `Broken`, the order's number lost. G: 408 = no answer from the backend in time; 503 «Unknown error» = «execution status UNKNOWN»; which code the WebSocket puts there is not written. *408 and 5xx with a code not in the table → `Ask`; -1001 and -1008 are failures by G.* Also `NEW` heard, then -1001 to the place → `Rejected`: `die` (`hear.rs:240`) does not ask whether the order was accepted.
5. **Contracts with Chinese names cannot be written.** `Symbol::new` (`lib.rs:39-46`) refuses them (`币安人生USDT`, `龙虾USDT`, 5 in the store), while the live feed takes every `TRADING` contract and the lots of version 4 hold such coins (`龙虾USDT`: 13 in `tk1125-verifier-2026-12-29-site-6ms.md`). Skipped at the start, they shift every later `Coin` of `Coins::new` - **an order for another coin**; left in, the send fails. L (2025-10-09): over REST they must be percent-coded; for the WebSocket nothing is written. `wire.md` is silent. *Simplest: not traded, by name, in the core's own table; their $ are not counted.*
6. **An older state after the death.** `hear.rs:512-528` tells `State{open: true}` after `Cancelled` was told (U: queries may lag). A status that is missing or unknown is «open» too, and `Accepted` at a place, against the file's own first lines («cannot be read whole … `Broken`»); an event with an unknown `x` is silent.
7. **A fill can be lost in one millisecond.** `hear.rs:289`: a trade of the list with the stamp of the state's `updateTime` is «held» even when the state had fewer coins. Sample: state 0.040, then a second trade of 0.040 of that ms → nothing. Only after a gap, only until the next question.
8. **Silent refusals of the start.** `hear.rs:433-435`: logon -4056, listen key -1001, positions -1007 → nothing is heard at all. The caller needs a word, or its own timer.

## What holds

- **Bytes.** 20 000 random orders, 8 pairs of steps (price 0.1, 1, 5, 0.05, 0.00002, 0.00001, 0.00000001; coins 0.001, 0.1, 1, 5, 10, 1 000), read back outside Rust: long opens `BUY`, closes `SELL`, short the other way, `positionSide` the position's, no `reduceOnly` (C: must / cannot in hedge mode); `GTX` for the entry only, `GTC` for the take and the stop's limit, market without price and life; values equal, on the step, with the step's decimals; HMAC over the sorted query computed again. Decimals are strings, `timestamp` a number (W). A number off the step is not sent.
- **Ids**: at most 32 of 36 letters, all allowed; a restart in another second never repeats one.
- **Two roads**: every interleaving of `NEW`, two fills, `CANCELED` with the place's and the cancel's reply, each absent, once or twice, and a question's reply of any age at any place: 317 115 runs, at most one `Accepted`, one death, each fill once, the coins add up. The stamp is the event's `T`, the reply's `updateTime`; an error has the caller's time, as the page says.
- **Trades**: after 20 000 fills the last 1 000 asked again: none told twice. `State` takes `executedQty`, `origQty` less it, `avgPrice` cut to 1e-8.
- **Broken bytes**: all 1 115 788 single cuts of the 13 samples and 3 000 000 random cuts, flips and joins: no panic; a cut head or tail never tells anything. A cut out of the middle that leaves whole JSON can tell another number (315 inside one number, 10 590 by joining two places, 10 422 of them positions); a frame under TLS cannot lose its middle, so this is a limit of any reader.
- **Limits**: an exit always passes and goes before an entry of the same event; entries stop at 240 in 10 s / 960 in 1 min, exits counted in. At the exchange's own limit an exit is refused (-1015) and the core sends it again every 50 ms with no growing pause; G bans the address for going on after 429.
- `session.logon` takes Ed25519 only: W, «Only Ed25519 keys are supported for this feature».

## The codes' table

Right by E and G: -5022, -2011, -2013, -1000, -1006, -1007, -4116, -1001 and -1008 at a place, -1021, -1022, -2014, -2015, -2018, -2019, -4061, -1003, -2022, -4131, -4164. -1008 spares a hedge-mode close by name (G: `LONG+SELL`, `SHORT+BUY`). Unequal: -4400 stops the bot, its likes do not (-4087, -4088, -4189, -4192, -4401, -2023, -2017, -1002): entries are refused one by one, no money. The rows say «this request's own» also for a cancel and a question: points 1 and 2.

## Texts

- `limits.rs:1-2` says a cancel is not counted; `wire.md`, open point 7, says it is not known. Neither says what the core is told when an entry is held: `take` gives only `false`, the lot then waits its second and three cancels.
- `wire.md` does not name `TRADE_LITE`: U calls it faster than `ORDER_TRADE_UPDATE`; it carries our id, the trade's id, price, coins and maker (C), and `hear.rs:174` drops it. A lever for the news of a fill; how much faster: not measured.
- Speed again (srv, load 4.8): order's text 0.38 | 0.96 µs, HMAC 2.4 | 5.2, Ed25519 56 | 116, place's reply 4.5 | 15, stream `NEW` 3.0 | 9.7. The page's 0.8 µs is not too good.

**Not checked:** anything on an account; the reference pages of `order.*` (they do not render: C instead); Ed25519 signatures by a second program; the core's coming arms for `State` and `Unknown`.

Scope vs owner words: «Если готов писать бота то начинай» - the mouth alone, no socket, no key; nothing beyond it found.
Speed first: reading first, then one release build (34 s) and all probes at once (12 s) on srv; CI not repeated.

NOT READY t3/tk1129-wire 8313ed075cbe404b1632ee757ea7cec5b0862953
