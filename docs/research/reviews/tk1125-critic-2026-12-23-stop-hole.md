# TK-1125 critic: the draft «the stop sells into a hole» (`stop-hole-draft.md` @ 99a8b0e3b, H-506), 23.12.2026

**Verdict: FIX, 6 texts. The 740 $ are not a hole: they are measured against a last print nobody of our side could sell at. At our own side's price the stops lose 5.00 $ each at the mean, just what was planned. A bound with a wait gains only on positions in minus, so by `В-363` item 2 none of it counts. First the count of the price by time, then at most one cell; the lever that fits his words is a smaller lot where the book is thin.**

Scope vs owner words: «запрещено пользоваться пересидкой как взломом системы» - the rule lives on that side of the line (§ 2, § 5); «соответствующий риску профит» - the lot cap answers it, the bound does not.
Speed first: stored walk `thin-window/walk-run.tsv` and stored lot tables, scripts under 30 s; no engine, no prints or books read, no lock.
Drop basis: nothing is dropped by a border; 8.5 stops a grid of 681 have no fresh book and stay out of every number here.
False positive: stops picked by a bad own-side price gain 309 $ [144..545] by asking the next book instead, with no rule at all; picked by the next book, the own-side price is the better one by 266 $.
False negative: with 2.8 SE of 216 $ for the cell of 0.2 % and 250 ms (model) a true saving of 150 $ is seen in 63 % of the draws.

Corrected base, cell 1504, stops walked: 672.5 a grid, median distance 1.61 %, R = 5 $. $ = sum of four grids / 4, all lots, gross unless said. Measured, models named.

## 1. Is the 740 $ real
| price of the 672.5 stops | $ | a stop |
|---|---|---|
| last print of any side | -2 664 | -3.96 (**13 % of these stops are in plus by it**) |
| our own side's price (the draft's) | -3 363 | **-5.00** |
| first book after the exit | -3 269 | -4.86 |
| the stop level itself, 5 $ | -3 363 | -5.00 |

- The last print is often a buyer's after a bounce. In the worst tenth (75 % of the 740 $) it stands at +2.16 $ a lot, in plus for 59 %; our price there is -6.04 $, 1 $ over the plan.
- **Against the level nothing is lost on balance:** 339 stops go 852 $ beyond it, 333 end 851 $ before it.
- **Of the 852 $, 664 $ are where our own side had already printed there:** the price had run. Only 188 $ are where the walk of the book alone is deeper. This is a price that runs, not a book that is empty.
- Size over the bands: no stop is priced more than 10 % from the last print; 5 stops lie over 5 % beyond the level (101 $). Not a source.
- Books: age 14 ms at the median, 26 at 90 %. The 231 ms are one lot; by the verifier 547 of 680 stops of grid 0 wait 10 ms or less, the 24 that wait over 200 ms lose the least a stop.
- **Honest base:** the first book stamped at or after the order's arrival, walked with our whole size, for BOTH arms; the own-side print from the arrival on as the second row. A yes must stand on both. The stop level, not the last print, is what a cost is counted from.

## 2. The shape
- **Bound and wait:** 78 % of what it could save is a price that ran, so the rest waits for the price to come back. At best, every rest filled at its bound: 762 $ (Y 0.1 %, 270 stops), 686 $ (0.2 %, 234), 563 $ (0.4 %, 178). Of the 686 $ the change of the book asked gives 309 $ by itself.
- **Delay only:** looked at before on these days. `blow-elsewhere` MAIN 2: 150 ms later -36 $ [-285..179], «не видно». Its stored later-stop columns, limit entry, base 100 ms, no cap by prints (I read them now): +150 ms +297 $ [11..703], +250 ms +345 [-32..893], +900 ms +227 [-236..903]. Used up; a yes there is a wait in minus.
- **A stop that reads the book's width:** a delay with one more number of ours. Not counted, not advised.
- **A smaller lot where the book is thin, known at the send:** no wait, no minus held longer. Lots over a tenth of the $ within 2 % lose 2.44 $ a stop beyond the level, lots under 0.3 % of it 0.75 $. One 500 $ deposit, the lot at most 5 % of the $ within 2 % (R a lot held the same, so on the careful side):

| | $ | drawdown | mean/SD | difference |
|---|---|---|---|---|
| every contract, as is / capped (12 % of lots cut) | 1 360 / 1 345 | 156 / 118 | 0.474 / 0.532 | +0.058 [0.000..0.119] |
| the same at the first book after | 1 361 / 1 354 | 156 / 122 | 0.466 / 0.516 | +0.050 [-0.001..0.105] |
| fine step (1 % of lots cut) | 1 000 / 1 012 | 52 / 52 | 0.548 / 0.549 | +0.001 [-0.008..0.010] |

  Any one block out: +0.015 to +0.067. Caps of 2, 3 and 10 %: +0.040, +0.055, +0.033. Seen days, four caps looked at. It works on the coarse steps only; the fine step needs none.
