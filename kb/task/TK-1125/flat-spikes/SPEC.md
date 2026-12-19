# TK-1125 «flat with spikes»: a size-up rule and a descriptive KEEP line — spec v3 (executor, 19.12.2026, decision В-346)

Status: **v3 = v2 + the critic's second reading (FIX R1, R2; AMEND R3, R4, N1, N2, T1; `docs/research/reviews/tk1125-critic-2026-12-19-flat-spikes-spec-2.md`, branch `t3/tk1125-flat-spikes-critic-review`) — this is the text that is registered; v2 = v1 + the critic's first FIX F1 – F6 and AMEND A1 – A5** (`docs/research/reviews/tk1125-critic-2026-12-19-flat-spikes-spec.md`, branch `t3/tk1125-flat-spikes-spec-critic`; the P1 – P5 hold). Order of work: this spec → the Rust code (`Feat::Sx`, `Kind::{Fs1, Fs2, Fs3, Spx, Sp}`, `--grid fs`, the per-fill verdict file of the gate, `alpha-wickfit fsrun`; tests) → registration (`chron.py psec add --prereg`) → the run on srv on ONE part per month (`A-r3-ph0`, `B-r3-ph0`: gate of 20 cells, then `fsrun`) → `README-run.md`. No walk, no null file: the z is read on the stored lot `$` (A3). Seen data only (12.12.2025 – 13.11.2026): every result of this line is a direction, not a verdict (В-282).

Owner words (verbatim): «я вроде говорил что если идёт ровно и даёт пики это наше» (В-343, the regime to keep) · «как накидаешь пусть критик посмотрит на то как выглядит спека и на новые все штуки проверит» (В-343, order of work) · «зачем ждать моего да?» (В-346, the next step is taken without asking). Also in force: «Центр, как сейчас» (one exit order at the live centre), «нужно четкое обоснование для таймаута» (no exit time-out), «все нужно в ПРОЦЕНТАХ!», «в среднем вообще нахуй забудь слово».

**What v3 changes (second reading; R1 – R4 and T1 change only the reading, N1 and N2 change the run):**

| item | v2 | v3 (where) |
|---|---|---|
| R1 `up` is a sign | `up` = Σ$ > 0 and ratio > 1, counted as the thesis | renamed **`sign-up`**, descriptive only (under the null about half of the cell-months, about 0.25 of the cells in both months, ≈ 2 of 8 cells); the thesis is supported only by `above`; `labels.csv` prints the count of cells sign-up in both months against the null expectation (§ 5.4) |
| R2 seen before registration | the pick of B read on A treated as a split | a column `seen_before_registration` (`FS1: subset of count FC`, `FS2: count FC`, `FS3: count PF s = 1`) on every label and pick; no FS1 / FS2 label of this part is evidence beyond the count; the confirming read is on lots the count did not read (§ 5.9) |
| R3 | `above` read the normal z only | `above` also needs the Monte-Carlo p of the all-lots test and of both nested tests ≤ `1 − Φ(bar)` (0.0064 at T = 8, 0.017 at T = 3) (§ 5.4) |
| R4 | one-coin lowered nothing | a `sign-up one-coin` counts as `down` in the thesis column (the suffix stays printed; `above one-coin` stays `above`, printed with the suffix) (§ 5.4) |
| N1 nested pool | every lot the half keeps | the half's lots **where the other conjunct is known** (`K` or `R` in the other half); the number of all kept lots is printed beside (`half*_kept`) (§ 5.2) |
| N2 input check | the base fills file given by hand | the gate writes the sha256 of the fills file it read (`<part>/fills.sha256`); `fsrun` stops if the given file differs (sha256, not md5: the crate has `sha2`) (§ 6) |
| T1 text | multiples 2.3× / 2.8× | at T = 8 (bar 2.49) the floors are ≈ 2.2× (A: 298 $ on 74 lots) / ≈ 2.6× (B: 188 $ on 50 lots) (§ 5.8); the count README is corrected on the lot unit |
| FS1 vs FS2 | – | not a nested difference: FS1 reads bars `1 … W`, FS2 bars `0 … W − 1`, so the pair is a one-bar shift at both ends (§ 3) |

