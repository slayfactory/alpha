## TK-950 amendment 1 — rule triggers on partial eating, eating speed and eating acceleration at L (+ the same as model features)

Written 07.12.2026 after the PS-1225 frames were built and before any count of the triggers below; the PS-1225 model run was in progress (no result read). Owner 07.12 (verbatim): «тут попробуй еще по частичному снятию, динамике снятия или ускорению снятия».

**Signal (event resolution, not the 250 ms frames).** Per setup window: the bid $ at L ± 2 ticks, ZL(t), at every book row that changes it; the peak P(t) = max ZL since the window start; taker sells at L (prints ≤ L + 2,5 ticks) from the clean tape. A decrease counts as **eating** only if the taker sells at L over the same span ≥ 0,5 × the decrease (pulls are not eating), and P ≥ 1 × the normal 5-level $ (TK-943 rule). Triggers are checked at every ZL change inside the setup's decision range (PS-1225: base entry … part exit − 200 ms, trade window then touch window).

**Families (plain rules, no model).**
1. **Partial eating** — enter at the first moment the density is eaten to X % of its peak (ZL ≤ (1 − X) × P, eat-valid over the last 10 s), X ∈ {30, 50, 70, 90, 99}. 5 cells.
2. **Eating speed** — r_w = (ZL(t − w) − ZL(t)) / w, measured two ways: % of peak per s (÷ P) and $ per s ÷ the normal 5-level $; w ∈ {0,5; 1; 2} s; enter at the first eat-valid moment with r_w ≥ θ, θ = the p-th percentile, p ∈ {50, 70, 80, 90, 95}, of the per-setup maximum r_w over the decision ranges of the **2025** setups (the training year). 2 × 3 × 5 = 30 cells.
3. **Eating acceleration** — r_a = speed over the last 0,5 s, r_b = speed over the 0,5 s before (% of peak per s); enter at the first eat-valid moment with r_a ≥ g AND r_a ≥ k × max(r_b, 1 %/s), k ∈ {1,5; 2; 3; 5}, g = the 2025 p50 of the per-setup maximum r_0,5 (fixed); combined with «eaten ≥ X %», X ∈ {none, 30, 50, 70}. 4 × 4 = 16 cells.

**Entry, price, money, metrics** — as PS-1225: market sell at trigger + latency 4 ms (main) / 0 / 10 / 50 / 200 ms; fill = min(replay best bid, last taker-sell print in the last 100 ms); ridden-part P&L proxy; 500 $ margin, lev 5, 2 500 $; per year AND month stops n · $, small minuses n · $, wins n · $, new highs, longest gap, drawdown.

**Search and check.** Pick year 2025 (thresholds and the ranking come only from 2025) → check 2026 at the same cells (walk-forward). Ranking on 2025 by Σ $ at 4 ms; the top 5 cells are carried to 2026. A cell **passes** if in 2026 Σ > base (same months) AND ≥ p95 of the random approach-entry null (n random setups of the decision pool, a random decision frame each, 2 000 draws) AND it beats the same setups at their own part entry (timing skill). Family verdict: «работает» = a top-5 cell passes and its neighbours (adjacent X / p / k) have the same sign of Σ − base in 2026; «не ясно» = a pass without neighbours or only outside the top 5 (best of 51 flagged); «не работает» = no pass, with the list of unchecked. The reverse direction (thresholds and pick on 2026 → 2025) is reported as a sensitivity only, flagged «future-year thresholds».

**As model features (PS-1225 model, extra looks).** Add to the 28 features: eaten share 1 − ZL / P, speeds r_0,5 / r_1 / r_2 (% of peak per s and $ per s ÷ normal), acceleration r_a / max(r_b, 1 %/s) — from the 250 ms frames. Looks: variants a and b × labels point-2 s and window-2 s × q 1 / 2 / 5 × W / F = 24, same pass rule as PS-1225.

**Trial counter.** 156 (after PS-1225) + 51 rule cells + 24 model looks = 231.
