# TK-1003 after the fact — do the kinds keep their sign between 2025 and 2026? (K0N + e first-come; NOT pre-registered)

35 cells; 32 have ≥ 20 trades in both years. Cells with Σ % < 0 in BOTH years (K0N): none.
Cells with Σ % < 0 in 2025 (K0N, n ≥ 20): liq30 Q1 (-1,17), vol30 Q1 (-1,38), vol30 Q3 (-1,39), age 90-179 (-0,99), age 180-364 (-0,81), pre24 Q3 (-4,75) — their 2026 Σ: +16,03, +10,02, +9,58, +7,07, +7,72, +5,44.
Cells with Σ % < 0 in 2026 (K0N, n ≥ 20): vol30 Q4 (-0,20, 60 trades), pre24 Q2 (-0,33, 70 trades), rng24 Q1 (-2,39, 67 trades), beta30 Q3 (-3,69, 36 trades), pn90 2+ (-2,62, 59 trades) — their 2025 Σ: +11,45, +9,90, +2,31, +2,68, +4,70.

Across the 32 cells: Spearman of the per-trade net 2025 against 2026 -0,05 (shuffle of the results over the trades of each year: mean +0,00, 5–95 % [-0,36; +0,36]); of the stop share +0,16 (shuffle [-0,35; +0,37]); cells negative in both years: observed 0, shuffle mean 0.8 [0; 2].

Hindsight (one kind, picked on the year it is judged on = the never-errs pick; a ceiling, not a rule):

| year | best cell (lowest Σ %, n ≥ 20) | trades | Σ % | pp a month if dropped (no slot reuse) | stops in it |
|---|---|---|---|---|---|
| 2025 | pre24 Q3 | 61 | -4,75 | +0,94 | 8 |
| 2026 | beta30 Q3 | 36 | -3,69 | +0,33 | 4 |

The 16 stops of Aug–Oct 2025 by kind (147 trades; base stop share 10,9 % in the stretch): bin with the most stops per feature.

| feature | bin | trades | stops | expected at 10,9 % | Σ % |
|---|---|---|---|---|---|
| liq30 | Q4 | 27 | 4 | 2.9 | -1,99 |
| vol30 | Q3 | 31 | 4 | 3.4 | +0,24 |
| age | 180-364 | 31 | 5 | 3.4 | -5,59 |
| pre24 | Q3 | 37 | 7 | 4.0 | -7,39 |
| rng24 | Q1 | 39 | 6 | 4.3 | -1,87 |
| fund_bps | 0-1 | 83 | 11 | 9.0 | -5,08 |
| beta30 | Q1 | 25 | 5 | 2.7 | -3,58 |
| pn90 | 1 | 32 | 4 | 3.5 | -1,05 |
| ps183 | 0 | 135 | 16 | 14.7 | -3,87 |
| pnet183 | nonneg | 33 | 6 | 3.6 | -4,40 |
