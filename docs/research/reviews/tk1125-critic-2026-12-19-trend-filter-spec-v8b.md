# TK-1125 critic: trend filter spec v8b (fifth reading, short) — AMEND (N2 and N7 closed; four amendments before the reading, two of them a one-line stop in `regimechoice`)

Read: `git diff 23d537704 2af0d00ef`: `kb/task/TK-1125/trend-filter/SPEC-v8.md` (spec at 4ca55fec6; line numbers below are of 2af0d00ef), `kb/task/TK-1125.md` (the result block), `src/wickfit/regimetwins.rs`, `src/wickwalk/regimechoice.rs` (all of `run`, `split`, `extremes`, `read_cell_data`, `distinct`, `step4`), `src/wickwalk/regimer4.rs` (`part_of_with`, `pooled_z`), `src/wickwalk/regimelabels.rs` (`pct`, `worst_dd`, `run_cells`), `src/wickwalk/regimer4pair.rs` (grid parameter), `src/wickfit/regimesource.rs`, the `--price-unknown-syms` lines of `src/wickfit/regime_run.rs`, the `regimechoice` CLI in `src/bin/alpha-wick.rs`, the test names of `regimechoice_tests.rs`. Nothing was run. Previous reading: `tk1125-critic-2026-12-19-trend-filter-spec-v8.md` (c3ba16054).

Owner words: «долго еще? ты сразу титруешь варианты?» · «распиши оптимистичное время и для каждого пункта обоснование почему не x10 быстрее».

**Scope vs owner words:** met. This reading was kept to one pass so that the labels can be read as soon as the walks end. The grid run started in parallel, which is consistent with «ты сразу титруешь варианты?»: the walks do not depend on any item below. Every amendment acts on the reading (`regimechoice`) or on the text, not on the gate or the walks.

**Speed first:** the reading cost nothing on srv. The amendments add no pass over the data: A1 and A2 are one `bail!` each, or one count on the walk output; A3 and A4 are text. The reading after the walks is seconds (модель: 87 × 8 × 500 numbers per control).

**False positive:** n/a before the labels. The FP paths of the fourth reading (a twin pick read as new, twin support for «isolated», the twin unit) are closed in the spec and the code.
**False negative:** two silent FN paths found in the code (A1, A2). Each can blank the labels without a message: a whole choice's bar becomes `NaN`, or the degenerate / twin lists become empty.

## 1. N2 and N7

| # | status | rests on |
|---|---|---|
| N2 twin unit, month, pick rule | **closed** | SPEC l. 125: unit = refused set pooled over the 8 parts, key (part label, `sym`, `t_in`); `J ≥ 0.8` in EITHER month; an empty set is never a twin; the largest `J` wins; the pick is twin-blind; a twin neighbour is not support for «isolated». l. 128 (6a): a twin pick reads «re-reading of v5 `<cell>`», never Final `V1`; the slot is not refilled; the tally shows «N new, M re-readings». l. 103 (e): no list, E8b decides for all 87, and C7 / C7c are in the C8 family. Code: `regimetwins::pair_counts`: refused-A = n − Σkept_A, both = n + Σmin − Σkept_A − Σkept_B, union = n − Σmin. This is correct for multisets. `twin_of` takes either month with `≥ CONSTS.twin_jaccard` (0.8), skips empty sets, and breaks ties by name. In `regimechoice`, `is_twin` is excluded from «isolated» and «nested», and a twin `V1` gets the label «re-reading of v5 …». |
| N7 EK5 (c) source check | **closed** | SPEC l. 138 (c): close, HIGH and LOW are checked at ≥ 99 %; one-sided minutes ≤ 1 %; `source-fail.txt` is passed to the gate by `--price-unknown-syms`; no carry-forward (it is a named variant); there is no human step between `kstore` and the gate. Code: `regimesource::CoinSrc::pass` (AGREE 0.99, ONE_SIDED 0.01, TOL 1e-9 relative, all three prices); `tape_bar` over prints in `[s, s + 60 s)` against the `m42` minute that opens at `s`, which is the same bar as «ends at T». The gate's `price_unknown` sets every non-Kalman cell of a listed coin to `Tri::U`, so it is counted in `missing.csv` through `emiss`. The gate stops without `--g42`. One text gap: A4. |

## 2. The executor's four deviations

| deviation | judgement | why |
|---|---|---|
| (1) the 87-bar includes cells that are «empty» in a month | **acceptable, text amendment A3 (a)** | This is the spec's literal rule (only degenerate cells are excluded) and it is conservative: an extra cell in a max can only raise the bar. An empty part has `den = 0`, so its draws are `NaN`. `extremes` drops a non-finite value from that draw's max, so an empty cell adds only its real, non-empty parts. |
| (2) «sign A = sign B» of the split pooled over the distinct choices | **acceptable, text amendment A3 (b)** | l. 127 already says «pooled over the distinct A choices … the same pooling on B». The code matches: `money()` = Σnum / Σden over the A (B) parts of the distinct A (B) choices, each part once, so an identical part is not double-weighted. A related point the text leaves open, and the code decides strictly: in step 4, `sign_ok` requires the same sign in EVERY choice above both bars, not in ⌈0.75 k⌉ of them. Write that down; it is conservative. |
| (3) the V1 label wording | **acceptable, text amendment A3 (c)** | The meaning equals 6a and § 6. Only the strings differ («V1 (failed split)» vs «V1, failed split»). The precedence in the code is: «not decided (above the 87-bar only)» wins over the twin and pick labels, and the twin mark then survives only in the suffix column. Register the strings and that precedence, so the README reads the file literally. |
| (4) `--gate-a` / `--gate-b` inputs (and `--twins-a/-b`) are optional | **amend, A2 (compute-affecting)** | These inputs do more than the nested and episode counts. Without them `degen` is EMPTY, so degenerate cells enter the bars, the labels and the picks with no message. Without `--twins-*` no cell is ever a twin, also with no message. Both break § 7 l. 125 / 127 / 128 silently. |

