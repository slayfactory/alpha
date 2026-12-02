# П-42: plan to fix the base and the search method (27.11.2026)

Status: **a plan, not a protocol**. Updated 28.11 ≈ 07:30 GMT+4: stage A has been computed (section 0); the owner's direction В-190 has been added — baskets of similar coins within one regime (step 9в). Before the run, each stage becomes a protocol section in the Chronicle (`chron.py psec add P-42 … --prereg`) and goes through the critic.

Owner's words (27.11, verbatim): «у нас точно есть ошибка. мы считали двойки тройки и четверки на фиксированной галимой базе типа "фиксированный стоп 5%" / в связи с этим мне от тебя нужен детальный план что мы делаем. Не просто "Пересчет всего и вся" / А научно/статистически обернутые выводы/пункты плана / надеюсь ты смотрел исследования»; «глянь на весь рынок бектестинга и скажи что из наших признаков нам стоит заменить на другое такое же / убрать / или добавить новое»; «это не детальный план. надо оч детальный и в файле».

Number labels: **measured** (it is in the Chronicle / DB / code, the source is given), **model** (a formula on an assumption, the assumption is named), **estimate** (my rough figure for time or volume, not a measurement). A model and an estimate do not move decisions.

Abbreviations: FJ — 01.02–30.06.2026 (150 days, windows m02…m06); SEL — 01.07–13.11 (136 days, windows wa / wb / wc); N1 — 14–24.11 (11 days, window n1); January — window m01. V — the coin's volatility at entry (currently NATR over 30 minutes, the closed minute before the signal). Stake 500 $, margin 250 $ (В-169).

---

## 0. Where we are — 28.11, after stage A

| Step | Outcome | What it changes in the plan | Source |
|---|---|---|---|
| 1. Window seam, coin set | «not passed»: in the first 2 days of the window −0,72 $ per trade for S1 (interval [−1,25; −0,17]), the same for S2 / L401; the coin set does not matter (1б), twins 24 / 24 (1в); for B, «edge» in 3 cells of tf240 (1–4 trades), 6 «unclear» («не ясно») | N1 and January were removed «until fixed»; TK-733: the window edge is not code → **restored** as descriptive («описательно») and as a deferred check of the 9в transfer, with the note «first 2 days» (L-519 п. 1) | TK-726, L-505 |
| 2. Exit kinds (Г1) | «core»: (about the spread between months) none of the 9 cells of B has a tail; stops are random, not in clusters. But stops cut Σ by more than half: B9 +1 845 $, without stops +4 539 $; S1 +2 359 $ / 4 994 trades, without stops +4 654 $; the average adverse move of stops is 8,1–8,6 V | step 9б is not done for now — the coordinator's choice, not a conclusion; it remains an option for step 10 (L-519 п. 4) | TK-726, L-506 |
| 3. V estimator (Г4) | nothing new: by the deciding set (б) H = 60 — RV60, H = 20 — NATR60 | by the rule of §13.78.7 п. 8 **the unit of V is RV60**; the label `y_n` is recomputed with X = 1·V; NATR30 — descriptive (L-519 п. 2) | TK-727, L-476 |
| 4. Feature cleaning (Г5) | 229 → 117 clusters, 112 copies; the main label is `y_n`. 4г: OR 0,945 [0,909; 0,982] was compared with 1, whereas the permutation null is 0,835 (p = 0,0001) → **memory is weak / unclear**, the history family is replaced by the share with shrinkage p̂ (L-521; within a side too: long 0,737 versus 0,676, short 0,798 versus 0,709); statuses of 368 features: in use 250, copies 112, with look-ahead 6; causality — 0 discrepancies; **not allowed into the 9в filters:** IMP / FLOW / COUP_*, b697, 17 history features (only through p̂), 20 Rust columns not covered by the check (m60…m1440, 14 all-deriv); bk20/30/40/60 sit on y. Merged (TK-728, L-520…L-523) | the list of 9в filters closes only after LAND TK-728, only features with checked causality | TK-728 |
| 5. Mixed units (Г2) | **refuted** («опровергнута») (= no slope detected; upper bound +1,75 $ per percentage point of V, L-519 п. 6): α covers 0 on both halves (FJ +0,04 [−1,72; 1,75], SEL +0,99 [−0,52; 3,23]); the month forecast is 2 of 5 and 2 of 5. Into step 8 go F3 (hour) and F1 (V); they passed only on the `y_n` approaches (Holm 0,0003 / 0,0085), not on trades. Stops are 3,3 / 3,9 % of trades and 33 / 40 % of the loss sum, 12,4 / 12,7 $ per stop | converting distances into V units **is not done**: V1, V3, V4 of step 7 are removed; step 9а is removed; the new list of step 7 is V0 and V2′ (L-519 п. 3) | TK-727 (merged 52c8814ba), L-508…L-510 |
| 6. Conditionality of the map (Г3) | «additive near the anchor» **by a measure replaced after the run** (the literal rule is not defined, L-511): short R² out of sample 0,942, ρ of the axes 0,82 (inflated by shared trades, L-513); the verifier's symmetric check 0,96 / 0,87 — also after the run. Holds only near the anchor, on Σ $ of SEL | step 8 is cut down to a rebuild around the new base, **but** the far regions (e, rf, tt, d together, §13.78.7 п. 9(4)) stay in step 8; step 9в does not rely on additivity (L-519 п. 5) | TK-726 (text fix), L-507 |

