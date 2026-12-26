# TK-1125 verifier: the honest look of February - July, `t3/tk1125-look-feb-jul` @ 8f946f70127697525f035ce9c5261f9a21af5ec9

**Verdict: LAND. 2 141 $ holds: every fine-step lot was built again from the raw prints and no error was found that makes it.** Five texts below go into the page with the next commit; no number of the headline moves.

Owner words: «ну давай глянем палки. если дед энд то поштормим куда идти» · «поверхностные выводы ложно положительные ложноотрицательные не нужны» · «не забывай проверять себя в спеке на хуйню»

- Scope vs owner words: one look, one page, tables, no rule touched. The page says what the sticks made and what it did not read; it adds nothing he did not ask for. It lacks the one fact that keeps the number from being misread (text 1).
- Speed first: no engine turn and no book fetched. The rebuild of 3 293 coin-days took 6 minutes on 2 - 3 threads, everything else 10 - 120 s; at most 4 GB, 39 MB of scratch.

Own Rust in `kb/task/TK-1125/look-feb-jul-verify/`: `fj.rs` (tape decoder, blow, bounce, send, flight, fill, stop, colour exit, one clock), `sum.rs` (charge, deposit, fall, months), `ex.rs` (book levels, clock, exits), `wd.rs` (the three words). Plain `rustc`, no crate of the project. All numbers are measured, backtest. "A grid" = the sum of the four grids / 4.

## 1. The money of the live cell: holds

**All lots, not a sample.** Stored 4 512 fine-step lots (four grids, before the deposit); my rebuild from the prints finds 4 504. Of these the price in is equal in 4 504, the ms of the exit in 4 504, the size in 4 476. The other 8 lots and 28 sizes were two slips of mine (the wave of an extreme printed before the blow's own print; prints of the fill's ms at our price): after the repair the four coins they stand in give 382 of 382 in every field. 284 exits differ in price, by one price step of the slippage (under 0.1 %): I take the step of the same day, the engine that of the day before.

| set (one clock, deposit) | rows | exit ms equal | $ stored less mine, at the raw print |
|---|---|---|---|
| all, the deposit's | 4 479 | 4 471 (8 = the lots above) | before the deposit 2 969 against 2 959 a grid: the 36 lots above |
| 40 largest wins, one grid (23 coins) | 40 | 40 | 0.14 of 963 |
| 40 largest losses, one grid (23 coins) | 40 | 40 | 0.03 of 476 |

Every month and both sides are in it (128 - 760 rows a month and side). Blows: mine 7 970, stored 7 965, in both 7 952.

**The sum by my own reader** (charge, deposit, fall, months written again) is equal to the last digit shown:

| | $ | trades | won | fall | R | worst | months |
|---|---|---|---|---|---|---|---|
| page, `one-clock-live` | 2 141 | 1 119.75 | 53.6 % | 68 | 0.382 | -23.7 | 127 / 38 / 653 / 461 / 520 / 343 |
| mine | 2 141.2 | 1 119.75 | 53.6 % | 68.1 | 0.382 | -23.7 | 127 / 38 / 653 / 461 / 520 / 343 |

**The exit's price is not flattered.** At the plain raw print (the engine's price, 2 steps worse than the print) the same lots make 2 958 $; the book walk takes 817 $ off. Of 4 333 fine rows with a walked exit 4 are priced better than the best print of our own side in that ms (+2 $); 599 are worse by more than 0.5 % (-781 $ a grid). So the book can only take money away here, and an error of the book could not have made the sum. For the same reason I did not build the books again from the vendor's files.

**Why twice the expected.** The expected 1 146 $ is 6.3 $ a day, taken from November - December alone and lowered on purpose (§ 6). By day the look is the seen days again: 11.8 $ against 12.1 (954 $ in 79 days, one clock); 6.2 trades a day against 5.1, 0.38 R against 0.47. The surprise is in the expectation, not in the days.

Best three days 347 $ of 2 141 (130, 121, 96); 100 coins, the best (LABUSDT) 182 $, the worst (RAVEUSDT) -64 $.

## 2. Look-ahead and the data

- **Price step.** The step of the day before is the one used, and no `exchangeInfo` is read: counted again from the raw prices of 1 558 coin-days it gives the same fine mark on all 12 445 lots (314 of them have no day before, § 2a). Taking the same day's step in place of the day before moves 3 lots a grid, 9.7 $.
- **Coins that died** are in: 40 lots a grid of the 44 dead names on the fine step (DUSDT, DEGOUSDT, TRUUSDT, A2ZUSDT), +142 $.
- **First days after a listing:** the coin's first three days hold 45 lots, +71 $; without them 2 069.8 $, fall 66.7 $. The first day alone (its own step, § 2a) 20 lots, +37 $.
- **The clock of the books against the trades:** no shift in any month. A print is found at the book's best price most often from 0 to one message after it, in the seen months and in the new ones; the match falls off at 50 ms in February - April and at 20 - 25 ms in May - July and October - December. That is the vendor's message spacing, 52 ms and 26 ms, not a clock. So the books of February - April are up to twice as old; the cap by our own side's print keeps that from paying.

