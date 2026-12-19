### E2 (lever walk = the same fills dropped from the file and walked plain)
| month | parts | fills | refused | rows_equal | m_equal | cells_equal |
|---|---|---|---|---|---|---|
| A | 8 | 11987 | 2986 | 8 | 8 | 8 |
| B | 8 | 9724 | 2419 | 8 | 8 | 8 |

### E3 (3 R1 draws per part and cell re-walked against the thinned stored rows)
| month | cell | part_draws | coin_parts | removed_fills | money_over_cent | dd_over_cent | money_max_abs |
|---|---|---|---|---|---|---|---|
| A | c3-w30-q95 | 24 | 1284 | 4014 | 0 | 0 | 0.00 |
| A | c5-l12-q95 | 24 | 1284 | 13671 | 0 | 0 | 0.00 |
| A | c8-w240-q70-s1 | 24 | 1284 | 25506 | 0 | 0 | 0.00 |
| B | c3-w30-q95 | 24 | 1422 | 3732 | 0 | 0 | 0.00 |
| B | c5-l12-q95 | 24 | 1422 | 10605 | 0 | 0 | 0.00 |
| B | c8-w240-q70-s1 | 24 | 1422 | 22017 | 0 | 0 | 0.00 |

### E4 (the picks' kept fills walked as `ctrl-live` and as its `onepos` twin)
| month | cell_parts | coins | coins_over_cent |
|---|---|---|---|
| A | 80 | 3725 | 0 |
| B | 80 | 4146 | 0 |

### E5 (verdict at the print second against the decision second, all 94 cells and 16 parts)
| month | cell | refused_print | refused_decision | print_only | decision_only | fills | differ_share |
|---|---|---|---|---|---|---|---|
| A | c1-w240-q98 | 1370 | 1371 | 0 | 1 | 11987 | 0.00 |
| A | c2-w60-lo85-hi95 | 1273 | 1273 | 0 | 0 | 11987 | 0.00 |
| A | c3-w30-q95 | 1338 | 1338 | 0 | 0 | 11987 | 0.00 |
| A | c4-w240-y90-e50 | 39 | 31 | 8 | 0 | 11987 | 0.00 |
| A | c5-l12-q95 | 4557 | 4555 | 2 | 0 | 11987 | 0.00 |
| A | c6-n1-k8 | 383 | 383 | 0 | 0 | 11987 | 0.00 |
| A | c7-w240-q50 | 7983 | 7991 | 0 | 8 | 11987 | 0.00 |
| A | c7c-w240-q30 | 1211 | 1213 | 0 | 2 | 11987 | 0.00 |
| A | c8-w240-q70-s1 | 8502 | 8510 | 0 | 8 | 11987 | 0.00 |
| A | c8q-w240-q70-s1 | 7186 | 7186 | 0 | 0 | 11987 | 0.00 |
| B | c1-w240-q98 | 1245 | 1245 | 0 | 0 | 9724 | 0.00 |
| B | c2-w60-lo85-hi95 | 1074 | 1085 | 2 | 13 | 9724 | 0.00 |
| B | c3-w30-q95 | 1244 | 1254 | 6 | 16 | 9724 | 0.00 |
| B | c4-w240-y90-e50 | 100 | 100 | 0 | 0 | 9724 | 0.00 |
| B | c5-l12-q95 | 3535 | 3535 | 0 | 0 | 9724 | 0.00 |
| B | c6-n1-k8 | 442 | 442 | 0 | 0 | 9724 | 0.00 |
| B | c7-w240-q50 | 6861 | 6879 | 0 | 18 | 9724 | 0.00 |
| B | c7c-w240-q30 | 732 | 734 | 0 | 2 | 9724 | 0.00 |
| B | c8-w240-q70-s1 | 7339 | 7339 | 0 | 0 | 9724 | 0.00 |
| B | c8q-w240-q70-s1 | 6581 | 6581 | 0 | 0 | 9724 | 0.00 |

