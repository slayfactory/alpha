# TK-1125 N2 — nonsense guards v2: entry gate in the coin's own unit, cap 1 across windows, clock, V stack stop; one order per price, no re-entry (executor, 18.12.2026; rerun after the verifier's RETURN)

**Result (label: direction; seen data, ONE month 14.10–13.11.2026 by UTC entry date, a description, nothing registered; every % is of the coin's own capital, one coin per row, counts of episodes are counts, never $).** The cap now counts every position of the coin that is still open at the fill instant, across the coin's windows (§0): **cap 1 has 0 fills entered while a same-side position was open (was 2 in the month, 4 in the year); cap 2 has 0 over its limit (was 4 in the month, 7 in the year)**. By the rule written before the run the layer `wk-n2` is still `c: cap1`: **280 fills (was 282), 17 nonsense episodes (a 0, b 0, c 0, d 0, e 17), Σ +130.2 $ (was +123.1 $)**; the base `nr+Gd` (66 episodes: a 26, c 3, e 37) and h6c (114) are unchanged, h6c = the stored K8 variant 180 fill by fill (3 907 / 3 907, `reconcile.csv`).
**The thesis of the rerun holds for the cap: it removed exactly the doubled positions and changed nothing else.** `c: cap1`, whole year: 1 600 → 1 596 fills, 4 removed (AIN 06.11, ICNT 07.11 in the month; SKYAI 22.05, PTB 05.08 outside it), 0 added, 0 fills with another exit; `nr+Gd+cap2` 7 removed / 0 added / 0 changed; `b: gate10+cap1` 3 / 0 / 0 (`xw-check.md`, `xw-removed.md`). The two month fills removed from the layer lost −0.8 $ (AIN) and −6.2 $ (ICNT). The clock variants `d: gate10+BE60/120/300` moved by up to 9 fills (the clock reads the carried positions; 0 changed exits); carrying the one-price guard changed no fill of any variant without a cap or the clock (0 removed, 0 added).
**AIN capital recomputed: cap 1 holds one position at a time, so the capital is 500 $ (was 1 000 $ with the doubled position): net +54.2 % (+271 $), max drawdown 9.3 %, Sharpe 6.1, worst trade −7.5 %, 61 trades; before: +27.0 % on 1 000 $.** Under the one-position rule every coin of `c: cap1` has capital 500 $, so its % are on a 500 $ base and are NOT comparable with the 2 000 – 5 000 $ bases of `nr+Gd` / `a: gate10` by size alone — read them as the share of the capital the rule puts at risk.
**What the % table says that the $ table did not (§3, all 26 coins, `risk-month.csv`): cap 1 against `nr+Gd` — net % higher on 9 coins, equal on 6, lower on 11; max drawdown % lower on 0, equal on 13, higher on 13 (median 1.2 % against 0.6 %).** UAI 08.11 stays at −31.4 % (−157 $ on 500 $; worst trade −33.5 %, drawdown 35.1 %) against −29.8 % for `nr+Gd` (−1 491 $ on 5 000 $): cap 1 cuts the dollars by cutting the exposure to one position, it does not cut the liquidation trade. The entry gate `a: gate10` keeps UAI at +0.3 % (drawdown 6.8 %, worst trade −27.3 %) and AIN +13.5 % (drawdown 2.3 %), and against `nr+Gd` it has net % higher on 5 / equal 16 / lower 5 and drawdown % lower on 3 / equal 19 / higher on 4. The count rule (fewest nonsense episodes) picks cap 1, the % reading favours the gate — the owner's call (§6).
Latency 2 ms (srv `/data/tk1125/wick-n2x-lat2`, same code): `c: cap1` 280 fills / 17 episodes, `nr+Gd` 517 / 66, gate 10 V 455 / 47; 0 over the cap; AIN cap 1 +53.5 % (+267 $, capital 500 $, drawdown 9.3 %); the rule picks `c: cap1` again (`lat2-*.md`). The 3 ms run of the first N2 pass was not rerun (the cap change is the same at every latency).

Owner words: «а нужно чтобы он не денег добавил а идиотизма сократил» · «это тоже какая то невменозная хуйня IRYSUSDT · 23.10 23:10» · «по факту ликвидация. че в сделке делаем? UAIUSDT · 08.11 05:20» · «почему некоторые сделки задвоены некоторые затроены?» · «причем тут 9 месяцев если я говорил вообще про один?» · «одна заявка на цену - это про дубли чтоли? ну да одна заявка на цену это бессмысленно по 2 или 3 на одну цену» · «повторный вход - запрещен пока не придумана такая гипотеза обоснованная» · «задержку я сказал титровать до 2 мс» · «стопа и таймаута нет - что стопа нет это прикол конечно» · «если цель уже пройдена в момент входа - позиция закрывается - что за маразм написан?» · «какой ёбаный абсурд что ты результаты даёшь в пнл и ни в каких метриках больше ни шарп, ни просадка, ни макс доход макс убыток, ниче такого. и я уже говорил что все нужно в ПРОЦЕНТАХ!»
Thesis (brief): the nonsense can be cut by guards that fire only on nonsense, so the good coins (AIN, BULLA, AGT, IRYS) keep their result, unlike N1's four guards. Spec: the turbo-critic record `docs/research/reviews/tk1125-turbo-critic-2026-12-18-n1.md`. The rerun thesis (cap across windows): a cap counted over all of a coin's open positions removes the 2 doubled positions of wk-n2 without changing the other fills — measured above: yes for cap 1 and cap 2.

## 0. The correction: the cap across windows (verifier RETURN, 18.12.2026)
Verifier: «cap 1 holds only inside one 2 h window, so wk-n2 has 2 doubled positions in 282 fills (AIN 06.11 04:53, ICNT 07.11 11:22); cap 2 exceeds its limit 4 times». Cause: the coin's windows are 2 h and back to back (5 713 windows, none overlapping in time), every window was run alone, so a position opened a few seconds before a window edge — still open, waiting for the return to the centre — was invisible to the next window's cap (AIN: a long at 0.12406 opened 08:52:51 GMT+4 in the window of 06:53, the next window from 08:53:00 filled a second long at 0.11585 at 08:53:28).
Fix (`wick_n2_kernel.py`, `wick_n2.py`): the coin's windows run in time order and each variant carries the open positions (exit time, entry price, entry fee, entry time) from window to window; the cap, the one-price guard and the clock's stale arm read the carried positions that are still open at the fill instant (exit time after the fill), exactly as the window's own positions. No look-ahead: a carried position was filled before the next window began, and the check is made at the entry ms. The leg reading and the stack stop keep the window's own stack (their reference is the stack's first entry; a stop flushes only the window's own positions): NOT carried. `N2_XW=0` switches the carry off.
Checks: tests 10 passed on srv (`test_wick_n2.py`: cap k holds over two consecutive windows of a random tape; a hand-made carried position blocks its side under cap 1, its price under the one-price guard, and only while it is open; with no guard the carry is not read); regression `xw-regression.md` — the carry switched off reproduces the first N2 run on AIN and ICNT, all 24 variants, 5 005 of 5 005 rows identical; `reconcile.csv` h6c 3 907 / 3 907, max |Δnet| 0.0 bps; cross-window check of every variant `xw-check.md` (fills over the cap, fills at a price already open, what the carry removed / added / changed; the same count on the first run alone: `xw-check-first-run.md` — cap 1 over the cap 4 in the year / 2 in the month, cap 2 7 / 4, gate + cap 1 3 / 2), the removed fills one by one `xw-removed.md`.
Wall: 677 s at 4 ms and 578 s at 2 ms on 4 shards (base 490 s on 6 shards for 23 variants; Slow: srv load 6 – 12 of 8 cores, the two E1 units were live).

## 1. What was run (24 variants on h6c, one pass, `wick_n2.py`; kernel `wick_n2_kernel.py`, tests `test_wick_n2.py` 10 passed on srv)
Every variant except the references stands on **nr+Gd** = h6c + one order per price (a rung whose fill price equals the entry price of an open same-side position is not filled) + NO re-entry (a rung that was filled is not armed again in its window, ≤ 2 h; a rung refused by a guard was never filled and is re-armed at the next decision second). V = the coin's own burst unit of the touch second (the `unit` column).
References: `h6c` (re-entry, no guard; reconciled to the stored K8 variant 180: 3 907 / 3 907 fills, max |Δnet| 0.0 bps, max |Δt_out| 0 ms, `reconcile.csv`), `h6c+Gd`, `nr`, `nr+Gd`, `nr+Gd+cap2` (N1's cap). Named variants: **c** `cap1` (cap 1 counted over ALL the coin's windows, see §0); **a** `gate10` = no rung is filled 10 V or more from the live centre (neighbours 8 / 12 / 15 shown, not chosen); **b** gate10 + cap 1; **d** gate10 + clock T: after T s the side takes no new rung and the target of an open position moves from the live centre to break-even (BE60 / **BE120** / BE300); **d2** gate10 + a taker exit at T (tout60 / **tout120** / tout300; the K8 time-out order, arrives 4 ms later); **e** gate10 + a stack stop at the stack's first entry ∓ 15 V (10 / **15** / 20), every same-side position leaves at the stop print, NO window block: the side is off until a rung would fill within 1 V of the live centre; **f** gate10 + leg reading (no new rung while the centre has moved ≥ 1 V (0.5 / **1** / 2) toward the price since the stack's first entry; V and centre of the first entry — reproduces the critic's counts UAI 8 fills −872, AIN 19 +111 on the stored fills); **g** gate10 + stack stop 15 V + timeout 120 s (the owner's «стопа и таймаута нет»). The headline value of each (bold) was written in the code before the run (`HEADLINE`, `wick_n2_agg.py`); the neighbours are shown, never chosen.
**Choice rule (written before the run):** among the headline variants the fewest nonsense episodes a + b + c + d + e (counts over coin rows) subject to net $ ≥ the cap-1 net on AIN, BULLA and AGT (1 $ band); ties: fewer made by the guard, more fills. `choice.md`. «Made by the guard» = the episode has no twin in an episode of the same class in the base nr+Gd (twin = same coin, side, rung, entry ms); «altered» = it was there but a fill has another exit.
Capital = the most positions open at once × 500 $ (net % and dd % are of that); month 14.10–13.11 by UTC entry date, times GMT+4, per coin, never pooled.

