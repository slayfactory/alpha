# TK-1117 critic — reading of proof v3 (16.12)

Branch `t3/tk1117-family-null-proof-v3` @ 0955f6b83, card `kb/task/TK-1117.md` «Proof v3», data `kb/task/TK-1117/proof-v3/`.
Owner words: «продолжить разработку в целм».

Verdict: PASS-WITH-CAVEAT. The run is sound and honestly read; two claims need narrowing before they reach the owner.

## (1) What the lane can claim now

- Per-feature null calibration (измерено): coin-day noise 2 of 57 at p ≤ 0.05 (3.5 %, CI 0.4–12.1), KS p 0.96; pooled with v2 independent noise 17 of 342 = 5.0 % (CI ≈ 2.9–7.9, расчёт). Holds for independent and coin-day noise only.
- Family false rate (измерено only at K = 5): v3 1 of 11, v2 3 of 57; pooled 4 of 68 = 5.9 % (CI ≈ 1.6–14.4, расчёт). At K = 20 / 57 the counts are 0 of 2 / 0 of 1: they say nothing. The «mean over 500 cuts 34.8 %» at K = 20 is ONE feature (z 3.72) landing in 20/57 = 35 % of the cuts: the effective evidence at K ≥ 20 is one tail feature.
- Family ≤ 5 % at K ≥ 20 is a consequence of max-T over a calibrated per-feature null (модель, standard), not a count. Honest sentence: «per-feature null calibrated within the counts for independent and coin-day noise; family rate at K = 5 ≈ 6 % (CI 2–14); at K ≥ 20 inherited by construction, not counted; coin-wide and day-wide clusters not tested».
- Power (измерено, n = 1): ONE realisation of a nominal corr 0.05 feature gave z 3.15. «No power at corr 0.05» is too strong: power is a probability; one seed with an unmeasured realised corr (SE of corr at n = 1555 ≈ 0.025, so realised 0–0.10 is plausible, расчёт) is one point, not a power value. Say: «one weak planted draw at corr 0.05 was not detected at K = 57 (z 3.15 vs cut 3.90)».
- Screening consequence: z 3.15 is also below the K = 5 cut (3.24, измерено). So smaller families do NOT rescue a signal of this size; only K ≈ 1–3 or more signals (n) do (модель: the cut grows like sqrt(2 ln K), the signal z like corr × sqrt(n)). Corr 0.05 with the net is a meaningful IC in trading; on 1555 signals the lane is a screen for strong effects only (модель).
- «Per-feature gate first, family test after» on the SAME windows is double-dipping: the family p after a pre-filter is invalid. The valid form is the lane's own HOLD/promote: liberal per-feature gate on the 12 shown windows, then the family test with K = number promoted on the held-back windows (модель; its power not measured).

## (2) Is the model line (6.6–7.5 %) fair?

- It is an in-sample plug-in: the spread factor 1.06 is estimated from the same 57 real z it then describes (модель). Not tuned to a target, but:
- The spread CI 0.80–1.30 holds 1.00, where the model gives 4.7–4.9 %; the 6.6–7.5 % points are not distinguishable from 5 % (модель).
- Jensen: the tail of a max is convex in the scale near here, so plugging a noisy scale estimate biases the point UP (догадка, direction only).
- It assumes location-scale shape; 57 points cannot check the tail shape the max depends on (модель).
- One thing to keep (не вывод): real sd 0.58 vs null 0.55 in BOTH v2 (285) and v3 (57), two independent noise sets; pooled ratio ≈ 1.055, about 1.4 SE above 1 (расчёт). Not a finding; a direction worth one direct look (whether the real path computes T exactly as the null path does).
- Fair use: report the level-matched 4.7–4.9 % and the upper CI 15–29 % as the decision number; drop the 6.6–7.5 % point from any owner line.

## (3) Cheapest next run that changes a decision

One batch (~25–40 min on srv, модель from 19 s/run): coin-wide constant (one value per coin over all days) × 20–30 features + day-wide constant (one value per day over all coins) × 20–30, plus planted at corr 0.10 and 0.20, 3 seeds each, with the realised corr printed.
- Why coin-wide first: the null draws per (seed, draw, window, row), so a feature constant per coin picks whole coins; if the net has a coin effect the real T widens while the null does not. That is the commonest real-feature type (volatility, liquidity of a coin). An inflated spread (≥ 1.2) would be visible at 20–30 features and changes the gate (cluster-aware null needed); the coin-day run (1.83 signals per cluster) could not see it.
- The planted points turn «no power» into a curve of 3 points with spread, enough to name the detectable corr at K = 5 / 57 (that sets the family size and n of a screen).

## Axes

False positive: the K = 20 tail 29.8 % and the 34.8 % cut-mean rest 100 % on one feature (z 3.72); the K = 5 9.1 % on 1 of 11 families. No other edge to split.
False negative: the weak planted (corr 0.05) is a possible false− of the lane, n = 1, realised corr unknown; at K = 1 its p 0.018 would pass. The level-matched model (4.7–4.9 %) is the steadier reading that the 6.6–7.5 % point drops.
Cell: per-feature calibration — true− (counted); family ≤ 5 % at K ≥ 20 — unlabelled (not counted); power at corr 0.05 — open, n = 1.

## Development

What works: per-feature null calibration under two noise forms; max-T over shared draws (null pairwise corr +0.0004) and a 19 s/run batch at 4 workers. Next: coin-wide and day-wide constants; power curve 0.05–0.2 with seeds; the two-stage screen (shown → held-back promote) with its own planted power; check whether real T and null T are computed identically (the 1.05 spread seen twice). Outsider: more signals per idea (a larger set than `u16`, 1555 signals) is the only lever that raises power at fixed K.

Scope vs owner words: within «продолжить разработку в целм» — the run is the one the previous critic asked for, no extra work.
Speed first: 4 workers × 2 threads, 9.1 s engine wall per run, 18 min 27 s for 58 runs; 570 s yielded to TK-1115 between chunks (named).
