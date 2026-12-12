# TK-1028 report — first-passage map, stage 2 (V0 headline; measured on seen data; no cell is crowned)

**Line 1.** Partly. On the 615 base K0N short entries a single lot held 24 h in a fixed (take T, stop S) bracket pays on average +0,0 … +0,5 % per trade in 2025 and +0,6 … +1,8 % in 2026 for S 6–8 × T 2–12, while the same bracket on random-time twin entries has E > 0 in both years in 0 of 256 cells (shown cells −0,0 … −2,3 %); at S 6 × T 2–10 the stop is touched first in 17–52 % of the trades. Label: measured, found on these data, single-lot model (not the engine).

**First number — перехай (exit-day axis): S 6 × T 10 = 40 days (2025) / 75 days (2026); engine base `x_e25_cn` 40 / 49; over the whole wins region median 56 / 96 days (min 18 / 24, max 152 / 315).** Beside it (S 6 × T 10): NET +14,6 / +30,0 pp a month of the whole deposit (one lot = the whole deposit, no leverage, VIP 3 fees 1,4 maker / 3,5 taker bp, 1 bp slip, 4 ms), DD 63 / 64 pp, WR 45 / 52 %, Sharpe 1,4 / 3,2, max stops in a row 6 / 4, minuses 6 / 6, R:R (avg win / abs(avg stop-first loss), per-trade set) 1,31 / 1,35. Weakest and best finite cell beside it (V0, 256 cells): 2025 −25,2 (S 30 × T 25, wiped 2025-09-15) … +27,1 (S 4 × T 10), median +2,8; 2026 −9,2 … +41,1 (S 12 × T 4), median +13,0. Engine base +3,05 / +3,20. **Scale warning: the model puts the whole deposit into lot 0; the engine does not (its avg win is +0,45 … +0,69; here a win is T-sized, +1,9 at T 2 and +8 at T 10) — the pp a month beside the engine are a different object, not a gain.**

## 1. Data sheet

- Object: 615 first-come rows of the engine base `x_e25_cn` (2025 247 · 2026 368; 1 window of 24 h incomplete → 614; seen data: TK-1026 read them), single short lot on the lot-0 fill `e8`, 24 h cap (V0), 1 h (V4), 4 h (V1). Pool 626 rows (11 not first-come, kept for the capacity read).
- Months 2025-08…12 (5) and 2026-01…11 (11); fees VIP 3: entry taker 3,5 bp, take maker 1,4 bp, stop and time exit taker 3,5 bp + 1 bp slip; liquidation at e × 1,90 (V0), 1,95 (V5); funding from the engine's rows where they exist.
- Per-trade tables: % of the lot (= the deposit). Vessel tables: pp a month of the deposit, first-come one position; a liquidation or a realized sum of −100 % of the deposit ends the account (a wipe, marked W with its date; a model). g = cell − engine base `x_e25_cn` (cross-model, 5 / 11 months), intervals = 5–95 % of 4 000 seven-day block draws of the days (seed 1028, years independent).
- Twins: T0 = month twin (TK-1026 draws, 1 831: 2025 732 · 2026 1 099), T2 = local twin (same coin, 72 h … 25 h before, 1 822: 729 · 1 093; 23 draws had no window), 3 draws each. Grid 17 × 17 = 289 cells (16 × 16 finite); map-cell reads 13 × 289 = 3 757.
- Gates before any number (measured, `kb/task/TK-1028/data/gates045.txt`, `g12.json`): G0 base 615 rows equal TK-1026 on 10 columns, 0 mismatches; G0 twin 1 831 draws equal `null.csv` on (period, sym, mo, draw, a, e8), 0 only on either side; G1 engine stops 42 / 42 in ms and in price ≤ 2 bp, 0 favour misses (rule X, Amendment 2 B2: stop fill = first exit-side print ≥ 4 ms after trigger); G2 engine takes 322 / 322 comparable (of 324) strict and touch; single-lot level e × 1,025 triggers 42 / 42 engine stops and 0 / 573 others; G3 kernel vs print-by-print loop 6 tests, 360 random cells, equal; G4 counts, ties max 1, take inside stop latency max 0, class sum ≠ n in 0 of 7 514 cells; G5 funding: the 5 engine trades with funding ≠ 0 are the 5 with a model stamp inside, same sign 5 / 5. Funding coverage: the engine has rows for 2025-08…12 and 2026-09…11 only; 2026-01…08 (≈ 8 of 11 months) are zero in the engine itself and here.
- Variants: V0 headline · V1 4 h · V4 1 h · V2 take at touch · V3 rebate fees · V5 liquidation 1,95 · X8 (V0 without the 8 wild trades with raw 24 h MAE ≥ 90 %) · split by |pre24| ≥ 35 % (n 15 / 20). V2 and V5 equal V0 to two decimals in every cell shown; V3 moves E by ≤ 0,01.

