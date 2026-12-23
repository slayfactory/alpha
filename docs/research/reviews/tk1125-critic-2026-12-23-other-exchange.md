# TK-1125 critic: did the other exchange move too, on the live rule (`other-exchange-draft.md` @ a0a3d20bc, H-493), 23.12.2026

**FIX, 8 texts; PASS once they are in word for word. The one test on the fine step stays. The strongest objection: the row for the owner's 90 % is 90 % without Bybit. On our own stored lots the price goes 0.5 % our way in 90 % of all fine lots, and a target there would bring at most 61 R of 208.**

Scope vs owner words: «либо где огромный винрейт типа 90%+» - a high share is easy to make, text 5 puts its price beside it; «запрещено пользоваться пересидкой как взломом системы. в анализе используй мпп и мпу тоже» - the count ends with the lot, text 5.
Speed first: four scripts under two minutes in all on stored Binance lots; no lock, no engine, no tape, no Bybit price. The pass needs about 2 080 vendor files, not 3 000 (text 8).
Drop basis: right as it stands; contracts without Bybit are 7 of 413 fine lots a grid and 187 of 1 318 on every contract.
False positive: `own` in PS-1513 looks 60 s past the blow, and 100 % of our lots are over by then: a lot that ran away from us would be called `both` because it ran. Text 3.
False negative: the test sees «lots of `both` make nothing» from about 100 lots up and never sees «they make half»; the draft would call that a «no». Text 7.

Object: cell 1504, lots on the contracts Bybit has: **406 a grid fine, +205 R; 1 131 on every contract, +310 R.** R at our own side's price; marks drawn at random 50 times, blocks of 3 days. «Measured» unless marked (model).

## 1. The one test
| 2.8 SE of the difference, R a lot (by event / by coin) | group of 15 % | 30 % | 50 % |
|---|---|---|---|
| **fine, 406 lots** | 0.63 / 0.71 | **0.48** / 0.45 | 0.45 / 0.41 |
| every contract, 1 131, side, month and step taken out | 0.38 / 0.37 | 0.28 / 0.29 | 0.26 / 0.27 |
| fine, filled over 44 ms after the send, 191 | 0.83 / 0.93 | 0.67 / 0.68 | 0.60 / 0.62 |
| difference on the fine step if `both` lots make nothing (model) | 0.60 | 0.73 | 1.02 |
| the same if they make half (model) | 0.28 | 0.30 | 0.34 |

- Every contract gives smaller errors on a smaller mean (+0.27 against +0.51): 0.39 to see with 0.28. The ratio is the same, and the live book trades the fine step. **Fine stays the test**, every contract stands beside it with the step taken out of the means.
- The 1 624 rows are 385 blows seen by four grids; the count of lots a grid is the honest one.

## 2. The rule's row
- **The test and the rule look at different lots.** Half of the fine lots are filled within 20 ms of the send and carry 161 of 205 R. What a cancel can still reach (over 44 ms) is 191 lots with **+40 R**: October +36, November -2, December +6. A «yes» of the test can come wholly from lots no cancel reaches.
- **40 ms is right as the one-way age** (Tokyo - Singapore 33 - 35 ms and a few ms of the exchange, my earlier record). The cancel's own flight is missing: 4 ms more. The choice hardly matters: 191 lots can be reached after 44 ms, 183 after 74.
- «Lots removed» is free of the future only if the moment is the FIRST ms at which Bybit has made half of the blow. The draft names no end of the window; `both` ends at the send, the rule must run on to the fill.
- Its noise: with 30 % of the late lots taken away 2.8 SE of the change is 34 R; they would have to make -0.59 R each to be seen. A bare plus is a coin's toss and cannot send the rule to the engine.

## 3. The owner's 90 %
Stored fine lots, no Bybit in it:

| the price went our way before the lot's end | share of all lots | a fair coin | needed to pay even | of the stopped lots | target there, at most, R of 208 |
|---|---|---|---|---|---|
| 0.2 % | 0.95 | 0.89 | 0.90 | 0.89 | 18 |
| 0.3 % | 0.94 | 0.84 | 0.86 | 0.86 | 35 |
| **0.5 %** | **0.90** | 0.76 | 0.78 | 0.79 | **61** |
| 1.0 % | 0.78 | 0.62 | 0.63 | 0.60 | 114 |
| 2.0 % | 0.51 | 0.45 | 0.46 | 0.29 | - |

- The stop stands 1.4 - 1.9 % away (quarters). Any third of `gap_known` whose distance is near 0.5 % shows 90 % by construction. The last column counts a touch as a fill, so it is a ceiling.
- Where Bybit moved as far as Binance its price already stands at or behind ours: «came back» is true in the first ms.
- A price of Bybit that is allowed to move comes to us as well as we to it; and «before our stop» without an end counts lots the rule had already closed: that is waiting.

