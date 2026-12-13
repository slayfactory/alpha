# TK-1053 robustness block (measured; reading A unless marked B = leverage row; seen only; pp a month over 16 months)

| measure | base | H1 `s10k6` | H2 `k10n30` | H3 `p10k6` | C1 `c1` | C2 `c2` | H0@10 `h0_10` | H1 B `s10k6` | H2 B `k10n30` |
|---|---|---|---|---|---|---|---|---|---|
| pp a month | +3.15 | +3.21 | +3.04 | +4.27 | +2.70 | +3.22 | +2.43 | +4.71 | +4.93 |
| перехай days (first number; H3 90 = opening window 31.07–29.10.2025, trough −7.7 pp 15.09.2025; outside it 53 d vs base 49 / 44) | 49 | 54 | 54 | 90 | 57 | 64 | 96 | 89 | 89 |
| max DD % (daily, exit day) | 8.0 | 9.4 | 7.9 | 8.4 | 8.3 | 9.5 | 7.9 | 10.2 | 10.5 |
| DD length days · recovery days | 15 · 25 | 16 · 37 | 16 · 31 | 42 · 11 | 15 · 34 | 16 · 48 | 15 · 37 | 73 · 16 | 78 · 11 |
| WR % | 54 | 47 | 47 | 53 | 46 | 47 | 45 | 48 | 47 |
| monthly Sharpe | 3.12 | 3.15 | 3.95 | 3.32 | 2.18 | 3.34 | 2.32 | 3.87 | 3.89 |
| monthly mean / std | +3.15 / 3.51 | +3.21 / 3.53 | +3.04 / 2.67 | +4.27 / 4.46 | +2.70 / 4.29 | +3.22 / 3.33 | +2.43 / 3.63 | +4.71 / 4.21 | +4.93 / 4.39 |
| months ≥ 0 of 16 | 12 | 13 | 13 | 14 | 12 | 14 | 10 | 15 | 15 |
| months beating the base | — | 9 | 9 | 10 | 6 | 9 | 6 | 12 | 11 |
| worst month | -2.1 (2025-08) | -3.1 (2026-06) | -1.7 (2026-03) | -5.4 (2025-08) | -2.6 (2025-11) | -3.7 (2026-06) | -2.3 (2025-11) | -4.1 (2025-08) | -4.1 (2025-08) |
| worst 3-month window | -2.4 (2025-08..2025-10) | +4.3 (2026-05..2026-07) | +3.9 (2026-02..2026-04) | +0.1 (2025-08..2025-10) | +1.6 (2026-02..2026-04) | +3.2 (2026-04..2026-06) | +1.3 (2026-02..2026-04) | -1.3 (2025-08..2025-10) | -1.8 (2025-08..2025-10) |
| mean a month without own best 1 / 2 / 3 months (÷ 15 / 14 / 13; the base's +2.66 / +2.26 / +1.87) | +2.67 / +2.25 / +1.87 | +2.81 / +2.42 / +2.04 | +2.74 / +2.41 / +2.14 | +3.78 / +3.23 / +2.66 | +1.99 / +1.33 / +1.01 | +2.81 / +2.48 / +2.11 | +1.86 / +1.39 / +1.07 | +4.14 / +3.67 / +3.31 | +4.40 / +3.80 / +3.39 |
| without top 5 / top 10 trades | +2.27 / +1.66 | +2.23 / +1.51 | +1.97 / +1.24 | +3.24 / +2.51 | +1.37 / +0.58 | +2.22 / +1.52 | +1.15 / +0.40 | +3.58 / +2.75 | +3.70 / +2.80 |
| without top 5 coins | +2.19 | +1.99 | +1.92 | +2.99 | +1.25 | +2.01 | +1.01 | +3.28 | +3.42 |
| top 5 coins | RIVERUSDT, 4USDT, GIGGLEUSDT, PIPPINUSDT, HEMIUSDT | BLESSUSDT, ARIAUSDT, AKEUSDT, GIGGLEUSDT, GENIUSUSDT | GRIFFAINUSDT, GENIUSUSDT, GIGGLEUSDT, CLOUSDT, ARIAUSDT | GIGGLEUSDT, ARIAUSDT, RIVERUSDT, 4USDT, USELESSUSDT | ALPINEUSDT, USELESSUSDT, PIPPINUSDT, GENIUSUSDT, CLOUSDT | BLESSUSDT, ARIAUSDT, AKEUSDT, GRIFFAINUSDT, GIGGLEUSDT | ALPINEUSDT, PIPPINUSDT, USELESSUSDT, GENIUSUSDT, CLOUSDT | GIGGLEUSDT, EVAAUSDT, ARIAUSDT, RIVERUSDT, 4USDT | EVAAUSDT, GIGGLEUSDT, 4USDT, GENIUSUSDT, GRIFFAINUSDT |
| n · stops n · $ · small minuses n · $ | 615 · 42 · -327 · 239 · -148 | 364 · 200 · -459 · 15 · -13 | 361 · 200 · -463 · 14 · -12 | 608 · 259 · -701 · 54 · -44 | 349 · 194 · -420 · 16 · -14 | 362 · 199 · -450 · 15 · -13 | 348 · 200 · -424 · 16 · -13 | 584 · 319 · -774 · 23 · -21 | 584 · 324 · -782 · 22 · -20 |

## Equal-risk side line (LEVERAGE rows, never the headline): the cell scaled to the base's daily SD and to the base's max DD (factor > 1 = leverage); pp a month

| cell | pp a month | scaled to the base's daily SD: factor · pp | scaled to the base's max DD: factor · pp |
|---|---|---|---|
| H1 `s10k6` | +3.21 | 0.93 · +2.98 | 0.85 · +2.72 |
| H2 `k10n30` | +3.04 | 0.94 · +2.85 | 1.01 · +3.08 |
| H3 `p10k6` | +4.27 | 0.78 · +3.31 | 0.96 · +4.08 |
| C1 `c1` | +2.70 | 0.90 · +2.44 | 0.97 · +2.61 |
| C2 `c2` | +3.22 | 0.94 · +3.01 | 0.84 · +2.69 |
| H0@10 `h0_10` | +2.43 | 0.92 · +2.23 | 1.01 · +2.45 |
| H1 B `s10k6` | +4.71 | 0.72 · +3.39 | 0.78 · +3.69 |
| H2 B `k10n30` | +4.93 | 0.70 · +3.42 | 0.76 · +3.73 |

## Each quarter: Δ vs base (pp of the deposit summed over the quarter's entry months; the quarters Q3-25 and Q4-26 are partial)

| quarter | H1 | H2 | H3 | C1 | C2 | H0@10 | H1 B | H2 B |
|---|---|---|---|---|---|---|---|---|
| Q3-25 (Aug-Sep) | +3.9 | +3.6 | -2.1 | +3.8 | +3.0 | +4.1 | -1.0 | -0.7 |
| Q4-25 | -0.1 | -5.3 | +3.1 | -4.9 | -1.1 | -9.5 | +0.1 | -0.8 |
| Q1-26 | -1.9 | -2.4 | +4.5 | +0.1 | +0.4 | -0.8 | +7.0 | +7.7 |
| Q2-26 | -7.5 | -5.1 | +1.9 | -8.6 | -8.7 | -8.1 | +5.2 | +7.6 |
| Q3-26 | +3.6 | +4.6 | +3.4 | +1.9 | +3.0 | +2.0 | +6.7 | +8.9 |
| Q4-26 (Oct-Nov 13) | +2.9 | +2.9 | +7.1 | +0.4 | +4.4 | +0.7 | +6.9 | +5.6 |

## Profile bars P1–P8 (reading A; thresholds fixed in the protocol: Sharpe ≥ 3.12; перехай ≤ 61; DD ≤ 12.0 (strict 10.0); worst month ≥ −4.2; months ≥ 0 ≥ 12 and beat ≥ 9; own-best-2 cut ≥ +2.26; Δ > 0 in ≥ 5 of 6 quarters; no top 5 coins ≥ +2.19 and no top 10 trades ≥ +1.66)

| cell | held | failed |
|---|---|---|
| h0_10 | 2 / 8 | P1 Sharpe >= 3.12; P2 перехай <= 61; P5 months>=0 >= 12 and beat >= 9; P6 own-best-2 cut >= 2.26; P7 quarters > 0 >= 5 of 6; P8 no top5 coins >= 2.19 and no top10 >= 1.66 |
| s10k4 | 6 / 8 | P2 перехай <= 61; P7 quarters > 0 >= 5 of 6 |
| s10k5 | 7 / 8 | P7 quarters > 0 >= 5 of 6 |
| s10k6 | 6 / 8 | P7 quarters > 0 >= 5 of 6; P8 no top5 coins >= 2.19 and no top10 >= 1.66 |
| s10k8 | 3 / 8 | P1 Sharpe >= 3.12; P5 months>=0 >= 12 and beat >= 9; P6 own-best-2 cut >= 2.26; P7 quarters > 0 >= 5 of 6; P8 no top5 coins >= 2.19 and no top10 >= 1.66 |
| k10n20 | 6 / 8 | P2 перехай <= 61; P7 quarters > 0 >= 5 of 6 |
| k10n25 | 6 / 8 | P7 quarters > 0 >= 5 of 6; P8 no top5 coins >= 2.19 and no top10 >= 1.66 |
| k10n30 | 6 / 8 | P7 quarters > 0 >= 5 of 6; P8 no top5 coins >= 2.19 and no top10 >= 1.66 |
| k10n40 | 3 / 8 | P1 Sharpe >= 3.12; P5 months>=0 >= 12 and beat >= 9; P6 own-best-2 cut >= 2.26; P7 quarters > 0 >= 5 of 6; P8 no top5 coins >= 2.19 and no top10 >= 1.66 |
| h0_20 | 0 / 8 | P1 Sharpe >= 3.12; P2 перехай <= 61; P3 DD <= 12.0; P4 worst month >= -4.2; P5 months>=0 >= 12 and beat >= 9; P6 own-best-2 cut >= 2.26; P7 quarters > 0 >= 5 of 6; P8 no top5 coins >= 2.19 and no top10 >= 1.66 |
| s20k4 | 5 / 8 | P2 перехай <= 61; P4 worst month >= -4.2; P7 quarters > 0 >= 5 of 6 |
| s20k5 | 7 / 8 | P7 quarters > 0 >= 5 of 6 |
| s20k6 | 4 / 8 | P1 Sharpe >= 3.12; P2 перехай <= 61; P3 DD <= 12.0; P4 worst month >= -4.2 |
| s20k8 | 1 / 8 | P1 Sharpe >= 3.12; P2 перехай <= 61; P3 DD <= 12.0; P4 worst month >= -4.2; P6 own-best-2 cut >= 2.26; P7 quarters > 0 >= 5 of 6; P8 no top5 coins >= 2.19 and no top10 >= 1.66 |
| k20n20 | 5 / 8 | P2 перехай <= 61; P3 DD <= 12.0; P7 quarters > 0 >= 5 of 6 |
| k20n25 | 6 / 8 | P2 перехай <= 61; P7 quarters > 0 >= 5 of 6 |
| k20n30 | 6 / 8 | P7 quarters > 0 >= 5 of 6; P8 no top5 coins >= 2.19 and no top10 >= 1.66 |
| k20n40 | 0 / 8 | P1 Sharpe >= 3.12; P2 перехай <= 61; P3 DD <= 12.0; P4 worst month >= -4.2; P5 months>=0 >= 12 and beat >= 9; P6 own-best-2 cut >= 2.26; P7 quarters > 0 >= 5 of 6; P8 no top5 coins >= 2.19 and no top10 >= 1.66 |
| h0_33 | 0 / 8 | P1 Sharpe >= 3.12; P2 перехай <= 61; P3 DD <= 12.0; P4 worst month >= -4.2; P5 months>=0 >= 12 and beat >= 9; P6 own-best-2 cut >= 2.26; P7 quarters > 0 >= 5 of 6; P8 no top5 coins >= 2.19 and no top10 >= 1.66 |
| s33k4 | 3 / 8 | P1 Sharpe >= 3.12; P2 перехай <= 61; P3 DD <= 12.0; P4 worst month >= -4.2; P7 quarters > 0 >= 5 of 6 |
| s33k5 | 5 / 8 | P1 Sharpe >= 3.12; P2 перехай <= 61; P3 DD <= 12.0 |
| s33k6 | 3 / 8 | P1 Sharpe >= 3.12; P2 перехай <= 61; P3 DD <= 12.0; P4 worst month >= -4.2; P5 months>=0 >= 12 and beat >= 9 |
| s33k8 | 0 / 8 | P1 Sharpe >= 3.12; P2 перехай <= 61; P3 DD <= 12.0; P4 worst month >= -4.2; P5 months>=0 >= 12 and beat >= 9; P6 own-best-2 cut >= 2.26; P7 quarters > 0 >= 5 of 6; P8 no top5 coins >= 2.19 and no top10 >= 1.66 |
| k33n20 | 5 / 8 | P2 перехай <= 61; P3 DD <= 12.0; P7 quarters > 0 >= 5 of 6 |
| k33n25 | 3 / 8 | P1 Sharpe >= 3.12; P2 перехай <= 61; P3 DD <= 12.0; P5 months>=0 >= 12 and beat >= 9; P7 quarters > 0 >= 5 of 6 |
| k33n30 | 5 / 8 | P2 перехай <= 61; P3 DD <= 12.0; P8 no top5 coins >= 2.19 and no top10 >= 1.66 |
| k33n40 | 0 / 8 | P1 Sharpe >= 3.12; P2 перехай <= 61; P3 DD <= 12.0; P4 worst month >= -4.2; P5 months>=0 >= 12 and beat >= 9; P6 own-best-2 cut >= 2.26; P7 quarters > 0 >= 5 of 6; P8 no top5 coins >= 2.19 and no top10 >= 1.66 |
| t10n20 | 6 / 8 | P2 перехай <= 61; P7 quarters > 0 >= 5 of 6 |
| t10n25 | 6 / 8 | P7 quarters > 0 >= 5 of 6; P8 no top5 coins >= 2.19 and no top10 >= 1.66 |
| t10n30 | 5 / 8 | P5 months>=0 >= 12 and beat >= 9; P7 quarters > 0 >= 5 of 6; P8 no top5 coins >= 2.19 and no top10 >= 1.66 |
| t10n40 | 3 / 8 | P1 Sharpe >= 3.12; P5 months>=0 >= 12 and beat >= 9; P6 own-best-2 cut >= 2.26; P7 quarters > 0 >= 5 of 6; P8 no top5 coins >= 2.19 and no top10 >= 1.66 |
| c1 | 3 / 8 | P1 Sharpe >= 3.12; P5 months>=0 >= 12 and beat >= 9; P6 own-best-2 cut >= 2.26; P7 quarters > 0 >= 5 of 6; P8 no top5 coins >= 2.19 and no top10 >= 1.66 |
| c2 | 5 / 8 | P2 перехай <= 61; P7 quarters > 0 >= 5 of 6; P8 no top5 coins >= 2.19 and no top10 >= 1.66 |
| p10k6 | 6 / 8 | P2 перехай <= 61; P4 worst month >= -4.2 |
| p10h0 | 6 / 8 | P2 перехай <= 61; P4 worst month >= -4.2 |
