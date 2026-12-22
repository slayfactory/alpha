# Two-set MACD run: the reading (TK-1125, H-465)

## Read this first (critic FIX taken: `docs/research/reviews/tk1125-critic-2026-12-22-two-set-reading.md`)

Not visible in both blocks: cannot be told from the same hold, the check sees about 5 bps. On 6/52/21 a wider second set adds 4.1 ... 4.7 bps a lot to plain P, mostly in October and November; against its own hold +0.65 / -0.49 / -2.42. On 2/39/15 it adds nothing (-1.3 ... -0.6) and is worse than the same hold. The wide set ALONE is 9 ... 14 bps above plain P, and 12/104/42 alone beats its own hold by 4.2 bps [1.5 .. 7.1] (October +7.6, November -0.6, December +5.9; found after the look, best of ten). Rule Z loses to it because on 26 - 44 % of lots it leaves on a dip before the wide set has turned colour; that detail of the rule is ours, not the owner's.

«T -9.0 against its hold» below: read as «5 to 9 bps worse than its own hold, 40 % of its holds are longer than the longest timer».

## Labels

- **Main block (6/52/21, 0.25 s): not visible | second block (2/39/15 on 0.1 s): not visible**
- Second block (2/39/15, 0.1 s): not visible

Inputs (mean bps of the difference [5 % .. 95 %], smallest visible effect 2.8 x SE):

| block, second set | Z - plain P (visible) | Z - timer | Z - set alone | Z - delayed P |
|---|---|---|---|---|
| main 9/78/32 | 4.21 [1.84 .. 6.38] (4.00) | 0.65 [-2.53 .. 3.73] | -4.95 [-8.28 .. -1.47] | 1.07 [-1.12 .. 3.40] |
| main 12/104/42 | 4.73 [2.10 .. 7.37] (4.48) | -0.49 [-3.28 .. 2.08] | -8.92 [-12.57 .. -4.96] | -0.42 [-2.82 .. 1.94] |
| main 15/130/53 | 4.10 [1.06 .. 7.20] (5.18) | -2.42 [-5.19 .. 0.34] | -8.84 [-13.09 .. -4.36] | -3.02 [-5.09 .. -0.97] |
| second 3/58/22 | -1.28 [-2.42 .. -0.19] (1.90) | -3.55 [-5.58 .. -1.50] | 0.07 [-2.00 .. 2.26] | - |
| second 4/78/30 | -0.77 [-2.23 .. 0.66] (2.41) | -2.91 [-4.92 .. -0.99] | -0.09 [-3.71 .. 3.73] | - |
| second 5/98/38 | -0.61 [-2.24 .. 1.05] (2.81) | -2.25 [-4.25 .. -0.14] | -0.19 [-4.51 .. 4.39] | - |

## Rule T (a reference of money, not an arm)

- Z 9/78/32: the second set adds 4.21 bps to plain P and earns 1.64 bps less than holding to the zero line; T holds 6.02 s longer, and T against a timer of the same hold is -9.01 [-13.97 .. -3.91]
- Z 12/104/42: the second set adds 4.73 bps to plain P and earns 1.12 bps less than holding to the zero line; T holds 4.89 s longer, and T against a timer of the same hold is -9.01 [-13.97 .. -3.91]
- Z 15/130/53: the second set adds 4.10 bps to plain P and earns 1.74 bps less than holding to the zero line; T holds 3.98 s longer, and T against a timer of the same hold is -9.01 [-13.97 .. -3.91]

## All comparisons (zero-line Z0 and T are label only; months and phases: two-set-cmp.tsv)

