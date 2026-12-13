# TK-1044 R3: BT passes (engine; seen only; position = deposit, no leverage; % of the deposit; pp a month = Σ / 16, 2025 / 5, 2026 / 11; fee Bybit VIP 3 maker 1,4 / taker 3,5 bps, delay 4 ms)

## Fire counts and the gate's victims (R1 print)

| year | setups | BT1 fires | BT2 fires | BT1 rows with t + 4 ms ≥ the stored base exit (what the TK-951 anchor gate would drop; upper bound) |
|---|---|---|---|---|
| 2025 | 247 | 187 | 61 | 16 |
| 2026 | 368 | 271 | 102 | 29 |

## Engine counters `xe` per pass and year (G4; [no row, before entry, after anchor exit, no print, entered]; raw window sums)

| cell | 2025 | 2026 |
|---|---|---|
| bt0 | [28, 0, 0, 0, 287] | [6, 0, 0, 0, 464] |
| bt1 | [218, 3, 0, 0, 215] | [313, 4, 0, 0, 334] |
| bt2 | [454, 2, 0, 0, 68] | [620, 2, 0, 0, 125] |
| btd1 | [223, 1, 0, 6, 211] | [321, 3, 0, 7, 328] |
| btg1 | [221, 3, 18, 0, 197] | [316, 4, 36, 0, 298] |

## Cells (engine, first-come trades, entries ≤ 13.11.2026)

| cell | trades | NET pp a month | 2025 pp | 2026 pp | перехай days | DD % ($) | WR % | monthly Sharpe | stops n · % | small minuses n · % | wins n · % | max stops / minuses in a row |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| x_e25_cn | 615 | +3.15 | +3.05 | +3.20 | 49 | 7.98 ($39.9) | 54.3 | 3.12 | 42 · -65.31 | 239 · -29.51 | 334 · +145.29 | 2 / 9 |
| cmp_e20 | 615 | +3.55 | +2.58 | +3.99 | 108 | 16.38 ($81.9) | 60.5 | 2.25 | 42 · -111.89 | 201 · -23.47 | 372 · +192.14 | 2 / 5 |
| bt0 | 615 | +4.68 | +3.80 | +5.09 | 99 | 13.07 ($65.4) | 66.3 | 3.16 | 42 · -111.37 | 165 · -16.94 | 408 · +203.27 | 2 / 5 |
| bt1 | 452 | +2.61 | +3.76 | +2.08 | 79 | 10.21 ($51.1) | 58.8 | 1.53 | 23 · -62.87 | 163 · -57.02 | 266 · +161.61 | 2 / 5 |
| bt2 | 160 | +1.81 | +2.26 | +1.60 | 60 | 7.37 ($36.8) | 65.0 | 2.20 | 8 · -23.39 | 48 · -10.81 | 104 · +63.12 | 1 / 4 |
| btd1 | 444 | +4.03 | +2.86 | +4.56 | 67 | 10.21 ($51.1) | 61.9 | 2.45 | 24 · -66.11 | 145 · -38.06 | 275 · +168.60 | 2 / 4 |
| btg1 | 406 | +1.30 | +2.90 | +0.58 | 142 | 8.96 ($44.8) | 54.4 | 0.93 | 23 · -63.02 | 162 · -53.34 | 221 · +137.21 | 2 / 6 |

G0 (the traded base): the engine control `x_e25_cn` of this pass reproduces the stored rows row by row (sig, ent, ext, pct to 1e-6): 615 of 615 rows; engine first-come trades 615.


G4: BT0 enters 615 first-come trades (the base line without `e2`: 615; the traded base: 615); setups with a BT0 trade: 615 of 615.

## BT1 against the comparator without `e2` (Δ = NET(BT1) − NET(comparator), pp a month)

