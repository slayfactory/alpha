# TK-1125 «flat with spikes»: a keep / size-up rule — spec v1 (executor, 19.12.2026, decision В-346)

Status: **written, not registered, nothing walked, no grid run.** The only thing run in this task is the descriptive count of § 8 (stored verdicts and stored positions, no walk, no null, no label). Order of work: this spec → the critic reads it (the spec AND every new item in it: the feature `Sx`, the three kinds, the count rule) → registration (`chron.py psec add --prereg`, one hypothesis row per concept) → the run on srv. Seen data only (12.12.2025 – 13.11.2026): every result of this line is a direction, not a verdict (В-282).

Owner words (verbatim): «я вроде говорил что если идёт ровно и даёт пики это наше» (В-343, the regime to keep) · «как накидаешь пусть критик посмотрит на то как выглядит спека и на новые все штуки проверит» (В-343, order of work). Also in force: «Центр, как сейчас» (one exit order at the live centre), «нужно четкое обоснование для таймаута» (no exit time-out), «все нужно в ПРОЦЕНТАХ!», «в среднем вообще нахуй забудь слово».

Why now: the v6 critic record (`docs/research/reviews/tk1125-critic-2026-12-19-trend-filter-result-v6.md`, branch `t3/tk1125-trend-filter-v6-critic`) read the trend filters V0 85 / V1 0 and named the untested side: a KEEP / size-up rule in the flat that gives spikes, read per coin with the top coin removed. This spec is that side.

## 1. What already exists, and a correction of «untested»

The critic wrote «the grid tests skipping only; a keep / size rule from the same measures … is not tested by any cell». That is true for **the centre form** and **the size-up rule**, not for the price form of the keep set: v6 has 16 KEEP cells of the owner's sentence (C8s «flat that gives spikes» and C8qs «quiet that gives spikes», W 15 / 30, q 0.50 / 0.70, s 1 / 3: refuse everything that is not flat-AND-spiky), v5 has C7 / C7c / C8 / C8q at W 60 – 240. All V0 (`kb/task/TK-1125/trend-filter/run-v6/readme-tables/cells-v6.csv`, branch `t3/tk1125-kalman-trend-concepts-v6`). **What that stored result contains** — arithmetic on its columns `fills`, `refused`, `unknown` (counts, the 8 parts of a month summed; known-flagged = fills − refused − unknown, since an unknown verdict is kept):

| cell | fills A | unknown A | known-flagged A | share A | fills B | unknown B | known-flagged B | share B |
|---|---|---|---|---|---|---|---|---|
| `c8-w15-q50-s1` | 11 987 | 1 553 | 108 | 0.90 % | 9 724 | 2 703 | 135 | 1.39 % |
| `c8-w15-q50-s3` | 11 987 | 1 553 | 24 | 0.20 % | 9 724 | 2 703 | 8 | 0.08 % |
| `c8-w30-q50-s1` | 11 987 | 1 555 | 217 | 1.81 % | 9 724 | 2 703 | 201 | 2.07 % |
| `c8-w30-q50-s3` | 11 987 | 1 555 | 45 | 0.38 % | 9 724 | 2 703 | 28 | 0.29 % |
| `c8q-w15-q50-s1` | 11 987 | 1 553 | 706 | 5.89 % | 9 724 | 2 703 | 654 | 6.73 % |
| `c8q-w15-q50-s3` | 11 987 | 1 553 | 31 | 0.26 % | 9 724 | 2 703 | 47 | 0.48 % |
| `c8q-w30-q50-s1` | 11 987 | 1 555 | 873 | 7.28 % | 9 724 | 2 703 | 879 | 9.04 % |
| `c8q-w30-q50-s3` | 11 987 | 1 555 | 87 | 0.73 % | 9 724 | 2 703 | 135 | 1.39 % |

