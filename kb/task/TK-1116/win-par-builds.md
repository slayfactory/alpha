# TK-1116 — `WIN_PAR` on key-value builds: md5 gate and paired timing

Owner words: «понял тогда вруби супер критика пусть сформирует план для этого для охуитительного ускорения»; «не только одного а все сразу если».
Source: turbo-critic plan `kb/task/TK-1116/rerun-speed-plan.md` (lever B: «`WIN_PAR=4` on key-value builds», model 1.5×, no code). No card edit here.

## Result (измерено)

**Equal and faster, but 1.32×, not the modelled 1.5×, and 24 GB instead of 8 GB.** A key-value build (one level value over 16 windows, `build_set.sh` without `SIGLIST`) gives byte-equal tables at `WIN_PAR` = 1 / 2 / 4: 9 of 9 cold cells, 112 of 112 files each (6 table files × 16 windows + 16 signal-cache files, md5 against the first `WIN_PAR=1` cell). Wall, median of 3 paired rounds, signal cache cold, 16 windows:

Equiv: 21bc79e5c md5 gate scope key-value build (build_set.sh without SIGLIST), WIN_PAR 1 / 2 / 4 vs WIN_PAR=1, 9 of 9 cold cells, 112 of 112 files md5-equal; reference list `win-par-builds/ref-cold.md5` (md5 of the list 22d25772249bb9ec10ba29d66ed6c7f9); cold cache only.

| WIN_PAR | walls, s | median s | mean s | vs `WIN_PAR=1` | paired ratio, rounds 1 / 2 / 3 | busy cores | idle share of 8 | peak anon memory |
|---|---|---|---|---|---|---|---|---|
| 1 | 165.8, 175.8, 175.7 | 175.7 | 172.4 | 1.00× | — | 5.59 | 30 % | 7.8 GB |
| 2 | 148.7, 160.6, 151.2 | 151.2 | 153.5 | 1.16× | 1.11 / 1.09 / 1.16 | 6.48 | 19 % | 15.1 GB |
| 4 | 140.3, 133.0, 119.5 | 133.0 | 130.9 | **1.32×** | 1.18 / 1.32 / 1.47 | 7.54 | 5 % | 24.3 GB (23.0–24.3) |

Per-cell lines: `kb/task/TK-1116/win-par-builds/timing-cold.out`; the md5 reference: `win-par-builds/ref-cold.md5`; driver `tools/p42/tk1116/winpar_timing.sh`, table `tools/p42/tk1116/winpar_summary.py`.

**Why 1.32× and not 1.5×.** One window already uses 5.6 of 8 cores (the engine runs 8 threads per window), so only 30 % of the box is idle to fill: at equal CPU the ceiling is 8 ÷ 5.59 = 1.43×. CPU per set stays near 960 CPU-s (948 / 960 / 983 at `WIN_PAR=1`, 1051 / 1007 / 904 at 4), so the floor at 8 cores is 960 ÷ 8 = 120 s; the best `WIN_PAR=4` cell is 119.5 s, the median 133 s (+11 %). The 1.5× of the plan was taken from the list lane (181.1 → 117.2 s), whose windows are lighter. `WIN_PAR=4` is **CPU-bound at 5 % idle**: more parallelism gives nothing; only less CPU per value does.

**Memory.** Four windows peak at 23.0–24.3 GB of anonymous memory (the plan's 20.3 GB was another build): fine under `MemoryMax=40G` of the exclusive run, **over the 20 GiB cap of a shared-mode run** (`engine-lock.sh` admission) — an OOM kill there. Two windows peak at 14.5–15.1 GB and fit.

## What changed

`tools/p42/tk1115/build_set.sh`: the `WIN_PAR` default is 4 for a key-value build too (was 1); with `P42_MODE=shared` it is 2 (the 20 GiB cap); the list lane keeps 4; `WIN_PAR=<n>` overrides, `WIN_PAR=1` is the old sequence. Checked: the default expression in the five combinations (no list / list × exclusive / shared / unset → 4 / 2 / 4 / 4 / 4) and the override.

## How it was measured (so it can be repeated)

- Binary `/data/tk1116/bv/alpha-master` (md5 `f709c8e79158`), one value: the base config of the u16 set (`x_e25_cn` without its engine filter) with the level value `d=0.87` (a fresh phase-1 key of the TK-1116 rehearsal; the engine refuses the first value tried, `fh=4` with `fw=30`: «fw > 0 требует fh = 0»), all 16 windows, `THREADS=8`.
- One cell = one `build_set.sh` call (batches + native columns + check). The driver takes the engine lock itself (exclusive, `PRIORITY=speed`) for the cell only and passes `NO_LOCK=1 LOCK_HELD=1`, so no lock wait is in the wall and no other engine run is beside it. It first waits until the box is quiet (two 5-s samples under 8 % busy, outside the lock, up to 20 min), then counts the unit's CPU against the system's busy time: foreign CPU over 6 % of ours = CONTAMINATED, the cell is repeated (up to 5 tries). Peak memory: the unit's processes sampled every 0.5 s (anonymous and VmRSS sums, cgroup `memory.current`).
- Sets and the signal cache on tmpfs (`/dev/shm`, deleted after the md5 list is taken: `/data` has 13 GB free, a set is 1.5 GB, 18 cells). Cold = a fresh empty signal cache (phase 1 runs in every window).
- Cell order rotated per round (1 2 4 / 2 4 1 / 4 1 2) so a drift of the box does not sit on one `WIN_PAR`.
- Another job's `cargo` builds and `breakout grid` runs (they take no lock) kept the box busy for most of the session; the first attempt's first cell ran beside one (wall 327.8 s, foreign CPU 153 s, flagged CONTAMINATED, discarded), which is why the driver now waits for quiet before the lock. No cell in the table has foreign CPU above 0.0 s.

## Weak points (what the numbers do not say)

- One value, one binary, one box state: 3 rounds, the spread of `WIN_PAR=4` is 119.5–140.3 s (1.18–1.47× paired); the median 1.32× is not a tight number. 9 cold cells is the whole sample.
- Sets on tmpfs: the 1.5 GB of table writes per build is not on the NVMe `/data` here; on `/data` the writes overlap the compute at 4 windows, the effect was not measured.
- Cold cache only in the table above; the warm (phase 1 cached) case and the engine-thread lever are below.
- The gain of the whole re-run (plan: 20.8 h of builds → 13.9 h at 1.5×): at 1.32× it is 20.8 → ≈ 15.8 h (модель: ÷ 1.32; the 76 builds' own mix of cold and cached phase 1 is not measured).
- `P42_MODE=shared` default 2 is from the measured 14.5–15.1 GB peak, not run in shared mode here (the cell runs hold the exclusive lock).

## Development paths

- Works: 4 windows at once, byte-equal, 1.32× on a cold key-value build; the flag stays, the default is 4 (2 in shared mode).
- Why it stops there: CPU-bound (5 % idle, 120 s floor). The next factor is CPU per value, not width: the batched-values pass (lever D) shares the load, series and decode between values of a window; D × B is less than the product because both draw on the same idle cores (the plan says so; this table gives B's real size, 1.32×, for that product).
- To try next: engine threads per window at 4 windows (`JOB_THREADS`, 32 threads on 8 cores today) — not run here; the warm-cache gate was not run either.