- Δobs pooled **-0.94** (2025 +1.19, 2026 -1.91); the BT null (BT0 − comparator − Σ of a random same-count set of BT0's trades, 2000 draws) pooled p5 / p50 / p95 -1.07 / -0.08 / +0.95; 2025 +0.30 / +2.37; 2026 -0.29 / +0.90.
- Decomposition of Δ(BT − BT0): skipped part [− Σ % of BT0's trades on the 157 setups with no fire] +1.16 + kept part [Σ (BT − BT0) paired, 458 setups] -3.24 (7-day block 95 % CI -4.75 … -1.80); the entry-style part Δ(BT0 − comparator) +1.14.
- Fill gap: Σ over the 458 fired rows of (stale last-before fill − `fill_next` fill) = -1.74 pp a month (the gain the stale rule would have given): **not fill-sensitive**; P(null ≥ Δobs) 0.922.
- Label (seen only — rows read 4×, no unseen day): **not distinguishable (sees ≥ 1.03 pp a month)** · not fill-sensitive.

## BT2 against the comparator without `e2` (Δ = NET(BT2) − NET(comparator), pp a month)

- Δobs pooled **-1.74** (2025 -0.32, 2026 -2.39); the BT null (BT0 − comparator − Σ of a random same-count set of BT0's trades, 2000 draws) pooled p5 / p50 / p95 -3.37 / -2.37 / -1.39; 2025 -1.86 / +0.21; 2026 -2.60 / -1.50.
- Decomposition of Δ(BT − BT0): skipped part [− Σ % of BT0's trades on the 452 setups with no fire] -2.49 + kept part [Σ (BT − BT0) paired, 163 setups] -0.39 (7-day block 95 % CI -0.87 … +0.09); the entry-style part Δ(BT0 − comparator) +1.14.
- Fill gap: Σ over the 163 fired rows of (stale last-before fill − `fill_next` fill) = -0.54 pp a month (the gain the stale rule would have given): **not fill-sensitive**; P(null ≥ Δobs) 0.151.
- Label (seen only — rows read 4×, no unseen day): **not distinguishable (sees ≥ 0.98 pp a month)** · not fill-sensitive.

BT-D1 (delays permuted inside the month, no burst condition): NET +4.03 pp a month; BT1 − BT-D1 = -1.42 (2025 +0.90, 2026 -2.48) = the part owed to the burst timing and not to waiting at all (control, no label).
BTg1 (the gated TK-951 form, info): NET +1.30, trades 406; BT1 − BTg1 = +1.30 pp a month (is the burst worth it on the setups our limit already paid out on).
BT0 (market entry AT the base entry): NET +4.68; the comparator (base without `e2`) +3.55; the traded base +3.15.

## Paired decomposition by money component (matched setups; Σ % of the deposit over the matched trades and pp a month; entry price gap for a SHORT: positive = a higher sell = better for us)

| pair (A − B) | matched | Σ Δ NET % | Σ Δ gross % | Σ Δ fees % | Σ Δ funding % | mean entry-price gap bps | pp a month |
|---|---|---|---|---|---|---|---|
| bt0 − cmp_e20 | 615 | +18.18 | +18.09 | -0.02 | +0.07 | +4.71 | +1.14 |
| bt1 − bt0 | 452 | -50.54 | -50.50 | +0.04 | -0.00 | -17.33 | -3.16 |
| bt1 − btd1 | 441 | -24.24 | -24.24 | -0.01 | -0.00 | -2.61 | -1.51 |
| btg1 − bt1 | 406 | -23.14 | -23.03 | +0.05 | -0.07 | -6.23 | -1.45 |
| cmp_e20 − x_e25_cn | 615 | +6.31 | +14.45 | +8.02 | -0.12 | +0.00 | +0.39 |

## Money line against the traded base `x_e25_cn` (descriptive, no label, not a trial)

| cell | pp a month | Δ vs the traded base pp | перехай | DD % | monthly Sharpe | months ≥ 0 | worst month |
|---|---|---|---|---|---|---|---|
| x_e25_cn | +3.15 | +0.00 | 49 | 7.98 | 3.12 | 12 of 16 | -2.1 |
| cmp_e20 | +3.55 | +0.39 | 108 | 16.38 | 2.25 | 11 of 16 | -7.7 |
| bt0 | +4.68 | +1.53 | 99 | 13.07 | 3.16 | 15 of 16 | -6.5 |
| bt1 | +2.61 | -0.55 | 79 | 10.21 | 1.53 | 12 of 16 | -7.3 |
| bt2 | +1.81 | -1.35 | 60 | 7.37 | 2.20 | 11 of 16 | -4.8 |
| btg1 | +1.30 | -1.85 | 142 | 8.96 | 0.93 | 10 of 16 | -7.7 |

## В-299 robustness block (entry month; exit-day axis for перехай / DD)

| measure | base | cmp_e20 | bt0 | bt1 | bt2 |
|---|---|---|---|---|---|
| pp a month, 16 months | +3.15 | +3.55 | +4.68 | +2.61 | +1.81 |
| months ≥ 0 (of 16) | 12 | 11 | 15 | 12 | 11 |
| months beating the base (of 16) | — | 10 | 14 | 8 | 5 |
| worst month | -2.1 (2025-08) | -7.7 (2025-08) | -6.5 (2025-08) | -7.3 (2025-08) | -4.8 (2026-06) |
| worst 3-month window | -2.4 (2025-08..2025-10) | -10.8 (2025-08..2025-10) | -5.9 (2025-08..2025-10) | +1.9 (2026-02..2026-04) | +1.8 (2026-04..2026-06) |
| перехай, days (max without a new equity high, exit-day axis) | 49 | 108 | 99 | 79 | 60 |
| max DD % (daily, exit day) | 8.0 | 16.4 | 13.1 | 10.2 | 7.4 |
| recovery after the max DD, days | 25 | 37 | 28 | 61 | 36 |
| monthly mean / std, pp | +3.15 / 3.51 | +3.55 / 5.46 | +4.68 / 5.13 | +2.61 / 5.91 | +1.81 / 2.85 |
| monthly Sharpe | 3.12 | 2.25 | 3.16 | 1.53 | 2.20 |
| without the top 5 trades, pp a month | +2.27 | +2.62 | +3.75 | +1.70 | +1.02 |
| without the top 10 trades | +1.66 | +1.95 | +3.08 | +0.92 | +0.49 |
| without the top 5 coins | +2.19 | +2.43 | +3.47 | +1.41 | +0.89 |

Each quarter separately (P&L % / n / stops):

| quarter | base | cmp_e20 | bt0 | bt1 | bt2 |
|---|---|---|---|---|---|
| Q3-25 (Aug-Sep) | -2.4 / 71 / 9 | -8.7 / 71 / 9 | -6.3 / 71 / 9 | -6.8 / 51 / 5 | +3.3 / 19 / 1 |
| Q4-25 | +17.6 / 176 / 11 | +21.6 / 176 / 11 | +25.3 / 176 / 11 | +25.6 / 133 / 4 | +8.0 / 40 / 3 |
| Q1-26 | +10.9 / 101 / 7 | +11.7 / 101 / 7 | +15.3 / 101 / 7 | +4.3 / 72 / 4 | +5.9 / 32 / 1 |
| Q2-26 | +11.9 / 128 / 9 | +15.8 / 128 / 9 | +19.1 / 128 / 9 | +5.7 / 99 / 7 | +1.8 / 36 / 2 |
| Q3-26 | +9.1 / 98 / 5 | +10.5 / 98 / 5 | +13.9 / 98 / 5 | +8.1 / 70 / 3 | +8.2 / 25 / 1 |
| Q4-26 (Oct-Nov 13) | +3.3 / 41 / 1 | +5.9 / 41 / 1 | +7.7 / 41 / 1 | +4.9 / 27 / 0 | +1.8 / 8 / 0 |

**bt1: by entry month** (P&L % of the deposit, position = deposit; n; stops n; small minuses n; max DD inside the month on that month's trades by exit time)

| month | P&L % | Δ vs base | WR % | n | stops n | small minuses n | max DD in month % |
|---|---|---|---|---|---|---|---|
| 2025-08 | -7.3 | -5.19 | 35 | 23 | 3 | 12 | 7.4 |
| 2025-09 | +0.5 | +0.72 | 61 | 28 | 2 | 9 | 3.5 |
| 2025-10 | +13.5 | +13.53 | 71 | 56 | 2 | 14 | 3.6 |
| 2025-11 | +10.9 | +0.49 | 64 | 44 | 0 | 16 | 2.9 |
| 2025-12 | +1.2 | -5.99 | 52 | 33 | 2 | 14 | 2.6 |
| 2026-01 | +2.1 | -3.15 | 56 | 25 | 2 | 9 | 2.6 |
| 2026-02 | +1.2 | -3.11 | 48 | 27 | 1 | 13 | 4.6 |
| 2026-03 | +1.0 | -0.33 | 60 | 20 | 1 | 7 | 3.0 |
| 2026-04 | -0.3 | -3.85 | 63 | 30 | 3 | 8 | 5.5 |
| 2026-05 | +12.7 | +4.23 | 61 | 36 | 0 | 14 | 1.0 |
| 2026-06 | -6.8 | -6.64 | 58 | 33 | 4 | 10 | 10.5 |
| 2026-07 | +5.2 | +3.29 | 58 | 24 | 1 | 9 | 3.4 |
| 2026-08 | +3.8 | +1.90 | 68 | 25 | 1 | 7 | 2.9 |
| 2026-09 | -0.9 | -6.18 | 57 | 21 | 1 | 8 | 4.3 |
| 2026-10 | +0.6 | +0.54 | 43 | 21 | 0 | 12 | 2.6 |
| 2026-11 | +4.3 | +0.98 | 83 | 6 | 0 | 1 | 0.3 |

**bt2: by entry month** (P&L % of the deposit, position = deposit; n; stops n; small minuses n; max DD inside the month on that month's trades by exit time)

| month | P&L % | Δ vs base | WR % | n | stops n | small minuses n | max DD in month % |
|---|---|---|---|---|---|---|---|
| 2025-08 | -0.6 | +1.51 | 50 | 10 | 1 | 4 | 2.5 |
| 2025-09 | +3.9 | +4.17 | 67 | 9 | 0 | 3 | 0.3 |
| 2025-10 | +4.9 | +4.87 | 88 | 17 | 1 | 1 | 2.6 |
| 2025-11 | +5.0 | -5.45 | 75 | 12 | 0 | 3 | 0.6 |
| 2025-12 | -1.9 | -9.07 | 55 | 11 | 2 | 3 | 3.9 |
| 2026-01 | +2.9 | -2.32 | 67 | 6 | 0 | 2 | 0.1 |
| 2026-02 | +3.8 | -0.44 | 46 | 13 | 0 | 7 | 0.7 |
| 2026-03 | -0.9 | -2.24 | 62 | 13 | 1 | 4 | 3.7 |
| 2026-04 | +1.3 | -2.25 | 73 | 11 | 1 | 2 | 2.7 |
| 2026-05 | +5.3 | -3.19 | 60 | 15 | 0 | 6 | 0.6 |
| 2026-06 | -4.8 | -4.71 | 60 | 10 | 1 | 3 | 7.4 |
| 2026-07 | +3.1 | +1.26 | 60 | 10 | 1 | 3 | 2.8 |
| 2026-08 | +3.6 | +1.71 | 80 | 10 | 0 | 2 | 0.4 |
| 2026-09 | +1.4 | -3.89 | 80 | 5 | 0 | 1 | 0.0 |
| 2026-10 | -0.2 | -0.22 | 33 | 6 | 0 | 4 | 0.7 |
| 2026-11 | +2.0 | -1.28 | 100 | 2 | 0 | 0 | 0.0 |

