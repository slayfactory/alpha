# TK-1125 retune run M: the limit ladder past the edges of run L (tables M1 - M6 of PS-1437 / PS-1438)

Format only: every number is a column of a TSV written by `alpha-wickentry retune ladder-tables --run m`.

### The reading by the rule written in advance (a label, no winner) (`m-reading.tsv`)
| item | value | detail |
|---|---|---|
| M1 holds over 373 (gain > max(own bands, 4.73)) | no |  |
| M2 holds (gain > Y: a plateau, not a best-of-N draw) | no |  |
| M* has ln 13 or 15 (M3) | no |  |
| M6 does not say chosen on November | no |  |
| M* (WITH (e)) | 111 | S_own 65.92 gain -0.00 bar 4.73 Y 8.91 neighbours 7 of 8 |
| thesis label | not supported: M1 holds over 373 (gain > max(own bands, 4.73)); M2 holds (gain > Y: a plateau, not a best-of-N draw); M* has ln 13 or 15 (M3); M6 does not say chosen on November |  |

### Counts (`m-summary.tsv`)
| item | value |
|---|---|
| rows in the edge stage | 244 |
| grid rows (ids 1 - 240) | 240 |
| distinct base strings | 244 |
| distinct books among the grid rows | 216 |
| grid candidates WITH (e) | 94 |
| grid candidates WITHOUT (e) | 240 |
| ln 13 / 15 grid cells | 120 |
| ln 13 / 15 cells with fills in the dump pass | not computed: no fills.tsv yet |
| ln 13 / 15 cells with 0 deep fills (rung index >= 11) | not computed: no fills.tsv yet |

### Checks (`checks.tsv`)
| check | value |
|---|---|
| cells in the edge stage | 244 |
| phases x blocks per cell | 4 x 3 |
| distinct base strings | 244 |
| distinct books (fp_all of every phase and block) | 220 |
| S recomputed from book.tsv against the reducer's S, all cells: largest difference | 5.00e-5 |
| agree to 4 digits | yes |
| eligible cells (a, e, p) | 98 |
| cells with the stop off and a gated rung-second above 0 (must be 0) | 0 |
| cells with the stop on | 0 |
| cells with the stop on and a gated rung-second above 0 | 0 |

### Equality of the re-run rows with run J / K / L (PS-1437 «Equality») (`equality.tsv`)
| run_l_cell | ref_run | ref_cell | rows | equal_rows | differing_columns | S_run_l | S_ref_from_book |
|---|---|---|---|---|---|---|---|
| edge:0 | run J | edge:0 | 12 | 0 | end_net: 6 rows, max abs diff 2.27e-13, net_bps_fill: 9 rows, max abs diff 2.84e-14, netted_net: 6 rows, max abs diff 1.14e-13 | 41.8515 | 41.8515 |
| edge:0 | run K | edge:0 | 12 | 2 | end_net: 5 rows, max abs diff 9.09e-13, net_bps_fill: 7 rows, max abs diff 2.13e-14, netted_net: 6 rows, max abs diff 2.27e-13 | 41.8515 | 41.8515 |
| edge:243 | run K | edge:2874 | 12 | 3 | end_net: 4 rows, max abs diff 2.27e-13, net_bps_fill: 7 rows, max abs diff 2.84e-14, netted_net: 5 rows, max abs diff 1.14e-13 | 55.6864 | 55.6864 |
| edge:0 | run L | edge:0 | 12 | 0 | end_net: 6 rows, max abs diff 4.55e-13, net_bps_fill: 9 rows, max abs diff 2.84e-14, netted_net: 7 rows, max abs diff 1.14e-13 | 41.8515 | 41.8515 |
| edge:13 | run L | edge:231 | 12 | 0 | end_net: 7 rows, max abs diff 4.55e-13, net_bps_fill: 8 rows, max abs diff 8.53e-14, netted_net: 9 rows, max abs diff 2.27e-13 | 69.1995 | 69.1995 |
| edge:14 | run L | edge:232 | 12 | 0 | end_net: 8 rows, max abs diff 4.55e-13, net_bps_fill: 9 rows, max abs diff 7.11e-14, netted_net: 5 rows, max abs diff 2.27e-13 | 73.9243 | 73.9243 |
| edge:15 | run L | edge:233 | 12 | 1 | end_net: 7 rows, max abs diff 9.09e-13, net_bps_fill: 8 rows, max abs diff 4.26e-14, netted_net: 8 rows, max abs diff 1.14e-13 | 69.8814 | 69.8814 |
| edge:16 | run L | edge:234 | 12 | 1 | end_net: 9 rows, max abs diff 4.55e-13, net_bps_fill: 10 rows, max abs diff 4.97e-14, netted_net: 7 rows, max abs diff 1.14e-13 | 58.5300 | 58.5300 |
| edge:109 | run L | edge:371 | 12 | 0 | end_net: 8 rows, max abs diff 9.09e-13, net_bps_fill: 9 rows, max abs diff 5.68e-14, netted_net: 6 rows, max abs diff 1.14e-13 | 81.0436 | 81.0436 |
| edge:110 | run L | edge:372 | 12 | 5 | end_net: 1 rows, max abs diff 2.27e-13, net_bps_fill: 6 rows, max abs diff 4.26e-14, netted_net: 5 rows, max abs diff 1.14e-13 | 71.2582 | 71.2582 |
| edge:111 | run L | edge:373 | 12 | 1 | end_net: 7 rows, max abs diff 2.27e-13, net_bps_fill: 8 rows, max abs diff 5.68e-14, netted_net: 7 rows, max abs diff 1.14e-13 | 62.6237 | 62.6237 |
| edge:112 | run L | edge:374 | 12 | 0 | end_net: 5 rows, max abs diff 2.27e-13, net_bps_fill: 7 rows, max abs diff 4.26e-14, netted_net: 8 rows, max abs diff 1.14e-13 | 49.3626 | 49.3626 |
| edge:157 | run L | edge:441 | 12 | 1 | end_net: 10 rows, max abs diff 4.55e-13, net_bps_fill: 9 rows, max abs diff 4.26e-14, netted_net: 4 rows, max abs diff 5.68e-14 | 77.5927 | 77.5927 |
| edge:158 | run L | edge:442 | 12 | 4 | end_net: 7 rows, max abs diff 4.55e-13, net_bps_fill: 6 rows, max abs diff 8.53e-14, netted_net: 3 rows, max abs diff 2.84e-14 | 68.3175 | 68.3175 |
| edge:159 | run L | edge:443 | 12 | 2 | end_net: 6 rows, max abs diff 2.27e-13, net_bps_fill: 8 rows, max abs diff 1.14e-13, netted_net: 3 rows, max abs diff 1.14e-13 | 54.7414 | 54.7414 |
| edge:160 | run L | edge:444 | 12 | 1 | end_net: 2 rows, max abs diff 1.14e-13, net_bps_fill: 8 rows, max abs diff 5.68e-14, netted_net: 5 rows, max abs diff 2.84e-14 | 42.0767 | 42.0767 |
| edge:241 | run L | edge:183 | 12 | 0 | end_net: 8 rows, max abs diff 2.27e-13, net_bps_fill: 8 rows, max abs diff 5.68e-14, netted_net: 7 rows, max abs diff 1.14e-13 | 60.5843 | 60.5843 |
| edge:242 | run L | edge:245 | 12 | 4 | end_net: 4 rows, max abs diff 1.14e-13, net_bps_fill: 7 rows, max abs diff 5.68e-14, netted_net: 5 rows, max abs diff 5.68e-14 | 40.1809 | 40.1809 |
| edge:243 | run L | edge:114 | 12 | 0 | end_net: 6 rows, max abs diff 2.27e-13, net_bps_fill: 8 rows, max abs diff 2.84e-14, netted_net: 4 rows, max abs diff 1.14e-13 | 55.6864 | 55.6864 |

