# TK-1044 pre-run counts (stored rows, no run): K0N + e `x_e25_cn`, 615 trades, 16 months, 290 coins

Base (reconciles with TK-1040 / TK-1036: NET +50.47 %, stops 42 · -65.31, small minuses 239 · -29.51, wins 334 · +145.29): NET +50.47 % = +3.15 pp a month · stops 42 · -65.31 % · small minuses 239 · -29.51 % · wins 334 · +145.29 %

## A. By entry month: n, stops, small minuses, P&L %

| month | n | stops | small minuses | P&L % |
|---|---|---|---|---|
| 2025-08 | 30 | 5 | 12 | -2.1 |
| 2025-09 | 41 | 4 | 18 | -0.2 |
| 2025-10 | 76 | 7 | 31 | -0.0 |
| 2025-11 | 60 | 2 | 21 | +10.5 |
| 2025-12 | 40 | 2 | 17 | +7.2 |
| 2026-01 | 33 | 4 | 11 | +5.2 |
| 2026-02 | 38 | 1 | 13 | +4.3 |
| 2026-03 | 30 | 2 | 15 | +1.4 |
| 2026-04 | 38 | 3 | 13 | +3.6 |
| 2026-05 | 46 | 2 | 17 | +8.5 |
| 2026-06 | 44 | 4 | 18 | -0.1 |
| 2026-07 | 31 | 2 | 11 | +1.9 |
| 2026-08 | 36 | 2 | 15 | +1.9 |
| 2026-09 | 31 | 1 | 10 | +5.3 |
| 2026-10 | 31 | 1 | 13 | +0.0 |
| 2026-11 | 10 | 0 | 4 | +3.3 |

2025: 247 trades · 20 stops · P&L +15.26 % (+3.05 pp a month)

2026: 368 trades · 22 stops · P&L +35.21 % (+3.20 pp a month)

## B. Decision time: entry minus signal (ms)

min 4 · median 4 · p95 4 · max 91 · share exactly 4 ms 98.4 % (605 of 615), > 10 ms 3 trades. The sensors of the protocol end at the signal time `sig` (before the entry), so a late fill sees nothing after `sig`.

## C. What the bar sees: a RANDOM set of q % of the trades skipped (month-stratified draws, 4000, seed 1044); Δ = -Σ p of the set, pp a month

| q | n skipped | pooled Δ p5 / p50 / p95 | 2025 Δ p95 (÷5 months) | 2026 Δ p95 (÷11 months) | stops cut p50 / p95 pooled | stops cut 2025 p95 / 2026 p95 |
|---|---|---|---|---|---|---|
| 10 % | 62 | -0.81 / -0.31 / +0.20 | +0.81 | +0.26 | 4 / 8 | 4 / 5 |
| 20 % | 123 | -1.33 / -0.64 / +0.06 | +0.81 | +0.13 | 8 / 13 | 7 / 8 |
| 30 % | 183 | -1.73 / -0.95 / -0.14 | +0.69 | -0.09 | 12 / 17 | 9 / 10 |

(base stops: 42 = 20 in 2025 + 22 in 2026; the expected cut of a random q % set is q × 42.) Size-up reads (×1.5 on a set) are +0.5 × Σ p of the set: a leverage row, never a headline (В-274).

## C2. Hindsight bounds of a q % set (the plain always-fires / random number of the same rule is in part C)

| q | n | skip the WORST q %: Δ pp a month (stops inside) | ×0.5 on them | ×1.5 on the BEST q %: Δ pp a month (leverage) | random-set skip p50 |
|---|---|---|---|---|---|
| 10 % | 62 | +4.46 (42 of 42) | +2.23 | +2.68 | -0.32 |
| 20 % | 123 | +5.20 (42 of 42) | +2.60 | +3.69 | -0.63 |
| 30 % | 184 | +5.68 (42 of 42) | +2.84 | +4.14 | -0.95 |

## D. Stop-state sizes (entries made while the state is ON; counts only, no outcome of the entered trades is read here)