## 2. The vessel split (Amendment 2 reading rule — owner 12.12, verbatim in the protocol): wins «длинная прибыль» · small minuses «короткие убытки» · stops and tails «длинный убыток»

The rule has no single net > 0 bar. Each row prints the three vessel lines by year against the engine base and the engine's own S 6 × M 2 line; g = that vessel's pp a month minus the engine base's, so g_W > 0 = more profit, g_L < 0 = a bigger long loss. Reference cells only; every cell, every variant: `data/vessels.csv`, maps `data/maps.md`.

### 2.1 Reference cells (V0, capacity read; g in pp a month against the engine base, 5–95 % day-block interval)

| cell | year | taken | wins (длинная прибыль): n × avg % = Σ pp a month; g [90 % day-block] | small minuses (короткие убытки) | stops and tails (длинный убыток) | NET pp a month (g) | перехай d | DD pp | WR % | Sharpe | max stops / minuses in a row |
|---|---|---|---|---|---|---|---|---|---|---|---|
| engine base `x_e25_cn` | 2025 | 247 | 128 × +0,45 = +11,5 | 99 × -0,13 = -2,5 | 20 × -1,48 = -5,9 | +3,05 | 40 | — | 52 | 2,4 | 1 / 9 |
| engine base `x_e25_cn` | 2026 | 368 | 206 × +0,43 = +8,0 | 140 × -0,12 = -1,5 | 22 × -1,62 = -3,2 | +3,20 | 49 | — | 56 | 3,0 | 2 / 5 |
| engine S 6 × M 2 `cn_s6p0_m2` | 2025 | 241 | 102 × +0,69 = +14,1 | 133 × -0,12 = -3,3 | 6 × -3,56 = -4,3 | +6,47 | 60 | — | 42 | 3,6 | 1 / 7 |
| engine S 6 × M 2 `cn_s6p0_m2` | 2026 | 367 | 163 × +0,62 = +9,2 | 196 × -0,13 = -2,3 | 8 × -3,06 = -2,2 | +4,68 | 54 | — | 44 | 3,6 | 2 / 8 |
| S 2,5 × T 0,5 | 2025 | 248 | 213 × +0,45 = +19,2; g +7,7 [+5,7; +9,8] | 1 × -0,10 = -0,0; g +2,5 [+2,0; +3,1] | 34 × -2,58 = -17,6; g -11,6 [-15,0; -8,3] | +1,6 (g -1,4) | 103 | 19 | 86 | 0,8 | 2 / 2 |
| S 2,5 × T 0,5 | 2026 | 365 | 316 × +0,45 = +13,0; g +5,0 [+3,8; +6,6] | 1 × -0,31 = -0,0; g +1,5 [+1,2; +1,9] | 48 × -2,65 = -11,6; g -8,3 [-10,4; -6,2] | +1,4 (g -1,8) | 224 | 16 | 87 | 0,8 | 2 / 2 |
| S 6 × T 2 | 2025 | 226 | 174 × +1,93 = +67,2; g +55,7 [+47,8; +67,2] | 1 × -0,12 = -0,0; g +2,5 [+2,0; +3,1] | 51 × -6,05 = -61,8; g -55,8 [-70,2; -42,5] | +5,4 (g +2,3) | 56 | 29 | 77 | 0,8 | 4 / 4 |
| S 6 × T 2 | 2026 | 344 | 286 × +1,95 = +50,6; g +42,6 [+38,8; +47,9] | 1 × -1,23 = -0,1; g +1,4 [+1,1; +1,8] | 57 × -6,03 = -31,3; g -28,0 [-35,1; -21,3] | +19,2 (g +16,0) | 59 | 34 | 83 | 3,8 | 3 / 3 |
| S 6 × T 4 | 2025 | 199 | 125 × +3,89 = +97,2; g +85,7 [+73,4; +103,0] | 0 × — = +0,0; g +2,5 [+2,1; +3,2] | 74 × -6,05 = -89,6; g -83,6 [-102,3; -67,8] | +7,6 (g +4,5) | 74 | 49 | 63 | 0,9 | 4 / 4 |
| S 6 × T 4 | 2026 | 312 | 224 × +3,91 = +79,6; g +71,6 [+64,5; +81,3] | 3 × -0,59 = -0,2; g +1,4 [+1,1; +1,8] | 85 × -6,04 = -46,7; g -43,4 [-52,6; -35,2] | +32,8 (g +29,6) | 38 | 39 | 72 | 4,5 | 4 / 4 |
| S 6 × T 6 | 2025 | 177 | 96 × +5,73 = +110,0; g +98,5 [+84,8; +117,3] | 3 × -1,17 = -0,7; g +1,8 [+0,8; +2,8] | 78 × -6,02 = -94,0; g -88,1 [-109,8; -70,2] | +15,3 (g +12,3) | 75 | 48 | 54 | 1,6 | 4 / 5 |
| S 6 × T 6 | 2026 | 279 | 171 × +5,63 = +87,6; g +79,6 [+70,1; +90,8] | 6 × -0,65 = -0,4; g +1,2 [+0,8; +1,7] | 102 × -6,01 = -55,7; g -52,5 [-62,2; -44,5] | +31,5 (g +28,3) | 72 | 48 | 61 | 3,9 | 4 / 4 |
| S 6 × T 10 | 2025 | 145 | 65 × +8,12 = +105,5; g +94,1 [+76,5; +116,2] | 6 × -1,19 = -1,4; g +1,1 [-0,0; +2,1] | 74 × -6,05 = -89,5; g -83,6 [-103,1; -67,9] | +14,6 (g +11,6) | 40 | 63 | 45 | 1,4 | 6 / 6 |
| S 6 × T 10 | 2026 | 248 | 128 × +7,85 = +91,4; g +83,4 [+71,2; +96,7] | 8 × -0,64 = -0,5; g +1,1 [+0,6; +1,6] | 112 × -5,98 = -60,9; g -57,6 [-68,1; -48,7] | +30,0 (g +26,8) | 75 | 64 | 52 | 3,2 | 4 / 6 |
| S 4 × T 10 | 2025 | 162 | 63 × +8,38 = +105,6; g +94,1 [+72,1; +122,0] | 3 × -0,89 = -0,5; g +2,0 [+1,2; +2,8] | 96 × -4,06 = -77,9; g -72,0 [-88,4; -59,5] | +27,1 (g +24,0) | 44 | 60 | 40 | 2,8 | 8 / 8 |
| S 4 × T 10 | 2026 | 270 | 101 × +8,63 = +79,3; g +71,3 [+59,8; +85,0] | 4 × -0,47 = -0,2; g +1,4 [+1,0; +1,8] | 165 × -4,10 = -61,5; g -58,3 [-65,8; -51,7] | +17,6 (g +14,4) | 102 | 62 | 37 | 2,0 | 14 / 14 |
| S 8 × T 10 | 2025 | 132 | 67 × +8,14 = +109,1; g +97,6 [+82,6; +116,3] | 6 × -1,47 = -1,8; g +0,7 [-0,5; +1,9] | 59 × -7,71 = -91,0; g -85,1 [-106,4; -68,0] | +16,4 (g +13,3) | 40 | 60 | 51 | 1,5 | 6 / 6 |
| S 8 × T 10 | 2026 | 235 | 133 × +7,65 = +92,4; g +84,5 [+72,7; +97,9] | 10 × -0,85 = -0,8; g +0,8 [+0,2; +1,4] | 92 × -7,60 = -63,6; g -60,3 [-71,9; -50,4] | +28,1 (g +24,9) | 57 | 45 | 57 | 2,8 | 4 / 5 |
| S 12 × T 4 | 2025 | 177 | 135 × +3,85 = +104,0; g +92,5 [+81,7; +108,5] | 1 × -1,67 = -0,3; g +2,2 [+1,5; +2,9] | 41 × -11,04 = -90,5; g -84,6 [-107,6; -60,3] | +13,1 (g +10,1) | 82 | 55 | 76 | 1,2 | 3 / 3 |
| S 12 × T 4 | 2026 | 293 | 242 × +3,91 = +86,1; g +78,1 [+70,8; +87,6] | 7 × -1,29 = -0,8; g +0,7 [+0,1; +1,4] | 44 × -11,04 = -44,2; g -40,9 [-52,0; -31,9] | +41,1 (g +37,9) | 36 | 28 | 83 | 5,0 | 2 / 2 |
| S 12 × T 12 | 2025 | 119 | 60 × +9,02 = +108,2; g +96,7 [+73,9; +123,9] | 10 × -1,11 = -2,2; g +0,3 [-1,1; +1,5] | 49 × -10,76 = -105,4; g -99,5 [-126,7; -75,4] | +0,6 (g -2,5) | 57 | 128 | 50 | 0,0 | 9 / 11 |
| S 12 × T 12 | 2026 | 207 | 118 × +8,07 = +86,6; g +78,6 [+66,8; +90,7] | 14 × -1,28 = -1,6; g -0,1 [-0,9; +0,8] | 75 × -10,07 = -68,7; g -65,4 [-78,5; -54,2] | +16,3 (g +13,1) | 125 | 74 | 57 | 1,5 | 3 / 4 |
| S 6 × T ∞ | 2025 | 118 wiped 2025-12-20 | 41 × +8,66 = +71,0; g +59,5 [+37,8; +83,9] | 3 × -1,14 = -0,7; g +1,8 [+0,8; +2,8] | 74 × -6,12 = -90,6; g -84,7 [-108,8; -67,4] | -20,3 (g -23,4) | 69 | 158 | 35 | -1,9 | 9 / 9 |
| S 6 × T ∞ | 2026 | 220 | 94 × +8,49 = +72,5; g +64,5 [+53,0; +79,0] | 8 × -0,90 = -0,7; g +0,9 [+0,2; +1,6] | 118 × -6,00 = -64,4; g -61,1 [-71,8; -51,9] | +7,5 (g +4,3) | 211 | 60 | 43 | 0,8 | 6 / 6 |

