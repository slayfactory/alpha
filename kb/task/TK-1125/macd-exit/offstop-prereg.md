# TK-1125: OFF + tight stop vs the MACD combos C2 / C4 at equal drawdown, with the stop priced as an order. Pre-registration, written 21.12.2026 BEFORE the run

Object: the hint in the turbo-critic record `docs/research/reviews/tk1125-turbo-critic-2026-12-21-macd-combos-result.md` (branch `t3/macd-exit-combos-risk-review` @ 18adca70f) § 2 a. At OFF's max drawdown, OFF + stop X 0.1 % returns 3.80× OFF's return (H-J, G 10 s) and 2.38× (H-H, G 60 s). C2 best returns 2.75× / 1.37× and C4 best 2.75× / 1.48×. Those numbers are measured at zero cost: the stop filled at its trigger print. This test re-measures the same books with the audit's code, which makes the stop an order with a delay and slippage. Grid and books are those of the combos grid (PS-1441, PS-1442; result L-1065, corrected by L-1066). Tune months only. No verdict: a label per reference.

Owner words: «а че долго так» (the time to this comparison). The decision В-353 (branch `t3/dec353-macd-first`): «то что у макди страты меньше денег ни о чем не говорит. в процентах, просадке и перехаях речь тут» · «нахуя без макди блять я же говорил для макди надо и щас эту гипотезу прорабатываем» · «после каждой лимитки перехай или перелой в минус и нужен короткий промежуток, очень короткий, без стопа, чтобы дышал импульс» · «стопы добавляем также 0.1 - 0.3 - 0.5 - 0.7 - 1%» · «взлом системы надо искать не в расширении стопа». The order is MACD first. OFF + tight stop is the strongest risk-matched reference that the MACD combos have to reach. It is not a new exit candidate that replaces them.

## 1. VESSELS row

Vessel: exit timing of the limit lots (when a lot leaves). Reason: OFF's risk is in-day excursions of lots it keeps holding. Its closed-trade drawdown is 15 – 18 % and its marked drawdown 36 – 41 %, and its max drawdown is one UTC day, 23 Oct, on both hosts (measured, the record). pp a month: OFF + stop X 0.1 % G 10 s on H-J made 95.0 % of `D0` in 79 days, about 36 pp a month at `D0` 10 000 $ with a fixed 500 $ lot (measured, zero cost, in-sample). Counted ceiling: a stop adds no return. At equal drawdown its ceiling is OFF's return × DD(OFF) / DD(cell). Opposite direction: the stop also exits lots whose impulse would have paid. It kept 71 % / 83 % of OFF's return, and on H-J it made 2 040 taker exits out of 3 840 lots. A 10 bps slip costs about 11 % of its return (model, the record). Data that sees the object: the tape at print level, from the trigger print to the first print after the order's delay.

## 2. Question and decision

Question: at equal max drawdown, with every taker exit priced, do C2 / C4 (MACD rule T, Only / OrTake) reach OFF + tight stop on both host books?
- «tight stop above»: the next MACD variants are read against OFF + tight stop rather than against OFF alone. That covers run M-MACD's reading, MACD only on the losing lots, and MACD on part of a lot. The stop line also goes to one held-back check month before any parameter is frozen.
- «MACD above»: C2 / C4 at that setting are the exit under which the limit ladder is titrated, and the stop is read as an add-on to MACD (the G 5 s rows, the only place where it can arm under a MACD hold).
- «undecided»: one check month (Feb – Jul are held back) with the settings frozen, for both lines, counted as the days on which OFF's in-day fall is above 2× the cell's. Every label ends in development paths (В-282).

## 3. Thesis and hypothesis

