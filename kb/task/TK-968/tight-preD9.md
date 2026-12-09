# TK-968 P-3 — the tighter stop after a stop-coming fire (**pre-D9, post-hoc, не движок**; amendment 11c, Fable T2; fire-price fix of the critic on PS-1297; Δ $ per base class on separate lines)

Fired base trades of the 12 stop-be fire cells, lot-1 entry price, no slot knock-ons, fees not re-priced. Frames come every 250 ms. Per X: **later hit** = the fire frame is inside entry + X bps and a later frame (before the exit) reaches it → exit at −X («без проскальзывания»); **already beyond at the fire** = the fire frame's price is already ≥ entry + X → the exit is at the FIRE frame price (loss = the fire's adverse bps), counted separately. Δ $ per $1 500 position, estimated: a hit trade's loss − the base gross P&L. Each cell · year · rule has one line per BASE class: **stops saved $** (the base stops that were hit; positive = the loss is cut), **small-minus $** (base non-stop trades ≤ 0 $), **wins cut $** (base wins that were hit; negative = a gain is cut), each with n, and the total beside. Return = the frame price ≤ the entry price after the fire, the exit at the entry (≈ 0 gross) − the base gross P&L, same lines.

| cell | year | fired | rule | base class line | later hit: n · Δ $ | already beyond at the fire: n · Δ $ | all hits: n · Δ $ |
|---|---|---|---|---|---|---|---|
| 301 W N q2 | 2025 | 18 | X 100 | stops saved $ | 6 · +98 | 0 · +0 | 6 · +98 |
| 301 W N q2 | 2025 | 18 | X 100 | small-minus $ | 4 · -48 | 0 · +0 | 4 · -48 |
| 301 W N q2 | 2025 | 18 | X 100 | wins cut $ | 1 · -17 | 0 · +0 | 1 · -17 |
| 301 W N q2 | 2025 | 18 | X 100 | **total** | 11 · +33 | 0 · +0 | 11 · +33 |
| 301 W N q2 | 2025 | 18 | X 150 | stops saved $ | 6 · +53 | 0 · +0 | 6 · +53 |
| 301 W N q2 | 2025 | 18 | X 150 | small-minus $ | 1 · -20 | 0 · +0 | 1 · -20 |
| 301 W N q2 | 2025 | 18 | X 150 | wins cut $ | 0 · +0 | 0 · +0 | 0 · +0 |
| 301 W N q2 | 2025 | 18 | X 150 | **total** | 7 · +33 | 0 · +0 | 7 · +33 |
| 301 W N q2 | 2025 | 18 | return | stops saved $ | — | — | 2 · +62 |
| 301 W N q2 | 2025 | 18 | return | small-minus $ | — | — | 6 · +16 |
| 301 W N q2 | 2025 | 18 | return | wins cut $ | — | — | 6 · -77 |
| 301 W N q2 | 2025 | 18 | return | **total** | — | — | 14 · +2 |
| 301 W N q2 | 2026 | 22 | X 100 | stops saved $ | 4 · +65 | 0 · +0 | 4 · +65 |
| 301 W N q2 | 2026 | 22 | X 100 | small-minus $ | 6 · -87 | 0 · +0 | 6 · -87 |
| 301 W N q2 | 2026 | 22 | X 100 | wins cut $ | 4 · -128 | 3 · -115 | 7 · -243 |
| 301 W N q2 | 2026 | 22 | X 100 | **total** | 14 · -149 | 3 · -115 | 17 · -265 |
| 301 W N q2 | 2026 | 22 | X 150 | stops saved $ | 4 · +35 | 0 · +0 | 4 · +35 |
| 301 W N q2 | 2026 | 22 | X 150 | small-minus $ | 3 · -67 | 0 · +0 | 3 · -67 |
| 301 W N q2 | 2026 | 22 | X 150 | wins cut $ | 1 · -48 | 0 · +0 | 1 · -48 |
| 301 W N q2 | 2026 | 22 | X 150 | **total** | 8 · -80 | 0 · +0 | 8 · -80 |
| 301 W N q2 | 2026 | 22 | return | stops saved $ | — | — | 0 · +0 |
| 301 W N q2 | 2026 | 22 | return | small-minus $ | — | — | 7 · +4 |
| 301 W N q2 | 2026 | 22 | return | wins cut $ | — | — | 8 · -160 |
| 301 W N q2 | 2026 | 22 | return | **total** | — | — | 15 · -156 |
| 302 W N q5 | 2025 | 30 | X 100 | stops saved $ | 7 · +114 | 1 · +12 | 8 · +126 |
| 302 W N q5 | 2025 | 30 | X 100 | small-minus $ | 6 · -80 | 0 · +0 | 6 · -80 |
| 302 W N q5 | 2025 | 30 | X 100 | wins cut $ | 4 · -81 | 0 · +0 | 4 · -81 |
| 302 W N q5 | 2025 | 30 | X 100 | **total** | 17 · -46 | 1 · +12 | 18 · -35 |
| 302 W N q5 | 2025 | 30 | X 150 | stops saved $ | 8 · +71 | 0 · +0 | 8 · +71 |
| 302 W N q5 | 2025 | 30 | X 150 | small-minus $ | 2 · -43 | 0 · +0 | 2 · -43 |
| 302 W N q5 | 2025 | 30 | X 150 | wins cut $ | 1 · -30 | 0 · +0 | 1 · -30 |
| 302 W N q5 | 2025 | 30 | X 150 | **total** | 11 · -2 | 0 · +0 | 11 · -2 |
| 302 W N q5 | 2025 | 30 | return | stops saved $ | — | — | 2 · +62 |
| 302 W N q5 | 2025 | 30 | return | small-minus $ | — | — | 7 · +16 |
| 302 W N q5 | 2025 | 30 | return | wins cut $ | — | — | 13 · -175 |
| 302 W N q5 | 2025 | 30 | return | **total** | — | — | 22 · -96 |
| 302 W N q5 | 2026 | 43 | X 100 | stops saved $ | 7 · +114 | 1 · +13 | 8 · +127 |
| 302 W N q5 | 2026 | 43 | X 100 | small-minus $ | 8 · -112 | 2 · -39 | 10 · -151 |
| 302 W N q5 | 2026 | 43 | X 100 | wins cut $ | 6 · -187 | 4 · -182 | 10 · -369 |
| 302 W N q5 | 2026 | 43 | X 100 | **total** | 21 · -185 | 7 · -207 | 28 · -393 |
| 302 W N q5 | 2026 | 43 | X 150 | stops saved $ | 8 · +71 | 0 · +0 | 8 · +71 |
| 302 W N q5 | 2026 | 43 | X 150 | small-minus $ | 4 · -86 | 1 · -20 | 5 · -106 |
| 302 W N q5 | 2026 | 43 | X 150 | wins cut $ | 3 · -118 | 0 · +0 | 3 · -118 |
| 302 W N q5 | 2026 | 43 | X 150 | **total** | 15 · -133 | 1 · -20 | 16 · -153 |
| 302 W N q5 | 2026 | 43 | return | stops saved $ | — | — | 0 · +0 |
| 302 W N q5 | 2026 | 43 | return | small-minus $ | — | — | 11 · +9 |
| 302 W N q5 | 2026 | 43 | return | wins cut $ | — | — | 17 · -285 |
| 302 W N q5 | 2026 | 43 | return | **total** | — | — | 28 · -276 |
| 303 W N q10 | 2025 | 64 | X 100 | stops saved $ | 13 · +218 | 1 · +14 | 14 · +232 |
| 303 W N q10 | 2025 | 64 | X 100 | small-minus $ | 6 · -80 | 0 · +0 | 6 · -80 |
| 303 W N q10 | 2025 | 64 | X 100 | wins cut $ | 8 · -194 | 2 · -58 | 10 · -252 |
| 303 W N q10 | 2025 | 64 | X 100 | **total** | 27 · -55 | 3 · -45 | 30 · -100 |
| 303 W N q10 | 2025 | 64 | X 150 | stops saved $ | 14 · +128 | 0 · +0 | 14 · +128 |
| 303 W N q10 | 2025 | 64 | X 150 | small-minus $ | 2 · -43 | 0 · +0 | 2 · -43 |
| 303 W N q10 | 2025 | 64 | X 150 | wins cut $ | 3 · -85 | 0 · +0 | 3 · -85 |
| 303 W N q10 | 2025 | 64 | X 150 | **total** | 19 · -0 | 0 · +0 | 19 · -0 |
| 303 W N q10 | 2025 | 64 | return | stops saved $ | — | — | 3 · +92 |
| 303 W N q10 | 2025 | 64 | return | small-minus $ | — | — | 15 · +23 |
| 303 W N q10 | 2025 | 64 | return | wins cut $ | — | — | 31 · -362 |
| 303 W N q10 | 2025 | 64 | return | **total** | — | — | 49 · -246 |
| 303 W N q10 | 2026 | 63 | X 100 | stops saved $ | 9 · +149 | 1 · +13 | 10 · +161 |
| 303 W N q10 | 2026 | 63 | X 100 | small-minus $ | 9 · -127 | 3 · -55 | 12 · -182 |
| 303 W N q10 | 2026 | 63 | X 100 | wins cut $ | 10 · -333 | 2 · -89 | 12 · -421 |
| 303 W N q10 | 2026 | 63 | X 100 | **total** | 28 · -311 | 6 · -132 | 34 · -443 |
| 303 W N q10 | 2026 | 63 | X 150 | stops saved $ | 10 · +90 | 0 · +0 | 10 · +90 |
| 303 W N q10 | 2026 | 63 | X 150 | small-minus $ | 5 · -109 | 1 · -22 | 6 · -130 |
| 303 W N q10 | 2026 | 63 | X 150 | wins cut $ | 3 · -118 | 0 · +0 | 3 · -118 |
| 303 W N q10 | 2026 | 63 | X 150 | **total** | 18 · -136 | 1 · -22 | 19 · -158 |
| 303 W N q10 | 2026 | 63 | return | stops saved $ | — | — | 0 · +0 |
| 303 W N q10 | 2026 | 63 | return | small-minus $ | — | — | 17 · +14 |
| 303 W N q10 | 2026 | 63 | return | wins cut $ | — | — | 27 · -441 |
| 303 W N q10 | 2026 | 63 | return | **total** | — | — | 44 · -427 |
| 304 W A q2 | 2025 | 17 | X 100 | stops saved $ | 5 · +82 | 0 · +0 | 5 · +82 |
| 304 W A q2 | 2025 | 17 | X 100 | small-minus $ | 2 · -28 | 0 · +0 | 2 · -28 |
| 304 W A q2 | 2025 | 17 | X 100 | wins cut $ | 1 · -18 | 0 · +0 | 1 · -18 |
| 304 W A q2 | 2025 | 17 | X 100 | **total** | 8 · +36 | 0 · +0 | 8 · +36 |
| 304 W A q2 | 2025 | 17 | X 150 | stops saved $ | 5 · +45 | 0 · +0 | 5 · +45 |
| 304 W A q2 | 2025 | 17 | X 150 | small-minus $ | 1 · -23 | 0 · +0 | 1 · -23 |
| 304 W A q2 | 2025 | 17 | X 150 | wins cut $ | 0 · +0 | 0 · +0 | 0 · +0 |
| 304 W A q2 | 2025 | 17 | X 150 | **total** | 6 · +22 | 0 · +0 | 6 · +22 |
| 304 W A q2 | 2025 | 17 | return | stops saved $ | — | — | 1 · +31 |
| 304 W A q2 | 2025 | 17 | return | small-minus $ | — | — | 4 · +3 |
| 304 W A q2 | 2025 | 17 | return | wins cut $ | — | — | 8 · -100 |
| 304 W A q2 | 2025 | 17 | return | **total** | — | — | 13 · -67 |
| 304 W A q2 | 2026 | 15 | X 100 | stops saved $ | 5 · +81 | 0 · +0 | 5 · +81 |
| 304 W A q2 | 2026 | 15 | X 100 | small-minus $ | 5 · -72 | 0 · +0 | 5 · -72 |
| 304 W A q2 | 2026 | 15 | X 100 | wins cut $ | 0 · +0 | 1 · -55 | 1 · -55 |
| 304 W A q2 | 2026 | 15 | X 100 | **total** | 10 · +9 | 1 · -55 | 11 · -45 |
| 304 W A q2 | 2026 | 15 | X 150 | stops saved $ | 5 · +44 | 0 · +0 | 5 · +44 |
| 304 W A q2 | 2026 | 15 | X 150 | small-minus $ | 3 · -63 | 0 · +0 | 3 · -63 |
| 304 W A q2 | 2026 | 15 | X 150 | wins cut $ | 0 · +0 | 0 · +0 | 0 · +0 |
| 304 W A q2 | 2026 | 15 | X 150 | **total** | 8 · -20 | 0 · +0 | 8 · -20 |
| 304 W A q2 | 2026 | 15 | return | stops saved $ | — | — | 0 · +0 |
| 304 W A q2 | 2026 | 15 | return | small-minus $ | — | — | 5 · +3 |
| 304 W A q2 | 2026 | 15 | return | wins cut $ | — | — | 4 · -49 |
| 304 W A q2 | 2026 | 15 | return | **total** | — | — | 9 · -46 |
| 305 W A q5 | 2025 | 31 | X 100 | stops saved $ | 7 · +120 | 1 · +15 | 8 · +136 |
| 305 W A q5 | 2025 | 31 | X 100 | small-minus $ | 2 · -28 | 1 · -19 | 3 · -47 |
| 305 W A q5 | 2025 | 31 | X 100 | wins cut $ | 3 · -110 | 0 · +0 | 3 · -110 |
| 305 W A q5 | 2025 | 31 | X 100 | **total** | 12 · -18 | 2 · -4 | 14 · -21 |
| 305 W A q5 | 2025 | 31 | X 150 | stops saved $ | 8 · +77 | 0 · +0 | 8 · +77 |
| 305 W A q5 | 2025 | 31 | X 150 | small-minus $ | 2 · -45 | 0 · +0 | 2 · -45 |
| 305 W A q5 | 2025 | 31 | X 150 | wins cut $ | 1 · -65 | 0 · +0 | 1 · -65 |
| 305 W A q5 | 2025 | 31 | X 150 | **total** | 11 · -33 | 0 · +0 | 11 · -33 |
| 305 W A q5 | 2025 | 31 | return | stops saved $ | — | — | 1 · +31 |
| 305 W A q5 | 2025 | 31 | return | small-minus $ | — | — | 7 · +5 |
| 305 W A q5 | 2025 | 31 | return | wins cut $ | — | — | 14 · -242 |
| 305 W A q5 | 2025 | 31 | return | **total** | — | — | 22 · -206 |
| 305 W A q5 | 2026 | 36 | X 100 | stops saved $ | 6 · +97 | 0 · +0 | 6 · +97 |
| 305 W A q5 | 2026 | 36 | X 100 | small-minus $ | 7 · -101 | 0 · +0 | 7 · -101 |
| 305 W A q5 | 2026 | 36 | X 100 | wins cut $ | 7 · -197 | 1 · -26 | 8 · -223 |
| 305 W A q5 | 2026 | 36 | X 100 | **total** | 20 · -200 | 1 · -26 | 21 · -227 |
| 305 W A q5 | 2026 | 36 | X 150 | stops saved $ | 6 · +52 | 0 · +0 | 6 · +52 |
| 305 W A q5 | 2026 | 36 | X 150 | small-minus $ | 4 · -86 | 0 · +0 | 4 · -86 |
| 305 W A q5 | 2026 | 36 | X 150 | wins cut $ | 1 · -33 | 0 · +0 | 1 · -33 |
| 305 W A q5 | 2026 | 36 | X 150 | **total** | 11 · -67 | 0 · +0 | 11 · -67 |
| 305 W A q5 | 2026 | 36 | return | stops saved $ | — | — | 0 · +0 |
| 305 W A q5 | 2026 | 36 | return | small-minus $ | — | — | 10 · +12 |
| 305 W A q5 | 2026 | 36 | return | wins cut $ | — | — | 16 · -183 |
| 305 W A q5 | 2026 | 36 | return | **total** | — | — | 26 · -170 |
| 306 W A q10 | 2025 | 48 | X 100 | stops saved $ | 11 · +185 | 1 · +8 | 12 · +193 |
| 306 W A q10 | 2025 | 48 | X 100 | small-minus $ | 7 · -97 | 1 · -16 | 8 · -113 |
| 306 W A q10 | 2025 | 48 | X 100 | wins cut $ | 4 · -141 | 0 · +0 | 4 · -141 |
| 306 W A q10 | 2025 | 48 | X 100 | **total** | 22 · -53 | 2 · -8 | 24 · -60 |
| 306 W A q10 | 2025 | 48 | X 150 | stops saved $ | 12 · +109 | 0 · +0 | 12 · +109 |
| 306 W A q10 | 2025 | 48 | X 150 | small-minus $ | 3 · -65 | 0 · +0 | 3 · -65 |
| 306 W A q10 | 2025 | 48 | X 150 | wins cut $ | 1 · -65 | 0 · +0 | 1 · -65 |
| 306 W A q10 | 2025 | 48 | X 150 | **total** | 16 · -21 | 0 · +0 | 16 · -21 |
| 306 W A q10 | 2025 | 48 | return | stops saved $ | — | — | 1 · +31 |
| 306 W A q10 | 2025 | 48 | return | small-minus $ | — | — | 13 · +16 |
| 306 W A q10 | 2025 | 48 | return | wins cut $ | — | — | 20 · -322 |
| 306 W A q10 | 2025 | 48 | return | **total** | — | — | 34 · -275 |
| 306 W A q10 | 2026 | 65 | X 100 | stops saved $ | 9 · +192 | 0 · +0 | 9 · +192 |
| 306 W A q10 | 2026 | 65 | X 100 | small-minus $ | 8 · -116 | 1 · -19 | 9 · -135 |
| 306 W A q10 | 2026 | 65 | X 100 | wins cut $ | 12 · -356 | 0 · +0 | 12 · -356 |
| 306 W A q10 | 2026 | 65 | X 100 | **total** | 29 · -281 | 1 · -19 | 30 · -299 |
| 306 W A q10 | 2026 | 65 | X 150 | stops saved $ | 9 · +124 | 0 · +0 | 9 · +124 |
| 306 W A q10 | 2026 | 65 | X 150 | small-minus $ | 4 · -86 | 0 · +0 | 4 · -86 |
| 306 W A q10 | 2026 | 65 | X 150 | wins cut $ | 3 · -118 | 0 · +0 | 3 · -118 |
| 306 W A q10 | 2026 | 65 | X 150 | **total** | 16 · -80 | 0 · +0 | 16 · -80 |
| 306 W A q10 | 2026 | 65 | return | stops saved $ | — | — | 0 · +0 |
| 306 W A q10 | 2026 | 65 | return | small-minus $ | — | — | 16 · +20 |
| 306 W A q10 | 2026 | 65 | return | wins cut $ | — | — | 33 · -455 |
| 306 W A q10 | 2026 | 65 | return | **total** | — | — | 49 · -435 |
| 307 WW N q2 | 2025 | 21 | X 100 | stops saved $ | 1 · +17 | 11 · +148 | 12 · +164 |
| 307 WW N q2 | 2025 | 21 | X 100 | small-minus $ | 0 · +0 | 3 · -68 | 3 · -68 |
| 307 WW N q2 | 2025 | 21 | X 100 | wins cut $ | 0 · +0 | 6 · -174 | 6 · -174 |
| 307 WW N q2 | 2025 | 21 | X 100 | **total** | 1 · +17 | 20 · -94 | 21 · -77 |
| 307 WW N q2 | 2025 | 21 | X 150 | stops saved $ | 9 · +116 | 3 · +17 | 12 · +133 |
| 307 WW N q2 | 2025 | 21 | X 150 | small-minus $ | 1 · -23 | 1 · -26 | 2 · -49 |
| 307 WW N q2 | 2025 | 21 | X 150 | wins cut $ | 3 · -88 | 1 · -26 | 4 · -113 |
| 307 WW N q2 | 2025 | 21 | X 150 | **total** | 13 · +6 | 5 · -35 | 18 · -29 |
| 307 WW N q2 | 2025 | 21 | return | stops saved $ | — | — | 1 · +31 |
| 307 WW N q2 | 2025 | 21 | return | small-minus $ | — | — | 2 · -1 |
| 307 WW N q2 | 2025 | 21 | return | wins cut $ | — | — | 4 · -41 |
| 307 WW N q2 | 2025 | 21 | return | **total** | — | — | 7 · -10 |
| 307 WW N q2 | 2026 | 21 | X 100 | stops saved $ | 2 · +34 | 6 · +91 | 8 · +125 |
| 307 WW N q2 | 2026 | 21 | X 100 | small-minus $ | 3 · -40 | 4 · -78 | 7 · -118 |
| 307 WW N q2 | 2026 | 21 | X 100 | wins cut $ | 3 · -104 | 3 · -79 | 6 · -183 |
| 307 WW N q2 | 2026 | 21 | X 100 | **total** | 8 · -111 | 13 · -66 | 21 · -177 |
| 307 WW N q2 | 2026 | 21 | X 150 | stops saved $ | 6 · +98 | 2 · -1 | 8 · +97 |
| 307 WW N q2 | 2026 | 21 | X 150 | small-minus $ | 5 · -109 | 0 · +0 | 5 · -109 |
| 307 WW N q2 | 2026 | 21 | X 150 | wins cut $ | 1 · -48 | 1 · -42 | 2 · -89 |
| 307 WW N q2 | 2026 | 21 | X 150 | **total** | 12 · -59 | 3 · -43 | 15 · -101 |
| 307 WW N q2 | 2026 | 21 | return | stops saved $ | — | — | 0 · +0 |
| 307 WW N q2 | 2026 | 21 | return | small-minus $ | — | — | 6 · +7 |
| 307 WW N q2 | 2026 | 21 | return | wins cut $ | — | — | 6 · -77 |
| 307 WW N q2 | 2026 | 21 | return | **total** | — | — | 12 · -70 |
| 308 WW N q5 | 2025 | 29 | X 100 | stops saved $ | 1 · +17 | 13 · +190 | 14 · +206 |
| 308 WW N q5 | 2025 | 29 | X 100 | small-minus $ | 0 · +0 | 4 · -78 | 4 · -78 |
| 308 WW N q5 | 2025 | 29 | X 100 | wins cut $ | 1 · -22 | 9 · -241 | 10 · -263 |
| 308 WW N q5 | 2025 | 29 | X 100 | **total** | 2 · -6 | 26 · -130 | 28 · -135 |
| 308 WW N q5 | 2025 | 29 | X 150 | stops saved $ | 14 · +157 | 0 · +0 | 14 · +157 |
| 308 WW N q5 | 2025 | 29 | X 150 | small-minus $ | 1 · -23 | 1 · -24 | 2 · -46 |
| 308 WW N q5 | 2025 | 29 | X 150 | wins cut $ | 5 · -137 | 1 · -29 | 6 · -166 |
| 308 WW N q5 | 2025 | 29 | X 150 | **total** | 20 · -2 | 2 · -53 | 22 · -55 |
| 308 WW N q5 | 2025 | 29 | return | stops saved $ | — | — | 1 · +31 |
| 308 WW N q5 | 2025 | 29 | return | small-minus $ | — | — | 3 · +3 |
| 308 WW N q5 | 2025 | 29 | return | wins cut $ | — | — | 8 · -53 |
| 308 WW N q5 | 2025 | 29 | return | **total** | — | — | 12 · -18 |
| 308 WW N q5 | 2026 | 27 | X 100 | stops saved $ | 3 · +51 | 7 · +114 | 10 · +164 |
| 308 WW N q5 | 2026 | 27 | X 100 | small-minus $ | 4 · -55 | 3 · -52 | 7 · -107 |
| 308 WW N q5 | 2026 | 27 | X 100 | wins cut $ | 3 · -104 | 4 · -125 | 7 · -229 |
| 308 WW N q5 | 2026 | 27 | X 100 | **total** | 10 · -109 | 14 · -63 | 24 · -172 |
| 308 WW N q5 | 2026 | 27 | X 150 | stops saved $ | 8 · +115 | 2 · +12 | 10 · +127 |
| 308 WW N q5 | 2026 | 27 | X 150 | small-minus $ | 5 · -109 | 0 · +0 | 5 · -109 |
| 308 WW N q5 | 2026 | 27 | X 150 | wins cut $ | 2 · -85 | 0 · +0 | 2 · -85 |
| 308 WW N q5 | 2026 | 27 | X 150 | **total** | 15 · -79 | 2 · +12 | 17 · -67 |
| 308 WW N q5 | 2026 | 27 | return | stops saved $ | — | — | 0 · +0 |
| 308 WW N q5 | 2026 | 27 | return | small-minus $ | — | — | 7 · +7 |
| 308 WW N q5 | 2026 | 27 | return | wins cut $ | — | — | 8 · -121 |
| 308 WW N q5 | 2026 | 27 | return | **total** | — | — | 15 · -114 |
| 309 WW N q10 | 2025 | 38 | X 100 | stops saved $ | 4 · +66 | 12 · +170 | 16 · +235 |
| 309 WW N q10 | 2025 | 38 | X 100 | small-minus $ | 4 · -48 | 3 · -56 | 7 · -105 |
| 309 WW N q10 | 2025 | 38 | X 100 | wins cut $ | 4 · -92 | 6 · -142 | 10 · -234 |
| 309 WW N q10 | 2025 | 38 | X 100 | **total** | 12 · -75 | 21 · -29 | 33 · -103 |
| 309 WW N q10 | 2025 | 38 | X 150 | stops saved $ | 15 · +162 | 1 · +5 | 16 · +167 |
| 309 WW N q10 | 2025 | 38 | X 150 | small-minus $ | 2 · -46 | 0 · +0 | 2 · -46 |
| 309 WW N q10 | 2025 | 38 | X 150 | wins cut $ | 6 · -164 | 0 · +0 | 6 · -164 |
| 309 WW N q10 | 2025 | 38 | X 150 | **total** | 23 · -48 | 1 · +5 | 24 · -43 |
| 309 WW N q10 | 2025 | 38 | return | stops saved $ | — | — | 1 · +31 |
| 309 WW N q10 | 2025 | 38 | return | small-minus $ | — | — | 7 · +17 |
| 309 WW N q10 | 2025 | 38 | return | wins cut $ | — | — | 11 · -126 |
| 309 WW N q10 | 2025 | 38 | return | **total** | — | — | 19 · -78 |
| 309 WW N q10 | 2026 | 31 | X 100 | stops saved $ | 3 · +51 | 7 · +124 | 10 · +175 |
| 309 WW N q10 | 2026 | 31 | X 100 | small-minus $ | 6 · -86 | 2 · -36 | 8 · -122 |
| 309 WW N q10 | 2026 | 31 | X 100 | wins cut $ | 6 · -161 | 3 · -120 | 9 · -281 |
| 309 WW N q10 | 2026 | 31 | X 100 | **total** | 15 · -196 | 12 · -32 | 27 · -228 |
| 309 WW N q10 | 2026 | 31 | X 150 | stops saved $ | 9 · +124 | 1 · +8 | 10 · +132 |
| 309 WW N q10 | 2026 | 31 | X 150 | small-minus $ | 5 · -109 | 0 · +0 | 5 · -109 |
| 309 WW N q10 | 2026 | 31 | X 150 | wins cut $ | 3 · -118 | 0 · +0 | 3 · -118 |
| 309 WW N q10 | 2026 | 31 | X 150 | **total** | 17 · -102 | 1 · +8 | 18 · -95 |
| 309 WW N q10 | 2026 | 31 | return | stops saved $ | — | — | 0 · +0 |
| 309 WW N q10 | 2026 | 31 | return | small-minus $ | — | — | 8 · +7 |
| 309 WW N q10 | 2026 | 31 | return | wins cut $ | — | — | 11 · -163 |
| 309 WW N q10 | 2026 | 31 | return | **total** | — | — | 19 · -156 |
| 310 WW A q2 | 2025 | 18 | X 100 | stops saved $ | 3 · +49 | 5 · +39 | 8 · +88 |
| 310 WW A q2 | 2025 | 18 | X 100 | small-minus $ | 3 · -36 | 3 · -57 | 6 · -92 |
| 310 WW A q2 | 2025 | 18 | X 100 | wins cut $ | 1 · -18 | 2 · -71 | 3 · -89 |
| 310 WW A q2 | 2025 | 18 | X 100 | **total** | 7 · -5 | 10 · -89 | 17 · -94 |
| 310 WW A q2 | 2025 | 18 | X 150 | stops saved $ | 5 · +44 | 3 · +12 | 8 · +56 |
| 310 WW A q2 | 2025 | 18 | X 150 | small-minus $ | 0 · +0 | 1 · -25 | 1 · -25 |
| 310 WW A q2 | 2025 | 18 | X 150 | wins cut $ | 0 · +0 | 1 · -30 | 1 · -30 |
| 310 WW A q2 | 2025 | 18 | X 150 | **total** | 5 · +44 | 5 · -43 | 10 · +0 |
| 310 WW A q2 | 2025 | 18 | return | stops saved $ | — | — | 2 · +62 |
| 310 WW A q2 | 2025 | 18 | return | small-minus $ | — | — | 5 · +11 |
| 310 WW A q2 | 2025 | 18 | return | wins cut $ | — | — | 3 · -27 |
| 310 WW A q2 | 2025 | 18 | return | **total** | — | — | 10 · +47 |
| 310 WW A q2 | 2026 | 8 | X 100 | stops saved $ | 0 · +0 | 4 · +45 | 4 · +45 |
| 310 WW A q2 | 2026 | 8 | X 100 | small-minus $ | 1 · -14 | 1 · -21 | 2 · -34 |
| 310 WW A q2 | 2026 | 8 | X 100 | wins cut $ | 2 · -64 | 0 · +0 | 2 · -64 |
| 310 WW A q2 | 2026 | 8 | X 100 | **total** | 3 · -77 | 5 · +24 | 8 · -53 |
| 310 WW A q2 | 2026 | 8 | X 150 | stops saved $ | 3 · +27 | 1 · +4 | 4 · +31 |
| 310 WW A q2 | 2026 | 8 | X 150 | small-minus $ | 2 · -44 | 0 · +0 | 2 · -44 |
| 310 WW A q2 | 2026 | 8 | X 150 | wins cut $ | 0 · +0 | 0 · +0 | 0 · +0 |
| 310 WW A q2 | 2026 | 8 | X 150 | **total** | 5 · -18 | 1 · +4 | 6 · -13 |
| 310 WW A q2 | 2026 | 8 | return | stops saved $ | — | — | 0 · +0 |
| 310 WW A q2 | 2026 | 8 | return | small-minus $ | — | — | 2 · +1 |
| 310 WW A q2 | 2026 | 8 | return | wins cut $ | — | — | 2 · -34 |
| 310 WW A q2 | 2026 | 8 | return | **total** | — | — | 4 · -33 |
| 311 WW A q5 | 2025 | 27 | X 100 | stops saved $ | 5 · +82 | 6 · +61 | 11 · +143 |
| 311 WW A q5 | 2025 | 27 | X 100 | small-minus $ | 4 · -51 | 3 · -57 | 7 · -108 |
| 311 WW A q5 | 2025 | 27 | X 100 | wins cut $ | 4 · -96 | 1 · -27 | 5 · -123 |
| 311 WW A q5 | 2025 | 27 | X 100 | **total** | 13 · -65 | 10 · -23 | 23 · -88 |
| 311 WW A q5 | 2025 | 27 | X 150 | stops saved $ | 9 · +75 | 2 · +13 | 11 · +88 |
| 311 WW A q5 | 2025 | 27 | X 150 | small-minus $ | 1 · -23 | 0 · +0 | 1 · -23 |
| 311 WW A q5 | 2025 | 27 | X 150 | wins cut $ | 2 · -57 | 0 · +0 | 2 · -57 |
| 311 WW A q5 | 2025 | 27 | X 150 | **total** | 12 · -5 | 2 · +13 | 14 · +8 |
| 311 WW A q5 | 2025 | 27 | return | stops saved $ | — | — | 3 · +92 |
| 311 WW A q5 | 2025 | 27 | return | small-minus $ | — | — | 5 · +11 |
| 311 WW A q5 | 2025 | 27 | return | wins cut $ | — | — | 7 · -101 |
| 311 WW A q5 | 2025 | 27 | return | **total** | — | — | 15 · +3 |
| 311 WW A q5 | 2026 | 16 | X 100 | stops saved $ | 2 · +34 | 5 · +31 | 7 · +66 |
| 311 WW A q5 | 2026 | 16 | X 100 | small-minus $ | 3 · -46 | 2 · -41 | 5 · -87 |
| 311 WW A q5 | 2026 | 16 | X 100 | wins cut $ | 2 · -64 | 1 · -21 | 3 · -85 |
| 311 WW A q5 | 2026 | 16 | X 100 | **total** | 7 · -75 | 8 · -31 | 15 · -106 |
| 311 WW A q5 | 2026 | 16 | X 150 | stops saved $ | 4 · +36 | 3 · +9 | 7 · +45 |
| 311 WW A q5 | 2026 | 16 | X 150 | small-minus $ | 3 · -67 | 0 · +0 | 3 · -67 |
| 311 WW A q5 | 2026 | 16 | X 150 | wins cut $ | 0 · +0 | 0 · +0 | 0 · +0 |
| 311 WW A q5 | 2026 | 16 | X 150 | **total** | 7 · -31 | 3 · +9 | 10 · -22 |
| 311 WW A q5 | 2026 | 16 | return | stops saved $ | — | — | 0 · +0 |
| 311 WW A q5 | 2026 | 16 | return | small-minus $ | — | — | 5 · -1 |
| 311 WW A q5 | 2026 | 16 | return | wins cut $ | — | — | 3 · -35 |
| 311 WW A q5 | 2026 | 16 | return | **total** | — | — | 8 · -35 |
| 312 WW A q10 | 2025 | 54 | X 100 | stops saved $ | 7 · +113 | 11 · +141 | 18 · +255 |
| 312 WW A q10 | 2025 | 54 | X 100 | small-minus $ | 7 · -95 | 2 · -40 | 9 · -135 |
| 312 WW A q10 | 2025 | 54 | X 100 | wins cut $ | 5 · -118 | 7 · -221 | 12 · -339 |
| 312 WW A q10 | 2025 | 54 | X 100 | **total** | 19 · -100 | 20 · -119 | 39 · -219 |
| 312 WW A q10 | 2025 | 54 | X 150 | stops saved $ | 15 · +161 | 3 · +12 | 18 · +173 |
| 312 WW A q10 | 2025 | 54 | X 150 | small-minus $ | 4 · -88 | 0 · +0 | 4 · -88 |
| 312 WW A q10 | 2025 | 54 | X 150 | wins cut $ | 6 · -164 | 2 · -99 | 8 · -263 |
| 312 WW A q10 | 2025 | 54 | X 150 | **total** | 25 · -92 | 5 · -87 | 30 · -178 |
| 312 WW A q10 | 2025 | 54 | return | stops saved $ | — | — | 3 · +92 |
| 312 WW A q10 | 2025 | 54 | return | small-minus $ | — | — | 11 · +16 |
| 312 WW A q10 | 2025 | 54 | return | wins cut $ | — | — | 19 · -223 |
| 312 WW A q10 | 2025 | 54 | return | **total** | — | — | 33 · -114 |
| 312 WW A q10 | 2026 | 25 | X 100 | stops saved $ | 3 · +51 | 5 · +41 | 8 · +92 |
| 312 WW A q10 | 2026 | 25 | X 100 | small-minus $ | 4 · -63 | 5 · -99 | 9 · -162 |
| 312 WW A q10 | 2026 | 25 | X 100 | wins cut $ | 3 · -98 | 2 · -40 | 5 · -138 |
| 312 WW A q10 | 2026 | 25 | X 100 | **total** | 10 · -110 | 12 · -98 | 22 · -208 |
| 312 WW A q10 | 2026 | 25 | X 150 | stops saved $ | 5 · +45 | 3 · +18 | 8 · +62 |
| 312 WW A q10 | 2026 | 25 | X 150 | small-minus $ | 5 · -108 | 1 · -23 | 6 · -131 |
| 312 WW A q10 | 2026 | 25 | X 150 | wins cut $ | 0 · +0 | 0 · +0 | 0 · +0 |
| 312 WW A q10 | 2026 | 25 | X 150 | **total** | 10 · -64 | 4 · -6 | 14 · -69 |
| 312 WW A q10 | 2026 | 25 | return | stops saved $ | — | — | 0 · +0 |
| 312 WW A q10 | 2026 | 25 | return | small-minus $ | — | — | 10 · +4 |
| 312 WW A q10 | 2026 | 25 | return | wins cut $ | — | — | 6 · -77 |
| 312 WW A q10 | 2026 | 25 | return | **total** | — | — | 16 · -73 |

Σ of the estimated Δ $ over the 12 cells (a cell counts once per year; the cells overlap, so this is a sign check, not a money line) — total = later hits + already beyond at the fire: X 100 2025 -865 (later -337 · beyond at the fire -528, n 115) · X 100 2026 -2614 (later -1795 · beyond at the fire -820, n 83) · X 150 2025 -297 (later -98 · beyond at the fire -199, n 20) · X 150 2026 -924 (later -867 · beyond at the fire -56, n 16)

Σ per base class over the 12 cells (n · Δ $, later hits + already beyond at the fire): X 100 2025: stops saved $ 132 · +1959 / small-minus $ 65 · -982 / wins cut $ 69 · -1842 · X 100 2026: stops saved $ 89 · +1390 / small-minus $ 87 · -1357 / wins cut $ 82 · -2647 · X 150 2025: stops saved $ 132 · +1257 / small-minus $ 23 · -516 / wins cut $ 33 · -1039 · X 150 2026: stops saved $ 89 · +911 / small-minus $ 51 · -1106 / wins cut $ 18 · -728

