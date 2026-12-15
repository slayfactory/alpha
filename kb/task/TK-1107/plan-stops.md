# TK-1107 · plan of the breakout (`П-42`) · vessel STOPS (part 1 of 4)

Written 15.12.2026 from stored cards, the bank (`chron.py hyp`), the stored rows of the cards and a few counts made here on those rows (section 4, every count with its command, file and row count). Nothing was run on srv, no engine pass. Siblings: small minuses, wins, size + trade count (parts 2–4 of the same plan); the card `kb/task/TK-1107.md` is written by part 4.

Owner words (15.12, verbatim): «нужен большой обоснованный план с множеством гипотез на основе сообщающихся сосудов» · «основная аксиома - скорость» · «в среднем вообще нахуй забудь слово». His later word (15.12): «скорость есть на любом этапе. ну кроме планирования. планирование и так недолгий процесс». On the stop itself: «нахуй нам большой стоп. или нахуй нам вообще любой маломальсктй стоп если мы можем быстро капитулировать при локальной отмене сценария при сохранении идеи сетапа. с перезаходом например если сетап не кололся» (11.12) · «широкий стоп понятно почему сработал. пересидка банальная» (10.12) · «в общем мой поинт там был такой - страховка не нужна потому что мы туда не собираемся идти» (11.12) · «ну и нахуй мне такой стоп у меня будет ликвидация позиции по марже в любом случае» (11.12).

## 0. How to read

- Frame: `docs/research/VESSELS.md`: month % = wins n × W − small minuses n × S − **stops n × L**. This page is the vessel STOPS: n stops a month and L loss per stop. Position = the whole deposit, no leverage (`В-274`); money = % of the deposit; fee Bybit VIP 3 (maker 1,4 / taker 3,5 bps), engine fills as they are. A bare mean is never the result: every rate stands beside its counts, the months it comes from, the negative months and the worst month. «pp a month» = Σ of the window ÷ k window-months and always stands next to the monthly rows.
- Windows: 16 window-months 01.08.2025 – 13.11.2026 (2025 = Aug–Dec, 5 months; 2026 = Jan–13 Nov, 11 months, November is 13 days) = **seen**; the 27 days 14.11 – 10.12.2026 are **unseen and now used up** (TK-1000). Older cards quote 15,4 months for the same trades (−4,24 pp instead of −4,08 pp: only the divisor differs).
- Lines: **K0N + e** (615 trades in the 16 months, 639 to 10.12) and **K5N + e** (528 trades; 527 of them are K0N trades, so the two lines are nested and their stop counts are not independent; K5N = K0N plus the hot-coin skip `fu`, H-212, TK-1021 inventory §2.1). «+e» = the entry zone 0,25 % (H-214) is inside both lines.
- Labels: «измерено» = a count on stored rows (file named); «модель» = arithmetic on counted inputs (formula shown); «догадка» = a reason nobody has checked. Everything is seen data, found on these data, unless a row says «forward». No row here is a verdict (`В-282`): every one ends in what works and what to try next.
- «not counted: <count, stored rows, cost>» marks a ceiling that needs srv or a new engine pass; a count on rows stored in this tree that costs minutes was made (section 4).

**The answer in six lines (all «измерено» unless marked).**
1. K0N + e: 42 stops in 16 months = −65,31 % = −4,08 pp a month; K5N + e: 32 stops = −48,66 % = −3,04 pp. The loss per stop has TWO values, not one: 34 half-lot stops at −1,16 … −1,42 % (Σ −43,61) and 8 two-lot stops at −2,50 … −3,05 % (Σ −21,70 = 33 % of the stop money).
2. The stop count a month is not stable: 0 to 7 stops in a month (K0N), 4 negative months, all four are months with 4 or more stops; months with 3 or fewer stops: 11 of 11 non-negative. Without its stop line every K0N month is at least +1,34 %.
3. The 27 unseen days: 4 stops of 24 trades (−6,35 % of −5,36 % net), the worst stretch of the whole history by stops.
4. Cancelling the cost (an exit that turns a stop into a small minus) costs ≥ 1 % of cut wins and small minuses per 1 % of stop money saved in every measured cell; the one cell that clears it is the wide stop (10 % alone +1,06 pp, 6 % alone +1,42 pp a month, seen), which pays with a tail (RIVERUSDT −10,15 % on 10.12).
5. Lowering the cost bluntly (skips, pauses, calendar, coin memory) gives ceilings of +0,00 … +0,40 pp (pauses, counted here) up to +1,41 pp in 2025 only (level below); none is separable from scan luck yet.
6. The next rung (3 → 4 % at 500 $) needs +0,10 … +1,6 pp a month from the sum of levers; the stops vessel alone would have to give 3 … 39 % of its own line (section 5).

## 1. The vessel now

### 1.1 By line and period (n and L of stops; source: `kb/task/TK-999/data/report.json`, cells `K0N|2p5_1|off|2025/2026`, `K5N|2p5_1|off|2025/2026`; stop = a trade that ended on the 2,5 % stop of its lot)

| line · period | window months | trades | stops n | stops Σ % | pp a month (Σ ÷ k) | stops by month (months with 0 / 1 / 2 / 3 / 4+ stops) | worst stop month | net months < 0 |
|---|---|---|---|---|---|---|---|---|
| K0N 2025 | 5 | 247 | 20 (8,1 % of trades) | −29,60 | −5,92 | 0 / 0 / 2 / 0 / 3 | 2025-10: 7 stops, −10,30 % | 3 of 5 (Aug −2,14 · Sep −0,22 · Oct −0,01) |
| K0N 2026 (to 13.11) | 11 | 368 | 22 (6,0 %) | −35,70 | −3,25 | 1 / 3 / 4 / 1 / 2 | 2026-06: 4 stops, −8,04 % | 1 of 11 (Jun −0,12) |
| **K0N pooled** | 16 | 615 | **42 (6,8 %)** | **−65,31** | **−4,08** | 1 / 3 / 6 / 1 / 5 (max 7 in a month) | 2025-10 | 4 of 16; worst net month 2025-08 −2,14 % |
| K5N 2025 | 5 | 220 | 17 (7,7 %) | −24,54 | −4,91 | 0 / 0 / 3 / 0 / 2 | 2025-10: 7, −10,30 % | 1 of 5 (Aug −1,96) |
| K5N 2026 (to 13.11) | 11 | 308 | 15 (4,9 %) | −24,12 | −2,19 | 2 / 5 / 2 / 2 / 0 | 2026-06: 3, −5,49 % | 1 of 11 (Oct −1,26) |
| **K5N pooled** | 16 | 528 | **32 (6,1 %)** | **−48,66** | **−3,04** | 2 / 5 / 5 / 2 / 2 (max 7) | 2025-10 | 2 of 16; worst net month 2025-08 −1,96 % |
| K0N, 27 unseen days | 0,9 | 24 | 4 (16,7 %) | −6,35 | not a rate (27 days) | Nov 14–30: 0 stops · Dec 1–10: 4 | Dec: 4 stops in 10 days | Dec 1–10 net −5,88 % |
| K5N, 27 unseen days | 0,9 | n/a | 3 | −5,13 | not a rate | derived (below) | — | n/a |

Sources of the last two rows: K0N `kb/task/TK-1000/data/newdays.md` (24 trades · stops 4 · −6,35 · small 12 · −1,36 · wins 8 · +2,35 = −5,36 %) and `kb/task/TK-1001/data/month.csv` (Dec 2026: 4 / 6 / 3 trades, −5,88 %). K5N = TK-1002 base line to 10.12 (35 stops · −53,79 %, `kb/task/TK-1002/data/report.txt`) minus the 16-month line (32 · −48,66): 3 stops · −5,13 % (USELESSUSDT 04.12 −1,26, RIVERUSDT 10.12 −2,62, IOTXUSDT 10.12 −1,26); the stored K5N rows of TK-1003 end on 08.12 and hold only the first of the three (count C6) — the 10.12 pair is added by the TK-1002 derivation which is the weak point of the K5N unseen row.

**The loss per stop is two values (count C2, `kb/task/TK-1026/data/trades.csv`, 615 rows, 42 stops; K5N from `kb/task/TK-1003/data/rows.csv`, 545 rows):**

| group | K0N 16 months | K5N 16 months | by year (K0N 2025 · 2026) |
|---|---|---|---|
| half-lot stops (lot 1 alone, −1,16 … −1,42 %) | 34 · Σ −43,61 % (−1,28 each) | 27 · Σ −34,74 % | 17 · −21,91 · 17 · −21,70 |
| two-lot stops (−2,50 … −3,05 %) | 8 · Σ −21,70 % (−2,71 each) = **33 % of the stop money** | 5 · Σ −13,91 % = 29 % | 3 · −7,69 (SUN 09, ZEC 10, SQD 11) · 5 · −14,00 (SIREN 02, NEIRO 04, ARX 06, GUAU 06, AKE 07) |
| unseen 27 days (K0N) | 3 half-lot (BILL, USELESS, IOTX −1,21 … −1,26) | USELESS −1,26 | RIVERUSDT −2,62 two-lot |

The worst single stops: GUAUSDT 20.06.2026 and SIRENUSDT 27.02.2026 at −3,05 % (the stop price is crossed by a print up to 5,9 % beyond it: TK-998 D3).

### 1.2 Month by month (n stops · Σ % · net month %; K0N source `kb/task/TK-999/data/report.json` cells `months`, K5N the same file; unseen rows from `kb/task/TK-1003/data/rows.csv`, count C1)

