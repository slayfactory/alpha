# TK-1040 pre-run counts (stored rows, no run): K0N + e `x_e25_cn`, 615 trades, 16 months, 290 coins

Base: NET +50.47 % = +3.15 pp a month (16 months) · stops 42 · -65.31 % · small minuses 239 · -29.51 % · wins 334 · +145.29 %

## A. By entry month: n, stops, P&L %

| month | n | stops | P&L % |
|---|---|---|---|
| 2025-08 | 30 | 5 | -2.1 |
| 2025-09 | 41 | 4 | -0.2 |
| 2025-10 | 76 | 7 | -0.0 |
| 2025-11 | 60 | 2 | +10.5 |
| 2025-12 | 40 | 2 | +7.2 |
| 2026-01 | 33 | 4 | +5.2 |
| 2026-02 | 38 | 1 | +4.3 |
| 2026-03 | 30 | 2 | +1.4 |
| 2026-04 | 38 | 3 | +3.6 |
| 2026-05 | 46 | 2 | +8.5 |
| 2026-06 | 44 | 4 | -0.1 |
| 2026-07 | 31 | 2 | +1.9 |
| 2026-08 | 36 | 2 | +1.9 |
| 2026-09 | 31 | 1 | +5.3 |
| 2026-10 | 31 | 1 | +0.0 |
| 2026-11 | 10 | 0 | +3.3 |

## B. Own-record coverage at the monthly refit (prior executed trades of the SAME coin, entered in an earlier month)

| prior trades of the coin | trades | stops among them | Σ % of those trades | share of the 615 | share of the 42 stops |
|---|---|---|---|---|---|
| ≥ 1 | 243 | 18 | +18.09 | 40 % | 43 % |
| ≥ 2 | 122 | 10 | +14.08 | 20 % | 24 % |
| ≥ 3 | 79 | 6 | +11.06 | 13 % | 14 % |

Trades with ≥ 2 prior trades of the coin, by month: 25-08 0/30 · 25-09 1/41 · 25-10 7/76 · 25-11 9/60 · 25-12 7/40 · 26-01 9/33 · 26-02 3/38 · 26-03 11/30 · 26-04 6/38 · 26-05 16/46 · 26-06 8/44 · 26-07 13/31 · 26-08 12/36 · 26-09 8/31 · 26-10 9/31 · 26-11 3/10

## C. Ceilings (never-errs, counted on stored rows; pp a month = Σ % / 16)

- every stop removed, nothing else: +65.31 % = **+4.08 pp a month** (42 stops of 615)
- every losing trade removed: +94.82 % = +5.93 pp a month (not a coin list: a trade-level hindsight)
- hindsight coin pool: drop every coin with a negative net over the 16 months (129 coins, 250 trades = 41 %, stops 34 of 42): +61.19 % = **+3.82 pp a month**
- own-record ceiling, only trades whose coin has ≥ 1 prior trades (what an own-record list can ever touch): every stop removed +1.65 pp a month (18 stops), every loser removed +2.29 pp a month
- own-record ceiling, only trades whose coin has ≥ 2 prior trades (what an own-record list can ever touch): every stop removed +0.81 pp a month (10 stops), every loser removed +1.11 pp a month
- own-record ceiling, only trades whose coin has ≥ 3 prior trades (what an own-record list can ever touch): every stop removed +0.48 pp a month (6 stops), every loser removed +0.65 pp a month
- coins with a stop: 42 for 42 stops; coins traded once 139, ≥ 3 times 76, median 2 trades per coin

## D. The bar: random coin lists, 2000 draws, seed 1040, each month an independent draw (stored rows; first-come knock-on ignored: 11 non-first-come rows exist)

| list = share q of the 290 coins | Δ pp a month p5 / p50 / p95 | trades cut p5 / p50 / p95 | stops cut p5 / p50 / p95 (of 42) | stops cut % ÷ trades cut % p50 |
|---|---|---|---|---|
| 10 % | -0.83 / -0.32 / 0.19 | 46 / 61 / 77 | 1 / 4 / 8 | 0.96 |
| 20 % | -1.31 / -0.64 / 0.06 | 103 / 123 / 143 | 5 / 8 / 13 | 0.95 |
| 30 % | -1.75 / -0.95 / -0.17 | 162 / 185 / 208 | 8 / 13 / 17 | 1.03 |

Trade-matched random lists (per month random coin order until the cut reaches q × n of that month; same Δ axis):

| trade share cut q | Δ pp a month p5 / p50 / p95 | stops cut p5 / p50 / p95 (of 42) |
|---|---|---|
| 10 % | -0.85 / -0.35 / 0.19 | 2 / 4 / 8 |
| 20 % | -1.31 / -0.65 / 0.02 | 5 / 9 / 13 |
| 30 % | -1.72 / -0.94 / -0.18 | 8 / 13 / 17 |

## E. Stop enrichment bar (hypergeometric: 615 trades, 42 stops; a random cut of n trades)

| trades cut | expected stops | p95 of stops cut | enrichment needed (stops cut % ÷ trades cut %) to pass p95 |
|---|---|---|---|
| 62 (10 %) | 4.2 | 7 | 1.90 |
| 123 (20 %) | 8.4 | 13 | 1.67 |
| 184 (30 %) | 12.6 | 17 | 1.43 |

## F. Own stop history (seen rows; descriptive base rate, never a rule)

- trades on a coin that had ALREADY stopped us earlier: 55 of 615, stops among them 0, Σ +16.22 % (expected by the base rate: 3.8 stops); coins with ≥ 2 stops: 0

## G. Tail read (В-293): raw 24 h MAE of the 615 base entries by bucket (`kb/task/TK-1026/data/trades.csv`; MAE = max price in 24 h ÷ entry − 1, a short's rise; Σ = % of the deposit, the engine's own exit)

| raw 24 h MAE | trades | stops | Σ % | stops Σ % | trail wins n · Σ % |
|---|---|---|---|---|---|
| < 2.5  % | 128 | 0 | +44.48 | +0.00 | 49 · +43.83 |
| 2.5 … 6 % | 153 | 15 | +2.00 | -21.68 | 30 · +25.56 |
| 6 … 10 % | 100 | 5 | +4.54 | -8.16 | 18 · +13.48 |
| 10 … 20 % | 106 | 12 | -1.81 | -18.30 | 15 · +16.69 |
| 20 … 30 % | 63 | 6 | -4.92 | -11.87 | 11 · +6.12 |
| 30 … ∞ % | 65 | 4 | +6.18 | -5.29 | 9 · +9.93 |

(buckets sum to 615). Trades with raw MAE ≥ 30 %: 65 on 57 coins, stops 4, Σ +6.18 %; the five coins with most such trades: PIPPINUSDT 3, BSBUSDT 3, FHEUSDT 2, LABUSDT 2, UBUSDT 2.
