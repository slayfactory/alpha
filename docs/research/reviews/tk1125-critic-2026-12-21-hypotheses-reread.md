# TK-1125 critic: re-validation of the hypotheses after the retune (В-349 step 2), 21.12.2026

Owner words: В-349 «и вконце перевалидируй гипотезы критиком есть наитие что у страты потенциал» · «последняя задача в конце - обновить сделки на сайте» · «Нужно прям доебаться я не хочу опять напороться на синтетическое говно без обоснований которое выкидывает сделки» · «не мы пока считаем по месяцам. с обнулением» · «я думаю что не нужно переписывать логику бектестера но нужно помечать сделки которые привели к маржин колу».

Object: master @ 69419c4ea — `kb/task/TK-1125/retune/README.md` runs C – J, `result/run-{e,f,g,h,i,j}/`, `result/run-i/ddm/`, `result/run-j/{book.tsv,ddm/}`, `result/tune-s2/sensitivity.tsv`, `drops-ctrl/`, the code-drop audit `tk1125-turbo-critic-2026-12-20-code-drop-audit.md`, the hypothesis bank (`chron.py hyp list`, 11 rows tied to TK-1125), Chronicle L-1040 … L-1053. The NATR study (branch `t3/tk1125-vol-cut` @ 1cc2b8473, L-1053) is read as PENDING (under verification). Tune months only: Oct 1 – 31, Nov 1 – 30, Dec 1 – 18 2026; Feb – Jul NOT read.

Scope vs owner words: his order is «перевалидируй гипотезы критиком» + «обновить сделки на сайте» + no unfounded synthetic drop of trades; this record covers (1) every bank row and every retune lever / drop condition TK-1125 touches, (2) the book for the site, (3) the labels the site must carry; nothing was run, no code, card or Chronicle entry changed; one new count was made from stored files (the refusal counters of the two candidate books, `result/run-j/book.tsv`) and one code read (position ids, below).
Speed first: n/a — read only; one awk over the 398-row `book.tsv`, one Python pass over the 744 + 422 labelled positions, greps in `src/wickentry/retune/{driver,margin}.rs`; no engine, no lock.
Drop basis: 7 conditions, 0 checked as detectors, 7 only label (F3, G2, E2, H2, A3, D7, D4 in § 1c; this record proposes no bar); every condition below that removes trades is stated with its owner (his / ours), whether it was checked as a detector of its notion, and the count it removes on its own denominator (В-350); a condition «ours, not checked» may only label, never reject.
False positive: 3 of my claims could be wrong — F1 rests on a code read plus 286 / 153 month-spanning positions, not on a rerun after a fix; «E2 supported» uses stage-1 means over 8 192 random R2 cells, not the 2 candidate books; «D7 contradicted» uses 4-phase sums of class (ii) (+806 $ / +1 792 $), with a 1.5 – 2.7 × larger month drawdown on the open set.
False negative: not checked — 12 silent audit rows (B1, B5, D1, D2, G1, G5, H5, H6, R4, D8 status 2, F1 / F2 per reason); Feb – Jul (0 months read); the NATR study (pending verification); the B labels after the F1 fix; open windows and N = 20 twins for run J's books.

Verdict: **FIX before the site** — one code defect in the isolated-margin labels (F1 below); the book choice and the drawdown numbers stand.

## 0. Finding F1 — the isolated-margin «position» merges lots of different months (code, measured)

