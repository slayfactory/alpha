## Vessels row — long-liquidation clusters inside the life of our short trades; exit at the cluster end (coordinator 11.12, critic round 23)

A = a long-liquidation cluster STARTS inside the open trade; B = of those, its END also falls inside the trade (the exit rule can fire); C = a cluster that STARTED BEFORE the entry and ends inside the trade (already running at the entry); U = the first cluster end inside the trade (C before B). Class = the engine's (stops / small minuses / wins as separate lines). «Covered» = every life second of the trade has its liquidation hour file; a missing hour is NO DATA, not «no cluster» (the cluster counts of an uncovered trade are a lower bound).

| part | trades | covered (all life hours present) | A: cluster starts in life | A covered | A: wins · small · stops | B: end in life | B: wins · small · stops | C: running at entry, end in life | C: wins · small · stops | U: first end in life | U: wins · small · stops |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 2025 | 248 | 242 of 248 | 38 | 38 | 32 · 3 · 3 | 38 | 32 · 3 · 3 | 12 | 8 · 2 · 2 | 47 | 37 · 5 · 5 |
| 2026<=13.04 | 113 | 106 of 113 | 16 | 15 | 12 · 4 · 0 | 16 | 12 · 4 · 0 | 3 | 2 · 1 · 0 | 18 | 13 · 5 · 0 |
| 2026>=14.04 | 255 | 244 of 255 | 24 | 24 | 17 · 6 · 1 | 21 | 16 · 4 · 1 | 8 | 5 · 3 · 0 | 28 | 20 · 7 · 1 |
| all | 616 | 592 of 616 | 78 | 77 | 61 · 13 · 4 | 75 | 60 · 11 · 4 | 23 | 15 · 6 · 2 | 93 | 70 · 17 · 6 |

By month (calendar month of the entry): trades · covered · A · B · C · U (U wins / small / stops).

| month | trades | covered | A | B | C | U | U wins / small / stops |
|---|---|---|---|---|---|---|---|
| 2025-08 | 30 | 30 | 7 | 7 | 2 | 9 | 6 / 0 / 3 |
| 2025-09 | 42 | 42 | 7 | 7 | 5 | 11 | 6 / 3 / 2 |
| 2025-10 | 76 | 74 | 9 | 9 | 1 | 10 | 9 / 1 / 0 |
| 2025-11 | 60 | 60 | 10 | 10 | 3 | 12 | 11 / 1 / 0 |
| 2025-12 | 40 | 36 | 5 | 5 | 1 | 5 | 5 / 0 / 0 |
| 2026-01 | 33 | 27 | 5 | 5 | 2 | 6 | 4 / 2 / 0 |
| 2026-02 | 38 | 38 | 6 | 6 | 0 | 6 | 4 / 2 / 0 |
| 2026-03 | 30 | 29 | 4 | 4 | 1 | 5 | 4 / 1 / 0 |
| 2026-04 | 38 | 37 | 4 | 4 | 0 | 4 | 4 / 0 / 0 |
| 2026-05 | 46 | 44 | 3 | 3 | 1 | 3 | 3 / 0 / 0 |
| 2026-06 | 44 | 44 | 6 | 4 | 0 | 4 | 3 / 0 / 1 |
| 2026-07 | 31 | 31 | 3 | 3 | 1 | 4 | 4 / 0 / 0 |
| 2026-08 | 36 | 36 | 2 | 2 | 3 | 5 | 3 / 2 / 0 |
| 2026-09 | 31 | 28 | 3 | 2 | 3 | 5 | 2 / 3 / 0 |
| 2026-10 | 31 | 28 | 1 | 1 | 0 | 1 | 0 / 1 / 0 |
| 2026-11 | 10 | 8 | 3 | 3 | 0 | 3 | 2 / 1 / 0 |

False end (B): of 86 cluster ends inside a trade, a new long-liquidation print of the coin follows within 60 s in 43 of 100, within 120 s in 50 of 100.

False end (C): of 23 cluster ends inside a trade, a new long-liquidation print of the coin follows within 60 s in 35 of 100, within 120 s in 52 of 100.

### Exit at the cluster end, group B: cluster starts in life, its end in life — engine counterfactual (75 of 75 trades with tape)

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

### Net in pp a month, group B (position = deposit); per-line gap to the next rung from the TK-984 ladder

Rung (В-271) per line, TK-984 ladder at 2 500 $ flat with the ask-depth cost: K0N + e +2,20 (Aug–Dec 2025) / +2,18 (2026) → next rung 3 = gap 0,80 / 0,82 pp a month; K5N + e +2,87 / +2,99 → gap 0,13 / 0,01 pp a month. The ceiling here is perfect foresight on ENGINE fills with no exit slip and no depth cost (TK-989 open): an upper edge of the idea, not a result.