### Bars (`bars.tsv`)
| bar | in_this_run | cells_failing | first8_by_S_or_note |
|---|---|---|---|
| (a) net $ < 0 in a tune block of some phase | REJECTS | 0 of 244 |  |
| (e) peak open notional above D0 = 10 000 $ | REJECTS | 146 of 244 | 37, 85, 133, 141, 38, 181, 121, 73 |
| (p) a phase the header lists has no rows | REJECTS | 0 of 244 |  |
| (b) positions per 30 days < 100 in some tune block of some phase | label | 0 of 244 |  |
| (c) net $ without the 3 best coins < 0 | label | 0 of 244 |  |
| (d) end-of-tape exits > 5 % of fills or > 10 % of |net| | label | 244 of 244 | 37, 85, 133, 141, 38, 181, 121, 73 |
| (h) net $ per 1 000 $ of mean open notional < 0.9 x the live control's | label | 244 of 244 | 37, 85, 133, 141, 38, 181, 121, 73 |
| rejected by (a), (e) or (p) | REJECTS | 146 of 244 | peak open / D0: min 0.60, median 1.10, max 2.15 |

### M1 gain over run L's 373 and 245, WITH and WITHOUT (e) (`m1.tsv`)
| variant | M_star | ls | lr | ln | cap | peak_open_usd | S | S_own | own_band | R | R_S_own | R_own_band | gain | bar | gain_gt_bar |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| with_e | 111 | 0.6 | 1.2 | 11 | 0 | 9500 | 62.62 | 65.92 | 2.57 | 373 | 65.92 | 2.57 | -0.00 | 4.73 | no |
| with_e | 111 | 0.6 | 1.2 | 11 | 0 | 9500 | 62.62 | 65.92 | 2.57 | 245 | 66.97 | 7.51 | -1.05 | 7.51 | no |
| without_e | 111 | 0.6 | 1.2 | 11 | 0 | 9500 | 62.62 | 65.92 | 2.57 | 373 | 65.92 | 2.57 | -0.00 | 4.73 | no |
| without_e | 111 | 0.6 | 1.2 | 11 | 0 | 9500 | 62.62 | 65.92 | 2.57 | 245 | 66.97 | 7.51 | -1.05 | 7.51 | no |

### M1 control rows (centre, re-run 373 / 245, 183, 2874) (`m1-refs.tsv`)
| cell | S | S_own | peak_open_usd | flags_abcdehp | run_L_stored_S_own | rerun_minus_stored |
|---|---|---|---|---|---|---|
| 0 | 41.8515 | 52.31 | 8000 | 1110101 |  |  |
| 111 | 62.6237 | 65.92 | 9500 | 1110101 | 65.92 | -0.0000 |
| 241 | 60.5843 | 63.77 | 9500 | 1110101 |  |  |
| 242 | 40.1809 | 66.97 | 6000 | 1110101 | 66.97 | -0.0000 |
| 243 | 55.6864 | 61.87 | 9000 | 1110101 |  |  |

### M2 plateau reading (gain > Y) (`m2.tsv`)
| variant | R | M_star | neighbours | Y | gain | gain_gt_Y | neighbours_above_R | M1_holds | holds_beyond_best_of_N | note |
|---|---|---|---|---|---|---|---|---|---|---|
| with_e | 373 | 111 | 7 of 8 | 8.91 | -0.00 | no | 0 of 7 | no | no | M2 on 7 of 8 neighbours, not bracketed |
| with_e | 245 | 111 | 7 of 8 | 8.91 | -1.05 | no | 0 of 7 | no | no | M2 on 7 of 8 neighbours, not bracketed |
| without_e | 373 | 111 | 7 of 8 | 8.91 | -0.00 | no | 0 of 7 | no | no | M2 on 7 of 8 neighbours, not bracketed |
| without_e | 245 | 111 | 7 of 8 | 8.91 | -1.05 | no | 0 of 7 | no | no | M2 on 7 of 8 neighbours, not bracketed |

### M2 the one-step neighbours of M* (`m2-neighbours.tsv`)
| variant | M_star | axis | step | cell | S_own | passes_variant |
|---|---|---|---|---|---|---|
| with_e | 111 | ls | + | 159 | 60.82 | yes |
| with_e | 111 | ls | - | 63 | 58.76 | no |
| with_e | 111 | lr | + | 112 | 61.70 | yes |
| with_e | 111 | lr | - | 110 | 57.01 | no |
| with_e | 111 | ln | + | 123 | 62.40 | yes |
| with_e | 111 | ln | - | 99 | 60.31 | yes |
| with_e | 111 | cap | + | 119 | 65.92 | yes |
| without_e | 111 | ls | + | 159 | 60.82 | yes |
| without_e | 111 | ls | - | 63 | 58.76 | yes |
| without_e | 111 | lr | + | 112 | 61.70 | yes |
| without_e | 111 | lr | - | 110 | 57.01 | yes |
| without_e | 111 | ln | + | 123 | 62.40 | yes |
| without_e | 111 | ln | - | 99 | 60.31 | yes |
| without_e | 111 | cap | + | 119 | 65.92 | yes |

### M2 Y of 373 on this grid (`m2-refs.tsv`)
| R | cell | neighbours | Y |
|---|---|---|---|
| 373 | 111 | 7 of 8 | 8.91 |
| 245 | 242 | not on this grid |  |

### M3 paired ln 13 / 15 against 11 (`m3.tsv`)
| variant | triples | triples_with_ln11_13_15_candidates | median_ln13_minus_ln11 | positive_ln13 | median_ln15_minus_ln11 | positive_ln15 |
|---|---|---|---|---|---|---|
| with_e | 60 | 22 | -2.46 | 0 | -4.82 | 0 |
| without_e | 60 | 60 | 0.03 | 30 | -1.08 | 27 |

