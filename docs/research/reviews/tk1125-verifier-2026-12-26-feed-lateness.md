# TK-1125, verifier: how late a print reaches Tokyo

Branch `t3/tk1125-feed-late` @ 6e4829e9545955fb1879bc8a42ca85de889a11ee, page `kb/task/TK-1125/feed-lateness.md`. 26.12.2026. Only 1 October, 1 November, 1 December 2026.

**RETURN, texts only. Every number asked for is right; «4 ms in all is the optimistic edge» stands, but it is measured against the wrong print and the wrong border.**
1. **The robot of our cell reads the whole ms of the bounce before it sends (`br=w`), so its news is the last print of that ms: 3.3 ms at the middle, 4.0 at 75, 7.2 at 90 of 100, not 2.7 / 3.6 / 5.5.** The page has this row under another name.
2. **The engine's «4 ms» holds for any arrival before 5.0 ms** from the start of the bounce ms. By both corrections 17 of 100 stays 17: the last print comes at 5 ms or later. At the middle 1.7 ms are left for the order.
3. **The tail is the coin's own line, not the road:** in the late sends BTCUSDT is heard on time (2.2 - 3.9 ms, 9 of 9) while the coin is 4 - 12 ms late.

- Scope vs owner words: «или улучшить что то что ты щас сказал бесплатно» - yes, free files, no server. «и 4мс даже длинная задержка для колокации» - neither shown nor refuted: the recorder stands in another cloud than the exchange, the way of the order is not in the files; the page has to say so in its first lines.
- Speed first: no engine turn; 1 min 42 s for the 38 csv files, 1 min 16 s and 34 s for the raw slices, at most 3 cores.
- Deviation: for 56 s the csv pass and the first raw pass ran side by side, 3 downloads each, so up to 6 at a time where the brief allows 4; the later passes ran alone with 3.

## How
Own Rust `kb/task/TK-1125/feed-lateness-verify/late_v.rs` (plain `rustc`). `a.txt`: the csv `trades` files, every print. `b.txt`, `c.txt`: Tardis' raw messages (free for the first of a month) of the 103 minutes with our sends and of 8 minutes a coin-day, `trade` and `bookTicker` on one clock: they carry `T`, `E` and the arrival. The csv `book_ticker` keeps only one of the two times, so the raw messages stand in its place.

## 1. The rows
| | page | mine |
|---|---|---|
| first print of the send's ms, 5 / 25 / 50 / 75 / 90 / 99 % | 2.0 / 2.4 / 2.7 / 3.6 / 5.5 / 10.4 | 1.97 / 2.41 / 2.74 / 3.60 / 5.54 / 10.38 |
| whole day, the same | 2.0 / 2.4 / 2.8 / 3.2 / 3.7 / 4.6 (every 20th) | 1.99 / 2.44 / 2.80 / 3.22 / 3.70 / 4.58 (all 89 120 325) |
| within 3 / 4 / 8 ms | 60 / 83 / 95 | 60 / 83 / 95 |
| fine step, filled | equal | equal |

Bands by coin-days: 17 of 100 over 4 ms [10 .. 28]; the 90 % point 5.5 [4.0 .. 7.3]; the middle 2.7 [2.5 .. 3.2]. Three of the 18 late sends are one second of 1 October (02:45:14, three coins).

## 2. Is 4 ms the optimistic edge?
**What Tardis says.** Recorder: Tokyo, GCP `asia-northeast1`; exchange: Tokyo, AWS `ap-northeast-1` (their page of Binance futures). Arrival: stamped on receipt by a synchronized clock, 100 ns. `timestamp`: the csv page says only «timestamp provided by exchange»; their open code (`tardis-node`, `mappers/binance.ts`) takes `T`, the trade time, for trades and `E`, the event time, for `book_ticker`.

**The exchange's own part.** `T` to `E` is 0.2 ms on average (sends 0.18, day 0.22, the late sends 0.6). All the rest comes after `E`: 2.6 ms at the middle. That holds the exchange's sending, the road between two clouds and their machine; the files do not part them.

**The tail.** In the 18 late sends `E` to arrival is 6.0 ms at the middle, `T` to `E` 0.6 on average. In 9 of them BTCUSDT was heard within 10 ms of the same moment: 2.2 - 3.9 ms, none late. So the road and the clock were fine; the coin's own line was behind, at the exchange's sending or in the recorder's reading of it. If at the exchange, no place takes it away.

