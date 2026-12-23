# TK-1125 verifier: the site's fifth book «Мелкий шаг», `t3/tk1125-site-step` @ 9ae0acb3b (23.12.2026)

Head 9ae0acb3b5abaf76696185496200a96c91ee4406, one commit over master 5db68fa40, 10 files. GC and Quality of the head: success, read by me. The live page is byte for byte the branch's `index.html` (md5 20ff30d7). **Verdict: LAND.** What the branch adds is true; three remarks below, none changes a number by more than 1 %.

Scope vs owner words: «выгрузи пока сделки на сайт и эквити» is done; «я вижу что фильтр монет с говенным шагом чето дал да?» is only half answered on the page (remark 1).
Speed first: stored walk, tape and served files, 3 cores, no engine run, no build, no lock; longest pass 38 s.

## 1. The book is my own count
- Cell 1504 of the all-contracts walk: 5 271 lots, 225 coins with a trade; the step from the stored `ticks.tsv` of the day before the blow, under 0.01 % of the entry price; one 500 $ deposit a grid; exit at the own side's price. Grid 0: 416 fine lots, 7 refused by the deposit, **409 trades, 234 won, drawdown 52.41 $, worst -17.53 $**. The same 409 trades in the served index, none more, none less.
- 404 trades with a book: the $ equal to 1e-14, exit time and price equal. The other 5 have no book at the exit and carry the reader's charge; with one flat charge for all my sum is 986.87 $ against 994.86. Four grids: 407, 405, 404 trades beside 409 = 406.25, drawdown 52.41 in each; my mean 993 $ with the flat charge, theirs 1 000.67.
- The day's own step is used by 7 trades a grid, all of 1 October.
- Against the raw tape, all 409: a print at the limit or beyond it in the ms of the entry 409; a print in the ms of the exit 409; the exit price better than the last print of our own side once, by 0.9 bps. The step counted anew from the prints of the day before puts all 409 on the same side of the border.

## 2. The sheet
Net, trades, won: October 614.69 / 222 / 124, November 281.19 / 84 / 52, December 98.97 / 103 / 58. Long 542.54 / 156 / 91, short 452.32 / 253 / 143. Sharpe 10.37 by UTC days (10.55 by GMT+4 days, as the note says), win rate 57.2 %, profit factor 2.01, worst -17.53. All equal to the page as a browser on Sofia shows it. `volumes.json`: 8 of 8 trades equal to the tape for 24 h and 1 h; two are empty (no full day of tape).
MPP / MPU: the medians +9.48 / -4.11 $ are the served file's. The peak counts every print of the entry's ms, also those before the fill: 30 of 409 trades show a peak too high, by 3 $ at most; from the fill on the median is 9.31 $. The old rule of every tab, not of this branch.

## 3. The texts
There, on the line under the header: the step from the day before, the border found on these days and not proven, the exit stricter than in «4 мс», the mean of four grids (1 001 $, 406, 52 $). Each is true. Remarks:
1. **What the filter gave is not on the page.** The same robot on every contract without the filter: 1 354 $ a grid, 1 139 trades, drawdown 156 $ (coarse steps alone 360 $, 746, 168 $). So the filter does not add money (1 001 against 1 354 $), it cuts the drawdown to a third. Beside «4 мс» (660 $) a reader takes the difference for the filter's, while the list of coins and the exit price differ too. One sentence would do.
2. On one price the two tabs are 1 043 against 652 $ (last print) or 995 against 602 $ (own side): the price moves each by about 49 $, the order stays. The «4 мс» tab itself does not say that its price is the looser one.
3. **Two CTUSDT trades of 1 October (11:45:03 and 11:45:05) say «стакана на выходе нет: взята худшая четверть», and nothing was taken:** the charge is the mean of a volume band, the band "volume not known" holds 5 walked lots, all with a gap of 0, so both stand at the model's price (+10.66 and +5.17 $). At the charge of the other three (93 - 136 bps) the book is 986 - 989 $. The rule is `Charges::at` of `flight.rs`, older than this branch; the stored 1 001 $ has the same lots.

## 4. The other tabs
The 12 963 files of the four older books: md5 equal to the list taken before the export. 239 tick files are new, none of them belongs to a trade of another tab. In `index.html` the styles and the block of the sums are equal to master's; the new button is second, «4 мс» stays the default; the header keeps its height at 1700 and 1366 px, no script error, the four old tabs show their old sums.

## 5. The code
- `flight_lots.rs`: without the new flags nothing moves: the branch's reader on cell 504 gives `lots.tsv` and `grid0.tsv` equal byte for byte to the stored files of «4 мс» (38 s). The filter stands before the deposit, as it must. The test covers the day before, the stand-in, no step, a coarse day before.
- `line4.sh`, `wick_trades_export.py`: glue only, the old book's branch keeps its paths; the header sentence of the old layer is unchanged.
- Master is now 2397ad20d (all-coins landed): no conflict; read in the merged tree, both literals of `FlightArgs` in `mod.rs` carry `all` and the three new fields, `lots::write` has one caller in the new form, `priced` and `taken` keep their form, no flag name twice. It compiles by reading; CI of a merged head has not run.
- The help of `--lots-step-under` says "the price step of the day"; it is the day before.

Not checked: the charge's band for the three other exits without a book; the chart of each trade (two opened); no verdict on the money, that is the critic's.

**Re-check @ 1befb76fe9e9860d91ffc18db090e390bde82855: LAND.** Remarks 1 - 3 and the help are in, the live page is the branch's (md5 0a0ba010), the five indexes are unchanged, the merge is only a merge, GC and Quality success. 1 360 $ is true beside 1 139 trades and 156 $: the reader's own row of cell 1504 on every contract, the same rule as the 1 001 $ it stands beside. In a browser both CTUSDT trades say the charge was not taken, ENA, AGT and Q still say it was. Left, in `site-line.md` only: «986 - 989 $, not 1 001 $» sets the page's one grid against the mean of four; it is 995 → 986 - 989 for the grid and 1 001 → 993 - 995 for the mean.