So in the stored price-form KEEP cells the kept set is **mostly the unknown fills** (1 553 of 11 987 fills in A, of them 1 332 on the 25 source-fail coins whose price verdict is unknown and kept; 2 703 of 9 724 in B, all on those coins) plus 0.08 – 9 % known-flagged fills. They did not test «flat that gives spikes» as a regime: they tested «the unknown fills (mostly the 25 source-fail coins) plus a few percent». Two reasons the price form is structurally rare at the base's own entries, named here because they drive the design: (i) the base enters ON a wick, so the price drift `Y_W` and the efficiency over the window already contain the wick (the fill's own displacement) and the window is rarely «flat»; (ii) `S_W` counts the newest minute, which holds the part of the same wick before the print. Both point to measuring **flat on the Kalman centre** (it moves by at most 0.2 σ per second, so a wick does not move it: spec-v8 § 1) and **spikes before the fill's own minute**.

Disclosure: before this rule was written the executor had read the money-change columns of those 16 cells (all negative, −8 964 … −17 228 $ per month summed over the 8 parts). The rule below is therefore not blind to the sign of the price-form KEEP set; it is fixed before the $ of the stored positions by part, coin and status, and before the centre form was counted.

## 2. The definition («flat with spikes», from ticks up to the gate only)

**Moment.** The gate instant of a base fill: `g = t_in − LAT`, `LAT` = 4 ms; the record is the stored tick record `g42` of that instant (`SPEC-v8.md` § 3a, branch `t3/tk1125-kalman-trend-concepts-v6`): every print with `t < g` and no other; the Kalman centre is the base's own filter (`grid_filter`, 1-second clock, store `k42` / `g42`, `/data/bars/k42`). No second tape pass: the 16 parts' fills are the instants already in `g42`.

* **spike**: a g-anchored one-minute bar with `TR ≥ 5 N` (`CONSTS.spike_mult` = 5, `N` = the coin's NATR scale of the 180 completed bars before the bar's minute; causal).
* **`S_W`** (exists): the spike bars among the newest `W` bars, bars `0 … W−1` (bar 0 ends at `g`).
* **`Sx_W`** (NEW feature): the spike bars among bars `1 … W`, i.e. the `W` minutes **before** the minute that holds the fill's own wick. The record keeps `TR` of bars 0 … 29, so `W ≤ 29`.
* **centre flat** `Yk_W < Q_{Yk_W}(q)` (exists, v6 `K1` kept side): the drift of the centre over `W` minutes in the units of C1, `|ln(c_g / c_{g−60W})| / (N √W)`, below the coin's own fit-period quantile (60 fit days, v5 § 3; strict `<`, the kept side of K1).
* **price flat** (exists, C8): `Y_W ≤ Q(q)` AND `ER_W ≤ Q(q)`; **quiet** (exists, C8q): `Qt_W ≤ Q(q)`.

