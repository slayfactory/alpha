---
id: TK-1129-month-ladder
type: note
---
# One month from a 500 $ deposit: the ladder (H-660, 2.01) - a thought experiment

**From 500 $ a month at the live door gives a half-of-months sum of 250 or 500 $, not 1 000: the strategy's own room ends between 500 and 1 000 $ a month.** Backtest (modelled), 1.02 - 31.12.2026 (seen days), every 30-day window x 4 grids = 1220 (they overlap: about 11 independent months). Base: the stop on the exchange at its level, 4 | 11 ms at 294 prints; 4 | 6 ms beside it (the first live dummies answer 2 - 8 ms). Nothing is chosen for trading. The base is under a critic: one setting, one re-run. **The one caveat: the exchange's delay - at 4 | 6 ms the same ladder reaches 1 000 $.**

## The ladder: the set with the smallest worst-window fall that earned the sum in half of the windows

Cells: set, size | share of windows | fall %: half / worst | R:R. No window of a picked set lost half or all of the deposit.

| month $ | 4 \| 11 ms | 4 \| 6 ms |
|---|---|---|
| 250 | C, order x0.7 \| 53 % \| 4.4 / 8.2 \| 1.63 | C, x0.7 \| 75 % \| 3.3 / 5.7 \| 1.80 |
| 500 | C, compound 1.5 \| 52 % \| 11.9 / 16.4 \| 1.32 (x1.5 fixed: 50 %, 8.3 / 17.8, 1.55) | C, x1 \| 63 % \| 4.5 / 8.1 \| 1.80 |
| 1 000 | **none**; most: C x3 37 %, 17.0 / 43.9, 1.27 (C compound 1.5: 36 %, 11.9 / 16.4) | C, compound 1.5 \| 52 % \| 9.1 / 14.6 \| 1.33 |
| 2 500 | **none**; C x4 0.1 % (one window), 23 / 66, halved 1.4 % | **none**; C x4 22 %, 16 / 39, 1.26 |
| 5 000 - 15 000 | **0 of 1220** | **0 of 1220** |

## One month, 4 | 11 ms ($ of the month; all rows of both waits: `month-ladder/rows.tsv`)

Compound L: order = L x equity / 500 x the row's own; full compounding = L 1. Fall of the closed equity from its peak.

| set, size | worst / 10 % / half / 90 % / best | fall %: half / worst | R:R | halved % |
|---|---|---|---|---|
| v4 fixed 500 $ | -19 / 66 / 254 / 612 / 745 | 5.8 / 11.3 | 1.70 | 0 |
| v4 compound 1 | -20 / 64 / 282 / 843 / 1128 | 7.9 / 11.4 | 1.59 | 0 |
| v4 compound 1.5 | -38 / 74 / 368 / 1135 / 1474 | 11.6 / 16.8 | 1.48 | 0 |
| v4 compound 2 | -57 / 68 / 421 / 1265 / 1638 | 15.3 / 22.0 | 1.40 | 0 |
| v4 compound 3 | -99 / 24 / 510 / 1322 / 1745 | 21.1 / 32.2 | 1.33 | 0 |
| v4 compound 5 | -171 / 0 / 534 / 1358 / 1769 | 25.7 / 45.7 | 1.31 | 0 |
| v4 compound 10 | -241 / -9 / 537 / 1366 / 1769 | 28.1 / 67.6 | 1.30 | 7.7 |
| C fixed 500 $ | -31 / 79 / 382 / 1320 / 1552 | 5.8 / 11.6 | 1.62 | 0 |
| C compound 1 | -31 / 77 / 460 / 1897 / 2314 | 7.8 / 11.4 | 1.43 | 0 |
| C compound 1.5 | -48 / 84 / 538 / 1938 / 2302 | 11.9 / 16.4 | 1.32 | 0 |
| C compound 2 | -67 / 73 / 555 / 1928 / 2321 | 16.0 / 22.0 | 1.24 | 0 |
| C compound 3 | -124 / 21 / 511 / 1921 / 2352 | 22.6 / 34.7 | 1.14 | 0 |
| C compound 5 | -221 / -90 / 460 / 1901 / 2357 | 31.8 / 56.5 | 1.06 | 0.5 |
| C compound 10 | -374 / -242 / 431 / 1904 / 2357 | 38.3 / 81.0 | 1.04 | 22 |

- **Where it was lost:** halved windows start Aug - Oct (v4 L10: 84 of 94; C L10: 236 of 267). Worst window: v4 from 28.10, C from 3.09.
- **Liquidation** (margin 2.5 %, a guess; closed equity only): 0 windows. **Every open lot failing to a 10 % spare stop at once** would halve v4 L10 in 19 % of windows (liquidate 3 %), C L10 in 32 % (5.8 %), C L5 in 4 %; up to compound 3: none.

## Where the room ends, and why

- **Signals:** a month sends 191 lots (v4) or 388 (C) a grid; the half month of a 500 $ order is 254 | 382 $.
- **Fills:** the prints that reached the level held the whole order in 80 % of version 4's lots at x1, 69 % at x2, 59 % at x4; of the $ asked 100 / 88 / 76 % fill.
- **Book:** the year on one deposit at a fixed size, x0.7 / 1 / 2 / 3 / 4: v4 2 037 / 2 903 / 4 511 / 5 481 / 6 055 $, C 4 119 / 5 878 / 8 576 / 8 805 / 8 674. Four times the order earns x2.1; C stops growing at x3 while its fall goes on.
- **Data end at x4 (2 000 $ an order):** no walk is stored above it; orders above stay at x4 (compound 5 and 10: 66 - 82 % of lots). **The 3 - 5 % sticks have no stored walk at all: their orders are never grown** (they shrink when the equity does).
- The older curve of version 4 (`../TK-1125/size-plan.md`, other exits, to 10 000 $): the total tops at x3.45 near a 5 000 $ deposit, then falls. So version 4's ceiling is about 550 $ a month as stored, about 900 $ by that curve (model).
## Above it (near the frame; a ceiling in $ a month, cost, what to measure first)

- **The same sticks on OKX, orders 60 ms late (B-373):** ceiling not counted (guess: under version 4's own 250 $). Cost: a second account and connector. First: version 4's lots on OKX's tape; only the book is known (median 1 612 $ at the limit, H-515, 4 days).
- **3 - 5 % sticks:** already in C: +128 $ in the half month (measured, backtest). First: the book's walk for a larger stick order.
- **Several accounts:** +0 $, one book. **Lower fee tier:** at most 40 $ (v4) | 90 $ (C) even at zero fees (116 | 256 thousand $ traded a month); the first tier needs 60 - 130x that volume (guess).
- **H-656 pumps, H-657 long sell-offs, H-659 the end of a market storm:** postponed or new, not counted, no $ claimed.
- **A larger share of the queue:** x2 the order +137 $ in the half month, x4 +262 $, worst fall 11 -> 22 -> 51 % (v4, modelled). First: the live share of the prints our real orders get.

How: `DOOR=4,11,294 NAMES=stop,stop6 tools/p42/tk1129/month-ladder.sh lots | month` (`xdoor money`, `anchor`, `month`, `looks/src/bin/xdoor/month.rs`); the year of the row's own size repeats `stop-further.md` to 1 $ (2 904 | 5 879 | 5 039 | 9 096). The taken lots are the 500 $ deposit's whatever the size; fixed sizes x0.7 - x4 are added to the asked ones.
