# Grid on minute bars c539, 01.01–24.11.2026: rough estimate (TK-729)

A descriptive rough estimate per the decision [[В-188]], not a selection. All numbers below are «found on this data» («найдено на этих данных») (Binance USDT-M minute candles, 539 coins, 01.01–24.11.2026). Protocol — Chronicle П-TK729: §1 PS-1061, §2 PS-1062, §3 PS-1063 (final, 17 trials); clarifications of interpretations before reading the results — L-483. The report gives no trading decision; even with «plus exists» («плюс есть») a tick-level protocol would be needed. Funding is not counted.

## Result

- **Verdict by the rule recorded in advance: «no plus» («плюса нет»).** In neither of the two directions of the check are three of the four conditions met (lower bound of Σ per day > 0, months in plus ≥ ⅔, Σ without the 10 best coins > 0); the fourth («MR is better than C0») is met, but C0 loses ≈ 560–590 $ per day.
- **Wooden grid C0 (g = 0.5 %, 10 levels per side, 25 $ per level): −90 410 $ (21.01–30.06) and −86 806 $ (01.07–24.11), Sharpe −8.67 and −9.93, 0 months in plus out of 11, drawdown 66–71 % of margin (margin 128 and 132 k $ = 250 $ × 514 and 527 coins active on average).** Round trips give +879 k $ and +724 k $, exits past the edge (140 556 and 116 093 exits) give −970 k $ and −811 k $: the profit of the round trips is eaten by the loss of the exits. A minus in all thirds by volatility and by turnover; only 51 of 528 and 48 of 538 coins are in plus.
- **MR bot («mean-reversion market maker»: OU + Kalman + breakdown sensor + inventory tilt + decreasing volumes + shock filters): all 6 variants are negative on both halves.** Selection by Sharpe on the other half, in both directions, gives MR(c = 1.5; HLmax = 120): Σ −301 $ (check on 01.07–24.11, Sharpe −1.89, 2 months out of 5 in plus) and −344 $ (check on 21.01–30.06, Sharpe −2.25, 2 of 6), drawdown 0.5–0.6 % of margin (margin ≈ 90 k $ = 250 $ × 357 and 363 coins active on average). Intervals of Σ per day (blocks 7 and 21): [−5.9; 1.2] … [−5.0; 0.9] — include 0, there is no distinguishable plus (and no distinguishable minus for the best variant either). The other five variants — from −313 $ to −10 543 $; the intervals lie entirely below 0 for four (MR(0.5; 60 / 120), MR(1; 60 / 120)), for MR(1.5; 60) they include 0: [−4.9; 0.4] and [−5.4; 0.7] (amendment from the check of TK-729).
- **Where the profit sits:** for MR(1.5; 120) — only in the top third by volatility (NATR30): +27 $ and +53 $ on 176–179 coins (90 and 102 coins in plus); the bottom and the middle — minus. Monthly Σ — plus in Feb, Jun, Jul, Sep (up to +55 $), minus in the rest (May −255 $, Oct −225 $). The sums are small; the slice is found on this data and is not a conclusion.
- **What carries the result (ablations, descriptive, check half, found on this data):** the center by the mean AR(1) instead of Kalman is worse in both directions (Δ −388 and −997 $) — Kalman is useful. Without the inventory tilt: Σ +440 $ (Sharpe 1.95; 4 months out of 5) when checked on 01.07–24.11 and +8 $ when checked on 21.01–30.06 — the tilt «q·g/2» shifts the exit towards breakeven and eats the profit of the round trip. Volumes growing towards the edge: +50 $ and +44 $ (Δ to the full MR > 0 in both directions, lower bound > 0; Σ itself is within noise: [−1.4; 1.9] and [−0.8; 1.4]). The condition п. 1 and the shock filters — the difference from the full MR is indistinguishable from zero. These are 10 of the 17 trials; the noise maximum of the annual Sharpe from 17 attempts ≈ 2.8–2.9, the best of the ablations is 1.95, that is, not distinguishable from noise.
- **Regime and direction (§5, PS-1065, +4 trials, 23 in total): «no plus».** RD(τ = 2, without BTC) versus the frozen MR: Σ +42 / −142 $ versus +35 / −129 $, Δ is indistinguishable from zero; the money does not sit in regime or side (all cells within ±100 $) — section «Regime and direction» at the end.
- **Mechanism:** for C0 the round trips earn g per round trip, but in a trend the grid accumulates the full inventory (10 levels) and closes it at the market beyond the edge — the exit loss is on average 1.1 times larger than the profit of all round trips. For MR the round trips give ≈ 0 after costs (+83 and +225 $ on 74 k round trips; 0.001–0.003 $ per round trip), the exits — −427 and −526 $.
- **Coin basket, money map and position management (TK-730, §6–§7, 87 trials in total): no basket, no layer.** The persistence of a coin's P&L week → week is low (ρ +0.073 for C0, +0.040 for MRf), the top decile is indistinguishable from the rest; basket by the past: H1 → H2 MRf (P&L of the previous week, K = 20) +29 $ (Sharpe 2.90, drawdown 0.18 % of margin), H2 → H1 MRf (OU half-life, K = 50) −34 $ → «unclear» («не ясно»); no C0 basket is in plus. Money map (§6.4): round trips are in plus in every hour, forced closes eat more; for MRf 11 cells are in plus in both halves versus ≈ 9.8 under independence. Layers PM1 (size by σ_eq) and PM4 (coin loss limit 25 / 50 / 100 $) — neither is useful; the limit never triggered. Sections «Coin basket», «Money map», «Position management» below.
- **Reversed R:R (§8, PS-1071, TK-731, +8 trials, 95 in total): «no plus».** Early stop ES(2/3/5), anti-grid AB(0.5/1/2 %) and hybrid HY(3/5) — all 16 pairs (variant × half) are in minus. The best by Sharpe in both directions is AB2: −86 345 / −80 549 $ (Sharpe −11.03 / −11.79) versus C0 −90 410 / −86 806 $; the difference is +4 065 / +6 257 $ per half, lower bound < 0 at blocks 7 and 21. R:R per cycle grew from 0.12 (C0) to 7.3 for AB2, but the share of profitable cycles fell to 8 % against a breakeven 12 %; ES2…ES5 — R:R 0.23…0.62, the share of profitable ones is below the breakeven one; HY is worse than both (−333 798 / −260 892 $ for HY3). Section «Reversed R:R (§8)» below.

## Details (auto, from result.json)

### Answer by the rule

**Verdict by the rule: «no plus».**

- Selection on 21.01–30.06 → check on 01.07–24.11: MR_c1.5_h120; Σ -301 $, Sharpe -1.89, months in plus 2 of 5; wooden grid C0 on the same half: Σ -86 806 $, Sharpe -9.93, months in plus 0 of 5.
- Selection on 01.07–24.11 → check on 21.01–30.06: MR_c1.5_h120; Σ -344 $, Sharpe -2.25, months in plus 2 of 6; wooden grid C0 on the same half: Σ -90 410 $, Sharpe -8.67, months in plus 0 of 6.

Conditions for «plus exists» (check half, both directions):

| direction | lower bound of Σ per day > 0 (block 7 / 21) | months in plus ≥ ⅔ | Σ without the 10 best coins > 0 | MR better than C0 (lower bound of the paired difference > 0, block 7 / 21) |
|---|---|---|---|---|
| 21.01–30.06 → 01.07–24.11 | no / no (intervals [-5.9; 1.2] / [-5.3; 0.7]) | no (2 of 5, 4 needed) | no (Σ without the 10 best -446 $) | yes / yes (difference 588.5 $/day, [411.3; 786.5] / [417.4; 760.8]) |
| 01.07–24.11 → 21.01–30.06 | no / no (intervals [-5.0; 0.9] / [-5.2; 0.9]) | no (2 of 6, 4 needed) | no (Σ without the 10 best -518 $) | yes / yes (difference 559.4 $/day, [370.8; 783.0] / [364.3; 790.4]) |

## Metrics (В-169: Σ $, Sharpe, drawdown and re-high — side by side)

| variant | half | Σ $ | round trips | $ per round trip | $ per coin-day | Sharpe | margin $ | drawdown $ (% of margin) | re-high, days (max / mean / p90) | months in plus | coins in plus | 10 best / 10 worst, Σ $ | 95 % interval $ per day, block 7 / block 21 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| C0 | 21.01–30.06 | -90 410 | 6 253 118 | 0.141 | -1.094 | -8.67 | 128 366 | 90 651 (70.6 %) | 161 / 161.0 / 161 | 0 of 6 | 51 of 528 | 1 853 / -10 402 | [-785.3; -372.3] / [-791.5; -367.1] |
| C0 | 01.07–24.11 | -86 806 | 5 090 348 | 0.142 | -1.107 | -9.93 | 131 794 | 86 806 (65.9 %) | 147 / 147.0 / 147 | 0 of 5 | 48 of 538 | 1 015 / -9 446 | [-789.0; -412.2] / [-764.1; -419.3] |
| MR_c0.5_h120 | 21.01–30.06 | -10 543 | 706 387 | -0.007 | -0.128 | -20.95 | 89 439 | 10 543 (11.8 %) | 161 / 161.0 / 161 | 0 of 6 | 27 of 528 | 215 / -630 | [-72.2; -58.5] / [-70.9; -59.9] |
| MR_c0.5_h120 | 01.07–24.11 | -9 615 | 681 284 | -0.007 | -0.123 | -20.23 | 90 923 | 9 634 (10.6 %) | 147 / 147.0 / 147 | 0 of 5 | 26 of 537 | 192 / -510 | [-74.9; -56.2] / [-73.8; -57.1] |
| MR_c0.5_h60 | 21.01–30.06 | -8 861 | 591 485 | -0.007 | -0.107 | -19.88 | 61 986 | 8 861 (14.3 %) | 161 / 161.0 / 161 | 0 of 6 | 34 of 528 | 199 / -584 | [-61.5; -48.7] / [-60.3; -50.1] |
| MR_c0.5_h60 | 01.07–24.11 | -8 116 | 571 974 | -0.007 | -0.104 | -20.43 | 64 185 | 8 119 (12.6 %) | 147 / 147.0 / 147 | 0 of 5 | 24 of 537 | 192 / -474 | [-63.4; -47.2] / [-62.5; -47.9] |
| MR_c1.5_h120 | 21.01–30.06 | -344 | 74 158 | 0.001 | -0.004 | -2.25 | 89 332 | 567 (0.6 %) | 107 / 13.4 / 18 | 2 of 6 | 208 of 528 | 173 / -174 | [-5.0; 0.9] / [-5.2; 0.9] |
| MR_c1.5_h120 | 01.07–24.11 | -301 | 73 124 | 0.003 | -0.004 | -1.89 | 90 827 | 411 (0.5 %) | 124 / 10.5 / 5 | 2 of 5 | 236 of 537 | 146 / -216 | [-5.9; 1.2] / [-5.3; 0.7] |
| MR_c1.5_h60 | 21.01–30.06 | -369 | 65 445 | 0.001 | -0.004 | -2.64 | 61 946 | 536 (0.9 %) | 107 / 13.4 / 18 | 2 of 6 | 210 of 528 | 159 / -176 | [-4.9; 0.4] / [-5.0; 0.4] |
| MR_c1.5_h60 | 01.07–24.11 | -313 | 64 574 | 0.003 | -0.004 | -2.32 | 64 153 | 416 (0.6 %) | 124 / 11.3 / 6 | 2 of 5 | 229 of 537 | 139 / -222 | [-5.4; 0.7] / [-5.0; 0.3] |
| MR_c1_h120 | 21.01–30.06 | -2 032 | 196 422 | -0.005 | -0.025 | -7.90 | 89 422 | 2 050 (2.3 %) | 161 / 161.0 / 161 | 0 of 6 | 116 of 528 | 206 / -286 | [-17.1; -8.0] / [-16.8; -8.6] |
| MR_c1_h120 | 01.07–24.11 | -1 845 | 190 381 | -0.004 | -0.024 | -7.33 | 90 901 | 1 861 (2.0 %) | 142 / 73.5 / 128 | 0 of 5 | 127 of 537 | 179 / -274 | [-18.3; -7.5] / [-17.6; -8.5] |
| MR_c1_h60 | 21.01–30.06 | -1 830 | 168 066 | -0.005 | -0.022 | -8.02 | 61 980 | 1 835 (3.0 %) | 161 / 161.0 / 161 | 0 of 6 | 110 of 528 | 188 / -273 | [-15.4; -7.2] / [-14.7; -8.0] |
| MR_c1_h60 | 01.07–24.11 | -1 637 | 163 358 | -0.004 | -0.021 | -7.67 | 64 175 | 1 640 (2.6 %) | 147 / 147.0 / 147 | 0 of 5 | 129 of 537 | 167 / -275 | [-16.1; -6.7] / [-15.5; -7.7] |

