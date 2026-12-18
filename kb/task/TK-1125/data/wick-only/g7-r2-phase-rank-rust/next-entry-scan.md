# TK-1125 gap 7 — the entry scan of the R2 grid: candidate seconds per rung (executor, 19.12.2026)

Owner words (brief): «скорост ьсразу максимальная?».
Branch `t3/tk1125-next-entry-scan` (from `t3/tk1125-feat-stage-speed-restore` merged with master 63d6b3f51; the restore branch is not on master yet). Code commit 518bfb74f. Rust only, no new `#[allow]`; lint budget 8 of 8, `clippy --all-targets -D warnings` clean, `cargo test wickentry` 29 passed (two of them new).

## 1. Profile before (measured, srv, `perf record -F 499`, full R2 grid, 71 coins, 3 threads, binary `alpha-wickentry-nes-before` = the restore head merged with master, engine lock, load 4.4)

| symbol | share |
|---|---|
| `Scan::next_entry` | **49.3 %** |
| `walk_centre` | 21.9 % |
| `grid_filter` | 4.6 % |
| `second_arrays` | 4.2 % |
| `read_day_file` | 1.8 % |
| `SeriesAcc::finalise_before` | 1.8 % |

The notes of the restore branch gave 50 %: confirmed. The run with perf: wall 148.9 s, `gen` 318.8 thread-s of 438.

## 2. The change

The grid ran 145 passes (17 floor-only + 128 gated) per (window, phase), each with 20 rung slots (2 sides x 10 multiples), and every slot walked the armed seconds of the window from the window start until its first fill: 2 900 walks over the same seconds. Per (second, rung) the level `l`, the floor test, the last-print test and the reach test (`smin` / `smax`) depend on the window W (base, unit) and the floor (sigma, floor) only; the arming mask (a subset of the phase's mask, share gates) and the depth gate `dmaxv` are the two things a pass adds.

- `Scan::build_cands` (scan.rs): once per (window, phase, W, floor) = 17 sets, over the armed seconds of the phase, per side the rungs in order of the multiple: the same arithmetic as `next_entry` (`floor_f` / `ceil_f`, the same expressions), the seconds that pass the four tests, with the first print through the level (`Cand { s, i, l, dep = sd * (centre - l), un }`). The unreached rung of a second ends its rung loop (the levels move one way with the multiple: not when a number is NaN or infinite).
- `Scan::next_entry_cands`: the second the scan enters after its first print (the window start, a re-entry) is scanned by `next_entry` itself, bounded to the end of that second; from the next second on the candidates of the rung are read (binary search to the second, then the pass's own arming mask `act[s]`, the depth gate `dep > dmaxv * un`, and `i < i1`). A start before the table's or another `i1` falls back to `next_entry`.
- `Scan::entry` (the call `gen` makes) takes the table when the scan carries `cands`; `run.rs` (the other bases) passes `cands: None` and keeps `next_entry`, which is unchanged and is the reference of the tests.
- gridrun.rs: the sets are built lazily per (window, phase) in a `HashMap` keyed by (W, floor).

## 3. Equivalence (measured)

- `the_candidate_scan_equals_the_second_by_second_scan_on_random_inputs`: 12 random tapes (gaps, empty seconds, prints before the grid, NaN / zero / negative / infinite units, NaN sigma and last prints, infinite lows), 4 floor / depth-gate settings, two masks (the arming mask and a thinner one), about 40 starts per case incl. the window start, the next prints and second boundaries, both sides, 10 rungs, two `i1`; every `Option<Entry>` equal as a Debug string (bit-level for the floats).
- `gen_with_the_candidate_scan_gives_the_same_fills`: `gen` with and without the table, 10 tapes x 2 floors x 4 (share gate, cap, re-entry) settings: fills and refusal counters equal.
- Full grid: `md5sum -c outputs.md5` all 9 OK on the output of the after binary (`/data/tk1125/nes/ab/after-1`), and `cmp` of `cells.tsv` + `percoin-ph{0,250,500,750}.tsv` before vs after identical in all 3 rounds (15 of 15). The binary built from the head 518bfb74f (`alpha-wickentry-nes-final`, md5 3192cbb7…): the full grid + `rank` + `md5sum -c outputs.md5` all 9 OK (`/data/tk1125/nes/eq-final/done.txt`, digest of `outputs.md5` b5b1305780059fdf26425e4bfafe7cf8), wall 77.1 s at load 3.6.

## 4. Speed (measured, srv, full R2 grid, 71 coins, 1 835 windows, 580 variants, 3 threads, engine lock, 3 rounds alternating before / after, script `/data/tk1125/nes-ab.sh`)

| round | before wall s (load1 at start) | after wall s (load1 at start) |
|---|---|---|
| 1 | 163.6 (10.9) | 76.7 (6.9) |
| 2 | 148.1 (3.6) | 76.3 (4.2) |
| 3 | 147.0 (3.1) | 76.8 (3.1) |
| **median** | **148.1** | **76.7** |

`gen` thread-s (median): 308.4 before, 101.5 after; `marks` 21.2 / 21.0. The wall is 1.93x shorter (variants/s 3.9 -> 7.6). The rounds at load 3-4 (2 and 3) are the like-for-like pair: 147.5 -> 76.5 s. Other jobs ran on srv (load up to 11 in round 1: another executor's `alpha-wick sizenull`), which is why the load is listed per run.

## 5. Profile after (measured, srv, `perf record -F 499`, full grid, binary `alpha-wickentry-nes-after`, load 2.9, wall 76.8 s)

| symbol | before | after |
|---|---|---|
| `walk_centre` | 21.9 % | **43.7 %** |
| `grid_filter` | 4.6 % | 9.0 % |
| `second_arrays` | 4.2 % | 8.3 % |
| `finalise_before` | 1.8 % | 3.6 % |
| `read_day_file` | 1.8 % | 3.5 % |
| `burst_features_at` | 1.5 % | 3.0 % |
| `Scan::next_entry` | 49.3 % | not in the list (the table build `build_cands`: 1.2 %) |

Stage thread-s (run.json, median of the runs after): decode 27-33, filter 36, arrays 22, feat 10, gen 101-105, marks 21.5.

## Next (levers, in the order of the profile; none is started)

1. `walk_centre` is 44 % of the grid now. The nine passes of one (W, floor) pair walk mostly the same fills: the walk is a function of (entry print, side, level, target) alone (`walk_centre(t, p, ie, entry_p, sd, tick, lat, gc, w0, level, target)`), so a per-(window, phase) memo keyed by those five values (the level and the target as bit patterns) would walk each distinct fill once. Needs its own equality test (memo vs plain walk on the same fills) and the count of distinct fills per fill taken (not measured yet).
2. `grid_filter` + `second_arrays` + `read_day_file` + `decode` (about 25 %, the per-window work shared by the 145 passes): `second_arrays` is built per phase from the same tape; the four phases share the tape and could share the second index when the phase shift keeps the second boundaries (not measured).
3. The table build is 1.2 %: sharing it across the floors of one W (only the sigma / floor test differs) would save under 1 %: not worth it now.
