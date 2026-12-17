# The assumptions of coin_fit tested one at a time (main selector: top 20, armed 24 h; the base = the 600-s hold)

Owner: «есть еще дебильные допущения саботирующие намеренно страту? как вот этот тайм бейсд?». None of the six is his. Each row = that assumption changed ALONE against the base on the same armed windows; the fit history windows are re-run under the same setting. Vessels of a row = its fills by $ at its own sizes: win > 0, small minus 0 to -5, tail < -5. Sums and counts only; the per-burst lists are the armed episodes where the row changes the most.


## 1. the grid rests on both sides from before the burst (fills on ordinary noise)

| row | usd | change | fills | coins_up_down | wins | small_minus | tails |
|---|---|---|---|---|---|---|---|
| base (the old setting) | 16 766 | 0 | 8533 |  | 6452 / +52,439 | 734 / -1,654 | 1347 / -34,019 |
| arm only the burst side (the side of the last wick) | 9 599 | -7 167 | 4694 | 23 / 65 | 3567 / +28,979 | 394 / -890 | 733 / -18,490 |
| arm only while the coin moves (60-s range >= 30 sigma) | 5 727 | -11 038 | 2386 | 25 / 73 | 1797 / +19,275 | 149 / -338 | 440 / -13,210 |
| arm only while the coin moves (60-s range >= 60 sigma) | 3 127 | -13 639 | 740 | 26 / 73 | 610 / +5,798 | 33 / -67 | 97 / -2,604 |
| burst side only and moving (>= 30 sigma) | 4 795 | -11 971 | 1372 | 25 / 73 | 1050 / +11,266 | 93 / -205 | 229 / -6,266 |
| arm only while the 60-s range >= 0.5 x the distance of rung 1 | 10 268 | -6 498 | 6885 | 24 / 68 | 5117 / +41,157 | 598 / -1,363 | 1170 / -29,525 |
| arm only while the 60-s range >= 1 x the distance of rung 1 | 7 527 | -9 239 | 5707 | 28 / 69 | 4215 / +34,826 | 495 / -1,165 | 997 / -26,134 |
| arm only while the 60-s range >= 3 x the coin's rest 60-s range | 8 642 | -8 124 | 5488 | 23 / 68 | 4009 / +36,454 | 469 / -1,051 | 1010 / -26,760 |
| arm only while the 60-s range >= 6 x the coin's rest 60-s range | 7 034 | -9 732 | 3474 | 26 / 71 | 2574 / +26,310 | 242 / -562 | 658 / -18,713 |
| burst side only and the 60-s range >= 1 x the distance of rung 1 | 4 324 | -12 442 | 3155 | 22 / 76 | 2342 / +19,540 | 268 / -625 | 545 / -14,591 |
| burst side only and the 60-s range >= 3 x the coin's rest 60-s range | 5 040 | -11 726 | 3061 | 19 / 77 | 2242 / +20,572 | 257 / -603 | 562 / -14,929 |

### arm only the burst side (the side of the last wick): 445 episodes changed (118 up / 327 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +3 (1) | base exits: maker at the target 3, time-out taker 5 | row exits: maker at the target 1
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -222 (18) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 7, time-out taker 11
- UAIUSDT|16 | 30.07.2026 02:52:00 | -298 (15) -> +6 (4) | base exits: maker at the target 5, time-out taker 10 | row exits: maker at the target 2, time-out taker 2
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> -34 (5) | base exits: maker at the target 5, time-out taker 11 | row exits: maker at the target 1, time-out taker 4
- EPICUSDT|5 | 31.07.2026 19:38:06 | -237 (9) -> +33 (3) | base exits: maker at the target 4, time-out taker 5 | row exits: maker at the target 3
- QUSDT|18 | 16.10.2026 19:16:21 | +187 (127) -> +437 (73) | base exits: maker at the target 103, taker at arming 4, time-out taker 20 | row exits: maker at the target 64, taker at arming 1, time-out taker 8
- ESPORTSUSDT|10 | 16.06.2026 15:24:56 | -266 (52) -> -675 (25) | base exits: maker at the target 25, time-out taker 27 | row exits: maker at the target 8, time-out taker 17
- NFPUSDT|8 | 30.06.2026 02:36:26 | -180 (76) -> -577 (38) | base exits: maker at the target 29, time-out taker 47 | row exits: maker at the target 14, time-out taker 24
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> +214 (57) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 52, taker at arming 2, time-out taker 3
- AINUSDT|37 | 26.10.2026 17:01:00 | +286 (105) -> -42 (65) | base exits: maker at the target 86, taker at arming 3, time-out taker 16 | row exits: maker at the target 47, taker at arming 2, time-out taker 16
- TACUSDT|8 | 29.06.2026 16:23:05 | +403 (32) -> +109 (13) | base exits: maker at the target 16, time-out taker 16 | row exits: maker at the target 4, time-out taker 9
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -675 (76) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 47, time-out taker 29

### arm only while the coin moves (60-s range >= 30 sigma): 556 episodes changed (169 up / 387 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> +43 (10) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 6, time-out taker 4
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -47 (2) | base exits: maker at the target 85, time-out taker 52 | row exits: time-out taker 2
- NFPUSDT|8 | 30.06.2026 02:36:26 | -180 (76) -> +87 (13) | base exits: maker at the target 29, time-out taker 47 | row exits: maker at the target 5, time-out taker 8
- UAIUSDT|16 | 30.07.2026 02:52:00 | -298 (15) -> -69 (2) | base exits: maker at the target 5, time-out taker 10 | row exits: time-out taker 2
- ESPORTSUSDT|10 | 16.06.2026 15:24:56 | -266 (52) -> -54 (13) | base exits: maker at the target 25, time-out taker 27 | row exits: maker at the target 6, time-out taker 7
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> -191 (3) | base exits: maker at the target 3, time-out taker 5 | row exits: time-out taker 3
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> +161 (90) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 86, taker at arming 2, time-out taker 2
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +99 (6) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 5, time-out taker 1
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +385 (37) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 21, time-out taker 16
- ARIAUSDT|12 | 02.11.2026 13:02:36 | +362 (171) -> +25 (2) | base exits: maker at the target 106, time-out taker 65 | row exits: time-out taker 2
- AINUSDT|37 | 26.10.2026 17:01:00 | +286 (105) -> -47 (47) | base exits: maker at the target 86, taker at arming 3, time-out taker 16 | row exits: maker at the target 40, time-out taker 7
- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> -218 (26) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 15, time-out taker 11

### arm only while the coin moves (60-s range >= 60 sigma): 562 episodes changed (153 up / 409 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> +0 (0) | base exits: maker at the target 20, time-out taker 31 | row exits: 
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> +101 (2) | base exits: maker at the target 5, time-out taker 11 | row exits: maker at the target 2
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +0 (0) | base exits: maker at the target 85, time-out taker 52 | row exits: 
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -227 (6) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: time-out taker 6
- BANKUSDT|7 | 27.07.2026 06:19:27 | +116 (17) -> +461 (17) | base exits: maker at the target 9, time-out taker 8 | row exits: maker at the target 17
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +290 (11) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 7, time-out taker 4
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +138 (12) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 7, time-out taker 5
- AKEUSDT|21 | 13.08.2026 23:53:05 | +479 (46) -> +13 (5) | base exits: maker at the target 40, taker at arming 2, time-out taker 4 | row exits: maker at the target 3, time-out taker 2
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +35 (2) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 2
- ESPORTSUSDT|12 | 22.06.2026 04:34:19 | +401 (94) -> +48 (6) | base exits: maker at the target 53, time-out taker 41 | row exits: maker at the target 5, time-out taker 1
- AINUSDT|37 | 26.10.2026 17:01:00 | +286 (105) -> -58 (25) | base exits: maker at the target 86, taker at arming 3, time-out taker 16 | row exits: maker at the target 23, time-out taker 2

### burst side only and moving (>= 30 sigma): 559 episodes changed (158 up / 401 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> +169 (4) | base exits: maker at the target 5, time-out taker 11 | row exits: maker at the target 4
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -51 (2) | base exits: maker at the target 20, time-out taker 31 | row exits: time-out taker 2
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -157 (5) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: time-out taker 5
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -47 (2) | base exits: maker at the target 85, time-out taker 52 | row exits: time-out taker 2
- BRUSDT|2 | 22.03.2026 01:41:45 | -161 (25) -> +180 (13) | base exits: maker at the target 16, time-out taker 9 | row exits: maker at the target 11, time-out taker 2
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> +143 (46) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 44, taker at arming 2
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +64 (4) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 3, time-out taker 1
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +352 (32) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 17, time-out taker 15
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +573 (37) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 26, time-out taker 11
- AINUSDT|37 | 26.10.2026 17:01:00 | +286 (105) -> -101 (29) | base exits: maker at the target 86, taker at arming 3, time-out taker 16 | row exits: maker at the target 22, time-out taker 7
- TACUSDT|8 | 29.06.2026 16:23:05 | +403 (32) -> +27 (2) | base exits: maker at the target 16, time-out taker 16 | row exits: time-out taker 2

### arm only while the 60-s range >= 0.5 x the distance of rung 1: 436 episodes changed (114 up / 322 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- UAIUSDT|16 | 30.07.2026 02:52:00 | -298 (15) -> -63 (6) | base exits: maker at the target 5, time-out taker 10 | row exits: maker at the target 2, time-out taker 4
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> -178 (5) | base exits: maker at the target 3, time-out taker 5 | row exits: maker at the target 2, time-out taker 3
- UAIUSDT|18 | 04.08.2026 13:35:43 | -173 (5) -> +12 (1) | base exits: maker at the target 1, time-out taker 4 | row exits: maker at the target 1
- AGTUSDT|32 | 20.07.2026 09:31:31 | -195 (9) -> -32 (5) | base exits: taker at arming 1, time-out taker 8 | row exits: time-out taker 5
- TACUSDT|11 | 07.07.2026 19:17:17 | -156 (2) -> +0 (0) | base exits: time-out taker 2 | row exits: 
- AINUSDT|41 | 03.11.2026 00:25:20 | -316 (91) -> -211 (66) | base exits: maker at the target 58, taker at arming 2, time-out taker 31 | row exits: maker at the target 39, time-out taker 27
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> -193 (58) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 36, time-out taker 22
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +99 (6) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 5, time-out taker 1
- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> -205 (71) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 50, taker at arming 1, time-out taker 20
- UAIUSDT|26 | 21.09.2026 18:47:05 | +146 (18) -> -163 (6) | base exits: maker at the target 7, taker at arming 3, time-out taker 8 | row exits: maker at the target 2, time-out taker 4
- AKEUSDT|4 | 24.02.2026 23:43:23 | +39 (28) -> -263 (17) | base exits: maker at the target 6, taker at arming 5, time-out taker 17 | row exits: maker at the target 1, time-out taker 16
- BRUSDT|28 | 19.10.2026 00:18:35 | +262 (26) -> -6 (8) | base exits: maker at the target 11, taker at arming 4, time-out taker 11 | row exits: maker at the target 2, time-out taker 6

### arm only while the 60-s range >= 1 x the distance of rung 1: 530 episodes changed (158 up / 372 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- UAIUSDT|16 | 30.07.2026 02:52:00 | -298 (15) -> -64 (4) | base exits: maker at the target 5, time-out taker 10 | row exits: maker at the target 1, time-out taker 3
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -271 (44) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 19, time-out taker 25
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> -183 (4) | base exits: maker at the target 3, time-out taker 5 | row exits: maker at the target 1, time-out taker 3
- UAIUSDT|18 | 04.08.2026 13:35:43 | -173 (5) -> +0 (0) | base exits: maker at the target 1, time-out taker 4 | row exits: 
- AINUSDT|41 | 03.11.2026 00:25:20 | -316 (91) -> -157 (64) | base exits: maker at the target 58, taker at arming 2, time-out taker 31 | row exits: maker at the target 38, time-out taker 26
- AGTUSDT|32 | 20.07.2026 09:31:31 | -195 (9) -> -38 (4) | base exits: taker at arming 1, time-out taker 8 | row exits: time-out taker 4
- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> -387 (52) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 32, time-out taker 20
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +99 (6) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 5, time-out taker 1
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> -101 (48) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 33, time-out taker 15
- UAIUSDT|26 | 21.09.2026 18:47:05 | +146 (18) -> -163 (6) | base exits: maker at the target 7, taker at arming 3, time-out taker 8 | row exits: maker at the target 2, time-out taker 4
- AKEUSDT|4 | 24.02.2026 23:43:23 | +39 (28) -> -261 (17) | base exits: maker at the target 6, taker at arming 5, time-out taker 17 | row exits: maker at the target 1, time-out taker 16
- BRUSDT|28 | 19.10.2026 00:18:35 | +262 (26) -> -20 (7) | base exits: maker at the target 11, taker at arming 4, time-out taker 11 | row exits: maker at the target 1, time-out taker 6