## 3. Do the tools implement § 7 steps 1 – 6a and EK5 (c)?

Yes, with the two silent paths A1 and A2.
* **Step 1** is `pooled_z` over the two parts of the choice: Σnum / Σden × 100, `z` against the mean and sd of the pooled per-draw values (draw `d` of A + draw `d` of B), for R1 and R4. R2 is not read.
* **Step 2** is `extremes`: an independent `perm` per cell keyed by its grid index, the seed `CONSTS.choice_seed ^ tag(h, R)`, p95 of the max over `incl` (the non-degenerate cells). «Above» = above both R1 and R4.
* **Step 3** is `distinct`: equal refused count and `m_obs` to 1e-6 pp in both parts.
* **Step 4** is `step4` + `ceil75`, with `k < 4` → VU. VC uses the p5 of the min over the non-degenerate cells, R4, one bar per choice. Empty means ≥ 4 parts present with 0 refused, the same rule as v5's `regimer4` l. 281.
* **Step 6** (`split`) follows the spec:
  * pick: `zb` is the B part against its own draws; the distinct choices are counted on the B parts alone; the score is the min over R of the median; ties go to the first name (strict `>` after sorting by name); degenerate cells and cells empty in B are skipped; the pick is twin-blind;
  * month A: the best-of-picks bar from the picks' `za` (`tag 4`), ⌈0.75 k_A⌉ with `k_A ≥ 4`, and the sign of A's money equal to B's.
* **6a:** a twin gives «re-reading»; otherwise a pick that passes gives V1, a pick that fails gives «failed split», and a non-pick gives «not split-checked». The 181-bar falls back when a v5 draw file is missing, because `need_draws` errors.
* **vol-proxy** compares in both parts of each distinct choice: `m_obs > m_R3` and `dd_obs < dd_R3`. `worst_dd` is a positive loss share, so «smaller is better» is right.
* **EK5 (c)** is as written except A4.

**A1 (silent FN).** In `read_cell_data`, `part_of_with(..)?.unwrap_or_default()` turns a cell that is missing from a part's `obs.csv` into `present = false`, with no message. If both parts of a choice are absent for one included cell:
* `pooled_z` returns empty draw vectors;
* `extremes` takes `nd = min` length = 0, so the bar of that choice is `pct(∅)` = `NaN`;
* NO cell is above in that choice.

This breaks the rule of the fourth reading, «a missing file bails, never a silent skip». Whether it happens is a count on the walk output (if the gate wrote all 87 cells for all 16 parts, it is zero).

## Verdict: AMEND

Four amendments, registrable as one Chronicle amendment before `regimechoice` is run. The walks and nulls now running are untouched. With A1 – A4 applied, the reading has no open choice left. A verifier checks the two bails; no sixth reading is needed.

* **A1 (code, one stop):** add to § 7 step 1: «Every non-degenerate cell of the 87 is present in every one of the 16 parts (its variant is in `obs.csv` with its R1 / R4 draw files); `regimechoice` stops when one is not, and prints the count of (cell, part) absent (expected 0).»
* **A2 (code, one stop + the command):** add to § 7: «The registered reading is `alpha-wick regimechoice --grid v6 --parts PARTS.tsv --null <v6 null> --gate-a <gate A> --gate-b <gate B> --twins-a twins-A.csv --twins-b twins-B.csv --v5-null /data/tk1125/trend-filter/null`, with PARTS.tsv column 2 = the base fills file of the part. With `--grid v6`, `regimechoice` stops when any of `--gate-a`, `--gate-b`, `--twins-a`, `--twins-b` is missing; `--v5-null` alone may fall back (§ 6). `alpha-wickfit twins` is run with `--part5` (the v5 source fills) when those files exist, else the per-coin count check of E8b.»
* **A3 (text):**
  * (a) add to step 2: «The max runs over the non-degenerate cells, the cells empty in a month included; a cell's non-finite draw drops out of that draw's max.»
  * (b) add to step 4: «"the same sign in those choices" = in EVERY distinct choice above both bars, the A part's money change and the B part's have the same sign.» Add to step 6: «A's (B's) money = Σnum / Σden over the A (B) parts of the distinct A (B) choices, each part once.»
  * (c) add to 6a: «The final strings are, in this precedence: "not decided (above the 87-bar only)" (§ 6) > "re-reading of v5 `<cell>`" > "V1" / "V1 (failed split)" / "V1 (not split-checked)", with "; 181-bar not checked" appended under the fallback; the twin mark is always printed in the suffix column.»
* **A4 (text):** add to EK5 (c): «A day missing in the tick store is counted in `days_missing` of `source.csv`, not in the one-sided minutes; its fills read unknown at the gate (counted in `missing.csv`, EK3). The check runs one contiguous day range from the first fit day of month A to the last day of month B.»

## Development

* **What works:** the reading is now mechanical end to end. The twin rule, the source check wired into the gate, ⌈0.75 k⌉, the split and 6a are all in code, with tests for a planted V1, pure noise, merged choices, a degenerate cell and a twin pick.
* **Why it holds:** the bars are the max over every non-degenerate cell under both controls, per choice, and empty cells only raise them. A «V1» therefore needs a cell that beats 86 rivals in ⌈0.75 k⌉ choices, with the same sign in both months.
* **Next, cheap:**
  * A1 and A2 as two `bail!` with a test each;
  * then the reading on the finished walks;
  * the `ebar.csv` lag cost and the carry-forward variant stay named, after the labels.