| month | K0N stops n | stops % | small n | wins n | **net %** | K5N stops n | stops % | net % |
|---|---|---|---|---|---|---|---|---|
| 2025-08 | 5 | −6,42 | 12 | 13 | **−2,14** | 4 | −5,15 | −1,96 |
| 2025-09 | 4 | −6,35 | 18 | 19 | **−0,22** | 2 | −2,56 | +5,16 |
| 2025-10 | 7 | −10,30 | 31 | 38 | **−0,01** | 7 | −10,30 | +0,03 |
| 2025-11 | 2 | −3,95 | 21 | 37 | +10,46 | 2 | −3,95 | +10,38 |
| 2025-12 | 2 | −2,59 | 17 | 21 | +7,16 | 2 | −2,59 | +5,61 |
| 2026-01 | 4 | −5,22 | 11 | 18 | +5,22 | 3 | −3,92 | +6,37 |
| 2026-02 | 1 | −3,05 | 13 | 24 | +4,28 | 1 | −3,05 | +3,36 |
| 2026-03 | 2 | −2,51 | 15 | 13 | +1,36 | 1 | −1,28 | +3,00 |
| 2026-04 | 3 | −5,32 | 13 | 22 | +3,58 | 2 | −2,58 | +4,09 |
| 2026-05 | 2 | −2,57 | 17 | 27 | +8,48 | 2 | −2,57 | +8,31 |
| 2026-06 | 4 | −8,04 | 18 | 22 | **−0,12** | 3 | −5,49 | +1,15 |
| 2026-07 | 2 | −3,91 | 11 | 18 | +1,87 | 1 | −2,62 | +3,29 |
| 2026-08 | 2 | −2,46 | 15 | 19 | +1,90 | 1 | −1,30 | +3,81 |
| 2026-09 | 1 | −1,31 | 10 | 20 | +5,30 | 0 | 0,00 | +6,95 |
| 2026-10 | 1 | −1,30 | 13 | 17 | +0,04 | 1 | −1,30 | **−1,26** |
| 2026-11 (13 d) | 0 | 0,00 | 4 | 6 | +3,30 | 0 | 0,00 | +3,30 |
| Σ 16 months | **42** | **−65,31** | 239 | 334 | **+50,47** | **32** | **−48,66** | **+61,60** |
| unseen Nov 14–30 | 0 | 0,00 | 6 | 5 | +0,52 | n/a | — | n/a |
| unseen Dec 1–10 | **4** | **−6,35** | 6 | 3 | **−5,88** | 3 (derived) | −5,13 | n/a |

### 1.3 What the stops do to the month (counts C3 on the table above)

- **Stop-heavy months decide the sign.** K0N months with 4 or more stops: 5 (2025-08, 09, 10, 2026-01, 06); net −2,14 · −0,22 · −0,01 · +5,22 · −0,12 → 4 of 5 negative (three of them within 0,25 % of zero). Months with 3 or fewer stops: 11, none negative (smallest +0,04). With the December stretch added (4 stops in 10 days, −5,88 %): 5 of 6 stop-heavy periods negative. K5N: months with 4 or more stops: 2 (2025-08 −1,96 · 2025-10 +0,03); its one other negative month (2026-10, −1,26 %) has one stop and is a small-minus month (13 small minuses −2,22 against 13 wins +2,27).
- **Without the stop line every month is positive:** net − stops % per month gives a minimum of +1,34 % (K0N, 2026-10) and +0,04 % (K5N, 2026-10). The four negative K0N months are exactly the stop months — a description, not a reachable number.
- **Stop rate by quarter (stops ÷ trades; K0N):** 2025 Aug–Sep 9 of 71 = 12,7 % · Q4-25 11 of 176 = 6,2 % · Q1-26 7 of 101 = 6,9 % · Q2-26 9 of 128 = 7,0 % · Q3-26 5 of 98 = 5,1 % · Oct–13 Nov 1 of 41 = 2,4 % · unseen 4 of 24 = 16,7 %. K5N: 9,7 · 7,0 · 6,1 · 6,4 · 2,5 · 2,7 %. Luck-sized: TK-1001 shuffled the 639 results over the same month trade counts and got a month spread of 4,15 pp against our 4,05; Aug–Oct 2025 had 16 stops where about 11 are expected at the pooled 7,2 % (−23,07 %), Nov–Dec 2025 had 4 where about 7 are expected (win rate 58 against 48 %); why the stops fell there is not explained by any of 15 things the critic counted (`kb/task/TK-1001.md` points 4–5, critic record §4).
- **Clusters in time (count C1):** 46 stops (to 10.12) sit on 45 coins; at most 3 stops in any 7 days and 8 in any 30 days (count C1, 639 first-come rows to 10.12). A coin does not repeat its stop (TK-1003: shuffle expects 3,3 coins with two stops, observed 1).
- **Size does not move this vessel:** n of stops is the same at every deposit (engine timeline) and the stop loss moves −2,6 → −2,66 % of the position at 10 000 $ (2025), −2,90 → −3,05 % (2026); more than 1,25 × only from 100 000 $ (TK-984). The depth cost of the deposit lands in the return exits, not here.

### 1.4 What the 27 unseen days (14.11 – 10.12.2026) did

K0N: 24 trades, 4 stops −6,35 %, 12 small minuses −1,36 %, 8 wins +2,35 % = −5,36 % (base line); all four stops are in December: BILLUSDT 03.12 (−1,21 %, 1,1 min), USELESSUSDT 04.12 (−1,26 %, 22,1 min), RIVERUSDT 10.12 (−2,62 %, two lots, 9,2 min), IOTXUSDT 10.12 (−1,26 %, 3,2 min); BTC rose during all four (+0,27 … +0,73 %). The stop rate of that stretch is 16,7 % against 6,8 % in the 16 months: P(4 or more of 24 | 6,8 %) = 0,077 (binomial, count C7); TK-1001 puts it as «4 of 1000 shuffles» when the stretch is named in advance and 26 of 100 as «the worst month anywhere». All four lines are negative in it: base −5,36 %, 2,5 % + stuck exit and one re-entry −6,93 %, 10 % stop + stuck exit −12,57 % (one trade: RIVERUSDT −10,15 %, the exit did not fire), 10 % + far take + exit −14,22 % (`kb/task/TK-1000/data/newdays.md`). Not a rate, a stretch; the days are used up and no second rule may be read on them.

### 1.5 What a stop trade looks like (counts C2 and C4; tick store via `kb/task/TK-1026/data/trades.csv`, 615 base trades, 42 stops; the 1-s read of TK-995 beside it)

- **Age:** stops live a median 841 s (14 min), quartiles 362 / 1 663 s, shortest 7 s, longest 7 984 s; under 60 s: 3 of 42, under 300 s: 7 (Σ −10,25 %), 600 s or more: 29, 1 800 s or more: 9. By year the shape is the same (2025: 4 of 20 under 5 min, 15 of 20 at 10 min or more; 2026: 3 of 22 and 14 of 22). The other classes are short: wins median 35 s, small minuses 30 s (TK-1045 `data/ceiling.md`); stops are 7 % of the trades and 28 % of the open seconds (TK-995). An in-the-moment rule therefore has minutes to act on 38 of 42 stops.
- **MAE / MFE, own life (price move in % of the lot-0 fill; MAE = max rise, MFE = max fall):** MAE is the stop itself; MFE: 32 of 42 stops never go 10 bps our way, 21 never 5 bps, the largest is 22 bps, none reaches 30 bps (tick store). The 1-s read (TK-995) says 38 of 42 never reach 10 bps and 0 of 42 reach 30 bps — same shape, the 10-bps count differs because ticks see what 1-s bars hide. The other classes go the opposite way (count C2, same file): own-life MFE ≥ 10 bps in 334 of 334 wins and 231 of 239 small minuses, against 10 of 42 stops; ≥ 30 bps in 328 of 334 wins, 115 of 239 small minuses and 0 of 42 stops.
- **The approach already stalls:** adverse move at age 30 s: median 51 bps (quartiles 25 / 81), 60 s: 70 bps (42 / 100), 300 s: 106 bps (66 / 148) (TK-995 script 2, 1-s last); the worst adverse move in life of the winning trades is median 15 bps (p90 108).
- **After the stop (raw 24 h, no stop, no take):** 22 of 42 base stops reach a rise of 10 % or more, 10 reach 20 % or more; yet 21 of 42 are in profit for the short at the 24 h mark, and a stop at 6 % would have saved 28 of 42 (17 end at or above zero), at 10 % 33 of 42 (19 at or above zero) while the 14 / 9 that cross it pay −3,27 / −5,58 % each (TK-1026 §C2, §E). The 9 trades that hit the 10 % stop (XNY, HOLO, TURBO, SQD, CYS, H, SPACE, VELVET, TUT): the price went on +11 … +90 % within 72 h in 9 of 9, a peak loss of −5,6 … −45,0 % of the deposit without any stop; at leverage 3 (liquidation +30,8 %) two of the nine are liquidated (TK-998).
- **The market:** BTC rose during 29 of 46 stop trades (63 %) against 113 of 251 small minuses (45 %) and 156 of 342 wins (46 %) (count C4, `kb/task/TK-1001/data/trade_btc.csv`, 639 rows; P = 0,012 one-sided). By period: 2025 15 of 20 stops (75 %), 2026 to 13.11 10 of 22 (45 % — no excess), unseen 4 of 4. Found on these data, 3 periods and 3 classes looked at: a lead for the BTC rows (C2 below), not a rule.

### 1.6 What the stop line has cost the other vessels when it was cancelled (cells of TK-999 / TK-1024, `report.json`, both lines, 16 months, three lines in %; count C3b)

| cell (K0N) | stops n · Σ | small n · Σ | wins n · Σ | net % (pp a month) |
|---|---|---|---|---|
| base 2,5 % stop | 42 · −65,31 | 239 · −29,51 | 334 · +145,29 | +50,47 (+3,15) |
| 10 % stop alone | 9 · −50,20 | 248 · −31,20 | 346 · +148,75 | +67,35 (+4,21) |
| 10 % stop + far take | 9 · −50,20 | 330 · −42,78 | 264 · +170,98 | +77,99 (+4,87) |
| 2,5 % + stuck exit 60 s, busy coin, no re-entry | 8 · −10,25 | 327 · −66,84 | 284 · +124,29 | +47,20 (+2,95) |
| 2,5 % + stuck exit + one re-entry | 15 · −23,52 | 364 · −70,75 | 332 · +144,80 | +50,52 (+3,16) |
| 10 % stop + stuck exit, no re-entry | 0 | 331 · −69,83 | 287 · +125,72 | +55,89 (+3,49) |
| 10 % + far take + stuck exit | 0 | 401 · −79,63 | 217 · +146,82 | +67,19 (+4,20) |
| K5N base | 32 · −48,66 | 198 · −24,35 | 298 · +134,61 | +61,60 (+3,85) |
| K5N 10 % alone | 6 · −34,98 | 207 · −25,82 | 308 · +136,94 | +76,13 (+4,76) |
| K5N 10 % + stuck exit | 0 | 276 · −54,52 | 255 · +114,87 | +60,35 (+3,77) |

