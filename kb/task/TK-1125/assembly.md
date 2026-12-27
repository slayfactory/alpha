# TK-1125 H-616: the assembly - the levers in one deposit

Owner: «ну ты продолжай» · «пока продолжай покать перекапывать» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии» · «хотяб верхнюю/нижнюю треть четверть пятую хз на сколько хватит идеи» · «просто поищи как бороться с такими пидорасами как сирен» · «ну и если у нас 5% стоп у нас должна быть сниженная позиция при этом».

## Written before any number of this page

**Thesis.** Each lever repairs another place (the near limit catches the turn at the extreme, the edge take keeps the small win, the limit at the stop cuts the tooth, the size cuts the thin book, the still line adds other coins), so in one deposit they add.

**Not blind.** Every lever was found on these days: the near limit among about 150 rows a range (`bounce-grid.md`), the take among 3 444 rows and 840 cells a range (`ms-saw.md`), the limit at the stop among 232 rows a range (`stop-slip.md`), the book size among the risk set's 8, the still line among about 150 rows of the critic's and `long-line.md`, the coarsened coin by H-606's rows. The sum is not a forecast.

**Data.** 1 February - 31 July and 1 October - 18 December 2026 (seen). Cells of one new engine pass (`tools/p42/tk1125/assembly/srv.sh`, the bounce-grid engine, cell 1504 equal to the stored fills): live and the limit 0.05 % short at 4, 8 and 16 ms of flight and signal; one clock copies by `book stop-news`; walked through the books as the honest look does. Lots of 1 February are out of every row (the still windows would reach 31 January); the gate with them in: live 2 141.19 $ / 1 119.75 / 68.06 and 954.20 / 406.25 / 52.41.

**One deposit.** 500 $ a grid, lots in the order of their fills, a lot is taken if it fits beside what still stands (a filled take frees its money at once); $ of a row = the four grids / 4, the fall = the mean of the grids' largest fall of closed $.

**Rows, one path; each adds one lever to the row above.** A lever at f ms of flight (4, 8; row 1 also 16).

| row | lever |
|---|---|
| 0 | live: the limit at the extreme, the list (price step under 0.01 % of the day before), long and short |
| 1 | + the one limit 0.05 % short of the extreme in place of live's (bounce 2 %) |
| 2 | + the whole lot's take at the saw's near edge on 4+ turns (turns 0.5 % in 100 ms known at the send; the edge = the lowest print back after the extreme known at the send, a long the highest), standing from fill + 2 f |
| 2b | the same place, second reading: the take half way to the edge, all lots (not carried into rows 3 ... 6) |
| 3 | + at the stop's crossing a limit at the stop price for 100 ms, then the market order |
| 4 | + size x min(1, $ in the book between the extreme and the stop / border), borders 35 425 $ long and 50 067 $ short (the risk set's S) |
| 5 | + a long outside the list on a coin whose minute closes of the 240 minutes before the stick's minute stayed within 10 %, with levers 1 - 4 |
| 6 | + the coin judged by its step before the exchange coarsened it, known the evening before (Ke; October carries February - July) |
| 6-N ... 6-Ke | row 6 less one lever at a time: what each is worth inside the set |

**Second path, added before any number (the critic of the edge take and the limit, `reviews/tk1125-critic-2026-12-27-saw-edge.md`: the best row so far).** The risk set here is the form of its gate (`stop-slip.md`): live's lots whose fill came within 1 s of the order, size x the book rule, a take on half at 2.5 %. It is not the engine's 1 s cell of `risk-set-feb-jul.md` (1 990 / 53 and 912 / 32 there).

| row | lever | gate, $ / fall, 4 ms |
|---|---|---|
| A0 | the risk set | 2 012 / 53, 905 / 25 |
| A1 | + at the stop's crossing a limit at the stop price for 100 ms, then the market order | 2 054 / 50, 959 / 22 |
| A2 | + the still-4-hours long beside, its stops by the limit too | 3 307 / 46, 1 284 / 29 |
| A3 | + the limit 0.05 % short in place of live's, on the list and on the line | - |
| A4 | + Ke | - |

All sixteen sets of {limit at the stop, line, near limit, Ke} over A0 are counted, so the best of A0 ... A4 less one lever at a time is among them. The gates are read with the lots of 1 February in.

**Row AM, named by the coordinator while the first pass of path A ran, counted in the next one.** The best A row with the risk set's part split by side: a long sells half at 1.5 R (R = the lot's stop distance), a short two thirds at 2.5 %, standing from the fill + 2 flights, the rest on the colour; the still line's lots whole. It is written on A2, A3 and A4; its gate is A2: 3 360 / 46 and 1 300 / 30 (`reviews/tk1125-critic-2026-12-27-exit-split.md` § 5).

**Three rules for both paths.** (1) A take stands no earlier than fill + 2 flights (live never sells before fill + 8 ms at 4 ms): the rows with fill + 1 flight are dropped; half way to the edge stays as 2b only and is carried no further. (2) "At live's fall" hides the size, so every row is also printed at one size for both ranges: as is, x 1.5 and x 2 (at most 500 $ a lot, with the number of lots at that ceiling): $ / fall / worst lot. (3) Every row less live gets bands by 3-day blocks and by coins, and its total without the three best coins; every month stands beside live's.

**How each order fills.**

| order | filled when |
|---|---|
| the entry limit (live's and the near one) | the engine's rule: a print a full step beyond the price |
| a send that would cross in flight (the last print before its arrival is beyond its price) | the exchange refuses it, the engine learns of it 4 ms later and sends again; no lot is dropped here, the refused sends are counted a cell |
| the take (the edge, half way, or 2.5 % on half) | standing from the fill + 2 flights; takers of the other side a full step beyond it, for no more coins than printed; cancelled at the exit |
| the limit at the stop | at its arrival whatever stands at its price or better; then takers of the other side strictly beyond, for no more coins than printed, until 100 ms |
| market (stop, exit, after the 100 ms) | the stored books walked with our size, f ms after the trigger |

**Amended before the numbers (the near limit's critic, two notes).** (1) The refused order stays with the engine's second send, as above. (2) Live may lose lots to the strict fill at an exact touch, so rows 0 and 1 are also printed with every exact touch filled for the order standing **at the extreme**: all of live's orders, and of the near limit's only those whose 0.05 % rounds onto the extreme itself (coarse price steps). Row 1 less "0, touches filled" is the lower edge of what row 1 is worth. The engine is the bounce-grid one (8cbdf80ab) with that one key added (`assembly/engine-touch.patch`); cell 1504 must still give the stored fills. The lots and orders of every cell stay on srv under `/data/tk1125/assembly/lots/`.

**For every row:** $ / fall / won % / trades / worst lot / longest losing run (the worst of the four grids) / months in plus, long and short apart (the dealt lots split by side), both ranges; **$ at live's fall with one factor for both ranges** (each size x k, at most 500 $ a lot, the deposit dealt again; k = the smaller of the two ranges' factors that bring the row's fall to live's); SIRENUSDT's own $ and fall.

**Reading rule.** A lever **pays** when the row with it makes more at live's fall than the row without it on both ranges; the assembly **beats live** when at live's fall it makes more than live on both. No row is chosen for live.
