# UAIUSDT 2026-11-08 01:15:00 .. 2026-11-08 01:40:00 UTC: every fill entered in the window, per variant (buys: every fill here is a buy)

how 0 = a maker limit at the target: the exit order rests at the live Kalman centre (re-pegged every second) and fills when a print goes through it; the centre lags the price, so in a fall the exit is the centre sliding down to the price, not a bounce — the fill is a maker fill at the centre of that second and the result is the loss. how 7 = the maker take at entry + k x V10, how 8 = the stop (a taker 4 ms after the first print at the stop level), how 1 = the take / target was already through when the exit order arrived (taker).

## Summary: what happens to the fills of the window under each variant ($ = net after fees, 500 $ a fill)

| variant | fills | maker take (how 7): n, $ | stop (how 8): n, $ | taker at arrival (how 1): n, $ | centre exit (how 0): n, $ | total $ | worst fill $ | first / last exit UTC |
|---|---|---|---|---|---|---|---|---|
| h6c | 10 | 0, +0 | 0, +0 | 0, +0 | 10, -1569 | -1569 | -168 | 01:34:03 / 01:34:03 |
| take1V | 31 | 25, +72 | 0, +0 | 2, +16 | 4, -417 | -329 | -165 | 01:20:38 / 01:34:03 |
| take2V | 23 | 16, +81 | 0, +0 | 2, +16 | 5, -655 | -558 | -168 | 01:20:56 / 01:34:03 |
| stop | 16 | 0, +0 | 9, -606 | 0, +0 | 7, -555 | -1160 | -110 | 01:23:13 / 01:34:03 |
| take1V+stop | 33 | 26, +77 | 1, -51 | 2, +16 | 4, -345 | -303 | -93 | 01:20:38 / 01:34:03 |
| take2V+stop | 27 | 17, +91 | 3, -157 | 2, +16 | 5, -420 | -470 | -93 | 01:20:56 / 01:34:03 |
| switch-all | 10 | 0, +0 | 0, +0 | 0, +0 | 10, -1569 | -1569 | -168 | 01:34:03 / 01:34:03 |
| switch-20 | 10 | 0, +0 | 0, +0 | 0, +0 | 10, -1569 | -1569 | -168 | 01:34:03 / 01:34:03 |

## h6c: 10 fills, -1569 $ (worst -168 $), the last exit 01:34:03

| # | rung (x V10) | entry UTC | entry price | exit UTC | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|
| 1 | 0.5 | 01:20:35.746 | 0.1224 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 808.0 | -168 |
| 2 | 1 | 01:20:35.746 | 0.1222 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 808.0 | -167 |
| 3 | 1.5 | 01:20:35.746 | 0.1219 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 808.0 | -166 |
| 4 | 2 | 01:20:35.746 | 0.1217 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 808.0 | -166 |
| 5 | 3 | 01:21:00.387 | 0.1206 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 783.3 | -163 |
| 6 | 4 | 01:21:00.387 | 0.1202 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 783.3 | -162 |
| 7 | 6 | 01:21:00.387 | 0.1194 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 783.3 | -159 |
| 8 | 8 | 01:21:00.387 | 0.1186 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 783.3 | -157 |
| 9 | 12 | 01:21:00.390 | 0.1170 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 783.3 | -152 |
| 10 | 16 | 01:23:13.810 | 0.1042 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 649.9 | -110 |

## take1V: 31 fills, -329 $ (worst -165 $), the last exit 01:34:03

