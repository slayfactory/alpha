# TK-1115 part PT — the serial end of phase 2 (table stage), profile and fix

Owner words: «сперва мы прокачиваем движок сильно» · «нужно не в секундах а в пропускной способности».
Type: run. Branch `t3/tk1115-phase2-tail-speedup`. Tools: `tools/p42/tk1115/tail_proof.sh` (`eq` / `time` / `prof`). Base: master `1c7918435` (list row cache + lean bars landed), binary `/data/tk1115pt/alpha-master-plain` md5 `f709c8e7…` (`vps-check bin`, no features).

## Step 1 — what runs on 1–2 threads at the end of phase 2 (измерено, srv, master + stage timers `P42_XTIMES=1` = `/data/tk1115pt/alpha-probe`, one run a window, no lock, load 1–6; stages, not walls)

The table stage of `breakout tick … batch` is: rows (`build_batch`, one `table::build` per distinct signal, `par_map` over 8 threads) → `Batch::from_built` (union table, serial) → `Batch::write` (serial: `xtable.json`, `xtable.bin`, `xtable.xm`, `xmask.bin`).

| window | rows stage wall | rows with < 3 in flight | from_built (serial) | write (serial; bin = bytes + file, map, lot index) | serial after the rows | heaviest rows (start) |
|---|---|---|---|---|---|---|
| y08 | 1.52–1.59 s | 0.15 s | 0.23–0.42 s | 0.40 s (bin 0.255 = 0.191 + 0.063; map 0.140; index 0.025) | **0.63–0.83 s** | MYXUSDT 0.65 s (0.51), ALPINEUSDT 0.59 s |
| wb | 2.62 s | 0.72 s | 0.92 s | 0.71 s (bin 0.552 = 0.480 + 0.072; map 0.160) | **1.63 s** | TUTUSDT 1.12 s, ARBUSDT 0.87 s, BRUSDT 0.93 s (starts at **1.69 s**) |
| fwd | 2.85 s | 1.68 s | 0.05 s | 0.26 s (bin 0.134, map 0.122) | 0.31 s | BTCUSDT 2.38 s and 2.21 s (both start at 0.47 s: the raw `.csv` days) |
| n1 | 0.83 s | 0.48 s | 0.02 s | 0.09 s | 0.11 s | AKEUSDT 0.82 s alone from 0.001 s |

Reading: the serial work after the rows is 0.63–0.83 s (y08), 1.63 s (wb), 0.31 s (fwd), 0.11 s (n1) — above the 0.2 s bar for three windows, so the fix is worth doing. Two terms: `from_built` copies 55–67 MB of ticks into a fresh `Vec` one row after another (fresh pages cost ≈ 5 µs a 4 K page on this box: `file` 55 MB takes 0.063 s, the `body_bytes` buffer 0.18–0.48 s); the write encodes the whole file into one buffer, then the map writes 7 M `put` calls through a 1 MiB `BufWriter`. A third term, a heavy row that starts late (wb BRUSDT at 1.69 s, fwd BTCUSDT at 0.47 s), is a scheduling term: `par_map` hands rows out in plan (time) order.

## What is built (commit 6e5639854; tests green on the first tree `breakout::xgrid::` 218 passed, 1 test assertion fixed after, see below)

