# TK-1125 H-639: near twice version 4's profit from more small bets in one deposit (rule and cells, pushed before any $ of a new row)

Owner: «выясни как удвоить прибыль без просадки или с малой просадкой» · «или приблизиться к удвоению» · «ты куда то не туда свернул. опять взлом системы за счет риска» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии».

The frame of `double.md` binds: ruler, twice (8 720 | 2 730 $) / near (7 415 | 2 320 $), small fall (largest 8.5 % or less and bad case 9 % or less), risk-reward 1.8, not risk in disguise, roads, stresses, days (February - July | 1 October - 18 December 2026, seen).

**Thesis.** The 3 - 5 % sticks fall on other minutes than version 4's, so more independent small bets carry near twice the $ at the ruler's fall. False if the plain larger order at the same bad case earns as much.

## Cells (nothing else)

All with the launch brake (marks in % of 500 $) and today's repaired rules (R5), four grids / 4, 500 $ an order at most.

| | row | what it is |
|---|---|---|
| ruler | version 4 | a third at +2.5 %; its still-coin longs are in it |
| a | SET | version 4 + S as frozen in `small-sticks.md`: list coins, blow 3 to under 5 % at the send, the order lives 20 ms from its arrival, one lot a coin and side between the two streams |
| b | SET + coin brake | no send on a coin whose closed $ over the last 4 h are -8 or worse: each grid's own deposit, the pieces the deposit really took, both streams, both sides, at their real size; closed in (send - 4 h, send] |
| c | b + still S | also a long on a coin **outside** the list: blow 3 to under 5 %, the 240 minute closes within 10 % (version 4's still rule), the order lives 20 ms; it counts as S (same apart rule, same coin brake) |
| d | b and c, room 1 000 $ | up to 1 000 $ out at a time, each order still at most 500 $; the brake's marks stay on 500 $. Printed: the most that was out, the share of the time (of the range, and of the time with anything out) over 500 $, the share of lots sent over 500 $ |

- **c's lots are inside S's engine cell** (the cell runs every contract; S kept the list alone): no new engine cell at 4 ms.
- **Count first.** c's lots a grid by month and side, and the share on a coin and minute where SET has a lot. Under 60 lots a grid on February - July: c is left out.

## The measures

- **The plain larger order** beside every row: version 4, every order times k (an order never over 500 $), the same room and brake as the row, k set so that its bad case equals the row's (bisection, k up to 8; a row whose bad case it cannot reach says so). d is read also against the larger order in 500 $ of room.
- **Bad case** = one in twenty of 4 000 redraws of the days in 3-day blocks, the brake replayed inside each redraw.
- **Paired draws** as `small-sticks.md`: 2 000 redraws of the days, the same days for both, $ per $ of bad case counted anew in each (250 inner redraws a grid, the brake's decisions of the real path held). A row beats the larger order: 80 % or more on February - July and over 50 % on October - December. October - December chose S's 3 % and 20 ms; the -8 $ over 4 h was found by the critic on both ranges, so no range is clean for b.
- **A row is a find** only if on both ranges it earns more than the larger order, keeps the small fall and risk-reward 1.8, and passes the paired draws.

## Roads

- 4 ms (main); 3 ms: version 4's stored cell (`neighbours.md`, 7103) and S's new cell.
- **As in life**, order's own way 0.6 and 1.5 ms (one in ten over twice it): each second of sending draws its own delay = news as measured (`feed-lateness.md`, the range's own table) + the way; a second with sends on four coins and more is late (16 ms). The lot is served by the 3 / 4 / 6 / 8 ms cells: whole ms up to 3 → 3, 4 → 4, 5 → 4 or 6 by chance, 6 → 6, 7 → 6 or 8 by chance, 8 and more → 8; an S order 12 ms late and more does not fill. 60 draws; fall, risk-reward, $ the mean of the draws, the bad case over all their redraws.
- **Stresses at 4 ms**, the deposit dealt again: every fill of the first ms (≤ 1 ms after the arrival) missed; half of the fast winners (≤ 4 ms, result above zero) missed at random, 200 draws.

## Also printed

All / long / short, months, the worst lot, the longest losing run, the $ without the ten best sticks and without the best coin; b and version 4 + coin brake also without TACUSDT and POWERUSDT (the two evenings the brake was found on).

## Gates before a new row is read

1. Version 4's engine cell of the pass equals its stored lots.
2. The reader gives version 4 4 362 | 1 366 $ at 4 ms with the brake.

## Run

`tools/p42/tk1125/double-set/` (glue), reader `looks/src/assembly/rows/double.rs`. New engine cells: S at 3 ms (3703); version 4 at 4 ms (3504, the gate) and at 6 and 8 ms (3506, 3508: its stored 6 ms lots were lost from srv's memory disk, and "as in life" needs them). One engine pass a grid, crossed passes as in `small-sticks.md`.

## Count (no $; H-633's stored 4 ms lots, written before any $ of a new row)

| lots a grid | February - July | October - December |
|---|---|---|
| c (all long) | **649** | 113 |
| of them on a coin and minute where SET has a lot | 110.75 (17 %) | 25 (22 %) |
| beside: SET's version 4 / S | 1 511.5 / 1 434.5 | 496.75 / 423 |
| by month | Feb 29, Mar 75, Apr 173, May 119, Jun 132, Jul 121 | Oct 55, Nov 27, Dec 31 |
| coins, the largest | 199, BULLAUSDT 21 | 81, AGTUSDT 6 |

Over the floor of 60: **c stays.**

## Item 7: the joined cell (written before any $ of it)

**Thesis.** The small bets (d c) and the larger order near the top (H-640, k 2 under 1 % of fall) earn at different moments, so together they reach twice on February - July and near it on October - December. False if the join only adds the falls.

**The cell e.** d c (SET + still S, coin brake, money out up to 1 000 $ counted at real size), and version 4's lots in it, and only them, sent at twice the order while the fall of the closed $ (both streams, the brake's own sum: peak less sum at the send) is under 1 % of 500 $ and the brake is at full size.

- The larger order is H-640's (`double-gas.md`, `gas/deal.rs`): asked 2 × version 4's, at most the $ on the book at the exit and 10 % of the $ printed past our price, never under version 4's; the take as stored; the exit's result per $ moved by the counter's walk of the book. A lot with no book picture: the stored price at any size. Our order's effect on the tape is not seen.
- Each order still 500 $ at most (d's rule; H-640 had no such ceiling: label "no ceiling" beside).
- A larger order that does not fit into 1 000 $ out goes at version 4's size if that fits, else it is not sent.
- **Beside:** f = e without the coin's own brake; g, h = e, f with k 1.5; the parts: d c with and without the coin brake at k 1, version 4 with k 2 under 1 % alone (room 1 000 $; with and without the 500 $ ceiling: H-640 has 5 291 | 1 725 $ at 4 ms, its deposit admitted by version 4's size).
- **Plain larger order** beside an enlarged row, two: version 4, every order × k at the stored price (as above), and version 4 with the lots sent at full size × k and walked on the book (as the row), each with its k at the row's bad case. The paired share of the row is read against the walked one.
- Stored lots only (no engine cell); the books of version 4's lots at 3, 4, 6, 8 ms from `book walk --quotes` over the stored books. All roads from one set of lots, so 4 ms differs from the tables above by H-633's one refused OPGUSDT lot (below).

**Item 6 is read in the same pass**, labels only: the lots of c's largest fall on February - July at 4 ms; c and d c without the worst stick; the stick lots a grid that lose more than 25 $ (5 % of the deposit), by range and road, and what is known of them before the send (stop's distance, $ in the book behind the stop, the stop in price steps). The spread at the send is not stored with the lots: not read.
