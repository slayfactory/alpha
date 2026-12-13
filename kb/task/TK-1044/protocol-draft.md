# TK-1044 — entry / selection levers from three third-party systems: protocol DRAFT v1 (13.12.2026; NO run yet; the critic reads it next)

**Status.** Draft v1. Not registered: after a critic PASS the sections go to the Chronicle (`chron.py protocol new P-42-entry-select`, `chron.py psec add … --prereg`); until then nothing here is immutable and no Chronicle row is written. Hypothesis rows exist: **H-381 / H-382** (base quality; SRC-001), **H-389** (tighten after a stop streak; SRC-002), **H-394** (tape hang then burst; SRC-002). Everything below is **seen data** (the 615 base trades were read by TK-1024 / 1026 / 1028 / 1036); the numbers come from `kb/task/TK-1044/data/precount.md` (`precount.py`: stored rows only, no engine run, no srv call). Report form: owner decision В-299 (monthly table + robustness block; averages secondary). Split: this card = the ENTRY / SELECTION part; the exit levers H-383 and H-407 are TK-1045 (parallel), not touched here; the coin-level lists and size scale are TK-1040 (parallel branch): overlap in §1.4.

**Owner words (verbatim, 13.12.2026; decision В-301 is in the coordinator checkout, not in this branch).** On the first of six levers he did not follow: «я вот это не понял» · «остальное в целом делай прикольное». His vessels frame (12.12): «уменьшение количества монет путем зажимания фильтров либо уменьшение объёма на какие то сетапы или сенсорные штуки либо повышение объёма на что то …».

| his word | our definition | decides? |
|---|---|---|
| «уменьшение количества монет путем зажимания фильтров» | skip a set of setups (size 0), the set chosen by a score known at the signal time | yes: action 1 |
| «уменьшение объёма на какие то сетапы или сенсорные штуки» | size ½ on the same set (the sensor sets are B1–B6, the setup sets A1–A8, C1–C3) | yes: action 2 (arithmetic of the same set) |
| «повышение объёма на что то» | ×1.5 on the opposite set; = position above the deposit = leverage (В-274), a SIDE column named as such, never the headline | yes: action 3 (side) |
| SRC-001 R03 «чем дольше и уже сжатие, тем сильнее выход» (his) | OURS: base = the last 360 closed minutes under the level; long = minutes back while the range stays ≤ 0.25 × the coin's usual day range; narrow = the 360-min range ÷ the usual day range; quiet = the 360-min quote volume ÷ ¼ of the usual day volume; the 360 is his number from IM-R05 «проторговка >6 часов» (SRC-002), the rest is ours | yes: lever A |
| SRC-002 V10 «3. Лента зависла перед хаем; 4. Ускорение» and V11 «На замедлении ленты» (his) | OURS: hang = print rate of the minute before the last 10 s ÷ the rate of the 5 min before it; burst = taker-sell print rate of the last 10 s ÷ the rate of the minute before; terciles are ours | yes: lever B |
| SRC-002 P08 «Если идёт луз стрик → ужесточение параметра отбора монет и паттерна» (his) | OURS: «streak» = ≥ 2 stops of the base closed in the last 7 days (any coin); «tighten» = skip the entries whose own grade (Q or BURST) is below the median while the state is ON; «N in a row» is empty in our base (§1.2) | yes: lever C |
| H-382's note: the opposite prior (SRC-007, TK-1043: a long consolidation is a manipulation that returns) | the same sets read with the opposite action; both signs are cells | yes, counted in the same pass |

## 1. VESSELS row

