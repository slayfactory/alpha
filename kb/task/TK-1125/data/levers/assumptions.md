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
| arm only the burst side (the side of the last wick) + the side stands aside after a break exit | 5 807 | -10 959 | 7567 | 53 / 73 | 5817 / +38,197 | 611 / -1,438 | 1139 / -30,952 |
| arm only while the coin moves (60-s range >= 30 sigma) + the side stands aside after a break exit | 6 378 | -10 388 | 2488 | 43 / 65 | 1864 / +19,293 | 166 / -359 | 458 / -12,556 |
| arm only while the coin moves (60-s range >= 60 sigma) + the side stands aside after a break exit | 2 335 | -14 431 | 687 | 28 / 72 | 564 / +5,870 | 40 / -95 | 83 / -3,440 |
| burst side only and moving (>= 30 sigma) + the side stands aside after a break exit | 2 098 | -14 667 | 1703 | 36 / 74 | 1229 / +13,119 | 109 / -253 | 365 / -10,768 |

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

### arm only the burst side (the side of the last wick) + the side stands aside after a break exit: 842 episodes changed (386 up / 456 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- AKEUSDT|31 | 20.09.2026 18:25:43 | +177 (28) -> +835 (91) | base exits: maker at the target 23, time-out taker 5 | row exits: maker at the target 70, time-out taker 21
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> +0 (0) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: 
- BULLAUSDT|5 | 31.01.2026 23:36:03 | +0 (0) -> +460 (32) | base exits:  | row exits: maker at the target 30, time-out taker 2
- VICUSDT|12 | 07.08.2026 12:38:13 | +0 (0) -> +420 (21) | base exits:  | row exits: maker at the target 21
- BTRUSDT|21 | 26.08.2026 10:03:49 | +0 (0) -> +418 (52) | base exits:  | row exits: maker at the target 38, time-out taker 14
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- QUSDT|15 | 26.09.2026 12:13:34 | +0 (0) -> -1859 (62) | base exits:  | row exits: maker at the target 29, time-out taker 33
- BULLAUSDT|4 | 29.01.2026 08:54:38 | +0 (0) -> -1278 (25) | base exits:  | row exits: maker at the target 7, taker at arming 4, time-out taker 14
- UAIUSDT|31 | 01.11.2026 12:01:41 | +21 (6) -> -1014 (31) | base exits: maker at the target 3, time-out taker 3 | row exits: maker at the target 10, time-out taker 21
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> -141 (14) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 4, time-out taker 10
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +222 (48) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 36, taker at arming 1, time-out taker 11
- AGTUSDT|52 | 22.10.2026 17:36:21 | +301 (66) -> -224 (7) | base exits: maker at the target 47, taker at arming 1, time-out taker 18 | row exits: maker at the target 2, time-out taker 5

### arm only while the coin moves (60-s range >= 30 sigma) + the side stands aside after a break exit: 635 episodes changed (220 up / 415 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> +52 (11) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 6, time-out taker 5
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -47 (2) | base exits: maker at the target 85, time-out taker 52 | row exits: time-out taker 2
- AINUSDT|41 | 03.11.2026 00:25:20 | -316 (91) -> +24 (9) | base exits: maker at the target 58, taker at arming 2, time-out taker 31 | row exits: maker at the target 3, time-out taker 6
- AGTUSDT|49 | 16.10.2026 10:23:50 | +0 (0) -> +290 (26) | base exits:  | row exits: maker at the target 13, time-out taker 13
- ESPORTSUSDT|10 | 16.06.2026 15:24:56 | -266 (52) -> +1 (13) | base exits: maker at the target 25, time-out taker 27 | row exits: maker at the target 6, time-out taker 7
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +84 (23) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 6, time-out taker 17
- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> -452 (21) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 3, time-out taker 18
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +0 (0) | base exits: maker at the target 22, time-out taker 8 | row exits: 
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> +150 (91) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 86, taker at arming 2, time-out taker 3
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +68 (6) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 5, time-out taker 1
- AKEUSDT|21 | 13.08.2026 23:53:05 | +479 (46) -> +145 (20) | base exits: maker at the target 40, taker at arming 2, time-out taker 4 | row exits: maker at the target 17, time-out taker 3

