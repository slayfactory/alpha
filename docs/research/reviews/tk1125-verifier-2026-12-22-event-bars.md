# TK-1125 verifier: `t3/tk1125-event-bars` (22.12.2026)

Head `efdd8e3003254a603e828c1b4da2236bace6cf0c` = 5d83f2cea (read in full) + the merge of master 4aa09d6f4 + § 7 of the note with three tables. Protocol `kb/task/TK-1125/macd-exit/event-bars-prereg.md` (on `t3/tk1125-regs`), note `kb/task/TK-1125/event-bars.md`. **Verdict: LAND**, with one fault to repair before the next months are run (§ 4).

No verdict on the money here, that is the critic's.

## 1. The bars: only the past
Own reader of the tape (price, $, taker side; each print once), grid p0: all 1 344 event lots of the bounce entry (23 coins, 12 clocks) and 2 073 ladder lots of 12 coins drawn by chance, 3 417 in all. The size comes from the hour [anchor - 61 min, anchor - 1 min), the bars are built forward from anchor - 72 h.

| measured | bounce entry | ladder |
|---|---|---|
| signal time and fill time of the signal exits equal | 666 of 666 | 1 713 of 1 713 |
| seconds in a loss equal | 1 344 of 1 344 | 2 073 of 2 073 |
| bars before the fill equal | 1 342 of 1 344 | 2 071 of 2 073 |
| bars in the first 5 s, and cold or not, equal | 1 342 of 1 344 | 2 073 of 2 073 |

A bar uses prints up to its close and none after it; the decision stands at the closing print, the fill at the first print from then plus the delay. The rows that differ: 2 lots of POWERUSDT are the fault of § 4, 2 of IOTXUSDT come from my own simpler ledger after a netting.

