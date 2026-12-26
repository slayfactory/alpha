# TK-1125 H-601: three risk levers in one book (seen days 1.10 - 18.12.2026)

Owner: «я про новое. что снизит рисковую нагрузку» · «на сайт сделки выведены новые?» · «рычаги на снижение риска есть?» ·
«мы щас ищем взлом для вот этой стратегии где купить в конце палки так чтобы ебало себе не сломать если что»

## Plan, frozen before any joined number was read (26.12.2026)

Descriptive: no verdict word. Drops: none.

**Thesis.** Three levers that cut the loss were each read alone. They act at different moments (before the fill, on the size,
after the fill), so together they should cut the fall more than any one of them, and more than live simply traded smaller.

**Base** = cell 3404 (live 1504 on one clock: no stop sent before the news of the fill), the site's book «Мелкий шаг».
**Days** 1 October - 18 December 2026, grids 0 / 250 / 500 / 750 = one sample, $ = sum / 4. LYNUSDT out.
**Steps**: fine step (price step of the day before under 0.01 % of the price) and every contract.

**Levers, nothing tuned:**

| key | when it acts | the rule |
|---|---|---|
| L, order life 1 s | before the fill | cell 1504 with `bl=1000` instead of the MACD life, on the base's one clock (cell 3405, `book stop-news` 4 / 4). The engine run is stored (new-days, cell 9430) |
| S, size | on size | size × min(1, $ behind the extreme / border). $ behind = the book's $ between the extreme and our stop, in the last book stamped before the send. Border 50 067 $ short, 35 425 $ long. A lot with no book, or with the stop past 10 % of the best price, keeps its size; counted |
| T, take | after the fill | a reduce-only limit for half of the lot at 2.5 % our way (rounded away from the entry to a whole price step), sent at the news of the fill (fill + 4 ms), 4 ms of flight (stands at fill + 8 ms). Filled only by a taker's print a full price step beyond it, no more than the printed $. The rest leaves by the stop or the MACD colour as stored. Walked together: the take can fill on any print before the rest's exit fill (`t < t_out`), the exit's flight included |

**Money.** 5 $ of risk a lot (the engine's size), at most 500 $ standing, granted in the order of the fills inside a grid; a taken
half frees its $ at the take. Fees 0.014 % maker (entry, take), 0.035 % taker (exit). Exit price = our own side's, as stored.
No minimum order size; lots under 5 $ after S are counted.

**Rows:** the eight on / off combinations: base, L, S, T, LS, LT, ST, LST. **The set for the site is LST (all three), chosen now,
whatever the rows say.**

**Gate, before any reading** (a failed gate stops the work):
1. all off: the lots equal the stored base lots (`one-clock/out/f1/lots.tsv`) lot for lot;
2. each lever alone reproduces its own page within 1 %, or the difference is explained row by row:
   L - `life-flight.md`, 1 s at 4 ms: 286 lots, 178 % of 500 $, fall 8.2 % (fine step);
   T - `exit-ahead` (critic's row): half at 8 ms, 906 $, minuses -823 $ (its take stops one flight before the exit: read both ways);
   S - `behind.md`, on its own lots and walk (recheck 1700, mended): every contract fall 151 -> 102 $, fine step 42 -> 40 $.

**Read** for each of the eight, fine step and every contract, each all / long / short: $ and % of 500 $; largest fall $ and %
(per grid, by exits, mean of four); trades; won %; mean plus over mean minus; Sharpe (daily, GMT+4); sum of the minuses; worst
trade; worst day; worst 7 days; МПП / МПУ; by month. Beside each:
- (a) live made smaller until its fall equals the row's: live $ × row fall / live fall. A lever is worth something only above it.
- (b) paired difference to the base, 3-day blocks drawn with replacement (4 000 draws, seed 1), 5 / 50 / 95 %.
- (c) everything without 22 - 24 October (fills of those study days out).
- (d) 2x size without reinvesting: fall % of 500 $ by closed trades, and the deepest open mark under the highest closed balance.

**Only after the rows above are pushed:** 19 - 25 December for LST and the base, apart; nothing chosen on them.
No day after 25 December and none before 1 October.
**Site:** LST, grid 0, 1.10 - 25.12, name «Меньше риска», staged page only; `index.html` unchanged.