| field | content |
|---|---|
| vessel | fewer coins (skip) · size down (½) · size up (×1.5, leverage, side) · price paid: long wins and idle capital |
| reason | **guess**: (A) a break out of a long, narrow, quiet base meets less overhead supply, so the 2.5 % stop is hit less often than after a drift down the book; (B) a print rate that thins at the level and then bursts marks a break that the tape carries, while a limit filled on thin prints without a burst is a drift; (C) stops cluster in a bad regime, so entries after a cluster should be graded harder. Each reason has an opposite (SRC-007 for A; H-243 found no stop enrichment for a burst; the stage-2 count of §1.2 reads C the other way): all are measured |
| size of the move | not claimed; base +3.15 pp a month (K0N + e, 615 trades, 16 months, $500 → +$15.8 a month) |
| ceiling (counted, §1.2) | every stop removed +4.08 pp a month. Hindsight skip of the worst 10 / 20 / 30 % of the trades +4.46 / +5.20 / +5.68 (all 42 stops are already inside the worst 10 %); a random set of the same size −0.32 / −0.63 / −0.95. ×1.5 on the best 30 % +4.14 (leverage). **Lever C: the 4 stops among the entries after a cluster = +0.32 pp a month; skipping that whole entry set measured −0.93** |
| rung | the gap of the base to the 4 % rung is +0.85 pp a month; the target is the SUM of levers (ledger), never one task's bar |
| opposite direction | every set has its mirror set (top ↔ bottom of the same score) and the mirror action (skip ↔ ×1.5): counted in the same pass (21 cells, §6.5); for C the opposite is «more size after a cluster», printed from the same set |
| data | stored base rows (sig, ent, ext, pct, cl, vol30, liq30, rng24, pre24 from `kb/task/TK-1003/data/rows.csv`); 1-minute bars with quote volume (`/data/bars/m42`, since 12.12.2024) for A; the tick store with the taker side (`tools/p42/tk985/ev_tape.py`, the TK-1037 reader) for B; stop times from the rows for C. The book is not needed: no wall, no density is claimed (В-272) |
| tail read | §1.3 (В-293): a selection lever is read against the stop tail; stops are not enriched in the fat-tail bucket, so a pre-entry grade cuts stops only if it correlates with the entry's own 2.5 % reach, not with the coin's pump tail |

### 1.1 What was read first (all pre-В-282 labels are directions, not closures)

- **Lever A.** H-246 (compression of the last 5–15 min): TK-874, range ratio top 20 % skip A1 +266 / A2 −11 $ on the old K0N of that time (TK-886 re-read: fail → pass in the second half); only the activity form held. H-280 (NATR compressing): TK-756 L-561, none of 9 rows passed PS-1093. The engine key `nq / nr / nb` (`keys.tsv:58-60`, `data.rs:921`) skips by the ATR ratio of a short window to a base window: a coin-level volatility squeeze, not the base's length, width in a typical-day unit or volume. H-371 (a 24-h move ≥ 35 % earns most; found after the look, ≈ 52 looks) is the nearest size-up and a twin of A (A-T cells use rng24). H-415 (SRC-007): the opposite sign of the same object.
- **Lever B.** H-243 (burst before the break): TK-849 (W5 K3 Z0,6 fires on 77 % of breaking and 82 % of non-breaking trades, 15 of 17 stops fire; AUC 0,43–0,52), TK-872 (static, 436 trades), TK-886 (H2 burst, 0 of 5 cells pass, stop enrichment 0,92–1,00×); old base K0N, a zone before the touch, a skip-not-fired action. **New here:** the hang → burst PAIR measured at the trigger against the previous minute, on the current base, with the action on BOTH sides and a size row; TK-1037 saw taker flow on 367 / 367 retests and read it for the retest family, not for the base entry.
- **Lever C.** H-206 (a cluster of stops → pause): TK-673 L-285, 32 stops in a 55-day band against ≈ 23 expected (P 1 %), one episode, arb-era base, no rule tested. The engine has the time-only pause `s_glob / w / ww` (`run.rs:366-368, 427-442`; the engine default `Params::base()` is 4 stops in 10 min → 60 min pause, `params.rs:1205`, and the cell line does not set it; R0 reads the cell's fingerprint; with the base's longest run of 2 stops in a row it cannot have fired) and the per-coin streak `m_stops / mm_min`. TK-917 / TK-945 (per-coin post-stop rules): 0 of 19 hold, «stop in 90 d → ×1.5» a candidate; H-124 / H-301 (size ladder by score, TK-896: breaks at a 13-trade bottom, negative in 2025).
- **Overlap with TK-1040** (parallel, per-coin monthly lists and tilt; its S4 liquidity and S5 volatility scores): A uses `vol30` and `liq30` only as unit scales; the sets here are per SETUP at its own signal time, not per coin per month. The descriptive overlap table (Spearman of Q with vol30, liq30, rng24, pre24) is printed in R2 so that the ledger adds the two only after the overlap is counted (RULEBOOK §1).

### 1.2 Counted ceiling and the premise of C (stored rows, measured; `precount.md`)

Base `x_e25_cn` (K0N + e, stop 2.5 %, first-come, one position at a time), entries 01.08.2025–13.11.2026: **615 trades** (2025: 247, 20 stops, +15.26 % = +3.05 pp a month over 5 months; 2026: 368, 22 stops, +35.21 % = +3.20 over 11), 290 coins; Σ % of the deposit: wins 334 · +145.29 · small minuses 239 · −29.51 · stops 42 · −65.31 · NET +50.47 = +3.15 pp a month (÷ 16). Base metric set (measured): **перехай 49 days** (exit-day axis) · max DD 7.98 % ($39.9) · WR 54.3 % · monthly Sharpe 3.12 · months ≥ 0: 12 of 16, worst month −2.1 % · max stops in a row 2 · max minuses in a row 9 (reconciles with VESSELS § 5: DD 8,0 %, перехай 49). Entry − signal = 4 ms on 605 of 615 rows (max 91 ms): **the decision time D is the signal time, all sensors end at D**.

