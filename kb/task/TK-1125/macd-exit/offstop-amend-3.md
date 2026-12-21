# TK-1125 OFF + tight stop vs MACD C2 / C4: amendment 3 to PS-1448 (the critic's re-check N1 – N2), registered 21.12.2026 BEFORE the run

Critic re-check: `docs/research/reviews/tk1125-critic-2026-12-21-offstop-prereg.md` § «Re-check after amendments PS-1450 / PS-1451» (branch `t3/tk1125-offstop-prereg-critic` @ eda9139ed), verdict FIX N1 – N2. PS-1448, PS-1450 (amendment 1) and PS-1451 (amendment 2) stand except where this section changes them. Nothing has been run.

Owner words: «в процентах, просадке и перехаях речь тут» · «а че долго так» · «по лин самая большая прибыль и один из самых больших убытков. ни то ни это невозможно достичь на такой марже там просто нет такого объёма» · «ake такая же хуйня какой там объём то вообще».

## N1. Where each MACD + stop row is read (replaces the reading part of PS-1450 B 2)

The 4 MACD + stop rows of a cost row (C2 best and C4 best + `ihs=0.1;sg=5` and `ihs=0.3;sg=5`, role `combo`) are read against three references. Each comparison has the paired band of PS-1448 § 5: the same resampled days for both rows, k recomputed per draw and per phase, the median over the 4 phases, the 5 % / 95 % ends. Each also has its point E, X (the row without 2026-10-23), M (months) and the new highs in `offstop-pairs-<host>.tsv`.

| reference | band: table and columns | point E, X, M, new highs |
|---|---|---|
| the no-stop twin (the same C at the best setting, role `combo0`) | `tables/<cost>-off/combos-cells-<host>.tsv`, the row of role `combo`: `twin_eq_lo`, `twin_eq_hi` | `offstop-pairs-<host>.tsv`, `ref_kind` = `twin` |
| OFF + the same stop | the same row: `stop_eq_lo`, `stop_eq_hi` | `ref_kind` = `off_stop` |
| S* = `ihs=0.1;sg=10` | `tables/<cost>-sstar/combos-cells-<host>.tsv` (new view): `off_eq_lo`, `off_eq_hi` | `ref_kind` = `s_star` |
| OFF (unchanged) | `tables/<cost>-off/…`: `off_eq_lo`, `off_eq_hi` | `ref_kind` = `off` |

The `<cost>-off` view already gave these rows their bands against the twin and against OFF + the same stop: `retune combos-tables` gives a row of role `combo` three references, OFF, OFF + the same stop and its no-stop twin (the `off_*`, `stop_*`, `twin_*` columns; code unchanged, covered by the existing test `the_tables_read_the_passes_and_find_the_copy_of_the_twin`). No table gave a band against S*. The new view `<cost>-sstar` holds S* as the reference (written with role `off`) and the 4 MACD + stop rows (role `combo`), nothing else, so each of them gets its band against S* as `off_*`.

The E-label of a MACD + stop row against a reference R, per (host, cost row): «add-on above» if the band's 5 % end is > 0, «R above» if its 95 % end is < 0, «inside the band» otherwise. Here E is the MACD + stop row's return at R's max drawdown minus R's return, in % of D0. A row that is the same book as its twin (`same_book_as_twin` = 1: the stop never fired) is printed «same» against the twin. These labels are printed for each row and reference. They are not part of the primary label.

Code (this branch, `t3/tk1125-macd-off-stop-prereg`):
- `tools/p42/tk1125/offstop_cells.py` writes the 4 views `<cost>-sstar`: **24 views** (was 20). It asserts that each `<cost>-off` view holds the twin and OFF + the same stop of every MACD + stop row, and that each `<cost>-sstar` view holds S* and the 4 rows.
- `alpha-wickentry retune offstop-tables` pairs exactly the counted comparisons (`pair_plan` in `src/wickentry/retune/offstop_tables.rs`; the column `ref_kind` in `offstop-pairs-<host>.tsv`; the count per kind in `offstop.md`).
- Tests (`offstop_tables_tests.rs`): `the_pair_plan_holds_exactly_the_counted_comparisons` (the 132-row layout: 128 off, 384 macd, 16 twin, 16 off_stop, 16 s_star a host, and the four references of one MACD + stop row) and `each_macd_stop_row_gets_a_band_against_its_twin_off_stop_and_s_star` (`combos-tables` on a `<cost>-off` and a `<cost>-sstar` view: finite bands on all three references, and in the S* view S* is the only reference).

## N2. «Its best stop add-on»: the rule, fixed before the run (replaces the add-on part of PS-1450 A 5)

The MACD + stop rows exist only at the best setting. If the check month goes to C2 or C4 at the default setting, that line has no stop add-on. If it goes to C at the best setting, the add-on is chosen at c1 (the primary cost row) between C's 2 MACD + stop rows (X 0.1 % and X 0.3 %, both at G 5 s), by this rule:

