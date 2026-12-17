# TK-1125 — turbo-critic: h6c attacked and developed, coin by coin (18.12.2026)

**Verdict: FIX.** The fills of h6c are real inside the model (no look-ahead found, the result does not need the 4 ms, the printed size carries 500 $ on the money coins). The per-coin month figures are not the coin's month: they cover only the armed windows that the **base layer's** stand-aside rule kept (5 713 of 11 689). On all armed hours AGT is +1 179 $ (not +119), BULLA +747 (not +263), Q −257 (not +110) and −4 561 the month before, UAI −2 554 (not −1 454). Seen data, one month, no registered trial: every number below is a description.

Owner words: «Сделки все есть? Можно отдавать супер критику на разьеб и допил?» · «страта должна развиваться на каждой монете в топ волатильности индивидуально, исходя поначалу из общего подхода. никаких средних или общих значений» · «свобода выбора индикатора. калман или что угодно. натр или что угодно. лимитки виртуальные или реальные. реакция или без и как угодно» · concept: «монеты часто ускоряются с высоким натром … свечи с очень длинными шпилями … строить там калман и что то типа границ … лимитки следуют за ценой. задержка 4 мс. лимиток может быть сколько угодно много … реакцию на возврат … это должно быть именно подгонкой … важно адаптироваться к ним в моменте на монете свои рисунки».

**Scope vs owner words:** inside. Item 1 (attack) and item 2 (per-coin development) only; one addition that the question «is the money real» needs — h6c run on the armed windows the stored run does not hold. No page, no layer, no pooled sum; H8 (combinations) and H9 (stack cap) are not repeated.
**Speed first:** probe 433 s on 4 processes for 11 variants × 5 713 windows (base: H6 setting 13, 220 s on 5 shards for one variant); skipped windows 223 s on 5 processes; a 2-coin smoke first (103 s). Reconcile: the probe's base variant = `h6-fills.csv.gz`, 3 907 / 3 907 fills, max |Δnet| 0.0 bps.
**False positive:** AIN, the leader (+980 $): 78 % of its whole-sample +819 sits in one calendar month (10.2026, +636), the last quarter holds 92 % (+750: +980 after −230), the top-10 fills hold 32 % of the month (+316); the month before is −230 on 77 fills. BULLA: the best episode is 53 % of +201. Q: +110 = one day +510 and the next −424.
**False negative:** the pre-declared v3 headline row E60 (rung = a multiple of the excursion from the centre, pooled floor) is steadier: UAI −5 against −1 427 for the V10 row, PTB −134 against −339, ICNT +47 against −35, AGT +41 against −50, UAI worst fill −9 (E60 with the 10-s gate) against −168; it earns less on AIN +305 against +1 002, BULLA −6 against +170, Q −37 against +84. v2's fixed deep rungs keep IRYS at +586 against h6c +45.

## 0. What was read and run

- Fills: `kb/task/TK-1125/data/wick-only/h6-leg-depth/h6-fills.csv.gz` (setting 13, 3 907 fills, 88 coins; month 14.10–13.11.2026 = 697 fills, 26 coins), the h6 / h6c READMEs and tables, `v3-rungs-burst/fills.csv.gz` (12 rows), the READMEs of H1–H5, H1b, H2b, H7. The brief's month table reproduces from the fills (AIN +19.6 %, BULLA +8.0, Q +2.8, PTB −10.6, UAI −29.4; «worst trade −19» on Q is −95 $ = 19 % of one 500 $ position, 2.4 % of the coin's capital).
- Code: `wick_burst.py`, `wick_burst_kernel.py`, `wick_kernel.exit_trade3`, `coin_fit.grid_filter / known_mask`, `levers.gate_masks / rank_table / second_arrays`, `wick_only.stage_frozen`.
- srv `/data/tk1125/critic-h6c/` (scripts and outputs; nothing else touched): `probe.py` — setting 13 re-run over the stored windows under 10 more variants (delay 20 / 50 / 100 / 250 ms; every window maker; every window reaction; floor × 0.5 / 0.75 / 1.5 / 2) and 35 tape features of every base fill (`probe-fills / -feats / -windows.csv.gz`); `skipw.py` + `probe2.py` — the same kernel over the 5 976 armed windows the frozen run does not hold (`skip-fills.csv.gz`, maker and reaction); `cover.py` — armed hours inside / outside the run windows; `a1 … a10.py` — the tables.
- Periods: month = entries 14.10–13.11.2026; month before = 14.09–13.10; older = 12.2025–13.09.2026. $ per 500 $ position; % = of the coin's h6c capital (max concurrent positions × 500 $: AIN 5 000, BULLA 2 500, Q 4 000, PTB 2 500, UAI 5 000).