**The premise of H-389, counted once on ONE frozen definition** (the definition was fixed from the outcome-free state sizes of §D of `precount.md`: the shortest window with ≥ 2 stops that gives ≥ 60 entries; sizes: ≥ 2 stops in 72 h → 13 entries, in 7 d → 101, ≥ 3 in 7 d → 13, ≥ 3 in 14 d → 110, ≥ 1 in 24 h → 62; two stops in a row 2 pairs against 2,9 expected, three in a row 0): the 101 entries made after ≥ 2 stops of the last 7 days have **4 stops (4,0 % against 6,8 %), 41 small minuses, 56 wins, NET +14,80 %**; the other 514 have 38 stops (7,4 %), NET +35,67 %. A random placement of the 42 stop labels inside each month gives ≥ 4 stops among those entries in 91 % of draws (p50 6, p95 9). **So the base shows no cluster of stops at this definition: the premise of H-389 is not supported, leaning the other way (measured, seen data, noise-sized: 4 against ≈ 6).** Skipping the set measures −0,93 pp a month (½: −0,46; ×1,5 on it: +0,46, leverage). Lever C is therefore run as a sized, counted cell (C1 is a known outcome that the replay must reproduce), not as an expectation of money.

### 1.3 Tail read first (В-293)

TK-1026 (raw 24 h, no stop, no take; the same 615 entries): mean MAE 13,9 %, MFE 10,9 %, MAE ≥ 30 % in 11 % of entries; own-life MAE 0,59 %. TK-1040 `precount.md` §G on its branch (stops by raw 24 h MAE bucket, measured): < 2,5 % 128 trades / 0 stops · 2,5–6 % 153 / 15 · 6–10 % 100 / 5 · 10–20 % 106 / 12 · 20–30 % 63 / 6 · ≥ 30 % 65 / 4. The stop share is flat above MAE 2,5 % and lowest on the fattest tails: the parabolic rise comes after our exit. So a pre-entry grade can cut stops only if it sees the first-hours reach of the coin after the signal, which a base shape or a print rate would see only through «this break carries»: the cut is read by **stop enrichment** (stops cut % against trades cut %), never by Σ alone (RULEBOOK §4).

### 1.4 Exists / new / cost (RULEBOOK §2: compute only the delta)

| item | state |
|---|---|
| stored base rows and the first-come reader; `tools/p42/affected.py` (`stratified_draw`, `year_read`, `verdict`); `tools/p42/tk1036/robust36.py` (В-299 monthly table + robustness block) | exists: import, no copy |
| skip of a setup in the engine | **exists, no code**: `xk=<cell>` + the `P42_XE` rows `cell,sym,sig_ms,t_ms` (`keys.tsv:105`, `src/breakout/params.rs:394-396`, `src/breakout/tick/xe.rs:1-53`, `src/breakout/tick/run.rs:818-822`: «the bot does not trade the setup (no order, no slot)», so the slot goes to the next candidate) |
| the table filter `fa / fo / fv / fu` (`keys.tsv:161-164`, `ftab.rs:270-306`) | exists but the base already uses its one key (`fa=s0004 fo=hi fv=0.5 fu=1`, `tools/p42/tk985/cells3.txt:1`): the skip goes through `xk`, not `fa` |
| size per setup | **no engine key** (`NOTIONAL_U = 500_000_000`, `trade.rs:16`; `ftab.rs:55-56`: «the engine has no size key — the bot multiplies the net of S1 trades by it», live column `zm`): every size cell is **linear post-hoc** on the stored row (fees are % of notional, so the scaling is exact for fees; lot step, minimum notional and depth are not modelled). A native size key = Rust, ≈ 60 lines (guess), NOT in this draft |
| a streak-conditioned filter | the engine has only the time pause (`Book::gstops`, `gpause_until`, `run.rs:366-368, 427-442, 477`); a «tighten by a grade while the state is ON» key = Rust in `Book::reject`, NOT in this draft: the draft replays the state in Python on the stored rows (exact for the taken set, no replacement trade), and the engine confirm uses `xk` rows |
| per-coin tape sensors in the engine | `src/breakout/feat/flow.rs` has window flow statistics for the feature tables; a live hang / burst counter needs O(1) ring counters per coin on event time (no wall clock, no allocation) = Rust, not now |
| base-shape features A1–A8 | **new Python** `tools/p42/tk1044/probe_base.py`: reads `/data/bars/m42` through `tools/p42/tk1003/feat.py` `Coin.span` (OHLC) and `Coin.day(d)[4]` (quote volume) |
| tape sensors B | **new Python** `tools/p42/tk1044/probe_tape.py`, the `sensors()` pattern of `tools/p42/tk1037/probe.py` (`T.Store.span`, taker side `b`) |
| cells, nulls, family null, replay of C, tables | **new Python** `tools/p42/tk1044/cells44.py` (thin: weights on the stored rows) |
| code in total | Python ≈ 450 lines (guess); **no Rust, no new binary** |
| cost (srv) | tape: 615 rows × one 6-minute span of a coin-day tick file ≈ 1–3 s each (guess; the 20-row smoke slice measures it) = 10–30 min on one thread, ≤ 2 GB; bars ≈ 5 min; cells + 2000-draw nulls + 1000-shuffle family null: minutes of numpy; engine confirm: ≤ 8 cells × 16 windows (TK-1024: 96 cells × 16 windows in 270 s, so ≈ 1 min, guess). One engine at a time, `systemd-run`, `MemoryMax`. Nothing on the PC |

