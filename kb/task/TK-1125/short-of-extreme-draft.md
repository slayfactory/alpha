# The order a little short of the extreme (TK-1125; registered as PS-1515, before the count; amends PS-1508)

**Owner words.** «пока продолжай покать перекапывать» · «меня че напрягает что ноябрь декабрь мелкий процент» · «500 одна лимитка» · «проверь еще с ебаным шагом цены монеты» · «запрещено пользоваться пересидкой как взломом системы».

**Thesis.** On the fine step 466 of 880 live orders a grid are never filled (every contract: 1 991 of 3 309); they are taken back by the MACD life. The second hit that turns just before the extreme is the same event as the one that turns just behind it, and we stand only behind. An order 0.1 - 0.3 % short of the extreme takes part of them for a slightly worse price on all the others.

**What is known (PS-1508, seen days, fine step, 408 lots a grid, 214 R).** The other way was run: 0.1 % BEYOND the extreme -20 R [-45..3] with 23 lots fewer, 0.3 % beyond -36 [-78..1] with 50 fewer; every contract -90 R at 0.1 %. At 0.1 % beyond, fine step, 31.5 lots a grid were lost at +1.89 R [1.43..2.47] each, 6 were new, the kept ones gained 31 R (critic's recount, stored lots). An order 0.1 % short gives up about 24 R and needs 13 new lots at that rate to pay even; at 0.3 % about 66 R and 38 lots. The mirror promises about +20 R and +36 R, no more. The engine refuses an offset under zero today; nobody has run it.

**Object.** Cell 1504 as in the corrected base (`run-db` contexts of `thin-window`, step of the day before), every contract, four grids, 1 October - 18 December 2026. One change: the limit stands X % of the price nearer to us than the extreme, rounded to the price step on the extreme's side. Everything else to the letter: the blow and its size are measured to the extreme, the stop is a quarter of the blow from OUR price, post-only, 4 ms, the life by MACD 6/52/21, the exit 12/104/42, 5 $ at the stop, at most 500 $.

| cell | X, % | role |
|---|---|---|
| 1731 | 0.1 | MAIN, the only one; the mirror of P11 |
| 1732 | 0.3 | row; the mirror of P12 |
| 1733 | 0.5 | row |
| 1734 | 1.0 | row (half of the bounce: another trade) |

**Gate.** X = 0 gives the base byte for byte; a hand-made tape for each: the price turns between our price and the extreme (filled), turns before our price (not), our price is crossed while the order flies (refused, sent again).

**Blind first:** orders sent, filled, refused; lots a grid new against the base (same coin and side within 60 s, one to one), lost, kept; how far short of the extreme the unfilled orders of the base turned (thirds, by step). Before any $: new lots a grid less the base's lots lost, fine step, and the lots the 500 $ deposit has no room for. Under 10 at X = 0.1 (31 at 0.3) the $ of that cell are not opened: even at the upper band of R a lot they do not pay the price given up. The break-even counts, 13 and 38, are printed beside. Orders whose price does not move after rounding are counted (every contract 7.7 % at 0.1 %, fine none).

**The word.** D = the $ of the cell on one 500 $ deposit less the base's, fine step, own side's price through the book, paired by 3-day blocks (4 000 draws, 95 %, seed 1); 2.8 SE printed first. The R a lot of the new lots is no evidence: they are the ones that turned before the extreme, and in the base too the lots that never went 1 % against us make +1.6 to +2.4 R each. Only D over all lots is read. The equal-SD condition scales a cell down, never up (an order is at most 500 $). "A candidate" = D above zero at 95 % on the fine step AND D over every contract above zero as a sum AND not under the base's $ at the base's daily SD. «Below» = under zero by the band. Else «not told apart». A candidate is one more row of the honest look and no change of the frozen book.

**Rows.** Every contract and the coarse step; R a lot of the new, the kept (the price given up) and the lost; lots filled within 4 ms and later; the full set of the owner ($, % of the deposit, drawdown, Sharpe, trades, win rate, plus over minus, worst trade, МПП, МПУ, months, long / short); November and December apart; without the best coin; the worst of the three prices; each lot cut to the $ printed beyond our price in the ms of its fill and in the next 100 ms (`all-fill`), and, on every contract, fills only by a print two steps and 0.02 % or more beyond our price.

**Self-deception.** 1. The whole curve from 0.3 beyond to 1.0 short is one line of seven points, zero among them: if only one point sticks out, it is noise. 2. A lot that turns exactly at our price is what a fill rule by prints likes most: we ask for a print BEYOND our price, but the queue there is a guess; the cut row says how much hangs on it. 3. The stop comes nearer to the extreme by X: stops hit between the two levels are counted apart. 4. Trial 33 on the same days: over all of them the bar is 3.2 standard errors, and D in standard errors is printed beside it. A candidate under that bar is called "worth a row on the new days" and nothing else: no change of the frozen book, no $ promised to the owner, no second pass with another X on these days.

**What each answer leads to.** A candidate: beside the frozen book on new days. Not told apart: the likely answer even if the thesis is true (the mirror's +20 R is 1.65 standard errors; the pass tells 34 R apart). It says nothing against the offset; the exact extreme stays because it is what stands. Below: the money is in the last ticks, and the queue at the extreme (Test 0) becomes the first question.

## Drop basis
| what goes | whose notion | formula | checked as a detector | count removed |
|---|---|---|---|---|
| LYNUSDT | the owner's (`В-356`) | the name | - | printed |
| the coarse step, out of the word only | the owner's idea, border ours (H-501) | step of the day before under 0.01 % of the price | it stays as a row | printed |
