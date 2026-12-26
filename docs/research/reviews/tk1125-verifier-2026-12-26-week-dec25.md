# TK-1125 verifier: the week 19 - 25 December (В-380), `t3/tk1125-week-dec25` @ ab2397709

**Verdict: RETURN, for the texts only.** Two trades are the market, not our code; every number stands and the site serves it. The written reason for the two trades is false (finding 1).

Owner words: «по вчера догрузи сделки глянем статку» · «и на сайте обнови».
Own files on srv: `/data/tk1125/week1225-verify/` (`cnt/src/main.rs` own reader of the tick files, `ev.tsv`, `days.tsv`, `ord.tsv`, `an.py`, `od.py`, `wk.py`, `gate.py`, `st.py`, `dep.py`, `kc.py`).

## 1. Market or code: the market

Own count from the tick files (own decoder, own price step = the most frequent gap between price levels, no list and no context of the engine). A move = 5 % or more against the furthest print of the last 1 s (the print 1 s back included), moves of one side within 60 s are one. «fine» = step of the day before under 0.01 % of the price. LYNUSDT out. Second pair of columns: the same move against the print 1 s back, which is the engine's blow.

| day | any move, fine / coarse | engine's definition, fine / coarse | engine orders | engine fills |
|---|---|---|---|---|
| 1 - 18.12, a day | 16.8 / 76.6 | 11.8 / 56.4 | 74.2 | 28.7 |
| the same without 4.12 | 16.3 / 52.2 | 11.4 / 38.9 | 52.4 | 18.0 |
| 19.12 | 6 / 27 | 3 / 19 | 22 | 5 |
| 20.12 | 5 / 22 | 3 / 16 | 19 | 4 |
| 21.12 | 5 / 48 | 3 / 36 | 39 | 9 |
| 22.12 | 5 / 38 | 1 / 25 | 26 | 6 |
| 23.12 | 6 / 40 | 3 / 30 | 34 | 9 |
| 24.12 | 4 / 33 | 4 / 22 | 26 | 3 |
| 25.12 | 2 / 11 | 1 / 10 | 10 | 1 |

- **Nothing is lost.** 19 - 25.12: 252 moves, 176 by the engine's definition, 175 of them have an order (the 176th order is a second blow inside one long DIAUSDT move on 23.12). The one without: RONINUSDT 25.12 23:54:48 UTC, +7.3 %, coarse step. The list's window needs 11 min of tape after it, so a first blow after about 23:49 of the last day is dropped until 26.12 is in the store.
- The other 76 (names below) moved 5 % between two prints inside the second, not against the print 1 s back. All lie inside a window that ran.
- **The ticks are whole.** High and low of all 13 260 coin-days of 30.11 - 25.12 I could fetch equal the exchange's daily klines (5 coins with Chinese names not fetched). Every one of the 515 crypto perpetuals trading now has 19 - 25.12; none was listed since 18.12.
- **The step is right.** Own step = the engine's on 3 605 of 3 605 new coin-days, and = `exchangeInfo` today on 515 of 515.
- **Fills are right.** Followed on the ticks: of 114 orders taken back in the week 1 had a matching print beyond its price before its end (34 of 1 990 before; a print in the arrival millisecond, a post-only refusal).
- **Why so few.** Fine blows: 18 in the week; the 73 windows of 1.10 - 18.12 have 26 to 224, median 75. Fine fills: 2 of 18; before 5 to 96 a window, median 32. All orders 176 and fills 37 are not a record: 6 and 5 of the 73 windows have fewer, all with a fill share near this one's 21 % (the windows that start on 16 - 20 November: 152 - 162 orders, 32 - 34 fills).

## 2. Gate: holds

- Engine lots before 19.12 equal line by line: 1x on four grids (1 325 / 1 323 / 1 317 / 1 318), 2x on grid 0.
- Reader lots, own diff: 1 625 against 1 625, none added or gone, 18 differ, all 18 with no book on both sides. In the reinvested counts the sizes move with the deposit, as the text says.
- Order: the reading was committed 26.12 13:28 UTC (a33ccd466); the first tick file of the new days was asked for at 13:31, the engine ran at 13:43.

## 3. Numbers: hold

Recomputed from the reader's lots, and from the index the site serves; the served rows equal the reader's grid 0 on every trade, all five countings.

| «Мелкий шаг» 1x, no reinvestment, grid 0 | $ | trades | won % | drawdown $ | Sharpe |
|---|---|---|---|---|---|
| 19 - 25.12 | 12.8 | 2 | 100 | 0 | 7.22 |
| 1 - 25.12 | 117.7 | 105 | 56.2 | 30.6 | 7.40 |
| 1.10 - 25.12 | 954.0 | 411 | 56.4 | 52.4 | 9.53 |

«4 мс»: 6.1 / 100.7 / 657.9 $ on 9 / 104 / 376 trades. The week among 73 windows: 6.8 % had less $, none had fewer trades (fewest 5). `wk-step.pre-week` (412 trades) and `wk-line4.pre-week` (367) are kept, both to 18.12. The served page equals the branch's `index.html`.

## 4. Reinvested, leverage 2: right

1 - 25.12: -491.7 $ on 107 trades, drawdown 1 724.2 $; the served index gives the same. The deposit is 7 004 $ on 1.12 and 6 513 $ after 25.12; `dep_usd` of every lot equals 500 $ + the closed results before it. It is grid 0; the other three give -48.9, -33.5 and -255.1 $.

