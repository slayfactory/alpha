# TK-1125 H-640: a larger order while the deposit stands near its top, the brake below it

Owner: «выясни как удвоить прибыль без просадки или с малой просадкой» · «или приблизиться к удвоению» · «ты куда то не туда свернул. опять взлом системы за счет риска» · «что угодно кроме можешь юзать как взлом системы но не просадку»

Frame: `double.md` (row 2; it binds). Thesis: the fall is made by rows of losses on one evening, not by single lots, so size taken where no row has begun buys $ cheaper than size everywhere; false if the plain larger order with the same brake earns as much at the same bad case.

## The rule and the cells (written before any $ of a new row)

**State.** Fall = top of the closed $ so far less the closed $ now, % of 500 $, over the pieces closed by the send (the brake's own sum). No clock, open lots not counted.

**Order** = version 4's size x g:
1. the launch brake first: half from 4 % until under 2 %, a quarter from 7 % until under 3.5 % (g = 0.5 or 0.25);
2. else g = k while the fall is under u;
3. else g = 1.

**Cells:** k in 1.25 / 1.5 / 2, u in 1 / 2 / 3 %. **Named: k 1.5, u 2 %.**

**Beside:** plain k everywhere with the same brake (k 1.25 / 1.5 / 2); the brake moved (half from 3 % until under 1.5 %, a quarter from 5 % until under 2.5 %; «off» at half of «on», as the launch form) with k 1.5 and 2, plain and while under 2 %.

**A larger order is a real one.** b = version 4's order (at most 500 $). The order sent at g > 1 is s = max(b, min(g x b, the $ that traded against it in its second x the size rule, 10 % of the $ printed beyond its price within 100 ms)). The part up to b keeps the ruler's own assumption; only the part above it must be filled. Printed: mean g asked and mean s / b filled.

**The exit at the larger size.** The lot's result per $ = the stored result per $ + (the counter's result per $ at s − at b), both by `sitecount`'s count (book walked at that size, take and limit at the stop with 10 % of each print, as in `size-plan.md`). At s = b it is the stored result to the cent.

**Deposit.** A lot is taken when the ruler would take it: b (braked: b x g) fits into the 500 $ of ruler orders held. The lots are so the ruler's own; the real $ out is at most 2 x 500 = 1 000 $; the most that was out is printed. SET: the same rule, one lot a coin and side between the two streams (`small-sticks.md`).

**Books:** version 4 (a third, 4 ms) and SET (version 4 + the 3 - 5 % sticks). Days February - July and 1 October - 18 December 2026. LYNUSDT out, fees 0.014 / 0.035 %.

**Gate:** g = 1 gives 4 362 | 1 366 $ on version 4 and about 7 778 | 1 865 $ on SET.

**Measures.** Largest fall % of 500 $, risk-reward, $; all / long / short; months; worst lot; longest losing run; $ without the ten best sticks and without the best coin; lots; mean order; most out. **Bad case** = one in twenty of 4 000 redraws in 3-day blocks, the brake and the state replayed in every redraw (`brake.md`).

**Not risk in disguise.** Each row stands beside the plain larger order (same book, launch brake, same fill rule) at the same bad case. The row **beats** it when its $ are larger on both ranges. *Changed after the first read (30.12), a repair:* the first count found k by bisection, which assumes the bad case rises with k; with the brake it does not (plain 0.83 and 1.12 gave the same bad case), and the weaker k flattered the cells. Now the twin is the plain k of 0.50 - 2.00 (step 0.01) that earns most at a bad case no larger than the row's. The paired draws are counted only where the row earns more than its twin, and for the named cell.

**Paired draws** (`small-sticks.md`): the range's days redrawn in blocks, the same days for the row and for its plain twin; in each draw $ and the bad case (that draw's own blocks redrawn) are counted anew; the mark is the share of draws with more $ per $ of bad case. 1 000 draws of the days, 100 inner draws a grid. 80 % on the range that did not choose, over 50 % on the other.

**Choice.** On February - July: among the nine cells with small fall (`double.md`: fall 8.5 % or less, bad case 9 % or less, risk-reward 1.8 or more), the one with the largest $ above its plain twin, in %; none small: the same over all nine. Read on October - December; then the mirror.

**Random control.** The cell's own number of enlarged lots (a grid) are enlarged at random moments instead (the brake still first), 200 draws: the share of draws the cell beats in $ per $ of largest fall, and the random $ and fall in the middle. Says whether «near the top» knows anything.

**Money growth** (only for the best row and the ruler): all profit back in until the deposit is 1 000 $, then fixed; the order and the deposit's room grow with it (a loss below 500 $ shrinks it); the brake counts each result over the deposit its order came from. Fall in % of the running top, risk-reward, $.

**Roads.** 4 ms first; then 3 ms for version 4 (stored lots of `neighbours.md`) and as in life.

**Not seen by construction.** Our larger order's effect on the tape and on the queue; two orders of one coin in one second sharing the same prints.

## Item 7: an order ceiling and a size by stop + slip, on SET (rule written before its numbers)

Added by the coordinator after the first table: on SET every k above 1 only made one lot deeper. The risk a stop does not see is the slip, and it grows with the $ of the order; the short sticks have the shortest stops and so the largest orders.

**The ceiling was seen from one lot, so February - July cannot test it; October - December and the bad case without that lot can.**

- **a.** S's order at most c = **250** (named: a sale 10 % off the entry costs 25 $, near version 4's worst lot), 300, 400 $; version 4's lots untouched.
- **b.** the same ceiling on both streams.
- **c.** size by stop + slip: each order x m x (stop + fees) / (stop + fees + s). s = one number for all lots, the mean slip beyond the stop (loss above the stop and the two fees, at least 0) on February - July's stopped lots of SET; m = one number, so that February - July's mean version-4 order of the lots of SET stays as it is; both carried to October - December. A lot made larger must fill as above.
- **Each alone with the launch brake**; then a at 250 $ with the named states for both streams: k 1.25 u 2 and k 1.5 u 2, S's order at most 250 $ after k.
- A lot made smaller holds less of the deposit (the freed room is the point); the ruler's lots are unchanged by this.
- Beside each the plain twin, the paired draws where the row earns more than its twin, the mirror, the worst five lots of each row, and on February - July the same rows with the ruler's worst lot's stick taken out of the book (`SET-x`).
