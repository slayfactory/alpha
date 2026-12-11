### 1a. Primitives and identities (one position = deposit, first-come, L1; % of deposit)

| line · year | N / month | wins share · avg % | small share · avg % | stops share · avg % | per-trade μ % · σ % | month % simple = N·μ · compounded (obs) | R:R | WR · break-even WR · edge pp | expectancy R | Sharpe model / measured | identity max err |
|---|---|---|---|---|---|---|---|---|---|---|---|
| K0N + e 2025 | 42,2 | 49,5 · +0,48 | 43,4 · −0,14 | 7,1 · −1,55 | +0,070 · 0,73 | +2,96 · +2,97 | 1,44 | 49,5 · 40,9 · +8,6 | +0,045 | 2,17 / 2,28 | 4e-16 |
| K0N + e 2026 | 34,5 | 55,7 · +0,42 | 38,5 · −0,12 | 5,8 · −1,62 | +0,094 · 0,66 | +3,25 · +3,25 | 1,33 | 55,7 · 43,0 · +12,7 | +0,058 | 2,93 / 2,94 | 1e-16 |
| K5N + e 2025 | 34,8 | 50,0 · +0,46 | 42,8 · −0,14 | 7,2 · −1,56 | +0,061 · 0,71 | +2,12 · +2,12 | 1,36 | 50,0 · 42,4 · +7,6 | +0,039 | 1,76 / 1,87 | 1e-17 |
| K5N + e 2026 | 28,9 | 59,1 · +0,43 | 36,2 · −0,12 | 4,7 · −1,61 | +0,135 · 0,64 | +3,90 · +3,95 | 1,47 | 59,1 · 40,5 · +18,7 | +0,084 | 3,95 / 3,82 | 1e-16 |

### 1a′. Closed-form predictions vs observed

| line · year | months < 0 model / obs | months ≥ 3 % model / obs | sd month % model / obs | max stops in a row model / obs | max minuses in a row model / obs |
|---|---|---|---|---|---|
| K0N + e 2025 | 3,2 / 4 | 6,0 / 6 | 4,74 / 4,25 | 2,3 / 2 | 8,1 / 9 |
| K0N + e 2026 | 2,2 / 1 | 5,8 / 6 | 3,89 / 2,66 | 2,1 / 2 | 6,6 / 5 |
| K5N + e 2025 | 3,7 / 5 | 5,0 / 4 | 4,19 / 3,77 | 2,3 / 1 | 7,7 / 8 |
| K5N + e 2026 | 1,5 / 1 | 6,6 / 9 | 3,50 / 2,74 | 1,9 / 2 | 5,9 / 5 |

### 1b. Observed vs the independent-trades model M1 (2000 permutations of returns over the observed trade times; [5 %; 95 %])

| line · year | months < 0 | months ≥ 3 % | max stops in a row | max minuses in a row | max days to a new high | max DD % | sd of month % |
|---|---|---|---|---|---|---|---|
| K0N + e 2025 | 4 [2; 5] | 6 [4; 7] | 2 [1; 3] | 9 [6; 12] | 103 [50; 187] | 11,2 [6,2; 14,0] | 4,2 [3,2; 6,8] |
| K0N + e 2026 | 1 [1; 4] | 6 [4; 7] | 2 [1; 3] | 5 [5; 10] | 52 [37; 120] | 4,7 [4,5; 10,2] | 2,7 [2,5; 5,5] |
| K5N + e 2025 | 5 [2; 5] | 4 [3; 6] | 1 [1; 3] | 8 [6; 11] | 100 [57; 215] | 7,4 [6,1; 13,4] | 3,8 [2,7; 5,9] |
| K5N + e 2026 | 1 [0; 3] | 9 [5; 8] **↑** | 2 [1; 2] | 5 [4; 9] | 39 [28; 89] | 4,2 [3,4; 7,7] | 2,7 [2,3; 4,9] |

Rule (PS-1333 item 1): dependence = outside the band on the same side in both years of a line.

- K0N + e: none — consistent with independent trades
- K5N + e: none — consistent with independent trades

Diagnostics: stops per day var ÷ mean (1 = no clustering), lag-1 autocorrelation of trade returns, between-month variance ÷ independent (1 = no regime).

