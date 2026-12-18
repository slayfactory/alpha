# P0 tables (no engine; fills of the three cells of the P3 run)

## 1. The tail rule of the critic's §1.2 against its null (1 000 draws, seed 7; refused share q = R2 0.263, R0G 0.321)

| base | statistic | observed | E1 reference | null by episode p5 | p50 | p95 | draws at least as good, % | null by fill p5 | p50 | p95 | draws at least as good, % |
|---|---|---|---|---|---|---|---|---|---|---|---|
| R2 | largest coin drawdown, % of one capital | 17.6 | 53.6 | 17.5 | 43.8 | 55.5 | 5.4 | 31.6 | 40.1 | 46.9 | 0.0 |
| R2 | largest coin drawdown without UAI, % | 17.6 | 22.6 | 14.2 | 19.7 | 27.8 | 33.4 | 12.9 | 17.5 | 23.3 | 51.7 |
| R2 | episodes worse than -2 %, all coins | 30.0 | 33.0 | 20.0 | 24.0 | 28.0 | 99.6 | 20.0 | 24.0 | 28.0 | 100.0 |
| R2 | episodes worse than -2 % without UAI | 29.0 | 29.0 | 17.0 | 21.0 | 25.0 | 100.0 | 16.0 | 20.0 | 24.0 | 100.0 |
| R2 | sum of the ten worst episodes, pp | -73.2 | -117.0 | -116.9 | -98.7 | -67.2 | 10.3 | -99.1 | -89.0 | -76.7 | 1.4 |
| R2 | sum of the ten worst episodes without UAI, pp | -69.6 | -76.9 | -76.9 | -67.7 | -49.5 | 61.4 | -67.1 | -60.3 | -51.4 | 98.4 |
| R2 | sum of the five largest coin drawdowns, pp | 63.8 | 120.8 | 66.2 | 100.3 | 118.8 | 3.4 | 79.1 | 92.1 | 102.5 | 0.0 |
| R2 | book realised drawdown, % of the book's own capital | 11.1 | 33.0 | 10.8 | 30.5 | 48.1 | 6.1 | 23.1 | 32.8 | 43.6 | 0.0 |
| R2 | ex-UAI money, $ | 3025.2 | 2836.3 | 1233.0 | 2073.0 | 3096.6 | 5.7 | 1592.7 | 2085.6 | 2575.9 | 0.2 |
| R2 | 17 big coins with a lower drawdown than E1 | 12.0 | 0.0 | 7.0 | 10.0 | 13.0 | 18.8 | 11.0 | 14.0 | 16.0 | 93.4 |
| R0G | largest coin drawdown, % of one capital | 13.7 | 53.6 | 16.8 | 42.5 | 55.4 | 1.6 | 27.7 | 36.7 | 44.0 | 0.0 |
| R0G | largest coin drawdown without UAI, % | 13.7 | 22.6 | 12.6 | 18.7 | 27.8 | 8.5 | 12.0 | 16.4 | 22.9 | 19.7 |
| R0G | episodes worse than -2 %, all coins | 17.0 | 33.0 | 18.0 | 22.0 | 27.0 | 3.5 | 18.0 | 22.0 | 26.0 | 2.3 |
| R0G | episodes worse than -2 % without UAI | 16.0 | 29.0 | 16.0 | 20.0 | 24.0 | 9.6 | 14.0 | 18.0 | 22.0 | 21.0 |
| R0G | sum of the ten worst episodes, pp | -48.2 | -117.0 | -115.1 | -93.7 | -63.0 | 0.5 | -93.7 | -82.4 | -69.8 | 0.0 |
| R0G | sum of the ten worst episodes without UAI, pp | -44.6 | -76.9 | -76.6 | -64.3 | -46.8 | 3.2 | -64.5 | -56.3 | -47.0 | 1.6 |
| R0G | sum of the five largest coin drawdowns, pp | 51.3 | 120.8 | 60.0 | 94.8 | 116.3 | 1.2 | 72.7 | 85.1 | 96.5 | 0.0 |
| R0G | book realised drawdown, % of the book's own capital | 9.0 | 33.0 | 10.6 | 29.6 | 48.9 | 1.9 | 21.6 | 32.3 | 44.4 | 0.0 |
| R0G | ex-UAI money, $ | 2578.2 | 2836.3 | 1008.1 | 1908.0 | 3001.2 | 13.8 | 1407.2 | 1916.0 | 2434.9 | 2.1 |
| R0G | 17 big coins with a lower drawdown than E1 | 14.0 | 0.0 | 8.0 | 11.0 | 14.0 | 6.3 | 12.0 | 15.0 | 17.0 | 81.1 |

### The rule read

