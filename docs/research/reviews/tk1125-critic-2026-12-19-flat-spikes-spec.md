# TK-1125 critic: «flat with spikes» spec v1 and the descriptive count (19.12.2026)

Read: branch `t3/tk1125-flat-spikes-spec` @ bd52b8e00 (spec in 44800740c): `kb/task/TK-1125/flat-spikes/SPEC.md`, `README.md`, `count-cells.tsv`, `count/*.csv`, `count/run.txt`, `tools/p42/tk1125/flat_spikes_count.py`, card `kb/task/TK-1125.md`, decision `kb/decision/В-346.md`; context: `kb/task/TK-1125/trend-filter/SPEC-v8.md` (§ 3a, § 7) and `src/wickfit/regimeg_tests.rs` on master. Nothing was run; every number below is arithmetic on the committed CSVs (lot rows of `money-{A,B}.csv`) or a model, labelled.

Owner words: «я вроде говорил что если идёт ровно и даёт пики это наше» (В-343, recorded in В-346) · «как накидаешь пусть критик посмотрит на то как выглядит спека и на новые все штуки проверит».

**Verdict: FIX** (F1 – F6 before registration; A1 – A5 are text / plan amendments; P1 – P5 hold).

## Summary lines

* **Scope vs owner words:** «это наше» reads «this regime is ours» → trade there, more there (SIZE-UP); «only there» (KEEP) is our extension, and the count already shows it cannot pass the spec's own money rule (F3). The centre form is a defensible reading of «идёт ровно» (a flat that wicks do not move); «пики» as `TR ≥ 5 N` bars is defensible, but the count shows the spikes half carries the lift on this part, not the flat half (F2).
* **Speed first:** the run is ≈ 3 – 4 min (модель) and cheap; the lever is not run time but code: the z of KEEP = the z of SIZE-UP = the z of Σ$(flagged lots) against random lot subsets, and in `ctrl-live` the lot $ are independent (stored equality 0.00 $ on 902 coin-parts), so the z, R1 and R4 can be read on the stored lot $ with per-fill verdicts, without the 256 cell-walks or `--grid fs` in the walk / null tools (A3). Step 0 on all 16 parts: gate 6.3 – 7.2 s a part (измерено) → ≈ 2 min (модель).
* **False positive:** the README's headline unit (positions with every lot flagged) and its «what works: the centre as the flat measure» would read as a regime finding; at the lot level (the unit both rules act on) the $ share beats the lot share in 4 of 8 centre-form readings, not 7 of 8, and inside the spikes-only set the centre-flat condition picks lots with a smaller $ share than their count share in both months (F1, F2).
* **False negative:** at these counts the best-of-16 bar sees only a flagged-lot sum ≥ ≈ 2.3× (A) / ≈ 2.8× (B) its random share on one part (A2, модель); a «no» from the run is «under the bar», not «no effect». KEEP is dead by arithmetic (F3), so a KEEP «no» says nothing about SIZE-UP. The centre-flat-only lift itself (A `ref-flat-w15-q50`: 41.87 % of lots, 60.23 % of $; B 45.04 % / 53.79 %) was tested in v6 only as a refusal (K1), never as a size-up — an untested side this spec does not name.

## FIX

**F1. The unit: lots, not «all flagged» positions.** Both rules act on fills (KEEP refuses fills, SIZE-UP doubles flagged lots; first order Δ$ = (m − 1) Σ$(flagged lots), SPEC § 4). The README headline reads positions whose every lot is flagged, which drops the flagged lots of mixed positions (B `FC-w30-q50-s1` «some»: 12 positions, −252.09 $). Lot rows of `money-{A,B}.csv`, centre form `s = 1` (lots flagged, % of lots, $, % of month $):

| cell | A lots | A % lots | A $ | A % $ | B lots | B % lots | B $ | B % $ |
|---|---|---|---|---|---|---|---|---|
| `FC-w15-q30-s1` | 19 | 1.40 | 35.05 | 1.38 | 16 | 1.44 | −49.33 | −3.08 |
| `FC-w15-q50-s1` | 51 | 3.75 | 233.46 | 9.22 | 38 | 3.43 | 14.91 | 0.93 |
| `FC-w30-q30-s1` | 38 | 2.80 | 196.19 | 7.75 | 24 | 2.17 | −36.23 | −2.26 |
| `FC-w30-q50-s1` | 74 | 5.45 | 216.47 | 8.55 | 50 | 4.51 | 89.32 | 5.57 |

$ share above lot share: A 3 of 4, B 1 of 4 = **4 of 8** (the README: 7 of 8, at the position level). The README «Next» line (size-up «+272.57 $ in A at m = 2») uses the position «all» $; the first-order size-up is **+216.47 $ (A) / +89.32 $ (B)**. Fix: the headline, the 7-of-8 sentence and «Next» on the lot unit; the position tables stay as a second view.

