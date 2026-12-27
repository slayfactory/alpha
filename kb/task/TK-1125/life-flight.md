# TK-1125 / H-574: the order's life of 50 ms and 1 s against the network (rows, no word; seen days 1 Oct - 18 Dec 2026)

**The flight costs every life about alike: 4 -> 8 ms takes live 191 -> 105 % of the deposit, 1 s 178 -> 102, 50 ms 156 -> 78 (fine step). ~~The 1 s life has the smaller drawdown in all eight rows~~ (February - July: not repeated: at 4 ms it falls more, 74 against 68 $, at 5 / 6 / 8 a little less, `flight-feb-jul.md`), and here they are two episodes: on the fine step live's largest fall is one evening (23.10 19:55 - 24.10 01:30, nine lots) at every flight, on every contract 5 - 11/12 December. Without that evening the 1 s life has no lead on the fine step: 941 $ at live's drawdown against 994 (grid 0). What stands: the fills later than 1 s are the poor ones, +0.13 R a lot against +0.64. The 50 ms life has the smaller drawdown except at 6 ms on the fine step (13.3 against 10.7 %). No life makes more $ than live at any flight.**

Thesis (page `burst-order-draft.md`): false if the shorter lives lose their smaller drawdown as the flight grows. 1 s: not seen. 50 ms: once, at 6 ms, fine step only.

