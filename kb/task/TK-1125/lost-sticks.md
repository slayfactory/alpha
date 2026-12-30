# TK-1125 H-645: where C's small sticks lose

Owner: «меня интересует всегда просадка и риск ревард» · «ну давай ещзе поищешь взлом для сокращения риска» · «таймер мне совсем не нравится».

**Thesis (written before the count).** The small sticks win less for each loss than version 4 (72 days: risk-reward 1.64 against 1.87) because **one** kind of exit loses more per lot, not because every exit is a little worse. **False if the gap is spread evenly over the kinds.**

This is a count: no rule is run, no verdict. Days read: February - July and 1 October - 18 December 2026 only (FJ | OD). The 72 days and 2025 are not read.

## Rows and columns, written before the numbers

- **Lots:** the lots C (`d4 life=40 caps=300 room=500`, judged at the send, 4 ms) takes on its real path, four grids; counts and $ are a grid (the sum of the four / 4). Version 4 alone (`v4`) is read beside as the reference.
- **Groups:** version 4's lots on the list's coins; version 4's still lots; the small sticks on the list's coins (S); the still sticks. Each long / short / all.
- **Kind of a lot, one each, in this order:**
  1. `take`: the third at +2.5 % filled (whatever closed the rest);
  2. the engine's exit of the lot is the stop (`fills.tsv` `how` = 4), split by how the reader sold it: `stop-at-once` (the limit took at its arrival: the stored market sale), `stop-rested` (the limit rested and filled within its 100 ms), `stop-market` (sold at the market after 100 ms, a partly filled limit included);
  3. `colour`: the engine's colour exits (`how` 30, and 36 = the colour break with the position in minus);
  4. `other`: the rest (end of the tape, netted).
- **The stop's split:** the trigger is `t_out_ms - mx_stop_gap_ms`; the reader's sale at or before trigger + 105 ms = rested and filled, later = market; equal to the market sale in time and $ = at once. No stop is inferred from a lot's $.
- **R** of a lot = its $ / (its $ size x its stop distance, the engine's `rr-lots.tsv` `r_pct`): the stop distance is 1 R, fees are inside.
- **Table 1, a kind a row:** lots a grid, won %, $ won, $ lost, the middle and the tenth-worst loss in R and in $, share of all lost $, risk-reward (mean winning lot / mean losing lot, the program's) with that kind left out (the lots are taken out of the sum; the brake is not replayed).
- **Table 2, the gap:** C's risk-reward against version 4's alone, as a sum over the kinds: for each kind its share of the lots and its $ loss per losing lot against version 4's; «closed» = C's lots of the kind lose per losing lot what version 4's lots of that kind lose, the counts kept: the risk-reward and the $ that gives. Also the same in R, so that the sticks' smaller order does not hide the loss. The gap is «carried by one kind» if closing it alone gives at least two thirds of the gap on both ranges, «spread» otherwise.
- **Table 3, before the send (only for the kind that carries the gap, or for the worst two if it is spread):** blow in %, stop in %, the blow's largest 1 s move and ms from its first 5 % print to the bounce, hour (GMT+4), list or still, side, minutes since the coin's last stick (candidates of the same grid): the middle of the lots of the kind beside the other lots', both ranges. Named only what splits the same way on both ranges; the number of looks is given. $ in the book, the spread and the day's volume are not in the stored files: not counted unless a stored source is found.
- **Rules:** at most two, proposed only, none run: testable on new days, no timer, no holding of losses, no bigger size; with each, the winners it would cost by the count.

Program: `alpha-rows --lots` (the dealt lots) and `lost-sticks` (`looks/lots/src/bin/lost-sticks.rs`, the join with the engine's files and the tables), on the stored tables and `box:offload-srv-2026-12-28/tk1125-double-set-lots.tar.zst`; no engine pass.
