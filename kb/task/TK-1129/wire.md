# TK-1129: the bot's mouth (`bot/wire/`) - what the exchange's documentation says, and what it leaves open

Read 31.12.2026. No request went to the exchange's API; nothing here was tried on an account.

Sources: **G** [general-info](https://developers.binance.com/en/docs/products/derivatives-trading-usds-futures/general-info.md), **W** [websocket-api-general-info](https://developers.binance.com/en/docs/products/derivatives-trading-usds-futures/websocket-api-general-info.md), **U** [user-data-streams](https://developers.binance.com/en/docs/products/derivatives-trading-usds-futures/user-data-streams.md), **E** [error-code](https://developers.binance.com/en/docs/products/derivatives-trading-usds-futures/error-code.md). The reference pages of `order.place` / `cancel` / `status` ([catalog](https://developers.binance.com/en/docs/catalog/core-trading-derivatives-trading-usd-s-m-futures/api/ws-api/trade)) and of the stream's schemas do not render without a browser: fields and reply samples are from **C** [binance-connector-rust](https://github.com/binance/binance-connector-rust/tree/c865435/src/derivatives_trading_usds_futures) (generated, 17.12.2026), the two stream samples from the documentation's text as [go-binance's tests](https://github.com/adshao/go-binance/blob/master/v2/futures/websocket_service_test.go) copy it.

## What holds

- Orders: `wss://ws-fapi.binance.com/ws-fapi/v1`, JSON `{id, method, params}`; the reply echoes `id`. A connection lives 24 h; a ping every 3 min, no pong in 10 min drops it (W).
- `session.logon` then no `apiKey` / `signature` in requests; **Ed25519 keys only** (W). Signed one by one: parameters sorted by name, `a=1&b=2`, HMAC-SHA256 in hex (W, G). `timestamp` stays in every signed-kind request.
- `order.place`: `symbol, side, type, quantity, price, timeInForce (GTX = post only), positionSide, newClientOrderId` (`^[\.A-Z\:/a-z0-9_-]{1,36}$`). Hedge mode: `positionSide` must be sent, `reduceOnly` cannot be (C). Cancel and status take `origClientOrderId` (C).
- **The account's events do not come over the WebSocket API.** `userDataStream.start` / `ping` there gives a `listenKey` (60 min, a second `start` prolongs it); events come at `wss://fstream.binance.com/private/ws/<listenKey>` (U). Events of one type on one connection are strictly ordered by `T`; a connection lives 24 h (U).
- `ORDER_TRADE_UPDATE`: `x` = NEW, CANCELED, CALCULATED, EXPIRED, TRADE, AMENDMENT; `t` trade id, `l` / `L` this trade, `z` filled in all, `T` the trade's time (U, C). `ACCOUNT_UPDATE` lists only positions that changed (`s, pa, ps`); none for unfilled or cancelled orders (U).
- Open orders and trades are REST only: `GET /fapi/v1/openOrders`, `/fapi/v1/userTrades` (by `symbol`, `fromId`; names the exchange's `orderId`, not ours), `/fapi/v3/positionRisk` (C).
- Limits: `ORDERS` **300 in 10 s and 1 200 in 1 min** per account, shared by REST and WebSocket (W; numbers: replies' `rateLimits` in C, [FAQ](https://www.binance.com/en/support/faq/281596e222414cdd9051664ea621cdc3); the account's own are in `exchangeInfo`). Request weight is per IP, separate from REST's. At most 5 ping/pong frames a second (W).
- **`-2013` right after a send**: the documentation gives no bound. U and G only say REST queries may lag "under volatile market conditions"; users report a freshly placed order [not found for a while](https://dev.binance.vision/t/big-delay-in-db-binance-after-creating-order-and-get-info/1086). So one `-2013` says «not yet or never», never «dead».
- Unknown execution: HTTP 503 «Unknown error», `-1006`, `-1007`: it may have been carried out; query before sending again (G, E).

## Codes (`bot/wire/src/codes.rs`)

| code | the bot | reason |
|---|---|---|
| -5022 | `Refused` | post only would have taken |
| -2011 at a cancel (-2013 too) | `Rejected{code}` = gone | filled, cancelled or never there: the core asks |
| -2013 at a question | `Unknown` | not found, or not yet |
| -1000, -1006, -1007, 5xx without a code, -4116 (our id is there already) | no answer, `Heard::Ask` | carried out or not is unknown |
| -2018, -2019 | `Rejected` + **stop** | 500 $ are inside the deposit: margin gone means the account is not as assumed |
| -4061 | `Rejected` + **stop** | account not in hedge mode |
| -1021 | `Rejected` + **stop** | our clock is outside the window: exits fail too, a man must see |
| -1022, -2014, -2015 | `Rejected` + **stop** | signature, key, IP or permission |
| -1003, -4400 | `Rejected` + **stop** | ban, or the account's trading restricted |
| -1001, -1008, -1015, -2010, -2020, -2022, -2025, -4004, -4014, -4023, -4131, -4164, any other | `Rejected{code}` | this request's own; -1008 spares reducing orders; -4131 price band, -4164 under 5 $ |

## Choices of the crate

- Ids: `r<start>-<n>` (`start` = the run's number, seconds of its start; `n` = `OrderId`). Request ids `n|x|q<n>`, so an error's reply finds its order.
- Fills come from trades only (stream `TRADE` by trade id, or `userTrades` after a gap). `order.status` / open orders give `State`; trades it holds are not told again.
- An error's reply carries no exchange stamp: the caller's time stands in.
- Our limiter holds entries at 240 / 960 (four fifths); exits, cancels and questions always pass and go first.
- After a gap: trades (`fromId`), open orders, `order.status` for our orders not in that list, positions.

## Open: for the first live send (10)

1. A `GTX` that would take: `-5022` in the reply only, or also (instead) an `EXPIRED` event? Both are read.
2. Does a hedge-mode close under 5 $ pass? E exempts «reduce only» from -4164, and hedge mode cannot send it.
3. A close larger than the position (the stop before the fill's news): `-2022`, cut to the position, or expired?
4. How long after a send can `order.status` still answer `-2013`? Measure it; the core's repair needs the number.
5. Can a `TRADE` arrive after the order's `CANCELED` event, or after the cancel's reply? (Read either way.)
6. Is `updateTime` of the `order.place` ACK the engine's acceptance time (the entry's 1 s runs from it)?
7. The account's real limits (`exchangeInfo.rateLimits`) and whether a cancel adds to `ORDERS`.
8. `recvWindow`: left at 5 000; how far is our clock, is a shorter window wanted?
9. `/private/ws/<listenKey>`: events bare (assumed) or wrapped in `{stream, data}`?
10. A market close outside the price band: `-4131` in the reply, or `EXPIRED` with coins left?

**Before (b), not a send**: the logged-on session needs an **Ed25519** API key; with the system's HMAC key every order is signed (p50 2.0 µs against 0.8 µs, below).

## Speed (srv, release, loaded by other work: load 6.5; `tests/speed.rs`, `--ignored`)

| what | p50 | p99 |
|---|---|---|
| order's text, logged-on session | 0.8 µs | 2.9 µs |
| order's text, HMAC signed | 2.0 µs | 5.4 µs |
| order's text, Ed25519 signed | 47 µs | 86 µs |
| reply of `order.place` → `Accepted` | 3.1 µs | 11 µs |
| stream `NEW` → nothing or `Accepted` | 2.1 µs | 8.2 µs |
| `ACCOUNT_UPDATE` → two positions | 5.5 µs | 12 µs |

The clock alone costs 0.08 µs. The loopback line (act → a local socket → reply → `Answer`) read 21 | 81 µs in one run and 73 | 850 µs in the next: it times the loaded machine's wake-ups, not this code.
