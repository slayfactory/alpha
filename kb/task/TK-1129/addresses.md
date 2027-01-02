# TK-1129: which address or which connection is the quickest

Owner: «над посмотреть сколько реально очередь задержки и все прочее и вытащить попробовать максимальный профил» · «раз мы делаем
супер бота то давай выжимать максимум» · «3 - да мощности пока не наращиваем».

## The best working choice

**Feed: open 12 price connections with 10 coins, after 2 min keep the best 2, subscribe them to the rest.** Against two connections
taken as they come (what the bot holds): **0.08 ms earlier on all prints, 0.16 ms on prints of a blow** (mean of the first copy).
**Order road: hold the quickest of a dozen `ws-fapi` connections by `ping`**: 0.09 ms less round trip, about 0.04 ms one way (model).

| $ a year (model: measured ms × the rates per ms) | ms | V4 \| C, from 294 | V4 \| C, from 660 |
|---|---|---|---|
| feed, open 12 keep 2 (blow gain; all prints) | 0.16 (0.08) | 69 \| 172 (33 \| 83) | 105 \| 265 (50 \| 127) |
| feed, open 8 keep 2 | 0.12 (0.06) | 51 \| 128 | 78 \| 197 |
| order road | 0.04 | 18 \| 45 | 28 \| 70 |

The caveat that changes the decision: one 15-minute run (2 January 2027, 03:53 - 04:08 UTC, Tokyo), 10 coins a connection. Whether a
connection stays quick with all the bot's coins and over a day is not measured. The thesis (0.2 - 0.5 ms all day) is not reached:
connections differ by up to 0.24 ms in the middle, and a choice holds 0.06 - 0.22 ms.

## The feed (measured; `addresses/feed.md`)

22 connections: all 16 addresses the name gave, three more to two of them; TURBO SKYAI RIVER VVV ENA SOL FARTCOIN TAO 1000PEPE NEAR;
106 028 prints heard by all, 28 407 of a blow (20 and more of the coin in 24 ms); no reconnect. Mean ms after the earliest of 22,
chosen on the first 2 min, counted on the other 13 (500 random draws):

| held | all prints | blow |
|---|---|---|
| any 2 (the bot today) | 0.273 | 0.584 |
| open 8, keep 2 · open 12, keep 2 | 0.210 · 0.195 | 0.463 · 0.421 |
| the best 2 of all 22 | 0.169 | 0.359 |
| any 3 · open 8, keep 3 | 0.198 · 0.154 | 0.427 · 0.339 |
| any 4 · any 6 | 0.153 · 0.107 | 0.335 · 0.223 |
| the best 1 | 0.340 | 0.709 |

- One chosen line is worse than two unchosen: keep two. More lines held gain more, but each is a full feed for the engine to parse
  (its cost in a burst is not measured; not proposed, «мощности пока не наращиваем»).
- **A connection's lottery, not an address.** p50 over the 16 addresses 0.085 - 0.324; four connections of one address 0.090 - 0.248
  (13.114.224.65) and 0.117 - 0.248 (13.197.44.212).
- It holds within the run: each connection's p50 moved by 0.023 ms at most from the first 5 minutes to the last 5.

## The order road (measured; `addresses/order.md`)

4 addresses × 3 connections, `ping` only, 133 requests a minute, about 167 a connection. p50 round trip 0.58 - 0.82, mean over
connections 0.666. 13.196.136.177 is quick on all three (0.580 - 0.589) in each 5 minutes; the other three addresses mix 0.61 and
0.71 - 0.82. So partly the address, partly the connection. `ping` is the gateway's own answer: `order.place` was not timed.

## What the live record already says (srv, `lines-2027-01-0[12].tsv`, measured)

26 102 seconds with both lines, under 3 000 prints; `late_p50_ms` of one address less the other's (its buckets are about 0.13 ms wide):

| pair | seconds | q1 / middle / q3 | hours (300 s and more) |
|---|---|---|---|
| 13.114.73.122 − 57.183.63.121 | 12 315 | −0.13 / −0.12 / −0.06 | 4 of 4 below 0 (−0.13 … −0.09) |
| 35.79.185.239 − 54.95.247.232 | 13 499 | −0.13 / −0.07 / 0.00 | 5 of 5 below 0 (−0.12 … −0.07) |

Steady over hours, but in both the earlier address is line 1 (our coins) and the later is line 0 (every contract): the record does
not part the address from the coin set.

## The smallest change in the bot (not made)

1. At the start and at a reconnect: open N = 12 price connections with 10 coins of middle turnover.
2. For 2 min count, per connection, the mean of (arrival − the earliest arrival of the same trade id), kernel stamps.
3. Keep the 2 best (1 at a reconnect, beside the one that lives), close the rest, subscribe the kept ones to the other coins.
4. The order connection: the same with `ping`, keep the least p50.

Step 3 rests on an assumption the next probe should test: quickness stays with the connection after it takes all the coins.

## Load on the live machine

`bot/live/src/bin/addr-probe.rs`, core 1, `nice 19`, `/root/addr/`, no key, nothing under `/home/bot` written. Feed 2.9 % of a core,
order 0.65 %. The bot's `inside_p99_us` was 150 - 340 before, 260 - 570 during (the top with a burst of prints at 04:00): the guard
(1 000, three minutes) never fired. The exchange's count of our weight: 146 a minute at most. Files: srv `/data/tk1129-addr/`.
