# TK-1125 E1 — the composed base and the owner's exit list in one pass (executor, 18.12.2026)

**Result (label: direction; seen data, ONE month 14.10–13.11.2026 by UTC entry date, a description, nothing registered, no critic record; every number is one coin or a count of coins, never a pooled sum).** On one composed base (1 998 fills, 56 coins) **no exit rule of the owner's list beats the centre exit on more coins than it loses: 0 of 212 rules have «coins above − coins below» > 0** (net $, |Δ| ≤ 0.5 $ = equal; 213 cells = the centre exit + 38 single curve points + 171 pairs + 3 triples). The best by count is the stop at 4 × d (3 above / 46 equal / 7 below); `take1d` equals the centre exit on all 56 coins. **The three bad episodes are cut by exits, not only by refusals** — UAI 08.11 05:20 −1 459 $ → −349 (stop 1 d), −118 (trailing stop a 0 / b 0.25 d), **+7** (trailing take (i) 4 V); SIREN 16.10 −580 → −309 / −131 / −308; Q 27.10 −277 → −28 / −5 / −23 — **but every exit that does it loses on 25–40 of the other coins** (stop 1 d 8 above / 26 below; trailing stop 15 / 40; trailing take (i) 4 V 15 / 25). The centre exit's hidden stop is paid back on the other coins.
Owner words: «выходы нужно добавлять - стоп - тейк - трейл стоп - трейл тейк - безубыток - снижение объёма при уходе в минус по отдельности и вместе» · «стопа и таймаута нет - что стопа нет это прикол конечно» · «задержку я сказал титровать до 2 мс» · «одна заявка на цену … бессмысленно по 2 или 3 на одну цену» · «повторный вход - запрещен пока не придумана такая гипотеза обоснованная» · «почему фиксация на сутки монет? почему не на те же 3 часа?» · «причем тут 9 месяцев если я говорил вообще про один?» · «какой ёбаный абсурд что ты результаты даёшь в пнл и ни в каких метриках … и я уже говорил что все нужно в ПРОЦЕНТАХ!»; his answers: «повторный вход - не знаю» (both readings as columns), «я сказал и то и это, и трейл тейк и трейл стоп» (both trailing takes and the trailing stop, alone and together), the cascade of levels «не знаю надо потестить разное» (several definitions as flags).
Thesis (brief): on one composed base, some exit rules from the owner's list beat the centre exit on more coins than they lose, outside the noise band; and UAI 08.11 / SIREN 16.10 / Q 27.10 are cut by an exit, not by refusing entries. **Part 1: not supported (0 of 212; the noise band is not measured, which can only lower the counts). Part 2: yes for the three episodes, at the cost above.**
Source: the turbo-critic record `docs/research/reviews/tk1125-turbo-critic-2026-12-18-owner-spec.md` (§2, §3, §7; plan items 1, 3, 4, 5).

## The one caveat that changes the decision
The exits that save UAI / SIREN / Q do it by closing early, and the centre exit's loss on those three is the other side of its win on the rest: **every single rule that changes at least 10 coins has more coins below the centre exit than above it (above 3–19, below 7–41)** (the table in §3). A per-coin choice of the exit would be a walk-forward on ~50 fills a coin out of 213 cells: not run, and the best cell of 213 is partly luck by construction. **No phase run was made** (critic run 2: the grid shifted by 250 / 500 / 750 ms), so «above» is never «outside the noise band».