**What v2 changes (each item of the critic's first reading, one line):**

| item | v1 | v2 (where) |
|---|---|---|
| F1 the unit | positions whose every lot is flagged | **the lot**: both rules act on fills; first order Δ$ = (m − 1) Σ$(flagged lots) (§ 4); the position tables of `count/` stay a second view |
| F2 nested controls | random fills only | the z of Σ$(F) also against random `n_F`-subsets **drawn inside each half** (the centre-flat-only / price-flat-only set and the spikes-only set of the same part); both halves are printed as reference rows with the same z (§ 5.2) |
| F3 KEEP | a labelled rule that needs money > 0 | KEEP is **a descriptive money line** (its cost in $ and % per month); the expectation is written before the run (§ 4); SIZE-UP is the rule |
| F4 thin | < 100 flagged fills pooled over 8 parts | per choice (flagged lots of the part): **by the count every cell is thin at 100** (19 – 74 lots in A, 16 – 50 in B at `s = 1`), stated here, so no cell can read V1 on one part; the labels of § 5.4 are directions, with a readable floor of 10 lots |
| F5 empty cells | 16 cells, 8 of them with `s = 3` | `s = 3` dropped: **8 readable flag cells, T = 8** (§ 3) |
| F6 per-fill verdicts | per-coin `unknown` counts | the gate writes `verdict-<cell>.txt` (one `K` / `R` / `U` per base fill) for every cell (§ 6) |
| A1 disclosure | – | § 5.9 |
| A2 the reachable bar | – | § 5.8 |
| A3 no walks for the z | 256 cell-walks | none; the z, the nested z and the LOO are exact on the stored lots (§ 4, § 7) |
| A4 «ровно» is the endpoint drift | – | § 9.9 |
| A5 EK4 / EK2, g42 md5 | – | § 6, `run.txt` |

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

## 3. Three concepts, 8 readable cells (v2)

The 2 × 2 that separates the two causes named in § 1: **flat measure** (price / centre) × **spike window** (with / without the newest minute). The cell price × with-newest is the seen C8s; the new concepts are the other three corners.

| concept | flat | spikes | code |
|---|---|---|---|
| (seen) C8s / C8qs | price (`Y`, `ER` / `Qt`) | `S_W` (newest minute included) | none |
| **FS1** (main) | centre `Yk` | `Sx_W >= s` (newest minute excluded) | `Feat::Sx(w)` (bars `1 ..= W` of the record, `W <= 29`), `Kind::Fs1` |
| **FS2** (ablation of «own wick») | centre `Yk` | `S_W >= s` (included) | `Kind::Fs2` |
| **FS3** (ablation of «flat measure») | price (C8 flat: `Y_W <= Q`, `ER_W <= Q`, the same `q`) | `Sx_W >= s` | `Kind::Fs3` |

Rule of each cell: **flagged** = flat AND spikes, both known and true; **refused** = at least one conjunct known false; **unknown** = otherwise (kept, counted; «unknown never refuses»). The centre is flat when `Yk < Q` (STRICT, the kept side of K1). On the 25 coins of `source-fail.txt` every price feature is unknown (EK5 (c), v8): FS3 and the spike side of FS1 / FS2 are unknown there, the centre side is read.

**Grid (every parameter with its reason).**

| parameter | values | reason |
|---|---|---|
| spike window `W` | 15, 29 | 15 = the first window of C8s; 29 = the longest `Sx` the stored record supports (the record holds the true ranges of 30 bars; `Sx` reads bars `1 ..= W`) |
| centre window | 15 for `W = 15`; **30 for `W = 29`** | the record stores the centre only at 1, 5, 15, 30, 60, 120, 240 minutes (`centre_window`); the `W = 29` cell pairs the 29-minute spike window with the 30-minute centre window. This is a correction of v1 (it wrote `Yk_29`, which does not exist) |
| `s` | **1 only** | critic F5: `s = 3` flags 0 – 8 lots a part (FC 0 – 5 A / 1 – 2 B; PF 2 – 3 / 1 – 3; QF 2 – 6 / 3 – 8); `s = 2` is not added (a cell the count did not see; every cell is thin at the per-choice cut anyway) |
| centre `q` (FS1) | 0.30, 0.50 | 0.50 = the median split of C8s (comparability); 0.30 = «clearly flat» |
| `q` (FS2, FS3) | 0.50 | the ablations need only the cells at the C8s `q` |

**FS1 against FS2 is not a nested difference:** FS1 reads the bars `1 … W`, FS2 the bars `0 … W − 1` (a one-bar shift at both ends), so «own wick» is a shift of the window, not a removal from a common set; at `W = 15` the centre window (15) is offset from the spike window by one minute at the far end. **8 flag cells = T:** FS1 `fs1-w{15,29}-q{30,50}-s1` (4), FS2 `fs2-w{15,29}-q50-s1` (2), FS3 `fs3-w{15,29}-q50-s1` (2). **12 reference cells (not in T):** the halves `k1-w{15,30}-q{30,50}` (centre flat only; half of FS1 / FS2), `c7-w{15,29}-q50` (price flat only; half of FS3), `spx-w{15,29}-s1` (spikes only, `Sx`; half of FS1 / FS3), `sp-w{15,29}-s1` (spikes only, `S`; half of FS2), and the seen `c8-w{15,30}-q50-s1` (the twin check of FS3). The gate runs all 20 cells in one pass (`--grid fs`).

## 4. The rules, on the lot (v2: F1, F3, A3)

The unit of both rules is the **lot** (a fill): KEEP refuses fills, SIZE-UP doubles flagged lots. A position is not the unit (a position of mixed lots drops its flagged lots from an «all flagged» count).

* **SIZE-UP («more there») is the rule.** A flagged lot is opened at `m = 2` (1 000 $ instead of 500 $), every other fill at 1; one `m`, not a grid. **First order (модель):** Δ$ = (m − 1) × Σ$(flagged lots), because in `ctrl-live` every lot has its own exit order at the live centre and the one-position run equals it to 0.00 $ on 902 coin-parts, so a lot's `$` does not depend on the other lots; no queue, capital or margin effect (the figure is in $ and in % of the part's stored net `$`; the stored capital denominators are not in the lots file, so the capital-% column of `executor.md` is not applied; stated). A walker check exists only if the walker takes a per-fill size (**not verified**); it is not part of this run.
* **KEEP («only there») is a descriptive line, not a rule (critic F3).** It would refuse every unflagged fill; its money change is `−Σ$(refused)` (unknown kept, **as walked**) or `Σ$(F) − Σ$(all)` (**flagged only**), printed in $ and % of the part's net per month. **Expectation, written before the run:** on `r3-ph0` the unflagged lots of every `s = 1` cell of the count hold +1 906 … +2 383 $ (A) and +1 386 … +1 687 $ (B), so KEEP loses money unless the new flagged sets hold nearly all of it; a KEEP «no» says nothing about SIZE-UP.
* **One z serves the lot sum.** For a flagged set `F` of `n_F` lots: the z of Σ$(F) against random `n_F`-subsets, exact (finite population, `E = n mean`, `Var = n s² (N − n) / (N − 1)`), with a Monte-Carlo p (20 000 seeded draws) as the check of the normal shape. The z of KEEP equals it (a mask and its complement), so it is printed once.

