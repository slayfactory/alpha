# TK-1125 critic: what still makes the wick engine slow, and the levers in order (2026-12-22)

Owner words: «прокачать движок так чтобы все считалось супер быстро» · «скорость аксиома».
Read on master 6326f3953 and the stored `run.json` / `pass.log` / `risk.tsv` / `fills.tsv` on srv. No engine run, no code edit.
Labels: **measured** = stored output; **model** = arithmetic on it; **guess** = no number behind it.

## 0. Answer

| kind of pass (3 blocks) | measured wall | master today (model) | reachable (model) |
|---|---|---|---|
| A. ladder grid, 2 991 cells x 4 phases, no marks (`engine-speed/n5_full`) | 105.6 s (0.035 s a cell) | ~92 s | 48 - 58 s |
| B. MACD grid, 654 cells x 1 phase, marks + fills (`m-macd/M0-p0`) | 400 s (0.61 s a cell) | ~250 s | 45 - 65 s |
| C. 4-cell dump, 1 phase (`combos-smoke/smoke-H-J-p0`) | 28.9 s (load 5.6) | ~15 s | ~7 s |

All three measured walls are from engines that ran the blocks in turn. "Today" is a model: I found no stored pass of these three kinds from the one-pool engine (53309a3ae), only the 39-cell dump (38.9 s quiet -> 27.9 - 29.0 s).
Three levers carry most of it: the MACD warm-up (L1), the marks over flat seconds (L2), the day decoder (L3).

**Two premises of the brief are out of date.**
- "A row costs 0.11 - 0.75 s": a ladder row costs 0.035 s since speed-up 3. MACD rows still cost 0.6 s; a small dump is almost all fixed cost.
- "A coin job is serial": only along its windows (one `Ledger` per cell and phase). Cells share nothing that changes a result, so a heavy coin can be split BY CELLS (L4).

## 1. Where the time goes

### Thread-seconds of the coin loops (measured, `thread_s`)

| | A ladder grid | B MACD grid | C 4-cell dump |
|---|---|---|---|
| cells (scan, walk, exits, netting) | 490.9 (75 %) | 842.7 (89 %) | 18.0 (17 %) |
| decode (+ slice) | 97.4 (15 %) | 77.0 (8 %) | 57.8 (55 %) |
| tape arrays | 39.7 (6 %) | 24.1 (3 %) | 22.3 (21 %) |
| filter | 25.7 (4 %) | 7.2 (1 %) | 6.4 (6 %) |
| sum; sum / 8 threads | 653.7; 81.7 s | 951.0; 118.9 s | 104.5; 13.1 s |
| loops, wall | 104.2 s | 284.5 s | 27.5 s |
| lost to the block tails | 22.5 s | 165.6 s | 14.4 s |
| outside the loops (marks, text, book) | 1.4 s | 115.7 s | 1.4 s |

- `st.cell` times `run_cell_with` only; `account`, the drops and the merge have no stage. A used 726 CPU-s in the whole pass against 653.7 timed: ~72 CPU-s (10 %) are unnamed.
- The one pool on master removes the block tails unless one coin alone is longer than sum / 8. A block's wall bounds its heaviest coin job from above:
  A 41.3 s against 81.7 (not binding); C 11.2 against 13.1 (not binding); **B 166.7 against 118.9: probably binding, one coin = up to 17.5 % of the work** (M1-p250: 163.1 against 93.1).

### Facts that decide the ranking (measured unless marked)

- **MACD warm-up.** Each lot re-reads 40 x max(slow, sig) bars before its fill (`WARM_MULT`, `warm_start` in `macd.rs`): 2 / 39 / 15 at 250 ms = 390 s of tape.
  In `bar100/main/H-J-p0` the median hold is 2.5 s, the mean 28.5 s, and 290 158 lots sit on **6 131 distinct entries**: an entry is walked ~47 times.
  M0-p0 has 4.34 M lots, ~194 us of cell time a lot. `each_bar` does a signed 64-bit division PER PRINT (`bar_of`).
- **Marks.** `marks_of` = 28.2 CPU-s for 39 cells = 0.72 a cell (risk 0.51, span 0.23). It scans every second of 79 days (~6.8 M seconds, ~190 MB of arrays a cell).
  Time in the market: median 0.09 - 0.17 %, mean 0.7 - 1.2 % (two grids), max 12 %. About 99 % of the scanned seconds are flat.
- **Decode.** The windows touch 879 coin-days = 649.6 M prints (1.62 GB compressed, from the file headers). At 57.8 - 97.4 thread-s that is 89 - 150 ns a print. EVAAUSDT alone holds 22 % of the prints.
  Self time: `read_day_file` 6.3 %, `store::decode` 3.0 %, page clearing 1.9 %, the visible zstd symbol 1.6 % (`perf-new3_100.tsv`).
