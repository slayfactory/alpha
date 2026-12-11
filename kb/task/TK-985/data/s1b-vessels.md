## Vessels row — long-liquidation clusters inside the life of our short trades; exit at the cluster end (coordinator 11.12)

A = a long-liquidation cluster STARTS inside the open trade; B = of those, its END also falls inside the trade (the exit rule can fire). Class = the engine's (stops / small minuses / wins as separate lines).

| part | trades | A: cluster starts in life | A: wins · small · stops | B: end in life | B: wins · small · stops |
|---|---|---|---|---|---|
| 2025 | 248 | 38 | 32 · 3 · 3 | 38 | 32 · 3 · 3 |
| 2026<=13.04 | 113 | 16 | 12 · 4 · 0 | 16 | 12 · 4 · 0 |
| 2026>=14.04 | 255 | 24 | 17 · 6 · 1 | 21 | 16 · 4 · 1 |
| all | 616 | 78 | 61 · 13 · 4 | 75 | 60 · 11 · 4 |

By month (calendar month of the entry): trades · A · B (B wins / small / stops).

| month | trades | A | B | B wins / small / stops |
|---|---|---|---|---|
| 2025-08 | 30 | 7 | 7 | 5 / 0 / 2 |
| 2025-09 | 42 | 7 | 7 | 5 / 1 / 1 |
| 2025-10 | 76 | 9 | 9 | 8 / 1 / 0 |
| 2025-11 | 60 | 10 | 10 | 9 / 1 / 0 |
| 2025-12 | 40 | 5 | 5 | 5 / 0 / 0 |
| 2026-01 | 33 | 5 | 5 | 4 / 1 / 0 |
| 2026-02 | 38 | 6 | 6 | 4 / 2 / 0 |
| 2026-03 | 30 | 4 | 4 | 3 / 1 / 0 |
| 2026-04 | 38 | 4 | 4 | 4 / 0 / 0 |
| 2026-05 | 46 | 3 | 3 | 3 / 0 / 0 |
| 2026-06 | 44 | 6 | 4 | 3 / 0 / 1 |
| 2026-07 | 31 | 3 | 3 | 3 / 0 / 0 |
| 2026-08 | 36 | 2 | 2 | 2 / 0 / 0 |
| 2026-09 | 31 | 3 | 2 | 0 / 2 / 0 |
| 2026-10 | 31 | 1 | 1 | 0 / 1 / 0 |
| 2026-11 | 10 | 3 | 3 | 2 / 1 / 0 |

False end: of 86 cluster ends inside a trade, a new long-liquidation print of the coin follows within 60 s in 43 of 100, within 120 s in 50 of 100.

### Exit at the first cluster end — engine counterfactual (75 of 75 trades with tape)

Per class of the ENGINE result; Δ = exit-at-end minus the engine, % of the deposit; «ceiling» = Σ of the positive Δ (a rule that never errs); «always» = Σ Δ of all firings; − 1 bp = the floor of the slip of a market exit.

| part | class | n | Σ engine % | Σ exit-at-end % | Σ Δ % (always) | of which Δ > 0: n · Σ % (ceiling) | Σ Δ − 1 bp % | worst Δ % |
|---|---|---|---|---|---|---|---|---|
| 2025 | stop | 3 | -3.72 | -0.90 | +2.82 | 3 · +2.82 | +2.79 | +0.50 |
| 2025 | small | 3 | -0.37 | -0.14 | +0.23 | 2 · +0.32 | +0.20 | -0.10 |
| 2025 | win | 32 | +18.19 | +11.02 | -7.17 | 15 · +4.60 | -7.49 | -1.63 |
| 2025 | all | 38 | +14.10 | +9.98 | -4.12 | 20 · +7.74 | -4.50 | -1.63 |
| 2026<=13.04 | small | 4 | -0.29 | -1.01 | -0.71 | 1 · +0.08 | -0.75 | -0.38 |
| 2026<=13.04 | win | 12 | +9.36 | +5.16 | -4.21 | 4 · +1.41 | -4.33 | -1.42 |
| 2026<=13.04 | all | 16 | +9.07 | +4.15 | -4.92 | 5 · +1.49 | -5.08 | -1.42 |
| 2026>=14.04 | stop | 1 | -1.27 | -0.10 | +1.18 | 1 · +1.18 | +1.17 | +1.18 |
| 2026>=14.04 | small | 4 | -0.35 | -0.31 | +0.04 | 3 · +0.15 | +0.00 | -0.11 |
| 2026>=14.04 | win | 16 | +9.82 | +6.66 | -3.17 | 7 · +2.23 | -3.33 | -0.93 |
| 2026>=14.04 | all | 21 | +8.20 | +6.25 | -1.95 | 11 · +3.56 | -2.16 | -0.93 |
| all | stop | 4 | -5.00 | -1.00 | +4.00 | 4 · +4.00 | +3.96 | +0.50 |
| all | small | 11 | -1.02 | -1.46 | -0.44 | 6 · +0.56 | -0.55 | -0.38 |
| all | win | 60 | +37.38 | +22.83 | -14.54 | 26 · +8.23 | -15.14 | -1.63 |
| all | all | 75 | +31.37 | +20.38 | -10.99 | 36 · +12.79 | -11.74 | -1.63 |

### Net in pp a month (position = deposit; the rung is 0,7–1,8 pp a month)

| line | part | months | always fires: pp a month | ceiling (never errs): pp a month | always − 1 bp: pp a month |
|---|---|---|---|---|---|
| K0N + e (all records) | 2025 | 5.0 | -0.82 | +1.54 | -0.90 |
| K0N + e (all records) | 2026<=13.04 | 3.4 | -1.45 | +0.44 | -1.50 |
| K0N + e (all records) | 2026>=14.04 | 7.0 | -0.28 | +0.51 | -0.31 |
| K0N + e (all records) | all | 15.4 | -0.71 | +0.83 | -0.76 |
| K5N + e (records of both lines) | 2025 | 5.0 | +0.16 | +1.50 | +0.10 |
| K5N + e (records of both lines) | 2026<=13.04 | 3.4 | -1.48 | +0.35 | -1.52 |
| K5N + e (records of both lines) | 2026>=14.04 | 7.0 | -0.31 | +0.37 | -0.34 |
| K5N + e (records of both lines) | all | 15.4 | -0.42 | +0.73 | -0.46 |

Rows without tape / record: 0. A trade where the exit at the end is the engine's own exit counts Δ 0.
