# TK-1125 / H-532: where the stick ends (PS-1540, a look on seen days)

Owner: «как взять палку ближе к ее концу, иссяканию ее инерции» · «надо как то придумать чтобы не втыкаться посередине палки если она еще летит».

**Result.** No mark known inside the stick separates the last extreme well enough to act: the bar was 1.4 times the share of `stop first` in the worst fifth, the best of the eight marks gives 1.09. **Step 2 (paper entry) was not run.** One mark is seen and too weak: `dear`. On these days, 1 Oct - 18 Dec 2026, a look.

Code `src/wickentry/stickend/` (`alpha-wickentry stick-end paths / read / dump`), glue `tools/p42/tk1125/stick-end.sh`, tables `kb/task/TK-1125/stick-end/*.tsv`, on srv `/data/tk1125/stick-end/`. Numbers: measured at `2969cce58`.

## Object, and the choices the page left open

3 620 blows of 5 % (main), 20 417 of 2.5 % (beside), LYNUSDT out; 3 639 blows of cell 1504 for our lots.

- Start in time: the last print before the blow print that stood under a tenth of the threshold beyond the reference price.
- End, once the threshold is reached: the first millisecond whose **last** print stands back by half of the way, or 60 s without a new extreme. `pass` reads the return the same way.
  A single print is not a return: inside a sweep prints stand far behind it (POWERUSDT 11 Dec 10:25:24 UTC: a print at 0.1648 in a millisecond that ends at 0.1750, 0.1799 three ms later). The first run read single prints; it cut sticks short and gave 1.39 / 1.35 for the age row below instead of 1.25 / 1.27. No test changed its side of the bar.
- A return of 1 % / 2 % (the moments `bounce`) is any print, % of the running extreme, as the live rule's bounce.
- `stop first` / `back first`: 60 s from the fill print. `share of stop first` is over all the passed, `neither` included.
- Rank correlation: ranks inside a level of the way, held fixed in the 4 000 draws (seed 1); the wider of the two bands (3-day blocks, coin-days) gives p.
- `bound`: the exchange's `marketTakeBound` of today's list, measured from the reference price (no mark price of the second), so it is not the bound of those days.

## Step 0: the ceiling

### The inertia table (first row)

Way still to go after a new extreme, as a share of the way. The walk without inertia: under 0.1 in 17 %, over 0.25 in 64 %, median 0.41.

![median left by level](stick-end/inertia.svg)

| list, side | level % | n | left under 0.1, % | over 0.25, % | median left | passed, % |
|---|---|---|---|---|---|---|
| 5 %, both | 5 | 3 620 | 47 | 37 | 0.12 | 53 |
| | 6 | 2 245 | 43 | 40 | 0.15 | 59 |
| | 8 | 1 124 | 40 | 44 | 0.18 | 66 |
| | 10 | 654 | 37 | 43 | 0.19 | 69 |
| | 15 | 211 | 36 | 42 | 0.18 | 80 |
| | 20 | 88 | 47 | 39 | 0.14 | 78 |
| 5 %, rises | 5 / 10 / 20 | 1 718 / 350 / 52 | 49 / 36 / 39 | 36 / 46 / 46 | 0.11 / 0.21 / 0.23 | 54 / 72 / 83 |
| 5 %, falls | 5 / 10 / 20 | 1 902 / 304 / 36 | 46 / 39 / 58 | 37 / 40 / 28 | 0.13 / 0.17 / 0.09 | 53 / 65 / 72 |
| 2.5 %, both | 2.5 / 5 / 10 / 20 | 20 417 / 4 363 / 817 / 105 | 45 / 37 / 36 / 41 | 41 / 45 / 44 / 44 | 0.15 / 0.20 / 0.19 / 0.22 | 53 / 70 / 76 / 78 |

The way left is shorter than the walk's at **every** level, so there is no level where «longer» turns into «shorter». A row, no word: the walk has no steps and no sweeps, and an extreme here is the one of a whole millisecond.

### The live rule's moment (a return of 2 %, main list, 3 557 sticks)

`left`: median 0, p75 0.12, p90 0.52; nothing beyond the extreme at all (`last`) 59 %, rises 61 %, falls 57 %. No pass 66 % (walk 63 %).

### The way back: an entry at the true end against one at the live rule's extreme

A stop is a quarter of the way. «Stopped»: the price went a stop beyond the entry inside the window.