### arm only while the coin moves (60-s range >= 60 sigma) + the side stands aside after a break exit: 606 episodes changed (188 up / 418 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> +0 (0) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: 
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> +0 (0) | base exits: maker at the target 20, time-out taker 31 | row exits: 
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +0 (0) | base exits: maker at the target 85, time-out taker 52 | row exits: 
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- AINUSDT|41 | 03.11.2026 00:25:20 | -316 (91) -> +50 (3) | base exits: maker at the target 58, taker at arming 2, time-out taker 31 | row exits: maker at the target 2, time-out taker 1
- BANKUSDT|7 | 27.07.2026 06:19:27 | +116 (17) -> +468 (17) | base exits: maker at the target 9, time-out taker 8 | row exits: maker at the target 17
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +124 (4) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 3, time-out taker 1
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +76 (12) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 7, time-out taker 5
- BULLAUSDT|26 | 09.09.2026 16:38:19 | +0 (0) -> -524 (7) | base exits:  | row exits: maker at the target 2, time-out taker 5
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +0 (0) | base exits: maker at the target 22, time-out taker 8 | row exits: 
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +0 (0) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: 
- AKEUSDT|21 | 13.08.2026 23:53:05 | +479 (46) -> +13 (5) | base exits: maker at the target 40, taker at arming 2, time-out taker 4 | row exits: maker at the target 3, time-out taker 2

### burst side only and moving (>= 30 sigma) + the side stands aside after a break exit: 707 episodes changed (254 up / 453 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> +0 (0) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: 
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> +191 (4) | base exits: maker at the target 5, time-out taker 11 | row exits: maker at the target 4
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -47 (2) | base exits: maker at the target 85, time-out taker 52 | row exits: time-out taker 2
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -172 (4) | base exits: maker at the target 20, time-out taker 31 | row exits: time-out taker 4
- BRUSDT|2 | 22.03.2026 01:41:45 | -161 (25) -> +152 (13) | base exits: maker at the target 16, time-out taker 9 | row exits: maker at the target 11, time-out taker 2
- QUSDT|15 | 27.09.2026 18:32:55 | +0 (0) -> -1000 (5) | base exits:  | row exits: time-out taker 5
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +5 (18) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 2, time-out taker 16
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +0 (0) | base exits: maker at the target 22, time-out taker 8 | row exits: 
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +0 (0) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: 
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +533 (30) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 16, time-out taker 14
- ESPORTSUSDT|20 | 16.07.2026 09:23:45 | +291 (56) -> -97 (7) | base exits: maker at the target 22, time-out taker 34 | row exits: time-out taker 7

## 2. a rung re-arms after its position closed (re-entry into the same falling move)

