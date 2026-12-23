# TK-1125 critic, 24.12.2026: H-537, a limit before the exchange's wall

Page: `kb/task/TK-1125/before-wall-draft.md` @ `adba8ea43` (t3/tk1125-records-5). Ground: `wall.md`, `wall/`, `spot-follow.md` @ `979d2a534` (t3/tk1125-wall); PS-1543, PS-1545.

**Verdict: FIX, 8 texts.** The count may be run, as an openly named exception and at the place that was registered before the count (1.5 %, not 1 %). The question must change: the stored rows show that a deep limit in a stick earns, they do not show that the wall adds anything to it. As written, the first placebo loses by construction and the second one refuses by construction.

Scope vs owner words: «как взять палку ближе к ее концу, иссяканию ее инерции» - the page answers it, a limit near the end of the stick. «либо в этом со стопом, но если сджелки реально охуевше приносят» - asks for a stop and a large gain a trade; the page has the stop, its reading has no bar for the size of the gain (text 7).
Speed first: stored tables only, one script of my own, a few seconds. The page's own step 0 is the cheap part and must stay before the reader.
Drop basis: 3 conditions, 1 checked as detectors, 2 only label (checked: the hours within 3 % of the wall, every possible fill at the true wall lies inside; labels: LYNUSDT out, touches under 4 ms refused).
False positive: a fade of any deep stick is read as "the wall works"; a false wall loses because its hours were cut by the true one.
False negative: "above the better placebo" with a placebo that is nearly the same wall refuses a real effect; the wall-against-depth difference is about as large as what 200 fills can see.

## 1. Is it a way round amendment 1?

In substance yes, and it can be made fair.

- PS-1543: if (a) passes and (b) does not, the word is "the wall is real, we cannot follow it in time", and the engine key is not built. Result: (a) 5 of 75, (b) 15 of 75. The word stands and is final for the order 0.1 % before the wall.
- PS-1545 registered this very order **before** the count, but on a condition: "If the engine key is built after point 0, the main cell becomes: a limit 1.5 % before the wall, the stop 0.5 % behind the wall". The condition was not met. A reader in place of the key does not change that: it is the same order on the same days.
- The page then moved the place from 1.5 % to 1 % after seeing the rows. That is a choice nobody needs: 1.5 % gave +2.7 / +2.7 / +3.8 after 1 / 10 / 60 s, 1 % gave +3.2 / +2.6 / +3.6.
- A reason that does not come from the money exists: the bar asked whether we know the wall to 0.1 %, because the order stood 0.1 % before it. An order 1.5 % before it does not need that precision: 6 of 75 blows go over 1 % beyond the known wall.

So: name it an exception with that reason, keep the registered cell as the main one, 1 % is a neighbour (texts 1, 2).

## 2. The +2.6 % after 10 s

**The wall or the depth?** The levels 2 and 3 % before the wall were the control in H-534. They earned:

| level before the known wall | 1 s | 10 s | 60 s |
|---|---|---|---|
| 3 % | +1.73 | +1.70 | +2.94 |
| 2 % | +2.38 | +2.27 | +3.35 |
| 1.5 % | +2.71 | +2.70 | +3.80 |
| 1 % | +3.22 | +2.60 | +3.59 |
| the wall | +0.33 | -1.28 | -0.32 |

From 3 % to 1 % the price is 2 % better, the result only +1.49 / +0.90 / +0.65 better. The return does not jump near the wall: the rows speak for "a deep stick comes back".

**What speaks for the wall**, and must not be lost: how often the blow goes on. Of the blows that reach 3 / 2 / 1 % before the known wall, 78 / 85 / 31 % go 1 % further. So the wall does cut the stick, and its gain should be seen in **fewer stopped lots** and not in a larger return. The page must therefore compare the stopped share with the false walls too, not R alone (text 6).

**Touch against fill.** In a flying stick a resting limit is passed strictly (99 of 99 in the H-534 look), so the queue takes mainly the touches that turn at the price itself, and those are the best ones. The page counts them apart: right. 17 % of the touches at 1 % (16 % at 1.5 %) come under 4 ms after the signal: refused, and they are the fastest blows. They need their own row of what the price did.

