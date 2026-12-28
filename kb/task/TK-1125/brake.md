# TK-1125 H-635: the brake, and the line at which the robot is switched off

Owner: «ну давай ещзе поищешь взлом для сокращения риска и наверно все будем думать над запуском в прод» · «13% просадка мне не нравится» · «меня интересует всегда просадка и риск ревард» · «таймер мне совсем не нравится» · «только если пробуешь не упарывайся жестко. сначала мвп собирай»

Thesis: H-634 showed that no third of the sticks loses, so choosing sticks cannot cut the fall; what is left is the size after losses, and knowing early that the live robot is not the backtest.

Base (the ruler): version 4 with a third, repaired stop charge, 4 ms: 10.1 % / 1.96 / 4 608 $ (February - July), 9.5 % / 2.12 / 1 477 $ (1 October - 18 December). Stored lots (`/tmp/tk1125-po/{fj,oct}/new4`; 8 ms: `new8c`); no engine pass, no signs. Days February - July and 1 October - 18 December 2026 (seen); no other day. LYNUSDT out. Fees 0.014 / 0.035 %. **Gate:** the new dealing with no brake gives 4 608 and 1 477 $.

## A. The brake (four rows, fixed and pushed before any $; no clock)

A grid is one 500 $ deposit. The fall is from the last peak of its closed $, % of 500 $, looked at after every closed piece. An order's size is set when it is sent. Open lots are not counted.

| row | on | what it does | off |
|---|---|---|---|
| a1 | fall 4 % and more | next orders half | fall under 2 % |
| a2 | fall 6 % and more | next orders half | fall under 3 % |
| a3 | fall 4 % and more | no orders | version 4, followed on paper, has won back half of it (ours, below) |
| a4 | fall 6 % and more | no orders | the same |

- a3 / a4, «half of it»: the top is paper's closed $ at the trip plus the real fall there; the low is paper's lowest since; off when paper stands half way back from the low to the top. After letting go the fall is counted afresh from the closed $ of that moment (else the row would trip again at once).
- **Against:** version 4; version 4 at the flat share of every order that gives the same $ (is the brake more than a smaller size?); the same number of lots cut at random (halved for a1 / a2, not sent for a3 / a4), 500 deals.
- **Bad case** = one in twenty of the largest falls over 4 000 redraws of 3-day blocks of the range; **the brake is replayed inside every redraw** (lots moved with their block, dealt again, paper with them). Random deals: 1 000 redraws each.
- **Kept:** $ per $ of the largest fall above version 4's in 80 % of the paired redraws on both ranges.
- **What it costs in the best stretches:** after each of a grid's three largest falls of version 4, from its low until version 4 is back at the peak (or the range ends), version 4's $ less the row's.

| table | columns |
|---|---|
| rows (all, long, short; both ranges) | fall % / risk-reward / $ first; bad case $, $ per $ bad; won, worst lot, longest losing run, trades; months |
| reading | $ per $ of bad case; paired share over version 4; share of random deals under; the flat share |
| best stretches | $ left out after falls 1, 2, 3 |

## B. The switch-off line (a table, no choice)

- **A lot = a stick** in one grid; the four grids are four readings (the line is the mean of the four), not four times the sample.
- Redraws of version 4's own lots by the 3-day blocks, 4 000 a grid: after 20, 50, 100, 200, 300 lots and after 7, 14, 30 days. February - July, October - December, and both together (a block from a range in proportion to its days).
- **Lines** (only one draw in 20 and one in 100 is worse): $; largest fall from the peak, % of 500 $; longest losing run; mean slip beyond the stop of the stopped lots, % of price; won %; share of lots stopped within 13 ms of the fill; share of sent orders that filled.
- **Slip beyond the stop** = the loss of a stopped lot above its stop's distance and the two fees, at least 0. **Stopped within 13 ms** = the stop's sale of the stored run at most 13 ms after the fill. **Fill share** = orders filled / orders sent by the cell (every order of the engine).
- **The bad side of a figure:** $ and won % and fill share low; fall, losing run, slip high; the share stopped within 13 ms either side (one draw in 40 at each end).
- **The eye of it**, two robots that are not the backtest: (1) version 4 at 8 ms (stored lots); (2) limits fill at 70 % of the backtest's fills, the missing ones all taken at random among winning lots (the losing ones always fill).
- For each figure: the fewest lots (step 10, to 1 000) after which the one-in-20 line of the 4 ms backtest calls the robot in half of the draws, and in 80 %. The figure that needs the fewest goes first on the page of the launch.

**Drop basis.** a3 / a4 do not send orders while off: those lots are counted and the result with and without them stands side by side (the row and version 4).
