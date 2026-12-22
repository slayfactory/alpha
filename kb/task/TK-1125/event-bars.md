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
