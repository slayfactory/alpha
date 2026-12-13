# TK-1053 gates (srv, binary `/data/tk1053/bin/alpha-tk1051.f880d024`, md5 f880d024; engine chain 14:19–15:05 UTC 13.12.2026; the prereg PS-1389 was written before)

| gate | result |
|---|---|
| G0-a | PASS: base `x_e25_cn` equals the stored TK-1024 cell byte for byte in 14 of 14 windows; `g0_empty` (`xx=900`) equals the base in 14 of 14 (run45.sh gates, every batch re-checks the base) |
| G0-b | PASS: `g0_f3n` (fp 50, TK-1045 rows of cell 21) equals the stored TK-1045 `f3n` trades byte for byte, 14 of 14 windows |
| G0-c | PASS: reader reproduces the base: 615 first-come trades, +3,15 pp a month, 42 stops, перехай 49, DD 8,0 %, Sharpe 3,12, no top 5 coins +2,19, no top 10 trades +1,66, own best 1 / 2 / 3 months cut +2,67 / +2,25 / +1,87 (mean of the remaining months) |
| G0-d | PASS: touch moments k 4 and k 6 = `paths_h383.json` (0 of 626 differ); k 6 rows = TK-1045 cell 21 rows; NATR level of the producer vs the engine's far-take limit: 20 of 20 within 0,5 bp (max 0,48 bp) |
| G0-g | PASS: one batch of 200 draws ran in 20 min (14:30–14:50, 14:50–15:05): 400 draws complete («complete 400») |
| G0-e |  k10n30 m02: far take fills 32; fill price = the limit level 32; fill ms = the first strictly-through print 32; within 1 print (not equal) 0; max |diff| ms 0; lot-1 vs lot-0 entry price, per-setup median offset -0.17 % (e2 at the level − d) |
| G0-f | s10k6  m02: setups 45; far part = 10 % of the lot (stop rows) 45; main ladder sizes = base 45; main part's fills up to the base exit = the base's fills 45; differing 0; a market row closed the main part before the base exit 0 |
| G0-f | s20k6  m02: setups 45; far part = 20 % of the lot (stop rows) 45; main ladder sizes = base 45; main part's fills up to the base exit = the base's fills 45; differing 0; a market row closed the main part before the base exit 0 |
| G0-f | s33k6  m02: setups 45; far part = 33 % of the lot (stop rows) 45; main ladder sizes = base 45; main part's fills up to the base exit = the base's fills 45; differing 0; a market row closed the main part before the base exit 0 |
| G0-h |  p10h0 vs h0_10: setups whose row lies after the H0 exit 179; identical trade rows 179; differing 0 |
| G0-h |  p10k6 vs h0_10: setups whose row lies after the H0 exit 183; identical trade rows 183; differing 0 |

## Share linearity (G0-f falsifier), engine cells at fp 10 / 20 / 33, all 14 windows

The falsifier of protocol section 2 as WRITTEN (pooled Δ: |Δ20 − 2 Δ10| > 0,15 or |Δ33 − 3,3 Δ10| > 0,25) trips on every family by construction (1,10 / 2,54 for s·k6): reading A carries a share-independent displacement term (+1,10 pp a month at ANY share), so the pooled Δ is affine in the share, not proportional (the model numbers of protocol section 1.2 are +0,05 / +1,21 / +2,71, not a multiple). The per-trade statement of the share model (net_i(s) − base_i linear in s) is the test that decides; both are printed. Per the prereg's own consequence (model wrong → engine cells read as they are) no label depends on the model; the affine form passes on the engine (Δ + 1.10 = 1.15 / 2.31 / 3.81 = 1 : 2.01 : 3.31); the written pooled form contradicted PS-1389 §1.2's registered model numbers and the protocol critic missed it (result critic, 13.12). Engine Δ reading A at fp 10 / 20 / 33 = +0,05 / +1,21 / +2,71 = the model to two decimals; reading B +1,56 / +3,42 / +5,85 against the model +1,54 / +3,41 / +5,83.

| family | keys in all 3 | per trade |d20 - 2 d10| mean / max | |d33 - 3.3 d10| mean / max | pooled sum of deviations d20 / d33 (pp a month) | reading A Δ pooled 10 / 20 / 33 | protocol form |Δ20 - 2Δ10| / |Δ33 - 3.3Δ10| |
|---|---|---|---|---|---|---|
| h0_· | 583 | 0.0043 / 0.678 | 0.0098 / 1.560 | -0.020 / -0.046 | -0.72 / -0.14 / +0.63 | 1.31 / 3.01 |
| s·k4 | 604 | 0.0041 / 0.678 | 0.0094 / 1.560 | -0.020 / -0.046 | +0.73 / +2.56 / +4.94 | 1.10 / 2.54 |
| s·k5 | 601 | 0.0041 / 0.678 | 0.0095 / 1.560 | -0.020 / -0.046 | +0.31 / +1.73 / +3.58 | 1.11 / 2.56 |
| s·k6 | 595 | 0.0042 / 0.678 | 0.0096 / 1.560 | -0.020 / -0.046 | +0.05 / +1.21 / +2.71 | 1.10 / 2.54 |
| s·k8 | 589 | 0.0042 / 0.678 | 0.0097 / 1.560 | -0.020 / -0.046 | -0.50 / +0.15 / +0.99 | 1.15 / 2.64 |
| k·n20 | 605 | 0.0041 / 0.678 | 0.0094 / 1.560 | -0.020 / -0.046 | +0.46 / +2.05 / +4.13 | 1.14 / 2.62 |
| k·n25 | 600 | 0.0041 / 0.678 | 0.0095 / 1.560 | -0.020 / -0.046 | +0.16 / +1.31 / +2.80 | 0.99 / 2.27 |
| k·n30 | 595 | 0.0042 / 0.678 | 0.0096 / 1.560 | -0.020 / -0.046 | -0.11 / +0.95 / +2.33 | 1.17 / 2.70 |
| k·n40 | 587 | 0.0042 / 0.678 | 0.0097 / 1.560 | -0.020 / -0.046 | -0.66 / -0.03 / +0.80 | 1.30 / 2.98 |
