# TK-1125 retune: the reducer `alpha-wick retune-report` — usage note (executor B, 20.12.2026)

Spec: `SPEC.md` v4.1 (§ 4.4 item 4, § 5, § 6). Code: `src/wickwalk/retunebook.rs` (the per-day book, exact calendar-month rows composed from it), `retunesens.rs` (sensitivity), `retunesel.rs` (score S, admission (a) – (h), seeds, plateau, ring, leave-one-month-out), `retunereport.rs` (the report), tests `retune_tests.rs`. Owner words: «МЕСЯЦ а не рандомный набор дат или не 30 ДНЕЙ» · «блять статистику мне нужно развернутую» · «обязательно прогоняй не по одному гиперпараметру а по много сразу тоже».

## Command

```
alpha-wick retune-report --cells cells.tsv --book book.tsv [--coin3 coin3.tsv] [--t2 v4/t2_exposure.tsv]
   [--tune 2026-10-01..2026-12-18] [--check A..B] [--d0 10000] [--trials 67941] [--top 5] --out DIR
```

One pass over `book.tsv` for every cell (sums per cell × phase × calendar-month block); one filtered second pass for the day rows of the finalists only (controls, carried centres, picked seeds, the top admitted cells per stage). Outputs in `DIR`: `retune-report.md` (line 1 = the best cell with its same-base control and the label «a direction, not a result»; § 1 funnel, § 2 controls first, § 3 sensitivity of every axis, § 4 seeds, § 5 stage-1b profiles, § 6 plateau / ring / carried, § 7 leave-one-month-out, § 8 calendar-month tables of the finalists, § 9 robustness block, § 10 trial count and label), `calmonth-finalists.tsv` (every finalist × phase × month, all § 5 columns), `cells-scored.tsv`, `sensitivity.tsv`, `stage2-seeds.tsv` (centres and the six axes of the next stage), `rings-to-run.tsv` (candidates in plateau order whose ring is still to run).

## Input contract (until the run executor's schema note exists; the reducer is header-driven, so only names matter)

`cells.tsv` — one row per cell: `cell`, `stage` (`s1` | `s1b` | `s2` | `ring` | `s3` | `ctrl`), `base` (`R2` | `R3`), optional `entry` (stage-1 entry point), `region` (stage-2 region), `parent` (the centre of an `s1b` profile / the candidate of a `ring`), `paxis` (the axis an `s1b` cell varies), `ctrl` (a name for a control, e.g. `live-r3`; the same-base «live» control is the one whose name contains `live`), `fillset` (hash of the fill set, for the distinct-fill-set count), and `ax_<NAME>` = the level index of each axis (empty or `-` = inert). Stage-2 cells carry the FINE coordinate (0..4) on the axes that vary in their region. A base-kind axis `B0` is added when there is no `ax_B0`; the axes named by `--r3-inert` (default E1, E2, E4) are set inert on R3 cells.

`book.tsv` — one row per (cell, phase, UTC day), days strictly ascending inside a (cell, phase), a day with no row = zero day. Required: `cell phase day pos net` (`day` = `YYYY-MM-DD` or an epoch day). A position belongs to the day of its EXIT. Column groups (an absent group makes its numbers `none`, never 0): `fills fill_usd` · `win_n win_usd loss_n loss_usd best worst` · `hi lo dd_in` (the day's highest / lowest realised equity relative to its start, start counted, equity read after all exits of one second; `dd_in` = the largest fall from the day's running high) · `lr_head lr_tail lr_max` (losing positions in a row at the start / end / longest inside the day, exit order) · `how3_fills how3_net how21_fills how21_net ties` · `ovl_fills` · `open_usd_s peak_usd` (integral of open notional in $·s over the day; its peak) · `p99_usd` · `max_lots max_sym`. `retunebook::book_from_positions` is the REFERENCE of these definitions, and the test `compose_from_day_rows_equals_calmonth` proves that rows composed from the book equal `calmonth::span_row` on the same positions (perehai, DD, Sharpe, losing run, WR, best / worst, R:R, peak, depth).

`coin3.tsv` (optional) — `cell phase span coins c1_sym c1_net c2_sym c2_net c3_sym c3_net`; `span` = a calendar key (`2026-10`) or `tune`. Needed for admission (c), coins traded and «without the best coin / top 3».

## Readings of the spec that are ours (the coordinator / critic confirms)

1. Admission (a) – (e) hold in EVERY phase of the cell («all phases of the stage»); (h) reads the MEDIAN over the cell's phases of the pooled net per 1 000 $ of mean open notional against `0.9 ×` the control's median (R3 197 350, R2 189 319 from `v4/t2_exposure.tsv`; `--t2` recomputes them). A condition the book cannot compute is `n/a` and does NOT admit the cell (`--unknown-passes` flips it; the report says so on top).
2. (b) positions ≥ 100 × days / 30 per block (Oct 103.3, Nov 100, Dec 1 – 18: 60). (d) uses |end-of-tape net| ≤ 10 % of |net|.
3. S per § 6.2 with per-30-day normalisation of every block (H6); «the 16th of 32» = the lower median (index (n − 1) / 2 ascending); one half-step = half a stage-1 level, so «L1 ≥ 3 half-steps» = ≥ 2 levels.
4. Plateau: p25 with linear interpolation; candidates = interior cells of the region grid with a full 3^k block; ring p25 over the `ring` cells of the candidate; carried = the first ≤ 3 qualifying candidates in plateau order with a positive ring (no spacing rule, as the spec; `--cand-min-l1` adds one).
5. Leave-one-month-out: S, admission, seeds and plateau are redone on the two other blocks ((c) is taken from the pooled `tune` coin3 row as given); the bar «no gain out of month» is read as «the pipeline's first pick ≤ the same-base live control on the left-out block in ≥ 2 of 3 blocks» (the other reading — the full-run centres per block — is one `cells-scored.tsv` column away: `m_<block>`).
6. Sensitivity: primary `eta2` (one-hot first-order effect), `tree` (depth 4, leaf ≥ 30), second `beta` of the joint linear model and the 20 largest two-way products; the six axes of stage 2 are the top `eta2` with at most 2 filter axes (F5b).
7. перехай: per month with the high restarting (calmonth's rule) in the tables, and carried across the consecutive months in the robustness block; recovery is read on daily closes.

## Status and Next

Done (измерено, Sofia / srv via `tools/vps-check.sh`): 13 of 13 `retune` tests green (before the last edit of four loop counters in `retunebook.rs`, which `clippy` required; rerun them once); `clippy -D warnings --all-targets` exit 0; `cargo fmt --check` clean; lint gate 8 of 8 (the new code adds 0 hits). The composed rows equal `calmonth::span_row` on the same positions (test `compose_from_day_rows_equals_calmonth`); a cell that wins only by exposure fails guard (h) (test `a_cell_that_wins_only_by_exposure_fails_guard_h`).

NOT done: (1) the run executor's schema note was not on `t3/tk1125-retune-run` when this stopped (executor B ended at the 265k context limit): adapt the column names of `cells.tsv` / `book.tsv` / `coin3.tsv` to it (names only, the reducer is header-driven; ask the coordinator for a missing column, do not edit the note); (2) a run on a real book once the driver writes one: the speed of the one pass (rows / s) is not measured, only the small synthetic book; (3) the stage-3 check labels (HOLDS …) and the calibration sample are not in the reducer (calendar tables for check months are: `--check A..B`).
