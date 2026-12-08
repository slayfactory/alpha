Amendment 2 to PS-1247 / PS-1250 — FINAL DESIGN, written 08.12.2026 BEFORE any model run (only data download and data prep have run: no model, no trade simulation, no outcome looked at). Includes all 19 fixes of the critic review `docs/research/reviews/tk965-protocol-crit-2026-12-08.md` (F1–F6, S1–S4, R1–R3, P1–P4, N1, N3, N4).

Owner (08.12, verbatim): «идея учиться весь памп и не останавливаться» · «идея получать опыт и учиться - ивент дривен» · «раз в минуту можно оставить если это необязательное решение а окно просто для принятие решений, при закрытии которого новое открывается» · «моделька будет действительно пользоваться вообще чем угодно? частичные входы, частичные выходы, трейлинги любые, ведение одной позиции вместо множества, или множества вместо одной» · «сразу делаем на раст движке супер оптимизированном алгоритмически» · «бери все 7 ядер и ебашь».

Replaces PS-1247 §5 (clock replay), §6, §7, §8, §9 and PS-1250 entirely. Kept from PS-1247: the pump (FIGHTUSDT), window W = 28.11 22:00 → 03.12 08:00 UTC with lead-in from 28.11 10:00, LightGBM hyper-parameters (150 trees, lr 0.05, 15 leaves, min_child 40, subsample 0.8, colsample 0.8, λ 1, seed 965), the $1,500 unit (margin $500 × 3), taker fee 3.15 bps / side.

## 1. Data and clock
- One forward event stream (`tools/pump/tk965_data.py`, CryptoHFTData binance_futures): every L2 book row (hour snapshot + every diff, chain pu = previous u checked), every trade, liquidations (forceOrder — Binance pushes ≤ 1 per symbol per second, so clusters are undercounted; stated), open interest (≈ 5 min REST rows), mark / index / funding (1 s). Sorted by provider receive time = the replay clock (when a live client knows the event). Exchange times are kept for book ↔ trade alignment.
- Completeness and book-reconstruction table per hour × type is part of the data card; hours with a chain break are flagged and the book is «unverified» from the break to the next snapshot (no decision points inside, no book-walk fills — fills fall back to the first opposite-aggressor trade ≥ +200 ms).

## 2. Decision points (events; all thresholds fixed now, every input < t)
Each event type has min spacing 1 s; globally ≥ 250 ms between decision points (N4). Rolling statistics are causal (window ending at t, exclusive) — no quantile of the full W (F4).
- E1 tape burst: taker $ volume over the last 5 s ≥ 3 × its rolling mean per 5 s over the last 30 min, and ≥ $2,000.
- E2 large taker order (trades with the same ms and side = one order): notional ≥ max($5,000, rolling p99 of order notional over the last 6 h).
- E3 liquidation: ≥ 3 liquidation prints in 10 s, or one print ≥ $10,000.
- E4 wall: within ±1 % of mid, one book message changes a level by ≥ max($20,000, 5 × rolling median level notional within ±1 % over 10 min); subtype eaten (removed and a trade printed at that price within the same 1 s), pulled (removed, no trade), added.
- E5 depth imbalance shift: |Δ imbalance| ≥ 0.30 within 5 s, imbalance = (bid − ask) / (bid + ask) notional within ±1 % of mid.
- E6 new rolling-24 h high or low (trade price; window clipped to the data start 28.11 10:00).
- E7 swing end: zigzag on trade prices with a 3 % reversal; the event is the confirming tick (F4).
- E8 own position: a fill of an entry leg; price within 0.25 R of the stop or the take (once per position per level).
- Heartbeat: no event for 60 s → a decision point (optional decision); any event resets the 60 s window.
- Sanity counting of events per hour (no outcomes) is allowed and reported; thresholds are not changed after it unless an event type fires < 1 / h or > 1 / s on average, then one fixed rescale ×2 / ÷2 is logged in §Deviations before any label is computed.

