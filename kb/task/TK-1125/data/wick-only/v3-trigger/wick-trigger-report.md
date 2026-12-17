# TK-1125 wick-only v3: the entry trigger (arm the rungs when the coin's move starts, pull when it fades), PER COIN (executor, 17.12.2026)

Seen data 12.12.2025 - 13.11.2026, a description, nothing registered. The headline is a COUNT OF COINS, no total and no average. Same windows, selector, frozen variant, 500 $ a position, fees 1.4 / 3.5 bps, latency 4 ms as v2 rule a (live centre target, no time-out). Rows, trigger and nulls: `tools/p42/tk1125/wick_trigger.py`. Headline row fixed before the run: ladder A (40 / 55 / 80 sigma), 1-s range jump above the coin's own prior-30-min q99; 8 trigger rows in all.


## Counts of coins, 12.12.2025 - 13.11.2026

| row | coins_with_fills | up | down | beat_base | above_fam_p95 | below_fam_p5 | never_fills_fam | mean_fill_share_fam | mean_share_ge_fam | up_null_fam_p5_p50_p95 | up_null_fam_draws_ge | beat_base_null_fam_p5_p50_p95 | beat_base_null_fam_draws_ge | above_tim_p95 | below_tim_p5 | never_fills_tim | mean_fill_share_tim | mean_share_ge_tim | up_null_tim_p5_p50_p95 | up_null_tim_draws_ge | beat_base_null_tim_p5_p50_p95 | beat_base_null_tim_draws_ge |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| v3 headline: ladder A, 1-s range jump above the coin's own q99 | 69 | 52 | 17 | 13 | 5 | 1 | 0 | 0.932 | 0.497 | 46 / 48 / 52 | 53 | 10 / 12 / 13 | 240 | 29 | 1 | 0 | 0.652 | 0.348 | 26 / 32 / 37 | 0 | 4 / 6 / 9 | 0 |
| v2 gate headline: ladder A, 1-s range >= 1.5 sigma | 66 | 51 | 15 | 13 | 9 | 2 | 0 | 0.870 | 0.446 | 40 / 44 / 47 | 0 | 9 / 11 / 13 | 55 | 32 | 3 | 0 | 0.516 | 0.330 | 18 / 23 / 29 | 0 | 3 / 5 / 7 | 0 |
| control: ladder A always armed | 71 | 53 | 18 | 12 |  |  |  |  |  |  |  |  |  |  |  |  |  |  |  |  |  |  |

The v3 headline against the others, per coin, on the same episodes (above = coins where v3 earns more; ties within 0.005 $):

| comparison | coins | above | below | equal | p_two_sided |
|---|---|---|---|---|---|
| v3 vs v2 gate head, on the union of their episodes | 69 | 24 | 26 | 19 | 0.8877 |
| v3 vs v2 gate head, on v3's episodes | 69 | 24 | 26 | 19 | 0.8877 |
| v3 vs control A always armed, on v3's episodes | 69 | 13 | 22 | 34 | 0.1755 |
| v3 vs control A always armed, on the union | 69 | 13 | 22 | 34 | 0.1755 |
| v3 vs the base's deep fills (>= 38 sigma), on v3's episodes | 69 | 28 | 41 | 0 | 0.1480 |
| v3 vs the base's deep fills (>= 38 sigma), on the union | 69 | 28 | 41 | 0 | 0.1480 |
| v2 gate head vs control A always armed, on v2's episodes | 66 | 18 | 30 | 18 | 0.1114 |
| v2 gate head vs the base's deep fills (>= 38 sigma), on v2's episodes | 66 | 25 | 41 | 0 | 0.0640 |

Every row, counts of coins (the row against the v2 head, the always-armed control of its ladder and the base's same-depth fills, on the row's own episodes):

