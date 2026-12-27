# TK-1125: how late a print of Binance futures reaches Tokyo (a measurement without a server, 26.12.2026)

Owner: «или улучшить что то что ты щас сказал бесплатно» · «и 4мс даже длинная задержка для колокации». The rows redone by the verifier (`docs/research/reviews/tk1125-verifier-2026-12-26-feed-lateness.md`), no word. The owner's second sentence is neither shown nor refuted by these files: the recorder stands in another cloud than the exchange, and the way of the order is not in them.

**In the ms of our sends the last print the robot has to read (`br=w`, the whole ms) reaches a recorder in Tokyo 3.3 ms after the start of that ms at the middle, 4.0 at 75 of 100, 7.2 at 90 (the first print: 2.7 / 3.6 / 5.5). The engine's 4 ms cover an arrival before 5.0; in 17 of 100 sends [10 .. 28, by the first print over 4] the news alone takes longer.** So 4 ms in all is the optimistic edge for such a place: at the middle 1.7 ms are left for the order.

What the order may take (the last print's lateness of each send and one time for the order; the $ by `life-flight.md`; **model**, a mix of whole-run numbers, not a run):

| the order takes | sends inside the engine's 4 ms, of 100 | 5 | 6 | 7 and more | the deposit, % (fine step alone) |
|---|---|---|---|---|---|
| the engine: 4 ms in all | 100 | | | | 191 |
| 1 ms | 75 | 8 | 3 | 14 | 175 (181) |
| 1.5 ms | 60 | 21 | 3 | 16 | 170 (175) |
| 2 ms | 27 | 48 | 8 | 17 | 159 (160) |
| 3 ms | 0 | 27 | 48 | 24 | 134 (132) |

Lateness, ms:

| what | n | 5 % | 25 % | half | 75 % | 90 % | 99 % |
|---|---|---|---|---|---|---|---|
| the whole day, every 20th print | 4 456 000 | 2.0 | 2.4 | 2.8 | 3.2 | 3.7 | 4.6 |
| last print of the send's own ms, the one the engine waits for | 106 | 2.4 | 3.0 | 3.3 | 4.0 | 7.2 | 11.0 |
| first print of the send's own ms | 106 | 2.0 | 2.4 | 2.7 | 3.6 | 5.5 | 10.4 |
| the latest print of the 24 ms to the send | 106 | 2.9 | 3.4 | 4.2 | 5.6 | 8.1 | 12.0 |
| fine step, first print of the send's ms | 40 | 2.1 | 2.3 | 2.6 | 3.1 | 3.8 | 6.1 |
| orders that were filled, the same | 44 | 2.0 | 2.4 | 2.8 | 3.3 | 3.8 | 6.1 |

First print within 2 / 3 / 4 / 6 / 8 / 12 ms: 7 / 60 / 83 / 90 / 95 / 100 of 100 sends.

- **The rush costs its tail, not its middle:** half 2.7 [2.5 .. 3.2] against 2.8 ms over the day, but 90 of 100 at 5.5 [4.0 .. 7.3] against 3.7; three of the 18 late sends are one second of 1 October (02:45:14, three coins).
- **The tail is the coin's own line, not the road** (verifier): in 9 of the late sends BTCUSDT was heard at the same moment in 2.2 - 3.9 ms, none late. If the coin's line is late at the exchange's sending, no place takes it away; at the recorder's reading, ours may not have it.
- **A quote is not sooner than a print** of the same ms (0.00 ms at the middle, first in 33 of 106).
- The model: the order arrives 4 ms after the bounce print's ms, the news inside (`bf=4`); prints of the arrival's own ms count as before it, so 4.0 and 4.99 are the same to the engine. The stop's 8 ms (`book stop-news` 4 / 4): in the ms of the fill the first print is heard under 4 ms in 42 of 44 and under 5 in 44; the news of our own fill comes by the account's stream, which is in no file.

## By the crowd (added after the LAND; rows recounted by the verifier; `feed-lateness/crowd.rs`, `crowd.txt`)
The question of H-582's verifier: does the crowd hold our news to 8 ms (then 4 ms elsewhere gives 120 %, not 191)? Crowd = the prints of the 24 ms with the moment, by the tick store; his crowded blows have 1 000 and more. A print here is the store's joined print (at our sends it holds 2 - 4 raw trades at the middle: by raw trades 41 sends, not 23, have 1 000 and more), and the crowd is the coin's own, not the market's. Last print of the ms, ms late:

| prints in the 24 ms | who | n | half | 75 % | 90 % | of 100 at 5 ms and later | at 8 |
|---|---|---|---|---|---|---|---|
| 10 - 99 | our sends | 28 | 3.1 | 3.5 | 3.8 | 4 | 0 |
| 100 - 299 | our sends | 23 | 3.4 | 6.4 | 8.2 | 30 | 17 |
| 300 - 999 | our sends | 24 | 3.9 | 5.8 | 9.1 | 33 | 21 |
| 1 000 and more | our sends | 23 | 3.4 | 4.0 | 4.1 | 9 | 0 |
| 1 000 and more | the most crowded ms of a second, the same 38 coin-days | 155 | 3.2 | 3.7 | 4.3 | 5 | 0 |

The crowd by itself does not hold the news: none of the 178 crowded moments is 8 ms late. The late sends sit in the middle classes: 7 and 8 sends, in 5 and 8 different seconds. None of the 14 sends with 3 000 raw trades and more is 8 ms late. The order's own way in a crowd is not in the files, and it is the other half of the question.

**How.** Tardis free first-of-month files `binance-futures/trades` of 1 October, 1 November and 1 December 2026, 38 coin-days, no key: `timestamp` = the trade time `T` (whole ms), `local_timestamp` = the arrival at their recorder in Tokyo (µs). `T` to `E`, the exchange's event time, is 0.2 ms; the rest after `E` (2.6 ms at the middle) holds the exchange's sending, the road between two clouds and their machine, not parted. Sends = all orders of cell 1504 on these days, four grids, each moment once (`/data/tk1125/exit-ahead/out/orders.tsv`).

## Not checked
- Their machine is not ours: GCP `asia-northeast1`, the exchange AWS `ap-northeast-1`; a public JSON stream. A place beside the exchange may hear sooner, by how much is not known. Whether the late line is the exchange's or the recorder's needs a second recorder of the same moments.
- The exchange time is cut to a whole ms: each number is too long by 0 - 1 ms, 0.5 on average.
- The way of the order, the account's stream: need a machine there. Three days, 106 sends, 40 on the fine step.

Next: the way of the order from a machine in AWS Tokyo without an order (the time request) and the same lateness there, on the owner's word.

Source `feed-lateness/late.rs` (plain `rustc`), output `feed-lateness/out.txt`, 1 min 10 s with the downloads; the verifier's reader `feed-lateness-verify/`. On srv `/data/tk1125/late/`.

## 2 - 10 November 2026 (H-586 part B; rows recounted by the verifier; `tip-quotes-nine/late.md`)

Nine more days of Tardis raw messages (`trade`, arrival at their recorder in Tokyo), the last print of the send's ms by the same definition. Code `looks/src/tipquotes/late.rs`.

| who | prints in 24 ms | n | half | 75 % | 90 % | of 100 over 4 ms |
|---|---|---|---|---|---|---|
| live's sends | all | 297 | 3.6 | 4.5 | 6.4 | 37 |
| live's sends | 1 - 9 | 16 | 3.0 | 3.3 | 4.1 | 12 |
| live's sends | 10 - 99 | 60 | 3.3 | 3.7 | 4.2 | 13 |
| live's sends | 100 - 999 | 193 | 3.9 | 5.1 | 7.0 | 47 |
| live's sends | 1 000 and more | 28 | 3.7 | 4.2 | 4.8 | 32 |
| all sticks' live moments | all | 672 | 3.5 | 4.2 | 5.5 | 32 |

Against the three days (3.3 / 4.0 / 7.2): over 4 ms these days are slower (37 of 100 against about 25), at the engine's border they are the same: **at 5 ms and later 18 of 100** (three days: 17), at 8 ms and later 4 (the verifier; to the engine 4.0 and 4.99 are one). The 100 - 999 class is the late one (26 of 100 at 5 ms and later). The late sends lie in 109 different seconds, so it is no single burst.

## February - July 2026 (27.12; the same measurement on six more free days, `feed-lateness/late_fj.rs`)

Owner: «нужна максимальная правдоподобность движка». Thesis H-621: if the news of a print is as late in February - July as in the autumn, the critic's «as in life» flight row stands; if later, the engine flatters those months.

**For the critic: on February - July the lifelike news row (half 3.3 ms, one in ten over 7.2) stands within 3 %, a little lower.** The last print of the send's ms is heard at 3.7 ms at the middle and over 6.0 in one send of ten: the middle is 0.3 ms later, the tail is not. The verifier put this lateness into the critic's flight model: version 4 «as in life» 3 755 -> 3 645 $ (-109), fall 54 -> 56 $, version 1 1 847 -> 1 808 $, sends under 5 ms 47 -> 39 of 100. The order's own way, by which his rows differ (1.5 against 3 ms), is not in these files.

Sends first (unique coin and bounce ms of the cells 3404, version 1, and 7101, version 4; four grids; the two cells share almost all moments, each has 356 of the 360): 1 February 85, 1 March 13, 1 April 49, 1 May 17, 1 June 58, 1 July 138, together 360 on 109 coin-days; 2 of June's have no print in the file, 358 read. The autumn's 106 are read again in the same run and give the page's rows to the last digit.

| what, ms late | when | n | 5 % | 25 % | half | 75 % | 90 % | 99 % | of 100 at 5 and later | at 8 |
|---|---|---|---|---|---|---|---|---|---|---|
| whole day, every 20th print | Feb - Jul | 11 901 279 | 2.2 | 2.7 | 3.1 | 3.5 | 4.0 | 9.1 | 2 | 1 |
| | autumn | 4 456 000 | 2.0 | 2.4 | 2.8 | 3.2 | 3.7 | 4.6 | 1 | 0 |
| last print of the send's ms | Feb - Jul | 358 | 2.4 | 2.9 | 3.7 | 4.6 | 6.0 | 27.2 | 18 | 6 |
| | autumn | 106 | 2.4 | 3.0 | 3.3 | 4.0 | 7.2 | 11.0 | 17 | 8 |
| first print of the send's ms | Feb - Jul | 358 | 1.8 | 2.5 | 3.1 | 4.0 | 5.6 | 27.2 | 13 | 6 |
| | autumn | 106 | 2.0 | 2.4 | 2.7 | 3.6 | 5.5 | 10.4 | 15 | 5 |
| latest print of the 24 ms | Feb - Jul | 358 | 2.7 | 3.5 | 4.4 | 5.6 | 8.0 | 30.2 | 37 | 10 |
| | autumn | 106 | 2.9 | 3.4 | 4.2 | 5.6 | 8.1 | 12.0 | 34 | 13 |
| fine step, first print | Feb - Jul | 158 | 1.8 | 2.1 | 2.8 | 3.7 | 4.8 | 17.1 | 10 | 6 |
| | autumn | 40 | 2.1 | 2.3 | 2.6 | 3.1 | 3.8 | 6.1 | 10 | 0 |
| filled orders, first print | Feb - Jul | 167 | 1.8 | 2.4 | 3.1 | 4.2 | 5.9 | 27.2 | 14 | 7 |
| | autumn | 44 | 2.0 | 2.4 | 2.8 | 3.3 | 3.8 | 6.1 | 11 | 2 |

First print within 2 / 3 / 4 / 6 / 8 / 12 ms: 10 / 44 / 74 / 91 / 94 / 97 of 100 (autumn 7 / 60 / 83 / 90 / 95 / 100).

**Against the autumn, by the draw of the sends** (4 000 draws of whole seconds; last print, February - July less autumn): half +0.3 [+0.1 .. +0.6], 75 % +0.6 [-0.4 .. +1.0], 90 % -1.2 [-3.2 .. +1.7], at 5 and later +1.5 [-7.4 .. +10.7] of 100, at 8 and later -2.6 [-8.7 .. +3.6]. Only the middle differs by more than the draw (first print the same, +0.3 [+0.1 .. +0.6]). The draw holds no day-to-day spread: one day stands for a month, and the whole day's half alone runs 2.7 .. 3.4 over the six.

| day | sends | half | 90 % | at 5 and later | at 8 | live's $ that whole month (`assembly.md`, old post-only rule, unmerged) |
|---|---|---|---|---|---|---|
| 1 February | 85 | 4.4 | 6.1 | 29 | 5 | 88 |
| 1 March | 13 | 4.5 | 5.6 | 38 | 8 | 38 |
| 1 April | 49 | 3.9 | 5.3 | 16 | 6 | 653 |
| 1 May | 17 | 3.4 | 5.4 | 18 | 0 | 461 |
| 1 June | 56 | 3.6 | 10.3 | 21 | 12 | 520 |
| 1 July | 138 | 2.9 | 4.7 | 9 | 4 | 343 |
| 1 October | 31 | 3.3 | 7.3 | 23 | 10 | 569 |
| 1 November | 36 | 3.3 | 4.9 | 11 | 0 | 271 |
| 1 December | 39 | 3.2 | 9.1 | 18 | 15 | 114 |

The two slowest days at the middle are in the two months that earned the least; June's day has the heavy tail.

**By the crowd** (last print; prints of the 24 ms by the tick store, as above):

| prints in the 24 ms | who | n | half | 75 % | 90 % | of 100 at 5 and later | at 8 |
|---|---|---|---|---|---|---|---|
| 1 - 9 | our sends | 23 | 3.5 | 3.8 | 4.1 | 9 | 9 |
| 10 - 99 | our sends | 130 | 3.2 | 4.1 | 4.6 | 7 | 2 |
| 100 - 299 | our sends | 94 | 4.0 | 5.3 | 7.1 | 30 | 10 |
| 300 - 999 | our sends | 100 | 3.9 | 5.2 | 7.2 | 27 | 8 |
| 1 000 and more | our sends | 11 | 3.3 | 4.1 | 4.2 | 0 | 0 |
| 1 000 and more | the most crowded ms of a second, the same coin-days | 162 | 3.6 | 4.3 | 5.0 | 10 | 6 |

Our sends repeat the autumn's shape (the late ones in 100 - 999). One autumn sentence does not carry over: «none of the crowded moments is 8 ms late» (here 6 of 100 of the 162).

**The road or the coin's line.** Of 46 sends whose first print is 5 ms late or more, BTCUSDT was heard within 50 ms of it in 27: its prints' median lateness is 3.3 ms at the middle and 5 ms or more in 1 of 27 (by exchange time within 50 ms: 29 sends, 3.2, 1 of 29); beside the 149 heard at on-time sends, 3.2. The late tail is the coin's own line, not the road (at the exchange's sending or the recorder's connection for that coin, not parted). Sends 8 ms late and more: 20, in 16 seconds.

**Check.** The verifier's reader (`late_v.rs`, date and order list swapped) on 1 July: 138 sends, first print 2.42 / 3.07 / 4.16 at half / 75 / 90 and the whole day, every print, 2.72 / 3.21 / 3.76: this reader gives 2.4 / 3.1 / 4.2 and 2.7 / 3.2 / 3.8 (`fj-check-0701.txt`).

**Not checked / not done.** The share of sends inside the engine's 4 ms with the order's 1 - 3 ms added (the autumn's first table) is not counted for February - July: the rerun that would print it met Tardis's HTTP 429, «This account has reached its data transfer limit», retry after 767 896 s (27.12 15:47 by srv's clock). **Free Tardis files are closed to srv for about nine days**; this task's repeated full reads are what preceded it. No file of 1 August, 1 September, 1 January or 1 December 2025 was asked for.

Source `feed-lateness/late_fj.rs` (plain `rustc` on srv, streams the files, 2 min 20 s), outputs `fj-run1.txt` (all rows; its BTCUSDT rows use a 10 ms window, too sparse, not used) and `fj-run2-rows.txt` (the 50 ms window, first print by day); both copied from the session's record of the runs, the files on srv were overwritten by the failed run.
