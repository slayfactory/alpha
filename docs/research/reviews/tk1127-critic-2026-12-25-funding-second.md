# TK-1127 critic, 25.12: H-577, a buy order past the size of a funding stamp's fall - the page before its run

**Verdict: FIX, eleven texts, then it may run.** The open half's figures are repeated to the fill (299 of 299, same ms, both exits). The event is real and the fill is told fairly. Three things are wrong on the page: the cancel (a third of its fills come after the crowd and lose), the stop (one rate costs little and stands nearer to the owner's rule), and the shut sample (2025 is nine tenths of it, its way back was read by TK-976, and it was a slower crowd).

**The one trade I would run:** buy at 1.25 rates, cancel at **T + 0.5 s**, out by market 10 s after the fill, stop **1 rate**. Its word comes from the shut half of 2026; 2025 gets a word of its own.

Read: `funding-second-draft.md`, `funding-second.md` and tables, `looks/src/fundsec/` @ dbdfc221f; TK-976 card, tables and its critic's record. Own count: `kb/task/TK-1127/funding-second-critic/fc.rs`, output `fc.txt`: 701 coin-stamps of the open half with a predicted rate of - 0.3 % and lower, prints with the aggressor's side. No price after a stamp of the shut half, none of 2025.

Scope vs owner words: «со стопом» - kept, and now at one rate; «минимум 5 прибыль» on a stop of 5 - not met: the mean win is 0.7 of the stop, the page must say so; «ближе к ее концу» - the order past the rate is that, and the end is a moment (T + 0.16 - 0.4 s), not five seconds.
Speed first: one pass of 20 s over stored tape; the shut half of 2026 needs no download, so its word can be had today.
Drop basis: 3 conditions (rate, cancel, stop), 1 checked as a detector (the ms of the fill), 0 only label, 0 rejects: nothing is closed here.
False positive: about 75 of the 207 fills of the named trade lose (36 of 100); the deepest quarter of the page's fills makes - 0.16 % without a stop.
False negative: 494 of 701 stamps never come past 1.25 rates by T + 0.5 s, and 31 were touched to the step within 5 s and not passed (+ 0.18 %, left out by the model).

Everything named here is one more look at the open half. The named trade is a pick too (see 2).

## 1. The fill

- **The worst case is inside.** Every print beyond the price is a fill, and a resting buy is filled at its own price. By how far the price went on within 1 s, quarters of the 299 fills (10 s, no stop): + 0.30, + 0.16, + 0.18, **- 0.16 %** (- 0.33 with the stop of 2 rates).
- **The gain is not the bounce.** The seller's side of the tape against our price: 0.00 % at 50 - 100 ms, + 0.08 at 1 s, + 0.11 at 5 s, **+ 0.17 at 10 s**, + 0.13 at 30 s, + 0.09 at 60 s. The gap between the last buyer's and the last seller's print is 0.06 % (median), before T and at the exit.
- **The exit price** is a buyer's print in 95 of 299 cases (no print in the 20 ms, the last one was a purchase). Never above the last seller's print: + 0.072 instead of + 0.099; the first seller's print after the arrival: + 0.124. The page's figure stands between.
- What cannot be seen: the book. 3 of the 299 fills have a stored book hour. Nor how late the exchange answers in the crowd's ms. A later flight of our news and exits does not hurt: 20 / 50 / 200 ms give + 0.18 / + 0.19 / + 0.21 against + 0.17 (named trade).

## 2. The choice

**Fills by their ms after T (k 1.25, 10 s, no stop):**

| ms | 0 - 100 | 100 - 200 | 200 - 500 | 500 - 1 000 | 1 - 2 s | 2 - 5 s | 5 - 10 s |
|---|---|---|---|---|---|---|---|
| fills | 6 | 12 | 186 | 34 | 25 | 36 | 40 |
| mean % | - 0.12 | + 0.41 | + 0.22 | - 0.09 | - 0.17 | - 0.07 | - 0.37 |

