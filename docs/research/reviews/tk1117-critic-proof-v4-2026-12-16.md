# TK-1117 proof v4: critic record (16.12)

Input: branch `t3/tk1117-family-null-proof-v4` @ 673989eed; numbers read from `kb/task/TK-1117/proof-v4/v4-stats.txt`, `cluster-sizes.txt`, the planted template `noise-examples/planted_c020s1.py`, the card section «Proof v4». Owner words: «продолжить разработку в целм».

Verdict: PASS-WITH-CAVEAT. The run is the one asked for, read honestly; the caveat: the day-wide lean is open, and it is the type of feature (market-wide, per-day) a screen will feed most.

## (1) False rate per noise type (измерено, 2000 draws)

| noise | per feature p <= 0.05 (95 % CI) | p shape | K = 5 family (disjoint; CI) | K = 20 |
|---|---|---|---|---|
| coin-wide, 30 | 2 of 30 = 6.7 % (0.8–22.1) | mean 0.509, KS 0.97, real T 1.72 vs null 1.72 | 1 of 6 = 16.7 % (0.4–64.1) | 0 of 1: says nothing |
| day-wide, 30 | 2 of 30 = 6.7 % (0.8–22.1) | mean 0.399, KS 0.12, real T 1.90 vs null 1.72 (+1.8 SE) | 1 of 6 = 16.7 % (0.4–64.1) | 0 of 1: says nothing |
| coin-day (v3), 57 | 2 of 57 = 3.5 % (0.4–12.1) | mean 0.505, KS 0.96 | 1 of 11 = 9.1 % (0.2–41.3) | 0 of 2 |
| three clustered pooled, 117 | 6 of 117 = 5.1 % (1.9–10.8) | | 3 of 23 = 13.0 % (2.8–33.6) | 0 of 4 (0–60.2) |
| all four pooled, 402 | 21 of 402 = 5.2 % (3.3–7.9) | | 5 of 78 = 6.4 % (2.1–14.3) | 0 of 14 (0–23.2) |

Open the sum: the K = 5 family rate is the count of features past the cut c_5 ≈ 3.24. Clustered: 3 of 117 past it, expected under a calibrated null 117 × (1 − 0.95^(1/5)) = 1.2 (расчёт; Poisson P(≥ 3) ≈ 0.12). All four: 6 of 402 vs 4.1 expected (P(≥ 6) ≈ 0.23). One feature per noise type makes each of the three clustered «16.7 % / 9.1 %» rows; none of them is a rate.

Per feature the null holds at the 5 % level for every type. The tail (the 1 % level that sets the family rate) is counted on 6 features: its upper CI allows ~3× the nominal tail, so the K = 5 family false rate is ≤ 14 % (all four) / ≤ 34 % (clustered only) at 95 %, point 6–13 %.

Day-wide: the null T is the SAME 1.72 / 0.55 for all noise types (the null draws random same-count signals and never sees how a feature clusters). So any clustering of outcomes by day cannot appear in the null; coin-wide shows none (x 0.97), day-wide leans x 1.10 → model K = 5 12.6 %, K = 20 16.2 % (модель, level-matched). Mechanism candidate (догадка): nets of one day correlate across coins (market move), so a day mask has fewer effective rows than signals. 325 days, 4.8 signals per day mean, max 42: a heavy day dominates.

## (2) Power (измерено, 3 seeds; model in brackets)

| nominal corr (realised mean) | z mean (range) | K = 1 | K = 5 | K = 20 | K = 57 |
|---|---|---|---|---|---|
| 0.10 (+0.078) | 2.59 (1.90–3.54) | 1 of 3 | 1 of 3 [~20 %] | 0 of 3 [~12 %] | 0 of 3 [~6 %] |
| 0.20 (+0.200) | 3.74 (2.81–5.26) | 3 of 3 | 1 of 3 [~65 %] | 1 of 3 [~55 %] | 1 of 3 [~45 %] |

Brackets: модель, normal z with the 3-seed mean and spread against c_5 3.24 / c_20 3.61 / c_57 3.92; every count of 3 has CI 1–91 %.

