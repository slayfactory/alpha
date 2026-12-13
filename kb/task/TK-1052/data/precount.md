# TK-1052 pre-run counts (stored rows, no run, no tick read): the no-burst-in-60-s set of TK-1044 BT1 as an exit lever

Base `x_e25_cn` (K0N + e, stop 2,5 %), 615 trades, 16 months; money = % of the deposit, position = deposit, no leverage; pp a month = Σ / 16 (2025 / 5, 2026 / 11). Burst cut = B2 of TK-1044 `cuts.json` = 3.0956 (top 30 % of BURST(D)).

## A. Sets by BT1 fire flag (fire = a seller burst ≥ the B2 cut at some print in (D, D + 60 s]); base outcomes, n · Σ % of the deposit

| set | n | stops n · % | small minuses n · % | wins n · % | NET % | pp a month |
|---|---|---|---|---|---|---|
| all 615 (base) | 615 | 42 · -65.31 | 239 · -29.51 | 334 · +145.29 | +50.47 | +3.15 |
| no-burst (fire = 0) | 157 | 18 · -25.85 | 82 · -9.45 | 57 · +20.38 | -14.92 | -0.93 |
| fired (fire = 1) | 458 | 24 · -39.46 | 157 · -20.06 | 277 · +124.91 | +65.39 | +4.09 |
| no-burst 2025 | 60 | 10 · -15.52 | 33 · -4.08 | 17 · +5.83 | -13.76 | -0.86 |
| no-burst 2026 | 97 | 8 · -10.33 | 49 · -5.38 | 40 · +14.55 | -1.16 | -0.07 |

Stop enrichment of the no-burst set: stops 18 of 157 = 11.5 % vs 6.8 % of all = 1.68×; the set holds 25.5 % of the trades, 42.9 % of the stops, 39.6 % of the stop money.

