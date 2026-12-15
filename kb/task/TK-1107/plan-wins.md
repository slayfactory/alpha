# TK-1107 · part WINS — the plan of the vessel «wins» (n × W) of the breakout (P-42)

Date 2026-12-15 · executor of part WINS (one of four: stops · small minuses · wins · size + trade count) · type: edit (a document; no engine run, no srv, no new data) · the card of TK-1107 is written by part 4.

Owner words (verbatim): 15.12 «нужен большой обоснованный план с множеством гипотез на основе сообщающихся сосудов» · «основная аксиома - скорость» · «в среднем вообще нахуй забудь слово» (no bare averages: every number below is shown by part — month / year / kind / group — with its count; negative months and the worst month are named) · 15.12, to this part: «скорость есть на любом этапе. ну кроме планирования. планирование и так недолгий процесс» (so: depth here, speed in every run the plan orders). The frame: `docs/research/VESSELS.md` (row format §2, in-the-moment rules §3, ledger §5, tail read §6, stability §7), `docs/research/RULEBOOK.md` §1–§2 and §5, the framing audit `docs/research/reviews/framing-audit-2026-12-11.md`. His word for this vessel (TK-1028, 12.12): «вытягивание прибыли длинной» and «ретестами я хочу увеличить длинную прибыль и чуть зайти в зону снижения коротких убытков / сообщающиеся сосуды».

Conventions. Money = % of the deposit, position = the whole deposit, no leverage, $500 (so $ = % × 5), Bybit VIP 3 fee (maker 1,4 / taker 3,5 bps) on engine fills, delay 4 ms. «K0N» = base `x_e25_cn` (K0N + e), «K5N» = `k5n_e25`. «16 seen months» = 01.08.2025–13.11.2026 (2025 = 5 months, 2026 = 10,4 months), 615 first-come trades on K0N, 528 on K5N (nested: 527 of the 528 are K0N trades). «Unseen 27 days» = 14.11–10.12.2026, used up by TK-1000…TK-1002 (the K5N window ends 08.12); 11–13.12 reserved, never read; the forward frozen cells start at D0 = 14.12.2026. All numbers are on seen data — «измерено» unless marked «модель» / «догадка» / «не посчитано»; none of them is a test. Result words are labels, never closures (`В-282`): the part that works and the next variants are named in every row.

## 0. Counts made for this plan (stored rows only, local, seconds; one python process at a time)

The owner's coordinator asked for the ceiling counts that cost minutes on rows already on disk to be made, with command, file and row count. Scripts are one-off csv readers (not in the branch); every filter and formula is written here so a count can be redone.

| id | what | file (rows) | filter / formula | check against a stored number |
|---|---|---|---|---|
| C1 | wins n · Σ % by month / year / kind / hold / size, concentration, rolling 27-day windows, quarters, next same-coin trade | `kb/task/TK-1003/data/rows.csv` (1 202 rows; `fc` = 1: K0N 639, K5N 545; entry day ≤ 13.11.2026: 615 / 528) | `cl` = win / small / stop, `pct` = % of the deposit, `kind` rt / trail / stop, `hold_min` | K0N old: 615 trades, wins 334 · +145,29, small 239 · −29,51, stops 42 · −65,31, net +50,47 = `kb/task/TK-1000/data/newdays.md` old-period row and `kb/task/TK-1024/data/monthly.md` Σ; K5N 298 · +134,61 = `kb/task/TK-1024/data/monthly-classes.md` |
| C2 | MFE of wins: own life and raw 24 h, tails, extra fall after exit, time to the 24-h low, MAE after exit, clean far take counts | `kb/task/TK-1026/data/trades.csv` (615 rows), joined to C1 rows by (`sym`, `ent`): 615 of 615 matched, `pnl_pct` = `pct` within 0,01 in all | MFE = 100 × (e8 − pmin) / e8, MAE = 100 × (pmax − e8) / e8, price units of the file; raw 24 h complete for 614 trades (333 wins) | wins 334 · +145,29 again; tail shares equal `kb/task/TK-1026/data/report.md` §B for all trades (24 h MFE ≥ 10 %: 271 of 614 = 44,1 %) |
| C3 | far take alone: Δ of the changed trades by the coin's state at entry | `kb/task/TK-1024/data/changed-far-take-alone-2.5-2-K0N.csv` (324 rows) and `-K5N.csv` (295) joined to C1 rows by (`symbol`, `entry_day`): 0 unmatched; 12 K0N keys carry two trades the same day (first used) | state = `rng24` (the coin's 24-h range before the entry, %, price only), hot ≥ 35, calm < 35; 4 changed trades have no `rng24` | Σ Δ 10,09 % = +0,63 pp a month = TK-1024 far take alone K0N +0,63; K5N 8,77 = +0,55 (card +0,54) |
| C4 | far take alone by month (never-errs month pick) and by the previous day's share of coins down | `kb/task/TK-1024/data/monthly.md` (K0N and K5N blocks, 16 rows each), `kb/task/TK-1001/data/day.csv` (497 days) | Δ month = far take alone − base; state = `share_down_pct` of the day before the entry day, terciles of trades (cuts 32 / 74 %); 323 of 324 changed trades matched | Σ over 16 months +10,02 (K0N) / +8,71 (K5N) = card +0,63 / +0,54 |
| C5 | small minuses and stops: life MFE pool; rt wins give-back | C2 file | life MFE = 100 × (e8 − life_pmin) / e8 | small 239 · −29,51, stops 42 · −65,31 |

Not counted in this plan (it needs srv: the tick store, the vendor book / liquidation files, `pass55.json` of TK-1055): every row below that says «не посчитано» names its count, its rows and its cost in minutes.

## 1. The vessel now

Month % = wins n × W − small minuses n × S − stops n × L. On the 16 seen months, K0N: wins 334 × +0,435 = +145,29 (+9,08 a month; 20,9 wins a month) · small minuses 239 × −0,123 = −29,51 (−1,84 a month) · stops 42 × −1,555 = −65,31 (−4,08 a month) · net +50,47 (+3,15 a month). K5N: wins 298 × +0,452 = +134,61 (+8,41 a month) · small 198 · −24,35 · stops 32 · −48,66 · net +61,60 (+3,85 a month). Wins are the only positive vessel: the stops and the small minuses together give back 65 % of the wins gross on K0N ((4,08 + 1,84) / 9,08) and 54 % on K5N ((3,04 + 1,52) / 8,41); the way to read it is by month, below.

### 1.1 Wins n and W month by month, both lines (source C1; «net» = the whole month, for scale)

| month | K0N wins n | K0N wins Σ % | W % | K0N net % | K0N stops / small n | K5N wins n | K5N wins Σ % | W % | K5N net % |
|---|---|---|---|---|---|---|---|---|---|
| 2025-08 | 13 | +5,40 | 0,42 | −2,14 | 5 / 12 | 11 | +4,27 | 0,39 | −1,96 |
| 2025-09 | 19 | +8,61 | 0,45 | −0,22 | 4 / 18 | 18 | +9,84 | 0,55 | +5,16 |
| 2025-10 | 38 | +14,55 | 0,38 | −0,01 | 7 / 31 | 36 | +14,31 | 0,40 | +0,03 |
| 2025-11 | 37 | +17,30 | 0,47 | +10,46 | 2 / 21 | 31 | +16,88 | 0,54 | +10,38 |
| 2025-12 | 21 | +11,52 | 0,55 | +7,16 | 2 / 17 | 19 | +9,69 | 0,51 | +5,61 |
| 2026-01 | 18 | +11,42 | 0,63 | +5,22 | 4 / 11 | 15 | +10,91 | 0,73 | +6,37 |
| 2026-02 | 24 | +9,19 | 0,38 | +4,28 | 1 / 13 | 21 | +7,86 | 0,37 | +3,36 |
| 2026-03 | 13 | +5,13 | 0,39 | +1,36 | 2 / 15 | 12 | +5,02 | 0,42 | +3,00 |
| 2026-04 | 22 | +10,76 | 0,49 | +3,58 | 3 / 13 | 20 | +8,05 | 0,40 | +4,09 |
| 2026-05 | 27 | +12,61 | 0,47 | +8,48 | 2 / 17 | 23 | +12,16 | 0,53 | +8,31 |
| 2026-06 | 22 | +10,05 | 0,46 | −0,12 | 4 / 18 | 21 | +8,50 | 0,40 | +1,15 |
| 2026-07 | 18 | +7,21 | 0,40 | +1,87 | 2 / 11 | 17 | +7,13 | 0,42 | +3,29 |
| 2026-08 | 19 | +6,26 | 0,33 | +1,90 | 2 / 15 | 16 | +6,08 | 0,38 | +3,81 |
| 2026-09 | 20 | +7,86 | 0,39 | +5,30 | 1 / 10 | 19 | +7,79 | 0,41 | +6,95 |
| 2026-10 | 17 | +3,57 | 0,21 | +0,04 | 1 / 13 | 13 | +2,27 | 0,17 | −1,26 |
| 2026-11 (1–13) | 6 | +3,85 | 0,64 | +3,30 | 0 / 4 | 6 | +3,85 | 0,64 | +3,30 |
| 2026-11-14…30 (unseen) | 5 | +1,35 | 0,27 | +0,52 | 0 / 6 | 5 | +1,35 | 0,27 | +0,54 |
| 2026-12-01…10 (unseen) | 3 | +0,99 | 0,33 | −5,88 | 4 / 6 | 1 | +0,11 | 0,11 | −1,57 |
| **2025 (5 months)** | 128 | +57,39 | 0,45 | +15,26 | 20 / 99 | 115 | +55,00 | 0,48 | +19,23 |
| **2026 seen (10,4 months)** | 206 | +87,90 | 0,43 | +35,21 | 22 / 140 | 183 | +79,61 | 0,44 | +42,38 |
| **unseen 27 days (K5N to 08.12)** | 8 | +2,35 | 0,29 | −5,36 | 4 / 12 | 6 | +1,46 | 0,24 | −1,03 |

