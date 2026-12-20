# TK-1125 retune: the joint grid for the wick base cell `ctrl-live-onepos` — spec v1 (executor, 20.12.2026, В-347 / В-348 / В-349)

Status: **spec only. Nothing run, nothing registered, no number of the new months read.** The critic reads it next; the registration (`chron.py psec add --prereg`) comes after the critic's PASS and before the first number. Labels: **измерено** = counted on stored files / logs of the card, **модель** = my arithmetic on a measured base, **догадка** = a choice of mine; **ours** = a reading or a threshold of ours, not the owner's. Unscored → «не посчитано».

Owner words (verbatim): «перетитровывай, добавляй шагов, обязательно прогоняй не по одному гиперпараметру а по много сразу тоже» · «делай, прогоняй на скорость надо быстро чтобы» · «оптимизируй будущее смотри прошлое» · «ну и несколько месяцев точно нужно. декабрь по вчера» · «бля какой смысл не трогать будущее?» · «и то и это unseen» · «МЕСЯЦ а не рандомный набор дат или не 30 ДНЕЙ». Decisions: В-347 (calendar months), В-348 (tune on the newest days, check on past months no tuning has read), В-349 (this task).

## 0. What the base cell is, and where its numbers live

`ctrl-live-onepos` is not one engine: it is **two live entry bases + one exit row + one book unit** (measured, card «One position per coin», `one-position/README.md`):

1. **Entry**: `alpha-wickentry` bases `r3:0.33:0:1:0` (gate refuses at the fill) and `r2:10:p15:a0.33@1` (the same gate as a mask on the armed seconds), 4 grid phases (+0 / 250 / 500 / 750 ms) = 8 parts per month (`src/wickentry/run.rs:53-62`, `kb/task/TK-1125/size-levers-prereg.md` § 5). Windows = every armed window of the month, all coins the selector arms (A: 1 835 windows on 71 coins; B: 1 291 on 86 coins, `r7-inputs.md`).
2. **Exit**: one maker limit at the live Kalman centre, re-pegged every grid second, no stop, no take, no time-out; `src/wickentry/walk.rs`, the walker row `ctrl-live` (every one of the 26 `P_*` slots is 0, `src/wickwalk/kernel.rs:42-67`). Fees maker 1.4 / taker 3.5 bps.
3. **Book unit**: `onepos` = the fills of one window on one side are the adds of one position, ONE exit order at the live centre. Money equals `ctrl-live` to the cent (21 711 of 21 711 rows bit-equal, 16 parts), exit messages −52.3 %. `onepos` accepts only the zero row (`src/wickwalk/position.rs:150`, `src/wickwalk/io.rs:227-229`): **no stop, take, size lever or coin pause can sit on this cell without code**.

Consequence for the design (модель, § 4): money, drawdown and positions of every entry / centre cell can be read from the entry engine itself (its built-in exit `walk_centre` = `ctrl-live`, equality with the stored runs 0 mismatches in 8 of 8, `data/wick-only/g128-r2-w120-rust/README.md`) plus a position reducer that is checked against `onepos` on the 16 stored parts. The walker with its tape cache is used only for the last gate.

## 1. Parameter inventory

Columns: where (code / data) · live value · what the old grids tried (card, `spec-v3.md` § 2.2, `size-levers/`, `coin-levers/`, `trend-filter/`, `exit-depth-stop/`) · proposed levels (the step is the finer one; «code» = needs a code change before the run, § 4.4). **Role**: AXIS = in the joint grid; FIX = fixed with the reason; REF = a reference cell only; LATER = needs code or data, not in this round.

### 1.1 Entry ladder, gate, arming (E) — runtime in `Cell` / `Params` unless «code»

