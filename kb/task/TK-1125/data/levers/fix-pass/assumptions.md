# The assumptions of coin_fit tested one at a time (main selector: top 20, armed 24 h; the base = the 600-s hold)

Owner: «есть еще дебильные допущения саботирующие намеренно страту? как вот этот тайм бейсд?». None of the six is his. Each row = that assumption changed ALONE against the base on the same armed windows; the fit history windows are re-run under the same setting. Vessels of a row = its fills by $ at its own sizes: win > 0, small minus 0 to -5, tail < -5. Sums and counts only; the per-burst lists are the armed episodes where the row changes the most.


## 1. the grid rests on both sides from before the burst (fills on ordinary noise)

| row | usd | change | fills | coins_up_down | wins | small_minus | tails |
|---|---|---|---|---|---|---|---|
| base (the old setting) | 16 766 | 0 | 8533 |  | 6452 / +52,439 | 734 / -1,654 | 1347 / -34,019 |
| arm only the burst side (the side of the last wick) | 7 139 | -9 627 | 10546 | 52 / 74 | 8064 / +48,896 | 925 / -2,176 | 1557 / -39,582 |
| arm only while the coin moves (60-s range >= 30 sigma) | 6 489 | -10 277 | 2597 | 45 / 63 | 1946 / +20,661 | 163 / -354 | 488 / -13,818 |
| arm only while the coin moves (60-s range >= 60 sigma) | 2 386 | -14 380 | 694 | 27 / 73 | 569 / +6,008 | 39 / -92 | 86 / -3,531 |
| burst side only and moving (>= 30 sigma) | 2 070 | -14 696 | 1782 | 34 / 76 | 1273 / +14,034 | 117 / -275 | 392 / -11,689 |
| arm only while the 60-s range >= 0.5 x the distance of rung 1 | 10 331 | -6 435 | 6994 | 32 / 66 | 5155 / +43,178 | 600 / -1,349 | 1239 / -31,497 |
| arm only while the 60-s range >= 1 x the distance of rung 1 | 6 916 | -9 850 | 5455 | 32 / 71 | 3973 / +34,881 | 478 / -1,103 | 1004 / -26,862 |
| arm only while the 60-s range >= 3 x the coin's rest 60-s range | 7 737 | -9 029 | 5613 | 27 / 74 | 4065 / +37,773 | 474 / -997 | 1074 / -29,040 |
| arm only while the 60-s range >= 6 x the coin's rest 60-s range | 6 892 | -9 874 | 3877 | 33 / 73 | 2825 / +29,788 | 258 / -592 | 794 / -22,304 |
| burst side only and the 60-s range >= 1 x the distance of rung 1 | 1 281 | -15 485 | 7799 | 49 / 76 | 5886 / +33,299 | 719 / -1,627 | 1194 / -30,392 |
| burst side only and the 60-s range >= 3 x the coin's rest 60-s range | 3 648 | -13 118 | 5049 | 51 / 75 | 3694 / +31,628 | 413 / -966 | 942 / -27,015 |

### arm only the burst side (the side of the last wick): 843 episodes changed (383 up / 460 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- AKEUSDT|31 | 20.09.2026 18:25:43 | +177 (28) -> +800 (112) | base exits: maker at the target 23, time-out taker 5 | row exits: maker at the target 79, time-out taker 33
- BTRUSDT|21 | 26.08.2026 10:03:49 | +0 (0) -> +584 (82) | base exits:  | row exits: maker at the target 48, time-out taker 34
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> +0 (0) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: 
- BULLAUSDT|5 | 31.01.2026 23:36:03 | +0 (0) -> +503 (33) | base exits:  | row exits: maker at the target 31, time-out taker 2
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- UAIUSDT|16 | 30.07.2026 02:52:00 | -298 (15) -> +0 (0) | base exits: maker at the target 5, time-out taker 10 | row exits: 
- QUSDT|15 | 26.09.2026 12:13:34 | +0 (0) -> -1627 (121) | base exits:  | row exits: maker at the target 86, taker at arming 2, time-out taker 33
- BULLAUSDT|4 | 29.01.2026 08:54:38 | +0 (0) -> -1202 (31) | base exits:  | row exits: maker at the target 13, taker at arming 4, time-out taker 14
- UAIUSDT|31 | 01.11.2026 12:01:41 | +21 (6) -> -1075 (36) | base exits: maker at the target 3, time-out taker 3 | row exits: maker at the target 12, time-out taker 24
- SAGAUSDT|2 | 25.09.2026 03:18:16 | +0 (0) -> -747 (353) | base exits:  | row exits: maker at the target 303, taker at arming 3, time-out taker 47
- AINUSDT|37 | 26.10.2026 17:01:00 | +286 (105) -> -184 (48) | base exits: maker at the target 86, taker at arming 3, time-out taker 16 | row exits: maker at the target 23, time-out taker 25
- NFPUSDT|8 | 30.06.2026 02:36:26 | -180 (76) -> -589 (38) | base exits: maker at the target 29, time-out taker 47 | row exits: maker at the target 18, taker at arming 2, time-out taker 18

### arm only while the coin moves (60-s range >= 30 sigma): 629 episodes changed (216 up / 413 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> +52 (11) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 6, time-out taker 5
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -47 (2) | base exits: maker at the target 85, time-out taker 52 | row exits: time-out taker 2
- AGTUSDT|49 | 16.10.2026 10:23:50 | +0 (0) -> +340 (27) | base exits:  | row exits: maker at the target 14, time-out taker 13
- AINUSDT|41 | 03.11.2026 00:25:20 | -316 (91) -> +24 (9) | base exits: maker at the target 58, taker at arming 2, time-out taker 31 | row exits: maker at the target 3, time-out taker 6
- BULLAUSDT|4 | 29.01.2026 22:25:31 | +0 (0) -> +293 (18) | base exits:  | row exits: maker at the target 17, time-out taker 1
- NFPUSDT|8 | 30.06.2026 02:36:26 | -180 (76) -> +87 (13) | base exits: maker at the target 29, time-out taker 47 | row exits: maker at the target 5, time-out taker 8
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +0 (0) | base exits: maker at the target 22, time-out taker 8 | row exits: 
- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> -356 (26) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 3, time-out taker 23
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> +150 (91) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 86, taker at arming 2, time-out taker 3
- VICUSDT|10 | 03.08.2026 08:58:23 | +2 (2) -> -412 (17) | base exits: maker at the target 1, time-out taker 1 | row exits: maker at the target 5, time-out taker 12
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +68 (6) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 5, time-out taker 1
- TACUSDT|8 | 29.06.2026 16:23:05 | +403 (32) -> +27 (2) | base exits: maker at the target 16, time-out taker 16 | row exits: time-out taker 2

### arm only while the coin moves (60-s range >= 60 sigma): 608 episodes changed (188 up / 420 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> +0 (0) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: 
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> +0 (0) | base exits: maker at the target 20, time-out taker 31 | row exits: 
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +0 (0) | base exits: maker at the target 85, time-out taker 52 | row exits: 
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- AINUSDT|41 | 03.11.2026 00:25:20 | -316 (91) -> +50 (3) | base exits: maker at the target 58, taker at arming 2, time-out taker 31 | row exits: maker at the target 2, time-out taker 1
- BANKUSDT|7 | 27.07.2026 06:19:27 | +116 (17) -> +468 (17) | base exits: maker at the target 9, time-out taker 8 | row exits: maker at the target 17
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +124 (4) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 3, time-out taker 1
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +76 (12) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 7, time-out taker 5
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +0 (0) | base exits: maker at the target 22, time-out taker 8 | row exits: 
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +0 (0) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: 
- AKEUSDT|21 | 13.08.2026 23:53:05 | +479 (46) -> +13 (5) | base exits: maker at the target 40, taker at arming 2, time-out taker 4 | row exits: maker at the target 3, time-out taker 2
- BULLAUSDT|26 | 09.09.2026 16:38:19 | +0 (0) -> -398 (12) | base exits:  | row exits: maker at the target 7, time-out taker 5

### burst side only and moving (>= 30 sigma): 706 episodes changed (252 up / 454 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> +0 (0) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: 
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> +191 (4) | base exits: maker at the target 5, time-out taker 11 | row exits: maker at the target 4
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -47 (2) | base exits: maker at the target 85, time-out taker 52 | row exits: time-out taker 2
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -172 (4) | base exits: maker at the target 20, time-out taker 31 | row exits: time-out taker 4
- BRUSDT|2 | 22.03.2026 01:41:45 | -161 (25) -> +152 (13) | base exits: maker at the target 16, time-out taker 9 | row exits: maker at the target 11, time-out taker 2
- QUSDT|15 | 27.09.2026 18:32:55 | +0 (0) -> -1000 (5) | base exits:  | row exits: time-out taker 5
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +0 (0) | base exits: maker at the target 22, time-out taker 8 | row exits: 
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +0 (0) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: 
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +352 (32) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 17, time-out taker 15
- ESPORTSUSDT|20 | 16.07.2026 09:23:45 | +291 (56) -> -97 (7) | base exits: maker at the target 22, time-out taker 34 | row exits: time-out taker 7
- TACUSDT|8 | 29.06.2026 16:23:05 | +403 (32) -> +17 (2) | base exits: maker at the target 16, time-out taker 16 | row exits: time-out taker 2

### arm only while the 60-s range >= 0.5 x the distance of rung 1: 517 episodes changed (166 up / 351 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- AKEUSDT|17 | 16.07.2026 11:48:08 | +0 (0) -> +414 (40) | base exits:  | row exits: maker at the target 15, time-out taker 25
- AGTUSDT|49 | 16.10.2026 10:23:48 | +0 (0) -> +369 (35) | base exits:  | row exits: maker at the target 21, time-out taker 14
- AINUSDT|41 | 03.11.2026 00:25:20 | -316 (91) -> +25 (28) | base exits: maker at the target 58, taker at arming 2, time-out taker 31 | row exits: maker at the target 15, time-out taker 13
- AGTUSDT|50 | 18.10.2026 04:54:44 | +0 (0) -> +276 (14) | base exits:  | row exits: maker at the target 10, time-out taker 4
- AGTUSDT|32 | 20.07.2026 09:31:31 | -195 (9) -> +17 (3) | base exits: taker at arming 1, time-out taker 8 | row exits: time-out taker 3
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> -178 (5) | base exits: maker at the target 3, time-out taker 5 | row exits: maker at the target 2, time-out taker 3
- UAIUSDT|31 | 01.11.2026 12:01:41 | +21 (6) -> -580 (48) | base exits: maker at the target 3, time-out taker 3 | row exits: maker at the target 18, taker at arming 2, time-out taker 28
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> -272 (52) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 29, time-out taker 23
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +72 (6) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 5, time-out taker 1
- TACUSDT|8 | 29.06.2026 16:23:05 | +403 (32) -> +84 (8) | base exits: maker at the target 16, time-out taker 16 | row exits: maker at the target 2, time-out taker 6
- UAIUSDT|26 | 21.09.2026 18:47:05 | +146 (18) -> -163 (6) | base exits: maker at the target 7, taker at arming 3, time-out taker 8 | row exits: maker at the target 2, time-out taker 4
- TACUSDT|5 | 30.04.2026 20:30:57 | +306 (7) -> +0 (0) | base exits: maker at the target 7 | row exits: 

### arm only while the 60-s range >= 1 x the distance of rung 1: 601 episodes changed (196 up / 405 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- AGTUSDT|49 | 16.10.2026 10:23:50 | +0 (0) -> +413 (29) | base exits:  | row exits: maker at the target 16, time-out taker 13
- AINUSDT|41 | 03.11.2026 00:25:20 | -316 (91) -> +84 (27) | base exits: maker at the target 58, taker at arming 2, time-out taker 31 | row exits: maker at the target 15, time-out taker 12
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- AGTUSDT|50 | 18.10.2026 04:54:42 | +0 (0) -> +272 (13) | base exits:  | row exits: maker at the target 9, time-out taker 4
- AKEUSDT|17 | 17.07.2026 12:14:41 | +0 (0) -> +242 (17) | base exits:  | row exits: maker at the target 3, time-out taker 14
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -271 (44) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 19, time-out taker 25
- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> -746 (44) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 10, time-out taker 34
- TACUSDT|8 | 29.06.2026 16:23:05 | +403 (32) -> +0 (0) | base exits: maker at the target 16, time-out taker 16 | row exits: 
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +72 (6) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 5, time-out taker 1
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> -174 (54) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 33, time-out taker 21
- ARIAUSDT|12 | 02.11.2026 13:02:36 | +362 (171) -> +0 (0) | base exits: maker at the target 106, time-out taker 65 | row exits: 
- AINUSDT|37 | 26.10.2026 17:01:00 | +286 (105) -> -31 (63) | base exits: maker at the target 86, taker at arming 3, time-out taker 16 | row exits: maker at the target 38, time-out taker 25

