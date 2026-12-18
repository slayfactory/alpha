# TK-1125 gap 7 — R2 grid speed restore (executor, 18.12.2026)

Owner words (brief): «скорост ьсразу максимальная?»; «нельзя просто взять и написать нужно соблюдать конвенцию скорости»; «всё в раст».
Branch `t3/tk1125-feat-stage-speed-restore`. Code commits: eb847fbee (feat stage), d93ff7e1b (walk + floor/ceil). Rust only; no new `#[allow]`; lint budget 8 of 8 (srv `lint`), `clippy --all-targets -D warnings` clean, `cargo test wickentry` 26 passed (23 old + 3 new equivalence tests).

## 1. Profile (measured, srv, shared load, 6 coins AINUSDT AGTUSDT IDOLUSDT AKEUSDT BRUSDT IRYSUSDT, 3 threads, 3 alternating rounds, medians; O = binary before the lint merge `alpha-wickentry-g7`, C = master 5df1fd6cd)

| stage (thread-s) | O | C | fix1 (feat only) |
|---|---|---|---|
| feat | 3.9 | 8.6 | 3.6 |
| gen | 245.3 | 287.8 | (load noise: 305) |
| wall s | 109.8 | 131.9 | 133.8 (load 7-11) |

- The `feat` 2x is real and fixed (sub-stage timers on C, 33.7 M seconds, 605 k armed = 1.8 %: `ensure` 7.2 of 8.8 thread-s = per-second `push` of 4 NaN arrays x 6 windows; `masks` 0.9, `shares` 0.3, floor arrays 0.3). But `feat` is only ~1.5 % of the grid's thread-seconds.
- The bigger loss is `gen` (85 % of the run): C is 17 % slower than O (3 of 3 rounds). perf, IDOLUSDT, 1 thread: `walk_centre` 11.8 s (O) vs 14.0 s (C); `next_entry` 14.3 vs 14.2; libm `floor` + `ceil` 12 % of the time in both (no SSE4.1 in the baseline build, so a PLT call).

## 2. Changes (all outputs bit-identical)

1. `burst_features_at` (grid.rs): `vec![NAN; n]` once, only armed seconds visited, one fold over the three windows. `share_mask` / `armed_seconds` / `share_at` (gridrun.rs, run.rs): shares and masks only at armed seconds; the fill attributes read the share at the fill's armed second.
2. `walk_centre` (walk.rs): the target of a second computed when the second changes, not per print; mfe / mae from the extremes of `e` (`r = e / entry_p * 1e4` is monotone, so two divisions at the end).
3. `floor_f` / `ceil_f` (filter.rs): arithmetic round (1.5 * 2^52 trick), bit-equal to libm incl. signed zeros, fallback for |x| >= 2^51 / NaN / inf; used in `tick_round` and `next_entry`.
4. Tests (tests.rs): `share_mask_at_armed_seconds_equals_the_full_array_mask`, `base_exit_equals_the_print_by_print_walk` (1 000+ walks vs the old loop, bit for bit), `floor_f_and_ceil_f_are_the_libm_ones_bit_for_bit` (400 k values + edges). Python check of floor_f/ceil_f over 2 M values: 0 mismatches.

## 3. Speed after (measured)

- One coin IDOLUSDT, 1 thread, `perf`, quiet-ish srv: O 39.3 s, C 42.2 s, fix3 26.9 s (580 variants, 1 core): 14.7 / 13.8 / 21.6 variants/s; `gen` 30.9 / 32.6 / 18.6 thread-s. fix3 = 1.46x O, 1.57x C. `next_entry` is now 50 % of the profile.
- 6 coins and the full grid: the "Final numbers" block below (scripts `/data/tk1125/g7-feat/ab.sh` and `full.sh` on srv).

## Final numbers (measured, srv quiet: load 2.6-4.3, shared engine lock, 3 threads, 580 variants)

| run | O (before lint merge) | C (master 5df1fd6cd) | fix3 (d93ff7e1b) |
|---|---|---|---|
| 6 coins, median of 3 alternating rounds, wall s | 101.3 | 108.3 | **59.0** |
| 6 coins, variants/s (580 / wall) | 5.72 | 5.36 | **9.83** |
| 6 coins, `gen` / `feat` thread-s (median) | 226.3 / 3.8 | 242.9 / 7.1 | 117.5 / 3.0 |
| 6 coins, user CPU s (median) | 274.7 | 293.9 | 163.9 |
| full R2 grid, 71 coins, 1 835 windows, 1 092 cell-phases, wall s | 224.8 (earlier run) | 251.8 (earlier run, load 3-8) | **146.2** |
| full grid, variants/s | 2.58 | 2.30 | **3.97** |

- fix3 is 1.72x O and 1.84x C on 6 coins (cores 3 in all runs); the full grid is 1.54x the run before the lint merge and 1.72x master. `feat` 9.7 thread-s on the full grid (C: 26.5, O: 11.6).
- Outputs: the 6-coin outputs of O, C and fix3 are identical (cells.tsv + 4 x percoin-ph*.tsv, one md5 over the five); the full grid + `rank` with fix3: `md5sum -c outputs.md5` all nine OK (`/data/tk1125/g7-feat/full/done.txt`).
- Honest limits: O and C of the full grid are the earlier runs (different load); the 6-coin table is the equal-load comparison. fix1 (feat only) was measured in the first A/B round only: feat 3.6 vs 8.6 thread-s, wall within the load noise (the feat stage is ~1.5 % of the grid). The gain is mostly `walk_centre` and the libm `floor` / `ceil` calls, not `feat`.

Equiv: d93ff7e1b outputs.md5 9of9 b5b1305780059fdf26425e4bfafe7cf8

## Next

1. The coordinator copies the `Equiv:` line into the card `kb/task/TK-1125.md` (the land gate reads the card text or `docs/research/reviews/`; this executor did not edit the shared card).
2. Verifier: byte identity is shown above; the diff is `grid.rs`, `gridrun.rs`, `run.rs`, `walk.rs`, `filter.rs`, `scan.rs`, `tests.rs`.
3. Optional next lever: `Scan::next_entry` is now ~50 % of the profile (1 coin, 1 thread: 13.5 of 26.9 s): the rung level `l` and the reach tests are pass-independent per (second, rung); a per-(window, phase, w, side, rung) candidate-second table would cut the repeated per-pass scans (needs its own equality test).

## Merge with master f6a9acbbf (executor, 18.12.2026) — state at context 265k

- Merge commit made on `t3/tk1125-feat-stage-speed-restore` (conflict only in `gridrun.rs`: imports, and the masks block now reads `pa_act = pa.acts.first()`). Merged binary on srv `/data/tk1125/wickentry-bin/alpha-wickentry-m1.<md5>`.
- Running on srv: unit `alpha-wickentry-g7feat-m1` (script `/data/tk1125/g7-feat/full-m1.sh`: full grid + rank + `md5sum -c`, result `/data/tk1125/g7-feat/full-m1/done.txt`). Test / lint / clippy logs of the merged tree: scratchpad `test-m1.log`, `lint-m1.log`, `clippy-m1.log` (srv gates queued by `vps-check.sh`).
- Left to do: read `done.txt` (9 of 9 and `wall_s`); if all green re-anchor the card `Equiv:` line in `kb/task/TK-1125.md` to the merged head sha (same digest `b5b1305780059fdf26425e4bfafe7cf8`), commit (subject without fix / perf / speed / быстр / pgo), push, report.
