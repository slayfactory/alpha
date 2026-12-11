# TK-1003 step 2 — pools against trading everything (position = deposit; % of the deposit)

## 0. The 2a choice (K0N 2025 only: 247 trades; 33 cells with ≥ 20 trades; qualifying = Σ % < 0)

| feature | bin | 2025 trades | 2025 Σ % | qualifies |
|---|---|---|---|---|
| liq30 | Q1 | 52 | -1,17 | yes |
| liq30 | Q2 | 51 | +1,02 |  |
| liq30 | Q3 | 51 | +5,62 |  |
| liq30 | Q4 | 51 | +6,49 |  |
| vol30 | Q1 | 52 | -1,38 | yes |
| vol30 | Q2 | 51 | +3,28 |  |
| vol30 | Q3 | 51 | -1,39 | yes |
| vol30 | Q4 | 51 | +11,45 |  |
| age | <90 | 129 | +15,25 |  |
| age | 90-179 | 34 | -0,99 | yes |
| age | 180-364 | 81 | -0,81 | yes |
| pre24 | Q1 | 62 | +8,44 |  |
| pre24 | Q2 | 61 | +9,90 |  |
| pre24 | Q3 | 61 | -4,75 | yes |
| pre24 | Q4 | 62 | +1,73 |  |
| rng24 | Q1 | 62 | +2,31 |  |
| rng24 | Q2 | 62 | +0,20 |  |
| rng24 | Q3 | 61 | +4,18 |  |
| rng24 | Q4 | 62 | +8,56 |  |
| fund_bps | <0 | 71 | +1,62 |  |
| fund_bps | 0-1 | 118 | +5,93 |  |
| fund_bps | >1 | 58 | +7,70 |  |
| beta30 | Q1 | 55 | +5,18 |  |
| beta30 | Q2 | 55 | +1,35 |  |
| beta30 | Q3 | 56 | +2,68 |  |
| beta30 | Q4 | 54 | +3,12 |  |
| pn90 | 0 | 137 | +7,51 |  |
| pn90 | 1 | 56 | +3,04 |  |
| pn90 | 2+ | 54 | +4,70 |  |
| ps183 | 0 | 230 | +9,53 |  |
| pnet183 | none | 136 | +7,31 |  |
| pnet183 | neg | 42 | +4,37 |  |
| pnet183 | nonneg | 69 | +3,57 |  |

A1 = pre24 Q3 (2025: 61 trades, Σ -4,75).
A2 = liq30 Q1 (52 trades, Σ -1,17) + vol30 Q3 (51 trades, Σ -1,39) + age 90-179 (34 trades, Σ -0,99) + pre24 Q3 (61 trades, Σ -4,75).

## Pool A1 — kind: pre24 Q3

### K0N — 650 rows, base 639 trades; the pool drops 157 rows (24.2 %), keeps 488 trades (base 639); the complement alone 157 trades

| period | set | trades | stops n · Σ | small n · Σ | wins n · Σ | net % | pp a month | Δ pp a month |
|---|---|---|---|---|---|---|---|---|
| 2025 | everything | 247 | 20 · -29,60 | 99 · -12,53 | 128 · +57,39 | +15,26 | +3,03 |  | |
| 2025 | pool kept | 188 | 12 · -18,04 | 73 · -9,32 | 103 · +47,50 | +20,14 | +4,01 | +0,97 |
| 2025 | only the excluded (opposite) | 64 | 8 · -11,56 | 27 · -3,39 | 29 · +10,80 | -4,15 | -0,83 | -3,86 |
| 2025 | cut among base trades | 61 of 247 = 24,7 % of trades; stops 8 of 20 = 40,0 % (enrichment 1,62); removed non-stop Σ +6,81 %; freed-slot Σ +0,14 %; random cut of the same 157 rows: Δ ≥ pool in 3 % of 2000 (random mean -0,66, 5–95 % [-2,13; +0,77]) | | | | | |
| 2026 | everything | 392 | 26 · -42,05 | 152 · -18,34 | 214 · +90,25 | +29,85 | +2,64 |  | |
| 2026 | pool kept | 300 | 22 · -35,73 | 106 · -13,18 | 172 · +75,09 | +26,18 | +2,32 | -0,32 |
| 2026 | only the excluded (opposite) | 93 | 4 · -6,32 | 46 · -5,16 | 43 · +16,92 | +5,44 | +0,48 | -2,16 |
| 2026 | cut among base trades | 93 of 392 = 23,7 % of trades; stops 4 of 26 = 15,4 % (enrichment 0,65); removed non-stop Σ +11,76 %; freed-slot Σ +1,77 %; random cut of the same 157 rows: Δ ≥ pool in 29 % of 2000 (random mean -0,62, 5–95 % [-1,45; +0,21]) | | | | | |
| 14.11-10.12 | everything | 24 | 4 · -6,35 | 12 · -1,36 | 8 · +2,35 | -5,36 | -6,05 |  | |
| 14.11-10.12 | pool kept | 17 | 3 · -3,73 | 8 · -0,77 | 6 · +1,80 | -2,71 | -3,05 | +3,00 |
| 14.11-10.12 | only the excluded (opposite) | 7 | 1 · -2,62 | 4 · -0,59 | 2 · +0,55 | -2,66 | -3,00 | +3,05 |
| 14.11-10.12 | cut among base trades | 7 of 24 = 29,2 % of trades; stops 1 of 4 = 25,0 % (enrichment 0,86); removed non-stop Σ -0,04 %; freed-slot Σ +0,00 %; random cut of the same 157 rows: Δ ≥ pool in 19 % of 2000 (random mean +1,47, 5–95 % [-0,88; +4,58]) | | | | | |