| id | parameter | where | live | old grids | proposed levels | role |
|---|---|---|---|---|---|---|
| E1 | rung burst window W, s | `cell.rs:33`, `run.rs:40` | 10 | R2 {10, 20, 30, 60}; P8 / G128 {120}; the R2 best W60 | 5, 10, 15, 20, 30, 45, 60, 90, 120 (9) | AXIS |
| E2 | floor under the rungs | `cell.rs:11` | the coin's own p15 floor (σ) | R2 {none, 1, 2, 3 %}; «the floor decides whether a cell keeps the money, not the tail» | none, 0.5, 1, 1.5, 2, 2.5, 3, 4, 5 % of the price (9); p15 stays a reference cell | AXIS |
| E3 | approach-share threshold `th` (R_short / R_long) | `cell.rs:25` | 0.33 | R2 {none, 0.2, 0.33}; R3 0.33 | 0 (off), 0.15, 0.2, 0.25, 0.3, 0.33, 0.4, 0.5, 0.6 (9) | AXIS |
| E4 | share window pair (short, long), s | `cell.rs:8` `SHP` (3 pairs, `q < 3`) | (10, 60) | R2 {(5, 30), (10, 60), (20, 120)} | add (3, 20), (30, 180) → 5 pairs | AXIS, code |
| E5 | depth gate `d` (rung ≤ d units from the centre) | `cell.rs:23` | none | R2 d10, d15 as THE ONE gate | off, 6, 10, 15, 20, 30 (6); together with E3 (R2 never ran two gates) | AXIS, code (a gate is one enum today) |
| E6 | ladder scale s (all multiples × s) | `engine.rs:75` `Params.lad`, `run.rs:41` | 1 (multiples 0.5 1 1.5 2 3 4 6 8 12 16 × the burst unit) | never (D1 «NEVER»; R0b counts per rung only) | 0.5, 0.75, 1, 1.25, 1.5, 2 (6) | AXIS |
| E7 | outer rung (how many of the list are placed) | `run.rs:41` | 10 rungs, last 16 | never; rung 9 has 10 fills on 5 coins (spec v3 D1) | first n of 0.5 … 16, 24, 32; n = 6, 8, 10, 12 (4) | AXIS |
| E8 | inner rungs dropped | `run.rs:41` | 0 | never; overlaps E2 on purpose (the floor already removes inner rungs on quiet coins) | drop first k = 0, 1, 2, 3 (4) | AXIS |
| E9 | selector top-N by the hour rank | `grid.rs:337` `MAIN_SELECTOR.n` | 20 | R6 {10, 20, 40} on the E1 ungated base: top 10 «better» at exactly 3, others not different | 8, 12, 16, 20, 30, 40, 60 (7) | AXIS |
| E10 | the rank's NATR window H | `alpha-wickfit watch` (rebuilds `watch.npz`) | 3 h | R6 {1, 3, 6 h}: not different | — | LATER (one rebuild per H; added only if E9 ranks high) |
| E11 | known wicks needed to arm k | `run.rs:48` `ARM0` | 1 | A3 alone never run as a RUN; R6 removed A3 + A5 together | 1, 2, 3 (3) | AXIS |
| E12 | arming window w, min | `run.rs:48` | 1 440 | G128: 12 h arm holds 4 of 4 phases on the R2 base, 24 h with cap 3 too | 360, 720, 1 440, 2 880 (4) | AXIS |
| E13 | 1-s range gate, in σ | `run.rs:44` `GATE_SIGMA` (const) | 1.5 | never (spec v3 C1 «NEVER») | 1.0, 1.25, 1.5, 2.0, 2.5, 3.0 (6) | AXIS, code (const → argument) |
| E14 | cap on same-side positions (the pyramid depth cap) | `engine.rs:75` `Params.cap_n` | none | R3 {none, 6, 4, 2}; G128 {2, 3, 5} | none, 2, 3, 4, 6, 10 (6) | AXIS |
| E15 | cap mode (0 dropped / 1 re-armed) | `run.rs:435` | 1 | R3 both; no per-mode result in the card | — | FIX at 1 (the live string); an axis only if the sensitivity asks |
| E16 | re-entry (a): re-arm the rung after a centre exit | `engine.rs:75` `Params.reentry` | off | R3 +41 pp money ungated / +35 pp gated, tail unchanged; G128: on never holds more phases than off | off, on (2) | AXIS |
| E17 | latency, ms | `run.rs:33` `LAT` | 4 | latency 6 / 4 / 3 / 2 ms (L-1022): 2 ms +43.66 $ (A), +16.87 $ (B), 95 – 96 % of it exit-only | 2, 4, 6 on the finalists (sensitivity, not tuned): the owner's «задержка 4 мс но можно покрутить до 2 мс как базовую» | FIX 4, sensitivity at the end |
| E18 | one order per price; target guard | `engine.rs` | rules | F1 refused 0 fills in all R3 / R5 cells; F3 fired 0 times | — | FIX (rules, never bound) |

### 1.2 The centre (K) — the Kalman-like filter of the base; ONE array serves the rung levels AND the exit target

