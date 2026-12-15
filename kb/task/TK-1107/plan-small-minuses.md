# TK-1107 · part 2 of 4 · vessel SMALL MINUSES of the breakout (`П-42`) — the plan

Owner 15.12 (verbatim): «нужен большой обоснованный план с множеством гипотез на основе сообщающихся сосудов» · «основная аксиома - скорость» · «в среднем вообще нахуй забудь слово» (no bare averages: parts — per month / year / group, each with its count, negative months, worst month) · «скорость есть на любом этапе. ну кроме планирования. планирование и так недолгий процесс» (depth over haste in a plan; a count on stored local rows that costs minutes is made).

Frame: `docs/research/VESSELS.md` (row format § 2, in-the-moment rules § 3, ledger § 5, tail read § 6, stability § 7), `docs/research/RULEBOOK.md` § 1–§ 2, framing audit `docs/research/reviews/framing-audit-2026-12-11.md`. Month % = wins n × W − small minuses n × S − stops n × L; this file owns **small minuses** (the return-to-level exits and the other small losing exits). Stops, wins, size + trade count are parts 1, 3, 4; where a lever touches them the price is written, the number is theirs.

Metrics: n/a — no trading run in this file. Every number is a stored number (card, finding, Chronicle) or a count on stored rows made here (appendix A: command, file, row count). Units: % of the deposit, position = deposit, no leverage, 500 $ deposit ($ = % × 5), fee Bybit VIP 3 (maker 1,4 / taker 3,5 bps; the engine line: 6,3 bps a round trip + 1 bp a market leg, `docs/findings/second-break-2026-12-11.md`), delay 4 ms, engine fill line. **«pp a month» = Σ over the 16 table months ÷ 16** (the TK-1024 / TK-1052 convention; the base reads +3,15 = 50,47 ÷ 16); TK-1024's own per-period form divides by 5 (Aug–Dec 2025) and 11 (Jan–13 Nov 2026); the true span is 470 days = 15,4 months, which would read 4 % larger. Two base lines: **K0N + e** = key line `x_e25_cn` (615 first-come trades) and **K5N + e** = `k5n_e25` (528 trades, 527 of them inside K0N: two nested views of the same two years, never four observations). All seen data (01.08.2025–13.11.2026) unless marked; labels: «измерено» = m, «модель» = mod, «догадка» = g, «не посчитано» = nc.

## 1. The vessel now

### 1.1 Size, by line and period (m; K0N source `kb/task/TK-1024.md` table lines 63–92 and `kb/task/TK-1000.md`; K5N the same table)

| line · period | trades | small minuses n · Σ % | n a month | pp a month | S: mean per small minus, % (n) | share of trades |
|---|---|---|---|---|---|---|
| K0N + e · 2025 (Aug–Dec, 5 months) | 247 | 99 · −12,5 | 19,8 | −2,50 | −0,126 (99) | 40 % |
| K0N + e · 2026 (Jan–13 Nov, 11 months) | 368 | 140 · −17,0 | 12,7 | −1,55 | −0,121 (140) | 38 % |
| K0N + e · 16 months | 615 | 239 · −29,51 | 14,9 | **−1,84** | −0,1235 (239) | 39 % |
| K5N + e · 2025 | 220 | 88 · −11,2 | 17,6 | −2,24 | −0,127 (88) | 40 % |
| K5N + e · 2026 | 308 | 110 · −13,1 | 10,0 | −1,19 | −0,119 (110) | 36 % |
| K5N + e · 16 months | 528 | 198 · −24,3 | 12,4 | **−1,52** | −0,123 (198) | 38 % |
| K0N + e · 27 unseen days 14.11–10.12.2026 | 24 | 12 · −1,36 | pace 13,3 per 30 d | pace −1,5 per 30 d | −0,113 (12) | 50 % |

