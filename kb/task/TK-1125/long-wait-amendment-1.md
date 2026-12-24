# TK-1125 / H-528: amendment 1 to PS-1531 - the network's delay of the signal, 60 to 500 ms (before any look at the holds)

Owner: «под задержкой я имел в виду время от сигнала до заявки» · «не время сетевое» · «и еще попробуй сэмулировать задержку на сигнал уже сетевую. посмотреть как будет изменяться стратегия».

**Two different delays.** The hold (`bh`, PS-1531) is a pause of the strategy: it goes on reading and sends at the extreme known at the send. The network's delay is blindness: the strategy sees every print late and acts on an old picture. A print seen f ms late plus an order that flies o ms = an order at the exchange f + o ms after the print, at the extreme of the bounce: that is `bf` = `ml` = f + o, for the entry, the cancel, the stop and the MACD exit alike.
**What exists.** PS-1518: f + o = 1, 2, 3, 4, 5, 6, 8, 12, 20, 40 ms = 316 / 304 / 217 / 200 / 174 / 138 / 115 / 77 / 48 / 47 % of the deposit. Nothing over 40 ms.

## Row 6 (added)
1. The order's flight stays 4 ms, the signal comes 0, 56, 96, 196, 296, 496 ms late: `bf` = `ml` = 4, 60, 100, 200, 300, 500. Beside them the stored rows 8, 12, 20 and 40 ms.
2. The same columns as row 1 of PS-1531 and the lots kept / new / lost of row 2, long / short apart, fine step and every contract.
3. Entry alone late and exit alone late at 100 ms (two cells): which leg the blindness hurts.
4. Before the run, from the code: name every place where a late picture is not the same as f + o in `bf` / `ml` (the bars of the MACD, the news of a fill or a rejection, the quiet time, the order's cap by the prints of the second). A place that matters is mended or said in the note, not passed over.
5. In the note one table puts the two delays side by side: hold d against network d, for 20, 50 / 60, 100, 200 / 250, 500 ms. Where the hold is better at the same d, the difference is what fresh sight is worth.

**Thesis.** Past 40 ms the curve is flat or falls to zero: only the late returns are left, and the stop that comes late takes more from them. Refuted by a row over 40 ms whose $ at the drawdown of 4 ms stand above the 40 ms row with the band of the difference above zero.
Rows, no word; seen days; 7 more cells, counted as tries.
Drop basis: none.