## 3. Orders and fills (R1–R3)
- R = the stop distance: k_sl × σ5, σ5 = std of 1-min log returns over the last 60 min × √5 (causal), floor 20 bps.
- Market entry / exit: arrives at decision time + 200 ms; filled by walking the reconstructed book at that moment for the full notional (VWAP of the levels taken); +1 bps extra slippage; fee 3.15 bps per side.
- Stop, trailing stop, take: resting «on the exchange», triggered by the first trade print at or through the level at any tick (not only at decision points); then a market order at trigger + 200 ms, book walk. One rule for take too (taker, no maker credit).
- Funding: every unit open at a fundingTime is charged / credited the funding rate × notional.
- Margin (R2): each unit carries its own isolated $500 margin at ×3; isolated liquidation if the adverse move reaches 32 % (1/3 − 1.3 % maintenance) — the unit is lost (−$500 − fees). Up to 3 units = up to $1,500 margin; death is per account (§6).
- Unit test: a decision at t gives identical outputs when every tick ≥ t is replaced by noise (F1).

## 4. Action menu (templates) and frames
- Entry: full / split-2 (½ now, ½ on a 0.5 R pullback) / split-3 (⅓ now, ⅓ at 0.5 R, ⅓ at 1 R pullback); unfilled legs are cancelled after 10 min or when the stop / take of the filled part triggers (F2).
- Exit: bracket (stop 1 R, take k_tp R) / volatility trailing (trail 1 R from the best price; initial stop 1 R) / partial (½ at take 1 R, rest trailing 1 R) / timeout only (stop 1 R as protection); every exit also closes at timeout H.
- Template = entry × exit × k_sl {1, 2} × H {5, 15, 60 min} × k_tp {1.5, 3} (k_tp only for bracket) = 3 × (1·2 + 3) × 2 × 3 = 90 templates × 2 sides.
- Frame = template + positions (one / up to 3 from new decision points / add 1 unit when open P&L ≥ +1 R, max 3) × size (fixed 1 unit / by confidence: 0.5 · 1 · 1.5 units by the tercile of the model's own past predictions) × pause (30 min after death or 3 stops in a row: on / off) × θ (enter if the predicted R > 0 and ≥ the model's own past-prediction quantile: 0 / top 50 % / top 20 %) (N1) = 90 × 3 × 2 × 2 × 3 = 3,240 frames. **128 drawn with seed 965** (S2) = the candidate set; A = the default frame (full · bracket · k_sl 1 · H 15 · k_tp 1.5 · one · fixed · pause off · θ 0).

