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
- 6 coins and the full grid: see the "Final numbers" block below (filled by the last run; the scripts are `/data/tk1125/g7-feat/ab.sh` and `full.sh` on srv, unit `alpha-wickentry-g7feat-final`).

## Final numbers

(to be filled: A/B medians of O / C / fix3 on 6 coins; full grid wall and `md5sum -c outputs.md5` 9 of 9; `Equiv:` line)

## Next

1. Read `/data/tk1125/g7-feat/ab/{O,C,F}-{1,2,3}.json|.time` (python median as above) and `/data/tk1125/g7-feat/full/done.txt` (grid rc, rank rc, `md5sum -c` lines, run.json).
2. If `md5sum -c` shows 9 of 9 OK: add the line `Equiv: <head sha of the last code commit d93ff7e1b> outputs.md5 9of9 <md5 of outputs.md5 = b5b1305780059fdf26425e4bfafe7cf8>` here AND in the card `kb/task/TK-1125.md` (the land gate reads the card, not this file).
3. Optional next lever: `Scan::next_entry` (50 % of the run): the rung level `l` and the reach tests are pass-independent per (second, rung); a per-(window, phase, w, side, rung) candidate-second table would cut the repeated per-pass scans.
