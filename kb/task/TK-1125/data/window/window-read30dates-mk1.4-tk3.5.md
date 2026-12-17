# TK-1125 window: buy limits resting >= 4 % under the 30-s centre, one position per rung, at most 25 positions open at once (measured; read 30 dates 2026-11-14 … 2026-12-13; fees maker 1.4 / taker 3.5 bps a side)

Protocol: Chronicle section «The window 14.11 – 13.12.2026» (`kb/task/TK-1125/prereg-window-2026-12-17.md`), read rule section 11. Run directories /data/tk1125/out-win: done 15531 of 15558 coin-days, wall 2291 s (sum over the directories), coin-days of the read 15531 on 30 dates (521 coins), one-position fills 967789, stacked-line fills 975513, coin-days at the per-call event cap 0. Code (md5 of the LF form): pass5.py 70c1e34ae39e99fe106e467e4b3cdc82, wick_armed.py acc07cd3c9121ae42c936c12ed15b819, wick_sample.py 7b27bdfdf0859e81deb069f871439872, pass4.py 3b228167395fc1e1b4decc0e2166349e, unpicked.py 4483dc2f4f3871d359531b0c056e66a6, critic_pass5.py 55d296825cc4acd67e2c8425b522e8ca, window.py 0a9c8d8857b5505599033c13f529ad50. Money: % of the notional of one limit, L 4 ms; line A: size = min(X, capA), the exit completes; line B: size = min(X, capA, capX) for wins, losses in full (модель: no queue, no impact, capacity = printed notional, Binance tape). Intervals: 90 % percentile bootstrap, 4 000 resamples, ratio of sums, the unit named: coin-day = every coin-day of the read (fills or not), date = every calendar date of the read. The cap: the fills of the row in time order, a fill at t is taken when fewer than K taken positions satisfy fill + 2 L <= t < exit print + 2 L (`critic_pass5.cap_admit`); every row beside is capped on its own fills.

## 0. Reconciliation before any number

