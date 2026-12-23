# TK-1125 / H-537: a limit 1.5 per cent before the exchange's wall

Owner: «как взять палку ближе к ее концу, иссяканию ее инерции» · «ух ебать. а марк прайс то я не додумался посмотреть» · «в общем мой адвайс такой - искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «высокое соотношение риск прибыль удобнее держать при сбалансированном стопе».

Critic: `docs/research/reviews/tk1125-critic-2026-12-24-before-wall.md` (FIX, eight texts; 1 - 7 are in this page, 8 is the wording of H-535).

**The mechanics.** Nobody can buy above mark x (1 + bound) or sell below mark x (1 - bound); the mark stands for a second or two after a blow, then walks after the spot (0.7 % in 2 s, 5 % in 5 s, 8.5 % in 10 s). The stick has a ceiling known beforehand.

**Where it comes from, said openly.** Point 0 of H-534 (24.12.2026, `wall.md` on `t3/tk1125-wall`):
- its bar read by the letter of amendment 1: on the exchange's own wall 5 of 75 blows print over 0.1 % beyond (passes, one in ten), on the wall we can know 15 of 75 (does not). So the word of that page is **«the wall is real, we cannot follow it in time»**, the order 0.1 % before it is dropped and its engine key is not built;
- the described rows of amendment 2: a limit resting before the known wall, touched by any print, how far the price stands our way after 1 / 10 / 60 s:

| level before the known wall | 1 s | 10 s | 60 s |
|---|---|---|---|
| 3 % | +1.73 | +1.70 | +2.94 |
| 2 % | +2.38 | +2.27 | +3.35 |
| 1.5 % | +2.71 | +2.70 | +3.80 |
| 1 % (249 touches, 164 coin-days) | +3.22 | +2.60 [1.5; 3.8] | +3.59 [2.0; 5.1] |
| the wall | +0.33 | -1.28 | -0.32 |

At 1 % the medians are +1.03 / +2.55 / +5.11; falls (we buy) +4.17 / +3.72 / +6.11, rises (we sell) +2.51 / +1.76 / +1.73 [-0.38; +3.75]. After the first 1 % in 1 s the level is met in 0.9 s (median), 17 % in under 4 ms. One coin (AGTUSDT) and one day (13 October) carry about an eighth each.

The word of H-534 is final and is not reopened here. **This page is an exception to amendment 1 (PS-1543), made after its count was seen.** The order 1.5 % / 0.5 % was registered in amendment 2 (PS-1545) before the count, on the condition that the key is built; the condition was not met. The reason for the exception does not come from the result: the bar asked whether the wall is known to 0.1 %, because that order stood 0.1 % before it; an order 1.5 % before the wall does not need this (6 of 75 blows go over 1 % beyond the known wall). The rows of these days were seen (8 levels, 3 horizons), so nothing here can be more than «candidate on seen days», and a second exception on these days is not made.

**Row.** Vessels «wins» and «small-minuses». **Thesis.** See: the mark's last row, the wall it draws, a price that has begun to run. Do: one limit 1.5 % before the wall, a fixed stop 0.5 % behind the wall of the moment of the fill. Why: a deep stick comes back; **the question is whether the wall adds to that**. Known against it: the levels 2 and 3 % before the wall earned too (+2.3 and +1.7 % after 10 s), and the return does not jump near the wall. Known for it: 78 and 85 % of the blows that reach 3 and 2 % before the wall go 1 % further, 31 % of those that reach 1 %. If it is false, the true wall lies on the line of the false ones, in R and in the stopped share. The stop is protected by the exchange's rule for 1 - 2 s only, then the mark walks (5 % in 5 s) and it is a plain fixed stop of 2 %; it is not moved, because that would widen a stop on a losing lot.

**Known, not asked again.** The live rule's own lots within 2 % of the wall: +0.47 R (0.5 - 2 %), +0.28 (under 0.5 %) against +0.27 far from it: a label. The live rule cannot see this entry: it sells the first bounce, this order waits for the end.

## Object, and the hours without a choice
All 538 contracts (LYNUSDT out), 1 October - 18 December 2026. The hours of the rows above were hours of a listed blow. Here the hours are found from public minute candles only: every coin-minute where the futures' high (low) comes within 3 % of the wall drawn from the minute mark's low (high) of that minute or the one before. These hours hold every fill possible at the true wall. **Each false wall gets its own hours, drawn the same way within 3 % of itself**; no false wall is read on the hours of the true one.

