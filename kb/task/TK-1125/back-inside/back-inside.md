# H-516: back under the extreme or beyond it, what is left from there (PS-1528, a look, no word)

Tables: `backinside-states.tsv`, `backinside-reading.tsv`, `backinside-gate.tsv`, `backinside-hand.txt` in this directory; reader `alpha-wickentry book backinside` (`src/wickentry/book/backinside.rs`), run `tools/p42/tk1125/backinside.sh`, srv `/data/tk1125/backinside/`.

## Gate
- The held end recomputed from the tape (the exit's side print at the stored exit time, 2 ticks against, fees 1.4 + 3.5 bps) gives the stored net of **every one of 1 317.75 lots a grid: 0 differ**. The left end is priced by the same function.
- Look-ahead: over 30 127 open lot-moments the state's print is at least 1 ms before the close, the left print at or after close + 4 ms. Unit tests in `book/tests.rs`.
- By hand, one lot a state at the 4th bar (`backinside-hand.txt`, 1000000BOBUSDT): state, left print and price, left R, held R and seconds agree by arithmetic from the printed prints. МПП / МПУ are over all prints up to the exit; the dump shows only those near the left and the exit prints.

## Reading, by the rule fixed in the page
**No state loses by holding with its band wholly below zero at three neighbouring moments** (`backinside-reading.tsv`: no, no, no). No direction, nothing is built. No cut apart has such a run either.

Plain facts beside it, no word:
- Back inside the extreme, holding **gains** over leaving: +0.09 to +0.22 R, band above zero at all nine moments (long more than short). With the held end at the stored book's price it is +0.06 to +0.13 R and the lower end of the band is -0.03 to +0.04.
- Beyond the extreme, what is left there is negative (-0.16 to -0.68 R). Beyond by less than half of the stop, holding still gains over leaving: +0.08 to +0.43 R, band above zero at six of nine moments (bars 1, 4, 6, 8, 12, 20). Beyond by more (7 - 55 lots a grid) the two are not told apart: under 0.24 - 0.52 R not excluded. No state asks to leave: the state is the price.
- "With the book's held end" prices only the held exit by the book, the left one by the tape: it leans against holding.

## back inside the extreme
Mean R; held - left = tape at both ends, band the wider of 3-day blocks and coin-days.

| bar (0.25 s) | lots a grid | closed before | left | held | held - left [95 %] | 2.8 SE | with the book's held end | МПП / МПУ after | seconds still held | long | short |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 761 | 238 | +0.60 | +0.78 | +0.19 [+0.07 .. +0.30] | 0.16 | +0.09 [-0.03 .. +0.20] | +1.37 / -1.06 | 8.3 | +0.24 (384) | +0.13 (376) |
| 2 | 756 | 306 | +0.74 | +0.95 | +0.21 [+0.09 .. +0.33] | 0.17 | +0.12 [-0.00 .. +0.24] | +1.32 / -1.06 | 8.6 | +0.26 (379) | +0.17 (377) |
| 3 | 734 | 352 | +0.81 | +1.03 | +0.21 [+0.09 .. +0.34] | 0.17 | +0.13 [+0.00 .. +0.25] | +1.31 / -1.05 | 8.6 | +0.26 (374) | +0.17 (361) |
| 4 | 710 | 387 | +0.88 | +1.09 | +0.21 [+0.09 .. +0.33] | 0.17 | +0.13 [+0.02 .. +0.24] | +1.27 / -1.02 | 8.6 | +0.27 (358) | +0.15 (352) |
| 6 | 697 | 446 | +0.96 | +1.16 | +0.20 [+0.11 .. +0.31] | 0.14 | +0.13 [+0.03 .. +0.22] | +1.22 / -0.96 | 8.3 | +0.27 (353) | +0.14 (344) |
| 8 | 685 | 475 | +1.04 | +1.20 | +0.16 [+0.06 .. +0.26] | 0.15 | +0.08 [-0.02 .. +0.18] | +1.13 / -0.94 | 7.9 | +0.21 (347) | +0.11 (338) |
| 12 | 658 | 536 | +1.16 | +1.31 | +0.15 [+0.06 .. +0.24] | 0.13 | +0.08 [-0.01 .. +0.18] | +1.02 / -0.82 | 7.3 | +0.22 (337) | +0.08 (320) |
| 20 | 604 | 630 | +1.33 | +1.43 | +0.10 [+0.02 .. +0.19] | 0.12 | +0.06 [-0.03 .. +0.15] | +0.80 / -0.63 | 6.1 | +0.14 (303) | +0.07 (301) |
| 40 | 328 | 958 | +1.36 | +1.44 | +0.09 [+0.01 .. +0.17] | 0.12 | +0.06 [-0.02 .. +0.14] | +0.51 / -0.35 | 4.1 | +0.04 (155) | +0.13 (174) |

## beyond it by less than half of the stop
Mean R; held - left = tape at both ends, band the wider of 3-day blocks and coin-days.

| bar (0.25 s) | lots a grid | closed before | left | held | held - left [95 %] | 2.8 SE | with the book's held end | МПП / МПУ after | seconds still held | long | short |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 263 | 238 | -0.16 | +0.15 | +0.31 [+0.11 .. +0.53] | 0.30 | +0.21 [+0.01 .. +0.43] | +1.40 / -0.78 | 6.2 | +0.30 (138) | +0.31 (126) |
| 2 | 210 | 306 | -0.17 | -0.09 | +0.08 [-0.09 .. +0.26] | 0.25 | -0.00 [-0.18 .. +0.18] | +1.21 / -0.84 | 6.2 | +0.19 (107) | -0.03 (103) |
| 3 | 192 | 352 | -0.21 | -0.12 | +0.09 [-0.07 .. +0.26] | 0.23 | +0.02 [-0.15 .. +0.20] | +1.16 / -0.74 | 6.1 | +0.25 (90) | -0.04 (103) |
| 4 | 174 | 387 | -0.22 | -0.02 | +0.19 [+0.01 .. +0.39] | 0.28 | +0.12 [-0.07 .. +0.33] | +1.21 / -0.71 | 6.5 | +0.26 (85) | +0.13 (88) |
| 6 | 136 | 446 | -0.24 | -0.02 | +0.22 [+0.03 .. +0.46] | 0.31 | +0.16 [-0.05 .. +0.41] | +1.10 / -0.63 | 7.3 | +0.26 (60) | +0.19 (75) |
| 8 | 123 | 475 | -0.25 | +0.06 | +0.31 [+0.06 .. +0.66] | 0.42 | +0.27 [-0.01 .. +0.63] | +1.13 / -0.55 | 7.5 | +0.51 (54) | +0.17 (70) |
| 12 | 91 | 536 | -0.27 | +0.16 | +0.43 [+0.21 .. +0.73] | 0.38 | +0.39 [+0.16 .. +0.69] | +1.16 / -0.45 | 8.1 | +0.46 (36) | +0.41 (55) |
| 20 | 70 | 630 | -0.28 | -0.05 | +0.22 [+0.00 .. +0.49] | 0.35 | +0.21 [-0.02 .. +0.49] | +0.87 / -0.48 | 6.4 | +0.17 (27) | +0.26 (43) |
| 40 | 24 | 958 | -0.24 | -0.10 | +0.14 [-0.04 .. +0.37] | 0.30 | +0.13 [-0.06 .. +0.36] | +0.56 / -0.22 | 4.1 | +0.36 (8) | +0.02 (16) |

## beyond it by more
Mean R; held - left = tape at both ends, band the wider of 3-day blocks and coin-days.

| bar (0.25 s) | lots a grid | closed before | left | held | held - left [95 %] | 2.8 SE | with the book's held end | МПП / МПУ after | seconds still held | long | short |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 55 | 238 | -0.31 | -0.13 | +0.18 [-0.05 .. +0.45] | 0.36 | -0.20 [-0.49 .. +0.23] | +1.05 / -0.62 | 2.9 | +0.37 (25) | +0.03 (30) |
| 2 | 46 | 306 | -0.65 | -0.74 | -0.09 [-0.28 .. +0.16] | 0.32 | -0.18 [-0.39 .. +0.07] | +0.84 / -0.49 | 1.7 | -0.04 (22) | -0.13 (24) |
| 3 | 39 | 352 | -0.61 | -0.61 | +0.00 [-0.25 .. +0.26] | 0.37 | -0.06 [-0.33 .. +0.20] | +0.58 / -0.42 | 2.8 | -0.05 (21) | +0.07 (18) |
| 4 | 47 | 387 | -0.64 | -0.74 | -0.10 [-0.25 .. +0.08] | 0.24 | -0.24 [-0.44 .. -0.03] | +0.54 / -0.53 | 2.9 | -0.14 (20) | -0.08 (27) |
| 6 | 38 | 446 | -0.66 | -0.44 | +0.22 [-0.09 .. +0.57] | 0.47 | +0.16 [-0.16 .. +0.50] | +0.94 / -0.40 | 3.8 | +0.32 (18) | +0.14 (21) |
| 8 | 35 | 475 | -0.66 | -0.42 | +0.24 [-0.08 .. +0.53] | 0.43 | +0.21 [-0.13 .. +0.50] | +0.72 / -0.30 | 3.6 | +0.65 (16) | -0.10 (19) |
| 12 | 33 | 536 | -0.68 | -0.55 | +0.13 [-0.25 .. +0.49] | 0.52 | +0.11 [-0.27 .. +0.48] | +0.80 / -0.44 | 3.4 | -0.10 (12) | +0.26 (21) |
| 20 | 14 | 630 | -0.40 | -0.31 | +0.10 [-0.15 .. +0.51] | 0.48 | +0.07 [-0.23 .. +0.49] | +0.49 / -0.24 | 5.7 | +0.27 (8) | -0.09 (7) |
| 40 | 7 | 958 | -0.59 | -0.29 | +0.30 [-0.31 .. +1.72] | 1.55 | +0.30 [-0.30 .. +1.71] | +0.91 / -0.30 | 8.0 | +1.73 (2) | -0.27 (5) |

## Apart: held - left, R (lots a grid)
| cut | state | bar 1 | bar 4 | bar 12 | bar 40 |
|---|---|---|---|---|---|
| fine step | inside | +0.35 (262) | +0.33 (249) | +0.24 (226) | +0.06 (129) |
| fine step | beyond < half | +0.42 (65) | +0.14 (44) | +0.87 (25) | +0.15 (5) |
| fine step | beyond > half | -0.16 (9) | +0.07 (12) | +0.38 (10) | - (0) |
| wild minute (3 %+) | inside | +0.28 (190) | +0.35 (165) | +0.23 (155) | +0.09 (46) |
| wild minute (3 %+) | beyond < half | +0.53 (47) | +0.04 (36) | +0.32 (10) | -0.03 (1) |
| wild minute (3 %+) | beyond > half | +0.00 (11) | -0.36 (7) | -0.15 (9) | -0.18 (1) |
| the others | inside | +0.15 (571) | +0.17 (545) | +0.13 (503) | +0.09 (282) |
| the others | beyond < half | +0.26 (216) | +0.23 (138) | +0.45 (81) | +0.15 (23) |
| the others | beyond > half | +0.22 (44) | -0.06 (40) | +0.24 (24) | +0.38 (6) |
| without the best coin | inside | +0.15 (724) | +0.19 (685) | +0.13 (644) | +0.07 (315) |
| without the best coin | beyond < half | +0.25 (258) | +0.13 (168) | +0.37 (85) | +0.05 (23) |
| without the best coin | beyond > half | +0.12 (54) | -0.07 (41) | +0.06 (32) | -0.26 (5) |

Cells with the band wholly below zero anywhere: short «beyond > half» bar 40 (5 lots), wild «beyond < half» bar 6 (23), wild «beyond > half» bars 4, 20, 40 (7, 2, 1), and the first of them again without the best coin. None is three neighbouring moments.

## Where the code reads the page its own way
1. «The first print of the other side» = the first print a market exit meets (a long sells into the bid, a short buys the ask), priced 2 ticks against with the taker fee, as the engine prices the held end.
2. A lot is open at a close when its stored exit fill is later than the close. A lot whose exit order leaves at that close gives 0.
3. The state is the last print strictly before the close (the engine's bar ends there); at the extreme itself = inside. Half of the stop is of the lot's own `r_pct`.
4. МПП / МПУ after the moment: prints from the close to the stored exit, measured from the price left at, R (0 floor / ceiling).
5. «Without the best coin» = without the coin that pushes the group's sum of held - left the furthest its own way, chosen per state and moment.
6. «Loses by more than its band»: the 95 % band of held - left wholly below zero on all lots, long and short means both below zero.
7. R = $ / 5 at the lot's stored size, four grids / 4; the price step is the engine's `ticks.tsv` of the blow's day.
