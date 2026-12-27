# TK-1125 / H-606: the price step the exchange changed

Owner: «погоди. в этой страте же тоже фильтр по шагу цены? если да то проверь не менялся ли он внутри наших монет или у тех кого отсеяли».

**Rules and reading, written before this task's numbers.** Not blind: the coordinator's small script was seen first (169 of 573 coins changed in February - July; after a coarsening 219.5 lots a grid / +391.7 $ left out; the same coin fine against coarse +0.11 $ a lot [-0.54 .. +0.77] there, +1.51 [+0.25 .. +3.04] in October - December).

**Thesis.** See: after a run-up the exchange makes a coin's step coarser and the coin leaves the list (step of the day before under 0.01 % of the price). Do: keep it by the step it had before the change. Why: the coin is the same, so the step is a mark of the coin and not the cause. False if the lots it brings back are worse than the lots of the coins that stay, or the fall grows faster than the $.

## Data

- Stored lots of cell 3404 (live, 4 ms, one clock), every contract; an exit without a book is charged from cell 1504's walked lots; LYNUSDT out; $ = one 500 $ deposit a grid, four grids / 4. No engine run.
- Ranges: 1 February - 31 July 2026 and 1 October - 18 December 2026, read apart.
- Gate before any row: live on the fine step = 2 141.19 $ / 1 119.75 trades / fall 68.06 $, and 954.39 / 406.25 / 52.41.

## The step

- A day's own step: the coarsest 1 / 2 / 5 x 10^k that 80 % of the day's prints are multiples of (the engine's rule). A day with a 2 or 5 step is a mixed day: not a step.
- A change: two known days in a row with different steps. Its moment is read from the prints of those days: the split that best parts the prints on the coarser grid from those off it.
- False, named and not counted: the share off the coarser grid differs by less than 0.5 between the two sides (mixed day); the step returns within two days (a blip); the new step stands only on the coin's last day of prints while the range goes on (settlement).
- In force at a moment: the step after the last change before it. Changes before a range's first day are not known; August and September are not read.

## The books compared

- **Live as stored:** fine = the step of the day before over the entry price under 0.01 %.
- **Live, step in force:** the same with the step in force at the blow (a robot reads it from the exchange).
- **K:** step in force, except a coin whose step the exchange made coarser is judged by the step it had before that change (before the first of coarsenings in a row), until a finer change.
- **K without the coin that adds most;** **every contract**, with the BABYUSDT lot apart.
- A coin's listing day is counted apart.
- Columns: $, largest fall (of closed $ in a grid, mean of four), minuses, trades, won %, worst lot; by month (of the exit, GMT+4) and side. K against live made larger to K's fall: live $ x K's fall / live's fall. 95 % bands of K less live by 3-day blocks and by coins, 4 000 draws.

## Step or coin

- R = a lot's $ / 5, every contract, no deposit limit, BABYUSDT lot out; bands by coins.
- The experiment: changes that moved a coin across 0.01 % at the change's price. R of the coin's lots on the fine side against the coarse side, the same coin, each direction and both. Placebo: changes that did not move it across.
- Then every coin with lots of both kinds.
- Both again inside equal thirds of the day volume and of the day's range (high less low over low, minute bars), of the day before the blow.

## Reading (by range, rows only, nothing is closed)

- The thesis is **refuted** on a range if R of the lots K adds, less R of live's lots, has its whole 95 % band under zero, or K's $ are under live's $ made larger to K's fall. Otherwise: not refuted there.
- "The step is the cause" needs the fine side to pay more than the coarse side inside the same coin with the band above zero on both ranges.
