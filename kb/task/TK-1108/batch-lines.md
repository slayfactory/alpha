# TK-1108 part B — entry-side batching: card lines (for the lead to append to `kb/task/TK-1108.md`)

Row: n/a — a tool; no trading claim. Metrics: n/a (speed and table equality only; no trade metric was computed). Window: the 16 K0N windows of `windows1107.sh` (y08…y12, m01…m06, wa, wb, wc, n1, fwd), short side, the K0N entry of the grid engine (`x_e25_cn`, `k5n_e25`).

## Algorithm

* Code: `src/breakout/xgrid/batch.rs` (+ `batch/tests.rs`), format section «Batch of entry configs» in `kb/task/TK-1108/format.md`, hook `P42_XBATCH=<dir>` (collector in `tick_cli/compute.rs`: 8 added lines), scripts `tools/p42/tk1108/batch_cfgs.py`, `batch_bench.sh`.
* `breakout tick --variants` with N entry lines (they may differ in the signal keys `nc24`, `e`, `natr_min`, … and in the feature filter `fa fo fv fu`; every table-level key must be equal, else the builder names the config and refuses) collects per variant what the engine passes to the portfolio (stream + `fu = 1` skip set) and after phase 2 builds ONE superset table.
* Union = distinct signals by the content of the engine's `TSig` (all fields except `lv`/`lv_n` without `lvs`, `deep`, `pa` — fields the table does not read and the signal cache does not store); rows in the engine order `sort_tsigs`; each config's stream is verified strictly increasing in it (else a named refusal). Each union row is built once by `table::build` itself (one call per signal, all threads over the rows), so lots, compressed tape, funding and the reference outcome are the single-table ones; a row that every config drops is built as a dropped candidate only (no tape walk).
* Per row two masks of `words = ceil(N/64)` `u64`: `in` (the signal is in config i's stream) and `drop` (config i has it as a dropped candidate, `fu = 1`; with `fu = 0` the row is simply not `in`), plus a class byte (OK / entry rejected / units bad / dropped-only, + the reference-entry flag). Files: `xbatch.json`, `xmask.bin`, `super/xtable.*` (the union as a plain table, deliberately unreadable by `Table::read(<batch dir>)`).
* The table of config i = `Batch::view(i)`: rows with `in` bit, dropped form where `drop` bit, rejected rows counted not written, `kid` renumbered by first appearance over the config's stream, lot / tick / funding offsets rebased, meta counters per config. Evaluator hook: `batch::read_table(<dir>, <entry id>)` is a drop-in for `Table::read` (a batch directory gives the view with the derived lot index; a single-table directory is read as before).
* Parity check in-process (`P42_XBATCH_CHECK=<scratch>`): the batch is written, read back, and every config's view is compared with `table::build` of the config alone: `xtable.bin` and `xtable.json` byte for byte, and the derived `LotIdx` of every lot.

## Measured (srv, 8 threads, engine lock held, signal cache warm; the srv was shared: load 4–10 during the runs)

Parity: **0 different** in 372 config-tables (16 windows × 2 configs = 32; 5 windows × 4 configs = 20; 5 × 8 = 40; 5 × 32 = 160 on the merged binary; 3 × 8 + 3 × 32 = 120 again on the final binary) — each byte-equal in `xtable.bin`, `xtable.json` and the lot index; the sets include `nc24` on/off (0 / 190000: the two streams overlap, y08 N = 4 has 430 stream rows and 129 union rows), 100k…450k, `e` 0.2 / 0.25 / 0.3, night `s0004` on/off, hot `h3n`, `fu = 0` and `fu = 1`. Unit tests (7 batch tests + the lead's): 49 passed on srv; clippy clean on srv; `cargo fmt --check` clean.

Rows (walked = signals with lots built; «single» = what N single tables walk): N = 2: union 86 / stream 172 on y08, walked 67 vs 121; N = 8 (y08): union 183, walked 144 vs 467; N = 32: y08 union 213, walked 175 vs 1 633 (9.3×), m03 234, 190 vs 1 990 (10.5×), wa 304, 216 vs 2 259 (10.5×). The four distinct `SigCfg` streams of the N = 8 y08 set sum to 320 rows, the union is 183: 43 % of the rows are shared across `nc24` / `e` values besides the full sharing across filters.

Wall of one whole `breakout tick` call (window → tables), median of 3 repetitions, seconds; `single` = one table per line (`P42_XTABLE`, the engine's own portfolio run per variant kept, as today), `single-lean` = the same with `P42_SIGSX_ONLY` (table work only), `batch` = `P42_XBATCH` + `P42_SIGSX_ONLY`, `batch-full` = batch with the engine's portfolio run kept:

| N | window | single | single-lean | batch | batch-full | table stage wall (phase 2): single-lean → batch |
|---|---|---|---|---|---|---|
| 2 | m03 | 12.3 | 13.2 | 8.1 | 8.0 | 7.1 → 3.3 |
| 2 | wa | 18.5 | 17.3 | 12.9 | 10.4 | 8.1 → 3.2 |
| 8 | m03 | 12.9 | 18.3 | 10.5 | 12.0 | 9.8 → 4.2 |
| 8 | wa | 24.8 | 20.9 | 12.4 | 17.2 | 10.8 → 4.5 |
| 32 | m03 | 31.3 | 30.9 | 8.7 | 11.6 | 25.5 → 3.7 |
| 32 | wa | 36.5 | 30.0 | 11.9 | 14.2 | 21.3 → 4.0 |

CPU (user + sys, s) at N = 32: single 206 / 182, batch 36.5 / 44 (m03 / wa) — 5× less; at N = 8: 64 / 75 → 35 / 42; at N = 2: 31 / 37 → 28 / 36. Engine idle share (of 8 threads): single N = 32 18–34 % idle (busy), batch 46–56 % idle: after the batch the call is bound by what is not table work (start-up and phase 1 from the signal cache, 4–9 s). The batch build alone (all threads, N = 32): 3.1 s y08, 3.0 s m03, 4.5 s wa; read back 0.3–0.5 s; the views of all 32 configs 1.0–2.3 s in total (0.03–0.07 s per config); the batch files 172–386 MB at N = 32.

Noise: the spread of a cell over 3 repetitions is up to ±30 % at N ≤ 8 (srv load), so the N = 2 and N = 8 cells say «about 1.5–2× faster»; N = 32 is 3–4× (whole call) and 5–7× (table stage) with spreads that do not overlap.

## Weak points

* Phase 1 is not batched: N = 32 here is 8 distinct `SigCfg` (nc24 × e), each its own phase 1 (served by the signal cache when warm; a cold `SigCfg` costs its phase 1). Only the table stage and the filter axes are shared.
* Rows are shared only between equal signal content. A different `e` changes `TSig::zone` (and the signal minute): such rows are separate rows even when the fill is the same; 43 % shared across the nc24 / e axes in the measured set, 100 % across filters. A key built on the entry decision (fill ms / price) instead of the content would share more (next step).
* The identity ignores `lv`, `lv_n`, `deep`, `pa` on the argument that the table and the base config do not read them (`lvs`, `lq`, line signals): true for `table::build`'s accepted configs, but it is an argument over the code, not a measured fact for a run with `lvs` (then `lv` stays in the key: tested).
* Parity compares the batch with the single `table::build` on the same streams; it does not re-prove the table against the engine (the lead's `xref` parity does that) and it takes the streams / skip sets as the engine hands them to the hook. The batch hook writes no `xref-*.csv` (`P42_XCELLS` is read by the single hook only).
* Timings are from a shared srv (load 4–10, other builds and runs) with a warm signal cache; no cold-cache batch run was timed. The wall of the call is now bounded by the start-up and phase 1 (4–9 s), so N = 2 gains little in absolute seconds.
* Memory: the collector copies each stream and skip set, the per-row tables of the whole union are alive until assembly (about the size of the final union table: 50–400 MB per window at N = 32).

## Development paths

* What works: one union table per window with masks; the view equals the single table to the byte; the table stage costs about the same for N = 8 and N = 32 (3–5 s) because the walked rows grow with the union, not with N.
* Next: (1) the evaluator reads batches — `batch::read_table(dir, id)` in `xgrid.rs::load_views` instead of `Table::read(&dirs[i])` (id = first token of `--entry`), and `--table <window>/batch` lists; (2) a mask-direct walk (skip the `view` copy) only if the copy ever shows up — it is 0.03–0.07 s per config today; (3) share rows across `e` by keying on the entry decision, which would raise the 43 %; (4) batch phase 1 itself (the candidate scan of the minute bars shared across `nc24` thresholds and `e` values) — the part that remains per `SigCfg`; (5) write `xref` per config in the batch hook if the trade-by-trade parity of the batch is wanted.