Sharpe is annual, from the daily Σ of the portfolio (√365). The daily Σ includes an estimate of the open inventory at the last close of the day. Drawdown is by the cumulative daily Σ; its «% of margin» is relative to the margin 250 $ × the average number of coins active (column «margin»: C0 — 514 and 527 coins, MR(1.5; 120) — 357 and 363), not to the margin of one coin. Re-high — days between new maxima of the cumulative Σ.

Selection by Sharpe on the selection half (annual): 21.01–30.06 → MR_c1.5_h120: -2.25 (noise maximum of Sharpe of 6 variants ≈ 2.05, of 17 ≈ 2.88); 01.07–24.11 → MR_c1.5_h120: -1.89 (noise maximum of Sharpe of 6 variants ≈ 1.96, of 17 ≈ 2.75).

## Where Σ comes from: round trips versus exits

| variant | half | Σ round trips $ | Σ exits (edge + time) $ | other $ | exits past the edge | exits by time | entries | of them as taker (order above the market) |
|---|---|---|---|---|---|---|---|---|
| C0 | 21.01–30.06 | 879 404 | -969 882 | 67 | 140 556 | 0 | 7 628 325 | 1 061 302 |
| C0 | 01.07–24.11 | 724 319 | -811 051 | -73 | 116 093 | 0 | 6 226 048 | 886 908 |
| MR_c0.5_h120 | 21.01–30.06 | -5 112 | -5 428 | -3 | 1 033 | 1 645 | 711 247 | 170 803 |
| MR_c0.5_h120 | 01.07–24.11 | -4 748 | -4 869 | 2 | 1 192 | 1 130 | 685 913 | 171 233 |
| MR_c0.5_h60 | 21.01–30.06 | -4 199 | -4 660 | -1 | 914 | 1 396 | 595 799 | 143 683 |
| MR_c0.5_h60 | 01.07–24.11 | -3 966 | -4 151 | 1 | 1 060 | 907 | 576 135 | 144 996 |
| MR_c1.5_h120 | 21.01–30.06 | 83 | -427 | -0 | 55 | 40 | 74 285 | 9 911 |
| MR_c1.5_h120 | 01.07–24.11 | 225 | -526 | 0 | 70 | 29 | 73 344 | 10 084 |
| MR_c1.5_h60 | 21.01–30.06 | 40 | -409 | -0 | 51 | 38 | 65 566 | 8 858 |
| MR_c1.5_h60 | 01.07–24.11 | 165 | -478 | 0 | 65 | 24 | 64 775 | 9 048 |
| MR_c1_h120 | 21.01–30.06 | -897 | -1 135 | -0 | 170 | 217 | 197 049 | 29 856 |
| MR_c1_h120 | 01.07–24.11 | -695 | -1 151 | 0 | 189 | 147 | 190 977 | 30 532 |
| MR_c1_h60 | 21.01–30.06 | -788 | -1 041 | -0 | 155 | 199 | 168 646 | 25 654 |
| MR_c1_h60 | 01.07–24.11 | -611 | -1 026 | 0 | 172 | 130 | 163 900 | 26 642 |

«Other» — the unclosed inventory at the ends of the halves and the entry fees of the open lots.

## By month (Σ $)

| variant | Jan (from 21.01) | Feb | Mar | Apr | May | Jun | Jul | Aug | Sep | Oct | Nov (to 24.11) |
|---|---|---|---|---|---|---|---|---|---|---|---|
| C0 | -14 441 | -25 001 | -7 361 | -12 863 | -10 323 | -20 421 | -9 511 | -19 758 | -13 910 | -27 882 | -15 745 |
| MR_c1.5_h120 | -22 | 55 | -40 | -123 | -255 | 39 | 19 | -87 | 43 | -225 | -50 |

## Slices of the selected MR and C0 (Σ $ by coin; coins / of them in plus)

**volatility (NATR30, mean per coin)**

| variant | half | bottom | middle | top |
|---|---|---|---|---|
| C0 | 21.01–30.06 | -17 151 (176 / 21) | -28 718 (176 / 12) | -44 541 (176 / 18) |
| C0 | 01.07–24.11 | -15 457 (180 / 18) | -23 645 (179 / 15) | -47 703 (179 / 15) |
| MR_c1.5_h120 | 21.01–30.06 | -247 (176 / 48) | -125 (176 / 70) | 27 (176 / 90) |
| MR_c1.5_h120 | 01.07–24.11 | -290 (179 / 49) | -64 (179 / 85) | 53 (179 / 102) |

**turnover (mean daily)**

| variant | half | bottom | middle | top |
|---|---|---|---|---|
| C0 | 21.01–30.06 | -18 804 (176 / 25) | -28 956 (176 / 16) | -42 651 (176 / 10) |
| C0 | 01.07–24.11 | -19 912 (180 / 22) | -28 243 (179 / 13) | -38 650 (179 / 13) |
| MR_c1.5_h120 | 21.01–30.06 | -97 (176 / 61) | -78 (176 / 71) | -170 (176 / 76) |
| MR_c1.5_h120 | 01.07–24.11 | -119 (179 / 74) | -113 (179 / 77) | -69 (179 / 85) |

## Ablations (at the selected (c, HLmax); Δ to the full MR on the check half)

| direction | ablation | Σ $ | Sharpe | 95 % interval of Σ per day $, block 7 / 21 | months in plus | Δ Σ to the full $ | Δ per day $, interval block 7 | interval block 21 |
|---|---|---|---|---|---|---|---|---|
| 21.01–30.06 → 01.07–24.11 | (a) center = mean AR(1) instead of Kalman | -689 | -2.45 | [-11.0; 1.5] / [-11.1; 1.3] | 2 of 5 | -388 | [-7.35; 2.04] | [-6.89; 1.84] |
| 21.01–30.06 → 01.07–24.11 | (b) without the inventory tilt | 440 | 1.95 | [-2.3; 7.8] / [-2.1; 7.5] | 4 of 5 | 740 | [2.50; 7.64] | [2.56; 7.54] |
| 21.01–30.06 → 01.07–24.11 | (c) volumes grow towards the edge | 50 | 0.71 | [-1.4; 1.9] / [-1.1; 1.7] | 3 of 5 | 350 | [0.30; 4.72] | [0.69; 4.32] |
| 21.01–30.06 → 01.07–24.11 | (d) without the condition п. 1 (all coins) | 323 | 0.76 | [-6.9; 10.5] / [-6.4; 10.4] | 4 of 5 | 624 | [-1.96; 10.16] | [-1.94; 10.64] |
| 21.01–30.06 → 01.07–24.11 | (e) without the shock filters and the breakdown sensor | 6 | 0.02 | [-6.3; 6.8] / [-5.7; 5.8] | 3 of 5 | 306 | [-1.99; 6.97] | [-1.78; 6.45] |
| 01.07–24.11 → 21.01–30.06 | (a) center = mean AR(1) instead of Kalman | -1 341 | -3.87 | [-14.5; -2.1] / [-13.7; -2.7] | 1 of 6 | -997 | [-10.83; -1.64] | [-10.79; -2.06] |
| 01.07–24.11 → 21.01–30.06 | (b) without the inventory tilt | 8 | 0.03 | [-4.9; 5.2] / [-5.6; 5.8] | 3 of 6 | 353 | [-0.55; 5.03] | [-0.78; 5.31] |
| 01.07–24.11 → 21.01–30.06 | (c) volumes grow towards the edge | 44 | 0.76 | [-0.8; 1.4] / [-1.0; 1.3] | 3 of 6 | 389 | [0.44; 4.33] | [0.37; 4.44] |
| 01.07–24.11 → 21.01–30.06 | (d) without the condition п. 1 (all coins) | -33 | -0.07 | [-9.0; 8.5] / [-8.4; 8.0] | 3 of 6 | 312 | [-5.19; 8.53] | [-3.80; 7.69] |
| 01.07–24.11 → 21.01–30.06 | (e) without the shock filters and the breakdown sensor | -391 | -1.67 | [-7.1; 2.1] / [-7.4; 2.6] | 2 of 6 | -46 | [-2.93; 2.27] | [-2.98; 2.63] |