Our reading of «идёт ровно и даёт пики» (a reading; the quote stays the owner's): «ровно» = the centre the strategy exits to is not drifting; «пики» = spike bars (wicks) that are not the fill's own. A flat without spikes is not «ours» by this reading; it is the dead-flat set C7c (v5), cancelled there.

## 3. Three concepts, 16 cells

The 2 × 2 that separates the two causes named in § 1: **flat measure** (price / centre) × **spike window** (with / without the newest minute). The cell price × with-newest is the seen C8s; the new concepts are the other three corners.

| concept | flat | spikes | new code |
|---|---|---|---|
| (seen) C8s / C8qs | price (`Y`, `ER` / `Qt`) | `S_W` (newest minute included) | none |
| **FS1** (main) | centre `Yk_W` | `Sx_W ≥ s` (newest minute excluded) | `Feat::Sx(w)` + `Kind::Fs1` |
| **FS2** (ablation of «own wick») | centre `Yk_W` | `S_W ≥ s` (included) | `Kind::Fs2` |
| **FS3** (ablation of «flat measure») | price (C8 flat: `Y_W`, `ER_W`) | `Sx_W ≥ s` | `Kind::Fs3` |

Rule of each cell: **flagged** = flat AND spikes; an unknown feature leaves the fill unflagged-unknown (kept as in v6: «unknown never refuses», counted).

**Grid (16 cells, every parameter with its reason):**

| parameter | values | reason |
|---|---|---|
| `W` | 15, 29 | 15 = the first window of C8s, long enough to hold bars to count spikes in; 29 = the longest `Sx` the stored record supports (`TR` of 30 bars; C8s used 30, one minute more) |
| `s` | 1, 3 | 1 = «any spike in the window»; 3 = «gives spikes repeatedly»; in v6 `s` 1 → 3 divides the flagged count by 4 – 23 (§ 1 table) |
| centre `q` (FS1) | 0.30, 0.50 | 0.50 = the median split of C8s (comparability); 0.30 = «clearly flat»; 0.70 is not added to keep the grid small (in v6 q 0.50 → 0.70 moved the refused share of C8s by < 2 pp, of C8qs by up to 5.4 pp) |
| `q` (FS2, FS3) | 0.50 | the ablations need only the cells of FS1 at the C8s `q` |

FS1: 2 `W` × 2 `q` × 2 `s` = **8**; FS2: 2 × 2 = **4**; FS3: 2 × 2 = **4**. **T = 16** (the effective number is lower: FS1 / FS2 share the centre feature; FS3 shares `Sx`).

## 4. The two rules

Both rules use ONE flagged set per cell.

* **KEEP («only there»)**: refuse every fill that is not flagged. Exactly the v6 mechanics (`regime` gate → filtered fills file → `ctrl-live` walk with ONE exit order at the live centre, one position per coin, no time-out; capital per coin = the stored one). One walk per cell per part.
* **SIZE-UP («more there»)**: a flagged fill is opened at `m = 2` (1 000 $ instead of 500 $), every other fill at 1; one `m`, not a grid. **First order (модель):** Δ$ = (m − 1) × Σ$(flagged lots) of the stored `ctrl-live` run, because in `ctrl-live` every lot has its own exit order at the live centre and the one-position run equals it to 0.00 $ on 902 coin-parts, so a lot's $ does not depend on the other lots (first-order assumption, not a walked result); the capital denominator stays the stored per-coin capital (a moving denominator was the fix demanded of the wick spec, `tk1125-wick-spec-v2-review`), so the % is of the stored capital and the margin use is named, not counted. A walker check of size-up exists only if the walker takes a per-fill size (**not verified**: the stored fills carry a `mult` column equal to 1; no per-fill size input of the walker was checked); it is run for the cells above the bars only, after a verifier has read the size code.

**One z serves both rules.** For a flagged set `F` of `n_F` fills, the KEEP money change is `Σ$(F) − Σ$(all) = −Σ$(refused)`, and a random `n_ref`-subset has the complement a random `n_F`-subset; so the z of KEEP against R1 (and R4: a mask and its complement rotate together) equals the z of `Σ$(F)` against random `n_F`-subsets, which is also the z of SIZE-UP. The rules differ in dollars and in risk (KEEP drops the unflagged fills; SIZE-UP doubles the flagged ones), not in how well the flagged set separates.

## 5. Controls, label rule, split (decided before any run; a label, no closure)

Mechanics unchanged from `SPEC-v8.md` § 6 – § 7 (the same Rust, `regimenull` R1 and `regimer4` R4, 500 draws, `regimechoice` for the reading), with: **T = 16 for the best-of-N bar** (the best-of-16 per choice and control; `--grid fs`); the 8 choices (2 bases × 4 phases), `k` distinct choices, V1 = above both bars in at least ⌈0.75 k⌉ choices, `k ≥ 4`, same sign in both months; VC, V0, VU, «empty» as in v8 § 7 step 4.

Additions, decided now:
1. **V1 needs money.** The pooled money change of the cell must be **> 0** in each month in the choices above both bars (the critic's rule weakness of v8 step 4: a cell above both bars with money < 0 in both months would read V1). For SIZE-UP the money is (m − 1)Σ$(F).
2. **Leave-one-coin-out** (the critic's direction 2): for every cell the pooled Δ$ and the count of coins with Δ$ > 0 / < 0 per month, with the top 1 and the top 3 coins by flagged $ removed. A V1 whose sign flips without the top coin reads **«carried by one coin»** (the K2 q 0.98 finding of v6: PTBUSDT / QUSDT / AKEUSDT).
3. **Thin cells.** A cell with fewer than **100** flagged fills pooled over the 8 parts of a month reads **«thin»** and is not labelled V1 (the cut-off is a convention, the order of the smallest v6 price-form kept-known sets, 108 and 135; not a measurement).
4. **Twins.** The twin rule of v8 § 7 step 4 (J ≥ 0.8 in either month of the refused sets, pooled over the 8 parts) against every cell of its family: FS3 vs the C8s / C8qs cells; FS1 / FS2 vs the K1 cells and C8s. A twin is a re-reading, not a new finding.
5. **Selection split.** The best cell of each concept (FS1, FS2, FS3) is picked on month B only, month A reads the 3 picks with a best-of-3 bar (v8 step 6, three picks).
6. **The secondary bar** over all cells of the line: 94 (v5) + 87 (v6) + 16 = **197**, printed beside the 16-bar when the v5 and v6 draw files are present; else every V1 carries «197-bar not checked».
7. **The one-fill losers** (the exit-and-coin audit: A 94 positions at −666.57 $, B 95 at −530 $, exit below entry with one fill): the tally of how many of them are flagged, by month, descriptive (§ 8), repeated on the run's walks.
8. The coordinator states no verdict from the labels: they go to the critic first («моё рассуждение, не вердикт»).

## 6. Checks before a label is read

E0 (the unfiltered base walked again equals the stored base, 16 / 16), E1 (causality: a store cut at the gate minute gives the same bits), E8b (twins), E3 (control mechanics) as in v8 § 8, plus:
* **EK4 and EK2 first** (one command each; the critic's open items): the stored `c` is the base's centre (EK4), chunked equals continuous (EK2). FS1 / FS2 read the Kalman store; without them «the centre» is a claim, not a check.
* **`Sx` tests** (written with the feature): bar 0 is excluded (a tape with a spike only in the newest minute gives `Sx = 0` and `S = 1`); causality (a tape cut at `g` / wild later prints / a print AT `g` give the same record to the last bit); at a minute boundary `Sx_W(i)` equals the bar-based `S_W(i−1)` (the same `W` bars, one minute earlier); `W > 29` is refused, not computed.
* **EK5 source check as v6**: the 25 source-fail coins stay in the price-flat cell FS3 as unknown (kept, counted); FS1 / FS2 spikes read price bars, so the same list applies to them. The unknown share of every cell is printed, and the KEEP money change is read both with the unknown fills kept (as walked) and as the flagged-only $.

## 7. Cost

Walk speed (measured, v6, srv): **1 392 cell-walks in 772.9 s = 1.80 cell-walks/s** (v5 1.98).

| stage | count | wall | label |
|---|---|---|---|
| `k42` / `g42` build | 0 (the instants are the fills of the same 16 parts, already in `g42`) | 0 (v6: 99.4 s for 91 coins, not repeated) | измерено (v6) |
| gate, 16 cells × 16 parts | 16 / 87 of the v6 gate (21.5 + 24.4 s) | ≈ 8.4 s | модель |
| walks of the cells (`ctrl-live`, ONE exit order) | 16 × 16 = 256, + E0 16 = **272** | 272 / 1.80 = **151 s** | модель (measured rate × count) |
| nulls R1 + R4 | 2 × 16 × 16 × 500 = 256 000 part-draws | at 21 187 part-draws/s (v6, R1 + R2) = **12 s** | модель |
| labels, choice, tables | v6: 4.8 + 1.8 + 1.7 + 8.2 s | ≈ 16 s | измерено (v6) |
| SIZE-UP walk check (only if a cell is above the bars and the walker takes a size) | ≤ 3 picks × 16 parts = 48 walks | 48 / 1.80 = 27 s | модель |
| **all** | | **≈ 3 – 4 min** (without the size check 187 s), one unit under `flock /data/p42-engine.lock`, `MemoryMax 40G` | модель |

New code (Rust, В-339; names, not written): `Feat::Sx(usize)` (`regime.rs` bar path = `S(w)` at the previous position; `regimeg.rs` `feat_g` over `tr[1..=w]`, `w ≤ 29`), `Kind::{Fs1, Fs2, Fs3}`, `GRID_FS` + `--grid fs` in `regime_run` / `regimelabels` / `regimer4` / `regimechoice`, tests. A verifier reads the diff before the run.

## 8. The descriptive count on the stored positions (the rule, fixed BEFORE the $ were read)

Question (coordinator's item 2): how much $ **already** comes from «flat with spikes» moments in the stored one-position positions. A count, not a test: no null, no z, no label, no average. **Nothing new is computed** here (the new feature `Sx` and the kinds FS1 – FS3 are not built): the flag is a conjunction of the verdicts of EXISTING v6 cells, in the centre form (new combination) and the price form (the seen cells), on the same ticks-to-the-gate records.

**Data (stored, srv).** `wk-pa` = month A (entries 14.10 – 13.11.2026), part `A-r3-ph0`: 1 359 fills, 759 positions; `wk-pb` = month B (14.09 – 13.10.2026), part `B-r3-ph0`: 1 108 fills, 633 positions (`/data/tk1125/equity/out/{A,B}-onepos/fills-ctrl-live-onepos.tsv` with the position index `ep`, and `episodes-ctrl-live-onepos.tsv`; one position per coin, ONE exit order at the live centre). `$` = the lot's / position's net after fees, as stored. The run stops if the stored fill set is not equal to the gate's base fill set (key `sym`, `t_in`, entry `level`: several rungs can fill at one print, so (`sym`, `t_in`) is not unique — corrected after the first script run stopped on it, before any $ was read) or a position's lots do not sum to its episode `$` (5e-3).

**Gate run (verdicts only, no walk).** The v6 binary `alpha-wickfit regime` on the two parts with `count-cells.tsv` (18 existing-kind cells), `--k42 /data/bars/k42 --g42 /data/bars/k42`, the v6 month windows, `--e1 50`, **without** `--price-unknown-syms` (deviation from v6, named: the 25 source-fail coins would otherwise be unknown for every price verdict and, being kept, would fill the flagged set; their price thresholds come from `m42` bars and their verdicts from ticks, 1.0 – 3.9 % of their minutes differ, so their rows are read like the others and marked `source_fail` in the by-coin table). Check C0: the eight stored price-form cells re-run here keep the stored kept sets except for the fills of the listed coins (no fill enters the kept set).

**Flag cells (16, all printed, none dropped after the run; `tools/p42/tk1125/flat_spikes_count.py`):**
* centre form `FC-w{W}-q{q}-s{s}`, `W` 15 / 30, `q` 30 / 50, `s` 1 / 3 (8): flagged = kept by `k1-w{W}-q{q}` (centre drift below the coin's own quantile) AND kept by `c8-w{W}-q100-s{s}` (the C8 rule with the flat test at the fit-period maximum, i.e. «spike bars ≥ s in the newest `W` minutes», flat true; the cells `c8-w{W}-q100-s0` count how many fills are NOT «flat true», i.e. above the fit maximum: reference rows);
* price form `PF-w{W}-q50-s{s}` = kept by `c8-w{W}-q50-s{s}` (4); quiet form `QF-w{W}-q50-s{s}` = kept by `c8q-w{W}-q50-s{s}` (4).
* reference rows (counts and $, not flags): `ref-flat-w{W}-q{q}` (centre flat only, 4), `ref-spike-w{W}-s{s}` (spikes only, 4), `ref-flattrue-w{W}` (2).

The centre form counts the newest minute in its spikes (existing feature `S`): the fill's own wick is inside, so it is an **upper bound in kind** of FS1 (§ 3); the count with the newest minute excluded needs the new feature and is step 0 of the run.

**Statuses.** A fill is *unflagged* when any component cell refuses it; else *flagged* when every component has `unknown = 0` for its coin in the gate's `gate-<cell>.csv`, else *unclear* (kept, possibly unknown: the per-fill verdict byte is not in the files, so a coin with ≥ 1 unknown fill cannot be split). A position is *all flagged* (every lot flagged), *none* (no lot flagged and none unclear), *some* (mixed), or *unclear* (any lot unclear).

**Tables (counts and $, % of the month's positions and of the month's $; parts add up to the month):** per flag cell and month: fills by status (n, $), positions by status (n, % n, $, % of month $, and within each status the winners n / $ and the losers n / $); by coin for the two cells fixed now, **`FC-w30-q50-s1`** (the loosest centre-form parameters) and **`FC-w15-q30-s3`** (the strictest) — all 16 cells by coin are in the CSV; the one-fill losers (positions with one lot and `$ < 0`) by status per cell. Not computed: any mean, z, p, label. Result tables are the split of the stored `$`, not a per-coin performance table (so the capital-% columns of `executor.md` are not applied; stated).

**Stop conditions:** the base-set check, the episode sum, `kept rows = fills − refused` per cell, a flag cell with no gate file.

Outputs: `kb/task/TK-1125/flat-spikes/count/` (`counts-{A,B}.csv`, `money-{A,B}.csv`, `coin-{A,B}.csv`, `loser-{A,B}.csv`, `run.txt`) and `kb/task/TK-1125/flat-spikes/README.md`.

## 9. Weaknesses named before the critic reads

1. **Unconditional thresholds** (v8 § 11 (4)): the coin's quantile is over every minute of the fit days, and fills sit in fast minutes, so «flat at q 0.50» may select few fills; the flagged count is printed per cell, month, part and coin.
2. **Rarity and power.** The price-form flagged set is 0.08 – 9 % of fills (§ 1); if the centre form is also small, the cells will be «thin» (§ 5.3) and a month's z rests on a few coins.
3. **Own-wick residue.** `Sx` removes the fill's own minute, not the burst around it: a wick that began two minutes before `g` still counts. Named; the alternative (skip the newest 5 minutes) is not built.
4. **The spike measure is price bars** (`TR ≥ 5 N` of g-anchored minutes); the Kalman-native measure of wicks (the path `Σ|D|` of the displacement from the centre) is not in the stored record (only `Σ D`), so it is named, not built.
5. **SIZE-UP is first order (модель)**: no queue, capital or margin effect; `m = 2` only.
6. **Seen data, both months, no holdout**; the split and the bars are the only protection against best-of-16 (and the 197-bar).
7. **Our reading of «ровно»** is the flat centre; the owner may mean quiet bars (QF) or a flat price (PF): both are counted in § 8.
8. **The count rule of § 8 reuses cells with `q100`** for the spikes-only part: a value above the fit-period maximum reads «not flat true» (the `ref-flattrue` rows count them); a stated approximation, the new feature removes it.

## 10. Next

1. The critic reads this spec and the count (`docs/research/reviews/tk1125-critic-2026-12-19-flat-spikes-spec.md`).
2. EK4 + EK2 (one command each).
3. If the coordinator / owner want the run: write `Sx`, FS1 – FS3 and `--grid fs` (a verifier reads the diff), register the hypotheses, run (≈ 3 – 4 min), the critic reads the result.
4. Step 0 of the run: the count of § 8 with the newest minute excluded (FS1 flags), by month and coin, before any walk.
