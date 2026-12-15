# Breakout (`П-42`) development plan — vessel SIZE and COUNT of trades (TK-1107, part 4 of 4)

Owner words, 15.12.2026, verbatim: «нужен большой обоснованный план с множеством гипотез на основе сообщающихся сосудов» · «основная аксиома - скорость» · «в среднем вообще нахуй забудь слово». And, for planning itself (В-323): «скорость есть на любом этапе. ну кроме планирования. планирование и так недолгий процесс».

What this part owns: the vessel **SIZE** (what the deposit can carry: order size, depth cost, the fill line) and the **COUNT** of trades that feeds the three flows (signals, coins, hours, levels, skips, pauses, the stability of months). Stops, small minuses and wins are the other three parts (`plan-stops.md`, `plan-small-minuses.md`, `plan-wins.md`); a row here that moves them says so in its «price» field. The plan is guidance, not a gate (В-282): no row below is closed, every counted «no money» names the part that works.

Frame (VESSELS §1): month % = wins n × W − small minuses n × S − stops n × L; size multiplies the three; COUNT is the n of all three at once.

## 0. How to read, and the counts made for this plan

**Units (RULEBOOK §5).** % of the whole deposit, position = deposit, no leverage (В-274), simple returns; the deposit is 500 $ unless a row says otherwise; fee Bybit VIP 3 maker 1.4 / taker 3.5 bps a leg, delay 4 ms, engine fills (the fill line is named every time). `K0N + e` = the base (R2 rules, night skip N, entry zone e 0.25 %, stop 2.5 %); `K5N + e` = the base plus the overheated-coin skip H3 + `fu`. «E» = the engine line, «E+Δ» = our order at zero delay and no impact (TK-989; the true line is at or below it, so a rung is called «at most»), «B» = the order-book replay (TK-989: wrong at the top part), «P» = the TK-984 depth-sized primary line.

**Labels.** «измерено» = a count on stored rows (made here, or quoted with its card); «модель» = arithmetic over stored numbers or a resampling; «догадка» = a reason with no count; «не посчитано» = no count exists, the row says what it would take. **Seen data only**: every number below was read on the 17 months 01.08.2025–10.12.2026 (the last 27 days were unseen for the rule choice, not for the rows); nothing is pre-registered; hour / weekday / group cells are «found after the look» and carry their scan luck.