Key metrics K0N, whole window 2025-08-01 … 2026-12-10:

| set | trades | win rate % | stops a month | worst month % | months ≥ 3 % | перехай, days | pp a month |
|---|---|---|---|---|---|---|---|
| everything | 639 | 53,5 | 2,82 | -5,88 | 8 of 17 | 48 | +2,76 |
| pool kept | 488 | 56,4 | 2,08 | -3,09 | 7 of 17 | 61 | +2,84 |
| only the excluded (opposite) | 157 | 45,9 | 0,73 | -2,87 | 1 of 17 | 298 | +0,08 |

### K5N — 552 rows, base 545 trades; the pool drops 121 rows (21.9 %), keeps 428 trades (base 545); the complement alone 121 trades

| period | set | trades | stops n · Σ | small n · Σ | wins n · Σ | net % | pp a month | Δ pp a month |
|---|---|---|---|---|---|---|---|---|
| 2025 | everything | 220 | 17 · -24,54 | 88 · -11,23 | 115 · +55,00 | +19,23 | +3,82 |  | |
| 2025 | pool kept | 173 | 10 · -15,48 | 65 · -8,08 | 98 · +48,31 | +24,75 | +4,92 | +1,10 |
| 2025 | only the excluded (opposite) | 50 | 7 · -9,06 | 24 · -3,33 | 19 · +6,83 | -5,56 | -1,11 | -4,93 |
| 2025 | cut among base trades | 48 of 220 = 21,8 % of trades; stops 7 of 17 = 41,2 % (enrichment 1,89); removed non-stop Σ +3,57 %; freed-slot Σ +0,04 %; random cut of the same 121 rows: Δ ≥ pool in 1 % of 2000 (random mean -0,83, 5–95 % [-2,20; +0,48]) | | | | | |
| 2026 | everything | 325 | 16 · -25,38 | 120 · -14,35 | 189 · +81,07 | +41,35 | +3,68 |  | |
| 2026 | pool kept | 255 | 15 · -24,07 | 87 · -10,59 | 153 · +66,39 | +31,73 | +2,82 | -0,86 |
| 2026 | only the excluded (opposite) | 71 | 1 · -1,30 | 33 · -3,76 | 37 · +16,45 | +11,38 | +1,01 | -2,67 |
| 2026 | cut among base trades | 71 of 325 = 21,8 % of trades; stops 1 of 16 = 6,2 % (enrichment 0,29); removed non-stop Σ +12,68 %; freed-slot Σ +1,77 %; random cut of the same 121 rows: Δ ≥ pool in 57 % of 2000 (random mean -0,78, 5–95 % [-1,48; -0,12]) | | | | | |
| 14.11-10.12 | everything | 17 | 1 · -1,26 | 10 · -1,24 | 6 · +1,46 | -1,03 | -1,25 |  | |
| 14.11-10.12 | pool kept | 12 | 1 · -1,26 | 7 · -0,75 | 4 · +0,92 | -1,10 | -1,33 | -0,08 |
| 14.11-10.12 | only the excluded (opposite) | 5 | 0 · +0,00 | 3 · -0,48 | 2 · +0,55 | +0,07 | +0,08 | +1,33 |
| 14.11-10.12 | cut among base trades | 5 of 17 = 29,4 % of trades; stops 0 of 1 = 0,0 % (enrichment 0,00); removed non-stop Σ +0,07 %; freed-slot Σ -0,00 %; random cut of the same 121 rows: Δ ≥ pool in 64 % of 2000 (random mean +0,26, 5–95 % [-0,65; +1,76]) | | | | | |

Key metrics K5N, whole window 2025-08-01 … 2026-12-08:

| set | trades | win rate % | stops a month | worst month % | months ≥ 3 % | перехай, days | pp a month |
|---|---|---|---|---|---|---|---|
| everything | 545 | 55,8 | 2,03 | -1,96 | 11 of 17 | 40 | +3,72 |
| pool kept | 428 | 58,6 | 1,54 | -1,49 | 9 of 17 | 50 | +3,47 |
| only the excluded (opposite) | 121 | 46,3 | 0,49 | -3,65 | 0 of 17 | 298 | +0,36 |


## Pool A2 — kinds: liq30 Q1 + vol30 Q3 + age 90-179 + pre24 Q3

