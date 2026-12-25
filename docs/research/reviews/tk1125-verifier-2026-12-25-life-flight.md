# TK-1125 / H-574 rows, verifier: the order's life of 50 ms and 1 s at 4, 5, 6, 8 ms of flight

Branch `t3/tk1125-life-flight` @ 59ee57cb2c7a13552f5a7994236e60a39e9847e3, page `kb/task/TK-1125/life-flight.md`. 25.12.2026. $ on one 500 $ deposit, days 1 Oct - 18 Dec 2026 (seen).

**RETURN, texts only. The rows are right and need no rerun; the sentence over them is too strong.**
1. **On the fine step the smaller drawdown is one evening.** Without the nine lots of 23.10 19:55 - 24.10 01:30 live is 994 $ at a fall of 40.5, the 1 s life 918 $ at 39.5: at an equal fall 941 against 994, x0.95. With the evening x1.26 (the page's own account, `book hold`, grid 0; x1.19 on its four grids). The lead is gone.
2. **The eight rows are two episodes, not eight tries.** Live's largest fall is the same evening at all four flights on the fine step, and 5 - 11/12 December at all four flights on every contract.
3. **What stands is the lot, not the account.** The lots filled later than 1 s pay +0.13 R, the kept ones +0.64 R: +0.51 [+0.21; +0.84], without the evening +0.49 [+0.18; +0.80], the same way at 5, 6, 8 ms.
4. **The place stands, now with a band:** last third +5.3 [+1.9; +8.4] by tip A, +4.1 [+0.5; +7.9] by tip B, fine step, 4 ms.

- Scope vs owner words: «чтобы палки брались либо целиком, либо не брались» · «хотяб верхнюю/нижнюю треть четверть пятую» - the shorter life moves the fill nearer to the end by 4 - 5 points of 100, it does not give the whole stick: 32 of 100 fills of 1 s still stand outside the last third by tip B. «попробуй сэмулировать задержку на сигнал уже сетевую. посмотреть как будет изменяться стратегия» - answered by the rows. «запрещено пользоваться пересидкой как взломом системы» - not touched: a life ends the order, not the lot.
- Speed first: one grid of the engine (grid 0, 12 cells, 79 s), then stored lots; own reader 32 s, 3 threads; the walk of the four flights took 9 min, its lots are kept now.

## How
Own Rust files `kb/task/TK-1125/life-flight-verify/{lfv,place}.rs`, no crate of the project. The executor's lot lists were gone from `/dev/shm`, so one grid was run again with the branch's `run.sh` cells and binary (md5 2f06fdbd): `gate1504 equal`, the same lot counts as `run.log` (1504 1 325, 3301 498, 3305 853 and the other nine). The project's own `book hold` on my grid gives 941.5 / 52.4 live, 789.9 / 34.8 for 50 ms, 892.8 / 39.6 for 1 s; the page, a mean of four grids, 954.8 / 52.4, 782 / 35.7, 891 / 41.1.
**My charge is softer than the page's.** For a lot without a book (14 walked rows of live, 8 of 1 s, 2 of 50 ms) I take the 75th percentile of the gap, the page the mean of the worst quarter. My sums stand 2 - 15 $ higher and the 1 s fall is 37.4, not 39.6. The two cuts that carry the verdict (§ 1) are therefore made with the page's own `book hold` too; the rest of § 1 and § 2 is by my charge only.

## 1. One evening
**By the page's own account** (`book hold`, binary 5630afcf, my grid 0 with the lots of the dates taken out before the deposit; script `hold-cuts.sh`), fine step, 4 ms, $ / fall / $ at live's fall:

| lots | live | 1 s | 50 ms |
|---|---|---|---|
| all | 942 / 52.4 | 893 / 39.6 / 1 183, x1.26 | 790 / 34.8 / 1 190, x1.26 |
| **without 23.10 19:50 - 24.10 01:31** | 994 / 40.5 | 918 / 39.5 / **941, x0.95** | 808 / 34.7 / **943, x0.95** |
| **without 22 - 24 October** | 830 / 40.7 | 771 / 39.6 / **793, x0.95** | 740 / 34.8 / 865, x1.04 |

**By my own reader and charge,** the same reading:

| lots | live | 1 s | 50 ms |
|---|---|---|---|
| all | 956 / 52.4 | 903 / 37.4 / **1 267** | 792 / 33.4 / **1 244** |
| **without the evening (nine lots)** | 1 009 / 38.6 | 928 / 37.4 / **960** | 810 / 32.6 / **961** |
| without 24.10 | 981 / 38.6 | 910 / 37.4 / 941 | 792 / 33.4 / 916 |
| without the three coins of the evening | 854 / 38.6 | 788 / 33.5 / 907 | 738 / 32.5 / 878 |
| without the three coins it saves most on | 947 / 38.6 | 833 / 37.4 / 861 | (949 / 38.6) 737 / 33.4 / 853 |
| without the three days it saves most on | 974 / 55.0 | 864 / 37.4 / 1 273 | (1 022 / 35.2) 787 / 33.4 / 831 |

- Coins: 1 s POWERUSDT, BIRBUSDT, JCTUSDT; 50 ms BIRBUSDT, JCTUSDT, QUSDT. Days: 1 s 7 Dec, 24 Oct, 8 Nov; 50 ms 24 Oct, 7 Nov, 7 Dec. In the row of the three days for 1 s live's fall is another one, 55.0: 23.10's half of the evening stays and joins what follows.
- Picking the days and coins it saves most on leans against the life by design; the evening is not such a pick, it is live's largest fall.
- The landed page `order-life.md` has it already: without 22 - 24 October live 890 $ at 41 $, the 1 s life 962 $ at that drawdown, **x1.08, not x1.41** (there without `stop-news`). With it the same cut is x0.95. Either way about nothing, and `life-flight.md` does not say so.
- The nine lots: -52.4 $. 1 s leaves out five (-27.4 $), 50 ms seven.
- By flight, lead of 1 s at live's fall, all lots -> without the evening: 4 ms +311 -> -49, 5 ms +122 -> -127, 6 ms +90 -> -25, 8 ms +95 -> +52 $.

**Every contract, 4 ms.** Live 1 257 / 144.1, 1 s 1 220 / 94.5 / 1 860, 50 ms 885 / 80.8 / 1 579. The evening does nothing here (1 876 against 1 268 without it). The lead rests on 5 - 11 December: without 5 Dec, 8 Oct, 7 Dec (the three days 1 s saves most on) 1 229 against 1 379; without POWERUSDT, BULLAUSDT, NAORISUSDT 1 235 against 1 294. The same warning about the pick holds.

**Measures that do not hang on one fall, 4 ms:**

| | mean daily fall below the top | sum of losing days | five worst days |
|---|---|---|---|
| fine: live / 1 s / 50 ms | 6.3 / 3.5 / 2.5 | -213 / -140 / -101 | -121 / -78 / -67 |
| fine without the evening | 5.6 / 3.3 / 2.5 | -188 / -133 / -101 | -112 / -78 / -67 |
| every contract | 22.7 / 13.3 / 9.0 | -540 / -319 / -273 | -251 / -154 / -144 |

These stay smaller without the evening. A part of it is only fewer lots, § 2.

## 2. The choice, and how many tries the rows are
As many lots taken out of live at random, whole blows, 10 000 draws. First the share of draws as good as the life, then the same for the best of ten draws (H-530 tried ten lives).

| 4 ms | $ at live's fall | median draw | median best of ten | one draw / best of ten |
|---|---|---|---|---|
| fine, 1 s | 1 267 (live 956) | 714 | 1 051 | 0.011 / 0.11 |
| **fine, 1 s, without the evening** | 960 (live 1 009) | 629 | 908 | 0.042 / 0.35 |
| fine, 50 ms | 1 244 | 545 | 917 | 0.005 / 0.05 |
| fine, 50 ms, without the evening | 961 (live 1 009) | 482 | 777 | 0.011 / 0.11 |
| every contract, 1 s | 1 860 (live 1 257) | 1 082 | 1 746 | 0.043 / 0.35 |
| every contract, 50 ms | 1 579 | 819 | 1 567 | 0.062 / 0.47 |

- **The fall itself is what a random cut gives:** fine 37.4 against a median of 48.4, 0.078 / 0.55; every contract 94.5 against 107.9, 0.29 / 0.97.
- **The $ kept is not:** 903 against 669 at random, 0.002 / 0.02 (without the evening 928 against 710, 0.003 / 0.02; every contract 0.001 / 0.01). The life takes out the poor lots; this is the finding.
- Mean fall below the top: fine 0.027 / 0.24, without the evening 0.051 / 0.41, every contract 0.16 / 0.83.
- Ten independent draws are a harder bar than ten neighbouring lives, so the second figure is an upper bound.
- **What the flights add:** 119 of the 126 lots 1 s leaves out at 4 ms are left out again at 5, 6 and 8 ms; the day differences go together at 0.87 - 0.91 (every contract 0.90 - 0.95). The rows at 5, 6, 8 ms say that the flight does not undo the effect. They are not new evidence for it.

## 3. The lots left out
Before the deposit; R a lot; band by coin-days.

| 1 s | kept | left out | kept less left out |
|---|---|---|---|
| **fine, 4 ms** | 290, +0.64 | 126, +0.13 (16 R in all) | **+0.51 [+0.21; +0.84]** |
| fine, 5 / 6 / 8 ms | +0.56 / +0.48 / +0.45 | +0.16 / +0.07 / +0.06 | +0.39 / +0.40 / +0.39, all above zero |
| fine, longs | 107, +0.87 | 55, +0.38 | +0.49 [-0.10; +0.99] |
| fine, shorts | 183, +0.51 | 71, -0.06 | +0.57 [+0.15; +1.02] |
| fine, Oct / Nov / Dec | +0.69 / +0.92 / +0.36 | +0.27 / +0.01 / -0.24 | +0.42 / +0.91 / +0.61, Dec [-0.04; +1.18] |
| **off the fine step** | 562, +0.17 | 347, -0.05 | +0.21 [-0.03; +0.44] |

- **Off the fine step the sign holds for 1 s,** weaker, at every flight (+0.18 .. +0.21), both sides and all three months; no band there is away from zero. The mark filter turned its sign there, this life does not.
- **50 ms does not carry over:** fine +0.54 [+0.20; +0.90], off it -0.04 [-0.30; +0.20]. There its account is 91 $ against live's 306.
- The account off the fine step: live 306 / 148.5, 1 s 314 / 107.6, at live's fall 434; a random cut does as well in 0.14 of draws.

## 4. The -32 $ lot of 50 ms at 6 ms
13.10 15:20, 我踏马来了USDT short, 349 $, filled 9 ms after the start, stopped 19 ms later: -11.6 $ by the model, **-32.2 $ through the book**.
- **Live has the lot and is refused the money.** Its deposit then holds a BTWUSDT short of 180 $, filled 62 ms from the start; 180 + 349 is over 500. The 50 ms life has no BTWUSDT lot (62 is later than 50 + 6), so its deposit is free. The 1 s life has BTWUSDT too and is refused as live.
- It is luck of the queue at the deposit, not a property of the life. Without the lot 50 ms is 542 $ at 37.8, 755 at live's fall against live's 658; with it live would be 626 $ at 78.8.
- At 4 and 5 ms the coin's lot is another one: 155 $, filled at 18 ms, +3.2 $.

## 5. Rows and place by own code
- 4 ms live and 1 s, my reader: 956 / 52.4 and 903 / 37.4 against the page's 954.8 / 52.4 and 891 / 41.1; the difference is the charge and the grid, see «How». All 24 rows were counted, every sign as told.
- **The taking back flies.** The order is gone when a print is later than start + life + flight; no fill in any row is later than that. **A fill in the very ms of the taking back counts as a fill:** 1 s 0 - 1, 50 ms 0 - 3 lots a row, nothing hangs on it.
- **The clock of the life starts at the first print of the 5 % move, not when the order arrives.** «50 ms» is 50 ms from that print, about 46 ms of standing at 4 ms of flight. The page does not say it.
- Place, own tape reader, last third of 100, less live [the wider of coin-days and 3-day blocks]:

| 4 ms | live | 1 s | 50 ms |
|---|---|---|---|
| fine, tip A (back by half) | 77 | 82, +5.3 [+1.9; +8.4] | 87, +9.9 [+5.8; +14.0] |
| fine, tip B (back by the whole way) | 63 | 68, +4.1 [+0.5; +7.9] | 69, +5.5 [+1.4; +10.0] |
| fine, 60 s, no return asked | 61 | 66, +4.7 [+1.1; +8.0] | 67, +6.3 [+2.1; +10.4] |
| every contract, tip A | 76 | 80, +3.8 [+1.8; +5.7] | 83, +6.8 [+3.9; +10.3] |
| every contract, tip B | 63 | 66, +2.4 [-0.1; +4.7] | 66, +2.3 [-1.1; +5.6] |

- **What it costs:** fine, tip B, the lots of the last third bring 250 R against live's 303, the rest -63 against -101. The life gives up 53 R of good fills to be rid of 38 R of bad ones.

## 6. CI, scripts, files
- GC and Quality: success on the head SHA. Docs and scripts only, no `src/`. Merges clean with master 961d430d9.
- Gate of the lives: 450 of 450 values equal to H-530's table.
- **The walked lots are lost:** `read.sh` leaves them in `/dev/shm/tk1125-life-flight`, which is gone; `/data/tk1125/life-flight` holds tables only, so any question about a lot costs an engine turn. Grid 0 of all four flights now lies in `/data/tk1125/life-flight-verify/walk-{4,5,6,8}-grid0.tsv.gz`.

## Ready texts for `life-flight.md`
1. Headline, for «The 1 s life keeps its smaller drawdown at all four flights, on both sets»: «The 1 s life has the smaller drawdown in all eight rows, but they are two episodes: on the fine step live's largest fall is one evening (23.10 19:55 - 24.10 01:30, nine lots) at every flight, on every contract 5 - 11/12 December. Without that evening the 1 s life has no lead on the fine step: 941 $ at live's drawdown against 994 (grid 0).»
2. After the bullet «1 s» of «What the flight does»: «At 4 ms the lead at live's drawdown is x1.26 with the evening, x0.95 without it, x0.95 without 22 - 24 October (grid 0; `order-life.md`, without `stop-news`, x1.08). At 5, 6, 8 ms without the evening: -127, -25, +52 $ (the verifier's charge).»
3. New line: «What stands on the lots: fine step, 126 lots filled later than 1 s pay +0.13 R, the 290 kept +0.64 R, difference +0.51 [+0.21; +0.84]; without the evening +0.49. Off the fine step +0.21 [-0.03; +0.44] for 1 s, -0.04 [-0.30; +0.20] for 50 ms.»
4. New line: «The choice: 1 s is one of ten lives of H-530. As many lots taken out at random give as much at live's drawdown in 0.011 of draws, the best of ten in 0.11 (without the evening 0.35; every contract 0.35).»
5. For «the 6 ms row holds a trade of -32 $ that live's deposit does not keep» and the third line of «Not checked»: «The -32.2 $ lot is a 349 $ short of 我踏马来了USDT, 13.10 15:20. Live is refused it because a BTWUSDT short of 180 $, filled at 62 ms, holds the deposit; the 50 ms life has no such lot. Without it the row is 542 $ at 37.8 $.»
6. For «No band on the differences of place»: «Last third less live, fine step, 4 ms: 1 s +5.3 [+1.9; +8.4] by tip A, +4.1 [+0.5; +7.9] by tip B; 50 ms +9.9 [+5.8; +14.0] and +5.5 [+1.4; +10.0]. On every contract tip B touches zero.»
7. To «Account»: «The life runs from the first print of the 5 % move, not from the order's arrival; the taking back flies d ms, and a print in the ms it arrives still fills.»
8. To «Scripts»: «The walked lots were left in /dev/shm and are gone; grid 0 is kept in `/data/tk1125/life-flight-verify/`.»

