# TK-1048 run report (reader read48.py; protocol PS-1387; seen data 2025-08-01 .. 2026-11-13; % of the deposit, position = deposit, no leverage; $ on $500 = pp × 5; fee Bybit VIP 3 futures maker 1.4 / taker 3.5 bps a leg through the engine, delay 4 ms; engine fills)

## Gates

- **G0 reader:** base `x_e25_cn` 615 trades, 42 stops, Σ +50.47 %, +3.15 pp a month; monthly n [30, 41, 76, 60, 40, 33, 38, 30, 38, 46, 44, 31, 36, 31, 31, 10]; A8 615 trades, Δ vs base +2.98 pp a month (TK-1036: +2.98). G0 PASS.
- **G1 no look-ahead:** the NATR30h / NATR14d / NATR5m / BIG60 / MAD / age table rebuilt with every bar from the month start on masked (`score48.py --mask`): 9968 (month, coin) rows, files byte-identical: True. G1 PASS.
- **G2 / G3 (engine):** see the R3 section (`xk48.py cmp`).
- **Age at the signal** (first 1-minute bar in the store → signal day, `score48.py` column `first`) against the stored `age` of TK-1003: equal 615, differ 0, no stored value 0; Y30 / Y60 / Y90 on the 615 base trades: 119 / 164 / 189 (pre-count 119 / 164 / 189); coins of scores not in the TK-1040 coin index: 0.
- **Rows outside the lists' reach (base L1, 615 trades):** signal month outside the 16 (untouched, kept in every cell) 0; coin not in the signal month's pool (treated as having no score: kept only by `+U` or Y) 5.

- **G5 pools and counts** (month: pool coins · valid NATR / BIG / MAD · unscored NATR · k of N20 / N40 / N60 · young coins in the pool at the month start (age < 60) · kept coins N20 / (cell 18 N20+U) · base trades by signal month · kept by cell 4 / cut · kept by cell 18 / cut):

| month | pool | valid N | valid B | valid M | unscored N | k N20 / 40 / 60 | young pool coins | kept coins N20 | kept coins N20+U | base trades | cell 4 kept / cut | cell 18 kept / cut |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025-08 | 482 | 454 | 443 | 454 | 28 | 91 / 182 / 272 | 58 | 91 | 119 | 30 | 22 / 8 | 22 / 8 |
| 2025-09 | 512 | 470 | 461 | 470 | 42 | 94 / 188 / 282 | 70 | 94 | 136 | 41 | 36 / 5 | 36 / 5 |
| 2025-10 | 534 | 486 | 473 | 486 | 48 | 97 / 194 / 292 | 80 | 97 | 145 | 76 | 60 / 16 | 60 / 16 |
| 2025-11 | 544 | 520 | 503 | 520 | 24 | 104 / 208 / 312 | 72 | 104 | 128 | 60 | 38 / 22 | 38 / 22 |
| 2025-12 | 549 | 534 | 523 | 534 | 15 | 107 / 214 / 320 | 52 | 107 | 122 | 40 | 30 / 10 | 30 / 10 |
| 2026-01 | 500 | 481 | 475 | 481 | 19 | 96 / 192 / 289 | 37 | 96 | 115 | 33 | 24 / 9 | 24 / 9 |
| 2026-02 | 505 | 490 | 486 | 490 | 15 | 98 / 196 / 294 | 30 | 98 | 113 | 38 | 26 / 12 | 26 / 12 |
| 2026-03 | 513 | 503 | 498 | 503 | 10 | 101 / 201 / 302 | 27 | 101 | 111 | 30 | 20 / 10 | 22 / 8 |
| 2026-04 | 518 | 509 | 505 | 509 | 9 | 102 / 204 / 305 | 18 | 102 | 111 | 38 | 24 / 14 | 26 / 12 |
| 2026-05 | 522 | 516 | 513 | 516 | 6 | 103 / 206 / 310 | 16 | 103 | 109 | 46 | 30 / 16 | 31 / 15 |
| 2026-06 | 529 | 521 | 518 | 521 | 8 | 104 / 208 / 313 | 15 | 104 | 112 | 44 | 25 / 19 | 25 / 19 |
| 2026-07 | 533 | 525 | 522 | 525 | 8 | 105 / 210 / 315 | 15 | 105 | 113 | 31 | 20 / 11 | 20 / 11 |
| 2026-08 | 538 | 531 | 529 | 531 | 7 | 106 / 212 / 319 | 15 | 106 | 113 | 36 | 20 / 16 | 20 / 16 |
| 2026-09 | 539 | 532 | 531 | 532 | 7 | 106 / 213 / 319 | 8 | 106 | 113 | 31 | 14 / 17 | 14 / 17 |
| 2026-10 | 539 | 536 | 533 | 536 | 3 | 107 / 214 / 322 | 7 | 107 | 110 | 31 | 10 / 21 | 10 / 21 |
| 2026-11 | 539 | 537 | 537 | 537 | 2 | 107 / 215 / 322 | 4 | 107 | 109 | 10 | 9 / 1 | 9 / 1 |

- Month-start pool = the coins trading on the 1st (survivorship note): pool coins whose first bar is after the month's 1st = 159 coin-months (kept in the pool as the engine lists them).

- **Overlap of N20 / B20 / C20 / Y60** (pooled coin-months of the score part; base trades kept by each and by both): 
B20∩N20: coin-months 1204 of 1612 / 1628; B20∩M20: coin-months 949 of 1612 / 1628; B20∩C20: coin-months 1017 of 1612 / 1609; M20∩N20: coin-months 1123 of 1628 / 1628; C20∩N20: coin-months 1090 of 1609 / 1628; C20∩M20: coin-months 839 of 1609 / 1628; N20 trades 288, ∩ Y60 44 (Y60 trades 164); B20 trades 246, ∩ Y60 20 (Y60 trades 164); M20 trades 244, ∩ Y60 44 (Y60 trades 164); C20 trades 231, ∩ Y60 12 (Y60 trades 164).

- **Unscored coin-months by score and the age at the signal of their base trades (critic v2 FIX 2; `+U` cells read with a note if the ≥ 60 d part carries ≥ 20 % of the U trades):**

| score | unscored pool coin-months | with age at the month start < 60 / ≥ 60 / no first bar | base trades on unscored coins (signal month) | of them age < 60 / ≥ 60 d | share ≥ 60 d |
|---|---|---|---|---|---|
| natr30h | 251 | 248 / 3 / 0 | 120 | 120 / 0 | 0 % |
| big60 | 346 | 343 / 3 / 0 | 144 | 144 / 0 | 0 % |
| mad | 251 | 248 / 3 / 0 | 120 | 120 / 0 | 0 % |

- **G8 zero-return share and the MAD fallback:** by month (pool coins): fallback coin-months (zero-return share ≥ 0.5, MAD5 ÷ √5) · coins with MAD = 0 · coin-months unscored for the < 3 000 grid returns case · MAD / MAD0 ratio min / median / max:

| month | pool | fallback | MAD = 0 | unscored MAD (no valid fallback or data) | MAD / MAD0 min / med / max |
|---|---|---|---|---|---|
| 2025-08 | 482 | 7 | 2 | 28 | 1.00 / 1.00 / 1.00 |
| 2025-09 | 512 | 4 | 0 | 42 | 1.00 / 1.00 / 1.00 |
| 2025-10 | 534 | 7 | 0 | 48 | 1.00 / 1.00 / 1.00 |
| 2025-11 | 544 | 6 | 1 | 24 | 0.99 / 1.00 / 1.00 |
| 2025-12 | 549 | 10 | 4 | 15 | 0.99 / 1.00 / 1.00 |
| 2026-01 | 500 | 16 | 5 | 19 | 1.00 / 1.00 / 1.00 |
| 2026-02 | 505 | 11 | 6 | 15 | 1.00 / 1.00 / 1.00 |
| 2026-03 | 513 | 18 | 6 | 10 | 1.00 / 1.00 / 1.00 |
| 2026-04 | 518 | 24 | 5 | 9 | 1.00 / 1.00 / 1.00 |
| 2026-05 | 522 | 12 | 1 | 6 | 1.00 / 1.00 / 1.00 |
| 2026-06 | 529 | 9 | 1 | 8 | 0.99 / 1.00 / 1.00 |
| 2026-07 | 533 | 2 | 1 | 8 | 1.00 / 1.00 / 1.00 |
| 2026-08 | 538 | 10 | 2 | 7 | 1.00 / 1.00 / 1.00 |
| 2026-09 | 539 | 10 | 6 | 7 | 1.00 / 1.00 / 1.00 |
| 2026-10 | 539 | 9 | 9 | 3 | 1.00 / 1.00 / 1.00 |
| 2026-11 | 539 | 13 | 13 | 2 | 1.00 / 1.00 / 1.00 |

  Fallback share of pool coin-months: 2.0 % (168 of 8396); the > 20 % note threshold is not reached.
  Frozen edge case (critic v2 FIX 1): coin-months with a zero-return share ≥ 0.5 whose 5-minute fallback has < 3 000 grid returns (unscored, kept by `+U` in cell 20): 0; base trades on them: 0.

## G7 stage 0 (descriptive): persistence of the rank, month m − 1 → m (mean over months)

| score | mean Spearman ρ | share of N20(m−1) still in N20(m) (same score) | months |
|---|---|---|---|
| natr30h | +0.71 | 0.55 | 15 |
| natr14d | +0.66 | 0.49 | 15 |
| natr5m | +0.72 | 0.56 | 15 |
| big60 | +0.80 | 0.66 | 15 |
| mad | +0.70 | 0.56 | 15 |
| V30 | +0.72 | 0.56 | 15 |
| C | +0.66 | 0.48 | 15 |

- the ρ of NATR30h, BIG60, MAD printed above is the ρ of the AGE slot of the look-null and the ρ of the T-persist twin of each cell.

## Trial counter

