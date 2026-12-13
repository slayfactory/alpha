# TK-1042 — retests, FIXED family, stage 2: pre-registration DRAFT (not registered; critic first, then `chron.py psec add --prereg` as a new section of the TK-1036 protocol, linked to PS-1378 / PS-1380 / PS-1381)

**Status.** Draft v1 of 13.12.2026, written before any stage-2 cell ran. Everything below is **seen data only** (the 16 windows of PS-1378, 615 first-come setups, entries 01.08.2025–13.11.2026). The unseen days 14.11–10.12.2026 were read once (PS-1381) and are used up; no day after 10.12 exists (collectors stopped 09.12). **Every label of stage 2 reads «seen only».**

**Owner words (verbatim) → our definition → decides?**

| his word | our definition | decides? |
|---|---|---|
| «для ретестов на время можно выключить или ослабить выход по возврату за уровень» | the return exit `rt` is loosened (`rwt` 0.5 %) or off (`rwt -1`) for `rw` minutes counted from the BREAK print (first print beyond the level by `rwd`, within 60 min of the lot fill) — «ретест» = after a break, «на время» = `rw` min | yes: cells A5 / A6 (break depth `rwd` 1 %, as PS-1378); the depth axis is mine (§3, D-cells) |
| «ретестами я хочу увеличить длинную прибыль и чуть зайти в зону снижения коротких убытков» | long wins line up, small minuses line less negative; stops are the price he did not name | yes: the two lines are the reading (§5) |
| «меня интересуют устойчивость стратегии и помесячные метрики» (В-299) | the headline of every cell is the monthly table + robustness block; averages are a secondary line | yes: §5 |
| the critic's list (stage 1, after the unseen read) | shrink the cost: window `rw`, maker return exit `rm`, re-sell `rre`, `rf` 0.75 | the cell list, not his word: marked «critic» |

## 1. Row, thesis, why this pass

- **VESSELS row:** long profit up, small minuses down (stops read beside). Reason (a reason, not a condition): the stage-1 loosening (A8, `rf 0.5`) turns 161 of 441 rt round trips into trail exits worth +0.73 pp each and cuts the other 280 deeper, −0.27 pp each (seen, `kb/task/TK-1036/data/slot-split.md`); on the 27 unseen days it had 3 conversions of 17 and the cost stayed (−4.79 pp, 16 vs 12 small minuses). The cost lands on rt → rt exits; the cells below keep the payoff and try to pay the cost on fewer setups or with a cheaper fill.
- **Thesis (one line):** we see a break of the level and the price coming back to it → we hold the short through the return for a short time after the break (rw), or exit and re-sell on the retest (rre), or make the return exit a maker order at the loosened depth (rm) → money comes from the continuation after a retest of the broken level, paid by fewer small minuses than a global loosening.
- **Exists / new / cost (gate 0).** Exists: stored controls L1 `x_e25_cn` / L2 `cn_s6p0_m2` (`/data/tk1024/run`), stage-1 cells A8 L1 / L2 (byte-gate comparators, re-run), the reader and tables (`tools/p42/tk1024/lib.py`, `tools/p42/tk1036/*`), keys `rw rwd rwt` and `rre rrd rrw rrb rrz rrn` (master 23890bcd7, TK-1038), `rm rx` (TK-870). Not in any cell store: every cell of §3 (the only stored `rf` cells are TK-948, another line; `rm` cells are TK-870 / TK-886 on the old `e 0.3` line and rf 0.2). New: a plain (non-PGO) build from master, 18 engine cells + 2 taker lines (B1t / B2t) + 4 gate cells = 24 variants × 16 windows. Cost: build 15–25 min (guess), engine ≈ 6–10 min at 7 threads for 24 variants × 16 windows (model: 5 cells took 100 s in stage 1), ≈ 0.2 GB; nothing heavy on the PC.

## 2. Counted ceiling of the window (measured on stored rows, `kb/task/TK-1029/retests.csv`, no engine; one-off count, `python -I`)

