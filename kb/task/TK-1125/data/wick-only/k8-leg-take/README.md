# TK-1125 K8 / K4 / switch on h6c — a first maker take, an insurance stop, a per-coin switch, with the guard «one order per price» (executor, 18.12.2026)

**Result (label: direction; seen data, ONE month 14.10–13.11.2026, a description, nothing registered, no critic record).** The per-coin switch as built does **not** remove the UAI loss: UAI −1 491 → −1 517 $ (switch-all and switch-20 pick the same fills); the ten fills of the 08.11 stack are taken within 3 minutes and none of them is resolved under every rule in that time, so the switch sees only UAI's earlier fills. A take at 1 V **with** the stop, fixed for the coin by hindsight, does cut it: UAI −223 $, drawdown 1 576 → 345 $, worst fill −168 → −93 $, losses in a row 10 → 4 — and it costs AIN −57 %, BULLA −60 %, AGT −60 %, BR −52 % of their month. switch-20 keeps BR (+84 = +84) and cuts BULLA +173 → +125 (−28 %) and AGT +119 → +92 (−23 %). **The owner's case, UAI 08.11 01:20 UTC («по факту ликвидация»): h6c 10 buys, one centre exit at 0.0814 at 01:34:03.711, −1 569 $; take 1 V −333 $, take 1 V + stop −307 $, stop alone −1 160 $, both switches −1 569 $ (the same ten fills) — shown fill by fill below.** **The guard (owner: «почему некоторые сделки задвоены некоторые затроены?» → «ну да добавляй эту проблему»): rungs that landed on one price are now ONE order — h6c's 35 groups of 2–5 fills of different rungs at one coin, side, price and second (89 fills) become 0; per coin the month loses 21 fills on AIN (+980 → +822 $: the doubled fills were winners), 11 on EPIC, 7 on BULLA, 4 on UAI, 3 on LIGHT, 3 on PTB, 2 on AKE, 1 on ICNT — every number below is WITH the guard, the table «Guard» gives with and without.** Every number is one coin, no pooled sum, no average; the earlier days are only the walk-forward history of the switch and of the coin's floor (owner: «причем тут 9 месяцев если я говорил вообще про один?»).

Owner words: «Мпп мпу и все все если есть с графиками то отдавай» · «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» · «лимитки следуют за ценой» · «помнишь что главное турбо скорость везде всегда?» · «а нужно чтобы он не денег добавил а идиотизма сократил» · «почему некоторые сделки задвоены некоторые затроены?».
Thesis (brief): a first maker take at 1–2 leg speeds (V₁₀) above the entry, plus an insurance stop at 2 × the entry-to-centre distance, both switched per coin in the moment from the coin's own earlier fills, removes the UAI-type giveback (16 of 18 losers were in profit first) without cutting BR, BULLA or AGT. **Reading: partly — the thesis' first half is met by the fixed take, not by the switch; the second half holds for BR only (switch-20: BR 0, BULLA −28 %, AGT −23 %).**
Source: `docs/research/reviews/tk1125-turbo-critic-2026-12-18-h6c.md` (K4, K8, A8, A9, §6) on `t3/tk1125-h6c-turbo-critic-review` @ 2de77a416.

## The one caveat that changes the decision

**The critic's what-if numbers for the take (UAI +108, AIN +547, BULLA +42) are reproduced to the dollar from the h6c fills (the run without the guard, `reconcile-noguard.csv`), but a real run with the rungs re-armed gives other numbers** (`whatif-vs-real-month.csv`, on the guarded fills): take 1 V, month — UAI +96 what-if → −249 real, AIN +501 → +551, BULLA +41 → +77, AGT +49 → +114, BR +20 → +40. A freed rung fills again in the same leg, and in UAI's break that re-fill is the open risk the critic named. **Two artefacts of the re-arm were found and fixed before this run:** (1) my first version re-armed a freed rung at the next print and re-filled the same level in the same millisecond (Q, stop only: 145 fills on 18.10 alone, −2 788 $, 115 losses in a row in the month); (2) the verifier found the same thing for a take exit that is a taker at arrival (how 1: 333 same-ms re-fills; BR take 1 V $41 of $57 came from them). **Now a rung freed by a take, a stop or an at-arrival taker under a take / stop rule re-arms at the next decision second** (as the cap re-arm of H9); the exits of h6c (the live centre) keep «next print», so variant 0 is the stored h6c fill by fill when the guard is off. **Check on the final fills: groups of one rung filled again at the same price in the same calendar second = 0 in all 8 variants, with and without the guard** (`refill-month.csv`, `refill-noguard-month.csv`).

## What was run