Reading by part, not by mean:
- **n of wins a month** (K0N, the 15 full seen months): from 13 (2025-08, 2026-03) to 38 (2025-10), the median month 20; 2025-10 and 2025-11 (38 / 37) are the two months with more than 30. **W by month** runs 0,21 (2026-10) … 0,63 (2026-01).
- **Negative months of the account:** K0N 4 of 16 (2025-08 −2,14 the worst · 2025-09 −0,22 · 2025-10 −0,01 · 2026-06 −0,12), K5N 2 of 16 (2025-08 −1,96 the worst · 2026-10 −1,26). Months ≥ 3 %: K0N 8 of 16, K5N 12 of 16 (one at +3,00).
- **The months that carry the sum (K0N net):** 2025-11 +10,46 (21 % of +50,47) · 2026-05 +8,48 · 2025-12 +7,16 = +26,10, 52 % of the sum in 3 of 16 months; without the best 1 / 2 / 3 months the month is +2,67 / +2,25 / +1,87 (equals `kb/task/TK-1055/data/months55.md` robustness block). **For the wins alone:** 2025-11 +17,30 · 2025-10 +14,55 · 2026-05 +12,61 = +44,46, 31 % of +145,29 — the wins are spread wider than the net.
- **2025 against 2026 (K0N):** 25,6 wins a month × 0,45 in 2025 (5 months: 13 / 19 / 38 / 37 / 21) against 19,7 × 0,43 in 2026 (10,4 months: 18 / 24 / 13 / 22 / 27 / 22 / 18 / 19 / 20 / 17 + 6 in 13 days of Nov). The n of wins fell by a quarter and W by 4 %; the net did not fall in the same proportion because stops fell (20 → 22 stops over 5 → 10,4 months).
- **The last four months show W falling, not n:** W 0,40 · 0,33 · 0,39 · 0,21 for 2026-07 … 2026-10 against 0,38–0,63 before; K5N 2026-10 W 0,17.

### 1.2 By quarter and by kind of win (source C1)

A win is a trade ended in profit: **trail** (the trail exit; the long wins) or **rt** (the return-to-level exit taken in profit; the short wins).

| quarter (days) | K0N wins n | Σ % | W % | trail wins n · Σ % | W of a trail win | rt wins n · Σ % | wins ≥ 1,0 % n · Σ % | trail wins per 30 days |
|---|---|---|---|---|---|---|---|---|
| 2025-Q3 Aug–Sep (61) | 32 | +14,01 | 0,44 | 17 · +12,45 | 0,73 | 15 · +1,56 | 5 · +6,81 | 8,4 |
| 2025-Q4 (92) | 96 | +43,38 | 0,45 | 45 · +36,52 | 0,81 | 51 · +6,85 | 12 · +20,25 | 14,7 |
| 2026-Q1 (90) | 55 | +25,74 | 0,47 | 23 · +22,42 | 0,98 | 32 · +3,32 | 9 · +14,50 | 7,7 |
| 2026-Q2 (91) | 71 | +33,42 | 0,47 | 29 · +26,95 | 0,93 | 42 · +6,47 | 11 · +16,20 | 9,6 |
| 2026-Q3 (92) | 57 | +21,33 | 0,37 | 14 · +13,76 | 0,98 | 43 · +7,57 | 5 · +9,09 | 4,6 |
| 2026-Q4 to 13.11 (44) | 23 | +7,41 | 0,32 | 4 · +3,50 | 0,88 | 19 · +3,91 | 2 · +2,57 | 2,7 |
| unseen 14.11–10.12 (27) | 8 | +2,35 | 0,29 | 3 · +1,33 | 0,44 | 5 · +1,01 | 0 | 3,3 |

- **Whole 16 months (K0N):** trail wins 132 · +115,60 (W +0,876, hold median 2,2 min, p90 21,5 min) = 40 % of the wins n and 80 % of the wins money; rt wins 202 · +29,69 (W +0,147, hold median 0,28 min, p90 7,9 min) = 60 % of n and 20 % of the money. K5N: trail 124 · +107,63, rt 174 · +26,98.
- **What the table shows:** W of a trail win is steady (0,73–0,98); what dropped in 2026-Q3 / Q4 is the n of trail wins (29 in Q2 → 14 in Q3 → 4 in the 44 days of Q4) and with it the wins ≥ 1,0 % (11 → 5 → 2 → 0 in the unseen days). The long wins are the part of the vessel that thinned.
- **How long a win lives (K0N, hold in minutes → n · Σ %):** < 0,1: 92 · +30,03 · 0,1–0,6: 76 · +28,29 · 0,6–2: 48 · +25,43 · 2–5: 54 · +26,25 · 5–15: 37 · +20,65 · 15–60: 24 · +14,00 · > 60: 3 · +0,63. Half of the wins (168 of 334) are over in 36 s and carry 40 % of the wins money; 61 wins live 5–60 min and carry 24 %; 3 wins live over an hour.
- **Size of a win (K0N, % → n · Σ %):** < 0,1: 90 · +5,15 · 0,1–0,2: 73 · +10,12 · 0,2–0,4: 61 · +16,61 · 0,4–0,8: 46 · +26,13 · 0,8–1,5: 46 · +50,51 · ≥ 1,5: 18 · +36,77. The 64 wins ≥ 0,8 % are 19 % of the wins n and 60 % of the wins money; the 90 wins under 0,1 % are 27 % of n and 3,5 % of the money.

### 1.3 The 27 unseen days, wins only (sources C1, `kb/task/TK-1000/data/newdays.md`, `kb/task/TK-1001/data/report.txt`)

- **K0N 14.11–10.12:** 24 trades, wins 8 · +2,35 (W 0,29), small minuses 12 · −1,36, stops 4 · −6,35, net −5,36; win rate 33 % against 54 % on the 16 seen months. At the seen rate (334 wins in 470 days) 27 days give 19 wins; 8 were taken. K5N 14.11–08.12: 17 trades, wins 6 · +1,46, stops 1 · −1,26, net −1,03.
- **The eight wins:** KAVAUSDT 17.11 trail +0,25 · MMTUSDT 20.11 rt +0,25 · ELSAUSDT 21.11 rt +0,35 · VVVUSDT 23.11 trail +0,30 · MMTUSDT 27.11 rt +0,20 · ENAUSDT 04.12 rt +0,10 (38 min) · FIGHTUSDT 06.12 rt +0,11 · POWERUSDT 10.12 trail +0,78. No win ≥ 1,0 %; three trail wins W 0,44.
- **Is it outside what the seen months did?** On 444 overlapping 27-day windows of the seen months (by entry day; about 17 non-overlapping blocks): wins n ≤ 8 in 2 windows (start 18.08.2025: 22 trades, 8 wins, net −2,58; start 28.02.2026: 22 trades, 8 wins, net −1,47 — two separate episodes); wins Σ ≤ 2,35 in 2 windows (the minimum 2,28); trades ≤ 24 in 39; net ≤ −5,36 in 3 windows (start 11.09, 26.09, 27.09.2025: one episode, −6,09 at the worst). So: as few wins happened twice before (and ended positive on the next window), and the net of −5,36 once; what is new is the stop line, not the wins n — the 4 stops of 24 trades sit in the stops vessel. «Regime change» is a guess; two seen episodes of 8 wins in 27 days say that n of wins alone does not separate it.
- Month-level link with the market is not there: the month result against the median coin of our 539 coins has Spearman ρ +0,13 [−0,30; +0,52] (17 points, TK-1001 `report.txt`), against BTC +0,08.

### 1.4 How far wins go after our take — the MFE table (source C2, 333 base wins with a complete raw 24 h window; price move in % of the lot-0 entry fill; a short: MFE = the farthest fall)

| | own life (exit rule on), mean MFE | raw 24 h mean MFE | raw 24 h MFE ≥ 4 % | ≥ 6 % | ≥ 10 % | ≥ 15 % | ≥ 20 % | ≥ 30 % |
|---|---|---|---|---|---|---|---|---|
| wins, all (333) | 1,41 | 10,95 | 82,9 % | 71,2 % | 44,4 % | 22,8 % | 12,6 % | 3,3 % |
| wins by trail (132) | 2,30 | 11,71 | 87,1 % | 76,5 % | 50,8 % | 28,0 % | 12,1 % | 3,8 % |
| wins by rt (201) | 0,83 | 10,45 | 80,1 % | 67,7 % | 40,3 % | 19,4 % | 12,9 % | 3,0 % |
| not wins: small + stops (281) | 0,31 | 10,83 | 79,4 % | 66,2 % | 43,8 % | 19,6 % | 10,3 % | 3,2 % |
| same coin, random moment (twin, 1 831 draws; `report.md` §B) | — | 7,99 | 60,5 % | 46,9 % | 27,5 % | 13,0 % | 7,8 % | 2,6 % |