### K0N — 650 rows, base 639 trades; the pool drops 433 rows (66.6 %), keeps 213 trades (base 639); the complement alone 430 trades

| period | set | trades | stops n · Σ | small n · Σ | wins n · Σ | net % | pp a month | Δ pp a month |
|---|---|---|---|---|---|---|---|---|
| 2025 | everything | 247 | 20 · -29,60 | 99 · -12,53 | 128 · +57,39 | +15,26 | +3,03 |  | |
| 2025 | pool kept | 107 | 8 · -11,51 | 35 · -4,18 | 64 · +30,57 | +14,88 | +2,96 | -0,07 |
| 2025 | only the excluded (opposite) | 144 | 12 · -18,09 | 65 · -8,50 | 67 · +27,63 | +1,04 | +0,21 | -2,83 |
| 2025 | cut among base trades | 143 of 247 = 57,9 % of trades; stops 12 of 20 = 60,0 % (enrichment 1,04); removed non-stop Σ +18,46 %; freed-slot Σ -0,01 %; random cut of the same 433 rows: Δ ≥ pool in 4 % of 2000 (random mean -1,95, 5–95 % [-3,63; -0,22]) | | | | | |
| 2026 | everything | 392 | 26 · -42,05 | 152 · -18,34 | 214 · +90,25 | +29,85 | +2,64 |  | |
| 2026 | pool kept | 106 | 11 · -20,20 | 38 · -3,97 | 57 · +25,77 | +1,61 | +0,14 | -2,50 |
| 2026 | only the excluded (opposite) | 286 | 15 · -21,86 | 114 · -14,37 | 157 · +64,47 | +28,24 | +2,50 | -0,14 |
| 2026 | cut among base trades | 286 of 392 = 73,0 % of trades; stops 15 of 26 = 57,7 % (enrichment 0,79); removed non-stop Σ +50,10 %; freed-slot Σ -0,00 %; random cut of the same 433 rows: Δ ≥ pool in 91 % of 2000 (random mean -1,74, 5–95 % [-2,67; -0,83]) | | | | | |
| 14.11-10.12 | everything | 24 | 4 · -6,35 | 12 · -1,36 | 8 · +2,35 | -5,36 | -6,05 |  | |
| 14.11-10.12 | pool kept | 6 | 1 · -1,26 | 4 · -0,26 | 1 · +0,10 | -1,41 | -1,59 | +4,45 |
| 14.11-10.12 | only the excluded (opposite) | 18 | 3 · -5,09 | 8 · -1,10 | 7 · +2,25 | -3,95 | -4,45 | +1,59 |
| 14.11-10.12 | cut among base trades | 18 of 24 = 75,0 % of trades; stops 3 of 4 = 75,0 % (enrichment 1,00); removed non-stop Σ +1,14 %; freed-slot Σ +0,00 %; random cut of the same 433 rows: Δ ≥ pool in 45 % of 2000 (random mean +4,00, 5–95 % [+0,72; +6,76]) | | | | | |

Key metrics K0N, whole window 2025-08-01 … 2026-12-10:

| set | trades | win rate % | stops a month | worst month % | months ≥ 3 % | перехай, days | pp a month |
|---|---|---|---|---|---|---|---|
| everything | 639 | 53,5 | 2,82 | -5,88 | 8 of 17 | 48 | +2,76 |
| pool kept | 213 | 56,8 | 1,16 | -3,61 | 3 of 17 | 214 | +1,01 |
| only the excluded (opposite) | 430 | 52,1 | 1,65 | -4,55 | 6 of 17 | 129 | +1,79 |

### K5N — 552 rows, base 545 trades; the pool drops 368 rows (66.7 %), keeps 182 trades (base 545); the complement alone 365 trades