## 1. Run 1 — the composed base and the reconcile to the 2 717 fills
`wick_e1.py` (run), `wick_e1_kernel.py` (base + exits), srv, the decoded-tape cache, **1 835 armed windows** of the main selector that overlap the month (the 5 713 stored + the 5 976 the base rule stood aside from, as K1; none of a coin overlaps another: 0 of 1 764 pairs). Base (`gen_candidates`): the h6c ladder unchanged (leg-speed rungs j × V10, the coin's own floor, gate 1-s ≥ 1.5 σ, maker entries, 500 $, 1.4 / 3.5 bps, 4 ms); **every rung fills at most once per window (no re-entry of a freed rung)**; a fill whose target is not beyond the entry is refused (target guard); a fill at the price of a same-side position of the coin that is still open is refused (one order per price) — **counted over all of the coin's open positions across windows, from earlier positions only** (the ledger is carried from window to window; verifier finding on N2); no cap, no stand-aside; no rule taken from another layer's money. The centre exit is `exit_k8` with take = stop = 0 (the unit test).
- **Reconcile (`reconcile.txt`, `reconcile-by-coin.csv`, `reconcile-differing-fills.csv`):** the same run's `machines4` (h6c-all, as K1) gives **2 717 month fills on 56 coins = the K1 file fill by fill (key, exit time, net: 2 717 equal, 0 only here, 0 only there)**. The composed base has **1 998 = 2 717 − 719 re-entries of a freed rung (27 coins; IDOL 307 fills / +20 $, Q 87 / +54, ARIA 53 / +75, AIN 52 / +383, BTR 37 / +124, CYBER 36 / −18, THE 28 / +50, AGT 19 / +62 …)**; first fills refused by a guard: **0**; fills only in the base: **0**. Both guards fired 0 times on maker entries (counters per window: `W` of `run.npz`); the two fills closed as a taker at the arrival of the order (the owner's «если цель уже пройдена в момент входа - позиция закрывается - что за маразм написан?»; the target moved through the entry inside the 4 ms, not caught by the target guard) are ICNT 06.11 18:00:56 and IDOL 31.10 02:26:56 (GMT+4), both winners (+404 / +168 bps).
- Each fill carries (`fills-base.csv.gz`, `run.npz` `C`): wick age (h), approach share (R10 / R60 at the decision second), V10, depth in V and in floors; sweep and the cascade flags come from the tick store (`wick_e1_feats.py`, 429 s on 4 processes).
Base per coin, the named coins (all 56: `base-per-coin.csv`; **41 coins above zero, 14 below**; capital = the coin's max concurrent positions × 500 $ across windows; Sharpe = mean / std of the 31 daily returns, not annualised, the annualised column is in the csv):

| coin | trades | net % | gross profit % | gross loss % | max dd % | Sharpe (daily) | best trade % | worst trade % | max losses in a row | win % | MFE % med / worst | MAE % med / worst | capital $ | net $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| AIN | 168 | 15.79 | 27.40 | -11.61 | 4.18 | 0.32 | 12.08 | -7.46 | 6 | 67.26 | 1.53 / 0.00 | -2.16 / -14.26 | 4000 | 631.71 |
| AGT | 109 | 37.25 | 43.35 | -6.10 | 2.35 | 0.55 | 9.75 | -5.65 | 5 | 82.57 | 2.69 / 0.00 | -2.67 / -27.52 | 3000 | 1117.45 |
| BULLA | 115 | 17.29 | 25.17 | -7.89 | 3.94 | 0.37 | 10.56 | -12.83 | 4 | 76.52 | 1.56 / 0.00 | -1.57 / -15.11 | 3500 | 605.07 |
| IDOL | 359 | 0.92 | 23.01 | -22.09 | 5.58 | 0.03 | 4.26 | -9.34 | 9 | 69.08 | 0.63 / 0.00 | -0.64 / -13.35 | 4500 | 41.39 |
| Q | 233 | -7.41 | 40.87 | -48.28 | 22.64 | -0.10 | 7.98 | -27.77 | 9 | 68.24 | 1.40 / 0.00 | -1.66 / -32.45 | 4000 | -296.30 |
| UAI | 83 | -51.21 | 8.74 | -59.96 | 53.60 | -0.28 | 7.18 | -33.52 | 19 | 42.17 | 2.18 / 0.00 | -6.30 / -37.42 | 5000 | -2560.57 |
| SIREN | 57 | -9.26 | 3.70 | -12.95 | 12.21 | -0.14 | 3.02 | -13.47 | 10 | 54.39 | 1.11 / 0.00 | -2.36 / -15.10 | 5000 | -462.79 |
| PTB | 38 | -10.85 | 7.61 | -18.47 | 15.41 | -0.16 | 5.96 | -13.37 | 6 | 57.89 | 0.68 / 0.00 | -1.65 / -18.03 | 2500 | -271.37 |
| LYN | 42 | -16.94 | 3.69 | -20.62 | 16.94 | -0.29 | 3.15 | -9.30 | 12 | 33.33 | 0.60 / 0.00 | -2.79 / -16.51 | 2500 | -423.45 |
| AKE | 65 | 8.42 | 14.42 | -6.00 | 4.11 | 0.25 | 5.42 | -8.17 | 5 | 75.38 | 1.46 / 0.01 | -1.35 / -10.30 | 3000 | 252.51 |

## 3. Run 3 — the exit grid in one pass (`exit-grid-counts.md`, `exit-grid-per-coin.csv.gz`: rule × coin, the full metric set)
Every exit is a function of one fill's own path; every rule keeps the resting limit at the live centre and adds ways out (`wick_e1_kernel.py` docstring): stop at k × d (taker), take at f × d or k × V (maker; one resting order = the nearer of take and centre), trailing stop (after a × d in profit, taker b × d behind the best price), **trailing take (i) = the maker target follows the worst price since the entry + k × V (exit on the first bounce)**, **trailing take (ii) = a take that is armed at f × d and then follows the profit: a taker callback k × V behind the best price**, breakeven (after a × d, taker at the entry + fees), less size (half closed by a taker at k × d against, the rest keeps every other rule of the row). d = distance from the entry to the centre at the decision, V = V10 of the fill second. Pairs = every pair of the seven families on a coarse 3 × 3 grid (breakeven 3 × 2), triples = trailing stop + trailing take (i) + (ii) (3 cells). Singles — coins above / equal / below the centre exit by net $, and the three episodes (the base's own chains of fills within 60 s: UAI 9 fills from 08.11 05:20:35, SIREN the worst of 16.10 = 10 fills from 12:10:01, Q the worst of 27.10 = 2 fills from 10:28:07, GMT+4):