| line | part | months | always fires: pp a month | ceiling (never errs): pp a month | always − 1 bp: pp a month | gap to the next rung (TK-984), pp a month |
|---|---|---|---|---|---|---|
| K0N + e (all records) | 2025 | 5.0 | -0.82 | +1.54 | -0.90 | 0.80 |
| K0N + e (all records) | 2026<=13.04 | 3.4 | -1.45 | +0.44 | -1.50 | 0.82 |
| K0N + e (all records) | 2026>=14.04 | 7.0 | -0.28 | +0.51 | -0.31 | 0.82 |
| K0N + e (all records) | all | 15.4 | -0.71 | +0.83 | -0.76 | — |
| K5N + e (records of both lines) | 2025 | 5.0 | +0.16 | +1.50 | +0.10 | 0.13 |
| K5N + e (records of both lines) | 2026<=13.04 | 3.4 | -1.48 | +0.35 | -1.52 | 0.01 |
| K5N + e (records of both lines) | 2026>=14.04 | 7.0 | -0.31 | +0.37 | -0.34 | 0.01 |
| K5N + e (records of both lines) | all | 15.4 | -0.42 | +0.73 | -0.46 | — |

### Exit at the cluster end, group C: cluster running at the entry, its end in life — engine counterfactual (23 of 23 trades with tape)

Per class of the ENGINE result; Δ = exit-at-end minus the engine, % of the deposit; «ceiling» = Σ of the positive Δ (a rule that never errs); «always» = Σ Δ of all firings; − 1 bp = the floor of the slip of a market exit.

| part | class | n | Σ engine % | Σ exit-at-end % | Σ Δ % (always) | of which Δ > 0: n · Σ % (ceiling) | Σ Δ − 1 bp % | worst Δ % |
|---|---|---|---|---|---|---|---|---|
| 2025 | stop | 2 | -2.71 | -0.98 | +1.73 | 2 · +1.73 | +1.71 | +0.74 |
| 2025 | small | 2 | -0.17 | -0.27 | -0.11 | 1 · +0.02 | -0.13 | -0.13 |
| 2025 | win | 8 | +2.75 | +0.31 | -2.44 | 2 · +0.16 | -2.52 | -0.79 |
| 2025 | all | 12 | -0.13 | -0.94 | -0.82 | 5 · +1.92 | -0.94 | -0.79 |
| 2026<=13.04 | small | 1 | -0.17 | -0.10 | +0.08 | 1 · +0.08 | +0.07 | +0.08 |
| 2026<=13.04 | win | 2 | +1.17 | -0.64 | -1.81 | 0 · +0.00 | -1.83 | -1.42 |
| 2026<=13.04 | all | 3 | +1.00 | -0.73 | -1.73 | 1 · +0.08 | -1.76 | -1.42 |
| 2026>=14.04 | small | 3 | -0.46 | -1.48 | -1.02 | 0 · +0.00 | -1.05 | -0.61 |
| 2026>=14.04 | win | 5 | +2.14 | -1.14 | -3.27 | 0 · +0.00 | -3.32 | -1.08 |
| 2026>=14.04 | all | 8 | +1.67 | -2.62 | -4.29 | 0 · +0.00 | -4.37 | -1.08 |
| all | stop | 2 | -2.71 | -0.98 | +1.73 | 2 · +1.73 | +1.71 | +0.74 |
| all | small | 6 | -0.80 | -1.85 | -1.05 | 2 · +0.10 | -1.11 | -0.61 |
| all | win | 15 | +6.06 | -1.46 | -7.52 | 2 · +0.16 | -7.67 | -1.42 |
| all | all | 23 | +2.55 | -4.29 | -6.84 | 6 · +1.99 | -7.07 | -1.42 |

### Net in pp a month, group C (position = deposit); per-line gap to the next rung from the TK-984 ladder

Rung (В-271) per line, TK-984 ladder at 2 500 $ flat with the ask-depth cost: K0N + e +2,20 (Aug–Dec 2025) / +2,18 (2026) → next rung 3 = gap 0,80 / 0,82 pp a month; K5N + e +2,87 / +2,99 → gap 0,13 / 0,01 pp a month. The ceiling here is perfect foresight on ENGINE fills with no exit slip and no depth cost (TK-989 open): an upper edge of the idea, not a result.

| line | part | months | always fires: pp a month | ceiling (never errs): pp a month | always − 1 bp: pp a month | gap to the next rung (TK-984), pp a month |
|---|---|---|---|---|---|---|
| K0N + e (all records) | 2025 | 5.0 | -0.16 | +0.38 | -0.19 | 0.80 |
| K0N + e (all records) | 2026<=13.04 | 3.4 | -0.51 | +0.02 | -0.52 | 0.82 |
| K0N + e (all records) | 2026>=14.04 | 7.0 | -0.61 | +0.00 | -0.62 | 0.82 |
| K0N + e (all records) | all | 15.4 | -0.44 | +0.13 | -0.46 | — |
| K5N + e (records of both lines) | 2025 | 5.0 | -0.22 | +0.23 | -0.24 | 0.13 |
| K5N + e (records of both lines) | 2026<=13.04 | 3.4 | -0.53 | +0.00 | -0.54 | 0.01 |
| K5N + e (records of both lines) | 2026>=14.04 | 7.0 | -0.56 | +0.00 | -0.57 | 0.01 |
| K5N + e (records of both lines) | all | 15.4 | -0.45 | +0.08 | -0.46 | — |