Reading of the table, in vessel words (measured; mechanisms marked guess):
- **Same label, different object.** The engine's S 6 × M 2 gives wins 102 × +0,69, small minuses 133 × −0,12, stops 6 × −3,56 (2025); the single lot at S 6 × T 2 gives wins 174 × +1,93, small minuses 1, stops and tails 51 × −6,05. The bracket has almost no small minuses (an exit is a take, a stop or the 24 h time exit), so g_S is +0,7 … +2,5 in the reference cells by construction (the S region covers 210 of 256 cells), and its stops are touched 7–9× more often than the engine's (guess: the engine measures the stop from a ladder that has added lots; not checked).
- **Take distance at S 6 (the long-profit vessel).** From T 2 to T 6 wins grow +43 pp (2025) / +37 pp (2026) a month and stops and tails grow −32 / −24 pp; from T 6 to T 10 wins stay flat (+110 → +106 / +88 → +91) and stops stay flat (−94 → −90 / −56 → −61); beyond T 12 wins fall (T 20: +81 / +82) because takes are not reached in 24 h. NET is highest at T 4–10: 2025 +14,5 … +15,3 (T 6–10), 2026 +27,5 … +32,8 (T 4–10).
- **Stop distance at T 10.** Tight S 4 turns 96 / 165 trades into stops (avg −4,1) and wide S 8 turns 59 / 92 (avg −7,7): the long loss moves from many small stops to few large ones; NET goes +27,1 → +16,4 in 2025 and +17,6 → +28,1 in 2026 — the best S flips with the year.
- **Far take with a wide stop (S 12 × T 4):** wins +104 / +86 (n 135 / 242), stops and tails −91 / −44 (n 41 / 44), NET +13,1 / +41,1: the long loss eats 87 % (2025) and 51 % (2026) of the wins.
- **No take (T ∞), S 6:** 2025 E +0,04 % per trade, wins +71 / stops and tails −91 pp a month and an account wipe on 2025-12-20; 2026 E +0,81 %, NET +7,5.