### arm only while the 60-s range >= 3 x the coin's rest 60-s range: 459 episodes changed (125 up / 334 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- UAIUSDT|16 | 30.07.2026 02:52:00 | -298 (15) -> -63 (6) | base exits: maker at the target 5, time-out taker 10 | row exits: maker at the target 2, time-out taker 4
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> -181 (4) | base exits: maker at the target 3, time-out taker 5 | row exits: maker at the target 1, time-out taker 3
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -293 (44) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 19, time-out taker 25
- UAIUSDT|18 | 04.08.2026 13:35:43 | -173 (5) -> +12 (1) | base exits: maker at the target 1, time-out taker 4 | row exits: maker at the target 1
- AGTUSDT|32 | 20.07.2026 09:31:31 | -195 (9) -> -27 (6) | base exits: taker at arming 1, time-out taker 8 | row exits: time-out taker 6
- TACUSDT|11 | 07.07.2026 19:17:17 | -156 (2) -> +0 (0) | base exits: time-out taker 2 | row exits: 
- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> -337 (58) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 38, time-out taker 20
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +99 (6) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 5, time-out taker 1
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> -151 (55) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 35, time-out taker 20
- UAIUSDT|26 | 21.09.2026 18:47:05 | +146 (18) -> -163 (6) | base exits: maker at the target 7, taker at arming 3, time-out taker 8 | row exits: maker at the target 2, time-out taker 4
- AKEUSDT|4 | 24.02.2026 23:43:23 | +39 (28) -> -263 (17) | base exits: maker at the target 6, taker at arming 5, time-out taker 17 | row exits: maker at the target 1, time-out taker 16
- BRUSDT|28 | 19.10.2026 00:18:35 | +262 (26) -> -6 (8) | base exits: maker at the target 11, taker at arming 4, time-out taker 11 | row exits: maker at the target 2, time-out taker 6

### arm only while the 60-s range >= 6 x the coin's rest 60-s range: 531 episodes changed (160 up / 371 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +27 (12) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 6, time-out taker 6
- NFPUSDT|8 | 30.06.2026 02:36:26 | -180 (76) -> +163 (36) | base exits: maker at the target 29, time-out taker 47 | row exits: maker at the target 17, time-out taker 19
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -236 (25) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 10, time-out taker 15
- UAIUSDT|16 | 30.07.2026 02:52:00 | -298 (15) -> -61 (3) | base exits: maker at the target 5, time-out taker 10 | row exits: maker at the target 1, time-out taker 2
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> -183 (4) | base exits: maker at the target 3, time-out taker 5 | row exits: maker at the target 1, time-out taker 3
- UAIUSDT|18 | 04.08.2026 13:35:43 | -173 (5) -> +12 (1) | base exits: maker at the target 1, time-out taker 4 | row exits: maker at the target 1
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +99 (6) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 5, time-out taker 1
- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> -251 (35) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 21, time-out taker 14
- AGTUSDT|52 | 22.10.2026 17:36:21 | +301 (66) -> -46 (30) | base exits: maker at the target 47, taker at arming 1, time-out taker 18 | row exits: maker at the target 17, time-out taker 13
- AKEUSDT|4 | 24.02.2026 23:43:23 | +39 (28) -> -261 (17) | base exits: maker at the target 6, taker at arming 5, time-out taker 17 | row exits: maker at the target 1, time-out taker 16
- BRUSDT|28 | 19.10.2026 00:18:35 | +262 (26) -> -20 (7) | base exits: maker at the target 11, taker at arming 4, time-out taker 11 | row exits: maker at the target 1, time-out taker 6
- ARIAUSDT|12 | 02.11.2026 13:02:36 | +362 (171) -> +89 (15) | base exits: maker at the target 106, time-out taker 65 | row exits: maker at the target 8, time-out taker 7

### burst side only and the 60-s range >= 1 x the distance of rung 1: 551 episodes changed (151 up / 400 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> +169 (4) | base exits: maker at the target 5, time-out taker 11 | row exits: maker at the target 4
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -225 (17) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 6, time-out taker 11
- UAIUSDT|16 | 30.07.2026 02:52:00 | -298 (15) -> +5 (2) | base exits: maker at the target 5, time-out taker 10 | row exits: maker at the target 1, time-out taker 1
- BRUSDT|2 | 22.03.2026 01:41:45 | -161 (25) -> +140 (14) | base exits: maker at the target 16, time-out taker 9 | row exits: maker at the target 12, time-out taker 2
- EPICUSDT|5 | 31.07.2026 19:38:06 | -237 (9) -> +33 (3) | base exits: maker at the target 4, time-out taker 5 | row exits: maker at the target 3
- ESPORTSUSDT|10 | 16.06.2026 15:24:56 | -266 (52) -> -697 (12) | base exits: maker at the target 25, time-out taker 27 | row exits: maker at the target 2, time-out taker 10
- AINUSDT|37 | 26.10.2026 17:01:00 | +286 (105) -> -142 (48) | base exits: maker at the target 86, taker at arming 3, time-out taker 16 | row exits: maker at the target 34, time-out taker 14
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> +166 (48) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 46, taker at arming 2
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +64 (4) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 3, time-out taker 1
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +564 (43) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 28, time-out taker 15
- ESPORTSUSDT|12 | 22.06.2026 04:34:19 | +401 (94) -> +27 (17) | base exits: maker at the target 53, time-out taker 41 | row exits: maker at the target 9, time-out taker 8

### burst side only and the 60-s range >= 3 x the coin's rest 60-s range: 525 episodes changed (140 up / 385 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> +0 (0) | base exits: maker at the target 3, time-out taker 5 | row exits: 
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -235 (14) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 4, time-out taker 10
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> -11 (5) | base exits: maker at the target 5, time-out taker 11 | row exits: maker at the target 1, time-out taker 4
- UAIUSDT|16 | 30.07.2026 02:52:00 | -298 (15) -> +6 (4) | base exits: maker at the target 5, time-out taker 10 | row exits: maker at the target 2, time-out taker 2
- EPICUSDT|5 | 31.07.2026 19:38:06 | -237 (9) -> +33 (3) | base exits: maker at the target 4, time-out taker 5 | row exits: maker at the target 3
- BTRUSDT|5 | 01.02.2026 07:28:34 | -210 (24) -> +27 (4) | base exits: maker at the target 9, taker at arming 5, time-out taker 10 | row exits: maker at the target 4
- AINUSDT|37 | 26.10.2026 17:01:00 | +286 (105) -> -124 (43) | base exits: maker at the target 86, taker at arming 3, time-out taker 16 | row exits: maker at the target 30, time-out taker 13
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +64 (4) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 3, time-out taker 1
- ESPORTSUSDT|10 | 16.06.2026 15:24:56 | -266 (52) -> -672 (14) | base exits: maker at the target 25, time-out taker 27 | row exits: maker at the target 3, time-out taker 11
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> +179 (49) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 47, taker at arming 2
- ESPORTSUSDT|12 | 22.06.2026 04:34:19 | +401 (94) -> +27 (17) | base exits: maker at the target 53, time-out taker 41 | row exits: maker at the target 9, time-out taker 8
- TACUSDT|8 | 29.06.2026 16:23:05 | +403 (32) -> +84 (8) | base exits: maker at the target 16, time-out taker 16 | row exits: maker at the target 2, time-out taker 6

## 2. a rung re-arms after its position closed (re-entry into the same falling move)

| row | usd | change | fills | coins_up_down | wins | small_minus | tails |
|---|---|---|---|---|---|---|---|
| base (the old setting) | 16 766 | 0 | 8533 |  | 6452 / +52,439 | 734 / -1,654 | 1347 / -34,019 |
| re-arm cool-down: a rung stays off 60 s after a break exit | 16 752 | -14 | 8485 | 11 / 18 | 6418 / +52,178 | 729 / -1,641 | 1338 / -33,785 |
| re-arm cool-down: a rung stays off 300 s after a break exit | 16 509 | -257 | 8339 | 13 / 27 | 6305 / +50,912 | 718 / -1,612 | 1316 / -32,790 |
| re-arm cool-down: a rung stays off until the price is back at the centre | 16 476 | -290 | 8487 | 8 / 15 | 6419 / +51,880 | 728 / -1,635 | 1340 / -33,769 |
| exit at 10 s if not back + the rung stays off until the price is back at the centre | 8 463 | -8 303 | 9162 | 33 / 65 | 5707 / +28,260 | 2333 / -4,092 | 1122 / -15,705 |
| exit at 30 s if not back + the rung stays off until the price is back at the centre | 12 834 | -3 932 | 9253 | 39 / 59 | 6098 / +35,825 | 1925 / -3,678 | 1230 / -19,313 |
| first fill of an episode only | 1 141 | -15 625 | 563 | 20 / 75 | 412 / +3,091 | 66 / -129 | 85 / -1,821 |
| no re-arm of a rung within the window (one fill per rung and window) | 11 264 | -5 502 | 5337 | 18 / 61 | 3896 / +34,980 | 498 / -1,108 | 943 / -22,608 |
| one fill per side and window | 2 951 | -13 815 | 2840 | 21 / 72 | 2069 / +13,967 | 294 / -637 | 477 / -10,379 |

### re-arm cool-down: a rung stays off 60 s after a break exit: 38 episodes changed (15 up / 23 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- UAIUSDT|32 | 07.11.2026 15:22:20 | -389 (34) -> -312 (32) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 9, time-out taker 23
- SWARMSUSDT|6 | 27.04.2026 19:21:23 | -121 (23) -> -75 (23) | base exits: maker at the target 10, time-out taker 13 | row exits: maker at the target 10, time-out taker 13
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +553 (31) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 23, time-out taker 8
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -363 (135) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 83, time-out taker 52
- SIRENUSDT|23 | 14.06.2026 01:14:04 | +140 (52) -> +156 (52) | base exits: maker at the target 26, taker at arming 1, time-out taker 25 | row exits: maker at the target 26, taker at arming 1, time-out taker 25
- XNYUSDT|20 | 10.08.2026 08:01:21 | -7 (7) -> +4 (4) | base exits: time-out taker 7 | row exits: time-out taker 4
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +711 (91) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 70, taker at arming 1, time-out taker 20
- SIRENUSDT|8 | 16.03.2026 22:36:11 | +124 (69) -> +85 (66) | base exits: maker at the target 39, time-out taker 30 | row exits: maker at the target 36, time-out taker 30
- UAIUSDT|6 | 13.03.2026 01:29:03 | +56 (7) -> +32 (5) | base exits: time-out taker 7 | row exits: time-out taker 5
- BROCCOLIF3BUSDT|11 | 13.04.2026 21:49:35 | +147 (45) -> +127 (42) | base exits: maker at the target 31, taker at arming 5, time-out taker 9 | row exits: maker at the target 28, taker at arming 5, time-out taker 9
- ARIAUSDT|12 | 02.11.2026 13:02:36 | +362 (171) -> +344 (167) | base exits: maker at the target 106, time-out taker 65 | row exits: maker at the target 103, time-out taker 64
- MUSDT|6 | 25.06.2026 07:45:52 | +218 (15) -> +202 (14) | base exits: maker at the target 6, time-out taker 9 | row exits: maker at the target 5, time-out taker 9

### re-arm cool-down: a rung stays off 300 s after a break exit: 81 episodes changed (24 up / 57 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -231 (123) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 74, time-out taker 49
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> -173 (11) | base exits: maker at the target 5, time-out taker 11 | row exits: maker at the target 1, time-out taker 10
- ESPORTSUSDT|23 | 30.07.2026 08:51:56 | -256 (21) -> -162 (21) | base exits: maker at the target 1, time-out taker 20 | row exits: maker at the target 2, time-out taker 19
- UAIUSDT|5 | 07.03.2026 08:05:29 | +147 (34) -> +227 (30) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 10, time-out taker 20
- BANKUSDT|7 | 27.07.2026 06:19:27 | +116 (17) -> +182 (16) | base exits: maker at the target 9, time-out taker 8 | row exits: maker at the target 9, time-out taker 7
- HEMIUSDT|5 | 04.09.2026 20:12:50 | +69 (191) -> +108 (185) | base exits: maker at the target 152, time-out taker 39 | row exits: maker at the target 150, time-out taker 35
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +226 (22) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 14, time-out taker 8
- ARIAUSDT|12 | 02.11.2026 13:02:36 | +362 (171) -> +280 (156) | base exits: maker at the target 106, time-out taker 65 | row exits: maker at the target 92, time-out taker 64
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -635 (28) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 9, taker at arming 1, time-out taker 18
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +713 (91) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 70, taker at arming 1, time-out taker 20
- SIRENUSDT|8 | 16.03.2026 22:36:11 | +124 (69) -> +85 (66) | base exits: maker at the target 39, time-out taker 30 | row exits: maker at the target 36, time-out taker 30
- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> +77 (96) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 73, taker at arming 2, time-out taker 21