### arm only while the 60-s range >= 3 x the coin's rest 60-s range: 540 episodes changed (176 up / 364 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- AGTUSDT|49 | 16.10.2026 10:23:48 | +0 (0) -> +369 (35) | base exits:  | row exits: maker at the target 21, time-out taker 14
- AINUSDT|41 | 03.11.2026 00:25:20 | -316 (91) -> +25 (28) | base exits: maker at the target 58, taker at arming 2, time-out taker 31 | row exits: maker at the target 15, time-out taker 13
- AGTUSDT|50 | 18.10.2026 04:54:44 | +0 (0) -> +235 (14) | base exits:  | row exits: maker at the target 9, taker at arming 1, time-out taker 4
- AKEUSDT|17 | 16.07.2026 19:10:34 | +0 (0) -> +218 (31) | base exits:  | row exits: maker at the target 9, time-out taker 22
- BTRUSDT|5 | 01.02.2026 07:28:34 | -210 (24) -> +0 (0) | base exits: maker at the target 9, taker at arming 5, time-out taker 10 | row exits: 
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> -181 (4) | base exits: maker at the target 3, time-out taker 5 | row exits: maker at the target 1, time-out taker 3
- UAIUSDT|31 | 01.11.2026 12:01:41 | +21 (6) -> -507 (31) | base exits: maker at the target 3, time-out taker 3 | row exits: maker at the target 6, taker at arming 1, time-out taker 24
- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> -337 (58) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 38, time-out taker 20
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> -226 (49) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 28, time-out taker 21
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +72 (6) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 5, time-out taker 1
- AINUSDT|37 | 26.10.2026 17:01:00 | +286 (105) -> -79 (51) | base exits: maker at the target 86, taker at arming 3, time-out taker 16 | row exits: maker at the target 24, time-out taker 27
- ARIAUSDT|12 | 02.11.2026 13:02:36 | +362 (171) -> +0 (0) | base exits: maker at the target 106, time-out taker 65 | row exits: 

### arm only while the 60-s range >= 6 x the coin's rest 60-s range: 614 episodes changed (218 up / 396 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +27 (12) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 6, time-out taker 6
- AGTUSDT|49 | 16.10.2026 10:23:50 | +0 (0) -> +413 (29) | base exits:  | row exits: maker at the target 16, time-out taker 13
- AINUSDT|41 | 03.11.2026 00:25:20 | -316 (91) -> +71 (24) | base exits: maker at the target 58, taker at arming 2, time-out taker 31 | row exits: maker at the target 12, time-out taker 12
- NFPUSDT|8 | 30.06.2026 02:36:26 | -180 (76) -> +164 (35) | base exits: maker at the target 29, time-out taker 47 | row exits: maker at the target 17, time-out taker 18
- ARIAUSDT|6 | 05.04.2026 19:11:12 | +0 (0) -> +306 (13) | base exits:  | row exits: maker at the target 13
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -187 (32) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 13, time-out taker 19
- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> -536 (30) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 3, time-out taker 27
- UAIUSDT|31 | 01.11.2026 12:01:41 | +21 (6) -> -515 (28) | base exits: maker at the target 3, time-out taker 3 | row exits: maker at the target 5, taker at arming 1, time-out taker 22
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +72 (6) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 5, time-out taker 1
- TACUSDT|8 | 29.06.2026 16:23:05 | +403 (32) -> +33 (3) | base exits: maker at the target 16, time-out taker 16 | row exits: time-out taker 3
- AGTUSDT|52 | 22.10.2026 17:36:21 | +301 (66) -> -42 (29) | base exits: maker at the target 47, taker at arming 1, time-out taker 18 | row exits: maker at the target 17, time-out taker 12
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +437 (54) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 36, time-out taker 18

### burst side only and the 60-s range >= 1 x the distance of rung 1: 831 episodes changed (339 up / 492 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> +0 (0) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: 
- AKEUSDT|31 | 20.09.2026 18:25:43 | +177 (28) -> +726 (100) | base exits: maker at the target 23, time-out taker 5 | row exits: maker at the target 69, time-out taker 31
- BULLAUSDT|5 | 31.01.2026 16:00:07 | +0 (0) -> +546 (38) | base exits:  | row exits: maker at the target 35, time-out taker 3
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> +169 (4) | base exits: maker at the target 5, time-out taker 11 | row exits: maker at the target 4
- BTRUSDT|21 | 26.08.2026 10:03:49 | +0 (0) -> +441 (70) | base exits:  | row exits: maker at the target 37, time-out taker 33
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- QUSDT|15 | 26.09.2026 12:13:35 | +0 (0) -> -1173 (58) | base exits:  | row exits: maker at the target 39, time-out taker 19
- UAIUSDT|31 | 01.11.2026 12:01:41 | +21 (6) -> -791 (19) | base exits: maker at the target 3, time-out taker 3 | row exits: maker at the target 2, time-out taker 17
- SAGAUSDT|2 | 25.09.2026 03:18:16 | +0 (0) -> -769 (390) | base exits:  | row exits: maker at the target 341, taker at arming 4, time-out taker 45
- BULLAUSDT|4 | 29.01.2026 09:39:07 | +0 (0) -> -729 (68) | base exits:  | row exits: maker at the target 48, taker at arming 6, time-out taker 14
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +0 (0) | base exits: maker at the target 22, time-out taker 8 | row exits: 
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +26 (4) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: time-out taker 4

### burst side only and the 60-s range >= 3 x the coin's rest 60-s range: 822 episodes changed (346 up / 476 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> +0 (0) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: 
- BULLAUSDT|5 | 31.01.2026 16:00:07 | +0 (0) -> +574 (40) | base exits:  | row exits: maker at the target 37, time-out taker 3
- AKEUSDT|31 | 20.09.2026 18:25:43 | +177 (28) -> +727 (100) | base exits: maker at the target 23, time-out taker 5 | row exits: maker at the target 69, time-out taker 31
- BTRUSDT|21 | 26.08.2026 12:18:03 | +0 (0) -> +463 (50) | base exits:  | row exits: maker at the target 30, time-out taker 20
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> -6 (8) | base exits: maker at the target 5, time-out taker 11 | row exits: maker at the target 1, time-out taker 7
- QUSDT|15 | 26.09.2026 12:13:34 | +0 (0) -> -1600 (53) | base exits:  | row exits: maker at the target 30, time-out taker 23
- UAIUSDT|31 | 01.11.2026 12:01:41 | +21 (6) -> -703 (25) | base exits: maker at the target 3, time-out taker 3 | row exits: maker at the target 6, taker at arming 1, time-out taker 18
- BULLAUSDT|4 | 29.01.2026 09:39:07 | +0 (0) -> -656 (74) | base exits:  | row exits: maker at the target 54, taker at arming 6, time-out taker 14
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +0 (0) | base exits: maker at the target 22, time-out taker 8 | row exits: 
- AINUSDT|37 | 26.10.2026 17:01:00 | +286 (105) -> -190 (38) | base exits: maker at the target 86, taker at arming 3, time-out taker 16 | row exits: maker at the target 17, time-out taker 21
- SAGAUSDT|2 | 25.09.2026 03:18:16 | +0 (0) -> -456 (60) | base exits:  | row exits: maker at the target 45, time-out taker 15

## 2. a rung re-arms after its position closed (re-entry into the same falling move)

| row | usd | change | fills | coins_up_down | wins | small_minus | tails |
|---|---|---|---|---|---|---|---|
| base (the old setting) | 16 766 | 0 | 8533 |  | 6452 / +52,439 | 734 / -1,654 | 1347 / -34,019 |
| re-arm cool-down: a rung stays off 60 s after a break exit | 17 486 | 720 | 8559 | 11 / 29 | 6467 / +53,270 | 732 / -1,666 | 1360 / -34,118 |
| re-arm cool-down: a rung stays off 300 s after a break exit | 16 860 | 94 | 8536 | 17 / 35 | 6430 / +53,051 | 738 / -1,683 | 1368 / -34,508 |
| re-arm cool-down: a rung stays off until the price is back at the centre | 17 647 | 881 | 8676 | 8 / 22 | 6569 / +53,865 | 738 / -1,666 | 1369 / -34,552 |
| exit at 10 s if not back + the rung stays off until the price is back at the centre | 9 932 | -6 834 | 14075 | 53 / 69 | 8479 / +39,715 | 3894 / -6,676 | 1702 / -23,107 |
| exit at 30 s if not back + the rung stays off until the price is back at the centre | 12 462 | -4 304 | 12782 | 60 / 59 | 8116 / +44,688 | 2881 / -5,295 | 1785 / -26,930 |
| first fill of an episode only | 1 141 | -15 625 | 563 | 20 / 75 | 412 / +3,091 | 66 / -129 | 85 / -1,821 |
| no re-arm of a rung within the window (one fill per rung and window) | 12 673 | -4 093 | 6698 | 42 / 64 | 4829 / +44,435 | 666 / -1,520 | 1203 / -30,242 |
| one fill per side and window | 2 592 | -14 174 | 3720 | 38 / 80 | 2758 / +16,519 | 377 / -858 | 585 / -13,070 |

### re-arm cool-down: a rung stays off 60 s after a break exit: 67 episodes changed (26 up / 41 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|5 | 31.01.2026 23:36:03 | +0 (0) -> +861 (49) | base exits:  | row exits: maker at the target 47, time-out taker 2
- UAIUSDT|5 | 07.03.2026 08:05:29 | +147 (34) -> +328 (39) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 18, taker at arming 2, time-out taker 19
- UAIUSDT|32 | 07.11.2026 15:22:20 | -389 (34) -> -312 (32) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 9, time-out taker 23
- SWARMSUSDT|6 | 27.04.2026 19:21:23 | -121 (23) -> -75 (23) | base exits: maker at the target 10, time-out taker 13 | row exits: maker at the target 10, time-out taker 13
- BULLAUSDT|6 | 06.02.2026 21:12:58 | +130 (9) -> +174 (15) | base exits: maker at the target 6, time-out taker 3 | row exits: maker at the target 12, time-out taker 3
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +553 (31) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 23, time-out taker 8
- CLOUSDT|23 | 03.09.2026 01:45:08 | -10 (4) -> -151 (14) | base exits: time-out taker 4 | row exits: maker at the target 2, time-out taker 12
- AKEUSDT|33 | 25.09.2026 17:47:37 | +42 (24) -> -10 (21) | base exits: maker at the target 20, time-out taker 4 | row exits: maker at the target 13, time-out taker 8
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +711 (91) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 70, taker at arming 1, time-out taker 20
- AIOTUSDT|17 | 08.08.2026 06:09:33 | +222 (19) -> +179 (20) | base exits: maker at the target 18, time-out taker 1 | row exits: maker at the target 18, taker at arming 1, time-out taker 1
- SIRENUSDT|8 | 16.03.2026 22:36:11 | +124 (69) -> +85 (66) | base exits: maker at the target 39, time-out taker 30 | row exits: maker at the target 36, time-out taker 30
- TAKEUSDT|3 | 11.04.2026 23:31:04 | +0 (0) -> -34 (6) | base exits:  | row exits: time-out taker 6

### re-arm cool-down: a rung stays off 300 s after a break exit: 129 episodes changed (49 up / 80 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|5 | 31.01.2026 17:33:07 | +0 (0) -> +709 (63) | base exits:  | row exits: maker at the target 51, time-out taker 12
- UAIUSDT|5 | 07.03.2026 08:05:29 | +147 (34) -> +396 (34) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 12, taker at arming 2, time-out taker 20
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> -144 (24) | base exits: maker at the target 5, time-out taker 11 | row exits: maker at the target 1, time-out taker 23
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -231 (123) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 74, time-out taker 49
- BULLAUSDT|37 | 31.10.2026 10:01:04 | -106 (14) -> +0 (0) | base exits: maker at the target 3, time-out taker 11 | row exits: 
- ESPORTSUSDT|23 | 30.07.2026 08:51:56 | -256 (21) -> -162 (21) | base exits: maker at the target 1, time-out taker 20 | row exits: maker at the target 2, time-out taker 19
- BLUAIUSDT|30 | 08.08.2026 13:54:50 | +0 (0) -> -359 (29) | base exits:  | row exits: maker at the target 16, time-out taker 13
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +226 (22) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 14, time-out taker 8
- BLUAIUSDT|31 | 10.08.2026 22:45:47 | +0 (0) -> -151 (5) | base exits:  | row exits: maker at the target 2, time-out taker 3
- CLOUSDT|23 | 03.09.2026 01:45:08 | -10 (4) -> -146 (14) | base exits: time-out taker 4 | row exits: maker at the target 2, time-out taker 12
- TAUSDT|15 | 30.05.2026 21:07:56 | +0 (0) -> -82 (29) | base exits:  | row exits: maker at the target 10, time-out taker 19
- ARIAUSDT|12 | 02.11.2026 13:02:36 | +362 (171) -> +280 (156) | base exits: maker at the target 106, time-out taker 65 | row exits: maker at the target 92, time-out taker 64

