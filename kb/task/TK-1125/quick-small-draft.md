# TK-1125 / H-539: quick fills at a smaller blow (before the run)

Owner: «почему именно 5%» · «надо как то придумать чтобы не втыкаться посередине палки если она еще летит» · «таймер мне совсем не нравится» · «только если пробуешь не упарывайся жестко. сначала мвп собирай» · «высокое соотношение риск прибыль удобнее держать при сбалансированном стопе».

**Where it comes from, said openly.** The border of 5 % was only ever counted with a long life of the order (MACD 6/52/21). With it 3 % is no better: 1 257 $ at a drawdown of 146 against 1 039 at 42 (PS-1508, cells 1701 / 1700, fine step). H-530 (`order-life.md`) cut the life at 5 % only: 20 ms 738 $ at a drawdown of 29 $. Nobody crossed the two. From the stored lots the cross is known (critic, `docs/research/reviews/tk1125-critic-2026-12-24-quick-small.md`, own exit prices, stop known at the fill): fine step, 3 % / 20 ms 1 211 $ at a drawdown of 38 $, 5 % / 20 ms 766 at 32, 4 % / 20 ms 936 at 55, 3 % / 10 ms 747 at 38, 3 % / 50 ms 1 306 at 42, live 1 054 at 52. Every contract: 1 275 at 276 against live 1 559 at 146, worse. The same cut gives H-530's lots at 5 % (191 / 215 / 221).

**The look (24.12.2026, stored lots of cells 1701 = 3 % and 1702 = 4 %, seen days, own exit prices of that walk, no engine).** Its rule was written into the bank (H-539) before the money was read: go on only if the lots with a blow of 3 - 5 %, filled within 20 ms of the arrival, earn 0.3 R a lot or more at 40 lots a grid or more on the fine step, and over 0.15 without their best coin. Glue `tools/p42/tk1125/quick-small/look.sh`. Fine step, lots a grid:

| blow at the send | filled within 4 ms | 5 - 20 ms | 21 ms - 1 s | later |
|---|---|---|---|---|
| 3 - 4 % | 131, +0.60 R | 13, +0.35 | 84, -0.08 | 100, +0.02 |
| 4 - 5 % | 84, +0.67 | 12, +1.35 | 47, +0.15 | 60, +0.03 |
| 5 % and more (cell 1700) | 184, +0.86 | 27, +0.65 | 103, +0.20 | 100, +0.27 |

3 - 5 % within 20 ms: 240 lots, +156 R (without the best coin +127, without the best day +142), 42 coins, 66 days, longs +72 / shorts +84. Every contract: 560 lots, +0.29 R. The rule is met. The look counts from the arrival, the run from the first print beyond the border: 235 lots by the run's clock. The rows do not add: at 3 % the main loses 98 of the 191 lots of 5 % / 20 ms, so its small lots bring 783 $ and the book 446. It was one look at about 40 classes; what it cannot say: a taken-back order frees the coin, an order at 3 % takes the place of the later one at 5 %, the stop is known 4 ms after the fill (H-536).

**Row.** Vessels «wins» and «stops». **Thesis.** See: a blow of 3 % and more and its bounce. Do: the live order, taken back when nothing has hit it 20 ms after the start of the zone. Why: a print through the extreme in the same burst is the end of a hole in the book, whatever the blow's size; a print later is a price that comes back to its extreme, a trend. If it is false, the quick lots of small blows are paid by the exit price and the fees, which weigh more over a stop of 0.75 %.

**The run (no new code), two new cells.** Cell 1504 with `be=3` and `bl=20`: at 4 ms, and with the network at 8 ms (`bf` = `ml` = 8). Beside them the stored 1504, 3300 and 1808 (live at 8 ms). One engine turn, four grids, one walk; every 4 ms cell also through `book stop-news` at 4 ms, the row that is read. Gates: 1504 and 3300 equal to the stored ones on every grid; the main has the stored lots' 341 on the fine step, a difference over 2 % is explained lot by lot before any $ is read. No other life and no other border: they are in the table above.