| entry | within | n | back, median % (stops) | back before a stop, median % (stops) | stopped, % |
|---|---|---|---|---|---|
| true end | 10 s | 3 557 | 4.9 (2.9) | 4.8 (2.9) | 16 |
| | 60 s | | 5.7 (3.4) | 5.6 (3.3) | 27 |
| | 10 min | | 7.4 (4.0) | 6.5 (3.6) | 45 |
| live extreme, filled | 10 s | 1 202 | 2.5 (1.6) | 1.9 (1.1) | 53 |
| | 60 s | | 3.6 (2.3) | 2.3 (1.4) | 67 |
| | 10 min | | 5.5 (3.3) | 2.4 (1.5) | 79 |

### Our lots of cell 1504 (mended exits, 406 a grid, 4 grids, +215 R a grid)

Farthest price against before the exit (МПУ), in stops: under 0.25 — 81 lots, +2.06 R a lot; 0.25 - 1 — 142, +1.64 R; 1 and more — 184, -1.00 R. No lot has none at all. In shares of the way: median 0.21, p75 0.29, p90 0.41. Stopped within 1 s: 110 a grid, -95 R. Filled inside the stick 158 a grid (+0.34 R a lot), after the stick's end 249 (+0.65 R): most fills are a later return to the price.

## Step 1: the eight marks, blind to money

Larger = nearer to the end by the thesis, so the thesis wants a negative correlation with `stop first`. Main list, both sides.

| test | n passed | rho (band of blocks) | Holm p: all / 1 Oct - 8 Nov / 9 Nov - 18 Dec | lowest fifth over all: halves | word |
|---|---|---|---|---|---|
| `dear` at `ext` | 4 683 | -0.078 (-0.112 .. -0.045) | 0.002 / 0.058 / 0.004 | 1.06 / 1.08 | seen, too weak to act |
| `dry` at `ext` | 3 473 | -0.006 (-0.046 .. +0.029) | 0.77 / 1.0 / 0.94 | 1.04 / 1.05 | nothing |
| `dear` at `bounce` 1 % | 1 621 | -0.058 (-0.102 .. -0.018) | 0.036 / 0.33 / 0.34 | 1.12 / 1.13 | not confirmed by halves |
| `answer` at `bounce` 1 % | 1 321 | -0.025 (-0.072 .. +0.026) | 0.74 / 1.0 / 0.35 | 0.92 / 1.04 | nothing |

`dear` at `ext`: share of `stop first` by fifth 52.7 / 50.5 / 50.8 / 46.9 / 41.8 % against 48.5 %; without the block of 3 December -0.077 (-0.104 .. -0.046); rises / falls -0.079 / -0.080, but by halves -0.03 and -0.11 (rises), -0.12 and -0.04 (falls); on the 2.5 % list -0.05, same sign in both halves.

Labels, no word: `climax` has the opposite sign at `ext` (+0.070, +0.033 .. +0.111: a big print at the end means the push goes on). Low fifth at 1.3 or more with 30 lots or more appears only at `bounce` 2 % (`slow`, `own size`), each in one half. Baselines: `since` at `ext`, the youngest fifth is stopped first 60.6 % against 48.5 % (1.25 / 1.27 by halves). Coverage: `dear`, `climax`, `bound` about 100 %; `pause`, `slow`, `dry` 57 - 63 % (sticks under 10 ms have none); `answer` at `ext` 33 %; `own size` 62 %. Fifths by month, leave-top-5-coins, pass shares: `stick-end/stick-end-marks.tsv`, `stick-end-fifths.tsv`.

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

**How the two go together.** The «young are stopped first» row of step 1 does not appear on our lots: the youngest fifth is stopped as often as all (44 % against 45 %) and earns as much (+0.59 against +0.53). The objects differ: step 1 is a paper limit at the first extreme of a level, no return waited for; our order goes out after a 2 % return and fills on the way back. Young and at-once overlap but are not the same: at once is 55 - 66 % of the three youngest fifths and 10 % of the oldest, and inside every fifth at once earns more than later, so the age does not explain H-531's row. What the age does show: the oldest fifth (over half a second to the extreme) is the weakest, mostly its short side and mostly filled later.

## Checks

- Hand tapes: 8 tests in `stickend/tests.rs`, among them: a mark at T does not change when the prints after T are cut off.
- Five sticks re-read from the raw prints by a separate awk (reach, far, its time, end, why): all equal. POWERUSDT short (a rise) 11 Dec 10:25:24 UTC and 7 Dec 01:23:03 UTC, UAIUSDT fall, BTWUSDT rise, PORTALUSDT fall.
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
2. The stick older than half a second at its extreme: our weakest fifth, a candidate row for new days (+0.21 against +0.53 R a lot).
3. The stored books could say who takes the push when `dear` is high.

`Wall:` the tape pass 108 s (base 268 s), every table from the path files 39 s; three passes, one a fix.
