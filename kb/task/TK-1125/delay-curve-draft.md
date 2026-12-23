# TK-1125 / H-497: the delay curve of the live rule (rows, no word; before the count)

**Owner words.** «почему 50мс. у нас же задержка 4мс расширенная и можно подумать над снижением до 2 мс если это чето даст» · «рассчет на то что после тестов я встану в колокацию. и 4мс даже длинная задержка для колокации» · «запрещено пользоваться пересидкой как взломом системы»

**Why now.** On the fine step 184 of 413 lots a grid, 71 % of all R, are filled within 4 ms of the order's arrival (verifier 23.12, PS-1515). The only delays counted are 2, 4 and 8 ms on every contract at the old step (2 579 / 1 360 / 888 $, `all-coins.md`). Before a server is paid for, one question: which delay must it show, and how much may that delay jump in a rush.

**Thesis.** The money is in one burst: it falls quickly with the entry's delay and much less with the exit's.

**Object.** Cell 1504 (`new-days-freeze.md` § 2), base `run-db` / `ctx-db`, four grids, 1 October - 18 December 2026 (seen), one 500 $ deposit, own side's price, step of the day before. Nothing else is moved; 4 ms stays the headline (В-372). The 4 ms cell must equal the stored one byte for byte.

**Rows.**
1. One delay d everywhere (order, stop, exit): 1, 2, 3, 4, 5, 6, 8, 12, 20, 40 ms.
2. Entry alone at d, stop and exit at 4 ms: 2, 8, 20 ms.
3. Stop and exit at d, entry at 4 ms: 2, 8, 20 ms.
4. **A delay that jumps**, by joining stored cells, no new pass: each blow takes its order and lot from the cell of its own delay, then one deposit over all. (a) 10 % of the blows, drawn at random 200 times, get 20 ms, the rest 4 ms; the same with 40 ms; (b) the 10 % with the most prints of the coin in the 100 ms before the send get 20 ms, and 40 ms: a crowd at the exchange's door slows everybody. (b) is known at the send, it is no filter.

**Printed for the fine step and for every contract:** $ and % of the deposit, drawdown, Sharpe, trades, win rate, plus over minus, worst trade, МПП, МПУ, months, long / short; lots kept, new and lost against 4 ms and their R; bands by 3-day blocks (4 000 draws, seed 1). Two numbers for the decision: the delay at which the $ on the fine step are half of those at 4 ms, and the one at which the lower edge of the band touches zero (straight line between the rows).

**No word.** Seen days, no choice is made by these rows, no trial is added to the bar of the search. They say what Test 0 has to measure, not that the money is there.

**Not modelled.** Who is first in the queue at our price; the refusal of an order by the exchange in a rush; a delay that differs between the order and its cancel.

## Drop basis
Nothing is dropped. LYNUSDT is out of the stored run (`В-356`). «Fine step» is the frozen class of PS-1514, every contract stands beside it.
