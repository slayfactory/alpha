# TK-1024 — risk:reward of the wide-stop cells (descriptive count on stored trade files, no engine run; measured, seen data)

Units: % of the deposit at position = deposit, no leverage (trade P&L net of fee, slip 1 bp, funding; engine fill line); entries 01.08.2025–13.11.2026, 2025 = 5 months, 2026 = 11 months; first-come, one position (the TK-1024 reader `tools/p42/tk1024/lib.py`). S = stop % of the entry price, M = take-ladder scale (8 takes from M×1 to M×5 NATR on 50 % of the lot, rest trailed). Pairs `a · b` = 2025 · 2026. Script `tools/p42/tk1024/rr.py`. Decimal comma as the card.


## K0N

### A. Planned R:R of the take ladder (take distance from the lot-0 entry fill, % of entry; R = distance / S; mean over trades of the period · max over trades)

| cell (S, M) | trades | take 1 dist % mean | take 1 R:R mean | take 1 R:R max | take 8 dist % mean | take 8 R:R mean | take 8 R:R max (symbol, entry day) | mean of 8 takes R:R mean | stop dist % mean (check = S) |
|---|---|---|---|---|---|---|---|---|---|
| x_e25_cn (S 2,5, M 1) | 247 · 368 | 0,58 · 0,62 | 0,23 · 0,25 | 1,61 · 1,33 | 2,91 · 3,12 | 1,16 · 1,25 | 8,04 · 6,66 (BASUSDT 2025-10-23 · IDOLUSDT 2026-07-23) | 0,70 · 0,75 | 2,50 · 2,50 |
| cn_s4p0_m2 (S 4,0, M 2) | 244 · 368 | 1,17 · 1,25 | 0,29 · 0,31 | 2,01 · 1,67 | 5,83 · 6,25 | 1,46 · 1,56 | 10,05 · 8,33 (BASUSDT 2025-10-23 · IDOLUSDT 2026-07-23) | 0,87 · 0,94 | 4,00 · 4,00 |
| cn_s5p0_m2 (S 5,0, M 2) | 242 · 368 | 1,16 · 1,25 | 0,23 · 0,25 | 1,61 · 1,33 | 5,82 · 6,25 | 1,16 · 1,25 | 8,04 · 6,66 (BASUSDT 2025-10-23 · IDOLUSDT 2026-07-23) | 0,70 · 0,75 | 5,00 · 5,00 |
| cn_s6p0_m2 (S 6,0, M 2) | 241 · 367 | 1,16 · 1,25 | 0,19 · 0,21 | 1,34 · 1,11 | 5,82 · 6,25 | 0,97 · 1,04 | 6,70 · 5,55 (BASUSDT 2025-10-23 · IDOLUSDT 2026-07-23) | 0,58 · 0,63 | 6,00 · 6,00 |
| cn_s8p0_m2 (S 8,0, M 2) | 238 · 367 | 1,16 · 1,25 | 0,15 · 0,16 | 1,00 · 0,83 | 5,82 · 6,25 | 0,73 · 0,78 | 5,02 · 4,16 (BASUSDT 2025-10-23 · IDOLUSDT 2026-07-23) | 0,44 · 0,47 | 8,00 · 8,00 |
| cn_s6p0_m3 (S 6,0, M 3) | 241 · 367 | 1,75 · 1,88 | 0,29 · 0,31 | 2,01 · 1,67 | 8,73 · 9,38 | 1,46 · 1,56 | 10,05 · 8,33 (BASUSDT 2025-10-23 · IDOLUSDT 2026-07-23) | 0,87 · 0,94 | 6,00 · 6,00 |
| cn_s6p0_m4 (S 6,0, M 4) | 241 · 367 | 2,33 · 2,50 | 0,39 · 0,42 | 2,68 · 2,22 | 11,64 · 12,51 | 1,94 · 2,08 | 13,39 · 11,10 (BASUSDT 2025-10-23 · IDOLUSDT 2026-07-23) | 1,16 · 1,25 | 6,00 · 6,00 |
| cn_s10p0_m2 (S 10,0, M 2) | 237 · 366 | 1,17 · 1,25 | 0,12 · 0,13 | 0,80 · 0,67 | 5,83 · 6,25 | 0,58 · 0,63 | 4,02 · 3,33 (BASUSDT 2025-10-23 · IDOLUSDT 2026-07-23) | 0,35 · 0,38 | 10,00 · 10,00 |

### B-2025. Realized, K0N 2025 (win = P&L > 0; loss = P&L ≤ 0 = stops + small minuses; R:R = avg win / abs(avg loss); break-even WR = 1 / (1 + R:R); R = trade P&L % / S)