| id | setting | coins_with_fills | coins_up | coins_down | fills | episodes | eps_up | eps_down | vs_v2head_above | vs_v2head_below | vs_v2head_p | vs_control_above | vs_control_below | vs_control_p | vs_basedeep_above | vs_basedeep_below | vs_basedeep_p |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | base: 5 known rungs, always armed, target frozen at the fill-moment centre, 600-s exit | 99 | 76 | 23 | 8533 | 563 | 412 | 151 | 73 | 26 | 0.000 | 74 | 25 | 0.000 | 69 | 30 | 0.000 |
| 1 | control: live ladder A (40, 55, 80) sigma, always armed | 71 | 53 | 18 | 1071 | 263 | 194 | 69 | 39 | 17 | 0.005 | 0 | 0 |  | 32 | 39 | 0.477 |
| 2 | control: live ladder B (55, 80) sigma, always armed | 60 | 45 | 15 | 451 | 174 | 130 | 44 | 23 | 37 | 0.092 | 0 | 0 |  | 39 | 21 | 0.027 |
| 3 | live: ladder A (40, 55, 80) sigma, moving (1-s range >= 1.5 sigma) | 66 | 51 | 15 | 830 | 220 | 161 | 59 | 0 | 0 |  | 18 | 30 | 0.111 | 25 | 41 | 0.064 |
| 4 | live: ladder A (40, 55, 80) sigma, moving (1-s range >= 5 sigma) | 59 | 44 | 15 | 606 | 179 | 129 | 50 | 20 | 27 | 0.382 | 18 | 37 | 0.014 | 19 | 40 | 0.009 |
| 5 | live: ladder A (40, 55, 80) sigma, moving (10-s range >= 8 sigma) | 66 | 50 | 16 | 843 | 226 | 167 | 59 | 19 | 26 | 0.371 | 17 | 31 | 0.059 | 28 | 38 | 0.268 |
| 6 | live: ladder A (40, 55, 80) sigma, moving (10-s range >= 20 sigma) | 61 | 48 | 13 | 667 | 191 | 136 | 55 | 16 | 33 | 0.021 | 16 | 39 | 0.003 | 22 | 39 | 0.040 |
| 7 | live: ladder B (55, 80) sigma, moving (1-s range >= 1.5 sigma) | 53 | 42 | 11 | 360 | 138 | 105 | 33 | 15 | 36 | 0.005 | 11 | 15 | 0.557 | 34 | 19 | 0.053 |
| 8 | live: ladder B (55, 80) sigma, moving (1-s range >= 5 sigma) | 46 | 34 | 12 | 280 | 112 | 80 | 32 | 15 | 29 | 0.049 | 15 | 20 | 0.500 | 27 | 19 | 0.302 |
| 9 | live: ladder B (55, 80) sigma, moving (10-s range >= 8 sigma) | 54 | 42 | 12 | 369 | 142 | 105 | 37 | 20 | 32 | 0.126 | 16 | 12 | 0.572 | 31 | 23 | 0.341 |
| 10 | live: ladder B (55, 80) sigma, moving (10-s range >= 20 sigma) | 50 | 39 | 11 | 307 | 122 | 91 | 31 | 14 | 34 | 0.006 | 11 | 25 | 0.029 | 27 | 23 | 0.672 |
| 11 | trigger: ladder A (40, 55, 80) sigma, ARM on a 1-s range jump above the coin's own prior-30-min q99 (floor 2 t | 69 | 52 | 17 | 946 | 240 | 173 | 67 | 24 | 26 | 0.888 | 13 | 22 | 0.175 | 28 | 41 | 0.148 |
| 12 | trigger: ladder A (40, 55, 80) sigma, ARM on a 1-s range jump above the coin's own prior-30-min q95 (floor 2 t | 69 | 52 | 17 | 978 | 244 | 177 | 67 | 29 | 21 | 0.322 | 9 | 18 | 0.122 | 29 | 40 | 0.228 |
| 13 | trigger: ladder A (40, 55, 80) sigma, ARM on a 1-s print count jump above the coin's own prior-30-min q99 (flo | 70 | 53 | 17 | 950 | 244 | 177 | 67 | 27 | 24 | 0.780 | 8 | 24 | 0.007 | 29 | 41 | 0.188 |
| 14 | trigger: ladder A (40, 55, 80) sigma, ARM on a 1-s print count jump above the coin's own prior-30-min q95 (flo | 70 | 53 | 17 | 986 | 249 | 181 | 68 | 29 | 22 | 0.401 | 9 | 19 | 0.087 | 29 | 41 | 0.188 |
| 15 | trigger: ladder B (55, 80) sigma, ARM on a 1-s range jump above the coin's own prior-30-min q99 (floor 2 ticks | 58 | 45 | 13 | 403 | 153 | 111 | 42 | 20 | 37 | 0.033 | 12 | 9 | 0.664 | 36 | 22 | 0.087 |
| 16 | trigger: ladder B (55, 80) sigma, ARM on a 1-s range jump above the coin's own prior-30-min q95 (floor 2 ticks | 58 | 44 | 14 | 414 | 157 | 115 | 42 | 20 | 37 | 0.033 | 7 | 8 | 1.000 | 37 | 21 | 0.048 |
| 17 | trigger: ladder B (55, 80) sigma, ARM on a 1-s print count jump above the coin's own prior-30-min q99 (floor 3 | 59 | 45 | 14 | 403 | 155 | 113 | 42 | 20 | 37 | 0.033 | 9 | 10 | 1.000 | 37 | 22 | 0.067 |
| 18 | trigger: ladder B (55, 80) sigma, ARM on a 1-s print count jump above the coin's own prior-30-min q95 (floor 3 | 59 | 45 | 14 | 416 | 159 | 118 | 41 | 21 | 37 | 0.048 | 10 | 6 | 0.454 | 38 | 21 | 0.036 |

## Counts of coins, 14.09 - 13.11.2026

| row | coins_with_fills | up | down | beat_base | above_fam_p95 | below_fam_p5 | never_fills_fam | mean_fill_share_fam | mean_share_ge_fam | up_null_fam_p5_p50_p95 | up_null_fam_draws_ge | beat_base_null_fam_p5_p50_p95 | beat_base_null_fam_draws_ge | above_tim_p95 | below_tim_p5 | never_fills_tim | mean_fill_share_tim | mean_share_ge_tim | up_null_tim_p5_p50_p95 | up_null_tim_draws_ge | beat_base_null_tim_p5_p50_p95 | beat_base_null_tim_draws_ge |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| v3 headline: ladder A, 1-s range jump above the coin's own q99 | 26 | 18 | 8 | 5 | 0 | 0 | 0 | 0.882 | 0.617 | 14 / 16 / 19 | 199 | 3 / 5 / 6 | 516 | 7 | 0 | 0 | 0.544 | 0.545 | 7 / 10 / 13 | 0 | 0 / 1 / 3 | 3 |
| v2 gate headline: ladder A, 1-s range >= 1.5 sigma | 25 | 18 | 7 | 5 | 2 | 0 | 0 | 0.820 | 0.581 | 13 / 15 / 17 | 49 | 2 / 3 / 5 | 108 | 7 | 0 | 0 | 0.438 | 0.464 | 5 / 8 / 10 | 0 | 0 / 1 / 2 | 0 |
| control: ladder A always armed | 26 | 19 | 7 | 6 |  |  |  |  |  |  |  |  |  |  |  |  |  |  |  |  |  |  |

The v3 headline against the others, per coin, on the same episodes (above = coins where v3 earns more; ties within 0.005 $):

| comparison | coins | above | below | equal | p_two_sided |
|---|---|---|---|---|---|
| v3 vs v2 gate head, on the union of their episodes | 26 | 11 | 7 | 8 | 0.4807 |
| v3 vs v2 gate head, on v3's episodes | 26 | 11 | 7 | 8 | 0.4807 |
| v3 vs control A always armed, on v3's episodes | 26 | 6 | 3 | 17 | 0.5078 |
| v3 vs control A always armed, on the union | 26 | 6 | 3 | 17 | 0.5078 |
| v3 vs the base's deep fills (>= 38 sigma), on v3's episodes | 26 | 11 | 15 | 0 | 0.5572 |
| v3 vs the base's deep fills (>= 38 sigma), on the union | 26 | 11 | 15 | 0 | 0.5572 |
| v2 gate head vs control A always armed, on v2's episodes | 25 | 8 | 9 | 8 | 1.0000 |
| v2 gate head vs the base's deep fills (>= 38 sigma), on v2's episodes | 25 | 11 | 14 | 0 | 0.6900 |