- **Own life against raw:** a win keeps 31 % of its own-life MFE (rt 18 %: 0,147 of 0,83; trail 38 %: 0,876 of 2,30), and 4 % of its raw 24-h MFE (Σ realised 144,8 against Σ raw MFE 3 646 pp over 333 wins). The fall that follows our exit is large: the 24-h low is 4 / 6 / 10 / 15 % deeper than the own-life low in 75 / 60 / 36 / 18 % of the wins (mean extra fall 9,5 %, median 7,6 %).
- **It is not a property of wins:** the trades that were not wins have the same raw MFE (10,83 against 10,95); both are above the same-coin random moment (7,99): the continuation is the coin's own movement after a level break, whether our exit made a win or not. That is why a far part is a bet on the coin, and a rule to «keep the profitable trades running» has no support from the MFE table alone.
- **Per year (wins, raw 24 h):** 2025 n 128: mean MFE 10,4 %, ≥ 10 % in 39,8 %, ≥ 20 % in 9,4 % · 2026 n 205: mean 11,3 %, ≥ 10 % in 47,3 %, ≥ 20 % in 14,6 %.
- **When the low comes:** of the 237 wins with a 24-h fall ≥ 6 %, the low is at 450 / 833 / 1 297 minutes after the entry (p25 / p50 / p75): hours, not seconds. A far part waits 8–22 hours for its target; it is a position of the next trading day, and it meets the next squeeze.
- **The price side (MAE after entry, raw 24 h):** 217 of 333 wins (65 %) see a rise ≥ 4 %, 172 (52 %) ≥ 6 %, 125 (38 %) ≥ 10 % within the 24 h (not wins: 74 / 58 / 39 %). A held far part is stopped by what half of the wins do next.
- **Clean far takes (raw 24 h, extremes only, no pre-emption by the next entry; «clean» = the take distance reached and the far-stop distance never reached; the upper bound = the take distance reached at all):**

| take X · far stop S | wins clean (of 333) | all trades clean (of 614) | take reached but stop distance also reached | of those: low before high (tmin < tmax) |
|---|---|---|---|---|
| 4 % · 6 % | 156 | 268 | 231 | 137 |
| 4 % · 10 % | 196 | 349 | 150 | 103 |
| 6 % · 10 % | 170 | 308 | 115 | 76 |
| 10 % · 6 % | 97 | 165 | 106 | 54 |
| 10 % · 10 % | 111 | 206 | 65 | 43 |

  The engine's A-pre cell p10k4 (a +10 % take, a 6 % far stop, to the next first-come entry) printed 135 takes · +503 $, 202 pre-empted · +137 $, 239 far stops · −493 $, 34 caps · +37 $ over 610 keys (`kb/task/TK-1055/data/kinds55.md`): the pre-emption by the next entry removes the long waits that the raw 24 h table counts (165 clean, 271 at the most for 10 % · 6 %).

### 1.5 How concentrated the money is (K0N / K5N; source C1)

| the best wins taken out | wins Σ taken out | share of the wins Σ | the month without them, K0N (pp, over 16 months) | K5N |
|---|---|---|---|---|
| none | — | — | +3,15 | +3,85 |
| top 3 | 9,35 | 6,4 % / 6,9 % | +2,57 | +3,27 |
| top 5 | 14,08 | 9,7 % / 10,5 % | +2,27 | +2,97 |
| top 10 | 23,89 | 16,4 % / 17,8 % | +1,66 | +2,36 |
| top 20 | 39,71 / 39,25 | 27,3 % / 29,2 % | +0,67 | +1,40 |
| top 50 | 75,22 / 72,98 | 51,8 % / 54,2 % | −1,55 | −0,71 |

- **Trades:** the ten biggest wins are all trail wins: EVAAUSDT 16.11.2025 +3,65 · GWEIUSDT 26.07.2026 +3,13 · GIGGLEUSDT 04.11.2025 +2,57 · HEMIUSDT 20.08.2026 +2,47 · RIVERUSDT 18.01.2026 +2,27 · SWARMSUSDT 15.05.2026 +2,11 · GUNUSDT 15.01.2026 +2,11 · OLUSDT 01.11.2025 +1,94 · 4USDT 18.04.2026 +1,90 · AIAUSDT 25.09.2025 +1,75. Ten trades of 615 are 16 % of the wins Σ and 47 % of the net (23,89 of 50,47); take the 20 best out and the account is +0,67 a month; take the 50 best out (8 % of the trades) and it is negative.
- **Coins:** wins come from 200 coins (K0N); the five coins with the most wins Σ — EVAAUSDT 4 · +4,62, PIPPINUSDT 8 · +4,34, 4USDT 8 · +3,54, BSBUSDT 5 · +3,51, RIVERUSDT 4 · +3,47 — carry 13,4 % of the wins Σ (K0N), 14,1 % (K5N). Concentration by coin is low; by trade it is high.
- **Months:** above (3 months = 52 % of the net, 31 % of the wins Σ).
- **By the coin's state at entry (C1 + C2; the 35 % cut is the H-371 cut, chosen after the look):** hot coins (24-h range ≥ 35 %): 205 of 610 trades, wins 125 (win rate 61 %) · +59,96, W 0,48, net +34,58 (2025: 76 trades, WR 57 %, W 0,50; 2026: 129 trades, WR 64 %, W 0,47); calm coins (< 35 %): 405 trades, wins 205 (WR 51 %) · +84,09, W 0,41, net +14,72 (2025 W 0,42, 2026 W 0,40). The hot third of the trades makes 42 % of the wins Σ and 70 % of the net; its W is 17 % larger, its win rate 10 points higher, its trail-win share the same (48 of 125 = 38 % against 83 of 205 = 40 %). Raw 24-h MFE of its wins 13,1 % against 9,6 %.

### 1.6 What the vessel says in plain words

1. Wins give +9,1 pp a month of gross (K0N) and the stops and small minuses take 5,9 — 65 % of the wins are eaten before the account sees them; a +1 pp lift of the wins vessel is +11 % of its gross.
2. 80 % of the wins money is 132 trail wins in 16 months (8 a month); 60 % of the wins n are rt wins that bring +0,147 each. The vessel is two vessels: many tiny wins and a few long ones.
3. The long ones are the supply that is thinning in 2026-H2 (trail wins per 30 days 14,7 → 9,6 → 4,6 → 2,7); W of a long win is steady, n is not.
4. After our exit the coin goes on (raw 24 h MFE 11 % against 1,4 % in our life), but it goes on after non-wins just as far, and half of the wins meet a rise ≥ 6 % within the same 24 h: the continuation is paid for in stops.
5. Concentration is by trade, not by coin: 10 trades = 47 % of the net.

## 2. Measured so far — every lever already counted on this vessel

pp a month at 500 $, K0N 2025 · 2026 / K5N 2025 · 2026 unless marked. «Took» = what it took from the other vessels. «Part that works» is named; labels are the cards' and the critics', never a closure.