### M3 lots filled at rung index >= 11 per phase (F6) (`m3-deep.tsv`)
| cell | ls | lr | ln | cap | deep_lots_phase_0 | deep_lots_phase_250 | deep_lots_phase_500 | deep_lots_phase_750 | deep_lots_total |
|---|---|---|---|---|---|---|---|---|---|
| 25 | 0.45 | 1.1 | 13 | 0 | n/a | n/a | n/a | n/a | n/a |
| 26 | 0.45 | 1.15 | 13 | 0 | n/a | n/a | n/a | n/a | n/a |
| 27 | 0.45 | 1.2 | 13 | 0 | n/a | n/a | n/a | n/a | n/a |
| 28 | 0.45 | 1.25 | 13 | 0 | n/a | n/a | n/a | n/a | n/a |
| 29 | 0.45 | 1.1 | 13 | 8 | n/a | n/a | n/a | n/a | n/a |
| 30 | 0.45 | 1.15 | 13 | 8 | n/a | n/a | n/a | n/a | n/a |
| 31 | 0.45 | 1.2 | 13 | 8 | n/a | n/a | n/a | n/a | n/a |
| 32 | 0.45 | 1.25 | 13 | 8 | n/a | n/a | n/a | n/a | n/a |
| 33 | 0.45 | 1.1 | 13 | 12 | n/a | n/a | n/a | n/a | n/a |
| 34 | 0.45 | 1.15 | 13 | 12 | n/a | n/a | n/a | n/a | n/a |
| 35 | 0.45 | 1.2 | 13 | 12 | n/a | n/a | n/a | n/a | n/a |
| 36 | 0.45 | 1.25 | 13 | 12 | n/a | n/a | n/a | n/a | n/a |
| 37 | 0.45 | 1.1 | 15 | 0 | n/a | n/a | n/a | n/a | n/a |
| 38 | 0.45 | 1.15 | 15 | 0 | n/a | n/a | n/a | n/a | n/a |
| 39 | 0.45 | 1.2 | 15 | 0 | n/a | n/a | n/a | n/a | n/a |
| 40 | 0.45 | 1.25 | 15 | 0 | n/a | n/a | n/a | n/a | n/a |
| 41 | 0.45 | 1.1 | 15 | 8 | n/a | n/a | n/a | n/a | n/a |
| 42 | 0.45 | 1.15 | 15 | 8 | n/a | n/a | n/a | n/a | n/a |
| 43 | 0.45 | 1.2 | 15 | 8 | n/a | n/a | n/a | n/a | n/a |
| 44 | 0.45 | 1.25 | 15 | 8 | n/a | n/a | n/a | n/a | n/a |
| 45 | 0.45 | 1.1 | 15 | 12 | n/a | n/a | n/a | n/a | n/a |
| 46 | 0.45 | 1.15 | 15 | 12 | n/a | n/a | n/a | n/a | n/a |
| 47 | 0.45 | 1.2 | 15 | 12 | n/a | n/a | n/a | n/a | n/a |
| 48 | 0.45 | 1.25 | 15 | 12 | n/a | n/a | n/a | n/a | n/a |
| 73 | 0.525 | 1.1 | 13 | 0 | n/a | n/a | n/a | n/a | n/a |
| 74 | 0.525 | 1.15 | 13 | 0 | n/a | n/a | n/a | n/a | n/a |
| 75 | 0.525 | 1.2 | 13 | 0 | n/a | n/a | n/a | n/a | n/a |
| 76 | 0.525 | 1.25 | 13 | 0 | n/a | n/a | n/a | n/a | n/a |
| 77 | 0.525 | 1.1 | 13 | 8 | n/a | n/a | n/a | n/a | n/a |
| 78 | 0.525 | 1.15 | 13 | 8 | n/a | n/a | n/a | n/a | n/a |
| 79 | 0.525 | 1.2 | 13 | 8 | n/a | n/a | n/a | n/a | n/a |
| 80 | 0.525 | 1.25 | 13 | 8 | n/a | n/a | n/a | n/a | n/a |
| 81 | 0.525 | 1.1 | 13 | 12 | n/a | n/a | n/a | n/a | n/a |
| 82 | 0.525 | 1.15 | 13 | 12 | n/a | n/a | n/a | n/a | n/a |
| 83 | 0.525 | 1.2 | 13 | 12 | n/a | n/a | n/a | n/a | n/a |
| 84 | 0.525 | 1.25 | 13 | 12 | n/a | n/a | n/a | n/a | n/a |
| 85 | 0.525 | 1.1 | 15 | 0 | n/a | n/a | n/a | n/a | n/a |
| 86 | 0.525 | 1.15 | 15 | 0 | n/a | n/a | n/a | n/a | n/a |
| 87 | 0.525 | 1.2 | 15 | 0 | n/a | n/a | n/a | n/a | n/a |
| 88 | 0.525 | 1.25 | 15 | 0 | n/a | n/a | n/a | n/a | n/a |
| 89 | 0.525 | 1.1 | 15 | 8 | n/a | n/a | n/a | n/a | n/a |
| 90 | 0.525 | 1.15 | 15 | 8 | n/a | n/a | n/a | n/a | n/a |
| 91 | 0.525 | 1.2 | 15 | 8 | n/a | n/a | n/a | n/a | n/a |
| 92 | 0.525 | 1.25 | 15 | 8 | n/a | n/a | n/a | n/a | n/a |
| 93 | 0.525 | 1.1 | 15 | 12 | n/a | n/a | n/a | n/a | n/a |
| 94 | 0.525 | 1.15 | 15 | 12 | n/a | n/a | n/a | n/a | n/a |
| 95 | 0.525 | 1.2 | 15 | 12 | n/a | n/a | n/a | n/a | n/a |
| 96 | 0.525 | 1.25 | 15 | 12 | n/a | n/a | n/a | n/a | n/a |
| 121 | 0.6 | 1.1 | 13 | 0 | n/a | n/a | n/a | n/a | n/a |
| 122 | 0.6 | 1.15 | 13 | 0 | n/a | n/a | n/a | n/a | n/a |
| 123 | 0.6 | 1.2 | 13 | 0 | n/a | n/a | n/a | n/a | n/a |
| 124 | 0.6 | 1.25 | 13 | 0 | n/a | n/a | n/a | n/a | n/a |
| 125 | 0.6 | 1.1 | 13 | 8 | n/a | n/a | n/a | n/a | n/a |
| 126 | 0.6 | 1.15 | 13 | 8 | n/a | n/a | n/a | n/a | n/a |
| 127 | 0.6 | 1.2 | 13 | 8 | n/a | n/a | n/a | n/a | n/a |
| 128 | 0.6 | 1.25 | 13 | 8 | n/a | n/a | n/a | n/a | n/a |
| 129 | 0.6 | 1.1 | 13 | 12 | n/a | n/a | n/a | n/a | n/a |
| 130 | 0.6 | 1.15 | 13 | 12 | n/a | n/a | n/a | n/a | n/a |
| 131 | 0.6 | 1.2 | 13 | 12 | n/a | n/a | n/a | n/a | n/a |
| 132 | 0.6 | 1.25 | 13 | 12 | n/a | n/a | n/a | n/a | n/a |
| 133 | 0.6 | 1.1 | 15 | 0 | n/a | n/a | n/a | n/a | n/a |
| 134 | 0.6 | 1.15 | 15 | 0 | n/a | n/a | n/a | n/a | n/a |
| 135 | 0.6 | 1.2 | 15 | 0 | n/a | n/a | n/a | n/a | n/a |
| 136 | 0.6 | 1.25 | 15 | 0 | n/a | n/a | n/a | n/a | n/a |
| 137 | 0.6 | 1.1 | 15 | 8 | n/a | n/a | n/a | n/a | n/a |
| 138 | 0.6 | 1.15 | 15 | 8 | n/a | n/a | n/a | n/a | n/a |
| 139 | 0.6 | 1.2 | 15 | 8 | n/a | n/a | n/a | n/a | n/a |
| 140 | 0.6 | 1.25 | 15 | 8 | n/a | n/a | n/a | n/a | n/a |
| 141 | 0.6 | 1.1 | 15 | 12 | n/a | n/a | n/a | n/a | n/a |
| 142 | 0.6 | 1.15 | 15 | 12 | n/a | n/a | n/a | n/a | n/a |
| 143 | 0.6 | 1.2 | 15 | 12 | n/a | n/a | n/a | n/a | n/a |
| 144 | 0.6 | 1.25 | 15 | 12 | n/a | n/a | n/a | n/a | n/a |
| 169 | 0.7 | 1.1 | 13 | 0 | n/a | n/a | n/a | n/a | n/a |
| 170 | 0.7 | 1.15 | 13 | 0 | n/a | n/a | n/a | n/a | n/a |
| 171 | 0.7 | 1.2 | 13 | 0 | n/a | n/a | n/a | n/a | n/a |
| 172 | 0.7 | 1.25 | 13 | 0 | n/a | n/a | n/a | n/a | n/a |
| 173 | 0.7 | 1.1 | 13 | 8 | n/a | n/a | n/a | n/a | n/a |
| 174 | 0.7 | 1.15 | 13 | 8 | n/a | n/a | n/a | n/a | n/a |
| 175 | 0.7 | 1.2 | 13 | 8 | n/a | n/a | n/a | n/a | n/a |
| 176 | 0.7 | 1.25 | 13 | 8 | n/a | n/a | n/a | n/a | n/a |
| 177 | 0.7 | 1.1 | 13 | 12 | n/a | n/a | n/a | n/a | n/a |
| 178 | 0.7 | 1.15 | 13 | 12 | n/a | n/a | n/a | n/a | n/a |
| 179 | 0.7 | 1.2 | 13 | 12 | n/a | n/a | n/a | n/a | n/a |
| 180 | 0.7 | 1.25 | 13 | 12 | n/a | n/a | n/a | n/a | n/a |
| 181 | 0.7 | 1.1 | 15 | 0 | n/a | n/a | n/a | n/a | n/a |
| 182 | 0.7 | 1.15 | 15 | 0 | n/a | n/a | n/a | n/a | n/a |
| 183 | 0.7 | 1.2 | 15 | 0 | n/a | n/a | n/a | n/a | n/a |
| 184 | 0.7 | 1.25 | 15 | 0 | n/a | n/a | n/a | n/a | n/a |
| 185 | 0.7 | 1.1 | 15 | 8 | n/a | n/a | n/a | n/a | n/a |
| 186 | 0.7 | 1.15 | 15 | 8 | n/a | n/a | n/a | n/a | n/a |
| 187 | 0.7 | 1.2 | 15 | 8 | n/a | n/a | n/a | n/a | n/a |
| 188 | 0.7 | 1.25 | 15 | 8 | n/a | n/a | n/a | n/a | n/a |
| 189 | 0.7 | 1.1 | 15 | 12 | n/a | n/a | n/a | n/a | n/a |
| 190 | 0.7 | 1.15 | 15 | 12 | n/a | n/a | n/a | n/a | n/a |
| 191 | 0.7 | 1.2 | 15 | 12 | n/a | n/a | n/a | n/a | n/a |
| 192 | 0.7 | 1.25 | 15 | 12 | n/a | n/a | n/a | n/a | n/a |
| 217 | 0.8 | 1.1 | 13 | 0 | n/a | n/a | n/a | n/a | n/a |
| 218 | 0.8 | 1.15 | 13 | 0 | n/a | n/a | n/a | n/a | n/a |
| 219 | 0.8 | 1.2 | 13 | 0 | n/a | n/a | n/a | n/a | n/a |
| 220 | 0.8 | 1.25 | 13 | 0 | n/a | n/a | n/a | n/a | n/a |
| 221 | 0.8 | 1.1 | 13 | 8 | n/a | n/a | n/a | n/a | n/a |
| 222 | 0.8 | 1.15 | 13 | 8 | n/a | n/a | n/a | n/a | n/a |
| 223 | 0.8 | 1.2 | 13 | 8 | n/a | n/a | n/a | n/a | n/a |
| 224 | 0.8 | 1.25 | 13 | 8 | n/a | n/a | n/a | n/a | n/a |
| 225 | 0.8 | 1.1 | 13 | 12 | n/a | n/a | n/a | n/a | n/a |
| 226 | 0.8 | 1.15 | 13 | 12 | n/a | n/a | n/a | n/a | n/a |
| 227 | 0.8 | 1.2 | 13 | 12 | n/a | n/a | n/a | n/a | n/a |
| 228 | 0.8 | 1.25 | 13 | 12 | n/a | n/a | n/a | n/a | n/a |
| 229 | 0.8 | 1.1 | 15 | 0 | n/a | n/a | n/a | n/a | n/a |
| 230 | 0.8 | 1.15 | 15 | 0 | n/a | n/a | n/a | n/a | n/a |
| 231 | 0.8 | 1.2 | 15 | 0 | n/a | n/a | n/a | n/a | n/a |
| 232 | 0.8 | 1.25 | 15 | 0 | n/a | n/a | n/a | n/a | n/a |
| 233 | 0.8 | 1.1 | 15 | 8 | n/a | n/a | n/a | n/a | n/a |
| 234 | 0.8 | 1.15 | 15 | 8 | n/a | n/a | n/a | n/a | n/a |
| 235 | 0.8 | 1.2 | 15 | 8 | n/a | n/a | n/a | n/a | n/a |
| 236 | 0.8 | 1.25 | 15 | 8 | n/a | n/a | n/a | n/a | n/a |
| 237 | 0.8 | 1.1 | 15 | 12 | n/a | n/a | n/a | n/a | n/a |
| 238 | 0.8 | 1.15 | 15 | 12 | n/a | n/a | n/a | n/a | n/a |
| 239 | 0.8 | 1.2 | 15 | 12 | n/a | n/a | n/a | n/a | n/a |
| 240 | 0.8 | 1.25 | 15 | 12 | n/a | n/a | n/a | n/a | n/a |