| cell | trades | WR % | break-even WR % | WR − break-even pp | wins n · avg % | losses n · avg % | of them stops n · avg % | small minuses n · avg % | stops % of trades | realized R:R | avg win / abs(avg stop) | mean R | best trade R (symbol, entry day) | R ≥ 1 n (%) | R ≥ 2 n (%) | worst R |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| x_e25_cn | 247 | 51,8 | 44,1 | +7,7 | 128 · +0,45 | 119 · -0,35 | 20 · -1,48 | 99 · -0,13 | 8,1 | 1,27 | 0,30 | +0,025 | +1,46 R = +3,65 % (EVAAUSDT 2025-11-16) | 2 (0,8) | 0 (0,0) | -1,06 |
| cn_s4p0_m2 | 244 | 41,4 | 31,0 | +10,4 | 101 · +0,70 | 143 · -0,31 | 13 · -2,20 | 130 · -0,12 | 5,3 | 2,22 | 0,32 | +0,026 | +1,15 R = +4,62 % (EVAAUSDT 2025-11-16) | 1 (0,4) | 0 (0,0) | -1,03 |
| cn_s5p0_m2 | 242 | 41,7 | 30,0 | +11,8 | 101 · +0,69 | 141 · -0,30 | 9 · -2,83 | 132 · -0,12 | 3,7 | 2,34 | 0,25 | +0,023 | +0,92 R = +4,62 % (EVAAUSDT 2025-11-16) | 0 (0,0) | 0 (0,0) | -1,03 |
| cn_s6p0_m2 | 241 | 42,3 | 28,4 | +14,0 | 102 · +0,69 | 139 · -0,27 | 6 · -3,56 | 133 · -0,12 | 2,5 | 2,52 | 0,19 | +0,022 | +0,77 R = +4,62 % (EVAAUSDT 2025-11-16) | 0 (0,0) | 0 (0,0) | -1,03 |
| cn_s8p0_m2 | 238 | 42,4 | 28,2 | +14,2 | 101 · +0,69 | 137 · -0,27 | 4 · -5,10 | 133 · -0,13 | 1,7 | 2,55 | 0,14 | +0,017 | +0,58 R = +4,62 % (EVAAUSDT 2025-11-16) | 0 (0,0) | 0 (0,0) | -1,04 |
| cn_s6p0_m3 | 241 | 40,7 | 27,1 | +13,5 | 98 · +0,73 | 143 · -0,27 | 6 · -3,56 | 137 · -0,13 | 2,5 | 2,68 | 0,20 | +0,023 | +0,81 R = +4,86 % (EVAAUSDT 2025-11-16) | 0 (0,0) | 0 (0,0) | -1,03 |
| cn_s6p0_m4 | 241 | 40,7 | 27,2 | +13,5 | 98 · +0,73 | 143 · -0,27 | 6 · -3,56 | 137 · -0,13 | 2,5 | 2,68 | 0,20 | +0,022 | +0,84 R = +5,02 % (EVAAUSDT 2025-11-16) | 0 (0,0) | 0 (0,0) | -1,03 |
| cn_s10p0_m2 | 237 | 42,2 | 30,9 | +11,3 | 100 · +0,69 | 137 · -0,31 | 4 · -6,34 | 133 · -0,13 | 1,7 | 2,24 | 0,11 | +0,011 | +0,46 R = +4,62 % (EVAAUSDT 2025-11-16) | 0 (0,0) | 0 (0,0) | -1,02 |

### B-2026. Realized, K0N 2026 (win = P&L > 0; loss = P&L ≤ 0 = stops + small minuses; R:R = avg win / abs(avg loss); break-even WR = 1 / (1 + R:R); R = trade P&L % / S)

| cell | trades | WR % | break-even WR % | WR − break-even pp | wins n · avg % | losses n · avg % | of them stops n · avg % | small minuses n · avg % | stops % of trades | realized R:R | avg win / abs(avg stop) | mean R | best trade R (symbol, entry day) | R ≥ 1 n (%) | R ≥ 2 n (%) | worst R |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| x_e25_cn | 368 | 56,0 | 43,3 | +12,7 | 206 · +0,43 | 162 · -0,33 | 22 · -1,62 | 140 · -0,12 | 6,0 | 1,31 | 0,26 | +0,038 | +1,25 R = +3,13 % (GWEIUSDT 2026-07-26) | 1 (0,3) | 0 (0,0) | -1,22 |
| cn_s4p0_m2 | 368 | 44,0 | 29,2 | +14,8 | 162 · +0,62 | 206 · -0,26 | 12 · -2,29 | 194 · -0,13 | 3,3 | 2,43 | 0,27 | +0,033 | +0,86 R = +3,43 % (GWEIUSDT 2026-07-26) | 0 (0,0) | 0 (0,0) | -1,04 |
| cn_s5p0_m2 | 368 | 44,0 | 30,4 | +13,6 | 162 · +0,62 | 206 · -0,27 | 11 · -2,77 | 195 · -0,13 | 3,0 | 2,29 | 0,23 | +0,024 | +0,69 R = +3,43 % (GWEIUSDT 2026-07-26) | 0 (0,0) | 0 (0,0) | -0,99 |
| cn_s6p0_m2 | 367 | 44,4 | 28,3 | +16,1 | 163 · +0,62 | 204 · -0,25 | 8 · -3,06 | 196 · -0,13 | 2,2 | 2,54 | 0,20 | +0,023 | +0,57 R = +3,43 % (GWEIUSDT 2026-07-26) | 0 (0,0) | 0 (0,0) | -0,55 |
| cn_s8p0_m2 | 367 | 44,7 | 30,0 | +14,7 | 164 · +0,62 | 203 · -0,27 | 7 · -4,05 | 196 · -0,13 | 1,9 | 2,33 | 0,15 | +0,016 | +0,43 R = +3,43 % (GWEIUSDT 2026-07-26) | 0 (0,0) | 0 (0,0) | -0,53 |
| cn_s6p0_m3 | 367 | 44,1 | 28,2 | +15,9 | 162 · +0,62 | 205 · -0,24 | 8 · -3,06 | 197 · -0,13 | 2,2 | 2,55 | 0,20 | +0,023 | +0,59 R = +3,56 % (BULLAUSDT 2026-02-05) | 0 (0,0) | 0 (0,0) | -0,55 |
| cn_s6p0_m4 | 367 | 44,1 | 28,4 | +15,8 | 162 · +0,62 | 205 · -0,24 | 8 · -3,06 | 197 · -0,13 | 2,2 | 2,52 | 0,20 | +0,023 | +0,61 R = +3,66 % (BULLAUSDT 2026-02-05) | 0 (0,0) | 0 (0,0) | -0,55 |
| cn_s10p0_m2 | 366 | 44,8 | 28,8 | +16,0 | 164 · +0,62 | 202 · -0,25 | 5 · -4,96 | 197 · -0,13 | 1,4 | 2,48 | 0,13 | +0,014 | +0,34 R = +3,43 % (GWEIUSDT 2026-07-26) | 0 (0,0) | 0 (0,0) | -0,51 |

