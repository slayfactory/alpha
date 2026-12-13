# TK-1036 Amendment 2 (PS-1381): the unseen days 14.11–10.12.2026, read ONCE (measured; % of the deposit $500, position = deposit, no leverage, fee VIP 3 maker 1.4 / taker 3.5 bps)

Rows: n1 entry days 14.11–24.11 (stored batch outputs) + archive `fwd` entry days 25.11–10.12; first-come one position; 27 days; money in pp of the deposit = pnl / 25; max days = longest wait for a new equity high on the cumulative daily P&L by exit day, tail counted.

## 1. The 27 days, by line (the first number = max days to a new equity high)

| line | max days to new high | P&L pp | Δ vs control pp (paired by setup) | n | WR % | long wins n / pp | small wins n / pp | small minuses n / pp | stops n / pp | max DD pp | recovery after max DD, days |
|---|---|---|---|---|---|---|---|---|---|---|---|
| base L1 (control) | 17 | -5.36 | — | 24 | 33 | 3 / +1.33 | 5 / +1.01 | 12 / -1.36 | 4 / -6.35 | 6.29 | — |
| A8 L1 (rf 0.5) | 23 | -10.15 | -4.79 | 24 | 17 | 4 / +1.39 | 0 / +0.00 | 16 / -5.19 | 4 / -6.35 | 10.46 | — |
| A11 L1 (rf 0.4) | 23 | -9.27 | -3.91 | 24 | 17 | 4 / +1.39 | 0 / +0.00 | 16 / -4.31 | 4 / -6.35 | 9.58 | — |
| A3 L1 (rs 30) | 17 | -10.03 | -4.67 | 24 | 25 | 5 / +2.06 | 1 / +0.02 | 14 / -5.76 | 4 / -6.35 | 10.78 | — |
| L2 control (stop 6) | 27 | -9.59 | — | 24 | 21 | 3 / +1.13 | 2 / +0.51 | 17 / -2.19 | 2 / -9.05 | 9.59 | — |
| A8 L2 (rf 0.5) | 23 | -11.04 | -1.44 | 24 | 21 | 5 / +3.95 | 0 / +0.00 | 17 / -5.94 | 2 / -9.05 | 11.22 | — |

## 2. The monthly form (В-299) on the two calendar pieces (by ENTRY day; max DD in the piece on that piece's trades by exit day)

| line | piece | P&L % | Δ vs control | WR % | n | stops n | small minuses n | max DD in piece % |
|---|---|---|---|---|---|---|---|---|
| base L1 (control) | 2026-11 (14–30) | +0.52 | — | 45 | 11 | 0 | 6 | 0.42 |
| base L1 (control) | 2026-12 (01–10) | -5.88 | — | 23 | 13 | 4 | 6 | 5.88 |
| A8 L1 (rf 0.5) | 2026-11 (14–30) | -2.25 | -2.77 | 27 | 11 | 0 | 8 | 2.56 |
| A8 L1 (rf 0.5) | 2026-12 (01–10) | -7.90 | -2.02 | 8 | 13 | 4 | 8 | 7.90 |
| A11 L1 (rf 0.4) | 2026-11 (14–30) | -1.81 | -2.33 | 27 | 11 | 0 | 8 | 2.12 |
| A11 L1 (rf 0.4) | 2026-12 (01–10) | -7.46 | -1.58 | 8 | 13 | 4 | 8 | 7.46 |
| A3 L1 (rs 30) | 2026-11 (14–30) | -1.34 | -1.87 | 27 | 11 | 0 | 8 | 2.09 |
| A3 L1 (rs 30) | 2026-12 (01–10) | -8.69 | -2.81 | 23 | 13 | 4 | 6 | 8.69 |
| L2 control (stop 6) | 2026-11 (14–30) | -0.78 | — | 27 | 11 | 0 | 8 | 0.80 |
| L2 control (stop 6) | 2026-12 (01–10) | -8.81 | — | 15 | 13 | 2 | 9 | 8.85 |
| A8 L2 (rf 0.5) | 2026-11 (14–30) | -2.78 | -2.00 | 27 | 11 | 0 | 8 | 2.97 |
| A8 L2 (rf 0.5) | 2026-12 (01–10) | -8.25 | +0.56 | 15 | 13 | 2 | 9 | 10.15 |

