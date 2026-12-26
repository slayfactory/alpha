# Live's orders on the days (a grid = sum of four / 4)

| days | rule | part | orders | filled | stopped <= 0.1 s | stopped <= 1 s | of 100 filled, stopped <= 1 s | of 100 filled, in flight | R |
|---|---|---|---|---|---|---|---|---|---|
| 2-10 Nov | the rule (`both`) (0.244) | all | 295.8 | 105.0 | 22.5 | 33.5 | 32 | 37 | +30.6 |
| 2-10 Nov | the rule (`both`) (0.244) | kept | 260.8 | 91.0 | 20.5 | 29.5 | 32 | 39 | +21.4 |
| 2-10 Nov | the rule (`both`) (0.244) | left out | 35.0 | 14.0 | 2.0 | 4.0 | 29 | 21 | +9.2 |
| 2-10 Nov | `both` < 2 % border (0.366) | all | 295.8 | 105.0 | 22.5 | 33.5 | 32 | 37 | +30.6 |
| 2-10 Nov | `both` < 2 % border (0.366) | kept | 239.8 | 81.0 | 17.5 | 25.5 | 31 | 39 | +21.0 |
| 2-10 Nov | `both` < 2 % border (0.366) | left out | 56.0 | 24.0 | 5.0 | 8.0 | 33 | 29 | +9.6 |
| 2-10 Nov | same, 4 ms older (0.244) | all | 295.8 | 105.0 | 22.5 | 33.5 | 32 | 37 | +30.6 |
| 2-10 Nov | same, 4 ms older (0.244) | kept | 138.8 | 45.0 | 8.5 | 14.5 | 32 | 34 | +15.1 |
| 2-10 Nov | same, 4 ms older (0.244) | left out | 157.0 | 60.0 | 14.0 | 19.0 | 32 | 38 | +15.4 |
| 2-10 Nov | same, Tokyo's clock (Tardis days) (0.244) | all | 295.8 | 105.0 | 22.5 | 33.5 | 32 | 37 | +30.6 |
| 2-10 Nov | same, Tokyo's clock (Tardis days) (0.244) | kept | 246.8 | 81.0 | 17.5 | 27.5 | 34 | 43 | +13.4 |
| 2-10 Nov | same, Tokyo's clock (Tardis days) (0.244) | left out | 49.0 | 24.0 | 5.0 | 6.0 | 25 | 17 | +17.2 |

## Fills later than 8 ms after the send: 276 lots over four grids (126 in flight, 82 stopped within 1 s)

AUC of the mark (low = still flying): the chance a flying / dead lot has the LOWER mark than another; 50 = tells nothing.

| mark | when | tells flight | tells a stop within 1 s |
|---|---|---|---|
| `both` | at the send | 54 | 49 |
| `both` | 8 ms before the fill | 61 | 50 |
| middle back / way | at the send | 48 | 51 |
| middle back / way | 8 ms before the fill | 57 | 49 |
| eaten best back / way | at the send | 48 | 46 |
| eaten best back / way | 8 ms before the fill | 55 | 48 |
| air (high = flying) | at the send | 50 | 50 |
| air (high = flying) | 8 ms before the fill | 48 | 43 |

## Filled lots by `both` 4 ms older and the age of the extreme at the send (four grids, lots; 9 Dec included)

| `both` 4 ms older | extreme | lots | stopped <= 1 s | in flight | R |
|---|---|---|---|---|---|
| under the border | <= 4 ms old | 240 | 76 | 92 | +61.8 |
| under the border | older | 0 | 0 | 0 | -0.0 |
| at or over | <= 4 ms old | 92 | 28 | 20 | +63.1 |
| at or over | older | 88 | 30 | 42 | -2.6 |

## Filled lots: the same border on quotes and on prints, both 4 ms older (four grids, five days)

| mark | side | lots | stopped <= 1 s | coin-moments among the stopped | in flight | R |
|---|---|---|---|---|---|---|
| quotes (`both` 4 ms older) | left out | 240 | 76 | 19 | 92 | +61.8 |
| quotes (`both` 4 ms older) | kept | 180 | 58 | 15 | 62 | +60.5 |
| prints alone | left out | 240 | 68 | 17 | 76 | +61.7 |
| prints alone | kept | 176 | 62 | 16 | 74 | +65.8 |

Lots stopped within 1 s: 134 over four grids, from 34 different coin-moments (10 s apart).
