# TK-1040 — coin stop-lists and dynamic per-coin size: pre-registration protocol (v2, critic PASS 13.12.2026; registered in the Chronicle BEFORE any run of this task)

**Status.** Registered v2 (critic PASS of 13.12.2026, record `docs/research/reviews/tk1040-critic-protocol-2026-12-13.md` §7). v1 was SHA `12baa3b5e`; the 12 FIX items are cited as «FIX n». The section is a `--prereg` section of P-42: immutable, amend only by `--amends`. The idea is hypothesis row **H-409**. Run notes of the critic (PASS) are part of the text: the stop bar is read at each cell's OWN trade count per year (§4, §9); S6 leaves out every candidate whose exit is on or after the 1st, including candidates still open (§6.2); G1 checks S6 too (§10). Everything below is **seen data** (the 615 base trades were read by TK-1024 / 1026 / 1028 / 1036); counts are from `kb/task/TK-1040/data/precount.md` (`precount.py`: stored rows only, no engine run, no srv call). Report form: owner decision В-299 (monthly table + robustness block, averages secondary). **Trial counter: 23** (v1: 96).

**Owner words (verbatim, 13.12.2026).** «а вспомнил. я хотел протестить в плане стоп листы монет и динамический объём» · «у нас многовато монет» · «очевидно не везде пробои в целом работают» · «также очевидно где то характер самой монеты такой что скорее разъебёт чем заработаем». Vessels frame (12.12): «уменьшение количества монет путем зажимания фильтров либо уменьшение объёма на какие то сетапы … либо повышение объёма на что то».

| his word | our definition | decides? |
|---|---|---|
| «стоп листы монет» | a list of coins whose signals get size 0 for one calendar month, built at 00:00 UTC of the 1st only from data before it; read by score (§6.2); the literal reading (a coin that already stopped us, S1b) is a control with a known outcome (FIX 5) | yes: lever 1 |
| «динамический объём» (down AND up) | **the tilt: s 0.5 on the riskiest list T20, 1.5 on the safest list B20, 1 elsewhere**, one rule (FIX 7); ½ T20 alone is its no-leverage row; ×1.5 = position above the deposit on those trades (leverage, В-274, named) | yes: lever 2, stage 1 |
| «пробои в целом» | the coin's record over ALL its breakout candidates of the engine, not only our 615 first-come fills (a per-coin trade record sees ≥ 2 priors on 122 of 615 trades): S6 (FIX 8) | yes: his object, run beside the tape scores |
| «характер самой монеты» | standing coin habits on the past tape: tail depth, illiquidity, volatility regime, composite (S3, S4, S5, C); no data say it persists: stage 0 measures the persistence | the thesis, to be measured |
| «у нас многовато монет» | fewer coins = the list share q of the pool, q 20 % headline (10 / 30 % neighbourhood); the base trades 290 coins in 16 months, 139 of them once | frame |
| his 06.12 words on TK-917: «слушай а прогоняли стоп лист монет с кулдауном на основании каких нибудь правил? … либо понижение объёмов на монете пока что то не случится?» · «ну условно стоп лист. скорее динамическое ценообразование» | the same two levers triggered by a loss ON THE COIN; answered by TK-917 / TK-945 (§1.1); S1 / S1b repeat it | yes: earlier reading, controls |

## 1. VESSELS row

