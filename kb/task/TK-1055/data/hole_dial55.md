# TK-1055 column H (opening hole; vs p10k6 at the same share; designed on the months it fixes — found after the look, in-sample) and column D (dial)

| cell | P2 перехай ≤ 61 | P4 worst ≥ −4.2 | Δ vs base pooled | Δ 2026 vs p10k6 | Δ vs p10k6 outside 2025-08 (pp a month, 15 months) | Δ vs p10k6 in 2025-08 | actions outside 2025-08 | actions in 2025-08 | label |
|---|---|---|---|---|---|---|---|---|---|
| p10k6s3 | failed (93) | failed (-4.8) | +0.14 | -1.36 | -1.08 | +0.64 | 357 (extra far stops 122: outside 2025-08 117, in 2025-08 5) | 21 | **hole open** |
| p10k6s4 | failed (93) | failed (-5.1) | +0.04 | -1.48 | -1.16 | +0.30 | 312 (extra far stops 81: outside 2025-08 78, in 2025-08 3) | 18 | **hole open** |
| R1 | held (56) | held (-3.3) | +0.60 | -0.67 | -0.69 | +2.11 | 273 | 15 | **hole closed, money paid** |
| R2 | failed (95) | failed (-5.5) | +0.72 | -0.30 | -0.42 | -0.12 | 23 (pause events 25; paused keys 29; events by month ['2025-08', '2025-09', '2025-10', '2025-11', '2025-12', '2026-01', '2026-02', '2026-04', '2026-05', '2026-06', '2026-07', '2026-08', '2026-09', '2026-11']) | 2 | **hole open** |

Reference p10k6: P2 failed (перехай 90), P4 failed (worst month -5.4); 2025-08 Δ vs base -3.26 pp.

## Column D: dial (per share, k 6 cells; the P count and the highest share with P1–P4 held — a count, not a pick)

| share | cell | P held / 8 | P1–P4 held | gross × | overlap n (exit after the next entry) · seconds p50 / p90 / max | DD % | перехай | worst month | pp a month |
|---|---|---|---|---|---|---|---|---|---|
| fp 5 | p05k6 | 7 | no | 1.05 | 259 · 1.64 / 8.43 / 29.71 | 7.1 | 93 | -3.7 | +3.66 |
| fp 10 | p10k6 | 6 | no | 1.10 | 259 · 1.64 / 8.43 / 29.71 | 8.4 | 90 | -5.4 | +4.27 |
| fp 20 | p20k6 | 4 | no | 1.20 | 259 · 1.64 / 8.43 / 29.71 | 12.6 | 89 | -8.8 | +5.49 |

Highest share with P1–P4 held: fp None. Lost keys (engine refused) p05k6 / p10k6 / p20k6: 7 / 7 / 7.
