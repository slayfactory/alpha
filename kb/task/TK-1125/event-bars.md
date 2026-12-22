# TK-1125: the MACD exit on event bars — build and dry run (no money read)

Protocol (draft, not registered): `kb/task/TK-1125/macd-exit/event-bars-prereg.md` on `origin/t3/tk1125-runs`, with the critic's six edits (`docs/research/reviews/tk1125-critic-2026-12-22-event-bars-prereg.md` on `origin/t3/tk1125-spec-synthetics`). Branch `t3/tk1125-event-bars` from `t3/tk1125-stop-level`. Owner: «а ты пробовал ивент дривен приколы?» · «что то около лопеса де прадо» · «сначала мвп собирай на неделю или 2 или 3 или месяц. не на год и не на 2 месяца» · «все долэно быть на раст за исключением мелких скриптов».

## 1. What a bar is
- Keys: `ck` = `t` trades, `d` dollars, `f` signed flow (absolute sum of taker buys minus sells in $ since the bar opened), `p` price `x` % away from the bar's first print; `cs` = `k` (for `t` / `d` / `f`) or `x` (for `p`). Without them: the time bars, as before.
- A bar closes at the print that reaches the size; the next opens with the next print. A silence closes nothing. Prints of one millisecond are read in tape order, each may close a bar.
- Size = `k` × the coin's mean per 250 ms over `[anchor − 61 min, anchor − 1 min)`. Signed flow: the mean of |net $| per 250-ms bucket, empty buckets count 0.
- Decision at the closing print; the signal's order fills at the first print from then + `ml` (100 ms) + `md`.
- Warm-up: event rows 1 040 bars (10 × 104) closed before the fill's bar, time rows 40 × 104 = 4 160 as before. A lot with fewer gets no signal and keeps its stop (`mx_kind` = 10 in `macd-shape.tsv`).
- Choices made here (the protocol does not fix them): anchor = the blow of the position's first order (X3), the position's first fill (ladder); the bars are built from at most 72 h before the anchor (`HIST_MS`).
- Refused: `ck` without `cs` (or the reverse), `mx` other than 1, `mr` other than `P`, `mo`, `mw`, `mi`, `mk`, `zf`, `hs`, `pn`, `zn`, `mq`, `zq`, `hh`, `hx`, `hl`, `pa`, risk forms other than `rx=b`; `retune run` only.

Code: `src/wickentry/macd_events.rs` (keys, history, size, bars, seconds in a loss), `macd.rs`, tests `macd_event_tests.rs`. Without the new keys the output is unchanged: the old fingerprint tests pass and the base rows equal the stored fills.

## 2. The 30 rows
2 entries (ladder cell 4350; X3 = cell 12 `q-be4-w1000`) × (base 250-ms time bars; time 125 and 500 ms; trades, dollars, signed flow `k` = 4, 12, 36; price 0.05, 0.1, 0.2 %). Ids: X3 base 12, 101–114; ladder base 4350, 201–214 (order as listed). **MAIN = 207** (dollars `k` = 12 on the ladder); X3's is 107.

- **Time controls:** the engine's bar key `mw` (now 100 / 125 / 250 / 500) with the periods 12 / 104 / 42 as they are; the grid offset `mo` scaled with the bar, so the four grids are quarters of the bar as now: base `mo` 125 / 0 / 187 / 62 (grids p0 / p500 / p250 / p750) → 125 ms: 62 / 0 / 93 / 31 → 500 ms: 250 / 0 / 374 / 124.
- **A confound found and closed (new key `wo`):** X3's order lives by the wave of `bl=w`, which read the cell's own MACD bars: a control row would have changed the entry, and an event row (which carries no `mo`) read the wave on offset 0 on every grid. `wo=<ms>` puts the wave on 250-ms bars shifted by `wo`; every X3 row has `wo` = the base's `mo` of its grid. The ladder has no wave.