Thesis: after a limit fill, the impulse pays the take. A tight stop with a short grace window exits the lots whose impulse failed before they sit through the day's excursion. It cuts the same risk as MACD at a smaller loss of return.
H1: at the primary cost row c1, OFF + stop S* = X 0.1 %, G 10 s has a higher return than C2 best and C4 best on both hosts, at equal max drawdown. The hint at zero cost is return / max DD 9.45 against 7.23 (H-J). On H-H only the G 60 s tail is in the hint: 10.01 against 5.71 (C2 best).
H1 is shown wrong at this definition if any of these holds: the 95 % end of E (§ 5) is below 0 on either host; E's band holds 0 on both hosts; or without 23 Oct the return / max DD of S* falls below C's on either host. Each is a label, not a closure.

## 4. Cells (what is frozen)

Books: run J's host cells (`kb/task/TK-1125/retune/result/run-j/cells-j.tsv`): H-J = cell 0 (`ls=0.25`), H-H = cell 32 (`ls=0.5`), entries as in run J. Phases are 0 / 250 / 500 / 750 ms, with `mo` 0 / 62 / 125 / 187 on the MACD rows. Blocks: 2026-10, 2026-11, 2026-12 (Dec 1 – 18), 79 UTC days. `D0` is 10 000 $, the lot 500 $, latency as in run J, fees as in the engine (maker 1.4 / taker 3.5 bps).

