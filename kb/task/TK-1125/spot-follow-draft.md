# TK-1125 / H-535: the stick against the spot - did the futures fly alone, and who comes to whom

Owner, 24.12.2026: «а спот? давай развивать тему в сторону спотов если речь про марк прайс значит механика на спотах». Before: «как взять палку ближе к ее концу, иссяканию ее инерции».

**The mechanics.** The mark price is made from the index, the index from the spot of several venues. Constituents today (public, measured 24.12): POWERUSDT gate 0.136, bitget 0.136, Binance Alpha 0.455, Binance's own futures 0.273; EVAAUSDT own futures 0.4; AKEUSDT 0.353; FIGHTUSDT none. 374 of our 406 lots a grid (92 %) stand on coins with no Binance spot market, so the index is the one spot price we have for all of them. The weights of October - December are not known.

**The data (looked at, one file).** The vendor holds Binance's own stream `<coin>_mark_price` (mark, index, the exchange's event time), one row a second, 84 KB a coin-hour. It is what a robot next to Binance has live, a second old at most.

**The case.** POWERUSDT short 11 Dec 14:25:24.773 GMT+4 (the worst trade of the set, the blow 0.1645 -> 0.187). Index at -0.8 s 0.1639, at +0.2 s 0.1640, at +2.2 s 0.1724, at +5.2 s 0.1771. The futures flew alone, the spot came after it, not the futures back to the spot.

**Row.** Vessels «small-minuses» and «wins». **Thesis.** See: how far the last print has run from the index, and whether the index itself had begun to move. Do: fade the stick that left the spot behind, leave the one the spot had started or follows. Why: arbitrage brings the futures back to a spot that stands; when the spot walks too, there is real money and the fade is run over. If it is false, the index says nothing beyond the size of the blow.

**Known, not asked again.** On breakouts spot marks gave nothing (H-313 - H-328, the owner takes those verdicts as an unreliable teller, В-371); the premium a second before the blow as a book mark: «не ясно» (H-478); a coin with or without a spot market (H-472) was never read.

## Object
The 3 620 blows of 5 % in 1 s, the orders and lots of cell 1504 (four grids, mended exits, own side's print), 1 Oct - 18 Dec 2026, LYNUSDT out. Files only for the hours of these blows (the hour before too when the blow is in its first 2 minutes). A row of the stream is known from its event time + 4 ms.

## Steps
1. **Data, blind.** Coverage by coin and day; gap between rows; the vendor's index against the public minute index on 20 coin-days; how much of the futures' jump the index shows in the first row after it (own futures inside the index).
2. **Who comes to whom, no money.** At the live rule's send: gap = extreme against the last known index. After 1, 5, 10, 60 s: the part of the gap closed by the futures and by the index, medians and shares, rises / falls, blows of 5 - 8 % and larger. A picture of the median path of both.
3. **Three marks on our lots, blind first** (coverage, correlations with the blow's size, the coin, the time to the fill), then R:
   - `alone`: the gap over the way of the blow (1 = the index stood still);
   - `spot first`: the index's own move, the blow's way, in the 60 s before the blow's start, over the way;
   - `wall`: the distance from the order's price to the exchange's wall by the mark of that second.
   Rank correlation with R beside the blow's size, Holm over 3, band by 3-day blocks and by coin-days, the wider one; long / short; both halves; every contract beside the fine step.
4. **The lot that is open:** leave at the first row where the index has covered a half of the way (4 ms later, own side's print) if the live exit has not come: paired sum of R, $ and drawdown on one deposit; a third and two thirds beside. The same for the order still waiting: taken back at that row.
5. **The wall by the second.** The count of H-503 again with the mark of the last row before the extreme: crowd, touches of the limit 0.1 % before the wall, way on and back; how much of the 56 blows beyond the wall is left.
6. Five lots by hand beside the tape and the stream, POWERUSDT 11 Dec 14:25:24 among them.
**Reading.** Seen days. «Candidate» = a mark of step 3 with Holm p under 0.05 and the same sign in both halves, or step 4's half with the paired band off zero. Else rows.
Drop basis: LYNUSDT, the owner's word; a lot without a row of the stream within 3 s before it has no mark and is counted.
