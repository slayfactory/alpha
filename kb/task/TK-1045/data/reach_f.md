# TK-1045 v2 pre-run count: far-part reach under the real F-structure (return exit at level + d, own stop S, 24 h cap)

Descriptive count on stored rows (seen data, no lever P&L). 615 base trades; complete 24 h windows with a joined level price: 614; setups without a level row: 0. Entry above the level (short entered on the approach): 606 of 614; the level was touched inside 24 h: 608.

Replication of the engine's base return exit (kind rt, 0 takes, no lot 2; replicated first print >= level x 1,002 after the touch vs the engine exit_ms, |diff| <= 1 s): 90 of 98. Mismatches (w, sym, sig, ms diff): [('y09', 'BASUSDT', '1756706479381', -1115), ('y12', 'FUSDT', '1766362840330', -3154), ('y09', 'NMRUSDT', '1758682832879', -1138), ('y11', 'PIEVERSEUSDT', '1764491467380', -2945), ('y10', 'TWTUSDT', '1759939275796', -1132), ('y10', 'YBUSDT', '1761319028781', -1979), ('m06', 'ALLOUSDT', '1781447662295', -1686), ('wb', '我踏马来了USDT', '1787932882807', 23052680)].

Rows: structure (return depth d of the far part; `none` = fzf -1) x far stop S x k. Reach = the +kR print (fill x (1 - k x 2,5 %)) comes before the return exit and before the stop, inside 24 h. Per year = (n 2025 + n 2026) x 12 / 16 months (TK-1024 reader 5 + 11).

| structure | S % | k (+kR) | reach n | 2025 · 2026 | per year (x12/16) | share of complete windows % |
|---|---|---|---|---|---|---|
| rt0.2 (fzf 0) | 2.5 | 4 (10.0 %) | 26 | 13 · 13 | 19.5 | 4.2 |
| rt0.2 (fzf 0) | 2.5 | 6 (15.0 %) | 13 | 9 · 4 | 9.8 | 2.1 |
| rt0.2 (fzf 0) | 6.0 | 4 (10.0 %) | 27 | 13 · 14 | 20.2 | 4.4 |
| rt0.2 (fzf 0) | 6.0 | 6 (15.0 %) | 14 | 9 · 5 | 10.5 | 2.3 |
| rt2.0 (fzf 2000) | 2.5 | 4 (10.0 %) | 114 | 38 · 76 | 85.5 | 18.6 |
| rt2.0 (fzf 2000) | 2.5 | 6 (15.0 %) | 56 | 20 · 36 | 42.0 | 9.1 |
| rt2.0 (fzf 2000) | 6.0 | 4 (10.0 %) | 119 | 38 · 81 | 89.2 | 19.4 |
| rt2.0 (fzf 2000) | 6.0 | 6 (15.0 %) | 58 | 20 · 38 | 43.5 | 9.4 |
| none (fzf -1) | 2.5 | 4 (10.0 %) | 139 | 49 · 90 | 104.2 | 22.6 |
| none (fzf -1) | 2.5 | 6 (15.0 %) | 66 | 24 · 42 | 49.5 | 10.7 |
| none (fzf -1) | 6.0 | 4 (10.0 %) | 216 | 74 · 142 | 162.0 | 35.2 |
| none (fzf -1) | 6.0 | 6 (15.0 %) | 105 | 37 · 68 | 78.8 | 17.1 |

Return exit (d 0,2 %) after the touch: fires inside 24 h in 587 of 614 windows; median time from the fill 86 s, share within 120 s 52 %.

