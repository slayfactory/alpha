# P3: the mark-to-market drawdown (every open position marked at each 1-s close; % of the coin's ONE capital unless said)

## Summary per base

| base | fills | coins | largest realised dd % (coin) | largest MTM dd % (coin) | 2nd MTM dd % (coin) | 3rd MTM dd % (coin) | coins with MTM dd >= 10 % | coins with MTM dd >= 20 % | coins with realised dd >= 10 % | coins with realised dd >= 20 % | coins with MTM dd above realised by > 2 pp | largest MTM dd without UAI % (coin) | largest realised dd without UAI % (coin) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| E1 | 1998 | 56 | 53.6 (UAI) | 57.5 (UAI) | 26.3 (Q) | 24.7 (LIGHT) | 9 | 4 | 6 | 2 | 23 | 26.3 (Q) | 22.6 (Q) |
| R2 | 1472 | 51 | 17.6 (PTB) | 21.8 (PTB) | 21.6 (AGT) | 20.4 (IRYS) | 6 | 3 | 3 | 0 | 18 | 21.8 (PTB) | 17.6 (PTB) |
| R0G | 1357 | 54 | 13.7 (LYN) | 19.9 (AGT) | 17.3 (PTB) | 15.9 (Q) | 5 | 0 | 3 | 0 | 17 | 19.9 (AGT) | 13.7 (LYN) |

## The largest drawdown under six readings (coin in brackets)

| base | realised, one capital (the spec) | realised, own capital | floating lower bound (single worst fill), one capital | floating upper bound (stack at one print), one capital | MTM at 1-s marks, one capital | MTM at 1-s marks, own capital | MTM at 1-s marks, without UAI, one capital |
|---|---|---|---|---|---|---|---|
| E1 | 53.6 (UAI) | 53.6 (UAI) | 54.3 (UAI) | 57.6 (UAI) | 57.5 (UAI) | 57.5 (UAI) | 26.3 (Q) |
| R2 | 17.6 (PTB) | 24.2 (UAI) | 19.3 (PTB) | 23.3 (AGT) | 21.8 (PTB) | 26.1 (UAI) | 21.8 (PTB) |
| R0G | 13.7 (LYN) | 13.7 (LYN) | 14.3 (Q) | 21.6 (AGT) | 19.9 (AGT) | 23.8 (AGT) | 19.9 (AGT) |

## The ten coins with the largest MTM drawdown, per base