- **Ladder grid profile** (`perf-top-n5-full.tsv`, %): `first_entries` 29.4, `run_coin_job` 9.9, `HashMap::get` 9.2, `roll` 5.6, `first_scans` 5.1, `gen_core` 4.6, `QuarterGrid` 4.5, `read_day_file` 2.8, `walk_core` 2.7, `insert` 1.8.
  97.7 % of the walked first scans end without a fill (18.05 of 18.48 M, 100-cell sample, from the card).

### Not measured

1. **I found no perf profile of a MACD pass.** The share of `macd_exit` in B is a model: a ladder cell call costs 10 us in A, a cell call in B costs 308 us.
2. The heaviest coin's own seconds in A, B and C (only the block wall as an upper bound).
3. A, B or C on the one-pool engine; the stage clock on hundreds of MACD cells.
4. The split of decode into zstd, varints, page faults and slice copies.
5. The speed of an incremental binary.

## 2. Levers, ranked

Ceilings are per pass; thread-s / 8 = wall when no coin binds.

### L1. MACD exit: share the bars and the warm-up — ceiling B: ~800 -> ~100 thread-s (model)
- Where: `src/wickentry/macd.rs:253` (`each_bar`), `:287` (`warm_start`), `:625` (`excursion_ix`), `:729` (`macd_exit`); the call in `engine.rs:271` (`walk_lot`).
- Mechanism, in three steps:
  a. `each_bar`: divide only when `t >= bar_end(cur)`, else one compare. A few lines; 2 - 4x on the walk (guess).
  b. A memo of the histogram series by (first warm-up bar, fast, slow, sig, bar_ms, off_ms) per window, extended lazily. Rule, side, stop and mode do not enter the EMA pushes, so every cell of the triple reads one series.
  c. The stop search and the excursion through the per-second extremes (`SecIdx`) and `RangeMm`, as `walk_core` and `net_one_position_mm` do.