| base | (i) episodes < -2 % w/o UAI | (i) better than 95 % of draws | (ii) ten worst w/o UAI | (ii) better than 95 % of draws | the rule | cost: ex-UAI money | money vs the null |
|---|---|---|---|---|---|---|---|
| R2 | 29 (null p5 / p50 / p95 17 / 21 / 25) | no | -69.6 pp | no | not shown lower | 106.7 % of E1; draws at least as good 5.7 % | inside the null |
| R0G | 16 (null p5 / p50 / p95 16 / 20 / 24) | no | -44.6 pp | yes | lower | 90.9 % of E1; draws at least as good 13.8 % | inside the null |

## 2. The five worst episodes of every base (net of the episode, % of the coin's one capital)

| base | coin | episode net, % of the coin's one capital | fills | first fill (UTC) |
|---|---|---|---|---|
| E1 | UAI | -31.4 | 10 | 08.11 01:20 |
| E1 | Q | -16.8 | 6 | 27.10 06:28 |
| E1 | UAI | -12.0 | 8 | 05.11 02:40 |
| E1 | LIGHT | -12.0 | 4 | 25.10 08:44 |
| E1 | SIREN | -11.6 | 10 | 16.10 08:10 |
| R2 | IRYS | -16.0 | 3 | 24.10 01:25 |
| R2 | PTB | -13.4 | 5 | 22.10 08:35 |
| R2 | TAG | -8.6 | 4 | 25.10 08:42 |
| R2 | UAI | -7.1 | 3 | 05.11 02:40 |
| R2 | AIN | -5.7 | 4 | 31.10 13:03 |
| R0G | PTB | -8.1 | 5 | 22.10 08:35 |
| R0G | UAI | -6.6 | 4 | 05.11 02:40 |
| R0G | Q | -6.4 | 5 | 18.10 10:37 |
| R0G | LYN | -5.3 | 5 | 10.11 10:15 |
| R0G | LYN | -4.4 | 4 | 12.11 19:55 |

## 3. The book in % of its own capital

| base | fills | most open at once | book capital $ | sum of coin capitals $ | net, % of book capital | max drawdown, % of book capital | worst day, % of book capital | days below zero | net, % of the sum of coin capitals | max dd, % of the sum of coin capitals | ex-UAI net, % of ex-UAI book capital | ex-UAI max dd, % of ex-UAI book capital | net $ | max dd $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| E1 | 1998 | 15 | 7500 | 119500 | 3.7 | 33.0 | -16.7 | 10 of 31 | 0.2 | 2.1 | 37.8 | 10.6 | 276 | 2474 |
| R2 | 1472 | 10 | 5000 | 117000 | 56.3 | 11.1 | -8.7 | 7 of 31 | 2.4 | 0.5 | 60.5 | 8.1 | 2815 | 556 |
| R0G | 1357 | 12 | 6000 | 116000 | 42.0 | 9.0 | -5.9 | 6 of 31 | 2.2 | 0.5 | 43.0 | 9.0 | 2518 | 541 |

## 4. The two halves of the month

| entries (UTC) | base | fills | largest dd, % of one capital | coin | largest dd without UAI, % | episodes < -2 % | episodes < -2 % w/o UAI | ex-UAI money, % of E1 of the same half | book dd, % of the book's capital of the half | book net, % of the book's capital of the half | coins dd lower / higher than E1 (all) | of the 17 big | ex-UAI net $ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 14.10 - 29.10 12:00 | E1 | 840 | 22.6 | Q | 22.6 | 18 | 18 | 100.0 | 10.6 | 16.9 |  |  | 1270 |
| 14.10 - 29.10 12:00 | R2 | 850 | 17.6 | PTB | 17.6 | 23 | 23 | 160.4 | 8.1 | 40.7 | 11 / 17 | 5 / 6 | 2036 |
| 14.10 - 29.10 12:00 | R0G | 573 | 13.6 | PTB | 13.6 | 11 | 11 | 139.5 | 9.0 | 29.5 | 12 / 1 | 7 / 1 | 1771 |
| 29.10 12:00 - 14.11 | E1 | 1158 | 53.6 | UAI | 16.9 | 15 | 11 | 100.0 | 45.0 | -18.1 |  |  | 1567 |
| 29.10 12:00 - 14.11 | R2 | 622 | 9.7 | UAI | 6.6 | 7 | 6 | 63.1 | 15.9 | 22.3 | 21 / 8 | 11 / 3 | 989 |
| 29.10 12:00 - 14.11 | R0G | 784 | 13.7 | LYN | 13.7 | 6 | 5 | 51.5 | 9.2 | 14.9 | 15 / 3 | 10 / 2 | 807 |
