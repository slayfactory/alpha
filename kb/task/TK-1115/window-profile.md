# TK-1115 — where the wall of one engine window goes (profile, master binary, srv)

Owner words: «сперва мы прокачиваем движок сильно» · «почему это не микросеки вообще собирается?) это же ёбаные уровни» · «нагружай сервер по максимуму чтобы ускориться».
Type: run (engine speed profile; nothing here is a trading conclusion). Branch `t3/tk1115-engine-window-profile`. Binary: `/data/tk1115p/alpha-master` (md5 `b4c3fdef126f…`, master `0e2397ceb`; master HEAD differs by the null calibration in `xgrid/signull.rs`, which `batch` runs do not use). Files: `kb/task/TK-1115/window-profile/`.

## Answer (измерено, srv, 3 timed runs a window, engine lock held, outputs on /dev/shm)

The wall of a window is three stages in a row, and only the first two use the 8 cores:

| window | wall median (runs) | minute-bar load | phase 1 (signals) | phase 2 (table) | exit | wall with ≤ 2 busy threads |
|---|---|---|---|---|---|---|
| n1 | 4.8 s (5.1, 4.8, 4.7) | 1.65 s (34 %) | 1.25 s (26 %) | 1.54 s (32 %) | 0.35 s | 1.70 s (35 %) |
| y08 | 5.5 s (5.6, 5.0, 5.5) | 1.67 s (31 %) | 1.46 s (27 %) | 1.93 s (36 %) | 0.27 s | 1.40 s (26 %) |
| fwd | 6.9 s (6.9, 6.7, 7.7) | 1.29 s (19 %) | 1.30 s (19 %) | 3.72 s (55 %) | 0.45 s | 2.90 s (43 %) |
| wb | 10.3 s (9.2, 10.3, 11.1) | 3.10 s (31 %) | 2.95 s (30 %) | 3.49 s (35 %) | 0.43 s | 2.05 s (21 %) |

CPU (thread-s, `/proc` jiffies) and busy threads, same runs: load 6.8–16.8 CPU-s at 7.1–8.0 busy threads; phase 1 7.2–16.2 CPU-s at 5.4–6.4; **phase 2 3.5–12.0 CPU-s at 2.2–4.2 busy threads**; whole process 21.9 / 29.6 / 25.3 / 45.4 CPU-s (4.6 / 5.6 / 3.7 / 4.6 cores of 8). Timeline of y08, one digit = busy threads per 100 ms: `28888888888880888888886204688646683111111111` — 8 wide to 3.1 s, then the table stage thins out to one thread.
Decode is not the wall: the whole tick-store read is 14.7 % of y08's CPU (≈ 4.3 CPU-s ≈ 0.5 s of 8-wide wall), the minute-bar read + zstd + decode is **39 %** (load phase 90 % of its samples). The plain tick cache could not show a gain because the term it removes is ≤ 1 s of wall.

Full tables per window (phase × wall / CPU / cores / share, timeline, buckets): `window-profile/windows-report.md`; raw rows `results-windows.tsv`.

## Top 10 functions by self time (all four windows together, perf `-e cpu-clock` 999 Hz, 205 856 samples)

| function | share % | what it is |
|---|---|---|
| `ZSTD_decompressSequences_bmi2` | 8.6 | zstd of the minute bars (load) and of the `.tk` blocks |
| `xgrid::table::walk_tape` | 7.6 | phase 2 table walk |
| `clear_page_erms` (kernel) | 7.5 | zeroing fresh pages: the buffers of the decoded bars and ticks |
| `store::decode` | 7.4 | `.tk` tick unpack |
| `[unknown]` | 6.1 | unresolved (libc / inlined) |
| `bars42::decode_day` | 6.0 | minute-bar decode |
| `tick::sim::Cursor::next_tick` | 5.9 | phase 1 / table cursor over the ticks |
| `Once::call_once_force` closure | 5.2 | the lazy per-coin series (`natr_of`, `bars_of`, `tr_prefix`, `vol`) |
| `rep_movs_alternative` (kernel) | 4.8 | copy of the file read into the process |
| `tick::cands::cands_pass` | 4.0 | candidates |

Buckets (share of samples): kernel page zeroing / faults / copy 22.0, other 13.4, lazy per-coin series 12.4, zstd 11.2, signal walk 9.9, minute-bar parse 9.3, table walk 8.8, tick unpack 7.4, hashing / alloc 3.6, levels 2.0.
Call chains (perf dwarf, one run of y08 and of fwd at 299 Hz; the class is the first of a fixed order that any frame of the chain matches; `window-profile/incl-profile.md`): y08 — minute-bar file 39.1 %, table walk 15.4, tick-store read 14.7, lazy series 9.7, levels 9.5, candidates 4.3, table write 1.3; fwd — minute-bar file 24.2, table walk 18.9, tick-store read 17.1, lazy series 11.2, **raw CSV parse 9.2**, levels 8.8, candidates 2.9.