### M3 per triple (ls, lr, cap), with the ln cells that (e) removes (`m3-triples.tsv`)
| ls | lr | cap | S_own_ln9 | S_own_ln11 | S_own_ln13 | S_own_ln15 | ln11_passes | ln13_passes | ln15_passes | ln_removed_by_e |
|---|---|---|---|---|---|---|---|---|---|---|
| 0.45 | 1.1 | 0 | 30.59 | 35.49 | 40.15 | 47.02 | no | no | no | 13 15 |
| 0.45 | 1.1 | 12 | 28.28 | 32.99 | 36.68 | 38.01 | no | no | no | 13 15 |
| 0.45 | 1.1 | 8 | 23.87 | 26.60 | 28.08 | 29.34 | no | no | no | 13 15 |
| 0.45 | 1.15 | 0 | 41.18 | 49.28 | 57.43 | 61.70 | no | no | no | 13 15 |
| 0.45 | 1.15 | 12 | 40.65 | 48.67 | 54.85 | 57.81 | no | no | no | 13 15 |
| 0.45 | 1.15 | 8 | 36.13 | 37.96 | 42.13 | 45.72 | no | no | no | 13 15 |
| 0.45 | 1.2 | 0 | 49.40 | 58.23 | 58.52 | 59.20 | no | no | no | 13 15 |
| 0.45 | 1.2 | 12 | 49.33 | 58.16 | 59.14 | 59.28 | no | no | no | 13 15 |
| 0.45 | 1.2 | 8 | 47.04 | 51.69 | 53.19 | 50.26 | no | no | no | 13 15 |
| 0.45 | 1.25 | 0 | 55.31 | 55.74 | 54.32 | 52.02 | no | no | no | 13 15 |
| 0.45 | 1.25 | 12 | 55.31 | 55.74 | 53.79 | 51.34 | no | no | no | 13 15 |
| 0.45 | 1.25 | 8 | 54.11 | 53.90 | 52.16 | 49.06 | no | no | no | 13 15 |
| 0.525 | 1.1 | 0 | 39.19 | 44.71 | 50.89 | 53.16 | no | no | no | 13 15 |
| 0.525 | 1.1 | 12 | 38.91 | 44.09 | 48.17 | 49.06 | no | no | no | 13 15 |
| 0.525 | 1.1 | 8 | 34.52 | 36.36 | 37.94 | 40.26 | no | no | no | 13 15 |
| 0.525 | 1.15 | 0 | 48.08 | 51.62 | 58.00 | 59.93 | no | no | no | 13 15 |
| 0.525 | 1.15 | 12 | 47.89 | 51.43 | 57.27 | 58.46 | no | no | no | 13 15 |
| 0.525 | 1.15 | 8 | 42.56 | 44.43 | 48.70 | 51.66 | no | no | no | 13 15 |
| 0.525 | 1.2 | 0 | 55.65 | 58.76 | 61.06 | 59.26 | no | no | no | 13 15 |
| 0.525 | 1.2 | 12 | 55.65 | 58.76 | 61.13 | 59.58 | no | no | no | 13 15 |
| 0.525 | 1.2 | 8 | 54.85 | 58.36 | 57.38 | 53.63 | no | no | no | 13 15 |
| 0.525 | 1.25 | 0 | 59.00 | 62.91 | 59.02 | 58.66 | yes | yes | yes |  |
| 0.525 | 1.25 | 12 | 59.00 | 62.91 | 58.75 | 57.92 | yes | yes | yes |  |
| 0.525 | 1.25 | 8 | 57.99 | 59.34 | 56.17 | 54.18 | yes | yes | yes |  |
| 0.6 | 1.1 | 0 | 43.63 | 52.29 | 54.14 | 55.36 | no | no | no | 13 15 |
| 0.6 | 1.1 | 12 | 43.30 | 52.39 | 54.47 | 56.33 | no | no | no | 13 15 |
| 0.6 | 1.1 | 8 | 41.12 | 41.44 | 42.94 | 45.90 | no | no | no | 13 15 |
| 0.6 | 1.15 | 0 | 54.90 | 57.01 | 60.09 | 62.98 | no | no | no | 13 15 |
| 0.6 | 1.15 | 12 | 54.94 | 57.04 | 59.98 | 62.38 | no | no | no | 13 15 |
| 0.6 | 1.15 | 8 | 52.02 | 52.91 | 57.16 | 56.01 | no | no | no | 13 15 |
| 0.6 | 1.2 | 0 | 60.31 | 65.92 | 62.40 | 56.07 | yes | yes | yes |  |
| 0.6 | 1.2 | 12 | 60.31 | 65.92 | 62.25 | 58.87 | yes | yes | yes |  |
| 0.6 | 1.2 | 8 | 59.15 | 60.64 | 58.77 | 55.69 | yes | yes | yes |  |
| 0.6 | 1.25 | 0 | 65.75 | 61.70 | 54.21 | 51.28 | yes | yes | yes |  |
| 0.6 | 1.25 | 12 | 65.75 | 61.70 | 54.03 | 54.15 | yes | yes | yes |  |
| 0.6 | 1.25 | 8 | 64.64 | 61.40 | 53.14 | 53.26 | yes | yes | yes |  |
| 0.7 | 1.1 | 0 | 56.22 | 55.42 | 55.78 | 59.51 | no | no | no | 13 15 |
| 0.7 | 1.1 | 12 | 56.59 | 55.92 | 56.84 | 60.07 | no | no | no | 13 15 |
| 0.7 | 1.1 | 8 | 53.87 | 52.87 | 53.53 | 55.29 | no | no | no | 13 15 |
| 0.7 | 1.15 | 0 | 57.74 | 62.11 | 62.44 | 60.46 | no | no | no | 13 15 |
| 0.7 | 1.15 | 12 | 57.74 | 62.11 | 61.94 | 58.86 | no | no | no | 13 15 |
| 0.7 | 1.15 | 8 | 57.88 | 59.14 | 59.09 | 56.31 | no | no | no | 13 15 |
| 0.7 | 1.2 | 0 | 60.74 | 60.82 | 58.18 | 52.82 | yes | yes | yes |  |
| 0.7 | 1.2 | 12 | 60.74 | 60.82 | 58.21 | 52.26 | yes | yes | yes |  |
| 0.7 | 1.2 | 8 | 59.68 | 56.90 | 55.00 | 51.54 | yes | yes | yes |  |
| 0.7 | 1.25 | 0 | 57.44 | 56.10 | 52.33 | 52.59 | yes | yes | yes |  |
| 0.7 | 1.25 | 12 | 57.44 | 56.10 | 55.46 | 55.46 | yes | yes | yes |  |
| 0.7 | 1.25 | 8 | 56.90 | 55.56 | 54.56 | 54.56 | yes | yes | yes |  |
| 0.8 | 1.1 | 0 | 53.55 | 53.34 | 54.67 | 54.00 | no | no | no | 13 15 |
| 0.8 | 1.1 | 12 | 53.55 | 53.34 | 53.45 | 50.93 | no | no | no | 13 15 |
| 0.8 | 1.1 | 8 | 54.84 | 54.85 | 55.19 | 54.89 | no | no | no | 13 15 |
| 0.8 | 1.15 | 0 | 55.61 | 57.20 | 55.99 | 49.45 | yes | yes | no | 15 |
| 0.8 | 1.15 | 12 | 55.61 | 57.20 | 55.29 | 47.50 | yes | yes | no | 15 |
| 0.8 | 1.15 | 8 | 54.69 | 52.65 | 50.34 | 50.02 | yes | yes | yes |  |
| 0.8 | 1.2 | 0 | 53.09 | 47.45 | 46.49 | 42.75 | yes | yes | yes |  |
| 0.8 | 1.2 | 12 | 53.09 | 47.45 | 46.35 | 46.92 | yes | yes | yes |  |
| 0.8 | 1.2 | 8 | 51.36 | 46.89 | 44.65 | 44.26 | yes | yes | yes |  |
| 0.8 | 1.25 | 0 | 54.17 | 46.56 | 45.41 | 45.41 | yes | yes | yes |  |
| 0.8 | 1.25 | 12 | 54.17 | 46.56 | 45.14 | 45.14 | yes | yes | yes |  |
| 0.8 | 1.25 | 8 | 53.62 | 46.47 | 44.29 | 44.29 | yes | yes | yes |  |