Reading: the stuck exit takes the stop line to zero and gives it back in two places — K0N 2,5 % + exit: of the 38,6 % saved on 34 stops (after their own exit losses) 35,4 % goes to wins cut and 6,2 % to small minuses (TK-999 finding §1: 128 fires, −3,0 %); with the 10 % stop plus exit, of each 1 % of the 2,5 % base's stop money cancelled (65,31 %) 0,62 returns as small minuses (−40,32) and 0,30 as wins (−19,57), net +5,42 % = +0,34 pp a month. The wide stop alone does the opposite: the saved trades end as wins and small minuses at or near zero (wins 334 → 346, small minuses 239 → 248) and +16,88 % is the net — the tail is the 9 hard stops at −5,58 each.

## 2. Measured so far on this vessel

Columns: the lever and what it did to the vessel · its number by period (Δ pp a month against the base; K0N 2025 · 2026 · K5N 2025 · 2026 unless said; stored rows, seen data) · what it took from the other vessels · the part that works · label. Words are labels at the date, never a closure (`В-282`).

| # | lever (task, source) | number by period | took from the other vessels | part that works | label |
|---|---|---|---|---|---|
| M1 | **Wide stop alone** 4 % / 6 % / 10 % instead of 2,5 % (TK-998 grid, TK-1024; ledger VESSELS §5) | 4 %: +0,68 · +0,81 · +0,37 · +0,28; 10 %: +0,97 · +1,09 · +0,77 · +0,97; 6 % (found after the look, best of 12 S steps): +2,11 · +1,11 · +1,51 · +0,61 (16 months K0N +1,42 [+0,23; +2,53], K5N +0,89 [−0,14; +1,83]; 10 %: +1,06 [−0,60; +2,66] / +0,91) | the tail: 9 hard stops at 10 % (K0N, −50,20 %), 6 trades ≤ −5 % in 16 months, worst −10,25 %; drawdown (K0N 2025 · 2026 / K5N 2025 · 2026) 8,0 · 4,6 / 5,5 · 3,7 → 10,3 · 5,3 / 10,3 · 5,2 at S 10; 2 of the 9 liquidated at leverage 3; 27 unseen days: block S 4–8 × M 2–4 −1,70 … −4,23 against the base (n 24) | saves 28 of 42 (S 6, 17 end ≥ 0) / 33 of 42 (S 10); plateau, not a spike; null > p95 in 4 of 4 (power: a stop touches only 16–30 setups) | «true plus possible on seen data, tail under-sampled; candidate not earned» (TK-1024 critic) |
| M2 | **Far take + 10 % stop** (VESSELS §5 ledger; stop and wins together) | +2,30 · +1,46 · +1,36 · +1,49 (recomputed here from `kb/task/TK-999/data/report.json` cell `10_2|off`, one reader; **corrected by plan.md §1 D2:** 2025 equals the VESSELS §5 ledger +2,30 · +1,36, but 2026 reads +1,46 · +1,49 against the ledger's +1,34 · +1,39, so «identical» held for 2025 only; the 2026 gap is a window / universe difference of the same stored cell, not recounted); far take alone (`2p5_2|off`) +1,38 · +0,28 · +0,65 · +0,50 | both prices (wins taken later, tail) | the stop and the far take pay, the rule on top does not (TK-999 B) | ledger plus, seen data |
| M3 | **Tighter stop** 1,0 / 1,5 / 2,0 / 3,0 % (TK-985 part3 surface via the framing audit §4.2; TK-857 on the older base) | K0N 2025 · 2026 month %: 1,0 % +1,02 · +2,26; 1,5 % +2,29 · +2,86; 2,0 % +1,63 · +3,34; 2,5 % (base) +3,05 · +3,25; 3,0 % +2,61 · +3,08; 4,0 % +3,73 · +4,05; 10 % +4,02 · +4,34 | stops that went 3–4 % against and came back are cut; 3 % = lot-1 pre-touch stop `ax 3`: −116 $ on the older base | tighter loses in 2025 in every cell and mixes in 2026 (2,0 % +0,09) | «не работает» at these definitions (stop = a «how much to lose» knob, TK-857); 2,5 % adopted for safety not money (`В-255`, H-209 «работает») |
| M4 | **Capitulation by local cancellation of the scenario** (TK-991, TK-994 audit §4) | the owner's three pictures fire on 0 / 0 / 5 of 42 big stops; 44 stalled-approach cells −0,86 … −4,38 (both years, both lines; best E + 80 bps held 30 s, one re-entry −0,86: stops +27,53, small −17,16, wins −23,71); K1 / K2 return line −0,47 … −0,87 | wins pay −1,5 … −7,1; a cut win costs the round trip and half chatter a second time (84 of 160 at +10 bps) | the stop line IS cuttable: +1,8 … +3,4 pp a month (38–42 of 42 cut; a stop costs 0,2–0,6 % instead of 1,55 %); break-even of the trigger 24 of 100 firings on stops at a tight guard, 52 at a wide one; the stops never touched the level (closest +0,5 bps, median +14,7 above), so pictures 1–2 are a market fact | true minus for price / time / tape triggers; untried: book condition, persistence over seconds |
| M5 | **The book in the seconds after our fill** (TK-996, `docs/findings/stops-book-cancel-2026-12-11.md`) | gate N ≥ 24 at recall ≥ ½ in both years: Def A fails (N 19,2 · 20,0, recall 0,50 · 0,56), Def B fails (31,8 · 0,35; 10,3 · 0,22); money Def A −0,41 (2025 −0,85 · 2026 −0,20), Def B −0,23 (+0,68 · −0,67); price alone on the same 241 trades −1,90 | wins and small minuses cut as in M4 | Def A beats the always-fires base 15,8 with N 19,6 [13,1; 28,4] (twin p 0,111); **nearest to working: «stuck 60 s + busy coin» removes 34 of 42 stops for −0,22 / −0,07 / +0,02 pp a month** (no / one / two re-entries), worst month −2,14 → −0,72 % | «не работает» for the two pre-registered cells; the stuck cell is a direction |
| M6 | **Stuck-short exit at 60 s on a busy coin, with the 10 % stop (the «insurance not needed» line)** (TK-999, TK-1002) | against the 2,5 % base: 0 hard stops in 16 months; +0,34 [−0,63; +1,35] / −0,08 [−0,98; +0,85] pp a month (K0N / K5N; 2025 +1,25 / +0,86, 2026 −0,08 / −0,51); against the same 10 % stop −0,7 / −1,0; with far take +2,43 · +0,42 · +1,33 · +0,16; the chatter clause adds no money (24 of 24 cells negative before RIVERUSDT); the exit at 300 s on 10 % + far take beats the base in 4 of 4 (+1,67 · +0,66 · +1,50 · +0,42) and catches 8 of 9 tail trades but costs 0,6 … 1,1 pp against the same stop without the exit (0 of 18 cells beat it in 4 of 4) | win rate 54 → 46 %; small minuses 239 → 331; wins 334 → 287; unseen days −12,57 % | the **shape**: drawdown 8,0 → 4,2 % and 5,5 → 2,5 %; days to a new high 49 → 34 and 41 → 35; minus months 4 → 1; Sharpe by day 2,75 → 3,89; the premium of the insurance 0,65 pp a month against one −10 % trade in 17 months (payout 0,58) | «a true plus as the shape, zero in money»; insurance not decidable on 1 tail trade |
| M7 | **Stalled-trade exit under the base stop** (TK-998 grid, 300 s / 600 s / +50 bps) | 2,5 % + 300 s −0,90 · −0,09 · −0,10 · −0,46; 4 % + 300 s −0,62 · +0,27 · −0,38 · −0,18; 10 % + 300 s +0,47 · +0,28 · +0,72 · −0,17 | wins and small minuses cost more than the tail removed | the state (stalled) beats its price-alone twin in 4 of 4 for 300 s; twins lose 1,0 … 2,5 pp more than their states | «не работает» as an add-on; the exit time stays a direction |
| M8 | **BTC bounce while our alt short is open → cover** (TK-1045, H-418) | B1 −1,68 pp a month pooled (stops 42 → 20: +3,90 / +1,28 pp on the stop line, 2025 / 2026), B2 −1,31; own-price twins T1 −0,69, T2 −0,62 «unclear (sees ≥ 1,24 / 1,32)» | market exits 46 of 52 / 53 of 63 negative; long wins cut −2,02 / −1,58; 35 / 30 more small minuses at −0,26 / −0,21 % against −0,13 / −0,12 | removes 22 of 42 stops at X 10 bps; below the random-timing null p5 in 2026 | no money at this definition; H-407's own cascade object fires on 10 trades in 16 months: blind |
| M9 | **Liquidations as a lever of the stop** (L-796, L-900, L-909, TK-934 / TK-985) | L-796: 0 of 14 cells (K5N «any» exit −27 / −192 $, 2025 H2 / 2026); L-900: touches 11 of 616 trades and 4 of 42 stops, ceiling ≤ 0,3 pp; L-909 exit at cluster end always-fires −0,71 (K0N) / −0,42 (K5N), never-errs +0,83 / +0,73 (36 of 75 trades) | costs wins and small minuses (K5N −213 / −156 $); price alone picks stops as well (25–40 vs 26–37 of 100) | the print flags stops in time (median 374 / 653 s before the stop, exit at 0,47 of the way) and halves flagged stops | no money at three definitions; direction open |
| M10 | **Skip rules that cut stops** (TK-1003 critic; H-372, H-373, H-371; five pools) | five pools lose in 2026 on both lines (e.g. A1 +0,97 · −0,32, R1 −1,03 · −0,42); H-373 (fell > 3,3 % in the hour) +0,42 · +0,34, stops 46 → 27; H-372 (another level below) +1,41 · −0,13, stops 46 → 23; H-371 as skip −1,03 · −0,50 | wins +38,17 % cut (H-373), +44,04 % (H-372); days to a new high 48 → 36 / 70 | stop enrichment is real: half of the stops sit on 36 % of the trades (H-372) | three leads found on these data, best of 78 kinds, scan luck 16–97 of 100: «не ясно» |
| M11 | **Entry zone 0,25 % (H-214, inside «+e»)** (TK-851, L-843) | 17 of 54 stops cut for 7,8 % of trades, plateau 0,22 – 0,28, both years (older base, Jan–Nov 2026) | the $ rests on November 2025 (+312 $) | the stop cut | «кандидат», $ «не ясно»; forward shadow (TK-962) paused |
| M12 | **Hot-coin skip `fu` = the step K0N → K5N** (H-212; derived here from `report.json`) | K5N − K0N: 2025 stops 20 → 17, net +3,97 % (+0,79 pp a month); 2026 stops 22 → 15, net +7,17 % (+0,65); 87 fewer trades carry 10 stops (11,5 % against 6,8 %) and −11,13 % net | 36 wins and 41 small minuses of the 87 | in both years positive on the «+e» lines | bank «не ясно» (older base: false plus, 2026 only); owner decision pending |
| M13 | **Pause / account rule after the 2nd stop in a month** (TK-998 D2) | −0,86 · −1,30 · −1,44 · −0,97 on the 2,5 % base; at 10 % + far take 0 · −0,35 · 0 · 0 (free by construction: the 10 % stop fires 4–5 × less often) | wins after the pause | none | «не работает»; re-counted here (B3) |
| M14 | **Lot-1 pre-touch stop, structure stop, volatility stop, 30 protections, breakeven moves** (TK-854, TK-858, TK-676, TK-789, TK-873; older base) | TK-854: six cells «not seen», four of six lose (−163 … −224 $ on A+B, lev 3); H-223 / H-224 / H-225 / H-228 «не работает» | — | none | old base, old data; H-226 asks one engine batch on the current base |
| M15 | **Coin memory** (TK-945 / TK-917 / TK-1003 R1–R3; H-307, H-306) | stop-list / cooldown: 0 of 19 rules; next trade after a stop is a stop 0 of 64 and 1 of 37; R1 / R2 ceilings +0,00, R3 +0,16 (K5N +0,08) | wins on the coin | after a stop the coin has 0 stops in 34 next trades (+0,31 % a trade, 3 wins carry it): H-306 size × 1,5, 18 of 18 cells positive, ≈ +0,1 pp (size vessel) | stop-list true minus; H-306 «кандидат, мало сделок» |
| M16 | **Time exit** (VESSELS §5, framing audit) | −0,68 … −3,9 (timers −1,77 … −3,86, E10 −0,68) | wins cut | none | counted, no money |
| M17 | **Event rules built for stops** (TK-994 §4.3, TK-985 arm 3 counted afterwards) | absorption E1 fires on 37 of 42 stops, 19,0 of 100 firings (lift × 2,8 on base 6,8): stops +34,78 %, small −12,46, wins −42,58 = −1,31 pp; dried-up selling E2 33 of 42, 18,6 of 100, −0,94; timer 530 s E10 25 of 42, 35,7 of 100, −0,68; hold through the spike E3 +0,13 (−0,21 · +0,29) | wins −42,58 % | recall 0,88 of stops at a tape-only definition | no money at these definitions |

## 3. Hypotheses — 20 rows in the VESSELS §2 format

Arms: **A** cancel the cost (the stop never costs 1,55 %, or costs a part) · **B** lower it bluntly (fewer stops or a smaller loss, by skip, size, calendar) · **C** a rule that acts in the moment («если X видно в ленте F, делай Y»). id = bank row (`H-NNN`), source card (`SRC-00N`) or NEW (no bank row found: `chron.py hyp list stuck / stalled / busy coin / capitul` return nothing — to be registered by part 4). Money in pp a month on K0N + e unless said (K5N beside when counted). Data lines say what SEES the object, since when it is stored, and whether the bot gets it live; **live receipt was not read in the bot code for this plan** (Core 9: the bot is not described from memory): where it says «live: not claimed» it is to be confirmed in the brief. Known facts for live: the tick tape is public D-1 files from `data.binance.vision` (7,6 – 31,7 h after the event; our store 28.06.2025 – 10.12.2026, 83,0 GB), vendor book and liquidation files arrive 8 – 108 min late and are lost in stress hours, `collect-binance` is inactive and no recorder of liquidations runs (TK-986 §0.3, TK-995).

### Arm A — cancel the cost

**A1 · H-374 («не ясно») + H-209 (reopened) · the wide insurance stop alone, S 4 – 10 % instead of 2,5 %**
- *vessel:* stops (n 42 → 14 at S 6, 9 at S 10; L changes shape: more small minuses / wins, a fatter tail).
- *reason:* half of our stop trades are a squeeze that gives back: 21 of 42 base stops are in profit for the short at the 24 h mark, the stop at 6 % saves 28 of them (17 end ≥ 0); money comes from not paying for a reverting squeeze. The owner's «пересидка банальная». Who pays — shorts stopped on the wick — the feed does not show (a reason, not a check; «догадка»).
- *move and price:* S 6 alone +1,42 [+0,23; +2,53] (K0N, per period +2,11 · +1,11 · +1,51 · +0,61), S 10 alone +1,06 [−0,60; +2,66]; paid by: crossed trades −3,27 % each (14 of 42 at S 6) or −5,58 % (9 of 42 at S 10), drawdown 8,0 → 10,3 % (K0N 2025), 2 of 9 tail trades liquidated at leverage 3; unseen days: −1,70 … −4,23 against the base (n 24) with RIVERUSDT −10,15 %. Small minuses 239 → 248, wins 334 → 346 (the saved trades end as wins). «модель»: break-even = +16,88 % (16 months) ÷ (−10,15 − (−2,62) = 7,53 % extra loss of one RIVER-type tail) = 2,2 such tails in 16 months; 9 hard stops are already priced in the 16 months.
- *ceiling:* counted: saved − crossed on the 42 base stop setups = +24,1 pp (S 6) / +19,3 pp (S 10) over 16 months = **+1,51 / +1,21 pp a month** (`kb/task/TK-1026/data/report.md` §E); never-errs bound = the whole stop line +4,08 pp.
- *opposite direction:* tighter stop: counted, 1,5 % +2,29 · +2,86 against 3,05 · 3,25 (−0,76 · −0,39), 1,0 % lower still (M3).
- *data:* ticks and engine fills (tape since 28.06.2025, 83,0 GB); the stop is a number in the order; live: the order exists on the exchange (a number to change), the bot's feed not read.
- *twin by price alone:* none by construction (the lever IS a price distance); null column near 0 for a lever that touches 16–30 setups (TK-1024) — the read is the saved / crossed table plus the tail table.
- *fastest count:* **already counted** on 96 stored cells (a batch of 96 cells × 16 windows took 4,5 min on srv, `kb/task/TK-1024/data/run.log`). What is open is forward days only: public D-1 files after 10.12 give unseen days at about 39 trades a month (230 – 410 trades = 6 – 11 months, TK-1003 estimate); freeze S, M and the metric in the Chronicle first.
- *rank:* **1** (the largest counted money of the vessel; zero compute; decided only by forward days).

**A2 · NEW (TK-998 / TK-999 / TK-1002) · tail cap: 10 % stop + exit of the stuck short at 60 s on a busy coin, no re-entry**
- *vessel:* stops (n → 0 hard stops), small minuses (+92), wins (−47).
- *reason:* the wide stop pays for the squeeze that reverts (A1); the squeeze that never reverts is a stuck short — 38 of 42 stops never go 10 bps our way and none 30 bps — so cut it early at a small loss; the exit is the cap of the tail, not a source of money («догадка» for the mechanism, the counts are «измерено»).
- *move and price:* +0,34 [−0,63; +1,35] / −0,08 [−0,98; +0,85] pp a month (K0N / K5N) against the 2,5 % base; drawdown 8,0 → 4,2 % and 5,5 → 2,5 %; days to a new high 49 → 34, 41 → 35; minus months 4 → 1; price: win rate 54 → 46 %, wins 334 → 287, small minuses 239 → 331, −0,7 / −1,0 pp against the same 10 % stop. With far take +2,43 · +0,42 · +1,33 · +0,16. Unseen 27 days −12,57 % against −5,36 % (RIVERUSDT did not fire the rule: at second 16 one second closed 11,8 bps under the entry, best print 18,3 bps, so «never 10 bps our way» did not hold at 60 s; blind by design, not a data hole, TK-1000).
- *ceiling:* counted: the tail it removes = 9 hard stops · −50,20 % (K0N) = 3,14 pp a month of the 10 % stop line (K5N 6 · −34,98 = 2,19 pp); the exit caught 8 of the 9 (TK-998).
- *opposite direction:* hold the stuck short (= A1, the 10 % stop alone), counted.
- *data:* own last price at 1 s and the busy flag (buy-side tape count, picked among 6 flags × 15 cells by the TK-996 critic: found on these data); since 28.06.2025; live: the coin's own price stream (not claimed).
- *twin:* price alone with the age: +30 bps against 17,5 of 100 firings on stops, +50 bps 23,1, +100 bps 37,2, all 42 stops caught (TK-995); the busy + stuck cell N 26,8 (the bar of that cell is 27 – 28, TK-996 critic).
- *fastest count:* counted (48 cells × 16 windows = 3 min 4 s on srv, TK-999 `run.log`; engine key `sb` exists, built and off). The decisive input is forward: «one missed trade = −5 … −10 % = 0,3 – 0,6 pp a month».
- *rank:* 7.

**A3 · NEW (TK-999, TK-996, TK-1002) · the stuck exit at the 2,5 % stop and its development: age, exit line, busy flag**
- *vessel:* stops → small minuses (the stop line moves into the small minuses one to one).
- *reason:* the stuck short is the stop in the making; cutting it at 60 s turns −1,3 / −2,7 % into about −0,4 %.
- *move and price:* K0N: stops 42 → 8, net −0,20 pp a month (50,47 → 47,20 %); no re-entry, per period (K0N 2025 · 2026, K5N 2025 · 2026) +0,09 · −0,34 · +0,06 · −0,62 (TK-1024 line 43, recomputed here); one re-entry −0,07 · +0,04 · −0,18 · −0,13 (K0N pooled +0,00 [−0,66; +0,72]); the TK-996 critic's own count of the same idea −0,22 / −0,07 / +0,02 and the engine cells here −0,20 / +0,00 / −0,02 (no / one / two re-entries), worst month −2,14 → −0,72 %; price per 1 % of stop money saved: 0,92 % of cut wins and 0,16 % of small minuses (128 fires, TK-999 §1). The part that works: the stop line goes to ~0 at ≈ 0 money. The TK-1002 critic's lead (post hoc): exit line 5 – 10 bps beyond the entry +1,7 … +3,4 % in 16 months (≤ 0,2 pp a month).
- *ceiling:* counted: ≤ +0,2 pp a month for the exit line (lead, small lever for the ledger); never-errs of the cell = +38,6 % = 2,41 pp a month if no win were cut — the price is the whole of it.
- *opposite:* not exiting = base.
- *data / twin:* as A2.
- *fastest count:* an engine batch of ≈ 3 – 5 min after a key change (age 30 / 120 s, flag definitions); the exit-line lead is a reader change on stored rows.
- *rank:* 11.

**A4 · NEW (TK-994 §4.4, TK-996) + H-361 («не ясно») · the order book at the stalled approach: untried definitions**
- *vessel:* stops (cut), small minuses / wins (wrong fires).
- *reason:* buyers at the level absorb the selling: the bid under the level refills while taker sells hit it, the approach stalls, shorts that sold the approach cover = our stop; payer: those shorts, a fact only in the book feed.
- *move and price:* pre-registered Def A −0,41, Def B −0,23, price alone −1,90 (M5); H-361: the wall at L after 3 min separates the rest of the trade (AUC 0,61 – 0,66 against 0,60 for price, best of 564 × 3, search 43 against null p95 40, p 0,045). Part that works: Def A recall 0,50 / 0,56 at N ≈ 20 against the always-fires base 15,8.
- *ceiling:* counted: never-errs of the stalled-approach exit +1,8 … +3,4 pp (all 42 cut at the zone edge; wins pay −1,5 … −7,1); the book-conditioned N is **not counted for any new definition: needs the vendor book for the 241 valid trades (43 coin-days, 15 – 19 GB; the TK-996 extraction was deleted), ≈ 1 – 2 h on srv**.
- *opposite:* hold where the book shows no absorption (counted in no cell).
- *data:* vendor L2 from 28.06.2025 (window 100 → 50 → 25 ms), no stored book, lost in stress hours; live: none (no recorder).
- *twin:* price alone 17,5 (+30 bps) … 37,2 (+100 bps) of 100 with all 42 stops caught.
- *fastest count:* re-extract 43 coin-days, then 4 – 6 new definitions fixed in advance (other band widths, imbalance, persistence over seconds, the stricter flow clause) read at N ≥ 24 and recall ≥ ½ in both years.
- *rank:* 14.

**A5 · H-385, H-386 + NEW (TK-994 §4.3 event rules) · tape absorption / sell tape dies / one big actor against us as the exit trigger**
- *vessel:* stops (cut), wins (cut), small minuses.
- *reason:* sell prints keep coming while price stops extending (absorption), or the sell tape switches off: the short's engine is spent (SRC-002 «ПУ(Импульс)», «НОЖ», «Переставляш | Покупаш»).
- *move and price:* counted M17: E1 fires on 37 of 42 stops at 19,0 of 100 firings, −1,31 pp; E2 33 of 42, −0,94; E10 timer 25 of 42, −0,68; E3 +0,13 (2025 −0,21 · 2026 +0,29). Part that works: recall 0,88 of stops on a tape-only trigger.
- *ceiling:* counted: never-errs of E1 = +34,78 % ≈ +2,2 pp a month; the wins pay −42,58 %.
- *opposite:* hold longer while the tape is alive — **not counted: the reversed action on the 615 trades; stored ticks on srv, ≈ 20 – 30 min with the reader of `tools/p42/tk994/event_touch.py`** («догадка» for the cost).
- *data:* side-tagged tick tape since 28.06.2025; the «size pushed ahead of price» part needs the book (not stored); live: tape (not claimed).
- *twin:* price alone at the same adverse move.
- *fastest count:* a reader on stored ticks with stricter definitions in the coin's own units (the fitness doc: «a stricter threshold in the coin's own units is untested»).
- *rank:* 15.

