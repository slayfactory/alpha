# TK-1125 H-621: the four versions with the post-only rule an exchange has

Owner: «не забывай проверять себя в спеке на хуйню» · «какие то невероятные цифры. заливай сделки будем изучать их» · «меня интересует всегда просадка и риск ревард» · «убрать фиксированные 5% и сделать так, чтобы палки брались либо целиком, либо не брались, ну то есть, либо не входили с лимитками там, где палка ещё летит».

## Plan and reading rule (pushed before any $)

**Claim.** The engine refuses a post-only send when the last print before its arrival is beyond its price; an exchange refuses it only when the other side's best quote crosses or equals it. So the engine drops orders that would rest while the stick still flies, and the stored $ of every version stand too high.

**Engine.** New value `bx=4` (`src/wickentry/blow.rs` `flight_fill`): a send that arrives rests unless it is on the crossed list (`--crossed-file`, `wickentry/crossed.rs`), whatever the last print says; it fills by the first print strictly beyond it. A listed send is refused and sent again, as under `bx=2`. The list is made from the new run's own sends against the stored books (`alpha-look bounce-grid --stage crossed`), and the new cells run a second time with it. `bx` 0 ... 3 unchanged.

**Gate.** In the same pass cells 1504 (live) and 6101 (near limit) as stored: their lots must equal the assembly's (`/data/tk1125/assembly/lots`), both ranges, four grids. A failed gate stops the reading.

**Data.** 1 February - 31 July and 1 October - 18 December 2026 (seen days), no other day. Four grids, fine step and every contract as the assembly reads them (the whole set it deals). 4 ms first; 8 ms after it is pushed.

**Versions** (`alpha-look assembly --versions`, one 500 $ deposit, stop / take / walk as in the assembly, lots of 1 February out): 1 base (live); 2 near limit 0.05 % short; 3 = 2 + the long on a still coin; 4 = 3 + the risk set and the limit at the stop, take none / a third / half at 2.5 %. Each on the new lots beside the same reader on the stored ones. Columns: largest fall of closed $ as % of 500 $, risk / reward (mean winning lot over mean losing one), $, won %, trades, worst lot; long / short; version 4 by month; version 4 less version 1 with its 95 % band by 3-day blocks.

**Reading rule.** The number is version 4 (half take), $ and fall %, new less stored, at 4 ms on both ranges. $ lower on both ranges: the claim holds and the new rows are the ones to quote. $ not lower on either range: the claim does not hold as a level. In between (one range lower): it is noise-sized and both tables are shown. The direction of every row against the others is read from the new tables only.

**The flying stick.** Lots whose arrival the last print is beyond (the stored rule would have refused the send) beside the rest: $ per lot, won, stopped, how far the price went on after the fill, and what the robot knows at the send (ms since the extreme, blow size, speed of the last 100 ms, whether the print is already beyond at the send) and how soon after arrival they filled (a cancel needs one flight). A mark counts as telling them apart only if it differs the same way on both ranges; description, no rule chosen.

**Prediction** (from `bounce-grid.md` § the quote: the print rule refuses about 5 % of sends and the replay lowered every level by 6 - 8 %): version 4 at half take makes 4 000 - 4 300 $ on February - July (stored 4 404) and 1 270 - 1 380 on October - December (stored 1 383); falls within 3 points of the stored; the flying lots win less and are stopped more than the rest.

**Check of the claim itself** (item 6): ten refused-by-print sends by hand, five a range, with best bid / ask and prints around the arrival, and the exchange's public rule for a post-only order.