## 2. Base rows, `wo`, `order_sent`
- Base rows equal as text to the stored fills on all four grids (without the grid's label): cell 12 112 / 113 / 112 / 112 lots, cell 4350 832 / 865 / 878 / 847 (p0 / p250 / p500 / p750). On p0 the 38 shape columns too. So the old cells are unchanged.
- `wo`: the entries of all 14 bounce rows are the base's on four grids; on p0 all 449 order lines (blow, bounce, order, end, price, extreme) equal too.
- `order_sent`: with `sl` = 0 `stop_sent` stays 0 and the old way is walked; with `sl` its own test goes red when it is broken (§ 5, line 10).

## 3. `book events` against my own count
Full run, 57 670 lots, four grids, own pairs, own days, own draws:
- Every column of `pair.tsv` and `counts.tsv` equal to 1e-11 (28 rows, 185 lines with the head). `level95` 2.4740, `t` and `p` of all rows equal; 26 rows in the maximum, all 2^19 patterns.

| row, $ a grid | mine | the file |
|---|---|---|
| ladder d12 (MAIN) | -829.92 [-1 292.8..-389.7] | -829.92 [-1 291.7..-404.0] |
| ladder w125 | -291.33 [-625.5..48.1] | -291.33 [-624.3..51.2] |
| ladder p0.2 | -1 599.30 [-2 164.0..-1 032.3] | -1 599.30 [-2 181.1..-1 044.6] |
| bounce d12 | -49.11 [-191.4..73.4] | -49.11 [-192.9..75.2] |

- Edges of all my bands lie within 3.4 % of the width.
- § 7 of the note: 1 574 numbers of 7.1, 7.2 and 7.4 compared with the tables by a script, 0 off; 7.3 right too (2.47, -0.23, -3.42, `p` from 0.993, no positive `t`). The three files have the md5 of `/data/tk1125/event-bars/full/read/`.

## 4. The fault: an anchor of 0 at a window's border
`engine.rs`: `let mut anchors = [0i64; 2]` starts anew in each window, and a fill sets it only when `led.same_side` is 0. A lot that fills in a new window while a lot of the same side from the window before is still open therefore gets anchor 0, finds no calibration hour, is called cold and has only its stop.

- Size: 12 lots of 57 670, all POWERUSDT, only the rows of flow 36 (8 bounce, 4 ladder); both rows are «not counted» anyway. **0 lots in every counted row and in MAIN.**
- It can hit a counted row in a month with other windows. Repair before October or November is run: carry the anchor of the open position over the border, with a test.

## 5. Broken lines
Seventeen lines broken one by one on the tree of 5d83f2cea (208 tests near the code; the silent ones again with all 527 tests of `wickentry`; unbroken 0 fail). Thirteen are caught, four are not.

| broken line | caught by |
|---|---|
| 1 the calibration hour reaches the blow | `the_calibration_hour_stops_one_minute_before_the_anchor` |
| 2 decision one print before the closing print | `rule_p_on_event_bars_leaves_at_the_print_after_the_closing_one` |
| 3 the fill's own print counts as a bar before the fill | the same and `event_bars_warm_over_ten_slow_periods_and_a_lot_with_fewer_gets_no_signal` |
| 4 `wo` ignored | `the_waves_bars_are_the_exits_unless_wo_says_them` |
| 5 seconds in a loss: the last print's hold not cut at the exit | **nothing**; 3 417 lots equal (§ 1) |
| 6 day differences not divided by the grids | `the_pair_is_the_shared_warm_lots_and_the_sums_are_over_the_grids` |
| 7 the days shifted by 4 h | **nothing**; see § 6 |
| 8 rows not counted enter the maximum | **nothing**; 26 rows and 2.4740 equal (§ 3) |
| 9 cold lots stay in the pair | `the_pair_is_the_shared_warm_lots_and_the_sums_are_over_the_grids` |
| 10 `order_sent` ignores `stop_sent` | `stop_line_a_stop_order_on_its_way_is_not_taken_back_when_the_signal_wins` |
| 11 the warm-up halved | `event_bars_warm_over_ten_slow_periods_and_a_lot_with_fewer_gets_no_signal` |
| 12 rows not scaled by their own error | `the_largest_takes_one_sign_per_day_for_every_row_in_units_of_its_own_error` |
| 13 every fill sets a new anchor | **nothing**; ladder lots equal with the first fill's anchor (§ 1). The same line holds the fault of § 4 |
| 14 to 17: the four silent lines of the stop-level record | each by its own new `stop_line_…` test |

With line 10 all five tests promised after the stop-level record are there and go red.

## 6. The day's border
The page says «19 at GMT+4», the reader cuts at 00:00 GMT (30 November to 18 December). At GMT+4 the 19 days are 1 to 19 December. Counted both ways: the level 2.474 or 2.454, `t` moves by at most 0.37, `p` by 0.001, no band changes its side of 0, the edges of MAIN move by at most 2 % of the width. The result does not hang on it; page or `--origin-ms` should be put right.

## 7. Merge, CI, lint
- The merge took nothing away: every file master changed since 2d6abfb0b has master's text, except `book/mod.rs`, which is master's text plus 53 added lines of this branch and none removed. `src/wickentry` differs from 5d83f2cea by master's files alone. The last commit adds the note's § 7 and three tables.
- GC and Quality success on the head. No new `allow`, no `unwrap` or `expect` in `macd_events.rs` and `book/events.rs`, `.github` untouched. The Python (`event_bars_cells.py`) writes cell lines only.
- Clean with master 4aa09d6f4, then `t3/tk1125-regs` 384fef1ff and `t3/tk1125-blow-elsewhere` 329aea8fd; `kb.py check` on that tree: 0 errors, 5 warnings.
- **Conflict in `src/wickentry/book/mod.rs` with `t3/tk1125-elsewhere-read` 3b1aaed90.** Whichever lands second must merge master first, get a green CI and a short look at that merge.

## Remarks, none is a condition
1. MAIN is registered as «$ a trade»; the band in the file is on the $ of a grid. Same sign, other unit: the reading should say which.
2. The largest `t` and its level look for a gain only: a row that loses by as much has `p` near 1, not near 0.
3. Three tests are missing beside the anchor's: the last print's hold, the day's border, a row «not counted» with a large `t`.

Scope vs owner words: «а ты пробовал ивент дривен приколы?» - bars by trades, $, flow and price beside the time bars, exits of both entries; «сначала мвп собирай на неделю или 2 или 3 или месяц» - 19 days of December, no more. Nothing beyond that.
Speed first: the full run took 87 - 95 s a grid from stored data (the note, measured); my check needed no engine lock, no download and one build.

LAND t3/tk1125-event-bars efdd8e3003254a603e828c1b4da2236bace6cf0c
