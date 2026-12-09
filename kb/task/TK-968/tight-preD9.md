# TK-968 P-3 — the tighter stop after a stop-coming fire (**pre-D9, post-hoc, не движок**; amendment 11c, Fable T2; fire-price fix of the critic on PS-1297)

Fired base trades of the 12 stop-be fire cells, lot-1 entry price, no slot knock-ons, fees not re-priced. Frames come every 250 ms. Per X: **later hit** = the fire frame is inside entry + X bps and a later frame (before the exit) reaches it → exit at −X («без проскальзывания»); **already beyond at the fire** = the fire frame's price is already ≥ entry + X → the exit is at the FIRE frame price (loss = the fire's adverse bps), counted separately. Δ $ per $1 500 position, estimated: a hit trade's loss − the base gross P&L (positive when the base loss is cut, negative when a base win is cut). Return = the frame price ≤ the entry price after the fire, the exit at the entry (≈ 0 gross) − the base gross P&L.

| cell | year | fired | X 100: later hit stop / small / win · Δ $ | X 100: already beyond at the fire stop / small / win (n) · Δ $ | X 150: later hit stop / small / win · Δ $ | X 150: already beyond at the fire stop / small / win (n) · Δ $ | return: stop / small / win · Δ $ |
|---|---|---|---|---|---|---|---|
| 301 W N q2 | 2025 | 18 | 6 / 4 / 1 · +33 | 0 / 0 / 0 (0) · +0 | 6 / 1 / 0 · +33 | 0 / 0 / 0 (0) · +0 | 2 / 6 / 6 · +2 |
| 301 W N q2 | 2026 | 22 | 4 / 6 / 4 · -149 | 0 / 0 / 3 (3) · -115 | 4 / 3 / 1 · -80 | 0 / 0 / 0 (0) · +0 | 0 / 7 / 8 · -156 |
| 302 W N q5 | 2025 | 30 | 7 / 6 / 4 · -46 | 1 / 0 / 0 (1) · +12 | 8 / 2 / 1 · -2 | 0 / 0 / 0 (0) · +0 | 2 / 7 / 13 · -96 |
| 302 W N q5 | 2026 | 43 | 7 / 8 / 6 · -185 | 1 / 2 / 4 (7) · -207 | 8 / 4 / 3 · -133 | 0 / 1 / 0 (1) · -20 | 0 / 11 / 17 · -276 |
| 303 W N q10 | 2025 | 64 | 13 / 6 / 8 · -55 | 1 / 0 / 2 (3) · -45 | 14 / 2 / 3 · -0 | 0 / 0 / 0 (0) · +0 | 3 / 15 / 31 · -246 |
| 303 W N q10 | 2026 | 63 | 9 / 9 / 10 · -311 | 1 / 3 / 2 (6) · -132 | 10 / 5 / 3 · -136 | 0 / 1 / 0 (1) · -22 | 0 / 17 / 27 · -427 |
| 304 W A q2 | 2025 | 17 | 5 / 2 / 1 · +36 | 0 / 0 / 0 (0) · +0 | 5 / 1 / 0 · +22 | 0 / 0 / 0 (0) · +0 | 1 / 4 / 8 · -67 |
| 304 W A q2 | 2026 | 15 | 5 / 5 / 0 · +9 | 0 / 0 / 1 (1) · -55 | 5 / 3 / 0 · -20 | 0 / 0 / 0 (0) · +0 | 0 / 5 / 4 · -46 |
| 305 W A q5 | 2025 | 31 | 7 / 2 / 3 · -18 | 1 / 1 / 0 (2) · -4 | 8 / 2 / 1 · -33 | 0 / 0 / 0 (0) · +0 | 1 / 7 / 14 · -206 |
| 305 W A q5 | 2026 | 36 | 6 / 7 / 7 · -200 | 0 / 0 / 1 (1) · -26 | 6 / 4 / 1 · -67 | 0 / 0 / 0 (0) · +0 | 0 / 10 / 16 · -170 |
| 306 W A q10 | 2025 | 48 | 11 / 7 / 4 · -53 | 1 / 1 / 0 (2) · -8 | 12 / 3 / 1 · -21 | 0 / 0 / 0 (0) · +0 | 1 / 13 / 20 · -275 |
| 306 W A q10 | 2026 | 65 | 9 / 8 / 12 · -281 | 0 / 1 / 0 (1) · -19 | 9 / 4 / 3 · -80 | 0 / 0 / 0 (0) · +0 | 0 / 16 / 33 · -435 |
| 307 WW N q2 | 2025 | 21 | 1 / 0 / 0 · +17 | 11 / 3 / 6 (20) · -94 | 9 / 1 / 3 · +6 | 3 / 1 / 1 (5) · -35 | 1 / 2 / 4 · -10 |
| 307 WW N q2 | 2026 | 21 | 2 / 3 / 3 · -111 | 6 / 4 / 3 (13) · -66 | 6 / 5 / 1 · -59 | 2 / 0 / 1 (3) · -43 | 0 / 6 / 6 · -70 |
| 308 WW N q5 | 2025 | 29 | 1 / 0 / 1 · -6 | 13 / 4 / 9 (26) · -130 | 14 / 1 / 5 · -2 | 0 / 1 / 1 (2) · -53 | 1 / 3 / 8 · -18 |
| 308 WW N q5 | 2026 | 27 | 3 / 4 / 3 · -109 | 7 / 3 / 4 (14) · -63 | 8 / 5 / 2 · -79 | 2 / 0 / 0 (2) · +12 | 0 / 7 / 8 · -114 |
| 309 WW N q10 | 2025 | 38 | 4 / 4 / 4 · -75 | 12 / 3 / 6 (21) · -29 | 15 / 2 / 6 · -48 | 1 / 0 / 0 (1) · +5 | 1 / 7 / 11 · -78 |
| 309 WW N q10 | 2026 | 31 | 3 / 6 / 6 · -196 | 7 / 2 / 3 (12) · -32 | 9 / 5 / 3 · -102 | 1 / 0 / 0 (1) · +8 | 0 / 8 / 11 · -156 |
| 310 WW A q2 | 2025 | 18 | 3 / 3 / 1 · -5 | 5 / 3 / 2 (10) · -89 | 5 / 0 / 0 · +44 | 3 / 1 / 1 (5) · -43 | 2 / 5 / 3 · +47 |
| 310 WW A q2 | 2026 | 8 | 0 / 1 / 2 · -77 | 4 / 1 / 0 (5) · +24 | 3 / 2 / 0 · -18 | 1 / 0 / 0 (1) · +4 | 0 / 2 / 2 · -33 |
| 311 WW A q5 | 2025 | 27 | 5 / 4 / 4 · -65 | 6 / 3 / 1 (10) · -23 | 9 / 1 / 2 · -5 | 2 / 0 / 0 (2) · +13 | 3 / 5 / 7 · +3 |
| 311 WW A q5 | 2026 | 16 | 2 / 3 / 2 · -75 | 5 / 2 / 1 (8) · -31 | 4 / 3 / 0 · -31 | 3 / 0 / 0 (3) · +9 | 0 / 5 / 3 · -35 |
| 312 WW A q10 | 2025 | 54 | 7 / 7 / 5 · -100 | 11 / 2 / 7 (20) · -119 | 15 / 4 / 6 · -92 | 3 / 0 / 2 (5) · -87 | 3 / 11 / 19 · -114 |
| 312 WW A q10 | 2026 | 25 | 3 / 4 / 3 · -110 | 5 / 5 / 2 (12) · -98 | 5 / 5 / 0 · -64 | 3 / 1 / 0 (4) · -6 | 0 / 10 / 6 · -73 |

Σ of the estimated Δ $ over the 12 cells (a cell counts once per year; the cells overlap, so this is a sign check, not a money line) — total = later hits + already beyond at the fire: X 100 2025 -865 (later -337 · beyond at the fire -528, n 115) · X 100 2026 -2614 (later -1795 · beyond at the fire -820, n 83) · X 150 2025 -297 (later -98 · beyond at the fire -199, n 20) · X 150 2026 -924 (later -867 · beyond at the fire -56, n 16)