## 3. The warm books

| fine step, one clock | $ | trades | fall |
|---|---|---|---|
| as on the page | 2 141 | 1 119.75 | 68 |
| without the lots on a warm-up with a break | 1 911 | 959.5 | 67 |
| without the lots with no walked exit | 2 079 | 1 083.25 | 67 |
| without both | 1 864 | 925 | 67 |
| those lots at the worst of the three prices | 2 056 | 1 119.75 | 86 |
| every lot at the worst of the three prices | 1 517 | 1 119.75 | 90 |

R a trade without both is 0.403: the lots on broken books do not carry the result. Six months of six stay above zero in every row.

## 4. BABYUSDT, and the two readings of the fine step

**The price was real, the book was not broken.** Short at 0.01369, 5 June, 09:30:00.842 UTC. Raw prints: 0.0138 in the ms of the fill, 0.0362 five ms later, 0.32 seven ms later. In the vendor's book the whole ask side is empty (0 levels) in the message of .864. In the ms .855, in which our order fills, buyers pay 0.0139 and 0.9298, in .858 also 1.3; at .859 they pay 0.0142 again; at 1.067 the price is 0.0138.

What the stop would have paid is not decided by these data: from -2.4 $ (the first print of the ms, the engine) to -9 373 $ (its last, the walk). A 500 $ deposit cannot lose more than it holds: with the loss stopped at 500 $ the every-contract row is 4 526 $, fall 500 $, in place of -4 347 $ and 9 373 $. The risk behind it is real: a stop is a market order, and in an empty book it takes the deposit. No such lot is on the fine step.

**Milder cases on the fine step: none.** No exit stands more than 0.5 % outside the raw prints of its second (4 333 rows). Off the fine step 25 rows (6 a grid), all against us, -17 $.

**Which reading of the fall is told: 68 $, not 178.6 $.** The coordinator's reading holds:

| fine step, 1 119.75 trades | charge taken from | lots charged | $ of the charged lots | sum | fall | worst |
|---|---|---|---|---|---|---|
| `one-clock-live/` | walked lots of 1504 | 146 rows, 36.5 a grid | +62.1 | 2 141.2 | 68.1 | -23.7 |
| `one-clock/`, the risk row | walked lots of 3404 | the same 146 | -70.3 | 2 008.8 | 178.6 | -121.9 |
| the same lots at the raw print | none | 0 | +138.0 | 2 217.2 | 67.2 | -23.7 |

- The -121.9 $ lot is AGTUSDT, a long of 9 April 23:34:25 UTC, in at 0.015189. The vendor has no file of that hour. By raw prints it left at 0.0158 and **made 14.9 $** (all four grids, my rebuild equal).
- It is the only charged lot of the fine step whose coin turned over under 5 M$ the day before. The charge of that band is 118 bps from 1504's lots and 3 627 bps from 3404's: the four BABYUSDT rows stand in the worst quarter.
- The frozen page § 2a names the source: «the walked lots of cell 1504». So `one-clock-live/` is the reading by the rule; `one-clock/` and the risk row (`t3/tk1125-risk-feb-jul`, `risk/row.tsv`, live 2 008.8 / 178.6 / -121.9) are not. Its LS and LST rows charge from the same pool, so their falls (214 and 109) and worst lots (-173 and -82) should be made again before anybody reads them; I did not check them lot by lot.

## 5. The words, the bands, read once

| | mine | page |
|---|---|---|
| word 1, blocks of 3 days | 2 225.6 [1 573 .. 2 937] | 2 225.6 [1 586 .. 2 919] |
| word 1, blocks of 13 days | [1 439 .. 3 027] | [1 465 .. 3 015] |
| word 2, R | -0.112 [-0.343 .. +0.137], 395 / 705 lots | -0.119 [-0.344 .. +0.119], 393 / 700 |
| word 3, R | +0.295 [+0.052 .. +0.546], 721 / 407 | +0.295 [+0.051 .. +0.555], 721 / 407 |

Answers the same: yes; not told apart; a row, the door is shut. Word 2: I count the $ by the levels and set no limit on the book's age, so 7 more lots a grid have a book.

**Read once is true.** The page that opens the days was on master at 21:11 UTC; one build unit 21:35 - 22:17; counts pushed 22:17:58; one read unit 22:18:08 - 22:25; words pushed 22:25:41. Two earlier units on the range (10:27, 14:51) left lists of file names only. The frozen page, the launcher and `src/` are unchanged between ee9c32d80 and the head; the binary is the one named. One file was added after the reading, `months.py`, which counts trades and blows.

