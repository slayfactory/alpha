# TK-927 — order book around trades and non-breaks: counts

Events: 787 trades (K5N engine 2025 + 2026 + paper-bot forward), 1581 non-breaks (touch pivots of the traded levels).
Cell = count (exp = expected from the row total × the column share, i.e. no difference between outcomes). Cuts fixed before the outcome join.

## Bids within 1 % below the mid at the event, vs the coin's own 24 h normal

| outcome | n | wall | normal | thin | no data |
|---|---|---|---|---|---|
| win | 441 | 40 (exp 38.8) | 382 (exp 382.3) | 8 (exp 8.9) | 11 |
| small loss | 282 | 32 (exp 25.3) | 245 (exp 248.9) | 3 (exp 5.8) | 2 |
| stop | 64 | 6 (exp 5.4) | 52 (exp 53.3) | 2 (exp 1.2) | 4 |
| non-break (touch held) | 1581 | 131 (exp 139.5) | 1381 (exp 1375.4) | 35 (exp 32.0) | 34 |
| all | 2368 | 209 | 2060 | 48 | 51 |

2025:

| outcome | n | wall | normal | thin | no data |
|---|---|---|---|---|---|
| win | 239 | 16 (exp 16.0) | 209 (exp 210.8) | 6 (exp 4.2) | 8 |
| small loss | 167 | 16 (exp 11.6) | 149 (exp 152.4) | 2 (exp 3.0) | 0 |
| stop | 44 | 4 (exp 2.9) | 37 (exp 38.3) | 1 (exp 0.8) | 2 |
| non-break (touch held) | 906 | 56 (exp 61.5) | 815 (exp 808.5) | 15 (exp 16.0) | 20 |
| all | 1356 | 92 | 1210 | 24 | 30 |

2026:

| outcome | n | wall | normal | thin | no data |
|---|---|---|---|---|---|
| win | 202 | 24 (exp 23.5) | 173 (exp 170.7) | 2 (exp 4.8) | 3 |
| small loss | 115 | 16 (exp 13.3) | 96 (exp 96.9) | 1 (exp 2.7) | 2 |
| stop | 20 | 2 (exp 2.1) | 15 (exp 15.4) | 1 (exp 0.4) | 2 |
| non-break (touch held) | 675 | 75 (exp 78.0) | 566 (exp 567.0) | 20 (exp 16.0) | 14 |
| all | 1012 | 117 | 850 | 24 | 21 |

## Bids within 0,2 % below the mid (the band the level sits in or just above)

| outcome | n | wall | normal | thin | no data |
|---|---|---|---|---|---|
| win | 441 | 23 (exp 23.2) | 162 (exp 155.0) | 8 (exp 14.8) | 248 |
| small loss | 282 | 11 (exp 13.3) | 90 (exp 89.1) | 10 (exp 8.5) | 171 |
| stop | 64 | 1 (exp 2.0) | 15 (exp 13.7) | 1 (exp 1.3) | 47 |
| non-break (touch held) | 1581 | 81 (exp 77.4) | 508 (exp 517.2) | 55 (exp 49.4) | 937 |
| all | 2368 | 116 | 775 | 74 | 1403 |

2025:

| outcome | n | wall | normal | thin | no data |
|---|---|---|---|---|---|
| win | 239 | 0 (exp 0.0) | 0 (exp 0.0) | 0 (exp 0.0) | 239 |
| small loss | 167 | 0 (exp 0.0) | 0 (exp 0.0) | 0 (exp 0.0) | 167 |
| stop | 44 | 0 (exp 0.0) | 0 (exp 0.0) | 0 (exp 0.0) | 44 |
| non-break (touch held) | 906 | 0 (exp 0.0) | 0 (exp 0.0) | 0 (exp 0.0) | 906 |
| all | 1356 | 0 | 0 | 0 | 1356 |

2026:

| outcome | n | wall | normal | thin | no data |
|---|---|---|---|---|---|
| win | 202 | 23 (exp 23.2) | 162 (exp 155.0) | 8 (exp 14.8) | 9 |
| small loss | 115 | 11 (exp 13.3) | 90 (exp 89.1) | 10 (exp 8.5) | 4 |
| stop | 20 | 1 (exp 2.0) | 15 (exp 13.7) | 1 (exp 1.3) | 3 |
| non-break (touch held) | 675 | 81 (exp 77.4) | 508 (exp 517.2) | 55 (exp 49.4) | 31 |
| all | 1012 | 116 | 775 | 74 | 47 |

## Bids within 1 %: last snapshot before → last snapshot within +60 s

| outcome | n | eaten | flat | built | no data |
|---|---|---|---|---|---|
| win | 441 | 91 (exp 71.0) | 301 (exp 320.8) | 35 (exp 35.2) | 14 |
| small loss | 282 | 48 (exp 45.9) | 207 (exp 207.3) | 21 (exp 22.8) | 6 |
| stop | 64 | 4 (exp 9.8) | 51 (exp 44.3) | 4 (exp 4.9) | 5 |
| non-break (touch held) | 1581 | 238 (exp 254.3) | 1162 (exp 1148.6) | 129 (exp 126.1) | 52 |
| all | 2368 | 381 | 1721 | 189 | 77 |

2025:

| outcome | n | eaten | flat | built | no data |
|---|---|---|---|---|---|
| win | 239 | 35 (exp 28.7) | 174 (exp 183.5) | 22 (exp 18.8) | 8 |
| small loss | 167 | 29 (exp 20.4) | 124 (exp 130.3) | 11 (exp 13.4) | 3 |
| stop | 44 | 3 (exp 5.2) | 36 (exp 33.4) | 3 (exp 3.4) | 2 |
| non-break (touch held) | 906 | 96 (exp 108.7) | 709 (exp 695.9) | 71 (exp 71.4) | 30 |
| all | 1356 | 163 | 1043 | 107 | 43 |