### C-K0N. Lot 2 and the stop in R (lot 2 = later limit e2; unfilled → a stop costs ≈ S/2 of the deposit; R_dep = P&L % / S, R_fill = P&L % / (S × share of the position filled)); `2025 · 2026`

| cell | trades | lot 2 filled n | Σ P&L % (n) | avg stop R_dep | avg stop R_fill | avg win R_dep | avg win R_fill |
|---|---|---|---|---|---|---|---|
| x_e25_cn | 247 · 368 | 143 · 210 | +15,3 · +35,2 | -0,59 · -0,65 | -1,03 · -1,10 | +0,18 · +0,17 | +0,22 · +0,22 |
| cn_s4p0_m2 | 244 · 368 | 143 · 213 | +25,5 · +48,1 | -0,55 · -0,57 | -1,02 · -1,06 | +0,17 · +0,16 | +0,21 · +0,20 |
| cn_s5p0_m2 | 242 · 368 | 143 · 214 | +28,1 · +44,9 | -0,57 · -0,55 | -1,02 · -1,02 | +0,14 · +0,12 | +0,16 · +0,16 |
| cn_s6p0_m2 | 241 · 367 | 144 · 216 | +32,4 · +51,5 | -0,59 · -0,51 | -1,01 · -1,02 | +0,11 · +0,10 | +0,14 · +0,13 |
| cn_s8p0_m2 | 238 · 367 | 143 · 216 | +32,7 · +47,9 | -0,64 · -0,51 | -1,02 · -1,01 | +0,09 · +0,08 | +0,10 · +0,10 |
| cn_s6p0_m3 | 241 · 367 | 144 · 216 | +32,6 · +50,7 | -0,59 · -0,51 | -1,01 · -1,02 | +0,12 · +0,10 | +0,14 · +0,13 |
| cn_s6p0_m4 | 241 · 367 | 144 · 216 | +32,5 · +49,8 | -0,59 · -0,51 | -1,01 · -1,02 | +0,12 · +0,10 | +0,14 · +0,13 |
| cn_s10p0_m2 | 237 · 366 | 142 · 215 | +26,8 · +51,2 | -0,63 · -0,50 | -1,01 · -0,99 | +0,07 · +0,06 | +0,08 · +0,08 |

### D-K0N. Both periods pooled (16 months, 2025 + 2026 trades together; means over trades; the first-number columns of the card are not changed)