## Deviations and interpretations

- Variants G1…G6 (§1) and AG(a, q) (§2) were not computed and are not reported; the list is only §3: C0, 6 MR, 10 ablations (5 per direction; both directions chose MR(1.5; 120), so 5 distinct ones were computed, 17 in the counter). The decision on the composition — the owner, PS-1062 / PS-1063.
- Interpretations before reading the results — L-483: RV60 of BTC in the shock sensor — at the start of the 5-minute bar (with RV60 «as of now» the jump itself enters the base and cannot trigger — proven on synthetic data); breakdown sensor — RV60 against 3·σ_eq without the additional √60; the mean turnover over 5 minutes of the same hour = the hourly turnover of that hour over the past 20 days / 12 (L-486); Kalman Q — the variance of d_s = (M60_s − M60_{s−60})/60 over 1 440 min; in ablation (d) σ_eq at b ∉ (0, 1) is replaced by RV60; an order placed above (buy order) / below (sell order) the market is executed at the open of the next minute as a taker with slippage (13–14 % of entries for C0 and ≈ 13 % for MR); level prices — on the price-tick grid; C0 is computed from 01.01, MR — from 21.01; drawdown in % — of the margin 250 $ × the average number of coins active; the daily Σ includes an estimate of the open inventory at the last close of the day. Re-high for C0 equals the whole half: there are no new maxima of the cumulative Σ.
- Before the full run we looked at a smoke run on ETH and SOL (code debugging); the parameters did not change after it. Apart from the tests on synthetic data (21 tests, `tools/grid/test_tk729.py`: sine → computed round trips and $, trend → computed loss of the exit past the edge, inventory tilt, volumes, OU with known HL and σ_eq, Dickey–Fuller, Kalman on a step, BTC / turnover shock, admission conditions).

## Limitations

Funding is not counted. Minute candles: the order inside a minute is unknown (we assume the worst — a counter order no earlier than the next minute, a touch is not a fill). A 25 $ order does not move the price, the order book depth is not modelled. A coin without candles in a day — skipped. Descriptive: the intervals are a block bootstrap of the daily Σ (blocks 7 and 21, 20 000 repeats, seed 20261128).

## Reproduction

Code — `tools/grid/` (`tk729_lib.py`, `tk729_cfg.py`, `tk729_run.py`, `tk729_an.py`, `tk729_report.py`, tests). srv `/data/tk729/`: `res/base`, `res/abl` (per coin: Σ by day and counters), `tk729.sqlite` (tables `tk729_run`, `tk729_month`, `tercile`, `day`, `coin`; В-179), `result.json`, `tables.md`. Run: `tk729_run.py --phase base` → `tk729_an.py select` → `tk729_run.py --phase abl` → `tk729_an.py final` → `tk729_report.py`.

## Addition §4 (PS-1064): center and step frozen while inventory is held

Pre-registration PS-1064 (before the run), the idea is the grid design of Viking (`grid_adaptive.md:234-235`: «a creeping center while inventory is held is forbidden»). One ablation of the selected MR(1.5; 120) per direction: the Kalman center and the step are fixed, they change only at inventory 0, if |Kalman − center| ≥ 1 step. The number of trials became 19 (noise maximum of the annual Sharpe of 19 ≈ 2.9). Synthetic: the center holds while inventory is held (exit at the frozen center 99.5, without freezing — below the entry) and shifts at inventory 0 by a step (`test_freeze_center_during_inventory_and_recenter_at_flat`).

| direction | Σ $ | Sharpe | 95 % interval of Σ per day (block 7 / 21) | months in plus | drawdown $ (% of margin) | round trips $ / exits $ | Δ to the full MR, $ (interval per day, block 7 / 21) |
|---|---|---|---|---|---|---|---|
| 21.01–30.06 → 01.07–24.11 | +35 | 0.39 | [−1.4; 2.0] / [−1.1; 1.8] | 3 of 5 | 101 (0.16 %) | +1 983 / −1 952 | +335 ([−0.69; 5.69] / [−0.34; 4.86]) |
| 01.07–24.11 → 21.01–30.06 | −129 | −1.01 | [−2.8; 1.3] / [−2.7; 1.1] | 2 of 6 | 295 (0.45 %) | +2 423 / −2 549 | +215 ([−1.62; 4.07] / [−1.79; 4.24]) |

Result: the freeze removes the main minus of the MR round trips (round trips give +2.0 k and +2.4 k $ versus ≈ 0 for the full MR), but the exits past the edge and by time eat them entirely (−1.95 k and −2.55 k $). Σ is near zero, the intervals include 0, Δ to the full MR is indistinguishable from zero; the rule «plus exists» is not met in both directions (lower bound of Σ ≤ 0, months in plus 3 of 5 and 2 of 6). The verdict L-484 («no plus») does not change. Found on this data. Drawdown in % — of the margin of the frozen MR 65 276 $ and 63 806 $ (250 $ × 261 and 255 coins active on average).

## Regime and direction (§5, PS-1065)

Recorded before the run (PS-1065, 28.11.2026 01:57); the owner's words: «попробуй поразвивать тему режимом и направлений». Descriptive, found on this data; +4 trials (23 in total: the noise maximum of the annual Sharpe of 23 ≈ 3.1 / 2.9 by direction, of 4 selection variants ≈ 1.7 / 1.6). The coin regime — trend T = ln(K_t / K_{t−240}) / σ_eq (K — the Kalman center of §3), recomputed every 15 minutes, flat at |T| < τ; the BTC regime — the same T by BTC's own Kalman and σ_eq BTC.

### Result of §5

- **Verdict by the rule of §2 (comparison — with the frozen MR of §4, paired daily difference): «no plus».** Selection by Sharpe in both directions — RD(τ = 2, without BTC): check 01.07–24.11 +42 $ (Sharpe 0.54, 3 of 5 months), check 21.01–30.06 −142 $ (Sharpe −1.25, 2 of 6). Frozen MR on the same halves +35 $ and −129 $; Δ +7 $ and −13 $, the intervals of Δ per day include 0 ([−0.78; 0.85] / [−0.67; 0.77] and [−0.75; 0.59] / [−0.83; 0.62]). All four conditions fail in both directions: lower bound of Σ per day ≤ 0 ([−1.4; 1.9] and [−2.5; 0.7] at block 7), months in plus 3 of 5 and 2 of 6 (4 needed), Σ without the 10 best coins −49 $ and −220 $, RD is no better than the frozen MR.
- **Where the money is by regime (5.1, descriptive):** at τ = 1, 69 % of the first fills from zero are in flat (at τ = 2 — 97 %). Σ of the frozen MR by regime down / flat / up: −91 / −42 / +7 $ (21.01–30.06) and −28 / +74 / −14 $ (01.07–24.11) — all within ±100 $, there is no bag of money in the regime. For the frozen MR the only repeating (in both halves) minus cell — longs opened in the «down» regime (τ = 1): −101 and −37 $ (round trips +353 / +291 $ eaten by the exits by time −453 / −329 $).
- **Side (5.1):** for the MR with the floating center, shorts −430 / −326 $, longs +86 / +25 $ in both halves; for the frozen one the sign of the side changes (longs −199 / +76 $, shorts +73 / −45 $) — there is no stable side.
- **Why the direction does not help:** at τ = 1 the «not flat» regime is ≈ 31 % of episodes, and a regime change against the inventory closes the inventory at the market 6 587 / 6 106 times per half: round trips +1.2 / +0.9 k $, exits −1.3 / −1.0 k $, Σ −136 / −44 $ (worse than the frozen MR by −7 / −79 $). At τ = 2 the regime is ≈ 97 % flat: RD(2; no) ≈ frozen MR; the BTC filter changes nothing (RD(2; yes): +35 / −158 $, Δ −0 / −29 $). The rest of the loss — exits by time in flat: for RD(2; no) on 01.07–24.11 longs have round trips +956 $ against exits −869 $, shorts +927 $ against −977 $.

### 5.1. Where the money is: the regime at the first fill from zero and the side (descriptive)

Runs — the same MR(1.5; 120) and MR(1.5; 120) with a frozen center (the trading did not change: the maximum discrepancy with the earlier computation over 9 core rows on 539 coins is 0); regime — a label per §5.2 (τ = 1 and τ = 2, without BTC); the sum over rows = Σ round trips + Σ exits.

| run | half | Σ down | Σ flat | Σ up | Σ long | Σ short | episodes down / flat / up | exits past the edge: down / flat / up |
|---|---|---|---|---|---|---|---|---|
| T51_MR_t1 | 21.01–30.06 | -77 | -245 | -23 | 86 | -430 | 11 552 / 47 013 / 10 874 | 14 / 56 / 14 |
| T51_MR_t1 | 01.07–24.11 | -97 | -158 | -45 | 25 | -326 | 10 844 / 45 586 / 11 086 | 25 / 156 / 13 |
| T51_FZ_t1 | 21.01–30.06 | -91 | -42 | 7 | -199 | 73 | 2 382 / 9 507 / 1 923 | 4 / 27 / 6 |
| T51_FZ_t1 | 01.07–24.11 | -28 | 74 | -14 | 76 | -45 | 2 077 / 8 638 / 1 891 | 1 / 23 / 8 |
| T51_MR_t2 | 21.01–30.06 | -7 | -355 | 18 | 86 | -430 | 1 123 / 67 259 / 1 057 | 0 / 82 / 2 |
| T51_MR_t2 | 01.07–24.11 | -23 | -286 | 8 | 25 | -326 | 1 067 / 65 287 / 1 162 | 0 / 190 / 4 |
| T51_FZ_t2 | 21.01–30.06 | -16 | -121 | 11 | -199 | 73 | 208 / 13 449 / 155 | 0 / 37 / 0 |
| T51_FZ_t2 | 01.07–24.11 | -6 | 43 | -5 | 76 | -45 | 161 / 12 262 / 183 | 0 / 30 / 2 |

In detail (τ = 1; τ = 2 and the rest — in `tk729rd_attr`):