| # | rung (x V10) | entry UTC | entry price | exit UTC | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|
| 1 | 0.5 | 01:20:35.746 | 0.1224 | 01:20:59.181 | 0.1229 | 7 maker take (entry + k V) | 23.4 | +2 |
| 2 | 1 | 01:20:35.746 | 0.1222 | 01:20:56.251 | 0.1227 | 7 maker take (entry + k V) | 20.5 | +2 |
| 3 | 1.5 | 01:20:35.746 | 0.1219 | 01:20:54.378 | 0.1224 | 7 maker take (entry + k V) | 18.6 | +2 |
| 4 | 2 | 01:20:35.746 | 0.1217 | 01:20:38.161 | 0.1222 | 7 maker take (entry + k V) | 2.4 | +2 |
| 5 | 0.5 | 01:21:00.387 | 0.1216 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 783.3 | -165 |
| 6 | 1 | 01:21:00.387 | 0.1214 | 01:21:00.391 | 0.1218 | 7 maker take (entry + k V) | 0.0 | +2 |
| 7 | 1.5 | 01:21:00.387 | 0.1212 | 01:21:00.391 | 0.1216 | 7 maker take (entry + k V) | 0.0 | +2 |
| 8 | 2 | 01:21:00.387 | 0.1210 | 01:21:00.391 | 0.1214 | 7 maker take (entry + k V) | 0.0 | +2 |
| 9 | 3 | 01:21:00.387 | 0.1206 | 01:21:00.391 | 0.1210 | 7 maker take (entry + k V) | 0.0 | +2 |
| 10 | 4 | 01:21:00.387 | 0.1202 | 01:21:00.391 | 0.1206 | 7 maker take (entry + k V) | 0.0 | +2 |
| 11 | 6 | 01:21:00.387 | 0.1194 | 01:21:00.391 | 0.1198 | 7 maker take (entry + k V) | 0.0 | +2 |
| 12 | 8 | 01:21:00.387 | 0.1186 | 01:21:00.391 | 0.1190 | 7 maker take (entry + k V) | 0.0 | +2 |
| 13 | 12 | 01:21:00.390 | 0.1170 | 01:21:00.394 | 0.1181 | 1 taker: target already through at arrival | 0.0 | +4 |
| 14 | 12 | 01:21:00.397 | 0.1170 | 01:21:00.435 | 0.1174 | 7 maker take (entry + k V) | 0.0 | +2 |
| 15 | 1 | 01:23:13.347 | 0.1132 | 01:23:13.352 | 0.1138 | 7 maker take (entry + k V) | 0.0 | +3 |
| 16 | 1.5 | 01:23:13.347 | 0.1129 | 01:23:13.352 | 0.1135 | 7 maker take (entry + k V) | 0.0 | +3 |
| 17 | 2 | 01:23:13.347 | 0.1126 | 01:23:13.351 | 0.1132 | 7 maker take (entry + k V) | 0.0 | +3 |
| 18 | 3 | 01:23:13.347 | 0.1120 | 01:23:13.351 | 0.1126 | 7 maker take (entry + k V) | 0.0 | +3 |
| 19 | 4 | 01:23:13.347 | 0.1114 | 01:23:13.351 | 0.1120 | 7 maker take (entry + k V) | 0.0 | +3 |
| 20 | 6 | 01:23:13.348 | 0.1102 | 01:23:13.352 | 0.1108 | 7 maker take (entry + k V) | 0.0 | +3 |
| 21 | 8 | 01:23:13.348 | 0.1090 | 01:23:13.352 | 0.1096 | 7 maker take (entry + k V) | 0.0 | +3 |
| 22 | 12 | 01:23:13.348 | 0.1066 | 01:23:13.352 | 0.1092 | 1 taker: target already through at arrival | 0.0 | +12 |
| 23 | 12 | 01:23:13.352 | 0.1066 | 01:23:30.603 | 0.1072 | 7 maker take (entry + k V) | 17.3 | +3 |
| 24 | 16 | 01:23:13.810 | 0.1042 | 01:23:13.831 | 0.1048 | 7 maker take (entry + k V) | 0.0 | +3 |
| 25 | 1 | 01:25:05.164 | 0.0985 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 538.5 | -87 |
| 26 | 1.5 | 01:25:05.164 | 0.0978 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 538.5 | -84 |
| 27 | 2 | 01:25:05.718 | 0.0971 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 538.0 | -81 |
| 28 | 3 | 01:25:05.792 | 0.0957 | 01:25:11.732 | 0.0971 | 7 maker take (entry + k V) | 5.9 | +7 |
| 29 | 3 | 01:25:29.415 | 0.0939 | 01:25:29.480 | 0.0950 | 7 maker take (entry + k V) | 0.1 | +6 |
| 30 | 3 | 01:29:23.250 | 0.0870 | 01:29:23.254 | 0.0884 | 7 maker take (entry + k V) | 0.0 | +8 |
| 31 | 4 | 01:29:23.250 | 0.0856 | 01:29:23.254 | 0.0870 | 7 maker take (entry + k V) | 0.0 | +8 |

## take2V: 23 fills, -558 $ (worst -168 $), the last exit 01:34:03