## 6. The five numbers

Equal in the page and the tables. **The card does not hold them:** it carries word 1 on the usual clock (2 225.6 $) and the BABYUSDT line. Months, trades a month and R a month: equal by my count.

CI on the head: GC and Quality success. No Rust in the diff.

## Texts for the page (next commit)

1. After «The three words»: «By day this is the seen days again: 11.8 $ against 12.1 on the one clock (6.2 trades against 5.1, 0.38 R against 0.47). The 1 146 $ of the frozen page came from November - December alone.»
2. In place of «Why the book stood there was not examined»: «The book was not broken: its ask side was empty for some 26 ms and buyers printed 0.9298 and 1.3 (raw prints). In the ms of our exit they paid from 0.0139 to 0.9298, so the loss is not known; the deposit bounds it at 500 $, and the row is then 4 526 $.»
3. At «Two one-clock readings»: «By § 2a the charge is taken from cell 1504, so `one-clock-live/` is the reading. In `one-clock/` one lot, AGTUSDT long of 9 April, is charged -121.9 $ because BABYUSDT stands in the pool; by raw prints it made 14.9 $. The fall of 178.6 $ is that lot.» The same line above the table «Rows of § 4, one clock».
4. The card: the five numbers of the one clock beside word 1.
5. `months.py` repeats the deposit's rule in Python (В-367 asks Rust for a reading). Its counts are right by my Rust; the next use goes into the reader.

## Not checked

The other cells of § 4 (2 ms, P13, life of 1 s) and the rows of § 4 beyond the words; the vendor's raw hours against the warm store; the queue, the refusal and the 4 ms, which no backtest of prints can show; the fall counted with the open lots at their worst.

# Flight curve: `t3/tk1125-flight-feb-jul` @ f8ff8d7385fe4dbcb970ddea74af7e019a3645be

**Verdict: LAND.** Every number of the page's fine-step table that I counted comes out of my own code. The flight is in the send, the stop and the exit. Four texts below for the next commit.

Scope vs owner words: «и еще попробуй сэмулировать задержку на сигнал уже сетевую. посмотреть как будет изменяться стратегия» asks for the curve; the branch adds six cells, one page and the texts already asked for, nothing is chosen from it. «проверь спеку и откалиббруй»: the spec now says which statements hold on both ranges.
Speed first: one pass over the raw prints for all nine cells instead of nine (287 s, 3 threads, 3.1 GB); sums and pairs under a minute; no engine run, no lock.

## 1. The flight is really there

Own rebuild from raw prints, all coins, 3 293 coin-days, 496 - 648 coin-months a cell; the page's fine-step lots, four grids together:

| cell | flight, life | stored | price in and ms in equal | ms out equal |
|---|---|---|---|---|
| 3402 | 2, live | 4 640 | 4 640 | 4 640 |
| 3404 | 4, live | 4 512 | 4 512 | 4 512 |
| 3405 | 5, live | 4 472 | 4 468 | 4 468 |
| 3406 | 6, live | 4 406 | 4 402 | 4 402 |
| 3408 | 8, live | 4 120 | 4 116 | 4 112 |
| 4404 | 4, 1 s | 3 300 | 3 300 | 3 300 |
| 4405 | 5, 1 s | 3 208 | 3 204 | 3 204 |
| 4406 | 6, 1 s | 3 156 | 3 152 | 3 152 |
| 4408 | 8, 1 s | 2 820 | 2 816 | 2 812 |

- The one lot that differs at 5 - 8 ms is AKEUSDT, 27 July: the way back is 2 % to the last digit (0.0046207 of 0.004715), I count it, the engine does not. At 4 ms both ways end in the same order. At 8 ms also TACUSDT, 30 June, out 5 ms apart; I did not trace it. Together under 20 $ a grid.
- Off the fine step at most 4 lots a grid are not found or enter at another price, and at most 8 leave at another ms (RVVUSDT, 1000WHYUSDT, RDNTUSDT, LABUSDT, TLMUSDT, COSUSDT).
- The engine's own exits (2005 / 2006 / 1808 / 3755 / 3765 / 3785) against the one-clock copies: entries equal in all; every exit later than fill + 2 flights is the same ms (52 625 of 52 625); every earlier one is moved to fill + 2 flights or later (7 385 of 7 385).
- Own sum, charge from cell 1504: 2 800.8 / 2 141.2 / 2 091.8 / 2 132.6 / 1 505.2 $, falls 66.6 / 68.1 / 84.8 / 76.1 / 82.4; 1 s 2 047.0 / 1 968.7 / 2 039.5 / 1 373.0, falls 74.4 / 73.0 / 69.7 / 80.8. Trades, won, R, worst, months, long and short equal the page; so do every contract without BABYUSDT (7 292 / 5 026 / 4 567 / 4 068 / 2 350) and the worst of three prices.

