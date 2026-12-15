# TK-1107 Wave 1A — ST-C5 (liquidation prints as an exit for the 10 % stop's tail) and W-17 (liquidation half)

Seen data (the 9 hard stops of the stop-10 % cell on 16 months) and RIVERUSDT 10.12 (the 27 days, seen, used up). Vendor prints known at E (event_time). Money in % of the deposit; pp a month = Σ / 16 over the 16 seen months. Labels: **m** measured on stored rows, **mod** model (loss at an earlier exit scaled from the trade's own base loss).

The stop-10 % cell turns the 42 base stops into 42 stored outcomes (TK-1024 file; 12 more changed rows are trades the cell lost and are left out); matched to stored base rows 42; tail (cell kind stop) 10 = 9 + RIVERUSDT 1. Σ of the tail's cell outcomes: -50.20 pp (16 months, 9 trades).

## 1. The ten coin-days (m)

| trade | 10 % cell pp | base pp | min to −2.5 % | to −5 % | to −6 % | to −10 % (the stop) | BUY prints n · $ (shorts liquidated) entry→stop | SELL prints n · $ | first BUY print, min after entry | first BUY print, min before the stop | hour files missing / empty in the span |
|---|---|---|---|---|---|---|---|---|---|---|---|
| XNYUSDT 2025-08-22 | -5.03 | -1.42 | 15.9 | 124.8 | 281.3 | 297.4 | 48 · 26,443 | 64 · 53,837 | 83.9 | 213.5 | 2 / 0 |
| HOLOUSDT 2025-09-13 | -5.05 | -1.30 | 28.1 | 92.9 | 519.8 | 611.3 | 59 · 25,137 | 91 · 171,997 | 80.4 | 530.9 | 4 / 0 |
| TURBOUSDT 2025-10-13 | -5.05 | -1.27 | 132.9 | 494.5 | 774.0 | 1132.9 | 24 · 31,336 | 15 · 14,202 | 293.9 | 839.0 | 11 / 0 |
| SQDUSDT 2025-11-29 | -10.25 | -2.65 | 94.3 | 352.3 | 353.1 | 367.5 | 0 · 0 | 0 · 0 | — | — | 7 / 0 |
| CYSUSDT 2026-01-02 | -4.98 | -1.36 | 0.9 | 6.5 | 7.0 | 272.8 | 31 · 4,611 | 1 · 605 | 1.2 | 271.6 | 0 / 0 |
| HUSDT 2026-01-15 | -5.14 | -1.30 | 6.0 | 130.2 | 131.9 | 167.2 | 1 · 1,405 | 1 · 39 | 40.3 | 126.9 | 3 / 0 |
| SPACEUSDT 2026-03-07 | -5.03 | -1.23 | 0.1 | 11.6 | 11.8 | 228.2 | 13 · 2,401 | 14 · 16,569 | 54.4 | 173.9 | 1 / 0 |
| VELVETUSDT 2026-06-20 | -4.91 | -1.16 | 39.7 | 110.0 | 129.8 | 277.9 | 31 · 17,231 | 6 · 662 | 110.6 | 167.2 | 2 / 0 |
| TUTUSDT 2026-08-16 | -4.76 | -1.30 | 9.2 | 276.4 | 304.2 | 410.1 | 22 · 6,348 | 9 · 5,933 | 74.5 | 335.6 | 1 / 0 |
| RIVERUSDT 2026-12-10 (27 days) | -10.15 | -2.62 | 9.2 | 80.8 | 85.8 | 176.5 | 21 · 13,609 | 15 · 14,305 | 18.6 | 157.9 | 0 / 0 |

Tail trades with at least one BUY print between the entry and the stop: **9 of 10** (m); hour files missing in their spans: 31, empty: 0.

## 2. The rule on the changed stops: at the moment the price is X % above the fill, exit if a BUY print has been seen since the entry; against the price twin (exit at X % on every trade that gets there) (mod)

Δ per trade = (pp of an exit at the first print ≥ t_X + 4 ms) − (the 10 % cell's own outcome); the exit loss = the trade's base loss × (adverse at the exit + 0.12) / (adverse at the base exit + 0.12) (the base loss is the same trade's 2.5 % stop). The cell outcomes of the recovered trades are the TK-1024 file's `cell_pct` (their cell rows are not stored): no re-timing of later entries.

| X: adverse move | price twin: trades that reach X (of them tail) | twin Σ pp a month | of it tail trades | of it recovered trades | flagged by a BUY print (of them tail) | flagged Σ pp a month | of it tail | of it recovered |
|---|---|---|---|---|---|---|---|---|
| 2.5 % | 43 (10 tail) | -1.22 | +2.32 | -3.54 | 0 (0 tail) | +0.00 | +0.00 | +0.00 |
| 4 % | 26 (10 tail) | -0.43 | +1.87 | -2.30 | 8 (4 tail) | -0.02 | +0.54 | -0.56 |
| 5 % | 21 (10 tail) | -0.44 | +1.55 | -1.98 | 10 (7 tail) | +0.42 | +0.93 | -0.51 |
| 6 % | 15 (10 tail) | +0.27 | +1.24 | -0.97 | 9 (8 tail) | +0.66 | +0.86 | -0.20 |
| 8 % | 12 (10 tail) | +0.06 | +0.61 | -0.55 | 9 (9 tail) | +0.49 | +0.49 | +0.00 |

The plan's «bound 3.14» is the whole tail at an exit at zero loss. The most a rule that acts only after the trade is X % adverse can save on the 9 tail trades (exit at X on all of them, none flagged wrongly): X 2.5 % **+2.33**; X 4 % **+1.86**; X 5 % **+1.56**; X 6 % **+1.25**; X 8 % **+0.63** pp a month (mod; the critic's ≈ 1.73 at 2.5 %, here the 9 trades' own base losses scale it).

### 2.1 The flagged set at X = 2.5 and 6 %: who is flagged (m / mod)

X 2.5 %: flagged 0 of 43 trades that reach X; tail flagged 0 of 10; recovered flagged 0 of 33. Flag rate tail 0 % against recovered 0 %.

X 6 %: flagged 9 of 15 trades that reach X; tail flagged 8 of 10; recovered flagged 1 of 5. Flag rate tail 80 % against recovered 20 %.

## 3. W-17 liquidation half — do not take the +4R profit of the far part while long liquidations run (mod, seen)

Take keys of the +4R far part (model labels, 16 months): 140; **covered** (every vendor hour file of the 10 minutes before the touch exists): 87; the SELL-side (long liquidations) notional of the coin in the 10 minutes before the touch is read from the vendor hours (hour files missing for 53 keys: left out). Δ of «hold instead of take» = far share × (the no-take end − the take) per key (mod); the engine rows beside = p10h0 − p10k4 per key (m).

| flag (liquidation run before the touch) | keys flagged | hold instead of take, engine rows: pp a month pooled / 2025 / 2026 | same, model | price twin (same count) | twin keys | twin: engine rows pp a month |
|---|---|---|---|---|---|---|
| SELL ≥ $1,000 | 62 | -0.46 / +1.29 / -1.26 | -0.53 | fall in the last 10 min ≥ 1.61 % | 62 | -0.24 / +1.58 / -1.06 |
| SELL ≥ $10,000 | 28 | -0.08 / +0.28 / -0.24 | -0.14 | fall in the last 10 min ≥ 3.60 % | 28 | +0.04 / +1.80 / -0.76 |
| SELL ≥ $100,000 | 0 | +0.00 / +0.00 / +0.00 | +0.00 | fall in the last 10 min ≥ 1000000000.00 % | 0 | +0.00 / +0.00 / +0.00 |

Plain: hold on every take key (no take = p10h0 for these keys) -0.45 pp a month; hindsight bound (hold only where holding wins) +1.39 (m). Months of the flagged keys (SELL ≥ $10 000): 2025-08, 2025-09, 2025-10, 2025-12, 2026-01, 2026-02, 2026-03, 2026-05, 2026-06, 2026-07, 2026-08, 2026-09, 2026-10.

