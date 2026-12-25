# TK-1125 / H-549 step 2, verifier: the mark's wave as a trade

Branch `t3/tk1125-mark-fade-trade` @ 74cbabd61bd1f3078a9df533636ee3bbbd7ca0fd. Page PS-1565 (the file equals the registered text). 25.12.2026. $ are of a 500 $ deposit, named cell (stop 1 push, O1), open half, after fees.

**The rerun by PS-1567 @ 3765a8b19780a1b9977b0794be6048796d1569b2: LAND, § 11.** What follows up to § 10 is the first check.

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
- When the way out changes with the entry (66 lots), its price is the first print: a little kind (counted in § 11: 42 $ at + 50 ms, 31 $ at + 100 ms; the + 50 / + 100 ms rows with a late entry are replaced there). The list of lots was held as told.
- Deviations: vendor files of 593 coin-hours fetched into memory with the project's key through the unit's environment file, by a Python script that only fetched and unpacked; every count is Rust, built with `rustc` on srv. Scratch in `/dev/shm`, removed.

## 11. The rerun

Branch @ 3765a8b19780a1b9977b0794be6048796d1569b2, amendment PS-1567: every market order by the first book after its arrival. **LAND.** The number stands on my own second reading: all 1 949 rows, six cells, own size, own stop line and limit, own way out, the vendor's raw books level by level (601 coin-hours), prints from the tick store.

**The one sentence for the owner:** on the 40 open days the wave made +133 % of the deposit (+667 $, +0.41 $ a lot [+0.15; +0.76]) with a furthest fall of -43 % (-214 $), at most 0.8 of that is to be expected on new days, and with our orders 100 ms slower it is +52 % with a fall of -48 %, no longer above zero.

- Scope vs owner words: «500 одна лимитка» - one order of the whole size, walked level by level, one deposit. «высокий стоп это попытка взлома системы» - the wider stop (2 pushes) is told below as a direction, the choice is not moved. «поверхностные выводы ложно положителные ложноотрицательные не нужны» - every gap between the two readers is given its cause in $.
- Speed first: no engine run. Own rows 137 s, prints of the rows 13 s, the raw books 20 min in 18 passes of about 70 s at three threads (after a first try of 3 min, thrown away, § 11.7), the counts in seconds.

### 11.1 Six cells by one price
First book after the arrival, in and out. Bands: the wider of coin-days and 3-day blocks.

| cell | told, $ a lot | mine, $ a lot | mine, $ / fall | Holm, mine | mine at + 100 ms |
|---|---|---|---|---|---|
| 1/2 push O1 | +0.26 [-0.02; +0.62] | +0.23 [-0.04; +0.61] | +387 / -252 | no | -0.12 [-0.34; +0.21] |
| 1/2 push O2 | +0.35 [-0.01; +0.78] | +0.31 [-0.04; +0.73] | +509 / -301 | no | +0.01 [-0.32; +0.40] |
| **1 push O1** | +0.45 [+0.19; +0.78] | **+0.41 [+0.15; +0.76]** | **+667 / -214** | yes | +0.16 [-0.06; +0.46] |
| 1 push O2 | +0.49 [+0.22; +0.80] | +0.46 [+0.17; +0.78] | +722 / -211 | yes | +0.24 [-0.04; +0.55] |
| 2 pushes O1 | +0.44 [+0.24; +0.66] | +0.44 [+0.25; +0.66] | +668 / -114 | yes | **+0.31 [+0.12; +0.54]** |
| 2 pushes O2 | +0.43 [+0.23; +0.65] | +0.41 [+0.22; +0.63] | +621 / -116 | yes | +0.31 [+0.11; +0.54] |

- Every yes and every no is the same. The told sums are above mine by 11 to 65 $: the reader spreads the $ of a band evenly, I take the levels.
- In the named cell, on the 1 619 lots both of us have, the 58 $ are: 9 lots with another way out -42 $, 181 lots with the same way in another ms +8, the other 1 429 lots -24. The limit moves by 0.03 % and a few lots miss it: this is how fine the trade is.
- The note's «a level walk reads about +0.41 (a model)» is now measured: +0.41.
- **The paired choice** (daily mean over SD, as the page asks): 1 push O2 -0.07 [-0.24; +0.13], 2 pushes O2 +0.05 [-0.26; +0.36], **2 pushes O1 +0.21 [-0.00; +0.42]**. The named cell stays by the rule, but by a hair: told [-0.03; +0.29].

### 11.2 The 61 - 75 $ at + 50 / + 100 ms
His reading is the right one; mine was kind in two ways. In $ of the named cell, the limit moved with the entry:

| | + 50 ms | + 100 ms |
|---|---|---|
| my first count (rebuilt now) | +560 (+554) | +448 (+442) |
| lots that left another way were paid by the first print; now by their book | -42 | -31 |
| I took the last book known at that moment; an order that arrives then meets the next one | -62 | -84 |
| mine by his reading | **+450** | **+326** |
| told | +499 | +373 |

- What is left, 47 - 49 $ the other way, is the bands against the levels, as at the word.
- The exits alone agree in both readings because the price after a stop is flat from + 14 to + 100 ms; the entry's price still runs back, so 26 ms more of waiting cost there.
- With the limit held: +440 / +262 (told +494 / +312).