| cell | trades | WR % | break-even WR % | realized R:R | avg win / abs(avg stop) | stops n (%) | planned take 1 R:R mean · max | planned take 8 R:R mean · max | planned mean-of-8 R:R mean | best trade R (symbol, entry day) | R ≥ 1 n | mean R | Σ P&L % 16 mo | avg stop % | stops that would erase Σ (arithmetic: Σ / abs(avg stop)) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| x_e25_cn | 615 | 54,3 | 43,7 | 1,29 | 0,28 | 42 (6,8) | 0,24 · 1,61 | 1,22 · 8,04 | 0,73 | +1,46 R = +3,65 % (EVAAUSDT 2025-11-16) | 3 | +0,033 | +50,5 | -1,55 | 32,5 |
| cn_s4p0_m2 | 612 | 43,0 | 30,1 | 2,33 | 0,29 | 25 (4,1) | 0,30 · 2,01 | 1,52 · 10,05 | 0,91 | +1,15 R = +4,62 % (EVAAUSDT 2025-11-16) | 1 | +0,030 | +73,6 | -2,24 | 32,9 |
| cn_s5p0_m2 | 610 | 43,1 | 30,3 | 2,30 | 0,23 | 20 (3,3) | 0,24 · 1,61 | 1,22 · 8,04 | 0,73 | +0,92 R = +4,62 % (EVAAUSDT 2025-11-16) | 0 | +0,024 | +73,1 | -2,80 | 26,1 |
| cn_s6p0_m2 | 608 | 43,6 | 28,4 | 2,53 | 0,20 | 14 (2,3) | 0,20 · 1,34 | 1,01 · 6,70 | 0,61 | +0,77 R = +4,62 % (EVAAUSDT 2025-11-16) | 0 | +0,023 | +83,8 | -3,27 | 25,6 |
| cn_s8p0_m2 | 605 | 43,8 | 29,3 | 2,41 | 0,15 | 11 (1,8) | 0,15 · 1,00 | 0,76 · 5,02 | 0,46 | +0,58 R = +4,62 % (EVAAUSDT 2025-11-16) | 0 | +0,017 | +80,6 | -4,43 | 18,2 |
| cn_s6p0_m3 | 608 | 42,8 | 27,8 | 2,59 | 0,20 | 14 (2,3) | 0,30 · 2,01 | 1,52 · 10,05 | 0,91 | +0,81 R = +4,86 % (EVAAUSDT 2025-11-16) | 0 | +0,023 | +83,3 | -3,27 | 25,5 |
| cn_s6p0_m4 | 608 | 42,8 | 28,0 | 2,58 | 0,20 | 14 (2,3) | 0,41 · 2,68 | 2,03 · 13,39 | 1,22 | +0,84 R = +5,02 % (EVAAUSDT 2025-11-16) | 0 | +0,023 | +82,3 | -3,27 | 25,2 |
| cn_s10p0_m2 | 603 | 43,8 | 29,8 | 2,36 | 0,12 | 9 (1,5) | 0,12 · 0,80 | 0,61 · 4,02 | 0,37 | +0,46 R = +4,62 % (EVAAUSDT 2025-11-16) | 0 | +0,013 | +78,0 | -5,58 | 14,0 |

## K5N

### A. Planned R:R of the take ladder (take distance from the lot-0 entry fill, % of entry; R = distance / S; mean over trades of the period · max over trades)

| cell (S, M) | trades | take 1 dist % mean | take 1 R:R mean | take 1 R:R max | take 8 dist % mean | take 8 R:R mean | take 8 R:R max (symbol, entry day) | mean of 8 takes R:R mean | stop dist % mean (check = S) |
|---|---|---|---|---|---|---|---|---|---|
| k5n_e25 (S 2,5, M 1) | 220 · 308 | 0,54 · 0,58 | 0,22 · 0,23 | 1,18 · 0,69 | 2,72 · 2,89 | 1,09 · 1,16 | 5,89 · 3,43 (BLESSUSDT 2025-10-16 · HOMEUSDT 2026-06-06) | 0,65 · 0,69 | 2,50 · 2,50 |
| k5_s4p0_m2 (S 4,0, M 2) | 220 · 308 | 1,09 · 1,16 | 0,27 · 0,29 | 1,47 · 0,86 | 5,44 · 5,79 | 1,36 · 1,45 | 7,36 · 4,29 (BLESSUSDT 2025-10-16 · HOMEUSDT 2026-06-06) | 0,82 · 0,87 | 4,00 · 4,00 |
| k5_s5p0_m2 (S 5,0, M 2) | 218 · 308 | 1,09 · 1,16 | 0,22 · 0,23 | 1,18 · 0,69 | 5,43 · 5,79 | 1,09 · 1,16 | 5,89 · 3,43 (BLESSUSDT 2025-10-16 · HOMEUSDT 2026-06-06) | 0,65 · 0,69 | 5,00 · 5,00 |
| k5_s6p0_m2 (S 6,0, M 2) | 218 · 307 | 1,09 · 1,16 | 0,18 · 0,19 | 0,98 · 0,57 | 5,43 · 5,79 | 0,90 · 0,97 | 4,91 · 2,86 (BLESSUSDT 2025-10-16 · HOMEUSDT 2026-06-06) | 0,54 · 0,58 | 6,00 · 6,00 |
| k5_s8p0_m2 (S 8,0, M 2) | 215 · 307 | 1,08 · 1,16 | 0,14 · 0,14 | 0,74 · 0,43 | 5,42 · 5,79 | 0,68 · 0,72 | 3,68 · 2,15 (BLESSUSDT 2025-10-16 · HOMEUSDT 2026-06-06) | 0,41 · 0,43 | 8,00 · 8,00 |
| k5_s6p0_m3 (S 6,0, M 3) | 218 · 307 | 1,63 · 1,74 | 0,27 · 0,29 | 1,47 · 0,86 | 8,14 · 8,69 | 1,36 · 1,45 | 7,36 · 4,29 (BLESSUSDT 2025-10-16 · HOMEUSDT 2026-06-06) | 0,81 · 0,87 | 6,00 · 6,00 |
| k5_s6p0_m4 (S 6,0, M 4) | 218 · 307 | 2,17 · 2,32 | 0,36 · 0,39 | 1,96 · 1,14 | 10,86 · 11,59 | 1,81 · 1,93 | 9,81 · 5,72 (BLESSUSDT 2025-10-16 · HOMEUSDT 2026-06-06) | 1,09 · 1,16 | 6,00 · 6,00 |
| k5_s10p0_m2 (S 10,0, M 2) | 214 · 307 | 1,09 · 1,16 | 0,11 · 0,12 | 0,59 · 0,34 | 5,43 · 5,79 | 0,54 · 0,58 | 2,94 · 1,72 (BLESSUSDT 2025-10-16 · HOMEUSDT 2026-06-06) | 0,33 · 0,35 | 10,00 · 10,00 |