**Counts made for this plan** (local, on the PC, stored rows, one python process each, every count < 1 s, python 3.11.9 stdlib; one-off scripts, not kept in the branch — the scope of this brief is two files; each rule is written in one line so any re-run is mechanical; if the critic wants the code it goes to `tools/p42/tk1107/`). Input of every count: `kb/task/TK-1003/data/rows.csv` (1 202 rows: cell K0N 650, K5N 552; columns `sym sig ent ext day kind cl pnl pct fc hold_min liq30 vol30 age pre1 pre4 pre24 rng24 pos24 fund_bps beta30`), «first-come» = `fc = 1` (the engine's one-position-at-a-time trades); `pct` = the trade result in % of the deposit; month = entry day UTC.

| id | what | rows used | rule in one line | gate / result |
|---|---|---|---|---|
| C1 | K0N months, classes, totals | K0N fc = 1: 639 of 650 | group by month and class `cl` (stop / small / win) | gate PASS: 639 trades, 46 / 251 / 342, Σ +45.11 %, and all 17 months of `kb/task/TK-1001/data/month.csv` (17 rows) equal to 0.01 |
| C2 | K5N the same | K5N fc = 1: 545 of 552 | same | gate PASS: 33 / 208 / 304, Σ +60.57 % = TK-1003 K5N 2025 +19.23 + 2026 +41.35 |
| C3 | the clock: how long the deposit is in a position | K0N 639, K5N 545 | Σ `hold_min` ÷ (window minutes), hold quantiles by class, trades per active day | §1.5 |
| C4 | hour (GMT+4) / weekday / session / funding stamp / minute-second cells | K0N 639, K5N 545 | entry timestamp `ent` (ms, UTC); n, stops, Σ % per cell; «skip dumb» = −Σ cell ÷ 16.3 months, «never-errs» = Σ of the cell's losers ÷ 16.3 months | §1.5, rows R13, R17 |
| C5 | scan luck of the worst weekday and the worst hour | K0N 639, K5N 545 | 4 000 reshuffles of the trade results over the observed weekday (hour) counts, seed 1107; share of reshuffles whose worst cell is as low as observed | K0N: worst of 7 weekdays as low in 881 of 4 000 (22 %), worst of 20 hours in 352 of 4 000 (8.8 %); K5N 135 (3.4 %) and 79 (2.0 %); the two lines share about 85 % of their trades |
| C6 | pause rules on stored trades | K0N 639, K5N 545 | pause after a stop P hours / two stops in W h / daily loss X % / k non-wins in a row / k-th stop of the month; the skipped trades are the stored ones whose entry falls in the pause (no re-simulation: knock-on not counted) | R14–R16 |
| C7 | the price of the overheated skip H3 (K5N against K0N) | K0N 636, K5N 545 (to 2026-12-08) | join on (`sym`, `sig`); K0N-only trades = skipped by H3 | §2 row L3 |
| C8 | groups by year: liquidity, 24-h range, age | K0N 639 | quartiles of `liq30` (median daily quote volume of the 30 days before entry, USDT), `rng24` ≥ 35 %, `age` < 60 d | §1.3 |
| C9 | what separates months | K0N 17 months | stops n, wide-coin share, young-coin share, trades n against month net | §1.2 |
| C10 | more trades of the same kind: months of n trades | K0N 639, K5N 545 results | 20 000 resamples of the stored per-trade results, n trades a month (model, iid; lag-1 autocorrelation −0.016 in TK-1001) | §4 |
| C11 | rolling 27-day windows | K0N 639 | every window of 27 days from 01.08.2025: 471 windows | §1.4 |
| C12 | universe against trades | `month.csv` 17 rows | trades ÷ coins in the month's list | §1.2 |
| C13 | the slot: setups the one-position rule did not take | K0N 650 − 639 = 11, K5N 552 − 545 = 7 | rows with `fc` = 0: n, class, Σ % | R9 |

## 1. The vessel now

### 1.1 The level by fill line and by order size (500 $ and 2 500 $, both base lines)

Source of every number: `docs/findings/fill-line-tk989-2026-12-11.md` (critic round 4 PASS) and `kb/task/TK-989/{tables4,round3}.txt`; % a month, mean over the months of the year, 2025 = Aug–Dec (5 months), 2026 = Jan–Nov (to 13.11), day-block 90 % CI beside the level; «измерено» (engine) and «модель» (Δ is extrapolated from matched legs).

| line · deposit | year | E engine [CI] | E+Δ at most [CI] | E → E+Δ | rung E / E+Δ | next rung of E: gap | next rung of E+Δ: gap |
|---|---|---|---|---|---|---|---|
| K0N + e · 500 $ | 2025 / 2026 | 3.26 [−0.10; 6.66] / 3.25 [1.32; 5.06] | 2.55 [−0.81; 5.95] / 2.38 [0.43; 4.18] | −0.71 / −0.87 | 3 / 2 | 4: 0.74 / 0.75 | 3: 0.45 / 0.62 |
| K5N + e · 500 $ | 2025 / 2026 | 3.85 [0.83; 6.85] / 3.90 [2.15; 5.59] | 3.20 [0.19; 6.22] / 3.17 [1.40; 4.88] | −0.65 / −0.73 | 3 / 3 | 4: 0.15 / 0.10 | 4: 0.80 / 0.83 |
| K0N + e · 2 500 $ | 2025 / 2026 | 3.26 / 3.25 (same: a % of the deposit) | 1.22 [−2.14; 4.62] / 1.35 [−0.61; 3.16] | −2.04 / −1.90 | 3 / 1 | 4: 0.74 / 0.75 | 2: 0.78 / 0.65 |
| K5N + e · 2 500 $ | 2025 / 2026 | 3.85 / 3.90 | 2.04 [−0.96; 5.07] / 2.33 [0.54; 4.06] | −1.81 / −1.57 | 3 / 2 | 4: 0.15 / 0.10 | 3: 0.96 / 0.67 |

Beside them (same card): the replay B at 500 $ K0N +0.16 / −2.06, K5N +0.93 / −0.71 (not a line to call a rung from); the first-read E-corr that credits the takers' cheap moment +3.54 / +3.79 (K0N) and +4.09 / +4.36 (K5N) — withdrawn as a lower end, kept as the upper edge. TK-984's published 2 500 $ levels (P: K0N 2.27 / 2.22, K5N 2.93 / 3.03) lie 0.70–1.05 pp above E+Δ in all four cells, so they are not confirmed. **A rung is not «reached» while the lines disagree (В-271, В-274):** the interval of the 500 $ level is E+Δ … E, i.e. K5N 3.2 … 3.9, K0N 2.4 … 3.3 (rung 3 … 3, rung 2 … 3), and the fill uncertainty alone is about ±1.1 pp a month (TK-1044 critic, L-955 item 4: the base entry is a taker, the two bid proxies differ by +4.71 bps). Scale (TK-989 round 3): **1 bp on every market leg = 0.69 pp a month (2025) / 0.50 pp (2026)**, so one rung = 1.5–2 bps a leg.

The capacity ladder (TK-984 part B, `kb/task/TK-984/data/tables-b.txt`; primary line P = engine × S / 500 + the size cost on the same book; fixed size, deposit = size; 2025 / 2026 % a month; «измерено» on the replay book, E+Δ not applied):

| deposit | K0N + e | K5N + e | what carries it |
|---|---|---|---|
| 500 $ | 3.26 / 3.25 | 3.85 / 3.90 | the engine line |
| 2 500 $ | 2.20 / 2.18 | 2.87 / 2.99 | size cost −1.1 pp (P); E+Δ says −1.6 … −2.0 |
| 5 000 $ | 1.18 / 1.17 | 1.92 / 2.14 | the best $ a month: K5N +96 / +107 $ |
| 10 000 $ | −0.64 / −0.59 | 0.23 / 0.63 | 25–100 k $ of bid depth turns ≤ 0 between 2 500 and 10 000 $ |

Where the size cost goes (TK-984, K0N 2026 at 10 000 $, increment over 20 × the 500 $ replay): return exits −2 173 $ over 272 trades (−8 $ each), trails −336 $ over 71, stops −128 $ over 20, take buy-backs −6 $, the rest the entry walk (+1.5…+3 bps at 5 000–10 000 $); takes fill 98–100 % at every size ≤ 50 000 $. Δ by exit class at 500 $ (bps, TK-989 round 3): return exit −2.2 … −4.7, trail −2.1 … −3.0, entries −0.2 … −0.7, stop −0.8; at 2 500 $: return exit −5.6 … −7.2, entries −1.3 … −3.4. By liquidity of the coin (bid $ within 1 % of mid at entry, replay line B, 500 $): < 25 k $ 44 trades (K0N) at −59.6 / −39.0 bps (2025 n 8 / 2026 n 36), 25–100 k $ the bulk (98 / 177 trades, +11.1 / −6.6), ≥ 500 k $ only 31 / 24 trades keep their bps to 10 000 $.

### 1.2 Trades a month, month by month (K0N + e and K5N + e; entry month UTC)

Source: counts C1 / C2 on `kb/task/TK-1003/data/rows.csv`, K0N equal to `kb/task/TK-1001/data/month.csv`. «universe» = coins in the month's list (month.csv).

| month | universe | K0N n | stops / small / wins | K0N net % | K5N n | K5N stops / small / wins | K5N net % |
|---|---|---|---|---|---|---|---|
| 2025-08 | 390 | 30 | 5 / 12 / 13 | **−2.14** | 26 | 4 / 11 / 11 | **−1.96** |
| 2025-09 | 407 | 41 | 4 / 18 / 19 | **−0.22** | 36 | 2 / 16 / 18 | +5.16 |
| 2025-10 | 439 | 76 | 7 / 31 / 38 | **−0.01** | 71 | 7 / 28 / 36 | +0.03 |
| 2025-11 | 463 | 60 | 2 / 21 / 37 | +10.46 | 51 | 2 / 18 / 31 | +10.38 |
| 2025-12 | 475 | 40 | 2 / 17 / 21 | +7.16 | 36 | 2 / 15 / 19 | +5.61 |
| 2026-01 | 486 | 33 | 4 / 11 / 18 | +5.22 | 25 | 3 / 7 / 15 | +6.37 |
| 2026-02 | 500 | 38 | 1 / 13 / 24 | +4.28 | 32 | 1 / 10 / 21 | +3.36 |
| 2026-03 | 505 | 30 | 2 / 15 / 13 | +1.36 | 25 | 1 / 12 / 12 | +3.00 |
| 2026-04 | 514 | 38 | 3 / 13 / 22 | +3.58 | 31 | 2 / 9 / 20 | +4.09 |
| 2026-05 | 518 | 46 | 2 / 17 / 27 | +8.48 | 40 | 2 / 15 / 23 | +8.31 |
| 2026-06 | 523 | 44 | 4 / 18 / 22 | **−0.12** | 39 | 3 / 15 / 21 | +1.15 |
| 2026-07 | 528 | 31 | 2 / 11 / 18 | +1.87 | 26 | 1 / 8 / 17 | +3.29 |
| 2026-08 | 531 | 36 | 2 / 15 / 19 | +1.90 | 27 | 1 / 10 / 16 | +3.81 |
| 2026-09 | 534 | 31 | 1 / 10 / 20 | +5.30 | 26 | 0 / 7 / 19 | +6.95 |
| 2026-10 | 537 | 31 | 1 / 13 / 17 | +0.04 | 27 | 1 / 13 / 13 | **−1.26** |
| 2026-11 (to 30.11, includes 17 unseen days) | 522 | 21 | 0 / 10 / 11 | +3.82 | 20 | 0 / 9 / 11 | +3.84 |
| 2026-12 (1–10.12, unseen; K5N to 08.12) | 522 | 13 | 4 / 6 / 3 | **−5.88** | 7 | 1 / 5 / 1 | **−1.57** |
| total, 17 buckets | | **639** | **46 / 251 / 342** | **+45.11** | **545** | **33 / 208 / 304** | **+60.57** |

Parts, no bare average (owner: «в среднем вообще нахуй забудь слово»): **K0N, 16 full months:** 4 negative (−2.14, −0.22, −0.01, −0.12), 4 between 0 and 3 % (+0.04 … +1.90), 8 at or above 3 % (+3.58 … +10.46); worst −2.14 (2025-08); best +10.46 (2025-11); median +2.74; without the best month the 17 buckets sum +34.65; the partial December is −5.88 on 13 trades. **K5N, 16 full months:** 2 negative (−1.96, −1.26), 2 between 0 and 3 % (+0.03, +1.15), 12 at or above 3.00 (Mar-26 reads 3.00 at two decimals; the unrounded value was not read); median +3.83; December partial −1.57 on 7 trades. Trades a month: K0N 21–76, median 37 (the 76 is the October 2025 crash month), K5N 20–71, median 29; over the whole window 39.2 and 33.7 a month. Universe: 390 → 537 coins, but trades per 100 coins in the month fell from 7.7 (Aug-25) and 17.3 (Oct-25) to 5.8–5.9 (Jul / Sep 2026), 4.0 (Nov-26) and 2.5 (Dec-26) — the count per coin halved while the list grew by 38 % (C12; the cause is not counted, row R12).

**What separates the negative months (C9, K0N, descriptive — by construction a stop costs 3.6 wins: avg stop −1.558 %, avg win +0.432 %).** Months with ≥ 4 stops: 6 (Aug-25 5, Sep-25 4, Oct-25 7, Jan-26 4, Jun-26 4, Dec-26 4); 5 of the 6 are negative. Months with ≤ 3 stops: 11; none is negative (+0.04 … +10.46). The stops of a negative month sum −6.35 … −10.30 %; the month's trade count does not separate them (n 30, 41, 76, 44, 13; corr(n, net) = +0.16 over 16 months); corr(stops n, net) = −0.45; corr(share of coins with a 24-h range ≥ 35 %, net) = +0.40 (the three early negative months have the share 30 / 12 / 29 %, the strong Nov-Dec 2025 42 / 38 %: TK-1001 «a tenth of the gap»); corr(young-coin share, net) = −0.14. Stops per month are about Poisson at 2.8: months with ≥ 4 stops are expected in about 31 of 100 («модель»), seen 6 of 17. TK-1001 (critic): the spread of the 17 months (4.05 pp) equals the shuffle median (4.15 [2.95; 5.50]); no memory between trades (lag-1 −0.016); 6 of 45 stop gaps ≤ 3 trades against 9 expected.

### 1.3 By coin group (C8, K0N, 639 trades; trades a month, stops, net %; 2025 = 5 months, 2026 = 11.3 months)

Whole window: 295 coins traded; median 2 trades a coin, 137 coins with 1 trade, 80 with ≥ 3, the most 11 (PIPPINUSDT); 46 stops on 45 coins. Money without its top 3 trades (EVAAUSDT 16.11.2025 +3.65, GWEIUSDT 26.07.2026 +3.13, GIGGLEUSDT 04.11.2025 +2.57) +35.76 of +45.11; without the five best coins (4USDT +3.20 on 10 trades, GIGGLEUSDT +3.10 on 2, PIPPINUSDT +2.93 on 11, HEMIUSDT +2.86 on 5, AIAUSDT +2.57 on 4: 32 trades) +30.45.

| group | 2025: n (a month) · stops · net % | 2026: n (a month) · stops · net % | months < 0 (2025 / 2026) | reading |
|---|---|---|---|---|
| liq30 bottom quarter (≤ 4.18 M $ a day) | 27 (5.4) · 1 · +0.52 | 119 (10.5) · 6 · +10.22 | 2 of 5 / 5 of 12 | sign of the group flips by year |
| liq30 middle half | 96 (19.2) · 9 · −3.91 | 193 (17.0) · 15 · +13.90 | 3 of 5 / 2 of 12 | flips |
| liq30 top quarter (≥ 70.9 M $ a day) | 82 (16.4) · 6 · +15.35 | 63 (5.6) · 4 · +1.88 | 0 of 5 / 4 of 12 | the 2025 earner is flat in 2026 |
| 24-h range ≥ 35 % (wide) | 76 (15.2) · 4 · +11.24 | 136 (12.0) · 6 · +23.00 | 2 of 5 / 2 of 12 | same sign both years (H-371 lead) |
| 24-h range < 35 % | 171 (34.2) · 16 · +4.01 | 251 (22.2) · 20 · +5.69 | 3 of 5 / 5 of 12 | two thirds of the trades, 1/5 of the money |
| age < 60 d (new listings; age counted from the first day in the minute store, floored) | 121 (24.2) · 11 · +17.25 | 43 (3.8) · 4 · +5.80 | 0 of 5 / 1 of 9 | 164 trades carry +23.05 of +45.11 (TK-1040 counts 176 trades, 16 stops, +22.2 on the 615 base); the count of new-listing trades fell 24 → 4 a month |

Reading: the group whose money flips by year is the least stable thing in the plan (TK-1003: the kinds negative in 2025 are positive in 2026); the stable parts are the wide coins (both years) and the new listings (TK-1040 / TK-1048: the money sits in new listings and the riskiest fifth; calm coins alone +0.48 pp a month on 209 trades).

### 1.4 The 27 unseen days 14.11–10.12.2026 (C11; TK-1000 table)

K0N + e (base, stop 2.5 %), first-come, % of the deposit: **24 trades; stops 4 · −6.35, small minuses 12 · −1.36, wins 8 · +2.35 = −5.36** (my count reproduces TK-1000 exactly); win rate 33.3 % (8 of 24) against 54.3 % in the old period (334 of 615); max DD inside the window 6.3 % (own count, day axis). By week (Monday): 09.11 1 trade −0.06 · 16.11 4 trades +0.69 · 23.11 5 trades +0.08 · 30.11 11 trades −2.97 (2 stops) · 07.12 3 trades −3.10 (2 stops). K5N on the same days (rows end 06.12): 17 trades, 1 stop −1.26, 10 small −1.24, 6 wins +1.46 = −1.03 (derived by the h3 rule, TK-1002 weak point). **Count and stop share both moved:** 24 trades in 27 days is 0.89 a day against 1.31 over the old 470 days, below the window median of 32 (p10 23, p90 47; 66 of 471 windows have ≤ 24 trades); the stop share is 4 of 24 = 16.7 % against 42 of 615 = 6.8 %; TK-1001: December's 13 trades with 4 stops is 4 in 1 000 reshuffles when named alone. **Is it unprecedented? No (C11):** of the 471 rolling 27-day windows the unseen one (−5.36) is the 4th worst; three windows in Sep 2025 are worse (start 11.09 −6.09, 26.09 −5.86, 27.09 −5.82, with 45–63 trades each); 113 of 471 windows are negative; the non-overlapping 27-day blocks from 01.08.2025: 5 of 19 negative. The 27 days carry no verdict on size or count: the count was low, the stops were high, neither is shown to be a rate (one episode).

### 1.5 The clock: what the deposit does between trades (C3, C4, C13)

- **The deposit is in a position 0.53 % of the time** (K0N: Σ `hold_min` 3 808 min = 63.5 h of 11 909 h; K5N 0.42 %). Median hold 0.7 min; wins median 0.6 min (mean 4.8), small minuses 0.6 (mean 4.4), stops median 14.0 min (mean 23.0, n 46, in total 1 059 min); p90 of all 16.0 min, max 160.5 min. Trades per active day: 359 active days of 496; 1 trade 183 days, 2: 107, 3: 48, 4: 13, 5: 5, 6: 2, 9: 1. So the limit is the signal rate, never the time the one place is busy.
- **The slot** (C13): the one-position rule left 11 K0N setups (7 wins + 4 small minuses, 0 stops, Σ +3.94 % = +0.24 pp a month if every one could be taken in full) and 7 K5N setups (4 wins + 3 small, Σ +1.94 %) of 17 months. TK-984 counted 21 / 14 cap-rejected signals on the engine timeline. p = 2 (half deposit each) halves the month % at the same Sharpe (TK-984 part A); the p = 3 slots refused 0 signals on the current base (TK-1016).
- **Hours (GMT+4), K0N, trades / stops / net %:** 04 48/6/−2.5 · 05 36/1/+7.7 · 06 29/2/0.0 · 07 30/1/+3.8 · 08 36/3/+5.8 · 09 26/2/+6.3 · 10 43/2/+2.5 · 11 28/1/+3.1 · 12 36/5/−1.2 · 13 29/5/−0.4 · 14 35/2/+2.9 · 15 24/1/+0.5 · 16 27/1/+4.0 · 17 32/3/+2.4 · 18 40/0/+7.4 · 19 35/2/+1.6 · 20 40/4/+4.9 · 21 29/1/+2.7 · **22 28/4/−7.8** · **23 8/0/+1.3**; 00–03 none (the night skip N is in the base). Two oddities: hour 22 (−4.10 in 2025 on 13 trades, −3.68 in 2026 on 15) and hour 23 with 8 trades against a median of 32 in the other hours (a 4.2-sigma gap under Poisson; not explained, row R13).
- **Weekdays (UTC entry), K0N:** Mon 100/5/+8.37 · Tue 102/5/+8.76 · Wed 75/3/+8.64 · Thu 93/8/+8.13 · **Fri 107/12/−4.58** · Sat 74/7/+5.27 · Sun 88/6/+10.52; Friday is −0.71 in 2025 (36 trades) and −3.87 in 2026 (71 trades), stops 12 of 46 on 16.7 % of the trades. Scan luck (C5): the worst of 7 weekdays is this low in 22 of 100 reshuffles (K0N), 3.4 of 100 (K5N).
- **Sessions (UTC entry), K0N:** 00–08 276/18/+26.72 (2025 +2.85, 2026 +23.87) · 08–14 183/17/+8.29 · 14–24 180/11/+10.10 (2025 +9.78, 2026 +0.31); funding stamps 00 / 08 / 16 UTC: 0–60 min after 124 trades, 15 stops (32.6 % of the stops on 19.4 % of the trades), net +1.19 (2025 +7.10, 2026 −5.92); entries in second 0–1 of the minute: 62 trades (9.7 %, 2.9 × the uniform 3.3 %), 2 stops, +5.87 (H-343 asked whether this is engine-made).

### 1.6 Metric set (RULEBOOK §5), stored and counted

| line, window | first number: days to a new P&L high (entry-day axis, simple sum) | max DD (pp, simple) | WR | stops n · Σ % (avg) | small minuses n · Σ % (avg) | wins n · Σ % (avg) | max stops / non-wins in a row |
|---|---|---|---|---|---|---|---|
| K0N + e, 01.08.2025–10.12.2026 (C1; Sharpe 2.27 TK-1003) | 48 | 7.98 | 53.5 % | 46 · −71.66 (−1.558) | 251 · −30.87 (−0.123) | 342 · +147.64 (+0.432) | 2 / 9 |
| K0N + e, old period to 13.11.2026 (TK-1000: 615 trades; Sharpe 2.75, R:R 1.29) | 52 (as stored) | 7.8 % | 54.3 % | 42 · −65.31 | 239 · −29.51 | 334 · +145.29 | 2 / 9 |
| K5N + e, 01.08.2025–08.12.2026 (C2) | 39 | 5.49 | 55.8 % | 33 · −49.91 (−1.513) | 208 · −25.58 (−0.123) | 304 · +136.07 (+0.448) | 2 / 8 |

Per month on the K0N line the vessels read: wins about 21 × +0.43, small minuses about 15 × −0.12, stops about 2.8 × −1.56 → +2.77 % (whole window, incl. the 27 days; +3.2 % without them, TK-1000); K5N: wins about 18.8 × +0.45, small minuses 12.9 × −0.12, stops 2.0 × −1.51 → +3.75 %. By year, K0N 2025 247 trades +15.26 (+3.03 a month), 2026 392 trades +29.85 (+2.64); K5N 2025 220 trades +19.23 (+3.82), 2026 325 trades +41.35 (+3.68).

## 2. Measured so far (levers of size and count; every one seen on the same rows)

Each row: the lever · what it does to the count / size · number by period · what it took from the other vessels · the part that works · label · source. «Label» is the bank / Chronicle status at its date, not a closure (В-282).

| # | lever | count / size effect | number by period | price in the other vessels | part that works | label · source |
|---|---|---|---|---|---|---|
| L1 | night skip N, signals 00:00–03:59 GMT+4 (H-210) | −9 % of trades (33 of 360 on K5) | K0 → K0N ΔΣ +204.8 $ on 2025 (gap 236 → 98 d); on K5 +23.3 $ (A1 +67.9 / A2 −45.1); one trade (ESPORTS +82.5 $) is the A2 cost | 5 of 24 stops (20.8 %, 2.27 ×, P 0.056) from 9.2 % of trades; wins removed with them | it cuts stops about 2 × in both 2026 halves; drawdown / re-high | «работает», frozen into the base (В-256) · TK-884, L-787 |
| L2 | coin activity ≥ 190 000 prints in 24 h (nc24, H-208) | cuts the thin-print coins | 2025 out of sample ΔΣ +620.6 $ [+25; +1 271], pooled +758.0 $ | «by thinner wins, not by cutting stops» | the filter selects coins that pay at all | «работает», in the base (В-254) · TK-847, L-681 |
| L3 | overheated-coin skip H3 + `fu` (H-212) | 76 of 436 trades cut (17.4 %, TK-878); my count on the current base: 92 of 636 (14.5 %) | TK-878: ΔΣ A1 +146.7 / A2 +141.3 / F +36.7 $, 11 of 35 stops cut (31 %, P 0.026). **C7:** the 92 skipped = stops 11 of 44 (25 %), small 43 of 251 (17 %), wins 38 of 341 (11 %), net **−10.98 %** (2025 28 trades −2.58, 2026 64 trades −8.40); negative in 12 of 17 months; K0N +48.20 → K5N +60.57 (to 08.12) | wins cut with the stops: 38 | stop enrichment 25 % of stops for 14.5 % of trades; later checks split: pooled 2025+2026 harmful −107.5 $ (L-777), TK-923 «keep K5N», 2026 only (TK-926) | «не ясно»; owner decision pending · TK-878, H-212 |
| L4 | entry zone e 0.25 % instead of 0.30 % (H-214) | −7.8 % of trades | 17 of 54 stops cut; plateau e 0.22–0.28; e 0.35 clear minus; $ rests on Nov 2025 | thinner entry zone loses wins | stop cut is real in both years | «кандидат»; now `+e` in the base · TK-851, L-843 |
| L5 | entry shape: split lot 1 in thirds (H-215), entry ladder over N rungs (H-216: all 48 cells fail, best +159 $ [−567; +893]), first lot inside the consolidation (H-217), confirmation entry (H-221) | more legs per trade, same count | none above the null | the no-early part skips every stop but loses more on kept trades | the idea «stop cut by a shallower first lot» lives in L4 | «не работает» / «не ясно» · TK-852, TK-936, TK-808, TK-655 |
| L6 | lot-2 share 30 % (H-220) / 40–80 % (H-219) | size split between lots | «не работает» / «не ясно» | — | — | TK-888, TK-853 |
| L7 | coin lists: five pools (TK-1003), stop-list T20 (TK-1040), keep-lists N20 + U (TK-1048), cooldown (H-307), young-coin skip / pause (H-259, H-260) | fewer coins, fewer trades | TK-1003 pp a month 2025 / 2026: A1 +0.97 / −0.32 (picked on 2025), A2 −0.07 / −2.50, R1 −1.03 / −0.42, R2 −1.03 / −0.91, R3 −0.84 / −0.38; TK-1040 T20 −1.54 [−2.58; −0.60] on 387 trades; TK-1048 N20 + U −0.39 [−1.24; +0.47] on 413 of 615 trades, DD 5.3 vs 8.0 %, re-high 97 vs 49 days; calm coins alone +0.48 on 209 trades; H-307 0 of 19 rules | every list cuts wins with its stops (T20: 14 of 42 stops, 51 of 132 long wins on 37 % of trades) | money sits in new listings and the riskiest fifth: a list can only hold, not add; DD trim is real | no money at these definitions; «не ясно» · TK-1003, TK-1040 (L-950/951), TK-1048 (L-957/958) |
| L8 | pauses: coin cooldown, common pause (`s_glob`, `w`, `ww`), В-233 line c = 3 | fewer trades after stops | TK-1016: the pause keys refused 0 signals in 927 cell-windows and 0 / 0 on the paper bot's 42 trades (the pause needs 4 stops in 10 min; the deepest cluster is 1–3) | none, the rule never fires | no effect = nothing to remove | «не работает» (identity) · TK-1016, L-939 |
| L9 | size ×1.5 on a sign (S1 3-day rise, R30 repeat coin, OI up, premium, score, young coin, after-a-stop coin H-306) and ×0.5 | size above / below the deposit | TK-884: S1 +259.5 $ on K5 (A1 +171.6 / A2 +89.6; ×1.5 on 68 trades, 1 stop); H-306 ≈ +0.1 pp a month, 2026 n 14–19; score H-301 «не работает»; TK-1040 S4 tilt (×1.5 on the most liquid fifth) +0.55 [−0.06; +1.14] (2025 +1.58 / 2026 +0.08); ×1.5 on the riskiest fifth +0.79, but the uniform scale at the same exposure +0.59 | ×1.5 is leverage 1.5 on that trade (В-274), a cut below the deposit is a reduction: not in the headline | the selection part is separable from the exposure part only in TK-1040 (excess +0.20) | «не ясно» / «кандидат» · TK-881/882/884/894/896/905/917/971/1040 |
| L10 | depth-sized position (k × ask $ within 1 %, H-018 never tested) and the capacity ladder | size per trade by coin depth | TK-984: Δ vs flat > 0 in 12 of 12 cell-years at 2 500–10 000 $ (+0.12 … +1.30 pp), within MDE 0.48–2.22; K5N 2 500 $ 2026 3.11 vs flat 2.99; mean size 91–92 % of flat; k* = 0.10 = the grid edge | the cap-rejected 21 / 14 signals stay rejected (conservative) | the effect points one way everywhere | «not shown, direction positive» · TK-984, L-894 |
| L11 | fill lines: engine vs replay (TK-989), the two lines differ 9–24 bps a trade (TK-987) | none | E+Δ is 0.65–0.87 pp below E at 500 $, 1.6–2.0 at 2 500 $; replay B wrong in both years (return exits +16 / +36 bps too pessimistic, cause not established) | every level and every rung | the entries fit the last-print rule to one tick in 97–100 % of legs; the return exit fills at the trigger print | question 1 answered (critic round 4 PASS) · TK-989, L-910 |
| L12 | exit order type: maker return exit (H-229), trail by limit (H-236), maker take on the far part | fewer taker legs | TK-870: −31 … −4 $ over 436 trades (old base); TK-1042 A8m − A8 −0.09 [−0.20; +0.01] (fees saved +0.13 / +0.11, give-ups −0.20 / −0.14, 40 % of limits given up); TK-1053 maker take beats its market twin by +18.7 [+11.3; +26.8] bps (N 20, 168 touches) / +22.3 [+11.8; +35.3] (N 30, 81) per touch, ≈ +0.1 … +0.2 pp a month at fp 10 | an unfilled limit rides to the stop | the fee saving is real; the take as maker beats the market twin per touch (upper bound: strictly-through print, no queue) | «не работает» (return exit) / «не ясно» (take) · TK-870, TK-1042 (L-949), TK-1053 |
| L13 | more trades per level: retest entries / re-sell loops (H-375 family), late entry on the first burst print BT1 (H-394 as the entry trigger, TK-1044), same coin after a win (H-308), window from the first dip D03 | BT1: 452 of 615 setups fire (the rest never enter); re-sell loops add legs on the same level | TK-1042: window from D03 +0.79 [+0.05; +1.67] (2025 +0.94 / 2026 +0.72, last 3 months −1.39 / −0.48 / −0.74, «candidate by the letter, thin»); re-sell loops B1–B6 NET −2.42 [−4.83; +0.24] (B1), −3.50 (B2), −4.54 (B6), −1.37 (B3), −0.82 [−3.03; +1.75] (B5, 2026 +0.50), B1 − A8 = −6.7 pp; TK-1044 BT1 Δ −0.94 pp a month (null p50 −0.08, P 0.92: inside the null), money +41.76 against +50.47 % of the base over 16 months | stops up more than long wins in the re-sell pool; BT1: 23 of 23 stops that fire stay stops at the same money (−62.61 → −62.87), the 19 avoided stops are setups that never fire | the dip window inside the exit keeps part of A8's gain; the stop fires before any first-burst filter can see it | «не ясно» · TK-1042 (L-949), TK-1044 (L-955), H-308 |
| L14 | the idle deposit: far-part sleeve A-pre (hold 5 / 10 / 20 % of the lot to the next first-come entry) | the same deposit works 10 % of each lot past the exit | TK-1055 (16 months): dial linear +0.50 / +1.11 / +2.34 (engine); p10k4 +2.22 [+0.83; +3.55] but its own gain over no take +1.10 [−0.04; +2.14], 91 % in 10 keys; without the 10 best paired trades p10k6 +0.13 [−1.26; +1.47] | the far stop (6 % far stop, 24 h cap): the far part is negative in 3 of 16 months, worst 2025-08 −3.51 (p10k4) / −3.26 (p10k6) | holding to the next entry removes the one-place price without leverage | «не ясно», a direction · TK-1053, TK-1055 (L-961/962/963) |
| L15 | clock cells: killzones (H-266), session blocks | fewer trades by hour | TK-622: 0 of 17 zones distinguishable (L-232); this plan C4 / C5: hour 22, Friday found after the look, scan luck 8.8 / 22 of 100 | — | the hour table is the base for R13 / R17 | «не работает» (old) / «найдено после взгляда» |

Pattern across L1–L15: every skip takes wins with its stops (H3: 38 wins for 11 stops); the one skip kind that pays in both years on its own mechanism is the activity / night pair that is already in the base; every pause that is written with a «stops in W hours → pause H hours» definition either never fires (L8) or removes net-positive trades (R14).

## 3. Hypotheses (rows of VESSELS §2)

Fields of every row: **id** (bank H-NNN / SRC / NEW — NEW-n are for the coordinator to register with `chron.py hyp add`, not registered here) · **reason** (why money comes, in trading words) · **move** (pp a month at 500 $ and its price in the other vessels) · **ceiling** (a count, or «not counted: the count, on which stored rows, cost in min») · **opposite** · **data** (what SEES the object, stored since when, does the bot get it live) · **fastest count** · **rank** (position in §4). Data legend: **D1** tick tape (aggTrades, `.tk` store) since 28.06.2025 (В-266), live: yes · **D2** minute bars `/data/bars/m42` since 12.12.2024, live-derivable: yes · **D3** L2 book of the vendor (CryptoHFTData) since Aug 2025, coverage 595 of 628 K0N trades (95 %); the bot pulls it ≈ 10 min late (TK-939), so **not live**; collectors are stopped (starting one needs the owner's word) · **D4** stored engine rows: local `kb/task/TK-1003/data/rows.csv`, srv stored cells `x_e25_cn` (615 base keys), legs `/data/tk989/` · **D5** paper-bot trades since 19.11.2026 (18 closed to 06.12 in TK-939; its status at 15.12 is not verified here). Speed paths: local rows (seconds, PC); srv stored outputs read-only (minutes); `--sig-cache` / sidecar for filter-stage counts; `breakout tick --jobs` resident engine: **13 cells × 14 windows in 190.8 s, engine idle share 0.47** (TK-1055, measured, binary 334bdac9; a missing window tree costs ≈ 1.5 h of restore, not a run); a new engine key is Rust (the maker-take key in % of the fill was estimated ≈ 50 lines).

### A. A truer and better fill (SIZE: the fill line)

**R1 · NEW-1 · maker entry (a resting sell limit at the entry line E before the approach), with H-397 (cancel the resting limit when price flies into the level, re-arm on tape activity)**
- reason: the engine's entry is a taker, the first same-side print at least 4 ms after the signal, 1 bp worse than the print; a resting limit pays maker (1.4 bps) instead of taker (3.5 bps) and no slip, and the touch price is the same.
- move / price: ceiling only, the fill is unmeasured. Price in the other vessels: a setup that touches E but does not trade through our queue is a lost win (wins −); a fill that comes when the level is about to break up is a stop (stops +; H-019 «toxic fills»).
- ceiling: «модель» **+0.78 … +1.07 pp a month** if every entry filled as maker at E (3.1 bps = 2.1 fee + 1.0 slip × entry share of legs 1 855 of 3 710 = 50 % (TK-989 facts) × 0.50 … 0.69 pp a month per bp (TK-989 scale)); never-errs, the fill share not counted: not counted: the share of setups where a print trades through size ≥ our clip at E before the level fails, on the tape of the 615 base setups, srv `/data/tk904/w` windows via `breakout tick`, ≈ 4 min engine if the key exists, plus the key (Rust, size unknown).
- opposite: the entry even earlier / sooner by market (delay curve TK-831 is a side row; 1 bp = 0.5–0.7 pp a month).
- data: D1 shows the print that fills us, not the queue ahead of us; D3 shows resting size but TK-989 found the vendor best ask at return exits 37–66 bps above the last buy print, so the book cannot price a resting order until that offset is explained (gate, not a note); live: the tape yes, the book no.
- fastest count: first the gate (clock offset book vs tape at the trigger, stored pairs on srv, ≈ 30–60 min), then the through-print count on the tape (minutes).
- rank: 10 (gate first).

**R2 · H-229 re-opened + TK-989 question 2 · exit at the return to the level as a marketable limit capped at the trigger (i) or passive at the bid (ii)**
- reason: return exits are the largest class (rt 285 of 379 K0N trades in 2026, 75 %; 441–454 of 616 in TK-994) and carry the biggest Δ (−2.2 … −4.7 bps at 500 $, −5.6 … −7.2 at 2 500 $); a limit pays maker fee and no walk.
- move / price: counted ceilings (TK-989 `tables4.txt`, % a month, 2025 / 2026, engine line): **(i) K0N 500 $ +0.69 / +0.48, K5N +0.57 / +0.38; (ii) K0N +3.00 / +3.71, K5N +2.57 / +3.16** (never-errs: (ii) assumes 100 % fill); measured: TK-870 −31 … −4 $ over 436 trades, TK-1042 A8m −0.09 [−0.20; +0.01] with 40 % of limits given up. Price: an unfilled limit makes the small minus a bigger one or a stop (stop line +); the rule «(i) ≥ gap» holds only for K5N (gap 0.10–0.15), not for K0N (0.74–0.75).
- ceiling: «измерено» as above; the gap between the (ii) ceiling and the measured −0.09 is the whole lesson: the fill share is the object.
- opposite: exit earlier by market (the engine's trigger print is already the best a taker can get).
- data: D1 + D3 as R1; the baseline is the exit of OUR order after a delay, not the engine line (TK-989 gate a).
- fastest count: per-class split of E+Δ − E in pp from stored legs (R4 count, ≈ 5 min srv) tells how much of Δ is return exits at all.
- rank: 8.

**R3 · H-232 / TK-1053 · the far take placed as a maker limit (the take leg as an order type)**
- reason: a resting take collects the touch price with no walk; per touch it beat the market twin by +18.7 [+11.3; +26.8] bps (N 20, n 168) and +22.3 [+11.8; +35.3] (N 30, n 81).
- move / price: ≈ +0.1 … +0.2 pp a month at fp 10 (TK-1053), invisible on money; upper bound (strictly-through print, no queue, no adverse selection beyond the fill). Owner of the number: the wins part; here it is only the order-type evidence.
- ceiling: «измерено» as above; «not counted: the maker take in % of the fill on the A-pre line (K − T > 0 there)», ≈ 50 lines of Rust, then one 14-window pass ≈ 3.2 min.
- opposite: the take as market at the same level (the twin, already counted).
- data: D1 (fills), D4; live: the tape yes, queue no.
- fastest count: the engine key + one `--jobs` pass.
- rank: 14 (small lever, ledger).

**R4 · NEW-2 · slice the market exits (return / trail) in time instead of one sweep — the price of carrying size**
- reason: at 2 500 $ a return exit walks the book 5–7 bps; a fund-style split into parts over seconds (SRC-003 R05(a), SRC-005 R23) pays the depth once per part at a thinner point; SRC-006 R01: «when the deposit becomes 5000-7000 it starts to break me» — the same capacity wall seen by a human.
- move / price: the **size premium** (cost of carrying 2 500 $ instead of 500 $, E+Δ, never-errs ceiling of «size for free»): K0N +1.33 / +1.03, K5N +1.16 / +0.84 pp a month (TK-989); at 500 $ the whole Δ is +0.71 / +0.87 (K0N), +0.65 / +0.73 (K5N). Price: a part of a stop leg sliced in time rides the move (stop line +); more legs, more fees (maker / taker per slice).
- ceiling: «измерено» (differences of the TK-989 table, E+Δ columns); the share of Δ that slicing can recover is not counted: not counted: the per-class split of E+Δ − E in pp (round3.txt has bps by class, the leg counts are in `report.txt`; weights by lot notional are not printed), ≈ 5 min srv on `/data/tk989/legs`.
- opposite: one bigger clip at the best moment (the real taker's cheap moment, +1 … +3 bps at the top part, not credited to our order).
- data: D1, D3 (the book offset gate applies); live: tape yes, book no.
- fastest count: the split above (5 min), then a slicing model on the tape (a 14-window pass).
- rank: 2.

**R5 · H-343 (+ delay) · entry timing at the minute boundary**
- reason: 62 of 639 K0N entries (9.7 %) sit in second 0–1 of the minute, 2.9 × a uniform spread, with 2 stops (3.2 % against 7.2 %) and +5.87 %; H-343 asked whether this is engine-made. If the signal is born at a bar close and the engine fills 4 ms later, a real order of 20–50 ms fills inside the densest print burst of the minute.
- move / price: an integrity count first (is the base's best part an artefact of the 4 ms fill at the bar close?); 1 bp on every market leg = 0.50–0.69 pp a month, so a few bps of delay on 9.7 % of the trades is small in money and large as a check.
- ceiling: not counted: the delay curve on these 62 trades only (4 / 20 / 50 / 100 ms), the engine key `delay` exists, ≈ 3 min.
- opposite: skip the second 0–1 entries (they are the good ones: skip dumb −0.36 pp, never-errs +0.37).
- data: D1 (ms prints), D4; live: yes.
- fastest count: one engine pass of the base at four delays (the TK-831 curve is a side row; the headline 4 ms is not reopened).
- rank: 3.

### B. More size at the same cost

**R6 · NEW-3 · the depth-sized cap with a larger k (and per-coin caps) on the E+Δ line**
- reason: size = min(deposit, k × ask $ within 1 %) lets a thin book carry less and a deep book the whole deposit; the stops are unchanged, the small-loss and exit cost shrink where the book is thin (TK-984: at 2 500 $ stops −30.9 vs −36.3 %, small losses −19.9 vs −23.8 % on K0N 2026).
- move / price: Δ vs flat > 0 in 12 of 12 cell-years (+0.12 … +1.30 pp at 2 500–10 000 $), within MDE 0.48–2.22; K5N 2 500 $ 2026 3.11 vs 2.99. Price: the deposit sits idle on the thin coins (mean size 91–92 % of flat at 2 500 $; 21 / 14 cap-rejected signals).
- ceiling: «измерено» for k ≤ 0.10 on the replay line P; k > 0.10 not counted: not counted: re-size arithmetic over `/data/tk984/cap-p1.csv` (1 102 trades, per-trade depth columns) at k = 0.15 / 0.20 / 0.30, redone on the E+Δ legs (P lies 0.7–1.05 pp above E+Δ at 2 500 $), ≈ 10 min srv.
- opposite: the flat size (the base of the comparison).
- data: D3 for the depth at entry (since Aug 2025, not live ⇒ a bot needs the Binance depth stream or the entry book from the vendor with its 10-min delay: not enough for a live cap).
- fastest count: arithmetic on stored per-trade depth, no engine.
- rank: 5.

**R7 · NEW-4 · depth gate at the signal (skip the coin when the bid / ask within 1 % is thinner than X k$)**
- reason: coins with < 25 k $ of bid within 1 % lose already at 500 $: 44 K0N trades (8 in 2025, 36 in 2026) at −59.6 / −39.0 bps net, Σ −71 $ = −14.2 % of the 500 $ over 16 months; K5N 38 trades, −57 $ = −11.4 %.
- move / price: «измерено on the replay line B only»: never-errs +0.89 pp a month (K0N), +0.71 (K5N); at 2 500 $ Σ −421 $ on a 2 500 $ deposit = +1.05 pp. B is the line TK-989 found too pessimistic (top part), so the E+Δ value is smaller and unknown. Price: 44 of 595 covered trades (7.4 %), their stops and wins on E+Δ are not counted.
- ceiling: not counted on E+Δ: the sign and size of those 44 trades on the E+Δ legs, ≈ 5 min srv (`/data/tk989/legs` joined to the depth bucket of `/data/tk984/cap-p1.csv`).
- opposite: size down on thin books (R6) instead of skipping them.
- data: D3 (since Aug 2025, 95 % coverage); live: the bot sees the vendor book 10 min late, so a live gate needs a live depth feed (not running).
- fastest count: the 5-min join above.
- rank: 4.

**R8 · H-409 / H-347 / H-329 / H-306 · size transfer under a fixed exposure budget (thirds ×0.5 / ×1 / ×1.5), the owner's «volume transfer», and the S4 tilt on the most liquid fifth**
- reason: take less where the stop odds are worse, more where they are better, total exposure unchanged; TK-1040 S4 tilt +0.55 [−0.06; +1.14] (2025 +1.58, 2026 +0.08); H-306 after-a-stop coin ×1.5 ≈ +0.1.
- move / price: gains only separable from exposure in TK-1040 (×1.5 on T20 +0.79 but the uniform scale at the same exposure +0.59, excess +0.20). **Not under the headline:** ×1.5 is leverage 1.5 on that trade and ×0.5 is a cut of the position (В-274: «да сокращать объём нельзя было а он сокращался»; leverage only as a separate row on request) — needs the owner's word.
- ceiling: not counted for the strict form (H-347: one sign at a time, month Σ multiplier = trade count ± 1 %): derived cells on trade lists, local, ≈ 10 min per sign on `rows.csv` features once the owner allows the exposure row.
- opposite: the reversed tilt as the false-minus line.
- data: D4 (features in `rows.csv`), D1 for new signs; live: yes for tape-derived signs.
- fastest count: derived cells on stored rows (local).
- rank: 16 (owner's word first).

**R9 · NEW-5 · use the 99.5 % idle clock: a second place at half deposit, and the sleeve (L14) as the capacity row**
- reason: the deposit is in a position 0.53 % of the time; 11 K0N setups (7 wins, 4 small minuses, 0 stops, Σ +3.94 %) and 7 K5N setups (Σ +1.94 %) were left by the one-place rule.
- move / price: ceiling +0.24 pp a month (K0N), +0.12 (K5N) if each could be taken in full; at half deposit each of the two overlapping trades loses half (TK-984: p = 2 halves the month % at the same Sharpe), so the real value is below the ceiling: a small lever (< 0.2 after the halving) for the ledger. The sleeve row (L14) is the same idea inside one place.
- ceiling: «измерено» (C13): +3.94 / 16.3 months.
- opposite: a smaller concurrent size on the thin coins only.
- data: D4; live: yes.
- fastest count: done (C13); the halving price is arithmetic on the overlapping pairs, local, 1 min.
- rank: 18 (small).

### C. More trades of the same kind (coins, hours, level kinds)

**R10 · H-387 / H-283 / H-413 · new level families beside the 30-min pivot cascade: round numbers, previous-day high / low, Asia / Europe / US block extremes**
- reason: stops of the whole day sit behind the previous-day low (H-283); round numbers and block extremes are levels every break-trader sees; each family adds breakouts the engine does not see now.
- move / price: +1.0 pp a month needs +9 … +14 trades a month at the base's per-trade value (K5N 0.111 %, K0N 0.071–0.082 %, «модель»); the stops of a new family are its own (stops +).
- ceiling: not counted: break events per family per month with the nc24 and night rules applied, on the minute bars, srv `/data/bars/m42` (since 12.12.2024), ≈ 10–20 min of Python; H-283 on the old base +725.5 $ (p 0.0029, found on these data, stops 5.8 vs 10.0 % on 3 + 1 stops: «фрейминг»), no cell run.
- opposite: fewer levels (member cap n_mem ≤ 2, H-253 «не ясно»).
- data: D2 (minutes) / D1; live: yes.
- fastest count: one pass of a level finder over D2 for 17 months (events per month, not money), then the engine with the family as a key.
- rank: 6.

**R11 · H-375 / H-391 / H-376 · more entries on the same level: retests of the broken level, the failed pierce mirrored (SRC-002 «закол»), the 3-bar limit sell-back (IMG_6842 E1)**
- reason: the level already broke once; the bounce back to it is a second, shorter-stop sale (stop one NATR above the level: «стоп короче, позиция больше при том же риске» in his words, SRC-001).
- move / price: measured part: D03 window +0.79 [+0.05; +1.67] thin, re-sell loops negative (L13). Price: stops up more than long wins in the re-sell pool.
- ceiling: not counted: retest events per month by family on the minute bars (the stored count of the fixed re-sell family is in the TK-1042 cell outputs on srv; its trade counts were not re-read for this plan); measured instead: re-sell loops NET −2.42 … −0.82 (L13) and TK-1037 event-driven stage A: 16 cells + 1 neighbour, no lead, 1 partial (T7 liquidation print, near noise).
- opposite: no re-entry (the base).
- data: D1; live: yes.
- fastest count: stored TK-1042 cells (read, minutes); the first-wick causal condition is the next path named in L-949.
- rank: 12.

**R12 · NEW-6 · coins: why trades per 100 coins fell 7.7 → 4.0 while the list grew 390 → 537, and the nc24 threshold**
- reason: nc24 = 190 000 prints a day is a fixed count; the market's print count drifts, so the same threshold lets in a different share of the list; a signal count by filter stage shows where the trades go (raw signal → nc24 → night → H3 → busy).
- move / price: if the 2026 rate per coin had stayed at the 2025 H2 level the count would be up; not counted in money. Price: the extra coins are the thin-print ones nc24 removed because they paid worse (H-208 +620.6 $ on 2025 by thinner wins).
- ceiling: not counted: signals per month by filter stage (K0 raw, + nc24, + N, + H3, − busy), srv `--sig-cache` sidecar / phase-1 signals kept in memory by `--jobs`, ≈ 5 min.
- opposite: a tighter threshold (the 225 000 cell of TK-847 had the highest Σ: A +178.6 [−105; +503]).
- data: D1 (print counts), D4; live: yes.
- fastest count: the sidecar counts above.
- rank: 3 (shares the pass with R13).

**R13 · NEW-7 · the hours: the hole at 23:00–23:59 GMT+4, the pile at 04:00, the hour 22, and the night window itself**
- reason: 8 trades in hour 23 against a median of 32 in the other hours is a 4.2-sigma gap in a 24-hour market: either a rule of the engine nobody wrote down, or a market fact; hour 04 (after the night skip, 00 UTC stamp) has 48 trades (1.5 ×).
- move / price: if hour 23 carried the other hours' density: +24 trades = +1.5 a month × 0.07 % = +0.10 pp a month («модель»); hour 22: n 28, 4 stops, −7.78 (2025 −4.10 on 13 trades, 2026 −3.68 on 15): skip dumb +0.48, never-errs +0.60 pp a month, found after the look, scan luck 8.8 of 100 (K0N) / 2.0 (K5N). Price: 28 trades (4.4 %), 11 wins with them.
- ceiling: «измерено» as above; not counted: signals per hour of the K0 (no night skip) stage and what the engine does at 19:00–20:00 UTC, srv stored rows `x_e25_cn` K0 / sidecar, ≈ 5 min.
- opposite: more size in the best hours (05, 18, 08, 09: +7.7, +7.4, +5.8, +6.3) — a scan of 20 cells, no row without its own luck test.
- data: D1; live: yes.
- fastest count: the sidecar pass of R12.
- rank: 3.

### D. Steadier months (pauses, what separates the negative months and the 27 days)

**R14 · H-206 / H-307 / H-260 · pause all entries after a stop (a cluster of stops)**
- reason: stops cluster in stretches (TK-673 L-285: 32 stops in a 55-day band against ≈ 23 expected, P 1 %, one episode, arb-era base, no rule tested); a pause would skip the next entries of a bad stretch.
- move / price (C6, K0N, static on stored trades, knock-on not counted): pause P hours from the exit of a stop (a stop inside a pause is not counted, the trade is skipped): P = 24 h touches 68 trades (2 stops, 30 small, 36 wins) and the rule as written changes the month by **−0.52 pp** (never-errs +0.49); P = 72 h 178 trades, 11 stops, −0.84 (never-errs +1.54); P = 1 / 3 / 6 / 12 h −0.03 / −0.12 / −0.11 / −0.45; two stops within 72 h → pause 72 h: 11 triggers, 51 trades, 2 stops, −0.50 (never-errs +0.29); K5N the same sign (P = 24 h −0.19, 72 h −0.79). The trades right after a stop earn more than average (24 h: +8.45 % on 68 trades, +0.124 each against +0.071), inside noise (SE of the sum 5.6). Price: the skipped trades are net positive, so wins are removed faster than stops.
- ceiling: «измерено» never-errs +0.49 (24 h) … +1.54 (72 h); the rule's own value is negative at every P tried; the existing pause keys never fire (L8).
- opposite: more after a stop (H-306 size ×1.5 after a stop on that coin, «кандидат» ≈ +0.1; the table above says «trade as usual»).
- data: D4; live: yes.
- fastest count: done (C6).
- rank: 17 (counted, no money at these definitions; the part that works — the stop line has no memory (lag-1 −0.016), so a pause cannot find the bad stretch in advance).

**R15 · H-389 / SRC-001 R40 / SRC-002 P01 · a daily loss stop, and «after a losing streak raise the filter» (his rules: ≤ 2 trades at once, daily stop −3R or 3 losses in a row; «daily drawdown reached: close the terminal»)**
- reason: a human stops when the day is bad; a robot has no tilt, so the only reason left is a day whose first trades say the rest will be bad.
- move / price (C6, K0N): a daily stop at −1.0 / −1.5 / −2.0 / −3.0 % of the day's sum: 41 / 9 / 8 / 3 days triggered, 31 / 9 / 9 / 3 trades skipped, rule value −0.46 / −0.06 / −0.06 / 0.00 pp, never-errs +0.14 / +0.10 / +0.10 / +0.01; skip the next trade after k non-wins in a row: k = 3 60 trades −0.11 (never-errs +0.56), k = 4 29 trades −0.21 (+0.31), k = 5 13 trades −0.02 (+0.18). Price: the skipped trades pay on net.
- ceiling: «измерено»: the only never-errs above 0.2 is the k = 3 / k = 4 streak skip, and its own value is negative.
- opposite: no brake (the base): the base's longest run is 9 non-wins and 2 stops.
- data: D4; live: yes.
- fastest count: done (C6).
- rank: 17.

**R16 · NEW-8 · the month brake: stop trading for the month after the k-th stop (months with ≥ 4 stops are the negative ones)**
- reason: §1.2 — 5 of the 6 months with ≥ 4 stops are negative, none of the 11 with ≤ 3; a brake that ends the month at the 3rd stop would cap the damage.
- move / price (C6): after the 3rd stop of the calendar month 7 months are triggered, 140 trades skipped (10 stops, +10.70 %): rule value −0.66 pp (never-errs +1.39); after the 4th: 6 months, 72 trades, 4 stops, +6.04: −0.37 (+0.55); after the 2nd: 13 months, 237 trades −0.95; the ISO-week brake after the 2nd stop: 11 weeks, 31 trades, 0 stops, −0.39. K5N: −0.49 (3rd), −0.39 (4th). Price: the negative months have their stops early and the many remaining trades earn; the brake removes those.
- ceiling: «измерено», never-errs +0.55 … +2.42; the rule's own value is negative at every k.
- opposite: nothing; the month's sign is decided by the stops, the stops are the other vessel (stops part).
- data: D4; live: yes.
- fastest count: done (C6).
- rank: 17.

**R17 · NEW-9 / H-344 / H-342 / H-413 / H-414 · calendar cells: Friday, hour 22, first Friday of the month (NFP proxy), funding clock, sessions, as skip or size-down cells**
- reason: forced flow and scheduled releases (macro prints, funding stamps) change who pays; our short is a bet that the breakout is not a stop-run.
- move / price (C4, K0N, skip dumb / never-errs, pp a month, 2025 / 2026 Σ %): Friday 107 trades, 12 stops, −4.58 (−0.71 / −3.87): +0.28 / +1.52; hour 22 28 trades, 4 stops, −7.78 (−4.10 / −3.68): +0.48 / +0.60; Friday or hour 22 131 trades, 15 stops, −11.10 (−4.65 / −6.45): **+0.68** / +2.03; first Friday of the month 35 trades, 5 stops, −3.53 (−1.99 / −1.54): +0.22 / +0.55; weekend 162 trades +15.79 (the plus: skipping it costs −0.97); funding clock 0–60 min after the stamp 124 trades +1.19 (+7.10 / −5.92: the sign flips, no cell). K5N the same signs. Price: wins removed with the stops (Friday 51 wins, hour 22 11 wins).
- ceiling: «измерено»: +0.68 pp (Friday ∪ hour 22) is the largest counted skip of this plan; it is the best of 27 cells scanned after the look, with scan luck 22 (weekday) / 8.8 (hour) of 100 on K0N, 3.4 / 2.0 on K5N (the two lines are not independent); a skip of the stop-heavy cells is the same arithmetic as the night skip N that works. Calendar list (CPI / NFP / FOMC) not counted: no list of dates in the repository, ≈ 10 min to compile + 1 s to count.
- opposite: size ×0.5 instead of skip (H-344 asked it; a cut below the deposit needs the owner's word); the weekend ×1.5 as the false-minus line.
- data: D4 (entry timestamps), a calendar list; live: yes.
- fastest count: done for the weekday / hour / session / stamp cells (C4, C5); forward reading needs ≥ 8 more months (found after the look: a forward cell on days not yet seen).
- rank: 7.

**R18 · H-409 / TK-1048 critic look · calm coins at half size (steadier months by size, not by a skip)**
- reason: the money sits in the new and volatile coins, the calm ones earn little but also stop little; at half size they stay in the count and the month swing falls.
- move / price: seen once (critic's look, not a trial): +2.96 pp a month against +3.15, 56 days to a new high against 49, max DD 5.5 % against 8.0 %; calm only +0.48 pp on 209 trades, 11 stops. Price: a cut of the position below the deposit (В-274) and −0.19 pp; «перехай» 56 vs 49 d is a window-start stretch.
- ceiling: not counted: the half-size line as an engine row with the fill line applied, `x_e25_cn` + the calm-coin list (c539 closed list), ≈ 4 min engine + the owner's word on the cut.
- opposite: the calm coins skipped (N20 u Y60: −0.46, label 7, «перехай» 97).
- data: D4; live: yes (NATR at the signal).
- fastest count: one `--jobs` pass, 14 windows.
- rank: 15 (owner's word first).

### E. Forward / live confirmation instead of the model

**R19 · NEW-10 · a pilot of real fills at the base size (the only thing that places the level inside E+Δ … E)**
- reason: the fill uncertainty (±1.1 pp a month, TK-1044; 1 bp = 0.50–0.69 pp) is larger than a rung, so no rung is «reached» until real fills place the level.
- move / price: none in money; it decides which of §3 R1–R4 are worth a build. Real legs needed (n = (1.96 · SD / gap)², SD 5–6 bps): **K0N 2 500 $ gap 0.74 pp = 1.1 … 1.5 bps a leg → ≈ 55 … 110 legs (reachable); the K5N rung gap 0.10–0.15 pp = 0.2 bps a leg → ≈ 1 700 … 2 100 legs (not reachable by a pilot)** (TK-989 «Next»). At ≈ 3.2 legs a trade (TK-989 facts: e1 1 177, e2 678, return exits 1 339, stop-role 516 over 1 177 trade lines) the 55–110 legs are ≈ 17–34 trades ≈ 0.5–0.9 month at the K0N rate («модель»).
- ceiling: n/a (a measurement).
- opposite: none.
- data: real orders on the exchange (an API key, real money): **not available and not started**; needs the owner's word (Core 18: money, risk); secrets only as variable names.
- fastest count: the pilot itself; before it, the 55–110 legs can be read as the first K0N-size leg count on the paper bot's trades with the vendor book windows (R21).
- rank: 9 (owner's word).

**R20 · H-306 / H-372 / H-373 / H-371 / H-409 forward cells · let the frozen cells run on days not yet seen**
- reason: every lead of this plan was found on seen data; forward days are the only unseen check and are used up once read (RULEBOOK §3).
- move / price: none; counts of the wait: TK-1040 / TK-1048 forward cells frozen on c539 from **D0 = 14.12.2026**, one label at ≥ 120 days and ≥ 150 setups; at 33.7–39.2 trades a month 150 setups need 3.8–4.5 months, so the first label is **13.04.2027** (120 days) at the earliest («модель»); H-372 / H-373 need ≈ 230–410 trades = 6–11 months (TK-1003 estimate); H-306 needs ≈ 12 months on K5N to 20 affected trades; TK-939 flags: 0 of 8 hits at 07.12. A forward cell on closed list c539 does not test new listings by construction (L-958 item 3).
- ceiling: n/a.
- opposite: none.
- data: D5 and the engine on days after the freeze; live: yes.
- fastest count: a daily job already exists for TK-939 (`p42-fwdcombo939.timer`) and TK-962 (`p42-shadow962.timer`; «paused with the bot», H-214): their state at 15.12 is **not checked here**.
- rank: 13 (no cost beyond the wait).

**R21 · NEW-11 · the vendor book window of every paper-bot trade (stored by TK-939) as the forward depth check**
- reason: TK-939 keeps a compact L2 window of every bot trade (≈ 0.5 MB each, `/data/tk939/fwd/w/*.npz`, the full measures row per trade); that is the one live-ish record of the book at OUR entries and exits, with no model of the fill.
- move / price: none in money; it feeds R6 / R7 (depth at the signal) and a first leg count for R19 (18 bot trades to 06.12 ≈ 60 legs at 3.2 per trade, «модель»).
- ceiling: n/a.
- opposite: none.
- data: D3 via CHFT (≈ 10 min late: the record is complete only after the fact; **not live**); D5.
- fastest count: read the stored windows: depth within 1 % at each bot entry vs the cap rule, ≈ 10 min srv.
- rank: 11.

### F. Mapped from other traders' systems (SRC-001 / 002 / 003 / 005 / 006 / 007)

**R22 · H-398 / H-414 · half size on a news-driven move, and the scheduled macro release as a calendar cell (SRC-002 P07; SRC-007 AS-R12 / R14 / R16: on CPI / NFP days «пропускать торговлю или хотя бы переносить позицию в БУ»)**
- reason: slippage in the release minute eats a stop-heavy short; the bank row H-414 is the known-in-advance version of the news proxy.
- move / price: counted proxy (C4): first Friday of the month (NFP) 35 trades, 5 stops, −3.53 % (2025 −1.99, 2026 −1.54): skip +0.22 pp a month (never-errs +0.55); CPI / FOMC not counted (no list). Price: a cut below the deposit if «half size» (owner's word).
- ceiling: «измерено» for the proxy; the 35 trades are 5.5 % of the count, both years negative, scan luck of one of 27 cells.
- opposite: trade as usual (the base).
- data: D4 + a calendar list; live: the list is known in advance.
- fastest count: compile the list (≈ 10 min) and count (1 s).
- rank: 12.

**R23 · H-380 / H-376 / H-378 (IMG_6842) · the stop-distance gate (skip when the stop would be wider than 1.2 NATR or price has already left the level by more than 0.5 %) and «position bigger at the same risk when the stop is shorter»**
- reason: a long stop with a small position is the same R; a wide stop on a quiet coin is a worse trade; he sizes by the worst case (adds so that an instant hit of the common stop ends no worse than −0.5 R).
- move / price: our stop is a fixed 2.5 % per lot, the position is the whole deposit, so «bigger at the same risk» is leverage (В-274): not under the headline; the gate is a skip by stop-in-NATR.
- ceiling: not counted: the stop distance in NATR per trade (NATR at the entry is an engine value stored in the base cells), skip count and Σ, ≈ 2 min on srv rows.
- opposite: ×1 everywhere (the base).
- data: D4 (NATR at entry), D1; live: yes.
- fastest count: the 2-min count above.
- rank: 15.

### F2. The bank's «new» rows of IMG_6842 / SRC-002 / SRC-007 mapped onto SIZE and COUNT

| bank row | vessel by its content | carried by | note |
|---|---|---|---|
| H-376 limit sell-back, stop 1 NATR above | wins / size (position bigger at the same risk) | R11, R23 | mirrored E1 |
| H-377 add in profit after the first bounce is sold back | size (leverage at position = deposit) | R8 (owner's word) | В-274 |
| H-378 add sized by the worst case | size | R8, R23 | В-274 |
| H-379 sell-stop one tick below the break candle low | count (a second entry type) | R11 | taker by construction |
| H-380 skip when stop > 1.2 NATR / price left the level > 0.5 % | count (skip) | R23 | not counted |
| H-381 two setup classes with own management | count flows | R10 | needs the class label first |
| H-382 base quality (length / narrowness) as size / skip score | size / count | R8 | TK-1044: no lead, label «not distinguishable» |
| H-385 / H-386 / H-390 absorption / big actor / knife-low cover | wins (exit) | wins part | — |
| H-387 round numbers as a level family | count | R10 | — |
| H-388 take width by regime | wins | wins part | — |
| H-389 raise the filter after a loss streak | count (skip) | R15 | counted, negative |
| H-391 failed pierce mirrored | count (new flow) | R11 | — |
| H-392 scale out / re-sell loop | wins / size | R11, L13 | negative as written |
| H-393 spike-top fade | count (a separate line by his word) | R10 note | VESSELS §3: opened only by the owner |
| H-394 tape acceleration as trigger | count (entry trigger) | R5 | TK-1044 / TK-1052: not distinguishable |
| H-397 cancel the resting limit on a fast approach | fill | R1 | — |
| H-398 half size on news | size | R22 | — |
| H-400 / H-401 / H-402 ride a pushed size, stop behind a wall, take before a wall | stops / wins | other parts | — |
| H-403 / H-404 (SRC-003) stop that survives a one-print wick; fade the pierce when the pushing size is pulled | stops / count | stops part; R11 | — |
| H-405 / H-406 / H-407 (SRC-004) exit-and-re-enter loop, take by the next level, cover alt shorts on a BTC turn | wins / count | R11; wins part | TK-1045 measured H-418: −1.68 pp |
| H-408 (SRC-005) break strength by the level's crowding | count (quality) | R10 | — |
| H-410 / H-411 / H-412 / H-415 / H-416 (SRC-007) BTC confirmation, structure state, health of the move, range vs trend, gap zone | count (skip / size cells) | R10, R17 | no stored feature in `rows.csv` |
| H-413 session blocks and previous-day levels | count (level family and hour cells) | R10, R17 | session split counted (C4) |
| H-414 CPI / NFP / FOMC cells | size / count | R22 | first-Friday proxy counted |
| H-417 (SRC-008) close depth of the break bar | count (quality score) | R8 | — |

Rows with no SIZE / COUNT content (stops, take shapes, exits) are left to the other three parts. SRC-006 R01 (deposit ladder 600 → 10 000: «когда депозит уже становится 5000-7000, меня начинает жестко разваливать») is an independent human observation of the capacity wall of §1.1 (our E+Δ ladder: the level halves between 500 and 5 000 $), not a row.

## 4. Queue, and the thought experiment

### 4.1 What this part alone would have to give for the next rung (3 → 4 % a month at 500 $)

Arms (RULEBOOK §4 item 1): **(1) cancel the cost** = bring the fill back to the engine line (Δ); **(2) lower it bluntly** = fewer taker legs / cheaper legs (R1–R3, R7); **(3) a rule that acts in the moment** = pauses and cells (R14–R17, all negative as written); and, for COUNT, **(4) more trades of the base's kind** (R10–R13). «модель» unless marked; the per-trade values are the stored ones: K5N +0.111 % a trade (60.57 % / 545), 33.7 trades a month; K0N +0.071 % (45.11 / 639) or +0.082 % seen-only (50.47 / 615), 39.2 trades a month; at E+Δ the per-trade value is scaled by (E+Δ) ÷ E of TK-989 (K5N 0.81, K0N 0.73).

| line | level E / E+Δ (2025 / 2026) | gap to 4 from E | gap to 4 from E+Δ | arm 1 alone: Δ back | arm 4 alone: trades a month to close the gap from E | … from E+Δ |
|---|---|---|---|---|---|---|
| K5N + e 500 $ | 3.85 / 3.90 · 3.20 / 3.17 | 0.15 / 0.10 | 0.80 / 0.83 | +0.65 / +0.73 → back on E; short by 0.15 / 0.10 | +1 (+3 … +4 %) | **+9 (+27 %)** |
| K0N + e 500 $ | 3.26 / 3.25 · 2.55 / 2.38 | 0.74 / 0.75 | 1.45 / 1.62 | +0.71 / +0.87 → back on E; short by 0.74 / 0.75 | +9 … +11 (+23 … +28 %) | +24 … +31 (+61 … +79 %) |

Reading: on the K5N line this part alone closes the rung only as a sum — the whole of Δ back (never-errs: needs the real-fill pilot to know) **plus about one more trade a month**, or about nine more trades a month with the fill left at E+Δ. On K0N the fill alone brings the line to E and the rung needs 9–11 more trades a month (a quarter of the count). The never-errs ceilings that could stack above Δ (not additive, overlaps not counted): maker entry +0.78 … +1.07 («модель», R1), the marketable-capped return exit +0.38 … +0.69 (R2 (i), «измерено»), the depth gate +0.7 … +0.9 on line B only (R7), Friday ∪ hour 22 +0.68 and the hour-23 hole +0.10 (R13 / R17, found after the look). **Dilution (C10, «модель», iid per-trade results):** K0N at 39 trades a month has 25.3 % of months below 0 and 42.5 % below 2 %; at 50 / 78 trades 22.9 / 17.4 % and 37.0 / 27.3 % below 2 %; K5N at 34 trades 14 % below 0 (14.0 at 39), at 50 / 78 trades 10.8 / 6.5 % (below 2 %: 27.7 / 21.2 / 12.2 % at 39 / 50 / 78). The observed share of negative months, 4 of 16 for K0N (25 %), equals the model at the observed count: more trades of the same kind lower the share of bad months slowly (the standard deviation grows with √n), they do not make months steady; the stability levers are in the stops part.

### 4.2 The queue (cheapest decisive counts first, then by counted ceiling)

| rank | row | counted ceiling, pp a month (label) | the decisive count and its cost | why this place |
|---|---|---|---|---|
| 1 | — (done in this plan) | C1–C13 | local, < 1 s each | all pause / hour / group / slot counts are made: R14–R16 negative, R9 small, R17 +0.68 found after the look |
| 2 | R4 split of Δ by exit class in pp + size premium | Δ +0.65 … +0.87 (500 $), premium +0.84 … +1.33 (2 500 $) («измерено») | stored legs `/data/tk989/legs` + `round3.txt` weights, ≈ 5 min srv | it tells which exit class carries Δ and so which of R1–R3 can be worth a build |
| 3 | R12 + R13 signals by stage and by hour; R5 delay on the 62 minute-boundary trades | hour hole +0.10; R5 integrity | sig-cache sidecar ≈ 5 min; one `--jobs` pass at four delays ≈ 3 min | an unexplained hole in a 24-hour market and the best part of the base sitting at second 0–1 are integrity questions for every number above |
| 4 | R7 depth gate on E+Δ legs | +0.7 … +0.9 on line B only | join of the < 25 k $ bucket to E+Δ legs, ≈ 5 min srv | the biggest counted skip of the fill vessel; sign on E+Δ unknown |
| 5 | R6 larger k on E+Δ | within MDE; direction positive | re-size on `cap-p1.csv`, ≈ 10 min srv | cheap, and it is the «more size at the same cost» row |
| 6 | R10 level families: events per month | needs +9 … +14 trades a month for +1 pp | minute-bar pass ≈ 10–20 min | the only row that adds trades of a new kind; the count decides whether it is worth a prereg |
| 7 | R17 calendar cells (Friday ∪ hour 22, first Friday, funding clock, sessions) | +0.68 (found after the look) | forward cells on days not yet seen; the calendar list ≈ 10 min | largest counted skip, flagged by its own scan luck |
| 8 | R2 (i) / (ii) return exit order type | (i) +0.38 … +0.69, (ii) +2.6 … +3.7 never-errs, measured −0.09 | the book-vs-tape offset gate ≈ 30–60 min, then ≈ 3 min engine | the biggest ceiling and the weakest measurement: the fill share is the object |
| 9 | R19 real-fill pilot | n/a | 55–110 legs (K0N 2 500 $) ≈ 0.5–0.9 month at the base rate | decides the rung call; needs the owner's word |
| 10 | R1 maker entry | +0.78 … +1.07 («модель») | gate of rank 8, then a through-print count on the tape | the model ceiling is large, the fill share is not counted |
| 11 | R21 stored bot-trade book windows | n/a | ≈ 10 min srv | feeds R6 / R7 / R19 with the book at our own entries |
| 12 | R11 retest family; R22 calendar list | +0.79 [+0.05; +1.67] thin; +0.22 | stored TK-1042 cells; list ≈ 10 min | measured and thin; small |
| 13 | R20 forward cells | n/a | the wait: 13.04.2027 at the earliest for the first label | free, runs by itself |
| 14 | R3 maker far take | ≈ +0.1 … +0.2 («измерено», upper bound) | ≈ 50 lines of Rust + 3.2 min | small lever for the ledger (owner of the number: wins) |
| 15 | R18 calm coins half size; R23 stop-distance gate | −0.19 (R18); R23 not counted | one `--jobs` pass ≈ 4 min; ≈ 2 min | R18 needs the owner's word on a cut |
| 16 | R8 size transfer under a fixed budget | S4 tilt +0.55 [−0.06; +1.14] | derived cells, local ≈ 10 min per sign | needs the owner's word (leverage / cut) |
| 17 | R14 / R15 / R16 pauses and brakes | never-errs +0.49 … +2.42, rule value −0.02 … −0.95 («измерено») | none: done | counted, no money at these definitions; the part that works — no memory in the stop line |
| 18 | R9 second place / slot | +0.24 (K0N), +0.12 (K5N) before the halving | none: done | small lever (< 0.2 after the halving) |

## 5. Weak points, what was not checked, development paths

**Weak points (attacked before leaving).**
1. **Every ceiling is a static replay of stored first-come trades.** A skipped trade frees the slot and the engine may take another one (TK-1040 needed 12–13 fixed-point passes, 0–4 knock-on rows); C6 / C4 ignore it. The never-errs numbers are bounds, the «rule value» numbers are what a plain skip does on those rows, not an engine run.
2. **The per-trade value of added trades is the base's.** New families (R10) and the hour-23 hole (R13) are priced at +0.07 … +0.11 % a trade by assumption; a new family can have another expected value and another stop share.
3. **Hour, weekday, session and group cells are found after the look**: 7 weekdays + 20 hours + 8 groups + 3 sessions scanned; C5 gives the scan luck (22 / 8.8 of 100 on K0N, 3.4 / 2.0 on K5N), and the two lines share ≈ 85 % of the trades, so K5N is no independent confirmation. The groups flip by year (§1.3).
4. **E+Δ is «at most», and Δ is extrapolated from matched legs** (L_E = 0 ms on return exits, n 11 in 2025 for rt); line B buckets (R7) rest on the replay TK-989 found wrong at the top part, so R7's money is an upper edge; line P (R6) lies 0.7–1.05 pp above E+Δ at 2 500 $.
5. **The window is 17 months of one drift** (BTC down in 11 of the 17 months, TK-1001 table); 2025 has 5 months with a book. The 27 unseen days are one episode and the 4th worst of 471 windows, not a rate; I first read them as the worst (my first count printed «4 of 471 as bad» without the dates) and corrected it after listing them (three are Sep 2025).
6. **The bootstrap of §4.1 assumes iid results and the same distribution when the count grows** (lag-1 −0.016 supports the first, nothing supports the second).
7. **`rows.csv` fields:** `age` counts from the first day in the minute store (12.12.2024, floored), not the listing date; `liq30` is a median daily quote volume, not book depth; K5N rows end 08.12 (06.12 for the last trade), K0N 10.12.
8. **The paper bot's state at 15.12 and the forward timers were not checked** (the last card record is TK-939 at 07.12; H-214 says the shadow timer is «paused with the bot»).
9. **One-off count scripts are not committed** (brief scope: two files); every rule is stated in §0.

**Not checked.** Anything on srv (legs, depth buckets on E+Δ, sidecar stage counts, minute-bar event counts, engine passes); real fills; the Binance live depth stream; Binance and Bybit fee tiers beyond the RULEBOOK line; funding for the held far part beyond the engine's stamps; 2025 Jan–Jul (deleted by В-266); the K5N line on days after 06.12.

**Development paths (what part works, why, what next).** (1) The fill line is the largest counted object of this vessel (Δ 0.65 … 0.87 at 500 $; 1.6 … 2.0 at 2 500 $) and the only one with a real-world decider (R19): what works is the engine's entry and return-exit model, which fits the last-print rule to one tick in 97–100 % of the legs; what does not yet exist is a priced resting order, because the vendor book and the tape disagree by 37–66 bps at the return exits — explain that offset, then R2 / R1 become countable. (2) COUNT: the base's trades are a scarce resource (39 a month, the deposit is in a position 0.53 % of the clock), so a new level family or a retest window that adds ≥ 9 trades a month at base-like value is worth the same as the whole of Δ; R10 / R12 / R13 are cheap counts that say whether it exists. (3) Months: the sign of a month is decided by the number of stops (5 of 6 months with ≥ 4 stops are negative, 0 of 11 with ≤ 3), the stop line has no memory, so pauses and brakes cannot find the bad stretch in advance (R14–R16): the lever is the stops vessel, and COUNT only dilutes. (4) Hours / weekday cells (R17) and the hole at 23:00 (R13) are the first ideas to carry onto days not yet seen. (5) Size modulation rows (R8, R18) hold selection value only separate from exposure and need the owner's word on leverage or a cut. Outsiders stay: R3 maker take, R9 second place, R23, R22 and the whole mapped table are small or uncounted and stay in the ledger.
