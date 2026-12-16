# TK-1115 part X — `--ext-entries` through `P42_XTABLE`: is a level definition or a trigger an input file?

Status: measured on srv, two windows. Master 846cffcbb as it stands: **different** (two columns). With a one-line change in the parser: **byte-equal**, both table files, both windows.

Owner words: «в пробоя тоже можно переебать все сверху на голову при базовых устоях», «я хочу выбрать например новые признаки с новым кодом и чтобы это было невъебенно быстро». Source of the check: the turbo-critic record, part X («`--ext-entries` through `P42_XTABLE` on one window, with a signal list exported from an existing table: the table must come out byte-equal to the one phase 1 built»).

## Answer

| question | answer (измерено) |
|---|---|
| Does master's `--ext-entries` build, from the signal list of an existing table, the table phase 1 built? | **No, not byte-equal.** A list exported from the table with the table's `level` as `id` is refused at the parse (`ext-entries: строка 4: id 0 повторён`, 14 ms). With unique ids (row numbers) the table builds and differs from phase 1 in two SIG columns, `level` (198 of 199 rows) and `kid` (194 of 199); LOT, TICK, FUND sections byte-equal; `xtable.json` differs in one key, `n_entry_rej` (39 vs 0). |
| Does a one-line change make it byte-equal? | **Yes.** With the id-uniqueness check removed (experiment binary, a throwaway tree, never committed) and the list taken from the phase-1 dump `P42_SIGSX` (every candidate, the entry-rejected ones too), `xtable.bin` and `xtable.json` are md5-equal to phase 1: window y10 (199 signals, 5.22 M ticks) and window m03 (80 signals, 2.66 M ticks). |
| So is a level definition or a trigger an input file? | Yes after the change below: any program that writes `id,sym,sig_ms,side,lp_e8` replaces phase 1; the engine re-derives the entry, both lots, the tick tapes, the funding rows and the reference run from ticks. Table build wall is 37 s (y10) / 12 s (m03) on the shared srv, the same as phase 1 with a warm signal cache (the file path has no phase 1: «фаза 1 готова за 4.7 с» on the 199-row y10 run is the day files read for the rows). |

