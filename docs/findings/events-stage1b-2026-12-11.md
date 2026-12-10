# TK-985 stage 1b — market-wide liquidation clusters on 544 coins, November 2025 (pilot)

11.12.2026. Protocol PS-1353 + amendment 1 PS-1354 (+ critic notes of rounds 15–21), written before the run; code `tools/p42/tk985/s1b.py` (`b`, `read`), `s1b_per100.py` (descriptive slices, after the read). Tables: [kb/task/TK-985/data/s1b.md](../../kb/task/TK-985/data/s1b.md) (the prereg tables), [kb/task/TK-985/data/s1b-per100.md](../../kb/task/TK-985/data/s1b-per100.md) («of 100 events N»).

## 1. Result in two lines

- **By the pre-registered rule (b) is positive**: at 5 min after the start and after the end of a long-liquidation cluster the price is lower than at the coin's own matched quiet moments — 78–79 % of 358–368 coins, per-coin median +13,8 / +12,9 bps, Holm p ≤ 6e-28, 30 of 30 days the same side. 60 s fails the 5-bps floor (+4,6 / +4,4).
- **But the price itself does not fall after the cluster.** Event return at 5 min: mean +0,5 … +0,9 bps (median −1,2 … −2,6), of 100 events 42–43 fall by more than the 6,3-bps cost scale and 45–47 RISE by more than it. The «effect» is that the matched quiet moments (same coin, same prior 1-min and 5-min move) bounce +15 … +18 bps in 5 min and the cluster events do not. A short entered at the cluster earns ≈ 0 before costs.

## 2. Of 100 events (primary line, events with a matched moment; + = price down; descriptive, after the read)

| anchor | h | events · coins | of 100 events: price down | of 100 matched: down (base) | of 100: effect > 0 | of 100: effect > 6,3 bps | mean / median effect bps | mean event return / mean matched bps | median event return | of 100: raw down > 6,3 / up > 6,3 |
|---|---|---|---|---|---|---|---|---|---|---|
| end | 5 min | 35 619 · 444 | 49 | 30 | 58 | 53 | +16,3 / +10,5 | +0,9 / −15,4 | −1,2 | 43 / 45 |
| start | 5 min | 34 303 · 428 | 47 | 27 | 58 | 53 | +18,8 / +10,5 | +0,5 / −18,3 | −2,6 | 42 / 47 |
| end | 1 min | 36 448 · 456 | 49 | 36 | 56 | 45 | +5,1 / +3,1 | +0,2 / −4,9 | 0,0 | 38 / 38 |
| start | 1 min | 35 247 · 440 | 46 | 34 | 54 | 44 | +6,6 / +2,7 | +0,4 / −6,2 | −1,6 | 36 / 42 |

Base = of 100 events, N whose matched mean (mean of ≤ 5 quiet moments of the same coin) is down — a mean, not one moment. Cost scale 6,3 bps = 2 × 3,15 (taker round trip), a scale, not a net result: no slippage, no latency, no queue.

## 3. Slices of the 5-min effect (per-coin share > 0, median per-coin bps; full table in the per100 file)

| slice | start | end |
|---|---|---|
| all (coins ≥ 3 ep.) | 78 % · +13,8 (358) | 79 % · +12,9 (368) |
| outside market minutes (< 5 coins with the same kind of anchor in the minute; 42 % of the matched events) | 75 % · +19,7 | 84 % · +20,5 |
| inside market minutes | 75 % · +13,7 | 71 % · +10,8 |
| the 10 % of coins with the most episodes (54) | 98 % · +20,0 | 98 % · +15,4 |
| the other 90 % of coins | 75 % · +12,2 | 76 % · +12,1 |
| days 1–7 / 8–14 / 15–21 / 22–28 / 29–30 | 77 / 76 / 73 / 67 / 69 % | 78 / 78 / 70 / 74 / 77 % |
| prior 1-min move down / up | 78 % · +13,7 / 64 % · +9,4 | 80 % · +14,4 / 66 % · +6,8 |

Without the matching: second line (volatility only) passes at 1 min start and both 5-min cells (start 89 % of 509 coins, +19,5 bps); last-trade price instead of the quasi-mid passes both 5-min cells. Forward clock (anchor 1 s later): 1 min and 5 min unchanged (+4,6 / +14,5). Market episodes (≥ 5 coins start in one UTC minute) hold 56 % of 91 129 episodes; the market-minute view (one effect per minute) is 62–64 % > 0 at 5 min. Max day share 6,5 %.

## 4. What one month and one definition can and cannot say

- Can: for 544 coins in 11.2025 and the definition «≥ 3 long-liquidation prints in 60 s, or the 60-s notional ≥ the coin's 95th percentile of its non-zero minutes of the prior 7 days», the post-cluster 5 minutes differ from the same coin's quiet moments with the same prior move by +13…+19 bps in the continuation direction, across coins, days, market and idiosyncratic moments.
- Cannot: say that price continues down after a cluster (it does not: ≈ 0 raw), that a short at the cluster has an edge (≈ 0 before cost), or anything about the 59 % of start anchors with no matched moment — the large flushes (highest third of prior 1-min moves: 5 796 of 23 925 matched); any other month (11.2025 was a falling month; the 10.10.2025 cascade is outside); detection in the 1–2 s the event is fastest; any size or queue effect (no order book).
- By construction (to check): the matched quiet moments carry a +15…+18 bps bounce in 5 min after an equally sharp prior move. The comparison is «cluster events do not bounce» against «quiet drops bounce», not «clusters push the price down». Whether the control bounce is a property of the coins in November 2025 or of the matching is a question for the critic.

## 5. Reading by the four cells (В-264)

Claim = «positive: the reaction to a long-liquidation cluster differs from the matched quiet moments». The rule fires (true+ if the difference is the forced flow itself; false+ if it is the control bounce, the one falling month, or the mild 41 %). Not a claim: «there is money after a cluster» — the raw return says no. Next stage by the protocol: a positive part names the event for stages 2–4; the money question (what to do with «no bounce» — hold a short through a cluster, not exit at a bounce) stays open and is a different test (the engine's own trades inside a cluster = stage 1b (a), where the count is 11 of 616).