### 2.2 Per-trade order map, reference cells (object = 615 base trades, equal weight, no capacity limit)

| cell | year | n | P(T first) % | P(stop or liq first) % | P(time exit) % | WR % | break-even WR % | E % per trade | E without top 3 / best month / best coin | twin T0 E | twin T2 E | V1 (4 h) E | V4 (1 h) E |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| S 2,5 × T 0,5 | 2025 | 247 | 86 | 14 | 0 | 86 | 85 | +0,03 | +0,02 / -0,04 / +0,02 | -0,01 | -0,11 | +0,02 | +0,01 |
| S 2,5 × T 0,5 | 2026 | 367 | 87 | 13 | 0 | 87 | 85 | +0,04 | +0,04 / +0,02 / +0,04 | -0,06 | -0,17 | +0,04 | +0,03 |
| S 6 × T 2 | 2025 | 247 | 76 | 23 | 1 | 77 | 76 | +0,08 | +0,05 / +0,05 / +0,04 | -0,14 | -0,43 | +0,06 | -0,07 |
| S 6 × T 2 | 2026 | 367 | 83 | 17 | 0 | 83 | 75 | +0,61 | +0,60 / +0,56 / +0,60 | -0,05 | -0,64 | +0,55 | +0,31 |
| S 6 × T 4 | 2025 | 247 | 61 | 38 | 2 | 62 | 61 | +0,10 | +0,05 / -0,07 / +0,05 | -0,20 | -0,71 | -0,11 | -0,08 |
| S 6 × T 4 | 2026 | 367 | 70 | 28 | 2 | 71 | 60 | +1,11 | +1,09 / +1,04 / +1,09 | -0,12 | -1,03 | +0,82 | +0,36 |
| S 6 × T 10 | 2025 | 247 | 30 | 52 | 18 | 45 | 42 | +0,35 | +0,23 / +0,14 / +0,22 | -0,34 | -1,16 | -0,01 | -0,10 |
| S 6 × T 10 | 2026 | 367 | 39 | 42 | 19 | 54 | 41 | +1,82 | +1,75 / +1,71 / +1,73 | -0,36 | -1,56 | +0,82 | +0,35 |
| S 4 × T 10 | 2025 | 247 | 25 | 63 | 12 | 35 | 33 | +0,32 | +0,20 / +0,02 / +0,20 | -0,33 | -0,87 | +0,12 | -0,04 |
| S 4 × T 10 | 2026 | 367 | 31 | 59 | 10 | 40 | 32 | +1,02 | +0,94 / +0,90 / +0,94 | -0,32 | -1,06 | +0,52 | +0,35 |
| S 8 × T 10 | 2025 | 247 | 34 | 44 | 22 | 51 | 48 | +0,41 | +0,29 / +0,24 / +0,28 | -0,39 | -1,51 | +0,13 | -0,02 |
| S 8 × T 10 | 2026 | 367 | 41 | 34 | 25 | 59 | 47 | +1,76 | +1,69 / +1,59 / +1,67 | -0,28 | -2,28 | +0,83 | +0,34 |
| S 12 × T 4 | 2025 | 247 | 74 | 19 | 7 | 75 | 73 | +0,32 | +0,27 / +0,09 / +0,24 | -0,44 | -1,34 | +0,04 | -0,02 |
| S 12 × T 4 | 2026 | 367 | 80 | 14 | 7 | 81 | 72 | +1,26 | +1,24 / +1,11 / +1,22 | -0,36 | -2,32 | +0,86 | +0,38 |
| S 12 × T 12 | 2025 | 247 | 32 | 31 | 37 | 54 | 51 | +0,58 | +0,44 / +0,42 / +0,44 | -0,59 | -2,13 | +0,23 | +0,07 |
| S 12 × T 12 | 2026 | 367 | 32 | 26 | 43 | 60 | 53 | +1,31 | +1,22 / +1,13 / +1,19 | -0,58 | -3,39 | +0,76 | +0,35 |
| S 6 × T ∞ | 2025 | 247 | 0 | 60 | 40 | 36 | 35 | +0,04 | -0,53 / -0,51 / -0,26 | -0,66 | -1,07 | +0,24 | -0,17 |
| S 6 × T ∞ | 2026 | 367 | 0 | 51 | 49 | 45 | 39 | +0,81 | +0,57 / +0,50 / +0,69 | -0,37 | -1,53 | +0,57 | +0,24 |

