# TK-1125 / H-549 step 2, verifier: the mark's wave as a trade

Branch `t3/tk1125-mark-fade-trade` @ 74cbabd61bd1f3078a9df533636ee3bbbd7ca0fd. Page PS-1565 (the file equals the registered text). 25.12.2026. $ are of a 500 $ deposit, named cell (stop 1 push, O1), open half, after fees.

**RETURN.** The lots are right to the last one; the price of the stops is not.
1. **The honest number of the named cell is +0.42 $ a lot [+0.16; +0.75]**, not +1.14 and not +0.70: 1 620 lots, +673 $ in 40 days, furthest fall -208 $. All 1 620 lots walked by my own reader through the vendor's raw books, in and out at the first book after our order arrives.
2. **The page's word stands:** above 0 with its band, p under 0.001. The size of it is about a third of what is told.
3. **«Use this as the lower reading» (+0.70) is wrong:** the first print of our side pays our whole size the price of the top of the book.
4. The six cells, the choice, the stairs and the sum with the live strategy all stand on the price that flatters. They need one rerun with the price of § 2.

- Scope vs owner words: «500 одна лимитка» - one order, walked whole. «таймер мне совсем не нравится» - the note says itself that the colour is in practice a clock. «если 5 стоп, тогда должна быть минимум 5 прибыль» - the limit stands at one risk after fees, checked on every lot. «поверхностные выводы ложно положителные ложноотрицательные не нужны. нужно прям исследование», «не забывай проверять себя в спеке на хуйню» - the size told is a false positive, the trade itself is not.
- Speed first: no engine run. The tape of every row 131 s, the raw books of 593 coin-hours about 10 min in four passes (longer than planned, the server was shared), the counts in seconds. For some minutes my jobs brought srv's load to 26 on 8 cores; I stopped one of them.

## 1. The lots, by an own reader
Own Rust, no code of `alpha` linked: marks, tape, the furthest print, the stop line, the limit, MACD 12/104/42 on 0.25 s bars, the order of events in one ms.

| | mine against `lots.tsv` |
|---|---|
| all six cells, 9 584 lots | stop line, limit, colour's ms, way out and its ms: **0 differ** |
| size from my book at the send, 1 620 | 0 off by over 0.1 % |
| way in, my levels less the reader's bands | mean -0.005 %, largest 0.10 % |
| way out at market, 987 | mean -0.004 %, largest 0.20 % |
| my walk of the same book, $ a lot | +1.11 against +1.14 |
| rows of rule 1 on the fine step | 1 949 against 1 948 (the label of one at the border) |

The engine's colour gate (1 235 of 1 235) is confirmed from the other side: my own MACD gives the same ms on every lot.

## 2. The stop's price
474 stops, against their own line, minus = worse. Raw books, our whole size.

| price | mean, % | 10 / 50 / 90 | better than the line |
|---|---|---|---|
| the book before the arrival (told) | **+0.52** | -0.03 / +0.25 / +1.27 | 409 |
| the same, levels the tape has already passed taken away | -0.09 | -0.74 / -0.03 / +0.31 | 188 |
| **the first book after the arrival** | **-0.18** | -0.74 / -0.07 / +0.25 | 167 |
| + 50 ms / + 100 ms | -0.18 / -0.18 | -0.86 / -0.07 / +0.33; -0.90 / -0.06 / +0.47 | 179 / 198 |
| the first print of our side | -0.02 | -0.42 / +0.02 / +0.39 | 260 |
| the mean of our size in prints of our side | -0.04 | -0.59 / -0.00 / +0.40 | 231 |

- **Why the told book is no price:** a message comes every 26 ms. The last one before our arrival is 12 ms old in the middle and does not hold the sweep that touched the line.
- **Why the first book after is the honest one:** it is the first that can hold the sweep, it is 14 ms late in the middle, and the books at + 50 and + 100 ms say the same (-0.18). The $ a lot, exits alone: +0.47 / +0.47 / +0.47.
- **Why the first print is kind:** it is the top of the book for somebody's small order; 368 $ at the middle of a sweep go deeper. In 26 ms our side printed our size or more at 349 of 474 stops, at the line or past it at 272; in 100 ms at 432 and 347.
- **The project already had this rule.** The same mistake was mended on 22 - 23.12 (PS-1488, `tk1125-verifier-2026-12-22-stale-book.md`, `line-check.md`): the price is cut at the tape's last print, the next book beside it. `through_tape` and `beyond_after` stand in `src/wickentry/book/walk.rs`; `looks/src/markevent/fade/trade.rs` calls the bare `price`.