| # | rung (x V10) | entry UTC | entry price | exit UTC | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|
| 1 | 0.5 | 01:20:35.746 | 0.1224 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 808.0 | -168 |
| 2 | 1 | 01:20:35.746 | 0.1222 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 808.0 | -167 |
| 3 | 1.5 | 01:20:35.746 | 0.1219 | 01:20:59.181 | 0.1229 | 7 maker take (entry + k V) | 23.4 | +4 |
| 4 | 2 | 01:20:35.746 | 0.1217 | 01:20:56.251 | 0.1227 | 7 maker take (entry + k V) | 20.5 | +4 |
| 5 | 1.5 | 01:21:00.387 | 0.1212 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 783.3 | -164 |
| 6 | 2 | 01:21:00.387 | 0.1210 | 01:21:00.391 | 0.1218 | 7 maker take (entry + k V) | 0.0 | +3 |
| 7 | 3 | 01:21:00.387 | 0.1206 | 01:21:00.391 | 0.1214 | 7 maker take (entry + k V) | 0.0 | +3 |
| 8 | 4 | 01:21:00.387 | 0.1202 | 01:21:00.391 | 0.1210 | 7 maker take (entry + k V) | 0.0 | +3 |
| 9 | 6 | 01:21:00.387 | 0.1194 | 01:21:00.391 | 0.1202 | 7 maker take (entry + k V) | 0.0 | +3 |
| 10 | 8 | 01:21:00.387 | 0.1186 | 01:21:00.391 | 0.1194 | 7 maker take (entry + k V) | 0.0 | +3 |
| 11 | 12 | 01:21:00.390 | 0.1170 | 01:21:00.394 | 0.1181 | 1 taker: target already through at arrival | 0.0 | +4 |
| 12 | 12 | 01:21:00.397 | 0.1170 | 01:21:00.503 | 0.1178 | 7 maker take (entry + k V) | 0.1 | +3 |
| 13 | 2 | 01:23:13.347 | 0.1126 | 01:23:13.352 | 0.1138 | 7 maker take (entry + k V) | 0.0 | +5 |
| 14 | 3 | 01:23:13.347 | 0.1120 | 01:23:13.351 | 0.1132 | 7 maker take (entry + k V) | 0.0 | +5 |
| 15 | 4 | 01:23:13.347 | 0.1114 | 01:23:13.351 | 0.1126 | 7 maker take (entry + k V) | 0.0 | +5 |
| 16 | 6 | 01:23:13.348 | 0.1102 | 01:23:13.352 | 0.1114 | 7 maker take (entry + k V) | 0.0 | +5 |
| 17 | 8 | 01:23:13.348 | 0.1090 | 01:23:13.352 | 0.1102 | 7 maker take (entry + k V) | 0.0 | +5 |
| 18 | 12 | 01:23:13.348 | 0.1066 | 01:23:13.352 | 0.1092 | 1 taker: target already through at arrival | 0.0 | +12 |
| 19 | 12 | 01:23:13.352 | 0.1066 | 01:23:34.522 | 0.1078 | 7 maker take (entry + k V) | 21.2 | +5 |
| 20 | 16 | 01:23:13.810 | 0.1042 | 01:23:13.878 | 0.1054 | 7 maker take (entry + k V) | 0.1 | +6 |
| 21 | 2 | 01:25:05.718 | 0.0971 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 538.0 | -81 |
| 22 | 3 | 01:25:05.792 | 0.0957 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 537.9 | -75 |
| 23 | 4 | 01:29:23.250 | 0.0856 | 01:29:23.254 | 0.0884 | 7 maker take (entry + k V) | 0.0 | +16 |

## stop: 16 fills, -1160 $ (worst -110 $), the last exit 01:34:03