## 2. Why 6 ms is as good as 4

| 4 -> 6 ms, live, fine step | lots a grid | $ at 4 | $ at 6 | change |
|---|---|---|---|---|
| not filled any more | 58.75 | 259 | - | -259 |
| filled only at 6 | 32.25 | - | 149 | +149 |
| kept, a better price in | 53.75 | -32 | 207 | +239 |
| kept, a worse price in | 33.00 | 18 | -91 | -109 |
| kept, the same price in | 972.75 | 1 898 | 1 755 | -143 |
| the BABYUSDT fill (new by its mark) | 1.00 | - | 95 | +95 |
| other marks, the deposit | - | -2 | 18 | +20 |
| sum | | 2 141 | 2 133 | **-9** |

- **One lot is behind the last 95 $.** Without it 2 038 $. The rest is spread: 142 coin-days up, 210 down; the next best coin-day is +36 $, the next best day +42 $.
- The better prices are the rule's own refusal: a later order finds the price already past it, is refused and is sent again further out. The lots it saves lost 32 $ at 4 ms.
- **The mark of the BABYUSDT fill.** Right by the formula (step of the day before 0.00001 over our own price 0.32 = 0.003 %), wrong by its sense: by the last price before the blow, 0.0137, the step is 0.073 % and the coin is not on the fine step.
- With the mark by the last price before the blow, for all lots: live **2 877 / 2 161 / 2 100 / 2 047 / 1 401 $** at 2 / 4 / 5 / 6 / 8 ms, falls 64 / 76 / 89 / 83 / 92; 1 s 2 106 / 2 017 / 2 006 / 1 321. The curve goes down at every step, and the headline of 4 ms does not hang on the mark.
- How sure (root of the sum of squares of the day changes): 4 -> 5 ms -49 +- 150 $, 4 -> 6 -9 +- 178 (-114 +- 142 by the other mark), 4 -> 8 -636 +- 214, 2 -> 4 -660 +- 166. So 4, 5 and 6 are not told apart. The loss of October - December (955 -> 651, -32 %) would be -680 $ here: that is excluded, the slope of these months is flatter.
- 8 ms stays above the half (1 070 $) under every reading at our own exit price. At the worst of three prices it is 1 055 $.

## 3. The charge

- Lots charged a grid, fine step: 38.5 / 36.5 / 35.5 / 34.5 / 33.5, 1 s 28 / 26 / 25 / 23, equal to the page. The charge a band is the same at every flight, from 1504.
- No BABYUSDT exit at 0.9298 in the pool: 1504 walked that lot at 0.03625 (-230.9 $). The four rows do lift the band under 5 M$ from 88 to 118 bps; without them the fine step moves by 1.2 $ at most.
- When the 4 ms lots fill: 15.1 / 22.6 / 37.4 / 51.4 of 100 lots and 16.0 / 26.0 / 56.2 / 82.3 of 100 $ at 1 / 2 / 4 / under 10 ms, 100 coins, five busiest 28 %: the page's.

## 4. Texts, checks

My five and the critic's six are in: `new-days-result.md`, the card (2 141 $, 1 119.75 trades, fall 68, won 53.6, 0.38 R), `spec-v8-draft.md`, `life-flight.md`. The nine rows of «What holds on both ranges» agree with the critic's record and the result page where I looked them up.

`kb.py check` on the head: 0 errors. GC and Quality: success on the head. Trial merge onto origin/master 84c0f85fd: clean, the tree equals the head's. Rust added: `counts.rs` and my own files in `kb/`, nothing in `src/`; `counts.rs` has no test, its counts equal mine.

**For the next commit (none of them moves a verdict):**

1. The page, first point of «Reading», the card and the spec: «flat from 4 to 6 ms» with 2 133 $ holds the BABYUSDT fill. Say «2 141 / 2 092 / 2 038 $ (2 133 with one BABYUSDT fill), not told apart, +- 150 $». The card and the spec name the fill at 8 ms only.
2. The page: by the mark at the last price before the blow the curve is 2 877 / 2 161 / 2 100 / 2 047 / 1 401 $. A robot knows its list of coins before the blow, so this is the row nearer to it. The definition for the next range should name which price.
3. `srv.sh:92` still says «the broken warm book»; the book was not broken.
4. `counts.rs` is a reading outside `src/` without a test (В-367): its next use goes into the reader, as for `months.py`.

## Not checked

The Sharpe column and mean win / mean loss; the 2 ms row of October - December; whether the exchange would have kept a fill at 0.32; the queue and the size of our own order; other flights in and out apart.