| run | half | regime at the first fill | side | Σ $ | round trips | Σ round trips $ | exits past the edge | other exits (time / against the regime) | Σ exits $ | episodes (regime) |
|---|---|---|---|---|---|---|---|---|---|---|
| T51_MR_t1 | 21.01–30.06 | down | long | -7 | 8 040 | 6 | 1 | 6 | -13 | 11 552 |
| T51_MR_t1 | 21.01–30.06 | down | short | -70 | 4 324 | -13 | 13 | 3 | -57 |  |
| T51_MR_t1 | 21.01–30.06 | flat | long | 41 | 23 565 | 110 | 22 | 11 | -69 | 47 013 |
| T51_MR_t1 | 21.01–30.06 | flat | short | -286 | 26 720 | -74 | 34 | 14 | -212 |  |
| T51_MR_t1 | 21.01–30.06 | up | long | 51 | 3 579 | 52 | 0 | 1 | -1 | 10 874 |
| T51_MR_t1 | 21.01–30.06 | up | short | -75 | 7 930 | 1 | 14 | 5 | -75 |  |
| T51_MR_t1 | 01.07–24.11 | down | long | -101 | 8 027 | -80 | 13 | 1 | -21 | 10 844 |
| T51_MR_t1 | 01.07–24.11 | down | short | 4 | 3 821 | 13 | 12 | 0 | -9 |  |
| T51_MR_t1 | 01.07–24.11 | flat | long | 64 | 23 305 | 182 | 60 | 3 | -118 | 45 586 |
| T51_MR_t1 | 01.07–24.11 | flat | short | -222 | 26 056 | 65 | 96 | 15 | -288 |  |
| T51_MR_t1 | 01.07–24.11 | up | long | 62 | 3 788 | 73 | 3 | 0 | -11 | 11 086 |
| T51_MR_t1 | 01.07–24.11 | up | short | -107 | 8 127 | -28 | 10 | 10 | -80 |  |
| T51_FZ_t1 | 21.01–30.06 | down | long | -101 | 1 120 | 353 | 2 | 1 114 | -453 | 2 382 |
| T51_FZ_t1 | 21.01–30.06 | down | short | 10 | 209 | 49 | 2 | 63 | -39 |  |
| T51_FZ_t1 | 21.01–30.06 | flat | long | -104 | 2 774 | 816 | 8 | 2 370 | -920 | 9 507 |
| T51_FZ_t1 | 21.01–30.06 | flat | short | 62 | 3 050 | 852 | 19 | 1 794 | -790 |  |
| T51_FZ_t1 | 21.01–30.06 | up | long | 5 | 126 | 36 | 0 | 63 | -30 | 1 923 |
| T51_FZ_t1 | 21.01–30.06 | up | short | 1 | 1 074 | 319 | 6 | 743 | -318 |  |
| T51_FZ_t1 | 01.07–24.11 | down | long | -37 | 1 005 | 291 | 0 | 909 | -329 | 2 077 |
| T51_FZ_t1 | 01.07–24.11 | down | short | 9 | 166 | 36 | 1 | 75 | -28 |  |
| T51_FZ_t1 | 01.07–24.11 | flat | long | 102 | 2 628 | 701 | 3 | 2 042 | -600 | 8 638 |
| T51_FZ_t1 | 01.07–24.11 | flat | short | -28 | 2 606 | 654 | 20 | 1 706 | -682 |  |
| T51_FZ_t1 | 01.07–24.11 | up | long | 12 | 138 | 35 | 0 | 68 | -23 | 1 891 |
| T51_FZ_t1 | 01.07–24.11 | up | short | -25 | 1 026 | 265 | 8 | 721 | -291 |  |

### 5.3–5.4. Bot RD(τ, BTC) and selection

| variant | half | Σ $ | round trips | Σ round trips $ | Σ exits $ | Sharpe | exits past the edge / by time / against the regime | months in plus | drawdown $ (% of margin) | re-high, days (max / mean / p90) | 95 % interval of Σ per day, block 7 / 21 | Δ to the frozen MR $ | interval of Δ per day, block 7 / 21 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| ABf_MR_c1.5_h120 | 21.01–30.06 | -129 | 8 353 | 2 423 | -2 549 | -1.01 | 26 / 6 147 / 0 | 2 of 6 | 295 (0.45 %) | 158 / 40.2 / 111 | [-2.8; 1.3] / [-2.7; 1.1] | — | — |
| ABf_MR_c1.5_h120 | 01.07–24.11 | 35 | 7 569 | 1 983 | -1 952 | 0.39 | 25 / 5 521 / 0 | 3 of 5 | 101 (0.16 %) | 67 / 16.3 / 67 | [-1.4; 2.0] / [-1.1; 1.8] | — | — |
| RD_t1_b0 | 21.01–30.06 | -136 | 4 720 | 1 200 | -1 335 | -2.38 | 10 / 1 055 / 6 587 | 1 of 6 | 187 (0.28 %) | 158 / 40.2 / 111 | [-1.9; 0.1] / [-1.8; 0.1] | -7 | [-1.58; 1.46] / [-1.55; 1.44] |
| RD_t1_b0 | 01.07–24.11 | -44 | 4 140 | 945 | -989 | -1.16 | 16 / 679 / 6 106 | 2 of 5 | 119 (0.18 %) | 124 / 13.4 / 6 | [-1.1; 0.5] / [-1.3; 0.7] | -79 | [-2.01; 0.91] / [-1.89; 0.71] |
| RD_t1_b1 | 21.01–30.06 | -155 | 7 400 | 2 091 | -2 243 | -1.53 | 26 / 3 969 / 3 167 | 1 of 6 | 201 (0.30 %) | 158 / 40.2 / 111 | [-2.3; 0.3] / [-2.1; 0.2] | -26 | [-1.87; 1.46] / [-2.31; 1.54] |
| RD_t1_b1 | 01.07–24.11 | -53 | 6 496 | 1 646 | -1 703 | -0.71 | 27 / 3 434 / 2 824 | 2 of 5 | 145 (0.23 %) | 145 / 49.0 / 116 | [-2.0; 1.2] / [-1.9; 1.3] | -88 | [-1.84; 0.64] / [-1.84; 0.62] |
| RD_t2_b0 | 21.01–30.06 | -142 | 8 039 | 2 231 | -2 370 | -1.25 | 29 / 5 002 / 2 078 | 2 of 6 | 245 (0.37 %) | 158 / 40.2 / 111 | [-2.5; 0.7] / [-2.3; 0.5] | -13 | [-0.75; 0.59] / [-0.83; 0.62] |
| RD_t2_b0 | 01.07–24.11 | 42 | 7 453 | 1 890 | -1 851 | 0.54 | 30 / 4 481 / 2 161 | 3 of 5 | 90 (0.14 %) | 63 / 7.7 / 22 | [-1.4; 1.9] / [-1.1; 1.8] | 7 | [-0.78; 0.85] / [-0.67; 0.77] |
| RD_t2_b1 | 21.01–30.06 | -158 | 8 242 | 2 387 | -2 542 | -1.25 | 26 / 6 071 / 188 | 2 of 6 | 301 (0.46 %) | 158 / 40.2 / 111 | [-2.9; 1.0] / [-2.7; 0.8] | -29 | [-0.45; 0.04] / [-0.44; 0.03] |
| RD_t2_b1 | 01.07–24.11 | 35 | 7 605 | 1 980 | -1 948 | 0.40 | 24 / 5 442 / 213 | 2 of 5 | 109 (0.17 %) | 68 / 13.4 / 57 | [-1.5; 2.0] / [-1.3; 1.9] | -0 | [-0.26; 0.27] / [-0.26; 0.24] |

Drawdown in % — of the margin 250 $ × the average number of coins active: for the frozen MR 261 (21.01–30.06) and 255 (01.07–24.11) coins active (margin 65 276 $ and 63 806 $); for the RD variants — their own number of coins active (row «margin» in `tk729rd_run`).

Re-high — days between new maxima of the cumulative Σ (longest / mean / p90 over the pauses). On 21.01–30.06 all five rows are the same: the maximum of the cumulative Σ is reached on the first day, there is no new one after it (158 days without a new maximum, mean pause 40.2, p90 111) — this is the same value as for the frozen MR. On 01.07–24.11 the rows differ (`result_rd.json`, `metrics`, `hw_max` / `hw_mean` / `hw_p90`; without a new computation).


**Verdict by the rule of §2 (comparison — with the frozen MR of §4): «no plus».**

| direction | selected RD (Sharpe on the selection half) | Σ $ / Sharpe on the check | frozen MR on the same half | lower bound of Σ per day > 0 (block 7 / 21) | months in plus ≥ ⅔ | Σ without the 10 best coins > 0 | RD better than the frozen MR (lower bound of the paired difference > 0, block 7 / 21) |
|---|---|---|---|---|---|---|---|
| 21.01–30.06 → 01.07–24.11 | RD_t2_b0 (-1.25) | 42 / 0.54 | 35 / 0.39 | no / no [-1.4; 1.9] / [-1.1; 1.8] | no (3 of 5, 4 needed) | no (-49 $) | no / no (Δ 7 $ per half, [-0.78; 0.85] / [-0.67; 0.77] per day) |
| 01.07–24.11 → 21.01–30.06 | RD_t2_b0 (0.54) | -142 / -1.25 | -129 / -1.01 | no / no [-2.5; 0.7] / [-2.3; 0.5] | no (2 of 6, 4 needed) | no (-220 $) | no / no (Δ -13 $ per half, [-0.75; 0.59] / [-0.83; 0.62] per day) |

Noise maximum of the annual Sharpe: of 4 selection variants 1.66 and 1.58, of 23 trials 3.09 and 2.95 (directions 01.07–24.11 and 21.01–30.06).

Where the money went for the selected RD (label = trading regime):

| run | half | Σ down | Σ flat | Σ up | Σ long | Σ short | episodes down / flat / up | exits past the edge: down / flat / up |
|---|---|---|---|---|---|---|---|---|
| RD_t2_b0 | 01.07–24.11 | 2 | 36 | 1 | 87 | -48 | 26 / 13 521 / 24 | 0 / 35 / 0 |
| RD_t2_b0 | 21.01–30.06 | 0 | -139 | -0 | -130 | -9 | 32 / 14 371 / 13 | 0 / 37 / 0 |

