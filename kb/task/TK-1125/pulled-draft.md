# TK-1125 / H-543: is the money before our stop still there when the price comes back (before the read)

Owner: «возможно это работает алгос и нужно что то поискать в стакане» · «я думаю что есть смысл порассуждать над отменой сценария» · «Есть у нас что то, что могло бы помогать тречить индивидуальность монеты/маркетмейкера?» · «таймер мне совсем не нравится».

**Where it comes from, said openly.** H-540: the $ between the extreme and our stop in the last book before the send part the stop within 1 s and R; that book is from before the stick in 9 lots of 10, so it says what stood there, not what an algorithm does now. Two thirds of the live fills come later than 24 ms after the send (critic, 66 %), when the price goes back to its extreme, and these are the weak part of the live rule: fine step +0.20 R filled 21 ms - 1 s after the arrival and +0.27 later, against +0.86 in the first 4 ms (H-539's look). In that time the books have been stamped again, often many times. Nobody has read them.

**Row.** Vessels «stops» and «small-minuses». **Thesis.** See: our order rests at the extreme, the price has bounced and is coming back, and the money that stood beyond the extreme has been taken away (or was added). Do: take the order back when it is gone. Why: nothing has traded beyond the extreme, so what changed there is a decision of whoever quotes the coin, a market maker who steps aside before the second wave. If it is false, the change is noise of the quotes, and lots with the money pulled are stopped as often as the others. No clock in it: the order lives as long as the money behind it.

**Object.** Lots of cell 1504 (live, one clock) of every contract with a `behind`, filled later than 24 ms after the send; LYNUSDT out; four grids / 4; 1 October - 18 December 2026, seen days. About 767 lots a grid (two thirds of 1 162). The fine step, long / short and the months are rows.

**Mark, known 4 ms before the fill (a taking back needs as long).** `before` = `behind` as stored. `now` = the $ of the same side between the same two prices, extreme and stop, in the last book stamped at or before the fill less 4 ms and after the send. `left` = `now` / `before`. The robot does not know when it will be filled; it watches `left` all the time, and a lot is saved when `left` is low at that last moment. Printed beside, because a rule would act on it: the lowest `left` at any time between the send and that moment.

**Blind first (no stop, no R read):** lots with a book in between, number of books and the age of the last one; `left` at 10 / 25 / 50 / 75 / 90 of 100; how often it is under 0.5 and over 2; whether it repeats in a coin's next lot; rank correlations with `before`, the depth's own change within 2 %, the time to the fill, the bounce reached. 2.8 SE of the test.

**One test.** Outcome: our stop is hit within 1 s after the fill. Difference in points between the lower and the upper third of the rank of `left`; held: the ranks of `before` and of the depth, the side, the blow class, the month, the time to the fill (up to 1 s, up to 10 s, later). Band of no knowledge: `left` dealt by whole coins inside month and side. Bands: 3-day blocks and coin-days, the wider one.

## Reading
1. **«The money pulled says the second wave»** = the band is off zero and the lower third is stopped more.
2. Then R once: the same slope in R, with the same things held, and one line: the lots with `left` under 0.5 taken out of the live book, every contract and fine step, $ and drawdown on a 500 $ deposit. «A reason to take the order back» = their mean R under zero with its upper edge under +0.10. The 0.5 is ours, written before anything is read; no other border is read.
3. Not 1 and the upper end of the band under 2.8 SE of the blind count: «what is pulled does not matter»; otherwise «not decidable».
Beside, no word: `left` for the depth within 2 % in place of the money behind; the lowest `left` on the way; the outcome at 10 s; without the three best coins; the first 4 ms fills cannot have the mark and are named.

Tries: 1 test, 1 reading after it. Seen days, at most a candidate.

## Drop basis
| condition | whose | formula | checked as a detector | removes |
|---|---|---|---|---|
| LYNUSDT | his (В-356) | by name | not needed | rejects |
| filled within 24 ms of the send | ours | no newer book can be acted on | H-539: the best lots | not read; they stay in the live rule untouched |
| no `behind` | ours (PS-1529) | the stop past 10 % of the best, or no book | H-540 | counted, their stop share and R beside |
| no book between the send and the fill less 4 ms | ours | the vendor's books | blind count | counted, beside |
| `left` under 0.5 | ours, before the read | a row of the book | this page | reading 2 only |
