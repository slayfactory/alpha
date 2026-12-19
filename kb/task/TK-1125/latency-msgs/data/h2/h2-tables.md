
#### Layer `ca` (`ctrl-live`, month A): account level, V = place + amend (single calls), per part

Unit: messages (counts). Limits: 300 per 10 s, 1 200 per minute. Peak = busiest rolling window of the part, end time UTC. «mix / sym» = the batched bounds (batch calls of up to 5; mixed over the account, per coin).

| part | V10 peak (end) | V60 peak (end) | peak minute: places / amends / cancels | minutes over 1 200 of active | 10-s buckets over 300 of active | cancel weight peak (of 2 400) | V10 batched mix / sym | V60 batched mix / sym |
|---|---|---|---|---|---|---|---|---|
| r3-ph0 | 340 (10-15T12:30) | 1502 (10-23T19:24) | 433 / 1069 / 415 | 5 of 42618 | 1 of 170134 | 712 | 370 / 435 | 343 / 407 |
| r2-ph0 | 342 (10-15T12:30) | 1405 (10-27T00:32) | 344 / 1061 / 326 | 0 of 42428 | 0 of 157864 | 608 | 375 / 430 | 327 / 357 |
| r3-ph250 | 356 (10-23T19:21) | 1585 (10-23T19:21) | 459 / 1126 / 443 | 6 of 42613 | 2 of 169960 | 709 | 395 / 430 | 358 / 405 |
| r2-ph250 | 319 (10-15T12:30) | 1450 (10-27T00:32) | 323 / 1127 / 305 | 0 of 42415 | 0 of 157704 | 616 | 360 / 430 | 333 / 357 |
| r3-ph500 | 378 (10-23T19:21) | 1593 (10-23T19:21) | 513 / 1080 / 486 | 6 of 42623 | 2 of 169961 | 655 | 415 / 440 | 358 / 414 |
| r2-ph500 | 336 (10-23T19:21) | 1405 (10-23T19:21) | 432 / 973 / 410 | 0 of 42420 | 1 of 157655 | 526 | 360 / 405 | 312 / 366 |
| r3-ph750 | 374 (10-23T19:21) | 1563 (10-23T19:21) | 511 / 1052 / 482 | 7 of 42634 | 2 of 169889 | 765 | 420 / 455 | 354 / 421 |
| r2-ph750 | 347 (10-23T19:23) | 1470 (10-23T19:21) | 439 / 1031 / 436 | 0 of 42421 | 2 of 157601 | 638 | 380 / 455 | 334 / 398 |

Both bases on one account at one phase (pair rows, r3 + r2 flows added second by second), month A:

| pair | V10 peak | V60 peak | minutes over 1 200 of active | 10-s buckets over 300 of active |
|---|---|---|---|---|
| r3-ph0+r2-ph0 | 682 | 2876 | 72 of 42619 | 145 of 170198 |
| r3-ph250+r2-ph250 | 669 | 2962 | 61 of 42613 | 138 of 169992 |
| r3-ph500+r2-ph500 | 714 | 2992 | 64 of 42623 | 140 of 170011 |
| r3-ph750+r2-ph750 | 717 | 3032 | 64 of 42634 | 155 of 169923 |

Who carries the peak minute, per part (five coins with the largest share of the account's peak minute; the largest single coin's own peak, for scale), month A:

| part | top coins, share of the peak minute | largest single coin: V60 / V10 |
|---|---|---|
| r3-ph0 | IRYSUSDT 29 %, QUSDT 26 %, AGTUSDT 17 %, ARIAUSDT 15 % | QUSDT 784 / 175 |
| r2-ph0 | QUSDT 52 %, BULLAUSDT 35 %, AINUSDT 13 %, 1000RATSUSDT 0 % | QUSDT 746 / 175 |
| r3-ph250 | AGTUSDT 35 %, QUSDT 25 %, IRYSUSDT 19 %, ARIAUSDT 8 % | QUSDT 730 / 166 |
| r2-ph250 | QUSDT 52 %, BULLAUSDT 35 %, AINUSDT 14 %, 1000RATSUSDT 0 % | QUSDT 758 / 174 |
| r3-ph500 | AGTUSDT 30 %, QUSDT 27 %, IRYSUSDT 22 %, ARIAUSDT 9 % | QUSDT 783 / 175 |
| r2-ph500 | AGTUSDT 33 %, IRYSUSDT 23 %, QUSDT 20 %, ARIAUSDT 12 % | QUSDT 748 / 175 |
| r3-ph750 | AGTUSDT 31 %, QUSDT 28 %, IRYSUSDT 20 %, ARIAUSDT 8 % | QUSDT 802 / 175 |
| r2-ph750 | AGTUSDT 34 %, IRYSUSDT 24 %, QUSDT 19 %, ARIAUSDT 10 % | QUSDT 766 / 175 |