What runs on 1–2 threads at the end of phase 2 (dwarf, bins of 100 ms with ≤ 2 busy threads): y08 0.7 s — 105 of 113 samples are the table write (`write_map_keyed`, `Table::write_bin`, `BufWriter::flush_buf`, page zeroing of the write buffers); fwd 2.0 s — table walk 287 (one heavy lot alone at the end), **raw CSV parse 277**, write 85 of 652 samples. fwd reads 6 coin-days from raw `.csv` (125 files read, 119 tick-store hits); the fwd trades tree holds 1 044 `.csv` day files (4.7 GB, up to 335 MB a day: `ZETAUSDT-2026-12-08`) that were never zipped, and `load_csv` never writes the store. Not traced to the six names (no `strace` on srv).
The exit stage (0.27–0.45 s, one thread) is the kernel freeing 4 GB of anonymous pages (`unmap_page_range`, `free_unref_page_commit`; user `cfree` 13 of 46 samples): not a lever beyond a smaller footprint.

## Item 2 — one new-level list build (list mode, 16 windows, `build_set.sh`, the 1 570-row proxy list = 1 901 rows in the window slices; time pass, load 6–9 from other jobs)

Whole command 160.6 s (измерено): batches (`batch-ext`, 16 processes in a row) 117.6 s + native columns (`xcols`, three families at once) 41.9 s + checks 1.1 s. Inside the batches (sum of 16 windows; `list-report.md`):

| stage | wall s | share of the batch wall | CPU s | cores | wall with ≤ 2 busy threads |
|---|---|---|---|---|---|
| minute-bar load | 35.4 | 31 % | 220.2 (45 % of CPU) | 6.2 | 1.4 |
| list parse / phase 1 | 10.5 | 9 % | 39.7 | 3.8 | 5.2 |
| table (phase 2) | 62.2 | 55 % | 225.3 | 3.6 | 25.8 |
| exit | 5.0 | 4 % | 4.4 | 0.9 | 4.3 |

`xcols` (three processes of 3 threads): 39.4 / 41.8 / 31.3 s, 287 CPU-s in all, 2.3–2.7 cores each; perf (242 CPU-s sampled): `read_day_file` 31.6 %, `store::decode` 15.2, zstd 8.6, page zeroing 9.3 — **65 % is decoding the same coin-days again with the quantity** (the batch has just read them without it). Batches, perf: kernel page work 22.9 %, table walk 16.8, zstd 14.1, bars 12.0, signal walk 11.4, tick unpack 8.5.

## The two levers (модель unless marked)

Both levers are the same on the window path and on the list path; the gains are a model from the phase table above, not a run.

1. **Minute bars are decoded again by every process: load = 19–34 % of a window's wall and 27–50 % of its CPU.** Window path: a decoded per-coin plain file read at the hit cost the plain tick cache measured (about 2× cheaper than the unpack) takes the load CPU −50 %: y08 −0.8 s (−15 %), n1 −0.8 s (−17 %), fwd −0.65 s (−9 %), wb −1.5 s (−15 %); with mapped views (no copy, no page zeroing) up to −1.2 s on y08 (−22 %). Cost: 2.3 GB of decoded bars per window (the engine's own memory line), ≈ 37 GB for 16 windows; `/data` has 14 GB free, so it needs packing or a resident engine. **List path, measured:** `batch-ext` needs the bars only of the coins that have rows in the list (+ BTCUSDT, ETHUSDT): with `--symbols` cut to them (y08 482 → 31 coins, wb 537 → 61) the wall fell **5.6 / 6.7 s → 2.6 s (y08) and 9.3 / 11.8 s → 4.1 s (wb)**, paired under the same load. The tables are equal by coin name: LOT, TICK, FUND and `xmask.bin` byte-equal, every other field of every SIG row equal (74 / 74 and 133 / 133 rows), only the coin index (position in the shorter universe list) and the `syms` / `tmpl` lists differ (`symres-cmp.txt`, `symres-results.txt`). Model for the 16 windows: 117.6 s × (1 − 0.55…0.65) → −65…−76 s, **160.6 s → about 90 s (−42 %)**.
2. **The table stage ends on 1–2 threads: 13–31 % of a window's wall, 25.8 s over the 16 list windows.** Causes seen: the table write is serial (y08 / n1 / wb: `write_map_keyed`, `write_bin`, page zeroing of buffers — 0.7 s on y08), one heavy lot is walked alone at the end (`par_map` hands the plan's rows out in plan order through an atomic counter, not heaviest first), and on fwd six raw `.csv` days are parsed by one thread each (2.0 s). Model: write in parallel streams / overlapped with the build and the heaviest lots first −50 % of the tail: y08 −0.35 s (−6 %), n1 −0.5 s (−10 %), wb −0.7 s (−7 %), list batches −13 s (−8 % of 160.6 s); fwd with its closed `.csv` days zipped and stored −1.5 s (−22 %).
Third, list path only: `xcols` decode (65 % of 287 CPU-s) through a plain `read_day` cache: at the measured 1.2–2× per tick −5…−14 s (−3…−9 %).

