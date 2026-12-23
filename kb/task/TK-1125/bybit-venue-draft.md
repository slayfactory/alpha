# H-511: the live rule traded ON Bybit (the same blows, another book)

Written 23.12.2026 before any R or $ of a Bybit lot was read; the critic's ten texts are in (`docs/research/reviews/tk1125-critic-2026-12-23-bybit-venue.md`). Owner: «в общем мой адвайс такой - искать взлом рынка в другом месте» · «пока продолжай покать перекапывать». His fees are Bybit's (В-269: maker 0.014 %, taker 0.035 %).

**Not PS-1513 again.** That page asked for independent trades (blows Binance did not have) and found 2 lots a grid. This one asks about the venue: the same blow empties each exchange's own book, so the same order at Bybit's extreme may earn there too. The trades are not independent of Binance's and no word here counts as a second proof of the rule.

**Thesis.** The money is a hole in a book that a burst has emptied. Bybit's book is another book, thinner on small coins, 1 ms from Binance since 12 November; the burst reaches it, the hole is its own.

**What is known (counts, no R):** November's engine run exists (`/data/tk1125/bybit/run-nov`, cell 1504, four grids): 622 blows, 244.75 lots a grid, fine step 68.5 (`both` 52.5, `near` 14, `own` 2), the step of the day before over the ENTRY price as in the blind stage. Binance in the same month: 84.75 fine lots, +277 $.

Not unseen: 31.75 of the 68.5 have a Binance lot of the same coin, side and grid within 60 s, and Binance made +0.00 R on them [-0.39 .. +0.39]. 16 % of Bybit's lots fill within 4 ms of the arrival, 45 % on Binance; there those carry 71 % of the R. Stops are 54 % of all lots against 46 %. Expected from this: +0.27 to +0.36 R (model), not +0.51.

## Rule and price
Cell 1504, not one key moved, on Bybit's own prints: blow, bounce, order, stop and exit all from Bybit's tape. 4 ms in and out. Price of the exit: the whole size through Bybit's book at the exit's arrival, our side, from the vendor's order-book files. The books of November's fine lots (46 coin-hours) are fetched and walked before any R is read. The walk is first shown right on a book replayed by hand, no money printed. A lot without a book takes PS-1513's print price less the mean gap of the worst quarter, counted; over 5 % such lots: stop. Row: PS-1513's rule as coded (the worse of our side's last print within 1 s before the arrival and the first after it). 5 $ at the stop, at most 500 $, one 500 $ deposit a grid, first come first served. Fine step = Bybit's step of the day before under 0.01 % of the price. Lots that touch a holed minute stay in, their number and R beside. LYNUSDT out.

## Stage 1: November alone, no word
The mean R a lot of the fine step, by the book. At zero and more October and 1 - 18 December are fetched, walked and run. Under zero: stopped, written «November on Bybit under zero, N lots, no word»; that is no «no». The door makes no false yes; it loses 2 of 100 true yeses at +0.25 R (a door at +0.25 would lose 22) and lifts the mean of all days by 0.01 - 0.05 R. So the mean of the 49 other days alone stands beside the word.

## Stage 2: the word, all 79 days
Mean R a lot, fine step, 3-day blocks, 4 000 draws, seed 1, 95 %: above zero by the band -> «the rule earned on Bybit's book too, on the same seen days»; the band holds zero -> «not told apart»; under -> «it does not». Expected 220 - 330 lots a grid; 2.8 SE 0.31 R at 200 lots, 0.25 at 300 (model: Binance's fine lots, whole coins, 3-day blocks). A true +0.25 R is seen in 61 %, a true +0.35 in 88 %. One test.

## Rows without a word
1. The owner's set: $ and % of the deposit, drawdown, Sharpe, trades, won, plus over minus, worst, МПП, МПУ, months, long / short; every contract beside the fine step.
2. **What Bybit adds to Binance, told to the owner first.** Money does not cross between exchanges inside a blow, so: (a) 500 $ on each, in % of 1 000 $; (b) 250 $ on each, 2.5 $ at the stop, in % of 500 $; beside Binance alone. $, %, drawdown, Sharpe, worst day, and all at Binance's drawdown (his «опять взлом системы за счет риска»). Bybit's lots apart: with a Binance lot of the same coin and side within 60 s, and without one. For the pairs: how often both lose.
3. Before and after 12 November 08:20 UTC. Kinds `both` / `near` / `own`. RPI rows cannot be told apart in the vendor's file; AKEUSDT 13 November alone, from the held public file. None of these cuts becomes the headline. If the word is not a yes and the days after 12 November look better, that is a question for days after 18 December with a page of its own.
4. Fills within 4 ms of the arrival: their share of the R (71 % on Binance); and the size cut to the $ traded beyond our price within 4 ms of the fill (24 % of the lots, 16 % of the size; Binance 6 and 2 %).
5. 8 ms in the rush (1 000 prints and more in 24 ms).

## Not modelled
The queue; the refusal is judged by the last print, not by the book; Bybit's own lateness in a rush. Bybit's price limit on the exit: a market order after a blow may be cut at the lowest sale (highest purchase) allowed around the mark; X and Y by contract are not known here. The stop is assumed to be of the TP/SL kind, which the limit does not bind; the MACD exit is a market order and is bound. The entry is on the free side of the limit. The size step (15 $ on BTWUSDT). Up to 12 November a server 4 ms from Bybit stood in Singapore, after it in Tokyo.

## Drop basis
LYNUSDT and no crypto (his, В-356, В-175; the names; checked by eye); coarse step (his idea, border ours: step of the day before under 0.01 % of the entry price; a row, 176.25 lots a grid); FUNUSDT, PUMPUSDT, ZKJUSDT (not at the vendor); fill cap (ours, `fc=100`: 4.4 % of the fine lots cut, 3.6 % of the size); holed minutes (label, lots stay); the door (ours; removes the test, not a lot).


## Amendment 1 (before any R)

What came up: the quotes count of H-509 shows how often the vendor's Bybit book changes: the median gap between two states is 20 ms (p90 23 ms, 23 204 gaps near 1 888 blows, `transaction_time`). So «the book at the exit's arrival», 4 ms after the exit was sent, is a state up to 20 ms old, and in half of the cases it is older than the exit itself.

So the exit price of every lot is the WORSE of two walks of the whole size on our side: through the last state at or before the arrival, and through the first state after it. A lot whose first state after the arrival is more than 100 ms later, or whose shown depth does not hold the size, counts as a lot without a book (the worst-quarter rule of the page, over 5 % such lots: stop). Rows, no word: the walk through the last state alone; through the first after alone; PS-1513's print rule. The age of the last state and the wait for the first after: median and p90 in the gate.
