# TK-1125 wick-only v3: rungs from the live burst, PER COIN (executor, 17.12.2026)

Seen data 12.12.2025 - 13.11.2026, a description, nothing registered; the headline is a COUNT OF COINS, no total. Rows, families and the null definitions: `wick_burst.py`, `wick_burst_agg.py` (docstrings). Headline row (fixed before the run): burst E, W 60 s, gate g1 (1-s range >= 1.5 sigma), rungs (1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0, 24.0, 32.0).

Columns: `beat v2 (same eps)` = coins where the row's $ on the episodes where it traded is above / below the v2 headline's $ on those episodes, of the coins with a fill; `union` = the same over the episodes where either traded; `$ a fill vs v2 / vs base deep` = coins where the row earns more / less per fill than the v2 headline / the base's fills at d_sig >= 38 sigma on those episodes (sign-test p of at least that many wins in the same line); `above N1 / N2 p95` = coins whose total is above the 95th percentile of their own shuffle (N1 random row per episode of the family, N2 same-depth fills of the always-armed fixed ladder).


## Counts of coins per row, 12.12.2025 - 13.11.2026

| name | coins with a fill | up | down | beat v2 (same eps) wins / losses | p | beat v2 (union) w / l | $ a fill vs v2 w / l | $ a fill vs base deep w / l | p  | above N1 p95 | above N2 p95 | depth sigma p10 / p50 / p90 | fills closed at the tape end |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| burst E, W 10 s, gate g1 (1-s range >= 1.5 sigma), rungs (1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0, 24.0, 32.0) | 79 | 65 | 14 | 44 / 33 of 79 | 0.127 | 40 / 37 of 79 | 18 / 41 of 60 | 16 / 43 of 59 | 1.000 | 0 of 79 | 5 of 57 | 16 / 20 / 40 | 0 |
| burst E, W 10 s, gate g10 (10-s range >= 8 sigma), rungs (1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0, 24.0, 32.0) | 82 | 61 | 21 | 41 / 39 of 82 | 0.456 | 39 / 41 of 82 | 20 / 41 of 62 | 17 / 43 of 60 | 1.000 | 0 of 82 | 4 of 55 | 16 / 21 / 42 | 0 |
| burst E, W 60 s, gate g1 (1-s range >= 1.5 sigma), rungs (1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0, 24.0, 32.0) | 79 | 62 | 17 | 42 / 35 of 79 | 0.247 | 39 / 38 of 79 | 17 / 42 of 60 | 16 / 42 of 58 | 1.000 | 0 of 79 | 5 of 57 | 16 / 20 / 40 | 0 |
| burst E, W 60 s, gate g10 (10-s range >= 8 sigma), rungs (1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0, 24.0, 32.0) | 82 | 61 | 21 | 42 / 38 of 82 | 0.369 | 40 / 40 of 82 | 20 / 41 of 62 | 19 / 41 of 60 | 0.999 | 0 of 82 | 5 of 55 | 16 / 21 / 41 | 0 |
| burst R, W 10 s, gate g1 (1-s range >= 1.5 sigma), rungs (0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0) | 87 | 66 | 21 | 56 / 30 of 87 | 0.003 | 56 / 30 of 87 | 17 / 46 of 64 | 18 / 44 of 62 | 1.000 | 5 of 87 | 6 of 63 | 16 / 21 / 47 | 0 |
| burst R, W 10 s, gate g10 (10-s range >= 8 sigma), rungs (0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0) | 86 | 61 | 25 | 48 / 37 of 86 | 0.139 | 46 / 39 of 86 | 18 / 44 of 63 | 20 / 40 of 60 | 0.997 | 2 of 86 | 11 of 64 | 16 / 23 / 53 | 0 |
| burst R, W 60 s, gate g1 (1-s range >= 1.5 sigma), rungs (0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0) | 80 | 62 | 18 | 45 / 35 of 80 | 0.157 | 43 / 37 of 80 | 22 / 39 of 61 | 16 / 41 of 58 | 1.000 | 3 of 80 | 7 of 56 | 16 / 21 / 45 | 0 |
| burst R, W 60 s, gate g10 (10-s range >= 8 sigma), rungs (0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0) | 73 | 52 | 21 | 35 / 38 of 73 | 0.680 | 31 / 42 of 73 | 19 / 39 of 58 | 18 / 39 of 57 | 0.998 | 2 of 73 | 4 of 54 | 16 / 23 / 50 | 0 |
| burst V, W 10 s, gate g1 (1-s range >= 1.5 sigma), rungs (0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0) | 90 | 65 | 25 | 60 / 30 of 90 | 0.001 | 60 / 30 of 90 | 14 / 49 of 64 | 14 / 49 of 63 | 1.000 | 22 of 90 | 8 of 67 | 16 / 20 / 42 | 0 |
| burst V, W 10 s, gate g10 (10-s range >= 8 sigma), rungs (0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0) | 90 | 62 | 28 | 53 / 37 of 90 | 0.057 | 53 / 37 of 90 | 16 / 47 of 64 | 16 / 46 of 62 | 1.000 | 17 of 90 | 12 of 66 | 16 / 21 / 46 | 0 |
| burst V, W 60 s, gate g1 (1-s range >= 1.5 sigma), rungs (0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0) | 90 | 68 | 22 | 59 / 31 of 90 | 0.002 | 58 / 32 of 90 | 20 / 42 of 63 | 14 / 48 of 62 | 1.000 | 3 of 90 | 8 of 65 | 16 / 20 / 40 | 0 |
| burst V, W 60 s, gate g10 (10-s range >= 8 sigma), rungs (0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0) | 89 | 63 | 26 | 54 / 35 of 89 | 0.028 | 52 / 37 of 89 | 18 / 44 of 63 | 17 / 45 of 62 | 1.000 | 3 of 89 | 10 of 61 | 16 / 21 / 42 | 0 |
| burst E, W 60 s, gate g1 (1-s range >= 1.5 sigma), rungs (1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0, 24.0, 32.0) - capped at 3 fills per episode and side (by entry time) | 79 | 59 | 20 | 36 / 41 of 79 | 0.753 | 34 / 43 of 79 | 18 / 41 of 60 | 15 / 43 of 58 | 1.000 | 1 of 79 | 6 of 53 | 16 / 19 / 33 | 0 |
| v2 headline (stored v2 fills, rule a): rungs 40/55/80 sigma, 1-s range >= 1.5 sigma | 66 | 51 | 15 |  |  |  |  | 25 / 38 of 63 | 0.962 | 9 of 66 | 4 of 66 | 40 / 40 / 80 | 0 |

