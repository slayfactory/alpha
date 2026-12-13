# TK-1042 transition tables (slot36.py; seen data, a month = /16)

## b2 root: D03, D01, A6
| pair | Δ pp total (16 months) | common setups n / Δ pp | only in the cell n / pp | only in the control n / pp | cell: rt exits n / Σ pp | common: rt exits n |
|---|---|---|---|---|---|---|
| d03_l1 − x_e25_cn | +0.79 a month | 614 / +0.72 a month | 1 / -0.01 a month | 1 / +0.08 a month (control's loss of them) | 355 / -3.04 a month | 354 |
| d01_l1 − x_e25_cn | +0.85 a month | 614 / +0.79 a month | 1 / -0.01 a month | 1 / +0.08 a month (control's loss of them) | 331 / -4.26 a month | 330 |
| a6_l1 − x_e25_cn | +0.13 a month | 615 / +0.13 a month | 0 / +0.00 a month | 0 / -0.00 a month (control's loss of them) | 434 / -0.29 a month | 434 |

Common setups where the cell exits by `rt`, split by the CONTROL's exit kind (seen data, a month = 16): n / control pp / cell pp / Δ pp

| pair | control exit kind | n | control pp | cell pp | Δ pp |
|---|---|---|---|---|---|
| d03_l1 − x_e25_cn | rt | 354 | -0.97 | -3.03 | -2.06 |
| d01_l1 − x_e25_cn | rt | 330 | -1.04 | -4.25 | -3.21 |
| a6_l1 − x_e25_cn | rt | 434 | -0.04 | -0.29 | -0.25 |

All common setups by transition control exit kind -> cell exit kind (seen data, pp a month = /16)

| pair | control kind -> cell kind | n | control pp | cell pp | Δ pp |
|---|---|---|---|---|---|
| d03_l1 − x_e25_cn | rt -> trail | 87 | +0.98 | +3.47 | +2.48 |
| d03_l1 − x_e25_cn | rt -> rt | 354 | -0.97 | -3.03 | -2.06 |
| d03_l1 − x_e25_cn | trail -> trail | 132 | +7.23 | +7.52 | +0.30 |
| d03_l1 − x_e25_cn | stop -> stop | 41 | -4.00 | -4.00 | +0.00 |
| d01_l1 − x_e25_cn | rt -> trail | 111 | +1.06 | +4.68 | +3.63 |
| d01_l1 − x_e25_cn | rt -> rt | 330 | -1.04 | -4.25 | -3.21 |
| d01_l1 − x_e25_cn | trail -> trail | 132 | +7.23 | +7.59 | +0.37 |
| d01_l1 − x_e25_cn | stop -> stop | 41 | -4.00 | -4.00 | +0.00 |
| a6_l1 − x_e25_cn | rt -> trail | 7 | +0.05 | +0.42 | +0.37 |
| a6_l1 − x_e25_cn | rt -> rt | 434 | -0.04 | -0.29 | -0.25 |
| a6_l1 − x_e25_cn | stop -> stop | 42 | -4.08 | -4.08 | +0.00 |
| a6_l1 − x_e25_cn | trail -> trail | 132 | +7.23 | +7.23 | +0.00 |

## b1 root: A12, A8m
| pair | Δ pp total (16 months) | common setups n / Δ pp | only in the cell n / pp | only in the control n / pp | cell: rt exits n / Σ pp | common: rt exits n |
|---|---|---|---|---|---|---|
| a12_l1 − x_e25_cn | +3.06 a month | 613 / +3.08 a month | 1 / -0.04 a month | 2 / +0.02 a month (control's loss of them) | 242 / -7.53 a month | 241 |
| a8m_l1 − x_e25_cn | +2.89 a month | 614 / +2.84 a month | 1 / -0.02 a month | 1 / +0.08 a month (control's loss of them) | 281 / -5.66 a month | 280 |
| a8m_l1 − a8_l1 | -0.09 a month | 615 / -0.09 a month | 0 / +0.00 a month | 0 / -0.00 a month (control's loss of them) | 281 / -5.66 a month | 281 |

Common setups where the cell exits by `rt`, split by the CONTROL's exit kind (seen data, a month = 16): n / control pp / cell pp / Δ pp

| pair | control exit kind | n | control pp | cell pp | Δ pp |
|---|---|---|---|---|---|
| a12_l1 − x_e25_cn | rt | 241 | -0.66 | -7.49 | -6.83 |
| a8m_l1 − x_e25_cn | rt | 280 | -0.79 | -5.64 | -4.84 |
| a8m_l1 − a8_l1 | rt | 281 | -5.57 | -5.66 | -0.09 |

All common setups by transition control exit kind -> cell exit kind (seen data, pp a month = /16)

| pair | control kind -> cell kind | n | control pp | cell pp | Δ pp |
|---|---|---|---|---|---|
| a12_l1 − x_e25_cn | rt -> trail | 200 | +0.67 | +10.21 | +9.54 |
| a12_l1 − x_e25_cn | rt -> rt | 241 | -0.66 | -7.49 | -6.83 |
| a12_l1 − x_e25_cn | trail -> trail | 131 | +7.17 | +7.54 | +0.37 |
| a12_l1 − x_e25_cn | stop -> stop | 41 | -4.00 | -4.00 | +0.00 |
| a8m_l1 − x_e25_cn | rt -> trail | 161 | +0.80 | +8.12 | +7.32 |
| a8m_l1 − x_e25_cn | rt -> rt | 280 | -0.79 | -5.64 | -4.84 |
| a8m_l1 − x_e25_cn | trail -> trail | 132 | +7.23 | +7.59 | +0.37 |
| a8m_l1 − x_e25_cn | stop -> stop | 41 | -4.00 | -4.00 | +0.00 |
| a8m_l1 − a8_l1 | rt -> rt | 281 | -5.57 | -5.66 | -0.09 |
| a8m_l1 − a8_l1 | trail -> trail | 293 | +15.71 | +15.71 | +0.00 |
| a8m_l1 − a8_l1 | stop -> stop | 41 | -4.00 | -4.00 | +0.00 |
