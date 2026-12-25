# TK-1125 / H-583: a stop (and a take) that the exchange holds from the start (a look, 26.12.2026)

Owner: «где купить в конце палки так чтобы ебало себе не сломать если что». A look on seen days (1 October - 18 December 2026), two rows and the moments redone by the verifier, the take rows not; no word.

**A stop held by the exchange does not make a wrong stick cheaper in sum: 1 263 $ at 4 ms from the trigger against 1 277 $ of the robot's own stop at the same price; the tail is not better either: by the worst print of that ms, the rule that lands on the book, 883 against 919 $, worst -18.5 against -17.4 $, stops of 10 $ and more 21.5 against 21.2. A held take that sells at the market takes 57 - 193 $ away against the same held stop without it (86 / 134 / 158 $ at 4 ms).**

Thesis. See: the robot's stop leaves 8 ms after the fill at the earliest (4 ms of news, 4 ms of way), 77 of 184.5 stops a grid come within 0.1 s. Do: a reduce-only stop sent together with the entry, held by the exchange (the price cannot reach it without passing our limit). Why: the way of the news is saved. If false: the price comes back inside those milliseconds and the early stop only sells the bottom.

It is false that way: with 0 ms from the trigger the stops cost -910 $, with 1 ms -565, with 2 ms -503, with 4 ms -635, with 8 ms -727, with 20 ms -873. 0 ms is the worst under three price rules; the best at 1 - 2 ms is only the rule «first print after», the bounce's own print; by the last print before or the worst of the ms the best is 8 ms (verifier). How fast an exchange's own trigger acts was not measured and is not promised.

| stops, $ a grid | first print after (this page) | last print before | worst print of that ms |
|---|---|---|---|
| held 0 ms | -910 | -1 095 | -1 088 |
| held 1 ms | -565 | -981 | -1 044 |
| held 2 ms | -503 | -919 | -1 022 |
| held 4 ms | -635 | -878 | -1 015 |
| held 8 ms | -727 | -857 | -926 |
| held 20 ms | -873 | -969 | -992 |
| robot 4 / 4 | -621 | -839 | -979 |

The book says -949 for the robot's stops, worst -17.4: the third rule lands there, this page's does not. On the venue's raw trades (41 coin-days) the order of the moments is the same.

Lots of cell 3404 (one clock), four grids, sum / 4, $ of a 500 $ deposit. Every row but the first is priced by the first print of our side at or after the moment (tape); the first by the book, so it is not comparable with the others. Lots that were not stopped keep their stored result. Take: triggers at + k %, then the market; not there if the price stood beyond it between the order's arrival and the fill.