### re-arm cool-down: a rung stays off until the price is back at the centre: 52 episodes changed (20 up / 32 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|4 | 29.01.2026 21:34:39 | +0 (0) -> +765 (95) | base exits:  | row exits: maker at the target 74, taker at arming 7, time-out taker 14
- BULLAUSDT|5 | 31.01.2026 16:00:01 | +0 (0) -> +719 (67) | base exits:  | row exits: maker at the target 52, taker at arming 1, time-out taker 14
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -278 (137) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 85, time-out taker 52
- BULLAUSDT|37 | 31.10.2026 10:01:04 | -106 (14) -> +0 (0) | base exits: maker at the target 3, time-out taker 11 | row exits: 
- AGTUSDT|17 | 30.04.2026 00:00:34 | +0 (0) -> +57 (10) | base exits:  | row exits: maker at the target 2, time-out taker 8
- SWARMSUSDT|6 | 27.04.2026 19:21:23 | -121 (23) -> -75 (23) | base exits: maker at the target 10, time-out taker 13 | row exits: maker at the target 10, time-out taker 13
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> -533 (11) | base exits: maker at the target 5, time-out taker 11 | row exits: time-out taker 11
- SWARMSUSDT|10 | 28.05.2026 19:05:45 | +0 (0) -> -149 (3) | base exits:  | row exits: time-out taker 3
- BTRUSDT|12 | 20.03.2026 19:42:38 | +0 (0) -> -145 (8) | base exits:  | row exits: maker at the target 2, time-out taker 6
- CLOUSDT|23 | 03.09.2026 01:45:08 | -10 (4) -> -146 (14) | base exits: time-out taker 4 | row exits: maker at the target 2, time-out taker 12
- AIOTUSDT|17 | 08.08.2026 06:09:33 | +222 (19) -> +179 (20) | base exits: maker at the target 18, time-out taker 1 | row exits: maker at the target 18, taker at arming 1, time-out taker 1
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -618 (30) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 11, taker at arming 1, time-out taker 18

### exit at 10 s if not back + the rung stays off until the price is back at the centre: 819 episodes changed (373 up / 446 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- UAIUSDT|32 | 07.11.2026 15:22:20 | -389 (34) -> +372 (34) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 7, taker at arming 1, time-out taker 26
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -10 (90) | base exits: maker at the target 20, time-out taker 31 | row exits: time-out taker 90
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -117 (63) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 4, taker at arming 1, time-out taker 58
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +48 (202) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 15, time-out taker 187
- LUMIAUSDT|8 | 10.10.2026 12:40:54 | -22 (1) -> +418 (78) | base exits: time-out taker 1 | row exits: maker at the target 33, taker at arming 6, time-out taker 39
- ESPORTSUSDT|10 | 16.06.2026 15:24:56 | -266 (52) -> +154 (61) | base exits: maker at the target 25, time-out taker 27 | row exits: maker at the target 20, taker at arming 1, time-out taker 40
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +182 (79) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 27, time-out taker 52
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +0 (0) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: 
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> -75 (101) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 44, taker at arming 2, time-out taker 55
- AKEUSDT|31 | 20.09.2026 18:25:43 | +177 (28) -> -343 (85) | base exits: maker at the target 23, time-out taker 5 | row exits: maker at the target 33, time-out taker 52
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> -7 (2) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: time-out taker 2
- AKEUSDT|21 | 13.08.2026 23:53:05 | +479 (46) -> +111 (29) | base exits: maker at the target 40, taker at arming 2, time-out taker 4 | row exits: maker at the target 1, time-out taker 28

### exit at 30 s if not back + the rung stays off until the price is back at the centre: 751 episodes changed (340 up / 411 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- UAIUSDT|32 | 07.11.2026 15:22:20 | -389 (34) -> +325 (30) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 3, time-out taker 27
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> +134 (88) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 5, time-out taker 83
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +189 (200) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 34, time-out taker 166
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -123 (63) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 5, taker at arming 1, time-out taker 57
- ESPORTSUSDT|10 | 16.06.2026 15:24:56 | -266 (52) -> +140 (59) | base exits: maker at the target 25, time-out taker 27 | row exits: maker at the target 22, taker at arming 1, time-out taker 36
- NFPUSDT|8 | 30.06.2026 02:36:26 | -180 (76) -> +175 (87) | base exits: maker at the target 29, time-out taker 47 | row exits: maker at the target 10, time-out taker 77
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +153 (102) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 38, taker at arming 1, time-out taker 63
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> -354 (96) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 18, taker at arming 2, time-out taker 76
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +413 (77) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 30, time-out taker 47
- AGTUSDT|52 | 22.10.2026 17:36:21 | +301 (66) -> -237 (42) | base exits: maker at the target 47, taker at arming 1, time-out taker 18 | row exits: maker at the target 6, time-out taker 36
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> -58 (10) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: time-out taker 10
- AKEUSDT|21 | 13.08.2026 23:53:05 | +479 (46) -> +15 (2) | base exits: maker at the target 40, taker at arming 2, time-out taker 4 | row exits: time-out taker 2

### first fill of an episode only: 496 episodes changed (135 up / 361 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> +3 (1) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 1
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> +16 (1) | base exits: maker at the target 20, time-out taker 31 | row exits: time-out taker 1
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +30 (1) | base exits: maker at the target 85, time-out taker 52 | row exits: time-out taker 1
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +10 (1) | base exits: maker at the target 3, time-out taker 5 | row exits: maker at the target 1
- UAIUSDT|32 | 07.11.2026 15:22:20 | -389 (34) -> -2 (1) | base exits: maker at the target 9, time-out taker 25 | row exits: time-out taker 1
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> +7 (1) | base exits: maker at the target 5, time-out taker 11 | row exits: time-out taker 1
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +20 (1) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 1
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +15 (1) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 1
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> -15 (1) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: time-out taker 1
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> -12 (1) | base exits: maker at the target 22, time-out taker 8 | row exits: time-out taker 1
- AKEUSDT|21 | 13.08.2026 23:53:05 | +479 (46) -> +12 (1) | base exits: maker at the target 40, taker at arming 2, time-out taker 4 | row exits: maker at the target 1
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +16 (1) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 1

### no re-arm of a rung within the window (one fill per rung and window): 503 episodes changed (216 up / 287 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|5 | 31.01.2026 16:00:01 | +0 (0) -> +532 (44) | base exits:  | row exits: maker at the target 33, taker at arming 1, time-out taker 10
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +58 (50) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 25, time-out taker 25
- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> +174 (16) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 14, taker at arming 1, time-out taker 1
- AINUSDT|28 | 14.09.2026 11:26:16 | +0 (0) -> +374 (27) | base exits:  | row exits: maker at the target 13, time-out taker 14
- UAIUSDT|32 | 07.11.2026 15:22:20 | -389 (34) -> -36 (21) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 6, time-out taker 15
- UAIUSDT|16 | 30.07.2026 02:52:00 | -298 (15) -> +53 (11) | base exits: maker at the target 5, time-out taker 10 | row exits: maker at the target 6, taker at arming 1, time-out taker 4
- BLUAIUSDT|31 | 10.08.2026 22:45:47 | +0 (0) -> -546 (35) | base exits:  | row exits: maker at the target 26, time-out taker 9
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> +148 (28) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 22, time-out taker 6
- PLAYUSDT|21 | 14.05.2026 17:04:07 | +0 (0) -> -416 (14) | base exits:  | row exits: maker at the target 4, time-out taker 10
- LIGHTUSDT|2 | 31.12.2025 18:51:41 | +0 (0) -> -391 (11) | base exits:  | row exits: maker at the target 6, time-out taker 5
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +104 (10) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 9, time-out taker 1
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +394 (49) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 40, taker at arming 1, time-out taker 8

### one fill per side and window: 689 episodes changed (252 up / 437 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +63 (22) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 19, time-out taker 3
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -44 (8) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 3, time-out taker 5
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -133 (19) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 10, time-out taker 9
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> +17 (6) | base exits: maker at the target 5, time-out taker 11 | row exits: time-out taker 6
- UAIUSDT|32 | 07.11.2026 15:22:20 | -389 (34) -> -53 (14) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 13, time-out taker 1
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +85 (16) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 8, time-out taker 8
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +78 (9) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 8, taker at arming 1
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> -160 (9) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 4, time-out taker 5
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> -76 (14) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 9, time-out taker 5
- ESPORTSUSDT|20 | 16.07.2026 09:23:45 | +291 (56) -> -186 (21) | base exits: maker at the target 22, time-out taker 34 | row exits: maker at the target 8, time-out taker 13
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +1 (3) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 1, time-out taker 2

## 3. 500 $ flat on every rung

| row | usd | change | fills | coins_up_down | wins | small_minus | tails |
|---|---|---|---|---|---|---|---|
| base (the old setting) | 16 766 | 0 | 8533 |  | 6452 / +52,439 | 734 / -1,654 | 1347 / -34,019 |
| size grows with depth 1:2:3:4:5 (same notional for a full ladder) | 11 518 | -5 248 | 9302 | 35 / 67 | 6909 / +38,117 | 1362 / -2,593 | 1031 / -24,006 |
| size grows with depth 1:4:9:16:25 (same notional for a full ladder) | 10 427 | -6 339 | 10134 | 39 / 66 | 7539 / +30,079 | 1968 / -2,475 | 627 / -17,177 |

### size grows with depth 1:2:3:4:5 (same notional for a full ladder): 601 episodes changed (216 up / 385 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- AINUSDT|28 | 14.09.2026 11:26:16 | +0 (0) -> +253 (39) | base exits:  | row exits: maker at the target 35, taker at arming 1, time-out taker 3
- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> +338 (100) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 76, taker at arming 3, time-out taker 21
- BEATUSDT|9 | 10.06.2026 23:22:30 | -101 (34) -> +121 (36) | base exits: maker at the target 2, time-out taker 32 | row exits: maker at the target 19, time-out taker 17
- POWERUSDT|8 | 03.03.2026 20:44:25 | +0 (0) -> +164 (101) | base exits:  | row exits: maker at the target 76, taker at arming 1, time-out taker 24
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -329 (51) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 20, time-out taker 31
- BANKUSDT|7 | 27.07.2026 06:19:27 | +116 (17) -> +274 (17) | base exits: maker at the target 9, time-out taker 8 | row exits: maker at the target 9, time-out taker 8
- BLUAIUSDT|31 | 11.08.2026 04:45:07 | +0 (0) -> -720 (62) | base exits:  | row exits: maker at the target 52, time-out taker 10
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +52 (10) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 9, time-out taker 1
- UAIUSDT|31 | 01.11.2026 12:01:41 | +21 (6) -> -351 (23) | base exits: maker at the target 3, time-out taker 3 | row exits: time-out taker 23
- AKEUSDT|27 | 08.09.2026 02:55:08 | +0 (0) -> -364 (30) | base exits:  | row exits: maker at the target 20, taker at arming 1, time-out taker 9
- TACUSDT|8 | 29.06.2026 16:23:05 | +403 (32) -> +58 (14) | base exits: maker at the target 16, time-out taker 16 | row exits: maker at the target 4, time-out taker 10
- AKEUSDT|28 | 11.09.2026 09:02:11 | +0 (0) -> -255 (7) | base exits:  | row exits: maker at the target 2, time-out taker 5

### size grows with depth 1:4:9:16:25 (same notional for a full ladder): 627 episodes changed (229 up / 398 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|5 | 31.01.2026 23:36:03 | +0 (0) -> +415 (40) | base exits:  | row exits: maker at the target 24, time-out taker 16
- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> +457 (100) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 76, taker at arming 3, time-out taker 21
- BEATUSDT|9 | 10.06.2026 23:22:30 | -101 (34) -> +200 (36) | base exits: maker at the target 2, time-out taker 32 | row exits: maker at the target 19, time-out taker 17
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -230 (75) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 30, time-out taker 45
- BANKUSDT|7 | 27.07.2026 06:19:27 | +116 (17) -> +376 (17) | base exits: maker at the target 9, time-out taker 8 | row exits: maker at the target 9, time-out taker 8
- POWERUSDT|8 | 03.03.2026 20:44:25 | +0 (0) -> +189 (101) | base exits:  | row exits: maker at the target 76, taker at arming 1, time-out taker 24
- BLUAIUSDT|31 | 11.08.2026 04:45:07 | +0 (0) -> -748 (62) | base exits:  | row exits: maker at the target 52, time-out taker 10
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +39 (10) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 9, time-out taker 1
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +546 (76) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 53, time-out taker 23
- TACUSDT|8 | 29.06.2026 16:23:05 | +403 (32) -> +25 (14) | base exits: maker at the target 16, time-out taker 16 | row exits: maker at the target 4, time-out taker 10
- AKEUSDT|27 | 08.09.2026 02:55:08 | +0 (0) -> -348 (30) | base exits:  | row exits: maker at the target 20, taker at arming 1, time-out taker 9
- UAIUSDT|31 | 01.11.2026 12:01:41 | +21 (6) -> -315 (23) | base exits: maker at the target 3, time-out taker 3 | row exits: time-out taker 23

## 4. the exit target = the centre fixed at the entry

| row | usd | change | fills | coins_up_down | wins | small_minus | tails |
|---|---|---|---|---|---|---|---|
| base (the old setting) | 16 766 | 0 | 8533 |  | 6452 / +52,439 | 734 / -1,654 | 1347 / -34,019 |
| exit target on the live centre | 16 043 | -723 | 10003 | 55 / 50 | 7429 / +44,339 | 1421 / -2,485 | 1153 / -25,810 |

