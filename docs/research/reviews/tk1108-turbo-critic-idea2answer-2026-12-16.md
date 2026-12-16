# TK-1108 · turbo-critic · from new feature code to the answer: the cycle, the 10-second target, the base assumptions, the x10 plan re-ranked (16.12.2026)

Owner words: «я хочу выбрать например новые признаки с новым кодом и чтобы это было невъебенно быстро» · «мне не нужно гонять одно и тоже милион раз» · «глобально перепрогон тоже важен. но общая скорость кратно важнее тк если я хочу покрыть неизвестность - повторные ускорения мне не помогут» · «в пробоя тоже можно переебать все сверху на голову при базовых устоях».

Object reviewed: the coordinator's claim «the metric changes from exit configs a second to the wall time from new feature code to the answer; the parts are build 1–2.5 min, producer 94–105 s, table read 2.3–8.4 s, sweep + null 1–5 s», against `src/breakout/xgrid/` at master `e22c7870d` (rung 11), the producer `xcols.rs`, the importers `plug.rs`, the table format `kb/task/TK-1108/format.md`, the key map `kb/task/TK-1108/map.md`, the x10 record `tk1108-turbo-critic-x10-2026-12-16.md`. A design review with measurements of the tool; no trading result, no variant table.

Labels: «измерено» = read from a counter, a profile, a log or a file header named here; «модель» = counted from measured inputs; «не проверено» = not run, not counted.

## Verdict

**FIX on the plan, DO on the work.** The new metric is the right one and the count supports it: on spec E the sweep is 1–5 s of a 158–371 s cycle (0.3–3 %), so the x10 kernel work now moves at most 2 % of what the owner waits for. Four corrections to the claim before anything is built on it:

1. **The producer is neither I/O-bound nor compute-bound: it is bound by decoding raw ticks again.** «измерено» on window y10 (201 rows): 5 major page faults in the whole run (the files are in the page cache), 17 % of the CPU samples in the feature math, about 76 % in reading and decoding day files and in allocating and copying the decoded days. To write 1 589 rows the producer decodes 3.12 billion ticks (2 541 coin-day files + 591 BTC day files, 7.1 GB compressed); 30 % of those ticks are BTC days decoded only to keep 1 440 minute closes of each.
2. **The build is the largest term and the one that moves with the load:** 66–78 s direct on srv, 99–152 s through the build queue (4 cores), 242–253 s tonight at load 17–18. One crate of 115 579 lines is one compile unit: a one-line edit of a feature recompiles all of it.
3. **The brief's own example does not pass through the cycle as drawn.** A market-state value column (breadth, market flow) cannot be computed by a producer family at all: a family sees the coin's own ticks and BTC minute closes (`SigCtx`, `xcols.rs:1375–1399`), nothing else. Such a column enters today as an imported file (`xcols --from-ftab`), and that lane needs **no build already** (landed in TK-1112 part A). The cheapest 10-second path is an extension of that lane, not a faster rebuild.
4. **The clock is ours.** «From saved code to the answer» leaves out what the git log shows to be the larger part: the plug-in parts of 15.12 took 2–4 hours each from first commit to landing (part A 16:51 → 17:35 after an earlier round, part B 17:00 → 19:05, part D 20:10 → 22:07) against a machine cycle of 3–6 minutes. His words are «общая скорость», to «покрыть неизвестность». Both clocks are kept below; the plan serves both only if an explored feature does **not** go through the landing pipeline until it earns it.

Cell of the claim «the cycle is bound by the build and the producer, not by the sweep»: true+ («измерено», shares below). Cell of «10 s is reachable»: not placed, it rests on a cache that is not built («модель»). A label, not a closure.

## What was measured for this review

