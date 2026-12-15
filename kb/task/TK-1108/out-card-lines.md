# TK-1108 · output streaming (executor 2 of 4) — lines for the card (the lead owns the card; paste after landing)

Branch `worktree-agent-adbd1a8d14977a229`. Files: `src/breakout/xgrid/out.rs` (+ `out_tests.rs`), `src/breakout/xgrid/select.rs` (+ `select_tests.rs`); stub `src/breakout/xgrid.rs` (the lead's `xgrid.rs` wins) + one line `pub mod xgrid;` in `src/breakout/mod.rs`.

## Algorithm

1. **Record.** `out::VarOut` = the walk's record in fixed point (`FX_SCALE = 10 000` units per unit of the caller's money measure, % of the stake in the walk; months `i32`, sums `i64`; `fx()` panics on a value that does not fit, it never clips): `trial` (the first variant the record stands for), `cells` (variants sharing these exact metrics), 17 month nets, stops / small / wins n and sum, `ntr`, `unres`, `worst`, `below0`. `VarOut::from_f64(id, &net, n, sum, ntr, unres, cells)` converts the walk's `f64` record. Fixed binary form `to_le` / `from_le`: 133 bytes.
2. **Sink.** `Sink::new(key, K, dump)` (or `Sink::keys_only`), one `Handle` per worker (`h.push(&rec)`), `Sink::run(threads, n, chunk, |lo, hi, h| …)` is a ready loop on `std::thread::scope`. Top-K: each handle keeps a candidate buffer; a record is rejected by one compare against `fast_key` (the K-th best key of the handle, raised by the K-th best key any handle has published with one `fetch_max`); the buffer is pruned with `select_nth_unstable` at 2K and merged under one lock when the handle is dropped. Order = key descending, then trial ascending: the top-K is exact and the same for any thread count and chunk (tested against a full sort, with many ties). `keys_only`: a candidate is 16 bytes (key, trial) instead of about 150; the K records are then read from the dump or walked again.
3. **Dump.** One memory-mapped file (`Dump::create`) or anonymous memory with huge pages (`Dump::in_memory`, then `into_reader()` in place or `save(path)`): header (JSON: grid spec, column table, fixed-point scale, note) + written-bitmap + 28 columns, one slot per trial id, little-endian, 125 payload bytes a record. A handle stages a block of 1024 consecutive trials column-major (L1/L2) and copies a contiguous run per column; the staging bits are the bitmap words (a trial pushed twice, or outside the grid, is a panic; `complete` = every slot written once). `GridSpec`: mixed radix, first key slowest, last fastest; `decode(trial)` gives the key values. `DumpReader::open` / `get(trial)` / `net_col(m)`; `Dump::prefault(threads)` pre-faults a file (`MADV_POPULATE_WRITE`).
4. **Selection (`select.rs`).** Panel = n records by month columns (`DumpPanel` of a complete dump, `MemPanel`). `walk_forward`: expanding or rolling window, rule `Total` or `MonthsUpThenTotal`, at least `min_train` months; per fold: the chosen record (trial, cells), training sum, test-month net, how many variants did better in the test month (counts weighted by `cells`), trial count N = Σ cells. Null (модель): the months of the panel in a random order (200 draws default, seeded, the same for any thread count), same N, same rule and window size: 5th and 95th of the best-of-N training sum, draws at or above the observed one, the same for the chosen variant's test month. Month table: counts of variants above 0 / below 0 / at 0 and the extremes. `render` prints counts and sums; a test checks that no header or line contains «mean», «median», «average».

## Weak points

- The benchmark is synthetic (replayed records with a fresh trial id and one fresh net, or a cheap hash generator): it measures the sink, not the engine; the top-K cost depends on the key distribution (random keys: almost every record rejected by one compare; a key rising with the trial id: every record enters the buffer).
- srv has 8 vCPUs shared with other builds (load 3–6 during the runs, written next to each number): wall times are noisy; each case ran once at 1e8 (no repeat, no interval).
- The file-backed dump is bound by the kernel's page allocation on tmpfs (see numbers), not by the sink; `in_memory` avoids it but needs RAM (125 B × variants).
- The null is a model: it breaks the order of months and keeps the variants as they are; a variant that is good in every month is not deflated by it (correct: that is no luck of the order), a variant good only in some months is.
- A panel of survivors picked on the whole window (a top-K of the total) leaks the months it is then asked to predict: build the panel from the full dump.
- Fixed point 1e-4 of the caller's unit, months `i32` (±214 748 units): a month outside is a panic, not a clip. Records merged by `cells` rest on the lead's claim that variants with identical metrics are identical in every number the sink stores.
- Not tested: grids above 2^32 trials, dumps above RAM on disk, the sink inside the real engine (no engine here).

## Metrics (измерено, srv 8 vCPU, 1e8 records, K = 1e5, 8 threads, `systemd-run`, `MemoryMax 50G`, `CPUQuota 760%`)

Run `out_bench` (one process, cases in turn, 1e8 records each; log `/root/xgbench/full2-v2-133B.log` on srv): srv load average 3.93 at the start, 10.5 at the end (other builds ran at the same time: the numbers are low-side and noisy, one run each, no interval); `systemd-run --unit=xgbench-tk1108-full2 -p MemoryMax=50G -p CPUQuota=760%` (95 % of 8 vCPU and under 95 % of 62.8 GB), peak 23.7 GB. Records are replayed from a per-thread block of 512 (fresh trial id and one fresh net per record), so the generator costs about 2 ns; the real generator is a separate row.

