# TK-1107 · plan.md — the breakout (`П-42`) development plan, one document from the four vessel parts

Assembled 15.12.2026 from `plan-stops.md` (branch `worktree-agent-a380408bc9abbd974` @ 976317b74, 20 rows), `plan-small-minuses.md` (`worktree-agent-a0508306cbc221e4d` @ e7f175e63, 20 rows), `plan-wins.md` (`worktree-agent-ad75e92749bf5cf85` @ 1d683ce96, 22 rows), `plan-size-count.md` + the card + `kb/decision/В-323.md` (`worktree-agent-aedc18fd3f3336ecf` @ 06ac77715, 23 rows) — 85 hypothesis rows. Nothing was run on srv, no engine pass; the few counts made here are local, on stored rows (appendix A). The critic reads this file before any compute (card `kb/task/TK-1107.md`, «Next»).

Owner words (15.12): «нужен большой обоснованный план с множеством гипотез на основе сообщающихся сосудов» · «детальный план ток делай» · «скорость есть на любом этапе. ну кроме планирования. планирование и так недолгий процесс» · «в среднем вообще нахуй забудь слово» (no bare averages: parts, each with its count; negative months and the worst month beside every level). His stability bar (В-313, 14.12): «устойчивые метрики из месяца в месяц. необязательно большие. например устойчивые 2-3% в месяц на пробоях».

## 0. How to read

- **Frame** (`docs/research/VESSELS.md` §1): month % = wins n × W − small minuses n × S − stops n × L; size multiplies the three; the count of trades is the n of all three. Ladder `В-271`: 2 → 3 → 4 → 5 % a month, the next rung only after the current one is reached, always quoted with its deposit. Position = deposit, no leverage (`В-274`); money in % of the deposit, 500 $ unless said; fee Bybit VIP 3 (maker 1.4 / taker 3.5 bps a leg); engine fills.
- **Row ids.** `ST-A1 … ST-C6` = rows A1 … C6 of `plan-stops.md` (arm A cancel the cost, B lower it bluntly, C rules in the moment); `SM-01 … SM-20` = `plan-small-minuses.md`; `W-01 … W-22` = `plan-wins.md`; `R1 … R23` = `plan-size-count.md`. Bank ids (`H-NNN`, `SRC-00N`, `NEW`) stay inside the part files; the coordinator registers the `NEW` rows with `chron.py hyp add`.
- **Labels.** «измерено» = a count on stored rows; «модель» = arithmetic on counted inputs; «догадка» = a reason or a cost guess with no count; «не посчитано» = no count exists (the row says what it would take). In the tables: **m** / **mod** / **g** / **nc**. Every number is **seen data** (16 buckets 01.08.2025–13.11.2026) unless a row says «forward» or «unseen»; hour / weekday / cut / state cells were found after the look and carry their scan luck. A result is a direction (`В-282`): no row here is closed, every row names the part that works and what to try next.
- **Unit «pp a month».** The four parts count it as Σ over the 16 monthly buckets ÷ 16 (2025: 5 buckets, 2026: 11 buckets, November 2026 is one bucket of 13 days); K0N + e +50.47 % → **3.15**. The calendar span is 470 days = 15.4 months, which reads 4 % larger (K0N 3.28, K5N 4.00); the size part also divides by 16.3 (17 buckets to 10.12). **The K5N gap to the rung (0.15) is as large as the divisor choice (3.85 against 4.00).** The plan keeps ÷ 16 because every lever number of the four parts is on it; the rung is not called from the third digit of any line (§1.3, D3).
- **Tiers** (§3): T0 counted in the parts · T1 counts of minutes on stored rows (local, then srv) · T2 batches of the engine · T3 one shared pass over the tick store / the book / the signal dump · T4 forward only · T5 the owner's word needed. Each row sits in the tier of its deciding next step; a flag names a second tier when there is one.

## 1. Level and gap

### 1.1 The table (500 $ unless said; % a month; 2025 = 5 buckets, 2026 = 11 buckets)

Two objects carry the same names. **K** = the key lines `x_e25_cn` (K0N + e, 615 trades) and `k5n_e25` (K5N + e, 528 trades; 527 of them are K0N trades, so the two lines are nested, never four observations), window 01.08.2025–13.11.2026, one reader (TK-1024; TK-1000 / TK-1001 / TK-1003 agree to 0.01). **T** = the TK-984 `p 1` engine run that TK-989 calls «E» (628 K0N / 538 K5N trades, window to 30.11.2026). §1.3 D1 shows how they differ.

| line · size | fill line | 2025 | 2026 | rung → next | gap to next rung (2025 / 2026) | months below 3 % · below 0 · worst (16 buckets) | object · source |
|---|---|---|---|---|---|---|---|
| K0N + e · 500 | engine E | **3.05** | **3.20** (pooled 3.15) | 3 → 4 | 0.95 / 0.80 (pooled **0.85**) | 8 · 4 · −2.14 (2025-08) | K · TK-1024, TK-1000 (m) |
| K5N + e · 500 | engine E | **3.85** | **3.85** (pooled 3.85) | 3 → 4 | 0.15 / 0.15 (pooled **0.15**) | 4 · 2 · −1.96 (2025-08) | K · same (m) |
| K0N + e · 500 | engine E, TK-984 run | 3.26 | 3.25 | 3 → 4 | 0.74 / 0.75 | 8 · 3 · −2.14 | T · TK-984 part B, TK-989 (m) |
| K5N + e · 500 | engine E, TK-984 run | 3.85 | 3.90 | 3 → 4 | 0.15 / 0.10 | 5 · 2 · −1.96 | T · same (m) |
| K0N + e · 500 | E+Δ «at most» (our order, zero delay, no impact) | 2.55 [−0.81; 5.95] | 2.38 [0.43; 4.18] | 2 → 3 | 0.45 / 0.62 to 3 (1.45 / 1.62 to 4) | not counted (a level with a CI, no monthly E+Δ) | T · TK-989 round 3 (m engine, mod Δ) |
| K5N + e · 500 | E+Δ | 3.20 [0.19; 6.22] | 3.17 [1.40; 4.88] | 3 → 4 | 0.80 / 0.83 | not counted | T · same |
| K0N + e · 500 | book replay B (wrong at the top part, TK-989) | +0.16 | −2.06 | below 2 | not a line to call a rung from | — | T · same |
| K5N + e · 500 | book replay B | +0.93 | −0.71 | below 2 | same | — | T · same |
| K0N + e · 2 500 | engine E (a % of the deposit: same as 500) | 3.26 | 3.25 | 3 → 4 | 0.74 / 0.75 | as above | T |
| K0N + e · 2 500 | E+Δ | 1.22 [−2.14; 4.62] | 1.35 [−0.61; 3.16] | 1 → 2 | 0.78 / 0.65 | not counted | T · TK-989 |
| K5N + e · 2 500 | E+Δ | 2.04 [−0.96; 5.07] | 2.33 [0.54; 4.06] | 2 → 3 | 0.96 / 0.67 | not counted | T · TK-989 |
| K0N + e · 2 500 | replay + size cost P (TK-984 card) | 2.20 | 2.18 | 2 → 3 | 0.80 / 0.82 | below 2: 8 of 16 · 4 · −2.56 | T · TK-984 part B (m) |
| K5N + e · 2 500 | P | 2.87 | 2.99 | 2 → 3 | 0.13 / 0.01 | below 2: 4 of 16 · 4 · −2.37 | T · same (m) |
| K0N / K5N · 2 500 | book replay B | −0.84 / 0.01 | −3.08 / −1.58 | below 2 | — | — | T · TK-989 |
| K0N / K5N · 5 000 | P | 1.18 / 1.92 | 1.17 / 2.14 | below 2 / 2 | 0.82 / 0.08 | not counted | T · TK-984 part B |
| K0N / K5N · 10 000 | P | −0.64 / 0.23 | −0.59 / 0.63 | below 2 | — | — | T · same |

Months at the next rung on object K (16 buckets, count made here, appendix A): months at or above 4 %: K0N 6, K5N 7; at or above 3 %: K0N 8, K5N 12 on the displayed two-decimal months (11 on exact values: K5N 2026-03 is +2.9957); below 0: K0N 4 (2025-08 −2.14, 2025-09 −0.22, 2025-10 −0.01, 2026-06 −0.12), K5N 2 (2025-08 −1.96, 2026-10 −1.26); median month K0N +2.6, K5N +3.6; best K0N +10.46 (2025-11), K5N +10.38.

**The 27 unseen days 14.11–10.12.2026 (K0N, used up by TK-1000 … TK-1002, no rule may be chosen on them; m):** 24 trades, stops 4 · −6.35, small minuses 12 · −1.36, wins 8 · +2.35 = **−5.36**; win rate 33 % against 54 %; stop share 4 of 24 = 16.7 % against 42 of 615 = 6.8 %; the 4 stops are all in December (BILL 03.12, USELESS 04.12, RIVER 10.12, IOTX 10.12). It is the 4th worst of 471 rolling 27-day windows (three in September 2025 are worse: −6.09, −5.86, −5.82): one episode, not a rate. K5N on the same days (stored rows to 08.12): 17 trades, 1 stop −1.26, net **−1.03** (derived by the `fu` rule, TK-1002 weak point). E+Δ and 2 500 $ on these days: not counted.

Divisor and window (measured arithmetic on stored sums): K0N 50.47 % ÷ 16 = 3.15, ÷ 15.4 = 3.28; K5N 61.60 % ÷ 16 = 3.85, ÷ 15.4 = 4.00; K0N to 10.12 (639 trades, +45.11 %) ÷ 17 = 2.65, ÷ 16.3 = 2.77.

**E+Δ read on the key object (mod, same Δ as TK-989 applied to K):** K0N 3.05 − 0.71 = 2.34 and 3.20 − 0.87 = 2.33 (gap to 4: 1.66 / 1.67); K5N 3.85 − 0.65 = 3.20 and 3.85 − 0.73 = 3.12 (gap 0.80 / 0.88). 1 bp on every market leg = 0.69 pp (2025) / 0.50 pp (2026); the fill uncertainty alone is about ±1.1 pp a month (TK-1044 critic), so **no rung is «reached» on any row of the table** (В-271 / В-274): the level sits somewhere between E+Δ and E, K5N 3.2 … 3.9, K0N 2.3 … 3.3.

### 1.2 What the gap is in trades and in months

- K5N gap on E 0.15 pp = about +1 trade a month at the base's per-trade value (+0.111 % a trade, 33.7 trades a month); K0N 0.85 pp = +9 … +11 trades a month (+23 … +28 %, per-trade +0.071 … +0.082 %) or the whole of Δ back plus a second lever (size part §4.1; mod).
- Months decide the sign, not the count: 5 of the 6 K0N months with 4 or more stops are negative, none of the 11 with 3 or fewer (stops part §1.3, size part §1.2; m). The 4 negative K0N months have 4 … 7 stops; without its stop line every K0N month is at least +1.34 %. The stop line has no memory (lag-1 −0.016).
- Dilution (size part §4.1, mod, iid): more trades of the same kind lower the share of negative months slowly (K0N at 39 trades a month 25.3 % of months below 0, at 78 trades 17.4 %); they do not make months steady. The steadiness levers are the stops'.

### 1.3 Where the parts disagree, which number is which object

