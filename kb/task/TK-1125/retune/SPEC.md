# TK-1125 retune: the joint grid for the wick base cell `ctrl-live-onepos` — spec v2 (executor, 20.12.2026, В-347 / В-348 / В-349)

Status: **spec v2 (the critic's FIX items F1 – F12 applied) + the F1 equality gate run on months A and B (§ 4.5).** Nothing of the retune itself is run, nothing registered, no number of the new months read. v1 = commit 794d4a261; the critic record = `docs/research/reviews/tk1125-critic-2026-12-20-retune-spec.md`. The critic reads v2 (or the coordinator checks the items against the text); the registration (`chron.py psec add --prereg`) comes after that and before the first number. Labels: **измерено** = counted on stored files / logs of the card or measured in this task, **модель** = my arithmetic on a measured base, **догадка** = a choice of mine; **ours** = a reading or a threshold of ours, not the owner's. Unscored → «не посчитано».

Owner words (verbatim): «перетитровывай, добавляй шагов, обязательно прогоняй не по одному гиперпараметру а по много сразу тоже» · «делай, прогоняй на скорость надо быстро чтобы» · «оптимизируй будущее смотри прошлое» · «ну и несколько месяцев точно нужно. декабрь по вчера» · «бля какой смысл не трогать будущее?» · «и то и это unseen» · «МЕСЯЦ а не рандомный набор дат или не 30 ДНЕЙ». Decisions: В-347 (calendar months), В-348 (tune on the newest days, check on past months no tuning has read), В-349 (this task).

## v2: what changed, item by item (the critic's F1 – F12)

| item | status | where |
|---|---|---|
| F1 equality gate before stage 1 (blocker) | **partly**: the fast path is parametrised in the engine AND the walker and the 40 cells that stretch every axis are written (code compiled, 52 `wickentry` tests pass); **the run on months A and B is NOT done** (the executor hit the 265k context limit; the resume steps are in the card): no equality number yet (see § 4.5) | § 4.5, `kb/task/TK-1125/retune/f1-cells.tsv`, `tools/p42/tk1125/retune/f1_gate.sh` |
| F2 one deposit D0 for every cell | **done in text**; the value of D0 is **not set**: it is the peak open notional of the live control, which needs the account book (§ 4.4 item 4); the pilot measures it and the registration freezes it before stage 1 | § 5, § 6.1 (e) |
| F3 plateau over 19 axes | **done**: region score = median S of the 25 nearest stage-1 points (Chebyshev on level indices), at most 3 centres at L1 ≥ 3 half-steps, a ring of ±1 on the 13 fixed axes, all levels of an axis with ≤ 5 levels | § 2, § 6.3 |
| F4 leave-one-month-out | **done in text** (needs T3, which stays the recommendation) | § 6.4 |
| F5 wall model | **done**: pilot = 300 cells of the stage-1 design with the distinct fill-set share; ≤ 2 filter axes among the six in stage 2; cell cost band ×26; RSS model in GB per 1 000 cells | § 2, § 4.2, § 4.3 |
| F6 check months clean for the 19 axes only | **partly**: text, labels and the loose count are in; **not done**: the pass-5 value per check month (a reducer over stored files, run-order step 0), the exact K1 paper-trade days (I did not find dates in the card; step 0), coins with tape vs coins listed on Binance futures per month (a data pull, step 0) | § 3 |
| F7 one-at-a-time profiles | **done**: 6 centres × 81 cells = 486 cells, part of the trial count | § 2 stage 1b |
| F8 «потенциал» bar before the check | **done in text** (a label, not a closure); **not done**: the list of `chron.py hyp` ids with their check-month numbers (made at the registration: the Chronicle DB is on srv and the list is the coordinator's) | § 6.5 |
| F9 three edges | **done** | § 3 |
| F10 end-of-tape exits | **done**: `how` = 3 net $ share per cell, admission ≤ 10 % of \|net\| | § 5, § 6.1 (d) |
| F11 windows of one coin do not join | **done**: the share per cell, > 2 % marks the cell | § 5, § 6.1 (f) |
| F12 text fixes (a) – (f) | **done**: (a) 512 × 32 = 16 384; (b) ≥ 100 per 30 days (Dec 1 – 19: 64); (c) S in % per 30 days; (d) one-hot / tree importance primary; (e) share ∧ depth mechanism stated; (f) stage 3 spends the 6 months, in the registration | § 2, § 6 |

Also changed: the filter-combination count 1 440 of v1 was wrong, **6·3·5·4·3 = 1 080** (K1 6, K2 3, K3 5, K4 4, K5 3); E4 has the 3 pairs that exist, not 5 (the two new pairs were not written); K2 is `centre_tau` on the base's own y and σ with the live clip, **not a second filter run**, so it costs no filter work; the walker's `onepos` accepts `tau` (K2) since this round.

## 0. What the base cell is, and where its numbers live

`ctrl-live-onepos` is not one engine: it is **two live entry bases + one exit row + one book unit** (measured, card «One position per coin», `one-position/README.md`):

1. **Entry**: `alpha-wickentry` bases `r3:0.33:0:1:0` (gate refuses at the fill) and `r2:10:p15:a0.33@1` (the same gate as a mask on the armed seconds), 4 grid phases (+0 / 250 / 500 / 750 ms) = 8 parts per month (`src/wickentry/run.rs:53-62`, `kb/task/TK-1125/size-levers-prereg.md` § 5). Windows = every armed window of the month, all coins the selector arms (A: 1 835 windows on 71 coins; B: 1 291 on 86 coins, `r7-inputs.md`).
2. **Exit**: one maker limit at the live Kalman centre, re-pegged every grid second, no stop, no take, no time-out; `src/wickentry/walk.rs`, the walker row `ctrl-live` (every one of the 26 `P_*` slots is 0, `src/wickwalk/kernel.rs:42-67`). Fees maker 1.4 / taker 3.5 bps.
3. **Book unit**: `onepos` = the fills of one window on one side are the adds of one position, ONE exit order at the live centre. Money equals `ctrl-live` to the cent (21 711 of 21 711 rows bit-equal, 16 parts), exit messages −52.3 %. `onepos` accepts only the zero row of the parameters (`src/wickwalk/position.rs:150`, `src/wickwalk/io.rs:227-229`; since v2 the cell may carry `tau` = the K2 exit-centre memory): **no stop, take, size lever or coin pause can sit on this cell without code**.

Consequence for the design (модель, § 4): money, drawdown and positions of every entry / centre cell can be read from the entry engine itself (its built-in exit `walk_centre` = `ctrl-live`, equality with the stored runs 0 mismatches in 8 of 8, `data/wick-only/g128-r2-w120-rust/README.md`) plus a position reducer that is checked against `onepos` on the 16 stored parts. The walker with its tape cache is used only for the last gate.

## 1. Parameter inventory

Columns: where (code / data) · live value · what the old grids tried (card, `spec-v3.md` § 2.2, `size-levers/`, `coin-levers/`, `trend-filter/`, `exit-depth-stop/`) · proposed levels (the step is the finer one; «code» = needs a code change before the run, § 4.4). **Role**: AXIS = in the joint grid; FIX = fixed with the reason; REF = a reference cell only; LATER = needs code or data, not in this round.

### 1.1 Entry ladder, gate, arming (E) — runtime in `Cell` / `Params` unless «code»

| id | parameter | where | live | old grids | proposed levels | role |
|---|---|---|---|---|---|---|
| E1 | rung burst window W, s | `cell.rs:33`, `run.rs:40` | 10 | R2 {10, 20, 30, 60}; P8 / G128 {120}; the R2 best W60 | 5, 10, 15, 20, 30, 45, 60, 90, 120 (9) | AXIS |
| E2 | floor under the rungs | `cell.rs:11` | the coin's own p15 floor (σ) | R2 {none, 1, 2, 3 %}; «the floor decides whether a cell keeps the money, not the tail» | none, 0.5, 1, 1.5, 2, 2.5, 3, 4, 5 % of the price (9); p15 stays a reference cell | AXIS |
| E3 | approach-share threshold `th` (R_short / R_long) | `cell.rs:25` | 0.33 | R2 {none, 0.2, 0.33}; R3 0.33 | 0 (off), 0.15, 0.2, 0.25, 0.3, 0.33, 0.4, 0.5, 0.6 (9) | AXIS |
| E4 | share window pair (short, long), s | `cell.rs:8` `SHP` (3 pairs, `q < 3`) | (10, 60) | R2 {(5, 30), (10, 60), (20, 120)} | the 3 pairs that exist (q = 0, 1, 2); the two new pairs (3, 20), (30, 180) need `SHP` and the burst-feature windows and were not written in this round | AXIS (3 levels) |
| E5 | depth gate `d` (rung ≤ d units from the centre) | `cell.rs:23`; the entry scan `scan.rs:163`, `:359` (`dmaxv`) | none | R2 d10, d15 as THE ONE gate | off, 6, 10, 15, 20, 30 (6) as `dmax=` on an R2 or R3 base: the share gate AND the depth gate. R3 refuses the fill at the gate, R2 masks the armed seconds; the depth gate is applied by the entry scan to both (`dmaxv`, the R2 grid's own mechanism) | AXIS, code DONE (`Extras.dmax`; F1 cells c13, c14, c39, c40) |
| E6 | ladder scale s (all multiples × s) | `engine.rs:75` `Params.lad`, `run.rs:41` | 1 (multiples 0.5 1 1.5 2 3 4 6 8 12 16 × the burst unit) | never (D1 «NEVER»; R0b counts per rung only) | 0.5, 0.75, 1, 1.25, 1.5, 2 (6): `ls=` multiplies every multiple | AXIS, code DONE (`Extras.ls`; F1 cells c15, c16) |
| E7 | outer rung (how many of the list are placed) | `run.rs:41` | 10 rungs, last 16 | never; rung 9 has 10 fills on 5 coins (spec v3 D1) | the first `ln` of `LAD_WIDE` = 0.5 … 16, 24, 32: `ln=` 6, 8, 10, 12 (4); n = 12 reaches the outer rung 32 | AXIS, code DONE (`Extras.ln`; F1 cells c18, c19) |
| E8 | inner rungs dropped | `run.rs:41` | 0 | never; overlaps E2 on purpose (the floor already removes inner rungs on quiet coins) | `lk=` 0, 1, 2, 3 (4): the rungs are `LAD_WIDE[lk .. lk + ln]`; a pair with lk + ln > 12 is clipped to 12 − lk | AXIS, code DONE (`Extras.lk`; F1 cell c17) |
| E9 | selector top-N by the hour rank | `grid.rs:337` `MAIN_SELECTOR.n` | 20 | R6 {10, 20, 40} on the E1 ungated base: top 10 «better» at exactly 3, others not different | 8, 12, 16, 20, 30, 40, 60 (7): `topn=` | AXIS, code DONE (`Extras.topn`; F1 cells c09, c10) |
| E10 | the rank's NATR window H | `alpha-wickfit watch` (rebuilds `watch.npz`) | 3 h | R6 {1, 3, 6 h}: not different | — | LATER (one rebuild per H; added only if E9 ranks high) |
| E11 | known wicks needed to arm k | `run.rs:48` `ARM0` | 1 | A3 alone never run as a RUN; R6 removed A3 + A5 together | 1, 2, 3 (3) | AXIS |
| E12 | arming window w, min | `run.rs:48` | 1 440 | G128: 12 h arm holds 4 of 4 phases on the R2 base, 24 h with cap 3 too | 360, 720, 1 440, 2 880 (4) | AXIS |
| E13 | 1-s range gate, in σ | `run.rs:44` `GATE_SIGMA` (const) | 1.5 | never (spec v3 C1 «NEVER») | 1.0, 1.25, 1.5, 2.0, 2.5, 3.0 (6): `rg=` | AXIS, code DONE (`Extras.rg`; F1 cells c11, c12) |
| E14 | cap on same-side positions (the pyramid depth cap) | `engine.rs:75` `Params.cap_n` | none | R3 {none, 6, 4, 2}; G128 {2, 3, 5} | none, 2, 3, 4, 6, 10 (6) | AXIS |
| E15 | cap mode (0 dropped / 1 re-armed) | `run.rs:435` | 1 | R3 both; no per-mode result in the card | — | FIX at 1 (the live string); an axis only if the sensitivity asks |
| E16 | re-entry (a): re-arm the rung after a centre exit | `engine.rs:75` `Params.reentry` | off | R3 +41 pp money ungated / +35 pp gated, tail unchanged; G128: on never holds more phases than off | off, on (2) | AXIS |
| E17 | latency, ms | `run.rs:33` `LAT` | 4 | latency 6 / 4 / 3 / 2 ms (L-1022): 2 ms +43.66 $ (A), +16.87 $ (B), 95 – 96 % of it exit-only | 2, 4, 6 on the finalists (sensitivity, not tuned): the owner's «задержка 4 мс но можно покрутить до 2 мс как базовую» | FIX 4, sensitivity at the end |
| E18 | one order per price; target guard | `engine.rs` | rules | F1 refused 0 fills in all R3 / R5 cells; F3 fired 0 times | — | FIX (rules, never bound) |

### 1.2 The centre (K) — the Kalman-like filter of the base; ONE array serves the rung levels AND the exit target

| id | parameter | where | live | old grids | proposed levels | role |
|---|---|---|---|---|---|---|
| K1 | gain KG per 1-s step (memory ≈ 1 / KG s) | `filter.rs` (`FilterParams.kg`; the walker's own copy `wickwalk/kernel.rs` takes the same `FilterParams`) | 0.05 (≈ 20 s) | R1 τ 2.5 … 40 s × hold (22 cells, E1 windows, event clock): only τ ≤ 5 s lowered the tail, 20 of 22 «worse»; R5 exit memory {5, 20, 80 s}: 5 s «worse» | 0.025, 0.035, 0.05, 0.07, 0.10, 0.14 (6): `kg=` | AXIS, code DONE (F1 cells c20, c21) |
| K2 | gain of the EXIT target only: `centre_tau(y, σ, kg2)` on the base's OWN y and σ with the live clip (CL 4) and warm-up (`filter::centre_tau`, bit-equal to the walker's); not a second filter run, no filter cost | `filter.rs` `centre_tau`; walker cell `tau` | = K1 | «two centres (5 s for the exit, 20 – 40 s for the depth)» is in spec v3 § 5 «never titrated» | factor f on the gain: 1 (= the base's own centre), 0.5, 2 (3); the driver passes `taux = 1 / (f · KG)` seconds, `taux=0` is the base centre. The first exit order also sits at the K2 centre of the decision second, as the walker's `own_gc` false path rounds it | AXIS, code DONE (`Extras.taux`; F1 cells c28 – c30, c39, c40) |
| K3 | innovation clip CL, in σ | `filter.rs:6` | 4 | never (B4 «NEVER») | 2.5, 3, 4, 5, 6 (5): `cl=`; the K2 centre keeps the live clip 4 by definition | AXIS, code DONE (F1 cells c22, c23) |
| K4 | σ window NW, s | `filter.rs:7` | 1 800 | never | 600, 1 200, 1 800, 3 600 (4): `nw=` | AXIS, code DONE (F1 cells c24, c25) |
| K5 | σ floor, share of the price | `filter.rs` `SFLOOR` (`FilterParams.sfloor`) | 0.02 % | never | 0.01, 0.02, 0.04 % (3): `sf=` 1e-4, 2e-4, 4e-4 | AXIS, code DONE (F1 cells c26, c27) |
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

**Counts (измерено by this table):** **37 table rows** (E 18, K 6, X 5, S 3, C 5; a row can stand for a group: K6 four constants, X5 twenty walker slots, S3 three levers, E18 two rules, C3 three pauses) **+ 10 window-builder numbers** (§ 1.6). Roles of the 37: **19 AXIS** (+ S2, the same axes seen as the pyramid), **12 FIX**, 1 sensitivity-only (X2; E17 is FIX plus a sensitivity line), **4 LATER** (E10, X3 / X4, S3, C3). The grid uses **19 axes: 14 entry (E1 – E9, E11 – E14, E16) and 5 filter (K1 – K5)**. The «code» items of v1 (E5, E6 – E9, E13, K1 – K5) are **written and gated in this round** (§ 4.4, § 4.5); E4's two new pairs are not.

## 2. Joint design

**Why not a full factorial (измерено by arithmetic):** the 14 entry axes alone have 9·9·9·3·6·6·4·4·7·3·4·6·6·2 = 7 618 738 176 level combinations, × 1 080 filter combinations (6·3·5·4·3) = 8.2·10¹². At 0.25 thread-s per cell-month (§ 4.1) that is about 3·10⁶ days of an 8-thread host (the entry side alone about 2 800 days). A full factorial is affordable only on a block of about five or six axes (the five gate axes E1 – E5: 9·9·9·3·6 = 13 122 cells ≈ 3 300 thread-s per month, модель).

**Four steps, all cells are RUN cells (gate and caps inside the engine; the R2 «flag» cells differ from their runs by up to 20 pp of drawdown, spec v3 § 2.3, so no flag shortcut):**

1. **Stage 1 — screening, crossed Sobol.** **512** entry points (scrambled Sobol over the 14 entry axes, level = ⌊u · n⌋, fixed seed written in the registration) × **32** filter points (Sobol over the 5 filter axes) = **16 384 cells**, 2 phases (+0 / +500 ms), on the tune months. Powers of 2 keep the Sobol balance (F12a). The crossing keeps the filter effect and the entry effect separable. The **pilot is 300 cells of this design itself** (not neighbours of one point), run before the rest, and prints the distinct fill-set share (F5a). Output: the objective S (§ 6.2) per cell, then the sensitivity of S to each axis (**primary: the level one-hot / tree importance**, which does not assume a monotone effect; second view: main effects and the 20 largest two-way interactions from a regression on the level indices, F12d) → the **six most important axes** for stage 2.
2. **Stage 1b — one-at-a-time profiles (the owner's «тоже»).** For each of the 3 controls and each carried centre (≤ 3), every one of the 19 axes over its full level list with the other 18 fixed: 99 levels − 19 own = **80 cells + the centre = 81 per centre**, **6 × 81 = 486 cells**, 4 phases, tune months (модель: ≈ 4 % of the run). The controls' profiles run before stage 2 (the readable «what each parameter does» curves); the carried centres' after stage 2. They are part of the trial count, and the ±1-level cells of the 13 axes that stage 2 holds fixed are the **ring** of § 6.3.
3. **Stage 2 — local full grid.** The top **≤ 3 regions** of stage 1 (§ 6.3: the region score, not one point). Per region the six axes get **5 finer levels** (centre ±1 and ±2 half-steps of stage 1; an axis with ≤ 5 levels enters with ALL its levels, its neighbours taken from the list; the other 13 axes fixed at the region's values) = 5⁶ = **15 625 cells**, ≤ 3 regions = **46 875 cells**, 4 phases. **Rule (F5b): at most 2 of the six are filter axes (K1, K3, K4, K5; K2 costs no filter run)**; the other filter axes stay at the region's values. Otherwise the wall is recomputed and stated before stage 2 (5 filter axes: 3 125 filter settings per region ≈ 7.8 h at 8 threads per region, модель).
4. **Stage 3 — one look at the check months** (§ 6.5): the ≤ 3 carried centres and the 3 controls, the 3⁶ = 729-cell neighbourhood of each centre (2 187 cells), and a **calibration sample** of 2 000 stage-1 cells stratified by tune score (10 deciles × 200) on 10 of the 32 filter points — reported as the tune → check rank correlation, **never a selection input**. After it the 6 check months are spent for any later selection (F12f; the registration says so).

**Controls in every stage and every month (REF):** the two live bases `r3:0.33:0:1:0`, `r2:10:p15:a0.33@1` (current KG 0.05, CL 4, NW 1 800, floor 2·10⁻⁴), and the R2 best `r2:60:2:a0.33@0` (= W60 / 2 % / 5·30 s).

**Trial count (written before the run):** stage 1 16 384 + stage 1b 486 + stage 2 46 875 = **63 745 cells on the tune months**; stage 3 adds 2 187 + 2 000 + 3 = **4 190 cells on the check months** (no selection from them). Report **the distinct fill sets** next to the cell count (a cell whose fills are the same set as another is one trial; the walk memo found 3.8 % distinct fills per window and phase in the R2 grid, измерено, `data/wick-only/g7-r2-phase-rank-rust/walk-memo.md`; Sobol cells over 14 axes will share far less, § 4.1). The 4 phases are the noise band of one cell, not trials.

## 3. Data and hold-out (В-347, В-348)

**Months are calendar months, UTC** (В-347); a partial month is named with its days. The tick store starts 12.12.2025 (our reading, В-348); data through 19.12.2026 is being built by other tasks (ticks and bars, events + bursts, armed windows).

**Tune set** (В-348: the newest days, no longer kept untouched; В-349: «декабрь по вчера»): **T2 = November (1–30) + December 1–19** = 49 days = the minimum; **T3 = T2 + October (1–31)** = 80 days. **Recommendation (ours): T3**, because the owner wants «несколько месяцев точно», T2 is 1.6 months, and the leave-one-month-out of § 6.4 needs at least 3 tune blocks (Oct, Nov, Dec 1 – 19); October's second half and November 1–13 are the month the live values were fitted on, so the live control is *favoured* on them and a gain of the new cell over it is conservative. The critic decides. Costs of both in § 4.2.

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

**What «clean» means here (F6).** The check months are clean **for the 19 retuned parameters**: no pass produced a number of this base cell's money on them. They are **not unseen for the family**: passes 4 / 5 read every in-state coin-day of 12.12.2025 – 13.11.2026 and came out positive (pass 5 +0.87 % on 12.2025 – 05.2026, +1.36 % on 06 – 11.2026, the card), and the family and the E2 floor range (the «≥ 4 % from the centre» direction) were adopted after those numbers. So Feb – Jul is already known to be a favourable stretch for wick-buying: a HOLDS there is partly expected and **cannot by itself be the unseen evidence that the strategy has potential**; only the days after 19.12 are unseen for the family. «и то и это unseen» is true for the parameters, not for the idea. Every check number is therefore labelled «clean for the retuned parameters; the family read these months in passes 4 / 5», and next to every check month the stored pass-5 sign and value of that month is printed (a reducer over stored files, no run, run-order step 0). **Not done, step 0:** the exact days of the K1 paper trade (the card says «the seen days»; if they include any day of Feb – Jul, that month leaves the check); the coin universe of the check months (which date and rule fixed the tick-store / m42 symbol list; coins delisted before that date are missing, and for a buy-under-falls strategy those are the worst coin-days — a survivor bias that favours the check): count per check month the coins with tape vs the coins listed on Binance futures that month.

**Three edges of the data (F9, no look-ahead found in the code read):** (a) NW 3 600 with SMIN 300 and WARM 2 h: the σ window is short during the first hour of a slice, so the NW axis is partly the warm-up (causal, a boundary effect); (b) arming w = 2 880 min at the start of a month needs the previous month's known wicks: cut every context with at least 2 days of the prior month, or the first days lose windows (an artefact, not a leak); (c) a position entered on the last day of a check month exits in the next: book by entry month as § 5 says, and keep January / August (reserve) out of the check months' money.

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

**The cell cost can be far above this (F5a, модель):** 0.127 is taken from the R2 grid AFTER the walk memo, where only **3.8 %** of the fill sets were distinct. Sobol cells over 14 axes share far fewer, so the exit-walk part of a cell can cost up to ≈ 1 / 0.038 ≈ **26 ×** more and the × 2 safety does not cover it. The pilot (§ 4.3) measures the distinct share; the table below uses × 2, and § 4.3 says what is cut if the pilot disagrees.

**Why the walker is not in the grid loop (измерено + модель):** the 16 onepos walks of A + B took **99.3 s** at 8 threads = 3.1 s per cell-walk of one part (24.8 thread-s), and every new fill set needs its own tape cache (683 s for A + B, ≈ 340 s a month). Stage 1 through the walker would be 16 384 cells × 24 parts (3 tune months × 8) × 3.1 s = **at least 14 days** (the tape caches not counted); through the entry engine it is § 4.2. The walker runs once at the end, on the winners, for the reconciliation — and for the F1 gate (§ 4.5), which is what proves that the fast path may stand in for it.

### 4.2 Wall (модель; the base above is measured, the rest is my arithmetic; ±2 × is the honest band until the pilot, and up to ×26 on the exit-walk share if the fill sets are not shared)

One «month unit» = a month the size of A (1 835 windows, **не посчитано** for the new months — the pilot counts it). T2 = 1.63 units, T3 = 2.63 units. 8 threads = the 16 onepos walks' setting; 3 threads = what the stage-2 measurement ran on with a neighbour busy. Per unit (thread-s) = 26 + filter settings · 44.1 · phases / 4 + cells · 0.254 · phases / 4.

| stage | cells | filter settings | thread-s per unit | thread-s T2 | wall 8 thr T2 | thread-s T3 | wall 8 thr T3 |
|---|---|---|---|---|---|---|---|
| pilot (300 stage-1 cells, 1 filter point, Nov, 4 phases) | 300 | 1 | 146 (1 unit) | 146 | 18 s | 146 | 18 s |
| 1 screening (2 phases) | 16 384 | 32 | 2 812 | 4 584 | 9.6 min | 7 397 | 15.4 min |
| 1b profiles (4 phases) | 486 | 90 | 4 118 | 6 713 | 14.0 min | 10 832 | 22.6 min |
| 2 local grids (4 phases, ≤ 2 filter axes: 25 settings × 3 regions) | 46 875 | 75 | 15 240 | 24 841 | 51.8 min | 40 081 | 83.5 min |
| 3 check (6 months; 3 × 9 + 10 + 3 = 40 filter settings) | 4 190 | 40 | 2 855 per month | 17 130 | 35.7 min | 17 130 | 35.7 min |
| **total** | **67 935** | | | **53 268** | **111 min** | **75 439** | **157 min** |

3 threads: T2 4.9 h, T3 7.0 h. Plus: context cuts 6 × 35 s, the build (7 min 20 s measured for `alpha`), the walker gate on the winners (§ 7). **The stated bound: whole run ≤ 2.7 h on srv at 8 threads with October, ≤ 1.9 h without (модель; ×2 if the pilot says so).** The v1 bound (2 h / 1.4 h) rose because stage 2 now carries 75 filter settings and the profiles 90 (the F5b rule keeps it from 3 125 per region). Levers used: rayon over windows × coins (the grid's existing unit), one decode per window for every filter point and cell, the walk memo across cells, 2 phases in stage 1, filter points as the outer loop (a filter point costs 44 thread-s, a cell 0.25), K2 as an array (no filter run).

### 4.3 Pilot and stop rules (the speed convention В-324: v/s, wall, cores, load)

Before stage 1: the pilot of § 4.2 on November (300 cells **of the stage-1 design**), printing cells·months/s, wall, cores, the load line, RSS and **the distinct fill-set share**. **Stop and re-plan if** wall or RSS is more than 2 × the model, or if the per-window decode is not shared across the filter points. **If the distinct share is above 3.8 % × 5 (≈ 19 %) the exit-walk part is re-priced and one of these is cut before stage 1, in this order: stage 2 to 2 regions → the profiles' phases to 2 → stage 1 to 256 × 32 points.**

**RSS model (F5c).** The engine as it stands keeps every fill of every configuration until the end: ≈ 200 B per fill and ≈ 1 400 fills per cell-phase of a month the size of A (21 711 fills in 16 parts, измерено) = **≈ 0.28 GB per 1 000 cell-phases**, which would be ≈ 9 GB for stage 1 (32 768 cell-phases) per tune month and is why the driver (§ 4.4 item 3) reduces in streaming instead: rows per (cell, phase, **day**) and a per-(cell, coin) streaming state, **≈ 0.1 GB per 1 000 cells (догадка)**. The unit gets `MemoryMax 40G`; the pilot's RSS divided by its 300 cells replaces this number, and «RSS > 2 × the model» means 2 × that.

### 4.4 Code before the run (Rust; Python is context glue only, В-339)

**Done in this round (the F1 code, uncommitted before this commit, now in `src/`):** (1) `wickentry::filter::FilterParams` (KG, CL, NW, σ floor) as an argument of `grid_filter_fp` / `filter_from_y_fp`, defaults bit-equal to the constants; `filter::centre_tau` (the K2 exit centre); `Scan.gx` = the exit-centre array the engine's `walk_centre` reads; the first exit order rounded from it. (2) `run::Extras` / `Base::Ex` — the axes `kg cl nw sf taux topn rg dmax ls lk ln` as a `;key=value` tail of a base string, grouped so that configurations that share a filter, top-N and range gate share one filter run; the ladder per configuration in `Params.lad` and the fills file's `#meta lad=`. (3) The walker: `wickwalk::kernel::grid_filter_fp` (its own copy of the recursion, so the gate compares two implementations), `alpha-wick cache --kg --cl --nw --sf`, `onepos` cells with `tau`, the position walk's first target from the K2 centre. (4) `alpha-wick fastcmp` (`wickwalk/fastcmp.rs`): the engine's built-in exit against the `onepos` rows, per fill, per coin, per position. Tests: `wickentry/extras_tests.rs` (live parameters bit-equal to the constants, the engine's filter and `centre_tau` equal to the walker's copies at 7 other settings, the grammar) and a position-walk test for the K2 target.

**Still to write (after the critic and the gate):**
1. `GATE_SIGMA`-style constants that remain (the burst windows W of the arrays, the rung window `RUNG_W`) stay fixed; `SHP` pairs (E4) not added.
2. A driver `alpha-wickentry retune`: axes file (levels, seed) → Sobol cells, decode once per window, filter-point loop, cell loop, phases, writes per (cell, phase, **day**) rows so any calendar month is a reducer cut; no fills kept (§ 4.3).
3. The account book per cell inside the driver: realised $ by exit day, open notional by instant (peak and p99), positions (same-side fills of a window = one position, as `onepos`; the F1 gate already compares the engine-side position reducer of `fastcmp.rs` with the walker's positions), largest open lots per coin, the loss streak by position, end-of-tape exits (`how` = 3) and their net $, the share of fills in a coin's overlapping windows (F11). **Gate: it equals `onepos` on the 16 stored parts — 11 906 positions from 21 711 fills, the largest size 10 lots, money 0.00 $.**
4. A reducer `alpha-wick retune-report`: Sobol sensitivity (one-hot / tree importance first), the region score, the plateau and the ring (§ 6), leave-one-month-out, the monthly tables of § 5.
5. Tests, `clippy -D warnings`, fmt and the lint budget 8 of 8 on the touched modules; a verifier LAND before the run; one engine at a time under `/data/p42-engine.lock`.

### 4.5 The F1 equality gate (the fast path against the one-position walker)

**Status: the gate is built, NOT yet run — there is no equality number in this spec.** What exists:

- **Fast path** = the entry engine `alpha-wickentry` with its built-in exit (`walk_centre`, the `kx0 .. mae0` columns of its fills file). **Reference** = the one-position walker `alpha-wick walk` with the cell `ctrl-live-onepos` (+ its `tau` = K2), over the SAME fills.
- **Cells:** `kb/task/TK-1125/retune/f1-cells.tsv` — 40 cells (c01 – c40), each a base string with the `;key=value` tail of `Extras`; together they put every axis at its two extreme levels at least once (re-entry on, cap 2 hold and drop, share 0.20 / 0.50, three arming windows, top-N 10 / 30, range gate 1 / 2.5 σ, depth gate 3 / 6, ladder scale 0.5 / 2, inner rung dropped, 12 rungs to 32, 5 rungs, KG 0.025 / 0.14, CL 2.5 / 6, NW 600 / 3 600, σ floor 0.01 / 0.04 %, K2 memory 10 / 40 s on both bases, W 5 / 30, floor 0.01 / 0.04 % of the price, share threshold 0.5, share windows 5/30 and 10/120, cap 2 + re-entry on R2) plus two cells that move every group at once (c39 on R2, c40 on R3) — the owner's «по много сразу».
- **Driver:** `tools/p42/tk1125/retune/f1_gate.sh` (`entriesA|entriesB`, `walk`, `cmp`): one engine pass per month with all 40 bases at phases +0 and +500 ms; per filter group one union fills file → one tape cache built with that group's filter (`alpha-wick cache --kg --cl --nw --sf`) → the `onepos` walk of every cell of the group; the filter-axis groups at 2 parts (A +0, B +500), the others at 4 (A / B × +0 / +500). **Comparator:** `alpha-wick fastcmp` (`src/wickwalk/fastcmp.rs`): per fill the exit time, price, `how`, net bps, mfe, mae bit by bit (then 1e-9); per coin the money of the engine's fills against the walker's rows and its position book, to the cent; per position (engine same-side episodes of a window against `pos.f64`) the fills, the last exit and the money. A cell is **equal** only when every part has all rows bit-equal, no coin off by 0.005 $, and the positions equal.
- **Found while building the gate (an engine bug, fixed before any run was read):** the first version of the driver read the exit memory, the depth gate and the ladder of the FIRST configuration of a filter group for all of them; the fill counts of c13 / c14 (depth gate) equalled the ungated base, which is how it showed. They are now read per configuration. Lesson kept for the registration: **a group-level default can silently overwrite a per-cell axis; the gate must include cells that differ only in one non-filter axis from their group-mates** — c13 / c14 / c28 / c29 / c30 do.
- **Equal at the live values (unit tests, measured):** `FilterParams::LIVE` gives the constants' numbers bit for bit; the engine's filter and `centre_tau` equal the walker's own copies at 7 non-live filter settings and 4 memories; the position walk with an own exit centre equals the stack walk fill by fill (`own_gc` false, a wrong stored target).

**Not done (resume, § 7 / the card):** the engine pass on A and B with the fixed binary, the walks, `fastcmp`, the per-cell table, the wall against the 99 s base. If any cell is not equal the rule of the critic holds: **a mismatch stops the run; the cause is our code until shown otherwise; fix the fast path or narrow it to the axes where it is exact, and say which**.

## 5. Reporting (RULEBOOK § 5; per calendar month, В-347)

**Line 1 of a result:** the best cell's verdict in trading words + the number, then the table. **Per calendar month, one row** (tune months and check months in separate blocks, the controls beside every candidate):

| column | definition |
|---|---|
| перехай, days | the longest stretch without a new account high, **day axis = exit day** (the open card A-C10 is named, not settled); in a tune block the high runs across the consecutive months, in a check block it restarts at each month's start |
| month % of the whole deposit | net $ of the fills **entered** in the month (as the stored tables) ÷ **D0**, no leverage; **% per 30 days** where months differ in length (F12c); D0 and the $ beside it |
| DD % of D0 | realised by exit order (all cells); the marked (MTM) account drawdown from the walker's equity for the finalists only |
| WR | positions (the `onepos` unit), win rate with n; avg win and avg loss each with their counts |
| Sharpe | daily P&L by exit day inside the month, √365, n days printed (n = 19 – 31: small) |
| losses in a row | the longest run of losing **positions** by exit time |
| n | positions and fills; end-of-tape exits (`how` = 3) as a share of fills AND their net $ as a share of the cell's \|net\| (F10) |
| pyramid depth per coin | the largest same-side lots open at one instant on one coin (× the 500 $ lot = the coin's leverage on its base lot, e.g. 4 ×) with the coin; the coin's depth as % of D |
| account leverage | the cell's own peak and p99 open notional of the month ÷ D0 (a cell above 1 fails admission (e) in the tune months; in a check month a value above 1 is printed as the leverage D0 would have needed) |
| windows not joined | the share of fills that lie in a coin's overlapping windows (`onepos` does not join windows of one coin, `position.rs:14`); above 2 % (ours) the cell's depth / D0 numbers are marked «windows not joined» (F11) |

**Deposit D0 (F2; ours, the card names none for the wick strategy):** **ONE deposit for every cell**, written in the registration before stage 1: the **peak simultaneous open notional (lots × 500 $, all coins) of the live control `r3:0.33:0:1:0` over the tune months**, measured by the pilot's account book and rounded up to a round number — or a number the coordinator names. A per-cell peak as the denominator is an extreme of the same path: it rewards a cell whose one-instant peak is accidentally low and mixes P&L noise with steps of D (the 18.12 record, § 1.1). With D0 fixed, «more add-on depth» shows up as a cell that **fails admission (e)** (peak open notional ≤ D0, no leverage, RULEBOOK § 5) or needs leverage; the cell's own peak and p99 are printed as its leverage on D0. Beside it: Σ over coins of the per-coin capital of `r7-capitals.csv` (the older denominator, so the new tables connect to the old ones). The per-coin tables of the card stay in % of the coin's capital (R7 rule). The value of D0 is **не посчитано** until the pilot.

**Robustness block** (RULEBOOK § 5 «monthly table + a robustness block»): months ≥ 0 and months ≥ 3 %; the worst month and the worst 3-month stretch; the sum without the best coin, the best 3 coins and the best day; by phase (the band); the parameter neighbourhood and the ring (§ 6.3); the leave-one-month-out drop (§ 6.4); by quarter only where the months allow it. Every number with its trial count (§ 2); drawdown is «one realization».

## 6. Selection rule — written before the run, **plateau not peak** (ours; the critic may amend before the registration)

1. **Admission (per cell, all phases of the stage; tune months only).** (a) net ≥ 0 in every tune month («not minus» in each month, RULEBOOK § 4, owner 28.09); (b) **≥ 100 positions per 30 days** of each tune block (Dec 1 – 19: ≥ 64; the old parts held 633 – 842 per part) (F12b); (c) net without the best 3 coins ≥ 0; (d) end-of-tape exits (`how` = 3) ≤ 5 % of fills **and their net $ ≤ 10 % of the cell's \|net\|** (ours; F10); (e) **peak open notional ≤ D0** (§ 5, F2); (f) a cell with more than 2 % of its fills in a coin's overlapping windows stays admitted but its depth / D0 numbers are marked «windows not joined» (F11).
2. **Score.** S = median over phases of (mean over the tune months of **month % per 30 days of D0**) − ½ · (the largest − the smallest of that mean over phases). A cell fragile to the clock pays for it.
3. **Region, neighbourhood, plateau and ring (F3).**
   - **Region score** = the **median S of the 25 nearest stage-1 points** in normalised level-index space (Chebyshev distance), not one point's S; a region is a candidate centre only if at least 25 admitted points lie within it. The stage-2 centres are the **top ≤ 3 region centres at L1 distance ≥ 3 half-steps** on the six axes (with a per-axis metric no more than 3 exist inside the six-axis block).
   - An axis with ≤ 5 levels enters stage 2 with all its levels; the other 13 axes are fixed at the region's values.
   - **Neighbourhood** in stage 2 = the 3⁶ = 729 block (itself ±1 level on each of the six axes); only cells with the full block are candidates. **Plateau score = the 25th percentile of S over the block.** A candidate qualifies when ≥ 90 % of the block is admitted, the plateau score > 0, its own S ≤ 1.5 × the block's median S (no isolated spike) **and the ring is positive**.
   - **Ring** = the 26 cells of the stage-1b profile that move ONE of the 13 fixed axes by ±1 stage-1 level around the candidate (the axes stage 2 did not smooth); the ring is positive when the **p25 of S over the ring > 0**. A candidate whose 13 fixed axes sit at a stage-1 peak fails here.
   - Rank by plateau score; carry the **≤ 3 centres** + the 3 controls to the check. Nothing is selected by the best single cell.
4. **Leave-one-month-out of the whole selection (F4; reducer only, ≈ 0 wall).** Rows are written per (cell, phase, day), so on the tune months the whole pipeline (stage-1 region pick, stage-2 plateau) is repeated with each tune block left out in turn (**Oct, Nov, Dec 1 – 19**; needs T3) and the left-out block is read. **Print, before the check is spent, the drop tune → left-out for the top 5 and the controls**: this is the measure of the selection inflation the phase band cannot give.
5. **The check (one look, 6 months) and the «потенциал» bar (F8; ours, a label not a closure, В-282).** Written now, before the look:
   - (a) **Controls first.** The three controls on the 6 check months are the first table (the base cell was never walked on them): the cheapest answer to «does the current strategy earn on months nobody tuned on».
   - (b) **The retune counts only if it beats the live control** on the same months: carried-cell minus live-control > 0 in ≥ 4 of the 6 months and ΣΔ > the 4-phase band of ΣΔ. A HOLDS (below) without (b) is a statement about the base, not about the retune.
   - Labels per carried cell: **HOLDS** = ≥ 5 of 6 check months ≥ 0, the 6-month sum > 0, and the check mean ≥ ½ of the tune mean; **HOLDS-SMALLER** = sum > 0 but one of the others fails; **NOT-HOLDS** = sum ≤ 0. The share of the 729 neighbours with the 6-month sum > 0 is printed as the plateau out of sample.
   - (c) **«Potential seen»** = HOLDS + (b) + the check mean ≥ the next rung of RULEBOOK § 5 (2 → 3 → 4 → 5 % a month of D0), with the F6 label on every number (the family read these months).
   - (d) The hypotheses the critic re-reads after the run (В-349 item 4) are listed in the registration **by `chron.py hyp` id, each with the check-month number that bears on it**, so the re-read is not chosen after the look. (**Not done here:** the ids.)
6. **What the stage-1 numbers are not:** the best-of-16 384 / 63 745 is **a direction**, not a result; the calibration sample (§ 2, tune → check rank correlation, and the check mean of the top decile) and the leave-one-month-out drop are how much of the tune score survives, printed whatever they are. A shuffle null of the best-of-N is **не посчитано** (none exists for this grid; the phase band, the leave-one-month-out and the check are the noise measures; a null of the whole pipeline on a time-shifted tape is open point 6).
7. **No parameter left behind:** the sensitivity table lists every one of the 19 axes with its effect on S (one-hot / tree importance first, the linear regression second), including the ones the grid then fixes; the stage-1b profiles give the same per axis as a curve.

## 7. Run order

0. Counts (cheap, reducers over stored files, no run): windows per calendar month, tick days per coin per month, positions per month of the old A / B parts, **the pass-5 sign and value per check month**, **the K1 paper-trade days**, **coins with tape vs coins listed per check month** (F6). 1. Code § 4.4 (what is not yet written) + the gates (the F1 gate of § 4.5 is already run) + verifier LAND. 2. Contexts (cut with ≥ 2 days of the prior month, F9b). 3. Pilot (§ 4.3), D0 frozen from the live control's account book. 4. Registration after the critic's PASS (axes file, seed, the rule of § 6, D0, the trial count, the check months, the «потенциал» bar and the hypothesis ids — all before the first number). 5. Stage 1 → sensitivity → stage 1b controls' profiles → stage 2 → the plateau list and the ring → leave-one-month-out. 6. Freeze the carried list in the Chronicle. 7. Stage 3, once. 8. Walker gate on the winners: `ctrl-live-onepos` reconciliation on the tune months (tape cache, 16 walks per month pair), the order-message count is not part of this (В-342). 9. Report; the critic reads it; then, as В-349 item 4 says, the critic re-reads the closed or labelled hypotheses against the new months — **not in this spec**.

## 8. Open points for the critic (v2)

1. **October in the tune set** (T3, our recommendation; the leave-one-month-out of § 6.4 needs it) or only T2.
2. **D0** (§ 5): the live control's peak open notional rounded up, or a number from the owner; the peak is one realization of a path, which is why it is ONE number for every cell.
3. **Thresholds of § 6** (100 positions per 30 days, the 90 % of the block, the 1.5 × spike test, the ½ of the tune mean, 25 nearest points, ≥ 4 of 6 months over the live control, 2 % windows not joined, 10 % of \|net\| at the tape end) are ours.
4. **The clean count** (§ 3): strict 276 days / 8 months vs loose 0; whether Dec / Jan stay in the reserve for thin windows; the F6 label on every check number.
5. **K2** is a gain on the base's own y and σ with the live clip, not a second filter; if the owner means a separate filter (its own clip and σ window) that is a different axis.
6. **A null for best-of-N** over 63 745 cells (the pipeline on a time-shifted tape) — not built; its cost is a second stage 1 on shifted tapes (≈ 10 – 15 min per null draw at 8 threads, модель).
7. **49 – 80 tune days for 19 axes**: stage 1 is a screen; the plateau rule, the ring, the leave-one-month-out and the check carry the claim, not the tune score.
8. **The X3 / X4 stop host and S3 size levers** are out of this round because `onepos` takes the zero row only; if the owner wants stops in the grid, `position.rs` gets the stop first.
9. **The owner's «Центр, как сейчас»** is read as fixing the exit RULE (a maker order at the live centre, re-pegged each second), not its constants: the K axes retune the centre itself. Ours; the coordinator states it as ours.
10. **E4's two new share-window pairs** and the window-builder numbers (§ 1.6) are not in this round.

## 9. Not done in this task

The retune itself: no stage run, no Rust driver `retune`, no account book, no registration, no number of Nov / Dec read. Windows per calendar month, the pilot wall / RSS, the memory of 16 384 cells, the distinct fill-set share, D0 and the step-0 counts of § 7 are **не посчитано**. The 37 rows + 10 window numbers were read from `src/wickentry`, `src/wickwalk`, `src/wickfit` and the card on 20.12.2026; the card sections of the later tasks (trend filter, flat spikes, per-coin, depth stop) were read as summarised in `TK-1125.md`, not row by row. The F1 gate (§ 4.5) is the only run of this task; its scope (cells, months, phases, what it does not cover) is stated there.
