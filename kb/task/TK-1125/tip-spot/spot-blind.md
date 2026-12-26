# H-592 blind: along at the send, no outcome read

Spot recorder: arrival less trade time over 321514 spot trades read, ms (1 % / 10 % / half / 90 % / 99 %): 1.47 / 1.88 / 2.62 ; 3.59 / 11.12 / 139.02.

## Moments with a mark

| moments | step | moments | coin has spot | coin has OKX | both | spot | okx | okx at 0 ms | both: third borders | spot: third borders | okx: third borders |
|---|---|---|---|---|---|---|---|---|---|---|---|
| third of the way | fine | 937 | 63 | 275 | 189 | 56 | 170 | 170 | 0.128 / 0.662 | 0.283 / 0.678 | 0.032 / 0.662 |
| third of the way | coarse | 1186 | 151 | 565 | 406 | 150 | 310 | 310 | 0.158 / 0.639 | 0.217 / 0.577 | 0.099 / 0.655 |
| live's moments | fine | 327 | 9 | 97 | 52 | 8 | 49 | 49 | 0.585 / 0.724 | 0.324 / 0.793 | 0.602 / 0.724 |
| live's moments | coarse | 406 | 23 | 215 | 128 | 22 | 114 | 114 | 0.606 / 0.729 | 0.403 / 0.664 | 0.630 / 0.753 |

## along, and what it moves with

| moments | mark | along: 10 % / half / 90 % | of 100 at 0 or against | rank correlation with way | step | day $ | age of the last quote at the send, ms: half / 90 % / 99 % |
|---|---|---|---|---|---|---|---|
| third of the way | both | -0.00 / 0.38 / 0.77 | 15 | 0.15 | 0.04 | 0.08 | 5.96 / 44.59 / 3869.66 |
| third of the way | spot | 0.01 / 0.43 / 0.75 | 8 | -0.08 | -0.07 | 0.32 | 0.79 / 22.00 / 6026.56 |
| third of the way | okx | -0.01 / 0.32 / 0.78 | 18 | 0.21 | 0.08 | 0.07 | 8.52 / 68.24 / 2354.13 |
| live's moments | both | 0.03 / 0.68 / 0.85 | 7 | 0.46 | -0.03 | 0.19 | 6.45 / 48.99 / 889.85 |
| live's moments | spot | 0.08 / 0.62 / 0.83 | 0 | 0.32 | -0.21 | 0.60 | 0.68 / 62.56 / 226.42 |
| live's moments | okx | 0.01 / 0.69 / 0.85 | 8 | 0.49 | 0.03 | 0.07 | 6.82 / 40.38 / 889.85 |

Spot against OKX where both have a mark (104 moments): rank correlation 0.43.

## Power (model)

The smallest high / rest that 80 % of draws would show at 5 %; the rest's share 0.45 on A (would fill taken as half the moments with a mark) and 0.16 on B; clustering x 1 / x 1.5.

| moments | mark | with a mark | A: detectable | B: detectable |
|---|---|---|---|---|
| third of the way | both | 595 | 1.38 / 1.46 | 1.64 / 1.80 |
| third of the way | spot | 206 | 1.61 / 1.72 | 2.15 / 2.43 |
| third of the way | okx | 480 | 1.42 / 1.50 | 1.72 / 1.90 |
| live's moments | both | 180 | 1.64 / 1.76 | 2.24 / 2.54 |
| live's moments | spot | 30 | 2.13 / 2.22 | 4.02 / 4.51 |
| live's moments | okx | 163 | 1.67 / 1.78 | 2.30 / 2.63 |
