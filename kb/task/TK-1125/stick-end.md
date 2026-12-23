# TK-1125 / H-532: where the stick ends (PS-1540, a look on seen days)

Owner: «как взять палку ближе к ее концу, иссяканию ее инерции» · «надо как то придумать чтобы не втыкаться посередине палки если она еще летит».

**Result.** The bar was 1.4 times; of the four tests the best gives 1.15 (`dear` at `bounce` 1 %), under every reading of the end tried under 1.2. **Step 2 (paper entry) was not run.** One mark is seen and too weak: `dear`. On these days, 1 Oct - 18 Dec 2026, a look.

Code `src/wickentry/stickend/` (`alpha-wickentry stick-end paths / read / dump`), glue `tools/p42/tk1125/stick-end.sh`, tables `kb/task/TK-1125/stick-end/*.tsv`, on srv `/data/tk1125/stick-end/`. Numbers: measured at `e3a5de8c2`.

## Object, and the choices the page left open

3 620 blows of 5 % (main), 20 417 of 2.5 % (beside), LYNUSDT out; 3 639 blows of cell 1504 for our lots.

- Start in time: the last print before the blow print that stood under a tenth of the threshold beyond the reference price.
- End, once the threshold is reached: the first millisecond in which **every** print stands back by half of the way, or 60 s without a new extreme. One print is not a return, and the last print of a millisecond is one print: inside a sweep it is often a sale at a hollow bid (POWERUSDT 11 Dec 10:25:24 UTC: the ms after the blow has its best print at 0.1750 and its last at 0.1678; 0.1799 follows two ms later, 0.1871 at 33 ms). The reading was changed twice after tables had been seen; all readings stand side by side. `pass` reads the return the same way.
- A return of 1 % / 2 % (the moments `bounce`) is any print, % of the running extreme, as the live rule's bounce.
- `stop first` / `back first`: 60 s from the fill print. `share of stop first` is over all the passed, `neither` included.
- Rank correlation: ranks inside a level of the way, held fixed in the 4 000 draws (seed 1); the wider of the two bands (3-day blocks, coin-days) gives p.
- `bound`: the exchange's `marketTakeBound` of today's list, measured from the reference price (no mark price of the second), so it is not the bound of those days.

### The readings of «back by half»

The end's reading was changed after the first tables were seen; the four readings stand side by side (the verifier's table, `docs/research/reviews/tk1125-verifier-2026-12-24-stick-end.md`; the third row is this note's and the reader gives it back).

| reading of «back by half» | sticks' median way | `left` at 5 % / 10 %, median | passed at 5 % | bounce 2 %: nothing beyond / no pass | our lots inside the stick / after it, a grid |
|---|---|---|---|---|---|
| any print (first run) | 6.08 % | 0.03 / 0.17 | 41 % | 78 / 77 % | 90 (+0.34 R) / 316 (+0.58 R) |
| last print of a ms (second run) | 6.58 % | 0.12 / 0.19 | 53 % | 59 / 66 % | 158 (+0.34 R) / 249 (+0.65 R) |
| **every print of a ms** | 6.98 % | 0.19 / 0.22 | 64 % | 48 / 56 % | **310 (+0.53 R) / 96 (+0.52 R)** |
| every print of 10 ms | 7.12 % | 0.22 / 0.24 | 68 % | 43 / 53 % | 368 (+0.56 R) / 38 (+0.26 R) |

Under the third reading the stick of 11 Dec still ends 5 ms after the blow at 8.85 %, while the tape reached 13.2 % at 33 ms.

## Step 0: the ceiling

### The inertia table (first row)

Way still to go after a new extreme, as a share of the way. The walk without inertia and without steps: under 0.1 in 17 %, over 0.25 in 64 %, median 0.41.

![median left by level](stick-end/inertia.svg)

| list, side | level % | n | left under 0.1, % | over 0.25, % | median left | passed, % |
|---|---|---|---|---|---|---|
| 5 %, both | 5 | 3 620 | 40 | 44 | 0.19 | 64 |
| | 6 | 2 469 | 38 | 45 | 0.20 | 68 |
| | 8 | 1 323 | 35 | 47 | 0.22 | 73 |
| | 10 | 798 | 34 | 46 | 0.22 | 74 |
| | 15 | 273 | 33 | 45 | 0.22 | 82 |
| | 20 | 120 | 44 | 40 | 0.14 | 80 |
| 5 %, rises | 5 / 10 / 20 | 1 718 / 410 / 65 | 41 / 32 / 35 | 44 / 49 / 49 | 0.18 / 0.24 / 0.25 | 65 / 77 / 83 |
| 5 %, falls | 5 / 10 / 20 | 1 902 / 388 / 55 | 39 / 37 / 55 | 44 / 43 / 29 | 0.19 / 0.20 / 0.09 | 63 / 71 / 76 |
| 2.5 %, both | 2.5 / 5 / 10 / 20 | 20 417 / 5 171 / 1 043 / 147 | 39 / 33 / 33 / 41 | 47 / 48 / 48 / 42 | 0.21 / 0.23 / 0.23 / 0.19 | 62 / 76 / 80 / 81 |

