## TK-932 books — spot + futures full L2 (CryptoHFTData) at the spot wick (t_w − 5 s / + 60 s) and the futures entry (t_e − 5 s), 1 % band of the level, entries from 28.06.2025

Spot: bid $ k below L_s / ask $ k above L_s · bid share; wall hit = a spot bid wall (≥ 3 × mean level and ≥ 10 % of the band) in [wick low − 5 bp, L_s] at t_w − 5 s; emptiness = no bid wall and bid share < 0,4. Gaps = chain breaks spot / futures (spot book is warm: diffs only). Gate: spot replay best bid / ask contains the last spot trade before the query in 39 of 40 states (MAV: 6 bp off after 2,6 s without trades).

| kind | coin | signal UTC | line | $ | spot wick low bp of L_s | spot best bid at t_w − 5 s bp | spot bid / ask k$ · share (t_w − 5 s) | wall hit at bp · $ | class | spot t_w + 60 s | futures bid / ask k$ · share (t_w − 5 s) | futures bid walls | futures at entry − 5 s | gaps s/f |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| E1 | AVAXUSDT | 2026-02-05 18:32 | minus | -2.2 | -11.5 | +0.0 | 590 / 483 · 0.55 | –  | neither | 616 / 392 · 0.61 | 2204 / 1227 · 0.64 | 0 | 1579 / 641 · 0.71 | 0/0 |
| A | BARDUSDT | 2026-02-27 01:00 | win | +0.6 | -16.7 | +13.4 | 70 / 62 · 0.53 | –  | neither | 63 / 35 · 0.64 | 156 / 7 · 0.96 | 2 | 115 / 62 · 0.65 | 0/0 |
| E1 | BEAMXUSDT | 2026-11-02 16:10 | minus | -2.5 | -47.6 | +14.5 | 82 / 55 · 0.60 | -47.6 · 8.7k | wall | 82 / 57 · 0.59 | 229 / 131 · 0.64 | 0 | 228 / 76 · 0.75 | 2/0 |
| E1 | BROCCOLI714USDT | 2026-09-23 09:36 | minus | -2.6 | -16.6 | -4.2 | 24 / 25 · 0.48 | –  | neither | 26 / 12 · 0.68 | 82 / 31 · 0.73 | 0 | 83 / 14 · 0.86 | 0/0 |
| E1 | ENAUSDT | 2025-07-30 00:41 | minus | -6.8 | -9.0 | +32.5 | 1262 / 652 · 0.66 | –  | neither | 1435 / 831 · 0.63 | 4217 / 1410 · 0.75 | 1 | 4408 / 1437 · 0.75 | 0/0 |
| E1 | ENAUSDT | 2026-12-04 14:47 | win | +2.6 | -10.4 | -10.4 | 409 / 641 · 0.39 | –  | empty | 519 / 718 · 0.42 | 2220 / 1583 · 0.58 | 2 | 2152 / 950 · 0.69 | 3/0 |
| E1 | ETHFIUSDT | 2026-08-24 13:49 | stop | -31.6 | -18.0 | +45.7 | 139 / 28 · 0.83 | –  | neither | 93 / 12 · 0.88 | 267 / 59 · 0.82 | 0 | 336 / 44 · 0.89 | 2/0 |
| E1 | GIGGLEUSDT | 2025-10-28 09:45 | win | +13.8 | -19.8 | +25.7 | 117 / 86 · 0.57 | –  | neither | 21 / 11 · 0.67 | 269 / 217 · 0.55 | 1 | 276 / 137 · 0.67 | 0/0 |
| A | MAVUSDT | 2025-11-23 15:58 | minus | -1.9 | -10.8 | +5.4 | 27 / 28 · 0.50 | –  | neither | 34 / 18 · 0.66 | 127 / 47 · 0.73 | 0 | 107 / 43 · 0.71 | 0/0 |
| A | MLNUSDT | 2025-11-29 16:38 | minus | -0.6 | -29.1 | +4.2 | 33 / 20 · 0.62 | –  | neither | 41 / 17 · 0.71 | 105 / 78 · 0.57 | 1 | 70 / 7 · 0.91 | 1/0 |
| E1 | MORPHOUSDT | 2026-02-15 01:39 | minus | -3.0 | -21.9 | +14.6 | 244 / 164 · 0.60 | -14.6 · 62.1k | wall | 241 / 234 · 0.51 | 128 / 67 · 0.66 | 2 | 164 / 99 · 0.62 | 0/0 |
| E1 | NEARUSDT | 2026-06-02 02:00 | minus | -4.0 | -19.4 | -3.9 | 425 / 297 · 0.59 | –  | neither | 445 / 227 · 0.66 | 1318 / 1396 · 0.49 | 0 | 1768 / 614 · 0.74 | 1/0 |
| A | PLUMEUSDT | 2025-10-11 16:35 | win | +13.2 | -10.8 | +110.8 | 187 / 0 · 1.00 | –  | neither | 151 / 0 · 1.00 | 371 / 0 · 1.00 | 3 | 300 / 27 · 0.92 | 0/0 |
| A | STEEMUSDT | 2026-05-06 03:21 | minus | -0.2 | -36.1 | -8.4 | 38 / 94 · 0.29 | –  | neither | 96 / 1 · 0.99 | 68 / 0 · 1.00 | 1 | 45 / 24 · 0.65 | 0/0 |
| A | THEUSDT | 2026-08-10 07:10 | win | +29.1 | -8.8 | +6.5 | 17 / 8 · 0.67 | –  | neither | 17 / 7 · 0.72 | 17 / 7 · 0.71 | 2 | 23 / 12 · 0.66 | 0/0 |
| A | TUSDT | 2026-07-14 00:40 | stop | -32.4 | -27.2 | -27.2 | 20 / 12 · 0.62 | –  | neither | 21 / 11 · 0.65 | 180 / 64 · 0.74 | 0 | 156 / 36 · 0.81 | 0/0 |
| E1 | TWTUSDT | 2025-10-08 15:58 | minus | -0.5 | -8.8 | +36.2 | 157 / 56 · 0.73 | –  | neither | 155 / 68 · 0.70 | 299 / 57 · 0.84 | 1 | 299 / 57 · 0.84 | 0/1 |
| E1 | USTCUSDT | 2025-12-11 14:30 | minus | -0.0 | -43.0 | +10.8 | 74 / 43 · 0.63 | –  | neither | 60 / 49 · 0.55 | 107 / 99 · 0.52 | 0 | 100 / 80 · 0.56 | 0/0 |
| E1 | XPLUSDT | 2025-09-30 07:30 | minus | -3.6 | -4.5 | +3.6 | 2482 / 1945 · 0.56 | –  | neither | 2143 / 1998 · 0.52 | 10720 / 2505 · 0.81 | 2 | 9623 / 1711 · 0.85 | 0/0 |
| E1 | XVGUSDT | 2025-11-16 08:40 | win | +2.3 | -5.3 | -2.6 | 79 / 68 · 0.54 | –  | neither | 78 / 75 · 0.51 | 128 / 156 · 0.45 | 0 | 156 / 96 · 0.62 | 0/0 |
