# TK-1125 K8 / K4 / switch on h6c — a first maker take, an insurance stop, a per-coin switch (executor, 18.12.2026)

**Result (label: direction; seen data, ONE month 14.10–13.11.2026, a description, nothing registered, no critic record).** The per-coin switch as built does **not** remove the UAI loss: UAI −1 469 → −1 490 / −1 492 $ (switch-all / switch-20); the ten fills of the 08.11 stack are taken within 3 minutes and no fill of the stack is resolved under every rule in that time, so the switch sees only UAI's earlier fills, where the far target paid. A take at 1 V **with** the stop, fixed for the coin by hindsight, does cut it: UAI −202 $, drawdown 1 569 → 345 $, worst fill −168 → −93 $, losses in a row 10 → 4 — and it costs AIN −69 %, BULLA −54 %, AGT −54 %, BR −32 % of their month. switch-20 keeps BR (+84 = +84), BULLA (+175 against +201) and AGT (+99 against +119). **The owner's case, UAI 08.11 01:20 UTC («по факту ликвидация»): h6c 10 buys, one centre exit at 0.0814 at 01:34:03.711, −1 569 $; take 1 V −329 $, take 1 V + stop −303 $, stop alone −1 160 $, both switches −1 569 $ (the same ten fills) — shown fill by fill below.** Every number is one coin, no pooled sum, no average; the earlier days are only the walk-forward history of the switch and of the coin's floor (owner: «причем тут 9 месяцев если я говорил вообще про один?»).

Owner words: «Мпп мпу и все все если есть с графиками то отдавай» · «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» · «лимитки следуют за ценой» · «помнишь что главное турбо скорость везде всегда?» · «а нужно чтобы он не денег добавил а идиотизма сократил».
Thesis (brief): a first maker take at 1–2 leg speeds (V₁₀) above the entry, plus an insurance stop at 2 × the entry-to-centre distance, both switched per coin in the moment from the coin's own earlier fills, removes the UAI-type giveback (16 of 18 losers were in profit first) without cutting BR, BULLA or AGT. **Reading: partly — the thesis' first half is met by the fixed take, not by the switch; the second half holds for switch-20 (BR 0, BULLA −13 %, AGT −17 %).**
Source: `docs/research/reviews/tk1125-turbo-critic-2026-12-18-h6c.md` (K4, K8, A8, A9, §6) on `t3/tk1125-h6c-turbo-critic-review` @ 2de77a416.

## The one caveat that changes the decision

**The critic's what-if numbers for the take (UAI +108, AIN +547, BULLA +42) are reproduced to the dollar from the h6c fills, but a real run with the rungs re-armed gives other numbers** (`whatif-vs-real-month.csv`): take 1 V, month — UAI +108 what-if → −228 real, AIN +547 → +631, BULLA +42 → +100, AGT +49 → +121, BR +20 → +57. A freed rung fills again in the same leg, and in UAI's break that re-fill is the open risk the critic named. **My first version of the run re-armed a freed rung at the next print and re-filled the same level in the same millisecond (Q, stop only: 145 fills on 18.10 alone, −2 788 $, 115 losses in a row in the month) — that is an artefact, found in the fills, discarded, and the re-arm after a take or a stop is now the next decision second** (as the cap re-arm of H9); the exits of h6c (the live centre) keep «next print», so variant 0 is the stored h6c fill by fill.

## What was run