**Conclusion of stage A.** A dependence of the result on V was not detected (this is not a «нет» (no): the upper bound is +1,75 $ per percentage point); the spread between months sits in ordinary trades, although stops cut Σ by more than half; why the result changes from month to month is **not explained** by V or by stops. The critic of the 28.11 state: 16 defects, all accepted (L-519; the review is in the coordinator's storage `crit-plan-2026-11-28.md`). Both ready layers of the regime (9а, 9б) dropped out. What remains is the regime as a property of the season («сезона») and coin baskets — the owner's direction В-190 (step 9в).

**Order from here.**
1. ~~Close stage A~~ — **done 28.11**: TK-726, TK-727, TK-728, TK-733 merged (all LAND).
2. ~~Step 6а — fixing the window edge~~ — **done 28.11 (TK-733, L-517/L-518): the window edge is not code** — a warm start and a cold start give the same trades (0 discrepancies, 458 trades of the first 2 days); the cause is the market / selection, not proven. The engine does not change; N1 and January stay outside the conclusions by the rule of step 1.
3. ~~Step 9в (В-190)~~ — **done 28.11 (TK-735, protocol PS-1073…1079, L-524; result L-531…L-536): outcome O6 «no edge ≥ 0,5 $» in all 10 scopes of L40** (pool + 4 types × FJ / SEL). The selected trades on the twin are better than the rest (FJ +0,33 versus −0,05 $, SEL +0,51 versus +0,21 $), but this is the weight of days: beyond random trades of the same days the filter gives +0,05 / +0,07 $ (zero inside), PBO 0,42 / 0,55; the contribution of days on the twin's other days is not significant. Property P4 (the share of successful breakouts) did not pass the stability gate — types by P1–P3. Steps 9в.4–9в.5 are not done (O6 is a stop). It goes **before** steps 7 and 8: it answers whether there is an edge inside a regime at all; without it the base grid search again looks for a «summer» on a «winter».
4. ~~Step 7~~ — **done 28.11 (TK-736, §13.80, L-537…L-542): O2 «did not help» on both sides** — the working stop k·V (k = 0,72 RV60 short B9 / 0,81 long s3, by wins, without P&L) is worse than V0 in all 4 directions: ΔΣ short −14,5 / −20,1 $, long −52,8 / −70,8 $; σ of the monthly $ is not lower. **The base stays V0.**
5. Step 8 — reduced near the anchor + far regions (п. 9(4)); axes — step 6 + F1 (V), F3 (hour) only as a continuous function + the selection of step 9в.
6. Step 10 — a check not of the edge but of regime recognition (В-190): in the periods that the rule calls a «season» the edge must exist, outside them there are no trades.

---

## 1. What is established (the facts the plan stands on)

### 1.1. How the map of cells is built

| Fact | Number | Source |
|---|---|---|
| Backtest cells in the Chronicle | 2 115 238 (short 1 912 795, long 202 443) | `chron.py cells-count`, measured |
| Cell structure | «the side's base + a patch of 2–4 keys» | `tools/p42/tk674_axes.py:2-6` |
| Short base (anchor) | `bm=1 e=0.15 e2=0.05 ew=5 fh=4 fm=50 lat=4 latx=4 pb=1 pk=1 rf=0.2 rs=2 s=4 t24=12 tb=0.1 tt=20` | L-334, `tk718_cells.py:61-64` |
| Long base (anchor) | `ew=5 fh=4 fm=50 lat=4 latx=4 pb=1 pk=1 rf=0.2 rs=20 s=3 t24=12` | same source |
| The anchor was chosen on the same data | SEL, coin set c539 «chosen by result» | L-334 |
| Selection noise (the expected maximum Sharpe from noise) | 6,1 over 286 days; 8,8 on SEL with 2,1 M variants | model: daily P&L is independent and normal |
| Best short quadruple | 1 469 trades, +1 187 $, Sharpe 11,31 — did not exceed the selection noise | L-401 |
| Ranks of cells between weeks | ρ = +0,030 (lower bound −0,122) — they do not persist | TK-717, L-450 |
| Neighbours ±25 % of S1 / S2 | hold 41 % / 31 % on FJ with ⅔ required | TK-718, L-453 |

### 1.2. The frozen S1 line by keys

`bm=1 e=0.15 e2t=2 ew=5 fh=4 fm=50 lat=4 latx=4 n_bounce=1 natr_p=60 pb=1 pk=1 rf=0.2 rr=1 rs=2 s=4 t24=12 tb=0.1 tt=20` (L-428, `docs/research/freeze/tk674-frozen.json`). It differs from the anchor in four keys: `e2t=2` instead of `e2=0.05`, `n_bounce=1`, `natr_p=60`, `rr=1`.

The units in which its distances are expressed (units — `src/breakout/params.rs`, measured):

| Aspect of the trade | Key and value | Unit |
|---|---|---|
| Profit | takes `t_low=1`, `t_high=5`; trail `a=2`, `rr=1` | **NATR** |
| Loss | exit on return `rf=0.2` (within `rs=2` s) | **% of the level price** |
| Loss | entry zone `e=0.15` | **% of price** |
| Loss | emergency stop `s=4` | **% of the entry price** |
| Loss | fee and slippage | **% of turnover** (≈ 0,42 $ per round trip with two market legs — a model from the constants of `src/lob/costs.rs:45-71` and `slip=1`) |
| Time | exit by time `tt=20` minutes, cancel on breakout `tb=0.1` | minutes; **% of the level price** |
| Level | retreat `d=0.5`, tolerance `tau=0.2`, return `f=0.1` | **% of price** |

A conclusion from the code, not from a run: **the profit aspect of a trade is measured in volatility units, the loss aspect in percent of price.** The working loss limiter of S1 is not the 4 % stop but the return at 0,2 % and 20 minutes; the 4 % stop is an emergency one (20 $ per trade at a 500 $ stake).

### 1.3. What was already computed about a volatility stop (TK-676, §13.74)

- 668 cells per side, 8 sources (NATR and realized volatility over 5 / 15 / 30 / 60 minutes), 4 formulas; window SEL, coin set h775; the other keys — the side's base; the distance cap — a hard stop of 3 or 4 % (`volstop.rs:36-37`).
- Long: the winner is worse than a 3 % stop: Δ Σ −40 $ [−142; +63], verdict «does not work» («не работает») (L-294).
- Short: the winner against a 4 % stop: Δ Σ +18 $ [−33; +65], verdict «unclear» (L-295). The stop triggered in 13 trades of 319; in 30 % of trades the distance hit the 4 % cap.
- What was **not** there: an exit on return, an entry zone and tolerances in volatility units; another base; a month-by-month stability metric; data outside SEL.

### 1.4. The S1 result by month (measured, `tk718_ser`)

| Window | Σ $ | Trades | $ per trade | $ per day |
|---|---|---|---|---|
| January | +12,8 | 516 | 0,03 | 0,41 |
| February | +70,1 | 548 | 0,13 | 2,51 |
| March | +133,4 | 443 | 0,30 | 4,30 |
| April | +185,8 | 548 | 0,34 | 6,19 |
| May | +313,3 | 518 | 0,61 | 10,11 |
| June | +297,0 | 779 | 0,38 | 9,90 |
| July | +353,0 | 502 | 0,70 | 11,39 |
| August | +374,4 | 536 | 0,70 | 12,08 |
| September | +245,1 | 442 | 0,56 | 8,17 |
| October | +294,2 | 470 | 0,63 | 9,49 |
| 1–13.11 | +92,2 | 208 | 0,44 | 7,09 |
| 14–24.11 | −59,2 | 169 | −0,35 | −5,38 |

- The line did not see February–June during selection: +999,6 $, 5 months of 5 positive.
- S1 daily results over 01.02–13.11: mean 8,25 $, σ 20,12 $.
- The net result per trade over 01.02–13.11 is 0,47 $ (2 358,6 $ / 4 994 trades). The costs per round trip are of the same order (≈ 0,42 $, model) — the edge before costs is ≈ 0,9 $ per trade.

### 1.5. What was already checked about the regime and the features

- The market features of the regime (BTC and market volatility, correlation, breadth, drift) did not pass the Holm correction; passed: the coin's turnover for S1 (the top third carries 65 % of Σ on FJ), funding for the short base B, beta and correlation with BTC for the long base B (TK-718 T6, 75 trials).
- In the same place the coin's trendiness features `vr15`, `vr60` (variance ratio) and `volratio` (the hour's volatility to 30 days) were also checked and **did not pass** — `tools/p42/archive/tk718_feat.py:47`.
- Sizing the stake by funding is refuted (L-460).
- Placebo: a single «winter → summer» change is «explained» by 92–98 % of irrelevant features, six changes — by 4–6 % (`docs/findings/p42-regime-fresh-look-2026-11-27.md`).
- The level of the coin's own volatility at entry as an explanation of a trade's result was **not checked** (it is not in T6).

### 1.6. Features: what I found in the code

