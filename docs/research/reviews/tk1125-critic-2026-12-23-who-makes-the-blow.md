# TK-1125 critic: PS-1496, who makes the blow, before the run (23.12.2026)

Object: PS-1496 (registered 00:21, H-490). My reader and rows: `/data/tk1125/critic-high/` on srv (Rust over the tick store and the liquidation rows; ranks of the marks by small scripts). 1 Oct – 18 Dec 2026, seen days, LYNUSDT out.
**No mark was joined to the result of a trade**, but for the liquidations of question 5, as asked. Marks were counted on 3 316 blows of 5 % and more that had a bounce; books on the entries of the site book, from the store only (network switched off).

**Verdict: FIX, 9 edits (§ 6).** The question is good and cheap on the tape. October cannot answer it for any of the 16 tests, three of the eight marks are not what their name says, two pairs are one mark each. The look on liquidations is counted right, but it is the best of many windows.

Scope vs owner words: «возможно это работает алгос и нужно что то поискать в стакане» - tape and book are both kept; «сначала мвп собирай на неделю или 2 или 3 или месяц» - the small version is two tape marks on all days, not all eight on one month.
Speed first: 3 316 blows with an hour of tape each in a few minutes on 2 cores; 260 events with 60 342 liquidation rows in seconds; no engine run, no download, no lock.
Drop basis: 4 conditions, 4 checked as detectors, 0 only label (`orders` from the first moving print, `clock` in 50 ms, `twins` without the coin's hour, the book at T).
False positive: the liquidation look: +2.92 $ a trade [−0.03..5.04]; 1 515 other windows with as many events give +1.17 $ at the median; 199 of its 222 $ come from 3 coins.
False negative: October's rule lets a true difference of 0.5 R pass in 26 % of draws, so three real marks of four would be thrown away.

## 1. The eight marks
Rank correlation with the size of the blow (max1s) and with the price step in percent:

| mark | known at T | size | step | what it is |
|---|---|---|---|---|
| `one` | yes, once «distance» = `ref_price` to E | −0.02 | +0.27 | its own mark. A blow by one order is rare: 90 % of the way in one millisecond in **6 %** of blows, median 31 % |
| `orders` | yes, but from the wrong start | +0.34 | −0.17 | «From the first moving print» is where 5 % is already reached: 4 of the 29 milliseconds, 37 % of the money. From `ref_price` on: size −0.06, and −0.72 with `one`, so the same mark twice |
| `clock` | yes | −0.11 | −0.06 | zero in 53 % of blows: no thirds can be cut |
| `twins` | yes | −0.04 | **−0.59** | +0.66 with the number of prints: the busy coin with a fine step. The words «against the coin's hour» leave ratio or difference open |
| `empty` | yes | +0.02 | −0.09 | 0.69 with `pulled`: one mark. All ten minutes are in the store for 66 % of the entries |
| `pulled` | yes | +0.02 | −0.07 | median 0.98: as a rule nothing is taken away |
| `wall` | half | not measured | not measured | its cousin, the depth beyond E: +0.35 with size, −0.28 with step, 0.85 with the depth of the coin |
| `refill` | half | −0.19 | +0.19 | see below |

- **None is the size under another name**, `orders` as written comes nearest.
- **The book at T is often the book before the blow.** The send comes 11 ms after the first moving print (median), the vendor's book is 14 ms old. In **48 %** of the entries its stamp lies before the first moving print, in 63 % before the print of E. There `refill` is close to 1 by construction and `wall` is the old wall.
- «Hours already in the book store» does not mean the moment is there: the store keeps windows of an hour. Of 1 963 moments asked for, 1 366 could be answered; at the send 71 % of the entries.

## 2. Power
Noise of a third against a third, thirds drawn by chance from the stored entries (exit P, real price):

| set | trades a side (rises / falls) | 2.8 SE, R | passes October's rule by chance | a true 0.5 R passes |
|---|---|---|---|---|
| engine's list, October | 72 / 87 | **1.43 / 1.42** | 10 % a test, 1.6 of 16 | 26 % |
| engine's list, all days | 171 / 158 | 0.78 / 0.92 | 7 – 10 % | 51 / 45 % |
| 538 coins, all days (one grid, model) | 500 / 518 | **0.52** | – | 76 % for one test alone |

- By the protocol's own line («above 0.8 R not decidable») all 16 words of October are fixed before the run. What it would pass on is mostly chance.
- One coin gives 29 % of the October rises, 11 coins all of them.
- **What a small version can do:** the tape marks need no book and the first order is run on 538 coins anyway (`wx=1`). All days cost the same minutes as October. The book marks can only be described now, not judged.

## 3. `clock` and `twins`: the level of chance
- **`clock` is answered: no 50 ms timer.** Money in the first 50 ms of a second 5.5 %, first moving prints there 5.3 % (chance 5, error 0.4).
- Something slower is there. 54.3 % of the blows start in the first half of a second (chance 50, error 0.9), 393 of 3 316 in its first tenth (expected 332); in the first 2 s of a quarter hour 19 against 7.4. It is an excess of a few percent: a fact about the market, not a filter.
- **`twins` has no fixed chance level.** The share is 0.14 in the coin's own hour, 0.22 in the minute before the blow, 0.26 with the blow inside. It grows with the number of prints. Over the mean of the coin's 60 single minutes: step +0.21, prints −0.16, size +0.07. That form is usable.

## 4. What is answered already
| here | there | what stays new |
|---|---|---|
| `pulled` | hypothesis bank § 7.2: depth on our side within 1 % is 0.99 – 1.02 of a second earlier; 15 marks, 0.43 – 0.57 (0.50 = no sign) | 60 s instead of 1 – 5 s |
| `empty` | bank § 9 and H-478: little depth within 1 %, +424 [−96..1 193] and +202 $, «mostly the mark of a small coin» | measured against the coin itself |
| `wall` | L-1083: the wall tells the way to −3 %, not hold or sell; its F5 is no sign in $ | the moment of the send, and use for the SIZE, as L-1083 says |
| `clock` | bank § 9: first three minutes of a quarter hour | the millisecond, answered in § 3 |
| `one`, `orders`, `twins`, `refill` | nothing | all of it |

PS-1474 read **14** marks, not 17, on touches of −1 % inside a trade, not at the entry. Its result was «none tells», with the wall as a side find; «no rule» alone drops that.

## 5. The look on liquidations, counted again
**The told numbers are right for their window** (trade time from 1.5 s before to 0.25 s after our arrival): 60 with +3.70 $, 200 without +0.79 $.

| | with | without | difference | 2.8 SE |
|---|---|---|---|---|
| all | 60, +3.70 | 200, +0.79 | **+2.92 [−0.03..5.04]** | 3.65 |
| rises | 30, +2.97 | 98, +0.40 | +2.57 [−0.38..6.10] | 4.48 |
| falls | 30, +4.43 | 102, +1.16 | +3.27 [−1.60..7.39] | 6.50 |
| wild rises / wild falls | 17, +2.69 / 23, +3.16 | 18, −2.36 / 14, −2.36 | +5.05 [1.31..7.99] / +5.52 [0.76..9.71] | 4.69 / 6.34 |
| ordinary rises / falls | 9, +6.08 / 6, +11.14 | 55, +0.36 / 76, +2.16 | +5.72 / +8.98, both bands across 0 | 9.8 / 17.6 |
| strong, both sides | 5, −3.57 | 37, +1.33 | against | – |
| inside side and class | | | +4.64 [0.68..7.35] | – |

- **More than the class? For this window yes:** the class does not make it, the wild trades split by it. It is the only cut with more than five events a side whose band is off zero, and it is one of many.
- **But the window makes the number.** 1 515 other windows around the same moments that hold 55 – 65 events give +1.17 $ at the median, +0.58 to +1.76 for the middle eighty of a hundred, +2.55 at most; the told window gives +2.55 in the same money (sum of the grids / 4). From `ref_price` to the send: +1.36 [−2.17..4.13]; to the fill: +0.15 [−1.82..1.74].
- **Three coins:** IRYSUSDT 92, AINUSDT 66, AGTUSDT 41 of the 222 $. 5 of the 60 events have their liquidation only after the send.
- **Known in time it says nothing:** rows come 1.1 s after the trade (median). Liquidations received by the send in the last minute: 151 against 109 events, +0.39 [−1.29..2.26].
- **What to tell him:** the numbers stand, the sentence shrinks. «With a liquidation in the blow a trade made about 1 $ more by most ways of counting, 3 $ by the one I named; chance is not excluded, three coins carry it, and it is known a second too late for the entry.»

## 6. Edits, exact text
1. **Object, first step** → "The tape marks are read at once on all days and all 538 coins, on the filled orders of `wx=1` of the run of PS-1495. No October stage, no borders carried over. The book marks get a description only (edit 7); a result is read for them only when the books of the 538 coins are there, by an own amendment."
2. `one` → "= the largest advance of the running extreme inside one millisecond, over the way from `ref_price` (the last print one second before the first moving print) to E."
3. `orders` → "a row, no test: milliseconds with prints of the blow's side from `ref_price` to E (rank correlation with `one` −0.72)."
4. `clock` → "a row, no test: first moving prints by tenth of a second, in the first half of a second, in the first 2 s of a minute and of a quarter hour, against chance. The critic's count: 5.3 % in the first 50 ms (chance 5), 54.3 % in the first half (chance 50)."
5. `twins` → "= share of the prints of the blow's side in the 60 s ending one second before the first moving print whose quantity stands three times or more in that minute, divided by the mean of the same share over the 60 single minutes before it (minutes with 10 prints or more). Under 10 prints = unknown, counted."
6. **Tests** → "Two marks, `one` and `twins`, two sides: 4 tests, Holm, top third less bottom third in mean R, bootstrap by coin-day. Expected 2.8 SE 0.52 R; to be seen in four draws of five after Holm a mark needs about 0.6 R. Without the word: «less than <2.8 SE> is not excluded». «Seen» also needs the same sign in October and in November - December, and without the best coin. The coin's price step and the number of prints stand beside each mark; a mark that loses its sign inside halves of the step is called a mark of the coin."
7. **Book marks** → "`empty` and `pulled` are one mark (0.69): `pulled` stays, `empty` is a row. `wall` and `refill` only where the book's stamp is later than the print of E and at least 4 ms before T (our receipt); the others are «old book», counted (63 % of the entries by the critic). `wall` = the largest level beyond E within a quarter of the blow over the median depth of the same width in the hour's books of the coin, not over the $ of the blow. Printed: medians by size bin, class and `wave`, share unknown. No R."
8. **What is known** → "PS-1474 / L-1083: 14 marks at the touch of −1 %, none tells in $; the wall behind the price tells how far, not where to. Bank § 7.2 and § 9: the book of the last second shows no pulled offers, thin books are mostly small coins. PS-1493's look: a liquidation between 1.5 s before and 0.25 s after our arrival goes with +3.70 $ (60) against +0.79 $ (200), difference +2.92 [−0.03..5.04]; other windows give about +1.2; three coins carry 199 of 222 $; received by the send: +0.39 [−1.29..2.26]."
9. **Where next** → add: "The liquidation trace for the exit needs one window fixed before the count: trade time from `ref_price` to the fill plus 1 s, used only from its receipt on, wild and other trades apart."

## Development
- **A blow is not one order.** 29 milliseconds with prints at the median, one of them makes 31 % of the way. The picture «one order into an empty book» fits 6 % of the blows. The better question: does the largest millisecond come first (a hit that others follow) or last (a chain that ends in a stop run)? One more tape mark, free of size, known at T.
- **Liquidations split the wild trades** (+2.7 and +3.2 $ with, −2.4 and −2.4 without, 72 trades). It arrives while the trade is open (half of them last over 6 s). As a mark for the exit it is the best lead of this page; it needs its window fixed first and other days than these.
- **The first half of a second** holds 54 % of the starts: something runs by the clock. By coin and hour it may be one robot on a few coins; a count, no trade.
