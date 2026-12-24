# TK-1125 / H-544, H-545: the mark's row as an event (before the read)

Owner, 24.12.2026: «ивент дривен марк даже гипотеза похож на взлом?» · «возможно ускорение марк прайса это и есть наш взлом?» · «так. доделываем марк и прогоняем все необходимые гипотезы». Earlier: «как взять палку ближе к ее концу, иссяканию ее инерции» · «надо как то придумать чтобы не втыкаться посередине палки если она еще летит».

**What is counted already, blind** (critic, `docs/research/reviews/tk1125-critic-2026-12-24-own-mark.md`; no $, no price move looked at):
- The mark is printed once a second, in the first 10 ms of the whole second. The exchange throws people out **50 - 250 ms after it**: 82 % of the liquidations inside a blow, 87 % of those far from any blow, 20 % would be even.
- After a row that moved 0.3 % and more 43 % of the sticks' ends stand in those 200 ms, after a quiet row 19 %. The start of a blow is flat: the mark does not start them.
- The bigger the row, the surer the wave: a liquidation of that side in 0.5 % of the seconds after a row under 0.05 %, 20 % at 0.3 - 1 %, 46 % at 1 - 2.9 %, 66 % at the cap of 3 %.
- In a stick the mark = the index of the same row x the last ratio mark / index, at most 3 % a row. When the index has run ahead and the mark stands at the cap, the last printed row alone foretells the next one about 900 ms before its stamp: 2 893 rows of 0.3 % and more, 235 coins, 664 coin-days, 81 % the right way as a mix: 95 % of the 2 368 that go on, 21 % of the 525 that point back.

**Row.** Vessels «wins» (test 1), «stops» (tests 2 and 3). **Thesis.** See: a printed row whose index has run ahead of its mark. Do: act before the next row, not after it. Why: liquidations are called by the mark and come in a wave 50 - 250 ms after the whole second. A printed row reaches us at + 95 ms, inside the wave; a foretold one is there before it. If it is false, the price has already gone before the wave and nothing is left between our send and its end.

**A foretold row**, one definition for all tests: `told.rs` of the critic as it stands (last ratio from the last row off the cap, index of the last printed row, cap 3 %, rows more than 1.5 s apart or a mark over 15 % off the index reset it). **Only rows foretold the way of the capped row count: 2 368 rows, 1 703 runs, 227 coins, 639 coin-days, 95 % went that way, 88 % at least half as far.** When index x last ratio stands behind a mark that has just gone the full 3 %, the ratio is old and the formula is silent: 525 rows, 21 % right, out of all three tests, counted. We know it at the last row's stamp + 95 ms. The flight is 4 ms, 20 ms beside. Days 1 October - 18 December 2026, LYNUSDT and the last half hour before a delisting out. $ as live: 500 $ a lot, the taker's fee 0.035 % a side.

## Test 1 (H-544). Does the event pay: in before the wave, out after it
Every row that foretells the next one by 0.3 % and more. We send at its stamp + 95 ms, market, the way of the foretold row. If the next row, read at its own + 95 ms, again foretells 0.3 % and more the same way, the lot is held; else it goes out at market at that row's stamp + 250 ms; no next row within 1.5 s: out at market then. One run = one lot. Our own side's first print after the arrival; printed beside: how long after the arrival it came, and how many lots had none before their way out.
**Zero:** rows of 1 - 3 % off the cap, the blow's way (7 927): we land in a wave too, nothing is foretold. The same send, held as many seconds as the matched run. Matched by side, by thirds of the futures' move in the last second and by thirds of the gap futures / index at the stamp.
**Legs, on the same lots, summed over the rows of a run:** arrival to + 250 ms (the rest of the wave we land in), + 250 to + 1 050 (between), + 1 050 to + 1 250 (the foretold wave). «The event pays» is about the whole lot. «Because the row was foretold» may be said only if the last two legs together stand above the zero's same legs with the band off zero; else the money, if any, is of the wave that had already begun.
**Word:** «the event pays» = the mean net % above zero and above the zero's, both with the wider band (3-day blocks, coin-days) off zero, also without the largest coin and the largest day. Else «the event is real, not paid this way».
Rows, no word: before fees; out at + 1, + 5, + 10 s; rises and falls; foretold 0.3 - 1 / 1 - 2.9 / 3 %; first row of a run and the later ones. Beside every mean of tests 1 and 2 the mean with one vote a coin-day (GUAUSDT has 353 foretelling rows in three days).