| id | parameter | where | live | old grids | proposed levels | role |
|---|---|---|---|---|---|---|
| K1 | gain KG per 1-s step (memory ≈ 1 / KG s) | `filter.rs:5` (const; a copy at `wickwalk/kernel.rs:32`) | 0.05 (≈ 20 s) | R1 τ 2.5 … 40 s × hold (22 cells, E1 windows, event clock): only τ ≤ 5 s lowered the tail, 20 of 22 «worse»; R5 exit memory {5, 20, 80 s}: 5 s «worse» | 0.025, 0.035, 0.05, 0.07, 0.10, 0.14 (6) | AXIS, code |
| K2 | gain of the EXIT target only (a second filter run) | new | = K1 | «two centres (5 s for the exit, 20 – 40 s for the depth)» is in spec v3 § 5 «never titrated» | same as K1, 0.5 ×, 2 × (the three; «same» is the default) → 3 levels | AXIS, code |
| K3 | innovation clip CL, in σ | `filter.rs:6` | 4 | never (B4 «NEVER») | 2.5, 3, 4, 5, 6 (5) | AXIS, code |
| K4 | σ window NW, s | `filter.rs:7` | 1 800 | never | 600, 1 200, 1 800, 3 600 (4) | AXIS, code |
| K5 | σ floor, share of the price | `filter.rs:258` (`2e-4`) | 0.02 % | never | 0.01, 0.02, 0.04 % (3) | AXIS, code |
| K6 | warm-up `SMIN` 300 s; σ recomputed every 10 s; factor 1.4826; grid step 1 s | `filter.rs:4, 8, 254, 256` | — | R1 tested the event clock vs the grid (band 0.000 pp by construction), R2 kept the grid | — | FIX (computing / estimator constants; the 4 phases are the clock noise band) |

### 1.3 Exit (X)

| id | parameter | where | live | old grids | proposed | role |
|---|---|---|---|---|---|---|
| X1 | the exit rule: live centre, re-pegged each second | `walk.rs` | rule | R0 recount: of E1's 212 rules 162 differ BELOW the centre exit, 0 above (E2: 114 below, 2 above); R5 on the R2 base, 110 cells: 2 better (an artefact), 55 worse, 53 not different; G128: 10 of 32 exit cells keep the tail cut at ≥ 50 % of the no-exit money (a lower bar); the depth stop is not readable after the base close in 0 of 8 choices | — | FIX (the owner's «Центр, как сейчас») |
| X2 | exit-only latency | `latency-msgs/README.md` «Next» | = E17 | 95 – 96 % of the 2 ms money is exit-only | 2 / 4 ms exit with 4 ms entry | sensitivity with E17 |
| X3 | rung stop `rgk` × D beyond the deepest rung; X4 ladder off after a stop `offd` | `kernel.rs` `P_RGK`, `P_OFFD` | 0 / off | 47 stop cells on A: `stk-rgk0.25-offw` 20.1 → 14.8 % MTM dd at 90.9 % of the money (picked from 47 on one month, then a selection null) | 0, 0.1, 0.25, 0.5 × off / on | LATER (`position.rs` takes only the zero row) |
| X5 | the other 20 walker slots (take, rr, cut, breakeven, trail, far leg …) | `kernel.rs:42-67` | 0 | R5 / E1 / E2 | — | FIX 0 |
| X6 | fees maker 1.4 / taker 3.5 bps | `walk.rs:9-10` | — | VIP-0 variants on passes 1 – 5 | — | FIX; a sensitivity line at the end |

### 1.4 Size and add-on (S)

| id | parameter | where | live | old grids | proposed | role |
|---|---|---|---|---|---|---|
| S1 | lot 500 $ per fill | `rank.rs:15`, `kernel.rs:29` | 500 | never (H1 «NEVER»); with a deposit named and no leverage the lot is a scale, not a result | — | FIX |
| S2 | add-on depth per coin = E14 (cap) + E16 (re-entry) + the ladder (E6 – E8) | engine | no cap, no re-entry, 10 rungs a side | R3 / G128 (above); in the book: largest open size 10 lots = 5 000 $ (`1000000BOBUSDT`), 742 of 902 coin-parts hold 2+ lots | the AXES E6 – E8, E14, E16 | AXIS (not a separate parameter) |
| S3 | size cut in a loss (`scut` R × f), NATR size, rung weights (`rwt`) | `kernel.rs` `P_SCUTR`, `P_SCUTF`, `P_NATRSZ`, `P_RWT` | off | size levers PS-1421: 18 cells, 0 reach a thesis count of 5 of 8; `-rwF` = more size, exposure 1.30 – 1.34 ×, money 118 – 124 % of the host (a proportional change) | — | LATER (zero-row rule of `onepos`) |