| period | set | trades | stops n · Σ | small n · Σ | wins n · Σ | net % | pp a month | Δ pp a month |
|---|---|---|---|---|---|---|---|---|
| 2025 | everything | 220 | 17 · -24,54 | 88 · -11,23 | 115 · +55,00 | +19,23 | +3,82 |  | |
| 2025 | pool kept | 97 | 7 · -10,21 | 31 · -3,62 | 59 · +31,38 | +17,55 | +3,49 | -0,33 |
| 2025 | only the excluded (opposite) | 125 | 10 · -14,33 | 58 · -7,76 | 57 · +23,66 | +1,57 | +0,31 | -3,51 |
| 2025 | cut among base trades | 125 of 220 = 56,8 % of trades; stops 10 of 17 = 58,8 % (enrichment 1,04); removed non-stop Σ +15,90 %; freed-slot Σ -0,11 %; random cut of the same 368 rows: Δ ≥ pool in 1 % of 2000 (random mean -2,53, 5–95 % [-4,05; -0,97]) | | | | | |
| 2026 | everything | 325 | 16 · -25,38 | 120 · -14,35 | 189 · +81,07 | +41,35 | +3,68 |  | |
| 2026 | pool kept | 85 | 9 · -16,35 | 27 · -2,65 | 49 · +22,20 | +3,21 | +0,29 | -3,39 |
| 2026 | only the excluded (opposite) | 240 | 7 · -9,03 | 93 · -11,70 | 140 · +58,87 | +38,13 | +3,39 | -0,29 |
| 2026 | cut among base trades | 240 of 325 = 73,8 % of trades; stops 7 of 16 = 43,8 % (enrichment 0,59); removed non-stop Σ +47,16 %; freed-slot Σ -0,00 %; random cut of the same 368 rows: Δ ≥ pool in 97 % of 2000 (random mean -2,43, 5–95 % [-3,24; -1,62]) | | | | | |
| 14.11-10.12 | everything | 17 | 1 · -1,26 | 10 · -1,24 | 6 · +1,46 | -1,03 | -1,25 |  | |
| 14.11-10.12 | pool kept | 4 | 1 · -1,26 | 3 · -0,24 | 0 · +0,00 | -1,50 | -1,82 | -0,57 |
| 14.11-10.12 | only the excluded (opposite) | 13 | 0 · +0,00 | 7 · -1,00 | 6 · +1,46 | +0,47 | +0,57 | +1,82 |
| 14.11-10.12 | cut among base trades | 13 of 17 = 76,5 % of trades; stops 0 of 1 = 0,0 % (enrichment 0,00); removed non-stop Σ +0,47 %; freed-slot Σ -0,00 %; random cut of the same 368 rows: Δ ≥ pool in 94 % of 2000 (random mean +0,84, 5–95 % [-0,62; +2,00]) | | | | | |

Key metrics K5N, whole window 2025-08-01 … 2026-12-08:

| set | trades | win rate % | stops a month | worst month % | months ≥ 3 % | перехай, days | pp a month |
|---|---|---|---|---|---|---|---|
| everything | 545 | 55,8 | 2,03 | -1,96 | 11 of 17 | 40 | +3,72 |
| pool kept | 182 | 59,3 | 0,98 | -2,35 | 4 of 17 | 212 | +1,28 |
| only the excluded (opposite) | 365 | 54,0 | 1,05 | -1,45 | 8 of 17 | 91 | +2,44 |


## Pool R1 — ≥ 1 stop of the coin in the last 92 days

### K0N — 650 rows, base 639 trades; the pool drops 34 rows (5.2 %), keeps 606 trades (base 639); the complement alone 34 trades

| period | set | trades | stops n · Σ | small n · Σ | wins n · Σ | net % | pp a month | Δ pp a month |
|---|---|---|---|---|---|---|---|---|
| 2025 | everything | 247 | 20 · -29,60 | 99 · -12,53 | 128 · +57,39 | +15,26 | +3,03 |  | |
| 2025 | pool kept | 231 | 20 · -29,60 | 90 · -11,85 | 121 · +51,51 | +10,05 | +2,00 | -1,03 |
| 2025 | only the excluded (opposite) | 17 | 0 · +0,00 | 9 · -0,68 | 8 · +6,40 | +5,72 | +1,14 | -1,90 |
| 2025 | cut among base trades | 17 of 247 = 6,9 % of trades; stops 0 of 20 = 0,0 % (enrichment 0,00); removed non-stop Σ +5,72 %; freed-slot Σ +0,52 %; random cut of the same 34 rows: Δ ≥ pool in 97 % of 2000 (random mean -0,13, 5–95 % [-0,93; +0,65]) | | | | | |
| 2026 | everything | 392 | 26 · -42,05 | 152 · -18,34 | 214 · +90,25 | +29,85 | +2,64 |  | |
| 2026 | pool kept | 375 | 26 · -42,05 | 142 · -17,71 | 207 · +84,88 | +25,11 | +2,22 | -0,42 |
| 2026 | only the excluded (opposite) | 17 | 0 · +0,00 | 10 · -0,63 | 7 · +5,37 | +4,74 | +0,42 | -2,22 |
| 2026 | cut among base trades | 17 of 392 = 4,3 % of trades; stops 0 of 26 = 0,0 % (enrichment 0,00); removed non-stop Σ +4,74 %; freed-slot Σ +0,00 %; random cut of the same 34 rows: Δ ≥ pool in 89 % of 2000 (random mean -0,12, 5–95 % [-0,55; +0,30]) | | | | | |
| 14.11-10.12 | everything | 24 | 4 · -6,35 | 12 · -1,36 | 8 · +2,35 | -5,36 | -6,05 |  | |
| 14.11-10.12 | pool kept | 24 | 4 · -6,35 | 12 · -1,36 | 8 · +2,35 | -5,36 | -6,05 | +0,00 |
| 14.11-10.12 | only the excluded (opposite) | 0 | 0 · +0,00 | 0 · +0,00 | 0 · +0,00 | +0,00 | +0,00 | +6,05 |
| 14.11-10.12 | cut among base trades | 0 of 24 = 0,0 % of trades; stops 0 of 4 = 0,0 % (enrichment —); removed non-stop Σ +0,00 %; freed-slot Σ +0,00 %; random cut of the same 34 rows: Δ ≥ pool in 75 % of 2000 (random mean +0,29, 5–95 % [-0,62; +1,99]) | | | | | |