### re-arm cool-down: a rung stays off until the price is back at the centre: 30 episodes changed (9 up / 21 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -278 (137) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 85, time-out taker 52
- SWARMSUSDT|6 | 27.04.2026 19:21:23 | -121 (23) -> -75 (23) | base exits: maker at the target 10, time-out taker 13 | row exits: maker at the target 10, time-out taker 13
- XNYUSDT|20 | 10.08.2026 08:01:21 | -7 (7) -> +4 (4) | base exits: time-out taker 7 | row exits: time-out taker 4
- TUTUSDT|3 | 03.08.2026 22:01:39 | -83 (47) -> -76 (46) | base exits: maker at the target 17, time-out taker 30 | row exits: maker at the target 17, time-out taker 29
- ARIAUSDT|9 | 13.04.2026 10:50:03 | +99 (37) -> +105 (37) | base exits: maker at the target 27, time-out taker 10 | row exits: maker at the target 27, time-out taker 10
- BULLAUSDT|12 | 06.04.2026 00:55:07 | +93 (53) -> +97 (52) | base exits: maker at the target 19, time-out taker 34 | row exits: maker at the target 19, time-out taker 33
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> -533 (11) | base exits: maker at the target 5, time-out taker 11 | row exits: time-out taker 11
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -618 (30) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 11, taker at arming 1, time-out taker 18
- SIRENUSDT|8 | 16.03.2026 22:36:11 | +124 (69) -> +85 (66) | base exits: maker at the target 39, time-out taker 30 | row exits: maker at the target 36, time-out taker 30
- UAIUSDT|32 | 07.11.2026 15:22:20 | -389 (34) -> -420 (30) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 8, time-out taker 22
- NFPUSDT|8 | 30.06.2026 02:36:26 | -180 (76) -> -205 (75) | base exits: maker at the target 29, time-out taker 47 | row exits: maker at the target 28, time-out taker 47
- UAIUSDT|6 | 13.03.2026 01:29:03 | +56 (7) -> +32 (5) | base exits: time-out taker 7 | row exits: time-out taker 5

### exit at 10 s if not back + the rung stays off until the price is back at the centre: 534 episodes changed (187 up / 347 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- UAIUSDT|32 | 07.11.2026 15:22:20 | -389 (34) -> +362 (30) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 3, time-out taker 27
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -23 (60) | base exits: maker at the target 20, time-out taker 31 | row exits: time-out taker 60
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +48 (202) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 15, time-out taker 187
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -138 (37) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 4, taker at arming 1, time-out taker 32
- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> +134 (25) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 2, time-out taker 23
- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> +443 (104) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 47, taker at arming 3, time-out taker 54
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +110 (75) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 21, time-out taker 54
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> -76 (98) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 18, taker at arming 1, time-out taker 79
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> -75 (101) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 44, taker at arming 2, time-out taker 55
- ESPORTSUSDT|12 | 22.06.2026 04:34:19 | +401 (94) -> -123 (98) | base exits: maker at the target 53, time-out taker 41 | row exits: maker at the target 20, time-out taker 78
- KOMAUSDT|13 | 30.07.2026 14:51:13 | +265 (20) -> -154 (20) | base exits: maker at the target 5, time-out taker 15 | row exits: time-out taker 20
- TACUSDT|8 | 29.06.2026 16:23:05 | +403 (32) -> +71 (37) | base exits: maker at the target 16, time-out taker 16 | row exits: time-out taker 37

### exit at 30 s if not back + the rung stays off until the price is back at the centre: 520 episodes changed (196 up / 324 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- UAIUSDT|32 | 07.11.2026 15:22:20 | -389 (34) -> +325 (30) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 3, time-out taker 27
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +189 (200) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 34, time-out taker 166
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> +43 (59) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 5, time-out taker 54
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -69 (37) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 5, taker at arming 1, time-out taker 31
- NFPUSDT|8 | 30.06.2026 02:36:26 | -180 (76) -> +182 (85) | base exits: maker at the target 29, time-out taker 47 | row exits: maker at the target 8, time-out taker 77
- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> +137 (24) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 3, time-out taker 21
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +415 (77) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 29, time-out taker 48
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> +77 (111) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 73, taker at arming 2, time-out taker 36
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +297 (102) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 38, taker at arming 1, time-out taker 63
- BANKUSDT|7 | 27.07.2026 06:19:27 | +116 (17) -> -257 (29) | base exits: maker at the target 9, time-out taker 8 | row exits: maker at the target 6, time-out taker 23
- ESPORTSUSDT|12 | 22.06.2026 04:34:19 | +401 (94) -> +35 (98) | base exits: maker at the target 53, time-out taker 41 | row exits: maker at the target 26, time-out taker 72
- KOMAUSDT|13 | 30.07.2026 14:51:13 | +265 (20) -> -78 (20) | base exits: maker at the target 5, time-out taker 15 | row exits: time-out taker 20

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

### no re-arm of a rung within the window (one fill per rung and window): 310 episodes changed (83 up / 227 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +58 (50) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 25, time-out taker 25
- UAIUSDT|32 | 07.11.2026 15:22:20 | -389 (34) -> -40 (21) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 6, time-out taker 15
- AGTUSDT|51 | 20.10.2026 12:14:05 | -202 (18) -> +92 (14) | base exits: maker at the target 4, time-out taker 14 | row exits: maker at the target 4, time-out taker 10
- BRUSDT|2 | 22.03.2026 01:41:45 | -161 (25) -> +39 (21) | base exits: maker at the target 16, time-out taker 9 | row exits: maker at the target 14, time-out taker 7
- UAIUSDT|16 | 30.07.2026 02:52:00 | -298 (15) -> -118 (11) | base exits: maker at the target 5, time-out taker 10 | row exits: maker at the target 5, time-out taker 6
- PIPPINUSDT|18 | 03.04.2026 20:06:29 | -157 (29) -> +22 (21) | base exits: maker at the target 18, time-out taker 11 | row exits: maker at the target 15, time-out taker 6
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +2 (18) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 10, time-out taker 8
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> +138 (28) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 22, time-out taker 6
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +342 (49) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 36, taker at arming 1, time-out taker 12
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> -103 (52) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 33, time-out taker 19
- AKEUSDT|21 | 13.08.2026 23:53:05 | +479 (46) -> +207 (22) | base exits: maker at the target 40, taker at arming 2, time-out taker 4 | row exits: maker at the target 17, taker at arming 2, time-out taker 3
- AKEUSDT|19 | 23.07.2026 22:22:44 | +307 (237) -> +49 (52) | base exits: maker at the target 220, taker at arming 7, time-out taker 10 | row exits: maker at the target 48, taker at arming 1, time-out taker 3

### one fill per side and window: 466 episodes changed (110 up / 356 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- UAIUSDT|32 | 07.11.2026 15:22:20 | -389 (34) -> +125 (12) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 4, time-out taker 8
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +104 (23) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 16, time-out taker 7
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -162 (6) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 3, time-out taker 3
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> +9 (2) | base exits: maker at the target 5, time-out taker 11 | row exits: time-out taker 2
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -172 (14) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 5, time-out taker 9
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> -78 (4) | base exits: maker at the target 3, time-out taker 5 | row exits: maker at the target 3, time-out taker 1
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> -296 (9) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 5, time-out taker 4
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +223 (27) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 20, time-out taker 7
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> -78 (14) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 9, time-out taker 5
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +111 (22) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 18, taker at arming 1, time-out taker 3
- ESPORTSUSDT|20 | 16.07.2026 09:23:45 | +291 (56) -> -138 (20) | base exits: maker at the target 22, time-out taker 34 | row exits: maker at the target 7, time-out taker 13
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +60 (3) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 2, taker at arming 1

## 3. 500 $ flat on every rung

| row | usd | change | fills | coins_up_down | wins | small_minus | tails |
|---|---|---|---|---|---|---|---|
| base (the old setting) | 16 766 | 0 | 8533 |  | 6452 / +52,439 | 734 / -1,654 | 1347 / -34,019 |
| size grows with depth 1:2:3:4:5 (same notional for a full ladder) | 13 320 | -3 446 | 8533 | 33 / 66 | 6452 / +35,597 | 1182 / -2,273 | 899 / -20,004 |
| size grows with depth 1:4:9:16:25 (same notional for a full ladder) | 11 237 | -5 529 | 8533 | 33 / 66 | 6452 / +26,835 | 1565 / -1,983 | 516 / -13,615 |

### size grows with depth 1:2:3:4:5 (same notional for a full ladder): 561 episodes changed (187 up / 374 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> +338 (100) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 76, taker at arming 3, time-out taker 21
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -329 (51) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 20, time-out taker 31
- BANKUSDT|7 | 27.07.2026 06:19:27 | +116 (17) -> +256 (17) | base exits: maker at the target 9, time-out taker 8 | row exits: maker at the target 9, time-out taker 8
- LABUSDT|14 | 03.06.2026 01:37:10 | -18 (12) -> +86 (12) | base exits: maker at the target 5, time-out taker 7 | row exits: maker at the target 5, time-out taker 7
- AGTUSDT|51 | 20.10.2026 12:14:05 | -202 (18) -> -100 (18) | base exits: maker at the target 4, time-out taker 14 | row exits: maker at the target 4, time-out taker 14
- UAIUSDT|16 | 30.07.2026 02:52:00 | -298 (15) -> -202 (15) | base exits: maker at the target 5, time-out taker 10 | row exits: maker at the target 5, time-out taker 10
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +727 (77) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 54, time-out taker 23
- AKEUSDT|21 | 13.08.2026 23:53:05 | +479 (46) -> +264 (46) | base exits: maker at the target 40, taker at arming 2, time-out taker 4 | row exits: maker at the target 40, taker at arming 2, time-out taker 4
- AINUSDT|37 | 26.10.2026 17:01:00 | +286 (105) -> +75 (105) | base exits: maker at the target 86, taker at arming 3, time-out taker 16 | row exits: maker at the target 86, taker at arming 3, time-out taker 16
- BRUSDT|28 | 19.10.2026 00:18:35 | +262 (26) -> +110 (26) | base exits: maker at the target 11, taker at arming 4, time-out taker 11 | row exits: maker at the target 11, taker at arming 4, time-out taker 11
- TUTUSDT|4 | 09.08.2026 11:17:16 | +210 (5) -> +87 (5) | base exits: maker at the target 3, time-out taker 2 | row exits: maker at the target 3, time-out taker 2
- UAIUSDT|32 | 07.11.2026 15:22:20 | -389 (34) -> -511 (34) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 9, time-out taker 25

### size grows with depth 1:4:9:16:25 (same notional for a full ladder): 561 episodes changed (182 up / 379 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> +457 (100) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 76, taker at arming 3, time-out taker 21
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -230 (51) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 20, time-out taker 31
- BANKUSDT|7 | 27.07.2026 06:19:27 | +116 (17) -> +354 (17) | base exits: maker at the target 9, time-out taker 8 | row exits: maker at the target 9, time-out taker 8
- AGTUSDT|51 | 20.10.2026 12:14:05 | -202 (18) -> -21 (18) | base exits: maker at the target 4, time-out taker 14 | row exits: maker at the target 4, time-out taker 14
- EVAAUSDT|13 | 07.05.2026 06:14:04 | -45 (32) -> +136 (32) | base exits: maker at the target 14, time-out taker 18 | row exits: maker at the target 14, time-out taker 18
- LABUSDT|14 | 03.06.2026 01:37:10 | -18 (12) -> +153 (12) | base exits: maker at the target 5, time-out taker 7 | row exits: maker at the target 5, time-out taker 7
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +546 (77) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 54, time-out taker 23
- AINUSDT|37 | 26.10.2026 17:01:00 | +286 (105) -> -43 (105) | base exits: maker at the target 86, taker at arming 3, time-out taker 16 | row exits: maker at the target 86, taker at arming 3, time-out taker 16
- AKEUSDT|21 | 13.08.2026 23:53:05 | +479 (46) -> +173 (46) | base exits: maker at the target 40, taker at arming 2, time-out taker 4 | row exits: maker at the target 40, taker at arming 2, time-out taker 4
- BRUSDT|28 | 19.10.2026 00:18:35 | +262 (26) -> +42 (26) | base exits: maker at the target 11, taker at arming 4, time-out taker 11 | row exits: maker at the target 11, taker at arming 4, time-out taker 11
- UAIUSDT|32 | 07.11.2026 15:22:20 | -389 (34) -> -576 (34) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 9, time-out taker 25
- TUTUSDT|4 | 09.08.2026 11:17:16 | +210 (5) -> +33 (5) | base exits: maker at the target 3, time-out taker 2 | row exits: maker at the target 3, time-out taker 2

## 4. the exit target = the centre fixed at the entry

| row | usd | change | fills | coins_up_down | wins | small_minus | tails |
|---|---|---|---|---|---|---|---|
| base (the old setting) | 16 766 | 0 | 8533 |  | 6452 / +52,439 | 734 / -1,654 | 1347 / -34,019 |
| exit target on the live centre | 17 385 | 620 | 9422 | 52 / 46 | 7056 / +42,758 | 1381 / -2,390 | 985 / -22,982 |

