# TK-1125 latency 4 / 3 / 2 ms and the message limit: critic reading of the prereg (2026-12-19)

Read: `kb/task/TK-1125/latency-msgs-prereg.md` on `t3/ab3231f6` @ 8f3f54c8a (with `git show`), the gap rows 12 and 14 of `.claude/handoff-archive/tk1125-gap-list-2026-12-18.md`, and the code at the same commit: `src/wickentry/scan.rs`, `src/wickentry/run.rs`, `src/wickentry/grid.rs`, `src/wickwalk/run.rs`, `src/wickwalk/kernel.rs` and `src/wickwalk/blocknull.rs`. One count was made on srv from the stored L4 fills (finding 1). Owner words: «титровать до 2 мс»; «лимиток сколько угодно много»; «ага в целом ускоряйся».

## Verdict: FIX

The run plan, the gate and the "nothing read before the gate" order are sound. The latency half has a bar that cannot see the effect: measured, the fills that latency can touch are about 0.2 % of the fills, on 0 – 4 coins a part. The mechanism text is wrong in one direction. The message half's headline column, its venue and the "upper bound" of two of the five layers are not right as written. All items are text and design fixes; none needs a run to settle except the cheap pre-count of item 1.

## Findings

1. **Per coin, the latency bar is blind by construction. This is measured, not a guess.** In the stored L4 fills I took the fill print's offset inside its grid second, u = (t_in − phase) mod 1000 ms. Moving from 4 ms to 2 ms re-assigns the prints at u ∈ [2, 4) ms from the old order to the new one. At L3 it is u ∈ [3, 4).
   - Month A: 25 of 11 987 fills (0.21 %) over the 8 parts, 1 – 6 a part, on 1 – 4 coins a part.
   - Month B: 14 of 9 724 fills (0.14 %), 0 – 4 a part, on 0 – 3 coins a part.
   - Uniform would give about 24 (A) and 19 (B) per 2-ms window. The control window u ∈ [100, 102) holds 29 (A) and 4 (B), and u ∈ [4, 6) holds 35 (A) and 26 (B). That is within a factor of about 1.5 of uniform near the boundary, with no large cluster that would enlarge the effect.
   - The gained fills (prints in [2, 4) ms that reach the new level but not the old one) are not in the L4 files. By the same uniformity they are of the same order.
   - So per coin, the expected number of changed fills is ≪ 1 a part. The sign rule (b) needs 7 of 8 parts, and it counts a part with Δ = 0 as disagreeing, so almost no coin can pass it. H1 («≥ 10 coins in each month») is not reachable: LAT-FEW / LAT-NONE is fixed before the run.
   - The dumb rule of § 9 (fewer than 10 coins with a changed fill → «blind») does not save it. Twelve coins with one changed fill each would read as LAT-NONE, not blind.
   - FIX:
     - (a) Print this pre-count in the prereg (step 0, from the stored files: done above; the executor re-derives it in Rust).
     - (b) Make the per-coin result a table of changed events: per coin, the list of changed fills (gained / lost / re-priced, entry or exit side, part, time) and their money in % of the coin's capital, summed over the 8 parts and over the two months separately.
     - (c) Label a coin «blind» when it has fewer than N distinct changed events in a month (N written now, e.g. 5). Read H1 only on the coins that are not blind, and print their count first. If that count is < 10, H1 is «blind», whatever the moves.
     - (d) Keep the paired bar as a side column.

2. **The 8 parts are neither 8 independent samples nor "the same events".** § 7 says «the SAME market events». For this effect that is wrong: a print sits in the first 2 – 4 ms of a second at only one phase, because the phases are 250 ms apart. The parts that share a print are only the two bases at the same phase (r3-phX and r2-phX). The measured per-part counts pair by phase (ph500: 1 and 1 in A, 0 and 0 in B; ph0: 6 and 3). The latency effect therefore has about 4 independent groups, not 8. Inside a part, one changed fill also cascades: the rung's next entry and the exit of the changed position move, so k counted on fills over-counts the root events.
   - FIX: count distinct root events (the first changed fill of a chain; the downstream changes are booked to it) and state the number of phase groups (4). The SE of (c) is over 8 parts of which pairs are not independent: either compute it over the 4 phase groups (the mean of each pair), or keep it labelled «8 parts, 4 independent groups». A coin with sd = 0 passing (c) is not acceptable when its Δ comes from one root event: tie it to the event count of item 1.