All cells: 2040834 fill-readings, refused at the print 672934, at the decision 672946, differ 604 (0.00030 of fills).

Tiers of the ten picks under both readings (the labels of the decision reading carry no best-of-94 / by-chance suffix: only the picks were run):
| cell | tier_A_print | tier_B_print | label_print | tier_A_decision | tier_B_decision | label_decision | same |
|---|---|---|---|---|---|---|---|
| c1-w240-q98 | C | H0 | TC vol-proxy | C | H0 | TC | True |
| c2-w60-lo85-hi95 | C | H0 | TC vol-proxy (diagnostic band of C1) | C | H0 | TC (diagnostic band of C1) | True |
| c3-w30-q95 | H0 | H0 | T0 vol-proxy | H0 | H0 | T0 | True |
| c4-w240-y90-e50 | H0 | H0 | T0 grid-wide vol-proxy | H0 | H0 | T0 grid-wide | True |
| c5-l12-q95 | C | H0 | TC vol-proxy | C | H0 | TC | True |
| c6-n1-k8 | C | H0 | TC vol-proxy | C | H0 | TC | True |
| c7-w240-q50 | C | C | TC vol-proxy | C | C | TC | True |
| c7c-w240-q30 | C | H0 | TC vol-proxy | C | H0 | TC | True |
| c8-w240-q70-s1 | C | C | TC vol-proxy | C | C | TC | True |
| c8q-w240-q70-s1 | C | H0 | TC vol-proxy | C | H0 | TC | True |

### E7 (share of fills with `S_W >= s` and with `S_W = 0` in C7c / C8 / C8q)
| month | cell | fills | unknown | s_zero | s_between | s_ge | share_S0 | share_S_ge |
|---|---|---|---|---|---|---|---|---|
| A | c7c-w240-q30 | 11987 | 14 | 3337 | 0 | 8636 | 0.28 | 0.72 |
| A | c8-w240-q70-s1 | 11987 | 14 | 3337 | 0 | 8636 | 0.28 | 0.72 |
| A | c8q-w240-q70-s1 | 11987 | 14 | 3337 | 0 | 8636 | 0.28 | 0.72 |
| B | c7c-w240-q30 | 9724 | 43 | 3031 | 0 | 6650 | 0.31 | 0.68 |
| B | c8-w240-q70-s1 | 9724 | 43 | 3031 | 0 | 6650 | 0.31 | 0.68 |
| B | c8q-w240-q70-s1 | 9724 | 43 | 3031 | 0 | 6650 | 0.31 | 0.68 |

All C7c / C8 / C8q cells: share of fills with S_W = 0 0.455, with S_W >= s 0.446, between 0.096, unknown 0.003.

### r3-short (coin-parts where fewer than `n_c` fills have a finite comparator key, so the comparator refused fewer)
| mode | month | coin_parts | short | missing_fills |
|---|---|---|---|---|
| r3 | A | 2589 | 0 | 0 |
| r3 | B | 2615 | 0 | 0 |
| r3b | A | 710 | 0 | 0 |
| r3b | B | 743 | 0 | 0 |