Account as H-539: cell 1504 with `bl`, `bf` = `ml` = d, `book stop-news` d / d at every flight (one clock: rows are like for like), mended exits, one 500 $ deposit a grid, mean of four grids, LYNUSDT out. The life runs from the first print of the 5 % move, not from the order's arrival; the taking back flies d ms, and a print in the ms it arrives still fills. Live 8 ms reads 105 %, H-539's 115 % was without `stop-news`. Binaries: engine `alpha-wickentry-nr` (2f06fdbd), reading 5630afcf, place f1a0f103 (both H-571's builds, branch not landed; their `stop-news`, `walk`, `hold` code equals this branch).
Gates (`life-flight/gate.log`, `run.log`): 1504 equal to the stored run on all four grids. 4 ms without `stop-news`: live, 50 ms, 1 s equal to H-530's stored table, 450 of 450 values (H-530 kept no lot list; lots a grid 498 and 853 as its log). Live at 4 ms after `stop-news`: 954.8 $, 52 $ drawdown, 406 lots, as H-539.
Columns: % of the deposit. MFE/MAE in R. A / B = share of fills with 1/5, 1/4, 1/3 of the stick or less left beyond them, of 100; tip A = furthest price until it has come back by half of the way, B by the whole way, 60 s at most; start = `ref`. Place is over walked lots, before the 500 $ limit (live 4 ms: 411). Further = lots live filled further out on the same stick within 60 s.

Fine step:
| life, flight ms | lots | % | dd % | at live's dd % | Sharpe | won | +/- | worst $ | MFE/MAE R | long/short % | Oct/Nov/Dec % | minus live, %: 3-day; coin-days | A 5th/4th/3rd | B | further |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| live, 4 | 406 | 191 | 10.5 | 191 | 9.9 | 56 | 1.53 | -17.4 | 2.09/-0.87 | 105/86 | 114/54/23 | - | 65/72/77 | 48/56/63 | - |
| 50 ms, 4 | 215 | 156 | 7.1 | 230 | 10.8 | 64 | 1.50 | -16.8 | 2.56/-0.86 | 72/84 | 80/56/20 | -34 [-76; +7]; [-87; +12] | 78/85/87 | 52/62/69 | 0 |
| 1 s, 4 | 286 | 178 | 8.2 | 227 | 10.4 | 61 | 1.55 | -17.4 | 2.38/-0.88 | 90/89 | 98/52/28 | -13 [-39; +14]; [-42; +16] | 73/79/82 | 51/60/67 | 0 |
| live, 5 | 394 | 163 | 9.7 | 163 | 7.8 | 55 | 1.51 | -18.5 | 1.97/-0.91 | 104/59 | 100/43/20 | - | 63/70/77 | 45/55/63 | - |
| 50 ms, 5 | 187 | 124 | 5.5 | 217 | 8.7 | 63 | 1.50 | -16.6 | 2.42/-0.93 | 65/59 | 64/44/16 | -38 [-84; +6]; [-91; +8] | 77/85/88 | 48/61/70 | 0 |
| 1 s, 5 | 268 | 145 | 7.6 | 184 | 8.1 | 59 | 1.49 | -18.5 | 2.21/-0.92 | 83/61 | 82/41/22 | -18 [-48; +10]; [-50; +12] | 71/78/83 | 48/60/68 | 0 |
| live, 6 | 384 | 130 | 10.7 | 130 | 7.1 | 52 | 1.53 | -16.6 | 1.91/-0.95 | 74/56 | 93/35/3 | - | 61/68/76 | 45/54/63 | - |
| 50 ms, 6 | 183 | 100 | 13.3 | 81 | 7.0 | 59 | 1.45 | -32.2 | 2.33/-1.01 | 44/56 | 55/42/4 | -30 [-75; +14]; [-86; +17] | 73/83/87 | 50/61/69 | 0 |
| 1 s, 6 | 257 | 127 | 9.0 | 150 | 7.8 | 56 | 1.57 | -16.6 | 2.18/-0.96 | 61/66 | 81/38/8 | -4 [-31; +24]; [-32; +25] | 69/77/82 | 49/59/68 | 0 |
| live, 8 | 363 | 105 | 10.3 | 105 | 6.0 | 51 | 1.47 | -19.1 | 1.81/-1.00 | 61/43 | 69/25/11 | - | 54/64/72 | 43/52/61 | - |
| 50 ms, 8 | 146 | 78 | 5.1 | 157 | 7.5 | 58 | 1.53 | -13.9 | 2.24/-1.11 | 27/51 | 31/31/16 | -27 [-71; +17]; [-77; +22] | 62/77/83 | 47/59/68 | 0 |
| 1 s, 8 | 226 | 102 | 7.3 | 143 | 6.8 | 55 | 1.54 | -13.9 | 2.08/-1.04 | 45/57 | 56/28/17 | -3 [-31; +27]; [-33; +27] | 60/71/78 | 47/57/66 | 0 |

Every contract:
| life, flight ms | lots | % | dd % | at live's dd % | Sharpe | won | +/- | worst $ | MFE/MAE R | long/short % | Oct/Nov/Dec % | minus live, %: 3-day; coin-days | A 5th/4th/3rd | B | further |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| live, 4 | 1142 | 253 | 28.6 | 253 | 8.4 | 49 | 1.48 | -26.2 | 1.93/-0.93 | 170/83 | 141/76/36 | - | 59/67/76 | 44/52/63 | - |
| 50 ms, 4 | 472 | 177 | 16.2 | 315 | 9.1 | 53 | 1.49 | -26.2 | 2.33/-0.97 | 92/86 | 82/71/25 | -75 [-150; -4]; [-165; +12] | 67/75/83 | 44/55/66 | 0 |
| 1 s, 4 | 745 | 243 | 19.6 | 355 | 9.7 | 51 | 1.57 | -26.2 | 2.16/-0.96 | 146/97 | 123/72/48 | -10 [-60; +43]; [-65; +43] | 64/72/80 | 45/55/66 | 1 |
| live, 5 | 1119 | 211 | 33.7 | 211 | 6.9 | 48 | 1.44 | -26.2 | 1.84/-0.95 | 159/52 | 121/75/16 | - | 58/66/75 | 43/52/63 | - |
| 50 ms, 5 | 421 | 129 | 18.3 | 238 | 7.1 | 52 | 1.45 | -26.2 | 2.18/-1.03 | 77/52 | 56/62/11 | -82 [-166; -5]; [-170; +6] | 63/74/82 | 41/54/67 | 0 |
| 1 s, 5 | 710 | 183 | 24.0 | 257 | 7.7 | 50 | 1.49 | -26.2 | 2.04/-0.99 | 128/55 | 97/67/19 | -28 [-82; +23]; [-88; +33] | 62/70/79 | 44/54/66 | 1 |
| live, 6 | 1111 | 173 | 38.0 | 173 | 5.8 | 47 | 1.41 | -61.0 | 1.82/-0.96 | 134/39 | 110/61/3 | - | 57/66/75 | 43/52/63 | - |
| 50 ms, 6 | 414 | 113 | 17.9 | 240 | 5.4 | 51 | 1.38 | -61.0 | 2.15/-1.04 | 64/49 | 51/58/4 | -60 [-141; +19]; [-151; +28] | 63/74/82 | 43/54/67 | 0 |
| 1 s, 6 | 701 | 169 | 23.4 | 276 | 6.5 | 49 | 1.48 | -61.0 | 2.03/-1.00 | 117/52 | 96/65/8 | -4 [-55; +48]; [-60; +53] | 61/70/78 | 44/54/66 | 1 |
| live, 8 | 1072 | 157 | 32.8 | 157 | 5.7 | 47 | 1.41 | -61.0 | 1.75/-0.98 | 114/43 | 90/45/23 | - | 54/63/73 | 43/52/62 | - |
| 50 ms, 8 | 340 | 77 | 16.5 | 152 | 5.3 | 49 | 1.39 | -61.0 | 2.02/-1.11 | 27/50 | 22/35/20 | -81 [-160; -5]; [-178; +13] | 55/68/77 | 43/54/65 | 0 |
| 1 s, 8 | 644 | 148 | 18.3 | 265 | 6.8 | 48 | 1.50 | -61.0 | 1.94/-1.03 | 92/56 | 74/47/27 | -9 [-68; +44]; [-69; +47] | 57/67/76 | 45/54/65 | 1 |

## What the flight does to each life
- live: 191 / 163 / 130 / 105 % at 4 / 5 / 6 / 8 ms; drawdown stays 9.7 - 10.7 %.
- 1 s: behind live by 13, 18, 4, 3 points, no band away from zero; drawdown 7.3 - 9.0. At live's drawdown ahead at every flight: 227 / 184 / 150 / 143 against 191 / 163 / 130 / 105.
- At 4 ms the lead of 1 s at live's drawdown is x1.26 with the evening, x0.95 without it, x0.95 without 22 - 24 October (grid 0; `order-life.md`, without `stop-news`, x1.08). At 5, 6, 8 ms without the evening: -127, -25, +52 $ (the verifier's charge).
- **What stands on the lots:** fine step, 126 lots filled later than 1 s pay +0.13 R, the 290 kept +0.64 R, difference +0.51 [+0.21; +0.84]; without the evening +0.49. Off the fine step +0.21 [-0.03; +0.44] for 1 s, -0.04 [-0.30; +0.20] for 50 ms.
- The choice: 1 s is one of ten lives of H-530. As many lots taken out at random give as much at live's drawdown in 0.011 of draws, the best of ten in 0.11 (without the evening 0.35; every contract 0.35).
- 50 ms: behind by 34, 38, 30, 27 points; on every contract the 3-day band is below zero at 4, 5, 8 ms (coin-days is not). At live's drawdown 230 / 217 / 81 / 157: The -32.2 $ lot is a 349 $ short of 我踏马来了USDT, 13.10 15:20. Live is refused it because a BTWUSDT short of 180 $, filled at 62 ms, holds the deposit; the 50 ms life has no such lot. Without it the row is 542 $ at 37.8 $.
- Place, tip B: the short lives stand nearer to the end than live by 4 - 7 points of the last third on the fine step (3 - 4 on every contract), at 4 ms as at 8 ms. Tip A shows 10 - 11 at 50 ms: most of it is the measure. A fifth of the stick by B: 3 - 5 points.
- Last third less live, fine step, 4 ms: 1 s +5.3 [+1.9; +8.4] by tip A, +4.1 [+0.5; +7.9] by tip B; 50 ms +9.9 [+5.8; +14.0] and +5.5 [+1.4; +10.0]. On every contract tip B touches zero.
- The longer flight moves every row away from the end by tip A (live 77 -> 72, 50 ms 87 -> 83, 1 s 82 -> 78), by tip B by 1 - 2 points only.

## Not checked
- The smaller drawdown as one path's luck: no draws of the drawdown at these flights (H-530 did it for 1 s at 4 ms).
- Our real delay and our place in the exchange's queue: the model sends the order, the stop, the taking back and the refusal's news all after the same d.
- Days are seen; 12 rows, 8 of them new; no row is chosen.

Scripts: `tools/p42/tk1125/life-flight/` (`run.sh`, `read.sh`, `place.sh`, `gate.sh`); outputs: `kb/task/TK-1125/life-flight/`.
The walked lots were left in /dev/shm and are gone; grid 0 is kept in `/data/tk1125/life-flight-verify/`. Verifier 25.12, eight texts, in: `docs/research/reviews/tk1125-verifier-2026-12-25-life-flight.md`.