3. **The mechanism text is wrong in one direction; latency enters on both ends of the order.** In the code, decisions (y, centre, sigma, selector, gate) are on the lat-0 grid (`run.rs:364, 370`). The fill scan uses `second_arrays(…, LAT, …)` (`run.rs:399`) and `sec_of = (t − lat − w0) div STEP` (`scan.rs:86`). So the order of second s is live on [s + lat, s + 1 s + lat): **the place delay and the cancel / re-peg delay are both `lat`**.
   - § 1 says a print in the first `lat` ms is «a fill at 2 or 3 ms and a miss at 4 ms». At 4 ms that print is not a miss: it is scanned against the order of s − 1 at the old level. So a lower latency also removes fills of the stale order (tail), and these can be adverse fills. MOVES-DOWN is a real outcome, not noise.
   - In the walker, `lat` also delays the maker exit and the taker triggers (`kernel.rs:749, 850, 866, 1023, 1091, 1162`) and the gate's view (`coin.rs` `verdict`: `apply(t_ms − lat)`).
   - FIX: rewrite the § 1 / § 3 mechanism as head (new order earlier), tail (old order cancelled earlier) and exit (exit arrives earlier). Classify every changed fill by these three in the mechanism check of § 7. Print the money per class per coin.
   - `blocknull.rs:184` also uses `LAT` and is not in the § 6 list of sites. Name it, or state that `--lat` reaches it too, so no module silently stays at 4.

4. **Arrival-crossing fills are credited as maker fills; latency changes their number.** The skip test «the last print before the second is already through the level» reads `gy` at the decision second (lat-0 grid). It does not look at the arrival time s + lat. A print in [s, s + lat) that is already through the new level does not skip the second, and the first print after arrival that is at or beyond the level fills at the level price (`scan.rs:364` `price: c.l`). At a real venue such an order crosses: a post-only order is rejected, a plain limit order fills as taker at a worse price.
   - These fills sit at u ∈ [lat, lat + few ms). At L4, u ∈ [4, 6) holds 0 – 8 fills a part (A 35, B 26 in all).
   - A lower lat shrinks [s, s + lat), so part of any Δ is the model's crossing credit changing, not money a faster order earns.
   - FIX: count, per latency and coin, the fills whose level was already crossed by a print in [s, s + lat). Report Δ with and without them. The README line on «queue» should also be corrected: a fill needs a print through the level by more than half a tick, so the queue matters less than § 1 says, and the arrival race (this item) matters more.

5. **What `lat` stands for physically is not stated.** The decision at second s uses the last print before s. That print reaches us only after the feed delay. `lat` = 2 ms is then the whole path: exchange print → our feed → decision → order live at the matching engine. It is not the order's flight time alone, and the model has no jitter. FIX: one line in § 1 saying so, and a line in the reading saying that a «moves» at 2 ms is a ceiling for a constant 2-ms loop without jitter (Owner: «титровать до 2 мс» — the titration is his; the physical meaning is ours).

6. **The message headline column is ours, not the venue's.** H2 is read on C1 = place + cancel, «the coordinator's words». It should be read on the venue's counting unit. As far as I know (not checked against the docs here), the Binance USDⓈ-M order counters (10 s / 1 min, per account) count new orders and modifies, that is C3, while cancels cost request weight. § 1 says the same: Modify costs 1 and the cancel is not confirmed.
   - FIX: before the run, take the venue's rule from the docs and quote it in § 6. Make the headline column the one that matches it. Keep C1 / C2 as brackets.
   - Also name the venue: the fee is Bybit VIP 3 (§ 6) and the limit is Binance's. If the ladder trades on Bybit, the limit unit is different (per UID and per symbol and endpoint, per second, as far as I know), and the 60-s account peak is the wrong unit. State the venue of the run. If it is unknown, count the peak both ways (account per 60 s / 10 s, and symbol per 1 s).

7. **A second Binance constraint is missing: order-to-fill ratios.** Binance futures has quantitative trading rules (an unfilled-order ratio and similar, read over windows of minutes, with an API restriction as the penalty; догадка on the exact thresholds, not checked here). The ladder places many orders and fills few: the median coin has 8 – 11 fills a month. It may hit this rule long before 1 200 a minute. FIX: one printed column per layer and part, filled orders / placed orders over 10-min windows (the max and the share of windows under the venue threshold), labelled «not part of H2». Its threshold is quoted from the docs, or the column is printed with «threshold not confirmed».

8. **The "upper bound" of the stop cells is not an upper bound.** For `d4` (a pause) the `ctrl-live` flow minus nothing is an upper bound. For `b1` and `rwb` it is not:
   - The stop cells ADD messages: placing, amending and cancelling the resting stop.
   - After a stop the positions, the exits and the next entries differ from `ctrl-live`, so X-place / X-amend differ in both directions.
   - FIX: either count these layers from their own walker events, or label them «not counted» (not «upper bound»). An intermediate is acceptable: label them `ctrl-live` flow + 1 stop place per stack + 1 stop amend per second of each open stack + 1 cancel per non-stop close, but only if the walker gives the stack seconds, and then the label is «upper bound» honestly.

