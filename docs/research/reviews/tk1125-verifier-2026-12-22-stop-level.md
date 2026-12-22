# TK-1125 verifier: `t3/tk1125-stop-level` (22.12.2026)

Head `2d6abfb0bcef90ebee06ba2cffb050f993c06626` (engine code of b9e2350d0; the later commits touch two old tests and the note), 12 files, +436 -63. **Verdict: LAND.**

## 1. One trigger
- Every stop of the wick engine asks `walk::stop_hit` / `stop_edge`: the base walk and its second-skip, the early check of `sr=a`, the MACD exit and its test reference, the risk exits (first, moved and stepped stop). A search of `src/wickentry` for a price compared with a stop finds no bare one left outside tests; `blow.rs`, `scan.rs` and `run.rs` compare entry levels, not stops.
- Targets, the take and the `rx` labels keep their own comparison, as the note says.
- **Not one tick short.** The tolerance is 1e-12 of the level. The finest price step on all coin-days of the list is 2.2e-6 of the price (IRYSUSDT, 0.46335), two million times wider. The error of a level made from an average of several lots stays under 2e-15.

## 2. `sl` = 0
All 22 tables and `book.tsv` of the two cells, four grids: equal to the stored blow-map run, row for row (own comparison, by cell, order kept). The $ table of the note is right in all 12 fields.

## 3. `sl` = 150, own recount from the tick store
Every lot of grid 0 in both cells (1 588 rows, 794 without the delay and 794 with it), own reader and own trigger search:

| | `sl` 0 | `sl` 150 |
|---|---|---|
| stops: trigger print, wait, fill print of the right aggressor side, price 2 steps worse | 412 of 412 equal | 410 of 410 equal |
| signal exits with no stop order filled before them | 370 of 370 | 372 of 372 |
| netted lots (`how` 21), not counted | 12 | 12 |

- Fill = the first print of the exit's side at or after trigger + 100 + 150 ms. In the note the words «of its own side» are missing (`fc=100`).
- Changed exits on four grids: q 770, a 802 (one of them with the same time and price, only the code differs). In 5 and 5 lots a signal fills inside the wait and wins: UAIUSDT, QUSDT, BULLAUSDT.
- The delay moves the stop's order alone: the arrival of the exit order, a target already through at the arrival and the signal keep theirs.

## 4. The sentence «no lot of these two cells met a print exactly on its level» is not true
**On grid 0 eight lots of `a-be4-w1000` are triggered by a print exactly on the level** (AGTUSDT 0.0552 and 0.1, BULLAUSDT 0.072 and 0.11, IRYSUSDT 0.198, 0.26 and 0.07, PARTIUSDT 0.06). On four grids 181 of 1 588 levels stand on a price step, 24 of them with the last bit on the far side, 9 of these lots end at the stop. The result is equal because in none of them the missed print decided. The right sentence: «no lot of these two cells was missed by the last bit». A line of the note, no fault of the code.

**PARTIUSDT, 29.10 18:45:48** is cell 167 of the risk run (`ihs=1;sr=a;sg=0;rx=b`), the path of the risk exits. Run once with the new binary, one coin, October, grid 0, 1 s, no lock (output: srv `/data/tk1125/ver-stop-level/`):

| | exit | price | $ |
|---|---|---|---|
| stored | +1 543 ms | 0.05873 | -10.32 |
| **new, `sl` 0** | **+126 ms** | 0.05973 | **-2.38** |
| new, `sl` 150 | +256 ms | 0.05983 | -1.58 |

The other three lots of the coin are unchanged. So the fix works on real data, on the case it was made for.

## 5. Broken lines
One build on srv with a switch for each line, all tests of `wickentry::` run once per switch (480 tests).

| broken line | caught |
|---|---|
| 1. `macd.rs`, the main trigger with the bare comparison | yes: `the_shared_series_give_the_exit_and_shape_of_the_print_by_print_copy` and `the_signal_exits_stop_pays_the_same_delay_and_slippage` |
| 2. `riskexit.rs`, `lo` with the bare comparison (the path of cell 167 and X3) | **no** |
| 3. `engine.rs`, the check before the exit order's arrival with the bare comparison | **no** |
| 4. `riskexit.rs`, `reaches`: for a stop crossed while a break's order is on its way the delay `sl` is left out | **no** |
| 5. `engine.rs`, for a stop before the exit order's arrival with `sl` a signal that fills first no longer wins | **no** |

One of five. 13 tests of `retune` fail in every run, the unbroken one too: my cut-down tree lacks their input files; on the head itself CI passes them all. The code of lines 2 to 5 is right by reading; line 2 also by the replay of § 4. Lines 4 and 5 rest on reading only.

## 6. Merge and CI
GC and Quality: success on the head. Merge without a conflict on origin/master c44345044, `t3/tk1125-blow-elsewhere` aefb99285 and `t3/tk1125-runs` 4fd460185. No new `allow`, `.github` untouched, no Python in the branch.

## Remarks, none is a condition
1. § 4: correct the sentence of the note.
2. **Tests are missing for four of the five lines (§ 5).** Three cases would close them: a print exactly on the level whose product has its last bit on the far side, under `rx=b` and for the early check; under `rx=b` with `sl` a stop crossed between a break and its fill; with `sr=a;sg=0` and `sl` a break that fills inside the wait. Line 2 matters most: it is the very fault this branch repairs, and nothing would show its return.
3. With `sl` > 0 a signal can win after the stop's order is already on its way. `order_sent` (`engine.rs`) then gives the signal's time, not the stop's: a second lot of the side filled between the two would walk the first lot again, as if no stop had been sent. No lot of the probe is like that (0 lots with another lot of the side before their exit). It matters only for a ladder with `sl`.
4. With `mx=0|2` a stop triggered before the exit order's arrival (`sr=a`) still wins over a take that fills inside the wait; the note says the take wins. No cell of the study has this form.

Not checked: grids 250, 500 and 750 on the tape (only against the stored run); the trigger of `q` cells to the last digit (their level is known from `r_pct`, four digits).

Scope vs owner words: «нет тут надо конкретно разобраться как убрать лавины» - the stop now sells on its level, and one key lets the later sale be measured; no rule is changed. «все долэно быть на раст за исключением мелких скриптов» - all code is Rust, the comparison script on srv is glue
Speed first: four parallel parts of 11 s on the tape, 1 s for the replay, one build for all broken lines; the engine lock not taken, nothing downloaded

LAND t3/tk1125-stop-level 2d6abfb0bcef90ebee06ba2cffb050f993c06626
