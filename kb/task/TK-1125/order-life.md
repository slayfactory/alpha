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
- This run differs from row 4 of `long-wait.md` (orders dropped after the fact): a taken-back order frees the coin for the next blow. Lots kept / new / lost against live are in `long-wait/life-tables.md` (20 ms, kept / new / lost: fine step 191 / 0 / 215, every contract 401 / 9 / 741). On the fine step no life up to 2 s takes a new lot; the difference is the dropped late lots alone.
- Stops within 1 s of the fill (lots a grid, R): live 110 (-91); 20 ms 54 (-38); 1 s 81 (-60); 10 s 117 (-101).

## Is the smaller drawdown one path's luck? (the coordinator's last look; stored lots only)

`book hold --mix --dd 3305,103305,103302` (commit 49370a34b, binary md5 9e4b2b85); tables `long-wait/life-dd-boot.tsv`, `life-dd-parts.tsv`, `life-dd-trades.tsv`. Three rows picked after the table above was seen; the family is 10 + 10 rows, and no share below is corrected for that.

3-day blocks drawn together for both books (4 000 draws, seed 1), fine step; 5 / 50 / 95 %:

| row | its drawdown $ | $ at an equal drawdown | share: more $ | share: less drawdown | share: beats live at equal drawdown |
|---|---|---|---|---|---|
| life 1 s, both sides | 27 / 35 / 52 | 820 / 1524 / 2307 | 0.16 | 0.98 | 0.94 |
| live longs + 1 s shorts | 30 / 47 / 81 | 751 / 1232 / 1893 | 0.72 | 0.89 | 0.90 |
| live longs + 100 ms shorts | 29 / 43 / 71 | 868 / 1331 / 1902 | 0.60 | 0.99 | 0.97 |

Live's own drawdown in the draws: 38 / 56 / 88 $ (52 on the path). Every contract, the share that beats live at an equal drawdown: 0.82, 0.88, 0.92.

Without the block of 22 - 24 October live is 890 $ at 41 $ and the 1 s life 962 $ at that drawdown (x1.08, not x1.41). The best of the 20 rows picked on one half of the blocks gives x1.16 [0.74 .. 1.65] on the other.

By grid and by half, $ / drawdown $ / $ at live's drawdown:

| part | live | life 1 s | longs + 1 s shorts | longs + 100 ms shorts |
|---|---|---|---|---|
| grid 0 | 1003 / 52 | 945 / 34 / 1474 | 1047 / 41 / 1334 | 1030 / 40 / 1347 |
| grid 500 | 1010 / 52 | 933 / 36 / 1361 | 1038 / 41 / 1327 | 1027 / 40 / 1343 |
| grid 250 | 997 / 52 | 923 / 35 / 1371 | 1022 / 41 / 1293 | 1009 / 40 / 1320 |
| grid 750 | 1026 / 52 | 945 / 34 / 1474 | 1058 / 41 / 1349 | 1032 / 40 / 1350 |
| 1 Oct - 8 Nov | 725 / 52 | 669 / 35 / 1013 | 758 / 41 / 964 | 742 / 40 / 971 |
| 9 Nov - 18 Dec | 284 / 30 | 268 / 25 / 322 | 284 / 28 / 311 | 282 / 25 / 343 |

The four grids are nearly the same trades, not four tries.

Live's 52 $ (fine step) is one night, the same 9 lots on every grid, 23 Oct 19:55 - 24 Oct 01:30 UTC, every one stopped:

| fill (UTC) | coin | side | $ | signal to fill ms | not taken by |
|---|---|---|---|---|---|
| 23 Oct 19:55 | IRYSUSDT | short | -12.8 | 8 | - |
| 23 Oct 19:59 | IRYSUSDT | long | -4.3 | 2063 | 1 s |
| 23 Oct 21:36 | AGTUSDT | long | -4.8 | 2088 | 1 s |
| 23 Oct 23:31 | AGTUSDT | long | -5.5 | 5 | - |
| 24 Oct 00:25 | BIRBUSDT | short | -5.6 | 1210 | 1 s, both mixes |
| 24 Oct 00:35 | BIRBUSDT | short | -6.8 | 1758 | 1 s, both mixes |
| 24 Oct 00:43 | BIRBUSDT | long | -2.1 | 223 | - |
| 24 Oct 00:44 | BIRBUSDT | long | -5.9 | 217 | 1 s |
| 24 Oct 01:30 | IRYSUSDT | long | -4.7 | 773 | - |

The 1 s life removes 5 of the 9 (-27.4 $ of -52.4); each mix removes the two BIRB shorts (-12.4 $). In every contract live's deepest fall is another one (5 - 11 Dec, about 150 $, 95 - 110 lots a grid).