### Per fill: net bps of the REFUSED against the KEPT fills (stored base rows; the picks; both months; spec § 7)
| month | cell | coins | refused | kept | refused_bps_per_fill | kept_bps_per_fill | ref_usd | kept_usd | coins_both | kept_richer | median_kept_minus_refused_bps |
|---|---|---|---|---|---|---|---|---|---|---|---|
| A | c1-w240-q98 | 57 | 1370 | 10617 | 63.43 | 34.86 | 4345.28 | 18504.53 | 26 | 9 | -26.18 |
| A | c2-w60-lo85-hi95 | 57 | 1273 | 10714 | 68.72 | 34.49 | 4374.20 | 18475.61 | 35 | 12 | -37.88 |
| A | c3-w30-q95 | 57 | 1338 | 10649 | 0.61 | 42.84 | 40.51 | 22809.30 | 31 | 13 | -18.03 |
| A | c4-w240-y90-e50 | 57 | 39 | 11948 | -55.94 | 38.43 | -109.08 | 22958.90 | 4 | 3 | 27.02 |
| A | c5-l12-q95 | 57 | 4557 | 7430 | 66.31 | 20.84 | 15108.03 | 7741.78 | 34 | 10 | -21.51 |
| A | c6-n1-k8 | 57 | 383 | 11604 | 44.17 | 37.92 | 845.89 | 22003.93 | 20 | 13 | 17.41 |
| A | c7-w240-q50 | 57 | 7983 | 4004 | 35.96 | 42.45 | 14351.52 | 8498.30 | 41 | 18 | -9.46 |
| A | c7c-w240-q30 | 57 | 1211 | 10776 | 35.18 | 38.46 | 2130.00 | 20719.82 | 31 | 15 | -6.70 |
| A | c8-w240-q70-s1 | 57 | 8502 | 3485 | 34.62 | 46.66 | 14718.59 | 8131.23 | 38 | 23 | 18.50 |
| A | c8q-w240-q70-s1 | 57 | 7186 | 4801 | 39.78 | 35.64 | 14294.11 | 8555.70 | 37 | 17 | -8.44 |
| B | c1-w240-q98 | 63 | 1245 | 8479 | 19.07 | 26.82 | 1187.31 | 11368.87 | 33 | 12 | -25.45 |
| B | c2-w60-lo85-hi95 | 63 | 1074 | 8650 | -1.74 | 29.25 | -93.54 | 12649.72 | 34 | 14 | -31.54 |
| B | c3-w30-q95 | 63 | 1244 | 8480 | -13.75 | 31.63 | -855.11 | 13411.29 | 34 | 15 | -10.00 |
| B | c4-w240-y90-e50 | 63 | 100 | 9624 | -282.89 | 29.03 | -1414.44 | 13970.62 | 6 | 4 | 55.19 |
| B | c5-l12-q95 | 63 | 3535 | 6189 | 5.46 | 37.46 | 964.38 | 11591.79 | 34 | 16 | -18.73 |
| B | c6-n1-k8 | 63 | 442 | 9282 | -20.09 | 28.01 | -443.95 | 13000.13 | 17 | 6 | -56.73 |
| B | c7-w240-q50 | 63 | 6861 | 2863 | 31.38 | 12.50 | 10766.28 | 1789.89 | 43 | 21 | -8.49 |
| B | c7c-w240-q30 | 63 | 732 | 8992 | 11.06 | 27.03 | 404.87 | 12151.31 | 22 | 14 | 8.28 |
| B | c8-w240-q70-s1 | 63 | 7339 | 2385 | 28.56 | 17.40 | 10481.58 | 2074.60 | 44 | 22 | 0.77 |
| B | c8q-w240-q70-s1 | 63 | 6581 | 3143 | 16.61 | 45.12 | 5464.87 | 7091.31 | 41 | 22 | 3.10 |

