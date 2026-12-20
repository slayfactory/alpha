# TK-1125 trend filter: long windows (360 – 1 440 minutes), the timeframe reading (open) and the detector step (reserved) — amendment draft A4 (NOT registered)

Card: TK-1125 (one line here; the main card is not touched). Status: **draft for the critic; nothing is registered and nothing was run** (the srv engine lock is held by another run, and the money grid is held behind § 4). The critic has not read it («моё рассуждение, не вердикт»). Seen data only, so every result of this line is a direction, not a verdict. Units are written in words: a window of 240 means **240 completed one-minute bars = 4 hours** (the owner's «Окно 240 ЧЕГО???»).

Owner words (verbatim): «Я говорил тестить другие окна» · «Я точно говорил тестить минутное» · «То есть эта синтетика по которой ты отбраковываешь но по самой синтетике нет вердикта?» · from the v6 card: «Нужно посчитать минутное, 5 минутное, 15 минутное, 30 минутное тоже». Standing: «МЕСЯЦ а не рандомный набор дат или не 30 ДНЕЙ» (В-347: calendar months, a partial month named with its days), «все нужно в ПРОЦЕНТАХ!».

Corrected scope (turbo-critic audit `docs/research/reviews/tk1125-turbo-critic-2026-12-20-spec-proxy-audit.md` § 0, § 5): window LENGTHS of 1 / 5 / 15 / 30 minutes already ran (v6, 87 cells, PS-1428, `../README-v6.md`: V1 0, V0 85, «empty» 2) and are **not repeated**. What never ran: (i) the TIMEFRAME reading of «минутное, 5 минутное, 15 минутное, 30 минутное» — the trend measured on 1 / 5 / 15 / 30-minute candles over many candles (v6 critic record, item 3 / FIX 9: «a different measure, not built; the owner's choice»); (ii) windows above 240 one-minute bars.

Reads: `../SPEC.md` (v5 = PS-1424, amendments PS-1425 / PS-1427), `../SPEC-v8.md` (v6, the choice reading § 7), `../README.md`, `../README-v6.md`. Code of this part: `src/wickfit/regime.rs` (`W_LONG`, `GRID_W`, `grid_w`, `grid_named("w")`), tests `src/wickfit/regime_tests.rs`; `alpha-wickfit regime --grid w` selects the new grid, `--print-cells` writes it.

## 1. What exists (looked first)

| need | what exists | use |
|---|---|---|
| the price concepts C1 – C4, C7, C7c, C8, C8q at 30 / 60 / 120 / 240 minutes | v5 grid (94 cells, PS-1424); its only near-miss is `c4` at 240 minutes (above both best-of-94 bars in 5 of 8 choices, needs 6) | the top of the old window range |
| the same concepts at 1 / 5 / 15 / 30 minutes (window length) | v6 grid (87 cells, PS-1428), ticks | not repeated |
| C5 hour drift (`L` = 6, 12, 24, 72 hours), C6 new-extreme run (`N` = 1, 4, 12, 24 hours) | v5 grid | already holds 6, 12, 24 hours: **not extended** |
| K1 / K2 (Kalman centre) | v6; the stored record holds 1, 5, 15, 30, 60, 120, 240 minutes only (`regimeg::KWS`) | **not extended** (a new `k42` build would be needed) |
| the gate, thresholds, controls, reading | `regime.rs`, `regime_run.rs`, `regimenull`, `regimechoice` | reused unchanged for the long windows |

## 2. The long windows: cells (code, tested)

`W_LONG` = **360, 480, 720, 1 440 minutes (6, 8, 12, 24 hours)** on every concept with a minute-window axis, with the thresholds of its v5 row. The product has **no existing id and no degenerate cell** (nothing shorter than 240 minutes is added), so **N = 96 new cells**, 24 per window (the cell ids keep the old pattern, e.g. `c4-w1440-y80-e50`, `c8q-w360-q70-s3`; the old grids and their ids are untouched, tested).

| concept | thresholds (as in v5) | cells (4 windows) |
|---|---|---|
| C1 strong trend (`Y`) | q 90 / 95 / 98 % | 12 |
| C2 moderate band of C1 | (70, 90), (85, 95) % | 8 |
| C3 straight trend (`ER`, `Y ≥ 1`) | q 70 / 85 / 95 % | 12 |
| C4 «хуенд» (`Y` high, `ER` low) | (qy, qe) = (80, 50), (80, 25), (90, 50), (90, 25) % | 16 |
| C7 flat, keep set | q 30 / 50 % | 8 |
| C7c flat and dead, cancel | q 30 / 50 % | 8 |
| C8 flat with spikes | q 50 / 70 % × `s` 1 / 3 | 16 |
| C8q quiet with spikes | q 50 / 70 % × `s` 1 / 3 | 16 |
| **all** | | **96** |

**Feature validity at the long windows (checked in code, not assumed; tests `at_1440_bars_the_features_wait_for_the_natr_and_a_gap_costs_the_window_plus_the_look`, `the_long_windows_are_causal_and_the_sliding_median_equals_the_direct_one_…`).** The features read the bars `< i` only. At window `W` the first known minute of a coin is `LOOK + 1 + W` bars after its first bar (the NATR `N_{i−W}` needs 180 clean bars after bar 0, which has no true range): **1 621 minutes (27 hours) at 1 440, 541 at 360**. **One missing bar costs `LOOK + 1 + W` minutes** of unknown feature (the two returns around the hole, then 180 bars until the NATR is back): 1 621 minutes at 1 440, 541 at 360. The fit period (60 days = 86 400 minutes) keeps its threshold after one gap (`86 400 − 1 621 ≥ 20 000`); a coin with a missing bar **every 1 000 minutes has a threshold at 360 minutes (459 of 1 000 known) and none at 720 and 1 440 minutes** (synthetic test): the cell never refuses that coin. So the gate prints, per cell, the coins without a threshold and the unknown fills; **a cell whose unknown share of fills is above 50 % in at least 4 of the 8 parts of a period is labelled «low coverage» and is not read** (written now; the shape of «empty»). The sliding median `Qt_1440` equals the direct sort bit for bit across a gap; the cut-store and poisoned-store causality tests (E1) pass at 360 / 480 / 720 / 1 440 minutes for `Y`, `ER`, `R`, `Qt`, `S`, `V`; the run keeps `--e1 50` on the real store. The yardstick at 1 440 minutes is the NATR of the 180 minutes that ended a day before the minute (the v5 definition, unchanged): a coin whose volatility changed within the day mixes two regimes — named for the critic.

**Gate reading:** the completed-minute gate (v5 § 2: bars `≤ m − 1`; the lag of up to 60 seconds is ≤ 1 / 360 of the shortest window). The tick gate (`--g42`) reads at most 30 minutes (`g_supported`) and is not used; so no `kstore` and no source check are needed for these cells.

## 3. Periods, base, controls, bars

* **Calendar months, UTC (В-347): September 14 – 30** (the base cell's fills start 14.09; September 1 – 13 is the retune's reserve and is not read), **October 1 – 31, November 1 – 30, December 1 – 18.** The check months February – July belong to the retune and are **not read** here. Base = the PS-1424 cell: live control `ctrl-live`, one position per coin, one exit order at the live centre, no time-out, capital per coin = the stored one; 2 entry bases (`r3` = `r3:0.33:0:1:0`, `r2` = `r2:10:p15:a0.33@1`) × 4 grid phases = **8 parts per period, 32 parts**. Inputs (not verified here): October / November / December 1 – 18 = the 24 parts of `tools/p42/tk1125/retune/controls_v4.sh` (`/data/tk1125/retune-v4/controls2/<Oct|Nov|Dec>/entries/fills-<tag>.tsv`, strict contexts `/data/tk1125/retune-v3/ctx/one/<YYYY-MM>`); September 14 – 30 = the same `alpha-wickentry run --month 2026-09-14:2026-09-30 --cut-end` on `ctx/one/2026-09`.
* **P0 — a precondition found in the code.** `src/wickfit/mod.rs` fixes the stored window at `DAY1` = 13.11.2026 (`DAYS` = 337, `NH`, `NMIN`, `NPOS`; `tests.rs`, `regimek.rs`, `regimeek.rs`, `bars.rs` `read_minutes_into_span(.., DAY1)`). November 14 – 30 and December 1 – 18 lie beyond it: a fill there would get «unknown, kept» **silently**. The tape side (`wickwalk::tape`, `wickentry`) has `extend_last_day_to_month`; `wickfit` has not. Not changed here (it moves `NPOS` for every module of `wickfit`). **P0 = the run part's first step:** the `wickfit` window follows the month, the minute store `/data/bars/m42` reaches 18.12.2026 for the coins (not verified), and E0 (the unfiltered base re-walked equals the stored base) shows on old and new months. Without P0 only September 14 – 30, October and November 1 – 13 can run (named with their days).
* **N = 96 cells × 32 parts = 3 072 cell-walks.** Cumulative count of cells of this line: 94 + 87 + 96 = **277** (K cells included); a cumulative bar needs the old cells' draws on the NEW parts, which do not exist, so **no cumulative bar is built; 277 is printed beside every label** (a cell above the best-of-96 bar reads «above the 96-bar only»).
* Controls: **R1** (random skip of the same count, nested per draw / coin / part) and **R4** (the cell's refused flags rotated per coin), 500 draws each; R2 is not read (the size artefact, v8 § 6); R3 / R3b for the best cell of each concept as in v8 § 7.
* Reading unit = the **choice** (base, phase): 8 choices, each with **4 parts, one per period**. `z^R_{c,h}` = the pooled money change of the choice's 4 parts against the cell's own draws; bar of a choice = the 95th percentile over draws of the max over the cells of `z` (an independent permutation per cell; best-of-96), per control; «above» = above both bars. `V1` = above in ≥ ⌈0.75 k⌉ distinct choices (`k ≥ 4`) AND the money change positive in ≥ 3 of the 4 periods; `VC`, `V0`, `VU`, «empty», «low coverage», «isolated», «nested», «vol-proxy» as in v8 § 7 (the cut-offs are ours, flagged for the critic). **Selection split, older → newer:** the pick of each concept on September 14 – 30 + October 1 – 31 (48 days), read on November 1 – 30 + December 1 – 18 (48 days) against a best-of-(number of concepts) bar; the newest block was never read by any trend-filter cell. `regimechoice` is generalised from two months to four periods (Rust, run part).
* **Anchors (a one-line offer, recommended):** the `c4` cells at 60 / 120 / 240 minutes (12 cells, 384 walks ≈ 3.2 minutes, модель) on the same four periods, so that «the signal rises with the window» is read on the same parts; the v5 figure for `c4` at 240 minutes (z16 10.95 on A / B) is on other parts and cannot be compared with a 360-minute cell on September – December. With anchors N for the bars is 108.

## 4. The detector step — RESERVED (the money grid does not run before it; owner: «То есть эта синтетика по которой ты отбраковываешь но по самой синтетике нет вердикта?»)

The v5 / v6 / long-window cells are formulas of ours (`Y_W`, `ER_W`, `S_W`, `Qt_W`, quantile thresholds) for his words «сильный тренд», «умеренный», «просто тренд», «хуенд», «флет», «ровно и даёт пики». Every test so far is money against a same-count skip; **no check says that a flagged minute is what he calls that regime** (`../SPEC.md`, `../README.md`: 0 hits for «validat»). A «forward continuation» test would be one more formula of ours and is **not** added. The step reserved here is **V0: the detector check against chart episodes the owner names** — 30 – 50 episodes (coin, start and end time in UTC, his name for it: «хуенд», «ровно и даёт пики», «палки с выносом стопов», «сильный тренд», «флет») — **pending from him**. The shape (no number written now): per cell, the share of episode minutes the cell flags against its flagged share on the same coins in the same calendar months outside the episodes, counts only; the pass rule is written **after the list arrives and before any flag is read against it** (a Chronicle pre-registration). **Until V0 is done every cell of v5, v6 and this amendment is read as «a rule of ours», never as the owner's regime, and the money grid of § 3 is not started.**

## 5. The timeframe reading — OPEN for the critic (not coded; the owner's «минутное, 5 минутное, 15 минутное, 30 минутное»)

A timeframe measure is `Y`, `ER`, `S`, `Qt` computed on **candles of `s` minutes over `n` candles** (candle returns `r`, `R = ln(C_last / C_{last−n})`, `P = Σ|r|`, `ER = |R| / P`, `Y = |R| / (N_s √n)`, `N_s` = the mean true range of the 180 candles of size `s` before the window). Two definitions are considered; **neither is picked here**:

| | candle size × number of candles | span = `s · n` | what it asks | cells for 4 sizes (`s` = 1, 5, 15, 30 minutes) |
|---|---|---|---|---|
| **T-A** «the same chart» | `s` ∈ {1, 5, 15, 30} minutes × a FIXED number of candles `n` (a chart screen; the values of `n` are open, e.g. 12 / 24 / 48) | grows with `s`: 5 minutes × 24 = 2 hours, 30 minutes × 24 = 12 hours | what a trader sees on the `s`-minute chart | 4 sizes × 3 values of `n` × 24 thresholds = 288 |
| **T-B** «the same span, coarser eyes» | a FIXED span (60 / 240 / 1 440 minutes) × `s` ∈ {1, 5, 15, 30} → `n = span / s` (240 minutes: 240 / 48 / 16 / 8 candles) | fixed | what the candle size alone changes (a coarser candle drops the zig-zag inside it, so `ER` rises) | 3 spans × 4 sizes × 24 = 288; the `s` = 1 row equals window cells that exist (60, 240 minutes) or are in § 2 (1 440): 216 new |

Common open points: (1) **candle alignment** — clock-aligned completed candles (what a chart shows; the gate lags up to `s` minutes, 30 at the worst; the tick gate cannot read them) against the rolling g-anchored candles of v6 § 3a (no lag, not what a chart shows); (2) **the yardstick** — `N_s` (180 candles of size `s`: 3 hours at 1 minute, 90 hours at 30 minutes) against the one-minute NATR scaled by `√s`; (3) the values of `n` (T-A) or of the spans (T-B); (4) `n` ≥ 3 (one candle has `ER` = 1 by definition); (5) the unit of the money grid (cost: 288 cells × 32 parts = 9 216 walks = 4 655 s ≈ **78 minutes** at 1.98 cell-walks/s, модель, for either definition) and the choice of the best-of-N. **Size of the code, to say it plainly (not written):** clock-aligned candle arrays and their NATR / spike / median prefix sums per size in `Core` (≈ 150 lines), candle size and count in `Feat` / `Plan` / `Cell` (a new field on a struct used by `cells_tsv`, `parse_cells`, `Cell::new` and every test literal, an optional 7th column in the cells file so old files still parse) (≈ 100), the feature series and E1 wiring in `regime_run.rs` (≈ 100), tests (≈ 200): **about 500 – 600 lines of Rust in a new `regimetf.rs` + `regimetf_tests.rs` plus small edits**, several times the window-list edit of § 2; it waits for the pick of T-A / T-B, the alignment and the yardstick.

## 6. Run command and modelled wall (srv, one unit under the engine lock; the glue `tools/p42/tk1125/run_trend_windows.sh` is written by the run part; NOT started before § 4 is done and P0 holds)

```
alpha-wickfit regime --grid w --print-cells > windows-cells.tsv                      # 96 cells
# per period p: SEP 2026-09-14:2026-09-30 · OCT 2026-10-01:2026-10-31 · NOV 2026-11-01:2026-11-30 · DEC 2026-12-01:2026-12-18
alpha-wickfit regime --part <8 parts of p> --grid w --m42 /data/bars/m42 --month p --out $R/regime-p --threads $THREADS --e1 50
alpha-wick walk (every filtered file over the base cache) · alpha-wick regimenull (R1, 500) · alpha-wick regimecheck --check shift (R4, 500) · alpha-wick regimechoice --grid w (4 periods)
```
`THREADS` = all srv threads under `flock /data/p42-engine.lock systemd-run --unit=tk1125-windows --collect --wait -p MemoryMax=40G`; nothing heavy on the owner's PC.

**Modelled wall (rates measured on srv, counts here):** base = 759.4 s for 1 504 cell-walks = **1.98 cell-walks/s** (v5 pass, `../README.md` line 21; v6 1.80/s). Lever: only the 96 new cells are walked, cores = all srv threads, cells whose filtered files are byte-equal are walked once.

| stage | count | wall | label |
|---|---|---|---|
| gates, minute reading (v6: 21.5 s + 24.4 s per month) | 96 cells, 4 periods | ≈ 100 – 200 s; the 1 440-minute `Qt` is the only new cost | модель |
| E0 (v6: 89.5 s for 16 parts) | 32 parts | ≈ 180 s | модель |
| walks | 96 × 32 = **3 072** | 3 072 / 1.98 = **1 552 s (25.9 min)**; at 1.80/s 1 707 s (28.4 min) | модель (measured rate × count) |
| nulls R1 + R2 (v6: 21 187 part-draws/s) | 1 536 000 part-draws | ≈ 73 s | модель |
| R4 (v6: 696 000 part-draws in 56.7 s) | 1 536 000 | ≈ 125 s | модель |
| **all** | | **≈ 2 080 – 2 240 s = 35 – 37 minutes** | модель |

## 7. Weaknesses named before the critic reads

1. **The detector gap is not closed by this amendment** (§ 4): until V0, a long-window cell is «a rule of ours». A money result at 1 440 minutes says what the rule does, not what the owner's regime does.
2. **P0** is a precondition: without it the November 14 – December 18 numbers are not valid.
3. **Long windows lose coins to gaps** (§ 2); a long-window cell may be «low coverage» and not read.
4. **September is September 14 – 30** (17 days) and December is 18 days: short blocks, few coin-months; per-period counts are printed.
5. **Not counted:** exit / entry messages, the refused-then-re-placed rung (v5 § 12 (1)), the zero delay between a minute's close and the decision.
6. **The window curve mixes periods** unless the anchors (§ 3) are switched on: 30 – 240 minutes are on A / B, the new cells on the calendar months.

## 8. Next

1. The owner's list of chart episodes (§ 4) — pending; the critic on this draft and the pick of T-A / T-B (§ 5) → PASS before anything is registered (Chronicle `psec add --prereg`, one amendment).
2. P0, `regimechoice` for four periods, `run_trend_windows.sh`, V0; then the run on srv when the engine lock is free.
3. After the labels: the owner's direction questions only (money, direction, risk).