Every row, counts of coins (the row against the v2 head, the always-armed control of its ladder and the base's same-depth fills, on the row's own episodes):

| id | setting | coins_with_fills | coins_up | coins_down | fills | episodes | eps_up | eps_down | vs_v2head_above | vs_v2head_below | vs_v2head_p | vs_control_above | vs_control_below | vs_control_p | vs_basedeep_above | vs_basedeep_below | vs_basedeep_p |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0 | base: 5 known rungs, always armed, target frozen at the fill-moment centre, 600-s exit | 53 | 38 | 15 | 2113 | 120 | 85 | 35 | 37 | 16 | 0.005 | 36 | 17 | 0.013 | 33 | 20 | 0.098 |
| 1 | control: live ladder A (40, 55, 80) sigma, always armed | 26 | 19 | 7 | 288 | 54 | 38 | 16 | 11 | 8 | 0.648 | 0 | 0 |  | 11 | 15 | 0.557 |
| 2 | control: live ladder B (55, 80) sigma, always armed | 20 | 14 | 6 | 124 | 38 | 25 | 13 | 7 | 11 | 0.481 | 0 | 0 |  | 13 | 7 | 0.263 |
| 3 | live: ladder A (40, 55, 80) sigma, moving (1-s range >= 1.5 sigma) | 25 | 18 | 7 | 225 | 51 | 36 | 15 | 0 | 0 |  | 8 | 9 | 1.000 | 11 | 14 | 0.690 |
| 4 | live: ladder A (40, 55, 80) sigma, moving (1-s range >= 5 sigma) | 18 | 13 | 5 | 168 | 42 | 29 | 13 | 5 | 9 | 0.424 | 5 | 12 | 0.143 | 7 | 11 | 0.481 |
| 5 | live: ladder A (40, 55, 80) sigma, moving (10-s range >= 8 sigma) | 25 | 19 | 6 | 229 | 51 | 37 | 14 | 5 | 6 | 1.000 | 7 | 9 | 0.804 | 10 | 15 | 0.424 |
| 6 | live: ladder A (40, 55, 80) sigma, moving (10-s range >= 20 sigma) | 23 | 17 | 6 | 184 | 43 | 30 | 13 | 3 | 12 | 0.035 | 6 | 12 | 0.238 | 7 | 16 | 0.093 |
| 7 | live: ladder B (55, 80) sigma, moving (1-s range >= 1.5 sigma) | 19 | 14 | 5 | 97 | 35 | 24 | 11 | 5 | 11 | 0.210 | 3 | 7 | 0.344 | 10 | 9 | 1.000 |
| 8 | live: ladder B (55, 80) sigma, moving (1-s range >= 5 sigma) | 16 | 11 | 5 | 72 | 27 | 18 | 9 | 3 | 11 | 0.057 | 1 | 10 | 0.012 | 8 | 8 | 1.000 |
| 9 | live: ladder B (55, 80) sigma, moving (10-s range >= 8 sigma) | 20 | 16 | 4 | 98 | 35 | 24 | 11 | 7 | 10 | 0.629 | 3 | 7 | 0.344 | 11 | 9 | 0.824 |
| 10 | live: ladder B (55, 80) sigma, moving (10-s range >= 20 sigma) | 18 | 13 | 5 | 81 | 32 | 22 | 10 | 4 | 12 | 0.077 | 2 | 11 | 0.022 | 7 | 11 | 0.481 |
| 11 | trigger: ladder A (40, 55, 80) sigma, ARM on a 1-s range jump above the coin's own prior-30-min q99 (floor 2 t | 26 | 18 | 8 | 259 | 54 | 38 | 16 | 11 | 7 | 0.481 | 6 | 3 | 0.508 | 11 | 15 | 0.557 |
| 12 | trigger: ladder A (40, 55, 80) sigma, ARM on a 1-s range jump above the coin's own prior-30-min q95 (floor 2 t | 26 | 18 | 8 | 265 | 54 | 38 | 16 | 11 | 7 | 0.481 | 5 | 2 | 0.453 | 11 | 15 | 0.557 |
| 13 | trigger: ladder A (40, 55, 80) sigma, ARM on a 1-s print count jump above the coin's own prior-30-min q99 (flo | 26 | 18 | 8 | 255 | 54 | 40 | 14 | 9 | 8 | 1.000 | 4 | 5 | 1.000 | 11 | 15 | 0.557 |
| 14 | trigger: ladder A (40, 55, 80) sigma, ARM on a 1-s print count jump above the coin's own prior-30-min q95 (flo | 26 | 18 | 8 | 268 | 54 | 40 | 14 | 10 | 8 | 0.815 | 4 | 3 | 1.000 | 12 | 14 | 0.845 |
| 15 | trigger: ladder B (55, 80) sigma, ARM on a 1-s range jump above the coin's own prior-30-min q99 (floor 2 ticks | 20 | 15 | 5 | 109 | 37 | 24 | 13 | 8 | 10 | 0.815 | 2 | 5 | 0.453 | 11 | 9 | 0.824 |
| 16 | trigger: ladder B (55, 80) sigma, ARM on a 1-s range jump above the coin's own prior-30-min q95 (floor 2 ticks | 20 | 14 | 6 | 113 | 38 | 25 | 13 | 6 | 12 | 0.238 | 1 | 5 | 0.219 | 11 | 9 | 0.824 |
| 17 | trigger: ladder B (55, 80) sigma, ARM on a 1-s print count jump above the coin's own prior-30-min q99 (floor 3 | 20 | 14 | 6 | 106 | 37 | 25 | 12 | 6 | 11 | 0.332 | 2 | 5 | 0.453 | 11 | 9 | 0.824 |
| 18 | trigger: ladder B (55, 80) sigma, ARM on a 1-s print count jump above the coin's own prior-30-min q95 (floor 3 | 20 | 14 | 6 | 113 | 38 | 26 | 12 | 6 | 12 | 0.238 | 3 | 3 | 1.000 | 11 | 9 | 0.824 |

## Armed share of the selector seconds, windows that ran