- srv, 8 vCPU, load 9.5–18.3 during the review (two release builds and paired engine runs of other executors were live); every timing here is therefore an upper bound, the shares of a profile are not affected.
- Producer, window y10, binary `/data/tk1108r12/alpha-mst`, work dir `/data/tk1108crit/i2a/` (scripts `m2.sh`, outputs `y10-t4.stat`, `y10-t8.stat`, `y10.sym.txt`, `y10.data`): 4 threads — wall 13.79 s, task-clock 27.58 s (23.84 user + 3.77 sys), 2.0 CPUs used, 529 949 page faults, **5 major**; 8 threads — wall 16.59 s, task-clock 30.74 s (no reading of thread scaling is possible at this load). `xcols.bin` md5 equal to the reference (`6888710896655d4152779d93121b7556`). The same window on 15.12 at a lower load: 7.96 s.
- Profile of the same run (`perf record -F 499 -g`, 15 344 samples): `xcols::read_day_file` 29.99 %, `store::decode` 14.86 %, zstd 9.1 % (three symbols), kernel 14.13 % (page clearing and faults of fresh vectors, copies), libc 7.67 % (copy / allocation), one unnamed function of the binary at `0x16b5..–0x16b6..` about 5.6 % (not resolved); feature math: `compute_with` 5.88, `agg` 4.76, `win_fill` 3.82, `stuck_compute` 0.99, `absorb_compute` 0.95, `dies_compute` 0.41, `btc_day` 0.42 = **17.2 %**.
- Per-window wall inside the binary on 15.12 (`/data/tk1112/w3/build-*.log`, 16 lines): 2.35–8.45 s, **sum 89.12 s of the 94.4 s** the script reports (the rest is md5 and `--check`); 16 processes one after another, 4 threads each.
- Tick count by file headers (`/data/tk1108crit/i2a/cnt.py`, no file decoded): 1 589 rows need 2 541 distinct coin-day files = 2 169.5 M ticks, 5 442 MB compressed; the spans the producer copies per signal (49 h each) hold 2 592 M ticks; BTC: 591 day files = 948.1 M ticks, 1 650 MB. Per row: 1.96 M ticks decoded, 1.63 M copied.
- Cross-check: y10 decodes 312.1 M ticks in 27.58 CPU-s = 88 ns per tick; 3 118 M ticks × 88 ns = 275 CPU-s; the 89.1 s wall at 4 threads is 3.1 busy cores. The tick count explains the whole wall.
- Build logs (no build started by me): 20 lines «Finished release» of binary builds through the build queue (the one opened shows a 4-core slot): 1m39s–2m32s; direct builds on srv under `/data/tk1108/` (`-j 8`, load not recorded): 1m06s, 1m06s, 1m09s, 1m18s and one 3m16s; the two builds of `/data/tk1108e/` that finished during this review at load 17–18: **4m02s, 4m13s**; test binary 3m10s–4m08s (7 lines); the front end alone (`Checking alpha`): 31.75 s and 35.31 s dev, 37.5–56.9 s in release (17 lines of the clippy-class logs).
- numpy 2.2.4 and numba 0.61.2 are on srv. A feature of numpy shape over a synthetic array of the cube's size (1 589 rows × 86 400 one-second bins, one thread, load 10–11, `/data/tk1108crit/i2a/np_probe.py`): 60-s rolling flow over the first hour with the first fire 0.22 s; 1-min sums over 24 h with a z-value of the last minute 0.19 s; a running minimum over the whole 24 h path 5.58 s.
- Disk: `/data` 131 GB free. Tables of one entry config: 1.4 GB for 16 windows (y10: 235.4 MB for 201 rows = 1.17 MB a row).
- Not measured: an incremental build, a PGO build, the build of a small crate (the session hook refused a cargo line, correctly for its rule; the script is `C:\Users\Георгий\AppData\Local\Temp\claude\8454f16901d6feb2\ed6503d9-5e8a-448a-af21-42ca3761745f\scratchpad\i2a_xf.sh` for an executor whose route allows it), the thread scaling of the producer on a free box, a table build under a profile, `--ext-entries` through the table hook.

## 1. The cycle today, opened

Lane N — a new native family in `xcols.rs` (what the brief drew):

