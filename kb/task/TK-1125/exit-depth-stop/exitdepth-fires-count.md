# TK-1125 exit depth stop: fires of a depth stop on T1's carried legs, at the base close and after it (`alpha-wick exittape --depths`, descriptive, not registered, no money)

Depth = the adverse move from the average entry, % of the average entry price. «At the close» = the first carried print (the base close) is already that deep; «after the close» = a later print reaches it before the leg's floor fill (the only fires a stop can act on); «back» = the leg later fills at the floor, «not back» = open at the month end. Readable = at least 7 legs that fire after the close in the part-month.

## Unique carried legs, margin 0

| month | depth % | legs | at the close | after the close | after: back / not back | after: shorts / longs | per part: after the close | parts readable |
|---|---|---|---|---|---|---|---|---|
| A | 2 | 147 | 131 | 12 | 11 / 1 | 6 / 6 | n/a | n/a |
| A | 4 | 147 | 105 | 27 | 23 / 4 | 14 / 13 | n/a | n/a |
| A | 8 | 147 | 61 | 55 | 39 / 16 | 26 / 29 | n/a | n/a |
| A | 16 | 147 | 36 | 46 | 33 / 13 | 24 / 22 | n/a | n/a |
| A | 32 | 147 | 6 | 42 | 33 / 9 | 23 / 19 | n/a | n/a |
| A | 64 | 147 | 3 | 23 | 14 / 9 | 10 / 13 | n/a | n/a |
| A | 100 | 147 | 0 | 13 | 12 / 1 | 13 / 0 | n/a | n/a |
| B | 2 | 98 | 77 | 12 | 12 / 0 | 5 / 7 | n/a | n/a |
| B | 4 | 98 | 63 | 11 | 11 / 0 | 7 / 4 | n/a | n/a |
| B | 8 | 98 | 48 | 8 | 6 / 2 | 2 / 6 | n/a | n/a |
| B | 16 | 98 | 29 | 17 | 14 / 3 | 4 / 13 | n/a | n/a |
| B | 32 | 98 | 15 | 14 | 12 / 2 | 11 / 3 | n/a | n/a |
| B | 64 | 98 | 0 | 9 | 0 / 9 | 0 / 9 | n/a | n/a |
| B | 100 | 98 | 0 | 0 | 0 / 0 | 0 / 0 | n/a | n/a |

## Rows of the 8 parts (choices) of each month, margin 0

| month | depth % | legs | at the close | after the close | after: back / not back | after: shorts / longs | per part: after the close | parts readable |
|---|---|---|---|---|---|---|---|---|
| A | 2 | 245 | 215 | 22 | 20 / 2 | 11 / 11 | 1 – 5 | 0 of 8 |
| A | 4 | 245 | 164 | 49 | 42 / 7 | 26 / 23 | 1 – 12 | 4 of 8 |
| A | 8 | 245 | 87 | 98 | 74 / 24 | 50 / 48 | 8 – 19 | 8 of 8 |
| A | 16 | 245 | 45 | 73 | 55 / 18 | 40 / 33 | 7 – 12 | 8 of 8 |
| A | 32 | 245 | 10 | 59 | 48 / 11 | 33 / 26 | 5 – 11 | 7 of 8 |
| A | 64 | 245 | 6 | 25 | 15 / 10 | 11 / 14 | 2 – 5 | 0 of 8 |
| A | 100 | 245 | 0 | 17 | 14 / 3 | 17 / 0 | 1 – 3 | 0 of 8 |
| B | 2 | 176 | 129 | 22 | 22 / 0 | 10 / 12 | 1 – 5 | 0 of 8 |
| B | 4 | 176 | 103 | 21 | 21 / 0 | 14 / 7 | 0 – 4 | 0 of 8 |
| B | 8 | 176 | 73 | 13 | 10 / 3 | 4 / 9 | 0 – 4 | 0 of 8 |
| B | 16 | 176 | 45 | 24 | 20 / 4 | 9 / 15 | 1 – 5 | 0 of 8 |
| B | 32 | 176 | 24 | 24 | 21 / 3 | 20 / 4 | 2 – 5 | 0 of 8 |
| B | 64 | 176 | 0 | 16 | 0 / 16 | 0 / 16 | 2 – 2 | 0 of 8 |
| B | 100 | 176 | 0 | 0 | 0 / 0 | 0 / 0 | 0 – 0 | 0 of 8 |

## Choices with at least 7 legs that fire after the close in BOTH months

| margin | depth % | choices | readable in both months |
|---|---|---|---|
| 0 | 2 | 8 | 0 |
| 0 | 4 | 8 | 0 |
| 0 | 8 | 8 | 0 |
| 0 | 16 | 8 | 0 |
| 0 | 32 | 8 | 0 |
| 0 | 64 | 8 | 0 |
| 0 | 100 | 8 | 0 |
| 5 | 2 | 8 | 0 |
| 5 | 4 | 8 | 0 |
| 5 | 8 | 8 | 0 |
| 5 | 16 | 8 | 1 |
| 5 | 32 | 8 | 0 |
| 5 | 64 | 8 | 0 |
| 5 | 100 | 8 | 0 |
| 10 | 2 | 8 | 0 |
| 10 | 4 | 8 | 2 |
| 10 | 8 | 8 | 0 |
| 10 | 16 | 8 | 1 |
| 10 | 32 | 8 | 0 |
| 10 | 64 | 8 | 0 |
| 10 | 100 | 8 | 0 |

