# TK-1115 part P — plain tick cache (notes)

Owner words: «уровни должны кешиться если значения не менялись» · «почему это не микросеки вообще собирается?) это же ёбаные уровни» · «продолжить разработку в целм».
Branch `t3/tk1115-plain-tick-cache` (continues the stopped executor's `worktree-agent-a83d9fea2c5d4003b`, WIP commit `42591675d`). Type: run (engine speed, output must be byte-equal, no trading conclusion).

## What it is

`P42_PLAIN=<dir>` (off by default; `P42_PLAIN_CAP_GB`, `P42_PLAIN_MIN_FREE_GB`) makes `TickStore::read` (the engine path: price, time, `bm`, load counters, no quantity) keep the decoded columns of each touched coin-day as a plain file
`<dir>/<store tag>/<COIN>/<COIN>-<date>.px` (12 bytes a tick, header key = size + mtime of the `.tk` and of the source zip, so a changed zip refuses the file at once). A hit reads the file into a per-thread scratch buffer and converts it to the engine's `Vec<Tick>`; a miss unpacks the `.tk` as before and writes the plain file (temporary file + `rename`). Code: `src/breakout/store/plain.rs`, wiring in `store.rs` (`open_with`, `read`, counters in the `tick-store read:` line of the engine log), tests `src/breakout/store_plain_tests.rs` (8: columns equal the unpacked day, stale key, other store / version, damaged file, cap, switch, no `.tk`, two stores).

Changed by this session: the reader. The first version mapped the file (`mmap` + `MAP_POPULATE`); it is replaced by a buffered read (`with_file_bytes`): measured equal at 8 threads (bench below), no `unsafe`, no `cfg` twin, no munmap TLB shootdowns (`smp_call_function_many_cond` showed in the perf profile of the mapped version).

## Equality gate (измерено, srv, final binary `alpha-plain4` md5 `f64c4e03…`, master `0e2397ceb` built as `alpha-master` md5 `b4c3fdef…`)

`tools/p42/tk1115/plain_proof.sh eq` (no engine lock, `P42_PLAIN` on /dev/shm, `batch_bench.sh … batch`, no signal cache so phase 1 reads ticks too, one unfiltered entry config of `sets/u16.base.txt`), 4 windows, 4 runs each: **m** master binary, **a** new binary with the switch off, **p1** cache cold (writes), **p2** cache warm (all hits, `.tk unpack 0 days`).

| window | table files equal (xtable.bin, xtable.json, xbatch.json, xmask.bin) + the phase load counters | md5 of the file list |
|---|---|---|
| n1 | m = a = p1 = p2: YES | 7a319032c488 |
| y08 | YES | df3e438f0d24 |
| fwd | YES | 679cec9c530a |
| wb | YES | 2dc7a0e1a6c1 |

Logs `kb/task/TK-1115/plain/eq-final.txt`, `results-eq-final.tsv`. Not compared: `super/xtable.xm` (the mapped copy of TK-1108 part T; it carries the mtime of `xtable.bin`, so it differs between any two runs, also m against m). The first proof (mapped reader, binary `b053e1c1`) gave the same four md5 per window (`results-eq-v1-mmap.tsv`).
What this does not prove: a flipped bit inside a whole, key-correct plain file (no checksum, by design), the list lane (`batch-ext`) and the `read_day` path (quantity: features, `xcols`) — neither was run; the cache serves `read` only.

## Speed (измерено)

**One day read, single thread and 8 threads, 500 000 ticks in the page cache** (`read-bench.txt`, a temporary bench test, removed; srv load ≈ 14): clone of the same ticks (allocation + copy, the floor) 1.4–2.9 ns a tick; buffered read 10.6 (min) / 14–18 (median); mapped file 6.6 (min) / 9 (median) at one thread and equal to the read at 8 threads (17.9–19.2 against 17.1–18.5).

**Engine windows under the engine lock** (`plain_proof.sh time`, one hold of the lock for the whole chain, cache and outputs on /dev/shm, load 6.6 at the start and 5.3 at the end, no rustc / cargo; `time-final-run.log`, `results-time-final.tsv`; 3 runs each, median wall in s, master **m** against plain-warm **p2**):

| window | ticks read | m wall | p2 wall | m phase 2 | p2 phase 2 | plain hit, thread CPU a tick (3 runs) |
|---|---|---|---|---|---|---|
| y08 | 109.4 M | 5.2 | 5.1 | 1.9 | 1.9 | 34.8 / 29.5 / 36.0 |
| n1 | 61.7 M | 4.0 | 4.4 | 0.9 | 1.4 | 43.3 / 59.4 / 53.5 |
| fwd | 102.5 M | 6.0 | 6.8 | 3.4 | 4.2 | 38.0 / 31.5 / 28.9 |
| wb | 199.9 M of 230.8 M | 8.0 | 9.0 | 3.1 | 3.9 | 32.5 / 29.3 / 29.8 (30.9 M ticks still unpacked: the 5 GB cap) |

`.tk` unpack, same engine, switch off (`a` rows of the equality run, thread CPU a tick, cumulative over both phases): 42.5 (n1), 54.3 (y08), 42.7 (fwd), 46.4 (wb). Plain hits in the same run (`p2`): 27.2, 37.9, 27.8, 20.5. Earlier shared-server runs of the mapped reader: 16–20 ns a tick against 33–48 unpack (`results-eq-v1-mmap.tsv`).

**Reading, without a closing verdict.** The cache is byte-equal and cuts the CPU of the tick reads by about 1.2–2× (spread 0.7–2.6× between runs: the hit path is bound by memory and page zeroing, not by arithmetic). It does **not** move the wall of a window: m against p2 is −0.1 s on y08 and +0.4 / +0.8 / +1.0 s on n1 / fwd / wb with three runs each, inside the ±0.5–1 s the shared server gives (the engine's other terms in a window: the walk, minute-bar decode with zstd, the next-tick cursor, all larger than the tick decode). The decode term of these windows is 2.6–10.7 thread-s of 8 threads, ≤ 1 s of wall, so even a free read could not show more than that here. The «39–57 ns against 2 ns» of the turbo-critic record compares a pass over numbers with the unpack; the real hit also allocates and fills a 16-byte `Vec<Tick>` a tick (the floor alone is 2–3 ns, the read 10–18), and that copy is what is left.
Weak points: wall differences are inside the noise (n = 3 a cell, a server with other units running); `wb` is not fully cached; the per-tick CPU counter is thread CPU time and includes page faults; a table build of the whole 16-window set (the 207 s of the record) was not run, only 4 windows.

## Next (development paths)

1. **A view instead of a copy**: the engine takes `Arc<Vec<Tick>>` (`DaySlot`, `fn day(..) -> Option<Arc<Vec<Tick>>>`, `day_bytes`, `sim.rs`, `sigs.rs`, `tick_cli/ext.rs`); a day type that derefs to `[Tick]` over a mapped 16-byte plain file (`#[repr(C)] Tick`, little endian) would take the hit to the mapping cost (model: 1–3 ns a tick) and drop the 16 bytes a tick of fresh memory. Touches the tick-source trait and its test sources (tens of sites), conflicts with parallel list-lane work: its own task, after the lane lands.
2. **Direct read into the `Vec<Tick>` memory** with the 16-byte layout (no scratch, no conversion): the hit towards the floor (bench: 2–3 ns) for +33 % disk (the record's estimate for the 1 901-row list: 18.9–28.3 GB at 12 bytes); low value alone, srv has 11–14 GB free.
3. **Measure where the decode term is larger** before enabling anything: the list lane (`batch-ext`, `ext_sig` decodes a whole day for one print: 14.1 s of the 207 s in the record) and the second decode in `xcols` (47.3 s, `read_day` with quantity — not covered by this cache).
4. Not recommended now: enabling `P42_PLAIN` by default (no wall gain measured, disk 1.2 GB per 100 M distinct ticks).

Repro (srv): `bash tools/p42/tk1115/plain_proof.sh eq <master bin> <plain bin> <root> n1 y08 fwd wb` (no lock, `PLAIN_DIR=/dev/shm/…`), then `… time …` (takes the lock once for the chain); binaries built by `vps-check.sh <tree> binrel` with `BIN_OUT`; tests `bash tools/vps-check.sh <tree> test plain` (13 matched, 0 failed), `clippy` clean.
