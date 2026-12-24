# TK-1125 / H-543: our own mark price, known before Binance prints it (before the read)

Owner, 24.12.2026: «можно ли собирать свой марк?» · «возможно ускорение марк прайса это и есть наш взлом?» · «только наверно надо выфснить ведущий спот более ликвидный. или агрегат. хз». Earlier: «давай развивать тему в сторону спотов если речь про марк прайс значит механика на спотах».

**The mechanics.** By Binance's page the mark is the median of three: index x (1 + funding x the time left), index + the mean gap of our quotes over 30 s, the futures' last price. In a calm market this gives the printed row back within 0.009 / 0.042 / 0.084 % at 50 / 90 / 99 of 100 (24.12, 70 s, 517 coins).
**Mark in a stick, counted on stored rows (critic, 24.12): the index of the same row x the last ratio mark / index, at most 3 % a row** (3 774 steps of exactly 3.000 %, 2 larger, in 66.2 M). It gives back 0.83 / 0.88 / 0.74 of the rows' moves 0 - 2 / 2 - 5 / 5 - 10 s after a blow; the public median of three 0.51 / 0.69 / 0.28. The mean of our own quotes adds nothing to a forecast. So the next row has two parts: **the catch-up of the cap, foretold from the last printed row about 900 ms before the stamp** (right way in 81 % of 2 893 rows), and the index's own next step, known only from the spot of other venues.

**Row.** Vessels «wins» and «small-minuses». **Thesis.** See: a printed row whose index has run ahead of its mark. Do: move the order before the wall ahead of the next row. Why: the wall is drawn by the row; H-537 made 445 / 589 / 654 $ with the row 500 / 250 / 95 ms late (plain sums; 554 $ is the 1x deposit of the + 250 cell). If it is false, the foretold row brings the same lots the same money.

## Step 1. The event itself
First, and a page of its own: `mark-event-draft.md` (H-544, H-545).

## Step 2. Done by the critic, blind
The last row and the cap: section 2 of the record. Our own quotes with the index held foretell less than the printed rows alone: dropped. Our own futures' share in the index: not shown on 51 blows, dropped. The spot of the venues waits for step 3.

## Step 3. Who leads: not from archives
The tapes we can have cover 0.44 of the index on the wall's lots and 0.35 on live's; Binance Alpha (0.22 - 0.26, the heaviest) has none. The question is put to a live record instead: `/fapi/v1/constituents` once a second on 20 coins for a week (every venue's own price and weight). **Read:** the venue whose move of the last second foretells the next index row best, beside the weighted sum; no «first by ms». Only after step 1 says that the event pays, and on the owner's word (a collector).

## Step 4. The wall with the foretold row (only a reason of its own, not the event)
The held cell of H-537, the order's price from the foretold row (last printed row + cap) at its stamp + 95 ms in place of the printed one; arming and the 2 500 $ still read the printed row, so the same orders are armed. Paired lot by lot against + 95 ms, the band of 3-day blocks off zero is the word. The row at its stamp + 0 ms is a ceiling, a row without a word. 500 and 1 000 ms before the stamp are not run: they look at the spot of the next second.

Tries: one cell in step 4. Seen days: at most a candidate.

## Drop basis
| condition | whose | formula | checked as a detector | removes |
|---|---|---|---|---|
| LYNUSDT | his (В-356) | by name | not needed | rejects |
| the time Binance had shut new positions before a delisting | the exchange's | its notice, as in H-537 | H-537 | as in H-537 |
| no book, no mark row | ours | the vendor's files | blind count | counted, beside |
| no known weights (3 coins) | ours | today's `constituents` | H-535 | out of step 3, counted |
| venues without a tape | ours | the vendor's list | step 3 | named with their weight |
