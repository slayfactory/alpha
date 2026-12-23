# Thin window: a cell without a ladder has no minimum of prints (PS-1510 C, 23.12.2026)

Days 1 Oct - 18 Dec 2026 (seen), cell 1504, every contract, four grids, one 500 $ deposit, own-side price. Branch `t3/tk1125-thin-window`.
Thesis: whether a lot exists must not hang on how many prints come after the blow.

## Result

- New base: **1 334 $** (267 %) against 1 361 $ on the stored base read the same way. 3 lots a grid come, none goes; all are GUAUSDT, 16 - 17 Dec.
- Fine step (under 0.01 %) does not move: 1 001 $, 406 trades, drawdown 52 $.

| base | $ | % | drawdown $ | trades | won % | worst $ | Sharpe | Oct / Nov / Dec | long / short |
|---|---|---|---|---|---|---|---|---|---|
| stored, every contract | 1 361.13 | 272 | 155.9 | 1 139 | 49.1 | -31.46 | 10.31 | 782 / 390 / 189 | 864 / 497 |
| new, every contract | 1 334.36 | 267 | 155.9 | 1 142 | 49.0 | -31.46 | 9.97 | 782 / 390 / 163 | 866 / 469 |
| new, engine step of the day before | 1 334.50 | 267 | 155.9 | 1 142 | 49.0 | -31.46 | 9.97 | 782 / 390 / 163 | 866 / 469 |
| stored, fine step | 1 000.71 | 200 | 52.4 | 406 | 57.1 | -17.53 | 10.53 | 615 / 277 / 108 | 545 / 456 |
| new, fine step | 1 000.67 | 200 | 52.4 | 406 | 57.1 | -17.53 | 10.53 | 615 / 277 / 108 | 545 / 456 |
| new, fine step, engine step of the day before | 1 000.70 | 200 | 52.4 | 406 | 57.1 | -17.53 | 10.53 | 615 / 277 / 108 | 545 / 456 |

The step classes of every row are by the step of the day before. The stored reading said 1 359.97 $: its book store lacked order arrivals
(resting book known for 518 of about 1 320 lots a grid, 1 316 here), and the reader said nothing. The same old binary, walk, runs and ticks
on full books give 1 361.13 $ (fine step 1 039.33 against 1 039.29 on the engine-day step). Its other arrival tables (`kinds.tsv`) are off.

## Engine and gate

- `ba=1` cells: no 1 000-print floor, and a window reads past its block up to the run's last day; ladder cells skip as before (by cell).
  Counter `wins_run_by_ladder_free_cells_only` in `run.json`: Oct 0, Nov 6, Dec 26.
- Stored -> new lots per grid (0 / 500 / 250 / 750): 1322→1325, 1314→1317, 1320→1323, 1315→1318. Gone 0, every stored lot equal in every column.
- New, GUAUSDT (UTC, R of the engine's model): short 12-16 14:47:08 R -2.77 (exit kind 4); short 12-17 08:00:13 R +0.34 (4); long 12-17 08:00:16 R +7.96 (30).
  By the book the first is -26.17 $ (5.2 R of 5 $), the other two -2.44 and +2.02 $: the 27 $ between the bases are this one lot. The book is asked
  231 ms after the stop's order arrives (the first print of our side), so the loss is likely the careful side (the verifier's count).
  None is closed by the end of the tape.
- Pass spec6 grid 0, against the binary before the rule: the six ladder cells are byte-equal; blow cells 6, 14, 15 each gain one EVAAUSDT short of 30 Nov.

## The six windows dropped at the tape's end

- Cause: a block read only up to its own last day, so a tail into the next block's days was "past the end".
- Five of 30 Nov, 23:33 - 23:49 UTC (BLUAIUSDT, EVAAUSDT, RIVERUSDT, AWEUSDT, FIGHTUSDT): repaired for `ba=1` cells. Blows of 5 % and more
  in them on cell 1504: two, both EVAAUSDT short (23:41:12, 23:43:06), both ended "wave", no lot.
- One of 18 Dec (AINUSDT, to 23:32): stays, its tail needs 19 Dec (not opened). A one-off 1 200 s tail counts one blow in it.

## Price step of the day before (engine; ticks `ctx-db`, the own day for 1 Oct)

14 lots a grid change R, none goes or comes; model sum -4.73 $ a grid, deposit +0.13 $ (fine step +0.03 $). R old → new:
BEATUSDT S 10-15 -0.92→-1.06; AGTUSDT 10-22 x2 and 10-23 x4 (all within 0.02); QUSDT 10-29 L .43→.46, S .29→.31; UAIUSDT L 11-11
2.32→2.02; DOSUSDT S 12-04 1.77→1.50; GUAUSDT 12-17 S .34→-.41, L 7.96→7.13, S -.36→-.59.

## Books: lots without one, and silent losses

- Cell 1504: 53 of 5 283 lots (four grids) have no book at the walk (46 frozen, 7 no book), the same 53 keys as the stored walk (53 of 5 271).
  Lots x grids (UTC): 1000000BOB 10-05 08:40 L4, 08:41 S4, 08:43 S4, 08:46 L1; AGT 10-15 20:00 S3; CT 10-01 07:45 L4 S3 (no book);
  ENA 10-14 12:30 L4; EPIC 10-20 08:30 S4; MITO 10-23 08:41 L4, 08:47 S3; PUMPBTC 10-05 08:32 S3, 08:46 S4; Q 10-27 00:31 S4; XTZ 10-07 02:01 L4.
- Readers run again for both bases on a fresh store of this task: same money. One hour was missing and silent before: AKEUSDT 5 Nov 16h
  (one order's arrival); `read.sh` now fetches it. Money did not move, one lot a grid gained its resting book.
- Now a loud stop that names the coin-hours, for walked exits and arrivals under `--all-days` (`flight.rs:989`).
- In both sums: seven CTUSDT lots of 1 October 07:45 have no book at the vendor and are charged nothing; charged as the 46 frozen ones each base is about 8 $ lower.
- Still silent: `flight.rs:441` (`read_rest`, no file → no resting $), `flight.rs:490` (no book → arrival unknown, decided by the tape),
  `pipeline.rs:172` (`from_store_covered` drops moments the file does not cover), and every reader without `--all-days`.

Scripts: `tools/p42/tk1125/thin-window/` (`run.sh`, `ctx_db.py`, `read.sh`, `diff.py`); outputs srv `/data/tk1125/thin-window/`.