**One touch in 60 s a level** is fine for a trade with one lot at a time.

**The hours.** For the true wall the page's hours are sound: the wall is drawn from the minute mark's low (high) of this or the minute before, so every fill possible at 2 % or nearer lies inside. This removes the choice by a listed blow. For a false wall they are not sound, see 4.

**The print.** The result was read on the last print of any side. A long leaves on a bid, a short on an ask. In a blow this is worth more than usual, so the reader must use our own side's print for both exits; the page says it for the stop only.

**Coins and days** (stored rows of blows, not touches; blows that reach the level):

| level | blows | coins | largest coin | largest day |
|---|---|---|---|---|
| 1.5 % | 135 | 85 | AGTUSDT 18 | 13 October 15 |
| 1 % | 118 | 78 | AGTUSDT 16 | 13 October 14 |

One coin and one day carry about an eighth each. Not one accident, but enough to move a mean carried by tails: at 1 % the medians are +1.03 / +2.55 / +5.11 against means +3.22 / +2.60 / +3.59. The per-touch rows are not stored, so the mean without them is **not counted**; it is owed.

**The rises.** At 1 %: falls 106 touches +4.17 / +3.72 / +6.11, rises 143 touches +2.51 / +1.76 / +1.73 [-0.38; +3.75]. Coins with the 10 % bound: 21 touches, -0.75 [-4.79; +4.49] after 10 s, nothing can be read there.

## 3. The order

**The stop's reason is wrong, the stop is right.** "Just behind the wall, where no market order reaches" holds for 1 - 2 s. Then the mark walks: 0.73 % in 2 s, 5.2 % in 5 s, 8.5 % in 10 s. After that the stop is a plain fixed stop, 2 % from a 1.5 % entry. Keep it fixed: moving it with the wall means widening a stop on a losing lot.

**What a gap costs.** Our stop is a market order under the same rule: while the wall stands before the stop, nobody trades there and we cannot leave there. The stop is reached only after the wall has moved past it, and the wall moves in steps, one row a second, about 1 % a row. So the fill is at the next step and not at the stop. The 15 blows over 0.1 % beyond the known wall go 0.69 % beyond it in the middle and 4.81 % at most; against the wall by the second the largest are NILUSDT 4.04 % and IOTXUSDT 2.56 %. My guess from the steps, not a count: about 1.3 R for a middle stopped lot at a 2 % stop, over 3 R at worst. The loss of a stopped lot must be a printed number, never taken as 1 R.

**How often.** Of the blows that reach 1.5 % before the wall, 7 % print 0.5 % or more beyond the wall within the blow (8 % of those that reach 1 %). This is a floor: it is measured against the wall of that moment, not the wall of the fill, so the walk is not in it.

**Arming.** 1 % in 1 s is a frequent event: signals of 2.5 % alone are about 258 a day. The near-wall hours do not see the armings elsewhere, and live they would take margin too. Orders resting at once, on all coins and hours, are a blind count that can stop the page: at 2 % the size is 250 $, two orders fill the deposit.

## 4. The placebos

- **The false wall (bound - 4 %)** meets smaller blows. On the 15 % coins, blows that reach 5 % before the true wall: 271, median size 11.7 %; blows that reach 1 % before it: 100, median 14.6 %. A smaller blow has less to give back.
- **Its hours are cut by the true wall.** Hours within 3 % of the true wall hold only those touches at 5 % before it whose blow went on at least 2 % further. The false order is thus shown mostly its losers. Every false wall needs hours drawn from itself.
- **The price 60 s before in place of the mark** is almost the same wall: the mark lags so little before a blow that both stand together (crowd ratio in H-503: 3.42 against 4.03). It is not a placebo. "Above the better placebo" would then ask the wall to beat itself.
- **How to match.** The size of a blow cannot be held equal: nothing trades deeper than the wall. So take a line: false walls at bound - 6, - 5, - 4, - 3 and - 2 %, each with its own hours, same place and same stop distance; fit R a lot on depth; ask whether the true wall lies above the line carried on to it. The 10 % wall against the 10 % depth on 15 % coins would be the natural pair, but it has 21 touches.