### exit target on the live centre: 610 episodes changed (262 up / 348 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +447 (210) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 210
- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> +272 (32) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 30, taker at arming 2
- TAKEUSDT|4 | 14.04.2026 14:01:12 | -293 (8) -> +72 (20) | base exits: time-out taker 8 | row exits: maker at the target 15, taker at arming 4, time-out taker 1
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +876 (36) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 35, time-out taker 1
- AINUSDT|39 | 30.10.2026 19:22:53 | -17 (11) -> +342 (57) | base exits: maker at the target 7, time-out taker 4 | row exits: maker at the target 57
- UAIUSDT|26 | 21.09.2026 18:47:05 | +146 (18) -> +493 (18) | base exits: maker at the target 7, taker at arming 3, time-out taker 8 | row exits: maker at the target 15, taker at arming 3
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +89 (90) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 85, taker at arming 1, time-out taker 4
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +14 (10) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 10
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> -172 (40) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 27, taker at arming 2, time-out taker 11
- AKEUSDT|22 | 26.08.2026 15:43:07 | +263 (62) -> -98 (53) | base exits: maker at the target 51, taker at arming 2, time-out taker 9 | row exits: maker at the target 53
- AGTUSDT|52 | 22.10.2026 17:36:21 | +301 (66) -> -40 (49) | base exits: maker at the target 47, taker at arming 1, time-out taker 18 | row exits: maker at the target 43, time-out taker 6
- AKEUSDT|21 | 13.08.2026 23:53:05 | +479 (46) -> +157 (29) | base exits: maker at the target 40, taker at arming 2, time-out taker 4 | row exits: maker at the target 29

## 5. the Kalman gain 0.05 / s and the 1 800-s sigma, the same for every coin

| row | usd | change | fills | coins_up_down | wins | small_minus | tails |
|---|---|---|---|---|---|---|---|
| base (the old setting) | 16 766 | 0 | 8533 |  | 6452 / +52,439 | 734 / -1,654 | 1347 / -34,019 |
| Kalman gain 0.02 / sigma window 600 s | 7 415 | -9 351 | 4796 | 45 / 69 | 3551 / +30,016 | 419 / -1,017 | 826 / -21,585 |
| Kalman gain 0.02 / sigma window 1800 s | 13 792 | -2 974 | 4424 | 43 / 60 | 3280 / +34,544 | 365 / -865 | 779 / -19,886 |
| Kalman gain 0.02 / sigma window 3600 s | 12 768 | -3 998 | 3942 | 54 / 51 | 2895 / +35,779 | 294 / -653 | 753 / -22,359 |
| Kalman gain 0.05 / sigma window 600 s | 13 396 | -3 370 | 8888 | 47 / 60 | 6614 / +50,897 | 819 / -1,857 | 1455 / -35,644 |
| Kalman gain 0.05 / sigma window 3600 s | 16 789 | 23 | 8284 | 56 / 48 | 6244 / +56,540 | 639 / -1,467 | 1401 / -38,284 |
| Kalman gain 0.1 / sigma window 600 s | 13 538 | -3 228 | 14792 | 54 / 52 | 11196 / +68,198 | 1426 / -3,242 | 2170 / -51,419 |
| Kalman gain 0.1 / sigma window 1800 s | 19 231 | 2 465 | 14548 | 56 / 45 | 11327 / +70,518 | 1168 / -2,551 | 2053 / -48,736 |
| Kalman gain 0.1 / sigma window 3600 s | 15 141 | -1 624 | 14294 | 62 / 44 | 10912 / +77,636 | 1127 / -2,531 | 2255 / -59,964 |
| Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 11 307 | -5 459 | 28200 | 52 / 53 | 21492 / +90,862 | 2977 / -6,430 | 3731 / -73,124 |
| Kalman gain 0.02 / sigma window 1800 s, ladder in its own sigma | 14 157 | -2 609 | 10240 | 50 / 55 | 7627 / +55,422 | 939 / -2,118 | 1674 / -39,148 |
| Kalman gain 0.02 / sigma window 3600 s, ladder in its own sigma | 13 148 | -3 618 | 5522 | 58 / 52 | 4055 / +44,669 | 402 / -927 | 1065 / -30,593 |
| Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma | 12 316 | -4 450 | 21290 | 52 / 55 | 16592 / +78,721 | 1849 / -4,283 | 2849 / -62,122 |
| Kalman gain 0.05 / sigma window 3600 s, ladder in its own sigma | 14 522 | -2 243 | 4823 | 50 / 59 | 3568 / +42,541 | 318 / -728 | 937 / -27,291 |
| Kalman gain 0.1 / sigma window 600 s, ladder in its own sigma | 13 112 | -3 654 | 18869 | 53 / 56 | 14514 / +71,175 | 1814 / -4,061 | 2541 / -54,002 |
| Kalman gain 0.1 / sigma window 1800 s, ladder in its own sigma | 17 271 | 505 | 8523 | 55 / 49 | 6569 / +51,865 | 668 / -1,523 | 1286 / -33,071 |
| Kalman gain 0.1 / sigma window 3600 s, ladder in its own sigma | 13 764 | -3 002 | 5013 | 49 / 58 | 3765 / +42,633 | 336 / -745 | 912 / -28,124 |
| Kalman gain and sigma window fitted per coin (9 settings x 4 variants = 36 options) | 16 698 | -68 | 12573 | 67 / 46 | 9372 / +75,422 | 1097 / -2,512 | 2104 / -56,212 |
| Kalman gain and sigma window fitted per coin, the ladder in each setting's own sigma (9 settings x 4 variants = 36 options) | 15 335 | -1 431 | 12433 | 59 / 54 | 9266 / +68,551 | 1182 / -2,661 | 1985 / -50,554 |

### Kalman gain 0.02 / sigma window 600 s: 672 episodes changed (265 up / 407 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|5 | 31.01.2026 16:00:15 | +0 (0) -> +440 (19) | base exits:  | row exits: maker at the target 7, time-out taker 12
- BULLAUSDT|4 | 29.01.2026 22:00:20 | +0 (0) -> +395 (27) | base exits:  | row exits: maker at the target 6, time-out taker 21
- TAKEUSDT|4 | 14.04.2026 14:01:12 | -293 (8) -> +72 (8) | base exits: time-out taker 8 | row exits: maker at the target 4, taker at arming 4
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -54 (72) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 40, time-out taker 32
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -251 (25) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 16, taker at arming 1, time-out taker 8
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -205 (42) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 19, time-out taker 23
- TACUSDT|11 | 07.07.2026 19:17:17 | -156 (2) -> -994 (4) | base exits: time-out taker 2 | row exits: time-out taker 4
- AGTUSDT|52 | 22.10.2026 17:36:21 | +301 (66) -> -378 (13) | base exits: maker at the target 47, taker at arming 1, time-out taker 18 | row exits: maker at the target 1, time-out taker 12
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +127 (36) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 25, time-out taker 11
- BLUAIUSDT|31 | 10.08.2026 22:15:48 | +0 (0) -> -580 (44) | base exits:  | row exits: maker at the target 37, time-out taker 7
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +410 (22) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 14, taker at arming 1, time-out taker 7
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> -37 (5) | base exits: maker at the target 22, time-out taker 8 | row exits: time-out taker 5

### Kalman gain 0.02 / sigma window 1800 s: 625 episodes changed (249 up / 376 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|5 | 31.01.2026 23:36:05 | +0 (0) -> +676 (21) | base exits:  | row exits: maker at the target 10, time-out taker 11
- AINUSDT|41 | 03.11.2026 00:25:20 | -316 (91) -> +139 (41) | base exits: maker at the target 58, taker at arming 2, time-out taker 31 | row exits: maker at the target 35, time-out taker 6
- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> +545 (60) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 50, taker at arming 3, time-out taker 7
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> +101 (7) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 7
- TAKEUSDT|4 | 14.04.2026 14:01:12 | -293 (8) -> +0 (0) | base exits: time-out taker 8 | row exits: 
- BLUAIUSDT|31 | 11.08.2026 06:12:15 | +0 (0) -> -654 (45) | base exits:  | row exits: maker at the target 38, time-out taker 7
- AKEUSDT|21 | 13.08.2026 23:53:05 | +479 (46) -> +150 (17) | base exits: maker at the target 40, taker at arming 2, time-out taker 4 | row exits: maker at the target 10, taker at arming 1, time-out taker 6
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +153 (5) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 3, taker at arming 2
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +651 (36) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 35, time-out taker 1
- TACUSDT|8 | 29.06.2026 16:23:05 | +403 (32) -> +95 (7) | base exits: maker at the target 16, time-out taker 16 | row exits: maker at the target 1, time-out taker 6
- UAIUSDT|26 | 21.09.2026 18:47:05 | +146 (18) -> -132 (4) | base exits: maker at the target 7, taker at arming 3, time-out taker 8 | row exits: maker at the target 2, time-out taker 2

### Kalman gain 0.02 / sigma window 3600 s: 624 episodes changed (241 up / 383 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|5 | 31.01.2026 16:00:15 | +0 (0) -> +1062 (39) | base exits:  | row exits: maker at the target 14, time-out taker 25
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +1361 (37) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 31, time-out taker 6
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -187 (22) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 7, time-out taker 15
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- AINUSDT|41 | 03.11.2026 00:25:20 | -316 (91) -> +25 (27) | base exits: maker at the target 58, taker at arming 2, time-out taker 31 | row exits: maker at the target 20, taker at arming 1, time-out taker 6
- AIOUSDT|6 | 31.07.2026 09:00:10 | +0 (0) -> +279 (4) | base exits:  | row exits: maker at the target 2, time-out taker 2
- EVAAUSDT|23 | 12.07.2026 04:35:23 | +0 (0) -> -847 (4) | base exits:  | row exits: time-out taker 4
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -930 (4) | base exits: maker at the target 85, time-out taker 52 | row exits: time-out taker 4
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +578 (35) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 27, time-out taker 8
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> -695 (12) | base exits: maker at the target 5, time-out taker 11 | row exits: maker at the target 2, time-out taker 10
- ARIAUSDT|12 | 02.11.2026 13:02:36 | +362 (171) -> +0 (0) | base exits: maker at the target 106, time-out taker 65 | row exits: 
- UAIUSDT|31 | 01.11.2026 12:01:41 | +21 (6) -> -302 (15) | base exits: maker at the target 3, time-out taker 3 | row exits: maker at the target 3, time-out taker 12

### Kalman gain 0.05 / sigma window 600 s: 667 episodes changed (317 up / 350 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|5 | 31.01.2026 16:00:01 | +0 (0) -> +1018 (46) | base exits:  | row exits: maker at the target 26, taker at arming 1, time-out taker 19
- BULLAUSDT|4 | 29.01.2026 22:00:20 | +0 (0) -> +745 (84) | base exits:  | row exits: maker at the target 72, taker at arming 3, time-out taker 9
- ESPORTSUSDT|5 | 24.05.2026 22:15:24 | +0 (1) -> +473 (169) | base exits: time-out taker 1 | row exits: maker at the target 105, time-out taker 64
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -5 (140) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 92, time-out taker 48
- AINUSDT|28 | 14.09.2026 11:26:16 | +0 (0) -> +357 (36) | base exits:  | row exits: maker at the target 33, taker at arming 1, time-out taker 2
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -223 (31) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 19, taker at arming 1, time-out taker 11
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> -90 (45) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 34, time-out taker 11
- BLUAIUSDT|31 | 10.08.2026 22:15:48 | +0 (0) -> -730 (71) | base exits:  | row exits: maker at the target 56, taker at arming 1, time-out taker 14
- UAIUSDT|31 | 01.11.2026 12:01:41 | +21 (6) -> -433 (92) | base exits: maker at the target 3, time-out taker 3 | row exits: maker at the target 37, taker at arming 4, time-out taker 51
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +90 (11) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 5, time-out taker 6
- ESPORTSUSDT|20 | 16.07.2026 09:23:45 | +291 (56) -> -128 (58) | base exits: maker at the target 22, time-out taker 34 | row exits: maker at the target 20, time-out taker 38
- HUSDT|8 | 09.06.2026 01:08:58 | -98 (4) -> -503 (8) | base exits: time-out taker 4 | row exits: maker at the target 1, time-out taker 7

### Kalman gain 0.05 / sigma window 3600 s: 620 episodes changed (314 up / 306 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +1720 (64) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 56, time-out taker 8
- BULLAUSDT|5 | 31.01.2026 16:00:01 | +0 (0) -> +1080 (66) | base exits:  | row exits: maker at the target 34, time-out taker 32
- AGTUSDT|49 | 16.10.2026 13:51:38 | +0 (0) -> +549 (40) | base exits:  | row exits: maker at the target 25, time-out taker 15
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- TACUSDT|17 | 23.08.2026 00:21:38 | +0 (0) -> +324 (2) | base exits:  | row exits: time-out taker 2
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -272 (39) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 19, taker at arming 1, time-out taker 19
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -1066 (66) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 25, time-out taker 41
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> -312 (89) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 43, time-out taker 46
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -853 (5) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 1, time-out taker 4
- EVAAUSDT|23 | 12.07.2026 04:35:10 | +0 (0) -> -456 (3) | base exits:  | row exits: time-out taker 3
- BANKUSDT|7 | 27.07.2026 06:19:27 | +116 (17) -> -295 (21) | base exits: maker at the target 9, time-out taker 8 | row exits: maker at the target 9, time-out taker 12
- ARIAUSDT|12 | 02.11.2026 13:02:36 | +362 (171) -> +0 (0) | base exits: maker at the target 106, time-out taker 65 | row exits: 