Reading the table: the 2025 and 2026 rows divide by 5 and 11 months (TK-1024's per-year form, 12,5 ÷ 5 = 2,50), the 16-month rows by 16 (the convention of this file).

Beside it, K0N 16 months, the other lines of the same sum (m, `kb/task/TK-1000.md:24`): wins 334 · +145,29 (+9,08 pp a month; mean +0,435 %, n 334), stops 42 · −65,31 (−4,08; mean −1,555 %, n 42), small minuses 239 · −29,51 (−1,84), net +50,47 (+3,15). The small minuses are 31 % of the losing money (29,51 of 94,82) and 20 % of the wins' money. **The line is a count × a constant**: S sits at 0,12–0,13 % in both years and both lines, the pp a month moves with n (2025: 49 trades a month; 2026: 33). The K5N figures of the 27 unseen days are nc: the 24 K0N rows exist (`kb/task/TK-1000/data/newdays.md`), the K5N subset needs the stored `tk999-base` K5N rows to 10.12 on srv (≈ 1 min); K5N is nested in K0N, so it is a subset of the same 24.

### 1.2 Month by month (m; K0N pp = Σ pnl % of the month's small minuses, recounted on the 615 stored rows (appendix A, month column of `kb/task/TK-1026/data/trades.csv`; it reproduces `kb/task/TK-1036/data/monthly-robust.md` n and net of every month); K5N pp from `kb/task/TK-1024/data/monthly-classes.md`, $ at 500 $ = % × 5 rounded to a dollar, so a K5N cell carries ±0,1; month net and stops from `kb/task/TK-1024/data/monthly.md`)

| month | K0N small n | K0N pp | K0N month net % | K0N stops n | K5N small n | K5N pp | K5N month net % | K5N stops n |
|---|---|---|---|---|---|---|---|---|
| 2025-08 | 12 | −1,12 | −2,14 | 5 | 11 | −1,0 | −1,96 | 4 |
| 2025-09 | 18 | −2,48 | −0,22 | 4 | 16 | −2,2 | +5,16 | 2 |
| 2025-10 | 31 | **−4,26** | −0,01 | 7 | 28 | **−4,0** | +0,03 | 7 |
| 2025-11 | 21 | −2,90 | +10,46 | 2 | 18 | −2,6 | +10,38 | 2 |
| 2025-12 | 17 | −1,78 | +7,16 | 2 | 15 | −1,4 | +5,61 | 2 |
| 2026-01 | 11 | −0,97 | +5,22 | 4 | 7 | −0,6 | +6,37 | 3 |
| 2026-02 | 13 | −1,86 | +4,28 | 1 | 10 | −1,4 | +3,36 | 1 |
| 2026-03 | 15 | −1,26 | +1,36 | 2 | 12 | −0,8 | +3,00 | 1 |
| 2026-04 | 13 | −1,86 | +3,58 | 3 | 9 | −1,4 | +4,09 | 2 |
| 2026-05 | 17 | −1,57 | +8,48 | 2 | 15 | −1,2 | +8,31 | 2 |
| 2026-06 | 18 | −2,13 | −0,12 | 4 | 15 | −1,8 | +1,15 | 3 |
| 2026-07 | 11 | −1,42 | +1,87 | 2 | 8 | −1,2 | +3,29 | 1 |
| 2026-08 | 15 | −1,90 | +1,90 | 2 | 10 | −1,0 | +3,81 | 1 |
| 2026-09 | 10 | −1,24 | +5,30 | 1 | 7 | −0,8 | +6,95 | 0 |
| 2026-10 | 13 | −2,22 | +0,04 | 1 | 13 | −2,2 | −1,26 | 1 |
| 2026-11 (13 days) | 4 | −0,54 | +3,30 | 0 | 4 | −0,6 | +3,30 | 0 |

- **Worst month of the vessel:** 2025-10, K0N 31 · −4,26 pp (the month nets −0,01: wins 38 · +14,55, small minuses 31 · −4,26, stops 7 · −10,30) and K5N 28 · −4,0. Next: 2025-11 (21 · −2,90 / 18 · −2,6), 2025-09 (18 · −2,48 / 16 · −2,2). The month with the most trades (76 in K0N) is the month with the largest line.
- **Range:** n 10–31 over the 15 full K0N months (K5N 7–28); S per small minus 0,08–0,17 % (K0N, every month with ≥ 10 of them; recounted); the pp a month moves with n. Months with the line ≥ 2,0 pp: K0N 5 of 16 (2025-09, 10, 11, 2026-06, 10), K5N 4 of 16.
- **Negative months of the base:** K0N 4 of 16 (2025-08 −2,14, 2025-09 −0,22, 2025-10 −0,01, 2026-06 −0,12); K5N 2 of 16 (2025-08 −1,96, 2026-10 −1,26). With the small-minus line at zero 3 of the 4 K0N months and 1 of the 2 K5N months would be positive (09, 10, 2026-06; 2026-10): the vessel is what turns a flat month negative; it is never the whole reason (2025-08 stays −1,02 without it).
- **The 27 unseen days** (m; `kb/task/TK-1036/data/unseen.md` tables 1–2 and `kb/task/TK-1000.md:20,24`; read once, used up by TK-1000 … TK-1002 and TK-1036, no rule is to be chosen on them): K0N 24 trades · 12 small minuses −1,36 % (S −0,113, n 12) · 4 stops −6,35 · 8 wins (3 long +1,33, 5 small +1,01) · net −5,36. The small-minus line sat at the old pace (12 in 27 days ≈ 13 per 30 d against 14,9 a month); by piece: 14–30.11 11 trades, 0 stops, 6 small minuses, +0,52; 01–10.12 13 trades, 4 stops, 6 small minuses, −5,88 — the unseen loss is the 4 stops of December, not this vessel. The 60 s stuck-exit + one re-entry line turned the 12 into 22 · −5,37, stops 4 → 2 (−3,91), Σ −6,93 (`kb/task/TK-1000.md:20`).

### 1.3 What a small minus looks like (m; counts on the 615 stored rows, appendix A; source of every figure named)

| property | value | source |
|---|---|---|
| exit kind | 239 of 239 are return exits (`rt`) after the level was touched (the same 675-of-675 fact TK-948 found on the old base); the base's 441 `rt` exits = 239 small minuses + 202 small wins (the other 132 wins are `trail`, the 42 stops `stop`) | `kb/task/TK-1026/data/trades.csv`; `docs/findings/stops-scenario-cancel-2026-12-11.md` |
| age (entry → exit) | 71 end in < 5 s, 101 (42 %) in < 15 s, 143 (60 %) in < 60 s; 45 (19 %) live ≥ 300 s; p25 / p50 / p75 / p90 = 2,6 / 29,8 / 188,7 / 736 s (wins: p50 34,9 s; stops p50 844 s) | recount of `TK-1026/data/trades.csv` = `kb/task/TK-995/data/probe.md` (K0N, 616 rows) |
| MFE / MAE in its own life | MFE p10 / p50 / p90 = 0,15 / 0,30 / 0,61 %; MAE 0,07 / 0,25 / 1,24 %; 175 of 239 (73 %) went ≥ 10 bps our way, 115 (48 %) ≥ 30 bps, 62 (26 %) ≥ 40 bps, 45 ≥ 50 bps (the wins: ≥ 40 bps 314 of 334) | `TK-1026/data/trades.csv` own-life columns; `TK-995/data/probe.md` |
| price result of the exit | exit price against the lot-0 entry fill: mean −0,040 % (n 239), 94 of 239 (39 %) at or above zero; the money result is mean −0,123 % | `kb/task/TK-1029/retests.csv` (`exit_move_pct`), `TK-1026/data/trades.csv` |
| **the toll** | −0,123 − (−0,040) = **0,083 % = 8,3 bps** a trade is fees + slippage (6,3 bps round trip + 1 bp a market leg = 8,3 bps by the engine line): two thirds of S is the price of opening and closing a trade that went nowhere (by difference, mod); TK-948 measured 47–51 % fees on the old base | arithmetic on the two lines above; `TK-948.md` |
| why the exit is a scratch | the return line is L + 20 bps (`rf 0,2 rk 1`) and the entry fill sits a median 20,6 bps above L (entry above L p10 / p50 / p90 = 8,6 / 20,6 / 23,6 bps): the exit is close to a break-even stop on the entry price, so the loss is the toll plus a 4 bps drift | `TK-1029/retests.csv`; `kb/task/TK-1024.md:27` (key line) |
| entry within 20 bps of L | 110 of 239: mean −0,150 % (n 110), median age 8,5 s, gross −0,09; the other 129: mean −0,101 %, median age 67,8 s, gross +0,003 | `TK-1029/retests.csv` |
| depth below the level | median 10 bps below L (p25 3,6, p75 23, p90 42); 25 of 239 never below L; the wins go a median 92 bps below L (p10 30); all 42 stops never reach L (lowest print 3–25 bps above it) | `TK-1026/data/trades.csv` × `TK-1029/retests.csv` |
| after the exit | in the next 24 h from the exit fill: lowest print median −9,2 % (p10 −20,4, p90 −2,4); highest +7,3 % (p10 +1,5, p90 +31,9); only 38 of 239 (16 %) never rise ≥ 2,5 %, i.e. 201 (84 %) would have met the 2,5 % stop within 24 h | `TK-1029/retests.csv` (`post24_*`); same 38 / 201 from the raw window of `TK-1026` |
| exit fill against the trigger print | the engine fills a return exit AT the trigger print (+1 bp slip, 100 % of `rt` legs within one tick, no exit latency in the cells); our order exists only after the trigger: the real takers after the trigger paid +2,2 / +8,3 bps more on `rt` (2025 / 2026, 500 $; mixed sign, dominated by the drift after the trigger, «no bound» in the finding); the book replay's `rt` error is +16 / +36 bps and is excluded; E → E + Δ takes 0,7–0,9 pp a month off K0N at 500 $ across all legs (3,26 → 2,55, 3,25 → 2,38), the exit legs' own share is nc | `docs/findings/fill-line-tk989-2026-12-11.md` lines 7, 11, 27–28, 38 |

### 1.4 Price list of the vessel (arithmetic on the counts above, mod; no lever)

- One win is worth W = 0,435 %, one small minus costs S = 0,1235 %: **a skip filter pays only where it removes 3,5 small minuses per win it removes** (W ÷ S = 3,52; each stop removed counts +1,555, so strata with stops need less). The base has 0,72 small minuses per win (239 : 334). In a «из 100» form: of 100 trades that end as small minus or win, 42 are small minuses; a filter must find a set where ≥ 78 of 100 are.
- Descriptive scan of 54 strata of entry state on the 615 rows (9 features × 3 terciles = 27, 4 six-hour blocks, 7 weekdays, 4 funding-clock blocks, 3 BTC terciles, 3 second-of-minute blocks, 6 entry-distance bands; found on these data, 54 trials, no prereg; appendix A items 3 and 8): the highest small : win ratio is 1,31 (entry 5–10 bps above L, 21 : 16, n 39, net +5,62 %), then 0,97 (15–60 min after a funding stamp, 35 : 36, n 79, net −1,98), 0,90 (Monday 44 : 49; Friday 43 : 48), 0,88 (18–24 UTC, 15 : 17), 0,87 (4-h pre-move high tercile 86 : 99; last hour before a stamp 26 : 30), 0,86 (coin age mid tercile 89 : 103); every BTC tercile is ≤ 0,87 and every second-of-minute block ≤ 0,85. **No stratum is near 3,5**: the small-minus count cannot be cancelled by an entry filter on these features; a cancel must come from a feature that separates the false break itself (rows SM-01 … SM-05).
- Conversions (the vessels are coupled by them): small minus → average win = +0,558 %; win → small minus = −0,558 %; stop → small minus at the base's average = +1,43 %; small minus → stop held through = −1,43 %. The far take buys +10,7 / +10,9 % of wins (2025 / 2026, K0N) and pays 80 wins → small minuses (small line −11,6 % = −0,73 pp a month; K5N −10,3 % = −0,64): the price of a lever in this vessel is the count of conversions, not the mean S.
- The floor of S is the toll: a small minus that exits at its entry price still costs 0,083 %. If every one of the 239 were a scratch (gross 0) the line would gain 239 × 0,040 = 9,6 % = **+0,60 pp a month**; if the toll itself were zero, 19,8 % = **+1,24 pp a month** (K5N +0,50 / +1,03). Price of 1 bp: on the 239 small-minus exits +0,149 pp a month, on the 441 return exits +0,276, on every market leg +0,50 … +0,69 (`fill-line-tk989` line 20).
- **What the next rung asks of this vessel alone** is written in section 4.

## 2. Measured so far — every lever that touched this vessel (all seen data unless marked; labels are readings at their date, not closures, `В-282`)

| # | lever (task) | small minuses | what it took from / gave to the other vessels | by period | label · the part that works |
|---|---|---|---|---|---|
| M1 | Return line loosened `rf 0,5 rk 0` = A8 (TK-1036, 16 windows, `kb/task/TK-1036/data/tables-engine.md`, `monthly-robust.md`, `unseen.md`) | 99 · −2,51 → 104 · −6,42 (2025); 140 · −1,54 → 172 · −5,26 pp a month (2026): each −0,31 / −0,34 % against −0,13 / −0,12 | long wins 62 → 123 · +9,80 → +18,69 / 70 → 168 · +6,06 → +14,37 (+8,9 / +8,3); stops 20 → 19 / 22 → 22 (unchanged); small wins 66 → 1 / 136 → 6 | Δ +3,56 [+1,11; +6,76] / +2,72 [+0,78; +5,02], pooled +2,98 [+1,46; +4,87] (card headline); the month is ≥ 0 in 15 of 16 months (worst 2026-10 −1,5) and beats the base in 13 of 16 (not in 2026-02 −1,65, 2026-09 −1,72, 2026-10 −1,57); **27 unseen days −4,79 (small 16 · −5,19 against 12 · −1,36, wins +1,39 against +2,34)** | «candidate (flag: null degenerate for a global lever)» by the letter; the critic's final: «true positive on seen data; as a rule unclear, regime-dependent». Works: 161 of 441 `rt` exits run on (36,5 %, +0,73 each = +8,12 − 0,80 → Δ +7,32 pp a month) and the other 280 pay −0,27 each (Δ −4,75): the break-even runner share is 27 % |
| M2 | Dose along the return line (TK-1036, `tables-knee.md`; A7 `rf 0,1`, A2 0,2 with `rk 0`, A10 0,3, A11 0,4, A8 0,5, A9 1,0) | each small minus −0,08 (A7), −0,12 (A2), −0,18 / −0,20 (A10), −0,25 / −0,27 (A11), −0,31 / −0,34 (A8), −0,65 / −0,69 (A9) % (2025 / 2026); the line a month −1,42 / −1,00 (A7) … −10,78 / −8,50 (A9) against −2,51 / −1,54 | A7 long wins 62 → 41 / 70 → 49 (−3,61 / −1,88), net **−2,36 [−4,23; −1,01] / −1,54 [−2,56; −0,65]**; pooled Δ A2 +0,55, A10 +1,60, A11 +2,32, A8 +2,98, A9 +3,15 (stops unchanged in all, 19–20 / 22) | DD 2025 / 2026: A10 7,9 / 5,3 %, A11 9,6 / 7,3, A8 10,7 / 9,0, A9 10,6 / 15,0 (base 8,0 / 4,6) | a ramp then flat from 0,5; the tight side costs wins at ≈ 3,3–3,5 : 1 per pp of small-minus gain, the loose side buys wins at ≈ 2,2–2,3 : 1 per pp of small-minus price; the line has no knee in the money, a knee in DD at rf 1,0 |
| M3 | Window along the dip depth D03 / D01, retest-origin (TK-1042, `tables-s2.md`, `kb/task/TK-1042.md:16–22`) | D03 −1,92 / −1,37 pp a month (A8: −3,91 / −3,71) | D03 long wins +3,96 / +3,69 (A8 +8,89 / +8,31), stops +0,25 / 0,00 | D03 +0,79 [+0,05; +1,67] (2025 +0,94 [−0,22; +2,24], 2026 +0,72 [−0,23; +1,82]), D01 +0,85 [−0,13; +2,00] | «unclear, a tiny plus» (critic): the money is from not exiting at the entry price; 60 % of A8's rt-origin gain (+24,5 of +41,0 pp over 16 months) sits in dips < 0,1 % (122 setups, runners 28,7 %, +1,24 each); per 1 pp of small-minus cost the long-win gain is 2,06 / 2,70 (D03) against A8's 2,27 / 2,24: a smaller A8 at the same price per unit, not a cheaper one |
| M4 | `rf 0,75` (A12) and maker return exit on A8 (A8m: `rm 1 rx 0,06`) (TK-1042) | A12 deeper exits −0,42 / −0,49 each against −0,25 / −0,29; A8m: fees saved +0,13 / +0,11, give-ups −0,20 / −0,14 | A12 − A8 +0,08 [−0,77; +1,09], DD 12,7 %; A8m − A8 **−0,09 [−0,20; +0,01]** (−0,14 / −0,06) | give-ups 41 / 65 trades = 40 % of the limits | A12 same as A8; A8m not better than A8; the fee part (+0,12) is real and is eaten by the give-ups |
| M5 | Maker return exit on the old base (TK-870, lev 5, p 3, $ at 500 $ margin, 436 trades) | fees 521,0 → 480,2 $ (−40,8) | m1 / m2 vs c0: −31,3 / −34,5 (01.01–30.06), −4,1 / −8,5 (01.07–24.11), −3,5 (25.11–04.12); give-ups 72 trades −50,9 $, filled 115 +9,6 $, marketable on arrival 119 +4,5 $, none went to a stop while waiting | static upper bound (309 lots filled AT the limit) +157,6 $ (fee 71,2 + slippage 86,5); the static `rx` grid is negative everywhere (the fill share rises to 53 % at `rx` 0,5 %) | «не работает» by the written rule; works: fills save money, misses cost 4 fills each |
| M6 | Eight cutters of small losses (TK-948 / TK-963; old base K5N, $ at 500 $ margin lev 5 p 3, 2025 / 2026) | E3 `rs 10 s`: 167 · −489 → 200 · −1 229 / 113 · −307 → 144 · −1 153 (line ×2,5); E4 `xc 1` −576 / −449; E1 `rf 0,1 %` −215 / −194; E6 `w2 30 %` −392 / −249; S1 no lot 2 −142 / −99 | ΔΣ: E3 +106 / +427 (K0 +712 / +508), E4 +81 / +96, E1 −297 / −359, E6 −111 / +113, S1 −312 / −367; E3 stops +1…+3, dd 2026 1,45–1,5 ×; S1 wins −821 / −647 $ | no cutter passes the pre-registered rule (`kb/task/TK-948.md:46–49`) | «не работает» (H-240); every rule that cuts the line cuts wins more, every rule that lets the trade breathe grows wins and the line together. **S1 is the only cutter that improves both cost lines in both years on both bases** (stops +162 / +71 $ better, small line +347 / +209 $ better) at the price of the half stake; the opposite directions `e2` / `w2` / lot-2 size are untested as such |
| M7 | Return across a pivot, K1 / K2 / K3 (TK-991, `docs/findings/stops-scenario-cancel-2026-12-11.md` item 5) | K1 +0,58 (69 trades) / K2 +0,60 (100 trades) pp a month; K3 smalls 54 fires +0,73 % (+0,05 pp) | K1 / K2 wins −0,77 / −1,07; K3 wins 39 fires −26,04 % (−1,69 pp), stops 5 of 42 caught −13,36 → −1,11 % (+0,79 pp) | without re-entry K1 −0,18 · K2 −0,47 · K3 −0,85 · ANY −1,04 pp a month; with one re-entry K3 −0,47 … −0,87 | found after the look; the engine's own return line is the same exit with a 20 bps line; no stop ever touched the level (closest +0,5 bps, median +14,7 bps above it): the stops are a different object |
| M8 | Exit on the stalled approach, one re-entry (TK-994, 44 cells, framing audit line 47) | best cell (E + 80 bps held 30 s): small 24 fires · −17,16 % (−1,07 pp a month of cost added) | stops 38 fires · +27,53, wins 29 fires · −23,71 | −0,86 pp a month (2025 −0,68 / 2026 −0,95 / K5N −0,66), months + / − 3 / 13; all 44 cells negative in both years and on both lines (−1,19 … −3,91 without the re-entry) | «no money at this definition»: the stops line is cut by +27,53 and the wins pay more |
| M9 | Stuck-short exit at 60 s + re-entry (TK-999 / TK-1000), 16 months K0N | **239 · −29,51 → 364 · −70,75 (+125, −41,24 %)** | stops 42 · −65,31 → 15 · −23,52 (+41,79); wins 334 → 332; Σ +50,47 → +50,52 | 27 unseen days: small 12 · −1,36 → 22 · −5,37, stops 4 → 2, Σ −5,36 → −6,93 | par exchange: 1 stop ↔ ≈ 3 small minuses at −0,33 each; the exit price of those 125 is 0,21 above the toll |
| M10 | No-burst-in-N-s exit H1 (TK-1052, PS-1388, Chronicle L-959) | affected 111: small 49 · −4,80 | stops 15 · −21,97, wins 47 · +19,27; stops 42 → 27 | post-hoc −1,05 pp a month (2025 +0,33 / 2026 −1,68; the plus is October–November 2025 only), null p50 −0,95; the same-count random exit costs −0,95 | «not distinguishable»; the tape marks stops 1,45–1,55 × inside low-burst, and the exit pays the price of a random exit |
| M11 | Far take ×2 (TK-1024 ledger lever; `kb/task/TK-1024.md:60–92`) | K0N 99 → 130 · −12,5 → −16,3 (2025), 140 → 189 · −17,0 → −24,8 (2026) = −0,73 pp a month; K5N 88 → 116 · −11,2 → −14,9, 110 → 151 · −13,1 → −19,7 = −0,64 | K0N wins +10,7 / +10,9 % (128 → 97 · +57,4 → +68,1; 206 → 157 · +87,9 → +98,8): 80 wins became small minuses | net +1,38 / +0,28 (K0N), +0,65 / +0,50 (K5N) | ledger lever; its price in this vessel is ≈ 0,7 pp a month of the lever's +0,3 … +1,4 |
| M12 | Wide stop 6 % alone (TK-1024) | K0N 99 → 101 · −12,5 → −13,0 (2025), 140 → 147 · −17,0 → −17,9 (2026) = −0,09 pp a month | stops 20 → 6 / 22 → 8 (42 → 14); wins +6 / +6 | net +2,11 / +1,11 | ledger lever; the vessel receives some of the stops that stop being stops (+2 / +7 small minuses, −1,4 % in all) |
| M13 | Re-entry after the return exit (TK-992, `docs/findings/reentry-after-return-2026-12-11.md`, `second-break-2026-12-11.md`; TK-1042 B cells; H-241) | K0N 454 return exits (wins 207 · +1,93 pp, small 247 · −1,94 pp on that base): **not stabbed 50 (small 48 · −0,50); eligible after the engine's 5-min cooldown 5 = 0,32 a month**; stabbed 398 (89 %): a later signal on 0 of 404 | never-errs **+0,14 pp a month** (K5N 5 of 382, +0,14); second-break entry (the stabbed class): take 33–36 / return 64–67 / stop 0 of 100, −2,6 … −2,7 pp a month (lower bound), mirror twin −2,2 … −4,7; re-sell on the retest B1–B6 −0,82 … −4,54, B1 − A8 −6,79 [−11,80; −2,23] / −4,18 [−6,65; −1,92]; reverse into a long (H-241, old base) −99,4 $ | — | «no money at these definitions» (Stop F6 a: no engine cell); the level is killed on the first pierce (`pp`), so the class that holds the fat ones cannot re-enter |
| M14 | Wall at our fill (TK-997, seen, post-hoc cut) | wall ≥ 20 000 $ within 10 bps under L (60 trades): small 34 · −4,57 = 57 of 100 against 35 (p 0,002) | wins 20 · +8,72 = 33 of 100 against 60 (p 0,0001); stops 6 · −10,31 = 10 against 5 | skip +0,40 pp a month (2025 +0,65 / 2026 +0,28; K5N +0,61 / +0,28); 9 of 14 months negative; the cut chosen after 6 looks | lead, not in the ledger sum; random 60 of 473 as bad in 0,4 % of draws |
| M15 | No-touch timer and breakeven after a take (H-231, H-228; both tagged stops, part 1's) | — | H-231 (old base): exits the stops and cuts as many wins, fails in 8 of 8 cells (K5 · tu20 −39,4 / −21,9 $); H-228: label only, ΔΣ 0,0 (the stops never had a take first) | — | «не работает»; read with part 1; no number of this vessel |
| M16 | Coin memory (TK-945 / TK-946 / TK-957, old base; TK-1040) | pause 7 d after a small loss: 2025 cuts 10 of 62 stops with 8 % of trades (P 0,02) · 6 of 44 K5N, +21 / +14 small losses, −20 / −11 wins, ΔΣ +111 / +145 $; 2026 0 stops cut, plain pause K0 ΔΣ −184 $, Δ > 0 in 5 of 12 | TK-957: a young coin (30–60 d) after a small loss ≤ 7 d: «true + on 2025, 2026 blind» (power 0,12–0,25); TK-1040 stop-list C skip −1,54 [−2,58; −0,60] pp a month (the money sits in the riskiest and youngest coins) | own recount on the current base (appendix A items 6–7): +0,09 / +0,08 pp, below the 0,2 bar | «не ясно» (year flip); small lever |
| M17 | `xc` / `xp` (exit trigger on the opposite-side print, exit price known at arrival; TK-834, 02.12, old R2 base, entry delay 200 ms) | — | 338 of 532 exits had no seller print ≥ the threshold within 200 ms after the trigger (83 % of the delay credit sat in those); V1 `xc 3` +41,72 $ [−29,61; +140,67] and rests on three trades (without them −80,6 $) | mechanical outcome «не увидели; проверка слепа» for V1, V2, V3 (smallest visible ΣΔ 241–266 $ against |Σ R0| 98 $) | «не ясно» (H-239); TK-989 later found that after the trigger the real takers paid more (+2,2 / +8,3 bps on `rt`), on a different base: the current-base count is open |

Reading of the list: the only levers that moved this vessel by a counted amount in the engine are on the **return line (M1–M4)** and **conversions with the other vessels (M9, M11, M12)**; every lever that cut the count paid in wins at 2–4 : 1; the cost-side levers (M4, M5) found a real fee saving and lost it to missed fills. The ledger has no line for this vessel.

## 3. Hypotheses (20 rows; § 2 format; rank = place in the Queue of section 4)

Common facts for the «data» field (m, `docs/findings/event-data-fitness-2026-12-11.md`, `kb/task/TK-995.md`): **tape** (aggTrade ticks, tick store `.tk`) exact to the ms, present for 99,984 % of coin-days, since 28.06.2025; the collector module can subscribe to bookTicker, aggTrade and markPrice @ 1 s (`src/collector/binance.rs:3`) but `collect-binance` is inactive and no depth diffs are collected; whether the live order loop reads those streams was not checked here. **order book**: vendor L2 hourly files since 28.06.2025, file lag 8–108 min, live needs our own depth diffs (not collected). **liquidations**: vendor only, not live. **mark klines** 1-min, public D-1. **OI** 5-min, 4,5–8,5 min late. Engine keys named below exist in `src/breakout/keys.tsv` (`ek`, `xb`, `e2x`, `w2`, `e2`, `rm`, `rx`, `xc`, `xp`, `rs`, `rf`, `rk`, `sk`, `tt`, `tb`, `fp`, `fz`, `xe`, `xbe`). Cost of a param-only campaign: TK-1054 measured 31 cheap cells × 16 windows at 38,5 s warm / 48 s cold with the `--jobs` window driver (m); expect 1–5 min for the cells below, one engine at a time on srv.

### Arm 1 — cancel the cost (the entry that would not have been a small minus; the small minus that never opens)

**SM-01 · NEW; kin H-221 (entry on confirmation, `не работает`, tagged stops, old base), H-147, H-379 (sell-stop under the break bar's low, `new`), H-417 (close depth of the break bar, `new`) · rank 1**
- reason: a small minus is a false break: we sell on the approach at L + 20…25 bps, the price touches L, bounces 20 bps and the trade pays the toll for nothing. If the short opens only after the price has gone D bps below the level, the false breaks never open. On the stored rows (appendix A item 5) at D = 5 / 10 / 20 bps the never-reached set is n 120 / 164 / 236: **small 75 / 113 / 174 (Σ −10,73 / −15,79 / −23,08 %), wins 3 / 9 / 20 (+0,12 / +0,42 / +1,24 %), stops 42 / 42 / 42 (−65,31 %)** (all 42 stops never go below L; the smalls' lowest print is a median 10 bps below L, the wins' 92 bps): of 100 skipped at D = 10, 69 are small minuses, 5,5 wins, 26 stops (the skip threshold of section 1.4 is 3,5 : 1; this is 12,6 : 1). The tape sees it: a level touch is a price event.
- move and price: at zero shift cost the bound at D = 10 is +15,79 + 65,31 − 0,42 = +80,68 % = **+5,04 pp a month (smalls +0,99, stops +4,08, the 9 lost wins −0,03)** — not reachable. The price is the entry: each of the 451 surviving trades opens ≈ 28 bps lower (survivors' mean entry 18,0 bps above L, to 10 bps below it) against a mean win of 0,435 % (n 334). At unchanged exit prices the wins would lose up to 325 × 0,28 % = 91 % = −5,7 pp a month (mod, an overstatement because the take ladder is in NATR from the entry and moves with it); the truth lies between and only the engine says where. Price in the other vessels: wins' size and count (later entry), a beneficiary in stops (all 42; overlap with part 1, counted once in the sum), trade count (the 164 skipped never open, the slot frees). **[v3, Wave 1 (1C): the engine reads SM-01 `ek` 10 at −0.72 [−1.88; +0.35] on 16 buckets (12 old stops + 9 new stops; survivors open lower, stop money −29.5 → −39.9 %), `ek` 5 −0.95, `ek` 20 −2.50; the bound +5.04 is not reached; seen data, a direction.]**
- ceiling: COUNTED on classes (above); money nc — «engine cells `ek` 5 / 10 / 20 bps (entry after the move is confirmed, `ek` excludes only `mk`) and `xb` 0,1 / 0,2 NATR (entry only after the break of the level; by the key's rules `xb` excludes `e2` and `ek` is `ew`-bound: the `xb` cells run without lot 2 and read against S1's price), 16 windows, one driver call, ≈ 1–3 min on srv» (`src/breakout/keys.tsv`; TK-1054 cell-time).
- opposite: enter earlier or deeper in the zone (base `e 0,25`; `e` 0,15 / 0,35) and the lot split of SM-02, counted in the same pass.
- sees: tape (stored since 28.06.2025; live: aggTrade stream exists in the collector module). twin by price alone: the rule IS price alone.
- fastest way: param-only cells above; the class counts are already done on stored rows.

**SM-02 · H-215 (split lot 1 in thirds, `не ясно`), H-217 (`не работает`), H-240's «untested opposite directions `e2` / `w2` / lot-2 size»; TK-815 block E (`e2x`) · rank 4**
- reason: lot 2 rests at L + 3 bps and is filled in 75–78 % of the small losses of the old base; it is bought back ≈ 19 bps higher: **lot 2 = 76–83 % of the small-loss money** there (K5N 2025 −407,8 of −488,8 $, 2026 −249,5 of −307,3 $; m, `kb/task/TK-948.md`). `e2x` puts lot 2 behind the level by a stop order (enter only when price is X bps beyond L); `w2` is its share.
- move and price: TK-815 E (old R2 base, 01.01–30.06, 345 trades): `e2x` keeps lot 2 out of part of the false touches (lot 2 entered in 98 of 173 small minuses; the control R2 in 86 of 132), the 18 stops cost −30,93 $ in all (lot 2 absent from them), DD 71 $ (14,3 %) against 105 $ (21,0 %), Σ +17 / +3 [−126 … −144; +152 … +164] $, R:R 1,71 / 1,59, Δ > 0 in 2 of 6 months. TK-948: S1 (no lot 2) improves both cost lines in both years on both bases and costs wins (−821 / −647 $). Price: lot-2 wins; the half stake.
- ceiling: old base only (units $ at 500 $ margin lev 5 p 3); current base nc — «per-lot split of the 239 small minuses: the engine run of `x_e25_cn` with per-lot exit rows (the stored `trades.csv` carries one row per trade, not per lot), join on (sym, ent): one engine pass of ≈ 1–2 min on srv».
- opposite: a larger lot 2 and a nearer `e2` (H-240 note): counted in the same engine pass as `w2` 30 / 50 / 70 %, `e2` 0,15 / 0,3 %, `e2x` 5 / 10 / 15 bps.
- sees: tape; live yes. twin by price alone: the rule is price alone.
- fastest way: one engine pass with per-lot output for the split (minutes), then param-only cells (1–3 min).

**SM-03 · NEW lead of TK-997; kin H-361 (book wall at L after 3 minutes, `не ясно`), H-367 (`не работает`) · rank 9**
- reason: a buy wall resting just under the level is a bid that absorbs the sells of the break: the touch bounces and our short returns. Stored: wall ≥ 20 000 $ within 10 bps under L, resting 10 s before our fill: 60 trades in 50 coins, **small minuses 57 of 100 against 35 without a wall (p 0,002), wins 33 against 60 (p 0,0001), stops 10 against 5 (p 0,15)** (m, `kb/task/TK-997.md:34–36`, 473 of 616 covered).
- move and price: skip = **+0,40 pp a month (2025 +0,65 / 2026 +0,28; K5N +0,61 / +0,28)**, lead found after 6 looks at the size cut; price: its 20 wins (+8,72 %); 9 of 14 months negative (the cut set); random 60 of 473 as bad in 0,4 % of draws.
- ceiling: counted above (never-errs of the same rule = the skip itself; it is a rule, not an oracle). nc for the 24 trades of 14.11–10.12 — «vendor L2 hours of 27 days + the join, ≈ 20–40 min on srv (g)».
- opposite: a wall UNDER the level as a size-UP signal for the opposite side is not ours; the opposite action of the same rule — take the trade and widen the return line when a wall stands (A8 on wall trades) — is counted in the same read.
- sees: vendor L2 (since 28.06.2025; at 25–50 ms staleness, TK-986); live: NO depth store. twin by price alone: none (a wall is not in the price); nearest price proxy is the tape's absorption at the level (H-385), not the same object.
- fastest way: stored rows done; the unseen read needs a vendor pull; the live twin needs our own depth diffs first (the live gate).

**SM-04 · H-351 (mark price also below the level; `postponed`) · rank 11**
- reason: a tape print below L while the mark price is still above L is a thin print, not a market price; such a «break» returns — a small minus. Owner 09.12: «пока это отложим».
- move and price: nc; price: wins that broke on a thin print and ran (unknown).
- ceiling: nc — «(mark − L) in bps at the signal for the 615 setups: 1-min mark klines (public D-1 files; vendor holds the same) for ≈ 290 coins × 470 days, download + join ≈ 30–60 min on srv (g)»; the small-minus class counts to compare are in appendix A.
- opposite: mark far BELOW the tape's break = an overshoot, treated as a stronger break (size up / wider return line) — in the same table.
- sees: mark klines (public, 2 s lag, 73–90 % of the tape's range, counts untested); live: the mark stream exists in the collector module; not wired to the order loop as far as checked here. twin by price alone: the tape's own «second print below L within 1 s» (a two-print confirmation).
- fastest way: new download + join; no engine pass.

**SM-05 · H-332 (exit-free labels on every raw break: «quick return above L» = small minus), H-330 (coin-pool history as features), H-381 / H-382 / H-408 (setup classes by base, compression, crowding) · rank 16**
- reason: the 54-stratum scan of section 1.4 is flat (max ratio 1,31); a model may find interactions the single features hide. The claim must be made in the RULEBOOK form: «из 100 сигналов верны N» against the base rate — here base 42 of 100 trades that end small-or-win are small minuses; a skip pays at ≥ 78.
- move and price: nc; price: wins in the skipped set (the whole point of the threshold).
- ceiling: oracle (remove all smalls) +1,84 pp a month (K0N) / +1,52 (K5N); realistic bar: a top-decile set with ≥ 3,5 small minuses per win. nc for the model — «label all raw breaks 28.06.2025–04.12.2026 (H-332 next step), walk-forward, plant / shuffle gates, ≈ hours on srv»; the cheap proxy cells (rng24, pos24 as crude compression) are already in the scan and flat.
- opposite: head «runner» (hold if likely) — the same labels give the A8 gate of SM-15.
- sees: tape + the tick store; live yes (features known at entry). twin by price alone: the price-only feature set is the model's own baseline.
- fastest way: label table on srv; not before SM-01 says whether the false break is separable by price.

**SM-06 · H-260 (pause a coin after a small loss, `не ясно`), H-409 (coin character, `не ясно`), H-307 (stop-list after N losses, `не работает`) · rank 18**
- reason: some coins keep returning from the level (19 coins carry ≥ 3 small minuses each: 61 of 239 smalls, 96 trades, net −0,67 %, hindsight); is it a coin trait or luck.
- move and price (appendix A items 6–7, a rule counted on the 615 rows, causal, past only): pause 7 d on the coin after a small minus removes 34 trades (15 small, 15 win, 4 stops) = Σ −1,45 % = **+0,09 pp a month**; 3 d: 21 trades Σ −0,03; «previous trade of the coin was a small minus» 122 trades Σ −1,35 = +0,08; but a coin with ≥ 1 earlier small minus has 185 trades Σ **+13,84** and with ≥ 2 earlier 50 trades Σ **+6,85**: skipping those would cost 0,87 / 0,43 pp a month — **the coins that return most are the ones that pay**.
- ceiling: counted: ≤ +0,09 pp a month — a small lever for the ledger (< 0,2), moves down the queue, refuses nothing.
- opposite: size up on those coins (counted: the ≥ 1 / ≥ 2 sets above are positive) — size vessel, part 4.
- sees: our own trade log; live yes. twin by price alone: n/a (a state of the account).
- fastest way: done (stored rows, 2 s); a walk-forward by month on srv only if SM-01 / SM-14 leave room.

**SM-07 · H-342 (funding clock cells), H-343 (entries in the first seconds of a minute) · rank 19**
- reason: if entries fall on moments when the book is thin or flow is forced, the false break is more likely.
- move and price: scan cells counted (appendix A, found on these data, trials inside the 54): first 5 s of a minute 36 small : 53 win (0,68), net +12,6 %; seconds 30–59 106 : 125 (0,85) net +2,81 against seconds 5–29 97 : 156 (0,62) net +35,05 — a 32 pp difference of net, the sign is stops (21 vs 16 · −35,8 vs −23,1) not small minuses; 15–60 min after a funding stamp 35 : 36 (0,97), n 79, net −1,98.
- ceiling: counted: no cell near 3,5 : 1; the most favourable skip (15–60 min after a stamp) +0,12 pp a month; small lever.
- opposite: size up the 5–29 s cell: size vessel.
- sees: tape time stamps; live yes. twin by price alone: n/a (clock).
- fastest way: done; a same-count month-stratified null (`tools/p42/affected.py`) is the next step only if a later row needs the cell.

### Arm 2 — lower it bluntly (the exit price, the fee, a limit instead of the market)

**SM-08 · H-229 (maker return exit, `не работает`), H-018 (cut costs by limit exits, `dropped` — a reopening is the owner's word), TK-989 question 2 (ceiling rows C_i / C_ii) · rank 6**
- reason: the exit is a market buy with a 3,5 bps fee and a 1 bp slip; a maker exit costs 1,4 bps. Measured: the fee saving is real (A8m +0,13 / +0,11 pp a month; TK-870 −40,8 $ of fees) and the misses cost more than the fills save (give-ups −0,20 / −0,14; TK-870 72 give-ups −50,9 $ against +9,6 $ of fills).
- move and price: A8m − A8 −0,09 [−0,20; +0,01] (give-ups 41 / 65 trades, 40 % of the limits); the plain base (`rf 0,2`) has not been run with `rm` on the current base (TK-870 ran the old one, −31 … −3,5 $ per period). Price: the give-ups' deeper exits (−0,20 / −0,14 pp) and the fills that went straight through.
- ceiling: arithmetic never-errs (every small-minus exit a maker fill at the trigger price, 2,1 bps saved): 239 × 0,021 % = 5,0 % = **+0,31 pp a month** (all 441 return exits +0,58); plain always-fires number: the engine's `rm 1` on the plain base = nc. TK-989 question 2's two ceiling rows, apart and never summed (`kb/task/TK-989/prereg.md:39`): C_i = marketable limit at the trigger = a slippage cap only, taker fee (K5N only, by gate c), C_ii = passive at the bid at 100 % fill = nc — «re-run of the stored captures (`sim984` / npz) with the public tape read in place (≈ 0,03 core-s a coin-day by the prereg); `cap-p1.csv` holds no per-leg prices; question 2 is not started and needs the coordinator's word and its own prereg (`kb/task/TK-989.md:23`)».
- opposite: market with a worse price cap (C_i), or a longer give-up wait: in the same pass.
- sees: tape plus the book at the trigger (queue position): vendor L2 — but at return exits the vendor book's best ask sits 37 … 66 bps above the last buy print, unexplained (TK-989 gate b), so the book cannot yet price a resting exit; live: no depth store. A related key does not exist: TK-1052's path (3) «a resting limit at the entry price for lots under water» needs key `xl` (absent from `keys.tsv`; code). twin by price alone: a limit at the trigger price filled only if a print goes strictly through it (the engine's take convention).
- fastest way: engine cells `rm 1` with `rx` 30 / 60 / 100 (thousandths of a percent; `rf` > 0 and `rx` > 0 required) on the plain base, 16 windows: 1–3 min; C_i / C_ii by the capture re-run.

**SM-09 · H-239 (`не ясно`: exit trigger on the opposite-side print `xc`, price known at arrival `xp`) · rank 5**
- reason: the return exit fires on the first print beyond the line; on TK-834's old base in 338 of 532 exits no seller print ≥ the threshold followed within 200 ms, i.e. the trigger was an ask spike, and an order resting at the exchange buys the spike's top while an order arriving 200 ms later meets the normal price. A trigger that needs the opposite-side print (`xc` mask 1 = the return) and a price taken at arrival (`xp` 1 = the last print of the exit side ≤ arrival, 2 = the worse of it and the last opposite print) filters the spike.
- move and price: old base: «не увидели; проверка слепа» in all three models (TK-834); TK-948 E4 `xc 1`: ΔΣ +81 / +96 $, small line −576 / −449 (worse by 87 / 142 $), dd 2026 1,21–1,31 ×. Price: exits that wait for the opposite-side print leave later on the true returns (a deeper small minus, or a lost win).
- ceiling: arithmetic: 1 bp saved on the 239 exits = +0,149 pp a month; the T2s split gives +2,2 / +8,3 bps after the trigger: if a spike filter recovers the 2,2 … 8,3 bps: +0,33 … +1,24 pp a month on the 239 exits alone (mod, no bound — the finding says the sign is mixed). nc on the current base — «engine cells `xc 1` and `xc 1 xp 1 / 2`, 16 windows: 1–3 min».
- opposite: a trigger faster than the print (a standing stop order at the line: the exchange's stop, not ours) — a live question, not a count.
- sees: tape with the aggressor side (the engine's `xc` reads it) — no book needed; since 28.06.2025; live: the aggTrade stream carries the side. twin by price alone: «the line was crossed AND price stayed beyond it for 200 ms» (`rs`-type delay), the same filter by time.
- fastest way: param-only cells.

**SM-10 · NEW — the arrival time of our exit order · rank 13**
- reason: the engine fills the exit at the trigger print; ours exists after it. Every millisecond of the path from the trigger print to the order's arrival lets the price run: T2s +2,2 / +8,3 bps on return exits in the finding, E → E + Δ 0,7–0,9 pp a month across all legs. «Скорость есть на любом этапе»: the exit path is a speed lever of its own.
- move and price: 1 bp on the small-minus exits = +0,149 pp a month; on the 441 return exits +0,276; at 2,2 … 8,3 bps: +0,33 … +1,24 / +0,61 … +2,29 (mod; nothing in the finding bounds the sign). Price: none in the other vessels (the same fill, earlier).
- ceiling: arithmetic above (mod); the real number is a fact of live fills, nc until live legs exist; the engine has no exit-delay key (`src/breakout/tick/sim.rs:466–481`: the exit fills at the trigger print, «no exit latency in these cells», `docs/findings/fill-line-tk989-2026-12-11.md:27`) — the delay curve of the EXIT leg alone is nc: «a code key, then one batch».
- opposite: none (a slower path cannot give more).
- sees: our own fills against the tape. twin by price alone: the engine line.
- fastest way: live; a code key for the exit delay if the owner wants a model before live.

**SM-11 · H-133 (chase a better price by a virtual trigger and a short window, `кандидат`), H-086 (market vs limit when the price knifes, `не ясно`), H-085 (limit in front of a front-running order, `не ясно`), H-151 / H-154 (`dropped`) · rank 12**
- reason: the entry leg costs 1 bp of slip plus 3,5 bps of fee on every trade; for the 239 trades that end as small minuses it is half the toll.
- move and price: H-133 (pre-P-42 Bybit densities, bank note): P-12 `chase24160` passed free (p 0,0001), not on the capped B2 (p 0,0063), walk-forward 6 of 6 folds, ΔSR +0,017 ≈ $12 a month on the same trades, DSR < 0 at N ≥ 42, half B never run. Price: the chase misses the fills that went straight through (the wins with the fastest fall).
- ceiling: arithmetic: 1 bp on the entry legs of the 239 = +0,149 pp a month; of all 615 +0,384; maker entry (3,5 → 1,4 bps + slip 1 → 0) = 3,1 bps × 615 ÷ 16 = +1,19 pp a month if every trade filled as maker (mod; adverse selection removes the fastest wins first). nc — «engine cells `mk 1` (limit entry) and `mk 2` (limit on the retest) exist in `keys.tsv` (`ew` > 0; excluded with `ek`, `xb`); H-133's virtual trigger and short window has no key (code); 16 windows: 1–3 min for the `mk` cells».
- opposite: market at once on a knife (H-086's own direction), counted in the same pass.
- sees: tape (last same-side print) and the book (queue); live: tape only. twin by price alone: the limit at the last print − k ticks, filled when a print goes strictly through.
- fastest way: param-only `mk` cells now; the chase window after a code key.

**SM-12 · NEW arithmetic (kin H-018, `dropped`) · rank 20**
- reason: the toll is 8,3 bps of the 12,3 bps of S; its fee part is 6,3 bps. The fee line is the account's (Bybit VIP 3: maker 1,4 / taker 3,5 bps, RULEBOOK § 1).
- move and price: each 10 % of the fee = 0,63 bps × 239 ÷ 16 = +0,09 pp a month on the small minuses alone (+0,24 on all 615 trades' round trips, mod). No price in the other vessels.
- ceiling: toll to zero = +1,24 pp a month (K0N), +1,03 (K5N) — a scale, not a lever; not a research task.
- opposite: none (a higher tier cannot cost more).
- sees: the exchange's fee schedule; the account volume (not ours to model). twin: n/a.
- fastest way: n/a — an account decision; written so the vessel's scale is visible.

**SM-13 · NEW; the tight side of M2 (A7 `rf 0,1`: net −2,36 / −1,54, small +1,09 / +0,54 better) gated by class · rank 8**
- reason: the tight line is a net minus only because it cuts the wins that would have come back; in the bins where the runners are rarest the same line may cost little. R0b (A8 vs base, 441 `rt` exits, m): runner share by dip depth [0; 0,1) 28,7 % (122 exits), [0,1; 0,3) **22,6 % (106, below the 27 % break-even)**, [0,3; 1) 42,9 % (177), [1; ∞) 72,2 % (36).
- move and price: unknown for the tight line by bin; A7's total: small −1,42 / −1,00 pp a month against −2,51 / −1,54; the price is long wins 62 → 41 / 70 → 49.
- ceiling: nc — «the R0b table for `a7_l1` against the base (the stored cell rows on srv, join on (sym, ent), by dip depth): minutes»; plain always-fires: A7 −2,36 / −1,54.
- opposite: the loose side by bin (SM-14).
- sees: tape (dip depth is the lowest print since the fill); live yes. twin by price alone: the rule IS price alone (depth, age).
- fastest way: stored-row re-read on srv.

### Arm 3 — rules that act in the moment (if X is seen in feed F, do Y; each with its price twin)

**SM-14 · H-238 (longer return delay, `не работает`), H-240's breathing side, TK-1036 / TK-1042 R0b · rank 2**
- reason: the money of the loosened line is from not exiting at the entry price in a shallow dip: R0b — **60 % of A8's gain (+24,5 of +41,0 pp over 16 months) sits in dips < 0,1 % (122 setups, 35 runners = 28,7 %, +1,24 each, 87 deeper exits −0,22 each)**; the deep bins pay less per runner (+0,37 at ≥ 1 %) and cost more per deeper exit (−0,41). A rule: if the lowest print since the fill is less than 10 bps below L when the return line is crossed, hold to `rf 0,5`; otherwise exit at 0,2.
- move and price: ceiling of the bin = +24,54 pp over 16 months = **+1,53 pp a month (found after the look, seen, post-hoc)**, against A8's +2,98 and D03's +0,79; cost: the 87 deeper exits (−19,1 % of the bin's 43,4 % gross) — about a quarter of A8's cost (−75,6 %) for 60 % of its gain. In this vessel: the bin's small minuses become −0,31 each instead of −0,12 (price) and 35 become runners; stops 0. 27 unseen days: A8 was −4,79 (wins +1,39 against +2,34, small minuses 16 · −5,19), so the bin read needs its own unseen check.
- ceiling: counted on stored rows (above); nc for the engine cell — «`rf` loosened only for a dip < 0,1 %: one code key or a re-read of the stored a8 rows with the bin gate applied post-hoc (that is only the table above): minutes on srv».
- opposite: the tight line by bin (SM-13), counted in the same pass.
- sees: tape; live yes. twin by price alone: the rule is price alone; the twin of the in-moment idea «the retest continues» is the same dip depth with the age cut (`rs` hold of 15–30 s, A3: +2,73 / +2,68).
- fastest way: stored rows + one cell.

**SM-15 · PS-1384 gauge (registered; the engine key with a shadow base exit is a later code task), H-382 / H-381 in spirit · rank 3**
- reason: the A8 line pays by the runner share and the payoff per runner; R0b (m): the share stayed above the 27 % break-even in 15 of 16 months (2026-02 25,9 % is the one below; 2026-10 28,6 % just above; 2026-09 / 11 50 %), what faded in 2026-09 / 10 / 11 was the payoff per runner (+0,28 / +0,49 / +0,57 against +0,73) and the cost per deeper exit (−0,43 / −0,28 / −0,45 against −0,27) (`kb/task/TK-1042/data/r0b.md`, `kb/task/TK-1042.md:21`): a runner-share gauge alone would not have switched off in September. A lagged causal gauge of the net per touched setup (N = 30 setups, size and share together) switches A8 on and off.
- move and price: oracle (hold only the 161 runners) = **+7,32 pp a month**, A8 as run +2,98 (+7,32 − 4,75); a gauge between them. Price: small minuses −3,9 / −3,7 pp a month while on; the unseen 27 days −4,79 while on.
- ceiling: counted above; the gauge's own value nc — «forward only: PS-1384, one read on the first new days from D0 = 14.12.2026 on the owner's word» (a second rule on the same seen rows is in-sample). Stored-row part (minutes): the split of the 161 runners by the control's class — small minus (239) against small win (202) — nc: «a8_l1 and x_e25_cn rows on srv, join on (sym, ent)».
- opposite: the gauge on the other side (switch ON when the lagged net is negative = contrarian): same table.
- sees: our own trade log (touched setups); live yes. twin by price alone: a fixed switch (always on = A8: the month beats the base in 13 of 16, not in 2026-02 −1,65, 2026-09 −1,72, 2026-10 −1,57; `kb/task/TK-1036/data/monthly-robust.md`).
- fastest way: stored-row split now; the gauge read is a forward event.

**SM-16 · NEW from the coupling — the opposite of the far take: a nearer first take (`t_low` below the base 1,0 NATR; `q` the share of the position in takes) · rank 7**
- reason: the far take pays +10,7 / +10,9 % of wins and 80 wins → small minuses (−0,73 pp a month). A small minus that had already gone our way and came back is a win that did not close: **115 of 239 (48 %) had an own-life MFE ≥ 30 bps, 62 (26 %) ≥ 40 bps, 45 (19 %) ≥ 50 bps, 13 ≥ 75 bps**; 317 of the 334 wins (95 %) went ≥ 36 bps our way in their own life (p5 0,36 %, min 0,19 %). A nearer first take would convert some of them at the cost of the average win.
- move and price: money nc (a replay of a whole-position take at T on the own-life MFE reads +0,86 … +3,3 pp a month at T ≥ 0,5 % — discarded: it ignores the lot shares and the queue, an overstatement, label g). Price: the average win falls from +0,435 % (the far take's inverse).
- ceiling: counts above (small minuses touching T); money nc — «cells `t_low` 0,5 / 0,7 NATR (the ladder moves with it) and `q` 30 / 70 % against the base on the 16 windows: 1–3 min».
- opposite: the far take (measured, ledger).
- sees: tape; live yes. twin by price alone: the rule is price alone.
- fastest way: param-only cells.

**SM-17 · H-241 (reverse into a long after the return exit, `не работает`), H-375 / H-376 (retest as re-add; sell the bounce, `new`), TK-992 S1 · rank 17**
- reason: after the return exit the price falls on in the median −9,2 % within 24 h (m); the class that does not stab the level could be re-armed at once.
- move and price: counted: S1 not stabbed 50 of 454 return exits, eligible after the 5-min cooldown 5 = 0,32 a month; never-errs **+0,14 pp a month** (K5N +0,14) — below 0,2, a small lever; the stabbed class (89 %) has no later signal at all (0 of 404); second-break entry and re-sell on the retest are negative (M13).
- ceiling: counted: +0,14. If the cooldown is dropped for the unstabbed class the 50 cases open: money nc — the finding stopped at «no engine cell, no key (F6 a)», but the keys exist: `c` (coin pause after a trade, minutes) and `reentry` (`keys.tsv:151,155`): «cells `c` 0 / 1 and `reentry` 1 / 2 on the 16 windows, 1–3 min» (the ceiling +0,14 says it does not pay for itself).
- opposite: the reverse long (H-241, old base −99,4 $).
- sees: tape; live yes. twin by price alone: the same rule on the entry price.
- fastest way: param-only cells (`c`, `reentry`).

**SM-18 · H-394 / H-405 (tape burst at the break), H-385 / H-386 (absorption, a big actor against us), TK-833 / TK-834 mechanism · rank 10**
- reason: at the return trigger read the tape for 200 ms: a rise to the line on a few prints and a gap in the ask (a spike) is a thin return; a real buy burst is the return. Exit now on the burst, wait one window on the spike. This is the mechanical sibling of SM-09 with a richer read of the same tape.
- move and price: nc on the current base; the nearest counted rows: TK-1052 H1 (exit when no burst: −1,05 pp a month, not distinguishable, small 49 · −4,80 touched) and TK-834 (338 of 532 old exits were spikes). Price: a delayed exit on a true return costs a deeper small minus.
- ceiling: nc — «burst of buy prints in the 200 ms after the trigger for the 441 return exits and the runner label of SM-15: the tick store of the 441 exits, ≈ 20–40 min on srv (g)».
- opposite: the same read as a hold gate (loosen when the buyers are absent) — the A8 gate of SM-15 with a tape feature.
- sees: tape; live yes. twin by price alone: the same wait by time (`rs` of 0,2 s).
- fastest way: stored ticks + labels.

**SM-19 · H-381 / H-382 (setup classes with their own management: break from a compressed base vs continuation; time exit 12 vs 6 bars without +1R; SRC-001 mapping F06 / F20) · rank 15**
- reason: SRC-001's author manages two classes differently; for our line the question is whether the small-minus share and the runner share differ by class (compression of the base before the break, the move already made).
- move and price: nc; proxies in the scan (range of the last 24 h, position in it) are flat: small : win 0,57–0,83 over the range terciles (busy coins 0,57, quiet 0,83), 0,69–0,75 over the position terciles.
- ceiling: nc — «compression of the 30-min bars before the break for 615 setups from the tick store: ≈ 15–30 min on srv (g)».
- opposite: the same class split with a longer hold for the class with the high runner share.
- sees: tape (bars built from ticks); live yes. twin by price alone: the same split by the coin's 24 h range (already counted, flat).
- fastest way: new bar feature + the existing labels.

**SM-20 · NEW — the return line in the coin's volatility, not in percent · rank 14**
- reason: `rf` is a fixed percentage of the price for every coin; the small-minus share is 0,83 per win on the quiet third of coins and 0,57 on the busy third (range of the last 24 h, appendix A item 8: 85 : 103 against 71 : 124, nets +11,1 and +33,6 %), so a 20 bps line is a different distance in NATR for each coin.
- move and price: nc; price: wins on the coins where the line moves.
- ceiling: nc — «`rf` has no NATR form in `keys.tsv` (a code key), then the dose cells 0,3 / 0,5 / 0,7 NATR on 16 windows».
- opposite: a percent line on volatile coins and a NATR line on quiet ones (two-sided in the same pass).
- sees: tape (NATR from the coin's own bars); live yes. twin by price alone: the rule is price alone.
- fastest way: a code change then one batch.

Coverage of the 18 bank rows tagged `small-minuses`: H-018 SM-08 / SM-12, H-085 / H-086 / H-133 / H-151 / H-154 SM-11 (H-154, scattered limits 0,2–0,7 % below the price, is an entry ladder: read with H-217 in SM-02), H-215 / H-217 / H-240 SM-02 and M6, H-229 SM-08, H-238 SM-14, H-239 SM-09, H-241 SM-17, H-330 SM-05, H-351 SM-04, H-379 SM-01. Not used: H-127 (funding on a 4-h hold: the small minuses live a median 30 s), H-129 (`не работает`: cancel an unfilled entry order; no unfilled-entry line in the rows read here). Rows tagged stops that act on the entry geometry are cited where the object is shared: H-221, H-147, H-260, H-307. A status change of a bank row (`dropped` → reopened) is the owner's word, not this file's.

## 4. Queue and the thought experiment

### 4.1 Queue — by counted ceiling and by cost, cheapest decisive counts first

| order | row | counted ceiling (label) | next count: what · where · cost |
|---|---|---|---|
| 1 | SM-01 confirmation entry | class counts done (m); bound +5,04 pp a month at zero shift (mod, unreachable); money nc | cells `ek` 5 / 10 / 20, `xb` 0,1 / 0,2, `e` 0,15 / 0,35 × 16 windows · srv engine, driver `GROUP=win` · 1–3 min. **Decides the whole cancel arm: if the shift cost eats the bound, the small-minus count is not cancellable by timing.** |
| 2 | SM-14 shallow-dip hold | +1,53 pp a month (m on stored rows, found after the look) | the bin gate on stored a8 rows + one cell · srv · minutes |
| 3 | SM-15 runner gauge | oracle +7,32, A8 +2,98 (m); gauge nc | split of the 161 runners by control class · srv stored rows · minutes; gauge = forward read on the owner's word |
| 4 | SM-02 lot 2 behind the break / lot share | old base: lot 2 = 76–83 % of the line (m); current nc | per-lot split of the 239 (one engine pass with per-lot output) · srv · minutes; then `w2` / `e2` / `e2x` cells · 1–3 min |
| 5 | SM-09 `xc` / `xp` | +0,33 … +1,24 pp a month if the spike part is recovered (mod, sign mixed) | cells `xc 1`, `xc 1 xp 1 / 2` × 16 windows · 1–3 min |
| 6 | SM-08 maker / limit exit | +0,31 pp a month never-errs arithmetic (mod); A8m measured −0,09 | cells `rm 1` with `rx` 30 / 60 / 100 on the plain base · 1–3 min; TK-989 C_i / C_ii by the capture re-run (needs the coordinator's word) |
| 7 | SM-16 nearer first take | 115 of 239 touch 30 bps (m); money nc | cells `t_low` 0,5 / 0,7 NATR and `q` · 1–3 min |
| 8 | SM-13 tight line by class | A7 −2,36 / −1,54 as a whole (m); by bin nc | R0b table for `a7_l1` · srv stored rows · minutes |
| 9 | SM-03 wall at fill | +0,40 pp a month, lead found after the look (m) | the 24 trades of 14.11–10.12 need vendor L2 · srv · 20–40 min (g); live needs our own depth diffs |
| 10 | SM-18 tape at the trigger | nc | stored ticks of the 441 exits · srv · 20–40 min (g) |
| 11 | SM-04 mark vs level | nc | public mark klines + join · srv · 30–60 min (g) |
| 12 | SM-11 entry-leg price | +0,149 pp per bp on the 239; +1,19 maker all-fill (mod) | cells `mk 1` / `mk 2` now (1–3 min); the chase window after a code key |
| 13 | SM-10 exit path speed | +0,149 pp per bp on the 239 (mod) | live legs, or a code key for an exit delay · nc |
| 14 | SM-20 NATR line | nc | code key, then cells · hours incl. the change |
| 15 | SM-19 setup classes | nc | bar compression feature · srv · 15–30 min (g) |
| 16 | SM-05 raw-break labels | oracle +1,84; needs 78 of 100 | label all raw breaks · hours · after SM-01 |
| 17 | SM-17 re-arm after the unstabbed return | +0,14 (m, never-errs) | below 0,2: ledger-small |
| 18 | SM-06 coin memory | +0,09 (m, rule counted) | done; below 0,2 |
| 19 | SM-07 time cells | +0,12 best cell, 54-cell scan (m) | done; below 0,2 |
| 20 | SM-12 fee line | +1,24 at toll zero (mod); +0,09 per 10 % | account, not a task |

The first seven counts are param-only engine cells and stored-row re-reads: together ≈ 15 min of srv wall plus one engine pass with per-lot output. They are independent of each other except for one: SM-14 / SM-15 / SM-13 share the stored a8 / a7 rows, SM-01 / SM-02 share the entry cells; run them as one `--jobs` campaign per group.

### 4.2 Thought experiment: what this vessel alone would have to give for the next rung of `В-271` (3 → 4 % a month at 500 $)

The gap: from the rung itself +1,0 pp a month (16 % of the deposit over the 16 table months); from the K0N engine line 3,15 → 4 it is +0,85 and from K5N 3,85 → 4 it is +0,15, and from the fill line E + Δ (K5N 3,2 at most) it is +0,8 (`docs/findings/fill-line-tk989-2026-12-11.md`; the gaps of the rung E + Δ, K0N 500 $ 0,45–0,62 and K5N 500 $ 0,80–0,83, are in `docs/findings/reentry-after-return-2026-12-11.md:17`). The rung is the sum of levers (RULEBOOK § 1); the question is only the size of this vessel's share.

| route inside the vessel (K0N; K5N in brackets) | what has to happen for +1,0 pp a month | counted reach |
|---|---|---|
| cancel at no cost to wins or stops | 130 of 239 small minuses (54 %) never open [of 198: 130 (66 %); for +0,8: 104 (53 %)] | filters on 54 strata: none near the 3,5 : 1 the skip needs; SM-01's skipped set is 12,6 : 1 but pays in the entry |
| convert into average wins | 29 of 239 (12 %) become wins of +0,435 % [23 of 198 for +0,8] with nothing else moving | only 38 of 239 small minuses never rise ≥ 2,5 % in the next 24 h (raw, the order of touches unknown); a hold-through rule would have to be right on 29 of them at the trigger (precision 76 %); A8 holds 161 runners of 441 and pays 280 deeper exits |
| lower S by price alone | S from 0,1235 to 0,0566 % [K5N for +0,8: 0,0587] — below the toll (0,083): **impossible**; at the floor (every exit a scratch) +0,60 | the cost arms reach at most +0,60 (scratch) … +1,24 (toll zero) and every fill advantage (maker, speed, chase) is bounded by the fee 6,3 bps + slip 2 bps |
| a mix of the above | e.g. maker exit +0,31 (never-errs) + shallow hold +1,53 (post-hoc) + SM-01's smalls +0,99 (zero shift) | the sum of the three ceilings is 2,8 — the real figures are nc for two of them and seen-only for the third; no row of the vessel reaches +1,0 alone |

Reading: **by price alone this vessel can give at most +0,6 … +1,2 pp a month; to give +1,0 it has to give it through counts (SM-01, SM-02) or conversions (SM-14, SM-15)** — that is, through the wins and stops it is coupled to. The cheapest decisive count is the entry cells of SM-01 (1–3 min): if the shift cost eats its +5,04 bound, the vessel is carried by SM-14 / SM-15 with their seen-data +1,5 … +3,0 and a forward gauge; if it does not, the cancel arm is the largest line of the plan and part 1 (stops) shares it.

## Appendix A — counts made for this plan (local, stored rows, no engine, no srv; each ≤ 2 s of one python process)

Command from the repo root: `python -I plan_counts.py` (script A below; a scratch file, not committed — one python process, ≈ 2 s, exit 0) and, for the recount of the month table, the age / post-exit percentiles, the clock strata and the entry-distance bands, script B (appended to the prelude of A, the lines before `def S(g):`; run the same way, ≈ 2 s). Files and rows read: `kb/task/TK-1026/data/trades.csv` (615 rows: period, sym, ent, ext, kind, pnl_pct, e8, own-life and raw 24 h / 4 h price extremes), `kb/task/TK-1029/retests.csv` (615 rows: level_e8, exit_px, exit_move_pct, lvl_vs_entry_pct, post24_min / max), `kb/task/TK-1003/data/rows.csv` (cell K0N 650 rows, 615 matched on (sym, ent); the other 35, among them the 24 unseen-day rows, were not used: pre1, pre4, pre24, rng24, pos24, beta30, vol30, liq30, age), `kb/task/TK-1024/data/monthly-classes.md` and `monthly.md` (16 months × two lines). Class rule (checked: 334 wins +145,29 / 239 small −29,51 / 42 stops −65,31 / net +50,47 = TK-1000's old-period line to the cent): stop = kind `stop`; win = other, pnl > 0; small minus = other, pnl ≤ 0.

1. Base: 615 rows, classes as above. 2. Small minuses: age < 5 / < 15 / < 60 s = 71 / 101 / 143, ≥ 300 s 45; own MFE ≥ 0,2 / 0,3 / 0,4 / 0,5 % = 200 / 115 / 62 / 45; exit move mean −0,040 % (94 with gross ≥ 0), pnl mean −0,123 %. 3. Entry above L < 0,20 %: 282 trades (110 small −16,48, 152 wins +74,76, 20 stops −34,38, net +23,91). 4. After the exit: 38 of 239 never rise ≥ 2,5 % in 24 h. 5. Depth below the level and the confirmation entry: D = 5 / 10 / 20 bps never-reached sets n 120 / 164 / 236 (small 75 / 113 / 174, wins 3 / 9 / 20, stops 42); small never below L 25, stops never below L 42, wins with depth < 10 bps 9. 6. Coin memory: ≥ 1 earlier small minus on the coin 185 trades Σ +13,84; ≥ 2 earlier 50 trades Σ +6,85. 7. Pause after a small minus on the same coin: 3 d 21 trades Σ −0,03, 7 d 34 trades (15 / 15 / 4) Σ −1,45; previous trade a small minus 122 trades Σ −1,35. 8. Strata (small : win, net): pre1 lo 84 : 104 −1,5, mid 81 : 109 +25,2, hi 73 : 117 +25,6; pre4 81 : 116 +26,4 / 71 : 115 +20,9 / 86 : 99 +2,0; pre24 85 : 107 +21,5 / 81 : 106 +8,4 / 71 : 116 +17,9; rng24 85 : 103 +11,1 / 82 : 103 +4,6 / 71 : 124 +33,6; pos24 82 : 112 +26,8 / 79 : 106 +4,8 / 77 : 112 +17,7; beta30 78 : 99 +14,1 / 73 : 109 +22,0 / 75 : 102 +7,2; vol30 72 : 103 +9,4 / 73 : 101 +14,1 / 73 : 97 +19,8; liq30 70 : 107 +15,4 / 73 : 97 +9,4 / 75 : 97 +18,5; age 73 : 113 +25,1 / 89 : 103 +6,1 / 77 : 118 +19,2 (terciles low / mid / high of the K0N rows that carry the feature; rows with an empty value are dropped). Hours, weekdays, funding-clock, BTC terciles (`kb/task/TK-1001/data/trade_btc.csv`, 639 rows, 615 joined; a separate join of the same kind) and second-of-minute blocks were read the same way and are summarised in SM-07 and 1.4.
9. A discarded count: a replay of «sell the whole position at +T % of own-life MFE» reads +0,86 … +3,3 pp a month for T ≥ 0,5 % and is not used (ignores the lot shares, the queue and the engine's trail; overstated).

### Script A (items 1–8)

```python
# TK-1107 small minuses: counts on stored local rows. Run from the repo root: python -I plan_counts.py
import csv, datetime
from collections import Counter, defaultdict
R = lambda p: list(csv.DictReader(open(p, encoding='utf8')))
T = R('kb/task/TK-1026/data/trades.csv')            # 615 base trades (x_e25_cn), own-life + raw path extremes
RT = {(r['sym'], r['ent']): r for r in R('kb/task/TK-1029/retests.csv')}   # 615 rows: level, exit price, entry-above-level
F = {(r['sym'], r['ent']): r for r in R('kb/task/TK-1003/data/rows.csv') if r['cell'] == 'K0N'}  # entry-time features
for x in T:
    x['cl'] = 'stop' if x['kind'] == 'stop' else ('win' if float(x['pnl_pct']) > 0 else 'small')
    x['p'] = float(x['pnl_pct']); e = float(x['e8']); k = (x['sym'], x['ent'])
    x['age'] = (int(x['ext']) - int(x['ent'])) / 1000
    x['mfe'] = (e - float(x['life_pmin'])) / e * 100; x['mae'] = (float(x['life_pmax']) - e) / e * 100
    r = RT[k]; L = float(r['level_e8'])
    x['depth'] = (L - float(x['life_pmin'])) / L * 1e4          # bps the price went below the level (own life)
    x['above'] = -float(r['lvl_vs_entry_pct']); x['gross'] = float(r['exit_move_pct'])
    x['post_max'] = float(r['post24_max']); x['post_min'] = float(r['post24_min'])
def S(g):
    c = Counter(z['cl'] for z in g); s = lambda k: round(sum(z['p'] for z in g if z['cl'] == k), 2)
    return f"n={len(g)} small={c['small']} win={c['win']} stop={c['stop']} Ssmall={s('small')} Swin={s('win')} Sstop={s('stop')} net={round(sum(z['p'] for z in g), 2)}"
sm = [x for x in T if x['cl'] == 'small']
print('1 base', S(T))
print('2 small minuses: age <5/<15/<60/>=300 s', [sum(x['age'] < a for x in sm) for a in (5, 15, 60)], sum(x['age'] >= 300 for x in sm),
      '| own MFE>=0.2/0.3/0.4/0.5 %', [sum(x['mfe'] >= a for x in sm) for a in (.2, .3, .4, .5)],
      '| gross mean %', round(sum(x['gross'] for x in sm) / len(sm), 3), 'gross>0', sum(x['gross'] > 0 for x in sm),
      '| pnl mean %', round(sum(x['p'] for x in sm) / len(sm), 3))
print('3 entry above level <0.20 %:', S([x for x in T if x['above'] < 0.20]), '| small only', S([x for x in sm if x['above'] < 0.20]))
print('4 post-exit 24 h: small with max rise <2.5 %:', sum(x['post_max'] < 2.5 for x in sm), 'of', len(sm))
for D in (5, 10, 20):
    print(f'5 confirmation entry D={D} bps: skipped (never {D} bps below the level):', S([x for x in T if x['depth'] < D]))
print('5b depth below level (own life): small never below L', sum(x['depth'] <= 0 for x in sm), '| stops never below L', sum(x['depth'] <= 0 for x in T if x['cl'] == 'stop'),
      '| wins with depth<10', sum(x['depth'] < 10 for x in T if x['cl'] == 'win'))
T.sort(key=lambda z: int(z['ent']))
for K in (1, 2):
    hist = defaultdict(list); sk = []
    for x in T:
        if sum(c == 'small' for e, c in hist[x['sym']] if e <= int(x['ent'])) >= K: sk.append(x)
        hist[x['sym']].append((int(x['ext']), x['cl']))
    print(f'6 coin memory: skip a coin with >= {K} earlier small minuses:', S(sk))
for D in (3, 7):
    sk = []
    for s in {x['sym'] for x in T}:
        l = [x for x in T if x['sym'] == s]
        for a, b in zip(l, l[1:]):
            if a['cl'] == 'small' and 0 <= (int(b['ent']) - int(a['ext'])) / 864e5 <= D: sk.append(b)
    print(f'7 pause {D} d after a small minus (same coin): ', S(sk))
rows = [x for x in T if (x['sym'], x['ent']) in F]
for f in ('pre1', 'pre4', 'pre24', 'rng24', 'pos24', 'beta30', 'vol30', 'liq30', 'age'):
    v = sorted(float(F[(x['sym'], x['ent'])][f]) for x in rows if F[(x['sym'], x['ent'])][f] not in ('', 'nan')); n = len(v); c1, c2 = v[n // 3], v[2 * n // 3]
    out = []
    for lab, fn in (('lo', lambda a: a < c1), ('mid', lambda a: c1 <= a < c2), ('hi', lambda a: a >= c2)):
        g = [x for x in rows if F[(x['sym'], x['ent'])][f] not in ('', 'nan') and fn(float(F[(x['sym'], x['ent'])][f]))]
        c = Counter(z['cl'] for z in g); out.append(f"{lab} {c['small']}:{c['win']} net {sum(z['p'] for z in g):.1f}")
    print('8 stratum small:win', f, '|', ' | '.join(out))
```

### Script B (month recount, percentiles, clock strata, entry-distance bands; prelude of A first)

```python
from collections import Counter, defaultdict
# (prelude = the lines of script A above `def S(g):`)
def q(v, ps):
    v = sorted(v); n = len(v); return [round(v[min(n-1, int(p*n))], 3) for p in ps]
sm = [x for x in T if x['cl']=='small']; wn=[x for x in T if x['cl']=='win']; sp=[x for x in T if x['cl']=='stop']
print('age small p25/50/75/90', q([x['age'] for x in sm],(.25,.5,.75,.9)))
print('age win p50', q([x['age'] for x in wn],(.5,)), 'stop p50', q([x['age'] for x in sp],(.5,)))
print('above small p10/50/90', q([x['above'] for x in sm],(.1,.5,.9)), 'all', q([x['above'] for x in T],(.1,.5,.9)))
print('post_min small p10/50/90', q([x['post_min'] for x in sm],(.1,.5,.9)), 'post_max', q([x['post_max'] for x in sm],(.1,.5,.9)))
print('win mfe p5/min', q([x['mfe'] for x in wn],(.05,)), min(x['mfe'] for x in wn), 'wins mfe>=0.36', sum(x['mfe']>=0.36 for x in wn), len(wn))
print('smalls mfe>=0.75, 1.0', sum(x['mfe']>=.75 for x in sm), sum(x['mfe']>=1.0 for x in sm))
print('depth small p10..p90', q([x['depth'] for x in sm],(.1,.25,.5,.75,.9)), 'win', q([x['depth'] for x in wn],(.1,.5)))
# coins with >=3 smalls
c = Counter(x['sym'] for x in sm); big=[s for s,n in c.items() if n>=3]
print('coins >=3 smalls', len(big), 'smalls', sum(c[s] for s in big), 'trades', sum(1 for x in T if x['sym'] in big), 'net', round(sum(x['p'] for x in T if x['sym'] in big),2))
# month tables of classes
mo = defaultdict(lambda: Counter()); ms = defaultdict(lambda: defaultdict(float))
for x in T:
    m = x['mo']; mo[m][x['cl']] += 1; ms[m][x['cl']] += x['p']
for m in sorted(mo): print(m, dict(mo[m]), {k: round(v,2) for k,v in ms[m].items()}, round(sum(ms[m].values()),2), sum(mo[m].values()))
# time cells
def sec(x): return (int(x['ent'])//1000) % 60
for lab, fn in (('0-4s', lambda x: sec(x)<5), ('5-29', lambda x: 5<=sec(x)<30), ('30-59', lambda x: sec(x)>=30)):
    g=[x for x in T if fn(x)]; cc=Counter(z['cl'] for z in g)
    print('sec', lab, len(g), cc['small'], cc['win'], cc['stop'], round(sum(z['p'] for z in g),2), 'stops sum', round(sum(z['p'] for z in g if z['cl']=='stop'),2))
# funding: minutes after 00/08/16 UTC stamp
def fm(x):
    d=datetime.datetime.utcfromtimestamp(int(x['ent'])/1000); return ((d.hour%8)*60+d.minute)
for lab, fn in (('0-15', lambda m: m<15), ('15-60', lambda m: 15<=m<60), ('60-420', lambda m: 60<=m<420), ('420-480', lambda m: m>=420)):
    g=[x for x in T if fn(fm(x))]; cc=Counter(z['cl'] for z in g)
    print('fund', lab, len(g), cc['small'], cc['win'], cc['stop'], round(sum(z['p'] for z in g),2))
# 4h blocks (UTC)
for b in range(4):
    g=[x for x in T if datetime.datetime.utcfromtimestamp(int(x['ent'])/1000).hour//6==b]; cc=Counter(z['cl'] for z in g)
    print('hour6', b, len(g), cc['small'], cc['win'], cc['stop'], round(sum(z['p'] for z in g),2))
for d in range(7):
    g=[x for x in T if datetime.datetime.utcfromtimestamp(int(x['ent'])/1000).weekday()==d]; cc=Counter(z['cl'] for z in g)
    print('wd', d, len(g), cc['small'], cc['win'], cc['stop'], round(sum(z['p'] for z in g),2))
# entry above bands
bands=[(0,.05),(.05,.10),(.10,.15),(.15,.20),(.20,.25),(.25,9)]
for a,b in bands:
    g=[x for x in T if a<=x['above']<b]; cc=Counter(z['cl'] for z in g)
    print('above', a,b, len(g), cc['small'], cc['win'], cc['stop'], round(sum(z['p'] for z in g),2))
```

Months table of 1.2: parse of `monthly-classes.md` (K0N / K5N base column, $ ÷ 5) and `monthly.md`; the K0N sums of the recounted months are 12,54 (2025) and 16,97 (2026) against TK-1024's 12,5 / 17,0; the K5N $ cells ÷ 5 sum to 11,2 / 13,0 against 11,2 / 13,1 (the dollar rounding of the source).

## Weak points

- All seen data; the counts of appendix A were made after the look, 54 strata and 3 confirmation depths; no p-value is claimed; the strata and the depth cut are leads, not levers.
- The toll (0,083 %) is by difference of two stored columns (mean money result and mean exit move at lot 0); lot shares are not separated; it agrees with the engine's fee line (8,3 bps) to the digit, which is a consistency check, not a second measurement.
- SM-01's class counts use own-life lowest prints against `level_e8`; the engine's own touch tolerance may differ by a tick (25 of 239 small minuses «never below L» while being return exits).
- The K5N pp cells of the month table carry ±0,1 from dollar rounding; the K5N 27-day line is nc; the K5N gross move (and so the K5N toll and floors in 1.4) is taken from K0N.
- «Found after the look» for M1 / M3 / SM-14 bins (R0b is a post-hoc description by the critic's own label); the A8 line is negative on the 27 unseen days, and those days are used up — any further rule needs days after 10.12.2026 (the forward read of PS-1384 from 14.12.2026).
- The old-base numbers (TK-870, TK-948, TK-815, TK-834) are in $ at 500 $ margin, lev 5, p 3 and are not converted to pp a month; they show direction and ratios only.
- The ceilings marked mod are arithmetic on the counts; none is a result.