- The base has 441 rt exits (165 in 2025, 276 in 2026). **Only 35 of them (13 / 22) fall after the 1 % break, and all of those within 15 min of it (13 / 22; within 5 min: 13 / 21).** 222 (77 / 145) exit BEFORE the break and 184 (75 / 109) never break within 60 min of the fill.
- rt exits are fast: median 20 s from the fill, 75 % within 151 s; 371 of 441 within 5 min of the fill.
- So a window counted from a 1 % break (A5 / A6 as in PS-1378) can touch at most 35 of 615 setups (5.7 %), and < 20 in 2025. The stage-1 conversions (the 161) happen at the first wick above L + 0.2 %, before any break. A8's whole Δ on the setups that retest while open (K group, 8 / 19 rt exits) is +0.18 / +0.07 pp a month; that is the measured ceiling of A5 / A6 (the 8 same-print cases are filed under R in the stage-1 group table, not separated: not counted).
- **Expected before the run: A5 / A6 at `rwd 1` read «few trades» in 2025 and «unclear» overall.** They are run because they are his literal object and cost minutes. The D-cells (§3) ask where the window starts to reach the conversions: break depth is the axis the thesis names (protocol §6.2: D ∈ {0.3, 1, 2} %).

## 3. Cells (values = run arguments; lines L1 / L2 as in stage 1; key lines appended to the stored cell line; `rf 0.2 rs 0 rk 1` is the graph's return block)

| id | line | keys appended | what it asks | source | new trials |
|---|---|---|---|---|---|
| A5 | L1, L2 | `rw=5 rwd=1 rwt=0.5` | return threshold L × 1.005 for 5 min from the 1 % break, tight base exit before and after | PS-1378 (counted), critic | 0 (in the 49) |
| A6 | L1, L2 | `rw=15 rwd=1 rwt=0.5` | the same for 15 min | PS-1378 (counted), critic | 0 |
| B1 | L1 | `rre=1 rrd=0.3 rrw=15 rrb=1 rrz=0.5` | exit by rt, maker re-sell at L × 0.997 within 15 min of the break, stop L × 1.005, engine ladder + trail, rt off on the lot | PS-1378 (counted) | 0 |
| B2 | L1 | `rre=1 rrd=0.3 rrw=15 rrb=1 rrn=1` | same, stop L + 1 NATR | PS-1378 | 0 |
| B3 | L1 | `rre=1 rrd=0 rrw=15 rrb=1 rrz=0.5` | limit AT the level (H-376 form) | PS-1378 | 0 |
| B4 | L1 | `rre=1 rrd=0 rrw=15 rrb=1 rrn=1` | same, stop L + 1 NATR | PS-1378 | 0 |
| B5 | L1 | `rre=1 rrd=0 rrw=3 rrb=1 rrn=1` | H-376 literal, life 3 min | PS-1378 | 0 |
| B1t / B2t | L1 | `rre=2 …` (B1 / B2 keys) | taker band-entry line beside B1 / B2 (PS-1378 §6.2) | PS-1378, printed beside, not a trial | 0 |
| A8m | L1, L2 | `rf=0.5 rk=0 rm=1 rx=0.06` | the maker return exit at the A8 depth: cut fee and slip on the 280 deeper rt exits | critic (c) | 2 |
| A12 | L1, L2 | `rf=0.75 rk=0` | the titration point between A8 (0.5) and A9 (1.0) | critic, outsider | 2 |
| *extras, mine, from the count of §2 (the critic keeps or strikes each)* | | | | | |
| D05 / D03 / D01 | L1 | `rw=15 rwd=0.5 / 0.3 / 0.1 rwt=0.5` | break depth toward the touch (0.5 / 0.3 / 0.1 % below the level; measured: the level sits 0.18 % below the entry on average, so even D01 needs a 0.3 % fall from the entry and never covers a wick that returns without a dip): where does the window start to reach the conversions, and does the cost grow with the reach? | mine | 3 |
| A6x | L1 | `rw=15 rwd=1 rwt=-1` | rt OFF inside the break window («выключить», protocol outsider) | PS-1378 outsider | 1 |
| B6 | L1 | `rre=1 rrd=0.3 rrw=15 rrb=1 rrz=1.0` | B1 with the stop L × 1.01 (stage-1 model: the 0.8 % stop is hit first in 58–83 % of fills) | critic stage-1 list | 1 |