1. `Batch::from_built_par`: pass 1 (serial, rows in order) lays out SIG rows, lots and the tick offsets exactly as the old append did; pass 2 copies the ticks by runs of rows on all threads into their own parts of the union array (`MaybeUninit`, one `set_len`), and frees the row tables on the worker that read them. Same bytes for any thread count.
2. `parwrite.rs`: a file is cut into pieces of ≈ 1 MiB (`cut`), workers deal them out by an atomic counter, encode into a reused buffer and `pwrite` at the offset (`write_pieces`); files under 8 MB stay on the calling thread. `Table::write_with / write_bin_with`, `map::write_map_with` use it; the row encoders `enc_sig / enc_lot / enc_tick / enc_fund` are the one source of the layout (`body_bytes` uses them too). `Batch::write_with(dir, threads)` is called by `hook`; `write` (threads 1) is as before. Lot index `build_idx_with` runs on all threads.
3. Heaviest rows first: `TradeSrc::day_weight` (size of the zip or csv of a day, a `stat`, 0 for sources with no files), `work_order`: the `2 × threads` rows with the biggest Σ weight of days `[day, day+3]` start first, the rest in plan order (the day-cache locality stays); results go back to their rows, so only the order of work changes.
4. `P42_XTIMES=1`: stage timers on stderr (rows stage with the heaviest rows and the time with fewer than 3 rows in flight, `from_built`, bin / map / index). No effect on any file.
5. Tests: `parwrite::tests` (3), `table_map_tests::the_piece_writer_is_the_sequential_writer` (bin = `body_bytes`, map = the pre-change writer kept as `map_image_ref`, for 1–8 workers and pieces of 1 byte to 1 MiB), `batch::tests::parallel_union_is_the_serial_union` (2–16 threads). Run: `vps-check test breakout::xgrid::` → first tree 218 passed, 1 failed (the new map test's own assertion `len > 512`, wrong for the empty table: fixed to `>= 512` in 6e5639854). **The tree of 6e5639854 had not finished its test run when this note was written: re-run `CHECK_HOST=srv bash tools/vps-check.sh <tree> test "breakout::xgrid::"` first.**

## Measured so far with the branch binary of the FIRST tree (`/data/tk1115pt/alpha-tail1`, md5 `90fb62044b4a…`: parallel union + piece writer, write on 1 thread, no lot-index threads, no row order)

- Tables byte-equal master vs branch: `tail_proof.sh eq` on **y08 and n1** (md5 of `xbatch.json`, `xmask.bin`, `xtable.json`, `xtable.bin`, `xtable.xm` with the mtime field zeroed): YES, YES (lists `04ea1c1a3271`, `80bc073c5384`). wb and fwd: not run.
- Stage timers (one run a window, load 3–6): `from_built` y08 0.075 s (was 0.23–0.42), wb 0.072 s (0.92), fwd 0.019 s (0.05); write (the log's «written in») y08 0.24 s (0.40), wb 0.25 s (0.71), fwd 0.15 s (0.26) — with the write still on ONE thread (`Batch::write_with` came after this binary).
- Not a timing: no lock held, box load 3–6; the paired walls are NOT measured.

## Not done (resume from here)

1. Re-run the unit tests of the committed tree (above) and `cargo clippy` for `src/breakout/xgrid` + `tick/src.rs` (`vps-check clippy`); the code of `write_with` threads, `build_idx_with`, `day_weight` / `work_order` has compiled nowhere yet.
2. Build the committed tree (`CHECK_HOST=srv BIN_OUT=/data/tk1115pt/alpha-tail2 ALPHA_COMMIT=<sha> bash tools/vps-check.sh <tree> binrel`), then `tail_proof.sh eq alpha-master-plain alpha-tail2 /dev/shm/tk1115pt/eq2 y08 n1 wb fwd` (systemd-run, MemoryMax=20G, no lock) → four `YES`; copy the pair files (`<root>/<w>/{m,b}/pair/`) to two directories per window and run `python tools/registry/guard.py equiv --new <b bin> --old <m bin> --scope tk1115-phase2-tail --pair <m pair dir> <b pair dir>` (×4) → the digest into the card as `Equiv: <sha of the last code commit> <digest>`.
3. Timing: `tail_proof.sh time <master> <branch> /dev/shm/tk1115pt/time4 y08 n1 wb fwd` under `systemd-run -p MemoryMax=20G` (it takes `/data/p42-engine.lock`, `PRIORITY=speed`; 3 rounds a window, order alternated; nothing else of ours on the box); report median wall per window and the stage timers (`tail_proof.sh prof`) for the new binary; thread count of the windows is 8. Base of the brief: y08 5.9 s; the thesis wants −0.35…−0.7 s a window.
4. Lists / hour: one list build (`build_set.sh`, warm cache) master binary vs branch, same list; `prof` of `list` mode shows the union-table share of the 16 windows (the profile note measured table stage 62 s of 117.6 s).
5. Card section and the kb check (`python tools/kb.py check`), then the report.

## Weak points (so far)

- The stage numbers above come from single lock-less runs on a shared server (load 1–6); they size the term, they are not a timing. The probe binary and the master binary were built by `vps-check` (`binrel` / `bin`), the same cargo command.
- `day_weight` is the size of the zip (or csv) of the day, a proxy for the length of the walk; fwd's raw `.csv` days are covered (csv size), tick-store-only days would give 0. Whether the 2 × threads first rows are the heavy ones is not checked (the timers print the heaviest rows of each run: compare their start with 0).
- Parallel writes of one file take the inode lock in the kernel (`ext4` / `tmpfs` buffered write): the gain of more writer threads is the encode part, not the copy to the page cache; the benches wrote to `/dev/shm` (tmpfs).
- The exit stage (0.27–0.45 s, the kernel freeing the pages) is untouched.
