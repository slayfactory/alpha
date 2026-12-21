# TK-1125 engine speed: the dump-site pass keeps one thread busy (profile, one pool, Equiv)

Owner words (21.12): «на всех ресуосах прогон? или че» · «почему так мало ресурсов задействовано?» · «ну один движок за раз а почему он не загружает машину».
Branch `t3/engine-dump-site-parallel` (base master e1d0d37ae). Binaries on srv: `/data/tk1125/dumpsite/alpha-wickentry-{old,prof2,new1,new2}` (old = master e1d0d37ae unchanged).

## What was measured

Pass = `retune run --stage dump-site --threads 8 --marks --dump-fills --no-overlays` over the coin-out set (74 / 75 / 76 coins, blocks 2026-10 / 11 / 12), one phase.
Master has no `mw` / `mr=P` keys (they live on the unlanded rule-P branches), so the profile pass is the 39 of the 57 cells of `bar100/coinout/H-H-p0` that master reads (the `mr=P` rows dropped, `;mw=100` stripped = 250-ms bars). `/data/tk1125/dumpsite/run_pass.sh` runs it under the engine lock with a 0.5-s sampler of the process CPU (`pass-<label>/cpu.txt`). The stage clock (`src/wickentry/retune/stageclock.rs`) prints wall and process-CPU seconds per stage to stderr and writes `stages_s` to `run.json`.

Real pass (live run, 57 cells, `mw=100`, `pass.log` / `stderr.log` of `bar100/coinout/H-H-p0`): wall 55 s = block loops 22.1 + 18.0 + 6.6 s, marks 7.6 s.

### Profile of the old binary (quiet machine, 39 cells, measured)

| stage | wall s | % of 38.9 s | cpu s | busy of 8 threads |
|---|---|---|---|---|
| ctx load (serial, 3 blocks one after the other) | 1.62 | 4 | 1.61 | 12 % |
| coin loops of the 3 blocks (one block after the other) | 32.07 | 83 | 144.7 | 56 % |
| marks_of (per cell, fixed chunks) | 4.38 | 11 | 30.5 | 87 % |
| marks / dump text, serial | 0.67 | 2 | 0.66 | 12 % |
| book, writes | 0.05 | 0 | 0.1 | - |

CPU sampler (71 samples, 0.5 s): mean 4.55 busy threads; 28 of 71 (39 %) under 1.5 threads, 29 (41 %) at 7 or more.
Why: each block's loop ends on ONE coin: block 2026-10 loop 14.2 s = QUSDT alone 14.2 s (103 windows), block 2026-11 13.2 s = EVAAUSDT alone 13.2 s (98 windows; the next coin 2.9 s), block 2026-12 4.6 s = POWERUSDT alone. Tail idle: 32.8 of 113.6, 63.3 of 105.8, 8.9 of 37.1 thread-s = 105 of 256 = 41 % of the loop's thread time. A coin job is serial (its ledger and positions run window after window), so one coin cannot be split; the next block only started when the last coin of the previous one ended. The thread-s of the three blocks (151.5) / 8 = 18.9 s was the floor for the loops, the loops took 32.1 s.

## What changed (all deterministic: the merge rank, the sums and the dump text are the sequential ones)

1. One pool for the coin jobs of EVERY block (`run_pool`): jobs start heaviest first whatever the block; results enter the global sums through the one `MergeQueue` in the rank of the sequential run (block by block, coin order of the block). Each block keeps the last readable day it had when the blocks ran in turn (`block_last_days`; the process-wide `LAST_DAY` is no longer read by the jobs: `CoinTape::with_last_day`), so block 2026-11 still drops its 4 windows at the tape end (run.json counters equal).
2. Block contexts loaded in parallel (`prepare_blocks`; the first failing block in block order is the run's error).
3. `marks_of` and the dump text take one (cell, phase) at a time by free threads (`write_dump` -> `dump_cell`, joined in cell order).
4. Stage clock (stderr lines `retune: stage ...`, `retune: pool ...`, `stages_s` in run.json).

## Results (new2 = head f3a842044, same 39-cell pass; the srv is shared, the others' builds and passes load it, so every run is listed)

| run | wall s | load at start | note |
|---|---|---|---|
| old, quiet (prof2 instrumented old) | 38.9 | 1.0 | the profile above |
| old, bench 1 / 2 / 3 | 52.8 / 44.3 / 47.6 | 5.5 / 7.0 / 6.6 | load from other jobs; min 44.3, median 47.6 |
| new2, bench 1 / 2 / 3 | 46.7 / 29.0 / 27.9 | 11.8 / 3.7 / 6.4 | bench 1 ran at load 11.8; min 27.9, median 29.0 |
| new2 bench 2 stages | pool 22.6 (tail idle 0.2 of 180.6 thread-s, busy 84 %), marks_of 4.41 (80 %), dump text 0.17 | | sampler: mean 6.39 busy threads, 0 of 51 samples under 1.5 |

Expected on a quiet machine: 0.6 (load) + 18.9 to 19.5 (pool) + 4.2 (marks_of) + 0.3 = about 25 s against 38.9 s. Paired rounds at similar load: old 44.3 to 47.6 s against new 27.9 to 29.0 s (-37 %, measured, shared machine); the quiet-machine old figure is 38.9 s.

## Equiv

`Equiv: f3a842044 d7055c554560d1785ad399056506235b` (head f3a842044 = binary `new2`, md5 0a3d9b45...; reference = master e1d0d37ae = binary `old`, md5 e0ec8636...).
1. `equiv_heads.sh poolref=old poolnew=new2` (1 thread, 12 coins, 4 phases, `--marks`, the three probes of run J / stop / MACD cells): j, stop, macd = 8 of 8 engine files byte-equal each; probe j reference vs the stored master 45c22f351 output 8 of 8; `guard.py equiv` digest d7055c554560d1785ad399056506235b over 24 files (log `/data/tk1125/dumpsite/equiv-heads.log`).
2. The dump pass itself (8 threads, `--dump-fills`, the 39-cell coin-out pass): `pass-bench-old-2/out` vs `pass-bench-new-2/out`, 16 of 16 files byte-equal (book, coin3, marks, margin, positions, endlots, fills, positions-all, macd-shape, overlays, risk), sha256-list digest 4a2149a32271adce for both; earlier new1 (96d014ddf) the same digest. `run.json` counters equal (windows ran / tape missing / dropped at tape end 0 / 4 / 0, cell calls, fingerprint counts).

## Next (resume from here)

1. Nothing open except the verifier. The real 57-cell pass (`mw=100`, rule P) is not on master: after the rule-P branches land, one `bench.sh` round on `bar100/coinout/H-H-p0` gives the real old / new wall (55 s old).
2. Levers left, by size: (a) decode is 74 of 151 thread-s of the pool: `read_day_file` decodes the quantity block and builds the `v` / `bm` columns that `CoinTape::slice` never reads (a slice-only reader would be exact for `t`, `p` but drops the quantity-stream validity check: owner decision); (b) `marks_of` = 4.4 s: `risk::label` 19.8 and `ps.span` 9.1 thread-s of 39 cells, one cell per thread, per-block split would cut the last round; (c) ctx load 0.6 to 1.5 s could overlap the first jobs.