Unchecked, so not claimed: the long side (the table producer refuses it), other entry lines, other windows, a list that was not made by phase 1 (a new level definition: its `id` / `lp_e8` / `sig_ms` rules are the author's), the filtered entry lines (see «Filter»).

## What was run

Binary: master 846cffcbb, built on srv by `vps-check.sh binrel` → `/data/tk1115x/alpha-x` (md5 `753d01e7e4ec77525656ae96e4a7a0b6`, `--version` `alpha 846cffcbb`). Experiment binary `/data/tk1115x/alpha-xr` (md5 `030b8005d15b6f9561daa989f1e6c6b9`): the same tree in a throwaway detached worktree with this change only, removed after the build:

```
--- a/src/breakout/tick_cli/ext.rs   (parse_ext_entries)
-        if !ids.insert(row.id) {
-            bail!("ext-entries: строка {n}: id {} повторён", row.id);
-        }
+        ids.insert(row.id);
```

Entry line `x_e25_nf` = the stored entry line `x_e25_cn` of `/data/tk1108/x_entry.txt` without `fa=s0004 fo=hi fv=0.5 fu=1` (`tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.25 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240 nc24=190000 s=2.5`). Windows y10 (`P42_T0` 2025-09-11, owned 2025-10-01..31) and m03 (2026-02-09, owned 2026-03-01..31), side short, 72 h horizon, graph `/data/p42-review/fx300rk-jw33-0221/graph.json`, 8 threads, under `/data/p42-engine.lock` (speed ticket, one engine run at a time). The engine command of every run (`/data/tk1115x/run_x.sh`):

```
P42_T0=<w0> P42_SIDES=short P42_XTABLE=<out>/tables/<w> P42_XWIN=<w> P42_XOWN=<lo>,<hi> P42_XGRAPH=<graph> P42_XHORIZON_H=72 \
  <bin> breakout tick --cache <c> --trades <t> --variants <line file> --out <out>/engine/<w> --symbols "<syms>" --threads 8 --cap-gb 8 \
  --tick-store <ticks> --tick-store-cap-gb 2 --tick-store-min-free-gb 5 --graph <graph>  [ --sig-cache /data/p42-sigcache | --ext-entries <csv> ]
```

Phase 1 runs (P) take `--sig-cache`; `--ext-entries` runs (E) cannot (the engine refuses the two together). The signal list of the working route: `P42_SIGSX=0:9999` on the P run writes `<out>/engine/<w>/x_e25_nf/short-sigsx.csv` (`sym,level,sig_ms,dist_e8,level_px_e8,…`), converted by

```
awk -F, 'NR==1{print "id,sym,sig_ms,side,lp_e8"; next}{print $2","$1","$3",short,"$5}' short-sigsx.csv > ext.csv
```

(`level_px_e8` = `side.s() · TSig::lp` = the real level price ×1e8). The first route, a list read back from the table (`/data/tk1115x/export_sigs.py <table dir> <csv> level|row`: the SIG section of `xtable.bin` → `id,sym,sig_ms,side,lp_e8`, `lp_e8 = s · lp`), is what the turbo-critic asked for; it is the one that shows the two causes below. The table comparator is `/data/tk1115x/cmp_tables.py <dir A> <dir B>` (md5 of every file, then per section and per field, first differing row).

## Results (md5 and counts, измерено)

| # | window | table A | table B | `xtable.bin` | `xtable.json` | difference |
|---|---|---|---|---|---|---|
| 1 | y10 | stored phase 1, filtered line `x_e25_cn` (`/data/tk1108/run7/tables/y10/x_e25_cn`, `94d10b43…` / `8c1e6040…`) | master phase 1 rebuilt (`pf-y10`) | equal | equal | control: the stored table is reproduced by master 846cffcbb (201 SIG rows, 16 dropped, 370 lots, 4 899 842 ticks) |
| 2 | y10 | phase 1, `x_e25_nf`, plain (`f6de8016…` / `ce5e36ce…`) | phase 1 with `P42_SIGSX` | equal | equal | control: the dump changes nothing, a second phase-1 run is identical |
| 3 | y10 | phase 1 `x_e25_nf` | `--ext-entries`, list from the table, `id` = table `level`, master | — | — | refused at the parse: `id 0 повторён` (line 4), `ext.rs:76–78` |
| 4 | y10 | phase 1 `x_e25_nf` | `--ext-entries`, list from the table, `id` = row number, master (`1bebb095…`) | different | different (`n_entry_rej` 39 vs 0) | SIG `level` 198 / 199 rows (first row 0: 2 vs 1), SIG `kid` 194 / 199 (first row 2: 1 vs 2); LOT 398, TICK 5 222 968, FUND 6 545 rows byte-equal |
| 5 | m03 | phase 1 `x_e25_nf` (`b76d24fb…` / `1c8e78bc…`) | same as 4 (`b1b20009…`) | different | different (`n_entry_rej` 18 vs 0) | SIG `level` 79 / 80, `kid` 77 / 80; LOT 160, TICK 2 661 376, FUND 0 byte-equal |
| 6 | y10 | phase 1 `x_e25_nf` | experiment binary, list from the table, `id` = table `level` (`6a41137b…`) | different | different (`n_entry_rej` 39 vs 0) | only SIG `kid`, 193 / 199 rows (first row 6: 4 vs 3); `level` now equal |
| 7 | m03 | phase 1 `x_e25_nf` | same as 6 (`bce3a0a7…`) | different | different (`n_entry_rej` 18 vs 0) | only SIG `kid`, 76 / 80 rows (first row 4: 4 vs 2) |
| 8 | y10 | phase 1 `x_e25_nf` (`f6de8016…` / `ce5e36ce…`) | **experiment binary, list from the `P42_SIGSX` dump, `id` = `level`** (238 rows) | **equal** | **equal** | none: 199 SIG, 398 LOT, 5 222 968 TICK, 6 545 FUND rows byte-equal |
| 9 | m03 | phase 1 `x_e25_nf` (`b76d24fb…` / `1c8e78bc…`) | same as 8 (98 rows) | **equal** | **equal** | none: 80 SIG, 160 LOT, 2 661 376 TICK rows byte-equal |
| 10 | y10 | phase 1 `x_e25_nf` | master, list from the dump, `id` = row number (`faa5e141…`) | different | equal | SIG `level` 198 / 199, `kid` 197 / 199; the other sections byte-equal |

Wall per table build (the engine's own `run_x.sh` line, load of the shared box 7–10): y10 phase 1 34–40 s, y10 `--ext-entries` 30–40 s, m03 phase 1 12–14 s, m03 `--ext-entries` 11–13 s. The producer pass of the brief's base (89–105 s, `xcols`) is a different stage; this note times the table build only.

## Causes, from the code

1. **`level` and `id` are not the same kind of number.** `TSig::level` is the index of the level in the coin's level list (`sigs.rs:403`, `levels[sg.level]`): it repeats across coins and the same level fires again. In the stored y10 table 201 rows hold 103 distinct `(sym, level)` pairs, 32 distinct `level` values, one level up to 9 times (every pair has one price, no pair has two). `parse_ext_entries` (`ext.rs:76–78`) refuses a repeated `id` anywhere in the file, so a list that keeps the phase-1 level numbers cannot enter (row 3), and a list with row numbers as ids makes every signal its own level (rows 4, 5, 10): the `level` column changes, and `kid` (`table.rs:643–646`, the dense id of `(sym, level, own)`, the walk's «level used up» array) changes with it, so the walk of `xgrid` would not treat a second signal on a used level as the engine does. The remaining table (lots, ticks, funding, `ref_net`, `ref_exit_ms`, `ent_day`, `flags`) is byte-equal in every case: the entry decision does not read `level`.
2. **`kid` is assigned before the entry decision.** `table.rs:645` takes `kids.entry(key).or_insert(nk)` for every signal of the stream, then the signal may be rejected (`EntryDec::Reject`, `units` not ok) and is not written. So the phase-1 `kid` has gaps (y10: 101 distinct kids, maximum 126; m03: 40 distinct, maximum 45). A list read back from the table lacks the rejected signals (39 on y10, 18 on m03: `n_entry_rej`), so its `kid` is the compacted numbering: `compact(kid_phase1) == kid_ext` holds in all 199 + 80 rows (rows 6, 7). A list that has the rejected rows too — the `P42_SIGSX` dump is the stream before the entry decision — gives the same `kid` and the same `n_entry_rej` (rows 8, 9).
3. **Filter.** `--ext-entries` refuses `fa / fo / fv` (`compute.rs:68–90`, «фильтр признаков»). The stored tables are all of the filtered line `x_e25_cn` / `k5n_e25` (`fa=s0004` or `h3n`, `fu=1`: 16 DROPPED rows in y10 that stay in the stream and use up levels). The ext path cannot rebuild them, so the byte-equal check uses the same line without the filter. Under the grid engine a feature filter is a mask over the rows of a table, so an ext table does not need one; the filtered tables of the 16 windows stay as they are.

## The change to ask for (not made here: no `src` edit in this task)

`src/breakout/tick_cli/ext.rs`, `parse_ext_entries`: replace the global id-uniqueness check by a check on the pair, a repeated `(sym, id)` with a different `lp_e8` refused (in phase 1 no pair has two prices), the same `(sym, id)` with the same `lp_e8` accepted as the same level firing again; update the line of `ext_entries_file_parse_rules` (`src/breakout/tick_tests/ext_tests.rs:141`) that expects «повторён» for `1,A / 1,B`. The experiment above removed the check altogether and proved rows 8 and 9; the pair check is stricter and not yet run. A test with a repeated level should be added (two rows of one `(sym, id)`: one `kid`). The doc line of `ExtRow` («id — номер уровня») already says what the field is. For a new level definition the author writes one `id` per level of a coin, and the same `id` on every signal of that level.

## Algorithm

One window, one unfiltered entry line, short side. P = `breakout tick` with `P42_XTABLE`, phase 1 through `--sig-cache`. E = the same call with `--ext-entries <csv>`. The csv is the signal stream of P (the dump) or the SIG section of P's table. Compare: md5 of `xtable.bin` and `xtable.json`; on a difference, section by section (header, SIG 72 B, LOT 68 B, TICK 48 B, FUND 24 B) and field by field to the first differing row.

## Weak points (what was not checked, and how this could mislead)

- Two windows, one entry line, short side only: 279 signals, 7.9 M ticks. The counters of a signal on a day without a tape (`no_day`) and before the first trade of its day (`no_trade`) were zero here (`ext-entries short: строк 199, сигналов 199, без суток 0, без сделки ≤ sig_ms 0`), so those two paths were not exercised; how many signals share a millisecond with another trade was not counted (equality over 279 signals covers whatever there was).
- The equal result is a list made by phase 1 itself. A new level definition writes its own `sig_ms` (the trade the engine stands on: «the first trade with time `sig_ms`») and `lp_e8`; whether the author's list lines up with the tape is the author's, and the engine counts the misses (`без суток`, `без сделки`) instead of failing.
- The experiment binary removes the check altogether; a list with the same `id` and two different prices is accepted there. The pair check proposed above was not run.
- The 39 / 18 entry-rejected rows are part of the list in rows 8 and 9; a list read back from the table never has them, so the table-read route stays different in `kid` and `n_entry_rej` even with the fix (rows 6, 7). The route to use is the dump of the phase-1 stream, or any generator that emits every candidate.
- The engine idle share and the thread scaling were not measured; the box was shared (load 7–10), the walls are an upper bound.
- `xcols.*` and the `xref-*.csv` files that sit in the stored table directory are not written by `breakout tick`; they were not compared (a different stage).

## Development paths

- What works: the whole table path after phase 1 (entry decision, two lots, the compressed tick tapes, funding, the reference run) is independent of how the signal stream was made; fed the same stream it returns the same bytes. A level definition or a trigger written as a list of `(coin, moment, level price, level number)` is therefore an input file, built in the table-build time (12–37 s here, under the engine lock), with no engine rebuild.
- Why it fails today: the parser's rule «one id per row» is a rule about the file, not about the engine; the engine's own key is `(sym, level)`.
- Next: (1) the pair check in the parser and the repeated-level test (small, unit-tested, then rows 8–9 re-run with the real binary); (2) a writer that turns a candidate generator (Python, numba) into the csv with all candidates, rejected ones included, and a one-command «list → table → sweep» on top of part L; (3) the same check on three more windows and on `k5n_e25` (its filter off), then on a hand-made list from a different level definition, to see the miss counters in use; (4) `--ext-entries` and `--sig-cache` together (a list is a signal stream; its cache key would be the file's hash), which would make a repeated build of an unchanged list a table-only pass; (5) the filtered lines: the superset table and the masks of `batch.rs` carry the filter, so the filtered stored tables are not needed as ext targets.
- Chronicle line proposed for the card's owner: «TK-1115 X: `--ext-entries` + `P42_XTABLE`, y10 and m03, unfiltered line `x_e25_nf`: from the table's own list with master 846cffcbb the table differs in `level` and `kid` (ids must be unique per row, `ext.rs:76–78`); with the check removed and the list taken from the `P42_SIGSX` dump `xtable.bin` and `xtable.json` are md5-equal on both windows (измерено)».

Files on srv: `/data/tk1115x/` (`run_x.sh`, `run_x2.sh`, `chain1.sh`…`chain4.sh`, `export_sigs.py`, `cmp_tables.py`, `line-nf.txt`, `line-f.txt`, the tables `p-*`, `p2-*`, `e-*`, `eb-*`, `eb2-*`, `e2row-*`, `pf-y10`, the lists `*-sx*.csv`, `*-p-*.csv`, the two binaries). Every number above is from those directories.