**Printed.** Blind first: lots a grid, by blow, coins, days, how many blows of 5 % and more the main loses to its own earlier order. Then the owner's full set (% of 500 $, drawdown, Sharpe, trades, won, plus / minus, worst, МПП, МПУ, months, long / short / all), fine step first, every contract beside; $ at live's drawdown; the size of the lots and how many are cut by the 500 $ and by the prints of the next second; the loss of the stopped lots in R (median, 90th of 100, worst); the exit at the first book after beside the mended one.

## Reading
1. **The new part** is a row, no test: the look has read these lots (+0.67 R [0.44 .. 0.89]). 2. **The book:** the main's $ at an equal drawdown, 3-day blocks drawn together: better in 0.9 of the draws or more than the live headline (4 / 4: 954 $ at 52 $) **and** in 0.8 or more than 5 % / 20 ms at the same clock. Known before the run: 0.85 and 0.76 on the stored lots; a rule as good as these lots passes both in 21 of 100, so a miss is «not shown», never «worse». 3. **The network:** at 8 ms the main is better than live at 8 ms (1808) at an equal drawdown in more than half of the draws. 4. «Candidate on seen days, fine step» = 2 and 3 and a mean win of at least the mean loss. 2 without 3: «only with a line of 4 ms». 3 without 2: «small quick blows pay, the book is not shown to be better». Neither: «no». Every contract stands beside with its worst lot, and the word names the fine step. The paired $ (main less live, main less 5 % / 20 ms) with bands are rows.

Tries: 2 cells after a look at about 40 classes and 18 cells of the critic on the stored lots; days are seen, nothing here can be more than a candidate, nothing in the live spec moves by it.

**Known against it.** The quick fills are the part of the book that rests most on the 4 ms and on the refusal model: 123 of 406 live lots fill in the first ms our order is there. Smaller blows make this part larger, not smaller. How crowded these bursts are (prints in the 24 ms around the send, the class of 1 000 and more) is printed for 3 - 5 % and for 5 % and more: if small blows are less crowded, the late feed of the rush weighs less on them.
**Counted before the run (critic).** Counted on the stored lots, fine step: 212 of the 235 small lots (86 % of their R) fill in the first 4 ms, 147 in the first one; of live's 404 183 and 123. In 65 of them the stop's trigger comes under 4 ms after the fill (live 41 of 404), so the one clock costs the main more. The 500 $ limit cuts 121 of them. Beside a trade of 5 % / 20 ms the small lots lose (48 lots, -12 R), alone they earn (187, +168 R): known only afterwards. Five coins hold 435 of their 783 $. On every contract one lot loses 118 $ (LIGHTUSDT).
**Not here:** a life without a clock (the order goes when the price has walked back a set share of the blow): a page of its own if the main holds, because the owner does not want timers.
## Drop basis
| condition | whose | formula | checked as a detector | removes |
|---|---|---|---|---|
| LYNUSDT | his (В-356) | by name | not needed | rejects |
| the fine step | ours, found on these days | step of the day before under 0.01 % of the price | critic: every contract is worse than live (0.29) | every contract beside |
| the border 3 % | ours, after the look | `be=3` | critic: 4 % 0.69, 5 % 0.70 against live, 3 % 0.85 | defines the trade |
| the life 20 ms | ours, a timer | `bl=20` from the first print beyond the border | critic: 10 / 50 ms 0.44 / 0.82 | 485 of 826 lots |
| the 500 $ limit | his | size | critic: 121 of 235 small lots | cuts the size |
| one deposit | his | first come | critic: 1 lot a grid | missed ones counted |
| small / own blow, beside a 5 % trade | ours | within 60 s, afterwards | - | label only |
| blow class, time to the fill | ours | rows | - | label only |

**After the run** no further border or life is tried on these days. A candidate goes as a row into the honest look (`new-days-freeze.md` § 4), no word, before those days are opened.
