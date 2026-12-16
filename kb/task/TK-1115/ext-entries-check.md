# TK-1115 part X — `--ext-entries` through `P42_XTABLE` / `P42_XBATCH`: is a level definition or a trigger an input file?

Status: measured on srv (windows y10, m03). First finding on master 846cffcbb: **different** (two columns). After the parser change on this branch (`ext.rs`, with its tests): **byte-equal** to phase 1, tables and batches, on both windows. The filtered tables and a filter batch are byte-equal too once one more line of `compute.rs` is removed (probe binary; that line is outside this task's file scope, so it is **not** in the branch).

Owner words: «в пробоя тоже можно переебать все сверху на голову при базовых устоях», «я хочу выбрать например новые признаки с новым кодом и чтобы это было невъебенно быстро». Source of the check: the turbo-critic record, part X («`--ext-entries` through `P42_XTABLE` on one window, with a signal list exported from an existing table: the table must come out byte-equal to the one phase 1 built»).

## Answer

| question | answer (измерено) |
|---|---|
| Does master's `--ext-entries` build, from the signal list of an existing table, the table phase 1 built? | **No.** A list with the table's `level` as `id` is refused at the parse (`ext-entries: строка 4: id 0 повторён`, 14 ms). With unique ids (row numbers) the table builds and differs from phase 1 in two SIG columns, `level` (198 of 199 rows) and `kid` (194 of 199); LOT, TICK, FUND byte-equal; `xtable.json` differs in `n_entry_rej` only (39 vs 0). |
| After the change in this branch? | **Yes, for the list of the phase-1 stream** (`P42_SIGSX` dump, every candidate): `xtable.bin` and `xtable.json` md5-equal to phase 1 on y10 (199 signals, 5.22 M ticks) and m03 (80 signals, 2.66 M ticks), from the branch binary. A list read back from the table (it has no entry-rejected rows) is accepted now but stays different in SIG `kid` (193 of 199 on y10, 76 of 80 on m03) and `n_entry_rej`: the table's `kid` is assigned before the entry decision (`table.rs:645`), so a list without the rejected rows renumbers it (`compact(kid_phase1) == kid_ext` in every row). |
| `P42_XBATCH` + `--ext-entries`? | **Equal.** y10, one list, batch directory md5-equal to phase 1's, every file (`xbatch.json`, `xmask.bin`, `super/xtable.bin`, `super/xtable.json`): two identical unfiltered lines (branch binary) and three filter lines none / `s0004` / `h3n` (probe binary). |
| Filtered tables through `--ext-entries`? | **Equal with one more deletion** (probe, not in the branch): y10 `x_e25_cn` (201 rows, 16 dropped) md5-equal to phase 1 and to the stored run7 table; m03 `x_e25_cn`; y10 `k5n_e25` (`h3n`). Cheap (4 lines), but in `compute.rs`, outside the files this task may edit. |
| So is a level definition or a trigger an input file? | Yes: any program that writes `id,sym,sig_ms,side,lp_e8` for ONE signal stream replaces phase 1; the engine re-derives the entry, both lots, the tick tapes, the funding rows and the reference run from ticks. Table build wall 30–40 s (y10) / 12–14 s (m03) on the shared srv, a batch of three configs 21 s, the same as phase 1 with a warm signal cache. One limit: one list serves every variant of a call (below). |

Unchecked, so not claimed: the long side (the table producer refuses it), other entry lines than `x_e25_cn` / `k5n_e25`, windows other than y10 / m03 for the equality (the stored lists of all 16 windows were only read for the id and price rules), a list that was not made by phase 1 (a new level definition: its `id` / `lp_e8` / `sig_ms` rules are the author's).

## What was changed (branch, `src` files: `src/breakout/tick_cli/ext.rs`, `src/breakout/tick_tests/ext_tests.rs`)

`parse_ext_entries` no longer refuses a repeated `id`. The only duplicate it refuses is a repeated **signal** `(side, sym, id, sig_ms)` (the same trade twice). Reason, measured on the 16 stored windows (`/data/tk1108/run7/tables/<w>/x_e25_cn`, 1 589 SIG rows): phase 1's `level` is the index of the level in the coin's level list, so it repeats across coins and the same level fires again (y10: 201 rows, 103 distinct `(sym, level)`, one level up to 9 times); repeated `(sym, level, sig_ms)`: 0 of 1 589.

**Deviation from the coordinator's second message (pair check with the price refused).** The message asked that a repeated `(sym, id)` with a DIFFERENT `lp_e8` be refused. This note's first version said «in phase 1 no pair has two prices» — that was read on y10 only and is **wrong across the 16 windows**: 5 of 891 `(sym, level)` pairs have more than one price (a level whose price moved between versions, one level, one walk key): y08 PUMPUSDT level 9 (2 rows, 5.96 bps), y09 XPINUSDT level 0 (5 rows, 5.76 bps), wa AKEUSDT level 21 (2 rows, 0.53 bps), wa ETHFIUSDT level 58 (5 rows, 14.69 bps), wb ETHFIUSDT level 26 (5 rows, 14.69 bps). A price check would refuse the exported phase-1 list of y08, y09, wa and wb, the list the change is made to accept; the engine's own walk key is `(sym, level)` with no price. So the check is **not** in the branch, and the test `ext_entries_list_exported_from_a_table_enters_with_repeated_levels` keeps a moved-price row as accepted. If a strict guard is still wanted (typo ids), it is one `HashMap<(Side, String, u32), i64>` in `parse_ext_entries` and a unit test; it must then be `lp_e8` within a stated tolerance, not equal, or those four windows stay out of reach.

Tests (`ext_tests.rs`): `ext_entries_file_parse_rules` — the old line that refused `1,A / 1,B` is replaced by the refusal of the same signal twice (`повторён`, also with a changed price) ; new `ext_entries_list_exported_from_a_table_enters_with_repeated_levels` — a list of seven rows from the shape of a stored table (repeated level on a coin, the same numbers on two coins, a long row, a moved price) enters with every row, and two signals made of the same `id` carry `level` 5 both.

## The filter (not in the branch)

`--ext-entries` refuses a feature filter (`compute.rs:68–90`: the array entry `(vs.iter().any(|(_, p)| p.filt.on()), "фильтр признаков fa/fo/fv")`). Probe binary `/data/tk1115x/alpha-bp` (md5 `741a4d520ccaf774acae50534052f2e5`) = the branch + that array entry deleted (a throwaway detached worktree, removed): the filter code after phase 1 (`skip_set`, `--ftab @hot` live columns) works on ext signals unchanged. Results with the list of the dump, `--ftab @hot`: y10 `x_e25_cn` `xtable.bin` `94d10b43…` = phase 1 = stored run7, `xtable.json` `8c1e6040…` equal (201 SIG, 370 LOT, 4 899 842 TICK, 6 023 FUND); m03 `x_e25_cn` `fa841019…` / `2f772712…` equal (82 SIG); y10 `k5n_e25` (`h3n`) `8821385d…` / `66f74b1b…` equal (205 SIG). To land it: delete those four lines in `compute.rs` and keep a test that an ext run with `fa=…` builds the same table as phase 1 (the three equalities above are the proof to port).

## Checks (srv, the final tree)

`cargo fmt --check` (PC) exit 0; `CHECK_HOST=srv bash tools/vps-check.sh "$PWD" test xgrid` 188 passed, 0 failed, 2 ignored; `test ext_tests` 5 passed (the touched module; `test xgrid` does not match its path); `clippy` (`-D warnings`) exit 0; `lint` «срабатываний 8, бюджет 8» exit 0; `python tools/kb.py check` 0 errors. The bug before the fix is row 3 (master, the real path: the list is refused); the old unit test asserted that refusal and is replaced.

## What was run

Master binary `/data/tk1115x/alpha-x` (846cffcbb, md5 `753d01e7…`); branch binary `/data/tk1115x/alpha-b` (md5 `ca8f9ffa6b8eaa15c8b59813a56af379`, `vps-check.sh binrel`, the branch tree with the two files above); probe `/data/tk1115x/alpha-bp`. Entry line `x_e25_nf` = the stored `x_e25_cn` of `/data/tk1108/x_entry.txt` without `fa=s0004 fo=hi fv=0.5 fu=1` (`tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.25 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5`). Windows y10 (`P42_T0` 2025-09-11, owned 2025-10-01..31) and m03 (2026-02-09, owned 2026-03-01..31), side short, 72 h horizon, graph `/data/p42-review/fx300rk-jw33-0221/graph.json`, 8 threads, under `/data/p42-engine.lock` (speed ticket, one engine run at a time). Every run (`/data/tk1115x/run_x2.sh`, `run_xb.sh`):

```
P42_T0=<w0> P42_SIDES=short P42_XTABLE=<out>/tables/<w> (or P42_XBATCH=<out>/batch) P42_XWIN=<w> P42_XOWN=<lo>,<hi> P42_XGRAPH=<graph> P42_XHORIZON_H=72 \
  <bin> breakout tick --cache <c> --trades <t> --variants <line file> --out <out>/engine/<w> --symbols "<syms>" --threads 8 --cap-gb 8 \
  --tick-store <ticks> --tick-store-cap-gb 2 --tick-store-min-free-gb 5 --graph <graph>  [--ftab @hot]  [ --sig-cache /data/p42-sigcache | --ext-entries <csv> ]
```

The signal list of the working route: `P42_SIGSX=0:9999` on the phase-1 run writes `<out>/engine/<w>/<id>/short-sigsx.csv` (`sym,level,sig_ms,dist_e8,level_px_e8,…`; the stream before the entry decision and before the filter), converted by

```
awk -F, 'NR==1{print "id,sym,sig_ms,side,lp_e8"; next}{print $2","$1","$3",short,"$5}' short-sigsx.csv > ext.csv
```

(`level_px_e8` = `side.s() · TSig::lp` = the real level price ×1e8; the list of the branch binary is byte-identical to the master binary's). The second route, a list read back from a table (`/data/tk1115x/export_sigs.py <table dir> <csv> level|row`: SIG section of `xtable.bin`, `lp_e8 = s · lp`), is what the turbo-critic asked for; it shows the causes. The table comparator is `/data/tk1115x/cmp_tables.py <dir A> <dir B>` (md5 of every file, then per section and field, first differing row); batches are compared as `find . -type f | sort | xargs md5sum` of both directories.

## Results (md5 and counts, измерено)

| # | window | table A | table B | `xtable.bin` | `xtable.json` | difference |
|---|---|---|---|---|---|---|
| 1 | y10 | stored phase 1, filtered `x_e25_cn` (`94d10b43…` / `8c1e6040…`) | master phase 1 rebuilt | equal | equal | control: the stored table is reproduced by master (201 SIG, 16 dropped, 370 LOT, 4 899 842 TICK) |
| 2 | y10, m03 | phase 1, `x_e25_nf` (`f6de8016…` / `ce5e36ce…`; m03 `b76d24fb…` / `1c8e78bc…`) | the same with `P42_SIGSX`; and the branch binary's phase 1 | equal | equal | controls: the dump changes nothing, a second run and the branch binary give the same bytes |
| 3 | y10 | phase 1 | master `--ext-entries`, list from the table, `id` = table `level` | — | — | refused at the parse: `id 0 повторён` (line 4) |
| 4 | y10 | phase 1 | master, list from the table, `id` = row number (`1bebb095…`) | different | different (`n_entry_rej` 39 vs 0) | SIG `level` 198 / 199 (first row 0: 2 vs 1), `kid` 194 / 199 (first row 2: 1 vs 2); LOT 398, TICK 5 222 968, FUND 6 545 rows equal |
| 5 | m03 | phase 1 | same as 4 (`b1b20009…`) | different | different (`n_entry_rej` 18 vs 0) | `level` 79 / 80, `kid` 77 / 80; LOT 160, TICK 2 661 376 equal |
| 6 | y10 | phase 1 | **branch**, list from the table, `id` = `level` (`6a41137b…`) | different | different (`n_entry_rej` 39 vs 0) | only `kid`, 193 / 199 (first row 6: 4 vs 3) |
| 7 | m03 | phase 1 | same as 6 (`bce3a0a7…`) | different | different (`n_entry_rej` 18 vs 0) | only `kid`, 76 / 80 (first row 4: 4 vs 2) |
| 8 | y10 | phase 1, branch binary (`f6de8016…` / `ce5e36ce…`) | **branch**, list from the dump, `id` = `level` (238 rows) | **equal** | **equal** | none: 199 SIG, 398 LOT, 5 222 968 TICK, 6 545 FUND |
| 9 | m03 | phase 1, branch binary (`b76d24fb…` / `1c8e78bc…`) | **branch**, list from the dump (98 rows) | **equal** | **equal** | none: 80 SIG, 160 LOT, 2 661 376 TICK |
| 10 | y10 | `x_e25_cn`, probe phase 1 (`94d10b43…` / `8c1e6040…`) | probe `--ext-entries` + `--ftab @hot`, dump list | **equal** | **equal** | none (= stored run7) |
| 11 | m03, y10 | probe phase 1 `x_e25_cn` m03 (`fa841019…` / `2f772712…`); `k5n_e25` y10 (`8821385d…` / `66f74b1b…`) | probe `--ext-entries`, dump list | **equal** | **equal** | none |
| 12 | y10 batch | phase 1 batch, 2 identical unfiltered lines (`xb_a`, `xb_b`; branch binary): `super/xtable.bin` `5e93f1e4…`, `super/xtable.json` `9e5600d6…`, `xbatch.json` `3bb8cc31…`, `xmask.bin` `a9a3b5d5…` | `--ext-entries` + `P42_XBATCH`, dump list (238 rows) | 4 of 4 files equal | | none |
| 13 | y10 batch | phase 1 batch, lines none / `s0004` / `h3n` (probe): `super/*` as row 12, `xbatch.json` `85f8cfe5…`, `xmask.bin` `f8e332d2…` (drop masks differ by config) | same, probe | 4 of 4 files equal | | none |
| 14 | y10 | master, list from the dump, `id` = row number (`faa5e141…`) | | different | equal | `level` 198 / 199, `kid` 197 / 199; the rest equal |

Wall (the run's own timer, shared box with load 7–10 and the checks' builds): table y10 phase 1 34–40 s, `--ext-entries` 30–37 s; m03 12–18 s and 11–14 s; batch y10 A 17.9 s / 17.4 s, batch F (three configs) 22.8 s / 20.9 s. `--ext-entries` has no phase 1 (no signal cache, no candidate pass: «фаза 1 готова за 4.7 с» on y10 is the day files read for the rows).

## Causes, from the code

1. **`level` and `id` were not the same kind of number.** `TSig::level` is the index of the level in the coin's list (`sigs.rs:403`); it repeats across coins and the same level fires again. The parser (`ext.rs`, was lines 76–78) refused any repeated `id`, so a list that kept phase 1's level numbers could not enter (row 3), and a list with row numbers made every signal its own level (rows 4, 5, 14): `level` changes, and `kid` (`table.rs:643–646`, the dense id of `(sym, level, own)`, the walk's «level used up» array) with it, so the walk of `xgrid` would not treat a second signal on a used level as the engine does. Everything else (lots, ticks, funding, `ref_net`, `ref_exit_ms`, `ent_day`, `flags`) is byte-equal in every case: the entry decision does not read `level`.
2. **`kid` is assigned before the entry decision.** `table.rs:645` takes `kids.entry(key).or_insert(nk)` for every signal of the stream; a signal rejected afterwards (`EntryDec::Reject`, `units` not ok) is not written but keeps its number. So phase 1's `kid` has gaps (y10: 101 distinct, maximum 126; m03: 40, maximum 45). A list read back from the table lacks those rows (39 on y10, 18 on m03: `n_entry_rej`), so its `kid` is the compacted numbering — checked: `compact(kid_phase1) == kid_ext` in all 199 + 80 rows (rows 6, 7). The dump has the rejected rows, so it gives the same `kid` and `n_entry_rej` (rows 8, 9).
3. **Filter.** `compute.rs:68–90` refuses `fa / fo / fv` with `--ext-entries`; every stored table is of a filtered line (`x_e25_cn`: `fa=s0004`, `k5n_e25`: `h3n`, `fu=1`), so the byte-equal check on the stored tables needs the filter lifted (the probe, rows 10–11) or the unfiltered line (rows 2–9).

## One list serves every variant of a call (limit for batches and for part L)

`--ext-entries` takes ONE file; `ext_phase1` hands the same rows to every job of the call. A batch of entry configs that differ in signal keys (`natr_min`, `nc24`, `e`, … — the lines of `/data/tk1108b/cfg8.txt`, `cfgv.txt`) gets one stream for all, so its batch is not phase 1's batch: those keys select the candidates in phase 1 (rows 12–13 therefore use configs of ONE stream: identical, or differing in the filter only). A batch whose configs have different streams needs a list per config: either one call per config (then the batch of the window is the union built by the caller: not done), or a `cfg` column in the file. Not made here (the file's format and `compute.rs` are outside this task's scope).

## What the list mode of `build_set.sh` / `batch_bench.sh` needs (part L's files, not edited)

`/data/tk1115/code/tools/p42/tk1115/build_set.sh` runs `tools/p42/tk1108/batch_bench.sh <bin> variants.txt <w> batch <out>`; to take a list it needs, per window:
1. a csv per window with the header `id,sym,sig_ms,side,lp_e8`, `side` = `short`, `id` = the level number of the coin (the same on every signal of the level), `sig_ms` in **grid ms** = epoch ms − `t0_epoch_ms` of the window (y10: 1757548800000, from `P42_WT0[w]`, a date at 00:00 UTC; the `xtable.json` field `t0_epoch_ms` is the same number) — an epoch-ms → grid-ms helper in the list writer (`sig_ms` is `TSig::ms`, the engine's own clock; the `xcols` imports use epoch ms, the list does not), `lp_e8` = the real level price ×1e8 (positive; the engine takes the frame sign from `side`);
2. the call with `--ext-entries <csv>` and **without** `--sig-cache` (refused together: `SIGC=` empty in `batch_bench.sh`, whose default is `/data/tk1108b/sigcache`) and without `P42_SIGSX_ONLY` (mode `batch` sets it; refused with ext — use the `batch-full` mode, which keeps the engine's per-variant portfolio run), and without a feature filter on the branch (the probe line, `compute.rs`, lifts that);
3. one variants line per list (or lines of one stream: rows 12–13), every day file of every row present in the tick store (`без суток` / `без сделки ≤ sig_ms` are counted in the log line `ext-entries short: строк …`, not failures — the run must be checked for zero);
4. the list for a **new** definition needs every candidate the definition produces, not only the ones that trade (the rejected rows hold `kid` numbers and `n_entry_rej`; a list without them differs from phase 1 in `kid` and `n_entry_rej` only, rows 6–7).

## Algorithm

One window, one entry line, short side. P = `breakout tick` with `P42_XTABLE` (or `P42_XBATCH`), phase 1 through `--sig-cache`. E = the same call with `--ext-entries <csv>`. The csv is the signal stream of P (the dump) or the SIG section of P's table. Compare: md5 of the table files (batch: every file of the directory); on a difference, section by section (header, SIG 72 B, LOT 68 B, TICK 48 B, FUND 24 B) and field by field to the first differing row.

## Weak points (what was not checked, and how this could mislead)

- Two windows (279 table signals, 238 + 98 dump rows), one entry line family, short side only. The counters of a signal on a day without a tape (`no_day`) and before the first trade of its day (`no_trade`) were zero (`ext-entries short: строк 238, сигналов 238, без суток 0, без сделки ≤ sig_ms 0`), so those paths were not exercised; how many signals share a millisecond with another trade was not counted (the equality over the rows covers whatever there was).
- The equal results are lists made by phase 1 itself. A new level definition writes its own `sig_ms` (the engine stands on «the first trade with time `sig_ms`») and `lp_e8`; whether the author's list lines up with the tape is the author's; the engine counts the misses.
- The 5 multi-price pairs are on windows not run here (y08, y09, wa, wb); the parse change accepts them by construction (no price rule), the byte-equality on those windows was not run.
- Rows 12–13 are batches of ONE stream; a batch of different streams is not expressible with one list (above).
- The probe binary differs from the branch by the deleted array entry only; row 10–11 prove the filter path, not a branch feature.
- The engine idle share and thread scaling were not measured; walls are an upper bound (shared box, builds running).
- `xcols.*` and the `xref-*.csv` files of the stored table directory are not written by `breakout tick`; not compared (a different stage).

## Development paths

- What works: the whole table path after phase 1 (entry decision, two lots, the compressed tick tapes, funding, the reference run, the filter skip set, the batch union and masks) is independent of how the signal stream was made; fed the same stream it returns the same bytes. A level definition or a trigger written as a list of `(coin, moment, level price, level number)` is therefore an input file, built in table-build time (12–37 s per window, under the engine lock), with no engine rebuild.
- Next: (1) lift the filter refusal in `compute.rs` with a test (probe rows 10–11 are the proof); (2) a per-config list (a `cfg` column or one file per variant) so a batch of different streams can come from lists; (3) `--ext-entries` with `--sig-cache` (a list is a signal stream; its cache key the file's hash), which makes a repeat of an unchanged list a table-only pass; (4) a writer from a candidate generator (Python / numba) to the csv with ALL candidates and the epoch → grid-ms helper, then the list mode of `build_set.sh` on part L's side; (5) the same equality on the 14 other windows, including y08 / y09 / wa / wb (multi-price levels), and a hand-made list of a different level definition to see the miss counters in use; (6) a strict guard against a typo id, if wanted, as a tolerance on the price, not equality (see the deviation above).
- Chronicle line proposed for the card's owner: «TK-1115 X: `--ext-entries` + `P42_XTABLE` / `P42_XBATCH`, y10 and m03: master 846cffcbb differs from phase 1 in `level` and `kid` (a repeated id was refused, `ext.rs`); with the parser change `xtable.bin` / `xtable.json` and the y10 batch are md5-equal to phase 1 from the dump list; filtered tables equal with the `compute.rs` refusal removed (probe) (измерено)».

Repro: `bash /data/tk1115x/chain5.sh` (branch binary, tables), `chain6.sh` (probe, filters), `chain7.sh` (batches); files on srv in `/data/tk1115x/` (`run_x.sh`, `run_x2.sh`, `run_xb.sh`, `export_sigs.py`, `cmp_tables.py`, `line-nf.txt`, `line-f.txt`, `line-k5.txt`, `batch-a.txt`, `batch-f.txt`, tables `p*`, `e*`, `eb*`, `pb-*`, `pf-*`, `ef-*`, `bp-*`, `be-*`, lists `*-sx*.csv`, the three binaries). Every number above is from those directories.
