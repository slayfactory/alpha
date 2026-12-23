# TK-1125 / H-528: amendment 2 to PS-1531 - the owner's zone: a pause from its start, one limit at its peak (before any look)

Owner: «какая логика в этом / у нас началась зона сигнала. в зоне сигнала эмулируем какую то задержку / и внутри зоны сигнала будет какой то пик. на этот пик и ставим лиситку».

**What it is.** The zone starts at the first print 5 % or more away from the last print of a second before. The strategy waits d ms from there, reads every print, and then sends ONE limit at the peak of the zone so far, against the move. No bounce of 2 % is asked. The engine has this form (`bd`, `bb`=0; the older rule H-467 used it with several orders and another stop): no code, the stored binary.
**What differs from PS-1531:** there the pause runs from the bounce and a new extreme starts it again; here it runs from the start of the zone and the peak is whatever it is when the pause ends.

## Row 7 (the first row to be read)
1. d = 0, 50, 100, 250, 500, 1 000, 2 000, 3 000, 5 000, 10 000 ms; the order's flight 4 ms after it (`bd` = d + 4). The order is not sent if at its arrival the price stands beyond the peak (post-only; one try, no second one: the engine's form, said in the note).
2. Life of the order by MACD 6/52/21 as in the live rule; a pause longer than the wave sends nothing. Beside it 1 000, 3 000 and 10 000 ms with a fixed life of 30 s, to see what the wave cuts.
3. All else is the live rule: stop a quarter of the blow, exit MACD 12/104/42, risk 5 $, order ≤ 500 $, fees, 60 s quiet, exit delay 4 ms. The live rule itself (cell 1504) stands in the same turn as the gate and the base.
4. Columns as row 1 of PS-1531 (fine step and every contract, long / short apart), lots kept / new / lost against the live rule, orders sent, orders refused at arrival, share filled, the time from the send to the fill.
5. Where the peak stood: share of the zones whose peak at the send is the last peak within 60 s, by d.

**Thesis.** A pure pause replaces the bounce badly at d ≤ 250 ms (the move goes on, the order is run over) and at longer d catches fewer second hits; the bounce of 2 % is the better clock. Refuted by a d whose $ at the drawdown of the live rule stand above it with the band of the paired difference above zero.
Rows, no word; seen days; 13 cells = 13 tries, the best is named with that count.
Drop basis: none.