| # | rung (x V10) | entry UTC | entry price | exit UTC | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|
| 1 | 0.5 | 01:20:35.746 | 0.1224 | 01:23:13.352 | 0.1092 | 8 stop taker | 157.6 | -54 |
| 2 | 1 | 01:20:35.746 | 0.1222 | 01:23:13.352 | 0.1092 | 8 stop taker | 157.6 | -53 |
| 3 | 1.5 | 01:20:35.746 | 0.1219 | 01:23:13.352 | 0.1092 | 8 stop taker | 157.6 | -52 |
| 4 | 2 | 01:20:35.746 | 0.1217 | 01:23:13.353 | 0.1140 | 8 stop taker | 157.6 | -32 |
| 5 | 3 | 01:21:00.387 | 0.1206 | 01:23:13.814 | 0.1042 | 8 stop taker | 133.4 | -68 |
| 6 | 4 | 01:21:00.387 | 0.1202 | 01:23:44.218 | 0.0999 | 8 stop taker | 163.8 | -85 |
| 7 | 6 | 01:21:00.387 | 0.1194 | 01:23:44.218 | 0.0999 | 8 stop taker | 163.8 | -82 |
| 8 | 8 | 01:21:00.387 | 0.1186 | 01:23:44.225 | 0.1001 | 8 stop taker | 163.8 | -78 |
| 9 | 12 | 01:21:00.390 | 0.1170 | 01:25:29.419 | 0.0935 | 8 stop taker | 269.0 | -101 |
| 10 | 16 | 01:23:13.810 | 0.1042 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 649.9 | -110 |
| 11 | 0.5 | 01:24:23.100 | 0.1001 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 580.6 | -94 |
| 12 | 1 | 01:25:05.164 | 0.0985 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 538.5 | -87 |
| 13 | 1.5 | 01:25:05.164 | 0.0978 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 538.5 | -84 |
| 14 | 2 | 01:25:05.718 | 0.0971 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 538.0 | -81 |
| 15 | 3 | 01:25:05.792 | 0.0957 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 537.9 | -75 |
| 16 | 4 | 01:29:23.250 | 0.0856 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 280.5 | -25 |

## take1V+stop: 33 fills, -303 $ (worst -93 $), the last exit 01:34:03

| # | rung (x V10) | entry UTC | entry price | exit UTC | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|
| 1 | 0.5 | 01:20:35.746 | 0.1224 | 01:20:59.181 | 0.1229 | 7 maker take (entry + k V) | 23.4 | +2 |
| 2 | 1 | 01:20:35.746 | 0.1222 | 01:20:56.251 | 0.1227 | 7 maker take (entry + k V) | 20.5 | +2 |
| 3 | 1.5 | 01:20:35.746 | 0.1219 | 01:20:54.378 | 0.1224 | 7 maker take (entry + k V) | 18.6 | +2 |
| 4 | 2 | 01:20:35.746 | 0.1217 | 01:20:38.161 | 0.1222 | 7 maker take (entry + k V) | 2.4 | +2 |
| 5 | 0.5 | 01:21:00.387 | 0.1216 | 01:23:13.352 | 0.1092 | 8 stop taker | 133.0 | -51 |
| 6 | 1 | 01:21:00.387 | 0.1214 | 01:21:00.391 | 0.1218 | 7 maker take (entry + k V) | 0.0 | +2 |
| 7 | 1.5 | 01:21:00.387 | 0.1212 | 01:21:00.391 | 0.1216 | 7 maker take (entry + k V) | 0.0 | +2 |
| 8 | 2 | 01:21:00.387 | 0.1210 | 01:21:00.391 | 0.1214 | 7 maker take (entry + k V) | 0.0 | +2 |
| 9 | 3 | 01:21:00.387 | 0.1206 | 01:21:00.391 | 0.1210 | 7 maker take (entry + k V) | 0.0 | +2 |
| 10 | 4 | 01:21:00.387 | 0.1202 | 01:21:00.391 | 0.1206 | 7 maker take (entry + k V) | 0.0 | +2 |
| 11 | 6 | 01:21:00.387 | 0.1194 | 01:21:00.391 | 0.1198 | 7 maker take (entry + k V) | 0.0 | +2 |
| 12 | 8 | 01:21:00.387 | 0.1186 | 01:21:00.391 | 0.1190 | 7 maker take (entry + k V) | 0.0 | +2 |
| 13 | 12 | 01:21:00.390 | 0.1170 | 01:21:00.394 | 0.1181 | 1 taker: target already through at arrival | 0.0 | +4 |
| 14 | 12 | 01:21:00.397 | 0.1170 | 01:21:00.435 | 0.1174 | 7 maker take (entry + k V) | 0.0 | +2 |
| 15 | 1 | 01:23:13.347 | 0.1132 | 01:23:13.352 | 0.1138 | 7 maker take (entry + k V) | 0.0 | +3 |
| 16 | 1.5 | 01:23:13.347 | 0.1129 | 01:23:13.352 | 0.1135 | 7 maker take (entry + k V) | 0.0 | +3 |
| 17 | 2 | 01:23:13.347 | 0.1126 | 01:23:13.351 | 0.1132 | 7 maker take (entry + k V) | 0.0 | +3 |
| 18 | 3 | 01:23:13.347 | 0.1120 | 01:23:13.351 | 0.1126 | 7 maker take (entry + k V) | 0.0 | +3 |
| 19 | 4 | 01:23:13.347 | 0.1114 | 01:23:13.351 | 0.1120 | 7 maker take (entry + k V) | 0.0 | +3 |
| 20 | 6 | 01:23:13.348 | 0.1102 | 01:23:13.352 | 0.1108 | 7 maker take (entry + k V) | 0.0 | +3 |
| 21 | 8 | 01:23:13.348 | 0.1090 | 01:23:13.352 | 0.1096 | 7 maker take (entry + k V) | 0.0 | +3 |
| 22 | 12 | 01:23:13.348 | 0.1066 | 01:23:13.352 | 0.1092 | 1 taker: target already through at arrival | 0.0 | +12 |
| 23 | 12 | 01:23:13.352 | 0.1066 | 01:23:30.603 | 0.1072 | 7 maker take (entry + k V) | 17.3 | +3 |
| 24 | 16 | 01:23:13.810 | 0.1042 | 01:23:13.831 | 0.1048 | 7 maker take (entry + k V) | 0.0 | +3 |
| 25 | 0.5 | 01:24:23.100 | 0.1001 | 01:24:23.612 | 0.1011 | 7 maker take (entry + k V) | 0.5 | +5 |
| 26 | 0.5 | 01:25:04.981 | 0.1000 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 538.7 | -93 |
| 27 | 1 | 01:25:05.164 | 0.0985 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 538.5 | -87 |
| 28 | 1.5 | 01:25:05.164 | 0.0978 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 538.5 | -84 |
| 29 | 2 | 01:25:05.718 | 0.0971 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 538.0 | -81 |
| 30 | 3 | 01:25:05.792 | 0.0957 | 01:25:11.732 | 0.0971 | 7 maker take (entry + k V) | 5.9 | +7 |
| 31 | 3 | 01:25:29.415 | 0.0939 | 01:25:29.480 | 0.0950 | 7 maker take (entry + k V) | 0.1 | +6 |
| 32 | 3 | 01:29:23.250 | 0.0870 | 01:29:23.254 | 0.0884 | 7 maker take (entry + k V) | 0.0 | +8 |
| 33 | 4 | 01:29:23.250 | 0.0856 | 01:29:23.254 | 0.0870 | 7 maker take (entry + k V) | 0.0 | +8 |