## Test 2 (H-545). When the mark owes nothing the price comes back sooner
Every printed row that moved the mark 1 % and more inside a blow of 5 % (the blows of `who-blow/marks25.tsv`, from the first print 5 % away to 60 s after it). At its stamp + 250 ms the wave is over: we send at market **against** the row's way and look 10 s on.
Rows of 1 % and more, the blow's way only. **Owes:** the next row is foretold 0.3 % and more the same way (1 474). **Owes nothing:** the next is foretold under 0.05 % (7 992). Compared inside cells: thirds of the gap futures / index at the entry x seconds since the blow (0 - 2, 2 - 5, 5 - 60); a cell with under 30 rows in either group is out and counted; cells are weighted by the smaller group.
**Word:** «when the mark owes nothing, the price comes back sooner» = the mean move our way in 10 s is larger in the second group inside the cells, the wider band off zero, also without the largest coin and the largest day. If over half of the rows that owe find no cell: «cannot be parted from the gap», no word. It is not called «the last wave»: a quarter to a third of the rows that owe nothing were followed by another one.
Rows, no word: 1, 3 and 60 s on; the further run against us in the first second and in 10 s (МПУ) and our way (МПП); the group in between; the same entry at the whole second + 0 and + 500 ms.

## Test 3 (H-545, a label on what we trade). Were we filled before the last wave
The stored lots of the live quick rule on one clock (cell 3404, four grids; every contract, the fine step beside). At each fill: the ms since the last stamp; **the last row we knew in time to pull (stamp + 99 ms at or before the fill)**; its size; what it foretells: 0.3 % and more against us / for us / 0.05 - 0.3 / nothing; beside it the same by the last row printed, known or not. R a lot, $ a grid, stopped within 1 s, lots a grid. Four grids are one sample. Under 30 lots a grid only the count is printed. **No word and no rule from it.** A page of its own is opened if the group «against us, known in time» holds 60 lots a grid or more, stands at least 0.65 R under the rest, and is under it on each of the four grids.

## Before any money (printed first, in this order)
1. The number of rows, coins, coin-days after the cuts, in every group and in the zero; the same row the critic counted (2 893 before the delisting cut) reproduced to the row.
2. $ of our side's prints in the 50 ms after our arrival, and of the best levels where the stored books hold the second.
3. The spread of the move in the zero alone, and from it the smallest mean each test can see in 80 of 100. If test 1 cannot see 0.15 % a lot (two fees and the same again), it is said before the numbers are opened.
4. The 5 026 coin-hours outside the store whose minute mark candle spans 2.9 % and more are fetched first (about 114 capped minutes expected beside 1 981).
5. Rows where the futures themselves went under 1 % that way in the last 10 s (the index alone): counted, a split, no drop.
6. The same with the row known at + 150 and + 250 ms: how many runs are left.
7. Which count is reproduced: 3 155 rows that foretell; 2 893 of them foretold and come, 2 368 on and 525 back.

Tries: 1 (test 1) + 1 (test 2). **This page waits for the anatomy** (`mark-anatomy-draft.md`): its ways in and out are fixed from the open half and go once to the closed half (`mark-study.md` § 3). The live lots of test 3 were seen on all days: a label either way.

## Not in it
The rows no printed number foretells (610 734 rows of 0.3 % and more, 2 102 of the foretold ones in the same hours): they need the spot of the other venues, own-mark-draft step 3. Limit orders laid out for the wave: only if test 1 or 2 says yes. The start of a blow: flat.

## Drop basis
| condition | whose | formula | checked as a detector | removes |
|---|---|---|---|---|
| LYNUSDT | his (В-356) | by name | not needed | rejects |
| last half hour before a delisting | the exchange's | its notice, as in H-537 | H-537 | as in H-537, counted |
| mark over 15 % off the index and not at the cap | ours | `told.rs` | critic: 31 of 779 blows, nearly all before a delisting; 19 ordinary jumps were let back in | resets the ratio, counted |
| rows foretold back, against the capped row | ours | `back.rs` | critic: 21 % right | 525 rows, counted |
| rows over 1.5 s apart | ours | `told.rs` | blind count | counted |
| hours without mark rows | ours | the store holds hours near a blow or near the wall | known | the rows are of such hours only; said beside every number |
