# TK-1115 part LS — list lane speed: windows at once, row cache, lean bars (state at the context stop; resume from here)

Status: PARTLY DONE. Date 2026-12-16. Owner words: «а нахуя на это тратить 8 минут?)», «я хочу выбрать например новые признаки с новым кодом и чтобы это было невъебенно быстро», «уровни должны кешиться если значения не менялись», «ну и что что проход по тикам … их же не милиарды», «наверно у нас тики в одном датасете с другим мусором да?».
Nothing here is a trading reading: walls, md5s, perf shares and counts only.

## Measured (srv, 8 cores, load 5–15 from other executors, so walls are upper bounds)

| what | result (измерено) |
|---|---|
| Baseline, list → tables, 16 windows one after the other | 207.3 s (batches 155.6 + native columns 47.3 + checks), list → answer 219.8 s (`list-lane-wall.log`) |
| Windows at once, `WIN_PAR=4`, `JOB_THREADS=8`, each window = batch → its native columns → check, ONE engine-lock hold | **build wall 101.9 s** (1 944 list rows, phase 1's own lists); service CPU 12 min 37 s; memory peak **20.3 GB** (unit, 16 windows would peak at 71.8 GB per the critic: never above 6 at once); **16 of 16 windows, 6 of 6 files md5-equal to the stored set u16** (`/data/tk1117/proof-u16p4/A.tsv`, `/data/tk1117/par4.out` on srv). Load before the run 0.8, during 12–15. |
| Where the CPU goes, y10 batch (perf, flat, 999 Hz, `/data/tk1117/prof/rep-y10-batch.txt`) | tick walk `walk_tape` 25.7 % + `Cursor::next_tick` 20.0 % + `walk_lot` 3.3 % = **49 % walk**; **decode 19.5 %** (`store::decode` varint 10.4 % + zstd 9.1 %); minute bars (`bars42`) 6.5 %; kernel (`clear_page`, copy, faults) ~10 % |
| Same, y10 native columns (xcols, `rep-y10-xcols.txt`) | `read_day_file` 32.1 % + `store::decode` 15.8 % + zstd 8.7 % = **56 % decode** (the second decode of the same days, quantity block included); compute 15 % |
| Portfolio run of the list engine | 0.1–0.4 thread-s per window: **not a lever** (the idea to lift `P42_SIGSX_ONLY` with a list is dropped; measured from the logs of all 16 windows) |
| Ticks read, phase 1 of the list pass (all 16 windows, from the engine logs) | 1 043 day files, **920.7 M rows** (y10 123 files 103.8 M rows); the whole run opens 3 244 day files (phase 2 adds 2 201); rows of phase 2 not logged (по модели ≈ 2.9 G at 883 K rows a file; the critic counts 2.36 G distinct ticks). The walks visit each tick of a row's 3 days about 3 times: ≈ 15 G tick visits in ≈ 480 CPU-s = ~33 M visits/s/core. Bytes of the `.tk` files read and GB/s: **не посчитано** (needs the file sizes of the 3 244 files: add a `bytes` counter to `LoadStat`); hardware bandwidth of srv: **не посчитано** (no dd run yet) |
| Is a built level / signal cached across runs? | Before this work: **no**. Only the whole list set (`list_<sha8>`), the phase-1 signal cache (by config, not by row) and the parsed-day store (`.tk`) existed. |

## What was changed (all on this branch, uncommitted until the commit below)

| file | change |
|---|---|
| `tools/p42/tk1115/build_set.sh` | `WIN_PAR` (default 4 in list mode, 1 otherwise = the old sequence): `xargs -P` over the windows, heaviest first, one engine-lock hold, per window batch → native columns → check; `JOB_THREADS`, `XCOLS_THREADS`; prints `batches wall` / `native columns wall` as before |
| `tools/p42/tk1108/batch_bench.sh` | `LOCK_HELD=1` (caller holds the lock); `batch-ext` sets `P42_LEAN_BARS=1` (`LEAN_BARS=0` turns it off) |
| `src/breakout/rowcache.rs` (+ `rowcache/tests.rs`) | the per-signal row cache: `P42_ROWCACHE=<dir>`, kinds `Ext` / `Row` / `Cols`, key = the whole text of the row's values + config + stamps (size+mtime of every source day file, binary, bar cache), file keeps key + payload + checksum, sampled recomputation every `P42_ROWCACHE_VERIFY` hits (default 50), mismatch = error at the end |
| `src/breakout/tick/sigs.rs`, `tick/src.rs` | `ext_tsig` (one place of the ext TSig fields); `TradeSrc::day_stamp` (zip size+mtime; `None` for a live csv day or a test source) |
| `src/breakout/tick_cli/ext.rs`, `tick_cli.rs` | `ext_sigs_with(rc, …)`: a row with a record reads no day of ticks; `init_from_env` + summary line + error on a stale record; `P42_LEAN_BARS=1` with `--ext-entries` loads minute bars of the list's coins (+ BTCUSDT) only, the rest of the universe stays in place as `Sym::bare` (`data.rs`: `Sym::bare`, `load_files_keep`) |
| `src/breakout/xgrid/table.rs`, `batch.rs` | `Table::body_bytes` / `from_body` (the `xtable.bin` bytes as the payload); `row_build_with`: record of the one-signal table keyed by TSig + config + 16 day stamps |
| `src/breakout/xgrid/xcols.rs` | native columns rows from the cache (`cols_key`, `encode_cols` / `decode_cols`); BTC days read only for rows that miss; summary + error in `run` |
| tests | `rowcache` 5 tests, `ext_row_cache_gives_the_same_signals_without_reading_the_ticks`, `a_row_cache_payload_round_trips_the_one_row_table`, `a_row_cache_payload_of_the_native_columns_round_trips`: **8 passed, 0 failed** on srv (`CHECK_HOST=srv vps-check.sh <tree> test "-- rowcache row_cache"`); `cargo fmt --check` exit 0 |
| binary | built on srv from this tree before the relabel of comments: `/data/tk1117/alpha-rc-r2` (md5 `f69692d6…`); rebuild after the commit |

## Weak points (what was not checked)

- **The row cache and the lean pass have no byte-equal proof yet.** Only unit tests (payload round trips, the ext cache on a counting source). The gate is `prove_list.sh` with the new binary: cold (fills the cache) and warm (all hits) and lean on/off, md5 of 6 files × 16 windows against `/data/tk1115/sets/u16`.
- Lean pass: a coin not in the list has empty bars; any read of them panics (loud), but a list that makes the engine read another coin's bars (a BTC regime key is kept, `BTCUSDT` is always loaded) is not covered by the u16 proof list.
- Row key stamps days `[d−8, d+7]` of the zip files; a source changed outside them, or the minute-bar store behind the `.b42` references (only the cache directory's own stamp is in the key), is seen only by the sampled recomputation (every 50th hit).
- Disk: a row record is its tape (≈ 1 MB average, ≈ 1.5 GB for one 16-window list; srv `/` has 72 GB free); no eviction.
- `WIN_PAR=4` walls are from a shared server (load 12–15 during the run).
- The row cache does not remove the minute-bar load of the list's coins nor the zone (`zone_at` needs bars; zone is part of the row key).

## Next (the exact next step first)

1. On srv, under the engine lock, with a binary built from the committed tree: `P42_ROWCACHE=/data/tk1117/rc SETS_ROOT=/data/tk1117/sets WIN_PAR=4 bash tools/p42/tk1115/prove_list.sh <bin> /data/tk1115ll/dump16/lists /data/tk1115/sets/u16 u16rc1` (cold), again as `u16rc2` (warm); both must say 16 of 16 windows 6/6 equal; read the `rowcache` summary lines in `<set>/*/log` and the xcols outputs (hit counts, wall). Then `LEAN_BARS=0` against `1` on one window for the bar-load share.
2. List → answer before / after on two lists: phase 1's own (`/data/tk1115ll/dump16/lists`, SIGLIST dir) and a new one (`/data/tk1115ll/one-list.csv` minus every 4th row), `SET=` fresh names, `idea.sh tools/p42/tk1115/examples/mkt_state.py`; report ideas/hour for row 9 (3600 / wall s).
3. Decoded-columns lever (the owner's question on the dataset and decode): decode is 19.5 % of the batch and 56 % of the native columns (perf above). Test: an opt-in plain-column file per (coin, day) beside the `.tk` (12 B a tick, `Tick` is `packed(4)` px i64 + ob u32), read in `TickStore::read_with` and in `xcols::read_day_file`; measure y10 batch and xcols cold / warm. Disk: 3 244 days × ~10 MB ≈ 34 GB for one list: keep it per touched coin-day, not for the whole store. Expected, не посчитано: decode 39–57 ns a tick against 2 ns plain (critic).
4. Counters for the profile numbers still missing: `bytes` and rows of phase 2 in `LoadStat` / the `готово:` line; `dd` of a cached file and of a cold file for memory / disk bandwidth.
5. clippy `-D warnings` (`CHECK_HOST=srv vps-check.sh <tree> clippy`), `tools/lint-gate.sh`, `python tools/kb.py check`, Python tests untouched; Chronicle line (`python tools/chron.py add`).

## Development paths (what works, why, what next)

- Works: windows at once (a table does not depend on the order or on the thread count: 16 of 16 md5-equal) halves the build wall; the CPU total (757 s) is the next bound, so the rest must come from doing less work: the row cache (no tick walk for a row seen before), the lean bars, one decode of a day shared by the batch and the native columns.
- The walk is 49 % of the batch CPU; a per-day min / max index (skip blocks of ticks that cannot touch a level or a stop) would cut the 2.6 M-tick walks of a row without changing a result: untested idea.
- Kept alive: `batch` mode with `P42_SIGSX_ONLY` for lists is not a lever (portfolio run 0.1–0.4 s); `WIN_PAR=1` stays the reference path.