### B-2025. Realized, K5N 2025 (win = P&L > 0; loss = P&L ≤ 0 = stops + small minuses; R:R = avg win / abs(avg loss); break-even WR = 1 / (1 + R:R); R = trade P&L % / S)

| cell | trades | WR % | break-even WR % | WR − break-even pp | wins n · avg % | losses n · avg % | of them stops n · avg % | small minuses n · avg % | stops % of trades | realized R:R | avg win / abs(avg stop) | mean R | best trade R (symbol, entry day) | R ≥ 1 n (%) | R ≥ 2 n (%) | worst R |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| k5n_e25 | 220 | 52,3 | 41,6 | +10,7 | 115 · +0,48 | 105 · -0,34 | 17 · -1,44 | 88 · -0,13 | 7,7 | 1,40 | 0,33 | +0,035 | +1,46 R = +3,65 % (EVAAUSDT 2025-11-16) | 2 (0,9) | 0 (0,0) | -1,06 |
| k5_s4p0_m2 | 220 | 40,9 | 30,1 | +10,8 | 90 · +0,71 | 130 · -0,31 | 11 · -2,22 | 119 · -0,13 | 5,0 | 2,32 | 0,32 | +0,027 | +1,15 R = +4,62 % (EVAAUSDT 2025-11-16) | 1 (0,5) | 0 (0,0) | -1,03 |
| k5_s5p0_m2 | 218 | 41,3 | 28,4 | +12,9 | 90 · +0,71 | 128 · -0,28 | 7 · -2,91 | 121 · -0,13 | 3,2 | 2,52 | 0,24 | +0,025 | +0,92 R = +4,62 % (EVAAUSDT 2025-11-16) | 0 (0,0) | 0 (0,0) | -1,03 |
| k5_s6p0_m2 | 218 | 41,7 | 27,7 | +14,1 | 91 · +0,70 | 127 · -0,27 | 5 · -3,66 | 122 · -0,13 | 2,3 | 2,61 | 0,19 | +0,023 | +0,77 R = +4,62 % (EVAAUSDT 2025-11-16) | 0 (0,0) | 0 (0,0) | -1,03 |
| k5_s8p0_m2 | 215 | 41,9 | 26,9 | +15,0 | 90 · +0,70 | 125 · -0,26 | 3 · -5,45 | 122 · -0,13 | 1,4 | 2,72 | 0,13 | +0,018 | +0,58 R = +4,62 % (EVAAUSDT 2025-11-16) | 0 (0,0) | 0 (0,0) | -1,04 |
| k5_s6p0_m3 | 218 | 40,4 | 27,0 | +13,3 | 88 · +0,72 | 130 · -0,27 | 5 · -3,66 | 125 · -0,13 | 2,3 | 2,70 | 0,20 | +0,022 | +0,81 R = +4,86 % (EVAAUSDT 2025-11-16) | 0 (0,0) | 0 (0,0) | -1,03 |
| k5_s6p0_m4 | 218 | 40,4 | 27,1 | +13,3 | 88 · +0,72 | 130 · -0,27 | 5 · -3,66 | 125 · -0,13 | 2,3 | 2,70 | 0,20 | +0,022 | +0,84 R = +5,02 % (EVAAUSDT 2025-11-16) | 0 (0,0) | 0 (0,0) | -1,03 |
| k5_s10p0_m2 | 214 | 41,6 | 29,3 | +12,3 | 89 · +0,70 | 125 · -0,29 | 3 · -6,77 | 122 · -0,13 | 1,4 | 2,41 | 0,10 | +0,012 | +0,46 R = +4,62 % (EVAAUSDT 2025-11-16) | 0 (0,0) | 0 (0,0) | -1,02 |

### B-2026. Realized, K5N 2026 (win = P&L > 0; loss = P&L ≤ 0 = stops + small minuses; R:R = avg win / abs(avg loss); break-even WR = 1 / (1 + R:R); R = trade P&L % / S)