| base | rank | coin | realised dd % (one capital) | floating lower bound % | floating upper bound % | MTM dd % (1-s marks, one capital) | MTM dd % (own capital) | MTM peak (UTC) | MTM trough (UTC) | trades | net % | capital one $ | capital own $ | net $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| E1 | 1 | UAI | 53.6 | 54.3 | 57.6 | 57.5 | 57.5 | 02.11 08:55:13 | 08.11 01:32:46 | 83 | -51.2 | 5000 | 5000 | -2561 |
| E1 | 2 | Q | 22.6 | 22.9 | 26.4 | 26.3 | 26.3 | 18.10 00:31:34 | 27.10 06:37:22 | 233 | -7.4 | 4000 | 4000 | -296 |
| E1 | 3 | LIGHT | 12.0 | 6.7 | 25.5 | 24.7 | 24.7 |  | 25.10 08:46:27 | 4 | -12.0 | 2000 | 2000 | -240 |
| E1 | 4 | PTB | 15.4 | 15.7 | 21.7 | 21.8 | 21.8 | 21.10 14:38:46 | 23.10 01:20:43 | 38 | -10.9 | 2500 | 2500 | -271 |
| E1 | 5 | AGT | 2.3 | 4.6 | 21.6 | 19.9 | 19.9 | 16.10 23:16:11 | 16.10 23:16:50 | 109 | 37.2 | 3000 | 3000 | 1117 |
| E1 | 6 | LYN | 16.9 | 14.4 | 19.2 | 19.0 | 19.0 | 05.11 06:21:29 | 12.11 20:02:38 | 42 | -16.9 | 2500 | 2500 | -423 |
| E1 | 7 | SIREN | 12.2 | 12.3 | 13.9 | 13.4 | 13.4 | 15.10 23:02:01 | 16.10 08:15:47 | 57 | -9.3 | 5000 | 5000 | -463 |
| E1 | 8 | IRYS | 4.5 | 11.7 | 11.7 | 11.3 | 11.3 | 23.10 15:20:11 | 23.10 19:13:18 | 17 | -0.3 | 2000 | 2000 | -7 |
| E1 | 9 | AIN | 4.2 | 4.3 | 12.5 | 10.5 | 10.5 | 06.11 04:54:23 | 06.11 05:01:03 | 168 | 15.8 | 4000 | 4000 | 632 |
| E1 | 10 | BULLA | 3.9 | 4.7 | 4.9 | 7.0 | 7.0 | 27.10 06:24:58 | 27.10 06:26:21 | 115 | 17.3 | 3500 | 3500 | 605 |
| R2 | 1 | PTB | 17.6 | 19.3 | 22.0 | 21.8 | 18.2 | 22.10 01:40:06 | 22.10 08:35:27 | 39 | -10.6 | 2500 | 3000 | -266 |
| R2 | 2 | AGT | 9.5 | 10.1 | 23.3 | 21.6 | 21.6 | 16.10 23:16:11 | 16.10 23:16:50 | 253 | 29.7 | 3000 | 3000 | 891 |
| R2 | 3 | IRYS | 16.0 | 17.4 | 20.2 | 20.4 | 20.4 | 24.10 00:06:13 | 24.10 01:29:00 | 45 | -3.8 | 2000 | 2000 | -76 |
| R2 | 4 | ZEREBRO | 11.0 | 14.1 | 14.1 | 14.6 | 4.9 | 16.10 02:31:24 | 16.10 11:32:49 | 18 | -7.6 | 500 | 1500 | -38 |
| R2 | 5 | TAG | 8.6 | 9.1 | 11.6 | 11.7 | 11.7 | 25.10 08:42:19 | 25.10 08:45:17 | 8 | -7.4 | 2000 | 2000 | -149 |
| R2 | 6 | UAI | 9.7 | 10.2 | 10.5 | 10.4 | 26.1 | 05.11 02:40:59 | 08.11 01:32:46 | 55 | -4.2 | 5000 | 2000 | -210 |
| R2 | 7 | AIN | 6.6 | 7.4 | 9.6 | 9.0 | 10.3 | 31.10 13:03:25 | 03.11 07:57:05 | 159 | 9.6 | 4000 | 3500 | 384 |
| R2 | 8 | Q | 6.1 | 7.3 | 9.5 | 8.1 | 8.1 | 18.10 10:37:43 | 27.10 00:31:58 | 180 | 9.4 | 4000 | 4000 | 375 |
| R2 | 9 | BULLA | 3.3 | 3.6 | 6.3 | 7.1 | 8.3 | 27.10 06:24:58 | 27.10 06:26:21 | 77 | 13.2 | 3500 | 3000 | 461 |
| R2 | 10 | APR | 1.7 | 3.1 | 5.4 | 6.5 | 1.6 | 20.10 12:43:56 | 20.10 12:44:01 | 10 | 8.8 | 500 | 2000 | 44 |
| R0G | 1 | AGT | 1.7 | 4.6 | 21.6 | 19.9 | 23.8 | 16.10 23:16:11 | 16.10 23:16:50 | 51 | 19.8 | 3000 | 2500 | 595 |
| R0G | 2 | PTB | 13.6 | 14.0 | 17.6 | 17.3 | 17.3 | 21.10 14:38:46 | 22.10 08:35:27 | 20 | -12.8 | 2500 | 2500 | -319 |
| R0G | 3 | Q | 12.9 | 14.3 | 17.5 | 15.9 | 15.9 | 17.10 19:15:37 | 27.10 00:31:58 | 177 | 5.5 | 4000 | 4000 | 219 |
| R0G | 4 | LYN | 13.7 | 11.2 | 15.6 | 15.6 | 15.6 | 05.11 06:21:29 | 12.11 20:00:58 | 26 | -13.7 | 2500 | 2500 | -343 |
| R0G | 5 | IRYS | 4.5 | 11.7 | 11.7 | 11.3 | 11.3 | 23.10 15:20:11 | 23.10 19:13:18 | 14 | -0.7 | 2000 | 2000 | -14 |
| R0G | 6 | UAI | 6.6 | 7.3 | 9.2 | 8.9 | 17.7 | 05.11 02:40:59 | 05.11 02:47:50 | 35 | -1.2 | 5000 | 2500 | -60 |
| R0G | 7 | BTR | 2.5 | 3.1 | 5.3 | 5.8 | 5.8 | 22.10 19:32:07 | 22.10 19:34:29 | 54 | 4.5 | 2000 | 2000 | 90 |
| R0G | 8 | ARIA | 3.1 | 3.5 | 6.0 | 5.0 | 7.5 | 23.10 09:02:54 | 02.11 09:25:40 | 66 | -0.7 | 3000 | 2000 | -20 |
| R0G | 9 | BULLA | 2.1 | 2.8 | 4.5 | 4.8 | 4.8 | 27.10 06:24:58 | 27.10 06:57:29 | 79 | 11.7 | 3500 | 3500 | 409 |
| R0G | 10 | BLESS | 1.6 | 1.3 | 3.2 | 4.7 | 4.7 | 29.10 18:08:33 | 29.10 18:10:07 | 3 | -1.6 | 1500 | 1500 | -25 |