**The whole named cell, 1 620 lots:**

| price | $ a lot [95 %, the wider] | in all | furthest fall | Oct / Nov / Dec | daily mean/SD |
|---|---|---|---|---|---|
| told, the book before | +1.14 [+0.95; +1.36] | +1 840 | -48 | 1 373 / 279 / 188 | 1.03 |
| told, first print | +0.70 [+0.45; +1.01] | +1 127 | -159 | 807 / 204 / 117 | 1.00 |
| out: levels passed gone | +0.56 [+0.32; +0.89] | +907 | -178 | 639 / 168 / 100 | 0.82 |
| out: first book after | +0.47 [+0.21; +0.83] | +768 | -215 | 522 / 155 / 92 | 0.67 |
| **in and out: first book after** | **+0.42 [+0.16; +0.75]** | **+673** | **-208** | **479 / 113 / 81** | **0.59** |
| in and out + 50 ms / + 100 ms (a slow exchange) | +0.35 [+0.12; +0.65] / +0.28 [+0.07; +0.57] | +560 / +448 | -206 / -160 | | 0.52 / 0.42 |
| the worse of the two books for each lot, both ways: a floor, it picks the noise too | +0.19 [-0.08; +0.55] | +303 | -286 | 175 / 72 / 56 | 0.22 |

- By way out, told against honest: stops -1 612 / -2 611 $, colour +391 / +365, limits +3 061 / +2 919. Nearly all of it is the stops.
- 201 lots lose over 5.5 $ with fees (told: 25), 21 over 10 $; the largest -25.3 $ (AGTUSDT 1792104357000). «5 $ at the stop» holds at the middle, not in a sweep.
- Without October: +0.43 [-0.03; +0.80] on 455 lots. Alone, November and December do not decide.
- We buy +0.52 [+0.24; +0.86], we sell +0.34 [-0.04; +0.86]. 49 of 69 coins are above 0, no coin holds more than 14 of 100 of the sum.

**The furthest fall:** 23.10 19:18 - 24.10 01:29 UTC, 156 lots, 94 of them losing: IRYSUSDT 98 lots -131 $, AGTUSDT -43, BIRBUSDT -34. By the first print it is the same stretch (160 lots, -159). In the told table 23.10 is the best day of all (+205 $); by the first print it is +29. One coin that runs on for hours is the danger of this trade, and the told price hid it.

## 3. The entry
- The book at + 350 ms is as old as at the stops, but it does not flatter: the first book after is -0.003 % for us at the mean (10 / 90 of 100: -0.14 / +0.10), the passed levels taken away -0.036. The first print of our side is even better than the book (+0.08).
- It costs 0.05 $ a lot, mostly because the limit moves with the entry: 66 lots change their way out.
- By the prints alone, own walk of every row: first print in and out +0.85, with 2 ticks +0.79, mean of our size +0.78 [+0.54; +1.10], as told (+0.78). The same kindness as in § 2.

## 4. The limit
633 lots, own count: one print beyond in that ms 102, less than our size in that ms 219 (as told), **less than our size beyond by the time the market order comes: 11**. If the missing part of those is worth nothing, the cell loses 0.02 $ a lot. A print strictly beyond the limit has gone through the whole queue at it. The limit is not where the plus is made up.

## 5. Hindsight
- The size, the furthest print and the stop line come from the state at + 346 ms: recounted on every lot, nothing later is used.
- Two rows in one second: the last name first or by a hash gives +0.85 / +0.84 against +0.85 (first print both ways).
- 99 rows with late news: a row beside, +1.17 without them; not taken out of the word, said openly.
- The loader refuses a closed day; my reader too. No day of the closed half was read here. The stored list of my first check holds rows of both halves; the closed ones were skipped at the reading.