## 2. Counts per variant (`counts-month.md`; sum over coin rows of COUNTS, never $)
| variant | coins | fills | a | b | c | d | e | nonsense a-e | made by the guard | altered | coins net higher / equal / lower than nr+Gd | than c: cap1 | how 1: n / $ (sum over coin rows) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| h6c | 26 | 697 | 34 | 0 | 3 | 35 | 42 | 114 | 0 | 0 | 12 / 12 / 2 | 15 / 5 / 6 | 0 / +0 |
| h6c+Gd | 26 | 645 | 34 | 0 | 3 | 0 | 42 | 79 | 0 | 0 | 9 / 16 / 1 | 15 / 6 / 5 | 0 / +0 |
| nr | 26 | 553 | 27 | 0 | 3 | 26 | 37 | 93 | 0 | 0 | 7 / 18 / 1 | 13 / 5 / 8 | 0 / +0 |
| nr+Gd | 26 | 517 | 26 | 0 | 3 | 0 | 37 | 66 | 0 | 0 | 0 / 26 / 0 | 13 / 6 / 7 | 0 / +0 |
| nr+Gd+cap2 | 26 | 394 | 0 | 0 | 3 | 0 | 26 | 29 | 1 | 0 | 6 / 12 / 8 | 12 / 7 / 7 | 0 / +0 |
| c: cap1 | 26 | 280 | 0 | 0 | 0 | 0 | 17 | 17 | 3 | 0 | 7 / 6 / 13 | 0 / 26 / 0 | 0 / +0 |
| a: gate10 | 26 | 453 | 21 | 0 | 2 | 0 | 24 | 47 | 2 | 2 | 6 / 15 / 5 | 13 / 6 / 7 | 0 / +0 |
| a: gate8 | 26 | 418 | 20 | 0 | 2 | 0 | 23 | 45 | 2 | 1 | 8 / 12 / 6 | 13 / 6 / 7 | 0 / +0 |
| a: gate12 | 26 | 482 | 23 | 0 | 3 | 0 | 28 | 54 | 5 | 1 | 4 / 19 / 3 | 13 / 5 / 8 | 0 / +0 |
| a: gate15 | 26 | 497 | 24 | 0 | 3 | 0 | 31 | 58 | 4 | 3 | 3 / 21 / 2 | 13 / 6 / 7 | 0 / +0 |
| b: gate10+cap1 | 26 | 271 | 0 | 0 | 0 | 0 | 15 | 15 | 3 | 0 | 8 / 5 / 13 | 4 / 19 / 3 | 0 / +0 |
| d: gate10+BE60 | 26 | 435 | 5 | 0 | 2 | 0 | 17 | 24 | 14 | 10 | 11 / 3 / 12 | 16 / 1 / 9 | 0 / +0 |
| d: gate10+BE120 | 26 | 446 | 12 | 0 | 2 | 0 | 23 | 37 | 18 | 12 | 9 / 8 / 9 | 17 / 3 / 6 | 0 / +0 |
| d: gate10+BE300 | 26 | 451 | 19 | 0 | 3 | 0 | 24 | 46 | 9 | 6 | 5 / 15 / 6 | 14 / 6 / 6 | 0 / +0 |
| d2: gate10+tout60 | 26 | 453 | 27 | 0 | 2 | 0 | 17 | 46 | 16 | 30 | 9 / 4 / 13 | 16 / 1 / 9 | 0 / +0 |
| d2: gate10+tout120 | 26 | 453 | 26 | 0 | 2 | 0 | 25 | 53 | 13 | 33 | 6 / 10 / 10 | 12 / 5 / 9 | 0 / +0 |
| d2: gate10+tout300 | 26 | 453 | 22 | 0 | 2 | 0 | 23 | 47 | 3 | 13 | 5 / 15 / 6 | 13 / 6 / 7 | 0 / +0 |
| e: gate10+stop10V | 26 | 442 | 25 | 8 | 3 | 0 | 34 | 70 | 26 | 22 | 4 / 13 / 9 | 12 / 6 / 8 | 0 / +0 |
| e: gate10+stop15V | 26 | 448 | 22 | 8 | 2 | 0 | 25 | 57 | 12 | 11 | 4 / 15 / 7 | 13 / 6 / 7 | 0 / +0 |
| e: gate10+stop20V | 26 | 448 | 22 | 3 | 3 | 0 | 25 | 53 | 8 | 5 | 4 / 15 / 7 | 13 / 6 / 7 | 0 / +0 |
| f: gate10+leg1V | 26 | 424 | 19 | 0 | 2 | 0 | 24 | 45 | 3 | 2 | 5 / 13 / 8 | 13 / 6 / 7 | 0 / +0 |
| f: gate10+leg0.5V | 26 | 416 | 18 | 0 | 2 | 0 | 24 | 44 | 3 | 1 | 4 / 13 / 9 | 14 / 6 / 6 | 0 / +0 |
| f: gate10+leg2V | 26 | 434 | 21 | 0 | 2 | 0 | 24 | 47 | 3 | 2 | 5 / 13 / 8 | 13 / 6 / 7 | 0 / +0 |
| g: gate10+stop15V+tout120 | 26 | 448 | 25 | 8 | 2 | 0 | 23 | 58 | 18 | 33 | 6 / 10 / 10 | 12 / 5 / 9 | 0 / +0 |

