# TK-1040 — coin stop-lists and dynamic per-coin size: protocol DRAFT v1 (13.12.2026; NO run yet; the critic reads it first)

**Status.** Draft v1, not registered. After a critic PASS the sections go to the Chronicle (`chron.py protocol new P-42-coin-lists`, `chron.py psec add … --prereg`); until then nothing here is immutable. The idea is hypothesis row **H-409** (owner, new). Everything below is **seen data** (the 615 base trades were read by TK-1024 / 1026 / 1028 / 1036); the counts quoted are from `kb/task/TK-1040/data/precount.md` (script `precount.py`, stored rows only, no engine run, no srv call). Report form: owner decision В-299 (monthly table + robustness block, averages secondary).

**Owner words (verbatim, 13.12.2026).** «а вспомнил. я хотел протестить в плане стоп листы монет и динамический объём» · «у нас многовато монет» · «очевидно не везде пробои в целом работают» · «также очевидно где то характер самой монеты такой что скорее разъебёт чем заработаем». Vessels frame (12.12): «уменьшение количества монет путем зажимания фильтров либо уменьшение объёма на какие то сетапы … либо повышение объёма на что то».

| his word | our definition | decides? |
|---|---|---|
| «стоп листы монет» | a list of coins whose signals get size 0 for one calendar month, built at 00:00 UTC of the 1st only from data before it (own past trades of the coin and its past tape); two readings: literal (a coin that already stopped us, S1b) and by score (§6.2) | yes: the object, lever 1 |
| his 06.12 words on TK-917: «слушай а прогоняли стоп лист монет с кулдауном на основании каких нибудь правил? типа либо стоп торговля по монете пока что то не случится либо понижение объёмов на монете пока что то не случится?» · «ну условно стоп лист. скорее динамическое ценообразование» | the same two levers, then triggered by a loss ON THE COIN (a pause or a size ladder until a release); answered by TK-917 / TK-945 (§1.1). 13.12 adds «характер самой монеты» = a standing property of the coin, not an event | yes: the earlier reading; S1 / S1b repeat it |
| «динамический объём» | a per-coin size factor s ∈ {0.5, 1, 1.5} refit every month by the same lists; s < 1 = «уменьшение объёма», s = 1.5 on the safest list = «повышение объёма» (position above the deposit = leverage, В-274: a separate row) | yes: lever 2 |
| «у нас многовато монет» | fewer coins = the stop-list share q of the pool 10 / 20 / 30 %; the base trades 290 coins in 16 months (139 of them once) | frame |
| «не везде пробои работают» · «характер самой монеты» | coin character = habits measured on the coin's past tape (pump rate, MAE tail, illiquidity, volatility regime) and its own record; no data say it persists: stage 0 measures the persistence | the thesis, to be measured; not assumed |

## 1. VESSELS row

