# Live's orders on the days (a grid = sum of four / 4)

| days | rule | part | orders | filled | stopped <= 0.1 s | stopped <= 1 s | of 100 filled, stopped <= 1 s | of 100 filled, in flight | R |
|---|---|---|---|---|---|---|---|---|---|
| four days | the rule (`both`) (0.244) | all | 152.0 | 54.0 | 5.0 | 9.0 | 17 | 19 | +42.6 |
| four days | the rule (`both`) (0.244) | kept | 117.0 | 42.0 | 4.0 | 7.0 | 17 | 17 | +41.5 |
| four days | the rule (`both`) (0.244) | left out | 33.0 | 11.0 | 1.0 | 1.0 | 9 | 18 | +2.1 |
| four days | the rule (`both`) (0.244) | no mark | 2.0 | 1.0 | 0.0 | 1.0 | 100 | 100 | -1.1 |
| four days | `both` < 2 % border (0.366) | all | 152.0 | 54.0 | 5.0 | 9.0 | 17 | 19 | +42.6 |
| four days | `both` < 2 % border (0.366) | kept | 106.0 | 39.0 | 4.0 | 7.0 | 18 | 18 | +37.2 |
| four days | `both` < 2 % border (0.366) | left out | 44.0 | 14.0 | 1.0 | 1.0 | 7 | 14 | +6.4 |
| four days | `both` < 2 % border (0.366) | no mark | 2.0 | 1.0 | 0.0 | 1.0 | 100 | 100 | -1.1 |
| four days | same, 4 ms older (0.244) | all | 152.0 | 54.0 | 5.0 | 9.0 | 17 | 19 | +42.6 |
| four days | same, 4 ms older (0.244) | kept | 71.0 | 25.0 | 0.0 | 0.0 | 0 | 12 | +27.2 |
| four days | same, 4 ms older (0.244) | left out | 79.0 | 28.0 | 5.0 | 8.0 | 29 | 21 | +16.5 |
| four days | same, 4 ms older (0.244) | no mark | 2.0 | 1.0 | 0.0 | 1.0 | 100 | 100 | -1.1 |
| four days | same, Tokyo's clock (Tardis days) (0.244) | all | 152.0 | 54.0 | 5.0 | 9.0 | 17 | 19 | +42.6 |
| four days | same, Tokyo's clock (Tardis days) (0.244) | kept | 89.2 | 36.0 | 5.0 | 6.0 | 17 | 17 | +27.1 |
| four days | same, Tokyo's clock (Tardis days) (0.244) | left out | 15.0 | 7.0 | 0.0 | 0.0 | 0 | 0 | +10.5 |
| four days | same, Tokyo's clock (Tardis days) (0.244) | no mark | 47.8 | 11.0 | 0.0 | 3.0 | 27 | 36 | +5.0 |
| 9 Dec | the rule (`both`) (0.244) | all | 29.0 | 9.2 | 0.2 | 1.2 | 14 | 46 | -6.0 |
| 9 Dec | the rule (`both`) (0.244) | kept | 18.0 | 6.0 | 0.0 | 0.0 | 0 | 33 | -4.2 |
| 9 Dec | the rule (`both`) (0.244) | left out | 4.0 | 1.2 | 0.2 | 1.2 | 100 | 100 | -1.8 |
| 9 Dec | the rule (`both`) (0.244) | no mark | 7.0 | 2.0 | 0.0 | 0.0 | 0 | 50 | +0.0 |
| 9 Dec | `both` < 2 % border (0.366) | all | 29.0 | 9.2 | 0.2 | 1.2 | 14 | 46 | -6.0 |
| 9 Dec | `both` < 2 % border (0.366) | kept | 16.0 | 5.0 | 0.0 | 0.0 | 0 | 40 | -3.2 |
| 9 Dec | `both` < 2 % border (0.366) | left out | 6.0 | 2.2 | 0.2 | 1.2 | 56 | 56 | -2.8 |
| 9 Dec | `both` < 2 % border (0.366) | no mark | 7.0 | 2.0 | 0.0 | 0.0 | 0 | 50 | +0.0 |
| 9 Dec | same, 4 ms older (0.244) | all | 29.0 | 9.2 | 0.2 | 1.2 | 14 | 46 | -6.0 |
| 9 Dec | same, 4 ms older (0.244) | kept | 11.0 | 3.0 | 0.0 | 0.0 | 0 | 33 | -1.4 |
| 9 Dec | same, 4 ms older (0.244) | left out | 11.0 | 4.2 | 0.2 | 1.2 | 29 | 53 | -4.6 |
| 9 Dec | same, 4 ms older (0.244) | no mark | 7.0 | 2.0 | 0.0 | 0.0 | 0 | 50 | +0.0 |
| 9 Dec | same, Tokyo's clock (Tardis days) (0.244) | all | 29.0 | 9.2 | 0.2 | 1.2 | 14 | 46 | -6.0 |
| 9 Dec | same, Tokyo's clock (Tardis days) (0.244) | no mark | 29.0 | 9.2 | 0.2 | 1.2 | 14 | 46 | -6.0 |
| all five | the rule (`both`) (0.244) | all | 181.0 | 63.2 | 5.2 | 10.2 | 16 | 23 | +36.6 |
| all five | the rule (`both`) (0.244) | kept | 135.0 | 48.0 | 4.0 | 7.0 | 15 | 19 | +37.3 |
| all five | the rule (`both`) (0.244) | left out | 37.0 | 12.2 | 1.2 | 2.2 | 18 | 27 | +0.3 |
| all five | the rule (`both`) (0.244) | no mark | 9.0 | 3.0 | 0.0 | 1.0 | 33 | 67 | -1.0 |
| all five | `both` < 2 % border (0.366) | all | 181.0 | 63.2 | 5.2 | 10.2 | 16 | 23 | +36.6 |
| all five | `both` < 2 % border (0.366) | kept | 122.0 | 44.0 | 4.0 | 7.0 | 16 | 20 | +34.0 |
| all five | `both` < 2 % border (0.366) | left out | 50.0 | 16.2 | 1.2 | 2.2 | 14 | 20 | +3.6 |
| all five | `both` < 2 % border (0.366) | no mark | 9.0 | 3.0 | 0.0 | 1.0 | 33 | 67 | -1.0 |
| all five | same, 4 ms older (0.244) | all | 181.0 | 63.2 | 5.2 | 10.2 | 16 | 23 | +36.6 |
| all five | same, 4 ms older (0.244) | kept | 82.0 | 28.0 | 0.0 | 0.0 | 0 | 14 | +25.7 |
| all five | same, 4 ms older (0.244) | left out | 90.0 | 32.2 | 5.2 | 9.2 | 29 | 26 | +11.9 |
| all five | same, 4 ms older (0.244) | no mark | 9.0 | 3.0 | 0.0 | 1.0 | 33 | 67 | -1.0 |
| all five | same, Tokyo's clock (Tardis days) (0.244) | all | 181.0 | 63.2 | 5.2 | 10.2 | 16 | 23 | +36.6 |
| all five | same, Tokyo's clock (Tardis days) (0.244) | kept | 89.2 | 36.0 | 5.0 | 6.0 | 17 | 17 | +27.1 |
| all five | same, Tokyo's clock (Tardis days) (0.244) | left out | 15.0 | 7.0 | 0.0 | 0.0 | 0 | 0 | +10.5 |
| all five | same, Tokyo's clock (Tardis days) (0.244) | no mark | 76.8 | 20.2 | 0.2 | 4.2 | 21 | 41 | -1.0 |

