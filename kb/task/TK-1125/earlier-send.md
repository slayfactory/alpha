# TK-1125 H-623: send earlier to win milliseconds (plan and reading rule, pushed before any $)

Owner: «поэкспериментируй с вот этими 2 процентами. попробуй поменять размер от 1 с небольшим шагом» · «у нас же задержка 4мс расширенная и можно подумать над снижением до 2 мс если это чето даст» · «сделать так, чтобы палки брались либо целиком, либо не брались, ну то есть, либо не входили с лимитками там, где палка ещё летит» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии» · «меня интересует всегда просадка и риск ревард».

**Thesis.** From 4 to 8 ms most of the lost money is orders that fill at 4 ms and never at 8 (H-621 critic, section 3): the price touches the extreme in the first ms after the arrival. An order sent on a smaller bounce is there earlier. A stick that still flies crosses it at the arrival and the post-only rule throws that order out for nothing. The old bounce table (`bounce-grid.md`) was made with the print rule and at the extreme, so it cannot say this.

**Cells** (one limit 0.05 % short of the extreme): bounce 0.5, 0.75, 1, 1.5, 2 % at flight 4 and 8 ms; bounce 2 % also at 2, 3, 6 ms; bounce 1 % also at 6 ms. The flight is also the latency of the MACD exit, as in H-621. Everything else is version 4 with a third at +2.5 % (order life 1 s, size by the book, the still-4-hours long, the limit at the stop 100 ms), on version 1's coin list. A refused send is sent again by the H-621 rule (refused only if the book or a later taker shows it crossed).

**A stick that goes on.** The engine does not move a resting limit: it is short of the extreme, so any print that makes a new extreme fills it. A send in flight cannot be taken back; refused at the arrival, the next one goes to the latest extreme at the next bounce of the cell's size. The order is taken away only when its life ends.

**Ranges.** 1 February - 31 July and 1 October - 18 December 2026, four grids, one 500 $ deposit, fee 0.014 / 0.035 %. August - September and later days are not opened. Seen days: whatever is picked here is picked on them.

**Gate.** Bounce 2 % at 4 and 8 ms equals H-621's lots exactly, both ranges, four grids.

**Reading rule.** A bounce is better than 2 % if (a) at 8 ms it raises the $ and does not raise the largest fall, on BOTH ranges, and (b) at 4 ms its $ are not below 2 % by more than the noise band (95 %, 3-day blocks) on either range. Read order: largest fall (% of 500 $) and risk / reward first, then $; all / long / short; version 4 at 2 % beside every row. Nine bounce-and-delay rows against the base are looked at; no other cut.

**Beside the table.** (a) The delay curve at bounce 2 % and at the best bounce, 2, 3, 4, 6, 8 ms: $ and largest fall per ms (for a best bounce other than 1 % the 2, 3, 6 ms points are not measured: the cells above are all there are). (b) Stick by stick against 2 %: won back at 8 ms, flying at the arrival and what the refusal did, worse lots. (c) Sends a stick and a second; the exchange's order limits are not a subject now.
