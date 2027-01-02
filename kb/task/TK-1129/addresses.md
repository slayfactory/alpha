# TK-1129: which address or which connection is the quickest

Owner: «вытащить попробовать максимальный профил» · «давай выжимать максимум» · «3 - да мощности пока не наращиваем».
## The best working choice

**Feed: open 12 price connections with 10 coins, after 2 min keep the best 2, subscribe them to the rest.** Against two connections
taken as they come (what the bot holds): **0.08 ms earlier on all prints, 0.16 ms on prints of a blow** (mean of the first copy).
**Order road: hold the quickest of a dozen `ws-fapi` connections by `ping`**: 0.09 ms less round trip, about 0.04 ms one way (model).

| $ a year (model: measured ms × the rates per ms; from 660: 919 \| 1 798 $ a ms, `money-by-ms/rows-660.tsv`, year, `ms3-lim-*+to29` less `hm-lim-*+to29`) | ms | V4 \| C, from 294 | V4 \| C, from 660 |
|---|---|---|---|
| feed, open 12 keep 2 (blow gain; all prints) | 0.16 (0.08) | 69 \| 172 (33 \| 83) | 150 \| 293 (72 \| 140) |
| order road | 0.04 | 18 \| 45 | 39 \| 76 |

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
| any 3 · open 8, keep 3 · any 4 | 0.198 · 0.154 · 0.153 | 0.427 · 0.339 · 0.335 |

- One chosen line is worse than two unchosen: keep two. More held lines gain more, but each is a full feed for the engine to parse (cost
  not measured; not proposed, «мощности пока не наращиваем»).
- **A connection's lottery, not an address**: p50 over 16 addresses 0.085 - 0.324; four connections of one address 0.090 - 0.248
  (13.114.224.65) and 0.117 - 0.248 (13.197.44.212). Each connection's p50 moved 0.023 ms at most from the first 5 minutes to the last 5.

## The order road (measured; `addresses/order.md`)

4 addresses × 3 connections, `ping` only, 133 requests a minute, about 167 a connection. p50 round trip 0.58 - 0.82, mean over
connections 0.666. 13.196.136.177 is quick on all three (0.580 - 0.589) in each 5 minutes; the other three addresses mix 0.61 and
0.71 - 0.82. So partly the address, partly the connection. `ping` is the gateway's own answer: `order.place` was not timed.

## What the live record already says (srv, `lines-2027-01-0[12].tsv`, measured)

26 102 seconds with both lines, under 3 000 prints; `late_p50_ms`, one address less the other (buckets ≈ 0.13 ms), q1 / middle / q3:
13.114.73.122 − 57.183.63.121, 12 315 s: −0.13 / −0.12 / −0.06, below 0 in 4 hours of 4; 35.79.185.239 − 54.95.247.232, 13 499 s:
−0.13 / −0.07 / 0.00, below 0 in 5 of 5. Steady, but the earlier one is always line 1 (our coins), the later line 0 (every contract):
the record does not part the address from the coin set.

## The smallest change in the bot (not made)

At the start and at a reconnect open 12 price connections with 10 coins of middle turnover; for 2 min take each one's mean of (arrival − earliest
arrival of the trade id, kernel stamps); keep the quickest, then the one that adds most beside it (least mean of the two lines' first copy: the measured
rule, not the two best means; 1 beside a living one), subscribe the kept to the other coins. Orders: `ping`, least p50. Next: does it stay quick with all coins?

## Load on the live machine

`bot/live/src/bin/addr-probe.rs`, core 1, `nice 19`, `/root/addr/`, no key, nothing under `/home/bot` written. Feed 2.9 % of a core,
order 0.65 %. The bot's `inside_p99_us` was 150 - 340 before, 260 - 570 during (the top with a burst of prints at 04:00): the guard
(1 000, three minutes) never fired. The exchange's count of our weight: 146 a minute at most. Files: srv `/data/tk1129-addr/`.
