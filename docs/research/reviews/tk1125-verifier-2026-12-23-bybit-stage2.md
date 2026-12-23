# TK-1125 verifier: the live rule on Bybit's own book, stage 2, 1 October - 18 December (H-511, PS-1519 + PS-1520), 23.12.2026

Object: `t3/tk1125-bybit-venue-2` @ 55d4f9cf877f4ab8a04ba39dc6fa8e395246babb (21 files). Note: `kb/task/TK-1125/bybit-venue.md`.
**Verdict: LAND.** Every number I recounted is the note's. One time of day is wrong and two lines are missing (section 7); no number a decision rests on is wrong.
Scope vs owner words: «да ищем взлом везде где можно, но не там где не можем доказать» - the note says «not told apart» and sells nothing as proven; the 8 ms run it already holds makes that word firmer (section 2) and is not told.
Speed first: no fetch, no engine, no build; stored lots, prices and tape on at most 2 threads. The longest pass was 109 s (the 79-day read on one thread), the others under a minute.
CI of the head SHA: GC success, Quality success.

## 1. The word, by my own path
Own script from `lots2-4.tsv` and `prices2-4.tsv`: 3 332 lots, 1 186 of the fine step. $ and step class equal `lots-read.tsv` on 3 332 of 3 332; the price is the worse of the two states on every lot with a book (9 lots have none, none of them fine).

- With the page's seed: 296.50 lots a grid, **+0.1523 [-0.0014 .. +0.3666]**, 2.6 % of the draws at or under zero. Equal.
- The sign of the lower end hangs on the seed: with seeds 2 - 7 it is +0.001 .. +0.005. The word stands by the page's letter (seed 1), but zero is on the edge of the band, neither inside nor outside.
- Blocks shifted by one day [-0.011 .. +0.372], by two [+0.016 .. +0.348]. Blocks by coin (51): [-0.072 .. +0.388], 9.8 % of the draws at or under zero.
- One coin, BTWUSDT, gives 113 of the 226 $; without it +0.092 [-0.066 .. +0.304].
- Months, the days beside November, coarse, every contract, the four exit prices and the model, `both` / `near` / `own`, within 4 ms and later: all equal to the note (the kind labels are taken from `lots-read.tsv`, not recomputed).

## 2. The 8 ms row, and what the same run says of every lot
- The 8 blows are right. Own count of prints in the 24 ms up to each of 865 blows from the day files: 8 reach 1 000 (1 024 - 1 331), the next has 987. Their 32 lots give 45.4 $ a grid at 4 ms and 38.1 $ at 8 ms; joined: 296.50 lots, +0.1474, 218.50 $. Equal to row 5.
- Mixing two runs is what the page's row 5 asks, and the row is built before the deposit. The replaced first 8 ms run is told in the note.
- **Not told: the whole book at 8 ms.** The branch's own reader (`811a1a83`) on `lots2-8.tsv` and `prices2-8.tsv`:

| fine step | lots | mean R | $ | drawdown % | both exchanges at Binance's drawdown, % |
|---|---|---|---|---|---|
| 4 ms (the headline) | 296.50 | +0.152 [-0.001 .. +0.367] | 226 | 17.5 | 162.7 |
| 8 ms on every lot | 287.50 | +0.081 [-0.096 .. +0.314] | 117 | 20.5 | 143.8 |

- Half of the $ is gone with 4 ms more. My split: lots found in both runs 173.9 -> 123.5 $, lots only at 4 ms 51.9 $, lots only at 8 ms -6.5 $. The difference of the means is -0.071 [-0.155 .. +0.013], so its size is not settled either; October, November and December all fall (132 -> 66, 30 -> 22, 64 -> 29 $).
- So row 5's «-7 $» is the price of 8 ms in 8 blows, not of being 4 ms later.

## 3. Row 2 at Binance's drawdown
Own deposit (500 $, first come first served, a grid), own drawdown, Sharpe and worst day:

| | $ | % | drawdown % | Sharpe | worst day % | % at Binance's drawdown |
|---|---|---|---|---|---|---|
| fine: Binance | 1 000.7 | 200.1 | 10.48 | 10.5 | -7.1 | 200.1 |
| fine: Bybit | 225.8 | 45.2 | 17.45 | 3.4 | -10.2 | 27.1 |
| fine: 500 $ on each | 1 226.5 | 122.7 | 7.90 | 10.9 | -4.2 | **162.7** (worst day -5.6) |

All equal; every contract 266.9 / 51.5 / 192.2, equal. The loss holds on each grid (0 / 250 / 500 / 750): 177.7 / 182.3 / 176.6 / 128.1 for both against 199.0 / 197.7 / 200.3 / 203.6 for Binance alone. The size hangs on one grid: over the first three the mean is 178.9 against 199.0, 20 points; the note's 37 has grid 750 in it (its drawdown is 10.05).
Pairs: 164.00 a grid, both lose 42.7 %, Bybit's lot 62.7 %, Binance's 56.0 %; with a Binance lot -0.161 [-0.364 .. +0.121], without one +0.540 [+0.297 .. +0.776]. Equal.

## 4. The window tail and stage 1's lots
- All 979 lots of stage 1 are in stage 2; no column and no price differs. The change 3600 -> 1800 s came before the stored engine run and before any R. The longest hold is 50.6 s, so neither tail closes a lot. I saw no R of a 3 600 s run in the files.
- The added lot is one blow of EVAAUSDT in the four grids, -2.35 R. The blow is at **23:41:36 UTC** on 30 November, the exit at 23:41:39; the note says 23:55.
- Why stage 1 lacks it: the engine drops a window whose tail passes the run's last day (`retune/driver.rs`, «the engine's own rule drops the window»). The window ends 23:48:08, plus 1 800 + 60 s is 1 December 00:19. Stage 1 ran November alone, stage 2 ran on into December. The window is in both lists; the order is only in stage 2. From the code and the times; the engine's own counter of dropped windows was not kept.

## 5. Threads
- The 79-day read, my run on one thread: `rows`, `beside`, `pairs`, `lots-read`, `ake` byte-equal to the stored six-thread files.
- The 79-day price, my run on one thread over 16 whole coins (230 lots, 40 of 596 coin-hours): 230 of 230 rows equal to the stored ones.
- The blind counts of 79 days, one thread against six: same in the executor's `chain2.log`. Before my runs the logs held a one-thread check of the price and the read for November only.

## 6. Order of price and R
`prices2-4.tsv` is one file (md5 4634ffaf) in 6bc60ad08, in the head and on srv. GitHub started that commit's CI at 16:43:41 UTC, the read's folder was made at 16:43:48 UTC. The prices were pushed before any R.

## 7. Texts
1. «Row 1», the November line: replace «(EVAAUSDT, 30 Nov 23:55, -2.35 R) that stage 1's tape ended before» by «(EVAAUSDT, 30 Nov 23:41 UTC, -2.35 R) that stage 1 dropped: its run ended with 30 November and the window's tail passes midnight».
2. Under row 5 add: «The whole book at 8 ms (entry and exit, every lot): 287.50 lots, +0.081 [-0.096 .. +0.314], 117 $, drawdown 20.5 %; both exchanges at Binance's drawdown 143.8 %. Row 5 is the price of 8 ms in 8 blows only.»
3. Under «The word» add: «Zero is on the edge: seeds 2 - 7 put the lower end at +0.001 .. +0.005. By coin [-0.07 .. +0.39]. BTWUSDT gives half of the $; without it +0.09 [-0.07 .. +0.30].»

## Not checked
The engine's fills and stops; the raw books of stage 2 (five exits were rebuilt by hand in stage 1; the hour cache added since gives byte-equal prices in `chain4.log`); the size cut, the `RPI` row, the holed minutes and the volume row; the kind labels; the speed table's «before» times.