| lever | number by period | took from the other vessels | part that works | label · card |
|---|---|---|---|---|
| **Far take alone ×2** (the whole ladder ×2, stop 2,5 %) | +1,38 · +0,28 · +0,65 · +0,50; 16 months K0N +0,63 [0,00; +1,38], K5N +0,54 [−0,02; +1,22]; the stored cells of the ledger +1,38 · +0,16 · +0,64 · +0,39 | wins n 334 → 254, Σ wins +145,3 → +166,9; small minuses 239 → 319, Σ −29,5 → −41,1; win rate 52 / 56 → 39 / 43 %; stops unchanged (42) | win → win (87 + 132 trades, +30,7 pp), 2025-11 +5,86 and 2026-05 +3,67 and 2026-01 +2,79 carry it; pays in the sharpest falling months (down tercile +1,80, mid +0,41, up −0,01, 5 months each) | «unclear, leaning false plus as a standalone lever; true plus possible as a regime lever» (critic) · TK-1024, TK-985 |
| **Ladder × M** (stop 2,5 %, K0N Δ 2025 · 2026) | ×0,5 −2,59 · −1,50; ×0,75 −1,27 · −0,34; ×1,5 +0,98 · −0,15; ×2 +1,38 · +0,28; ×2,5 +1,55 · +0,27; ×3 +1,48 · +0,22; ×4 +1,47 · +0,15 (cells `cn_s2p5_m*`, `kb/task/TK-1024/data/cells-K0N.md`) | nearer ladder makes more wins (×0,5: 163 + 242) with W much smaller; ×2–×4 plateau; reach of ≥ 1 take 52 / 53 % at ×1, 36 / 31 % at ×2, 12 / 13 % at ×4 | a plateau, not a spike; nearer ladders are negative in both years | direction · TK-1024 |
| **Which half of the ladder** (block B, Δ K0N 2025 · 2026 · K5N 2025 · 2026) | far end only (1;10) +0,21 · −0,21 · +0,22 · −0,16, (1;15) ≈ 0 · near end (2;5) +1,21 · +0,57 · +0,56 · +0,73 · (3;10) +1,56 · +0,33 · +0,57 · +0,54 · take share q25 +1,28 · +0,16 · +0,54 · +0,39, q75 +1,49 · +0,41 · +0,75 · +0,60 · trail ×4 / ×4 +0,74 · +0,83 · −0,44 · +0,97 | as the far take | **the money sits in the near continuation (1 → 2 NATR); the far tail 5 → 10 NATR adds ≈ 0** | «mixed» as written; descriptive, found after the look · TK-1024 amendment 1 |
| **Far take 10 NATR with a fallback exit** (H-232) | ≈ +1 000 $ a year on both bases both years (old base) | new stops 301, DD × 2–4 in 2026, far-hit drought Nov–Dec 2026 | the continuation exists; it needs a bounded far part | «не ясно» · TK-865, TK-914, TK-918, TK-929 |
| **First take at 2 NATR instead of 1** (H-205, `t_low`) | ΔΣ rises with `t_low`: 0,5 −13,9 $, 2 +18,3 $, z +2,46; one of 34 cells, Holm p 0,0070 does not reject; values > 2 never tested; not re-run on R2 | not read | monotone in `t_low` | «не ясно» · TK-618 |
| **Far part to the next entry (A-pre sleeve), fp 10 %** | p10h0 (no take, structure alone) +1,12 [−0,46; +2,84] (2025 +0,69 · 2026 +1,32); p10k6 +1,11 [−0,34; +2,51] (+0,19 · +1,53), without its 10 best paired trades +0,13 [−1,26; +1,47]; **p10k4 (a +10 % market take) +2,22 [+0,83; +3,55] (+0,88 · +2,83)**, its own gain over p10h0 +1,10 [−0,04; +2,14] (+0,19 · +1,51), 91 % of it in 10 keys, 38 % in 2026-02, +0,10 [−0,98; +1,14] without them; dial fp 5 / 10 / 20 linear +0,50 / +1,11 / +2,34 | far stops 239 · −493 $ (−6,2 pp a month in the stops vessel) against far takes 135 · +503 $ (+6,3), pre-empted 202 · +137 $, caps 34 · +37 $; stops 42 → 240; the 2025-08 hole −3,51 pp (16 far stops −6,71 in every k cell); «перехай» (days to a new high) 49 → 57 | the cap makes it steady: V < 0 in 3 of 16 months, the account ≥ +2 % in 14 of 16; 67 reversal keys saved +2,49, 76 continuation keys given up −1,39 | «плюс, не отличим от волатильности» (p10k6, p10h0), «candidate» by the written ladder for p10k4 which the critic says cannot fail — a direction · TK-1053, TK-1055 |
| **The far part by the base trade's kind (stored step 0, p10k6 / p10h0, $ on $500 over 16 months)** | after a trail win (132 keys) +64,3 / +49,9 $; after an rt exit with ≥ 1 take (192) −16,4 / −20,2; after an rt exit with no take (249) +34,8 / +40,8; after a base stop (42) +6,4 / +19,3 | far stops of the 132 trail-win keys 36 (27 %), of the 249 rt-no-take keys 99 (40 %) | **the far part earns after the best base trades** (trail wins) and loses after rt wins that had banked a take | descriptive, `kb/task/TK-1055/data/step0.md` §2 |
| **Maker take at 30 NATR / maker against market twin** | p10n30 +1,22 [−0,17; +2,75]; maker beats market per touch +18,7 [+11,3; +26,8] bps (N 20, n 168), +22,3 [+11,8; +35,3] (N 30, n 81); ≈ +0,1…+0,2 pp a month at fp 10 | none | the touch line is a plus; invisible in money | «unclear» · TK-1053 |
| **His SMA20 hold of the far part (H-383)** | C1 −0,45 [−2,57; +1,77]; F1n (structure without the far-part return exit) +2,84 pooled [−5,13; +11,24], not better than H0 / H2, two crash months carry F0n / F1n | DD 28–63 % in the F cells | the structure (hold without the return exit) carries money; his rule is not better than a plainer hold | «no money at this definition» for the rule; «не ясно» for the row · TK-1045, TK-1053 |
| **Adaptive trail R2, trail by a limit, round-number targets, take grid, wider take on futures-only coins** (H-235, H-236, H-237, H-234, H-233) | H-235: out of selection −76,4 / −6,2 / −17,4 $ for three trail shapes; H-236: not worse than the base, better in 0 of 12 | not read | none found on the old base; never re-run on the A-pre structure | «не работает» at the measured definition · TK-799, TK-801, TK-652, TK-827, TK-842, TK-650, TK-915 |
| **Exit at the end of a long-liquidation cluster** | −0,71 (K0N) / −0,42 (K5N) pp a month, never-errs +0,83 / +0,73; part: 75 trades touched, stops +4,00 % (4), small −0,44 (11), **wins −14,54 % (60: 26 gain +8,23, 34 lose)**; «do not take profit while long liquidations run» −0,00 | cutting a win at the cluster end gives up more than the 4 stops save | clusters sit mostly in wins (61 of 78 A trades are wins, by construction: a fall is a winning short) | «не ясно» for the market row; no money at the one definition · `docs/findings/events-stage1b-2026-12-11.md` §6 |
| **BTC bounce cover** (H-418) | B1 −1,68 [−2,56; −0,85] pooled; B2 −1,31, B3 −0,46, B4 −0,44 | cuts stops 42 → 20 but 46 of 52 market exits are negative and long wins are cut | the stop cut; the object (a short that lives hours) is the held far part, not the base trade | «no money at this definition» · TK-1045 |
| **Price paid in wins by stop-side levers** | stuck-short exit 60 s + 10 % stop: wins 334 → 287 (Σ +145,29 → +125,72); with the far take wins 217 (+146,82), small minuses 401 · −79,63 (16 months); stalled approach exit: 44 cells −0,86 … −4,38, stop line cut +1,8 … +3,4 while wins pay −1,5 … −7,1; time exit −0,68 … −3,9; hot-coin skip −1,03 / −0,50 pp a month (K0N 2025 / 2026), non-stop money −28,2 / −36,6 % | these are the wins side of the stops vessel's levers | each stop-side lever must print its wins line beside | `kb/task/TK-1000/data/newdays.md`, framing audit, TK-1003 |
| **Re-entry after the return exit** | unstabbed: 5 of 454 K0N / 5 of 382 K5N exits (0,32 a month), never-errs 0,14 pp a month; cooldown removed 20 re-entries, never-errs 0,55, as first entries 0,11; stabbed: 2025 negative in 30 of 30 cells (best −0,24 on E, −1,24 on E + Δ), return line at the level with a take of 3 NATR +1,63 / +0,82 in 2026 and −2,17 / −3,17 in 2025 (twin −0,11 / −0,55), 7 of 16 months positive | none (no engine key) | 89 % of return exits are stabs (S2: the engine kills the level on a minute pierce, no phase-1 signal of the key ever follows a stab: 0 of 404 K0N, 0 of 338 K5N exits); after our exit the price made a new low beyond the earlier one within 60 min in 343 of 398 K0N S2 exits (86 of 100), beyond it by > 100 bps in 241 | «true minus» for 2025, one year for 2026, no edge over the mirror long · TK-992 (`docs/findings/reentry-after-return-2026-12-11.md`, `docs/research/reviews/tk992-critic-2026-12-11.md`) |
| **Return to the level after the break: the re-sell lever** (D0 on 439 breaks of the 615 setups) | the return reaches the level in 78 % [74, 81], 50 bps below in 90 %; touch-and-turn 23 %; never back to L 24,8 % → 11,2 % from 2026-08; money per fill with a 1 s latency: A0 (at L) −11,8 [−18,6; −4,7], A3 −12,8, A4 −14,6 bps, 12 of 15 months negative; touch lines A3 +6,7, A4 +3,6 bps live in the fills ≤ 3 ms after the break print | 34 / 53 / 75 extra fills over 16 months at 30 / 50 / 75 bps below L; the base is already closed at the break print in 286 of 439 (65 %) | the touch plus exists; it sits in the first 3 ms (110 of 129 A3 fills) — out of reach from srv (model 0,23 s) | «latency-bound» label; direction · TK-1056 v6 |
| **Second setup on the same coin after a win** (H-308) | not-taken pool 15 signals in 72 h; **count made now (C1, K0N):** the next trade of the same coin within 24 h of a win: 11 trades, 5 wins, 1 stop, Σ −0,88 (K5N 8, 4 wins, 1 stop, −0,79); within 72 h: 31 trades, 19 wins, 3 stops, Σ +1,52 over 16 months (K5N 24 · 16 wins · +1,50) | none | win rate 61 % in the 72-h class against 54 % on all trades | «не работает» → a small lever for the ledger · TK-875, TK-917 |
| **Far take on busy coins** | −0,27 / +0,71 (K0N), −0,27 / +0,78 (K5N): flips by year | — | — | struck from the ledger · TK-997 |
| **Far take by the coin's 24-h range at entry (count made now, C3)** | K0N Σ Δ over the period: calm coins +7,67 (2025, 91 trades) · +3,73 (2026, 116); hot coins −0,73 (38) · −0,17 (75); K5N calm +4,00 · +5,65, hot −0,73 · +0,26 | none | the far take's money is on the calm coins; on the hot coins it is ≈ 0 | «найдено после взгляда» — the 35 % cut is H-371's; a lead, row W-02 |
| **Single-lot first-passage map** (TK-1028, 289 cells (take T, stop S), 24 h hold) | S 6 × T 10: E per trade +1,82 [+1,14; +2,49] (2026), +0,0 … +0,5 % in 2025 (chance-sized: interval above 0 in 10 of 256 cells, 189 in 2026); the long profit grows with T (S 6: +40 → +106 pp a month 2025, +28 → +91 2026) and is paid in the long loss 1 : 1 (2025), 3 : 2 (2026) | at about 4 × the engine's risk per trade | the 2026 plateau T 4–10 × S 6–12; the edge builds with time (1 h +0,35, 4 h +0,8, 24 h +1,1 … +1,8) | «a lead on 2026, not money» · TK-1028 |
| **Book depth at the deposit** (size vessel, for the scale of W) | K0N + e: 3,3 % at ≈ 500 $, 2,2 % at 2 500 $ (TK-984 states 2,2–2,9 % by line and year), and below 2 % at 5 000 $ | the exits of wins pay the depth | — | TK-984 |

Counted «no money at the tested definition» is not in the ledger sum (`VESSELS.md` §5); the ledger lines of this vessel are the far take (+1,38 / +0,16 / +0,64 / +0,39) and, with the stop, +2,30 / +1,34 / +1,36 / +1,39.

## 3. Hypotheses — rows of the vessel «wins»

Each row is a VESSELS §2 row. Fields: **id** (bank H-NNN, source SRC, or NEW) · **reason** · **move** (pp a month at 500 $ and its price in the other vessels) · **ceiling** (an existing count, or «не посчитано: the count, on which stored rows, cost in minutes») · **opposite** · **data** (what SEES the object; stored since; does the bot get it live — the paper bot `p42-fwdbot` runs the engine every 5 min on collector data; no order-send path exists in `src/`; the collectors are stopped now) · **twin** (by price alone, for a rule that acts in the moment) · **fastest count** · **rank** (queue, §4). Every row is «found after the look» where it rests on seen cells; none is a result.

### A. A bigger W