### exit target on the live centre: 542 episodes changed (223 up / 319 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +447 (210) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 210
- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> +214 (25) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 24, time-out taker 1
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +876 (36) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 35, time-out taker 1
- UAIUSDT|26 | 21.09.2026 18:47:05 | +146 (18) -> +493 (18) | base exits: maker at the target 7, taker at arming 3, time-out taker 8 | row exits: maker at the target 15, taker at arming 3
- TAKEUSDT|4 | 14.04.2026 14:01:12 | -293 (8) -> -33 (12) | base exits: time-out taker 8 | row exits: maker at the target 12
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -239 (60) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 56, time-out taker 4
- TUTUSDT|4 | 09.08.2026 11:17:16 | +210 (5) -> -65 (5) | base exits: maker at the target 3, time-out taker 2 | row exits: maker at the target 5
- ARIAUSDT|11 | 23.10.2026 12:51:03 | +104 (107) -> -127 (130) | base exits: maker at the target 56, time-out taker 51 | row exits: maker at the target 130
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> +7 (91) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 72, taker at arming 2, time-out taker 17
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> -531 (16) | base exits: maker at the target 5, time-out taker 11 | row exits: maker at the target 11, time-out taker 5
- AKEUSDT|22 | 26.08.2026 15:43:07 | +263 (62) -> +54 (63) | base exits: maker at the target 51, taker at arming 2, time-out taker 9 | row exits: maker at the target 57, taker at arming 2, time-out taker 4
- HUSDT|7 | 01.06.2026 05:05:14 | +155 (4) -> -11 (4) | base exits: maker at the target 4 | row exits: maker at the target 4

## 5. the Kalman gain 0.05 / s and the 1 800-s sigma, the same for every coin

| row | usd | change | fills | coins_up_down | wins | small_minus | tails |
|---|---|---|---|---|---|---|---|
| base (the old setting) | 16 766 | 0 | 8533 |  | 6452 / +52,439 | 734 / -1,654 | 1347 / -34,019 |
| Kalman gain 0.02 / sigma window 600 s | 6 935 | -9 831 | 3916 | 30 / 70 | 2930 / +24,719 | 342 / -795 | 644 / -16,990 |
| Kalman gain 0.02 / sigma window 1800 s | 11 935 | -4 831 | 3940 | 32 / 67 | 2961 / +30,331 | 295 / -698 | 684 / -17,699 |
| Kalman gain 0.02 / sigma window 3600 s | 13 207 | -3 559 | 4077 | 45 / 54 | 3039 / +35,705 | 289 / -691 | 749 / -21,807 |
| Kalman gain 0.05 / sigma window 600 s | 13 617 | -3 149 | 8272 | 43 / 54 | 6293 / +44,826 | 733 / -1,635 | 1246 / -29,574 |
| Kalman gain 0.05 / sigma window 3600 s | 18 341 | 1 575 | 9070 | 57 / 41 | 6855 / +61,251 | 705 / -1,587 | 1510 / -41,323 |
| Kalman gain 0.1 / sigma window 600 s | 16 817 | 51 | 15098 | 59 / 41 | 11601 / +66,635 | 1424 / -3,109 | 2073 / -46,709 |
| Kalman gain 0.1 / sigma window 1800 s | 20 098 | 3 332 | 15736 | 57 / 43 | 12079 / +76,994 | 1349 / -2,955 | 2308 / -53,941 |
| Kalman gain 0.1 / sigma window 3600 s | 21 630 | 4 864 | 16708 | 67 / 34 | 12889 / +88,143 | 1295 / -2,833 | 2524 / -63,679 |
| Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma | 13 901 | -2 865 | 41259 | 49 / 52 | 32198 / +116,831 | 4018 / -8,896 | 5043 / -94,035 |
| Kalman gain 0.02 / sigma window 1800 s, ladder in its own sigma | 17 853 | 1 087 | 10968 | 57 / 43 | 8231 / +60,297 | 996 / -2,249 | 1741 / -40,194 |
| Kalman gain 0.02 / sigma window 3600 s, ladder in its own sigma | 14 843 | -1 922 | 6337 | 46 / 52 | 4749 / +47,190 | 456 / -1,103 | 1132 / -31,244 |
| Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma | 17 255 | 489 | 28446 | 61 / 41 | 22391 / +93,409 | 2536 / -5,894 | 3519 / -70,261 |
| Kalman gain 0.05 / sigma window 3600 s, ladder in its own sigma | 14 512 | -2 254 | 4892 | 46 / 52 | 3665 / +42,416 | 309 / -733 | 918 / -27,170 |
| Kalman gain 0.1 / sigma window 600 s, ladder in its own sigma | 16 902 | 136 | 25236 | 60 / 42 | 19931 / +82,940 | 2306 / -5,269 | 2999 / -60,769 |
| Kalman gain 0.1 / sigma window 1800 s, ladder in its own sigma | 16 253 | -513 | 7990 | 47 / 50 | 6109 / +48,663 | 660 / -1,479 | 1221 / -30,931 |
| Kalman gain 0.1 / sigma window 3600 s, ladder in its own sigma | 14 168 | -2 598 | 4575 | 46 / 52 | 3434 / +40,635 | 283 / -650 | 858 / -25,816 |

### Kalman gain 0.02 / sigma window 600 s: 571 episodes changed (183 up / 388 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- TAKEUSDT|4 | 14.04.2026 14:01:12 | -293 (8) -> +51 (4) | base exits: time-out taker 8 | row exits: time-out taker 4
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -54 (72) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 40, time-out taker 32
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -268 (14) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 6, time-out taker 8
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -212 (30) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 15, time-out taker 15
- AGTUSDT|51 | 20.10.2026 12:14:05 | -202 (18) -> +56 (4) | base exits: maker at the target 4, time-out taker 14 | row exits: time-out taker 4
- EPICUSDT|5 | 31.07.2026 19:38:06 | -237 (9) -> +9 (1) | base exits: maker at the target 4, time-out taker 5 | row exits: maker at the target 1
- TACUSDT|11 | 07.07.2026 19:17:17 | -156 (2) -> -994 (4) | base exits: time-out taker 2 | row exits: time-out taker 4
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +127 (36) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 25, time-out taker 11
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +410 (22) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 14, taker at arming 1, time-out taker 7
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> -37 (5) | base exits: maker at the target 22, time-out taker 8 | row exits: time-out taker 5
- AINUSDT|37 | 26.10.2026 17:01:00 | +286 (105) -> -125 (38) | base exits: maker at the target 86, taker at arming 3, time-out taker 16 | row exits: maker at the target 25, taker at arming 2, time-out taker 11
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> +259 (37) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 35, taker at arming 1, time-out taker 1

### Kalman gain 0.02 / sigma window 1800 s: 563 episodes changed (199 up / 364 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- TAKEUSDT|4 | 14.04.2026 14:01:12 | -293 (8) -> +150 (8) | base exits: time-out taker 8 | row exits: time-out taker 8
- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> +545 (60) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 50, taker at arming 3, time-out taker 7
- LABUSDT|14 | 03.06.2026 01:37:10 | -18 (12) -> +217 (11) | base exits: maker at the target 5, time-out taker 7 | row exits: maker at the target 4, time-out taker 7
- AINUSDT|41 | 03.11.2026 00:25:20 | -316 (91) -> -88 (49) | base exits: maker at the target 58, taker at arming 2, time-out taker 31 | row exits: maker at the target 34, time-out taker 15
- BANKUSDT|7 | 27.07.2026 06:19:27 | +116 (17) -> +326 (10) | base exits: maker at the target 9, time-out taker 8 | row exits: maker at the target 7, time-out taker 3
- AGTUSDT|32 | 20.07.2026 09:31:31 | -195 (9) -> +14 (6) | base exits: taker at arming 1, time-out taker 8 | row exits: maker at the target 1, time-out taker 5
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +612 (32) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 21, time-out taker 11
- AINUSDT|37 | 26.10.2026 17:01:00 | +286 (105) -> -46 (56) | base exits: maker at the target 86, taker at arming 3, time-out taker 16 | row exits: maker at the target 44, taker at arming 3, time-out taker 9
- AKEUSDT|21 | 13.08.2026 23:53:05 | +479 (46) -> +150 (17) | base exits: maker at the target 40, taker at arming 2, time-out taker 4 | row exits: maker at the target 10, taker at arming 1, time-out taker 6
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +153 (5) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 3, taker at arming 2
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> -577 (8) | base exits: maker at the target 5, time-out taker 11 | row exits: time-out taker 8
- TACUSDT|5 | 30.04.2026 20:30:57 | +306 (7) -> +71 (1) | base exits: maker at the target 7 | row exits: maker at the target 1

### Kalman gain 0.02 / sigma window 3600 s: 571 episodes changed (223 up / 348 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +1361 (37) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 31, time-out taker 6
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -187 (22) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 7, time-out taker 15
- TAKEUSDT|4 | 14.04.2026 14:01:12 | -293 (8) -> -33 (9) | base exits: time-out taker 8 | row exits: maker at the target 1, time-out taker 8
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> +816 (125) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 115, taker at arming 2, time-out taker 8
- LABUSDT|14 | 03.06.2026 01:37:10 | -18 (12) -> +191 (10) | base exits: maker at the target 5, time-out taker 7 | row exits: maker at the target 4, time-out taker 6
- AIOUSDT|6 | 31.07.2026 09:00:10 | +0 (0) -> +184 (4) | base exits:  | row exits: maker at the target 4
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -1105 (78) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 38, time-out taker 40
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> -683 (10) | base exits: maker at the target 5, time-out taker 11 | row exits: time-out taker 10
- FHEUSDT|5 | 21.01.2026 09:35:18 | +474 (20) -> +158 (6) | base exits: maker at the target 13, taker at arming 6, time-out taker 1 | row exits: maker at the target 4, taker at arming 2
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -799 (35) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 8, time-out taker 27
- UAIUSDT|32 | 07.11.2026 15:22:20 | -389 (34) -> -680 (22) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 4, time-out taker 18
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +693 (37) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 27, time-out taker 10

### Kalman gain 0.05 / sigma window 600 s: 595 episodes changed (273 up / 322 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -5 (140) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 92, time-out taker 48
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -223 (31) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 19, taker at arming 1, time-out taker 11
- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> +106 (15) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 9, time-out taker 6
- TAKEUSDT|4 | 14.04.2026 14:01:12 | -293 (8) -> +16 (4) | base exits: time-out taker 8 | row exits: time-out taker 4
- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> +418 (94) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 75, taker at arming 4, time-out taker 15
- BRUSDT|2 | 22.03.2026 01:41:45 | -161 (25) -> +106 (21) | base exits: maker at the target 16, time-out taker 9 | row exits: maker at the target 19, time-out taker 2
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> -23 (56) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 43, time-out taker 13
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +90 (11) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 5, time-out taker 6
- HUSDT|8 | 09.06.2026 01:08:58 | -98 (4) -> -503 (8) | base exits: time-out taker 4 | row exits: maker at the target 1, time-out taker 7
- TACUSDT|11 | 07.07.2026 19:17:17 | -156 (2) -> -556 (2) | base exits: time-out taker 2 | row exits: time-out taker 2
- BROCCOLIF3BUSDT|11 | 13.04.2026 21:49:35 | +147 (45) -> -85 (28) | base exits: maker at the target 31, taker at arming 5, time-out taker 9 | row exits: maker at the target 18, time-out taker 10
- ESPORTSUSDT|20 | 16.07.2026 09:23:45 | +291 (56) -> +64 (57) | base exits: maker at the target 22, time-out taker 34 | row exits: maker at the target 19, time-out taker 38

### Kalman gain 0.05 / sigma window 3600 s: 577 episodes changed (314 up / 263 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +1720 (64) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 56, time-out taker 8
- TACUSDT|17 | 23.08.2026 00:21:38 | +0 (0) -> +324 (2) | base exits:  | row exits: time-out taker 2
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -272 (39) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 19, taker at arming 1, time-out taker 19
- TUTUSDT|4 | 09.08.2026 11:17:16 | +210 (5) -> +509 (14) | base exits: maker at the target 3, time-out taker 2 | row exits: maker at the target 11, time-out taker 3
- NAORISUSDT|7 | 13.03.2026 11:47:07 | +56 (6) -> +297 (31) | base exits: maker at the target 5, time-out taker 1 | row exits: maker at the target 31
- NFPUSDT|8 | 30.06.2026 02:36:26 | -180 (76) -> +59 (88) | base exits: maker at the target 29, time-out taker 47 | row exits: maker at the target 35, time-out taker 53
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -1178 (149) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 90, time-out taker 59
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -1066 (66) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 25, time-out taker 41
- EVAAUSDT|23 | 12.07.2026 04:35:10 | +0 (0) -> -456 (3) | base exits:  | row exits: time-out taker 3
- BANKUSDT|7 | 27.07.2026 06:19:27 | +116 (17) -> -295 (21) | base exits: maker at the target 9, time-out taker 8 | row exits: maker at the target 9, time-out taker 12
- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> -497 (33) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 12, time-out taker 21
- ESPORTSUSDT|20 | 16.07.2026 09:23:45 | +291 (56) -> +46 (71) | base exits: maker at the target 22, time-out taker 34 | row exits: maker at the target 27, time-out taker 44