Key metrics K0N, whole window 2025-08-01 … 2026-12-10:

| set | trades | win rate % | stops a month | worst month % | months ≥ 3 % | перехай, days | pp a month |
|---|---|---|---|---|---|---|---|
| everything | 639 | 53,5 | 2,82 | -5,88 | 8 of 17 | 48 | +2,76 |
| pool kept | 606 | 54,1 | 2,82 | -5,88 | 8 of 17 | 74 | +2,15 |
| only the excluded (opposite) | 34 | 44,1 | 0,00 | -0,20 | 2 of 17 | 109 | +0,64 |

### K5N — 552 rows, base 545 trades; the pool drops 29 rows (5.3 %), keeps 517 trades (base 545); the complement alone 29 trades

| period | set | trades | stops n · Σ | small n · Σ | wins n · Σ | net % | pp a month | Δ pp a month |
|---|---|---|---|---|---|---|---|---|
| 2025 | everything | 220 | 17 · -24,54 | 88 · -11,23 | 115 · +55,00 | +19,23 | +3,82 |  | |
| 2025 | pool kept | 206 | 17 · -24,54 | 80 · -10,66 | 109 · +49,35 | +14,15 | +2,82 | -1,01 |
| 2025 | only the excluded (opposite) | 15 | 0 · +0,00 | 8 · -0,57 | 7 · +6,17 | +5,59 | +1,11 | -2,71 |
| 2025 | cut among base trades | 15 of 220 = 6,8 % of trades; stops 0 of 17 = 0,0 % (enrichment 0,00); removed non-stop Σ +5,59 %; freed-slot Σ +0,52 %; random cut of the same 29 rows: Δ ≥ pool in 96 % of 2000 (random mean -0,19, 5–95 % [-0,98; +0,57]) | | | | | |
| 2026 | everything | 325 | 16 · -25,38 | 120 · -14,35 | 189 · +81,07 | +41,35 | +3,68 |  | |
| 2026 | pool kept | 311 | 16 · -25,38 | 113 · -13,85 | 182 · +75,70 | +36,47 | +3,25 | -0,43 |
| 2026 | only the excluded (opposite) | 14 | 0 · +0,00 | 7 · -0,50 | 7 · +5,37 | +4,87 | +0,43 | -3,25 |
| 2026 | cut among base trades | 14 of 325 = 4,3 % of trades; stops 0 of 16 = 0,0 % (enrichment 0,00); removed non-stop Σ +4,87 %; freed-slot Σ +0,00 %; random cut of the same 29 rows: Δ ≥ pool in 88 % of 2000 (random mean -0,18, 5–95 % [-0,55; +0,19]) | | | | | |
| 14.11-10.12 | everything | 17 | 1 · -1,26 | 10 · -1,24 | 6 · +1,46 | -1,03 | -1,25 |  | |
| 14.11-10.12 | pool kept | 17 | 1 · -1,26 | 10 · -1,24 | 6 · +1,46 | -1,03 | -1,25 | +0,00 |
| 14.11-10.12 | only the excluded (opposite) | 0 | 0 · +0,00 | 0 · +0,00 | 0 · +0,00 | +0,00 | +0,00 | +1,25 |
| 14.11-10.12 | cut among base trades | 0 of 17 = 0,0 % of trades; stops 0 of 1 = 0,0 % (enrichment —); removed non-stop Σ +0,00 %; freed-slot Σ +0,00 %; random cut of the same 29 rows: Δ ≥ pool in 75 % of 2000 (random mean +0,07, 5–95 % [-0,38; +1,17]) | | | | | |

Key metrics K5N, whole window 2025-08-01 … 2026-12-08:

| set | trades | win rate % | stops a month | worst month % | months ≥ 3 % | перехай, days | pp a month |
|---|---|---|---|---|---|---|---|
| everything | 545 | 55,8 | 2,03 | -1,96 | 11 of 17 | 40 | +3,72 |
| pool kept | 517 | 56,3 | 2,03 | -1,76 | 10 of 17 | 35 | +3,11 |
| only the excluded (opposite) | 29 | 48,3 | 0,00 | -0,20 | 2 of 17 | 109 | +0,64 |


## Pool R2 — ≥ 1 stop of the coin in the last 365 days

### K0N — 650 rows, base 639 trades; the pool drops 54 rows (8.3 %), keeps 586 trades (base 639); the complement alone 54 trades