2026:

| outcome | n | eaten | flat | built | no data |
|---|---|---|---|---|---|
| win | 202 | 56 (exp 43.7) | 127 (exp 135.9) | 13 (exp 16.4) | 6 |
| small loss | 115 | 19 (exp 25.0) | 83 (exp 77.6) | 10 (exp 9.4) | 3 |
| stop | 20 | 1 (exp 3.8) | 15 (exp 11.8) | 1 (exp 1.4) | 3 |
| non-break (touch held) | 675 | 142 (exp 145.6) | 453 (exp 452.7) | 58 (exp 54.8) | 22 |
| all | 1012 | 218 | 678 | 82 | 34 |

## Resolution actually seen

bookDepth snapshots inside [−60 s, +60 s]: 0: 40, 1: 17, 2: 27, 3: 168, 4: 2014, 5: 102

## Pictures (fixed example rule; png next to this file)

| # | file | coin | time GMT+4 | outcome | $ | bids ≤ 1 % | ≤ 0,2 % | after 60 s |
|---|---|---|---|---|---|---|---|---|
| 1 | [01-win-EVAAUSDT-20251116-200202.png](01-win-EVAAUSDT-20251116-200202.png) | EVAAUSDT | 16.11.2025 20:02:02 | win | 91.2132 | normal ×1.49 | no data ×nan | eaten |
| 2 | [02-win-GWEIUSDT-20260726-081638.png](02-win-GWEIUSDT-20260726-081638.png) | GWEIUSDT | 26.07.2026 08:16:38 | win | 78.7702 | normal ×0.90 | normal ×0.82 | flat |
| 3 | [03-win-CKBUSDT-20261012-090401.png](03-win-CKBUSDT-20261012-090401.png) | CKBUSDT | 12.10.2026 09:04:01 | win | 2.3279 | normal ×1.57 | normal ×1.08 | eaten |
| 4 | [04-win-CUDISUSDT-20250916-081613.png](04-win-CUDISUSDT-20250916-081613.png) | CUDISUSDT | 16.09.2025 08:16:13 | win | 21.7329 | normal ×1.14 | no data ×nan | flat |
| 5 | [05-stop-CUSDT-20250729-054903.png](05-stop-CUSDT-20250729-054903.png) | CUSDT | 29.07.2025 05:49:03 | stop | -105.1284 | normal ×0.83 | no data ×nan | built |
| 6 | [06-stop-GUAUSDT-20260620-224432.png](06-stop-GUAUSDT-20260620-224432.png) | GUAUSDT | 20.06.2026 22:44:32 | stop | -76.3206 | normal ×1.06 | normal ×0.67 | flat |
| 7 | [07-stop-SIRENUSDT-20260227-041333.png](07-stop-SIRENUSDT-20260227-041333.png) | SIRENUSDT | 27.02.2026 04:13:33 | stop | -76.2198 | normal ×1.40 | normal ×1.41 | flat |
| 8 | [08-stop-PIPPINUSDT-20250906-131213.png](08-stop-PIPPINUSDT-20250906-131213.png) | PIPPINUSDT | 06.09.2025 13:12:13 | stop | -35.4828 | wall ×5.74 | no data ×nan | flat |
| 9 | [09-loss-BSBUSDT-20260424-091144.png](09-loss-BSBUSDT-20260424-091144.png) | BSBUSDT | 24.04.2026 09:11:44 | small loss | -0.2893 | normal ×1.16 | normal ×0.96 | eaten |
| 10 | [10-loss-FUSDT-20251222-042034.png](10-loss-FUSDT-20251222-042034.png) | FUSDT | 22.12.2025 04:20:34 | small loss | -0.1734 | normal ×0.72 | no data ×nan | flat |
| 11 | [11-touch-GUAUSDT-20260703-140606.png](11-touch-GUAUSDT-20260703-140606.png) | GUAUSDT | 03.07.2026 14:06:06 | non-break (touch held) |  | wall ×3.11 | normal ×0.59 | eaten |
| 12 | [12-touch-MAGICUSDT-20250805-051142.png](12-touch-MAGICUSDT-20250805-051142.png) | MAGICUSDT | 05.08.2025 05:11:42 | non-break (touch held) |  | normal ×1.08 | no data ×nan | flat |
| 13 | [13-touch-LYNUSDT-20260106-112316.png](13-touch-LYNUSDT-20260106-112316.png) | LYNUSDT | 06.01.2026 11:23:16 | non-break (touch held) |  | normal ×1.54 | no data ×nan | flat |
| 14 | [14-touch-AIGENSYNUSDT-20260501-083833.png](14-touch-AIGENSYNUSDT-20260501-083833.png) | AIGENSYNUSDT | 01.05.2026 08:38:33 | non-break (touch held) |  | normal ×1.37 | normal ×0.77 | flat |
| 15 | [15-bot-BTCUSDT-20261205-163044.png](15-bot-BTCUSDT-20261205-163044.png) | BTCUSDT | 05.12.2026 16:30:44 | small loss | -0.8106 | normal ×0.97 | thin ×0.41 | flat |
| 16 | [16-bot-LITUSDT-20261205-195600.png](16-bot-LITUSDT-20261205-195600.png) | LITUSDT | 05.12.2026 19:56:00 | small loss | -2.396 | normal ×1.36 | normal ×0.82 | eaten |
