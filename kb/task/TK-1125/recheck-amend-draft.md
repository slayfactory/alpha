# Amendment to PS-1508: the thin book as its own test, P30 answered from the stored orders, the windows with few prints

Owner words: «пока продолжай покать перекапывать»; «глобально нам надо отделить … рост с обычным импульсным подходом / рост со зверским импульсным подходом»; «не забывай проверять себя в спеке на хуйню». Seen days 1 Oct - 18 Dec 2026, every contract, LYNUSDT out, four grids = one sample (sum / 4), 4 ms, R = 5 $, one 500 $ deposit in every money row, our own side's price, bands = 3-day blocks. Written after the critic's FIX with four texts (`docs/research/reviews/tk1125-critic-2026-12-23-recheck-amend.md`), taken word for word.

## A. 3b is not read; the thin book is tested directly
3b is not read: with the step of the day before 3a is not told apart (-0.267 [-0.545..+0.008]). In its place one test of its own, the thin book.
- **Thesis:** the entry is paid by a hole in a book; a book that holds few $ for its day's volume opens such a hole more easily and closes it once the push is over.
- **S** = log10 of the $ within 2 % of the best price on the side the blow eats, in the last book at least 1 s before the print of the blow, less log10 of the $ of the day before.
- **MAIN:** the slope of R on S beside the $ of the day before, on the 798 lots of the 3 - 4 % blows, 3-day blocks; 2.8 SE is printed first (about 0.15 R for one SD of S, model).
- **Reading:** «a thin book pays» = below zero by its band AND below zero as a point on the lots of the base. Refuted = at or above zero as a point on both sets. Else «not told apart». More than 15 % of books unknown = not read.
- **Labels, no word:** the step of the day before, price and age beside S; the share of the step's slope that S takes, by the point; long / short / all apart; every blow beside the fine step; without the coin that adds most.
- Known before it: nothing on S and R together. The 3 - 4 % blows are used up for the step, the ten minutes, the bounce; only S is unread on them.

## B. P30 (ten minutes of quiet) is not run
The stored orders give it (method checked on cell 1710: 357 lots against 356, D -7.9 R in both). Fine step 338 of 408 lots, D -16.5 R [-40..6], 957 $, drawdown 32, mean/SD +0.030 [-0.050..0.086]; every contract D -33 R [-81..17], +0.008 [-0.111..0.102]. Look 30, word «not told apart».
- **For the honest look one label is frozen:** repeated = a move of 4 % within 1 s, either way, from 600 s to 1.5 s before the blow (`blew`, `book/meta/calm.rs`). One number: R a lot of the first less the repeated, rises of the fine step (step of the day before); «the two rises differ» = above zero by its band. Falls, both sides, after a bounce / in one run: beside it, no word. No measure of the book carries this word.
- On 181 days it sees 0.57 R in about 89 % of the draws, 0.42 in 66 %, 0.28 in 35 % (model).

## C. The windows with few prints, a rule that looks ahead
- **What it is:** the engine skips a window whose stored slice (2 h before, the window, the tail after it) has under 1 000 prints; the tail lies after the blow. 27 of 18 429 windows with a tail of 1 800 s, about 4 lots a grid of 1 322.
- **Change:** a cell that reads no ladder (`ba=1`) has no minimum of prints; the other cells of the pass skip the window as now (as with `no_floor`, `driver.rs:1462`).
- **Gate:** every stored lot in every column but `ep`, `pos`, `lot`; a stored lot may go only if a new blow of its coin and side stands within the quiet time before it, named one by one; new lots closed by the end of the tape (`how` 3) are named. A test: a window with fewer than ten prints gives no panic.
- **Two more things that depend on later prints:** (1) six windows dropped «at the tape's end» (one on 18 December, five in November; the five tails cross into 1 December and hold no order of the 3 % cell on grid 0): name them, find the cause, count their blows. (2) The engine's own price step is that of the whole day (`tick_on(w.d)`): run the base once more with a table that holds the step of the day before, name the lots that change.
- The corrected base replaces cell 1504 as the reference for the honest look. The 29 cells of the map are not run again.

## D. Self-deception, if any of these is left out
1. The thesis of the first and the repeated blow was written for rises after the look; a hole that closes once should spoil repeated falls too, and they make +0.50 R.
2. The label was chosen after about 36 differences (3 marks, 2 steps, 2 sets, 3 sides).
3. The owner's own example does not follow it: POWERUSDT rises -0.18 R first, -0.05 repeated.
4. The 3 - 4 % blows are used up for the marks, only S is unread on them.
5. A word on the seen days changes no live rule and no line of the frozen book.