### M4 top 5 distinct books by S_own (`m4.tsv`)
| rank | cell | d1_ls | deepest_rung_units | lr | ln | cap | peak_open_usd | S | S_own | top3_coin_share_pct | cap_refusals | positions_2026-10 | pct_D0_2026-10 | dd_real_pct_D0_2026-10 | positions_2026-11 | pct_D0_2026-11 | dd_real_pct_D0_2026-11 | positions_2026-12 | pct_D0_2026-12 | dd_real_pct_D0_2026-12 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 111 | 0.6 | 3.715 | 1.2 | 11 | 0 | 9500 | 62.62 | 65.92 | 36.5 | 0 | 473 | 76.11 | 21.26 | 404 | 63.85 | 11.46 | 264 | 47.66 | 10.56 |
| 2 | 100 | 0.6 | 3.576 | 1.25 | 9 | 0 | 8000 | 52.60 | 65.75 | 36.4 | 0 | 468 | 64.28 | 17.94 | 399 | 53.56 | 9.59 | 262 | 39.57 | 8.16 |
| 3 | 104 | 0.6 | 3.576 | 1.25 | 9 | 8 | 8000 | 51.71 | 64.64 | 36.2 | 61 | 468 | 63.17 | 17.94 | 399 | 52.69 | 9.54 | 262 | 39.67 | 8.16 |
| 4 | 64 | 0.525 | 4.889 | 1.25 | 11 | 0 | 9000 | 56.61 | 62.91 | 34.5 | 0 | 517 | 65.98 | 20.68 | 447 | 58.87 | 11.99 | 292 | 47.83 | 11.09 |
| 5 | 123 | 0.6 | 5.35 | 1.2 | 13 | 0 | 9500 | 59.28 | 62.40 | 36.3 | 0 | 478 | 79.05 | 21.19 | 408 | 62.96 | 11.46 | 266 | 49.82 | 10.35 |

