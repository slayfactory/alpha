---
id: TK-1129-month-ladder
type: note
---
# One month from a 500 $ deposit: the ladder (H-660, 2.01) - a thought experiment

**Base: `t3/tk1129-maker-exit` @ 12f66436a (the exchange's stop stands at signal + 9 ms, a dead line holds the rest), 4 | 11 ms and 4 | 6 ms at 294 prints.** Its year: 2 855 | 5 826 $ (v4 | C) at 11 ms, 5 038 | 9 095 at 6; the base's own page still says 2 904 | 5 879.
**In half of the months from 500 $: 500 $ at most at 11 ms (5 of 11 months, none September - December), 1 000 $ at 6 ms (6 of 11, one of the last four). 2 500 $ and more: no counted way.** Backtest (modelled), 1.02 - 31.12.2026, seen days, checked by nobody after the repairs. Nothing is chosen for trading.
**Limit of the whole page: an order of x1 is filled whole although the prints did not hold it in 20 % of lots.** If a half | a quarter | a tenth of the prints beyond our price reach us, version 4's year at x1 / x2 / x4 is 1 972 / 2 852 / 3 104 | 1 515 / 1 776 / 1 272 | 789 / 481 / -908 $ (**guess**: the critic's model before the clock's repair; the live share is not counted).
**1 220 windows (30 days x 4 grids) are 11 months:** read «of 11 months», not the share. The year redrawn from 30-day pieces of start days, 90 % band: C x1, 500 $ and more, 45 % [21 .. 66] at 11 ms, 63 % [41 .. 82] at 6 (the critic redrew days: 44 % [17 .. 70] at 11).

## The nine rows: the smallest worst-window fall that earned the sum in half of the windows

Cells: set, size | fall % half / worst | R:R | share of windows [band] | months of 11 (of them September - December). «From»: the smallest deposit (500 - 2 000 $, order = deposit / 500 x the row's) whose half window is the sum.

| month $ | 4 \| 11 ms | 4 \| 6 ms | from deposit |
|---|---|---|---|
| 250 | C x0.7 \| 4.4 / 8.2 \| 1.62 \| 52 % [29 .. 73] \| 5 (0) | C x0.7 \| 3.3 / 5.7 \| 1.80 \| 75 % [56 .. 91] \| 8 (2) | 500 \| 500 $ |
| 500 | C compound 2 \| 13.5 / 22.0 \| 1.33 \| 50 % [28 .. 70] \| 5 (0) | C x1 \| 4.5 / 8.1 \| 1.80 \| 63 % [41 .. 82] \| 7 (1) | 1 500 \| 500 $ |
| 1 000 | **none**; C compound 2: 34 % [14 .. 56], 13.5 / 22.0, 1.33, 3 (0) | C compound 2 \| 10.4 / 16.5 \| 1.45 \| 52 % [32 .. 72] \| 6 (1) | none \| 2 000 $ |
| 2 500 | **no counted way**; best month 1 906 $, best window 2 475 | **no counted way** (C compound 2: 16 %, 2 (0)); best month 2 912 $, window 3 373 | none; storm 18 000 $ (**guess**) |
| 5 000, 7 000, 10 000, 12 500, 15 000 | **no counted way**; 0 windows, best month 1 906 $ | **no counted way**; 0 windows, best month 2 912 $ | none; storm 36, 50, 71, 89, 106 thousand $ (**guess**) |
## One month, 4 | 11 ms ($; every row of both waits: `month-ladder/rows.tsv`, by sum and month: `sums.tsv`)

Compound L: order = L x equity / 500 x the row's own (L 1 = full compounding). Fall of the closed equity from its peak.

| set, size | worst / 10 % / half / 90 % / best | fall %: half / worst | R:R | halved % |
|---|---|---|---|---|
| v4 fixed 500 $ | -17 / 68 / 247 / 581 / 790 | 6.0 / 13.7 | 1.67 | 0 |
| v4 compound 1 | -19 / 65 / 276 / 791 / 1221 | 7.9 / 13.3 | 1.58 | 0 |
| v4 compound 1.5 | -36 / 72 / 364 / 1062 / 1484 | 11.8 / 19.4 | 1.47 | 0 |
| v4 compound 2 | -53 / 63 / 426 / 1206 / 1556 | 15.9 / 25.4 | 1.38 | 0 |
| v4 compound 3 | -92 / 21 / 519 / 1291 / 1671 | 21.6 / 36.0 | 1.32 | 0 |
| v4 compound 5 | -202 / -5 / 548 / 1324 / 1711 | 26.0 / 48.0 | 1.30 | 0 |
| v4 compound 10 | -245 / 4 / 547 / 1323 / 1711 | 28.2 / 68.3 | 1.29 | 7.5 |
| C fixed 500 $ | -30 / 79 / 375 / 1304 / 1570 | 5.8 / 11.6 | 1.62 | 0 |
| C compound 1 | -31 / 78 / 407 / 1627 / 2130 | 7.4 / 11.3 | 1.49 | 0 |
| C compound 1.5 | -35 / 93 / 464 / 1774 / 2240 | 10.5 / 16.1 | 1.39 | 0 |
| C compound 2 | -39 / 96 / 504 / 1827 / 2343 | 13.5 / 22.0 | 1.33 | 0 |
| C compound 3 | -69 / 59 / 568 / 1865 / 2457 | 19.0 / 31.6 | 1.26 | 0 |
| C compound 5 | -107 / 3 / 573 / 1881 / 2475 | 22.9 / 46.6 | 1.23 | 0 |
| C compound 10 | -242 / -16 / 596 / 1886 / 2475 | 25.1 / 61.0 | 1.21 | 3.6 |

- **Where it was lost:** halved windows of compound 10 start April - October (v4: 74 of 92 in August - October). Worst window: v4 from 28.10, C from 3.09. **Liquidation** (margin 2.5 %, a **guess**; closed equity only): 0 windows. Every open lot failing to a 10 % spare stop at once would halve v4 compound 10 in 19 % of windows (liquidate 3 %), C's in 9 %; up to compound 3: none.
## Where the room ends, and why
- **Signals:** a month sends 191 lots (v4) or 388 (C) a grid; the half month of a 500 $ order is 247 | 375 $ at 11 ms.
- **Fills:** the prints that reached the level held the whole order in 80 % of version 4's lots at x1, 69 % at x2, 59 % at x4; of the $ asked 100 / 88 / 76 %.
- **Book:** the year at a fixed size x0.7 / 1 / 2 / 3 / 4: v4 2 003 / 2 855 / 4 442 / 5 409 / 5 975 $, C 4 080 / 5 826 / 7 147 / 7 898 / 8 285. Four times the order earns x2.1 (v4); C still grows at x4 with its sticks held (6 ms: v4 11 508, C 14 388).
- **Data end at x4 (2 000 $ an order);** above it orders stay at x4. The 3 - 5 % sticks have no stored walk: they keep the row's order (shrink with equity, never grow); C's ceiling is therefore a floor. Version 4's ceiling: about 540 $ a month as stored at 11 ms, about 900 $ by the older curve to a 10 000 $ deposit (`../TK-1125/size-plan.md`; model).
## Above it (near the frame; ceiling, cost, what to measure first)

- **The same sticks on a second exchange (guess):** OKX 60 ms late 680 - 1 500 $ a month as a ceiling without lateness (H-515, no $ counted); Bybit counted 130 $ a month at a 41.5 % fall (H-511). Cost: a second account, a connector. First: version 4's lots on OKX's tape.
- **The end of a market storm, H-659 (guess):** 4.7 % of the position a month, 1 of 6 cells on seen days; 500 $ at 10x gives 235 $. First: a registered count, on the owner's word. **3 - 5 % sticks:** already in C: +128 $ in the half month. First: the book's walk for a larger stick order.
- **Several accounts:** +0 $, one book. **Lower fee tier:** at most 40 $ (v4) | 90 $ (C) at zero fees; the first tier needs 60 - 130x our volume (**guess**). **H-656 pumps, H-657 long sell-offs:** postponed, not counted, no $ claimed.
- **A larger share of the queue (guess):** x2 the order +137 $ in the half month, x4 +285 $, worst fall 14 -> 27 -> 52 % (v4). First: the live share of the prints from real orders' tapes; it costs no money.
How: `DOOR=4,11,294 NAMES=stop,stop6 tools/p42/tk1129/month-ladder.sh lots | month` (`xdoor money`, `anchor`, `month`); the year of the row's own size is its own control (`year.tsv`). Repairs after `tk1129-critic-2027-01-02-month-ladder.md`: a stick takes no other stream's walk (test red on the old line).