| case (1e8 records, 8 threads) | records a second | wall | ns a record a thread |
|---|---|---|---|
| generator alone (cheap hash, 9 mixes a record) | 5.65e7 | 1.77 s | 141.5 |
| sink alone, counters only (K = 0, no dump) | 7.38e8 | 0.14 s | 10.8 |
| **sink alone, top-K 1e5, random keys, whole records in candidates** | **1.36e8** | 0.73 s | 58.7 |
| sink alone, top-K 1e5, random keys, keys-only candidates | 2.71e8 | 0.37 s | 29.5 |
| sink alone, top-K 1e5, key rising with the trial id (every record enters the buffer), whole records | 2.57e7 | 3.90 s | 311.6 |
| the same, keys-only candidates | 1.76e8 | 0.57 s | 45.4 |
| generator + sink, top-K 1e5 | 5.17e7 | 1.93 s | 154.6 |
| sink + full dump in a file on `/dev/shm`, no prefault | 1.28e7 | 7.84 s | 626.9 |
| sink + full dump in a file, prefaulted: the push span alone | 5.93e7 | 1.69 s | 135.0 |
| the same, prefault (8 threads, `MADV_POPULATE_WRITE`) counted | 2.16e7 | 1.69 + 2.94 s | — |
| sink + full dump in anonymous memory, cold | 7.8e6 | 12.84 s | 1027 |
| generator + sink + full dump in a file, prefaulted: push span | 2.43e7 | 4.11 s (+ prefault 3.83 s) | 328.7 |

Dump: 12 512 587 776 bytes for 1e8 variants = **125.126 bytes a variant** (125 payload: 23 columns of 4 bytes, 4 of 8, 1 of 1; the rest is the bitmap, 1/8 byte, and the header). Check on every dump case: 5 trials read back equal to the generator, `complete = true`, the top-K identical with and without the dump. Saving the in-memory dump to a file: 12.5 GB in 15.1 s = 0.83 GB a second (to `/dev/shm`).

Second run `out_bench_dump` (3 rounds of three dump cases, log `/root/xgbench/full3-dump-rounds.log`; the srv load rose from 4 to 13 during it, so only round 1 is near the first run): round 1 (load 4.0): file prefaulted push 4.86e7 records a second + prefault 4.06 s; memory cold 5.9e6 (16.9 s); memory prefaulted push 4.22e7 + prefault 5.55 s. Rounds 2 and 3 (load 6.8, 10.0): file prefaulted 3.97e7, 2.93e7 (prefault 4.2, 5.8 s); memory cold 1.27e7, 5.4e6; memory prefaulted 2.74e7, 2.27e7 (prefault 10.2, 4.7 s).

Earlier build of the sink with a 117-byte record (no `cells`, `ntr`, `unres`; 109 payload bytes), same srv, load 3.4 at the start (`/root/xgbench/full-v1-117B.log`): top-K random keys 1.19e8; keys-only 2.80e8 / rising 2.28e8; counters 5.80e8; whole-record rising key 1.73e7; file cold 4.68e6; file prefaulted push 6.29e7 + prefault 3.10 s. Single thread, same build line (1e7 records, K = 1e5, load 2–4): top-K random keys 2.85e7 a second (35 ns), counters 4.9e7 (20 ns, the replay itself), dump prefaulted 5.5e6 (180 ns) before the staging buffers, 8.9e6 (113 ns) after.

Reading (what the numbers say, «измерено»; why is «догадка» where marked):
- The sink with a top-K of 1e5 passes the 1e8 records a second with whole-record candidates (1.36e8) and with keys-only candidates (2.7e8) on random keys; it is no bottleneck for a walk that makes 5e7 a second (the cheap generator alone makes 5.7e7 on all 8 cores).
- A key that rises along the trial order is the bad case of whole-record candidates (2.6e7): every record is copied (about 150 bytes) and pruned. Keys-only candidates cost 16 bytes and keep 1.8e8 there. Where the grid is walked in an order the key follows, use `Sink::keys_only` and read the K records from the dump or walk them again.
- The full dump does not sustain 1e8 records a second on this srv: with the pages already faulted in the push span is 3–6e7 (125 bytes a record = 6–7 GB a second of stores), and the first touch of the pages costs 3–6 s for 12.5 GB (kernel page allocation, about 2–4 GB a second on 8 vCPU; «догадка»: the allocation, not the stores, limits it, because the cold run is 4–5 times slower than the prefaulted one at the same stores). Anonymous memory with huge pages was not faster than the file on `/dev/shm` here (`THP always` for anonymous memory, `never` for tmpfs). End to end, a dump of 1e8 variants takes 4.6 s at best (2.2e7 a second), a top-K only run 0.7 s.


## Development paths

- Dump bytes a record: 125; a narrower column set (nets only, 68 bytes) halves the write volume where only the walk-forward helper reads the dump.
- Streaming walk-forward: per fold the best-of-N can be kept in the sink (one running argmax per fold per handle, merged at the end), so the real selection over 1e9 variants needs no dump at all; the null stays on a panel of survivors.
- A file bigger than RAM: write columns in blocks with `pwrite` from the staging buffers instead of a map (no page-cache faults on first touch), or hugetlbfs where the srv admin reserves pages.
- The key can carry the walk's own rule (months ≥ 0 first, then the total) so one pass gives the top-K of the rule the owner reads.