## The tail coins at the trough

- E1 UAI: MTM dd 57.5 % of 5000 $ (2877 $), peak 02.11 08:55:13, trough 08.11 01:32:46 UTC; open at the trough: 10 fills (10 long / 0 short); the three lowest single marks of the coin: -36.5 %, -36.4 %, -36.3 % of the entry price; largest floating loss of the coin's open fills together -1724 $ at 08.11 01:32:46
- E1 Q: MTM dd 26.3 % of 4000 $ (1050 $), peak 18.10 00:31:34, trough 27.10 06:37:22 UTC; open at the trough: 6 fills (6 long / 0 short); the three lowest single marks of the coin: -31.7 %, -31.5 %, -29.6 % of the entry price; largest floating loss of the coin's open fills together -796 $ at 27.10 06:37:22
- R2 PTB: MTM dd 21.8 % of 2500 $ (545 $), peak 22.10 01:40:06, trough 22.10 08:35:27 UTC; open at the trough: 5 fills (5 long / 0 short); the three lowest single marks of the coin: -20.5 %, -19.2 %, -18.7 % of the entry price; largest floating loss of the coin's open fills together -446 $ at 22.10 08:35:27
- R2 AGT: MTM dd 21.6 % of 3000 $ (649 $), peak 16.10 23:16:11, trough 16.10 23:16:50 UTC; open at the trough: 5 fills (0 long / 5 short); the three lowest single marks of the coin: -26.5 %, -25.9 %, -25.3 % of the entry price; largest floating loss of the coin's open fills together -630 $ at 16.10 23:16:50
- R0G AGT: MTM dd 19.9 % of 3000 $ (596 $), peak 16.10 23:16:11, trough 16.10 23:16:50 UTC; open at the trough: 5 fills (0 long / 5 short); the three lowest single marks of the coin: -24.7 %, -23.6 %, -23.0 % of the entry price; largest floating loss of the coin's open fills together -580 $ at 16.10 23:16:50
- R0G PTB: MTM dd 17.3 % of 2500 $ (433 $), peak 21.10 14:38:46, trough 22.10 08:35:27 UTC; open at the trough: 4 fills (4 long / 0 short); the three lowest single marks of the coin: -17.8 %, -16.9 %, -15.1 % of the entry price; largest floating loss of the coin's open fills together -306 $ at 22.10 08:35:27
