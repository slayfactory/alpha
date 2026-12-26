# TK-1125 / H-590: the wait as a key of the engine, on one 500 $ deposit (26.12.2026)

Owner: «либо не входили с лимитками там, где палка ещё летит» · «проверь еще с ебаным шагом цены монеты» · «ищем взлом для вот этой стратегии где купить в конце палки так чтобы ебало себе не сломать если что» · «у нас все быстро делается?»

**Frozen before any outcome of these cells** (this page's first commit). Seen days 1 October - 18 December 2026: a candidate, never a proof. Known before the freeze: `wait-return.md` (H-589, a replay: fine step 720 $ against 911 $, coarse step 925 against 618), `long-wait.md` (`hd`), `line-wait.md` (`bn`).

## Thesis
On coins with a coarse price step a first return is one sale into a hollow book more often than on the fine step, so the held order gets the later extreme; on the fine step the quick fills it gives up are worth more. **False if on one deposit the coarse coins with the wait are no better than with the plain rule or with a plain 4 ms.**

## The key
`bm=B` in `flight_fill` (`src/wickentry/blow.rs`), off by default, needs `bx=2` and `br=w`.
- **The mark at a send** (at the time `at` of the send): the return as of `at - 4 ms` (the last print by then, from the farthest print reached by then, prints from 1 s before the blow's print) over the return of the send's print (the last print by `at` from the running extreme). No mark (no print that old, or the price at the extreme) = not held.
- A send of the bounce with a mark **under B** is not made; the order is held. It goes at the first later ms that has a print in which the price is `bb` back from the running extreme (the whole ms read, `br=w`) and the mark is B or more; at the running extreme of that ms.
- Refused on arrival: a held order stays held by the same rule; a send that was not held and is sent again on the news is marked like any send.
- The life by the wave, the stop from the largest 1-s move up to the send, the refusals (`bx=2`): the engine's own. No 60 s give-up.
- With `bn=N` beside `bm`: the same sends are held, and released when the extreme is N ms old instead of by the mark (the control «a plain 4 ms»; `bn` alone does not go with `br=w`, so there is no all-sends `bn` cell).
- The 4 ms of the mark are fixed at every flight.

## Cells (ten; 1504 = live's plain rule)
| id | cell |
|---|---|
| 1504 | live: the gate, equal to the stored run |
| 6001 | **wait, B = 0.244** (named) |
| 6002 / 6003 / 6004 | B = 0.1 / 0.366 / 0.5 |
| 6005 | the sends B = 0.244 holds, released by `bn=4` |
| 6105 / 6106 | flight 5 ms: plain / wait 0.244 |
| 6205 / 6206 | flight 6 ms: plain / wait 0.244 |

## Read
Book walk and deposit reader as H-582 (`book stop-news` = stop 8 ms after the fill at flight 4; at flight 5 / 6 the flight and the news are that number; `book walk --beyond-after`; `book hold`, one 500 $ a grid). Sets: fine step (price step under 0.01 % of the order's price), coarse step, every contract. **Named row: one deposit holding live's plain rule on the fine step and the wait 0.244 on the coarse step**, against live on every contract (253 % of the deposit, as stored) and live on the fine step (190 %). Columns: $ and % of 500 $, fall, Sharpe, trades, won, plus / minus, worst, stopped within 0.1 / 1 s, months, long / short / all, without the 3 best coins, without the evening 23.10 19:55 - 24.10 01:30.

## Prediction (before the run)
% of the deposit: live every contract 253, live fine 190.
- Wait 0.244 on the fine step: 155 (below live). On the coarse step alone: live 70, the wait 165. Every contract with the wait on all: 290.
- **Named row: 310** against 253; the 95 % band of the difference by coin-days does not clear 0 (guess +57 [-15 .. +130]); fall no larger than live's.
- The `bn=4` control on the coarse step: under half of the wait's gain over plain.
- Borders 0.1 / 0.366 / 0.5: same sign as 0.244 on the coarse step. Flights 5 and 6: the wait above plain on the coarse step.

## Bar
The named row beats live on every contract by coin-days (the 95 % band of the paired difference above 0) with a fall no larger. Otherwise a direction: what part works and what to try next.

## Gates
1. Key off: `fills` and `blow-orders` of cell 1504 equal to the stored run on all four grids.
2. The held sends of the replay (H-589, the row sent only at a print) against the engine's on the fine step: how many at the same ms and price, the rest by cause.

## Trials
Ten cells x three sets plus the named row: every row looked at is printed; no band is corrected for that.

## Amendment 1 (26.12, 03:30 UTC; before any engine run, no outcome read)
From the verifier of 7f74103a6 (`docs/research/reviews/tk1125-verifier-2026-12-26-split-wait.md`). Known to me from that record before the run (its replay, one 500 $ deposit): coarse step live 66 $, W 368 $; the hold without the mark gives +192 of W's +307 $ (+120 of 302 with the deposit); the engine's coarse lots lose about 0.5 $ a lot in the book walk. The prediction above stays as written.

**a. Two more cells: the hold without the mark.** `bn=4` with `bx=2` is not the verifier's row and does not go with `br=w`, so both are run:
| id | cell |
|---|---|
| 6007 | `hd=4`: every send waits until its bounce has stood 4 ms with no new extreme, then goes at the extreme (the verifier's row) |
| 6008 | `bn=4` with `br=w` removed: every send waits until its extreme is 4 ms old (the bounce seen since it, no look at the price then) |

W has to beat them to be about the mark. Twelve cells in all.

**b. Second comparison, the choice for real money:** the named row against live on the fine step alone (190 %), each on its own deposit, with its band; and the level of the coarse part inside the named row (its $ and R by the walked book beside the tape's), not only the difference.

**c. The coarse part by months** (December the weakest in the replay).
