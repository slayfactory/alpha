# TK-1125 verifier: `t3/tk1125-elsewhere-read` (22.12.2026)

Head `3b1aaed90e43cab58bd5074163346d048fa28808`: the reader `book elsewhere` of PS-1477 with amendment 1. The first head, `e426ef1f8`, was read in full and made the tables of 17:13; 50d641d48 changes three files (the day of 4 December, the twin in step 0, the script), 913115bee only names a type, the newest head adds the note `kb/task/TK-1125/blow-elsewhere-tables.md` and takes the old one away. **Verdict: LAND.**

No verdict on the money here, that is the critic's.

## 1. The fault of the first head, repaired
«without 4 Dec» compared the day at GMT+4 with day 20 791. The event the page names, 4 December 22:46 - 23:10 GMT, is 5 December 02:46 at GMT+4, so the cut took nothing of it. Fills of 5 % and more a grid, all groups:

| cut | fills it takes | of the event's 117.75 |
|---|---|---|
| first head (day 20 791 at GMT+4) | 6 | 0 |
| new head, GMT date | 129.5 | 117.75 |
| new head, the minutes alone | 117.75 | 117.75 |

It decides the first condition of answer (i). The new head cuts by the GMT date of the fill and prints the event alone beside it; its test puts a fill at 22:50 GMT, the old one stood at 01:00 and could not see the fault. No table of the outside run used the cut.

## 2. Own recount from the raw run files (own reader, own marks from the tape, own groups, own account)

| | trades a grid | model less 0.17 $ a trade | the reader |
|---|---|---|---|
| X3, group O | 477.5 | -36.188 | -36.1880 |
| X3, group I | 222.25 | 304.7475 | 304.7475 |
| twin `q-be5-w1000-bb2`, O | 526.5 | -43.45 | -43.4527 |
| twin, I | 260.5 | 304.29 | 304.2895 |
| only the twin's fills, O | 50.75 (123.25 fills) | +1.30 | +1.3024 (50.75 trades) |
| only the twin's fills, I | 47.75 (52 fills) | +45.16 | +45.1583 (47.75 trades) |

- Groups: I = inside an old window and the hour's rank 1..25, H = a coin of the old windows otherwise, N = the rest, O = N and H with one deposit. The rank formula arms all 397 old lots.
- Account: the first order sent holds the deposit until it is cancelled or its lot is closed. 2 201.75 orders of O a grid, 1 833.25 sent, 615.5 fills, 477.5 taken.
- Filter: the move at the last bounce print, from the tape, not `max1s_pct`, which runs 50 ms longer.
- **MAIN 2 (X3, no deposit), all pairs again:** O 590.5 lots, 98.9 % with both books, 2 of one row, mean at the stop -5.2894, after 150 ms -5.3515, difference **-36.27 $ a grid**; I 202 lots, **+82.29**; `a-be4-w1000` O + I +155.61. Equal to `main2.tsv` to the last digit. Own bands by 3-day blocks (20 000 draws): O -277..179 (file -285..179), I 44..125 (file 44..124).
- **`later.tsv` again** (X3, O and I, 150 / 250 / 500 / 2 000 ms): equal to four digits, bands within a few $.

## 3. The price of the book
- 1 421 of the walk's 6 188 lots were walked before in the map's run, from the stored hours. Status, age, price and result are the same in all 1 421, though these hours were now downloaded again and thrown away. So `--discard` reads what the store holds, with the lot's own size and side.
- The later moments of outside lots have no second source: their hours are not on the disk. Not checked by me beyond that.
- A trade without a book: the model less the mean of the worst quarter of its volume band's gaps; over 15 % unknown gives «not counted». So far only the means of `later.tsv` use it (22 lots of O, 24 of I): counted again from my own bands and gaps (41 - 108 bps by band), equal to four digits.

## 4. The tables that are not written outside
Step 0 says «stop» for X3 and for the twin on O, so the server holds `step0.tsv`, `main2.tsv`, `later.tsv` and nothing of the answers or the step cut. Both are written by the same binary (ae87364b) on the map run, group I, and there I counted them again:

| I, real price | trades | $ a grid, model / real | band of $ a trade, mine | the reader |
|---|---|---|---|---|
| answer | 222.25 | 345.0328 / 308.6844 | 0.57..2.02 | 0.61..2.02 |
| step under 0.01 % | 88.5 | 275.1102 / 254.6471 | 1.78..4.11 | 1.82..4.14 |
| 0.01 - 0.03 % | 82.25 | 82.6303 / 67.7364 | -0.70..2.38 | -0.65..2.36 |
| 0.03 - 0.1 % | 45.5 | 7.0608 / 6.2421 | -1.23..1.77 | -1.27..1.80 |
| 0.1 % and more | 6 | -19.7685 / -19.9412 | -5.90..-1.60 | -5.90..-1.60 |

