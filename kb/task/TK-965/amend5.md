Amendment 5 to PS-1251 / PS-1253 — written 08.12.2026 BEFORE any label, model or trade simulation. Owner decision + critic audit of fills / costs / clock (thr_54iehchbse, 08.12). Replaces PS-1251 §3 (orders and fills) where they differ and PS-1253 §1.4.

Owner (08.12, verbatim): «задержка 4 мс какие нахуй 200 ебанат блять. не надо втыкать палки в колеса там где не надо ебанат блять».

1. **Latency**: an order arrives at the decision time (or the stop's trigger print) + 4 ms (the P-42 engine's latency). No latency sensitivity runs.
2. **One clock = exchange time T** for every stream (trade T, depth-diff T, liquidation T, OI timestamp, mark event time); provider receive time is not used for ordering (different streams have different provider lag). Hourly files are by receive hour: events are merged across files and sorted by T (stable, so one book message stays contiguous); an event whose T is below the processed clock is clamped and counted. The trade-vs-book-top check is re-run on T ordering and reported.
3. **Market orders** (first entry leg, stop-market exit, timeout, death and W-end closes, HOLD): book-walk VWAP of the exact notional on the exact book state after the last diff with T ≤ arrival (no 50 ms grid; the book ladder covering ≥ $4,500 per side is stored after every book message); taker fee 3.15 bps. No extra slippage (the +1 bps is dropped: the walk is the slippage). No worse-of with the next trade. Unverified book (chain break → next snapshot) or a book thinner than the order: the first opposite-aggressor trade at T ≥ arrival.
4. **Resting limits** (take of the bracket, partial take ½ at 1 R, split-entry pullback legs): filled at their own price when a trade prints STRICTLY through the level (no queue model → through, not touch); maker fee 1.26 bps (1.4 − 10 %, п. 12).
5. **Stops and trailing stops**: stop-market — triggered by a trade at or through the level, market order at + 4 ms, taker.
6. **Isolated liquidation on the MARK price** (1 s mark stream), 32 % adverse (≈ 1/3 − maintenance).
7. **Size**: an order of a confidence-sized unit (0.5 / 1.5) is simulated at its own notional ($750 / $2,250), not scaled from the $1,500 label.
8. **RL «≥ 1 s between a run's own orders»** applies only to voluntary actions (enter / add / exit now), never to stops, takes, liquidation, death closes.
9. **Event spacing** (1 s per type, 250 ms global between decision points) is kept: it limits near-duplicate training rows, it is not a cost.
10. Kept: taker fee 3.15 bps, funding sign and window, R floor 20 bps, timeout close, second-level skip through a first-touch index (trades and mark), labels usable only after their last fill.