## Counts of coins per row, the last two months 14.09 - 13.11.2026

| name | coins with a fill | up | down | beat v2 (same eps) wins / losses | p | beat v2 (union) w / l | $ a fill vs v2 w / l | $ a fill vs base deep w / l | p  | above N1 p95 | above N2 p95 | depth sigma p10 / p50 / p90 | fills closed at the tape end |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| burst E, W 10 s, gate g1 (1-s range >= 1.5 sigma), rungs (1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0, 24.0, 32.0) | 34 | 27 | 7 | 17 / 15 of 34 | 0.430 | 17 / 15 of 34 | 4 / 14 of 19 | 3 / 14 of 17 | 0.999 | 0 of 34 | 1 of 15 | 16 / 20 / 44 | 0 |
| burst E, W 10 s, gate g10 (10-s range >= 8 sigma), rungs (1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0, 24.0, 32.0) | 34 | 26 | 8 | 17 / 15 of 34 | 0.430 | 17 / 15 of 34 | 6 / 13 of 20 | 2 / 16 of 18 | 1.000 | 0 of 34 | 0 of 14 | 16 / 21 / 45 | 0 |
| burst E, W 60 s, gate g1 (1-s range >= 1.5 sigma), rungs (1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0, 24.0, 32.0) | 34 | 26 | 8 | 16 / 16 of 34 | 0.570 | 16 / 16 of 34 | 2 / 16 of 19 | 3 / 14 of 17 | 0.999 | 0 of 34 | 1 of 16 | 16 / 21 / 43 | 0 |
| burst E, W 60 s, gate g10 (10-s range >= 8 sigma), rungs (1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0, 24.0, 32.0) | 34 | 27 | 7 | 17 / 15 of 34 | 0.430 | 17 / 15 of 34 | 5 / 14 of 20 | 2 / 16 of 18 | 1.000 | 0 of 34 | 0 of 14 | 16 / 21 / 45 | 0 |
| burst R, W 10 s, gate g1 (1-s range >= 1.5 sigma), rungs (0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0) | 38 | 30 | 8 | 25 / 12 of 38 | 0.024 | 24 / 13 of 38 | 5 / 15 of 21 | 3 / 16 of 19 | 1.000 | 3 of 38 | 3 of 20 | 16 / 21 / 53 | 0 |
| burst R, W 10 s, gate g10 (10-s range >= 8 sigma), rungs (0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0) | 36 | 25 | 11 | 21 / 14 of 36 | 0.155 | 21 / 14 of 36 | 6 / 14 of 21 | 5 / 14 of 19 | 0.990 | 1 of 36 | 4 of 23 | 17 / 24 / 59 | 0 |
| burst R, W 60 s, gate g1 (1-s range >= 1.5 sigma), rungs (0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0) | 35 | 25 | 10 | 16 / 19 of 35 | 0.750 | 16 / 19 of 35 | 5 / 15 of 20 | 2 / 15 of 17 | 1.000 | 1 of 35 | 1 of 15 | 16 / 21 / 53 | 0 |
| burst R, W 60 s, gate g10 (10-s range >= 8 sigma), rungs (0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0) | 30 | 20 | 10 | 13 / 17 of 30 | 0.819 | 13 / 17 of 30 | 6 / 14 of 20 | 5 / 13 of 18 | 0.985 | 1 of 30 | 1 of 18 | 17 / 24 / 55 | 0 |
| burst V, W 10 s, gate g1 (1-s range >= 1.5 sigma), rungs (0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0) | 45 | 33 | 12 | 31 / 14 of 45 | 0.008 | 31 / 14 of 45 | 4 / 18 of 23 | 3 / 17 of 20 | 1.000 | 9 of 45 | 4 of 22 | 16 / 20 / 45 | 0 |
| burst V, W 10 s, gate g10 (10-s range >= 8 sigma), rungs (0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0) | 41 | 32 | 9 | 29 / 12 of 41 | 0.006 | 29 / 12 of 41 | 4 / 17 of 22 | 5 / 15 of 20 | 0.994 | 4 of 41 | 5 of 24 | 16 / 21 / 49 | 0 |
| burst V, W 60 s, gate g1 (1-s range >= 1.5 sigma), rungs (0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0) | 39 | 26 | 13 | 24 / 15 of 39 | 0.100 | 24 / 15 of 39 | 6 / 14 of 21 | 3 / 15 of 18 | 0.999 | 1 of 39 | 3 of 20 | 16 / 20 / 40 | 0 |
| burst V, W 60 s, gate g10 (10-s range >= 8 sigma), rungs (0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0) | 37 | 28 | 9 | 23 / 14 of 37 | 0.094 | 23 / 14 of 37 | 5 / 15 of 21 | 4 / 15 of 19 | 0.998 | 1 of 37 | 2 of 22 | 16 / 21 / 42 | 0 |
| burst E, W 60 s, gate g1 (1-s range >= 1.5 sigma), rungs (1.5, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0, 24.0, 32.0) - capped at 3 fills per episode and side (by entry time) | 34 | 25 | 9 | 15 / 17 of 34 | 0.702 | 15 / 17 of 34 | 3 / 15 of 19 | 3 / 14 of 17 | 0.999 | 0 of 34 | 0 of 14 | 16 / 19 / 31 | 0 |
| v2 headline (stored v2 fills, rule a): rungs 40/55/80 sigma, 1-s range >= 1.5 sigma | 25 | 18 | 7 |  |  |  |  | 9 / 13 of 22 | 0.857 | 2 of 25 | 4 of 25 | 40 / 40 / 80 | 0 |

