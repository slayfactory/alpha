# TK-1125 N2 — nonsense guards v2: entry gate in the coin's own unit, cap 1, clock, V stack stop; one order per price, no re-entry (executor, 18.12.2026)

**Result (label: direction; seen data, ONE month 14.10–13.11.2026 by UTC entry date, a description, nothing registered; every $ is one coin, counts of episodes are counts, never $).** Under the owner's rules (one order per price, no re-entry of a freed rung) the base `nr+Gd` has 66 nonsense episodes (a 26, c 3, e 37) against h6c's 114. **By the rule written before the run the layer `wk-n2` is `c: cap1` (cap 1 + one price + no re-entry): 17 episodes, 282 fills** — the entry gate alone leaves 47, the gate + cap 1 gives 16 but cuts AIN / BULLA / AGT below cap 1. The thesis «guards that fire only on nonsense keep the good coins» holds for the gate on UAI (08.11: −1 491 → +6 $, base nr+Gd → gate 10 V) and keeps AIN +539, BULLA +130, AGT +217 (cap 1: +270, −4, −7), but the gate does not remove the class a / e stacks of the other coins (a 21, e 24 left). The ban on re-entry is itself not free: h6c → nr+Gd, AIN +980 → +604, BULLA +201 → +143, IRYS +45 → −7, Q +110 → −123, ARIA +141 → +67 $ (fills 697 → 517).
**Taker-at-arming closes (how 1) — the owner's «если цель уже пройдена в момент входа - позиция закрывается - что за маразм написан?»: measured 0 fills, 0 $ in h6c and in every one of the 24 variants over the whole month** (the coin's own floor puts the target beyond the entry; they exist only in the no-floor layer h6n, N1 README §1). `how1-month.md`, columns `h1_n`, `h1_usd` of `risk-month.csv`.
**The two owner cases (`owner-cases.md`):** IRYS 23.10 23:10 (short 0.18528, −41 $ in h6c) stays −41 $ under cap 1, gate, leg and stack stop 15 V/20 V; −165 $ under stack stop 10 V (the N1 effect again), −57 $ under timeout 120 s, −32 $ under 60 s. UAI 08.11 05:20: −1 569 $ (10 fills) → −168 (cap 1, 1 fill), −136 (gate 10 V, 1 fill), +10 (gate + timeout 120 s). Stack stop 15 V and the leg reading change nothing there once the gate is on.

Owner words: «а нужно чтобы он не денег добавил а идиотизма сократил» · «это тоже какая то невменозная хуйня IRYSUSDT · 23.10 23:10» · «по факту ликвидация. че в сделке делаем? UAIUSDT · 08.11 05:20» · «почему некоторые сделки задвоены некоторые затроены?» · «причем тут 9 месяцев если я говорил вообще про один?» · «одна заявка на цену - это про дубли чтоли? ну да одна заявка на цену это бессмысленно по 2 или 3 на одну цену» · «повторный вход - запрещен пока не придумана такая гипотеза обоснованная» · «задержку я сказал титровать до 2 мс» · «стопа и таймаута нет - что стопа нет это прикол конечно» · «если цель уже пройдена в момент входа - позиция закрывается - что за маразм написан?»
Thesis (brief): the nonsense can be cut by guards that fire only on nonsense, so the good coins (AIN, BULLA, AGT, IRYS) keep their result, unlike N1's four guards. Spec: the turbo-critic record `docs/research/reviews/tk1125-turbo-critic-2026-12-18-n1.md`.

