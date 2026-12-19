# TK-1125 trend filter v6: short windows (1 / 5 / 15 / 30 min) and two Kalman filters of the base — results

Run 19.12.2026 on srv, one engine, by the registered protocol **PS-1428** (spec `SPEC-v8.md` at 2af0d00ef, 87 cells, controls R1 + R4, § 7 label rule) and its amendment **PS-1429** (A1 – A4 of the critic's fifth reading). Labels are decided by code (`alpha-wick regimechoice`); the critic has not read this result («моё рассуждение, не вердикт»). Seen data only (12.12.2025 – 13.11.2026): every line is a direction, not a verdict.

Owner words: «Нужно посчитать минутное, 5 минутное, 15 минутное, 30 минутное тоже» · «Добавь 2 фильтра по калману тоже виесте с этим» · «Минутная свеча запаздывает? У тебя ж тики есть» · «долго еще? ты сразу титруешь варианты?».

## 1. Result

**Registered reading (87 cells, 8 choices = base r2 / r3 × phase, 16 parts): V1 0 · VC 0 · V0 85 · «empty» 2 · VU 0 · degenerate 0.** No cell is above both best-of-87 bars in any of the 8 choices (0 of 696 (cell, choice) pairs; bars R1 3.23 – 3.55, R4 3.20 – 3.76; the best-of-181 bar was built, v5 draw files present). Under R1 alone 4 pairs are above the bar (`c1-w15-q90` and `c1-w15-q95`, each in `r2-ph0` and `r2-ph250`: one nested pair), under R4 none. «Final V1»: 0 new, 0 re-readings of v5.

What the counts say, in order:
1. **The thesis («skip removes more losing $ than winning $ per coin, beyond R1 / R4») is not supported by any cell.** The money change of the filtered book is ≤ 0 in most parts: 58 of 87 cells have money > 0 in at most 2 of the 8 parts of month A and of month B; only `k2-w60-q98` has money > 0 in ≥ 6 of 8 parts in both months, and it is V0 (z below the bars).
2. **Direction (nearest first).** K2 (price far from the base's Kalman centre) is the nearest concept: 130 of 168 (cell, choice) pairs have z > 0 against both controls (K1 79 of 168; the six price concepts 198 of 360; C8 63 of 64 is a keep set that refuses most of the fills, 72 – 87 % for its pick, so z > 0 there is size). Among the Kalman cells, `k2-w15-q98`, `k2-w30-q98`, `k1-w60-q98` and `k1-w15-q90` have z > 0 against both controls in 8 of 8 choices; the q 0.98 ones refuse 5 – 14 % of the fills with money per part between about −0.7 and +0.7 pp (table 3.2); none reaches a bar. Among the price cells the largest z in one choice are `c2-w5-lo85-hi95` (R1 3.43, R4 3.11; money > 0 in 2 of 8 parts of A, 0 of 8 of B) and `c1-w15-q90` (R1 3.71, R4 2.81; 0 of 8 and 2 of 8); both carry money < 0 in most parts.
3. **K1 and K2 against the price (the owner's first question).** At W 30 – 240 K1 is the centre-based twin of C1: 8 K1 cells have J ≥ 0.8 with a v5 C1 cell (J 0.83 – 0.94; table 3.4), so they are re-readings, not new findings. The centre did not add a separating reading at the windows asked for (1 – 30 min): K1 W 1 – 30 and K2 W 1 – 30: 0 of 24 cells above a bar (0 of 87 over the whole grid).
4. **The minute candle lags (the owner's question), measured.** In month A the tick reading and the completed-minute reading differ on 113 377 of 1 042 869 (cell, fill) pairs (10.9 %); at W = 1 on 26 343 of 107 883 (24 %): the 1-minute cells refuse 43 198 fills by the tick reading and 23 851 by the completed minute. Month B: 98 633 of 845 988 (11.7 %). The reading «up to the gate instant» (SPEC § 3a) changes the verdict for about one fill in nine; this is a check column, it has no label.
5. **A trade-off, not a label:** the Kalman cells read a 1-second clock (sub-second lag), the price cells read prints to the millisecond but cover fewer fills (§ 2).

## 2. Coverage (changes the reading of the price cells)

The source check (EK5 c) fails **25 of 91 coins**: close / high / low agree to 1e-9 in 99.9995 % / 99.986 % / 99.986 % of the 15.6 M compared minutes, but 1.0 – 3.9 % of their minutes have a bar in `m42` and no print in the tick store (the registered rule: such a minute is NaN, the window unknown, the fill kept; no carry-forward). So the price cells' verdict is unknown for those coins: **unknown verdicts: price cells 68 765 of 539 415 (12.7 %) in month A and 121 635 of 437 580 (27.8 %) in month B, K cells 1 302 of 503 454 (0.3 %) and 1 596 of 408 408 (0.4 %)** (`missing.csv`). A price cell therefore refuses fewer fills than its quantile implies; the carry-forward variant (a named second reading of the W 15 / 30 price cells on quiet coins) is not run. Days missing in the tape: 183 coin-days (`days_missing`, A4: not in the one-sided minutes). Tick-store coins: 91; kstore wall 99 s.

## 3. Tables (counts and dollars; no average)

### 3.1 By concept (labels; the pick of month B and the A reading; money in pp of capital of the coins with ≥ 1 refused fill, pooled over the distinct choices)

| concept | cells | V1 | VC | V0 | empty | VU | choices above both bars (max over cells) | pick (month B) | k B / k A | above in A | money A / B (pp, pooled) |
|---|---:|---:|---:|---:|---:|---:|---:|---|---|---:|---|
| C1 | 9 | 0 | 0 | 9 | 0 | 0 | 0 | `c1-w15-q90` | 8 / 8 | 0 | -0.96 / -0.56 |
| C2 | 6 | 0 | 0 | 6 | 0 | 0 | 0 | `c2-w30-lo85-hi95` | 8 / 8 | 0 | -0.52 / -0.08 |
| C3 | 6 | 0 | 0 | 6 | 0 | 0 | 0 | `c3-w15-q70` | 8 / 8 | 0 | -1.05 / -0.79 |
| C4 | 8 | 0 | 0 | 6 | 2 | 0 | 0 | `c4-w15-y90-e25` | 4 / 4 | 0 | -0.74 / 0.56 |
| C8 | 8 | 0 | 0 | 8 | 0 | 0 | 0 | `c8-w15-q50-s3` | 8 / 8 | 0 | -2.37 / -1.42 |
| C8q | 8 | 0 | 0 | 8 | 0 | 0 | 0 | `c8q-w30-q70-s3` | 8 / 8 | 0 | -2.40 / -1.86 |
| K1 | 21 | 0 | 0 | 21 | 0 | 0 | 0 | `k1-w60-q98` | 8 / 8 | 0 | -0.14 / -0.23 |
| K2 | 21 | 0 | 0 | 21 | 0 | 0 | 0 | `k2-w1-q95` | 8 / 8 | 0 | -1.45 / -0.53 |

The pick of C4 (`c4-w15-y90-e25`) refuses 5 fills in month A and 10 in B: a sample too small to read (the cell is V0 with k = 5). Picks fail the split in all 8 concepts (A: 0 choices above the bars).

### 3.2 The ten cells nearest to the bars (z over the 8 choices against the 500 draws; the bars are the best-of-87)

| cell | max z R1 / R4 over the 8 choices (bars 3.2 - 3.9) | choices with z > 0 R1 / R4 | refused fills A / B | refused share A / B | parts with money > 0 A / B (of 8) | money min .. max per part A (pp) | B (pp) | label |
|---|---|---|---|---|---|---|---|---|
| `c2-w5-lo85-hi95` | 3.43 / 3.11 | 5 / 5 | 2036 / 1478 | 0.170 / 0.152 | 2 / 0 | -0.69 .. 0.08 | -0.48 .. -0.22 | V0 |
| `c4-w30-y80-e25` | 3.24 / 3.08 | 4 / 4 | 2 / 8 | 0.000 / 0.001 | 0 / 4 | -0.55 .. -0.55 | 0.80 .. 1.63 | empty |
| `c1-w15-q90` | 3.71 / 2.81 | 6 / 6 | 4120 / 2314 | 0.344 / 0.238 | 0 / 2 | -1.53 .. -0.47 | -1.31 .. 0.56 | V0 |
| `c4-w15-y90-e25` | 2.71 / 2.90 | 3 / 3 | 5 / 10 | 0.000 / 0.001 | 0 / 6 | -0.99 .. -0.52 | -1.12 .. 1.63 | V0 |
| `k2-w15-q98` | 3.23 / 2.66 | 8 / 8 | 1440 / 1330 | 0.120 / 0.137 | 6 / 3 | -0.15 .. 0.68 | -0.28 .. 0.31 | V0 |
| `c1-w15-q95` | 3.89 / 2.58 | 6 / 6 | 2878 / 1625 | 0.240 / 0.167 | 0 / 2 | -1.30 .. -0.15 | -1.33 .. 0.93 | V0 |
| `k1-w15-q90` | 3.18 / 2.50 | 8 / 8 | 2608 / 1915 | 0.218 / 0.197 | 3 / 0 | -0.41 .. 0.27 | -1.02 .. -0.26 | V0 |
| `k2-w30-q98` | 2.91 / 2.46 | 8 / 8 | 1122 / 901 | 0.094 / 0.093 | 7 / 4 | -0.03 .. 0.73 | -0.34 .. 0.34 | V0 |
| `k2-w5-q98` | 3.31 / 2.33 | 6 / 7 | 2285 / 1712 | 0.191 / 0.176 | 3 / 2 | -0.68 .. 0.17 | -0.54 .. 0.55 | V0 |
| `k1-w60-q98` | 2.59 / 2.19 | 8 / 8 | 704 / 501 | 0.059 / 0.051 | 2 / 2 | -0.47 .. 0.04 | -0.68 .. 0.36 | V0 |

### 3.3 The picks per month and per coin (dollar change of the coins over their 8 parts: rise = ≥ 6 of 8 parts at ≥ +1 pp of the coin's capital; fall the same at ≤ −1 pp)

### `c1-w15-q90` (C1; label V0; k 8; choices above both bars 0)

| month | fills | refused (share) | unknown | coins touched | rise / fall / mixed coins | $ of rising coins | $ of falling coins | $ of mixed coins |
|---|---:|---:|---:|---:|---|---:|---:|---:|
| A | 11987 | 4120 (0.344) | 1553 | 37 | 6 / 16 / 15 | 7063.20 | -12892.94 | -691.01 |
| B | 9724 | 2314 (0.238) | 2703 | 39 | 4 / 8 / 27 | 7148.40 | -9887.81 | -648.88 |

Month A, coins behind the sum (dollar change of the coin over its 8 parts; fills / refused fills; class): best 3 — PTBUSDT +2671.2 $ (190 / 107, rise); UAIUSDT +2381.5 $ (332 / 242, rise); LYNUSDT +1485.0 $ (216 / 171, rise); worst 3 — AGTUSDT -3837.0 $ (445 / 321, fall); AINUSDT -1695.1 $ (831 / 417, fall); QUSDT -1669.0 $ (1530 / 476, fall).

Month B, coins behind the sum (dollar change of the coin over its 8 parts; fills / refused fills; class): best 3 — QUSDT +5030.1 $ (926 / 242, rise); LUMIAUSDT +989.2 $ (223 / 110, rise); AINUSDT +968.4 $ (473 / 160, rise); worst 3 — BRUSDT -3061.9 $ (255 / 190, fall); UAIUSDT -1719.0 $ (79 / 59, fall); BULLAUSDT -1431.5 $ (212 / 115, fall).

### `c2-w30-lo85-hi95` (C2; label V0; k 8; choices above both bars 0)

| month | fills | refused (share) | unknown | coins touched | rise / fall / mixed coins | $ of rising coins | $ of falling coins | $ of mixed coins |
|---|---:|---:|---:|---:|---|---:|---:|---:|
| A | 11987 | 1787 (0.149) | 1555 | 29 | 4 / 10 / 15 | 3287.31 | -5462.38 | -893.98 |
| B | 9724 | 1161 (0.119) | 2703 | 30 | 2 / 4 / 24 | 1464.84 | -2262.88 | 392.17 |

Month A, coins behind the sum (dollar change of the coin over its 8 parts; fills / refused fills; class): best 3 — UAIUSDT +1281.2 $ (332 / 71, rise); LYNUSDT +941.6 $ (216 / 94, rise); PTBUSDT +553.1 $ (190 / 26, rise); worst 3 — AGTUSDT -1654.5 $ (445 / 100, fall); QUSDT -1033.4 $ (1530 / 228, fall); BULLAUSDT -959.3 $ (744 / 108, fall).

Month B, coins behind the sum (dollar change of the coin over its 8 parts; fills / refused fills; class): best 3 — AINUSDT +1179.1 $ (473 / 68, rise); QUSDT +1116.8 $ (926 / 142, mixed); POWERUSDT +285.7 $ (54 / 24, rise); worst 3 — LYNUSDT -726.3 $ (287 / 73, fall); AKEUSDT -710.4 $ (1270 / 202, fall); BRUSDT -685.8 $ (255 / 54, fall).

### `c3-w15-q70` (C3; label V0; k 8; choices above both bars 0)

| month | fills | refused (share) | unknown | coins touched | rise / fall / mixed coins | $ of rising coins | $ of falling coins | $ of mixed coins |
|---|---:|---:|---:|---:|---|---:|---:|---:|
| A | 11987 | 4282 (0.357) | 1553 | 38 | 5 / 16 / 17 | 5408.20 | -11372.46 | -1190.34 |
| B | 9724 | 2432 (0.250) | 2703 | 40 | 5 / 9 / 26 | 5976.06 | -10219.12 | -719.18 |

Month A, coins behind the sum (dollar change of the coin over its 8 parts; fills / refused fills; class): best 3 — UAIUSDT +2045.8 $ (332 / 276, rise); LYNUSDT +1596.3 $ (216 / 147, rise); PTBUSDT +1546.9 $ (190 / 81, rise); worst 3 — AGTUSDT -3870.0 $ (445 / 325, fall); AINUSDT -1463.5 $ (831 / 401, fall); QUSDT -1125.8 $ (1530 / 557, fall).

Month B, coins behind the sum (dollar change of the coin over its 8 parts; fills / refused fills; class): best 3 — QUSDT +3229.6 $ (926 / 266, rise); AINUSDT +1409.7 $ (473 / 163, rise); LUMIAUSDT +988.8 $ (223 / 114, rise); worst 3 — BRUSDT -3210.4 $ (255 / 200, fall); UAIUSDT -1719.0 $ (79 / 59, fall); BULLAUSDT -1480.6 $ (212 / 119, fall).

### `c4-w15-y90-e25` (C4; label V0; k 5; choices above both bars 0)

| month | fills | refused (share) | unknown | coins touched | rise / fall / mixed coins | $ of rising coins | $ of falling coins | $ of mixed coins |
|---|---:|---:|---:|---:|---|---:|---:|---:|
| A | 11987 | 5 (0.000) | 1553 | 2 | 0 / 0 / 2 | 0.00 | 0.00 | -93.35 |
| B | 9724 | 10 (0.001) | 2703 | 1 | 0 / 0 / 1 | 0.00 | 0.00 | 88.92 |

Month A, coins behind the sum (dollar change of the coin over its 8 parts; fills / refused fills; class): best 3 — AINUSDT -39.6 $ (831 / 1, mixed); PTBUSDT -53.7 $ (190 / 4, mixed); worst 3 — PTBUSDT -53.7 $ (190 / 4, mixed); AINUSDT -39.6 $ (831 / 1, mixed).

Month B, coins behind the sum (dollar change of the coin over its 8 parts; fills / refused fills; class): best 3 — FLOCKUSDT +88.9 $ (142 / 10, mixed); worst 3 — FLOCKUSDT +88.9 $ (142 / 10, mixed).

### `c8-w15-q50-s3` (C8; label V0; k 8; choices above both bars 0)

| month | fills | refused (share) | unknown | coins touched | rise / fall / mixed coins | $ of rising coins | $ of falling coins | $ of mixed coins |
|---|---:|---:|---:|---:|---|---:|---:|---:|
| A | 11987 | 10410 (0.868) | 1553 | 43 | 3 / 21 / 19 | 4436.67 | -22054.23 | 637.20 |
| B | 9724 | 7013 (0.721) | 2703 | 46 | 3 / 14 / 29 | 1467.27 | -14279.31 | 2769.37 |

Month A, coins behind the sum (dollar change of the coin over its 8 parts; fills / refused fills; class): best 3 — PTBUSDT +2481.5 $ (190 / 163, rise); LYNUSDT +1898.4 $ (216 / 216, rise); UAIUSDT +1671.3 $ (332 / 332, mixed); worst 3 — AGTUSDT -4996.5 $ (445 / 439, fall); BULLAUSDT -3144.6 $ (744 / 689, fall); AINUSDT -2610.7 $ (831 / 783, fall).

Month B, coins behind the sum (dollar change of the coin over its 8 parts; fills / refused fills; class): best 3 — QUSDT +2656.3 $ (926 / 926, mixed); SAGAUSDT +1274.1 $ (1103 / 1103, mixed); POWERUSDT +762.0 $ (54 / 54, rise); worst 3 — BRUSDT -4028.3 $ (255 / 255, fall); BULLAUSDT -1970.3 $ (212 / 212, fall); LYNUSDT -1807.1 $ (287 / 287, fall).

### `c8q-w30-q70-s3` (C8q; label V0; k 8; choices above both bars 0)

| month | fills | refused (share) | unknown | coins touched | rise / fall / mixed coins | $ of rising coins | $ of falling coins | $ of mixed coins |
|---|---:|---:|---:|---:|---|---:|---:|---:|
| A | 11987 | 10318 (0.861) | 1555 | 41 | 3 / 21 / 17 | 4365.15 | -21919.11 | 881.59 |
| B | 9724 | 6832 (0.703) | 2703 | 46 | 3 / 16 / 27 | 1467.27 | -14985.72 | 488.65 |

Month A, coins behind the sum (dollar change of the coin over its 8 parts; fills / refused fills; class): best 3 — PTBUSDT +2481.5 $ (190 / 163, rise); UAIUSDT +1877.7 $ (332 / 302, mixed); LYNUSDT +1826.8 $ (216 / 195, rise); worst 3 — AGTUSDT -4962.1 $ (445 / 433, fall); BULLAUSDT -3137.2 $ (744 / 687, fall); IDOLUSDT -2528.5 $ (2475 / 2475, fall).

Month B, coins behind the sum (dollar change of the coin over its 8 parts; fills / refused fills; class): best 3 — SAGAUSDT +1274.1 $ (1103 / 1103, mixed); POWERUSDT +762.0 $ (54 / 54, rise); MYXUSDT +544.5 $ (30 / 30, rise); worst 3 — BRUSDT -4028.3 $ (255 / 255, fall); BULLAUSDT -1970.3 $ (212 / 212, fall); UAIUSDT -1797.3 $ (79 / 79, fall).

### `k1-w60-q98` (K1; label V0; k 8; choices above both bars 0)

| month | fills | refused (share) | unknown | coins touched | rise / fall / mixed coins | $ of rising coins | $ of falling coins | $ of mixed coins |
|---|---:|---:|---:|---:|---|---:|---:|---:|
| A | 11987 | 704 (0.059) | 31 | 27 | 2 / 4 / 21 | 450.62 | -672.88 | -371.95 |
| B | 9724 | 501 (0.051) | 38 | 20 | 2 / 1 / 17 | 1786.05 | -892.47 | -1741.29 |

Month A, coins behind the sum (dollar change of the coin over its 8 parts; fills / refused fills; class): best 3 — ARIAUSDT +402.1 $ (647 / 60, mixed); BULLAUSDT +393.8 $ (744 / 58, rise); PTBUSDT +267.0 $ (190 / 24, mixed); worst 3 — AINUSDT -406.3 $ (831 / 67, mixed); TAUSDT -310.0 $ (238 / 32, fall); AGTUSDT -263.9 $ (445 / 23, mixed).

Month B, coins behind the sum (dollar change of the coin over its 8 parts; fills / refused fills; class): best 3 — AKEUSDT +1080.4 $ (1270 / 121, rise); QUSDT +705.7 $ (926 / 53, rise); AGTUSDT +63.2 $ (95 / 8, mixed); worst 3 — UAIUSDT -927.6 $ (79 / 10, mixed); BULLAUSDT -892.5 $ (212 / 21, fall); BRUSDT -282.0 $ (255 / 30, mixed).

### `k2-w1-q95` (K2; label V0; k 8; choices above both bars 0)

| month | fills | refused (share) | unknown | coins touched | rise / fall / mixed coins | $ of rising coins | $ of falling coins | $ of mixed coins |
|---|---:|---:|---:|---:|---|---:|---:|---:|
| A | 11987 | 5543 (0.462) | 31 | 48 | 3 / 18 / 27 | 4692.18 | -15820.07 | -1071.10 |
| B | 9724 | 3470 (0.357) | 38 | 54 | 2 / 13 / 39 | 1644.34 | -9958.60 | 3496.97 |

Month A, coins behind the sum (dollar change of the coin over its 8 parts; fills / refused fills; class): best 3 — PTBUSDT +2783.5 $ (190 / 118, rise); LYNUSDT +1492.5 $ (216 / 168, rise); UAIUSDT +469.5 $ (332 / 238, mixed); worst 3 — AGTUSDT -4612.2 $ (445 / 345, fall); BULLAUSDT -2280.6 $ (744 / 527, fall); AINUSDT -1772.5 $ (831 / 479, fall).

Month B, coins behind the sum (dollar change of the coin over its 8 parts; fills / refused fills; class): best 3 — QUSDT +3865.6 $ (926 / 476, mixed); LUMIAUSDT +1099.9 $ (223 / 106, rise); 1000000BOBUSDT +735.4 $ (77 / 49, mixed); worst 3 — BRUSDT -2682.2 $ (255 / 167, fall); UAIUSDT -1664.3 $ (79 / 65, fall); BULLAUSDT -1572.4 $ (212 / 150, fall).

### 3.4 Twins of seen v5 cells (E8b; J ≥ 0.8 in either month on the refused sets pooled over the 8 parts; 20 of 87 cells; the pick rule is twin-blind and none of them is a V1)

| v6 cell | v5 twin (largest J) | month |
|---|---|---|
| `c8-w15-q50-s1` | c8-w120-q50-s3 (J 0.84, month A) | |
| `c8-w15-q50-s3` | c8-w120-q50-s3 (J 0.85, month A) | |
| `c8-w15-q70-s1` | c8-w120-q50-s3 (J 0.83, month A) | |
| `c8-w15-q70-s3` | c8-w120-q50-s3 (J 0.84, month A) | |
| `c8-w30-q50-s1` | c8-w120-q50-s3 (J 0.83, month A) | |
| `c8-w30-q50-s3` | c8-w120-q50-s3 (J 0.84, month A) | |
| `c8-w30-q70-s1` | c8-w120-q50-s3 (J 0.81, month A) | |
| `c8-w30-q70-s3` | c8-w120-q50-s3 (J 0.84, month A) | |
| `c8q-w15-q50-s3` | c8-w120-q50-s3 (J 0.84, month A) | |
| `c8q-w15-q70-s3` | c8-w120-q50-s3 (J 0.84, month A) | |
| `c8q-w30-q50-s3` | c8-w120-q50-s3 (J 0.84, month A) | |
| `c8q-w30-q70-s3` | c8-w120-q50-s3 (J 0.84, month A) | |
| `k1-w30-q90` | c1-w30-q90 (J 0.83, month A) | |
| `k1-w60-q90` | c1-w60-q90 (J 0.84, month A) | |
| `k1-w120-q90` | c1-w120-q90 (J 0.89, month A) | |
| `k1-w120-q95` | c1-w120-q95 (J 0.85, month A) | |
| `k1-w120-q98` | c1-w120-q98 (J 0.84, month A) | |
| `k1-w240-q90` | c1-w240-q90 (J 0.93, month A) | |
| `k1-w240-q95` | c1-w240-q95 (J 0.94, month B) | |
| `k1-w240-q98` | c1-w240-q98 (J 0.94, month A) | |

The 12 C8-family cells are twins of the v5 keep set `c8-w120-q50-s3` (a keep set that refuses most of the fills nests anything); the 8 K1 cells at W 30 – 240 are twins of v5 C1 cells.

## 4. Checks (spec § 8)

* **E0** the unfiltered base walked again equals the stored base: **16 of 16** parts (`rows.f64`, `m.f64`, `cells.txt`).
* **E1** causality (231 gate minutes in A, 209 in B re-evaluated on a store cut at the minute; thresholds from a store cut at the month start): **0 differing** (expected 0), both months.
* **E8b** the base fill set of the v6 gate equals the registered v5 gate's in every part (`alpha-wickfit twins` stops otherwise): clean, 16 of 16 parts, both months; 2 326 pairs per month, 332 with an empty refused set.
* **EK5 c** the source check: run, 25 fail coins (§ 2), the gate read the list (`--price-unknown-syms`). **A1**: 0 (cell, part) pairs absent (expected 0). **A2**: the four inputs given. Degenerate cells: 0 (ties.csv has 0 pairs ≥ 5 %). Coins without a k42 / g42 file: 0.
* **E5** (print instant vs decision second): refused at the print 334 524, at the decision second 326 214 (A); 228 150 / 222 563 (B). **E9** is 0 by construction in tick mode.
* **Not done** (the label is V0 everywhere, so none of them can change a label; one command each if the critic wants them): E2 / E3 / E4 (walker mechanism, control mechanics, `onepos` twin of the picks), R3 / R3b comparators of the picks (only a V1 gets the «vol-proxy» suffix; there is none), EK2 (chunk equality on 3 real coins), EK4 (the stored filter against the base's window cache), E6 / E7 prints beyond the gate files, the conditional step of § 7.7 (needs a V1 pick). The tests of the amendment: `regimechoice` 8 passed on srv (6 old + the absent cell stops, the missing input stops).

## 5. Wall and cost (measured; `run-facts.md`)

Chain 1 (kstore 99.4 s, source 63.2 s, gate 21.5 + 24.4 s, twins 10.3 + 5.5 s) 224.2 s; chain 2 (E0 89.5 s, 1 392 cell-walks 772.9 s = **1.80 cell-walks/s** (v5 base 1.98; the srv test and build of the amendment ran beside it at nice 19), null R1 + R2 65.7 s (21 187 part-draws/s), R4 shift 56.7 s, labels 4.8 + 1.8 + 1.7 s) 993.1 s; `regimechoice` 8.2 s. **Total 1 217 s against the base 1 230 s of the v5 chain.** The one unknown of the cost table, the `k42` / `g42` build: 99 s for 91 coins, 2.2 G ticks.

## 6. Next

1. The critic reads this result («Speed first», «Scope vs owner words»; the picks' tiny C4 cells, the 25 source-fail coins).
2. Cheap, named, after the critic: the carry-forward variant of the price cells (unknown verdicts are 12.7 % / 27.8 % of the price cells' fills), R3 / R3b and E2 – E4 for the picks, a direction-aware cell (the sign of `Rk` / `Dks`).
3. The conditional step (months 14.07 – 13.09) only for a V1 pick: there is none.

## 7. Files

`run-v6/run-facts.md` (walls, rates, missing.csv counts, source-fail coins) · `run-v6/choice/` (`choice-cells.csv` the label per cell, `choice-parts.csv` per cell and part: refused, share, money, coins touched, rise / fall / mixed, `choice-z.csv` per cell and choice, `choice-bars.csv`, `choice-split.csv`, `choice.md`) · `run-v6/readme-tables/cells-v6.csv` (one line per cell and month: label, k, choices above, refused, money range per part, coins, rise / fall / mixed, $ of rising / falling / mixed coins) · `run-v6/tables/by-coin-{A,B}.csv` (cell × coin: parts, fills, refused, dollar change, class) · `run-v6/gate-{A,B}/` (`missing.csv`, `ebar.csv`, `e5.csv`, `overlap.csv`, `wall.txt`, `e1.txt`) · `run-v6/twins/` · `run-v6/source/` (`source.csv`, `source-fail.txt`) · `run-v6/labels/`, `run-v6/r4/`, `run-v6/a3/` (the v5-style readings on the v6 grid; z16 and the 16-part bars are «not used», SPEC § 6, listed only so nothing is hidden: `c1-w15-q90` z16 R1 4.74 / R4 3.76 against 16-part bars 3.03 / 3.24, n above both bars in 0 choices) · glue `tools/p42/tk1125/run_trend_v6.sh`, `trend_filter_v6_facts.py`, `trend_filter_v6_readme_tables.py`; Chronicle PS-1428, PS-1429, hypotheses H-454 – H-461.
