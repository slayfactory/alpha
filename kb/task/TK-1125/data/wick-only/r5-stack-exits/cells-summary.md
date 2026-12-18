# R5 — every cell on one capital per coin (the E1 base capital); % of the coin's capital; the ex-UAI shares are pooled $ used as the cost column of the trade-off only

| cell | fam | ours | trades | coins | max_stack | exUAI_pct_of_base | exUAI_pct_of_gated | ex6_pct_of_base | largest_dd_pct | largest_dd_coin | largest_dd_exUAI_pct | n_dd_over_20 | worst_coin_pct | UAI_pct | dd_lower_than_gated_coins | dd_higher_than_gated_coins | vs_gated_out_above | vs_gated_out_below | vs_gated_out_above_30 | vs_gated_out_below_30 | vs_gated_different | vs_e1_different | n_stack_exit_fills | n_end_of_tape | post_stop_fills | one_price_refusals | carry_overlap_fills |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| ctrl-live | CTRL | False | 1461 | 48 | 8 | 105 | 99 | 80 | 17.6 | PTBUSDT | 17.6 | 0 | -10.6 | -4.2 | 0 | 0 | 0 | 0 | 0 | 0 | not different | not different | 0 | 0 | 0 | 0 | 0 |
| stk-stopcap0.5 | STOP-cap | False | 1461 | 48 | 7 | 52 | 49 | 12 | 7.6 | PTBUSDT | 7.6 | 0 | -6.4 | 0.5 | 15 | 10 | 1 | 14 | 0 | 5 | worse | not different | 711 | 0 | 140 | 0 | 0 |
| stk-stopcap1 | STOP-cap | False | 1461 | 48 | 7 | 42 | 39 | -7 | 8.6 | PTBUSDT | 8.6 | 0 | -6.8 | 1.1 | 14 | 19 | 1 | 14 | 0 | 3 | worse | not different | 474 | 0 | 60 | 0 | 0 |
| stk-stopcap2 | STOP-cap | False | 1461 | 48 | 7 | 87 | 82 | 56 | 11.5 | IRYSUSDT | 11.5 | 0 | -7.6 | -1.4 | 10 | 14 | 2 | 8 | 1 | 1 | not different | not different | 231 | 0 | 25 | 0 | 0 |
| stk-stopcap3 | STOP-cap | False | 1461 | 48 | 8 | 73 | 69 | 62 | 14.9 | IRYSUSDT | 14.9 | 0 | -8.5 | -0.2 | 7 | 12 | 1 | 6 | 0 | 1 | not different | not different | 169 | 0 | 15 | 0 | 0 |
| stk-stopcap5 | STOP-cap | False | 1461 | 48 | 8 | 71 | 67 | 80 | 21.5 | IRYSUSDT | 21.5 | 1 | -10.2 | -0.3 | 3 | 9 | 2 | 2 | 1 | 1 | not different | not different | 84 | 0 | 2 | 0 | 0 |
| stk-stopcap8 | STOP-cap | False | 1461 | 48 | 8 | 89 | 83 | 92 | 17.6 | AGTUSDT | 17.6 | 0 | -12.0 | -5.0 | 2 | 4 | 0 | 1 | 0 | 1 | not different | not different | 34 | 0 | 2 | 0 | 0 |
| stk-stoppx1 | STOP-px | True | 1461 | 48 | 7 | 29 | 27 | 1 | 9.8 | ZEREBROUSDT | 9.8 | 0 | -7.2 | 0.4 | 19 | 14 | 1 | 12 | 0 | 4 | worse | not different | 933 | 0 | 238 | 0 | 0 |
| stk-stoppx2 | STOP-px | True | 1461 | 48 | 7 | 40 | 38 | 26 | 13.0 | ZEREBROUSDT | 13.0 | 0 | -9.6 | 0.7 | 11 | 18 | 2 | 11 | 1 | 4 | worse | not different | 592 | 0 | 142 | 0 | 0 |
| stk-stoppx4 | STOP-px | True | 1461 | 48 | 8 | 84 | 79 | 92 | 14.4 | ZEREBROUSDT | 14.4 | 0 | -10.9 | -0.8 | 11 | 8 | 2 | 4 | 1 | 1 | not different | not different | 266 | 0 | 57 | 0 | 0 |
| stk-stoppx8 | STOP-px | True | 1461 | 48 | 8 | 73 | 69 | 89 | 15.4 | ZEREBROUSDT | 15.4 | 0 | -12.0 | 0.2 | 6 | 10 | 0 | 2 | 0 | 2 | not different | not different | 112 | 0 | 20 | 0 | 0 |
| stk-stopnat2 | STOP-nat | True | 1461 | 48 | 8 | 71 | 67 | 43 | 14.7 | ZEREBROUSDT | 14.7 | 0 | -14.3 | 0.1 | 16 | 14 | 2 | 10 | 1 | 1 | not different | not different | 518 | 0 | 127 | 0 | 0 |
| stk-stopnat4 | STOP-nat | True | 1461 | 48 | 8 | 66 | 62 | 64 | 15.6 | IRYSUSDT | 15.6 | 0 | -6.7 | 3.4 | 10 | 14 | 3 | 7 | 2 | 1 | not different | not different | 255 | 0 | 55 | 0 | 0 |
| stk-stopnat8 | STOP-nat | True | 1461 | 48 | 8 | 82 | 76 | 64 | 20.9 | IRYSUSDT | 20.9 | 1 | -10.3 | 1.9 | 4 | 10 | 0 | 2 | 0 | 1 | not different | not different | 92 | 0 | 20 | 0 | 0 |
| stk-takepx0.25 | TAKE-px | True | 1461 | 48 | 6 | 21 | 20 | 1 | 19.3 | PTBUSDT | 19.3 | 0 | -18.6 | 0.8 | 23 | 1 | 4 | 13 | 0 | 6 | worse | worse | 912 | 0 | 0 | 0 | 0 |
| stk-takepx0.5 | TAKE-px | True | 1461 | 48 | 8 | 50 | 47 | 32 | 19.7 | PTBUSDT | 19.7 | 0 | -17.5 | 1.3 | 22 | 1 | 5 | 11 | 0 | 5 | worse | not different | 1073 | 0 | 0 | 0 | 0 |
| stk-takepx1 | TAKE-px | True | 1461 | 48 | 8 | 72 | 68 | 39 | 18.8 | PTBUSDT | 18.8 | 0 | -16.2 | 2.2 | 14 | 2 | 3 | 10 | 0 | 4 | worse | not different | 1003 | 0 | 0 | 0 | 0 |
| stk-takepx2 | TAKE-px | True | 1461 | 48 | 8 | 112 | 105 | 73 | 17.9 | PTBUSDT | 17.9 | 0 | -14.0 | -5.1 | 6 | 1 | 1 | 2 | 0 | 2 | not different | better | 410 | 0 | 0 | 0 | 0 |
| stk-takepx4 | TAKE-px | True | 1461 | 48 | 8 | 107 | 101 | 73 | 17.6 | PTBUSDT | 17.6 | 0 | -11.7 | -4.8 | 2 | 0 | 0 | 0 | 0 | 0 | not different | not different | 50 | 0 | 0 | 0 | 0 |
| stk-takenat0.5 | TAKE-nat | True | 1461 | 48 | 8 | 59 | 56 | 6 | 19.2 | PTBUSDT | 19.2 | 0 | -17.1 | 1.4 | 20 | 2 | 4 | 10 | 0 | 5 | worse | not different | 1054 | 0 | 0 | 0 | 0 |
| stk-takenat1 | TAKE-nat | True | 1461 | 48 | 8 | 87 | 81 | 50 | 17.6 | PTBUSDT | 17.6 | 0 | -14.7 | 2.1 | 15 | 0 | 3 | 8 | 0 | 1 | not different | not different | 833 | 0 | 0 | 0 | 0 |
| stk-takenat2 | TAKE-nat | True | 1461 | 48 | 8 | 108 | 101 | 80 | 17.3 | PTBUSDT | 17.3 | 0 | -13.4 | 3.6 | 7 | 0 | 2 | 1 | 0 | 0 | not different | not different | 377 | 0 | 0 | 0 | 0 |
| stk-rr-px1-1 | RR-px | True | 1461 | 48 | 6 | 60 | 56 | 43 | 5.9 | PTBUSDT | 5.9 | 0 | -5.9 | 0.6 | 23 | 11 | 3 | 11 | 0 | 4 | worse | not different | 1339 | 0 | 165 | 0 | 0 |
| stk-rr-px1-2 | RR-px | True | 1461 | 48 | 7 | 46 | 43 | 17 | 9.7 | ZEREBROUSDT | 9.7 | 0 | -6.8 | 0.1 | 21 | 13 | 2 | 13 | 0 | 5 | worse | not different | 1106 | 0 | 217 | 0 | 0 |
| stk-rr-px2-1 | RR-px | True | 1461 | 48 | 7 | 58 | 54 | 46 | 12.9 | ZEREBROUSDT | 12.9 | 0 | -9.5 | 0.6 | 14 | 15 | 2 | 9 | 0 | 2 | not different | not different | 867 | 0 | 119 | 0 | 0 |
| stk-rr-px2-2 | RR-px | True | 1461 | 48 | 7 | 42 | 39 | 34 | 13.0 | ZEREBROUSDT | 13.0 | 0 | -9.6 | 0.2 | 11 | 18 | 1 | 10 | 0 | 3 | worse | not different | 626 | 0 | 141 | 0 | 0 |
| stk-rr-px4-1 | RR-px | True | 1461 | 48 | 8 | 81 | 76 | 91 | 14.4 | ZEREBROUSDT | 14.4 | 0 | -10.9 | -0.8 | 11 | 9 | 2 | 3 | 1 | 0 | not different | not different | 310 | 0 | 57 | 0 | 0 |
| stk-rr-px4-2 | RR-px | True | 1461 | 48 | 8 | 89 | 84 | 101 | 14.4 | ZEREBROUSDT | 14.4 | 0 | -10.9 | -0.8 | 11 | 8 | 3 | 4 | 1 | 1 | not different | not different | 270 | 0 | 57 | 0 | 0 |
| stk-rr-nat2-1 | RR-nat | True | 1461 | 48 | 8 | 82 | 77 | 71 | 14.9 | ZEREBROUSDT | 14.9 | 0 | -14.5 | 0.1 | 19 | 11 | 4 | 10 | 1 | 2 | not different | not different | 751 | 0 | 103 | 0 | 0 |
| stk-rr-nat2-2 | RR-nat | True | 1461 | 48 | 8 | 67 | 63 | 39 | 15.2 | IRYSUSDT | 15.2 | 0 | -14.3 | -0.1 | 17 | 14 | 3 | 10 | 1 | 1 | not different | not different | 558 | 0 | 128 | 0 | 0 |
| stk-rr-nat4-1 | RR-nat | True | 1461 | 48 | 8 | 66 | 62 | 69 | 15.6 | IRYSUSDT | 15.6 | 0 | -6.7 | 3.2 | 11 | 14 | 4 | 7 | 2 | 1 | not different | not different | 315 | 0 | 55 | 0 | 0 |
| stk-rr-nat4-2 | RR-nat | True | 1461 | 48 | 8 | 66 | 62 | 65 | 15.6 | IRYSUSDT | 15.6 | 0 | -6.7 | 3.4 | 10 | 14 | 3 | 7 | 2 | 1 | not different | not different | 258 | 0 | 55 | 0 | 0 |
| stk-avg2-off0 | AVG | True | 1461 | 48 | 6 | 42 | 40 | 19 | 20.0 | PTBUSDT | 20.0 | 0 | -18.3 | 1.8 | 20 | 2 | 1 | 13 | 0 | 7 | worse | worse | 507 | 0 | 0 | 0 | 0 |
| stk-avg2-off0.028 | AVG | True | 1461 | 48 | 6 | 43 | 40 | 17 | 19.9 | PTBUSDT | 19.9 | 0 | -18.3 | 1.9 | 19 | 3 | 1 | 13 | 0 | 7 | worse | worse | 518 | 0 | 0 | 0 | 0 |
| stk-avg3-off0 | AVG | True | 1461 | 48 | 6 | 53 | 50 | 6 | 19.1 | PTBUSDT | 19.1 | 0 | -17.0 | -0.2 | 9 | 4 | 1 | 9 | 0 | 5 | worse | worse | 318 | 0 | 0 | 0 | 0 |
| stk-avg3-off0.028 | AVG | True | 1461 | 48 | 6 | 54 | 51 | 8 | 19.1 | PTBUSDT | 19.1 | 0 | -16.9 | -0.4 | 9 | 4 | 1 | 9 | 0 | 5 | worse | worse | 317 | 0 | 0 | 0 | 0 |
| stk-avg4-off0 | AVG | True | 1461 | 48 | 6 | 95 | 89 | 65 | 17.6 | PTBUSDT | 17.6 | 0 | -14.9 | -4.9 | 4 | 1 | 2 | 3 | 1 | 1 | not different | not different | 162 | 0 | 0 | 0 | 0 |
| stk-avg4-off0.028 | AVG | True | 1461 | 48 | 6 | 95 | 90 | 66 | 17.6 | PTBUSDT | 17.6 | 0 | -14.9 | -5.0 | 4 | 1 | 2 | 3 | 1 | 1 | not different | not different | 160 | 0 | 0 | 0 | 0 |
| stk-cut2 | CUT | False | 1461 | 48 | 8 | 77 | 72 | 41 | 16.7 | PTBUSDT | 16.7 | 0 | -12.4 | -1.5 | 19 | 2 | 1 | 6 | 0 | 1 | not different | not different | 0 | 0 | 0 | 0 | 0 |
| stk-cut3 | CUT | False | 1461 | 48 | 8 | 81 | 76 | 51 | 15.0 | PTBUSDT | 15.0 | 0 | -10.7 | -3.2 | 11 | 1 | 1 | 5 | 0 | 1 | not different | not different | 0 | 0 | 0 | 0 | 0 |
| stk-cut4 | CUT | False | 1461 | 48 | 8 | 98 | 92 | 77 | 16.3 | IRYSUSDT | 16.3 | 0 | -8.8 | -5.0 | 6 | 1 | 1 | 1 | 0 | 1 | not different | not different | 0 | 0 | 0 | 0 | 0 |
| stk-cut6 | CUT | False | 1461 | 48 | 8 | 101 | 95 | 79 | 17.9 | PTBUSDT | 17.9 | 0 | -11.0 | -4.2 | 0 | 0 | 0 | 0 | 0 | 0 | not different | not different | 0 | 0 | 0 | 0 | 0 |
| stk-be0.25 | BE | False | 1461 | 48 | 7 | 1 | 1 | -12 | 10.4 | PTBUSDT | 10.4 | 0 | -10.4 | 1.1 | 23 | 5 | 3 | 16 | 0 | 7 | worse | worse | 1345 | 0 | 0 | 0 | 0 |
| stk-be0.5 | BE | False | 1461 | 48 | 7 | 14 | 13 | 2 | 12.0 | PTBUSDT | 12.0 | 0 | -7.7 | 0.9 | 22 | 4 | 2 | 15 | 0 | 6 | worse | worse | 1256 | 0 | 0 | 0 | 0 |
| stk-be1 | BE | False | 1461 | 48 | 7 | 23 | 22 | -2 | 11.6 | PTBUSDT | 11.6 | 0 | -7.3 | 1.2 | 15 | 9 | 1 | 12 | 0 | 4 | worse | not different | 913 | 0 | 0 | 0 | 0 |
| stk-be2 | BE | False | 1461 | 48 | 8 | 63 | 59 | 23 | 19.1 | PTBUSDT | 19.1 | 0 | -14.9 | 0.8 | 8 | 7 | 0 | 4 | 0 | 2 | not different | not different | 301 | 0 | 0 | 0 | 0 |
| stk-ts0.5-0.25 | TS | False | 1461 | 48 | 7 | 5 | 5 | -5 | 11.7 | PTBUSDT | 11.7 | 0 | -7.5 | -0.0 | 22 | 4 | 4 | 16 | 0 | 7 | worse | worse | 1413 | 0 | 0 | 0 | 0 |
| stk-ts0.5-0.5 | TS | False | 1461 | 48 | 7 | 5 | 5 | -6 | 11.6 | PTBUSDT | 11.6 | 0 | -7.3 | 0.0 | 22 | 4 | 3 | 17 | 0 | 8 | worse | worse | 1398 | 0 | 0 | 0 | 0 |
| stk-ts0.5-1 | TS | False | 1461 | 48 | 7 | 9 | 9 | -3 | 11.6 | PTBUSDT | 11.6 | 0 | -7.4 | -0.3 | 22 | 5 | 3 | 19 | 0 | 9 | worse | worse | 1280 | 0 | 0 | 0 | 0 |
| stk-ts1-0.25 | TS | False | 1461 | 48 | 7 | 15 | 14 | -8 | 11.8 | PTBUSDT | 11.8 | 0 | -7.6 | -0.1 | 15 | 8 | 3 | 14 | 0 | 5 | worse | not different | 1207 | 0 | 0 | 0 | 0 |
| stk-ts1-0.5 | TS | False | 1461 | 48 | 7 | 15 | 14 | -9 | 12.0 | PTBUSDT | 12.0 | 0 | -7.8 | -0.0 | 15 | 8 | 3 | 14 | 0 | 5 | worse | not different | 1148 | 0 | 0 | 0 | 0 |
| stk-ts1-1 | TS | False | 1461 | 48 | 7 | 15 | 14 | -7 | 11.4 | PTBUSDT | 11.4 | 0 | -7.1 | 0.0 | 15 | 8 | 2 | 13 | 0 | 4 | worse | not different | 1020 | 0 | 0 | 0 | 0 |
| stk-ts2-0.25 | TS | False | 1461 | 48 | 8 | 58 | 54 | 23 | 19.7 | PTBUSDT | 19.7 | 0 | -15.4 | 0.2 | 9 | 8 | 1 | 4 | 0 | 2 | not different | not different | 470 | 0 | 0 | 0 | 0 |
| stk-ts2-0.5 | TS | False | 1461 | 48 | 8 | 58 | 55 | 23 | 19.2 | PTBUSDT | 19.2 | 0 | -14.9 | 0.0 | 9 | 8 | 1 | 4 | 0 | 2 | not different | not different | 441 | 0 | 0 | 0 | 0 |
| stk-ts2-1 | TS | False | 1461 | 48 | 8 | 58 | 54 | 22 | 19.2 | PTBUSDT | 19.2 | 0 | -15.0 | -0.3 | 9 | 8 | 1 | 4 | 0 | 2 | not different | not different | 388 | 0 | 0 | 0 | 0 |
| stk-tti0.25 | TT-i | False | 1461 | 48 | 6 | 31 | 29 | 22 | 6.4 | PTBUSDT | 6.4 | 0 | -6.4 | 0.7 | 27 | 1 | 3 | 16 | 0 | 8 | worse | worse | 683 | 0 | 0 | 0 | 0 |
| stk-tti0.5 | TT-i | False | 1461 | 48 | 6 | 38 | 35 | 28 | 8.0 | PTBUSDT | 8.0 | 0 | -8.0 | 0.7 | 27 | 3 | 4 | 17 | 0 | 9 | worse | worse | 987 | 0 | 0 | 0 | 0 |
| stk-tti1 | TT-i | False | 1461 | 48 | 6 | 49 | 46 | 27 | 16.8 | PTBUSDT | 16.8 | 0 | -16.7 | 0.4 | 25 | 5 | 4 | 14 | 0 | 5 | worse | not different | 1285 | 0 | 0 | 0 | 0 |
| stk-tti2 | TT-i | False | 1461 | 48 | 8 | 66 | 61 | 42 | 16.9 | PTBUSDT | 16.9 | 0 | -15.9 | -1.0 | 23 | 6 | 3 | 7 | 0 | 2 | not different | not different | 1085 | 0 | 0 | 0 | 0 |
| stk-mem5 | CTR-mem | False | 1461 | 48 | 8 | 35 | 33 | 30 | 17.5 | PTBUSDT | 17.5 | 0 | -16.4 | 3.7 | 20 | 6 | 3 | 12 | 0 | 6 | worse | worse | 0 | 0 | 0 | 0 | 0 |
| stk-mem20 | CTR-mem | False | 1461 | 48 | 8 | 105 | 99 | 80 | 17.6 | PTBUSDT | 17.6 | 0 | -10.6 | -4.2 | 0 | 0 | 0 | 0 | 0 | 0 | not different | not different | 0 | 0 | 0 | 0 | 0 |
| stk-mem80 | CTR-mem | False | 1461 | 48 | 8 | 133 | 124 | 186 | 19.6 | IRYSUSDT | 19.6 | 0 | -7.5 | -7.0 | 11 | 15 | 12 | 3 | 2 | 2 | not different | better | 0 | 6 | 0 | 0 | 8 |
| stk-frozen | CTR-frozen | False | 1461 | 48 | 8 | 133 | 125 | 183 | 52.0 | ZEREBROUSDT | 52.0 | 7 | -32.9 | -4.6 | 6 | 24 | 11 | 9 | 5 | 2 | better | better | 0 | 406 | 0 | 0 | 29 |
| stk-frozen-stopcap2 | CTR-frozen | False | 1461 | 48 | 7 | 56 | 52 | 60 | 14.2 | PTBUSDT | 14.2 | 0 | -7.4 | 1.1 | 6 | 26 | 7 | 17 | 2 | 6 | worse | not different | 470 | 166 | 64 | 0 | 9 |
| stk-frozen-stopcap5 | CTR-frozen | False | 1461 | 48 | 8 | 95 | 89 | 145 | 21.1 | PTBUSDT | 21.1 | 1 | -13.1 | 0.4 | 6 | 26 | 11 | 8 | 3 | 3 | not different | better | 228 | 267 | 18 | 0 | 13 |
| stk-far1.5 | CTR-far | True | 1461 | 48 | 8 | 117 | 109 | 141 | 30.9 | ZEREBROUSDT | 30.9 | 2 | -18.0 | -3.4 | 6 | 22 | 9 | 9 | 3 | 2 | not different | better | 841 | 631 | 0 | 0 | 38 |
| stk-far2 | CTR-far | True | 1461 | 48 | 8 | 94 | 88 | 99 | 47.2 | IRYSUSDT | 47.2 | 3 | -32.4 | -2.6 | 6 | 22 | 8 | 9 | 3 | 2 | not different | better | 655 | 817 | 0 | 0 | 51 |
| stk-far3 | CTR-far | True | 1461 | 48 | 8 | 75 | 70 | 96 | 47.2 | IRYSUSDT | 47.2 | 4 | -34.7 | -1.8 | 7 | 22 | 9 | 11 | 4 | 4 | not different | better | 422 | 1050 | 0 | 0 | 62 |
| tog-stopcap2+takepx0.5 | TOG-stop+take | False | 1461 | 48 | 7 | 52 | 49 | 45 | 10.7 | PTBUSDT | 10.7 | 0 | -10.2 | 0.2 | 24 | 3 | 4 | 12 | 0 | 5 | worse | not different | 1119 | 0 | 3 | 0 | 0 |
| tog-stopcap2+takepx1 | TOG-stop+take | False | 1461 | 48 | 7 | 73 | 68 | 56 | 9.9 | PTBUSDT | 9.9 | 0 | -8.9 | 0.9 | 16 | 8 | 3 | 11 | 0 | 4 | worse | not different | 1106 | 0 | 14 | 0 | 0 |
| tog-stopcap2+takepx2 | TOG-stop+take | False | 1461 | 48 | 7 | 89 | 84 | 63 | 9.0 | PTBUSDT | 9.0 | 0 | -7.5 | -2.3 | 13 | 14 | 2 | 8 | 0 | 1 | not different | not different | 596 | 0 | 23 | 0 | 0 |
| tog-stopcap5+takepx0.5 | TOG-stop+take | False | 1461 | 48 | 8 | 45 | 43 | 45 | 11.3 | PTBUSDT | 11.3 | 0 | -9.1 | 1.3 | 21 | 1 | 5 | 11 | 0 | 5 | worse | not different | 1084 | 0 | 0 | 0 | 0 |
| tog-stopcap5+takepx1 | TOG-stop+take | False | 1461 | 48 | 8 | 60 | 56 | 64 | 10.4 | PTBUSDT | 10.4 | 0 | -7.8 | 2.2 | 12 | 5 | 3 | 12 | 0 | 5 | worse | not different | 1049 | 0 | 0 | 0 | 0 |
| tog-stopcap5+takepx2 | TOG-stop+take | False | 1461 | 48 | 8 | 90 | 84 | 91 | 13.4 | ZEREBROUSDT | 13.4 | 0 | -10.0 | -1.2 | 7 | 7 | 2 | 3 | 0 | 2 | not different | not different | 485 | 0 | 2 | 0 | 0 |
| tog-stopcap2+ts1-0.5 | TOG-stop+trail | False | 1461 | 48 | 7 | 15 | 14 | -11 | 9.7 | PTBUSDT | 9.7 | 0 | -5.2 | -0.0 | 16 | 12 | 3 | 16 | 0 | 5 | worse | not different | 1190 | 0 | 7 | 0 | 0 |
| tog-stopcap2+tti1 | TOG-stop+trail | False | 1461 | 48 | 6 | 56 | 52 | 42 | 8.2 | PTBUSDT | 8.2 | 0 | -8.1 | 0.4 | 25 | 5 | 3 | 14 | 0 | 5 | worse | not different | 1290 | 0 | 0 | 0 | 0 |
| tog-stopcap5+ts1-0.5 | TOG-stop+trail | False | 1461 | 48 | 7 | 15 | 14 | -9 | 12.0 | PTBUSDT | 12.0 | 0 | -7.8 | -0.0 | 15 | 8 | 3 | 14 | 0 | 5 | worse | not different | 1155 | 0 | 0 | 0 | 0 |
| tog-stopcap5+tti1 | TOG-stop+trail | False | 1461 | 48 | 6 | 56 | 52 | 43 | 9.1 | PTBUSDT | 9.1 | 0 | -9.0 | 0.4 | 25 | 5 | 4 | 14 | 0 | 5 | worse | not different | 1290 | 0 | 0 | 0 | 0 |
| tog-takepx1+ts1-0.5 | TOG-take+trail | False | 1461 | 48 | 6 | 45 | 42 | 13 | 12.0 | PTBUSDT | 12.0 | 0 | -11.2 | 0.9 | 15 | 6 | 3 | 13 | 0 | 5 | worse | not different | 1155 | 0 | 0 | 0 | 0 |
| tog-takepx2+ts1-0.5 | TOG-take+trail | False | 1461 | 48 | 7 | 25 | 24 | -9 | 12.0 | PTBUSDT | 12.0 | 0 | -10.5 | 0.3 | 15 | 8 | 3 | 14 | 0 | 5 | worse | not different | 1155 | 0 | 0 | 0 | 0 |
| tog-takepx1+tti1 | TOG-take+trail | False | 1461 | 48 | 6 | 49 | 46 | 28 | 16.8 | PTBUSDT | 16.8 | 0 | -16.7 | 0.3 | 25 | 4 | 4 | 13 | 0 | 5 | worse | not different | 1283 | 0 | 0 | 0 | 0 |
| tog-stopcap2+takepx1+ts1-0.5 | TOG-stop+take+trail | False | 1461 | 48 | 6 | 45 | 42 | 12 | 9.6 | PTBUSDT | 9.6 | 0 | -8.7 | 0.9 | 16 | 10 | 3 | 14 | 0 | 5 | worse | not different | 1191 | 0 | 7 | 0 | 0 |
| tog-stopcap5+takepx1+ts1-0.5 | TOG-stop+take+trail | False | 1461 | 48 | 6 | 45 | 42 | 14 | 12.0 | PTBUSDT | 12.0 | 0 | -11.2 | 0.9 | 15 | 6 | 3 | 13 | 0 | 5 | worse | not different | 1162 | 0 | 0 | 0 | 0 |
| tog-stopcap5+takepx2+tti1 | TOG-stop+take+trail | False | 1461 | 48 | 6 | 56 | 52 | 43 | 9.1 | PTBUSDT | 9.1 | 0 | -9.0 | 0.4 | 25 | 5 | 4 | 14 | 0 | 5 | worse | not different | 1290 | 0 | 0 | 0 | 0 |
| tog-be0.5+takepx1 | TOG-other | False | 1461 | 48 | 6 | 38 | 35 | 20 | 11.9 | PTBUSDT | 11.9 | 0 | -11.1 | 0.7 | 26 | 2 | 4 | 13 | 0 | 5 | worse | not different | 1332 | 0 | 0 | 0 | 0 |
| tog-be0.5+stopcap5 | TOG-other | False | 1461 | 48 | 7 | 14 | 13 | 2 | 12.0 | PTBUSDT | 12.0 | 0 | -7.7 | 0.9 | 22 | 4 | 2 | 15 | 0 | 6 | worse | worse | 1257 | 0 | 0 | 0 | 0 |
| tog-cut3+stopcap5 | TOG-other | False | 1461 | 48 | 8 | 57 | 54 | 35 | 22.4 | IRYSUSDT | 22.4 | 1 | -17.5 | -3.2 | 8 | 3 | 1 | 8 | 0 | 3 | worse | not different | 35 | 0 | 2 | 0 | 0 |
| tog-cut3+be0.5 | TOG-other | False | 1461 | 48 | 7 | 13 | 12 | 1 | 11.9 | PTBUSDT | 11.9 | 0 | -10.3 | 0.9 | 23 | 1 | 2 | 15 | 0 | 6 | worse | worse | 1256 | 0 | 0 | 0 | 0 |
| tog-all | TOG-all | False | 1461 | 48 | 6 | 20 | 19 | 4 | 11.8 | PTBUSDT | 11.8 | 0 | -11.4 | 0.2 | 23 | 1 | 4 | 15 | 0 | 6 | worse | worse | 1383 | 0 | 0 | 0 | 0 |
| ref-stop2d | REF | False | 1461 | 48 | 8 | 82 | 77 | 88 | 13.7 | ZEREBROUSDT | 13.7 | 0 | -10.3 | 0.3 | 6 | 5 | 1 | 2 | 0 | 1 | not different | not different | 139 | 0 | 34 | 0 | 0 |
| ref-stop4d | REF | False | 1461 | 48 | 8 | 83 | 78 | 79 | 19.5 | AGTUSDT | 19.5 | 0 | -10.8 | -0.7 | 2 | 4 | 0 | 1 | 0 | 1 | not different | not different | 40 | 0 | 4 | 0 | 0 |
| ref-cut2d | REF | False | 1461 | 48 | 8 | 94 | 88 | 84 | 15.5 | PTBUSDT | 15.5 | 0 | -9.0 | -2.0 | 6 | 4 | 0 | 0 | 0 | 0 | not different | not different | 0 | 0 | 0 | 0 | 0 |
| ref-take0.5d | REF | False | 1461 | 48 | 8 | 88 | 83 | 85 | 17.6 | PTBUSDT | 17.6 | 0 | -12.1 | -2.2 | 5 | 0 | 2 | 5 | 0 | 2 | not different | not different | 714 | 0 | 0 | 0 | 0 |
| ref-take2V | REF | False | 1461 | 48 | 7 | 106 | 100 | 74 | 17.5 | PTBUSDT | 17.5 | 0 | -14.6 | -0.5 | 5 | 0 | 2 | 1 | 0 | 0 | not different | not different | 394 | 0 | 0 | 0 | 0 |
| ref-tstop_a0_b0.25 | REF | False | 1461 | 48 | 7 | -3 | -2 | -2 | 5.8 | PTBUSDT | 5.8 | 0 | -2.5 | -0.5 | 25 | 6 | 4 | 17 | 1 | 9 | worse | worse | 1437 | 0 | 0 | 0 | 0 |
| ref-tstop_a0.25_b0.5 | REF | False | 1461 | 48 | 7 | 35 | 33 | 17 | 17.8 | PTBUSDT | 17.8 | 0 | -11.4 | -0.3 | 20 | 6 | 2 | 12 | 0 | 4 | worse | not different | 890 | 0 | 0 | 0 | 0 |
| ref-ttakeI4V | REF | False | 1461 | 48 | 7 | 102 | 96 | 67 | 16.6 | PTBUSDT | 16.6 | 0 | -13.2 | 1.2 | 9 | 2 | 2 | 1 | 0 | 0 | not different | not different | 357 | 0 | 0 | 0 | 0 |
| ref-ttakeI2V | REF | False | 1461 | 48 | 6 | 70 | 65 | 55 | 15.4 | PTBUSDT | 15.4 | 0 | -13.5 | -1.0 | 17 | 5 | 3 | 7 | 0 | 2 | not different | not different | 1016 | 0 | 0 | 0 | 0 |
| ref-ttakeII_f0.5_k2V | REF | False | 1461 | 48 | 8 | 65 | 61 | 36 | 24.1 | IRYSUSDT | 24.1 | 1 | -17.5 | 2.2 | 6 | 6 | 2 | 5 | 0 | 2 | not different | not different | 0 | 0 | 0 | 0 | 0 |
| ref-be0.25d | REF | False | 1461 | 48 | 7 | 36 | 34 | 17 | 17.6 | PTBUSDT | 17.6 | 0 | -11.2 | -0.4 | 20 | 4 | 1 | 12 | 0 | 4 | worse | not different | 976 | 0 | 0 | 0 | 0 |
| ref-tstop+ttakeI+ttakeII | REF | False | 1461 | 48 | 6 | 20 | 19 | -1 | 15.5 | PTBUSDT | 15.5 | 0 | -14.3 | -1.6 | 22 | 6 | 3 | 15 | 0 | 6 | worse | not different | 1250 | 0 | 0 | 0 | 0 |
| ref-takepct0.5 | REF | False | 1461 | 48 | 6 | 47 | 44 | 26 | 19.6 | PTBUSDT | 19.6 | 0 | -19.2 | 1.6 | 21 | 1 | 4 | 12 | 0 | 6 | worse | worse | 1064 | 0 | 0 | 0 | 0 |
| ref-takepct1 | REF | False | 1461 | 48 | 7 | 73 | 69 | 38 | 18.5 | PTBUSDT | 18.5 | 0 | -17.4 | -0.4 | 15 | 2 | 3 | 10 | 0 | 4 | worse | not different | 988 | 0 | 0 | 0 | 0 |
| ref-nstop4N | REF | False | 1461 | 48 | 8 | 72 | 68 | 68 | 15.5 | IRYSUSDT | 15.5 | 0 | -6.7 | 2.3 | 11 | 13 | 3 | 8 | 2 | 2 | not different | not different | 261 | 0 | 64 | 0 | 0 |
| ref-nstop8N | REF | False | 1461 | 48 | 8 | 81 | 76 | 59 | 20.8 | IRYSUSDT | 20.8 | 1 | -10.3 | 2.2 | 4 | 7 | 0 | 3 | 0 | 2 | not different | not different | 96 | 0 | 20 | 0 | 0 |
| ref-ntake1N | REF | False | 1461 | 48 | 8 | 80 | 75 | 36 | 17.7 | PTBUSDT | 17.7 | 0 | -16.2 | -0.4 | 16 | 0 | 3 | 9 | 0 | 3 | worse | not different | 807 | 0 | 0 | 0 | 0 |
| ref-ntake2N | REF | False | 1461 | 48 | 8 | 101 | 95 | 74 | 17.3 | PTBUSDT | 17.3 | 0 | -14.9 | 0.9 | 6 | 0 | 3 | 3 | 0 | 0 | not different | not different | 382 | 0 | 0 | 0 | 0 |
| ref-rr_s2d_k2 | REF | False | 1461 | 48 | 8 | 82 | 77 | 88 | 13.7 | ZEREBROUSDT | 13.7 | 0 | -10.3 | 0.3 | 6 | 5 | 1 | 2 | 0 | 1 | not different | not different | 139 | 0 | 34 | 0 | 0 |
| ref-nrr_a2N_k1 | REF | False | 1461 | 48 | 8 | 68 | 64 | 57 | 14.0 | ZEREBROUSDT | 14.0 | 0 | -12.1 | -0.2 | 19 | 15 | 4 | 9 | 1 | 1 | not different | not different | 760 | 0 | 119 | 0 | 0 |
| ref-ctrfrz30s | REF | False | 1461 | 48 | 8 | 146 | 137 | 191 | 52.2 | ZEREBROUSDT | 52.2 | 7 | -34.0 | -3.8 | 6 | 25 | 16 | 10 | 8 | 2 | better | better | 0 | 474 | 0 | 0 | 34 |
| ref-ctrpart50 | REF | False | 1461 | 48 | 8 | 126 | 118 | 138 | 13.8 | AGTUSDT | 13.8 | 0 | -3.6 | 1.0 | 19 | 6 | 6 | 9 | 1 | 3 | not different | not different | 0 | 26 | 0 | 0 | 3 |