| cell | trades | WR % | break-even WR % | WR − break-even pp | wins n · avg % | losses n · avg % | of them stops n · avg % | small minuses n · avg % | stops % of trades | realized R:R | avg win / abs(avg stop) | mean R | best trade R (symbol, entry day) | R ≥ 1 n (%) | R ≥ 2 n (%) | worst R |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| k5n_e25 | 308 | 59,4 | 40,6 | +18,8 | 183 · +0,44 | 125 · -0,30 | 15 · -1,61 | 110 · -0,12 | 4,9 | 1,46 | 0,27 | +0,055 | +1,25 R = +3,13 % (GWEIUSDT 2026-07-26) | 1 (0,3) | 0 (0,0) | -1,22 |
| k5_s4p0_m2 | 308 | 47,1 | 28,5 | +18,6 | 145 · +0,64 | 163 · -0,25 | 9 · -2,39 | 154 · -0,13 | 2,9 | 2,51 | 0,27 | +0,042 | +0,86 R = +3,43 % (GWEIUSDT 2026-07-26) | 0 (0,0) | 0 (0,0) | -1,04 |
| k5_s5p0_m2 | 308 | 47,1 | 30,3 | +16,8 | 145 · +0,64 | 163 · -0,28 | 9 · -2,82 | 154 · -0,13 | 2,9 | 2,30 | 0,23 | +0,031 | +0,69 R = +3,43 % (GWEIUSDT 2026-07-26) | 0 (0,0) | 0 (0,0) | -0,99 |
| k5_s6p0_m2 | 307 | 47,6 | 27,2 | +20,4 | 146 · +0,64 | 161 · -0,24 | 6 · -3,07 | 155 · -0,13 | 2,0 | 2,68 | 0,21 | +0,030 | +0,57 R = +3,43 % (GWEIUSDT 2026-07-26) | 0 (0,0) | 0 (0,0) | -0,55 |
| k5_s8p0_m2 | 307 | 47,9 | 28,2 | +19,7 | 147 · +0,64 | 160 · -0,25 | 5 · -4,01 | 155 · -0,13 | 1,6 | 2,55 | 0,16 | +0,022 | +0,43 R = +3,43 % (GWEIUSDT 2026-07-26) | 0 (0,0) | 0 (0,0) | -0,51 |
| k5_s6p0_m3 | 307 | 47,2 | 27,0 | +20,2 | 145 · +0,64 | 162 · -0,24 | 6 · -3,07 | 156 · -0,13 | 2,0 | 2,70 | 0,21 | +0,030 | +0,59 R = +3,56 % (BULLAUSDT 2026-02-05) | 0 (0,0) | 0 (0,0) | -0,55 |
| k5_s6p0_m4 | 307 | 47,2 | 27,2 | +20,1 | 145 · +0,64 | 162 · -0,24 | 6 · -3,07 | 156 · -0,13 | 2,0 | 2,68 | 0,21 | +0,029 | +0,61 R = +3,66 % (BULLAUSDT 2026-02-05) | 0 (0,0) | 0 (0,0) | -0,55 |
| k5_s10p0_m2 | 307 | 47,9 | 25,5 | +22,4 | 147 · +0,64 | 160 · -0,22 | 3 · -4,89 | 157 · -0,13 | 1,0 | 2,93 | 0,13 | +0,019 | +0,34 R = +3,43 % (GWEIUSDT 2026-07-26) | 0 (0,0) | 0 (0,0) | -0,50 |

### C-K5N. Lot 2 and the stop in R (lot 2 = later limit e2; unfilled → a stop costs ≈ S/2 of the deposit; R_dep = P&L % / S, R_fill = P&L % / (S × share of the position filled)); `2025 · 2026`

| cell | trades | lot 2 filled n | Σ P&L % (n) | avg stop R_dep | avg stop R_fill | avg win R_dep | avg win R_fill |
|---|---|---|---|---|---|---|---|
| k5n_e25 | 220 · 308 | 130 · 173 | +19,2 · +42,4 | -0,58 · -0,64 | -1,03 · -1,14 | +0,19 · +0,17 | +0,23 · +0,22 |
| k5_s4p0_m2 | 220 · 308 | 133 · 175 | +24,1 · +51,3 | -0,56 · -0,60 | -1,02 · -1,08 | +0,18 · +0,16 | +0,21 · +0,21 |
| k5_s5p0_m2 | 218 · 308 | 133 · 175 | +27,7 · +47,4 | -0,58 · -0,56 | -1,02 · -1,02 | +0,14 · +0,13 | +0,17 · +0,17 |
| k5_s6p0_m2 | 218 · 307 | 133 · 177 | +29,6 · +55,0 | -0,61 · -0,51 | -1,01 · -1,02 | +0,12 · +0,11 | +0,14 · +0,14 |
| k5_s8p0_m2 | 215 · 307 | 132 · 177 | +31,0 · +53,6 | -0,68 · -0,50 | -1,02 · -1,00 | +0,09 · +0,08 | +0,11 · +0,10 |
| k5_s6p0_m3 | 218 · 307 | 133 · 177 | +28,7 · +54,4 | -0,61 · -0,51 | -1,01 · -1,02 | +0,12 · +0,11 | +0,14 · +0,14 |
| k5_s6p0_m4 | 218 · 307 | 133 · 177 | +28,6 · +53,8 | -0,61 · -0,51 | -1,01 · -1,02 | +0,12 · +0,11 | +0,14 · +0,14 |
| k5_s10p0_m2 | 214 · 307 | 131 · 177 | +26,1 · +58,8 | -0,68 · -0,49 | -1,01 · -0,98 | +0,07 · +0,06 | +0,08 · +0,08 |