| id | what differs | the two objects (measured arithmetic) | what is fixed |
|---|---|---|---|
| **D1** | K0N + e **3.26 / 3.25** (stops part §5, size part §1.1, TK-989) against **3.15 = 3.05 / 3.20** (wins part §4.1, small-minuses part §1.1, stops part levers) | 3.26 · 3.25 = object **T**: the TK-984 `p 1` engine run, 628 K0N trades to 30.11. 3.05 · 3.20 · 3.15 = object **K**: the key line, 615 trades to 13.11. **2025:** T has 2 replacement trades (TK-984 card line 108: SOMIUSDT win +31.12 $, PENGUUSDT small −4.80 $ at 2 500 $ = +1.245 % and −0.192 %): K Σ 15.26 + 1.05 = 16.31 ÷ 5 = 3.26; TK-984 monthly rows agree (2025-09 +1.02 against −0.22, 2025-11 +10.27 against +10.46); trades 247 + 2 = 249. **2026:** T runs to 30.11, K to 13.11; the 14–30.11 days add +0.52 (K0N) / +0.54 (K5N) ÷ 11 = +0.05: 3.20 → 3.25, 3.85 → 3.90; trades 368 + 11 = 379, so 249 + 379 = 628. K5N 2025 has no replacement trade (3.85 both). Both numbers are right for their object. TK-985 prints 3.05 · 3.25 · 3.85 · 3.90 (K's 2025, T's 2026 window); TK-1024 reads the same stored cell as 3.05 · 3.20 · 3.85 · 3.85 (to 13.11) and attributes the TK-985 base to the wider TK-947 universe (7 extra rows on 4 symbols, `kb/task/TK-1024.md` G0(b)): the window reading above closes to 0.01 on its own, the 628-row join is **not counted** (Q0 below, 1 min srv). | **Both named.** This plan reads every lever against **K** (that is what the four parts counted: gap K0N 0.85, K5N 0.15); **T** is the object of the fill-line question and its gaps (0.74 / 0.75, 0.15 / 0.10) are shown beside. `plan-stops.md` §5 compared K-counted levers with T's gap («+0.75»): a one-line object note was added there. |
| **D2** | VESSELS §5 ledger «far take + stop» +2.30 / **+1.34** / +1.36 / **+1.39** and far take alone +1.38 / **+0.16** / +0.64 / **+0.39** (wins part) against +2.30 / **+1.46** / +1.36 / **+1.49** and +1.38 / **+0.28** / +0.65 / **+0.50** (stops part M2, TK-1024 reader) | recomputed here from `kb/task/TK-999/data/report.json` (cells `10_2 off`, `2p5_2 off`, base `2p5_1 off`, Σ ÷ 5 and ÷ 11): 2025 equals the ledger (+2.30, +1.36; +1.38, +0.65); 2026 reads +1.46 / +1.49 and +0.28 / +0.50. The stops part wrote «identical»: true for 2025 only. The 2026 gap of 0.10 … 0.12 pp is a window / universe difference of the same stored cells (the ledger rests on the TK-985 cells), not recounted. | **Both named**; the stops part M2 sentence was corrected in place. Every Δ of this plan is the TK-1024 reader (K). |
| **D3** | «pp a month» by year and divisor | ÷ 5 / ÷ 11 / ÷ 16 (buckets, parts 1–3); calendar days (size part by year: K0N 2025 +3.03, 2026 +2.64 on 5.04 and 11.3 months, window to 10.12); ÷ 16.3 for 17 buckets (size part C4). Wins part labels 2026 «10.4 months» but divides by 11 (3.20); at 10.4 it would read 3.39. | ÷ 16 everywhere in this plan; the size part's by-year lines and its ÷ 16.3 skip values (R13 / R17: Friday ∪ hour 22 +0.68) are read as «same order, 2–6 % apart». |
| **D4** | K5N on the 27 unseen days | stops part: 3 stops (USELESS 04.12 −1.26, RIVER 10.12 −2.62, IOTX 10.12 −1.26; TK-1002 derivation to 10.12); wins / size parts: 17 trades, 1 stop, −1.03 (stored rows to 08.12). | **Both named**: −1.03 to 08.12 (stored); the 10.12 pair is derived and its net is not counted. |
| **D5** | P at 2 500 $ | TK-984 card table 2.20 / 2.18 and 2.87 / 2.99; TK-989 quotes P as 2.27 / 2.22 and 2.93 / 3.03 (0.04 … 0.07 apart, not traced). Both lie 0.7 … 1.05 above E+Δ. | Both in the table; P is not a rung line. |
| **D6** | one bp on an entry leg | small-minuses part SM-11: 615 trades ÷ 16 × 1 bp = **0.384 pp** per bp (maker +1.19 for 3.1 bps); size part R1: 50 % of legs × TK-989's 0.50 … 0.69 per bp = **0.25 … 0.345 pp** per bp (maker +0.78 … +1.07). Exit side: SM part 0.149 per bp on the 239 small-minus exits, 0.276 on the 441 return exits. TK-989's scale is leg-count weighted; the notional weights are not printed. | **Not fixed**: row R4 (T1, 5 min) prints the weights by lot notional and sets the scale; until then R1 and SM-11 are the same object with two scales. |
| **D7** | month brake after the k-th stop | stops part B3 (615 rows, ÷ 16): after the 2nd −1.17, 3rd −0.70; size part R16 (639 rows, ÷ 16.3): after the 2nd −0.95, 3rd −0.66. Same object, two windows, same sign. | One owner (§2, O6). |
| **D8** | the Friday cell | stops B4: skip Friday +0.14 / +0.28 (2025 / 2026 by year, 107 entries to 13.11); size R17: +0.28 (pooled, to 10.12, ÷ 16.3). The two 0.28 are different objects. | One owner R17. |

Q0 (a count, not a row): join the 628 rows of `/data/tk984/cap-p1.csv` to `kb/task/TK-1003/data/rows.csv` on (sym, ent): if the extra rows are exactly the 2 + 11 above, D1 is closed in full; if not, the wider-universe reading of TK-1024 stands beside it. ≈ 1 min srv. It runs first in Wave 1.

## 2. One object, several rows

A row of the plan is a lever on a trade set; when two parts name the same trades or the same bps they price one pool twice. Each object below has **one owner row** (the place where the number is made and where the next count is ordered); the other rows point to it and are not added to it. The prices come from the parts; «not counted» means no part counted the overlap.

### 2.1 Objects