| row | exit tail (appended to the host's base) | per cost row |
|---|---|---|
| OFF | none (the Kalman take, no stop) | 1 |
| OFF + stop | `ihs=X;sg=G` (`sr=w`, `sp=1`: X beyond the adverse extreme inside the position's grace window, the window restarted by every fill of the side; PS-1441 § 2), G ∈ {5, 10, 30, 60} s × X ∈ {0.05, 0.1, 0.3, 0.5, 0.7, 1} % | 24 |
| C2 best / C4 best | `mx=1|2;mr=T;mi=0;mf;ms;mg` = 6 / 52 / 21 (C4 on H-J: 6 / 39 / 21), no stop: the stage-B lattice corner, selected on the same months | 2 |
| C2 / C4 default | the same rule and mode at 2 / 39 / 15 (the owner's setting, less selected, read first) | 2 |

The stop grid has the owner's five levels and G 10 / 30 / 60 s as in PS-1442. It adds X 0.05 % and G 5 s because the hint sits at the grid's tightest X and shortest G. A corner is not bracketed, and «очень короткий» is his own word. The stop is not tested on C2 / C4 here. Over 99 % of their lots close before 30 s, so G ≥ 10 s changes 0 to 4 % of their exits (the record § 3). That test is a separate cell.
Cost rows (every taker exit: the stop, a target already through at arrival, the MACD signal; the maker take and entries are unchanged):
- c0: `ml` −1, `mt` 0, the stored zero cost. It reproduces the combos grid, so each c0 row on the 15 grid-2 tails and the 4 MACD rows must equal that row's book in grid 2 (`book_key`). A difference is printed as a code effect before any reading.
- c1 (PRIMARY): `ml=100;mt=2`. The order leaves at the trigger print and fills at the first print at or after trigger + 100 ms, 2 ticks against the position.
- c2 (stress): `ml=250;mt=2`.

That is 87 rows a pass (3 × 29), 8 passes, 696 cell-phases. Cell ids: OFF c0 = 0, c1 rows 29 – 57, c2 rows 58 – 86. Generator: `tools/p42/tk1125/offstop_cells.py`.
Code: the audit fixes of `t3/tk1125-macd-sabotage-fixes` (`walk::TakerFill`: the stop as an order with `ml` / `mt`; the drawdown axis D in `combos_tables.rs`). The run uses the head that carries the verifier's tie fix of `DdV::of`, after its LAND. It does not use 464a911f7, which the verifier returned because it labels an equal drawdown «higher». The launcher refuses a tree without TakerFill, without the D axis, or with the old line `share <= 1.0 - DD_SHARE`. The binary is built from that tree and its md5 name is written to `run.log`.

## 5. Metrics and the equal-drawdown rule (Rust: `risk.rs`, `combos_tables.rs`; Python only writes cellmaps)

- Equal drawdown: the fixed lot of the stop row S is scaled by k = `dd_usd`(C) / `dd_usd`(S), so both books have the same max drawdown in $. `dd_usd` is the drawdown of the marked worst-print equity under its running peak. The scaled return is `ret_pct`(S) × k (`ret_at_off_dd_pct` in the view whose reference is C). **E** = scaled return of S − `ret_pct`(C), in % of `D0`. Its band comes from paired draws: the same resampled days for S and C, k recomputed per draw and per phase, the median over the 4 phases, the 5 % / 95 % ends (`off_eq_lo`, `off_eq_hi`). Scaling is linear, so it is a label. The scaled lot (500 × k $) and the peak open at that scale are printed. Fills, queue and exit cost at the scaled size are not measured.
- **D**, the drawdown alone, on the same draws: the per-draw difference `dd_usd`(S) − `dd_usd`(C) (median over phases). «Lower» means that difference is below −1e-9 $ in ≥ 95 % of draws. «Higher» means it is above +1e-9 $ in ≥ 95 % of draws. Everything else is «tie»: **a draw with equal drawdowns counts as neither lower nor higher.** The lower and the higher share are printed separately.
- **M**, by month: the number of months (of 3) in which S's own month return / month max drawdown is ≥ C's (`off_months`; a tie counts for S). Each month's own return and own calmar at the median phase come from each pass's `risk.tsv` (`month_pct`, `calmar_month`). They are printed beside M by the same tables addition as X.
- **X**, the row without 23 Oct: the UTC day 2026-10-23 (day index 22) is removed from the day path of every cell, S and C alike, in all phases and all draws. Return, `dd_usd`, return / max DD and E are recomputed from `risk-days.tsv` (`risk::compose_without`). Beside it: `*_cal_xw` / `*_cal_xw_ref`, which drop each book's own single worst day. X needs one addition to `retune combos-tables`, a `--drop-day <UTC day>` option. It is built and checked before the reading, not before the pass, and it is not part of this branch.
- The owner's axes, printed for every row: `ret_pct` (marked), `dd_pct`, `dd_usd`, `calmar`, `hi_days`, `gap_max_h`, `gap_over_15d`, `pos_months`, `pos_weeks_pct`, `liq_iso2/3/5/10`, `wipe_2500/2x/5x`, the worst position loss in % of the margin at 5× / 10× with its flag, stop exits, `stop_never_armed`, `stop_gap_med_ms` / `stop_gap_max_ms`, lots, net $ (beside, not an axis).
- Band settings: as PS-1441 § 4, i.e. circular day blocks of 5, 1 000 draws, seed 1 125 021.

## 6. Reading rule (written before the run; a label per MACD reference, never a verdict)

Views: `<cost>-<combo>-<setting>` puts the MACD row C in the reference slot, so every stop row is read against it. `<cost>-off` is the reading against OFF that continues PS-1441. The tables' own `off_label` words belong to PS-1441's question and are NOT read in the C views. Order: the defaults first (less selected), then best.
Per (host, cost row, tail S, reference C), E-label: «stop above» if `off_eq_lo` > 0; «MACD above» if `off_eq_hi` < 0; «inside the band» otherwise.
Label per (C, cost row), read on S* = X 0.1 %, G 10 s, the one tail named before the run, on both hosts:
- **«tight stop above MACD at equal drawdown»**: E «stop above» on both hosts, AND M ≥ 2 of 3 on both hosts, AND X: S* ≥ C on both hosts.
- **«MACD above the tight stop at equal drawdown»**: E «MACD above» on both hosts, AND M ≤ 1 on both hosts, AND X: C ≥ S* on both hosts.
- **«partly, toward the stop»** / **«partly, toward MACD»**: E on that side on at least one host and on the other side on neither, while the label above is not met.
- **«undecided on 79 days»**: E inside the band on both hosts, or on opposite sides on the two hosts (printed as «the hosts disagree»).
- If X is not built at the reading, the X condition is «not computed» and «partly» is the strongest label allowed.
The primary label is at c1. The c0 and c2 labels are printed beside it. «The cost moves the label» is written when c0 ≠ c1.
Surface, printed and not part of the label: for each (host, cost row, C), the count of the 24 tails per E-label among distinct books, and how many of S*'s 8 grid neighbours carry its E-label (≥ 4 is a surface, fewer is one cell). The tail with the largest E is printed as «best of 24, selected», never as an effect. The selected hint tail on H-H (G 60 s) is printed beside S*.
Continuity with the record, the `<cost>-off` views: the return of S* and of each C at OFF's drawdown, as a multiple of OFF's return per cost row. At c0 these must reproduce 3.80× (H-J S*) and 2.75× (C2 best H-J); a mismatch is reported before any label.
A change to this rule after the run is an amendment, not an edit.

## 7. Trials, drop basis, what the bar could see

Trials: 174 cell strings (87 × 2 hosts). Of them, 2 OFF c0 rows equal run J and 38 are repeats of the combos grid at c0, so 134 are new. The comparisons are 576 E-labels in the C views and 168 rows against OFF. The primary is 8: 4 references × 2 hosts at c1 on S*. Family counter: PS-1441 / PS-1442 had 2 016 cell-phases, and this run adds 696.
Drop basis (В-350; none removes a trade from a book):
- the stop level: his «0.1 - 0.3 - 0.5 - 0.7 - 1%», while the reference `sr=w` and X 0.05 % are ours. It was not checked as a detector of his notion: at the median his levels became a loss of 1.1 – 12.9 % of the entry price.
- G: his «очень короткий промежуток»; the numbers are ours.
- the cost rows: ours.
- the equal-drawdown scale: ours.
- the row without 23 Oct: ours, from the record's finding of one day; it is printed beside the full row, not in place of it.
What the bar could see:
- 79 days of one market phase, no check month.
- The MACD best settings and S* were both selected on the same months: S* is best of 15, chosen after grid 1 was read, on H-J.
- The 4 phases are near copies of one book.
- The bootstrap resamples days, not coins.
- Maker fills follow the engine's model; there is no funding; isolated liquidation counts are labels.
- At zero cost the gap between S* and C2 best is 2.2 units of return / max DD (H-J). The width of E's band for this pair is not counted. If it is wider than the gap on both hosts, the label is «undecided», and that is a result.

## 8. The run (order, cost, stop rule)

One command after the fixed sabotage head and this branch land: `bash tools/p42/tk1125/offstop_run.sh`. It runs the guard, builds the binary on srv (`build-srv.sh`), generates the cells and copies them, then starts ONE systemd unit `tk1125-offstop` (`offstop_srv.sh`). In that unit `macd_pass.sh` runs 8 passes, each under `/data/p42-engine.lock` (so it can interleave with run M-MACD's passes), with `--marks --dump-fills`. Then `combos_gate.py` checks that the OFF c0 row equals run J's book of the host block by block (a failure stops before any table). Then the 15 views of `retune combos-tables` run, 3 at a time and without the lock. `DRY=1` checks the guard, generates the cells, checks the keys and prints the commands.
Cost (model, from the combos grids' pass logs): 36 s fixed + 0.48 – 0.91 s a row per pass, so 8 × 78 – 115 s ≈ 10 – 15 min on the speed-2 basis, or 8 – 11 min if speed-3's 0.625 carries to this stage. Stop rule: a pass over 2 × (36 + 0.91 × 87) = 230 s stops the run for a re-plan. Disk: 0.7 – 1.7 GB, and the unit refuses below 5 GB free.
Afterwards: the `--drop-day` addition, the reading by § 6, a Chronicle result entry linked to this section, and a critic reading before anything reaches the owner.