Trades and $ equal to four digits, 1.35 % of the lots priced by the gap.

## 5. Broken lines
Nine lines of the reader broken one by one (tree of e426ef1f8, all 73 book tests each time, 0 fail unbroken). Three are caught, six are not:

| broken line | caught by | what stands for it instead |
|---|---|---|
| a trade without a book gets the model without the gap | `groups_costs_and_the_price_of_a_lot_without_a_book` | |
| MAIN 2 with the sign turned | the same, and `the_sale_after_the_exit_counts_the_pairs_of_one_row` | |
| the step of the day before | `groups_costs_and_the_price_of_a_lot_without_a_book` | |
| group I also for an hour that was not armed | **nothing** | group counts equal to mine (§ 2) |
| an order cancelled without a fill frees the deposit at once | **nothing** | 477.5 and 526.5 trades equal |
| the filter on lots by the mark when the order is in | **nothing** | 615.5 and 744.5 fills equal |
| the same filter on the account's orders | **nothing** | trades and $ equal |
| MAIN 2 takes every exit, not only stops | **nothing** | 590.5 and 202 lots equal |
| the band of $ a trade: counts in blocks one day off | **nothing** | the band on the map run (§ 4): right 0.57..2.02, broken so 0.50..2.34, the reader 0.61..2.02 |

All six silent lines are right in the printed tables. The test's coins have no blow on an edge, so a later edit could break them unseen.

## 6. The note
- Every number of its three tables is in the files, md5 of the four files equal, 22 columns and 0 LYNUSDT on four grids. The two cited mutation runs exist and are red, the last one at `same_row`.
- «MAIN 2 -36, § 4b +133»: its explanation holds. My count on the same 3 116 lots: exit + 150 ms -0.55 bps, 250 less 100 ms +11.16 (model +6.43), 100 ms = the stored exit in all.
- **The header «250 ms (= exit + 150)» is true only at the median.** That sale waits for the next print of our exit side: 10 / 50 / 90 % of them stand 63 / 150 / 200 ms after the exit, 54 % not later than 150 ms. In these 54 % alone the two readings are +78.9 and -79.9 $ a grid. So the sign hangs on «the book at a print» against «the book at a clock time», not on the length of the wait.
- The deviation is told openly: X3's step 0 was known to the executor before amendment 1.

## 7. CI, lint, merge
GC and Quality success on the head, the lint budget job too. No new `allow`, no `unwrap` outside tests, `.github` untouched, no Python. Merge without a conflict on master 4aa09d6f4 + `t3/tk1125-regs` 35ae91414 + `t3/tk1125-blow-elsewhere` 329aea8fd; `kb.py check` on that tree: 0 errors, 5 warnings.

## For the critic, no verdict of mine
1. **The sign of step 0 hangs on the account.** O, X3, 5 % and more: the first order sent -36 $ a grid (registered); the first fill takes the deposit +46 $ (506.5 trades); every fill, no deposit, +533 $ in the model before the 0.17 on 615.5 fills, of them +324.5 on 110.75 fills of the event of 4 December and +208.8 on the other 504.75. The registered rule stands; the number is a small rest of a large sum.
2. Each with its own deposit, less 0.17 $ a trade: N +225.90 $ on 162.75 trades, H -169.72 $ on 331.5; the twin N +193.35, H -165.09. A split seen after the fact, not a registered answer.
3. Which of the two later sales is the answer to § 4b (§ 6): the protocol names the first, MAIN 2.

## Remarks, none is a condition
1. `later.tsv` adds the model's difference for lots without a book: 22 lots of O and 24 of I on four grids. Of O's sum at 250 ms they are 12.9 of 133.4 $, at 500 ms -19.9 of 37.5 $. MAIN 2 leaves such lots out. One line in the reading should say so.
2. The twin has only step 0. If it passes, the script ends with an error and says why: loud, but the tables of amendment 1 item 2 are not built.
3. `p95_loss` is the 5 % quantile; the page asks for the worst twentieth, which reads like its mean.
4. The price step is taken on the day of the blow, the engine takes it on the day its window starts.
5. Six tests are missing (§ 5). None of them changes a number of today.

Scope vs owner words: «проверь еще с ебаным шагом цены монеты» - the step cut is right on the map run, not printed outside (step 0 stopped); «не забывай проверять себя в спеке на хуйню» - the twin without our quiet minute is in step 0
Speed first: every recount from stored files, 14 s for the tape marks of one cell; no engine run, the lock not taken, nothing downloaded

LAND t3/tk1125-elsewhere-read 3b1aaed90e43cab58bd5074163346d048fa28808