- Identity check: the one-position events (`rearm = 2`) equal the stacked events (`rearm = 0`, all 36 event columns) on 48 of 48 seeded coin-days (seed 1131) with fills and no stacked fill; on all 12466 such coin-days of the read: 12466; not equal: [].
- Stacked fills (the same rung's earlier position still open at L 4 ms) among the 967789 one-position fills: 0 (the property of the machine: 0). Stacked-line fills that were refills of a busy rung: 8510 of 975513.
- Fills of the one-position line that the stacked list did not hold: 743 of 967789; planned coin-days not in the events (skipped by `prep_day` — no tape or too short — or cut by the deadline): 27 (the run logs list them).

## 1. The deciding row: D1 under at most 25 positions open at once, line B at a 500 $ limit

**Net $ a fill on line B at 500 $: -0.26 $ [-2.65, +1.98] over coin-days, [-2.96, +2.67] over dates (704 fills). Outcome 3 by the rule of section 11: «a month at or below zero (2 of 12 seen months, 42 of 279 seen 30-day windows)».**

- Same-depth twin beside: real − twin +0.352 % a fill over 704 fills with a twin (twin alone -0.200 %). Real above the twin: no label beside.
- Fills 704; coin-days with a fill 349 of 15531; dates with a fill 30 of 30. Net % of one limit a fill +0.152 % [-0.480, +0.704] over coin-days, [-0.479, +0.801] over dates.
- Wins 262 × +5.41 %; small losses (time-out or day end, loss < the distance) 345 × -0.14 %; big losses (net <= −distance) 97 × -13.03 %; worst fill -84.3 %.
- Sum +107.1 % of one limit; line B at 500 $ sum -182 $ = -1.5% of 12,500 $ (модель: capacity = printed notional, no queue).

| size | A per fill [coin-days] | A sum | B per fill [coin-days] | B sum |
|---|---|---|---|---|
| 100 $ | +0.18 $ [-0.39, +0.69] | +126 $ | +0.10 $ [-0.46, +0.61] | +69 $ |
| 500 $ | +0.98 $ [-1.47, +3.28] | +687 $ | -0.26 $ [-2.65, +1.98] | -182 $ |
| 1000 $ | +1.66 $ [-3.11, +6.11] | +1,167 $ | -2.00 $ [-6.60, +2.28] | -1,407 $ |

- Concentration (share of the sum in %): best coin-day 31%, best date 69% (line B sum not above zero), best 5 coin-days 133%, top-10 fills 94%; without the best 5 coin-days -0.052 % a fill.
- D1 under the cap: 704 fills, sum +107.1 % of one limit, 349 coin-days, 30 dates, 161 coins
  - best 5 coin-days: AGTUSDT 2026-12-02 (7 fills, +32.9 %, share 31%, twin -12.2 %, in-state h 7.3); FIGHTUSDT 2026-11-29 (5 fills, +30.4 %, share 28%, twin -1.1 %, in-state h 10.9); ATUSDT 2026-12-11 (6 fills, +28.2 %, share 26%, twin +10.5 %, in-state h 9.1); EVAAUSDT 2026-11-30 (9 fills, +26.2 %, share 24%, twin +12.3 %, in-state h 19.2); AKEUSDT 2026-11-26 (6 fills, +24.2 %, share 23%, twin -11.5 %, in-state h 8.7)
  - worst 5 coin-days: UAIUSDT 2026-12-05 (5 fills, -33.1 %, share -31%, twin -8.4 %, in-state h 13.7); LYNUSDT 2026-12-04 (2 fills, -44.4 %, share -41%, twin -2.8 %, in-state h 2.0); PORTALUSDT 2026-11-28 (5 fills, -49.2 %, share -46%, twin -7.1 %, in-state h 5.6); BULLAUSDT 2026-11-16 (2 fills, -73.3 %, share -68%, twin +4.1 %, in-state h 11.3); BULLAUSDT 2026-12-05 (3 fills, -170.3 %, share -159%, twin -9.4 %, in-state h 10.4)
  - best 5 dates (280% of the sum): 2026-11-30 +73.8, 2026-12-03 +66.4, 2026-12-02 +60.6, 2026-11-29 +51.2, 2026-12-11 +47.3; best 5 coins (193%): EVAAUSDT +74.6, FIGHTUSDT +46.6, OUSDT +29.5, RIVERUSDT +28.7, NAORISUSDT +27.0
  - best 5 dates with their same-depth twins: 2026-11-30 +73.8 % (34 fills, B +369 $, twin -0.8 %); 2026-12-03 +66.4 % (31 fills, B +234 $, twin +2.2 %); 2026-12-02 +60.6 % (21 fills, B +221 $, twin +1.4 %); 2026-11-29 +51.2 % (22 fills, B +244 $, twin +1.7 %); 2026-12-11 +47.3 % (39 fills, B +88 $, twin +26.2 %)
  - worst 5 dates with their twins: 2026-11-28 -31.8 % (28 fills, B -156 $, twin +27.2 %); 2026-12-06 -33.5 % (25 fills, B -196 $, twin -27.8 %); 2026-12-04 -60.3 % (95 fills, B -595 $, twin -23.3 %); 2026-11-16 -105.5 % (17 fills, B -547 $, twin +7.5 %); 2026-12-05 -162.2 % (40 fills, B -469 $, twin -24.0 %)
- Worst fill: BULLAUSDT 2026-12-05 -84.3 % of the limit (B -53.1 $).

| week | dates | fills | net sum, % | net / fill | B at 500 $ sum | B / fill |
|---|---|---|---|---|---|---|
| 2026-W46 | 2 | 47 | +26.3 | +0.559 % | +103 $ | +2.18 $ |
| 2026-W47 | 7 | 110 | -105.3 | -0.957 % | -606 $ | -5.51 $ |
| 2026-W48 | 7 | 122 | +110.1 | +0.902 % | +416 $ | +3.41 $ |
| 2026-W49 | 7 | 285 | -30.0 | -0.105 % | -320 $ | -1.12 $ |
| 2026-W50 | 7 | 140 | +106.0 | +0.757 % | +225 $ | +1.61 $ |

- Line B at 500 $ by date: sum -182 $, dates above / below zero 17 / 13 (of 30), largest draw-down -1,260 $ (ends 2026-12-06), longest run below the earlier high 15 dates, worst date 2026-12-04 -595 $, best date 2026-11-30 +369 $.

| date | fills | net sum, % | B at 500 $ sum | coins |
|---|---|---|---|---|
| 2026-11-14 | 29 | +40.9 | +190 $ | 12 |
| 2026-11-15 | 18 | -14.6 | -87 $ | 11 |
| 2026-11-16 | 17 | -105.5 | -547 $ | 11 |
| 2026-11-17 | 18 | -1.4 | +27 $ | 7 |
| 2026-11-18 | 17 | +16.2 | +69 $ | 7 |
| 2026-11-19 | 12 | +10.3 | +49 $ | 8 |
| 2026-11-20 | 14 | -22.3 | -116 $ | 7 |
| 2026-11-21 | 11 | -16.4 | -75 $ | 5 |
| 2026-11-22 | 21 | +13.8 | -14 $ | 9 |
| 2026-11-23 | 9 | +0.2 | -30 $ | 6 |
| 2026-11-24 | 4 | +6.2 | +30 $ | 2 |
| 2026-11-25 | 9 | -1.4 | -14 $ | 9 |
| 2026-11-26 | 21 | +40.1 | +198 $ | 5 |
| 2026-11-27 | 29 | +45.6 | +145 $ | 17 |
| 2026-11-28 | 28 | -31.8 | -156 $ | 15 |
| 2026-11-29 | 22 | +51.2 | +244 $ | 9 |
| 2026-11-30 | 34 | +73.8 | +369 $ | 13 |
| 2026-12-01 | 39 | +25.1 | +116 $ | 10 |
| 2026-12-02 | 21 | +60.6 | +221 $ | 11 |
| 2026-12-03 | 31 | +66.4 | +234 $ | 18 |
| 2026-12-04 | 95 | -60.3 | -595 $ | 54 |
| 2026-12-05 | 40 | -162.2 | -469 $ | 14 |
| 2026-12-06 | 25 | -33.5 | -196 $ | 10 |
| 2026-12-07 | 19 | +24.2 | +102 $ | 14 |
| 2026-12-08 | 24 | +41.0 | +167 $ | 16 |
| 2026-12-09 | 20 | +18.9 | +50 $ | 10 |
| 2026-12-10 | 11 | +21.4 | +61 $ | 6 |
| 2026-12-11 | 39 | +47.3 | +88 $ | 15 |
| 2026-12-12 | 17 | -28.5 | -157 $ | 11 |
| 2026-12-13 | 10 | -18.3 | -84 $ | 7 |

| coins filled in the same 10 minutes (capped row) | buckets | fills | net / fill | B at 500 $ sum |
|---|---|---|---|---|
| 1 | 525 | 553 | +0.231 % | +199 $ |
| 2 – 4 | 40 | 87 | +0.651 % | +128 $ |
| 5 – 9 | 1 | 8 | +3.836 % | +112 $ |
| >= 10 | 2 | 56 | -1.926 % | -621 $ |

- Largest number of positions open at once without the cap: 116 = 58,000 $ at 500 $ (2026-12-04 22:48:50); with the cap: 25.

## 2. Rows beside (described; the cap is applied to the row's own fills)

| row | cap | fills | coin-days / dates with a fill | net / fill [coin-days] | [dates] | B at 500 $ / fill [coin-days] | [dates] | B at 500 $ sum | peak open at once | real − same-depth twin |
|---|---|---|---|---|---|---|---|---|---|---|
| D1 (the deciding row) | 25 | 704 | 349 / 30 | +0.152 % [-0.480, +0.704] | [-0.479, +0.801] | -0.26 $ [-2.65, +1.98] | [-2.96, +2.67] | -182 $ | 25 | +0.352 % |
| D1, no cap | none | 889 | 460 / 30 | +0.677 % [+0.174, +1.130] | [-0.215, +1.190] | +1.13 $ [-0.87, +2.97] | [-1.44, +3.01] | +1,003 $ | 116 | +0.667 % |
| D1, 10 positions | 10 | 669 | 324 / 30 | +0.149 % [-0.495, +0.722] | [-0.524, +0.809] | -0.08 $ [-2.59, +2.22] | [-2.92, +2.74] | -54 $ | 10 | +0.395 % |
| D1 first fill per rung per coin-day | 25 | 484 | 353 / 30 | +0.002 % [-0.820, +0.704] | [-0.815, +0.829] | -0.74 $ [-3.79, +1.94] | [-3.98, +2.82] | -358 $ | 25 | +0.144 % |
| D1 first fill of the coin-day | 25 | 358 | 358 / 30 | +0.012 % [-0.653, +0.616] | [-0.698, +0.735] | -0.46 $ [-2.79, +1.83] | [-3.71, +3.10] | -163 $ | 25 | +0.159 % |
| D1, range 60 s before < 10 % | 25 | 175 | 154 / 30 | +0.059 % [-0.707, +0.804] | [-1.478, +1.493] | +0.01 $ [-3.64, +3.46] | [-6.96, +6.72] | +2 $ | 25 | +0.136 % |
| D1, range 60 s before >= 10 % | 25 | 547 | 249 / 30 | +0.248 % [-0.535, +0.911] | [-0.734, +1.012] | -0.25 $ [-3.14, +2.35] | [-3.85, +2.70] | -138 $ | 25 | +0.426 % |
| D1 at L 2 ms (net only) | 25 | 704 | 350 / 30 | +0.159 % [-0.473, +0.716] | [-0.477, +0.801] | n/a | n/a | n/a | 25 | +0.363 % |
| D1 at L 230 ms (net only) | 25 | 705 | 351 / 30 | +0.156 % [-0.479, +0.708] | [-0.477, +0.789] | n/a | n/a | n/a | 26 | +0.356 % |
| D1 at fees 2 / 5.5 (net only) | 25 | 704 | 349 / 30 | +0.131 % [-0.501, +0.683] | [-0.500, +0.780] | n/a | n/a | n/a | 25 | +0.331 % |
| sell over, level >= 4 % (the mirror) | 25 | 559 | 246 / 30 | +0.492 % [-0.217, +1.204] | [-0.847, +1.762] | -0.17 $ [-3.29, +2.98] | [-5.10, +4.15] | -96 $ | 16 | n/a |

- The uncapped row against the capped one: line B at 500 $ sum +1,003 $ against -182 $ (gap +1,185 $); the uncapped fills outside the moments with >= 10 coins filled in the same 10 minutes sum +544 $ (237 of 889 fills are in such moments, 2 moments, their sum +459 $). No: the uncapped row is not above the capped one only through such moments (or is not above it).

- The continuation with a taker entry on the 704 capped D1 fills (taker entry WITH the move at the first print later than the fill + 4 ms, taker exit at the first print through the centre or after 600 s, taker fee 3.5 bps both ways): entered 704, no trade 0, net -0.079 % an entered fill, sum -55.7 % of one limit, = -279 $ at 500 $ with no capacity cut (модель).

## 3. «Virtual» (described, no real order): the refill of a busy rung on the stacked machine (`rearm = 0`), reactions known before its print

Stacked line, D fills (buy under, level >= 4 %): 931, net +0.798 % a fill; of them refills of a busy rung 44 at +3.367 % a fill (sum +148.1 % of one limit); free-rung fills 887 at +0.671 %; the one-position line on the same read: 889 D1 fills at +0.677 %.

| reaction | skipped refills | net / fill | sum, % of one limit | B at 500 $ per fill | dates |
|---|---|---|---|---|---|
| all skipped refills | 44 | +3.367 % | +148.1 | +8.17 $ | 7 |
| decay (last 500 ms <= 25 % of its peak since the earlier fill) | 2 | +3.014 % | +6.0 | +12.97 $ | 2 |
| no decay | 42 | +3.384 % | +142.1 | +7.94 $ | 6 |
| flip (>= 5 prints and with-us share >= 60 % in the last 1 s) | 2 | +4.984 % | +10.0 | +22.82 $ | 2 |
| no flip | 42 | +3.290 % | +138.2 | +7.47 $ | 6 |
| turn (retrace >= 25 % of the way to the centre) | 26 | +4.489 % | +116.7 | +15.20 $ | 4 |
| no turn | 18 | +1.746 % | +31.4 | -1.99 $ | 5 |
| repeating volume: last 500 ms / the earlier fill's 500 ms < 0.25 | 2 | +3.014 % | +6.0 | +12.97 $ | 2 |
| ... >= 1 | 42 | +3.384 % | +142.1 | +7.94 $ | 6 |
| ... 0.5 – 1 | 1 | +4.791 % | +4.8 | +19.76 $ | 1 |
| ... >= 1 | 43 | +3.334 % | +143.4 | +7.90 $ | 6 |

## 4. Bybit tape companion

- not on srv: `/data/bybit-tape` holds the earlier 20 coin-days only and no date of this read; nothing was downloaded in this task. No sentence about Bybit.