| row | usd | change | fills | coins_up_down | wins | small_minus | tails |
|---|---|---|---|---|---|---|---|
| base (the old setting) | 16 766 | 0 | 8533 |  | 6452 / +52,439 | 734 / -1,654 | 1347 / -34,019 |
| first fill of an episode only | 1 141 | -15 625 | 563 | 20 / 75 | 412 / +3,091 | 66 / -129 | 85 / -1,821 |
| no re-arm of a rung within the window (one fill per rung and window) | 12 673 | -4 093 | 6698 | 42 / 64 | 4829 / +44,435 | 666 / -1,520 | 1203 / -30,242 |
| one fill per side and window | 2 592 | -14 174 | 3720 | 38 / 80 | 2758 / +16,519 | 377 / -858 | 585 / -13,070 |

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
| Kalman gain 0.02 / sigma window 600 s + the side stands aside after a break exit | 6 886 | -9 880 | 5338 | 49 / 70 | 4060 / +29,475 | 432 / -1,031 | 846 / -21,557 |
| Kalman gain 0.02 / sigma window 1800 s + the side stands aside after a break exit | 12 340 | -4 425 | 5021 | 41 / 69 | 3830 / +33,725 | 373 / -889 | 818 / -20,496 |
| Kalman gain 0.02 / sigma window 3600 s + the side stands aside after a break exit | 11 074 | -5 692 | 4628 | 49 / 63 | 3444 / +36,335 | 347 / -804 | 837 / -24,457 |
| Kalman gain 0.05 / sigma window 600 s + the side stands aside after a break exit | 13 450 | -3 316 | 9327 | 51 / 65 | 7124 / +49,166 | 800 / -1,791 | 1403 / -33,925 |
| Kalman gain 0.05 / sigma window 3600 s + the side stands aside after a break exit | 15 893 | -873 | 9851 | 61 / 50 | 7596 / +59,249 | 716 / -1,582 | 1539 / -41,774 |
| Kalman gain 0.1 / sigma window 600 s + the side stands aside after a break exit | 14 827 | -1 939 | 15305 | 64 / 55 | 11681 / +65,810 | 1558 / -3,193 | 2066 / -47,790 |
| Kalman gain 0.1 / sigma window 1800 s + the side stands aside after a break exit | 15 804 | -962 | 16751 | 57 / 57 | 12999 / +74,440 | 1390 / -3,134 | 2362 / -55,502 |
| Kalman gain 0.1 / sigma window 3600 s + the side stands aside after a break exit | 16 928 | 162 | 14967 | 61 / 55 | 11648 / +76,707 | 1122 / -2,542 | 2197 / -57,238 |
| Kalman gain and sigma window fitted per coin (9 settings x 4 variants = 36 options) | 16 698 | -68 | 12573 | 67 / 46 | 9372 / +75,422 | 1097 / -2,512 | 2104 / -56,212 |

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

### Kalman gain 0.02 / sigma window 600 s + the side stands aside after a break exit: 693 episodes changed (268 up / 425 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +105 (81) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 68, time-out taker 13
- BULLAUSDT|5 | 31.01.2026 16:00:15 | +0 (0) -> +440 (19) | base exits:  | row exits: maker at the target 7, time-out taker 12
- TAKEUSDT|4 | 14.04.2026 14:01:12 | -293 (8) -> +72 (8) | base exits: time-out taker 8 | row exits: maker at the target 4, taker at arming 4
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -264 (24) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 15, taker at arming 1, time-out taker 8
- BULLAUSDT|4 | 29.01.2026 22:00:20 | +0 (0) -> +287 (21) | base exits:  | row exits: maker at the target 6, time-out taker 15
- UAIUSDT|16 | 30.07.2026 02:52:00 | -298 (15) -> -36 (6) | base exits: maker at the target 5, time-out taker 10 | row exits: maker at the target 2, time-out taker 4
- TACUSDT|11 | 07.07.2026 19:17:17 | -156 (2) -> -994 (4) | base exits: time-out taker 2 | row exits: time-out taker 4
- AGTUSDT|52 | 22.10.2026 17:36:21 | +301 (66) -> -378 (13) | base exits: maker at the target 47, taker at arming 1, time-out taker 18 | row exits: maker at the target 1, time-out taker 12
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +104 (35) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 24, time-out taker 11
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +362 (21) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 14, taker at arming 1, time-out taker 6
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> -37 (5) | base exits: maker at the target 22, time-out taker 8 | row exits: time-out taker 5
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> +179 (16) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 10, time-out taker 6

