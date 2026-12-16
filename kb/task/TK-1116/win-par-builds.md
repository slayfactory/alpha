# TK-1116 — `WIN_PAR` on key-value builds: md5 gate and paired timing

Owner words: «понял тогда вруби супер критика пусть сформирует план для этого для охуитительного ускорения»; «не только одного а все сразу если».
Source: turbo-critic plan `kb/task/TK-1116/rerun-speed-plan.md` (lever B: «`WIN_PAR=4` on key-value builds», model 1.5×, no code). No card edit here.

## Result (измерено)

**Equal and faster: 1.32× on a cold signal cache (1.18–1.47× paired), 1.59× with phase 1 cached (1.56–1.59×); the model said 1.5×. The price: 24 GB peak (cold) instead of 8 GB.** A key-value build (one level value over 16 windows, `build_set.sh` without `SIGLIST`) gives byte-equal tables at `WIN_PAR` = 1 / 2 / 4: 9 of 9 cold cells and 9 of 9 warm cells, 112 of 112 files each (6 table files × 16 windows + 16 signal-cache files, md5 against the first `WIN_PAR=1` cold cell; the warm cache primed at `WIN_PAR=4` equals the cold reference's cache, 16 of 16; the 2 extra cells below too). Wall, median of 3 paired rounds, 16 windows. **Cold signal cache** (a new level value: phase 1 runs in every window):

Equiv: 21bc79e5c md5 gate scope key-value build (build_set.sh without SIGLIST), WIN_PAR 1 / 2 / 4 vs WIN_PAR=1, 9 of 9 cold cells, 112 of 112 files md5-equal; reference list `win-par-builds/ref-cold.md5` (md5 of the list 22d25772249bb9ec10ba29d66ed6c7f9); cold cache only.

Equiv: 502b739ab md5 gate scope key-value build (build_set.sh without SIGLIST), WIN_PAR 1 / 2 / 4 vs WIN_PAR=1, 9 of 9 warm cells (phase 1 cached; cache primed at WIN_PAR=4, 16 of 16 cache files equal to the cold reference) and 2 cold cells with JOB_THREADS 4 and 2 at WIN_PAR=4, 112 of 112 files md5-equal in each; same reference list `win-par-builds/ref-cold.md5` (md5 of the list 22d25772249bb9ec10ba29d66ed6c7f9).

| WIN_PAR | walls, s | median s | mean s | vs `WIN_PAR=1` | paired ratio, rounds 1 / 2 / 3 | busy cores | idle share of 8 | peak anon memory |
|---|---|---|---|---|---|---|---|---|
| 1 | 165.8, 175.8, 175.7 | 175.7 | 172.4 | 1.00× | — | 5.59 | 30 % | 7.8 GB |
| 2 | 148.7, 160.6, 151.2 | 151.2 | 153.5 | 1.16× | 1.11 / 1.09 / 1.16 | 6.48 | 19 % | 15.1 GB |
| 4 | 140.3, 133.0, 119.5 | 133.0 | 130.9 | **1.32×** | 1.18 / 1.32 / 1.47 | 7.54 | 5 % | 24.3 GB (23.0–24.3) |

**Warm signal cache** (the same value again on a cache that already holds it: phase 1 is a hit in every window; the case of an entry-side value on a cached phase 1):

| WIN_PAR | walls, s | median s | mean s | vs `WIN_PAR=1` | paired ratio, rounds 1 / 2 / 3 | busy cores | idle share of 8 | peak anon memory |
|---|---|---|---|---|---|---|---|---|
| 1 | 155.9, 148.8, 158.2 | 155.9 | 154.3 | 1.00× | — | 5.39 | 32 % | 6.3 GB |
| 2 | 173.5, 122.8, 139.8 | 139.8 | 145.4 | 1.12× | 0.90 / 1.21 / 1.13 | 6.09 | 24 % | 11.7 GB |
| 4 | 97.8, 95.2, 101.1 | 97.8 | 98.0 | **1.59×** | 1.59 / 1.56 / 1.56 | 7.57 | 5 % | 19.4 GB (17.2–19.4) |

The `WIN_PAR=2` warm cell of round 1 (173.5 s) is slower than `WIN_PAR=1` with no foreign CPU on the books: noise the CPU counter does not see (memory bandwidth or disk of the other job); `WIN_PAR=4` is steady (97.8 / 95.2 / 101.1 s). Phase 1 itself is a small part of a build: a hit saves 10 s at `WIN_PAR=1` (155.9 against 165.8–175.8) but 35 s at 4 windows (97.8 against 119.5–140.3).

**Engine threads per window at 4 windows** (extra, cold cache, one cell each, same md5 gate 112 of 112): `JOB_THREADS=4` 146.9 s, `JOB_THREADS=2` 148.5 s, against 119.5–140.3 s (median 133.0) at the default 8: fewer threads per window do not help (CPU 1103 / 1092 CPU-s against about 990; peak 24.6 / 26.0 GB); the default stays.

Per-cell lines: `kb/task/TK-1116/win-par-builds/timing-cold.out` and `timing-warm-and-extra.out`; the md5 reference: `win-par-builds/ref-cold.md5`; driver `tools/p42/tk1116/winpar_timing.sh`, table `tools/p42/tk1116/winpar_summary.py`.

**Why 1.32× and not 1.5×.** One window already uses 5.6 of 8 cores (the engine runs 8 threads per window), so only 30 % of the box is idle to fill: at equal CPU the ceiling is 8 ÷ 5.59 = 1.43×. CPU per set stays near 960 CPU-s (948 / 960 / 983 at `WIN_PAR=1`, 1051 / 1007 / 904 at 4), so the floor at 8 cores is 960 ÷ 8 = 120 s; the best `WIN_PAR=4` cell is 119.5 s, the median 133 s (+11 %). The 1.5× of the plan was taken from the list lane (181.1 → 117.2 s), whose windows are lighter. `WIN_PAR=4` is **CPU-bound at 5 % idle**: more parallelism gives nothing; only less CPU per value does. With a cached phase 1 the CPU per set is 830 CPU-s at `WIN_PAR=1` and 730–765 at 4 (floor 91–96 s, measured 95.2–101.1 s), so the gain is larger (1.59×).

**Memory.** Four windows peak at 23.0–24.3 GB of anonymous memory on a cold cache, 17.2–19.4 GB on a warm one (the plan's 20.3 GB was another build): fine under `MemoryMax=40G` of the exclusive run, **over the 20 GiB cap of a shared-mode run** (`engine-lock.sh` admission) on a cold cache — an OOM kill there. Two windows peak at 14.5–15.1 GB cold, 11.1–11.7 GB warm, and fit.

## What changed

`tools/p42/tk1115/build_set.sh`: the `WIN_PAR` default is 4 for a key-value build too (was 1); with `P42_MODE=shared` it is 2 (the 20 GiB cap); the list lane keeps 4; `WIN_PAR=<n>` overrides, `WIN_PAR=1` is the old sequence. Checked: the default expression in the five combinations (no list / list × exclusive / shared / unset → 4 / 2 / 4 / 4 / 4) and the override.

## How it was measured (so it can be repeated)

- Binary `/data/tk1116/bv/alpha-master` (md5 `f709c8e79158`), one value: the base config of the u16 set (`x_e25_cn` without its engine filter) with the level value `d=0.87` (a fresh phase-1 key of the TK-1116 rehearsal; the engine refuses the first value tried, `fh=4` with `fw=30`: «fw > 0 требует fh = 0»), all 16 windows, `THREADS=8`.
- One cell = one `build_set.sh` call (batches + native columns + check). The driver takes the engine lock itself (exclusive, `PRIORITY=speed`) for the cell only and passes `NO_LOCK=1 LOCK_HELD=1`, so no lock wait is in the wall and no other engine run is beside it. It first waits until the box is quiet (two 5-s samples under 8 % busy, outside the lock, up to 20 min), then counts the unit's CPU against the system's busy time: foreign CPU over 6 % of ours = CONTAMINATED, the cell is repeated (up to 5 tries). Peak memory: the unit's processes sampled every 0.5 s (anonymous and VmRSS sums, cgroup `memory.current`).
- Sets and the signal cache on tmpfs (`/dev/shm`, deleted after the md5 list is taken: `/data` has 13 GB free, a set is 1.5 GB). Cold = a fresh empty signal cache (phase 1 runs in every window); warm = the cache of a cold `WIN_PAR=4` build of the same line copied in (a first warm design with `e=0.29` on top missed in every window — the signal key holds `e` — and was dropped). Cell counts: 9 cold + 9 warm + 2 extra = 20 timed cells, one unmeasured priming build.
- Cell order rotated per round (1 2 4 / 2 4 1 / 4 1 2) so a drift of the box does not sit on one `WIN_PAR`.
- Another job's `cargo` builds and `breakout grid` runs (they take no lock) kept the box busy for most of the session; the first attempt's first cell ran beside one (wall 327.8 s, foreign CPU 153 s, flagged CONTAMINATED, discarded), which is why the driver now waits for quiet before the lock. All 20 timed cells of the tables had foreign CPU 0.0 s (alone); the one discarded cell is the last line pair of `timing-cold.out`.

## Weak points (what the numbers do not say)

- One value, one binary, one box state: 3 rounds, the spread of `WIN_PAR=4` cold is 119.5–140.3 s (1.18–1.47× paired); the median 1.32× is not a tight number (warm: 1.56–1.59×, tight). 18 cells of the table are the whole sample; the thread cells are one run each.
- Sets on tmpfs: the 1.5 GB of table writes per build is not on the NVMe `/data` here; on `/data` the writes overlap the compute at 4 windows, the effect was not measured.
- The warm case repeats the SAME line on a cache that holds it (every window a hit); an entry-side value whose phase 1 is shared with an earlier value is the same code path, but its tables are not the ones compared here.
- The gain of the whole re-run (plan: 20.8 h of builds → 13.9 h at 1.5×): at 1.32× (every build a new level value) it is 20.8 → ≈ 15.8 h, at 1.59× (every build on a cached phase 1) ≈ 13.1 h (модель: ÷ the ratio; the mix of the 76 builds and the 398 variants is not measured, the plan reads the 398 as an upper case of cold builds, so the cold figure is the central one).
- `P42_MODE=shared` default 2 is from the measured 14.5–15.1 GB peak, not run in shared mode here (the cell runs hold the exclusive lock).

## Development paths

- Works: 4 windows at once, byte-equal, 1.32× on a cold key-value build; the flag stays, the default is 4 (2 in shared mode).
- Why it stops there: CPU-bound (5 % idle, 120 s floor). The next factor is CPU per value, not width: the batched-values pass (lever D) shares the load, series and decode between values of a window; D × B is less than the product because both draw on the same idle cores (the plan says so; this table gives B's real size, 1.32×, for that product).
- Not a lever (measured): fewer engine threads per window at 4 windows (`JOB_THREADS` 4 or 2, slower than 8, one cell each); 8 windows at once would need ≈ 48 GB (догадка: 2 × 24 GB) and the box is already CPU-bound.