## 1. Attack: is the money real

**A1. The month figure covers a part of the coin's armed hours — the decisive flaw.** `wick_only.stage_frozen` keeps a window only when `levers_agg.decide` on the **base ladder's** history money says «trade» (variant ≥ 0). Armed windows of the main selector: 11 689; run 5 713; stood aside 5 841; not decided 135. In the month: 706 run, 1 125 skipped. The rule is walk-forward (no look-ahead), but it is ours, it was fitted on another ladder, and no h6 / h6c README names it. h6c on the skipped windows (maker mode, same kernel, same floor):

| coin | armed h | in run windows | $ run (maker) | $ all armed windows | the skipped part |
|---|---|---|---|---|---|
| AIN | 233 | 140 | +1 000 | +1 014 | +14 on 43 fills |
| BULLA | 104 | 54 | +263 | +747 | +485 on 84 fills; 26.10 +270, 27.10 +103, 29.10 +124 |
| Q | 204 | 44 | +110 | **−257** | 222 fills; 27.10 −653 |
| PTB | 49 | 49 | −299 | −299 | none |
| UAI | 224 | 135 | −1 454 | **−2 554** | 48 fills; 02.11 −457, 03.11 −110, 05.11 −619 |
| AGT | 322 | 157 | +119 | **+1 179** | +1 060 on 81 fills, 10 days of 10 in plus, worst fill −23 |

Month before, all armed windows: Q **−4 561** (26.09 −3 160 on 74 fills, 27.09 −1 295 on 97; the base rule ran no Q window), BULLA +425 (run +34), AGT +273 (run 0), AIN −164 (run −230). Counts, month: trading every armed window is above the base rule on 31 coins, below on 7, equal on 18; 43 coins end in plus and 12 in minus against 21 and 6. Month before 31 / 11 / 18; older 63 / 27 / 30.
Reading: Q's +2.8 % is the base rule's choice of 44 hours out of 204, not h6c's; the rule also hides AGT's and BULLA's larger part. UAI is not one event: four losing days of eleven (02.11, 03.11, 05.11, 08.11).

**A2. The sign of a coin does not hold from month to month (run windows).** AIN −230 (77 fills; three days −137, −89, −91; holds over 5 min −391 on 7 fills) → +980. UAI +312 → −1 469. PTB +17 (1 fill) → −265. Calendar months in plus over the sample: BULLA 9 of 9 (+752 on 138 fills, worst month +1), BR 4 of 4 (+1 241 on 122 fills, worst month +108), AIN 5 of 6, UAI 5 of 7 (−879 in all), Q 2 of 2 (99 fills in one), PTB 1 of 3 (−307), AGT 2 of 3 (+78), ARIA 3 of 4 (+438).

**A3. How many episodes carry the month** (episode = entries more than 30 min apart; leg = one side in one second, the unit of an independent bet):

