# TK-965 market pass: cache + speed-up (08.12)

Owner: «А почему именно 4 часа? На один прогон 4 часа?» — the market pass (one forward pass over the Binance stream) was
830–1,060 s ≈ 15 µs per event (events = trades + book messages) and was repeated in `pump build` and every `pump runs`.

## What changed (`src/pump/`)

- **Cache** (`cache.rs`): `pass(s)` loads `<stream>/pass-<hash>.bin` when its header key matches (stream dir, W, step,
  levels, file count + hash of file names and sizes), otherwise computes and saves it. `PUMP_PASS_CACHE=<file>` overrides
  the path, `PUMP_NO_PASS_CACHE=1` turns it off. The file holds trade / book-ladder / mark / funding / grid-depth arrays,
  decisions and counters; cumulative sums, second indexes and sparse tables are rebuilt on load with the same code, so the
  loaded `Pass` is bit-identical (test `pass_cache_roundtrip_is_bit_identical`: every field + labels of the loaded pass).
  The dense book arrays are not cached (nothing after the pass reads them; only its counters are).
- **Pipeline** (`Pass::run_dir`): worker threads decode (zstd straight into the columns) and radix-sort the files; a merge
  thread merges each sorted file with the held-back tail (stable, tail first on equal keys = the order of the old stable
  sort of the concatenation), cuts at the cutoff and clamps; the pass thread only runs the pass. Buffers are recycled
  (page zeroing was 35 % of the worker time). `PUMP_PASS_WORKERS=n` (default cores − 2, 2..6). The old single-thread
  algorithm stays as `run_dir_serial` (reference of the identity test `pipelined_run_dir_matches_the_serial_pass`).
- **Book** (`book.rs`): occupancy bitmaps — depth / ladder / walk / median scan only the occupied ticks, in the same order
  as before (sums are bit-identical; test `dense_book_scans_match_plain_loops`).
- **Pass thread**: grid depth / imbalance memoised by book version, imbalance window by monotonic deques, wall-threshold
  median from a sorted 600-window, level median by `select_nth`, 5 s / 30 min trade windows by forward pointers, reused
  ladder buffer, σ5 / rv60 computed once.

## Measured (srv, smoke slice 29.11 08:00–21:00, 14 files, 5.21 M trades + 1.43 M book msgs = 6.64 M events)

srv was loaded (load 20–40, unit CPUWeight 10), so wall time is inflated; CPU seconds are per thread.

| | wall | CPU | µs / event (wall) | µs / event (pass thread CPU) | peak RSS |
|---|---|---|---|---|---|
| before (serial, alpha5) | 322 s (66 s on a quiet box) | 70.7 s | 48 (10) | 10.6 | 3.8 GB |
| after, 4 workers | 26.9 s | 59 s = pass 11.5 + merge 10.0 + workers 37.4 | 4.0 | 1.7 | 9.6 GB |
| after, cache load | 0.7 s | 0.9 s | 0.1 | – | 0.6 GB |

Second run of the final binary (less load): pass 48 s wall (pass thread 14.3 s CPU, merge 5.7, workers 33.2); the pass thread
CPU varies 11.5–14.3 s with the load of the box. Cache file of the slice: 494 MB, saved in 0.9 s, loaded in 0.7 s (full
stream est. ≈ 5 GB).

## Identity

`pump build` on the slice (W 16:00–20:00, step 100, levels 1,370,500): decisions.bin, labels.bin, events.csv byte-identical
to `/data/tk965/smoke/b` for the computed pass AND for the pass loaded from the cache; build.log counters (trades, book
msgs, ladders, decisions, breaks, crossed, late, top check, event counts, fill bias) equal.

## Reachable

≤ 1 µs / event end to end is reached only with the cache (0.1). A fresh pass is bound by the pass thread (≈ 1.7 µs / event
CPU: trade bookkeeping 30 %, book rows 12 %, ±1 % depth / level median 25 %); going below needs the book and the trade
sides on separate threads with a replay of the decision state machine (not done: large change, risk of changing outputs).
Full stream (118 files, 850 M rows, 68.7 M events): est. ≈ 2–3 min fresh on a quiet 8-core box (not measured), then seconds.

## For the other agents

`fn pass(s: &StreamArgs)` keeps its signature; `build` and `runs` both go through it, so a `runs` call after a `build` on
the same stream / W / step / levels loads the cache. Nothing to pass in the command line.
