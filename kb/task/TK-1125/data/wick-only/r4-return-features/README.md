# TK-1125 R4 — what the tape shows before the entry: the fills held over 120 s against the rest (executor, 18.12.2026)

**Result (label: direction; seen data, ONE month 14.10–13.11.2026 by UTC entry date; a description, nothing registered, no critic record; counts of coins and fills, every per-coin table in % of the coin's base capital, $ last).**
Partly, and not in the direction the owner guessed. On the E1 composed base (1 998 fills, 56 coins; **564 fills held over 120 s = −7 934 $, the other 1 434 = +8 210 $**, both reproduced) **17 of the 44 pre-entry features separate the two groups on ≥ 4 of the 19 coins that have ≥ 5 fills of each, with ≤ 1 coin the other way (naive fill-level null)**: the busy-then-quiet tape, the depth and the approach share. **On the honest unit — the episode (985; a chain of fills ≤ 60 s apart), 12 coins with ≥ 5 + ≥ 5 — one tape feature passes the family-wise null: `reln_30` (prints / s of the last 30 s against the coin's own hour): 4 coins up, 0 down (chance 0.3 each way), AUC 0.60, family p 0.007.** It falls to 3 / 0, family p 0.14, once depth is removed, and to nothing (best family p 0.14) once the approach share (spec gate G3) is removed as well.
**Direction.** The long-held fills arrive when the tape is busy over 30 s but already quiet in the last 1–5 s, the price drifting to the level slowly (fade ratios 5 s / 30 s below one on 4–5 of 19 coins, approach share low on 6 of 19, 0 coins the other way): a late fill after the burst. The fast sweeps return quickly. **A fading tape is a warning here, not a confirmation; repeated print sizes carry almost nothing (AUC 0.48–0.57, ≤ 1 coin of 12 and ≤ 4 of 19, family p ≥ 0.36).**
**As an entry filter** (216 cells on the base + 198 on top of the spec's depth ≤ 10 V gate; one capital per coin): **0 of 414 cells differ from the base by the pre-written rule** (≥ 3 more ≥ 30-trade coins outside the P1a band one way than the other, holding without UAI and without the six heaviest coins). The best fade cell, `fade_peak` lowest 20 % (402 fills refused, 155 of them long-held), cuts 46 % of the long-held loss (35 % without the UAI stack) and gives up 18 % of the rest's profit; the spec's own approach-share gate ≥ 0.2 cuts 47 % for 9 %. **The new features add no money beyond the two gates the spec already has; the drawdown fall they show (53.6 → 14.7–16.9 %) is the one UAI 08.11 stack (9–10 of its 10 fills refused), and the drawdown of the other coins stays inside a random refusal's range (12.1 / 16.7 / 23.6 %).**

Owner words: «можно приделать какую нибудь реакцию на возврат чтобы было за что зацепиться нупример реакцией может быть повторяющийся объём или скорость ленты или затухание или что то еще надо придумать» · «все нужно в ПРОЦЕНТАХ!»; the run plan row R4 of the critic's record (`docs/research/reviews/tk1125-turbo-critic-2026-12-18-spec-v2.md` §4 R4, §5 item 7, branch `t3/tk1125-wick-spec-v2-review`).
**Thesis (brief, fixed before the run).** Something visible before the entry (tape fade, repeated volume, tape speed) separates the 564 fills held over 120 s (−7 934 $) from the rest (+8 210 $) on more coins than it fails. **Reading: partly met on the speed feature `reln_30` (4 / 0 of 12 episode coins, 8 / 0 of 19 fill coins), met by depth and approach share (already in the spec), not met by the fade as the owner meant it (opposite direction) nor by repeated sizes; not met once depth and approach share are removed (no family p under 0.14 at the episode level).** A label, not a verdict: no critic record yet.

## What is new against h1–h4 and the tape-reaction layer

| layer (older base) | what it did with a reaction | outcome by its own rule |
|---|---|---|
| tape reaction 17.12 (D1 touches, 7 904, three stored samples) | decay / flip / repeat / turn as an ENTRY TRIGGER (taker or maker after the reaction fired) | all 16 rows «not held» |
| H1 burst life | the burst's life decides re-arming and the exit | 5 coins above v2, 12 below |
| H3 return profile / H4 stall entry | entry and exit by the coin's own profile / a virtual taker after a 1–3 s stall | 5 / 33 and 4 / 33 coins above v2, at or under a random null |
| **R4 here** | **no trigger, no re-arming: the E1 composed base fills are kept as they are and every fill is described by 44 scale-free features of the prints BEFORE it (t < t_in − 4 ms; a cut tape gives the same features: 423 fills, 0 differ)**; the question is which feature separates the long-held from the rest | see Result |

New: (1) the object is the fill's own outcome class on the base the strategy runs on now (one order per price, no re-entry, centre exit), not a new entry mechanism; (2) every feature is continuous and scale-free (the coin's own hour is the unit), so a threshold is not a per-coin fit; (3) significance is a within-coin label shuffle at episode level in which the direction chosen after the look, the 44 features and the family maximum are inside the null; (4) the signal is tested with depth and the approach share removed (rank residual, features only, never the label); (5) money is on one capital per coin against the P1a band, and each cell is compared with the same share of fills refused at random; (6) the clock check (attack 4). Earlier layers had no such controls, so «found nothing» there was a sum over a trigger; here it is a separation count.

## What was done (algorithm)

1. `tools/p42/tk1125/wick_r4_feats.py` (srv, `systemd-run`, 4 processes, **234 s**, 1 998 fills, 56 coins, no coin without tape): for each base fill (`/data/tk1125/wick-e1/run.npz`, rule `base` = centre exit, month by UTC entry date) reads the two day tapes of the coin and computes from prints with t < te = t_in − 4 ms (the order has to be pulled before the filling print can arrive): print rate and quote rate over 1 / 5 / 30 / 300 s and the hour, their ratios to the hour (`rel_W` quote, `reln_W` prints), fade ratios (1 s / 5 s, 5 s / 30 s, 30 s / 300 s, the last second / the largest second of the last 30 s, the age of that second), repeated print sizes (share of prints whose size occurs ≥ 2 times, the most common size's share, the $ share of repeated sizes; 5 and 30 s; the store is built from aggTrades, so a print is one taker order and a repeated size is a repeated taker order), the taker flow in the leg's direction, the approach (how far the price moved toward the level over 1 / 5 / 30 s, % per second), the gap of the last print to the level (%), the 30-s range (%), the leg depth in % and in V, V in %, plus the stored wick age, approach share R10 / R60, rung. All distances in % of the price.
2. `tools/p42/tk1125/wick_r4_analyse.py` (srv, 1 process, ≈ 19 min, B = 300 shuffles per pass): (a) facts; (b) separation per coin and feature, three adjustments (none; depth removed; depth + approach share removed) at two levels (episode: the first fill of each episode and its label; fill: every fill, naive), within-coin shuffle null with the family maximum; (c) 216 + 198 filter cells (feature × hi / lo × q 10 / 20 / 30 % of the pooled distribution, NaN kept; the second grid on top of depth ≤ 10 V) on one capital per coin, with five control gates that reproduce the critic's record 1.3 (depth ≤ 10 V, age ≤ 6 h exactly; share ≥ 0.2 / 0.33 and depth ≤ 15 V within 1–6 fills, the stored share and depth are rounded) and a random-refusal null per cell size; (d) per-coin tables in % (`wick_e1_metrics.coin_metrics`, one capital per coin; the all-fills rows reconcile to `e1-exit-grid/base-per-coin.csv` within 0.005 on all 16 columns); (e) four attacks.
3. Tests: `tools/p42/tk1125/test_wick_r4.py`, 6 passed (no look-ahead on a cut tape, a blown-up future changes nothing, the size key, the repeated share, the fade ratio, the signs of approach and depth in %).

## Result 1 — which feature separates the long-held fills, on how many coins

Coins eligible = ≥ 5 long-held and ≥ 5 other units: **episode level 12 coins** (AGT AIN AKE BULLA IDOL LYN PARTI PTB Q SIREN TRUTH UAI), **fill level 19** (those and BTR EVAA ICNT IRYS JCT KOMA ON; the fills of one episode are not independent, so the fill-level null is too narrow: a description). A coin «separates» a feature when its Mann-Whitney p < 0.05 (up = the long-held have the higher value). Chance: 0.025 × eligible coins each way (0.3 of 12, 0.5 of 19). Each cell is AUC / coins up / coins down / family p (the share of shuffles whose best feature has at least this net count); the full table of 44 features × 3 adjustments × 2 levels is `separation-by-feature.csv`, per coin `separation-per-coin.csv`.

| feature | family | episode, raw (12 coins) | episode, depth + share removed | fill, raw (19 coins) | fill, depth + share removed |
|---|---|---|---|---|---|
| reln_30 | speed | 0.60 / 4 / 0 / 0.01 | 0.55 / 2 / 0 / 0.78 | 0.64 / 8 / 0 / 0.00 | 0.58 / 5 / 1 / 0.04 |
| reln_5 | speed | 0.53 / 2 / 0 / 0.74 | 0.53 / 3 / 0 / 0.14 | 0.55 / 3 / 2 / 1.00 | 0.57 / 6 / 1 / 0.00 |
| rel_30 | speed | 0.57 / 2 / 1 / 1.00 | 0.51 / 1 / 1 / 1.00 | 0.60 / 6 / 1 / 0.00 | 0.55 / 4 / 1 / 0.32 |
| rel_1 | speed | 0.47 / 0 / 2 / 0.74 | 0.50 / 0 / 1 / 1.00 | 0.50 / 0 / 4 / 0.04 | 0.52 / 0 / 2 / 1.00 |
| n_1 | speed | 0.48 / 0 / 1 / 1.00 | 0.43 / 0 / 3 / 0.14 | 0.48 / 1 / 4 / 0.36 | 0.45 / 0 / 5 / 0.00 |
| n_5 | speed | 0.50 / 0 / 0 / 1.00 | 0.41 / 0 / 1 / 1.00 | 0.50 / 2 / 3 / 1.00 | 0.45 / 1 / 6 / 0.00 |
| n_300 | speed | 0.53 / 1 / 1 / 1.00 | 0.44 / 0 / 3 / 0.14 | 0.51 / 3 / 4 / 1.00 | 0.42 / 1 / 8 / 0.00 |
| fade_n_1_5 | fade | 0.45 / 0 / 2 / 0.74 | 0.47 / 1 / 2 / 1.00 | 0.46 / 2 / 4 / 0.95 | 0.47 / 2 / 3 / 1.00 |
| fade_n_5_30 | fade | 0.44 / 0 / 2 / 0.74 | 0.49 / 0 / 0 / 1.00 | 0.41 / 0 / 4 / 0.04 | 0.49 / 0 / 0 / 1.00 |
| fade_u_5_30 | fade | 0.42 / 0 / 2 / 0.74 | 0.48 / 0 / 0 / 1.00 | 0.40 / 0 / 5 / 0.00 | 0.47 / 0 / 2 / 0.93 |
| fade_peak | fade | 0.42 / 0 / 2 / 0.74 | 0.44 / 0 / 2 / 0.78 | 0.43 / 1 / 5 / 0.04 | 0.45 / 1 / 3 / 0.93 |
| peak_age | fade | 0.54 / 1 / 0 / 1.00 | 0.47 / 1 / 0 / 1.00 | 0.57 / 4 / 0 / 0.04 | 0.52 / 0 / 0 / 1.00 |
| rep_5 | repeat | 0.54 / 1 / 0 / 1.00 | 0.52 / 0 / 0 / 1.00 | 0.54 / 2 / 1 / 1.00 | 0.49 / 1 / 1 / 1.00 |
| rep_30 | repeat | 0.57 / 1 / 0 / 1.00 | 0.51 / 0 / 0 / 1.00 | 0.55 / 3 / 1 / 0.95 | 0.47 / 1 / 3 / 0.93 |
| top_30 | repeat | 0.54 / 0 / 1 / 1.00 | 0.51 / 0 / 0 / 1.00 | 0.48 / 2 / 5 / 0.36 | 0.45 / 1 / 4 / 0.32 |
| repu_30 | repeat | 0.54 / 0 / 0 / 1.00 | 0.48 / 0 / 0 / 1.00 | 0.52 / 4 / 1 / 0.36 | 0.45 / 0 / 4 / 0.04 |
| dir_30 | flow | 0.45 / 0 / 2 / 0.74 | 0.51 / 0 / 0 / 1.00 | 0.42 / 0 / 5 / 0.00 | 0.50 / 2 / 2 / 1.00 |
| ap_1 | approach | 0.44 / 0 / 2 / 0.74 | 0.44 / 0 / 2 / 0.78 | 0.46 / 1 / 5 / 0.04 | 0.46 / 0 / 4 / 0.04 |
| ap_5 | approach | 0.48 / 0 / 1 / 1.00 | 0.46 / 0 / 1 / 1.00 | 0.47 / 0 / 3 / 0.36 | 0.47 / 1 / 1 / 1.00 |
| share_10_60 | approach | 0.44 / 0 / 1 / 1.00 | – | 0.39 / 0 / 6 / 0.00 | – |
| gap_pct | approach | 0.55 / 1 / 0 / 1.00 | 0.52 / 1 / 0 / 1.00 | 0.48 / 4 / 4 / 1.00 | 0.44 / 2 / 4 / 0.93 |
| rng30 | approach | 0.57 / 1 / 0 / 1.00 | 0.49 / 0 / 0 / 1.00 | 0.55 / 2 / 1 / 1.00 | 0.48 / 0 / 4 / 0.04 |
| depth_pct | leg | 0.64 / 3 / 0 / 0.11 | – | 0.65 / 6 / 0 / 0.00 | – |
| depth_V | leg | 0.59 / 1 / 0 / 1.00 | – | 0.61 / 7 / 0 / 0.00 | – |
| age_h | old | 0.52 / 0 / 0 / 1.00 | 0.55 / 0 / 0 / 1.00 | 0.51 / 4 / 3 / 1.00 | 0.50 / 3 / 4 / 1.00 |
| rung | old | 0.44 / 0 / 0 / 1.00 | 0.47 / 0 / 0 / 1.00 | 0.46 / 1 / 3 / 0.95 | 0.44 / 0 / 3 / 0.32 |

Reading (mine, a direction): (1) the only tape feature that passes the family null at the episode level is `reln_30`; depth passes the pooled AUC (0.645, p 0.000) but not the count (3 / 0, family p 0.11). (2) At the fill level 17 features separate on ≥ 4 coins with ≤ 1 against; the three owner reactions come out as: **speed** — busy over 30 s (`reln_30` 8 / 0, `rel_30` 6 / 1) and quiet in the last second (`rel_1` 0 / 4, `n_1` 1 / 4) → long-held; **fade** — the 5 s / 30 s ratios and the last second against the peak below one (`fade_u_5_30` 0 / 5, `fade_n_5_30` 0 / 4, `fade_peak` 1 / 5) → long-held, the opposite of «enter after the tape fades»; **repeat** — `rep_30` 3 / 1, `repu_30` 4 / 1, `rep_5` 2 / 1 of 19, at most 1 coin of 12 at the episode level, family p ≥ 0.36; after depth and approach share are removed `repu_30` flips to 0 / 4 of 19 (fewer repeated sizes → long-held; naive family p 0.04), 0 of 12 at the episode level. (3) With depth and the approach share removed the episode level has nothing (best family p 0.14: `n_1` 0 / 3, `reln_5` 3 / 0, `n_300` 0 / 3); the fill level keeps the raw print rates (`n_1`, `u_5`, `n_300`, `u_300`: 4–8 of 19 coins, mostly down) and `reln_5` 6 / 1, `reln_30` 5 / 1 — under the naive null only.
(4) **Clock.** «Held over 120 s» is a time, and a quiet tape stretches every hold. With the label «ends at a loss» (`separation-loss-label.csv`) no feature separates at the episode level (best family p 0.34, 18 coins) and at the fill level (25 coins, naive) only the wick age (6 / 0), the rung (0 / 6), `rel_5` (0 / 5) and `gap_pct` (1 / 6) pass, while the tape-rate features do not (family p ≥ 0.13). So the speed features say how slow the clock is more than that the position loses.
(5) The fade axis is the approach share seen twice: within-coin rank correlation with `share_10_60` 0.74 (`fade_n_5_30`), 0.66 (`fade_u_5_30`), −0.49 (`peak_age`); `reln_30` −0.38 with it and +0.35 with depth; `rep_30` / `repu_30` +0.48 / +0.54 with depth (`facts.md`, last table).

## Result 2 — what share of the net the feature would keep or cut as an entry filter

Cell = refuse the fills whose value is in the highest (hi) or lowest (lo) 20 % of the pooled 1 998 (the 10 / 30 % rows and all 414 cells: `filter-cells.csv`). One capital per coin (the base row's), the base cut / given-up shares are of −7 934 $ and +8 210 $; «without stack» = the share of the long-held loss other than the UAI 08.11 stack (10 fills, −1 569 $, all held over 120 s, median hold 783 s); ex-UAI money = the other 55 coins' net as a share of the base's 2 836 $ (a cost column, never a result); the last column = UAI's net % of its capital (stack fills refused of 10). Base: largest drawdown 53.6 % (22.6 % without UAI), long-held share 28.2 %, net 276 $.

| feature | family | episode AUC / up / down | fill AUC / up / down | side | refused (long) | lift | cut % of the long loss (without the UAI stack) | gave up % of the rest profit | ex-UAI money % | largest dd % | UAI % (stack refused) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| reln_30 | speed | 0.60 / 4 / 0 | 0.64 / 8 / 0 | hi | 400 (204) | 1.81 | 42 (27) | 28 | 56 | 26.1 | -5.5 (10) |
| reln_5 | speed | 0.53 / 2 / 0 | 0.55 / 3 / 2 | hi | 400 (160) | 1.42 | 16 (18) | 29 | 58 | 49.6 | -48.6 (1) |
| rel_30 | speed | 0.57 / 2 / 1 | 0.60 / 6 / 1 | hi | 400 (188) | 1.66 | 32 (28) | 29 | 52 | 25.9 | -21.2 (5) |
| rel_1 | speed | 0.47 / 0 / 2 | 0.50 / 0 / 4 | lo | 400 (122) | 1.08 | 42 (29) | 12 | 118 | 18.0 | -14.5 (9) |
| fade_n_5_30 | fade | 0.44 / 0 / 2 | 0.41 / 0 / 4 | lo | 400 (169) | 1.50 | 44 (32) | 23 | 76 | 17.0 | -5.1 (9) |
| fade_u_5_30 | fade | 0.42 / 0 / 2 | 0.40 / 0 / 5 | lo | 400 (169) | 1.50 | 47 (36) | 21 | 88 | 16.9 | -4.8 (9) |
| fade_n_1_5 | fade | 0.45 / 0 / 2 | 0.46 / 2 / 4 | lo | 400 (142) | 1.26 | 30 (25) | 14 | 86 | 22.7 | -19.3 (5) |
| fade_u_1_5 | fade | 0.45 / 0 / 2 | 0.46 / 1 / 4 | lo | 400 (142) | 1.26 | 32 (29) | 15 | 96 | 27.3 | -22.0 (4) |
| fade_peak | fade | 0.42 / 0 / 2 | 0.43 / 1 / 5 | lo | 402 (155) | 1.37 | 46 (35) | 18 | 95 | 15.6 | -4.0 (9) |
| peak_age | fade | 0.54 / 1 / 0 | 0.57 / 4 / 0 | hi | 406 (145) | 1.27 | 38 (24) | 22 | 68 | 24.3 | -8.8 (9) |
| rep_5 | repeat | 0.54 / 1 / 0 | 0.54 / 2 / 1 | hi | 400 (156) | 1.38 | 28 (35) | 34 | 80 | 53.6 | -51.2 (0) |
| rep_30 | repeat | 0.57 / 1 / 0 | 0.55 / 3 / 1 | hi | 400 (167) | 1.48 | 26 (33) | 35 | 74 | 53.6 | -51.2 (0) |
| top_30 | repeat | 0.54 / 0 / 1 | 0.48 / 2 / 5 | lo | 401 (135) | 1.19 | 32 (26) | 18 | 78 | 22.3 | -17.4 (6) |
| repu_30 | repeat | 0.54 / 0 / 0 | 0.52 / 4 / 1 | hi | 400 (159) | 1.41 | 26 (33) | 35 | 72 | 53.6 | -51.3 (0) |
| dir_30 | flow | 0.45 / 0 / 2 | 0.42 / 0 / 5 | lo | 401 (132) | 1.17 | 23 (29) | 19 | 95 | 44.1 | -41.7 (0) |
| dir_5 | flow | 0.45 / 0 / 1 | 0.42 / 2 / 6 | lo | 401 (149) | 1.32 | 40 (27) | 19 | 81 | 13.9 | -8.0 (9) |
| ap_1 | approach | 0.44 / 0 / 2 | 0.46 / 1 / 5 | lo | 400 (157) | 1.39 | 37 (34) | 14 | 99 | 19.5 | -15.7 (5) |
| ap_5 | approach | 0.48 / 0 / 1 | 0.47 / 0 / 3 | lo | 400 (152) | 1.35 | 40 (27) | 11 | 109 | 16.1 | -11.2 (9) |
| ap_30 | approach | 0.51 / 0 / 0 | 0.51 / 1 / 2 | hi | 400 (172) | 1.52 | 40 (38) | 42 | 42 | 26.1 | -22.9 (5) |
| gap_pct | approach | 0.55 / 1 / 0 | 0.48 / 4 / 4 | lo | 400 (93) | 0.82 | 11 (12) | 8 | 102 | 50.1 | -47.5 (1) |
| rng30 | approach | 0.57 / 1 / 0 | 0.55 / 2 / 1 | hi | 400 (177) | 1.57 | 45 (44) | 42 | 50 | 22.0 | -19.6 (5) |
| share_10_60 | approach | 0.44 / 0 / 1 | 0.39 / 0 / 6 | lo | 400 (185) | 1.64 | 53 (43) | 18 | 113 | 18.7 | -4.3 (9) |
| depth_pct | leg | 0.64 / 3 / 0 | 0.65 / 6 / 0 | hi | 400 (233) | 2.06 | 55 (44) | 40 | 51 | 20.7 | -1.6 (10) |
| depth_V | leg | 0.59 / 1 / 0 | 0.61 / 7 / 0 | hi | 400 (231) | 2.05 | 47 (34) | 22 | 81 | 20.8 | -2.1 (10) |
| v_pct | leg | 0.55 / 0 / 0 | 0.53 / 1 / 1 | hi | 400 (147) | 1.30 | 21 (26) | 40 | 36 | 49.2 | -46.6 (0) |

Controls (the spec's own gates through the same machinery): approach share >= 0.2: kept 1737, dd 16.9 %, ex-UAI 122 %, UAI -4.4 %, refused long 142, lift 1.93, cut 47 % / gave up 9 %; approach share >= 0.33: kept 1357, dd 13.7 %, ex-UAI 91 %, UAI -1.2 %, refused long 266, lift 1.47, cut 63 % / gave up 34 %; depth <= 10 V: kept 1794, dd 20.7 %, ex-UAI 95 %, UAI -5.6 %, refused long 143, lift 2.48, cut 36 % / gave up 9 %; depth <= 15 V: kept 1919, dd 20.7 %, ex-UAI 103 %, UAI -14.9 %, refused long 69, lift 3.09, cut 26 % / gave up 2 %; wick age <= 6 h: kept 722, dd 7.6 %, ex-UAI 67 %, UAI 1.6 %, refused long 366, lift 1.02, cut 88 % / gave up 64 %.

Reading (mine): (1) **No cell differs by the rule (0 of 216 on the base, 0 of 198 on top of depth ≤ 10 V).** (2) The owner's three: **fade** cuts as much of the long loss as the old approach-share gate but at twice the cost (fade_peak lo 20 %: 46 % for 18 %; share ≥ 0.2: 47 % for 9 %); **speed** `reln_30` hi 20 %: cuts 42 % (27 % without the stack) for 28 % of the rest's profit, ex-UAI money 56 %, and the largest drawdown of a coin without UAI rises from 22.6 to 26.1 %; **repeat** `rep_5` / `rep_30` hi 20 %: cut 28 % / 26 % of the long loss for 34 % / 35 % of the rest's profit (more given up than cut), ex-UAI money 80 % / 74 %, no stack fill refused, UAI stays at −51.2 %. (3) The drawdown 14.7–16.9 % of the best-ranked cells is the UAI stack: they refuse 9–10 of its 10 fills whatever their lift (0.8 – 2.2), and the drawdown of the coins without UAI (14.6 – 16.9 %) is inside the range of a random 30 % refusal (p5 / p50 / p95 = 12.1 / 16.7 / 23.6 %). (4) The lift of the best cells (`depth_V` hi 10 % 2.30 / 2.73, `share_10_60` lo 10 % 2.08 / 2.38, `fade_u_5_30` lo 10 % 1.81 / 1.81, `ap_5` lo 10 % 1.77 / 1.83; first / second half of the month) is stable between the halves; 49 of 216 cells have lift > 1.2 in both halves, 20 the opposite way in both.

## Result 3 — per coin, the fills held over 120 s against the rest

The 17 coins with ≥ 30 trades, all in % of the coin's base capital (one capital for the three rows of a coin), Sharpe on the 31 daily returns, MFE / MAE before fees, $ last; all 56 coins: `per-coin-long-vs-rest.csv`. The base against the three best-ranked filters per coin: `tables.md` §2, `per-coin-filter-*.csv`.

| coin | group | trades | net % | gross profit % | gross loss % | max dd % | Sharpe | best % | worst % | max losses in a row | win % | MFE med / min % | MAE med / worst % | capital $ | $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| AGTUSDT | all | 109 | 37.2 | 43.3 | -6.1 | 2.3 | 0.55 | 9.8 | -5.6 | 5 | 83 | 2.69 / 0.00 | -2.67 / -27.52 | 3000 | 1117 |
| AGTUSDT | long | 46 | -0.1 | 6.0 | -6.1 | 2.7 | -0.01 | 4.1 | -5.6 | 5 | 59 | 2.10 / 0.00 | -4.33 / -27.52 | 3000 | -3 |
| AGTUSDT | rest | 63 | 37.3 | 37.3 | 0.0 | 0.0 | 0.53 | 9.8 | 0.2 | 0 | 100 | 3.00 / 0.65 | -1.67 / -18.42 | 3000 | 1120 |
| AINUSDT | all | 168 | 15.8 | 27.4 | -11.6 | 4.2 | 0.32 | 12.1 | -7.5 | 6 | 67 | 1.53 / 0.00 | -2.16 / -14.26 | 4000 | 632 |
| AINUSDT | long | 81 | -6.7 | 4.5 | -11.3 | 6.7 | -0.41 | 3.2 | -7.5 | 7 | 37 | 1.04 / 0.00 | -4.15 / -14.26 | 4000 | -270 |
| AINUSDT | rest | 87 | 22.5 | 22.9 | -0.4 | 0.2 | 0.48 | 12.1 | -1.6 | 1 | 95 | 2.12 / 0.17 | -1.01 / -6.25 | 4000 | 901 |
| AKEUSDT | all | 65 | 8.4 | 14.4 | -6.0 | 4.1 | 0.25 | 5.4 | -8.2 | 5 | 75 | 1.46 / 0.01 | -1.35 / -10.30 | 3000 | 253 |
| AKEUSDT | long | 18 | -2.3 | 3.4 | -5.7 | 5.5 | -0.11 | 4.0 | -8.2 | 8 | 39 | 1.39 / 0.01 | -3.85 / -10.30 | 3000 | -69 |
| AKEUSDT | rest | 47 | 10.7 | 11.1 | -0.3 | 0.2 | 0.37 | 5.4 | -0.5 | 3 | 89 | 1.49 / 0.28 | -1.01 / -4.95 | 3000 | 322 |
| ARIAUSDT | all | 90 | 2.2 | 7.7 | -5.5 | 2.8 | 0.13 | 2.2 | -5.6 | 4 | 68 | 0.64 / 0.03 | -0.89 / -11.25 | 3000 | 67 |
| ARIAUSDT | long | 1 | 0.3 | 0.3 | 0.0 | 0.0 | 0.18 | 2.1 | 2.1 | 0 | 100 | 2.11 / 2.11 | -1.86 / -1.86 | 3000 | 10 |
| ARIAUSDT | rest | 89 | 1.9 | 7.4 | -5.5 | 2.8 | 0.13 | 2.2 | -5.6 | 4 | 67 | 0.64 / 0.03 | -0.86 / -11.25 | 3000 | 56 |
| BTRUSDT | all | 66 | 1.4 | 9.3 | -7.8 | 4.0 | 0.03 | 5.9 | -5.6 | 6 | 64 | 0.50 / 0.00 | -0.67 / -11.13 | 2000 | 29 |
| BTRUSDT | long | 9 | -5.7 | 0.4 | -6.1 | 5.7 | -0.28 | 0.8 | -5.6 | 4 | 22 | 0.54 / 0.00 | -3.84 / -11.13 | 2000 | -115 |
| BTRUSDT | rest | 57 | 7.2 | 8.9 | -1.7 | 0.8 | 0.20 | 5.9 | -1.4 | 4 | 70 | 0.49 / 0.00 | -0.48 / -3.80 | 2000 | 143 |
| BULLAUSDT | all | 115 | 17.3 | 25.2 | -7.9 | 3.9 | 0.37 | 10.6 | -12.8 | 4 | 77 | 1.56 / 0.00 | -1.57 / -15.11 | 3500 | 605 |
| BULLAUSDT | long | 33 | -6.4 | 1.2 | -7.6 | 6.4 | -0.29 | 2.5 | -12.8 | 5 | 33 | 0.87 / 0.00 | -2.08 / -15.11 | 3500 | -224 |
| BULLAUSDT | rest | 82 | 23.7 | 24.0 | -0.3 | 0.2 | 0.42 | 10.6 | -1.5 | 1 | 94 | 1.76 / 0.00 | -1.06 / -8.05 | 3500 | 829 |
| CYBERUSDT | all | 34 | -0.1 | 1.1 | -1.2 | 0.7 | -0.14 | 1.6 | -1.9 | 4 | 50 | 0.16 / 0.00 | -0.45 / -2.87 | 3000 | -4 |
| CYBERUSDT | rest | 34 | -0.1 | 1.1 | -1.2 | 0.7 | -0.14 | 1.6 | -1.9 | 4 | 50 | 0.16 / 0.00 | -0.45 / -2.87 | 3000 | -4 |
| EVAAUSDT | all | 44 | 9.9 | 12.6 | -2.6 | 1.3 | 0.26 | 3.6 | -2.5 | 3 | 80 | 0.92 / 0.13 | -0.55 / -3.24 | 1500 | 149 |
| EVAAUSDT | long | 7 | -2.3 | 0.0 | -2.3 | 2.3 | -0.24 | -0.4 | -2.5 | 7 | 0 | 0.50 / 0.13 | -1.26 / -3.10 | 1500 | -35 |
| EVAAUSDT | rest | 37 | 12.2 | 12.6 | -0.3 | 0.3 | 0.33 | 3.6 | -0.8 | 1 | 95 | 1.15 / 0.40 | -0.48 / -3.24 | 1500 | 184 |
| IDOLUSDT | all | 359 | 0.9 | 23.0 | -22.1 | 5.6 | 0.03 | 4.3 | -9.3 | 9 | 69 | 0.63 / 0.00 | -0.64 / -13.35 | 4500 | 41 |
| IDOLUSDT | long | 28 | -10.2 | 0.1 | -10.3 | 10.2 | -0.31 | 0.3 | -6.8 | 19 | 7 | 0.45 / 0.01 | -5.21 / -8.62 | 4500 | -460 |
| IDOLUSDT | rest | 331 | 11.1 | 22.9 | -11.8 | 3.1 | 0.41 | 4.3 | -9.3 | 6 | 74 | 0.64 / 0.00 | -0.57 / -13.35 | 4500 | 501 |
| LYNUSDT | all | 42 | -16.9 | 3.7 | -20.6 | 16.9 | -0.29 | 3.1 | -9.3 | 12 | 33 | 0.60 / 0.00 | -2.79 / -16.51 | 2500 | -423 |
| LYNUSDT | long | 27 | -20.5 | 0.0 | -20.5 | 20.5 | -0.33 | 0.2 | -9.3 | 16 | 7 | 0.47 / 0.00 | -4.43 / -16.51 | 2500 | -513 |
| LYNUSDT | rest | 15 | 3.6 | 3.6 | -0.1 | 0.1 | 0.25 | 3.1 | -0.2 | 3 | 80 | 0.88 / 0.41 | -0.63 / -3.46 | 2500 | 89 |
| PARTIUSDT | all | 47 | 8.1 | 10.6 | -2.5 | 1.0 | 0.29 | 5.5 | -4.3 | 3 | 74 | 1.96 / 0.14 | -0.86 / -6.83 | 3500 | 282 |
| PARTIUSDT | long | 10 | -2.0 | 0.3 | -2.3 | 2.0 | -0.32 | 1.9 | -4.3 | 4 | 20 | 0.99 / 0.19 | -3.07 / -5.73 | 3500 | -70 |
| PARTIUSDT | rest | 37 | 10.1 | 10.3 | -0.2 | 0.2 | 0.32 | 5.5 | -0.8 | 2 | 89 | 2.11 / 0.14 | -0.57 / -6.83 | 3500 | 352 |
| PTBUSDT | all | 38 | -10.9 | 7.6 | -18.5 | 15.4 | -0.16 | 6.0 | -13.4 | 6 | 58 | 0.68 / 0.00 | -1.65 / -18.03 | 2500 | -271 |
| PTBUSDT | long | 22 | -17.5 | 0.9 | -18.5 | 17.6 | -0.25 | 2.3 | -13.4 | 6 | 27 | 0.16 / 0.00 | -4.20 / -18.03 | 2500 | -438 |
| PTBUSDT | rest | 16 | 6.7 | 6.7 | 0.0 | 0.0 | 0.20 | 6.0 | 0.1 | 0 | 100 | 1.27 / 0.28 | -1.06 / -2.96 | 2500 | 167 |
| QUSDT | all | 233 | -7.4 | 40.9 | -48.3 | 22.6 | -0.10 | 8.0 | -27.8 | 9 | 68 | 1.40 / 0.00 | -1.66 / -32.45 | 4000 | -296 |
| QUSDT | long | 94 | -41.4 | 6.5 | -47.9 | 41.9 | -0.35 | 6.8 | -27.8 | 23 | 29 | 0.98 / 0.00 | -6.05 / -32.45 | 4000 | -1657 |
| QUSDT | rest | 139 | 34.0 | 34.4 | -0.4 | 0.2 | 0.44 | 8.0 | -1.0 | 2 | 95 | 1.57 / 0.00 | -0.72 / -13.29 | 4000 | 1360 |
| SIRENUSDT | all | 57 | -9.3 | 3.7 | -13.0 | 12.2 | -0.14 | 3.0 | -13.5 | 10 | 54 | 1.11 / 0.00 | -2.36 / -15.10 | 5000 | -463 |
| SIRENUSDT | long | 27 | -12.2 | 0.4 | -12.6 | 12.4 | -0.18 | 1.5 | -13.5 | 12 | 26 | 0.62 / 0.00 | -5.32 / -15.10 | 5000 | -608 |
| SIRENUSDT | rest | 30 | 2.9 | 3.3 | -0.4 | 0.2 | 0.34 | 3.0 | -1.1 | 3 | 80 | 1.39 / 0.00 | -0.65 / -3.59 | 5000 | 145 |
| TAUSDT | all | 35 | 3.1 | 3.9 | -0.8 | 0.5 | 0.27 | 2.2 | -1.5 | 4 | 77 | 0.78 / 0.02 | -0.42 / -6.53 | 3000 | 94 |
| TAUSDT | long | 3 | -0.2 | 0.2 | -0.4 | 0.2 | -0.18 | 1.1 | -1.5 | 1 | 33 | 2.29 / 0.43 | -4.87 / -6.53 | 3000 | -5 |
| TAUSDT | rest | 32 | 3.3 | 3.7 | -0.5 | 0.4 | 0.26 | 2.2 | -1.1 | 3 | 81 | 0.75 / 0.02 | -0.36 / -3.34 | 3000 | 99 |
| THEUSDT | all | 39 | 3.0 | 3.7 | -0.7 | 0.6 | 0.18 | 3.5 | -0.8 | 4 | 79 | 0.32 / 0.00 | -0.21 / -3.66 | 2000 | 60 |
| THEUSDT | rest | 39 | 3.0 | 3.7 | -0.7 | 0.6 | 0.18 | 3.5 | -0.8 | 4 | 79 | 0.32 / 0.00 | -0.21 / -3.66 | 2000 | 60 |
| UAIUSDT | all | 83 | -51.2 | 8.7 | -60.0 | 53.6 | -0.28 | 7.2 | -33.5 | 19 | 42 | 2.18 / 0.00 | -6.30 / -37.42 | 5000 | -2561 |
| UAIUSDT | long | 58 | -58.5 | 1.5 | -60.0 | 58.9 | -0.31 | 3.0 | -33.5 | 24 | 17 | 1.62 / 0.00 | -13.69 / -37.42 | 5000 | -2923 |
| UAIUSDT | rest | 25 | 7.3 | 7.3 | 0.0 | 0.0 | 0.33 | 7.2 | 0.6 | 0 | 100 | 2.69 / 0.63 | -0.85 / -7.11 | 5000 | 363 |

Reading: on 10 of the 17 coins ≥ 90 % of the gross loss sits in the long-held fills (AGT AIN AKE BULLA LYN PARTI PTB Q SIREN UAI), on 3 (ARIA CYBER THE) none does, IDOL 47 %, TAU 44 %, BTR 78 %, EVAA 88 %; on the 6 heaviest coins 339 of 564 long-held fills and −5 684 of the −7 934 $; UAI alone −2 923 $ (stack −1 569), Q −1 657, SIREN −608, LYN −513, IDOL −460, PTB −438.

## Attacks on my own reading (what was not checked is listed in Weak points)

1. **Halves** — see Result 2 (4). 2. **Label threshold** (episode level; `label-threshold.csv`): `reln_30` AUC 0.51 / 0.60 / 0.60 at > 60 / 120 / 300 s (3 / 4 / 0 coins up, eligible 18 / 12 / 3): the separation is not made by the 120 s line, it grows with the threshold. 3. **The stack**: the share of long-held fills by the place in the episode 22 % (first fill, 985) → 30 % → 33 % → 37 % → 50 % (fifth and later, 120): the later rungs of a deep stack are the long ones (the cap / depth gates of the spec act on the same fills). 4. **The clock** — Result 1 (4). 5. **Random refusal** per cell size (300 draws): lift p95 1.19 / 1.13 / 1.09 at q 10 / 20 / 30 %, 36 / 35 / 32 of 72 cells per q are above it (chance ≈ 4), most of them depth, approach share and their fade twins. 6. **Look-ahead**: the same fill on a tape cut at te: 423 fills, 0 differ; a blown-up future changes nothing (test).

## Weak points

- ONE month, seen data; trials added by this record: 264 separation tests (44 features × 3 adjustments × 2 levels) + 88 on the loss label + 414 filter cells + 5 controls + 3 label thresholds; the critic's count of cells looked at on this month was already above 700. The family null covers the 44 features, not these other trials.
- The episode level has 12 coins; «4 coins up, 0 down» is four coins. Most coins have 1–7 episodes of each class; 37 of 56 coins have a long-held fill at all.
- Features are evaluated at te = t_in − 4 ms: a rule that cancels a resting order has to beat the fill by 4 ms (latency is the spec's H3, titrated alone, not measured here); features at the instant the order is placed were not tested, and they would see an earlier, weaker tape.
- The label is the centre exit's hold; with another exit (the E1 / E2 exit lists) the long-held set changes.
- The drawdown column is dominated by one stack of one coin; the lift and the separation count are the cleaner evidence. No exit rule, re-arming or maker queue effect is modelled: a refused fill is dropped, nothing re-armed (flags are models).
- Thresholds are pooled quantiles, not fitted per coin; no walk-forward. The side (hi / lo) of every cell is both tried, not chosen.

## Development paths (a direction, not a closure)

- **What works:** a separation is real and stable between the halves, but it lives on three axes the spec already knows — depth (in %, G-depth), the approach share (G3) and the slow-clock regime. The new tape features add a tail of information only through `reln_30` (busy then quiet) and the raw print rate; with depth and share removed no tape feature passes the episode-level family null.
- **Why:** a fill that arrives after the burst has passed is a drift to the level, not a sweep: no taker flow is left to take the price back, so the return takes the clock of a quiet tape. This reads against «enter after the fade»; entering on the fast sweep (accelerating tape, high approach speed) is where the returns are quick.
- **Next (cheap first):** (1) a gate on the sum, not on one feature: `share_10_60` ≥ 0.2 OR (`reln_30` low and `ap_1` high) as one cell on the R1 clock, so the 4-ms pull has a measured meaning; (2) the same separation on the R1 event clock (R1 gives sub-second windows; here the windows are 1 s and up); (3) a count of the same features on a second month (R7, the owner's decision) before any cell is run; (4) a label by the loss (net < 0 or MAE past a depth) instead of the time, on the E2 exits, to take the clock out; (5) per-stack features (the sum of the stack, the count of filled rungs) for the stack-level exits of §5 item 1.

## Files (this directory)

`features.csv.gz` (1 998 rows: labels, the stored fill columns, 44 features) · `coin-counts.csv` · `facts.md` (all printed tables of the analysis, full) · `tables.md` (the per-coin tables, §1 long-held against the rest, §2 the three best filters against the base) · `separation-by-feature.csv`, `separation-per-coin.csv`, `separation-loss-label.csv` · `filter-cells.csv` (414 cells + base + 5 controls; columns: kept, refused, refused long / rest, $ of each, cut / given-up shares, ex-UAI and ex-six money, band counts, diff30, largest drawdown with and without UAI, UAI / AGT %, stack fills refused, lift, random p95, dd rank against random) · `halves.csv` · `label-threshold.csv` · `per-coin-long-vs-rest.csv` · `per-coin-filter-*.csv` · `run-feats.log`, `run-analyse.log` (the run with the full separation passes), `run-analyse-last.log`.
Code: `tools/p42/tk1125/wick_r4_feats.py`, `wick_r4_analyse.py`, `test_wick_r4.py`; it reuses `levers.CoinTape2`, `wick_e1_metrics.coin_metrics`; srv code dir `/data/tk1125/code-r4`, outputs `/data/tk1125/wick-r4`.
Reproduce (srv): `python wick_r4_feats.py /data/tk1125/wick-e1/run.npz r4-features.csv.gz 4` → copy it with `e1-exit-grid/base-per-coin.csv` and `p1a-phase-step/noise-band.csv` into one directory → `python wick_r4_analyse.py <dir> <out> 300` (`R4_REUSE_SEP=1` re-reads the stored separation csv and recomputes the rest).
