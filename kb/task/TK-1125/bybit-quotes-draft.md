# H-509, first step: do Bybit's quotes wait when Binance has its blow (a count, no money)

Written 23.12.2026 before any quote was read. Owner: «в общем мой адвайс такой - искать взлом рынка в другом месте» · «пока продолжай покать перекапывать».

**Known before (prints only, coordinator's count from the marks of PS-1517):** 1 888 distinct blows of the live rule with both halves known (contracts Bybit lists,
vendor file present, clocks as recorded). Bybit's half comes 44 ms and more after Binance's in 389 (October 209, November 44, 1 - 18 December 136), 44 ms and more
after our send in 102 (39 / 7 / 56).

**The doubt.** A late print is not a late quote: the makers of Bybit may have left the old price with nobody trading. Only the book tells.

**Set.** L = the 389 late blows. C = 100 blows of the other 1 499, drawn with seed 1 (a check of the reader: there the quotes must have moved). 293 hour files for L.

**Gate, before any answer.** The time field of the vendor's Bybit book (the exchange's or the recorder's) is named; the gap between two updates in the second of the blow:
median and 90 %. The book is read as of the last update at or before the moment, its age is a column. Median gap over 50 ms -> the 44 ms question is not visible in this
book: the counts are given with the age and no word is said.

**Moments.** A = the time of Binance's half print + 44 ms. B = our send + 44 ms. Beside: + 70 ms.

**Columns.** In Binance's units less the standing difference of PS-1517. Side of the blow = the side a buyer of a rise (a seller of a fall) takes.
1. `left`: from the price at which 500 $ is taken on Bybit at the moment to Binance's last print at the same moment, %, along the blow.
2. `usd`: the $ standing on Bybit on that side up to 1 % short of Binance's last print.
3. `ahead` (at B only): Bybit's best quote has not yet reached the blow's extreme, and by how much.

**Words (one per use, by the count of distinct blows of L, 2.6 months).**
- Taking the old price: `left` >= 1 % with `usd` >= 500 at A in 52 blows and more (20 a month) -> "the quotes wait", the next step is a trigger known in advance
  (every Binance move of half the size, also those that stop), with a critic's reading before any money. Fewer -> dropped.
- The standing order: `ahead` >= 0.1 % at B in 52 blows and more -> next step the same way. Fewer -> dropped.
- C must show `left` >= 1 % at A less often than L; otherwise the reader or the clocks are wrong and no word is said.

**Not told by this count.** The blows are chosen after the fact (5 % made on Binance); no money, no fee, no queue is read here; a word "wait" is not an edge.

## Amendment 1 (23.12, no quote had been read by the coordinator; if the executor had already seen a count, the note says so)

**Why.** The verifier of PS-1517 found that Bybit stood 33 ms from Binance until 12 November 2026 about 08:20 UTC and 1 ms after it (376 contract-days of price
ticks; Bybit announced a move of its matching from Singapore to Tokyo that day). The 44 ms of the page is a distance that is gone: a robot in Tokyo now has Bybit's
price and reaches Bybit in 1 - 2 ms.

**Main set now: L5** = blows after 12 November 08:20 UTC whose Bybit half comes 5 ms and more after Binance's half: 441 of 1 070 (raw clocks; 192 at 20 ms, 154 at
44 ms; Bybit first by 5 ms in 79). After our send by 5 ms and more: 126. Control C5: 100 of the other blows after that day, seed 1.

**Moments.** A5 = Binance's half + 5 ms (1 ms of way, 4 ms of ours, В-372), beside + 3, + 10, + 20 ms. B5 = our send + 5 ms, beside + 3 and + 10.

**Words.** 36 days, 20 a month = 24 blows. Taking the old price: `left` >= 1 % with `usd` >= 500 at A5 in 24 blows and more -> "the quotes wait". The standing order:
`ahead` >= 0.1 % at B5 in 24 and more. Fewer -> dropped. The control as above. Every count also without the largest coin.
The page's first words (L, 44 ms, 389 blows) become rows, split at 12 November; they carry no word any more.

**The gate on the update gap decides more here:** a book renewed every 20 ms or slower cannot tell 5 ms. Then the prints beside it: does anybody take the old price
on Bybit between Binance's half and Bybit's half (number of prints and their $ at a price 1 % and more behind Binance's last)? That row is given in any case.