## 3. Robustness items measurable on 27 days

| line | worst day pp (by exit day) | worst 3-day window pp | best 5 trades pp | P&L without the 5 best trades | best coin | P&L without the best coin |
|---|---|---|---|---|---|---|
| base L1 (control) | -3.10 | -3.10 | +1.93 | -7.29 | POWERUSDT +0.78 | -6.14 |
| A8 L1 (rf 0.5) | -3.10 | -4.02 | +1.31 | -11.46 | POWERUSDT +0.78 | -10.93 |
| A11 L1 (rf 0.4) | -3.10 | -3.69 | +1.31 | -10.58 | POWERUSDT +0.78 | -10.05 |
| A3 L1 (rs 30) | -3.10 | -4.46 | +2.06 | -12.09 | POWERUSDT +0.78 | -10.81 |
| L2 control (stop 6) | -8.31 | -8.31 | +1.65 | -11.24 | POWERUSDT +0.74 | -10.33 |
| A8 L2 (rf 0.5) | -8.31 | -8.31 | +3.95 | -14.99 | BILLUSDT +2.75 | -13.79 |

Not measurable on 27 days (two calendar pieces): months ≥ 0 of 16, months beating the base, worst month, worst 3-month window, quarters, monthly Sharpe, the rf neighbourhood beyond A11.

## 4. The signs of the reading rule (Amendment 2 §4; signs, not a test)

- (a) vessel signs, A8 L1 − base (seen data: long wins up, small minuses worse, stops unchanged): long wins +0.06 pp (up; n 4 vs 3), small minuses -3.83 pp (down; n 16 vs 12), stops +0.00 pp (flat; n 4 vs 4).
- (b) ramp, P&L pp: base -5.36, A11 (rf 0.4) -9.27, A8 (rf 0.5) -10.15; A8 ≥ A11 ≥ base: no.
- (c) A8 L2 − L2 control: -1.44 pp (P&L -11.04 vs -9.59); paired -1.44.
- (d) A3 L1 − base: -4.67 pp (P&L -10.03 vs -5.36); paired -4.67.

## 5. The setups where A8 L1 and A11 L1 differ from the base (one print: day, coin, base pp, A8 pp, A11 pp, kind in A8)

| day | coin | base pp | A8 pp | A8 kind | A11 pp | A11 kind |
|---|---|---|---|---|---|---|
| 2026-11-15 | INJUSDT | -0.06 | +0.11 | trail | +0.11 | trail |
| 2026-11-17 | KAVAUSDT | +0.25 | +0.20 | trail | +0.20 | trail |
| 2026-11-19 | BREVUSDT | -0.17 | -0.16 | rt | -0.11 | rt |
| 2026-11-20 | MMTUSDT | +0.25 | -0.34 | rt | -0.34 | rt |
| 2026-11-21 | ELSAUSDT | +0.35 | -0.34 | rt | -0.24 | rt |
| 2026-11-24 | BTWUSDT | -0.23 | -0.57 | rt | -0.45 | rt |
| 2026-11-24 | ZECUSDT | -0.02 | -0.40 | rt | -0.31 | rt |
| 2026-11-25 | MMTUSDT | -0.18 | -0.45 | rt | -0.45 | rt |
| 2026-11-27 | MMTUSDT | +0.20 | -0.10 | trail | -0.10 | trail |
| 2026-11-30 | TAGUSDT | -0.18 | -0.49 | rt | -0.42 | rt |
| 2026-12-01 | OUSDT | -0.10 | -0.19 | rt | -0.15 | rt |
| 2026-12-02 | BLESSUSDT | -0.11 | -0.22 | rt | -0.21 | rt |
| 2026-12-03 | MEMEUSDT | -0.06 | -0.45 | rt | -0.31 | rt |
| 2026-12-04 | ENAUSDT | +0.10 | -0.15 | rt | -0.10 | rt |
| 2026-12-05 | BTCUSDT | -0.05 | -0.48 | rt | -0.37 | rt |
| 2026-12-05 | LITUSDT | -0.13 | -0.40 | rt | -0.35 | rt |
| 2026-12-06 | FIGHTUSDT | +0.11 | -0.37 | rt | -0.32 | rt |

Setups common to all three lines with the same P&L: 7 of 24.