## 4. The floor of 60 lots
At 60 of 406 the test tells 0.65 R apart, more than the 0.60 there would be if those lots made nothing. At 100 lots it tells 0.54 apart against 0.68. Lots alone are no floor either: 100 lots drawn at random by event come from 28 coins and 24 of the 27 blocks, by whole coins from 12 and 19.

## 5. What reads the future
1. `own` by the 60 s after the blow (above).
2. The clock taken off by the day's own median: it uses the events of the rest of the day, and it takes off a true lead of one exchange along with the clock. That was my own item 11 of PS-1502; right for the label `first`, wrong for the rule.
3. The borders of the thirds of `gap_known` come from all 79 days. Fine for a row, not for a rule; to be said.
4. `both` up to the send holds Bybit's last 40 ms. Said in the draft.

## Texts, word for word
1. **The one test**, added: «On the lots of contracts Bybit has: 406 a grid (critic's count). The test sees about 0.48 R a lot with a group of 30 % and 0.63 - 0.71 with 15 %; if the `both` lots make nothing the difference is 0.60 - 0.73. "They make half" (about 0.3 R) it does not see. Beside it, without a word: every contract, with the step class taken out of the means together with side and month; the fine lots filled over 44 ms after the send; the share of orders filled and the R an order by group.»
2. **Blind first**, the floor: «The test is read only with at least 100 lots a grid in the smaller group on the fine step, from at least 15 coins and 10 of the 27 blocks. Under that the numbers are shown with 2.8 SE and "not decidable".»
3. **The owner's 90 %**, `own`: «`own` here = the largest move of Bybit on the blow's side from `ref` up to the send, 40 ms old, under 2.5 %. PS-1513's window of 60 s after the blow is not used: every lot of this cell is over within it.»
4. **The rule's row**, whole: «At the first ms u, from `ref` on, at which Bybit's move is at least half of the blow known at the send, by Bybit's own time stamp without any correction by the day, the news is under way; the cancel stands at Binance at u + 44 ms (40 of the way, 4 of ours; 74 beside). An order not yet sent at u + 40 is not sent; an order filled before u + 44 stays; nothing is sent again for that blow; the freed deposit is given to later lots by the same rule. Printed: orders taken back or not sent, how many of them would have been filled, the R of those lots, the change of the $ on one 500 $ deposit with its band and 2.8 SE (about 34 R if 30 % of the late lots go), by month and side. The cancel reaches 191 of 406 lots with +40 of +205 R.»
5. **The owner's 90 %**, the way back: «Target = Bybit's price known at the send, less the standing difference, fixed at that ms. Counted only up to the lot's own end by the rule, never past it. Lots with that price under 0.1 % away on our side, or behind us, are a row of their own and not in the share. Beside every share stand, for the same lots: the distance (median, quartiles); the share of ALL fine lots of the base whose price went the same distance our way (0.95 at 0.2 %, 0.90 at 0.5 %, 0.78 at 1 %); the share that pays even, (stop + fees) / (stop + distance); МПП and МПУ. The words "win rate near 90 %" are used only if the share is above both by the band; else it is called "a near target".»
6. **Marks**, clocks: «The day's median is taken off for `first` only. `both`, `both_known`, `gap_known` and the rule use the raw time stamps; the median is printed by day beside them.»
7. **Where next**, whole: «Yes, and the change of the rule's row has its lower edge above zero: the rule goes to the engine as its own section. Yes without that: the mark matters, but for lots we cannot call back; the next question is what can be known before the send. The band holds zero: "not told apart" - nothing is built, and nothing is said against the thesis. The band lies under zero: the thesis is wrong for this entry. A page on the exit at Bybit's price only if the share stands above the base's share at the same distance; by the critic's count a target at 0.5 % takes at most 61 of 208 R with 90 % won.»
8. **Source**, files: «About 2 080 coin-hours from 10 minutes before `ref` to the end of the order or lot; the next hour's file only where that window reaches the last 5 s of an hour. The borders of the thirds are taken from the whole sample: a description, not a rule.»

Development: the lots within 20 ms of the send carry 161 of 205 R. What Bybit had done BEFORE the send (the first 40 ms-old look) is the only news that can touch them; print how many of them have half of Bybit's move already known then. If that is more than a handful, the filter before the send is worth its own page, more than the cancel.

## Not checked
- The true shares of `both`: groups were drawn at random, by event, coin-day and coin.
- Whether R differs by group in its spread; the errors take the spread of all lots.
- The age of Bybit's public feed at a robot beside Binance in a rush: the vendor's lag (99 % within 142 ms at a median of 84 - 119) is of another place.
- The target's R: a touch is taken for a fill, and the stored «МПП» of a stopped lot is taken as reached before the stop.

## Reproduce
srv `/data/tk1125/critic-recheck/`: `x1.py` (power, fill times), `x2.py` (shares by distance), `x3.py` (files, noise of the rule, near target), `x4.py` (60 and 100 lots); outputs `x1.txt` to `x4.txt`.