## 1. What was run (24 variants on h6c, one pass, `wick_n2.py`; kernel `wick_n2_kernel.py`, tests `test_wick_n2.py` 7 passed on srv)
Every variant except the references stands on **nr+Gd** = h6c + one order per price (a rung whose fill price equals the entry price of an open same-side position is not filled) + NO re-entry (a rung that was filled is not armed again in its window, ≤ 2 h; a rung refused by a guard was never filled and is re-armed at the next decision second). V = the coin's own burst unit of the touch second (the `unit` column).
References: `h6c` (re-entry, no guard; reconciled to the stored K8 variant 180: 3 907 / 3 907 fills, max |Δnet| 0.0 bps, max |Δt_out| 0 ms, `reconcile.csv`), `h6c+Gd`, `nr`, `nr+Gd`, `nr+Gd+cap2` (N1's cap). Named variants: **c** `cap1`; **a** `gate10` = no rung is filled 10 V or more from the live centre (neighbours 8 / 12 / 15 shown, not chosen); **b** gate10 + cap 1; **d** gate10 + clock T: after T s the side takes no new rung and the target of an open position moves from the live centre to break-even (BE60 / **BE120** / BE300); **d2** gate10 + a taker exit at T (tout60 / **tout120** / tout300; the K8 time-out order, arrives 4 ms later); **e** gate10 + a stack stop at the stack's first entry ∓ 15 V (10 / **15** / 20), every same-side position leaves at the stop print, NO window block: the side is off until a rung would fill within 1 V of the live centre; **f** gate10 + leg reading (no new rung while the centre has moved ≥ 1 V (0.5 / **1** / 2) toward the price since the stack's first entry; V and centre of the first entry — reproduces the critic's counts UAI 8 fills −872, AIN 19 +111 on the stored fills); **g** gate10 + stack stop 15 V + timeout 120 s (the owner's «стопа и таймаута нет»). The headline value of each (bold) was written in the code before the run (`HEADLINE`, `wick_n2_agg.py`); the neighbours are shown, never chosen.
**Choice rule (written before the run):** among the headline variants the fewest nonsense episodes a + b + c + d + e (counts over coin rows) subject to net $ ≥ the cap-1 net on AIN, BULLA and AGT (1 $ band); ties: fewer made by the guard, more fills. `choice.md`. «Made by the guard» = the episode has no twin in an episode of the same class in the base nr+Gd (twin = same coin, side, rung, entry ms); «altered» = it was there but a fill has another exit.
Capital = the most positions open at once × 500 $ (net % and dd % are of that); month 14.10–13.11 by UTC entry date, times GMT+4, per coin, never pooled.

## 2. Counts per variant (`counts-month.md`; sum over coin rows of COUNTS, never $)
| variant | coins | fills | a | b | c | d | e | nonsense a-e | made by the guard | altered | coins net higher / equal / lower than nr+Gd | than c: cap1 | how 1: n / $ (sum over coin rows) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| h6c | 26 | 697 | 34 | 0 | 3 | 35 | 42 | 114 | 0 | 0 | 12 / 12 / 2 | 15 / 5 / 6 | 0 / +0 |
| h6c+Gd | 26 | 645 | 34 | 0 | 3 | 0 | 42 | 79 | 0 | 0 | 9 / 16 / 1 | 15 / 6 / 5 | 0 / +0 |
| nr | 26 | 553 | 27 | 0 | 3 | 26 | 37 | 93 | 0 | 0 | 7 / 18 / 1 | 13 / 5 / 8 | 0 / +0 |
| nr+Gd | 26 | 517 | 26 | 0 | 3 | 0 | 37 | 66 | 0 | 0 | 0 / 26 / 0 | 13 / 6 / 7 | 0 / +0 |
| nr+Gd+cap2 | 26 | 398 | 2 | 0 | 3 | 0 | 26 | 31 | 1 | 0 | 6 / 12 / 8 | 12 / 7 / 7 | 0 / +0 |
| c: cap1 | 26 | 282 | 0 | 0 | 0 | 0 | 17 | 17 | 3 | 0 | 7 / 6 / 13 | 0 / 26 / 0 | 0 / +0 |
| a: gate10 | 26 | 453 | 21 | 0 | 2 | 0 | 24 | 47 | 2 | 2 | 6 / 15 / 5 | 13 / 6 / 7 | 0 / +0 |
| a: gate8 | 26 | 418 | 20 | 0 | 2 | 0 | 23 | 45 | 2 | 1 | 8 / 12 / 6 | 13 / 6 / 7 | 0 / +0 |
| a: gate12 | 26 | 482 | 23 | 0 | 3 | 0 | 28 | 54 | 5 | 1 | 4 / 19 / 3 | 13 / 5 / 8 | 0 / +0 |
| a: gate15 | 26 | 497 | 24 | 0 | 3 | 0 | 31 | 58 | 4 | 3 | 3 / 21 / 2 | 13 / 6 / 7 | 0 / +0 |
| b: gate10+cap1 | 26 | 273 | 0 | 0 | 0 | 0 | 16 | 16 | 4 | 0 | 8 / 5 / 13 | 4 / 18 / 4 | 0 / +0 |
| d: gate10+BE60 | 26 | 436 | 5 | 0 | 2 | 0 | 17 | 24 | 14 | 10 | 11 / 3 / 12 | 16 / 1 / 9 | 0 / +0 |
| d: gate10+BE120 | 26 | 447 | 12 | 0 | 2 | 0 | 23 | 37 | 18 | 12 | 9 / 8 / 9 | 17 / 3 / 6 | 0 / +0 |
| d: gate10+BE300 | 26 | 452 | 19 | 0 | 3 | 0 | 24 | 46 | 9 | 6 | 5 / 15 / 6 | 14 / 6 / 6 | 0 / +0 |
| d2: gate10+tout60 | 26 | 453 | 27 | 0 | 2 | 0 | 17 | 46 | 16 | 30 | 9 / 4 / 13 | 16 / 1 / 9 | 0 / +0 |
| d2: gate10+tout120 | 26 | 453 | 26 | 0 | 2 | 0 | 25 | 53 | 13 | 33 | 6 / 10 / 10 | 13 / 5 / 8 | 0 / +0 |
| d2: gate10+tout300 | 26 | 453 | 22 | 0 | 2 | 0 | 23 | 47 | 3 | 13 | 5 / 15 / 6 | 13 / 6 / 7 | 0 / +0 |
| e: gate10+stop10V | 26 | 442 | 25 | 8 | 3 | 0 | 34 | 70 | 26 | 22 | 4 / 13 / 9 | 12 / 6 / 8 | 0 / +0 |
| e: gate10+stop15V | 26 | 448 | 22 | 8 | 2 | 0 | 25 | 57 | 12 | 11 | 4 / 15 / 7 | 13 / 6 / 7 | 0 / +0 |
| e: gate10+stop20V | 26 | 448 | 22 | 3 | 3 | 0 | 25 | 53 | 8 | 5 | 4 / 15 / 7 | 13 / 6 / 7 | 0 / +0 |
| f: gate10+leg1V | 26 | 424 | 19 | 0 | 2 | 0 | 24 | 45 | 3 | 2 | 5 / 13 / 8 | 13 / 6 / 7 | 0 / +0 |
| f: gate10+leg0.5V | 26 | 416 | 18 | 0 | 2 | 0 | 24 | 44 | 3 | 1 | 4 / 13 / 9 | 14 / 6 / 6 | 0 / +0 |
| f: gate10+leg2V | 26 | 434 | 21 | 0 | 2 | 0 | 24 | 47 | 3 | 2 | 5 / 13 / 8 | 13 / 6 / 7 | 0 / +0 |
| g: gate10+stop15V+tout120 | 26 | 448 | 25 | 8 | 2 | 0 | 23 | 58 | 18 | 33 | 6 / 10 / 10 | 13 / 5 / 8 | 0 / +0 |

## 3. Per coin, headline variants (net $, net % of own capital, drawdown %, worst trade %, episodes a b c d e, how-1; all 88 coins × 24 variants: `tables-month.md`, `key-coins-month.md`, `risk-month.csv`)
| coin | variant | fills | net $ | net % | dd % | worst % | a b c d e | made | altered | how 1 n / $ |
|---|---|---|---|---|---|---|---|---|---|---|
| UAI | h6c | 38 | -1469 | -29.4 | 31.4 | -33.5 | 2 0 1 2 12 | 0 | 0 | 0 / +0 |
| UAI | nr+Gd | 34 | -1491 | -29.8 | 31.5 | -33.5 | 2 0 1 0 12 | 0 | 0 | 0 / +0 |
| UAI | c: cap1 | 12 | -157 | -31.4 | 35.1 | -33.5 | 0 0 0 0 2 | 0 | 0 | 0 / +0 |
| UAI | a: gate10 | 18 | +6 | +0.3 | 6.8 | -27.3 | 0 0 0 0 1 | 1 | 0 | 0 / +0 |
| UAI | d2: gate10+tout120 | 18 | +147 | +7.3 | 0.6 | -1.4 | 0 0 0 0 0 | 0 | 0 | 0 / +0 |
| UAI | e: gate10+stop15V | 18 | +6 | +0.3 | 6.8 | -27.3 | 0 0 0 0 1 | 1 | 0 | 0 / +0 |
| UAI | f: gate10+leg1V | 17 | -10 | -0.5 | 6.8 | -27.3 | 0 0 0 0 1 | 1 | 0 | 0 / +0 |
| IRYS | h6c | 23 | +45 | +2.2 | 8.1 | -8.3 | 2 0 0 0 5 | 0 | 0 | 0 / +0 |
| IRYS | nr+Gd | 17 | -7 | -0.3 | 4.5 | -8.3 | 1 0 0 0 3 | 0 | 0 | 0 / +0 |
| IRYS | c: cap1 | 10 | -48 | -9.5 | 18.9 | -8.3 | 0 0 0 0 4 | 1 | 0 | 0 / +0 |
| IRYS | a: gate10 | 17 | +26 | +1.3 | 4.5 | -8.3 | 1 0 0 0 3 | 0 | 0 | 0 / +0 |
| IRYS | d2: gate10+tout120 | 17 | +47 | +2.3 | 4.2 | -11.4 | 1 0 0 0 1 | 0 | 2 | 0 / +0 |
| IRYS | e: gate10+stop15V | 17 | +26 | +1.3 | 4.5 | -8.3 | 1 0 0 0 3 | 0 | 0 | 0 / +0 |
| IRYS | f: gate10+leg1V | 15 | -10 | -0.5 | 4.5 | -8.3 | 1 0 0 0 3 | 0 | 0 | 0 / +0 |
| AIN | h6c | 165 | +980 | +19.6 | 1.3 | -7.5 | 7 0 0 14 3 | 0 | 0 | 0 / +0 |
| AIN | nr+Gd | 114 | +604 | +15.1 | 1.6 | -7.5 | 5 0 0 0 3 | 0 | 0 | 0 / +0 |
| AIN | c: cap1 | 62 | +270 | +27.0 | 4.6 | -7.5 | 0 0 0 0 2 | 0 | 0 | 0 / +0 |
| AIN | a: gate10 | 102 | +539 | +13.5 | 2.3 | -7.5 | 5 0 0 0 4 | 1 | 1 | 0 / +0 |
| AIN | d2: gate10+tout120 | 102 | +514 | +20.5 | 3.1 | -6.6 | 7 0 0 0 2 | 3 | 6 | 0 / +0 |
| AIN | e: gate10+stop15V | 100 | +497 | +12.4 | 2.3 | -7.5 | 5 0 0 0 4 | 1 | 1 | 0 / +0 |
| AIN | f: gate10+leg1V | 89 | +477 | +19.1 | 3.7 | -7.5 | 4 0 0 0 4 | 1 | 1 | 0 / +0 |
| BULLA | h6c | 43 | +201 | +8.0 | 1.6 | -4.4 | 1 0 0 5 0 | 0 | 0 | 0 / +0 |
| BULLA | nr+Gd | 33 | +143 | +5.7 | 1.6 | -4.4 | 1 0 0 0 0 | 0 | 0 | 0 / +0 |
| BULLA | c: cap1 | 18 | -4 | -0.9 | 7.2 | -4.4 | 0 0 0 0 0 | 0 | 0 | 0 / +0 |
| BULLA | a: gate10 | 28 | +130 | +5.2 | 1.6 | -4.4 | 1 0 0 0 0 | 0 | 0 | 0 / +0 |
| BULLA | d2: gate10+tout120 | 28 | +76 | +3.0 | 1.6 | -7.6 | 1 0 0 0 1 | 1 | 1 | 0 / +0 |
| BULLA | e: gate10+stop15V | 28 | +130 | +5.2 | 1.6 | -4.4 | 1 0 0 0 0 | 0 | 0 | 0 / +0 |
| BULLA | f: gate10+leg1V | 26 | +108 | +4.3 | 1.8 | -4.4 | 1 0 0 0 0 | 0 | 0 | 0 / +0 |
| AGT | h6c | 47 | +119 | +4.0 | 4.5 | -7.1 | 4 0 0 0 5 | 0 | 0 | 0 / +0 |
| AGT | nr+Gd | 41 | +174 | +5.8 | 2.3 | -5.6 | 2 0 0 0 2 | 0 | 0 | 0 / +0 |
| AGT | c: cap1 | 16 | -7 | -1.4 | 15.3 | -7.1 | 0 0 0 0 2 | 2 | 0 | 0 / +0 |
| AGT | a: gate10 | 24 | +217 | +10.8 | 0.0 | 0.1 | 0 0 0 0 0 | 0 | 0 | 0 / +0 |
| AGT | d2: gate10+tout120 | 24 | +139 | +6.9 | 1.6 | -2.7 | 1 0 0 0 0 | 1 | 0 | 0 / +0 |
| AGT | e: gate10+stop15V | 24 | +151 | +7.5 | 2.9 | -11.6 | 0 0 0 0 1 | 1 | 0 | 0 / +0 |
| AGT | f: gate10+leg1V | 24 | +217 | +10.8 | 0.0 | 0.1 | 0 0 0 0 0 | 0 | 0 | 0 / +0 |
| Q | h6c | 98 | +110 | +2.8 | 10.9 | -19.0 | 5 0 1 0 8 | 0 | 0 | 0 / +0 |
| Q | nr+Gd | 77 | -123 | -3.1 | 10.9 | -19.0 | 5 0 1 0 8 | 0 | 0 | 0 / +0 |
| Q | c: cap1 | 35 | -27 | -5.4 | 26.9 | -19.0 | 0 0 0 0 3 | 0 | 0 | 0 / +0 |
| Q | a: gate10 | 70 | -103 | -3.4 | 12.1 | -19.0 | 4 0 1 0 7 | 0 | 0 | 0 / +0 |
| Q | d2: gate10+tout120 | 70 | -213 | -7.1 | 15.4 | -12.7 | 5 0 1 0 13 | 7 | 12 | 0 / +0 |
| Q | e: gate10+stop15V | 67 | -142 | -4.7 | 12.8 | -19.0 | 5 8 1 0 7 | 9 | 1 | 0 / +0 |
| Q | f: gate10+leg1V | 64 | -193 | -6.4 | 13.5 | -19.0 | 5 0 1 0 7 | 1 | 0 | 0 / +0 |
| PTB | h6c | 23 | -265 | -10.6 | 12.3 | -13.4 | 1 0 1 3 6 | 0 | 0 | 0 / +0 |
| PTB | nr+Gd | 19 | -279 | -11.2 | 12.3 | -13.4 | 1 0 1 0 6 | 0 | 0 | 0 / +0 |
| PTB | c: cap1 | 13 | -99 | -19.8 | 23.5 | -13.4 | 0 0 0 0 2 | 0 | 0 | 0 / +0 |
| PTB | a: gate10 | 16 | -294 | -14.7 | 15.6 | -13.4 | 1 0 1 0 6 | 0 | 0 | 0 / +0 |
| PTB | d2: gate10+tout120 | 16 | -303 | -15.1 | 15.7 | -14.5 | 1 0 1 0 6 | 0 | 8 | 0 / +0 |
| PTB | e: gate10+stop15V | 16 | -376 | -18.8 | 19.7 | -16.9 | 1 0 1 0 6 | 0 | 8 | 0 / +0 |
| PTB | f: gate10+leg1V | 16 | -294 | -14.7 | 15.6 | -13.4 | 1 0 1 0 6 | 0 | 0 | 0 / +0 |
| ARIA | h6c | 143 | +141 | +4.7 | 2.8 | -5.6 | 8 0 0 0 2 | 0 | 0 | 0 / +0 |
| ARIA | nr+Gd | 90 | +67 | +2.2 | 2.8 | -5.6 | 5 0 0 0 2 | 0 | 0 | 0 / +0 |
| ARIA | c: cap1 | 58 | +25 | +5.1 | 7.8 | -5.6 | 0 0 0 0 1 | 0 | 0 | 0 / +0 |
| ARIA | a: gate10 | 90 | +67 | +2.2 | 2.8 | -5.6 | 5 0 0 0 2 | 0 | 0 | 0 / +0 |
| ARIA | d2: gate10+tout120 | 90 | +57 | +1.9 | 2.8 | -5.6 | 5 0 0 0 2 | 0 | 0 | 0 / +0 |
| ARIA | e: gate10+stop15V | 90 | +67 | +2.2 | 2.8 | -5.6 | 5 0 0 0 2 | 0 | 0 | 0 / +0 |
| ARIA | f: gate10+leg1V | 88 | +87 | +4.3 | 4.2 | -5.6 | 3 0 0 0 2 | 0 | 0 | 0 / +0 |
| TRUTH | h6c | 21 | +59 | +2.4 | 0.4 | -1.3 | 2 0 0 0 0 | 0 | 0 | 0 / +0 |
| TRUTH | nr+Gd | 21 | +59 | +2.4 | 0.4 | -1.3 | 2 0 0 0 0 | 0 | 0 | 0 / +0 |
| TRUTH | c: cap1 | 8 | +4 | +0.8 | 2.2 | -1.3 | 0 0 0 0 0 | 0 | 0 | 0 / +0 |
| TRUTH | a: gate10 | 21 | +59 | +2.4 | 0.4 | -1.3 | 2 0 0 0 0 | 0 | 0 | 0 / +0 |
| TRUTH | d2: gate10+tout120 | 21 | +3 | +0.1 | 1.7 | -3.5 | 3 0 0 0 0 | 1 | 2 | 0 / +0 |
| TRUTH | e: gate10+stop15V | 21 | +59 | +2.4 | 0.4 | -1.3 | 2 0 0 0 0 | 0 | 0 | 0 / +0 |
| TRUTH | f: gate10+leg1V | 19 | +53 | +2.1 | 0.5 | -1.3 | 2 0 0 0 0 | 0 | 0 | 0 / +0 |
| EPIC | h6c | 28 | +68 | +3.4 | 0.8 | -0.8 | 0 0 0 7 0 | 0 | 0 | 0 / +0 |
| EPIC | nr+Gd | 14 | +52 | +3.5 | 0.3 | -0.8 | 0 0 0 0 0 | 0 | 0 | 0 / +0 |
| EPIC | c: cap1 | 11 | +31 | +6.2 | 0.8 | -0.8 | 0 0 0 0 0 | 0 | 0 | 0 / +0 |
| EPIC | a: gate10 | 14 | +52 | +3.5 | 0.3 | -0.8 | 0 0 0 0 0 | 0 | 0 | 0 / +0 |
| EPIC | d2: gate10+tout120 | 14 | +52 | +3.5 | 0.3 | -0.8 | 0 0 0 0 0 | 0 | 0 | 0 / +0 |
| EPIC | e: gate10+stop15V | 14 | +52 | +3.5 | 0.3 | -0.8 | 0 0 0 0 0 | 0 | 0 | 0 / +0 |
| EPIC | f: gate10+leg1V | 14 | +52 | +3.5 | 0.3 | -0.8 | 0 0 0 0 0 | 0 | 0 | 0 / +0 |

## 4. The two owner cases under every variant (`owner-cases.md`; every fill: `episode-A-irys.md`, `episode-B-uai.md`)
| variant | IRYS 23.10 23:00-23:30: fills / $ / worst fill $ | the fill nearest 23:10: entry, $, how, held s | UAI 08.11 05:15-05:45: fills / $ / worst fill $ |
|---|---|---|---|
| h6c | 5 / +148 / -41 | 23.10 23:10:23, -41, 0, 195.5 | 10 / -1569 / -168 |
| h6c+Gd | 5 / +148 / -41 | 23.10 23:10:23, -41, 0, 195.5 | 10 / -1569 / -168 |
| nr | 2 / +24 / -41 | 23.10 23:10:23, -41, 0, 195.5 | 10 / -1569 / -168 |
| nr+Gd | 2 / +24 / -41 | 23.10 23:10:23, -41, 0, 195.5 | 10 / -1569 / -168 |
| nr+Gd+cap2 | 2 / +24 / -41 | 23.10 23:10:23, -41, 0, 195.5 | 2 / -335 / -168 |
| c: cap1 | 2 / +24 / -41 | 23.10 23:10:23, -41, 0, 195.5 | 1 / -168 / -168 |
| a: gate10 | 2 / +24 / -41 | 23.10 23:10:23, -41, 0, 195.5 | 1 / -136 / -136 |
| a: gate8 | 2 / +24 / -41 | 23.10 23:10:23, -41, 0, 195.5 | 1 / -136 / -136 |
| a: gate12 | 2 / +24 / -41 | 23.10 23:10:23, -41, 0, 195.5 | 3 / -227 / -136 |
| a: gate15 | 2 / +24 / -41 | 23.10 23:10:23, -41, 0, 195.5 | 6 / -491 / -168 |
| b: gate10+cap1 | 2 / +24 / -41 | 23.10 23:10:23, -41, 0, 195.5 | 1 / -136 / -136 |
| d: gate10+BE60 | 2 / +66 / 0 | 23.10 23:10:23, +0, 10, 66.7 | 1 / +0 / 0 |
| d: gate10+BE120 | 1 / +0 / 0 | 23.10 23:10:23, +0, 10, 1521.8 | 1 / +0 / 0 |
| d: gate10+BE300 | 2 / +24 / -41 | 23.10 23:10:23, -41, 0, 195.5 | 1 / -138 / -138 |
| d2: gate10+tout60 | 2 / +34 / -32 | 23.10 23:10:23, -32, 2, 60.0 | 1 / -3 / -3 |
| d2: gate10+tout120 | 2 / +9 / -57 | 23.10 23:10:23, -57, 2, 120.0 | 1 / +10 / 10 |
| d2: gate10+tout300 | 2 / +24 / -41 | 23.10 23:10:23, -41, 0, 195.5 | 1 / -82 / -82 |
| e: gate10+stop10V | 1 / -165 / -165 | 23.10 23:10:23, -165, 8, 174.2 | 1 / -136 / -136 |
| e: gate10+stop15V | 2 / +24 / -41 | 23.10 23:10:23, -41, 0, 195.5 | 1 / -136 / -136 |
| e: gate10+stop20V | 2 / +24 / -41 | 23.10 23:10:23, -41, 0, 195.5 | 1 / -136 / -136 |
| f: gate10+leg1V | 2 / +24 / -41 | 23.10 23:10:23, -41, 0, 195.5 | 1 / -136 / -136 |
| f: gate10+leg0.5V | 2 / +24 / -41 | 23.10 23:10:23, -41, 0, 195.5 | 1 / -136 / -136 |
| f: gate10+leg2V | 2 / +24 / -41 | 23.10 23:10:23, -41, 0, 195.5 | 1 / -136 / -136 |
| g: gate10+stop15V+tout120 | 2 / +9 / -57 | 23.10 23:10:23, -57, 2, 120.0 | 1 / +10 / 10 |

## 5. The choice (`choice.md`)
chosen: c: cap1

The rule (written before the run): fewest nonsense episodes a-e among the headline variants, subject to net $ >= the cap-1 net on AIN, BULLA and AGT (1 $ band); ties: fewer made by the guard, more fills. Latency 4 ms.

| headline variant | nonsense episodes a-e | made by the guard | altered | fills | AIN $ (vs cap 1) | BULLA $ | AGT $ | IRYS $ (shown, not in the rule) | passes the rule |
|---|---|---|---|---|---|---|---|---|---|
| c: cap1 | 17 | 3 | 0 | 282 | +270 (+0) | -4 (+0) | -7 (+0) | -48 (+0) | yes <- chosen |
| a: gate10 | 47 | 2 | 2 | 453 | +539 (+269) | +130 (+134) | +217 (+224) | +26 (+73) | yes |
| b: gate10+cap1 | 16 | 4 | 0 | 273 | +244 (-26) | -9 (-5) | +69 (+76) | -48 (+0) | no |
| d: gate10+BE120 | 37 | 18 | 12 | 447 | -6 (-276) | +123 (+128) | +148 (+155) | -1083 (-1036) | no |
| d2: gate10+tout120 | 53 | 13 | 33 | 453 | +514 (+243) | +76 (+80) | +139 (+146) | +47 (+94) | yes |
| e: gate10+stop15V | 57 | 12 | 11 | 448 | +497 (+227) | +130 (+134) | +151 (+158) | +26 (+73) | yes |
| f: gate10+leg1V | 45 | 3 | 2 | 424 | +477 (+207) | +108 (+113) | +217 (+224) | -10 (+38) | yes |
| g: gate10+stop15V+tout120 | 58 | 18 | 33 | 448 | +527 (+256) | +76 (+80) | +73 (+80) | +47 (+94) | yes |

## 6. Caveats
- One month, ONE UAI event carries most of the gate's gain (UAI −1 491 → +6 $); seen data, nothing registered, no critic record on N2; the headline values were fixed in the code before the run, the gate value 10 V comes from the turbo-critic record (fitted to the same month: n / a on another window; 14.11–13.12 stays closed).
- cap 1 wins by the count and costs the good coins: vs nr+Gd AIN +604 → +270, BULLA +143 → −4, AGT +174 → −7, UAI −1 491 → −157; the gate keeps them but leaves the class a / e stacks of Q, PTB, ARIA, AIN. The count rule favours the cap; the owner's thesis favours the gate — his call.
- BE120 is bad in a collapse (IRYS −1 083 $: no stop, no timeout, the target waits for the return); the clock arm 2 (taker at T) costs altered exits on 33 fills; stack stop 10 V makes IRYS 23:10 −165 $ and 8 class b fills.
- Refusal counts (`refusals-month.csv`) are refusal events per decision second, not distinct fills.
- Not checked: the gate on K8 take 1 V + stop and on the no-floor layer; capital per coin under the variants beyond the max-open rule; the gate's unit V on the one-year history.