### Per coin, in % of the coin's capital (Δ net, median over the parts of each coin; coins with ≥ 1 refused fill)
| cell | month | coins | dnet_pp min / p25 / median / p75 / max | rise / fall / mixed | d_usd |
|---|---|---|---|---|---|
| c1-w240-q98 | A | 30 | -4.65 / -0.89 / -0.29 / +0.01 / +1.33 | 1 / 7 / 22 | -4345 |
| c2-w60-lo85-hi95 | A | 37 | -3.98 / -1.10 / -0.30 / +0.00 / +1.88 | 0 / 8 / 29 | -4374 |
| c3-w30-q95 | A | 33 | -3.33 / -1.21 / -0.36 / -0.01 / +9.08 | 2 / 7 / 24 | -41 |
| c4-w240-y90-e50 | A | 4 | -0.56 / -0.29 / -0.10 / +0.23 / +0.94 | 0 / 0 / 4 | 109 |
| c5-l12-q95 | A | 42 | -8.74 / -2.45 / -1.31 / -0.18 / +11.59 | 2 / 22 / 18 | -15108 |
| c6-n1-k8 | A | 21 | -2.86 / -0.73 / -0.08 / +0.00 / +1.01 | 0 / 3 / 18 | -846 |
| c7-w240-q50 | A | 56 | -19.30 / -2.33 / -0.86 / -0.14 / +8.30 | 5 / 22 / 29 | -14352 |
| c7c-w240-q30 | A | 31 | -3.07 / -0.53 / -0.16 / +0.00 / +5.09 | 1 / 3 / 27 | -2130 |
| c8-w240-q70-s1 | A | 55 | -15.05 / -2.80 / -0.85 / -0.08 / +8.95 | 4 / 22 / 29 | -14719 |
| c8q-w240-q70-s1 | A | 52 | -12.15 / -2.84 / -1.03 / -0.13 / +9.72 | 5 / 25 / 22 | -14294 |
| c1-w240-q98 | B | 33 | -3.24 / -0.82 / -0.33 / -0.01 / +3.39 | 2 / 5 / 26 | -1187 |
| c2-w60-lo85-hi95 | B | 35 | -4.15 / -0.51 / -0.19 / -0.01 / +4.00 | 1 / 3 / 31 | 94 |
| c3-w30-q95 | B | 35 | -3.89 / -0.57 / -0.11 / +0.06 / +7.44 | 4 / 5 / 26 | 855 |
| c4-w240-y90-e50 | B | 6 | -0.37 / -0.18 / +0.08 / +0.82 / +2.23 | 2 / 0 / 4 | 1414 |
| c5-l12-q95 | B | 42 | -6.07 / -1.48 / -0.51 / +0.00 / +6.59 | 5 / 12 / 25 | -964 |
| c6-n1-k8 | B | 17 | -1.94 / -0.52 / -0.20 / +0.00 / +3.73 | 2 / 1 / 14 | 444 |
| c7-w240-q50 | B | 56 | -12.23 / -1.43 / -0.60 / -0.01 / +2.15 | 2 / 16 / 38 | -10766 |
| c7c-w240-q30 | B | 25 | -3.43 / -0.20 / +0.00 / +0.09 / +1.97 | 1 / 2 / 22 | -405 |
| c8-w240-q70-s1 | B | 59 | -10.33 / -1.26 / -0.58 / +0.17 / +1.74 | 2 / 15 / 42 | -10482 |
| c8q-w240-q70-s1 | B | 60 | -7.86 / -1.20 / -0.52 / +0.13 / +3.75 | 5 / 14 / 41 | -5465 |

### Amendment A1 (PS-1425): the registered labels read against R4 (size-matched AND clustered)
Registered labels (PS-1424): {'TC': np.int64(73), 'T0': np.int64(14), 'empty': np.int64(7)}. Labels under R1 + R4 (`L4`): {'T0': np.int64(73), 'TC': np.int64(12), 'empty': np.int64(7), 'T1': np.int64(2)}.

The 73 registered TC cells by the support of their C reading (best of the two months: C-R4 > C-R1only > C-R2only):
| concept | C-R1only | C-R2only | C-R4 | TC cells |
|---|---|---|---|---|
| C1 | 2 | 8 | 0 | 10 |
| C2 | 0 | 6 | 0 | 6 |
| C3 | 3 | 6 | 0 | 9 |
| C4 | 0 | 0 | 1 | 1 |
| C5 | 1 | 6 | 5 | 12 |
| C6 | 1 | 6 | 1 | 8 |
| C7 | 1 | 5 | 0 | 6 |
| C7c | 0 | 5 | 0 | 5 |
| C8 | 0 | 5 | 3 | 8 |
| C8q | 2 | 4 | 2 | 8 |
| all | 10 | 51 | 12 | 73 |