BURST(D) ≥ cut: 185 rows, of which fire = 1: 184; BURST(D) < cut: 430 rows, of which fire = 0 (the no-burst set): 156 (the burst already at D covers the set's complement mostly; the lever reads «no acceleration AFTER D» only on the low-BURST(D) rows).

## B. Which trades are still open at D + N (a market exit at D + N exists only for them); N = 30 / 60 / 120 s; classes of the BASE outcome; the reachable-set test: stop share of the open no-burst set vs the open fired set (Fisher exact, one-sided: no-burst higher)

| N s | open all | open no-burst | stops | small minuses | wins | Σ base % of the open no-burst | mean per trade % | stops share no-burst-open | stops share fired-open | stops share all-open | enrichment vs fired-open | Fisher p |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 30 | 332 | 144 | 17 · -24.62 | 63 · -6.42 | 64 · +26.56 | -4.48 | -0.031 | 11.8 % | 12.2 % (188 open, Σ +18.54) | 12.0 % | 0.96× vs fired-open, 0.98× vs all-open (the action null) | 0.61 |
| 60 | 280 | 111 | 15 · -21.97 | 49 · -4.80 | 47 · +19.27 | -7.51 | -0.068 | 13.5 % | 14.2 % (169 open, Σ +9.20) | 13.9 % | 0.95× vs fired-open, 0.97× vs all-open (the action null) | 0.63 |
| 120 | 227 | не посчитано (BT1 flags only to 60 s; R1) | | | | | | | | | | |

Open no-burst set NB(N) by year (2025 / 2026; the «мало сделок» rule is < 20 affected setups a year): N = 30: 59 / 85, stops 9 / 8; N = 60: 48 / 63, stops 9 / 6; N = 120: не посчитано (flags only to 60 s; R1)

**Split by BURST(D) (critic FIX 7): the tape inside low-BURST(D) is the set the lever acts on; the high-BURST(D) rows fire at the first print, so those still open at D + N are the stop-richest group.** Open at D + N, base classes:

| N s | group | n | stops | stop share | Σ base % | ratio vs the other low-BURST(D) group |
|---|---|---|---|---|---|---|
| 30 | low-BURST(D), no burst by D + N | 143 | 17 | 11.9 % | -4.33 | 1.55× |
| 30 | low-BURST(D), burst AFTER D (fired-after-D) | 104 | 8 | 7.7 % | +13.36 |  |
| 30 | high-BURST(D), fired at the break, still open | 84 | 15 | 17.9 % | +5.18 |  |
| 60 | low-BURST(D), no burst by D + N | 110 | 15 | 13.6 % | -7.36 | 1.45× |
| 60 | low-BURST(D), burst AFTER D (fired-after-D) | 96 | 9 | 9.4 % | +9.66 |  |
| 60 | high-BURST(D), fired at the break, still open | 73 | 15 | 20.5 % | -0.46 |  |

Reading: against ALL open trades (the action: a random exit) the no-burst set is ≈ 0,97× (N = 60); inside low-BURST(D) (the tape) it is 1,45× (N = 60) / 1,55× (N = 30). Both are true, they answer different questions: the high-BURST(D) open rows are just as stop-rich, so the action null does not see the tape's information.

All base trades open at D + 120 s: 227, Σ base -3.87 % = -0.24 pp a month; the trades closed within 120 s: 388, Σ +54.34 % (where the base money is made). Never-errs oracle on the stops open at D + 60 s (exit at 0 only the stops): +21.97 % = +1.37 pp a month.

0-price proxy (NOT a ceiling or a bound; critic FIX 2): an exit at the ENTRY price (0 %, fee ignored) of every open no-burst trade changes NET by −Σ base % of the open no-burst set (column above), pp a month = that / 16; the D + N price can move the real exit either way (wins keep part of the gain, stops under water lose part of the saving), the run reads it.

## C. The open no-burst set at N = 60: long wins vs stops (base outcome)

| class | n | Σ % | mean % | median hold min (hold ≥ 10 min n) |
|---|---|---|---|---|
| stops | 15 | -21.97 | -1.465 | 11.4 (10) |
| small minuses | 49 | -4.80 | -0.098 | 4.9 (17) |
| wins | 47 | +19.27 | +0.410 | 4.6 (14) |

Wins of the open no-burst set by size (% of deposit): 0–0.2: n 23 Σ +2.24 · 0.2–0.5: n 12 Σ +3.83 · 0.5–1.0: n 6 Σ +4.95 · 1.0–99: n 6 Σ +8.25

Long wins named: base wins with hold ≥ 10 min = 38 (Σ +17.24), of them in the open no-burst set (N = 60): 14 (Σ +4.64); top 20 base wins (Σ +39.71) in the open no-burst set: 2 (Σ +3.23); largest win in the set +1.63 %.

Stops of the open no-burst set (N = 60), hold s: 101, 226, 340, 362, 550, 634, 651, 682, 715, 888, 941, 1279, 2008, 2024, 5657; stops in the no-burst set that end before 60 s: 3 (not reachable by an exit at D + 60 s).

## D. Open no-burst set by month (N = 60): the 0-price proxy −Σ base % (an exit at the entry price), pp a month = Σ / 16

| month | open no-burst n | stops | Σ base % | proxy % |
|---|---|---|---|---|
| 2025-08 | 4 | 1 | -0.37 | +0.37 |
| 2025-09 | 11 | 2 | -2.85 | +2.85 |
| 2025-10 | 17 | 4 | -6.82 | +6.82 |
| 2025-11 | 11 | 2 | -3.78 | +3.78 |
| 2025-12 | 5 | 0 | +2.95 | -2.95 |
| 2026-01 | 7 | 1 | +1.03 | -1.03 |
| 2026-02 | 6 | 0 | +2.18 | -2.18 |
| 2026-03 | 6 | 0 | +0.12 | -0.12 |
| 2026-04 | 4 | 0 | +2.55 | -2.55 |
| 2026-05 | 8 | 2 | -1.25 | +1.25 |
| 2026-06 | 5 | 0 | +0.10 | -0.10 |
| 2026-07 | 4 | 1 | -0.96 | +0.96 |
| 2026-08 | 7 | 1 | -1.51 | +1.51 |
| 2026-09 | 9 | 0 | +2.60 | -2.60 |
| 2026-10 | 5 | 1 | -1.59 | +1.59 |
| 2026-11 | 2 | 0 | +0.11 | -0.11 |

Months with proxy ≥ 0: 8 of 16; worst month -2.95 %; best month +6.82 %; worst 3 consecutive -6.15 %; by quarter of the entry: 2025Q3: +3.22; 2025Q4: +7.65; 2026Q1: -3.32; 2026Q2: -1.39; 2026Q3: -0.13; 2026Q4: +1.48

Proxy by year (critic FIX 2): 2025 +10.87 % (5 months; Sep–Nov alone +13.45 %), 2026 -3.36 % (11 months); pooled +7.51 % = +0.47 pp a month. At the proxy H1 already fails «Δ > 0 in both years».

Proxy without its 3 largest stops: +0.97 % (the 3 largest stops carry +6.54 %); by coin: 89 coins, the 3 coins with the most stop money: SQDUSDT +2.72, ZECUSDT +2.54, EVAAUSDT +1.44

## E. MFE / MAE (МПП / МПУ, В-293): no-burst vs fired vs all; % of the entry fill, a short: MAE = max rise, MFE = max fall; own life (the exit rules on, censored at the 2,5 % stop) and raw 24 h (no stop, no take; trades with a full 24 h window)

| set | n | own MAE mean | own MFE mean | MAE ≥ 1 % share | MFE ≥ 1 % share | 24 h MAE mean | 24 h MFE mean | MFE / MAE 24 h | 24 h MAE ≥ 6 % share | 24 h MFE ≥ 6 % share |
|---|---|---|---|---|---|---|---|---|---|---|
| no-burst | 157 | 0.85 | 0.63 | 32 % | 19 % | 15.6 | 10.7 | 0.69 | 61 % | 62 % |
| fired | 458 | 0.50 | 1.00 | 15 % | 35 % | 13.4 | 11.0 | 0.82 | 52 % | 71 % |
| all | 615 | 0.59 | 0.91 | 19 % | 31 % | 13.9 | 10.9 | 0.78 | 54 % | 69 % |
| open no-burst N=60 | 111 | 1.05 | 0.73 | 42 % | 25 % | 13.3 | 9.9 | 0.75 | 56 % | 56 % |

Own-life MAE of the 18-class stops is the stop itself (≥ 2,5 % by construction); the open no-burst stops: MAE mean 2.57 %, MFE mean before the stop 0.09 % (a stop that first went ≥ 1 % into profit: 0 of 15); open no-burst wins: MAE mean 0.83 %, MFE mean 1.32 %; wins whose own-life MAE ≥ 1 % (an exit at the entry price at a dip would have cut them): 14 of 47.

## F. Forward sample size (how many affected setups the unseen days will give)

Open no-burst setups (N = 60): 111 in 16 months = 6.9 a month (0.23 a day), stops among them 0.94 a month. Months to reach n affected setups: 20 → 2.9, 30 → 4.3, 60 → 8.6; months to reach 10 / 20 affected stops: 11 / 21. RULEBOOK §4 «мало сделок» = < 20 affected setups a year: the forward read is a tally, not a bar, for the first months.

## G. Seen-data blindness of the bar (guess): random-removal null of the same count on the base rows, 2000 draws, month-stratified, Δ = −Σ base % of the removed set (the 0-price proxy form), p5 / p50 / p95 pp a month

Observed 0-price proxy +0.47 pp a month (the open no-burst set, N = 60); null of random open trades with the same monthly counts: p5 -0.67 · p50 -0.04 · p95 +0.65; share of draws ≥ observed: 0.112. The proxy is an exit at 0 %, NOT an upper bound: the D + N price can move it either way; it is not a result.