### D-K5N. Both periods pooled (16 months, 2025 + 2026 trades together; means over trades; the first-number columns of the card are not changed)

| cell | trades | WR % | break-even WR % | realized R:R | avg win / abs(avg stop) | stops n (%) | planned take 1 R:R mean · max | planned take 8 R:R mean · max | planned mean-of-8 R:R mean | best trade R (symbol, entry day) | R ≥ 1 n | mean R | Σ P&L % 16 mo | avg stop % | stops that would erase Σ (arithmetic: Σ / abs(avg stop)) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| k5n_e25 | 528 | 56,4 | 41,3 | 1,42 | 0,30 | 32 (6,1) | 0,23 · 1,18 | 1,13 · 5,89 | 0,68 | +1,46 R = +3,65 % (EVAAUSDT 2025-11-16) | 3 | +0,047 | +61,6 | -1,52 | 40,5 |
| k5_s4p0_m2 | 528 | 44,5 | 29,4 | 2,40 | 0,29 | 20 (3,8) | 0,28 · 1,47 | 1,41 · 7,36 | 0,85 | +1,15 R = +4,62 % (EVAAUSDT 2025-11-16) | 1 | +0,036 | +75,4 | -2,30 | 32,8 |
| k5_s5p0_m2 | 526 | 44,7 | 29,6 | 2,38 | 0,23 | 16 (3,0) | 0,23 · 1,18 | 1,13 · 5,89 | 0,68 | +0,92 R = +4,62 % (EVAAUSDT 2025-11-16) | 0 | +0,029 | +75,1 | -2,86 | 26,3 |
| k5_s6p0_m2 | 525 | 45,1 | 27,5 | 2,63 | 0,20 | 11 (2,1) | 0,19 · 0,98 | 0,94 · 4,91 | 0,56 | +0,77 R = +4,62 % (EVAAUSDT 2025-11-16) | 0 | +0,027 | +84,6 | -3,34 | 25,3 |
| k5_s8p0_m2 | 522 | 45,4 | 27,7 | 2,61 | 0,15 | 8 (1,5) | 0,14 · 0,74 | 0,71 · 3,68 | 0,42 | +0,58 R = +4,62 % (EVAAUSDT 2025-11-16) | 0 | +0,020 | +84,6 | -4,55 | 18,6 |
| k5_s6p0_m3 | 525 | 44,4 | 27,2 | 2,68 | 0,20 | 11 (2,1) | 0,28 · 1,47 | 1,41 · 7,36 | 0,85 | +0,81 R = +4,86 % (EVAAUSDT 2025-11-16) | 0 | +0,026 | +83,0 | -3,34 | 24,9 |
| k5_s6p0_m4 | 525 | 44,4 | 27,3 | 2,67 | 0,20 | 11 (2,1) | 0,38 · 1,96 | 1,88 · 9,81 | 1,13 | +0,84 R = +5,02 % (EVAAUSDT 2025-11-16) | 0 | +0,026 | +82,4 | -3,34 | 24,7 |
| k5_s10p0_m2 | 521 | 45,3 | 27,4 | 2,65 | 0,11 | 6 (1,2) | 0,11 · 0,59 | 0,56 · 2,94 | 0,34 | +0,46 R = +4,62 % (EVAAUSDT 2025-11-16) | 0 | +0,016 | +84,9 | -5,83 | 14,6 |

## Checks

| line | cell | trades without all 8 takes in the order log (2025 · 2026) | max abs(actual stop % − S) |
|---|---|---|---|
| K0N | x_e25_cn | 0 · 0 | 0,009 |
| K0N | cn_s4p0_m2 | 0 · 0 | 0,008 |
| K0N | cn_s5p0_m2 | 0 · 0 | 0,007 |
| K0N | cn_s6p0_m2 | 0 · 0 | 0,011 |
| K0N | cn_s8p0_m2 | 0 · 0 | 0,015 |
| K0N | cn_s6p0_m3 | 0 · 0 | 0,011 |
| K0N | cn_s6p0_m4 | 0 · 0 | 0,011 |
| K0N | cn_s10p0_m2 | 0 · 0 | 0,004 |
| K5N | k5n_e25 | 0 · 0 | 0,009 |
| K5N | k5_s4p0_m2 | 0 · 0 | 0,004 |
| K5N | k5_s5p0_m2 | 0 · 0 | 0,007 |
| K5N | k5_s6p0_m2 | 0 · 0 | 0,002 |
| K5N | k5_s8p0_m2 | 0 · 0 | 0,007 |
| K5N | k5_s6p0_m3 | 0 · 0 | 0,002 |
| K5N | k5_s6p0_m4 | 0 · 0 | 0,002 |
| K5N | k5_s10p0_m2 | 0 · 0 | 0,004 |

