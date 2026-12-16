# TK-1108 · table format `xgrid-table v1` (fixed 15.12.2026; changes go through a version bump)

One table = one **window** × one **entry config** (the keys that decide WHICH signals exist and WHERE each lot fills). Built by the engine itself (`P42_XTABLE=<dir> breakout tick …`, hook in `tick_cli/compute.rs`), read by `alpha breakout xgrid`. Exit keys and portfolio keys are NOT in the table: they are the variant. Prices are integers (×1e8, **frame** = `s·price`, short `s = −1`, favourable = frame up), times are engine ms (`TSig::ms` clock: ms from the window grid start `P42_T0`), money is `f64` only in the settlement (same operations as `settle_tick`).

Files in `<dir>/` (little-endian, fixed-width records, no padding tricks, no unsafe transmute: `to_le_bytes` / `from_le_bytes`):

| file | content |
|---|---|
| `xtable.json` | meta (also `syms`, the window's symbol names by index, and `params_debug`, the entry config the evaluator must be given with `--entry`): `format`, `window`, `t0_epoch_ms` (grid start, UTC), `side`, `own_lo` / `own_hi` (owned entry days, `YYYY-MM-DD`), `lat_ms`, `latx_ms` (`lat_exit_ms`), `slip_bps`, `x_side`, `horizon_ms`, `entry_line` (the engine variant line), `base_exit` / `base_port` (`Debug` of the base `ExitCfg` / `PortCfg` with the grid keys at their table values), `counts` (signals, dropped, rejected at entry, lots, ticks, funding rows, unresolved at horizon), `engine_md5` |
| `xtable.bin` | magic `XGT1`, `u32` version, `u32 n_sig, n_lot, n_tick, n_fund`, then the four sections in this order |
| `xcols.json` + `xcols.bin` (optional, written by the rule-column executor) | per-signal feature columns, same row order as `SIG` (see «Rule columns») |

## SIG — one row per signal that reached the portfolio loop (engine order = `port_sigs`, ties as the engine), 72 bytes

| field | type | meaning |
|---|---|---|
| `sig_ms` | i64 | `TSig::ms` |
| `lp` | i64 | frame level price (`TSig::lp`) |
| `unit_tp`, `unit_tr` | i64, i64 | `Units::v[U_TP]`, `Units::v[U_TR]` (NATR in the engine unit; `nat(k, x_m) = ea·v[k]·x_m / (SCALE·1000)`) |
| `ref_net` | f64 | the engine's net of this signal run alone (empty portfolio) under the **base exit config**; NaN when the engine did not enter. Self-check column: the evaluator at the base config must reproduce it |
| `ref_exit_ms` | i64 | the same, `exit_all` |
| `level` | u32 | `TSig::level` |
| `lot_lo` | u32 | index of lot 1 in `LOT` (lot 2 = `lot_lo + 1`); `u32::MAX` for a dropped signal |
| `kid` | u32 | dense id of the level key `(sym, level, own)` — the walk's «level used up» set is an array of generation stamps over `kid` |
| `ent_day` | i32 | epoch day (UTC) of lot 1's entry (month bucket of the trade) |
| `sym` | u16 | coin index of the window symbol list |
| `flags` | u16 | bit0 `DROPPED` (`fu`: a filtered candidate that stays in the stream), bit1 `WOULD` (dropped and would have entered: consumes its level), bit2 `OWNKEY` (`sw.own`, bit 31 of the level key), bit3 `OWNED` (lot 1's entry day is inside `own_lo..own_hi`) |
| `ref_kind` | u8 | exit kind code of the reference (`X_STOP` 0, `X_BE` 1, `X_TRAIL` 2, `X_FORCED` 3, `X_RETURN` 5, `X_TAKES` 13, other 99) |
| `pad` | 3 bytes | zero |

A signal the engine rejects before the portfolio loop can see it (`units` not ok, `EntryDec::Reject`, `ew = 0` old entry) is **not written** (counted in `xtable.json`): it changes no portfolio state in the engine either.

## LOT — two rows per accepted signal (lot 1, lot 2), 68 bytes

| field | type | meaning |
|---|---|---|
| `present` | u8 | 1 = the lot can exist. Lot 1: always 1. Lot 2: 1 when `e2 > 0` and the decision found a fill with lot 1 held open (`lot2_decision` with `lot1_exit = ∞`) |
| `imm` | u8 | lot 2 filled at lot 1's entry (`p ≥ lp − d` already) — it never cancels |
| `eod` | u8 | the tape ended before `horizon_ms`: a lot without a trigger exits `Forced` at `last` |
| `pre` | u8 | `rp` (TK-787): a take or return level was already touched between the signal and the fill, so the lot starts as touched (the engine's `pre_touch`); the kernel starts with `touched = pre != 0`. The `unres` flag of a lot is derived at read time (the walk stopped at the horizon with the tape still running: the evaluator flags it, never silently closes it); the meta carries its count as `n_at_horizon` |
| `entry_ms`, `p0`, `e` | i64 ×3 | fill time, frame price before slippage, frame entry price with the entry slippage (`e = p0 + frac(|p0|, slip_bps, 1e4)`) |
| `trig_ms` | i64 | lot 2: the tick ms at which `p ≥ lp − d` fired (cancel rule: `trig_ms + lat_ms ≥ lot1_exit` ⇒ cancelled; `imm` ⇒ never) |
| `last_ms`, `last_p` | i64 ×2 | last tick walked (the `Forced` exit) |
| `tick_lo`, `tick_hi` | u32 ×2 | slice of `TICK` |
| `fund_lo`, `fund_hi` | u32 ×2 | slice of `FUND` |

## TICK — the compressed tape of a lot, 48 bytes

A tick of the lot's tape (strictly after `entry_ms`, in tape order, `seq` = its index) is **stored** iff it can change what the engine's position state machine does, for every exit config of the supported set:

* `R` (bit0): it raises the running maximum `maxp` of the frame price (initial `maxp = p0`) — takes fill on it, `maxp` / breakeven / trail arming change on it;
* `A` (bit1): in the segment that starts at the last `R` / `T` tick it is a strict new minimum of the frame price — the only ticks that can be the first to cross a stop / breakeven / trail / return threshold (thresholds are constant inside a segment);
* `T` (bit2): the touch tick, the first tick with `p ≥ lp` (starts a segment: the return rule becomes active there);
* tick 1 after the entry is always stored (`R`/`A` as it qualifies).

Proof sketch (written out in `map.md`): inside a segment every threshold of the supported keys is constant, so the first crossing is a strict new minimum of the segment; the other ticks only matter for the exit fill, which is stored per tick (`xseq`, `xms`, `xp`).

| field | type | meaning |
|---|---|---|
| `seq` | u32 | tape index after the entry |
| `kind` | u8 | bit0 `R`, bit1 `A`, bit2 `T` |
| `ms`, `p` | i64 ×2 | tick time, frame price |
| `xseq`, `xms`, `xp` | u32, i64, i64 | the **exit fill** if this tick triggers an exit: the first later tick with `ms ≥ ms + latx` on the exit side (`bm == (s > 0)`, or any tick when `x_side = 0`); `xseq = u32::MAX` when none within the horizon. With `latx = 0` a tick on the exit side is its own fill (`xseq = seq`) |

Takes filled in the latency window are the `R` ticks with `seq < xseq` (the engine keeps filling takes while the exit is pending).

## FUND — funding rows with `entry_ms < f < last_ms` per lot, 24 bytes
`ms` (= `min·60000`), `rate_e8`, `mark` as `Fund` of the coin; settlement as `settle_tick` (strictly after entry, strictly before exit).

## What the evaluator takes from the variant (supported keys, v1)
Exit: `s`, `n_tp`, `t_low`, `t_high`, `q`, `tpg`, `tpk`, `be`, `bm` (0 / 1 / 2), `tr`, `a`, `rr`, `rf`, `rk`, `w2`. Portfolio: `c`, `m`, `mm`, `s_glob`, `w`, `ww`, `p`, `busy`, `reentry` (0 / 1 / 2). Everything else must equal the table's base config or the evaluator names the field and refuses (`map.md`).

## Rule columns (`xcols.*`, written by `breakout xcols`, `src/breakout/xgrid/xcols.rs`; v1 fixed 15.12.2026, the part-C executor extended the section as marked)
`xcols.json`: `{"format": "xcols v1", "rows": n_sig, "rows_key": …, "row_bytes": …, "cols": [{"name", "kind", "scale", "note"}, …], …counts}`; `xcols.bin`: `n_sig` rows (no header), each row the columns in `cols` order, little-endian, row `k` = row `k` of `SIG`. Kinds:
* `i32` (fixed point, `value = i / scale`; `i32::MIN` = unknown, `i32::MAX` = «never within the 24 h scan» for the age columns) — a value column; a rule is `col OP threshold` (a mask on the signal) and the `note` says when the value is known (at the signal, or at the fire column that carries its moment, e.g. `bc5m_dL_atr` at `bc5m_ms`);
* `fire_ms` (`i64` engine ms, `i64::MAX` = never) — the first moment the rule fires after the entry: an exit time that competes with the position's own exit, the earlier wins;
* **added by part C** `fill_ms`, `fill_p` (`i64`; the two columns that follow every `fire_ms` column as `<name>.fill_ms`, `<name>.fill_p`) — the exit fill of that fire: the first tick of the raw tape on the exit side (`x_side`, taker buy for a short) with `ms ≥ fire_ms + latx_ms`, engine ms and frame price e8 (`fill_ms = i64::MAX`, `fill_p = 0` = none up to `entry + horizon_ms`). The compressed tape of the table holds no tick at an arbitrary moment, so the fill is stored with the fire.
**Added by part C**, in `xcols.json`: `rows_key` (FNV-1a 64 of every row's `(sym name, 0, sig_ms le)` in order; `Xcols::check_rows(sigs, syms)` refuses a directory whose rows are not the table's), `row_bytes`, `scan_ms` (every rule scans 24 h after lot 1's entry — the 1D horizon; later = never), `tick_roots`, counts (`n_no_lot`: dropped signals, every column unknown / never; `n_missing_days`, `n_ref_after_sig`, `n_p0_differs`, `n_lot_beyond_scan`). Rows of dropped signals (`lot_lo = u32::MAX`) are unknown / never. All times are relative to lot 1 (`Lot::entry_ms`) or `sig_ms`; a rule that fires before the position exists never matters because the kernel compares with the position's own exit.
Reader: `Xcols::read(dir)` (native file + imported parts, merged by name), `check_rows` (every part), `col_i32(name)`, `fire(name) -> FireCol { ms, fill_ms, fill_p }` (columns, one slice per name; the fills by name), `fire_cols()`, `value(name) -> ValCol { scale, known_at, v }`, `value_cols()`, `known_at(name)`, `origin(name)`.

## Column registry, look-ahead classes and imported parts (TK-1112 part A; the file format stays `xcols v1`, the additions are optional keys)

**Registry.** The native columns are produced by families registered by name (`xcols.rs`: `FAMILIES` = `refs`, `bars`, `ages`, `btc_bounce`, `absorb`, `dies`, `burst`, `stuck`, `timers`). A family is `defs()` (name, kind, `known_at`, note per column) and `compute(SigCtx, Scratch, FamOut)`; the file order is the registry order (the value columns of the families in order, then the fire columns of the families in order, each with its two fills). A family writes into slices sized by its `defs()`; the framework asserts after every family that it wrote exactly the declared number of columns, so a column added in `defs` and not in `compute` (or the reverse) stops the run instead of shifting every later column (F4). A new native idea is one function plus one `Family` line; a spec key is not needed, the name of the column is the value of the existing key `xr`. `breakout xcols --check` compares the file's native columns (name, kind, scale in order) with the registry.

**`known_at` per column** in `xcols.json` (`cols[].known_at`): `signal` (the data used ends before `sig_ms`; may be an entry filter), `entry` (known at the fill of lot 1), `fire` (known only after the entry: the `bc*` and `age_*` value columns and every fire column). A mask on a value column (`ValTab::drop_mask`, the engine's `fa fo fv`) refuses a column that is not `signal`. The two references of the tape rules (`pre_atr1m_bps`, `pre_flow15_kusd`) are `signal` only while the file counts `n_ref_after_sig = 0` (0 of 1 589 rows in all 16 K0N windows, «измерено» on srv by the plugin review); a file with a larger count reads them as `entry`. A file written before TK-1112 has no `known_at`: the reader takes it from the registry by name.

**`checked` per column** (`cols[].checked`, F6): the column was compared trade by trade with the engine's own input. Native: the 14 fire columns of the TK-1108 rule parity (`CHECKED_AGAINST_ENGINE`; the other 101 are sweepable and were never compared). Imported: always false until the part C gate compares them. The run ledger counts the unchecked columns a run used.

**Imported parts** (`xcols.<tag>.json` + `xcols.<tag>.bin`, `plug.rs`): the same two-file format, values first, then fire triples; the meta carries `source` (kind `ftab` | `xe`, file, FNV of the file, rows matched / unmatched / repeated, table rows without a value, `asof` given or absent, fire moments beyond the 24 h scan, the comparison with a native column). Read by `Xcols::read(dir)` together with the native file, merged by name; a name in two files, another row count or another `rows_key` is an error. Fire columns bind to their fills by name (`<name>.fill_ms`, `<name>.fill_p`), not by the place after them. An imported fire column is the value of `xr` with no change in the spec, the kernels or the evaluator.

| import | engine input it reads | command | what is checked on the way |
|---|---|---|---|
| value columns | `--ftab <csv>`: `sym,sig_ms,<feature>…[,asof_ms]`, `sig_ms` in the engine's ms from the window's grid start, `{window}` in the path = the table's window | `breakout xcols --table … --from-ftab <csv> --ftab-names name[=native][:scale[:known_at]],… [--tag t]` | the engine's rules: an empty cell / `na` / `none` / `null` / `nan` = no value (unknown), a later row of the same key wins, a table row without a file row is unknown; `round(value × scale)` must fit an `i32`; `asof_ms` later than the signal (a `signal` column) or than the entry of lot 1 (an `entry` column) refuses the file |
| fire columns | `P42_XE <csv>`: `cell,sym,sig_ms,t_ms[,asof_ms]`, epoch ms, cell k = the k-th name | `breakout xcols --table … --ticks <root> --from-xe <csv> --xe-names name[=native],… [--tag t]` | the engine's rules: a repeated `(cell, sym, sig_ms)` is refused, a cell without a name is refused; the exit fill is the engine's external exit (`xcols::fire_fill` = `Ctx::fire`, from the moment and the raw tape); a moment later than 24 h after the entry is never; `asof_ms` later than the fire refuses the file |

`=native` compares the imported column with that column of the table (the three arrays of a fire column) and prints the equal / different rows. The exporter `breakout xcols --table … --ftab-cols a,b --out <dir>` writes the value columns as `<dir>/ftab-<window>.csv` (every row, `i / scale`, an unknown value an empty cell), the file the engine's `--ftab` reads for the same window, so a mask `fa=<name> fo fv` has an engine reference; `xgrid --xe-cols` is its twin for fire columns.

**Value-column reader** (`plug.rs`): `ValTab::from_xcols(&Xcols)` holds the value columns by name with scale and class; `value(col, row)` is the engine's `i / scale` (`None` = unknown); `drop_mask(name, hi, fv)` is the set of rows the engine's filter drops (`ftab::passes`: no value passes), as `u64` words, refusing a column that is not `signal`. Part B reads this for the mask axis.

**Run ledger** (`plug::ledger_line`, the trial counter inside the interface): every `xgrid` run writes `ledger` into `run.json` and appends the same compact line to `ledger.jsonl` beside the run output (the counter is not optional; `P42_XLEDGER`, when set, names another file and replaces that default; `run.json` key `ledger_file` says which): spec file and FNV, entry, windows, signals, `cells_written` (as written), `cells` (evaluated), `walks`, `distinct_result_vectors` (null with the reason: the evaluator does not hash its emitted records yet), the used `xr` columns by family (`columns_used`, `columns_used_by_family`), `unchecked_columns_used` with names, `imported_columns_used`, `imported_columns_without_asof_used`.

## The mapped table `xtable.xm` (`xgrid-map v2`, TK-1108 part T; code `src/breakout/xgrid/table_map.rs`)

A derived file beside `xtable.bin` / `xtable.json`: the same rows in their in-memory layout and the lot index already derived, so that the evaluator opens a table with an `mmap` and a header check instead of a file copy, a parse of every row and the derivation of the index (the three cost 2–8 s of every run on the 16 windows of the benches, more than the sweep). `Table::write` (so `P42_XTABLE` and the batch writer) writes it after `xtable.bin`; `alpha breakout xmap --table <dir>… [--threads N] [--force] [--check]` converts the tables that exist (a batch directory converts its `super/`; `--check` compares every converted map with the old files row by row). `Table::read` uses a map when there is one; `P42_XMAP=0` skips it; with no map it reads the old files as before. `xtable.bin` stays the source: the map can be deleted and rebuilt at any time, and nothing else (the Python tools, `xcols`, the batch) reads the map.

Little-endian; every section starts at a multiple of 64 bytes (the mapping is page-aligned); rows are `repr(C)`, their size and field offsets are asserted at compile time (`table_map.rs`).

| part | bytes | content |
|---|---|---|
| header | 512 | `XGM1`, `u32` version (2; version 1 had no modification time and is refused), `u64` layout print, `u64` FNV-1a of `xtable.json`, `u64` size of `xtable.bin`, `u64` probe of `xtable.bin` (FNV-1a of the size, the first and last 64 KB and three inner 4 KB blocks), `u64` modification time of `xtable.bin` in ns since the epoch, `u64` file size, 8 × (`u64` offset, `u64` count) |
| SIG | 72 × n | as the old SIG (the old record is already the `repr(C)` layout) |
| LOT | 72 × n | `present imm eod pre`, 4 zero bytes, then the six `i64` and four `u32` of the old LOT (the old record has the `i64`s at offset 4; here at 8) |
| TICK | 48 × n | as the old TICK |
| FUND | 24 × n | as the old FUND |
| lot index descriptors | 200 × n_lot | 12 × (`u64` element offset, `u64` count) into the arenas — `hd`, `rord`; `hp`, `smin`, `rb`, `nd`, `smin` level 1 and 2, `nd` level 1 and 2, `rp`; `rpo` — then `u32 t_ord`, 4 zero bytes. An absent lot has all-zero counts and `t_ord` 0 (the `LotIdx::default()`) |
| arena `u32` / `i64` / pair | 4 / 8 / 16 per element | the arrays of every lot, one after the other in lot order; a pair is `(i64 price, i32 ordinal)` and 4 zero bytes |

A map is refused, not used, when it does not belong to what is beside it or to the code that reads it: another version; another layout print (row sizes, byte order, the `(i64, i32)` tuple layout and a fingerprint of what `LotIdx::build` makes of a fixed tape, so a change of the index's meaning refuses every older map); a different `xtable.json` (hash); a different `xtable.bin` (size, probe and modification time, checked when the file is there; the time catches a rewrite in place that the probe's sample does not, such as one by a binary built before the map existed, which leaves `xtable.xm` standing; a copy of the directory that does not keep the times is refused too and converted again); a file whose size is not the header's; a section outside the file or misaligned; a lot whose tick or funding range is outside its section; an index array outside its arena. The message names the repair (`breakout xmap --table <dir>`); a stale map is never read silently and never rebuilt silently. A big-endian build, or one where the `(i64, i32)` layout differs, uses no map. Where `mmap` is not available (not unix) or fails, the same file is read whole into a page-aligned heap buffer: no parse and no derivation either. Not covered: the probe is a sample, so a rewrite of `xtable.bin` that keeps its size and its modification time (a writer that sets the time back, or a file system with a coarse clock and two writes inside one tick) is not seen; `Table::write` removes the map first and the converter takes the key of the bin before it reads the rows, so a bin written again during the conversion leaves a map that is refused; and a file truncated by another process while it is mapped (`SIGBUS`).

In memory the big arrays are `Col<T>` columns (`ticks` and the arrays of the lot index): a heap vector or a checked slice of the mapping, one pointer and length per read, shared by clones; a mutation copies a mapped column to the heap first. The row tables (`sigs`, `lots`, `fund`) are vectors copied out of the map at open (about 1 MB over the 16 windows).

## Derived index (not in the file)

`Table::read` builds `idx: Vec<LotIdx>` per lot from the stored ticks (`xgrid/index.rs`): the segment-head ordinals `hd`, the head minima `smin`, the running-max prices `rb`, the non-decreasing-minimum array `nd`, the R-tick list `rord` / `rp` (running-max updates by price), the first-touch ordinal `t_ord`, and block-minimum hierarchies `Hier` (blocks of 16) over `smin` and `nd`. It is rebuilt in a fraction of the load time and is why the file format did not change for the event kernel.

## Batch of entry configs (`xgrid-batch v1`, TK-1108 part B; code `src/breakout/xgrid/batch.rs`)

Many entry configs of ONE window in one directory (`P42_XBATCH=<dir> breakout tick --variants <N lines>`; the lines may differ only in the signal keys (`SigCfg`: `nc24`, `e`, `natr_min`, `t24`, …) and in the feature filter (`fa fo fv fu`: night `s0004`, hot `h3n`, …); every other key — `lat`, `ew`, `slip`, `e2`, the exit and portfolio keys — must be equal, or the builder names the config and refuses). The window's signals of all configs are one **union**: a signal is identified by the content of the engine's `TSig` (a different zone width `e` is another signal) except the fields the table provably does not read and the signal cache does not store (`lv` / `lv_n` without `lvs`, `deep`, `pa`), rows are in the engine order `sort_tsigs` (`ms`, line before zone, `dist`, `sym`, `level`; each config's stream is checked to be strictly increasing in it, else the builder refuses). Each distinct signal is built once, by `table::build` itself (one call per signal), so the lots, the compressed tape and the reference outcome are the single-table ones.

| file | content |
|---|---|
| `xbatch.json` | `format` = `xgrid-batch v1`, `n_rows`, `words`, `n_kid`, `tmpl` (the window `Meta` common to every config), `cfgs[]` in variant-file order: `id` (the variant id = the table id of the single hook), `params_debug`, `n_stream` (rows of its stream), `n_dropped`, `n_entry_rej`, `n_units_bad`, `n_ref_mismatch_entry` |
| `super/xtable.json` + `super/xtable.bin` | the union as a plain `xgrid-table v1` (SIG rows of every class, lots / ticks / funding only for the rows some config walks). NOT a table of any config: `Table::read(<dir>)` of the batch directory fails (no `xtable.*` there) on purpose |
| `xmask.bin` | magic `XGM1`, `u32` version (1), `u32 n_rows, words`, then `n_rows` records of `8 + 16·words` bytes: `cls` (`u8`, 7 pad bytes), `in` mask (`words` × `u64`), `drop` mask (`words` × `u64`); bit `i` of word `i/64` is config `i` |

`cls` (row `r`): low nibble = class — `0` OK (the engine enters, lots exist when some config walks the row), `1` entry rejected (`EntryDec::Reject`), `2` units not ok, `3` dropped by every config that has it and could not have entered (no lots, never walked); bit `0x80` = the engine's own single-signal run entered at another ms than the table (`n_ref_mismatch_entry`).

Masks: `in` bit `i` = the signal is in the stream the engine passes to the portfolio for config `i`; `drop` bit `i` = config `i` has it as a dropped candidate (`fu = 1`: the `skip` set; a config with `fu = 0` has the candidate removed from the stream, so its `in` bit is 0 instead).

**The table of config `i`** (`Batch::view(i)`, = `table::build` of the config alone, byte-equal `xtable.bin` and `xtable.json`): the rows with `in` bit `i`, in union order; a row with `drop` bit `i` is the dropped form (`flags` = `OWNKEY` | `DROPPED` | `WOULD` when class OK; no lots, `ref_net` NaN); a kept row of class 1 / 2 is not written (counted in `n_entry_rej` / `n_units_bad`); a kept class-0 row is copied with its two lots, the tick and funding slices re-laid in order (`tick_lo/hi`, `fund_lo/hi` rebased, an absent lot 2 stays all-zero), `lot_lo` renumbered; `kid` renumbered by first appearance among ALL rows of the config's stream (rejected and dropped ones take an id, as in the single build); `entry_line` = `id`, `params_debug` = the config's `Debug`, counters per config. The evaluator reads a batch through `batch::read_table(<dir>, <id>)` (a directory with `xbatch.json` → the view of `id`; any other directory → `Table::read`), or `Batch::read(<dir>)` once and `view(i)` per config.

Cost: phase 1 stays per distinct `SigCfg` (the signal cache serves repeats); everything after it — the entry decision, the two tape walks per lot, the reference run — is per **union row** and runs on all threads over the rows. A config pair that differs only in the filter shares every row.

## Rule exits in the evaluator (TK-1108, after the merge of part C)

Exit key `xr = <fire column of xcols>` (`none` = no rule; a name that is not a fire column is refused, naming the first columns). A variant with a rule exits at the earlier of the position's own exit and the rule. The reference is the **engine's external exit `xx`** (TK-951, `xe.rs`, `Pos::tz_due`), not the 1D / 2A scripts: the engine has the mechanism, so the grid is checked against it (the rule moment is written for the engine by `alpha breakout xgrid --xe-cols a,b,…`, file `P42_XE`).

Semantics (as the engine): the trigger is the first trade at or after the moment `F`; on that trade the stops and the takes are checked first, then the rule, and only then the return rule (so the return rule does not fire on the trigger trade); the exit order arrives `latx` later and fills on the first exit-side trade at or after `trigger + latx`; takes keep filling on the trades before the fill. The fill of a fire column is computed that way by the producer (`Ctx::fire`: trigger = first trade ≥ `fire_ms` after the entry, `fill_ms` / `fill_p` = first exit-side trade ≥ trigger + latx). This replaces the earlier definition «first exit-side tick ≥ `fire_ms` + latx», which equals it only when a trade happens at `fire_ms` (the first parity run: 1 656 of 11 200 trades differed by 25 – 7 000 ms for bar-close and timer rules, 8 after the change; the Python parity of the old fill columns in `xcols_parity.py` compares the old definition and no longer applies to `*.fill_ms` / `*.fill_p`, the value and fire columns are unchanged).

In the kernels (`kernel.rs`, `Rule`): own exit on the stored trades before `F`; the stored trades at exactly `F` are the first trades at or after it (own stop / takes, then the rule, return rule suppressed); a rule moment between stored trades starts the pending exit before the next stored trade (the omitted trades change nothing for the own state; the trigger trade is not stored, so the column's fill is used, takes fill on the R ticks before `fill_ms`); a lot whose first trade is at or after `F` (the second lot, which fills after the moment) opens and is closed at its first trade: its stored exit fill is used. The kind code is `X_RULE = 20`, printed `tx` (the engine's name). Segment kernel with a rule = the reference kernel; event kernel = the same search on a truncated view of the tape and the index (ticks before `F`), then the rule.