## 3. Regions, price, persistence, nulls (the pre-registered reading; the labels are ours, not a verdict)

- **V0 regions** (≥ 6 side-connected finite cells where the vessel is better than the engine base in both years): wins W 256 cells (all finite cells, 45 of 45 in block B), persistence 52 % of the 4 000 day-block draws; small minuses S 210 cells (45 of 45 in B), persistence 38 %; stops and tails L 0 regions in V0, V1, V4 and X8. Price of the W region (g of the other vessels, both years, min / max): S −0,46 … +2,51, L −125,9 … −4,8 pp a month; price of the S region: W +2,3 … +114,8, L −105,7 … −4,8. X8 (no wild trades) gives the same sizes (W 256, S 210).
- **Nulls** (each twin draw as its own first-come set, same engine base): largest W region T0 172 / 244 / 232, T2 147 / 184 / 189 cells (real 256); largest S region T0 222 / 141 / 111, T2 256 / 256 / 250 (real 210); L none in any. The real W region is bigger than all six null draws (256 against ≤ 244), the S region is inside the null range, so the S region is not entry-specific. The W region against the nulls is a size difference only; reading it as «this entry beats random» is a framing — the per-trade ΔE below is the check that carries it.
- **ΔE against the twin** (per trade, V0): E(cell) − E(T0) > 0 in both years in 239 of 256 cells, against T2 in 254, against both in 237; the twins have E > 0 in both years in 0 of 256 cells (T0, T1, T2, T3). Measured on seen data, so it shows the entries differ from random times, not that a bracket is tradable.
- **Why g is large everywhere (what the sum rests on):** the model puts the whole deposit into lot 0 and ends every trade on a take, a stop or 24 h; the engine base earns +3,05 / +3,20 pp a month on 247 / 368 trades with its own lot structure. That is why W is above the base in all 256 cells and why L is below it in all of them. The comparison that carries information is inside the map (which cell moves which vessel) and against the twin, not the sign of g against the engine.
- **Info columns (not the reading), V0:** PS-1375 PP cells 158 of 256, in block B 25 of 45; reading (a) E > 0 both years 158 / 25 of 45; (b) (a) and avg win / abs(avg stop-first loss) ≥ 1: 65 / 19 of 45; (c) model month % ≥ base in both years (+3,05 · +3,25): 125 / 25 of 45. V1: PP 215 of 256 (B 37 of 45); V4: PP 110 (B 11 of 45); V2 158 / 25, V3 160 / 25, V5 158 / 25.