| run | half | regime at the first fill | side | Σ $ | round trips | Σ round trips $ | exits past the edge | other exits (time / against the regime) | Σ exits $ | episodes (regime) |
|---|---|---|---|---|---|---|---|---|---|---|
| RD_t2_b0 | 01.07–24.11 | down | long | 0 | 0 | 0 | 0 | 0 | 0 | 26 |
| RD_t2_b0 | 01.07–24.11 | down | short | 2 | 27 | 4 | 0 | 6 | -2 |  |
| RD_t2_b0 | 01.07–24.11 | flat | long | 86 | 3 648 | 956 | 7 | 3 650 | -869 | 13 521 |
| RD_t2_b0 | 01.07–24.11 | flat | short | -50 | 3 758 | 927 | 28 | 2 976 | -977 |  |
| RD_t2_b0 | 01.07–24.11 | up | long | 1 | 20 | 3 | 0 | 10 | -2 | 24 |
| RD_t2_b0 | 01.07–24.11 | up | short | 0 | 0 | 0 | 0 | 0 | 0 |  |
| RD_t2_b0 | 21.01–30.06 | down | long | 0 | 0 | 0 | 0 | 0 | 0 | 32 |
| RD_t2_b0 | 21.01–30.06 | down | short | 0 | 30 | 5 | 0 | 8 | -5 |  |
| RD_t2_b0 | 21.01–30.06 | flat | long | -130 | 3 913 | 1 114 | 9 | 3 956 | -1 244 | 14 371 |
| RD_t2_b0 | 21.01–30.06 | flat | short | -9 | 4 089 | 1 111 | 28 | 3 109 | -1 120 |  |
| RD_t2_b0 | 21.01–30.06 | up | long | -0 | 7 | 1 | 0 | 7 | -1 | 13 |
| RD_t2_b0 | 21.01–30.06 | up | short | 0 | 0 | 0 | 0 | 0 | 0 |  |

By month, Σ $ (check half; January — from 21.01):

| run | half | jan | feb | mar | apr | may | jun | jul | aug | sep | oct | nov |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| ABf_MR_c1.5_h120 | 01.07–24.11 |  |  |  |  |  |  | -16 | 21 | 35 | 7 | -13 |
| RD_t2_b0 | 01.07–24.11 |  |  |  |  |  |  | 9 | 20 | 15 | -2 | -1 |
| ABf_MR_c1.5_h120 | 21.01–30.06 | -50 | -98 | 19 | -38 | -46 | 84 |  |  |  |  |  |
| RD_t2_b0 | 21.01–30.06 | -47 | -87 | 2 | -12 | -36 | 38 |  |  |  |  |  |

### Deviations and interpretations of §5

