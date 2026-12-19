# TK-1125 exit depth stop: the descriptive count (`alpha-wick exitdepth`, no money)

Depth = the worst adverse move from the average entry, % of the average entry price (= % of the position's notional lost on the mark, fees excluded). «back» = the carried leg later fills at the floor / the base position closes at `$` >= 0; «not back» = open at the month end / closed below 0.

## Carried legs, unique positions, margin 0

| month | depth % | positions | touched | share % | back / not back | shorts / longs | per part: size | per part: touched | parts readable |
|---|---|---|---|---|---|---|---|---|---|
| A | 2 | 147 | 143 | 97.3 | 114 / 29 | 64 / 79 | n/a | n/a | n/a |
| A | 4 | 147 | 132 | 89.8 | 103 / 29 | 58 / 74 | n/a | n/a | n/a |
| A | 8 | 147 | 116 | 78.9 | 87 / 29 | 51 / 65 | n/a | n/a | n/a |
| A | 16 | 147 | 82 | 55.8 | 59 / 23 | 36 / 46 | n/a | n/a | n/a |
| A | 32 | 147 | 48 | 32.7 | 36 / 12 | 26 / 22 | n/a | n/a | n/a |
| A | 64 | 147 | 26 | 17.7 | 16 / 10 | 13 / 13 | n/a | n/a | n/a |
| A | 100 | 147 | 13 | 8.8 | 12 / 1 | 13 / 0 | n/a | n/a | n/a |
| B | 2 | 98 | 89 | 90.8 | 70 / 19 | 34 / 55 | n/a | n/a | n/a |
| B | 4 | 98 | 74 | 75.5 | 55 / 19 | 29 / 45 | n/a | n/a | n/a |
| B | 8 | 98 | 56 | 57.1 | 37 / 19 | 17 / 39 | n/a | n/a | n/a |
| B | 16 | 98 | 46 | 46.9 | 28 / 18 | 12 / 34 | n/a | n/a | n/a |
| B | 32 | 98 | 29 | 29.6 | 13 / 16 | 12 / 17 | n/a | n/a | n/a |
| B | 64 | 98 | 9 | 9.2 | 0 / 9 | 0 / 9 | n/a | n/a | n/a |
| B | 100 | 98 | 0 | 0.0 | 0 / 0 | 0 / 0 | n/a | n/a | n/a |

## Carried legs, rows of the 8 parts (choices) of each month, margin 0 (a position repeats across the parts that share it; the part columns are over the 8 parts; «readable» = at least 7 touched legs in the part-month)

| month | depth % | positions | touched | share % | back / not back | shorts / longs | per part: size | per part: touched | parts readable |
|---|---|---|---|---|---|---|---|---|---|
| A | 2 | 245 | 237 | 96.7 | 196 / 41 | 114 / 123 | 24 – 42 | 23 – 41 | 8 of 8 |
| A | 4 | 245 | 213 | 86.9 | 172 / 41 | 100 / 113 | 24 – 42 | 20 – 38 | 8 of 8 |
| A | 8 | 245 | 185 | 75.5 | 144 / 41 | 86 / 99 | 24 – 42 | 17 – 33 | 8 of 8 |
| A | 16 | 245 | 118 | 48.2 | 87 / 31 | 56 / 62 | 24 – 42 | 11 – 21 | 8 of 8 |
| A | 32 | 245 | 69 | 28.2 | 52 / 17 | 39 / 30 | 24 – 42 | 7 – 12 | 8 of 8 |
| A | 64 | 245 | 31 | 12.7 | 18 / 13 | 17 / 14 | 24 – 42 | 2 – 6 | 0 of 8 |
| A | 100 | 245 | 17 | 6.9 | 14 / 3 | 17 / 0 | 24 – 42 | 1 – 3 | 0 of 8 |
| B | 2 | 176 | 151 | 85.8 | 122 / 29 | 62 / 89 | 16 – 27 | 13 – 23 | 8 of 8 |
| B | 4 | 176 | 124 | 70.5 | 95 / 29 | 54 / 70 | 16 – 27 | 10 – 19 | 8 of 8 |
| B | 8 | 176 | 86 | 48.9 | 57 / 29 | 30 / 56 | 16 – 27 | 7 – 14 | 8 of 8 |
| B | 16 | 176 | 69 | 39.2 | 41 / 28 | 21 / 48 | 16 – 27 | 6 – 12 | 7 of 8 |
| B | 32 | 176 | 48 | 27.3 | 22 / 26 | 21 / 27 | 16 – 27 | 4 – 9 | 2 of 8 |
| B | 64 | 176 | 16 | 9.1 | 0 / 16 | 0 / 16 | 16 – 27 | 2 – 2 | 0 of 8 |
| B | 100 | 176 | 0 | 0.0 | 0 / 0 | 0 / 0 | 16 – 27 | 0 – 0 | 0 of 8 |

## Carried legs, unique positions, margin 5

| month | depth % | positions | touched | share % | back / not back | shorts / longs | per part: size | per part: touched | parts readable |
|---|---|---|---|---|---|---|---|---|---|
| A | 2 | 153 | 146 | 95.4 | 117 / 29 | 67 / 79 | n/a | n/a | n/a |
| A | 4 | 153 | 135 | 88.2 | 106 / 29 | 61 / 74 | n/a | n/a | n/a |
| A | 8 | 153 | 120 | 78.4 | 91 / 29 | 55 / 65 | n/a | n/a | n/a |
| A | 16 | 153 | 84 | 54.9 | 61 / 23 | 38 / 46 | n/a | n/a | n/a |
| A | 32 | 153 | 49 | 32.0 | 37 / 12 | 27 / 22 | n/a | n/a | n/a |
| A | 64 | 153 | 26 | 17.0 | 16 / 10 | 13 / 13 | n/a | n/a | n/a |
| A | 100 | 153 | 13 | 8.5 | 12 / 1 | 13 / 0 | n/a | n/a | n/a |
| B | 2 | 103 | 94 | 91.3 | 74 / 20 | 38 / 56 | n/a | n/a | n/a |
| B | 4 | 103 | 78 | 75.7 | 58 / 20 | 32 / 46 | n/a | n/a | n/a |
| B | 8 | 103 | 58 | 56.3 | 38 / 20 | 19 / 39 | n/a | n/a | n/a |
| B | 16 | 103 | 47 | 45.6 | 28 / 19 | 13 / 34 | n/a | n/a | n/a |
| B | 32 | 103 | 29 | 28.2 | 13 / 16 | 13 / 16 | n/a | n/a | n/a |
| B | 64 | 103 | 9 | 8.7 | 0 / 9 | 0 / 9 | n/a | n/a | n/a |
| B | 100 | 103 | 0 | 0.0 | 0 / 0 | 0 / 0 | n/a | n/a | n/a |

## Carried legs, unique positions, margin 10

| month | depth % | positions | touched | share % | back / not back | shorts / longs | per part: size | per part: touched | parts readable |
|---|---|---|---|---|---|---|---|---|---|
| A | 2 | 160 | 153 | 95.6 | 123 / 30 | 72 / 81 | n/a | n/a | n/a |
| A | 4 | 160 | 138 | 86.2 | 108 / 30 | 64 / 74 | n/a | n/a | n/a |
| A | 8 | 160 | 123 | 76.9 | 93 / 30 | 58 / 65 | n/a | n/a | n/a |
| A | 16 | 160 | 87 | 54.4 | 64 / 23 | 41 / 46 | n/a | n/a | n/a |
| A | 32 | 160 | 51 | 31.9 | 39 / 12 | 29 / 22 | n/a | n/a | n/a |
| A | 64 | 160 | 27 | 16.9 | 17 / 10 | 14 / 13 | n/a | n/a | n/a |
| A | 100 | 160 | 14 | 8.8 | 13 / 1 | 14 / 0 | n/a | n/a | n/a |
| B | 2 | 107 | 99 | 92.5 | 79 / 20 | 41 / 58 | n/a | n/a | n/a |
| B | 4 | 107 | 82 | 76.6 | 62 / 20 | 35 / 47 | n/a | n/a | n/a |
| B | 8 | 107 | 59 | 55.1 | 39 / 20 | 19 / 40 | n/a | n/a | n/a |
| B | 16 | 107 | 48 | 44.9 | 29 / 19 | 13 / 35 | n/a | n/a | n/a |
| B | 32 | 107 | 30 | 28.0 | 14 / 16 | 13 / 17 | n/a | n/a | n/a |
| B | 64 | 107 | 9 | 8.4 | 0 / 9 | 0 / 9 | n/a | n/a | n/a |
| B | 100 | 107 | 0 | 0.0 | 0 / 0 | 0 / 0 | n/a | n/a | n/a |

## Base positions of the stored part `r0-ph0` (a stop on ALL positions; worst price against the final average entry, approximate)

| month | depth % | positions | touched | share % | back / not back | shorts / longs | per part: size | per part: touched | parts readable |
|---|---|---|---|---|---|---|---|---|---|
| A | 2 | 759 | 179 | 23.6 | 80 / 99 | 90 / 89 | n/a | n/a | n/a |
| A | 4 | 759 | 80 | 10.5 | 25 / 55 | 43 / 37 | n/a | n/a | n/a |
| A | 8 | 759 | 31 | 4.1 | 8 / 23 | 15 / 16 | n/a | n/a | n/a |
| A | 16 | 759 | 4 | 0.5 | 0 / 4 | 3 / 1 | n/a | n/a | n/a |
| A | 32 | 759 | 1 | 0.1 | 0 / 1 | 1 / 0 | n/a | n/a | n/a |
| A | 64 | 759 | 0 | 0.0 | 0 / 0 | 0 / 0 | n/a | n/a | n/a |
| A | 100 | 759 | 0 | 0.0 | 0 / 0 | 0 / 0 | n/a | n/a | n/a |
| B | 2 | 633 | 120 | 19.0 | 39 / 81 | 69 / 51 | n/a | n/a | n/a |
| B | 4 | 633 | 69 | 10.9 | 19 / 50 | 39 / 30 | n/a | n/a | n/a |
| B | 8 | 633 | 27 | 4.3 | 5 / 22 | 14 / 13 | n/a | n/a | n/a |
| B | 16 | 633 | 7 | 1.1 | 2 / 5 | 2 / 5 | n/a | n/a | n/a |
| B | 32 | 633 | 0 | 0.0 | 0 / 0 | 0 / 0 | n/a | n/a | n/a |
| B | 64 | 633 | 0 | 0.0 | 0 / 0 | 0 / 0 | n/a | n/a | n/a |
| B | 100 | 633 | 0 | 0.0 | 0 / 0 | 0 / 0 | n/a | n/a | n/a |

## Choices readable in BOTH months (carried legs, rows of the parts; readable = at least 7 touched legs in the part-month)

| margin | depth % | choices | readable in both months |
|---|---|---|---|
| 0 | 2 | 8 | 8 |
| 0 | 4 | 8 | 8 |
| 0 | 8 | 8 | 8 |
| 0 | 16 | 8 | 7 |
| 0 | 32 | 8 | 2 |
| 0 | 64 | 8 | 0 |
| 0 | 100 | 8 | 0 |
| 5 | 2 | 8 | 8 |
| 5 | 4 | 8 | 8 |
| 5 | 8 | 8 | 8 |
| 5 | 16 | 8 | 7 |
| 5 | 32 | 8 | 3 |
| 5 | 64 | 8 | 0 |
| 5 | 100 | 8 | 0 |
| 10 | 2 | 8 | 8 |
| 10 | 4 | 8 | 8 |
| 10 | 8 | 8 | 8 |
| 10 | 16 | 8 | 7 |
| 10 | 32 | 8 | 3 |
| 10 | 64 | 8 | 0 |
| 10 | 100 | 8 | 0 |