| Fact | Source |
|---|---|
| The list has 362 features, 22 tabs | `tools/p42/ml_features.json`, measured |
| The approach table: 1 471 259 rows (long 780 096, short 691 163), coin set h775, SEL only | `kb/task/TK-671.md:69` |
| For January–June the table has only the rows where the base could enter | `kb/task/TK-700.md:33` |
| Label `y`: the price touched the level, then reached the level + 1 % before it fell 0,1 % below | `tools/p42/sigfeat_lib.py:138-156` |
| Label `y_n`: the same with a move of 1 NATR — **already exists** | `tools/p42/tk604_episodes.py:125` |
| `ok10_*`, `xok10_*`, `ok05_d14` are computed in NATR (0,5 / 1 / 2 NATR), not in percent | `tools/p42/tk625_feat.py:30-39` |
| `bk20 / bk40 / bk60 / bk30` sit on the label `y` (1 %) | `tools/p42/tk604_feat.py:129-141` |
| The summary ranks `IMP`, `FLOW`, `COUP_*` rank a row against all trades of the base over the whole window — **look-ahead** | `tools/p42/tk634_run.py:117-119`, `:279-284` |
| The time features (`t_hour`, `t_wday`, `t_to_fund_min`, sessions) are computed but did not enter the list of 362 | `tools/p42/archive/tk671_time.py:8-37` |
| The engine computes the coin's price step (the GCD of differences of trade prices); it is not a feature | `src/breakout/tick.rs:2732` |
| Open interest: coverage 0,3–0,5 with a threshold of 0,7 | TK-718 T6 |
| Spread and depth for January–June: no data | PS-1038 |

### 1.7. Data map: what is ready

| Data | January | FJ | SEL | N1 | Before 2026 |
|---|---|---|---|---|---|
| Daily P&L of S1 / S2 / L401 / the anchor / the 9 members of base B | yes | yes | yes | yes (short) | no |
| Trades of these cells (with the exit kind `kind`) | yes | yes | **no** | **no** | no |
| Counters of exit kinds per cell (`extra.kinds`, `rr.stops`) | — | — | yes, in the Chronicle | — | no |
| Daily P&L of the short pool A (361 509 cells) | yes | yes | yes | yes | no |
| Daily P&L of the long pool | yes | yes | only Σ and the number of trades | no | no |
| The table of all approaches with features | base rows only | base rows only | yes (h775) | no | no |
| Minute candles | yes | yes | yes | yes | yes, from 2020 (902 contracts, through 31.10.2026) |
| Exchange trades (ticks) | yes | yes | yes | yes | **no** |
| Axis influence (`infl_*`), levels 1–2 | — | — | yes | — | — |
| Axis influence, levels 3–4 | — | — | **not computed** (as of 23.11) | — | — |

Trades are saved only for the run `tk718c-h1-A/B` (windows m01…m06, 23 cells): `/data/p42-tk718/trades/<run>/<окно>/<cid>-trades.csv`, columns `sym, level, sig_min, entry_min, exit_min, entry_px_e8, kind, takes, gross, fees, funding, net, entry_day, sig_ms, entry_ms, exit_ms`. The exit prices, the level prices and the NATR at entry are not in the file.

---

## 2. Hypotheses about the error

| № | Hypothesis | What would refute it | Step |
|---|---|---|---|
| Г0 | The loss of 14–24.11 and the weak January are our computation, not the market: window n1 was computed on 522 coins instead of 539 and with a different warm-up | the trades of overlapping windows coincide; the contribution of 17 coins is small | 1 |
| Г1 | The month-to-month course of the result is a number of rare large losses (an emergency stop of 20 $ at 0,47 $ per trade), not a market change | Σ without stops by month is just as uneven; the share of stops in the spread is < half | 2 |
| Г2 | **Mixed units.** A trade's win grows with the coin's volatility; its loss and the costs do not. The expectation of a trade ≈ α·V − β: profitable above the threshold V\* = β / α. The monthly course = the course of coin volatility | the slope α is indistinguishable from 0 within a day; a model trained on FJ does not predict the other months | 5 |
| Г3 | A conditional optimum: the influence of an axis was measured only on the anchor; on another background the sign differs | the sum of single effects predicts triples and quadruples (R² ≥ 0,5) and the ranks of the axis values transfer (ρ ≥ 0,5) | 6 |
| Г4 | NATR over 30 minutes is a poor forecast of the range for the duration of a trade; a better one exists | no estimator beats NATR in both halves | 3 |
| Г5 | Some of the features are unfit: look-ahead, copies, a label in percent, noisy shares over a small number of events | the checks of step 4 find nothing | 4 |

Г2 is the main one. If it is true, the «regime» is explained without a detector: a market with low coin volatility pushes a trade below the cost break-even threshold, with high volatility — above it.

---

## 3. General rules of the run (for all steps)

1. **The unit of observation is a day.** There are no statistics over individual trades treated as independent observations. Intervals — by a block bootstrap over days: `tools/p42/lib.py` (`block_boot_means`, `stat`, 20 000 repeats, the seed is in the protocol). The block length is ⌈n^{1/3}⌉ days (150 → 6, 136 → 6, 286 → 7); alongside it — the same interval with a block of 21 days (the length of an episode, per the research). If the sign of the bound differs between the two blocks — the outcome is «unclear».
2. **Correction for the number of tests** — Holm over the family written in the protocol before the run (`lib.holm`).
3. **Split.** FJ and SEL are the two halves; a rule is accepted if it holds both ways (found on FJ → checked on SEL and vice versa). January and N1 — descriptive (31 and 11 days). A clean check — only the history before 2026 and the forward from 25.11.
4. **Metrics of every run (В-169):** Σ $, trades, $ per trade, Sharpe (annual from daily), drawdown $ and % of margin, re-high (longest, mean, tail), R:R, loss per stop. No medians.
5. **Costs** — the owner's tariff (В-47): taker 0,035 %, maker 0,014 %, refund 10 %; slippage 0,01 % per leg; latency 4 ms without variants (В-168).
6. **Trial counter** — section 6; everything that was read goes into it, including what was discarded.
7. **«It exists / we compute» (В-213)** — before any pass longer than 15 minutes: `python tools/registry/guard.py plan --steps <файл>`.
8. **Engine** — the production binary of TK-706 (PGO, md5 `06367f45…`); new code — only with a «byte for byte» gate on the list g1 (603 cells). On srv one run at a time, as a `systemd-run` unit, `MemoryMax=40G`.
9. **Results — in the DB on srv** (В-179), the report — `docs/findings/`, the verdict — the Chronicle.
10. **Coin set** — c539 (В-175). The approach table h775 is filtered down to c539.

---

## 4. Stage A — diagnosis without a new grid search

Six steps. The engine is needed only in step 1 (≈ 25 runs of ready cells, not a grid search).

### Step 1. Our code: window seam and coin set

**Question.** The loss of 14–24.11 (S1 −59,2 $, S2 −74,6 $, L401 −73,3 $ with base B at +6 $) and the weak January — the market or the computation?

**Why the suspicion.** The loss starts exactly at the selection boundary. Window n1 differs from wc in three things (measured, `tools/p42/tk700_win.py:45-47`): the coin set — c539 ∩ the list on 24.11 = 522 coins; the warm-up is 20 days (for wa — 14); another data tree. In January a full 30-day candle history exists only from 11.01 (PS-1038).

**What we compute.**

