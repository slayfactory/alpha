# TK-1125, PS-1524: after a stop the side waits for the exit MACD's turn (cell S2 = 1952), the run

23.12.2026. Page and critic record: `kb/task/TK-1125/quiet-state-2-draft.md`, `docs/research/reviews/tk1125-critic-2026-12-23-quiet-state-2.md` (branch `t3/tk1125-records-4`, `e61621949`). Key `bh=2` (`engine.rs` `exit_turn`), reader `book turn` (`book/turn.rs`), turn `tools/p42/tk1125/turn/`. Cells 1504 (base) and 1951 (S1, `bh=1`) in the same pass. Four grids, one 500 $ deposit, our side's price through the book, 1 Oct - 18 Dec 2026 (seen days), LYNUSDT out. Counts and $ are a grid. Rows without a word: verified (`docs/research/reviews/tk1125-verifier-2026-12-23-quiet-state-2.md`), no critic read these numbers. No gain here is profit.

## The gate

- Key off: cell 1504 = the stored `thin-window/run-db` (`fills.tsv`) and = S1's run (`fills.tsv`, `blow-orders.tsv`, `rr-lots.tsv`) byte for byte, four grids of four.
- `bh=1`: cell 1951 = S1's stored run byte for byte, the same three files, four grids (`quiet-state-2/run-gates.txt`).
- S2's own log: 0 blows before the last end of their side, 0 moves measured from before it, 0 lots of one coin and side open at once, 0 lots not left by the stop whose end is not the exit and 4 ms, 0 stopped lots free sooner than that, 0 refused orders. Orders whose wave never ends: 4 (one a grid, as S1).
- Every hold against a second MACD (the critic's reader, its own EMAs over the tick store): 3 810 of 3 810 stopped lots (four grids) end at its turn bar or the exit print, the later, plus 4 ms. A turn that never comes: 0.
- Tests on made-up prints: the seven of the page (`blow_tests.rs`, `turn_*`).

## Blind counts (before any $, commit `6d8143778`, before the deposit)

| a grid, every contract / fine step | expected | counted |
|---|---|---|
| blows of S1 refused | 517 / 114 | 558 / 119 |
| lots of S1 refused | 341 / 84 | 371 / 88.5 |
| of them lots of 1504 | | 10.5 / 2 |
| blows of its own | 60 / 13 | 72 / 14 |
| held after the exit, s, median | 9.7 | 9.9 / 9.6 |
| held, 90 % | 18 | 17.8 / 16.9 (longest 68 / 47) |
| longest fall, lots | 18 | 19 / 19 (1504: 6 / 6, S1: 42 / 37) |

The expectation laid S2 over S1's log one step (counted again by the verifier: 518.5 / 114.5 blows, 341.75 / 84 lots). The engine refuses 49 blows more a grid, 38 of them right behind an order S1 does not have, and takes 9.5 the laying refuses.

## The first row: $ at 1504's drawdown (size cut)

| set | coins | 1504 $ | S1 $ | S2 $ (size x) | S2 less 1504 [band] | S2 less S1 [band] |
|---|---|---|---|---|---|---|
| fine | all | 1 000 | 994 | **1 034** (0.874) | +34 [-210 .. +420] | +40 [-75 .. +153] |
| fine | without IRYSUSDT | 926 | 578 | **693** (0.774) | -234 [-348 .. -135] | +115 [+15 .. +223] |
| every contract | all | 1 333 | 450 | **625** (0.493) | -708 [-1 132 .. -360] | +175 [+67 .. +296] |
| every contract | without IRYSUSDT | 1 212 | 313 | **472** (0.493) | -740 [-1 146 .. -404] | +160 [+51 .. +283] |

The coin that adds most to S2 is IRYSUSDT on both sets: "without the top coin" is the same row. Bands: 3-day blocks, 4 000 draws, seed 1, the size cut held fixed.

Smaller lots sent through the deposit again: fine 1 085 $, without IRYSUSDT 694; every contract 755 and 571.

## Rows at full size

| set | cell | lots | $ | % of 500 | band of the sum | less 1504 [band] | drawdown $ | Sharpe | won | plus over minus | worst $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| fine | 1504 | 406.25 | 1 000 | 200 | 615 .. 1 444 | | 52 | 10.4 | 57.0 % | 1.53 | -17.5 |
| fine | S1 | 534.75 | 1 469 | 294 | 712 .. 2 487 | +468 [-7 .. +1 186] | 77 | 7.0 | 52.9 % | 1.82 | -17.8 |
| fine | S2 | 479.5 | 1 183 | 237 | 587 .. 1 959 | +183 [-97 .. +644] | 60 | 7.3 | 53.8 % | 1.67 | -17.8 |
| every contract | 1504 | 1 142 | 1 333 | 267 | 760 .. 1 941 | | 156 | 8.7 | 49.0 % | 1.49 | -31.5 |
| every contract | S1 | 1 589.25 | 1 319 | 264 | 182 .. 2 584 | -14 [-994 .. +897] | 457 | 4.5 | 44.4 % | 1.59 | -31.5 |
| every contract | S2 | 1 406.75 | 1 268 | 254 | 391 .. 2 246 | -65 [-701 .. +523] | 316 | 5.8 | 46.4 % | 1.51 | -32.1 |

S2 less S1 at full size: fine -286 [-567 .. -63], every contract -51 [-458 .. +340].

| set | cell | МПП R | МПУ R | Oct / Nov / Dec $ | long / short $ | top coin, $ without it |
|---|---|---|---|---|---|---|
| fine | 1504 | 2.09 | -0.87 | 615 / 277 / 108 | 545 / 456 | BTWUSDT, 802 |
| fine | S1 | 2.39 | -0.92 | 1 094 / 275 / 100 | 783 / 685 | IRYSUSDT, 1 087 |
| fine | S2 | 2.23 | -0.90 | 862 / 259 / 62 | 742 / 441 | IRYSUSDT, 895 |
| every contract | 1504 | 1.93 | -0.93 | 781 / 390 / 163 | 866 / 467 | BTWUSDT, 1 106 |
| every contract | S1 | 2.18 | -1.01 | 1 242 / 292 / -215 | 664 / 655 | IRYSUSDT, 917 |
| every contract | S2 | 2.06 | -0.98 | 1 052 / 362 / -146 | 958 / 309 | IRYSUSDT, 958 |

Lots without a known book, four grids together, charged by 1504's rule: 1504 53, S1 146, S2 122.

## Lots of S1 that S2 refuses (on the deposit)

| set | S1 lots | refused | their R [band] | of them lots of 1504 (R) | S2's lots S1 has not (R) |
|---|---|---|---|---|---|
| fine | 534.75 | 66.5 | **+82.9** [+12.5 .. +186.3] | 1 (-0.7) | 11.5 (+25.5) |
| every contract | 1 589.25 | 227.5 | +17.1 [-119 .. +157] | 3.75 (-4.9) | 66 (+16.3) |

S2 against 1504: new lots fine 75.25 (+19.5 R), lost 2 (-1.9 R); every contract new 284.5 (-9.9 R), lost 19.75 (+13.0 R).

## Falls by the spans of S1's chains (on the deposit, falls of two lots and more)

| set | cell | falls | lots in them | longest | falls over 3 | worst sum R | under -5 R |
|---|---|---|---|---|---|---|---|
| fine | 1504 | 11 | 31 | 6 | 2 | -3.0 | 0 |
| fine | S1 | 58.25 | 191.25 | 26 | 8 | -4.6 | 0 |
| fine | S2 | 33.25 | 112.5 | 18 | 5 | -6.9 | 0.5 |
| every contract | 1504 | 33 | 82.5 | 6 | 4 | -7.4 | 2.5 |
| every contract | S1 | 164.25 | 595 | 37 | 35.25 | -45.6 | 8.5 |
| every contract | S2 | 109.75 | 359.25 | 18 | 24.25 | -23.2 | 6.25 |

## The page's two marks (fine step)

| mark | the page | S2 |
|---|---|---|
| (a) the sum at 1504's drawdown, with IRYSUSDT | not under 0.9 of 1504's | 1.03 |
| (a) the same, without IRYSUSDT | not under 0.9 | **0.75** |
| (b) no fall of two lots and more loses over 5 R | none | **worst -6.9 R; 0.5 falls a grid over 5 R** (two grids of four) |

**By the page S2 fails**: (a) does not hold without IRYSUSDT, (b) does not hold. The 60 s stay and are called a timer. The miss of (a) is every other coin together (0.65 .. 0.82 over draws of days). The miss of (b) is one fall of one coin, IRYSUSDT short, 23 October 19:19 - 19:29: by grid -5.7 / -1.3 / +4.0 / -6.9 R with 16 - 18 lots (S1 +15.6 .. +23.7 R with 25 - 26, 1504 -0.3 .. -0.7 R with 6).

## Where the code reads the page its own way

- The turn is the engine's `macd_exit` on the cell's own exit MACD from the fill's print, without the stop, over the whole tape of the block: no limit of an hour. A signal whose bar has no print 4 ms after it on the tape is no turn.
- A turn that never comes holds the side to the tape's last print (0 cases), not "to the end of the window".
- "Held after the exit" counts from the exit print and its 4 ms to the end of the hold.
- A blow of S1 counts as refused when S2 has no order at that blow; the same wave taken later is one refused and one of its own.
- A fall is one span of an S1 chain (first blow to last end); a lot of any cell belongs to it by its blow's time.
- The rest is S1's: after a MACD exit, an order given up, a refusal by the fill rules, a lot with no exit.

## Files

`quiet-state-2/`: `run-gates.txt`, the blind tables `turn-blind*.tsv`, `turn-own-check.txt`; `turn-rows.tsv`, `turn-dd.tsv`, `turn-refused.tsv`, `turn-falls.tsv`, `turn-marks.tsv`, `recheck-books.tsv`. On srv `/data/tk1125/quiet2/` (46 MB): the runs, `walk.tsv.gz` (20 615 rows, md5 `f334040b70a8f593820a512f1337ec7c`), `blind/turn-holds.tsv`, binary `alpha-wickentry.47d9b77c` (built at `f393fcb5f`; the engine's later change is only the printed name of a `bh=2` cell, which said `bh=1`; no computed file depends on it), the second reader `hold`. Free on srv `/`: 17 GB before and after.