### Kalman gain 0.1 / sigma window 600 s: 668 episodes changed (397 up / 271 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> +197 (39) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 22, time-out taker 17
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -89 (225) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 160, time-out taker 65
- TAKEUSDT|4 | 14.04.2026 14:01:12 | -293 (8) -> -7 (17) | base exits: time-out taker 8 | row exits: maker at the target 8, time-out taker 9
- EPICUSDT|5 | 31.07.2026 19:38:06 | -237 (9) -> +23 (4) | base exits: maker at the target 4, time-out taker 5 | row exits: maker at the target 4
- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> +368 (144) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 120, taker at arming 4, time-out taker 20
- SIRENUSDT|23 | 14.06.2026 01:14:04 | +140 (52) -> +386 (86) | base exits: maker at the target 26, taker at arming 1, time-out taker 25 | row exits: maker at the target 52, taker at arming 2, time-out taker 32
- HUSDT|8 | 09.06.2026 01:08:58 | -98 (4) -> -751 (9) | base exits: time-out taker 4 | row exits: maker at the target 1, time-out taker 8
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> -135 (21) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 14, time-out taker 7
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +306 (115) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 95, taker at arming 2, time-out taker 18
- ESPORTSUSDT|20 | 16.07.2026 09:23:45 | +291 (56) -> -143 (97) | base exits: maker at the target 22, time-out taker 34 | row exits: maker at the target 38, time-out taker 59
- AKEUSDT|4 | 24.02.2026 23:43:23 | +39 (28) -> -299 (34) | base exits: maker at the target 6, taker at arming 5, time-out taker 17 | row exits: maker at the target 9, taker at arming 6, time-out taker 19
- SKYAIUSDT|7 | 21.05.2026 18:05:40 | -79 (56) -> -395 (92) | base exits: maker at the target 35, taker at arming 5, time-out taker 16 | row exits: maker at the target 61, taker at arming 6, time-out taker 25

### Kalman gain 0.1 / sigma window 1800 s: 661 episodes changed (383 up / 278 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +1266 (59) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 49, time-out taker 10
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +1242 (173) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 149, taker at arming 2, time-out taker 22
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +44 (242) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 173, taker at arming 1, time-out taker 68
- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> +23 (48) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 27, time-out taker 21
- SIRENUSDT|23 | 14.06.2026 01:14:04 | +140 (52) -> +374 (96) | base exits: maker at the target 26, taker at arming 1, time-out taker 25 | row exits: maker at the target 56, taker at arming 2, time-out taker 38
- QUSDT|18 | 16.10.2026 19:16:21 | +187 (127) -> +412 (211) | base exits: maker at the target 103, taker at arming 4, time-out taker 20 | row exits: maker at the target 174, taker at arming 9, time-out taker 28
- BANKUSDT|7 | 27.07.2026 06:19:27 | +116 (17) -> -206 (26) | base exits: maker at the target 9, time-out taker 8 | row exits: maker at the target 11, time-out taker 15
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> +268 (168) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 143, taker at arming 6, time-out taker 19
- SKYAIUSDT|7 | 21.05.2026 18:05:40 | -79 (56) -> -371 (94) | base exits: maker at the target 35, taker at arming 5, time-out taker 16 | row exits: maker at the target 65, taker at arming 5, time-out taker 24
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -775 (92) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 42, time-out taker 50
- ESPORTSUSDT|20 | 16.07.2026 09:23:45 | +291 (56) -> +13 (106) | base exits: maker at the target 22, time-out taker 34 | row exits: maker at the target 48, time-out taker 58
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> -50 (152) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 95, taker at arming 3, time-out taker 54

### Kalman gain 0.1 / sigma window 3600 s: 651 episodes changed (413 up / 238 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +1880 (103) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 90, taker at arming 1, time-out taker 12
- QUSDT|18 | 16.10.2026 19:16:21 | +187 (127) -> +579 (225) | base exits: maker at the target 103, taker at arming 4, time-out taker 20 | row exits: maker at the target 187, taker at arming 7, time-out taker 31
- TUTUSDT|4 | 09.08.2026 11:17:16 | +210 (5) -> +600 (28) | base exits: maker at the target 3, time-out taker 2 | row exits: maker at the target 23, time-out taker 5
- AKEUSDT|11 | 16.04.2026 10:04:13 | +153 (17) -> +539 (48) | base exits: maker at the target 16, time-out taker 1 | row exits: maker at the target 48
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +1122 (195) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 163, taker at arming 3, time-out taker 29
- AKEUSDT|21 | 13.08.2026 23:53:05 | +479 (46) -> +817 (75) | base exits: maker at the target 40, taker at arming 2, time-out taker 4 | row exits: maker at the target 69, taker at arming 2, time-out taker 4
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -1180 (103) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 49, time-out taker 54
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -1066 (256) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 186, time-out taker 70
- BANKUSDT|7 | 27.07.2026 06:19:27 | +116 (17) -> -456 (42) | base exits: maker at the target 9, time-out taker 8 | row exits: maker at the target 22, time-out taker 20
- AKEUSDT|22 | 26.08.2026 15:43:07 | +263 (62) -> -126 (109) | base exits: maker at the target 51, taker at arming 2, time-out taker 9 | row exits: maker at the target 85, taker at arming 5, time-out taker 19
- AGTUSDT|51 | 20.10.2026 12:14:05 | -202 (18) -> -577 (32) | base exits: maker at the target 4, time-out taker 14 | row exits: maker at the target 9, time-out taker 23
- EVAAUSDT|23 | 12.07.2026 04:35:52 | +0 (0) -> -359 (4) | base exits:  | row exits: maker at the target 2, time-out taker 2

### Kalman gain 0.02 / sigma window 600 s, ladder in its own sigma: 725 episodes changed (412 up / 313 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- HUSDT|9 | 14.06.2026 20:47:21 | +42 (1) -> +497 (83) | base exits: maker at the target 1 | row exits: maker at the target 69, taker at arming 1, time-out taker 13
- AKEUSDT|31 | 20.09.2026 18:25:43 | +177 (28) -> +601 (277) | base exits: maker at the target 23, time-out taker 5 | row exits: maker at the target 235, taker at arming 6, time-out taker 36
- SIRENUSDT|23 | 14.06.2026 01:14:04 | +140 (52) -> +562 (331) | base exits: maker at the target 26, taker at arming 1, time-out taker 25 | row exits: maker at the target 237, taker at arming 1, time-out taker 93
- AINUSDT|29 | 16.09.2026 13:31:40 | +108 (10) -> +485 (176) | base exits: maker at the target 10 | row exits: maker at the target 146, taker at arming 4, time-out taker 26
- LABUSDT|13 | 01.06.2026 07:59:32 | +150 (13) -> +479 (156) | base exits: maker at the target 6, taker at arming 7 | row exits: maker at the target 124, taker at arming 11, time-out taker 21
- TAKEUSDT|4 | 14.04.2026 14:01:12 | -293 (8) -> +31 (360) | base exits: time-out taker 8 | row exits: maker at the target 287, taker at arming 9, time-out taker 64
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> -1037 (732) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 586, taker at arming 10, time-out taker 136
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> -215 (31) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 20, taker at arming 1, time-out taker 10
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +123 (327) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 261, taker at arming 1, time-out taker 65
- HUSDT|8 | 09.06.2026 01:08:58 | -98 (4) -> -682 (46) | base exits: time-out taker 4 | row exits: maker at the target 31, time-out taker 15
- ESPORTSUSDT|20 | 16.07.2026 09:23:45 | +291 (56) -> -183 (118) | base exits: maker at the target 22, time-out taker 34 | row exits: maker at the target 48, time-out taker 70
- TAKEUSDT|5 | 19.04.2026 05:36:02 | +67 (13) -> -330 (428) | base exits: maker at the target 5, time-out taker 8 | row exits: maker at the target 337, taker at arming 26, time-out taker 65

### Kalman gain 0.02 / sigma window 1800 s, ladder in its own sigma: 607 episodes changed (326 up / 281 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> +427 (107) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 82, taker at arming 5, time-out taker 20
- ARIAUSDT|9 | 13.04.2026 10:50:03 | +99 (37) -> +317 (134) | base exits: maker at the target 27, time-out taker 10 | row exits: maker at the target 98, time-out taker 36
- BULLAUSDT|12 | 06.04.2026 00:55:07 | +93 (53) -> +268 (66) | base exits: maker at the target 19, time-out taker 34 | row exits: maker at the target 28, time-out taker 38
- NFPUSDT|3 | 30.05.2026 14:18:52 | +31 (7) -> +195 (37) | base exits: maker at the target 3, time-out taker 4 | row exits: maker at the target 23, time-out taker 14
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -328 (56) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 28, time-out taker 28
- AINUSDT|41 | 03.11.2026 00:25:20 | -316 (91) -> -166 (98) | base exits: maker at the target 58, taker at arming 2, time-out taker 31 | row exits: maker at the target 69, taker at arming 3, time-out taker 26
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +428 (82) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 57, time-out taker 25
- HUSDT|8 | 09.06.2026 01:08:58 | -98 (4) -> -343 (7) | base exits: time-out taker 4 | row exits: maker at the target 1, time-out taker 6
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> -530 (16) | base exits: maker at the target 5, time-out taker 11 | row exits: time-out taker 16
- AKEUSDT|4 | 24.02.2026 23:43:23 | +39 (28) -> -142 (27) | base exits: maker at the target 6, taker at arming 5, time-out taker 17 | row exits: maker at the target 4, taker at arming 5, time-out taker 18
- SKYAIUSDT|6 | 04.05.2026 09:56:24 | +174 (72) -> +25 (94) | base exits: maker at the target 60, taker at arming 2, time-out taker 10 | row exits: maker at the target 78, time-out taker 16
- AKEUSDT|21 | 13.08.2026 23:53:05 | +479 (46) -> +359 (49) | base exits: maker at the target 40, taker at arming 2, time-out taker 4 | row exits: maker at the target 39, taker at arming 1, time-out taker 9

### Kalman gain 0.02 / sigma window 3600 s, ladder in its own sigma: 575 episodes changed (254 up / 321 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +1347 (59) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 48, taker at arming 1, time-out taker 10
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -188 (29) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 9, time-out taker 20
- TAKEUSDT|4 | 14.04.2026 14:01:12 | -293 (8) -> -14 (10) | base exits: time-out taker 8 | row exits: maker at the target 2, time-out taker 8
- LABUSDT|14 | 03.06.2026 01:37:10 | -18 (12) -> +201 (12) | base exits: maker at the target 5, time-out taker 7 | row exits: maker at the target 6, time-out taker 6
- ESPORTSUSDT|10 | 16.06.2026 15:24:56 | -266 (52) -> -48 (28) | base exits: maker at the target 25, time-out taker 27 | row exits: maker at the target 8, time-out taker 20
- QUSDT|18 | 16.10.2026 19:16:21 | +187 (127) -> +398 (93) | base exits: maker at the target 103, taker at arming 4, time-out taker 20 | row exits: maker at the target 76, taker at arming 2, time-out taker 15
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -1442 (37) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 9, time-out taker 28
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -1028 (38) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 7, time-out taker 31
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> -649 (12) | base exits: maker at the target 5, time-out taker 11 | row exits: time-out taker 12
- BANKUSDT|7 | 27.07.2026 06:19:27 | +116 (17) -> -176 (24) | base exits: maker at the target 9, time-out taker 8 | row exits: maker at the target 13, time-out taker 11
- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> -501 (26) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 5, time-out taker 21
- AGTUSDT|51 | 20.10.2026 12:14:05 | -202 (18) -> -457 (17) | base exits: maker at the target 4, time-out taker 14 | row exits: time-out taker 17