## 4. Side variants and splits (E % per trade, same cells; full numbers `data/cells.csv`)

- **Horizon.** S 6 × T 4 / S 6 × T 10: V0 (24 h) 2025 +0,10 / +0,35, 2026 +1,11 / +1,82; V1 (4 h) 2025 −0,11 / −0,01, 2026 +0,82 / +0,82; V4 (1 h) 2025 −0,08 / −0,10, 2026 +0,36 / +0,35. In 2026 the edge is already +0,35 in the first hour and builds to +1,1 … +1,8 by 24 h; in 2025 it is about zero in the first 4 h (−0,01 … +0,13) and appears between 4 h and 24 h. Capacity read NET at S 6 × T 10: V1 +10,8 / +20,9, V4 −6,2 / +10,1 pp a month (V0 +14,6 / +30,0).
- **Wild trades.** X8 (8 trades with raw 24 h MAE ≥ 90 % removed) moves 2025 E up (+0,35 → +0,45 at S 6 × T 10, n 241) and 2026 slightly (+1,82 → +1,86): the wild trades cost the map E rather than make it (2025 NET at S 6 × T 10 +15,0 against +14,6).
- **State split |pre24| ≥ 35 %** (coin moved ≥ 35 % in the 24 h before entry): n 15 (2025) / 20 (2026); E 2025 −2,44 … +0,61, 2026 +0,15 … +3,48 in the cells shown; the lt-35 part has the main map's sign. Counts are small — a note, not a split result (it was chosen before the run as the H-371 lead, seen data).
- **Rebate / touch / liquidation 1,95** change E by ≤ 0,01 % in the shown cells; funding changes E by ≤ 0,20 % per trade in finite-S cells in 2025 (0,23 at S ∞ × T ∞) and ≤ 0,06 in 2026; 2026-01…08 funding is unmodelled.