Matched-only C (≥ 6 matched parts AND m_p below R2 p5 in ≥ 6 of them, in a month): 23 cells; by concept:
| concept | cells | c_matched_cells |
|---|---|---|
| C1 | 12 | 0 |
| C2 | 6 | 0 |
| C3 | 12 | 0 |
| C4 | 12 | 0 |
| C5 | 12 | 7 |
| C6 | 12 | 0 |
| C7 | 6 | 0 |
| C7c | 6 | 0 |
| C8 | 8 | 8 |
| C8q | 8 | 8 |

Best-of-94 bars on the 16-part z: R1 3.028 (PS-1424 bar 3.03), R4 3.346.

The 11 cells above the R1 bar, with their R4 z:
| cell | label | z16_r1 | z16_r4 | above_r4 | L4 |
|---|---|---|---|---|---|
| c4-w240-y90-e50 | T0 grid-wide vol-proxy | 10.95 | 8.58 | True | T1 |
| c4-w240-y80-e50 | T0 grid-wide | 10.77 | 8.77 | True | T1 |
| c2-w240-lo70-hi90 | TC (diagnostic band of C1) | 6.66 | 5.30 | True | T0 |
| c3-w30-q95 | T0 vol-proxy | 6.59 | 4.87 | True | T0 |
| c1-w30-q90 | TC | 5.76 | 4.21 | True | T0 |
| c3-w30-q85 | T0 | 5.38 | 3.97 | True | T0 |
| c3-w30-q70 | T0 | 5.19 | 3.91 | True | T0 |
| c1-w30-q98 | T0 | 4.24 | 3.37 | True | T0 |
| c5-l72-q80 | TC | 3.25 | 1.86 | False | T0 |
| c6-n1-k2 | T0 | 3.24 | 2.35 | False | T0 |
| c2-w60-lo70-hi90 | TC (diagnostic band of C1) | 3.18 | 2.80 | False | T0 |

The ten picks under R4:
| cell | label | L4 | tier_A | tier_A_r4 | tier_B | tier_B_r4 | c_r4_A | c_r1_A | c_r2_A | support_A | c_r4_B | c_r1_B | c_r2_B | support_B | z16_r1 | z16_r4 | above_r4 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| c1-w240-q98 | TC vol-proxy | T0 | C | H0 | H0 | H0 | 1 | 3 | 6 | C-R2only | 0 | 0 | 3 | notC | -1.51 | -1.12 | False |
| c2-w60-lo85-hi95 | TC vol-proxy (diagnostic band of C1) | T0 | C | H0 | H0 | H0 | 0 | 1 | 8 | C-R2only | 0 | 0 | 4 | notC | -0.61 | -0.37 | False |
| c3-w30-q95 | T0 vol-proxy | T0 | H0 | H0 | H0 | H0 | 0 | 0 | 1 | notC | 0 | 0 | 3 | notC | 6.59 | 4.87 | True |
| c4-w240-y90-e50 | T0 grid-wide vol-proxy | T1 | H0 | H0 | H0 | H1 | 0 | 0 | 1 | notC | 0 | 0 | 0 | notC | 10.95 | 8.58 | True |
| c5-l12-q95 | TC vol-proxy | TC | C | C | H0 | H0 | 6 | 8 | 8 | C-R4 | 0 | 0 | 1 | notC | -4.44 | -2.97 | False |
| c6-n1-k8 | TC vol-proxy | T0 | C | H0 | H0 | H0 | 0 | 0 | 6 | C-R2only | 0 | 0 | 0 | notC | 1.95 | 1.47 | False |
| c7-w240-q50 | TC vol-proxy | T0 | C | H0 | C | H0 | 0 | 0 | 8 | C-R2only | 0 | 0 | 8 | C-R2only | 0.58 | 0.42 | False |
| c7c-w240-q30 | TC vol-proxy | T0 | C | H0 | H0 | H0 | 0 | 0 | 6 | C-R2only | 0 | 0 | 1 | notC | -1.69 | -1.23 | False |
| c8-w240-q70-s1 | TC vol-proxy | T0 | C | H0 | C | H0 | 0 | 0 | 7 | C-R2only | 0 | 1 | 7 | C-R2only | -0.37 | -0.29 | False |
| c8q-w240-q70-s1 | TC vol-proxy | T0 | C | H0 | H0 | H0 | 0 | 0 | 7 | C-R2only | 0 | 0 | 2 | notC | 0.39 | 0.31 | False |