## take2V+stop: 27 fills, -470 $ (worst -93 $), the last exit 01:34:03

| # | rung (x V10) | entry UTC | entry price | exit UTC | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|
| 1 | 0.5 | 01:20:35.746 | 0.1224 | 01:23:13.352 | 0.1092 | 8 stop taker | 157.6 | -54 |
| 2 | 1 | 01:20:35.746 | 0.1222 | 01:23:13.352 | 0.1092 | 8 stop taker | 157.6 | -53 |
| 3 | 1.5 | 01:20:35.746 | 0.1219 | 01:20:59.181 | 0.1229 | 7 maker take (entry + k V) | 23.4 | +4 |
| 4 | 2 | 01:20:35.746 | 0.1217 | 01:20:56.251 | 0.1227 | 7 maker take (entry + k V) | 20.5 | +4 |
| 5 | 1.5 | 01:21:00.387 | 0.1212 | 01:23:13.352 | 0.1092 | 8 stop taker | 133.0 | -50 |
| 6 | 2 | 01:21:00.387 | 0.1210 | 01:21:00.391 | 0.1218 | 7 maker take (entry + k V) | 0.0 | +3 |
| 7 | 3 | 01:21:00.387 | 0.1206 | 01:21:00.391 | 0.1214 | 7 maker take (entry + k V) | 0.0 | +3 |
| 8 | 4 | 01:21:00.387 | 0.1202 | 01:21:00.391 | 0.1210 | 7 maker take (entry + k V) | 0.0 | +3 |
| 9 | 6 | 01:21:00.387 | 0.1194 | 01:21:00.391 | 0.1202 | 7 maker take (entry + k V) | 0.0 | +3 |
| 10 | 8 | 01:21:00.387 | 0.1186 | 01:21:00.391 | 0.1194 | 7 maker take (entry + k V) | 0.0 | +3 |
| 11 | 12 | 01:21:00.390 | 0.1170 | 01:21:00.394 | 0.1181 | 1 taker: target already through at arrival | 0.0 | +4 |
| 12 | 12 | 01:21:00.397 | 0.1170 | 01:21:00.503 | 0.1178 | 7 maker take (entry + k V) | 0.1 | +3 |
| 13 | 2 | 01:23:13.347 | 0.1126 | 01:23:13.352 | 0.1138 | 7 maker take (entry + k V) | 0.0 | +5 |
| 14 | 3 | 01:23:13.347 | 0.1120 | 01:23:13.351 | 0.1132 | 7 maker take (entry + k V) | 0.0 | +5 |
| 15 | 4 | 01:23:13.347 | 0.1114 | 01:23:13.351 | 0.1126 | 7 maker take (entry + k V) | 0.0 | +5 |
| 16 | 6 | 01:23:13.348 | 0.1102 | 01:23:13.352 | 0.1114 | 7 maker take (entry + k V) | 0.0 | +5 |
| 17 | 8 | 01:23:13.348 | 0.1090 | 01:23:13.352 | 0.1102 | 7 maker take (entry + k V) | 0.0 | +5 |
| 18 | 12 | 01:23:13.348 | 0.1066 | 01:23:13.352 | 0.1092 | 1 taker: target already through at arrival | 0.0 | +12 |
| 19 | 12 | 01:23:13.352 | 0.1066 | 01:23:34.522 | 0.1078 | 7 maker take (entry + k V) | 21.2 | +5 |
| 20 | 16 | 01:23:13.810 | 0.1042 | 01:23:13.878 | 0.1054 | 7 maker take (entry + k V) | 0.1 | +6 |
| 21 | 0.5 | 01:24:23.100 | 0.1001 | 01:24:26.394 | 0.1021 | 7 maker take (entry + k V) | 3.3 | +10 |
| 22 | 0.5 | 01:25:04.981 | 0.1000 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 538.7 | -93 |
| 23 | 1 | 01:25:05.164 | 0.0985 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 538.5 | -87 |
| 24 | 1.5 | 01:25:05.164 | 0.0978 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 538.5 | -84 |
| 25 | 2 | 01:25:05.718 | 0.0971 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 538.0 | -81 |
| 26 | 3 | 01:25:05.792 | 0.0957 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 537.9 | -75 |
| 27 | 4 | 01:29:23.250 | 0.0856 | 01:29:23.254 | 0.0884 | 7 maker take (entry + k V) | 0.0 | +16 |

