# TK-1125 H-607 / H-608: the size of the bounce, and a small grid of limits around the extreme (В-384)

Owner: «поэкспериментируй с вот этими 2 процентами. попробуй поменять размер от 1 с небольшим шагом» · «попробуй вместо одной лимитки на двух процентах раскидывать сетку маленькую например 03-05-07 со входом заранее чтобы если уходило без нас но прям впритик к нам то забирало хотя бы одну лимитку или 2. В общем поэкспериментируй по разному чтобы сетка была внутри диапазона 2(или сколько выберешь процентов), либо чуть снаружи»

Added before any number: «кстати для того чтобы это протестить я думаю что можно попробовать развести лонг и шорт. глянь как по разному у них выглядят кривые, и возможно как раз вот эта штука - маленькая сетка поможет лонгу брать хотя бы микроприбыли» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии»

**So live is the ruler here, not the thing on trial.** The report opens with the best working variant for long, for short and for both, then why it pays, then one caveat. A row that pays by blows live never fills is a find even when its own $ are smaller: it can stand beside live.

## Plan, written before any $ of these rows

**Thesis.** See: live waits exactly at the extreme, and a return that turns just before it leaves us with nothing. Do: send at a smaller or larger bounce, and stand a little short of the extreme (or a little beyond it) with a small grid. Why: the blows that turn early are the good ones (`deeper-limit.md`: the 188 blows a grid that turn before 1 % beyond earn 1 515 $, 7 of 100 stopped). **If false:** the new blows bring less than what the shared blows lose by the worse price and the farther stop.

**Known before.** `bounce-flight.md`: bounce 0.5 - 3 % on 1 Oct - 18 Dec. `short-of-extreme.md` (PS-1515, the same days): one limit 0.1 % short +61 $ (not told apart), 0.3 % -96 $ [-299; +87], 0.5 % -349, 1.0 % -707, fine step; PS-1515 named no second pass with another X on these days. The owner's order В-384 asks for it; so on October - December these rows are a second look. New here: the small steps, February - July, grids, long and short apart.

**Cells.** 4 ms in and out, all else as live (1504). `bb` = the bounce, `bo` = the limit's offset, % beyond the extreme, under zero short of it.

| set | bounce, % | offset, % |
|---|---|---|
| a | 1.0, 1.2, 1.4, 1.6, 1.8, 2.0, 2.2, 2.5, 3.0 | 0 |
| b | 2.0 | -1.5, -1.0, -0.7, -0.5, -0.3, -0.15, +0.15, +0.3, +0.5 |
| c | 1.0, 1.5, 3.0 | -0.7, -0.5, -0.3, +0.3 |