| id | setting | windows | windows_armed | share_median | share_p90 | share_mean |
|---|---|---|---|---|---|---|
| 0 | base: 5 known rungs, always armed, target frozen at the fill-moment centre, 600-s exit | 5707 | 5707 | 1.000 | 1.000 | 1.000 |
| 1 | control: live ladder A (40, 55, 80) sigma, always armed | 5707 | 5707 | 1.000 | 1.000 | 1.000 |
| 2 | control: live ladder B (55, 80) sigma, always armed | 5707 | 5707 | 1.000 | 1.000 | 1.000 |
| 3 | live: ladder A (40, 55, 80) sigma, moving (1-s range >= 1.5 sigma) | 5707 | 5666 | 0.026 | 0.053 | 0.032 |
| 4 | live: ladder A (40, 55, 80) sigma, moving (1-s range >= 5 sigma) | 5707 | 5257 | 0.001 | 0.004 | 0.002 |
| 5 | live: ladder A (40, 55, 80) sigma, moving (10-s range >= 8 sigma) | 5707 | 5083 | 0.006 | 0.021 | 0.010 |
| 6 | live: ladder A (40, 55, 80) sigma, moving (10-s range >= 20 sigma) | 5707 | 1823 | 0.000 | 0.003 | 0.001 |
| 7 | live: ladder B (55, 80) sigma, moving (1-s range >= 1.5 sigma) | 5707 | 5666 | 0.026 | 0.053 | 0.032 |
| 8 | live: ladder B (55, 80) sigma, moving (1-s range >= 5 sigma) | 5707 | 5257 | 0.001 | 0.004 | 0.002 |
| 9 | live: ladder B (55, 80) sigma, moving (10-s range >= 8 sigma) | 5707 | 5083 | 0.006 | 0.021 | 0.010 |
| 10 | live: ladder B (55, 80) sigma, moving (10-s range >= 20 sigma) | 5707 | 1823 | 0.000 | 0.003 | 0.001 |
| 11 | trigger: ladder A (40, 55, 80) sigma, ARM on a 1-s range jump above the coin's own prior-30-min q99 (floor 2 t | 5707 | 5643 | 0.132 | 0.189 | 0.136 |
| 12 | trigger: ladder A (40, 55, 80) sigma, ARM on a 1-s range jump above the coin's own prior-30-min q95 (floor 2 t | 5707 | 5678 | 0.319 | 0.385 | 0.315 |
| 13 | trigger: ladder A (40, 55, 80) sigma, ARM on a 1-s print count jump above the coin's own prior-30-min q99 (flo | 5707 | 5652 | 0.158 | 0.241 | 0.166 |
| 14 | trigger: ladder A (40, 55, 80) sigma, ARM on a 1-s print count jump above the coin's own prior-30-min q95 (flo | 5707 | 5680 | 0.331 | 0.408 | 0.332 |
| 15 | trigger: ladder B (55, 80) sigma, ARM on a 1-s range jump above the coin's own prior-30-min q99 (floor 2 ticks | 5707 | 5643 | 0.132 | 0.189 | 0.136 |
| 16 | trigger: ladder B (55, 80) sigma, ARM on a 1-s range jump above the coin's own prior-30-min q95 (floor 2 ticks | 5707 | 5678 | 0.319 | 0.385 | 0.315 |
| 17 | trigger: ladder B (55, 80) sigma, ARM on a 1-s print count jump above the coin's own prior-30-min q99 (floor 3 | 5707 | 5652 | 0.158 | 0.241 | 0.166 |
| 18 | trigger: ladder B (55, 80) sigma, ARM on a 1-s print count jump above the coin's own prior-30-min q95 (floor 3 | 5707 | 5680 | 0.331 | 0.408 | 0.332 |

## Per coin, all

