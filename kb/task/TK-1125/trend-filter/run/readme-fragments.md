@@labels_by_concept
| concept | cells | registered T0 / TC / empty | under R1 + R4: T0 / TC / T1 / empty | support of the registered TC cells: C-R4 / C-R1 only / C-R2 only |
|---|---|---|---|---|
| C1 | 12 | 2 / 10 / 0 | 12 / 0 / 0 / 0 | 0 / 2 / 8 |
| C2 | 6 | 0 / 6 / 0 | 6 / 0 / 0 / 0 | 0 / 0 / 6 |
| C3 | 12 | 3 / 9 / 0 | 12 / 0 / 0 / 0 | 0 / 3 / 6 |
| C4 | 12 | 4 / 1 / 7 | 2 / 1 / 2 / 7 | 1 / 0 / 0 |
| C5 | 12 | 0 / 12 / 0 | 7 / 5 / 0 / 0 | 5 / 1 / 6 |
| C6 | 12 | 4 / 8 / 0 | 11 / 1 / 0 / 0 | 1 / 1 / 6 |
| C7 | 6 | 0 / 6 / 0 | 6 / 0 / 0 / 0 | 0 / 1 / 5 |
| C7c | 6 | 1 / 5 / 0 | 6 / 0 / 0 / 0 | 0 / 0 / 5 |
| C8 | 8 | 0 / 8 / 0 | 5 / 3 / 0 / 0 | 3 / 0 / 5 |
| C8q | 8 | 0 / 8 / 0 | 6 / 2 / 0 / 0 | 2 / 2 / 4 |
| all | 94 | 14 / 73 / 7 | 73 / 12 / 2 / 7 | 12 / 10 / 51 |

Cells whose label differs: 63 (T0 → T1: 2, TC → T0: 61).

