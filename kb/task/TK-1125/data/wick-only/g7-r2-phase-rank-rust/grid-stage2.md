# TK-1125 gap 7 — the per-window stages of the R2 grid after the walk memo (executor, 19.12.2026): symbol profile, first levers

Owner words (brief): «скорост ьсразу максимальная?».
Branch `t3/tk1125-grid-stage2` from master 57a05eeb7 (the walk memo landed there). Rust only, no new `#[allow]`.

## 1. Symbol profile of the full R2 grid (measured, srv, perf `-F 149 --call-graph dwarf`, binary of the walk-memo head 90d430c75, 71 coins, 145 passes, 3 threads, engine lock, load 0.6, wall 47 s)

Share of the samples, a symbol counted with the libc / kernel / zstd time spent inside it (owner attribution of the call graph; the flat `perf report` shows the memmove of the sorted window as anonymous libc addresses):

| symbol | share | of which libc / kernel |
|---|---|---|
| `grid_filter` | **28.7 %** | libc 11.9 (the `memmove` of `SortedWin::replace`) |
| `second_arrays` | 14.4 % | - |
| `read_day_file` (+ `store::decode` 4.0) | 10.3 | zstd 1.6, kernel 1.7 |
| `SeriesAcc::add` | 8.4 % | libc 6.7 (`resize` zero fill of the series) |
| `SeriesAcc::finalise_before` | 5.9 % | - |
| `burst_features_at` | 5.3 % | - |
| `run_coin_grid` own | 4.1 % | - |
| `tick_of` | 2.4 % | the sort of the first 200 000 prices per window |
| `walk_centre` | 2.3 % | - |
| `Scan::build_cands` | 2.0 % | - |
| `window_closes` | 1.6 % | - |

Stage thread-s of the same run (run.json): decode 31.5, filter 36.9, arrays 22.8, feat 10.0, gen 8.6, marks 22.1 = 131.9; wall 46.9 s (42.8 s median without perf). Files: `/data/tk1125/gs2/prof/`, `/data/tk1125/gs2/prof-cg/` on srv.

The top lever is `grid_filter` (28.7 % of the samples). Counts behind the bound: 1 835 windows of 2 h with a slice of 4 h 11 min (7 670 h of tape against 4 200 h in the union: 1.83x overlap), 4 phases, so 7 340 filter runs of about 15 060 seconds = 110 M seconds at about 300 ns each. The four phases sample `y` at different instants (0 / 250 / 500 / 750 ms), so the recursion itself is not shared between phases; what is repeated is the scan of the same prints (the `y` array, `second_arrays` at latency 0 and 4: 12 scans of the tape per window) and the maintenance of the sorted window of 1 800 values (two binary searches over 1 800 and a rotation of about 600 values per second). Bound > 15 % of the wall: the lever was taken.

## 2. What was changed (commits on the branch)

1. `d4821b79d` (tested: `cargo test wickentry` 34 passed): `grid::TapeIndex` / `QuarterGrid`: one pass per window and latency over the prints into 250 ms bins (count before the bin, lowest and highest price); the `y` array of the filter and `second_arrays` at latency 0 and 4 of every phase are read from the bins (a second is four bins); `run::phase_arrays_with(.., Some(&index))`, `filter::filter_from_y`; `gridrun` builds the index once per window. The linear scan semantics of `second_arrays` are kept (also for an unsorted tape: test with swapped times). Plus `SortedWin` in blocks of 64..128 values.
2. The next commit (see `git log`): `MedianWin` (a zone of about 320 sorted ranks around the median, the counts below it, rebuilt from the window by two selections when the median leaves the zone; replaces `SortedWin`), `tick_of` without the sort (gcd of the differences from the first price; same value bit for bit, test against the sorted form), `SeriesAcc::run_steps` skips a second with nothing in it after a second with no open mark (the repeated step changes no peak, fall or float). Tests: the zone against a sorted vector under 72 000 random replacements incl. NaN / inf / zeros of both signs / ties / scale jumps, `tick_of` against the sorted form incl. more than 200 000 prints.

## 3. Measured so far (srv, full grid, engine lock, 3 threads, alternating, other jobs on srv: load 2 - 9)

First head `d4821b79d` (index + blocked window), binaries `/data/tk1125/wickentry-bin/alpha-wickentry-gs2-before` (master 57a05eeb7, md5 9c08db97…) and `alpha-wickentry-gs2-ab` (md5 dbcc4413…), script `/data/tk1125/gs2-ab.sh`, out `/data/tk1125/gs2/ab1/`:

| round | before wall s (load1) | after wall s (load1) |
|---|---|---|
| 1 | 47.6 (2.1) | 43.3 (3.0) |
| 2 | 51.2 (6.4) | 44.9 (4.6) |
| 3 | 52.7 (8.5) | 45.4 (9.5) |
| **median** | **51.2** | **44.9** |