## Fills later than 8 ms after the send: 149 lots over four grids (49 in flight, 13 stopped within 1 s)

AUC of the mark (low = still flying): the chance a flying / dead lot has the LOWER mark than another; 50 = tells nothing.

| mark | when | tells flight | tells a stop within 1 s |
|---|---|---|---|
| `both` | at the send | 55 | 74 |
| `both` | 8 ms before the fill | 73 | 74 |
| middle back / way | at the send | 51 | 48 |
| middle back / way | 8 ms before the fill | 73 | 74 |
| eaten best back / way | at the send | 53 | 47 |
| eaten best back / way | 8 ms before the fill | 65 | 49 |
| air (high = flying) | at the send | 58 | 54 |
| air (high = flying) | 8 ms before the fill | 50 | 62 |

## Filled lots by `both` 4 ms older and the age of the extreme at the send (four grids, lots; 9 Dec included)

| `both` 4 ms older | extreme | lots | stopped <= 1 s | in flight | R |
|---|---|---|---|---|---|
| under the border | <= 4 ms old | 124 | 32 | 28 | +44.0 |
| under the border | older | 5 | 5 | 5 | +3.5 |
| at or over | <= 4 ms old | 60 | 0 | 4 | +76.0 |
| at or over | older | 52 | 0 | 12 | +26.9 |

## Filled lots: the same border on quotes and on prints, both 4 ms older (four grids, five days)

| mark | side | lots | stopped <= 1 s | coin-moments among the stopped | in flight | R |
|---|---|---|---|---|---|---|
| quotes (`both` 4 ms older) | left out | 129 | 37 | 10 | 33 | +47.5 |
| quotes (`both` 4 ms older) | kept | 112 | 0 | 0 | 16 | +102.9 |
| prints alone | left out | 125 | 29 | 8 | 29 | +66.0 |
| prints alone | kept | 116 | 8 | 2 | 20 | +93.6 |

Lots stopped within 1 s: 41 over four grids, from 11 different coin-moments (10 s apart).
