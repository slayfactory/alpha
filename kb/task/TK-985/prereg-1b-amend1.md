# TK-985 stage 1b — amendment 1 to PS-1353 (critic round 15, FIX 9 items) — written 11.12.2026 BEFORE any number of it is computed

Replaces the named parts of `prereg-1b.md` (PS-1353); everything not named stays. No code is run before the critic re-checks this text.

## 1. Anchors are detection seconds (item 1, part b)

- **start** = the second at which the cluster condition (§5 below) FIRST holds on the coin (the second of the 3rd print inside a 60-s window, or the second the 60-s notional first reaches the percentile) — not the first print of the window.
- **end** = t₁ + 30 s, the second at which 30 s with no long liquidation of the coin have just passed since the last print t₁ (the moment the end is knowable). Episodes: a new episode needs ≥ 5 min since the previous end anchor.
- Returns run from the price at the anchor second to the price at anchor + h; nothing before the anchor is in the return.

## 2. Matched moments (item 2, part b)

Two lines; the **primary** line is the prior-return match, the volatility-only line is read beside it.

- **Primary (prior-return + volatility):** a quiet moment of the same coin (other days, no episode within ± 15 min, readable ± 15 min) whose prior 1-min return and prior 5-min return (quasi-mid, §3) both have the same sign as the event's and each lies within ± 25 % (or ± 2 bps, whichever is larger) of the event's; the same UTC hour first, and if fewer than 5 candidates then any hour; then ranked by closeness of the prior-15-min volatility (sd of 1-s log returns of the quasi-mid) within ± 25 %; up to 5 per event.
- **Second line (volatility only):** the PS-1353 match (same hour, prior-15-min volatility ± 25 %), up to 5.
- Effect of an event = its return − the mean of its matched returns, per line. An event with no match in a line is dropped from that line (count printed).

## 3. Price (item 3, part b)

Price at a second = the **quasi-mid** = (the last taker-buy trade price + the last taker-sell trade price) ÷ 2, both from the last 5 s ending at that second; if either side has no trade in the 5 s the second is «no data» and the event or control is left out of that horizon. A horizon whose price second is «no data» is «no data», never 0. Sensitivity (second table): the last trade price (as in PS-1353). Prior returns (§2) and volatility use the same quasi-mid. Needs per-second last-buy / last-sell prices: a new array pair in the (b) bar builder (tick store → per second `lastbuy`, `lastsell`).

## 4. Coins are not independent (item 4, part b)

Positive additionally needs the **day view**: per-day mean effect (the mean of the episode effects of that UTC day; days with ≥ 5 episodes), ≥ 60 % of those days in the same direction as the coin-view median, and the day-level sign test p < 0,05 (not Holm: it is a requirement beside the Holm one). Printed: market episodes = UTC minutes in which ≥ 5 coins start an episode, their count and the share of all episodes inside them; the read is repeated with one effect per such market minute (the mean over its coins) as a sensitivity line. The max-day-share rule of PS-1353 stays (> 25 % → repeat without that day).

## 5. Cluster definition (item 5, parts a and b)

Replaces the percentile clause of PS-1353 §0. **Cluster = ≥ 3 prints of the coin's liquidations (side per part) inside a 60-s window, OR the 60-s notional ≥ the coin's 95th percentile of NON-ZERO per-UTC-minute notional over the prior 7 days (≥ 20 non-zero minutes, otherwise the print clause alone)**; «any print» is not a clause. The 7-day history is read from the CHD hour files before the anchor (per coin, per day, cached); a day-hour without a file inside the 7 days is not counted (≥ 5 of the 7 days must be readable, else the print clause alone and the coin is flagged). Print counts: the per-second print count column; where a second holds several prints it counts all.

## 6. Part (a): second matched set, lead time (item 6)

- **Set 1 (age only)** as PS-1353 §1. **Set 2 (age + path):** same age AND the adverse excursion at the window start — (price at [anchor − 300 s] − entry price) ÷ entry price in bps, 0 when that second is before the entry — within ± 25 bps of the stop's. (a) is read positive on **set 2**; set 1 is printed beside. A stop with < 5 matched trades in set 2 is dropped from set 2 (count printed).
- Lead time of an event = anchor − the first second inside the window at which the event condition holds; printed per event and period: quartiles over the stops with the event, and the share of the stops with a lead ≥ 60 s.

## 7. Statistic of (a) (item 7)

One-sided p of Σ x_i against the Poisson-binomial with probabilities m_i: **exact** (dynamic programme) when Σ m_i < 5, otherwise the normal z of PS-1353 (both printed). (a) positive = one-sided p ≤ 0,025 AND ratio ≥ 1,5 in both periods, on set 2. Counts printed per event and period: stops, distinct UTC days of the stops, and for event B the distinct BTC minutes of the anchors; a sensitivity line collapses stops that share a BTC minute (B) or a day into one record (mean x, mean m).

## 8. Reading of a negative (item 8)

PS-1353 §3 is replaced: **both negative → «not shown at this resolution» (one definition, one month, 1-s bars, ≤ 1 print per second, no mark price)**. It is not a closure of the direction: the result and the false-minus list of §3 go to the coordinator, who decides the next step. Either positive → priority for stages 2–4 as before.

## 9. The tests of (b) (item 9)

Four **two-sided** tests: {start, end} × {1 min, 5 min}, each a sign test over coins (coins with ≥ 3 episodes) of the per-coin mean effect on the primary line; Holm over these 4. Continuation and reversal are the sign of the same test (+ = price down after the anchor). Positive = Holm p < 0,05 AND ≥ 60 % of coins in the direction of the median AND |median per-coin effect| ≥ 5 bps AND the day view of §4. Other horizons, the second line and the last-trade sensitivity are description.