## The claim and one sentence for the owner
The claim's numbers are the page's, and «the same way at 5, 6 and 8 ms and on every contract» is true as signs. As support it is not: it counts one evening four times and one week of December four times.

**«Заявка на 1 секунду вместо волны MACD: 178 % депозита против 191, просадка 8,2 против 10,5, но этот выигрыш в просадке - один вечер 23 - 24 октября, без него его нет; держится другое: входы позже 1 секунды дают 0,13 R на сделку против 0,64 у остальных (измерено).»**

## Development: what works
- The late fill is the poor one: 30 of 100 lots carry 8 of 100 of the R. This holds without the evening, at four flights, in three months, and by sign off the fine step.
- Next cheap look, stored lots only: R a lot by the ms of the fill inside live, in bands written before the look, on days not used by H-530. That asks where the late fill turns poor without picking a life by its drawdown.
- The shorts carry most of it: left out -0.06 R, against the longs' +0.38. `order-life.md` has the mix «live longs + 1 s shorts».

## Not checked
- Grids 500, 250, 750 (the short lives have the same lots on all four; live differs by up to eight).
- The page's charge of the lots without a book in § 2, § 3 and in the cuts by coins, by days picked, and at 5, 6, 8 ms.
- Draws of the drawdown by blocks at 5, 6, 8 ms. Closed days. Our real delay and place in the queue.