| coin | fills / legs | episodes (in plus) | best / worst episode | without the best | days (in plus) | sells / buys |
|---|---|---|---|---|---|---|
| AIN | 165 / 93 | 38 (27) | +316 / −61 | +664 | 11 (10) | +823 / +157 |
| BULLA | 43 / 26 | 18 (11) | +107 / −34 | +94 | 7 (6) | +107 / +94 |
| Q | 98 / 51 | 17 (12) | +165 / −258 | −55 | 4 (3): 17.10 +510, 18.10 −424 | +337 / −227 |
| PTB | 23 / 17 | 12 (9) | +21 / −287 | −285 | 3 (2) | −78 / −186 |
| UAI | 38 / 17 | 12 (7) | +91 / −1 569 | −1 561 | 6 (2) | +74 / −1 544 |

PTB's month is one episode (22.10 08:29–08:37, 7 fills). UAI's run-window month is one stack (08.11 01:20–01:23, 10 fills, −110 … −168 $ each), the other 11 episodes sum to +100. Holds over 5 min carry the loss everywhere: UAI −1 599 on 14 fills, Q −404 on 24, ICNT −92 on 4, AIN −76 on 13; no fill is held over 30 min and none reaches the end of the tape.

**A4. The 4 ms delay is not what the money rests on.** Month $ at 4 / 20 / 50 / 100 / 250 ms: AIN +980 / +1 097 / +1 268 / +1 247 / +1 185; BULLA +201 / +201 / +198 / +217 / +216; Q +110 / +114 / +123 / +98 / +146; PTB −265 / −266 / −266 / −265 / −297; UAI −1 469 / −1 479 / −1 479 / −1 501 / −1 479. Over the 33 coins with a fill, 250 ms is above the 4-ms row on 15 and below on 7. Fills in the first 100 ms after a re-peg: AIN 29 (+203), Q 13 (+150), UAI 11 (+99). Limit of the test: an order that arrives with the price already through its level is counted as a maker fill at the level (price pessimistic, fee 2.1 bps optimistic).

**A5. Fillability.** A maker rung fills only on a print **through** the level by more than half a tick, so the queue at the level is not the weak point; the size is. Maker fills with under 500 $ printed through the level within 1 s: AIN 4 of 102 (+8 $), BULLA 1 of 25 (−2), Q 0 of 98, UAI 1 of 31 (−1), PTB 6 of 12 (−51), ARIA 6 of 143 (+23; under 2 500 $: 24 fills, +29 of its +141). So 500 $ is carried on AIN, BULLA, Q, UAI; PTB and ARIA are thin. **Not checked:** the reaction (taker) fills — they need the opposite book 4 ms after the turn and the tape has no book: AIN 63 fills / +388 (40 % of its month), BULLA 18 / +57, PTB 11 / +32, UAI 7 / +44, EPIC 28 / +68 (all of it).

**A6. Fees.** Mean net per fill: AIN 119 bps, BULLA 93, Q 22, ARIA 20 against 2.8 bps of fees. Every leg a taker (7.0 bps) costs AIN 35 $ (4 %), BULLA 9 $, Q 21 $ (19 %), ARIA 30 $ (21 %). The fee schedule is one venue's (`coin_fit.py:54`), the prints are the tape's; whether the wick is as deep on the venue that is traded is not checked. Funding is not counted (no hold over 30 min).

**A7. Look-ahead: none found** in the four places read. Floor = p15 of the depths of the wicks known 20 min before the window start (`known_mask`); leg speed and running extreme from the seconds s−10 … s−1 and the last print before the second (`burst_features`); centre and sigma from prints before the second (`grid_filter`); the hourly rank from the 180 candles before the hour boundary (`levers.py:705–712`). The window variant and the stand-aside decision come from the base layer's earlier money — causal, see A1.

