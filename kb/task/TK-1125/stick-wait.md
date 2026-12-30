# TK-1125 H-643: a shorter wait at the stop on the 3 - 5 % sticks

The code of this page is not in the tree (the lever did not pay): tag `archive/tk1125-h643-stick-wait` (with the glue `tools/p42/tk1125/stick-wait/`); Chronicle L-1226.

Owner: «выясни как удвоить прибыль без просадки или с малой просадкой» · «ну давай ещзе поищешь взлом для сокращения риска»

**Thesis.** The two lots that make the whole fall of the doubled variant (TACUSDT -46.3 $, PIEVERSEUSDT -42.2 $) were sold after the limit at the stop had waited its 100 ms in vain; sold at the market at once they lose 24.1 and 11.6 $. By 20 ms the limits have earned 91 | 86 % of all they earn on the sticks (critic), so a 20 ms wait keeps the gain and cuts the long tail. **False if** other sticks become the new worst lots, or the $ fall more than the fall does.

**Known against it.** On version 4's own lots a 20 ms wait gave 2 149 | 1 035 $ against 2 480 | 1 031 at 100 ms (`stop-slip.md`, «Waits and offsets»). The 3 - 5 % sticks have a nearer stop (1.25 % at most) and smaller sizes, so the wait is changed for them alone; version 4's lots keep 100 ms.

## Result (30.12; the base, rows and rule below were written first)

All numbers measured on stored lots, seen days: FJ = February - July, OD = 1 October - 18 December 2026; $ on a 500 $ deposit; fall (largest) and bad case in % of 500 $.

**Word by the rule: the named row (20 ms) is not better than C.** The $ are within 1 % (-0.85 | +0.02 %), but the fall moves by 0.1 point, the bad case on OD is deeper (5.92 against 5.88) and it is under C under both stresses on FJ. The thesis is not met on C: there is no long tail left to cut.

| wait, 4 ms | $ FJ \| OD | fall % | bad case % | risk-reward | half of fast winners missed, $ | first ms missed, $ |
|---|---|---|---|---|---|---|
| 0 ms (market at once) | 7 659 \| 1 302 | 6.42 \| 7.91 | 6.48 \| 8.52 | 1.65 \| 1.61 | 3 729 \| 273 | 6 673 \| 1 028 |
| 10 ms | 8 132 \| 1 665 | 6.99 \| 5.93 | 6.99 \| 5.97 | 1.85 \| 2.01 | 4 302 \| 573 | 6 904 \| 1 094 |
| **20 ms (named)** | **8 101 \| 1 702** | 7.09 \| 5.88 | 7.11 \| 5.92 | 1.86 \| 2.03 | 4 291 \| 605 | 6 874 \| 1 095 |
| 50 ms | 8 143 \| 1 715 | 7.62 \| 5.88 | 7.62 \| 5.88 | 1.88 \| 2.06 | 4 338 \| 624 | 6 902 \| 1 092 |
| 100 ms (= C) | 8 170 \| 1 701 | 7.17 \| 5.88 | 7.21 \| 5.88 | 1.88 \| 2.04 | 4 367 \| 617 | 6 918 \| 1 094 |

**Why.** By 20 ms 70 | 68 % of the resting limits have filled. The other 30 | 32 % go to the market 80 ms earlier, and about 40 | 50 % of those would still have filled (44 of 117 | 28 of 57 lots a grid). The lots it saves are small under the 300 $ ceiling. The two lots of the thesis are already cut by the ceiling: PIEVERSEUSDT -31.2 $ under 20 and 100 ms alike, TACUSDT -28.5 against -28.8 $. On OD AINUSDT (-16.8 $ at 100 ms) leaves the worst five and POWERUSDT (-15.7 $) becomes the worst.

**The shape.** 10 ms is the only wait with a smaller fall on FJ (6.99, -0.18) at $ -0.5 %, under the 0.5 point the rule asks, and it loses 2 % on OD. The market at once (0 ms) lowers the FJ fall to 6.42 and costs 6 | 23 % of the $, with the OD fall 7.91.

**What works, and what next.** In $ every wait beats the market at once (0 ms). The lever against the fall here is the order's ceiling, already in C. The wait could matter again only if the ceiling were raised: the thesis's two lots were large at 500 $.

### Named row beside C, other roads ($ FJ \| OD, bad case %)

