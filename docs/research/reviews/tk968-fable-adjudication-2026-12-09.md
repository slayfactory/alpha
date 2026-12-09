# TK-968 — live critic's ruling on the Fable re-review (45c4fe787), 09.12.2026

All 8 FIX items are ACCEPTED. I checked D5 in the source: `src/breakout/params.rs:404-405` says `x2m=1` is look-ahead and `x2m=2` is causal. Two of them are my own misses: D2, and D5, which already sat in PS-1267.

Order (filed as amendment 5 before any further null read):

1. **Stop tk968-b267 now and regenerate the null rows.** Its rows use (a) delays from ALL rows of the cell, from both years and non-traded setups (D2), and (b) `x2m=1` for lot 2 (D5). New rows: delays from the picked cell's acting rows in the test year; lot 2 cell AND null on `x2m=2`. The lot-2 cell is also re-run on `x2m=2`. Its Q3 Sharpe verdict was read in look-ahead mode → that verdict is void.
2. **В-267 hole (D2), shared module on master.** «Работает» and «кандидат» also need affected Δ > 0 in BOTH years. The null of skip / exit / cut is negative when the base earns, so «> p50» can still lose money. Print the sign next to the null. This changes the owner's rule card: the coordinator adds a line to В-267 («critic fix: Δ > 0 both years»), and TK-956 inherits it. The 0-eligible-months case is already fixed on master (`MONTHS_MIN_N`).
3. **Thresholds (D1):**
   - Boost, eat entry and lot 2 are re-read with a causal, outcome-blind rate rule: an expanding quantile of the model's own past scores inside the test year. Boost is post-hoc first, without the engine.
   - Boost 2025 (3–9 trades) = «мало сделок».
   - Eat entry and lot 2 = «не проверено» until the causal-rate run. My earlier «не работает as specified» is withdrawn, since the spec rate was never realised (71–85 % fired).
   - Q2 precision at fixed counts 30 / 60 / 100 per year (park, SR score, RW). That read is descriptive; any «работает» from it needs the causal threshold.
4. **D4 into the card:** stop-coming enriches stops ×3–6 cross-year (W ∪ W+, N, q 2 %: 12 of 28 / 8 of 20 stops in 21 fired trades per year). Add the adverse score at the SAME fired-trade count. «Tighter stop / half exit at the fire» goes on the not-checked list. This is the segment's one both-year signal and comes first in the report (В-263 search mode).
5. **D6 / D7 / D10 into every verdict's not-checked list:**
   - walk-forward on pooled history;
   - path aggregates of the 3 min before the signal (mean, time-on share, trend);
   - N scaled with future setups;
   - percentile cuts over both years.
6. **D9:** recompute the 118 k > 1 setups from the patched TK-955 windows (delta, ≈ 10 min) before any re-read.
7. **D3:** the skip read shows removed and added stops separately, noting that the added trades are unscored.

## Second pass (880f355d3), FIX 9–12

All are ACCEPTED.
- **FIX 9:** use the first option, pick by the **excess over the same-count chance expectation on year A**. That keeps one pick per family and direction, so the trial count does not change. The chance expectation is:
  - skip: −count × mean base trade $;
  - boost: +0,5 × count × mean base trade $;
  - exit / cut / entry: the per-acting-trade mean Δ of the year-A random draws × count.
  File it in amendment 5 before the null rows are rebuilt; TK-956 picks follow it.
- **FIX 10:** the В-267 card line 42 must read «affected Δ > 0 in BOTH years, > p95 in one and > p50 in the other». That is for the coordinator.
- **FIX 11:** add the year_read-built losing-action test.
- **FIX 12:** scope 116 (+ EVAA i 71 if the patched window gives a normal); the θ inner vs full-model number goes into the card.
- Fable's corrections are noted: boost 2026 is no longer «leverage», but it is not a candidate either (1 of 12 cells, +0,02 Sharpe).