**The floor.** The fastest 5 of 100: 2.16 / 2.04 / 1.94 ms on the three days, so 2.0 is about right for each; the fastest print 1.28 / 1.30 / 1.28. The ms of the exchange is cut, so each number is too long by 0 to 1 ms, 0.5 on average, never too short.

**A quote against a print.** Of the same ms: first quote less first print 0.00 ms at the middle, -0.4 at 5 and +0.3 at 90 of 100; the quote is first in 33 of 106. A quote is not sooner. The middle of the best quotes at the bounce (2 % back from our price): in 36 of 105 it had stood there for 100 ms and more, that is, it never went down with the price; 9 sooner, 34 together, 16 later, 10 not within 50 ms. As a sign of the bounce it is another rule, not a faster one (H-586).

## 3. How the engine counts it
`src/wickentry/blow.rs`, `flight_fill` and `whole_ms`; cells 1504 and 3404 carry the same `bf=4;ml=4;bx=2;br=w`.
- The page is right: the order arrives `bf` = 4 ms after the bounce print's ms, nothing is added for the news. News of its own (`nr`, else `bf`) comes only after a refusal.
- Not on the page: with `br=w` the send needs all prints of that ms: no new extreme, the last one still 2 % back. In half of the sends the ms has 43 prints and more.
- Not on the page: prints of the arrival's own ms count as before it, so an arrival at 4.0 and at 4.99 ms are the same to the engine.
- The 8 ms of the stop are not in the cell: `book stop-news` 4 / 4.

What the order may take (the last print's lateness of each send + one time for the order; the $ by `life-flight.md`; **model**):

| the order takes | sends inside the engine's 4 ms | 5 | 6 | 7 and more | the deposit, % (fine step) |
|---|---|---|---|---|---|
| 1 ms | 75 | 8 | 3 | 14 | 175 (181) |
| 1.5 ms | 60 | 21 | 3 | 16 | 170 (175) |
| 2 ms | 27 | 48 | 8 | 17 | 159 (160) |
| 3 ms | 0 | 27 | 48 | 24 | 134 (132) |

So the page's «4 - 6 ms» holds; 191 % is above each of these rows.

## 4. Texts to change
1. Bold: «In the ms of our sends the last print the robot has to read (`br=w`, the whole ms) reaches a recorder in Tokyo 3.3 ms after the start of that ms at the middle, 4.0 at 75 of 100, 7.2 at 90. The engine's 4 ms cover an arrival before 5.0; in 17 of 100 sends [10 .. 28 by the first print over 4] the news alone takes longer.» Keep the first print (2.7) as the second number.
2. The row «last print of the 24 ms before the send»: it takes in the send's own ms, and every send has a print there, so it is «last print of the send's own ms, the one the engine waits for».
3. «The news part of the stop is on the safe side in 83 of 100 sends»: the wrong moment. In the ms of the fill the first print is under 4 ms in 42 of 44 and under 5 in 44; and the news of our own fill comes by the account's stream, which is in no file.
4. «The rush costs its tail»: add the bands (5.5 [4.0 .. 7.3] against 3.7), the three coins of one second, and that the lateness is the coin's own line (BTCUSDT on time in 9 of 9).
5. How: `timestamp` = `T`; `T` to `E` 0.2 ms; the rest after `E` is not parted into the exchange's sending, the road and their machine.
6. Not checked, the rounding: «each number is too long by 0 - 1 ms, 0.5 on average».
7. The order's table above in place of «about 4 - 6 ms, where the engine gives 191 / 163 / 130 %», as a model.
8. To the owner's second sentence: not answered by these files, one line at the top.

## Not checked
- The order's way, the account's stream, a place inside AWS Tokyo; three days, 106 sends, 38 coin-days, 40 sends on the fine step.
- Whether the late line is the exchange's or the recorder's: needs a second recorder of the same moments.
- The deposit's % by one lateness a send: a mix of whole-run numbers, not a run.

## Second reading: 713b68b417fdb7b42eb3cff0958272286648511c (26.12.2026)
Texts right: all eight of section 4 are in, every number agrees with `a.txt`, `b.txt`, `c.txt`; my record, reader and outputs came over unchanged. The branch adds eight files under `docs/research/reviews` and `kb/task/TK-1125`, no project code, and merges into master without a conflict. No new pass.

- Scope vs owner words: «или улучшить что то что ты щас сказал бесплатно» - done from free files; «и 4мс даже длинная задержка для колокации» - the page says in its first lines that these files neither show nor refute it.
- Speed first: texts only, no pass; the wait is GitHub's.

**LAND.** GC success, Quality success, both on 713b68b41.
