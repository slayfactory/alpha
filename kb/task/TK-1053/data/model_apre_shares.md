# TK-1053 development rows (MODEL, found after the look, seen only; NOT engine cells): the A-pre cells at the shares 20 / 33 by the per-trade linear share model net_i(s) = base_i + s / 10 × (cell10_i − base_i) (per-trade deviation in the engine at G0-f: mean 0,004 pp, pooled −0,02 / −0,05 pp a month); same rows, same exit times, the base's 615 keys

| cell | share | pp a month | Δ vs base | monthly Sharpe | перехай | DD % | worst month | months ≥ 0 · beat | own-best-2 mean a month | profile held / 8 | failed bars |
|---|---|---|---|---|---|---|---|---|---|---|---|
| p10k6 (model) | fp 10 | +4.27 | +1.11 | 3.32 | 90 | 8.4 | -5.4 | 14 · 10 | +3.23 | 6 | P2; P4 |
| p10k6 (model) | fp 20 | +5.49 | +2.34 | 2.97 | 79 | 12.5 | -8.7 | 14 · 11 | +3.97 | 4 | P1; P2; P3; P4 |
| p10k6 (model) | fp 33 | +7.08 | +3.92 | 2.58 | 71 | 19.2 | -12.9 | 13 · 11 | +4.92 | 4 | P1; P2; P3; P4 |
| p10h0 (model) | fp 10 | +4.28 | +1.12 | 3.23 | 63 | 7.6 | -5.6 | 13 · 10 | +3.21 | 6 | P2; P4 |
| p10h0 (model) | fp 20 | +5.54 | +2.39 | 2.45 | 68 | 12.2 | -9.0 | 13 · 10 | +3.52 | 4 | P1; P2; P3; P4 |
| p10h0 (model) | fp 33 | +7.19 | +4.04 | 1.96 | 86 | 21.8 | -13.4 | 11 · 10 | +3.79 | 2 | P1; P2; P3; P4; P5; P8 |

Note (result critic, 13.12): these are MODEL rows. The registered pooled falsifier tripped as written; the affine form and per-trade linearity hold (Δ + 1.10 = 1.15 / 2.31 / 3.81 on the engine). The engine cells of A-pre at fp 20 / 33 are unrun.