| row | $ | minuses | stops $ | worst | fall | won | over 7.5: n / $ | 10 and more | without 23.10 | Oct / Nov / Dec |
|---|---|---|---|---|---|---|---|---|---|---|
| live, book price | 949 | -1002 | -949 | -17.4 | 52 | 56 | 33.2 / -350 | 18.5 | 997 | [564, 271, 114] |
| robot: news 4, flight 4 | 1277 | -765 | -621 | -13.6 | 34 | 60 | 21.5 / -200 | 6.2 | 1302 | [768, 303, 205] |
| robot: news 2, flight 2 | 1365 | -699 | -533 | -11.6 | 36 | 63 | 15.8 / -137 | 3.2 | 1381 | [778, 304, 283] |
| robot: news 0, flight 4 | 1263 | -785 | -635 | -11.8 | 38 | 61 | 23.5 / -209 | 4.5 | 1289 | [769, 284, 210] |
| robot: news 4, flight 2 | 1355 | -690 | -543 | -14.4 | 30 | 62 | 16.5 / -149 | 3.0 | 1370 | [787, 312, 255] |
| held stop, 0 ms from trigger | 988 | -940 | -910 | -11.6 | 45 | 54 | 3.0 / -32 | 2.0 | 1029 | [599, 294, 95] |
| held stop, 1 ms from trigger | 1332 | -751 | -565 | -11.0 | 31 | 61 | 10.5 / -94 | 3.0 | 1355 | [775, 315, 243] |
| held stop, 2 ms from trigger | 1395 | -694 | -503 | -12.5 | 36 | 63 | 16.5 / -150 | 4.0 | 1410 | [777, 297, 320] |
| held stop, 4 ms from trigger | 1263 | -785 | -635 | -11.8 | 38 | 61 | 23.5 / -209 | 4.5 | 1289 | [769, 284, 210] |
| held stop, 8 ms from trigger | 1170 | -845 | -727 | -14.9 | 45 | 59 | 20.5 / -213 | 12.2 | 1211 | [691, 313, 166] |
| held stop, 20 ms from trigger | 1025 | -938 | -873 | -19.7 | 43 | 57 | 31.8 / -344 | 17.0 | 1064 | [632, 275, 118] |
| held stop + held take 2 %, 1 ms | 1235 | -718 | -501 | -11.0 | 29 | 62 | 9.5 / -85 | 3.0 | 1245 | [730, 262, 242] |
| held stop + held take 2 %, 2 ms | 1301 | -676 | -454 | -12.5 | 36 | 64 | 16.5 / -150 | 4.0 | 1314 | [729, 246, 326] |
| held stop + held take 2 %, 4 ms | 1177 | -761 | -570 | -11.8 | 35 | 62 | 23.5 / -209 | 4.5 | 1192 | [735, 232, 209] |
| held stop + held take 2 %, 8 ms | 1113 | -799 | -649 | -14.9 | 38 | 61 | 19.5 / -203 | 12.2 | 1129 | [674, 264, 176] |
| held stop + held take 2.5 %, 1 ms | 1171 | -713 | -480 | -11.0 | 29 | 63 | 9.5 / -85 | 3.0 | 1179 | [685, 242, 245] |
| held stop + held take 2.5 %, 2 ms | 1215 | -678 | -434 | -12.5 | 36 | 64 | 15.5 / -141 | 4.0 | 1226 | [676, 220, 319] |
| held stop + held take 2.5 %, 4 ms | 1129 | -756 | -557 | -11.8 | 32 | 62 | 23.5 / -209 | 4.5 | 1140 | [687, 219, 223] |
| held stop + held take 2.5 %, 8 ms | 1064 | -793 | -615 | -14.9 | 34 | 61 | 19.5 / -203 | 12.2 | 1077 | [620, 240, 204] |
| held stop + held take 3 %, 1 ms | 1173 | -710 | -477 | -11.0 | 30 | 63 | 9.5 / -85 | 3.0 | 1178 | [637, 295, 241] |
| held stop + held take 3 %, 2 ms | 1202 | -672 | -451 | -12.5 | 36 | 64 | 15.5 / -142 | 4.0 | 1210 | [629, 269, 304] |
| held stop + held take 3 %, 4 ms | 1105 | -760 | -562 | -11.8 | 38 | 62 | 22.5 / -201 | 4.5 | 1115 | [634, 257, 215] |
| held stop + held take 3 %, 8 ms | 1051 | -803 | -637 | -14.9 | 36 | 61 | 19.5 / -203 | 12.2 | 1062 | [582, 291, 178] |

Rows looked at: 22. Source `/data/tk1125/held-stop/tp3.rs` on srv, 1 minute.

## Documents (search, 26.12.2026, not confirmed by an order)
- Binance USDT futures: no order that places another one on its fill was found in the change log; such lists exist on spot and margin. Stops and takes are held by the exchange as conditional orders.
- Bybit: a take profit as a limit can be sent with the entry, for the filled quantity; when it becomes active is not stated.

## Not checked
- The book at those moments (the tape price of a stop is kinder than the book's: 621 against 949 $ for the robot's own).
- The exchange's trigger delay; a held stop when the entry is filled in parts; the freed deposit.
- A held take as a limit order.