## 3. Per coin, the owner's metric set in % of the coin's own capital (all 26 coins × 24 variants: `tables-month.md`, `key-coins-month.md`, `risk-month.csv`; 2 ms: `lat2-*`)
Capital = the most positions of the coin open at once (both sides, ALL windows) × 500 $. Net / gross profit / gross loss / max drawdown in % of that capital (the drawdown on the running realised result in the order of the exits); Sharpe = mean / std of the coin's daily result / capital over the days 14.10 – 13.11 (a day without an exit = 0) × √365; best / worst trade = % of its own 500 $ position (net of fees); MFE / MAE = the best / worst price excursion of the position from its entry in % of the entry price (gross of fees), median / worst; the $ columns are the last two. 4 ms, the 12 key coins (the rows of the other 14 coins and of the other 20 variants are in the files):
| coin | variant | trades | net % | gross profit % | gross loss % | max drawdown % | Sharpe | best trade % | worst trade % | max losses in a row | win rate % | MFE % median / worst | MAE % median / worst | episodes a b c d e | capital $ | net $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| AGTUSDT | h6c | 47 | +4.0 | 11.0 | -7.0 | 4.5 | 2.5 | +5.9 | -7.1 | 4 | 74 | 2.05 / 0.00 | -4.50 / -18.42 | 4 0 0 0 5 | 3000 | +119 |
| AGTUSDT | nr+Gd | 41 | +5.8 | 9.3 | -3.5 | 2.3 | 5.1 | +5.9 | -5.6 | 3 | 80 | 1.97 / 0.00 | -4.04 / -18.42 | 2 0 0 0 2 | 3000 | +174 |
| AGTUSDT | c: cap1 | 16 | -1.4 | 17.7 | -19.1 | 15.3 | -0.6 | +5.9 | -7.1 | 2 | 69 | 1.93 / 0.00 | -4.77 / -18.42 | 0 0 0 0 2 | 500 | -7 |
| AGTUSDT | a: gate10 | 24 | +10.8 | 10.8 | 0.0 | 0.0 | 6.7 | +5.9 | 0.1 | 0 | 100 | 2.13 / 0.25 | -1.84 / -18.42 | 0 0 0 0 0 | 2000 | +217 |
| AINUSDT | h6c | 165 | +19.6 | 25.5 | -5.9 | 1.3 | 7.3 | +12.1 | -7.5 | 9 | 74 | 1.82 / 0.00 | -1.60 / -15.78 | 7 0 0 14 3 | 5000 | +980 |
| AINUSDT | nr+Gd | 114 | +15.1 | 21.6 | -6.5 | 1.6 | 6.3 | +12.1 | -7.5 | 6 | 71 | 1.82 / 0.00 | -2.02 / -13.37 | 5 0 0 0 3 | 4000 | +604 |
| AINUSDT | c: cap1 | 61 | +54.2 | 85.0 | -30.8 | 9.3 | 6.1 | +9.3 | -7.5 | 4 | 67 | 1.40 / 0.00 | -1.62 / -13.37 | 0 0 0 0 2 | 500 | +271 |
| AINUSDT | a: gate10 | 102 | +13.5 | 20.3 | -6.9 | 2.3 | 6.2 | +12.1 | -7.5 | 6 | 74 | 1.81 / 0.00 | -1.80 / -12.80 | 5 0 0 0 4 | 4000 | +539 |
| ARIAUSDT | h6c | 143 | +4.7 | 12.9 | -8.2 | 2.8 | 4.7 | +2.6 | -5.6 | 4 | 71 | 0.64 / 0.00 | -0.86 / -11.25 | 8 0 0 0 2 | 3000 | +141 |
| ARIAUSDT | nr+Gd | 90 | +2.2 | 7.7 | -5.5 | 2.8 | 4.3 | +2.2 | -5.6 | 4 | 68 | 0.64 / 0.03 | -0.89 / -11.25 | 5 0 0 0 2 | 3000 | +67 |
| ARIAUSDT | c: cap1 | 58 | +5.1 | 25.5 | -20.4 | 7.8 | 3.2 | +2.1 | -5.6 | 4 | 64 | 0.55 / 0.00 | -0.67 / -11.25 | 0 0 0 0 1 | 500 | +25 |
| ARIAUSDT | a: gate10 | 90 | +2.2 | 7.7 | -5.5 | 2.8 | 4.3 | +2.2 | -5.6 | 4 | 68 | 0.64 / 0.03 | -0.89 / -11.25 | 5 0 0 0 2 | 3000 | +67 |
| BRUSDT | h6c | 7 | +8.4 | 8.4 | 0.0 | 0.0 | 4.8 | +4.2 | 0.9 | 0 | 100 | 2.91 / 2.31 | 0.00 / -1.39 | 0 0 0 0 0 | 1000 | +84 |
| BRUSDT | nr+Gd | 7 | +8.4 | 8.4 | 0.0 | 0.0 | 4.8 | +4.2 | 0.9 | 0 | 100 | 2.91 / 2.31 | 0.00 / -1.39 | 0 0 0 0 0 | 1000 | +84 |
| BRUSDT | c: cap1 | 5 | +11.4 | 11.4 | 0.0 | 0.0 | 4.9 | +3.1 | 0.9 | 0 | 100 | 2.64 / 2.31 | -0.01 / -1.39 | 0 0 0 0 0 | 500 | +57 |
| BRUSDT | a: gate10 | 5 | +5.1 | 5.1 | 0.0 | 0.0 | 4.8 | +3.1 | 0.9 | 0 | 100 | 2.91 / 2.31 | 0.00 / -1.39 | 0 0 0 0 0 | 1000 | +51 |
| BULLAUSDT | h6c | 43 | +8.0 | 12.2 | -4.2 | 1.6 | 4.9 | +10.6 | -4.4 | 3 | 72 | 1.42 / 0.00 | -1.18 / -9.81 | 1 0 0 5 0 | 2500 | +201 |
| BULLAUSDT | nr+Gd | 33 | +5.7 | 9.5 | -3.8 | 1.6 | 4.0 | +10.6 | -4.4 | 3 | 70 | 1.32 / 0.00 | -1.18 / -9.81 | 1 0 0 0 0 | 2500 | +143 |
| BULLAUSDT | c: cap1 | 18 | -0.9 | 13.6 | -14.4 | 7.2 | -0.7 | +5.1 | -4.4 | 2 | 61 | 0.63 / 0.00 | -1.19 / -9.81 | 0 0 0 0 0 | 500 | -4 |
| BULLAUSDT | a: gate10 | 28 | +5.2 | 8.9 | -3.8 | 1.6 | 3.6 | +10.6 | -4.4 | 3 | 64 | 1.50 / 0.00 | -1.48 / -9.81 | 1 0 0 0 0 | 2500 | +130 |
| EPICUSDT | h6c | 28 | +3.4 | 4.2 | -0.8 | 0.8 | 3.8 | +2.2 | -0.8 | 7 | 75 | 0.90 / 0.08 | -0.49 / -3.11 | 0 0 0 7 0 | 2000 | +68 |
| EPICUSDT | nr+Gd | 14 | +3.5 | 3.7 | -0.3 | 0.3 | 3.9 | +2.2 | -0.8 | 2 | 86 | 0.72 / 0.08 | -0.49 / -3.11 | 0 0 0 0 0 | 1500 | +52 |
| EPICUSDT | c: cap1 | 11 | +6.2 | 7.0 | -0.8 | 0.8 | 4.3 | +1.7 | -0.8 | 2 | 82 | 0.94 / 0.08 | -0.54 / -3.11 | 0 0 0 0 0 | 500 | +31 |
| EPICUSDT | a: gate10 | 14 | +3.5 | 3.7 | -0.3 | 0.3 | 3.9 | +2.2 | -0.8 | 2 | 86 | 0.72 / 0.08 | -0.49 / -3.11 | 0 0 0 0 0 | 1500 | +52 |
| ICNTUSDT | h6c | 15 | -1.2 | 2.4 | -3.5 | 3.5 | -1.1 | +7.2 | -6.1 | 6 | 53 | 1.01 / 0.45 | -1.12 / -6.98 | 1 0 0 1 1 | 3000 | -35 |
| ICNTUSDT | nr+Gd | 14 | -1.4 | 2.1 | -3.5 | 3.5 | -1.4 | +7.2 | -6.1 | 6 | 50 | 0.98 / 0.45 | -1.35 / -6.98 | 1 0 0 0 1 | 3000 | -43 |
| ICNTUSDT | c: cap1 | 7 | +4.3 | 10.7 | -6.4 | 6.1 | 1.4 | +7.2 | -6.1 | 1 | 71 | 0.79 / 0.57 | -0.55 / -6.98 | 0 0 0 0 1 | 500 | +22 |
| ICNTUSDT | a: gate10 | 13 | -1.4 | 2.5 | -3.9 | 3.9 | -1.3 | +7.2 | -6.1 | 5 | 54 | 1.01 / 0.57 | -1.12 / -6.98 | 1 0 0 0 1 | 2500 | -36 |
| IRYSUSDT | h6c | 23 | +2.2 | 14.8 | -12.5 | 8.1 | 2.1 | +17.7 | -8.3 | 4 | 48 | 3.63 / 0.71 | -5.50 / -37.33 | 2 0 0 0 5 | 2000 | +45 |
| IRYSUSDT | nr+Gd | 17 | -0.3 | 7.8 | -8.1 | 4.5 | -0.4 | +13.2 | -8.3 | 3 | 53 | 3.22 / 0.71 | -3.80 / -37.33 | 1 0 0 0 3 | 2000 | -7 |
| IRYSUSDT | c: cap1 | 10 | -9.5 | 18.8 | -28.3 | 18.9 | -3.9 | +13.2 | -8.3 | 3 | 40 | 2.97 / 0.71 | -6.87 / -37.33 | 0 0 0 0 4 | 500 | -48 |
| IRYSUSDT | a: gate10 | 17 | +1.3 | 9.2 | -7.9 | 4.5 | 2.7 | +13.2 | -8.3 | 3 | 59 | 3.22 / 0.71 | -2.87 / -37.33 | 1 0 0 0 3 | 2000 | +26 |
| PTBUSDT | h6c | 23 | -10.6 | 2.5 | -13.1 | 12.3 | -3.2 | +2.5 | -13.4 | 6 | 57 | 0.83 / 0.00 | -0.98 / -18.03 | 1 0 1 3 6 | 2500 | -265 |
| PTBUSDT | nr+Gd | 19 | -11.2 | 1.9 | -13.1 | 12.3 | -3.4 | +2.5 | -13.4 | 6 | 47 | 0.62 / 0.00 | -2.42 / -18.03 | 1 0 1 0 6 | 2500 | -279 |
| PTBUSDT | c: cap1 | 13 | -19.8 | 7.5 | -27.3 | 23.5 | -3.4 | +2.5 | -13.4 | 2 | 62 | 0.83 / 0.00 | -0.98 / -18.03 | 0 0 0 0 2 | 500 | -99 |
| PTBUSDT | a: gate10 | 16 | -14.7 | 1.6 | -16.3 | 15.6 | -3.4 | +2.5 | -13.4 | 6 | 44 | 0.28 / 0.00 | -2.82 / -18.03 | 1 0 1 0 6 | 2000 | -294 |
| QUSDT | h6c | 98 | +2.8 | 18.6 | -15.8 | 10.9 | 0.6 | +8.0 | -19.0 | 9 | 63 | 1.66 / 0.00 | -2.98 / -22.12 | 5 0 1 0 8 | 4000 | +110 |
| QUSDT | nr+Gd | 77 | -3.1 | 12.7 | -15.8 | 10.9 | -0.8 | +8.0 | -19.0 | 9 | 53 | 1.54 / 0.00 | -3.63 / -22.12 | 5 0 1 0 8 | 4000 | -123 |
| QUSDT | c: cap1 | 35 | -5.4 | 39.6 | -45.0 | 26.9 | -0.6 | +4.6 | -19.0 | 3 | 66 | 1.25 / 0.00 | -1.62 / -22.12 | 0 0 0 0 3 | 500 | -27 |
| QUSDT | a: gate10 | 70 | -3.4 | 14.5 | -17.9 | 12.1 | -0.9 | +6.8 | -19.0 | 6 | 56 | 1.48 / 0.00 | -3.24 / -22.12 | 4 0 1 0 7 | 3000 | -103 |
| TRUTHUSDT | h6c | 21 | +2.4 | 3.7 | -1.4 | 0.4 | 3.1 | +2.7 | -1.3 | 3 | 57 | 1.21 / 0.00 | -2.27 / -6.43 | 2 0 0 0 0 | 2500 | +59 |
| TRUTHUSDT | nr+Gd | 21 | +2.4 | 3.7 | -1.4 | 0.4 | 3.1 | +2.7 | -1.3 | 3 | 57 | 1.21 / 0.00 | -2.27 / -6.43 | 2 0 0 0 0 | 2500 | +59 |
| TRUTHUSDT | c: cap1 | 8 | +0.8 | 4.8 | -4.0 | 2.2 | 1.4 | +1.9 | -1.3 | 2 | 50 | 1.18 / 0.00 | -2.85 / -6.43 | 0 0 0 0 0 | 500 | +4 |
| TRUTHUSDT | a: gate10 | 21 | +2.4 | 3.7 | -1.4 | 0.4 | 3.1 | +2.7 | -1.3 | 3 | 57 | 1.21 / 0.00 | -2.27 / -6.43 | 2 0 0 0 0 | 2500 | +59 |
| UAIUSDT | h6c | 38 | -29.4 | 4.1 | -33.5 | 31.4 | -3.5 | +6.6 | -33.5 | 10 | 53 | 1.66 / 0.03 | -3.32 / -37.42 | 2 0 1 2 12 | 5000 | -1469 |
| UAIUSDT | nr+Gd | 34 | -29.8 | 3.7 | -33.5 | 31.5 | -3.5 | +6.6 | -33.5 | 10 | 47 | 1.55 / 0.03 | -4.91 / -37.42 | 2 0 1 0 12 | 5000 | -1491 |
| UAIUSDT | c: cap1 | 12 | -31.4 | 13.1 | -44.5 | 35.1 | -3.9 | +4.8 | -33.5 | 2 | 58 | 1.49 / 0.03 | -1.63 / -37.42 | 0 0 0 0 2 | 500 | -157 |
| UAIUSDT | a: gate10 | 18 | +0.3 | 7.6 | -7.3 | 6.8 | 0.2 | +6.2 | -27.3 | 3 | 78 | 1.93 / 0.03 | -0.88 / -31.55 | 0 0 0 0 1 | 2000 | +6 |