Engine `alpha-wickentry.86e118ae` (PS-1515's build, commit 8cbdf80ab): the frozen `1ac79503` refuses a `bo` under zero; cell 1504 of the used one is gated against the stored fills. One clock (`book stop-news` 4 / 4), warm books, the walk and charge of the honest look. 1 February - 31 July and 1 October - 18 December 2026, four grids. **Gates:** cell 1504 equal to the stored fills on every grid; one clock 2 141 $ / fall 68 and 954 $ / 52. Before any $: two blows of the prints by hand, that a negative `bo` stands, is refused and fills where it should.

**Grids** = sums of single cells in one 500 $ deposit a grid of the mean of four; all parts filled and stopped = 5 $ with fees. Each part has its own stop and exit (that is what the cells give).

| name | offsets, % (equal parts) | bounce, % |
|---|---|---|
| G1 (his) | -0.3, -0.5, -0.7 | 1.0, 1.5, 2.0, 3.0 |
| **G2 (named row, bounce 2)** | 0, -0.3, -0.5, -0.7 | 1.0, 1.5, 2.0, 3.0 |
| G3 | -0.3, 0, +0.3 | 1.0, 1.5, 2.0, 3.0 |
| G4 | 0, +0.15, +0.3, +0.5 | 2.0 |
| G5 | 0 (half), -0.3 (half) | 2.0 |

**Long and short are two strategies:** every surface and grid also for long alone and short alone, each with its own 500 $ deposit, against that side's live row. The named row for long is G2 at bounce 2 %, as for all.

**Beside live** (what an inner order adds): live, plus a part at each short offset standing beside it with its own risk, 2.5 $ and 5 $, in one deposit. Two readings: the order as it would really stand (it fills on shared blows too), and only the blows live never fills (a split of the money, not a rule: at the fill it is not known).

**Rows' columns:** $, % of 500 $, largest fall, sum of minuses, trades (positions, not parts), won %, mean win / mean loss, R a trade, Sharpe by days, worst, months; difference to live with its 95 % band by coin-days; fine step (the book) and every contract. New, shared and lost blows, count and $.

**Near misses.** Live's orders never filled: how many came within 0.15 / 0.3 / 0.5 / 0.7 / 1.0 / 1.5 % of the price while the order stood; what paid from there = the lots of the cell that stands that far short, on those blows, split by filled within 50 ms of the blow or later.

**Long's flat stretch (early November - mid December).** First the counts by month and side: sticks, orders sent, filled, never filled within 0.15 / 0.3 / 0.5 / 0.7 / 1.0 %, and what paid. Few orders sent = no grid helps; orders missed by a little = the inner limits show new blows in just those months.

**Takes on the inner parts** (long first): half of each inner part taken at 0.5 / 1.0 / 1.5 / 2.5 % from its own price, the rest by the live exit; from the stored lots and their prints, no new walk.

**Mix row:** the best-explained long setting with the best-explained short one in one deposit. Both picked on these days by me: a candidate at most.

**Second step:** then at most 8 further cells around the best place, one line each written here before they run.

**Attack:** without the three best coins; without 23.10 19:55 - 24.10 01:30; the BABYUSDT lot of 5 June (its loss is not known) out of every row; how much of a gain sits in fills within 1 ms of the order's arrival; the neighbour step's sign; the count of rows read.

**The bar, as an information line:** a row is better than live when its band to live is above zero on both ranges, or it keeps 0.95 of live's $ with the fall or the minuses smaller by a quarter on both. It is not the report's conclusion.

**Prediction** (fine step, before any number of these rows):
- Bounce curve: flat from 1.4 to 2.5 %; 1.0 % under it; 3.0 % fewer trades and fewer $.
- One limit short: -0.15 about live's $; from -0.5 clearly under, on both ranges.
- G1 under live on both ranges. G2 at 0.9 - 1.0 of live's $, its band crossing zero; not above by the bar.
- Beyond the extreme (+) under live.
- Long alone: G2 not above long live; its new blows add a little on every contract, about nothing on the fine step. Short alone: the same, with less added.
- Long's flat stretch: fewer blows against us (rises) are sent in those weeks; the count of orders, not the misses, explains most of it.

## Hand check before any $ (cell 6012: bounce 2 %, 0.5 % short of the extreme; prints of grid 0, October - December)

| blow (1000000BOBUSDT short) | order | what the prints show |
|---|---|---|
| 1790828192222 | 0.015000, extreme 0.01507 (0.46 % short after the tick) | arrives 6 ms after the blow above the market (last 0.01488), rests; the high stays at 0.01499 or under for 181 ms; fills 622 ms later on a print of 0.01502. Live's order at 0.01507 was never filled (`wave`) |
| 1791183848972 | 0.027860, extreme 0.028 (0.50 % short) | the first send was crossed in flight and refused; the second arrives 12 ms after the blow (last print of that ms 0.02597), rests, fills 1 ms later on the way to 0.02868 |

So a `bo` under zero stands, is refused when the price is already past it, and fills only on a print a step beyond it.

## Second step, written before its run (after the first step's $ were read, so picked on seen days)

Best place of the first step: the limit 0.15 % short of the extreme at bounce 2 % (above live on both ranges, long and short). Eight further cells around it, one line each:

| id | bounce | offset | why |
|---|---|---|---|
| 6101 | 2.0 | -0.05 | is the gain a slope from the extreme or a step |
| 6102 | 2.0 | -0.10 | the same; PS-1515's own offset |
| 6103 | 2.0 | -0.20 | between -0.15 and -0.3 |
| 6104 | 1.0 | -0.15 | the far end of the bounce curve |
| 6105 | 1.5 | -0.15 | an earlier send at the best offset |
| 6106 | 1.6 | -0.15 | the bounce with the most $ at the extreme on October - December |
| 6107 | 1.8 | -0.15 | between |
| 6108 | 2.2 | -0.15 | a later send |

And two grids of stored cells, no run of their own: G6 = half at the extreme, half 0.15 % short; G7 = the whole lot 0.15 % short; each with the takes of 0.5 / 1 / 1.5 / 2.5 % on the inner part. Control row of the first step: live plus a second lot at the extreme (`live+0:5$:beside`), what the added size alone does.