## Reading (measured, seen data; labels, no verdict, В-282; K0N pooled 16 months, table D; K5N is the same direction)

Owner's claim (verbatim): «При стопе 4-8% у нас практически никогда не будет достигать риск реварт того значение, которое позволит стратегии жить нормальной жизнью. Проверь сам, скажи нам средний риск реварт при 4-8% и максимальный риск ревард на сделке, который возможен.»

1. **Planned (the ladder as the engine places it): the claim holds on the plan.** Take 1 pays 0,30 / 0,20 / 0,15 of the stop at S 4 / 6 / 8 (M 2); the mean of the 8 takes is 0,91 / 0,61 / 0,46 (base S 2,5 M 1: 0,24 and 0,73 — the plan was never above 1 either; R:R of the plan scales with M / S, so S 6 M 4 is 0,41 and 1,22). The 8th take: mean 1,52 / 1,01 / 0,76 R. **Maximum possible on a trade (plan, 8th take / S, max over trades, one coin BASUSDT 23.10.2025): 10,05 / 6,70 / 5,02 R** at S 4 / 6 / 8 M 2 (base 8,04; S 6 M 4 13,39) — one outlier NATR, not the typical trade.
2. **Realized: the best trade the stored cells made in 16 months is 0,58–1,15 R** — the same trade, EVAAUSDT 16.11.2025, +4,62 % of the deposit at every S of M 2 (+4,86 % at M 3, +5,02 % at M 4; base +3,65 % = 1,46 R). R ≥ 1: 1 / 0 / 0 trades of ≈ 610 at S 4 / 6 / 8 (base 3 of 615); R ≥ 2: none in any cell. How often the far takes fill is not counted here.
3. **Realized R:R (avg win / abs(avg loss), losses = stops + small minuses): 2,33 / 2,53 / 2,41 at S 4 / 6 / 8 M 2 against 1,29 for the base** — the average loss is the small minus (−0,12 %; 93–97 % of the losses at S 4–8, base 85 %), stops are 4,1 / 2,3 / 1,8 % of the trades (base 6,8 %). Against the stop alone the R:R is poor and falls with S: avg win / abs(avg stop) 0,29 / 0,20 / 0,15 (base 0,28), i.e. one stop costs ≈ 3,4 / 5,0 / 6,7 average wins (base 3,6).
4. **Break-even WR 30,1 / 28,4 / 29,3 against the actual 43,0 / 43,6 / 43,8 %** (+12,9 / +15,2 / +14,5 pp; base 43,7 vs 54,3 = +10,6 pp): the wide cells live on the win rate and few stops, not on R per trade. Mean R per trade is +0,030 / +0,023 / +0,017 (base +0,033): not higher at any S (R is divided by S, so a wider stop lowers it mechanically; the money per trade in % of the deposit is in table D, Σ P&L).
5. **The stop itself is bounded**: avg stop −1,0 R on the filled lots (R_fill); on the deposit −0,5 … −0,65 S, which suggests lot 2 (a later limit) is mostly unfilled when a stop is hit (inferred from the avg stop R_dep, not counted per stop; table C); worst trade R: 2025 −1,03 … −1,04 at S 4–8 (base −1,06); 2026 −1,04 / −0,99 / −0,55 / −0,53 at S 4 / 5 / 6 / 8 (base −1,22): no gap beyond ≈ 1,2 S in 16 months.
6. **Arithmetic buffer (not a forecast)**: the 16-month Σ would be erased by 33 / 26 / 18 more stops at S 4 / 6 / 8 (seen 25 / 14 / 11 stops of ≈ 610 trades). At S 8 the margin is the thinnest, at S 4 the widest.

**Weak points.** Seen data: the block S 4–8 × M 2–4 was found after the look (TK-1024); this count adds no trial (descriptive, 8 cells × 2 lines already read). The best trade and the max planned R are single trades. The mean R is a mixed per-trade mean as the brief asked (RULEBOOK form: sum + count — tables C, D). Planned distances are the lot-0 take prices of the order log from the lot-0 entry fill; the NATR is not in the trade file, so it is taken from the take prices (the stop distance equals S to 0,015 % — check table). 2026 has 11 months, 2025 has 5; n of stops per cell and period is 3–22, so every stop average is a small-count mean.

**Development paths.** What works: the wide stop cuts the stop count 1,7–3,8× (S 4–8) and WR stays 13–15 pp over break-even (base +10,6); M 2 lifts the avg win from +0,43–0,45 to +0,62–0,70 %. Why R stays low (guess, not counted): the far takes of the plan are rarely paid and the trail half returns less than the plan (the trade file has `takes` filled per trade — not read here). Next: (a) S 4 × M 4 (plan ratio M / S = 1: mean-of-8 plan R:R ≈ 1,8, model) read on the same days; (b) how many takes are filled and what the trail half returns (R of the realized exit vs the plan); (c) the owner names the R:R he needs, then the table D column «break-even WR» is the check; (d) any change needs its own prereg on days not yet seen (the block is «found after the look»).