- The BTC regime — the same T and the same τ as for the coin; if σ_eq of BTC is unknown (b ∉ (0; 1)), the BTC regime is flat. The coin regime with unknown K or σ_eq — flat. Recomputed every 15 minutes (the value at the close of the minute (t // 15)·15).
- T is computed as ln(K_t / K_{t−240}) / σ_eq, while PS-1065 records (K_t − K_{t−240}) / σ_eq: σ_eq is in units of ln-price, so the only dimensionally consistent reading is the logarithm of the ratio; this is an interpretation (amendment in the Chronicle). With NaN σ_eq (b ∉ (0; 1)) the regime is «flat»: the most trending stretches, where AR(1) does not return, are labelled flat and the inventory against the trend is not closed there; the protocol does not specify it, there are no new entries there (п. 1 §3).
- «Regime at the moment of the first fill from zero» — the regime at the close of the minute on which the quote that filled first at inventory 0 was placed (there are no long or short lots); all lots of the episode, until the inventory returns to zero, carry this label; side — the side of the lot. The round trips and exits of a lot are recorded when the lot is closed (unclosed inventory at the end of the half — in «other», it is not included in the tables of 5.1).
- Closing the inventory against the regime — at the close of the minute, like an exit past the edge: close price ∓ 1 bp, taker 3.5 bps, without a pause of the coin; on a change to «flat» and when the regime coincides, the inventory is run by the grid as usual.
- Runs of the labelling 5.1 — the same MR(1.5; 120) and MR(1.5; 120) with a frozen center without trading by regime (the regime is only a label): reconciliation with what was already computed — the maximum discrepancy is 0 over 9 core rows on 539 coins.
- Tests: `tools/grid/test_tk729_rd.py` — 7 new (29 in total): regime T (lag 240, held for 15 minutes, NaN → flat, threshold τ), the link with BTC, «up» without shorts / «down» without longs (the round trips are the same as for the neutral grid), closing the inventory against the regime at the market (computed $, long and short; with «flat» / by the regime the inventory is not closed), labelling by the regime of the episode, and also (per a remark of the TK-729 check) «a touch ≠ a fill» and «once per level per minute».
- Before the full run — a smoke run on ETHUSDT in a separate directory (code debugging, the parameters did not change after it); the first launch of the unit failed on the working directory (computed nothing) and was restarted.
- «% of margin»: margin = 250 $ × the average number of coins active. For the frozen MR 261 and 255 coins (65 276 $ and 63 806 $), for RD(2; no) 263 and 260 (65 807 $ and 65 056 $), for the MR with the floating center 357 and 363, for C0 514 and 527 (`tk729rd_run`, `tk729_run`).

### Reproduction of §5

Code — `tools/grid/` (`tk729_lib.py` — regime and labelling in the core, `tk729_cfg.py` — `regime_T`, `reg_from_T`, `combine_btc`, `rd_variants`, `tk729_rd.py` — analysis, `test_tk729_rd.py`). srv: `tk729_run.py --phase rd --procs 4` (539 coins, 311 s, unit `tk729-rd2`) → `tk729_rd.py` → `result_rd.json`, `tables_rd.md`, `tables_rd51.md`, tables `tk729rd_run`, `tk729rd_attr`, `tk729rd_day` in `/data/tk729/tk729.sqlite` (В-179).

## Coin basket (§6, PS-1066, TK-730)

Question: can a basket of coins on which the grid will earn next week be chosen in advance, from the past (the owner's words: «ищем баскет монет в правильном режиме для трейдинга грида а не вешаем на все 500 монет грид и радуемся»). The bots are the ready-made C0 (grid 0.5 %) and MRf (MR(1.5; 120), center frozen while inventory is held), the daily series by coin — from the TK-729 runs (the check of the sums on the halves of §2 matched: C0 −90 410 / −86 806 $, MRf −129 / +35 $), the bots were not recomputed. 43 weeks Mon–Sun (26.01 … 16.11, starts), c539, the universe of a week — coins with ≥ 7 days of history (490–530). Intervals — block bootstrap by weeks (block 3, 20 000, seed 20261128). Interpretations — L-489 / L-490.

### 6.1 Persistence of a coin's P&L week → week

| bot | Spearman ρ w → w+1 [95 %] | H1 / H2 | coins in the pair | top decile on w+1, $ per coin | all coins, $ per coin | difference [95 %] | Σ of the top decile on w+1, $ per week |
|---|---|---|---|---|---|---|---|
| C0 | +0.073 [0.057; 0.089] | 0.084 / 0.065 | ≈ 519 | −7.11 (≈ 52 coins) | −7.28 | +0.17 [−1.40; +1.76] | −374 |
| MRf | +0.040 [0.016; 0.064] | 0.057 / 0.024 | ≈ 132 | +0.062 (23 coins) | −0.001 | +0.063 [−0.005; +0.128] | +1.6 |

ρ is distinguishable from 0 for both bots, but small; «no basket by the past result» is not written automatically. The money of the top decile is indistinguishable from the rest (the intervals of the difference include 0): for C0 the top 52 coins of the previous week lose on average −374 $ per week.

### 6.2 Regime features: rank correlation (IC) of a week's feature with the P&L of that week

IC — mean over 43 weeks; p — two-sided bootstrap, Holm over 8 per bot; «passes» = Holm < 0.05 and one sign on H1 and H2. 16 trials.

| bot | feature | IC [95 %] | Holm p | H1 / H2 | passes |
|---|---|---|---|---|---|
| C0 | P&L of the previous week | +0.077 [+0.059; +0.095] | 0.001 | +0.090 / +0.061 | yes |
| C0 | sawtoothness | +0.028 [+0.011; +0.045] | 0.002 | +0.047 / +0.007 | yes |
| C0 | VR 60 min | −0.031 [−0.046; −0.015] | 0.001 | −0.037 / −0.025 | yes |
| C0 | OU half-life | −0.040 [−0.054; −0.027] | 0.001 | −0.045 / −0.035 | yes |
| C0 | σ_eq / step 0.5 % | −0.059 [−0.085; −0.031] | 0.001 | −0.060 / −0.057 | yes |
| C0 | turnover | −0.027 [−0.051; −0.002] | 0.061 | −0.058 / +0.009 | no |
| C0 | beta to BTC | −0.036 [−0.069; −0.004] | 0.061 | −0.064 / −0.004 | no |
| C0 | trend strength | −0.030 [−0.049; −0.012] | 0.002 | −0.050 / −0.008 | yes |
| MRf | P&L of the previous week | +0.030 [+0.012; +0.050] | 0.003 | +0.044 / +0.014 | yes |
| MRf | sawtoothness | +0.003 [−0.022; +0.029] | 1.000 | −0.014 / +0.023 | no |
| MRf | VR 60 min | 0.000 [−0.024; +0.024] | 1.000 | +0.017 / −0.020 | no |
| MRf | OU half-life | −0.019 [−0.042; +0.004] | 0.487 | −0.004 / −0.037 | no |
| MRf | σ_eq / step 0.5 % | +0.056 [+0.038; +0.074] | 0.001 | +0.063 / +0.048 | yes |
| MRf | turnover | +0.028 [+0.005; +0.050] | 0.094 | +0.031 / +0.025 | no |
| MRf | beta to BTC | −0.015 [−0.035; +0.005] | 0.518 | −0.010 / −0.021 | no |
| MRf | trend strength | −0.002 [−0.028; +0.022] | 1.000 | +0.020 / −0.028 | no |

Statistically «pass» 8 of 16, but |IC| ≤ 0.08, and for C0 all coins on average are in minus (−7.3 $ per coin-week) and the best baskets by features remain losing (6.3).

### 6.3 Basket: top K coins by a feature, selection on one half → check on the other

32 candidates (bot × 8 features × K ∈ {20; 50}) for each direction; the sign — the mean IC of the training half; selection by the Σ of the basket on training. Metrics — В-169 (margin 250 $ × K).

| direction | selected | Σ training, $ | Σ check, $ | Sharpe | drawdown $ (% of margin) | re-high, d (max / mean / p90) | lower bound of Σ/day, blocks 7 / 21, $ | months in plus | Σ without the 3 best, $ | better than all MRf coins: basket Σ − K × mean, bound 7 / 21 |
|---|---|---|---|---|---|---|---|---|---|---|
| H1 → H2 (check 06.07–22.11) | MRf, P&L of the previous week, sign +, K = 20 | +30 | **+29** | 2.90 | 9 (0.18 %) | 46 / 5.0 / 5.9 | −0.07 / −0.11 | 3 of 5 | +9 | −0.05 / −0.10 (basket +29 $, mean of 20 coins +0.8 $) |
| H2 → H1 (check 26.01–05.07) | MRf, OU half-life, sign −, K = 50 | +48 | **−34** | −0.97 | 64 (0.51 %) | 156 / 32.2 / 94.4 | −0.67 / −0.52 | 2 of 5 | −56 | −0.51 / −0.38 (mean of 50 coins −13 $) |

The conditions «the basket works» are not met in either direction (lower bounds < 0, months in plus fewer than ⅔ in both, not better than all coins); the directions give different signs of Σ (+29 / −34 $) → by the rule L-489 п. 6 the word **«unclear»** (in essence — there is no proven basket). Descriptive: the best C0 baskets lose: check −701 $ (H1 → H2) and −1 400 $ (H2 → H1), 0 of 16 C0 baskets are in plus on the check in both directions; among 16 MRf baskets 5 and 4 are in plus on the check (sums in tens of $). The training Σ does not predict the check Σ: of 6 and 10 candidates with training Σ > 0, 3 and 3 are in plus on the check.

Noise: the expected maximum of the annual Sharpe from noise at 48 trials (16 + 32) — 3.65 (check 06.07–22.11) and 3.40 (26.01–05.07), together with §1–§5 (71 trials) — 3.89 and 3.63; the best Sharpe on the check 2.90 is below both thresholds. Baskets by week — `/data/tk730/tk730.sqlite`, table `t730_63members` (1 550 rows).

### Deviations and interpretations of §6

- Weeks — only full ones (23–24.11 excluded, 2 days of 7); halves by the start date of the week: H1 — 23 weeks (26.01–29.06), H2 — 20 (06.07–16.11): in §6 «26.01–29.06 / 30.06–23.11». Recorded (L-489, L-490).
- The feature «P&L of the previous week» for the first week 26.01 for MRf — over 19–25.01, where MR trades from 21.01 (warm-up): one week of 43.
- «Coin trading in a week» = ≥ 1 placed entry; ρ — over the coins trading in both weeks (as in §6.1), the top decile — among those that traded in week w.
- The universe of the basket and of the average over all coins — coins with the sawtoothness feature (≥ 7 days of history).
- Tests (before reading): `tools/grid/test_tk730.py` (17: features on synthetic data with known VR / half-life / σ_eq / beta / trend, week alignment and «no look-ahead», ρ, IC, Holm), `test_tk730_basket.py` (9: a planted signal, a null world, the signal of «the next week» is not visible, basket composition and days, without the 3 best, months, verdict words).

### Reproduction of §6

Code — `tools/grid/` (`tk730_lib.py` — weeks, features, ρ, bootstrap; `tk730_feat.py` — features by minute bars; `tk730_an.py daily|s61|s62|s63`; `tk730_basket.py`). srv: `/data/tk730/` (`daily.npz`, `feat/`, `tk730.sqlite`, `r61.json`, `r62.json`, `r63.json`); features — 191 s on 4 processes, analysis — seconds.

## Money map (§6.4, PS-1070, TK-730)

Descriptive, does not enter the counter; everything is «found on this data» («найдено на этих данных»). The owner's question: «выясняй где можно заработаь». A new journal of closed lots of the core (C0: 13 852 475 lots, MRf: 27 659), a run of 539 coins in 215 s; gate: rows 0–8 of the run equal the ready C0 and MRf of TK-729 on all coins (yes, yes). Σ by the journal H1 / H2: C0 −90 741 / −86 354 $, MRf −125 / +30 $ (by day −90 410 / −86 806 and −129 / +35: the difference is the estimate of what was open at the end of the data, which is not in the journal; L-495 п. 1). Interpretations — L-495.

**Main point: money is lost not by time and not by coin, but in forced closes.** Round trips (entry + exit) are in plus in each of the 24 hour buckets for both bots and on both halves: C0 +879 363 / +724 176 $, MRf +2 425 / +1 982 $; forced closes (edge, time) eat more: C0 −970 104 / −810 530 $, MRf −2 550 / −1 952 $. For C0 all 24 hours, 7 days, 9 thirds, 2 funding windows and 3 ages are in minus on both halves (the only exception — hour 23 on H2: +589 $ against −2 470 $ on H1).

| slice | C0: cells in plus on H1 / H2 / on both | MRf: the same | MRf: expectation «on both» under independence of the halves (n₁·n₂/n) |
|---|---|---|---|
| hour UTC (24) | 0 / 1 / 0 | 11 / 13 / **5** (hours 0, 13, 16, 17, 23) | 6.0 |
| day of week (7) | 0 / 0 / 0 | 2 / 3 / **2** (Mon, Tue) | 0.9 |
| funding window (2) | 0 / 0 / 0 | 1 / 2 / **1** (±30 min) | 1.0 |
| listing age (3 of 4; «>365» is empty by construction) | 0 / 0 / 0 | 1 / 2 / **1** («<90») | 0.7 |
| thirds: turnover, σ_eq, price tick ÷ grid step (9) | 0 / 0 / 0 | 2 / 6 / **2** (middle of turnover, bottom «tick ÷ step») | 1.3 |
| total | 0 | **11 of 45** | ≈ 9.8 |

MRf numbers for the candidate cells (Σ H1 / H2, $; lots H1 / H2): hour 13 +27.2 / +15.8 (893 / 800), hour 0 +3.4 / +9.7, hour 16 +6.0 / +19.0, hour 17 +13.6 / +20.7, hour 23 +8.2 / +8.5; Mon +63.3 / +17.7 (2 201 / 1 853), Tue +98.0 / +95.3 (1 970 / 2 182) — versus Wed–Sat −73 / −29, −54 / −7, −1 / −17, −120 / −74 and Sun −38 / +44; funding window +5.7 / +28.6 (2 098 / 1 747 lots) versus the rest of the time −130 / +1.5; age «<90» +23.4 / +9.4 (549 / 343 lots) versus «before the cache» −139 / +27 and «90–365» −9 / −6; middle of turnover +8.0 / +13.2, bottom «price tick ÷ grid step» +9.1 / +54.0 versus top −113 / −20. The worst: Saturday −120 / −74, top «tick ÷ step» −113 / −20, middle σ_eq −84 / +22.

Coins: Σ > 0 in both halves — C0 **9 of 528** (traded in both; expectation under independence 4.6; p = 0.031 by permutations, 10 000, seed 20261128; sums 2…121 $ per half against −90 k overall), MRf **114 of 486 (23.5 %)** with expectation 114.4 (p = 0.56) → for MRf there is no persistence by coin; for C0 — 9 coins (AWE, B2, BTCDOM, FF, GPS, LIT, ORDER, QNT, TRADOOR) against the background of an almost entirely losing group. List — `t730_64coins`.

Result of §6.4: for MRf 11 cells are in plus in both halves versus ≈ 9.8 under independence (most clearly — Mon / Tue, hour 13, the funding window; sums of tens of dollars); the map as a whole is no different from a random one. These are candidates, not conclusions; a separate protocol with a forward check from 25.11 — at the owner's decision. Tables — `/data/tk730/tk730.sqlite`, `t730_64` (hour, hour round trips only, day of week, funding, age, thirds) and `t730_64coins`.

## Position management (§7, PS-1067 / PS-1068 / PS-1069, TK-730)

Layers on top of MRf in the computation of one coin (core `grid_run`: size multiplier by minute `szm`, daily loss limit `limit`); PM3 (hedge through BTC) removed (PS-1068). Gate: PM0 equals TK-729 byte-for-byte on 539 coins — yes. «The layer is useful» (L-494 п. 5): (A) drawdown in % of margin below PM0 and the lower bounds of the difference of Σ per day (blocks 7 and 21) ≥ −10 % |mean daily Σ of PM0|; or (B) Sharpe above PM0 and both lower bounds > 0.

**Result: no layer is useful on any of the four sets.** PM1 (size ∝ σ_ref / σ_eq of the coin, cap 2): on the basket H1 → H2 better by Σ, Sharpe and drawdown, but the bounds of the difference include 0 and are below the tolerance; on the other two sets worse or equal. PM4 (daily coin loss limit 25 / 50 / 100 $ at the stake 500 $): 0 triggers — the daily loss of a coin for MRf does not reach 25 $, the series equal PM0.

| set | layer | Σ, $ | Sharpe | drawdown $ (% of margin) | re-high, d (max / mean / p90) | difference of Σ/day to PM0, $: mean; block 7 [95 %]; block 21 [95 %] | useful |
|---|---|---|---|---|---|---|---|
| basket H1 → H2 (MRf, P&L of the previous week, K = 20; 06.07–22.11) | PM0 | +29.1 | 2.90 | 9.2 (0.184 %) | 46 / 5.0 / 5.9 | — | — |
| | PM1b | +36.8 | 3.62 | 6.2 (0.122 %) | 25 / 3.7 / 9.8 | +0.055; [−0.05; +0.16]; [−0.05; +0.15] | no |
| | PM4 25 / 50 / 100 | +29.1 | 2.90 | 9.2 (0.184 %) | 46 / 5.0 / 5.9 | 0 (0 triggers) | no |
| basket H2 → H1 (MRf, OU half-life, K = 50; 26.01–05.07) | PM0 | −34.2 | −0.97 | 63.8 (0.510 %) | 156 / 32.2 / 94.4 | — | — |
| | PM1b | −38.2 | −1.14 | 65.6 (0.518 %) | 156 / 32.2 / 94.4 | −0.025; [−0.13; +0.08]; [−0.11; +0.07] | no |
| | PM4 25 / 50 / 100 | −34.2 | −0.97 | 63.8 (0.510 %) | the same | 0 (0 triggers) | no |
| all MRf coins, H1 (26.01–05.07) | PM0 | −87.4 | −0.72 | 277.4 (0.426 %) | 156 / 32.2 / 94.4 | — | — |
| | PM1a | −123.9 | −0.95 | 322.6 (0.461 %) | 156 / 32.2 / 94.4 | −0.227; [−0.59; +0.15]; [−0.51; +0.07] | no |
| | PM4 25 / 50 / 100 | −87.4 | −0.72 | 277.4 (0.426 %) | the same | 0 (0 triggers) | no |
| all MRf coins, H2 (06.07–22.11) | PM0 | +32.2 | 0.38 | 101.0 (0.159 %) | 67 / 10.0 / 31.0 | — | — |
| | PM1a | +34.4 | 0.37 | 124.4 (0.180 %) | 67 / 10.0 / 30.4 | +0.016; [−0.40; +0.44]; [−0.39; +0.41] | no |
| | PM4 25 / 50 / 100 | +32.2 | 0.38 | 101.0 (0.159 %) | the same | 0 (0 triggers) | no |

Noise: the expected maximum of the annual Sharpe from noise at 87 trials (71 from §1–§6 + 16 from §7) — 4.01 (06.07–22.11) and 3.74 (26.01–05.07); the best Sharpe of a layer on the check (PM1b on the basket, 3.62) is below both thresholds, as is that of PM0 (2.90). Margin: basket — 250 $ × Σ of the size multipliers (PM1b: 5 065 $ at K = 20), all coins — 250 $ × the number of coins active. Monthly series — table `t730_7res`, column `months`.

What PM4 shows: the coin loss limit of 25 $ per day never triggered — for the MRf grid at the stake 500 $ the daily loss of one coin is less than 5 % of the stake; values below 25 $ were not checked (protocol — 25 / 50 / 100). The MRf loss comes as a stream of forced closes, not as single failures of a coin (§6.4).

### Deviations and interpretations of §6.4 and §7

- §6.4: a fourth age bucket «before the cache» (coins listed before the start of the cache 12.12.2025, age unknown); «> 365» is empty by construction; the three age buckets from the protocol could not be obtained (L-495 п. 5).
- §6.4: the column «expectation under independence» (n₁·n₂/n) was added after reading the tables, it is not in the protocol — only for scale; the permutation from the protocol was applied to coins (п. 5), not to cells.
- §6.4: Σ by the lot journal and by day differ by the estimate of what was open at the end of the data (MRf −125 versus −129 $); slices 1, 3, 4 — by the journal, 2 and 5 — by day.
- §7: on the basket of §6.3 the verdict is «unclear», PM on it is a description plus the formal rule (L-494 п. 5); for «all MRf coins» — a description on both halves.
- Warning `overflow encountered in exp` in `tk729_lib.py:202` (OU fit, minutes with b ≥ 1) — TK-729 core code, not changed; the values are masked (`st`), the «byte-for-byte» gate passed.
- Tests (before reading): `tools/grid/test_tk730_pm.py` (15), `tools/grid/test_tk730_map.py` (10); 80 in `tools/grid` in total.

### Reproduction of §6.4 and §7

Code — `tools/grid/tk730_pm.py` (`prep`, `run`, `an`: layers of §7) and `tk730_map.py` (`run` — lot journal, 5 processes, 215 s; `an` — tables, 70 s). srv: `/data/tk730/` (`r7.json`, `r64.json`, `an-map.txt`, `res/`, `tk730.sqlite`: `t730_7res`, `t730_64`, `t730_64coins`).

## Reversed R:R (§8, PS-1071, TK-731)

All 8 variants were computed from 01.01 with the state carried over, measured on the same halves as C0 (21.01–30.06 — 161 days, 01.07–24.11 — 147 days), 539 coins, 500 $ per coin. The run — 544 s on 4 processes; gate: **C0 with the new core = −90 410 / −86 806 $ (−90 409.98 / −86 805.59) — matched TK-729 to the dollar, by coins and days the maximum discrepancy is 2·10⁻¹¹ $**; the sum over cycles = Σ P&L of each variant (discrepancy ≤ 7·10⁻¹⁰ $). Metrics — В-169, no medians. All — «found on this data».

### Result of §8

**Verdict by the rule recorded in advance: «no plus».** All 16 pairs (variant × half) are in minus, none with Σ > 0 and none with the lower bound of Σ per day > 0. By Sharpe the best on both halves is **AB2** (anti-grid, step 2 %): Σ −86 345 $ (H1) and −80 549 $ (H2), Sharpe −11.03 and −11.79; against C0 +4 065 and +6 257 $ per half, but the lower bound of the difference per day is < 0 at blocks 7 and 21 — «better than C0» is not met. Check in both directions: H1 → H2 — AB2, Σ −80 549 $, Sharpe −11.79; H2 → H1 — AB2, Σ −86 345 $, Sharpe −11.03; none of the six conditions is met in either direction. The signs of blocks 7 and 21 coincide (both «no») → not «unclear».

**What we reversed and what came out.** R:R per cycle for C0 is 0.12 (1 : 8.2; share of profitable 87.8 %, breakeven 89.1 %). For all variants R:R became better, but the share of profitable cycles fell more:

| variant | R:R (H1 / H2) | share of profitable (H1 / H2) | breakeven (H1 / H2) |
|---|---|---|---|
| C0 | 0.122 / 0.121 | 87.8 / 87.6 % | 89.1 / 89.2 % |
| ES2 | 0.616 / 0.619 | 54.2 / 54.1 % | 61.9 / 61.8 % |
| ES3 | 0.387 / 0.387 | 66.8 / 66.8 % | 72.1 / 72.1 % |
| ES5 | 0.232 / 0.231 | 78.0 / 78.1 % | 81.2 / 81.2 % |
| AB0,5 | 5.134 / 5.271 | 6.2 / 6.5 % | 16.3 / 15.9 % |
| AB1 | 6.269 / 6.267 | 7.1 / 7.4 % | 13.8 / 13.8 % |
| **AB2** | **7.312 / 6.929** | **8.1 / 8.0 %** | **12.0 / 12.6 %** |
| HY3 | 0.436 / 0.438 | 56.9 / 57.3 % | 69.6 / 69.5 % |
| HY5 | 0.309 / 0.308 | 69.0 / 69.3 % | 76.4 / 76.5 % |

- **(a) Early stop ES(k) is worse than C0:** Σ −161 016 / −130 087 $ (ES2), −144 340 / −117 983 (ES3), −123 314 / −101 447 (ES5) versus −90 410 / −86 806. The loss per exit fell 4–25 times (ES2 −0.275 $ versus −6.90 for C0), but there became 3.5–16 times more exits (ES2: 2 306 426 versus 140 556 on H1), the round trips are almost twice fewer (+472 799 versus +879 404 $) — the total loss grew. The shorter the stop, the worse: ES5 is better than ES3, ES3 is better than ES2.
- **(b) Anti-grid AB(g) — the wider the step, the smaller the loss, but it does not reach zero:** AB0.5 −780 520 / −589 107 $, AB1 −280 540 / −219 433, **AB2 −86 345 / −80 549**. An AB2 cycle loses on average −0.69 $ (H1: 125 550 cycles; profitable 8.1 % at +15.22 $, losing 91.9 % at −2.08 $); to reach zero 12.0 % profitable are needed, while there are 8.1 % (shortfall ≈ 4 pp). A narrow step drowns in stops: AB0.5 — 10.96 M entries and 9.73 M triggers of its own stop at −0.16 $ (step 0.5 % × 25 $ = 0.125 $ plus costs).
- **(c) Hybrid HY(k) — worse than both parents:** HY3 −333 798 / −260 892 $, HY5 −237 909 / −188 872 (ES3 −144 340, AB0.5 −780 520). Round trips and the AB phase do not compensate each other: the grid stop −0.61 / −1.73 $ plus the stop of the AB part −0.17 $ plus costs at every switch (for HY3 on H1: 3.27 M round trips, 0.85 M switches grid → AB).
- The best ten coins for AB2: +1 084 / +910 $, the worst ten −14 973 / −14 437 $; without the ten best Σ = −87 429 / −81 459 $. Coins in plus (Σ > 0): 76 of 528 / 69 of 538 (for C0 — 51 / 48). New maximum: for AB2 on H2 it was not updated even once (147 days under water, 100 %), on H1 — maximum 144 / mean 53.7 / p90 117 days in a row, under water 98.8 %; for the other 7 variants and C0 — 100 % of days under water.

### Selection in both directions and noise

| selection by Sharpe on | check | selected | Sharpe of selection | Σ on the check | Sharpe of the check | noise of the maximum of 8 / of 95 (check half) | lower bound of Σ per day (block 7 / 21), $ | Δ to C0, Σ $ | Δ to C0, lower bound per day (block 7 / 21), $ |
|---|---|---|---|---|---|---|---|---|---|
| H1 (161 days) | H2 (147 days) | AB2 | −11.03 | −80 549 | −11.79 | 2.30 / 3.96 | −667.1 / −663.4 | +6 257 | −171.5 / −155.7 |
| H2 | H1 | AB2 | −11.79 | −86 345 | −11.03 | 2.20 / 3.78 | −687.9 / −728.7 | +4 065 | −263.7 / −293.9 |

Sharpe of all 8 variants on selection: H1 — ES2 −37.67, ES3 −30.31, ES5 −19.27, AB0.5 −56.03, AB1 −32.27, AB2 −11.03, HY3 −48.42, HY5 −33.32; H2 — ES2 −44.09, ES3 −31.54, ES5 −18.89, AB0.5 −70.97, AB1 −34.92, AB2 −11.79, HY3 −66.60, HY5 −37.57. The expected maximum of Sharpe from noise at 8 (2.2–2.3) and at 95 (3.8–4.0) trials is a useful scale only for positive values; here the best Sharpe is negative on all 16 pairs, the matter does not reach the noise scale.

### All variants by halves (Σ $, cycles, metrics)

| variant | half | Σ $ | cycles | mean plus / mean minus of a cycle, $ | Sharpe | drawdown $ (% of margin) | months in plus | coins in plus |
|---|---|---|---|---|---|---|---|---|
| C0 | H1 | −90 410 | 1 109 488 | +0.647 / −5.305 | −8.67 | 90 651 (70.6 %) | 0 of 6 | 51 of 528 |
| C0 | H2 | −86 806 | 901 768 | +0.656 / −5.413 | −9.93 | 86 806 (65.9 %) | 0 of 5 | 48 of 538 |
| ES2 | H1 | −161 016 | 4 823 418 | +0.165 / −0.269 | −37.67 | 161 016 (125.4 %) | 0 of 6 | 0 of 528 |
| ES2 | H2 | −130 087 | 3 911 147 | +0.166 / −0.268 | −44.09 | 130 087 (98.7 %) | 0 of 5 | 0 of 538 |
| ES3 | H1 | −144 340 | 3 407 266 | +0.222 / −0.572 | −30.31 | 144 340 (112.4 %) | 0 of 6 | 1 of 528 |
| ES3 | H2 | −117 983 | 2 763 383 | +0.223 / −0.577 | −31.54 | 117 983 (89.5 %) | 0 of 5 | 0 of 538 |
| ES5 | H1 | −123 314 | 2 146 311 | +0.340 / −1.467 | −19.27 | 123 314 (96.1 %) | 0 of 6 | 10 of 528 |
| ES5 | H2 | −101 447 | 1 737 464 | +0.345 / −1.494 | −18.89 | 101 447 (77.0 %) | 0 of 5 | 5 of 538 |
| AB0.5 | H1 | −780 520 | 1 896 779 | +3.424 / −0.667 | −56.03 | 780 520 (608.0 %) | 0 of 6 | 2 of 528 |
| AB0.5 | H2 | −589 107 | 1 499 320 | +3.512 / −0.666 | −70.97 | 589 107 (447.0 %) | 0 of 5 | 0 of 538 |
| AB1 | H1 | −280 540 | 501 521 | +7.242 / −1.155 | −32.27 | 280 540 (218.5 %) | 0 of 6 | 8 of 528 |
| AB1 | H2 | −219 433 | 403 770 | +7.340 / −1.171 | −34.92 | 219 433 (166.5 %) | 0 of 5 | 6 of 538 |
| **AB2** | **H1** | **−86 345** | 125 550 | +15.216 / −2.081 | −11.03 | 87 156 (67.9 %) | 1 of 6 | 76 of 528 |
| **AB2** | **H2** | **−80 549** | 102 937 | +14.941 / −2.156 | −11.79 | 80 549 (61.1 %) | 0 of 5 | 69 of 538 |
| HY3 | H1 | −333 798 | 3 023 427 | +0.263 / −0.604 | −48.42 | 333 798 (260.0 %) | 0 of 6 | 1 of 528 |
| HY3 | H2 | −260 892 | 2 451 707 | +0.267 / −0.608 | −66.60 | 260 892 (198.0 %) | 0 of 5 | 1 of 538 |
| HY5 | H1 | −237 909 | 2 136 929 | +0.354 / −1.147 | −33.32 | 237 909 (185.3 %) | 0 of 6 | 2 of 528 |
| HY5 | H2 | −188 872 | 1 729 162 | +0.360 / −1.170 | −37.57 | 188 872 (143.3 %) | 0 of 5 | 1 of 538 |

Margin — as for C0 (250 $ × coins active: 128 and 132 k $), so «% of margin» is comparable between variants; for ES and HY less is actually engaged (mean |net| per coin-minute: ES2 14 $, ES5 41 $, HY3 32 $, C0 81–82 $, AB 80–83 $). Cycles open at the end of the half (estimated at the close, included in the computation): 275–487 per variant.

### Loss per stop ($)

| variant | kind | H1: count, mean, worst 1 % | H2: count, mean, worst 1 % |
|---|---|---|---|
| C0 | exit past the edge (market) | 140 556; −6.900; −24.879 | 116 093; −6.986; −28.182 |
| ES2 | exit past the edge | 2 306 426; −0.275; −2.020 | 1 876 199; −0.273; −2.189 |
| ES3 | exit past the edge | 1 182 122; −0.631; −3.771 | 959 884; −0.632; −4.157 |
| ES5 | exit past the edge | 491 172; −1.755; −8.326 | 397 681; −1.775; −9.439 |
| AB0.5 | own stop | 9 729 282; −0.162; −0.629 | 7 675 564; −0.162; −0.670 |
| AB0.5 | edge (closed at the market) | 138 982; +5.733; −2.247 | 114 366; +5.724; −3.187 |
| AB1 | own stop | 2 519 874; −0.291; −1.003 | 2 029 017; −0.293; −1.115 |
| AB1 | edge | 38 743; +11.711; +0.950 | 32 288; +11.614; −1.566 |
| AB2 | own stop | 609 598; −0.546; −1.600 | 504 890; −0.553; −1.936 |
| AB2 | edge | 10 401; +23.735; +7.711 | 8 492; +23.457; +5.315 |
| HY3 | grid edge | 846 652; −0.613; −3.375 | 688 294; −0.612; −3.660 |
| HY3 | own stop AB | 2 630 706; −0.167; −0.720 | 2 096 693; −0.167; −0.776 |
| HY3 | edge AB | 36 733; +5.658; −4.171 | 30 560; +5.633; −5.358 |
| HY5 | grid edge | 405 800; −1.729; −7.616 | 326 736; −1.740; −8.399 |
| HY5 | own stop AB | 1 473 544; −0.171; −0.821 | 1 207 194; −0.172; −0.911 |
| HY5 | edge AB | 20 870; +5.541; −6.627 | 17 901; +5.557; −7.972 |

Risk : profit per stop for AB2: −0.55 $ per stop (≈ step 2 % × 25 $ = 0.50 $ plus ≈ 0.05 $ of costs and stop slippage, not decomposed) versus +23.5 $ on average when closed at the market beyond the edge (the parts that went along with the price are closed there). The worst 1 % of AB2 stops — −1.60 / −1.94 $ (for C0 −24.9 / −28.2 $). That is, the loss per stop is 12–13 times smaller than for C0, but the exits past the edge, where the mean is positive, are only 10 401 / 8 492 out of 125 550 / 102 937 cycles.

### Difference from C0 (paired, $/day)

| variant | H1: Σ of the difference $ | H1: block 7 [lower; upper] | H2: Σ of the difference $ | H2: block 7 [lower; upper] |
|---|---|---|---|---|
| ES2 | −70 606 | −438.6 [−557.9; −308.7] | −43 281 | −294.4 [−433.7; −142.8] |
| ES3 | −53 930 | −335.0 [−439.1; −220.8] | −31 177 | −212.1 [−330.5; −83.1] |
| ES5 | −32 904 | −204.4 [−286.0; −116.5] | −14 641 | −99.6 [−182.4; −9.5] |
| AB0,5 | −690 110 | −4 286.4 [−4 805.3; −3 806.4] | −502 302 | −3 417.0 [−3 795.1; −3 016.3] |
| AB1 | −190 130 | −1 180.9 [−1 511.8; −842.7] | −132 628 | −902.2 [−1 167.6; −614.7] |
| **AB2** | **+4 065** | **+25.3 [−263.7; +362.5]** | **+6 257** | **+42.6 [−171.5; +267.1]** |
| HY3 | −243 388 | −1 511.7 [−1 734.8; −1 301.0] | −174 087 | −1 184.3 [−1 363.5; −983.8] |
| HY5 | −147 499 | −916.2 [−1 073.6; −768.7] | −102 066 | −694.3 [−810.6; −557.7] |

Block 21 — the same by sign (AB2: H1 [−293.9; +392.4], H2 [−155.7; +262.7]); the full table — `/data/tk731/tables.md`.

### By month and slices (AB2 and C0)

Σ by month, $ — AB2 H1: Jan +2, Feb −13 304, Mar −14 136, Apr −29 809, May −12 752, Jun −16 346; H2: Jul −17 113, Aug −23 569, Sep −19 151, Oct −14 827, Nov −5 888. C0 H1: −14 441, −25 001, −7 361, −12 863, −10 323, −20 421; H2: −9 511, −19 758, −13 910, −27 882, −15 745. AB2 — 1 month in plus out of 11 (January, +2 $ — the starting month with an incomplete window); C0 — 0 of 11.

Thirds by volatility (NATR30), AB2, Σ $ (coins in plus of ≈ 176–180): bottom −5 799 / −9 016 (47 / 42), middle −14 504 / −17 259 (23 / 15), top −66 041 / −54 274 (6 / 12). Thirds by turnover: −14 954 / −15 707, −29 016 / −25 293, −42 374 / −39 549. Coins where AB2 earns (max.): 0G +166 $, ZEC +123 $, UNI +118 $ (H1); PONS +136 $, SPK +110 $, SUPER +92 $ (H2) — pennies against the worst (SIREN −2 195 $, AKE −3 146 $). The full «10 best / worst» and thirds of all variants — in the DB (`tk731_coin`, `tk731_tercile`).

### Funding (descriptive, assumption 0.01 % per 8 h)

Net by the sign of the position («+» — received): AB2 +868 / +874 $ per half, AB1 +514 / +443, AB0.5 +327 / +264, C0 −326 / −261, ES2…ES5 −98…−18, HY −71…+26 $. Up to 0.9 k $ per half against tens of thousands of loss: does not affect the conclusion.

### Deviations and interpretations of §8

- Core: ES(k) and C0 (ES(10)) are computed in one pass per minute without the two paths O→H→L→C / O→L→H→C — they have no stop orders inside the minute (the exit past the edge — at the close), so the order inside the minute does not affect them; two paths — for AB and HY (stop orders). This is how C0 reproduces TK-729 to the dollar.
- A stop order placed when the price has already passed it is executed at the open of the next minute (taker + 1 bp) — as in the protocol; covered in the tests.
- A cycle (from zero inventory to zero) is cut at the boundaries of the halves: at 30.06 / 24.11 an open cycle is estimated at the close of the last minute and marked; Σ over cycles matches the Σ P&L of the half (≤ 7·10⁻¹⁰ $).
- Margin for all variants — as for C0 of TK-729 (250 $ × coins active), per the protocol.
- The edge (a close beyond the 10th level for AB, beyond the k-th for ES / HY) triggers only with non-zero inventory — «the whole inventory at the market» (per the protocol); with zero inventory there is nothing to close, the center is not shifted (as in the TK-729 core).
- Funding — only an estimate by the sign of the position (0.01 % per 8 h); not included in Σ.
- Technical: after the full run the write of `tk731.sqlite` failed on `INSERT` (44 placeholders for 45 columns); the number of placeholders in `tk731_an.py` was fixed, the analysis step was restarted — the computation (`res/*.npz`) was not recomputed; the numbers in `result.json` are the same.
- §8 did not change; no separate amendments to the protocol were needed, the interpretations above were built into the code and tests before the full run (commit 1808ac4b3), they were not chosen by the result.

### Reproduction of §8

Code — `tools/grid/tk731_lib.py` (core ES / AB / HY, C0 = ES(10), cycle journal), `tk731_run.py` (539 coins, 4 processes, 544 s), `tk731_an.py` (metrics, selection, bootstrap 20 000, seed 20261128), `test_tk731.py` (15 synthetic tests of §8, green before the full run); gate 0 steps — `tools/grid/tk731_steps.tsv`. srv: `/data/tk731/` — `res/*.npz`, `result.json`, `tables.md`, `an.log`, `gate0-plan.txt`; DB `/data/tk731/tk731.sqlite`: `tk731_run`, `tk731_month`, `tk731_tercile`, `tk731_stop`, `tk731_vs_c0`, `tk731_day`, `tk731_coin`.