Same windows, frozen variant, selector, gate, floor, tape and ladder as h6c (setting 13 of `wick_h6.py`: leg-speed depth V₁₀, 10 rungs a side, the coin's own floor, 500 $, 4 ms, maker 1.4 / taker 3.5 bps); 5 713 windows, 88 coins with a fill, 8 variants in one pass, every one a **real run** (a freed rung fills again). The code is `tools/p42/tk1125/wick_k8.py`, `wick_k8_kernel.py` (an event merge of the 2 × 10 rungs as `wick_h9_kernel.machines7`; the exit and the guard are new), `wick_k8_agg.py`.
- **Exit rules.** 0 far = h6c (the live Kalman centre, re-pegged every second). 1 take 1 V, 2 take 2 V: a maker limit at entry + k × V₁₀ (V₁₀ of the fill second, price units), ONE resting order = the nearer of the take and the live-centre target. 3 stop: a print at or beyond entry − 2 × (centre at the fill − entry) sends a market order that arrives 4 ms later, the first print at or after is the exit (taker 3.5 bps). 4 / 5 = take 1 V / 2 V + the stop.
- **Variants.** 180 = rule 0 (h6c; **with the guard off it is reconciled to `h6-fills.csv.gz`: 3 907 / 3 907 fills, 88 coins, max |Δnet| 0.0 bps, max |Δt_out| 0 ms — `reconcile-noguard.csv`; with the guard on: 3 555 fills, 3 529 of them identical to a stored fill (Δ 0.0), 378 stored fills removed, 26 fills that a suppressed rung takes later — `reconcile.csv`**), 181–185 = rules 1–5 fixed for every fill, 186 = switch-all, 187 = switch-20.
- **Guard — one order per price** (`guard = 1`, the default of this run). A candidate fill of a rung is NOT taken when ANOTHER rung of the same side has taken the same price in the same grid second (the nearer rung, the earlier print wins; limit entries that land on one tick, reaction entries that fire on one print); the rung is armed fresh at the next grid second. It is applied to every variant, and to the ladder's message count (a rung on the level of a nearer rung sends no order). The same rung filling again after its own exit is not the guard (see the caveat).
- **Switch (per coin, in the moment).** At the decision time td = t_fill − 4 ms of every candidate fill the exit rule is the one with the best sum of net bps over the coin's OWN earlier fills of this very run that are **resolved at td under every rule** (each fill's exit under each of the 6 rules is simulated on its own prints; the fill counts only when the last rule has exited before td — one set of fills for all rules, prints and fills before td only). Rule 0 unless ≥ 10 fills are resolved and another rule beats it strictly. switch-all = all resolved fills of the coin (the earlier windows included), switch-20 = the 20 latest resolved. 10 and 20 were fixed before the run and not tuned.
- Capital of a coin = the most positions open at one moment (both sides) × 500 $, per variant (own capital: a faster exit holds fewer positions at once) **and** the h6c capital (`net % h6c cap`: the same denominator for every variant). Drawdown = the largest fall of the running realised $ by exit time. MFE / MAE = the best / worst price from the arrival of the exit order to the exit print, % of the entry price, before fees (the critic's definition; MAE as a positive number); they are measured up to each variant's own exit, so a take shortens both.

## Guard — fills removed and $ with / without it, per coin (month)

Coins where the guard removes a fill of h6c (`guard-month.md` / `guard-month.csv`: every coin and every variant, with drawdown, worst fill and losses in a row):

| coin | h6c fills without / with | removed | h6c $ without / with | drawdown $ without / with | losses in a row without / with | take 1 V + stop: fills, $ without / with | switch-20: fills, $ without / with |
|---|---|---|---|---|---|---|---|
| AIN | 165 / 144 | 21 | +980 / +822 | 65 / 65 | 9 / 6 | 202 / 174, +280 / +355 | 171 / 150, +889 / +720 |
| EPIC | 28 / 17 | 11 | +68 / +58 | 16 / 4 | 7 / 2 | 28 / 17, +28 / +30 | 28 / 17, +68 / +58 |
| BULLA | 43 / 36 | 7 | +201 / +173 | 41 / 41 | 3 / 3 | 45 / 38, +70 / +69 | 43 / 36, +153 / +125 |
| UAI | 38 / 34 | 4 | -1469 / -1491 | 1569 / 1576 | 10 / 10 | 63 / 59, -210 / -223 | 39 / 35, -1496 / -1517 |
| PTB | 23 / 20 | 3 | -265 / -276 | 309 / 309 | 6 / 6 | 24 / 21, -267 / -272 | 23 / 20, -268 / -278 |
| LIGHT | 4 / 1 | 3 | -61 / -15 | 61 / 15 | 4 / 1 | 5 / 2, +74 / +38 | 4 / 1, -61 / -15 |
| AKE | 5 / 3 | 2 | +30 / +19 | 0 / 0 | 0 / 0 | 5 / 3, +9 / +7 | 5 / 3, +30 / +19 |
| ICNT | 15 / 14 | 1 | -35 / -43 | 104 / 104 | 6 / 6 | 21 / 20, +14 / +12 | 15 / 14, -35 / -43 |

The groups it removes: fills of DIFFERENT rungs of one coin and side at one price in one calendar second, h6c, month — 35 groups, 89 fills without the guard, 0 with it:

| coin | groups without | fills in them | groups with | fills in them |
|---|---|---|---|---|
| AIN | 14 | 36 | 0 | 0 |
| EPIC | 7 | 19 | 0 | 0 |
| BULLA | 5 | 12 | 0 | 0 |
| UAI | 2 | 6 | 0 | 0 |
| PTB | 3 | 6 | 0 | 0 |
| AKE | 2 | 4 | 0 | 0 |
| LIGHT | 1 | 4 | 0 | 0 |
| ICNT | 1 | 2 | 0 | 0 |

Reading: the doubled fills were **not** dead weight — on AIN they were winners (h6c +980 → +822 $; take 1 V + stop goes the other way, +280 → +355 $, and its drawdown falls 221 → 77), on EPIC +68 → +58, BULLA +201 → +173; on UAI the removed fills had made +21 $ (−1 469 → −1 491 with the guard); LIGHT −61 → −15 (4 fills → 1). The 08.11 UAI stack is untouched: its four same-millisecond fills sit on four different prices (0.1224, 0.1222, 0.1219, 0.1217), so «one order per price» does not collapse them; that stack is A8, not a doubled fill. Losses in a row fall with the guard on AIN (9 → 6) and EPIC (7 → 2); the h6c drawdown falls on EPIC 16 → 4 and LIGHT 61 → 15 and rises on UAI 1 569 → 1 576; no other coin moves it by more than 1 $ (the table above, `guard-month.csv`).

## Per coin — month 14.10–13.11.2026 (the five coins of the thesis, with the guard)

| coin | variant | fills | net $ | capital $ | net % own cap | net % h6c cap | drawdown $ | drawdown % own cap | worst fill $ (% of 500 $) | losses in a row | median MFE / MAE % |
|---|---|---|---|---|---|---|---|---|---|---|---|
| UAI | h6c | 34 | -1491 | 5000 | -29.8 | -29.8 | 1576 | 31.5 | -168 (-33.5 %) | 10 | 1.55 / 4.91 |
| UAI | take1V | 57 | -249 | 4500 | -5.5 | -5.0 | 417 | 9.3 | -165 (-33.1 %) | 4 | 0.95 / 0.90 |
| UAI | take2V | 46 | -493 | 4500 | -11.0 | -9.9 | 655 | 14.6 | -168 (-33.5 %) | 5 | 1.37 / 1.61 |
| UAI | stop | 40 | -1082 | 4500 | -24.0 | -21.6 | 1167 | 25.9 | -110 (-21.9 %) | 16 | 1.55 / 6.33 |
| UAI | take1V+stop | 59 | -223 | 4500 | -4.9 | -4.5 | 345 | 7.7 | -93 (-18.6 %) | 4 | 0.95 / 0.90 |
| UAI | take2V+stop | 50 | -406 | 4500 | -9.0 | -8.1 | 518 | 11.5 | -93 (-18.6 %) | 5 | 1.28 / 1.82 |
| UAI | switch-all | 35 | -1517 | 5000 | -30.3 | -30.3 | 1576 | 31.5 | -168 (-33.5 %) | 10 | 1.23 / 2.26 |
| UAI | switch-20 | 35 | -1517 | 5000 | -30.3 | -30.3 | 1576 | 31.5 | -168 (-33.5 %) | 10 | 1.23 / 2.26 |
| BR | h6c | 7 | +84 | 1000 | +8.4 | +8.4 | 0 | 0.0 | 4 (0.9 %) | 0 | 2.91 / -0.00 |
| BR | take1V | 7 | +40 | 1000 | +4.0 | +4.0 | 0 | 0.0 | 2 (0.5 %) | 0 | 0.71 / -0.00 |
| BR | take2V | 7 | +53 | 1000 | +5.3 | +5.3 | 0 | 0.0 | 3 (0.6 %) | 0 | 1.37 / -0.00 |
| BR | stop | 7 | +84 | 1000 | +8.4 | +8.4 | 0 | 0.0 | 4 (0.9 %) | 0 | 2.91 / -0.00 |
| BR | take1V+stop | 7 | +40 | 1000 | +4.0 | +4.0 | 0 | 0.0 | 2 (0.5 %) | 0 | 0.71 / -0.00 |
| BR | take2V+stop | 7 | +53 | 1000 | +5.3 | +5.3 | 0 | 0.0 | 3 (0.6 %) | 0 | 1.37 / -0.00 |
| BR | switch-all | 7 | +84 | 1000 | +8.4 | +8.4 | 0 | 0.0 | 4 (0.9 %) | 0 | 2.91 / -0.00 |
| BR | switch-20 | 7 | +84 | 1000 | +8.4 | +8.4 | 0 | 0.0 | 4 (0.9 %) | 0 | 2.91 / -0.00 |
| BULLA | h6c | 36 | +173 | 2500 | +6.9 | +6.9 | 41 | 1.6 | -22 (-4.4 %) | 3 | 1.40 / 1.13 |
| BULLA | take1V | 38 | +77 | 2500 | +3.1 | +3.1 | 39 | 1.6 | -22 (-4.4 %) | 3 | 0.67 / 0.55 |
| BULLA | take2V | 37 | +136 | 2500 | +5.5 | +5.5 | 33 | 1.3 | -22 (-4.4 %) | 3 | 1.29 / 0.80 |
| BULLA | stop | 36 | +165 | 2500 | +6.6 | +6.6 | 41 | 1.6 | -30 (-5.9 %) | 3 | 1.40 / 1.02 |
| BULLA | take1V+stop | 38 | +69 | 2500 | +2.8 | +2.8 | 39 | 1.6 | -30 (-5.9 %) | 3 | 0.67 / 0.55 |
| BULLA | take2V+stop | 37 | +128 | 2500 | +5.1 | +5.1 | 33 | 1.3 | -30 (-5.9 %) | 3 | 1.29 / 0.80 |
| BULLA | switch-all | 37 | +135 | 2500 | +5.4 | +5.4 | 33 | 1.3 | -22 (-4.4 %) | 3 | 1.31 / 0.82 |
| BULLA | switch-20 | 36 | +125 | 2500 | +5.0 | +5.0 | 41 | 1.6 | -30 (-5.9 %) | 3 | 1.40 / 1.13 |
| AGT | h6c | 47 | +119 | 3000 | +4.0 | +4.0 | 135 | 4.5 | -35 (-7.1 %) | 4 | 2.05 / 4.50 |
| AGT | take1V | 66 | +114 | 3000 | +3.8 | +3.8 | 121 | 4.0 | -34 (-6.8 %) | 5 | 0.90 / 1.39 |
| AGT | take2V | 54 | +153 | 3000 | +5.1 | +5.1 | 118 | 3.9 | -35 (-7.1 %) | 4 | 1.41 / 2.90 |
| AGT | stop | 48 | -4 | 3000 | -0.1 | -0.1 | 213 | 7.1 | -58 (-11.6 %) | 4 | 2.01 / 4.45 |
| AGT | take1V+stop | 66 | +48 | 3000 | +1.6 | +1.6 | 143 | 4.8 | -36 (-7.2 %) | 5 | 0.89 / 1.39 |
| AGT | take2V+stop | 55 | +50 | 3000 | +1.7 | +1.7 | 166 | 5.5 | -41 (-8.3 %) | 4 | 1.35 / 2.92 |
| AGT | switch-all | 48 | +60 | 3000 | +2.0 | +2.0 | 135 | 4.5 | -35 (-7.1 %) | 4 | 1.86 / 4.19 |
| AGT | switch-20 | 51 | +92 | 3000 | +3.1 | +3.1 | 135 | 4.5 | -35 (-7.1 %) | 4 | 1.73 / 3.44 |
| AIN | h6c | 144 | +822 | 4000 | +20.5 | +20.5 | 65 | 1.6 | -37 (-7.5 %) | 6 | 1.82 / 1.62 |
| AIN | take1V | 165 | +551 | 3000 | +18.4 | +13.8 | 55 | 1.8 | -37 (-7.5 %) | 3 | 0.72 / 0.93 |
| AIN | take2V | 152 | +746 | 3500 | +21.3 | +18.7 | 95 | 2.7 | -37 (-7.5 %) | 4 | 1.24 / 1.47 |
| AIN | stop | 150 | +689 | 4000 | +17.2 | +17.2 | 85 | 2.1 | -49 (-9.8 %) | 6 | 1.81 / 1.61 |
| AIN | take1V+stop | 174 | +355 | 3000 | +11.8 | +8.9 | 77 | 2.6 | -49 (-9.8 %) | 4 | 0.66 / 0.89 |
| AIN | take2V+stop | 161 | +565 | 3500 | +16.1 | +14.1 | 111 | 3.2 | -49 (-9.8 %) | 4 | 1.23 / 1.44 |
| AIN | switch-all | 156 | +621 | 3500 | +17.7 | +15.5 | 95 | 2.7 | -37 (-7.5 %) | 4 | 1.11 / 1.20 |
| AIN | switch-20 | 150 | +720 | 3500 | +20.6 | +18.0 | 65 | 1.8 | -37 (-7.5 %) | 5 | 1.17 / 1.45 |

Other readings of the same run, same columns: Q and PTB below; **every coin: `tables-month.md` (26 coins with a fill in h6c, the h6c-drawdown order), `risk-month.csv`**; the counts (rows of coins, not sums):

| variant | net $ higher than h6c | equal | lower | drawdown $ lower | equal | higher |
|---|---|---|---|---|---|---|
| take1V | 9 | 1 | 16 | 15 | 10 | 1 |
| take2V | 9 | 7 | 10 | 9 | 14 | 3 |
| stop | 2 | 16 | 8 | 4 | 17 | 5 |
| take1V+stop | 11 | 1 | 14 | 13 | 10 | 3 |
| take2V+stop | 7 | 7 | 12 | 9 | 13 | 4 |
| switch-all | 1 | 18 | 7 | 3 | 22 | 1 |
| switch-20 | 2 | 17 | 7 | 2 | 24 | 0 |

| coin | variant | fills | net $ | capital $ | net % own cap | net % h6c cap | drawdown $ | drawdown % own cap | worst fill $ (% of 500 $) | losses in a row | median MFE / MAE % |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Q | h6c | 98 | +110 | 4000 | +2.8 | +2.8 | 437 | 10.9 | -95 (-19.0 %) | 9 | 1.66 / 2.98 |
| Q | take1V | 112 | +102 | 3000 | +3.4 | +2.6 | 286 | 9.5 | -95 (-19.0 %) | 4 | 0.77 / 0.52 |
| Q | take2V | 102 | +143 | 3000 | +4.8 | +3.6 | 304 | 10.1 | -95 (-19.0 %) | 5 | 1.22 / 1.72 |
| Q | stop | 111 | +74 | 3500 | +2.1 | +1.9 | 417 | 11.9 | -49 (-9.8 %) | 8 | 1.68 / 2.61 |
| Q | take1V+stop | 140 | +155 | 3000 | +5.2 | +3.9 | 217 | 7.2 | -49 (-9.8 %) | 3 | 0.75 / 0.51 |
| Q | take2V+stop | 123 | +132 | 3000 | +4.4 | +3.3 | 257 | 8.6 | -49 (-9.8 %) | 4 | 1.20 / 1.49 |
| Q | switch-all | 98 | +52 | 4000 | +1.3 | +1.3 | 438 | 10.9 | -95 (-19.0 %) | 9 | 1.60 / 2.85 |
| Q | switch-20 | 106 | +188 | 4000 | +4.7 | +4.7 | 314 | 7.9 | -49 (-9.8 %) | 6 | 1.34 / 2.51 |
| PTB | h6c | 20 | -276 | 2500 | -11.0 | -11.0 | 309 | 12.3 | -67 (-13.4 %) | 6 | 0.72 / 1.83 |
| PTB | take1V | 20 | -285 | 2500 | -11.4 | -11.4 | 305 | 12.2 | -67 (-13.4 %) | 4 | 0.32 / 1.70 |
| PTB | take2V | 20 | -270 | 2500 | -10.8 | -10.8 | 299 | 11.9 | -67 (-13.4 %) | 4 | 0.51 / 1.70 |
| PTB | stop | 21 | -252 | 2000 | -12.6 | -10.1 | 285 | 14.2 | -60 (-12.1 %) | 4 | 0.83 / 2.42 |
| PTB | take1V+stop | 21 | -272 | 2000 | -13.6 | -10.9 | 292 | 14.6 | -60 (-12.1 %) | 2 | 0.36 / 2.42 |
| PTB | take2V+stop | 21 | -255 | 2000 | -12.7 | -10.2 | 283 | 14.2 | -60 (-12.1 %) | 2 | 0.62 / 2.42 |
| PTB | switch-all | 20 | -276 | 2500 | -11.0 | -11.0 | 309 | 12.3 | -67 (-13.4 %) | 6 | 0.72 / 1.83 |
| PTB | switch-20 | 20 | -278 | 2500 | -11.1 | -11.1 | 309 | 12.3 | -67 (-13.4 %) | 6 | 0.72 / 1.83 |

Reading by coin (labels, not closures):
- **UAI** — the take is the only lever that touches the loss: take 1 V −249, take 1 V + stop −223 (drawdown 345, worst fill −93, 4 losses in a row); the stop alone −1 082 (16 losses in a row: it cuts one fill, the stack stays); the switches stay at h6c (−1 517, both). Fixed rules are chosen by hindsight, the switch is not.
- **AIN** — every take costs: take 2 V +746 is the cheapest (−9 %), take 1 V +551 (−33 %), take 1 V + stop +355 (−57 %); the stop alone +689 (−16 %), drawdown 65 → 85 $. switch-20 +720 (−12 %, drawdown 65 = h6c), switch-all +621 (−24 %, drawdown 95).
- **BULLA / BR / AGT** — BULLA: the stop alone +165 is at h6c (+173), take 1 V +77 (−55 %), take 2 V +136 (−21 %); switch-all +135 (−22 %), switch-20 +125 (−28 %). BR: no stop is hit (+84 = +84), the takes −52 % / −37 % (7 fills). AGT: take 2 V +153 and take 1 V +114 against +119, the stop alone −4 (the stop costs 123 $ there), take + stop +48 … +50, switch-20 +92 (−23 %).
- **Q** — take 1 V + stop +155 against +110, drawdown 217 against 437, worst fill −49 against −95, losses in a row 3 against 9 — above h6c on $ and below it on drawdown, worst fill and losses in a row at once; switch-20 +188 (drawdown 314). PTB — nothing moves it (−285 … −252 in every variant, 20–21 fills, one episode).

## The critic's A8 — does the take or the stop remove it

A8: all rungs fill in the same millisecond under the price after a pause, and nothing stops the stack (UAI 08.11 01:20:35). **The collapse is an entry fact and the take / the stop act after the fill, so the entries are unchanged by construction: the cluster stays in every variant; what changes is the loss of the fills that sit in it.**

| coin | variant | max fills in one ms | max same-side open | fills >= 10 V from the centre | their $ | worst minute $ | worst fill $ |
|---|---|---|---|---|---|---|---|
| UAI | h6c | 4 | 10 | 18 | -1602 | -793 | -168 |
| UAI | take1V | 8 | 9 | 40 | -296 | -239 | -165 |
| UAI | take2V | 6 | 9 | 30 | -579 | -327 | -168 |
| UAI | stop | 4 | 9 | 24 | -1193 | -414 | -110 |
| UAI | take1V+stop | 8 | 9 | 42 | -270 | -332 | -93 |
| UAI | take2V+stop | 6 | 9 | 34 | -492 | -420 | -93 |
| UAI | switch-all | 4 | 10 | 18 | -1577 | -793 | -168 |
| UAI | switch-20 | 4 | 10 | 18 | -1577 | -793 | -168 |
| BR | h6c | 1 | 2 | 2 | +33 | 10 | 4 |
| BR | take1V | 1 | 2 | 2 | +21 | 2 | 2 |
| BR | take2V | 1 | 2 | 2 | +21 | 3 | 3 |
| BR | stop | 1 | 2 | 2 | +33 | 10 | 4 |
| BR | take1V+stop | 1 | 2 | 2 | +21 | 2 | 2 |
| BR | take2V+stop | 1 | 2 | 2 | +21 | 3 | 3 |
| BR | switch-all | 1 | 2 | 2 | +33 | 10 | 4 |
| BR | switch-20 | 1 | 2 | 2 | +33 | 10 | 4 |
| BULLA | h6c | 2 | 5 | 5 | +14 | -34 | -22 |
| BULLA | take1V | 2 | 5 | 5 | +4 | -18 | -22 |
| BULLA | take2V | 2 | 5 | 5 | +8 | -18 | -22 |
| BULLA | stop | 2 | 5 | 5 | +14 | -34 | -30 |
| BULLA | take1V+stop | 2 | 5 | 5 | +4 | -30 | -30 |
| BULLA | take2V+stop | 2 | 5 | 5 | +8 | -30 | -30 |
| BULLA | switch-all | 2 | 5 | 5 | +7 | -18 | -22 |
| BULLA | switch-20 | 2 | 5 | 5 | +14 | -34 | -30 |
| AGT | h6c | 4 | 6 | 22 | -73 | -118 | -35 |
| AGT | take1V | 4 | 6 | 31 | -48 | -118 | -34 |
| AGT | take2V | 4 | 6 | 25 | -38 | -118 | -35 |
| AGT | stop | 4 | 6 | 22 | -73 | -118 | -58 |
| AGT | take1V+stop | 4 | 6 | 31 | -48 | -118 | -36 |
| AGT | take2V+stop | 4 | 6 | 25 | -38 | -118 | -41 |
| AGT | switch-all | 4 | 6 | 22 | -112 | -118 | -35 |
| AGT | switch-20 | 4 | 6 | 22 | -106 | -118 | -35 |
| AIN | h6c | 3 | 8 | 15 | +47 | -64 | -37 |
| AIN | take1V | 4 | 6 | 19 | +34 | -37 | -37 |
| AIN | take2V | 3 | 7 | 17 | +54 | -64 | -37 |
| AIN | stop | 3 | 8 | 15 | -20 | -73 | -49 |
| AIN | take1V+stop | 5 | 6 | 19 | -33 | -67 | -49 |
| AIN | take2V+stop | 4 | 7 | 17 | -14 | -82 | -49 |
| AIN | switch-all | 4 | 7 | 17 | +51 | -64 | -37 |
| AIN | switch-20 | 3 | 7 | 15 | +17 | -64 | -37 |
| Q | h6c | 2 | 8 | 7 | -20 | -185 | -95 |
| Q | take1V | 2 | 6 | 9 | +28 | -185 | -95 |
| Q | take2V | 2 | 6 | 8 | +47 | -185 | -95 |
| Q | stop | 2 | 7 | 11 | -36 | -113 | -49 |
| Q | take1V+stop | 2 | 6 | 19 | +30 | -89 | -49 |
| Q | take2V+stop | 2 | 6 | 15 | +49 | -113 | -49 |
| Q | switch-all | 2 | 8 | 7 | -20 | -185 | -95 |
| Q | switch-20 | 2 | 8 | 14 | +55 | -122 | -49 |
| PTB | h6c | 1 | 5 | 3 | +15 | -214 | -67 |
| PTB | take1V | 1 | 5 | 3 | +8 | -214 | -67 |
| PTB | take2V | 1 | 5 | 3 | +17 | -214 | -67 |
| PTB | stop | 1 | 4 | 4 | +29 | -205 | -60 |
| PTB | take1V+stop | 1 | 4 | 4 | +11 | -205 | -60 |
| PTB | take2V+stop | 1 | 4 | 4 | +22 | -205 | -60 |
| PTB | switch-all | 1 | 5 | 3 | +15 | -214 | -67 |
| PTB | switch-20 | 1 | 5 | 3 | +15 | -214 | -67 |

(`a8-month.csv`: every coin.) Reading per coin:
- **UAI** — the cluster stays (4 fills in one ms in h6c, stop and both switches; 8 / 6 with a take, because the rungs freed by a take re-fill together at the next second; the most same-side positions open 10 → 9). The loss of the 18 fills ≥ 10 V from the centre: −1 602 $ → −296 (take 1 V, 40 fills) / −270 (take 1 V + stop, 42 fills); the stop alone −1 193 (24 fills); the switches −1 577 = not removed. The worst minute −793 → −239 / −332.
- **AGT** — take 2 V −38 against −73, take 1 V −48; the stop alone −73 (unchanged); both switches are worse (−112 / −106). **AIN** — the stop makes the ≥ 10 V fills lose (+47 → −20), the takes keep them plus (+34 / +54). **Q** — −20 → +28 (take 1 V), +47 (take 2 V), +55 (switch-20). **PTB** — +15 → +8 / +17 / +29 (stop alone); **BULLA** +14 → +4 / +8 / +14 (stop) / +7 (switch-all) / +14 (switch-20); **BR** +33 → +21 / +22 / +33.
- Not removed in any variant: the first-millisecond cluster, the stack of same-side positions (a take frees a rung, it fills again), and the worst fill of the stop-less rules (−168 UAI, −95 Q, −67 PTB). A cap of the stack (H9) is the lever on the count; the take is the lever on the loss per fill.

The A8 case itself, fill by fill under every variant, is the next section.

## The owner's case: UAI 08.11 01:20 UTC — «а вот такую хуйню он не хочет пофиксить? по факту ликвидация. че в сделке делаем?»

**What `how = 0` means here:** the exit is a maker limit order resting at the live Kalman centre (re-pegged every grid second); it fills when a print goes through the centre by more than half a tick. The centre lags the price, so in a fall this is not a bounce: the order sits far above the market and the exit comes only when the centre has slid down to the price — here 0.0814 at 01:34:03.711, 650–808 s after the entries. Nothing in rule 0 closes a position early: no stop, no clock, no cap; that is the «ликвидация». h6c's ten buys, exactly as the owner listed them (4 at 0.1224…0.1217 at 01:20:35.746, 5 at 0.1206…0.1170 at 01:21:00, 1 at 0.1042 at 01:23:13); the guard does not change this window:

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
| take1V | 29 | 23, +68 | 0, +0 | 2, +16 | 4, -417 | -333 | -165 | 01:20:38 / 01:34:03 |
| take2V | 21 | 14, +72 | 0, +0 | 2, +16 | 5, -655 | -566 | -168 | 01:20:56 / 01:34:03 |
| stop | 16 | 0, +0 | 9, -606 | 0, +0 | 7, -555 | -1160 | -110 | 01:23:13 / 01:34:03 |
| take1V+stop | 31 | 24, +73 | 1, -51 | 2, +16 | 4, -345 | -307 | -93 | 01:20:38 / 01:34:03 |
| take2V+stop | 25 | 15, +82 | 3, -157 | 2, +16 | 5, -420 | -479 | -93 | 01:20:56 / 01:34:03 |
| switch-all | 10 | 0, +0 | 0, +0 | 0, +0 | 10, -1569 | -1569 | -168 | 01:34:03 / 01:34:03 |
| switch-20 | 10 | 0, +0 | 0, +0 | 0, +0 | 10, -1569 | -1569 | -168 | 01:34:03 / 01:34:03 |

Reading:
- **K8 take (1 V, 2 V):** the bounce exists in the first seconds and the take banks it: under take 1 V 23 of 29 fills close by the take within 0–23 s at +2 … +8 $ each (two more are taker at arrival, +16 $ together), and 4 positions still ride to 0.0814 (−417 $: the 0.1216 buy of 01:21:00 and three at 0.0985…0.0971 of 01:25:05) = −333 $. The entries are the same (the 4 in one millisecond and the 5 of 01:21:00 are bought); the loss is cut because most of the stack leaves with a few dollars before the fall resumes, and the ladder then re-buys the lower price (19 fills more than h6c). **It does not remove the «ликвидация» of a position whose take is not reached: that one still goes to 0.0814 (−81 … −165 $).** Take 2 V: 14 takes, 5 positions to 0.0814, −566 $.
- **K4 stop (alone):** the first nine fills are stopped at 01:23:13–01:25:29 at 0.1092 … 0.0935 (−32 … −101 $ each, −606 $ together, against −152 … −168 $ for the same entries under h6c), then the re-armed rungs buy lower (0.1001 … 0.0856); with the original 0.1042 buy of 01:23:13, 7 positions run to 0.0814 (−555 $): −1 160 $. **The stop is in the trade's own unit (2 × entry-to-centre) and that unit grows with the fall: a fill bought deep has its stop below where the price ends (0.0814), it never fires.**
- **Take 1 V + stop:** 24 takes +73 $, 1 stop −51 $, 2 taker at arrival +16 $, 4 centre exits −345 $: −307 $, worst fill −93 $ (against −168); the deep ones (0.1000 … 0.0971 at 01:25:04–05) are the ones the stop cannot reach.
- **The switches** buy the same ten fills and take the far target for each (no fill of the stack was resolved under every rule when they were decided; the coin's earlier fills said «far»): −1 569 $, unchanged.
- **What the variants do not do, and what is untested:** none of them closes a position that is 20–33 % under its entry with the centre still far above; the take needs a bounce, the stop in the trade's own unit cannot see a fall that moves the centre away. A stop in a unit that does not grow with the fall (the leg speed V₁₀, or a share of the price), a time stop, or the stack cap of H9 (cap 3: UAI −605 $) are the levers on this exact episode — not run here (Next 1).

## The critic's A9 — order messages

The critic counted 20 rungs re-pegged every gate-active second (UAI 19 814 s → 396 k messages for 38 fills). Here the ladder is **counted as place / amend**: a rung order exists in a gate-active second (finite positive unit, above the coin's floor, not on the level of a nearer rung — the guard) and its level differs from the previous second's or it was not resting; the critic's bound is kept in its own column. The exit side is **measured per fill in the kernel**: the resting exit order placed once and amended in every grid second its level changes (the live centre moves, the take at its own price does not), a taker exit at arrival is one market order, a stop adds two (the stop order and the cancel of the resting exit). Run windows that start in the month; a rung inside a position sends no entry order (ignored: an upper bound, the same for every variant).

| coin | variant | fills | gate-active s | ladder, the critic's bound (20 x s) | ladder place / amend | exit-side messages | total (amends + exit) | total / h6c |
|---|---|---|---|---|---|---|---|---|
| UAI | h6c | 34 | 19814 | 396280 | 80769 | 6707 | 87476 | 1.00 |
| UAI | take1V | 57 | 19814 | 396280 | 80769 | 1246 | 82015 | 0.94 |
| UAI | take2V | 46 | 19814 | 396280 | 80769 | 2221 | 82990 | 0.95 |
| UAI | stop | 40 | 19814 | 396280 | 80769 | 5248 | 86017 | 0.98 |
| UAI | take1V+stop | 59 | 19814 | 396280 | 80769 | 1160 | 81929 | 0.94 |
| UAI | take2V+stop | 50 | 19814 | 396280 | 80769 | 1686 | 82455 | 0.94 |
| UAI | switch-all | 35 | 19814 | 396280 | 80769 | 6048 | 86817 | 0.99 |
| UAI | switch-20 | 35 | 19814 | 396280 | 80769 | 6048 | 86817 | 0.99 |
| BR | h6c | 7 | 11966 | 239320 | 54085 | 419 | 54504 | 1.00 |
| BR | take1V | 7 | 11966 | 239320 | 54085 | 7 | 54092 | 0.99 |
| BR | take2V | 7 | 11966 | 239320 | 54085 | 48 | 54133 | 0.99 |
| BR | stop | 7 | 11966 | 239320 | 54085 | 433 | 54518 | 1.00 |
| BR | take1V+stop | 7 | 11966 | 239320 | 54085 | 21 | 54106 | 0.99 |
| BR | take2V+stop | 7 | 11966 | 239320 | 54085 | 62 | 54147 | 0.99 |
| BR | switch-all | 7 | 11966 | 239320 | 54085 | 419 | 54504 | 1.00 |
| BR | switch-20 | 7 | 11966 | 239320 | 54085 | 419 | 54504 | 1.00 |
| BULLA | h6c | 36 | 8529 | 170580 | 60308 | 3983 | 64291 | 1.00 |
| BULLA | take1V | 38 | 8529 | 170580 | 60308 | 1044 | 61352 | 0.95 |
| BULLA | take2V | 37 | 8529 | 170580 | 60308 | 1811 | 62119 | 0.97 |
| BULLA | stop | 36 | 8529 | 170580 | 60308 | 3808 | 64116 | 1.00 |
| BULLA | take1V+stop | 38 | 8529 | 170580 | 60308 | 886 | 61194 | 0.95 |
| BULLA | take2V+stop | 37 | 8529 | 170580 | 60308 | 1638 | 61946 | 0.96 |
| BULLA | switch-all | 37 | 8529 | 170580 | 60308 | 2279 | 62587 | 0.97 |
| BULLA | switch-20 | 36 | 8529 | 170580 | 60308 | 3614 | 63922 | 0.99 |
| AGT | h6c | 47 | 20764 | 415280 | 85994 | 9778 | 95772 | 1.00 |
| AGT | take1V | 66 | 20764 | 415280 | 85994 | 698 | 86692 | 0.91 |
| AGT | take2V | 54 | 20764 | 415280 | 85994 | 1513 | 87507 | 0.91 |
| AGT | stop | 48 | 20764 | 415280 | 85994 | 9652 | 95646 | 1.00 |
| AGT | take1V+stop | 66 | 20764 | 415280 | 85994 | 797 | 86791 | 0.91 |
| AGT | take2V+stop | 55 | 20764 | 415280 | 85994 | 1396 | 87390 | 0.91 |
| AGT | switch-all | 48 | 20764 | 415280 | 85994 | 7328 | 93322 | 0.97 |
| AGT | switch-20 | 51 | 20764 | 415280 | 85994 | 6758 | 92752 | 0.97 |
| AIN | h6c | 144 | 23996 | 479920 | 159059 | 15719 | 174778 | 1.00 |
| AIN | take1V | 165 | 23996 | 479920 | 159059 | 2413 | 161472 | 0.92 |
| AIN | take2V | 152 | 23996 | 479920 | 159059 | 6044 | 165103 | 0.94 |
| AIN | stop | 150 | 23996 | 479920 | 159059 | 14456 | 173515 | 0.99 |
| AIN | take1V+stop | 174 | 23996 | 479920 | 159059 | 2031 | 161090 | 0.92 |
| AIN | take2V+stop | 161 | 23996 | 479920 | 159059 | 5005 | 164064 | 0.94 |
| AIN | switch-all | 156 | 23996 | 479920 | 159059 | 5053 | 164112 | 0.94 |
| AIN | switch-20 | 150 | 23996 | 479920 | 159059 | 10141 | 169200 | 0.97 |
| Q | h6c | 98 | 10938 | 218760 | 72536 | 14674 | 87210 | 1.00 |
| Q | take1V | 112 | 10938 | 218760 | 72536 | 4229 | 76765 | 0.88 |
| Q | take2V | 102 | 10938 | 218760 | 72536 | 7454 | 79990 | 0.92 |
| Q | stop | 111 | 10938 | 218760 | 72536 | 10805 | 83341 | 0.96 |
| Q | take1V+stop | 140 | 10938 | 218760 | 72536 | 1489 | 74025 | 0.85 |
| Q | take2V+stop | 123 | 10938 | 218760 | 72536 | 3864 | 76400 | 0.88 |
| Q | switch-all | 98 | 10938 | 218760 | 72536 | 14257 | 86793 | 1.00 |
| Q | switch-20 | 106 | 10938 | 218760 | 72536 | 11784 | 84320 | 0.97 |
| PTB | h6c | 20 | 6296 | 125920 | 44102 | 2893 | 46995 | 1.00 |
| PTB | take1V | 20 | 6296 | 125920 | 44102 | 1250 | 45352 | 0.97 |
| PTB | take2V | 20 | 6296 | 125920 | 44102 | 1559 | 45661 | 0.97 |
| PTB | stop | 21 | 6296 | 125920 | 44102 | 2314 | 46416 | 0.99 |
| PTB | take1V+stop | 21 | 6296 | 125920 | 44102 | 733 | 44835 | 0.95 |
| PTB | take2V+stop | 21 | 6296 | 125920 | 44102 | 1013 | 45115 | 0.96 |
| PTB | switch-all | 20 | 6296 | 125920 | 44102 | 2893 | 46995 | 1.00 |
| PTB | switch-20 | 20 | 6296 | 125920 | 44102 | 2693 | 46795 | 1.00 |

(`messages-month.csv`: every coin.) Reading: **the take 1 V removes 57–98 % of the exit-side messages** (UAI 6 707 → 1 246, AIN 15 719 → 2 413, Q 14 674 → 4 229, AGT 9 778 → 698, BULLA 3 983 → 1 044, PTB 2 893 → 1 250, BR 419 → 7: a take is one static order, the far exit is re-pegged every second for 13 minutes), the stop adds 2 a fill, and the **total falls only 1–15 %** (UAI ×0.94, AIN ×0.92, Q ×0.88 for take 1 V, ×0.94 / ×0.92 / ×0.85 with the stop) because the ladder is 83–99 % of the messages (UAI 80 769 of 87 476, AIN 159 059 of 174 778, Q 72 536 of 87 210). The ladder's own amends are 3–5 times fewer than the critic's bound (UAI 80 769 against 396 280, AIN 159 059 against 479 920), the guard removes 4 of them on UAI and none on AIN, and no variant touches them: an amend only when the level moved by more than a few ticks is the lever on A9, not run here.

## Switch — what it chose (`switch-usage-month.csv`: fills by rule, every coin)

switch-all: AIN 0 far / 61 take 1 V / 95 take 2 V (it left the far target at once and paid −24 %); UAI 17 far / 18 take 1 V; BULLA 7 far / 30 take 2 V; AGT 31 far / 17 take 1 V; Q 91 far / 4 take 1 V / 3 take 1 V + stop. switch-20: AIN 62 far / 16 take 1 V / 49 take 2 V / 23 take 1 V + stop; UAI 17 far / 18 take 1 V; BULLA 30 far / 4 take 2 V / 2 stop; AGT 24 far / 8 take 1 V / 19 take 2 V; Q 80 far / 4 take 1 V / 19 take 1 V + stop / 3 take 2 V + stop. **Why UAI is not helped:** the 10 fills of 08.11 were all on the far target (exits 10 / 0 / 0 / 0 / 0 in the case table); the ten entered in 3 minutes, no fill of that stack was resolved under every rule at any of their decision times, and the coin's earlier resolved fills said «far» for them.

## Chart per coin (`png/<COIN>.png`)

Running realised $ by exit time of every variant over the month and the drawdown of h6c / switch-all / switch-20 below: AGT, AIN, ARIA, BR, BULLA, EPIC, ICNT, IRYS, PTB, Q, TRUTH, UAI.

## Not done, caveats

- **One month, seen data, no null, 8 variants looked at** (6 fixed rules, 2 switches; the take sizes 1 V and 2 V, the stop 2 ×, the switch constants 10 and 20 are the brief's and were not tuned) plus the earlier runs of this task: run 1 (3 shards, 450 s) with the same-millisecond re-arm artefact — discarded after reading Q's fills; run 2 (295 s) without the message counts and with the at-arrival taker re-arm (the verifier's 333 same-ms re-fills) — discarded; run 3 (372 s) = the verifier's fix, the guard off (kept as the «without» of the guard table, `run-noguard.log`); run 4 (424 s) = the final, the guard on. The fixed rules are a per-coin reading by hindsight, not a result of the switch.
- **The guard is a convention of what one order is**: one resting order per price and side, the nearer rung wins; it removes fills that were winners on AIN (−158 $) and it is not a verdict on whether the doubled fills were «real» on the exchange (500 $ at one price in one ms is one order of 500 $ or two of 500 $ — a live book was not checked, A5 of the critic).
- **UAI's loss is one burst.** The take and the stop change the fills of one stack; four losing days of eleven is the critic's reading for the run windows, the table above is the month.
- The stop is a taker 4 ms after the first print at its level, so a gap goes through it (UAI's worst fill is −93 $ with the stop); the take is a maker through half a tick, no queue, no capacity; the reaction (taker) entries are not checked against a book (A5 of the critic). Funding not counted (no hold over 30 min).
- Messages: the exit side is measured, the ladder is the place / amend count with the rungs inside positions ignored; run windows by start date, fills by window start (the tables by entry date) — a window that straddles 14.10 or 13.11 is counted whole in the messages.
- The unopened window 14.11–13.12.2026 was not run.
- The re-arm is a **convention**: after a take, a stop or an at-arrival taker the rung re-arms at the next decision second, after the h6c exits at the next print. Another convention (a cool-down per rung, a block until the leg fades = H1) would change the take variants; not run.
- IRYS 23.10 23:10 (the owner's «невменозная хуйня») is in the tables as any other coin (IRYS take 1 V +371 against +45 for h6c); its episode is not read here — a separate executor catalogues those classes.

## Next

1. **The stop in a unit that does not grow with the fall** (V₁₀ of the fill second, or a share of the entry price, or a time stop) on the UAI 08.11 stack, and **a switch that reads the stack in the moment**, not the coin's old money: the take (1 V) from the second same-side open position on (H9's count as the trigger), or the mark-to-market of the open virtual far fills against the realised take — the 08.11 stack gives no resolved fill for 650 s but its first four fills are open and marked against the price within seconds. Run on the same fills; one coin-level kill test: UAI's month above −500 with BR, BULLA, AGT unchanged.
2. **A9 lever:** amend a rung only when its level moved by more than k ticks (or its unit by more than a share); count the fills it loses.
3. Take the size from the coin's own earlier far fills' MFE (the critic's M1: median V, bounce size) instead of 1 V / 2 V.
4. K8 + H9 cap 3 (the cap on the count, the take on the loss per fill) on the same windows.
5. The unopened window 14.11–13.12 after one registered protocol with the trial count carried.

## Trades-tab layer `wk-k8` (switch-20, guard on)

675 fills of switch-20 (variant 187, **with the guard «one order per price»**; entries 14.10–13.11.2026 — the month only, 26 coins; 328 long, 347 short) exported by `wick_trades_export.py --layers k8` from the run dir `k8-leg-take` (srv `/data/tk1125/wick-layers/src/k8-leg-take`, written by `wick_k8_agg.py layer`; the csv keeps the exporter's name `per-coin-last-2-months.csv`, the file holds the month): per-coin `k8_usd` reconciled to the cent before any write (max |page − csv| = 0.0 $), $ to the cent 675 / 675, page sum = stored $ 675 / 675, a tape print at the exact entry and exit ms 675 / 675; export 66 s (`export.log`). Exit kinds on the page: «лимит на цели» (how 0), «лимит на ближайшем отскоке» (the take, how 7), «жёсткий стоп, тейкер» (the stop, how 8 → page code 5), «тейкер: цель уже пройдена» (how 1). **The layer is ONE variant — switch-20, shown for display, not as a winner; the fills of all eight are in `fills.csv.gz`.** The layer was exported three times (run 2: 732 fills; after the how 1 re-arm fix: 727; after the guard: 675, this one); each export replaced the `wk-k8` data directory only.
**Published.** The app (`TR_RUNS`) was published once, before the first layer export: the live `TR_RUNS` was read from the served `trades.js` (21 entries: base … h9, wk-k1, wk-k23; VERSION 21:43 UTC; `live-tr-runs-before-publish.txt`) and read again right before the upload (unchanged); the app was published with the same 21 + `wk-k8` (`publish.sh --no-restart` from `d93dba856`, md5 of all 20 files = the SHA); the served `TR_RUNS` has 22 entries, the first 21 identical and in the same order. The two re-exports changed data files only (no app republish); after the last one `data/runs/wk-k8`, `wk-k23`, `wk-k1`, `wk-h9`, `wk-h8` answer 200 (`#trades/wk-k8/0`). Master moved (K1 and K2+K3 landed) during the work: merged into the branch, the registry (`wick_page_layers.json`, `wick_trades_export.LAYERS`, `LAYER_ORDER`, `App.tsx` `TR_RUNS`) = master + k8.

## Wall

Final run (guard on; 8 variants in one pass, 5 713 windows, 88 coins, 30 614 fills) **424 s on 4 shards** of a shared srv (load 4–9 of 8); base 433 s of the critic's 11-variant probe over the same 5 713 windows on 4 processes: 0.98× of the base for 8 of its 11 variants (every shard compiles numba once). Run 3 (guard off, 33 567 fills) 372 s; smoke 63 s (3 coins, with the compile); aggregation about 60 s; charts 42 s; layer export 66 s; tests 20 s.

## Pre-check

`test_wick_k8.py` 8 passed (srv): the exit with no take and no stop = `exit_trade3` (net, exit print, how), the far rule = `machines4` fill by fill, a hand-made tape for the take (how 7) and the stop (how 8), the switch's pick (only fills resolved at td, ties keep far, last-n), the re-arm on the next grid second (how 7, 8 and 1 under take / stop rules), **the guard: groups of different rungs at one price in one second leave none, for a limit entry (vf 0) and a reaction entry (vf 2)**. The what-if of the critic reproduced from the no-guard fills (AIN +547 / +840, BULLA +42 / +122, UAI +108 / −209 against the critic's +547 / +841, +42 / +122, +108 / −207). `python tools/kb.py check` passes.

## Files

`fills.csv.gz` (all 8 variants, settings 180–187, columns of the h6c fills + `rule` (the exit rule of the fill), `mfe`, `mae` (bps), `t_res`, `nmsg`; guard on), `risk-month.csv` (coin × variant: fills, usd, max_open, capital, net_pct, dd_usd, dd_pct, worst_pct, worst_usd, max_loss_run, mfe_med_pct, mae_med_pct, cap_h6c, net_pct_h6c_cap, dd_pct_h6c_cap), `tables-month.md`, `key-coins-month.md`, `counts-month.md`, `a8-month.csv`, `a8-uai-2026-11-08.md`, `messages-month.csv`, `switch-usage-month.csv`, `whatif-vs-real-month.csv`, **`guard-month.csv`, `guard-month.md`, `refill-month.csv`, `refill-noguard-month.csv`**, `reconcile.csv` (guard on), `reconcile-noguard.csv`, `run.log`, `run-noguard.log`, `png/`. Code: `tools/p42/tk1125/wick_k8.py` (run), `wick_k8_kernel.py`, `wick_k8_agg.py` (tables, A8, A9, guard, charts, layer), `run_wick_k8.sh`, `test_wick_k8.py`.