2 ms (6 key coins, three variants; the rest in `lat2-key-coins-month.md`):
| coin | variant | trades | net % | gross profit % | gross loss % | max drawdown % | Sharpe | best trade % | worst trade % | max losses in a row | win rate % | MFE % median / worst | MAE % median / worst | episodes a b c d e | capital $ | net $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| AGTUSDT | nr+Gd | 41 | +6.5 | 10.0 | -3.5 | 2.3 | 5.1 | +5.9 | -5.6 | 3 | 80 | 1.97 / 0.00 | -4.03 / -10.67 | 2 0 0 0 2 | 3000 | +195 |
| AGTUSDT | c: cap1 | 16 | +2.9 | 22.0 | -19.1 | 15.3 | 1.4 | +5.9 | -7.1 | 2 | 69 | 1.93 / 0.00 | -3.68 / -13.27 | 0 0 0 0 2 | 500 | +15 |
| AGTUSDT | a: gate10 | 24 | +11.9 | 11.9 | 0.0 | 0.0 | 6.3 | +5.9 | 0.1 | 0 | 100 | 2.13 / 0.65 | -1.64 / -9.72 | 0 0 0 0 0 | 2000 | +238 |
| AINUSDT | nr+Gd | 114 | +14.8 | 21.7 | -6.9 | 1.6 | 6.1 | +12.1 | -7.5 | 6 | 69 | 1.98 / 0.00 | -2.16 / -14.13 | 5 0 0 0 3 | 4000 | +591 |
| AINUSDT | c: cap1 | 61 | +53.5 | 86.3 | -32.8 | 9.3 | 5.9 | +9.3 | -7.5 | 4 | 66 | 1.40 / 0.00 | -1.62 / -14.13 | 0 0 0 0 2 | 500 | +267 |
| AINUSDT | a: gate10 | 103 | +13.2 | 20.4 | -7.3 | 2.3 | 5.9 | +12.1 | -7.5 | 6 | 72 | 1.91 / 0.00 | -1.91 / -12.80 | 5 0 0 0 4 | 4000 | +527 |
| BULLAUSDT | nr+Gd | 33 | +6.0 | 9.5 | -3.5 | 1.6 | 4.2 | +10.6 | -4.4 | 3 | 70 | 1.39 / 0.00 | -1.09 / -9.79 | 1 0 0 0 0 | 2500 | +150 |
| BULLAUSDT | c: cap1 | 18 | +0.5 | 13.9 | -13.4 | 7.2 | 0.4 | +5.1 | -4.4 | 2 | 61 | 0.93 / 0.00 | -1.13 / -9.79 | 0 0 0 0 0 | 500 | +2 |
| BULLAUSDT | a: gate10 | 28 | +5.5 | 9.0 | -3.5 | 1.6 | 3.8 | +10.6 | -4.4 | 3 | 64 | 1.58 / 0.00 | -1.19 / -9.79 | 1 0 0 0 0 | 2500 | +137 |
| ICNTUSDT | nr+Gd | 14 | -2.0 | 1.8 | -3.8 | 3.5 | -2.1 | +7.2 | -6.1 | 6 | 43 | 0.87 / 0.00 | -1.78 / -6.98 | 1 0 0 0 1 | 3000 | -59 |
| ICNTUSDT | c: cap1 | 7 | +1.2 | 9.1 | -7.9 | 6.1 | 0.5 | +7.2 | -6.1 | 2 | 57 | 0.65 / 0.00 | -0.68 / -6.98 | 0 0 0 0 1 | 500 | +6 |
| ICNTUSDT | a: gate10 | 13 | -2.1 | 2.2 | -4.2 | 3.9 | -2.0 | +7.2 | -6.1 | 5 | 46 | 0.95 / 0.00 | -1.62 / -6.98 | 1 0 0 0 1 | 2500 | -52 |
| IRYSUSDT | nr+Gd | 17 | -0.3 | 7.8 | -8.1 | 4.5 | -0.4 | +13.2 | -8.3 | 3 | 53 | 3.22 / 0.71 | -3.80 / -37.33 | 1 0 0 0 3 | 2000 | -7 |
| IRYSUSDT | c: cap1 | 10 | -9.5 | 18.8 | -28.3 | 18.9 | -3.9 | +13.2 | -8.3 | 3 | 40 | 2.97 / 0.71 | -6.87 / -37.33 | 0 0 0 0 4 | 500 | -48 |
| IRYSUSDT | a: gate10 | 17 | +1.3 | 9.2 | -7.9 | 4.5 | 2.7 | +13.2 | -8.3 | 3 | 59 | 3.22 / 0.71 | -2.87 / -37.33 | 1 0 0 0 3 | 2000 | +26 |
| UAIUSDT | nr+Gd | 34 | -29.8 | 3.7 | -33.5 | 31.5 | -3.5 | +6.6 | -33.5 | 10 | 47 | 1.81 / 0.03 | -4.91 / -37.42 | 2 0 1 0 12 | 5000 | -1490 |
| UAIUSDT | c: cap1 | 12 | -31.3 | 13.2 | -44.5 | 35.0 | -3.9 | +4.8 | -33.5 | 2 | 58 | 1.55 / 0.03 | -1.62 / -37.42 | 0 0 0 0 2 | 500 | -156 |
| UAIUSDT | a: gate10 | 18 | +0.3 | 7.6 | -7.3 | 6.8 | 0.2 | +6.2 | -27.3 | 3 | 78 | 1.99 / 0.03 | -0.86 / -31.55 | 0 0 0 0 1 | 2000 | +6 |