### Kalman gain 0.1 / sigma window 600 s: 716 episodes changed (406 up / 310 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|5 | 31.01.2026 14:56:01 | +0 (0) -> +908 (79) | base exits:  | row exits: maker at the target 44, taker at arming 1, time-out taker 34
- AINUSDT|28 | 14.09.2026 11:26:09 | +0 (0) -> +582 (65) | base exits:  | row exits: maker at the target 59, taker at arming 2, time-out taker 4
- BULLAUSDT|4 | 30.01.2026 09:56:14 | +0 (0) -> +517 (81) | base exits:  | row exits: maker at the target 67, taker at arming 9, time-out taker 5
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> +996 (81) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 58, time-out taker 23
- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> +197 (39) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 22, time-out taker 17
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- BLUAIUSDT|31 | 10.08.2026 22:15:48 | +0 (0) -> -823 (97) | base exits:  | row exits: maker at the target 56, time-out taker 41
- ESPORTSUSDT|20 | 16.07.2026 09:23:45 | +291 (56) -> -420 (98) | base exits: maker at the target 22, time-out taker 34 | row exits: maker at the target 39, time-out taker 59
- HUSDT|8 | 09.06.2026 01:08:58 | -98 (4) -> -751 (9) | base exits: time-out taker 4 | row exits: maker at the target 1, time-out taker 8
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> -135 (21) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 14, time-out taker 7
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> -360 (78) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 45, taker at arming 3, time-out taker 30
- AINUSDT|37 | 26.10.2026 17:01:00 | +286 (105) -> -230 (92) | base exits: maker at the target 86, taker at arming 3, time-out taker 16 | row exits: maker at the target 50, time-out taker 42

### Kalman gain 0.1 / sigma window 1800 s: 676 episodes changed (380 up / 296 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|5 | 31.01.2026 23:09:49 | +0 (0) -> +1038 (74) | base exits:  | row exits: maker at the target 71, time-out taker 3
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +1266 (59) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 49, time-out taker 10
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +311 (335) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 297, taker at arming 4, time-out taker 34
- AGTUSDT|49 | 16.10.2026 10:23:45 | +0 (0) -> +558 (68) | base exits:  | row exits: maker at the target 50, time-out taker 18
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +1213 (173) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 149, taker at arming 2, time-out taker 22
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> -75 (49) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 25, time-out taker 24
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> -391 (141) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 68, time-out taker 73
- AKEUSDT|4 | 24.02.2026 23:43:23 | +39 (28) -> -379 (32) | base exits: maker at the target 6, taker at arming 5, time-out taker 17 | row exits: maker at the target 10, time-out taker 22
- AINUSDT|37 | 26.10.2026 17:01:00 | +286 (105) -> -79 (153) | base exits: maker at the target 86, taker at arming 3, time-out taker 16 | row exits: maker at the target 126, taker at arming 1, time-out taker 26
- UAIUSDT|31 | 01.11.2026 12:01:41 | +21 (6) -> -304 (42) | base exits: maker at the target 3, time-out taker 3 | row exits: maker at the target 12, time-out taker 30
- BANKUSDT|7 | 27.07.2026 06:19:27 | +116 (17) -> -206 (26) | base exits: maker at the target 9, time-out taker 8 | row exits: maker at the target 11, time-out taker 15

### Kalman gain 0.1 / sigma window 3600 s: 692 episodes changed (390 up / 302 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +1880 (103) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 90, taker at arming 1, time-out taker 12
- BULLAUSDT|5 | 31.01.2026 14:56:01 | +0 (0) -> +908 (140) | base exits:  | row exits: maker at the target 114, taker at arming 3, time-out taker 23
- AGTUSDT|49 | 16.10.2026 10:23:48 | +0 (0) -> +802 (79) | base exits:  | row exits: maker at the target 57, time-out taker 22
- QUSDT|18 | 16.10.2026 19:16:21 | +187 (127) -> +580 (227) | base exits: maker at the target 103, taker at arming 4, time-out taker 20 | row exits: maker at the target 189, taker at arming 8, time-out taker 30
- TUTUSDT|4 | 09.08.2026 11:17:16 | +210 (5) -> +600 (28) | base exits: maker at the target 3, time-out taker 2 | row exits: maker at the target 23, time-out taker 5
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- BULLAUSDT|35 | 27.10.2026 00:48:32 | +0 (0) -> -1051 (107) | base exits:  | row exits: maker at the target 67, time-out taker 40
- AINUSDT|37 | 26.10.2026 17:01:00 | +286 (105) -> -496 (152) | base exits: maker at the target 86, taker at arming 3, time-out taker 16 | row exits: maker at the target 84, time-out taker 68
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> -191 (56) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 41, time-out taker 15
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -1180 (103) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 49, time-out taker 54
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> -416 (158) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 75, time-out taker 83
- BANKUSDT|7 | 27.07.2026 06:19:27 | +116 (17) -> -456 (42) | base exits: maker at the target 9, time-out taker 8 | row exits: maker at the target 22, time-out taker 20

### Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma: 733 episodes changed (368 up / 365 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|5 | 31.01.2026 14:57:23 | +0 (0) -> +987 (125) | base exits:  | row exits: maker at the target 106, taker at arming 5, time-out taker 14
- ESPORTSUSDT|5 | 24.05.2026 22:15:24 | +0 (1) -> +705 (594) | base exits: time-out taker 1 | row exits: maker at the target 432, taker at arming 1, time-out taker 161
- LIGHTUSDT|2 | 31.12.2025 15:39:04 | +0 (0) -> +519 (141) | base exits:  | row exits: maker at the target 77, time-out taker 64
- BULLAUSDT|4 | 30.01.2026 09:44:10 | +0 (0) -> +486 (109) | base exits:  | row exits: maker at the target 92, taker at arming 4, time-out taker 13
- HUSDT|9 | 14.06.2026 20:47:21 | +42 (1) -> +497 (83) | base exits: maker at the target 1 | row exits: maker at the target 69, taker at arming 1, time-out taker 13
- AKEUSDT|31 | 20.09.2026 18:25:43 | +177 (28) -> +601 (277) | base exits: maker at the target 23, time-out taker 5 | row exits: maker at the target 235, taker at arming 6, time-out taker 36
- UAIUSDT|31 | 01.11.2026 12:01:41 | +21 (6) -> -923 (99) | base exits: maker at the target 3, time-out taker 3 | row exits: maker at the target 43, taker at arming 1, time-out taker 55
- ESPORTSUSDT|20 | 16.07.2026 09:23:45 | +291 (56) -> -628 (90) | base exits: maker at the target 22, time-out taker 34 | row exits: maker at the target 27, time-out taker 63
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> -215 (31) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 20, taker at arming 1, time-out taker 10
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +60 (62) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 39, time-out taker 23
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> -394 (127) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 96, time-out taker 31
- HUSDT|8 | 09.06.2026 01:08:58 | -98 (4) -> -682 (46) | base exits: time-out taker 4 | row exits: maker at the target 31, time-out taker 15

### Kalman gain 0.02 / sigma window 1800 s, ladder in its own sigma: 641 episodes changed (316 up / 325 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- ESPORTSUSDT|5 | 24.05.2026 22:15:24 | +0 (1) -> +513 (288) | base exits: time-out taker 1 | row exits: maker at the target 203, time-out taker 85
- TAKEUSDT|4 | 14.04.2026 14:01:12 | -293 (8) -> +121 (21) | base exits: time-out taker 8 | row exits: maker at the target 10, taker at arming 4, time-out taker 7
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -283 (83) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 38, time-out taker 45
- BULLAUSDT|12 | 06.04.2026 00:55:07 | +93 (53) -> +268 (66) | base exits: maker at the target 19, time-out taker 34 | row exits: maker at the target 28, time-out taker 38
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +1132 (98) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 82, taker at arming 4, time-out taker 12
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> -286 (108) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 55, time-out taker 53
- UAIUSDT|26 | 21.09.2026 18:47:05 | +146 (18) -> -307 (16) | base exits: maker at the target 7, taker at arming 3, time-out taker 8 | row exits: maker at the target 4, taker at arming 2, time-out taker 10
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +419 (82) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 57, time-out taker 25
- SIRENUSDT|8 | 16.03.2026 22:36:11 | +124 (69) -> -203 (42) | base exits: maker at the target 39, time-out taker 30 | row exits: maker at the target 15, time-out taker 27
- AKEUSDT|4 | 24.02.2026 23:43:23 | +39 (28) -> -287 (23) | base exits: maker at the target 6, taker at arming 5, time-out taker 17 | row exits: maker at the target 5, time-out taker 18
- APRUSDT|5 | 18.05.2026 17:03:26 | +0 (0) -> -322 (53) | base exits:  | row exits: maker at the target 26, time-out taker 27

### Kalman gain 0.02 / sigma window 3600 s, ladder in its own sigma: 634 episodes changed (284 up / 350 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|5 | 31.01.2026 16:00:02 | +0 (0) -> +1262 (60) | base exits:  | row exits: maker at the target 24, time-out taker 36
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +1347 (59) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 48, taker at arming 1, time-out taker 10
- AINUSDT|41 | 03.11.2026 00:25:20 | -316 (91) -> +100 (51) | base exits: maker at the target 58, taker at arming 2, time-out taker 31 | row exits: maker at the target 39, taker at arming 2, time-out taker 10
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -188 (29) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 9, time-out taker 20
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- TAKEUSDT|4 | 14.04.2026 14:01:12 | -293 (8) -> +29 (15) | base exits: time-out taker 8 | row exits: maker at the target 6, taker at arming 4, time-out taker 5
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -1087 (5) | base exits: maker at the target 85, time-out taker 52 | row exits: time-out taker 5
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> -1 (57) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 42, time-out taker 15
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -1055 (50) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 9, time-out taker 41
- BULLAUSDT|4 | 29.01.2026 07:05:16 | +0 (0) -> -489 (101) | base exits:  | row exits: maker at the target 31, taker at arming 5, time-out taker 65
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +91 (10) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 9, time-out taker 1
- RIVERUSDT|5 | 18.02.2026 00:20:19 | +0 (0) -> -368 (12) | base exits:  | row exits: maker at the target 2, time-out taker 10

### Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma: 727 episodes changed (399 up / 328 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|5 | 31.01.2026 16:00:01 | +0 (0) -> +1079 (85) | base exits:  | row exits: maker at the target 55, time-out taker 30
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -172 (28) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 18, taker at arming 1, time-out taker 9
- LABUSDT|13 | 01.06.2026 07:59:32 | +150 (13) -> +550 (287) | base exits: maker at the target 6, taker at arming 7 | row exits: maker at the target 243, taker at arming 18, time-out taker 26
- LIGHTUSDT|2 | 31.12.2025 15:39:04 | +0 (0) -> +356 (79) | base exits:  | row exits: maker at the target 42, time-out taker 37
- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> +123 (15) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 9, time-out taker 6
- LUMIAUSDT|8 | 10.10.2026 12:40:54 | -22 (1) -> +308 (62) | base exits: time-out taker 1 | row exits: maker at the target 53, taker at arming 2, time-out taker 7
- BLUAIUSDT|31 | 10.08.2026 22:15:36 | +0 (0) -> -922 (205) | base exits:  | row exits: maker at the target 135, time-out taker 70
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> -85 (121) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 99, time-out taker 22
- UAIUSDT|31 | 01.11.2026 12:01:41 | +21 (6) -> -707 (48) | base exits: maker at the target 3, time-out taker 3 | row exits: maker at the target 27, time-out taker 21
- HUSDT|8 | 09.06.2026 01:08:58 | -98 (4) -> -766 (16) | base exits: time-out taker 4 | row exits: maker at the target 6, time-out taker 10
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> -417 (239) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 173, taker at arming 1, time-out taker 65
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> -111 (23) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 16, time-out taker 7

### Kalman gain 0.05 / sigma window 3600 s, ladder in its own sigma: 639 episodes changed (286 up / 353 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +2338 (60) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 53, time-out taker 7
- BULLAUSDT|5 | 31.01.2026 19:19:03 | +0 (0) -> +1331 (43) | base exits:  | row exits: maker at the target 22, time-out taker 21
- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> +305 (38) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 32, time-out taker 6
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -211 (31) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 13, time-out taker 18
- EPICUSDT|5 | 31.07.2026 19:38:06 | -237 (9) -> +0 (0) | base exits: maker at the target 4, time-out taker 5 | row exits: 
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -991 (52) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 19, time-out taker 33
- TUTUSDT|4 | 09.08.2026 11:17:16 | +210 (5) -> -253 (7) | base exits: maker at the target 3, time-out taker 2 | row exits: time-out taker 7
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +38 (13) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 6, time-out taker 7
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -818 (61) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 27, time-out taker 34
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> -208 (61) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 32, time-out taker 28, end of tape 1
- BLUAIUSDT|30 | 08.08.2026 13:55:06 | +0 (0) -> -422 (12) | base exits:  | row exits: maker at the target 3, time-out taker 9