### Kalman gain 0.02 / sigma window 1800 s + the side stands aside after a break exit: 652 episodes changed (253 up / 399 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|5 | 31.01.2026 16:00:01 | +0 (0) -> +618 (38) | base exits:  | row exits: maker at the target 30, time-out taker 8
- BULLAUSDT|4 | 29.01.2026 22:25:25 | +0 (0) -> +596 (44) | base exits:  | row exits: maker at the target 36, taker at arming 1, time-out taker 7
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +185 (73) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 60, time-out taker 13
- AINUSDT|41 | 03.11.2026 00:25:20 | -316 (91) -> +107 (36) | base exits: maker at the target 58, taker at arming 2, time-out taker 31 | row exits: maker at the target 30, time-out taker 6
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> +443 (55) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 46, taker at arming 3, time-out taker 6
- BLUAIUSDT|31 | 11.08.2026 06:12:15 | +0 (0) -> -648 (44) | base exits:  | row exits: maker at the target 38, time-out taker 6
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> +236 (29) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 19, time-out taker 10
- AKEUSDT|21 | 13.08.2026 23:53:05 | +479 (46) -> +150 (17) | base exits: maker at the target 40, taker at arming 2, time-out taker 4 | row exits: maker at the target 10, taker at arming 1, time-out taker 6
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +153 (5) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 3, taker at arming 2
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +651 (36) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 35, time-out taker 1
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +455 (37) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 18, time-out taker 19

### Kalman gain 0.02 / sigma window 3600 s + the side stands aside after a break exit: 659 episodes changed (253 up / 406 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|5 | 31.01.2026 16:00:15 | +0 (0) -> +830 (41) | base exits:  | row exits: maker at the target 35, time-out taker 6
- BULLAUSDT|4 | 29.01.2026 22:25:25 | +0 (0) -> +675 (55) | base exits:  | row exits: maker at the target 45, taker at arming 2, time-out taker 8
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -235 (14) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 3, time-out taker 11
- AGTUSDT|51 | 20.10.2026 12:14:05 | -202 (18) -> +123 (10) | base exits: maker at the target 4, time-out taker 14 | row exits: maker at the target 5, time-out taker 5
- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> +76 (21) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 15, time-out taker 6
- BLUAIUSDT|31 | 11.08.2026 06:12:15 | +0 (0) -> -729 (29) | base exits:  | row exits: maker at the target 21, time-out taker 8
- EVAAUSDT|23 | 12.07.2026 04:35:23 | +0 (0) -> -659 (3) | base exits:  | row exits: time-out taker 3
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -949 (5) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 1, time-out taker 4
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +578 (35) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 27, time-out taker 8
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> -695 (12) | base exits: maker at the target 5, time-out taker 11 | row exits: maker at the target 2, time-out taker 10
- ESPORTSUSDT|20 | 16.07.2026 09:23:45 | +291 (56) -> -76 (28) | base exits: maker at the target 22, time-out taker 34 | row exits: maker at the target 7, time-out taker 21

### Kalman gain 0.05 / sigma window 600 s + the side stands aside after a break exit: 704 episodes changed (322 up / 382 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|5 | 31.01.2026 16:00:01 | +0 (0) -> +801 (51) | base exits:  | row exits: maker at the target 45, taker at arming 1, time-out taker 5
- BULLAUSDT|4 | 29.01.2026 22:00:20 | +0 (0) -> +732 (83) | base exits:  | row exits: maker at the target 71, taker at arming 3, time-out taker 9
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +307 (151) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 131, taker at arming 1, time-out taker 19
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -91 (23) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 16, taker at arming 1, time-out taker 6
- LUMIAUSDT|8 | 10.10.2026 12:40:54 | -22 (1) -> +428 (60) | base exits: time-out taker 1 | row exits: maker at the target 50, taker at arming 1, time-out taker 9
- AINUSDT|28 | 14.09.2026 11:26:16 | +0 (0) -> +357 (36) | base exits:  | row exits: maker at the target 33, taker at arming 1, time-out taker 2
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> -137 (43) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 23, time-out taker 20
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> -15 (8) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 2, time-out taker 6
- BULLAUSDT|35 | 27.10.2026 01:40:23 | +0 (0) -> -427 (73) | base exits:  | row exits: maker at the target 56, time-out taker 17
- HUSDT|8 | 09.06.2026 01:08:58 | -98 (4) -> -523 (7) | base exits: time-out taker 4 | row exits: time-out taker 7
- UAIUSDT|31 | 01.11.2026 12:01:41 | +21 (6) -> -404 (83) | base exits: maker at the target 3, time-out taker 3 | row exits: maker at the target 35, taker at arming 4, time-out taker 44
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> -143 (43) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 22, taker at arming 2, time-out taker 19