## 4. The two owner cases under every variant (`owner-cases.md`; every fill: `episode-A-irys.md`, `episode-B-uai.md`; $ of one 500 $ position)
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

| headline variant | nonsense episodes a-e | made by the guard | altered | fills | AIN net % / $ | BULLA net % / $ | AGT net % / $ | IRYS net % / $ (shown, not in the rule) | passes the rule |
|---|---|---|---|---|---|---|---|---|---|
| c: cap1 | 17 | 3 | 0 | 280 | +54.2 % / +271 $ (+0 $ vs cap 1) | -0.9 % / -4 $ (+0 $ vs cap 1) | -1.4 % / -7 $ (+0 $ vs cap 1) | -9.5 % / -48 $ (+0 $ vs cap 1) | yes <- chosen |
| a: gate10 | 47 | 2 | 2 | 453 | +13.5 % / +539 $ (+268 $ vs cap 1) | +5.2 % / +130 $ (+134 $ vs cap 1) | +10.8 % / +217 $ (+224 $ vs cap 1) | +1.3 % / +26 $ (+73 $ vs cap 1) | yes |
| b: gate10+cap1 | 15 | 3 | 0 | 271 | +54.4 % / +272 $ (+1 $ vs cap 1) | -1.8 % / -9 $ (-5 $ vs cap 1) | +13.7 % / +69 $ (+76 $ vs cap 1) | -9.5 % / -48 $ (+0 $ vs cap 1) | no |
| d: gate10+BE120 | 37 | 18 | 12 | 446 | -0.2 % / -6 $ (-277 $ vs cap 1) | +4.9 % / +123 $ (+128 $ vs cap 1) | +7.4 % / +148 $ (+155 $ vs cap 1) | -54.2 % / -1083 $ (-1036 $ vs cap 1) | no |
| d2: gate10+tout120 | 53 | 13 | 33 | 453 | +20.5 % / +514 $ (+243 $ vs cap 1) | +3.0 % / +76 $ (+80 $ vs cap 1) | +6.9 % / +139 $ (+146 $ vs cap 1) | +2.3 % / +47 $ (+94 $ vs cap 1) | yes |
| e: gate10+stop15V | 57 | 12 | 11 | 448 | +12.4 % / +497 $ (+226 $ vs cap 1) | +5.2 % / +130 $ (+134 $ vs cap 1) | +7.5 % / +151 $ (+158 $ vs cap 1) | +1.3 % / +26 $ (+73 $ vs cap 1) | yes |
| f: gate10+leg1V | 45 | 3 | 2 | 424 | +19.1 % / +477 $ (+206 $ vs cap 1) | +4.3 % / +108 $ (+113 $ vs cap 1) | +10.8 % / +217 $ (+224 $ vs cap 1) | -0.5 % / -10 $ (+38 $ vs cap 1) | yes |
| g: gate10+stop15V+tout120 | 58 | 18 | 33 | 448 | +21.1 % / +527 $ (+256 $ vs cap 1) | +3.0 % / +76 $ (+80 $ vs cap 1) | +3.6 % / +73 $ (+80 $ vs cap 1) | +2.3 % / +47 $ (+94 $ vs cap 1) | yes |