Gate cells beside every batch (not trials): L1 / L2 stored controls (byte gate against `/data/tk1024/run`, `off` values of the new keys included) and A8 L1 / L2 re-run (byte-equal to the stage-1 cells: the new binary changes nothing outside the new keys). Cells needing a build: all `rw` / `rre` cells (14 of 18 incl. extras, plus B1t / B2t; A8m and A12 are param-only and could run on the frozen binary, but one binary for the batch is simpler and the A8 byte gate covers it).
**Kept alive, not in this pass (own count when opened):** A3 + A8 (hold 30 s at depth 0.3–0.5), A8 with a 4 % stop, A10 / A11 with `rm`, `rwd 2`, `rw` from the touch, a causal continuation gauge (a regime switch: found after the look, new days only), the long side on failed retests, smaller adds, A1 L2 with a tightening stop, B with a stop at the engine's exit beyond `rre`.

## 4. Data, gates, seen only

- 16 windows of PS-1378 (the run script's default list incl. `fwd`, needed for the G-off prefix gate); the reader cuts at entry ≤ 13.11.2026 (`tools/p42/tk1024/lib.py` LAST_DAY, unchanged): **no row of 14.11–10.12 is read or printed for any cell; no second use of the unseen window**. Pick year ↔ check year both ways: every label needs the sign in 2025 AND 2026.
- Binary: a plain release build from master on srv (`tools/vps-check.sh <tree> bin`, `CHECK_HOST=srv`), name `alpha-tk1042.<md5>`. Non-PGO is the PS-1378 §14 pre-stated deviation (coordinator 13.12.2026: «non-PGO build accepted if the byte gate G-off holds on 16/16 windows»); if it fails on any window, no new-key cell is read.
- Gates before any number: **G-off** (both controls and the A8 comparators byte-equal, 16 of 16); **smoke slice `m02` first** (affected count of every `rw` cell printed; `rm` accepted with `rf>0 rx>0`); **G-reader** (28 checks as stage 1); **G-causal** (TK-1038 tests: event time only; the verifier record `docs/research/reviews/tk1038-verifier-2026-12-13.md`); **G-count** (engine `rre_*` entered vs the model 268 / 104 / 70, gap explained before reading B); **G-model-engine** (stage-1 model fill time / price vs the engine's on the same events; until it passes every B line is «provisional»).
- Engine: one unit at a time (`/data/p42-engine.lock`), `systemd-run`, `MemoryMax 40G`, `CPUQuota 700 %`, `--threads 7` (stage-1 batch 3 showed the thread count changes nothing: the A8 byte gate decides again). The rclone unit `tk1035-move2` is not touched.

## 5. Metrics and reading (В-299, RULEBOOK §5; money = % of the deposit, position = deposit, no leverage, $500 = pp × 5; fee Bybit VIP 3 maker 1.4 / taker 3.5 bps, slip 1 bp, delay 4 ms)

- **Headline per cell = the monthly table** (16 months by ENTRY month: P&L %, Δ vs base, WR, n, stops n, small minuses n, max DD in the month) **+ the robustness block** (months ≥ 0, months beating the base, worst month, worst 3-month window, перехай first (exit-day axis) and recovery after the max DD, monthly mean / std / Sharpe, without the top 5 / 10 trades and top 5 coins, the neighbourhood table, each quarter). Reused: `robust36.py`, `monthly36.py`, `tables.py`; no copies. Averages (pp a month, avg win / loss with counts) only as a secondary line.
- Beside it: перехай first, DD $ and %, WR, Sharpe, max stops / minuses in a row, n of each, R:R, the four vessel lines with n (long wins · small wins · small minuses · stops), per year and pooled with the paired 7-day day-block 90 % interval, always against the base cell of the same line; the last three months (2026-09..11, where A8 faded) printed separately for every cell.
- **Conversion table for every `rf` / `rw` / `rm` cell** (`slot36.py` style: control exit kind → cell exit kind, n and Δ pp, by year AND by month): the payoff per conversion and the cost per rt → rt, the two numbers the unseen warning is about (seen: +0.73 and −0.27 pp).
- Pair reads (never one cell against the base as one effect): A6 − A8 (window vs global), A5 − A6, D05 − A6, D03 − D05, D01 − D03, D01 − A8, A8m − A8, A12 − A8, A9 − A12, B1 / B2 / B6 vs A8 on the R-pool setups (stay in vs exit and re-sell: different streams, so read by group, not as a paired day-difference); the equal-risk side line (`affected.equal_risk`) for A12 and A8m.
- B cells: the affected set = all new trades + knock-on trades of the slot (K0N first-come reader); per fill E (mean % of the deposit, after fees) with n, stop-first share (att 2 trades closed by stop / fills), per year; beside the stage-1 model rows of the same event class (T0 / T2 / N3).
- Labels: §11 of PS-1378 as amended by PS-1380 B1. A lever is global at affected share ≥ 0.60 in both years: A8m and A12 are (null printed, decides nothing; read on the paired interval, months, monthly table); the `rw`, D, `rre` cells are local (< 0.60 expected) and the same-count month-stratified null (400 draws) decides as written. «works» and «candidate» are printed as «… on seen data only»; the next step of any cell with one of them is new days (the owner's data decision), never the unseen window. Ranking by affected Δ − null p50 orders the work and cuts none. The critic places each reading in TP / FP / TN / FN.

## 6. Predictions and falsifiers (written before the run; labels, not closures)

| cell | prediction (model / guess) | what would show it wrong at THIS definition |
|---|---|---|
| A5 / A6 | few setups touched (≤ 35, §2); ΔNET pooled between 0 and +0.3 pp a month; label «few trades» (2025) / unclear (guess from the count) | the thesis «a window from the 1 % break keeps the long-profit gain» is shown wrong at this definition if long wins Δ < 50 % of A8's (+8.9 / +8.3 → below +4.4 / +4.2 pp a month) in either year; shown right only if long wins ≥ 50 % of A8's in both years AND small minuses cost ≤ 50 % of A8's (≥ −1.9 / −1.9) AND the pooled ΔNET interval is above 0 |
| D05 / D03 / D01 | long wins Δ and the small-minus cost both grow as D falls; D01 reaches the most conversions of the D-cells, whether it nears A8 is the question (wicks that return above L + 0.2 % without a 0.1 % dip are outside every `rwd > 0` window) | D01 − A8 below −1.5 pp a month in both years: the stage-1 gain sits in shallow first wicks, not in retests of a broken level |
| A6x | like A6 (same ≤ 35 setups), a little larger loss on setups that keep running above L + 0.5 % | — (a direction line only) |
| B1 / B2 / B3 / B4 / B5 / B6 | E < 0 per fill (stage-1 model: B1 −0.10 / −0.09 / −0.04 % at take 1 / 2 / 4 %, fixed take, provisional); the engine ladder + trail may differ | H-B as written: E ≤ 0 in both years with the pooled 90 % interval not above 0, **or** stop-first share ≥ 20 % in either year at d 0.3 / W 15 (B1, B2; tests the thesis sentence, labelled so) |
| A8m | A8m − A8 ≤ 0: TK-870 / TK-886 measured the maker return exit negative on the rf 0.2 line (m1 ΔΣ −23.0 / −0.1 $ in the two halves, old units $ at lev 5; 72 give-ups −50.9 $ against fees saved 40.8 $); the critic's model says +0.5 pp a month the other way | A8m − A8 paired interval above 0 pooled and Δ > 0 in both years (then the maker exit pays at the loosened depth); the fee line and the give-up count are printed either way |
| A12 | pooled Δ vs base between A8's +2.98 and A9's +3.15, cost per small minus between −0.32 and A9's, DD between 10.7 and 15.0 % (interpolation, guess) | outside [A8 − 0.5, A9 + 0.5] pooled: a finding about the noise of the curve, not a cell to crown |

What the bar sees: stage-1 paired half-width of A8 L1 pooled ≈ ±1.7 pp, so X ≈ 2.9 pp a month for a global lever; for the local cells the half-width is measured after the run and X = 2.8 / 1.645 × it (RULEBOOK §2). The A5 / A6 ceiling (≈ +0.25 pp a month) is far below any bar the engine reading can see: «expected unclear», the lever is judged by the vessel lines and the group table, not by the net.

## 7. Trial counter (cumulative with stage 1)

49 so far = PS-1378's 47 planned (27 engine + 20 model) + A10 + A11 (PS-1380). **The 9 code cells (A5 / A6 × 2 lines, B1–B5) are inside the 49.** Stage 2 adds: A8m × 2 + A12 × 2 = 4 (core) → **53**; the extras D05 / D03 / D01 + A6x + B6 = 5 (if the critic keeps them) → **58**. Holm / DSR printed as info columns over the cumulative count; hypotheses in the batch: H-375 keep, H-375 fixed re-entry, H-376 (methods A / `rw` / `rm` are not hypotheses). Every cell of §3 is frozen here; the run order is by nearness to working and cost, never a guillotine. A variant added later is counted and amended in.

## 8. Weak points of this draft (for the critic)

- A5 / A6 at the owner's own depth are nearly blind (§2): a result «no effect» there says nothing about the idea at other depths; the D-cells and A6x are mine, found after the look at the count (in-sample by construction).
- The same 615 setups are read by ≈ 58 correlated cells; A8 / A12 / A8m / D01 are one lever family; the unseen read of the family (A8 L1 −4.79 pp over 27 days) is a warning no stage-2 cell can test: any seen-only «candidate» is a lead for new days, not evidence for the bot.
- B cells: displaced base setups ride in the Δ; the maker fill is «at most» (no queue); the model that picked the stops is provisional until G-model-engine; B lot options not switched off by `rre_lot`: the base's `tt` / `lt` / `av` / `ax` / `sx` guards (TK-1038 weak point) — checked at the smoke slice.
- `rm` fill model = strictly through the limit, no queue (TK-870): the touch fill (the one possible upside) is not in the engine.
- A5 / A6: each lot has its own break timestamp (lot 2 sees no window if it fills after the break); the break counts only within 60 min of the lot fill (TK-1038 verifier).
- Fill-bias of the engine rt exits: direction not established (stage-1 wording); «E + Δ» is not computed.
- Questions for the critic: (1) keep or strike the extras (D-cells, A6x, B6); (2) is the B-vs-A8 «by group» read an honest replacement for the PS-1378 «same 228 events» pairing, which §2 shows impossible for `rw`; (3) the 50 %-of-A8 yardstick for «keeps the gain, pays less»; (4) rm: run at all, given TK-870 / TK-886?

## 9. Run plan (after PASS; the coordinator sends the word)

R0 build (`vps-check.sh … bin` on srv, record SHA and md5) → smoke slice `m02` + affected counts → full batch (one unit, 24 variants × 16 windows) → gates G-off / G-reader / G-count → readers (tables to `kb/task/TK-1042/data/`, code `tools/p42/tk1042/`: `cells.py` for the cell file, the rest reused from `tools/p42/tk1036/`) → results into the card in the В-299 form → critic reads → Chronicle entry. Deviations go into a «Deviations» section of this prereg and the card, never silent.