## 5. Texts

1. **`week-dec25.md`, «Why two trades», is false in two places.**
   - «the coins that blew on 20 - 25.12 had a step of 0.012 % and more»: 7 coins with a step of 0.005 - 0.010 % blew 15 times on those days (CTR 5, POWER 3, CAP 2, MAGMA 2, BTW, INIT, ZEST). The engine made 15 orders: 12 were taken back at the end of the wave, 3 were not sent, none filled. Only the coins that **filled** had 0.012 % and more.
   - «unchanged over the month (checked on 9 of the coins)»: the run's own `ctx-db.log` says 41 coins changed their step in December, all to a finer one, 8 of them on 23.12 (JCT and TAC among them). This raises the number of coins the book may take.
   - Proposed: «Blows of 5 % and more on coins with a step under 0.01 %: 18 in the week (26 - 224 in the 73 windows before), 2 filled; on 20 - 25.12 15 orders on 7 coins, none filled: 12 taken back at the end of the wave, 3 not sent. 41 coins got a finer step in December, none a coarser one.»
2. **`kb/task/TK-1125.md`, «Next»**: «20 - 25.12 no trade in the first book (coarse price steps)» repeats the same false reason. Proposed: «(15 orders, none filled)».
3. **`В-380.md`** says that the trades go on the site but quotes only the first phrase; add «и на сайте обнови». The meaning is otherwise not wider than the words.
4. **`week-dec25.md`, «Data»**: add that a first blow in the last 11 minutes of 25.12 is not read (1 case, RONINUSDT).

No verdict and no word on the week in the texts: right. `kb.py check` on the branch: 0 errors. CI on ab2397709: GC and Quality completed with success.

**Scope vs owner words:** the days up to yesterday, the statistics and the site; nothing more was run.
**Speed first:** the whole count of 25 days x 515 coins took 40 s on 6 threads, the orders followed on the ticks 15 s; no engine pass was repeated.

## Moves of 5 % within a second without an order, 19 - 25.12 (UTC, * = step under 0.01 %)

ALCH +6.1 20 14:00:35; ALPINE +5.0 19 04:40:22; ALPINE +11.2 20 22:32:09; AGT -7.6 21 13:51:36; AGT -5.1 21 15:36:52; AGT -5.3 23 06:14:06; AGT -10.0 23 06:22:22; ARPA -5.7 24 10:07:14; ARPA +9.1 24 13:27:16; ASR +8.7 22 20:25:49; AWE +8.0 21 15:43:39; BLUR +6.1 24 10:42:12; BLUAI +5.3 20 14:00:36; BLUAI +5.1 22 04:04:08; BTR +8.6 22 08:25:14; CAP -5.1 19 07:56:36; CAP +6.6 24 18:40:35; COOKIE -5.2 22 22:21:56; COOKIE +5.6 22 22:17:43; CTR -5.3 21 05:49:24*; CTR -6.4 25 02:44:16*; CLO +5.5 25 22:51:20; DIA -5.4 23 06:52:53; DRIFT +16.2 21 09:11:53; FHE +6.7 19 22:37:54; BTW +5.3 20 18:59:33*; GPS -6.3 19 10:42:54; GRIFFAIN +5.0 21 09:16:23; GRIFFAIN +11.8 23 16:36:14; HAEDAL -7.7 22 10:06:35; HOME +5.2 21 09:54:31; IRYS -6.6 21 13:35:03; JCT +11.0 21 12:02:25; JOE -5.8 24 04:49:06; JELLYJELLY +5.0 19 19:37:54; KOMA -6.0 22 13:33:51*; KOMA -6.3 23 16:37:33*; KOMA +6.2 23 16:37:33*; LUMIA +7.8 20 22:32:28; LUMIA +6.0 22 11:43:20; MAGMA -9.7 21 07:51:47*; MAGMA -5.5 22 23:08:05*; MANTRA +9.7 24 04:00:10; NEWT -6.9 22 18:58:43; NEWT +5.1 23 11:35:53; ON -6.0 23 04:17:52; PORTAL -6.9 23 21:52:28; PORTAL +9.5 23 21:54:26; PROM -5.4 24 21:27:16; RESOLV +9.5 21 03:56:46; RESOLV +7.6 21 06:06:10; RESOLV -5.0 22 19:27:51; RESOLV +5.0 22 19:08:17; RONIN +7.3 25 23:54:48; SAGA +6.6 24 04:00:10; SONIC -9.8 19 19:38:53; SONIC -6.4 19 19:43:24; SONIC -6.0 20 09:00:54; SOON -6.6 21 13:35:02; STAR +5.9 23 12:08:31; TAC -5.9 21 01:33:09; POWER -6.3 19 15:05:26*; POWER -7.4 19 15:07:36*; POWER -6.6 20 11:46:14*; POWER -7.4 22 18:13:02*; POWER +6.5 22 18:13:02*; POWER -5.1 23 11:38:02*; TAKE +6.7 20 15:58:30; TNSR +22.7 24 04:00:10; TOWNS +5.2 22 21:44:09; TOWNS +5.3 22 22:04:05; TRUST +6.4 19 04:02:06; VELVET -5.0 24 12:53:50; WAXP +6.6 24 04:00:10; ZEST -7.3 19 03:31:46*; `我踏马来了` +5.6 22 17:31:14; `我踏马来了` +5.6 23 14:20:36

RETURN t3/tk1125-week-dec25 ab23977099508277f2f0a0b326dcc748e6330cc7