## 5. Controls, reading rule, split (decided before the run; a label, no closure)

**Scope of this run: ONE part per month** (`A-r3-ph0`: 1 359 lots, month net 2 531.79 $; `B-r3-ph0`: 1 108 lots, 1 602.55 $; the stored one-position `ctrl-live` lots). The other seven parts per month and the other base are not read; a label is the label of this part. Mechanics replaced by exact lot-sum statistics (A3): no `regimenull` R1 / R4 draw files, no `regimechoice`.

1. **Against all lots (R1 over lots).** z and p of Σ$(F) against random `n_F`-subsets of all lots of the part.
2. **Nested controls (F2).** For every flag cell the two halves: FS1: `k1` (centre flat only, same `q`, centre window) and `spx` (spikes only); FS2: `k1` and `sp`; FS3: `c7` (price flat only) and `spx`. The flagged set is a subset of each half (checked: the run stops otherwise). z and p of Σ$(F) against random `n_F`-subsets of the half's **pool** = the lots the half keeps (`K`) where **the other conjunct is known** (`K` or `R` in the other half): a lot whose other conjunct is unknown (the 25 source-fail coins: spikes unknown, centre read) can never be flagged, so it is no draw of the conditional null «does the second condition add inside the first» (N1); the count of all kept lots is printed beside (`half*_kept`). The halves are printed as reference rows with the same z against all lots.
3. **Bars.** Best of T = 8 independent one-sided 5 % tests: z ≥ **2.49**. The picks (point 5) use the best of 3: z ≥ **2.12**. Correlated cells lower the true bar (the critic: ≈ 2.3 – 2.5 for 16); the independent bar is the conservative one, kept.
4. **The reading rule of a cell in a month** (`read_cell`; computed by the program, not by hand): `unreadable` = fewer than 10 flagged lots; `above` = Σ$(F) > 0 AND z ≥ the bar against all lots AND z ≥ the bar against both halves AND the Monte-Carlo p of all three ≤ `1 − Φ(bar)` (R3); `sign-up` = not `above`, Σ$(F) > 0 and the `$` share beats the lot share (`pct_usd / pct_lots > 1`) — **a sign, not a test** (R1: with a positive month net it is the same as z > 0, so under the null about half of the cell-months read `sign-up`, about 0.25 of the cells in both months, ≈ 2 of 8 cells); `down` = otherwise. The suffix `one-coin` = Σ$(F) without the coin with the largest flagged `$` is not positive (leave-one-coin-out; also the pooled sums without the top 1 and the top 3 coins and the count of coins above / below zero are printed). **Thesis column** «on flagged lots more size earns more money than on the others»: `above in both months` = supported on this part; `sign-up in both months (descriptive)` = a pointer to look at unseen lots, never «the thesis holds»; a `sign-up one-coin` counts as `down` here (R4); `split` and `no lift` are readings too. `labels.csv` prints the number of cells with a sign-up (not one-coin) in both months next to its null expectation (T / 4 ≈ 2 of 8, модель). **V1 cannot be read** (it needs `k ≥ 4` choices; thin at the per-choice cut of 100 for every cell, F4); the strongest statement of this run is `above` on one part.
5. **Selection split.** The best cell of each concept (FS1, FS2, FS3) is picked on month B only (the largest z among readable cells), month A reads the three picks with the best-of-3 bar. **The FS1 and FS2 picks are not blind on this part** (R2: FS2-w29-q50 ≈ count FC-w30-q50-s1, up in both months in the count; FS1-w29-q50 is a subset of it; the B pick is very likely `w29-q50`): they are printed with `seen_before_registration` and read as a recomputation on the lot unit, not as a confirmation.
6. **Twins.** The Jaccard of the flagged sets of a flag cell against every other cell of the gate; `J >= 0.8` names a twin (a re-reading, not a new finding). The v8 rule on refused sets is not used: with 95 % of the lots refused it would call every pair a twin.
7. **The one-fill losers** (positions with one lot and `$ < 0`): per cell, how many of them are flagged lots and their `$`; descriptive, with the month totals.
8. **The bar this part can reach (модель; the critic's A2).** From the 1 220 (A) / 1 052 (B) unflagged lots of `FC-w30-q50-s1`: the sd of a random 74-lot sum ≥ 64.4 $ (A), of a random 50-lot sum ≥ 46.4 $ (B); the count's flagged sums 216.47 $ / 89.32 $ give **z ≤ 1.22 (A), ≤ 0.37 (B)** against a bar of about 2.5 – 2.7. At T = 8 (bar 2.49) the bar sees only a flagged-lot sum ≥ ≈ 2.2× (A: 298 $ on 74 lots) / ≈ 2.6× (B: 188 $ on 50 lots) its random share on one part (T1: the v2 text had 2.3× / 2.8× of the best-of-16 bar 2.73); **a «no» of this run is «under the bar», not «no effect»**.
9. **Disclosure (A1).** Before registration the executor has read: the money of every lot of `r3-ph0` in both months for the cells of the count (`money-{A,B}.csv`: FC, PF, QF, the reference rows; the lot rows of FC `s = 1`), and the critic's lot tables (the nested shares of `FC-w30-q50-s1`). FS2 is FC with `W` 29 for 30, so its `s = 1` cells are seen on this part in both months and the month-B pick of FS2 is not blind; FS1 = FC minus the own minute (the count's FC is an upper bound in kind of FS1 and its `$` are seen). The run reads **the same lots** as the count: it is a recomputation of the lot-level figures with the correct unit and the nested controls, not a new sample. (R2) The count's `ref-flattrue-w{15,30}` have 0 unflagged fills in both months, so FC = `k1` ∧ `S_W ≥ 1` exactly on known coins; hence FS2-w15-q50 = FC-w15-q50-s1 (ratio A 2.46, B 0.27: split, known), FS2-w29-q50 ≈ FC-w30-q50-s1 (ratio A 1.57, B 1.24: up in both months, known), FS1-w29-q50 ⊂ FC-w30-q50-s1. **No FS1 / FS2 label of this part is evidence beyond the count**; only FS3 and the nested z are new. The confirming read is on lots the count did not read (the other parts or phases, if their stored `ctrl-live` lots exist; not checked).
10. **Source-fail coins.** The registered reading applies `source-fail.txt` (the 25 coins; EK5 (c) of v8): their price features are unknown. The run is repeated without the list as a **sensitivity** (the reading of the count); it is printed, it labels nothing.
11. The coordinator states no verdict from the labels: they go to the critic first («моё рассуждение, не вердикт»).

