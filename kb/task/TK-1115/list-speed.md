# TK-1115 part LS — list lane speed: windows at once, row cache, lean bars (state at the context stop; resume from here)

Status: ROW CACHE + LEAN BARS PROVED BYTE-EQUAL (16 of 16 windows, three passes, section «Resume 2026-12-16 (proof and throughput)» below), throughput measured; the decoded-column lever and the profile counters are still open. Date 2026-12-16. Owner words: «а нахуя на это тратить 8 минут?)», «я хочу выбрать например новые признаки с новым кодом и чтобы это было невъебенно быстро», «уровни должны кешиться если значения не менялись», «ну и что что проход по тикам … их же не милиарды», «наверно у нас тики в одном датасете с другим мусором да?», «нужно не в секундах а в пропускной способности», «продолжить разработку в целм», «нагружай сервер по максимуму чтобы ускориться».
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

## What was changed (all on this branch; committed in the resume of 2026-12-16)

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

## Resume 2026-12-16 (proof and throughput) — branch `t3/tk1115-list-row-cache-lean-bars`

Binary: `/data/tk1115/alpha-ls-plain` (md5 `a54adfbd…`, built on srv from this tree before the `NO_LOCK` edit of `build_set.sh`: the edit touches no Rust), reference = the stored phase-1 set `/data/tk1115/sets/u16` and, for the changed list, the MASTER binary `alpha-m490` (no cache, no lean). Proof files: `kb/task/TK-1115/ls-proof/` (`A.tsv` per pass, gate logs, `timing3.out`).

**Byte-equal proof («измерено», 6 files × 16 windows against the reference, md5):**

| pass | what | result |
|---|---|---|
| `c16cold` | row cache empty, lean bars on, list = phase 1's own stream (1 944 rows) | **16 of 16 windows 6/6 equal**; cache: row miss 1 914, ext miss 1 943, cols miss 1 556, stored 5 413 (1.7 GB) |
| `c16warmv` | same list again, cache full, `P42_ROWCACHE_VERIFY=1` (EVERY hit recomputed and compared) | **16 of 16 equal**; 5 413 records verified, **0 differing**; hits row 1 914, ext 1 943, cols 1 556 |
| `c16modw` | a CHANGED list (`/data/tk1117/lists-mod`: 10 % of the rows dropped, 10 % with the level moved; 1 746 rows) on the warm cache, against the master binary's tables of the same list (`modref`, no cache, no lean) | **16 of 16 equal**; hits row 1 532 / ext 1 556 / cols 1 237, misses row 187 / ext 190 / cols 159, 71 hits verified, 0 differing |

