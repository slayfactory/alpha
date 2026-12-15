# П-TK1111. Dense sweep 2 of the exit core: does the config picked for its monthly steadiness on the past months hold on the next month, inside strata of the loss of one stop, on both walks?

**Status: DRAFT for the critic. NOT registered** (no `chron.py protocol new`, no `psec add … --prereg` yet; the registration is the step after the critic's PASS on the row and this text, RULEBOOK §2). Nothing in sweep 2 has been run. Chronicle name when registered: `P-TK1111-dense-sweep-2`. Rules behind every line: `docs/research/RULEBOOK.md`. The text is in English; the owner's words are verbatim in «…».
**Labels:** (m) measured · (mod) model · (g) guess · nc = not counted («не посчитано»). Money: % of the 500 $ deposit, position = the whole deposit, no leverage, one place (`--fc`, the reader's first come), engine fills E (В-274); fee Bybit VIP 3, maker 1.4 / taker 3.5 bps per leg by order type, minus the engine's 10 % rebate, delay 4 ms; funding from the table. A monthly line is always given as its parts by month; the pp a month printed is Σ of the 16 buckets ÷ 16 and stands beside the list.
**Where this draft comes from:** the turbo-critic's record on sweep 1 (`docs/research/reviews/tk1110-turbo-critic-2026-12-15.md` §1, §4, «Development») and the results of TK-1111 step 1 – 2 (`kb/task/TK-1111/results/`, card `kb/task/TK-1111.md`), all on seen data.

**His words (RULEBOOK §2), verbatim in the left column:**

| his word | our definition | decides? |
|---|---|---|
| «как только прокачаешь сильно движок можешь поставить уже считатьсялюбые варианты» · «если возникает вопрос - к критику» | the engine is `alpha breakout xgrid` (rung 7, TK-1108); sweep 2 is the second thing set to count on it; open points go to the critic (§14), not to him | yes: the sweep exists because of it |
| «в среднем вообще нахуй забудь слово» | no single typical-value figure anywhere: counts and sums by month, each with its n; the pp a month is Σ of the buckets ÷ their number and always stands beside the monthly list | yes |
| «это НЕ переносимость на соседей. это скорее устойчавые метрики из месяца в месяц. необязательно большие» (В-313) | the score is the vessel's own metric month by month (worst month, months below 0, months at 3 / 4 / 5 %), small and steady stands beside large; the sum is second | yes: the scoring rule §10 |
| «not minus in each month» (28.09, RULEBOOK §3) | the selector's first key is the count of months at or above 0, then the worst month | yes: the primary selector |
| «чтобы не было вот таких казусов с расширением стопа до бесконечности или вообще его снятия» (В-293) | no config without a stop / with a stop beyond the grid; the loss of one stop is a stratum of its own, never hidden in the sum | yes: the strata §10 |
| the ladder 2 → 3 → 4 → 5 % a month (В-271) | the reading says which stratum of loss per stop a rung needs; the money at one place, no leverage | yes |
| his open question (turbo-critic, non-blocking): «Ступень 3 → 4 → 5 % в месяц считаем при нынешнем убытке на один стоп (−1,6 % депозита), или стоп −3,3 % депозита допустим, если стопов втрое меньше и просадка 7 % вместо 4,6 %?» | both rows are computed (the strata ≤ 1.6 and ≤ 3.3 % of the deposit), so no answer blocks the run | no |

## 1. VESSELS row

Frame: month % = wins n × W − small minuses n × S − stops n × L (`docs/research/VESSELS.md` §1); size multiplies all three. Level now (K0N + e, engine E, 16 buckets 2025-08 … 2026-11): **3.15 pp a month** (615 trades, +50.47, stops 42 · −65.31, DD 7.98 % in the 16 buckets, перехай 49 days), K5N + e 3.85 (528 trades, +61.60) (m, TK-1110 `G1`, this task `ed_base`); rung 3 → 4, gap 0.85.

| vessel | reason (why money comes) | size of the move seen (pp a month, 500 $, E, in-sample over the 16 buckets; what it costs) | COUNTED ceiling | opposite direction | data that sees it |
|---|---|---|---|---|---|
| **stops** (n · L) and **small minuses** (n · S) | the wide insurance stop `s 4 … 12` empties the stop vessel in money (44 · −67.8 → 14 · −45.8 at `s 6`) because 28 – 30 of the 42 – 44 base stops come back; a return line looser than 0.2 turns small minuses into wins without touching the stops (small minuses 251 → 189 at `rf 0.5`, stops 44 · −67.78 unchanged); a rule exit moves wide stops into small minuses (6 stops · −21.3 at `burst_a5_W60` on core A) | `s 6` +1.42; `rf 0.3 / 0.4 / 0.5 / 1` +0.66 / +1.32 / +2.09 / +2.28; core A (`s 6 n_tp 4 t_low 2.5 t_high 3 q 70 tpg 0.5 tpk 1`) +2.77, no month below 0 of 16; core A + `burst_a5_W60` +2.93, stops 6 · −21.26; paid by: the loss of one stop ×2 (1.56 → 3.27 % of the deposit), DD in the 16 buckets 7.98 → 6.99 % at core A (m, this task, step 2), but on the 11 test months of the walk the picks' DD is 7.0 – 7.5 % against 4.65 % of the base (m, TK-1110) | stop line never-errs 4.08 pp a month, small-minus line 1.85 (m, TK-1110 protocol §1) | tight end: `s 2.5 → 1.5`, `rf 0.1` (−1.79 pp a month), `rf 0` (the return exit off: stops 163 · −276, DD 20.9 %) | the tick store through the engine (E); E + Δ as a model on the exit kinds, the TK-989 legs for the leaders only (§10) |

The target is the SUM of levers (RULEBOOK §1), never this row's bar. The sweep does not ask for a bigger sum; it asks which configs keep a monthly line that is steady and why (a vessel move with its price named, or size).

## 2. Question and decision

Question (his, in his words): which exit config is steady from month to month, not necessarily large. Ours: **inside each stratum of the loss of one stop, does the config chosen on the past months by «months ≥ 0, then the worst month, then the sum» do better in the next month than the default base cell, on the expanding walk and on the reversed walk, and does it beat the base scaled to its own loss per stop?** The comparison answers the question asked (both written): his is the monthly line; ours adds the base scaled to the same loss per stop so size is not read as edge.
Decision: the strata and selectors whose readings carry `steady lead` or `lead on one walk` (§11) go to stage 2 (engine, per trade) and to the TK-989 leg tool for E + Δ; a stratum labelled `size-like` goes to the ledger as a size dial, not as a lever; forward registration only on the owner's word (В-185), never by this protocol.

## 3. Thesis (one line)

We see that the wide stop, a return line of 0.3 – 0.5 and a rule exit on a burst / absorption each move money between the vessels (stops → small minuses → wins) for a named price; we pick in each stratum of the loss of one stop the config whose past months were the steadiest; money comes because the vessel move is monthly (a trade profile), not because one month or ten trades carried it, and it stays if it beats the base scaled to the same loss per stop.

## 4. Hypothesis and refutation

H: in at least one stratum of loss per stop at or below 2.5 % of the deposit the steadiness pick holds out of sample on both walks and beats the base scaled to its loss per stop (§11 `steady lead`).
Falsifier with a number (a label, not a closure): at this definition the idea shows no money if, in every stratum, the re-selection null p is above 0.20 on both walks or the pick's Σ Δ over the 11 folds is at or below 0 on either walk, and no stratum has 6 or more of 11 folds above the size-matched base. The same reading names the nearest-to-working cell and the opposite direction counted (§13).

## 5. Data

Seen data only, the 16 monthly buckets 2025-08 … 2026-11 (signal days 01.08.2025 – 13.11.2026) and the 17th bucket (14.11 – 10.12) apart, the TK-1108 per-signal tables of entry `x_e25_cn` (K0N) and `k5n_e25` (K5N) (`/data/tk1108/run5/tables`), 1 589 K0N signals, the rule columns of `xcols` (115 fire columns, K0N; the K5N columns are built once, ≈ 94 s, sweep-1 D6). The windows are the same as in sweep 1, so **sweep 2 is a third look at the same months**: every number it prints is «found on these data»; the only unseen days are the forward days, on his word. Sanity (gates, as sweep 1 §5): G1 the base cell equals the reader (615 / +50.47, 528 / +61.60), G2 the reference cells equal the engine per trade, G3 the tables are the stored ones (byte-equal rebuild of one window), G5 the binary is a PGO build equal to the plain one byte for byte (`guard.py equiv`), G4 load / RAM / disk; plus **G6** the TK-1111 check: engine = grid per month on the 8 RULE picks and their 16 twins (24 cells, max month difference 0.0001 pp, step 2 of this task) is repeated on the picks of sweep 2 (stage 2).

## 6. What is frozen

The spec files `kb/task/TK-1111/specs/r8a_dense.txt` and `r8b_rf0.txt` (sha256 in `SHA256SUMS` when registered; they stay drafts until then):

| key | values | count |
|---|---|---|
| `s` hard stop, NATR | 2.5 3 3.5 4 4.5 5 5.5 6 6.5 7 8 10 | 12 |
| `rf` return line (`rk 1`, R8a) | 0.15 0.2 0.25 0.3 0.35 0.4 0.45 0.5 0.6 0.75 1 | 11 |
| `rf 0`, `rk 0` (the return exit off, R8b) | 0 | 1 |
| `t_low` first take | 1 1.5 2 2.5 3 | 5 |
| `t_high` | 5 10 | 2 |
| `n_tp` | 4 8 | 2 |
| `w2` share of the second lot | 30 50 70 90 | 4 |
| `xr` rule exit | none · burst `a2_W60`, `a3_W30`, `a3_W60`, `a5_W30`, `a5_W60` · absorb `a3_t1bp`, `a5_t1bp`, `a5_t0.1atr`, `a5_t0.25atr` each with `Z100` (flow) and `Znone` (its price-alone twin): 1 + 5 + 4 × 2 | 14 |

Exit configs = (11 + 1) × 12 × 5 × 2 × 2 × 4 × 14 = **161 280** (R8a 147 840 + R8b 13 440), at the base portfolio only (c 5, m 3, mm 60, s_glob 4, w 10, ww 60, p 3, busy 1, reentry 0, fu 1). Every other key stays at the table's base config (q 50, tpg 1, tpk 0, bm 1, tr 1, a 2, rr 2). The turbo-critic's record names the burst / absorb columns «a3 / a5 / a8»; the 115 fire columns hold a2 / a3 / a5 only (no a8), so `burst_a2_W60` takes the place and the family keeps its 14 values (deviation of the draft from the record, written). K5N + e: the same two runs on `k5n_e25` after its rule columns exist.
The flat axes stay as one-axis rows on the new core (≈ 100 cells, seconds): trail `a rr`, breakeven `bm`, and the portfolio keys `c m mm s_glob w ww p busy fu` one at a time, plus the 154 reference cells and the 12 E + Δ cells of step 2, so nothing is cut; the portfolio keys are NOT crossed with the exit core (sweep 1: ×1 296 … ×480 000 at Δ 0.00 at the base; they bind only at `rf 0`, where one-axis rows and a base-portfolio call of the stored-dump reader name them).
The selection code is the one of TK-1110 and TK-1111 (`select.rs`, `xselect.rs`, `xnull.rs`); the selectors §10 are frozen with it; the commit is named at registration.

## 7. Metrics

First number: **перехай** (max days to a new P&L high, day axis = exit day) of the pick sequence on the 11 test months, beside DD $ and %, WR, Sharpe (secondary), max stops and minuses in a row, n and Σ of each vessel (stops, small minuses, wins), R:R, NET, against the base on the same months; the monthly line (11 test months + the 16 buckets) as parts; worst month, months below 0, months at or above 3 / 4 / 5 %; loss of one stop in % of the deposit (stops Σ ÷ stops n); NET per DD (one realization, an info column). A group result = the trade list + the sum without its 10 best changed trades (and without the best month). Money units as above; leverage rows and the 3-place row only on request.

## 8. Trial budget

N is counted in exit configs, the cost unit (RULEBOOK §2): **N = 161 280 variants per line** (one portfolio config each, so variants = exit configs = records) + ≈ 100 one-axis rows; two lines (K0N, K5N), K5N nested in K0N (527 of 528 trades are K0N trades), so 2 × 161 280 = 322 560 variants but one line of evidence, never two observations. The strata are nested slices of the same records. Readings (the count Holm runs over): lines 2 × strata 4 (≤ 1.6, ≤ 2.5, ≤ 3.3, any) × selectors 3 (§10) × walks 2 = **48 headline readings**, plus side rows (`min_train` 3, rolling 6, the month-order null). Draws: the re-selection null 10 000 (the smallest p it prints 1e-4, below the Holm bar 0.05 ÷ 48 = 0.00104). The sweep-1 count (6.2e8 variants) is not carried: its distinct records were ≈ 2e6 and its exit configs 234 276.

## 9. What the bar sees

At 11 folds the bar sees a Σ Δ of about 1.5 – 1.8 pp a month for ladder / stop picks (sweep 1: σ_Δ 1.8 – 3.1 pp; smallest visible Δ over 11 test months 0.26 … 2.62); the next rung is 0.15 – 0.95 pp away, so a pick that moves a rung and nothing more is «expected unclear» by construction, and the label says so (not «noise»). The steadiness columns (worst month, months < 0) have their own resolution: one month is 1/11 of the folds; a difference of 1 month below 0 is not distinguishable from the base at 11 folds. The size-matched comparator below is read as a count of folds, never as a t-statistic. A dumb rule beside it: «the largest sum inside the stratum» (`Total`), the registered selector of sweep 1.
Step 1 of TK-1111 shows the same resolution in the nulls themselves (1000 draws on the sweep-1 dumps): the 5th … 95th of the re-selection null of Σ Δ is −1.8 … +1.8 pp a month on the ladder panel (LAD), −5.6 … +7.0 on the return-line panel (RET, where the loss per stop reaches 3 – 4 %), so a gain that passes at LAD needs about 2 pp a month and at RET about 6; the null is wider where the stop money is larger (size shows in the null) (m, `results/nulls.md`). With 1000 draws the smallest p is 1/1001 and a Holm family of 40 clears only at that floor (4 lines of RULE_K0N and 2 of PORT_K0N did); a family of 60 cannot clear at all: the second sweep draws 10 000.

## 10. Analysis plan

1. **Runs** (one `alpha breakout xgrid` call each, `--fc --dump --verify-boxes 2`, the fastest path: the PGO binary of the committed source, stored tables, all cores of srv, one engine at a time): R8a, R8b on K0N, then on K5N; the one-axis rows; ≈ 2 – 3 min (mod, from 1.1 – 1.6 thousand exit configs a second in sweep 1 and 2.4 thousand at rung 7). Walls and the engine idle share are reported.
2. **Strata** of the loss of one stop (|stops Σ ÷ stops n| of the record over the 17 buckets, in % of the deposit): at most 1.6 / 2.5 / 3.3 / any (nested caps: «the stop we accept»). The base cell's own loss per stop is 1.56. The stratum of a record is read from the dump and **includes the test months** (the dump holds the stop money of the whole window): a property of the config (mostly of `s`), labelled so; a check on every pick: its loss per stop from the engine trades of the training months only (stage 2).
3. **Selectors** (training months only, ties to the first record): S1 `UpWorstTotal` (months at or above 0, then the worst month, then the sum) — primary, his «not minus in each month»; S2 `WorstThenTotal`; S3 `Total` (the sum, the dumb rule of sweep 1). Walks: expanding (train 2025-08 …, test 2026-01 … 2026-11, `min_train` 5, 11 folds) and **reversed** (train from 2026-11 backwards, the only walk that tests 2025-08 … 2025-12), both headline; `min_train` 3 (13 folds) and rolling 6 side rows. What step 1 saw on sweep 1 (m, 10 panels × 2 walks, `results/nulls.md`): `WorstThenTotal` and `UpWorstTotal` pick the same cells on 19 of 20 panel-walks (at 11 folds the count of months ≥ 0 adds nothing to the worst month), so S1 and S2 are one reading in practice and are counted as two in Holm (conservative); against `Total` the worst-first selectors keep LAD_K0N (Σ Δ +2.18 / +2.78 expanding / reversed, worst test month +0.45 / −2.21 against +1.02 / −0.99) and RET_K0N reversed (+10.14, worst +3.04 against −10.55), but lose RULE_K0N reversed (+0.40, worst −3.38 against +3.88 / +0.75), ENTRY, LOT and LAD_K5N: the worst-first rule is not better than the sum on every line, and the draft keeps all three beside each other.
4. **Nulls** (info columns beside every reading, computed as in `xnull`, TK-1111): the within-month rank of the pick (z of the 11 ranks), the exact sign flip with the picks held (2^11), the sign flip WITH re-selection (10 000 draws, the same N and correlation between variants), Holm over the 48 headline readings; the month-order null of sweep 1 stays as a side row, labelled for what it measures (order robustness).
5. **Size-matched comparator** (model): per fold, pick − k × base in the same month, k = the pick's loss per stop (17 buckets) ÷ the base's (1.56), the linear scaling of the base's month net; counted as folds above 0 and Σ; it answers «is it size».
6. **Stage 2** (engine, per trade) for the distinct picks of the headline readings: engine = grid per month and per class (as G6), the metric set §7, the 10 best changed trades, by month and by coin; a RULE pick through `xgrid --xe-cols` + `P42_XE` (`xx=k`) with its `xr none` twin and the best price-alone column.
7. **E + Δ:** the leaders' E + Δ by the TK-989 leg tool when its inputs exist (the legs store of TK-989 is not on srv; the leg pass needs the public tape for the new trades), else the class model of step 2 of TK-1111 (return exit −0.690, trail −0.123, stop −0.012 pp a month on the K0N base, scaled by the exit-kind counts) labelled (mod) with its break-even factor; the rung is never called reached while the two fill lines disagree (В-271).
8. **Order and speed:** nulls and tables are read from the dumps (no engine rerun); every build before the run is PGO equal to the plain build; the report gives wall time and the engine idle share.

## 11. Reading rule (written before the run; the record of the plan, not a guillotine)

Counted per reading (line × stratum × selector × walk), all on the 11 test folds against the base cell of the line in the same month (grid numbers; engine numbers for the picks after stage 2):
(a) Σ Δ_fold > 0 and folds above 0 ≥ 7 of 11 (ties apart);
(b) the pick sequence's worst test month ≥ the base's worst on the same months, and its months below 0 ≤ the base's;
(c) the re-selection null p ≤ 0.05 (raw);
(d) the size-matched comparator: folds above 0 ≥ 6 of 11 and Σ > 0;
(e) (info) rank z ≤ −1.645, the fixed-picks p ≤ 0.05, Holm-adjusted p ≤ 0.05 over the 48.
Labels (applied as written, never relabelled to fit the look; a blind bar → «not distinguishable (sees ≥ X)» by amendment):
- **`steady lead`**: (a)(b)(c)(d) on BOTH walks in the same stratum and selector;
- **`lead on one walk`**: (a)(b)(c)(d) on one walk only («found after the look» for the other);
- **`size-like`**: (a)(b)(c) hold and (d) fails: the gain is the loss per stop (a size dial);
- **`noise at N`**: (c) fails with Σ Δ > 0;
- **`no money at this definition`**: Σ Δ ≤ 0 (nearest-to-working cell and the opposite direction counted, never «dead»).
Every label carries: N, the stratum, the pick's loss per stop, the monthly list of pick and base, the 10 best changed trades' share of Σ Δ, the best month's share, the last quarter's share.

## 12. Deviations and known limits at drafting

- Seen data, third look at the same 16 + 1 buckets; the axis ranges are set after the sweep-1 tables (D1 of sweep 1 repeats): the walk-forward is selection-honest, not an unseen-days check.
- The strata are read from 17-bucket totals (a limit of the dump, §10 item 2); the stage-2 check on training months follows.
- The selector choice (S1 as primary, S2, S3 beside) follows the step-1 results of TK-1111 on sweep 1 (`kb/task/TK-1111/results/nulls.md`): «found after the look», registered here before the second sweep ran.
- Sweep 1 numbers used (engine = grid on 642 of 642 folds without `unres`; 22 of 84 `unres` folds differ) are taken as measured by TK-1110; they are not re-proven.
- E fills only for the grid; E + Δ is a class model (not the TK-989 tool) until legs exist for the new trades.
- `rk 1` needs `rf > 0`: R8a and R8b are two calls; the cartesian product would carry 11 invalid pairs.
- Rule columns for K5N must be built first (≈ 94 s once); K5N rule rows are empty before that.
- The a8 columns of the record do not exist; `burst_a2_W60` replaces them (§6).
- Step 1 used 1000 draws (floor p 0.001, Holm family 40 / 60 only at the floor), 11 folds, and the `Rec` stratum key from 17-bucket totals (look-ahead of a property); sweep 2 draws 10 000.
- Step 1 engine check (m, `results/engine.md` A): of the 8 RULE picks of sweep 1, 4 are absorb columns with `Znone` (price alone), 1 an absorb column with `Z100` (flow) and 3 burst columns; the one flow pick is below its price-alone twin (5.54 against 5.92 pp a month), the burst pick (core `s 6 n_tp 4 rf 0.3 t_low 2`) moves stops 14 · −45.8 → 6 · −21.3 and small minuses Σ −62.5 → −76.5 for +0.75 pp a month (7.29 against 6.54 without the rule), and equals its best price-alone twin within 0.03 pp a month; the `Znone` twins stay in the family so the flow is always tested against price alone.
- The size-matched comparator is linear in size (a model); the lot dial `w2` is not a size dial (it moves size between the two entry prices).

## 13. Development paths (written for every outcome)

What works and why is read after the run by the vessel: the stop vessel (s 4 … 12), the small-minus vessel (return line 0.3 … 0.5), the rule exit as the cap of the crossed stops; the outsiders stay: `w2 70 / 90` (less profit, a better worst month), `s 7` alone, `rf 0.1`, `rf 0` as a tail profile with a cap (stop 3 – 4, a time cap, the a5 rule exits), K5N; next variants: finer steps around the plateau of a stratum, the stop distance in ATR against the loss per stop in % (a different stratum key), E + Δ by the TK-989 tool, the portfolio keys on a core where they bind (`rf 0`), forward registration on his word.

## 14. Open points for the critic

1. Is S1 (`UpWorstTotal`) the right primary selector, or should the registered primary stay `Total` with S1 / S2 beside it? Step 1: S1 = S2 on 19 of 20 panel-walks; worst-first beats `Total` on LAD_K0N and RET_K0N reversed but loses on RULE_K0N reversed (Δ +0.40, worst −3.38), ENTRY, LOT, LAD_K5N (`results/nulls.md`, the worst-first table). The draft keeps the owner's steadiness rule as S1 and shows `Total` beside it as an equal headline.
2. Strata from the 17-bucket loss per stop (look-ahead of a property) against strata by the key `s`: which is registered, which is the side row?
3. Is the size-matched comparator (d) sufficient for «not size», or must the null itself be run on pick − k × base (needs a per-pick comparator row)?
4. The thresholds in §11 (7 of 11, 6 of 11, p 0.05, 48 readings): too loose for a steadiness claim at 11 folds?
5. The count 14 of the `xr` family against the record's «≈ 14» and the missing a8 columns.
6. Holm count: 48 headline readings and 10 000 draws, or Holm only inside each line (2 × 4 strata × 3 selectors × 2 walks = 24 per line)? Step 1 shows that a family of 40 clears only at the 1/1001 floor.
7. Size-in-disguise reading (step 1, strata): LAD_K0N clears the re-selection null only at loss per stop 2.5 % and above (Σ Δ +0.53 pp at ≤ 1.6 with p 0.19; +1.76 at ≤ 2.5 with p 0.012), RET_K0N never (p 0.15 – 0.38 in every stratum), RULE_K0N and PORT_K0N in every stratum including ≤ 1.6 (Σ Δ +2.17 / +2.73 at ≤ 1.6, p 0.025 / 0.010). Is the stratum a fair test of «not size» when the stop distance `s` itself defines the stratum (so a stratum at ≤ 1.6 is by construction `s ≤ 4`)?