| period | set | trades | stops n · Σ | small n · Σ | wins n · Σ | net % | pp a month | Δ pp a month |
|---|---|---|---|---|---|---|---|---|
| 2025 | everything | 247 | 20 · -29,60 | 99 · -12,53 | 128 · +57,39 | +15,26 | +3,03 |  | |
| 2025 | pool kept | 231 | 20 · -29,60 | 90 · -11,85 | 121 · +51,51 | +10,05 | +2,00 | -1,03 |
| 2025 | only the excluded (opposite) | 17 | 0 · +0,00 | 9 · -0,68 | 8 · +6,40 | +5,72 | +1,14 | -1,90 |
| 2025 | cut among base trades | 17 of 247 = 6,9 % of trades; stops 0 of 20 = 0,0 % (enrichment 0,00); removed non-stop Σ +5,72 %; freed-slot Σ +0,52 %; random cut of the same 54 rows: Δ ≥ pool in 91 % of 2000 (random mean -0,23, 5–95 % [-1,21; +0,73]) | | | | | |
| 2026 | everything | 392 | 26 · -42,05 | 152 · -18,34 | 214 · +90,25 | +29,85 | +2,64 |  | |
| 2026 | pool kept | 355 | 26 · -42,05 | 137 · -17,26 | 192 · +78,87 | +19,56 | +1,73 | -0,91 |
| 2026 | only the excluded (opposite) | 37 | 0 · +0,00 | 15 · -1,08 | 22 · +11,37 | +10,29 | +0,91 | -1,73 |
| 2026 | cut among base trades | 37 of 392 = 9,4 % of trades; stops 0 of 26 = 0,0 % (enrichment 0,00); removed non-stop Σ +10,29 %; freed-slot Σ +0,00 %; random cut of the same 54 rows: Δ ≥ pool in 99 % of 2000 (random mean -0,21, 5–95 % [-0,74; +0,34]) | | | | | |
| 14.11-10.12 | everything | 24 | 4 · -6,35 | 12 · -1,36 | 8 · +2,35 | -5,36 | -6,05 |  | |
| 14.11-10.12 | pool kept | 24 | 4 · -6,35 | 12 · -1,36 | 8 · +2,35 | -5,36 | -6,05 | +0,00 |
| 14.11-10.12 | only the excluded (opposite) | 0 | 0 · +0,00 | 0 · +0,00 | 0 · +0,00 | +0,00 | +0,00 | +6,05 |
| 14.11-10.12 | cut among base trades | 0 of 24 = 0,0 % of trades; stops 0 of 4 = 0,0 % (enrichment —); removed non-stop Σ +0,00 %; freed-slot Σ +0,00 %; random cut of the same 54 rows: Δ ≥ pool in 69 % of 2000 (random mean +0,53, 5–95 % [-0,73; +2,95]) | | | | | |

Key metrics K0N, whole window 2025-08-01 … 2026-12-10:

| set | trades | win rate % | stops a month | worst month % | months ≥ 3 % | перехай, days | pp a month |
|---|---|---|---|---|---|---|---|
| everything | 639 | 53,5 | 2,82 | -5,88 | 8 of 17 | 48 | +2,76 |
| pool kept | 586 | 53,4 | 2,82 | -5,88 | 7 of 17 | 100 | +1,81 |
| only the excluded (opposite) | 54 | 55,6 | 0,00 | -0,20 | 2 of 17 | 45 | +0,98 |

### K5N — 552 rows, base 545 trades; the pool drops 39 rows (7.1 %), keeps 507 trades (base 545); the complement alone 39 trades

| period | set | trades | stops n · Σ | small n · Σ | wins n · Σ | net % | pp a month | Δ pp a month |
|---|---|---|---|---|---|---|---|---|
| 2025 | everything | 220 | 17 · -24,54 | 88 · -11,23 | 115 · +55,00 | +19,23 | +3,82 |  | |
| 2025 | pool kept | 206 | 17 · -24,54 | 80 · -10,66 | 109 · +49,35 | +14,15 | +2,82 | -1,01 |
| 2025 | only the excluded (opposite) | 15 | 0 · +0,00 | 8 · -0,57 | 7 · +6,17 | +5,59 | +1,11 | -2,71 |
| 2025 | cut among base trades | 15 of 220 = 6,8 % of trades; stops 0 of 17 = 0,0 % (enrichment 0,00); removed non-stop Σ +5,59 %; freed-slot Σ +0,52 %; random cut of the same 39 rows: Δ ≥ pool in 93 % of 2000 (random mean -0,25, 5–95 % [-1,12; +0,58]) | | | | | |
| 2026 | everything | 325 | 16 · -25,38 | 120 · -14,35 | 189 · +81,07 | +41,35 | +3,68 |  | |
| 2026 | pool kept | 301 | 16 · -25,38 | 110 · -13,65 | 175 · +72,70 | +33,68 | +3,00 | -0,68 |
| 2026 | only the excluded (opposite) | 24 | 0 · +0,00 | 10 · -0,70 | 14 · +8,37 | +7,67 | +0,68 | -3,00 |
| 2026 | cut among base trades | 24 of 325 = 7,4 % of trades; stops 0 of 16 = 0,0 % (enrichment 0,00); removed non-stop Σ +7,67 %; freed-slot Σ +0,00 %; random cut of the same 39 rows: Δ ≥ pool in 96 % of 2000 (random mean -0,24, 5–95 % [-0,65; +0,17]) | | | | | |
| 14.11-10.12 | everything | 17 | 1 · -1,26 | 10 · -1,24 | 6 · +1,46 | -1,03 | -1,25 |  | |
| 14.11-10.12 | pool kept | 17 | 1 · -1,26 | 10 · -1,24 | 6 · +1,46 | -1,03 | -1,25 | +0,00 |
| 14.11-10.12 | only the excluded (opposite) | 0 | 0 · +0,00 | 0 · +0,00 | 0 · +0,00 | +0,00 | +0,00 | +1,25 |
| 14.11-10.12 | cut among base trades | 0 of 17 = 0,0 % of trades; stops 0 of 1 = 0,0 % (enrichment —); removed non-stop Σ +0,00 %; freed-slot Σ +0,00 %; random cut of the same 39 rows: Δ ≥ pool in 69 % of 2000 (random mean +0,08, 5–95 % [-0,42; +1,40]) | | | | | |