### 1.5 Coin filters (C)

| id | parameter | where | live | old grids | proposed | role |
|---|---|---|---|---|---|---|
| C1 | coin universe | context export | **all coins the selector arms** (the old 71-coin list was fixed by the month that followed it: `r7-inputs.md`) | A 71 coins, B 86 coins | the same rule on every month | FIX |
| C2 | 24-h quote volume floor | context | 1 M$ | Q1 3 M$ refuses 0 fills; Q2 10 M$: 8 coins' mean MTM dd falls ≥ 1 pp and 0 rise, a count the critic called possible bookkeeping (coins that lose all their fills) | — | FIX |
| C3 | pause after N losses in a row × H; day loss −N R × H; bar at −3 R | `coin-levers/` | none | 12 cells PS-1420: none carried, D4 inside its own null (17.1 %), B1 luck-sized | — | LATER (needs the position unit, not the fill) |
| C4 | K1 `src` stood-aside list; per-coin fit / watchlist | `run.rs:796, 872` (a label, no branch) | not used | per-coin v6: label BLIND on both test months | — | FIX off |
| C5 | trend filter (cancel new entries in a trend regime), 87 cells v6 | `src/wickfit/regime*` | off | L-1030: V1 0, VC 0, V0 85, no cell above both best-of-87 bars | — | FIX off |

### 1.6 The window builder (W) — an input of this grid, not tuned in it

Catalogue wick (depth ≥ 2 %, ≥ 5 typical ranges, ≥ 60 % of the range, ≥ 2 × body, NATR rank ≥ 90 %), known 20 min after the wick, ≥ 5 earlier known wicks, window ≤ 2 h, `WARM` 2 h and `TIMEOUT` 600 s of the tape slice (`run.rs:31-32`). Python today; the Rust ports (events + bursts, armed windows) are in flight. A change here is a new window set per level, so it is **LATER** and listed only so that the count is complete.

**Counts (измерено by this table):** **37 table rows** (E 18, K 6, X 5, S 3, C 5; a row can stand for a group: K6 four constants, X5 twenty walker slots, S3 three levers, E18 two rules, C3 three pauses) **+ 10 window-builder numbers** (§ 1.6). Roles of the 37: **19 AXIS** (+ S2, the same axes seen as the pyramid), **12 FIX**, 1 sensitivity-only (X2; E17 is FIX plus a sensitivity line), **4 LATER** (E10, X3 / X4, S3, C3). The grid uses **19 axes: 14 entry (E1 – E9, E11 – E14, E16) and 5 filter (K1 – K5)**. «Code» items: E4, E5, E13, K1 – K5 (§ 4.4).

## 2. Joint design

**Why not a full factorial (измерено by arithmetic):** the 14 entry axes alone have 9·9·9·5·6·6·4·4·7·3·4·6·6·2 = 12 697 896 960 level combinations, × 1 440 filter combinations = 1.8·10¹³. At 0.25 thread-s per cell-month (§ 4.1) that is about 7·10⁶ days of an 8-thread host (the entry side alone about 4 700 days). A full factorial is affordable only on a block of about five or six axes (the five gate axes E1 – E5: 9·9·9·5·6 = 21 870 cells ≈ 5 600 thread-s per month, модель).

**Three stages, all cells are RUN cells (gate and caps inside the engine; the R2 «flag» cells differ from their runs by up to 20 pp of drawdown, spec v3 § 2.3, so no flag shortcut):**