### M4 edge rule (cap order none - 12 - 8) (`m4-edges.tsv`)
| variant | M_star | axis | level | position | edge | reading |
|---|---|---|---|---|---|---|
| with_e | 111 | ls | 0.6 | 3 of 5 | inside | bracketed |
| with_e | 111 | lr | 1.2 | 3 of 4 | inside | bracketed |
| with_e | 111 | ln | 11 | 2 of 4 | inside | bracketed |
| with_e | 111 | cap | 0 | 1 of 3 | lowest | not bracketed |
| with_e | 111 | all |  |  |  | bracketed on 3 of 4 axes |
| without_e | 111 | ls | 0.6 | 3 of 5 | inside | bracketed |
| without_e | 111 | lr | 1.2 | 3 of 4 | inside | bracketed |
| without_e | 111 | ln | 11 | 2 of 4 | inside | bracketed |
| without_e | 111 | cap | 0 | 1 of 3 | lowest | not bracketed |
| without_e | 111 | all |  |  |  | bracketed on 3 of 4 axes |

### M4 where the cap binds and the cap twins (`m4-cap.tsv`)
| cap | ln | cells | cells_with_cap_refusals | same_book_as_cap_none_twin |
|---|---|---|---|---|
| 0 | 9 | 20 | 0 |  |
| 0 | 11 | 20 | 0 |  |
| 0 | 13 | 20 | 0 |  |
| 0 | 15 | 20 | 0 |  |
| 12 | 9 | 20 | 8 | 12 |
| 12 | 11 | 20 | 8 | 12 |
| 12 | 13 | 20 | 20 | 0 |
| 12 | 15 | 20 | 20 | 0 |
| 8 | 9 | 20 | 20 | 0 |
| 8 | 11 | 20 | 20 | 0 |
| 8 | 13 | 20 | 20 | 0 |
| 8 | 15 | 20 | 20 | 0 |

### M5 marked drawdown and margin labels (dump pass) (`m5.tsv`)
| cell | block | phases | dd_real_pct_D0_worst | dd_mtm_close_pct_D0_worst | dd_mtm_worst_pct_D0_worst | cross_1pct_breach_phases | cross_2_5pct_breach_phases | ratio_min_lowest | B2_n_med | B3_n_med | B5_n_med | B10_n_med |
|---|---|---|---|---|---|---|---|---|---|---|---|---|

### M6 month concentration (`m6.tsv`)
| subject | cell | S_own | own_pct_2026-10 | rank_2026-10 | own_pct_2026-11 | rank_2026-11 | own_pct_2026-12 | rank_2026-12 | lowest_block |
|---|---|---|---|---|---|---|---|---|---|
| M* | 111 | 65.92 | 77.54 | 51 of 94 | 67.21 | 5 of 94 | 83.61 | 24 of 94 | November 2026 |
| 373 | 111 | 65.92 | 77.54 | 51 of 94 | 67.21 | 5 of 94 | 83.61 | 24 of 94 | November 2026 |
| 245 | 242 | 66.97 | 86.47 | 2 of 94 | 74.71 | 1 of 94 | 91.83 | 3 of 94 | November 2026 |
| top1 | 111 | 65.92 | 77.54 | 51 of 94 | 67.21 | 5 of 94 | 83.61 | 24 of 94 | November 2026 |
| top2 | 100 | 65.75 | 77.76 | 48 of 94 | 66.95 | 7 of 94 | 82.44 | 31 of 94 | November 2026 |
| top3 | 104 | 64.64 | 76.42 | 64 of 94 | 65.87 | 17 of 94 | 82.64 | 28 of 94 | November 2026 |
| top4 | 64 | 62.91 | 70.94 | 86 of 94 | 65.41 | 18 of 94 | 88.57 | 8 of 94 | November 2026 |
| top5 | 123 | 62.40 | 80.53 | 29 of 94 | 66.28 | 11 of 94 | 87.40 | 13 of 94 | November 2026 |

### M6 gain by month (`m6-gain.tsv`)
| R | S_own_gain | gain_2026-10 | gain_2026-11 | gain_2026-12 |
|---|---|---|---|---|
| 373 | 0.00 | 0.00 | 0.00 | 0.00 |
| 245 | -1.05 | -8.94 | -7.51 | -8.22 |