A walk of the stick's own steps with random signs, the same half, the same 60 s, the same ticks (the verifier's count, 4 draws a stick):

| way left at 5 % / 10 % / 20 % | tape, median | walk of the same steps | tape p90 | walk p90 |
|---|---|---|---|---|
| best print of each ms | 0.18 / 0.21 / 0.15 | 0.39 / 0.36 / 0.31 | 1.29 / 1.10 / 0.72 | 1.95 / 1.64 / 1.34 |
| last print of the stick's own side | 0.14 / 0.20 / 0.17 | 0.29 / 0.29 / 0.27 | 1.22 / 1.09 / 0.74 | 1.82 / 1.45 / 1.25 |

After a new extreme the stick goes on about half as far as a walk of its own steps (0.18 of the way against 0.39 at 5 %); on these days nothing in the way left looks like inertia, the price comes back more often than by chance. Not to be read from it: that the end can be told from inside, that an entry at a new extreme earns, that long ways are gone (at 5 - 10 % one stick in ten goes on by more than its whole way again), that inertia dies with the level (the medians are flat from 6 to 15 %). Of the way left at `ext` 14.5 % was over before T + 4 ms.

### The live rule's moment (a return of 2 %, main list, 3 557 sticks)

`left`: median 0.01, p75 0.27, p90 0.77; nothing beyond the extreme at all (`last`) 48 %, rises 50 %, falls 46 %. No pass 56 % (walk 63 %).

### The way back: an entry at the true end against one at the live rule's extreme

A stop is a quarter of the way. «Stopped»: the price went a stop beyond the entry inside the window.

| entry | within | n | back, median % (stops) | back before a stop, median % (stops) | stopped, % |
|---|---|---|---|---|---|
| true end | 10 s | 3 557 | 4.8 (2.7) | 4.8 (2.7) | 9 |
| | 60 s | | 5.9 (3.3) | 5.8 (3.2) | 19 |
| | 10 min | | 7.7 (4.0) | 7.0 (3.7) | 38 |
| live extreme, filled | 10 s | 1 566 | 2.9 (1.9) | 2.2 (1.3) | 54 |
| | 60 s | | 3.9 (2.5) | 2.5 (1.6) | 68 |
| | 10 min | | 5.7 (3.6) | 2.7 (1.7) | 79 |

### Our lots of cell 1504 (mended exits, 406 a grid, 4 grids, +215 R a grid)

Farthest price against before the exit (МПУ), in stops: under 0.25 — 81 lots, +2.06 R a lot; 0.25 - 1 — 142, +1.64 R; 1 and more — 184, -1.00 R. No lot has none at all. In shares of the way: median 0.21, p75 0.29, p90 0.41. Stopped within 1 s: 110 a grid, -95 R. Filled inside the stick 310 a grid (+0.53 R a lot), after its end 96 (+0.52 R).

## Step 1: the eight marks, blind to money

Larger = nearer to the end by the thesis, so the thesis wants a negative correlation with `stop first`. Main list, both sides.

| test | n passed | rho (band of blocks) | Holm p: all / 1 Oct - 8 Nov / 9 Nov - 18 Dec | lowest fifth over all: halves | word |
|---|---|---|---|---|---|
| `dear` at `ext` | 5 857 | -0.068 (-0.098 .. -0.042) | 0.002 / 0.014 / 0.006 | 1.10 / 1.11 | seen, too weak to act |
| `dry` at `ext` | 4 108 | +0.006 (-0.025 .. +0.035) | 1.0 / 1.0 / 0.68 | 1.00 / 1.00 | nothing |
| `dear` at `bounce` 1 % | 1 988 | -0.063 (-0.111 .. -0.020) | 0.012 / 0.20 / 0.27 | 1.17 / 1.14 | not confirmed by halves |
| `answer` at `bounce` 1 % | 1 577 | -0.010 (-0.056 .. +0.036) | 1.0 / 1.0 / 0.66 | 0.92 / 1.03 | nothing |

`dear` at `ext`: share of `stop first` by fifth 50.3 / 45.1 / 47.5 / 45.5 / 39.5 % against 45.6 %; without the block of 3 December -0.074 (-0.098 .. -0.046); rises / falls -0.070 / -0.068, but by halves -0.02 and -0.11 (rises), -0.11 and -0.03 (falls); on the 2.5 % list -0.05, same sign in both halves.