- `driver.rs:629` numbers positions with `cp.pseq`, and `CoinCp` is created anew per coin job (`run_coin_job`, `driver.rs:726`, `pseq: 0`), which runs once per calendar block (`run_context` per `bi`, `driver.rs:1396`). `margin.rs:217-219` groups lots by `(coin, pos)` over ALL blocks of a (cell, phase). So position 1 of LYNUSDT in October and position 1 of LYNUSDT in December are one «position».
- Measured in `result/run-j/ddm/margin-positions-*.tsv`: **286 of 744** labelled positions of run I's best (edge:0) and **153 of 422** of run H's best (edge:32) open in one month and close in another; durations up to 1 804 h (LYNUSDT long, «2026-10-01 13:32 → 2026-12-15 18:12», 12 lots). The engine cannot hold a lot that long: no stop, no time-out, but the tape slice ends 660 s after a window piece of ≤ 2 h (audit X1, D2).
- Effect: the B2 / B3 / B5 / B10 counts and the per-month «with them at liquidation» table are wrong by an unknown amount (B2: 6 of 24 edge:0 labels and 3 of 17 edge:32 labels are such merged positions; their backtest net −23 147 $ of −73 332 $ labelled for edge:0). README reading (3) «it cuts recoveries (AGTUSDT short … held to 11.11 / 6.12, the position came back)» rests on this artefact.
- NOT affected: the cross-margin label A (portfolio series of lots), the marked drawdown (same series), the «beyond −50 / −100 %» counts (per-window `push_mae` in `account`).
- Fix: key positions by `(block, coin, pos)` or carry one `pseq` per (cell, phase, coin) across blocks; a test with the same coin in two blocks; re-run the marks pass (95 s). Until then the B counts are «не посчитано».

## 1. Hypotheses and drop conditions against the tune months

### 1a. Bank rows tied to TK-1125 (11 rows; `chron.py hyp list`)

| row | what | retune evidence | label |
|---|---|---|---|
| H-454 … H-459 (C1s, C2s, C3s, C4s, C8s, C8qs) | skip / keep by the 1 – 30-min price move (Y_W, ER_W, Qt_W) | none of runs C – J has a trend filter axis; the rows' verdict is L-1030 on PS-1428 (other months, other base) | **не посчитано** (6) |
| H-460, H-461 (K1, K2 Kalman drift / displacement filters) | skip while the Kalman centre drifts / price sits far | not run; the retune's K2 is the exit-memory factor, a different object — do not read run H's K2 result as H-461 | **не посчитано** (2) |
| H-462 … H-464 (FS1 – FS3) | size up in flat + spike context | the retune books are one size (500 $ a lot); not run | **не посчитано** (3) |

Bank: 0 supported, 0 contradicted, 11 «не посчитано». The retune never touched the bank rows; their status stays «не ясно». Next for them: run the C / K filters and FS sizing ON the chosen book (§ 2) over the same three months, then on the check months.

### 1b. Retune levers (unbanked, the retune's own hypotheses; tune S of the best of 45 145 base strings on the same 3 months — a direction, not a result)