## 2. Question and decision

Does a grade known at the signal time — the shape of the base under the level (A), the print rate hang then burst (B), a stop cluster of the last 7 days with a grade tighten (C) — cut stops and small minuses of the K0N + e base by more than it cuts long wins, beyond random sets of the same size and beyond shuffled scores, in both years? Decision it feeds: whether any of the three enters the ledger as a lever (skip, size down) and whether a size-up part (leverage) goes to the owner as a question. The result is a label with development paths (В-282), never a closure.

## 3. Thesis (one line)

We see, at the signal time D, the 6-h base under the level (how long, how narrow, how quiet), the tape of the last minute (hang, then burst) and the stops of the last 7 days; we skip or halve the weak third (or the state); money comes (guess) because a break out of a long quiet base or on a burst carries to the 2,5 % stop less often than a thin drift into the level, so the set removes stops and small minuses at a smaller price in long wins. Measured priors: no stop cluster at C's definition (§1.2); H-243's burst skip had no stop enrichment on the old base; A's sign is open (SRC-001 against SRC-007).

## 4. Hypotheses and refutation (at THIS definition; labels, not closures)

Hypotheses for the info columns (Holm / DSR; methods and q levels are not hypotheses): **H-381 / H-382 (A, one row), H-394 (B), H-389 (C)** = 3; the cells are the trial counter (§6.5). **Falsifier with numbers, per headline cell (§11):** in either year the stops cut are ≤ the p95 of the random-set stop cut at the cell's own n (30 % set: ≤ 9 of 20 stops in 2025, ≤ 10 of 22 in 2026; pooled ≤ 17 of 42; `precount.md` §C) OR the affected Δ is ≤ that year's random-set p95 (30 % set: +0,69 pp a month in 2025, −0,09 in 2026, pooled −0,14) — then at this definition the grade does not separate the stops from the wins: the label is «not distinguishable (sees ≥ X)». For C the falsifier is already half met by the count of §1.2 (4 stops at ≈ 6 expected): C2 / C3 are read as sized cells.

## 5. Data

