# TK-1116 — batched level / entry values: several values in ONE engine pass (16.12.2026)

Owner words (the brief): «Мы все делаем чтобы ускориться кратно в наш ботлнек?» Lever 2 of the re-run estimate v3 (`rerun-everything-v2-2026-12-16.md`, «batching values of one item 2.2× on the 76 builds, модель, no consumer yet»).

## Result (first)

- **Measured, exclusive lock, alone on srv, 3 paired rounds, fresh values, no signal cache, native columns included: one batched pass over N values against N separate builds = 2.25× at N = 3 and 2.99× at N = 5 on 4 small windows (y08, n1, wb, fwd); 1.91× at N = 3 on 4 heavy windows (y10, y11, m04, wa)** (median of the three per-round paired ratios; the ratios of the medians of the cells are 2.35 / 3.06 / 1.80, both shown in the table). Over all 8 windows at N = 3, per-round sums of the two sets: **2.00×** median (2.13, 2.00, 1.90; ratio of the median sums 377.3 s → 190.0 s = 1.99×). The estimate's 2.2× is «модель»; the rehearsal measured 1.9× on 16 windows.
- **The engine pass already existed in master**: `P42_XBATCH` (TK-1108 part B) builds one union table of N entry configs per window and shares the bars load and the ONE tick-decode pass of phase 1 between all signal keys («заданий сигналов 3» in one pass); `Batch::view(i)` is the table of value i, equal to `table::build` of that value alone. What was missing: a way to put each value's table set on disk for a byte comparison, and the gate. Added: `P42_XBATCH_SPLIT=<dir>` (opt-in, default off; `batch.rs write_split`), three scripts under `tools/p42/tk1116/`.
- **Equality: 20 of 20 (value, window) pairs byte-equal** to the master binary's own single-table hook (5 values × y08, n1, wb, fwd; `xtable.json`, `xtable.bin`, `xtable.xm` except the 8-byte mtime field of the map header: 3 of 3 files in every pair; `guard.py equiv`: 40 files, digest `f5a1238b97814de732e7371744c8c72e`).
- **Caveat that changes the decision: the batch accepts only values that differ in the phase-1 signal keys (`SigCfg`) or the feature filter** (`batch.rs compatible`: `exit`, `port`, `mk`, `ek`, `xb` must be equal, else «put them in separate batches»). Of the 76 key-value builds in the estimate, 44 are L-70 (a phase-1 level key); the entry-fill-key items (TK-660 / 655 / 851 / 879, by the critic's reading of titles) may not fit one batch; **how many of the 398 first-generation variants differ only in signal keys: не посчитано** — it decides the lever (17.5 h of ≈ 26 h).

## Step 1 — how a value becomes a build, stage shares

One value = `build_set.sh` (phase 1 on the value's key, then phase 2 and the union table, then `breakout xcols` on the table) per window, 16 windows. The engine log of `breakout tick` has the stages (there is no `P42_XTIMES` in this tree: the stage lines of the log are used; `kb/task/TK-1116/rehearsal-2026-12-16.md` row 8 holds the first batch measurement). Sums over 16 windows from the rehearsal logs (master `490bd7f0e`, `/data/tk1116/reh/sets/rh8_a` one value, `rh8b3` three values; «фаза 1 готова за» and «готово» are cumulative from the process start):

| stage (16 windows, s) | 1 value | 3 values in one pass | per extra value |
|---|---|---|---|
| symbols / minute bars load | 42.6 (31 %) | 38.2 | 0 (shared) |
| phase 1: tick decode, levels, signals | 40.5 (29 %) | 49.1 | +4.3 (the decode is shared, only the signal job is added) |
| union table build (`table::build` per union row) | 45.5 (33 %) | 90.6 | +22.5 |
| table write | 8.8 (6 %) | 24.4 | +7.8 |
| engine pass total | 137.5 | 202.7 | +32.6 (24 %) |
| native columns (`xcols`, rehearsal) | 35–43 | 62.1 | ≈ +11.5 |

Fixed part of a value build ≈ 75 % (bars + decode, paid once per pass), marginal ≈ 25–27 % → ≥ 1.5× possible at N = 3 (1.9× by these sums), so the prototype step was done. On the 4 small windows of this task: engine tick 31.8 s + native columns 19.8 s a value separately (62 % / 38 %); batched N = 5: 53.1 s + 30.3 s for all five.

## Equality gate (item 3)

`tools/p42/tk1116/values_eq_gate.sh`: values p d=0.87, q tau=0.13, r e=0.29, s d=0.74, t tau=0.27 (`values5.txt`, base `a tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.25 …`). Old side = master binary `alpha-master` (md5 `f709c8e79158c752ba0cf118938036c7`, master `349505701`): `breakout tick` per value with `P42_XTABLE` (the engine's single-table hook). New side = `alpha-split` (md5 `927b1c7753747f7cc3216d57bd4dc02b`, commit `b61d30879`): ONE `breakout tick` per window with all five lines, `P42_XBATCH` + `P42_XBATCH_SPLIT`. Windows y08, n1, wb, fwd. Result `eq-gate.log`: every `EQ <w> <id> 3/3`, `EQ-ALL equal`. Union stats (y08, 5 values): 437 stream rows → 318 union rows (1.37 per row: the signals shared by neighbouring values are built once).
`Equiv: guard.py equiv scope batched-values, new 927b1c77… old f709c8e7…, 20 pairs, 40 files md5-equal, digest f5a1238b97814de732e7371744c8c72e` (private ledger on srv, the live ledger not written; record `equiv-row.json`).
Shared mode was tried first (`P42_MODE=shared`) and refused: «data disk free 13.3 GiB is below 15.0 GiB»; the correctness passes took the exclusive lock.
Unit test `split_writes_the_single_table_files_of_every_value` (`src/breakout/xgrid/batch/tests.rs`) + the 8 tests of the module: `vps-check test breakout::xgrid::batch` on srv, 9 passed (`test-xgrid-batch.log`).

## Timing (item 4)

`tools/p42/tk1116/values_timing.sh`, one exclusive lock hold per set, rounds alternate the order of the cells, `SIGC` empty (phase 1 computed in every pass: a fresh value; the cache write is not paid by either side), outputs on tmpfs (`/data` had 12–14 GB free), `MemoryMax=20G`, `systemd-run`, no `pkill`. A cell = engine pass(es) + native columns, wall measured around the script.

| set | N | separate (s, 3 rounds) | batched (s, 3 rounds) | paired median ratio (per-round ratios) · ratio of medians |
|---|---|---|---|---|
| small 4 (y08 n1 wb fwd) | 3 | 152.7, 151.8, 144.1 | 64.6, 70.7, 64.0 | **2.25** (2.36, 2.15, 2.25) · 2.35 |
| small 4 | 5 | 270.4, 257.5, 250.3 | 84.2, 86.7, 83.6 | **2.99** (3.21, 2.97, 2.99) · 3.06 |
| heavy 4 (y10 y11 m04 wa) | 3 | 252.1, 225.5, 217.2 | 125.4, 118.0, 126.0 | **1.91** (2.01, 1.91, 1.72) · 1.80 |

How the cells were made: the N = 3 separate cell of the small set is the sum of the steps of values p, q, r inside the N = 5 separate run (the same work, not a run of its own); the batched N = 3 cell (`bat3`) always ran LAST in its round, after the N = 5 cells, so its page cache was the warmest. Heavy set: N = 3 only, `sep` and `bat` alternate by round. Logs: `time-small4.log`, `time-heavy4.log` (`CELL` lines + every step's `TIME`). Small windows, N = 3 → 5: +19.6 s for two values = **9.8 s a value** (19 % of a separate value's 51 s), fixed ≈ 35 s. Heavy windows have almost no shared signals (y10: 659 stream rows → 625 union) and a table build of 19.6 s of 28.3 s engine, so the gain there is the fixed part and the native columns only.

## What it means for the re-run (модель, two measured points per window set)

Per-value cost c(N) = (F + m·N) / N; the 16-window rehearsal gives F ≈ 127 s, m ≈ 46 s (engine 32.6 + columns 11.5) against 172.8 s separately: N = 3 → 1.9×, N = 10 → 2.9×, N = 44 → 3.5×, asymptote 3.7× (the small-window fit gives 5.2×: the gain depends on how much of the table work is shared). **Not measured above N = 5**; the union table grows with N (y10, N = 3: 626 MB table + its map; `xtable.xm` is 1.2× `xtable.bin`), so a batch of tens of values needs the disk and memory counted first. Applied to L-70 (44 builds, 1.9 h) in four batches of 11 at ≈ 3.0×: 1.9 → 0.64 h; the 76 builds 3.34 → ≈ 2.1 h (−1.3 h, −5 % of ≈ 26 h); with all 398 first-generation variants batchable at N ≥ 20 at ≈ 3.3× the 17.5 h would be ≈ 5.3 h («догадка», the condition above not counted).

## Attack on this result

- The 2.99× is the small-window mix (fixed cost large, signals overlapping 1.37× per row); the heavy windows give 1.91×, the 16-window rehearsal 1.9×: the number for the real set is ≈ 2× at N = 3, not 3×.
- Separate cell = the master path as `build_set.sh` runs it (a batch of ONE line + `xcols` per value); no signal cache on either side; a repeat of a value on a warm cache skips phase 1 in the separate path, so the separate cell is the fresh-value cost.
- Cache state: the first cell of a round meets a colder tick store (round 1 separate cells were the slowest: 270.4 and 252.1 s); the ratio medians are over three rounds with alternating order.
- Not compared: the native columns per value (one `xcols` run on the union against `xcols` of each separate table; the columns are per row, but the row sets differ — a per-row compare through `(sym, sig_ms)` is not written); the lane consumer; windows other than the 4 + 4 above.
- `P42_XBATCH_SPLIT` writes the tables for the gate; a consumer reads the union through `breakout xgrid --table <batch dir> --entry <id>` (`batch::read_table`, the masked view) or `--entries` with the spec axis `en` (TK-1112), no split needed.
- `build_set.sh` still takes the first line of its base file only (`head -1`); the idea lane (`idea.sh`) writes ONE base config `a`: a multi-value set for the lane is not built (the card's «no consumer yet» stays true for the lane).

## Next

1. Count how many of the 398 first-generation variants and of the 76 builds differ only in `SigCfg` / filter keys (the batch condition) — decides whether lever 2 is 5 % or about 40 % of the re-run.
2. `build_set.sh` accepting several lines (one batch dir with N configs, the lane picks a config by id, `--entry`), then one batch of ≈ 10 values on 16 windows: measure N = 10 and the disk / memory of the union.
3. The table build per union row is the remaining marginal cost (19.6 of 28.3 s on y10): the row cache of TK-1115 on the phase-1 path would take repeated signals across batches.

Repro (srv): `values_timing.sh` and `values_eq_gate.sh` in `tools/p42/tk1116/`; binaries `/data/tk1116/bv/alpha-master`, `/data/tk1116/bv/alpha-split`; values `values5.txt`.
