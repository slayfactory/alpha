### TK-968 amendment 6 — pick by the excess over chance (Fable FIX 9 / D11, live critic option 1; В-267 card 9c49ba70d), written 09.12.2026 before the null rows

Amends PS-1267 after amendment 5 (PS-1279). Sources: `docs/research/reviews/tk968-fable-rereview-2026-12-09.md` «Second pass» @ 880f355d3 (FIX 9–12), the live critic's ruling in `docs/research/reviews/tk968-fable-adjudication-2026-12-09.md` (FIX 9 = option 1), the В-267 card on master 9c49ba70d («variants are picked by affected Δ minus the same-count null p50»).

1. **Pick on year A** (amendment 3 item 2 replaced): per family the cell with the largest **affected Δ − the same-count chance expectation on year A** (not the raw affected Δ). The expectation stands in for the year-A null p50 of the card: a year-A engine null for every cell (48 cells × 400 draws) is not run. Per family:
   - skip: chance = −count × the mean base trade $ of year A (count = the cell's rows on base trades of year A);
   - boost ×1,5: chance = +0,5 × count × the mean base trade $ (count = boosted trades of year A);
   - exit / cut lot 2: chance = Σ over the cell's acting rows of year A of g(d), g(d) = the mean per-trade Δ $ over the base trades of year A eligible at the grid delay nearest to the row's delay (entry ≤ signal + d + 4 ms < exit), from the grid cells `vxx101…189` / `vx2c101…189` (every trade acted at signal + d) — the mean Δ of one random eligible trade at that delay;
   - eat entry / lot 2: not in this read (amendment 5 item 4); their causal-rate run uses the same rule.
   The read prints per family and direction: the picked cell, its raw Δ, count, chance, excess, the cell the raw rule would have picked, and the number of cells searched.
2. **Module test (FIX 11):** `tools/p42/test_affected.py` gets a losing action built end to end through `year_read` (skip of 20 winners per year, Δ −200 $ both years vs a null N(−260, 20)) → «не работает».
3. **D9 scope (FIX 12):** the delta recompute covers the 116 k > 1 setups with rows; EVAA (i 71, 16.11.2025) failed in the full pass with an index error and is re-tried from the patched window; the D1 number for the card (θ of the inner 75 % model vs the same quantile of the full model's scores on the hold-out year) comes from the refit.