## 5. The owner's tail remark, measured (post-hoc descriptive line, added after the numbers were seen)

Price touches within 24 h, % of trades (down = the short's take side, up = the stop side; no other level active); x = 2, 4, 6, 8, 10, 15, 20, 30 %:

| set | year | down x | up x |
|---|---|---|---|
| K0N base | 2025 | 88 78 65 52 39 20 11 4 | 83 71 60 53 44 30 25 13 |
| K0N base | 2026 | 93 83 71 57 47 22 12 2 | 82 68 51 42 34 27 18 9 |
| twin T0 | 2025 | 81 63 51 41 31 14 8 2 | 81 65 52 42 37 23 16 10 |
| twin T0 | 2026 | 79 59 44 33 25 13 8 3 | 78 59 45 35 29 20 15 9 |
| local twin T2 | 2025 | 82 70 59 47 40 24 16 8 | 88 80 71 62 55 42 33 21 |
| local twin T2 | 2026 | 76 59 47 38 31 19 12 5 | 88 79 71 65 60 47 37 24 |

In the K0N entries price goes down more often than up to x = 6 % (2025) and x = 10 % (2026); the up tail is fatter from x = 10 (2025) and x = 15 (2026) (x = 30: up 13 / 9 % against down 4 / 2 %). The twins show the same far-up tail, so it is a property of the coin set, not of the K0N entry; the local twin has the up side above the down side at every x (guess: the same coin in the days before a breakout is in a pump; not checked).

## 6. What the sum rests on, labels, weak points

- Labels: every per-trade and vessel number is **measured** on seen data (the 615 entries were read in TK-1026; found on these data, by construction a map of the same data); the capacity read and all pp a month are a **model**; the scale paragraph (engine lot structure) is a **guess**, not checked.
- Trial count: one map of 256 finite cells × 2 years × 4 capacity variants and 6 per-trade variants; no cell chosen; regions by the pre-registered rule; persistence is the share of 4 000 block draws.
- Top-3 removal (RULEBOOK §5, per-trade set, `data/top3.txt`): S 6 × T 4 E +0,10 → +0,05 (2025), +1,11 → +1,09 (2026); S 6 × T 10 +0,35 → +0,23, +1,82 → +1,75; S 8 × T 10 +0,41 → +0,29, +1,76 → +1,69; S 12 × T 12 +0,58 → +0,44, +1,31 → +1,22. Without the best month: S 6 × T 4 2025 −0,07 (2025-10 out), S 6 × T 10 +0,14 (2025-09), 2026 +1,71 (2026-01); without the best coin the finite-T numbers move by ≤ 0,14. The 2025 numbers at T 2–4 are noise-sized; the 2026 numbers do not depend on 3 trades. S 6 × T ∞ in 2025 rests on 3 trades (top-3 sum +139 % of Σ +9 %).
- The bar is blind: the 2025 cells have E +0,0 … +0,5 per trade on 247 trades, the interval half-width at S 6 is ≈ ±0,5 … 0,7 % per trade (arithmetic, protocol); read the 2025 sign cell by cell as chance-sized, the shape (E rises with T up to 10–12 and falls beyond 15) as the finding.
- Single-lot model: no ladder, lot 2, trail or breakeven; the stop is measured from lot 0; the map cannot enter the ledger, only point where to run the engine. Funding is blind for 2026-01…08 (≈ 8 of the 16 months). A limit take is filled when a print goes strictly through (the engine's convention; V2 touch is identical to two decimals).
- The «нормальная жизнь» reading: the owner's list (fewer coins by filters / less volume on setups or sensors / more volume on something / pulling the profit long / cutting the long loss / combinations / retests / communicating vessels) is a list of levers on three vessels; this map moves only «длинная прибыль» (take distance) and «длинный убыток» (stop distance) of one fixed single-lot bracket; filters, volume by setup and retests are not in the map (branches D8 and below).
- Deviations: (1) G1 rule X (exit-side fill) replaced PS-1375's rule A (Amendment 2 B2, registered before the pass; A matched 19 / 42, B 27 / 42, X 42 / 42); (2) the first G0 twin check keyed on (period, sym, mo, draw), which is not unique (several trades per draw) and reported 384 false mismatches; the check was rewritten as a multiset on (period, sym, mo, draw, a, e8) and passes 1 831 / 1 831 (gate code bug, not a pass bug); (3) T2 skipped 23 draws without a window; (4) section 5 and the top-3 table were added after the numbers were seen; (5) the report script's first deploy lacked the G4 count line (re-run after the fix, outputs here are from the last run).

## 7. Development paths (what part works, why, what to try next; none closed)

- **What works:** the K0N entries beat the twin in 237 of 256 cells in both years (ΔE > 0), E per trade is stable without 3 trades in 2026, and the take is reached more often than random: P(T first) at S 6 × T 4 is 61 / 70 % against the twin's 51 / 48 %, break-even WR 60 %. The edge sits in the entry (a point where price falls first), and the bracket converts it into profit only while the take is inside 24 h.
- **Why it is not the engine's money:** the engine's lot structure, its small-minus exits and its stop distance are other objects; the same labels (S 6, take 2) mean different exposure. The first step toward a money-sized comparison is the engine itself at a cell the map points to (D3), not another single-lot sweep.
- **Next, in order of closeness to working (outsiders kept):** (1) the 2026 plateau T 4–10 × S 6–12 (E +1,1 … +1,8) as an engine stage with the ladder (D3), then the unseen days on the owner's word (D6); (2) the horizon curve — E builds with time, so 48 h / 72 h and a far take with an insurance stop (S 20–30, T 6–15) on the far-tail names (critic path 4, D5); (3) the long-loss vessel: which entries are the stop-first trades — features known at the entry (the owner's «зажимание фильтров», «сенсорные штуки») on the 51–118 stop and tail trades per year at S 6 (T 2–20); (4) state split on a wider sample than |pre24| ≥ 35 % n 15 / 20 (D2); (5) engine-side: ladder as a family of brackets (D4) to see which part of the engine's 99–140 small minuses a single lot cannot reproduce; (6) funding for 2026-01…08 by REST (D7); (7) retests as the owner's lever for «длинная прибыль» with a small step into «короткие убытки» (D8).
- The critic's seven development variants are in the card uncut.