That is a mechanism: the crowd comes at one moment (section 7), 94 of 100 half-rate falls are over by T + 0.5 s. What fills later is an ordinary fall. The page's 92 fills after T + 0.5 s make - 0.098 % (stop 2 rates), - 9 of its + 29.5 %.

| k 1.25, out 10 s, page's exit | fills | mean % | by day, 95 % | won | mean win / loss | stopped | Oct / Nov / Dec |
|---|---|---|---|---|---|---|---|
| page: cancel 5 s, stop 2 | 299 | + 0.099 | + 0.019 .. + 0.186 | 62 | + 0.51 / - 0.56 | 6 | + 0.18 / + 0.07 / + 0.03 |
| cancel 0.5 s, stop 2 | 207 | + 0.186 | + 0.082 .. + 0.278 | 68 | + 0.54 / - 0.55 | 6 | + 0.21 / + 0.14 / + 0.20 |
| **cancel 0.5 s, stop 1** | 207 | **+ 0.164** | + 0.061 .. + 0.252 | 64 | + 0.55 / - 0.52 | 18 | **+ 0.13 / + 0.15 / + 0.21** |
| cancel 0.5 s, no stop | 207 | + 0.234 | + 0.112 .. + 0.340 | 69 | + 0.56 / - 0.49 | 0 | + 0.34 / + 0.13 / + 0.21 |

- **Why the stop of 1 rate:** in dollars at 5 $ of risk it beats the stop of 2 (115 $ a month against 95, fall 16 against 14), costs 0.02 % a fill, and halves the distance to the owner's rule. A stop of half a rate is too near (+ 0.035 at a cancel of 1 s).
- **Why not k 1.5:** better a fill (+ 0.22 against + 0.14, a stop of 1 rate, cancel at 0.5 s, the stricter exit), but 95 fills; it stays beside. k 1 pays nothing (- 0.01 .. + 0.05).
- Out at 7 - 45 s is one level (+ 0.15 .. + 0.18 at a cancel of 1 s, no stop), 1 - 3 s is too early. 10 s is no peak.
- **How much the pick is worth:** the best of 240 cells on seven random blocks makes + 0.213 there and **+ 0.130 [- 0.04; + 0.24]** on the other seven; above zero in 94 of 100 draws. So expect about 0.6 of what is seen: about + 0.10 for the named trade.
- By rate: 0.3 - 0.5 % + 0.06 (75 fills), 0.5 - 1 % + 0.22 (86), over 1 % + 0.24 (46).

**In the owner's measure:** won 64 of 100, mean win + 0.55 %, mean loss - 0.52 %, furthest for 0.65, furthest against 0.37 (means); the stop is one rate, on average 0.75 %. So one to 0.7, under his one to one. It pays by the share won, not by the ratio.

## 3. The bar

