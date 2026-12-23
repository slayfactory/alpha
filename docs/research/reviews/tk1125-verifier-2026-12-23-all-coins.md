# TK-1125 verifier: `t3/tk1125-all-coins` @ 0002d293fadd2468cf49fad4d1caad0fb6de387d (PS-1504 as amended by PS-1505, 1506, 1507)

LAND t3/tk1125-all-coins 0002d293fadd2468cf49fad4d1caad0fb6de387d

The code does what the note says, every number asked for comes out of my own count, the critic's eight edits are in. Two wrong places in the note, neither moves a word: the 8 ms column of the step section (1 - 2 % low) and the count of exits without a book (46, it is 53). Text repairs in § 5.

Scope vs owner words: «проверь еще с ебаным шагом цены монеты» - answered: the step table, the choice under 0.01 %, the step inside halves. «ты куда то не туда свернул. опять взлом системы за счет риска» - answered: all contracts are told as size, 436 against 600 $ at a drawdown of 50. «меня че напрягает что ноябрь декабрь мелкий процент» - months stand beside every book, no word is given for one month. Nothing beyond his words was built.
Speed first: stored tables only, copied once; the side checks 9 - 28 s on one core; one search for the 8 ms lot took 2 min before it was cut to 28 s. No engine run, no lock, no build, nothing written on srv.

Object: `git diff origin/t3/tk1125-next-extreme...origin/t3/tk1125-all-coins` with next-extreme at 816133d43. That branch has moved since (9f2a25379) and is not reviewed here; a trial merge of the two heads, and of this head with master, has no conflict.

## 1. Code
- **Orders rest side by side** (`all_deposit.rs`, `rest`): as the note says. A second version written by me from the note's text gives the same books at 2, 4 and 8 ms: 2 466 / 1 241 / 819 $, 321.5 orders not sent and 18.25 filled ones taken back a grid at 4 ms.
- **Nothing looks ahead in the room.** «No order is sent without room» reads the room at the arrival, the robot decides one delay earlier. I let every order go that had room one delay before and took it back one delay after the fill: no $ changes at 2, 4 or 8 ms; at most one such order a grid.
- **The step** is that of the UTC day of the blow over the order's price; the price of the order and of the fill are equal in all lots of the five cells. No lot is without a step. `days.tsv` and `ticks.tsv` hold the same step for every lot.
- **The step of the day is read from the prints of the whole day**, also those after the blow (`kb/task/TK-1125/blow-elsewhere.md`, line 27). The exchange publishes the step, so a live robot knows it; the stored one is a reading of it. With the step of the day before (the day's own only where there is none, 1 October): **1 001 $ [625..1436], 406 trades, drawdown 52** in place of 1 039 and 42. 28 lots change sides: AGTUSDT 23 October 16, QUSDT 29 October 8, GUAUSDT 17 December 4. The choice holds; the drawdown of 42 hangs on such lots. The note does not say this.
- Tests beside the code cover the take-back, the room, the planned size, the word and the borders.

## 2. Numbers, own count from `walk.tsv`, `fills.tsv`, `blow-orders.tsv`
Own-side price, one 500 $ deposit, mean of four grids. The mean charge of an exit without a book is 110.6 bps in both counts.

| book | $ | trades | drawdown | at a drawdown of 50 | the note |
|---|---|---|---|---|---|
| all contracts | 1 360.0 | 1 139 | 155.9 | 436 | same |
| the list | 606.1 | 365 | 50.5 | 600 | same |
| outside the list | 710.3 | 781 | 178.1 | 199 | same |
| step under 0.01 % | 1 039.3 | 402 | 42.1 | 1 234 | same |
| the same, in the list | 472.1 | 166 | 33.9 | 696 | same |
| step 0.01 % and more | 348.3 | 751 | 167.7 | 104 | same |

- Also the same: `last`, `after` and the worst of three; months; longs and shorts; the five step bins; volume 70 - 850 M$ (795 $; 1.72 against 0.82 $ a trade); the refused signals (179, +107 $); without the best coin and the ten best trades; the two losses over 25 $ at all prices; half the lot (win / loss 1.50, worst -15.7).
- MAIN at `after`: +694 [237..1155]; without BTWUSDT +448, lower edge between -4 and +4 over four seeds. With resting orders +593 [145..1034] and +350 [-98..819]: the word is not met, as the note says.

## 3. The critic's eight edits
All eight are in, word for word. Counted again: 1 (the edge), 2 (1 232.2 $ at one charge of 122 bps, so the 9 $ are the charge), 3 (836 here, 827 by the critic's charge, December +3), 4 (393.5 trades, +2.57 $; the rest 745.5, +0.47), 5 (22 orders, about 4 700 $), 6 and 7. In edit 5 the worst minute (-50) and the worst day (-94) are those of the worst grid; the mean of the four is -48 and -81. Taken from the critic, not counted: the next prints (2 028 $), edit 8.

The word is right: all contracts are size, the quality is the step, the border was found on these days. The critic's «not told apart» for the list against all contracts (better in 49 % of the draws) is in the section; the line in the task card gives 436 against 600 without it.

## 4. The three points of the executor
1. **Tables from the reader before the merge: no defect.** The committed tables equal the files of the runs byte for byte; eight of them are the same from the reader before the change and from the new one.
2. **The rebuilt store: yes, it touches the note.** One lot a grid at 8 ms: CTUSDT short, 18 October, step 0.0027 %, -5.75 $. The full store has the book at the arrival, the order crosses it and is refused; in the rebuilt store the hour is missing (3 198 exits without a book in place of 7), the tape decides and the lot stays. The note takes 888 $ from the full store and these from the rebuilt one:

   | 8 ms, own-side / worst of three | in the note | with the full store's refusal (my count) |
   |---|---|---|
   | step under 0.01 % | 594 / 439 | 601 / 448 |
   | all, orders rest | 819 / 445 | 825 / 454 |

   Nothing at 2 or 4 ms moves in any price the note uses (only the `rule` rows of `table.tsv`, not used). The reader prints the missing books and goes on: a store that does not cover the walk should stop it.
3. **The log of unfilled orders: no number of money.** The row is AINUSDT long, blow 18 December 23:25:39.110 UTC, in all four grids, never filled; all fills of the plain cell are byte-equal on the four grids (compared by me). The resting deposit takes the same lots with every unfilled order deleted; only «322 not sent» could move by one. The cause in the engine stays open.

## 5. Text repairs, not blocking
1. The four figures of § 4 point 2, or one line under that table: «8 ms from a rebuilt store, 6 to 9 $ low».
2. «46 of 5 271 lots» without a book -> **53** (46 with a frozen book, 7 with none); 45 of them are taken. All 53 are charged in the sums.
3. One line at the step: read from the whole day's prints; with the day before 1 001 $ at a drawdown of 52.
4. `RULEBOOK.md` § 5: the best and worst move under 0.01 % is given as a median (+3.19 / -1.37 %); the mean is +3.52 / -1.48 %. Stops and small minuses are not two lines, and the list of trades lies only on srv (`dep/all-deposit-lots.tsv`).
5. «Not checked: a read by another agent» is out of date: the critic's record is in the branch.

## 6. CI
GC (ubuntu, windows, one worker) and Quality (strict lints, lint budget, coverage, the rest): success on exactly 0002d293f, runs 51206428355 and 51206428570. Two earlier runs of the branch failed on an older SHA (a0f6f80fe's push).

## Not checked
The part of next-extreme; the NATR rows, the fill and depth tables and the step inside halves (only that the note copies them); the engine itself; the exchange's bound on market orders; new days.
