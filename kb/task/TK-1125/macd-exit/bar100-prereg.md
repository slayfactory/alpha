# TK-1125: the MACD exit on 0.1-s bars against 0.25-s bars. Pre-registration, written 21.12.2026 BEFORE the run

Owner words: «и кажется щас макди толще сильно чем лента тиков, за счет этого медленнее. Может попробуем макди 0.1с сделать?» The MACD exit itself is decision В-351: «давай внедрять выход по макди с периодом макди 0.25» · «с дефолтной настройкой 2 39 15». The reading is decision В-353: «то что у макди страты меньше денег ни о чем не говорит. в процентах, просадке и перехаях речь тут». The coin-out row follows the owner on the two coins: «по лин самая большая прибыль и один из самых больших убытков. ни то ни это невозможно достичь на такой марже там просто нет такого объёма» · «ake такая же хуйня какой там объём то вообще».

Object: the bar of the MACD series. Today the exit cuts the coin's prints into 0.25-s bars (`BUCKET_MS` 250). The new Extras key `mw` (ms, 100 or 250, default 250) makes the bar a cell axis. At the default every stored book is reproduced bit for bit (test `the_default_bar_equals_the_fingerprint_of_the_code_before_the_key`, and the run's own gate in § 6). Grid, books, months and cost rows are those of the combos grid (PS-1441, PS-1442) and of the offstop run (PS-1448). Tune months only. No verdict: a label per combo.

## 1. VESSELS row

Vessel: exit timing of the limit lots (when a lot leaves). Reason: the owner reads the 0.25-s histogram as slower than the tape. At the owner's periods 2 / 39 / 15 a slow EMA spans 39 bars, 9.75 s at 0.25 s and 3.9 s at 0.1 s. Ceiling: a bar setting adds no entries. It can only move the exit of the same lots, so the ceiling is the combos' own lots exited at their best print. Opposite direction: a faster exit cuts the impulse earlier and may give back the paid part (stage B: the order by net was the order by hold, F1). Data that sees the object: the prints of the window's tape (the engine's tape, print level), the same as the 0.25-s cells.

## 2. Question and decision

