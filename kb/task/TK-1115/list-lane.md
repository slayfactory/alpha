# TK-1115 part LL — the list lane: a signal list (a level definition or a trigger from new code) to the answer table, no engine rebuild

Status: built and proved on srv (16 windows, byte-equal tables, equal answer). Date 2026-12-16. Nothing here is a trading reading: the proofs are table md5s, row counts and walls; the one answer table that was printed (a wall run on a proxy list) is not kept and not read.

Owner words (the coordinator's brief): «нет я скорее не про это. в пробоя тоже можно переебать все сверху на голову при базовых устоях», «потом как я приду утром - поставим что то считаться проверим как это быстро, если например другую плоскоть берем незнакомую».
Source: the turbo-critic scope record, row 9 of the planes table and the FIX list; part X's note `kb/task/TK-1115/ext-entries-check.md` (the list rules, the 5 two-price pairs).

## Answer

| question | answer (измерено) |
|---|---|
| Does `--ext-entries` order the signals of one ms as phase 1 does? | **Now yes.** It sorted by `(ms, level)`; it calls `sort_tsigs` now, phase 1's own function: `(ms, lx == 0, dist, sym, level)`. The new test `ext_sigs_order_ties_of_one_ms_as_phase_1_does` is **red on the old key** (`ext_tests.rs:171`, 5 passed 1 failed) and green on the new (7 passed). |
| Does `--ext-entries` take a filtered entry line? | **Yes.** The refusal («фильтр признаков fa/fo/fv», `compute.rs`) is lifted. With the branch binary a batch of three lines (none / `s0004` / `h3n`) built from the list is **md5-equal to phase 1's** on y10 and on m03 (`xbatch.json`, `xmask.bin`, `super/xtable.bin`, `super/xtable.json`: 4 of 4 files each). |
| Is the list lane's table set, built from phase 1's own streams as lists, the phase-1 set? | **Yes, 16 of 16 windows, 6 of 6 files each** (`xbatch.json`, `xmask.bin`, `super/xtable.bin`, `super/xtable.json`, `super/xcols.bin`, `super/xcols.json`) against the stored set u16. Including the four windows with a moved level price (y08, y09, wa, wb: part X's «two-price pairs») — they are equal because the list keeps `id` and `lp_e8` per row and the engine's level key is `(sym, id)`. No window differs. |
| Does the lane answer the same on the list-built set? | **Yes.** The lane run on u16 and on the list-built `u16ll2` (same binary, same feature, nulls on): `answer.txt` is byte-equal after removing the sweep wall seconds, the set name and the run path (28 lines; md5 `c5361e38…` both); `answer.json` rows and dims equal; `signal_null.txt` identical; the ledger differs in two paths and the time stamp. |
| Wall, list → answer? | **219.8 s (3.7 min) on 16 windows, one command** (`SIGLIST=<one epoch-ms file> idea.sh <feature>`, 1 901 list rows in the window slices; target ≤ 12 min): tables from the list 207.3 s (batches 155.6 s + native columns 47.3 s + checks), setup 3.3, feature 0.5, import 1.5, plan 0.4, sweep 6.3, answer 0.5. Server load 3–8 from other executors (upper bound). The set from the dumped lists alone: 191.5 s (batches 141.7 + native columns 45.2); a table of one window by `batch-ext` takes 6.0–12.4 s (part X's base: 12–37 s per table). |

Unchecked, so not claimed: a list that was not made by phase 1 (a new definition: its rows decide; see the weak points), the long side (the table producer is short-only), entry lines other than the u16 base line and its three filter lines, tick-root families other than the 16 windows.

## What was changed

| file | change |
|---|---|
| `src/breakout/tick_cli/ext.rs` | item 1: `ext_sigs` ends with `sort_tsigs(&mut sigs)` (one function, no copy of the key). New `check_ext_days`: rows of a job's side outside the grid's signal days `[START_DAY, START_DAY + COUNT_DAYS) = [14, 74)` are an error before phase 1 that names the row (found by the first wall run, below). |
| `src/breakout/tick_cli/compute.rs` | item 2: the `fa/fo/fv` entry of the ext incompatibility list is deleted (and the comment says why). |
| `src/breakout/tick_cli.rs` | `pub use` of `ext_sigs`, `check_ext_days` for the tests. |
| `src/breakout/tick_tests/ext_tests.rs` | tests: the tie test (red on the old key), `ext_rows_outside_the_signal_days_are_refused_before_phase_1`; helper `ext_world_coins`. |
| `tools/p42/tk1115/siglist.py` (+ `test_siglist.py`) | item 3: the one place of the epoch-ms → grid-ms conversion and of the per-window split (`split`, `from-dump`). |
| `tools/p42/tk1108/batch_bench.sh` | two modes: `batch-ext` (the batch of one window from a list; env `EXT_LIST` = a file for all windows or a directory of `<window>.csv`) and `dump` (phase 1 only, its candidate dump as a list in epoch ms). The `ext-entries` counter line is shown. |
| `tools/p42/tk1115/build_set.sh` | list mode (`SIGLIST=<file | dir>`): `batch-ext` per window, no `--sig-cache`; `list.sha` keeps a set from being reused for another list; `list-stats.tsv` (rows, signals, rows without a day file, rows without a trade) with a WARN line when non-zero; one line of what the helper did not hand to the engine; **the native-column processes of the three tick-root families run at the same time** (`XCOLS_PAR=1`, default). |
| `tools/p42/tk1115/idea.sh` | item 3: `SIGLIST=<file | dir>`: the set is `list_<sha8 of the list>` (or `SET=`), its definition is the template `u16` with the list's own table directory (`LIST_TEMPLATE`, `LIST_WINDOWS`, `SETS_ROOT`), the tables are built by `build_set.sh` (cached per list), stage `tables` joins the wall line. |
| `tools/p42/tk1115/dump_lists.sh`, `prove_list.sh`, `cmp_tables.py` | the phase-1 streams as lists (`<out>/lists/<w>.csv`); the proof (A: the set from the lists against a phase-1 set, md5 per file, field comparator on a difference; B: the filter lines, phase 1 against list); part X's table comparator, copied from `/data/tk1115x`. |

## Algorithm

1. A list is `id,sym,sig_ms,side,lp_e8` (epoch ms, `short`; `id` = the level number of the coin, the same on every signal of a level; `lp_e8` = the real level price × 1e8).
2. `siglist.py split` cuts the rows of one window: grid ms = epoch ms − `t0_epoch_ms` (00:00 UTC of the window's `P42_T0`); span mode (one file for all windows) keeps rows from `T0 + 14 days` (the grid's first signal day, `START_DAY`) to the end of the window's last owned day, rows of an overlap go to both windows; window mode (a directory of per-window files) keeps the grid's signal days `[14, 74)`. Rows of the other side and of coins outside the window's universe are counted and dropped; a repeated `(sym, id, sig_ms)` stops it.
3. `batch_bench.sh batch-ext` runs `breakout tick --ext-entries <window list> P42_XBATCH=…` (no phase 1, no signal cache, no `P42_SIGSX_ONLY`: the engine refuses those with a list) under the engine lock; the engine re-derives from ticks the entry, both lots, the tick tapes, the funding rows and the reference run, orders the signals as phase 1 (`sort_tsigs`) and writes the batch directory.
4. `build_set.sh` does that for every window, then `breakout xcols` (native columns, one process per tick-root family, the three at once), then the `--check` of each window.
5. `idea.sh` goes on as for a phase-1 set: setup (export of the signals), feature, import, plan, sweep with the nulls, answer.
6. Proof (`prove_list.sh`): `dump_lists.sh` writes phase 1's whole candidate stream per window as a list (`P42_SIGSX=0:9999`, entry-rejected rows included: 1 944 rows over 16 windows); the list set is built from them and each of six files per window is compared by md5 with the stored set; the filter lines go through `batch-full` (phase 1) and `batch-ext` (list) on y10 and m03.

## Results (измерено, srv, final tree; files in `kb/task/TK-1115/`)

| what | result | file |
|---|---|---|
| A: 16 windows, list rows = signals (rows without a day file 0, without a trade 0) | 6/6 files equal in every window; no window named as different | `list-lane-prove-A.tsv`, `list-lane-prove.log` |
| B: filter lines none / `s0004` / `h3n`, phase 1 against list | y10 4/4 equal, m03 4/4 equal | `list-lane-prove.log` |
| Answer on u16 against the list-built `u16ll2` | equal (above) | `list-lane-answer-eq.log` |
| Wall, one command list → answer | 219.8 s | `list-lane-wall.log`, `list-lane-wall-list-stats.tsv` |
| Rust checks (deck): `test ext_tests` 7 passed; `test xgrid` 188 passed, 0 failed, 2 ignored; clippy `-D warnings` exit 0; lint 8 of budget 8; `cargo fmt --check` (PC) exit 0; Python `test_idea.py` + `test_siglist.py` 32 passed, 4 skipped (posix-only) | green | `list-lane-checks.log` |
| Bug before the fix | the tie test on the old key: red; the ext path on a list that covers the grid from day 0: `index out of bounds: the len is 60 but the index is 18446744073709551604` at `tick/run.rs:1593` (an unsigned `day − START_DAY` underflow in `settle_tick`), fifteen of sixteen windows, `rc=101` — from the first wall run on srv (per-window rc in the checks log); the guard and the span clip are the fix | `list-lane-checks.log` |

Walls of the stages (final binary, load 3–8, nulls on): `batch-ext` per window 6.0–12.4 s (table 5–12 s inside), `xcols` families at once 45–47 s against 148 s one after the other in the first proof run (load 8–15 then, a different binary: not a paired measurement, say «about three times»).

## Weak points (what was not checked, and how this could mislead)

- **The equal result is a list made by phase 1 itself.** A new definition writes its own `sig_ms` (the trade the engine stands on: the first trade with that time) and `lp_e8`; the engine counts the rows it cannot stand (`list-stats.tsv`, a WARN line) but cannot say the author's level is the level he meant. A list with every candidate (the entry-rejected rows too) reproduces `kid` and `n_entry_rej`; a list of the traded rows only gives a compacted `kid` (part X: same walk, other labels, `n_entry_rej` 0).
- **A global list is not phase 1's stream in the warm-up days.** Span mode gives each window all rows of `[T0 + 14 d, last owned day]`; phase 1 makes a window's warm-up signals from the window's own short history, a list from the full history. The warm-up rows carry the owned flag off and enter the walk's «level used up» state, so a list and phase 1 can differ there by construction; the proof used per-window lists (window mode), which hides this. Not measured on a global list against phase 1.
- **The universe filter is silent but counted.** A coin outside a window's universe is dropped with a count in `siglist.txt`; in the proof and in the wall run the count was 0, so the behaviour was not exercised on real rows (only by the unit test and by the first wall run's engine refusal).
- **Rows outside days 14–74 of a grid are dropped by the helper, refused by the engine.** A signal near the end of day 73 may enter on day 74 (the engine books by entry day); phase 1 has the same property and the 16 windows pass.
- **One entry config, short side.** The proof is the u16 base line and the three filter lines of part X; a ladder exit (`lq`), line signals (`jw`, `lx ≠ 0`: the table builder refuses them), other entry lines are not checked.
- **Equality of the answer is on one feature (`mkt_state.py`, nulls on, seeded).** The sweep reads the tables and the imported column; equal tables give an equal answer by construction, so this checks the plumbing (set name, paths, windows), not a second property.
- **The walls are from a shared server** (other executors' load 3–15), one run each; the engine idle share of the batches 31–67 % (threads waiting for a CPU or a disk), of the sweep 10–51 %. The `xcols` three-at-once figure is not paired.
- **The binary must be built from this branch** (or master after it): an older binary refuses a repeated level id (part X) or silently orders ties the old way. `idea.sh` takes `BIN=` and does not check it.
- `batch-ext` keeps the engine's per-variant portfolio run (the engine refuses `P42_SIGSX_ONLY` with a list), so a list table costs more than a phase-1 `batch` with a warm signal cache would; measured 6–12 s per window, inside part X's 12–37 s per table.

## Development paths (what works, why, what next)

- **What works and why:** a signal list is the engine's input as it is: the entry, the lots, the ticks and the funding are derived from the tape per row, so any program that writes five columns is a level definition or a trigger; byte-equal tables mean the lane's sweep, nulls and answer are the same code on the same bytes. The cost is the batch of every window (6–12 s) and the native columns (45 s), not a build.
- **Next, smallest first:** (1) a global-list-against-phase-1 comparison on the owned days only (the warm-up difference above, measured); (2) a per-row cache keyed `(sym, sig_ms, lp_e8, id)` of lots, tapes and funding, so a list that shares most rows with a previous one hands the engine only the new rows (the table build is the largest term left, 142–156 s of 191–207 s); (3) a `cfg` column so one list serves several entry configs of a batch (part X's limit: one list per call); (4) list generators next to the lane: `idea.sh` for the idea of a trigger written in Python or numba that emits the five columns, with `dump_lists.sh` as the «old list, edited» start; (5) the same equality on windows that are not the 16, and on `lq` / ladder lines; (6) the family-wide null and the held-back windows (part W) before a screening «yes» of a new definition is read — a list lane raises the trial count again.
- **Outsiders kept alive:** the phase-1 `batch` mode (SIGSX_ONLY, no portfolio run) for lists, if the engine ever allows it; per-window parallel batches under one lock; the parallel native columns for every set (done here for all sets by `XCOLS_PAR`).

## Repro (srv)

```
bash tools/p42/tk1115/dump_lists.sh <bin> tools/p42/tk1115/sets/u16.base.txt <out>                      # phase 1's streams as lists: <out>/lists/<w>.csv
bash tools/p42/tk1115/prove_list.sh <bin> <out>/lists /data/tk1115/sets/u16 u16ll                      # the proof A (+ B with FILTER_LINES=<variants file>, FILTER_WINS="y10 m03")
SIGLIST=<epoch-ms list file> BIN=<bin> bash tools/p42/tk1115/idea.sh tools/p42/tk1115/examples/mkt_state.py   # list -> tables -> answer, one command
```

Binaries of the runs: `/data/tk1115ll/alpha-ll2` (md5 `73b8d610…`, the final tree's source), the first proof run used `/data/tk1115ll/alpha-ll` (`a990df9b…`, before the signal-day guard; the same A and B results). Engine under `/data/p42-engine.lock`, units `tk1115ll-*`, no `--store-verify`.

Chronicle line proposed for the card's owner (not added here: the Chronicle file is shared and an append from this branch would collide with the others): «TK-1115 LL: signal list → tables → answer, one command (`SIGLIST=<list> idea.sh <feature>`): phase 1's 16 streams (1 944 rows) fed back as lists give the u16 set 6 of 6 files md5-equal in 16 of 16 windows (the four moved-price windows included), the filter lines none / s0004 / h3n through a list equal phase 1 on y10 and m03, the lane's answer on the list-built set equals the one on u16 (28 lines); wall list → answer 219.8 s on 16 windows (target ≤ 12 min), a window table 6–12 s; `--ext-entries` now orders ties as phase 1 (`sort_tsigs`) and refuses rows outside grid days [14, 74) (a list from day 0 had panicked the portfolio in 15 of 16 windows). Not claimed: a list not made by phase 1, the warm-up days of a global list, the long side.» (measure, описательно)

## Key check (the verifier's finding on the list lane; added 2026-12-16)

Finding: a candidate whose `(sym, sig_ms)` is not in the ftab has no value, and no value PASSES a filter (`src/breakout/ftab.rs:246-249`, phase 1's rule, unchanged here). A list whose `sig_ms` do not meet the ftab therefore ran unfiltered, and only the meta `filter_[cands,dropped,no_key,no_value]` (`src/breakout/tick_cli/compute.rs:897`) counted it.

- **The rule, once:** `key_gap()` in `tools/p42/tk1115/idea_lib.py`: `no_key / cands > 1 %` is `!! WARN key check …` with the counts; `no_key == cands` is `!! FAIL …` and exit 2. Exactly 1 % does not warn (integer compare).
- **Lane (`idea.sh`):** the `plan` step reads two counters that already exist, no extra pass (0.033 s on the 16-window u16 run, measured on srv): the importer's `table rows without a value` over the table's `n_sig` (the feature column the mask or weight is made of; a NaN value is not counted) and, when the set's entry line carries `fa fo fv`, the engine's `filter_[…]` of every batch variant (`<set>/<window>/engine/*/meta.json`, found through the run's link to the batch). WARN goes to stderr and into the answer's head (from line 2 on); all missing exits 2 BEFORE the sweep is spent; `answer` also exits 2 on a plan that says «fail».
- **List build (`build_set.sh`, list mode):** after the list stats, `idea_lib.py keycheck --set-dir … --windows …` on the batches' `meta.json`; WARN passes through `idea.sh`'s grep of `list-build.log`; all missing exits 3 (as a missing list line does). It reads the batches, so a cached set warns again.
- **Tests:** `tools/p42/tk1115/test_idea.py`, 8 new (threshold at 1 % / 2 % / 100 %, plan WARN with counts and the answer head, quiet below, plan exit 2 with no plan written, answer exit 2, `keycheck` over engine metas, the link from the run to the batch, `build_set.sh` calls the rule before its exit); the 8 are red on the old module (10 failed with the old `idea_lib.py`, 2 of them only for the files missing in the scratch copy), 26 passed on the new.
- **Not checked:** no real filtered batch was run (no set on srv has a filter line; the engine counters were read from hand-made `meta.json` with the engine's key names); with `--ftab @hot` (the lane's batches) the keys are the engine's own, so a real `no_key > 0` there is not expected, the check is for a CSV ftab. A feature file that omits rows on purpose (a `values.csv` for part of the signals) now WARNs above 1 % although it is legitimate: the line says it, the run goes on.