### Kalman gain 0.05 / sigma window 3600 s + the side stands aside after a break exit: 664 episodes changed (330 up / 334 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|5 | 31.01.2026 16:00:01 | +0 (0) -> +950 (72) | base exits:  | row exits: maker at the target 62, taker at arming 1, time-out taker 9
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +1118 (47) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 39, time-out taker 8
- AINUSDT|28 | 14.09.2026 12:11:14 | +0 (0) -> +486 (48) | base exits:  | row exits: maker at the target 40, taker at arming 3, time-out taker 5
- BLUAIUSDT|31 | 10.08.2026 22:02:15 | +0 (0) -> +390 (79) | base exits:  | row exits: maker at the target 50, time-out taker 29
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- AINUSDT|41 | 03.11.2026 00:25:20 | -316 (91) -> +55 (61) | base exits: maker at the target 58, taker at arming 2, time-out taker 31 | row exits: maker at the target 43, taker at arming 3, time-out taker 15
- ESPORTSUSDT|20 | 16.07.2026 09:23:45 | +291 (56) -> -204 (64) | base exits: maker at the target 22, time-out taker 34 | row exits: maker at the target 26, time-out taker 38
- BLUAIUSDT|30 | 08.08.2026 13:54:45 | +0 (0) -> -454 (30) | base exits:  | row exits: maker at the target 17, time-out taker 13
- EVAAUSDT|23 | 12.07.2026 04:35:06 | +0 (0) -> -452 (3) | base exits:  | row exits: time-out taker 3
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +68 (18) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 9, time-out taker 9
- LUMIAUSDT|8 | 10.10.2026 12:40:54 | -22 (1) -> -394 (26) | base exits: time-out taker 1 | row exits: maker at the target 10, time-out taker 16
- BULLAUSDT|35 | 27.10.2026 00:48:32 | +0 (0) -> -353 (46) | base exits:  | row exits: maker at the target 26, time-out taker 20

### Kalman gain 0.1 / sigma window 600 s + the side stands aside after a break exit: 787 episodes changed (430 up / 357 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|5 | 31.01.2026 14:56:01 | +0 (0) -> +863 (92) | base exits:  | row exits: maker at the target 79, taker at arming 4, time-out taker 9
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +388 (234) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 213, taker at arming 1, time-out taker 20
- LUMIAUSDT|8 | 10.10.2026 12:40:54 | -22 (1) -> +700 (124) | base exits: time-out taker 1 | row exits: maker at the target 108, taker at arming 5, time-out taker 11
- AINUSDT|28 | 14.09.2026 11:26:09 | +0 (0) -> +563 (47) | base exits:  | row exits: maker at the target 26, time-out taker 21
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -163 (28) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 19, taker at arming 2, time-out taker 7
- UAIUSDT|5 | 07.03.2026 08:05:29 | +147 (34) -> +545 (64) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 22, taker at arming 5, time-out taker 37
- ESPORTSUSDT|20 | 16.07.2026 09:23:45 | +291 (56) -> -638 (76) | base exits: maker at the target 22, time-out taker 34 | row exits: maker at the target 28, time-out taker 48
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> -330 (15) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 8, time-out taker 7
- HUSDT|8 | 09.06.2026 01:08:58 | -98 (4) -> -768 (8) | base exits: time-out taker 4 | row exits: time-out taker 8
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +118 (86) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 59, time-out taker 27
- BULLAUSDT|35 | 27.10.2026 00:48:32 | +0 (0) -> -580 (95) | base exits:  | row exits: maker at the target 70, taker at arming 2, time-out taker 23
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> -265 (35) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 17, time-out taker 18