### 11.3 Beside the live strategy
- **One ruler: yes.** The file is the `--beyond-after` walk: 948.87 $ over all days, +581.6 $ on the 40 open days, fall -75.9, 0.58: as told. The mean of four grids hides no fall: each grid alone falls -75.9 with a ratio of 0.58 - 0.59.
- **The sum hides next to nothing.** 17 - 20 live lots a grid fill while a wave lot stands, 13 - 15 of them in the same coin and side. Together they are **-11 to -24 $**: they lose. Eight more rest through a wave lot and fill after it: +1 to -5 $.

| $ on the 40 days, four grids / 4, my price of the wave | $ | fall | daily mean/SD |
|---|---|---|---|
| live alone | +582 (+116 %) | -76 (-15 %) | 0.58 |
| both, every live lot counted | +1 193 (+239 %) | -156 (-31 %) | 0.83 |
| both, a live fill inside a wave lot is lost | +1 213 (+243 %) | -137 (-27 %) | 0.85 |
| both, the rested ones lost too | +1 217 (+243 %) | -131 (-26 %) | 0.86 |
| told (a live fill takes the wave lot out) | +1 233 (+247 %) | -134 (-27 %) | 0.85 |

- So «an upper edge» is fair as a word and small as a number: what it hides is about -20 $ of live lots; the other 16 to 40 $ between the told sum and mine are my price of the wave. Not hidden by it: whether the exchange lets both stand on 500 $, and an engine run.

### 11.4 The stop's step
Steps (c) to (d), rule 1's own 1 408 rows, 500 $ flat. 458 are stopped within 10 s. Mine -1 111 $ (told -1 171):

| | $ |
|---|---|
| **the cut itself:** out at the line instead of at + 10 s | **-614** |
| of it 271 lots that stood better than the line at + 10 s | -2 271 |
| of it 187 lots that stood worse | +1 656 |
| **the price of the stop:** the real one less the line | **-497** |

It is both, 55 to 45. The price sits in few lots: the 20 worst swept are -292 $, the 100 worst -563, the rest of the stops together are a little better than the line. No rule is drawn from it.

### 11.5 § 8, the note, the code, CI, the merge
- § 8: 1 done, 2 done, 3 done (PS-1567, written before the rerun, says what was known), 4 done, 5 done, 6 done, 7 done. The note's numbers equal `trade.txt`; I found no sentence against its table.
- The two new tests hold what was missing: a stop in a sweep is not better than the last print; no book in a second, then the prints.
- GC and Quality are green on this head. The red GC of 3603d40d4 is not of this branch: `result_table_gives_the_value_of_its_key_or_nothing` in `src/breakout/xgrid/blk_tests.rs:571`, eight threads race for slots, 170 used where at most 150 are allowed. It will come again for others.
- **The merge with origin/master eabc8696c conflicts in three files:** `kb/task/TK-1125.md`, `kb/task/TK-1125/mark-study.md`, `looks/src/main.rs`. All three are «keep both sides»: items 42, 46 and 43; rows 11 - 14 and 15; two commands. It needs a merge commit, CI on it and a short delta.

Texts to put in with that merge (no rerun):
1. Note, gate: the cause of the 61 - 75 $ is § 11.2; «His is the kinder reading» stays, «the cause is not established» goes.
2. Note, Result: «It lives on speed» is true of the named cell. Beside it: 2 pushes O1 100 ms later +0.32 [+0.11; +0.54] by his own table, fall -134.
3. Note, the choice: say what the band is of (daily mean over SD), and that 2 pushes O1 is at the edge.
4. Note, the stairs: the two numbers of § 11.4. Beside the live strategy: the hidden part is about -20 $.
5. Note, level by level: the scaled -60 $ is measured, -58 $; the per-lot file is `/data/tk1125/mark-fade/verify/perlot.tsv`.

### 11.6 What to try next
- **2 pushes O1 on the new days beside the named one.** The same $ (+668 against +667) with half the fall (-23 % against -43 %), and it holds 100 ms later: +0.31 [+0.12; +0.54], Holm yes, the paired ratio +0.34 [+0.13; +0.53]. This was seen on these lots, so it goes on the page before the new days, as a second row, not as a new choice.
- The 100 ms are the trade's real risk: our own delay of a market order in a rush, measured with live orders, decides more than any further cell.
- The 20 worst swept stops (-292 $): what was seen before their entry is a page of its own, together with the pause for a coin.

### 11.7 Not checked, deviations
- One lot of each cell (IRYSUSDT 1792786058000) is not in my list: my label of the price step puts that row on the other side of the border. Two lots run past the hours I read.
- The plain clock, the coarse coins and the ways in at + 250 / + 300 / + 500 by my own books; the quiet seconds were checked in § 6 by prints.
- My reader's code was not on my branch as the brief supposed; it now lies with the per-lot file in `/data/tk1125/mark-fade/verify/` (3.3 MB).
- A trap for others: the vendor's list of trades holds prints far off the book that the tick store does not have (IRYSUSDT over 0.515 with our entry at 0.469, 17 ms after it); liquidations are my guess. My first pass let limits fill on them; it was stopped and the prints taken from the tick store.
- The books were fetched and unpacked by a Python script with the project's key from the unit's environment file; every count is Rust, built on srv. No closed day was read. The scratch in `/dev/shm` is removed.