The centre exit (base): UAI -1459 $, SIREN -580 $, Q -277 $ (the base's own episodes, see below).

| rule | family | coins net $ above / equal / below the centre exit | dd lower / higher | worst trade better / worse | net % up ≥ 1 pp / down | UAI 08.11 05:20 $ | SIREN 16.10 $ | Q 27.10 $ |
|---|---|---|---|---|---|---|---|---|
| stop0.25d | S | 9 / 8 / 39 | 16 / 32 | 24 / 24 | 8 / 28 | -144 | -161 | -7 |
| stop0.5d | S | 12 / 10 / 34 | 12 / 32 | 19 / 27 | 8 / 24 | -204 | -251 | -22 |
| stop1d | S | 8 / 22 / 26 | 8 / 24 | 11 / 20 | 7 / 16 | -349 | -309 | -28 |
| stop2d | S | 9 / 33 / 14 | 7 / 13 | 9 / 10 | 3 / 7 | -606 | -532 | -57 |
| stop4d | S | 3 / 46 / 7 | 3 / 7 | 1 / 6 | 3 / 4 | -1238 | -580 | -119 |
| take0.25d | T | 15 / 2 / 39 | 25 / 4 | 18 / 9 | 9 / 19 | -1122 | -580 | -277 |
| take0.5d | T | 19 / 7 / 30 | 12 / 6 | 5 / 3 | 4 / 5 | -1459 | -580 | -277 |
| take0.75d | T | 7 / 26 / 23 | 2 / 4 | 0 / 1 | 2 / 1 | -1459 | -580 | -277 |
| take1d | T | 0 / 56 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | -1459 | -580 | -277 |
| take1V | T | 16 / 3 / 37 | 30 / 3 | 16 / 9 | 10 / 19 | 18 | -404 | -277 |
| take2V | T | 14 / 11 / 31 | 15 / 6 | 4 / 6 | 7 / 8 | -310 | -580 | -277 |
| take4V | T | 10 / 24 / 22 | 6 / 5 | 0 / 0 | 2 / 7 | -803 | -580 | -277 |
| tstop_a0_b0.25 | TS | 15 / 1 / 40 | 23 / 26 | 32 / 23 | 10 / 34 | -118 | -131 | -5 |
| tstop_a0_b0.5 | TS | 11 / 6 / 39 | 19 / 29 | 27 / 23 | 9 / 27 | -118 | -217 | -21 |
| tstop_a0_b1 | TS | 8 / 17 / 31 | 10 / 27 | 12 / 25 | 8 / 21 | -304 | -310 | -33 |
| tstop_a0.25_b0.25 | TS | 14 / 3 / 39 | 26 / 12 | 18 / 15 | 6 / 26 | -843 | -580 | -277 |
| tstop_a0.25_b0.5 | TS | 7 / 11 / 38 | 18 / 25 | 14 / 15 | 5 / 23 | -843 | -580 | -277 |
| tstop_a0.25_b1 | TS | 5 / 19 / 32 | 8 / 26 | 5 / 20 | 5 / 15 | -958 | -580 | -277 |
| tstop_a0.5_b0.25 | TS | 13 / 13 / 30 | 11 / 9 | 5 / 5 | 4 / 17 | -1459 | -580 | -277 |
| tstop_a0.5_b0.5 | TS | 8 / 15 / 33 | 9 / 9 | 3 / 7 | 5 / 16 | -1459 | -580 | -277 |
| tstop_a0.5_b1 | TS | 5 / 30 / 21 | 4 / 16 | 0 / 6 | 3 / 7 | -1459 | -580 | -277 |
| ttakeI1V | TTi | 14 / 2 / 40 | 26 / 20 | 29 / 23 | 10 / 32 | -35 | -77 | -3 |
| ttakeI2V | TTi | 15 / 5 / 36 | 17 / 21 | 22 / 21 | 7 / 24 | -18 | -62 | 1 |
| ttakeI4V | TTi | 15 / 16 / 25 | 15 / 14 | 12 / 13 | 10 / 15 | 7 | -308 | -23 |
| ttakeII_f0.5_k1V | TTii | 13 / 14 / 29 | 11 / 9 | 3 / 7 | 5 / 15 | -1459 | -580 | -277 |
| ttakeII_f0.5_k2V | TTii | 10 / 21 / 25 | 10 / 11 | 3 / 4 | 2 / 11 | -1459 | -580 | -277 |
| ttakeII_f0.5_k4V | TTii | 6 / 28 / 22 | 2 / 12 | 0 / 3 | 2 / 8 | -1459 | -580 | -277 |
| ttakeII_f0.75_k1V | TTii | 7 / 32 / 17 | 4 / 3 | 0 / 1 | 2 / 1 | -1459 | -580 | -277 |
| ttakeII_f0.75_k2V | TTii | 6 / 37 / 13 | 4 / 3 | 0 / 1 | 1 / 2 | -1459 | -580 | -277 |
| ttakeII_f0.75_k4V | TTii | 3 / 43 / 10 | 4 / 3 | 0 / 0 | 1 / 1 | -1459 | -580 | -277 |
| ttakeII_f1_k1V | TTii | 1 / 50 / 5 | 1 / 0 | 0 / 0 | 1 / 0 | -1459 | -580 | -277 |
| ttakeII_f1_k2V | TTii | 1 / 50 / 5 | 1 / 0 | 0 / 0 | 1 / 0 | -1459 | -580 | -277 |
| ttakeII_f1_k4V | TTii | 1 / 52 / 3 | 1 / 0 | 0 / 0 | 1 / 0 | -1459 | -580 | -277 |
| be0.25d | BE | 9 / 6 / 41 | 26 / 14 | 17 / 16 | 4 / 24 | -842 | -580 | -277 |
| be0.5d | BE | 7 / 18 / 31 | 8 / 11 | 3 / 6 | 4 / 15 | -1459 | -580 | -277 |
| cut0.5d | C | 11 / 11 / 34 | 15 / 26 | 23 / 22 | 8 / 18 | -832 | -416 | -149 |
| cut1d | C | 8 / 22 / 26 | 11 / 19 | 13 / 16 | 5 / 10 | -904 | -444 | -153 |
| cut2d | C | 9 / 33 / 14 | 10 / 10 | 8 / 9 | 3 / 3 | -1032 | -556 | -167 |

Pairs and the triples (best cell of each family pair by above − below; all cells in `exit-grid-counts.md`):

| family pair | cells | best cell (above − below) | coins above / equal / below | UAI / SIREN / Q $ |
|---|---|---|---|---|
| BE+C | 6 | be0.5d+cut2d | 8 / 16 / 32 | -1032 / -556 / -167 |
| S+BE | 6 | stop2d+be0.5d | 8 / 16 / 32 | -606 / -532 / -57 |
| S+C | 9 | stop2d+cut2d | 9 / 33 / 14 | -606 / -532 / -57 |
| S+T | 9 | stop2d+take1d | 9 / 33 / 14 | -606 / -532 / -57 |
| S+TS | 9 | stop2d+tstop_a0.25_b1 | 8 / 19 / 29 | -389 / -532 / -57 |
| S+TTi | 9 | stop2d+ttakeI4V | 15 / 15 / 26 | 7 / -307 / -23 |
| S+TTii | 9 | stop2d+ttakeII_f1_k2V | 8 / 32 / 16 | -606 / -532 / -57 |
| T+BE | 6 | take0.5d+be0.5d | 14 / 8 / 34 | -1459 / -580 / -277 |
| T+C | 9 | take1d+cut2d | 9 / 33 / 14 | -1032 / -556 / -167 |
| T+TS | 9 | take2V+tstop_a0.25_b0.25 | 16 / 2 / 38 | -332 / -580 / -277 |
| T+TTi | 9 | take1d+ttakeI4V | 15 / 16 / 25 | 7 / -308 / -23 |
| T+TTii | 9 | take1d+ttakeII_f1_k2V | 1 / 50 / 5 | -1459 / -580 / -277 |
| TS+BE | 6 | tstop_a0.25_b0.25+be0.25d | 14 / 3 / 39 | -843 / -580 / -277 |
| TS+C | 9 | tstop_a0.25_b1+cut1d | 8 / 18 / 30 | -654 / -444 / -153 |
| TS+TTi | 9 | tstop_a0.25_b0.25+ttakeI4V | 20 / 2 / 34 | -3 / -308 / -23 |
| TS+TTi+TTii | 3 | tstop_a0.25_b0.5+ttakeI4V+ttakeII_f0.5_k2V | 13 / 7 / 36 | -3 / -308 / -23 |
| TS+TTii | 9 | tstop_a0.25_b0.25+ttakeII_f0.5_k1V | 14 / 3 / 39 | -843 / -580 / -277 |
| TTi+BE | 6 | ttakeI4V+be0.5d | 15 / 9 / 32 | 7 / -308 / -23 |
| TTi+C | 9 | ttakeI4V+cut2d | 15 / 16 / 25 | 7 / -307 / -23 |
| TTi+TTii | 9 | ttakeI4V+ttakeII_f1_k2V | 15 / 15 / 26 | 7 / -308 / -23 |
| TTii+BE | 6 | ttakeII_f0.5_k1V+be0.5d | 13 / 14 / 29 | -1459 / -580 / -277 |
| TTii+C | 9 | ttakeII_f1_k2V+cut2d | 8 / 32 / 16 | -1032 / -556 / -167 |

Reading (my reasoning, not a verdict): the curves are monotone, not a plateau with an edge — the tighter the stop the more coins lose (stop 0.25 d 9 / 8 / 39 → 4 d 3 / 46 / 7); the take at f × d < 1 loses on 23–39 coins, `take1d` (the frozen centre of the decision) equals the centre exit on all 56; trailing take (ii) with f = 1 is nearly the centre exit (1 / 50 / 5). Breakeven at 0.5 d and the trailing stops with a 0.5 d activation leave UAI at −1 459. The exits that cut the three episodes are the early ones (stop ≤ 2 d, trailing stop a 0, trailing take (i)).

## 5. Run 4 — entry gates and the cap as flags (`gates-counts.md`, `gates-per-coin.csv.gz`: gate × exit × coin, the full metric set + refused fills and refused $)
Flags on the same pass, model = a refused fill is dropped and not re-armed; the cap counts the coin's open same-side positions across windows at the entry ms from earlier accepted positions (exit times of the exit named in the row); base exit shown here, the two best exits (stop 4 d, cut 2 d) are in the csv. **Base, centre exit:**

| gate (flag on the base, centre exit) | refused fills | coins touched | coins losing on the refused part (gate gained) | coins earning on it (gate cost) | kept net $ above / equal / below ungated | dd lower / higher | refused fills / refused $ on AGT, AIN, BULLA, Q, SIREN, UAI |
|---|---|---|---|---|---|---|---|
| wick age <= 3 h | 1628 | 47 | 9 | 36 | 9 / 11 / 36 | 19 / 9 | AGT 84 / +765; AIN 135 / +452; BULLA 99 / +568; Q 198 / -207; SIREN 40 / -522; UAI 77 / -2535 |
| wick age <= 6 h | 1276 | 44 | 10 | 33 | 10 / 13 / 33 | 22 / 8 | AGT 58 / +558; AIN 93 / +439; BULLA 77 / +470; Q 159 / -530; SIREN 33 / -560; UAI 68 / -2642 |
| wick age <= 12 h | 711 | 41 | 9 | 30 | 9 / 17 / 30 | 15 / 7 | AGT 37 / +325; AIN 53 / +158; BULLA 56 / +483; Q 69 / -969; SIREN 29 / -572; UAI 13 / +127 |
| approach share >= 0.33 | 641 | 40 | 10 | 29 | 10 / 17 / 29 | 17 / 9 | AGT 58 / +522; AIN 70 / +312; BULLA 36 / +196; Q 56 / -515; SIREN 32 / -510; UAI 48 / -2500 |
| approach share >= 0.5 | 1121 | 46 | 12 | 34 | 12 / 10 / 34 | 18 / 7 | AGT 83 / +778; AIN 98 / +383; BULLA 77 / +395; Q 114 / -389; SIREN 42 / -478; UAI 66 / -2394 |
| depth <= 5 V | 734 | 43 | 14 | 29 | 14 / 13 / 29 | 17 / 13 | AGT 64 / +580; AIN 73 / +221; BULLA 57 / +359; Q 90 / -303; SIREN 30 / -499; UAI 61 / -2544 |
| depth <= 10 V | 204 | 24 | 7 | 17 | 7 / 32 / 17 | 5 / 11 | AGT 25 / +51; AIN 25 / +84; BULLA 9 / -44; Q 16 / -24; SIREN 12 / -308; UAI 45 / -2279 |
| depth <= 20 V | 34 | 9 | 4 | 5 | 4 / 47 / 5 | 3 / 2 | AGT 4 / -22; AIN 4 / +20; Q 6 / -23; SIREN 2 / -88; UAI 12 / -1129 |
| pre sweep $ >= own earlier median | 829 | 30 | 7 | 22 | 7 / 27 / 22 | 16 / 5 | AGT 40 / +286; AIN 70 / +10; BULLA 59 / +283; Q 131 / -741; SIREN 15 / +37; UAI 24 / -1793 |
| no swing point of 1 h within 10 V beyond the entry | 656 | 42 | 11 | 30 | 11 / 15 / 30 | 14 / 2 | AGT 14 / +222; AIN 53 / +200; BULLA 45 / +175; Q 76 / -431; SIREN 23 / +85; UAI 3 / -10 |
| no swing point of 4 h within 10 V beyond the entry | 1248 | 49 | 14 | 34 | 14 / 8 / 34 | 22 / 4 | AGT 39 / +344; AIN 106 / +317; BULLA 77 / +343; Q 137 / -643; SIREN 40 / -490; UAI 33 / -1546 |
| no swing point of 24 h within 10 V beyond the entry | 1711 | 54 | 13 | 40 | 13 / 3 / 40 | 24 / 2 | AGT 90 / +899; AIN 135 / +448; BULLA 99 / +478; Q 190 / -662; SIREN 51 / -482; UAI 66 / -2484 |
| cap 1 | 1027 | 47 | 10 | 37 | 10 / 9 / 37 | 0 / 39 | AGT 63 / +721; AIN 92 / +440; BULLA 63 / +508; Q 136 / -184; SIREN 33 / -436; UAI 57 / -2241 |
| cap 2 | 540 | 41 | 10 | 31 | 10 / 15 / 31 | 0 / 35 | AGT 35 / +487; AIN 56 / +283; BULLA 34 / +347; Q 79 / -52; SIREN 19 / -398; UAI 41 / -1909 |
| depth <= 5 V + cap 1 | 1222 | 49 | 12 | 36 | 12 / 8 / 36 | 9 / 27 | AGT 82 / +822; AIN 112 / +463; BULLA 81 / +506; Q 150 / -410; SIREN 42 / -478; UAI 70 / -2607 |
| depth <= 5 V + cap 2 | 921 | 47 | 14 | 33 | 14 / 9 / 33 | 12 / 22 | AGT 72 / +731; AIN 90 / +316; BULLA 66 / +399; Q 115 / -357; SIREN 33 / -489; UAI 65 / -2568 |
| depth <= 10 V + cap 1 | 1056 | 47 | 9 | 38 | 9 / 9 / 38 | 1 / 38 | AGT 69 / +694; AIN 96 / +444; BULLA 64 / +485; Q 137 / -215; SIREN 34 / -430; UAI 63 / -2500 |
| depth <= 10 V + cap 2 | 607 | 44 | 10 | 34 | 10 / 12 / 34 | 2 / 33 | AGT 47 / +424; AIN 63 / +295; BULLA 39 / +325; Q 81 / -113; SIREN 21 / -386; UAI 54 / -2384 |
| depth <= 20 V + cap 1 | 1028 | 47 | 10 | 37 | 10 / 9 / 37 | 0 / 39 | AGT 64 / +710; AIN 92 / +440; BULLA 63 / +508; Q 136 / -184; SIREN 33 / -436; UAI 57 / -2241 |
| depth <= 20 V + cap 2 | 543 | 41 | 10 | 31 | 10 / 15 / 31 | 0 / 35 | AGT 37 / +467; AIN 56 / +283; BULLA 34 / +347; Q 79 / -52; SIREN 19 / -398; UAI 41 / -1909 |

Reading (a count on seen data, one month, 3 heavy coins — not a verdict): the arm of 3 h refuses 1 628 of 1 998 fills, loses money on 9 coins and earns on 36 of the 47 it touches (UAI −2 535 / SIREN −522 refused, AGT +765 / AIN +452 / BULLA +568 refused); depth ≤ 10 V touches 24 coins (UAI −2 279 and SIREN −308 refused; 7 coins gain, 17 lose); cap 1 refuses 1 027 fills, earning on 37 coins and losing on 10. The pre-sweep gate (the second before the decision second, $ below the coin's own earlier median) refuses UAI −1 793 and Q −741 against AIN +10, AGT +286, BULLA +283 (7 coins gain, 22 lose) — a direction, one heavy coin; the swing-point cascades do **not** separate (the 1 h cascade within 5 V refuses AIN +176 / AGT +222 / BULLA +132 against UAI −10, Q −319). **The N2 per-coin reference (cap 1 cuts BULLA / AGT to −4 / −7 $) is not reproduced: here cap 1 leaves BULLA +97 and AGT +396** (base +605 / +1 117 minus the refused +508 / +721) — N2's cap was window-local (verifier finding) on another base; do not compare the two. **The sweep «at fill» is known only when the fill happens, so it is a size / exit signal, not an entry gate** (labelled in the table); the «pre» sweep is the second before the decision second.

## 6. The re-entry, both readings side by side (`reentry-counts.md`, `reentry-per-coin.csv.gz`; base = no re-entry)
Reading (a) = the same rung re-armed at the next print after a centre exit (the price returned, a new spike); reading (b) = re-armed at the next decision second after a take / stop / trailing exit (into the same leg). Model: a re-entry is the next fill of the same rung, target guard on, the one-price ledger and the cap not applied to re-entries.

| rule | re-entry reading | re-entry fills | coins with one | net $ above no-re-entry | equal | below | dd lower | dd higher | worst better | worst worse |
|---|---|---|---|---|---|---|---|---|---|---|
| base | a: after a centre exit | 715 | 27 | 23 | 30 | 3 | 7 | 7 | 0 | 6 |
| base | b: after a take / stop / trail exit | 0 | 0 | 0 | 56 | 0 | 0 | 0 | 0 | 0 |
| stop0.5d | a: after a centre exit | 231 | 25 | 15 | 32 | 9 | 6 | 8 | 0 | 2 |
| stop0.5d | b: after a take / stop / trail exit | 631 | 33 | 21 | 24 | 11 | 10 | 16 | 0 | 8 |
| stop1d | a: after a centre exit | 382 | 26 | 17 | 31 | 8 | 6 | 9 | 0 | 2 |
| stop1d | b: after a take / stop / trail exit | 319 | 27 | 19 | 29 | 8 | 7 | 12 | 0 | 5 |
| stop2d | a: after a centre exit | 528 | 27 | 19 | 30 | 7 | 6 | 7 | 0 | 4 |
| stop2d | b: after a take / stop / trail exit | 136 | 23 | 15 | 34 | 7 | 9 | 6 | 0 | 1 |
| stop4d | a: after a centre exit | 657 | 27 | 22 | 30 | 4 | 7 | 6 | 0 | 4 |
| stop4d | b: after a take / stop / trail exit | 37 | 10 | 5 | 46 | 5 | 4 | 4 | 0 | 0 |
| take0.5d | a: after a centre exit | 279 | 22 | 15 | 34 | 7 | 5 | 8 | 0 | 3 |
| take0.5d | b: after a take / stop / trail exit | 345 | 25 | 18 | 32 | 6 | 7 | 7 | 0 | 2 |
| take1V | a: after a centre exit | 186 | 20 | 18 | 36 | 2 | 2 | 5 | 0 | 2 |
| take1V | b: after a take / stop / trail exit | 625 | 37 | 29 | 20 | 7 | 6 | 11 | 0 | 6 |
| take2V | a: after a centre exit | 474 | 25 | 21 | 32 | 3 | 5 | 8 | 0 | 5 |
| take2V | b: after a take / stop / trail exit | 241 | 23 | 17 | 34 | 5 | 7 | 9 | 0 | 2 |
| tstop_a0_b0.5 | a: after a centre exit | 92 | 17 | 9 | 39 | 8 | 3 | 5 | 0 | 1 |
| tstop_a0_b0.5 | b: after a take / stop / trail exit | 1053 | 34 | 19 | 23 | 14 | 10 | 17 | 0 | 12 |
| ttakeI1V | a: after a centre exit | 5 | 3 | 2 | 54 | 0 | 1 | 0 | 0 | 0 |
| ttakeI1V | b: after a take / stop / trail exit | 1746 | 39 | 22 | 20 | 14 | 9 | 21 | 0 | 15 |
| ttakeI4V | a: after a centre exit | 424 | 22 | 15 | 35 | 6 | 5 | 8 | 0 | 4 |
| ttakeI4V | b: after a take / stop / trail exit | 400 | 29 | 17 | 28 | 11 | 5 | 14 | 0 | 7 |
| be0.25d | a: after a centre exit | 162 | 21 | 9 | 38 | 9 | 4 | 9 | 0 | 4 |
| be0.25d | b: after a take / stop / trail exit | 643 | 35 | 23 | 24 | 9 | 6 | 12 | 0 | 6 |
| cut1d | a: after a centre exit | 715 | 27 | 19 | 30 | 7 | 7 | 8 | 0 | 6 |
| cut1d | b: after a take / stop / trail exit | 0 | 0 | 0 | 56 | 0 | 0 | 0 | 0 | 0 |
| cut2d | a: after a centre exit | 715 | 27 | 19 | 30 | 7 | 6 | 7 | 0 | 5 |
| cut2d | b: after a take / stop / trail exit | 0 | 0 | 0 | 56 | 0 | 0 | 0 | 0 | 0 |

Reading: for the centre exit the ban costs money on 23 of the 27 coins that have a re-entry (715 fills; above 23 / below 3); under the early exits reading (b) re-enters a lot (trailing take (i) 1 V: 1 746 re-entries on 39 coins) and is above on 22 / below on 14. **The owner has not answered; both stay columns.**

## 7. Run 5 — latency 4 / 3 / 2 ms (`latency-counts.md`, `latency-per-coin.csv.gz`)
The same pass at 3 and 2 ms (entries and exits: the second grid, the order delay of every limit and market order), the base and the two best exits by the count rule below:

| exit | latency vs 4 ms | coins net $ above / equal / below | dd lower / higher | worst better / worse | fills only at 4 ms / only at this latency |
|---|---|---|---|---|---|
| base | 3 ms vs 4 ms | 3 / 51 / 2 | 1 / 0 | 0 / 0 | 7 / 5 |
| base | 2 ms vs 4 ms | 4 / 48 / 4 | 1 / 1 | 0 / 0 | 9 / 6 |
| stop4d | 3 ms vs 4 ms | 7 / 44 / 5 | 2 / 1 | 3 / 3 | 7 / 5 |
| stop4d | 2 ms vs 4 ms | 8 / 41 / 7 | 6 / 2 | 3 / 3 | 9 / 6 |
| cut2d | 3 ms vs 4 ms | 8 / 43 / 5 | 5 / 1 | 6 / 3 | 7 / 5 |
| cut2d | 2 ms vs 4 ms | 14 / 37 / 5 | 9 / 2 | 9 / 3 | 9 / 6 |

Measured: the base differs on 5 coins at 3 ms and 8 at 2 ms (7 + 5 and 9 + 6 fills present at one latency only; maker entries on a 1-s grid), stops and the half cut show it more (cut 2 d at 2 ms: 14 coins above, 5 below). The critic's guess («near zero for maker entries, visible for stops and trailing exits») stands.
**The two best exits by coin count** — a rule written AFTER the first look at the counts table (not pre-registered): among the rules that change at least 10 coins, the largest above − below, ties: fewer coins below, then more coins with a lower drawdown → **stop 4 d (3 above / 46 / 7)** and **cut 2 d (9 / 33 / 14)**. Without the 10-coin floor the first would be the nearly-null `ttakeII_f1_k4V` (1 / 52 / 3).

## 8. Layer `wk-e1` (Trades tab)
Base entries + the best exit by coin count that has one exit order (**stop 4 d**: 75 of 1 998 fills stop out, 1 921 exit at the centre, 2 at the arrival): 1 998 fills, 56 coins, Σ 104.25 $ (the page check, not a result); the run dir `e1-exit-grid` (`fills.csv.gz`, `per-coin-last-2-months.csv` = the exporter's name, the file holds the month). Exported by `wick_trades_export.py --layers e1` (srv; reconcile `e1_usd` to the cent before any write). The stop is written as `how` 5 (hard stop taker) so the tab labels it a stop.

## What was not done
Critic run 2 (phase of the grid → the noise band), run 6 (leg window, floor), run 7 (step), the centre's memory (5 … 160 s) and the own-time exit as families, a walk-forward choice of the exit per coin, the book. «Time» is not in the grid. Re-entry readings are not applied to pairs. The «cascade of levels» is one family of definitions (1-min swing pivots, m = 5), the owner's picture may differ.

## Wall, speed, checks
Run 1 + 3 + 4-features (base, 213 rules, both re-entry readings of 39 rules, h6c-all reconcile): **194 s on 7 processes, 71 coins** (base for comparison: 490 s for 23 variants on 6 shards, N1) = one pass for 213 exits; lat 3 / lat 2: 324 / 336 s on 4 processes beside the features pass (429 s on 4); aggregation about 90 s. Tests `test_wick_e1.py` 33 passed (srv: the base walker equals `exit_k8` with take = stop = 0 on random paths, a stop and a take of the rule equal K8's, no rule exits later than the base, trailing take (i) follows the worst price, the half cut). Logs `run-*.log`, `pytest.log`.

## Files
`base-per-coin.csv`, `exit-grid-counts.{csv,md}`, `exit-grid-per-coin.csv.gz`, `reentry-counts.{csv,md}`, `reentry-per-coin.csv.gz`, `gates-counts.{csv,md}`, `gates-per-coin.csv.gz`, `latency-counts.{csv,md}`, `latency-per-coin.csv.gz`, `reconcile*.{txt,csv}`, `fills-base.csv.gz` (the base fills with features), `fills.csv.gz` + `per-coin-last-2-months.csv` (the layer run dir). Code: `tools/p42/tk1125/wick_e1.py`, `wick_e1_kernel.py`, `wick_e1_metrics.py` (the per-coin metric set, the one place a table row is made), `wick_e1_agg.py`, `wick_e1_feats.py`, `run_wick_e1.sh`, `test_wick_e1.py`.