20 cells in this protocol; 43 cumulative on the coin-list line (TK-1040's 23 + 20). Not trials: the V30 twin, NATR14d / NATR5m twins, MAD0, nulls, the 7 look-null counterpart lists (B60 ∪ Y60, C40 / C60 ∪ Y60, N40 / N60 / B40 / B60 + U).


## Look-null (family null, selection-aware; K = 9 random persistent scores × 3 cuts; 200 draws, seed 10480): best (Δ − same-slot median Δ), pp a month

- ∪ real Y60 (cells 1-17): K = 9: p5 / p50 / p95 +0.36 / +0.69 / +1.13, max +1.49; K = 3 (C, V30, AGE slots): p5 / p50 / p95 +0.10 / +0.48 / +0.99.
- + real unscored (cells 18-20, look-null-U): K = 9: p5 / p50 / p95 +0.38 / +0.74 / +1.14, max +1.45; K = 3 (C, V30, AGE slots): p5 / p50 / p95 +0.13 / +0.54 / +1.02.
- Real counterpart (best of {N, B, C} × 3 cuts ∪ Y60): +1.09 (C20 ∪ Y60 (TK-1040 composite)) against the K = 9 p95 +1.13 → not above; K = 3 p95 +0.99 → ABOVE.
- Real counterpart (look-null-U, best of {N, B} × 3 cuts + U): +1.48 (N20 + U (H1u)) against the K = 9 p95 +1.14 → ABOVE; K = 3 p95 +1.02; M20 + U margin +1.03.

## Pre-written falsifiers and the cross-reading (protocol §12; a label at THIS definition, never a closure)

- cell 4 N20 ∪ Y60 (H1): first half (holds the month %): label 7; pooled Δ -0.46 against T-persist ρ=1 p95 -0.27 (ρ-matched p95 -0.31) → WRONG at this definition; second half (перехай lower or equal): 97 d against base 49 d → WRONG at this definition.
- cell 13 B20 ∪ Y60 (H2): first half (holds the month %): label 3; pooled Δ -0.54 against T-persist ρ=1 p95 -0.46 (ρ-matched p95 -0.36) → WRONG at this definition; second half (перехай lower or equal): 162 d against base 49 d → WRONG at this definition.
- cell 18 N20 + U (H1u): first half (holds the month %): label 7; pooled Δ -0.39 against T-persist ρ=1 p95 -0.26 (ρ-matched p95 -0.39) → WRONG at this definition; second half (перехай lower or equal): 97 d against base 49 d → WRONG at this definition.
- cell 19 B20 + U (H2u): first half (holds the month %): label 3; pooled Δ -0.47 against T-persist ρ=1 p95 -0.35 (ρ-matched p95 -0.44) → WRONG at this definition; second half (перехай lower or equal): 162 d against base 49 d → WRONG at this definition.
- cross-reading: cells 4 / 13 read 7 / 3, cell 16 (TK-1040 composite) reads 3: no cell of the plain pair or of the C row reads 4-6, so neither sentence of §12 applies; age part: cell 4 reads 7, cell 18 reads 7 (13 vs 19: 3 / 3): the age part is not read as carrying a holding list (no cell 4 / 13 reads 4-6).

## The 20 cells (Δ = cell − base of the SAME line, pp of the deposit a month; first-come set recomputed after the skip, knock-on kept; nulls = post-hoc vectors on the first-come rows, no knock-on)

| # | cell | line | kept / cut trades 25 / 26 | Δ 2025 | Δ 2026 | Δ pooled | interval pooled (90 %) | T-match pooled p5/p50/p95 | T-persist ρ=1 p95 | T-persist ρ-matched p95 | T-count p95 | T-state 25 / 26 | T-persist∪ (or +U) p50 → margin | V30 twin 25 / 26 | stops cut ÷ trades cut | candidate / works / few bars | position of Δ in T-match / T-persist ρ=1 / T-persist ρ-matched draws (percentile) | label |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | N20 | L1 | 95 / 152 · 193 / 175 | -1.57 | -1.12 | -1.26 | [-2.44, -0.07] | -2.18/-1.38/-0.54 | -0.88 | -0.61 | -0.58 | -0.88 / -0.23 | -2.73 → +1.47 | -0.90 / -1.67 | 0.90 | no / no / no | 58 / 80 / 62 | 2 costs money at this definition — seen only, found after the look |
| 2 | N40 | L1 | 116 / 131 · 251 / 117 | -1.92 | -0.86 | -1.19 | [-2.22, -0.12] | -1.70/-0.90/-0.12 | -0.56 | -0.25 | -0.20 | +0.63 / -0.35 | -2.22 → +1.03 | -1.76 / -1.12 | 0.94 | no / no / no | 26 / 58 / 29 | 2 costs money at this definition — seen only, found after the look |
| 3 | N60 | L1 | 132 / 115 · 285 / 83 | -1.75 | -0.96 | -1.21 | [-2.14, -0.23] | -1.44/-0.71/-0.04 | -0.33 | -0.06 | -0.04 | +0.43 / -0.18 | -1.77 → +0.57 | -1.32 / -1.04 | 0.89 | no / no / no | 13 / 34 / 13 | 2 costs money at this definition — seen only, found after the look |
| 4 | N20 ∪ Y60 (H1) | L1 | 186 / 61 · 222 / 146 | -0.14 | -0.60 | -0.46 | [-1.31, +0.40] | -1.82/-1.08/-0.27 | -0.27 | -0.31 | -0.21 | -0.31 / -0.33 | -1.39 → +0.93 | +0.29 / -1.20 | 0.78 | no / no / no | 89 / 88 / 91 | 7 unclear (sees ≥ 1.46 pp a month) — seen only, found after the look |
| 5 | N40 ∪ Y60 | L1 | 207 / 40 · 280 / 88 | -0.60 | -0.34 | -0.42 | [-1.10, +0.30] | -1.24/-0.63/+0.06 | -0.12 | -0.00 | +0.03 | -0.40 / -0.39 | -1.09 → +0.66 | -0.57 / -0.66 | 0.80 | no / no / no | 69 / 74 / 72 | 7 unclear (sees ≥ 1.19 pp a month) — seen only, found after the look |
| 6 | N60 ∪ Y60 | L1 | 223 / 24 · 314 / 54 | -0.43 | -0.44 | -0.44 | [-1.01, +0.17] | -0.94/-0.43/+0.10 | +0.13 | +0.08 | +0.14 | -0.08 / -0.19 | -0.73 → +0.29 | -0.13 / -0.57 | 0.56 | no / no / no | 47 / 44 / 46 | 7 unclear (sees ≥ 1.00 pp a month) — seen only, found after the look |
| 7 | Y30 | L1 | 89 / 158 · 30 / 338 | -1.37 | -2.62 | -2.23 | [-3.60, -0.87] | -3.44/-2.75/-2.21 | -1.96 | -2.18 | -2.22 | -1.50 / -2.95 | — | — | 0.94 | no / no / no | 94 / 80 / 93 | 2 costs money at this definition — seen only, found after the look |
| 8 | Y60 | L1 | 121 / 126 · 43 / 325 | +0.51 | -2.67 | -1.68 | [-2.98, -0.36] | -3.23/-2.47/-1.89 | -1.65 | -1.97 | -1.89 | -1.63 / -2.79 | — | — | 0.88 | no / no / no | 98 / 94 / 98 | 2 costs money at this definition — seen only, found after the look |
| 9 | Y90 | L1 | 129 / 118 · 60 / 308 | +0.11 | -2.72 | -1.84 | [-3.14, -0.52] | -3.08/-2.38/-1.69 | -1.42 | -1.76 | -1.63 | -1.21 / -2.29 | — | — | 0.82 | no / no / no | 90 / 81 / 93 | 2 costs money at this definition — seen only, found after the look |
| 10 | N20 ∪ Y30 | L1 | 180 / 67 · 220 / 148 | -0.65 | -0.59 | -0.61 | [-1.50, +0.29] | -1.77/-1.11/-0.41 | -0.35 | -0.45 | -0.35 | -0.32 / -0.33 | -1.87 → +1.26 | -0.03 / -1.19 | 0.75 | no / no / no | 86 / 85 / 90 | 7 unclear (sees ≥ 1.53 pp a month) — seen only, found after the look |
| 11 | N20 ∪ Y90 | L1 | 187 / 60 · 226 / 142 | -0.17 | -0.63 | -0.49 | [-1.34, +0.39] | -1.74/-1.03/-0.27 | -0.37 | -0.34 | -0.33 | -0.29 / -0.22 | -1.53 → +1.04 | +0.27 / -1.23 | 0.72 | no / no / no | 87 / 92 / 89 | 7 unclear (sees ≥ 1.47 pp a month) — seen only, found after the look |
| 12 | B20 | L1 | 68 / 179 · 178 / 190 | -2.55 | -1.65 | -1.93 | [-3.33, -0.55] | -2.50/-1.70/-0.90 | -1.02 | -0.90 | -0.92 | -0.81 / -0.02 | -2.81 → +0.88 | -0.90 / -1.67 | 0.91 | no / no / no | 33 / 44 / 32 | 2 costs money at this definition — seen only, found after the look |
| 13 | B20 ∪ Y60 (H2) | L1 | 177 / 70 · 213 / 155 | +0.66 | -1.09 | -0.54 | [-1.47, +0.38] | -1.96/-1.18/-0.45 | -0.46 | -0.36 | -0.47 | -0.82 / -0.36 | -1.38 → +0.84 | +0.29 / -1.20 | 0.72 | no / no / no | 92 / 92 / 90 | 3 mixed: Δ 2025 +0.66, 2026 -1.09 — seen only, found after the look |
| 14 | B40 ∪ Y60 | L1 | 208 / 39 · 280 / 88 | -0.43 | -0.35 | -0.37 | [-1.08, +0.35] | -1.34/-0.68/+0.08 | -0.07 | -0.04 | -0.02 | -0.35 / -0.57 | -1.04 → +0.66 | -0.57 / -0.66 | 0.69 | no / no / no | 77 / 76 / 78 | 7 unclear (sees ≥ 1.21 pp a month) — seen only, found after the look |
| 15 | calm only (complement of cell 4) | L1 | 61 / 186 · 146 / 222 | -2.84 | -2.60 | -2.67 | [-4.07, -1.26] | -2.75/-2.03/-1.22 | -1.39 | -1.42 | -1.28 | -1.30 / -1.30 | — | — | 1.11 | no / no / no | 8 / 12 / 7 | 2 costs money at this definition — seen only, found after the look |
| 16 | C20 ∪ Y60 (TK-1040 composite) | L1 | 183 / 64 · 200 / 168 | +1.10 | -0.81 | -0.22 | [-1.13, +0.76] | -1.92/-1.16/-0.41 | -0.47 | -0.41 | -0.40 | -0.61 / -0.44 | -1.31 → +1.09 | +0.29 / -1.20 | 0.88 | no / no / no | 98 / 99 / 98 | 3 mixed: Δ 2025 +1.10, 2026 -0.81 — seen only, found after the look |
| 17 | N20 ∪ Y60 on A8 | A8 | 186 / 61 · 222 / 146 | -1.26 | +0.01 | -0.39 | [-1.56, +0.76] | -2.93/-2.06/-1.02 | -0.99 | -1.09 | -0.92 | -1.77 / -0.56 | -2.81 → +2.42 | -0.78 / -0.75 | 0.71 | no / no / no | 100 / 100 / 100 | 7 unclear (sees ≥ 1.97 pp a month) — seen only, found after the look |
| 18 | N20 + U (H1u) | L1 | 186 / 61 · 227 / 141 | -0.14 | -0.49 | -0.39 | [-1.24, +0.47] | -1.75/-1.02/-0.28 | -0.26 | -0.39 | -0.23 | -0.31 / -0.34 | -1.86 → +1.48 | +0.29 / -1.09 | 0.80 | no / no / no | 91 / 91 / 95 | 7 unclear (sees ≥ 1.45 pp a month) — seen only, found after the look |
| 19 | B20 + U (H2u) | L1 | 177 / 70 · 218 / 150 | +0.66 | -0.99 | -0.47 | [-1.40, +0.47] | -1.90/-1.16/-0.43 | -0.35 | -0.44 | -0.47 | -0.82 / -0.34 | -1.37 → +0.90 | +0.29 / -1.09 | 0.73 | no / no / no | 94 / 90 / 94 | 3 mixed: Δ 2025 +0.66, 2026 -0.99 — seen only, found after the look |
| 20 | M20 + U | L1 | 171 / 76 · 198 / 170 | +0.84 | -1.43 | -0.72 | [-1.85, +0.28] | -2.11/-1.31/-0.55 | -0.52 | -0.55 | -0.58 | -0.94 / -0.11 | -1.79 → +1.07 | +0.29 / -1.09 | 0.89 | no / no / no | 88 / 90 / 90 | 3 mixed: Δ 2025 +0.84, 2026 -1.43 — seen only, found after the look |

**Rank by Δ − T-match pooled p50 (orders the work, cuts nothing):** 17 N20 ∪ Y60 on A8 +1.67 · 16 C20 ∪ Y60 (TK-1040 composite) +0.95 · 8 Y60 +0.79 · 19 B20 + U (H2u) +0.69 · 13 B20 ∪ Y60 (H2) +0.64 · 18 N20 + U (H1u) +0.63 · 4 N20 ∪ Y60 (H1) +0.62 · 20 M20 + U +0.59 · 11 N20 ∪ Y90 +0.55 · 9 Y90 +0.54

**Per-year T-match bands (p5 / p50 / p95), 2025 · 2026:** 1: -2.74/-1.25/+0.36 · -2.39/-1.45/-0.36 · 2: -2.27/-0.91/+0.65 · -1.86/-0.94/-0.06 · 3: -2.11/-0.72/+0.89 · -1.52/-0.72/+0.02 · 4: -2.46/-1.02/+0.54 · -1.97/-1.09/-0.18 · 5: -1.70/-0.53/+0.73 · -1.48/-0.63/+0.13 · 6: -1.32/-0.40/+0.57 · -1.04/-0.42/+0.23 · 7: -4.19/-2.58/-1.15 · -3.36/-2.85/-2.28 · 8: -3.72/-2.12/-0.65 · -3.33/-2.63/-2.07 · 9: -3.66/-2.10/-0.51 · -3.28/-2.51/-1.84 · 10: -2.33/-1.03/+0.56 · -1.93/-1.15/-0.25 · 11: -2.26/-0.82/+0.46 · -1.99/-1.12/-0.22 · 12: -3.15/-1.83/-0.46 · -2.55/-1.66/-0.68 · 13: -2.44/-1.11/+0.29 · -2.20/-1.20/-0.25 · 14: -1.75/-0.66/+0.50 · -1.45/-0.70/+0.13 · 15: -3.37/-1.91/-0.47 · -3.05/-2.05/-1.17 · 16: -2.54/-1.10/+0.25 · -2.05/-1.22/-0.26 · 17: -3.53/-1.91/-0.30 · -3.24/-2.03/-0.96 · 18: -2.31/-0.86/+0.42 · -1.98/-1.07/-0.14 · 19: -2.46/-1.08/+0.34 · -2.11/-1.18/-0.29 · 20: -2.72/-1.05/+0.19 · -2.33/-1.42/-0.41

**Knock-on rows (non-first-come rows that enter after a skip) and Δ without the best month / best coin / top 5 trades (pp a month):** 1: knock 0, -1.37 / -1.44 / -2.10 · 2: knock 4, -1.30 / -1.37 / -1.96 · 3: knock 2, -1.29 / -1.38 / -1.88 · 4: knock 0, -0.63 / -0.63 / -1.22 · 5: knock 3, -0.59 / -0.60 / -1.10 · 6: knock 1, -0.59 / -0.61 / -0.92 · 7: knock 3, -2.34 / -2.44 / -3.11 · 8: knock 3, -1.86 / -1.89 / -2.56 · 9: knock 3, -2.02 / -2.04 / -2.72 · 10: knock 0, -0.78 / -0.78 / -1.36 · 11: knock 0, -0.66 / -0.66 / -1.24 · 12: knock 1, -2.05 / -2.11 / -2.77 · 13: knock 4, -0.74 / -0.72 / -1.30 · 14: knock 2, -0.54 / -0.56 / -1.05 · 15: knock 2, -2.88 / -2.84 / -3.44 · 16: knock 1, -0.38 / -0.39 / -1.06 · 17: knock 0, -0.60 / -0.59 / -1.15 · 18: knock 0, -0.55 / -0.56 / -1.14 · 19: knock 4, -0.67 / -0.65 / -1.23 · 20: knock 4, -0.85 / -0.89 / -1.56

## Metric set per cell (RULEBOOK §5; first number перехай = max days to a new P&L high, exit-day axis; money = % of the deposit, $ on $500 = % × 5; base of the same line in the first two rows)

| list | перехай, days | max DD % ($) | WR % | Sharpe (daily × √365) | max stops / minuses in a row | n trades · stops · small minuses | R:R (avg win ÷ avg loss) | pp a month ($ a month) |
|---|---|---|---|---|---|---|---|---|
| base L1 | 49 | 8.0 (39.9 $) | 54 | 2.75 | 2 / 9 | 615 · 42 · 239 | 1.29 | +3.15 (+15.8 $) |
| base A8 | 56 | 10.7 (53.5 $) | 48 | 3.66 | 2 / 7 | 615 · 41 · 276 | 1.74 | +6.14 (+30.7 $) |
| 1 N20 | 78 | 4.2 (21.1 $) | 54 | 2.17 | 2 / 6 | 288 · 22 · 111 | 1.43 | +1.89 (+9.5 $) |
| 2 N40 | 96 | 4.7 (23.3 $) | 52 | 2.12 | 2 / 8 | 371 · 26 · 152 | 1.43 | +1.96 (+9.8 $) |
| 3 N60 | 96 | 4.9 (24.5 $) | 53 | 1.99 | 2 / 9 | 419 · 30 · 166 | 1.30 | +1.95 (+9.7 $) |
| 4 N20 ∪ Y60 (H1) | 97 | 5.3 (26.5 $) | 53 | 2.74 | 2 / 7 | 408 · 31 · 159 | 1.46 | +2.70 (+13.5 $) |
| 5 N40 ∪ Y60 | 129 | 6.2 (30.9 $) | 52 | 2.68 | 2 / 8 | 490 · 35 · 200 | 1.45 | +2.73 (+13.7 $) |
| 6 N60 ∪ Y60 | 119 | 6.3 (31.7 $) | 53 | 2.55 | 2 / 8 | 538 · 39 · 214 | 1.35 | +2.72 (+13.6 $) |
| 7 Y30 | 174 | 4.4 (21.9 $) | 54 | 1.69 | 1 / 5 | 122 · 10 · 46 | 1.47 | +0.93 (+4.6 $) |
| 8 Y60 | 178 | 4.0 (20.0 $) | 59 | 2.14 | 1 / 6 | 167 · 15 · 54 | 1.31 | +1.48 (+7.4 $) |
| 9 Y90 | 178 | 5.3 (26.3 $) | 57 | 1.86 | 2 / 6 | 192 · 18 · 65 | 1.25 | +1.32 (+6.6 $) |
| 10 N20 ∪ Y30 | 97 | 5.3 (26.5 $) | 54 | 2.57 | 2 / 6 | 400 · 31 · 155 | 1.43 | +2.55 (+12.7 $) |
| 11 N20 ∪ Y90 | 144 | 6.5 (32.5 $) | 54 | 2.70 | 2 / 7 | 413 · 32 · 160 | 1.44 | +2.67 (+13.3 $) |
| 12 B20 | 87 | 4.3 (21.7 $) | 54 | 1.58 | 2 / 8 | 247 · 19 · 94 | 1.27 | +1.22 (+6.1 $) |
| 13 B20 ∪ Y60 (H2) | 162 | 5.5 (27.3 $) | 55 | 2.66 | 2 / 9 | 394 · 31 · 145 | 1.35 | +2.61 (+13.1 $) |
| 14 B40 ∪ Y60 | 119 | 5.7 (28.5 $) | 54 | 2.67 | 2 / 8 | 490 · 36 · 188 | 1.34 | +2.78 (+13.9 $) |
| 15 calm only (complement of cell 4) | 100 | 5.4 (26.9 $) | 56 | 0.82 | 2 / 7 | 209 · 11 · 81 | 0.98 | +0.48 (+2.4 $) |
| 16 C20 ∪ Y60 (TK-1040 composite) | 62 | 4.6 (23.0 $) | 54 | 2.96 | 2 / 6 | 384 · 28 · 148 | 1.54 | +2.94 (+14.7 $) |
| 17 N20 ∪ Y60 on A8 | 51 | 7.8 (39.2 $) | 51 | 4.10 | 2 / 6 | 408 · 31 · 170 | 1.88 | +5.75 (+28.7 $) |
| 18 N20 + U (H1u) | 97 | 5.3 (26.5 $) | 54 | 2.81 | 2 / 7 | 413 · 31 · 160 | 1.46 | +2.77 (+13.8 $) |
| 19 B20 + U (H2u) | 162 | 5.5 (27.3 $) | 56 | 2.73 | 2 / 9 | 399 · 31 · 146 | 1.35 | +2.68 (+13.4 $) |
| 20 M20 + U | 124 | 5.7 (28.6 $) | 55 | 2.55 | 2 / 8 | 373 · 27 · 141 | 1.40 | +2.44 (+12.2 $) |

## Stop enrichment per year (stops cut % ÷ trades cut %  :  long wins cut % ÷ trades cut %; n = trades cut; > 1 = the cut part is richer in that class than the average trade)

| # | cell | 2025: stops cut ÷ trades cut | 2025: long wins cut ÷ trades cut | 2025 n cut | 2026: stops | 2026: long wins | 2026 n cut | stops cut n · $ (dropped base trades) | small minuses cut n · $ | long wins cut n · $ |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | N20 | 0.89 | 0.94 | 152 | 0.86 | 0.96 | 175 | 20 · -163 $ | 128 · -86 $ | 68 · +267 $ |
| 2 | N40 | 0.94 | 1.00 | 131 | 0.86 | 0.99 | 117 | 16 · -131 $ | 89 · -60 $ | 55 · +222 $ |
| 3 | N60 | 0.97 | 1.00 | 115 | 0.60 | 1.08 | 83 | 12 · -98 $ | 74 · -52 $ | 46 · +196 $ |
| 4 | N20 ∪ Y60 (H1) | 0.61 | 0.91 | 61 | 0.92 | 0.86 | 146 | 11 · -99 $ | 80 · -56 $ | 38 · +133 $ |
| 5 | N40 ∪ Y60 | 0.62 | 1.10 | 40 | 0.95 | 0.84 | 88 | 7 · -67 $ | 41 · -30 $ | 25 · +88 $ |
| 6 | N60 ∪ Y60 | 0.51 | 1.16 | 24 | 0.62 | 0.88 | 54 | 3 · -34 $ | 26 · -22 $ | 16 · +62 $ |
| 7 | Y30 | 0.94 | 1.01 | 158 | 0.99 | 0.93 | 338 | 32 · -255 $ | 194 · -119 $ | 100 · +431 $ |
| 8 | Y60 | 0.88 | 0.85 | 126 | 0.93 | 0.94 | 325 | 27 · -223 $ | 186 · -114 $ | 85 · +357 $ |
| 9 | Y90 | 0.84 | 0.91 | 118 | 0.87 | 0.92 | 308 | 24 · -204 $ | 175 · -106 $ | 81 · +346 $ |
| 10 | N20 ∪ Y30 | 0.55 | 0.95 | 67 | 0.90 | 0.85 | 148 | 11 · -99 $ | 84 · -58 $ | 40 · +146 $ |
| 11 | N20 ∪ Y90 | 0.62 | 0.93 | 60 | 0.82 | 0.85 | 142 | 10 · -92 $ | 79 · -55 $ | 37 · +129 $ |
| 12 | B20 | 1.03 | 0.96 | 179 | 0.70 | 0.94 | 190 | 23 · -183 $ | 146 · -100 $ | 77 · +345 $ |
| 13 | B20 ∪ Y60 (H2) | 0.88 | 0.74 | 70 | 0.65 | 0.81 | 155 | 11 · -98 $ | 96 · -68 $ | 37 · +149 $ |
| 14 | B40 ∪ Y60 | 0.63 | 0.92 | 39 | 0.76 | 0.84 | 88 | 6 · -61 $ | 52 · -39 $ | 23 · +91 $ |
| 15 | calm only (complement of cell 4) | 1.13 | 1.03 | 186 | 1.05 | 1.09 | 222 | 31 · -228 $ | 159 · -92 $ | 94 · +445 $ |
| 16 | C20 ∪ Y60 (TK-1040 composite) | 1.16 | 0.75 | 64 | 0.80 | 0.81 | 168 | 14 · -125 $ | 91 · -64 $ | 38 · +137 $ |
| 17 | N20 ∪ Y60 on A8 | 0.43 | 0.99 | 61 | 0.92 | 0.87 | 146 | 10 · -92 $ | 106 · -184 $ | 89 · +306 $ |
| 18 | N20 + U (H1u) | 0.61 | 0.91 | 61 | 0.95 | 0.86 | 141 | 11 · -99 $ | 79 · -55 $ | 37 · +129 $ |
| 19 | B20 + U (H2u) | 0.88 | 0.74 | 70 | 0.67 | 0.81 | 150 | 11 · -98 $ | 95 · -68 $ | 36 · +145 $ |
| 20 | M20 + U | 1.14 | 0.79 | 76 | 0.79 | 0.90 | 170 | 15 · -131 $ | 99 · -67 $ | 44 · +193 $ |

**Info column (never a reason to drop; В-282):** Holm over the 4 scores of the pooled Δ against the draws of the ρ-matched T-persist (one-sided empirical p = (1 + draws ≥ Δ) / (draws + 1)): N (cell 4) p 0.09 → Holm 0.27 · B (cell 13) p 0.10 → Holm 0.27 · MAD (cell 20) p 0.10 → Holm 0.27 · age (cell 8) p 0.02 → Holm 0.07; deflated Sharpe on the daily P&L of each headline against the expected best of 43 trials (daily Sharpe variance over the 20 cells 1.20e-03, E[max] 0.077): 4 DSR 0.93 · 13 DSR 0.91 · 18 DSR 0.94 · 19 DSR 0.92 (skew / kurtosis term not applied: the daily series is mostly zeros; indicative only).

## Monthly tables (В-299; entry month; Δ vs the base of the line; list size and trades cut by SIGNAL month in the last column)

**base L1 (`x_e25_cn`)**

| month | base P&L % | cell P&L % | Δ vs base | WR % | n | stops n | small minuses n | max DD in month % |
|---|---|---|---|---|---|---|---|---|
| 2025-08 | -2.1 | -2.1 | +0.00 | 43 | 30 | 5 | 12 | 2.4 |
| 2025-09 | -0.2 | -0.2 | +0.00 | 46 | 41 | 4 | 18 | 3.1 |
| 2025-10 | -0.0 | -0.0 | +0.00 | 50 | 76 | 7 | 31 | 6.1 |
| 2025-11 | +10.5 | +10.5 | +0.00 | 62 | 60 | 2 | 21 | 2.8 |
| 2025-12 | +7.2 | +7.2 | +0.00 | 52 | 40 | 2 | 17 | 1.5 |
| 2026-01 | +5.2 | +5.2 | +0.00 | 55 | 33 | 4 | 11 | 2.6 |
| 2026-02 | +4.3 | +4.3 | +0.00 | 63 | 38 | 1 | 13 | 3.4 |
| 2026-03 | +1.4 | +1.4 | +0.00 | 43 | 30 | 2 | 15 | 2.9 |
| 2026-04 | +3.6 | +3.6 | +0.00 | 58 | 38 | 3 | 13 | 3.7 |
| 2026-05 | +8.5 | +8.5 | +0.00 | 59 | 46 | 2 | 17 | 1.4 |
| 2026-06 | -0.1 | -0.1 | +0.00 | 50 | 44 | 4 | 18 | 4.2 |
| 2026-07 | +1.9 | +1.9 | +0.00 | 58 | 31 | 2 | 11 | 2.7 |
| 2026-08 | +1.9 | +1.9 | +0.00 | 53 | 36 | 2 | 15 | 1.7 |
| 2026-09 | +5.3 | +5.3 | +0.00 | 65 | 31 | 1 | 10 | 1.6 |
| 2026-10 | +0.0 | +0.0 | +0.00 | 55 | 31 | 1 | 13 | 1.5 |
| 2026-11 | +3.3 | +3.3 | +0.00 | 60 | 10 | 0 | 4 | 0.4 |

**base A8 (`a8_l1`)**

| month | base P&L % | cell P&L % | Δ vs base | WR % | n | stops n | small minuses n | max DD in month % |
|---|---|---|---|---|---|---|---|---|
| 2025-08 | +1.4 | +1.4 | +0.00 | 53 | 30 | 5 | 9 | 2.2 |
| 2025-09 | +0.8 | +0.8 | +0.00 | 46 | 41 | 4 | 18 | 5.5 |
| 2025-10 | +4.4 | +4.4 | +0.00 | 47 | 76 | 6 | 34 | 5.6 |
| 2025-11 | +17.7 | +17.7 | +0.00 | 52 | 60 | 2 | 27 | 3.0 |
| 2025-12 | +8.7 | +8.7 | +0.00 | 55 | 40 | 2 | 16 | 2.1 |
| 2026-01 | +14.4 | +14.4 | +0.00 | 48 | 33 | 4 | 13 | 2.6 |
| 2026-02 | +2.6 | +2.6 | +0.00 | 45 | 38 | 1 | 20 | 5.6 |
| 2026-03 | +6.3 | +6.3 | +0.00 | 43 | 30 | 2 | 15 | 4.1 |
| 2026-04 | +5.1 | +5.1 | +0.00 | 47 | 38 | 3 | 17 | 5.1 |
| 2026-05 | +17.7 | +17.7 | +0.00 | 54 | 46 | 2 | 19 | 1.3 |
| 2026-06 | +1.7 | +1.7 | +0.00 | 45 | 44 | 4 | 20 | 6.1 |
| 2026-07 | +6.8 | +6.8 | +0.00 | 48 | 31 | 2 | 14 | 3.0 |
| 2026-08 | +4.7 | +4.7 | +0.00 | 44 | 36 | 2 | 18 | 2.6 |
| 2026-09 | +3.6 | +3.6 | +0.00 | 55 | 31 | 1 | 13 | 2.4 |
| 2026-10 | -1.5 | -1.5 | +0.00 | 35 | 31 | 1 | 19 | 2.7 |
| 2026-11 | +3.8 | +3.8 | +0.00 | 60 | 10 | 0 | 4 | 0.9 |

**Stops n · $ and small minuses n · $ by entry month ($ on $500 = % × 5; base L1, then the cells shown below)**

| month | base L1 stops n·$ / minuses n·$ | 4 stops n·$ / minuses n·$ | 13 stops n·$ / minuses n·$ | 15 stops n·$ / minuses n·$ | 16 stops n·$ / minuses n·$ | 18 stops n·$ / minuses n·$ | 19 stops n·$ / minuses n·$ | 20 stops n·$ / minuses n·$ |
|---|---|---|---|---|---|---|---|---|
| 2025-08 | 5·-32 / 12·-6 | 5·-32 / 8·-4 | 4·-26 / 8·-4 | 0·+0 / 4·-2 | 4·-26 / 6·-3 | 5·-32 / 8·-4 | 4·-26 / 8·-4 | 3·-19 / 7·-4 |
| 2025-09 | 4·-32 / 18·-12 | 3·-19 / 16·-11 | 3·-19 / 13·-8 | 1·-13 / 2·-2 | 3·-19 / 17·-11 | 3·-19 / 16·-11 | 3·-19 / 13·-8 | 3·-19 / 15·-10 |
| 2025-10 | 7·-51 / 31·-21 | 5·-32 / 27·-18 | 5·-32 / 26·-18 | 2·-19 / 5·-4 | 5·-32 / 27·-18 | 5·-32 / 27·-18 | 5·-32 / 26·-18 | 5·-32 / 23·-15 |
| 2025-11 | 2·-20 / 21·-14 | 2·-20 / 12·-8 | 2·-20 / 12·-8 | 0·+0 / 9·-7 | 1·-7 / 13·-7 | 2·-20 / 12·-8 | 2·-20 / 12·-8 | 1·-7 / 11·-8 |
| 2025-12 | 2·-13 / 17·-9 | 2·-13 / 10·-6 | 1·-7 / 9·-5 | 0·+0 / 7·-3 | 1·-6 / 9·-4 | 2·-13 / 10·-6 | 1·-7 / 9·-5 | 1·-7 / 11·-6 |
| 2026-01 | 4·-26 / 11·-5 | 3·-20 / 8·-3 | 3·-20 / 7·-2 | 1·-6 / 3·-2 | 4·-26 / 9·-4 | 3·-20 / 8·-3 | 3·-20 / 7·-2 | 3·-20 / 8·-3 |
| 2026-02 | 1·-15 / 13·-9 | 0·+0 / 8·-6 | 0·+0 / 8·-6 | 1·-15 / 5·-4 | 0·+0 / 7·-5 | 0·+0 / 8·-6 | 0·+0 / 8·-6 | 0·+0 / 9·-6 |
| 2026-03 | 2·-13 / 15·-6 | 2·-13 / 9·-3 | 2·-13 / 9·-3 | 0·+0 / 6·-3 | 1·-6 / 7·-3 | 2·-13 / 9·-3 | 2·-13 / 9·-3 | 2·-13 / 8·-2 |
| 2026-04 | 3·-27 / 13·-9 | 1·-6 / 10·-7 | 1·-6 / 8·-5 | 2·-20 / 3·-2 | 1·-6 / 9·-6 | 1·-6 / 11·-7 | 1·-6 / 9·-6 | 1·-6 / 7·-4 |
| 2026-05 | 2·-13 / 17·-8 | 2·-13 / 10·-4 | 2·-13 / 11·-5 | 0·+0 / 7·-4 | 2·-13 / 10·-4 | 2·-13 / 10·-4 | 2·-13 / 11·-5 | 2·-13 / 10·-4 |
| 2026-06 | 4·-40 / 18·-11 | 3·-34 / 9·-5 | 4·-40 / 6·-3 | 1·-6 / 9·-6 | 3·-34 / 8·-5 | 3·-34 / 9·-5 | 4·-40 / 6·-3 | 3·-34 / 6·-4 |
| 2026-07 | 2·-20 / 11·-7 | 2·-20 / 10·-6 | 2·-20 / 10·-6 | 0·+0 / 1·-2 | 1·-13 / 8·-4 | 2·-20 / 10·-6 | 2·-20 / 10·-6 | 2·-20 / 8·-5 |
| 2026-08 | 2·-12 / 15·-9 | 0·+0 / 11·-7 | 0·+0 / 11·-5 | 2·-12 / 4·-3 | 1·-6 / 8·-4 | 0·+0 / 11·-7 | 0·+0 / 11·-5 | 0·+0 / 9·-4 |
| 2026-09 | 1·-7 / 10·-6 | 1·-7 / 4·-2 | 1·-7 / 2·-1 | 0·+0 / 6·-4 | 1·-7 / 4·-3 | 1·-7 / 4·-2 | 1·-7 / 2·-1 | 1·-7 / 3·-2 |
| 2026-10 | 1·-7 / 13·-11 | 0·+0 / 3·-1 | 1·-7 / 2·-0 | 1·-7 / 10·-11 | 0·+0 / 2·-0 | 0·+0 / 3·-1 | 1·-7 / 2·-0 | 0·+0 / 2·-0 |
| 2026-11 | 0·+0 / 4·-3 | 0·+0 / 4·-3 | 0·+0 / 3·-2 | 0·+0 / 0·+0 | 0·+0 / 4·-3 | 0·+0 / 4·-3 | 0·+0 / 3·-2 | 0·+0 / 4·-3 |

**4 N20 ∪ Y60 (H1) (line L1) — 7 unclear (sees ≥ 1.46 pp a month) — seen only, found after the look**

| month | base P&L % | cell P&L % | Δ vs base | WR % | n | stops n | small minuses n | max DD in month % | list / cut |
|---|---|---|---|---|---|---|---|---|---|
| 2025-08 | -2.1 | -3.3 | -1.12 | 41 | 22 | 5 | 8 | 3.3 | kept coins 91 of 482 · cut 8 of 30 |
| 2025-09 | -0.2 | +2.5 | +2.71 | 47 | 36 | 3 | 16 | 3.1 | kept coins 94 of 512 · cut 5 of 41 |
| 2025-10 | -0.0 | +1.2 | +1.22 | 47 | 60 | 5 | 27 | 2.9 | kept coins 97 of 534 · cut 16 of 76 |
| 2025-11 | +10.5 | +8.7 | -1.77 | 63 | 38 | 2 | 12 | 2.8 | kept coins 104 of 544 · cut 22 of 60 |
| 2025-12 | +7.2 | +5.4 | -1.75 | 60 | 30 | 2 | 10 | 1.3 | kept coins 107 of 549 · cut 10 of 40 |
| 2026-01 | +5.2 | +5.8 | +0.62 | 54 | 24 | 3 | 8 | 1.6 | kept coins 96 of 500 · cut 9 of 33 |
| 2026-02 | +4.3 | +6.0 | +1.70 | 69 | 26 | 0 | 8 | 0.6 | kept coins 98 of 505 · cut 12 of 38 |
| 2026-03 | +1.4 | +0.4 | -0.99 | 45 | 20 | 2 | 9 | 2.4 | kept coins 101 of 513 · cut 10 of 30 |
| 2026-04 | +3.6 | +3.3 | -0.31 | 54 | 24 | 1 | 10 | 1.7 | kept coins 102 of 518 · cut 14 of 38 |
| 2026-05 | +8.5 | +6.7 | -1.77 | 60 | 30 | 2 | 10 | 1.5 | kept coins 103 of 522 · cut 16 of 46 |
| 2026-06 | -0.1 | -2.5 | -2.41 | 52 | 25 | 3 | 9 | 4.8 | kept coins 104 of 529 · cut 19 of 44 |
| 2026-07 | +1.9 | -0.2 | -2.06 | 40 | 20 | 2 | 10 | 2.7 | kept coins 105 of 533 · cut 11 of 31 |
| 2026-08 | +1.9 | +3.2 | +1.31 | 45 | 20 | 0 | 11 | 0.7 | kept coins 106 of 538 · cut 16 of 36 |
| 2026-09 | +5.3 | +1.1 | -4.21 | 64 | 14 | 1 | 4 | 1.4 | kept coins 106 of 539 · cut 17 of 31 |
| 2026-10 | +0.0 | +1.8 | +1.72 | 70 | 10 | 0 | 3 | 0.1 | kept coins 107 of 539 · cut 21 of 31 |
| 2026-11 | +3.3 | +3.1 | -0.21 | 56 | 9 | 0 | 4 | 0.4 | kept coins 107 of 539 · cut 1 of 10 |

**13 B20 ∪ Y60 (H2) (line L1) — 3 mixed: Δ 2025 +0.66, 2026 -1.09 — seen only, found after the look**

| month | base P&L % | cell P&L % | Δ vs base | WR % | n | stops n | small minuses n | max DD in month % | list / cut |
|---|---|---|---|---|---|---|---|---|---|
| 2025-08 | -2.1 | -1.7 | +0.47 | 45 | 22 | 4 | 8 | 2.8 | kept coins 89 of 482 · cut 8 of 30 |
| 2025-09 | -0.2 | +3.0 | +3.23 | 53 | 34 | 3 | 13 | 3.1 | kept coins 92 of 512 · cut 7 of 41 |
| 2025-10 | -0.0 | +1.3 | +1.29 | 48 | 60 | 5 | 26 | 3.2 | kept coins 95 of 534 · cut 19 of 76 |
| 2025-11 | +10.5 | +9.3 | -1.16 | 63 | 38 | 2 | 12 | 2.7 | kept coins 101 of 544 · cut 22 of 60 |
| 2025-12 | +7.2 | +6.7 | -0.51 | 63 | 27 | 1 | 9 | 1.3 | kept coins 105 of 549 · cut 14 of 40 |
| 2026-01 | +5.2 | +4.6 | -0.66 | 55 | 22 | 3 | 7 | 1.4 | kept coins 95 of 500 · cut 11 of 33 |
| 2026-02 | +4.3 | +6.2 | +1.90 | 71 | 28 | 0 | 8 | 0.4 | kept coins 97 of 505 · cut 10 of 38 |
| 2026-03 | +1.4 | +0.4 | -0.99 | 45 | 20 | 2 | 9 | 2.4 | kept coins 100 of 513 · cut 10 of 30 |
| 2026-04 | +3.6 | +3.1 | -0.46 | 53 | 19 | 1 | 8 | 2.0 | kept coins 101 of 518 · cut 19 of 38 |
| 2026-05 | +8.5 | +6.0 | -2.48 | 57 | 30 | 2 | 11 | 1.4 | kept coins 103 of 522 · cut 16 of 46 |
| 2026-06 | -0.1 | -3.0 | -2.83 | 55 | 22 | 4 | 6 | 5.2 | kept coins 104 of 529 · cut 22 of 44 |
| 2026-07 | +1.9 | +0.2 | -1.66 | 43 | 21 | 2 | 10 | 2.7 | kept coins 104 of 533 · cut 10 of 31 |
| 2026-08 | +1.9 | -0.1 | -2.04 | 39 | 18 | 0 | 11 | 0.8 | kept coins 106 of 538 · cut 18 of 36 |
| 2026-09 | +5.3 | +1.8 | -3.49 | 77 | 13 | 1 | 2 | 1.3 | kept coins 106 of 539 · cut 18 of 31 |
| 2026-10 | +0.0 | +0.9 | +0.82 | 75 | 12 | 1 | 2 | 1.3 | kept coins 107 of 539 · cut 19 of 31 |
| 2026-11 | +3.3 | +3.2 | -0.11 | 62 | 8 | 0 | 3 | 0.3 | kept coins 107 of 539 · cut 2 of 10 |

**15 calm only (complement of cell 4) (line L1) — 2 costs money at this definition — seen only, found after the look**

| month | base P&L % | cell P&L % | Δ vs base | WR % | n | stops n | small minuses n | max DD in month % | list / cut |
|---|---|---|---|---|---|---|---|---|---|
| 2025-08 | -2.1 | +1.1 | +3.26 | 50 | 8 | 0 | 4 | 0.2 | kept coins 0 of 482 · cut 22 of 30 |
| 2025-09 | -0.2 | -2.7 | -2.49 | 40 | 5 | 1 | 2 | 2.8 | kept coins 0 of 512 · cut 36 of 41 |
| 2025-10 | -0.0 | -0.9 | -0.87 | 61 | 18 | 2 | 5 | 3.4 | kept coins 0 of 534 · cut 60 of 76 |
| 2025-11 | +10.5 | +1.8 | -8.69 | 59 | 22 | 0 | 9 | 0.8 | kept coins 0 of 544 · cut 38 of 60 |
| 2025-12 | +7.2 | +1.8 | -5.41 | 30 | 10 | 0 | 7 | 0.3 | kept coins 0 of 549 · cut 30 of 40 |
| 2026-01 | +5.2 | -0.6 | -5.84 | 56 | 9 | 1 | 3 | 1.5 | kept coins 0 of 500 · cut 24 of 33 |
| 2026-02 | +4.3 | -1.7 | -5.98 | 50 | 12 | 1 | 5 | 3.1 | kept coins 0 of 505 · cut 26 of 38 |
| 2026-03 | +1.4 | +1.0 | -0.37 | 40 | 10 | 0 | 6 | 0.6 | kept coins 0 of 513 · cut 20 of 30 |
| 2026-04 | +3.6 | +0.3 | -3.27 | 64 | 14 | 2 | 3 | 3.7 | kept coins 0 of 518 · cut 24 of 38 |
| 2026-05 | +8.5 | +1.8 | -6.71 | 56 | 16 | 0 | 7 | 0.3 | kept coins 0 of 522 · cut 30 of 46 |
| 2026-06 | -0.1 | +2.4 | +2.53 | 47 | 19 | 1 | 9 | 1.3 | kept coins 0 of 529 · cut 25 of 44 |
| 2026-07 | +1.9 | +2.1 | +0.19 | 91 | 11 | 0 | 1 | 0.3 | kept coins 0 of 533 · cut 20 of 31 |
| 2026-08 | +1.9 | -1.3 | -3.21 | 62 | 16 | 2 | 4 | 2.5 | kept coins 0 of 538 · cut 20 of 36 |
| 2026-09 | +5.3 | +4.2 | -1.09 | 65 | 17 | 0 | 6 | 0.3 | kept coins 0 of 539 · cut 14 of 31 |
| 2026-10 | +0.0 | -1.7 | -1.76 | 48 | 21 | 1 | 10 | 1.7 | kept coins 0 of 539 · cut 10 of 31 |
| 2026-11 | +3.3 | +0.2 | -3.09 | 100 | 1 | 0 | 0 | 0.0 | kept coins 0 of 539 · cut 9 of 10 |

**16 C20 ∪ Y60 (TK-1040 composite) (line L1) — 3 mixed: Δ 2025 +1.10, 2026 -0.81 — seen only, found after the look**

| month | base P&L % | cell P&L % | Δ vs base | WR % | n | stops n | small minuses n | max DD in month % | list / cut |
|---|---|---|---|---|---|---|---|---|---|
| 2025-08 | -2.1 | -1.4 | +0.72 | 52 | 21 | 4 | 6 | 1.6 | kept coins 88 of 482 · cut 10 of 30 |
| 2025-09 | -0.2 | +2.4 | +2.63 | 47 | 38 | 3 | 17 | 3.1 | kept coins 92 of 512 · cut 3 of 41 |
| 2025-10 | -0.0 | +1.3 | +1.30 | 47 | 60 | 5 | 27 | 3.1 | kept coins 95 of 534 · cut 16 of 76 |
| 2025-11 | +10.5 | +11.2 | +0.75 | 62 | 37 | 1 | 13 | 1.4 | kept coins 101 of 544 · cut 23 of 60 |
| 2025-12 | +7.2 | +7.3 | +0.10 | 64 | 28 | 1 | 9 | 1.3 | kept coins 104 of 549 · cut 12 of 40 |
| 2026-01 | +5.2 | +3.8 | -1.39 | 48 | 25 | 4 | 9 | 2.6 | kept coins 95 of 500 · cut 8 of 33 |
| 2026-02 | +4.3 | +6.2 | +1.91 | 72 | 25 | 0 | 7 | 0.6 | kept coins 97 of 505 · cut 13 of 38 |
| 2026-03 | +1.4 | +1.7 | +0.36 | 43 | 14 | 1 | 7 | 1.5 | kept coins 100 of 513 · cut 16 of 30 |
| 2026-04 | +3.6 | +3.5 | -0.09 | 57 | 23 | 1 | 9 | 1.7 | kept coins 101 of 518 · cut 15 of 38 |
| 2026-05 | +8.5 | +6.7 | -1.80 | 61 | 31 | 2 | 10 | 1.4 | kept coins 103 of 522 · cut 15 of 46 |
| 2026-06 | -0.1 | -3.5 | -3.39 | 45 | 20 | 3 | 8 | 4.8 | kept coins 104 of 529 · cut 24 of 44 |
| 2026-07 | +1.9 | +1.3 | -0.60 | 40 | 15 | 1 | 8 | 2.7 | kept coins 105 of 533 · cut 16 of 31 |
| 2026-08 | +1.9 | +2.5 | +0.60 | 47 | 17 | 1 | 8 | 1.4 | kept coins 106 of 538 · cut 19 of 36 |
| 2026-09 | +5.3 | +0.6 | -4.66 | 62 | 13 | 1 | 4 | 1.7 | kept coins 106 of 539 · cut 18 of 31 |
| 2026-10 | +0.0 | +2.0 | +1.97 | 80 | 10 | 0 | 2 | 0.0 | kept coins 106 of 539 · cut 21 of 31 |
| 2026-11 | +3.3 | +1.4 | -1.86 | 43 | 7 | 0 | 4 | 0.4 | kept coins 106 of 539 · cut 3 of 10 |

**18 N20 + U (H1u) (line L1) — 7 unclear (sees ≥ 1.45 pp a month) — seen only, found after the look**

| month | base P&L % | cell P&L % | Δ vs base | WR % | n | stops n | small minuses n | max DD in month % | list / cut |
|---|---|---|---|---|---|---|---|---|---|
| 2025-08 | -2.1 | -3.3 | -1.12 | 41 | 22 | 5 | 8 | 3.3 | kept coins 119 of 482 · cut 8 of 30 |
| 2025-09 | -0.2 | +2.5 | +2.71 | 47 | 36 | 3 | 16 | 3.1 | kept coins 136 of 512 · cut 5 of 41 |
| 2025-10 | -0.0 | +1.2 | +1.22 | 47 | 60 | 5 | 27 | 2.9 | kept coins 145 of 534 · cut 16 of 76 |
| 2025-11 | +10.5 | +8.7 | -1.77 | 63 | 38 | 2 | 12 | 2.8 | kept coins 128 of 544 · cut 22 of 60 |
| 2025-12 | +7.2 | +5.4 | -1.75 | 60 | 30 | 2 | 10 | 1.3 | kept coins 122 of 549 · cut 10 of 40 |
| 2026-01 | +5.2 | +5.8 | +0.62 | 54 | 24 | 3 | 8 | 1.6 | kept coins 115 of 500 · cut 9 of 33 |
| 2026-02 | +4.3 | +6.0 | +1.70 | 69 | 26 | 0 | 8 | 0.6 | kept coins 113 of 505 · cut 12 of 38 |
| 2026-03 | +1.4 | +1.5 | +0.10 | 50 | 22 | 2 | 9 | 2.4 | kept coins 111 of 513 · cut 8 of 30 |
| 2026-04 | +3.6 | +3.3 | -0.29 | 54 | 26 | 1 | 11 | 1.8 | kept coins 111 of 518 · cut 12 of 38 |
| 2026-05 | +8.5 | +6.8 | -1.71 | 61 | 31 | 2 | 10 | 1.5 | kept coins 109 of 522 · cut 15 of 46 |
| 2026-06 | -0.1 | -2.5 | -2.41 | 52 | 25 | 3 | 9 | 4.8 | kept coins 112 of 529 · cut 19 of 44 |
| 2026-07 | +1.9 | -0.2 | -2.06 | 40 | 20 | 2 | 10 | 2.7 | kept coins 113 of 533 · cut 11 of 31 |
| 2026-08 | +1.9 | +3.2 | +1.31 | 45 | 20 | 0 | 11 | 0.7 | kept coins 113 of 538 · cut 16 of 36 |
| 2026-09 | +5.3 | +1.1 | -4.21 | 64 | 14 | 1 | 4 | 1.4 | kept coins 113 of 539 · cut 17 of 31 |
| 2026-10 | +0.0 | +1.8 | +1.72 | 70 | 10 | 0 | 3 | 0.1 | kept coins 110 of 539 · cut 21 of 31 |
| 2026-11 | +3.3 | +3.1 | -0.21 | 56 | 9 | 0 | 4 | 0.4 | kept coins 109 of 539 · cut 1 of 10 |

**19 B20 + U (H2u) (line L1) — 3 mixed: Δ 2025 +0.66, 2026 -0.99 — seen only, found after the look**

| month | base P&L % | cell P&L % | Δ vs base | WR % | n | stops n | small minuses n | max DD in month % | list / cut |
|---|---|---|---|---|---|---|---|---|---|
| 2025-08 | -2.1 | -1.7 | +0.47 | 45 | 22 | 4 | 8 | 2.8 | kept coins 128 of 482 · cut 8 of 30 |
| 2025-09 | -0.2 | +3.0 | +3.23 | 53 | 34 | 3 | 13 | 3.1 | kept coins 143 of 512 · cut 7 of 41 |
| 2025-10 | -0.0 | +1.3 | +1.29 | 48 | 60 | 5 | 26 | 3.2 | kept coins 156 of 534 · cut 19 of 76 |
| 2025-11 | +10.5 | +9.3 | -1.16 | 63 | 38 | 2 | 12 | 2.7 | kept coins 142 of 544 · cut 22 of 60 |
| 2025-12 | +7.2 | +6.7 | -0.51 | 63 | 27 | 1 | 9 | 1.3 | kept coins 131 of 549 · cut 14 of 40 |
| 2026-01 | +5.2 | +4.6 | -0.66 | 55 | 22 | 3 | 7 | 1.4 | kept coins 120 of 500 · cut 11 of 33 |
| 2026-02 | +4.3 | +6.2 | +1.90 | 71 | 28 | 0 | 8 | 0.4 | kept coins 116 of 505 · cut 10 of 38 |
| 2026-03 | +1.4 | +1.5 | +0.10 | 50 | 22 | 2 | 9 | 2.4 | kept coins 115 of 513 · cut 8 of 30 |
| 2026-04 | +3.6 | +3.1 | -0.45 | 52 | 21 | 1 | 9 | 2.1 | kept coins 114 of 518 · cut 17 of 38 |
| 2026-05 | +8.5 | +6.1 | -2.42 | 58 | 31 | 2 | 11 | 1.4 | kept coins 112 of 522 · cut 15 of 46 |
| 2026-06 | -0.1 | -3.0 | -2.83 | 55 | 22 | 4 | 6 | 5.2 | kept coins 115 of 529 · cut 22 of 44 |
| 2026-07 | +1.9 | +0.2 | -1.66 | 43 | 21 | 2 | 10 | 2.7 | kept coins 115 of 533 · cut 10 of 31 |
| 2026-08 | +1.9 | -0.1 | -2.04 | 39 | 18 | 0 | 11 | 0.8 | kept coins 115 of 538 · cut 18 of 36 |
| 2026-09 | +5.3 | +1.8 | -3.49 | 77 | 13 | 1 | 2 | 1.3 | kept coins 114 of 539 · cut 18 of 31 |
| 2026-10 | +0.0 | +0.9 | +0.82 | 75 | 12 | 1 | 2 | 1.3 | kept coins 113 of 539 · cut 19 of 31 |
| 2026-11 | +3.3 | +3.2 | -0.11 | 62 | 8 | 0 | 3 | 0.3 | kept coins 109 of 539 · cut 2 of 10 |

**20 M20 + U (line L1) — 3 mixed: Δ 2025 +0.84, 2026 -1.43 — seen only, found after the look**

| month | base P&L % | cell P&L % | Δ vs base | WR % | n | stops n | small minuses n | max DD in month % | list / cut |
|---|---|---|---|---|---|---|---|---|---|
| 2025-08 | -2.1 | -0.2 | +1.91 | 52 | 21 | 3 | 7 | 2.7 | kept coins 119 of 482 · cut 10 of 30 |
| 2025-09 | -0.2 | +1.9 | +2.11 | 45 | 33 | 3 | 15 | 3.6 | kept coins 136 of 512 · cut 8 of 41 |
| 2025-10 | -0.0 | +2.0 | +2.00 | 52 | 58 | 5 | 23 | 2.9 | kept coins 145 of 534 · cut 20 of 76 |
| 2025-11 | +10.5 | +9.1 | -1.36 | 64 | 33 | 1 | 11 | 1.6 | kept coins 128 of 544 · cut 27 of 60 |
| 2025-12 | +7.2 | +6.7 | -0.44 | 60 | 30 | 1 | 11 | 1.3 | kept coins 122 of 549 · cut 11 of 40 |
| 2026-01 | +5.2 | +3.3 | -1.89 | 48 | 21 | 3 | 8 | 1.6 | kept coins 115 of 500 · cut 12 of 33 |
| 2026-02 | +4.3 | +3.7 | -0.61 | 61 | 23 | 0 | 9 | 0.8 | kept coins 113 of 505 · cut 15 of 38 |
| 2026-03 | +1.4 | +1.5 | +0.19 | 52 | 21 | 2 | 8 | 2.4 | kept coins 111 of 513 · cut 9 of 30 |
| 2026-04 | +3.6 | +2.8 | -0.77 | 53 | 17 | 1 | 7 | 1.9 | kept coins 111 of 518 · cut 21 of 38 |
| 2026-05 | +8.5 | +4.8 | -3.69 | 57 | 28 | 2 | 10 | 1.5 | kept coins 109 of 522 · cut 18 of 46 |
| 2026-06 | -0.1 | -2.8 | -2.70 | 59 | 22 | 3 | 6 | 4.5 | kept coins 112 of 529 · cut 22 of 44 |
| 2026-07 | +1.9 | -0.2 | -2.08 | 41 | 17 | 2 | 8 | 2.7 | kept coins 113 of 533 · cut 14 of 31 |
| 2026-08 | +1.9 | +1.3 | -0.61 | 53 | 19 | 0 | 9 | 0.4 | kept coins 113 of 538 · cut 17 of 36 |
| 2026-09 | +5.3 | +1.9 | -3.36 | 71 | 14 | 1 | 3 | 1.4 | kept coins 113 of 539 · cut 17 of 31 |
| 2026-10 | +0.0 | +1.6 | +1.54 | 78 | 9 | 0 | 2 | 0.0 | kept coins 110 of 539 · cut 22 of 31 |
| 2026-11 | +3.3 | +1.6 | -1.70 | 43 | 7 | 0 | 4 | 0.4 | kept coins 109 of 539 · cut 3 of 10 |

**17 N20 ∪ Y60 on A8 (line A8) — 7 unclear (sees ≥ 1.97 pp a month) — seen only, found after the look**

| month | base P&L % | cell P&L % | Δ vs base | WR % | n | stops n | small minuses n | max DD in month % | list / cut |
|---|---|---|---|---|---|---|---|---|---|
| 2025-08 | +1.4 | +0.0 | -1.35 | 50 | 22 | 5 | 6 | 2.4 | kept coins 91 of 482 · cut 8 of 30 |
| 2025-09 | +0.8 | +4.1 | +3.30 | 50 | 36 | 3 | 15 | 3.0 | kept coins 94 of 512 · cut 5 of 41 |
| 2025-10 | +4.4 | +3.5 | -0.93 | 45 | 60 | 5 | 28 | 3.2 | kept coins 97 of 534 · cut 16 of 76 |
| 2025-11 | +17.7 | +13.4 | -4.32 | 55 | 38 | 2 | 15 | 2.8 | kept coins 104 of 544 · cut 22 of 60 |
| 2025-12 | +8.7 | +5.7 | -2.99 | 57 | 30 | 2 | 11 | 1.8 | kept coins 107 of 549 · cut 10 of 40 |
| 2026-01 | +14.4 | +15.3 | +0.95 | 58 | 24 | 3 | 7 | 1.8 | kept coins 96 of 500 · cut 9 of 33 |
| 2026-02 | +2.6 | +6.1 | +3.45 | 54 | 26 | 0 | 12 | 1.7 | kept coins 98 of 505 · cut 12 of 38 |
| 2026-03 | +6.3 | +6.1 | -0.18 | 40 | 20 | 2 | 10 | 2.7 | kept coins 101 of 513 · cut 10 of 30 |
| 2026-04 | +5.1 | +3.3 | -1.81 | 42 | 24 | 1 | 13 | 2.0 | kept coins 102 of 518 · cut 14 of 38 |
| 2026-05 | +17.7 | +17.0 | -0.68 | 60 | 30 | 2 | 10 | 1.3 | kept coins 103 of 522 · cut 16 of 46 |
| 2026-06 | +1.7 | -0.8 | -2.46 | 44 | 25 | 3 | 11 | 5.9 | kept coins 104 of 529 · cut 19 of 44 |
| 2026-07 | +6.8 | +5.4 | -1.35 | 45 | 20 | 2 | 9 | 2.9 | kept coins 105 of 533 · cut 11 of 31 |
| 2026-08 | +4.7 | +5.9 | +1.19 | 50 | 20 | 0 | 10 | 1.6 | kept coins 106 of 538 · cut 16 of 36 |
| 2026-09 | +3.6 | +3.5 | -0.04 | 71 | 14 | 1 | 3 | 1.8 | kept coins 106 of 539 · cut 17 of 31 |
| 2026-10 | -1.5 | -0.2 | +1.28 | 40 | 10 | 0 | 6 | 0.8 | kept coins 107 of 539 · cut 21 of 31 |
| 2026-11 | +3.8 | +3.5 | -0.30 | 56 | 9 | 0 | 4 | 0.9 | kept coins 107 of 539 · cut 1 of 10 |

## Robustness block (В-299), all 20 cells + both bases, in three tables

| measure | base L1 | base A8 | 1 N20 | 2 N40 | 3 N60 | 4 N20 ∪ Y60 (H1) | 5 N40 ∪ Y60 | 6 N60 ∪ Y60 |
|---|---|---|---|---|---|---|---|---|
| pp a month, 16 months | +3.15 | +6.14 | +1.89 | +1.96 | +1.95 | +2.70 | +2.73 | +2.72 |
| months ≥ 0 (of 16) | 12 | 15 | 12 | 12 | 13 | 13 | 13 | 13 |
| months beating the base (of 16) | 0 | 0 | 6 | 5 | 5 | 6 | 5 | 4 |
| worst month | -2.1 (2025-08) | -1.5 (2026-10) | -1.9 (2025-08) | -2.7 (2025-10) | -2.3 (2025-10) | -3.3 (2025-08) | -3.4 (2025-08) | -3.4 (2025-08) |
| worst 3-month window | -2.4 (2025-08..2025-10) | +5.8 (2026-09..2026-11) | -1.4 (2025-08..2025-10) | -3.9 (2025-08..2025-10) | -3.7 (2025-08..2025-10) | +0.4 (2025-08..2025-10) | -2.6 (2025-08..2025-10) | -2.3 (2025-08..2025-10) |
| перехай, days (max without a new equity high, exit-day axis) | 49 | 56 | 78 | 96 | 96 | 97 | 129 | 119 |
| max DD % (daily, exit day) | 8.0 | 10.7 | 4.2 | 4.7 | 4.9 | 5.3 | 6.2 | 6.3 |
| recovery after the max DD, days | 25 | 20 | 36 | 25 | 22 | 66 | 25 | 25 |
| monthly mean / std, pp | +3.15 / 3.51 | +6.14 / 5.78 | +1.89 / 2.32 | +1.96 / 2.79 | +1.95 / 2.83 | +2.70 / 3.30 | +2.73 / 3.80 | +2.72 / 3.79 |
| monthly Sharpe (mean / std × √12) | 3.12 | 3.67 | 2.84 | 2.44 | 2.38 | 2.83 | 2.49 | 2.48 |
| daily Sharpe (× √365) | 2.75 | 3.66 | 2.17 | 2.12 | 1.99 | 2.74 | 2.68 | 2.55 |
| n trades · stops n · small minuses n | 615 · 42 · 239 | 615 · 41 · 276 | 288 · 22 · 111 | 371 · 26 · 152 | 419 · 30 · 166 | 408 · 31 · 159 | 490 · 35 · 200 | 538 · 39 · 214 |
| max stops / minuses in a row | 2 / 9 | 2 / 7 | 2 / 6 | 2 / 8 | 2 / 9 | 2 / 7 | 2 / 8 | 2 / 8 |
| without the top 5 trades, pp a month | +2.27 | +4.93 | +1.01 | +1.08 | +1.07 | +1.82 | +1.85 | +1.84 |
| without the top 10 trades | +1.66 | +4.10 | +0.41 | +0.48 | +0.46 | +1.20 | +1.24 | +1.22 |
| without the top 5 coins | +2.19 | +4.36 | +0.97 | +1.03 | +1.01 | +1.75 | +1.77 | +1.75 |

| measure | 7 Y30 | 8 Y60 | 9 Y90 | 10 N20 ∪ Y30 | 11 N20 ∪ Y90 | 12 B20 | 13 B20 ∪ Y60 (H2) |
|---|---|---|---|---|---|---|---|
| pp a month, 16 months | +0.93 | +1.48 | +1.32 | +2.55 | +2.67 | +1.22 | +2.61 |
| months ≥ 0 (of 16) | 14 | 15 | 11 | 12 | 13 | 11 | 13 |
| months beating the base (of 16) | 4 | 3 | 3 | 5 | 6 | 4 | 5 |
| worst month | -2.8 (2026-06) | -2.8 (2026-06) | -4.0 (2026-06) | -3.3 (2025-08) | -3.8 (2026-06) | -2.3 (2025-10) | -3.0 (2026-06) |
| worst 3-month window | -2.8 (2026-06..2026-08) | -2.6 (2026-06..2026-08) | -4.0 (2026-06..2026-08) | -0.9 (2025-08..2025-10) | -0.8 (2026-06..2026-08) | -1.5 (2025-08..2025-10) | -2.9 (2026-06..2026-08) |
| перехай, days (max without a new equity high, exit-day axis) | 174 | 178 | 178 | 97 | 144 | 87 | 162 |
| max DD % (daily, exit day) | 4.4 | 4.0 | 5.3 | 5.3 | 6.5 | 4.3 | 5.5 |
| recovery after the max DD, days | 38 | not recovered (138 d since trough) | not recovered (138 d since trough) | 66 | 80 | 36 | 118 |
| monthly mean / std, pp | +0.93 / 1.76 | +1.48 / 2.43 | +1.32 / 2.65 | +2.55 / 3.22 | +2.67 / 3.49 | +1.22 / 1.89 | +2.61 / 3.30 |
| monthly Sharpe (mean / std × √12) | 1.83 | 2.10 | 1.72 | 2.74 | 2.65 | 2.24 | 2.75 |
| daily Sharpe (× √365) | 1.69 | 2.14 | 1.86 | 2.57 | 2.70 | 1.58 | 2.66 |
| n trades · stops n · small minuses n | 122 · 10 · 46 | 167 · 15 · 54 | 192 · 18 · 65 | 400 · 31 · 155 | 413 · 32 · 160 | 247 · 19 · 94 | 394 · 31 · 145 |
| max stops / minuses in a row | 1 / 5 | 1 / 6 | 2 / 6 | 2 / 6 | 2 / 7 | 2 / 8 | 2 / 9 |
| without the top 5 trades, pp a month | +0.35 | +0.77 | +0.61 | +1.67 | +1.79 | +0.51 | +1.75 |
| without the top 10 trades | -0.04 | +0.32 | +0.17 | +1.05 | +1.17 | +0.03 | +1.19 |
| without the top 5 coins | +0.25 | +0.77 | +0.61 | +1.60 | +1.72 | +0.44 | +1.66 |

| measure | 14 B40 ∪ Y60 | 15 calm only (complement of cell 4) | 16 C20 ∪ Y60 (TK-1040 composite) | 17 N20 ∪ Y60 on A8 | 18 N20 + U (H1u) | 19 B20 + U (H2u) | 20 M20 + U |
|---|---|---|---|---|---|---|---|
| pp a month, 16 months | +2.78 | +0.48 | +2.94 | +5.75 | +2.77 | +2.68 | +2.44 |
| months ≥ 0 (of 16) | 13 | 10 | 14 | 14 | 13 | 13 | 13 |
| months beating the base (of 16) | 5 | 3 | 9 | 5 | 7 | 6 | 5 |
| worst month | -3.0 (2025-08) | -2.7 (2025-09) | -3.5 (2026-06) | -0.8 (2026-06) | -3.3 (2025-08) | -3.0 (2026-06) | -2.8 (2026-06) |
| worst 3-month window | -2.1 (2025-08..2025-10) | -2.5 (2025-08..2025-10) | +0.3 (2026-06..2026-08) | +6.8 (2026-09..2026-11) | +0.4 (2025-08..2025-10) | -2.9 (2026-06..2026-08) | -1.7 (2026-06..2026-08) |
| перехай, days (max without a new equity high, exit-day axis) | 119 | 100 | 62 | 51 | 97 | 162 | 124 |
| max DD % (daily, exit day) | 5.7 | 5.4 | 4.6 | 7.8 | 5.3 | 5.5 | 5.7 |
| recovery after the max DD, days | 25 | 70 | 48 | 20 | 66 | 118 | 93 |
| monthly mean / std, pp | +2.78 / 3.75 | +0.48 / 1.86 | +2.94 / 3.55 | +5.75 / 5.24 | +2.77 / 3.26 | +2.68 / 3.26 | +2.44 / 2.79 |
| monthly Sharpe (mean / std × √12) | 2.57 | 0.89 | 2.87 | 3.80 | 2.94 | 2.85 | 3.03 |
| daily Sharpe (× √365) | 2.67 | 0.82 | 2.96 | 4.10 | 2.81 | 2.73 | 2.55 |
| n trades · stops n · small minuses n | 490 · 36 · 188 | 209 · 11 · 81 | 384 · 28 · 148 | 408 · 31 · 170 | 413 · 31 · 160 | 399 · 31 · 146 | 373 · 27 · 141 |
| max stops / minuses in a row | 2 / 8 | 2 / 7 | 2 / 6 | 2 / 6 | 2 / 7 | 2 / 9 | 2 / 8 |
| without the top 5 trades, pp a month | +1.90 | +0.04 | +2.06 | +4.54 | +1.89 | +1.83 | +1.58 |
| without the top 10 trades | +1.29 | -0.29 | +1.45 | +3.72 | +1.28 | +1.27 | +1.04 |
| without the top 5 coins | +1.82 | +0.02 | +2.03 | +3.97 | +1.82 | +1.74 | +1.48 |

## Stability sub-label (cells labelled 4-6)

- no cell is labelled 4-6; the perехай and max DD of the headline cells against the base are in the robustness block (second half of the thesis, falsifier: перехай ≥ base on cells 4, 13, 18, 19): 4: 97 d vs base 49 d · 13: 162 d vs base 49 d · 18: 97 d vs base 49 d · 19: 162 d vs base 49 d

## Vessel split (whole period, n · Σ % of the deposit; long wins = trail exits, small wins = rt exits > 0, small minuses = rt exits ≤ 0, stops)

| list | trades | WR % | long wins | small wins | small minuses | stops | avg long win % (n) | avg small minus % (n) | avg stop % (n) |
|---|---|---|---|---|---|---|---|---|---|
| base L1 | 615 | 54 | 132 · +115.6 | 202 · +29.7 | 239 · -29.5 | 42 · -65.3 | +0.876 (132) | -0.123 (239) | -1.555 (42) |
| base A8 | 615 | 48 | 293 · +251.4 | 7 · +0.6 | 274 · -89.7 | 41 · -64.0 | +0.858 (293) | -0.327 (274) | -1.562 (41) |
| 1 N20 | 288 | 54 | 64 · +62.3 | 91 · +13.2 | 111 · -12.4 | 22 · -32.7 | +0.973 (64) | -0.112 (111) | -1.488 (22) |
| 2 N40 | 371 | 52 | 78 · +71.7 | 115 · +16.5 | 152 · -17.8 | 26 · -39.0 | +0.920 (78) | -0.117 (152) | -1.501 (26) |
| 3 N60 | 419 | 53 | 87 · +76.9 | 136 · +19.2 | 166 · -19.3 | 30 · -45.6 | +0.884 (87) | -0.116 (166) | -1.520 (30) |
| 4 N20 ∪ Y60 (H1) | 408 | 53 | 94 · +89.0 | 124 · +18.1 | 159 · -18.3 | 31 · -45.6 | +0.947 (94) | -0.115 (159) | -1.471 (31) |
| 5 N40 ∪ Y60 | 490 | 52 | 107 · +97.9 | 148 · +21.5 | 200 · -23.8 | 35 · -51.9 | +0.915 (107) | -0.119 (200) | -1.482 (35) |
| 6 N60 ∪ Y60 | 538 | 53 | 116 · +103.1 | 169 · +24.1 | 214 · -25.3 | 39 · -58.5 | +0.889 (116) | -0.118 (214) | -1.499 (39) |
| 7 Y30 | 122 | 54 | 33 · +30.2 | 33 · +4.8 | 46 · -5.9 | 10 · -14.2 | +0.914 (33) | -0.129 (46) | -1.421 (10) |
| 8 Y60 | 167 | 59 | 48 · +44.9 | 50 · +6.3 | 54 · -6.9 | 15 · -20.7 | +0.936 (48) | -0.128 (54) | -1.378 (15) |
| 9 Y90 | 192 | 57 | 52 · +47.2 | 57 · +6.8 | 65 · -8.4 | 18 · -24.5 | +0.907 (52) | -0.129 (65) | -1.361 (18) |
| 10 N20 ∪ Y30 | 400 | 54 | 92 · +86.5 | 122 · +17.9 | 155 · -18.0 | 31 · -45.6 | +0.940 (92) | -0.116 (155) | -1.471 (31) |
| 11 N20 ∪ Y90 | 413 | 54 | 95 · +89.7 | 126 · +18.3 | 160 · -18.5 | 32 · -46.9 | +0.945 (95) | -0.115 (160) | -1.465 (32) |
| 12 B20 | 247 | 54 | 55 · +46.7 | 79 · +11.4 | 94 · -9.7 | 19 · -28.8 | +0.849 (55) | -0.103 (94) | -1.514 (19) |
| 13 B20 ∪ Y60 (H2) | 394 | 55 | 96 · +86.5 | 122 · +17.1 | 145 · -16.1 | 31 · -45.6 | +0.901 (96) | -0.111 (145) | -1.472 (31) |
| 14 B40 ∪ Y60 | 490 | 54 | 109 · +97.3 | 157 · +22.3 | 188 · -21.9 | 36 · -53.2 | +0.893 (109) | -0.116 (188) | -1.477 (36) |
| 15 calm only (complement of cell 4) | 209 | 56 | 39 · +27.1 | 78 · +11.6 | 81 · -11.3 | 11 · -19.7 | +0.695 (39) | -0.140 (81) | -1.792 (11) |
| 16 C20 ∪ Y60 (TK-1040 composite) | 384 | 54 | 94 · +88.2 | 114 · +16.0 | 148 · -16.8 | 28 · -40.4 | +0.938 (94) | -0.113 (148) | -1.442 (28) |
| 17 N20 ∪ Y60 on A8 | 408 | 51 | 204 · +190.2 | 4 · +0.3 | 169 · -52.9 | 31 · -45.6 | +0.932 (204) | -0.313 (169) | -1.471 (31) |
| 18 N20 + U (H1u) | 413 | 54 | 95 · +89.8 | 127 · +18.5 | 160 · -18.4 | 31 · -45.6 | +0.946 (95) | -0.115 (160) | -1.471 (31) |
| 19 B20 + U (H2u) | 399 | 56 | 97 · +87.3 | 125 · +17.5 | 146 · -16.2 | 31 · -45.6 | +0.900 (97) | -0.111 (146) | -1.472 (31) |
| 20 M20 + U | 373 | 55 | 89 · +77.7 | 116 · +16.6 | 141 · -16.2 | 27 · -39.1 | +0.873 (89) | -0.115 (141) | -1.449 (27) |

## Each quarter separately (P&L % / Δ vs base / n / stops; line L1 cells)

| quarter | 1 N20 P&L / Δ / n / stops | 2 N40 P&L / Δ / n / stops | 3 N60 P&L / Δ / n / stops | 4 N20 ∪ Y60 (H1) P&L / Δ / n / stops | 5 N40 ∪ Y60 P&L / Δ / n / stops | 6 N60 ∪ Y60 P&L / Δ / n / stops | 7 Y30 P&L / Δ / n / stops | 8 Y60 P&L / Δ / n / stops | 9 Y90 P&L / Δ / n / stops | 10 N20 ∪ Y30 P&L / Δ / n / stops |
|---|---|---|---|---|---|---|---|---|---|---|
| Q3-25 (Aug-Sep) (2 mo) | -0.9 / +1.4 / 23 / 3 | -1.2 / +1.2 / 28 / 3 | -1.4 / +1.0 / 32 / 3 | -0.8 / +1.6 / 58 / 8 | -1.0 / +1.3 / 63 / 8 | -1.2 / +1.2 / 67 / 8 | +0.2 / +2.6 / 33 / 5 | +3.2 / +5.5 / 42 / 5 | +1.8 / +4.2 / 44 / 6 | -0.7 / +1.7 / 56 / 8 |
| Q4-25 (3 mo) | +8.4 / -9.2 / 72 / 6 | +6.9 / -10.7 / 92 / 7 | +7.9 / -9.7 / 102 / 8 | +15.3 / -2.3 / 128 / 9 | +13.3 / -4.3 / 147 / 10 | +14.3 / -3.3 / 157 / 11 | +8.2 / -9.4 / 59 / 3 | +14.6 / -3.0 / 82 / 6 | +14.0 / -3.6 / 88 / 6 | +12.7 / -4.9 / 124 / 9 |
| Q1-26 (3 mo) | +7.6 / -3.2 / 55 / 5 | +8.6 / -2.2 / 68 / 5 | +7.7 / -3.1 / 76 / 6 | +12.2 / +1.3 / 70 / 5 | +13.2 / +2.3 / 83 / 5 | +12.3 / +1.4 / 91 / 6 | +3.2 / -7.7 / 16 / 1 | +2.9 / -8.0 / 20 / 2 | +5.2 / -5.7 / 30 / 2 | +12.2 / +1.3 / 70 / 5 |
| Q2-26 (3 mo) | +6.9 / -5.1 / 68 / 5 | +9.5 / -2.5 / 89 / 6 | +9.9 / -2.1 / 101 / 7 | +7.5 / -4.5 / 79 / 6 | +10.1 / -1.9 / 100 / 7 | +10.5 / -1.5 / 112 / 8 | +2.6 / -9.3 / 11 / 1 | +2.2 / -9.8 / 18 / 2 | -0.6 / -12.5 / 21 / 4 | +7.6 / -4.3 / 77 / 6 |
| Q3-26 (3 mo) | +3.5 / -5.5 / 51 / 3 | +2.7 / -6.3 / 71 / 5 | +3.5 / -5.6 / 79 / 5 | +4.1 / -5.0 / 54 / 3 | +3.3 / -5.8 / 74 / 5 | +4.1 / -5.0 / 82 / 5 | +0.6 / -8.5 / 3 / 0 | +0.7 / -8.4 / 5 / 0 | +0.6 / -8.4 / 9 / 0 | +4.1 / -5.0 / 54 / 3 |
| Q4-26 (Oct-Nov 13) (2 mo) | +4.9 / +1.5 / 19 / 0 | +4.9 / +1.5 / 23 / 0 | +3.6 / +0.2 / 29 / 1 | +4.9 / +1.5 / 19 / 0 | +4.9 / +1.5 / 23 / 0 | +3.6 / +0.2 / 29 / 1 | +0.0 / -3.3 / 0 / 0 | +0.0 / -3.3 / 0 / 0 | +0.0 / -3.3 / 0 / 0 | +4.9 / +1.5 / 19 / 0 |

| quarter | 11 N20 ∪ Y90 P&L / Δ / n / stops | 12 B20 P&L / Δ / n / stops | 13 B20 ∪ Y60 (H2) P&L / Δ / n / stops | 14 B40 ∪ Y60 P&L / Δ / n / stops | 15 calm only (complement of cell 4) P&L / Δ / n / stops | 16 C20 ∪ Y60 (TK-1040 composite) P&L / Δ / n / stops | 18 N20 + U (H1u) P&L / Δ / n / stops | 19 B20 + U (H2u) P&L / Δ / n / stops | 20 M20 + U P&L / Δ / n / stops |
|---|---|---|---|---|---|---|---|---|---|
| Q3-25 (Aug-Sep) (2 mo) | -0.8 / +1.6 / 58 / 8 | +0.9 / +3.2 / 20 / 2 | +1.3 / +3.7 / 56 / 7 | -0.6 / +1.8 / 65 / 8 | -1.6 / +0.8 / 13 / 1 | +1.0 / +3.4 / 59 / 7 | -0.8 / +1.6 / 58 / 8 | +1.3 / +3.7 / 56 / 7 | +1.7 / +4.0 / 54 / 6 |
| Q4-25 (3 mo) | +15.2 / -2.4 / 129 / 9 | +1.6 / -16.0 / 49 / 3 | +17.2 / -0.4 / 125 / 8 | +13.7 / -4.0 / 145 / 10 | +2.7 / -15.0 / 50 / 2 | +19.8 / +2.2 / 125 / 7 | +15.3 / -2.3 / 128 / 9 | +17.2 / -0.4 / 125 / 8 | +17.8 / +0.2 / 121 / 7 |
| Q1-26 (3 mo) | +13.1 / +2.3 / 73 / 5 | +7.9 / -3.0 / 53 / 4 | +11.1 / +0.3 / 70 / 5 | +13.5 / +2.6 / 85 / 5 | -1.3 / -12.2 / 31 / 2 | +11.7 / +0.9 / 64 / 5 | +13.3 / +2.4 / 72 / 5 | +12.2 / +1.3 / 72 / 5 | +8.5 / -2.3 / 65 / 5 |
| Q2-26 (3 mo) | +6.2 / -5.8 / 80 / 7 | +3.8 / -8.1 / 57 / 6 | +6.2 / -5.8 / 71 / 7 | +9.1 / -2.9 / 95 / 7 | +4.5 / -7.5 / 49 / 3 | +6.7 / -5.3 / 74 / 6 | +7.5 / -4.4 / 82 / 6 | +6.2 / -5.7 / 74 / 7 | +4.8 / -7.2 / 67 / 6 |
| Q3-26 (3 mo) | +4.1 / -5.0 / 54 / 3 | +1.3 / -7.8 / 48 / 3 | +1.9 / -7.2 / 52 / 3 | +4.3 / -4.8 / 75 / 5 | +5.0 / -4.1 / 44 / 2 | +4.4 / -4.7 / 45 / 3 | +4.1 / -5.0 / 54 / 3 | +1.9 / -7.2 / 52 / 3 | +3.0 / -6.1 / 50 / 3 |
| Q4-26 (Oct-Nov 13) (2 mo) | +4.9 / +1.5 / 19 / 0 | +4.0 / +0.7 / 20 / 1 | +4.0 / +0.7 / 20 / 1 | +4.6 / +1.3 / 25 / 1 | -1.5 / -4.9 / 22 / 1 | +3.4 / +0.1 / 17 / 0 | +4.9 / +1.5 / 19 / 0 | +4.0 / +0.7 / 20 / 1 | +3.2 / -0.2 / 16 / 0 |

## Parameter neighbourhood (cuts 20 / 40 / 60 % and ages 30 / 60 / 90 d: plateau or spike?)

| family | cell | Δ pooled | Δ 2025 | Δ 2026 | kept / cut trades | label |
|---|---|---|---|---|---|---|
| NATR cut, score alone | 1 N20 | -1.26 | -1.57 | -1.12 | 288 / 327 | 2 |
| NATR cut, score alone | 2 N40 | -1.19 | -1.92 | -0.86 | 367 / 248 | 2 |
| NATR cut, score alone | 3 N60 | -1.21 | -1.75 | -0.96 | 417 / 198 | 2 |
| NATR cut ∪ Y60 | 4 N20 ∪ Y60 (H1) | -0.46 | -0.14 | -0.60 | 408 / 207 | 7 |
| NATR cut ∪ Y60 | 5 N40 ∪ Y60 | -0.42 | -0.60 | -0.34 | 487 / 128 | 7 |
| NATR cut ∪ Y60 | 6 N60 ∪ Y60 | -0.44 | -0.43 | -0.44 | 537 / 78 | 7 |
| age alone | 7 Y30 | -2.23 | -1.37 | -2.62 | 119 / 496 | 2 |
| age alone | 8 Y60 | -1.68 | +0.51 | -2.67 | 164 / 451 | 2 |
| age alone | 9 Y90 | -1.84 | +0.11 | -2.72 | 189 / 426 | 2 |
| N20 ∪ age | 10 N20 ∪ Y30 | -0.61 | -0.65 | -0.59 | 400 / 215 | 7 |
| N20 ∪ age | 4 N20 ∪ Y60 (H1) | -0.46 | -0.14 | -0.60 | 408 / 207 | 7 |
| N20 ∪ age | 11 N20 ∪ Y90 | -0.49 | -0.17 | -0.63 | 413 / 202 | 7 |
| BIG60 cut | 12 B20 | -1.93 | -2.55 | -1.65 | 246 / 369 | 2 |
| BIG60 cut | 13 B20 ∪ Y60 (H2) | -0.54 | +0.66 | -1.09 | 390 / 225 | 3 |
| BIG60 cut | 14 B40 ∪ Y60 | -0.37 | -0.43 | -0.35 | 488 / 127 | 7 |

## Coin line (his «многовато монет»)

| cell | kept pool coins by month (min / median / max) | coins traded in 16 months | of the base's 290 | trades |
|---|---|---|---|---|
| 1 N20 | 91 / 103 / 107 (pool 531) | 140 | 140 of 290 | 288 of 615 |
| 2 N40 | 182 / 207 / 215 (pool 531) | 185 | 185 of 290 | 371 of 615 |
| 3 N60 | 272 / 311 / 322 (pool 531) | 213 | 213 of 290 | 419 of 615 |
| 4 N20 ∪ Y60 (H1) | 91 / 103 / 107 (pool 531) | 176 | 176 of 290 | 408 of 615 |
| 5 N40 ∪ Y60 | 182 / 207 / 215 (pool 531) | 217 | 217 of 290 | 490 of 615 |
| 6 N60 ∪ Y60 | 272 / 311 / 322 (pool 531) | 242 | 242 of 290 | 538 of 615 |
| 7 Y30 | 0 / 0 / 0 (pool 531) | 76 | 76 of 290 | 122 of 615 |
| 8 Y60 | 0 / 0 / 0 (pool 531) | 87 | 87 of 290 | 167 of 615 |
| 9 Y90 | 0 / 0 / 0 (pool 531) | 91 | 91 of 290 | 192 of 615 |
| 10 N20 ∪ Y30 | 91 / 103 / 107 (pool 531) | 175 | 175 of 290 | 400 of 615 |
| 11 N20 ∪ Y90 | 91 / 103 / 107 (pool 531) | 177 | 177 of 290 | 413 of 615 |
| 12 B20 | 89 / 102 / 107 (pool 531) | 125 | 125 of 290 | 247 of 615 |
| 13 B20 ∪ Y60 (H2) | 89 / 102 / 107 (pool 531) | 169 | 169 of 290 | 394 of 615 |
| 14 B40 ∪ Y60 | 177 / 203 / 215 (pool 531) | 213 | 213 of 290 | 490 of 615 |
| 15 calm only (complement of cell 4) | 0 / 0 / 0 (pool 531) | 159 | 159 of 290 | 209 of 615 |
| 16 C20 ∪ Y60 (TK-1040 composite) | 88 / 102 / 106 (pool 531) | 180 | 180 of 290 | 384 of 615 |
| 17 N20 ∪ Y60 on A8 | 91 / 103 / 107 (pool 531) | 176 | 176 of 290 | 408 of 615 |
| 18 N20 + U (H1u) | 109 / 113 / 145 (pool 531) | 179 | 179 of 290 | 413 of 615 |
| 19 B20 + U (H2u) | 109 / 115 / 156 (pool 531) | 173 | 173 of 290 | 399 of 615 |
| 20 M20 + U | 109 / 113 / 145 (pool 531) | 165 | 165 of 290 | 373 of 615 |

## Tail line (his «разъебёт»): kept against dropped, base trades of line L1

| cell | set | trades | stops n | avg stop % | stops past −4 % | largest single month loss % (entry month) | 5 worst trades (coin, age d, NATR rank, P&L %) |
|---|---|---|---|---|---|---|---|
| 4 N20 ∪ Y60 (H1) | kept | 408 | 31 | -1.47 | 0 | -3.3 | GUAUSDT 181 d 0.98 -3.1; SQDUSDT 171 d 0.85 -2.6; AKEUSDT 308 d 0.82 -2.6; ARXUSDT 5 d nan -2.5; XNYUSDT 9 d nan -1.4 |
| 4 N20 ∪ Y60 (H1) | dropped | 207 | 11 | -1.79 | 0 | -2.7 | SIRENUSDT 342 d 0.39 -3.0; NEIROUSDT 488 d 0.51 -2.7; ZECUSDT 295 d 0.67 -2.5; SUNUSDT 290 d 0.01 -2.5; BMTUSDT 591 d 0.48 -1.3 |
| 13 B20 ∪ Y60 (H2) | kept | 390 | 31 | -1.47 | 0 | -3.0 | GUAUSDT 181 d 0.98 -3.1; SQDUSDT 171 d 0.85 -2.6; AKEUSDT 308 d 0.82 -2.6; ARXUSDT 5 d nan -2.5; XNYUSDT 9 d nan -1.4 |
| 13 B20 ∪ Y60 (H2) | dropped | 225 | 11 | -1.79 | 0 | -3.2 | SIRENUSDT 342 d 0.39 -3.0; NEIROUSDT 488 d 0.51 -2.7; ZECUSDT 295 d 0.67 -2.5; SUNUSDT 290 d 0.01 -2.5; TUTUSDT 514 d 0.77 -1.3 |
| 15 calm only (complement of cell 4) | kept | 207 | 11 | -1.79 | 0 | -2.7 | SIRENUSDT 342 d 0.39 -3.0; NEIROUSDT 488 d 0.51 -2.7; ZECUSDT 295 d 0.67 -2.5; SUNUSDT 290 d 0.01 -2.5; BMTUSDT 591 d 0.48 -1.3 |
| 15 calm only (complement of cell 4) | dropped | 408 | 31 | -1.47 | 0 | -3.3 | GUAUSDT 181 d 0.98 -3.1; SQDUSDT 171 d 0.85 -2.6; AKEUSDT 308 d 0.82 -2.6; ARXUSDT 5 d nan -2.5; XNYUSDT 9 d nan -1.4 |
| 16 C20 ∪ Y60 (TK-1040 composite) | kept | 383 | 28 | -1.44 | 0 | -3.5 | GUAUSDT 181 d 0.98 -3.1; AKEUSDT 308 d 0.82 -2.6; ARXUSDT 5 d nan -2.5; XNYUSDT 9 d nan -1.4; CYSUSDT 21 d 0.98 -1.4 |
| 16 C20 ∪ Y60 (TK-1040 composite) | dropped | 232 | 14 | -1.78 | 0 | -2.6 | SIRENUSDT 342 d 0.39 -3.0; NEIROUSDT 488 d 0.51 -2.7; SQDUSDT 171 d 0.85 -2.6; ZECUSDT 295 d 0.67 -2.5; SUNUSDT 290 d 0.01 -2.5 |
| 18 N20 + U (H1u) | kept | 413 | 31 | -1.47 | 0 | -3.3 | GUAUSDT 181 d 0.98 -3.1; SQDUSDT 171 d 0.85 -2.6; AKEUSDT 308 d 0.82 -2.6; ARXUSDT 5 d nan -2.5; XNYUSDT 9 d nan -1.4 |
| 18 N20 + U (H1u) | dropped | 202 | 11 | -1.79 | 0 | -2.7 | SIRENUSDT 342 d 0.39 -3.0; NEIROUSDT 488 d 0.51 -2.7; ZECUSDT 295 d 0.67 -2.5; SUNUSDT 290 d 0.01 -2.5; BMTUSDT 591 d 0.48 -1.3 |
| 19 B20 + U (H2u) | kept | 395 | 31 | -1.47 | 0 | -3.0 | GUAUSDT 181 d 0.98 -3.1; SQDUSDT 171 d 0.85 -2.6; AKEUSDT 308 d 0.82 -2.6; ARXUSDT 5 d nan -2.5; XNYUSDT 9 d nan -1.4 |
| 19 B20 + U (H2u) | dropped | 220 | 11 | -1.79 | 0 | -3.2 | SIRENUSDT 342 d 0.39 -3.0; NEIROUSDT 488 d 0.51 -2.7; ZECUSDT 295 d 0.67 -2.5; SUNUSDT 290 d 0.01 -2.5; TUTUSDT 514 d 0.77 -1.3 |
| 20 M20 + U | kept | 369 | 27 | -1.45 | 0 | -2.8 | GUAUSDT 181 d 0.98 -3.1; AKEUSDT 308 d 0.82 -2.6; ARXUSDT 5 d nan -2.5; XNYUSDT 9 d nan -1.4; CYSUSDT 21 d 0.98 -1.4 |
| 20 M20 + U | dropped | 246 | 15 | -1.75 | 0 | -2.1 | SIRENUSDT 342 d 0.39 -3.0; NEIROUSDT 488 d 0.51 -2.7; SQDUSDT 171 d 0.85 -2.6; ZECUSDT 295 d 0.67 -2.5; SUNUSDT 290 d 0.01 -2.5 |

**By quintile of the coin's own score at the signal month (5 = the highest; base trades of L1; stops past −4 % and the avg stop by NATR and by MAD quintile, avg long win by the same quintile; jumpiness = NATR30h ÷ MAD):**

| score | quintile | trades | stops n | avg stop % | stops past −4 % | long wins n | avg long win % | Σ % |
|---|---|---|---|---|---|---|---|---|
| NATR30h | 5 | 287 | 21 | -1.50 | 0 | 64 | +0.97 | +31.6 |
| NATR30h | 4 | 80 | 5 | -1.51 | 0 | 13 | +0.69 | -0.5 |
| NATR30h | 3 | 50 | 4 | -1.65 | 0 | 9 | +0.58 | -0.3 |
| NATR30h | 2 | 45 | 2 | -2.17 | 0 | 8 | +0.55 | +1.2 |
| NATR30h | 1 | 28 | 1 | -2.50 | 0 | 7 | +1.03 | +4.5 |
| NATR30h | n/a | 125 | 9 | -1.43 | 0 | 31 | +0.89 | +14.0 |
| MAD | 5 | 243 | 18 | -1.46 | 0 | 57 | +0.87 | +24.3 |
| MAD | 4 | 102 | 7 | -1.46 | 0 | 17 | +1.07 | +7.5 |
| MAD | 3 | 51 | 5 | -2.17 | 0 | 5 | +0.62 | -7.2 |
| MAD | 2 | 58 | 2 | -1.29 | 0 | 13 | +0.75 | +6.5 |
| MAD | 1 | 36 | 1 | -2.50 | 0 | 9 | +0.83 | +5.4 |
| MAD | n/a | 125 | 9 | -1.43 | 0 | 31 | +0.89 | +14.0 |
| NATR30h ÷ MAD (jumpiness) | 5 | 200 | 9 | -1.77 | 0 | 43 | +0.94 | +25.9 |
| NATR30h ÷ MAD (jumpiness) | 4 | 117 | 12 | -1.40 | 0 | 28 | +0.91 | +5.9 |
| NATR30h ÷ MAD (jumpiness) | 3 | 76 | 6 | -1.49 | 0 | 10 | +1.03 | +3.2 |
| NATR30h ÷ MAD (jumpiness) | 2 | 61 | 5 | -1.90 | 0 | 12 | +0.63 | -3.3 |
| NATR30h ÷ MAD (jumpiness) | 1 | 36 | 1 | -1.29 | 0 | 8 | +0.54 | +4.7 |
| NATR30h ÷ MAD (jumpiness) | n/a | 125 | 9 | -1.43 | 0 | 31 | +0.89 | +14.0 |

## Twins (not trials): NATR14d (daily ATR14), NATR5m (5-minute bars), V30; membership overlap with N20 and the same post-hoc Δ

| twin score | cut | overlap of its top-q coins with N(q) of NATR30h (pooled coin-months) | Δ pooled alone | Δ 2025 / 2026 | Δ pooled ∪ Y60 | kept / cut trades alone |
|---|---|---|---|---|---|---|
| natr30h | 20 | 1.00 | -1.26 | -1.57 / -1.12 | -0.46 | 288 / 327 |
| natr30h | 40 | 1.00 | -1.19 | -1.92 / -0.86 | -0.42 | 367 / 248 |
| natr30h | 60 | 1.00 | -1.21 | -1.75 / -0.96 | -0.44 | 417 / 198 |
| natr14d | 20 | 0.82 | -1.55 | -2.45 / -1.15 | -0.53 | 242 / 373 |
| natr14d | 40 | 0.87 | -1.20 | -1.87 / -0.89 | -0.21 | 354 / 261 |
| natr14d | 60 | 0.91 | -1.54 | -2.32 / -1.19 | -0.55 | 411 / 204 |
| natr5m | 20 | 0.96 | -1.33 | -1.31 / -1.34 | -0.54 | 287 / 328 |
| natr5m | 40 | 0.96 | -1.30 | -1.84 / -1.05 | -0.53 | 365 / 250 |
| natr5m | 60 | 0.97 | -1.30 | -2.01 / -0.98 | -0.53 | 414 / 201 |
| V30 | 20 | 0.82 | -1.39 | -0.78 / -1.67 | -0.70 | 278 / 337 |
| V30 | 40 | 0.88 | -1.32 | -1.77 / -1.12 | -0.63 | 385 / 230 |
| V30 | 60 | 0.92 | -1.13 | -1.33 / -1.04 | -0.44 | 431 / 184 |
| mad | 20 | 0.69 | -1.63 | -0.69 / -2.05 | -0.79 | 244 / 371 |
| mad | 40 | 0.76 | -1.12 | -1.31 / -1.03 | -0.31 | 347 / 268 |
| mad | 60 | 0.85 | -1.51 | -1.91 / -1.32 | -0.69 | 398 / 217 |

**MAD vs NATR (§6):** overlap M20 ∩ N20 above; the money reading: Δ of cell 20 (M20 + U) beside cells 1 and 18 in the main table.

## Affected trades by coin: `trades48.csv`, `coins48.md` (headline cells 4, 13, 18, 19); - Σ base P&L of the affected trades +7.3 % (without its top 3 trades +2.8 %); Σ Δ -7.3 % = -0.46 pp a month (without the top 3 Δ trades -15.7 % = -0.98; without the best coin -0.63; without the top 3 coins -0.95) · - Σ base P&L of the affected trades +9.1 % (without its top 3 trades +2.9 %); Σ Δ -8.7 % = -0.54 pp a month (without the top 3 Δ trades -17.0 % = -1.06; without the best coin -0.72; without the top 3 coins -1.04) · - Σ base P&L of the affected trades +6.2 % (without its top 3 trades +1.6 %); Σ Δ -6.2 % = -0.39 pp a month (without the top 3 Δ trades -14.5 % = -0.91; without the best coin -0.56; without the top 3 coins -0.88) · - Σ base P&L of the affected trades +7.9 % (without its top 3 trades +1.7 %); Σ Δ -7.5 % = -0.47 pp a month (without the top 3 Δ trades -15.8 % = -0.99; without the best coin -0.65; without the top 3 coins -0.97)

## Forward cells (frozen, §5)

Cells 4, 13, 18, 19, 16 and 15 on L1, same engine and code, frozen base L1 exit; D0 = 14.12.2026 (the first full UTC day after the PS-1387 timestamp 13.12.2026 16:27 GMT+4); days 11.12 … 13.12 are not used; no forward day was read by this run (score48.py guard). One label at ≥ 120 calendar days of new entries AND ≥ 150 base setups. The labels above are on seen data only.
