## TK-940 prereg — a sharper S2 + S9 core (bid wall under the price + blinking bids [+ no sell burst]) with continuous thresholds as a stop SKIP filter; search on one year, confirm on the other; written before any grid / score count

Owner 07.12 (verbatim): «ищешь чтобы ниче не работало или все таки ищем что то чтобы работало?)» — SEARCH MODE: find the version that works best, confirm on the other year. Starting point TK-938 (PS-1208 / PS-1209, L-803): «S2 & not S7 & S9» skips 32 of 575 trades, 8 stops, +188 $ (2025) / +120 $ (2026) — chance-level across 15 226 combos.

**Data (no download, no engine run).** TK-935 measures (srv `/data/tk935/out/measures.csv`, local copy `data/tk940/measures.csv`), trades only: 575 (2025: 252 trades, 31 stops; 2026: 323, 19 stops); pnl as TK-935 / TK-938 (500 $ margin, lev 5, simple P&L). Held touches unused (suspect R, TK-937). Year = trade `day`. Numbers from `tools/p42/tk938/combos.numbers` (pre-R only): W = `Wb_r_t` (the biggest single bid level between L + 3 ticks and the best bid, × its normal), D = `Wb_bps_t` (that level's distance under the best bid, bps), B = blink share of bid updates in the last 30 s, SB = taker-sell burst s10 / (sell per 10 s over the previous 50 s), C = bids near the price cancelled / added (30 s). Missing value → the condition is not met (a missing value never matches an active threshold).

**1. Grid (3 675 cells).** Skip a trade if ALL: W ≥ w, w ∈ {3, 5, 8, 12, 20, 35, 60}; D ≤ d, d ∈ {5, 10, 15, 20, 30} bps; B ≥ the p-th percentile of B over all 575 trades (outcome-blind, pooled), p ∈ {50, 60, 70, 75, 80, 85, 90}; SB < s, s ∈ {1,5, 3, 5, 10, off}; C ≥ c, c ∈ {off, 1,0, 1,1}.
**2. Score (36 cells).** Pooled percentile ranks over all 575 trades (outcome-blind; missing → 0): wall_near = W / (1 + D / 15), blink = B, quiet = −SB, pulled = C. Variants {wall_near, blink}, {+ quiet}, {+ quiet + pulled}; combiner mean or min (6); skip the trades whose score ≥ the pooled (1 − k) quantile, k ∈ {3, 5, 7,5, 10, 15, 20} %. **Trial counter: 3 711 cells.**

**Skip value** V = −Σ pnl of the skipped trades (stops $ cut + small minuses $ cut − wins $ cut); three lines (stops / small / wins, n · $) always shown; stop enrichment = (stops cut ÷ year stops) ÷ (trades cut ÷ year trades).

**Picks per direction (select 2025 → confirm 2026; select 2026 → confirm 2025).** Eligible in the selection year: n ≥ 10, stops cut ≥ 3, n ≤ 30 % of the year's trades.
- G1 «best cell»: the eligible grid cell with max V.
- G2 «plateau pick»: the eligible grid cell with max mean V over itself + its axis neighbours (± 1 step on one axis at a time, ≤ 10 neighbours).
- S «best score»: the eligible score cell with max V.

**Pass (confirmation year):** V > 0 AND V ≥ the 95th percentile of 2 000 random skips of the same trade count from that year (seed 940). Info (never a reason to drop): stops cut, enrichment, V without the coin with the largest contribution, months. **Beats TK-938:** V in the confirmation year > the flag «S2 & not S7 & S9» in that year (2025 +188 $, 2026 +120 $).

**Null (how often the procedure passes on noise).** 200 shuffles of (out, pnl) jointly across trades within each year (seed 9401); the whole pick → pass procedure repeated; reported per pick type: share passing one direction, share passing both.

**Verdict rule.** «работает» — a pick type passes in BOTH directions AND its null rate of passing both ≤ 10 %; «не ясно» — passes one direction only, or both with null > 10 %; «не работает» — no pick type passes any direction. Whatever the verdict, reported first: the picks and the top 10 distinct cells (Jaccard of skipped sets < 0,7) per direction with three lines per year; also listed (labelled «both years used for selection») — cells with V > 0 in both years ranked by min(V 2025, V 2026), and how many beat the TK-938 flag in both years.

**Plateau report.** For each pick: its axis neighbours' V in both years (count positive / total, the worst); 2-D maps W × B at the pick's D, SB, C for each year.

**Money of each pick on the trade line:** per year base → with the skip: three lines, Σ, max drawdown $ (% of 500 $), longest days without a new high; months; skipped trades one by one; the share that stalls above L after R (TK-935 A1 / A2, description only).

**Power.** As TK-938: 31 / 19 stops; a skip of 10 % of trades needs ≈ × 2,5 enrichment to beat random at 95 %. Found on these data: the S2 / S9 / S7 shapes were defined after reading 160 sample outcomes inside these trades, and the S2 + S9 core was selected by TK-938 on both years — the cross-year pick here is not independent of that choice.