1. **Stage 1 — screening, crossed Sobol.** 500 entry points (scrambled Sobol over the 14 entry axes, level = ⌊u · n⌋, fixed seed written in the registration) × 40 filter points (Sobol over the 5 filter axes) = **20 000 cells**, 2 phases (+0 / +500 ms), on the tune months. The crossing keeps the filter effect and the entry effect separable. Output: the objective S (§ 6.2) per cell, then the sensitivity of S to each axis (main effects and the 20 largest two-way interactions from a regression on the level indices, permutation importance as a second view) → the **six most important axes** for stage 2.
2. **Stage 2 — local full grid.** The top **3 regions** of stage 1 (centres at least 3 stage-1 steps apart on the six axes). Per region the six axes get **5 finer levels** (centre ±1 and ±2 half-steps of stage 1; the other 13 axes fixed at the region's values) = 5⁶ = **15 625 cells**, 3 regions = **46 875 cells**, 4 phases. These are the cells the neighbourhood rule reads.
3. **Stage 3 — one look at the check months** (§ 5): the 5 plateau centres + the 3 live / R2-best controls, their 729-cell neighbourhoods (the 3⁶ block of stage 2 around each centre, 3 645 cells), and a **calibration sample** of 2 000 stage-1 cells stratified by tune score (10 deciles × 200) on 10 of the 40 filter points — reported as the tune → check rank correlation, **never a selection input**.

**Controls in every stage and every month (REF):** the two live bases `r3:0.33:0:1:0`, `r2:10:p15:a0.33@1` (current KG 0.05, CL 4, NW 1 800, floor 2·10⁻⁴), and the R2 best `r2:60:2:a0.33@0` (= W60 / 2 % / 5·30 s).

**Trial count (written before the run):** stage 1 20 000 + stage 2 46 875 = **66 875 cells on the tune months**; stage 3 adds 3 645 + 2 000 + 30 cells on the check months (no selection from them). Report **the distinct fill sets** next to the cell count (a cell whose fills are the same set as another is one trial; the walk memo found 3.8 % distinct fills per window and phase in the R2 grid, измерено, `data/wick-only/g7-r2-phase-rank-rust/walk-memo.md`). The 4 phases are the noise band of one cell, not trials.

## 3. Data and hold-out (В-347, В-348)

**Months are calendar months, UTC** (В-347); a partial month is named with its days. The tick store starts 12.12.2025 (our reading, В-348); data through 19.12.2026 is being built by other tasks (ticks and bars, events + bursts, armed windows).

**Tune set** (В-348: the newest days, no longer kept untouched; В-349: «декабрь по вчера»): **T2 = November (1–30) + December 1–19** = 49 days = the minimum; **T3 = T2 + October (1–31)** = 80 days. **Recommendation (ours): T3**, because the owner wants «несколько месяцев точно» and T2 is 1.6 months; October's second half and November 1–13 are the month the live values were fitted on, so the live control is *favoured* on them and a gain of the new cell over it is conservative. The critic decides. Costs of both in § 4.2.

**Check set — past calendar months no tuning has read.** Count from the card, month by month (ours; the card never made this table):

| segment | days | what read it (the card) | base cell walked? | clean for B-348 |
|---|---|---|---|---|
| 12.12.2025 – 31.12.2025 | 20 | passes 4 / 5: **all** in-state coin-days (set b 2 000 + set i 6 580 = 8 580 of 12.12.2025 – 31.05.2026); step 0 catalogue and per-coin fit (12.12.2025 – 13.11.2026); K1 paper trade of the older ladder on every armed window of the seen days | no | yes by the strict reading (see below) |
| January – August 2026 | 31 + 28 + 31 + 30 + 31 + 30 + 31 + 31 = **243** (8 full months) | the same passes 4 / 5 (set a: all 7 575 in-state coin-days of 01.06 – 13.11 plus pass 2 139 + pass 3 1 000), the same catalogue and per-coin fit | no | yes (strict) |
| 01.09 – 13.09.2026 | 13 | same | no | yes (strict) |
| 14.09 – 13.10.2026 («B») | 30 | R7: the chosen cell (held out for the stop-cell choice, «not for the entries», `r7-month-choice.md`), per-coin v6 test month, size-levers cut capital and K per base | yes (8 parts) | **no** |
| 14.10 – 13.11.2026 («A») | 31 | every tuning pass of the base: R0 – R6, E1 / E2, stops, size, coin levers, trend filter, exits, latency | yes | **no** |
| 14.11 – 13.12.2026 («C») | 30 | window P3 (PS-1416 / 1417) read once at 30 dates (L-1010) with the older cell; coin-mode count on stored events | **no (month-C walks were never built)** | no — it is a tune month now |
| 14.12 – 19.12.2026 | 6 | nothing | no | unseen; a tune month now (В-349) |

**The count, ours:** by the strict reading «no pass produced a number of the base cell's money or drawdown on it» the clean past stretch is **12.12.2025 – 13.09.2026 = 276 days = 8 full calendar months (January – August) + December 12–31 + September 1–13**. By the loose reading «no pass of the wick family opened any coin-day of it» the clean count is **0 months**: passes 4 / 5 opened every in-state coin-day (8 580 + 8 714) of 12.12.2025 – 13.11.2026 with an older cell (EMA centre, levels ≥ 4 % from it), descriptive, trial counters 3 and 4; they chose no parameter of the base cell but they gave the direction. The check is run on the strict count and the loose one is printed beside every check number.

**Check months of this run (single look, ours):** **February, March, April, May, June, July 2026** = 28 + 31 + 30 + 31 + 30 + 31 = **181 days, 6 full calendar months**. **Held back unread as the reserve for a second round:** 12.12 – 31.12.2025 (20 days), January, August, 01.09 – 13.09 (95 days in all) — December / January sit under the thin end of the window rules (a window needs ≥ 5 earlier known wicks, so the earliest months have few windows: **не посчитано** — step 0 counts the windows per calendar month from the stored `frozen.npz` / `skipped.npz`). A month read as a check is used up: a second tuning pass must not use it again (RULEBOOK § 4); after this run 95 clean days remain, then the days after 19.12 (a forward check, on the owner's word).

**Contexts needed:** the tune months from the in-flight ports (their own equality gates against the stored A / B contexts); the check months by the existing exporter `tools/p42/tk1125/wick_entry_export.py ctx` with `R7_MS0` / `R7_MS1` (35 s a month, glue only) and `r7_inputs_check.py` (26 s; missing tick days must be 0). Controls on the check months need the same contexts, nothing new.

## 4. Cost and the srv wall

### 4.1 The measured base and the model

Measured (srv, engine lock, `data/wick-only/g7-r2-phase-rank-rust/grid-stage2.md`): the whole R2 grid — 145 passes (17 floor-only + 128 RUN), 273 output cells, 4 phases, month A, 1 835 windows — **33.3 s wall on 3 threads = 99.9 thread-s** after the walk memo and stage-2 work. The profile shares (thread-s): decode 26, `grid_filter` 13.4, `second_arrays` 16.3, features ≈ 6.4, marks 19.3, `gen` 8.2 (the rest ≈ 10). From it (модель):

| item | thread-s | derivation |
|---|---|---|
| decode of a month, once per run | 26 | the decode line above |
| one filter setting (filter + arrays + features for 9 W) | 44.1 | 13.4 + 16.3 + 6.4 · 9 / 4 |
| one RUN cell, 4 phases, one month | 0.127 | 8.2 / 145 + 19.3 / 273 |
| the same × 2 (safety: more fills per cell than the R2 average) | **0.254** | used below |
| 2 phases (stage 1) | × 0.5 on the last two lines | |

**Why the walker is not in the grid loop (измерено + модель):** the 16 onepos walks of A + B took **99.3 s** at 8 threads = 3.1 s per cell-walk of one part (24.8 thread-s), and every new fill set needs its own tape cache (683 s for A + B, ≈ 340 s a month). Stage 1 through the walker would be 20 000 cells × 24 parts (3 tune months × 8) × 3.1 s = **at least 17 days** (the tape caches not counted); through the entry engine it is § 4.2. The walker runs once at the end, on the winners, for the reconciliation.

### 4.2 Wall (модель; the base above is measured, the rest is my arithmetic; ±2 × is the honest band until the pilot)

One «month unit» = a month the size of A (1 835 windows, **не посчитано** for the new months — the pilot counts it). T2 = 1.63 units, T3 = 2.63 units. 8 threads = the 16 onepos walks' setting; 3 threads = what the stage-2 measurement ran on with a neighbour busy.

| stage | cells | thread-s T2 | wall 8 thr | wall 3 thr | with October (T3) wall 8 thr |
|---|---|---|---|---|---|
| pilot (1 filter point, 300 cells, Nov, 4 phases) | 300 | 146 | 18 s | 49 s | — |
| 1 screening | 20 000 | 5 628 | 12 min | 31 min | 19 min |
| 2 local grids | 46 875 | 20 566 | 43 min | 114 min | 69 min |
| 3 check (6 months) | 5 675 | 12 791 | 27 min | 71 min | 27 min |
| **total** | **72 550** | **38 985** | **81 min** | **3.6 h** | **115 min** |

Plus: context cuts 6 × 35 s, the build (7 min 20 s measured for `alpha`), the walker gate (§ 4.3). **The stated bound: whole run ≤ 2 h on srv at 8 threads with October, ≤ 1.4 h without (модель; ×2 if the pilot says so).** Levers used: rayon over windows × coins (the grid's existing unit), one decode per window for every filter point and cell, the walk memo across cells, 2 phases in stage 1, filter points as the outer loop (a filter point costs 44 thread-s, a cell 0.25).

### 4.3 Pilot and stop rules (the speed convention В-324: v/s, wall, cores, load)

Before stage 1: the pilot above on November. **Stop and re-plan if** wall or RSS is more than 2 × the model, or if the per-window decode is not shared across the filter points. The run report carries cells·months/s, wall, cores and the load line. Memory is **не измерено** (the marks keep a small streaming state per (cell, coin), `marks.rs`; 20 000 cells × ~90 coins × 4 phases is a few GB, the unit gets `MemoryMax 40G`).

### 4.4 Code before the run (Rust; Python is context glue only, В-339)

1. `FilterParams` (KG, KG_exit, CL, NW, σ floor) as an argument of `grid_filter` / `filter_from_y`, **defaults bit-equal to the constants** (gate: the stored A / B contexts reproduce `ctrl-live`, 0 mismatches, as in G128); a second centre array for the exit target when KG_exit ≠ KG.
2. `GATE_SIGMA` and `SHP` as arguments; a gate that is the conjunction share ∧ depth.
3. A driver `alpha-wickentry retune`: axes file (levels, seed) → Sobol cells, decode once per window, filter-point loop, cell loop, phases, writes per (cell, phase, **day**) rows so any calendar month is a reducer cut.
4. The account book per cell inside the driver: realised $ by exit day, open notional by instant (peak and p99), positions (same-side fills of a window = one position, as `onepos`), largest open lots per coin, the loss streak by position, end-of-tape exits (`how` = 3). **Gate: it equals `onepos` on the 16 stored parts — 11 906 positions from 21 711 fills, the largest size 10 lots, money 0.00 $.**
5. A reducer `alpha-wick retune-report`: Sobol sensitivity, neighbourhood rule (§ 6), the monthly tables of § 5.
6. Tests, `clippy -D warnings`, fmt and the lint budget 8 of 8 on the touched modules; a verifier LAND before the run; one engine at a time under `/data/p42-engine.lock`.

## 5. Reporting (RULEBOOK § 5; per calendar month, В-347)

**Line 1 of a result:** the best cell's verdict in trading words + the number, then the table. **Per calendar month, one row** (tune months and check months in separate blocks, the controls beside every candidate):

| column | definition |
|---|---|
| перехай, days | the longest stretch without a new account high, **day axis = exit day** (the open card A-C10 is named, not settled); in a tune block the high runs across the consecutive months, in a check block it restarts at each month's start |
| month % of the whole deposit | net $ of the fills **entered** in the month (as the stored tables) ÷ D, no leverage; the deposit D and the $ beside it |
| DD % of D | realised by exit order (all cells); the marked (MTM) account drawdown from the walker's equity for the finalists only |
| WR | positions (the `onepos` unit), win rate with n; avg win and avg loss each with their counts |
| Sharpe | daily P&L by exit day inside the month, √365, n days printed (n = 19 – 31: small) |
| losses in a row | the longest run of losing **positions** by exit time |
| n | positions and fills; end-of-tape exits (`how` = 3) as a share |
| pyramid depth per coin | the largest same-side lots open at one instant on one coin (× the 500 $ lot = the coin's leverage on its base lot, e.g. 4 ×) with the coin; the coin's depth as % of D |
| account leverage | the peak open notional of the month ÷ D (≤ 1 in the tune months by the definition of D; a value above 1 in a check month is printed as the leverage the tune-month deposit would have needed) |

**Deposit D (ours, the card names none for the wick strategy; open point 2 for the critic):** the **peak simultaneous open notional** (lots × 500 $, all coins, 4 phases' worst) of the cell over the tune months, frozen before the check. «No leverage» then means the peak is 100 % of D. A cell that pyramids deeper or opens more coins at once needs a bigger D and earns less per deposit; this is how the add-on depth shows up as leverage. Beside it: the p99 of the open notional and Σ over coins of the per-coin capital of `r7-capitals.csv` (the older denominator, so the new tables connect to the old ones). The per-coin tables of the card stay in % of the coin's capital (R7 rule).

**Robustness block** (RULEBOOK § 5 «monthly table + a robustness block»): months ≥ 0 and months ≥ 3 %; the worst month and the worst 3-month stretch; the sum without the best coin, the best 3 coins and the best day; by phase (the band); the parameter neighbourhood (§ 6.3); by quarter only where the months allow it. Every number with its trial count (§ 2); drawdown is «one realization».

## 6. Selection rule — written before the run, **plateau not peak** (ours; the critic may amend before the registration)

1. **Admission (per cell, all phases of the stage; tune months only).** (a) net ≥ 0 in every tune month («not minus» in each month, RULEBOOK § 4, owner 28.09); (b) ≥ 100 positions per tune month (the old parts held 633 – 842 per part); (c) net without the best 3 coins ≥ 0; (d) end-of-tape exits ≤ 5 % of fills.
2. **Score.** S = median over phases of (mean over the tune months of month % of D) − ½ · (the largest − the smallest of that mean over phases). A cell fragile to the clock pays for it.
3. **Neighbourhood and plateau.** In a stage-2 region the neighbourhood of a cell is the 3⁶ = 729 block (itself ±1 half-step on each of the six axes); only cells with the full block are candidates. **Plateau score = the 25th percentile of S over the block.** A candidate qualifies when ≥ 90 % of the block is admitted, the plateau score > 0 and its own S ≤ 1.5 × the block's median S (no isolated spike). Rank by plateau score; carry the **top 5 centres at least 3 half-steps apart** + the three controls to the check. Nothing is selected by the best single cell.
4. **The check (one look, 6 months).** For every carried cell the table of § 5. Label by a rule written now (ours; a label, not a closure, В-282): **HOLDS** = ≥ 5 of 6 check months ≥ 0, the 6-month sum > 0, and the check mean ≥ ½ of the tune mean; **HOLDS-SMALLER** = sum > 0 but one of the others fails; **NOT-HOLDS** = sum ≤ 0; and in every case the comparison with the live control on the same months (the three controls are run for all months). The share of the 729 neighbours with the 6-month sum > 0 is printed as the plateau out of sample.
5. **What the stage-1 numbers are not:** the best-of-20 000 / 66 875 is **a direction**, not a result; the calibration sample (§ 2, tune → check rank correlation, and the check mean of the top decile) is how much of the tune score survives, printed whatever it is. A shuffle null of the best-of-N is **не посчитано** (none exists for this grid; the phase band and the check are the only noise measures; a null of the whole pipeline on a time-shifted tape is open point 6).
6. **No parameter left behind:** the sensitivity table lists every one of the 19 axes with its effect on S, including the ones the grid then fixes.

## 7. Run order

0. Counts (cheap): windows per calendar month, tick days per coin per month, positions per month of the old A / B parts. 1. Code § 4.4 + gates + verifier LAND. 2. Contexts. 3. Pilot (§ 4.3). 4. Registration after the critic's PASS (axes file, seed, the rule of § 6, the trial count, the check months — all before the first number). 5. Stage 1 → sensitivity → stage 2 → the plateau list. 6. Freeze the carried list in the Chronicle. 7. Stage 3, once. 8. Walker gate on the winners: `ctrl-live-onepos` reconciliation on the tune months (tape cache, 16 walks per month pair), the order-message count is not part of this (В-342). 9. Report; the critic reads it; then, as В-349 item 4 says, the critic re-reads the closed or labelled hypotheses against the new months — **not in this spec**.

## 8. Open points for the critic

1. **October in the tune set** (T3, our recommendation) or only T2.
2. **The deposit D** (§ 5): peak simultaneous notional vs Σ per-coin capital vs a number from the owner. The peak is one realization of a path.
3. **Thresholds of § 6** (100 positions, the 90 % of the block, the 1.5 × spike test, the ½ of the tune mean) are ours.
4. **The clean count** (§ 3): strict 276 days / 8 months vs loose 0; whether passes 4 / 5 spent the months for a check of THIS cell; whether Dec / Jan stay in the reserve for thin windows.
5. **Two centres (K2) and the arming axes** change the window set's use, not the windows; K2 doubles the filter work only in the cells that use it.
6. **A null for best-of-N** over 66 875 cells (the pipeline on a time-shifted tape) — not built; its cost is a second stage 1 on shifted tapes (≈ 12 – 19 min per null draw at 8 threads, модель).
7. **49 – 80 tune days for 19 axes**: stage 1 is a screen; the plateau rule and the check carry the claim, not the tune score.
8. **The X3 / X4 stop host and S3 size levers** are out of this round because `onepos` takes the zero row only; if the owner wants stops in the grid, `position.rs` gets the stop first.

## 9. Not done in this task

No run, no Rust written, no number of Nov / Dec read, no registration, no srv access. Windows per calendar month, the pilot wall / RSS, the memory of 20 000 cells and the count of distinct fill sets are **не посчитано**. The 37 rows + 10 window numbers were read from `src/wickentry`, `src/wickwalk`, `src/wickfit` and the card on 20.12.2026; the card sections of the later tasks (trend filter, flat spikes, per-coin, depth stop) were read as summarised in `TK-1125.md`, not row by row.