| comparison | reference | mean [5 % .. 95 %] | visible | pairs | unmatched arm / ref | without best day | without 2 best coins |
|---|---|---|---|---|---|---|---|
| main Z 9/78/32 - plain P | 4000 | 4.21 [1.84 .. 6.38] | 4.00 | 13971 | 0 / 0 | 3.79 | 3.42 |
| main Z 9/78/32 - timer at its hold | 4010+4011 w=0.731 | 0.65 [-2.53 .. 3.73] | 5.36 | 13971 | 0 / 0 | 0.09 | -0.95 |
| main Z 9/78/32 - the set alone | 4004 | -4.95 [-8.28 .. -1.47] | 5.83 | 13971 | 0 / 0 | -5.68 | -5.99 |
| main Z 9/78/32 - delayed P at its hold | 4041+4042 w=0.167 | 1.07 [-1.12 .. 3.40] | 3.81 | 13971 | 0 / 0 | 0.44 | 0.51 |
| main Z 12/104/42 - plain P | 4000 | 4.73 [2.10 .. 7.37] | 4.48 | 13971 | 0 / 0 | 4.20 | 2.67 |
| main Z 12/104/42 - timer at its hold | 4011+4012 w=0.523 | -0.49 [-3.28 .. 2.08] | 4.62 | 13971 | 0 / 0 | -1.01 | -1.72 |
| main Z 12/104/42 - the set alone | 4005 | -8.92 [-12.57 .. -4.96] | 6.51 | 13971 | 0 / 0 | -9.85 | -10.07 |
| main Z 12/104/42 - delayed P at its hold | 4042+4043 w=0.136 | -0.42 [-2.82 .. 1.94] | 4.07 | 13971 | 0 / 0 | -0.98 | -1.26 |
| main Z 15/130/53 - plain P | 4000 | 4.10 [1.06 .. 7.20] | 5.18 | 13971 | 0 / 0 | 3.42 | 1.51 |
| main Z 15/130/53 - timer at its hold | 4012+4013 w=0.096 | -2.42 [-5.19 .. 0.34] | 4.73 | 13971 | 0 / 0 | -3.04 | -3.69 |
| main Z 15/130/53 - the set alone | 4006 | -8.84 [-13.09 .. -4.36] | 7.31 | 13971 | 0 / 0 | -9.78 | -10.49 |
| main Z 15/130/53 - delayed P at its hold | 4042+4043 w=0.593 | -3.02 [-5.09 .. -0.97] | 3.54 | 13971 | 0 / 0 | -3.63 | -3.92 |
| main Z0 9/78/32 - base | 4020 | 3.22 [-3.62 .. 9.97] | 11.63 | 13971 | 0 / 0 | 1.15 | 0.74 |
| main Z0 9/78/32 - timer at its hold | no timer match | no match | - | 0 | 0 / 0 | - | - |
| main Z0 9/78/32 - the set alone | 4004 | -0.51 [-5.62 .. 4.38] | 8.57 | 13971 | 0 / 0 | -1.57 | -3.35 |
| main Z0 9/78/32 - delayed P at its hold | no match | no match | - | 0 | 0 / 0 | - | - |
| main Z0 12/104/42 - base | 4020 | 6.54 [0.51 .. 12.15] | 9.80 | 13971 | 0 / 0 | 5.55 | 5.20 |
| main Z0 12/104/42 - timer at its hold | no timer match | no match | - | 0 | 0 / 0 | - | - |
| main Z0 12/104/42 - the set alone | 4005 | -1.67 [-6.88 .. 3.17] | 8.58 | 13971 | 0 / 0 | -2.66 | -2.93 |
| main Z0 12/104/42 - delayed P at its hold | no match | no match | - | 0 | 0 / 0 | - | - |
| main Z0 15/130/53 - base | 4020 | 8.74 [1.49 .. 15.86] | 12.05 | 13971 | 0 / 0 | 7.17 | 6.06 |
| main Z0 15/130/53 - timer at its hold | no timer match | no match | - | 0 | 0 / 0 | - | - |
| main Z0 15/130/53 - the set alone | 4006 | 1.23 [-4.14 .. 6.75] | 9.30 | 13971 | 0 / 0 | 0.14 | -0.71 |
| main Z0 15/130/53 - delayed P at its hold | no match | no match | - | 0 | 0 / 0 | - | - |
| second Z 3/58/22 - plain P | 4100 | -1.28 [-2.42 .. -0.19] | 1.90 | 13971 | 0 / 0 | -1.44 | -1.59 |
| second Z 3/58/22 - timer at its hold | 4110+4111 w=0.073 | -3.55 [-5.58 .. -1.50] | 3.45 | 13971 | 0 / 0 | -3.96 | -3.98 |
| second Z 3/58/22 - the set alone | 4104 | 0.07 [-2.00 .. 2.26] | 3.54 | 13971 | 0 / 0 | -0.70 | -1.25 |
| second Z 4/78/30 - plain P | 4100 | -0.77 [-2.23 .. 0.66] | 2.41 | 13971 | 0 / 0 | -1.05 | -1.19 |
| second Z 4/78/30 - timer at its hold | 4110+4111 w=0.696 | -2.91 [-4.92 .. -0.99] | 3.29 | 13971 | 0 / 0 | -3.30 | -3.69 |
| second Z 4/78/30 - the set alone | 4105 | -0.09 [-3.71 .. 3.73] | 6.37 | 13971 | 0 / 0 | -0.92 | -2.58 |
| second Z 5/98/38 - plain P | 4100 | -0.61 [-2.24 .. 1.05] | 2.81 | 13971 | 0 / 0 | -0.97 | -1.31 |
| second Z 5/98/38 - timer at its hold | 4111+4112 w=0.172 | -2.25 [-4.25 .. -0.14] | 3.51 | 13971 | 0 / 0 | -2.69 | -3.16 |
| second Z 5/98/38 - the set alone | 4106 | -0.19 [-4.51 .. 4.39] | 7.76 | 13971 | 0 / 0 | -1.43 | -3.35 |
| second Z0 3/58/22 - base | 4100 | 2.31 [-3.55 .. 8.60] | 10.29 | 13971 | 0 / 0 | 1.32 | 0.96 |
| second Z0 3/58/22 - timer at its hold | no timer match | no match | - | 0 | 0 / 0 | - | - |
| second Z0 3/58/22 - the set alone | 4104 | 3.65 [-0.70 .. 8.31] | 7.75 | 13971 | 0 / 0 | 2.94 | 2.52 |
| second Z0 4/78/30 - base | 4100 | 2.78 [-2.54 .. 8.60] | 9.59 | 13971 | 0 / 0 | 1.86 | 0.06 |
| second Z0 4/78/30 - timer at its hold | no timer match | no match | - | 0 | 0 / 0 | - | - |
| second Z0 4/78/30 - the set alone | 4105 | 3.47 [-0.10 .. 7.11] | 6.25 | 13971 | 0 / 0 | 2.74 | 1.17 |
| second Z0 5/98/38 - base | 4100 | 3.94 [-1.67 .. 9.89] | 10.06 | 13971 | 0 / 0 | 3.05 | 1.00 |
| second Z0 5/98/38 - timer at its hold | no timer match | no match | - | 0 | 0 / 0 | - | - |
| second Z0 5/98/38 - the set alone | 4106 | 4.36 [0.75 .. 7.97] | 6.14 | 13971 | 0 / 0 | 3.64 | 2.07 |
| main Z 9/78/32 - T | 4050 | -1.64 [-6.78 .. 3.23] | 8.54 | 13971 | 0 / 0 | -2.75 | -2.78 |
| main Z 12/104/42 - T | 4050 | -1.12 [-5.35 .. 2.98] | 7.10 | 13971 | 0 / 0 | -1.88 | -2.36 |
| main Z 15/130/53 - T | 4050 | -1.74 [-4.98 .. 1.56] | 5.60 | 13971 | 0 / 0 | -2.28 | -2.68 |
| main T - plain P | 4000 | 5.85 [1.07 .. 10.82] | 8.19 | 13971 | 0 / 0 | 4.98 | 3.53 |
| main T - timer at its hold | 4014+4015 w=0.089 | -9.01 [-13.97 .. -3.91] | 8.56 | 13971 | 0 / 0 | -9.87 | -10.31 |
| 2/39/15 then 6/52/21 - main plain P | 4000 | -3.52 [-6.31 .. -0.80] | 4.63 | 13971 | 0 / 0 | -4.22 | -5.73 |

## Refused repeats (main plain P live: free re-entry lots less new-impulse lots)

| phase | month | free | new impulse | difference |
|---|---|---|---|---|
| 0 | 2026-10 | 2073 | 1673 | 400 |
| 0 | 2026-11 | 1708 | 1402 | 306 |
| 0 | 2026-12 | 986 | 833 | 153 |
| 250 | 2026-10 | 2141 | 1678 | 463 |
| 250 | 2026-11 | 1768 | 1436 | 332 |
| 250 | 2026-12 | 1024 | 863 | 161 |
| 500 | 2026-10 | 2236 | 1737 | 499 |
| 500 | 2026-11 | 1766 | 1434 | 332 |
| 500 | 2026-12 | 1061 | 872 | 189 |
| 750 | 2026-10 | 2134 | 1691 | 443 |
| 750 | 2026-11 | 1750 | 1441 | 309 |
| 750 | 2026-12 | 996 | 844 | 152 |
