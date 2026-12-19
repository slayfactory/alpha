# TK-1125 critic: trend filter spec v8 (fourth reading) — FIX (the rules are almost closed; four tools and three rule gaps remain before `psec add --prereg`)

Read: `git diff 77bd0ed5d 23d537704` (the executor's own change is 880388326; the rest is master and earlier records): `kb/task/TK-1125/trend-filter/SPEC-v8.md` (line numbers below are of 23d537704), `src/wickfit/regime_run.rs` (`ebar`, `emiss`, `write_e5_e7`), `src/wickfit/regime_tests.rs` (`the_tick_gate_reads_the_record_of_the_instant_and_counts_a_missing_one_spec_v8`), `src/wickfit/regime.rs` (`GRID`, `GRID_V6`), `src/bin/alpha-wickfit.rs` l. 84, `kb/task/TK-1125.md` l. 883 – 891; the consumers of `grid()` in `src/wickwalk/` (`git grep`). On srv, `ls` only: `/data/tk1125/trend-filter/regime-{A,B}/<part>/` hold 108 `fills-*.tsv` each (2 of the 16 parts looked at: `A-r3-ph0`, `B-r2-ph0`), so the E8b input exists. Previous reading: `tk1125-critic-2026-12-19-trend-filter-spec-v7b.md` (5dd22074d).

Owner words: «Минутная свеча запаздывает? У тебя ж тики есть» · «Нужно посчитать минутное, 5 минутное, 15 минутное, 30 минутное тоже» · «Добавь 2 фильтра по калману тоже виесте с этим» · «как накидаешь пусть критик посмотрит на то как выглядит спека и на новые все штуки проверит».

**Scope vs owner words:** met. The 1 / 5 / 15 / 30 windows all stay in the grid: the 26 twin candidates are marked, not dropped, so «минутное, 5 минутное, 15 минутное, 30 минутное» is computed in full. Exactly two Kalman concepts (K1, K2: 42 cells). The tick read is unchanged from v7b (no look-ahead found there). «новые все штуки» = `missing.csv`, `ebar.csv` and the new test, all read below. Nothing was added beyond his words. The `ebar.csv` column carries no label, and it is a check, not a second grid.

**Speed first:** nothing was run for this reading, only two `ls` on srv. The spec's run cost is 16.5 – 19.5 min (модель from the measured 1.98 cell-walks/s), one unit under the engine lock. The `kstore` build is still «не посчитано», with the lever named: one coin first, then × 62 / threads. The new tools cost seconds (модель): `twins` reads 87 + 94 small fills files × 16 parts, and `regimechoice` handles 87 × 8 × 500 numbers per control.

**False positive:** n/a — a protocol before a run, so there are no variants yet. The open FP paths are named in § 2: the twin unit is undefined, and a twin pick can pass step 6.
**False negative:** n/a — no result yet. The open FN path: an empty minute is `NaN` in the g-bars, so on quiet coins the W 15 / 30 price cells go silent (kept). It is now counted (`missing.csv`, EK5 (c)), not hidden.

## 1. The open items of v7b

| # | status | rests on | kind |
|---|---|---|---|
| N2 twins for every v6 cell, any `W`, same family | **partly** | SPEC l. 125 (step 4: «any v6 cell, price or K … same concept family at ANY `W`») and l. 134 (E8b over every v6 cell): the scope is closed. Open (§ 2): the Jaccard unit and the month rule are undefined, the treatment of a twin pick in 6a is implicit, and the candidate list of l. 103 (e) contradicts note (b). `alpha-wickfit twins` is not written. | compute-affecting (the tool and its rule) + text (the list) |
| N4 best-of-8 | **closed** | SPEC l. 127 (8 picks, named one per concept, best-of-8); l. 134 E4 «8 picks»; § 10 R3 / R3b / E4 rows rescaled (128 cell-parts). No «≤ 10» left (grep 0). | text-only |
| N5 CLI help | **closed** | `src/bin/alpha-wickfit.rs` l. 84: «`v6` (87 cells, spec v8)». | text-only |
| N6 EK2 `sd` absolute | **closed** | SPEC l. 137: `|Δ sd| ≤ 1e-9 · n` per bar. | text-only |
| N7 EK5 (c) pass bar, empty minute | **partly** | SPEC l. 138 (c): a pass bar of ≥ 99 % equal closes, ≤ 1 % known/unknown mismatch, «source mismatch» → price cells «not read»; empty minute = `NaN`, `m42` as is. Open: (a) only closes are compared, while v7 also compared highs / lows, and the true ranges (`regimeg.rs` l. 9, `max(h − l, …)`) feed `V`, `Qt` and the scale, so h / l must be in the check; (b) «not read» is not wired. If it only drops labels, the coin's refusals are already in the walks and nulls of the cell. It must feed the GATE: a failing coin's price verdicts → unknown (kept, counted in `missing.csv`); (c) the carry-forward fix «after the critic reads the count» is a human fork. Allowed only before the gate (no outcome seen), and better made mechanical now; (d) the EK5 (c) code does not exist (`git grep "source mismatch"` 0 hits). | compute-affecting |
| N8 missing-record counter | **closed** | `regime_run.rs` `emiss` per (part, cell): `no_record` = `rec_sel.is_none()`, `unknown_verdict` = `unknown(gbyte(..))`, so no_record ⊂ unknown, which is correct; written to `missing.csv` in tick mode; the test asserts `p0,c1-w30-q90,3,1,1` (3 fills, 1 without a record, kept). The card l. 891 says `test regime` 58 passed, clippy and fmt clean (измерено by the executor; not rerun). | compute-affecting (applied) |
| N1 extra: `ebar.csv` | **applied** | `regime_run.rs`: `rb = refused(byte_at(ix))` is the completed-minute bar verdict, beside `rs`, the tick verdict of the same reading (print or `--dec`). The test checks only that the file exists, not its numbers. That is acceptable for a check column with no label. | — |

Text nit: SPEC l. 1 / l. 3 say «v8 = v7 + the critic's second reading N1 – N6», but v8 also applies N7 / N8 of the third reading. Say «N1 – N8».

## 2. The twin cells: inflation and what is fixed

* **The best-of-8 count is not inflated.** There are 8 picks, one per concept, with or without twins. A twin can take a concept's slot only by having the best month-B `z`. Then the slot is spent on a re-reading: this costs power, not trials.
* **R1 / R4 are not inflated.** Each `z` is taken against the cell's own 500 draws. The twins are inside the max of the 87-bar (and the v5 originals inside the 181-bar). A near-duplicate in a max raises the bar slightly, which is conservative.
* **Where twins can inflate, and the spec does not yet close it:**
  1. **A twin pick that passes step 6.** 6a (l. 128) says «a twin of v5 … is a re-reading (step 4)». It does not say what a pick reads when it is a twin and passes. Fix the text: such a pick reads «re-reading of v5 `<cell>`», never Final `V1`. The slot is not refilled, so best-of-8 stays 8.
  2. **Neighbour support.** «isolated» (l. 125) counts any `V1` neighbour. A twin `V1` must not count as support, or a re-read v5 effect makes its neighbours look like a cluster.
  3. **The tally.** Every count of `V1` cells in the README and Chronicle shows twins separately («N new, M re-readings»).
* **The rule is not fully fixed before the run (compute-affecting; it must be written before `twins` is coded):**
  1. **Unit.** Use the union over the 8 parts of the month, with the fill key (part label, `sym`, `t_in`). Per part is the alternative, but it would need a further rule over parts.
  2. **Month.** Twin when J ≥ 0.8 in EITHER month (conservative). The spec's «in the same month» does not say which.
  3. **Empty sets.** If either set is empty, the pair is not a twin, and it is printed as empty.
  4. **The pick is twin-blind.** The month-B pick (step 6) takes every non-degenerate cell. The twin mark is applied after, by the rule above. The mark uses no money, so applying it to the pick is not outcome-informed.
* **Candidate list (text-only).** l. 103 (e) says that «the other 61 are not candidates». Yet note (b) on the same line calls K1 at `W` 60 / 120 / 240 «the centre-based twin of C1's price cells». Those 18 K cells (K1 9, K2 9) are the most likely twins. C8s / C8qs at 30 are said to be against v5 C8 / C8q «at 30 / 60», but v5 has C8 / C8q only at 120 / 240 (`regime.rs` `GRID`). C1s at 15 and C3s at 15 sit next to v5 C1 / C3 at 30 and are not listed. E8b covers all 87 anyway, so only the sentence is wrong. Either list 44 candidates or drop the list and keep «E8b decides for all 87». Also add v5 C7 / C7c to the C8 family (note (a) calls them subsets of the C8 plane).

## 3. The tools still to write: what each must do so the run is mechanical

There are four, not three: the EK5 (c) source check is also unwritten (N7 (d)).

**(A) `alpha-wickfit twins` (E8b), Rust.**
* **Inputs:** the v6 gate's `<part>/fills-<cell>.tsv` and the v5 `/data/tk1125/trend-filter/regime-<M>/<part>/fills-<cell>.tsv` (`regime-A`, `regime-B`, not `regime-dec-*` or `-r3*`).
* **Base check:** per part, assert the same base fill set in both runs (key (`sym`, `t_in`), counts equal; bail otherwise, since E0 says the base is the same).
* **Refused sets:** refused = part fills − kept fills, keyed as in § 2 rule 1.
* **Pairs:** for each v6 cell, each month and each v5 cell of its family at any `W` (family map l. 103, + C7 / C7c for C8s / C8qs), print `twins.csv`: v6 cell, month, v5 cell, |A|, |B|, |A∩B|, J.
* **Flags:** per v6 cell, `twin_of` = the v5 cell with max J when J ≥ 0.8 in either month, plus `empty` flags.
* **Test:** a synthetic pair with a known J, and a mismatched base that bails.

**(B) The grid parameter of `regimelabels`, `regimer4` AND `regimer4pair`.** `regimer4pair` (A3) is the per-choice engine, and it also iterates `grid()` (`regimer4pair.rs` l. 86).
* **Grid:** `--grid v5|v6` (or `--cells` file) selects the cell list everywhere: the files read, N in the best-of bar (87), and neighbours.
* **Neighbours:** within the v6 grid only, one step in one of (`w`, `q1`, `q2`, `s`), as `regimelabels` defines it. Cross-grid neighbours are the twin rule's job.
* **Missing files:** every cell of the grid must have `obs` plus `draws-<cell>-r1` / `-r4`. A missing file bails, never a silent skip.
* **Secondary bar:** `--with-v5 DIR` pools the 94 v5 draws for the 181-bar under the same `PERM_SEED`. If any v5 file is missing, it takes the written fallback: no bar, and every `V1` reads «181-bar not checked».
* **Test:** the v5 output is byte-identical with `--grid v5`, the default.

**(C) `regimechoice`, Rust (on `regimer4pair`, not a new engine).** It implements § 7 steps 1 – 6a exactly. The open choices are fixed here, and the executor writes them into the spec before registration:
* **`z` per choice:** `m̃_{c,h}` is pooled over the two parts of `h`, draw `d` of A plus draw `d` of B. `z` per R1 / R4.
* **Bar:** p95 over `d` of the max over the NON-DEGENERATE cells of `z(π_c(d))`. A cell is degenerate in either month (from `ties.csv` / `wall.txt` of both gates) → out of the max, the labels and the picks.
* **Distinct choices:** merged when both parts have equal refused count and money to 1e-6 pp. `k` per cell.
* **Labels:** «75 % of `k`» = at least ⌈0.75 k⌉ choices (`k` = 4 → 3, 5 → 4, 8 → 6). With that, V1 / VC / V0 / VU / empty are as l. 125. VC uses the p5 of the min over the non-degenerate cells, per choice, R4.
* **Step 6, the pick:** the single-month `z^{B,R}_{c,h}` = the `z` of the B part of `h` against its own draws, not the pooled one. Distinct choices for the median are counted on the B parts alone. The pick = argmax of min over R of the median. Ties go by cell name order. Only non-degenerate cells, twins included (§ 2 rule 4).
* **Step 6, month A:** the best-of-8 bar per choice from the 8 picks' A-part `z` (same permutation construction), plus A's money sign = B's.
* **Suffixes and final labels:** the suffixes are as l. 125, with the twin from `twins.csv`, and twins are not support for «isolated». The 6a final labels include «re-reading of v5 `<cell>`» for a twin pick.
* **Episodes:** reuse `regimeepisodes`, which exists.
* **Output:** per-cell counts by month and part (refused, share, coins up / down / mixed, episodes on K coins), and no average.
* **Tests:** a planted cell above the bar in 6 of 8 choices → V1. The same cell made degenerate → no label and out of the max. A twin pick → «re-reading».

**(D) The EK5 (c) source check, Rust, run after `kstore` and BEFORE the gate.**
* **Comparison:** per coin, over the minute boundaries of the fit days and both months, the g-bar close, high and low against `m42`, to 1e-9 relative, and the known/unknown mismatch count.
* **Output:** `source.csv`, plus a list of failing coins.
* **Gate:** the gate reads that list (`--price-unknown-syms`). For those coins every PRICE cell verdict is unknown (kept, counted in `missing.csv`), and the K cells are untouched.
* **Carry-forward:** either write now «no carry-forward in the registered run; carry-forward is a named variant» (recommended, mechanical), or keep the critic step, which must then happen before the gate is started.

With (A) – (D) written and their tests passing, the run from gate to labels has no human choice left except the named, pre-gate EK5 (c) step.

## Verdict: FIX

* **Closed:** N4, N5, N6, N8, and N1's `ebar.csv`. The new code is correct as read, and its test asserts the missing-record count.
* **Partly closed:**
  * N2: the scope is closed; the unit, the month and the pick rule are open (§ 2), and the candidate sentence is text.
  * N7: closes only, «not read» not wired into the gate, and the source check not written (§ 3 D).
* **Before `psec add --prereg`:** write the § 2 rules and the § 3 (C) fixed choices into the spec (text). Then code (A) – (D) with tests; this is compute-affecting and cheap.
* **No fifth full reading:** a verifier on the diff can check that the rules are applied and the four tools match § 3.

## Development

* **What works:** the tick gate (no look-ahead, v7b) and the missing-record counter. Every unknown is now counted, not silent, and the twin scope covers every window the owner named while keeping them all.
* **Why:** the bar is conservative (best-of-87, both controls, the choice unit). That makes a «V1» hard to get by chance, and the twin mark keeps a re-read v5 effect from being counted as new.
* **Next variants, named, not built:**
  * the carry-forward g-bars on quiet coins as a second reading of the W 15 / 30 price cells;
  * the `ebar.csv` difference as a direct measure of what the 0 – 60 s lag cost per cell (the owner's question, answered by count);
  * a direction-aware K1 (with-trend refusals only);
  * the divergence KEEP set (price moves, centre does not).
* **Outsider kept alive:** v5 `c4-w240-y90-e50`, the one v5 cell near the bar. Its K twins at 15 / 30 are the cheapest test of whether the centre reads the same effect sooner.
