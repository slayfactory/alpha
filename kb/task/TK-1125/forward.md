# TK-1125 H-619: the forward of the levers - chosen on October - December, read on February - July

Owner (an order): «ну кстати чтобы это не было подгоном признаков ты можешь подогнать на октябрь декабрь и форвард сделать на февраль июль. сравним данные». Older: «напоминаю что мы ищем взлом а не опровержение предыдущей версии».

## Written before any number of this page (27.12)

**Thesis.** A lever that repairs a real leak is chosen again on October - December alone and still pays on February - July; one that fits noise is chosen and loses there.

**Seen before the rule** (from stored tables, said so): the still 4 h under 10 % is the best still row on October - December and gives 3 370 / 75 against live's 2 102 / 68; the near limit by plain income 0.15 % with bounce 1.6 gives 3 014 / 87; by the score no near limit; the risk set with the resting stop 2 059 / 91 against 2 141 / 68. The coordinator's quick look and mine; the choice below is made by code, not by hand.

**Ranges.** Fit F = 1 October - 18 December 2026; forward G = 1 February - 31 July 2026 (both seen). Closed days stay closed. The walk and books are the assembly's (`assembly.md`); lots of 1 February are out, as there.

**Score** (one for every family): $ of the set with every size times one factor at which its largest fall equals live's on the same days, in one 500 $ deposit a grid (at most 500 $ a lot), 4 ms, mean of the four grids.

**Choice.** Start from live. In each step every variant whose slot is still empty is added alone to the set; the one with the largest gain in the score on F is taken if the gain is above 0. Its 95 % band is by 3-day blocks of the daily $ difference of the two sized books on F (4 000 draws). The path **stops** at the first step whose best gain's lower edge is at or below 0; the path **without the stop** goes on until no variant gains, and is printed too. No February - July number is used in the choice.

**Slots and variants** (one variant a slot; a variant that is not computable is named below, not replaced silently):

| slot | variants |
|---|---|
| entry price | the limit 0.05 % short of the extreme in place of live's (bounce 2 %) |
| long on a still coin | 1 / 2 / 4 / 8 / 24 h x range under 5 / 10 / 15 / 20 % (20) |
| the stop's sale | limit at the stop price, waiting 20 / 100 / 500 ms then market; 100 ms with the price 0.25 / 0.5 / 1 % better or worse; the resting stop (the print of the crossing / the next one) |
| order life | filled within 1 s of the order (the risk set's L, read as a filter of the lots, as `assembly.md` does) |
| size | x min(1, $ in the book behind the extreme / border) (the risk set's S) |
| coin judged by its step | before the exchange coarsened it, known the evening before (Ke) |
| part taken early, long | a limit standing from the fill + 2 flights: 1.5 / 2 / 2.5 / 3 %, 1 / 1.5 / 2 / 3 R, the stick's largest 1 s move x 1 / 1/2 / 1/3, each for 1/3, 1/2, 2/3 or all of the lot, the rest keeps its stop; the saw's edge (all / half way, `ms-saw.md`, all lots) |
| part taken early, short | the same list for short lots |

**Added before any number (the reader being written).** As in `assembly.md`, the line's lots stay whole: the order life, the size by the book and the parts apply to the list's own lots only. The near limit, the stop's sale and Ke apply to both. The reader must first give A3, AM on A4 and S2 of `assembly.md` on both ranges (its gate).

**Added before its number (the owner: «меня интересует всегда просадка и риск ревард», «13% просадка мне не нравится»).** (1) Every table gives first the largest fall as % of the 500 $ deposit and risk / reward (the mean winning lot over the mean losing lot, $), then income; on both ranges. The score of the choice above stays. (2) **A second rule, one more row:** among all sets of up to three levers (one a slot), sizes as they are (no factor), whose income on F is not under live's on F, the one with the smallest largest fall on F (a tie: the larger income). The same rule on G is the mirror row. No forward number is used in the choice; the number of sets looked at is printed.

**Dropping conditions.** Drops: none new. The order life (L) removes lots (the risk set's own lever, H-601 / H-619 "ours"); the page prints how many with and without. The book size labels nothing and removes nothing but lots of size 0.

**Not computable from the stored lots** (their stored score on F is printed beside the path, linear rescale to live's fall): every near-limit / bounce cell but the 0.05 % one (the engine's lots of the other cells are deleted: the second limit 0.15 % short among them); the limit where the spread is wide; half of the stop on a jumping print; sizes by marks other than the book; parts whose rest goes to break-even or waits for the MACD histogram (Z1 / W / Z2), thirds plans, walked-book readings. A variant of that kind with a stored score above the step's best gain is named as "the next best taken".

**The forward.** The chosen set (the stop rule; and the path without it) on G against live and against the sets chosen by eye: A3, AM on A4, S2 (`assembly.md`): $, largest fall, $ at live's fall, won %, worst lot, months, long / short, SIRENUSDT, 8 ms, bands of the set less live by 3-day blocks and coins. Then the mirror: choose on G, read on F.

**How much is kept.** For the set and each slot alone (its best variant on F): (score(G) - live(G)) / days of G over (score(F) - live(F)) / days of F; beside it the median variant of the slot on G (does choosing beat a blind draw) and the place of the chosen variant on G among all the slot's variants.

**Rolling.** For each month from March to July, and October to December: choose by the same rule on all months read before it (October's choice: February - July; March's: February), trade that month; one line of $ and fall for the nine months against live.

**"Born when."** For each family the date and the days on which it was first read (git log, Chronicle); what was written from October - December only before February - July opened (26 - 27.12, В-382) is a true forward, what was born after is a re-choice.