- By day or by stamp is the same here: the error of the mean is 0.043 against 0.042 (page's trade), so days do not widen it. Still write the band by day.
- **October's two thirds are the late fills and the missing stop.** With the cancel at 0.5 s and one rate the months are level (table above).
- **The pooled read is not fair.** Nine tenths is 2025, and 2025 was another crowd. From TK-976's own table of exits (rates of 1 % and more, `tk976-fable-2026-12-10.md` § 3), the part of the rate already given back (model: the rate is taken as the exit at T + 4 ms plus fees):

| after T | 100 ms | 300 ms | 1 s | 16 s |
|---|---|---|---|---|
| 2025 | 0.2 | 0.36 | **0.53** | 0.94 |
| 12.12.2025 - 7.12.2026 | 0.1 | 0.5 | 0.72 | 0.92 |
| open half (my count) | 0.10 | - | **0.90** | 0.89 |

  In 2025 half of the fall was still to come after the first second. An order at 1.25 rates is then filled late or not at all, and 10 s after the fill stand inside a way that still goes down. My expectation: few early fills in 2025 and little or no pay, whatever the event does today. (A mean of all stamps; single ones may overshoot.)
- If 2025 pays and the shut half of 2026 does not: «it paid, it is not seen now», and no order. If 2026 pays and 2025 does not: «it pays now, a crowd of this autumn», and the next step is new days, not size.
- 2 159 of the 4 765 stamps of 2025 are in its fourth quarter, the nearest part.
- The page is silent on January - September 2026 (about 6 600 stamps of 0.3 % and more, both signs, by the rate before; TK-976's table). It is nearer to today than 2025. If it is shut by a rule, name the rule.

## 4. The input

- PRED: causal. 100 of 100 same sign; 0.989 - 1.011 of the paid rate at 0.3 % and more.
- **Caps of today on 2025: a misplacement, not a gain by foresight.** For 3 067 of the 4 765 stamps the coin's row in `fundingInfo` was changed after the stamp, 219 have no row. Where the cap then was wider, PRED is cut too small and the order lies too near the price: a fill that loses.
- **Survivors.** 2025 is taken from the coins listed today. At least 30 contracts were taken off in 2025 (H-575's list), and their last weeks are where rates run away. A buy is hurt by leaving them out of the count. The public bucket still holds their minute files (H-575); the trade files are to be checked.
- Open half: 341 of 2 559 coin-stamps are absent (100 coins not in the store); 762 were paid at - 0.3 % and lower, 701 with such a PRED were read. Said on the page's note, not on the page.

## 5. What is seen already

**Neither part is «days nobody here has looked at».** TK-976 read prices after the same stamps:
- 2025, rates of 0.5 % and more: exits of a long by a stop and by the clock, T + 4 ms .. T + 16 s. That is the way of the price through the very seconds of this trade, as a mean.
- 12.12.2025 - 7.12.2026, rates of 0.3 % and more: the way at + 1, + 5, + 16, + 300 s. The shut blocks of 2026 up to 7 December are inside. «T + 1 s → T + 5 min + 25 bps» is for the payer: the price goes on **down**, not back.

No order past the rate was ever filled there, so the question is unread; the way is not. The hint for 2025 is against the page.

## 6. The funding rule

True: at a negative rate the long receives, so any booking between T and the exit only adds, also when he sells inside the 15 seconds. Two conditions to write: the sale is reduce-only, and the stop and the timed exit cannot both fill - a short left over inside the 15 seconds pays the rate. The same holds mirrored for the sale at a positive rate.

## 7. One ms or not

**The rough look is right for the main fall, the note for the first twitch.** The note's threshold (a quarter of the rate, all rates from 0.1 %) catches early single sales. The first print half a rate down, buys:

| | coins (stamps of 3 and more) | densest 10 ms hold | the same with the times mixed over the stamps |
|---|---|---|---|
| the note's way | 1 532 (277) | 0.31 | 0.27, at most 0.28 |
| half a rate, 0.3 % and more | 314 (86) | 0.53 | 0.36, at most 0.39 |
| **half a rate, 0.5 % and more** | 141 (39) | **0.60** | 0.38, at most 0.41 |

- The common moment is 160 - 400 ms after T and moves from stamp to stamp: 24.10 12:00 181 - 202 ms (seven of seven coins), 13.10 00:00 159 - 164 (four of four), 20.11 04:00 291 - 299 (three of four). The medians of the nine blocks with five stamps and more, in time order: 91, 299, 181, 313, 315, 291, 225, 326, 322 ms.
- Between T and that moment the price gives only 0.1 - 0.2 of the rate; within it, about 0.65.
- So a late coin inside the same crowd cannot be caught (10 ms), but the 150 - 300 ms before it are empty. See the first development way.

## Ready texts

1. Title and first lines → «on a shut half of this autumn and, apart, on 2025. **Seen before:** TK-976 read the mean way of the price after the same stamps (2025: 4 ms - 16 s; 12.12.2025 - 7.12.2026: 1 - 300 s). No order past the rate was filled there.»
2. Fill → «only by a print below the price, after it is in the book, up to **T + 0.5 s** + 4 ms. Reason: the crowd comes at one moment 0.16 - 0.4 s after T; on the open half the 92 fills after T + 0.5 s made - 0.10 %.»
3. Stop → «**1 x |PRED|** under the entry, our own process, armed 4 ms after the fill.» Exit → «reduce-only; the stop and the timed exit are one order, never two.»
4. The ratio → «Open half: won 64 of 100, mean win + 0.55 %, mean loss - 0.52 %, stop 0.75 % on average, 18 of 100 stopped. One to 0.7: under the owner's one to one. It pays by the share won.»
5. The shut sample → «Two reads, two words. **A (main):** the shut half of 1 October - 18 December 2026, about 800 coin-stamps, about 215 fills (model). **B:** 2025, by quarter, about 4 800 coin-stamps. B never changes A's word. Expected for B, written before: few fills by T + 0.5 s and no pay, for in 2025 only half of the rate was given back in the first second (0.9 now).»
6. The bar → «The word for each: mean + 0.050 % a fill or more after fees; the 95 % band, **days** drawn whole, above zero; above zero without the best day. A pays, B not: «pays now», next step new days. B pays, A not: «paid, not seen now», no order. Neither: «does not pay».»
7. Power → «A: error 0.05 % on about 215 fills. At a true + 0.16 % passed in about 9 of 10, at + 0.10 % (the open half's figure cut by the pick) in about half, at zero in 1 of 40. A miss of A is weak evidence and is said so.»
8. Caps → «No cap of today is laid on 2025 (3 067 of 4 765 stamps have a row changed since). PRED is left uncut; stamps where it differs from the paid rate by more than 10 % are counted and shown apart, and the word is also given without them.»
9. Universe → «Contracts listed on the day, those taken off since included: the list from the public bucket, not from `fundingInfo`; the 2025 names of H-575 (`futures-delist-critic/pairs.tsv`) must all be found in it or named as missing.»
10. Printed beside, added → «the page's first form (cancel 5 s, stop 2 rates); no stop; k 1.5; rates 0.3 - 0.5 % apart; period of 1 / 4 / 8 hours; the fills by ms after T; the exit never above the last seller's print and at the first seller's print (open half + 0.143 / + 0.206 around + 0.164).»
11. `funding-second.md` § 4, first line → «The first twitch has no common ms (a quarter of the rate: 0.31 of the coins in the densest 10 ms, 0.27 by chance). **The main fall has one:** half a rate down, rates of 0.5 % and more, 0.60 against 0.38 by chance, 160 - 400 ms after T, another ms at each stamp.» And in § 5 → «Between T and that moment the price has given 0.1 - 0.2 of the rate.»

## Not checked

- The book, and the exchange's answer time in the crowd's ms.
- How many stamps of 2025 paid beyond today's cap (only that the rows changed).
- Positive rates (22 fills on the open half).
- Whether the named trade's stop works as an order at the exchange; it is counted as our own process.

## Development

1. **The bigger prize is the sale between T and the crowd, and one fact decides it: is a position opened after T charged.** The note's own count, sent at T + 4 ms, rates of 0.3 % and more, both signs: 741 entries, + 0.47 % uncharged, - 0.26 % charged. At 500 $ each that is about + 1 300 or - 730 $ a month (model), against 115 $ for this page's trade. My guess, not measured: the common ms is when the payment reaches the accounts and the holders leave on it. Then a sale before it is charged and there is no prize; and TK-976's exits at T + 4 .. 100 ms are not paid either.
2. **The cheapest test.** First for nothing: the income rows of any Binance futures account of ours that ever held a position over a stamp carry the ms of the payment; put them beside the common ms of that stamp. Then, with the owner's word, three stamps with the smallest position (about 6 $), sold at T + 20 ms and closed at T + 2 s: charged or not. Cents of risk.
3. **What works here:** the order past the rate, taken only from the crowd. If A pays: rates of 0.5 % and more (+ 0.22 / + 0.24) and k 1.5 are the next two rows, on new days.
4. **The crowd's ms as a clock.** Cancel by the event, not by the clock: other coins of the stamp show the moment. A line of the next page, not of this one.