**A8. The ladder collapses under the price after a pause, and nothing stops the stack.** The rung sits j × V₁₀ below the 10-s low; when the leg has slowed, V₁₀ is small while the centre still lags far above (it moves at most 0.2 σ a second), so the floor is met by the displacement itself and all rungs bunch just under the price. UAI 08.11 01:20:35.746: rungs 0.5 / 1 / 1.5 / 2 fill in the same millisecond at 0.1224 … 0.1217, 557–611 bps (42–46 σ) under the centre with V₁₀ = 2.9 σ; five more at 01:21:00, the tenth at 01:23; all close at 0.0814 after 650–808 s. Fills with the excursion ≥ 10 leg speeds: month UAI −1 654 on 15, AGT −126 on 13, PTB +36 on 5; before the month UAI +84 on 7, AGT +3 on 8, PTB +27 on 3 — so the state is not a loss by itself, the stack in it is. The exit is the live centre only: in a break the position is closed when the centre has slid down to the price.

**A9. Order flow, not checked against a venue limit.** 20 rungs are re-pegged every gate-active second: AIN 23 996 s → 480 k order messages for 165 fills; UAI 19 814 s → 396 k for 38; AGT 415 k for 47; Q 219 k for 98; BULLA 171 k for 43; PTB 126 k for 23 (run windows, month).

**A10. «Best variant today» is not what the tables say.** Against the V10 row (pooled floor) h6c is above on 11 coins and below on 15 in the month (its own README). Looks at this month so far: 12 v3 rows, H1–H7, H1b, H2b, 3 H6 rows, 2 H6c rows, and here 12 more variants, 12 what-if exits and 9 splits. No null was run for h6c itself.

**Cells (h6c as stored, month; a label, not a closure).** AIN: a positive that one month carries — fills, delay and size hold, the month before is −230. BULLA: the steadiest positive (9 months of 9; +747 on all armed hours). Q: a false positive as a coin result — the plus is the base rule's window choice. PTB: a negative on 23 fills and one episode. UAI: a negative of the month on every reading (run −1 454, all hours −2 554), a positive in 5 of the 6 months before.

## 2. Framing: his and ours

His: coins in bursts with a high NATR, long wicks, a Kalman centre with bounds, limits that follow the price, 4 ms, any number of limits, the reaction on the return, a fit per coin in the moment, no averages, free choice of indicator and of real / virtual limits.
Ours: (1) **the stand-aside rule from the base ladder's money — decisive, it changes Q's sign and AGT's and BULLA's size; both readings are in A1**; (2) the exit only at the live centre, no stop; (3) 10 rungs a side at 500 $ each; (4) the gate 1-s range ≥ 1.5 σ; (5) floor = own p15; (6) the top-20 / 24-h selector; (7) capital = max concurrent positions × 500 $; (8) the frozen entry mode per window, chosen on the base ladder; (9) one month as the headline.

## 3. Development: hypotheses, each from the concept

Seen-data figures; «month / before / older» = 14.10–13.11 / 14.09–13.10 / earlier. What-ifs on the same fills are a kind bound: a freed rung is not re-filled.

**K1. The coin's own book decides when to stand aside** («страта должна развиваться на каждой монете … индивидуально»; «адаптироваться к ним в моменте»). Every armed window is paper-traded by h6c; a window is traded unless the coin's own earlier h6c fills (≥ 10) sum to a loss. Month, maker mode, base rule → every window → own book: AGT +119 → +1 179 → +1 179; BULLA +263 → +747 → +747; UAI −1 454 → −2 554 → −575; PTB −299 → −299 → −40; AIN +1 000 → +1 014 → +1 014; Q +110 → −257 → 0; IRYS +45 → +45 → −135. Month before: Q 0 → −4 561 → −511; BULLA +34 → +425 → +425; AGT 0 → +273 → +273. Own book above the base rule on 28 coins, below on 6 (month); 28 / 12 (before); 55 / 39 (older). Already against it: BULLA older −445 where every window gives +464 (the switch stood aside through the good stretch), BR older −384 against −82.
Kill test: the unopened window 14.11–13.12, own book against the base rule per coin, with a null of random stand-aside on the same share of windows (1 000 draws); dropped when the count above is inside the null's p95 or when the worst coin is worse than under the base rule.