**W-01 · H-205 reopened + TK-1024 N4 · the near continuation, titrated** (bank «не ясно»)
- reason: in the first fall after a level break the lower half of the ladder (1 → 2 NATR) sells a fall that goes on; moving the first rungs from 1 to 2 NATR keeps it (win → win 87 + 132 trades in the far-take cells). The far tail adds ≈ 0.
- move: the stored cell (2;5) = +1,21 · +0,57 · +0,56 · +0,73 (K0N 2025 · 2026, K5N 2025 · 2026); over 16 months K0N +0,77, K5N +0,68 («модель»: the four stored period values weighted 5 / 11 months). Price: the far-take family turns wins into small minuses (K0N 239 → 319 small, win rate 52 → 39–43 %); the cell (2;5) moves the lower half of the ladder from 1 to 2 NATR (TK-1024 block B).
- ceiling: counted as the cell itself; the whole ×2 ladder is +0,63 [0,00; +1,38] so the near end carries more than the whole. The titration (`t_low` 1,25 / 1,5 / 2 / 2,5 × `t_high` 5, share q) — «не посчитано»: 4–6 new engine cells, ≈ 190 s a 14-window batch on srv (TK-1055 wall).
- opposite: a nearer ladder (×0,5 / ×0,75): counted negative both years (−2,59 · −1,50 / −1,27 · −0,34).
- data: tick store (`ev_tape`) since 28.06.2025; the rungs are resting limits (live order path: none); the paper bot yes.
- twin: not a rule in the moment; the plain comparator is the whole ladder ×2.
- fastest count: engine cells through the resident `--jobs` engine (one engine at a time, 8 threads), the cell queue after TK-1054 part 2; read per month with the stability set (months < 0, worst, top-5 out).
- rank: 2.

**W-02 · NEW (count made now) · the far take only on calm coins**
- reason: the far rungs pay where a quiet coin starts a fall and goes on; on a coin that already ran (24-h range ≥ 35 %) the fall is volatile and the far rungs are hit by squeezes («догадка»).
- move: C3: far take alone, K0N Σ Δ 2025 · 2026: calm +7,67 (n 91) · +3,73 (n 116) = +11,40 pp = **+0,71 pp a month**, hot −0,73 (38) · −0,17 (75) = −0,90 = −0,06 pp a month; K5N calm +4,00 · +5,65, hot −0,73 · +0,26. Skipping the ×2 ladder on the hot coins adds +0,08 pp a month to the ×2 on all (+0,63) — the hot coins are where the base earns (+34,58 of +49,30), so their ladder stays ×1. Price: none new; the 125 wins of the hot coins keep W 0,48.
- ceiling: counted: +0,71 against +0,63 = +0,08 pp a month (a small lever for the ledger, < 0,2); but the sign matters: the far take is not a hot-coin lever. For the cell «both 6 %; ×2» the hot coins flip (2025 −2,94, 2026 +4,75): the state is not stable.
- opposite: ×2 only on hot coins: −0,06 (counted).
- data: the coin's 24-h range at entry from the tape, since 28.06.2025; the bot gets it live (the engine's own prints).
- twin: it is already by price alone.
- fastest count: done on stored rows; the same split on the W-01 cells costs the W-01 batch (≈ 190 s).
- rank: 6 (small, but cheap to carry).

**W-03 · H-374 (wins side) + H-388 + TK-1024 N2 · the ladder scale by the market state known at the entry**
- reason: the far take pays in the sharpest falling months and loses in the quiet and up ones (H-388: sideways = smaller takes closed at once, trend = wider takes).
- move: not claimed. Counted description (C4): far take alone minus base per month, K0N: 8 positive months (+17,95 pp) and 8 negative (−7,93), net +10,02 = +0,63 a month; K5N 8 / 8: +15,49 / −6,78 = +8,71. **A never-errs pick of the months** (the ladder ×2 only in the positive ones) = +1,12 (K0N) / +0,97 (K5N) pp a month — «hindsight bound, the plain number beside it is +0,63 / +0,54»; the TK-1024 month terciles by the alt-market return (down +1,80 · mid +0,41 · up −0,01, 5 months each) say the sign is a state, but at the day level the same Δ by the previous day's share of coins down (terciles by trades, cuts 32 / 74 %, 2025 · 2026, Σ Δ over the period): ≤ 32 %: +5,71 · −1,64; 32–74 %: +1,57 · +6,16; > 74 %: −0,32 · −1,37. The hard-falling day is not where it pays: the month-level and the day-level state do not agree («found after the look»; 323 changed trades).
- price: in the months where ×2 is off the far take's +64 $ of small minuses is not paid.
- ceiling: counted: +1,12 / +0,97 never-errs (hindsight) against +0,63 / +0,54 always; headroom +0,49 / +0,43 pp a month if the sign of the month were known at its start; it is not.
- opposite: ×2 only in the months the rule calls up / quiet: tercile up −0,01 (counted ≈ 0).
- data: the alt-market state from the 539 coins' minute bars (tape, since 28.06.2025); the paper bot has the tape of all coins; no event feed needed.
- twin: the coin's own 24-h range (W-02), BTC's 1 h / 4 h move (H-251 as a skip was «не работает»; as a ladder switch it is untested), time of day.
- fastest count: the per-day state join is done (C4); the rule as an engine key needs a ladder switch keyed by the state (a small engine change, «не посчитано»: ≈ 40 lines of Rust as for R1, cost one engine batch after it).
- rank: 7.

**W-04 · H-419 / H-420 development + H-109 · the split exit of the far part: bank the reversals, keep the continuations**
- reason: the +4R take on the far part saves 67 keys that the 6 % far stop would take (+2,49 pp a month) and gives up 76 continuations (−1,39 pp a month); a split — half at +4R, half to the next entry or to +6R, or a trail armed at the +10 % touch — keeps the 76 and banks the 67. H-109 («close the base part at 1:1, trail the remainder further», «не ясно», old exit-sim, never re-tested) is the same shape.
- move: p10k4's own gain over holding with no take is +1,10 [−0,04; +2,14] (91 % in 10 keys, +0,10 without them). A split can recover at most the 76 given-up continuations: **ceiling +1,39 pp a month above p10k4** (counted from the card; never-errs: every key calls hold or take right). Price: far stops stay (239 · −6,2 pp a month in the stops vessel); the 2025-08 hole stays (−3,51). **[v3, Wave 1 (1A): the plain half split measured +1.67, i.e. −0.55 below p10k4 (+2.22); oracle − p10k4 = +2.04 against the +1.39 counted from the card.]**
- ceiling: counted +1,39; thin because the gain it rests on is 10 keys. The split model on stored rows — «не посчитано»: srv `/data/tk1055/out/` (stored p10k6 / p10h0 / p10k4 rows and `pass55.json`), ≈ 3 min, no engine.
- opposite: no take at all (p10h0 +1,12): counted.
- data: tick store (the take is a market exit at the first print ≥ the touch + 4 ms; a trail needs the path); live: the paper bot; a resting order is not available.
- twin: price alone is the rule itself (a fixed take distance); the twin of «hold the half» is «take the half at +4R» (p10k4).
- fastest count: stored-row model on srv (3 min), then one engine batch (needs a split key, ≈ 40 lines of Rust), 190 s.
- rank: 3.

**W-05 · H-420 path 1 · the cap placed from the far part's own tail (MFE before the stop), and p05k4**
- reason: the cap (+10 % = +4R) and the far stop (6 %) were set from a grid; the first passage of the far part on the 239–258 far stops tells whether a take at +5 / +7,5 / +10 % would have fired first (the k-curve of TK-1053 + TK-1055 still rises at its edge). p05k4 (fp 5 with the +4R cap) is «the small steady variant» his words allow: «необязательно большие».
- move: the pool is the far-stop line: 239 · −493 $ = −6,2 pp a month (the stops vessel); the wins side is what part of it turns into takes. p05k4 has no stored cell; the dial is linear by construction (p05k6 +0,50, p10k6 +1,11, p20k6 +2,34), so half of p10k4 is +1,11 and half of its worst month −1,75 («модель», arithmetic only).
- ceiling: «не посчитано»: the count of far stops that touched +5 / +7,5 / +10 % first — rows `pass55.json` + the 239 stopped far parts on srv, ≈ 1–3 min, no engine. The raw-24-h count beside it (§1.4): for 10 % · 6 % 165 clean and 271 at the most of 614.
- opposite: a looser far stop with the cap (S 8 %): p10k6s3 / s4 (3 / 4 % stops) are the tighter side, +0,14 / +0,04 and 380 / 340 stops (counted); S 8 % is untested.
- data: tick store since 28.06.2025; paper bot yes.
- twin: not a rule in the moment.
- fastest count: the stored first-passage read (the TK-1028 style single pass is 544 s for 626 rows; here ≈ 1–3 min on stored arrays).
- rank: 1 (cheapest, decides W-04, W-05, W-06, W-10).

**W-06 · NEW (count made now from stored step 0) · hold the far part only after the best base trades (a trail win), R1 as an engine key**
- reason: the stored table of the far part by the base trade's kind: after a trail win (132 keys) +64,3 / +49,9 $ (p10k6 / p10h0) = **+0,80 / +0,62 pp a month**, with 36 far stops of 132 (27 %); after an rt exit with ≥ 1 take (192 keys) −16,4 / −20,2 $ (−0,21 / −0,25 pp); after an rt exit with no take (249) +34,8 / +40,8 (+0,43 / +0,51); after a base stop (42) +6,4 / +19,3. R1 (keep the far part only if the base row banked ≥ 1 take = trail wins + rt-with-take, 324 keys) is +0,60 on this table; **trail wins alone +0,80**.
- move: +0,80 pp a month for 132 keys (p10k6, seen only), against +1,11 for all 615 keys; far stops 36 instead of 258. Price: the far part is not held after the 483 other keys (the 249 rt-no-take keys earned +0,43 and 99 of them stopped); the 2025-08 hole is mostly outside the trail-win keys (R1 is a reading model on the stored keys, +0,60 predicted and measured; its worst month is −3,15 in 2025-12 against −3,51 in 2025-08 for p10k4 — the hole moves, it is not closed).
- ceiling: counted from the stored table: +0,80 (k6, 16 months); the same table for k4 — «не посчитано»: stored p10k4 rows on srv, ≈ 3 min.
- opposite: hold only after non-wins: the 249 + 192 rt keys: +0,43 − 0,21 = +0,22 (counted on k6).
- data: the base trade's exit kind is known when the base trade ends (the engine's own log); live yes (the paper bot).
- twin: the base trade's net result alone (a win of ≥ 1,0 %) is the price-only twin.
- fastest count: stored rows (done for k6, 3 min for k4 on srv); the engine key «keep if the base row had ≥ 1 take leg» ≈ 40 lines of Rust (as the card for R1), then one batch.
- rank: 4.