9. **Which orders the account sends together is not defined.** The 8 parts are alternatives (2 bases × 4 phases). If the live account runs both bases at once, its peak minute is the sum of r3-phX and r2-phY, not either part alone. FIX: state which parts make one account. For `ca` / `cb`, give the peak of each base alone and of r3-phX + r2-phX together.

10. **The peak minute alone does not say how often the limit binds.** One minute over 1 200 and 10 % of the minutes over 1 200 call for different cures. FIX: add, per layer and part, the number of minutes over 1 200 and of 10-s windows over 300, and the share of the armed time. The k-of-8 label may stay as is.

11. **The reading rules have a hole.** LAT-FEW is «1 ≤ n2 ≤ 9 in both months». The case n2 = 0 in one month and 1 – 9 in the other has no label. § 2 «unclear» names «the bar of § 9», which names no bar. FIX: give the case {0, 1 – 9} a label (LAT-FEW-ONE). Map «unclear» to the blind rule of item 1.

12. **There is no null for the count «≥ 10 coins», and no opposite-direction check.** About 55 – 60 coins × 2 steps are tested per month, with an unknown false-positive rate under correlated parts. FIX (cheap: one entry pass is 14.7 s a month):
   - (a) add L6 as the mirror (the way the thesis is not leaning). A real latency effect is monotone over 6 → 4 → 3 → 2, and a coin that moves at L2 should move the other way, or not at all, at L6.
   - (b) Add a placebo, L4 with the grid shifted by 2 ms. It has the same size of perturbation and no "faster" content. Its count of «moving» coins is the false-positive count that the 10 is read against.

13. **Per coin and in % of capital, with no averages (В-334 / В-337): yes, as written.** Per-coin tables, net % of the coin's capital first, the same capital for all latencies, no pooling across coins. The only mean is over the coin's own parts. Keep it. With item 1 the per-coin table becomes an event table; it stays per coin and in %.

14. **Readings written before the run: yes, apart from item 11.** The labels, the column of the headline (to be changed by item 6) and the upper-bound wording (item 8) are in § 11 before any number. The 0.25 pp floor is marked as a guess; with item 1 it matters little, because one fill is already larger than 0.25 pp of a 500 – 1 500 $ capital.

## Seven moves (short)

1. Speaker off: the executor's «0.25 pp is a guess» and «upper bound» are checked. The floor is moot (item 1), and the upper bound is wrong for two layers (item 8).
2. Question vs number: the owner asks whether going to 2 ms pays and whether «сколько угодно много» meets a limit. A per-coin 7-of-8 sign count answers neither when the touched fills are 0.2 % (item 1). An account C1 peak answers a counter the venue may not use (item 6).
3. Object vs data: the tape sees the arrival race but not the post-only reject (item 4). Physical `lat` includes the feed (item 5).
4. Whose words: C1 is ours (the coordinator's), and so are the account grouping (item 9) and the definition of the upper bound (item 8). «до 2 мс» and «сколько угодно много» are his.
5. What the bar can see: measured, about 0.2 % of fills on 0 – 4 coins a part. The H1 bar cannot be met (item 1).
6. Open the sum: by part and phase group (item 2), by head / tail / exit class (item 3), by crossing fills (item 4), by minutes over the limit (item 10).
7. Push the other way: L6 mirror and grid-shift placebo (item 12). MOVES-DOWN is a real outcome (item 3).

## Scope vs owner words

Scope vs owner words: 3 of 3 owner phrases covered. «титровать до 2 мс» is covered by 4 / 3 / 2 ms (the L6 mirror is ours, a check, not scope). «лимиток сколько угодно много» is covered by the message count against the venue limit, provided the venue and its unit are named (items 6 and 7). «ага в целом ускоряйся» is covered by the one-pass plan.

## Speed first

Speed first: the base is 14.7 s per entry pass per month (measured, TK-1125 cards) and 1.23 cell-walks/s. The plan is 3 latencies × 2 months = 6 entry passes (~90 s) and 48 walks (~39 s), plus a cache rebuild per latency, which is not measured: give its base. The lever is to take `--lat` as a list in ONE entry pass, the way the phases are, so the tape is decoded once for all latencies; `s4` is the only lat-dependent array. Items 1 and 12 add about 60 s of passes and no new decode with that lever.

## False positive / False negative

False positive: Low for the latency half. The bar is strict and the effect is tiny, so a «moves» is unlikely, except from one root event with sd = 0 (item 2) or from crossing-fill credit (item 4). For the message half it is Medium: a C1 headline and an account sum over the wrong grouping can show OVER where the venue's counter is UNDER, or the reverse.

False negative: High for the latency half as written. LAT-FEW / LAT-NONE is fixed by the fill count before the run (item 1), and it would read as «latency does not matter» when the honest label is «blind per coin». The message half misses the order-to-fill rule (item 7), which may bind first.
