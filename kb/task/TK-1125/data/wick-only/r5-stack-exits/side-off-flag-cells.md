# R5 side-off FLAG cells: a cell with a stack stop, the later same-side fills of that window dropped (a flag model: the dropped fills are gone and nothing re-armed; the walker's runs do NOT switch the ladder off after a stop)

| cell | fam | dropped_fills | trades | exUAI_pct_of_base | largest_dd_pct | largest_dd_coin | n_dd_over_20 | UAI_pct | worst_coin_pct | vs_gated_out_above_30 | vs_gated_out_below_30 | vs_gated_different |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| stk-stopcap0.5-blk | STOP-cap | 140 | 1321 | 47 | 5.1 | PTBUSDT | 0 | -1.0 | -5.1 | 0 | 4 | worse |
| stk-stopcap1-blk | STOP-cap | 60 | 1401 | 36 | 7.7 | PTBUSDT | 0 | 1.1 | -7.7 | 0 | 4 | worse |
| stk-stopcap2-blk | STOP-cap | 25 | 1436 | 83 | 9.6 | IRYSUSDT | 0 | -1.4 | -5.8 | 0 | 1 | not different |
| stk-stopcap3-blk | STOP-cap | 15 | 1446 | 72 | 11.9 | IRYSUSDT | 0 | -0.2 | -6.2 | 0 | 1 | not different |
| stk-stopcap5-blk | STOP-cap | 2 | 1459 | 72 | 21.5 | IRYSUSDT | 1 | -0.3 | -9.7 | 1 | 1 | not different |
| stk-stopcap8-blk | STOP-cap | 2 | 1459 | 89 | 17.6 | AGTUSDT | 0 | -5.0 | -9.5 | 0 | 1 | not different |
| stk-stoppx1-blk | STOP-px | 238 | 1223 | 18 | 7.8 | ZEREBROUSDT | 0 | -0.9 | -7.6 | 1 | 5 | worse |
| stk-stoppx2-blk | STOP-px | 142 | 1319 | 39 | 12.0 | ZEREBROUSDT | 0 | -0.8 | -7.9 | 1 | 4 | worse |
| stk-stoppx4-blk | STOP-px | 57 | 1404 | 76 | 11.9 | ZEREBROUSDT | 0 | -0.8 | -9.2 | 1 | 1 | not different |
| stk-stoppx8-blk | STOP-px | 20 | 1441 | 71 | 15.5 | AGTUSDT | 0 | 0.2 | -9.5 | 0 | 2 | not different |
| stk-stopnat2-blk | STOP-nat | 127 | 1334 | 64 | 14.2 | ZEREBROUSDT | 0 | -1.4 | -12.6 | 1 | 1 | not different |
| stk-stopnat4-blk | STOP-nat | 55 | 1406 | 66 | 13.7 | IRYSUSDT | 0 | 3.4 | -4.3 | 2 | 1 | not different |
| stk-stopnat8-blk | STOP-nat | 20 | 1441 | 84 | 22.2 | IRYSUSDT | 1 | 1.9 | -10.4 | 0 | 1 | not different |
| stk-rr-px1-1-blk | RR-px | 165 | 1296 | 53 | 3.4 | ZEREBROUSDT | 0 | 0.3 | -2.8 | 1 | 4 | worse |
| stk-rr-px1-2-blk | RR-px | 217 | 1244 | 32 | 7.6 | ZEREBROUSDT | 0 | -0.4 | -7.4 | 1 | 6 | worse |
| stk-rr-px2-1-blk | RR-px | 119 | 1342 | 56 | 12.0 | ZEREBROUSDT | 0 | 0.0 | -7.8 | 1 | 3 | not different |
| stk-rr-px2-2-blk | RR-px | 141 | 1320 | 43 | 12.0 | ZEREBROUSDT | 0 | -0.8 | -7.9 | 1 | 4 | worse |
| stk-rr-px4-1-blk | RR-px | 57 | 1404 | 76 | 11.9 | ZEREBROUSDT | 0 | -0.8 | -9.2 | 1 | 2 | not different |
| stk-rr-px4-2-blk | RR-px | 57 | 1404 | 81 | 11.9 | ZEREBROUSDT | 0 | -0.8 | -9.2 | 1 | 1 | not different |
| stk-rr-nat2-1-blk | RR-nat | 103 | 1358 | 77 | 14.2 | ZEREBROUSDT | 0 | -0.5 | -12.8 | 1 | 2 | not different |
| stk-rr-nat2-2-blk | RR-nat | 128 | 1333 | 63 | 14.2 | ZEREBROUSDT | 0 | -1.1 | -12.6 | 1 | 1 | not different |
| stk-rr-nat4-1-blk | RR-nat | 55 | 1406 | 68 | 13.7 | IRYSUSDT | 0 | 3.2 | -4.2 | 2 | 1 | not different |
| stk-rr-nat4-2-blk | RR-nat | 55 | 1406 | 66 | 13.7 | IRYSUSDT | 0 | 3.4 | -4.3 | 2 | 1 | not different |
| stk-frozen-stopcap2-blk | CTR-frozen | 64 | 1397 | 40 | 14.8 | QUSDT | 0 | 1.1 | -8.9 | 2 | 6 | worse |
| stk-frozen-stopcap5-blk | CTR-frozen | 18 | 1443 | 83 | 21.1 | PTBUSDT | 2 | 0.4 | -13.3 | 3 | 4 | not different |
| tog-stopcap2+takepx0.5-blk | TOG-stop+take | 3 | 1458 | 52 | 10.7 | PTBUSDT | 0 | 0.2 | -10.3 | 0 | 5 | worse |
| tog-stopcap2+takepx1-blk | TOG-stop+take | 14 | 1447 | 71 | 9.9 | PTBUSDT | 0 | 0.9 | -9.1 | 0 | 4 | worse |
| tog-stopcap2+takepx2-blk | TOG-stop+take | 23 | 1438 | 87 | 9.0 | PTBUSDT | 0 | -2.3 | -7.4 | 0 | 2 | not different |
| tog-stopcap5+takepx2-blk | TOG-stop+take | 2 | 1459 | 90 | 11.0 | IRYSUSDT | 0 | -1.2 | -7.5 | 0 | 2 | not different |
| tog-stopcap2+ts1-0.5-blk | TOG-stop+trail | 7 | 1454 | 15 | 9.7 | PTBUSDT | 0 | -0.0 | -6.4 | 0 | 5 | worse |
| tog-stopcap2+takepx1+ts1-0.5-blk | TOG-stop+take+trail | 7 | 1454 | 45 | 9.6 | PTBUSDT | 0 | 0.9 | -8.9 | 0 | 5 | worse |
| tog-cut3+stopcap5-blk | TOG-other | 2 | 1459 | 58 | 22.4 | IRYSUSDT | 1 | -3.2 | -17.5 | 0 | 3 | worse |
| ref-stop2d-blk | REF | 34 | 1427 | 82 | 12.6 | IRYSUSDT | 0 | 0.3 | -7.9 | 1 | 1 | not different |
| ref-stop4d-blk | REF | 4 | 1457 | 79 | 19.5 | AGTUSDT | 0 | -0.7 | -13.1 | 0 | 1 | not different |
| ref-nstop4N-blk | REF | 64 | 1397 | 72 | 13.6 | IRYSUSDT | 0 | 1.5 | -4.2 | 2 | 2 | not different |
| ref-nstop8N-blk | REF | 20 | 1441 | 83 | 22.1 | IRYSUSDT | 1 | 2.2 | -10.3 | 0 | 2 | not different |
| ref-rr_s2d_k2-blk | REF | 34 | 1427 | 82 | 12.6 | IRYSUSDT | 0 | 0.3 | -7.9 | 1 | 1 | not different |
| ref-nrr_a2N_k1-blk | REF | 119 | 1342 | 59 | 12.7 | ZEREBROUSDT | 0 | -0.7 | -9.7 | 1 | 2 | not different |
