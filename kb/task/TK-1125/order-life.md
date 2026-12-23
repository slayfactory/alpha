# TK-1125 / H-530: how long the order may wait (rows, no word)

Page: `order-life-draft.md` (branch `t3/tk1125-records-5`). Owner: «а попробуй повводить различные задержки от сигнала  до входа / посмотри все вообще сделки, сколько времени от сигнала до входа у всех» · «надо как то придумать чтобы не втыкаться посередине палки если она еще летит».

Engine turn: the coordinator's `tk1125-life`, cell 1504 with a clock from the start of the zone in place of the MACD life (cells 3300 - 3309), four gates `gate1504 equal`. Walk with `--beyond-after` (39 579 lots), `book hold --mix`. Seen days 1 Oct - 18 Dec 2026, mean of four grids, one 500 $ deposit a grid. All tables and columns: `long-wait/life-tables.md`, `long-wait/life-*.tsv`.

## Fine step

| life | $ (% of 500) | dd $ | $ at live dd | trades | won % | long / short $ | diff to live, 3-day blocks | diff, coin-days |
|---|---|---|---|---|---|---|---|---|
| live (MACD) | 1009 (202) | 52 | 1009 | 406 | 57 | 545 / 464 | - | - |
| 20 ms | 738 (148) | 29 | 1331 | 191 | 65 | 329 / 409 | -271 [-493 .. -58] | [-527 .. -35] |
| 50 ms | 825 (165) | 33 | 1295 | 215 | 66 | 375 / 450 | -184 [-399 .. 27] | [-448 .. 50] |
| 100 ms | 800 (160) | 33 | 1254 | 221 | 64 | 348 / 452 | -209 [-436 .. 9] | [-476 .. 29] |
| 250 ms | 789 (158) | 51 | 815 | 231 | 64 | 353 / 436 | -220 [-466 .. 1] | [-517 .. 22] |
| 500 ms | 891 (178) | 33 | 1402 | 252 | 64 | 416 / 475 | -118 [-266 .. 31] | [-288 .. 54] |
| 1 s | 937 (187) | 35 | 1418 | 286 | 62 | 467 / 469 | -73 [-207 .. 66] | [-217 .. 70] |
| 2 s | 933 (187) | 46 | 1063 | 326 | 58 | 484 / 449 | -77 [-178 .. 36] | [-206 .. 47] |
| 3 s | 993 (199) | 47 | 1111 | 362 | 58 | 491 / 502 | -16 [-101 .. 63] | [-122 .. 77] |
| 5 s | 981 (196) | 52 | 981 | 395 | 57 | 519 / 461 | -29 [-66 .. 5] | [-75 .. 14] |
| 10 s | 1014 (203) | 57 | 930 | 431 | 56 | 513 / 501 | 5 [-98 .. 163] | [-112 .. 182] |

Every contract: live 1334 $ (dd 151); 20 ms .. 10 s = 881, 952, 955, 1136, 1207, 1273, 1250, 1314, 1258, 1116 $, dd 70, 60, 61, 61, 70, 66, 141, 131, 139, 168; at the drawdown of live 1893, 2381, 2359, 2825, 2593, 2892, 1336, 1512, 1362, 1000 $.

## The longs of the live rule with the shorts of each life (one deposit), fine step

| shorts' life | $ | dd $ | $ at live dd | diff to live, coin-days |
|---|---|---|---|---|
| 20 ms | 996 | 40 | 1303 | -13 [-186 .. 171] |
| 50 ms | 1044 | 40 | 1366 | 34 [-109 .. 187] |
| 100 ms | 1024 | 40 | 1340 | 15 [-126 .. 156] |
| 250 ms | 1008 | 40 | 1319 | -1 [-127 .. 124] |
| 500 ms | 1048 | 40 | 1371 | 39 [-93 .. 177] |
| 1 s | 1041 | 41 | 1326 | 32 [-80 .. 150] |
| 2 s | 994 | 49 | 1070 | -15 [-97 .. 59] |
| 3 s | 1047 | 47 | 1171 | 38 [-8 .. 87] |
| 5 s | 1006 | 52 | 1006 | -3 [-34 .. 27] |
| 10 s | 1050 | 57 | 965 | 41 [-65 .. 216] |

## Read by the page's rule

- In $ no life stands above live with a band above zero; 10 s is +5.
- At the drawdown of live the cells 20 ms .. 3 s stand above 1009 $, and more than three neighbours do so together (250 ms is below: 815). 10 cells = 10 tries; the best at that drawdown is 1 s: 1418 $ (937 $ at dd 35).
- The mix rows are 10 more rows looked at; no band lies above zero.
- Days are seen and the split by time to fill was seen before the page.
- This run differs from row 4 of `long-wait.md` (orders dropped after the fact): a taken-back order frees the coin for the next blow. Lots kept / new / lost against live are in `long-wait/life-tables.md` (20 ms, kept / new / lost: fine step 191 / 0 / 215, every contract 401 / 9 / 741).
- Stops within 1 s of the fill (lots a grid, R): live 110 (-91); 20 ms 54 (-38); 1 s 81 (-60); 10 s 117 (-101).