| field | content |
|---|---|
| vessel | stops (n, L) and small minuses (n, S) by choosing coins (fewer coins) and by size down; size (the fourth vessel) down / up per coin. Price: long wins («длинная прибыль») and idle capital (position = deposit, a halved trade leaves half of it idle) |
| reason | a coin's habits (thin book, a heated volatility regime, a record of pumps) repeat from month to month; a short at a broken level on such a coin meets the up-move that takes the 2.5 % stop more often than on a calm coin; cutting size there removes stops at a smaller price in wins. A reason, labelled **guess**: the persistence is measured only in stage 0, the stop link is not shown by the prior counts of §1.3 |
| size of the move | not claimed; base +3.15 pp a month (K0N, 615 trades, 16 months, $500 → +$15.8 a month); A8 line = base + 2.98 pp (TK-1036 headline) |
| ceiling (counted, §1.2) | every stop removed +4.08 pp a month (42 stops); hindsight coin pool +3.82 (129 coins, 250 trades = 41 %, 34 of 42 stops); an own-record list can touch 243 trades (≥ 1 prior trade, never-errs +1.65) / 122 (≥ 2, +0.81) / 79 (≥ 3, +0.48). Halving a never-errs list: half of these. Up-sizing: not a ceiling (leverage) |
| rung | the gap of the base to the 4 % rung is +0.85 pp a month; the target is the SUM of levers (ledger), never this task's bar |
| opposite direction | same score, reversed action: U (×1.5) on the riskiest list T (the H-371 form: wide coins earn more), skip of the safest list B; own-stop flag with size up (the 55 trades after a coin's own stop: 0 stops) — all in the same pass, §6.5 |
| data | stored engine rows (own record; `x_e25_cn`, A8 `a8_l1`), the 1-minute bar store `/data/bars/m42` (tape features, coin-day files since 12.12.2024), the tick store only for the engine confirm. No book needed |
| tail read | §1.3 (B-293), before any run |

### 1.1 What was read first (old rows: directions, not closures; all are pre-В-282 labels)

**H-153** (the owner's own «basket of coins whose metrics stay stable month to month», В-33 «на потом», 17.10; dropped with the wall closure В-56, **never tested**: «no protocol or count») is the ancestor of this task: the monthly refit is its first test on the P-42 engine. **H-022** (liquid vs thin pool; Bybit densities, Aug only, Δ −$168 / −$179), **H-054** (illiquidity regime, TK-356 no effect on walls), **H-048** (coins whose stop is hit before the pullback), **H-049** (tier-list by wall history), **H-013 / H-026** (stop scaled to the coin's volatility; E28 / P-14 F1: the mechanic fired 0 trades; families −$17…+$8), **H-120** (block a coin after 5 losses, B1 ≈ same): other engine, other data, one month, walls — they say nothing about a monthly walk-forward on tick-store breakouts. **H-371** (wide coins ≥ 35 % in 24 h earn most, found on these data; as a skip −1.03 / −0.50 pp a month, as ×1.5 +1.02 / +1.02 = leverage, scan luck) is a setup-state; the coin-level version is S2 / S3 below.
**The own-record family was run three times already (found through В-263, not through the first kb search):** TK-871 (24 cells; losses on a coin are random; no-progress exit and coin cooldown do not pay), **TK-917** (06.12, the owner's same question: 12 rules + 7 twins of a per-coin stop list / size ladder after a real loss; 0 of 19 hold on both bases; after a real loss the next trade on the coin is a loss 0 of 65 on K0, so the list removes winners, 0 stops among 12 + 6 skipped trades on K5N), **TK-945** (07.12, critic by stops + small minuses + months, В-263: the stop-triggered pause «не работает» stands but «stop on the coin in the last 90 d → ×1.5» is a **new candidate** — K0 2025 / 2026 59 / 37 boosted trades with stops 4 / 0 against 5.9 / 3.0 expected; K5N 38 / 19, 1 / 0 against 3.7 / 1.1; excess over a random ×1.5 P 0.16 / 0.03 · 0.03 / 0.12; and the walk-forward «coin Σ < 0 → skip» cut stops in proportion, 24 % of stops for 24 % of trades K0 2025, 22 / 31 % in 2026; coins with Σ 2025 < 0 earned more in 2026). Other base (K0 without night skip, `e`; 500 $ lev 5 p = 3 money), event-triggered, Σ $ units: counts only. So **S1 / S1b are the repeat controls** on the new base and A8, and the 90-d ×1.5 candidate gets its first pre-registered read as cell G5-U.
**TK-1003 (11.12), the close relative:** five pre-registered pools lose against trading everything; own-stop pools R1–R3 (a stop of the coin in 3 / 12 months, own 6-month record negative) −1.03 / −0.42, −1.03 / −0.91, −0.84 / −0.38 pp a month (ceilings +0.00 / +0.00 / +0.16); «a coin that lost does not lose again» (ρ −0.07 over 59 coins); of 10 coin stats in quarters (32 kinds) none negative in both years; the test sees a kind with 2× the stop share in 52 of 100 cases. **What is new here:** (a) per-coin habit features not in TK-1003's ten (pump rate, tail depth, volatility regime), i.e. «характер самой монеты» as a standing property, not an event after a loss; (b) size down / up on the same lists (TK-1003 touched size only for wide ×1.5 and calm ×0.5); (c) a monthly rank list with no selection from outcomes (TK-1003's A1 / A2 picked kinds on 2025); (d) the A8 line. **Repeats:** S4 (liq30) and the vol30 part of C are TK-1003's liq30 / vol30 at monthly timing; S1 / S1b repeat TK-917 / TK-945 / TK-1003 R1–R3 (own record) in monthly form. Other kb hits: TK-921 / TK-923 (overheated-coin skip), В-254 (nc24), TK-1016 (cooldown / pause refused 0 signals) — no monthly walk-forward per-coin tape list exists.

### 1.2 Counted ceiling and coverage (stored rows, measured; `precount.md`)

Base `x_e25_cn` (K0N + e, stop 2.5 %), 615 first-come trades, 01.08.2025–13.11.2026, 290 coins, Σ % of the deposit: wins 334 · +145.29 (long wins = trail 132 · +115.60) · small minuses 239 · −29.51 · stops 42 · −65.31 · NET +50.47 = +3.15 pp a month (÷ 16). 42 stops sit on 42 different coins; 139 coins traded once, 76 coins ≥ 3 times, median 2.
**Own-record coverage at a monthly refit (trades whose coin had prior trades that ended in an earlier month):** ≥ 1 prior 243 trades (40 %), 18 stops; ≥ 2: 122 (20 %), 10 stops; ≥ 3: 79 (13 %), 6 stops. In 2025-08 there is no history at all, ≥ 2 priors cover 0 / 30 trades in 2025-08 and 1 / 41 in 2025-09. So an own-record list sees ≤ 20 % of the trades; its never-errs ceiling is +0.81 pp a month. A8 ceilings: not counted (A8 rows are on srv, §14); stops 41, small minuses 276 (TK-1036).
**Descriptive base rate behind a literal stop-list:** the 55 trades on a coin that had already stopped us earlier have **0 stops** (base rate 3.8; P(0) ≈ 0.02, model), Σ +16.22 %; no coin has two stops in 615 trades. This replicates TK-917 (0 of 65) and TK-945 (0 of 64) on the new base: no new information, the sign of the literal list is against the data (a direction for the opposite action, not a closure).

### 1.3 Tail read first (В-293; a size / stop lever is read against MFE / MAE before the run)

TK-1026 (raw 24 h, no stop, no take; 615 entries): mean MAE 13.9 %, MFE 10.9 %; MAE ≥ 30 % in 11 % of entries. Stops by raw 24 h MAE bucket (`precount.md` §G): < 2.5 % 128 trades / 0 stops · 2.5–6 % 153 / 15 · 6–10 % 100 / 5 · 10–20 % 106 / 12 · 20–30 % 63 / 6 · ≥ 30 % 65 / 4 (Σ +6.18 %, 9 trail wins +9.93 %). **Reading:** the stop share is flat above MAE 2.5 % (10 / 5 / 11 / 10 / 6 %) and lowest on the fattest tails: the parabolic rise mostly comes AFTER our exit (own-life MAE 0.59 %), so a list built on pump / tail habit (S2, S3) is expected to cut winners as often as stops. This is a measured prior against S2 / S3 (not a closure: the habit may still sort the 2.5–10 % zone that takes the stops). A list can lose its money if the fat-tail coins are where the trail wins are (65 trades, 9 trail wins).

### 1.4 Exists / new / cost (RULEBOOK §2: compute only the delta)

| item | state |
|---|---|
| stored base rows and the reader (`tools/p42/tk1024/lib.py`, `ev_tape.load_cell`, `affected.py`, first-come `fc`) | exists |
| monthly table + robustness block reader (`tools/p42/tk1036/robust36.py`, branch `worktree-agent-af6ed06b65915151d`, not on master) | exists on the branch; import after the merge, no copy |
| A8 rows `a8_l1` (rf 0.5 rk 0), batch of TK-1036 on srv | exists (stored cell); root to be located in R0 |
| per-coin feature table by month (§6.2) | **new Python**, reads `/data/bars/m42` through `tools/p42/tk1003/feat.py` (`Coin.dsum`, `span`) |
| lists, size factors, twins, readings | **new Python** (thin: weights on the stored rows) |
| engine skip of a listed coin | **exists** (§6.1), no Rust |
| engine size per coin | **none** (§6.1): size cells are read post-hoc (linear); native size = needs code, not in this draft |
| cell-store search | no stored `xk` coin cell exists (grep of `tools/p42`, `kb/task`: `xk` cells only in TK-954 / 956 / 789 / 805, not coin lists) → everything is the delta |
| cost | feature table ≈ 539 coins × (90 d + 16 months) of minute bars, srv, minutes; 96 post-hoc readings × 400 draws × 3 twins, numpy, minutes; engine confirm one pass 16 windows ≈ 5 min, ≈ 0.1 GB (TK-1024: 96 cells × 16 windows in 270 s); tokens: new code ≈ 350 lines (guess). Nothing heavy on the PC |

## 2. Question and decision

Question: **does a monthly walk-forward stop-list or size scale built only from a coin's past trades and past tape cut the stops and the «long losses» (stops) more than it cuts the long wins, on the base K0N line and on the A8 line, beyond random lists of the same size?** Decision it feeds: whether coin character enters the ledger as a lever (skip, size down) and whether a size-up row (leverage) is worth a forward read; the result is a label with its development paths (В-282), never a closure.

## 3. Thesis (one line)

We see, at the start of each month, each coin's own past (its trades of this engine and its last 30 / 60 / 90 days of tape); we do — size 0 / 0.5 on the riskiest q % of coins (or 1.5 on the safest); money comes (guess) because those habits persist and the short on such a coin takes the 2.5 % stop more often than on the others — measured prior: S2 / S3 weak (§1.3), S1 / S1b repeats of TK-917 / TK-945 / TK-1003 with the sign against the list (§1.1–1.2), S4 / vol30 repeat TK-1003 (none negative in both years), S5 and C new.

## 4. Hypotheses and refutation (at THIS definition; labels, not closures)

H-409 is split into seven feature hypotheses for the Holm / DSR info columns (methods and q levels are not hypotheses): S1 own past P&L · S1b own stop flag · S2 pump rate · S3 MAE tail · S4 illiquidity · S5 volatility regime · C composite. **Falsifier with numbers (headline cell C, T20, skip, per line):** in either year the affected Δ is ≤ the p95 of the trade-matched random lists (§9: +0.02 pp a month pooled at 20 %) or the list cuts fewer than 14 of the 42 stops while cutting ≈ 20 % of the trades (hypergeometric p95 = 13) — then at this definition coin character does not separate the stops from the wins; the label is «not distinguishable from a random list» or «no money at this definition», and the next definitions are in §14.

## 5. Data

Window 2025-08-01 … 2026-11-13 (16 months; entries up to 13.11, as TK-1024 `LAST_DAY`), short side only (`P42_SIDES=short`); the 27 days 14.11–10.12 are the unseen window (§7). Money: month % of the whole deposit, position = deposit, no leverage, $500 (% × 5); fee Bybit VIP 3 futures maker 1.4 / taker 3.5 bps per leg through the engine (10 % rebate where the engine applies it); delay 4 ms; engine fills (the fill line named: engine fills, no book replay). Lines: **L1** = `x_e25_cn` (stop 2.5 %), **A8** = `a8_l1` (`rf 0.5 rk 0`, TK-1036). Data sheet of the report opens with: source, coins, bounds, gaps (funding rows exist for ≈ 8 of 16 months only, TK-1028 weak point: the same for both lines, cancels in Δ), checks G0–G5.

## 6. What is frozen

### 6.1 Engine revision: what `src/breakout/tick/` already supports

- **Exclusion per (coin, setup): EXISTS, no code.** Two routes. (a) `xk=<cell>` + `P42_XE` rows `cell,sym,sig_ms,t_ms` (`keys.tsv:105`; skip at `src/breakout/tick/run.rs:789-795` — no order, no slot; table `src/breakout/tick/xe.rs:1-6, 28-53, 91`; not with `xe`, `lq`; the base line has neither). A row per owned signal of each listed coin of the month (known from the stored cell rows, incl. the non-first-come ones). It does not use the single `fa` slot, so it combines with the base's night skip. (b) a table filter `--ftab <csv>` + `fa=<col> fo=hi fv=0.5 fu=1` (`src/breakout/ftab.rs:1-6, 282-306`; `params.rs:609` `FilterCfg`; `keys.tsv:161-164`; `tick_cli/compute.rs:122-137`): only ONE `fa` per variant and the base uses `fa=s0004`, `@hot` computes only `h3 s0004 h3n s1`, so (b) needs a combined column (night OR listed) and a row for every candidate key (a missing key passes) — more work, same effect. **Headline route = (a).** The engine confirm checks the post-hoc reading (G3).
- **Size per coin: NONE.** The notional is the constant `NOTIONAL_U = 500_000_000` (`src/breakout/trade.rs:16`, 14 uses in `src/breakout/tick/`); the only size key near is `x2f` (the add-on lot, % of lot 1). `ftab.rs:55-56`: «the engine has no size key — the bot multiplies the net». Net, fees and funding are linear in the notional, so a size cell is the stored row × s (post-hoc); lot-step / min-notional rounding at s = 0.5 and book depth at s = 1.5 are not modelled (weak points). A native size key = needs code (a per-row factor through `simulate_tick` / `plan.rs`, ≥ 100 lines, guess) — only if a size cell reaches «candidate».
- Binary: the frozen `alpha-tk999.65dcbf12`; no new build is planned, so the PGO line (RULEBOOK §3, В-32) is not touched; if G2 shows the binary lacks `xk`, a build is a deviation to be amended in.

### 6.2 The per-coin table (known BEFORE each month; refit at 00:00 UTC on the 1st; the list is constant inside the month)

Pool of month m = symbols of the engine's window list (`P42_SYMS`) with valid data for the score; a coin without valid data = size 1, not in the ranking. **Risk rank** = percentile among valid pool coins, higher = riskier by the thesis; **T** = top q %, **B** = bottom q %; ties by vol30 (higher first) then by symbol name. All windows end strictly before the month start (a bar of the month is never read; G1).

| score | definition | window / min data | risk = |
|---|---|---|---|
| S1 own past P&L (n past trades, past P&L) | Σ % of the coin's executed first-come trades of THIS line that EXITED before the month start | expanding from 2025-08-01; valid with ≥ 2 such trades | lowest Σ |
| S1b own stop flag (stop share) | the coin had ≥ 1 stop exit in the 90 UTC days before the month start (TK-945's definition); a flag, no q | 90 days; no minimum | flagged |
| S2 pump rate | share of hourly starts (the last start ≥ 24 h before the month) whose next-24 h max minute-high ≥ 1.10 × the open at the start; **10 % is TK-1026's tail unit, chosen after looking at it** | 60 UTC days; ≥ 30 days with ≥ 60 minute bars | highest |
| S3 MAE tail | p95 of the same rolling 24 h rise (the depth of the tail, the random-time short's MAE; TK-1026 twin form) | same | highest |
| S4 illiquidity (liquidity) | liq30 = median daily quote volume, USDT (TK-1003 definition) | 30 UTC days; ≥ 10 valid days | lowest |
| S5 volatility regime | vol30 / vol90, vol = median daily (high − low) / open | 30 and 90 days; ≥ 10 / ≥ 30 valid days | highest ratio |
| C composite | mean risk percentile of S2, S3, S4, S5 and the vol30 level (no weights fitted) | all five valid | highest |

Refit rule: tape scores = rolling windows ending the day before the month; own record = expanding window, min 2 trades (S1) — the first 2–3 months have no own-record list (coverage printed per month). A score's persistence (stage 0, descriptive, a gate for nothing): Spearman ρ of the rank in month m − 1 and m, and the share of T(m − 1) still in T(m), per score, per month.

### 6.3 Actions (on a list, for every signal of a listed coin whose SIGNAL time is in the month; tables are by entry month, the reader's convention)

**skip** = s 0 (the stop-list); **½** = s 0.5 (size down); **U** = s 1.5 (size up: position 150 % of the deposit on those trades = leverage 1.5, shown as its own row with the leverage named, never in the no-leverage ledger). P&L of a trade × s (net, fees, funding); the first-come set is recomputed only after skip (a freed slot lets a later owned row in: the stored cell has ≤ 11 non-first-come owned rows, so knock-on is ≤ 11 trades; `affected.py` counts knock-on rows).

### 6.4 Seen / unseen split and walk-forward

No parameter is fitted on outcomes: lists are ranks of the past, q and the windows are fixed here. So each of the 16 months is an out-of-sample month **for the list**; what is NOT out of sample is the choice of definitions and grid (made after the TK-1026 / TK-1003 looks), the 10 % unit of S2 and the 96-trial read. Splits: 2025 (5 months) and 2026 (11 months) read separately both ways (RULEBOOK §3); the 27 days 14.11–10.12.2026 (24 base trades, 4 stops, base −5.36 %) are unseen for THIS lever (no list was ever read on them) but not for the base; they are read **once**, after the freeze of the surviving cells, in the ONE shared unseen pass with TK-1036 / TK-1037 (coordinator sequences it; our cells are frozen in the registered protocol before any of them reads). 24 trades = a sign check. True forward days: on the owner's word (В-185).

### 6.5 Variants and trial counter (written before the run)

| group | cells per line | what |
|---|---|---|
| G1 skip T (the stop-list) | 18 | scores S1 S2 S3 S4 S5 C × q 10 / 20 / 30 % |
| G2 size down ½ T | 7 | the five tape scores S2 S3 S4 S5 C at q 20 %, + C at q 10 and 30 % (S1 is a skip-only control) |
| G3 size up U on B (the safest; leverage row) | 7 | same set as G2 |
| G4 opposite | 12 | U on T at q 20 % (6 scores incl. S1) · skip B at q 20 % (6) — for S1 this is the mean-reversion sign (TK-945, TK-1003: coins that lost earned more later) |
| G5 own-stop flag S1b | 3 | skip · ½ · **U = TK-945's «stop in 90 d → ×1.5» candidate** |
| **per line** | **47** | lines L1 and A8 → **94 readings** |
| references | 2 | hindsight list from the SAME month's tape (C, T20, skip), one per line: look-ahead by construction, labelled, never a result; it prices the persistence gap |
| **trial counter** | **96** | Holm / DSR over 7 hypotheses (info columns). Not opened here and counted when opened: combinations (a tilt = ½ T20 + U B20 in one rule), score leave-one-out of C, ML refit, weekly refit (stage 2, §11) |

**Headline cell per line (fixed now): C · T20 · skip.** Everything else is a neighbour or an opposite; the best cell of the grid is a direction, never the winner (В-282).

## 7. Twins and nulls (beside EVERY cell, not only if blind)

- **T-match:** random coin lists drawn each month from the same pool, coins added in random order until that month's trades cut equal the real list's (± 0), 400 draws, seed fixed — the `affected.py` same-count month-stratified null; the label bar.
- **T-rand:** random coin lists of the same coin count (q % of the pool), 400 draws; printed beside; the pooled bar of `precount.md` §D comes from this form on the 290 base coins.
- **T-shuf (shuffled scale):** the month's size vector permuted across that month's trades (keeps Σ s, destroys coin identity) — tells how much is coin identity and how much is the count of trades touched.
- **T-state** (S2, S3, S5, C only): the same number of trades cut by the setup's own state at entry, `rng24` top share (H-371 form, stored column `rng24` of TK-1003 rows; for A8 recomputed by `feat.py` on the same (coin, signal) keys): does persistent character add to the state known at entry?
- The base, the A8 base line, and the plain «all coins» line are the controls; for size cells the exposure line (Σ s of the trades read) is printed so a gain is not just more or less exposure.

## 8. Metrics (RULEBOOK §5 + В-299)

Per cell: first number **перехай** (max days to a new P&L high, exit-day axis named), then DD % and $, WR, Sharpe by day, max stops / minuses in a row, n of each, R:R, against the base of the same line; vessel split with counts (long wins = trail / ladder / take P&L > 0 · small wins · small minuses · stops, as TK-1036 §1.2) and, for the thesis, **stops cut % ÷ trades cut %** against **long wins cut % ÷ trades cut %**, per year. Averages (pp a month, avg win) are a secondary column. **Headline = the monthly table of В-299** for the base, the two headline cells and every cell labelled «candidate» or better, plus the top 3 cells per line by affected Δ − T-match p50: per month P&L %, Δ vs base, WR, n, stops n, small minuses n, max DD inside the month (entry month; DD on that month's trades by exit time), the list size and trades cut in that month. **Robustness block (В-299):** months ≥ 0 and months beating the base; worst month and worst 3-month window; перехай and the longest recovery after the max DD; monthly Sharpe and std; the result without the top 5 / top 10 trades and without the top 5 coins; the parameter neighbourhood (q 10 / 20 / 30 and the same-action cells of the other scores: plateau or spike); each quarter separately (TK-1036 `robust36.py` quarters). A group result = the trade-by-trade list of the affected trades by coin + the sum without its top 3 (RULEBOOK §5); result by coin (В-77 / В-78) for the headline lists. Intervals: 90 % day-block (7 d) on the paired daily difference (TK-1024 reader). Labels measured / model / guess; trials counted (96).

## 9. What the bar can see (counted on stored rows, `precount.md` §D–E; random lists, 2000 draws, each month an independent draw)

| list = q of coins | random-list Δ pp a month p5 / p50 / p95 | stops cut p5 / p50 / p95 (of 42) | spread p50 → p95 |
|---|---|---|---|
| 10 % | −0.83 / −0.32 / +0.19 | 1 / 4 / 8 | 0.51 |
| 20 % | −1.31 / −0.64 / +0.06 | 5 / 8 / 13 | 0.70 |
| 30 % | −1.75 / −0.95 / −0.17 | 8 / 13 / 17 | 0.78 |

A random list loses money (it cuts a positive base); a list must beat the random p95 **and** cut ≥ 8 / 14 / 18 of 42 stops at 10 / 20 / 30 % (hypergeometric p95 7 / 13 / 17; enrichment ≥ 1.90 / 1.67 / 1.43). **The bar sees an excess of ≈ 0.5 / 0.7 / 0.8 pp a month over the random median; a size-½ cell sees half of that. The ledger levers are 0.2–2.3 pp a month: most single cells are expected «unclear (sees ≥ X)»**, and the unpaired day-noise is σ_day 0.74 % (TK-1036 §9). Pairing narrows it (the same trades, a day-difference); X = the cell's own paired half-width × 2.8 / 1.645, taken after the run. The yearly bars (2025: 247 trades, 20 stops; 2026: 368, 22) are printed per cell with the run.

## 10. Gates (before any number)

- **G0 reader:** `x_e25_cn` through the TK-1024 reader gives 615 trades, 42 stops, +50.47 %, the monthly n 30 41 76 60 40 33 38 30 38 46 44 31 36 31 31 10 (`precount.md` §A = TK-1036 base table); `a8_l1` reproduces TK-1036's A8 L1 monthly table and pooled +2.98 pp a month.
- **G1 no look-ahead:** the feature table rebuilt with every bar from the month start on masked equals the normal one (diff 0); own-record uses exit < month start only; the hindsight reference cell must beat the walk-forward cell, else the pipeline is suspected.
- **G2 byte gate (engine):** `xk` with an empty row set = the stored cell byte for byte in 16 / 16 windows (RULEBOOK §3 G-off).
- **G3 independence:** for the headline lists on L1 and A8 (and S1b) the engine run with `xk` rows = the stored owned rows minus the listed coins, per trade (sym, sig, entry, exit, net); if it fails the engine rows are the primary reading for skip cells and the post-hoc one is dropped.
- **G4 smoke slice first:** one window (`m02`, 48 base trades) before the 16.
- **G5 counts:** coins and trades listed / cut per cell and month printed; no empty list; the pool size per month.

## 11. Analysis plan (every cell frozen above; the order is by cost and nearness to working, never a guillotine)

| step | what | where | cost |
|---|---|---|---|
| R0 | the cell-store search and the A8 root; G0; feature table for one month; stage-0 persistence table (descriptive) | srv + PC tables | minutes |
| R1 | the feature table for 16 months + `P42_SYMS` pools; G1 | srv, python ≤ 1 process | minutes |
| R2 | post-hoc readings of the 94 cells + 2 references, twins T-match / T-rand / T-shuf / T-state (400 draws), monthly tables + robustness for the selected cells | srv, numpy | minutes |
| R3 | engine confirm: `xk` rows for the skip lists of the headline cells, S1b, and the top 3 per line; G2, G3; one process, lock `/data/p42-engine.lock` | srv, one engine | ≈ 5 min |
| R4 | the reading by §12; critic of the result; verifier (another model) | — | — |
| R5 | the shared unseen pass (once, after the freeze) | srv | seconds |
| R6 | stage 2 (own prereg): tilt ½ T + U B in one rule; leave-one-out of C; ML walk-forward (LightGBM on all candidate events with every coin feature + rule parameters, 1 thread, small data; claim form «из 100 сигналов верны N» + base rate); weekly refit; own-MAE-tail of past candidates (tick store) | later | later |

Three stages of a rule (RULEBOOK §3): alone on the base K0N and on the A8 line · + each lever (A8 is the second lever; the night skip and nc24 are in the base) · × combinations (tilt, C × S1) — combinations are trials, counted when opened.

## 12. Reading rule (written before the run; labels, none kills or crowns a variant, В-282)

Per cell, per line, per year: affected Δ (the affected setups = trades with s ≠ 1 + knock-on rows; `affected.py`) in pp a month; paired 90 % day-block interval; the null p50 / p95 (T-match; T-rand, T-shuf, T-state printed); months with ≥ 3 affected setups; without the best month, the best coin, the top 5 / 10 trades and the top 5 coins; перехай, max stops in a row; the vessel split with n.
1. **«works at this definition»** (the В-267 bar for adopting): both years affected Δ > 0 and > T-match p95 and > T-rand p95; pooled interval above 0; Δ ≥ 0 in ≥ 50 % of months with ≥ 3 affected setups; holds without the best month / coin and without the top 5 trades; перехай ≤ base × 1.25; max stops in a row ≤ base + 1; **and the thesis line: stops cut % ÷ trades cut % > long wins cut % ÷ trades cut % in both years.** U cells never carry «works» into the no-leverage ledger; they get the same label tagged «leverage». Next: the shared unseen pass.
2. **«candidate»:** Δ > 0 in both years, > p95 in one and > p50 in the other → unseen days, not a decision.
3. **«few trades»:** < 20 affected setups in a year.
4. **«plus, not distinguishable from random lists»:** net > 0 in both years, T-match / T-rand / T-state not beaten.
5. **«unclear (sees ≥ X)»:** the interval contains 0; pre-run floor 0.5 / 0.7 / 0.8 pp a month at q 10 / 20 / 30 % (§9); X replaced by the cell's own half-width by amendment, never relabelled «works».
6. **«no money at this definition»:** Δ < 0 in both years with the pooled interval below 0.
7. **«safe to adopt» (a risk-only change, size ½ / skip):** pooled Δ ≥ 0, the worst month's Δ ≥ −$5 (= 1.0 pp of the deposit, X set now), DD ≤ base; otherwise it stays a direction.
The 96 cells are ranked by affected Δ − T-match p50 to order the work; the rank cuts none. A cell found after the look (a better q, a split) is «found after the look» and gets its own prereg on days not yet seen. Each reading is placed in TP / FP / TN / FN by the critic with its checks.

## 13. Weak points of this protocol

- All seen data; the definitions (10 % unit, 60 / 30 / 90 d windows, q levels, equal-weight composite) are mine, partly chosen after TK-1026 / TK-1003; 96 trials against a bar of 0.5–0.8 pp excess; S4 / vol30 repeat TK-1003 kinds (none negative in both years) — the delta there is only size and monthly timing.
- Prior counts lean against: S1 / S1b (0 stops in 55 trades after an own stop, as TK-917 / TK-945; ≤ 20 % coverage, ceiling +0.81; the TK-945 ×1.5 candidate was found after the look on another base), S2 / S3 (stop share flat above MAE 2.5 %, 4 stops in 65 fat-tail trades). The honest expectation is «unclear» for most cells; C and S5 carry the open part.
- Size cells are linear post-hoc: no lot step, min notional, book depth; a halved trade leaves capital idle (no reallocation); U is leverage.
- A list of q % of the pool cuts trades only where the coin signals; the realised trade share varies with the score (printed; T-match is the fair null). Pool = the engine's window symbol list: new listings have no history (size 1), delistings are not modelled.
- Month assignment: the list switches by signal time, the tables are by entry month (the reader's convention): boundary trades differ by a few rows.
- The unseen window is 24 trades, the base was −5.36 % there: a sign check only; the base's monthly trend at the end of the seen data is weak (A8 gain thins in 2026-09/10).
- A8 ceilings and rows are not in this tree; the TK-1036 branch is not on master (reader import); В-299 is in the coordinator checkout, not in this branch (§14).

## 14. Development paths (what is next per outcome; none of these is a closure)

- If the own-record opposite shows (S1b U = «stop in 90 d → ×1.5», S1 U on the losers): it is TK-945's candidate on a new base and a second line — develop it as a size-up row (leverage, В-274) and read it on the unseen pass; the stop-triggered pause stays the TK-917 answer.
- If some score sorts stops: develop it alone (leave-one-out of C, then the tilt ½ T + U B as one «dynamic volume» rule), then a forward read; if only the size cells (½) show money with a lower DD → «safe to adopt» candidates for the ledger.
- If only the opposite cells show (U on T = the H-371 sign): the character is real but it is the money side — a leverage row, a size-up question for the owner (В-274), and S2 / S3 as the profit sorter, not the stop sorter.
- If nothing separates from random lists: the next definitions — a candidate-level own history (past engine candidates incl. not traded, with their raw MAE from the tick store) to thicken the own record; sector / cluster lists (a coin's neighbours); weekly refit; ML on all candidate events; the owner's list by hand (his «характер самой монеты») as a table to test.
- Native size key in the engine (needs code) only after a size cell reaches «candidate».

## 15. Deviations / notes (before the run)

- В-299 was read from the coordinator checkout (`kb/decision/В-299.md`, not in this branch): not linked in the card front matter (a broken link would fail `kb.py check`), cited by number.
- Counts of §1.2 / §9 are on the stored TK-1003 rows (`rows.csv`, K0N, first-come, entry ≤ 13.11): 615 / 42 / +50.47 reproduces TK-1024; the A8 line is not counted here.
- No engine run, no srv call; the Chronicle row H-409 is the only write outside the repository.
- Filled along the way: date · what · why · effect.
