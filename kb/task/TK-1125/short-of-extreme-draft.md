# The order a little short of the extreme (TK-1125; protocol draft, before the count; amends PS-1508)

**Owner words.** «пока продолжай покать перекапывать» · «меня че напрягает что ноябрь декабрь мелкий процент» · «500 одна лимитка» · «проверь еще с ебаным шагом цены монеты» · «запрещено пользоваться пересидкой как взломом системы».

**Thesis.** Six orders of ten are never filled (grid 0, every contract: 3 314 sent, 1 325 filled, 1 989 taken back by the MACD life). The second hit that turns just before the extreme is the same event as the one that turns just behind it, and we stand only behind. An order 0.1 - 0.3 % short of the extreme takes part of them for a slightly worse price on all the others.

**What is known (PS-1508, seen days, fine step, 408 lots a grid, 214 R).** The other way was run: 0.1 % BEYOND the extreme -20 R [-45..3] with 23 lots fewer, 0.3 % beyond -36 [-78..1] with 50 fewer; every contract -90 R at 0.1 %. The better price is worth about +0.06 R a lot at 0.1 % (0.1 % of a lot of 200 - 400 $), 24 R in all, so the 23 lots lost made about 1.9 R each: the lots that turn right at our price are the best ones (a rough count of ours). By the same count an order 0.1 % short gives up about 24 R and needs 13 - 25 new lots like those. The engine refuses an offset under zero today; nobody has run it.

**Object.** Cell 1504 as in the corrected base (`run-db` contexts of `thin-window`, step of the day before), every contract, four grids, 1 October - 18 December 2026. One change: the limit stands X % of the price nearer to us than the extreme, rounded to the price step on the extreme's side. Everything else to the letter: the blow and its size are measured to the extreme, the stop is a quarter of the blow from OUR price, post-only, 4 ms, the life by MACD 6/52/21, the exit 12/104/42, 5 $ at the stop, at most 500 $.

| cell | X, % | role |
|---|---|---|
| 1731 | 0.1 | MAIN a, the mirror of P11 |
| 1732 | 0.3 | MAIN b, the mirror of P12 |
| 1733 | 0.5 | row |
| 1734 | 1.0 | row (half of the bounce: another trade) |

**Gate.** X = 0 gives the base byte for byte; a hand-made tape for each: the price turns between our price and the extreme (filled), turns before our price (not), our price is crossed while the order flies (refused, sent again).

**Blind first:** orders sent, filled, refused; lots a grid new against the base (same coin and side within 60 s, one to one), lost, kept; how far short of the extreme the unfilled orders of the base turned (thirds, by step). No $.

**The word.** D = the $ of the cell on one 500 $ deposit less the base's, fine step, own side's price through the book, paired by 3-day blocks (4 000 draws, 95 %, seed 1), Holm over the two MAIN cells; 2.8 SE printed first. «A candidate» = D above zero after Holm AND, brought to the base's daily SD, not under the base's $. «Below» = under zero by the band. Else «not told apart». A candidate is one more row of the honest look and no change of the frozen book.

**Rows.** Every contract and the coarse step; R a lot of the new, the kept (the price given up) and the lost; lots filled within 4 ms and later; the full set of the owner ($, % of the deposit, drawdown, Sharpe, trades, win rate, plus over minus, worst trade, МПП, МПУ, months, long / short); November and December apart; without the best coin; the worst of the three prices; with fills only where a print goes beyond our price by a step or more.

**Self-deception.** 1. The whole curve from 0.3 beyond to 1.0 short is one line of six points: if only one point sticks out, it is noise. 2. A lot that turns exactly at our price is what a fill rule by prints likes most: we ask for a print BEYOND our price, but the queue there is a guess; the step-or-more row says how much hangs on it. 3. The stop comes nearer to the extreme by X: stops hit between the two levels are counted apart. 4. Four more cells on days that have seen 29; the count of trials goes to 33.

**What each answer leads to.** A candidate: beside the frozen book on new days. Not told apart: the exact extreme stays, the offset is no lever. Below: the money is in the last ticks, and the queue at the extreme (Test 0) becomes the first question.

## Drop basis
| what goes | whose notion | formula | checked as a detector | count removed |
|---|---|---|---|---|
| LYNUSDT | the owner's (`В-356`) | the name | - | printed |
| the coarse step, out of the word only | the owner's idea, border ours (H-501) | step of the day before under 0.01 % of the price | it stays as a row | printed |