Key metrics K5N, whole window 2025-08-01 … 2026-12-08:

| set | trades | win rate % | stops a month | worst month % | months ≥ 3 % | перехай, days | pp a month |
|---|---|---|---|---|---|---|---|
| everything | 545 | 55,8 | 2,03 | -1,96 | 11 of 17 | 40 | +3,72 |
| pool kept | 507 | 56,0 | 2,03 | -1,76 | 9 of 17 | 36 | +2,94 |
| only the excluded (opposite) | 39 | 53,8 | 0,00 | -0,20 | 2 of 17 | 107 | +0,82 |


## Pool R3 — coin's own record of the last 183 days: ≥ 2 earlier rows and Σ % < 0

### K0N — 650 rows, base 639 trades; the pool drops 50 rows (7.7 %), keeps 590 trades (base 639); the complement alone 50 trades

| period | set | trades | stops n · Σ | small n · Σ | wins n · Σ | net % | pp a month | Δ pp a month |
|---|---|---|---|---|---|---|---|---|
| 2025 | everything | 247 | 20 · -29,60 | 99 · -12,53 | 128 · +57,39 | +15,26 | +3,03 |  | |
| 2025 | pool kept | 228 | 19 · -28,30 | 88 · -11,14 | 121 · +50,48 | +11,04 | +2,20 | -0,84 |
| 2025 | only the excluded (opposite) | 20 | 1 · -1,30 | 11 · -1,39 | 8 · +7,43 | +4,74 | +0,94 | -2,09 |
| 2025 | cut among base trades | 20 of 247 = 8,1 % of trades; stops 1 of 20 = 5,0 % (enrichment 0,62); removed non-stop Σ +6,04 %; freed-slot Σ +0,52 %; random cut of the same 50 rows: Δ ≥ pool in 88 % of 2000 (random mean -0,20, 5–95 % [-1,07; +0,71]) | | | | | |
| 2026 | everything | 392 | 26 · -42,05 | 152 · -18,34 | 214 · +90,25 | +29,85 | +2,64 |  | |
| 2026 | pool kept | 362 | 25 · -40,76 | 140 · -16,92 | 197 · +83,21 | +25,53 | +2,26 | -0,38 |
| 2026 | only the excluded (opposite) | 30 | 1 · -1,29 | 12 · -1,42 | 17 · +7,03 | +4,32 | +0,38 | -2,26 |
| 2026 | cut among base trades | 30 of 392 = 7,7 % of trades; stops 1 of 26 = 3,8 % (enrichment 0,50); removed non-stop Σ +5,61 %; freed-slot Σ +0,00 %; random cut of the same 50 rows: Δ ≥ pool in 73 % of 2000 (random mean -0,20, 5–95 % [-0,74; +0,32]) | | | | | |
| 14.11-10.12 | everything | 24 | 4 · -6,35 | 12 · -1,36 | 8 · +2,35 | -5,36 | -6,05 |  | |
| 14.11-10.12 | pool kept | 23 | 4 · -6,35 | 11 · -1,13 | 8 · +2,35 | -5,13 | -5,78 | +0,26 |
| 14.11-10.12 | only the excluded (opposite) | 1 | 0 · +0,00 | 1 · -0,23 | 0 · +0,00 | -0,23 | -0,26 | +5,78 |
| 14.11-10.12 | cut among base trades | 1 of 24 = 4,2 % of trades; stops 0 of 4 = 0,0 % (enrichment 0,00); removed non-stop Σ -0,23 %; freed-slot Σ +0,00 %; random cut of the same 50 rows: Δ ≥ pool in 32 % of 2000 (random mean +0,43, 5–95 % [-0,76; +2,90]) | | | | | |

Key metrics K0N, whole window 2025-08-01 … 2026-12-10:

| set | trades | win rate % | stops a month | worst month % | months ≥ 3 % | перехай, days | pp a month |
|---|---|---|---|---|---|---|---|
| everything | 639 | 53,5 | 2,82 | -5,88 | 8 of 17 | 48 | +2,76 |
| pool kept | 590 | 53,9 | 2,69 | -5,88 | 7 of 17 | 53 | +2,24 |
| only the excluded (opposite) | 50 | 50,0 | 0,12 | -0,05 | 0 of 17 | 89 | +0,55 |