## Per coin, the headline row, 12.12.2025 - 13.11.2026

| coin | episodes | fills | usd | v2_fills_same | v2_usd_same | bdeep_fills | bdeep_usd | cap_fills | cap_usd | n1_p95 | above_n1 | n2_p95 | above_n2 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| LABUSDT | 17 | 102 | -394 | 40 | -324 | 35 | 112 | 62 | -199 | 78 | False | 83 | False |
| ESPORTSUSDT | 16 | 109 | 210 | 61 | 275 | 63 | 540 | 58 | -130 | 651 | False | 395 | False |
| UAIUSDT | 16 | 65 | 135 | 34 | -148 | 59 | -64 | 49 | 102 | 477 | False | 227 | False |
| BULLAUSDT | 15 | 62 | 209 | 24 | 229 | 42 | 84 | 38 | 46 | 678 | False | 158 | False |
| AINUSDT | 13 | 111 | 251 | 57 | 141 | 49 | 161 | 50 | -2 | 716 | False | 214 | False |
| SKYAIUSDT | 13 | 63 | 75 | 33 | 76 | 21 | 73 | 44 | -6 | 352 | False | 84 | False |
| AKEUSDT | 11 | 70 | 76 | 78 | 367 | 59 | 254 | 34 | 8 | 473 | False | 197 | False |
| BRUSDT | 11 | 107 | 551 | 40 | 493 | 52 | 602 | 42 | 138 | 1166 | False | 357 | False |
| SIRENUSDT | 11 | 81 | 301 | 23 | 470 | 26 | 564 | 42 | 212 | 614 | False | 476 | False |
| AGTUSDT | 10 | 45 | -44 | 34 | 59 | 83 | 176 | 26 | -27 | 104 | False | 37 | False |
| BEATUSDT | 9 | 32 | -3 | 14 | -40 | 9 | 54 | 23 | -67 | 26 | False | 4 | False |
| CLOUSDT | 9 | 23 | 84 | 8 | 111 | 10 | 49 | 18 | 53 | 191 | False | 40 | False |
| BASUSDT | 8 | 13 | 40 | 8 | 35 | 7 | 5 | 12 | 65 | 255 | False | 47 | False |
| PLAYUSDT | 8 | 30 | 61 | 4 | 53 | 7 | 50 | 22 | 52 | 117 | False | 46 | False |
| 4USDT | 7 | 9 | 22 | 4 | 50 | 6 | 55 | 9 | 22 | 132 | False | 13 | False |
| BLUAIUSDT | 7 | 20 | 40 | 13 | 168 | 3 | 59 | 17 | 44 | 193 | False | 26 | False |
| JCTUSDT | 7 | 11 | -3 | 9 | 10 | 8 | -10 | 11 | -3 | 32 | False | 15 | False |
| NAORISUSDT | 7 | 15 | 15 | 8 | -32 | 6 | 27 | 15 | 15 | 63 | False | 54 | False |
| PIPPINUSDT | 7 | 26 | 137 | 9 | -91 | 3 | -10 | 22 | 128 | 230 | False | 43 | False |
| ZEREBROUSDT | 7 | 12 | 75 | 7 | 176 | 9 | 220 | 12 | 75 | 263 | False | 66 | False |
| EVAAUSDT | 6 | 15 | 30 | 9 | 1 | 8 | 89 | 14 | 13 | 96 | False | 29 | True |
| TRADOORUSDT | 6 | 40 | 390 | 29 | 310 | 30 | 234 | 19 | 123 | 697 | False | 209 | False |
| HUSDT | 5 | 8 | 72 | 3 | 17 | 9 | 163 | 8 | 72 | 102 | False | 24 | False |
| LYNUSDT | 5 | 20 | 119 | 16 | 124 | 24 | 121 | 19 | 114 | 352 | False | 90 | False |
| MUSDT | 5 | 14 | 117 | 5 | 49 | 5 | 70 | 12 | 100 | 302 | False | 65 | False |
| BANKUSDT | 4 | 35 | -49 | 15 | 296 | 9 | 224 | 19 | 51 | 110 | False | 207 | False |
| BTRUSDT | 4 | 12 | -2 | 6 | -96 | 0 | 0 | 10 | -19 | 76 | False | 34 | False |
| ICNTUSDT | 4 | 17 | 70 | 8 | -28 | 3 | -47 | 13 | 54 | 74 | False | 31 | False |
| JELLYJELLYUSDT | 4 | 11 | 36 | 2 | 24 | 2 | 35 | 10 | 30 | 99 | False |  | False |
| KOMAUSDT | 4 | 19 | 18 | 5 | 94 | 4 | 172 | 13 | 81 | 267 | False | 27 | False |
| PTBUSDT | 4 | 14 | -112 | 14 | -66 | 22 | 106 | 12 | -137 | -82 | False | 23 | False |
| QUSDT | 4 | 63 | -21 | 31 | -5 | 36 | 81 | 11 | 26 | 218 | False | 142 | False |
| TAKEUSDT | 4 | 14 | 7 | 7 | 117 | 4 | 10 | 10 | -18 | 63 | False | 62 | False |
| XNYUSDT | 4 | 6 | 13 | 4 | 21 | 1 | 2 | 6 | 13 | 34 | False | 20 | False |
| AIOTUSDT | 3 | 6 | 28 | 7 | 131 | 5 | 95 | 6 | 28 | 169 | False | 31 | False |
| ARCUSDT | 3 | 9 | 31 | 1 | 6 | 2 | 11 | 7 | 22 | 138 | False | 15 | False |
| BLESSUSDT | 3 | 8 | 43 | 0 | 0 | 0 | 0 | 7 | 30 | 96 | False | -11 | True |
| BROCCOLIF3BUSDT | 3 | 8 | 87 | 4 | 21 | 4 | -12 | 8 | 87 | 167 | False | 15 | False |
| DEXEUSDT | 3 | 23 | 41 | 7 | 83 | 7 | 113 | 11 | -30 | 68 | False | 142 | False |
| EPICUSDT | 3 | 8 | 34 | 5 | 19 | 4 | -50 | 8 | 34 | 100 | False | 54 | False |
| FHEUSDT | 3 | 9 | 59 | 2 | 39 | 8 | 235 | 7 | 40 | 107 | False | 68 | False |
| HANAUSDT | 3 | 3 | 2 | 0 | 0 | 0 | 0 | 3 | 2 | 36 | False |  | False |
| HEMIUSDT | 3 | 8 | 16 | 1 | 2 | 2 | 8 | 8 | 16 | 32 | False |  | False |
| IRYSUSDT | 3 | 11 | 153 | 13 | 586 | 19 | 746 | 10 | 142 | 235 | False | 292 | False |
| MYXUSDT | 3 | 7 | -28 | 4 | 23 | 6 | 50 | 7 | -28 | 16 | False | 10 | False |
| NFPUSDT | 3 | 15 | -157 | 7 | -190 | 25 | -154 | 11 | -202 | -4 | False | 59 | False |
| ONEUSDT | 3 | 6 | 24 | 0 | 0 | 0 | 0 | 6 | 24 | 76 | False |  | False |
| POWERUSDT | 3 | 21 | -320 | 9 | -182 | 8 | -176 | 13 | -201 | -15 | False | -65 | False |
| PROMUSDT | 3 | 8 | -36 | 5 | 42 | 8 | 72 | 6 | -0 | -5 | False | 12 | False |
| TACUSDT | 3 | 17 | 187 | 7 | 204 | 11 | 386 | 9 | 99 | 448 | False | 48 | False |
| TSTUSDT | 3 | 5 | -1 | 4 | -20 | 4 | -48 | 5 | -1 | 8 | False | 3 | False |
| ARIAUSDT | 2 | 10 | 107 | 2 | 17 | 1 | 22 | 8 | 98 | 293 | False | 2 | True |
| BUSDT | 2 | 6 | 43 | 2 | 20 | 2 | 32 | 4 | 27 | 81 | False | 35 | False |
| CHILLGUYUSDT | 2 | 2 | 3 | 0 | 0 | 0 | 0 | 2 | 3 | 9 | False |  | False |
| RESOLVUSDT | 2 | 4 | 12 | 0 | 0 | 3 | 7 | 4 | 12 | 32 | False |  | False |
| RIFUSDT | 2 | 6 | 29 | 0 | 0 | 0 | 0 | 5 | 26 | 59 | False |  | False |
| SWARMSUSDT | 2 | 13 | 87 | 11 | 150 | 14 | 113 | 8 | 54 | 159 | False | 62 | False |
| SYNUSDT | 2 | 3 | 8 | 1 | 10 | 1 | 7 | 3 | 8 | 60 | False | 10 | True |
| UBUSDT | 2 | 5 | 1 | 4 | 32 | 3 | 19 | 5 | 1 | 16 | False | 12 | False |
| USELESSUSDT | 2 | 6 | -39 | 1 | -8 | 0 | 0 | 6 | -39 | 37 | False |  | False |
| 币安人生USDT | 2 | 6 | 19 | 2 | 14 | 2 | 11 | 4 | 0 | 30 | False | 31 | False |
| 1000RATSUSDT | 1 | 1 | 3 | 0 | 0 | 0 | 0 | 1 | 3 | 6 | False |  | False |
| AIOUSDT | 1 | 1 | 5 | 0 | 0 | 0 | 0 | 1 | 5 | 44 | False |  | False |
| APRUSDT | 1 | 2 | 4 | 0 | 0 | 0 | 0 | 2 | 4 | 15 | False |  | False |
| AVAAIUSDT | 1 | 2 | 3 | 0 | 0 | 0 | 0 | 2 | 3 | 21 | False |  | False |
| BANUSDT | 1 | 2 | 0 | 0 | 0 | 0 | 0 | 2 | 0 | 1 | False |  | False |
| BARDUSDT | 1 | 1 | -15 | 1 | -0 | 0 | 0 | 1 | -15 | -3 | False |  | False |
| DUSKUSDT | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 2 | False |  | False |
| HEIUSDT | 1 | 1 | 7 | 0 | 0 | 0 | 0 | 1 | 7 | 42 | False |  | False |
| MITOUSDT | 1 | 2 | -8 | 0 | 0 | 0 | 0 | 2 | -8 | 16 | False |  | False |
| SCRTUSDT | 1 | 1 | 52 | 3 | 72 | 9 | 219 | 1 | 52 | 100 | False | 45 | True |
| SCRUSDT | 1 | 1 | 6 | 0 | 0 | 0 | 0 | 1 | 6 | 28 | False |  | False |
| SOPHUSDT | 1 | 1 | 6 | 1 | 6 | 1 | 8 | 1 | 6 | 23 | False | 6 | False |
| STORJUSDT | 1 | 8 | 45 | 4 | 38 | 1 | 1 | 3 | 15 | 155 | False | 39 | False |
| TOWNSUSDT | 1 | 1 | 6 | 0 | 0 | 0 | 0 | 1 | 6 | 80 | False |  | False |
| TRUTHUSDT | 1 | 12 | 18 | 6 | 66 | 7 | 30 | 6 | 12 | 119 | False | 31 | False |
| TUTUSDT | 1 | 2 | 5 | 0 | 0 | 0 | 0 | 2 | 5 | 10 | False |  | False |
| VANRYUSDT | 1 | 3 | 28 | 0 | 0 | 0 | 0 | 3 | 28 | 44 | False |  | False |
| XPINUSDT | 1 | 1 | -5 | 0 | 0 | 0 | 0 | 1 | -5 | -5 | False |  | False |