Labels, no word: `climax` has the opposite sign at `ext`; inside the age of the stick nothing is left of it (+0.003, the verifier's count). `pause` at `bounce` 2 % has the opposite sign too: the longest pauses are stopped first 1.45 times as often as all, 1.23 [0.96, 1.48] without the block of 3 December (the verifier's count); a row, the same side as H-529's `pace`, the same days. A low fifth at 1.3 or more with 30 lots or more appears only for `slow` at `bounce` 2 %, in one half (1.31).

Baselines. `since`: the youngest fifth is stopped first 1.21 times as often; 22 - 24 % of it stands a quarter beyond already at the fill print, without those 1.03 - 1.07 (the verifier's count): it is the flight of the order. Coverage: `dear`, `climax`, `bound` about 100 %; `pause`, `slow`, `dry` 58 - 61 % (sticks under 10 ms have none); `answer` at `ext` 34 %; `own size` 63 %. Fifths by month, leave-top-5-coins, pass shares: `stick-end/stick-end-marks.tsv`, `stick-end-fifths.tsv`.

## The age of the stick on our lots (rows, counted as one try)

Age = from the stick's start to the first print at the price our order rests at. «At once» = filled within 4 ms of the order's arrival. Band: 95 %, 3-day blocks. Full split by long / short × at once: `stick-end/stick-end-lots.tsv`.

| fifth by age, ms | lots a grid | at once, % | stopped within 1 s, % | stopped, % | R a lot (band) | long / short | R a lot: at once / later |
|---|---|---|---|---|---|---|---|
| 1: 0 - 4 | 76 | 55 | 29 | 44 | +0.59 (0.18 .. 1.00) | +1.10 / +0.22 | +0.72 / +0.43 |
| 2: 5 - 14 | 86 | 56 | 24 | 41 | +0.56 (0.32 .. 0.85) | +0.66 / +0.51 | +0.88 / +0.15 |
| 3: 15 - 39 | 82 | 66 | 24 | 37 | +0.72 (0.32 .. 1.04) | +1.18 / +0.53 | +0.86 / +0.44 |
| 4: 42 - 550 | 81 | 39 | 29 | 49 | +0.58 (0.23 .. 0.95) | +0.42 / +0.69 | +1.12 / +0.24 |
| 5: 564 - 11 243 | 81 | 10 | 30 | 57 | +0.21 (0.00 .. 0.46) | +0.57 / -0.10 | +0.41 / +0.18 |
| all | 406 | 45 | 27 | 45 | +0.53 (0.37 .. 0.70) | +0.76 / +0.39 | +0.86 / +0.26 |

**How the two go together.** The «young are stopped first» row of step 1 does not appear on our lots: the youngest fifth is stopped as often as all (44 % against 45 %) and earns as much (+0.59 against +0.53). The row of step 1 is mostly the flight of the order: 22 - 24 % of the youngest passed stand a quarter beyond already at the print that fills, and a post-only order is refused there, so our lots do not show it. Young and at-once overlap but are not the same: at once is 55 - 66 % of the three youngest fifths and 10 % of the oldest, and inside every fifth the mean at once is above the mean later (the band is off zero in fifth 2 only, the verifier's count), so the age does not explain H-531's row. The oldest fifth (over half a second to the extreme) is the weakest, mostly its short side and mostly filled later.

## Checks

- Hand tapes: 10 tests in `stickend/tests.rs`, among them: a mark at T does not change when the prints after T are cut off.
- Five sticks re-read from the raw prints by a separate awk with the same rule (reach, far, its time, end, why): all equal; it checks the code, not the rule. POWERUSDT short (a rise) 11 Dec 10:25:24 UTC and 7 Dec 01:23:03 UTC, UAIUSDT fall, BTWUSDT rise, PORTALUSDT fall.
- Every blow of both lists has its stick (3 620, 20 417, 3 639); 1 / 4 / 2 run into the end of the stored tape.
- The gate of step 2 (stored exits of cell 1504) was not run: step 2 is shut.

## Not checked

- Marks and moments were not re-read by hand beside the tape, only the sticks' frame.
- How the orders of prints inside one millisecond bear on `dear`, `climax` and the fill print.
- The walk's numbers are the continuous ones; no walk with this tape's steps and sweeps was run.
- Lots: the join to their order is by coin, side, price and time (no lot without one); R = net over stop distance, not the run's own R.
- No money of any mark; no new days.

## Where next

1. `dear` sets a size, not a refusal: its top fifth is stopped first 42 % against 49 %.
2. `pause` at the 2 % bounce, an order's life in the stick's own pace, on new days. The oldest age fifth is weak in the first half only (+0.15 against +0.72, then +0.34 against +0.43) and mostly because it fills late: no candidate by itself.
3. The stored books could say who takes the push when `dear` is high.

`Wall:` the tape pass 108 s (base 268 s), every table from the path files 39 s; four passes, two of them fixes (the last: 88 s and 37 s).