@@control_tails
| control | cell-parts where R2's refused-fill p50 < half the cell's count | cell-parts with the control's p95 of m_p < 0 | cell-parts with m_p below the control's p5 |
|---|---|---|---|
| R2 (registered: the cell's own regime runs re-placed at random starts) | 1054 of 1414 | 339 of 1414 | 983 of 1414 |
| R1 (same count, fill by fill) | 0 (count kept) | 1001 of 1414 | 330 of 1414 |
| R4 (same count, circular shift in the coin's fill order) | 0 (count kept) | 833 of 1414 | 199 of 1414 |

@@tc12
| cell | skip share A / B | z16 R1 / R4 | A: parts below R1 / R4 / R2 p5 | A support | B: parts below R1 / R4 / R2 p5 | B support |
|---|---|---|---|---|---|---|
| c4-w60-y90-e50 | 0.00 / 0.00 | -5.18 / -4.80 | 0 / 0 / 4 | notC | 6 / 6 / 8 | C-R4 |
| c5-l6-q80 | 0.51 / 0.48 | -9.07 / -5.91 | 8 / 8 / 8 | C-R4 | 3 / 1 / 4 | notC |
| c5-l6-q90 | 0.40 / 0.37 | -9.83 / -6.30 | 8 / 8 / 8 | C-R4 | 2 / 0 / 3 | notC |
| c5-l6-q95 | 0.32 / 0.29 | -7.62 / -4.83 | 8 / 8 / 8 | C-R4 | 1 / 0 / 2 | notC |
| c5-l12-q90 | 0.48 / 0.47 | -6.09 / -3.90 | 8 / 8 / 8 | C-R4 | 0 / 0 / 2 | notC |
| c5-l12-q95 | 0.38 / 0.36 | -4.44 / -2.97 | 8 / 6 / 8 | C-R4 | 0 / 0 / 1 | notC |
| c6-n4-k4 | 0.11 / 0.11 | -5.53 / -4.39 | 1 / 0 / 7 | C-R2only | 7 / 6 / 8 | C-R4 |
| c8-w120-q50-s1 | 0.89 / 0.92 | -12.45 / -9.03 | 8 / 8 / 8 | C-R4 | 8 / 5 / 8 | C-R1only |
| c8-w120-q70-s1 | 0.82 / 0.86 | -13.74 / -9.77 | 8 / 5 / 8 | C-R1only | 8 / 8 / 8 | C-R4 |
| c8-w120-q70-s3 | 0.96 / 0.95 | -10.74 / -7.02 | 0 / 0 / 8 | C-R2only | 8 / 7 / 8 | C-R4 |
| c8q-w120-q70-s1 | 0.78 / 0.80 | -6.58 / -4.77 | 1 / 0 / 7 | C-R2only | 8 / 6 / 8 | C-R4 |
| c8q-w120-q70-s3 | 0.95 / 0.94 | -8.32 / -5.40 | 3 / 0 / 8 | C-R2only | 6 / 6 / 8 | C-R4 |

@@t1_cells
| cell | month | refused fills (sum of 8 parts) | skip share | coins touched | rise / fall / mixed coins | parts m_p > 0 | parts above R1 p95 | parts above R4 p95 | parts above both (a_M) | parts below R4 p5 | parts R2-unmatched | distinct m_p values in the 8 parts | m_p min / median / max (pp) | tier under R1 + R4 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| c4-w240-y90-e50 | A | 39 | 0.003 | 4 | 0 / 0 / 4 | 7 | 6 | 6 | 6 | 0 | 8 | 6 | -0.11 / +0.15 / +0.50 | H0 |
| c4-w240-y90-e50 | B | 100 | 0.010 | 6 | 2 / 0 / 4 | 8 | 8 | 6 | 6 | 0 | 8 | 4 | +0.86 / +1.21 / +1.31 | H1 |
| c4-w240-y80-e50 | A | 65 | 0.005 | 8 | 1 / 0 / 7 | 8 | 6 | 6 | 6 | 0 | 8 | 6 | +0.08 / +0.17 / +0.30 | H1 |
| c4-w240-y80-e50 | B | 134 | 0.014 | 10 | 2 / 0 / 8 | 8 | 8 | 6 | 6 | 0 | 8 | 4 | +0.74 / +0.85 / +1.00 | H1 |

| cell | label registered | label under R1 + R4 | z16 on R1 | z16 on R4 | best-of-94 bar R1 / R4 | R2's refused-fill p50 = 0 in parts | R2-unmatched parts |
|---|---|---|---|---|---|---|---|
| c4-w240-y90-e50 | T0 grid-wide vol-proxy | T1 | 10.95 | 8.58 | 3.03 / 3.35 | 16 of 16 | 16 of 16 |
| c4-w240-y80-e50 | T0 grid-wide | T1 | 10.77 | 8.77 | 3.03 / 3.35 | 8 of 16 | 16 of 16 |

@@t1_coins_c4-w240-y90-e50_A
| coin | parts with a refusal | refused fills (sum of parts) | base net % (median of parts) | cell net % | Δ net pp min / median / max | parts up ≥ 1 pp / down ≤ −1 pp | class | Δ$ (sum of parts) |
|---|---|---|---|---|---|---|---|---|
| AINUSDT | 8 of 8 | 8 | +9.22 | +10.16 | +0.26 / +0.94 / +0.94 | 0 / 0 | mixed | +246 |
| BULLAUSDT | 3 of 8 | 3 | +11.48 | +11.43 | -0.10 / +0.00 / +0.00 | 0 / 0 | mixed | -11 |
| HOTUSDT | 8 of 8 | 18 | +1.79 | +1.58 | -0.25 / -0.20 / -0.20 | 0 / 0 | mixed | -43 |
| FOLKSUSDT | 5 of 8 | 10 | +0.89 | +0.34 | -0.56 / -0.56 / +0.00 | 0 / 0 | mixed | -83 |

@@t1_coins_c4-w240-y90-e50_B
| coin | parts with a refusal | refused fills (sum of parts) | base net % (median of parts) | cell net % | Δ net pp min / median / max | parts up ≥ 1 pp / down ≤ −1 pp | class | Δ$ (sum of parts) |
|---|---|---|---|---|---|---|---|---|
| QUSDT | 8 of 8 | 18 | -3.54 | -0.83 | +2.05 / +2.23 / +3.37 | 8 / 0 | rise | +1 184 |
| B2USDT | 8 of 8 | 28 | +1.02 | +2.40 | +0.96 / +1.06 / +1.92 | 6 / 0 | rise | +300 |
| SOLVUSDT | 4 of 8 | 8 | +0.85 | +0.97 | +0.00 / +0.12 / +0.27 | 0 / 0 | mixed | +21 |
| FLOCKUSDT | 6 of 8 | 8 | +0.56 | +0.48 | -0.16 / +0.04 / +0.15 | 0 / 0 | mixed | +2 |
| ACEUSDT | 6 of 8 | 18 | +0.38 | +0.08 | -0.37 / -0.37 / +0.00 | 0 / 0 | mixed | -44 |
| HEMIUSDT | 8 of 8 | 20 | +1.41 | +1.15 | -0.30 / -0.25 / -0.18 | 0 / 0 | mixed | -49 |

@@t1_coins_c4-w240-y80-e50_A
| coin | parts with a refusal | refused fills (sum of parts) | base net % (median of parts) | cell net % | Δ net pp min / median / max | parts up ≥ 1 pp / down ≤ −1 pp | class | Δ$ (sum of parts) |
|---|---|---|---|---|---|---|---|---|
| AINUSDT | 8 of 8 | 16 | +9.22 | +10.60 | +0.78 / +1.37 / +1.46 | 6 / 0 | rise | +398 |
| PTBUSDT | 2 of 8 | 2 | -11.17 | -11.17 | +0.00 / +0.00 / +0.28 | 0 / 0 | mixed | +14 |
| BTRUSDT | 2 of 8 | 2 | +4.72 | +4.76 | +0.00 / +0.00 / +0.07 | 0 / 0 | mixed | +3 |
| BUSDT | 2 of 6 | 2 | +0.47 | +0.47 | -0.14 / +0.00 / +0.00 | 0 / 0 | mixed | -4 |
| BULLAUSDT | 3 of 8 | 3 | +11.48 | +11.43 | -0.10 / +0.00 / +0.00 | 0 / 0 | mixed | -11 |
| HOTUSDT | 8 of 8 | 18 | +1.79 | +1.58 | -0.25 / -0.20 / -0.20 | 0 / 0 | mixed | -43 |
| IDOLUSDT | 6 of 8 | 12 | +7.65 | +7.52 | -0.26 / -0.26 / +0.00 | 0 / 0 | mixed | -70 |
| FOLKSUSDT | 5 of 8 | 10 | +0.89 | +0.34 | -0.56 / -0.56 / +0.00 | 0 / 0 | mixed | -83 |

@@t1_coins_c4-w240-y80-e50_B
| coin | parts with a refusal | refused fills (sum of parts) | base net % (median of parts) | cell net % | Δ net pp min / median / max | parts up ≥ 1 pp / down ≤ −1 pp | class | Δ$ (sum of parts) |
|---|---|---|---|---|---|---|---|---|
| QUSDT | 8 of 8 | 18 | -3.54 | -0.83 | +2.05 / +2.23 / +3.37 | 8 / 0 | rise | +1 184 |
| B2USDT | 8 of 8 | 28 | +1.02 | +2.40 | +0.96 / +1.06 / +1.92 | 6 / 0 | rise | +300 |
| SOLVUSDT | 4 of 8 | 8 | +0.85 | +0.97 | +0.00 / +0.12 / +0.27 | 0 / 0 | mixed | +21 |
| FLOCKUSDT | 6 of 8 | 8 | +0.56 | +0.48 | -0.16 / +0.04 / +0.15 | 0 / 0 | mixed | +2 |
| SIRENUSDT | 4 of 8 | 4 | +0.18 | -0.03 | -0.42 / -0.19 / +0.00 | 0 / 0 | mixed | -8 |
| BTRUSDT | 2 of 8 | 2 | +0.42 | +0.13 | -0.58 / +0.00 / +0.00 | 0 / 0 | mixed | -12 |
| UBUSDT | 2 of 8 | 2 | +1.80 | +1.54 | -0.36 / +0.00 / +0.00 | 0 / 0 | mixed | -18 |
| MOVRUSDT | 8 of 8 | 22 | +2.67 | +2.71 | -0.29 / -0.03 / +0.06 | 0 / 0 | mixed | -18 |
| ACEUSDT | 8 of 8 | 22 | +0.38 | +0.32 | -0.49 / -0.37 / +0.54 | 0 / 0 | mixed | -27 |
| HEMIUSDT | 8 of 8 | 20 | +1.41 | +1.15 | -0.30 / -0.25 / -0.18 | 0 / 0 | mixed | -49 |

@@t1_carry
| cell | month | coins touched | coins with Δ$ > 0 / < 0 / = 0 | Δ$ of the coins above zero / below zero | Δ$ all coins | the two largest coins | refused fills of the two largest / all (sum of 8 parts) |
|---|---|---|---|---|---|---|---|
| c4-w240-y90-e50 | A | 4 | 1 / 3 / 0 | +246 / -137 | +109 | AINUSDT, BULLAUSDT: +235 | 11 / 39 |
| c4-w240-y90-e50 | B | 6 | 4 / 2 / 0 | +1 507 / -93 | +1 414 | QUSDT, B2USDT: +1 484 | 46 / 100 |
| c4-w240-y80-e50 | A | 8 | 3 / 5 / 0 | +415 / -211 | +204 | AINUSDT, PTBUSDT: +412 | 18 / 65 |
| c4-w240-y80-e50 | B | 10 | 4 / 6 / 0 | +1 507 / -132 | +1 376 | QUSDT, B2USDT: +1 484 | 46 / 134 |

@@t1_qb
| part | QUSDT fills / refused | B2USDT fills / refused |
|---|---|---|
| B-r3-ph0 | 94 / 2 | 12 / 3 |
| B-r3-ph250 | 108 / 3 | 10 / 3 |
| B-r3-ph500 | 99 / 2 | 14 / 3 |
| B-r3-ph750 | 112 / 2 | 16 / 5 |
| B-r2-ph0 | 122 / 2 | 13 / 3 |
| B-r2-ph250 | 131 / 3 | 12 / 3 |
| B-r2-ph500 | 122 / 2 | 16 / 3 |
| B-r2-ph750 | 138 / 2 | 17 / 5 |

QUSDT: 2 – 3 refused fills in each part, sum of the 8 parts 18, sum of the four R2-base phases 9 (the R3-base parts lie inside them, so at most 9 distinct fills); B2USDT: 3 – 5 per part, sum 28, at most 14 distinct. The same counts stand for y80 and y90 (`regime-B/<part>/gate-<cell>.csv` on srv).

@@c8_cells
| cell | skip share A / B | z16 R1 | z16 R4 | A: parts below R1 / R4 / R2 p5 | A support | B: parts below R1 / R4 / R2 p5 | B support | R2 matched parts A / B (of 8) | parts m_p > 0 A / B |
|---|---|---|---|---|---|---|---|---|---|
| c8-w120-q50-s1 | 0.89 / 0.92 | -12.45 | -9.03 | 8 / 8 / 8 | C-R4 | 8 / 5 / 8 | C-R1only | 0 / 8 | 0 / 0 |
| c8-w120-q50-s3 | 0.97 / 0.97 | -6.08 | -3.85 | 0 / 0 / 8 | C-R2only | 4 / 4 / 8 | C-R2only | 8 / 8 | 0 / 0 |
| c8-w120-q70-s1 | 0.82 / 0.86 | -13.74 | -9.77 | 8 / 5 / 8 | C-R1only | 8 / 8 / 8 | C-R4 | 0 / 7 | 0 / 0 |
| c8-w120-q70-s3 | 0.96 / 0.95 | -10.74 | -7.02 | 0 / 0 / 8 | C-R2only | 8 / 7 / 8 | C-R4 | 8 / 8 | 0 / 0 |
| c8-w240-q50-s1 | 0.81 / 0.84 | 0.22 | 0.19 | 0 / 0 / 8 | C-R2only | 0 / 0 / 6 | C-R2only | 0 / 8 | 0 / 0 |
| c8-w240-q50-s3 | 0.94 / 0.92 | -3.29 | -2.13 | 0 / 0 / 8 | C-R2only | 1 / 0 / 8 | C-R2only | 8 / 8 | 0 / 0 |
| c8-w240-q70-s1 | 0.71 / 0.75 | -0.37 | -0.29 | 0 / 0 / 7 | C-R2only | 1 / 0 / 7 | C-R2only | 0 / 8 | 0 / 0 |
| c8-w240-q70-s3 | 0.90 / 0.89 | -5.56 | -3.67 | 3 / 0 / 8 | C-R2only | 4 / 1 / 8 | C-R2only | 8 / 8 | 0 / 0 |
| c8q-w120-q50-s1 | 0.84 / 0.87 | -6.68 | -4.47 | 3 / 0 / 8 | C-R2only | 5 / 3 / 7 | C-R2only | 7 / 8 | 0 / 0 |
| c8q-w120-q50-s3 | 0.96 / 0.97 | -9.19 | -5.84 | 3 / 0 / 8 | C-R2only | 4 / 4 / 7 | C-R2only | 8 / 8 | 0 / 0 |
| c8q-w120-q70-s1 | 0.78 / 0.80 | -6.58 | -4.77 | 1 / 0 / 7 | C-R2only | 8 / 6 / 8 | C-R4 | 4 / 8 | 0 / 0 |
| c8q-w120-q70-s3 | 0.95 / 0.94 | -8.32 | -5.40 | 3 / 0 / 8 | C-R2only | 6 / 6 / 8 | C-R4 | 8 / 8 | 0 / 0 |
| c8q-w240-q50-s1 | 0.70 / 0.78 | -0.56 | -0.37 | 1 / 0 / 7 | C-R2only | 0 / 0 / 6 | C-R2only | 8 / 8 | 0 / 0 |
| c8q-w240-q50-s3 | 0.90 / 0.92 | -6.06 | -4.03 | 8 / 5 / 8 | C-R1only | 1 / 1 / 8 | C-R2only | 8 / 8 | 0 / 0 |
| c8q-w240-q70-s1 | 0.60 / 0.68 | 0.39 | 0.31 | 0 / 0 / 7 | C-R2only | 0 / 0 / 2 | notC | 8 / 8 | 0 / 0 |
| c8q-w240-q70-s3 | 0.86 / 0.87 | -5.04 | -3.44 | 7 / 3 / 8 | C-R1only | 1 / 0 / 7 | C-R2only | 8 / 8 | 0 / 0 |

Counts over the 16 cells: z16 on R1 below −3.03 in 12, on R4 below −3.35 in 11; cell-months C-R4: A 1, B 4; C-R1 only: A 3, B 1; C-R2 only: A 12, B 10; not C: A 0, B 1; cells with z16 on R1 inside ±1: 4.

@@c8_picks
| pick | z16 R1 / R4 | A: parts m_p > 0 / above both bars / below R4 p5 | A: R3 beaten | B: parts m_p > 0 / above both bars / below R4 p5 | B: R3 beaten |
|---|---|---|---|---|---|
| c8-w240-q70-s1 | -0.37 / -0.29 | 0 / 0 / 0 | 0 of 8 | 0 / 0 / 0 | 6 of 8 |
| c8q-w240-q70-s1 | 0.39 / 0.31 | 0 / 0 / 0 | 0 of 8 | 0 / 2 / 0 | 7 of 8 |

@@above_r1_bar
| cell | label registered | L4 | z16 R1 | z16 R4 | reading (PS-1425 item 4) | skip share A / B | refused fills A / B (sum of parts) | parts m_p > 0 A / B | m_p median A / B (pp) |
|---|---|---|---|---|---|---|---|---|---|
| c4-w240-y90-e50 | T0 grid-wide vol-proxy | T1 | 10.95 | 8.58 | above both size-matched bars: a direction, not an effect | 0.003 / 0.010 | 39 / 100 | 7 / 8 | +0.15 / +1.21 |
| c4-w240-y80-e50 | T0 grid-wide | T1 | 10.77 | 8.77 | above both size-matched bars: a direction, not an effect | 0.005 / 0.014 | 65 / 134 | 8 / 8 | +0.17 / +0.85 |
| c2-w240-lo70-hi90 | TC (diagnostic band of C1) | T0 | 6.66 | 5.30 | above both size-matched bars: a direction, not an effect | 0.181 / 0.190 | 2174 / 1844 | 4 / 1 | -0.01 / -0.47 |
| c3-w30-q95 | T0 vol-proxy | T0 | 6.59 | 4.87 | above both size-matched bars: a direction, not an effect | 0.112 / 0.128 | 1338 / 1244 | 4 / 5 | -0.00 / +0.14 |
| c1-w30-q90 | TC | T0 | 5.76 | 4.21 | above both size-matched bars: a direction, not an effect | 0.171 / 0.186 | 2055 / 1807 | 3 / 1 | -0.06 / -0.32 |
| c3-w30-q85 | T0 | T0 | 5.38 | 3.97 | above both size-matched bars: a direction, not an effect | 0.171 / 0.194 | 2053 / 1886 | 1 / 1 | -0.13 / -0.20 |
| c3-w30-q70 | T0 | T0 | 5.19 | 3.91 | above both size-matched bars: a direction, not an effect | 0.203 / 0.210 | 2430 / 2046 | 1 / 1 | -0.21 / -0.23 |
| c1-w30-q98 | T0 | T0 | 4.24 | 3.37 | above both size-matched bars: a direction, not an effect | 0.057 / 0.078 | 688 / 758 | 8 / 2 | +0.37 / -0.25 |
| c5-l72-q80 | TC | T0 | 3.25 | 1.86 | not decided (above the R1 bar, not above the R4 bar) | 0.654 / 0.617 | 7838 / 6004 | 0 / 1 | -2.08 / -0.87 |
| c6-n1-k2 | T0 | T0 | 3.24 | 2.35 | not decided (above the R1 bar, not above the R4 bar) | 0.450 / 0.437 | 5395 / 4251 | 0 / 1 | -0.86 / -0.46 |
| c2-w60-lo70-hi90 | TC (diagnostic band of C1) | T0 | 3.18 | 2.80 | not decided (above the R1 bar, not above the R4 bar) | 0.165 / 0.168 | 1976 / 1633 | 0 / 3 | -0.58 / -0.12 |

Cells above the R1 bar 3.03: 11; above the R4 bar 3.35 as well: 8.

@@split
| concept | pick (month B) | z_B R1 / R2 | z_A R1 / R2 | best-of-10 bar R1 / R2 | sign of m equal A and B | passes |
|---|---|---|---|---|---|---|
| C1 | c1-w240-q98 | 1.08 / -1.92 | -3.80 / -6.76 | 2.56 / 2.83 | True | False |
| C2 | c2-w60-lo85-hi95 | 2.07 / 0.39 | -2.93 / -29.22 | 2.56 / 2.83 | False | False |
| C3 | c3-w30-q95 | 6.03 / 2.08 | 3.68 / 0.66 | 2.56 / 2.83 | False | False |
| C4 | c4-w240-y90-e50 | 9.68 / 33.76 | 5.96 / 10.40 | 2.56 / 2.83 | True | True |
| C5 | c5-l12-q95 | 3.39 / 0.36 | -10.38 / -11.00 | 2.56 / 2.83 | True | False |
| C6 | c6-n1-k8 | 2.74 / 0.89 | -0.61 / -5.11 | 2.56 / 2.83 | False | False |
| C7 | c7-w240-q50 | -1.05 / -9.96 | 1.62 / -6.66 | 2.56 / 2.83 | True | False |
| C7c | c7c-w240-q30 | -0.24 / -2.23 | -2.02 / -8.58 | 2.56 / 2.83 | True | False |
| C8 | c8-w240-q70-s1 | -1.32 / -8.83 | 0.68 / -6.23 | 2.56 / 2.83 | True | False |
| C8q | c8q-w240-q70-s1 | 4.24 / -3.50 | -3.32 / -6.14 | 2.56 / 2.83 | True | False |

@@perfill
| month | cell | refused / kept fills (sum of 8 parts) | net bps per refused / kept fill | coins with both sets | coins where kept is richer | kept − refused per coin, median (bps) | net $ of the refused / kept fills |
|---|---|---|---|---|---|---|---|
| A | c1-w240-q98 | 1370 / 10617 | +63.4 / +34.9 | 26 | 9 of 26 | -26.2 | +4 345 / +18 505 |
| A | c2-w60-lo85-hi95 | 1273 / 10714 | +68.7 / +34.5 | 35 | 12 of 35 | -37.9 | +4 374 / +18 476 |
| A | c3-w30-q95 | 1338 / 10649 | +0.6 / +42.8 | 31 | 13 of 31 | -18.0 | +41 / +22 809 |
| A | c4-w240-y90-e50 | 39 / 11948 | -55.9 / +38.4 | 4 | 3 of 4 | +27.0 | -109 / +22 959 |
| A | c5-l12-q95 | 4557 / 7430 | +66.3 / +20.8 | 34 | 10 of 34 | -21.5 | +15 108 / +7 742 |
| A | c6-n1-k8 | 383 / 11604 | +44.2 / +37.9 | 20 | 13 of 20 | +17.4 | +846 / +22 004 |
| A | c7-w240-q50 | 7983 / 4004 | +36.0 / +42.4 | 41 | 18 of 41 | -9.5 | +14 352 / +8 498 |
| A | c7c-w240-q30 | 1211 / 10776 | +35.2 / +38.5 | 31 | 15 of 31 | -6.7 | +2 130 / +20 720 |
| A | c8-w240-q70-s1 | 8502 / 3485 | +34.6 / +46.7 | 38 | 23 of 38 | +18.5 | +14 719 / +8 131 |
| A | c8q-w240-q70-s1 | 7186 / 4801 | +39.8 / +35.6 | 37 | 17 of 37 | -8.4 | +14 294 / +8 556 |
| B | c1-w240-q98 | 1245 / 8479 | +19.1 / +26.8 | 33 | 12 of 33 | -25.4 | +1 187 / +11 369 |
| B | c2-w60-lo85-hi95 | 1074 / 8650 | -1.7 / +29.2 | 34 | 14 of 34 | -31.5 | -94 / +12 650 |
| B | c3-w30-q95 | 1244 / 8480 | -13.7 / +31.6 | 34 | 15 of 34 | -10.0 | -855 / +13 411 |
| B | c4-w240-y90-e50 | 100 / 9624 | -282.9 / +29.0 | 6 | 4 of 6 | +55.2 | -1 414 / +13 971 |
| B | c5-l12-q95 | 3535 / 6189 | +5.5 / +37.5 | 34 | 16 of 34 | -18.7 | +964 / +11 592 |
| B | c6-n1-k8 | 442 / 9282 | -20.1 / +28.0 | 17 | 6 of 17 | -56.7 | -444 / +13 000 |
| B | c7-w240-q50 | 6861 / 2863 | +31.4 / +12.5 | 43 | 21 of 43 | -8.5 | +10 766 / +1 790 |
| B | c7c-w240-q30 | 732 / 8992 | +11.1 / +27.0 | 22 | 14 of 22 | +8.3 | +405 / +12 151 |
| B | c8-w240-q70-s1 | 7339 / 2385 | +28.6 / +17.4 | 44 | 22 of 44 | +0.8 | +10 482 / +2 075 |
| B | c8q-w240-q70-s1 | 6581 / 3143 | +16.6 / +45.1 | 41 | 22 of 41 | +3.1 | +5 465 / +7 091 |

@@checks
| check | counts |
|---|---|
| E2 A | 8 parts: rows equal 8, cells equal 8, `m.f64` of the non-empty coins equal 8; 11987 fills, 2986 refused at the 25th-percentile `natf` floor |
| E2 B | 8 parts: rows equal 8, cells equal 8, `m.f64` of the non-empty coins equal 8; 9724 fills, 2419 refused at the 25th-percentile `natf` floor |
| E3 A | 72 part-draws (3 picks × 3 R1 draws × 8 parts), 3852 coin-parts, 43191 removed fills: money over a cent 0, drawdown over a cent 0 |
| E3 B | 72 part-draws (3 picks × 3 R1 draws × 8 parts), 4266 coin-parts, 36354 removed fills: money over a cent 0, drawdown over a cent 0 |
| E4 A | 80 cell-parts (10 picks × 8), 3725 coin-cells over a cent: 0 |
| E4 B | 80 cell-parts (10 picks × 8), 4146 coin-cells over a cent: 0 |
| E5 (both months) | 2040834 fill-readings (94 cells × 16 parts): refused at the print second 672934, at the decision second 672946, print only 296, decision only 308: differ 604 (0.00030); tiers of the picks equal in 10 of 10 |
| E7 (C7c / C8 / C8q picks, both months) | 65133 fill-readings: S_W = 0 in 19104 (0.293), S_W ≥ s in 45858 (0.704), between 0, unknown 171 (0.003) |
| E7 (all 22 C7c / C8 / C8q cells, both months) | 477642 cell-fill readings: S_W = 0 in 0.455, S_W ≥ s in 0.446, between 0.096, unknown 0.003 (the W = 240, s = 1 picks alone are in the row above) |
| r3-short | 6657 coin-parts with a refusal (r3 A 2589, B 2615; r3b A 710, B 743): short 0, missing fills 0 |