## Per coin, the headline row, the last two months

| coin | episodes | fills | usd | v2_fills_same | v2_usd_same | bdeep_fills | bdeep_usd | cap_fills | cap_usd | n1_p95 | above_n1 | n2_p95 | above_n2 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| AINUSDT | 9 | 97 | 205 | 53 | 134 | 47 | 172 | 39 | -29 | 645 | False | 205 | False |
| BULLAUSDT | 7 | 15 | -2 | 10 | 115 | 19 | 160 | 12 | -41 | 172 | False | 56 | False |
| UAIUSDT | 7 | 22 | 88 | 17 | -113 | 19 | -154 | 20 | 78 | 290 | False | 160 | False |
| BRUSDT | 5 | 65 | 518 | 16 | 366 | 17 | 380 | 19 | 90 | 1008 | False | 334 | False |
| AGTUSDT | 4 | 30 | 41 | 23 | 51 | 65 | 242 | 14 | -2 | 169 | False | 31 | True |
| AKEUSDT | 4 | 9 | 24 | 4 | 164 | 1 | 48 | 8 | 4 | 257 | False | 29 | False |
| LYNUSDT | 3 | 12 | 72 | 14 | 97 | 16 | 22 | 12 | 72 | 263 | False | 46 | False |
| ONEUSDT | 3 | 6 | 24 | 0 | 0 | 0 | 0 | 6 | 24 | 76 | False |  | False |
| PLAYUSDT | 3 | 7 | 24 | 0 | 0 | 0 | 0 | 7 | 24 | 26 | False |  | False |
| AIOTUSDT | 2 | 4 | -11 | 2 | 27 | 2 | 43 | 4 | -11 | -4 | False |  | False |
| ARCUSDT | 2 | 2 | 7 | 0 | 0 | 0 | 0 | 2 | 7 | 73 | False |  | False |
| BTRUSDT | 2 | 2 | 9 | 0 | 0 | 0 | 0 | 2 | 9 | 21 | False |  | False |
| IRYSUSDT | 2 | 10 | 167 | 12 | 586 | 19 | 746 | 9 | 156 | 258 | False | 292 | False |
| PTBUSDT | 2 | 11 | -115 | 6 | -33 | 16 | 112 | 9 | -140 | -84 | False | 23 | False |
| QUSDT | 2 | 59 | -37 | 31 | -5 | 36 | 81 | 7 | 9 | 212 | False | 143 | False |
| 4USDT | 1 | 1 | -2 | 0 | 0 | 0 | 0 | 1 | -2 | 4 | False |  | False |
| ARIAUSDT | 1 | 3 | 20 | 2 | 17 | 1 | 22 | 3 | 20 | 142 | False |  | False |
| BLESSUSDT | 1 | 1 | 8 | 0 | 0 | 0 | 0 | 1 | 8 | 64 | False |  | False |
| DUSKUSDT | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 2 | False |  | False |
| EPICUSDT | 1 | 3 | 24 | 2 | 27 | 2 | 47 | 3 | 24 | 58 | False | 27 | False |
| ESPORTSUSDT | 1 | 3 | -6 | 0 | 0 | 0 | 0 | 3 | -6 | 6 | False | 2 | False |
| HEMIUSDT | 1 | 2 | 2 | 0 | 0 | 0 | 0 | 2 | 2 | 11 | False |  | False |
| HUSDT | 1 | 1 | 7 | 0 | 0 | 0 | 0 | 1 | 7 | 8 | False |  | False |
| ICNTUSDT | 1 | 8 | 47 | 7 | -29 | 3 | -47 | 5 | 31 | 47 | False | 26 | False |
| MYXUSDT | 1 | 3 | -45 | 1 | -2 | 2 | 23 | 3 | -45 | -12 | False | -2 | False |
| SCRUSDT | 1 | 1 | 6 | 0 | 0 | 0 | 0 | 1 | 6 | 28 | False |  | False |
| SOPHUSDT | 1 | 1 | 6 | 1 | 6 | 1 | 8 | 1 | 6 | 23 | False | 6 | False |
| TOWNSUSDT | 1 | 1 | 6 | 0 | 0 | 0 | 0 | 1 | 6 | 80 | False |  | False |
| TRUTHUSDT | 1 | 12 | 18 | 6 | 66 | 7 | 30 | 6 | 12 | 118 | False | 31 | False |
| TSTUSDT | 1 | 2 | 5 | 0 | 0 | 0 | 0 | 2 | 5 | 9 | False |  | False |
| UBUSDT | 1 | 1 | 11 | 0 | 0 | 0 | 0 | 1 | 11 | 23 | False |  | False |
| USELESSUSDT | 1 | 2 | -9 | 0 | 0 | 0 | 0 | 2 | -9 | -5 | False |  | False |
| XNYUSDT | 1 | 2 | 0 | 1 | 10 | 0 | 0 | 2 | 0 | 12 | False |  | False |
| ZEREBROUSDT | 1 | 2 | 10 | 1 | 24 | 0 | 0 | 2 | 10 | 27 | False |  | False |

## Reconcile (setting 0 of this run against the stored v2 headline fills)

| item | fills | value |
|---|---|---|
| stored v2 headline fills (setting 4, rule a) | 830 |  |
| this run, setting 0 | 830 |  |
| matched on (coin, side, rung, entry time) | 830 |  |
| only in this run | 0 |  |
| only in the stored v2 set | 0 |  |
| max |net bps difference| over the matched | 830 | 2.27374e-13 |
| max |exit time difference| ms over the matched | 830 | 0 |

Windows by status (0 ok, 1 gap, 2 short, 4 no ladder): {0.0: 5713}.