Same windows, frozen variant, selector, gate, floor, tape and ladder as h6c (setting 13 of `wick_h6.py`: leg-speed depth V₁₀, 10 rungs a side, the coin's own floor, 500 $, 4 ms, maker 1.4 / taker 3.5 bps); 5 713 windows, 88 coins with a fill, 8 variants in one pass, every one a **real run** (a freed rung fills again). The code is `tools/p42/tk1125/wick_k8.py`, `wick_k8_kernel.py` (an event merge of the 2 × 10 rungs as `wick_h9_kernel.machines7`; the exit is new), `wick_k8_agg.py`.
- **Exit rules.** 0 far = h6c (the live Kalman centre, re-pegged every second). 1 take 1 V, 2 take 2 V: a maker limit at entry + k × V₁₀ (V₁₀ of the fill second, price units), ONE resting order = the nearer of the take and the live-centre target. 3 stop: a print at or beyond entry − 2 × (centre at the fill − entry) sends a market order that arrives 4 ms later, the first print at or after is the exit (taker 3.5 bps). 4 / 5 = take 1 V / 2 V + the stop.
- **Variants.** 180 = rule 0 (h6c, **reconciled to `h6-fills.csv.gz`: 3 907 / 3 907 fills, 88 coins, max |Δnet| 0.0 bps, max |Δt_out| 0 ms**), 181–185 = rules 1–5 fixed for every fill, 186 = switch-all, 187 = switch-20.
- **Switch (per coin, in the moment).** At the decision time td = t_fill − 4 ms of every candidate fill the exit rule is the one with the best sum of net bps over the coin's OWN earlier fills of this very run that are **resolved at td under every rule** (each fill's exit under each of the 6 rules is simulated on its own prints; the fill counts only when the last rule has exited before td — one set of fills for all rules, prints and fills before td only). Rule 0 unless ≥ 10 fills are resolved and another rule beats it strictly. switch-all = all resolved fills of the coin (the earlier windows included), switch-20 = the 20 latest resolved. 10 and 20 were fixed before the run and not tuned.
- Capital of a coin = the most positions open at one moment (both sides) × 500 $, per variant (own capital: a faster exit holds fewer positions at once) **and** the h6c capital (`net % h6c cap`: the same denominator for every variant). Drawdown = the largest fall of the running realised $ by exit time. MFE / MAE = the best / worst price from the arrival of the exit order to the exit print, % of the entry price, before fees (the critic's definition; MAE as a positive number); they are measured up to each variant's own exit, so a take shortens both.

## Per coin — month 14.10–13.11.2026 (the five coins of the thesis)

| coin | variant | fills | net $ | capital $ | net % own cap | net % h6c cap | drawdown $ | drawdown % own cap | worst fill $ (% of 500 $) | losses in a row | median MFE / MAE % |
|---|---|---|---|---|---|---|---|---|---|---|---|
| UAI | h6c | 38 | -1469 | 5000 | -29.4 | -29.4 | 1569 | 31.4 | -168 (-33.5 %) | 10 | 1.66 / 3.32 |
| UAI | take1V | 64 | -228 | 4500 | -5.1 | -4.6 | 417 | 9.3 | -165 (-33.1 %) | 4 | 0.94 / 0.88 |
| UAI | take2V | 52 | -459 | 4500 | -10.2 | -9.2 | 655 | 14.6 | -168 (-33.5 %) | 5 | 1.25 / 0.89 |
| UAI | stop | 44 | -1061 | 4500 | -23.6 | -21.2 | 1160 | 25.8 | -110 (-21.9 %) | 16 | 1.66 / 5.79 |
| UAI | take1V+stop | 66 | -202 | 4500 | -4.5 | -4.0 | 345 | 7.7 | -93 (-18.6 %) | 4 | 0.94 / 0.88 |
| UAI | take2V+stop | 56 | -372 | 4500 | -8.3 | -7.4 | 512 | 11.4 | -93 (-18.6 %) | 5 | 1.23 / 1.22 |
| UAI | switch-all | 38 | -1490 | 5000 | -29.8 | -29.8 | 1569 | 31.4 | -168 (-33.5 %) | 10 | 1.66 / 2.31 |
| UAI | switch-20 | 40 | -1492 | 5000 | -29.8 | -29.8 | 1569 | 31.4 | -168 (-33.5 %) | 10 | 1.31 / 1.21 |
| BR | h6c | 7 | +84 | 1000 | +8.4 | +8.4 | 0 | 0.0 | 4 (0.9 %) | 0 | 2.91 / -0.00 |
| BR | take1V | 11 | +57 | 1000 | +5.7 | +5.7 | 0 | 0.0 | 1 (0.3 %) | 0 | 0.68 / -0.00 |
| BR | take2V | 8 | +55 | 1000 | +5.5 | +5.5 | 0 | 0.0 | 3 (0.6 %) | 0 | 1.36 / -0.00 |
| BR | stop | 7 | +84 | 1000 | +8.4 | +8.4 | 0 | 0.0 | 4 (0.9 %) | 0 | 2.91 / -0.00 |
| BR | take1V+stop | 11 | +57 | 1000 | +5.7 | +5.7 | 0 | 0.0 | 1 (0.3 %) | 0 | 0.68 / -0.00 |
| BR | take2V+stop | 8 | +55 | 1000 | +5.5 | +5.5 | 0 | 0.0 | 3 (0.6 %) | 0 | 1.36 / -0.00 |
| BR | switch-all | 7 | +84 | 1000 | +8.4 | +8.4 | 0 | 0.0 | 4 (0.9 %) | 0 | 2.91 / -0.00 |
| BR | switch-20 | 7 | +84 | 1000 | +8.4 | +8.4 | 0 | 0.0 | 4 (0.9 %) | 0 | 2.91 / -0.00 |
| BULLA | h6c | 43 | +201 | 2500 | +8.0 | +8.0 | 41 | 1.6 | -22 (-4.4 %) | 3 | 1.42 / 1.18 |
| BULLA | take1V | 47 | +100 | 2500 | +4.0 | +4.0 | 39 | 1.6 | -22 (-4.4 %) | 3 | 0.67 / 0.52 |
| BULLA | take2V | 45 | +169 | 2500 | +6.8 | +6.8 | 33 | 1.3 | -22 (-4.4 %) | 3 | 1.21 / 0.59 |
| BULLA | stop | 43 | +193 | 2500 | +7.7 | +7.7 | 41 | 1.6 | -30 (-5.9 %) | 3 | 1.42 / 1.09 |
| BULLA | take1V+stop | 47 | +92 | 2500 | +3.7 | +3.7 | 39 | 1.6 | -30 (-5.9 %) | 3 | 0.67 / 0.52 |
| BULLA | take2V+stop | 45 | +161 | 2500 | +6.5 | +6.5 | 33 | 1.3 | -30 (-5.9 %) | 3 | 1.21 / 0.59 |
| BULLA | switch-all | 45 | +203 | 2500 | +8.1 | +8.1 | 33 | 1.3 | -22 (-4.4 %) | 3 | 1.32 / 1.09 |
| BULLA | switch-20 | 44 | +175 | 2500 | +7.0 | +7.0 | 41 | 1.6 | -30 (-5.9 %) | 3 | 1.42 / 1.13 |
| AGT | h6c | 47 | +119 | 3000 | +4.0 | +4.0 | 135 | 4.5 | -35 (-7.1 %) | 4 | 2.05 / 4.50 |
| AGT | take1V | 68 | +121 | 3000 | +4.0 | +4.0 | 121 | 4.0 | -34 (-6.8 %) | 5 | 0.89 / 1.29 |
| AGT | take2V | 56 | +164 | 3000 | +5.5 | +5.5 | 118 | 3.9 | -35 (-7.1 %) | 4 | 1.41 / 2.63 |
| AGT | stop | 48 | -4 | 3000 | -0.1 | -0.1 | 213 | 7.1 | -58 (-11.6 %) | 4 | 2.01 / 4.45 |
| AGT | take1V+stop | 68 | +55 | 3000 | +1.8 | +1.8 | 141 | 4.7 | -36 (-7.2 %) | 5 | 0.86 / 1.29 |
| AGT | take2V+stop | 57 | +61 | 3000 | +2.0 | +2.0 | 163 | 5.4 | -41 (-8.3 %) | 4 | 1.35 / 2.89 |
| AGT | switch-all | 49 | +64 | 3000 | +2.1 | +2.1 | 135 | 4.5 | -35 (-7.1 %) | 4 | 1.81 / 4.03 |
| AGT | switch-20 | 52 | +99 | 3000 | +3.3 | +3.3 | 135 | 4.5 | -35 (-7.1 %) | 4 | 1.69 / 3.23 |
| AIN | h6c | 165 | +980 | 5000 | +19.6 | +19.6 | 65 | 1.3 | -37 (-7.5 %) | 9 | 1.82 / 1.60 |
| AIN | take1V | 201 | +631 | 5000 | +12.6 | +12.6 | 55 | 1.1 | -37 (-7.5 %) | 9 | 0.72 / 0.86 |
| AIN | take2V | 180 | +881 | 5000 | +17.6 | +17.6 | 95 | 1.9 | -37 (-7.5 %) | 9 | 1.25 / 1.42 |
| AIN | stop | 171 | +735 | 4500 | +16.3 | +14.7 | 208 | 4.6 | -49 (-9.8 %) | 9 | 1.79 / 1.54 |
| AIN | take1V+stop | 211 | +302 | 5000 | +6.0 | +6.0 | 221 | 4.4 | -49 (-9.8 %) | 9 | 0.67 / 0.80 |
| AIN | take2V+stop | 189 | +587 | 4500 | +13.0 | +11.7 | 239 | 5.3 | -49 (-9.8 %) | 8 | 1.23 / 1.28 |
| AIN | switch-all | 190 | +744 | 5000 | +14.9 | +14.9 | 95 | 1.9 | -37 (-7.5 %) | 9 | 1.16 / 1.19 |
| AIN | switch-20 | 173 | +870 | 5000 | +17.4 | +17.4 | 65 | 1.3 | -37 (-7.5 %) | 9 | 1.24 / 1.41 |

Other readings of the same run, same columns: Q and PTB below; **every coin: `tables-month.md` (26 coins with a fill in h6c, the h6c-drawdown order), `risk-month.csv`**; the counts (rows of coins, not sums):

| variant | net $ higher than h6c | equal | lower | drawdown $ lower | equal | higher |
|---|---|---|---|---|---|---|
| take1V | 10 | 2 | 14 | 14 | 11 | 1 |
| take2V | 9 | 7 | 10 | 9 | 14 | 3 |
| stop | 2 | 16 | 8 | 4 | 17 | 5 |
| take1V+stop | 9 | 2 | 15 | 12 | 11 | 3 |
| take2V+stop | 7 | 7 | 12 | 9 | 13 | 4 |
| switch-all | 2 | 18 | 6 | 3 | 22 | 1 |
| switch-20 | 2 | 17 | 7 | 2 | 24 | 0 |

| coin | variant | fills | net $ | capital $ | net % own cap | net % h6c cap | drawdown $ | drawdown % own cap | worst fill $ (% of 500 $) | losses in a row | median MFE / MAE % |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Q | h6c | 98 | +110 | 4000 | +2.8 | +2.8 | 437 | 10.9 | -95 (-19.0 %) | 9 | 1.66 / 2.98 |
| Q | take1V | 123 | +147 | 3000 | +4.9 | +3.7 | 266 | 8.9 | -95 (-19.0 %) | 4 | 0.80 / 0.46 |
| Q | take2V | 106 | +159 | 3000 | +5.3 | +4.0 | 297 | 9.9 | -95 (-19.0 %) | 5 | 1.26 / 1.61 |
| Q | stop | 111 | +74 | 3500 | +2.1 | +1.9 | 417 | 11.9 | -49 (-9.8 %) | 8 | 1.68 / 2.61 |
| Q | take1V+stop | 151 | +199 | 3000 | +6.6 | +5.0 | 217 | 7.2 | -49 (-9.8 %) | 3 | 0.76 / 0.47 |
| Q | take2V+stop | 127 | +148 | 3000 | +4.9 | +3.7 | 250 | 8.3 | -49 (-9.8 %) | 4 | 1.25 / 1.41 |
| Q | switch-all | 98 | +52 | 4000 | +1.3 | +1.3 | 438 | 10.9 | -95 (-19.0 %) | 9 | 1.60 / 2.85 |
| Q | switch-20 | 106 | +188 | 4000 | +4.7 | +4.7 | 314 | 7.9 | -49 (-9.8 %) | 6 | 1.34 / 2.51 |
| PTB | h6c | 23 | -265 | 2500 | -10.6 | -10.6 | 309 | 12.3 | -67 (-13.4 %) | 6 | 0.83 / 0.98 |
| PTB | take1V | 23 | -280 | 2500 | -11.2 | -11.2 | 305 | 12.2 | -67 (-13.4 %) | 4 | 0.28 / 0.67 |
| PTB | take2V | 23 | -260 | 2500 | -10.4 | -10.4 | 299 | 11.9 | -67 (-13.4 %) | 4 | 0.40 / 0.69 |
| PTB | stop | 24 | -241 | 2000 | -12.0 | -9.6 | 285 | 14.2 | -60 (-12.1 %) | 4 | 0.83 / 1.11 |
| PTB | take1V+stop | 24 | -267 | 2000 | -13.3 | -10.7 | 292 | 14.6 | -60 (-12.1 %) | 2 | 0.32 / 0.83 |
| PTB | take2V+stop | 24 | -245 | 2000 | -12.2 | -9.8 | 283 | 14.2 | -60 (-12.1 %) | 2 | 0.51 / 0.83 |
| PTB | switch-all | 23 | -265 | 2500 | -10.6 | -10.6 | 309 | 12.3 | -67 (-13.4 %) | 6 | 0.83 / 0.98 |
| PTB | switch-20 | 23 | -268 | 2500 | -10.7 | -10.7 | 309 | 12.3 | -67 (-13.4 %) | 6 | 0.83 / 0.98 |

Reading by coin (labels, not closures):
- **UAI** — the take is the only lever that touches the loss: take 1 V −228, take 1 V + stop −202 (drawdown 345, worst fill −93, 4 losses in a row); the stop alone −1 061 (16 losses in a row: it cuts one fill, the stack stays); the switches stay at h6c (−1 490 / −1 492). Fixed rules are chosen by hindsight, the switch is not.
- **AIN** — every take costs: take 2 V +881 is the cheapest (−10 %), take 1 V +631 (−36 %), take 1 V + stop +302; the stop alone raises the drawdown 65 → 208 $. switch-20 +870 (−11 %, drawdown 65 = h6c), switch-all +744 (−24 %).
- **BULLA / BR / AGT** — BULLA: the stop alone +193 and switch-all +203 are at h6c (+201), take 1 V halves it (+100), take 2 V +169. BR: no stop is hit (+84 = +84), the takes −32 % / −34 % (7 fills). AGT: take 2 V +164 and take 1 V +121 against +119, the stop alone −4 (the stop costs 123 $ there), take + stop +55 … +61.
- **Q** — take 1 V + stop +199 against +110, drawdown 217 against 437, worst fill −49 against −95, losses in a row 3 against 9 — above h6c on $ and below it on drawdown, worst fill and losses in a row at once; switch-20 +188 (drawdown 314). PTB — nothing moves it (−265 … −241 in every variant, 23–24 fills, one episode).

## The critic's A8 — does the take or the stop remove it

A8: all rungs fill in the same millisecond under the price after a pause, and nothing stops the stack (UAI 08.11 01:20:35). **The collapse is an entry fact and the take / the stop act after the fill, so the entries are unchanged by construction: the cluster stays in every variant; what changes is the loss of the fills that sit in it.**

| coin | variant | max fills in one ms | max same-side open | fills >= 10 V from the centre | their $ | worst minute $ | worst fill $ |
|---|---|---|---|---|---|---|---|
| UAI | h6c | 4 | 10 | 18 | -1602 | -793 | -168 |
| UAI | take1V | 8 | 9 | 42 | -292 | -239 | -165 |
| UAI | take2V | 6 | 9 | 32 | -571 | -327 | -168 |
| UAI | stop | 4 | 9 | 24 | -1193 | -414 | -110 |
| UAI | take1V+stop | 8 | 9 | 44 | -266 | -332 | -93 |
| UAI | take2V+stop | 6 | 9 | 36 | -483 | -420 | -93 |
| UAI | switch-all | 4 | 10 | 18 | -1600 | -793 | -168 |
| UAI | switch-20 | 4 | 10 | 18 | -1577 | -793 | -168 |
| BR | h6c | 1 | 2 | 2 | +33 | 10 | 4 |
| BR | take1V | 2 | 2 | 3 | +23 | 2 | 1 |
| BR | take2V | 1 | 2 | 2 | +21 | 3 | 3 |
| BR | stop | 1 | 2 | 2 | +33 | 10 | 4 |
| BR | take1V+stop | 2 | 2 | 3 | +23 | 2 | 1 |
| BR | take2V+stop | 1 | 2 | 2 | +21 | 3 | 3 |
| BR | switch-all | 1 | 2 | 2 | +33 | 10 | 4 |
| BR | switch-20 | 1 | 2 | 2 | +33 | 10 | 4 |
| BULLA | h6c | 3 | 5 | 7 | +18 | -34 | -22 |
| BULLA | take1V | 3 | 5 | 7 | +7 | -18 | -22 |
| BULLA | take2V | 3 | 5 | 7 | +15 | -18 | -22 |
| BULLA | stop | 3 | 5 | 7 | +18 | -34 | -30 |
| BULLA | take1V+stop | 3 | 5 | 7 | +7 | -30 | -30 |
| BULLA | take2V+stop | 3 | 5 | 7 | +15 | -30 | -30 |
| BULLA | switch-all | 3 | 5 | 7 | +11 | -18 | -22 |
| BULLA | switch-20 | 3 | 5 | 7 | +18 | -34 | -30 |
| AGT | h6c | 4 | 6 | 22 | -73 | -118 | -35 |
| AGT | take1V | 4 | 6 | 31 | -48 | -118 | -34 |
| AGT | take2V | 4 | 6 | 25 | -38 | -118 | -35 |
| AGT | stop | 4 | 6 | 22 | -73 | -118 | -58 |
| AGT | take1V+stop | 4 | 6 | 31 | -48 | -118 | -36 |
| AGT | take2V+stop | 4 | 6 | 25 | -38 | -118 | -41 |
| AGT | switch-all | 4 | 6 | 22 | -112 | -118 | -35 |
| AGT | switch-20 | 4 | 6 | 22 | -106 | -118 | -35 |
| AIN | h6c | 5 | 10 | 21 | +37 | -64 | -37 |
| AIN | take1V | 5 | 10 | 26 | +22 | -37 | -37 |
| AIN | take2V | 5 | 10 | 23 | +44 | -64 | -37 |
| AIN | stop | 5 | 9 | 21 | -143 | -196 | -49 |
| AIN | take1V+stop | 5 | 10 | 26 | -181 | -215 | -49 |
| AIN | take2V+stop | 5 | 9 | 23 | -136 | -205 | -49 |
| AIN | switch-all | 5 | 10 | 23 | +41 | -64 | -37 |
| AIN | switch-20 | 5 | 10 | 21 | +7 | -64 | -37 |
| Q | h6c | 2 | 8 | 7 | -20 | -185 | -95 |
| Q | take1V | 2 | 6 | 10 | +33 | -185 | -95 |
| Q | take2V | 2 | 6 | 8 | +47 | -185 | -95 |
| Q | stop | 2 | 7 | 11 | -36 | -113 | -49 |
| Q | take1V+stop | 2 | 6 | 20 | +35 | -89 | -49 |
| Q | take2V+stop | 2 | 6 | 15 | +49 | -113 | -49 |
| Q | switch-all | 2 | 8 | 7 | -20 | -185 | -95 |
| Q | switch-20 | 2 | 8 | 14 | +55 | -122 | -49 |
| PTB | h6c | 2 | 5 | 3 | +15 | -214 | -67 |
| PTB | take1V | 2 | 5 | 3 | +8 | -214 | -67 |
| PTB | take2V | 2 | 5 | 3 | +17 | -214 | -67 |
| PTB | stop | 2 | 4 | 4 | +29 | -205 | -60 |
| PTB | take1V+stop | 2 | 4 | 4 | +11 | -205 | -60 |
| PTB | take2V+stop | 2 | 4 | 4 | +22 | -205 | -60 |
| PTB | switch-all | 2 | 5 | 3 | +15 | -214 | -67 |
| PTB | switch-20 | 2 | 5 | 3 | +15 | -214 | -67 |

(`a8-month.csv`: every coin.) Reading per coin:
- **UAI** — the cluster stays (4 fills in one ms in h6c, stop and both switches; 8 / 6 with a take, because the rungs freed by a take re-fill together at the next second; the most same-side positions open 10 → 9). The loss of the 18 fills ≥ 10 V from the centre: −1 602 $ → −292 (take 1 V, 42 fills) / −266 (take 1 V + stop, 44 fills); the stop alone −1 193 (24 fills); the switches −1 600 / −1 577 = not removed. The worst minute −793 → −239 / −332.
- **AGT** — take 2 V −38 against −73, take 1 V −48; the stop alone −73 (unchanged); both switches are worse (−112 / −106). **AIN** — the stop makes the ≥ 10 V fills lose (+37 → −143), the takes keep them plus (+22 / +44). **Q** — −20 → +33 (take 1 V), +47 (take 2 V), +55 (switch-20). **PTB** — +15 → +8 / +17 / +29 (stop alone); **BULLA** +18 → +7 / +15 / +18 (stop) / +11 / +18 (switch-20); **BR** +33 → +23 / +22 / +33.
- Not removed in any variant: the first-millisecond cluster, the stack of same-side positions (a take frees a rung, it fills again), and the worst fill of the stop-less rules (−168 UAI, −95 Q, −67 PTB). A cap of the stack (H9) is the lever on the count; the take is the lever on the loss per fill.

The A8 case itself, fill by fill under every variant, is the next section.

## The owner's case: UAI 08.11 01:20 UTC — «а вот такую хуйню он не хочет пофиксить? по факту ликвидация. че в сделке делаем?»

**What `how = 0` means here:** the exit is a maker limit order resting at the live Kalman centre (re-pegged every grid second); it fills when a print goes through the centre by more than half a tick. The centre lags the price, so in a fall this is not a bounce: the order sits far above the market and the exit comes only when the centre has slid down to the price — here 0.0814 at 01:34:03.711, 650–808 s after the entries. Nothing in rule 0 closes a position early: no stop, no clock, no cap; that is the «ликвидация». h6c's ten buys, exactly as the owner listed them (4 at 0.1224…0.1217 at 01:20:35.746, 5 at 0.1206…0.1170 at 01:21:00, 1 at 0.1042 at 01:23:13):

| # | rung (x V10) | entry UTC | entry price | exit UTC | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|
| 1 | 0.5 | 01:20:35.746 | 0.1224 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 808.0 | -168 |
| 2 | 1 | 01:20:35.746 | 0.1222 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 808.0 | -167 |
| 3 | 1.5 | 01:20:35.746 | 0.1219 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 808.0 | -166 |
| 4 | 2 | 01:20:35.746 | 0.1217 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 808.0 | -166 |
| 5 | 3 | 01:21:00.387 | 0.1206 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 783.3 | -163 |
| 6 | 4 | 01:21:00.387 | 0.1202 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 783.3 | -162 |
| 7 | 6 | 01:21:00.387 | 0.1194 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 783.3 | -159 |
| 8 | 8 | 01:21:00.387 | 0.1186 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 783.3 | -157 |
| 9 | 12 | 01:21:00.390 | 0.1170 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 783.3 | -152 |
| 10 | 16 | 01:23:13.810 | 0.1042 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 649.9 | -110 |

The same window under every variant (`uai-2026-11-08-episode.md`: every fill with entry and exit time and price, how, hold and $, for all 8 variants; entries 01:15–01:40 UTC, all buys):

| variant | fills | maker take (how 7): n, $ | stop (how 8): n, $ | taker at arrival (how 1): n, $ | centre exit (how 0): n, $ | total $ | worst fill $ | first / last exit UTC |
|---|---|---|---|---|---|---|---|---|
| h6c | 10 | 0, +0 | 0, +0 | 0, +0 | 10, -1569 | -1569 | -168 | 01:34:03 / 01:34:03 |
| take1V | 31 | 25, +72 | 0, +0 | 2, +16 | 4, -417 | -329 | -165 | 01:20:38 / 01:34:03 |
| take2V | 23 | 16, +81 | 0, +0 | 2, +16 | 5, -655 | -558 | -168 | 01:20:56 / 01:34:03 |
| stop | 16 | 0, +0 | 9, -606 | 0, +0 | 7, -555 | -1160 | -110 | 01:23:13 / 01:34:03 |
| take1V+stop | 33 | 26, +77 | 1, -51 | 2, +16 | 4, -345 | -303 | -93 | 01:20:38 / 01:34:03 |
| take2V+stop | 27 | 17, +91 | 3, -157 | 2, +16 | 5, -420 | -470 | -93 | 01:20:56 / 01:34:03 |
| switch-all | 10 | 0, +0 | 0, +0 | 0, +0 | 10, -1569 | -1569 | -168 | 01:34:03 / 01:34:03 |
| switch-20 | 10 | 0, +0 | 0, +0 | 0, +0 | 10, -1569 | -1569 | -168 | 01:34:03 / 01:34:03 |

Reading:
- **K8 take (1 V, 2 V):** the bounce exists in the first seconds and the take banks it: under take 1 V 25 of 31 fills close by the take within 0–23 s at +2 … +8 $ each (two more are taker at arrival, +16 $), and 4 positions still ride to 0.0814 (−417 $: the 0.1216 buy of 01:21:00 and three at 0.0985…0.0971 of 01:25:05) = −329 $. The entries are the same (the 4 in one millisecond and the 5 of 01:21:00 are bought); the loss is cut because most of the stack leaves with a few dollars before the fall resumes, and the ladder then re-buys the lower price (21 fills more than h6c). **It does not remove the «ликвидация» of a position whose take is not reached: that one still goes to 0.0814 (−81 … −165 $).** Take 2 V: 16 takes, 5 positions to 0.0814, −558 $.
- **K4 stop (alone):** the first nine fills are stopped at 01:23:13–01:25:29 at 0.1092 … 0.0935 (−32 … −101 $ each, −606 $ together, against −152 … −168 $ for the same entries under h6c), then the re-armed rungs buy lower (0.1001 … 0.0856); with the original 0.1042 buy of 01:23:13, 7 positions run to 0.0814 (−555 $): −1 160 $. **The stop is in the trade's own unit (2 × entry-to-centre) and that unit grows with the fall: a fill bought deep has its stop below where the price ends (0.0814), it never fires.**
- **Take 1 V + stop:** 26 takes +77 $, 1 stop −51 $, 2 taker at arrival +16 $, 4 centre exits −345 $: −303 $, worst fill −93 $ (against −168); the deep ones (0.1000 … 0.0971 at 01:25:05) are the ones the stop cannot reach.
- **The switches** buy the same ten fills and take the far target for each (no fill of the stack was resolved under every rule when they were decided; the coin's earlier fills said «far»): −1 569 $, unchanged.
- **What the variants do not do, and what is untested:** none of them closes a position that is 20–33 % under its entry with the centre still far above; the take needs a bounce, the stop in the trade's own unit cannot see a fall that moves the centre away. A stop in a unit that does not grow with the fall (the leg speed V₁₀, or a share of the price), a time stop, or the stack cap of H9 (cap 3: UAI −605 $) are the levers on this exact episode — not run here (Next 1).

## The critic's A9 — order messages

The critic counted 20 rungs re-pegged every gate-active second (UAI 19 814 s → 396 k messages for 38 fills). Here the ladder is **counted as place / amend**: a rung order exists in a gate-active second (finite positive unit, above the coin's floor) and its level differs from the previous second's or it was not resting; the critic's bound is kept in its own column. The exit side is **measured per fill in the kernel**: the resting exit order placed once and amended in every grid second its level changes (the live centre moves, the take at its own price does not), a taker exit at arrival is one market order, a stop adds two (the stop order and the cancel of the resting exit). Run windows that start in the month; a rung inside a position sends no entry order (ignored: an upper bound, the same for every variant).

| coin | variant | fills | gate-active s | ladder, the critic's bound (20 x s) | ladder place / amend | exit-side messages | total (amends + exit) | total / h6c |
|---|---|---|---|---|---|---|---|---|
| UAI | h6c | 38 | 19814 | 396280 | 80773 | 6931 | 87704 | 1.00 |
| UAI | take1V | 64 | 19814 | 396280 | 80773 | 1253 | 82026 | 0.94 |
| UAI | take2V | 52 | 19814 | 396280 | 80773 | 2227 | 83000 | 0.95 |
| UAI | stop | 44 | 19814 | 396280 | 80773 | 5480 | 86253 | 0.98 |
| UAI | take1V+stop | 66 | 19814 | 396280 | 80773 | 1181 | 81954 | 0.93 |
| UAI | take2V+stop | 56 | 19814 | 396280 | 80773 | 1704 | 82477 | 0.94 |
| UAI | switch-all | 38 | 19814 | 396280 | 80773 | 6473 | 87246 | 0.99 |
| UAI | switch-20 | 40 | 19814 | 396280 | 80773 | 6299 | 87072 | 0.99 |
| BR | h6c | 7 | 11966 | 239320 | 54085 | 419 | 54504 | 1.00 |
| BR | take1V | 11 | 11966 | 239320 | 54085 | 11 | 54096 | 0.99 |
| BR | take2V | 8 | 11966 | 239320 | 54085 | 49 | 54134 | 0.99 |
| BR | stop | 7 | 11966 | 239320 | 54085 | 433 | 54518 | 1.00 |
| BR | take1V+stop | 11 | 11966 | 239320 | 54085 | 33 | 54118 | 0.99 |
| BR | take2V+stop | 8 | 11966 | 239320 | 54085 | 65 | 54150 | 0.99 |
| BR | switch-all | 7 | 11966 | 239320 | 54085 | 419 | 54504 | 1.00 |
| BR | switch-20 | 7 | 11966 | 239320 | 54085 | 419 | 54504 | 1.00 |
| BULLA | h6c | 43 | 8529 | 170580 | 60308 | 4785 | 65093 | 1.00 |
| BULLA | take1V | 47 | 8529 | 170580 | 60308 | 1255 | 61563 | 0.95 |
| BULLA | take2V | 45 | 8529 | 170580 | 60308 | 2204 | 62512 | 0.96 |
| BULLA | stop | 43 | 8529 | 170580 | 60308 | 4624 | 64932 | 1.00 |
| BULLA | take1V+stop | 47 | 8529 | 170580 | 60308 | 1115 | 61423 | 0.94 |
| BULLA | take2V+stop | 45 | 8529 | 170580 | 60308 | 2047 | 62355 | 0.96 |
| BULLA | switch-all | 45 | 8529 | 170580 | 60308 | 3169 | 63477 | 0.98 |
| BULLA | switch-20 | 44 | 8529 | 170580 | 60308 | 4417 | 64725 | 0.99 |
| AGT | h6c | 47 | 20764 | 415280 | 85994 | 9778 | 95772 | 1.00 |
| AGT | take1V | 68 | 20764 | 415280 | 85994 | 700 | 86694 | 0.91 |
| AGT | take2V | 56 | 20764 | 415280 | 85994 | 1515 | 87509 | 0.91 |
| AGT | stop | 48 | 20764 | 415280 | 85994 | 9652 | 95646 | 1.00 |
| AGT | take1V+stop | 68 | 20764 | 415280 | 85994 | 803 | 86797 | 0.91 |
| AGT | take2V+stop | 57 | 20764 | 415280 | 85994 | 1402 | 87396 | 0.91 |
| AGT | switch-all | 49 | 20764 | 415280 | 85994 | 7329 | 93323 | 0.97 |
| AGT | switch-20 | 52 | 20764 | 415280 | 85994 | 6759 | 92753 | 0.97 |
| AIN | h6c | 165 | 23996 | 479920 | 159059 | 18066 | 177125 | 1.00 |
| AIN | take1V | 201 | 23996 | 479920 | 159059 | 2835 | 161894 | 0.91 |
| AIN | take2V | 180 | 23996 | 479920 | 159059 | 6585 | 165644 | 0.94 |
| AIN | stop | 171 | 23996 | 479920 | 159059 | 15840 | 174899 | 0.99 |
| AIN | take1V+stop | 211 | 23996 | 479920 | 159059 | 2344 | 161403 | 0.91 |
| AIN | take2V+stop | 189 | 23996 | 479920 | 159059 | 5376 | 164435 | 0.93 |
| AIN | switch-all | 190 | 23996 | 479920 | 159059 | 5795 | 164854 | 0.93 |
| AIN | switch-20 | 173 | 23996 | 479920 | 159059 | 12251 | 171310 | 0.97 |
| Q | h6c | 98 | 10938 | 218760 | 72536 | 14674 | 87210 | 1.00 |
| Q | take1V | 123 | 10938 | 218760 | 72536 | 4240 | 76776 | 0.88 |
| Q | take2V | 106 | 10938 | 218760 | 72536 | 7517 | 80053 | 0.92 |
| Q | stop | 111 | 10938 | 218760 | 72536 | 10805 | 83341 | 0.96 |
| Q | take1V+stop | 151 | 10938 | 218760 | 72536 | 1522 | 74058 | 0.85 |
| Q | take2V+stop | 127 | 10938 | 218760 | 72536 | 3935 | 76471 | 0.88 |
| Q | switch-all | 98 | 10938 | 218760 | 72536 | 14257 | 86793 | 1.00 |
| Q | switch-20 | 106 | 10938 | 218760 | 72536 | 11784 | 84320 | 0.97 |
| PTB | h6c | 23 | 6296 | 125920 | 44102 | 3181 | 47283 | 1.00 |
| PTB | take1V | 23 | 6296 | 125920 | 44102 | 1259 | 45361 | 0.96 |
| PTB | take2V | 23 | 6296 | 125920 | 44102 | 1579 | 45681 | 0.97 |
| PTB | stop | 24 | 6296 | 125920 | 44102 | 2608 | 46710 | 0.99 |
| PTB | take1V+stop | 24 | 6296 | 125920 | 44102 | 748 | 44850 | 0.95 |
| PTB | take2V+stop | 24 | 6296 | 125920 | 44102 | 1039 | 45141 | 0.95 |
| PTB | switch-all | 23 | 6296 | 125920 | 44102 | 3181 | 47283 | 1.00 |
| PTB | switch-20 | 23 | 6296 | 125920 | 44102 | 2741 | 46843 | 0.99 |

(`messages-month.csv`: every coin.) Reading: **the take 1 V removes 71–97 % of the exit-side messages** (UAI 6 931 → 1 253, AIN 18 066 → 2 835, Q 14 674 → 4 240, BR 419 → 11: a take is one static order, the far exit is re-pegged every second for 13 minutes), the stop adds 2 a fill, and the **total falls only 0–15 %** (UAI ×0.94, AIN ×0.91, Q ×0.88 for take 1 V, ×0.85 with the stop) because the ladder is 83–99 % of the messages (UAI 80 773 of 87 704, AIN 159 059 of 177 125, Q 72 536 of 87 210). The ladder's own amends are 3–5 times fewer than the critic's bound (UAI 80 773 against 396 280, AIN 159 059 against 479 920) and are not touched by any variant: an amend only when the level moved by more than a few ticks is the lever on A9, not run here.

## Switch — what it chose (`switch-usage-month.csv`: fills by rule, every coin)

switch-all: AIN 0 far / 69 take 1 V / 121 take 2 V (it left the far target at once and paid −24 %); UAI 21 far / 17 take 2 V + stop; BULLA 18 far / 27 take 2 V; AGT 31 far / 18 take 1 V; Q 91 far / 4 take 1 V / 3 take 1 V + stop. switch-20: AIN 81 far / 20 / 47 / 25 take 1 V + stop; UAI 21 far / 18 take 1 V / 1; Q 80 far / 4 take 1 V / 19 take 1 V + stop / 3 take 2 V + stop. **Why UAI is not helped:** the 10 fills of 08.11 were all on the far target (exits 10 / 0 / 0 / 0 / 0 in the case table); the ten entered in 3 minutes, no fill of that stack was resolved under every rule at any of their decision times, and the coin's earlier resolved fills said «far».

## Chart per coin (`png/<COIN>.png`)

Running realised $ by exit time of every variant over the month and the drawdown of h6c / switch-all / switch-20 below: AGT, AIN, ARIA, BR, BULLA, EPIC, ICNT, IRYS, PTB, Q, TRUTH, UAI.

## Not done, caveats

- **One month, seen data, no null, 8 variants looked at** (6 fixed rules, 2 switches; the take sizes 1 V and 2 V, the stop 2 ×, the switch constants 10 and 20 are the brief's and were not tuned) plus the earlier runs of this task: run 1 (3 shards, 450 s) with the same-millisecond re-arm artefact — discarded after reading Q's fills; run 2 (295 s) = the final fills without the message counts. The fixed rules are a per-coin reading by hindsight, not a result of the switch.
- **UAI's loss is one burst.** The take and the stop change the fills of one stack; four losing days of eleven is the critic's reading for the run windows, the table above is the month.
- The stop is a taker 4 ms after the first print at its level, so a gap goes through it (UAI's worst fill is −93 $ with the stop); the take is a maker through half a tick, no queue, no capacity; the reaction (taker) entries are not checked against a book (A5 of the critic). Funding not counted (no hold over 30 min).
- Messages: the exit side is measured, the ladder is the place / amend count with the rungs inside positions ignored; run windows by start date, fills by window start (the tables by entry date) — a window that straddles 14.10 or 13.11 is counted whole in the messages.
- The unopened window 14.11–13.12.2026 was not run.
- The first-run artefact is the cost of a **re-arm convention**: after a take or a stop the rung re-arms at the next decision second, after the h6c exits at the next print. Another convention (a cool-down per rung, a block until the leg fades = H1) would change the take variants; not run.

## Next

1. **The stop in a unit that does not grow with the fall** (V₁₀ of the fill second, or a share of the entry price, or a time stop) on the UAI 08.11 stack, and **a switch that reads the stack in the moment**, not the coin's old money: the take (1 V) from the second same-side open position on (H9's count as the trigger), or the mark-to-market of the open virtual far fills against the realised take — the 08.11 stack gives no resolved fill for 650 s but its first four fills are open and marked against the price within seconds. Run on the same fills; one coin-level kill test: UAI's month above −500 with BR, BULLA, AGT unchanged.
2. **A9 lever:** amend a rung only when its level moved by more than k ticks (or its unit by more than a share); count the fills it loses.
3. Take the size from the coin's own earlier far fills' MFE (the critic's M1: median V, bounce size) instead of 1 V / 2 V.
4. K8 + H9 cap 3 (the cap on the count, the take on the loss per fill) on the same windows.
5. The unopened window 14.11–13.12 after one registered protocol with the trial count carried.

## Trades-tab layer `wk-k8` (switch-20)

732 fills of switch-20 (variant 187; entries 14.10–13.11.2026 — the month only, 26 coins) exported by `wick_trades_export.py --layers k8` from the run dir `k8-leg-take` (srv `/data/tk1125/wick-layers/src/k8-leg-take`, written by `wick_k8_agg.py layer`; the csv keeps the exporter's name `per-coin-last-2-months.csv`, the file holds the month): per-coin `k8_usd` reconciled to the cent before any write (max |page − csv| = 0.0 $), $ to the cent 732 / 732, page sum = stored $ 732 / 732 (Σ $ 69.51, the page check, not a result), a tape print at the exact entry and exit ms 732 / 732; export 59 s (`export.log`). Exit kinds on the page: «лимит на цели» (how 0), «лимит на ближайшем отскоке» (the take, how 7), «жёсткий стоп, тейкер» (the stop, how 8 → page code 5), «тейкер: цель уже пройдена» (how 1). **The layer is ONE variant — switch-20, shown for display, not as a winner; the fills of all eight are in `fills.csv.gz`.**
**Published.** Before publishing the live `TR_RUNS` was read from the served `trades.js` (21 entries: base … h9, wk-k1, wk-k23; VERSION 21:43 UTC; `live-tr-runs-before-publish.txt`) and read again right before the upload (unchanged); the app was published with the same 21 + `wk-k8` (`publish.sh --no-restart` from `d93dba856`, md5 of all 20 files = the SHA); afterwards the served `TR_RUNS` has 22 entries, the first 21 identical and in the same order, and `data/runs/wk-k8`, `wk-k23`, `wk-k1`, `wk-h9`, `wk-h8` answer 200 (`#trades/wk-k8/0`). Master moved (K1 and K2+K3 landed) during the work: merged into the branch, the registry (`wick_page_layers.json`, `wick_trades_export.LAYERS`, `LAYER_ORDER`, `App.tsx` `TR_RUNS`) = master + k8.

## Wall

Run (8 variants in one pass, 5 713 windows, 88 coins, 34 347 fills) **301 s on 4 shards** of a shared srv (load 4–9 of 8); base 433 s of the critic's 11-variant probe over the same 5 713 windows on 4 processes (37.6 s a variant against 39.4 s: 0.70× for 8 of 11 variants); smoke 63 s (3 coins, with the numba compile); aggregation 38 s; charts 42 s; tests 18 s.

## Pre-check

`test_wick_k8.py` 7 passed (srv): the exit with no take and no stop = `exit_trade3` (net, exit print, how), the far rule = `machines4` fill by fill, a hand-made tape for the take (how 7) and the stop (how 8), the switch's pick (only fills resolved at td, ties keep far, last-n), the re-arm on the next grid second. The what-if of the critic reproduced from the fills (AIN +547 / +840, BULLA +42 / +122, UAI +108 / −209 against the critic's +547 / +841, +42 / +122, +108 / −207). `python tools/kb.py check`: 1 077 cards, 0 errors.

## Files

`fills.csv.gz` (all 8 variants, settings 180–187, columns of the h6c fills + `rule` (the exit rule of the fill), `mfe`, `mae` (bps), `t_res`, `nmsg`), `risk-month.csv` (coin × variant: fills, usd, max_open, capital, net_pct, dd_usd, dd_pct, worst_pct, worst_usd, max_loss_run, mfe_med_pct, mae_med_pct, cap_h6c, net_pct_h6c_cap, dd_pct_h6c_cap), `tables-month.md`, `key-coins-month.md`, `counts-month.md`, `a8-month.csv`, `a8-uai-2026-11-08.md` (the window summary), `uai-2026-11-08-episode.md` (every fill of the owner's case under every variant), `messages-month.csv`, `switch-usage-month.csv`, `whatif-vs-real-month.csv`, `reconcile.csv`, `run.log`, `export.log`, `live-tr-runs-before-publish.txt`, `png/`. Code: `tools/p42/tk1125/wick_k8.py` (run), `wick_k8_kernel.py`, `wick_k8_agg.py` (tables, A8, A9, charts, layer), `run_wick_k8.sh`, `test_wick_k8.py`.