| state (stops closed before the entry, any coin) | trades entering ON | share | 2025 / 2026 | months with ≥ 1 ON entry |
|---|---|---|---|---|
| ≥ 1 stop in the last 24 h | 62 | 10 % | 40 / 22 | 12 of 16 |
| ≥ 1 stop in the last 72 h | 169 | 27 % | 112 / 57 | 15 of 16 |
| ≥ 2 stops in the last 72 h | 13 | 2 % | 6 / 7 | 5 of 16 |
| ≥ 2 stops in the last 7 d | 101 | 16 % | 76 / 25 | 9 of 16 |
| ≥ 3 stops in the last 7 d | 13 | 2 % | 12 / 1 | 3 of 16 |
| ≥ 3 stops in the last 14 d | 110 | 18 % | 84 / 26 | 7 of 16 |

Two stops in a row by exit order: 2 pairs (expected under independence 2.9); three in a row: 0. The longest run of stops in a row = 2.

## F. Base metric set (measured on the stored rows; % of the deposit at position = deposit, no leverage; $ at $500 = % × 5)

перехай 49 days (exit-day axis, 470 days) · max DD 7.98 % ($ 39.9) · WR 54.3 % (334 of 615) · monthly Sharpe (entry-month %, 16 months, × √12) 3.12 · months ≥ 0: 12 of 16, worst month -2.1 % · max stops in a row 2 · max minuses in a row (stop or small) 9.

## E. Premise count of the frozen state ON = ≥ 2 base stops closed in the last 168 h (stage 2; label-bearing; one definition, looked at once)

Observed: 101 trades enter ON, 4 of them are stops (4.0 % against the base 6.8 %), Σ of the ON trades +14.80 %.
Random placement of the 42 stop labels inside each month (1000 draws, the stop's own exit time kept with the trade): entries in ON p5 / p50 / p95 = 73 / 95 / 119; stops among ON p50 / p95 = 6 / 9; P(entries in ON ≥ observed) = 0.338, P(stops among ON ≥ observed) = 0.906.
Never-errs ceiling of H-389 as a SKIP of every ON entry: the 4 stops among ON entries (table below) and the other 97 ON trades go with them.

| ON entries | n | stops n · % | small minuses n · % | wins n · % | NET % | 2025 n / stops | 2026 n / stops |
|---|---|---|---|---|---|---|---|
| ON | 101 | 4 · -5.16 | 41 · -5.45 | 56 · +25.42 | +14.80 | 76 / 3 | 25 / 1 |
| OFF | 514 | 38 · -60.14 | 198 · -24.06 | 278 · +119.87 | +35.67 | 171 / 17 | 343 / 21 |

## G. Losing-streak state sizes (v2, FIX 2: his «луз стрик» = losses in a row; the last L base trades CLOSED before the entry are all losses = a stop or a small minus; STATIC on the base path; sizes only: the entered trades' outcomes are not read here; the state itself is built from earlier trades' outcomes, so the sizes are label-adjacent)

| state | trades entering ON | share | 2025 / 2026 | months with ≥ 1 ON entry |
|---|---|---|---|---|
| ≥ 2 losses in a row | 121 | 20 % | 51 / 70 | 16 of 16 |
| ≥ 3 losses in a row | 54 | 9 % | 26 / 28 | 14 of 16 |
| ≥ 4 losses in a row | 26 | 4 % | 15 / 11 | 12 of 16 |
| ≥ 5 losses in a row | 11 | 2 % | 8 / 3 | 6 of 16 |

Longest tail of losses before any entry: 9 (the base's max minuses in a row is 9, measured in F). C5 = ON-L3 ∧ Q ≤ median has ≈ half of the ON-L3 entries by construction (Q is built in R1, not counted here).

## H. The ×1.5-after-cluster lead (the C1 set: ≥ 2 stops in the last 7 d, 101 entries) against month-matched random sets of the same per-month counts (v2, FIX 8; found after the look, leverage 1.5, seen only)

Observed ×1.5 on the set: +0.46 pp a month (leverage 1.5); random same-count month-matched sets (4000 draws, seed 1046): p5 / p50 / p95 = -0.16 / +0.11 / +0.40; P(random ≥ observed) = 0.021. By year: 2025 +0.71 pp a month (76 entries), 2026 +0.35 (25 entries).