### Kalman gain 0.05 / sigma window 600 s, ladder in its own sigma: 702 episodes changed (414 up / 288 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -172 (28) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 18, taker at arming 1, time-out taker 9
- LABUSDT|13 | 01.06.2026 07:59:32 | +150 (13) -> +550 (287) | base exits: maker at the target 6, taker at arming 7 | row exits: maker at the target 243, taker at arming 18, time-out taker 26
- AINUSDT|29 | 16.09.2026 13:31:40 | +108 (10) -> +452 (98) | base exits: maker at the target 10 | row exits: maker at the target 84, taker at arming 3, time-out taker 11
- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> +123 (15) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 9, time-out taker 6
- SIRENUSDT|23 | 14.06.2026 01:14:04 | +140 (52) -> +476 (261) | base exits: maker at the target 26, taker at arming 1, time-out taker 25 | row exits: maker at the target 181, taker at arming 3, time-out taker 77
- TAKEUSDT|4 | 14.04.2026 14:01:12 | -293 (8) -> +40 (92) | base exits: time-out taker 8 | row exits: maker at the target 62, time-out taker 30
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> -454 (423) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 318, taker at arming 7, time-out taker 98
- HUSDT|8 | 09.06.2026 01:08:58 | -98 (4) -> -766 (16) | base exits: time-out taker 4 | row exits: maker at the target 6, time-out taker 10
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> -111 (23) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 16, time-out taker 7
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +217 (212) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 177, time-out taker 35
- SKYAIUSDT|7 | 21.05.2026 18:05:40 | -79 (56) -> -534 (240) | base exits: maker at the target 35, taker at arming 5, time-out taker 16 | row exits: maker at the target 189, taker at arming 12, time-out taker 39
- ESPORTSUSDT|20 | 16.07.2026 09:23:45 | +291 (56) -> -37 (80) | base exits: maker at the target 22, time-out taker 34 | row exits: maker at the target 28, time-out taker 52

### Kalman gain 0.05 / sigma window 3600 s, ladder in its own sigma: 572 episodes changed (246 up / 326 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +2338 (60) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 53, time-out taker 7
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -211 (31) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 13, time-out taker 18
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> +891 (134) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 129, time-out taker 5
- NAORISUSDT|7 | 13.03.2026 11:47:07 | +56 (6) -> +252 (25) | base exits: maker at the target 5, time-out taker 1 | row exits: maker at the target 25
- VELVETUSDT|4 | 08.06.2026 13:50:02 | +81 (7) -> +258 (11) | base exits: maker at the target 2, time-out taker 5 | row exits: maker at the target 4, time-out taker 7
- DEXEUSDT|13 | 21.07.2026 10:05:05 | -113 (22) -> +51 (4) | base exits: maker at the target 9, taker at arming 2, time-out taker 11 | row exits: maker at the target 2, time-out taker 2
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -991 (52) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 19, time-out taker 33
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -818 (61) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 27, time-out taker 34
- BANKUSDT|7 | 27.07.2026 06:19:27 | +116 (17) -> -250 (17) | base exits: maker at the target 9, time-out taker 8 | row exits: maker at the target 7, time-out taker 10
- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> -526 (19) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 1, time-out taker 18
- TUTUSDT|4 | 09.08.2026 11:17:16 | +210 (5) -> -85 (4) | base exits: maker at the target 3, time-out taker 2 | row exits: time-out taker 4
- EVAAUSDT|23 | 12.07.2026 04:35:10 | +0 (0) -> -268 (2) | base exits:  | row exits: time-out taker 2

### Kalman gain 0.1 / sigma window 600 s, ladder in its own sigma: 697 episodes changed (408 up / 289 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- SIRENUSDT|23 | 14.06.2026 01:14:04 | +140 (52) -> +643 (201) | base exits: maker at the target 26, taker at arming 1, time-out taker 25 | row exits: maker at the target 141, taker at arming 4, time-out taker 56
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +91 (360) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 287, time-out taker 73
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -181 (24) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 14, taker at arming 1, time-out taker 9
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> +941 (406) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 356, taker at arming 6, time-out taker 44
- TAKEUSDT|4 | 14.04.2026 14:01:12 | -293 (8) -> +31 (141) | base exits: time-out taker 8 | row exits: maker at the target 99, taker at arming 3, time-out taker 39
- LABUSDT|13 | 01.06.2026 07:59:32 | +150 (13) -> +464 (146) | base exits: maker at the target 6, taker at arming 7 | row exits: maker at the target 116, taker at arming 13, time-out taker 17
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +221 (172) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 143, taker at arming 4, time-out taker 25
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> -312 (362) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 261, taker at arming 8, time-out taker 93
- SKYAIUSDT|7 | 21.05.2026 18:05:40 | -79 (56) -> -546 (248) | base exits: maker at the target 35, taker at arming 5, time-out taker 16 | row exits: maker at the target 194, taker at arming 14, time-out taker 40
- TACUSDT|11 | 07.07.2026 19:17:17 | -156 (2) -> -596 (3) | base exits: time-out taker 2 | row exits: time-out taker 3
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +125 (11) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 6, time-out taker 5
- HUSDT|8 | 09.06.2026 01:08:58 | -98 (4) -> -472 (10) | base exits: time-out taker 4 | row exits: maker at the target 3, time-out taker 7

### Kalman gain 0.1 / sigma window 1800 s, ladder in its own sigma: 565 episodes changed (263 up / 302 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +6 (204) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 151, time-out taker 53
- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> +102 (28) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 17, time-out taker 11
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +808 (27) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 21, time-out taker 6
- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> +353 (99) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 76, taker at arming 9, time-out taker 14
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +962 (89) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 72, taker at arming 1, time-out taker 16
- BLUAIUSDT|29 | 16.07.2026 13:22:09 | -15 (35) -> +179 (37) | base exits: maker at the target 16, time-out taker 19 | row exits: maker at the target 23, time-out taker 14
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> +215 (113) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 100, taker at arming 4, time-out taker 9
- HEIUSDT|5 | 06.06.2026 10:17:03 | -13 (4) -> -267 (5) | base exits: maker at the target 1, time-out taker 3 | row exits: time-out taker 5
- AKEUSDT|21 | 13.08.2026 23:53:05 | +479 (46) -> +256 (30) | base exits: maker at the target 40, taker at arming 2, time-out taker 4 | row exits: maker at the target 27, time-out taker 3
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -668 (63) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 25, time-out taker 38
- AINUSDT|37 | 26.10.2026 17:01:00 | +286 (105) -> +139 (80) | base exits: maker at the target 86, taker at arming 3, time-out taker 16 | row exits: maker at the target 64, taker at arming 4, time-out taker 12
- BTRUSDT|6 | 12.02.2026 14:47:04 | +267 (56) -> +153 (40) | base exits: maker at the target 46, time-out taker 10 | row exits: maker at the target 30, time-out taker 10

### Kalman gain 0.1 / sigma window 3600 s, ladder in its own sigma: 576 episodes changed (250 up / 326 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +1927 (50) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 45, time-out taker 5
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +30 (56) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 28, time-out taker 28
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +1156 (70) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 56, taker at arming 1, time-out taker 13
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -236 (32) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 16, time-out taker 16
- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> +367 (58) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 44, taker at arming 5, time-out taker 9
- AGTUSDT|52 | 22.10.2026 17:36:21 | +301 (66) -> +531 (57) | base exits: maker at the target 47, taker at arming 1, time-out taker 18 | row exits: maker at the target 42, taker at arming 2, time-out taker 13
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -1065 (66) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 28, time-out taker 38
- HEIUSDT|5 | 06.06.2026 10:17:03 | -13 (4) -> -317 (5) | base exits: maker at the target 1, time-out taker 3 | row exits: time-out taker 5
- TUTUSDT|4 | 09.08.2026 11:17:16 | +210 (5) -> -70 (4) | base exits: maker at the target 3, time-out taker 2 | row exits: time-out taker 4
- BANKUSDT|7 | 27.07.2026 06:19:27 | +116 (17) -> -152 (21) | base exits: maker at the target 9, time-out taker 8 | row exits: maker at the target 11, time-out taker 10
- EVAAUSDT|23 | 12.07.2026 04:36:01 | +0 (0) -> -214 (2) | base exits:  | row exits: maker at the target 1, time-out taker 1
- AKEUSDT|21 | 13.08.2026 23:53:05 | +479 (46) -> +266 (15) | base exits: maker at the target 40, taker at arming 2, time-out taker 4 | row exits: maker at the target 14, taker at arming 1

## 6. the only return reaction of a virtual limit is a 25 % retrace

| row | usd | change | fills | coins_up_down | wins | small_minus | tails |
|---|---|---|---|---|---|---|---|
| base (the old setting) | 16 766 | 0 | 8533 |  | 6452 / +52,439 | 734 / -1,654 | 1347 / -34,019 |
| reaction: turn 10 % | 17 038 | 272 | 8553 | 33 / 21 | 6470 / +52,828 | 726 / -1,666 | 1357 / -34,124 |
| reaction: turn 50 % | 16 069 | -697 | 8300 | 17 / 41 | 6278 / +49,067 | 733 / -1,587 | 1289 / -31,411 |

### reaction: turn 10 %: 165 episodes changed (107 up / 58 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BRUSDT|2 | 22.03.2026 01:41:45 | -161 (25) -> +9 (25) | base exits: maker at the target 16, time-out taker 9 | row exits: maker at the target 16, time-out taker 9
- ESPORTSUSDT|20 | 16.07.2026 09:23:45 | +291 (56) -> +370 (56) | base exits: maker at the target 22, time-out taker 34 | row exits: maker at the target 22, time-out taker 34
- ESPORTSUSDT|10 | 16.06.2026 15:24:56 | -266 (52) -> -188 (52) | base exits: maker at the target 25, time-out taker 27 | row exits: maker at the target 25, time-out taker 27
- AINUSDT|41 | 03.11.2026 00:25:20 | -316 (91) -> -272 (93) | base exits: maker at the target 58, taker at arming 2, time-out taker 31 | row exits: maker at the target 60, taker at arming 2, time-out taker 31
- UAIUSDT|18 | 04.08.2026 13:35:43 | -173 (5) -> -132 (5) | base exits: maker at the target 1, time-out taker 4 | row exits: maker at the target 1, time-out taker 4
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -454 (51) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 20, time-out taker 31
- LIGHTUSDT|10 | 25.10.2026 12:44:15 | -9 (4) -> -159 (4) | base exits: time-out taker 4 | row exits: time-out taker 4
- HEIUSDT|5 | 06.06.2026 10:17:03 | -13 (4) -> -141 (4) | base exits: maker at the target 1, time-out taker 3 | row exits: maker at the target 1, time-out taker 3
- XNYUSDT|13 | 06.06.2026 12:58:52 | -1 (2) -> -108 (6) | base exits: time-out taker 2 | row exits: time-out taker 6
- TUTUSDT|4 | 09.08.2026 11:17:16 | +210 (5) -> +163 (5) | base exits: maker at the target 3, time-out taker 2 | row exits: maker at the target 3, time-out taker 2
- AIOTUSDT|17 | 08.08.2026 06:09:33 | +222 (19) -> +186 (19) | base exits: maker at the target 18, time-out taker 1 | row exits: maker at the target 18, time-out taker 1
- NFPUSDT|8 | 30.06.2026 02:36:26 | -180 (76) -> -215 (76) | base exits: maker at the target 29, time-out taker 47 | row exits: maker at the target 29, time-out taker 47

### reaction: turn 50 %: 177 episodes changed (45 up / 132 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- NFPUSDT|8 | 30.06.2026 02:36:26 | -180 (76) -> +110 (68) | base exits: maker at the target 29, time-out taker 47 | row exits: maker at the target 29, time-out taker 39
- BRUSDT|2 | 22.03.2026 01:41:45 | -161 (25) -> +98 (19) | base exits: maker at the target 16, time-out taker 9 | row exits: maker at the target 16, taker at arming 1, time-out taker 2
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -266 (45) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 21, time-out taker 24
- PIPPINUSDT|16 | 20.03.2026 09:58:47 | -194 (12) -> +29 (8) | base exits: maker at the target 5, time-out taker 7 | row exits: maker at the target 4, taker at arming 1, time-out taker 3
- UAIUSDT|18 | 04.08.2026 13:35:43 | -173 (5) -> +8 (1) | base exits: maker at the target 1, time-out taker 4 | row exits: maker at the target 1
- PTBUSDT|26 | 21.10.2026 18:20:43 | +216 (85) -> +378 (74) | base exits: maker at the target 57, taker at arming 2, time-out taker 26 | row exits: maker at the target 51, taker at arming 2, time-out taker 21
- AIOTUSDT|17 | 08.08.2026 06:09:33 | +222 (19) -> +79 (19) | base exits: maker at the target 18, time-out taker 1 | row exits: maker at the target 17, taker at arming 1, time-out taker 1
- LABUSDT|5 | 08.05.2026 18:35:36 | +35 (27) -> -82 (27) | base exits: maker at the target 8, time-out taker 19 | row exits: maker at the target 8, time-out taker 19
- ESPORTSUSDT|10 | 16.06.2026 15:24:56 | -266 (52) -> -379 (51) | base exits: maker at the target 25, time-out taker 27 | row exits: maker at the target 25, time-out taker 26
- UAIUSDT|16 | 30.07.2026 02:52:00 | -298 (15) -> -409 (11) | base exits: maker at the target 5, time-out taker 10 | row exits: maker at the target 3, time-out taker 8
- AINUSDT|13 | 11.04.2026 20:55:08 | +150 (50) -> +49 (47) | base exits: maker at the target 38, taker at arming 1, time-out taker 11 | row exits: maker at the target 33, taker at arming 3, time-out taker 11
- STORJUSDT|3 | 25.08.2026 12:01:54 | +67 (22) -> -30 (22) | base exits: maker at the target 3, time-out taker 19 | row exits: maker at the target 3, time-out taker 19

