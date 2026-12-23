# TK-1125, PS-1521: the state in place of the 60 seconds (cell S1 = 1951), the run

23.12.2026. Page and critic record: `kb/task/TK-1125/quiet-state-draft.md`, `docs/research/reviews/tk1125-critic-2026-12-23-quiet-state.md` (branch `t3/tk1125-records-4`). Key `bh=1` (`blow.rs` `state_fill`, `engine.rs`), reader `book quiet` (`book/quiet.rs`), turn `tools/p42/tk1125/quiet/`. Cell 1504 is the base. Four grids, one 500 $ deposit, our side's price through the book, 1 Oct - 18 Dec 2026 (seen days). Rows without a word: verified (`docs/research/reviews/tk1125-verifier-2026-12-23-quiet-state.md`); no critic read these numbers yet. No gain here is profit.

## The gate

- Cell 1504 of this run = the stored run byte for byte (`fills.tsv`), four grids of four.
- State off and `bq` 60 s (cell 1950) = 1504: `fills.tsv`, `blow-orders.tsv`, `rr-lots.tsv`, four grids of four (`quiet-state/run-gates.txt`).
- S1's own log: 0 blows before the last end of their side, 0 moves measured from before it, 0 pairs of lots of one coin and side open at once, 0 lots whose end is not the exit and 4 ms, 0 orders refused by the fill rules. Orders whose wave never ends: 4 (one a grid).
- **Not as the page expected:** 66 lots of 1504 (four grids together) have no order of S1 at their blow. 50 stand under an earlier S1 order or lot (45 filled, 5 waiting). 16 come under 1 s after an S1 end, where the 5 % are not made from the first print after the end; 10 of them get an S1 order within 5 s (hand check over `blow-orders.tsv`).
- New blows a grid: fine step 266.75 (expected at least 148), every contract 1 448 (at least 670). Committed before any $ (`a52ab9b0c`).

## Rows (a grid)

| set | cell | lots | $ | band of the sum | less 1504 | band | drawdown $ | Sharpe | won | plus over minus | worst $ |
|---|---|---|---|---|---|---|---|---|---|---|---|
| fine | 1504 | 406.25 | 1 000 | 615 .. 1 444 | | | 52 | 10.4 | 57.1 % | 1.53 | -17.5 |
| fine | S1 | 534.75 | 1 469 | 712 .. 2 487 | +468 | -7 .. +1 186 | 77 | 7.0 | 52.9 % | 1.82 | -17.8 |
| every contract | 1504 | 1 142 | 1 333 | 760 .. 1 941 | | | 156 | 8.7 | 49.0 % | 1.49 | -31.5 |
| every contract | S1 | 1 589.25 | 1 319 | 182 .. 2 584 | -14 | -994 .. +897 | 457 | 4.5 | 44.4 % | 1.59 | -31.5 |
| the rest | 1504 | 749.25 | 333 | -65 .. 749 | | | 168 | | | | |
| the rest | S1 | 1 069.25 | -147 | -865 .. 493 | -479 | -1 228 .. +9 | 484 | | | | |

| set | cell | % of 500 $ | МПП R | МПУ R | Oct / Nov / Dec $ | long / short $ | top coin, $ without it | at equal SD less 1504 |
|---|---|---|---|---|---|---|---|---|
| fine | 1504 | 200 | 2.09 | -0.87 | 615 / 277 / 108 | 545 / 456 | BTWUSDT, 802 | |
| fine | S1 | 294 | 2.39 | -0.92 | 1 094 / 275 / 100 | 783 / 685 | IRYSUSDT, 1 087 | -0.18 (-0.27 .. +0.07) |
| every contract | 1504 | 267 | 1.93 | -0.93 | 781 / 390 / 163 | 866 / 467 | BTWUSDT, 1 106 | |
| every contract | S1 | 264 | 2.18 | -1.01 | 1 242 / 292 / -215 | 664 / 655 | IRYSUSDT, 917 | -0.22 (-0.33 .. -0.05) |

Lots without a known book are in these sums, charged as in 1504's rule (the model less the gap of the worst quarter): S1 146 lots, 1504 53, four grids together. On the fine step they are the same 18 lots in both cells; left out or at the model the sum is +47.0 % / +46.4 % and the drawdown does not move.