**W-07 · H-383 / H-235 / H-236 / H-399 reopened · a trail by structure or by bar close on the held far part**
- reason: the held far part lives 8–22 hours (§1.4); a trail armed at the +10 % touch or a trail by the 1-h close (his SMA20 as the control) keeps the continuation without a fixed cap; H-399 (SRC-002): at the first closed 5-minute bar take half, then trail one stop distance behind price. On the base trades the old trails failed on the old base (H-235 −76,4 / −6,2 / −17,4 $ out of selection).
- move: not claimed. The stored comparator: his SMA20 hold C1 −0,45 [−2,57; +1,77]; the plainer hold F1n +2,84 [−5,13; +11,24] with DD 28–63 %; trail ×4 / ×4 as another «far» +0,74 · +0,83 · −0,44 · +0,97 (TK-1024).
- ceiling: the continuation given up by the +4R take: 76 keys, −1,39 pp a month (counted, same as W-04); a trail's own ceiling — «не посчитано»: the far part's path after the +10 % touch, tick store pass ≈ 9 min (TK-1028 pass 544 s).
- opposite: the plain hold with no trail (counted: p10h0).
- data: tick store, 1-h bars from the ticks (have); paper bot yes.
- twin: a trail at a fixed distance from the extreme (price alone) is the rule's own twin.
- fastest count: a trail model on the stored far-part paths (srv, ≈ 9 min), then an engine cell.
- rank: 8.

### B. More wins n

**W-08 · H-375 / H-376 / H-392 + TK-1056 · the return to the broken level: re-sell and the «пружинка» loop, fixed and event-driven**
- reason: the owner: «ретесты как раз надо посчитать не только фиксированные но и ивен дривен» and «для ретестов на время можно выключить или ослабить выход по возврату за уровень»; the price returns to L in 78 % of the breaks and goes below it again (86 of 100 S2 exits made a new low beyond the earlier one within 60 min): a second position sold into the return would add wins n; scale out at 0,5–0,7 % of fall and re-sell on the return (H-392), the last unit rides.
- move: counted lever with a 1 s latency: −11,8 (A0) … −14,6 bps (A4) per fill, ≥ 1 s every line negative; on 34 / 53 / 75 extra fills at 30 / 50 / 75 bps below L this is −0,3 … −0,7 pp a month («модель»: 53 × −12,8 bps = −6,8 pp, 75 × −14,6 bps = −10,9 pp over 16 months, position = deposit, one place). The touch lines (≤ 3 ms: A3 +6,7, A4 +3,6 bps) would be +0,22 / +0,17 pp a month — unreachable from srv (the order is on the book ≈ 0,23 s after the print, model). The base is already flat at the break print in 65 % of the breaks, so the second position exists mostly as money; for the rest it is leverage (`В-274`).
- ceiling: counted: ≤ +0,22 pp a month at the touch lines, negative at every reachable latency; **paths named, «не посчитано»:** (i) a stop-limit order resting on the exchange before the print (the exchange-side trigger delay decides: documentation or testnet probe), (j) a Bybit tape replay of the same cells, (V-TT) the touch-and-turn object (23 % of breaks), (V-wait) wait for the turn, (V-fast) the exact 4 / 20 ms lines. Cost: a signed `order/test` round trip from the box that would trade, minutes.
- opposite: the no-wait short at the break print (the base); the reclaim long ≈ 0 (A0 mirror −0,2 … +5,0 bps in one pair).
- data: tick store + engine rows; no book needed; live: the paper bot decides after the minute closes, so the 3-ms line cannot run there.
- twin: re-sell at a fixed distance and time without the event (V-wait / V-RY).
- fastest count: TK-1056's registered cells (547 counter) as one `--jobs` pass; the latency probe is a one-off.
- rank: 9.