Stage thread-s (median): filter 41.4 -> 31.1, arrays 25.6 -> 18.7, decode 32.1 -> 32.9, marks 24.2 -> 23.2. `md5sum -c outputs.md5` 9 of 9 (digest b5b1305780059fdf26425e4bfafe7cf8), `cmp` of `cells.tsv` + `percoin-ph{0,250,500,750}.tsv` before vs after identical in all 3 rounds (15 of 15). The load was not equal in every round (other children's builds), so the median of 3 is a bound, not a clean pair.

Profile of that binary (perf, owner attribution): `filter_from_y` 22.9 % (own 18.6, libc 4.1), `QuarterGrid::build` 6.8 %, `QuarterGrid::seconds` 4.6 %, `SeriesAcc::add` 9.5 % (libc 7.7), `finalise_before` 7.0 %, `read_day_file` 11.8 %. The blocked window removed the memmove (libc 11.9 -> 4.1 %) but the own time of the filter did not fall (16.6 -> 18.6 %): the two searches per second are the cost, which is why `MedianWin` (no search in 90 % of the steps) replaced it. The quarter pass costs 2.3 ms per window and latency, about twice a second pass per call: the loop over 60 000 bins per window has more per-bin overhead than the old loop over 15 000 seconds; the passes are 2 per window instead of 8.

## 4. The final head (srv, full grid, engine lock, 3 threads, alternating, load 5.3 - 6.0 from other jobs, equal for both binaries)

Code head `5abaa2177` (= `48995a18c` + one `contains` rewrite of the `qoff` range test, clippy `manual_range_contains`, same value), before = master `57a05eeb7` (`alpha-wickentry-gs2-before`, md5 9c08db97…), after = `/data/tk1125/wickentry-bin/alpha-wickentry-gs2-d` (md5 b2e0ea39…), script `/data/tk1125/gs2-ab.sh`, out `/data/tk1125/gs2/ab-d/`:

| round | before wall s | after wall s |
|---|---|---|
| 1 | 43.4 | 33.8 |
| 2 | 44.6 | 33.3 |
| 3 | 45.4 | 31.7 |
| **median** | **44.6** | **33.3** |

Stage thread-s (median): filter 36.2 -> 13.4, arrays 22.1 -> 16.3, decode 26.9 -> 25.2, marks 21.2 -> 19.3, feat 9.5 -> 9.6, gen 8.6 -> 8.8. `md5sum -c outputs.md5` 9 of 9 (digest b5b1305780059fdf26425e4bfafe7cf8), `cmp` of `cells.tsv` + `percoin-ph{0,250,500,750}.tsv` before vs after 15 of 15. The same code before the `contains` rewrite (`48995a18c`, binary `alpha-wickentry-gs2-c`, out `/data/tk1125/gs2/ab-c/`, load 3 - 5): 47.7 -> 36.0 s median, 9 of 9, 15 of 15. Gates: `cargo test wickentry` 35 passed, clippy `-D warnings` rc 0, fmt clean, lint-gate 8 hits of 8 budget.

The `filter` stage fell from 36.2 to 13.4 thread-s (the median zone: no search in 90 % of the steps), the lever the profile named. Thread-s saved in the medians: filter 22.8, arrays 5.8, marks 1.9, decode 1.7 = 32.2, which over 3 threads is 10.7 s; the wall fell 11.3 s (44.6 -> 33.3). The stage thread-s now sum to about 97 (decode 25, arrays 16, marks 19, filter 13, feat 10, gen 9); the wall is bound by their sum over 3 threads.

## Next (levers in the order of the measured profile; the profile of the final head is not taken yet)

1. Profile the final head: `/data/tk1125/gs2-prof2.sh <binary> <out dir>` (owner attribution: `/data/tk1125/gs2-owner.py`) on a quiet srv.
2. If the profile of the final head still shows the filter own time above about 8 %, read the loop with `perf annotate`: the Kalman recursion itself (about 40 ns per second expected).
3. `QuarterGrid::build`: an index loop over the slices with `minsd`-form min / max (no `Peekable<Zip>`), one pass for both latencies (the lat-4 grid is the lat-0 grid shifted by 4 ms: a print in the first 4 ms of a bin belongs to the previous bin there; valid for a sorted tape, test `is_sorted` first and keep the scan as the fallback).
4. Marks (about 16 % together): `resize` zero fill of `u` and `s` per cell and window (libc 7.7 %): keep `s` as a short list of exits, or zero only the touched extent.
5. Day decode (`read_day_file` 11.8 % + `store::decode` 4.4 %): the grid reads only `t` and `p`; the `v` and `bm` columns and their f64 products are built per tick and unused (the validity checks of the quantity block must stay).
6. Windows overlap 1.83x: the index of the union of a coin's windows could be built once per coin (saves about 45 % of the index build); the filter state is not shareable bit for bit (different start, `s % 10` schedule is aligned: all `D` are multiples of 60 s, but the sigma window differs for 1 800 s after the start).
