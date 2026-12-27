# TK-1125 critic: the one reading of August - September 2026

Owner: «а ты просто месяцы не грузил эти. догрузи» · «нужна максимальная правдоподобность движка» · «меня интересует всегда просадка и риск ревард» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии» · «и делай валидацию всего что есть потому что это выглядит супер подозрительно».

State: step 0 (health by counts) is done and the method for slow orders is fixed; the $ of these days are not opened yet (this commit stands before the reading).

## 0. Health of the inputs, by counts, before any $

The second seal of `kb/task/TK-1125/aug-sep.md` (@ acb491619): 88 of 88 hashes hold; the first seal stays unread. Four grids together unless said.

| count | February - July | **August - September** | October - 18 December |
|---|---|---|---|
| sticks a grid a day | 44.0 | **53.9** | 46.1 |
| of the orders filled, live's / near limit | 40.6 / 44.0 % | **42.1 / 47.1 %** | 38.9 / 40.6 % |
| fills at or before the order's arrival | 0 | **0** | 0 |
| sends (near limit): last print beyond our price | 5.0 % | **5.8 %** | 7.9 % |
| sends with no picture of the book | 2.4 % | **0.13 %** | 0.12 % |
| sends refused by the quote (near limit, first pass) | 140 of 29 329 | **60 of 12 490** | 108 of 13 352 |
| exits without a print | 0 | **0** | 0 |
| exits without a book, live's / near limit | 0.5 - 0.6 % | **0 / 0.06 %** | 0.12 % |
| exits at a frozen book | 1.7 - 1.8 % | **0.65 / 1.08 %** | 0.8 - 1.1 % |
| exits with a book over 200 ms old | 1.2 % | **2.0 %** | 0.75 % |
| the step of the day before: rows equal / not equal | 96 245 / 0 | **31 978 / 0** | 41 073 / 0 |
| coins a day in the list (least .. most) | 524 .. 543 | **521 .. 527** | 516 .. 525 |
| lots a grid with no still-coin window (240 min) | 17 / 20.5 | **0 / 1** | 2 / 2 |
| of the lots on a coin with a step under 0.01 % | 36 - 37 % | **39 / 38 %** | 32 - 33 % |
| fills within 4 ms of the arrival, live's / near limit | 42 / 46 % | **29 / 30 %** | 37 / 38 % |

- All 61 days (1 August - 30 September) and 380 coins carry sticks. The still-coin window is there from the first hour of 1 August (32 and 34 lots a grid that day, none without it; the four grid-lots without one are one stick of 1 September).
- **Date guards:** two lists of open days in the reader (`fastturn::allowed`, `bgrid::allowed`) had to be opened for these days and are; the guard found in `book/walk.rs` and the one in `wickwalk/tape.rs` cut only days after 13 November, so they do not touch August - September. No other date in the path of these lots.
- **Verdict of step 0: in line, the $ may be opened.** Two counts lie outside the seen pair and are the market, not a hole: more sticks a day (53.9), and fewer fills within 4 ms (30 % against 38 - 46 %), which makes these days depend less on the speed of the order, not more. The shares of exits by kind, of stopped lots, of lots with a take level and the median size are as on the seen ranges.

## 0.1 The method for slow orders, fixed before the $

As in life an order takes 4 to 16 ms, and no lots at 8 and 16 ms were run for these days. A stand-in is made from the seen ranges: every 4 ms lot is kept with the share, and moved by the mean change of its result, that the stored 8 and 16 ms lots of February - July and October - December show for lots of the same kind (filled before the slower order would have arrived or later; result at 4 ms under 0 / 0 - 1 % / 1 - 3 % / over 3 %; live's / near limit). The table is one for both ranges and is not touched again. All other values of the two readings are those of the true-to-life record, section 2.

Tried on the seen ranges, with the table of the OTHER range (version 4 a third taken / version 1; $ / largest fall / risk-reward):

| | own 8 and 16 ms lots | stand-in |
|---|---|---|
| February - July, as in life | 3 781 / 53 / 1.71; 1 847 / 67 / 1.50 | 4 006 / 48 / 1.72; 1 865 / 64 / 1.51 |
| October - 18 December, as in life | 1 162 / 58 / 1.72; 795 / 69 / 1.45 | 1 125 / 50 / 1.74; 772 / 69 / 1.48 |
| February - July, the worst sensible | 1 791 / 73 / 1.25; 672 / 109 / 1.24 | 2 192 / 68 / 1.27; 672 / 111 / 1.28 |
| October - 18 December, the worst sensible | 605 / 90 / 1.39; 238 / 128 / 1.15 | 521 / 78 / 1.41; 171 / 140 / 1.21 |

So as in life its $ are within 6 % and its fall for version 4 reads 9 - 14 % too small; in the worst sensible reading the $ are off by up to 22 % either way. The verdict stands on the engine's lots and does not use it.