**W-09 · TK-992 (S1a, R-all) · re-entry after the return exit: release the 5-minute cooldown on the unstabbed exits**
- reason: after a return exit of a not-stabbed level (11 % of return exits) the setup is alive; 20 of 50 had a later signal and 15 of these came inside the 5-min cooldown and were lost.
- move: never-errs 0,14 pp a month with the cooldown (5 of 454 K0N exits), **0,55 with the cooldown removed (20 re-entries), 0,11 as plain first entries** (counted, TK-992). Price: none in the stops vessel on those 20 (not run).
- ceiling: counted: 0,14 (as is) / 0,55 (cooldown off): below the K0N gap (0,45–0,96 at that time), a small lever for the ledger. The stabbed class (89 % of the exits, where the fat ones are) has no later signal at all (0 of 731): the engine kills the level on a minute pierce.
- opposite: the stabbed re-entry by an event (the owner's 12.12 event-driven retest, row W-08).
- data: engine signals, tick store; live yes.
- twin: re-entry at a fixed time after the exit.
- fastest count: counted on stored rows; the cooldown key is one engine cell batch (`cool_min`).
- rank: 13.

**W-10 · H-308 · the second setup on the same coin after a win (and size × 1,5 after it)**
- reason: after a win the same coin tends to break the next level (K0N: 31 next same-coin trades within 72 h of a win, 19 wins = 61 %, Σ +1,52 over 16 months; K5N 24 · 16 wins · +1,50; within 24 h only 11 and 8).
- move: the trades are already in the base; × 1,5 on them is +0,05 pp a month («модель»: +1,52 × 0,5 / 16); the not-taken pool is 15 signals in 72 h (TK-917).
- ceiling: counted: < 0,1 pp a month — a small lever for the ledger. n is the limit.
- opposite: size × 0,5 after a win or skipping it: the same count.
- data: engine rows; live yes.
- twin: by the coin's 24-h range (W-02).
- fastest count: done.
- rank: 18.

**W-11 · H-377 / H-378 (SRC-001) · the second lot in profit after the first bounce is sold back**
- reason: his A1 after +1R with a pullback on low volume and a lower high, A2 after +3R, the common stop at the bounce high + 0,3R, the add sized from the worst case. At position = deposit an add is leverage (`В-274`): in our frame it is a rebalance — part of the first lot is banked first, the add re-sells the bounce (this is H-392 and W-08 on the held trade).
- move: «не посчитано»: n of the trades that reach +1R, bounce ≥ 0,2R and resume; the engine's lot 2 (w2) is placed at the break and is nearer averaging than pyramiding (H-219 «не ясно», H-220 «не работает»: size, not edge).
- ceiling: «не посчитано»: the count of base trades with a bounce after +1R on the tick paths of the 615 trades (srv, tick-store pass ≈ 9 min).
- opposite: add only before profit (the base lot 2).
- data: tick store, since 28.06.2025; paper bot yes.
- twin: add at a fixed retracement from the extreme, no volume condition.
- fastest count: the same path pass as W-07 / W-14 / W-15 (one pass, several rules).
- rank: 12.

**W-12 · NEW (count made now) · more wins by an extra near rung, not by scaling the ladder**
- reason: 115 of the 239 small minuses had a life MFE ≥ 0,3 % (45 of them ≥ 0,5 %, 5 ≥ 1,0 %): they were in profit and gave it back; one extra rung at 0,3 % on part of the lot would bank it. Scaling the whole ladder to ×0,75 / ×0,5 converts small minuses into wins but shrinks W more (counted negative: −1,27 · −0,34 / −2,59 · −1,50).
- move: the gross pool: the 115 small minuses sum −11,5 pp; if all became 0 the vessels would gain +0,72 pp a month — a hindsight bound (the plain number: the whole pool of the 239 sums −29,5 = +1,84); the price is the wins that the extra rung shortens: the 298 wins with a life MFE ≥ 0,5 % keep their later rungs and give up q × the difference.
- ceiling: counted gross +0,72 (K0N) as a pool, not a rule; the net is «не посчитано»: engine cells with a rung added at 0,3 % (ladder key) — 2–4 cells, ≈ 190 s.
- opposite: the far ×2 ladder (the opposite end: fewer, bigger wins).
- data: tick store; live: limit rung (no order path).
- twin: a rung at a fixed NATR fraction (price alone).
- fastest count: engine cells through `--jobs`.
- rank: 10. Belongs to the small minuses vessel as well (part 2 of this plan).

**W-13 · NEW · the busy gate: signals refused while a position is open**
- reason: the one-place rule (position = deposit) drops signals: 727 approach candidates against 615 trades over 16 months (TK-1056 data note).
- move: n of wins +; at position = deposit a refused signal is a lost trade, not a free one; the A-pre far part already frees the place at the next entry (the far part is pre-empted in 202 of 610 keys). Price: more position-time, a larger drawdown; a parallel place is a leverage row (reading B of TK-1053: +1,56 [−0,23; +3,10] with gross ≤ 1,3×).
- ceiling: counted: 112 refused signals (727 − 615) = 18 % more setups; the outcome of the 112 is «не посчитано»: their tick paths from the signal cache (`/data/p42-tk599/sig-cache` is format version 1 and carries 96 files of old jobs, so one phase-1 call with `--sig-cache` is needed) — srv, ≈ 9 min.
- opposite: skip when a position is open (the base).
- data: engine signals; live yes.
- twin: take the refused signals at the first free moment.
- fastest count: one phase-1 dump with `--sig-cache` and a pass over the refused rows.
- rank: 14.

### C. Rules that act in the moment (when to hold and when to take) and takes by an event in the feed

Each of these is «if X is seen in feed F, do Y» with its twin by price alone (`VESSELS.md` §3). A rule in the moment needs a trade that lives long enough: half of the wins are over in 36 s, so these rules touch the 61 wins that live 5–60 min (24 % of the wins money), the 132 trail wins, and the held far part (hours).

**W-14 · H-384 (SRC-001 X6) · cover a third at a climax candle**
- reason: after a capitulation candle (move > 3 NATR, volume ×5, open interest starts to fall) the fall is near its end; the rest rides on a trail. Two of the three signs are on the tape.
- move: not claimed; the far part's own tail: the wins with a 24-h MFE ≥ 20 % are 12,6 % of the wins (42 of 333) and ≥ 30 % 3,3 % (11).
- ceiling: «не посчитано»: climax candles after entry on the 615 base trades and their following 60 min — tick-store pass over the 24-h paths, srv ≈ 9 min.
- opposite: hold on the climax (the base trail).
- data: tape (ms, since 28.06.2025, 99,984 % of coin-days) sees the candle and volume; open interest is a 5-min grid known 6–11 min late — «do not fit as a timer» (`docs/findings/event-data-fitness-2026-12-11.md` §0): the OI sign is dropped from the rule; live: the paper bot has the tape.
- twin: a move > 3 NATR in a candle alone (no volume, no OI).
- fastest count: the shared path pass.
- rank: 11.

**W-15 · H-390 / H-385 / H-386 (SRC-002) · take when the new low is absorbed or the sell tape dies**
- reason: sell prints keep coming but price stops extending (the volume piles in a thin band at the low), or the sell tape dies down, or one big actor shows on the other side — his reasons for covering; a 1-min impulse ≥ 7 % with a gap in the spread and a lagging book is his «knife» (the long entry = our take point).
- move: not claimed. The raw table says 56 % of the wins have a 24-h fall ≥ 8 %, and the low comes median 14 h later: a «knife» at a minute scale is a subset.
- ceiling: «не посчитано»: 1-min impulses ≥ 7 % after the entry on the 615 trades (tick-store pass, srv ≈ 9 min); the book part (gap in the spread, lagging book) needs the vendor L2 (since 28.06.2025, window 25–50 ms; one window behind at p95 on BTC) — per-event extractor, ≈ 15–19 GB read, minutes.
- opposite: ignore the stall (the base trail).
- data: tape sees the print rate and the extension; the book is vendor L2 only; live: tape yes, book no (own depth diffs are not collected).
- twin: no new low for N seconds with the same fall — price alone.
- fastest count: the tape-only form first (one pass); the book form only if the tape form shows a difference to its twin.
- rank: 11.

**W-16 · H-402 + H-406 + H-416 + TK-1024 N4 (`tn`) + H-311 · the take by what stands below: the next level, a bid wall, a gap**
- reason: his take just before a big old bid wall (0,1–0,2 % short of it), or run through when nothing stands there (SRC-004 reviews the break of a range under a round number or a daily level and does not close right behind the nearest round number if price does not bounce on approach); a gap as a zone; the engine's own field `nxt` (the next level below) defines a take by the market. 36 % of the trades have another level below (H-372).
- move: not claimed. Counted nearby: skipping on `nxt` is +1,41 · −0,13 pp (H-372, «new»); wider takes with a big nested setup below (H-311, 8 / 5 trades a year, blind).
- ceiling: «не посчитано»: (1) price-only: the distance to `nxt` at entry for the 615 trades and the wins' MFE against it — phase-1 signal dump (the TK-992 `P42_SIGSX` way), srv ≈ 5 min; (2) book: the vendor L2 at the first rungs' prices, per-event extractor, ≈ 15–19 GB read, minutes.
- opposite: take beyond the wall (ignore it).
- data: the level list (engine) since the start of the tick store; the book wall — vendor L2 only, since 28.06.2025, live no.
- twin: take at the next level without the wall condition.
- fastest count: step 1 first (price only); step 2 only if step 1 separates.
- rank: 8.

**W-17 · H-407 / H-418 / H-310 applied to the held far part · take or hold by BTC and liquidation events**
- reason: TK-1045 said it: H-407 (his cascade) is blind on our trades (10 fires in 16 months) because his object needs a short that lives hours, and the held far part is that base; BTC turning up off its own low is the first event that kills an alt fall.
- move: on the base trades H-418 is −1,68 [−2,56; −0,85]; on the far part it has not been read. The liquidation row: exit at the cluster end −0,71, «do not take profit while long liquidations run» −0,00.
- ceiling: «не посчитано»: fires of the BTC-bounce rule inside the lives of the held far parts (the 610 far parts of p10k4 on srv, ≈ 3 min with the stored rows); the liquidation count needs the compact print table (vendor; the final run read 4 638 hour files, `docs/findings/event-data-fitness-2026-12-11.md` §1).
- opposite: hold through the BTC bounce (the base).
- data: BTC minute closes from the tape (have); the liquidation prints are vendor only (since 28.06.2025, `E − T` ≈ 1 s since 14.04.2026 03:32 UTC, p95 up to 8,4 s in 06.2026) and live needs our own forced-order recorder (not running).
- twin: price alone: BTC +10–20 bps off its low since our entry (the H-418 form is already price-only).
- fastest count: stored rows on srv.
- rank: 5.

**W-18 · H-361 + TK-1024 E2 · the state at +N seconds picks the ladder («when to hold and when to take»)**
- reason: «в моменте менять стоп и его длину … объём, ведение позиции, вход выход»; at +3 min the book wall at L separates the rest of the trade's result better than price alone (H-361, «не ясно»); half of the wins end in 36 s, so the decision belongs to the first minutes: a trade that is still alive and has not taken at +60–180 s is a trail-win candidate (trail wins hold a median 2,2 min).
- move: not claimed. Counted for scale: the 132 trail wins carry 80 % of the wins money; the 202 rt wins 20 %.
- ceiling: «не посчитано»: the split of the 615 trades by price progress at +60 / +180 s with the end result and the 24-h MFE (tick-store pass, ≈ 9 min); the book part (wall at L at +3 min) is vendor L2.
- opposite: the same ladder for all (the base).
- data: tape for the price progress (have), vendor L2 for the wall; live: tape yes, wall no.
- twin: price progress at +180 s alone.
- fastest count: the shared path pass; the wall as a second step only if the price split does not already separate.
- rank: 9.

### D. From the coupling with the other vessels

**W-19 · NEW (arithmetic only) · maker exits on the rt wins**
- reason: 202 rt wins and 239 small minuses are all taker exits at the level; the fee difference is 3,5 − 1,4 = 2,1 bps a leg.
- move: «модель»: 202 × 2,1 bps = +4,2 pp over 16 months = **+0,27 pp a month for the wins** (all 441 rt exits: +0,58); the measured twin: H-229 «maker return exit» −31 … −4 $ on the old base (an unfilled return exit makes a larger stop). Price: the stop line (stops vessel) and the small minuses.
- ceiling: counted gross +0,27 / +0,58 (never-errs); real value ≈ 0 by H-229; `не посчитано` on the current base: engine cell with the rt exit as a resting limit, ≈ 190 s.
- opposite: the taker exit (the base).
- data: the book at the level (resting orders) — vendor L2; live no.
- twin: n/a.
- fastest count: one engine cell.
- rank: 15.

**W-20 · NEW · the supply monitor: switch the far levers on and off by the supply of long wins**
- reason: trail wins per 30 days fell 14,7 → 9,6 → 4,6 → 2,7 (§1.2), W of a trail win did not; every far-part row above lives on the long wins; when the supply is 3 a month the far part pays its stops (far stops 239 · −6,2 pp a month) with nothing to bank.
- move: not claimed; a state for W-01 … W-06. Price: it removes the levers in the months where they pay (2025-11, 2026-01, 2026-05 carried them).
- ceiling: counted descriptively: the months where the far take alone was negative are the months with few trail wins? — «не посчитано»: the monthly trail-win n against the far take's monthly Δ (C4 and C1 on 16 points, a descriptive Spearman with its interval, local, ≈ 2 min); not a test (16 months, one realisation).
- opposite: always on (the base cells).
- data: the engine's own exit log; live yes.
- twin: the number of the last 10 trail wins' days (price alone: breakouts per day).
- fastest count: local, stored rows.
- rank: 6.

**W-21 · H-420 path 5 · the forward cells (free in compute, paid in time)**
- reason: every number in §2 is on seen data; the one clean check is the days after the freeze: p10k4, p10h0, p10k6, p05k6 frozen from D0 = 14.12.2026 on the owner's word (`В-185`).
- move: the per-touch take line first (≥ 20 takes ≈ 2,4 months); money against the base after ≈ 4–5 months; the take's own increment on money needs ≈ 19 months (the critic's model, TK-1055).
- ceiling: the same as W-04 on unseen days; the 27 used-up days went against the stop-side cells.
- opposite: no forward read (the seen months stand).
- data: collector tape → the collectors are stopped now (owner rule), so the forward feed needs the owner's restart or the daily D-1 public files (7,6–31,7 h lag).
- twin: the base on the same days.
- fastest count: none; the days must pass.
- rank: 5.

