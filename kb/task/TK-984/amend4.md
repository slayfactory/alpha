### TK-984 amendment 4 = PS-1345 (critic round 5 FIX 2 on PS-1340) — before the full part B replay is read

State when filed: extraction ≈ 255 of 681 p 3 trades; only the 400-trade code smoke seen (disclosed in amendment 3); no full-set number read.

1. Owner primary line = the pre-registered I2-FAIL branch of PS-1334, as a difference per trade: net_S = engine net × S / 500 + (book_S − book_500 × S / 500), book_x = the prereg book replay (covered) or its amendment-1 extrapolation (uncovered). Rule 1b on it: net bps at S / net bps at 500 (= the engine's own bps on the same trades and notionals); rule 1c on its mean month %. Reason: the prereg book line sits 10–14 bps below the engine already at 500 $ (≈ the whole edge, a data artifact — amendment 3), so 1c fails on it at every size by construction and its 1b ratio divides by ≈ 0.
2. Bounds beside, with rules 1b / 1c each: the prereg book line (amendment 1 owner line) and the exit-anchored line (amendment 3). The owner sees the primary line with both bounds.
3. Exit cost split (item 2 of the critic): per year and size, covered trades by class (trade kind stop / trail / rt / other) × fresh exit spread (≤ 10 / > 10 bps): n, $ paid over the engine price on the engine's market exits, and $ on the buy-back of unfilled take quantity, separately (`sim984` fields `xgap_mkt` / `xgap_bb`, cap984 columns; gate `test_exit_gap_split_market_vs_buyback`).
4. Everything else of PS-1334 and amendments 1–3 unchanged.