| № | Check | Data |
|---|---|---|
| 1а | A re-run of S1, S2, L401, the anchor s4 and the 9 members of B on wa / wb / wc / n1, saving the trades (`--keep-trades`) | engine, 13 cells × 4 windows |
| 1б | The contribution of the 17 dropped coins: their Σ $ and trades on wc for each line, converted per day | trades from 1а |
| 1в | Twin window: warm-up from 12.10, run 01.11–24.11, coin set 522. Compare the trades of 01–13.11 with the wc trades of the same coins by (`sym`, `sig_ms`, `entry_ms`, `kind`, `net`) | engine, 13 cells × 1 window |
| 1г | Window edges: $ per trade in the first 2 days of each window versus the remaining days; the number and Σ of `forced` exits on the last day of the window | trades m01…m06 (available) and from 1а |
| 1д | January: $ per trade 01–10.01 versus 11–31.01 | trades m01 (available) |
| 1е | Forward: finish reading 25.11 → yesterday for S1, S2, L401, B (В-185, `tk616_forward.py thru`) | engine, ≈ 1 min per read (measured, TK-720) |

**Decision rule (before the run).**
- 1б: the contribution of the 17 coins ≥ 25 % of the N1 shortfall (the S1 shortfall = 8,25 − (−5,38) = 13,6 $ per day) → the coin set matters; n1 is recomputed on the full set if the coins' data exists; otherwise the N1 numbers are marked «coin set trimmed».
- 1в: the discrepancy ≤ 1 % of trades and |Δ Σ| ≤ 1 $ outside the first days of the window → the window mechanics are correct. Otherwise — analysis (the warm-up of levels, the reset of portfolio pauses, the pierce memory `pk` / `ban`) and a fix as a separate task.
- 1г: the interval of the difference «first 2 days − the rest» covers 0 → there is no window-edge effect.
- All three passed → 14–24.11 is attributed to the market or to selection. At least one not passed → the N1 and January numbers are removed from all conclusions until fixed.

**Cost.** Code 40 min; engine ≈ 15–25 min (an estimate from the TK-718 measurement: 23 cells × 6 windows and 258 neighbours × 5 windows — 931 s); analysis 40 min.

**Output.** The SEL and N1 trades on disk (needed by steps 2 and 5), the table `seam` in the DB, a Chronicle entry.

### Step 2. Decomposition of the result by exit kinds (Г1)

**Question.** What makes up the course 0,03 → 0,70 → −0,35 $ per trade: rare large losses or ordinary exits?

**Data.** The trades of 13 cells of the short (S1, S2, L401, the anchor, 9 members of B) and of the long (L1, L2, the anchor s3, 9 members of B) for m01…m06 — available; for SEL and N1 — from step 1. Exit kinds (`src/breakout/trade.rs:37-49`): `stop`, `be`, `trail`, `forced`, `tx` (by time), `rt` (by return), `nt`, `tu`, `takes`.

**What we compute (per line and month).**
1. The count, share, Σ $ and mean $ for each exit kind; the time in the trade.
2. Tail: the count and Σ of trades with a result ≤ −10 $ (half of the emergency stop).
3. Σ without `stop`; Σ without the worst 1 % of trades.
4. Average win, average loss, the share of positive trades, R:R, loss per stop.
5. Costs per trade and their share of the edge before costs.
6. The largest move against the position and in its favour during the trade, in units of V (from minute candles from `entry_ms` to `exit_ms`).

**Statistics.**
- (i) Are stops random or clustered. Null hypothesis: the share of `stop` exits is the same on all days of the month. The statistic is the ratio of the variance of the daily number of stops to the mean; the null — 10 000 permutations of the `stop` label between trades within the month. Between months — the χ² of homogeneity of the stop share (10 months).
- (ii) The share of the tail in the monthly course: a decomposition of the variance of the monthly $ per trade into the contribution of `stop` and the contribution of the other exits; the interval — a day-block bootstrap.
- (iii) Sharpe corrected for the skew and kurtosis of the daily series (the PSR formula): error = √((1 − γ₃·SR + (γ₄ − 1)/4·SR²)/(n − 1)).

**Decision rule (before the run).**
- «Tail»: the share of the tail ≥ 0,5 **and** Σ without stops is positive in ≥ 9 months of 10 (February–November). Then: (i) p ≥ 0,05 → there is no regime, there is a rare large loss — it is fixed in step 7, step 9 is not done; (i) p < 0,05 → stops come in clusters, step 9 is switched on.
- «Core»: otherwise. The course sits in ordinary exits → the main one is Г2, step 5.
- N1 (11 days) — a description only.

**Cost.** Code and tests 1 h; run 10 min; report 30 min. No engine beyond step 1.

**Output.** The table `exits` (line × month × exit kind), the number for step 7 (the largest move against the position is the basis of the working stop), a Chronicle entry.

### Step 3. Race of volatility estimators (Г4)

**Question.** Which causal estimate better predicts the coin's range over the duration of a trade?

**Why NATR is in question.** The formula (`src/breakout/data.rs:340-382`): the mean true range of 30 minute candles divided by the price. Weaknesses: 30 observations; it looks backward; the approach to the level itself inflates the estimate before the signal; it does not know the time of day; for illiquid coins the range of a minute candle is inflated by the price step.

**What we predict.** The range over the next H minutes after the moment t: (maximum − minimum) / price. The main H = 60 (the window of the breakout label, the trade length of base B is 0,1–1,4 h), the additional H = 20 (`tt=20` for the short).

**Moments.** (а) All signals of the approach table (SEL, c539); (б) a control — 20 random minutes per coin per day (the seed is in the protocol), January–24.11, so that the conclusion does not depend on the selection of signals.

**Candidates (the list is closed before the run, 12).**

| № | Estimator | In the engine |
|---|---|---|
| 1–4 | NATR over 5 / 15 / 30 / 60 minutes | yes, codes 1–4 |
| 5–8 | Realized volatility over 5 / 15 / 30 / 60 minutes | yes, codes 5–8 |
| 9 | Smoothed true range (half-life 30 minutes) | no |
| 10 | Estimate from the candle range (Garman–Klass), 60 minutes | no |
| 11 | Jump-free estimate (bipower), 60 minutes | no |
| 12 | HAR: a log forecast from the volatility over an hour, a day and a week + a correction for the hour of day; the coefficients are shared by all coins, recomputed once a month on the past only | no |

One scale coefficient is fitted for each estimator on the past (an expanding window), so that information is compared, not scale. GARCH is not in the list: it needs a fit for each of the 539 coins, seasonality separately on minute data, and in the literature it loses to HAR when intraday data are available.

**Statistics.** The QLIKE loss: L = RR / F − ln(RR / F) − 1 (robust to noise in the range measure); alongside it — the squared error of the logarithms. The difference of the daily mean losses «NATR30 − candidate», a day-block bootstrap, FJ and SEL separately, Holm over 11.

**Descriptive (written before the run):** (1) the ratio of NATR30 at the moment of the signal to NATR30 30 minutes before it, versus random minutes — whether the approach inflates the estimate; (2) the forecast error by hour of day; (3) the error by thirds of the coin's turnover.

