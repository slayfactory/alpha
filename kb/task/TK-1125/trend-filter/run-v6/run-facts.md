# TK-1125 trend filter v6: run facts (measured, srv, one engine, spec v8 + amendment PS-1429)

## Walls (measured; `logs/wall.txt`)

| stage | wall s | rc |
|---|---:|---:|
| kstore | 99.4 | 0 |
| source | 63.2 | 0 |
| gate-A | 21.5 | 0 |
| gate-B | 24.4 | 0 |
| twins-A | 10.3 | 0 |
| twins-B | 5.5 | 0 |
| e0 | 89.5 | 0 |
| walk-all-cellwalks=1392 | 772.9 | 0 |
| null-all-nproc=4 | 65.7 | 0 |
| shift | 56.7 | 0 |
| labels | 4.8 | 0 |
| r4 | 1.8 | 0 |
| r4pair | 1.7 | 0 |
| choice | 8.2 | 0 |

Cell-walks 1392 in 772.9 s = **1.80 cell-walks/s** (v5 base 1.98, measured).
Null R1 + R2: 1392000 part-draws in 65.7 s = 21187 part-draws/s (v5: 19 085/s).

kstore: kstore: 91 coins, days 20649 .. 20770, 2275 chunks of which 43 unknown, 2200741785 ticks; wall 99.05 s

## Source check (EK5 c; `source/source.csv`)

91 coins, minutes compared 15599660: close equal 15599583, high equal 15597557, low equal 15597460; minutes only in the tape 0, only in m42 123700; days missing 183.
**Source-fail coins: 25 of 91** (every price-cell verdict of these coins is unknown: kept, counted in `missing.csv`): 1000000BOBUSDT, 1000RATSUSDT, ARPAUSDT, B2USDT, CROSSUSDT, CUSDT, CYBERUSDT, FOLKSUSDT, FORMUSDT, FUSDT, HOTUSDT, ICNTUSDT, INITUSDT, IOTXUSDT, IRYSUSDT, MITOUSDT, MOVRUSDT, MUSDT, PROMPTUSDT, PUMPBTCUSDT, TAUSDT, TRUTHUSDT, TSTUSDT, VTHOUSDT, XNYUSDT
Of them, close / high / low share below 0.99: 0; one-sided share above 1 %: 25 (max 0.0388, min of the failing 0.0100); min close share 0.999991.

## Gate (`regime-A`, `regime-B`)

### Month A
- gate stage: 20.72 s wall (159.80 thread seconds) for 87 cells x 57 coins x 11987 fills, 8 threads
- cells with no threshold for a coin (coins):
- coins without a k42 file (their K features are unknown): 0
- tick gate (g42): the verdict reads the prints up to t_in - LAT; coins without a g42 file (all their verdicts unknown): 0
- E1 causality: 231 gate minutes re-evaluated on a store cut at the minute, feature values that differ 0 (expected 0); thresholds from a store cut at the month start: coin-features that differ 0 (expected 0)

missing.csv (cell-part pairs summed; `fills` counts a fill once per cell and part):

| cells | fills | no gate record | unknown verdict |
|---|---:|---:|---:|
| K cells (K1, K2) | 503454 | 1302 | 1302 (0.3 %) |
| price cells | 539415 | 1395 | 68765 (12.7 %) |

ebar.csv (check column, no label): refused by the tick reading 334524, by the completed-minute reading 314599, fills on which they differ 113377 of 1042869 (cell-part pairs summed).
e5.csv (print instant vs decision second): refused at the print 334524, at the decision second 326214, print-only 14454, decision-only 6144.
ties.csv: 0 (cell, coin) pairs with a tie mass >= 5 % or a degenerate threshold.

### Month B
- gate stage: 23.44 s wall (180.66 thread seconds) for 87 cells x 63 coins x 9724 fills, 8 threads
- cells with no threshold for a coin (coins):
- coins without a k42 file (their K features are unknown): 0
- tick gate (g42): the verdict reads the prints up to t_in - LAT; coins without a g42 file (all their verdicts unknown): 0
- E1 causality: 209 gate minutes re-evaluated on a store cut at the minute, feature values that differ 0 (expected 0); thresholds from a store cut at the month start: coin-features that differ 0 (expected 0)

missing.csv (cell-part pairs summed; `fills` counts a fill once per cell and part):

| cells | fills | no gate record | unknown verdict |
|---|---:|---:|---:|
| K cells (K1, K2) | 408408 | 1596 | 1596 (0.4 %) |
| price cells | 437580 | 1710 | 121635 (27.8 %) |

ebar.csv (check column, no label): refused by the tick reading 228150, by the completed-minute reading 253399, fills on which they differ 98633 of 845988 (cell-part pairs summed).
e5.csv (print instant vs decision second): refused at the print 228150, at the decision second 222563, print-only 9485, decision-only 3898.
ties.csv: 0 (cell, coin) pairs with a tie mass >= 5 % or a degenerate threshold.

## Twins (E8b; `alpha-wickfit twins`, base fill set equal in v6 and v5 for every part, else it stops)
- month A: twins: 87 v6 cells, 2326 pairs, 20 v6 cells with a twin in this month (J >= 0.8, no empty set), 332 pairs with an empty refused set; wall 10.26 s
- month B: twins: 87 v6 cells, 2326 pairs, 3 v6 cells with a twin in this month (J >= 0.8, no empty set), 332 pairs with an empty refused set; wall 5.44 s

## E0 (the unfiltered base walked again equals the stored base)

E0 equal 16 of 16 parts