**K2. The floor at the coin's own scale** (the open question of the h6c README). Floor × 0.5, month / before / older against the stored floor: BR +365 / +912 / +581 against +84 / +757 / +401 (3 of 3; above its random-pick p95 of +200 in the month); AIN +1 051 / +68 / +269 against +980 / −230 / +70 (3 of 3; random p95 +1 028); EPIC +127 / — / +72 against +68 / — / +64. Floor × 2: PTB +8 / — / +67 against −265 / — / −60 (7 and 9 fills; inside the null, p95 +38); AGT +170 / — / +111 against +119 / — / −41 (inside the null, p95 +277); Q +207 against +110 (month only). Against: floor × 0.5 on BULLA +43 against +201, Q −17, PTB −586. As a general rule it is at the null: the walk-forward pick by earlier $ is above the stored floor on 11 coins against a random pick's median 13 (p95 17); over the whole sample 26 above, 25 below.
Kill test: BR and AIN at × 0.5, PTB and AGT at × 2 in the unopened window, each against its own random-pick p95.

**K3. Entry on the reaction, per coin** («реакцию на возврат»; the stored mode was chosen on another ladder). Every window on the reaction: PTB +18 / +17 / +47 against −265 / +17 / −60 (the walk-forward pick chose the reaction in 17 of PTB's 17 month windows); AGT +271 against +119 in the month but −65 against −41 older; TRUTH +98 against +59; UAI −1 204 against −1 469. Against: Q −7 against +110, IRYS −106 against +45, BULLA +99 against +201, AIN +894 / −469 against +980 / −230. Null: the walk-forward mode pick is above on 8 coins = the random pick's median (p95 11); PTB's +18 is inside its own null (p95 +120).
Kill test: PTB in the unopened window; and the taker fill needs a book check (A5) before any size.

**K4. An insurance stop in the trade's own unit** (2 × the distance from the entry to the centre at the fill; the concept's bounds read from the other side). Cheap where the coin rarely travels that far: UAI −1 469 → −616 in the month, +590 → +578 over all its fills before the month; BULLA +752 → +705 over the sample; BR +1 242 → +1 189; EPIC +132 → +129. Costly: AIN +980 → +660, ARIA +141 → +79 and +297 → +108, IRYS +45 → −279, AGT +119 → −10. A tighter stop (0.5 ×) helps only PTB (−265 → −62, −60 → −11) and erases UAI's earlier profit (+590 → +32).
Kill test: the real run with re-arming after the stop; dropped for UAI when the stopped stack re-fills into the same leg and the month stays under −1 000.

**K5. Rungs from the excursion when the price is already far from the centre** («лимитки следуют за ценой», without the collapse of A8). Family E of v3, month / before / older: UAI −5 / +93 / +47 (E60) and +83 / +62 / +5 (E60, 10-s gate) against −1 427 / +340 / +367 for V10; PTB −134 against −339; ICNT +47 against −35; AGT +41 against −50. In the moment: V-rungs while the excursion is under 10 leg speeds, E-rungs beyond — the fills it would replace are UAI −1 654 and AGT −126 in the month, UAI +84 and AGT +3 before.
Kill test: that switch run on UAI, AGT, PTB; dropped when UAI's month is not above −500 or the months before lose more than 200.

**K6. Size from the printed flow on the coins that are steady** (H7 on h6c fills). BR: 4 calendar months of 4 in plus, worst month +108; 86 of its 107 maker fills print over 10 k$ through the level within 1 s and carry +888 of +986. At 2 000 $ the month is about +336 against +84 and the month before about +3 000 against +757 (same fills, no impact). BULLA: 9 months of 9; 15 of 25 maker fills over 10 k$ (+113 of +144).
Kill test: the recount with size = 10 % of the coin's own earlier median printed-through notional, capped; dropped when the worst fill at the new size exceeds the coin's best month.