## 6. Caveats
- One month, ONE UAI event carries most of the gate's gain (UAI −1 491 → +6 $); seen data, nothing registered, no critic record on N2 or on this rerun; the headline values were fixed in the code before the run, the gate value 10 V comes from the turbo-critic record (fitted to the same month: n / a on another window; 14.11–13.12 stays closed).
- Cap 1 wins by the count and costs the good coins: against `nr+Gd` AIN +604 → +271 $, BULLA +143 → −4, AGT +174 → −7, UAI −1 491 → −157; in % of own capital its drawdown is higher on 13 of 26 coins and lower on none, because one position is the whole capital of the coin (500 $) and one bad trade (−33.5 % on UAI, −19.0 % on Q, −13.4 % on PTB) is then 13 – 34 % of it. The gate keeps the good coins but leaves the class a / e stacks of Q, PTB, ARIA, AIN. The count rule favours the cap, the % reading and the owner's thesis favour the gate — his call.
- The carry covers the cap, the one price and the clock's stale arm; the leg reading and the stack stop (variants e, f, g) still see only the window's own stack, so a stack that crosses a window edge is two stacks there.
- BE120 is bad in a collapse (IRYS −1 083 $: no stop, no timeout, the target waits for the return); the clock arm 2 (taker at T) costs altered exits on 33 fills; stack stop 10 V makes IRYS 23:10 −165 $ and 8 class b fills.
- Refusal counts (`refusals-month.csv`) are refusal events per decision second, not distinct fills; with the carry a refused rung is re-tried every decision second while the carried position stays open, so the cap counts grew.
- Not checked: the gate on K8 take 1 V + stop and on the no-floor layer; the gate's unit V on the one-year history; the 3 ms run; the Sharpe on a month of 31 days is a description of one month, not an estimate.
