# TK-1125 critic, second reading: «flat with spikes» spec v2, its reading rule and the gate / fsrun code (19.12.2026)

Read: branch `t3/tk1125-flat-spikes-run` @ 72d993563: `kb/task/TK-1125/flat-spikes/SPEC.md` (v2), `README.md`, `count/run.txt`, the diff against master of `src/wickfit/regime.rs`, `regimeg.rs`, `regime_run.rs`, `regimefs.rs` (`alpha-wickfit fsrun`), `regimefs_tests.rs` (test names), `src/bin/alpha-wickfit.rs` (fsrun args); the first record `docs/research/reviews/tk1125-critic-2026-12-19-flat-spikes-spec.md`. Nothing was run; the numbers below are arithmetic on the first record's lot tables (measured sums) or a model, labelled.

Owner words: «я вроде говорил что если идёт ровно и даёт пики это наше» (В-343, recorded in В-346).

**Verdict: FIX** — R1, R2 (the reading rule) before the prereg text is final; R3, R4, N1, N2, T1 are amendments. The gate code needs no change; the fsrun numbers (z, nested z, p, LOO, size-up, KEEP lines) are computed as the spec says. **Changes the run:** N1 (the nested-z pool), N2 (one input check). **Changes only the reading:** R1 – R4, T1.

## Summary lines

* **Scope vs owner words:** «это наше» → «more there» = SIZE-UP as the rule, KEEP descriptive: v2 follows it. The spec's own thesis line («up in both months») is weaker than the owner's sentence needs: it is a sign, and on this part it is mostly the count's sign recomputed (R1, R2).
* **Speed first:** the run is seconds (gate 13.5 s for both months measured on the count; fsrun ≈ 1 s, модель); no speed lever is needed. The faster route to an answer that is not a re-read is unseen lots (other parts / phases, if their stored `ctrl-live` lots exist — not checked), not more cells on `r3-ph0`.
* **False positive:** the labels file will print «up in both months» for at least one cell with high probability under the null (≈ 0.4 – 0.9, модель, R1), and for FS2-w29-q50 and the FS1 / FS2 picks the sign is already known from the count (FC-w30-q50-s1: $ / lot share 1.57 A, 1.24 B; R2). Quoting that line as «the thesis holds» would be a false positive.
* **False negative:** `above` needs z ≥ 2.49 against all lots AND against both halves; on the seen part the centre-flat condition lowers the $ share inside the spike set (A 25.8 % of $ on 27.6 % of lots, B 14.4 % on 19.7 %), so a real effect of «пики» alone reads `down` / `up` on every flag cell. The spikes-only halves (`spx`, `sp`; ratio 1.68 A / 1.69 B for `ref-spike-w30-s1` in the count) are printed with their z but carry no label and are not in T: a size-up on «пики» alone is an untested side, named, not tested.

## 1. F1 – F6, A1 – A5: closed?

| item | status | where / what is left |
|---|---|---|
| F1 lot unit | **closed in the spec and code**; open in the count README | spec § 4, fsrun works on lots. `README.md` is unchanged since 2d1a0fb91: the headline is still the position unit (36 of 759, +272.57 $) and «7 of the 8» (T1) |
| F2 nested controls | **closed** (N1 is a refinement) | `halves_of`: FS1 → `k1-w{cw}-q`, `spx`; FS2 → `k1`, `sp`; FS3 → `c7`, `spx`; the run stops if a flagged lot is not `K` in its half (test `the_nested_control_stops_…`) |
| F3 KEEP | **closed** | spec § 4: descriptive line, expectation written; fsrun prints both KEEP lines in $ and % |
| F4 thin | **closed** | spec § 5.4: every cell thin at 100 per choice, V1 cannot be read; floor 10 lots (`MIN_LOTS`) |
| F5 empty cells | **closed** | `s = 3` dropped, 8 flag cells, T = 8, bar 2.49 (checked: Φ⁻¹(0.95^(1/8)) = 2.49, best-of-3 2.12) |
| F6 per-fill verdicts | **closed** (N2 is a guard) | `regime_run.rs` writes `verdict-<cell>.txt`, one `K` / `R` / `U` per base row in the base file's order |
| A1 disclosure | **closed** | § 5.9 (it names that the run reads the same lots as the count; R2 draws the consequence for the labels) |
| A2 reachable bar | **closed**, one number stale (T1) | § 5.8 keeps the 2.3× / 2.8× of the best-of-16 bar 2.73; at T = 8 (2.49) the floors are ≈ 2.2× (A, 298 $ on 74 lots) / ≈ 2.6× (B, 188 $ on 50 lots), модель |
| A3 no walks | **closed** | fsrun reads the stored lot `$`; join + episode-sum stops |
| A4 endpoint drift | **closed** | § 9.9 |
| A5 EK4 / EK2, g42 | **closed as text** | § 6: every FS1 / FS2 label carries «EK4 / EK2 open»; the g42 path + md5 move to the run's `run.txt` (the count's `run.txt` has none) |