### Kalman gain 0.1 / sigma window 1800 s + the side stands aside after a break exit: 768 episodes changed (403 up / 365 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +586 (265) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 237, taker at arming 4, time-out taker 24
- BULLAUSDT|5 | 31.01.2026 14:56:01 | +0 (0) -> +844 (103) | base exits:  | row exits: maker at the target 87, taker at arming 2, time-out taker 14
- BTRUSDT|21 | 26.08.2026 10:01:52 | +0 (0) -> +837 (135) | base exits:  | row exits: maker at the target 107, time-out taker 28
- AINUSDT|28 | 14.09.2026 11:26:16 | +0 (0) -> +588 (68) | base exits:  | row exits: maker at the target 56, taker at arming 6, time-out taker 6
- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> +369 (54) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 41, taker at arming 3, time-out taker 10
- UAIUSDT|5 | 07.03.2026 08:05:29 | +147 (34) -> +648 (64) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 25, taker at arming 4, time-out taker 35
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> -377 (41) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 24, time-out taker 17
- ESPORTSUSDT|20 | 16.07.2026 09:23:45 | +291 (56) -> -650 (88) | base exits: maker at the target 22, time-out taker 34 | row exits: maker at the target 34, time-out taker 54
- BULLAUSDT|4 | 29.01.2026 07:04:52 | +0 (0) -> -593 (182) | base exits:  | row exits: maker at the target 132, taker at arming 13, time-out taker 37
- BTRUSDT|22 | 29.08.2026 08:22:04 | +0 (0) -> -571 (153) | base exits:  | row exits: maker at the target 111, taker at arming 1, time-out taker 41
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> -226 (45) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 14, time-out taker 31
- BLUAIUSDT|30 | 08.08.2026 13:54:25 | +0 (0) -> -426 (44) | base exits:  | row exits: maker at the target 29, time-out taker 15

### Kalman gain 0.1 / sigma window 3600 s + the side stands aside after a break exit: 737 episodes changed (402 up / 335 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|5 | 31.01.2026 14:56:01 | +0 (0) -> +1088 (113) | base exits:  | row exits: maker at the target 96, taker at arming 3, time-out taker 14
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +1407 (81) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 69, taker at arming 1, time-out taker 11
- AINUSDT|28 | 14.09.2026 12:10:57 | +0 (0) -> +627 (89) | base exits:  | row exits: maker at the target 73, taker at arming 7, time-out taker 9
- BTRUSDT|21 | 26.08.2026 12:17:23 | +0 (0) -> +575 (173) | base exits:  | row exits: maker at the target 152, taker at arming 1, time-out taker 20
- VICUSDT|12 | 07.08.2026 12:38:13 | +0 (0) -> +551 (44) | base exits:  | row exits: maker at the target 42, time-out taker 2
- AIOTUSDT|17 | 08.08.2026 06:09:33 | +222 (19) -> +660 (39) | base exits: maker at the target 18, time-out taker 1 | row exits: maker at the target 36, time-out taker 3
- ESPORTSUSDT|20 | 16.07.2026 09:23:45 | +291 (56) -> -531 (104) | base exits: maker at the target 22, time-out taker 34 | row exits: maker at the target 45, time-out taker 59
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> -111 (245) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 215, taker at arming 8, time-out taker 22
- BTRUSDT|22 | 29.08.2026 08:20:24 | +0 (0) -> -620 (155) | base exits:  | row exits: maker at the target 111, taker at arming 1, time-out taker 43
- AKEUSDT|22 | 26.08.2026 15:43:07 | +263 (62) -> -284 (86) | base exits: maker at the target 51, taker at arming 2, time-out taker 9 | row exits: maker at the target 66, taker at arming 1, time-out taker 19
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -923 (8) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 4, time-out taker 4
- BLUAIUSDT|30 | 08.08.2026 13:54:45 | +0 (0) -> -488 (46) | base exits:  | row exits: maker at the target 29, time-out taker 17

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
