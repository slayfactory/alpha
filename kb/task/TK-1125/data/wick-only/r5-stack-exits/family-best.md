# R5 best cell of each family by the rule (a family with no cell at >= 90 % shows its lowest drawdown, passes = False)

| fam | cells | passing_90 | best | passes | largest_dd_pct | largest_dd_coin | exUAI_pct_of_base | vs_gated_different |
|---|---|---|---|---|---|---|---|---|
| RR-px | 6 | 0 | stk-rr-px1-1 | False | 5.9 | PTBUSDT | 60 | worse |
| TT-i | 4 | 0 | stk-tti0.25 | False | 6.4 | PTBUSDT | 31 | worse |
| STOP-cap | 6 | 0 | stk-stopcap0.5 | False | 7.6 | PTBUSDT | 52 | worse |
| TOG-stop+trail | 4 | 0 | tog-stopcap2+tti1 | False | 8.2 | PTBUSDT | 56 | worse |
| TOG-stop+take | 6 | 0 | tog-stopcap2+takepx2 | False | 9.0 | PTBUSDT | 89 | not different |
| TOG-stop+take+trail | 3 | 0 | tog-stopcap5+takepx2+tti1 | False | 9.1 | PTBUSDT | 56 | worse |
| STOP-px | 4 | 0 | stk-stoppx1 | False | 9.8 | ZEREBROUSDT | 29 | worse |
| BE | 4 | 0 | stk-be0.25 | False | 10.4 | PTBUSDT | 1 | worse |
| TS | 9 | 0 | stk-ts1-1 | False | 11.4 | PTBUSDT | 15 | worse |
| TOG-all | 1 | 0 | tog-all | False | 11.8 | PTBUSDT | 20 | worse |
| TOG-other | 4 | 0 | tog-be0.5+takepx1 | False | 11.9 | PTBUSDT | 38 | worse |
| TOG-take+trail | 3 | 0 | tog-takepx1+ts1-0.5 | False | 12.0 | PTBUSDT | 45 | worse |
| REF | 22 | 6 | ref-ctrpart50 | True | 13.8 | AGTUSDT | 126 | not different |
| STOP-nat | 3 | 0 | stk-stopnat2 | False | 14.7 | ZEREBROUSDT | 71 | not different |
| RR-nat | 4 | 0 | stk-rr-nat2-1 | False | 14.9 | ZEREBROUSDT | 82 | not different |
| CUT | 4 | 2 | stk-cut4 | True | 16.3 | IRYSUSDT | 98 | not different |
| TAKE-nat | 3 | 1 | stk-takenat2 | True | 17.3 | PTBUSDT | 108 | not different |
| AVG | 6 | 2 | stk-avg4-off0.028 | True | 17.6 | PTBUSDT | 95 | not different |
| TAKE-px | 5 | 2 | stk-takepx4 | True | 17.6 | PTBUSDT | 107 | not different |
| CTR-mem | 3 | 2 | stk-mem20 | True | 17.6 | PTBUSDT | 105 | not different |
| CTR-frozen | 3 | 2 | stk-frozen-stopcap5 | True | 21.1 | PTBUSDT | 95 | not different |
| CTR-far | 3 | 2 | stk-far1.5 | True | 30.9 | ZEREBROUSDT | 117 | not different |
