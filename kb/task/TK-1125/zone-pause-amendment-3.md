# TK-1125 / H-528: amendment 3 to PS-1531 - the zone's pause on a dense scale, and the pause counted from the peak

Owner, on the table of amendment 2: «ты считаешь то что ты сделал с шагом достаточно для теста гипотезы?». Before: «в зоне сигнала эмулируем какую то задержку / и внутри зоны сигнала будет какой то пик. на этот пик и ставим лиситку» · «надо как то придумать чтобы не втыкаться посередине палки если она еще летит».

**No, it is not enough.** Seen in amendment 2 (fine step, not verified): 0 ms 106 % of the deposit, 50 ms 9 %, 500 ms 45 %, the live rule 202 %. Between 0 and 50 ms nothing was counted, and half of all fills of the live rule come within 14 ms of the send. And a pause from the START of the zone does not know whether the peak is still being made when it ends: the order stands at a peak that is not one.

## Row 8: the dense scale (the form of amendment 2, `bd` = d + 4)
d = 2, 4, 6, 8, 10, 15, 20, 30, 40, 75, 150, 350, 700, 1 500 ms; the ten of amendment 2 beside them.

## Row 9: the pause counted from the PEAK
The strategy waits until the zone's peak has stood N ms without a new one, then one limit at it. A new peak starts the wait again; a refused order is sent again by the same rule. No bounce of 2 % is asked: the price has to be off the peak by 0.1 % only (the engine's `bn` = N, `bx` = 2, `bb` = 0.1).
N = 1, 2, 4, 8, 15, 30, 50, 100, 250, 500, 1 000 ms. Beside it the same with half the bounce (`bb` = 1): N = 1, 8, 50, 250.

Everything else, the columns and the base as in amendment 2. In the note one chart a row: $ against d or N, with the bands.
**Thesis.** Row 8 falls from 0 to 50 ms without a hump: the clock from the start is the wrong clock. Row 9 is better than row 8 at the same number, because it does not send into a stick that flies, and does not reach the bounce of 2 %. Refuted by a cell whose $ at the drawdown of the live rule stand above it with the band of the paired difference above zero.
**Tries.** 14 + 15 cells beside the 13 before: 42 in all, the best is named with that count. A single high cell between two low ones is noise; a hump counts from three neighbours.
Rows, no word; seen days.
Drop basis: none.
