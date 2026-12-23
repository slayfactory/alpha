# TK-1125: the money of the blow beside the book (PS-1511 part A, H-505)

Owner: «возможно это работает алгос и нужно что то поискать в стакане» · «пока продолжай покать перекапывать».

## Blind counts (committed before R was joined; no R, no $ of a lot, no win or loss read)
Base (cell 1700 of the re-check map = cell 1504), seen days 1 Oct - 18 Dec 2026, four grids: 5 271 lots (1 318 a grid), 1 344 distinct blows.
Full table: `blow-money/blind-wide.tsv`. Stored prints and books only; no engine run.

| | every | fine step | long | short |
|---|---|---|---|---|
| lots a grid | 1317.75 | 411 | 662 | 655.75 |
| share of lots without F | 0 | 0 | 0 | 0 |
| share without D | 0.0087 | 0.0043 | 0.0079 | 0.0095 |
| share without W | 0.0173 | 0.0103 | 0.0177 | 0.0168 |
| median F / D / W (log10 $) | 5.31 / 4.67 / 5.28 | 5.62 / 4.99 / 5.58 | 5.35 / 4.69 / 5.30 | 5.29 / 4.63 / 5.27 |
| deep books: share F < W / F > 3 W | 0.23 / 0.006 | 0.21 / 0.005 | 0.28 / 0.006 | 0.20 / 0.005 |
| thin books: share F < W / F > 3 W | 0.38 / 0.030 | 0.32 / 0.019 | 0.41 / 0.026 | 0.36 / 0.035 |
| correlation F~D / F~W | 0.87 / 0.96 | 0.76 / 0.94 | 0.86 / 0.95 | 0.87 / 0.97 |
| correlation F~V / F~way | 0.49 / 0.10 | 0.35 / 0.10 | 0.46 / 0.19 | 0.51 / 0.05 |

- All unknown shares are under the 15 % limit. No lot has `E` printed after its order or after its bounce: F is known at the send.
- 162 of 1 331 blows with a book end over 10 % from the best price (W takes the 10 % band there).
- **F by a second path:** 20 blows (every 67th) from the exchange's public daily aggTrades files, exact decimals: own $, other $, print count and the time of `E` equal on 20 of 20 (`blow-money/check.tsv`).

Reproduce: `tools/p42/tk1125/blow_money.sh` (srv).