**A6 · H-227 («не ясно») + H-378 + count made here · lot 2 is the carrier of the two-lot stops**
- *vessel:* stops (L of 8 stops); wins (lot 2's own money).
- *reason:* a stop that carries both lots loses −2,50 … −3,05 %, twice the −1,28 % of a lot-1 stop; 8 of 42 stops (19 %) hold 33 % of the stop money (21,70 of 65,31 %; K5N 5 of 32 = 29 %) — a rule on when lot 2 may be added, or a common thinner stop after lot 2 fills (engine key `l2s` moves both lots to a thinner stop), acts on a third of the stop money with 8 setups in 16 months.
- *move and price:* «модель»: if lot 2 lost nothing on those 8 trades the vessel gains ≈ ½ of 21,70 % = +10,85 % = **+0,68 pp a month (K0N), +0,43 (K5N)** (assumption: two-lot loss = 2 × half-lot loss, observed ratio 2,1); price: lot 2's money on wins and small minuses — not counted. Past: lot-2-only stop 2 % passes on 2026 (+24,4 / +12,7 $) and flips in 2025 (H-227 «не ясно»); lot-2 share 30 / 40 % is a false plus (flips in 2025).
- *ceiling:* counted here (assumption stated): +0,68 / +0,43; **per-lot money of the 8 and of the other 573 trades: not counted, stored engine rows with a per-lot field on srv, ≈ 10 min if the rows carry it, else one engine batch ≈ 3 – 5 min** («догадка»: rows not checked).
- *opposite:* lot 2 larger (size vessel).
- *data:* engine rows; live: the bot places both lots (not claimed).
- *twin:* a random 8 of 42 — not needed for a ceiling count.
- *rank:* **3** (a counted third of the stop money in 8 trades; cheap decisive count).

**A7 · NEW (count made here) · the stop exit by a resting limit instead of a market order**
- *vessel:* stops (L by the fee and the slip).
- *reason:* a market stop pays taker 3,5 bps (+ 1 bp slip) per leg; a maker exit pays 1,4.
- *move and price:* «модель»: 2,1 bps × lot share × 42 stops ≈ 0,53 % in 16 months ≈ **0,03 pp a month**; an unfilled limit in a squeeze makes the stop larger (VESSELS §2); the stop fill median is 0,02 % beyond the stop price, worst 3,45 % (GUAUSDT).
- *ceiling:* counted by the formula: 0,03 — below 0,2 pp: a small lever for the ledger, no task of its own. A «no» as plain as a «yes»: fees are not where this vessel's money is.
- *opposite:* stop-limit that leaves price — the same object.
- *data / twin / fastest:* engine fills; no count needed.
- *rank:* 20.

### Arm B — lower it bluntly

**B1 · H-372 (new) + H-412 · skip when another level stands below the one we break; split by protected / unprotected low**
- *vessel:* stops (n 46 → 23), wins (−117 · +44,04 %).
- *reason:* with another level below, a break has a place to stall at the next level and the squeeze returns — 36 % of trades hold half of the stops (10 of 100 stop against 5,6); SRC-007 reads the same low as the target price goes to when it is unprotected (equal lows, a swing that swept nothing): split the cell by that.
- *move and price:* +1,41 · −0,13 pp a month (2025 · 2026; second line +1,14 · −0,66); worst month −5,88 → −2,65 %, drawdown 7,98 → 4,30 %, days to a new high 48 → 70; money only in 2025 (random cut as good in 1 of 100), 2026 per trade −0,091 [−0,212; +0,027]; best of 78 kinds, scan luck 29 – 70 of 100.
- *ceiling:* counted: 230 skipped trades hold 23 of 46 stops; the stop money of those 23 is **not counted: needs the engine field `nxt` from `short-setup.csv` on srv (not in rows.csv), ≈ 5 min**; net counted +1,41 · −0,13.
- *opposite:* size × 1,5 when no level stands below (size vessel).
- *data:* the engine field `nxt` at the signal minute (stored); swing protection from 1-h bars of the minute store (since 28.06.2025); live: the engine knows its levels at the signal (not claimed).
- *twin:* a random cut of the same size: as good in 1 of 100 in 2025, in 24 of 100 in 2026 (money is a 2025 matter).
- *fastest count:* one feature pass (TK-1003 `feat.py`: 1 202 rows in 23 s) plus ≈ 1 h to write the swing definition; then forward trades (230 – 410, 6 – 11 months) with the cut fixed in the Chronicle.
- *rank:* 8.

**B2 · H-373 (new) · skip after the coin fell more than 3,3 % in the hour before the entry**
- *vessel:* stops (46 → 27), small minuses, wins.
- *reason:* the coin has taken its move before we sell: «опоздали» — a late break fails («догадка»); its stop share in 2025 is below the base (6,0 against 8,1 %), so it is not a pure stop rule.
- *move and price:* +0,42 · +0,34 pp a month (K0N 2025 · 2026; second line +0,24 · −0,41); stops 46 → 27, Sharpe 2,27 → 3,09, days to a new high 48 → 36, drawdown 7,98 → 5,20 %, months < 0 5 → 2; skipped set: stops 19 · −31,42, small 99 · −12,23, wins 117 · +38,17 = −5,46 %; the only kind positive in both years on the base line, chosen after both years were seen; random cut as good in 8 / 1 of 100, scan luck 16 – 47 of 100.
- *ceiling:* counted: never-errs +31,42 % over the 17-month window ≈ +1,9 pp a month; net +0,42 · +0,34.
- *opposite:* trade only after a fall (a size-up) — not counted.
- *data:* 60-min return from minute bars (since 28.06.2025); live: any price feed.
- *twin:* random cut of equal size.
- *fastest count:* counted; forward only, cut fixed in advance (−3,33 % = the 2025 third), 230 – 410 trades.
- *rank:* 9.

**B3 · H-206 («new»), H-389 («new»), D2 (TK-998) · pause or size-down after a cluster of stops (counted here)**
- *vessel:* stops (n after the k-th), wins (cut by the pause).
- *reason:* months with four or more stops end at or below zero in 4 of 5; if a stop cluster is a regime (a squeeze week), trading less inside it saves the next stops; SRC-006 R23: «сразу снизить объемы» after a hit («догадка»; the source's cause is emotional, a robot has none).
- *move and price (count C1, 615 rows, K0N, 7 pause definitions + 3 month rules):* rolling pause after the k-th stop within W hours, for H hours — k 2 / W 24 / H 24: 3 trades skipped, never-errs +0,00, net −0,11; k 2 / 24 / 72: 5 skipped, +0,00, −0,11; k 2 / 72 / 72: 36 skipped, 2 stops (−2,52), 21 wins (+9,71), never-errs +0,16, net −0,36; k 2 / 72 / 168: 78 skipped, 3 stops, +0,24, −0,80; k 3 / 72 / 72: 0 skipped; k 3 / 168 / 168: 39 skipped, 1 stop, +0,08, −0,50; k 3 / 168 / 336: 70 skipped, 4 stops (−6,44), +0,40, −0,65. Calendar-month rule «after the n-th stop no new trade till month end»: n 2: 231 skipped, 15 stops (−23,54), never-errs +1,47, net −0,87 (2025) · −1,30 (2026) · −1,17 all (reproduces TK-998 D2 −0,86 · −1,30); n 3: 138 skipped, 9 stops, +0,89, −0,70; n 4: 72 skipped, 4 stops, +0,32, −0,38. The engine's common pause (`c 3`) changes 0 of 422 trades (TK-1016).
- *ceiling:* counted: **+0,00 … +0,40 pp (rolling), +0,32 … +1,47 (month rule), net always negative**: small lever for the ledger at these definitions. Part that works: none — stops come after wins and small minuses alike; the 4th stop of a month arrives after the damage.
- *opposite:* size-up after a cluster; or the H-306 mirror (after a stop on a coin, the next trade × 1,5, «кандидат»).
- *data:* own trades; live: yes (own record).
- *twin:* a random pause of the same length: **not counted: month-stratified null, 400 draws (`tools/p42/affected.py`), stored rows, ≈ 5 min**.
- *fastest count:* done; the null is the only open count.
- *rank:* 17.

**B4 · H-344 («postponed»), H-342 + NEW (count made here) · calendar cells: Friday, weekend, hour blocks (UTC entry time)**
- *vessel:* stops (n), wins.
- *reason:* «догадка»: thin weekend / week-end books; no feed sees it.
- *move and price (count C1, 639 first-come K0N trades, 13 looks = 7 weekdays + 5 four-hour blocks + weekend, all printed):* Friday: 12 stops of 107 entries (11,2 % against 6,4 % in the rest; P(≥ 12) = 0,04 uncorrected = not distinguishable from 13 looks), net negative in all three periods (2025 5 of 36 · −0,71 %; 2026 to 13.11 6 of 66 · −3,10 %; unseen 1 of 5 · −0,77 %) → skipping Friday = +0,14 / +0,28 pp a month (2025 / 2026), never-errs +1,17 (old window); weekend (Sat–Sun): 13 stops of 162 (8,0 %), net +15,79 % → skip −0,97, half size −0,49; hour block 08–12 UTC: 13 stops of 124 (10,5 %, P 0,055); the 20–24 UTC block has 0 trades (the night skip H-210 is inside both lines).
- *ceiling:* counted: Friday +1,17 never-errs / +0,24 net; weekend +1,38 / −0,97.
- *opposite:* size up on the quiet cells.
- *data:* the clock; live: yes.
- *twin:* random weekday of the same size: the Friday cell is the largest of 13 looks: not counted as a twin.
- *fastest count:* done on stored rows; forward Fridays are ≈ 6 trades a month (107 in 17 months): slow.
- *rank:* 16 (small, found after the look; the TK-1003 critic scanned the clock among 78 kinds and kept none).

**B5 · H-102 («кандидат»), H-306 («кандидат»), H-307 («не работает») · coin memory: after a stop on the coin**
- *vessel:* stops, size.
- *reason:* a coin that squeezed us may squeeze again, or never: counted — it does not (46 stops on 45 coins, shuffle expects 3,3 coins with two, observed 1).
- *move and price:* R1 (a stop of the coin in 3 months) skips 33 of 639 trades (606 kept), 0 stops: ceiling +0,00; R2 (12 months) 53 trades, 0 stops: +0,00; R3 (the coin's own 6-month record < 0) 49 trades, 2 stops (−2,59): +0,16 (K5N +0,08); money K0N 2025 · 2026: R1 −1,03 · −0,42, R2 −1,03 · −0,91, R3 −0,84 · −0,38 (true minus; `kb/task/TK-1003.md` pools table). The part that works: the NEXT trade after a stop is a stop 0 of 64 / 1 of 37, +0,31 % a trade (34 trades; 3 wins carry it) → H-306 size × 1,5, 18 of 18 cells positive, ≈ +0,1 pp, K5N 2026 rests on 2 trades (size vessel).
- *ceiling:* counted ≤ +0,16 (below 0,2 pp: ledger, not a task of its own).
- *opposite:* H-306 itself.
- *data:* own trades since 01.08.2025; live: yes.
- *twin:* the repeat-coin null (TK-971): above it in 18 of 18 cells.
- *fastest count:* done; forward paper tracking of the H-306 flag: K5N ≈ 12 months to 20 affected trades.
- *rank:* 18.

**B6 · H-337 («postponed») · class the stops by time-to-stop, loss mode and driver (table made here)**
- *vessel:* stops (information for A and C rows).
- *reason:* the bank's own next step: «Class table by year first: if 2025 has one class in excess, that names the 2025 problem».
- *move and price:* none (a table). Counted (C2, C4): by time-to-stop both years have the same shape (2025: 4 of 20 under 5 min, 15 at 10 min or more; 2026: 3 of 22, 14 of 22); by loss mode 34 half-lot / 8 two-lot (3 in 2025, 5 in 2026); by BTC driver 2025 15 of 20 stops with BTC up (75 %), 2026 10 of 22 (45 %), unseen 4 of 4 → the only class in excess in 2025 is «BTC up during the trade» (a market squeeze); the OI driver is not countable as a timer (5-min grid, bar delivered 346 – 388 s late: «do not fit as a timer», TK-986).
- *ceiling:* none; feeds C2 and A6.
- *opposite / twin:* —
- *data:* tick store, BTC minute data (srv), 1-s paths; live: n/a.
- *fastest count:* done for time, mode and BTC sign; a driver class with the coin's own OI / funding: not counted (OI table with `known_at` not built).
- *rank:* 19.

**B7 · H-371 («new») · coins that moved ≥ 35 % in the 24 h before the entry (a third of the trades): skip the calm, or size the wide**
- *vessel:* stops (4,7 against 8,5 % of trades), size.
- *reason:* a coin that already ran a third has fat continuation and fewer stops; 34,2 of 43,9 % of the money («догадка», a feature of the setup, not an event).
- *move and price:* skip the calm two thirds: stops a month 2,82 → 0,61 (cut 77 – 80 %), worst month −5,88 → −0,62 %, but −1,03 · −0,50 pp (K5N −1,72 · −1,64): a true minus in money, a plus in risk, days to a new high 48 → 71; as size × 1,5 on the wide: +1,02 · +1,02 (second line +1,07 · +0,97), drawdown 7,7 against 8,0 % = a position above the deposit, i.e. leverage (`В-274`: the owner's word needed); calm coins at ½: −0,50 · −0,25; a random third at × 1,5 +0,5 · +0,4; as good in both years in 0,1 of 100 (second line 2,6); scan luck 33 – 97 of 100; found on these data, ≈ 52 looks.
- *ceiling:* counted: stops of the calm part cut 77 – 80 %; the stop money share is not printed (not counted here).
- *opposite:* half size on the calm (counted −0,50 · −0,25).
- *data:* 24-h range from minute bars; live: any price feed.
- *twin:* random third: above.
- *fastest count:* forward trades with the 35 % cut fixed in advance; the leverage question to the owner.
- *rank:* 10.

### Arm C — rules that act in the moment (what we see · how many of our trades it touches · its twin)

**C1 · H-417 («new», SRC-008), H-399, H-411 (SRC-007) · rules at the first closed bar after the entry (5 / 30 / 60 min)**
- *vessel:* stops (cut), wins (cut by a false cover).
- *reason:* a break that cannot close a bar beyond the level is not a break: SRC-008 (his own backtest, hourly bars, 88 instruments, NOT ours): the share of «true» breaks is 49,2 % at a close depth under 0,2 ATR(14) and 66,5 % over 0,5 ATR; SRC-007: invalidation by a body close, not by ticks; mirrored for our short: cover when the first closed bar of the level's timeframe closes back above or only shallow below the level («догадка»).
- *move and price:* the rule's money is not counted; the **reach is counted (C5, 615 rows, K0N, trades still open at the first bar close after their entry):** 30-min close: 18 of 42 stops (Σ −27,13 %), 25 small minuses (−2,83), 36 wins (+17,42) = 79 trades, 22,8 stops of 100 (base 6,8), never-errs **+1,70 pp a month**, upper bound of the false-fire cost −0,91 pp (if every touched non-stop fired); 1-h close: 10 stops (−15,47), 16 small, 17 wins = 43 trades, 23,3 of 100, +0,97 / −0,29; 5-min close: 35 stops (−55,06), 75 small (−8,07), 112 wins (+59,67) = 222 trades, 15,8 of 100, +3,44 / −3,23.
- *ceiling:* counted: **+1,70 (30 min) / +0,97 (1 h) / +3,44 (5 min) pp a month never-errs**; the first two clear the 0,2 bar.
- *opposite:* hold or size up on a deep close (SRC-008's own half) — counted in the same pass once the pass exists.
- *data:* ticks → bars and ATR(14) (store since 28.06.2025); live: the clock closes the bar, the bot's bars not claimed.
- *twin:* the same bars by price alone — «above the entry by ≥ X bps at the bar close»; the rule must beat it.
- *fastest count:* **not counted: the P&L of «cover at the first 30-min close if it is not ≥ d ATR(14) below the level» on the 79 touched trades (and the 5-min / 1-h versions); 30-min bars and ATR from the tick store / minute bars on srv, ≈ 15 min including the reader**.
- *rank:* **2**.
- *Wave 1 (v3, 1A and 1D):* the cover's money is counted: **−1.27** (d = 0, 70 fires, 30-min bar), the same 70 trades as the price twin, hindsight +1.00, never-errs +0.84, read days −1.50; the plain number of the ceiling is 22.8 of 100 firings on stops (bars 31 … 46 for its siblings); the age table of `COUNT-AGE` (1D) shows the L-form and its twin touching 220 against 207 trades at 60 s. A direction, seen data.

**C2 · H-418 («не ясно»), H-410, H-407 · BTC bounces off its low while our alt short is open → tighten the stop (not cover)**
- *vessel:* stops (cut), wins and small minuses (false fires).
- *reason:* alt shorts give back when BTC turns up (SRC-004 V26–V28: when BTC stops, liquidity spreads to the alts); the counted hint: BTC rose during 29 of 46 stop trades (63 %), but only 10 of 22 in 2026 (45 %).
- *move and price:* the cover form is measured (M8): B1 −1,68, stops 42 → 20; the bank's next step, **cover as a stop tighten**, is untried; own-price twins T1 −0,69, T2 −0,62 «unclear».
- *ceiling:* counted (TK-1045 `data/ceiling.md`): X 10 bps off the BTC low since entry: 115 fires, 22 of 42 stops (2,21 pp a month if cut free), 37 small minuses, 56 wins (1,58 pp cost); X 20: 57 fires, 11 stops (1,11), 28 wins; X 30: 27 fires, 4 stops. The tighten version: **not counted: needs the fire list of TK-1045 (`kb/task/TK-1045/result/`) + ticks on srv, a reader ≈ 30 min; or an engine batch if a key is added**.
- *opposite:* hold while BTC still prints lows (counted in the same file as the opposite-direction block).
- *data:* BTCUSDT ticks (stored); live: BTC stream (not claimed).
- *twin by price alone:* the coin's own bounce Y 30 bps off its own low: 146 fires, 38 of 42 stops, 46 small, 62 wins (median age 127 s); Y 100: 69 fires, 37 stops.
- *fastest count:* the tighten reader above; BTC at the entry (SMT, H-410) is a second count: BTC 1-min bars for the 639 entries on srv, ≈ 5 min.
- *rank:* 6.

**C3 · H-403 («new», SRC-003) + NEW · the stop that survives a one-print wick; trigger on mark price instead of last**
- *vessel:* stops (n, L).
- *reason:* a resting stop fires on one print through the level and the price comes back: GUAUSDT 20.06.2026 crossed the stop by 5,9 % inside 30 s (own-life MAE 7,91 %), yet ended +16,61 % in our favour at 24 h; the mark price is a smoother 1-Hz series (it trails the tape by 2 s, TK-986 §2.3) — a stop triggered by mark rather than last would not fire on a one-print wick (exchange option: to be confirmed in the exchange docs and the bot's order code, «догадка»).
- *move and price:* not counted. Known: stops under 5 min are 7 of 42 (Σ −10,25 % = 0,64 pp a month) — the upper bound of «stops that were only a wick» by construction; the price is a larger loss when the wick is real (slip to 3,45 %).
- *ceiling:* ≤ +0,64 pp a month by construction (count C2); **count: for each of the 46 stop exits, does the price return through the stop level within 3 / 10 / 30 s and how far (ticks since 28.06.2025; 46 coin-days on srv, ≈ 10 min); and does the 1-Hz mark series (vendor mark files; 91 % second coverage in the cascade hour, 24 zero hours) cross the stop level at all (≈ 15 min)**.
- *opposite:* the stop at the first touch (= base).
- *data:* ticks; vendor mark / index 1 Hz (same era); live: mark via the exchange stream (not claimed).
- *twin:* the same delay with no wick condition (price alone).
- *fastest count:* the two counts above, together ≈ 25 min.
- *rank:* 4.

**C4 · H-401, H-396 (SRC-002), H-223 / H-224 («не работает») · the stop placed behind a standing ask wall or at structure**
- *vessel:* stops (L), small minuses.
- *reason:* «стоп-лосс сразу за плотностью»: the stop sits behind size that must be eaten before it fires; mirror: an ask wall above our short.
- *move and price:* not counted. Past: structure stops S1–S8 within a 3 % cap «не работает» (TK-858), volatility stops «не работает» (TK-676), 30 stop protections «не работает» (TK-789); the wall as a filter or a trigger on the book of the fill: no difference / no (TK-927 / TK-930 / TK-996, H-107 «не ясно»). The stop PLACED behind the wall is untested.
- *ceiling:* **not counted: how many of the 42 stops (and 239 small minuses) have a big ask wall inside the stop distance at the fill; L2 replay with the TK-930 / TK-996 extractors, 43+ coin-days = 15 – 19 GB, ≈ 1 – 2 h on srv**.
- *opposite:* no formal stop while the wall is re-placed (H-106 «не ясно»).
- *data:* vendor L2 from 28.06.2025; live: none.
- *twin:* stop at level + N NATR (base).
- *fastest count:* share the extraction with A4: one pass of the book serves both.
- *rank:* 12.

**C5 · H-309 / H-310 («не работает», reopened) + NEW · liquidation prints as an exit only for the wide stop's tail**
- *vessel:* stops (the tail of A1 / A2).
- *reason:* the 9 trades that reach the 10 % stop sit in a squeeze where shorts are liquidated; a print in our coin is a FACT of forced buying in the feed (the one check this frame allows); applied only to trades already at −X % the price of a false fire falls on few trades.
- *move and price:* past: L-796 0 of 14 cells; the print flags stops in time (median 374 / 653 s before the stop) and halves flagged stops, but costs wins and small minuses and a price-only exit picks stops as well; L-900: ≤ 0,3 pp on all trades.
- *ceiling:* counted bound: the tail of the 10 % stop = 9 · −50,20 % = 3,14 pp a month of that line (K5N 6 · −34,98 = 2,19); **the print flag on the 9 (+ RIVERUSDT 10.12): not counted — the join of ten coin-days with the vendor liquidation hours on srv (TK-931 tables), ≈ 10 min**. **[v3, Wave 1 (1A): at its own trigger X = 2.5 % the print flags 0 of 43 trades, so this ceiling cannot be reached by the print; from X = 5 % the flagged trades read +0.42 … +0.66 against the price twin −0.44 … +0.27; 31 hour files missing in their spans.]**
- *opposite:* hold through the cluster — wins vessel (do not buy back while the cluster runs: not counted).
- *data:* vendor liquidation prints from 28.06.2025 (23 zero + 49 empty hours; the printed order changed 14.04.2026 03:32 UTC); live: none; the owner decides on an own `!forceOrder@arr` recorder.
- *twin:* price alone at the same adverse move on the same 9.
- *fastest count:* the join above.
- *rank:* 5.

**C6 · TK-786 lead (old base) + H-024 («не ясно») + H-405 («new») · the situational stop: context × speed, volatility jump, no activity after the entry**
- *vessel:* stops (cut), small minuses.
- *reason:* owner 30.11: «если стоп забирает прибыль то придумай такой стоп который не забирает. ситуационный».
- *move and price:* on the OLD base (graph 0221, 83 trades, lev-3 $): context «≥ 10 % above its 24-h low at entry» × speed «a 1-s close ≥ 3 NATR above the entry within 10 min» → exit: Δ 0,00 and +20,60 $ in the two periods (saved #54 −10,29 → −2,21 $ and #58 −15,12 → −2,60 $), drawdown 28,08 → 7,47 $; 90 settings, found on these data; never run on the current base.
- *ceiling:* **not counted: the same definition on the 615 trades — `lo24` from minute bars + the 1-s path on srv; the tools are not in the tree, ≈ 40 min to rewrite from `docs/findings/p42-situational-stop-2026-11-30.md`**; upper reference: the price-alone twin +100 bps within 10 min is 37,2 of 100 on stops (TK-995).
- *opposite:* hold while the volatility is quiet.
- *data:* ticks and minute bars since 28.06.2025; live: own price.
- *twin:* price alone (as TK-995).
- *fastest count:* the rewrite above, then one engine key if it holds.
- *rank:* 13.

## 4. Counts made for this plan, method, weak points

All counts ran on the PC on files stored in this tree, read-only, one pass of seconds, `python -I`, no pool. Trial counter (every count looked at): C1 weekday 7 + hour blocks 5 + weekend 1 + 7 rolling pauses + 3 month rules + stop clusters = 25 cells; C2 3 stop-age limits + 4 MAE / MFE cuts + 2 loss modes + 3 non-stop MAE cuts; C3 months by line (2) + stop-heavy split + quarter rates + 10 cells for the exchange table; C4 3 classes × 3 periods; C5 3 bar sizes; C6 2 lines; C7 3 binomial tails. The calendar cells and the BTC split are looks on seen data: found after the look, never a rule.

| id | what | command · file · rows | result used in |
|---|---|---|---|
| C1 | weekday / hour block / weekend cells, pause rules, month rule, stop gaps | `python -I count_stops.py kb/task/TK-1003/data/rows.csv` · 1 202 rows → K0N first-come 639 (615 to 13.11, 24 new) | 1.3, B3, B4 |
| C2 | stop anatomy: age, MFE / MAE own life, 24-h raw, loss modes, non-stop MAE | `python -I anat.py kb/task/TK-1026/data/trades.csv` · 615 rows, 42 stops | 1.1, 1.5, A6, C3 |
| C3 | months by line, histograms of stops per month, net without the stop line, quarter rates, three-line exchange table | inline `python -I` on `kb/task/TK-999/data/report.json` (cells `K0N|…|off|2025/2026`, `K5N|…`, 32 + 42 stops, 16 months) | 1.1 – 1.3, 1.6 |
| C4 | BTC up during stop trades, hold-time classes by year | inline on `kb/task/TK-1001/data/trade_btc.csv` (639 rows, 46 stops) | 1.5, B6, C2 |
| C5 | reach at the first closed 5-min / 30-min / 1-h bar after the entry | inline on `kb/task/TK-1003/data/rows.csv`, K0N first-come to 13.11 (615 rows; first bar close = next multiple of the bar length after `ent`, trade open if `ext` is later) | C1 |
| C6 | K5N two-lot split and unseen stops | inline on `rows.csv`, K5N first-come 545 rows (entry days to 08.12): old 32 · −48,66, new 1 · −1,26 | 1.1 |
| C7 | binomial tails: BTC up 29 of 46 against p = 0,454: 0,012; 4 of 24 stops against p = 42 ÷ 615: 0,077; Friday 12 of 107 against 34 ÷ 532: 0,041; weekend 13 of 162: 0,33; 08–12 UTC 13 of 124: 0,055 | inline `math.comb` | 1.4, 1.5, B4 |

**Reproduction (the scripts are one-off and stay out of the branch; each is a few lines).** `count_stops.py`: read `rows.csv`, keep the K0N first-come rows, `stop` = exit kind `stop`, group by `ent` weekday / UTC hour block / calendar month, P = binomial tail on the rest rate; pauses = skip every entry within H hours after the k-th stop that exited within the last W hours. `anat.py`: read `trades.csv`, MFE = (1 − `life_pmin` ÷ `e8`) × 100, MAE = (`life_pmax` ÷ `e8` − 1) × 100, life = `ext` − `ent` in ms, raw 24 h with `h24_*` where `h24_full` = 1, two-lot stop = `pnl_pct` ≤ −2,0. `months.py`: read the cells `K0N|2p5_1|off|2025/2026` and `K5N|…` of `report.json`, per month `stop`, `small`, `win` = [n, Σ %] and `sum`. Month tables, exchange table and per-year deltas: Σ of `sum` ÷ (5 or 11) minus the same of the `2p5_1|off` cell. C5: first bar close = the next multiple of 5 / 30 / 60 min after `ent`; a trade is touched when `ext` is later.

C1 pauses: after the k-th stop (by stop exit time) within W hours every entry in the next H hours is skipped; freed slots of the first-come engine are not refilled (the TK-1003 note: +0 … +1,77 % through freed slots), so nets are lower bounds of what a refill would add. The month rule reproduces TK-998 D2 (−0,87 · −1,30 against −0,86 · −1,30), which checks the rows and the reader.

**Weak points.** (1) Everything is seen data and the 27 unseen days are used up; every row marked «found after the look» needs days that nobody read. (2) K5N's unseen stops come from a derived rule (3) while the stored K5N rows end on 08.12 (1 stop). (3) The two-lot threshold (−2,0 %) is the gap in the observed distribution (−1,42 … −2,50), chosen by eye; A6's half-split is an assumption. (4) TK-995's 1-s counts and TK-1026's tick counts differ on «never 10 bps our way» (38 against 32 of 42); both say none reaches 30 bps. (5) The older cards divide by 15,4 months, this page by 16; the two differ by 4 %. (6) Costs of the not-counted steps are guesses («догадка») from the run logs of the cards named (a 96-cell batch took 4,5 min; the TK-1003 feature pass 23 s). (7) The live feed of the bot, the stop's trigger type and the stop order's behaviour at the exchange were not read; every «live» line is a question for the brief. (8) SRC rows quote other traders' own numbers (SRC-008: 61 % true breaks, hourly bars, 88 instruments) — not ours, not checked.

## 5. Queue

Order: the largest counted money first when the count that decides it costs nothing (a forward log); then the cheapest decisive counts; then engine batches; then what needs the book. Rank = the number in the rows. «min» = «догадка» from the run logs named above unless the count is already made.

| rank | row | counted ceiling (pp a month, K0N) | the decisive count and its cost |
|---|---|---|---|
| 1 | A1 wide stop S 4–10 % | +1,51 / +1,21 on the 42 setups; seen +1,06 … +1,42 | forward days only; start the log now: freeze S, M, metric in the Chronicle; ≈ 39 trades a month |
| 2 | C1 first-bar-close rules | +1,70 (30 min) / +0,97 (1 h) / +3,44 (5 min) never-errs reach, counted here | P&L of the cover on the 79 / 43 / 222 touched trades: ≈ 15 min, srv bars |
| 3 | A6 lot 2 carries a third of the stop money | +0,68 (K5N +0,43), counted here | per-lot money of 8 + 573 trades: ≈ 10 min if rows carry it, else a 3 – 5 min batch |
| 4 | C3 wick-tolerant stop / mark trigger | ≤ +0,64 by construction (7 stops under 5 min) | 46 stop exits on ticks + mark: ≈ 25 min |
| 5 | C5 liquidation print on the wide stop's tail | bound 3,14 (the tail of the 10 % stop) | the join of 10 coin-days: ≈ 10 min |
| 6 | C2 BTC bounce as a stop tighten | 2,21 never-errs at X 10 (22 of 42 stops) | reader on the TK-1045 fires + ticks: ≈ 30 min; BTC at entry ≈ 5 min |
| 7 | A2 10 % stop + stuck exit | 3,14 (the tail), seen +0,34 | forward; variants as one batch ≈ 3 – 5 min |
| 8 | B1 level below (H-372) + protected split | +1,41 · −0,13 | feature pass ≈ 1 h; `nxt` stop money ≈ 5 min; forward 230 – 410 trades |
| 9 | B2 hourly fall (H-373) | +0,42 · +0,34 (never-errs ≈ 1,9) | forward only, cut fixed |
| 10 | B7 wide coins (H-371) | skip −1,03 · −0,50; size +1,02 · +1,02 (leverage) | the owner's word on leverage; forward |
| 11 | A3 stuck exit at the 2,5 % stop, variants | −0,20 now; lead ≤ +0,2 | batch ≈ 3 – 5 min |
| 12 | C4 stop behind an ask wall / structure | not counted | shared book extraction with A4: 1 – 2 h |
| 13 | C6 situational stop | not counted | rewrite ≈ 40 min + a pass on srv |
| 14 | A4 book at the stalled approach | +1,8 … +3,4 (the line); N not counted | the 43-coin-day extraction, 1 – 2 h |
| 15 | A5 tape absorption, narrower definitions | −1,31 now; never-errs ≈ +2,2 | reader ≈ 20 – 30 min |
| 16 | B4 calendar cells (Friday) | +0,24 net / +1,17 never-errs, counted here | forward only |
| 17 | B3 pause / size-down | +0,00 … +0,40, net −0,11 … −0,80, counted here | month-stratified null ≈ 5 min |
| 18 | B5 coin memory | ≤ +0,16 | forward paper flag |
| 19 | B6 class table | — | done (time, mode, BTC sign) |
| 20 | A7 limit stop exit | 0,03 | none |

Small levers for the ledger (counted below 0,2 pp, refuse nothing): A7 (0,03), B5 (≤ 0,16), B3 at every tested definition (≤ 0,40 never-errs, net negative), the exit-line lead of A3 (≤ 0,2).

**Thought experiment: what the stops vessel alone would have to give for the next rung (3 → 4 % a month at 500 $, `В-271`).** Level (TK-984 ladder at 500 $, engine fills with the book cost at that deposit, `kb/task/TK-984.md` line 69): K0N + e +3,26 (2025) / +3,25 (2026); K5N + e +3,85 / +3,90 → rung 3 reached, next 4. **Object note (plan.md §1 D1):** these four numbers are the TK-984 `p 1` engine run (628 K0N trades to 30.11, two replacement trades in 2025); every lever of this page is counted on the key lines `x_e25_cn` / `k5n_e25` (615 / 528 trades to 13.11): K0N + e 3,05 · 3,20, pooled 3,15 (gap 0,85), K5N + e 3,85 · 3,85 (gap 0,15). The gaps below (K0N +0,75, K5N +0,10) belong to the TK-984 object; on the key object the gap is K0N +0,85, K5N +0,15. The honest interval of the fill line (VESSELS §1, TK-989): K0N + e 2,4 … 3,8, K5N + e 3,2 … 4,4. Gap to 4: K0N **+0,75 (engine) … +1,6 (lower end)**; K5N **+0,10 … +0,8** pp a month. The gap is the target of the SUM of levers (the far take + 10 % stop cell alone gives +2,30 · +1,46 · +1,36 · +1,49 on seen data, TK-998 grid), never of one row; here it is read as the whole budget the stop vessel would carry alone («модель», arithmetic on counted lines):

- K0N: the stop line is −4,08 pp (42 stops, 2,62 a month, −1,55 % each as the mix of 34 at −1,28 and 8 at −2,71). +0,75 pp = 18 % of the line, = 0,48 stops a month fewer at the same loss (7,7 of the 42 in 16 months), or a loss per stop smaller by 0,29 % (−1,26 instead of −1,55) at the same n; +1,6 pp = 39 % of the line = 1,0 stop a month (16 of 42) or −0,61 % per stop. K5N: the line is −3,04 pp (32 stops, 2,0 a month); +0,10 pp = 3 % = 0,07 stops a month; +0,8 pp = 26 % = 0,53 stops a month.
- **Arm A (cancel):** every measured cancel cell returns ≥ 1,0 % of cut wins and small minuses per 1 % of stop money saved (1,08 for the stuck exit at the 2,5 % stop, 0,92 with the 10 % stop; M4 up to 1,5 – 2,5), so a trigger must save a stop at a lower price than it fires falsely: with the TK-994 inputs (saving 1,19 % a stop, 0,37 % a wrong fire at E + 20 bps) catching 34 of 42 stops and paying for the false fires, +0,75 pp (12 % over 16 months) needs at most 77 false fires = N ≥ 31 of 100 firings on stops; +1,6 pp (25,6 %) needs at most 40 = **N ≥ 46 of 100** — the best measured trigger is 26,8 of 100 (busy + stuck) with a bar of 27 – 28. Arm A alone does not reach either end on today's triggers; the wide stop (A1) is the exception because it does not fire at all: it gives +1,06 … +1,42 seen, i.e. the engine-line gap of K0N and the whole K5N gap, not the lower-end gap, and its tail is not paid for by the 16 months (RIVERUSDT-type trades: 2,2 in 16 months erase it).
- **Arm B (lower bluntly):** the counted skip leads (+0,42 · +0,34; +1,41 · −0,13) give 2025 only or 0,3 – 0,4 pp; the pauses, calendar and coin memory are ≤ 0,4 pp never-errs with negative net. B alone cannot carry the rung; as a part of the ledger sum (B2 + B1 ≈ +0,4 … +0,8) it adds a third of the K0N engine gap.
- **Arm C (in the moment):** the counted reach — 18 stops (−27,13 %) at the first 30-min close, 22 of 42 at X 10 bps of a BTC bounce, 7 stops under 5 min — gives ceilings of +0,6 … +2,2 pp never-errs; the same rows put false-fire costs of −0,3 … −3,2 pp beside them. Only the cover's P&L (rank 2, 4, 6) decides whether one of them clears +0,75 alone.

What decides the rung from this vessel: (i) the forward tail premium of the wide stop (rank 1) — the one lever that gives the K0N engine gap on seen data; (ii) the three cheap counts that can put a second, small, independent piece beside it (ranks 2, 3, 4); (iii) the sum with the wins vessel (far take alone +1,38 · +0,28 · +0,65 · +0,50, `2p5_2|off` of the same file), which the sibling parts price. Development paths, not closures: the cancel arm keeps «stop line → ~0 at ≈ 0 money» (A2, A3) as its working part and needs a trigger with precision N ≥ 31 – 46 of 100; the skip arm keeps the level-below cell (stop share doubled in both years) for a forward read; the wide stop keeps the plateau S 4 – 8 and asks only for days nobody has read.
