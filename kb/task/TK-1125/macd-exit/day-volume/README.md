# TK-1125: floor on the coin's 24-hour volume before the blow (count on stored books, no verdict)

Owner words: «в общем то можно срезать дохуищу бессмысленных сделок поставив от 70 лямов дейли вольюм».

| book, $ a phase | all | >= 20 M$ | >= 70 M$ | the trades cut by 70 M$ |
|---|---|---|---|---|
| site book (cell 4034, exit 6/52/21) | +2 278, 2 076 positions, dd 999 | +2 770, 1 865, dd 850 | +2 339, 1 368, dd 797 | -61 on 708 [-1 124..+890] |
| cell 4005 (exit 12/104/42) | +4 088, 1 509, dd 695 | +4 436, 1 352, dd 612 | +3 501, 982, dd 654 | +587 on 527 [-514..+1 596] |

The floor was picked on the same days; the cut trades: October -377, November +111, December +206 (site book). The loss sits below 20 M$ (-492 / -348 $), and in October. All rows: `dayvol.out`, script `dayvol.py`.

Ceiling, owner words: «также можно поставить до 850 лямов. тоже срежет бессмысленные сделки». Above 850 M$: site book 115 positions, +142 $ a phase [-95..+411]; exit 12/104/42 68 positions, +169 $ [-158..+543]; eight coins (IRYS, Q, EVAA, AGT ...). The site shows phase 0 alone. Rows with ceilings 360 - 1 300 M$: `dayvol2.out`.
