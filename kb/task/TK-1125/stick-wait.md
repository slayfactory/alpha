# TK-1125 H-643: a shorter wait at the stop on the 3 - 5 % sticks

Owner: «выясни как удвоить прибыль без просадки или с малой просадкой» · «ну давай ещзе поищешь взлом для сокращения риска»

**Thesis.** The two lots that make the whole fall of the doubled variant (TACUSDT -46.3 $, PIEVERSEUSDT -42.2 $) were sold after the limit at the stop had waited its 100 ms in vain; sold at the market at once they lose 24.1 and 11.6 $. By 20 ms the limits have earned 91 | 86 % of all they earn on the sticks (critic), so a 20 ms wait keeps the gain and cuts the long tail. **False if** other sticks become the new worst lots, or the $ fall more than the fall does.

**Known against it.** On version 4's own lots a 20 ms wait gave 2 149 | 1 035 $ against 2 480 | 1 031 at 100 ms (`stop-slip.md`, «Waits and offsets»). The 3 - 5 % sticks have a nearer stop (1.25 % at most) and smaller sizes, so the wait is changed for them alone; version 4's lots keep 100 ms.

## Rows (written before any $ of a new row)

**Base D4** (`double-set.md`, the critic's cell): version 4 as frozen + list sticks S + still longs off the list, one 500 $ deposit, up to 1 000 $ out, an order at most 500 $, no coin brake, launch brake. Stored lots, no engine pass.

| row | the wait of the limit at the stop on a 3 - 5 % stick (S and still) |
|---|---|
| 0 ms | no limit: the market order at the send, the engine's stored exit |
| 10 ms | |
| **20 ms (named)** | |
| 50 ms | |
| 100 ms | the page's row; must give 10 000 \| 2 077 $ |

**The limit under a wait X** is the page's own (`assembly/read.rs`): sent at the trigger, it takes at its arrival if both the exit's print and the charged price are at the stop or better (no difference between the rows); else it rests X ms, filled by prints at the stop or better for the lot's size; the rest is sold by the market order sent after X, its price the book walk's sale at X + 2 flights against its sale at the flight, added to the stored net. Fees, charges, the take and the lots' entries are unchanged. A lot whose later sale the walk has not: the stored exit, counted by name.

**Check of the method before a new row:** the new walk's sales at 100 ms equal the stored walk's, lot by lot.

**Count first, no $:** stopped stick lots a grid by the ms from the limit's arrival by which it filled (at arrival, 0, 5, 10, 20, 50, 100 ms, never), both ranges, list and still apart.

**Printed for each row:** 4 ms, 3 ms, as in life with the order's way 0.6 and 1.5 ms; fall, bad case, risk-reward, $; all / long / short; the worst five lots; lots losing over 25 $ a grid; months of the named row; the stress «half of the fast winners missed».

**Reading rule.** The named row, 4 ms. It **works** if on February - July D4's largest fall comes to 8.5 % or less and the bad case to 9 % or less with the $ within 3 % of the 100 ms row (9 700 $ or more), and on October - December the $ are within 3 % (2 015 $ or more) and the fall is not larger. It **fails as thought** if other sticks become worst lots of the same size, or the $ fall by a larger share than the fall. The other waits are read as the shape of the lever, not as a choice. 17 days of October - December and February - July are seen: a candidate, not a find.

## State (30.12, paused on the coordinator's word: srv overloaded; no $ of any new row yet)

**Done.** The rows and the reading rule above. The code: `--sticks double-wait --stick-waits` (`assembly/read/waits.rs`, `rows/sticks/double/wait.rs`), glue `tools/p42/tk1125/stick-wait/run.sh`, CI green on 25134ceca. On srv `/tmp/tk1125-wait` (kept): H-639's lots unpacked (`lots/`), the built reader (`tgt/`), the stopped stick lots of both ranges cut out for the walk (`walkin/`: October - December 28 995 rows, February - July 65 554, four flights and four grids, every contract of the sticks' cells).

**Not done.** Neither walk finished (`walk-wait.tsv` of both ranges is empty), so no count of item 2, no price of items 3 - 4 and no reading of item 5.

**Left.** 1. `run.sh walk oct` and `run.sh walk fj` - or, narrower, a walk of the lots whose limit did not fill within the wait alone. 2. `run.sh read <range>` (gates: version 4 4 362 | 1 366 $, D4 at 100 ms 10 000 | 2 077 $), or those sale prices fed to the row replay of `t3/tk1125-fast-rows`. 3. The result on this page; delete `/tmp/tk1125-wait`.