## 6. The rest of the page
- **Six cells.** My sums equal the told ones. With the exit never better than the tape's last print (every cell, stored tables): 1/2 O1 +0.47 [+0.21; +0.84], 1/2 O2 +0.62 [+0.26; +1.05], 1 O1 +0.58 [+0.34; +0.91], 1 O2 +0.66 [+0.40; +0.97], 2 O1 +0.53 [+0.34; +0.75], 2 O2 +0.51 [+0.33; +0.74]. All six stay above 0. The daily mean/SD is 0.85 for the named one and 0.91 for 2 pushes O1: the choice has to be made again, the paired band is not counted.
- **The quiet seconds hold, and against harder ones too.** Own marks, own matching: +0.724 for the wave, -0.327 for the five, +1.051 [+0.80; +1.36], as told. The told twins are 55 of 100 from coins with a coarse step and have a smaller push (0.55 against 0.79). Fine step alone: +1.21 [+0.96; +1.52]. With the push matched: +1.12 [+0.86; +1.46]. Only from coins with a 1 % row within 10 min, the push matched: +1.06 [+0.80; +1.41]. **The mark's row is needed**; this is the strongest part of the page.
- **Beside the live strategy:** the live side is the stored `net_usd`, priced by the print with 2 ticks of slip; the wave is priced by the stale book. Two rulers in one sum: +2 992 and the ratio 1.02 against 0.83 cannot be used. Honest sum: not counted.
- **The stairs** are by the stale book from step (d) on. Steps (a) - (c) have no stop in them; (b) +2.19 $ is +0.44 %, what I got on the step before (+0.436).

## 7. Code, tests, gate
- GC and Quality are green on this head. The merge with origin/master 3807e3b51 is clean by text; the merged tree is built by `land.sh`.
- The tests cover the clock, the ties, the limit, the end of a block, the refusal of a closed day. **No test holds the price of a stop against the tape**: a stop filled better than the last print would have failed it.

## 8. What to mend
1. `trade.rs`, `by_book`: the way out and the way in take the first book after the moment, our whole size; the book before with the passed levels taken away (`through_tape`) beside it. The old column may stay as a row named «the book before, too good».
2. A test: a sweep passes the line, the book before is stale, the price must not be better than the tape's last print.
3. An amendment to PS-1565 before the rerun: which price carries the word and why (this record, PS-1488); the six cells, Holm, the paired choice, the stairs, live first by that price.
4. The note's Result and card item 43: «+0.42 $ a lot [+0.16; +0.75], +673 $ in 40 days, furthest fall -208 $; expected at most +0.33». «+1.14» goes to a row; «use this as the lower reading» goes out.
5. The note, a line on the fall: «23.10 19:18 - 24.10 01:29 UTC, IRYSUSDT 98 lots».
6. The note, quiet seconds: the three harder controls of § 6.
7. `mark-study.md` § 6: a row for this step (6 cells, about 25 rows beside), and row 3 of its § 4.

## 9. What to try next
- The plus is there at an honest price, and the loss sits in one place: a coin that keeps running. A pause for a coin after two or three stops in a row, seen before the entry, is the first thing to ask (a page of its own, it was seen here).
- 2 pushes O1 falls least (-102 $ against -173 by the tape's cut) for nearly the same $ a lot.
- The stop's own cost, 0.18 % past the line: a smaller lot in a sweep, or a stop resting at the exchange, would show how much of it is ours.

## 10. Not checked
- The other five cells on the first book after (only by the tape's cut); the paired choice and the stairs by an honest price.
- Our own order's effect; others with the same stop in the same ms; an exchange slower than 100 ms.
- The plain clock against the colour by an honest price; the rest of the coins (+0.49 told, the same flattery).
- When the way out changes with the entry (66 lots), its price is the first print: a little kind. The list of lots was held as told.
- Deviations: vendor files of 593 coin-hours fetched into memory with the project's key through the unit's environment file, by a Python script that only fetched and unpacked; every count is Rust, built with `rustc` on srv. Scratch in `/dev/shm`, removed.
