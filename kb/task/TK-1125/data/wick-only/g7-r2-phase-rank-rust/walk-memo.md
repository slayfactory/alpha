# TK-1125 gap 7 — the base exit of the R2 grid walked once per distinct fill (executor, 19.12.2026)

Owner words (brief): «скорост ьсразу максимальная?».
Branch `t3/tk1125-walk-memo` from master 2e43254d0. Code commit 90d430c75 (`engine.rs`, `gridrun.rs`, `tests.rs`). Rust only, no new `#[allow]`; lint budget 8 of 8, `clippy --all-targets -D warnings` clean, `cargo fmt --check` clean, `cargo test wickentry` 31 passed (two of them new).

## 1. The bound first (measured, srv, full R2 grid, 71 coins, 145 passes, counting binary `alpha-wickentry-wm-count`, not committed)

Every accepted fill is walked once by `walk_centre`. The key of a walk is (entry print, side, entry price, level, target); the tape, the live centre per second, the window start, the latency and the tick are the same for all 145 passes of one (window, phase). Counted by the bit patterns of the key after each pass, in fills and in prints walked (`kx - ie + 1`, the work of a walk):

| scope of the memo | fills | prints walked |
|---|---|---|
| all 145 passes, no memo | 2 004 926 | 16.50 G |
| distinct per (window, phase, W, floor) pair (nine passes) | 275 281 (13.7 %) | 2.45 G (14.9 %) |
| distinct per (window, phase), all 145 passes | **75 579 (3.8 %)** | **0.49 G (3.0 %)** |

Bound: `walk_centre` was 43.7 % of the profile (`next-entry-scan.md` § 5) and `gen` was 98 of 215 thread-s (counting run), so a memo can take out at most 37 % (pair scope) to 42 % (window scope) of the thread-time: far above the 15 % gate. The wider scope costs nothing (the key is complete), so the memo is per (window, phase), not per pair.

## 2. The change

- `engine.rs`: `WalkMemo` (a `HashMap` from the key, floats as `to_bits`, to `Option<Exit>`; `None` is stored too). `gen_with(.., Some(&mut memo))` reads the base exit from it; `gen` is `gen_with(.., None)`, so `run.rs` (the other bases) and the old tests are untouched. The memo carries the identity of the scan arrays (addresses and lengths of the tape and the centre grid, window start, latency, tick bits) and clears itself when a scan with other arrays comes in.
- `gridrun.rs`: one `WalkMemo` per (window, phase), created before the pass loop and dropped with the tape, passed to every pass.

## 3. Equivalence (measured)

- `the_walk_memo_equals_the_plain_walk_on_random_keys`: 6 rounds x 1 500 random keys drawn from small pools (so keys repeat: entry print incl. out-of-tape, side, entry price / level / target incl. NaN, 0, infinity), alternating two scans (the memo must forget the first); every `Option<Exit>` equal field by field on the bit patterns (`walked > 3 000`, `hits > 2 000`).
- `gen_with_the_walk_memo_gives_the_same_fills_across_passes`: 8 random tapes x 2 floors x 2 masks x 3 depth gates x 2 re-entry = 192 passes, ONE memo shared by all passes of a tape as the grid shares it; fills (Debug string, bit-level floats) and refusal counters equal to `gen` without a memo.
- Full grid: `md5sum -c outputs.md5` all 9 OK on the output of the after binary (`/data/tk1125/wm/ab/after-1`, `rank` run by the after binary, digest of `outputs.md5` b5b1305780059fdf26425e4bfafe7cf8); `cmp` of `cells.tsv` + `percoin-ph{0,250,500,750}.tsv` before vs after identical in all 3 rounds (15 of 15). The binary built from the committed head 90d430c75 (`alpha-wickentry-wm-final`) has the same md5 as the measured after binary (14e8502fa3eddd95fe974616727a3469), so the check above is the check of the head; no second full run.

## 4. Speed (measured, srv, full R2 grid, 71 coins, 1 835 windows, 580 variants, 3 threads, `systemd-run`, engine lock, 3 rounds alternating, script `/data/tk1125/wm-ab.sh`; before = `alpha-wickentry-nes-final`, built from master's `src/`)

| round | before wall s (load1 at start) | after wall s (load1 at start) |
|---|---|---|
| 1 | 76.3 (6.7) | 42.8 (3.5) |
| 2 | 73.4 (3.3) | 45.1 (3.2) |
| 3 | 75.7 (3.1) | 42.1 (2.9) |
| **median** | **75.7** | **42.8** |

`gen` thread-s (median): 100.2 before, 8.2 after; the other stages did not move (decode 27.8 / 26.3, filter 35.5 / 35.2, arrays 21.6 / 21.2, feat 9.4 / 9.3, marks 20.7 / 20.6). Wall 1.77x shorter (variants/s 7.66 -> 13.54). The like-for-like rounds at load 2.9-3.3 (rounds 2 and 3, both binaries): 74.6 -> 43.6 s. The run with the counting binary (3 threads, load 1.6): 74.7 s.

## 5. Profile after (arithmetic on the stage thread-s, not a new perf run)

Stage thread-s of the after runs, median: decode 26.3, filter 35.2, arrays 21.2, feat 9.3, gen 8.2, marks 20.6 = 121 thread-s. `grid_filter` is now 29 % of the thread-time, decode 22 %, `second_arrays` 17.5 %, marks 17 %, `gen` 6.8 %.

## Next (levers, in the order of the stage thread-s; none is started)

1. `grid_filter` (35 thread-s) + `second_arrays` (21): per phase, on the same tape. The four phases shift the second boundaries by 0 / 250 / 500 / 750 ms, so the second grids differ and nothing is shared by coincidence; the lever is the cost per print inside the filter and the second index (not measured: needs a `perf record` of the after binary, symbol shares of `grid_filter` and `second_arrays`).
2. decode (26 thread-s): the tape slice of a window is decoded once per window already; the per-window warm-up (`WARM`) re-decodes the overlap of neighbouring windows (not measured: needs the overlap share).
3. marks (21 thread-s): `SeriesAcc::add` / `finalise_before`, per fill and cell (273 cells); not looked at.