| lever | tune evidence (numbers) | label |
|---|---|---|
| E11 — arm only after ≥ k known catalogue wicks (our formula for his «wick») | stage-1 R2 mean S by k 0 / 1 / 2: 2.79 / −0.02 / −0.62; run F single axis E11 = 0: S 7.28 → 18.91 at the centre; run H: E11 = 1 at ≥ 3-day window is bit-equal to E11 = 0 in 120 of 120 pairs | **contradicted** (arming by known wicks adds nothing; about our formula, not about «a wick») |
| K2 — slow exit centre (f 0.125: memory 229 s) | run H median S by f 0.125 / 0.25 / 0.5 / 1: 23.8 / 22.4 / 17.5 / 17.1; run I: 0.06 → 14.21, 0.03 → 13.65; but end-of-tape exits 3.3 – 4.4 % of fills, 12 – 16 % of |net| at 0.125 vs 0.7 – 0.9 % and 6 % at 0.25 | **supported on tune S**, with a cost: the gain partly sits in longer holds (labels (d), (h)) |
| E6 — ladder scale | S on D0 by 0.1 / 0.15 / 0.2 / 0.25 / 0.5 / 0.75: 22.95 / 37.14 / 37.80 / 41.85 / 29.01 / 12.97; S_own (own peak open) 0.25: 52.31 vs 0.5: 58.02; net +36 % for peak open +60 % from 0.5 to 0.25 | **supported on D0, contradicted per exposure** (smaller E6 = more money at risk, not more per unit) |
| E1 — burst window | run H median S 120 / 180 / 240 / 300 / 360 s: 23.8 / 20.1 / 20.1 / 19.8 / 17.4; run I 45 / 60 / 90 / 120: 19.06 / 22.66 / 30.48 / 29.01 | supported, interior at 90 – 120 s |
| K3, K4 | K3 1.5 / 2 / 2.5: 26.91 / 29.01 / 27.72; K4 1 200 / 1 800 / 3 600: 27.59 / 29.01 / 30.48 (3 600 rejected by (e), peak 1.35 × D0) | flat: no decision rests on them |
| E9 = top-N (his «топ 20», ours 25) | N 20 twins: S −0.71 (run H best) … −4.86 (run I best), order unchanged | supported weakly; N = 20 is his value and costs little on run H's best |
| NATR cut (his «отсечка волатильности»; PENDING verification) | L-1053: 0 of 44 NATR forms save money in the worst month in all 4 phases on any of 3 centres; «>0.5 %» −3.8 / −1.4 / +0.6 % of D0 per 30 d for run H best | **contradicted (pending)**: no NATR cut on top of the rank / top-N; read only after the verifier |
| owner's hunch «у страты потенциал» | run H best 40.8 / 31.0 / 23.4 % of D0 vs live controls 27.9 / 10.2 / 5.3 and 32.5 / 6.0 / 10.6; all 4 phases positive every month | **not contradicted on the tune months**; not a result: 0 check months read, 45 145 trials, one centre cluster |

### 1c. Conditions that still drop trades (В-350: owner / ours · detector-checked · count removed)

Counts for the two candidate books are new here (4 phases summed, `result/run-j/book.tsv` cols 64 – 85); the controls' from `drops-ctrl/`.

| condition | his or ours | checked as a detector | removes (denominator named) | money of the removed | label |
|---|---|---|---|---|---|
| **F3 1-s range gate** (E13, rg × σ of the previous 1-s range) | ours; his «норм» at 1.5 (audit F3), the books run **1.75** | no | controls at 1.5: **95.7 %** of print-holding selector seconds (18.31 M of 19.14 M); **both candidate books at 1.75: 98.15 %** (80.88 M of 82.40 M); leaves no armed second in 35 of 4 186 windows (0.8 %) | не посчитано (no counterfactual); stage-1 R2 mean S by rg 1 / 1.25 / 1.5 / 2 / 2.5 / 3: 0.81 / 2.12 / 0.65 / 0.25 / −0.10 / 0.55 — titrated as an axis, not re-crossed at K2 0.125 / E6 / E11 0 | **titrated, not a detector**: the largest silent removal; a second, not a trade |
| **G2 coin floor (R3: own 15 % quantile of past burst depths)** | ours, no owner word, no axis | no | live-r3: **54.9 %** of rung-seconds; open-window class (iv) (floor from 2 – 4 bursts) −1.30 … −1.46 % of D0 | не посчитано for the floor itself | **unfounded drop** — but NOT active in either candidate book (both R2) |
| **E2 2.5 % entry floor** (R2: a rung shallower than 2.5 % of price is not placed) | ours (axis E2) | no | **edge:0 53.0 %** (13.99 M) / **edge:32 37.3 %** (9.99 M) of rung-seconds with a print; live-r2 54.2 % | stage-1 R2 mean S by E2 none / 0.5 / 1 / 1.5 / 2 / 2.5 / 3 / 4 / 5: **−3.06** / −0.24 / 1.95 / 1.50 / 1.80 / 1.68 / 1.15 / 1.13 / 0.47 (η² 0.057, the strongest R2 axis) | **supported as an axis** (no floor loses), the level 1 – 2.5 is a plateau; not re-crossed at the H / I / J books |
| **H2 approach-share gate at the fill (R3)**, rung dead ≤ 2 h | ours (axis E3); the dead rung ours, no axis | no | live-r3: **31.9 %** of fill attempts (1 358 of 4 259), dead 5.24 M grid-seconds; **candidate books: 0 of 16 292 / 6 976 attempts** (R2) | не посчитано | **unfounded drop on R3; inactive in the candidates**. The R2 form F4 (mask, E3 0.275) removes 10.9 % of the seconds F3 leaves (166 281 of 1.52 M), 0.2 % of print-holding selector seconds; stage-1 R2 E3 0 / 0.15 / 0.2: 0.94 / −0.53 / 1.97 — titrated, noisy |
| **Catalogue wick (A3): depth ≥ 2 %, ≥ 5 ranges, NATR rank ≥ 0.90** | ours («48 definitions counted, 1 chosen before money») | no (audit 1 § 5: no check against his chart episodes) | **95.5 %** of candle candidates (90 106 of 94 392); the rank leg alone 74.7 % of those passing depth and ranges; coins 538 → 388 | не посчитано: acts before every axis (defines «known wick», the windows, the floor) | **unfounded, untested**; with E11 = 0 it now acts only through the windows (D1, D4, C1), not through arming |
| **D7 window selector** («top 20, ≥ 1 wick in 24 h» must arm ≥ 1 second) | 20 his, 24 h / 1 wick ours | no | **60.6 %** of tune armed windows (6 436 of 10 624) | run G / I class (ii): run H best **+806 $ in 422 positions** (4 phases, 70.8 % wr; kept 9 853 $ in 874), run I best +1 792 $ in 790; centres +9.0 … +9.3 % of D0, positive in all 3 months and 4 phases | **contradicted as a loss-remover**: it drops money-positive trades (weaker per trade: 1.9 vs 11.3 $ a position for run H best); with the open set the month drawdown is 1.5 – 2.7 × the kept one (run H best 22.0 vs 9.7 %) |
| D4 (≥ 6 known bursts) — for completeness | ours | no | 2 067 tune windows (class iii) | run H best +898 $ in 126 positions; centres −0.24 … −0.33 % | mixed: about zero; 2-known windows negative (−1.4 %, 15 – 18 positions: a label, not a rate) |