### Kalman gain 0.1 / sigma window 600 s, ladder in its own sigma: 729 episodes changed (387 up / 342 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|5 | 31.01.2026 14:56:01 | +0 (0) -> +906 (80) | base exits:  | row exits: maker at the target 52, taker at arming 2, time-out taker 26
- BULLAUSDT|4 | 29.01.2026 21:34:39 | +0 (0) -> +798 (128) | base exits:  | row exits: maker at the target 106, taker at arming 10, time-out taker 12
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +91 (360) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 287, time-out taker 73
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -181 (24) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 14, taker at arming 1, time-out taker 9
- ARIAUSDT|4 | 27.03.2026 17:03:02 | +0 (0) -> +371 (88) | base exits:  | row exits: maker at the target 76, taker at arming 1, time-out taker 11
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> +945 (312) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 232, time-out taker 80
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> -648 (104) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 70, taker at arming 2, time-out taker 32
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> -28 (96) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 77, taker at arming 1, time-out taker 18
- UAIUSDT|31 | 01.11.2026 12:01:41 | +21 (6) -> -546 (87) | base exits: maker at the target 3, time-out taker 3 | row exits: maker at the target 53, taker at arming 3, time-out taker 31
- TACUSDT|8 | 29.06.2026 16:23:05 | +403 (32) -> -106 (3) | base exits: maker at the target 16, time-out taker 16 | row exits: time-out taker 3
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> -18 (10) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 7, time-out taker 3
- SKYAIUSDT|7 | 21.05.2026 18:05:40 | -79 (56) -> -566 (51) | base exits: maker at the target 35, taker at arming 5, time-out taker 16 | row exits: maker at the target 31, time-out taker 20

### Kalman gain 0.1 / sigma window 1800 s, ladder in its own sigma: 612 episodes changed (302 up / 310 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|5 | 31.01.2026 23:36:03 | +0 (0) -> +1127 (40) | base exits:  | row exits: maker at the target 28, time-out taker 12
- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> +297 (37) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 31, taker at arming 3, time-out taker 3
- AINUSDT|28 | 14.09.2026 11:26:16 | +0 (0) -> +447 (28) | base exits:  | row exits: maker at the target 14, time-out taker 14
- TAKEUSDT|4 | 14.04.2026 14:01:12 | -293 (8) -> +121 (21) | base exits: time-out taker 8 | row exits: maker at the target 9, taker at arming 5, time-out taker 7
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +6 (204) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 151, time-out taker 53
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +808 (27) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 21, time-out taker 6
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> -102 (26) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 14, time-out taker 12
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> -393 (80) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 41, time-out taker 39
- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> -330 (61) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 25, time-out taker 36
- UAIUSDT|31 | 01.11.2026 12:01:41 | +21 (6) -> -326 (30) | base exits: maker at the target 3, time-out taker 3 | row exits: maker at the target 4, time-out taker 26
- RIVERUSDT|5 | 18.02.2026 00:20:19 | +0 (0) -> -325 (14) | base exits:  | row exits: time-out taker 14
- APRUSDT|5 | 18.05.2026 17:03:26 | +0 (0) -> -300 (68) | base exits:  | row exits: maker at the target 42, time-out taker 26

### Kalman gain 0.1 / sigma window 3600 s, ladder in its own sigma: 654 episodes changed (291 up / 363 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +1927 (50) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 45, time-out taker 5
- BULLAUSDT|5 | 31.01.2026 16:00:02 | +0 (0) -> +799 (37) | base exits:  | row exits: maker at the target 20, time-out taker 17
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +358 (71) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 61, taker at arming 1, time-out taker 9
- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> +341 (42) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 36, taker at arming 1, time-out taker 5
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +1156 (70) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 56, taker at arming 1, time-out taker 13
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- BLUAIUSDT|31 | 10.08.2026 22:02:09 | +0 (0) -> -633 (37) | base exits:  | row exits: maker at the target 28, time-out taker 9
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -1065 (66) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 28, time-out taker 38
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> -305 (62) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 31, time-out taker 31
- TUTUSDT|4 | 09.08.2026 11:17:16 | +210 (5) -> -264 (8) | base exits: maker at the target 3, time-out taker 2 | row exits: maker at the target 1, time-out taker 7
- BULLAUSDT|35 | 26.10.2026 23:12:38 | +0 (0) -> -405 (46) | base exits:  | row exits: maker at the target 30, time-out taker 16
- TACUSDT|8 | 29.06.2026 16:23:05 | +403 (32) -> +0 (0) | base exits: maker at the target 16, time-out taker 16 | row exits: 

### Kalman gain and sigma window fitted per coin (9 settings x 4 variants = 36 options): 734 episodes changed (401 up / 333 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|5 | 31.01.2026 14:56:01 | +0 (0) -> +1086 (105) | base exits:  | row exits: maker at the target 89, taker at arming 1, time-out taker 15
- AGTUSDT|49 | 16.10.2026 10:23:48 | +0 (0) -> +802 (79) | base exits:  | row exits: maker at the target 57, time-out taker 22
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +1263 (59) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 49, time-out taker 10
- ESPORTSUSDT|5 | 24.05.2026 22:15:24 | +0 (1) -> +473 (172) | base exits: time-out taker 1 | row exits: maker at the target 107, time-out taker 65
- POWERUSDT|7 | 26.02.2026 14:48:18 | +0 (0) -> +363 (39) | base exits:  | row exits: maker at the target 27, taker at arming 2, time-out taker 10
- AINUSDT|28 | 14.09.2026 11:26:16 | +0 (0) -> +357 (36) | base exits:  | row exits: maker at the target 33, taker at arming 1, time-out taker 2
- BULLAUSDT|35 | 27.10.2026 00:48:32 | +0 (0) -> -1051 (107) | base exits:  | row exits: maker at the target 67, time-out taker 40
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> -251 (86) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 58, time-out taker 28
- AINUSDT|37 | 26.10.2026 17:01:00 | +286 (105) -> -496 (152) | base exits: maker at the target 86, taker at arming 3, time-out taker 16 | row exits: maker at the target 84, time-out taker 68
- BLUAIUSDT|31 | 10.08.2026 22:15:48 | +0 (0) -> -730 (71) | base exits:  | row exits: maker at the target 56, taker at arming 1, time-out taker 14
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +164 (81) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 66, time-out taker 15
- BANKUSDT|7 | 27.07.2026 06:19:27 | +116 (17) -> -456 (42) | base exits: maker at the target 9, time-out taker 8 | row exits: maker at the target 22, time-out taker 20

### Kalman gain and sigma window fitted per coin, the ladder in each setting's own sigma (9 settings x 4 variants = 36 options): 693 episodes changed (367 up / 326 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|5 | 31.01.2026 16:00:02 | +0 (0) -> +1006 (52) | base exits:  | row exits: maker at the target 20, time-out taker 32
- ESPORTSUSDT|5 | 24.05.2026 22:15:24 | +0 (1) -> +600 (582) | base exits: time-out taker 1 | row exits: maker at the target 425, taker at arming 1, time-out taker 156
- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> +341 (42) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 36, taker at arming 1, time-out taker 5
- LIGHTUSDT|2 | 31.12.2025 15:39:04 | +0 (0) -> +519 (141) | base exits:  | row exits: maker at the target 77, time-out taker 64
- AINUSDT|28 | 14.09.2026 11:26:16 | +0 (0) -> +447 (28) | base exits:  | row exits: maker at the target 14, time-out taker 14
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -169 (25) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 15, taker at arming 1, time-out taker 9
- BLUAIUSDT|31 | 10.08.2026 22:15:36 | +0 (0) -> -922 (205) | base exits:  | row exits: maker at the target 135, time-out taker 70
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> -526 (97) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 46, taker at arming 2, time-out taker 49
- BULLAUSDT|4 | 29.01.2026 08:54:38 | +0 (0) -> -590 (139) | base exits:  | row exits: maker at the target 68, taker at arming 4, time-out taker 67
- UAIUSDT|31 | 01.11.2026 12:01:41 | +21 (6) -> -524 (86) | base exits: maker at the target 3, time-out taker 3 | row exits: maker at the target 52, taker at arming 3, time-out taker 31
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> -20 (11) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 3, time-out taker 8
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -870 (205) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 150, time-out taker 55

## 6. the only return reaction of a virtual limit is a 25 % retrace

| row | usd | change | fills | coins_up_down | wins | small_minus | tails |
|---|---|---|---|---|---|---|---|
| base (the old setting) | 16 766 | 0 | 8533 |  | 6452 / +52,439 | 734 / -1,654 | 1347 / -34,019 |
| reaction: turn 10 % | 17 554 | 788 | 8457 | 41 / 21 | 6419 / +52,862 | 696 / -1,552 | 1342 / -33,755 |
| reaction: turn 50 % | 14 690 | -2 076 | 10161 | 39 / 50 | 7506 / +55,762 | 1063 / -2,180 | 1592 / -38,892 |
| return reaction threshold fitted per coin (retrace 10 / 25 / 50 % for the virtual limits; 8 options) | 14 082 | -2 684 | 10284 | 33 / 48 | 7587 / +56,336 | 1084 / -2,247 | 1613 / -40,007 |

### reaction: turn 10 %: 204 episodes changed (126 up / 78 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- ESPORTSUSDT|10 | 16.06.2026 15:24:56 | -266 (52) -> -71 (53) | base exits: maker at the target 25, time-out taker 27 | row exits: maker at the target 25, taker at arming 1, time-out taker 27
- BRUSDT|2 | 22.03.2026 01:41:45 | -161 (25) -> +9 (25) | base exits: maker at the target 16, time-out taker 9 | row exits: maker at the target 16, time-out taker 9
- ICNTUSDT|8 | 06.11.2026 17:55:38 | -17 (39) -> +133 (44) | base exits: maker at the target 20, time-out taker 19 | row exits: maker at the target 23, taker at arming 2, time-out taker 19
- BTRUSDT|10 | 12.03.2026 22:03:00 | -125 (21) -> +12 (1) | base exits: maker at the target 7, time-out taker 14 | row exits: maker at the target 1
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> +316 (89) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 62, time-out taker 27
- UAIUSDT|18 | 04.08.2026 13:35:43 | -173 (5) -> -88 (4) | base exits: maker at the target 1, time-out taker 4 | row exits: maker at the target 1, time-out taker 3
- LIGHTUSDT|10 | 25.10.2026 12:44:15 | -9 (4) -> -159 (4) | base exits: time-out taker 4 | row exits: time-out taker 4
- HEIUSDT|5 | 06.06.2026 10:17:03 | -13 (4) -> -146 (4) | base exits: maker at the target 1, time-out taker 3 | row exits: maker at the target 1, time-out taker 3
- AINUSDT|40 | 01.11.2026 07:13:50 | +188 (48) -> +62 (16) | base exits: maker at the target 41, time-out taker 7 | row exits: maker at the target 9, taker at arming 2, time-out taker 5
- XNYUSDT|13 | 06.06.2026 12:58:52 | -1 (2) -> -108 (6) | base exits: time-out taker 2 | row exits: time-out taker 6
- BRUSDT|14 | 13.08.2026 01:13:45 | +162 (30) -> +114 (30) | base exits: maker at the target 10, time-out taker 20 | row exits: maker at the target 10, time-out taker 20
- TUTUSDT|4 | 09.08.2026 11:17:16 | +210 (5) -> +163 (5) | base exits: maker at the target 3, time-out taker 2 | row exits: maker at the target 3, time-out taker 2

### reaction: turn 50 %: 369 episodes changed (150 up / 219 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- AINUSDT|13 | 11.04.2026 20:55:08 | +150 (50) -> +492 (74) | base exits: maker at the target 38, taker at arming 1, time-out taker 11 | row exits: maker at the target 49, taker at arming 14, time-out taker 11
- ESPORTSUSDT|5 | 24.05.2026 22:15:24 | +0 (1) -> +329 (171) | base exits: time-out taker 1 | row exits: maker at the target 108, time-out taker 63
- QUSDT|18 | 16.10.2026 19:16:21 | +187 (127) -> +458 (102) | base exits: maker at the target 103, taker at arming 4, time-out taker 20 | row exits: maker at the target 85, taker at arming 3, time-out taker 14
- BRUSDT|2 | 22.03.2026 01:41:45 | -161 (25) -> +98 (19) | base exits: maker at the target 16, time-out taker 9 | row exits: maker at the target 16, taker at arming 1, time-out taker 2
- QUSDT|5 | 11.04.2026 23:34:00 | +0 (0) -> +195 (52) | base exits:  | row exits: maker at the target 46, time-out taker 6
- EPICUSDT|5 | 31.07.2026 19:38:06 | -237 (9) -> -44 (10) | base exits: maker at the target 4, time-out taker 5 | row exits: maker at the target 5, time-out taker 5
- APRUSDT|5 | 18.05.2026 17:03:39 | +0 (0) -> -346 (49) | base exits:  | row exits: maker at the target 25, time-out taker 24
- BULLAUSDT|35 | 26.10.2026 23:05:14 | +0 (0) -> -330 (49) | base exits:  | row exits: maker at the target 29, time-out taker 20
- ESPORTSUSDT|6 | 28.05.2026 02:06:21 | +0 (0) -> -294 (55) | base exits:  | row exits: maker at the target 27, time-out taker 28
- 1000000BOBUSDT|7 | 01.10.2026 08:16:32 | +0 (0) -> -279 (25) | base exits:  | row exits: maker at the target 16, taker at arming 1, time-out taker 8
- TACUSDT|5 | 30.04.2026 20:30:57 | +306 (7) -> +30 (2) | base exits: maker at the target 7 | row exits: maker at the target 2
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +537 (89) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 67, taker at arming 4, time-out taker 18