**W-22 · TK-1028 path 1 · the 2026 plateau T 4–10 × S 6–12 as an engine stage (with the ladder)**
- reason: the single-lot map says the long profit grows with the take and is paid in the long loss almost 1 : 1 in 2025, 3 : 2 in 2026; the ladder (lot 2, trail) is what a single lot cannot reproduce; the owner's word: «ретестами я хочу увеличить длинную прибыль и чуть зайти в зону снижения коротких убытков».
- move: the map is not engine money; at ≈ 4 × the engine's risk per trade; the engine cells of TK-1024 (S 4–8 × M 2–4: the 16-month K0N Δ at M 2 is +1,45 / +2,08 / +1,88 for S 4 / 6 / 8, 40 of 40 line-year readings > 0) are its nearest engine neighbours.
- ceiling: counted in the map (E +0,6 … +1,8 % a trade, 2026), not in engine pp.
- opposite: T < S (T 1–3, high win rate, low R:R — the engine's real shape), the critic's outsider.
- data: tick store; live: paper bot.
- twin: the month twin T0 of TK-1028 — counted: ΔE interval above 0 in 249 of 256 cells in 2026, 23 in 2025.
- fastest count: the engine stage = one `--jobs` batch of the plateau cells.
- rank: 12.

Rows: 22 (W-01 … W-22). Bank rows touched: H-109, H-205, H-232, H-233, H-234, H-235, H-236, H-237, H-229, H-308, H-310, H-311, H-361, H-372, H-374, H-375, H-376, H-377, H-378, H-383, H-384, H-385, H-386, H-388, H-390, H-392, H-399, H-402, H-406, H-407, H-416, H-418, H-419, H-420; SRC-001, SRC-002, SRC-004; NEW: W-02, W-06, W-12, W-13, W-19, W-20.

## 4. Queue — by counted ceiling and by cost, the cheapest decisive count first

### 4.1 The thought experiment: what the vessel «wins» alone would have to give for the next rung (`В-271`: 3 → 4 % a month at 500 $)

| line | level on engine fills | gap to 4 % | gap from the lower end of the fill interval | wins gross a month | the gap as a share of the wins gross |
|---|---|---|---|---|---|
| K0N + e | +3,15 (2025 +3,05 · 2026 +3,20); interval 2,4 … 3,8 | 0,85 | 1,60 | +9,08 (20,9 wins × 0,435) | 9,4 % / 17,6 % |
| K5N + e | +3,85 (+3,85 · +3,85); interval 3,2 … 4,4 | 0,15 | 0,80 | +8,41 (18,6 wins × 0,452) | 1,8 % / 9,5 % |

- **Arithmetic («модель»):** with the stops and the small minuses fixed (−4,08 and −1,84 a month on K0N), the wins vessel alone gives +0,85 by W 0,435 → 0,476 at the same n, or by +1,9 wins a month (20,9 → 22,8) at the same W; for the lower-end gap +1,60: W 0,512, or +3,7 wins a month. On K5N +0,15 is W 0,452 → 0,460.
- **Against what is measured:** the engine levers on this vessel are of this size — the near ladder (2;5) +0,77, the whole ×2 ladder +0,63 [0,00; +1,38], the far part p10k4 +2,22 [+0,83; +3,55] — but each pays in another vessel (far stops −6,2 pp a month; small minuses +80 trades), their intervals touch 0 (p10k4's own take +1,10 [−0,04; +2,14] and 91 % in 10 keys), and they share the months (2025-11, 2026-01, 2026-05 carry the far take; 2025-10 and 2026-01 the A-pre): the sum of the levers is below the sum of the parts. The ledger (`VESSELS.md` §5) adds the far take and the insurance stop to +2,30 / +1,34 / +1,36 / +1,39 — with the stops vessel's tail.
- **By stability (his «устойчивые 2-3% в месяц на пробоях», 14.12: «определение устойчивости я вроде давал - это НЕ переносимость на соседей. это скорее устойчавые метрики из месяца в месяц. необязательно большие»):** 8 of 16 K0N months are below +3 %; their wins sum +60,78 over the eight months, their net +2,68; to lift each of them to +3 % the wins in those months would have to be 35 % larger. The month with the most wins (2025-10, 38 wins, +14,55) is a −0,01 month: stops −10,30 and small −4,26 ate it — more wins n alone does not make a steady month; the vessels are communicating.
- **Honest limit:** the 27 unseen days are −5,36 % on K0N; the rung is not «reached» while the fill lines disagree (K0N interval 2,4 … 3,8).

### 4.2 The queue

Tier 0 — counts made in this plan (§0): W-02 (+0,08 pp), W-03 (month pick +1,12 hindsight; the day state flips), W-06 (+0,80 on 132 keys, k6), W-09 / W-10 (0,14 / 0,55; < 0,1), W-12 pool (+0,72 gross), W-19 (+0,27 gross).

| rank | row | why here | counted ceiling | cost of the deciding count |
|---|---|---|---|---|
| 1 | **W-05** the far part's MFE before the stop, p05k4 | decides the cap k and the usefulness of W-04 / W-06 / W-07 / W-10; the pool is the far-stop line (−6,2 pp a month) | pool −6,2; share that turns into takes «не посчитано» | srv, stored arrays `pass55.json`, 1–3 min, no engine |
| 2 | **W-01** near continuation titration | an engine-count effect already (+0,77 / +0,68) and the near end carries more than the whole ladder | +0,77 / +0,68 (stored cell) | 4–6 engine cells, ≈ 190 s on the resident engine |
| 3 | **W-04** split exit of the far part | the largest counted headroom: +1,39 above p10k4 | +1,39 (thin: 10 keys) | stored-row model on srv ≈ 3 min; one engine batch after a key |
| 4 | **W-06** far part only after a trail win | counted +0,80 on 132 keys with 27 % far stops; R1 key exists in design | +0,80 (k6) | k4 table on srv ≈ 3 min; key ≈ 40 lines of Rust |
| 5 | **W-17** BTC / liquidation take on the held far part; **W-21** forward cells | the one object where H-407 / H-418 can see; the forward is the only clean check | not counted; forward = time | stored rows ≈ 3 min; forward ≈ 4–5 months |
| 6 | **W-02**, **W-20** | cheap local counts that fix the state of the far levers | +0,08; descriptive | local, ≈ 2 min each |
| 7 | **W-03** ladder by state | counted ceiling is a hindsight bound; the day state flips | +1,12 / +0,97 hindsight | one engine key + batch |
| 8 | **W-07**, **W-16** step 1 (`nxt`) | trail by structure; the take at the next level (price-only first) | not counted | tick-store pass ≈ 9 min / dump ≈ 5 min |
| 9 | **W-08**, **W-18** | W-08 is negative at every reachable latency (the 3-ms plus is out of reach); W-18 needs the path pass | W-08 ≤ +0,22 at the touch lines | `order/test` round trip; path pass |
| 10 | **W-12** an extra near rung | the gross pool is large (+0,72) and the price is the engine's | +0,72 gross | 2–4 engine cells ≈ 190 s |
| 11 | **W-14**, **W-15** event takes (climax, knife, absorbed low), **W-11** | one shared tick-store pass answers all; the book forms only after the tape forms | not counted | one pass ≈ 9 min for all four rules |
| 12 | **W-22** plateau stage | the single-lot lead of 2026; a map, not engine money | map E only | one batch |
| 13–15 | **W-09**, **W-13**, **W-19**, **W-10** | counted small or needing a new dump | 0,14 / 0,55; not counted; +0,27 gross; < 0,1 | minutes |

The order rule: the counts that cost minutes on stored rows first (rank 1, 3, 4, 5), then the engine cells whose effect is already counted (rank 2), then the single tick-store pass that serves the four path rules (rank 11) once, then the book-based counts (vendor L2, ≈ 15–19 GB) only after a price-only twin has separated. Every engine batch runs through the resident `--jobs` engine (`Speed` is an axiom: no slower path without a written reason); no run is ordered for a row whose ceiling is a count that was not made.

## 5. Limits, what was not checked, trial counter

- **Seen data everywhere.** The 16 months were read many times (TK-985 … TK-1056); the cuts here (35 % range, terciles of the previous day's share down, the kind table) are «found after the look». The unseen 27 days are used up; 11–13.12 reserved; the forward cells start at 14.12.2026.
- **K5N is nested in K0N** (527 of 528): two lines are two views of one history, not two samples.
- **This plan adds about 14 descriptive looks** (C1 ≈ 6, C2 ≈ 4, C3 2, C4 2, C5 2): none is a test; no Holm / DSR is attached; every pp number a month of §3 is either a stored cell or a count on stored rows, or marked «модель».
- **Not read in full:** TK-1045 (State and the H-383 / H-418 results only), SRC-002 … SRC-009 (the bank rows H-385 … H-417 only), `docs/findings/event-data-fitness-2026-12-11.md` (§0 only, 230 KB), TK-1056 beyond the State, the 12 fixes and D0, TK-984 beyond the state and depth line. The rows that lean on them name the card.
- **A ceiling is a bound with the plain number beside it:** W-03's never-errs month pick (+1,12) is a hindsight bound with +0,63 beside; W-12's pool (+0,72) with the whole small-minus pool (+1,84) beside; the give-back of the 202 rt wins against their own-life MFE (Σ 137,9 pp over 16 months = 8,6 pp a month, mean 0,83 realised 0,147) is a peak-selling bound and is not used as a ceiling anywhere.
- **What could make a «no» wrong:** W-08 reads a latency model (0,23 s) and a stream host, not an order host beside the matching engine; W-17 reads the base trades (10 fires), not the held far part (not read); W-14 … W-16 are not counted at all.
- **Attack on the main claims:** (a) «the wins vessel thinned in 2026-H2» rests on the n of trail wins per 30 days (17 / 45 / 23 / 29 / 14 / 4 in the quarters of §1.2, the last quarter 44 days) — small counts, and 2026-Q4 is 44 days; (b) «the far take's money is on calm coins» rests on 324 changed trades and a cut chosen after the look; (c) «the unseen days are not unusual in wins n» rests on 444 overlapping windows ≈ 17 blocks; (d) the MFE of wins is a raw 24-h extreme with no stop and no pre-emption: it is the coin's movement, not a rule's money.