**K7. A target half of the way back** (the centre lags in a long burst). Same fills: AIN +966 / +140 / +40 against +980 / −230 / +70; AGT +253 / — / −20 against +119 / — / −41. Against: BR +58 / +627 / +324 against +84 / +757 / +401, UAI −1 507.
Kill test: the run with re-arming on AIN and AGT; dropped when AIN's good month falls by more than its bad month gains.

### Ranking per coin (measured $ at stake × my guess of the chance; no cross-coin sum)

| coin | first | second | third | note |
|---|---|---|---|---|
| AIN | K2 floor × 0.5: +71 / +298 / +199 (3 of 3) — medium | K7 half-way target: −14 / +370 / −30 — medium-low | K1: +14 only | the −230 month is long holds (−391 on 7 fills): H1 inside H8 |
| BULLA | K1 every armed window: +485 month, +391 before — medium (older: own book −445, plain «all» +464) | K6 size × 2: 9 months of 9 — medium | keep the stored floor (× 0.5 loses 158) | steadiest coin of the five |
| Q | keep a stand-aside rule: every window is −257 and −4 561 — the plus is its choice | H2 sells only (sells +337, buys −227): in H8 | K2 floor × 2: +207 against +110, month only — low | own book gives 0, not +110 |
| PTB | K3 reaction: −265 → +18, −60 → +47 — low (inside its null, 23 fills) | K2 floor × 2: +8, +67 — low | K4 stop 0.5 ×: −62 — low | one episode is the month; thin prints (6 of 12 maker fills under 500 $) |
| UAI | K5 excursion rungs: −5 against −1 427 — medium | K1 own book: −1 454 → −575 (every window −2 554) — medium | K4 stop 2 ×: −616, costs 12 $ on all earlier fills — medium-low (re-fill not modelled) | four losing days of eleven; H9 and H2 address the stack and the side |
| AGT | K1 every armed window: +1 060 in the skipped hours, 10 days of 10 — medium-high | K5 switch: −126 on 13 fills | K7: +253 against +119 | the base rule stood aside on its best days |
| BR | K2 floor × 0.5: 3 of 3, above its null | K6 size × 4 | — | 7 fills in the month, 122 in the sample |
| EPIC, ARIA | EPIC K2 floor × 0.5: +127 against +68 | ARIA: size down, not up (24 thin fills) | — | EPIC is all reaction fills (A5) |
| IRYS, ICNT | IRYS: v2's deep rungs +586 stay ahead; floor × 1.5 +224 against +45 | ICNT: K5 +47 against −35 (15 fills) | — | outsiders, kept |

## 4. What I attacked in my own reading, and what is not checked

- The skipped-window run is in maker mode (and reaction mode), not in a frozen mode: none exists there. On run windows the maker row differs from the stored one where the frozen mode was the reaction (BR older −207 against +401; AIN +1 000 against +980), so the A1 column «run» is the maker row.
- K1's switch is a cumulative-P&L rule: it whipsaws (BULLA older). The count 28 / 6 is mostly «more hours» (every window is 31 / 7), the rule's own part is the tail on UAI, Q, PTB.
- K2 and K3 as per-coin picks are at their nulls over all coins; only BR (and AIN at the edge) stands above its own null. The same was found for H3 and H5.
- Every what-if exit ignores re-fills and uses the fill-moment centre; the stop is a taker 4 ms after the first print at the stop.
- Splits looked at and not used because the sign flips by coin: displacement before the second, depth made inside the second, gate run length, tape weight, centre drift over 5 and 60 min (UAI's loss sits in each of them, AIN's profit sits in the same bins).
- Not read: the book, the venue's own tape, the unopened window 14.11–13.12.2026.
- srv: another session's `grep -o` over `trades.js` (pid 478738) has run 41 min at 100 % CPU and 9.1 GB; not mine, left alone.

## 5. Next (for the coordinator)