## 5. Labels and models (shared across runs; F2, F6, N3)
- Label of (decision point, template, side) = the market outcome of one unit of the template from that point, in R, after fees, slippage and funding, clipped to ±3 R; usable at t only if its LAST fill (all legs, including a trailing runner) is < t — assert in code; unit test with a template whose last leg closes after t.
- Models depend on market data and the template only (not on a run's trades): one LightGBM regressor per (template, side) — only the templates used by the 128 frames + A. Features (all < t, rolling anchors, F5): returns 5 s / 30 s / 1 / 5 / 15 / 60 min; realized vol 1 / 5 / 60 min; taker-buy share 5 s / 30 s / 1 / 5 min; trade and volume rate vs 30-min mean; large-order share 5 min; book imbalance ±0.25 / 0.5 / 1 / 2 / 5 %, spread (ticks), depth ±1 % vs its 30-min mean, nearest wall above / below within 2 % (size, distance); liquidations count and $ by side over 10 s / 1 / 5 min; OI change 5 / 60 min (by receive time); funding rate, time to next funding, mark − index premium; distance to and time since the rolling-24 h high and low; current zigzag leg (% and duration); trigger event type.
- Refit: first fit when ≥ 200 labels have closed (K₀ = 200); refit each time 200 new labels have closed; the fit at T_r uses only rows with last fill < T_r (assert). PLACEBO permutes the labels only inside the set available at T_r (F6).
- Predictions are precomputed per (decision point × model) with the latest fit < t; a run is table lookups.

## 6. Runs (roguelike), frames chosen forward (F3, S1, P3, P4)
- Start points every 5 min from the first model fit to W end − 2 h. A run lives from its start to W end as a sequence of lives: a life ends at **death = account drawdown ≥ $300 from the life's peak (60 % of margin)**; open units are closed at market at death; the next life starts at once from 0. The $100 death is reported as a secondary line.
- Frame of a life = the candidate with the best score at the life's start (the roguelike meta-progress); the frame is re-chosen at each death. Score (S1) = Σ $ of the candidate's shadow-stream trades closed < t ÷ exposure-hours of those trades; ≥ 20 closed trades to be eligible; tie → fewer stops, then lower index; none eligible → A. Shadow stream = each candidate's own immortal account over W (no death) using the shared models. Dead runs are never the score base (F3).
- Death is checked at every unit close and every decision point with open units marked to the last trade price.

## 7. Variants (same stream, same start points; trial count — S2, S3, S4)
B (frames chosen forward + online models) · A (default frame, online) · C (frame and models frozen at the life's start) · LONG-ALWAYS and SHORT-ALWAYS (B's frame schedule, side fixed) · MOM / MR (side = sign / minus sign of the 5-min return, B's frame schedule) · RND (side- and hour-matched to B: B's long share and decisions-with-entry per hour; 200 seeds) · PLACEBO (B with labels permuted inside each fit set). Evaluated procedures = 9; candidates inside B's forward selection = 128 (one procedure). B's rank among the 128 candidates' forward shadow streams is reported (frame value, report only).
- **Transfer arm (S4), pre-registered, run on any FIGHT outcome:** EVAAUSDT (low 28.11 01:00 → high 30.11 20:00 UTC; W_E = 28.11 01:00 → 01.12 20:00, lead-in from 27.11 13:00): the same procedure; its start frame scores = FIGHT candidates' scores at the same clock time (only FIGHT data < t), then EVAA's own forward learning. Until EVAA is run, any FIGHT «works» is labelled «one pump, design chosen seeing its chart».

## 8. Metrics and report
- Runs: n, lives (deaths) per run, time to first death, mean run $ and $ per hour alive (P4), share of positive runs, runs with 0 trades counted separately; per-run equity curves saved.
- Immortal stream (the run from the first start point): trades, WR, Sharpe (hourly P&L), wins n·$, stops n·$, small minuses n·$ (separate lines), max stops in a row, max minuses in a row, R:R, перехай in hours; long and short sides separately (S3); trade-by-trade list in the DB.
- By the 3 equal time thirds of W (P2; named rise / top / rebound for reading: 28.11 22:00–30.11 13:20 · –02.12 00:40 · –03.12 08:00) and the experience curve (12-h buckets of entry time; mean run $ by 12-h buckets of start time).

## 8a. HOLD — the headline benchmark (a target, not a verdict gate)
Owner (08.12, verbatim): «нормальная бенчмарка - просто холд переторговать. мне нравится» · «а это будет бенчмарка всего лишь. не то ща что надо заступить, а к чему надо стремиться изо всех сил».
- HOLD = one $1,500 unit long from the run's start point (market entry by book walk, fees, funding), same death rule ($300 from the life's peak → closed, the next life re-enters long at once), to W end.
- Reported first, per run model vs HOLD: run $, $ per exposure-hour, max drawdown, time alive / lives; share of runs where the model beats HOLD; **share of HOLD captured = model $ / HOLD $** per run (distribution) and per time third (rise / top / rebound). Not part of the verdict rule.

## 9. Verdict (B, whole W, forward)
**Works** iff all: (1) mean run $ > 0 AND share of positive runs > 50 %; (2) immortal stream: 90 % block bootstrap by 1-h blocks, lower bound > 0; (3) mean run $ > RND p95 AND > LONG-ALWAYS AND > MOM AND > MR; (4) B − PLACEBO paired mean run $ by start point, 90 % bootstrap of 4-h blocks, lower bound > 0 (P1); (5) stream without its top-3 trades > 0; (6) stream Σ $ > 0 in ≥ 2 of the 3 time thirds. **Does not work** iff mean run $ ≤ 0 or ≤ RND p50. Otherwise **unclear**. No per-trade t-statistics; blocks only.

## 10. Engine
Rust module `src/pump/` (one modular system; reuses the repo's crates and conventions): one pass over the stream builds the book, features, decision points and labels; the fill engine alone uses a future first-touch index (query time q → answer ≥ q, assert; F1); runs = lookups over precomputed (decision × model) predictions. LightGBM training in Python (`lightgbm` lib) on the Rust feature table; inference results read back by Rust. Compute on srv: one systemd-run unit, CPUQuota 700 %, CPUWeight 1000, MemoryMax 8G.
