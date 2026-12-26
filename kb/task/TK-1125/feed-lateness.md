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