## 5. Power, bar, tries

- Spread of R from the live rule's lots with a 2 % stop: 1.43. With 200 fills the error is 0.10 R and 0.28 R is seen; if a coin-day counts as one lot, 0.35 R. At 150 fills 0.40 R, at 250 fills 0.31 R.
- That is the kind side. The touches' own band at 1 % (+2.6 [1.5; 3.8] on 249) is an error of 0.59 %, on a 2 % stop 0.29 R, so 0.8 R is seen. The truth lies between; it must come from this page's own fills.
- "The spread of R from the blind step's stops" does not give it: a stop says nothing about the wins. Use the mean square of R by coin-day, printed without the sign.
- Against zero the row can be decided: +2.7 % on a 2 % stop is about 1.3 R before stops and fees. Against the depth line it hardly can: the whole gain from 3 % to 1.5 % is about 1 %, i.e. 0.5 R, and the error of a difference is larger. Say so before the run.
- "4 of 6 neighbours" is no evidence: the same touches six times. Keep them as rows.
- Tries: 8 levels x 3 horizons on these days were looked at before this page. The count "1 + 6 + 1" must carry that sentence.
- The owner's bar for a trade («если 5 стоп, тогда должна быть минимум 5 прибыль») is missing from the reading.

## 6. H-535: coins whose spot is on one or two venues

It may be told, as a label:

- lots a grid: one venue 20, two venues 104, of about 1 140; four grids are the same trades four times;
- error of the mean before clustering: about 0.4 R for one venue, 0.18 R for two; -0.35 is not off zero, against the rest it is 1.7 errors; -0.06 against +0.33 is 2.2 errors, one of several rows looked at;
- the venues are those of **today's** index (24.12), not of October - December;
- in the fine step the few such lots go the other way: two venues, 20 lots (5 a grid), +0.89 R;
- no rule follows. The wording is text 8.

## Texts

**1.** In "Where it comes from" replace «This page is that row made into a trade. **The place was chosen on these days**, so nothing here can be more than "candidate on seen days".» with:
"The word of H-534 is final and is not reopened here. **This page is an exception to amendment 1 (PS-1543), made after its count was seen.** The order 1.5 % / 0.5 % was registered in amendment 2 (PS-1545) before the count, on the condition that the key is built; the condition was not met. The reason for the exception does not come from the result: the bar asked whether the wall is known to 0.1 %, because that order stood 0.1 % before it; an order 1.5 % before the wall does not need this. The rows of these days were seen (8 levels, 3 horizons), so nothing here can be more than «candidate on seen days», and a second exception on these days is not made."

**2.** Replace "Main cell: 1 % / 0.5 %. Neighbours: the place 0.5, 1.5 and 2 %; the stop 0.25 and 1 % behind." with:
"Main cell: **1.5 % / 0.5 %**, as registered in PS-1545 before the count. Neighbours, rows only: the place 0.5, 1 and 2 %; the stop 0.25 and 1 % behind." In the title and in "Price" 1 % becomes 1.5 %.

**3.** Replace the thesis from "Do:" to its end with:
"Do: one limit 1.5 % before the wall, a fixed stop 0.5 % behind the wall of the moment of the fill. Why: a deep stick comes back; **the question is whether the wall adds to that**. Known against it: the levels 2 and 3 % before the wall earned too (+2.3 and +1.7 % after 10 s), and the return does not jump near the wall. Known for it: 78 and 85 % of the blows that reach 3 and 2 % before the wall go 1 % further, 31 % of those that reach 1 %. If it is false, the true wall lies on the line of the false ones, in R and in the stopped share. The stop is protected by the exchange's rule for 1 - 2 s only, then the mark walks (5 % in 5 s) and it is a plain fixed stop of 2 %; it is not moved, because that would widen a stop on a losing lot."

**4.** Add to "Stop":
"The stop is a market order under the same rule: it cannot be filled while the wall stands before it, and is filled at the wall's next step. The reader fills it at the first own-side print 4 ms after the stop is touched, never at the stop. Printed: the loss of the stopped lots in R (median, 90th of 100, worst), and how many were filled beyond the stop by over 0.5 %."
And to "Exit": "Both exits are read on our own side's print, 4 ms after the decision."