### M6 counts and the label (`m6-counts.tsv`)
| item | value |
|---|---|
| candidates | 94 |
| candidates whose lowest block is November | 94 |
| top 20 by S_own whose lowest block is November | 20 of 20 |
| M* chosen on November | yes |

### Top distinct books by S (WITH the bars) (`top-s.tsv`)
| rank | cell | ls | lk | ln | lr | cap | ihs | S | lowest_block | band | peak_open_usd | peak_over_D0 | S_own | rank_by_S_own | positions | net_usd | pos30_min | labels_failing | gated_pct |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 111 | 0.6 | 1 | 11 | 1.2 | 0 | 0 | 62.62 | November | 2.45 | 9500 | 0.95 | 65.92 | 2 | 1144 | 19358 | 387 | (d)(h) | 0.00 |
| 2 | 241 | 0.4 | 2 | 10 | 1.2 | 0 | 0 | 60.58 | November | 3.40 | 9500 | 0.95 | 63.77 | 7 | 1138 | 19054 | 384 | (d)(h) | 0.00 |
| 3 | 123 | 0.6 | 1 | 13 | 1.2 | 0 | 0 | 59.28 | November | 7.37 | 9500 | 0.95 | 62.40 | 10 | 1154 | 19804 | 392 | (d)(h) | 0.00 |
| 4 | 131 | 0.6 | 1 | 13 | 1.2 | 12 | 0 | 59.14 | November | 6.88 | 9500 | 0.95 | 62.25 | 11 | 1154 | 19606 | 392 | (d)(h) | 0.00 |
| 5 | 115 | 0.6 | 1 | 11 | 1.2 | 8 | 0 | 57.61 | November | 4.80 | 9500 | 0.95 | 60.64 | 20 | 1144 | 18300 | 387 | (d)(h) | 0.00 |
| 6 | 99 | 0.6 | 1 | 9 | 1.2 | 0 | 0 | 57.29 | November | 5.62 | 9500 | 0.95 | 60.31 | 21 | 1128 | 18549 | 382 | (d)(h) | 0.00 |
| 7 | 64 | 0.525 | 1 | 11 | 1.25 | 0 | 0 | 56.61 | November | 4.35 | 9000 | 0.90 | 62.91 | 8 | 1258 | 17896 | 425 | (d)(h) | 0.00 |
| 8 | 103 | 0.6 | 1 | 9 | 1.2 | 8 | 0 | 56.19 | November | 6.07 | 9500 | 0.95 | 59.15 | 25 | 1128 | 18068 | 382 | (d)(h) | 0.00 |
| 9 | 135 | 0.6 | 1 | 15 | 1.2 | 0 | 0 | 56.07 | November | 10.03 | 10000 | 1.00 | 56.07 | 46 | 1159 | 20067 | 394 | (d)(h) | 0.00 |
| 10 | 143 | 0.6 | 1 | 15 | 1.2 | 12 | 0 | 55.93 | November | 7.63 | 9500 | 0.95 | 58.87 | 29 | 1159 | 19694 | 394 | (d)(h) | 0.00 |
| 11 | 127 | 0.6 | 1 | 13 | 1.2 | 8 | 0 | 55.83 | November | 5.18 | 9500 | 0.95 | 58.77 | 30 | 1154 | 18260 | 392 | (d)(h) | 0.00 |
| 12 | 243 | 0.35 | 2 | 10 | 1.25 | 0 | 0 | 55.69 | November | 4.26 | 9000 | 0.90 | 61.87 | 12 | 1252 | 17668 | 423 | (d)(h) | 0.00 |
| 13 | 159 | 0.7 | 1 | 11 | 1.2 | 0 | 0 | 54.74 | November | 4.14 | 9000 | 0.90 | 60.82 | 16 | 980 | 17417 | 326 | (d)(h) | 0.00 |
| 14 | 147 | 0.7 | 1 | 9 | 1.2 | 0 | 0 | 54.66 | November | 2.68 | 9000 | 0.90 | 60.74 | 18 | 968 | 16851 | 321 | (d)(h) | 0.00 |
| 15 | 206 | 0.8 | 1 | 11 | 1.15 | 0 | 0 | 54.34 | November | 13.89 | 9500 | 0.95 | 57.20 | 39 | 823 | 18770 | 281 | (d)(h) | 0.00 |
| 16 | 151 | 0.7 | 1 | 9 | 1.2 | 8 | 0 | 53.71 | November | 2.78 | 9000 | 0.90 | 59.68 | 23 | 968 | 16437 | 321 | (d)(h) | 0.00 |
| 17 | 68 | 0.525 | 1 | 11 | 1.25 | 8 | 0 | 53.41 | November | 3.87 | 9000 | 0.90 | 59.34 | 24 | 1258 | 17183 | 425 | (d)(h) | 0.00 |
| 18 | 218 | 0.8 | 1 | 13 | 1.15 | 0 | 0 | 53.19 | November | 14.48 | 9500 | 0.95 | 55.99 | 47 | 830 | 19497 | 284 | (d)(h) | 0.00 |
| 19 | 76 | 0.525 | 1 | 13 | 1.25 | 0 | 0 | 53.12 | November | 8.50 | 9000 | 0.90 | 59.02 | 26 | 1264 | 18166 | 429 | (d)(h) | 0.00 |
| 20 | 52 | 0.525 | 1 | 9 | 1.25 | 0 | 0 | 53.10 | November | 5.89 | 9000 | 0.90 | 59.00 | 27 | 1247 | 17388 | 420 | (d)(h) | 0.00 |

