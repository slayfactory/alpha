# TK-1125 verifier: `t3/tk1125-site-whole` @ bc69818b6, the book «4 мс» reads cell 504

Head bc69818b65b5c6120d21765f05f87143eb8a5ce1, one commit over the merge base: 5 files, +50 -55, nothing outside the task. GC and Quality: success, read by me. No conflict with master 14409d1cf. The live page is byte for byte the branch's `index.html` (md5 f6e63f36). **Verdict: RETURN, for one false sentence on the owner's page.** Trades, money, all 367 pictures and the other books are clear: the re-check reads the words only.

Scope vs owner words: «выгрузи пока сделки на сайт и эквити» - 367 trades and the curve are served and right. «почему 4 мс ставлю итог 186 денег» - no fault in the sum: without a filter the page says +652 $. A volume filter kept from another book cuts it (from 500 M$ a day: +188 $ on 91 trades, and the page then says «фильтр объёма»). Where his 186 came from I did not establish.
Speed first: stored files and ticks, 3 cores, the replay of all pictures 101 s; the page driven by a browser on Sofia; no build, no engine, no lock.

## 1. To repair
**«сам её не снимает и не переставляет» (`index.html:84`) is false: the robot does take its limit back.** Cell 504 runs with `bl=w`: the order is withdrawn when the wave of its extreme ends (rule P on 6 / 52 / 21). On grid 0, 833 orders were sent: 370 filled, **463 (56 %) ended unfilled at the end of the wave**, half of them within 5.2 s of the arrival, 85 % within 7 s, the longest after 23.5 s. Of the 370 filled, 367 fit the deposit. What the robot does not do is cancel at a new extreme; that is the difference to cell 403. A reader who builds the order from this line leaves it in the book for good, which is another robot with other trades.

Suggested for the page: «на новом краю её не снимает и не переставляет; снимает, когда волна кончилась (слом MACD 6 / 52 / 21), обычно в пределах 7 секунд».

The same words stand in `README.md:23` («no cancel of its own»), `site-line.md:5`, `line4.sh:3` and `wick_trades_export.py:90` («без своего снятия», written into the index as its note; the page does not show it). Say there: no cancel at a new extreme, taken back at the end of the wave (`bl=w`).

Small, no reason alone:
- The line «При задержке 2 мс 1 218 $, 8 мс 573 $, 50 мс 259 $»: the numbers hold (mine 1 216, 573, 262), but the exits differ: 2 / 2, 8 / 4 and 50 / 100 ms. At 50 ms the band crosses zero, [-73..632]. The 4 ms beside it is grid 0 (652), the mean of four grids is 660.
- `line4.sh` lowers the free-disk guard of `export` from 19 to 17 GB, the commit does not say so. `/data` has 19 GB free of 394.

## 2. The book against cell 504, grid 0 (item 2): equal
My own account of the 500 $ from `run/p0/fills.tsv` (370 lots, LYNUSDT out) and `walk.tsv`: 367 kept, the same 367 as the index; entry, exit, price, size and $ equal on each.

| | all | long | short |
|---|---|---|---|
| trades (won) | 367 (187) | 175 (90) | 192 (97) |
| net $ | +651.72 | +421.25 | +230.48 |
| win / loss | 1.67 | 1.96 | 1.44 |
| drawdown $ | 38.88 | 24.78 | 68.05 |
| worst $ | -17.53 | -14.10 | -17.53 |
| Sharpe, page (UTC days) / reader (GMT+4) | 8.26 / 8.41 | 5.95 / 5.76 | 4.75 / 4.39 |

- October +437.65 (181), November +119.49 (91), December +94.58 (95). Without the ten best +395.8.
- Five exits have no live book (four of 1000000BOBUSDT on 5 October, one of QUSDT): the worst quarter is charged, -4.46 $ together, and the page says so on the trade.
- The page's own arithmetic, run in node and read off the live page, gives the same numbers.
- Beside: the cap at our own side's last print gives about +602 $, the next book +669, the model +841.

**The other books are unchanged:** the three indexes are byte-equal to those of my last LAND (8f5e0e16, 0f943f37, 7038fc83), their files are older than this change, their tables show the old sums, the new line is hidden on them.

## 3. The pictures (items 2 and 3): all 367 replayed from the tick store
| what | equal |
|---|---|
| reference price, blow, send, arrival, price, number of rejections | 367 of 367 |
| the send reads the whole ms: no print beyond the limit in it, its last print is a bounce | 331 of 331 sent without a rejection |
| fill | 366; 1000000BOBUSDT row 28 differs in the ms of the fill only |
| drawn stop = the engine's (`lots.tsv`), the BULLA pair of the last RETURN included | 367 |
| exit moment under the drawn stop | 367 |
| kind of the exit | 366; ICNTUSDT row 200 touches the stop in the very ms of the MACD break, same exit |
| prints of the served tape file against the store | 367 |
| the page's own MACD 12 / 104 / 42 from the ticks (the run stores no bars): its break stands 4 ms or more before the book's exit | 27 of 27 tried |

Three by hand, drawn at random, GMT+4:

| row | trade | sent, limit | filled | stop | trigger → exit | exit price, $ (mine) |
|---|---|---|---|---|---|---|
| 13 | AIN long 03.10 | 19:31:01.216, 0.03542 | .338 by a sell at 0.03541 | 0.034667 | MACD 10.875 → 10.882 | 0.037047, +10.45 (0.037050, +10.47) |
| 266 | EVAA long 30.11, rejected once | 11:23:01.364, 10.4133 | 04.055 by a sell at 10.4132 | 10.26461 | MACD 10.375 → 10.387 | 10.84869, +13.99 (10.84771, +13.96) |
| 163 | AIN short 27.10, stop | 17:17:45.042, 0.13995 | 45.048 | 0.142178 | stop 47.082 → 47.086 | 0.143003, -6.79 (0.143000, -6.79) |

## 4. The texts (item 4)
True: the blow, the 2 % bounce, the end of the same ms, the limit at the extreme, rejection and resend, the stop, the exit, grid 1 of 4, the real price, 4 ms (sent to exchange 4 ms on all 367). False: the sentence of section 1. No error in the page's console on five trades, the equity sheet and the three other books.

## Not checked
The exit price of all 367 by my own walk of the books (three by hand; the walk file is the one my line-wait record read); the dark theme; a phone's width; no verdict on the money, that is the critic's.

RETURN t3/tk1125-site-whole bc69818b65b5c6120d21765f05f87143eb8a5ce1
