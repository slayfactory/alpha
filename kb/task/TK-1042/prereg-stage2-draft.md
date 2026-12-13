# TK-1042 — retests, FIXED family, stage 2: PREREGISTRATION v2 (critic FIX of 13.12.2026 applied: `docs/research/reviews/tk1042-critic-protocol-2026-12-13.md`, 4 items; registered in the Chronicle BEFORE any stage-2 run)

**Status.** v1 was SHA b0fd9fac7 (critic FIX, record SHA eba94b57f). v2 applies FIX 1–4 and the coordinator's order of 13.12.2026 («write the prereg and run in the critic's order»). Everything below is **seen data only** (the 16 windows of PS-1378, 615 first-come setups, entries 01.08.2025–13.11.2026). The unseen days 14.11–10.12.2026 were read once (PS-1381) and are used up; no day after 10.12 exists. **Every label of stage 2 reads «seen only»; the unseen warning (A8 L1 −4.79 pp over 27 days, 3 runners of 17) stands beside every label and no stage-2 cell can test it.**

**Owner words (verbatim) → our definition → decides?**

| his word | our definition | decides? |
|---|---|---|
| «для ретестов на время можно выключить или ослабить выход по возврату за уровень» | the return exit `rt` is loosened (`rwt` 0.5 %) for `rw` minutes counted from the break print (first print beyond the level by `rwd`, within 60 min of the lot fill); «ретест» = any return to the broken level after a dip of depth ≥ `rwd` (the depth is ours; 1 % was PS-1378's); «на время» = `rw` min | yes: A5 / A6 at `rwd 1` (PS-1378) and D03 / D01 (depth axis) |
| «ретестами я хочу увеличить длинную прибыль и чуть зайти в зону снижения коротких убытков» | long wins up, small minuses less negative; stops are the price he did not name | yes: the reading lines (§5–§6) |
| «меня интересуют устойчивость стратегии и помесячные метрики» (В-299) | the headline of every cell = the monthly table + robustness block; averages secondary | yes: §5 |
| the critic's list (stage 1, after the unseen read) | `rm` maker return exit, `rf 0.75`, B6 | the cell list, not his word: marked «critic» |

## 1. Row, thesis, exists / new / cost

- **VESSELS row:** long profit up, small minuses down (stops beside). Reason (a reason, not a condition): the stage-1 loosening (A8 `rf 0.5`) turns 161 of the 441 base rt exits into trail exits (36.5 %, «runners», +0.73 pp each) and cuts the other 280 deeper (−0.27 pp each); break-even runner share = 0.27 / (0.73 + 0.27) = 27 % (seen, `kb/task/TK-1036/data/slot-split.md`). On the 27 unseen days it had 3 runners of 17 and the cost stayed.
- **Thesis (one line):** we see the price dip below the level and come back to it → we loosen the return exit only after a dip of depth ≥ D for a short time (rw), or exit and re-sell on the return (rre), or fill the loosened exit as a maker order (rm) → money comes from the continuation after the return, paid by fewer deeper small minuses than a global loosening.
- **Exists:** stored controls L1 `x_e25_cn` / L2 `cn_s6p0_m2` (`/data/tk1024/run`), stage-1 cells A8 L1 / L2 (byte-gate comparators), the reader and tables (`tools/p42/tk1024/lib.py`, `tools/p42/tk1036/*`), keys `rw rwd rwt`, `rre rrd rrw rrb rrz rrn` (TK-1038), `rm rx` (TK-870). Not in any cell store: every cell of §3. **New:** a plain (non-PGO) build from master + 18 engine cells (§3) + 4 byte-gate cells over 16 windows; the no-engine step R0b (§4). **Cost:** build 15–25 min (guess), engine ≈ 2–4 min a batch at 7 threads (stage-1 batch 3: 5 cells in 100 s), ≈ 0.2 GB; nothing heavy on the PC.

## 2. Counted ceiling of the window at the 1 % anchor (measured on stored rows `kb/task/TK-1029/retests.csv`, no engine)

- 441 base rt exits (165 / 276 by year): **35 (13 / 22) fall after the 1 % break, all within 15 min of it**; 222 exit before it; 184 never break within 60 min of the fill. rt exits are fast: median 20 s after the fill, 371 of 441 within 5 min. The level sits 0.18 % below the entry on average.
- So A5 / A6 at `rwd 1` touch ≤ 35 of 615 setups (< 20 in 2025: «few trades»); A8's whole Δ on the setups that retest while open is +0.18 / +0.07 pp a month. **Expected: «few trades» / unclear.** They are run (his object, PS-1378). A time window cannot separate payoff from cost (both happen in the first minutes); the only thing a break-anchored window adds over A8 is selection by the **depth of the dip before the return**: that is the D axis (D03 = the PS-1378 §6.2 axis value, D01 = nearest to the touch).

## 3. Cells (values = run arguments appended to the stored cell line; `rf 0.2 rs 0 rk 1` is the graph's return block)

| id | line | keys appended | what it asks | source | new trials |
|---|---|---|---|---|---|
| A8m | L1, L2 | `rf=0.5 rk=0 rm=1 rx=0.06` | the maker return exit at the A8 depth: fee and slip on the deeper rt exits | critic (c) | 2 |
| A12 | L1, L2 | `rf=0.75 rk=0` | titration point between A8 (0.5) and A9 (1.0) | critic, outsider | 2 |
| D03 | L1 | `rw=15 rwd=0.3 rwt=0.5` | loosen to L × 1.005 for 15 min after a dip of 0.3 % below the level | PS-1378 §6.2 axis value | 1 |
| D01 | L1 | `rw=15 rwd=0.1 rwt=0.5` | the same after a 0.1 % dip (nearest to the touch; even this needs a 0.3 % fall from the entry) | mine | 1 |
| A5 | L1, L2 | `rw=5 rwd=1 rwt=0.5` | PS-1378: 5 min from the 1 % break | PS-1378 (counted) | 0 |
| A6 | L1, L2 | `rw=15 rwd=1 rwt=0.5` | PS-1378: 15 min from the 1 % break | PS-1378 (counted) | 0 |
| B1 | L1 | `rre=1 rrd=0.3 rrw=15 rrb=1 rrz=0.5` | exit by rt, maker re-sell at L × 0.997 within 15 min of the break, stop L × 1.005, engine ladder + trail, rt off on the lot | PS-1378 (counted) | 0 |
| B2 | L1 | `rre=1 rrd=0.3 rrw=15 rrb=1 rrn=1` | same, stop L + 1 NATR | PS-1378 | 0 |
| B6 | L1 | `rre=1 rrd=0.3 rrw=15 rrb=1 rrz=1.0` | B1 with the stop L × 1.01 (stage-1 model: the 0.8 % stop is hit first in 58–83 % of fills; mechanism → fix) | critic | 1 |
| B1t / B2t | L1 | `rre=2 …` (B1 / B2 keys) | taker band-entry line beside B1 / B2 | PS-1378, printed beside, not a trial | 0 |
| B3 / B4 / B5 | L1 | `rre=1 rrd=0 rrw=15 rrb=1 rrz=0.5` / `… rrn=1` / `rre=1 rrd=0 rrw=3 rrb=1 rrn=1` | the outsiders: limit AT the level (H-376 form), B5 = life 3 min | PS-1378 (counted) | 0 |

Total engine cells 18 (A8m 2 + A12 2 + D 2 + A5 / A6 4 + B1 / B2 / B6 3 + B1t / B2t 2 + B3–B5 3), gate cells beside every batch (not trials): L1 / L2 stored controls (byte gate vs `/data/tk1024/run`, `off` values of the new keys included) and A8 L1 / L2 re-run (byte-equal to stage-1: the new binary changes nothing outside the new keys). **Struck by the critic (kept alive, counted when opened):** D05, A6x (`rwt -1` at `rwd 1`; «выключить» goes on the D cell that shows reach), `rwd 2`, `rw` from the touch, A3 + A8, A8 with a 4 % stop, A10 / A11 with `rm`, the follow-through gauge as a rule (new days only), the long side on failed retests, A1 L2 with a stop that tightens after the first take, smaller adds.

## 4. Data, no-engine step R0b, gates, seen only

- 16 windows of PS-1378 (default list incl. `fwd`, needed for the G-off prefix gate). **The reader hard-asserts on every cell file that max entry day ≤ 13.11.2026 and stops loudly otherwise; no row of 14.11–10.12 is read or printed for any cell; no second use of the unseen window.** Pick year ↔ check year both ways: every label needs the sign in 2025 AND 2026.
- **R0b, before the batch, a description not a trial (seen rows; «found after the look» if it names a later depth):** (a) per month (entry month) and per year, A8 L1 / L2 vs their controls on the stored stage-1 rows: rt exits n, runners n, runner share vs 36.5 % and 27 %, payoff per runner, cost per deeper rt exit, net Δ pp (the gauge's first look, open since the unseen read); (b) dip depth below the level before the base rt exit for the 441 rt setups (tick-store scan, `tools/p42/tk1029/retests.py` reader `collect.path`): depth = (L − lowest print between fill and rt exit) / L, bins [0, 0.1) [0.1, 0.3) [0.3, 1) [1, ∞) %, with n, A8's runner share, payoff and cost per bin, by year. It tells where D must reach.
- Binary: a plain release build from master on srv (`tools/vps-check.sh <tree> bin`, `CHECK_HOST=srv`), `alpha-tk1042.<md5>`; non-PGO is the PS-1378 §14 pre-stated deviation (coordinator 13.12.2026: «non-PGO build accepted if the byte gate G-off holds on 16/16 windows»); a failure on any window = no new-key cell is read.
- Gates before any number: **G-off** (controls and A8 comparators byte-equal, 16 of 16); **smoke slice `m02` first** (affected counts printed; `rm` accepted with `rf>0 rx>0`); **G-reader** (28 checks as stage 1); **G-causal** (TK-1038 tests, verifier record `docs/research/reviews/tk1038-verifier-2026-12-13.md`); **G-count** (engine `rre_*` entered vs model 268 / 104 / 70, gap explained before reading B); **G-model-engine** (stage-1 model fill time / price vs the engine's on the same events; until it passes every B line is «provisional»).
- Engine: one unit at a time (`/data/p42-engine.lock`), `systemd-run`, `MemoryMax 40G`, `CPUQuota 700 %`, `--threads 7`; the rclone unit `tk1035-move2` is not touched. **Run order (critic's):** R0b → batch 1 A8m, A12 (param) → batch 2 D01, D03, A5, A6 → batch 3 B1, B2, B6 (+ B1t, B2t) → batch 4 B3–B5; each batch with the 4 gate cells; read in that order.

## 5. Metrics and reading (В-299, RULEBOOK §5; money = % of the deposit, position = deposit, no leverage, $500 = pp × 5; fee Bybit VIP 3 maker 1.4 / taker 3.5 bps, slip 1 bp, delay 4 ms)

- **Headline per cell = the monthly table** (16 months by ENTRY month: P&L %, Δ vs its control, WR, n, stops n, small minuses n, max DD in the month) **+ the robustness block** (months ≥ 0, months beating the control, worst month, worst 3-month window, перехай first (exit-day axis) and recovery, monthly mean / std / Sharpe, without top 5 / 10 trades and top 5 coins, the neighbourhood table, quarters). Reused: `robust36.py` (generalised by env, defaults = stage 1), `read36.py`. Averages only as a secondary line. Beside it: DD $ and %, WR, Sharpe, max stops / minuses in a row, n of each, R:R, the four vessel lines with n per year with the paired 7-day day-block 90 % interval, against the control of the same line; the last three months (2026-09..11, where A8 faded) printed separately.
- **Efficiency per touched setup (FIX 3), for every `rf` / `rw` / `rm` cell, per year.** Touched = a setup where the control exits by rt and the cell's trade for the same setup key differs. Runner = touched, cell exit kind not rt and not stop; deeper rt exit = touched, cell exit rt; stop-outs counted. Printed: touched n, **conversion share** (runners / touched), **payoff per runner** (mean Δ pp of runners), **cost per deeper rt exit** (mean Δ pp), break-even share = cost / (payoff + cost), and A8's same four numbers **on exactly the same touched setups** (the dumb rule: does the cell beat just A8 on its own setups). A8 L1 overall: 36.5 %, +0.73, −0.27, 27 %. The reach (touched n and Σ Δ as a share of A8's) is a description only.
- **«Keeps the gain, pays less»** (label, seen only) = the cell's conversion share above A8's on the same touched setups AND its cost per rt → rt below A8's, in both years. For A8m and A12 (global levers, same touched set as A8) the read is Δ vs A8 paired by setup, the fee line and, for A8m, the give-ups (n and Σ, per year) and fees saved.
- **B against A8 setup by setup (FIX 2):** each re-entry trade's P&L is credited to its parent setup (the base trade of the same window and symbol whose exit most recently precedes the re-entry fill; one-to-one asserted, unmatched printed); on the R-pool setups (control rt exit, band entry at or after the exit, from `retests.csv`) the paired day-difference **B cell − A8** by parent entry day, 7-day blocks, 90 % interval, per year and pooled; the group table beside (none / K / R × exit kind); knock-on setups (in one cell only) listed with n and pp. Also the line NET of each B cell vs the control (K0N first-come reader), per fill E (mean % of the deposit after fees, n), stop-first share per year, the stage-1 model rows beside (T0 / T2 / N3). Pair reads: A6 − A8, A5 − A6, D01 − D03, D03 − A6, D01 − A8, A12 − A8, A9 − A12, A8m − A8; the equal-risk side line (`affected.equal_risk`) for A12 and A8m.
- Labels: §11 of PS-1378 as amended by PS-1380 B1. Global levers (affected share ≥ 0.60 in both years: A8m, A12) — null printed, decides nothing; the `rw`, D, `rre` cells are local and the same-count month-stratified null (400 draws) decides as written. «works» / «candidate» print as «… on seen data only»; the next step of any cell with one is new days (the owner's data decision), never the unseen window. Ranking by affected Δ − null p50 orders the work, cuts none. The critic places each reading in TP / FP / TN / FN.

## 6. Predictions and falsifiers (written before the run; labels, not closures)

| cell | prediction (model / guess) | what would show it wrong at THIS definition |
|---|---|---|
| A5 / A6 | ≤ 35 setups touched; ΔNET pooled between 0 and +0.3 pp a month; «few trades» (2025) / unclear; no falsifier rests on the 35-setup ceiling (FIX 3) | read by efficiency (§5): «keeps the gain, pays less» if conversion share > A8's AND cost per rt → rt < A8's on the same touched setups in both years; else the reading stays at the efficiency numbers, no closure |
| D03 / D01 | touched n grows as D falls; if the dip depth selects runners, the conversion share on touched setups exceeds A8's 36.5 % and the cost per rt → rt is below −0.27 | conversion share ≤ A8's on the same setups in either year: the depth of the dip does not select runners at this definition (the stage-1 gain then sits in shallow first wicks, not in retests of a broken level); D01 − A8 below −1.5 pp a month in both years has the same reading |
| B1 / B2 / B6 / B3 / B4 / B5 | E < 0 per fill (stage-1 model: B1 −0.10 / −0.09 / −0.04 % at take 1 / 2 / 4 %, fixed take, provisional); the engine ladder + trail may differ; B6 (wider stop) the nearest to working | H-B as written: E ≤ 0 in both years with the pooled 90 % interval not above 0, **or** stop-first share ≥ 20 % in either year at d 0.3 / W 15 (B1, B2, B6; tests the thesis sentence, labelled so); B − A8 on the R-pool setups: interval below 0 in both years = «re-sell loses to staying in» |
| A8m | A8m − A8 ≤ 0: TK-870 / TK-886 measured the maker return exit negative on the rf 0.2 line (ΔΣ −23.0 / −0.1 $ in the two halves, old units; 72 give-ups −50.9 $ against fees saved 40.8 $); at rf 0.5 the exits are deeper and the give-up mix is unmeasured; the critic's +0.5 pp a month was fees only (model) | A8m − A8 paired interval above 0 pooled and Δ > 0 in both years (then the maker exit pays at the loosened depth); give-ups and fees saved printed either way |
| A12 | pooled Δ vs base between A8's +2.98 and A9's +3.15, cost per small minus between −0.32 % and A9's, DD between 10.7 and 15.0 % (interpolation, guess) | outside [A8 − 0.5, A9 + 0.5] pooled: a finding about the noise of the curve, not a cell to crown |

What the bar sees: the stage-1 paired half-width of A8 L1 pooled ≈ ±1.7 pp, X ≈ 2.9 pp a month for a global lever; for the local cells X = 2.8 / 1.645 × the measured half-width (after the run). A5 / A6 ceiling ≈ +0.25 pp a month is far below it: «expected unclear», judged by the efficiency numbers.

## 7. Trial counter (cumulative with stage 1)

49 so far = PS-1378's 47 planned (27 engine + 20 model) + A10 + A11 (PS-1380); **the 9 code cells (A5 / A6 × 2 lines, B1–B5) are inside the 49.** Stage 2 adds A8m × 2 + A12 × 2 + D03 + D01 + B6 = 7 → **56**. Holm / DSR as info columns over the cumulative count; hypotheses in the batch: H-375 keep, H-375 fixed re-entry, H-376 (methods are not hypotheses). Every cell of §3 is frozen here; a variant added later is counted and amended in.

## 8. Weak points

- A5 / A6 at the owner's depth are nearly blind (§2); D01 is mine (found after the look at the count, in-sample by construction); D03 is the PS-1378 axis value.
- The same 615 setups are read by ≈ 56 correlated cells; A8 / A12 / A8m / D01 are one lever family; the unseen read of the family was negative (−4.79 pp over 27 days) and cannot be tested here; any seen-only «candidate» is a lead for new days.
- B cells: displaced base setups ride in the Δ (listed as knock-on); the maker fill is «at most» (no queue); the stage-1 model is provisional until G-model-engine; the base's `tt` / `lt` / `av` / `ax` / `sx` guards are not switched off for the re-sell lot (TK-1038 weak point; checked at the smoke slice).
- `rm` fill model = strictly through the limit, no queue (TK-870): the touch fill, the one possible upside, is not in the engine.
- Each lot has its own break timestamp (lot 2 sees no window if it fills after the break); the break counts only within 60 min of the lot fill (TK-1038 verifier).
- Fill-bias of the engine rt exits: direction not established; «E + Δ» is not computed. R0b is descriptive on seen rows; a depth named from it is «found after the look».

## 9. Deviations
- Filled along the way: date · what · why · effect.