## 7. every stop lies inside the coin's own ladder (the stops of the exit family are shallower than rung 5)

| row | usd | change | fills | coins_up_down | wins | small_minus | tails |
|---|---|---|---|---|---|---|---|
| base (the old setting) | 16 766 | 0 | 8533 |  | 6452 / +52,439 | 734 / -1,654 | 1347 / -34,019 |
| hard stop 4 sigma | -465 697 | -482 462 | 68525 | 10 / 88 | 6148 / +49,298 | 28114 / -81,249 | 34263 / -433,746 |
| hard stop 8 sigma | -344 030 | -360 796 | 41753 | 11 / 85 | 6541 / +55,215 | 9259 / -29,491 | 25953 / -369,753 |
| hard stop 16 sigma | -218 272 | -235 038 | 24354 | 13 / 74 | 6856 / +58,826 | 2458 / -7,740 | 15040 / -269,358 |
| price stop 1 x the fill's own distance from the centre past the fill | -149 411 | -166 177 | 19550 | 14 / 75 | 6943 / +59,150 | 1794 / -5,711 | 10813 / -202,850 |
| price stop 2 x the fill's own distance from the centre past the fill | -62 464 | -79 230 | 12524 | 16 / 58 | 6876 / +56,962 | 758 / -1,827 | 4890 / -117,599 |
| side stop at 1.25 x the depth of the deepest rung (from the centre) | -82 146 | -98 912 | 13714 | 12 / 45 | 6640 / +55,339 | 1040 / -2,697 | 6034 / -134,788 |
| side stop at 1.5 x the depth of the deepest rung (from the centre) | -49 568 | -66 334 | 11492 | 7 / 42 | 6605 / +54,767 | 778 / -1,840 | 4109 / -102,496 |
| side stop at 1.5 x the deepest rung + the rung stays off until the price is back at the centre | -13 064 | -29 830 | 9495 | 17 / 38 | 6275 / +50,704 | 717 / -1,639 | 2503 / -62,129 |
| price stop 1 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 4 282 | -12 484 | 6096 | 21 / 70 | 3796 / +30,261 | 689 / -1,917 | 1611 / -24,062 |
| price stop 2 x the fill's own distance from the centre past the fill + the side stands aside after a break exit | 7 538 | -9 228 | 6678 | 18 / 63 | 4715 / +38,010 | 555 / -1,273 | 1408 / -29,198 |

### hard stop 4 sigma: 509 episodes changed (64 up / 445 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -71 (119) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 17, time-out taker 6, hard stop taker 96
- ESPORTSUSDT|10 | 16.06.2026 15:24:56 | -266 (52) -> +147 (122) | base exits: maker at the target 25, time-out taker 27 | row exits: maker at the target 21, time-out taker 4, hard stop taker 97
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> -101 (20) | base exits: maker at the target 3, time-out taker 5 | row exits: maker at the target 3, hard stop taker 17
- UAIUSDT|16 | 30.07.2026 02:52:00 | -298 (15) -> -39 (27) | base exits: maker at the target 5, time-out taker 10 | row exits: maker at the target 2, hard stop taker 25
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> -106 (41) | base exits: maker at the target 5, time-out taker 11 | row exits: time-out taker 4, hard stop taker 37
- PIPPINUSDT|16 | 20.03.2026 09:58:47 | -194 (12) -> -33 (47) | base exits: maker at the target 5, time-out taker 7 | row exits: maker at the target 8, time-out taker 1, hard stop taker 38
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> -25768 (3087) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 78, taker at arming 1, hard stop taker 3008
- AGTUSDT|52 | 22.10.2026 17:36:21 | +301 (66) -> -22495 (1530) | base exits: maker at the target 47, taker at arming 1, time-out taker 18 | row exits: maker at the target 24, taker at arming 3, hard stop taker 1503
- AINUSDT|31 | 03.10.2026 19:14:16 | +112 (100) -> -17518 (1858) | base exits: maker at the target 76, taker at arming 3, time-out taker 21 | row exits: maker at the target 57, taker at arming 2, hard stop taker 1799
- SIRENUSDT|12 | 28.03.2026 23:31:31 | +228 (60) -> -17034 (1005) | base exits: maker at the target 48, taker at arming 3, time-out taker 9 | row exits: maker at the target 44, taker at arming 3, hard stop taker 958
- QUSDT|18 | 16.10.2026 19:16:21 | +187 (127) -> -15517 (2600) | base exits: maker at the target 103, taker at arming 4, time-out taker 20 | row exits: maker at the target 82, taker at arming 5, time-out taker 1, hard stop taker 2512
- UAIUSDT|32 | 07.11.2026 15:22:20 | -389 (34) -> -15413 (900) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 8, time-out taker 10, hard stop taker 882

### hard stop 8 sigma: 474 episodes changed (68 up / 406 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -103 (92) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 21, time-out taker 9, hard stop taker 62
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> -151 (19) | base exits: maker at the target 3, time-out taker 5 | row exits: maker at the target 2, hard stop taker 17
- UAIUSDT|16 | 30.07.2026 02:52:00 | -298 (15) -> -96 (23) | base exits: maker at the target 5, time-out taker 10 | row exits: maker at the target 3, hard stop taker 20
- ESPORTSUSDT|10 | 16.06.2026 15:24:56 | -266 (52) -> -68 (102) | base exits: maker at the target 25, time-out taker 27 | row exits: maker at the target 25, time-out taker 7, hard stop taker 70
- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> -42 (59) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 11, time-out taker 2, hard stop taker 46
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> -160 (40) | base exits: maker at the target 5, time-out taker 11 | row exits: time-out taker 6, hard stop taker 34
- AGTUSDT|52 | 22.10.2026 17:36:21 | +301 (66) -> -20242 (1001) | base exits: maker at the target 47, taker at arming 1, time-out taker 18 | row exits: maker at the target 28, taker at arming 3, time-out taker 1, hard stop taker 969
- SIRENUSDT|12 | 28.03.2026 23:31:31 | +228 (60) -> -15345 (658) | base exits: maker at the target 48, taker at arming 3, time-out taker 9 | row exits: maker at the target 51, taker at arming 3, hard stop taker 604
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> -12972 (1183) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 88, taker at arming 1, hard stop taker 1094
- UAIUSDT|32 | 07.11.2026 15:22:20 | -389 (34) -> -13478 (655) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 8, time-out taker 13, hard stop taker 634
- QUSDT|18 | 16.10.2026 19:16:21 | +187 (127) -> -12717 (1549) | base exits: maker at the target 103, taker at arming 4, time-out taker 20 | row exits: maker at the target 92, taker at arming 5, time-out taker 1, hard stop taker 1451
- AGTUSDT|54 | 29.10.2026 09:51:47 | -68 (12) -> -12707 (276) | base exits: maker at the target 2, taker at arming 5, time-out taker 5 | row exits: maker at the target 2, taker at arming 5, time-out taker 1, hard stop taker 268

### hard stop 16 sigma: 387 episodes changed (85 up / 302 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> +127 (31) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 11, time-out taker 2, hard stop taker 18
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> -64 (17) | base exits: maker at the target 3, time-out taker 5 | row exits: maker at the target 6, time-out taker 1, hard stop taker 10
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -217 (72) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 21, time-out taker 11, hard stop taker 40
- ESPORTSUSDT|10 | 16.06.2026 15:24:56 | -266 (52) -> +6 (77) | base exits: maker at the target 25, time-out taker 27 | row exits: maker at the target 27, time-out taker 12, hard stop taker 38
- AKEUSDT|24 | 29.08.2026 08:39:44 | -141 (13) -> +35 (42) | base exits: maker at the target 8, taker at arming 2, time-out taker 3 | row exits: maker at the target 17, taker at arming 4, hard stop taker 21
- HEIUSDT|5 | 06.06.2026 10:17:03 | -13 (4) -> +151 (6) | base exits: maker at the target 1, time-out taker 3 | row exits: maker at the target 1, time-out taker 3, hard stop taker 2
- AGTUSDT|52 | 22.10.2026 17:36:21 | +301 (66) -> -16857 (656) | base exits: maker at the target 47, taker at arming 1, time-out taker 18 | row exits: maker at the target 37, taker at arming 2, time-out taker 2, hard stop taker 615
- SIRENUSDT|12 | 28.03.2026 23:31:31 | +228 (60) -> -14508 (540) | base exits: maker at the target 48, taker at arming 3, time-out taker 9 | row exits: maker at the target 54, taker at arming 3, time-out taker 2, hard stop taker 481
- AGTUSDT|54 | 29.10.2026 09:51:47 | -68 (12) -> -12708 (276) | base exits: maker at the target 2, taker at arming 5, time-out taker 5 | row exits: maker at the target 2, taker at arming 5, time-out taker 3, hard stop taker 266
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> -10174 (799) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 76, taker at arming 2, time-out taker 4, hard stop taker 717
- UAIUSDT|32 | 07.11.2026 15:22:20 | -389 (34) -> -11041 (482) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 9, time-out taker 18, hard stop taker 455
- QUSDT|18 | 16.10.2026 19:16:21 | +187 (127) -> -10235 (948) | base exits: maker at the target 103, taker at arming 4, time-out taker 20 | row exits: maker at the target 103, taker at arming 5, time-out taker 3, hard stop taker 837

### price stop 1 x the fill's own distance from the centre past the fill: 362 episodes changed (76 up / 286 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> -12 (20) | base exits: maker at the target 5, time-out taker 11 | row exits: maker at the target 5, time-out taker 6, hard stop taker 9
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> -105 (12) | base exits: maker at the target 3, time-out taker 5 | row exits: maker at the target 6, time-out taker 1, hard stop taker 5
- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> +20 (27) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 10, time-out taker 2, hard stop taker 15
- AKEUSDT|24 | 29.08.2026 08:39:44 | -141 (13) -> +16 (29) | base exits: maker at the target 8, taker at arming 2, time-out taker 3 | row exits: maker at the target 15, taker at arming 3, hard stop taker 11
- BTRUSDT|5 | 01.02.2026 07:28:34 | -210 (24) -> -71 (33) | base exits: maker at the target 9, taker at arming 5, time-out taker 10 | row exits: maker at the target 14, taker at arming 5, time-out taker 3, hard stop taker 11
- HEIUSDT|5 | 06.06.2026 10:17:03 | -13 (4) -> +100 (6) | base exits: maker at the target 1, time-out taker 3 | row exits: maker at the target 3, time-out taker 1, hard stop taker 2
- SIRENUSDT|12 | 28.03.2026 23:31:31 | +228 (60) -> -13315 (477) | base exits: maker at the target 48, taker at arming 3, time-out taker 9 | row exits: maker at the target 53, taker at arming 3, time-out taker 5, hard stop taker 416
- AGTUSDT|54 | 29.10.2026 09:51:47 | -68 (12) -> -11665 (242) | base exits: maker at the target 2, taker at arming 5, time-out taker 5 | row exits: maker at the target 2, taker at arming 5, time-out taker 4, hard stop taker 231
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> -9513 (668) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 85, taker at arming 2, time-out taker 4, hard stop taker 577
- AGTUSDT|52 | 22.10.2026 17:36:21 | +301 (66) -> -7003 (259) | base exits: maker at the target 47, taker at arming 1, time-out taker 18 | row exits: maker at the target 48, taker at arming 1, time-out taker 13, hard stop taker 197
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -7084 (243) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 20, taker at arming 1, hard stop taker 222
- QUSDT|18 | 16.10.2026 19:16:21 | +187 (127) -> -5774 (515) | base exits: maker at the target 103, taker at arming 4, time-out taker 20 | row exits: maker at the target 111, taker at arming 5, time-out taker 10, hard stop taker 389