### return reaction threshold fitted per coin (retrace 10 / 25 / 50 % for the virtual limits; 8 options): 319 episodes changed (126 up / 193 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- ESPORTSUSDT|5 | 24.05.2026 22:15:24 | +0 (1) -> +329 (171) | base exits: time-out taker 1 | row exits: maker at the target 108, time-out taker 63
- QUSDT|18 | 16.10.2026 19:16:21 | +187 (127) -> +458 (102) | base exits: maker at the target 103, taker at arming 4, time-out taker 20 | row exits: maker at the target 85, taker at arming 3, time-out taker 14
- QUSDT|5 | 11.04.2026 23:34:00 | +0 (0) -> +195 (52) | base exits:  | row exits: maker at the target 46, time-out taker 6
- EPICUSDT|5 | 31.07.2026 19:38:06 | -237 (9) -> -44 (10) | base exits: maker at the target 4, time-out taker 5 | row exits: maker at the target 5, time-out taker 5
- DODOXUSDT|13 | 12.11.2026 21:13:25 | +0 (0) -> +184 (95) | base exits:  | row exits: maker at the target 67, time-out taker 28
- BRUSDT|2 | 22.03.2026 01:41:45 | -161 (25) -> +9 (25) | base exits: maker at the target 16, time-out taker 9 | row exits: maker at the target 16, time-out taker 9
- APRUSDT|5 | 18.05.2026 17:03:39 | +0 (0) -> -346 (49) | base exits:  | row exits: maker at the target 25, time-out taker 24
- BULLAUSDT|35 | 26.10.2026 23:05:14 | +0 (0) -> -330 (49) | base exits:  | row exits: maker at the target 29, time-out taker 20
- ESPORTSUSDT|6 | 28.05.2026 02:06:21 | +0 (0) -> -294 (55) | base exits:  | row exits: maker at the target 27, time-out taker 28
- 1000000BOBUSDT|7 | 01.10.2026 08:16:32 | +0 (0) -> -279 (25) | base exits:  | row exits: maker at the target 16, taker at arming 1, time-out taker 8
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +537 (89) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 67, taker at arming 4, time-out taker 18
- ARIAUSDT|12 | 02.11.2026 13:02:36 | +362 (171) -> +144 (190) | base exits: maker at the target 106, time-out taker 65 | row exits: maker at the target 160, taker at arming 5, time-out taker 25

## 7. every stop lies inside the coin's own ladder (the stops of the exit family are shallower than rung 5)

| row | usd | change | fills | coins_up_down | wins | small_minus | tails |
|---|---|---|---|---|---|---|---|
| base (the old setting) | 16 766 | 0 | 8533 |  | 6452 / +52,439 | 734 / -1,654 | 1347 / -34,019 |
| hard stop 4 sigma | -9 282 | -26 048 | 21479 | 19 / 93 | 6939 / +49,693 | 11230 / -28,539 | 3310 / -30,436 |
| hard stop 8 sigma | -6 966 | -23 732 | 16732 | 31 / 82 | 7019 / +57,398 | 4655 / -13,978 | 5058 / -50,386 |
| hard stop 16 sigma | -18 751 | -35 517 | 13741 | 26 / 82 | 6832 / +59,935 | 1578 / -4,381 | 5331 / -74,305 |
| price stop 1 x the fill's own distance from the centre past the fill | -27 799 | -44 565 | 12035 | 28 / 77 | 6357 / +53,845 | 1383 / -3,976 | 4295 / -77,668 |
| price stop 2 x the fill's own distance from the centre past the fill | -27 653 | -44 419 | 10566 | 20 / 76 | 6315 / +52,053 | 857 / -1,921 | 3394 / -77,786 |
| side stop at 1.25 x the depth of the deepest rung (from the centre) | -42 060 | -58 826 | 11509 | 28 / 63 | 6106 / +51,056 | 1052 / -2,572 | 4351 / -90,544 |
| side stop at 1.5 x the depth of the deepest rung (from the centre) | -26 325 | -43 091 | 10826 | 35 / 56 | 6366 / +54,131 | 900 / -2,064 | 3560 / -78,393 |
| side stop at 1.5 x the deepest rung + the rung stays off until the price is back at the centre | -5 523 | -22 289 | 9795 | 30 / 61 | 6394 / +54,873 | 863 / -1,955 | 2538 / -58,441 |
| price stop 1 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 3 328 | -13 438 | 8291 | 39 / 78 | 5203 / +37,160 | 1105 / -2,863 | 1983 / -30,969 |
| price stop 2 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 4 239 | -12 527 | 8134 | 35 / 74 | 5614 / +42,969 | 782 / -1,865 | 1738 / -36,865 |

### hard stop 4 sigma: 728 episodes changed (213 up / 515 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|5 | 31.01.2026 23:36:03 | +0 (0) -> +447 (122) | base exits:  | row exits: maker at the target 27, time-out taker 4, hard stop taker 91
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -125 (168) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 29, time-out taker 7, hard stop taker 132
- ESPORTSUSDT|10 | 16.06.2026 15:24:56 | -266 (52) -> +71 (15) | base exits: maker at the target 25, time-out taker 27 | row exits: maker at the target 6, hard stop taker 9
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -256 (105) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 17, hard stop taker 88
- ARIAUSDT|6 | 04.04.2026 20:26:15 | +0 (0) -> +299 (32) | base exits:  | row exits: maker at the target 13, hard stop taker 19
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> -11 (30) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 7, taker at arming 1, hard stop taker 22
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> -417 (95) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 13, hard stop taker 82
- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> -787 (228) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 20, time-out taker 6, hard stop taker 202
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> -137 (124) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 25, hard stop taker 99
- ESPORTSUSDT|20 | 16.07.2026 09:23:45 | +291 (56) -> -397 (165) | base exits: maker at the target 22, time-out taker 34 | row exits: maker at the target 16, time-out taker 5, hard stop taker 144
- ZEREBROUSDT|19 | 20.06.2026 10:00:12 | +141 (11) -> -533 (125) | base exits: maker at the target 8, time-out taker 3 | row exits: maker at the target 3, time-out taker 2, hard stop taker 120

### hard stop 8 sigma: 723 episodes changed (241 up / 482 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|5 | 31.01.2026 23:36:03 | +0 (0) -> +442 (89) | base exits:  | row exits: maker at the target 30, time-out taker 5, hard stop taker 54
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -129 (137) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 35, time-out taker 13, hard stop taker 89
- UAIUSDT|32 | 07.11.2026 15:22:20 | -389 (34) -> -56 (77) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 8, time-out taker 15, hard stop taker 54
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -246 (84) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 21, hard stop taker 63
- AINUSDT|41 | 03.11.2026 00:25:20 | -316 (91) -> +0 (0) | base exits: maker at the target 58, taker at arming 2, time-out taker 31 | row exits: 
- BASUSDT|12 | 24.06.2026 15:50:15 | +79 (15) -> -3959 (263) | base exits: maker at the target 9, time-out taker 6 | row exits: maker at the target 6, time-out taker 2, hard stop taker 255
- AKEUSDT|11 | 16.04.2026 10:04:13 | +153 (17) -> -986 (109) | base exits: maker at the target 16, time-out taker 1 | row exits: maker at the target 13, hard stop taker 96
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +1 (53) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 20, hard stop taker 33
- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> -740 (173) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 23, time-out taker 16, hard stop taker 134
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +44 (16) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 8, hard stop taker 8
- BULLAUSDT|35 | 26.10.2026 23:05:10 | +0 (0) -> -613 (121) | base exits:  | row exits: maker at the target 25, time-out taker 6, hard stop taker 90

### hard stop 16 sigma: 673 episodes changed (237 up / 436 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- ARIAUSDT|6 | 04.04.2026 20:26:15 | +0 (0) -> +335 (23) | base exits:  | row exits: maker at the target 17, time-out taker 1, hard stop taker 5
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> -64 (17) | base exits: maker at the target 3, time-out taker 5 | row exits: maker at the target 6, time-out taker 1, hard stop taker 10
- BTRUSDT|5 | 01.02.2026 07:28:34 | -210 (24) -> +100 (27) | base exits: maker at the target 9, taker at arming 5, time-out taker 10 | row exits: maker at the target 11, time-out taker 7, hard stop taker 9
- AINUSDT|41 | 03.11.2026 00:25:20 | -316 (91) -> -9 (9) | base exits: maker at the target 58, taker at arming 2, time-out taker 31 | row exits: maker at the target 4, hard stop taker 5
- ICNTUSDT|8 | 06.11.2026 17:55:38 | -17 (39) -> +288 (64) | base exits: maker at the target 20, time-out taker 19 | row exits: maker at the target 21, taker at arming 2, time-out taker 12, hard stop taker 29
- UAIUSDT|16 | 30.07.2026 02:52:00 | -298 (15) -> +0 (0) | base exits: maker at the target 5, time-out taker 10 | row exits: 
- AGTUSDT|51 | 20.10.2026 12:14:05 | -202 (18) -> -8975 (360) | base exits: maker at the target 4, time-out taker 14 | row exits: maker at the target 5, time-out taker 2, hard stop taker 353
- BASUSDT|12 | 24.06.2026 15:50:15 | +79 (15) -> -3675 (207) | base exits: maker at the target 9, time-out taker 6 | row exits: maker at the target 9, time-out taker 2, hard stop taker 196
- RIVERUSDT|5 | 18.02.2026 00:20:19 | +0 (0) -> -2699 (215) | base exits:  | row exits: maker at the target 7, hard stop taker 208
- BEATUSDT|9 | 10.06.2026 23:22:30 | -101 (34) -> -1507 (184) | base exits: maker at the target 2, time-out taker 32 | row exits: maker at the target 5, time-out taker 19, hard stop taker 160
- JCTUSDT|18 | 14.06.2026 10:29:48 | +70 (10) -> -1286 (161) | base exits: maker at the target 2, time-out taker 8 | row exits: maker at the target 2, time-out taker 8, hard stop taker 151
- ARIAUSDT|12 | 02.11.2026 13:02:36 | +362 (171) -> -746 (274) | base exits: maker at the target 106, time-out taker 65 | row exits: maker at the target 124, time-out taker 30, hard stop taker 120

### price stop 1 x the fill's own distance from the centre past the fill: 561 episodes changed (173 up / 388 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> -4 (39) | base exits: maker at the target 5, time-out taker 11 | row exits: maker at the target 5, time-out taker 18, hard stop taker 16
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> -105 (12) | base exits: maker at the target 3, time-out taker 5 | row exits: maker at the target 6, time-out taker 1, hard stop taker 5
- BTRUSDT|5 | 01.02.2026 07:28:34 | -210 (24) -> +62 (26) | base exits: maker at the target 9, taker at arming 5, time-out taker 10 | row exits: maker at the target 11, time-out taker 7, hard stop taker 8
- EPICUSDT|5 | 31.07.2026 19:38:06 | -237 (9) -> +0 (0) | base exits: maker at the target 4, time-out taker 5 | row exits: 
- AKEUSDT|23 | 28.08.2026 01:29:54 | -232 (17) -> +0 (0) | base exits: maker at the target 8, time-out taker 9 | row exits: 
- PLAYUSDT|25 | 25.05.2026 04:58:06 | +0 (0) -> +231 (25) | base exits:  | row exits: maker at the target 20, taker at arming 2, time-out taker 1, hard stop taker 2
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -7084 (243) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 20, taker at arming 1, hard stop taker 222
- AKEUSDT|19 | 23.07.2026 22:22:44 | +307 (237) -> -4263 (890) | base exits: maker at the target 220, taker at arming 7, time-out taker 10 | row exits: maker at the target 124, time-out taker 13, hard stop taker 753
- ZEREBROUSDT|8 | 04.05.2026 02:01:51 | +2 (5) -> -4464 (195) | base exits: time-out taker 5 | row exits: time-out taker 4, hard stop taker 191
- AGTUSDT|51 | 20.10.2026 12:14:05 | -202 (18) -> -4315 (143) | base exits: maker at the target 4, time-out taker 14 | row exits: maker at the target 5, time-out taker 10, hard stop taker 128
- BASUSDT|12 | 24.06.2026 15:50:15 | +79 (15) -> -1992 (79) | base exits: maker at the target 9, time-out taker 6 | row exits: maker at the target 9, time-out taker 4, hard stop taker 66
- 1000000BOBUSDT|6 | 06.09.2026 17:15:30 | -29 (6) -> -1987 (98) | base exits: time-out taker 6 | row exits: taker at arming 4, time-out taker 7, hard stop taker 87

