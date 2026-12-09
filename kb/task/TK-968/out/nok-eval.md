# TK-968 — k > 1 sensitivity, evaluation only (models fitted on all setups, read on k = 1 trades)

Trades 566, k > 1: 2025 17 (stops 2) · 2026 19 (stops 3)

| skip model (signal) | AUC 2025 all / k = 1 | AUC 2026 all / k = 1 |
|---|---|---|
| P(stop) · N | 0.438 / 0.432 | 0.464 / 0.480 |
| P(stop) · A | 0.527 / 0.499 | 0.414 / 0.426 |
| P(loss) · N | 0.491 / 0.496 | 0.493 / 0.498 |
| P(loss) · A | 0.514 / 0.515 | 0.546 / 0.566 |

| first fires (q 5 %) | 2025 stops / small / wins with a fire: all → k = 1 | 2026 |
|---|---|---|
| stop coming · W · N | 8 / 8 / 14 → 7 / 8 / 14 | 8 / 14 / 21 → 8 / 13 / 21 |
| stop coming · W · A | 8 / 9 / 14 → 7 / 9 / 14 | 6 / 11 / 19 → 6 / 11 / 18 |
| stop coming · WW · N | 14 / 4 / 11 → 14 / 4 / 11 | 10 / 8 / 9 → 9 / 8 / 9 |
| stop coming · WW · A | 11 / 7 / 9 → 10 / 7 / 8 | 7 / 6 / 3 → 6 / 6 / 3 |
| small coming · W · N | 4 / 7 / 5 → 4 / 7 / 5 | 1 / 4 / 15 → 0 / 3 / 15 |
| small coming · W · A | 2 / 10 / 7 → 2 / 9 / 7 | 1 / 4 / 8 → 1 / 3 / 8 |
| small coming · WW · N | 15 / 11 / 23 → 13 / 9 / 20 | 3 / 11 / 17 → 3 / 10 / 17 |
| small coming · WW · A | 19 / 17 / 28 → 18 / 14 / 25 | 10 / 26 / 37 → 9 / 22 / 36 |