Push the other way: the lane's z is well below r × sqrt(rows) at corr 0.20 (3.15 vs 6.41, 5.26 vs 8.28, 2.81 vs 6.70; at 0.10 no loss on seed 1). Sum of z² / sum of (r√n)² over the 6 = 67 / 180 = 0.37 (расчёт): the lane's mask statistic uses about a third of the linear information of a leak on this set. Not a bug claim: the lane tests masks (keep / drop signals), not a linear score; but it is why corr 0.20 is only a coin flip past K = 5. Also unexamined: 290 of 1555 rows (18.6 %) get NaN for the planted value (no net); how the mask treats NaN rows changes z.

## (3) What the lane can honestly claim now

«Per-feature null calibrated within the counts for independent, coin-day and coin-wide noise (402 features, 5.2 %, CI 3.3–7.9); day-wide noise leans optimistic (+1.8 SE, open). Family false rate at K = 5: 6.4 % (CI 2.1–14.3) measured; at K ≥ 20 by construction of max-T, not counted. Power on 1555 signals: a leak of corr 0.20 passes the per-feature test 3 of 3 and a family of 5 in 1 of 3 (model ~65 %); corr 0.10 is mostly missed at any K ≥ 5.»

## (4) Meaning for screening ideas

- Family size: the cut grows 3.24 → 3.61 → 3.92 from K = 5 to 57 (+0.68 z), the signal does not. Each idea family ≤ 5 features per test on these 1555 signals; a 57-wide sweep only finds corr ≥ 0.2-class effects, and half of those (модель).
- Corr 0.05–0.10 (a meaningful IC in trading) is not screenable here at K ≥ 5: it needs more signals (z ∝ sqrt(n): 4× rows for 2× z) more than a smaller K.
- Held-back windows: the valid route stays shown-window liberal gate → family test with K = promoted on held-back windows; it splits n, so its power is below the single-stage numbers above until a planted run measures it. Pre-filtering and testing on the same windows stays invalid.
- Day-level features (BTC day move, market regime, funding regime) get their p with care until the day-wide question is settled: their p may be optimistic by ~x 1.1 in z.

## (5) Next cheapest run that changes a decision

1. Intra-day correlation of `ref_net` across coins (ICC by UTC day, weighted by day size) on `u16`: seconds, no engine. ICC ≈ 0 → the day-wide lean is noise, keep the null; ICC > 0 with design effect ≈ 1.2 → a day-cluster-aware null (draw by day) for day-level features. Decides the null for a whole feature class.
2. 60 more day-wide features (`NOISE=day`, ~10 min on srv): measures the shift directly (SE 0.10 → 0.06); run beside 1, not instead.
3. Power with 10 seeds per corr (~25 min) and the two-stage planted run: only before a real screen is designed; they set K and the held-back share, not the null's validity.

## Two axes

False positive: the clustered K = 5 13.0 % rests on 3 features (one per noise type, 100 % of the excess); the day-wide shift is 30 features, 1.8 SE, carried by the low-p bins (17 of 30 at p < 0.4 vs 12 expected).
False negative: the planted corr 0.10 seed 3 (realised 0.087, model z 3.08) came out z 1.90, p 0.33 — a real leak missed; at corr 0.20 two of three real leaks miss K = 5; the lane is steadier against false alarms than it is sensitive.

## Owner-rule lines

Scope vs owner words: «продолжить разработку в целм» — the run is exactly the v3 critic's request (coin-wide, day-wide, planted 0.10 / 0.20 × 3); no extras; the companions of the planted family are coin-day noise (a deviation, harmless for power).
Speed first: 66 runs in 624 s at 8 workers (9.5 s per run vs 19.0 s in v3), 5.2 of 8 cores, peak 15.9 GiB; measured in the card; nothing run by the critic.

## Development

What works: the per-feature null under four noise forms; max-T over shared draws (null pairwise corr ≤ +0.001); 9.5 s per run. What to try: ICC by day (free) then a day-cluster null variant beside the current one (be water: keep both, compare on the 30 + 60 day-wide); the two-stage shown → held-back planted power; a linear-score mode of the lane beside the mask mode, since a leak keeps ~1/3 of its linear z through masks (outsider worth one planted run); larger signal sets than `u16` for corr 0.05–0.10 ideas.