## The order (one deposit, 5 $ risk, at most 500 $)
- **Armed** by the first print 1 % or more from the last print at least 1 s old, toward the wall. Until then nothing rests (an order on each of 538 coins has no margin).
- **Price** 1.5 % before the wall of the last mark row known (stamp + 95 ms), rounded away from the wall; sent, arrives 4 ms later, post-only, refused when the price is there already; **moved with every new row**, 4 ms later. Nothing is taken back sooner than its arrival.
- **Fill** only when a print goes beyond the price (one step or more); a print at the price is counted apart («at the price»), not filled.
- **Life** as the live rule's: the MACD 6/52/21 wave.
- **Stop** 0.5 % behind the wall of the moment of the fill, fixed then. The stop is a market order under the same rule: it cannot be filled while the wall stands before it, and is filled at the wall's next step. The reader fills it at the first own-side print 4 ms after the stop is touched, never at the stop. Printed: the loss of the stopped lots in R (median, 90th of 100, worst), and how many were filled beyond the stop by over 0.5 %. Size = 5 $ over the distance from the entry to the stop.
- **Exit** the live MACD 12/104/42 on closed quarter-second bars. Both exits are read on our own side's print, 4 ms after the decision. Beside it only: the target half way back from the entry to the price 1 s before the arming print.
- Fees as in the live rule.
Main cell: **1.5 % / 0.5 %**, as registered in PS-1545 before the count. Neighbours, rows only: the place 0.5, 1 and 2 %; the stop 0.25 and 1 % behind.
Placebo: a line of false walls on the 15 % coins, bound - 6, - 5, - 4, - 3 and - 2 %, the same order, the same stop distance, each on its own hours. R a lot is fitted on depth; the number is the true wall's R above the line carried on to it, band by 3-day blocks and by coin-days, the wider one. The same line for the stopped share. Beside it the median size of the blow at each wall. The coin's own price 60 s before is nearly the same wall: a row, no part of the reading.

## Steps
0. **Blind (no R, no $).** How many coin-hours for the true wall and for each false one, how many not held yet, fetched the same way; coverage. Orders armed, sent, refused, moved, touched, filled, at the price; ms from the arming to the fill; how far the mark had walked; coins and days; by bound; how many of the fills stand on a coin and side where the live rule holds a lot or had one in the last 60 s; the largest coin and the largest day by fills. Orders resting at once over **all** coins and hours, not only near the wall, the 95th of 100 and the most. If more than two rest at once in over 5 % of the time an order rests, the arming is changed on this blind count, before R, and said. The mean square of R by coin-day, printed without the sign. Then a stop: the coordinator reads step 0 before step 1.
1. **By a reader over the tape, not the engine** (a first small thing, В-370). R, stops, the owner's full set (% of 500 $, drawdown, Sharpe, trades, won, plus / minus, worst, МПП, МПУ, months, long / short), fine step beside every contract. After the reading, as rows: fills on a strict pass, turned at the price, refused in 4 ms, each with what the price did 1, 10 and 60 s later.
2. The line of the false walls: R and the stopped share.
3. Together with the live rule on one deposit: $, drawdown, $ at live's drawdown; lots that meet on one coin.
4. Ten fills by hand beside the tape and the mark rows, the five largest losses among them.
The rows a touch and a fill are **stored** (coin, ms, side, level, wall, mark row, fill, stop, exits, R).

## Reading
«Candidate on seen days, for the engine and new days» = the main cell's R a lot above zero with the wider band off zero, the same sign in both halves of the days and without the largest coin and without the largest day, **and** the mean win at least the mean loss in $ (the owner: «если 5 стоп, тогда должна быть минимум 5 прибыль»). **«The wall adds»** is a second, separate word: the main cell above the depth line with the band off zero. The first without the second is named «a deep stick comes back, the wall is not shown» and goes on as a page about depth. Neither: rows. The neighbours are the same touches and prove nothing. Falls and rises are printed apart, no side is chosen here.

What can be seen, before R: 150 / 200 / 250 fills see 0.40 / 0.35 / 0.31 R by the live lots' spread (1.43 at a 2 % stop, a coin-day as one lot), up to 0.8 R by the touches' own band; the page's own number comes from the mean square of R by coin-day, printed without the sign. The word «the wall adds» needs about 0.5 R or more, the rows promise no more than that: «not decidable» is a likely answer and is not a no.

Tries: 1 + 5 neighbours + 1 exit + 5 false walls, after 8 levels x 3 horizons seen on the same days.
Drop basis: LYNUSDT, the owner's word; coins whose bound changed since October are not known and are counted by «prints beyond the wall by over 1 %».