## switch-all: 10 fills, -1569 $ (worst -168 $), the last exit 01:34:03

| # | rung (x V10) | entry UTC | entry price | exit UTC | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|
| 1 | 0.5 | 01:20:35.746 | 0.1224 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 808.0 | -168 |
| 2 | 1 | 01:20:35.746 | 0.1222 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 808.0 | -167 |
| 3 | 1.5 | 01:20:35.746 | 0.1219 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 808.0 | -166 |
| 4 | 2 | 01:20:35.746 | 0.1217 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 808.0 | -166 |
| 5 | 3 | 01:21:00.387 | 0.1206 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 783.3 | -163 |
| 6 | 4 | 01:21:00.387 | 0.1202 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 783.3 | -162 |
| 7 | 6 | 01:21:00.387 | 0.1194 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 783.3 | -159 |
| 8 | 8 | 01:21:00.387 | 0.1186 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 783.3 | -157 |
| 9 | 12 | 01:21:00.390 | 0.1170 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 783.3 | -152 |
| 10 | 16 | 01:23:13.810 | 0.1042 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 649.9 | -110 |

## switch-20: 10 fills, -1569 $ (worst -168 $), the last exit 01:34:03

| # | rung (x V10) | entry UTC | entry price | exit UTC | exit price | how | hold s | $ |
|---|---|---|---|---|---|---|---|---|
| 1 | 0.5 | 01:20:35.746 | 0.1224 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 808.0 | -168 |
| 2 | 1 | 01:20:35.746 | 0.1222 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 808.0 | -167 |
| 3 | 1.5 | 01:20:35.746 | 0.1219 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 808.0 | -166 |
| 4 | 2 | 01:20:35.746 | 0.1217 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 808.0 | -166 |
| 5 | 3 | 01:21:00.387 | 0.1206 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 783.3 | -163 |
| 6 | 4 | 01:21:00.387 | 0.1202 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 783.3 | -162 |
| 7 | 6 | 01:21:00.387 | 0.1194 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 783.3 | -159 |
| 8 | 8 | 01:21:00.387 | 0.1186 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 783.3 | -157 |
| 9 | 12 | 01:21:00.390 | 0.1170 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 783.3 | -152 |
| 10 | 16 | 01:23:13.810 | 0.1042 | 01:34:03.711 | 0.0814 | 0 maker limit at the live-centre target | 649.9 | -110 |