1. An add-on qualifies if its E-label against its no-stop twin is «add-on above» on both hosts (`twin_eq_lo` > 0 on H-J and on H-H, `tables/c1-off`) and it is not «same».
2. If both qualify, take the one with the larger point E against the twin on the weaker host: the smaller of the two hosts' `e_pt_pct` (`ref_kind` = `twin`, cost c1). If they tie within 1e-9, take X 0.1 %, the tighter stop.
3. If none qualifies, the frozen MACD line has no stop.

The pick is printed as «best of 2 for this C, best of 4 over C2 / C4, selected», never as an effect. Its E-labels against OFF + the same stop and against S*, and its X, M and new highs against the twin, are printed beside it and do not change the pick. The check month reads the frozen line (C with the add-on, or C alone) with S* as its reference (PS-1450 A 5).

## Trial count (replaces the comparison count of PS-1450 D)

Comparisons per host and cost row: 32 rows against OFF, plus 24 tails × 4 C, plus 4 MACD + stop rows × 3 references (twin, OFF + the same stop, S*). That is 32 + 96 + 12 = 140. Over 4 cost rows × 2 hosts it is **1 120**: 256 against OFF, 768 E-labels in the C views and 96 for the MACD + stop rows.

`offstop-pairs-<host>.tsv` now holds exactly these, 560 a host. The old code wrote 1 280: its extra 256 pairs (a MACD row without a stop against OFF, the other C and the MACD + stop rows) were printed and read by no rule. Of those 256, the 32 twin pairs are now the `twin` kind; the rest are no longer written. Every pair has its band in a table: the C views 768, the `<cost>-off` views 256 + 32 (twin) + 32 (OFF + the same stop), the `<cost>-sstar` views 32.

The primary stays 8 (4 C × 2 hosts at c1 on S*). The add-on choice is best of 2 per C, best of 4 over C2 / C4, disclosed (N2). Cell strings (264), cell-phases (1 056), pass cost and the stop rule are unchanged. The 4 new views are table steps on the stored passes, with no engine.

## Sensitivity rows: thin lots out, LYN and AKE out (new, printed next to the main reading, never a replacement)

The owner doubts that the largest lots on thin coins could fill at our size: «по лин самая большая прибыль и один из самых больших убытков. ни то ни это невозможно достичь на такой марже там просто нет такого объёма», «ake такая же хуйня». Two sensitivity readings are fixed now, before the run:

- **S-part, thin lots out.** Participation of a lot = our lot's notional in $ divided by the market's traded $ in the lot's fill window. It is the measure of the separate fill-realism task (`kb/task/TK-1125/fill-realism/`), taken as that task defines the window, per lot of each row's `fills.tsv`. **Bar: a lot whose participation is above 100 % is out.** A lot whose participation could not be measured stays in. The count of such lots is printed per row.
- **S-coin, LYNUSDT and AKEUSDT out.** Every lot of these two coins is out, in every row.

In both, a lot that is out is taken out of the book of every row it appears in, with its marks and its P&L. Every other lot stays as it was: no lot replaces it, and the ladder is not walked again. Both readings then apply the same rule as the main reading, unchanged: E with its band, M, X without 2026-10-23, the new highs, the trial correction of PS-1450 C, the add-on rule of N2. They cover all 4 cost rows and both hosts.

Each label is printed beside the main label of the same (C, cost row) as «thin lots out: <label>» and «LYN, AKE out: <label>». Per row the reading also prints the lots that are out, their count and their net $. If a sensitivity label differs from the main one, the reading writes «the label moves without the thin lots» or «the label moves without LYN, AKE». The main label stays the reading. A sensitivity label does not replace it, and it does not choose S*, C or the add-on.

How it is computed: the stored pass files hold no marks of single lots (`out/marks.tsv` is per cell, phase and block; `fills.tsv` has the entry and exit only). So the lot filter acts in the pass's risk step, keyed by (coin, side, rung, entry time), and gives the same `dd_usd` (the marked worst-print drawdown) and the same aggregation. This filter is not in the code yet. It is built and checked before the sensitivity reading, as `--drop-day` was (PS-1450 A 6). Its acceptance check: with an empty filter, every row reproduces the main pass's `risk.tsv` and `risk-days.tsv` bit for bit. The two readings then need one more set of the 8 passes each, which can be combined into one set with both filters. That costs the same as the main passes (model 13 – 21 min a set), runs under the engine lock after the main passes, and does not change the main reading. The S-part list exists only after the fill-realism task has measured every lot of this run's `fills.tsv`.

Trials: these are two re-readings of the same comparisons on subsets of the lots, not new cells and not a selection. They are printed as sensitivity, and the primary stays 8.

## The critic's recommendations R1 – R2 (taken)

- R1: beside «1.2 expected of 24 under no effect (5 % one-sided)» the reading prints «independence assumed, tails share books».
- R2: if check (b) of PS-1450 A 6 misses the record's numbers by more than 0.01, both aggregations are printed: `x_calmar`, the median over the phases of the per-phase ratio, and the ratio of the medians, `x_ret_pct` · D0 / 100 / `x_dd_usd`. This comes before the miss is called a code fault.