| coin | episodes | base: fills, $ | v3: fills, $ | v3 timing null p5 / p95 (share of draws that filled) | v2 gate: fills, $ | v2 timing null p5 / p95 (share of draws that filled) | control A: fills, $ | on v3's episodes: v3 / v2 / control / base-deep $ |
|---|---|---|---|---|---|---|---|---|
| AINUSDT | 22 | 567, 551 | 63, 123 | -110 / 236 (1.00) | 60, 143 | -102 / 170 (1.00) | 70, 85 | 123 / 143 / 77 / 156 |
| ESPORTSUSDT | 22 | 453, 676 | 74, 356 | -242 / 203 (1.00) | 63, 288 | -236 / 111 (0.99) | 82, 365 | 356 / 288 / 365 / 567 |
| UAIUSDT | 18 | 181, -264 | 46, -258 | -518 / 168 (1.00) | 34, -148 | -478 / 116 (1.00) | 58, -55 | -258 / -148 / -55 / -200 |
| AKEUSDT | 17 | 535, 936 | 86, 234 | -161 / 281 (1.00) | 84, 339 | -127 / 259 (1.00) | 90, 262 | 234 / 339 / 261 / 211 |
| BRUSDT | 18 | 244, 1552 | 48, 482 | 24 / 249 (1.00) | 43, 506 | 2 / 154 (1.00) | 52, 522 | 482 / 506 / 518 / 631 |
| BULLAUSDT | 21 | 293, 578 | 32, 265 | 16 / 154 (1.00) | 26, 230 | 3 / 107 (0.96) | 37, 292 | 265 / 230 / 254 / 85 |
| LABUSDT | 15 | 133, 179 | 39, -338 | -348 / 116 (1.00) | 40, -324 | -318 / 107 (0.99) | 43, -287 | -338 / -324 / -324 / 112 |
| SKYAIUSDT | 17 | 599, 703 | 38, 77 | -36 / 66 (1.00) | 34, 81 | -32 / 37 (0.99) | 39, 85 | 77 / 81 / 85 / 73 |
| AGTUSDT | 11 | 143, 70 | 42, -34 | -141 / 175 (1.00) | 34, 59 | -86 / 161 (1.00) | 50, -43 | -34 / 59 / -53 / 176 |
| SIRENUSDT | 18 | 526, 2319 | 27, 537 | 10 / 261 (0.99) | 24, 489 | 3 / 196 (0.95) | 27, 537 | 537 / 489 / 537 / 564 |
| BLUAIUSDT | 16 | 181, 158 | 18, 212 | 7 / 109 (0.92) | 13, 168 | 7 / 93 (0.60) | 19, 219 | 212 / 168 / 219 / 59 |
| CLOUSDT | 10 | 71, 265 | 11, 118 | -1 / 58 (0.84) | 11, 123 | 2 / 43 (0.41) | 12, 106 | 118 / 123 / 106 / 55 |
| JCTUSDT | 11 | 67, 62 | 11, 16 | -11 / 21 (0.91) | 11, 16 | -14 / 14 (0.76) | 12, 26 | 16 / 16 / 26 / -10 |
| LYNUSDT | 5 | 74, 313 | 18, 152 | -17 / 100 (0.99) | 18, 155 | -17 / 69 (0.97) | 18, 152 | 152 / 155 / 152 / 176 |
| NAORISUSDT | 10 | 82, 320 | 11, 29 | -79 / 88 (0.85) | 10, 30 | -73 / 69 (0.72) | 14, 39 | 29 / 30 / 39 / 61 |
| PIPPINUSDT | 10 | 111, 7 | 12, -39 | -101 / 31 (0.92) | 10, -71 | -76 / 21 (0.69) | 12, -67 | -39 / -71 / -67 / 23 |
| BASUSDT | 6 | 41, 2 | 10, 48 | -41 / 54 (0.86) | 9, 40 | -30 / 49 (0.66) | 10, 48 | 48 / 40 / 48 / 2 |
| MUSDT | 9 | 60, 258 | 11, 145 | 4 / 87 (0.61) | 5, 49 | 4 / 73 (0.21) | 12, 149 | 145 / 49 / 145 / 44 |
| PROMUSDT | 5 | 46, 27 | 12, 46 | -7 / 43 (0.78) | 9, 46 | -6 / 20 (0.25) | 12, 46 | 46 / 46 / 46 / 71 |
| TRADOORUSDT | 11 | 187, 946 | 30, 348 | 12 / 251 (0.95) | 31, 324 | 9 / 240 (0.88) | 33, 338 | 348 / 324 / 338 / 263 |
| ZEREBROUSDT | 9 | 49, 686 | 9, 181 | -3 / 134 (1.00) | 9, 185 | -2 / 105 (0.95) | 13, 211 | 181 / 185 / 168 / 187 |
| BANKUSDT | 6 | 78, 378 | 15, 305 | -7 / 274 (0.75) | 15, 296 | -12 / 248 (0.48) | 15, 296 | 305 / 296 / 296 / 224 |
| BEATUSDT | 10 | 54, -50 | 14, -40 | -56 / 39 (0.92) | 14, -40 | -53 / 33 (0.82) | 15, -21 | -40 / -40 / -21 / 54 |
| BROCCOLIF3BUSDT | 6 | 74, 316 | 5, 18 | -18 / 36 (0.67) | 4, 21 | -17 / 36 (0.47) | 5, 18 | 18 / 21 / 18 / -12 |
| BTRUSDT | 13 | 265, 353 | 7, -84 | -120 / 36 (0.90) | 7, -84 | -116 / 32 (0.70) | 11, -39 | -84 / -84 / -41 / 31 |
| EPICUSDT | 4 | 130, 137 | 7, 63 | -16 / 61 (0.73) | 5, 19 | -16 / 37 (0.52) | 7, 63 | 63 / 19 / 63 / -50 |
| FHEUSDT | 9 | 52, 849 | 5, 38 | -1 / 109 (0.69) | 4, 43 | -1 / 72 (0.29) | 11, 203 | 38 / 43 / 94 / 236 |
| ICNTUSDT | 5 | 114, 82 | 9, -27 | -65 / 30 (0.82) | 8, -28 | -55 / 15 (0.63) | 10, -27 | -27 / -28 / -27 / -47 |
| IRYSUSDT | 5 | 46, 533 | 13, 586 | -15 / 529 (0.93) | 13, 586 | -13 / 517 (0.88) | 13, 586 | 586 / 586 / 586 / 746 |
| JELLYJELLYUSDT | 5 | 17, 89 | 3, 22 | -2 / 24 (0.42) | 2, 24 | 11 / 14 (0.18) | 3, 22 | 22 / 24 / 22 / 35 |
| MYXUSDT | 5 | 36, 52 | 5, 30 | -4 / 17 (0.69) | 4, 23 | -4 / 12 (0.34) | 7, 33 | 30 / 23 / 33 / 50 |
| TAKEUSDT | 7 | 58, -309 | 7, 117 | 7 / 74 (0.63) | 7, 117 | 5 / 62 (0.39) | 9, 145 | 117 / 117 / 145 / 10 |
| VELVETUSDT | 3 | 15, 84 | 4, -76 | -95 / 14 (0.52) | 1, 7 | -37 / 14 (0.14) | 4, -76 | -76 / 7 / -76 / -38 |
| 4USDT | 8 | 37, 130 | 4, 50 | 4 / 39 (0.28) | 4, 50 | 4 / 35 (0.20) | 4, 50 | 50 / 50 / 50 / 55 |
| AIOTUSDT | 3 | 27, 326 | 8, 133 | 4 / 110 (0.60) | 7, 131 | 2 / 73 (0.28) | 8, 133 | 133 / 131 / 133 / 95 |
| ASRUSDT | 2 | 7, -40 | 3, 18 | 3 / 16 (0.29) | 3, 18 | 3 / 15 (0.17) | 3, 18 | 18 / 18 / 18 / 0 |
| DEXEUSDT | 4 | 185, 134 | 7, 83 | 3 / 52 (0.51) | 7, 83 | -0 / 34 (0.43) | 8, 92 | 83 / 83 / 92 / 113 |
| EVAAUSDT | 11 | 76, 57 | 11, 24 | -32 / 70 (0.96) | 9, 1 | -32 / 60 (0.91) | 11, 24 | 24 / 1 / 24 / 89 |
| HUSDT | 7 | 42, 349 | 3, 17 | 2 / 74 (0.59) | 3, 17 | 2 / 63 (0.24) | 8, 108 | 17 / 17 / 45 / 163 |
| NFPUSDT | 4 | 176, -73 | 20, -152 | -231 / 47 (0.97) | 7, -190 | -197 / 35 (0.54) | 22, -150 | -152 / -190 / -150 / -154 |
| PLAYUSDT | 7 | 50, 180 | 9, 80 | 2 / 57 (0.75) | 7, 61 | 0 / 41 (0.69) | 11, 96 | 80 / 61 / 80 / 102 |
| POWERUSDT | 6 | 121, -418 | 9, -182 | -131 / 18 (0.96) | 9, -182 | -114 / 14 (0.89) | 9, -182 | -182 / -182 / -182 / -176 |
| PTBUSDT | 5 | 108, 202 | 19, -47 | -68 / 28 (0.98) | 14, -66 | -38 / 25 (0.81) | 28, -113 | -47 / -66 / -113 / 106 |
| QUSDT | 4 | 136, 128 | 33, 63 | -180 / 116 (1.00) | 31, -5 | -157 / 114 (1.00) | 33, 24 | 63 / -5 / 24 / 81 |
| TACUSDT | 5 | 44, 577 | 7, 203 | 4 / 169 (0.81) | 7, 204 | 13 / 123 (0.62) | 12, 275 | 203 / 204 / 262 / 386 |
| TRUTHUSDT | 4 | 38, 61 | 8, 98 | 6 / 79 (0.84) | 7, 83 | 5 / 60 (0.79) | 12, 118 | 98 / 83 / 123 / 79 |
| XNYUSDT | 11 | 57, 188 | 4, 21 | 2 / 20 (0.39) | 4, 21 | 2 / 13 (0.08) | 6, 33 | 21 / 21 / 21 / 2 |
| 1000RATSUSDT | 3 | 11, -20 | 2, -13 | -21 / -8 (0.27) | 1, -10 | -21 / -10 (0.07) | 2, -21 | -13 / -10 / -21 / -1 |
| ARCUSDT | 3 | 10, 114 | 2, 20 | 6 / 16 (0.26) | 1, 6 | 6 / 15 (0.10) | 2, 20 | 20 / 6 / 20 / 11 |
| ARIAUSDT | 6 | 461, 209 | 2, 16 | 2 / 25 (0.37) | 2, 17 | 2 / 21 (0.29) | 2, 16 | 16 / 17 / 16 / 22 |
| BARDUSDT | 3 | 36, -31 | 1, -0 | -0 / 6 (0.22) | 1, -0 | -0 / 6 (0.09) | 1, -0 | -0 / -0 / -0 / 0 |
| BLESSUSDT | 6 | 27, 26 | 3, 9 | 2 / 9 (0.32) | 1, 2 | 2 / 9 (0.16) | 3, 9 | 9 / 2 / 9 / -9 |
| BUSDT | 2 | 39, 60 | 2, 20 | 3 / 20 (0.29) | 2, 20 | 3 / 17 (0.10) | 2, 20 | 20 / 20 / 20 / 32 |
| HANAUSDT | 5 | 20, 99 | 2, 12 | 5 / 20 (0.33) |  |  | 4, 20 | 12 / 0 / 20 / 34 |
| HEIUSDT | 4 | 12, 30 | 3, -45 | -60 / 23 (0.29) |  |  | 3, -45 | -45 / 0 / -45 / -34 |
| HEMIUSDT | 4 | 408, 199 | 2, 4 | -12 / 19 (0.65) | 1, 2 | -12 / 16 (0.29) | 6, 15 | 4 / 2 / -0 / 6 |
| KOMAUSDT | 4 | 39, 364 | 5, 83 | 4 / 79 (0.48) | 5, 94 | 4 / 54 (0.34) | 5, 83 | 83 / 94 / 83 / 172 |
| LIGHTUSDT | 1 | 4, -9 | 3, -45 | -45 / 26 (0.14) | 3, -45 | -45 / 11 (0.03) | 3, -45 | -45 / -45 / -45 / 69 |
| SCRTUSDT | 1 | 10, 187 | 3, 72 | 9 / 73 (0.28) | 3, 72 | 7 / 72 (0.27) | 3, 72 | 72 / 72 / 72 / 219 |
| SOPHUSDT | 2 | 4, 31 | 1, 6 | 6 / 6 (0.18) | 1, 6 | 6 / 6 (0.01) | 1, 6 | 6 / 6 / 6 / 8 |
| STORJUSDT | 1 | 22, 67 | 4, 38 | 4 / 34 (0.41) | 4, 38 | 4 / 21 (0.14) | 4, 38 | 38 / 38 / 38 / 1 |
| SWARMSUSDT | 4 | 110, 188 | 10, 142 | 13 / 150 (0.38) | 11, 150 | 8 / 146 (0.65) | 11, 150 | 142 / 150 / 150 / 113 |
| SYNUSDT | 5 | 100, 131 | 1, 10 | 10 / 10 (0.12) | 1, 10 | 10 / 10 (0.04) | 1, 10 | 10 / 10 / 10 / 7 |
| TAUSDT | 5 | 28, 78 | 1, 14 | 14 / 14 (0.13) | 1, 14 | 14 / 14 (0.04) | 1, 14 | 14 / 14 / 14 / 16 |
| TLMUSDT | 4 | 31, 19 | 1, 7 | 7 / 7 (0.08) |  |  | 1, 7 | 7 / 0 / 7 / 6 |
| TSTUSDT | 2 | 10, -56 | 4, -25 | -33 / 8 (0.49) | 4, -20 | -33 / 6 (0.47) | 4, -25 | -25 / -20 / -25 / -48 |
| UBUSDT | 2 | 80, 81 | 4, 32 | 0 / 24 (0.64) | 4, 32 | 0 / 20 (0.32) | 4, 32 | 32 / 32 / 32 / 19 |
| USELESSUSDT | 3 | 26, 25 | 1, -8 | -8 / -7 (0.20) | 1, -8 | -8 / -7 (0.15) | 1, -8 | -8 / -8 / -8 / 0 |
| 币安人生USDT | 3 | 7, 47 | 2, 14 | 13 / 27 (0.22) | 2, 14 | 13 / 14 (0.04) | 3, 27 | 14 / 14 / 14 / 11 |
| 1000000BOBUSDT | 1 | 6, -29 |  |  |  |  |  |  |
| ACTUSDT | 2 | 4, 27 |  |  |  |  |  |  |
| AERGOUSDT | 1 | 1, -0 |  |  |  |  |  |  |
| AIOUSDT | 2 | 16, -8 |  |  |  |  |  |  |
| ALLOUSDT | 1 | 3, 5 |  |  |  |  |  |  |
| APRUSDT | 2 | 15, -111 |  |  |  |  |  |  |
| AVAAIUSDT | 1 | 6, 38 |  |  |  |  |  |  |
| BANUSDT | 1 | 3, 6 |  |  |  |  | 2, 4 |  |
| COAIUSDT | 1 | 2, 4 |  |  |  |  |  |  |
| CTSIUSDT | 1 | 1, 2 |  |  |  |  |  |  |
| CUSDT | 2 | 8, -23 |  |  |  |  |  |  |
| GTCUSDT | 1 | 2, -9 |  |  |  |  |  |  |
| HMSTRUSDT | 1 | 1, -3 |  |  |  |  |  |  |
| LSKUSDT | 1 | 4, 32 |  |  |  |  |  |  |
| LUMIAUSDT | 1 | 1, -22 |  |  |  |  |  |  |
| MITOUSDT | 2 | 3, -5 |  |  |  |  |  |  |
| NILUSDT | 1 | 5, 49 |  |  |  |  |  |  |
| ONEUSDT | 3 | 94, 22 |  |  |  |  |  |  |
| ONGUSDT | 2 | 26, 14 |  |  |  |  |  |  |
| PIXELUSDT | 1 | 3, -8 |  |  |  |  |  |  |
| PORTALUSDT | 1 | 2, 0 |  |  |  |  |  |  |
| RESOLVUSDT | 3 | 17, 43 |  |  |  |  | 2, -29 |  |
| RIFUSDT | 2 | 13, -13 |  |  |  |  |  |  |
| SCRUSDT | 2 | 7, -4 |  |  |  |  |  |  |
| TOWNSUSDT | 2 | 9, 29 |  |  |  |  |  |  |
| TUTUSDT | 3 | 62, 171 |  |  |  |  |  |  |
| VANRYUSDT | 2 | 13, 60 |  |  |  |  |  |  |
| VICUSDT | 2 | 5, 15 |  |  |  |  |  |  |
| XPINUSDT | 3 | 10, 10 |  |  |  |  |  |  |
| ZILUSDT | 2 | 10, -23 |  |  |  |  |  |  |

