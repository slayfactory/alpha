# H-592 blind: along at the send, no outcome read

Spot recorder: arrival less trade time over 321514 spot trades read, ms (1 % / 10 % / half / 90 % / 99 %): 1.47 / 1.88 / 2.62 ; 3.59 / 11.12 / 139.02.

## Moments with a mark

| moments | step | moments | coin has spot | coin has OKX | both | spot | okx | okx at 0 ms | both: third borders | spot: third borders | okx: third borders |
|---|---|---|---|---|---|---|---|---|---|---|---|
| third of the way | fine | 937 | 63 | 275 | 189 | 63 | 172 | 172 | 0.116 / 0.662 | 0.217 / 0.670 | 0.028 / 0.658 |
| third of the way | coarse | 1186 | 151 | 565 | 525 | 150 | 429 | 429 | 0.002 / 0.498 | 0.217 / 0.577 | 0.000 / 0.475 |
| live's moments | fine | 327 | 9 | 97 | 52 | 9 | 49 | 49 | 0.585 / 0.724 | 0.324 / 0.793 | 0.602 / 0.724 |
| live's moments | coarse | 406 | 23 | 215 | 168 | 22 | 154 | 154 | 0.090 / 0.700 | 0.403 / 0.664 | 0.021 / 0.712 |

## along, and what it moves with

| moments | mark | along: 10 % / half / 90 % | of 100 at 0 or against | rank correlation with way | step | day $ | age of the last quote at the send, ms: half / 90 % / 99 % |
|---|---|---|---|---|---|---|---|
| third of the way | both | -0.00 / 0.21 / 0.76 | 27 | 0.10 | -0.25 | 0.03 | 7.83 / 5067.36 / 58490.02 |
| third of the way | spot | 0.01 / 0.41 / 0.75 | 8 | -0.09 | -0.03 | 0.26 | 0.80 / 22.26 / 6026.56 |
| third of the way | okx | -0.00 / 0.12 / 0.76 | 33 | 0.14 | -0.25 | 0.10 | 10.46 / 6846.62 / 63227.18 |
| live's moments | both | -0.00 / 0.63 / 0.84 | 21 | 0.34 | -0.39 | 0.24 | 8.17 / 6146.95 / 50045.43 |
| live's moments | spot | 0.08 / 0.62 / 0.79 | 0 | 0.30 | -0.16 | 0.53 | 0.68 / 62.56 / 226.42 |
| live's moments | okx | -0.00 / 0.65 / 0.84 | 23 | 0.37 | -0.38 | 0.22 | 8.64 / 8197.15 / 50045.43 |

Spot against OKX where both have a mark (114 moments): rank correlation 0.40.

## Power (model)

The smallest high / rest that 80 % of draws would show at 5 %; the rest's share 0.45 on A (would fill taken as half the moments with a mark) and 0.16 on B; clustering x 1 / x 1.5.

| moments | mark | with a mark | A: detectable | B: detectable |
|---|---|---|---|---|
| third of the way | both | 714 | 1.35 / 1.42 | 1.58 / 1.72 |
| third of the way | spot | 213 | 1.60 / 1.71 | 2.13 / 2.41 |
| third of the way | okx | 601 | 1.38 / 1.46 | 1.64 / 1.79 |
| live's moments | both | 220 | 1.59 / 1.70 | 2.11 / 2.38 |
| live's moments | spot | 31 | 2.13 / 2.21 | 3.98 / 4.48 |
| live's moments | okx | 203 | 1.61 / 1.72 | 2.16 / 2.44 |