## 2. The reading rule: can it be fooled at these counts?

**`above` cannot be reached by noise, nor by the seen sets.** Under the null one cell-month passes z ≥ 2.49 with p ≈ 0.64 %, and also needs both nested z ≥ 2.49; over 8 cells ≤ 5 %. On the seen part the ancestors reach z ≤ 1.22 (A) / ≤ 0.37 (B) (upper bounds, σ floored), and their nested z against the spike half are negative (shares above). So `above` is conservative: it will almost surely not print, and that «no» is «under the bar» (§ 5.8).

**R1 (FIX, reading). `up` is a sign test, and the thesis column counts signs.** `up` = Σ$(F) > 0 and ratio > 1; with the month net > 0 (A 2 531.79 $, B 1 602.55 $) ratio > 1 ⟺ mean $ of F > mean $ of all lots ⟺ z > 0. Under the null P(up) ≈ 0.5 a cell-month (модель; skew of the lot $ moves it by a few points), P(up in both months) ≈ 0.25 a cell, and P(at least one of 8 cells «up in both months») ≈ 0.68 at 4 effective cells, 0.90 at 8 independent (модель; q30 ⊂ q50 and FS1 / FS2 overlap, so between). The pick line has the same weakness: the B pick read on A as `up` is ≈ 0.5 under the null. Fix: in the prereg and in `labels_csv` call it `sign up`, print the null rate beside it and the count of cells «up in both months» against its null expectation (≈ 2 of 8); the thesis is supported only by `above`; `up` is a direction to look at unseen lots, never «the thesis holds».

**R2 (FIX, reading). On this part the FS1 / FS2 labels are largely known before the run.** The count's `ref-flattrue-w{15,30}` have 0 unflagged fills in both months, so FC = `k1` ∧ `S_W ≥ 1` exactly on known coins. Hence:
* FS2-w15-q50 = FC-w15-q50-s1 (ratio A 9.22 / 3.75 = 2.46, B 0.93 / 3.43 = 0.27): **split, known**.
* FS2-w29-q50 ≈ FC-w30-q50-s1 (`S_29` vs `S_30`, same centre window): ratio 1.57 A, 1.24 B: **up in both months, known**.
* FS1-w29-q50 ⊂ FC-w30-q50-s1 (`Sx_29 ≥ 1` reads bars 1 … 29 ⊂ bars 0 … 29). Of the four FC ancestors only FC-w30-q50 has B $ > 0 with ratio > 1, so the B pick of FS1 and of FS2 is very likely the `w29-q50` cell, and its A read inherits the seen A ratio 1.57 minus the own-minute lots.

So the selection split (B pick → A read) is not blind for FS1 and FS2, and «up in both months» on these rows is the count's sign recomputed on the lot unit. Only FS3 and the nested z are new. Fix: a column `seen` in `labels.csv` / `README-run.md` (`FS2: seen`, `FS1: subset of seen FC`, `FS3: price form, PF seen at s = 1`), and the prereg states that no FS1 / FS2 label of this part is evidence beyond the count; the confirming read is on lots the count did not read (the other parts or phases, if stored).

**R3 (AMEND, reading). `above` reads the normal z only.** The Monte-Carlo p is computed (20 000 draws) but `read_cell` does not use it; at 10 – 74 lots from a skewed lot `$` the normal tail can be off. Require also `p_MC ≤ 1 − Φ(bar)` (0.0064 at T = 8, 0.017 at T = 3) for the all-lots and both nested tests. Both numbers already exist in the output.

