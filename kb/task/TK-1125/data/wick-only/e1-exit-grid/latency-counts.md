# Latency 4 / 3 / 2 ms (the owner: «задержку я сказал титровать до 2 мс»): coins above / equal / below 4 ms and the fills that change

The same pass at lat 3 and 2 (entries AND exits; the second grid, the order delay of every limit and market order). Counts of coins with a base fill at 4 ms.

| exit | latency | coins net $ above 4 ms | equal | below | dd lower | dd higher | worst better | worst worse | fills at 4 ms | fills at this latency | fills only at 4 ms | fills only at this latency |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| base | 3 ms vs 4 ms | 3 | 51 | 2 | 1 | 0 | 0 | 0 | 1998 | 1996 | 7 | 5 |
| base | 2 ms vs 4 ms | 4 | 48 | 4 | 1 | 1 | 0 | 0 | 1998 | 1995 | 9 | 6 |
| stop4d | 3 ms vs 4 ms | 7 | 44 | 5 | 2 | 1 | 3 | 3 | 1998 | 1996 | 7 | 5 |
| stop4d | 2 ms vs 4 ms | 8 | 41 | 7 | 6 | 2 | 3 | 3 | 1998 | 1995 | 9 | 6 |
| cut2d | 3 ms vs 4 ms | 8 | 43 | 5 | 5 | 1 | 6 | 3 | 1998 | 1996 | 7 | 5 |
| cut2d | 2 ms vs 4 ms | 14 | 37 | 5 | 9 | 2 | 9 | 3 | 1998 | 1995 | 9 | 6 |