### price stop 2 x the fill's own distance from the centre past the fill: 456 episodes changed (144 up / 312 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- ARIAUSDT|6 | 04.04.2026 20:26:15 | +0 (0) -> +295 (19) | base exits:  | row exits: maker at the target 17, time-out taker 1, hard stop taker 1
- PLAYUSDT|24 | 23.05.2026 17:54:30 | +0 (0) -> +243 (30) | base exits:  | row exits: maker at the target 29, time-out taker 1
- PLAYUSDT|25 | 25.05.2026 04:58:06 | +0 (0) -> +239 (23) | base exits:  | row exits: maker at the target 20, taker at arming 2, time-out taker 1
- ARIAUSDT|4 | 27.03.2026 21:23:09 | +0 (0) -> +219 (43) | base exits:  | row exits: maker at the target 34, time-out taker 4, hard stop taker 5
- VELVETUSDT|12 | 07.07.2026 16:37:34 | +0 (0) -> +195 (11) | base exits:  | row exits: maker at the target 6, time-out taker 5
- ESPORTSUSDT|23 | 30.07.2026 08:51:56 | -256 (21) -> -97 (22) | base exits: maker at the target 1, time-out taker 20 | row exits: maker at the target 1, time-out taker 20, hard stop taker 1
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> -7886 (530) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 97, taker at arming 2, time-out taker 5, hard stop taker 426
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -7119 (218) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 19, taker at arming 1, time-out taker 6, hard stop taker 192
- AKEUSDT|19 | 23.07.2026 22:22:44 | +307 (237) -> -2777 (517) | base exits: maker at the target 220, taker at arming 7, time-out taker 10 | row exits: maker at the target 138, time-out taker 15, hard stop taker 364
- TRADOORUSDT|11 | 29.04.2026 21:48:27 | +16 (5) -> -2390 (152) | base exits: time-out taker 5 | row exits: maker at the target 3, time-out taker 2, hard stop taker 147
- QUSDT|18 | 16.10.2026 19:16:21 | +187 (127) -> -2083 (259) | base exits: maker at the target 103, taker at arming 4, time-out taker 20 | row exits: maker at the target 112, taker at arming 3, time-out taker 9, hard stop taker 135
- AKEUSDT|17 | 16.07.2026 19:10:33 | +0 (0) -> -2015 (95) | base exits:  | row exits: maker at the target 17, time-out taker 19, hard stop taker 59

### side stop at 1.25 x the depth of the deepest rung (from the centre): 415 episodes changed (142 up / 273 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> -76 (12) | base exits: maker at the target 3, time-out taker 5 | row exits: maker at the target 5, time-out taker 2, hard stop taker 5
- AINUSDT|28 | 14.09.2026 11:26:37 | +0 (0) -> +273 (37) | base exits:  | row exits: maker at the target 34, time-out taker 3
- EPICUSDT|5 | 31.07.2026 19:38:06 | -237 (9) -> +0 (0) | base exits: maker at the target 4, time-out taker 5 | row exits: 
- VELVETUSDT|12 | 07.07.2026 16:37:34 | +0 (0) -> +215 (11) | base exits:  | row exits: maker at the target 6, time-out taker 5
- ICNTUSDT|8 | 06.11.2026 17:55:38 | -17 (39) -> +197 (72) | base exits: maker at the target 20, time-out taker 19 | row exits: maker at the target 23, taker at arming 2, time-out taker 6, hard stop taker 41
- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> +0 (0) | base exits: maker at the target 8, time-out taker 12 | row exits: 
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> -9702 (689) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 93, taker at arming 2, time-out taker 5, hard stop taker 589
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -7000 (219) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 17, taker at arming 1, time-out taker 4, hard stop taker 197
- ESPORTSUSDT|18 | 11.07.2026 04:19:10 | -89 (12) -> -6099 (200) | base exits: maker at the target 4, time-out taker 8 | row exits: maker at the target 5, time-out taker 5, hard stop taker 190
- ZEREBROUSDT|8 | 04.05.2026 02:01:51 | +2 (5) -> -5836 (308) | base exits: time-out taker 5 | row exits: time-out taker 2, hard stop taker 306
- TRADOORUSDT|11 | 29.04.2026 21:48:27 | +16 (5) -> -4177 (313) | base exits: time-out taker 5 | row exits: maker at the target 3, hard stop taker 310
- BASUSDT|12 | 24.06.2026 15:50:15 | +79 (15) -> -3433 (175) | base exits: maker at the target 9, time-out taker 6 | row exits: maker at the target 8, time-out taker 6, hard stop taker 161

### side stop at 1.5 x the depth of the deepest rung (from the centre): 376 episodes changed (148 up / 228 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> +286 (29) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 26, taker at arming 1, time-out taker 2
- LABUSDT|9 | 17.05.2026 22:17:14 | +35 (6) -> +326 (32) | base exits: time-out taker 6 | row exits: maker at the target 20, time-out taker 12
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> -110 (13) | base exits: maker at the target 3, time-out taker 5 | row exits: maker at the target 5, time-out taker 2, hard stop taker 6
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> -79 (33) | base exits: maker at the target 5, time-out taker 11 | row exits: maker at the target 5, time-out taker 21, hard stop taker 7
- BTRUSDT|5 | 01.02.2026 07:28:34 | -210 (24) -> +27 (25) | base exits: maker at the target 9, taker at arming 5, time-out taker 10 | row exits: maker at the target 11, time-out taker 9, hard stop taker 5
- DODOXUSDT|13 | 12.11.2026 21:13:20 | +0 (0) -> +236 (96) | base exits:  | row exits: maker at the target 67, time-out taker 29
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> -9257 (620) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 96, taker at arming 2, time-out taker 5, hard stop taker 517
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -7055 (211) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 16, taker at arming 1, time-out taker 5, hard stop taker 189
- TRADOORUSDT|11 | 29.04.2026 21:48:27 | +16 (5) -> -4204 (313) | base exits: time-out taker 5 | row exits: maker at the target 3, hard stop taker 310
- QUSDT|18 | 16.10.2026 19:16:21 | +187 (127) -> -4031 (370) | base exits: maker at the target 103, taker at arming 4, time-out taker 20 | row exits: maker at the target 66, time-out taker 25, hard stop taker 279
- ZEREBROUSDT|8 | 04.05.2026 02:01:51 | +2 (5) -> -3011 (138) | base exits: time-out taker 5 | row exits: time-out taker 2, hard stop taker 136
- AKEUSDT|19 | 23.07.2026 22:22:44 | +307 (237) -> -1957 (508) | base exits: maker at the target 220, taker at arming 7, time-out taker 10 | row exits: maker at the target 232, taker at arming 6, time-out taker 10, hard stop taker 260

### side stop at 1.5 x the deepest rung + the rung stays off until the price is back at the centre: 407 episodes changed (174 up / 233 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|5 | 31.01.2026 17:33:07 | +0 (0) -> +727 (54) | base exits:  | row exits: maker at the target 28, time-out taker 16, hard stop taker 10
- UAIUSDT|32 | 07.11.2026 15:22:20 | -389 (34) -> +74 (34) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 15, time-out taker 14, hard stop taker 5
- ARIAUSDT|4 | 27.03.2026 17:03:02 | +0 (0) -> +341 (49) | base exits:  | row exits: maker at the target 41, time-out taker 6, hard stop taker 2
- AGTUSDT|58 | 11.11.2026 12:15:11 | +0 (0) -> +309 (33) | base exits:  | row exits: maker at the target 27, time-out taker 5, hard stop taker 1
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> -31 (24) | base exits: maker at the target 5, time-out taker 11 | row exits: time-out taker 19, hard stop taker 5
- ESPORTSUSDT|10 | 16.06.2026 15:24:56 | -266 (52) -> +23 (51) | base exits: maker at the target 25, time-out taker 27 | row exits: maker at the target 24, time-out taker 22, hard stop taker 5
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -6774 (192) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 13, taker at arming 1, time-out taker 3, hard stop taker 175
- TRADOORUSDT|11 | 29.04.2026 21:48:27 | +16 (5) -> -4220 (310) | base exits: time-out taker 5 | row exits: hard stop taker 310
- AKEUSDT|19 | 23.07.2026 22:22:44 | +307 (237) -> -1990 (463) | base exits: maker at the target 220, taker at arming 7, time-out taker 10 | row exits: maker at the target 199, taker at arming 6, time-out taker 8, hard stop taker 250
- 1000000BOBUSDT|6 | 06.09.2026 17:15:30 | -29 (6) -> -2224 (109) | base exits: time-out taker 6 | row exits: taker at arming 4, time-out taker 9, hard stop taker 96
- LIGHTUSDT|2 | 31.12.2025 18:51:41 | +0 (0) -> -826 (18) | base exits:  | row exits: maker at the target 4, time-out taker 9, hard stop taker 5
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> -37 (34) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 24, time-out taker 5, hard stop taker 5

### price stop 1 x the fill's own distance from the centre past the fill + the side stands aside after a break exit: 687 episodes changed (270 up / 417 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- UAIUSDT|32 | 07.11.2026 15:22:20 | -389 (34) -> +48 (24) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 9, time-out taker 7, hard stop taker 8
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -150 (16) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 3, taker at arming 1, hard stop taker 12
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> -0 (21) | base exits: maker at the target 5, time-out taker 11 | row exits: maker at the target 15, hard stop taker 6
- NFPUSDT|8 | 30.06.2026 02:36:26 | -180 (76) -> +131 (44) | base exits: maker at the target 29, time-out taker 47 | row exits: maker at the target 14, time-out taker 18, hard stop taker 12
- ESPORTSUSDT|10 | 16.06.2026 15:24:56 | -266 (52) -> +45 (40) | base exits: maker at the target 25, time-out taker 27 | row exits: maker at the target 27, taker at arming 2, time-out taker 1, hard stop taker 10
- AINUSDT|41 | 03.11.2026 00:25:20 | -316 (91) -> -11 (4) | base exits: maker at the target 58, taker at arming 2, time-out taker 31 | row exits: maker at the target 1, time-out taker 1, hard stop taker 2
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +30 (32) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 20, taker at arming 1, hard stop taker 11
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +242 (30) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 13, time-out taker 11, hard stop taker 6
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> -85 (38) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 13, time-out taker 4, hard stop taker 21
- ESPORTSUSDT|20 | 16.07.2026 09:23:45 | +291 (56) -> -307 (41) | base exits: maker at the target 22, time-out taker 34 | row exits: maker at the target 12, time-out taker 8, hard stop taker 21
- ESPORTSUSDT|12 | 22.06.2026 04:34:19 | +401 (94) -> -150 (80) | base exits: maker at the target 53, time-out taker 41 | row exits: maker at the target 24, time-out taker 17, hard stop taker 39
- AGTUSDT|52 | 22.10.2026 17:36:21 | +301 (66) -> -243 (42) | base exits: maker at the target 47, taker at arming 1, time-out taker 18 | row exits: maker at the target 17, time-out taker 9, hard stop taker 16

### price stop 2 x the fill's own distance from the centre past the fill + the side stands aside after a break exit: 570 episodes changed (221 up / 349 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +112 (97) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 80, time-out taker 6, hard stop taker 11
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> +0 (0) | base exits: maker at the target 20, time-out taker 31 | row exits: 
- AINUSDT|28 | 14.09.2026 11:26:16 | +0 (0) -> +392 (39) | base exits:  | row exits: maker at the target 35, taker at arming 1, time-out taker 2, hard stop taker 1
- NFPUSDT|8 | 30.06.2026 02:36:26 | -180 (76) -> +177 (61) | base exits: maker at the target 29, time-out taker 47 | row exits: maker at the target 43, time-out taker 15, hard stop taker 3
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -228 (16) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 3, taker at arming 1, hard stop taker 12
- UAIUSDT|16 | 30.07.2026 02:52:00 | -298 (15) -> -4 (1) | base exits: maker at the target 5, time-out taker 10 | row exits: time-out taker 1
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +15 (14) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 10, taker at arming 1, time-out taker 1, hard stop taker 2
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> -53 (36) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 14, time-out taker 5, hard stop taker 17
- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> -509 (66) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 44, taker at arming 2, time-out taker 8, hard stop taker 12
- AKEUSDT|21 | 13.08.2026 23:53:05 | +479 (46) -> -41 (2) | base exits: maker at the target 40, taker at arming 2, time-out taker 4 | row exits: time-out taker 1, hard stop taker 1
- ESPORTSUSDT|12 | 22.06.2026 04:34:19 | +401 (94) -> -62 (94) | base exits: maker at the target 53, time-out taker 41 | row exits: maker at the target 59, time-out taker 15, hard stop taker 20
- LIGHTUSDT|2 | 01.01.2026 11:25:27 | +0 (0) -> -462 (6) | base exits:  | row exits: maker at the target 1, time-out taker 2, hard stop taker 3
