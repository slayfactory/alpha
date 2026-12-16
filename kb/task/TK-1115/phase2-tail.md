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
5. Tests: `parwrite::tests` (3), `table_map_tests::the_piece_writer_is_the_sequential_writer` (bin = `body_bytes`, map = the pre-change writer kept as `map_image_ref`, for 1–8 workers and pieces of 1 byte to 1 MiB), `batch::tests::parallel_union_is_the_serial_union` (2–16 threads). Run: `vps-check test breakout::xgrid::` → first tree 218 passed, 1 failed (the new map test's own assertion `len > 512`, wrong for the empty table: fixed to `>= 512` in 6e5639854). **Tree of 6e5639854: `vps-check test breakout::xgrid::` → 219 passed, 0 failed, 2 ignored (измерено); clippy not run.**

## Measured so far with the branch binary of the FIRST tree (`/data/tk1115pt/alpha-tail1`, md5 `90fb62044b4a…`: parallel union + piece writer, write on 1 thread, no lot-index threads, no row order)

- Tables byte-equal master vs branch: `tail_proof.sh eq` on **y08 and n1** (md5 of `xbatch.json`, `xmask.bin`, `xtable.json`, `xtable.bin`, `xtable.xm` with the mtime field zeroed): YES, YES (lists `04ea1c1a3271`, `80bc073c5384`). wb and fwd: not run.
- Stage timers (one run a window, load 3–6): `from_built` y08 0.075 s (was 0.23–0.42), wb 0.072 s (0.92), fwd 0.019 s (0.05); write (the log's «written in») y08 0.24 s (0.40), wb 0.25 s (0.71), fwd 0.15 s (0.26) — with the write still on ONE thread (`Batch::write_with` came after this binary).
- Not a timing: no lock held, box load 3–6; the paired walls are NOT measured.

## Final tree: checks, equality, timing, lists / hour (second executor, 16.12; branch `t3/tk1115-phase2-tail-v2`)

Code of the final tree = `a11acff82` (6e5639854 + two clippy fixes: an `unused_imports` of `build_idx` in the non-test build, a `len_zero` in `batch/tests.rs`, one rustfmt line). `src/` is identical in every later commit (`git diff a11acff82 HEAD -- src` is empty). Binary `/data/tk1115pt/alpha-tail2-plain.ecc06e9f` (`vps-check bin`, no features, the same command as master's `alpha-master-plain.f709c8e7` = master `1c7918435`; master's `src/` has not moved since: `git diff 1c7918435 master -- src Cargo.*` is empty).

1. **Checks (измерено):** `vps-check . all breakout::xgrid::` on the tree `a11acff82`: fmt, clippy `-D warnings`, tests — green (`cargo test` 1151 passed, 0 failed, 7 ignored; the 219 `xgrid` tests among them).
2. **Equality (измерено):** `tail_proof.sh eq` master vs branch, the md5 of `xbatch.json`, `xmask.bin`, `xtable.json`, `xtable.bin`, `xtable.xm` (mtime zeroed): **y08 YES, n1 YES, wb YES, fwd YES** (5 of 5 files each, lists `04ea1c1a3271`, `80bc073c5384`, `bc28e4b68f08`, `cf6ce6e13e70`; `phase2-tail/eq2/`). Formal gate `guard.py equiv` (private ledger, scope `tk1115-phase2-tail`, 4 pairs, 20 files, new `ecc06e9f…` old `f709c8e7…`): **digest `1e11e07d95624da089a9e1b85b05cf7f`** (`phase2-tail/equiv/equiv.json`). Lists in the list lane: 16 of 16 windows equal by coin name in 6 of 6 pairs, answer md5 equal 6 of 6 (item 4).
3. **Timing, the engine lock held (exclusive, alone on the box; `tail_proof.sh time`, systemd-run `MemoryMax=20G`, m/b alternated, 1 untimed warm-up + rounds: y08 and wb 9 rounds (3 + 6), n1 and fwd 9 rounds (3 + 6); records `time4/ time5/ time6/`, medians `python phase2-tail/med.py <tsv>…`):**

| window | wall master → branch (median) | median of the pair differences | branch faster | table stage = engine's «built in» + «written in», master → branch | stage pair difference | branch faster |
|---|---|---|---|---|---|---|
| y08 | 5.60 → 5.50 s | 0.00 s | 4/9 | 2.42 → 1.94 s | **−0.55 s** | 6/9 |
| wb | 7.60 → 6.90 s | **−0.70 s** | 7/9 | 2.53 → 1.97 s | **−0.56 s** | 6/9 |
| fwd | 6.20 → 5.90 s | −0.10 s | 5/9 | 3.53 → 3.20 s | **−0.30 s** | 7/9 |
| n1 | 4.40 → 4.40 s | 0.00 s | 4/9 | 1.47 → 1.40 s | −0.13 s | 6/9 |

   Reading: the table stage shrinks as the profile said it would (y08 −0.55, wb −0.56, fwd −0.30; the thesis band 0.3–1.6 s holds for the stage on y08 / wb / fwd), but the window wall is resolved only for wb (−0.7 s, 7 of 9). The wall of a 4.4–7.6 s window moves ±0.3–0.5 s between rounds of the same binary (phase 1 alone: n1 2.4–3.5 s, y08 2.8–3.7 s), so −0.1 / 0.0 is "not distinguished from 0", not "no gain". The two batches of rounds disagree on fwd (first 3 rounds +0.3 s, next 6 rounds −0.6 s) and on y08 (first 3 −0.3 s, next 6 +0.05 s): the box state differs between the batches (idle `loadavg` ≈ 2 from the collector / sysstat services, not ours).
   Stage timers (`P42_XTIMES=1`, lock-less, back to back, fwd, probe = master + timers vs branch): rows stage 3.58–3.63 → 2.77 s (the two BTCUSDT rows now start at 0.002 s, were 0.58–0.64 s), `from_built` 0.045–0.169 → 0.008–0.056 s, write 0.18–0.44 → 0.14 s.
4. **Lists / hour (измерено; `rs_timing.sh` with `BIN_R=<branch bin> RS_ON=0`: master binary vs branch binary, the same scripts, the same list `dump16/lists` (16 windows, 1 944 rows), `idea.sh` = list → tables → native columns → answer, 4 windows at once × 8 engine threads, alone, `phase2-tail/lists/rs_timing.out`):**

| cell (3 pairs) | master | branch | branch / master per pair |
|---|---|---|---|
| cold (empty row cache) | 85.3 s = **42.2 lists/h** (82.6, 85.3, 94.3) | 88.5 s = **40.7 lists/h** (85.5, 88.5, 90.8) | 1.035, 1.038, 0.963 (median 1.035) |
| warm (cache of the same arm) | 34.2 s = **105.3 lists/h** (35.6, 34.2, 33.6) | 36.2 s = **99.4 lists/h** (35.7, 36.2, 43.2) | 1.003, 1.058, 1.286 (median 1.058) |

   Tables equal by coin name 16 of 16 and answer md5 equal in 6 of 6 pairs. **The list lane does not gain: the branch is 3.5 % (cold) / 5.8 % (warm) slower by the median, inside the noise of the pairs (the warm rep 3 branch pass has our CPU 206 s against 158 s of master).** Mechanism (моё рассуждение, not measured by a counter): the lane already runs 4 windows at once on 8 cores, so one window's serial tail is overlapped by the other windows' work — there is no idle core for the parallel union / writer to use, and the extra worker pools (8 threads a window × 4 windows) cost a little CPU (cold 590 / 615 / 674 s master, 618 / 646 / 660 s branch).

## Not done

- The list-lane loss is not explained by a counter: a profile of one list pass (`tail_proof.sh prof` is for single windows) would show whether the cost is the extra threads or the fresh-page behaviour of the parallel union.
- Lever to try (not built): a thread count for the tail (`from_built_par`, `write_with`, `build_idx_with`) that follows the lane's concurrency (1 when several windows run at once, 8 for a lone window), so the lane keeps master's cost and the single window keeps the gain; the heaviest-first row order is the part that helps fwd in any lane.
- More rounds for y08 / fwd walls (each round pair ≈ 12 s of a quiet box): 9 rounds do not resolve ±0.3 s; 25 rounds would.
- The exit stage (0.27–0.45 s, the kernel freeing the pages) is untouched.

## Weak points

- The step-1 stage numbers above come from single lock-less runs on a shared server (load 1–6); they size the term, they are not a timing (the timing is item 3 of the final-tree section). The probe binary and the master binary were built by `vps-check` (`binrel` / `bin`), the same cargo command.
- `day_weight` is the size of the zip (or csv) of the day, a proxy for the length of the walk; fwd's raw `.csv` days are covered (csv size), tick-store-only days would give 0. Whether the 2 × threads first rows are the heavy ones is not checked (the timers print the heaviest rows of each run: compare their start with 0).
- Parallel writes of one file take the inode lock in the kernel (`ext4` / `tmpfs` buffered write): the gain of more writer threads is the encode part, not the copy to the page cache; the benches wrote to `/dev/shm` (tmpfs).
- The exit stage (0.27–0.45 s, the kernel freeing the pages) is untouched.
- The `eq` runs take no engine lock (a stub, as the script says) and the box was otherwise idle; equality is about bytes, so the load does not enter it. `eq` compares five files per window (the md5 of `xtable.xm` with the mtime zeroed); the engine's other outputs (the sweep results) were not compared in the single-window proof — the list lane's answer md5 (item 4) covers them for the 16 windows of the list.
- The paired walls of y08 / n1 / fwd are inside the round-to-round noise (±0.3–0.5 s) at 9 rounds; only wb (−0.7 s, 7 of 9) and the table stage numbers (the engine's own «built in» + «written in», `med.py` second block) are resolved. The stage difference is a part of the wall by construction, not a second proof of it.
- The list-lane comparison is 3 pairs per cell; the warm rep 3 branch pass (43.2 s) is an outlier with 30 % more of our CPU and no foreign CPU, not repeated.
