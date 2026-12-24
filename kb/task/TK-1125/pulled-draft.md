# TK-1125 / H-542: is the money before our stop still there when the price comes back (before the read)

Owner: «возможно это работает алгос и нужно что то поискать в стакане» · «я думаю что есть смысл порассуждать над отменой сценария» · «Есть у нас что то, что могло бы помогать тречить индивидуальность монеты/маркетмейкера?» · «таймер мне совсем не нравится».

**Where it comes from, said openly.** H-540: the $ between the extreme and our stop in the last book before the send part the stop within 1 s and R; that book is from before the stick in 9 lots of 10, so it says what stood there, not what an algorithm does now. Two thirds of the live fills come later than 24 ms after the send (critic, 66 %), when the price goes back to its extreme, and these are the weak part of the live rule: fine step +0.20 R filled 21 ms - 1 s after the arrival and +0.27 later, against +0.86 in the first 4 ms (H-539's look). In that time the books have been stamped again, often many times.

**What the critic has seen blind (24.12, 285 lots a grid whose hour is stored; no stop, no R joined to the mark):** `left` 0.40 / 0.57 / 0.83 / 1.01 / 1.18 at 10 / 25 / 50 / 75 / 90 of 100; under 0.5 in 18.9 % of the lots, against 0.9 % in the same band over the same time a minute earlier; rank correlation -0.24 with `before`, at most 0.05 with the time to the fill, the bounce and the depth. All late lots together: 27.1 % stopped within 1 s, +0.14 R.

**Row.** Vessels «stops» and «small-minuses». **Thesis.** See: our order rests at the extreme, the price has bounced and is coming back, and the money that stood beyond the extreme has been taken away (or was added). Do: take the order back when it is gone. Why: hardly anything has traded beyond the extreme (a print beyond it in 14 % of the lots, in our order's flight; the traded dollars explain a half of the loss in 9 % of the lots with `left` under 0.5, critic), so what changed there is mostly a decision of whoever quotes the coin. If it is false, the change is noise of the quotes, and lots with the money pulled are stopped as often as the others. No clock in it: the order lives as long as the money behind it.

**Object.** Lots of cell 1504 (live, one clock) of every contract with a `behind`, filled later than 24 ms after the send; LYNUSDT out; four grids / 4; 1 October - 18 December 2026, seen days. 762 lots a grid are filled later than 24 ms; 285 have their hour in the store, all with a newer book, but they are thicker coins (37 % fine step against 18 %). The read is on all 762: 354 coin-hours are fetched into memory, about 4.9 GB and 4 minutes, nothing written. The fine step, long / short and the months are rows.

**Mark, known 4 ms before the fill (a taking back needs as long).** `before` = `behind` as stored. `now` = the $ of the same side between the same two prices, extreme and stop, in the last book stamped at or before the fill less 4 ms and after the send. `left` = `now` / `before`. Beside it the lowest `left` at any time between the send and that moment. Two rules stand behind it. `left` at the last look = the order is taken back when the money goes and put back when it returns. The lowest `left` on the way = taken back once. The test is on `left`; the money line is on the lowest, the rule that needs no putting back.

**Blind first (no stop, no R read), on all 762:** lots with a book in between, number of books and the age of the last one; `left` and the lowest at 10 / 25 / 50 / 75 / 90 of 100; how often under 0.5 and over 2, and in the same band a minute earlier; `left` of the depth within 2 % in place of the money behind; rank correlations with `before`, the depth's own change, the time to the fill, the bounce. 2.8 SE of the test. The stored 285 must give the critic's numbers back.

**One test.** Outcome: our stop is hit within 1 s after the fill. Difference in points between the lower and the upper third of the rank of `left`; held: the ranks of `before` and of the depth, the side, the blow class, the month, the time to the fill (up to 250 ms, up to 1 s, later). Band of no knowledge: what is left of `left` after `before` and the depth, dealt by whole coins inside month and side and added back; the four grids of one lot move together. Bands: 3-day blocks and coin-days, the wider one.

## Reading
1. **«The money pulled says the second wave»** = the band is off zero and the lower third is stopped more, and it is outside the band of no knowledge. The test sees about 12 points in 80 of 100 on 762 lots (critic); the fine step alone is a row. Off zero the other way: «where the money is pulled the stop is hit less», a row, no rule.
2. Only after 1. The lots whose lowest `left` fell under 0.5 (27.5 % of the stored part, critic): their mean R, and the live book without them on 500 $, every contract and fine step. «A reason to take the order back» = their mean R under zero with its upper edge under +0.10, on every contract only. The 0.5 is ours, written before anything is read; no other border is read. How often the order would be taken back unfilled is not seen on these lots. The size rule of H-540 stands beside: the same line with it on and off.
3. Not 1 and the band inside 12 points on both sides: «money pulled after the send moves the stop by less than 12 points». Otherwise «not decidable on these days».

Beside, no word: the test on lots without a print at or beyond the extreme before the last look; the outcome at 10 s; without the three best coins; the lots filled in the first 24 ms cannot have the mark and are named with their count and R.

Tries: 1 test, 1 reading after it. Seen days, at most a candidate; a yes goes to the engine with a taking back once, where unfilled orders and the freed place are counted.

## Drop basis
| condition | whose | formula | checked as a detector | removes |
|---|---|---|---|---|
| LYNUSDT | his (В-356) | by name | not needed | rejects |
| filled within 24 ms of the send | ours | no newer book can be acted on | 400 of 1 162 lots a grid (critic) | not read; they stay in the live rule untouched |
| no `behind` | ours (PS-1529) | the stop past 10 % of the best, or no book | 156 a grid (H-540) | counted, their stop share and R beside |
| no book between the send and the fill less 4 ms | ours | the vendor's books | 0 of 285 (critic) | counted, beside |
| `left` under 0.5 | ours, before the read | a row of the book | 18.9 %, in calm 0.9 % (critic) | reading 2 only, on the lowest |