- Model: 842.7 less ~18 (shared scans, all of C's cell time) less ~27 (10 us x 2.74 M calls) = ~800 thread-s; the 8x is a guess to be replaced by the profile.
- Work: a small, b + c medium.
- Proof: random-tape tests against a verbatim copy of today's `macd_exit`, every `Exit` and `Shape` field by bits: rules R / G / T / P, Only / OrTake, `mi`, `mw` 100 and 250, `bm` on; then the MACD probe.
- Risk: medium. The warm-up must start at the SAME bar as today: a longer shared one changes the EMA in the last bits. `mi=1` reads the forming bar: leave it on the old path. `k_fav` / `k_adv` are indices of the FIRST extreme, and `RangeMm` returns values only. The rule-P label block runs a second `each_bar`.

### L2. Marks: skip the flat seconds — ceiling B: ~70 -> 10 - 20 s; 39-cell dump: 4.4 -> ~0.5 s (model)
- Where: `src/wickentry/marks.rs:361` (`new`), `:409` (`span`), `:487` (`breaches`); `retune/risk.rs:201`, `:265`; `retune/margin.rs:187`.
- Mechanism: a list of active stretches (a lot open or a net booked). In a flat second the equity repeats, so the max / min / drawdown updates change nothing after the first one. Visit the active seconds, the first flat second after each stretch and the day / week / block edges. The arrays can then be sparse: no 190 MB a cell.
- Work: small to medium, three files that no other lever touches.
- Proof: today's functions kept as the test reference on random lots, all outputs by bits; `risk.tsv`, `risk-days.tsv`, `marks.tsv`, `margin*.tsv` byte-equal.
- Risk: low to medium. Traps: `gap_max` and `days` count flat time, `t_umin` takes the FIRST minimum, the sums keep their order.
- Left after it: `add` and `margin` grow with the lots (M0 has ~4x the lots a cell of the 39-cell dump).

### L3. A lean day decoder — ceiling: decode 58 - 97 -> 15 - 25 thread-s: A -9 s, B -7 s, C -5 s (model)
- Where: `src/breakout/xgrid/xcols.rs:932` (`read_day_file`), `src/breakout/store.rs:328` (`decode`), `src/wickwalk/tape.rs:37` (`CoinTape`).
- Mechanism: a second reader for `CoinTape` that decodes straight into `t` and `p` (no `Vec<Tick>` between), reuses its buffers across days (fewer page faults), and computes the notional `v` (two divisions a print) only for a pass that reads it (`fc` / `fs`).
- The quantity stream is still decompressed and its varints and `checked_mul` still walked, so the same files are refused as today. Dropping that check is the owner's question (dumpsite card); this lever does not need it.
- Work: small to medium. `read_day_file` stays as it is for the breakout and wickfit callers.
- Proof: `t`, `p`, `v`, `bm` and `None` equal over all 879 coin-days, plus truncated and corrupted buffers. Risk: low.

### L4. Split a heavy coin by cells — ceiling B: loops 167 -> ~122 s alone, ~33 -> ~26 s after L1; A and C: ~0 (model)
- Where: `src/wickentry/retune/driver.rs:1160` (`run_coin_job`), `:2443` (`run_pool`).
- Mechanism: a coin whose expected work is over sum / 8 becomes K jobs, each over the same windows with a slice of the cells; the parts are joined in cell order before `MergeQueue::put`.
- Why it can be exact: `leds`, `cps`, `pseq` are per (cell, phase); `WalkMemo` and `EntryMemo` only cache pure functions.
- Cost: every part decodes the coin again and loses part of the memo sharing; so K = 2 - 4 and heavy coins only.
- Work: medium, one file. Proof: 1 part = K parts byte-equal at 1 and 8 threads. Risk: low to medium; `JobStats` (windows, holes) must be counted once.

### L5. Ladder cells: one memo row per scan group — ceiling A: 110 - 150 of 726 CPU-s, 14 - 19 s (model on a guess)
- Where: `src/wickentry/engine.rs:524` (`EntryMemo`), `:1162` (`gen_core`), `retune/driver.rs:699` (`run_cell_with`).
- Mechanism: key (class, start, end, side) -> the whole ladder by rung index: one lookup a side instead of one a rung. If no rung of the row has an entry, the cell is finished: add the row's refusal counters and return, no slots, no sort. This is "skip windows without fills" in its exact form.
- Base: `get` + `insert` + `first_scans` + `gen_core` + `run_coin_job` = 30.6 % = 222 CPU-s; that half to two thirds of it goes is a guess.
- Work: medium. Proof: the existing `gen_with_the_entry_memo_and_the_rung_pass_equals_gen_without` extended, then probe J. Risk: medium; `Drops` equal per cell, `first_arm`, the status and the trace path (overlays) unchanged.

### L6. `first_entries` vectorised over the rungs — ceiling A: 70 - 107 of 213 CPU-s, 9 - 13 s (guess on a measured share)
- Where: `src/wickentry/scan.rs:370`. The rungs of a second as arrays: levels, then compare masks added to the counters; a scalar walk only for a placed rung.
- Work: medium. Proof: the existing test of 228 480 comparisons with the single-rung scan. Risk: medium. `raw / tick` stays a division: `raw * (1 / tick)` rounds differently.

### L7. Window arrays — ceiling: 5 - 8 thread-s in C, ~20 CPU-s in A, 1 - 3 s (guess)
- Where: `src/wickentry/grid.rs:228` (`roll`, a `VecDeque`; 5.6 % of A), `:61` (`QuarterGrid::build`): a one-phase pass still builds the index made for four phases.
- Work: small. Proof: the `PhaseBase::bits` tests. Risk: low.

### L8. One pass for the phases and hosts of a MACD grid — ceiling ~8 s a pass today, ~3 s after L3 (model)
- The stage-B, combos and bar100 grids are 8 passes (2 hosts x 4 phases) that decode the same tape, because `mo` is paired with the phase (`tools/p42/tk1125/macd_cells.py`). It needs a cell key "only this phase".
- Risk: RSS (8.0 GB peak in one M0 pass) and the loss of resume per pass. After L3 only.

### L9. Build time — 534 -> 346 - 353 s a changed line with `CARGO_INCREMENTAL=1` (measured)
- Use the incremental build for tests and clippy; engine binaries stay non-incremental until their speed and an Equiv are measured.
- Crate split: "under 2 min a line" is a model of the build-cache report. It moves files across all of `src/` and so conflicts with every lever above: last, alone.

## 3. Order and split

| wave | executor | levers | files |
|---|---|---|---|
| 1 | E1 | L1 | `macd.rs`, `walk_lot` in `engine.rs` |
| 1 | E2 | L2 | `marks.rs`, `retune/risk.rs`, `retune/margin.rs` |
| 1 | E3 | L3, then L7 | `xcols.rs` (a new function), `wickwalk/tape.rs`, `grid.rs`, one constructor call in `driver.rs` |
| 1 | E4 | L4 | `retune/driver.rs` |
| 2 | E5 | L5, then L6 | `engine.rs`, `scan.rs`, `driver.rs:699` (after E1 and E4 land) |
| 3 | one | L8 or L9 | alone |

- Wave 1 touches disjoint files except that one call (E3 / E4).
- E1 starts with a 60-s `perf record` of a MACD pass (the 57-cell `bar100/main/H-J-p0`, 93 s stored). If `macd_exit` holds under 60 % of the samples, re-rank before step b.
- The engine lock allows one run at a time. Each executor proves by unit tests plus one one-thread probe run (`/data/tk1125/equiv-probe/heads/equiv_heads.sh` on srv, 12 coins, probes j / stop / macd); the full paired measure runs once, on the merged wave.
- **Gap in the proof:** the macd probe is the centre + 8 cells with rules R / T on 250-ms bars, without `ihs` / `sg`; its header names no `mr=P`, `mw=100` or `fc` / `fs` cell. Add one of each (and one MACD cell with a stop) before wave 1, or L1 and L3 pass unproven there.

| model, wall s | A | B | C |
|---|---|---|---|
| master today | ~92 | ~250 (loops ~167, marks + text ~80) | ~15 |
| after wave 1 | ~80 | 45 - 65 | ~7 |
| after wave 2 | 48 - 58 | 45 - 65 | ~7 |

## 4. Attack on this list: what looks big and is not

1. **Splitting one coin's job, for the dump.** The tail was 41 % of the loop time; the one pool took it (tail idle 0.2 of 180.6 thread-s, measured). The split pays only in MACD grids, and there L1 shrinks the same coin first.
2. **Prepared arrays on disk or in memory.** After L3 a cache saves the last 15 - 25 thread-s = 2 - 3 s a pass. It costs 5 - 10 GB (8 - 16 bytes x 650 M prints), `/data` has 10 GB free (98 % full), and a stale cache is a silent error.
3. **LTO / codegen-units / `target-cpu`.** Measured on the breakout engine (TK-706), not here: fat LTO without `panic = "abort"` does not beat the base; `target-cpu=native` alone -1 %, in the noise. With `abort`, `catch_job` (`driver.rs:1836`) can no longer name the failed coin. PGO gave -12.6 % mixed with `native`: try it after the code levers.
4. **Re-computing only the changed cells.** Run K had 2 988 new cells of 2 991. It pays only when the same grid is run again.
5. **"Reuse entries when only the exit changes".** The entry scans are shared already (`EntryMemo`). Whole fills are not reusable: the exit moves the ledger, and the ledger decides the cap and the one-price refusal.
6. **A bound per second that drops all rungs at once** (the card's own next step). The refusal counters `floor / depth / thru / touch / far` are outputs, counted per rung and second; a bound may skip only if it also yields those counts. Hence L6.
7. **SIMD in general.** Only `first_entries` has the shape for it. The MACD cost is repeated work, the decode cost is serial varints.

**Where my own numbers are weakest.** B rests on the unprofiled share of `macd_exit`: at 4x instead of 8x B lands at ~60 - 75 s. The L5 - L7 gains are guesses on measured shares. The passes ran beside other jobs (load 3.8 - 5.9 at the end, the pass itself included), so the thread-s carry an unknown inflation.

## Findings on the material (FIX)

- `kb/task/TK-1125/engine-speed-dumpsite.md`, "Next" 2(a): the columns "`CoinTape::slice` never reads" ARE read by a pass with `fc` / `fs` (`slice_usd_bm`) → say so, or an executor drops a used column.
- `tools/p42/tk1125/macd_pass.sh`, `LIM`: the stop rule uses 36 + 0.75 s a row, a price of the old engine → re-price after wave 1, or it stops nothing.
- Disk: the M0-p0 output is 2.0 GB, `/data` has 10 GB free → free space before the next grid of eight such passes, or it can die on a write.

## Development

- What works: sharing pure work between cells (speed-ups 1 - 3: 0.86 -> 0.035 s a ladder row). The MACD exit never got it; the marks need the same look at repeated work.
- Next variants: L1 step a alone (a few lines) as the first measured step; L2 for every dump; L3 for every pass.
- Outsiders kept alive: the day cache (if the disk gets room), PGO, one pass for eight (host, phase) pairs, the crate split.

Scope vs owner words: the plan covers his «супер быстро» for the three real kinds of pass; no code, no run, no new rule.
Speed first: n/a — no pass ran; only stored outputs and 879 file headers were read.
Drop basis: 0 conditions, 0 checked as detectors, 0 only label (no lever may remove a trade, a window or a cell).
False positive: n/a — a code plan, no variant of the strategy is compared.
False negative: n/a — a code plan, no variant of the strategy is compared.