| road | 20 ms | C (100 ms) |
|---|---|---|
| 3 ms | 9 149 \| 2 224 (7.08 \| 6.20) | 9 199 \| 2 243 (7.16 \| 5.24) |
| as in life 0.6 | 7 698 \| 1 737 (7.77 \| 6.79) | 7 761 \| 1 763 (7.85 \| 6.68) |
| as in life 1.5 | 6 853 \| 1 395 (8.08 \| 7.57) | 6 940 \| 1 423 (7.98 \| 7.37) |
| as in life 3 | 5 487 \| 993 (9.72 \| 8.20) | 5 620 \| 1 031 (8.55 \| 8.05) |

Long | short at 4 ms, $: 20 ms FJ 5 843 | 2 258, OD 1 036 | 666; C FJ 5 893 | 2 277, OD 1 051 | 651.

Months of the named row, $ (C's): Feb 323 (346), Mar 708 (702), Apr 1 970 (1 993), May 1 650 (1 654), Jun 2 305 (2 315), Jul 1 133 (1 147), Oct 956 (936), Nov 413 (429), Dec 1-18 332 (337).

Worst five lots of 20 ms, $: FJ PIEVERSEUSDT -31.2, TACUSDT -28.5, FIOUSDT -20.6 (version 4), TAUSDT -17.3, ALCHUSDT -16.4; OD POWERUSDT -15.7, AGTUSDT -13.7, IRYSUSDT -10.3, KOMAUSDT -9.9, CVCUSDT -9.3.

### The count (stick lots a grid at 4 ms, any life up to 60 ms)

| | stopped | the limit took at arrival | rested | filled by 0 / 5 / 10 / 20 / 50 / 100 ms | not within 100 ms |
|---|---|---|---|---|---|
| FJ | 927.5 | 534.75 | 392.75 | 127 / 98 / 28 / 23 / 31 / 13 | 73 |
| OD | 336.25 | 159.5 | 176.75 | 81 / 29 / 6 / 4 / 18 / 10 | 29 |

### Checks

- The new walk's sales equal the stored walk's on every sale both hold: 22 896 (OD), 36 432 and 30 360 (FJ), 0 differ.
- The tables of the pass and the 100 ms tables are those of `fast-rows.md` byte for byte; C from them is 8 169.9 | 1 701.1 $.
- A later sale not walked: 0.75 (FJ) | 1 (OD) lot a grid at 4 ms; they keep the stored exit.
- August, September, 19 - 29 December and 2025 were not read.

Tables: `stick-wait/rows-<wait>.tsv`, `stick-wait/wait-count.tsv`; glue `tools/p42/tk1125/stick-wait/`; the walk's new sales on the box, `offload-srv-2026-12-28/tk1125-stick-wait-walk.tar.zst`.

## Base and rows (30.12, written before any $ of a new row; they replace the D4 rows below)

**Base C** (the critic's frozen cell): `d4 life=40 caps=300 room=500` - version 4 + list sticks + still longs off the list, an order lives 40 ms, every 3 - 5 % stick's order at most 300 $, at most 500 $ out in all, the room and «one lot a coin and side» judged at the send, launch brake. At 4 ms, February - July | 1 October - 18 December: 8 170 | 1 701 $, largest fall 7.17 | 5.88 %, bad case 7.21 | 5.88 %, risk-reward 1.88 | 2.04.

**Rows.** The wait of the limit at the stop on the 3 - 5 % sticks: 0 (the market at the send) / 10 / **20 (named)** / 50 / 100 ms (= C). Version 4's lots keep 100 ms. The limit and the later market sale are priced as written below («The limit under a wait X»).

**Reading rule.** The named row is better than C if, on both ranges, its $ are no more than 1 % under C, and the largest fall and the bad case are not deeper on either range and at least 0.5 point smaller on one; or its $ are 5 % above C on both ranges at a fall no deeper. And it stays above C under both stresses: half of the fast winners missed, the fills of the first ms missed. The other waits are the shape of the lever, not a choice. August, September, 19 - 29 December and 2025 are not read for this choice.

**Method.** `alpha-rows` (`fast-rows.md`) replays the rows. One walk of the books for the stick lots whose limit did not take at its arrival; the reader writes the lots' tables once a wait with the sticks' exits swapped. Checks: the 100 ms sales of the new walk equal the stored walk's lot by lot; C from the 100 ms table is 8 170 | 1 701 $ to the cent.

### Replaced: the D4 rows and rule (30.12 morning, no $ was read)

Replaced because the critic froze C (the ceiling and the 40 ms life already lower the fall), so a gain has to be shown over C, not over D4.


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