## Per coin, last 2 months

| coin | episodes | base: fills, $ | v3: fills, $ | v3 timing null p5 / p95 (share of draws that filled) | v2 gate: fills, $ | v2 timing null p5 / p95 (share of draws that filled) | control A: fills, $ | on v3's episodes: v3 / v2 / control / base-deep $ |
|---|---|---|---|---|---|---|---|---|
| AINUSDT | 11 | 432, 364 | 56, 122 | -106 / 232 (1.00) | 55, 130 | -101 / 171 (1.00) | 62, 88 | 122 / 130 / 88 / 171 |
| UAIUSDT | 7 | 86, 64 | 22, -83 | -437 / 224 (1.00) | 17, -113 | -443 / 122 (0.96) | 27, 133 | -83 / -113 / 133 / -154 |
| BULLAUSDT | 10 | 119, 135 | 15, 158 | 1 / 105 (0.92) | 11, 116 | -5 / 85 (0.73) | 18, 147 | 158 / 116 / 147 / 162 |
| AGTUSDT | 5 | 109, 181 | 30, -53 | -142 / 149 (1.00) | 23, 51 | -88 / 157 (0.98) | 34, -69 | -53 / 51 / -69 / 242 |
| AKEUSDT | 5 | 74, 242 | 6, 191 | 6 / 162 (0.66) | 5, 186 | 11 / 147 (0.40) | 6, 191 | 191 / 186 / 191 / 48 |
| BRUSDT | 7 | 116, 1156 | 18, 398 | 23 / 183 (0.98) | 17, 382 | 18 / 133 (0.90) | 18, 398 | 398 / 382 / 398 / 399 |
| LYNUSDT | 3 | 59, 133 | 14, 93 | -25 / 82 (0.96) | 14, 97 | -24 / 56 (0.93) | 14, 93 | 93 / 97 / 93 / 22 |
| IRYSUSDT | 2 | 36, 552 | 12, 586 | -16 / 530 (0.91) | 12, 586 | -14 / 517 (0.85) | 12, 586 | 586 / 586 / 586 / 746 |
| QUSDT | 2 | 131, 132 | 33, 63 | -180 / 116 (1.00) | 31, -5 | -157 / 114 (1.00) | 33, 24 | 63 / -5 / 24 / 81 |
| TRUTHUSDT | 2 | 32, 77 | 8, 98 | 9 / 79 (0.83) | 7, 83 | 6 / 61 (0.78) | 9, 123 | 98 / 83 / 123 / 79 |
| AIOTUSDT | 2 | 8, 103 | 3, 29 | 2 / 34 (0.36) | 2, 27 | 2 / 39 (0.10) | 3, 29 | 29 / 27 / 29 / 43 |
| ARIAUSDT | 2 | 278, 466 | 2, 16 | 2 / 25 (0.37) | 2, 17 | 2 / 21 (0.29) | 2, 16 | 16 / 17 / 16 / 22 |
| ASRUSDT | 1 | 4, 6 | 1, 4 | 4 / 4 (0.11) | 1, 4 | 4 / 4 (0.06) | 1, 4 | 4 / 4 / 4 / 0 |
| BLESSUSDT | 3 | 14, -15 | 3, 9 | 2 / 9 (0.32) | 1, 2 | 2 / 9 (0.16) | 3, 9 | 9 / 2 / 9 / -9 |
| EPICUSDT | 1 | 59, 161 | 3, 61 | 8 / 60 (0.28) | 2, 27 | 8 / 53 (0.07) | 3, 61 | 61 / 27 / 61 / 47 |
| ESPORTSUSDT | 3 | 30, 86 | 2, 13 | 4 / 20 (0.19) | 2, 13 | 2 / 9 (0.07) | 3, 20 | 13 / 13 / 20 / 28 |
| FHEUSDT | 1 | 6, 0 | 3, -1 | -1 / 9 (0.38) | 2, 4 | -1 / 9 (0.15) | 3, -1 | -1 / 4 / -1 / 2 |
| ICNTUSDT | 1 | 39, -17 | 7, -30 | -65 / 35 (0.79) | 7, -29 | -55 / 15 (0.61) | 7, -30 | -30 / -29 / -30 / -47 |
| LIGHTUSDT | 1 | 4, -9 | 3, -45 | -45 / 26 (0.14) | 3, -45 | -45 / 11 (0.03) | 3, -45 | -45 / -45 / -45 / 69 |
| MYXUSDT | 1 | 7, 7 | 1, -2 | -2 / 7 (0.30) | 1, -2 | -2 / 8 (0.22) | 1, -2 | -2 / -2 / -2 / 23 |
| PROMUSDT | 1 | 5, -11 | 3, -9 | -9 / 0 (0.16) | 1, -4 | -6 / -4 (0.05) | 3, -9 | -9 / -4 / -9 / -5 |
| PTBUSDT | 2 | 88, 258 | 10, -26 | -67 / 20 (0.91) | 6, -33 | -46 / 8 (0.55) | 19, -92 | -26 / -33 / -92 / 112 |
| SOPHUSDT | 2 | 4, 31 | 1, 6 | 6 / 6 (0.18) | 1, 6 | 6 / 6 (0.01) | 1, 6 | 6 / 6 / 6 / 8 |
| VELVETUSDT | 1 | 3, 13 | 1, 11 | 11 / 11 (0.13) |  |  | 1, 11 | 11 / 0 / 11 / 10 |
| XNYUSDT | 2 | 10, 62 | 1, 10 | 10 / 10 (0.12) | 1, 10 | 10 / 10 (0.00) | 1, 10 | 10 / 10 / 10 / 0 |
| ZEREBROUSDT | 1 | 6, 75 | 1, 24 | 24 / 24 (0.14) | 1, 24 | 24 / 24 (0.05) | 1, 24 | 24 / 24 / 24 / 0 |
| 4USDT | 3 | 12, 30 |  |  |  |  |  |  |
| ACTUSDT | 1 | 1, 2 |  |  |  |  |  |  |
| ARCUSDT | 2 | 8, 102 |  |  |  |  |  |  |
| BTRUSDT | 4 | 64, 80 |  |  |  |  |  |  |
| CUSDT | 1 | 1, -8 |  |  |  |  |  |  |
| GTCUSDT | 1 | 2, -9 |  |  |  |  |  |  |
| HANAUSDT | 1 | 2, 10 |  |  |  |  |  |  |
| HEIUSDT | 1 | 1, 11 |  |  |  |  |  |  |
| HEMIUSDT | 1 | 38, 71 |  |  |  |  |  |  |
| HMSTRUSDT | 1 | 1, -3 |  |  |  |  |  |  |
| LSKUSDT | 1 | 4, 32 |  |  |  |  |  |  |
| LUMIAUSDT | 1 | 1, -22 |  |  |  |  |  |  |
| NILUSDT | 1 | 5, 49 |  |  |  |  |  |  |
| ONEUSDT | 3 | 94, 22 |  |  |  |  |  |  |
| PIXELUSDT | 1 | 3, -8 |  |  |  |  |  |  |
| PLAYUSDT | 2 | 6, -60 |  |  |  |  |  |  |
| PORTALUSDT | 1 | 2, 0 |  |  |  |  |  |  |
| POWERUSDT | 1 | 7, -19 |  |  |  |  |  |  |
| RESOLVUSDT | 1 | 1, 6 |  |  |  |  |  |  |
| SCRUSDT | 2 | 7, -4 |  |  |  |  |  |  |
| SYNUSDT | 2 | 29, 31 |  |  |  |  |  |  |
| TLMUSDT | 1 | 3, -15 |  |  |  |  |  |  |
| TOWNSUSDT | 2 | 9, 29 |  |  |  |  |  |  |
| TSTUSDT | 1 | 3, 14 |  |  |  |  |  |  |
| UBUSDT | 1 | 26, 7 |  |  |  |  |  |  |
| USELESSUSDT | 2 | 14, -53 |  |  |  |  |  |  |
| ZILUSDT | 2 | 10, -23 |  |  |  |  |  |  |