Question: on the same books, does the MACD exit on 0.1-s bars give a better return per max drawdown, drawdown and new highs than on 0.25-s bars, and is any gain the shorter span in time (the owner's «faster») or the finer bar?
- (a) against (c) answers «faster»: the same periods on 0.1-s bars, 2.5 times shorter in time.
- (b) against (c) separates the bar size from the speed: periods × 2.5 (5 / 98 / 38) on 0.1-s bars span the same time as 2 / 39 / 15 on 0.25-s bars.
- (a) against (b) is the period effect at one bar (printed, not a label).

Decision:
- «0.1 s above» (§ 5) for (a) or (b) in at least 2 of the 4 combos on the primary cost row, the same label not «250 ms above» on c2 and in the coin-out row: the next MACD runs (the MACD references of the offstop reading, MACD on the losing lots, MACD on a part of a lot) use the 0.1-s bar, with the periods of the setting that carried the label. If only (a) carries it, the lever is the span (next: a period axis on 0.1-s bars). If only (b) carries it, the lever is the finer bar at the same span (next: the bar axis below 0.1 s needs a new allowed value of `mw`).
- «250 ms above» in at least 2 of the 4 combos: the next MACD runs stay on 0.25-s bars.
- Otherwise: the 0.25-s bar stays the default for the next runs (no change), `mw` stays in the code; the next MACD step is the card's Next 2 (MACD on the losing lots, on a part of a lot).
Every label ends in development paths (В-282), never a closure.

## 3. Hypothesis

H-bar: at the primary cost row c1, the 0.1-s MACD exit (a) has a higher return / max drawdown than the 0.25-s exit (c) of the same combo on both host books, with a drawdown not higher.
It is shown wrong at this definition for a combo if the 95 % end of its B1 band against (c) is below 0 on either host, or D is «higher» on both hosts. Each is a label, not a closure.

## 4. Cells (what is frozen)

Books: run J's host cells (`kb/task/TK-1125/retune/result/run-j/cells-j.tsv`): H-J = cell 0, H-H = cell 32, entries as in run J. Phases 0 / 250 / 500 / 750 ms. The bucket offset `mo` is paired with the phase at the same quarter of the bar: 0 / 62 / 125 / 187 on 0.25-s bars (as the combos grid), 0 / 25 / 50 / 75 on 0.1-s bars. Blocks 2026-10, 2026-11, 2026-12 (Dec 1 – 18), 79 UTC days. `D0` 10 000 $, lot 500 $, latency as run J, fees as the engine (maker 1.4 / taker 3.5 bps).

| row | exit tail (appended to the host's base) | per cost row |
|---|---|---|
| OFF | none (the Kalman take, no stop) | 1 |
| (c) today | `mx=<1|2>;mr=<R|T>;mi=0;mf=2;ms=39;mg=15;mo=<0.25-s quarter>`, no stop | 4 (C1 – C4) |
| (a) 0.1 s, the owner's «faster» | the same with `mw=100`, `mo` = the 0.1-s quarter | 4 |
| (b) 0.1 s, the same span | `mf=5;ms=98;mg=38;mw=100`, `mo` = the 0.1-s quarter | 4 |

Combos (PS-1441 § 1): C1 = rule R, mode Only; C2 = rule T, Only; C3 = rule R, OrTake; C4 = rule T, OrTake. All at the owner's setting (not stage B's best: the comparison is the bar, and the best cells carry stage B's selection on the same months). Closed bars only (`mi=0`), no stop.
Cost rows (every taker exit; the maker take and the entries are unchanged): c0 `ml` −1, `mt` 0 (the stored zero cost; the (c) rows of c0 must equal the stored combos grid, § 6); **c1 (PRIMARY) `ml=100;mt=2`**: the exit order fills at the first print at or after the decision + 100 ms, 2 ticks against the position; c2 (stress) `ml=250;mt=2`.
That is 13 rows × 3 cost rows = **39 rows a pass**, 8 passes (2 hosts × 4 phases), **312 cell-phases**; the coin-out set (§ 5) repeats them: **624 cell-phases** in all. Cell ids: OFF c0 = 0, c1 rows 13 – 25, c2 rows 26 – 38. Generator: `tools/p42/tk1125/macd_bar_cells.py`.
Code: this branch (`t3/macd-exit-100ms-bars`: the key `mw`) on the audit fixes of `t3/tk1125-macd-sabotage-fixes` @ 5daab65a5 (`walk::TakerFill`, the drawdown axis D with the tie fix). The launcher refuses a tree without them.

## 5. Metrics and the reading rule (Rust: `risk.rs`, `combos_tables.rs`, `offstop_tables.rs`; Python only writes cellmaps)

Views (the cellmap of one cost row and one reference, `macd_bar_cells.py`): `<cost>-vs250` = OFF, (c) as the no-stop twin (role `combo0`), (a) and (b) as role `combo` with the bar in the stop slot (`mw100`, `mw100x2.5`): `retune combos-tables` gives (a) and (b) their bands against (c) (`twin_*`) and against OFF (`off_*`). `<cost>-ab` = OFF, (b) as the twin, (a) as `combo`: (a) against (b), printed.
The owner's axes, printed for every row (median of the 4 phases): `ret_pct` (marked, % of `D0`), `dd_pct`, `dd_usd`, `calmar` (return / max drawdown), new highs `hi_days`, `gap_max_h`, `gap_over_15d`, by month `pos_months`, `month_pct`, `calmar_month`, `pos_weeks_pct`, `liq_iso2/3/5/10`, `wipe_2500`, lots, the hold shares > 10 / 30 / 60 s (does the 0.1-s exit leave earlier), net $ beside (not an axis).
Axes against the reference (PS-1441 § 4 – 5, unchanged): B1 `calmar` with the paired day-block band (circular 5-day blocks, 1 000 draws, the same days for both, the median over the 4 phases per draw, 5 % / 95 % ends; the tables' defaults as in the combos grid), B2 `hi_days` ≥, B3 `gap_max_h` ≤ and `gap_over_15d` not worse, B4 `pos_months` ≥ and `pos_weeks_pct` ≥, B5 `liq_iso2, 3, 5` ≤ and `wipe_2500` ≤; D the drawdown alone on the same draws («lower» / «higher» at 95 %, an equal drawdown is neither).
**Label per (combo, X ∈ {(a), (b)}) on c1, against (c)**:
- **«0.1 s above»**: the `combos-tables` twin label of X (column of the reference kind «twin») is `supports` or `dd-lower` (both already ask for the other host: B1 better on both hosts, or D lower on both hosts with a positive return).
- **«0.1 s partly above»**: the twin label is `partly`.
- **«250 ms above»**: X's B1 is «worse» (95 % end below 0) on both hosts, or D «higher» on both hosts while X's median `ret_pct` is not above (c)'s on either host.
- **«inside the band»**: the rest (a twin label `same`, lots identical to (c)'s in all 4 phases, is printed as «same lots» and counts here).
Sensitivity rows, printed beside the c1 label, never a replacement: the same label on c0 and on c2; **without 2026-10-23** (`retune offstop-tables --drop-day 2026-10-23`: the twin pairs' `x_side`, the return at the reference's drawdown with the day taken out of every path; if that subcommand has not landed when the passes are read, the row says «not computed» and the tables run later on the stored passes, no engine); **without LYNUSDT and AKEUSDT** (the coin-out set: the same 39 cells with `retune run --only` = every coin of the three blocks but the two; a lot of the two coins is out with its marks; the other coins' lots must equal the main set's, § 6). A sensitivity label that differs from the main one is written as «the label moves without 23 Oct» / «the label moves without LYN, AKE».

## 6. Gates before any reading

1. OFF c0 (cell 0) equals run J's book of the host block by block (`combos_gate.py`).
2. The (c) rows of c0 equal the stored combos grid's no-stop default rows of the same combo (`/data/tk1125/retune-macd/combos-grid`, PS-1441), block by block, n_pos / n_fills / net / dd / fp_in / fp_all as strings (`macd_bar_gate.py`): the key `mw` at its default reproduces the stored books. A difference stops the reading.
3. The coin-out fills equal the main fills without the two coins (printed per pass; a difference is a code effect, printed before any reading).

## 7. Trials and what the bar could see

Trials: 24 new MACD cells a host (2 bar settings × 4 combos × 3 cost rows); the counted labels are 8 (2 × 4 on c1, each read on both hosts); (a) against (b) 4, printed; c0, c2, without 23 Oct and without LYN / AKE are re-readings of the same cells. The MACD line on these books so far: stage B 352 MACD cells a host, the combos grid 2 016 cells (PS-1441 / 1442), the offstop run (PS-1448, 1 120 trials by its amendment 3). The periods are the owner's and the bar values are named before the run (no selection on these months); the 2.5 × periods are fixed by the span, not chosen.
What the bar could see: 79 days of one market phase, tune months only, in-sample books (run J's hosts); the 4 phases are near copies of one book (the band, not the phase count, is the noise yardstick); closed bars only (the intrabar reading `mi=1` is not in this grid); a 0.1-s bar is often silent on a thin coin (the close is carried, the histogram moves only by the EMAs), so the 0.1-s series is not the 0.25-s series sampled finer; at c1 the order delay (100 ms) is one 0.1-s bar, so the decision is older relative to the bar than on 0.25-s bars; the warm-up is 40 × max(slow, signal) bars (156 s at (a), 390 s at (c), 392 s at (b)), each a series equal to a warm-up from the window's first print (`warm_start_equals_the_full_tape`, also on 0.1-s bars); no funding; the stop is not in this grid.

## 8. The run

`bash tools/p42/tk1125/macd_bar_run.sh` (after this branch lands; `DRY=1` checks the guard, the cells and the keys without ssh). It builds the binary on srv from the tree, copies the passes and starts ONE systemd unit `tk1125-macd-bar100` (`macd_bar_srv.sh`): the 8 main passes then the 8 coin-out passes, each under `/data/p42-engine.lock` via `macd_pass.sh` (8 threads, `--marks --dump-fills`), the gates of § 6, the 6 views of each set through `retune combos-tables`, and `retune offstop-tables --drop-day 2026-10-23` when the binary has it. Model: 16 passes × (36 s + 39 × 0.91 s) ≈ 19 min (the offstop model, an upper bound: the engine speed-up is not in it); the pass stop rule is 2 × the model a pass (143 s). Output `/data/tk1125/retune-macd/bar100/` (`run.log`, `gate-*.txt`, `tables/<set>/<view>/combos.md`, `combos-cells-<host>.tsv`).
