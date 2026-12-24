# TK-1125 / H-544, H-545: the mark's row as an event (before the read)

Owner, 24.12.2026: «ивент дривен марк даже гипотеза похож на взлом?» · «возможно ускорение марк прайса это и есть наш взлом?» · «так. доделываем марк и прогоняем все необходимые гипотезы». Earlier: «как взять палку ближе к ее концу, иссяканию ее инерции» · «надо как то придумать чтобы не втыкаться посередине палки если она еще летит».

**What is counted already, blind** (critic, `docs/research/reviews/tk1125-critic-2026-12-24-own-mark.md`; no $, no price move looked at):
- The mark is printed once a second, in the first 10 ms of the whole second. The exchange throws people out **50 - 250 ms after it**: 82 % of the liquidations inside a blow, 87 % of those far from any blow, 20 % would be even.
- After a row that moved 0.3 % and more 43 % of the sticks' ends stand in those 200 ms, after a quiet row 19 %. The start of a blow is flat: the mark does not start them.
- The bigger the row, the surer the wave: a liquidation of that side in 0.5 % of the seconds after a row under 0.05 %, 20 % at 0.3 - 1 %, 46 % at 1 - 2.9 %, 66 % at the cap of 3 %.
- In a stick the mark = the index of the same row x the last ratio mark / index, at most 3 % a row. When the index has run ahead and the mark stands at the cap, the last printed row alone foretells the next one about 900 ms before its stamp: 2 893 rows of 0.3 % and more, 235 coins, 664 coin-days, the right way in 81 %.

**Row.** Vessels «wins» (test 1), «stops» (tests 2 and 3). **Thesis.** See: a printed row whose index has run ahead of its mark. Do: act before the next row, not after it. Why: liquidations are called by the mark and come in a wave 50 - 250 ms after the whole second. A printed row reaches us at + 95 ms, inside the wave; a foretold one is there before it. If it is false, the price has already gone before the wave and nothing is left between our send and its end.

**A foretold row**, one definition for all tests: `told.rs` of the critic as it stands (last ratio from the last row off the cap, index of the last printed row, cap 3 %, rows more than 1.5 s apart or a mark over 15 % off the index reset it). We know it at the last row's stamp + 95 ms. The flight is 4 ms, 20 ms beside. Days 1 October - 18 December 2026, LYNUSDT and the last half hour before a delisting out. $ as live: 500 $ a lot, the taker's fee 0.035 % a side.

## Test 1 (H-544). Does the event pay: in before the wave, out after it
Every row foretold to move 0.3 % and more: we send at the last row's stamp + 95 ms, market, the way of the foretold row; out at market at the next stamp + 250 ms. Our own side's prints after the arrival. One lot a coin and side at a time.
**Zero:** seconds of the same blows' minutes with no foretold row, the same coin and side, the same third of the price's move in the last second; the same send, the same way out.
**Word:** «the event pays» = the mean net % above zero and above the zero's, both with the wider band (3-day blocks, coin-days) off zero, also without the largest coin and the largest day. Else «the event is real, not paid this way».
Rows, no word: before fees; out at + 1, + 5, + 10 s; rises and falls; foretold 0.3 - 1 / 1 - 2.9 / 3 %; first row of a run and the later ones.

## Test 2 (H-545). The end of the last wave is the end of the stick
Every printed row that moved the mark 0.3 % and more inside a blow of 5 % (the blows of `who-blow/marks25.tsv`, from the first print 5 % away to 60 s after it). At its stamp + 250 ms the wave is over: we send at market **against** the row's way and look 10 s on.
Two groups by the next row, foretold from this one: **quiet** (under 0.05 %) and **more to come** (0.3 % and more the same way). One lot a coin and side at a time in each group.
**Word:** «the last wave ends the stick» = the mean move our way in 10 s is larger in the quiet group than in the other, the wider band of the difference off zero, also without the largest coin and the largest day. It is a word about the mark, not about money: beside it the net % of the quiet group after the two fees, with its band.
Rows, no word: 1, 3 and 60 s on; the further run against us in the first second and in 10 s (МПУ) and our way (МПП); the group in between; the same entry at the whole second + 0 and + 500 ms.

## Test 3 (H-545, a label on what we trade). Were we filled before the last wave
The stored lots of the live quick rule on one clock (cell 3404, four grids; every contract, the fine step beside). At each fill: the ms since the last stamp (0 - 50, 50 - 250, 250 - 1 000), the size of the last row, the next row foretold from it.
One table, R a lot, stopped within 1 s, lots a grid: by the three places in the second; next row foretold 0.3 % and more against us / 0.05 - 0.3 / quiet. Four grids are one sample. **No word and no rule from it**: if the lots with a wave foretold against us are 30 a grid or more and lose, the rule «do not stand before the wave, enter after it» gets a page of its own.

## Before any money (printed first, in this order)
1. The number of rows, coins, coin-days after the cuts, in every group and in the zero; the same row the critic counted (2 893 before the delisting cut) reproduced to the row.
2. $ of our side's prints in the 50 ms after our arrival, and of the best levels where the stored books hold the second.
3. The spread of the move in the zero alone, and from it the smallest mean each test can see in 80 of 100. If test 1 cannot see 0.15 % a lot (two fees and the same again), it is said before the numbers are opened.

Tries: 1 (test 1) + 1 (test 2). The days are seen: at most a candidate.

## Not in it
The rows no printed number foretells (610 734 rows of 0.3 % and more, 2 102 of the foretold ones in the same hours): they need the spot of the other venues, own-mark-draft step 3. Limit orders laid out for the wave: only if test 1 or 2 says yes. The start of a blow: flat.

## Drop basis
| condition | whose | formula | checked as a detector | removes |
|---|---|---|---|---|
| LYNUSDT | his (В-356) | by name | not needed | rejects |
| last half hour before a delisting | the exchange's | its notice, as in H-537 | H-537 | as in H-537, counted |
| mark over 15 % off the index and not at the cap | ours | `told.rs` | critic: 31 of 779 blows, nearly all before a delisting; 19 ordinary jumps were let back in | resets the ratio, counted |
| rows over 1.5 s apart | ours | `told.rs` | blind count | counted |
| hours without mark rows | ours | the store holds hours near a blow or near the wall | known | the rows are of such hours only; said beside every number |