Stored first-come rows of `x_e25_cn` (the TK-1003 `rows.csv`, 615 rows, columns `sym, sig, ent, ext, day, kind, cl, pnl, pct, vol30, liq30, rng24, pre1, pre4, pre24`); the srv stored cell `/data/tk1000/p/run/x_e25_cn` (16 windows) for G0 and the engine confirm; bars `/data/bars/m42` (OHLC + quote volume, minute store since 12.12.2024); ticks with the taker side through `ev_tape.Store` (2025 / 2026 roots). Window: entries 01.08.2025–13.11.2026 (16 months; 2025 = 5 months, 2026 = 11). **No unseen day exists** (data end 10.12.2026; the 27 days 14.11–10.12 were read once by TK-1036 / PS-1381): every number is «seen only»; a candidate waits for forward days after the collectors are restarted (the owner's data decision). Fee: Bybit VIP 3 futures maker 1,4 / taker 3,5 bps per leg by order type (the base line, 10 % rebate where the engine applies it), slip 1 bp, delay 4 ms; position = deposit, no leverage; money = % of the $500 deposit (× 5 = $).

## 6. What is frozen

### 6.1 Decision time and causality

D = `sig` (ms) of the stored row. Bars: only minutes closed before the signal minute, i.e. ≤ ⌊D / 60000⌋ − 1. Ticks: only prints with T ≤ D (the trigger print included: the engine sees it at D and the order leaves 4 ms later). A score is «no value» when the coin lacks `vol30` / `liq30` (< 10 usable days in the 30 before the entry day), when a UTC day of the look-back is ABSENT from the bar store (absent ≠ a minute without a trade: a zero minute inside a stored day is real quiet and stays), or when the tape of the span carries a gap flag (`okd`): the trade stays in the base, is in no set, and is counted per cell (a missing value is never a zero, and the quietest coins are not dropped for being quiet).

### 6.2 Lever A — base quality (H-381 / H-382); units from the coin's own 30 days (`vol30` = median daily (high − low) / open in %, `liq30` = median daily quote volume, as stored)

- **NW** (narrow) = (max high − min low over the last 360 closed minutes) ÷ min low × 100 ÷ `vol30`; smaller = tighter.
- **LB** (long) = the longest trailing window of k closed minutes, k ≤ 1440, whose range ÷ min low × 100 ≤ 0,25 × `vol30` (0 if even the last 30 minutes exceed it); minutes without a trade count as inside the range.
- **BV** (quiet) = quote volume of the last 360 closed minutes ÷ (`liq30` ÷ 4); smaller = quieter.
- **Q** = the mean of the three pooled mid-ranks (rank of −NW, of +LB, of −BV) over the rows with all three. Cuts are RANK cuts on the pooled label-blind marginal of the 615 rows (a rule, never read from an outcome); the values land in `cuts.json` with its sha256 before any join.
- Sets (30 % by rank): A1 Q weakest · A2 Q strongest · A3 NW widest · A4 NW tightest · A5 LB shortest · A6 LB longest · A7 BV loudest · A8 BV quietest. The H-381 class split (compressed «зарождение» vs continuation «разгон») is read as the descriptive 2 × 2 table Q-strong / Q-weak × `pre24` sign (no cell); his class-specific time exit (12 vs 6 bars) is an exit parameter and goes to development paths (§14).
- Twin by price alone (volatility): A-T1 = `rng24` top 30 %, A-T2 = `rng24` bottom 30 % (stored 24-h range at the entry).

### 6.3 Lever B — tape hang then burst (H-394); prints of the coin, taker side from the tick store

- **BURST** = (taker-sell prints in (D − 10 s, D] ÷ 10 + ε) ÷ (taker-sell prints in (D − 70 s, D − 10 s] ÷ 60 + ε); **HANG** = (all prints in (D − 70 s, D − 10 s] ÷ 60 + ε) ÷ (all prints in (D − 370 s, D − 70 s] ÷ 300 + ε); ε = 0,01 prints / s. Counts, not notional (H-394 says «print rate»); notional is a side column.
- Sets (30 % by rank, label-blind pooled marginal): B1 BURST lowest (his «limit sitting at the level with no burst»: the skip / size-down set) · B2 BURST highest · B3 HANG highest (the tape did not hang) · B4 HANG lowest (hung) · **B5 = B4 ∧ B2** (his full condition) · B6 = B3 ∧ B1 (its opposite). B5 / B6 are ≈ 9 % of the rows if the two are independent (≈ 55 trades): printed with the realized n.
- Twin by price alone: B-T1 = |price change of the last 10 s| lowest 30 %, B-T2 = highest 30 % (a fast fall into the level is the break itself).
- **The burst coincides with the break by construction** (the engine's entry IS the trigger print): the twin is the check that BURST is more than the speed of the approach (RULEBOOK §1: «its twin by price alone»).

### 6.4 Lever C — stop state (H-389)

ON(i) = the number of base stop trades with exit time in (ent_i − 168 h, ent_i) is ≥ 2 (stops closed before the entry; any coin). **C1** = every ON entry (the pause form; known outcome −0,93 pp a month) · **C2** = ON ∧ Q ≤ median (the «tighten by the best available grade» cell, his H-389 proper) · **C3** = ON ∧ BURST ≤ median (tighten by the tape grade). The state is re-played exactly in entry order: a skipped trade closes no stop, so the state after it is that of the modified path (no replacement trade; the engine confirm measures the knock-on). C2 / C3 depend on A / B: a grade that is blind makes C2 / C3 an interaction test only, and is printed as such.

### 6.5 Actions, trial counter (written before the run)

Every set S has three actions, all linear on the stored row `pct`: **skip** (S → 0; the headline), **½** (−½ Σ_S, the same set at half the price: arithmetic, not a trial), **×1,5** (+½ Σ_S, leverage 1,5, side column). One trial = one set.

| group | cells | n |
|---|---|---|
| A (H-381 / H-382) | A1 … A8 | 8 |
| A twin (volatility) | A-T1, A-T2 | 2 |
| B (H-394) | B1 … B6 | 6 |
| B twin (price alone) | B-T1, B-T2 | 2 |
| C (H-389) | C1 (known), C2, C3 | 3 |
| **trial counter** | **21 cells; 3 hypotheses; looked so far: the 6 outcome-free state sizes of §D and the one premise count of §E (= C1) in `precount.md`** | **21** |

Neighbours (a titration with a thesis, only for a cell that reaches «partial» or better): the same score at q = 20 % and 40 %, ≤ 2 cells per lead, ≤ 3 leads → **maximum 27 cells**; a lead beyond that is listed, not run. Size sets of the joint cells (B5 / B6) are their realized n. **Known-outcome cell:** C1 skip must reproduce −0,93 pp a month (gate G0); it is a check of the machine, never a result. Controls beside the cells: the plain base, the random same-count sets (§7), the shuffled scores (§7).

## 7. Twins and nulls (beside EVERY cell)

1. **Same-count random sets** (RULEBOOK §3; `affected.stratified_draw` / `year_read`): 2000 draws (≥ 400 required), stratified by entry month, from the 615 base trades (C2 / C3: from the ON entries, stratified by month where the month has enough ON entries; a short draw → «нулевая неполная», never a label). Reported per year: p5 / p50 / p95 of Δ and of stops cut. Pre-run values for a 30 % set (4000 draws, seed 1044): pooled p5 / p50 / p95 −1,73 / −0,95 / −0,14 pp a month; stops cut p50 / p95 12 / 17; 2025 Δ p95 +0,69, stops cut p95 9; 2026 Δ p95 −0,09, stops cut p95 10.
2. **Family null — shuffled scores:** 1000 within-month permutations of the whole score vector across the trades (all scores permuted together, so the correlations between A, B scores and between cells are kept; the state of C is fixed). For each permutation all 16 score cells (A1–A8, B1–B6, C2, C3) are recomputed; we print the number of cells that reach «partial» or better and the best Δ − p50, observed against the null 5–95 %. This is what a lucky cell of a 21-cell family looks like.
3. **Twins by price alone:** A-T1 / A-T2, B-T1 / B-T2 (§6.2, §6.3); a cell that is positive but does not beat its twin is «плюс, не отличим от волатильности» (RULEBOOK §4), never «не работает».
4. **Opposite action and mirror set** per cell, printed from the same table (the stop-enrichment of the mirror set is the check of the sign).
5. **Year-transfer sensitivity (the walk-forward element):** the cuts re-fitted on the OTHER year's marginal (read 2025 with 2026's rank cuts and the reverse), printed as a sensitivity row beside the frozen cell; it is not a trial.

## 8. Metrics (RULEBOOK §5 + В-299)

Line 1 of the report: its line in trading words + the number. **First number = перехай** (days to a new P&L high, exit-day axis, naming the axis), beside it DD $ and %, WR, Sharpe (monthly), max stops and minuses in a row, n of each, R:R, against the base (49 days, 7,98 %, 54,3 %, 3,12, 2, 9). Stops n · % and small minuses n · % as two lines, wins n · %, NET; by year and month; avg win and avg loss each with its count; never a median or a mixed per-trade mean. **В-299 form for the base, the three headline cells and every cell that reaches «partial» or better:** the monthly table (per entry month: P&L % of the deposit, Δ vs base, WR, n, stops n, small minuses n, max DD inside the month), the robustness block (share of months ≥ 0 and months beating the base, worst month and worst 3-month window, перехай and the longest recovery after the max DD, monthly Sharpe and std, the result without the top 5 / top 10 trades and without the top 5 coins, the parameter neighbourhood: plateau or spike, each quarter separately), and a group result = the trade-by-trade list of the set + the sum without its top 3. Every other cell gets the compact row (per year Δ, stops cut vs trades cut, p50 / p95, label). Δ and the null in pp a month at position = deposit; ×1,5 rows say «leverage 1,5». «Safe to adopt» (a cell that only cuts DD or cost): the lower bound of the day-block (7 d) 95 % CI of the Δ is ≥ −$2,50 a month, X set here before the run. Labels: measured / model / guess.

## 9. What the bar can see (counted on stored rows, `precount.md` §C; random sets, 4000 draws, seed 1044)

| set size | random-set pooled Δ p5 / p50 / p95 (pp a month) | the bar sees an excess over p50 of ≈ | stops cut p50 / p95 | 2025 Δ p95 | 2026 Δ p95 |
|---|---|---|---|---|---|
| 10 % (62) | −0,81 / −0,31 / +0,20 | 0,5 | 4 / 8 | +0,81 | +0,26 |
| 20 % (123) | −1,33 / −0,64 / +0,06 | 0,7 | 8 / 13 | +0,81 | +0,13 |
| 30 % (183) | −1,73 / −0,95 / −0,14 | 0,8 | 12 / 17 | +0,69 | −0,09 |

So a 30 % set must cut ≥ 18 of the 42 stops (enrichment ≥ 1,4×) and lose almost no long wins to be seen; the effect sizes of three independent third-party systems with no trade sample (SRC-001 / 002 carry none) are unknown, so **most cells are expected «not distinguishable (sees ≥ ≈ 0,8 pp a month)»**; B5 / B6 and C2 / C3 (≈ 55 / 50 / 20 affected trades a year) are expected «мало сделок» in at least one year. The family null decides what a lucky cell is.

## 10. Gates (before any number)

- **G0 base reconciled:** the 615 rows of `rows.csv` equal the srv stored cell (`/data/tk1000/p/run/x_e25_cn`, 16 windows) row by row (sig, ent, ext, pct to 1e-6): NET +50,47 %, 42 / 239 / 334; перехай 49 days and DD 7,98 % reproduce (done on the stored rows in `precount.md`; the srv side is R0). C1 skip reproduces −0,93 pp a month.
- **G1 causality:** a unit test with a planted print at D + 1 ms and a planted bar of the signal minute: the score must not change; assert max tick time ≤ D and max bar minute ≤ ⌊D / 60000⌋ − 1 on every row; counts of «no value» rows per score printed.
- **G2 label-blind:** the probe files carry `id, sym, sig` and scores only, no outcome column; `cuts.json` + sha256 are written and committed BEFORE the join with `pct`, `cl` (the TK-1037 pattern); the label marginals are computed in a separate file.
- **G3 smoke:** a 20-row slice measures the time per row and the coverage; a run of the whole reading on a PERMUTED score must land inside the null band (the machine does not manufacture edges).
- **G4 engine confirm of a skip:** for the headline cells and every cell with a label ≥ «partial», the `xk` rows → one engine pass of the 16 windows with the frozen binary; non-affected trades byte-equal to the stored cell (`affected.check_identity`); the engine's affected Δ (knock-on trades included) is printed as a second line beside the post-hoc one.

## 11. Analysis plan (every cell frozen above; order = cost, then nearness to working; never a guillotine)

R0 smoke + G0 / G1 / G3 on srv → R1 label-blind probes (`probe_base.py`, `probe_tape.py`) → `scores.csv` + `cuts.json` (sha256, committed) → R2 readings: descriptive quintile tables of NW, LB, BV, Q, BURST, HANG (n, stops, small minuses, wins, Σ %, per year; a measurement, not a cell), the Q × `pre24` 2 × 2 table, the overlap table (Spearman with vol30, liq30, rng24, pre24), then the 21 cells vs the nulls of §7 and the family null; monthly tables and robustness blocks (§8) → R3 engine confirm (G4) → R4 critic of the result, then the verifier. Headline cells named before the run (their own full В-299 report): **A1** (skip the weakest bases), **B1** (skip the no-burst third), **C2** (tighten by Q after a cluster); their mirror actions and mirror sets are printed beside.

## 12. Reading rule (written before the run; labels, none kills or crowns a variant, В-282)

Per cell, per year (2025 = 5 months, 2026 = 11), at its realized n: Δ against the same-count null p50 / p95 and the day-block CI.
- **«кандидат»** (RULEBOOK §4): Δ > 0 in both years, > p95 in one and > p50 in the other → forward days (not a decision).
- **«partial»**: pooled Δ > the pooled null p95 but one year fails; **«reversed»**: the mirror action or the mirror set would meet «кандидат» (a lead found after the look: its own prereg, never a pick).
- **«мало сделок»**: < 20 affected setups in a year (the cell is described, not labelled); **«not distinguishable (sees ≥ X)»**: the rest, X the visible excess of that n.
- A skip set is judged by stop enrichment (stops cut % vs trades cut %) and by the vessel lines separately: **cutting stops and small minuses is a result even when Σ stays flat** (RULEBOOK §4, В-263); a cell positive but not above its twin = «плюс, не отличим от волатильности».
- The group: the observed number of cells with ≥ «partial» against the family-null expectation (5–95 %); at or below its p95 the family is «not above the noise» (TK-1037 form). Holm and DSR are info columns.
- «Работает» (В-267) is the bar for adopting a cell, not for keeping the idea: both years Δ > 0 and > null p95, CI > 0 in one year, Δ ≥ 0 in ≥ 50 % of months with ≥ 3 affected setups, holds without the best month and coin, перехай ≤ base × 1,25 and max stops in a row ≤ base + 1; none of this is reachable without forward days on «seen only» data.

## 13. Weak points of this protocol

- **All seen data.** The 615 trades were read four times (TK-1024 / 1026 / 1028 / 1036); 21 cells against a bar of ≈ 0,8 pp a month: expect most cells «not distinguishable». TK-1036's A8 L1 («candidate» on seen data) came out with the opposite sign on the 27 unseen days: a seen-data lead is a direction, not a finding.
- **Every definition of A and B is ours:** 360 min (his number, IM-R05) but 0,25 × vol30, 1440 cap, the quiet unit liq30 / 4, the 10 / 60 / 300 s windows, ε, the 30 % rank cuts, the median of C2 / C3; his sources carry no trade sample and no threshold (SRC-001's 20-trade table is an illustration). Windows were not tuned on outcomes; neighbours are counted.
- **The mirror is ours:** his objects are long pump entries (a base, a break UP, volume and OI up); ours is a short through a level. A long base under a support may be the AMD pattern of SRC-007 (the opposite sign): both signs are cells, a plus in one is not a result of the other.
- **B's burst is the break:** the base entry is the trigger print, so BURST measures the speed of the fall into the level; B-T1 / B-T2 are the check, and a cell that does not beat them is not read as «tape», only as «speed».
- **C premise reversed (§1.2).** One definition looked at once; the opposite action («size after a cluster») is a read after the look. The state is replayed on the stored rows without replacement trades; the engine confirm shows the knock-on. In 2026 only 25 entries are ON.
- **Size is post-hoc and linear:** no lot step, minimum notional or depth; a halved trade leaves capital idle; ×1,5 is leverage (В-274) and is named; the engine has no size key.
- **Stored-row pairing:** the base has `fc = 1` first-come rows; a skipped trade frees a slot the engine may give to another candidate (the post-hoc Δ ignores it; G4 prints it).
- No Chronicle write, no critic yet, no run: «зафреймлено», not measured beyond §1.2.

## 14. Development paths (none is a closure)

- **Works already:** the reading machinery (stored rows, `affected.py` null, the В-299 reader), the engine skip key (`xk`), the tail read; the stage-2 count shows the base after a stop cluster is NOT worse (stop rate 4,0 against 7,4 %, NET +0,15 % a trade against +0,07).
- **Nearest to working (seen data; a direction, not a finding):** the opposite of C: size UP (leverage, an owner question) or no pause after a stop cluster, +0,46 pp a month at ×1,5 on 101 entries — found after the look, to be re-read on forward days with its own prereg.
- **Next in order of cost:** (1) H-381's management: per-class time exit `tt / tb` by running the two classes (Q-strong / Q-weak) as two engine passes with `xk` skipping the other class, existing keys, no code; (2) the A / B score as a native SIZE key (Rust ≈ 60 lines) only if a size cell is nearest-to-working; (3) H-394 as a TRIGGER (entry by a stop order after hang → burst, a different strategy line opened by his word) needs engine code; (4) the same sets on the A8 line (TK-1036) and K5N; (5) an expanding-window refit of the rank cuts and a forward read after the collectors restart.
- **Outsiders alive:** «a stop in the last 24 h» state (62 entries, no premise count yet), the day-drawdown form of IM-R01 (a day stop; needs the day P&L), a grade pyramid C … AAA from several scores, absorption / tape death at the level (H-385, new feed), base volume by the minute-bars delta (needs the book), ML on all candidate events («из 100 сигналов верны N» + the base rate).

## 15. Deviations / notes (before the run)

- The brief names `kb/decision/В-301.md`: the file is in the coordinator checkout (commit `c46a67b03`), not in this branch, so it is quoted in the text and not in the card's `links:`; the same for TK-1040 (card `6e7c80ee1` on its own branch), TK-1045 and SRC-007.
- One look at labels was made before this draft: §E of `precount.md` (the premise count of ONE frozen state, C1) and the outcome-free state sizes of §D; both are counted in the trial counter and named in §6.5.
- The hypothesis row H-394 cites the source ids V05-V06 (the density-break block of the sheet «Сбор волы»); the 'Пробой' block that holds «Лента зависла перед хаем / Ускорение» is V10-V11 (mapping F02): the sensor definitions follow V10-V11; the row is not edited here (no Chronicle write).
- `precount.py` stays in `kb/task/TK-1044/data/` (a one-off for the card, TK-1040 precedent); the run scripts go to `tools/p42/tk1044/` after the critic PASS.
