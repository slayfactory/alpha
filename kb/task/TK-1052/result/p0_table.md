# TK-1052 R2 batch A: the realized price at D + N of all open trades (P0 = market exit `xx`, P0b = break-even stop `xbe`; no flag, no cell)

Base `x_e25_cn`: 615 first-come trades, NET +50.47 % = +3.15 pp a month; stops 42 · -65.31. Money: % of the deposit, position = deposit, no leverage; $ = % × 5 on $500; seen only.

| form | N s | open at D + N | base Σ of the open | the same trades exited at D + N | Δ (all open exited) % | Δ pp a month | 2025 pp | 2026 pp | base stops open n · base % → at D + N % | base small minuses open n · % → at D + N | base wins open n · % → at D + N |
|---|---|---|---|---|---|---|---|---|---|---|---|
| P0 `xx` | 30 | 332 | +14.06 | -27.26 | -41.32 | -2.58 | -3.42 | -2.20 | 40 · -62.79 → -16.58 | 119 · -12.39 → -16.27 | 173 · +89.24 → +5.60 |
| P0 `xx` | 60 | 280 | +1.69 | -34.67 | -36.36 | -2.27 | -3.22 | -1.84 | 39 · -61.43 → -17.63 | 96 · -9.79 → -19.62 | 145 · +72.92 → +2.58 |
| P0 `xx` | 120 | 227 | -3.87 | -32.03 | -28.16 | -1.76 | -2.69 | -1.34 | 37 · -57.63 → -18.27 | 72 · -7.77 → -18.79 | 118 · +61.53 → +5.02 |
| P0b `xbe` | 30 | 332 | +14.06 | -30.53 | -44.58 | -2.79 | -3.59 | -2.42 | 40 · -62.79 → -16.58 | 119 · -12.39 → -18.51 | 173 · +89.24 → +4.57 |
| P0b `xbe` | 60 | 280 | +1.69 | -35.04 | -36.73 | -2.30 | -3.04 | -1.96 | 39 · -61.43 → -17.67 | 96 · -9.79 → -20.98 | 145 · +72.92 → +3.62 |
| P0b `xbe` | 120 | 227 | -3.87 | -34.23 | -30.35 | -1.90 | -3.03 | -1.38 | 37 · -57.63 → -18.33 | 72 · -7.77 → -19.89 | 118 · +61.53 → +3.99 |

- P0 N = 30: exit kinds of the open trades: tx 332
- P0 N = 60: exit kinds of the open trades: tx 280
- P0 N = 120: exit kinds of the open trades: tx 227
- Base money by the exit moment (check of the draft's «the money is made within 120 s»): trades closed within 120 s of the signal 388 · +54.34 %, open at D + 120 s 227 · -3.87 %.