| line · year | stops / day var ÷ mean | lag-1 autocorr | month regime F |
|---|---|---|---|
| K0N + e 2025 | 0,96 | −0,038 | 0,68 |
| K0N + e 2026 | 1,03 | +0,025 | 0,40 |
| K5N + e 2025 | 0,92 | −0,088 | 0,60 |
| K5N + e 2026 | 1,09 | +0,102 | 0,60 |

Months are smoother than independent trades in 4 / 4 line-years (month regime F 0,40–0,68 < 1; observed sd of month % below the model, at the band's low edge in 2026). Not a «dependence» by the pre-set two-sided rule, but one-sided; the two lines share most trades, so this is ≈ 2 independent reads. Consequence: the model's P(month < 0) and days to a new high are conservative (real months were calmer).

### 1c′. Lot-2 fill (size on good trades now)

| line · year | full-size share % | WR full / half % | stops share full / half % | mean x full / half % of deposit | mean per deposit unit full / half % |
|---|---|---|---|---|---|
| K0N + e 2025 | 63,3 | 48,6 / 51,1 | 1,6 / 16,7 | +0,188 / −0,133 | +0,188 / −0,267 |
| K0N + e 2026 | 57,8 | 48,9 / 65,0 | 1,8 / 11,2 | +0,173 / −0,014 | +0,173 / −0,028 |
| K5N + e 2025 | 62,7 | 48,5 / 52,6 | 1,5 / 16,7 | +0,175 / −0,130 | +0,175 / −0,261 |
| K5N + e 2026 | 56,9 | 51,4 / 69,3 | 1,1 / 9,5 | +0,221 / +0,021 | +0,221 / +0,043 |

**Lot-2 fill is path information — mechanical, not a lever.** Lot 1 enters e before the level; lot 2 (`lot2_decision`, src/breakout/tick/entry.rs:253) enters only when the price moves on toward the level to within d (in our favour), and its order is cancelled when lot 1 exits first. A trade that turns against us before reaching d never gets lot 2 — so «half-size trades carry the stops» holds by construction. The order-log outcome of lot 2 per class (counts · $):

| line · year | lot-2 outcome (order-log note) | stops n · $ | small n · $ | wins n · $ |
|---|---|---|---|---|
| K0N + e 2025 | cancel: lot 1 closed before the entry | 0 · +0 | 0 · +0 | 1 · +5 |
| K0N + e 2025 | cancel: lot 1 closed first | 31 · −1069 | 2 · −2 | 0 · +0 |
| K0N + e 2025 | cancel: price reached the level before the e2 distance | 0 · +0 | 6 · −16 | 14 · +79 |
| K0N + e 2025 | cancel: rejected: no tape or beyond the level | 0 · +0 | 52 · −75 | 80 · +458 |
| K0N + e 2025 | fill: immediate: lot 1 entry already inside the e2 distance | 0 · +0 | 9 · −64 | 8 · +148 |
| K0N + e 2025 | fill: later: price came within the e2 distance | 5 · −322 | 151 · −590 | 148 · +2335 |
| K0N + e 2026 | cancel: lot 1 closed before the entry | 0 · +0 | 3 · −3 | 7 · +6 |
| K0N + e 2026 | cancel: lot 1 closed first | 20 · −681 | 2 · −6 | 0 · +0 |
| K0N + e 2026 | cancel: price reached the level before the e2 distance | 0 · +0 | 7 · −12 | 16 · +118 |
| K0N + e 2026 | cancel: rejected: no tape or beyond the level | 0 · +0 | 29 · −39 | 81 · +493 |
| K0N + e 2026 | fill: immediate: lot 1 entry already inside the e2 distance | 2 · −132 | 9 · −62 | 12 · +195 |
| K0N + e 2026 | fill: later: price came within the e2 distance | 2 · −142 | 100 · −331 | 96 · +1422 |
| K5N + e 2025 | cancel: lot 1 closed before the entry | 0 · +0 | 0 · +0 | 1 · +5 |
| K5N + e 2025 | cancel: lot 1 closed first | 26 · −909 | 1 · −1 | 0 · +0 |
| K5N + e 2025 | cancel: price reached the level before the e2 distance | 0 · +0 | 5 · −10 | 14 · +79 |
| K5N + e 2025 | cancel: rejected: no tape or beyond the level | 0 · +0 | 42 · −57 | 67 · +384 |
| K5N + e 2025 | fill: immediate: lot 1 entry already inside the e2 distance | 0 · +0 | 8 · −57 | 8 · +148 |
| K5N + e 2025 | fill: later: price came within the e2 distance | 4 · −259 | 123 · −487 | 119 · +1800 |
| K5N + e 2026 | cancel: lot 1 closed before the entry | 0 · +0 | 3 · −3 | 6 · +6 |
| K5N + e 2026 | cancel: lot 1 closed first | 14 · −493 | 1 · −3 | 0 · +0 |
| K5N + e 2026 | cancel: price reached the level before the e2 distance | 0 · +0 | 6 · −11 | 15 · +118 |
| K5N + e 2026 | cancel: rejected: no tape or beyond the level | 0 · +0 | 21 · −24 | 74 · +448 |
| K5N + e 2026 | fill: immediate: lot 1 entry already inside the e2 distance | 0 · +0 | 7 · −51 | 10 · +161 |
| K5N + e 2026 | fill: later: price came within the e2 distance | 2 · −142 | 80 · −261 | 83 · +1292 |

Every stop of a half-size trade is «lot 1 closed first» (the stop itself cancels the lot-2 order); the cancels «price reached the level before the e2 distance» and «rejected: no tape or beyond the level» (the price ran through the level within the latency) carry **0 stops** and are mostly wins. So the lot-2 cancel is not an early warning of a stop — the warning, if any, sits in the state «lot 1 open, lot 2 still pending» before the stop. The only real knob here is the lot-2 rule (d) or a stop that depends on that state; both need engine cells.

### 1c. Exchange rates — the price the arithmetic asks, not a lever (one vessel alone; model = M1 on the altered pool, 1 000 draws a point)

«Paid by a measured lever?» = stored lever-years of Part 2 (same year, any base line; `(oos)` = read on the year it was not chosen on) whose measured shift of that vessel reaches the +1 pp price, with each one's own measured month change at L1 (all in-sample unless `(oos)`); [TK-974 map cell · selection year]; «none (best …)» = the largest measured shift; item-years with |ΔN| > 50 % of their base are excluded (a different line, not a lever). Conversion levers (far take H-232) change the class mix, so their «avg win» / «avg stop» shifts are mix effects (H-232: wins −30 %, stops ×6–7, each win bigger). The levers sit on their own bases (K0, K0N, K5N …), so the shift is a rate, not a count on this line.


**K0N + e 2025** — model base: P(month < 0) 26,9 %, mean max days to a new high 99, compounded mean month +2,99 %, worst month −4,51 %, max DD 9,3 %

| vessel | now | +1 pp / month: simple price (compounded mean month at it) | every month ≥ 0 (P < 4 %) | days to a new high ÷ 2 | paid by a measured lever? |
|---|---|---|---|---|---|
| wins n | 20,92 | 2,07 wins a month more (+3,87 %) | 67 % of that class (14,0 a month) | 42 % of that class (8,8 a month) | 3 lever-years reach it; best month: H-213 [ИО · sel in-sample] +4,3 → month +0,49 pp; H-301 [ЛП · sel in-sample] +2,1 → month −0,49 pp; H-220 [ЛП · sel in-sample] +2,1 → month −0,49 pp; at month ≥ +1 pp: 0 |
| stops n | 3,00 | 0,65 stops a month fewer (+4,09 %) | 75 % of that class (2,3 a month) | 57 % of that class (1,7 a month) | 26 lever-years reach it; best month: H-288 [ИО · sel in-sample] +8,4 → month +6,30 pp; H-291 [ИО · sel in-sample] +4,3 → month +3,77 pp; H-208 [ИП · sel in-sample] +3,2 → month +2,07 pp; at month ≥ +1 pp: 9 |
| small n | 18,33 | 7,37 small losses a month fewer (+4,12 %) | not reachable in grid | not reachable in grid | 9 lever-years reach it; best month: H-288 [ИО · sel in-sample] +30,8 → month +6,30 pp; H-232 [не проверено · sel in-sample] +10,9 → month +5,36 pp; H-208 [ИП · sel in-sample] +14,9 → month +2,07 pp; at month ≥ +1 pp: 8 |
| avg win | 0,48 | 9,92 % bigger average win (+4,04 %) | not reachable in grid | +55 % | 24 lever-years reach it; best month: H-232 [не проверено · sel in-sample] +375,6 → month +5,36 pp; H-291 [ИО · sel in-sample] +31,8 → month +3,77 pp; H-292 [ИО · sel in-sample] +38,1 → month +1,50 pp; at month ≥ +1 pp: 11 |
| avg stop | 1,55 | 21,57 % smaller average stop (+4,04 %) | +72 % | +50 % | 5 lever-years reach it; best month: H-232 [не проверено · sel in-sample] +27,7 → month +5,36 pp; at month ≥ +1 pp: 5 |
| avg small | 0,14 | 40,18 % smaller average small loss (+4,04 %) | not reachable in grid | not reachable in grid | none (best H-288 [ИО · sel in-sample] +12,2 vs price 40,18) |
| N same mix | 42,25 | 33,79 % more trades (+4,82 %) | not reachable in grid | not reachable in grid | none (best H-213 [ИО · sel in-sample] +26,7 vs price 33,79) |
| size | 81,66 | 33,79 % bigger position (leverage 1,34×) (+4,03 %) | not reachable in grid | not reachable in grid | 6 lever-years reach it; best month: H-232 [не проверено · sel in-sample] +163,7 → month +5,36 pp; H-292 [ИО · sel in-sample] +34,2 → month +1,50 pp; at month ≥ +1 pp: 6 |
| win rate | 49,51 | 2,90 pp win rate (losses → wins) (+4,47 %) | 31 % of losses → wins | 23 % of losses → wins | 5 lever-years reach it; best month: H-208 [ИП · sel in-sample] +4,9 → month +2,07 pp; H-301 [ЛП · sel in-sample] +4,9 → month −0,37 pp; H-220 [ЛП · sel in-sample] +5,1 → month −0,49 pp; at month ≥ +1 pp: 2 |
| lot-2 fill share | 63,31 | — not reachable: half-size trades lose on average (−0,133 % each), full size lowers the month | not reachable in grid | not reachable in grid | none (no stored lever changes the lot-2 fill) |

**K0N + e 2026** — model base: P(month < 0) 19,5 %, mean max days to a new high 72, compounded mean month +3,30 %, worst month −3,01 %, max DD 6,9 %

| vessel | now | +1 pp / month: simple price (compounded mean month at it) | every month ≥ 0 (P < 4 %) | days to a new high ÷ 2 | paid by a measured lever? |
|---|---|---|---|---|---|
| wins n | 19,18 | 2,36 wins a month more (+4,40 %) | 58 % of that class (11,1 a month) | 47 % of that class (9,0 a month) | none (best H-301 [ЛП · sel in-sample] +2,3 vs price 2,36) |
| stops n | 2,00 | 0,62 stops a month fewer (+4,26 %) | 71 % of that class (1,4 a month) | 59 % of that class (1,2 a month) | 19 lever-years reach it; best month: H-212 [ЛП · sel 2026] +0,9 → month +1,06 pp; H-248 [ИО · sel in-sample] +1,1 → month +0,94 pp; H-214 [ИП · sel 2025] (oos) +0,8 → month +0,84 pp; at month ≥ +1 pp: 2 |
| small n | 13,27 | 8,20 small losses a month fewer (+4,24 %) | not reachable in grid | not reachable in grid | 5 lever-years reach it; best month: H-232 [не проверено · sel in-sample] +11,3 → month +4,34 pp; at month ≥ +1 pp: 5 |
| avg win | 0,42 | 12,32 % bigger average win (+4,33 %) | +71 % | +61 % | 19 lever-years reach it; best month: H-232 [не проверено · sel in-sample] +446,6 → month +4,34 pp; H-292 [ИО · sel in-sample] +38,3 → month +1,76 pp; H-240 [ИО · sel in-sample] +94,7 → month +1,53 pp; at month ≥ +1 pp: 12 |
| avg stop | 1,62 | 30,81 % smaller average stop (+4,34 %) | +55 % | +50 % | 9 lever-years reach it; best month: H-232 [не проверено · sel in-sample] +36,4 → month +4,34 pp; H-224 [не проверено · sel in-sample] +35,8 → month −0,50 pp; H-209 [не проверено · sel in-sample] +31,8 → month −1,10 pp; at month ≥ +1 pp: 5 |
| avg small | 0,12 | 61,75 % smaller average small loss (+4,33 %) | not reachable in grid | not reachable in grid | none (best H-220 [ЛП · sel in-sample] +6,7 vs price 61,75) |
| N same mix | 34,45 | 30,78 % more trades (+4,62 %) | not reachable in grid | not reachable in grid | none (best H-218 [не проверено · sel in-sample] +6,1 vs price 30,78) |
| size | 78,89 | 30,78 % bigger position (leverage 1,31×) (+4,33 %) | not reachable in grid | not reachable in grid | 7 lever-years reach it; best month: H-232 [не проверено · sel in-sample] +207,9 → month +4,34 pp; H-292 [ИО · sel in-sample] +34,1 → month +1,76 pp; H-240 [ИО · sel in-sample] +42,4 → month +1,53 pp; at month ≥ +1 pp: 7 |
| win rate | 55,67 | 3,91 pp win rate (losses → wins) (+4,15 %) | 30 % of losses → wins | 28 % of losses → wins | 7 lever-years reach it; best month: H-299 [ЛП · sel 2026] +4,3 → month +0,57 pp; H-220 [ЛП · sel in-sample] +5,0 → month +0,56 pp; H-301 [ЛП · sel in-sample] +5,0 → month +0,30 pp; at month ≥ +1 pp: 0 |
| lot-2 fill share | 57,78 | — not reachable: half-size trades lose on average (−0,014 % each), full size lowers the month | not reachable in grid | not reachable in grid | none (no stored lever changes the lot-2 fill) |

**K5N + e 2025** — model base: P(month < 0) 31,0 %, mean max days to a new high 118, compounded mean month +2,14 %, worst month −4,62 %, max DD 9,2 %

| vessel | now | +1 pp / month: simple price (compounded mean month at it) | every month ≥ 0 (P < 4 %) | days to a new high ÷ 2 | paid by a measured lever? |
|---|---|---|---|---|---|
| wins n | 17,42 | 2,16 wins a month more (+2,94 %) | 95 % of that class (16,6 a month) | 41 % of that class (7,2 a month) | 1 lever-years reach it; best month: H-213 [ИО · sel in-sample] +4,3 → month +0,49 pp; at month ≥ +1 pp: 0 |
| stops n | 2,50 | 0,64 stops a month fewer (+3,40 %) | 93 % of that class (2,3 a month) | 60 % of that class (1,5 a month) | 26 lever-years reach it; best month: H-288 [ИО · sel in-sample] +8,4 → month +6,30 pp; H-291 [ИО · sel in-sample] +4,3 → month +3,77 pp; H-208 [ИП · sel in-sample] +3,2 → month +2,07 pp; at month ≥ +1 pp: 9 |
| small n | 14,92 | 7,31 small losses a month fewer (+3,21 %) | not reachable in grid | not reachable in grid | 9 lever-years reach it; best month: H-288 [ИО · sel in-sample] +30,8 → month +6,30 pp; H-232 [не проверено · sel in-sample] +10,9 → month +5,36 pp; H-208 [ИП · sel in-sample] +14,9 → month +2,07 pp; at month ≥ +1 pp: 8 |
| avg win | 0,46 | 12,42 % bigger average win (+3,17 %) | not reachable in grid | +50 % | 19 lever-years reach it; best month: H-232 [не проверено · sel in-sample] +375,6 → month +5,36 pp; H-291 [ИО · sel in-sample] +31,8 → month +3,77 pp; H-292 [ИО · sel in-sample] +38,1 → month +1,50 pp; at month ≥ +1 pp: 9 |
| avg stop | 1,56 | 25,69 % smaller average stop (+3,17 %) | +86 % | +47 % | 5 lever-years reach it; best month: H-232 [не проверено · sel in-sample] +27,7 → month +5,36 pp; at month ≥ +1 pp: 5 |
| avg small | 0,14 | 49,00 % smaller average small loss (+3,17 %) | not reachable in grid | not reachable in grid | none (best H-288 [ИО · sel in-sample] +12,2 vs price 49,00) |
| N same mix | 34,83 | 47,15 % more trades (+2,63 %) | not reachable in grid | not reachable in grid | none (best H-213 [ИО · sel in-sample] +26,7 vs price 47,15) |
| size | 81,34 | 47,15 % bigger position (leverage 1,47×) (+3,16 %) | not reachable in grid | not reachable in grid | 5 lever-years reach it; best month: H-232 [не проверено · sel in-sample] +163,7 → month +5,36 pp; at month ≥ +1 pp: 5 |
| win rate | 50,00 | 3,57 pp win rate (losses → wins) (+3,29 %) | 42 % of losses → wins | 19 % of losses → wins | 5 lever-years reach it; best month: H-208 [ИП · sel in-sample] +4,9 → month +2,07 pp; H-301 [ЛП · sel in-sample] +4,9 → month −0,37 pp; H-220 [ЛП · sel in-sample] +5,1 → month −0,49 pp; at month ≥ +1 pp: 2 |
| lot-2 fill share | 62,68 | — not reachable: half-size trades lose on average (−0,130 % each), full size lowers the month | not reachable in grid | not reachable in grid | none (no stored lever changes the lot-2 fill) |

**K5N + e 2026** — model base: P(month < 0) 12,4 %, mean max days to a new high 53, compounded mean month +3,97 %, worst month −1,72 %, max DD 5,3 %

| vessel | now | +1 pp / month: simple price (compounded mean month at it) | every month ≥ 0 (P < 4 %) | days to a new high ÷ 2 | paid by a measured lever? |
|---|---|---|---|---|---|
| wins n | 17,09 | 2,32 wins a month more (+5,01 %) | 36 % of that class (6,2 a month) | 55 % of that class (9,4 a month) | 1 lever-years reach it; best month: H-301 [ЛП · sel in-sample] +2,3 → month +0,11 pp; at month ≥ +1 pp: 0 |
| stops n | 1,36 | 0,62 stops a month fewer (+5,29 %) | 43 % of that class (0,6 a month) | 60 % of that class (0,8 a month) | 19 lever-years reach it; best month: H-212 [ЛП · sel 2026] +0,9 → month +1,06 pp; H-248 [ИО · sel in-sample] +1,1 → month +0,94 pp; H-214 [ИП · sel 2025] (oos) +0,8 → month +0,84 pp; at month ≥ +1 pp: 2 |
| small n | 10,45 | 8,26 small losses a month fewer (+5,01 %) | not reachable in grid | not reachable in grid | 5 lever-years reach it; best month: H-232 [не проверено · sel in-sample] +11,3 → month +4,34 pp; at month ≥ +1 pp: 5 |
| avg win | 0,43 | 13,59 % bigger average win (+5,02 %) | +47 % | +88 % | 19 lever-years reach it; best month: H-232 [не проверено · sel in-sample] +446,6 → month +4,34 pp; H-292 [ИО · sel in-sample] +38,3 → month +1,76 pp; H-240 [ИО · sel in-sample] +94,7 → month +1,53 pp; at month ≥ +1 pp: 12 |
| avg stop | 1,61 | 45,61 % smaller average stop (+5,02 %) | +44 % | +65 % | 1 lever-years reach it; best month: H-216 [ИО · sel in-sample] +74,2 → month −1,67 pp; at month ≥ +1 pp: 0 |
| avg small | 0,12 | 78,97 % smaller average small loss (+5,02 %) | not reachable in grid | not reachable in grid | none (best H-220 [ЛП · sel in-sample] +6,7 vs price 78,97) |
| N same mix | 28,91 | 25,63 % more trades (+5,41 %) | +171 % | +256 % | none (best H-218 [не проверено · sel in-sample] +6,1 vs price 25,63) |
| size | 78,46 | 25,63 % bigger position (leverage 1,26×) (+5,02 %) | not reachable in grid | not reachable in grid | 7 lever-years reach it; best month: H-232 [не проверено · sel in-sample] +207,9 → month +4,34 pp; H-292 [ИО · sel in-sample] +34,1 → month +1,76 pp; H-240 [ИО · sel in-sample] +42,4 → month +1,53 pp; at month ≥ +1 pp: 7 |
| win rate | 59,12 | 4,78 pp win rate (losses → wins) (+4,81 %) | 25 % of losses → wins | 28 % of losses → wins | 4 lever-years reach it; best month: H-220 [ЛП · sel in-sample] +5,0 → month +0,56 pp; H-301 [ЛП · sel in-sample] +5,0 → month +0,30 pp; at month ≥ +1 pp: 0 |
| lot-2 fill share | 56,92 | not reachable: needs 46,9 half-size trades a month → full, only 12,5 a month exist | not reachable in grid | not reachable in grid | none (no stored lever changes the lot-2 fill) |