## Weak points (what was not checked, how this could mislead)

- **Shared server.** The engine lock was held for every run, but others' jobs outside the lock ran beside (TK-1117 `xgrid` noise runs, rustc builds, `gzip`): load 5–7 at the start of the window runs, 9–11 at the list and equality runs. Three timed runs a window; the wall spread is 0.3–1.9 s (wb 9.2–11.1). The base 5.2 s of y08 was met within noise (5.0–5.6).
- **perf distorts the wall** (y08 5.5 s → 7.6–8.4 s under `perf record`, +38…+53 %; fwd 6.9 → 7.7 s, wb 10.3 → 9.5 s, n1 4.8 → 4.1 s: inside the noise), so perf runs give shares only; the timing and the CPU timeline come from the runs without perf (a poller of 20 ms / 50 ms, cost not measured separately). perf throttles: 78 % of the kernel CPU time was sampled.
- Phase edges are the times at which the poller saw the engine's own log lines (≤ 20 ms late); `start` merges into `load` (0.00 s). Busy thread = ≥ 3 of the last 5 jiffies (10 ms each).
- Call chains: two windows (y08, fwd), one dwarf run each, 299 Hz. The class of a sample is a fixed priority, not a causal split; `[unknown]` stays 6 %.
- The window runs have no signal cache (as the base 5.2 s); with a warm cache phase 1 is a cache read. The list lane has no phase 1 at all.
- The restricted-universe equality is two windows and the batch tables only: `xcols`, the answer of the lane and the md5 gates (`rowcache_gate.sh`, `prove_list.sh`: bytes) were not run on a restricted set — a byte gate fails by construction (the index), so it needs a by-name comparator first. Whether a feature column ever uses the universe size is not checked.
- One list (the proxy list of the wall run, 1 901 rows), one time pass and one perf pass. A real new-level list has other coins.
- The cause of the fwd CSV days is read from the file listing and the perf class, not traced; 6 files of 1 044.
- `/data` was not written (outputs on /dev/shm, deleted at the end); `/data/tk1115p` was not removed (not needed for that reason; `/data` free 14 GB at the start).

## Development paths (a direction, no closure)

What works: the profile is cheap to repeat (`window_profile.sh`, `list_profile.sh`, `prof_report.py`, one lock hold, minutes) and names stages the earlier ranking could not (it ranked the tick decode; that is 7–15 % of the CPU and ≤ 0.5 s of wall; the minute bars are 27–50 %). Try next, smallest first: (1) the restricted universe in `batch_bench.sh batch-ext` / `build_set.sh` (list rows' coins + BTC / ETH) with a by-name table comparator and the `xcols` + answer equality on one set — the largest measured gain (−42 % of a list build, model) for the smallest change; (2) close the `.csv` days of the forward tree (zip + store write) — fwd −1.5 s; (3) heaviest-first `par_map` and a parallel table write; (4) a decoded minute-bar cache (or a resident engine for the window path, where the universe cannot be cut because phase 1 needs every coin's levels); (5) `read_day` plain cache for `xcols`. The list-tables-speed executor (`t3/tk1115-list-row-cache-lean-bars`) works on the same stages: compare before building (1).

## Repro (srv, one lock hold each; code in `tools/p42/tk1115/`)

```
bash window_profile.sh <engine bin> <root on /dev/shm> n1 y08 fwd wb      # REPS=3 PERF_REPS=2 SKIP_PERF=1 PROF_CG=dwarf,16384 PROF_FREQ=299
bash list_profile.sh <engine bin> <root> <list file>                       # PASSES="time perf"
bash symres_check.sh <engine bin> <root> <list file> y08 wb                # full vs restricted universe, md5 + files
python3 prof_report.py windows <root> n1 y08 fwd wb | list <root> <16 windows> | incl <dwarf root> y08 fwd
```
Wrapper `prof_wrap.sh` stands in for the engine binary of `batch_bench.sh` / `build_set.sh` (poller `prof_poll.py`: log-line times and a CPU timeline; `PROF_MODE=perf` records `perf record -e cpu-clock -k mono`).