### K5N — 552 rows, base 545 trades; the pool drops 36 rows (6.5 %), keeps 510 trades (base 545); the complement alone 36 trades

| period | set | trades | stops n · Σ | small n · Σ | wins n · Σ | net % | pp a month | Δ pp a month |
|---|---|---|---|---|---|---|---|---|
| 2025 | everything | 220 | 17 · -24,54 | 88 · -11,23 | 115 · +55,00 | +19,23 | +3,82 |  | |
| 2025 | pool kept | 204 | 16 · -23,23 | 78 · -10,08 | 110 · +48,96 | +15,65 | +3,11 | -0,71 |
| 2025 | only the excluded (opposite) | 17 | 1 · -1,30 | 10 · -1,15 | 6 · +6,56 | +4,10 | +0,82 | -3,01 |
| 2025 | cut among base trades | 17 of 220 = 7,7 % of trades; stops 1 of 17 = 5,9 % (enrichment 0,76); removed non-stop Σ +5,40 %; freed-slot Σ +0,52 %; random cut of the same 36 rows: Δ ≥ pool in 84 % of 2000 (random mean -0,24, 5–95 % [-1,09; +0,55]) | | | | | |
| 2026 | everything | 325 | 16 · -25,38 | 120 · -14,35 | 189 · +81,07 | +41,35 | +3,68 |  | |
| 2026 | pool kept | 306 | 16 · -25,38 | 113 · -13,71 | 177 · +74,43 | +35,34 | +3,15 | -0,53 |
| 2026 | only the excluded (opposite) | 19 | 0 · +0,00 | 7 · -0,64 | 12 · +6,64 | +6,01 | +0,53 | -3,15 |
| 2026 | cut among base trades | 19 of 325 = 5,8 % of trades; stops 0 of 16 = 0,0 % (enrichment 0,00); removed non-stop Σ +6,01 %; freed-slot Σ +0,00 %; random cut of the same 36 rows: Δ ≥ pool in 88 % of 2000 (random mean -0,24, 5–95 % [-0,67; +0,18]) | | | | | |
| 14.11-10.12 | everything | 17 | 1 · -1,26 | 10 · -1,24 | 6 · +1,46 | -1,03 | -1,25 |  | |
| 14.11-10.12 | pool kept | 17 | 1 · -1,26 | 10 · -1,24 | 6 · +1,46 | -1,03 | -1,25 | +0,00 |
| 14.11-10.12 | only the excluded (opposite) | 0 | 0 · +0,00 | 0 · +0,00 | 0 · +0,00 | +0,00 | +0,00 | +1,25 |
| 14.11-10.12 | cut among base trades | 0 of 17 = 0,0 % of trades; stops 0 of 1 = 0,0 % (enrichment —); removed non-stop Σ +0,00 %; freed-slot Σ +0,00 %; random cut of the same 36 rows: Δ ≥ pool in 69 % of 2000 (random mean +0,08, 5–95 % [-0,42; +1,43]) | | | | | |

Key metrics K5N, whole window 2025-08-01 … 2026-12-08:

| set | trades | win rate % | stops a month | worst month % | months ≥ 3 % | перехай, days | pp a month |
|---|---|---|---|---|---|---|---|
| everything | 545 | 55,8 | 2,03 | -1,96 | 11 of 17 | 40 | +3,72 |
| pool kept | 510 | 56,3 | 1,97 | -1,91 | 9 of 17 | 36 | +3,14 |
| only the excluded (opposite) | 36 | 50,0 | 0,06 | -0,20 | 0 of 17 | 88 | +0,62 |


## Verdicts by the rule of PS-1370

| pool | Δ K0N 2025 | Δ K0N 2026 | Δ K5N 2025 | Δ K5N 2026 | Δ K0N 14.11–10.12 | random p K0N 2025 / 2026 | enrichment K0N 2025 / 2026 | verdict |
|---|---|---|---|---|---|---|---|---|
| A1 | +0,97 | -0,32 | +1,10 | -0,86 | +3,00 | 0,03 / 0,29 | 1,62 / 0,65 | does not work (2025 in-sample) |
| A2 | -0,07 | -2,50 | -0,33 | -3,39 | +4,45 | 0,04 / 0,91 | 1,04 / 0,79 | does not work (2025 in-sample) |
| R1 | -1,03 | -0,42 | -1,01 | -0,43 | +0,00 | 0,97 / 0,89 | 0,00 / 0,00 | does not work |
| R2 | -1,03 | -0,91 | -1,01 | -0,68 | +0,00 | 0,91 / 0,99 | 0,00 / 0,00 | does not work |
| R3 | -0,84 | -0,38 | -0,71 | -0,53 | +0,26 | 0,88 / 0,73 | 0,62 / 0,50 | does not work |

