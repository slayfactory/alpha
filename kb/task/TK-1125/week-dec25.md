# TK-1125: the week 19 - 25 December 2026 (В-380)

Owner words (26.12.2026): «по вчера догрузи сделки глянем статку».

## Written before the run

- **Days:** 19 - 25 December 2026 (UTC), opened by В-380. Nothing else: no February - July, no reserve month, no day after 25 December.
- **Books:** «Мелкий шаг» (cell 3404 = 1504 on one clock, the site's first book) and «4 мс» (cell 504). No change of any key, coins, fee or size. LYNUSDT out.
- **Order:** 1 ticks and contexts of 19 - 25 December -> 2 engine and reader, December run as one block 1 - 25 -> 3 gate: every lot of 1 - 18 December equal to the stored one (key, entry, stop, exit, size), both books; a difference is explained or the work stops -> 4 only then the new days are read -> 5 site.
- **Numbers to report** (500 $ deposit, without reinvestment first, then with it): (a) 19 - 25 December, (b) 1 - 25 December, (c) 1 October - 25 December; each all / long / short: $ and %, trades, won %, plus over minus, drawdown, Sharpe, worst trade, MPP / MPU; grid 0 (the site's) and four grids / 4. For (a) also the week's place among all 7-day windows of 1 October - 18 December (share with less $, share with fewer trades), the seven days one by one, the list of the week's trades.
- **No word, no verdict, whatever comes out:** the rule is frozen, nothing is chosen on these days, the seven days are a description beside the seen ones.

## Run (26.12.2026, измерено; full tables `week-dec25/stats.txt`)

- **Data:** 515 contracts x 19 - 25.12, every aggTrades file of the archive (the 25th whole: 515 of 515), all in the tick store; minute bars to 25.12. No crypto contract listed since 18.12. A first blow in the last 11 minutes of 25.12 is not read: its window needs the tape of 26.12 (one case, RONINUSDT 23:54:48 UTC, coarse step).
- **Gate (before the new days were read):** «Мелкий шаг» engine lots of 1.10 - 18.12 equal the stored ones (1x four grids, 2x grid 0); the wait run's 66 cells equal on four grids. The reader's lots (key, entry, stop, exit, size): all equal but the lots with no book (18 of 1 625 and 4 of 1 460 over four grids), because their charge is pooled over the whole period and the week adds to the pool: grid 0 942.30 -> 941.23 $ and 651.72 -> 651.74 $ on 1.10 - 18.12. In the reinvested counts those lots move the later sizes by at most 0.2 % (2 200 -> 2 196 $, 5 736 -> 5 731 $). One page lot taken by a reinvested count only has its exit price moved by 2e-6 with its size. December windows: 4 of 1 032 that were cut at the end of the old data now end later.
- **Site :8090:** «Мелкий шаг» (four countings) and «4 мс» run to 25.12, `check` equal on every row; old books kept as `data/runs/wk-step.pre-week`, `wk-line4.pre-week`; the older books stay to 18.12. `index.html` unchanged.

### Numbers, 500 $ deposit, grid 0 (site) / mean of four grids

| book, period | $ | trades | won % | +/- | drawdown $ | Sharpe | worst $ |
|---|---|---|---|---|---|---|---|
| Мелкий шаг 1x, 19 - 25.12 | 12.8 / 12.7 | 2 / 2 | 100 | - | 0 | 7.2 | +4.8 |
| Мелкий шаг 1x, 1 - 25.12 | 117.7 / 126.6 | 105 / 104 | 56.2 / 57.0 | 1.13 | 30.6 / 33.8 | 7.4 | -14.9 |
| Мелкий шаг 1x, 1.10 - 25.12 | 954.0 / 960.6 | 411 / 408.3 | 56.4 / 56.2 | 1.50 / 1.53 | 52.4 | 9.5 | -17.4 |
| reinvest 1x, 19 - 25.12 | 67.8 / 68.5 | 2 / 2 | 100 | - | 0 | 7.2 | +24.9 |
| reinvest 1x, 1 - 25.12 | 435.6 / 484.3 | 106 / 105 | 56.6 / 57.4 | 1.00 | 200.6 / 202.8 | 5.9 / 6.3 | -73.3 |
| reinvest 1x, 1.10 - 25.12 | 2 264.0 / 2 303.3 | 412 / 409.3 | 56.6 / 56.2 | 1.33 / 1.37 | 200.6 / 202.8 | 9.0 | -73.3 |
| 2x, 19 - 25.12 | 25.4 / 25.2 | 2 / 2 | 100 | - | 0 | 7.2 | +9.5 |
| 2x, 1.10 - 25.12 | 1 797.6 / 1 811.3 | 411 / 408.3 | 56.4 / 56.1 | 1.45 / 1.49 | 100.2 | 9.2 | -34.7 |
| reinvest 2x, 1 - 25.12 | -491.7 / -207.3 | 107 / 106 | 54.2 / 55.7 | 0.80 / 0.78 | 1 724 / 1 543 | -1.5 / -0.4 | -400.7 |
| reinvest 2x, 1.10 - 25.12 | 6 012.7 / 6 279.5 | 414 / 411 | 55.6 / 55.5 | 1.12 / 1.14 | 1 724 / 1 543 | 7.5 / 7.6 | -400.7 |
| 4 мс, 19 - 25.12 | 6.1 / 6.2 | 9 / 9 | 55.6 | 1.24 | 8.5 / 8.3 | 3.0 | -4.7 |
| 4 мс, 1 - 25.12 | 100.7 / 106.5 | 104 / 102.3 | 51.9 / 52.8 | 1.32 | 32.3 / 30.1 | 7.5 | -17.5 |
| 4 мс, 1.10 - 25.12 | 657.9 / 666.1 | 376 / 374 | 51.1 | 1.66 | 38.9 / 42.7 | 7.9 / 7.7 | -17.5 |

Long / short, $ % and MPP / MPU: `stats.txt`. The week's «Мелкий шаг» trades are both short.

### The week among the 73 windows of 7 days, 1.10 - 18.12 (grid 0 / four grids)

| book | windows with less $ | with fewer trades |
|---|---|---|
| Мелкий шаг 1x | 6.8 % / 6.8 % | 0 % |
| reinvest 1x | 16.4 % / 15.1 % | 0 % |
| 4 мс | 19.2 % / 20.5 % | 15.1 % |

Days, grid 0: «Мелкий шаг» 19.12 +12.8 $ (2 trades), 20 - 25.12 none. «4 мс» 19: +12.8 (2); 20: 0; 21: -0.3 (5); 22: 0; 23: -4.7 (1); 24: 0; 25: -1.7 (1).

Why two trades: the engine filled 37 lots of the entry in the week (grid 0), 2 pass «price step under 0.01 %» (409 of 1 325 before). Blows of 5 % and more on coins with a step under 0.01 %: 18 in the week (26 - 224 in the 73 windows before), 2 filled; on 20 - 25.12 15 orders on 7 coins, none filled: 12 taken back at the end of the wave, 3 not sent. 41 coins got a finer step in December, none a coarser one. The verifier's own count from the ticks finds 176 blows by the engine's definition and an order for 175 (`docs/research/reviews/tk1125-verifier-2026-12-26-week-dec25.md`).

### Trades of the week (GMT+4, grid 0, $ at 1x)

| time | coin | side | $ | book |
|---|---|---|---|---|
| 19.12 19:05:25 | POWERUSDT | short | +4.78 | both |
| 19.12 19:07:36 | POWERUSDT | short | +8.01 | both |
| 21.12 05:29:13 | TACUSDT | short | +1.83 | 4 мс |
| 21.12 13:11:53 | DRIFTUSDT | long | -4.12 | 4 мс |
| 21.12 16:01:52 | JCTUSDT | long | -0.64 | 4 мс |
| 21.12 17:51:37 | AGTUSDT | short | +2.49 | 4 мс |
| 21.12 19:17:58 | AGTUSDT | short | +0.14 | 4 мс |
| 23.12 20:36:15 | GRIFFAINUSDT | long | -4.66 | 4 мс |
| 25.12 13:24:53 | ESPORTSUSDT | long | -1.71 | 4 мс |

## Text for the Chronicle (not added here)

TK-1125, 26.12.2026, В-380, descriptive, nothing chosen: 19 - 25.12 on the frozen books, 500 $, grid 0: «Мелкий шаг» 1x +12.8 $ on 2 trades (both won, POWERUSDT short 19.12), «4 мс» +6.1 $ on 9 trades (5 won, drawdown 8.5 $). Among the 73 7-day windows of 1.10 - 18.12: 6.8 % / 19.2 % had less $, 0 % / 15.1 % fewer trades. 1.10 - 25.12: 954.0 $ / 411 trades and 657.9 $ / 376 trades.

## Run files

`tools/p42/tk1125/week-dec25/` (`ticks.sh`, `m42.sh`, `books.sh`, `c504.sh`, `gate.sh`, `read.sh`, `stats.mjs`); srv `/data/tk1125/week1225/`. The old hours of the books were linked from `/dev/shm/tk1125-mark-open-lot/store` (594 files), only new hours fetched.