| field | content |
|---|---|
| vessel | stops (n, L) and small minuses (n, S) by choosing coins (fewer coins) and size down; size (the fourth vessel) down / up per coin. Price: long wins («длинная прибыль») and idle capital (position = deposit; a halved trade leaves half of it idle) |
| reason | a coin's standing habits (thin book, a heated volatility regime, a record of failed breakouts) repeat from month to month; a short at a broken level on such a coin meets the up-move that takes the 2.5 % stop more often than on a calm coin; size there removes stops at a smaller price in wins. A reason, labelled **guess**: persistence is measured only in stage 0, the stop link is not shown by the prior counts (§1.3) |
| size of the move | not claimed; base +3.15 pp a month (K0N, 615 trades, 16 months, $500 → +$15.8 a month); A8 line = base + 2.98 pp (TK-1036 headline) |
| ceiling (counted, §1.2) | every stop removed +4.08 pp a month (42 stops); hindsight coin pool +3.82 (129 coins, 250 trades = 41 %, 34 of 42 stops); an own-trade record can touch 243 / 122 / 79 trades (≥ 1 / 2 / 3 prior trades of the coin; never-errs +1.65 / +0.81 / +0.48). Halving a never-errs list: half; up-sizing is not a ceiling (leverage) |
| rung | the gap of the base to the 4 % rung is +0.85 pp a month; the target is the SUM of levers (ledger), never this task's bar |
| opposite direction | the same list with the action reversed: U (×1.5) on T20 (the H-371 form: wide coins earn most; the critic's quintile print puts the best Σ and most trail wins in the high-vol fifth and the illiquid fifth is the safest), counted one per score (§6.5); skip of the safest list B20 is printed from the same quintile table |
| data | stored engine rows (`x_e25_cn`, A8 `a8_l1`); the candidate set of the engine (S6); the 1-minute bar store `/data/bars/m42` (tape, coin-day files since 12.12.2024); the tick store only for the engine confirm. No book needed |
| tail read | §1.3 (В-293), before any run |

### 1.1 What was read first (old rows: directions, not closures; all pre-В-282 labels)

**H-153** (the owner's own «basket of coins whose metrics stay stable month to month», В-33, 17.10; dropped with the wall closure В-56, **never tested**) is the ancestor: the monthly refit is its first test on the P-42 engine. **H-022 / H-054** (liquid vs thin pool; Bybit densities), **H-048 / H-049** (coins whose stop hits before the pullback; tier-list by walls), **H-013 / H-026** (stop scaled to coin volatility; mechanic fired 0 trades), **H-120** (block a coin after 5 losses): other engine, one month, walls. **H-371** (wide coins ≥ 35 % in 24 h earn most; found on these data; skip −1.03 / −0.50 pp a month, ×1.5 +1.02 / +1.02 = leverage, scan luck) is a setup-state; the coin-level versions are S3 / vol30.
**The own-record family was run three times (found through В-263):** TK-871 (24 cells; losses on a coin are random), **TK-917** (06.12, the owner's same question: 12 rules + 7 twins of a per-coin stop list / size ladder after a real loss; 0 of 19 hold on both bases; the next trade after a real loss is a loss 0 of 65 on K0, the list removes winners), **TK-945** (07.12, critic by stops + small minuses + months, В-263: the stop-triggered pause «не работает» stands; «stop on the coin in 90 d → ×1.5» is a candidate, K0 2025 / 2026 59 / 37 boosted trades with stops 4 / 0 against 5.9 / 3.0 expected; walk-forward «coin Σ < 0 → skip» cut stops in proportion, 24 % of stops for 24 % of trades K0 2025, 22 / 31 % in 2026; coins with Σ 2025 < 0 earned more in 2026). Other base (K0 without night skip, 500 $ lev 5 p = 3), event-triggered, Σ $: counts only. **TK-1003 (11.12):** five pre-registered pools lose against trading everything; own-stop pools R1–R3 −1.03 / −0.42, −1.03 / −0.91, −0.84 / −0.38 pp a month (ceilings +0.00 / +0.00 / +0.16); ρ −0.07 over 59 coins; of 10 coin stats in quarters (32 kinds) none negative in both years; the test sees a kind with 2× the stop share in 52 of 100 cases.
**New here:** (a) standing tape habits (tail depth, volatility regime) and the candidate-level record S6 (not in TK-1003's ten stats; TK-945's records are own executed trades only); (b) size down AND up in one rule on the lists (TK-1003 touched size only for wide ×1.5 and calm ×0.5); (c) monthly rank lists with no selection from outcomes; (d) the A8 line as a side line. **Repeats:** S4 / vol30 = TK-1003's liq30 / vol30 at monthly timing; S1 / S1b = TK-917 / TK-945 / R1–R3 in monthly form. Other kb hits: TK-921 / TK-923, В-254 (nc24), TK-1016 (cooldown / pause refused 0 signals): no monthly walk-forward per-coin list exists.

### 1.2 Counted ceiling and coverage (stored rows, measured; `precount.md`)

Base `x_e25_cn` (K0N + e, stop 2.5 %), 615 first-come trades, 01.08.2025–13.11.2026 (2025: 247 trades, 20 stops; 2026: 368, 22), 290 coins, Σ % of the deposit: wins 334 · +145.29 (long wins = trail 132 · +115.60) · small minuses 239 · −29.51 · stops 42 · −65.31 · NET +50.47 = +3.15 pp a month (÷ 16). 42 stops sit on 42 coins; 139 coins traded once, 76 ≥ 3 times, median 2.
**Own-trade record coverage at a monthly refit:** ≥ 1 prior trade of the coin 243 trades (40 %), 18 stops; ≥ 2: 122 (20 %), 10 stops; ≥ 3: 79 (13 %), 6 stops; 2025-08 / 09 have 0 / 1 trades with ≥ 2 priors. So an own-TRADE record is blind to ≈ 80 % of the trades (never-errs ceiling +0.81 pp a month): this is why S6 reads the coin's record over all engine candidates (R0 prints its coverage at ≥ 2 / 3 / 5 priors).
**Known outcome of the literal list (FIX 5; precount §F, §F2):** 55 trades on a coin that had EVER stopped us earlier have **0 stops** (base rate 3.8; P(0) ≈ 0.02, model), Σ +16.22 %; the critic's permutation count: expected coins with ≥ 2 stops 2.81, observed 0 (P ≈ 0.04). The monthly **S1b** list (a stop of the coin in the 90 days before the month) touches **21 trades, 0 stops, Σ +5.48 %**: skip **−0.34 pp a month** (2025 −0.17 · 2026 −0.42), ×1.5 **+0.17** (+0.08 · +0.21; leverage). These are the numbers the cells will reproduce (overlap TK-917 / TK-945 on the same months): they cannot be «candidate» or «works» on these data; their check is forward days.

### 1.3 Tail read first (В-293; a size / stop lever is read against MFE / MAE before the run)

TK-1026 (raw 24 h, no stop, no take; 615 entries): mean MAE 13.9 %, MFE 10.9 %; MAE ≥ 30 % in 11 % of entries; own-life MAE 0.59 %. Stops by raw 24 h MAE bucket (`precount.md` §G): < 2.5 % 128 trades / 0 stops · 2.5–6 % 153 / 15 · 6–10 % 100 / 5 · 10–20 % 106 / 12 · 20–30 % 63 / 6 · ≥ 30 % 65 / 4 (Σ +6.18 %, 9 trail wins +9.93 %). The stop share is flat above MAE 2.5 % (10 / 5 / 11 / 10 / 6 %) and lowest on the fattest tails: the parabolic rise mostly comes after our exit, so a tail / pump list is expected to cut winners as often as stops. **Critic's at-entry quintile print (measured, TK-1003 kinds, not the monthly scores):** vol30 low → high stops 8 / 2 / 5 / 11 / 11, Σ +3.5 / +13.2 / +8.7 / +3.4 / +14.6, trail wins 21 / 19 / 20 / 25 / 32; liq30 stops 3 / 6 / 10 / 9 / 9, Σ +15.1 / +1.3 / +4.9 / +6.5 / +15.5 (**the illiquid fifth is the safest**, opposite to S4's assumed sign); age young → old stops 11 / 9 / 11 / 7 / 4 (the sort flips by year). Reading: high-vol coins hold the stops AND the long wins and the best Σ; a trail win averages +0.88 % against a stop's −1.55 %, so the thesis line (stops cut % ÷ trades cut % > long wins cut % ÷ trades cut %) is the decisive measure. Measured priors against S3 (flat stop share) and for the opposite cells; not a closure.

### 1.4 Exists / new / cost (RULEBOOK §2: compute only the delta)

| item | state |
|---|---|
| stored base rows and reader (`tools/p42/tk1024/lib.py`, `ev_tape.load_cell`, `affected.py`, first-come `fc`) | exists |
| monthly table + robustness reader (`tools/p42/tk1036/robust36.py`, branch `worktree-agent-af6ed06b65915151d`, not on master) | exists on the branch; import after the merge, no copy |
| A8 rows `a8_l1` (rf 0.5 rk 0), TK-1036 batch on srv | exists (stored cell); root to be located in R0 |
| per-coin feature table by month (§6.2) | **new Python**, reads `/data/bars/m42` via `tools/p42/tk1003/feat.py` (`Coin.dsum`, `span`) |
| **candidate-level record S6** | needs the engine's candidate outcomes with `fa` off (night skip off) and no first-come cut: R0 first searches the cell store for such a stored cell (TK-917's K0 rows are on the old base), else **one engine pass of the 16 windows, guess ≈ 5 min, ≈ 0.1 GB** (TK-1024: 96 cells × 16 windows in 270 s); if it costs more, a written deviation, never a silent drop (FIX 8) |
| lists, tilt, twins, family null, readings | **new Python** (thin: weights on the stored rows) |
| engine skip of a listed coin | **exists** (§6.1), no Rust |
| engine size per coin | **none** (§6.1): size cells are post-hoc (linear); native size = needs code, not in this draft |
| cost | feature table ≈ 539 coins × (90 d + 16 months) of minute bars, srv, minutes; 23 cells × 400-draw twins + 200-draw family null, numpy, minutes; engine confirm one pass ≈ 5 min; tokens: new code ≈ 400 lines (guess). Nothing heavy on the PC |

## 2. Question and decision

Does a monthly walk-forward stop-list or size tilt built only from a coin's past tape and its past breakout record cut the stops and the «long losses» (stops) more than it cuts the long wins, on the K0N line (and, side only, A8), beyond random coin scores that persist across months? Decision it feeds: whether coin character enters the ledger as a lever (skip, size down, tilt) and whether the size-up part (leverage) goes to the owner as a question. The result is a label with development paths (В-282), never a closure.

## 3. Thesis (one line)

We see, at the start of each month, each coin's past tape (30 / 60 / 90 days) and its past breakout record; we do — size 0 (or 0.5) on the riskiest 20 % of coins and 1.5 on the safest 20 %; money comes (guess) because those habits persist and the short on such a coin takes the 2.5 % stop more often. Measured priors: S3 weak (§1.3), S1 / S1b known (§1.2), S4 / vol30 repeat TK-1003 (none negative in both years) with the illiquid fifth the safest, S5 / S6 / C new.

## 4. Hypotheses and refutation (at THIS definition; labels, not closures)

H-409 is split into seven feature hypotheses for the Holm / DSR info columns (methods and q levels are not hypotheses): S1 · S1b · S3 · S4 · S5 · S6 · C. **Falsifier with numbers (headline cell C · T20 · skip, per year, at the cell's REALISED trade cut; FIX 4):** in either year the stop count cut is ≤ the hypergeometric p95 at the cell's own n (a random 20 % cut: ≤ 7 of 20 stops in 2025, ≤ 8 of 22 in 2026; `precount.md` §E) or the affected Δ is ≤ that year's T-match p95 (random 20 % lists: +0.73 pp a month in 2025, +0.14 in 2026; §9) — then at this definition coin character does not separate the stops from the wins; the label is «not distinguishable from a random list» or «no money at this definition», and the next definitions are in §14. The grid as a whole is read against the family null first (§7, FIX 2).

## 5. Data

Window 2025-08-01 … 2026-11-13 (16 months; entries up to 13.11, TK-1024 `LAST_DAY`), short side only. **Why this start (FIX 12):** it is the stored 16 windows of TK-1024, inherited, no reason on top; RULEBOOK §3 asks for all data from 28.06.2025 (В-266). R0 checks whether K0N + e was ever run on 28.06–31.07.2025 (34 days); if not, an engine pass over those days is the warm-up of S1 / S1b / S6 (coverage in 2025-08 is 0 / 30 now) and, frozen before it is read, an older sign check; if the windows do not exist, a written deviation. **No unseen days (FIX 1):** the 27 days 14.11–10.12.2026 were read once by TK-1036 (PS-1381: 24 setups, base −5.36 %) and are used up (RULEBOOK §3); this protocol plans no read of them. Money: month % of the whole deposit, position = deposit, no leverage, $500 (% × 5); fee Bybit VIP 3 futures maker 1.4 / taker 3.5 bps per leg through the engine (10 % rebate where the engine applies it); delay 4 ms; engine fills (the fill line named: engine fills, no book replay). Lines: **L1** = `x_e25_cn` (stop 2.5 %); **A8** = `a8_l1` (`rf 0.5 rk 0`, TK-1036), a side line of the headline cells only (FIX 9: 614 of 616 setups are the base's, so a second full line adds no independent information). The report opens with a data sheet: source, coins, bounds, gaps (funding rows exist for ≈ 8 of 16 months only, TK-1028: the same for both lines, cancels in Δ), checks G0–G6.

## 6. What is frozen

### 6.1 Engine revision: what `src/breakout/tick/` already supports

- **Exclusion per (coin, setup): EXISTS, no code.** (a) `xk=<cell>` + `P42_XE` rows `cell,sym,sig_ms,t_ms` (`keys.tsv:105`; skip at `src/breakout/tick/run.rs:789-795`, no order, no slot; table `src/breakout/tick/xe.rs:1-6, 28-53, 91`; not with `xe`, `lq`; the base line has neither). A row per owned signal of each listed coin of the month (known from the stored cell rows, incl. the non-first-come ones); no single-`fa` limit, so it combines with the base's night skip. (b) the table filter `--ftab <csv>` + `fa=<col> fo=hi fv=0.5 fu=1` (`src/breakout/ftab.rs:1-6, 282-306`; `params.rs:609` `FilterCfg`; `keys.tsv:161-164`; `tick_cli/compute.rs:122-137`): ONE `fa` per variant and the base uses `fa=s0004`; `@hot` computes only `h3 s0004 h3n s1`; a missing key passes — more work, same effect. **Headline route = (a); G3 checks the post-hoc reading.**
- **Size per coin: NONE.** The notional is the constant `NOTIONAL_U = 500_000_000` (`src/breakout/trade.rs:16`, 14 uses in `src/breakout/tick/`); the near key `x2f` is the add-on lot (% of lot 1). `ftab.rs:55-56`: «the engine has no size key — the bot multiplies the net». Net, fees and funding are linear in the notional: a size cell = stored row × s (post-hoc); lot-step / min-notional rounding at s = 0.5 and depth at s = 1.5 are not modelled. A native size key = needs code (a per-row factor through `simulate_tick` / `plan.rs`, ≥ 100 lines, guess), only after a size cell reaches «candidate».
- Binary: the frozen `alpha-tk999.65dcbf12`, no new build planned (PGO line RULEBOOK §3 / В-32 not touched); if G2 shows it lacks `xk`, a build is a deviation to be amended in.

### 6.2 The per-coin table (known BEFORE each month; refit at 00:00 UTC on the 1st; the list is constant inside the month)

Pool of month m = symbols of the engine's window list (`P42_SYMS`) with valid data for the score; a coin without valid data = size 1, not in the ranking (the new-listing coins: §14). **Risk rank** = percentile among valid pool coins, higher = riskier by the thesis; **T20** = top 20 %, **B20** = bottom 20 % (a relative quota: it lists 20 % even in a calm month; an absolute threshold fixed on pre-window tape is a development path, §14); ties by vol30 (higher first), then symbol. Every window ends strictly before the month start (G1).

| score | definition | window / min data | risk = |
|---|---|---|---|
| S1 own past P&L (control) | Σ % of the coin's executed first-come trades of THIS line that EXITED before the month start | expanding from the window start; ≥ 2 trades | lowest Σ |
| S1b own stop flag (control) | the coin had ≥ 1 stop exit in the 90 UTC days before the month start (TK-945's definition); a flag | 90 days | flagged |
| S2 pump rate (side print) | share of hourly starts whose next-24 h max minute-high ≥ 1.10 × the open; the 10 % unit is TK-1026's, **chosen after looking at it**; part of C, printed beside S3, not a cell | 60 days | highest |
| **S3 MAE tail** | p95 of the rolling 24 h rise over the hourly starts (the last start ≥ 24 h before the month) = the random-time short's MAE tail (TK-1026 twin form) | 60 UTC days; ≥ 30 days with ≥ 60 minute bars | highest |
| **S4 illiquidity** | liq30 = median daily quote volume, USDT (TK-1003 definition) | 30 days; ≥ 10 valid | lowest liq |
| **S5 volatility regime** | vol30 / vol90, vol = median daily (high − low) / open | 30 / 90 days; ≥ 10 / ≥ 30 valid | highest ratio |
| **S6 breakout record** (his «пробои в целом») | mean % per candidate over ALL engine candidates of the unfiltered cell (`x_e25_k0` = the base line without `fa fo fv fu`; every owned row, no first-come cut, same exits) whose EXIT is before the month start — a candidate that exits on or after the 1st, still open ones included, is left out | expanding from the first window; ≥ 3 candidates; R0 prints coverage at ≥ 2 / 3 / 5 | lowest mean |
| **C composite** | mean risk percentile of S2, S3, S4, S5 and the vol30 level (no fitted weights) | all five valid | highest |

Refit rule: tape scores = rolling windows ending the day before the month; S1 / S6 = expanding window of outcomes known before the month (exit < month start), min 2 / 3; the first months have no record-based list (coverage printed per month). **Measurement first, not a trial (FIX 6): the quintile table** — per score (S1 valid subset, S2, S3, S4, S5, vol30 level, S6, age with a «< 60 d» bucket, C), the 615 trades sorted by the coin's pre-month risk quintile: n, stops, small minuses, long wins, Σ %, per year, L1. Both tails and both actions are read off it. **Stage 0 (descriptive, a gate for nothing):** Spearman ρ of the rank in month m − 1 and m per score, and the share of T20(m − 1) still in T20(m).

### 6.3 Actions (for every signal of a listed coin whose SIGNAL time is in the month; tables are by entry month, the reader's convention)

**skip** = s 0 on T20 (the stop-list). **tilt** = s 0.5 on T20, 1.5 on B20, 1 elsewhere (his «уменьшение объёма … либо повышение объёма» in one rule); ½ T20 alone is printed as the no-leverage row; the 1.5 part is leverage 1.5 on the B20 trades (position 150 % of the deposit, one position at a time; В-274): its own row, the realised mean size by month printed. **U** = s 1.5 on T20 (the opposite of skip on the same list), a leverage row. P&L of a trade × s (net, fees, funding). The first-come set is recomputed only after skip (≤ 11 non-first-come owned rows exist, so knock-on is ≤ 11 trades; `affected.py` counts them).

### 6.4 Out-of-sample (FIX 1)

No parameter is fitted on outcomes: lists are ranks of the past, q and the windows are fixed here, so each of the 16 months is out of sample **for the list**. What is NOT out of sample: the definitions and the grid (made after the TK-1026 / TK-1003 looks), the 10 % unit, the 23-cell read. Splits: 2025 (5 months) and 2026 (11 months) read separately and per year (RULEBOOK §3). **There is no unseen window.** «Candidate» is checked on forward days after 10.12.2026 on the owner's word (a collector restart is his data decision, В-185); S1b ×1.5 and the other known-outcome cells are checked the same way only.

### 6.5 Variants and trial counter (written before the run; FIX 6)

| group | cells | what |
|---|---|---|
| skip T20 (the stop-list) | 5 | S3, S4, S5, S6, C |
| **tilt** (½ T20 + 1.5 B20) | 5 | same scores |
| opposite | 5 | U (×1.5) on T20, one per score (same bucket, other sign; skip B20 is printed from the quintile table) |
| literal controls, outcome known (FIX 5) | 3 | S1 skip T20 · S1b skip · S1b ×1.5 |
| neighbourhood | 2 | C skip at q 10 % and 30 % |
| A8 side line | 2 | C skip T20 · C tilt on `a8_l1` |
| reference | 1 | hindsight list from the SAME month's tape (C, T20, skip): look-ahead by construction, printed, never a result; it prices the persistence gap |
| **trial counter** | **23** | Holm / DSR info columns over 7 hypotheses. G2 / G4-type variants (½ T20, skip B20) are printed as transforms of the quintile table, not as trials. Not opened here; counted when opened: leave-one-out of C, weekly refit, ML, absolute-threshold lists, size-up on the high-vol / illiquid fifth as its own cells, new-listing bucket (stage 2, §11 R5) |

**Headline per lever (fixed now): C · skip T20 and C · tilt.** The best cell of the grid is a direction, never the winner (В-282).

## 7. Twins and nulls (beside EVERY cell, not only if blind)

- **Family null FIRST (FIX 2):** replace every score by a random persistent coin score (one random rank per coin per draw, held for all months; and a ρ-matched variant with the real score's month-to-month rank correlation from stage 0), run the whole 23-cell grid (record-based cells with the same coverage), 200 draws; print E[number of «candidate» / «works» labels per draw] and its p95, and the null distribution of the best (affected Δ − T-match p50) over the grid. The grid result is read against it before any single cell. Inside the family null the per-cell bars are the common random-list bars of §9 (random scores are exchangeable), so it costs seconds.
- **T-match** (the label bar): random coin lists drawn from the list's OWN pool (the month's valid `P42_SYMS` coins), coins added in random order until that month's trades cut equal the real list's; 400 draws, seed fixed; the `affected.py` same-count month-stratified null. **T-rand:** random lists of the same coin count from the same pool. **T-persist (FIX 3):** the same random list kept for all 16 months, and a ρ-matched version (membership kept from the last month with probability ρ). R0 re-prints the §9 bar from the real pools (G5); `precount.md` §D draws Bernoulli membership on the 290 traded coins, which equals the pool restricted to them (untraded coins move no number).
- **T-shuf:** the month's size vector permuted across that month's trades (keeps Σ s, destroys coin identity). **T-state** (S3, S5, C): the same number of trades cut by the setup's own state at entry, `rng24` top share (H-371 form; stored column of TK-1003 rows; recomputed by `feat.py` on the same keys for A8).
- Controls: the base, the A8 base, the «all coins» line; for size cells the realised exposure (Σ s of the trades read) is printed so a gain is not just more exposure.

## 8. Metrics (RULEBOOK §5 + В-299)

Per cell: first number **перехай** (max days to a new P&L high, exit-day axis named), then DD % and $, WR, Sharpe by day, max stops / minuses in a row, n of each, R:R, against the base of the same line; vessel split with counts (long wins = trail / ladder / take P&L > 0 · small wins · small minuses · stops, TK-1036 §1.2) and **stops cut % ÷ trades cut %** against **long wins cut % ÷ trades cut %**, per year. Averages (pp a month, avg win) are a secondary column. **Headline = the monthly table of В-299** for the base, the two headline cells and every cell labelled «candidate» or better, plus the top 3 cells by affected Δ − T-match p50: per month P&L %, Δ vs base, WR, n, stops n, small minuses n, max DD inside the month (entry month; DD on that month's trades by exit time), list size and trades cut in that month. **Robustness block (В-299):** months ≥ 0 and months beating the base; worst month and worst 3-month window; перехай and the longest recovery after the max DD; monthly Sharpe and std; the result without the top 5 / top 10 trades and without the top 5 coins; the parameter neighbourhood (q 10 / 20 / 30 and the same-action cells of the other scores: plateau or spike); each quarter separately (`robust36.py` quarters). A group result = the trade-by-trade list of the affected trades by coin + the sum without its top 3; result by coin (В-77 / В-78) for the headline lists. Intervals: 90 % day-block (7 d) on the paired daily difference (TK-1024 reader). Labels measured / model / guess; trials counted (23).

## 9. What the bar can see (counted on stored rows, `precount.md` §D–E; random lists, 2000 draws, seed 1040)

| list = q of coins | random-list Δ pp a month, pooled p5 / p50 / p95 (ρ 0 · ρ 1) | 2025 p5 / p50 / p95 (ρ 0) | 2026 p5 / p50 / p95 (ρ 0) | stops cut pooled p5 / p50 / p95 (of 42) |
|---|---|---|---|---|
| 10 % | −0.81 / −0.30 / +0.20 · −0.80 / −0.30 / +0.17 | −1.29 / −0.31 / +0.70 | −0.90 / −0.30 / +0.28 | 1 / 4 / 8 |
| 20 % | −1.29 / −0.63 / +0.03 · −1.28 / −0.65 / −0.01 | −1.95 / −0.61 / +0.73 | −1.41 / −0.62 / +0.14 | 4 / 8 / 13 |
| 30 % | −1.70 / −0.94 / −0.19 · −1.68 / −0.94 / −0.20 | −2.47 / −0.92 / +0.56 | −1.83 / −0.94 / −0.08 | 8 / 13 / 18 |

Persistence changes nothing in the pooled bar (ρ 0 / 0.5 / 1 agree to 0.03 pp), so the family null is about multiplicity, not about the width of a single bar. A random list loses money (it cuts a positive base); a list must beat the random p95 per year AND cut at least the stop count of §E at its own n: pooled ≥ 8 / 14 / 18 of 42 at 10 / 20 / 30 %; 2025 (247 trades, 20 stops) ≥ 5 / 8 / 10; 2026 (368, 22) ≥ 6 / 9 / 11 (enrichment 1.67–2.73×). **The bar sees an excess over the random median of ≈ 0.5 / 0.66 / 0.75 pp a month pooled, ≈ 1.3 pp in 2025 and ≈ 0.8 in 2026 at q 20 %; a size-½ cell sees half. The ledger levers are 0.2–2.3 pp a month: most single cells are expected «unclear (sees ≥ X)».** The unpaired day-noise is σ_day 0.74 % (TK-1036 §9); pairing narrows it; X = the cell's own paired half-width × 2.8 / 1.645, taken after the run.

## 10. Gates (before any number)

- **G0 reader:** `x_e25_cn` through the TK-1024 reader gives 615 trades, 42 stops, +50.47 %, monthly n 30 41 76 60 40 33 38 30 38 46 44 31 36 31 31 10 (`precount.md` §A = TK-1036 base table); `a8_l1` reproduces the TK-1036 A8 L1 monthly table and pooled +2.98 pp a month.
- **G1 no look-ahead (FIX 11):** the feature table rebuilt with every bar from the month start on masked (`coinfeat.py --mask`) equals the normal one (diff 0); record scores use exit < month start only, and S6 is rebuilt from the candidates with entry < month start only (masked rebuild, diff 0). The hindsight reference is a printed reference; its failure to beat the walk-forward cell is information (if the stop mechanism is unrelated to tape neither sorts), not a pipeline alarm.
- **G2 byte gate (engine):** `xk` with an empty row set = the stored cell byte for byte in 16 / 16 windows (RULEBOOK §3 G-off).
- **G3 independence:** for the headline skip lists on L1 and A8 the engine run with `xk` rows = the stored owned rows minus the listed coins, per trade (sym, sig, entry, exit, net); on failure the engine rows are the primary reading for skip cells.
- **G4 smoke slice first:** one window (`m02`, 48 base trades) before the 16.
- **G5 counts and pools:** the real pool size per month, coins and trades listed / cut per cell and month, no empty list; the §9 bar re-printed from the real pools.
- **G6 S6 coverage:** share of the 615 trades whose coin has ≥ 2 / 3 / 5 prior candidates; the dump cost; if S6 sees < 40 % of the trades the S6 cells read «unclear: blind», not «no».

## 11. Analysis plan (every cell frozen above; the order is by cost and nearness to working, never a guillotine)

| step | what | where | cost |
|---|---|---|---|
| R0 | cell-store search (incl. an `fa`-off cell for S6); the A8 root; window check 28.06–31.07 (FIX 12); G0; G6 coverage; feature table for one month; stage-0 persistence (descriptive) | srv + PC tables | minutes |
| R1 | feature table for 16 months + `P42_SYMS` pools; G1; S6 candidate dump (one engine pass if not stored, one process, lock `/data/p42-engine.lock`) | srv, python ≤ 1 process | minutes + ≈ 5 min (guess) |
| R2 | quintile table (measurement); the 23 cells post-hoc; twins; **family null (200 draws)**; monthly tables + robustness for the selected cells | srv, numpy | minutes |
| R3 | engine confirm: `xk` rows for the headline skip lists (L1 and A8), S1b and the top 3; G2, G3 | srv, one engine | ≈ 5 min |
| R4 | the reading by §12; critic of the result; verifier (another model) | — | — |
| R5 | stage 2 (own prereg, counted when opened): leave-one-out of C; size-up on the high-vol and illiquid fifths as cells; new-listing bucket ½; absolute-threshold lists fixed on pre-window tape (bars since 12.12.2024); weekly refit; ML walk-forward (LightGBM on all candidate events, 1 thread; claim form «из 100 сигналов верны N» + base rate); S6 with raw 24 h MAE from the tick store; sector lists; the post-small-loss pause (TK-945: 2025 cut 10 of 62 stops with 8 % of trades, flipped in 2026) | later | later |

Three stages of a rule (RULEBOOK §3): alone on the base K0N and on A8 · + each lever (the night skip and nc24 are in the base) · × combinations (C × S6, tilt × skip) — combinations are trials, counted when opened.

## 12. Reading rule (written before the run; labels, none kills or crowns a variant, В-282)

**First the grid, then the cell:** the 22 non-reference cells are compared with the family null (§7); a cell label stands «as one of 22» unless the best (Δ − T-match p50) lies above the family null's p95. Per cell, per line, per year: affected Δ (affected setups = trades with s ≠ 1 + knock-on rows; `affected.py`) in pp a month; paired 90 % day-block interval; the nulls (T-match per year, T-persist, T-rand, T-shuf, T-state printed); months with ≥ 3 affected setups; without the best month, the best coin, the top 5 / 10 trades and the top 5 coins; перехай, max stops in a row; the vessel split with n.
1. **«works at this definition»** (the В-267 bar for adopting): both years affected Δ > 0 and > that year's T-match and T-persist p95; pooled interval above 0; Δ ≥ 0 in ≥ 50 % of months with ≥ 3 affected setups; holds without the best month / coin and the top 5 trades; перехай ≤ base × 1.25; max stops in a row ≤ base + 1; **the thesis line in both years** (stops cut % ÷ trades cut % > long wins cut % ÷ trades cut %); and the family null does not explain it. Tilt and U cells carry the tag «leverage» and never enter the no-leverage ledger. Next: forward days after 10.12 (§6.4).
2. **«candidate»:** Δ > 0 in both years, > p95 in one and > p50 in the other → forward days, not a decision.
3. **«few trades»:** < 20 affected setups in a year.
4. **«plus, not distinguishable from random lists»:** net > 0 in both years, the twins not beaten.
5. **«unclear (sees ≥ X)»:** the interval contains 0 (pre-run floor per year: §9); X replaced by the cell's own half-width by amendment, never relabelled «works».
6. **«no money at this definition»:** Δ < 0 in both years with the pooled interval below 0.
7. **Known-outcome cells (S1, S1b skip / ×1.5; FIX 5):** they reproduce the numbers of §1.2 (S1b skip −0.34, ×1.5 +0.17 pp a month, 21 trades, 0 stops) and cannot reach «candidate» or «works» on these data; label «reproduced / not reproduced», check on forward days.
8. **«safe to adopt» (a risk-only change, FIX 10):** the lower bound of the paired day-difference ≥ −$5 each month (= −1.0 pp of the deposit, X set now) AND max DD below the DD p50 of the T-match twin (a random ½ list of the same trade count), not below the base (any ½ list lowers DD by construction); pooled Δ ≥ 0.
The 23 cells are ranked by affected Δ − T-match p50 to order the work; the rank cuts none. A cell found after the look (a better q, a split) is «found after the look» and gets its own prereg on days not yet seen. Each reading is placed in TP / FP / TN / FN by the critic with its checks.

## 13. Weak points of this protocol

- All seen data; definitions (10 % unit, 60 / 30 / 90 d windows, q levels, equal-weight composite, S6's min 3) are mine, partly chosen after TK-1026 / TK-1003; 23 trials against a bar of 0.5–0.75 pp pooled (1.3 pp in 2025): the honest expectation is «unclear» for most cells; the family null decides what a lucky cell is.
- Measured priors lean against S3 (flat stop share above MAE 2.5 %), for the opposite cells (high-vol fifth best Σ, illiquid fifth safest); S1 / S1b are known (§1.2); S4 / vol30 repeat TK-1003; the open part is S5, S6, C and the tilt.
- S1 / S1b / S6 are blind to coins with no history and to the first months (2025-08: 0 of 30 trades with ≥ 2 priors); new listings are size 1 by construction — where the owner's «характер» intuition may live (the youngest fifth holds 11 of 42 stops at entry, critic print): a false-negative risk, a stage-2 bucket.
- A relative quota lists 20 % in a calm month too; his «скорее разъебёт» may be an absolute trait.
- Size cells are linear post-hoc (no lot step, min notional, depth; a halved trade leaves capital idle; ×1.5 is leverage). The pool is the engine's window symbol list; delistings are not modelled. The list switches by signal month, the tables are by entry month (a few boundary rows).
- A8 rows and ceilings are on srv, not counted; the A8 side line is regime-dependent (TK-1036 result critic). The TK-1036 reader is on a branch, not on master.
- No unseen days: «candidate» waits for forward days (owner's data decision).

## 14. Development paths (none is a closure)

- **What works now:** the whole test is Python on stored rows plus the existing `xk` skip key (no Rust); the price of a wrong list is known (a random 20 % list loses 0.63 pp a month); tape scores see every coin with ≥ 30 days of bars.
- **Nearest to working (direction, seen data):** the opposite of the fear — after an own stop 0 of 55 stops; as a size-UP row (leverage, В-274) it is TK-945's candidate; its check is forward days, frozen now.
- **Next, in order of cost:** (1) S6 beyond the first pass: the coin's candidate record thickened by the 28.06–31.07.2025 warm-up and by raw 24 h MAE from the tick store; (2) the tilt per score and leave-one-out of C; (3) **the money side:** size-up on the high-vol fifth (H-371 sign, best Σ and most trail wins) and on the illiquid fifth (the safest at entry) as their own cells, leverage rows; (4) an absolute-threshold list with thresholds fixed on pre-window tape; (5) a **new-listings bucket** (< 60 d, size ½) for the coins every tape score leaves at size 1.
- **Outsiders that stay alive:** the post-small-loss pause (a regime lever, flips by year); sector / cluster lists; the owner's hand list as a table; ML on all candidate events.
- If a tape score sorts stops: the tilt as one «dynamic volume» rule, then forward days; ½ cells with a lower DD than the random ½ twin are «safe to adopt» candidates for the ledger. If only the opposite cells show: the character is real but on the money side — a size-up row, an owner question (В-274).
- Native size key in the engine (needs code) only after a size cell reaches «candidate».

## 15. Deviations / notes (before the run) and the critic's 12 items

- В-299 was read from the coordinator checkout (`kb/decision/В-299.md`, not in this branch): cited by number, not linked. Counts are on the stored TK-1003 rows (K0N, first-come, entry ≤ 13.11): 615 / 42 / +50.47 reproduces TK-1024. No engine run, no srv call; the Chronicle row H-409 is the only write outside the repository.
- FIX applied: **1** unseen read and R5 deleted (§5, §6.4, §11) · **2** family null (§7, §12) · **3** T-match / T-rand from the list's own pool, T-persist; `precount.py` §D re-run with membership persistence ρ and per-year bars (§9) · **4** falsifier and bar per year at the realised cut (§4, §9) · **5** S1 / S1b known outcome with expected numbers (§1.2, §12.7) · **6** minimal grid 23 + quintile table (§6.2, §6.5) · **7** tilt in stage 1 as the headline of lever 2 (§6.3, §6.5) · **8** S6 candidate-level record (§1.4, §6.2, §10 G6) · **9** A8 as a 2-cell side line (§5, §6.5) · **10** «safe to adopt» against the random ½ twin's DD (§12.8) · **11** G1 = masked-bar diff only (§10) · **12** start date reason and the 28.06–31.07 check (§5, §11 R0).
- **Implementation details fixed before the run (13.12.2026):** code `tools/p42/tk1040/` (`coinfeat.py`, `cells.py`, `read40.py`), srv `/data/tk1040/`. Pool of a month = the union of the symbol lists (`P42_SYMS`, `windows.sh`) of the windows owning entry days of that month; list size k = round(q × n_valid) of the valid pool coins (a score with n_valid < 10 in a month gives no list); T = the k riskiest, B = the k safest; risk percentile = rank / n among valid coins; C = mean of the five risk percentiles. The S6 / S1 pools are the valid coins of those scores. Quintile table: trades by the coin's pre-month risk quintile among valid pool coins. Months by entry month in the tables, by SIGNAL month for list membership. T-match: coins added in random order until the month's base trades cut reach the real list's count; T-rand: k random coins; T-persist: one random persistent score per draw ranks the pool every month (the family null uses the same generator); 400 draws, seed 1040; family null 200 draws, seed 10400; the per-cell bars inside the family null are the common random-list bars of the same action and q (exchangeable). T-state: the same number of trades cut by the highest `rng24` (`kb/task/TK-1003/data/rows.csv`). Hindsight reference: the same C list from windows ending at the month's END (`coinfeat.py --hind`). Warm-up (FIX 12): if the 2025 windows `y06` / `y07` run clean, their trades are the S1 / S1b / S6 warm-up only (never in the 615, never in a table).
- Filled along the way: date · what · why · effect.