The three passes also prove the lean bars: all three ran with `LEAN_BARS=1` against tables of the stored set / the master binary (which loads every coin's bars). Passes ran without the engine lock beside other jobs (owner order «нагружай сервер по максимуму чтобы ускориться»: correctness only, `NO_LOCK=1` of `build_set.sh`, 20 GB unit); sets in tmpfs. A first attempt (one 20 GB unit, tmpfs sets charged to it, master binary 3 windows at once) was killed by the cgroup OOM during the master reference; the chain was cut in two units (master reference 2 windows at once) and nothing else changed. Pre-check on srv after the last commit: `rowcache row_cache` tests 8 passed, 0 failed; `clippy -D warnings` exit 0 (it flagged the module doc list of `rowcache.rs`: fixed); `fmt` exit 0. Weak points left: the list that makes the engine read another coin's bars (a coin outside the list) is not covered, the sampled verify (every 50th hit) is the only guard against a change outside the key stamps, and no eviction of the cache.

**Throughput («измерено», srv, list → tables → native columns → answer in ONE command `SIGLIST=… idea.sh rh1_one.py`, 16 windows, lists/hour = 3 600 / wall; lock held by the lane; sets, work dir and the cache on tmpfs; page cache warm from the proof passes).** Machine NOT alone for most passes: «our CPU» is the unit's CPU seconds, «foreign» the rest of the machine's busy CPU seconds during the pass (other executors' runs, the build lock is not a guard against a run without it); a pass with foreign CPU over 6 % of ours is repeated once; **only the rows marked alone are clean walls**, CPU seconds compare in every case.

| # | pass | list (rows) | wall s | **lists/hour** | our CPU s | foreign CPU s | |
|---|---|---|---|---|---|---|---|
| ref | rehearsal TK-1116 row 9: master binary, windows one after another | old stream (1 944) / `oneday` (1 071) | 181.1 / 141.3 | 20 / 25 | — | load 3–7 | the number to beat |
| 1 | master binary, windows one after another, no cache | old stream | 165.7 – 519.0 (5 tries) | 6.9 – 21.7 | 794 – 862 | 171 – 1 697 | every try contaminated (the machine was never quiet with two other executors running): the wall is not usable, CPU 794–862 s is |
| 2 | new tools, `WIN_PAR=4`, lean off, no cache (the part-LS state) | old stream | **117.2** | **30.7** | 811 | 0 | alone |
| 3 | + lean bars | old stream | 106.0 (142.5 first try) | 34.0 | 619 (595) | 112 (459) | contaminated: CPU **−24 %** against 2 is the clean fact |
| 4 | + row cache, COLD (empty, fills 5 413 records) | old stream | **92.3** | **39.0** | 606 | 32 (5 %) | alone |
| 5 | row cache WARM, same list | old stream | **38.1** (51.5 first try) | **94.5** | 149 (134) | 92 (254) | contaminated: CPU **−75 %** against 4 |
| 6 | row cache warm, `oneday` (a subset of the old rows) | `oneday` | **27.7** | **130.0** | 119 | 0 | alone |
| 7 | row cache warm, the changed list (≈ 89 % hits) | 1 746 | **45.7** | **78.8** | 248 | 0 | alone |
| 8 | the same `oneday`, no cache (lean on) | `oneday` | **66.7** | **54.0** | 469 | 0 | alone: the control of 6 |

Reading («измерено» unless marked): on the same list a seen row costs no walk — warm CPU 134–149 s against 606–670 s cold (4.1–4.5×); the wall falls less (92 → 38 s) because what is left is the fixed part: the answer after the tables 6–9 s, the minute-bar load of the list's coins, one process per window, the table assembly. Against the rehearsal (20–25 lists/hour): **no cache 31–54 lists/hour** (windows at once + lean bars), **cold cache 39**, **warm same list 94**, **changed list on a warm cache 79**, **a subset list 130** (`oneday`: 27.7 s against the rehearsal's 141.3 s = 5.1×; its no-cache control, 66.7 s, is 2.1× faster than the rehearsal — windows at once and lean bars — and the cache adds 2.4× on top). The cold pass costs about 8 % CPU more than the pass with no cache (stores 1.7 GB); a list nobody has seen before gets only the first two levers, 31–54 lists/hour. Disk: the cache is ≈ 1.7 GB for the 16-window list (tmpfs here: srv `/` had 14 GB free, 97 % full), each set is 3.3 GB: a fresh list on disk needs both.

## Weak points (what was not checked)

- Byte-equal proof: done (section «Resume»), on the first key; the fix of the verifier's RETURN changed the key (below) and was re-proved on two windows only (section «Verifier RETURN»). The counters of the proof passes (row hit / miss 1 914, ext 1 943, cols 1 556, stored 5 413) are the `GATE counters:` lines of `ls-proof/chain1.out`, `chain2.out` and the `counters:` lines of `ls-proof/timing3.out`.
- Lean pass: a coin not in the list has empty bars; any read of them panics (loud), but a list that makes the engine read another coin's bars (a BTC regime key is kept, `BTCUSDT` is always loaded) is not covered by the u16 proof list.
- Row key stamps days `[d−8, d+7]` of the zip files and (since the fix) EVERY `.b42` of the job and `tick-sizes.csv` by size + mtime (`rowcache::bars_stamp`): a file rewritten in place with the same size AND the same mtime (a copy that keeps times) is still seen only by the sampled recomputation (every 50th hit); the stamp of the whole job's bar files means a rebuilt `.b42` of ANY coin starts the rows of that window over.
- Disk (fixed after the RETURN): one directory per binary `bin-<id>`, other binaries' directories and the old flat layout removed at start when nothing wrote in them for an hour, the current one capped at `P42_ROWCACHE_MAX_GB` (default 6 GB, oldest record by mtime first, down to 90 % of the cap). FIFO, not LRU: a hit does not refresh the mtime. A row record is its tape (≈ 0.3 MB average, 1.7 GB for the 16-window list of 1 944 rows).
- `WIN_PAR=4` walls are from a shared server (load 12–15 during the run).
- The row cache does not remove the minute-bar load of the list's coins nor the zone (`zone_at` needs bars; zone is part of the row key).

## Next (the exact next step first)

1. Done 2026-12-16 (see «Resume»): the byte-equal gate (cold, warm with every hit verified, a changed list against the master binary) and the throughput table. Still to repeat when the machine is quiet: pass 1 (master binary, windows one after another) and passes 3 and 5 have only contaminated walls; run `tools/p42/tk1115/timing_ls.sh` (srv, MemoryMax 40G, nothing else running, the engine lock free) and read `PASS … (alone)` lines.
2. The warm floor: a warm list of 1 944 rows still costs 38 s (tables 29 s: 134–149 CPU-s, answer 8.7 s). Profile one warm window (`perf`, as `/data/tk1117/prof/`), expected: minute-bar load of the list's coins, the zone (`zone_at` needs bars), one process start a window, `Table::from_body`. A bar cache per coin-day (not per row) is the next cache; the sweep + answer floor (6–9 s) is the lane's own and belongs to TK-1116.
3. Decoded-columns lever (the owner's question on the dataset and decode): decode is 19.5 % of the batch and 56 % of the native columns (perf above); with the row cache the decode is paid once per NEW row, so it matters for the cold part (a list of new levels: 31–54 lists/hour). Test: an opt-in plain-column file per (coin, day) beside the `.tk` (12 B a tick, `Tick` is `packed(4)` px i64 + ob u32), read in `TickStore::read_with` and in `xcols::read_day_file`; measure y10 batch and xcols cold / warm. Disk: 3 244 days × ~10 MB ≈ 34 GB for one list; srv `/` is 97 % full (14 GB free): not before the disk question is settled. Part 1 of this split (the plain tick cache in the store) is the other executor's.
4. Counters for the profile numbers still missing: `bytes` and rows of phase 2 in `LoadStat` / the `готово:` line; `dd` of a cached file and of a cold file for memory / disk bandwidth.
5. clippy `-D warnings` (`CHECK_HOST=srv vps-check.sh <tree> clippy`), `tools/lint-gate.sh`, `python tools/kb.py check`; Chronicle line (`python tools/chron.py add`); LAND by a verifier. Disk: `/data/tk1115/rc-ls1` (1.7 GB, the warm cache of the proof list) stays on srv for the next pass; the rest of the proof ran in tmpfs and is gone.

## Development paths (what works, why, what next)

- Works: windows at once (a table does not depend on the order or on the thread count: 16 of 16 md5-equal) halves the build wall; the CPU total (757 s) is the next bound, so the rest must come from doing less work: the row cache (no tick walk for a row seen before), the lean bars, one decode of a day shared by the batch and the native columns.
- The walk is 49 % of the batch CPU; a per-day min / max index (skip blocks of ticks that cannot touch a level or a stop) would cut the 2.6 M-tick walks of a row without changing a result: untested idea.
- Kept alive: `batch` mode with `P42_SIGSX_ONLY` for lists is not a lever (portfolio run 0.1–0.4 s); `WIN_PAR=1` stays the reference path.