Count over § 1b + § 1c (the retune's own claims, 15 rows): supported 4 (K2 on tune S, E1, E2 as an axis, E9 weakly), contradicted 4 (E11 arming, E6 per exposure, D7 as a loss-remover, NATR cut — pending), «не посчитано» / unfounded-untested 5 (F3 as a detector, G2 R3 floor, H2 R3, A3, D4), flat 1 (K3 / K4), hunch not contradicted 1. With the 11 bank rows: **supported 4 · contradicted 4 · не посчитано 16** (+ 1 flat, 1 hunch).

## 2. The book for the site: run H's best (edge:32, E6 0.5) — recommended

| measure (tune months, median phase unless «worst») | run H best (edge:32, E6 0.5) | run I best (edge:0, E6 0.25) |
|---|---|---|
| % of D0 = 10 000 $, Oct / Nov / Dec 1 – 18 | 40.8 / 31.0 / 23.4 | 48.3 / 44.6 / 40.7 |
| % of own peak open (5 000 / 8 000 $) | **81.6 / 61.9 / 46.9**; S_own **58.02** | 60.4 / 55.7 / 50.9; S_own 52.31 |
| marked drawdown per month from 0, worst phase, % of D0 | **27.6 / 11.4 / 8.2** | 55.1 / 17.0 / 13.3 |
| same on own peak open | 55.1 / 22.8 / 16.5 | 68.9 / 21.3 / 16.6 |
| realised drawdown, worst phase | 12.3 / 6.6 / 7.4 | 24.3 / 14.4 / 12.9 |
| cross margin call, mmr 1 % and 2.5 % | 0 of 12 (month, phase) cells; lowest Oct equity 91.2 % of D0 | 0 of 12; lowest Oct equity 78.4 % |
| isolated labels B2 / B3 / B5 / B10, 4 phases (F1 artefact inside) | 17 / 34 / 116 / 422 of 3 496 | 24 / 51 / 221 / 744 of 6 228 |
| end-of-tape lots per phase; their net; share of |net| | 64; −1 325 $; **13 %** | 142; −3 664 $; 27 % |
| tape kept 3 600 / 21 600 s: lots still open; net change | 0 / 0; −28 / −85 $ | 0 / 0; −112 / −380 $ |
| net per 1 000 $ of mean open notional | 122 090 | 72 700 |
| N = 20 twin, S loss | −0.71 | −4.86 |
| E6 level vs the registered axis list (0.5 … 2) | on the list | below it, post hoc |

Mechanism: run I's extra money is extra exposure (+60 % peak open, +78 % positions for +36 % net); per unit at risk it is worse in 2 of 3 months, its October marked drawdown on D0 is 2.0 × and its forced-exit share 2 ×. Both books carry the same October tail: one IRYSUSDT short (23.10 23:10 GMT+4, −199.5 / −206 % of its notional at the worst print, exit −60 / −63 %).

Caveat that changes the decision: if the owner sizes on a fixed D0 = 10 000 $ and accepts a 55 % marked October drawdown (both books keep peak open ≤ D0, his «без плеча»), run I's best gives +7.5 / +13.6 / +17.3 pp a month more — that is a risk choice for him, not a research fork.

Not checked for either: Feb – Jul (no check month read), a ring / leave-one-month-out around either cell, open-window and twin runs for run J's books, slippage / funding / exchange liquidation fee.

## 3. What the site must carry with each trade

1. **Per trade (position = the engine's lots of one coin and side until flat inside ONE window piece, after F1 is fixed):** coin, side, entry / exit time GMT+4, lots, max notional, backtest net $ and exit %, worst move % of notional and its time, `how` = target / end-of-tape exit.
2. **Margin labels, labels only, no trade removed (his «помечать сделки которые привели к маржин колу»):** A1 / A2.5 cross (mmr 1 % / 2.5 %, the month's D0 account) — today 0 trades, still shown as «0»; B2 / B3 / B5 / B10 isolated (liquidated at 1/L − mmr = 49 / 32.3 / 19 / 9 % adverse move), each with «the result at liquidation $» beside the backtest net. **Recompute after F1**; the current files must not go to the site.
3. **«Open tail» label:** at book level (the read rule D1 / D2 > 2 or D4 beyond −50 %: both books carry it) and at trade level for every trade with worst move beyond −50 % (edge:32: 3 / 4 / 3 / 6 per phase) or −100 % (1, the IRYS short), plus the end-of-tape flag.
4. **Per-month reset («по месяцам. с обнулением»):** each calendar month starts from 0 on D0 = 10 000 $: month net %, realised AND marked drawdown (1-s close and worst print), lowest equity, labelled counts per month; a trade is booked in the month of its exit (state it on the page); Dec = 1 – 18 (18 days, say so).
5. **Header of the page:** the book's parameters, «tune months only, best of 45 145 trials picked on the same 3 months, no check month» and the phase shown (or the median over the 4 phases).

## Seven moves (on this record)

1. Speaker off: every number is a stored column or a count from stored files; F1 is from code + 286 / 153 measured spans.
2. Question vs number: S answers «lowest month on D0», not «what it risks»; § 2 uses both.
3. Object: kept windows; the open set (run G / I) only for D7 / D4.
4. Whose words: «топ 20», «без плеча», «помечать», «с обнулением» his; every bar level, the wick definition, rg 1.75, E2 2.5 %, the R3 floor ours.
5. What the bar sees: refusal counters count seconds, not trades; no counterfactual money for F3 / E2 / A3.
6. Open the sum: October rests on one IRYS short in both books.
7. Other way: E6 0.25 might win on check months; the E6 optimum 0.3 – 0.4 is untried; D7's dropped trades are positive, so a book without D7 may beat both (open set +12 – 29 % net, at 1.5 – 2.7 × the month drawdown).
