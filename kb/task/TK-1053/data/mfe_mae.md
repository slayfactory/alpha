# TK-1053 pre-run count: MFE / MAE of the far part under the F-structure (fzf -1, own stop 6 %, 24 h cap, no take) on the 615 base trades (descriptive, seen data, no lever P&L)

Base trades 615; complete 24 h windows with prints 614 (2025 247, 2026 367). NATR joined for 614 of them. R = 2,5 % of the lot-0 fill. Percent = of the fill (the far part's own notional).

## A. MFE / MAE of the far part (% of the fill; quantiles p5 / p25 / p50 / p75 / p90 / p95)

| year | n | stopped at 6 % n (share) | cap n | MFE quantiles | MAE quantiles | stop print above 6 % overshoot (stopped; p50 / p90 / max, pp over 6 %) | life min (p25 / p50 / p75) |
|---|---|---|---|---|---|---|---|
| 2025 | 247 | 147 (60 %) | 100 | 0.5 / 2.1 / 6.1 / 12.1 / 18.0 / 24.7 | 0.4 / 3.4 / 6.0 / 6.0 / 6.0 / 6.0 | 0.01 / 0.02 / 0.0 | 195 / 786 / 1440 |
| 2026 | 367 | 187 (51 %) | 180 | 0.6 / 3.3 / 6.8 / 13.2 / 20.1 / 24.8 | 0.5 / 3.1 / 6.0 / 6.0 / 6.0 / 6.0 | 0.01 / 0.02 / 0.1 | 282 / 1400 / 1440 |
| all | 614 | 334 (54 %) | 280 | 0.6 / 2.6 / 6.6 / 12.7 / 19.6 / 24.9 | 0.5 / 3.2 / 6.0 / 6.0 / 6.0 / 6.0 | 0.01 / 0.02 / 0.1 | 268 / 1162 / 1440 |

The tail asymmetry (В-293): MFE is capped by the path's own dump, MAE is capped only by the stop; MFE >= 15 % n vs stopped n above.

## B. Reach of the +kR take under the structure (touch before the stop and the cap), by year; strict = a print strictly through the level exists (a resting far take needs it)

| k | level % of fill | reach n | 2025 · 2026 | per year (x12/16) | strict-through n | median touch min after fill (p25 / p75) | hold-to-end minus take at the touch: sum % of far notional (n up · n down) 2025 / 2026 | further fall beyond the touch p50 / p90 | rebound from the touch p50 / p90 | ended by stop after the touch n |
|---|---|---|---|---|---|---|---|---|---|---|
| 4 | 10.0 | 216 | 74 · 142 | 162.0 | 216 | 389 (139 / 692) | -74.2 (38 · 36) / -353.7 (57 · 85) | 4.9 / 17.0 | 8.1 / 17.8 | 51 |
| 5 | 12.5 | 156 | 57 · 99 | 117.0 | 156 | 419 (159 / 748) | -65.6 (29 · 28) / -288.5 (42 · 57) | 5.5 / 18.0 | 9.4 / 21.2 | 31 |
| 6 | 15.0 | 105 | 37 · 68 | 78.8 | 105 | 550 (248 / 916) | +2.4 (20 · 17) / -217.0 (30 · 38) | 5.5 / 18.0 | 8.4 / 24.7 | 16 |
| 8 | 20.0 | 57 | 19 · 38 | 42.8 | 57 | 606 (314 / 1049) | +32.1 (9 · 10) / -212.8 (13 · 25) | 5.7 / 16.4 | 10.9 / 32.5 | 8 |

## C. The engine's own far take `fz` (NATR x 1000 below the fill): level % = N x NATR %, reach under the structure

NATR % of the fill (n 614): p5 / p25 / p50 / p75 / p90 / p95 = 0.40 / 0.44 / 0.51 / 0.64 / 0.84 / 1.07

| N (NATR) | level % of fill p10 / p50 / p90 | reach n | 2025 · 2026 | per year (x12/16) | strict-through n | median touch min |
|---|---|---|---|---|---|---|
| 8 | 3.3 / 4.1 / 6.7 | 389 | 147 · 242 | 291.8 | 389 | 120 |
| 10 | 4.1 / 5.1 / 8.4 | 341 | 131 · 210 | 255.8 | 341 | 169 |
| 12 | 4.9 / 6.1 / 10.1 | 309 | 120 · 189 | 231.8 | 309 | 264 |
| 15 | 6.2 / 7.7 / 12.6 | 261 | 102 · 159 | 195.8 | 261 | 323 |
| 20 | 8.2 / 10.2 / 16.8 | 189 | 73 · 116 | 141.8 | 189 | 420 |
| 25 | 10.3 / 12.8 / 21.0 | 134 | 49 · 85 | 100.5 | 134 | 490 |
| 30 | 12.3 / 15.3 / 25.2 | 96 | 36 · 60 | 72.0 | 96 | 608 |
| 40 | 16.5 / 20.5 / 33.6 | 42 | 17 · 25 | 31.5 | 42 | 621 |