1. FIX `kb/task/TK-1125/data/wick-only/h6c-own-floor/README.md:10` and `:25` (branch `t3/tk1125-h6c-own-floor`) and `h6-leg-depth/README.md:25` → name the inherited stand-aside rule (5 713 of 11 689 armed windows run) and add the all-armed-windows column per coin (data: srv `/data/tk1125/critic-h6c/skip-fills.csv.gz`).
2. FIX the month table for the owner → Q «+2.8 %» is on 44 of 204 armed hours, −257 $ on all and −4 561 the month before; AGT and BULLA are larger on all hours; UAI is four losing days, not one event.
3. FIX the label «best variant today» → h6c is below the V10 row on 15 of 28 coins in the month.
4. One protocol on the unopened window, registered before the run: K1 (three stand-aside rules + the random null), K2 for BR / AIN / PTB / AGT, K5 for UAI / AGT / PTB, with H8 and H9 as rows of the same run and the trial count carried.
5. A book check for the reaction fills before AIN's 40 % and EPIC's 100 % are quoted as money.

## 6. Addendum: MFE / MAE of every fill (owner: «Мпп мпу и все все если есть с графиками то отдавай»)

Files: `kb/task/TK-1125/h6c-critic/` — `fills-mfe-mae.csv` (3 907 fills), `per-coin-summary.csv`, one PNG per coin (18 coins with ≥ 15 fills), scripts, README. MFE / MAE = the best / worst price for the position among the prints from 4 ms after the fill to the exit print, % of entry, before fees; 1 % = 5 $. Tape pass 255 s on 5 processes (base: the 11-variant probe, 433 s). Month 14.10–13.11.2026 unless said.

| coin | best-price sum, $ | net, $ | given back (plus fills / losers), $ | losers that had been ≥ 0.5 % in profit | plus fills' MAE p50 / p90 / max, % | losers' MAE median, % | median hold plus fills / losers, s | max drawdown, $ |
|---|---|---|---|---|---|---|---|---|
| AIN | +1 916 | +980 | 907 (333 / 574) | 27 of 43, net −246 | 1.1 / 3.5 / 10.2 | 6.3 | 53 / 189 | 65 (1.3 %) |
| BULLA | +428 | +201 | 220 (71 / 149) | 8 of 12, −78 | 0.7 / 2.7 / 8.8 | 3.2 | 83 / 172 | 41 (1.6 %) |
| Q | +1 087 | +110 | 963 (120 / 843) | 25 of 36, −464 | 1.3 / 5.1 / 10.9 | 7.9 | 35 / 353 | 437 (10.9 %) |
| PTB | +109 | −265 | 369 (24 / 345) | 3 of 10, −55 | 0.7 / 2.1 / 2.5 | 13.0 | 99 / 223 | 309 (12.3 %) |
| UAI | +410 | −1 469 | 1 873 (57 / 1 816) | **16 of 18, −1 665** | 0.9 / 5.7 / 7.1 | 30.5 | 99 / 717 | 1 569 (31.4 %) |
| AGT | +586 | +119 | 460 (122 / 338) | 9 of 12, −145 | 3.0 / 8.4 / 18.4 | 9.1 | 130 / 236 | 135 |
| IRYS | +555 | +45 | 507 (47 / 460) | 12 of 12, −251 | 2.5 / 8.2 / 12.4 | 12.1 | 70 / 204 | 162 |
| ARIA | +592 | +141 | 431 (102 / 329) | 11 of 42, −107 | 0.4 / 1.8 / 4.4 | 2.2 | 31 / 72 | 86 |
| ICNT | +110 | −35 | 142 (7 / 135) | 6 of 7, −99 | 0.4 / 1.1 / 1.1 | 4.1 | 80 / 435 | 104 |
| BR (14.09–13.11) | +1 083 | +841 | 234 (188 / 46) | 5 of 5, −8 | 2.0 / 8.4 / 12.1 | 6.3 | 56 / 141 | 4 |

