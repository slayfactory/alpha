# TK-1048 pre-run counts (stored rows, no run): base 615 trades, 42 stops, Σ +50.47 % = +3.15 pp a month; 2025 247 trades Σ +15.3 % / 2026 368 trades Σ +35.2 %; coins traded 290

## A. Listing age at the signal (rows.csv `age` = days since the coin's first minute bar; Σ printed only for < 60 d, the group TK-1040 printed as +22.2 % by MONTH-START age)

- Y30 kept: 119 trades (19 %) · stops 10 · long wins 32 · coins 76; cut: 496 trades, stops 32
- Y60 kept: 164 trades (27 %) · stops 15 · long wins 47 · coins 87 · Σ +23.1 % (2025 +17.3 / 2026 +5.8); cut: 451 trades, stops 27
- Y90 kept: 189 trades (31 %) · stops 18 · long wins 51 · coins 91; cut: 426 trades, stops 24
- age < 60 trades / all trades by entry month: 25-08:15/30 25-09:27/41 25-10:48/76 25-11:20/60 25-12:11/40 26-01:8/33 26-02:8/38 26-03:4/30 26-04:5/38 26-05:11/46 26-06:2/44 26-07:1/31 26-08:1/36 26-09:3/31 26-10:0/31 26-11:0/10
- age < 60: 2025 121 of 247 trades, 2026 43 of 368; last 6 entry months (2026-06..11): 7 of 183
- age_floor = 1 (censored at the store start 12.12.2024) among age < 90: 0 (must be 0)

## B. Comparison row, exact on stored rows: the TK-1040 composite C list (riskiest fifth, refit on the 1st) and its union with age < 60 d

- matched C-T20 base trades: 231 of 231 listed rows (TK-1040: 231 cut by signal month, 230 in its table by entry month)
- C20 only: 231 trades (38 %) · stops 14 · long wins 52 · coins 124 · Σ +25.2 % (2025 +3.7 / 2026 +21.5)
- C20 ∪ Y60: 383 trades (62 %) · stops 28 · long wins 94 · coins 179; cut: 232 trades, stops 14
- young (< 60 d) trades outside C20: 152; C20 trades older than 60 d: 219

## C. Proxy of the plain-market keep-list on the TK-1040 quintile print (L1; V30 = median daily range of 30 d, ρ 0.72 month to month; the NATR30h / BIG60 lists are NOT built here)

| score · keep rule (5 = riskiest fifth; n/a = no valid score, the new listings) | kept trades | kept stops | kept Σ % | cut trades | cut stops | cut Σ % (2025 / 2026) | Δ pp a month before knock-on (2025 / 2026) |
|---|---|---|---|---|---|---|---|
| V30 · Q5 | 278 | 22 | +27.6 | 337 | 20 | +22.8 (+4.4 / +18.3) | -1.42 (-0.88 / -1.66) |
| V30 · Q4-5 | 385 | 30 | +29.3 | 230 | 12 | +21.1 (+8.7 / +12.3) | -1.32 (-1.74 / -1.12) |
| V30 · Q3-5 | 431 | 32 | +32.4 | 184 | 10 | +18.0 (+6.5 / +11.4) | -1.12 (-1.30 / -1.04) |
| V30 · Q5 + n/a | 390 | 30 | +39.8 | 225 | 12 | +10.6 (-1.5 / +12.0) | -0.66 (+0.30 / -1.09) |
| V30 · Q4-5 + n/a | 497 | 38 | +41.5 | 118 | 4 | +8.9 (+2.8 / +6.0) | -0.56 (-0.56 / -0.55) |
| V30 · Q3-5 + n/a | 543 | 40 | +44.6 | 72 | 2 | +5.8 (+0.6 / +5.1) | -0.36 (-0.12 / -0.46) |
| C · Q5 | 230 | 14 | +25.2 | 385 | 28 | +25.4 (+11.5 / +13.8) | -1.59 (-2.30 / -1.25) |
| C · Q4-5 | 355 | 25 | +21.1 | 260 | 17 | +29.5 (+17.6 / +11.8) | -1.84 (-3.52 / -1.07) |
| C · Q3-5 | 393 | 28 | +19.4 | 222 | 14 | +31.2 (+17.3 / +13.8) | -1.95 (-3.46 / -1.25) |
| C · Q5 + n/a | 379 | 26 | +48.0 | 236 | 16 | +2.6 (-4.0 / +6.5) | -0.16 (+0.80 / -0.59) |
| C · Q4-5 + n/a | 504 | 37 | +43.9 | 111 | 5 | +6.7 (+2.1 / +4.5) | -0.42 (-0.42 / -0.41) |
| C · Q3-5 + n/a | 542 | 40 | +42.2 | 73 | 2 | +8.4 (+1.8 / +6.5) | -0.53 (-0.36 / -0.59) |

## D. The bar: random persistent coin lists (one random coin order kept in all 16 months; coins added until the kept trades reach the target); 2000 draws, seed 1048; Δ pp a month = (kept Σ − base Σ) / months

| kept trades target (cell it matches) | Δ pooled p5 / p50 / p95 | Δ 2025 p5 / p50 / p95 | Δ 2026 p5 / p50 / p95 | stops kept p5 / p50 / p95 (of 42) | stops cut by a random cut of the same size p5 / p50 / p95 | stored proxy Δ · share of random lists at or below it |
|---|---|---|---|---|---|---|
| 164 (Y60 alone) | -2.97 / -2.30 / -1.63 | -3.57 / -2.19 / -0.85 | -3.16 / -2.33 / -1.53 | 8 / 11 / 15 | 26 / 31 / 35 | -1.71 · 92 % |
| 231 (C20 alone) | -2.74 / -1.99 / -1.24 | -3.42 / -1.91 / -0.37 | -2.93 / -2.03 / -1.15 | 12 / 16 / 20 | 21 / 26 / 31 | -1.59 · 81 % |
| 278 (N20 alone (V30 proxy)) | -2.50 / -1.72 / -1.01 | -3.27 / -1.63 / -0.14 | -2.68 / -1.74 / -0.84 | 14 / 19 / 24 | 18 / 23 / 28 | -1.42 · 73 % |
| 379 (C20 + unscored (the TK-1040 keep-list)) | -1.91 / -1.19 / -0.46 | -2.69 / -1.15 / +0.37 | -2.08 / -1.19 / -0.34 | 22 / 26 / 30 | 11 / 16 / 21 | -0.16 · 99 % |
| 390 (N20 + unscored (V30 proxy)) | -1.90 / -1.18 / -0.44 | -2.63 / -1.11 / +0.30 | -2.12 / -1.19 / -0.31 | 22 / 27 / 31 | 10 / 15 / 20 | -0.66 · 87 % |
| 497 (N40 + unscored (V30 proxy)) | -1.18 / -0.59 / +0.02 | -1.76 / -0.55 / +0.61 | -1.34 / -0.60 / +0.12 | 30 / 34 / 38 | 4 / 8 / 12 | -0.56 · 54 % |

Reading: the random-list median Δ is about −(1 − kept share) × the base pp a month; a keep-list is read against it, per year (the per-year band is wider than the pooled one).
