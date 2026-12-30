# TK-1125: C when every sent order holds its room and coin, as a robot must

Owner: «нужна максимальная правдоподобность движка» · «я сколько раз просил считать по вчера» · «меня интересует всегда просадка и риск ревард».

**Thesis (written before any number).** C's $ do not rest on knowing which order will fill: with every SENT order holding room and its coin and side, C keeps at least 98 % of its $ on each range. **False if on any range it keeps less.**

## The rule, written before the numbers

`alpha-rows`, key `resting=on` (default off; the present rows stay byte-equal). It goes with `judge=send` only.

- **Which orders:** every order sent by either stream, filled or not, on list coins and on still coins, taken from the engine's order lists at 4 ms (`blow-orders.tsv`, every row but `not sent`), put into the streams by the reader's own rules (the list's tick rule, the still line, the sticks' blow under 5 %). No rule of membership is written anew.
- **What it holds:** its $ (the order's $ at the brake's share of the send, under the stick's ceiling of 300 $ and the row's 500 $ a lot) of the room, and its coin and side as a lot of its stream does today.
- **Until when:** a filled order: as today. A stick not filled within its life: arrival + 40 ms. Version 4 not filled: arrival + 1 s on list coins, the end of its wave on still coins. Plus 4 ms, the cancel's way, on all three.
- **A version 4 signal while a stick of its coin and side still rests** (sent, not yet filled), key `rests=`:
  - **(a) `rests=refuse`:** version 4 is refused.
  - **(b) `rests=cancel`:** the stick is cancelled and version 4 goes at the send. A stick that fills within the cancel's way (4 ms after that send) fills all the same, and version 4 is refused. The cancelled stick's $ stay in the room until the cancel has arrived, so version 4 needs room beside them. A version 4 order that has no room cancels nothing.
- **Which of the two is C's rule:** (a), unless it costs over 1 % of C's $ on both February - July and 1 October - 18 December.
- **Version 4 alone** is read the same way (its own unfilled orders hold room).

## What is read

C (`d4 life=40 caps=300 room=500`) and version 4 alone, each with `resting` off | on (a) | on (b): largest fall % of 500 / risk-reward / $ on February - July, 1 October - 18 December, the 72 days (August, September, 19 - 29 December), all on one deposit 1 February - 29 December, and by month. 4 ms, launch brake, fixed 500 $, four grids / 4. Beside: version 4 signals a grid that meet a resting stick, orders refused for room and for the coin. Nothing is chosen on the 72 days; 2025 is not read.

## Gate before a row is read

1. Every lot of the stored 4 ms tables is found among the classified sent orders (stream, grid, coin, side, arrival; fill and $ of the order equal), and every filled send that the reader would take is in the table. A difference stops the read and is named.
2. With `resting` off the rows are the lines of the present program, byte for byte.

## Gate 1 as measured (written before any row number)

- All four ranges: every lot is among the sent orders, 0 lots on an unsent order, 0 with another fill. Version 4's filled sends = its lots: 6 046 | 1 987 | 2 774 | 220.
- **$ are not equal for part of the lots, by the reader's own book-size rule** (a lot is cut by the book behind its level, `riskset::money::scale`; never larger than the order, beyond rounding of the stored blow). February - July, $ of lots over $ of their orders (order and lot both capped at 500): sticks on list coins 0.752, version 4 on list coins 0.885, still sticks 0.977, version 4 on still coins 0.994.
- **One filled send without a lot**, in all four grids (February - July, list stick, LABUSDT short, arrival 1 780 595 997 188, order 625 $): the engine's walk has the lot, the reader's table has not. The one rule left that drops it is a book size of zero (by elimination, the book was not read for this).
- **What follows:** a filled order holds the reader's cut $ (as today). An unfilled order holds the engine's full $: the stored books cover filled lots only. Where a robot would have cut it, it holds more room here than the robot's order - **against C**, so a kept thesis stands and a failed one is re-read with this first.
- The read goes on with these two differences named; the rule's «stops» meant a difference with no name.