**M1. The money is given back by the losers, not by the plus fills.** The plus fills leave 7–190 $ a coin on the table; the losers were in profit first and gave back 135–1 816 $. UAI: 16 of the 18 losers had been ≥ 0.5 % in profit; the bounce came, was small against the distance to the centre (557–1 585 bps in the break), and the far target was never reached. The losers' best price comes within seconds of the fill (median 2.9 s on AIN, 4.1 s BULLA, 4.7 s AGT, 5.3 s IRYS), the plus fills' best price within 22–75 s; the losers are then held 3–12 min.

**M2. Where a stop would sit: only where plus fills and losers do not overlap.** UAI (plus fills never past 7.1 %, losers' median 30.5 %), PTB (2.5 % / 13.0 %), ICNT (1.1 % / 4.1 %). Stop at the p90 of the coin's **earlier** plus fills' MAE (walk-forward, same fills, no re-fill): UAI 6.6 % → −283 against −1 469 (13 stops, 1 a plus fill); ICNT 1.8 % → +14 against −35; in-sample only (too few earlier fills): PTB 2.1 % → −67 against −265. Where they overlap a stop costs: AIN 3.0 % → +298 against +980 (51 stops, 19 plus fills), BR 3.7 % → +323 against +841, BULLA 3.4 % → +145 against +201, ARIA 4.0 % → +96 against +141, Q (in-sample 5.1 %) → −143 against +110, AGT → −208, IRYS → −290. Reason: on these coins a plus fill goes 8–18 % against before it pays, and a loser's final loss is smaller than its MAE (the price comes part of the way back before the exit). This sharpens K4: a stop is a per-coin tool for UAI, PTB, ICNT, not a general one.

**M3. Equity and drawdown** (charts): AIN rises over 38 episodes with a drawdown of 65 $; BULLA 41 $; Q's curve is two days (+510, −424), drawdown 437 $; PTB is flat and then one step of −287; UAI is flat, one stack of ten fills (−1 569), flat again.

**K8 (new). A first take at the leg's own size, not at the far centre** («лимитки следуют за ценой» on the way out too; M1 says the bounce exists and is small). Take at 1 × V₁₀ above the entry (median V: AIN 0.79 %, UAI 0.67 %, Q 0.90 %, BULLA 0.70 %, PTB 0.64 % of the price), a maker, same fills, month / all earlier fills: **UAI +108 / +208 against −1 469 / +590; AIN +547 / +352 against +980 / −160** — both coins in plus in both periods; ICNT +12 / +29 against −35 / +40; IRYS +114 / −8 against +45 / −25. It costs where the far target is reached: BR +20 / +435 against +84 / +1 157, BULLA +42 / +380 against +201 / +551, Q +2 against +110, AGT +49 against +119; PTB −280 against −265 (its losers never bounce: median MFE 0.14 %). At 2 × V: UAI −207 / +340, AIN +841 / +240, BULLA +122 / +570, Q +109, AGT +116, BR +37 / +782.
Kill test: the run with re-arming (a freed rung can fill again in the same leg — the what-if ignores it, and in UAI's break that is the open risk); dropped for a coin when the re-filled version is below the stored exit in both periods.

**Ranking, changed rows.** UAI: K8 take at 1 V first (plus in both periods; medium, re-fill open), then K5 excursion rungs, then the 6.6 % stop of M2 (−283), then K1. AIN: K8 is the steadier row (lower in the good month, plus in the bad one) beside K2. PTB and ICNT: the M2 stop joins K3 / K2 (PTB −67, ICNT +14), tiny samples. BR, BULLA, Q, AGT: keep the far target and no stop.
**False negative (added):** the take at 1 V is lower than the stored exit on AIN in the month (+547 against +980) and steadier — the only row here with AIN and UAI in plus in both periods.
Not checked here: the same split on the skipped windows of A1; re-fills after an early exit; any null for K8 (six take sizes looked at on the same month).