## Reconcile

| item | fills | usd |
|---|---|---|
| stored base fills of the frozen variant | 8533 | 16765.9092 |
| this run, base setting | 8533 | 16765.9092 |
| matched on (coin, side, rung, entry time) | 8533 | 16765.9092 |
| only in this run | 0 | 0.0000 |
| only in the stored set | 0 | 0.0000 |
| max |net bps difference| over the matched | 8533 | 0.0000 |
| max |exit time difference| ms over the matched | 8533 | 0.0000 |
| windows run / not run (status != 0) | 5713 | 0.0000 |

The v2 rows of this run against the stored v2 fills:

| id | fills_this_run | fills_v2 | matched | only_this_run | only_v2 | max_abs_net_bps | max_abs_exit_ms |
|---|---|---|---|---|---|---|---|
| 1 | 1071 | 1071 | 1071 | 0 | 0 | 0.000000 | 0 |
| 2 | 451 | 451 | 451 | 0 | 0 | 0.000000 | 0 |
| 3 | 830 | 830 | 830 | 0 | 0 | 0.000000 | 0 |
| 4 | 606 | 606 | 606 | 0 | 0 | 0.000000 | 0 |
| 5 | 843 | 843 | 843 | 0 | 0 | 0.000000 | 0 |
| 6 | 667 | 667 | 667 | 0 | 0 | 0.000000 | 0 |
| 7 | 360 | 360 | 360 | 0 | 0 | 0.000000 | 0 |
| 8 | 280 | 280 | 280 | 0 | 0 | 0.000000 | 0 |
| 9 | 369 | 369 | 369 | 0 | 0 | 0.000000 | 0 |
| 10 | 307 | 307 | 307 | 0 | 0 | 0.000000 | 0 |

Fills without an episode (dropped from the per-episode tables): 0. Windows by status (0 ok, 1 gap, 2 short, 4 no ladder): {0.0: 5713}.