## 3. The reading: `alpha-wickentry book events`
`--run <dir>... --group base:rows[@flow row] --sizes <rows of one clock>... --names cells-p0.tsv --out <dir>` (code `src/wickentry/book/events.rs`, tests `events_tests.rs`). The full command is in `tools/p42/tk1125/run-events.sh`; it prints only the count table.
- A pair = the lot both rows have in a grid. Cold lots out of the pair and counted; more than a fifth → «not counted». $ = sum over the grids / their number.
- **Noise by days** (19, § 5): band = days drawn with replacement; the level of the largest row = one sign per day for every row, all `2^days` patterns, each row in units of its own error (`t = Σd / √Σd²`). All 28 non-base rows that are counted enter the maximum (controls and MAIN too: the stricter level). A day's difference = sum over the grids / 4.
- `pair.tsv` (row × cut × long / short / both): $ base, row, difference, band; base lots without a pair (number, $); whole sums; $ a trade; wins; win / loss; seconds in the trade and seconds in a loss (quartiles); share left by the stop; МПП / МПУ medians; mean and worst losing lot. Cuts: `all`, `warm_all` (lots warm in all three or four sizes of the row's clock), `dense` (the quarter of lots with most dollar-`k`=12 bars in the first 5 s after the fill, i.e. the densest flow; one line).
- `level.tsv`: difference, `t`, the 95 % point, `p`. `counts.tsv` (no money): lots, shared, cold, counted, bars a second in the first 5 s (median; «too slow» under 1, «too fast» over 16), signals, fill → signal median.
- Seconds in a loss are new: column `mx_ev_loss_s` of `macd-shape.tsv` in a pass with a `ck` cell, every lot of every row (the time from the fill to the exit while the last print stands against the lot).

## 4. Commands (srv, `/data/tk1125/event-bars/`)
- Build: `BIN_NAME=alpha-wickentry bash tools/p42/build-srv.sh /data/tk1125/event-bars/bin/alpha-wickentry` (built from 68954876d; the later commit only names a type).
- Cells: `python3 event_bars_cells.py /data/tk1125 /data/tk1125/event-bars` (`tools/p42/tk1125/`).
- Dry run: `systemd-run --unit=tk1125-eventbars-dry --collect -p MemoryMax=40G -p WorkingDirectory=/data/tk1125/event-bars flock /data/p42-engine.lock bash /data/tk1125/event-bars/run-events.sh dry`
- **Full run with the reading, only after the registration:** `systemd-run --unit=tk1125-eventbars --collect -p MemoryMax=40G -p WorkingDirectory=/data/tk1125/event-bars -p StandardOutput=append:/data/tk1125/event-bars/full.log flock /data/p42-engine.lock bash /data/tk1125/event-bars/run-events.sh full` → tables in `full/read/`.

md5: binary `a6c0fb75f6711444f8897d521a15c335`; `cells-p0/250/500/750.tsv` `9ffc7c88ed014b717d4483cf5acf3ed1` `9d2ea44c1c0800a58a3c99d103366d1f` `e2935d1142c757bf449c91dfd254a536` `6bd59794034c93318dad1e8a15d6db13`; `run-events.sh` `0e93d170a3b391046bc49ad57d524b23`.

## 5. Dry run: grid 0, 1–18 December, 30 rows
Binary a6c0fb75, wall **127 s** (measured), 10 MB. Base rows against the stored fills of the same days: cell 12 112 of 112, cell 4350 832 of 832, 0 differ (`ep` left out). The base rows against themselves in `book events`: difference and `t` 0. X3's 14 rows share all 112 lots with the base (same entries); ladder rows differ by netting and re-arm.

| row | X3 lots / cold | X3 bars/s | X3 fill → signal s | ladder lots / shared / cold | ladder bars/s | ladder fill → signal s |
|---|---|---|---|---|---|---|
| time 125 ms | 112 / 0 | 8 (time) | 5.35 | 840 / 832 / 0 | 8 (time) | 4.88 |
| time 500 ms | 112 / 0 | 2 (time) | 19.77 | 820 / 820 / 0 | 2 (time) | 17.88 |
| trades 4 | 112 / 0 | 12.5 | 1.57 | 844 / 832 / 0 | 13.5 | 1.20 |
| trades 12 | 112 / 0 | 4.1 | 7.02 | 832 / 826 / 0 | 4.6 | 6.64 |
| trades 36 | 112 / 4 | 1.4 | 28.10 | 790 / 790 / 12 | 1.6 | 31.53 |
| dollars 4 | 112 / 0 | 11.5 | 1.36 | 844 / 832 / 0 | 12.8 | 0.88 |
| **dollars 12** | 112 / 0 | 4.0 | 9.41 | 827 / 821 / 0 | 5.2 | 5.26 |
| dollars 36 | 112 / 5 | 1.4 | 28.59 | 789 / 789 / 22 | 1.8 | 28.07 |
| flow 4 | 112 / 0 | 8.6 | 1.15 | 843 / 831 / 0 | 10.6 | 0.97 |
| flow 12 | 112 / 4 | 2.2 | 10.42 | 808 / 804 / 21 | 3.2 | 7.32 |
| flow 36 | 112 / 45 — not counted | 0.5 «too slow» | 36.77 | 765 / 765 / 177 — not counted | 0.8 «too slow» | 28.83 |
| price 0.05 % | 112 / 0 | 102.9 «too fast» | 0.09 | 867 / 832 / 0 | 42.8 «too fast» | 0.01 |
| price 0.1 % | 112 / 0 | 56.7 «too fast» | 0.18 | 861 / 832 / 0 | 21.4 «too fast» | 0.18 |
| price 0.2 % | 112 / 0 | 22.5 «too fast» | 0.44 | 852 / 830 / 0 | 8.4 | 1.13 |

Lots are of grid 0; bars/s = median over the lots in the first 5 s after the fill; fill → signal = median over the lots with a signal. **19 calendar days, not 18:** 7 base lots of the block fill on 30.11 before midnight, so the level reads `2^19` = 524 288 patterns.

## 6. The stop-level tests (verifier's remarks 1–3), red check
Each test goes red with its line broken by a temporary switch on srv (never committed), the other four stay green:

| broken line | test that fails |
|---|---|
| `riskexit.rs` `lo` = bare comparison | `stop_line_rx_base_takes_a_print_on_a_level_off_by_the_last_bit` |
| `engine.rs` early check = bare comparison | `stop_line_the_early_check_takes_a_print_on_a_level_off_by_the_last_bit` |
| `riskexit.rs` `reaches` without `sl` | `stop_line_a_stop_crossed_after_a_break_keeps_its_delay` |
| `engine.rs` no signal race under `sl` | `stop_line_a_break_inside_the_wait_of_an_early_stop_wins` |
| `engine.rs` `order_sent` = the signal's time | `stop_line_a_stop_order_on_its_way_is_not_taken_back_when_the_signal_wins` |

The early-check test was weak as first written (green with its line broken: the walk from the latency on also saw the print). The print on the level is now the fill's own, which only that check reads.

## 7. The reading (full run, four grids; numbers only)
Unit `tk1125-eventbars`: binary a6c0fb75, p0 / p500 / p250 / p750 `rc` 0, wall 95 / 94 / 89 / 87 s (measured); 30 cells with fills on every grid, lots 14 094 / 14 725 / 14 583 / 14 268, a `macd-shape` row each, no error line. Base rows against the stored fills of the block, grids p0 / p500 / p250 / p750: cell 12 112 / 112 / 113 / 112, cell 4350 832 / 878 / 865 / 847, **0 differ**. Cold lots per row are below (a grid, mean of four). Tables: `data/event-bars/{pair,level,counts}.tsv` (md5 c7dbfa3e… 6381fc7a… 520357d8…).

$ = model price, sum of four grids / 4; «shared» = lots of a grid both rows have; band = 2.5 – 97.5 % over 19 days drawn with replacement; `t` = Σ day differences / √Σ d²; `a → b` = base → row, on the shared warm lots.

### 7.1 MAIN (dollars 12, ladder), X3 with the same row, the time controls
| row | side | shared | $ base | $ row | difference | band | `t` | wins % | win / loss | s in trade 25 / 50 / 75 base → row | s in loss 25 / 50 / 75 base → row | stop % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **ladder d12** (MAIN) | both | 846 | 1611.9 | 782.0 | −829.9 | −1291.7 .. −404.0 | −2.79 | 66 → 58 | 0.96 → 1.00 | 7.7 / 9.5 / 11.5 → 1.2 / 6.2 / 16.6 | 0.0 / 1.4 / 7.1 → 0.0 / 0.3 / 3.2 | 3 → 8 |
| **ladder d12** (MAIN) | long | 418 | 763.1 | 413.3 | −349.9 | −665.7 .. −74.7 |  | 67 → 59 | 0.94 → 0.98 | 8.0 / 9.7 / 11.6 → 1.1 / 6.3 / 16.4 | 0.0 / 1.6 / 7.5 → 0.0 / 0.2 / 3.3 | 3 → 7 |
| **ladder d12** (MAIN) | short | 427 | 848.8 | 368.7 | −480.0 | −916.0 .. −43.2 |  | 66 → 56 | 0.98 → 1.02 | 7.5 / 9.4 / 11.4 → 1.4 / 6.1 / 16.7 | 0.0 / 1.2 / 6.5 → 0.0 / 0.3 / 3.1 | 3 → 9 |
| X3 d12 | both | 112 | 122.8 | 73.7 | −49.1 | −192.9 .. 75.2 | −0.71 | 49 → 39 | 1.51 → 1.95 | 0.6 / 5.9 / 10.8 → 0.4 / 1.2 / 14.2 | 0.1 / 0.2 / 0.6 → 0.1 / 0.2 / 0.7 | 52 → 56 |
| X3 d12 | long | 43 | 63.5 | 84.2 | 20.8 | −37.7 .. 87.7 |  | 50 → 47 | 1.58 → 2.22 | 0.9 / 6.4 / 11.1 → 0.7 / 1.5 / 14.1 | 0.2 / 0.4 / 1.4 → 0.1 / 0.2 / 1.1 | 50 → 44 |
| X3 d12 | short | 70 | 59.4 | −10.5 | −69.9 | −173.1 .. 27.5 |  | 49 → 34 | 1.46 → 1.83 | 0.1 / 4.4 / 10.2 → 0.1 / 1.0 / 14.8 | 0.1 / 0.1 / 0.5 → 0.1 / 0.1 / 0.5 | 53 → 64 |
| ladder w125 | both | 856 | 1624.7 | 1333.4 | −291.3 | −624.3 .. 51.2 | −1.59 | 66 → 65 | 0.97 → 1.00 | 7.7 / 9.5 / 11.5 → 4.2 / 5.1 / 6.2 | 0.0 / 1.4 / 7.1 → 0.0 / 0.9 / 4.1 | 3 → 0 |
| ladder w125 | long | 422 | 772.7 | 530.8 | −241.9 | −422.7 .. −50.0 |  | 66 → 64 | 0.95 → 0.94 | 8.0 / 9.7 / 11.6 → 4.2 / 5.2 / 6.7 | 0.0 / 1.6 / 7.5 → 0.0 / 1.1 / 4.3 | 3 → 0 |
| ladder w125 | short | 434 | 852.0 | 802.6 | −49.4 | −297.8 .. 186.8 |  | 66 → 65 | 0.98 → 1.04 | 7.6 / 9.4 / 11.4 → 4.0 / 4.9 / 6.0 | 0.0 / 1.1 / 6.5 → 0.0 / 0.6 / 3.9 | 3 → 0 |
| ladder w500 | both | 844 | 1600.5 | 1232.1 | −368.4 | −679.8 .. −62.9 | −2.02 | 66 → 61 | 0.96 → 0.97 | 7.7 / 9.5 / 11.5 → 13.6 / 17.6 / 21.7 | 0.0 / 1.4 / 7.1 → 0.1 / 2.3 / 10.6 | 3 → 16 |
| ladder w500 | long | 418 | 769.4 | 719.2 | −50.2 | −204.9 .. 116.0 |  | 67 → 62 | 0.94 → 1.02 | 8.0 / 9.7 / 11.6 → 13.4 / 17.4 / 21.7 | 0.0 / 1.6 / 7.5 → 0.1 / 2.4 / 9.9 | 3 → 15 |
| ladder w500 | short | 426 | 831.1 | 512.9 | −318.2 | −572.6 .. −58.8 |  | 66 → 60 | 0.98 → 0.94 | 7.5 / 9.4 / 11.4 → 13.9 / 17.8 / 21.9 | 0.0 / 1.2 / 6.6 → 0.1 / 2.3 / 11.3 | 3 → 16 |
| X3 w125 | both | 112 | 122.8 | 38.6 | −84.2 | −176.9 .. −11.1 | −1.77 | 49 → 51 | 1.51 → 1.12 | 0.6 / 5.9 / 10.8 → 0.6 / 2.6 / 5.5 | 0.1 / 0.2 / 0.6 → 0.1 / 0.2 / 0.6 | 52 → 50 |
| X3 w125 | long | 43 | 63.5 | −1.8 | −65.2 | −119.6 .. −19.4 |  | 50 → 49 | 1.58 → 1.02 | 0.9 / 6.4 / 11.1 → 0.9 / 3.4 / 5.4 | 0.2 / 0.4 / 1.4 → 0.2 / 0.3 / 1.1 | 50 → 49 |
| X3 w125 | short | 70 | 59.4 | 40.4 | −18.9 | −90.3 .. 36.5 |  | 49 → 52 | 1.46 → 1.19 | 0.1 / 4.4 / 10.2 → 0.1 / 1.9 / 5.5 | 0.1 / 0.1 / 0.5 → 0.0 / 0.1 / 0.4 | 53 → 51 |
| X3 w500 | both | 112 | 122.8 | 57.0 | −65.8 | −157.1 .. 24.3 | −1.33 | 49 → 43 | 1.51 → 1.52 | 0.6 / 5.9 / 10.8 → 0.6 / 7.3 / 20.0 | 0.1 / 0.2 / 0.6 → 0.1 / 0.2 / 0.9 | 52 → 59 |
| X3 w500 | long | 43 | 63.5 | 56.1 | −7.3 | −62.6 .. 51.2 |  | 50 → 49 | 1.58 → 1.54 | 0.9 / 6.4 / 11.1 → 0.9 / 9.4 / 17.7 | 0.2 / 0.4 / 1.4 → 0.2 / 0.4 / 1.5 | 50 → 54 |
| X3 w500 | short | 70 | 59.4 | 0.9 | −58.5 | −134.1 .. 14.6 |  | 49 → 40 | 1.46 → 1.49 | 0.1 / 4.4 / 10.2 → 0.1 / 7.0 / 20.7 | 0.1 / 0.1 / 0.5 → 0.1 / 0.1 / 0.6 | 53 → 63 |

### 7.2 All 28 rows, both sides
| row | shared | cold | $ base | $ row | difference | band | `t` | wins % | win / loss | s in trade 25 / 50 / 75, row | base | s in loss 25 / 50 / 75, row | base | stop % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| X3 w125 | 112 | 0 | 122.8 | 38.6 | −84.2 | −176.9 .. −11.1 | −1.77 | 49 → 51 | 1.51 → 1.12 | 0.6 / 2.6 / 5.5 | 0.6 / 5.9 / 10.8 | 0.1 / 0.2 / 0.6 | 0.1 / 0.2 / 0.6 | 52 → 50 |
| X3 w500 | 112 | 0 | 122.8 | 57.0 | −65.8 | −157.1 .. 24.3 | −1.33 | 49 → 43 | 1.51 → 1.52 | 0.6 / 7.3 / 20.0 | 0.6 / 5.9 / 10.8 | 0.1 / 0.2 / 0.9 | 0.1 / 0.2 / 0.6 | 52 → 59 |
| X3 t4 | 112 | 0 | 122.8 | 98.0 | −24.8 | −122.3 .. 74.5 | −0.48 | 49 → 53 | 1.51 → 1.29 | 0.2 / 0.7 / 3.4 | 0.6 / 5.9 / 10.8 | 0.0 / 0.1 / 0.4 | 0.1 / 0.2 / 0.6 | 52 → 42 |
| X3 t12 | 112 | 0 | 122.8 | 46.9 | −75.9 | −176.1 .. 12.9 | −1.47 | 49 → 39 | 1.51 → 1.78 | 0.4 / 1.4 / 12.5 | 0.6 / 5.9 / 10.8 | 0.1 / 0.2 / 0.7 | 0.1 / 0.2 / 0.6 | 52 → 59 |
| X3 t36 | 112 | 4 | 118.2 | 90.8 | −27.4 | −125.8 .. 53.8 | −0.58 | 49 → 34 | 1.52 → 2.44 | 0.6 / 3.4 / 29.0 | 0.6 / 4.7 / 10.8 | 0.1 / 0.2 / 1.1 | 0.1 / 0.2 / 0.6 | 52 → 66 |
| X3 d4 | 112 | 0 | 122.8 | 80.2 | −42.6 | −156.9 .. 65.0 | −0.72 | 49 → 50 | 1.51 → 1.38 | 0.2 / 0.7 / 3.5 | 0.6 / 5.9 / 10.8 | 0.0 / 0.1 / 0.4 | 0.1 / 0.2 / 0.6 | 52 → 40 |
| X3 d12 | 112 | 0 | 122.8 | 73.7 | −49.1 | −192.9 .. 75.2 | −0.71 | 49 → 39 | 1.51 → 1.95 | 0.4 / 1.2 / 14.2 | 0.6 / 5.9 / 10.8 | 0.1 / 0.2 / 0.7 | 0.1 / 0.2 / 0.6 | 52 → 56 |
| X3 d36 | 112 | 5 | 116.1 | 66.9 | −49.1 | −193.1 .. 70.1 | −0.71 | 48 → 34 | 1.55 → 2.27 | 0.6 / 3.0 / 28.5 | 0.6 / 4.4 / 10.8 | 0.1 / 0.2 / 0.9 | 0.1 / 0.2 / 0.6 | 52 → 68 |
| X3 f4 | 112 | 0 | 122.8 | 88.2 | −34.6 | −137.5 .. 64.7 | −0.64 | 49 → 44 | 1.51 → 1.71 | 0.2 / 0.7 / 5.2 | 0.6 / 5.9 / 10.8 | 0.0 / 0.1 / 0.5 | 0.1 / 0.2 / 0.6 | 52 → 46 |
| X3 f12 | 112 | 4 | 118.2 | 105.8 | −12.4 | −124.6 .. 90.3 | −0.23 | 49 → 37 | 1.52 → 2.30 | 0.4 / 1.4 / 20.7 | 0.6 / 4.7 / 10.8 | 0.1 / 0.2 / 0.8 | 0.1 / 0.2 / 0.6 | 52 → 62 |
| X3 f36 (not counted) | 112 | 45 | 33.1 | 78.5 | 45.4 | −37.5 .. 159.9 | 0.89 | 47 → 37 | 1.35 → 2.32 | 0.6 / 2.5 / 34.3 | 0.6 / 3.2 / 10.9 | 0.1 / 0.2 / 1.7 | 0.1 / 0.1 / 0.6 | 53 → 69 |
| X3 p0.05 | 112 | 0 | 122.8 | 13.1 | −109.7 | −241.4 .. 22.1 | −1.49 | 49 → 50 | 1.51 → 1.10 | 0.1 / 0.2 / 0.4 | 0.6 / 5.9 / 10.8 | 0.0 / 0.1 / 0.1 | 0.1 / 0.2 / 0.6 | 52 → 20 |
| X3 p0.1 | 112 | 0 | 122.8 | 29.5 | −93.3 | −230.3 .. 37.3 | −1.28 | 49 → 53 | 1.51 → 1.05 | 0.1 / 0.2 / 0.5 | 0.6 / 5.9 / 10.8 | 0.0 / 0.1 / 0.2 | 0.1 / 0.2 / 0.6 | 52 → 23 |
| X3 p0.2 | 112 | 0 | 122.8 | 39.6 | −83.2 | −199.1 .. 29.6 | −1.31 | 49 → 53 | 1.51 → 1.11 | 0.1 / 0.4 / 1.1 | 0.6 / 5.9 / 10.8 | 0.0 / 0.1 / 0.2 | 0.1 / 0.2 / 0.6 | 52 → 32 |
| ladder w125 | 856 | 0 | 1624.7 | 1333.4 | −291.3 | −624.3 .. 51.2 | −1.59 | 66 → 65 | 0.97 → 1.00 | 4.2 / 5.1 / 6.2 | 7.7 / 9.5 / 11.5 | 0.0 / 0.9 / 4.1 | 0.0 / 1.4 / 7.1 | 3 → 0 |
| ladder w500 | 844 | 0 | 1600.5 | 1232.1 | −368.4 | −679.8 .. −62.9 | −2.02 | 66 → 61 | 0.96 → 0.97 | 13.6 / 17.6 / 21.7 | 7.7 / 9.5 / 11.5 | 0.1 / 2.3 / 10.6 | 0.0 / 1.4 / 7.1 | 3 → 16 |
| ladder t4 | 856 | 0 | 1624.7 | 535.1 | −1089.6 | −1727.5 .. −432.1 | −2.64 | 66 → 58 | 0.97 → 0.97 | 0.3 / 1.3 / 3.3 | 7.7 / 9.5 / 11.5 | 0.0 / 0.1 / 0.9 | 0.0 / 1.4 / 7.1 | 3 → 1 |
| ladder t12 | 847 | 0 | 1607.9 | 988.2 | −619.7 | −1037.3 .. −216.0 | −2.45 | 66 → 60 | 0.96 → 0.99 | 2.2 / 7.7 / 17.6 | 7.7 / 9.5 / 11.5 | 0.0 / 0.6 / 4.2 | 0.0 / 1.4 / 7.1 | 3 → 9 |
| ladder t36 | 813 | 14 | 1548.5 | 1036.0 | −512.4 | −1182.2 .. 149.3 | −1.43 | 67 → 52 | 0.97 → 1.22 | 11.8 / 27.8 / 68.9 | 7.7 / 9.5 / 11.5 | 0.1 / 2.7 / 11.2 | 0.0 / 1.4 / 7.0 | 3 → 31 |
| ladder d4 | 856 | 0 | 1624.7 | 392.2 | −1232.5 | −1827.0 .. −640.4 | −2.98 | 66 → 57 | 0.97 → 0.94 | 0.2 / 1.0 / 2.9 | 7.7 / 9.5 / 11.5 | 0.0 / 0.1 / 0.6 | 0.0 / 1.4 / 7.1 | 3 → 1 |
| ladder d12 | 846 | 0 | 1611.9 | 782.0 | −829.9 | −1291.7 .. −404.0 | −2.79 | 66 → 58 | 0.96 → 1.00 | 1.2 / 6.2 / 16.6 | 7.7 / 9.5 / 11.5 | 0.0 / 0.3 / 3.2 | 0.0 / 1.4 / 7.1 | 3 → 8 |
| ladder d36 | 812 | 24 | 1505.0 | 650.7 | −854.2 | −1544.5 .. −245.7 | −2.22 | 66 → 51 | 0.96 → 1.15 | 10.4 / 23.8 / 66.1 | 7.7 / 9.5 / 11.5 | 0.1 / 1.9 / 9.7 | 0.0 / 1.4 / 7.0 | 3 → 30 |
| ladder f4 | 854 | 0 | 1607.5 | 504.0 | −1103.4 | −1756.5 .. −403.2 | −2.61 | 66 → 57 | 0.96 → 1.01 | 0.2 / 1.1 / 4.3 | 7.7 / 9.5 / 11.5 | 0.0 / 0.1 / 0.7 | 0.0 / 1.4 / 7.1 | 3 → 2 |
| ladder f12 | 825 | 21 | 1563.1 | 646.7 | −916.4 | −1784.7 .. −151.9 | −1.93 | 67 → 52 | 0.97 → 1.14 | 1.5 / 11.5 / 33.7 | 7.7 / 9.5 / 11.6 | 0.0 / 0.5 / 4.6 | 0.0 / 1.4 / 7.1 | 3 → 19 |
| ladder f36 (not counted) | 789 | 176 | 1137.4 | 224.8 | −912.7 | −1717.5 .. −94.1 | −1.95 | 67 → 40 | 0.96 → 1.58 | 13.1 / 34.8 / 125.8 | 7.7 / 9.4 / 11.3 | 0.1 / 2.8 / 12.7 | 0.0 / 1.3 / 6.6 | 2 → 42 |
| ladder p0.05 | 856 | 0 | 1624.7 | −126.6 | −1751.3 | −2610.1 .. −904.5 | −2.97 | 66 → 54 | 0.97 → 0.78 | 0.1 / 0.1 / 0.4 | 7.7 / 9.5 / 11.5 | 0.0 / 0.0 / 0.1 | 0.0 / 1.4 / 7.1 | 3 → 0 |
| ladder p0.1 | 855 | 0 | 1625.2 | −123.4 | −1748.6 | −2572.4 .. −947.0 | −3.04 | 66 → 54 | 0.97 → 0.78 | 0.1 / 0.2 / 1.3 | 7.7 / 9.5 / 11.5 | 0.0 / 0.1 / 0.2 | 0.0 / 1.4 / 7.1 | 3 → 1 |
| ladder p0.2 | 854 | 0 | 1623.7 | 24.4 | −1599.3 | −2181.1 .. −1044.6 | −3.42 | 66 → 55 | 0.96 → 0.84 | 0.1 / 1.2 / 8.5 | 7.7 / 9.5 / 11.5 | 0.0 / 0.1 / 1.4 | 0.0 / 1.4 / 7.1 | 3 → 6 |

### 7.3 The level of the largest row
26 counted rows, 524 288 sign patterns: the 95 % point of the largest `t` = **2.47**. Largest observed `t`: −0.23 (x3-f12); smallest: −3.42 (lad-p0.2). No row has a positive `t` among the counted ones; `p` of every counted row ≥ 0.99.

### 7.4 Long / short, the lots warm in all sizes, the dense quarter, base lots without a pair
Difference in $ with its band. `dense` = the quarter of lots with most bars of the dollars-12 row in the first 5 s.
| row | long | short | warm in all sizes | dense quarter (shared) | base lots without a pair | their $ |
|---|---|---|---|---|---|---|
| X3 w125 | −65.2 [−119.6 .. −19.4] | −18.9 [−90.3 .. 36.5] | – | 0.1 [−14.8 .. 16.7] (31) | 0.0 | −0.0 |
| X3 w500 | −7.3 [−62.6 .. 51.2] | −58.5 [−134.1 .. 14.6] | – | −7.6 [−41.2 .. 15.6] (31) | 0.0 | −0.0 |
| X3 t4 | 5.8 [−67.2 .. 87.5] | −30.6 [−93.2 .. 34.8] | −29.1 [−127.0 .. 70.8] | 45.5 [−1.0 .. 105.9] (31) | 0.0 | −0.0 |
| X3 t12 | 8.0 [−57.2 .. 68.3] | −84.0 [−186.2 .. 7.4] | −79.8 [−181.1 .. 11.7] | −9.0 [−45.4 .. 17.8] (31) | 0.0 | −0.0 |
| X3 t36 | 68.1 [−20.7 .. 170.2] | −95.5 [−233.5 .. 26.5] | −27.4 [−125.8 .. 53.8] | −19.2 [−50.3 .. 3.4] (31) | 0.0 | −0.0 |
| X3 d4 | 16.3 [−61.8 .. 94.7] | −58.9 [−149.1 .. 23.1] | −40.8 [−150.2 .. 63.7] | 37.5 [−19.4 .. 104.9] (31) | 0.0 | −0.0 |
| X3 d12 | 20.8 [−37.7 .. 87.7] | −69.9 [−173.1 .. 27.5] | −46.2 [−189.2 .. 78.6] | 19.8 [−31.0 .. 80.0] (31) | 0.0 | −0.0 |
| X3 d36 | 40.9 [−60.4 .. 159.7] | −90.1 [−229.9 .. 32.5] | −49.1 [−193.1 .. 70.1] | −17.0 [−33.7 .. −3.8] (31) | 0.0 | −0.0 |
| X3 f4 | 9.1 [−42.2 .. 68.0] | −43.7 [−127.3 .. 30.3] | −2.2 [−81.4 .. 75.5] | 40.8 [−13.2 .. 105.2] (31) | 0.0 | −0.0 |
| X3 f12 | 88.7 [1.2 .. 193.6] | −101.1 [−210.1 .. −5.1] | −35.8 [−131.6 .. 56.6] | 20.8 [−26.6 .. 80.7] (31) | 0.0 | −0.0 |
| X3 f36 | 75.7 [−14.9 .. 189.5] | −30.3 [−77.1 .. 13.9] | 45.4 [−37.5 .. 159.9] | −32.1 [−66.6 .. −6.0] (31) | 0.0 | −0.0 |
| X3 p0.05 | −64.5 [−196.6 .. 42.5] | −45.2 [−129.2 .. 35.5] | −109.7 [−241.4 .. 22.1] | 50.8 [0.8 .. 111.5] (31) | 0.0 | −0.0 |
| X3 p0.1 | −39.3 [−167.2 .. 68.7] | −54.0 [−138.6 .. 26.1] | −93.3 [−230.3 .. 37.3] | 39.1 [−20.2 .. 107.3] (31) | 0.0 | −0.0 |
| X3 p0.2 | −49.4 [−139.4 .. 37.6] | −33.8 [−104.0 .. 34.1] | −83.2 [−199.1 .. 29.6] | 37.0 [−16.4 .. 101.3] (31) | 0.0 | −0.0 |
| ladder w125 | −241.9 [−422.7 .. −50.0] | −49.4 [−297.8 .. 186.8] | – | −87.3 [−310.8 .. 124.9] (214) | 0.0 | −0.0 |
| ladder w500 | −50.2 [−204.9 .. 116.0] | −318.2 [−572.6 .. −58.8] | – | −151.6 [−323.3 .. 3.3] (212) | 11.8 | 24.2 |
| ladder t4 | −505.7 [−975.4 .. −53.8] | −583.9 [−1080.7 .. −112.8] | −1029.2 [−1632.8 .. −409.5] | −493.0 [−822.9 .. −188.0] (214) | 0.0 | −0.0 |
| ladder t12 | −307.4 [−643.9 .. −0.6] | −312.3 [−672.7 .. 60.2] | −582.4 [−982.5 .. −193.6] | −532.1 [−851.0 .. −228.8] (214) | 8.2 | 16.8 |
| ladder t36 | 114.0 [−385.7 .. 676.6] | −626.4 [−1244.5 .. −62.8] | −512.4 [−1182.2 .. 149.3] | −256.3 [−602.4 .. 34.5] (209) | 42.2 | 120.4 |
| ladder d4 | −637.6 [−1079.1 .. −213.8] | −594.9 [−1025.2 .. −189.8] | −1166.1 [−1730.4 .. −588.1] | −456.3 [−780.8 .. −155.2] (214) | 0.0 | −0.0 |
| ladder d12 | −349.9 [−665.7 .. −74.7] | −480.0 [−916.0 .. −43.2] | −803.8 [−1230.6 .. −388.3] | −595.2 [−921.0 .. −288.1] (214) | 10.0 | 12.8 |
| ladder d36 | −108.5 [−536.6 .. 365.1] | −745.8 [−1482.7 .. −94.0] | −854.2 [−1544.5 .. −245.7] | −409.9 [−747.3 .. −104.9] (209) | 43.8 | 131.9 |
| ladder f4 | −643.2 [−1129.8 .. −192.2] | −460.2 [−911.7 .. 1.9] | −1031.3 [−1537.4 .. −555.2] | −469.3 [−786.4 .. −173.7] (214) | 1.8 | 17.2 |
| ladder f12 | −61.9 [−567.8 .. 480.1] | −854.5 [−1604.4 .. −196.7] | −980.2 [−1788.0 .. −291.8] | −600.6 [−966.6 .. −256.6] (212) | 30.8 | 79.8 |
| ladder f36 | −166.6 [−610.0 .. 262.6] | −746.0 [−1457.2 .. −95.7] | −912.7 [−1717.5 .. −94.1] | −411.1 [−753.1 .. −126.6] (209) | 66.2 | 154.6 |
| ladder p0.05 | −754.1 [−1353.7 .. −179.2] | −997.2 [−1484.7 .. −502.6] | −1750.3 [−2607.9 .. −904.2] | −459.7 [−796.2 .. −152.2] (214) | 0.0 | −0.0 |
| ladder p0.1 | −832.7 [−1420.6 .. −258.7] | −915.9 [−1369.3 .. −470.4] | −1747.8 [−2571.7 .. −946.3] | −502.6 [−838.4 .. −189.5] (214) | 0.2 | −0.5 |
| ladder p0.2 | −732.1 [−1147.0 .. −332.0] | −867.2 [−1287.7 .. −468.5] | −1599.3 [−2181.1 .. −1044.6] | −522.6 [−863.0 .. −202.3] (214) | 1.8 | 1.0 |