## 6. Checks before a label is read (v2)

* **Done in code, with the feature (tests in `regimeg_tests.rs`, `regime_tests.rs`):** bar 0 is excluded (a tape with a spike only in the newest minute gives `Sx = 0`, `S = 1`); at a minute boundary `Sx_W(i)` equals the bar-based `S_W(i − 1)` (three boundaries, four windows; the one record test `a_record_never_changes_when_the_prints_after_g_change` covers every field `Sx` reads); `W = 0` and `W > 29` are unknown, not computed; the verdicts of the new kinds with the unknown rule; the grid (20 cells); the verdict file; the source-fail list blinds only the price features.
* **E1** (causality of the bar features on a store cut at the gate minute): `--e1 50` in the gate, as v6.
* **Per-fill verdicts (F6):** the gate writes `<part>/verdict-<cell>.txt`, one char per base fill in the base file's order: `K` kept (every conjunct known and true: **flagged**), `R` refused, `U` unknown (kept). `fsrun` joins the base fills to the stored lots on (`sym`, `t_in`, `level`), stops if the sets differ or a key repeats, and stops if a position's lots do not sum to its episode `$` (5e-3).
* **EK4 / EK2 (A5)** — status in `README-run.md`: EK2 (chunked = continuous) has a unit test on a synthetic tape (v6) and no real-coin check; EK4 (the stored centre is the base's) is not checked on real coins. Until they run, **every FS1 / FS2 label carries «EK4 / EK2 open»**; FS3 does not read the centre.
* **A5 store path:** the gate reads `--k42 /data/bars/k42 --g42 /data/bars/k42`; the md5 of the binary, the sha256 of the base fills files and the list of `g42` files are in `run.txt`.
* **N2 input identity:** the gate writes `<part>/fills.sha256` (sha256 of the fills file it read); `fsrun` recomputes it for the file given on its command line and stops if they differ (a copy with the same keys in another order would pass the join and shift the verdicts).
* **No walk, so no E0 / E3**: the lots are the stored `ctrl-live` lots; the join check above takes the place of E0.

## 7. Cost

Measured (the count, srv): gate 7.2 s (A, 18 cells) + 6.3 s (B) = 13.5 s. This run: one gate per month for 20 cells (the flags are computed once per part and reused by every cell and by `fsrun`) + `fsrun` (reads 20 verdict files per month, 20 000 draws × 3 nulls × 20 cells; ≈ 1 s, модель); with the sensitivity run without the list ≈ 2 × the base. Under `flock /data/p42-engine.lock`, `systemd-run`, `MemoryMax 40G`. The measured wall goes to `run.txt`.

New code (Rust, В-339): `Feat::Sx`, `Kind::{Fs1, Fs2, Fs3, Spx, Sp}`, `centre_window`, `GRID_FS`, `--grid fs`, the generalised source-fail rule (price features only), `verdict-<cell>.txt` (`regime.rs`, `regimeg.rs`, `regime_run.rs`); `src/wickfit/regimefs.rs` (`alpha-wickfit fsrun`) with `regimefs_tests.rs`. A verifier reads the diff before a label is used.

## 8. The descriptive count on the stored positions (v1, done; the rule was fixed BEFORE the $ were read)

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

## 9. Weaknesses named before the run

1. **Unconditional thresholds** (v8 § 11 (4)): the coin's quantile is over every minute of the fit days, and fills sit in fast minutes, so «flat at q 0.50» may select few fills; the flagged count is printed per cell and part.
2. **Rarity and power.** The flagged set is 0.08 – 9 % of the fills in the price form and 1.4 – 5.5 % of the lots in the centre form (count); at 20 – 70 lots a part the bar sees only large effects (§ 5.8).
3. **Own-wick residue.** `Sx` removes the fill's own minute, not the burst around it: a wick that began two minutes before `g` still counts.
4. **The spike measure is price bars** (`TR >= 5 N` of g-anchored minutes); the Kalman-native measure (the path `Σ|D|`) is not in the stored record.
5. **SIZE-UP is first order (модель)**: no queue, capital or margin effect; `m = 2` only.
6. **Seen data, one part per month, the same lots as the count**; the split, the bars and the nested controls are the only protection against best-of-8.
7. **Our reading of «ровно»** is the flat centre; the owner may mean quiet bars (QF) or a flat price (FS3 and the count's PF): FS3 and the count cover both.
8. **`W = 29` pairs with the centre window 30** (the stored windows); FS2 at `W = 29` is FC with `W` 29 for 30 (seen on this part, § 5.9).
9. **«ровно» is the endpoint drift** (A4): `Yk = |ln(c_g / c_{g−60W})| / (N √W)`; a centre that rose and came back reads flat. A path measure (an efficiency of the centre) is the alternative; not built.
10. **EK4 / EK2 open** (§ 6): the stored centre is the base's by construction and by the synthetic test, not by a real-coin check.

## 10. Next

1. The code, the tests on srv, a verifier reads the diff.
2. Registration (`chron.py psec add --prereg`, before any `$` of a new cell is loaded).
3. The run (§ 7), `README-run.md`, a Chronicle entry with a label per § 5.4 (a direction), the critic reads the result.
4. If a cell reads `above` (a `sign-up` alone is only a pointer, R1): the other seven parts per month and the base `r2` (the choice-level bars, V1 possible), the walker check of the size-up, EK4 / EK2.
