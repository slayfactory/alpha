# E0 audit: do the fills of one stack exit at one print and price in the stored `ctrl-live` rows?

| part | fills | stacks | stacks of 2+ fills | fills in them | equal exit | arrival legs only | cross-window | unexplained | arrival-taker legs (in 2+ stacks) | late adds | end-of-tape legs | fills touching an opposite open fill | fills in cross-window stacks |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| A-r3-ph0 | 1359 | 758 | 326 | 927 | 326 | 0 | 0 | 0 | 0 (0) | 0 | 0 | 0 | 2 |
| B-r3-ph0 | 1108 | 633 | 276 | 751 | 276 | 0 | 0 | 0 | 0 (0) | 0 | 0 | 0 | 0 |
| A-r3-ph250 | 1440 | 773 | 365 | 1032 | 365 | 0 | 0 | 0 | 1 (0) | 0 | 0 | 0 | 8 |
| B-r3-ph250 | 1188 | 676 | 275 | 787 | 275 | 0 | 0 | 0 | 0 (0) | 0 | 0 | 0 | 12 |
| A-r3-ph500 | 1450 | 765 | 368 | 1053 | 368 | 0 | 0 | 0 | 0 (0) | 0 | 0 | 0 | 6 |
| B-r3-ph500 | 1133 | 651 | 281 | 763 | 281 | 0 | 0 | 0 | 0 (0) | 0 | 0 | 0 | 7 |
| A-r3-ph750 | 1429 | 768 | 351 | 1012 | 351 | 0 | 0 | 0 | 1 (0) | 0 | 0 | 0 | 8 |
| B-r3-ph750 | 1178 | 666 | 282 | 794 | 282 | 0 | 0 | 0 | 0 (0) | 0 | 0 | 0 | 8 |
| A-r2-ph0 | 1526 | 830 | 376 | 1072 | 376 | 0 | 0 | 0 | 0 (0) | 0 | 0 | 0 | 14 |
| B-r2-ph0 | 1242 | 700 | 305 | 847 | 305 | 0 | 0 | 0 | 0 (0) | 0 | 0 | 0 | 8 |
| A-r2-ph250 | 1595 | 836 | 404 | 1163 | 404 | 0 | 0 | 0 | 1 (0) | 0 | 0 | 0 | 23 |
| B-r2-ph250 | 1304 | 720 | 306 | 890 | 306 | 0 | 0 | 0 | 0 (0) | 0 | 0 | 0 | 12 |
| A-r2-ph500 | 1612 | 829 | 411 | 1194 | 411 | 0 | 0 | 0 | 0 (0) | 0 | 0 | 0 | 29 |
| B-r2-ph500 | 1264 | 711 | 315 | 868 | 315 | 0 | 0 | 0 | 0 (0) | 0 | 0 | 0 | 7 |
| A-r2-ph750 | 1576 | 838 | 393 | 1131 | 393 | 0 | 0 | 0 | 1 (0) | 0 | 0 | 0 | 20 |
| B-r2-ph750 | 1307 | 719 | 315 | 903 | 315 | 0 | 0 | 0 | 0 (0) | 0 | 0 | 0 | 10 |
| **total** | 21711 | 11873 | 5349 | 15187 | 5349 | 0 | 0 | 0 | 4 (0) | 0 | 0 | 0 | 174 |

Stacks by number of fills (1, 2, 3, 4, 5+): [6524, 2896, 1236, 788, 429]. A stack = the same-side fills of a coin open at one instant; «equal exit» = the same exit print time and price to the bit.
