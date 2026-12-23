# TK-1125 / H-497: the delay curve of the live rule (rows, no word; before the count)

**Owner words.** «почему 50мс. у нас же задержка 4мс расширенная и можно подумать над снижением до 2 мс если это чето даст» · «рассчет на то что после тестов я встану в колокацию. и 4мс даже длинная задержка для колокации» · «запрещено пользоваться пересидкой как взломом системы»

**Why now.** On the fine step 184 of 413 lots a grid, 71 % of all R, are filled within 4 ms of the order's arrival (verifier 23.12, PS-1515). The only delays counted are 2, 4 and 8 ms on every contract at the old step (2 579 / 1 360 / 888 $, `all-coins.md`). Before a server is paid for, one question: which delay must it show, and how much may that delay jump in a rush. The delay d of this page = the exchange's own time at which our order arrives less the trade time of the print that sends it: the feed, the program and the way in together. It is not the ping nor half of it. A server shows it only by orders: their time at the exchange less the trade time of the bounce print. Listening alone shows the feed's part.

**Thesis.** The money is in one burst: it falls quickly with the entry's delay and much less with the exit's.

**Object.** Cell 1504 (`new-days-freeze.md` § 2), base `run-db` / `ctx-db`, four grids, 1 October - 18 December 2026 (seen), one 500 $ deposit, own side's price, step of the day before. Nothing else is moved; 4 ms stays the headline (В-372). The 4 ms cell must equal the stored one byte for byte.

**Rows.**
1. One delay d everywhere (order, stop, exit): 1, 2, 3, 4, 5, 6, 8, 12, 20, 40 ms.
2. Entry alone at d, stop and exit at 4 ms: 2, 8, 20 ms. Rows 1 and 2: our stamps are whole milliseconds: neighbours at 1, 2 and 3 ms are not told apart by this tape. These rows are never quoted as what the rule earns; the headline stays 4 ms.
3. Stop and exit at d, entry at 4 ms: 2, 8, 20 ms. Said beside it: whether the stop waits for our way or rests at the exchange. If it rests there, its delay is not ours and only the exit by MACD moves with d; if one key of the engine moves both, that is written in the row's name.
4. **A delay that jumps**, by joining stored cells, no new pass. (a) A tenth of the blows at d, any tenth: 0.9 of the sum at 4 ms and 0.1 of the sum at d, with the band of that mix; no draws (critic: 944 $ drawn, 951 $ mixed). (b) The blows with 1 000 prints and more of the coin in the last 24 ms before the send, as many as there are, their number, lots and $ at 4 ms printed: at 8 ms (the feed was 3.5 ms late at the median in 19 such blows), at 20 ms (a hard case, invented), and with no lot at all (the order never got in). Beside it the tenth with the most prints in 100 ms, at 20 ms, called invented. All lots are joined by grid, coin, side and ms of the blow before the deposit is shared out.

**Printed for the fine step and for every contract:** $ and % of the deposit, drawdown, Sharpe, trades, win rate, plus over minus, worst trade, МПП, МПУ, months, long / short; lots kept, new and lost against 4 ms and their R; bands by 3-day blocks (4 000 draws, seed 1). For every d: its $ over those at 4 ms, with the paired band, and the $ lost a millisecond between neighbours. The delay of half the $ is printed only as a range from the draws (stored cells: 7.0 - 15.8 ms on the fine step). The ms at which the lower edge of a band touches zero is not printed: it moves with the number of days.

**No word.** Seen days, no choice is made by these rows, no trial is added to the bar of the search. They say what Test 0 has to measure, not that the money is there. Which delay is good enough for a paid server is a border on money: it is the owner's to set, from the table, and the page proposes none. No delay is picked for the rule from these rows, no pair of an entry and an exit delay either.

**Not modelled.** Who is first in the queue at our price; the refusal of an order by the exchange in a rush; a delay that differs between the order and its cancel. The feed's lateness in a rush, but for row 4 (b). One print of the tape joins fills of up to 100 ms under the time of the first, so a fill after our arrival may be missing at any d. A longer delay also filters blows whose extreme does not stand; the curve does not part the two.

## Drop basis
Nothing is dropped. LYNUSDT is out of the stored run (`В-356`). «Fine step» is the frozen class of PS-1514, every contract stands beside it.
