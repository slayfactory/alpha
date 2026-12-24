# TK-1125 / H-539: quick fills at a smaller blow (before the run)

Owner: «почему именно 5%» · «надо как то придумать чтобы не втыкаться посередине палки если она еще летит» · «таймер мне совсем не нравится» · «только если пробуешь не упарывайся жестко. сначала мвп собирай» · «высокое соотношение риск прибыль удобнее держать при сбалансированном стопе».

**Where it comes from, said openly.** The border of 5 % was only ever counted with a long life of the order (MACD 6/52/21). With it 3 % is no better: 1 257 $ at a drawdown of 146 against 1 039 at 42 (PS-1508, cells 1701 / 1700, fine step). H-530 (`order-life.md`) cut the life at 5 % only: 20 ms 738 $ at a drawdown of 29 $. Nobody crossed the two.

**The look (24.12.2026, stored lots of cells 1701 = 3 % and 1702 = 4 %, seen days, own exit prices of that walk, no engine).** Its rule was written into the bank (H-539) before the money was read: go on only if the lots with a blow of 3 - 5 %, filled within 20 ms of the arrival, earn 0.3 R a lot or more at 40 lots a grid or more on the fine step, and over 0.15 without their best coin. Glue `tools/p42/tk1125/quick-small/look.sh`. Fine step, lots a grid:

| blow at the send | filled within 4 ms | 5 - 20 ms | 21 ms - 1 s | later |
|---|---|---|---|---|
| 3 - 4 % | 131, +0.60 R | 13, +0.35 | 84, -0.08 | 100, +0.02 |
| 4 - 5 % | 84, +0.67 | 12, +1.35 | 47, +0.15 | 60, +0.03 |
| 5 % and more (cell 1700) | 184, +0.86 | 27, +0.65 | 103, +0.20 | 100, +0.27 |

3 - 5 % within 20 ms: 240 lots, +156 R (without the best coin +127, without the best day +142), 42 coins, 66 days, longs +72 / shorts +84. Every contract: 560 lots, +0.29 R. The rule is met. It was one look at about 40 classes; what it cannot say: a taken-back order frees the coin, an order at 3 % takes the place of the later one at 5 %, the stop is known 4 ms after the fill (H-536).

**Row.** Vessels «wins» and «stops». **Thesis.** See: a blow of 3 % and more and its bounce. Do: the live order, taken back when nothing has hit it 20 ms after the start of the zone. Why: a print through the extreme in the same burst is the end of a hole in the book, whatever the blow's size; a print later is a price that comes back to its extreme, a trend. If it is false, the quick lots of small blows are paid by the exit price and the fees, which weigh more over a stop of 0.75 %.

**The run (no new code).** Cell 1504 with `be` = the border and `bl` = the life in ms from the first print beyond the border (the cancel flies 4 ms), everything else as it is; the stop stays a quarter of the blow, never under 0.3 %; the lot stays at most 500 $. By one clock: every cell also through `book stop-news` at 4 ms (the headline's clock since H-536); that row is the one that is read.

| | life 10 | 20 | 50 ms | MACD |
|---|---|---|---|---|
| 5 % | - | gate-like, 3300 | - | live 1504 |
| 4 % | - | x | - | - |
| **3 %** | x | **main** | x | 1701, stored |
| 2.5 % | - | x | - | - |

Beside the main: the same with the network at 8 ms (`bf` = `ml` = 8). Seven new cells, four grids, one engine turn (about 8 minutes) and one walk. Gates: 1504 and 3300 equal to the stored ones on every grid.

**Printed.** Blind first: lots a grid, by blow, coins, days, how many blows of 5 % and more the main loses to its own earlier order. Then the owner's full set (% of 500 $, drawdown, Sharpe, trades, won, plus / minus, worst, МПП, МПУ, months, long / short / all), fine step first, every contract beside; $ at live's drawdown; the size of the lots and how many are cut by the 500 $ and by the prints of the next second; the loss of the stopped lots in R (median, 90th of 100, worst); the exit at the first book after beside the mended one.

## Reading
1. **The new part by itself** (the test): lots of the main cell with a blow under 5 %, R a lot with the wider band of 3-day blocks and coin-days. Off zero, and above zero without the largest coin and without the largest day.
2. **The book:** the main's $ at the live headline's drawdown against the live headline (4 / 4: 954 $ at 52 $), 3-day blocks drawn together for both; the share of draws in which it is higher. Beside it the 5 % / 20 ms cell, so that the gain of the border is not mixed with the gain of the life.
3. «Candidate on seen days» = 1 holds, the share in 2 is 0.9 or more against live **and** 0.8 or more against 5 % / 20 ms, and the mean win is at least the mean loss. 1 without 2: «small blows pay, the book is not better». Neither: «no».
4. The network at 8 ms is a row beside every number, not a condition: the live rule loses 43 % of its $ there too.
Seven tries after a look; days are seen, so nothing here can be more than a candidate, and nothing in the live spec moves by it.

**Known against it.** The quick fills are the part of the book that rests most on the 4 ms and on the refusal model: 123 of 406 live lots fill in the first ms our order is there. Smaller blows make this part larger, not smaller. How crowded these bursts are (prints in the 24 ms around the send, the class of 1 000 and more) is printed for 3 - 5 % and for 5 % and more: if small blows are less crowded, the late feed of the rush weighs less on them.
**Not here:** a life without a clock (the order goes when the price has walked back a set share of the blow): a page of its own if the main holds, because the owner does not want timers.
Drop basis: LYNUSDT, the owner's word.