**5.** Add to "Object": "These hours hold every fill possible at the true wall. **Each false wall gets its own hours, drawn the same way within 3 % of itself**; no false wall is read on the hours of the true one."

**6.** Replace the placebos with:
"Placebo: a line of false walls on the 15 % coins, bound - 6, - 5, - 4, - 3 and - 2 %, the same order, the same stop distance, each on its own hours. R a lot is fitted on depth; the number is the true wall's R above the line carried on to it, band by 3-day blocks and by coin-days, the wider one. The same line for the stopped share. Beside it the median size of the blow at each wall. The coin's own price 60 s before is nearly the same wall: a row, no part of the reading."

**7.** Step 0, add: "Fills on a strict pass, turned at the price, refused in 4 ms, each with what the price did 1, 10 and 60 s later as rows printed **after** the reading; the largest coin and the largest day by fills; orders resting at once over **all** coins and hours, not only near the wall, the 95th of 100 and the most. If more than two rest at once in over 5 % of the time an order rests, the arming is changed on this blind count, before R, and said."
Replace the "Reading" up to "Tries" with:
"«Candidate on seen days, for the engine and new days» = the main cell's R a lot above zero with the wider band off zero, the same sign in both halves of the days and without the largest coin and without the largest day, **and** the mean win at least the mean loss in $. **«The wall adds»** is a second, separate word: the main cell above the depth line with the band off zero. The first without the second is named «a deep stick comes back, the wall is not shown» and goes on as a page about depth. Neither: rows. The neighbours are the same touches and prove nothing. Falls and rises are printed apart.
What can be seen, before R: 150 / 200 / 250 fills see 0.40 / 0.35 / 0.31 R by the live lots' spread (1.43 at a 2 % stop, a coin-day as one lot), up to 0.8 R by the touches' own band; the page's own number comes from the mean square of R by coin-day, printed without the sign. The word «the wall adds» needs about 0.5 R or more, the rows promise no more than that: «not decidable» is a likely answer and is not a no.
Tries: 1 + 5 neighbours + 1 exit + 5 false walls, after 8 levels x 3 horizons seen on the same days."

**8.** For the owner on H-535, word for word:
«Монеты, у которых спот только на одной-двух биржах: на Всем рынке это около 124 сделок из 1 140. Средняя сделка -0.35 R при одной бирже и -0.06 R при двух, у остальных +0.33 R (измерено, те же дни). Для одной биржи это 20 сделок, шум около 0.4 R. Состав бирж взят сегодняшний, не октябрьский. Это пометка, не правило: в Списке таких почти нет, менять нечего.»

## Development

- What works already: a limit 1.5 - 3 % before the wall in a stick has the price on its side at every horizon, on both sides at 1 and 10 s. The thing worth testing is **depth from the price before the stick**, for which the wall is only the last point. It needs no mark stream and has far more touches (379 blows reach 7 % before the wall on the 15 % coins against 100 at 1 %), so it can be decided.
- Falls look better than rises at every horizon. Not a choice here; on new days it is the first split to register.
- Store the per-touch rows this time (coin, ms, side, level, wall, mark row, own-side print after 1 / 10 / 60 s). Every question of section 2 would have been one minute of awk.

## Not checked

- Concentration of the touches' mean by coin and day: the per-touch rows are not stored, only blows were counted.
- The result against our own side's print: not in the tables.
- The number of orders at once: not counted, asked for in step 0.
- Bounds of October against today's bounds. No R of this page was looked at.

## Reproduce

Tables `wall-touch`, `wall-levels`, `wall-beyond`, `wall-beyond-sum`, `wall-crowd` of `kb/task/TK-1125/wall/` and `spot-follow/spot-rows.tsv` @ `979d2a534`. A blow reaches a level when its largest distance to the known wall (90 ms late) is at or beyond it; blows without that number are out. Spread of R: the live lots of cell 1504, first grid, LYNUSDT out, stopped at 2 % with 0.15 % of cost.
