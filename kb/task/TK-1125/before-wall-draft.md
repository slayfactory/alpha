# TK-1125 / H-537: a limit one per cent before the exchange's wall

Owner: «как взять палку ближе к ее концу, иссяканию ее инерции» · «ух ебать. а марк прайс то я не додумался посмотреть» · «в общем мой адвайс такой - искать взлом рынка в другом месте, либо в этом со стопом, но если сджелки реально охуевше приносят» · «высокое соотношение риск прибыль удобнее держать при сбалансированном стопе».

**The mechanics.** Nobody can buy above mark x (1 + bound) or sell below mark x (1 - bound); the mark stands for a second or two after a blow, then walks after the spot (0.7 % in 2 s, 5 % in 5 s). The stick has a ceiling known beforehand, it is the one place where its end is not a guess.

**Where it comes from, said openly.** Point 0 of H-534 (24.12.2026, `wall.md` on `t3/tk1125-wall`):
- its bar read by the letter of amendment 1: on the exchange's own wall 5 of 75 blows print over 0.1 % beyond (passes, one in ten), on the wall we can know 15 of 75 (does not). So the word of that page is **«the wall is real, we cannot follow it in time»**, the order 0.1 % before it is dropped and its engine key is not built;
- the described rows of amendment 2 showed another thing: a limit resting **1 % before** the known wall, touched by any print, 249 touches on 164 coin-days: the price stands +3.2 % our way after 1 s, +2.6 [1.5; 3.8] after 10 s, +3.6 [2.0; 5.1] after 60 s; at 1.5 % before +2.7 / +2.7 / +3.8, at 0.5 % +3.2 / +2.5 / +3.6, at the wall itself +0.3 / -1.3 / -0.3, behind it -0.8 .. -4.9. Falls (we buy) +4.2 / +3.7 / +6.1, rises (we sell) +2.5 / +1.8 / +1.7 [-0.4; +3.7]. After the first 1 % in 1 s the level is met in 0.9 s (median), 17 % in under 4 ms.
This page is that row made into a trade. **The place was chosen on these days**, so nothing here can be more than «candidate on seen days».

**Row.** Vessels «wins» and «small-minuses». **Thesis.** See: the mark's last row, the wall it draws, a price that has begun to run. Do: one limit 1 % before the wall, the stop just behind the wall, where no market order reaches. Why: the seller of last resort is the exchange's own rule; what is left of the stick to run is at most 1 % + the mark's walk, what comes back is several per cent. If it is false, the fills are the blows whose mark walks with them, and the stop behind the wall is hit as often as the level is met.

**Known, not asked again.** The live rule's own lots within 2 % of the wall: +0.47 R (0.5 - 2 %), +0.28 (under 0.5 %) against +0.27 far from it: a label. The live rule cannot see this entry: it sells the first bounce, this order waits for the end.

## Object, and the hours without a choice
All 538 contracts (LYNUSDT out), 1 October - 18 December 2026. The hours of the rows above were hours of a listed blow. Here the hours are found from public minute candles only: every coin-minute where the futures' high (low) comes within 3 % of the wall drawn from the minute mark's low (high) of that minute or the one before. **Step 0:** how many coin-hours, how many of them not held yet, fetched the same way; how many touches they add.

## The order (one deposit, 5 $ risk, at most 500 $)
- **Armed** by the first print 1 % or more from the last print at least 1 s old, toward the wall. Until then nothing rests (an order on each of 538 coins has no margin).
- **Price** 1 % before the wall of the last mark row known (stamp + 95 ms), rounded away from the wall; sent, arrives 4 ms later, post-only, refused when the price is there already; **moved with every new row**, 4 ms later. Nothing is taken back sooner than its arrival.
- **Fill** only when a print goes beyond the price (one step or more); a print at the price is counted apart («at the price»), not filled.
- **Life** as the live rule's: the MACD 6/52/21 wave.
- **Stop** 0.5 % behind the wall of the moment of the fill, fixed then; own side's print, 4 ms, the live way. Size = 5 $ over that distance.
- **Exit** the live MACD 12/104/42 on closed quarter-second bars. Beside it only: the target half way back from the entry to the price 1 s before the arming print.
- Fees as in the live rule.
Main cell: 1 % / 0.5 %. Neighbours: the place 0.5, 1.5 and 2 %; the stop 0.25 and 1 % behind. Placebos: the same order at the same distance from a false wall (bound - 4 % on the 15 % coins; the coin's own price 60 s before in place of the mark).

## Steps
0. The hours; coverage; then blind: orders armed, sent, refused, moved, touched, filled, at the price; ms from the arming to the fill; how far the mark had walked; coins and days; by bound; how many of the fills stand on a coin and side where the live rule holds a lot or had one in the last 60 s.
1. **By a reader over the tape, not the engine** (a first small thing, В-370). R, stops, the owner's full set (% of 500 $, drawdown, Sharpe, trades, won, plus / minus, worst, МПП, МПУ, months, long / short), fine step beside every contract.
2. Against the placebos: difference of R a lot, bands by 3-day blocks and by coin-days, the wider one.
3. Together with the live rule on one deposit: $, drawdown, $ at live's drawdown; lots that meet on one coin.
4. Ten fills by hand beside the tape and the mark rows, the five largest losses among them.

## Reading
«Candidate on seen days, for the engine and new days» = the main cell's R a lot above zero with the band off zero on both sides together, the same sign in both halves of the days and in at least 4 of the 6 neighbours, **and** above the better placebo with the band off zero. Else rows. Longs and shorts are printed apart, no side is chosen here. Tries: 1 + 6 neighbours + 1 exit.
What 150 - 250 fills can see goes on the page before R (the spread of R from the blind step's stops).
Drop basis: LYNUSDT, the owner's word; coins whose bound changed since October are not known and are counted by «prints beyond the wall by over 1 %».