- **What a yes leads to:** bound and wait → one more test on new days and a question to the owner on `В-363`; the lot cap → one line of the size rule, tested on the same new days as the 100 k$ label.

## 3. What would make the fill of the rest too good
1. Prints of the same push: only prints stamped later than the arrival's millisecond count.
2. A print AT our price: the queue is a guess, others step in front of a seller in a hole. The headline takes prints beyond the price, «at the price» is a row.
3. More filled than traded: the rest is filled by the $ of those prints, summed, not by the first of them.
4. What we took is gone: the part taken at the arrival is not there for later sellers' prints nor in our next walk.
5. At T: cancel and market fly 4 ms more and pay the first book after that, the same reader as the base. The way out «one more stop distance» fires on a print and pays the book after its own flight: a loss of 2 R and more.

## 4. MAIN
- **Power (model):** the rule imitated on the stored later-stop columns of the cell with a like share of touched stops (37 against 35 %), scaled to 672.5 stops, means taken out unseen. 2.8 SE: 40 - 47 $ at T 100 ms (too small, one price point), 162 - 216 at 250, 126 - 182 at 500, 175 - 233 at 1 000; 0.01 - 0.07 R a stop. On the cell with wide tails 184 - 545 $.
- **Cross-fit is fair:** a false yes in 3 - 4 % of the draws. But with cells alike the two halves pick the same cell in 13 - 15 %, so the word belongs to no cell anyone could run.
- **One cell fixed ahead sees about as much:** a saving of 150 $ 63 % (cross-fit 82 %), 300 $ 100 %. **Which:** Y 0.2 %, T 100 ms. A hole fills with the next books (14 ms apart); 250 ms and more wait for the price.
- **R a stop hides who is changed:** print the sum in $ over all stops, and the touched ones apart.

## 5. Self-deception not named
1. **`В-363` item 2:** a gain is split by plus and minus at the present exit, only the plus side counts. Every stop is in minus. The draft calls the wait small; the card has no small.
2. **Picked by its own bad price** (the False positive line): the largest trap here, 309 $ against 2.8 SE of 216.
3. The last print as the measure; the later stop already looked at on these days (7 delays, 2 cells).
4. 153 stops fall within 10 ms of the fill: the same push fills and stops us, the robot may not know its fill yet. They hold 294 of the 740 $; a word that rests on them is about the entry.
5. The deposit is busy while the rest waits, and the MACD may fire inside T.

## 6. Texts
- **Text 1, What is known, replace:** "At our own side's price the stops lose 5.00 $ each, the planned risk. 339 a grid go 852 $ beyond the level, 333 end 851 $ before it; 664 of the 852 $ are where our side had printed. The 740 $ are against the last print of any side, in plus for 13 % of the stops: no cost."
- **Text 2, base, replace:** "Both arms read the first book stamped at or after the arrival, whole size; second row the own-side print from the arrival on. The word needs both. A stop is touched by that book, never by the stored price."
- **Text 3, Counted first, add as a gate:** "All stops, not the touched ones: the price of our size at 10, 25, 50, 100 ms less the price at the arrival. Best of them under 100 $ in sum, or its band not above zero = no hole; the rule is not run."
- **Text 4, MAIN, replace:** "One cell: Y 0.2 %, T 100 ms, sum in $ over all stops, both prices. «A bounded stop saves» = above zero by both bands, the worst trade and the drawdown no larger; else «not told apart» or «it costs». The other 11 cells are rows without a word."
- **Text 5, what it changes, add:** "Nothing in the live rule. By `В-363` item 2 a gain on stops does not count as a better exit; a yes is told to the owner as the price of execution, with «МПУ», and he says whether 100 ms is a wait. The same bound on MACD exits in plus is allowed by the card and is read apart."
- **Text 6, beside it, add:** "The lot at most 5 % of the $ within 2 % on the eaten side, known at the send: every contract, coarse, fine; frozen as a label for the new days with the 100 k$ mark."

Not counted: the price at the arrival itself, the path after it, the rule on this base. Scripts: srv `/data/tk1125/critic-recheck/l1 - l6`, small Python over stored tables.

Development: works = the lot cap on every contract (drawdown 156 to 118 for 15 $); next = Text 3 alone, one pass of the stored reader; outsider to keep = the bound on MACD exits in plus (174 $ against the last print, his card allows it).
