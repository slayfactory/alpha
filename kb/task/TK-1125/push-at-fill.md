# TK-1125 H-605: does the push still run when a late fill comes

Owner: «ключевая задача — это убрать фиксированные 5% и сделать так, чтобы палки брались либо целиком, либо не брались, ну то есть, либо не входили с лимитками там, где палка ещё летит» · «таймер мне совсем не нравится» · «оч сильно изучи… поверхностные выводы ложно положительные ложноотрицательные не нужны»

## Written before any number

**Thesis.** See: at a fill 50 ms and more after the blow the last prints still press against us (or have stopped). Do: keep the limit only while the press is over. Why: what comes back to our limit late is another push (the critic of H-602: these lots are 53 - 54 % of the minuses and 9 / 20 % of the $); if that push has force the stick is not over. **False if** the marks do not split the late lots on both ranges; then H-602's clocks stay as they are.

Nothing is dropped and nothing is chosen for live: a mark on stored lots. Backtest.

**Lots.** Cell 3404 (one clock, 4 ms), as H-602 reads it: four grids / 4, one 500 $ deposit a grid, fine step and every contract. «Late» = filled 50 ms and more after the blow (`t_in - t_blow >= 50`); the lots filled sooner stand beside as a check. The BABYUSDT lot is out and shown apart. Ranges: 1 February - 31 July («new») and 1 October - 18 December («seen»). No day after 25 December.

**The moment T** a mark is read at. Main: fill less 4 ms (the last moment a cancel could still leave). Beside: fill less 10 ms. Ceiling: the fill. A mark uses only prints stamped before T. As the engine does for the entry, the robot is taken to know a print at its stamp; a feed delay is not modelled.

**«Against us»** = a taker's trade in the blow's direction (a short: a taker's buy; a long: a taker's sell).

| mark | what | the thesis says worse when |
|---|---|---|
| **A100 (main)** | share of the $ against us among all $ of the last 100 ms | high |
| A20 | the same, 20 ms | high |
| A300 | the same, 300 ms | high |
| Q | ms since the last new extreme of the return | low (the push is running) |
| V | speed of the return, % a second | high |
| M | $ traded since the bounce / $ traded in the stick | high |

- **The return:** it starts at the print since the bounce that stood furthest our way (the deepest point of the bounce). Its extreme is the furthest print since then in the blow's direction; a new extreme is a print strictly beyond it. V = the move from the start to the extreme, over the time between them (1 ms at least).
- **The bounce** = the print that sent the filled order. **The stick** = the $ of every print from 1 s before the 5 % print to the bounce.
- A window with no print has no share: such lots are their own group, outside the thirds. No print between the bounce and T: no Q, V, M, the same group.

**Borders:** the values at one third and two thirds of the seen days' late lots, for each set and each T, carried unchanged to the new days. High = at or over the upper border; low = not high and at or under the lower one; the rest is the middle. With many equal values a third can be empty; it is said.

**For each mark:** lots, R a lot (the stored $ before the deposit, 5 $ = 1 R), $ and minuses in the three groups, both ranges; R high less R low with its 2.5 .. 97.5 % band by 3-day blocks (4 000 draws); the same difference inside equal time from the blow to the fill (50-100-200-500 ms-1-3 s and over) and inside equal size of the stick (5-5.5-6.5-8 % and over), so that a clock under another name is seen. Long / short and months for the main mark.

**Reading rule.** The main mark at fill less 4 ms, fine step, late lots, **splits** when R high less R low has one sign on both ranges and its band leaves zero out on one of them at least. The thesis's sign is minus. Whether the split is more than a clock is read from the difference inside equal time, and said beside. The other five marks and the other two moments are described; none of them can take the main's place after the numbers.

**Only if it splits with the thesis's sign:** one rule as a cancel. From the send and from 50 ms after the blow, at every print: A100 at or over its upper border - the limit is taken back, 4 ms on the way; a fill up to then stays. The 50 ms is a clock, said as such. Read beside live, rule Z and the 1 s life: $, fall, minuses, trades on one deposit, months and sides; as many late lots dropped at random; live made smaller to the same fall.

**Count of rules read on these days:** 40 before this page (H-602). This page adds 6 marks at 3 moments (18 readings, one of them named) and at most one rule.