#### Layer `cb` (`ctrl-live`, month B): account level, V = place + amend (single calls), per part

Unit: messages (counts). Limits: 300 per 10 s, 1 200 per minute. Peak = busiest rolling window of the part, end time UTC. «mix / sym» = the batched bounds (batch calls of up to 5; mixed over the account, per coin).

| part | V10 peak (end) | V60 peak (end) | peak minute: places / amends / cancels | minutes over 1 200 of active | 10-s buckets over 300 of active | cancel weight peak (of 2 400) | V10 batched mix / sym | V60 batched mix / sym |
|---|---|---|---|---|---|---|---|---|
| r3-ph0 | 385 (09-20T10:31) | 2013 (09-20T10:32) | 189 / 1824 / 143 | 3 of 36670 | 7 of 127383 | 642 | 420 / 485 | 441 / 523 |
| r2-ph0 | 377 (09-20T10:31) | 1590 (09-20T10:31) | 260 / 1330 / 212 | 2 of 36329 | 2 of 116785 | 433 | 420 / 475 | 352 / 410 |
| r3-ph250 | 374 (09-20T10:31) | 1905 (09-20T10:32) | 194 / 1711 / 144 | 3 of 36626 | 5 of 127088 | 623 | 405 / 430 | 422 / 454 |
| r2-ph250 | 354 (09-20T10:31) | 1581 (09-20T10:31) | 224 / 1357 / 216 | 1 of 36282 | 3 of 116498 | 430 | 390 / 410 | 355 / 378 |
| r3-ph500 | 398 (09-20T10:31) | 1979 (09-20T10:32) | 189 / 1790 / 138 | 3 of 36632 | 5 of 126785 | 614 | 440 / 490 | 437 / 519 |
| r2-ph500 | 388 (09-20T10:31) | 1582 (09-20T10:31) | 239 / 1343 / 194 | 1 of 36271 | 2 of 116177 | 445 | 430 / 475 | 360 / 422 |
| r3-ph750 | 384 (09-20T10:31) | 1925 (09-20T10:32) | 204 / 1721 / 154 | 3 of 36687 | 4 of 127045 | 626 | 420 / 475 | 425 / 512 |
| r2-ph750 | 370 (09-20T10:31) | 1515 (09-20T10:31) | 262 / 1253 / 217 | 1 of 36338 | 2 of 116355 | 391 | 405 / 455 | 343 / 406 |

Both bases on one account at one phase (pair rows, r3 + r2 flows added second by second), month B:

| pair | V10 peak | V60 peak | minutes over 1 200 of active | 10-s buckets over 300 of active |
|---|---|---|---|---|
| r3-ph0+r2-ph0 | 762 | 3569 | 22 of 36670 | 44 of 127439 |
| r3-ph250+r2-ph250 | 709 | 3434 | 29 of 36626 | 67 of 127121 |
| r3-ph500+r2-ph500 | 781 | 3505 | 20 of 36634 | 64 of 126856 |
| r3-ph750+r2-ph750 | 754 | 3392 | 24 of 36687 | 58 of 127097 |

Who carries the peak minute, per part (five coins with the largest share of the account's peak minute; the largest single coin's own peak, for scale), month B:

| part | top coins, share of the peak minute | largest single coin: V60 / V10 |
|---|---|---|
| r3-ph0 | BULLAUSDT 35 %, AKEUSDT 28 %, BRUSDT 27 %, MUSDT 9 % | LUMIAUSDT 712 / 170 |
| r2-ph0 | AKEUSDT 37 %, BULLAUSDT 30 %, BRUSDT 25 %, MUSDT 8 % | QUSDT 698 / 170 |
| r3-ph250 | BULLAUSDT 36 %, AKEUSDT 30 %, BRUSDT 27 %, MUSDT 8 % | QUSDT 1009 / 192 |
| r2-ph250 | AKEUSDT 39 %, BULLAUSDT 29 %, BRUSDT 24 %, MUSDT 9 % | QUSDT 935 / 191 |
| r3-ph500 | BULLAUSDT 36 %, AKEUSDT 29 %, BRUSDT 25 %, MUSDT 10 % | BULLAUSDT 719 / 162 |
| r2-ph500 | AKEUSDT 36 %, BULLAUSDT 31 %, BRUSDT 23 %, MUSDT 10 % | BULLAUSDT 585 / 162 |
| r3-ph750 | BULLAUSDT 35 %, AKEUSDT 29 %, BRUSDT 26 %, MUSDT 10 % | QUSDT 712 / 164 |
| r2-ph750 | AKEUSDT 36 %, BULLAUSDT 31 %, BRUSDT 24 %, MUSDT 9 % | QUSDT 757 / 166 |
