
limit with OKX's band (the cell)

| group | n | no book | median $ | 25 % | 75 % | 90 % | >= 100 $ | >= 500 $ |
|---|---|---|---|---|---|---|---|---|
| all | 188 | 0 | 0 | 0 | 1859 | 28973 | 73 | 63 |
| fills | 130 | 0 | 5 | 0 | 2646 | 24619 | 58 | 48 |
| inside the band | 43 | 0 | 291 | 0 | 5636 | 31009 | 23 | 21 |
| fills inside the band | 22 | 0 | 1654 | 239 | 9594 | 31035 | 17 | 15 |
| fills the cell's limit takes | 60 | 0 | 1612 | 121 | 19253 | 39821 | 46 | 41 |
| the same without BTWUSDT | 27 | 0 | 1774 | 44 | 22199 | 61663 | 17 | 16 |
| without BTWUSDT | 110 | 0 | 0 | 0 | 1774 | 28981 | 35 | 30 |
| fills without BTWUSDT | 67 | 0 | 0 | 0 | 733 | 17343 | 22 | 17 |
| 2 Oct | 23 | 0 | 1173 | 0 | 28981 | 42212 | 13 | 12 |
| 2 Oct fills | 13 | 0 | 55 | 0 | 17343 | 61663 | 6 | 5 |
| 10 Oct | 40 | 0 | 0 | 0 | 0 | 29251 | 9 | 8 |
| 10 Oct fills | 27 | 0 | 0 | 0 | 0 | 1774 | 6 | 5 |
| 18 Oct | 13 | 0 | 0 | 0 | 0 | 2410 | 3 | 2 |
| 18 Oct fills | 5 | 0 | 323 | 0 | 2410 | 13499 | 3 | 2 |
| 26 Oct | 112 | 0 | 0 | 0 | 1859 | 21821 | 48 | 41 |
| 26 Oct fills | 85 | 0 | 121 | 0 | 5121 | 24619 | 43 | 36 |

limit without the band

| group | n | no book | median $ | 25 % | 75 % | 90 % | >= 100 $ | >= 500 $ |
|---|---|---|---|---|---|---|---|---|
| all | 188 | 0 | 2093 | 27 | 20248 | 39821 | 137 | 119 |
| fills | 130 | 0 | 5255 | 572 | 22569 | 39821 | 116 | 100 |
| inside the band | 43 | 0 | 291 | 0 | 5636 | 31009 | 23 | 21 |
| fills inside the band | 22 | 0 | 1654 | 239 | 9594 | 31035 | 17 | 15 |
| fills the cell's limit takes | 60 | 0 | 9276 | 1449 | 29455 | 49818 | 55 | 48 |
| the same without BTWUSDT | 27 | 0 | 10286 | 4515 | 41596 | 77073 | 24 | 23 |
| without BTWUSDT | 110 | 0 | 2024 | 0 | 16477 | 41464 | 77 | 70 |
| fills without BTWUSDT | 67 | 0 | 4515 | 1078 | 18466 | 41596 | 60 | 54 |
| 2 Oct | 23 | 0 | 31715 | 1636 | 43662 | 49818 | 19 | 17 |
| 2 Oct fills | 13 | 0 | 4907 | 170 | 37214 | 77073 | 11 | 9 |
| 10 Oct | 40 | 0 | 3806 | 116 | 24927 | 34599 | 30 | 27 |
| 10 Oct fills | 27 | 0 | 6682 | 2689 | 30656 | 41596 | 26 | 23 |
| 18 Oct | 13 | 0 | 0 | 0 | 2519 | 10009 | 5 | 5 |
| 18 Oct fills | 5 | 0 | 2777 | 2519 | 10009 | 18466 | 5 | 5 |
| 26 Oct | 112 | 0 | 1859 | 46 | 12883 | 31120 | 83 | 70 |
| 26 Oct fills | 85 | 0 | 4071 | 496 | 20248 | 32581 | 74 | 63 |

| state | group | n with book | median $ cell | median $ no band | >= 100 $ cell | >= 500 $ cell |
|---|---|---|---|---|---|---|
| arrival | all | 188 | 0 | 2093 | 73 | 63 |
| arrival | fills | 130 | 5 | 5255 | 58 | 48 |
| + 5 ms | all | 188 | 0 | 2093 | 71 | 61 |
| + 5 ms | fills | 130 | 1 | 4140 | 56 | 46 |
| + 20 ms | all | 188 | 0 | 1621 | 68 | 57 |
| + 20 ms | fills | 130 | 0 | 3216 | 55 | 44 |
| + 150 ms | all | 188 | 0 | 1402 | 58 | 50 |
| + 150 ms | fills | 130 | 0 | 3169 | 47 | 39 |
| first after | all | 188 | 0 | 1389 | 58 | 49 |
| first after | fills | 130 | 0 | 3205 | 47 | 38 |

all: age of the state ms 25/50/75/90/max 22/53/76/89/383; next state after, ms 50/90 53/92; best quote to Binance % 25/50/75 0.52/0.71/1.64, at or under 0.5 % 45 of 188; trigger print over 55 ms late 11

fills: age of the state ms 25/50/75/90/max 22/47/70/87/269; next state after, ms 50/90 55/89; best quote to Binance % 25/50/75 0.61/0.86/1.79, at or under 0.5 % 8 of 130; trigger print over 55 ms late 7