| object | owner row | other rows that point to it | what is common (money, trades) |
|---|---|---|---|
| **O1 The wide stop and the far part's tail** | **ST-A1** (the tail account) | ST-A2 (tail cap), ST-C5 (liquidation print on the tail), W-04, W-05, W-06, W-07, W-17, W-21 (the far part: 10 % of the lot held to the next entry, 6 % far stop), ST-B7 | Both hold a continuation past the first exit with a wide stop. A1: 9 hard stops at 10 % in 16 months, −50.20 % (−5.58 each, worst RIVERUSDT −10.15 %), drawdown 8.0 → 10.3 %, gain +1.06 … +1.42. Far part (K0N, 610 keys): far stops 239 · −493 $ = −6.2 pp a month against far takes 135 · +503 $ (+6.3), pre-empted 202 · +137 $, caps 34 · +37 $; stops 42 → 240; the hole 2025-08 −3.51. Overlap of the two on the same squeeze trades: **not counted** (a far part on a 10 % base stop was never run). Rule: when both are on, report hard stops and far stops as one tail line. |
| **O2 The return exit: a small minus and a fill** (441 `rt` exits = 239 small minuses + 202 `rt` wins) | **R2** (order type and fill share of the exit leg); **R4** prices the pool | SM-08, W-19, SM-09, SM-10, ST-A7 (stop leg), R3 (take leg), SM-12 (fee), R19 (the true fill), SM-18 | One pool: the exit-leg bps. 1 bp = 0.149 pp on the 239, 0.276 on the 441. Maker saving 2.1 bps: SM-08 +0.31 + W-19 +0.27 = **+0.58 on all 441 = R2's class**; SM-09 and SM-10 quote the same +0.33 … +1.24 (2.2 … 8.3 bps after the trigger); Δ on return exits at 500 $ is −2.2 … −4.7 bps. These ceilings are one pool, **not summed**; the exit-leg total is bounded by 441 × the bps. |
| **O3 The level after the break: the return line, the re-sell, the re-entry** | **SM-14** (the return line `rf` / `rk` and the dip window); **W-08** (re-sell, event-driven) | W-09 = SM-17 (the same TK-992 +0.14, cooldown off +0.55), R11 (a reading of stored TK-1042 cells), SM-13, SM-15, SM-20 | After a stab (89 % of return exits) no later signal exists (0 of 404). A8 pooled +2.98, D03 +0.79, re-sell loops −0.82 … −4.54, touch lines +0.22 unreachable. The 441 return exits are the one trade set. |
| **O4 Calendar and clock cells** | **R17** (cells, with R13 hours, R5 minute boundary, R22 scheduled releases) | ST-B4 (Friday, weekend, UTC blocks), SM-07 (funding clock, first 5 s) | Friday ∪ hour 22: 131 trades, 15 stops, −11.10 %, skip +0.68, scan luck 8.8 … 22 of 100 on K0N (2.0 … 3.4 on K5N; the two lines share ≈ 85 % of the trades). The union is counted once; the cells overlap through the same trades. |
| **O5 BTC and liquidation rules** | **ST-C2** (BTC bounce) and **ST-C5** (liquidation print) | W-17 (the held far part), the measured rows M8 / M9 | C2: X = 10 bps off the BTC low fires 115 times, touches 22 of 42 stops (2.21 pp if cut free), 37 small minuses and 56 wins (1.58 pp cost); cover form measured −1.68. C5 bound 3.14 (the 10 % tail). Cluster-end exit −0.71, wins −14.54 %. One BTC fire list (TK-1045) serves C2 and W-17. |
| **O6 Pauses, brakes, coin memory** | **ST-B3** (pauses and the month rule); **ST-B5** (coin memory) | R14, R16 (= ST-B3), R15 (daily stop, streak: its own), SM-06, W-10, R8's H-306 part | never-errs +0.00 … +2.42, rule value −0.02 … −1.30 (every pause removes net-positive trades); coin memory ≤ +0.16; the next trade after a stop is a stop 0 of 64. All counted (T0). |
| **O7 Tape event detectors** (absorption, sell tape dies, burst, climax) | **ST-A5** (the detector and its counted numbers) | W-15, W-14, SM-18, W-18, ST-C1 (bar close) | Same detector, three actions: cover on a stop trade, take on a win, exit on a return. E1 fires on 37 of 42 stops at 19.0 of 100 firings and costs 42.58 % of wins (−1.31 pp). One path table serves all (§3.4 pass P-PATH). |
| **O8 The stuck-short exit** | **ST-A3** | ST-A2 (with the 10 % stop), M9 of the small-minuses part | The exchange rate: 1 stop ↔ ≈ 3 small minuses at −0.33 each (K0N: stops 42 → 8, small +88, wins −50, net −0.20). |
| **O9 The ladder axis** (`t_low`, `t_high`, share q, rung) | **W-01** | SM-16 and W-12 (the near end of the same axis), W-03 (state switch), W-22 (single-lot plateau), W-02 (calm coins) | Far take ×2: 80 wins turn into small minuses (−0.73) and the rest pay +1.35; the near end (2;5) +0.77 carries more than the whole ladder +0.63. One batch covers the axis. |
| **O10 Lot 2** | **SM-02** | ST-A6 | 8 two-lot stops hold 33 % of the stop money (21.70 of 65.31 %); on the old base lot 2 was 76 … 83 % of the small-loss money. One per-lot output pass serves both. |
| **O11 Enter only after the break; entry geometry** | **SM-01** | ST-B1 (level below), R5, R23 (stop distance), ST-B2 | SM-01's bound +5.04 = smalls +0.99 + **stops +4.08 (the whole stop line)** − wins 0.03: **every stop-line row overlaps it up to 4.08**; and no set of stop rows can take more than the line (K0N 4.08, K5N 3.04). |
| **O12 The next-level field `nxt`** | **ST-B1** | W-16, R10 | One phase-1 dump with `--sig-cache` serves the stop money of B1, the distance in W-16, the level families of R10 (§3.4, P-SIG). |
| **O13 The book wall** | **SM-03** (the only counted lead: wall ≥ 20 000 $ within 10 bps under L, small minuses 57 of 100 against 35, p 0.002) | ST-A4, ST-C4, W-15 (book form), W-16 step 2, W-18 (wall at +3 min), R1 / R2 (book part) | One extractor over the vendor L2 (P-BOOK). **No row of this object runs live: there is no depth store** (T5: the owner's recorder). |
| **O14 Coin state** (24-h range ≥ 35 %, wide coins) | **ST-B7** | W-02, R18, R8 (S4 tilt on the liquid fifth) | The hot third is 205 of 610 trades, 42 % of wins Σ, 70 % of the net (+34.58 of +49.30); skip −1.03 · −0.50, size ×1.5 +1.02 · +1.02 is leverage. |
| **O15 Size above or below the deposit** (leverage, cuts, second place, adds) | **R8** (one unlock) | ST-B7 (size form), R18, R22 (half size), R23 (bigger at the same risk), W-13 (parallel place), W-08, W-11, R9 | `В-274`: ×1.5 is leverage 1.5 on that trade, a cut is a reduction, neither is under the headline. All T5. |
| **O16 Forward cells** | **R20** (the register) | ST-A1, ST-B1, ST-B2, R17, W-21, SM-15 gauge, ST-B5 (H-306 flag) | Frozen from D0 = 14.12.2026; first label 13.04.2027 at the earliest; ST-A1 / B1 / B2 need 230 … 410 trades (6 … 11 months). |
| **O17 The fill level and the fee** | **R19** (the true line); R4 (Δ by class) | R21, SM-12, SM-10 | ±1.1 pp a month uncertainty; Δ 0.65 … 0.87 at 500 $, 1.6 … 2.0 at 2 500 $. |
| **O18 Maker entry** | **R1** | SM-11 | Same object, two per-bp scales (D6): +0.78 … +1.07 (R1) against +1.19 (SM-11). |
| **O19 The line itself: `fu` (K0N → K5N)** | the owner (§5, item 3) | every row quotes both lines | +0.70 pp a month, 87 fewer trades, stops 42 → 32. K5N is nested in K0N. |

### 2.2 The couplings written as money

What a lever takes from, or gives to, each other vessel. K0N, Σ of the class over 16 buckets ÷ 16, change against the base; «+» is better for the account; counts in brackets; recomputed here from `kb/task/TK-999/data/report.json` (152 cells, one reader, appendix A) unless the source is named.

| lever | stops pp (n) | small minuses pp (n) | wins pp (n) | net pp | K5N net |
|---|---|---|---|---|---|
| far take ×2 alone (the ledger lever; W-01 family) | 0.00 (42 → 42) | −0.73 (239 → 319) | **+1.35** (334 → 254: 80 wins become small minuses, the rest pay more) | **+0.63** | +0.54 |
| stop 10 % alone (ST-A1) | **+0.94** (42 → 9) | −0.11 (239 → 248) | +0.22 (334 → 346) | **+1.05** | +0.91 |
| stop 10 % + far take ×2 | +0.94 (→ 9) | −0.83 (→ 330) | +1.61 (→ 264) | **+1.72** | +1.45 |
| stuck exit at 60 s, 2.5 % stop, no re-entry (ST-A3) | **+3.44** (42 → 8) | −2.33 (239 → 327) | −1.31 (334 → 284) | **−0.20** | −0.41 |
| the same with one re-entry | +2.61 (→ 15) | −2.58 (→ 364) | −0.03 (→ 332) | 0.00 | −0.14 |
| 10 % stop + stuck exit (ST-A2) | **+4.08** (→ 0) | −2.52 (→ 331) | −1.22 (→ 287) | **+0.34** | −0.08 |
| 10 % stop + stuck exit + far take | +4.08 (→ 0) | −3.13 (→ 401) | +0.10 (→ 217) | **+1.04** | +0.52 |
| hot-coin skip `fu` = K0N → K5N (O19) | +1.04 (42 → 32) | +0.32 (239 → 198) | −0.67 (334 → 298) | **+0.70** | — |
| loosened return line A8 `rf 0.5` (SM-14's parent; part 2 M1, by period 2025 / 2026) | 0 (unchanged) | −3.91 / −3.71 (+5 / +32 small) | long wins +8.89 / +8.31 (62 → 123, 70 → 168); small wins 66 → 1, 136 → 6 not priced separately | **+3.56 / +2.72** (pooled +2.98; 27 unseen days −4.79 against the base) | — |
| far part A-pre p10k4 (W-04 family, 610 keys, part 3 §2) | −6.2 (stops 42 → 240: far stops 239 · −493 $) | not read | far takes +6.3 (135 · +503 $), pre-empted +1.7 (202 · +137 $), caps +0.5 | **+2.22** [+0.83; +3.55]; its own gain over no take +1.10, 91 % in 10 keys | — |
| confirmation entry D = 10 bps (SM-01, bound, mod) | **+4.08** (42 stops never go below L) | +0.99 (113 of 239 never open) | −0.03 (9 wins lost) and up to −5.7 from the later entry | bound **+5.04** at zero shift; money not counted | — |
| first-bar-close cover, 30 min (ST-C1, reach, m) | never-errs +1.70 (18 of 42 stops, −27.13 %) | 25 small minuses touched (−2.83) | 36 wins touched (+17.42): false-fire cost up to −0.91 | not counted | — |

Reading: **the stop line is the only vessel that can give more than it costs by itself (+4.08), and every row that cancels it pays 0.9 … 1.5 of cut wins and small minuses per 1 of stop money saved** (stops part §1.6); the wide stop and the far take are the two measured exceptions because they do not cancel — they convert (stop → small minus or win) — and pay in the tail. The count of trades is a vessel only through the hot-coin skip and the new-family rows (O19, R10).

## 3. The queue

All 85 rows, one table per tier. Inside a tier the order is **by counted ceiling** (the largest stated ceiling first, never-errs bounds as printed; rows with «not counted» after the counted ones, cheaper count first). «Ceiling» is pp a month on K0N + e unless said, a bound or a seen number, never a result. «Cost» is the part's own guess in minutes («догадка») unless the count is made. Speed path of every run: the stored sidecar / `--sig-cache` / the resident `breakout tick --jobs` engine (13 cells × 14 windows in 190.8 s, engine idle share 0.47, TK-1055, measured) on srv, one engine at a time; a slower path needs a written reason in its card (В-305).

Tier sizes: **T0 15 · T1 20 · T2 19 · T3 21 · T4 5 · T5 5 = 85** (checked in appendix A).

### 3.1 T0 — counted in the parts (the number; nothing to do)

| id | vessel | rule in one line | counted ceiling (label) | what stays open — cost | what it gives |
|---|---|---|---|---|---|
| R16 | count | brake the month after the k-th stop | never-errs +0.55 … +2.42; rule value −0.37 … −0.95 (m) | nothing (= ST-B3 month rule, D7) | the stop line has no memory: a brake removes net-positive trades |
| R14 | count | pause all entries P hours after a stop | never-errs +0.49 (24 h) … +1.54 (72 h); rule value −0.03 … −0.84 (m) | nothing (= ST-B3 rolling pause) | same |
| ST-B3 | stops | pause or size-down after the k-th stop | rolling +0.00 … +0.40, month rule +0.32 … +1.47 never-errs; net −0.11 … −1.30 (m) | month-stratified null, 5 min (`tools/p42/affected.py`), not needed for a rule that nets below zero | owner of O6 |
| ST-B4 | stops | skip Friday / weekend / UTC blocks | Friday +0.24 net, +1.17 never-errs; weekend skip −0.97 (m, found after the look) | owner is R17 | pointer |
| R15 | count | daily loss stop; skip after k non-wins | never-errs +0.01 … +0.56; rule value −0.46 … 0.00 (m) | nothing | the base's longest run is 9 non-wins and 2 stops |
| W-09 | wins | release the 5-min cooldown on unstabbed return exits | +0.14 as is, +0.55 cooldown off (20 re-entries), +0.11 as first entries (m) | one cell if wanted (B-RETURN, 3 cells) | = SM-17; the stabbed class (89 %) has no later signal |
| R9 | size / count | a second place at half deposit, the slot | +0.24 K0N, +0.12 K5N before the halving (m) | nothing | 11 K0N setups (+3.94 %) in 17 months |
| ST-B5 | stops | pause or stop-list a coin after a stop | ≤ +0.16 (m) | forward paper flag for H-306 (R20) | the next trade after a stop is a stop 0 of 64, +0.31 % a trade |
| SM-17 | small | re-arm after the unstabbed return exit | +0.14 never-errs (m) | = W-09 | — |
| SM-07 | small | clock cells: funding stamp, first 5 s of a minute | best cell +0.12 (m, 54-cell scan) | owner is R17 | pointer |
| W-10 | wins | second setup on the same coin after a win, ×1.5 | < 0.1 (+0.05) (mod) | nothing | n is the limit |
| SM-06 | small | pause a coin after a small minus | +0.09 (m) | nothing | coins with ≥ 1 earlier small minus carry Σ +13.84: skipping them costs 0.87 |
| W-02 | wins | far take only on calm coins | +0.08 over the whole ×2 (+0.71 against +0.63; hot coins −0.06) (m, found after the look) | nothing | the far take is not a hot-coin lever |
| ST-A7 | stops | stop exit by a resting limit | ≈ 0.03 (mod) | nothing | the fee is not where the vessel's money is |
| ST-B6 | stops | class the stops by time, loss mode, driver | none (a table) | OI-driver class: `known_at` table not built | 2025's excess class is «BTC up during the trade» (15 of 20) |

### 3.2 T1 — counts of minutes on stored rows (local first, then srv)

Local (PC, seconds): W-20, R22. Everything else reads stored srv files, read-only. «Gate» = the book-versus-tape offset of 37 … 66 bps at the return exits (TK-989 gate b): explain it once and R1, R2, SM-08's passive variant (C_ii) and the book rows become countable.

| id | vessel | rule in one line | counted ceiling (label) | deciding count · where · cost | what it unlocks |
|---|---|---|---|---|---|
| SM-15 (+T4 gauge) | small | switch the loosened return line on and off by a lagged net per touched setup | oracle +7.32 (hold only the 161 runners), A8 as run +2.98 (m); gauge not counted; 27 unseen days −4.79 against the base | split of the 161 runners by control class, stored `a8_l1` and `x_e25_cn` rows, join (sym, ent) · srv · minutes; the gauge itself is a forward read from D0 | whether the A8 money is the runner share or the payoff; same reader as SM-13 / SM-14 |
| R2 (+T2) | size | return exit as a marketable limit capped at the trigger (i) or passive at the bid (ii) | (i) +0.38 … +0.69, (ii) +2.57 … +3.71 never-errs (m); measured A8m − A8 −0.09 | the gate, 30 … 60 min srv, then 3 min engine (B-RETURN) | prices SM-08, W-19, R1; the fill share is the object |
| ST-C5 | stops | liquidation prints as an exit only for the 10 % stop's tail | bound 3.14 (tail of the 10 % stop; K5N 2.19) (m) | join of ten coin-days with the vendor liquidation hours · srv · ≈ 10 min | the one rule aimed at A1's tail; needs vendor files (23 zero + 49 empty hours) |
| SM-14 | small | hold to `rf 0.5` only when the dip below L is under 10 bps, else exit at 0.2 | **+1.53** (m, found after the look; A8 unseen −4.79) | bin gate on stored a8 rows + one cell · srv · minutes | the largest counted money of the small-minuses vessel; needs its own unseen read (forward) |
| ST-B1 (+T4) | stops | skip when another level stands below the broken one | +1.41 · −0.13 (m; money in 2025 only); the 230 skipped trades hold 23 of 46 stops | stop money of those 23 via `nxt` from `short-setup.csv` · srv · ≈ 5 min | then a frozen forward cut (230 … 410 trades) |
| W-04 | wins | split exit of the far part: bank the reversals, keep the continuations | +1.39 above p10k4 (m from the card; thin: 91 % of p10k4's own gain sits in 10 keys) | stored-row model on `/data/tk1055/out/` · srv · ≈ 3 min | whether a split key (≈ 40 lines of Rust) is worth writing |
| R4 | size | split E+Δ − E by exit class, with weights by lot notional | Δ 0.65 … 0.87 at 500 $; size premium 0.84 … 1.33 at 2 500 $ (m) | stored legs `/data/tk989/legs` + `round3.txt` · srv · ≈ 5 min | which class carries Δ → which of R1 – R3, SM-08 … SM-11 can be worth a build; fixes the per-bp scale (D6) |
| R6 | size | depth-sized position, larger k and per-coin caps | Δ vs flat +0.12 … +1.30 at 2 500 – 10 000 $, within MDE (m, replay line P) | re-size arithmetic on `/data/tk984/cap-p1.csv` at k 0.15 / 0.20 / 0.30, redone on E+Δ · srv · ≈ 10 min | «more size at the same cost» |
| R1 (+T3 tape) | size | maker entry: a resting sell limit at E; cancel when price flies into the level | +0.78 … +1.07 (mod; fill share not counted; SM-11 reads +1.19, D6) | the gate, then a through-print count on the tape of the 615 setups · srv · minutes | entry order type; needs a key |
| R7 | size | skip the coin when the bid within 1 % is under 25 k$ | +0.89 K0N / +0.71 K5N on replay line B only (m; B is wrong at the top part) | join of the < 25 k$ bucket to the E+Δ legs · srv · ≈ 5 min | sign and size of the biggest counted fill-vessel skip on the true line |
| W-06 | wins | hold the far part only after a trail win | +0.80 (k6, 132 keys, 36 far stops; m from the stored table) | the same table for k4 from stored p10k4 rows · srv · ≈ 3 min | a key «keep if the base row banked a take» |
| R11 | count / wins | retests of the broken level as extra entries | D03 window +0.79 [+0.05; +1.67] thin; re-sell loops −0.82 … −4.54 (m) | read the stored TK-1042 cells · srv · minutes | pointer to W-08 / SM-14 |
| R22 | size / count | scheduled releases (CPI / NFP / FOMC): skip or half size | proxy (first Friday): +0.22 net, +0.55 never-errs (m) | compile the date list ≈ 10 min + count 1 s · local | the list also feeds R17's forward cell; the half-size form is T5 |
| W-20 | wins | switch the far levers by the monthly supply of long wins | descriptive (not counted) | Spearman of monthly trail-win n against the far take's monthly Δ, 16 points · local · ≈ 2 min | tells whether the thinning of long wins (trail wins per 30 d 14.7 → 9.6 → 4.6 → 2.7) predicts the far take's negative months |
| R23 | count | skip when the stop would be wider than 1.2 NATR or price left the level by > 0.5 % | not counted | NATR at entry from the stored base cells · srv · ≈ 2 min | a cheap gate; the leverage form is T5 |
| W-05 | wins | where the far-stop pool would have taken +5 / +7.5 / +10 % first; p05k4 | pool −6.2 (the far-stop line); share that turns into takes not counted | stored arrays `pass55.json` · srv · 1 … 3 min | decides the cap k for W-04 / W-06 / W-07 |
| W-17 | wins | BTC bounce and liquidation rules on the held far part | not counted (base-trade read −1.68) | the 610 far parts of p10k4 + BTC fires · srv · ≈ 3 min | the one object where H-407 / H-418 can see |
| SM-13 | small | the tight return line `rf 0.1` only in classes with few runners | A7 as a whole −2.36 / −1.54 (m); by bin not counted | R0b table for `a7_l1` · srv stored rows · minutes (same reader as SM-14) | whether the tight line is free where runners are rare |
| R21 | size / count | the stored book windows of the paper bot's trades as the forward depth check | n/a | read `/data/tk939/fwd/w/*.npz` · srv · ≈ 10 min | depth at our own entries; first leg count for R19 (≈ 60 legs from 18 trades) |
| R10 | count | new level families: round numbers, previous-day high / low, session extremes | needs +9 … +14 trades a month for +1.0 pp at +0.07 … +0.11 % a trade (mod) | break events per family per month on the minute bars `/data/bars/m42` · srv · 10 … 20 min | whether a new family exists at the count that equals Δ; then a prereg |

### 3.3 T2 — batches of the engine (param-only cells unless a code key is named)

One engine at a time on srv; each batch is one `--jobs` call over 16 windows (≈ 190 s for 13 cells). Batches, with the rows that share them:

| batch | cells | rows it serves | wall |
|---|---|---|---|
| **B-ENTRY** | `ek` 5 / 10 / 20, `xb` 0.1 / 0.2, `e` 0.15 / 0.35; `mk` 1 / 2; delay 4 / 20 / 50 / 100 ms | SM-01, SM-11, R5 | ≈ 3 … 4 min |
| **B-RETURN** | `xc` 1, `xc 1 xp 1 / 2`; `rm 1` with `rx` 30 / 60 / 100 on the plain base; `c` 0 / 1, `reentry` 1 / 2, cooldown | SM-09, SM-08, W-19, W-09 / SM-17, R2 (after the gate) | ≈ 3 min |
| **B-LADDER** | `t_low` 0.5 / 0.7 / 1.25 / 1.5 / 2 / 2.5, `t_high` 5, `q` 30 / 70 %, a rung at 0.3 %, plateau T 4 … 10 × S 6 … 12 | W-01, SM-16, W-12, W-22 | ≈ 4 min |
| **B-LOT** | one pass with per-lot exit rows, then `w2` 30 / 50 / 70, `e2` 0.15 / 0.3, `e2x` 5 / 10 / 15 bps | ST-A6, SM-02 | ≈ 3 … 5 min |
| **B-STOP** | stuck exit age 30 / 120 s, busy flag, exit line 5 … 10 bps, 10 % stop variants | ST-A2, ST-A3 | ≈ 3 … 5 min |
| **B-KEYS** (code first) | new Rust keys, ≈ 40 … 50 lines each: ladder switch by state, split of the far part, «keep far part after a trail win», maker take, exit delay, return line in NATR | W-03, R3, SM-10, SM-20 (and W-04 / W-06 / R1 when T1 clears them) | key time not counted + 3 min a batch |

| id | vessel | rule in one line | counted ceiling (label) | deciding count · cost | what it unlocks |
|---|---|---|---|---|---|
| SM-01 | small | enter only after the price is D bps below L (confirmation entry) | class counts done: D = 10 skips 113 small minuses, 9 wins, all 42 stops; bound **+5.04** at zero shift cost (mod, unreachable); money not counted | B-ENTRY, 1 … 3 min | **decides the whole cancel arm**: if the later entry (≈ 28 bps lower on 451 trades) eats the bound, a false break is not cancellable by timing; its stop part is every stop row's overlap (O11) |
| ST-A2 | stops | 10 % stop + exit of the stuck short at 60 s on a busy coin, no re-entry | tail it removes 3.14 (K5N 2.19); seen +0.34 / −0.08, with far take +2.43 · +0.42 · +1.33 · +0.16 (m) | B-STOP variants, 3 … 5 min; the deciding input is forward (one missed tail = 0.3 … 0.6 pp) | caps A1's tail at a price; drawdown 8.0 → 4.2 %, minus months 4 → 1 |
| ST-A3 | stops | stuck exit at the 2.5 % stop: age, exit line, busy flag | −0.20 now; exit-line lead ≤ +0.2; never-errs 2.41 (m) | B-STOP, 3 … 5 min | the stop line → ≈ 0 at ≈ 0 money (O8) |
| W-22 | wins | the 2026 plateau T 4 … 10 × S 6 … 12 as an engine stage | map only (E +0.6 … +1.8 % a trade in 2026); engine neighbours S 4 / 6 / 8 × M 2: +1.45 / +2.08 / +1.88 (m) | B-LADDER, one batch | the single-lot lead of 2026 |
| SM-09 | small | return trigger needs the opposite-side print (`xc`), exit price known at arrival (`xp`) | +0.33 … +1.24 if the 2.2 … 8.3 bps after the trigger are recovered (mod, sign mixed) | B-RETURN, 1 … 3 min | the spike filter; same bps pool as SM-10 and R2 (O2) |
| SM-10 | small | speed of our exit order after the trigger print | +0.149 per bp, +0.33 … +1.24 at 2.2 … 8.3 bps (mod) | no exit-delay key exists: a code key + one batch (B-KEYS); or real legs (R19) | the engine fills an exit at the trigger print: the one place it is certainly optimistic |
| SM-11 | small | entry-leg price: resting limit (`mk` 1 / 2) and a chase window | +1.19 maker all-fill (mod, D6); +0.149 per bp on the 239 | B-ENTRY, 1 … 3 min; the chase needs a code key | with R1: whether a resting entry pays |
| W-03 | wins | ladder scale by the market state known at the entry | +1.12 / +0.97 never-errs hindsight against +0.63 / +0.54 always (m); the day-level state flips | one Rust key (≈ 40 lines) + one batch (B-KEYS) | low rank: the sign of a month is not known at its start |
| W-01 | wins | near continuation: `t_low` 1.25 / 1.5 / 2 / 2.5 × `t_high` 5, share q | the stored cell (2;5) **+0.77 K0N / +0.68 K5N** (m); the titration not counted | B-LADDER, ≈ 190 s | owner of O9; the near end carries more than the whole ×2 ladder |
| W-12 | wins / small | one extra rung at 0.3 % | gross pool +0.72 hindsight (115 small minuses had life MFE ≥ 0.3 %) (m); net not counted | B-LADDER, 2 … 4 cells | same axis |
| ST-A6 | stops | lot 2 carries a third of the stop money (8 of 42 stops hold 21.70 of 65.31 %) | +0.68 K0N / +0.43 K5N (mod: half of the two-lot loss) | B-LOT per-lot pass, 1 … 2 min (check first whether the stored rows carry a per-lot field, 1 min) | a rule on when lot 2 is added, or a thinner common stop `l2s` |
| SM-08 | small | return exit as a resting limit (`rm 1`, `rx` 30 / 60 / 100) | +0.31 never-errs (all 441 exits +0.58) (mod); measured A8m − A8 −0.09 [−0.20; +0.01] | B-RETURN on the plain base, 1 … 3 min; the passive variant C_ii needs the gate and the coordinator's word | the fee saving +0.12 against the give-ups −0.20 / −0.14 |
| W-19 | wins | maker exit on the 202 `rt` wins | +0.27 gross / +0.58 on all 441 (mod); real ≈ 0 by H-229 | the same cell as SM-08 | O2 |
| R5 | size | delay curve on the 62 entries in second 0 … 1 of a minute | integrity row; skipping them −0.36 (never-errs +0.37) (m) | one engine pass at 4 / 20 / 50 / 100 ms, B-ENTRY, ≈ 3 min | whether the base's best part is an artefact of the 4 ms fill |
| W-08 | wins | re-sell on the return to the broken level, fixed and event-driven | ≤ +0.22 at the touch lines (≤ 3 ms), −0.3 … −0.7 at reachable latency (mod); 12 of 15 months negative at 1 s | TK-1056's registered cells (547 counter), one `--jobs` pass; the latency probe is a signed `order/test` round trip (T5: needs credentials) | the owner's «пружинка»: out of reach from srv (0.23 s) |
| R3 | size | the far take as a maker limit | ≈ +0.1 … +0.2, upper bound (m) | ≈ 50 lines of Rust + 3.2 min | order type of the take |
| SM-16 | small | a first take nearer than 1.0 NATR (`t_low` 0.5 / 0.7, `q` 30 / 70 %) | 115 of 239 small minuses touch 30 bps (m); money not counted (a whole-position replay +0.86 … +3.3 is discarded as overstated) | B-LADDER, 1 … 3 min | the other end of W-01's axis |
| SM-02 | small | lot 2 behind the break (`e2x`), its share `w2`, a nearer `e2` | old base: lot 2 = 76 … 83 % of the small-loss money (m, $); current base not counted | the same pass + 8 cells, B-LOT, 1 … 3 min | the opposite directions H-240 left untried |
| SM-20 | small | the return line in the coin's volatility (NATR), not in percent | not counted (small : win 0.83 on the quiet third, 0.57 on the busy third) | code key + cells 0.3 / 0.5 / 0.7 NATR (B-KEYS) | per-coin line |

### 3.4 T3 — one shared pass serves several rows

Four passes, each built once (the extractors reuse `tools/p42/tk994/event_touch.py`, the TK-995 and TK-1028 readers, TK-996's book extractor; the writing time is not counted). Each row then costs its own reader of minutes («догадка»).

| pass | what it writes once | rows that share it | cost of the pass |
|---|---|---|---|
| **P-PATH** (tick store, 639 K0N first-come trades + 24 unseen) | per trade: 1-s last-price path from entry to +24 h, 5-min / 30-min / 1-h bar closes since the entry with ATR(14), BTC 1-min path, print rate and side split per second, raw 24-h extremes | **12 rows:** ST-C1, ST-C2, ST-C3, ST-C6, ST-A5, SM-18, SM-19, W-07, W-11, W-14, W-15 (tape form), W-18 | ≈ 9 … 15 min (the TK-1028 style read took 544 s for 626 rows) |
| **P-SIG** (phase-1 dump with `--sig-cache`) | per signal: stage flags (raw → nc24 → night → H3 → busy), `nxt` and its distance, level kind, refused-by-busy flag, hour | **5 rows:** R12, R13, W-13, W-16 (step 1), SM-05 (labels, after SM-01); also ST-B1 (T1) and R10 (T1) read it | ≈ 5 … 9 min |
| **P-BOOK** (vendor L2: 43 coin-days / 241 valid trades of TK-996 + the 24 unseen trades' hours) | the book at the fill, in the seconds after it, at the stop, at the first rungs | **3 rows:** ST-A4, ST-C4, SM-03; later the book steps of W-15, W-16, W-18, R1 / R2 | 1 … 2 h (15 … 19 GB) |
| **P-MARK** (public 1-min mark klines + the 1-Hz vendor mark) | mark minus level in bps at the signal; mark crossing the stop level | **2 rows:** SM-04, ST-C3 (second step) | 30 … 60 min |

| id | vessel | rule in one line | counted ceiling (label) | deciding count · cost | what it unlocks |
|---|---|---|---|---|---|
| ST-C1 · P-PATH | stops | cover at the first closed 5 / 30 / 60-min bar if it is not ≥ d ATR(14) below L | reach counted: +3.44 (5 min) / **+1.70 (30 min)** / +0.97 (1 h) never-errs; false-fire cost up to −3.23 / −0.91 / −0.29 (m) | P&L of the cover on the 222 / 79 / 43 touched trades · ≈ 15 min | the largest counted reach of the in-the-moment stop rules; twin: price ≥ X bps above entry at the bar close |
| ST-A4 · P-BOOK | stops | the book at the stalled approach, new definitions fixed in advance | line cut +1.8 … +3.4 never-errs; N not counted; pre-registered Def A −0.41, Def B −0.23 (m) | re-extract 43 coin-days (15 … 19 GB) · 1 … 2 h; 4 … 6 definitions read at N ≥ 24 and recall ≥ ½ in both years | the book-conditioned trigger the price twin cannot copy |
| ST-A5 · P-PATH | stops | tape absorption / the sell tape dies as the exit trigger, narrower definitions in the coin's units | never-errs ≈ +2.2; measured E1 −1.31, E2 −0.94, E3 +0.13 (m) | reader on stored ticks (`event_touch.py`) · 20 … 30 min; plus the opposite action (hold while the tape lives) | owner of O7 |
| ST-C2 · P-PATH | stops | BTC bounces off its low while the alt short is open → tighten the stop (not cover) | **2.21** never-errs at X = 10 bps (22 of 42 stops; fire cost 1.58); the cover form measured −1.68 (m) | reader on the TK-1045 fire list + ticks · ≈ 30 min; BTC at entry (H-410) 5 min | untried tighten form; owner of O5 |
| SM-05 · P-SIG | small | exit-free labels on every raw break and a model | oracle +1.84 (K0N) / +1.52; a skip pays only at ≥ 78 of 100 | label all raw breaks 28.06.2025 – 04.12.2026, walk-forward, plant / shuffle gates · hours | only if SM-01 says false breaks are separable by price |
| ST-C3 · P-PATH + P-MARK | stops | a stop that survives a one-print wick; trigger on mark price | ≤ +0.64 by construction (7 stops live under 5 min, Σ −10.25 %) (m) | does price return through the stop level within 3 / 10 / 30 s on the 46 stop exits · ≈ 10 min; does the 1-Hz mark cross it · ≈ 15 min | exchange order option to confirm in the docs |
| R13 · P-SIG | count | hours: the hole at 23:00, the pile at 04:00, hour 22, the night window | hour 22 skip +0.48 (never-errs +0.60) (m, found after the look); hole +0.10 (mod) | signals per hour at the K0 stage (no night skip) · ≈ 5 min | integrity of every hour cell; does the engine do something at 19:00 … 20:00 UTC |
| SM-03 · P-BOOK | small | skip when a buy wall ≥ 20 000 $ stands within 10 bps under L at our fill | **+0.40** (m, lead after 6 looks: 2025 +0.65 / 2026 +0.28; small minuses 57 of 100 against 35) | vendor L2 for the 24 unseen trades · 20 … 40 min | the one counted book lead; live: no depth store |
| ST-C4 · P-BOOK | stops | the stop placed behind a standing ask wall or at structure | not counted | shares the extraction with ST-A4 · 0 extra | — |
| R12 · P-SIG | count | where the trades go: signals per month by filter stage | not counted; trades per 100 coins 7.7 → 4.0 while the list grew 390 → 537 | `--sig-cache` sidecar · ≈ 5 min | the cause of the halved count per coin |
| W-16 · P-SIG | wins | take by what stands below: next level, a bid wall, a gap | not counted | distance to `nxt` at entry for the 615 · ≈ 5 min (step 1); book step 2 only if step 1 separates | with ST-B1 |
| W-13 · P-SIG | wins / count | the busy gate: signals refused while a position is open | 112 refused = 727 − 615, +18 % setups; outcome not counted | one phase-1 dump with `--sig-cache`, a pass over the refused rows · ≈ 9 min | a parallel place is a leverage row (T5) |
| W-07 · P-PATH | wins | trail by structure or bar close on the held far part | not counted; the +4R take gives up 76 continuations −1.39 | far-part path after the +10 % touch · ≈ 9 min | replaces a fixed cap |
| W-18 · P-PATH | wins | the state at +60 / +180 s picks the ladder | not counted (the 132 trail wins carry 80 % of the wins money) | price-progress split of the 615 · ≈ 9 min | when to hold and when to take |
| W-11 · P-PATH | wins | the second lot in profit after the first bounce is sold back | not counted | base trades with a bounce after +1R · ≈ 9 min | at position = deposit an add is leverage unless it is a rebalance |
| W-14 · P-PATH | wins | cover a third at a climax candle | not counted (wins with 24-h MFE ≥ 20 %: 12.6 %) | climax candles after entry · ≈ 9 min | — |
| W-15 · P-PATH (+P-BOOK) | wins | take when the new low is absorbed or the sell tape dies | not counted (56 % of wins fall ≥ 8 % in 24 h) | 1-min impulses ≥ 7 % after entry · ≈ 9 min; book form only if the tape form beats its twin | same detector as ST-A5 |
| SM-19 · P-PATH | small | setup classes by the compression of the base before the break | not counted; the 24-h range proxies are flat | 30-min bars compression for the 615 · 15 … 30 min | small / runner split by class |
| SM-18 · P-PATH | small | tape burst in the 200 ms after the return trigger: exit on a burst, wait on a spike | not counted; nearest TK-1052 H1 −1.05 | stored ticks of the 441 exits · 20 … 40 min | sibling of SM-09 with a richer tape read |
| SM-04 · P-MARK | small | skip when the mark price is still above L while the tape prints below it | not counted (owner 09.12 «пока это отложим») | public mark klines for ≈ 290 coins × 470 days + join · 30 … 60 min | a thin-print filter |
| ST-C6 · P-PATH | stops | the situational stop: context (≥ 10 % above the 24-h low) × speed (1-s close ≥ 3 NATR above entry within 10 min) | not counted (old base Δ 0.00 / +20.60 $; found among 90 settings) | rewrite of the 2026-11-30 definition on 615 trades · ≈ 40 min | the owner's «ситуационный» |

### 3.5 T4 — forward only (free in compute, paid in time)

| id | vessel | rule in one line | counted ceiling (label) | what decides it · wait | what it unlocks |
|---|---|---|---|---|---|
| ST-A1 | stops | the wide insurance stop S 4 … 10 % instead of 2.5 % | seen +1.06 … +1.42 K0N (S 6 +1.42 [+0.23; +2.53], S 10 +1.06 [−0.60; +2.66]), K5N +0.89 / +0.91; saved − crossed on the 42 setups +1.51 / +1.21 (m); break-even 2.2 RIVER-type tails in 16 months | forward days only, ≈ 39 trades a month, 230 … 410 trades = 6 … 11 months; **freeze S, M, metric in the Chronicle first** | the one lever that gives the K0N engine gap on seen data; its tail premium is the owner's (§5) |
| W-21 | wins | the frozen far-part cells p10k4, p10h0, p10k6, p05k6 | = W-04 on unseen days | per-touch take line ≈ 2.4 months (≥ 20 takes), money against the base ≈ 4 … 5 months, the take's own increment ≈ 19 months (TK-1055 critic's model); the feed: collectors are stopped → daily D-1 public files 7.6 … 31.7 h late, or the owner's restart (T5) | the one clean check of the far part |
| R17 | count | calendar cells: Friday ∪ hour 22, first Friday, funding clock, sessions | **+0.68** (Friday ∪ hour 22, 131 trades, 15 stops, −11.10 %), the largest counted skip of the size / count part (m, found after the look) | forward cells on days not yet seen, ≥ 8 more months; the list ≈ 10 min | owner of O4 |
| ST-B2 | stops | skip after the coin fell > 3.3 % in the hour | +0.42 · +0.34 (m; never-errs ≈ 1.9; scan luck 16 … 47 of 100) | forward with the cut fixed in advance, 230 … 410 trades | the only skip kind positive in both years on the base line |
| R20 | size / count | the register of frozen forward cells (H-306, H-372, H-373, H-371, H-409) from D0 = 14.12.2026 | n/a | one label at ≥ 120 days and ≥ 150 setups: 13.04.2027 at the earliest; TK-939 flags 0 of 8 hits at 07.12; the state of `p42-fwdcombo939.timer` / `p42-shadow962.timer` at 15.12 was not checked | owner of O16 |

### 3.6 T5 — the owner's word first

| id | vessel | rule in one line | counted ceiling (label) | what is his · the count behind it | what it unlocks |
|---|---|---|---|---|---|
| SM-12 | small | the fee tier: maker / taker line of the account | toll to zero +1.24 K0N / +1.03 K5N (a scale, mod); +0.09 per 10 % of the fee | an account decision | the scale of every order-type row |
| ST-B7 | stops / size | coins that moved ≥ 35 % in 24 h (a third of the trades): skip the calm or size ×1.5 the wide | skip −1.03 · −0.50 (K5N −1.72 · −1.64); size ×1.5 **+1.02 · +1.02** (a position above the deposit = leverage, `В-274`); calm at ½ −0.50 · −0.25 (m, ≈ 52 looks) | leverage / cut; forward with the 35 % cut fixed | the hot third = 42 % of wins Σ, 70 % of the net |
| R8 | size | size transfer under a fixed exposure budget (×0.5 / ×1 / ×1.5), the S4 tilt, H-306 | S4 tilt +0.55 [−0.06; +1.14] (2025 +1.58 / 2026 +0.08); ×1.5 on the riskiest fifth +0.79 but the uniform scale at the same exposure +0.59: excess +0.20 (m) | leverage and cuts (O15); derived cells local ≈ 10 min per sign once allowed | selection value separate from exposure |
| R18 | size | calm coins at half size | −0.19 (m, seen once): +2.96 against +3.15, drawdown 5.5 against 8.0 %, 56 days to a new high against 49 | a cut below the deposit; one `--jobs` pass ≈ 4 min | steadier months by size |
| R19 | size | a pilot of real fills at the base size | n/a (a measurement): K0N 2 500 $ rung gap 0.74 pp = 1.1 … 1.5 bps a leg → 55 … 110 legs = 17 … 34 trades = 0.5 … 0.9 month; K5N rung gap 0.10 … 0.15 pp = 0.2 bps a leg → 1 700 … 2 100 legs (not reachable) | real orders, an API key (a variable name only), real money | places the level inside E+Δ … E; the only decider of R1 – R4 |

### 3.7 Waves — how the T1 – T3 work packs into executors

Up to 4 executors in parallel per wave; the shared passes are built and run once (in Wave 1, so Wave 2 reads them). One engine at a time on srv: the engine batches sit in one executor and run back to back; the passes read the tick store inside the engine's idle share (0.47, TK-1055) — if the coordinator sees contention, pass 1D starts after batch B-LADDER. Wall times are the sums of the parts' own minutes («догадка», not a measurement). Every row of T1 – T3 stands in exactly one executor below (60 rows; checked in appendix A).

| wave | executor | rows and work | shared pass done once | wall (g) |
|---|---|---|---|---|
| **0** (no compute) | coordinator | critic reads this plan; register the `NEW` rows (`chron.py hyp add`); freeze the T4 cells in the Chronicle (ST-A1 with S, M, metric; R17; ST-B1 / ST-B2 cuts; W-21; the SM-15 gauge) from D0 = 14.12.2026 on the owner's word; **Q0** the K versus T join (1 min) | — | minutes |
| **1** | **1A** stored rows, far part and return line | W-05, W-04, W-06, W-17, SM-13, SM-14, SM-15 (split of the 161 runners), W-20 (local), ST-B1 (stop money via `nxt`), ST-C5 (liquidation join) | the stored a8 / a7 reader (SM-13 / 14 / 15) and the far-part reader (W-04 / 05 / 06 / 17) | 45 … 60 min |
| | **1B** legs, depth, fill line | Q0, R4, R7, R6, R21, R23, R11, and the **gate** (book versus tape offset at the return trigger) that opens R1 and R2 | the legs reader (`/data/tk989/legs`, `/data/tk984/cap-p1.csv`) shared by R4 / R6 / R7 | 1.5 h |
| | **1C** the engine | B-ENTRY → B-RETURN → B-LADDER → B-LOT → B-STOP: SM-01, SM-11, R5, SM-09, SM-08, W-19, W-09, W-01, SM-16, W-12, W-22, ST-A6, SM-02, ST-A2, ST-A3 | the batches themselves (one `--jobs` call each) | 20 … 30 min of engine |
| | **1D** build and run the passes | P-PATH (tick store, 639 + 24 trades) and P-SIG (`--sig-cache` dump) | **P-PATH, P-SIG** | 15 … 25 min of pass + the build |
| **2** | **2A** stop readers on P-PATH | ST-C1, ST-C2, ST-C3 (with the 1-Hz mark part), ST-C6, ST-A5 | — | 1 … 1.5 h |
| | **2B** wins and small-minus readers on P-PATH | W-07, W-11, W-14, W-15 (tape form), W-18, SM-18, SM-19, and R1's through-print count | — | 1 h |
| | **2C** signal readers on P-SIG | R12, R13, W-13, W-16 (step 1), R10 (minute bars), SM-05 only if SM-01 showed that false breaks separate by price | — | 45 min |
| | **2D** marks, lists, engine round 2 | SM-04 (**P-MARK**), R22 (list), R2 (3 min after the gate), W-08 (TK-1056 cells, one pass) | **P-MARK** | 1 h |
| **3** | **3A** the book | **P-BOOK**: ST-A4, ST-C4, SM-03; the book steps of W-15 / W-16 / W-18 / R1 only for rows whose price-only twin separated in Wave 2 | **P-BOOK** | 1 … 2 h |
| | **3B** keys | Rust keys for rows cleared in Waves 1 – 2 (W-04 split, W-06 keep-after-trail-win, W-03 ladder switch, R3 maker take, SM-10 exit delay, SM-20 NATR, R1 maker entry), then one batch each | — | key time + 3 min a batch |
| | **3C** engine: survivors and overlaps | cells for the rules whose reader beat its twin; the overlap cells the parts never ran: (2;5) × S 6 %, SM-14 × far take, stuck exit × (2;5), `fu` × S 6 % | — | 30 min |
| | **3D** (optional) the sum read | re-read §4 with the new numbers; register forward cells for the survivors | — | planning |

**What each wave decides**

- **Wave 0:** which object is the base (K or T) and whether the 628-row join closes D1; which cells are frozen forward and with what metric — the slowest rows (ST-A1 6 … 11 months, R20 first label 13.04.2027) start their clock here and not later.
- **Wave 1:** (i) the cancel arm — SM-01 says whether the later entry eats the +5.04 bound; (ii) the exit-leg family — where Δ sits by class (R4), whether the offset gate is explained, and the engine cells of the order types (SM-08, SM-09, W-19), so R1 / R2 / SM-10 become priced or stay unpriced; (iii) the far part — whether W-04's +1.39 and W-06's +0.80 stand outside the 10 keys (W-05 first); (iv) the near-end axis (W-01 / SM-16 / W-12 / W-22): a plateau or a spike; (v) lot 2 (ST-A6 / SM-02); (vi) the stuck-exit variants (ST-A2 / ST-A3); (vii) SM-14 / SM-15 by bin: runner share or payoff; (viii) the depth gate sign on E+Δ (R7) and the larger k (R6); (ix) ST-B1's stop money and ST-C5 on the tail.
- **Wave 2:** which in-the-moment rules beat the price-alone twin on the 615 paths (bar-close cover, BTC tighten, wick, tape detectors, climax, stalled state); where the count goes (R12 / R13) and whether new level families exist at +9 … +14 trades a month (R10); the mark rows; the gate-unlocked fill rows (R2 engine, R1 through-print); the fixed re-sell cells (W-08).
- **Wave 3:** the book-conditioned rows' N and recall (ST-A4 needs N ≥ 24 at recall ≥ ½ in both years); which keys are worth their Rust; the pair overlaps §4 could not count; which survivors become forward cells and a new gap table.

## 4. Sum scenarios

The gap is the target of a **sum** of levers, never of one row (RULEBOOK §1); the four parts say it for their own vessel (stops 3 … 39 % of the stop line, small minuses at most +0.6 … +1.2 by price alone, wins 9 … 18 % of the wins gross, size + count Δ back plus about one trade a month on K5N).

### 4.1 The four gaps and the pieces with a counted number

| gap (pp a month at 500 $) | K0N + e | K5N + e |
|---|---|---|
| to the next rung 4, on E (object K) | **0.85** (0.95 / 0.80) | **0.15** |
| to 4, on E+Δ «at most» (key-object arithmetic; T's own in brackets) | 1.66 / 1.67 (1.45 / 1.62) | 0.80 / 0.88 (0.80 / 0.83) |

| piece | K0N | K5N | what it rests on | tail or price | unseen 27 days, K0N (Δ against the base −5.36) |
|---|---|---|---|---|---|
| stop 6 % alone (ST-A1) | +1.42 [+0.23; +2.53] | +0.89 [−0.14; +1.83] | m, best of 12 (after the look) | 14 hard stops; RIVER −6.09 | −7.78 (−2.41) |
| stop 10 % alone (ST-A1) | +1.06 [−0.60; +2.66] | +0.91 | m | 9 hard stops −50.20 %, worst −10.15 %; drawdown 8.0 → 10.3 % | −13.88 (−8.52) |
| stop 4 % alone | +0.77 | +0.31 | m | 25 hard stops | −5.25 (+0.12) |
| far take ×2 alone (W-01 family) | +0.63 [0.00; +1.38] | +0.54 [−0.02; +1.22] | m | 80 wins become small minuses | −7.16 (−1.80) |
| near end (2;5) (W-01) | +0.77 | +0.68 | m, weighted 5 / 11 of the four period values | as the far take family | not read |
| stop 6 % + far ×2 | **+2.08** [+0.78; +3.39] | +1.44 [+0.28; +2.56] | m, TK-1024 lead cell | tail + small minuses +91 | −9.59 (−4.23) |
| stop 10 % + far ×2 (the ledger stop) | **+1.72** | +1.45 | m | 9 hard stops | −15.70 (−10.33) |
| stop 10 % + stuck exit (ST-A2) | +0.34 [−0.63; +1.35] | −0.08 [−0.98; +0.85] | m | win rate 54 → 46 % | −12.57 (−7.21) |
| hot-coin skip `fu` (O19) | **+0.70** | — (line change) | m; bank «не ясно», owner pending | 87 trades fewer (615 → 528), stops 42 → 32 | K5N −1.03 against K0N −5.36 (derived) |
| shallow-dip hold (SM-14) | +1.53 | not read | m, found after the look; A8 pooled +2.98 | A8 on the unseen days −4.79 against the base | bin read: needs its own unseen days |
| far part p10k4 (W-04 family) | +2.22 [+0.83; +3.55] (610 keys) | not read | m; own gain +1.10, 91 % in 10 keys | far stops −6.2 pp; hole 2025-08 −3.51 | the 27 days went against the stop-side cells |
| Δ back (E+Δ → E) | +0.71 / +0.87 | +0.65 / +0.73 | m (the difference of the two lines) | not a lever: the first term of the E+Δ gap | not counted |
| R2 (i) marketable limit at the trigger | +0.38 … +0.69 | +0.38 … +0.57 | m never-errs | the fill share is the object | not counted |
| R1 maker entry / SM-11 | +0.78 … +1.07 / +1.19 | same order | mod, fill share not counted (D6) | adverse selection takes the fastest wins first | not counted |
| calendar Friday ∪ hour 22 (R17) | +0.68 | same signs | m, found after the look; scan luck 8.8 … 22 of 100 | 51 + 11 wins removed with the stops | forward only |
| new level families (R10) | +1.0 needs +9 … +14 trades a month | +1.0 needs ≈ +9 | mod | the family's own stops | not counted |

### 4.2 Which sets reach which gap

Additivity, as counted: stop × far take is additive in the stored cells (K0N 6 %: 1.42 + 0.63 = 2.05 against the cell +2.08; 10 %: 1.06 + 0.63 = 1.69 against +1.72; K5N 0.89 + 0.54 = 1.43 against +1.44 and 0.91 + 0.54 = 1.45 against +1.45). The near end (2;5) sits **inside** the ×2 ladder (+0.77 against the whole +0.63): replaced, not added. The stuck exit **subtracts** from the same stop (A2 − A1 = −0.7 K0N / −1.0 K5N). No set of stop rows can take more than the line (4.08 / 3.04); no set of small-minus rows more than 1.84 / 1.52; SM-01 holds the whole stop line (O11). Every other pair: **overlap not counted**.

| set | levers | sum (pp a month, seen) | K5N gap on E (0.15) | K5N gap on E+Δ (0.80 / 0.88) | K0N gap on E (0.85) | K0N gap on E+Δ (1.66) | overlap | rests on |
|---|---|---|---|---|---|---|---|---|
| **S1 one stop lever** | stop 6 % alone | K0N +1.42, K5N +0.89 | closes (+0.74 spare; interval includes 0) | closes by +0.09 / +0.01 | closes (+0.57; lower end +0.23 does not) | short by 0.24 | n/a | seen, after the look, tail |
| **S2 stop + ladder** | stop 6 % + far ×2 (the lead cell) | K0N +2.08, K5N +1.44 | closes | closes by +0.64 / +0.56 | closes (+1.23) | closes by +0.42 | counted in the cell (additive) | seen; unseen −4.23 against the base |
| **S3 one wins lever** | near end (2;5) | K0N +0.77, K5N +0.68 | closes (4.5×) | short by 0.12 / 0.20 | short by 0.08 | short by 0.89 | n/a | seen, after the look (block flagged) |
| **S4 line + one** | `fu` + a stop or ladder lever | K0N → K5N +0.70, then +0.54 … +0.91 (K5N cells) = +1.24 … +1.61 against the K0N base | n/a (is K5N) | K5N + S 6 %: +0.89 above K5N | closes (+0.39 … +0.76) | short by 0.05 … 0.42 | counted in the K5N cells | seen; owner's word on `fu` |
| **S5 cancel arm** | SM-14 (+1.53), ST-C1 reach, SM-03 (+0.40), SM-01 (money not counted) | SM-14 alone K0N +1.53 (after the look) | n/a | n/a | SM-14 closes (+0.68) | short by 0.13 | **not counted** (SM-01 holds the stop line; SM-14 and the far take share wins) | seen; A8 unseen −4.79; SM-01 / ST-C1 money not counted |
| **S6 fill first** | R4 → R2 (i) / R1 / SM-11 on the exit and entry legs | Δ back +0.65 … +0.87; R2 (i) +0.38 … +0.69 is a share of it (O2) | — | Δ back + any lever ≥ 0.15 | — | Δ back + any set that closes 0.85 | R2 inside Δ; R1 / SM-11 partly (entry part of Δ −0.2 … −0.7 bps) | mod; decided by R19 (T5) |
| **S7 count first** | R10 / R12 / R13: new families, hour hole +0.10 | +1.0 needs +9 … +14 trades a month (mod) | +1 trade a month closes | — | needs +9 … +11 | — | per-trade value is the base's (assumption) | mod |
| **S8 the sum of everything counted** | S2 + SM-14 + R17 + Δ back | arithmetic upper edge: K0N 2.08 + 1.53 + 0.68 + 0.79 = 5.1 | — | — | far above | far above | **not counted**: the pieces share wins, the same 441 exits, the same stops | not a result |

Reading by line:

- **K5N (gap 0.15 on E).** One seen lever closes it on E (S1 or S3); on E+Δ the gap is Δ itself (0.65 / 0.73) plus 0.15 / 0.10, so the Δ back (S6, decided by the pilot) plus any single lever closes it, or S2 alone. The line's rung call is inside the ±1.1 pp fill uncertainty and inside the divisor choice (§0).
- **K0N (gap 0.85 on E).** One seen lever closes it with a tail (S1, SM-14) or with the line change (S4); on E+Δ it needs S2 or S4 plus the fill, i.e. **two vessels**. By price alone the small-minuses vessel can give at most +0.6 … +1.2 (small-minuses part §4.2), so it carries the rung only through counts and conversions (SM-01, SM-14).
- **What is seen-only:** every number in 4.1 (16 buckets, found on these data, S 6 % best of 12, the (2;5) block, SM-14's bins, R17's cells); the 27 unseen days are used up and **all the stop-side sets are below the base there** (RIVERUSDT, one trade, −10.15 % at S 10, −6.09 at S 6); forward days exist for none. **Model-only:** R1, SM-11, SM-01's bound, R10, R2 (ii). **Forward-only:** ST-A1's tail premium, ST-B2, R17, W-21.

### 4.3 The smallest, the steadiest and the largest set, month by month (В-313)

Counted here from `kb/task/TK-1024/data/monthly.md` (both lines, 9 cells × 16 months) and `kb/task/TK-999/data/report.json` (stuck-exit cells); % of the deposit; the set is the cell. «Smallest» = the fewest levers that close the E gap; «steadiest» = fewest negative months, smallest worst month and spread; «largest» = the biggest seen sum. All seen, found after the look.

K0N + e (gap on E 0.85):

| month | base | **smallest:** stop 6 % alone | **steadiest by spread:** stop 10 % + stuck exit | **largest:** stop 6 % + far ×2 | stop 10 % + far ×2 |
|---|---|---|---|---|---|
| 2025-08 | −2.14 | +2.22 | +0.97 | +2.35 | +0.37 |
| 2025-09 | −0.22 | +0.81 | +0.16 | +1.85 | +2.24 |
| 2025-10 | −0.01 | +5.04 | +2.41 | +4.90 | +4.95 |
| 2025-11 | +10.46 | +8.05 | +10.81 | +13.91 | +9.86 |
| 2025-12 | +7.16 | +9.67 | +7.18 | +9.35 | +9.35 |
| 2026-01 | +5.22 | +4.31 | +6.16 | +7.60 | +3.57 |
| 2026-02 | +4.28 | +8.06 | +4.13 | +9.16 | +9.16 |
| 2026-03 | +1.36 | +0.74 | +1.48 | +0.19 | −1.74 |
| 2026-04 | +3.58 | +9.41 | +3.18 | +8.84 | +8.84 |
| 2026-05 | +8.48 | +7.66 | +4.67 | +11.33 | +14.57 |
| 2026-06 | −0.12 | −1.32 | +3.45 | −0.14 | +4.05 |
| 2026-07 | +1.87 | +6.14 | +4.11 | +4.04 | +4.04 |
| 2026-08 | +1.90 | +1.14 | +2.18 | +3.02 | +1.31 |
| 2026-09 | +5.30 | +6.71 | +2.57 | +4.59 | +4.59 |
| 2026-10 | +0.04 | +1.27 | −0.44 | +0.49 | +0.49 |
| 2026-11 (13 d) | +3.30 | +3.30 | +2.87 | +2.35 | +2.35 |
| **pp a month (Σ ÷ 16)** | 3.15 | 4.58 | 3.49 | 5.24 | 4.88 |
| months below 0 | 4 | 1 | 1 | 1 | 1 |
| months at or above 3 / 4 | 8 / 6 | 10 / 9 | 8 / 6 | 10 / 9 | 10 / 9 |
| worst · best month | −2.14 · +10.46 | −1.32 · +9.67 | −0.44 · +10.81 | −0.14 · +13.91 | −1.74 · +14.57 |
| spread (population sd of the 16 months) | 3.39 | 3.39 | **2.71** | 4.15 | 4.22 |
| 27 unseen days (24 trades) | −5.36 | −7.78 | −12.57 | −9.59 | −15.70 |
| hard stops in 16 months | 42 | 14 | 0 (130 stuck exits) | 14 | 9 |

K5N + e (gap on E 0.15):

| month | base | **smallest:** stop 6 % alone | far ×2 alone | **steadiest by spread:** stop 10 % + stuck exit | **largest:** stop 6 % + far ×2 |
|---|---|---|---|---|---|
| 2025-08 | −1.96 | +0.60 | −1.38 | −0.12 | +1.04 |
| 2025-09 | +5.16 | +4.88 | +6.16 | +4.13 | +5.84 |
| 2025-10 | +0.03 | +5.18 | −0.01 | +2.72 | +5.06 |
| 2025-11 | +10.38 | +7.97 | +12.64 | +10.73 | +10.23 |
| 2025-12 | +5.61 | +8.12 | +5.06 | +6.08 | +7.46 |
| 2026-01 | +6.37 | +7.11 | +9.36 | +7.07 | +10.60 |
| 2026-02 | +3.36 | +7.14 | +4.60 | +3.52 | +8.24 |
| 2026-03 | +3.00 | +4.25 | +2.58 | +3.10 | +3.83 |
| 2026-04 | +4.09 | +7.20 | +2.89 | +2.46 | +6.00 |
| 2026-05 | +8.31 | +7.49 | +12.35 | +5.45 | +11.53 |
| 2026-06 | +1.15 | −2.27 | +2.43 | +3.17 | −1.00 |
| 2026-07 | +3.29 | +5.92 | +1.71 | +3.89 | +4.35 |
| 2026-08 | +3.81 | +2.06 | +5.91 | +3.41 | +4.16 |
| 2026-09 | +6.95 | +6.95 | +5.45 | +3.61 | +5.45 |
| 2026-10 | −1.26 | −0.03 | −1.80 | −1.74 | −0.58 |
| 2026-11 (13 d) | +3.30 | +3.30 | +2.35 | +2.87 | +2.35 |
| **pp a month (Σ ÷ 16)** | 3.85 | 4.74 | 4.39 | 3.77 | 5.28 |
| months below 0 | 2 | 2 | 3 | 2 | 2 |
| months at or above 3 / 4 | 12 / 7 | 12 / 11 | 8 / 8 | 11 / 5 | 12 / 11 |
| worst · best month | −1.96 · +10.38 | −2.27 · +8.12 | −1.80 · +12.64 | −1.74 · +10.73 | −1.00 · +11.53 |
| spread (sd) | 3.23 | 3.08 | 4.14 | **2.71** | 3.63 |
| hard stops in 16 months | 32 | 11 | 32 | 0 (110 stuck exits) | 11 |

Reading (counts, no averages): on K0N the stop cells cut the negative months from 4 to 1 and lift the months at or above 3 % from 8 to 10; the exit sets (steadiest by spread) cut the spread 3.39 → 2.71 and the drawdown 8.0 → 4.2 % but leave the money at +0.34 above the base — **steady and below the gap**. On K5N the far take alone makes the months *less* steady (3 negative months against 2, months at or above 3 % from 12 to 8, spread 3.23 → 4.14) while it adds +0.54; the stop cells add money and keep 2 negative months (base: 2025-08 and 2026-10; stop 6 % alone and with far ×2: 2026-06 and 2026-10; stop 10 % + stuck exit: 2025-08 and 2026-10). Steadiest on sign among the other stored K5N cells: stop 4 % alone (2 negative, worst −0.51, spread 2.84, +0.31) and stop 4 % + far ×2 (1 negative, worst −0.58, +0.86). The unseen days: every set is below its base (one trade, one episode).

*Months at or above 3 % are counted on the displayed two-decimal values; K5N base 2026-03 is +2.9957, so the exact count there is 11, not 12. A cell sd is the population spread of the 16 buckets.*

## 5. For the owner

Short list: what only he can decide (money, risk, irreversible). Each line carries the number that sizes it; nothing here is asked before the critic has read this plan. Items are directions, not conclusions (В-282).

| # | decision | what it unlocks | the number that sizes it | cost or risk if yes | if no |
|---|---|---|---|---|---|
| 1 | **A pilot of real fills at the base size** (R19; real orders, an API key kept by variable name, real money) | the only decider of the fill line (E, E+Δ, B, P) and so of R1, R2, R4, SM-08 / 09 / 10 / 11 | Δ (E+Δ against E) 0.65 … 0.87 pp a month at 500 $ — the whole K5N gap on E is 0.15; the fill-model uncertainty is ±1.1 pp; at 2 500 $ the K0N rung gap 0.74 pp = 1.1 … 1.5 bps a leg → 55 … 110 legs = 17 … 34 trades = 0.5 … 0.9 month; K5N needs 1 700 … 2 100 legs (not reachable) | real money in the pilot; legs at the base size | the rung call on either line stays inside ±1.1 pp |
| 2 | **The wide stop («страховка не нужна» against a tail premium)** (ST-A1 / A2, M6, ST-C5) | the one seen lever that gives the K0N engine gap by itself (stop 6 % +1.42 [+0.23; +2.53], stop 10 % +1.06 [−0.60; +2.66]); the stuck exit (A2) gives +0.34 and 0 hard stops | 9 hard stops −50.20 % at S 10, worst single −10.15 %; break-even 2.2 RIVER-type tails in 16 months; drawdown 8.0 → 10.3 % (S 10) against 8.0 → 4.2 % (stuck exit); 2 of the 9 would be liquidated at leverage 3; on the 27 unseen days S 6 is −2.41 and S 10 −8.52 below the base | a position that can lose a tenth of the deposit in one print | the 2.5 % stop stays; K0N gap 0.85 needs another set (S4, S5) |
| 3 | **Which line carries the rung: K0N or K5N (`fu`, the hot-coin skip)** (O19) | one line fewer to quote; K5N is 0.15 from rung 4 on E | +0.70 pp a month, 87 trades fewer (615 → 528), stops 42 → 32; by class stops +1.04, small minuses +0.32, wins −0.67; the size part's own count on the 636-trade base: 92 skipped, net −10.98 %, negative in 12 of 17 months (bank status «не ясно») | the 87 trades leave with 10 of the 42 stops and part of the wins; the sign of the skipped trades flips by month | both lines are quoted in every row (as now) |
| 4 | **Leverage rows (a position above the deposit)** (ST-B7 size ×1.5, R8, W-13, R23 leverage form, W-08, W-11) | selection value separate from exposure | ST-B7 +1.02 · +1.02 for ×1.5 on the wide third; R8: ×1.5 on the riskiest fifth +0.79 against +0.59 of the plain scale — excess +0.20; W-13 +1.56 (reading B, gross ≤ 1.3×) | «позиция = депозит» (`В-274`) is broken; the drawdown scales with it | all leverage rows stay un-run; the scale rows (R8 scale) are not a lever |
| 5 | **Cuts below the deposit** (R18 calm half size, R22 half size, ST-B7 calm ½) | steadier months | R18 −0.19 pp (+2.96 against +3.15), drawdown 8.0 → 5.5 %; ST-B7 calm ½ −0.50 · −0.25 | his «да сокращать объём нельзя было а он сокращался» (В-274): size changes by risk, not by the deposit | the rows stay as price-only reads |
| 6 | **Our own recorders** (liquidation stream `!forceOrder@arr`, live depth, the feed restart) | live book rows (SM-03 +0.40; ST-C5 bound 3.14; ST-A4) and the forward clock of W-21 | W-21 needs ≈ 2.4 months for the take line, 4 … 5 months for money against the base, ≈ 19 months for the take's own increment; with the daily D-1 public files the feed is 7.6 … 31.7 h late | the collectors are stopped (start only on his word) | forward cells run on the delayed feed or not at all; the book rows stay on vendor L2 for the 24 unseen trades |
| 7 | **The forward start D0 = 14.12.2026 and the frozen cells** (R20) | the first label 13.04.2027 at the earliest; ST-A1 / B1 / B2 need 230 … 410 trades (6 … 11 months) | R17 +0.68 (found after the look) and ST-B2 +0.42 · +0.34 are the two forward cells with a counted size | a freeze in the Chronicle: S, M, metric fixed before the days arrive | nothing in this plan leaves «seen only» |
| 8 | **Reopening dropped / postponed bank rows** (H-018 limit exits, H-351 mark price «пока это отложим» 09.12, H-344 half size instead of skip, H-393 spike-top fade) | SM-08 / SM-12 (the passive variant needs it), SM-04 (the mark price), R17's half-size form, a separate count line | SM-08 +0.31 (+0.58 on all 441 exits, mod; measured −0.09 [−0.20; +0.01]); H-393 only by his word | none of them costs anything until run | they stay as pointers |
| 9 | **The fee tier** (SM-12) | the scale of every order-type row | toll to zero +1.24 K0N / +1.03 K5N (a scale, mod); +0.09 pp per 10 % of the fee | an account decision | the order-type rows are read at VIP 3 (1.4 / 3.5 bps) |
| 10 | **The deposit the rung is quoted with** | one reading of «rung 4 at … $» | 500 $: K5N 3.85 on E, 3.20 on E+Δ; 2 500 $: 2.04 … 2.33 on E+Δ (K0N / K5N); best $ a month at 5 000 $ (size part §1.1) | the rung quoted at 500 $ does not scale: the book depth (25 … 100 k $ of bid) turns the per-trade gain ≤ 0 between 2 500 and 10 000 $ | rungs are quoted at 500 $ and at 2 500 $ |
| 11 | **The divisor of «a month»** (÷ 16 buckets against ÷ 15.4 calendar months) | whether K5N is 3.85 or 4.00 against the rung | 0.15 pp = the whole K5N gap on E | none | the plan uses ÷ 16 everywhere |

## 6. Weak points, not checked, and the development paths

**Weak points (named, none is a verdict):**

- The parts were not recounted. The assembly read their numbers and recounted only the ones it sets side by side: the K0N / K5N levels, the class deltas of the stored cells, the month-by-month tables of §4.3 (160 values re-read against `kb/task/TK-1024/data/monthly.md` and `kb/task/TK-999/data/report.json`, 0 mismatches), and the one text claim that did not hold (D2).
- Everything in §4 is **seen**: 16 buckets, found on these data, many levers «after the look» (S 6 is the best of 12; the (2;5) block; SM-14's bins; R17's cells); the 27 unseen days are used up and went against every stop-side set (one trade, one episode).
- Costs and waves are the parts' «догадка» minutes; the waves assume one engine at a time on srv and an idle share of 0.47; nothing ran.
- The sums in §4.2 are arithmetic upper edges where the overlap is «overlap not counted»: the pieces share wins, exits and stops.
- D1 closes to 0.01 and to the trade count 628, but the 628-row join (Q0) was not run.
- «Months at or above 3 %» has one boundary case (K5N 2026-03 +2.9957).

**Not checked:** the server state (no ssh, the state of timers `p42-fwdcombo939.timer`, `p42-shadow962.timer` at 15.12 — stated by the size part as unchecked); the bank status of the NEW rows (the coordinator registers them); the Chronicle entries of the four parts; the Rust keys of every row marked «a key»; the engine cost of any batch (the part's own count).

**What works and why (development paths, В-282):**

- **The stop line is the largest single pool** (cap 4.08 pp a month on K0N and 3.04 on K5N, against rung gaps 0.85 and 0.15) and every row that cancels it pays 0.9 … 1.5 of cut wins and small minuses per 1 of saved stop money; the two rows that **convert** (wide stop, far take) pay in the tail, not in the wins. Next: ST-C1 (reach), ST-C2 / C3 / C6 on P-PATH, ST-A1 forward.
- **The stop and the ladder are additive** (counted cells), the near end (2;5) sits inside the ladder, the stuck exit subtracts from the wide stop. Next: the pair cells of Wave 3C; W-05 / W-04 for the far part.
- **The small-minus vessel can give at most +0.6 … +1.2 by price alone**; it carries the rung through conversions (SM-01 holds the stop line, SM-14's bin +1.53). Next: B-ENTRY, B-RETURN, SM-14 bins and SM-15.
- **The fill line is a lever of its own** (Δ 0.65 … 0.87 is the whole K5N gap and more); the three cheap counts (R4, R7, the offset gate) decide where it sits before any engine run. Next: Wave 1B, the pilot.
- **A new family at the base's own per-trade value** needs +9 … +14 trades a month; R10 counts the break events per family first.
- **The steady sets** (stuck exit, stop 4 %, stop 6 % + ×2) cut negative months 4 → 1 on K0N; the money is the question. Next: read them against the unseen days with their own days only (forward).

## Appendix A. Counts made in the assembly

| item | what was run | result |
|---|---|---|
| merge | `git merge` of the four part branches (stops @976317b74, small minuses @e7f175e63, wins @1d683ce96, size + count @06ac77715) | one merge commit 823f1aa39; `python tools/kb.py check` 0 errors before the edits |
| the 85 rows | one id each: ST-A1 … ST-C6 (20), SM-01 … SM-20 (20), W-01 … W-22 (22), R1 … R23 (23) | 85; each stands in exactly one tier table (script check: «missing [] extra []» per tier) |
| tier sizes | T0 15 · T1 20 · T2 19 · T3 21 · T4 5 · T5 5 | 85 |
| waves | T1 + T2 + T3 = 60 rows; every one stands in one executor of §3.7 | 60 of 60 |
| class deltas, §2.2 | `kb/task/TK-999/data/report.json` cells `{line}|{cell}|{year}` Σ ÷ 16 | K0N far take alone 0 / −0.73 / +1.35 → +0.63; S 10 alone +0.94 / −0.11 / +0.22 → +1.05; … (table in §2.2) |
| months, §4.3 | `kb/task/TK-1024/data/monthly.md` (9 cells × 16 months × 2 lines) and `report.json` cells `10_1|sk` | 160 table values re-read, 0 mismatches; stability counts as in the tables |
| D1 | arithmetic of §1.3 | closes to 0.01 and to 628 trades; Q0 (the join of `/data/tk984/cap-p1.csv` to the rows, ≈ 1 min srv) not run |
| D2 | recomputation of `10_2 off` from `report.json` | 2025 identical to the ledger, 2026 +1.46 · +1.49 against +1.34 · +1.39; plan-stops.md M2 corrected |
| text hygiene | scan for the verdict words and Cyrillic outside «…» and backticks | the stops part's wording for the 49 hours without data now reads «empty hours» |