| stage | wall, s | share of the cycle | source |
|---|---|---|---|
| build (release, whole crate) | 66–253 | 42–68 % | logs above |
| producer, 16 windows | 89–105 | 28–56 % | 89.1 s inside the binary + scripts |
| tables read | 2.3–8.4 | 1–5 % | run lines of `xgrid` |
| sweep + null, spec E | 1–5 | 0.3–3 % | brief; x10 record |
| **sum** | **158–371** | | |

Lane I — a value column that arrives as a file (exists since TK-1112 part A, `--from-ftab`): build 0 s; import (reads each table whole, `plug.rs:727`, `:762`: 2–8 s «модель», not timed alone); tables read 2.3–8.4 s; sweep 1–5 s: **about 5–22 s** plus the time of whatever computed the file. For a fire column (`--from-xe`) the import decodes the raw ticks again for the exit fill (`plug.rs:473–510`, the same `Cache` / `fetch_span`): the producer's 89–105 s comes back.

The owner's clock (his sentence → the answer on his screen): 2–4 hours a landed part on 15.12 by the commit times; the machine cycle is 3–6 minutes of that. A 10-second machine cycle changes this clock only where one session tries many features without landing each: 50 features cost 50 × 158–371 s = 2.2–5.2 h of pure waiting today and 50 × 10 s = 8 min at the target.

## 2. The 10-second target and the path

Target: 10 s from a saved feature file to the answer line on the 16 windows of one entry config, spec E scale. Path, in the order of the largest remaining term:

| part | what | stage it moves | cycle after it, s | executor-hours | parity risk |
|---|---|---|---|---|---|
| L | the loop on the importers that exist: one command takes a feature file (a Python function over the per-signal arrays, or a CSV), writes the imported part, runs a fixed screening spec + the null, prints the answer card, appends the ledger line with the hash of the feature code; the importer reads the signal rows only, not the 1.4 GB of tapes | build 66–253 s → 0 | 92–118 for a feature that still decodes ticks (×1.7–3.1); 5–22 for one whose inputs are a file | 5–7 | none on the kernels (no engine change). Look-ahead moves to the author: the function of a `signal`-class column must be handed only arrays that end before `sig_ms` |
| K | the per-signal cube, written once per table set in the pass that decodes the ticks anyway: 1-s path of the 24 h after the entry (last, high, low, taker-sell and taker-buy flow, count), 1-min bars of the 24 h before it, BTC minute closes of all days as one file, an exit-side tick index of the 24 h after the entry for exact fills; flat files readable by numpy and by Rust through mmap | producer 89–105 s → 0.2–3 s per feature (the numpy probe above gives 0.2 s for a first-hour or a pre-signal feature and 5.6 s for a whole-path scan on one thread; under 3 s for that one through numba or 8 chunks is «модель») | 3.5–16 (×6–34 on L's 92–118) | 10–14 | low–medium. The 357 native columns stay on the tick path under the md5 gate; nothing is ported. The 1-s path is written by the producer's own `build_path`. A fire computed on bins fires at the **end** of its bin, never the start. The fill from the index is compared row by row with `fire_fill` on the 14 checked fire columns |
| T | tables mapped from disk (the live executor) | read 2.3–8.4 s → ≤ 0.5 s («модель» of the x10 record) | 1.7–8.5 (×1.9–2.1 on K) | in flight | low, digests equal |
| A, then C/B gains | the sweep itself | 1–5 s → 0.3–1.5 s | 1–5 | 16–24 | as in the x10 record |

End to end L + K + T: 158–371 s → 1.7–8.5 s, **×19–220 by the ends of the ranges**; the 10-s line holds on spec E when the feature's own compute stays under 3 s, which the whole-path scan in one-thread numpy does not (5.6 s «измерено»): those go through numba or 8 chunks.

Sizes of K (counted): 1-s path 1 589 × 86 400 × 36 B = 4.9 GB; pre bars 92 MB; BTC closes 6.8 MB; fill index ≈ 2 592 M × 24/49 × ½ ≈ 0.63 billion ticks × 12 B = 7.6 GB, touched a few pages per fire. Fits the disk (131 GB free) and the page cache.

The three ideas of the brief, each with factor, cost and risk:

| idea | factor on its stage | hours | risk | place |
|---|---|---|---|---|
| features outside the engine build: imported file / Python over the cube | build 66–253 s → 0 | inside L | look-ahead class by the data handed over | **DO (L)** |
| — a small Rust crate or dylib of families over the cube | build → 2–10 s («модель», not measured) | 6–10 | C ABI over plain slices; a workspace change under every live executor | second lane, after the ledger shows features numpy / numba cannot hold |
| — an expression layer | build → 0 | 12–20 | a new small language: its own bugs, look-ahead must live in the primitives | wait for ≥ 20 features in the ledger to see which primitives repeat |
| — cached incremental build of the one crate | 66–253 s → 40–60 s («модель»: the front end alone is 32–35 s «измерено») | 1–2 | the binary is not the benchmarked one (256 codegen units) | interim only; never reaches 10 s |
| — split the crate so `xgrid` builds alone | → 20–40 s («модель») | 8–12 | merge conflicts with every live branch | pause |
| the producer only around signals, in parallel, cached slices | 89–105 s → 0.2–3 s (cube, K); the decode pass itself 89–105 s → 20–35 s («модель»: no BTC decode −30 % of ticks, no span copy ≈ −15 %, one process over 8 threads) | K 10–14; decode pass 3–5 | K above; decode pass: md5 of the 16 `xcols.bin` (the gate exists) | **DO (K)**; the BTC closes file and one process for 16 windows are folded into K, the rest of the decode pass after it |
| tables resident: mmap | 2.3–8.4 s → ≤ 0.5 s | in flight | low | **DO (T)** |
| — a long-lived worker process | ≤ 0.5 s more after T, plus process start | 8–12 | a stale state between requests | pause until the cycle is under 10 s and the load is its largest term |

Rebuild on srv, the three figures asked: **release** 66–78 s direct (one case 196 s), 99–152 s through the queue, 242–253 s at load 17–18 («измерено»); **incremental** 40–60 s («модель»; floor 32–35 s «измерено»); **PGO** was never built in this project (no `profile-generate` anywhere in `tools/`): by count two full builds and a training run, 2.5–9 min per binary. PGO belongs to a binary that features do not rebuild, which is exactly what L gives: after L it is compatible with the loop again, before L it triples the largest term.

## 3. Base assumptions: where each one lives and what a change costs

| assumption | where it is fixed | change as data (seconds once L + K exist) | one table build (minutes, engine lock) | format + kernel (days, a new proof) |
|---|---|---|---|---|
| which candidates trade (any filter known at the signal) | value column + mask (`mask.rs`, `fa fo fv`, axis `en`) | yes, today | — | — |
| exit by a rule that fires at a moment | fire column, `xr` (115 native, imports) | yes, today (exact fill needs ticks → K) | — | — |
| stake per trade | weight column, axis `wt` (TK-1114 part S) | yes, today | — | — |
| portfolio keys `c m mm s_glob w ww p busy reentry` | the walk | yes, variant axes | — | `zn sre pr pw` are refused (`walk.rs:44–46`) |
| **level definition** (phase 1: `levels.rs`, keys `tf k d n_bounce tau …`) | the table holds only its result: rows `(sym, sig_ms, lp, level id)` | a new definition as a mask over a superset table (below) | a new key value; or **any code** that writes `id,sym,sig_ms,side,lp_e8` through `--ext-entries` — phase 1 is skipped. The table hook behind it was read, never run («не проверено») | — |
| **breakout trigger** (`tick/entry.rs::entry_decision`: proxy price at signal + `lat`, refusal beyond X bps, zone `e`) | the table holds the fill (`Lot.e`, `entry_ms`, `p0`) | — | a trigger written as the moment itself (`sig_ms` = when it fires) through `--ext-entries`; a new latency, slippage, exit side (`lat_ms`, `latx_ms`, `slip_bps`, `x_side` are table meta) | a trigger that needs its own fill rule (limit, maker): engine code + the p42 build + tables |
| **lots**: two per signal, independent exits (`LOT` rows, `e2`, `w2`) | table + kernel | `w2`, the weight | lot 2 rule keys | a third lot, add-ons, a stop shared between lots, the far part: format bump and the kernel running lots together |
| exit thresholds constant inside a segment (the R / A / T tape, the proof in `map.md`) | table + kernel | whatever can be said as «fire at F» | — | NATR stop, moving ladder, adaptive trail, limit trail, maker return |
| **one instrument a position** | a row is one coin's tape | another coin or the market as a column | — | a second leg (hedge, pair): the fold would add the leg's result at each trade's exit ms from a 1-s series; no engine reference exists, a Python one would have to be written (8–12 h «модель») |
| side | the table is symmetric (frame = s·price); the producer refuses a long table (`xcols.rs:1977`) | — | — | mirror the nine families + tests (6–10 h «модель»), no format change |
| horizon 72 h, rule scan 24 h | `P42_XHORIZON_H`, `SCAN_MS` | — | yes | — |
| the calendar: 17 buckets, last owned day 13.11.2026, isolation line | constants `walk.rs:14–17`, `xcols.rs:41` | — | — | a code edit and a rebuild for every new month of data; move them into the table meta (2–3 h) |
| data kind: trades only | tick store | order book, another exchange as an imported column | — | — |

A table build is 3.7 min with a warm signal cache, 7 min cold, for 16 windows × 2 entry configs (card, «измерено»), under the engine lock; `--ext-entries` cannot use the signal cache. Where its time goes is «не проверено»; if it is tick decode again (three days of tape a lot), the decoded-day pass of K serves it too.

The path that turns a base assumption into a sweep axis: a **superset table** (the batch union of `batch.rs` exists) built from the loosest candidate definition, with the level's attributes (bounces, age, distance, timeframe) as value columns; a level definition is then a mask and costs a sweep, not a table. Bound by size: 0.88–1.17 MB a row, so 10× the rows is 14 GB (fits), 100× is 140 GB (does not fit the 131 GB free).

## 4. The x10 sweep plan under the new metric

| item | effect on a 158–371 s cycle now | effect after L + K + T (cycle 1.7–8.5 s, the sweep about 60 % of it) | say |
|---|---|---|---|
| C (×1.14 on the sweep, nearly done) | ≤ 0.6 s | 0.1–0.6 s | finish and land: an unlanded branch in `kernel.rs` / `gt.rs` drifts against master |
| B (×1.2–1.3, nearly done) | ≤ 1.2 s | 0.2–1.2 s | finish and land, same reason; then no new kernel work |
| T, mmap tables (live) | 2–8 s, 1–5 % | the largest term after K | keep; it is on the path |
| A, factored select (×2.4–3.2, 16–24 h) | ≤ 3.4 s, under 2 % | 0.6–3.4 s of 1.7–8.5 s: the largest term again; on the 161 280-config sweep 15.6 s → about 5–6.5 s at 8 threads | **pause now, first in line after L + K + T**; not cancelled |
| window-repeats count (running) | none | decides E later | let it finish (1 h), store the number, build nothing on it now |
| D (walk), E (walk memo) | none | after A | pause |
| F: target CPU flags | none | ×1.05 | a flag, free at any time |
| F: PGO | adds 2.5–9 min to every rebuilt binary | fine once features no longer rebuild the engine | pause until L is in |

## Framing check (conditions the owner never said)

| condition | whose | effect |
|---|---|---|
| the clock starts at «saved code» | ours | leaves out the writing and the landing (2–4 h a part). Both clocks are kept; the scratch lane of L is what serves his «общая скорость» |
| 10 s | ours, in the spirit of his «поставить ченчу невозможную» | a target, not a promise |
| a feature = a per-signal column (value or fire) | ours (the interface of TK-1112) | fits «новые признаки с новым кодом»; narrower than «переебать все сверху на голову» — section 3 covers the rest |
| «при базовых устоях» read as «rework the base assumptions» | ours; the words also read «the foundations stay, everything above them is turned over» | changes how much goes into `--ext-entries` and the superset table. The common part (L, K, T) is the same under both readings and is not blocked. Question for the owner, through the coordinator: «"При базовых устоях" — уровень и сам пробой остаются как есть, а переворачиваем всё, что сверху (фильтры, выходы, размер, портфель)? Или определение уровня и триггер тоже хочешь менять новым кодом?» |
| «all data» = 1 589 signal rows of one entry config (`x_e25_cn`), short side, 16 windows 08.2025–12.2026 | ours | the cube is tied to one signal set; a new entry config or level definition needs its own cube (one decode pass) |
| the sweep a new feature is read on = spec E (5 184 exit configs) | ours | his «мне не нужно гонять одно и тоже милион раз» supports a fixed small screening spec; the wide grid runs only for a feature that passed. Both are run for the first features so the two readings can be compared |

## The claim, move by move

1. *Speaker off:* every stage figure of the brief is reproduced from a log or a run; the build range is wider than stated (66–253 s, not 60–150 s).
2. *The question the number answers:* the machine cycle; the question asked is how fast the unknown gets covered. The dominant term of that is hours of writing and landing, not minutes of waiting.
3. *The object and the data:* a producer family does not see the market, only the coin and BTC minute closes; the example feature is outside what the measured producer can compute.
4. *Whose words:* «saved code», «10 s», «column», the reading of «устои» are ours.
5. *What the bar can see:* a faster loop adds trials, not data. The rows are 1 589 (18–201 a window; `n1` 18, `fwd` 45). A «no» from a mask on these rows is a «no» only for effects visible at that count, and a «yes» after K features × thresholds is a best-of-K. The per-cell same-count null and the ledger exist; the null over the whole family of screened features does not.
6. *The sum opened:* tables of sections 1 and «measured»: build 42–68 %, producer 28–56 %, sweep 0.3–3 %; inside the producer decode ≈ 76 %, math 17 %; inside the decode BTC is 30 % of the ticks.
7. *Pushed the other way:* the nearest working variant of «no rebuild» is already in master (lane I, 5–22 s for a file-fed value column); what was not checked is listed under «Not measured».

## FIX list

- the plan text of the new metric (coordinator's brief; the card `kb/task/TK-1108.md`, section Next) → state two clocks (save → answer; the owner's sentence → answer), the opened sum of section 1, and that the producer is decode-bound (3.12 billion ticks for 1 589 rows), not I/O-bound.
- `src/breakout/xgrid/xcols.rs:2037–2073` (BTC day files decoded per window for their minute closes; 948 M of 3 118 M ticks) → one file of BTC minute closes, read by every window.
- `src/breakout/xgrid/xcols.rs:1055–1077` (`Span::fetch` copies 2.59 billion ticks into a fresh span; kernel + libc 21.8 % of samples) → borrow the day slices, or write the cube in this pass.
- `tools/p42/tk1112/plug_check.sh:27–34` (16 processes in a row, `THREADS=4`) → one process over all tables with coin-day work units on 8 threads.
- `src/breakout/xgrid/plug.rs:727`, `:762` (`Table::read` of the whole table to import a column) → read the signal rows only.
- `src/breakout/xgrid/plug.rs:473–510` (the exit fill of an imported fire decodes raw ticks again) → the fill index of K.
- `src/breakout/xgrid/walk.rs:14–17`, `xcols.rs:41` (calendar constants) → table meta.
- before the loop is used widely: the ledger line carries the hash of the feature code; the answer card shows 12 windows and holds 4 back until a feature is promoted; the family-wide null (the largest statistic over all screened features of a session) is built on the repaired generator of TK-1114 part N.
- to the owner, through the coordinator: the question on «при базовых устоях» quoted in the framing check.

## Record lines

Scope vs owner words: the minimal version that meets «новые признаки с новым кодом … невъебенно быстро» is L + K on top of T — a loop on the importers that exist and one cache; no worker process, no expression language, no crate split, no kernel change; the level and trigger side is one check (`--ext-entries` through the table hook, 1–2 h) until he answers the question on «устои».

Speed first: the review's own runs were cut to one window of 16 (y10, 201 rows; 13.8 s and 16.6 s wall, about 90 CPU-s on srv in all with the profile), the tick count read 96-byte headers of 3 132 files instead of decoding them, the numpy probe ran on synthetic arrays for 14 s, and no build was started (about 50 «Finished» lines of existing logs were read instead).

One remark ≠ rule: the 10-second figure and the «saved code» clock came from the brief, not from the owner; they are kept as a target of the tool, not as his requirement.

Common part not blocked: the question on «при базовых устоях» does not hold L, K, T — they are the same under both readings.

False positive: n/a — a tool review, no trading result and no variant comparison. The analogue, graded: of the time the path removes from a 158–371 s cycle, the build part (42–68 %) rests on a lane that already works («измерено», the round trips of `plug_check.sh`), the producer part (28–56 %) rests on a cache that is not built («модель»; its only measured inputs are the 17.2 % math share and the numpy probe on synthetic data), and the 10-s line fails for a whole-path feature in one-thread numpy (5.6 s + sweep).

False negative: n/a — no trading variants. The analogue: items with a small factor that are steadier than the leaders and must not be dropped for being small — the BTC minute-closes file (−30 % of decoded ticks, 1–2 h, bit-exact by md5), one producer process for 16 windows, the signal-rows-only read in the importer; and the paused part A loses nothing by waiting: its ×2.4–3.2 is intact and becomes the largest term right after L + K + T.

## Development

- **What works and why.** A feature that is data — an array per signal row — costs the engine nothing: the kernels read arrays by row index, the importers and the ledger exist, the masked sweep and its null take 1–5 s. The whole wait today is in two places that have nothing to do with the idea being tested: recompiling 115 579 lines for a 30-line family, and decoding 3.12 billion ticks to look at 1 589 moments.
- **L first (5–7 h).** One command: feature file in, answer card out, ledger line written. The card: the screening spec with and without the feature — exit configs improved of the total, net by month over the 17 buckets, trades kept, the share of the top-10 trades and of the best month in the gain, the null percentile; the trade-by-trade list on request. Usable at once for file-fed value columns at 5–22 s.
- **K next (10–14 h).** The cube and the fill index, written by the producer's own pass; BTC minute closes as one file and one process for all windows folded in. Then a market panel for state features: minute bars of all coins as one array [minute × coin] (4–6 h «модель»; the window caches' format is «не проверено» — the `.b42` files of `/data/tk1055/r/tk947w/m03/cache` are 61–69-byte stubs, the real source has to be found first).
- **T keeps going** (mmap); C and B land; then the kernel is frozen until the loop is at 1.7–8.5 s.
- **X, one check in parallel (1–2 h):** `--ext-entries` through `P42_XTABLE` on one window, with a signal list exported from an existing table: the table must come out byte-equal to the one phase 1 built. If it does, a level definition or a trigger is any program that writes five columns.
- **W before wide use (6–8 h):** the family-wide null and the held-back windows. A 10-second loop raises the trial count by two orders; without W every screened «yes» is a best-of-K with K unknown to the reader.
- **Then re-rank by the largest term.** After L + K + T the sweep is about 60 % of the cycle on spec E: part A comes back first, with the count of window repeats (running now) deciding E after it.
- **Outsiders kept alive.** The small Rust crate over the cube for families that numpy and numba cannot hold (build time to be measured with `i2a_xf.sh`); the expression layer once ≥ 20 features in the ledger show which primitives repeat; the worker process when table load is the largest term again; the superset table with level attributes as columns (10× rows = 14 GB) as the way to sweep level definitions; a second leg in the fold for hedged or paired positions; the long side of the producer; an incremental build profile as a stopgap for native families; a profile of one table build to see whether it is decode-bound too.
- **A reading of the owner's last sentence to test, not to assume:** if the foundations stay, everything he names as «сверху» — filters, exits by rule, stake, portfolio — is already data in this engine, and L + K make all of it a 10-second question; if the foundations move, X and the superset table are the next two parts.