### Exit at the cluster end, group U = C ∪ B: the first cluster end in life — engine counterfactual (93 of 93 trades with tape)

Per class of the ENGINE result; Δ = exit-at-end minus the engine, % of the deposit; «ceiling» = Σ of the positive Δ (a rule that never errs); «always» = Σ Δ of all firings; − 1 bp = the floor of the slip of a market exit.

| part | class | n | Σ engine % | Σ exit-at-end % | Σ Δ % (always) | of which Δ > 0: n · Σ % (ceiling) | Σ Δ − 1 bp % | worst Δ % |
|---|---|---|---|---|---|---|---|---|
| 2025 | stop | 5 | -6.43 | -1.88 | +4.55 | 5 · +4.55 | +4.50 | +0.50 |
| 2025 | small | 5 | -0.53 | -0.42 | +0.12 | 3 · +0.34 | +0.07 | -0.13 |
| 2025 | win | 37 | +20.15 | +11.50 | -8.65 | 16 · +4.38 | -9.02 | -1.63 |
| 2025 | all | 47 | +13.18 | +9.20 | -3.98 | 24 · +9.28 | -4.45 | -1.63 |
| 2026<=13.04 | small | 5 | -0.47 | -1.11 | -0.64 | 2 · +0.16 | -0.69 | -0.38 |
| 2026<=13.04 | win | 13 | +9.64 | +4.58 | -5.06 | 4 · +1.41 | -5.19 | -1.42 |
| 2026<=13.04 | all | 18 | +9.18 | +3.47 | -5.70 | 6 · +1.57 | -5.88 | -1.42 |
| 2026>=14.04 | stop | 1 | -1.27 | -0.10 | +1.18 | 1 · +1.18 | +1.17 | +1.18 |
| 2026>=14.04 | small | 7 | -0.82 | -1.79 | -0.97 | 3 · +0.15 | -1.04 | -0.61 |
| 2026>=14.04 | win | 20 | +11.17 | +4.66 | -6.51 | 6 · +2.15 | -6.71 | -1.08 |
| 2026>=14.04 | all | 28 | +9.09 | +2.78 | -6.31 | 10 · +3.48 | -6.59 | -1.08 |
| all | stop | 6 | -7.71 | -1.98 | +5.73 | 6 · +5.73 | +5.67 | +0.50 |
| all | small | 17 | -1.82 | -3.31 | -1.49 | 8 · +0.65 | -1.66 | -0.61 |
| all | win | 70 | +40.97 | +20.74 | -20.23 | 26 · +7.95 | -20.93 | -1.63 |
| all | all | 93 | +31.44 | +15.45 | -15.99 | 40 · +14.33 | -16.92 | -1.63 |

### Net in pp a month, group U (position = deposit); per-line gap to the next rung from the TK-984 ladder

Rung (В-271) per line, TK-984 ladder at 2 500 $ flat with the ask-depth cost: K0N + e +2,20 (Aug–Dec 2025) / +2,18 (2026) → next rung 3 = gap 0,80 / 0,82 pp a month; K5N + e +2,87 / +2,99 → gap 0,13 / 0,01 pp a month. The ceiling here is perfect foresight on ENGINE fills with no exit slip and no depth cost (TK-989 open): an upper edge of the idea, not a result.

| line | part | months | always fires: pp a month | ceiling (never errs): pp a month | always − 1 bp: pp a month | gap to the next rung (TK-984), pp a month |
|---|---|---|---|---|---|---|
| K0N + e (all records) | 2025 | 5.0 | -0.79 | +1.85 | -0.89 | 0.80 |
| K0N + e (all records) | 2026<=13.04 | 3.4 | -1.68 | +0.46 | -1.74 | 0.82 |
| K0N + e (all records) | 2026>=14.04 | 7.0 | -0.90 | +0.50 | -0.94 | 0.82 |
| K0N + e (all records) | all | 15.4 | -1.04 | +0.93 | -1.10 | — |
| K5N + e (records of both lines) | 2025 | 5.0 | -0.05 | +1.66 | -0.13 | 0.13 |
| K5N + e (records of both lines) | 2026<=13.04 | 3.4 | -1.73 | +0.35 | -1.78 | 0.01 |
| K5N + e (records of both lines) | 2026>=14.04 | 7.0 | -0.89 | +0.36 | -0.92 | 0.01 |
| K5N + e (records of both lines) | all | 15.4 | -0.80 | +0.78 | -0.85 | — |

Rows without tape / record: 0. A trade where the exit at the end is the engine's own exit counts Δ 0.