### price stop 2 x the fill's own distance from the centre past the fill: 241 episodes changed (59 up / 182 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- UAIUSDT|32 | 07.11.2026 15:22:20 | -389 (34) -> -134 (36) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 9, time-out taker 20, hard stop taker 7
- BTRUSDT|5 | 01.02.2026 07:28:34 | -210 (24) -> -55 (29) | base exits: maker at the target 9, taker at arming 5, time-out taker 10 | row exits: maker at the target 14, taker at arming 5, time-out taker 3, hard stop taker 7
- AINUSDT|39 | 30.10.2026 19:22:53 | -17 (11) -> +90 (25) | base exits: maker at the target 7, time-out taker 4 | row exits: maker at the target 21, time-out taker 1, hard stop taker 3
- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> -116 (22) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 9, time-out taker 6, hard stop taker 7
- AKEUSDT|24 | 29.08.2026 08:39:44 | -141 (13) -> -45 (20) | base exits: maker at the target 8, taker at arming 2, time-out taker 3 | row exits: maker at the target 11, taker at arming 3, time-out taker 1, hard stop taker 5
- AKEUSDT|23 | 28.08.2026 01:29:54 | -232 (17) -> -144 (28) | base exits: maker at the target 8, time-out taker 9 | row exits: maker at the target 15, time-out taker 4, hard stop taker 9
- SIRENUSDT|12 | 28.03.2026 23:31:31 | +228 (60) -> -9958 (329) | base exits: maker at the target 48, taker at arming 3, time-out taker 9 | row exits: maker at the target 52, taker at arming 3, time-out taker 5, hard stop taker 269
- AGTUSDT|54 | 29.10.2026 09:51:47 | -68 (12) -> -10199 (206) | base exits: maker at the target 2, taker at arming 5, time-out taker 5 | row exits: maker at the target 2, taker at arming 5, time-out taker 5, hard stop taker 194
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> -7900 (530) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 97, taker at arming 2, time-out taker 5, hard stop taker 426
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -7119 (218) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 19, taker at arming 1, time-out taker 6, hard stop taker 192
- QUSDT|18 | 16.10.2026 19:16:21 | +187 (127) -> -3402 (324) | base exits: maker at the target 103, taker at arming 4, time-out taker 20 | row exits: maker at the target 112, taker at arming 4, time-out taker 11, hard stop taker 197
- ESPORTSUSDT|18 | 11.07.2026 04:19:10 | -89 (12) -> -3378 (89) | base exits: maker at the target 4, time-out taker 8 | row exits: maker at the target 5, time-out taker 6, hard stop taker 78

### side stop at 1.25 x the depth of the deepest rung (from the centre): 142 episodes changed (40 up / 102 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> -76 (12) | base exits: maker at the target 3, time-out taker 5 | row exits: maker at the target 5, time-out taker 2, hard stop taker 5
- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> -160 (148) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 91, time-out taker 44, hard stop taker 13
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -309 (52) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 20, time-out taker 23, hard stop taker 9
- EPICUSDT|5 | 31.07.2026 19:38:06 | -237 (9) -> -96 (17) | base exits: maker at the target 4, time-out taker 5 | row exits: maker at the target 5, hard stop taker 12
- AKEUSDT|24 | 29.08.2026 08:39:44 | -141 (13) -> -38 (21) | base exits: maker at the target 8, taker at arming 2, time-out taker 3 | row exits: maker at the target 13, taker at arming 3, time-out taker 2, hard stop taker 3
- UAIUSDT|16 | 30.07.2026 02:52:00 | -298 (15) -> -213 (15) | base exits: maker at the target 5, time-out taker 10 | row exits: maker at the target 5, time-out taker 4, hard stop taker 6
- AGTUSDT|54 | 29.10.2026 09:51:47 | -68 (12) -> -12703 (276) | base exits: maker at the target 2, taker at arming 5, time-out taker 5 | row exits: maker at the target 2, taker at arming 5, time-out taker 4, hard stop taker 265
- SIRENUSDT|12 | 28.03.2026 23:31:31 | +228 (60) -> -11883 (380) | base exits: maker at the target 48, taker at arming 3, time-out taker 9 | row exits: maker at the target 49, taker at arming 3, time-out taker 7, hard stop taker 321
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> -9716 (689) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 93, taker at arming 2, time-out taker 5, hard stop taker 589
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -7000 (219) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 17, taker at arming 1, time-out taker 4, hard stop taker 197
- ESPORTSUSDT|18 | 11.07.2026 04:19:10 | -89 (12) -> -6099 (200) | base exits: maker at the target 4, time-out taker 8 | row exits: maker at the target 5, time-out taker 5, hard stop taker 190
- ZEREBROUSDT|8 | 04.05.2026 02:01:51 | +2 (5) -> -5836 (308) | base exits: time-out taker 5 | row exits: time-out taker 2, hard stop taker 306

### side stop at 1.5 x the depth of the deepest rung (from the centre): 103 episodes changed (31 up / 72 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> -110 (13) | base exits: maker at the target 3, time-out taker 5 | row exits: maker at the target 5, time-out taker 2, hard stop taker 6
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> -112 (20) | base exits: maker at the target 5, time-out taker 11 | row exits: maker at the target 5, time-out taker 8, hard stop taker 7
- ESPORTSUSDT|9 | 08.06.2026 07:39:04 | -491 (51) -> -320 (51) | base exits: maker at the target 20, time-out taker 31 | row exits: maker at the target 20, time-out taker 24, hard stop taker 7
- UAIUSDT|32 | 07.11.2026 15:22:20 | -389 (34) -> -226 (41) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 9, time-out taker 20, hard stop taker 12
- HEIUSDT|5 | 06.06.2026 10:17:03 | -13 (4) -> +133 (6) | base exits: maker at the target 1, time-out taker 3 | row exits: maker at the target 1, time-out taker 3, hard stop taker 2
- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> -69 (21) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 9, time-out taker 7, hard stop taker 5
- AGTUSDT|54 | 29.10.2026 09:51:47 | -68 (12) -> -12721 (276) | base exits: maker at the target 2, taker at arming 5, time-out taker 5 | row exits: maker at the target 2, taker at arming 5, time-out taker 4, hard stop taker 265
- SIRENUSDT|12 | 28.03.2026 23:31:31 | +228 (60) -> -11275 (365) | base exits: maker at the target 48, taker at arming 3, time-out taker 9 | row exits: maker at the target 49, taker at arming 3, time-out taker 8, hard stop taker 305
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> -9257 (620) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 96, taker at arming 2, time-out taker 5, hard stop taker 517
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -7055 (211) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 16, taker at arming 1, time-out taker 5, hard stop taker 189
- QUSDT|18 | 16.10.2026 19:16:21 | +187 (127) -> -4208 (407) | base exits: maker at the target 103, taker at arming 4, time-out taker 20 | row exits: maker at the target 109, taker at arming 4, time-out taker 15, hard stop taker 279
- TRADOORUSDT|11 | 29.04.2026 21:48:27 | +16 (5) -> -4204 (313) | base exits: time-out taker 5 | row exits: maker at the target 3, hard stop taker 310

### side stop at 1.5 x the deepest rung + the rung stays off until the price is back at the centre: 117 episodes changed (40 up / 77 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- UAIUSDT|32 | 07.11.2026 15:22:20 | -389 (34) -> +56 (30) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 8, time-out taker 17, hard stop taker 5
- ESPORTSUSDT|10 | 16.06.2026 15:24:56 | -266 (52) -> +23 (51) | base exits: maker at the target 25, time-out taker 27 | row exits: maker at the target 24, time-out taker 22, hard stop taker 5
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> -60 (11) | base exits: maker at the target 5, time-out taker 11 | row exits: time-out taker 6, hard stop taker 5
- BTRUSDT|5 | 01.02.2026 07:28:34 | -210 (24) -> -24 (24) | base exits: maker at the target 9, taker at arming 5, time-out taker 10 | row exits: maker at the target 9, taker at arming 5, time-out taker 5, hard stop taker 5
- EPICUSDT|5 | 31.07.2026 19:38:06 | -237 (9) -> -52 (9) | base exits: maker at the target 4, time-out taker 5 | row exits: maker at the target 4, hard stop taker 5
- AKEUSDT|10 | 14.04.2026 17:28:13 | -387 (8) -> -204 (8) | base exits: maker at the target 3, time-out taker 5 | row exits: maker at the target 3, hard stop taker 5
- AGTUSDT|54 | 29.10.2026 09:51:47 | -68 (12) -> -12698 (271) | base exits: maker at the target 2, taker at arming 5, time-out taker 5 | row exits: maker at the target 2, taker at arming 5, hard stop taker 264
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -6774 (192) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 13, taker at arming 1, time-out taker 3, hard stop taker 175
- TRADOORUSDT|11 | 29.04.2026 21:48:27 | +16 (5) -> -4220 (310) | base exits: time-out taker 5 | row exits: hard stop taker 310
- AKEUSDT|19 | 23.07.2026 22:22:44 | +307 (237) -> -2146 (446) | base exits: maker at the target 220, taker at arming 7, time-out taker 10 | row exits: maker at the target 189, taker at arming 7, hard stop taker 250
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> +17 (106) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 73, taker at arming 2, time-out taker 5, hard stop taker 26
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> +274 (96) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 73, taker at arming 1, time-out taker 14, hard stop taker 8

### price stop 1 x the fill's own distance from the centre past the fill + the side stands aside after a break exit: 373 episodes changed (97 up / 276 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +63 (55) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 28, time-out taker 3, hard stop taker 24
- UAIUSDT|32 | 07.11.2026 15:22:20 | -389 (34) -> +61 (25) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 6, time-out taker 11, hard stop taker 8
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -150 (16) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 3, taker at arming 1, hard stop taker 12
- ESPORTSUSDT|10 | 16.06.2026 15:24:56 | -266 (52) -> +140 (40) | base exits: maker at the target 25, time-out taker 27 | row exits: maker at the target 19, time-out taker 11, hard stop taker 10
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> +26 (6) | base exits: maker at the target 5, time-out taker 11 | row exits: time-out taker 6
- BULLAUSDT|13 | 10.04.2026 08:00:27 | -213 (20) -> +132 (19) | base exits: maker at the target 8, time-out taker 12 | row exits: maker at the target 8, time-out taker 2, hard stop taker 9
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> -98 (55) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 27, taker at arming 1, hard stop taker 27
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> -86 (38) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 13, time-out taker 4, hard stop taker 21
- BRUSDT|21 | 16.09.2026 13:50:15 | +964 (77) -> +307 (61) | base exits: maker at the target 54, time-out taker 23 | row exits: maker at the target 37, time-out taker 9, hard stop taker 15
- ESPORTSUSDT|12 | 22.06.2026 04:34:19 | +401 (94) -> -91 (71) | base exits: maker at the target 53, time-out taker 41 | row exits: maker at the target 32, time-out taker 12, hard stop taker 27
- ARIAUSDT|12 | 02.11.2026 13:02:36 | +362 (171) -> -87 (57) | base exits: maker at the target 106, time-out taker 65 | row exits: maker at the target 19, time-out taker 3, hard stop taker 35
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +64 (13) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 6, time-out taker 2, hard stop taker 5

### price stop 2 x the fill's own distance from the centre past the fill + the side stands aside after a break exit: 280 episodes changed (74 up / 206 down); the ones that change the most (episode | first fill GMT+4 | base $ (fills) -> row $ (fills))

- ARIAUSDT|8 | 09.04.2026 15:35:42 | -392 (137) -> +111 (74) | base exits: maker at the target 85, time-out taker 52 | row exits: maker at the target 44, time-out taker 10, hard stop taker 20
- UAIUSDT|32 | 07.11.2026 15:22:20 | -389 (34) -> +46 (22) | base exits: maker at the target 9, time-out taker 25 | row exits: maker at the target 6, time-out taker 12, hard stop taker 4
- POWERUSDT|6 | 23.02.2026 20:00:00 | -578 (35) -> -228 (16) | base exits: maker at the target 14, taker at arming 1, time-out taker 20 | row exits: maker at the target 3, taker at arming 1, hard stop taker 12
- LABUSDT|6 | 11.05.2026 15:34:29 | -322 (16) -> +26 (6) | base exits: maker at the target 5, time-out taker 11 | row exits: time-out taker 6
- ESPORTSUSDT|10 | 16.06.2026 15:24:56 | -266 (52) -> +82 (41) | base exits: maker at the target 25, time-out taker 27 | row exits: maker at the target 20, time-out taker 17, hard stop taker 4
- NFPUSDT|8 | 30.06.2026 02:36:26 | -180 (76) -> +130 (45) | base exits: maker at the target 29, time-out taker 47 | row exits: maker at the target 14, time-out taker 26, hard stop taker 5
- SIRENUSDT|10 | 21.03.2026 19:45:50 | +757 (93) -> -0 (67) | base exits: maker at the target 72, taker at arming 1, time-out taker 20 | row exits: maker at the target 46, taker at arming 1, time-out taker 5, hard stop taker 15
- TRADOORUSDT|6 | 09.04.2026 14:18:05 | +577 (105) -> -53 (36) | base exits: maker at the target 97, taker at arming 2, time-out taker 6 | row exits: maker at the target 14, time-out taker 5, hard stop taker 17
- ARIAUSDT|12 | 02.11.2026 13:02:36 | +362 (171) -> -97 (74) | base exits: maker at the target 106, time-out taker 65 | row exits: maker at the target 37, time-out taker 13, hard stop taker 24
- ESPORTSUSDT|12 | 22.06.2026 04:34:19 | +401 (94) -> -57 (81) | base exits: maker at the target 53, time-out taker 41 | row exits: maker at the target 41, time-out taker 26, hard stop taker 14
- IRYSUSDT|13 | 23.10.2026 14:36:28 | +511 (30) -> +73 (15) | base exits: maker at the target 22, time-out taker 8 | row exits: maker at the target 7, time-out taker 7, hard stop taker 1
- SIRENUSDT|8 | 16.03.2026 22:36:11 | +124 (69) -> -272 (51) | base exits: maker at the target 39, time-out taker 30 | row exits: maker at the target 20, time-out taker 14, hard stop taker 17