**At an equal drawdown there is no gain** (S1's size cut to 1504's drawdown; the verifier's count):

| set | 1504 $ | S1 $ at 1504's drawdown | less 1504 [band] |
|---|---|---|---|
| fine step | 1 000 | 994 (size x 0.677) | -6 [-320 .. +433] |
| fine step, without IRYSUSDT | 926 | 578 (x 0.532) | -348 [-541 .. -170] |
| every contract | 1 333 | 450 (x 0.341) | -883 [-1 346 .. -471] |

## Lots kept, new, lost against 1504 (a grid, R)

| set | kept | their R in S1 / in 1504 | new | R | lost | R |
|---|---|---|---|---|---|---|
| fine | 403.75 | 238.9 / 202.5 | 131 | +54.8 (-0.4 .. +120.4) | 2.5 | -2.4 |
| every contract | 1 110 | 284.6 / 266.0 | 479.25 | -20.8 (-157 .. +95) | 32 | +0.6 |
| the rest | 720.75 | 48.9 / 67.2 | 348.5 | -78.2 (-195 .. +8) | 28.5 | -0.6 |

The pairs are fills within 60 s, so 7 kept lots a grid are lots of two different blows (+31.7 R in S1, -4.7 in 1504). By the blow itself the kept lots are equal to the cent; new 138 lots, +86.5 R [-3.1 .. +220.8], without IRYSUSDT +30.4 [-13.6 .. +77.9]; lost 9.5 lots, -7.1 R.

New lots by the time from the last blow of the coin and side (lots, R):

| set | under 15 s (the blind part) | 15 - 60 s | over 60 s | no blow before |
|---|---|---|---|---|
| fine | 81, +59.2 | 50, -4.4 | 0 | 0 |
| every contract | 322, -5.7 | 147, -11.4 | 7.75, -1.1 | 2.5, -2.6 |

New lots by where the new extreme stands and what ended the side before (lots, R):

| set | where | after a stop | after a MACD exit | after an order given up |
|---|---|---|---|---|
| fine | beyond the old extreme | 70, +45.6 | 12.5, -4.0 | 22.5, +5.0 |
| fine | within it | 6, +8.2 | 10.75, +6.7 | 9.25, -6.6 |
| every contract | beyond | 225.75, -1.9 | 31.75, +0.9 | 81.75, +14.8 |
| every contract | within | 29, -7.4 | 32, -3.2 | 67.5, -23.2 |

## Chains of one fall (each blow under 60 s after the last end; chains of two lots and more, a grid)

| set | cell | chains | lots in them | longest | worst sum R | chains under -5 R |
|---|---|---|---|---|---|---|
| fine | 1504 | 10 | 20 | 2 | -3.0 | 0 |
| fine | S1 | 58.25 | 191.25 | 26 | -4.6 | 0 |
| every contract | 1504 | 24.5 | 50.5 | 3 | -3.0 | 0 |
| every contract | S1 | 164.25 | 595 | 37 | **-45.6** | 8.5 |

**The page's bar (one chain losing over 5 R; the owner sees the number): no chain on the fine step (worst 4.6 R), true on each of the four grids; before the deposit one chain a grid stands at -5.6 R (IRYSUSDT long, 23.10), 8.5 chains a grid on every contract, the worst 45.6 R = 228 $ of the 500 $ deposit.** The longest runs of lots on grid 0 (hand check, lots under 60 s after the last exit, model): BULLAUSDT long, 05.12 05:59 UTC, 40 lots in 274 s, 37 by the stop; IRYSUSDT long, 23.10, 26 lots in 241 s, 24 by the stop.

## The three numbers of the page's rule (fine step)

| the timer stays if | S1 | holds |
|---|---|---|
| the sum is under 1504's by more than a tenth | +46.8 % | no |
| the band of the new lots' R lies wholly under nought | -0.4 .. +120.4 | no |
| the drawdown is over 1.5 times 1504's | 1.48 (77.4 $ against 52.4 $) | no, by 0.02 (1.2 $, less than one lot): the mean of 1.39 / 1.38 / 1.38 / 1.76 by grid; 2.04 at the worst of the three prices |

On every contract (not in the rule): sum -1 %, drawdown 2.93 times (457 $ against 156 $ on a 500 $ deposit).

## Where the code reads the page its own way

- An unarmed blow sends nothing and leaves the side free.
- A fill the fill rules refuse ends the side at the fill's print (no case in this run).
- A lot with no exit on the tape holds its side to the tape's last print.
- The state starts anew at a month block's start, as the quiet time does.

## Files

`quiet-state/`: the blind tables, `quiet-rows.tsv`, `recheck-books.tsv`, `quiet-new.tsv`, `quiet-kinds.tsv`, `quiet-chains.tsv`, `quiet-rule.tsv`, `run-gates.txt`. On srv `/data/tk1125/quiet/`: the runs, `walk.tsv.gz` (13 593 rows, md5 `3dee0dc4e58df6f49bf3c926061cfee8`), binary `alpha-wickentry.433fdc08` (built at `17d7fddf7`; `8341ebbef` changes a lifetime in the reader only).