**Decision rule.**
- The winner is the candidate with the largest reduction of the loss with a lower bound > 0 after Holm **in both halves**.
- A winner among codes 1–8 → there is no new code.
- A new estimator (№ 9–12) is taken only if it beats the best of codes 1–8 by ≥ 5 % of the loss with a lower bound > 0 in both halves; then — a task for the source code with a gate.
- No one beats NATR30 → the unit stays NATR30, Г4 is refuted.

**Method check before reading.** The Python NATR formula is checked against the engine at 100 random moments (a match with `natr_bp` of the approach table).

**Cost.** Code 1,5 h; run ≈ 30–60 min (an estimate: 539 coins × 328 days × 1 440 minutes = 254 M minute candles, vectorized per coin); report 30 min. The engine is not needed. **Trials on profit — 0.**

### Step 4. Cleaning features and labels (Г5)

**4а. Causality.**
- `IMP`, `FLOW`, `COUP_15m / 1h / 4h / 24h` — the rank of the row among all trades of the base over the whole window (`tk634_run.py:117-119`). Action: the status «with look-ahead» in `ml_features.json`, exclusion from filters and training. A recomputation with a causal rank (among rows with an earlier signal, at least 500 rows) — only if the components survive 4б.
- The thresholds of the quantile filters (`thr674.json`: TPM60, CN60, ZV6, N24, SHARP) were computed over the whole SEL — the note «found on this data» («найдено на этих данных»).
- A common look-ahead test for all families: a feature is recomputed on data truncated at the moment of the signal, for 2 000 random rows; any discrepancy means look-ahead. Python families — fully; Rust families — on 5 coin-days.

**4б. Copies.** Spearman correlation on a random 200 000 rows of the approach table (SEL, c539, the seed is in the protocol); hierarchical clustering, average linkage; the threshold |ρ| ≥ 0,7 (before the run). A cluster's representative is the feature with the largest coverage, on a tie — the one with the shortest window. My estimate from the descriptions (not a measurement): copies ≈ 140 — flow and tape 79, correlations and betas to BTC / ETH ≈ 30, turnover 7, empty minutes 6, breakout history 17.

**4в. Labels.** `y` (a move of 1 % of price) versus `y_n` (a move of 1 NATR): the share of `y = 1` by thirds of V, the agreement of the labels. The main label of all further checks is `y_n` (one variant, no selection); if step 3 changes the unit — the label is recomputed by the function `sigfeat_lib.outcome` with X = 1·V. `bk20 / 40 / 60 / 30` (sit on `y`): in one cluster with `ok10_*` → removed; otherwise recomputed on `y_n`.

**4г. A coin's breakout history (17 features).** Does a coin have a memory of outcomes?
- Events — closed crossings of a level by coin and side (`tk625_events.py`), the outcome «success / no».
- Null hypothesis: the outcome does not depend on the previous outcome of the same coin (the rows of the transition matrix are equal).
- Statistic: the pooled Mantel–Haenszel odds ratio over «coin × month» strata (the strata remove the difference of base rates between coins and the drift over time, which fake memory) + 10 000 permutations within a stratum.
- Separately: the spread of success shares between coins versus the binomial one (beta-binomial overdispersion).
- Rule: the lower bound of the odds ratio > 1 → there is memory; the family is replaced by one feature — a share shrunk toward the market one: p̂ = (k + m·p₀)/(n + m), where p₀ is the market share over the same window, m is from past data. Otherwise the family is removed entirely.

**4д. Open interest and long / short (10 features).** Coverage 0,3–0,5 → the status «no data» until a backfill. The backfill is a separate task, only if the hypothesis about positions behind the level is taken up (section 9).

**4е. Time features.** `t_hour`, `t_wday`, `t_to_fund_min`, sessions are computed (`tk671_time.py`) but not entered in the list — enter them.

**Cost.** 4а 1,5 h; 4б 40 min; 4в 30 min; 4г 1 h; total ≈ 3,5–4 h. The engine is not needed. Trials on profit — 0.

**Output.** `ml_features.json` with statuses (in use / copy № … / with look-ahead / no data / removed), a table of clusters in the DB.

### Step 5. Mixed units and new features (Г2)

**The main check — linearity in volatility.**

Model: the result of a trade = α·V − β + noise. By the code (п. 1.2) the trade's win is set in NATR, the loss and the costs in percent, so α > 0, β > 0 and a threshold V\* = β / α are expected.

**Data.** The trades of the anchor s4 and the 9 members of B (a family without selection), S1 / S2 / L401 separately (selected on SEL — their SEL is «in-sample», FJ and N1 are clean). V is NATR over 30 minutes on the closed minute before the signal, the engine's formula, from candles (it is not in the trade file).

**What we compute.**
1. The slope α within a day: a regression of the trade result on V with a constant for each day (coins of the same day are compared — thousands of comparisons; the two regime changes do not enter the estimate).
2. The mechanism separately: the slope of the average win on V and the slope of the average loss on V. Expectation: the win grows, the loss does not.
3. Forecast of months: α and β are estimated on FJ; from the V of the trades of each other period (January, July, August, September, October, 1–13.11, 14–24.11) the predicted $ per trade is computed and compared with the actual. The same in the reverse direction (an estimate on SEL → a forecast of the FJ months).
4. The threshold V\* and the share of trades below the threshold by month.

**Statistics.** The interval of α — a day-block bootstrap; FJ and SEL separately. The «forecast / actual» table over 7 periods — descriptive (7 points).

**Decision rule for Г2.**
- Confirmed: the lower bound of α > 0 on FJ **and** on SEL, for the family without selection; the sign of the deviation of the monthly $ per trade from the mean is predicted correctly in ≥ 6 periods of 7.
- Refuted: the interval of α covers 0 in at least one half. Then we do not convert distances into volatility units, the «regime» remains unexplained, step 9 is the only layer.
- In between: α > 0 in both halves, the month forecast < 6 of 7 → the unit conversion is done (step 7), the regime separately (step 9).

**The second family — new features (5, Holm over 6 together with V).**