### Top distinct books by S_own (`top-own.tsv`)
| rank | cell | ls | lk | ln | lr | cap | ihs | S | lowest_block | band | peak_open_usd | peak_over_D0 | S_own | rank_by_S_own | positions | net_usd | pos30_min | labels_failing | gated_pct |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 242 | 0.45 | 2 | 8 | 1.3 | 0 | 0 | 40.18 | November | 4.51 | 6000 | 0.60 | 66.97 | 1 | 998 | 13397 | 337 | (d)(h) | 0.00 |
| 2 | 111 | 0.6 | 1 | 11 | 1.2 | 0 | 0 | 62.62 | November | 2.45 | 9500 | 0.95 | 65.92 | 2 | 1144 | 19358 | 387 | (d)(h) | 0.00 |
| 3 | 100 | 0.6 | 1 | 9 | 1.25 | 0 | 0 | 52.60 | November | 1.92 | 8000 | 0.80 | 65.75 | 4 | 1128 | 16271 | 384 | (d)(h) | 0.00 |
| 4 | 104 | 0.6 | 1 | 9 | 1.25 | 8 | 0 | 51.71 | November | 1.96 | 8000 | 0.80 | 64.64 | 6 | 1128 | 16045 | 384 | (d)(h) | 0.00 |
| 5 | 241 | 0.4 | 2 | 10 | 1.2 | 0 | 0 | 60.58 | November | 3.40 | 9500 | 0.95 | 63.77 | 7 | 1138 | 19054 | 384 | (d)(h) | 0.00 |
| 6 | 64 | 0.525 | 1 | 11 | 1.25 | 0 | 0 | 56.61 | November | 4.35 | 9000 | 0.90 | 62.91 | 8 | 1258 | 17896 | 425 | (d)(h) | 0.00 |
| 7 | 123 | 0.6 | 1 | 13 | 1.2 | 0 | 0 | 59.28 | November | 7.37 | 9500 | 0.95 | 62.40 | 10 | 1154 | 19804 | 392 | (d)(h) | 0.00 |
| 8 | 131 | 0.6 | 1 | 13 | 1.2 | 12 | 0 | 59.14 | November | 6.88 | 9500 | 0.95 | 62.25 | 11 | 1154 | 19606 | 392 | (d)(h) | 0.00 |
| 9 | 243 | 0.35 | 2 | 10 | 1.25 | 0 | 0 | 55.69 | November | 4.26 | 9000 | 0.90 | 61.87 | 12 | 1252 | 17668 | 423 | (d)(h) | 0.00 |
| 10 | 112 | 0.6 | 1 | 11 | 1.25 | 0 | 0 | 49.36 | November | 6.77 | 8000 | 0.80 | 61.70 | 13 | 1140 | 16704 | 389 | (d)(h) | 0.00 |
| 11 | 116 | 0.6 | 1 | 11 | 1.25 | 8 | 0 | 49.12 | November | 4.51 | 8000 | 0.80 | 61.40 | 15 | 1140 | 16306 | 389 | (d)(h) | 0.00 |
| 12 | 159 | 0.7 | 1 | 11 | 1.2 | 0 | 0 | 54.74 | November | 4.14 | 9000 | 0.90 | 60.82 | 16 | 980 | 17417 | 326 | (d)(h) | 0.00 |

### Best S by ls x lr (eligible) (`pair-ls-lr.tsv`)
| ls\lr | 1.1 | 1.15 | 1.2 | 1.25 |
|---|---|---|---|---|
| 0.45 | - | - | - | - |
| 0.525 | - | - | - | 56.61 (12 cells, peak 0.90) |
| 0.6 | - | - | 62.62 (12 cells, peak 0.95) | 52.60 (12 cells, peak 0.80) |
| 0.7 | - | - | 54.74 (12 cells, peak 0.90) | 43.08 (12 cells, peak 0.75) |
| 0.8 | - | 54.34 (10 cells, peak 0.95) | 39.82 (12 cells, peak 0.75) | 35.21 (12 cells, peak 0.65) |

### Best S by ln x cap (eligible) (`pair-ln-cap.tsv`)
| ln\cap | 0 | 8 | 12 |
|---|---|---|---|
| 9 | 57.29 (8 cells, peak 0.95) | 56.19 (8 cells, peak 0.95) | 57.29 (8 cells, peak 0.95) |
| 11 | 62.62 (8 cells, peak 0.95) | 57.61 (8 cells, peak 0.95) | 62.62 (8 cells, peak 0.95) |
| 13 | 59.28 (8 cells, peak 0.95) | 55.83 (8 cells, peak 0.95) | 59.14 (8 cells, peak 0.95) |
| 15 | 56.07 (7 cells, peak 1.00) | 52.91 (8 cells, peak 0.95) | 55.93 (7 cells, peak 0.95) |

### S by level of each axis (`levels.tsv`)
| axis | level | cells | eligible | peak_le_D0 | median_S_all | median_S_elig | best_S_elig | best_S_cell | median_S_own_elig | best_S_own_elig | median_peak_over_D0 | min_peak_over_D0 | median_gated_pct |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| ls | 0.45 | 48 | 0 | 0 | 59.09 |  |  |  |  |  | 1.30 | 1.05 | 0.000 |
| ls | 0.525 | 48 | 12 | 12 | 60.28 | 52.99 | 56.61 | 64 | 58.88 | 62.91 | 1.15 | 0.90 | 0.000 |
| ls | 0.6 | 48 | 24 | 24 | 58.56 | 52.75 | 62.62 | 111 | 60.31 | 65.92 | 1.05 | 0.80 | 0.000 |
| ls | 0.7 | 48 | 24 | 24 | 56.94 | 44.73 | 54.74 | 159 | 56.10 | 60.82 | 1.00 | 0.75 | 0.000 |
| ls | 0.8 | 48 | 34 | 34 | 43.67 | 37.37 | 54.34 | 206 | 47.45 | 57.20 | 0.93 | 0.65 | 0.000 |
| lk | 1 | 240 | 94 | 94 | 57.60 | 49.24 | 62.62 | 111 | 55.58 | 65.92 | 1.10 | 0.65 | 0.000 |
| ln | 9 | 60 | 24 | 24 | 56.50 | 52.39 | 57.29 | 99 | 57.71 | 65.75 | 1.08 | 0.65 | 0.000 |
| ln | 11 | 60 | 24 | 24 | 58.98 | 49.69 | 62.62 | 111 | 57.20 | 65.92 | 1.10 | 0.75 | 0.000 |
| ln | 13 | 60 | 24 | 24 | 59.06 | 46.95 | 59.28 | 123 | 54.78 | 62.40 | 1.10 | 0.75 | 0.000 |
| ln | 15 | 60 | 22 | 22 | 57.08 | 46.09 | 56.07 | 135 | 52.70 | 58.87 | 1.10 | 0.75 | 0.000 |
| lr | 1.1 | 60 | 0 | 0 | 67.69 |  |  |  |  |  | 1.48 | 1.05 | 0.000 |
| lr | 1.15 | 60 | 10 | 10 | 63.15 | 52.68 | 54.34 | 206 | 55.45 | 57.20 | 1.17 | 0.95 | 0.000 |
| lr | 1.2 | 60 | 36 | 36 | 56.25 | 52.37 | 62.62 | 111 | 56.49 | 65.92 | 0.95 | 0.75 | 0.000 |
| lr | 1.25 | 60 | 48 | 48 | 47.46 | 44.12 | 56.61 | 64 | 55.46 | 65.75 | 0.82 | 0.65 | 0.000 |
| cap | 0 | 80 | 31 | 31 | 60.98 | 50.17 | 62.62 | 111 | 56.07 | 65.92 | 1.10 | 0.65 | 0.000 |
| cap | 8 | 80 | 32 | 32 | 53.56 | 47.67 | 57.61 | 115 | 54.56 | 64.64 | 1.05 | 0.65 | 0.000 |
| cap | 12 | 80 | 31 | 31 | 60.76 | 49.65 | 62.62 | 119 | 56.10 | 65.92 | 1.10 | 0.65 | 0.000 |
| ihs | 0 | 240 | 94 | 94 | 57.60 | 49.24 | 62.62 | 111 | 55.58 | 65.92 | 1.10 | 0.65 | 0.000 |

### Speed (`speed.tsv`)
(no file)

