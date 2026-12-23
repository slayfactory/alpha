# TK-1125 verifier: the price of a stop by time (PS-1512 part A), 23.12.2026

Branch `t3/tk1125-stop-hole` @ `e1e4cfdcd5aa0eae1dba18d92d3f1bb124cee6f9`. **Verdict: LAND.** Every number I recounted is equal, the word «no hole» stands by the letter and by my own counts. The note's guess why the rows part is wrong; the cause is found (item 3). Five text slips, none turns the word.

Scope vs owner words: «высокое соотношение риск прибыль удобнее держать при сбалансированном стопе» - the count is of stops only, the stop itself is not moved; «запрещено пользоваться пересидкой как взломом системы» - no wait is turned into a rule; «не забывай проверять себя в спеке на хуйню» - item 2 and item 3.
Speed first: stored books, prints and tables only; 11 scripts of 2 - 36 s, two processes on srv, no engine, no lock, no download.

## 1. The two rows recounted
Own decoder of the stored book files (`.bk`, the vendor's messages as the branch stored them), own reader of the prints. The vendor's raw files are no longer on disk, so the step raw file -> `.bk` is not in this check.

| what | mine against theirs |
|---|---|
| stop level, all stops | 2 724 of 2 724 equal |
| arrival (first print through the level + 4 ms), all distinct stops | 700 of 700 equal |
| first book at 0 / 10 / 100 ms, 80 distinct stops, 20 in each of fine / coarse x long / short | 76 priced in both, 4 unknown in both, difference 0 |
| first book at 100 ms, 60 more at random | price, age and status equal, 60 of 60 |
| print at 0 and 100 ms, all known stops | 2 686 of 2 686 equal |
| $ to 0.1 / 0.2 / 0.4 % beyond the stop, 60 books | equal |
| the same walk level by level, not by 14 bands | 0.05 $ a stop off at the mean, 1.35 $ at most; the 80 stops give +67 $ against +64 $ |

Sums from `prices.tsv`, own bootstrap (27 blocks, 40 000 draws):

| ms | first book | print | cap |
|---|---|---|---|
| 10 | -66 [-239..60] | -369 [-681..-105] | -32 |
| 25 | -51 [-269..105] | -398 [-746..-105] | +95 |
| 50 | +30 [-132..189] | -416 [-807..-114] | +199 |
| 100 | **+334 [51..712]** | **-151 [-496..162]** | +519 [252..876] |

Also equal: 250 - 5 000 ms, MACD exits (2 345), long / short / fine / within 10 ms, the depth medians and shares. The first row's +334 $ leans on one block of three days (154 $); without it 180 $. The five tables in git have the md5 of srv.

## 2. The word
- **The reading is honest.** PS-1512 says «the own-side print from the arrival on», the critic's Text 2 says the same and «The word needs both». That is the print. The note says that the choice came after the numbers and gives the row that would turn it.
- **`cap` could not serve as the second row.** It is the first book again, with levels taken out: never better than `first` (0 of 2 686), the same price in 75 % of stops. Its extra 185 $ is a worse base (276 $ worse than `first` at the arrival, 91 $ at 100 ms). A second row must be able to refuse, this one repeats the first.
- **The word holds with size too.** The prints of our side summed until our whole size is filled: +2 $ [-279..261] from the arrival to 100 ms. So it does not hang on the print having no size.
- **It holds for a start 0 - 5 ms after the arrival, not later.** The print row begun later, each against itself 100 ms on: +1 ms -32, +2 ms +71, +5 ms +133 [-100..390], +10 ms +219 [64..395], +25 ms +302 [147..475].
- **«Closed for the stop» is the protocol's own phrase, but stronger than the data.** One row is above zero by its band. Better: «no hole for an order that arrives in 4 ms, no rule is run; the first book's +334 $ stays as a row».

## 3. Why the rows part
**They start at different moments.** The first book is stamped 13 ms after the arrival at the median (up to 25); the print starts at the arrival, in 52 % of stops in its very millisecond. In that gap our side's price falls 298 $ more [88..535]. So the book's base is already the bottom, the print's is not.
- Both read from the stamps of the books, the print gives +168 $ [-54..435] and with our whole size +202 $ [12..422]: the same sign as the book.
- The note's guess («our side's next prints still go lower») is not it: after 100 ms the print moves +20 $ [-45..93].
- One-lot prints are not it: 24 % of the first prints are under 10 $ at the arrival and 23 % at 100 ms, and the sized row says the same.
- What it means: the price goes on falling for about 10 ms after the arrival, then gives back about as much by 100 ms. An order that is there in 4 ms has nothing to wait for. One that is 10 - 15 ms late sells at the bottom. My reading, not a verdict on money.

## 4. The code
| case | in the code | a test that would catch it |
|---|---|---|
| a delay past the stored hour | the next hour's file is asked within 30 s of the edge, the wait is added; past 18 December an error | none for the edge. In this run it decided 1 distinct stop, unknown by age in both counts |
| a book gap | over 2 000 ms = unknown; no break of the chain lies before a stamp in 60 random and 90 unknown rows | yes, for age |
| size not walked fully | the rest is priced 12 % away and flagged; 0 of 223 696 rows | yes |
| a position's month number | the entry is grouped with the month (`job`); 632 of 4 369 numbers are used in more than one month, my levels are equal on all stops | **none**: take `job` out and every test stays green |
| the word from two rows | «a hole» only when both rows say so | **none**: only one row's best is tested |

By reading, no mutant was built. No hole in the code that touches a number.

## 5. CI and counts
GC and Quality are a success on this SHA. Master `c062394da` is inside, the merge is clean, 11 files, nothing foreign, no Python.
2 724 stops = 681 a grid (680 / 681 / 682 / 681); 38 unknown = 11 old books and 23 without a book at every time, 4 more old at 5 s. The sums stand on 2 686 = 671.5 a grid.

## Text slips (no RETURN)
1. «+334 $ ... of 681 stops a grid»: the sum is of 671.5 known stops a grid.
2. «Not checked», first line: replace the guess by item 3.
3. «the rows' difference has no band of its own»: first less print at 100 ms = +485 $ [202..787].
4. «H-506 is closed for the stop»: see item 2.
5. The bank still shows H-506 as «in work»; the label belongs there with this note.

Not checked: the vendor's raw files against the stored ones, the binary's md5, the bands of the side parts, other cells and days.

LAND t3/tk1125-stop-hole e1e4cfdcd5aa0eae1dba18d92d3f1bb124cee6f9