**R4 (AMEND, reading). `one-coin` does not lower `up`.** A cell up only by its top coin (the count: FC-w15-q50-s1 B, LYNUSDT +57.52 of +59.92 $) still counts in «up in both months». Fix: `up one-coin` counts as `down` for the thesis column (the suffix stays printed).

## 3. Deviation: W = 29 paired with the centre window 30

**Acceptable.** `Sx_29` covers bars 1 … 29 = [g − 30 min, g − 1 min]; `Yk_30` = [g − 30 min, g]: the same start, the centre side includes the own minute, the spike side excludes it. The centre is the slow filter by construction (the reason the spec measures «ровно» on it), so the own wick enters the flat side only through one minute of filter motion. `centre_window` maps 15 → 15, 29 → 30 (`KWS` = 1, 5, 15, 30, …), and the halves use the same window. Two notes, no change: (a) at W = 15 the pairing is bars 1 … 15 = [g − 16, g − 1] vs [g − 15, g], a one-minute offset at the far end; (b) FS1 is not a subset of FS2 at the same W (FS1 reads bar W, FS2 does not), so «own wick» is FS1 vs FS2 with a one-bar shift at both ends, not a nested difference; name it in the README.

## 4. Does fsrun compute what the spec says?

* **Lot-sum z: correct.** `z_sum`: E = n_F · mean, Var = n_F · σ²_N · (N − n_F) / (N − 1) with σ² on divisor N — the exact finite-population variance of a without-replacement subset sum; NaN unless 0 < n_F < N. `bar(8)` = 2.49, `bar(3)` = 2.12. `mc_p`: partial Fisher–Yates from any start permutation gives a uniform n_F-subset; one-sided, (1 + ge) / (1 + draws); per-cell seed.
* **Nested controls: as the spec, one refinement (N1).** Pairs as § 5.2, subset stop, z and p against random n_F-subsets of the half's `K` lots.
* **N1 (AMEND, changes the run).** The half's pool takes every `K` lot of the half, including lots where the OTHER conjunct is `U`: in the `k1` half the 25 source-fail coins are read on the centre (`K` possible), but their spikes are unknown, so they can never be in F. The conditional null «does the second condition add inside the first» is drawn from the half's lots where the other conjunct is known (`K` or `R` in the other half). Effect only on the nested z, i.e. only on `above` (unreachable on the seen part), so low priority; fix if cheap, else name it in the README.
* **N2 (AMEND, changes the run: one check).** fsrun takes the base fills path by hand (`label:part:base:lots:eps:gate`) and maps the verdict chars by row order; a copy with the same keys in another order passes the join (set and count) and silently shifts the verdicts. Fix: the gate writes the md5 of the fills file it read into its output dir, fsrun compares it (or `run.txt` prints both md5 and the reader checks).
* **No look-ahead past the gate: none found.** `Sx(w)` reads `tr[1 ..= w]` of the g-record (prints t < g) with the NATR at `t − 60 s · (b + 1)` for bar b, the same offset `S` uses for the same bar, so `Sx_W` = `S_{W+1}` minus the bar-0 spike by construction; W ∉ 1 … 29 is unknown. Verdict FS1 / FS2 = refuse NOT(`Yk < Q` ∧ `S ≥ s`), strict `<` as K1; FS3 = C8's `flat()` ∧ `Sx`. The source-fail rule now blinds only the price features (the Kalman side is read). In fsrun the lot `$` is the outcome only; the pick is made on B (14.09 – 13.10) and read on A (14.10 – 13.11), later in time. The seen-data issue is R2, not look-ahead.

## 5. Text

**T1 (AMEND, reading).** The count README: headline, «7 of the 8» and «Next» on the lot unit (F1's README part, not done); § 5.8 multiples at T = 8: ≈ 2.2× (A) / ≈ 2.6× (B).

## Development paths (a direction, not a closure)

* Best working variant: run as coded (the numbers are right), read with R1 – R4: `above` or nothing as support; `up` only as a pointer.
* The caveat that changes the decision: on `r3-ph0` the FS1 / FS2 signs are already seen (R2); a new answer needs lots the count did not read.
* Next: check whether stored `ctrl-live` lots exist for other phases; if yes, the same fsrun with the B-picked cells fixed now; add `spx` / `sp` as a size-up reference with the same rule (the untested «пики alone» side).