| № | Feature | Source | Why |
|---|---|---|---|
| F1 | V at entry | candles | Г2, see above |
| F2 | Price step / V | the step — as in the engine (`tick.rs:2732`), from the tick store | the owner's research: the fast trend survived on contracts with a large step; a possible cause of the turnover effect in S1 |
| F3 | Hour of day (6 four-hour baskets) | ready (`t_hour`) | seasonality of the range and of breakout success |
| F4 | Turnover relative to the same hour of day over 20 days | candles | a replacement for `vsurge` without a seasonal error |
| F5 | Volume traded in the band of the level ± `tau` over `l_days` | candles (a minute's volume — at its mean price; an approximation) | «consolidation» as one number instead of the thresholds `fk / fm / fb` |
| F6 | The share of jumps in the approach: 1 − (the jump-free estimate / the realized one) over 60 minutes | candles | «a smooth or a sharp approach» without thresholds |

We do not take: `vr15`, `vr60`, `volratio` — already checked in T6, did not pass; spread — no data; open interest — coverage; funding — passed for B, but sizing by it is refuted. The coin's turnover (passed for S1) is a control: F2 must hold within a third by turnover.

**Outcomes.** (О1) the trade result of the family without selection — FJ (finding) → SEL (repeat); (О2) the label `y_n` on all SEL approaches (halves wa and wb + wc).

**Statistics of the second family.** Thirds within a day (the rank among the day's signals; the boundaries are not selected on any period); the difference «top − bottom third» in $ per trade; a day-block bootstrap; Holm over 6; the sign must repeat on the second half. For F3 — the spread between baskets, the null is a permutation of baskets between signals of the same day.

**Admission to step 8.** No more than three features, only as a continuous function (a scale of distance or size), not as a threshold.

**Cost.** F1 and the mechanism 1,5 h; F2–F6 2 h; run 20 min; report 30 min. The engine is not needed. We do not build the approach table for FJ: О2 is computed on SEL, where it exists.

**Limitation.** S2 and L401 have `natr_min=0.6` — the range of V is truncated from below; the slope is estimated within the truncated range, for the anchor and B — from 0,4.

### Step 6. Conditionality of the map (Г3)

**Question.** Does the influence of an axis, measured on the anchor, transfer to another background?

**What exists.** The tables `infl_*` in `/data/chron/chron.sqlite` (TK-689 / TK-693): the effects of the axes of levels 1–2 and the interactions of order k (inclusion–exclusion, a bootstrap with 5-day blocks, 20 000 repeats, seed 674). Levels 3–4 are not computed as of 23.11. For each cell in the Chronicle: Σ $, trades, Sharpe, drawdown, re-high, exit counters, the daily series over SEL.

**What we compute that is new.**
1. Finishing levels 3–4: `bash tools/p42/archive/tk689_update.sh --levels 3,4` (2 cores, 8 GB, no engine; the duration — by a measurement at level 3).
2. **An out-of-sample additivity check:** the model «anchor + the sum of single effects + pairwise corrections» is trained on cells of levels 1–2 and predicts Σ $ of cells of levels 3–4. The measure is the R² of the prediction.
3. **Rank transfer:** for each axis — the ranks of its values under different backgrounds (the other active axes of the cell); the mean Spearman correlation between the backgrounds, ρ_ось.
4. **The stop as a background:** the effects of the other axes at `s` ≤ 2 % versus `s` ≥ 4 % (the «stop × axis» pairs are in the map: `s` ∈ {1; 1,5; 2; 3; 4; 5}).
5. A repeat on FJ for the short pool A (361 509 cells; caveat: the pool is cut by the condition Σ > 1 $ on SEL).

**Statistics.** The intervals of R² and ρ — a block bootstrap by days on the daily series of a random sample of 20 000 cells per level (the seed is in the protocol). Noise — by the ready rule of TK-689 (the null of random dropping of trades).

**Decision rule.**
- Out-of-sample R² < 0,5 **or** the mean ρ_ось < 0,5 → the map is conditional: the selection «best cell on the base» as a method is invalid, step 8 is mandatory in full.
- Otherwise the map is additive near the anchor: step 8 is cut down to a rebuild around the new base.
- In both cases the output is a list of axes by full influence (single + interactions): the top 6–8 go to step 8; the axes of the «nothing» group are fixed (`n_tp`, `tpk` are already so).

**Limitation.** All 2,1 M cells lie in the neighbourhood of the anchor (a difference of ≤ 4 keys). Far regions — other `e`, `rf`, `tt`, `d` at the same time — are covered by nothing; step 6 is silent about them, only step 8 closes them.

**Cost.** The additional run — by measurement; the summary code 1,5 h; the run ≈ 30 min; the report 30 min.

---

## 5. Stages B–D — the engine

### Step 7. New base

**Input.** Step 2 (R:R, the move against the position), step 3 (the unit of V), step 5 (α, β, V\*), step 6 (the influencing axes).

**Engine code (only if Г2 is confirmed or «in between»).** Currently the engine has in volatility units a stop (`sn`, `vf`) and an entry zone (`ev / ea / el / eh`); it has no exit on return, no cancellation of an exit by time, no level tolerance, no retreat (`params.rs:693, 695, 734-735`). Two exit keys are written: the return depth and the cancellation depth as k·V. They do not change the signal pass. `tau` and `d` are not touched: they change the levels themselves — this is an axis of step 8. Requirements: integer arithmetic as in `sn`; tests in `<модуль>/tests.rs`; a «byte for byte» gate with the keys switched off on g1.

**Short variants (the list is closed before the run).**

| № | Variant | Numbers tuned |
|---|---|---|
| V0 | the anchor s4 as is (control) | 0 |
| V1 | conversion «by the mean»: return, entry zone, cancellation, stop = the former percent / the mean V of the base trades; the stop cap of 4 % stays (В-171) | 0 |
| V2 | V1 + a working stop k·V; k — from the distribution of the move against the position (step 2), one number | 1 |
| V3 | V1 + a lower bound of the coin's volatility = V\* (step 5), one number | 1 |
| V4 | V2 + V3 | 2 |
| V5 | V4 in the winner unit of step 3 (if it is not NATR30) | 2 |

The numbers V2–V4 are taken on FJ and checked on SEL; then taken on SEL and checked on FJ. In total ≤ 9 short runs. Long — the same variants from the anchor s3.

**Metrics (main, before the run).** M1 — months with Σ > 0 out of 10 (February–November); M2 — the spread of the monthly $ per trade, σ / |mean|; M3 — the slope α of the result on V (expected to be smaller than for V0); the largest loss per trade. Alongside — the full set of п. 3.4.

**Statistics.** The paired daily difference «variant − V0» on the confirmation half; a block bootstrap by days. There is no ranking by Sharpe: the expected noise maximum from 6 variants over 136 days ≈ 3,1 (model).

**Decision rule.** A variant becomes the base if on the confirmation half **in both directions**: the lower bound of the Σ difference ≥ −10 % of Σ of V0 on this half; M2 is lower than that of V0 (one-sided bootstrap, Holm over the variants); the largest loss per trade ≤ 10 $. Several passed → the simplest (fewer changed keys). None passed → the base stays the same, the entry «did not help», step 8 goes in the old units.

**Cost.** Code of keys 3–4 h, tests and gate ≈ 1 h (estimates). Runs: a measurement on m02 (В-213), then the decision; changing the entry zone changes the signal pass — each variant with its own pass.

### Step 8. Joint search instead of pairs / triples / quadruples

The conditions of the critic of TK-711 (V1–V6, `docs/plan/turbo-stack.md` in the branch `bb/tk-711-turbo-research-stack-v1-thr_y2qsrvnrz8`) are taken as they are.

**Space.** 6–8 axes from step 6 and up to three features from step 5; the ranges — before the run (the bounds of the engine-key check and the rules of practitioners); the other keys are frozen on the base of step 7.

**Point plan (closed before the run).** A Sobol set over the whole volume + points along the axes (±δ) + 256 Sobol points in a box ±δ around the candidate (V4). The anchor set for evaluating the procedure — S = 4 096 points (V1); if the cost is above the allowed one, the critic reduces S before the run. All points are computed by the engine exactly; the surrogate only orders (V3). There is no Sobol sampling code in the repository — it is written.

**Selection procedure (written in full before the run).** A smooth surface (single and pair terms) on the exact results on the training days → the candidate = the point with the largest lower bound of the smoothed Sharpe in the region where ≥ ⅔ of the neighbours ±δ have the same sign of Σ $. One line is traded — the centre of the plateau; the expectation — the mean of the neighbours.

**Check.**
- Nested: 10 groups of days, 2 per test, 45 splits, purge and ban of 1 day; in each training part the selection procedure is repeated in full (V1). The set of points is fixed and the daily series are saved — repeating the procedure does not require the engine.
- The probability of overfitting of the procedure (PBO) — the share of splits where the chosen point on the test is not above the middle of the anchor set; threshold 0,2. CSCV exists: `tools/p42/archive/tk718_pool.py:247`.
- Counter: N — every evaluated point, including the anchor ones and the neighbours; next to it N by clusters; the Sharpe discount (DSR) by N (`.claude/skills/alpha-research/scripts/selection_bias.py`). For claims on SEL, N includes the earlier 2,1 M cells.
- Plateau: ≥ ⅔ of the neighbours hold on FJ and ≥ ½ on SEL (rule C2 of PS-1037).

**Decision rule.** PBO ≤ 0,2, the plateau is met, the lower bound of the mean daily $ on the test parts > 0 → the candidate is frozen (sha256) and goes to step 10. Otherwise the conclusion «в этом семействе края нет» is a legitimate outcome, the owner decides the direction.

**Cost.** Not estimated before a measurement: cost = S × windows × seconds per point-window; the measurement — 8 points × 1 month. Without the cell store and the run server of TK-711 (branches F0, F1 are not merged) the cost of a point is higher.

### Step 9. Regime

Done in one of two forms, by the outcomes of steps 2 and 5. **28.11: both dropped out** (Г2 refuted, the stops are not in clusters) — the regime is searched for by step 9в.

**9а. Г2 is confirmed.** The regime layer is continuous: a lower bound of volatility V\* or a size ∝ max(0, α·V − β). There are no thresholds beyond the cost break-even. It is checked inside step 7 (V3) and in step 10.

**9б. Stops come in clusters (step 2).** A sequential check of the family's daily result: the cumulative sum S_t = max(0, S_{t−1} + (μ₀ − x_t)/σ₀ − k), an alarm at S_t > h; μ₀, σ₀ — from FJ; h is calibrated by a block bootstrap by days of FJ (10 000 paths) for a false alarm ≤ 5 % per 60 days. The delay of detecting a drop of the mean to zero — from the same bootstrap; by the formula for independent days ≈ 37 days for S1 (model: mean 8,25 $, σ 20,12 $, error 5 %, power 0,8). The available share of the regime — 1 − delay / regime length; the regime length from two shifts — an interval, not a number.

**9в. Baskets of similar coins within one regime (В-190, owner 28.11).** The owner's words — the card В-190 («…месяцы брать те же но форвард тесты делать на разных баскетах с одинаковыми характеристиками/режимами»; «как продажа кондиционеров»; «минимум сделок снижаем до 10»).
1. **Baskets by the coin's properties, not by the result:** NATR, turnover, price tick / V (F2), the frequency of realized breakouts (how many approaches to the level ended with a move ≥ 1 V) — all from the past, before the trade. The number of baskets and the bounds — before the run.
2. **Inside a basket** the filters are tightened (NATR, volume, the axes of step 6, F1, F3) down to ≥ 10 trades; the measure — what cuts the noise: the share of positive days, the spread of the daily $, Σ $, R:R, the loss per stop.
3. **Check** — on twins with the same properties **in the same months**; a split by time is not used at the search stage. The critic's amendments (28.11): ≥ 100 random splits of the coins of a type into a «basket» and a «twin», the selection procedure is repeated on each, PBO — over the coin splits; the null «the same filter, random coins, the same days» (otherwise the edge is the days, not the basket); the correlation of the daily series is printed. «One regime» — by a rule without the P&L of the lines: FJ and SEL are two separate regimes, the search is inside each. A fit to time is judged only by the transfer (step 10).
   One main measure ($ per trade or Σ $ of the twins, pooled over all baskets of the type; a block bootstrap by days); the null — a random subset of the same size from the same basket on the same days; the smallest distinguishable effect — before the run (≈ 250 trades in total for 0,5 $, model σ ≈ 4 $). «≥ 10 trades» is the lower threshold of a single basket; the decision — only by the sum of baskets. The other measures — descriptive.
   The base — the anchor s4 / B with the note «found on this data» (not S1); descriptively — the twin from h775 without c539. The filters — «by the trade list» (an approximation, one to be checked with the engine) and «engine axes». The combinations of filters are computed directly and go to the counter; into the budget — the row 9в, judged by the procedure (PBO) and DSR over the full N.
4. **Regime.** To describe on which days the basket has an edge, by the data at the moment of entry; a placebo of random features and the expected share of false findings (one shift is «explained» by 92–98 % of random features, п. 1.5); the rule is frozen before the transfer and is judged only by it.
5. **Transfer** to other periods and coins — a check of the regime rule (step 10): N1 and January (deferred, the note «первые 2 суток»), the history before 2026 — **the owner's word is needed before reading the results of 9в**, forward from 25.11 — the last check before money.

The cost — by measurement after the protocol (estimate: protocol 40 min, critic 40 min; a run on the ready trades of the anchor without the engine — hours, with the engine — by measurement).

**Limitation.** In the year 2026 there are two shifts: the rule 9б cannot be checked there. It is frozen blind and judged in step 10.

Not done: tuning the settings to the last weeks (ranks do not persist, TK-717); regime features found on one shift (placebo); a model of market regimes (HMM) on 11 months.

### Step 10. Clean check

**History before 2026.** П-42 did not open it (0 Chronicle entries). Minute candles exist since 2020; there are no exchange trades — a backfill is needed. The volume of 2025 ≈ 60–65 GB (an estimate from TK-695: ≈ 26 GB for January–May 2026); on srv ≈ 136 GiB are free (as of 23.11). The coin set — the rule c539 applied to the coins traded then.

**The owner's word is needed:** on 25.11 it was «2025 пока нат».

**Pre-registration before the backfill.** A frozen candidate (binary, keys, costs), one run. Rules:
- Σ > 0 and the lower bound of the 95 % bootstrap (a block of 21 days) > 0 → «holds outside the history»;
- Σ ≤ 0 → the candidate is removed;
- in between → the forward decides.

**What else is judged on 2025 (one protocol line each).** The Г2 model: does V predict the monthly $ per trade — 12 new monthly points instead of 7. The regime rule 9б: false alarms and delay.

**Forward from 25.11** — reading «through yesterday» (В-185). A sequential rule: an e-process, H0 — the mean is 0, H1 — the out-of-sample estimate; «works» («работает») at e ≥ 20; the stop — q99 by bootstrap.

**Cost.** The backfill and a run of one month — by measurement (В-213), then the decision about the year.

### Step 11. Stress and execution

| Check | Rule |
|---|---|
| Costs ×2 | Σ > 0 |
| Slippage 0,10 and 0,15 $ per leg at a stake of 500 $ (instead of 0,05 $) | Σ > 0 at 0,10 $ |
| Bybit prices instead of Binance: the share of trades on coins without Bybit; the entry and exit price against Bybit trades ±1 s | the harmful deviation < half of the edge per trade; coins without Bybit < 30 % of Σ |
| Without the best episodes: Σ without 1 and without 2 best weeks | Σ > 0 without two |
| The «no level» null: the same trades with a shifted entry time within coin-days, 100 repeats | line − null: the lower bound > 0 |
| Concentration: the share of Σ in the 5 best days against the base | not above the base by more than a third |

A delay of 1–2 bars is not counted (В-168). Then incubation: forward dates only; money — only by the owner's word.

---

## 6. Trial budget

| Step | Trials on profit | Family and correction |
|---|---|---|
| 1 | 0 (reconciliation) | — |
| 2 | 0 (description) + 2 tests of the randomness of stops | Holm 2 |
| 3 | 0 (the forecast of the range is judged) | Holm 11 by losses |
| 4 | 0 | 1 test of the memory of outcomes |
| 5 | 6 features × 2 outcomes | Holm 6 per outcome; a repeat on the second half is mandatory |
| 6 | 0 new (ready cells) | 2 measures with intervals |
| 7 | ≤ 9 runs per side | paired differences, Holm over the variants; the noise of the maximum ≈ 3,1 Sharpe (model) |
| 8 | S + 2d + 256 points (S ≤ 4 096) | PBO of the procedure, DSR over the full N |
| 9в | baskets × a grid of filters × coin splits (hundreds and more) | PBO over ≥ 100 coin splits, DSR over the full N (for SEL — with the earlier 2,1 M cells) |
| 10 | 1 | once, by pre-registration |

Actually read at stage A beyond the rows above (the critic, 28.11): the first run of 1д; the test for errors of step 6 + the change of the measure + the symmetric re-check; 24 losses of step 3; 13 trials of step 5; the trials of TK-676 enter the counter of step 7.

By the research, two years of data hold ≈ 7 independent configurations, five years — ≈ 45. We have 328 days, a budget of ≈ 2–3. Stages A and B spend no more than 9 runs per side; step 8 exceeds the budget and is therefore judged not by the best cell but by the procedure and the history before 2026.

---

## 7. Order, executors, deadlines

**Dependencies.** 1 → 2; 1 → 5 (SEL and N1 trades); 3 → 5 (the unit of V); 4 and 6 are independent. Step 7 waits for 2, 3, 5, 6. Step 8 waits for 6 and 7. Step 9 — by the outcomes of 2 and 5. Step 10 — the owner's word and a candidate. Step 11 — after 10.

**Stage A, from the owner's «да» (estimates, not a measurement).**

| What | Who | Time |
|---|---|---|
| The protocol of stage A (6 sections, pre-registration) | coordinator | 40 min |
| Protocol critic + fixes | critic | 40 + 20 min |
| Steps 1 → 2 → 6 | executor 1 | 1 h 40 + 1 h 40 + 3 h |
| Steps 3 → 5 | executor 2 | 3 h + 4 h |
| Step 4 | executor 3 | 4 h |
| Check and verdicts | verifier | 1 h |
| **Total stage A** | | **≈ 9–10 h** |

Roles and models — `.claude/skills/poteto-mode/references/models.md`. Tasks — starting with TK-726 (the last existing one — TK-725).

**Stage B.** Code of keys 4–5 h, runs — by measurement.

**Stages C and D.** I do not name deadlines: the cost of a point and of the backfill is not measured.

---

## 8. Program outcomes

| What stage A will show | What we do |
|---|---|
| Step 1 found an error of the window or of the coin set | we fix it; N1 and January are re-read; the rest continues |
| Г2 confirmed | step 7 with the conversion of units; regime — the lower bound of V (9а) |
| Г2 refuted, Г1 «tail» with random stops | no regime; step 7 without the conversion of units, with a working stop |
| Г2 refuted, stops in clusters | step 9б; check only on the history before 2026 |
| Г3: the map is conditional | step 8 in full |
| Г3: the map is additive | step 8 cut down to a rebuild around the new base |
| **28.11 — the fact:** Г2 refuted, «core», stops are random, the map is additive | 9а and 9б removed; step 9в (baskets, В-190) before steps 7–8; step 8 cut down |
| Step 9в: the edge exists on a basket and holds on the twin in the same months | the regime rule → step 10 (recognising the season on other periods) |
| Step 9в: it does not hold on the twin | the basket's edge is a fit to the coins; the direction — the owner |
| Step 8: PBO > 0,2 or no plateau | «there is no edge in this family»; the direction — the owner |
| Step 10: the candidate does not hold on the history before 2026 | removed |

---

## 9. What we do not do and open questions

**We do not do.**
- New triples and quadruples on the old base; a recomputation of the 2,1 M cells.
- Tuning the settings to the last weeks (TK-717).
- GARCH; a model of market regimes (HMM) on 11 months; Hurst (biased on short windows); VPIN as a separate feature (it repeats volume and volatility); entropy, wavelets, fractals.
- A bet on the base B as the main one (0,56 $ per day on FJ; the goal ×10, В-185, is not delivered). Its forward runs in the background as a control.

**Open.**
1. The history before 2026 — the owner's word is needed (step 10).
2. Positions and liquidations behind the level — the breakout mechanism by the research; there is no data (the liquidation stream — the collectors are on hold, В-166; open interest — coverage 0,3–0,5). It is not in the plan until a decision about the data.
3. Long: there are no daily series of the pool for SEL and N1 (only Σ and the number of trades) — step 6 for long is computed on SEL from the Chronicle series, without a repeat on FJ.
4. A contradiction in the cards about `bookDepth` for January–June (TK-700 writes «backfilled», TK-718 — «no data») — to be checked before any use of the order book.
5. The condition V7 of the critic of TK-711 is not spelled out in the text — to be clarified with the critic before step 8.

---

## 10. Corrections to what was said in the chat on 27.11

1. «17 features of the breakout history sit on the label of 1 %» — **wrong**. `ok10_*`, `xok10_*`, `ok05_d14` are computed in NATR; only `bk20 / 40 / 60 / 30` sit on the label of 1 %.
2. «The label must be converted into volatility units» — the label `y_n` (1 NATR) **already exists**; it needs to be made the main one.
3. «There is no trendiness feature» — it is not in the list of 362, but `vr15` and `vr60` **were checked** in TK-718 T6 and did not pass. They are removed from the new features.
4. «There is not a single time feature» — it is not in the list of 362, but `t_hour`, `t_wday`, `t_to_fund_min` **are computed** (`tk671_time.py`).
5. «One stop = 40 trades, the shortfall of 14–24.11 = 7–8 stops» — remains a model. A clarification by keys: the working loss limiter of S1 is the return of 0,2 % and 20 minutes, the 4 % stop is the emergency one. Therefore the main hypothesis is now Г2 (mixed units), Г1 is the second.

Confirmed: the aggregate ranks `IMP`, `FLOW`, `COUP_*` are computed with look-ahead.

---

## Related documents

- The owner's research — `docs/archive/findings/breakout-regime-research-2026-11-27.md`.
- The overfitting diagnosis (TK-718) — `docs/archive/findings/p42-overfit-diagnosis-2026-11-27.md`.
- Regimes, a fresh look — `docs/findings/p42-regime-fresh-look-2026-11-27.md`.
- The critic of the base-B plan — `docs/archive/research/reviews/p42-plan-critic-2026-11-27.md`; the plan B — `docs/archive/plan/p42-protocol-plan-2026-11-27.md` (the forward of B stays as a control).
- The stop from volatility (TK-676) — `docs/archive/findings/p42-vol-stop-2026-11-22.md`.
- Handoff — `docs/plan/coord-handoff.md`.