**F2. Nested controls: FS1 must beat both of its halves, not only random fills.** A flagged set of the centre form is a subset of the centre-flat-only set and of the spikes-only set (the script: flagged needs unknown = 0 in both components, so it is inside each reference's flagged set). Lot rows, ratio = % of $ / % of lots:

| set | A | B |
|---|---|---|
| spikes only `ref-spike-w30-s1` | 33.15 / 19.72 = 1.68 | 38.78 / 22.92 = 1.69 |
| flat and spikes `FC-w30-q50-s1` | 8.55 / 5.45 = 1.57 | 5.57 / 4.51 = 1.24 |
| FC inside the spikes-only set | 74 of 268 lots (27.6 %), 216.47 of 839.23 $ (25.8 %) | 50 of 254 (19.7 %), 89.32 of 621.48 $ (14.4 %) |
| FC inside centre-flat `ref-flat-w30-q50` | 74 of 636 (11.6 %), 216.47 of 1 228.24 $ (17.6 %) | 50 of 527 (9.5 %), 89.32 of 715.22 $ (12.5 %) |

On this part «ровно» adds nothing over «пики» (the flat condition lowers the share inside the spike set in both months); «пики» adds over «ровно». Caveat that changes the size, not the sign: the spikes-only set has more unclear lots (A 152 vs 65), so the two sets are not on the same known coins. R1 over all fills cannot separate FS1 from its halves, and the twin rule (J ≥ 0.8) does not catch a small nested subset. Fix in the prereg: for every FS cell the z of Σ$(F) against random `n_F`-subsets **drawn inside each half** (the K1-kept set and the spikes-only kept set, same part), printed beside R1 / R4, and V1 needs the cell above the conditional bars too; the two halves printed as reference rows with the same z.

**F3. KEEP is decided by arithmetic.** Addition 1 (§ 5) requires KEEP money > 0, i.e. Σ$(unflagged) < 0. On `r3-ph0` the unflagged lots hold A +1 906 … +2 383 $, B +1 386 … +1 687 $ in every `s = 1` cell read (FC 4, PF-w30, QF-w30): at `FC-w30-q50-s1` +2 087.52 $ (82.45 % of month A) and +1 548.75 $ (96.64 % of B). KEEP cannot read V1 unless the other 15 parts differ by thousands of $. Fix: write the expectation into the prereg and make KEEP a descriptive money line (its cost in $ and % per month), not a labelled rule; SIZE-UP is the rule (it is also the owner's «наше», Scope line).

**F4. The «thin» cut-off is on the wrong unit.** § 5.3: < 100 flagged fills pooled over the 8 parts of a month. v8 § 7: the 8 parts are not 8 samples (r2 / r3 of one phase can be identical). The z is read per choice; per choice the count shows 19 – 74 flagged lots (A) and 16 – 50 (B) at `s = 1`, so a cell can pass «100 pooled» while every choice holds 15 – 25 lots. Fix: the cut-off per choice (flagged lots of the choice's part), or on distinct `(sym, t_in, level)` across the month's parts; state before registering that by this count the FS1 cells are thin per choice at 100.

**F5. Half of the grid is empty by the count.** Flagged lots per part at `s = 3`: FC 0 – 5 (A), 1 – 2 (B); PF 2 – 3 / 1 – 3; QF 2 – 6 / 3 – 8. `Sx` removes the newest minute, so FS1 / FS3 flag at most these. 8 of 16 cells (FS1 4, FS2 2, FS3 2) cannot be read, yet they set T = 16 for the best-of bar. Fix: drop `s = 3` (or replace it by `s = 2`, kept only if its counts-stage flagged lots per part, no $, pass F4) and recompute T and the 197-bar count. Decided from the counts stage (no $ needed), named as a change after the count.

**F6. Per-fill verdicts.** The gate files have no per-fill verdict byte, so a coin with ≥ 1 unknown makes every kept fill of it «unclear»: at `FC-w30-q50-s1` A 65 unclear lots against 74 flagged, the all-flagged position $ bounded 272.57 … 380.02 $. SIZE-UP needs to know which lots to double and F2 needs exact subsets. Fix: the gate writes the per-fill verdict (flagged / refused / unknown) for every cell; new code, a verifier reads it.

## AMEND

**A1. Disclosure for the prereg.** The FC $ of `r3-ph0` (1 of 8 parts) of both months are now read. FS2 is FC with W 29 for 30: its `s = 1` cells are seen on that part in both months, so the month-B pick of FS2 is not blind; FS1 = FC minus the own minute (an upper bound in kind is seen). Write this into the prereg beside the § 1 disclosure.

**A2. The bar the count can reach (модель; the inputs are measured sums).** A floor of the lot spread from the 1 220 (A) / 1 052 (B) unflagged lots of `FC-w30-q50-s1` (winners 857 / +5 760.75 $, losers 363 / −3 673.22 $; B 725 / +4 340.50 $, 327 / −2 791.75 $; the spread between the two groups only): σ ≥ 7.70 $ (A), ≥ 6.72 $ (B). A random 74-lot subset of 1 359: expected 137.86 $, sd ≥ 64.4 $; a random 50-lot subset of 1 108: 72.32 $, sd ≥ 46.4 $. Observed 216.47 $ / 89.32 $ → **z ≤ 1.22 (A), ≤ 0.37 (B)** (upper bounds, since σ is a floor). The best-of-16 bar ≈ 2.73 (one-sided 5 %, independent cells; correlated cells lower it to ≈ 2.3 – 2.5, догадка). Reachable: a flagged-lot sum ≥ ≈ 314 $ in A (2.3× its random share) and ≥ ≈ 199 $ in B (2.8×) on one part — 1.45× and 2.2× what the loosest centre cell shows. The bar sees only a large effect; name it in the prereg as the detectable size.

**A3. Speed: no walks for the z.** In `ctrl-live` each lot has its own exit at the live centre and its $ does not depend on the other lots (the stored 0.00 $ equality on 902 coin-parts, SPEC § 4), so Σ$(F), R1, R4 and the F2 conditional nulls are exact on the stored lot $ with per-fill verdicts (F6). The 256 cell-walks are needed only for E0 and the KEEP descriptive line; if the stored `ctrl-live` lot $ exist for all 16 parts (not checked here), the run needs no `--grid fs` in the walk / null tools. Run step 0 (the `Sx` counts, no $) on all 16 parts before writing anything else.

**A4. «ровно» is the endpoint drift.** `Yk_W = |ln(c_g / c_{g−60W})| / (N √W)`: a centre that rose and came back reads flat. Name it as a weakness (a path measure, an ER of the centre, is the alternative); not blocking.

**A5. EK4 / EK2 and the store path.** EK4 (stored `c` = the base's centre) and EK2 (chunked = continuous) stay open and are required before FS1 / FS2 are read. The count ran with `--g42 /data/bars/k42` (the same directory as `--k42`); C0 «entered 0» in 16 of 16 cell-months is consistent with the v6 store, but write the g42 path and its md5 in `run.txt`.

## PASS

**P1. Look-ahead: none found.** The record of a fill reads prints `t < g`; `regimeg_tests.rs::a_record_never_changes_when_the_prints_after_g_change` checks the closes, true ranges AND the centres (`kc`) for instants inside a second (30 000 777) against wild later prints, a tape cut at `g` and a print at `g`; the centre is the last grid second with `u_s ≤ g`; `N` from completed bars; thresholds from the 60 fit days before the month. Causal by test on a synthetic tape; that the real store's centre is the base's is EK4 (A5).

**P2. The join key `(sym, t_in, level)` is right.** Rungs filled at one print share `g`, so they share every verdict; the key only fixes the matching. Uniqueness is checked in both files and the sets are equal (1 359 / 1 108); the level is rounded to 10 significant digits, and a collision would stop the script.

**P3. The rule came before the money.** § 8 and the script are in 44800740c; in both script versions the duplicate-key stop comes before any `usd` is summed, so the first stopped run printed no $. The § 5 reading rule of the run is written before the count's money; the § 1 disclosure (price-form $ read) is present.

**P4. The count adds up.** A `FC-w30-q50-s1`: 74 + 1 220 + 65 = 1 359 lots, 36 + 6 + 689 + 28 = 759 positions; B 50 + 1 052 + 6 = 1 108, 20 + 12 + 598 + 3 = 633; the episode-sum stop (5e-3) and `kept = fills − refused` pass.

**P5. The price-form correction holds (измерено).** C0: the stored C8s kept sets shrink when the 25 source-fail coins are read (`c8-w30-q50-s1` A 214 → 56, B 338 → 26; entered 0): the v6 C8s / C8qs V0 was mostly about those coins, as § 1 says.

## Development paths (a direction, not a closure)

* Best working variant: SIZE-UP on the spikes condition with the centre flat as the tested addition (F2), lot unit, per-fill verdicts, the z on stored lot $ (A3).
* The one caveat that changes the decision: at 50 – 74 flagged lots a part the bar sees only ≥ 2.3× effects (A2); a «no» is under the bar.
* Next: step 0 counts on 16 parts (no $) → fix F1 – F6 in the spec → prereg → run; add the centre-flat-only size-up as a reference (False negative line).
