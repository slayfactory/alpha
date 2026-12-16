---
id: p42-fast-run
type: runbook
status: running
title: "How an executor runs a П-42 campaign now: PGO binary, window-resident cell-queue driver, --sig-cache, engine-lock priority (TK-1054 part 2)"
date: 2026-12-14
links: [TK-1054, TK-1050, TK-1051, В-304, В-305, В-32, srv, tools/p42/tk1054/driver.sh, tools/p42/tk1054/build-pgo.sh, tools/p42/tk1054/engine-lock.sh]
supersedes: []
---
Owner 13.12.2026 (verbatim): «надо ульра быстро на сколько вохможно чтобюы не ебаться с теастами». Outputs are byte-identical to the old scripts (`run.sh` / `run52.sh`); only the wall changes. Measured numbers and the proof: card [[TK-1054]] Part 2 (TK-1052 campaign, 31 cells x 12 windows, 8 cores): the old `run52.sh` x2 109 s warm / 156 s cold -> this driver 38.5 s warm / 48 s cold (2.8 x / 3.2 x), 2160 output files byte-equal; PGO (explicit request only): -7 % wall / -11 % CPU on one CPU-heavy call (in-sample), no gain on this campaign.

## 0. Windows on srv (check first)

TK-1035 moved `tk947` (m01-m06) and `tk897` (wa, wb, wc, n1) to the Storage Box on 13.12. On srv now: y01-y12 (y08-y12 also have the stored TK-1024 reference for the G-off gate) and fwd. The driver stops at once with a loud line when a window of `WINS` has no data; restore a moved window before using it (rclone from `box:srv-cold/<dir>`; ask the coordinator).

## 1. Binary: the plain build is the default; PGO only on an explicit request (once per source tree of `src/breakout/`; plain 4 min of srv wall, PGO ~17 min)

1. Ship the tree: `git ls-files -z --cached --others --exclude-standard | tar --force-local --null -T - -czf - | ssh <srv> "mkdir -p /data/tk1054/src-<tag> && tar xzf - -C /data/tk1054/src-<tag>"`.
2. Default, one unit: `systemd-run --unit=<own>-build --collect -p MemoryMax=40G -p Nice=10 bash /data/tk1054/src-<tag>/tools/p42/tk1054/build-pgo.sh <tag> /data/tk1054/src-<tag>` builds the plain binary (`release` profile): `/data/tk1054/<tag>/bin/alpha-<tag>-plain` (md5 in the real file name; log `/data/tk1054/<tag>/build.log`). PGO only with the explicit 3rd argument `pgo` (= `builds` plain + lto + instrumented AT ONCE, `train`, `use`, `verify`; one step name also works): binary `alpha-<tag>-pgo`. `PGO_ROOT` changes the base directory.
3. Profile = fixed 22-cell campaign `tools/p42/tk1054/pgo-train-cells.txt` on windows y08 + y10, run twice (sig-cache cold, then warm) by the instrumented binary through the driver, so training takes the engine lock. `verify` runs the plain and the PGO binary on y09 + y11 and `diff -rq`s every output: a difference stops the build. A build that did not pass `verify` is not used for a campaign. Measured (3 repetitions each): no wall gain on the 31-cell TK-1052 campaign (39.4 vs 38.5 s warm); -6.7 % wall (17.4 -> 16.3 s) and -11 % CPU on one CPU-heavy call (22 cells x 3 windows, 8 threads), in-sample on the training cells. PGO is not the default; when it pays is an open question, not a rule.
4. A source change in `src/breakout/` = rebuild (LLVM drops the profile of a changed function; `-pgo-warn-missing-function` prints it). A pure-key change (new parameter key) keeps the profile useful; a campaign that needs the new code path hot adds a cell with it to `pgo-train-cells.txt`.
5. The sig-cache key holds the binary hash: a new binary = a cold cache for every window (the first campaign pays phase 1 once, the next ones read it). Do not rebuild without a source change.

## 2. Campaign

Campaign file: one line per batch `<name> <cells file>` (cells file = the usual `name key=value …` lines). Then, on srv:

    systemd-run --unit=<own> --collect -p MemoryMax=40G -p Nice=10 env P42_XE=<file if the cells use xx= keys> WINS="y01 … y12" PRIORITY=speed JOBS=2 THREADS=4 \
      bash /data/tk1054/src-<tag>/tools/p42/tk1054/driver.sh <binary> <campaign file> <out root>

- `GROUP=win` (default): ONE engine process per window and signal-cache group runs ALL pending batches of the campaign as `--jobs` of one `breakout tick` call (window loaded once, phase 1 signals shared, byte-equal to separate calls: card part 1), through a pool of JOBS processes x THREADS threads (JOBS x THREADS = 8); the next window starts the moment one ends. `GROUP=batch` = one process per batch x window (the old call shape, for comparison). A batch with ` lq=N` goes in its own group (no sig-cache for it).
- The engine lock `/data/p42-engine.lock` is held for the whole campaign. `PRIORITY=speed` (speed work, builds, byte-equal proofs) queues before `research` jobs (default); FIFO inside a class; nothing preempts a running job. **Two modes (TK-1115, [[В-329]]):** `P42_MODE=exclusive` (default; a timing proof, alone) or `P42_MODE=shared` (md5 / byte-equal / null correctness runs, no wall claimed): shared runs side by side, never beside an exclusive holder, and a waiting exclusive keeps new shared takers out. A shared take is admitted only at ≤ 2 engine runs, MemoryMax ≤ 20 GiB each (read from the unit's own cgroup; a run in no capped unit is refused), summed ≤ 48 GiB, `/data` free ≥ 15 GiB; otherwise it refuses at once with the failing number. Start one as `systemd-run --unit=<own> --collect -p MemoryMax=20G -p Nice=10 -E P42_MODE=shared bash <script>`; label cold / warm in the report. `engine-lock.sh` needs `engine_lock.py` beside it (copy both to the srv code directory). Timing scripts pin `P42_MODE=exclusive`. `land_remote` runs beside shared holders, not beside an exclusive one. Scripts that still `flock` the file directly (run52.sh, run45.sh …) do not queue. The test: `bash tools/p42/tk1054/lock-test.sh` (PASS = speed first, FIFO, dead waiter dropped).
- `--sig-cache /data/p42-sigcache` is on (SIGC= empty = off). Output layout and the G-off / G0-a gates are those of run.sh / run52.sh: `<out>/<name>/run/<w>/<cell>/…`, `OFFS` (default `x_e25_cn cn_s6p0_m2`, only cells present in the batch, only windows with a TK-1024 reference; for others `OFFS=` and compare with the old path), `EMPTY`, `REF`, `KEEP=1`.
- Read while it runs: `<out>/<name>/log/<w>.done` = window w of batch name is complete and gated (read its cells now); `<out>/<name>/BATCH_DONE` = the whole batch; `<out>/campaign.log` = progress and the last line (campaign wall, engine idle share, CPU of the cores); `<out>/_unit/<group>-<w>-<batches>.{log,time,jobs}` = the engine log, `wall user sys` of the process, its jobs file. A failed unit stops new starts and the campaign exits 1; the same command again resumes (done windows are skipped).
- Mid-campaign reading: run the reading scripts on the `.done` windows only; a window dir without `.done` is still being written.
- Pool shape `JOBS=2 THREADS=4`; `4 x 2` uses more cores (80 % vs 60 %) but 3 repetitions do not separate its wall from 2 x 4 (26-37 s vs 36-41 s).
- Idle share and CPU: the last line of `campaign.log` (pool idle share, user+sys CPU of the 8 cores); report it with the wall (В-305).
