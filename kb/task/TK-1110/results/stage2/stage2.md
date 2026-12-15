# Stage 2: the picks on the engine's trade lists (headline procedures = the two expanding rules)

Money in % of the 500 $ deposit (one place, no leverage), 11 test months, pp a month = Σ ÷ 11; Δ = pick sequence minus the base cell of its line on the same months; `E` = engine fills.

| panel | procedure | grid Δ_oos | engine Δ_oos | max fold diff | Δ_oos without 10 best changed | 90 % interval of Δ_oos | changed trades | engine Δ_oos at 240 h (picks with unresolved lots) | pick: n · stops · small · wins | pick перехай d · DD % · WR % · R:R | base перехай d · DD % · WR % · R:R |
|---|---|---|---|---|---|---|---|---|---|---|---|
| ENTRY | monthsup-expanding | +1.96 | +1.96 | 0.000 | -0.57 | +0.20 .. +4.05 | 451 | same cells (no unresolved lot) | 375 · 9·-28.4 · 199·-44.0 · 167·129.2 | 34 · 7.5 · 44.5 · 2.22 | 49 · 4.6 · 56.0 · 1.31 |
| ENTRY | total-expanding | +2.06 | +2.06 | 0.000 | -0.52 | +0.26 .. +4.20 | 390 | same cells (no unresolved lot) | 375 · 10·-32.8 · 194·-41.8 · 171·132.4 | 51 · 7.5 · 45.6 · 2.12 | 49 · 4.6 · 56.0 · 1.31 |
| LAD_K0N | monthsup-expanding | +1.94 | +1.94 | 0.000 | -0.19 | +0.69 .. +3.46 | 218 | same cells (no unresolved lot) | 368 · 8·-26.6 · 198·-25.9 · 162·109.1 | 44 · 7.0 · 44.0 · 2.64 | 49 · 4.6 · 56.0 · 1.31 |
| LAD_K0N | total-expanding | +1.94 | +1.94 | 0.000 | -0.19 | +0.69 .. +3.46 | 218 | same cells (no unresolved lot) | 368 · 8·-26.6 · 198·-25.9 · 162·109.1 | 44 · 7.0 · 44.0 · 2.64 | 49 · 4.6 · 56.0 · 1.31 |
| LAD_K5N | monthsup-expanding | +1.17 | +1.17 | 0.000 | -0.61 | +0.11 .. +2.47 | 194 | same cells (no unresolved lot) | 309 · 6·-20.3 · 158·-20.5 · 145·96.1 | 44 · 7.2 · 46.9 · 2.66 | 35 · 3.7 · 59.4 · 1.46 |
| LAD_K5N | total-expanding | +1.13 | +1.13 | 0.000 | -0.63 | -0.07 .. +2.50 | 194 | same cells (no unresolved lot) | 309 · 6·-21.6 · 158·-20.5 · 145·96.9 | 44 · 7.2 · 46.9 · 2.60 | 35 · 3.7 · 59.4 · 1.46 |
| LOT_K0N | monthsup-expanding | +2.46 | +2.46 | 0.000 | +0.21 | +0.38 .. +5.10 | 358 | same cells (no unresolved lot) | 368 · 8·-47.3 · 186·-22.1 · 174·131.7 | 58 · 13.4 · 47.3 · 2.12 | 49 · 4.6 · 56.0 · 1.31 |
| LOT_K0N | total-expanding | +2.24 | +2.24 | 0.000 | -0.03 | -0.32 .. +5.20 | 358 | same cells (no unresolved lot) | 368 · 8·-53.4 · 182·-21.4 · 178·134.7 | 44 · 13.4 · 48.4 · 1.92 | 49 · 4.6 · 56.0 · 1.31 |
| LOT_K5N | monthsup-expanding | +2.15 | +2.15 | 0.000 | +0.24 | +0.41 .. +4.16 | 276 | same cells (no unresolved lot) | 310 · 6·-32.5 · 146·-17.2 · 158·115.7 | 84 · 13.1 · 51.0 · 2.24 | 35 · 3.7 · 59.4 · 1.46 |
| LOT_K5N | total-expanding | +2.72 | +2.72 | 0.000 | +0.55 | +0.57 .. +5.20 | 302 | same cells (no unresolved lot) | 309 · 4·-36.2 · 144·-16.8 · 161·125.2 | 37 · 10.9 · 52.1 · 2.18 | 35 · 3.7 · 59.4 · 1.46 |
| PORT_K0N | monthsup-expanding | +2.84 | +2.84 | 0.000 | +0.33 | +1.19 .. +4.81 | 335 | same cells (no unresolved lot) | 367 · 8·-26.6 · 190·-38.4 · 169·131.5 | 34 · 7.5 · 46.0 · 2.37 | 49 · 4.6 · 56.0 · 1.31 |
| PORT_K0N | total-expanding | +2.92 | +2.92 | 0.000 | +0.41 | +1.30 .. +4.91 | 337 | same cells (no unresolved lot) | 367 · 8·-26.6 · 189·-38.5 · 170·132.5 | 34 · 7.5 · 46.3 · 2.36 | 49 · 4.6 · 56.0 · 1.31 |
| PORT_K5N | monthsup-expanding | +2.38 | +2.38 | 0.000 | +0.25 | +1.10 .. +4.04 | 288 | same cells (no unresolved lot) | 307 · 6·-19.3 · 144·-29.8 · 157·117.7 | 44 · 8.1 · 51.1 · 2.29 | 35 · 3.7 · 59.4 · 1.46 |
| PORT_K5N | total-expanding | +2.23 | +2.23 | 0.000 | +0.10 | +0.93 .. +3.93 | 288 | same cells (no unresolved lot) | 307 · 6·-20.9 · 144·-29.8 · 157·117.6 | 44 · 8.1 · 51.1 · 2.21 | 35 · 3.7 · 59.4 · 1.46 |
| RET_K0N | monthsup-expanding | +7.89 | +7.55 | 3.797 | +2.58 | +1.99 .. +12.98 | 371 | +7.55 (without 10 best +2.58) | 349 · 28·-118.2 · 42·-55.3 · 279·291.7 | 68 · 20.7 · 79.9 · 0.42 | 49 · 4.6 · 56.0 · 1.31 |
| RET_K0N | total-expanding | +6.36 | +6.21 | 6.791 | +1.15 | -0.21 .. +11.84 | 371 | +6.21 (without 10 best +1.15) | 325 · 60·-242.1 · 22·-23.3 · 243·368.9 | 51 · 20.7 · 74.8 · 0.47 | 49 · 4.6 · 56.0 · 1.31 |
| RET_K5N | monthsup-expanding | +5.48 | +5.48 | 0.000 | +1.86 | +1.32 .. +9.69 | 311 | same cells (no unresolved lot) | 305 · 19·-79.6 · 55·-7.6 · 231·189.8 | 25 · 14.0 · 75.7 · 0.70 | 35 · 3.7 · 59.4 · 1.46 |
| RET_K5N | total-expanding | +3.54 | +3.54 | 0.000 | +0.11 | -0.25 .. +7.29 | 310 | same cells (no unresolved lot) | 302 · 18·-73.6 · 85·-24.6 · 199·179.5 | 34 · 10.4 · 65.9 · 0.95 | 35 · 3.7 · 59.4 · 1.46 |
| RULE_K0N | monthsup-expanding | +3.23 | не посчитано | | | | | | rule picks: no engine cell (needs the external-exit file P42_XE); grid number only | | |
| RULE_K0N | total-expanding | +3.23 | не посчитано | | | | | | rule picks: no engine cell (needs the external-exit file P42_XE); grid number only | | |
| UNION_K0N | monthsup-expanding | +7.89 | +7.55 | 3.797 | +2.58 | +1.99 .. +12.98 | 371 | +7.55 (without 10 best +2.58) | 349 · 28·-118.2 · 42·-55.3 · 279·291.7 | 68 · 20.7 · 79.9 · 0.42 | 49 · 4.6 · 56.0 · 1.31 |
| UNION_K0N | total-expanding | +6.36 | +6.21 | 6.791 | +1.15 | -0.21 .. +11.84 | 371 | +6.21 (without 10 best +1.15) | 325 · 60·-242.1 · 22·-23.3 · 243·368.9 | 51 · 20.7 · 74.8 · 0.47 | 49 · 4.6 · 56.0 · 1.31 |
| UNION_K5N | monthsup-expanding | +5.48 | +5.48 | 0.000 | +1.86 | +1.32 .. +9.69 | 311 | same cells (no unresolved lot) | 305 · 19·-79.6 · 55·-7.6 · 231·189.8 | 25 · 14.0 · 75.7 · 0.70 | 35 · 3.7 · 59.4 · 1.46 |
| UNION_K5N | total-expanding | +3.54 | +3.54 | 0.000 | +0.11 | -0.25 .. +7.29 | 310 | same cells (no unresolved lot) | 302 · 18·-73.6 · 85·-24.6 · 199·179.5 | 34 · 10.4 · 65.9 · 0.95 | 35 · 3.7 · 59.4 · 1.46 |