Cells whose label changes under R1 + R4 (63):
| cell | label | L4 |
|---|---|---|
| c1-w30-q90 | TC | T0 |
| c1-w30-q95 | TC | T0 |
| c1-w60-q90 | TC | T0 |
| c1-w60-q95 | TC | T0 |
| c1-w120-q90 | TC | T0 |
| c1-w120-q95 | TC | T0 |
| c1-w120-q98 | TC | T0 |
| c1-w240-q90 | TC | T0 |
| c1-w240-q95 | TC | T0 |
| c1-w240-q98 | TC vol-proxy | T0 |
| c2-w60-lo70-hi90 | TC (diagnostic band of C1) | T0 |
| c2-w60-lo85-hi95 | TC vol-proxy (diagnostic band of C1) | T0 |
| c2-w120-lo70-hi90 | TC (diagnostic band of C1) | T0 |
| c2-w120-lo85-hi95 | TC (diagnostic band of C1) | T0 |
| c2-w240-lo70-hi90 | TC (diagnostic band of C1) | T0 |
| c2-w240-lo85-hi95 | TC (diagnostic band of C1) | T0 |
| c3-w60-q70 | TC | T0 |
| c3-w60-q85 | TC | T0 |
| c3-w60-q95 | TC | T0 |
| c3-w120-q70 | TC | T0 |
| c3-w120-q85 | TC | T0 |
| c3-w120-q95 | TC | T0 |
| c3-w240-q70 | TC | T0 |
| c3-w240-q85 | TC | T0 |
| c3-w240-q95 | TC | T0 |
| c4-w240-y80-e50 | T0 grid-wide | T1 |
| c4-w240-y90-e50 | T0 grid-wide vol-proxy | T1 |
| c5-l12-q80 | TC | T0 |
| c5-l24-q80 | TC | T0 |
| c5-l24-q90 | TC | T0 |
| c5-l24-q95 | TC | T0 |
| c5-l72-q80 | TC | T0 |
| c5-l72-q90 | TC | T0 |
| c5-l72-q95 | TC | T0 |
| c6-n1-k4 | TC | T0 |
| c6-n1-k8 | TC vol-proxy | T0 |
| c6-n4-k2 | TC | T0 |
| c6-n12-k2 | TC | T0 |
| c6-n12-k4 | TC | T0 |
| c6-n24-k2 | TC | T0 |
| c6-n24-k4 | TC | T0 |
| c7-w60-q30 | TC | T0 |
| c7-w60-q50 | TC | T0 |
| c7-w120-q30 | TC | T0 |
| c7-w120-q50 | TC | T0 |
| c7-w240-q30 | TC | T0 |
| c7-w240-q50 | TC vol-proxy | T0 |
| c7c-w60-q30 | TC | T0 |
| c7c-w60-q50 | TC | T0 |
| c7c-w120-q30 | TC | T0 |
| c7c-w120-q50 | TC | T0 |
| c7c-w240-q30 | TC vol-proxy | T0 |
| c8-w120-q50-s3 | TC | T0 |
| c8-w240-q50-s1 | TC | T0 |
| c8-w240-q50-s3 | TC | T0 |
| c8-w240-q70-s1 | TC vol-proxy | T0 |
| c8-w240-q70-s3 | TC | T0 |
| c8q-w120-q50-s1 | TC | T0 |
| c8q-w120-q50-s3 | TC | T0 |
| c8q-w240-q50-s1 | TC | T0 |
| c8q-w240-q50-s3 | TC | T0 |
| c8q-w240-q70-s1 | TC vol-proxy | T0 |
| c8q-w240-q70-s3 | TC | T0 |

