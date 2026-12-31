# TK-1129, verifier: the hands, second reading (`bot/hands`, `bot/net`, `bot/wire`) @ d9b832b17 (`t3/tk1129-hands`)

**RETURN.** In about 6 000 entries of made time no number arrived twice, no entry was above the size given, and every walk ended flat. What is new (the resting stop, the countdown, the late-order refusal) fails without a word when REST or the clock fails. Nothing was repaired. No key, no request to the exchange but its public pages.

CI of the full SHA is green (GC 53036170895, Quality 53036170923). Tapes: `kb/task/TK-1129/hands-2-probe.rs.txt` (made time; how to run it is on top), output `hands-2-probe.log`. Not read: `bot/guard` and the change of `bot/src`. The steps are my judgement: (a2) drill of one coin at 20 $, (b) 20 $ orders, (d) 500 $.

## What holds

- **Money.** Nine walks of 98 - 699 lots, 700 entries each (order road or REST failing 1 - 5 %, stalls up to 6 s): a number twice 0, largest entry 19.9904 $ of 20 $, coins left 0. 1 289 requests came too late and were refused, none taken.
- **The stop beside a sound REST.** First fill in two pieces, 0 - 900 ms apart: one stop, at 0.9 x the first price (S1). Both sides of a coin: two stops, each cancelled with its own side (S6). It fires beside our close: flat, no close too many (S8). A restart: the old stop goes when flat, also with no state file (S7). 8 coins, 699 lots, REST 30 ms: bare 0, wrong level 0, left over 0 (w8).
- **Clock gate** (C3). Known within 2 ms: entries and closes sent. 2 ms + 1 ns: only closes. Nothing said for 120 s: entries closed, alarm.
- **Secrets.** `Debug` of keys, account, stream request and signatures is redacted, a refused upgrade prints its status only, no panic path holds a text of ours. The longest signed stop is 243 of 256 bytes (T1).
- **Allocations** after warm-up: 0, also with entries, the stop's step `rest()` and the countdown in the turn. The executor's own test never calls `rest()`; mine does (loop2).

## The ten old faults

| # | old | now | |
|---|---|---|---|
| 1 | a restart's close is sent once | 332 restarts flat (sound, -2010, 503, lost, 429), old entry filling at any ms of 4 s; average 6 - 8 s, worst 13; 429 for 60 s: worst 29 s, by the guard | cleared; new hole: fault 3 |
| 2 | an order may arrive 5 s late | 1 289 late ones refused -1021 | cleared; its price: fault 1 |
| 3 | a failing list without a pause | alone 1 round in 30 s; the stream cut each 2 s: 15; a strange fill each second: 30 | **half**: fault 4 |
| 4 | an old list opens entries over held coins | 0 at lists of 5 - 1 205 ms | cleared |
| 5 | a hanging list holds the connections | two threads, `real.rs:59` | cleared; the stop now waits behind the lists: fault 6 |
| 6 | a reply before its fill | 17 788 orders in random order of news: count wrong 0 (O6) | cleared |
| 7 | strange coins in mid-run | entries closed after 1 ms (with the fill) or 1.3 s (the position's word), alarm, open again after (O7) | cleared |
| 8 | an old order lifts the floor | 160 tries on 4 roads, 10 numbers: 0 (N8) | cleared |
| 9 | the clock back: no pulse, the guard fires | 40 jumps up to 1 h: longest silence 100 ms (O9) | cleared; with lots held: fault 1 |
| 10 | trades told again | 5 mixes up to 200 000 trades, id gaps 3 - 900 000, out of order: 0 (N10) | cleared |

## Faults, money first

| # | what happens | where | tape | blocks |
|---|---|---|---|---|
| **1** | **The clock jumps by over 1 s with lots held: every close is refused, and nobody says it.** 60 s, price 6 % against us: 286 - 316 closes refused -1021, all three sides still held, no alarm, pulses go on, entries open. At 0.9 s all is well. An entry is not held back either: after +0.9 s it lives 1 000 ms instead of 100. srv steps its clock only when chrony starts (`makestep 1 3`), so rare; the resting stop bounds it. | `wire/src/codes.rs:37` | K, C3 | (b) |
| **2** | **A pulse has 32 names, one for each open order and each held side.** The rest is cut in silence, and the guard takes the coin for a stranger's: it sold everything and the bot was off (18 coins with orders, 12 held). 17 held coins, 16 of them with a take resting, are enough; or 15 beside five fresh entries. | `hands/src/pulse.rs:24`, `lib.rs:1685` | P1, w7 | (b) |
| **3** | **A restart with 3 coins held while REST fails for 60 s**: no close, no pulse, no alarm, also when the state file knows the coins. Entries stay closed. Only a guard armed by the run before would sell. | `lib.rs:1669` | F1b | (b) |
| **4** | **After 429, 418 or 503 each coin's countdown is asked every second**, `Retry-After` ignored, no alarm, entries open: 1 coin 55 in 60 s, 5 coins 275, 20 coins 1 100 = weight 11 000 of 2 400. A ban of the address also stops the guard, which sells over REST. The lists' pause is wiped by a new stream or a strange fill. | `stops.rs:343-353`, `start.rs:119-122` | C2, O3 | (b) |
| **5** | **A lot keeps the stop of the lot before it.** REST gone for 2 s while A closes and B opens on the same side: B rests on A's level (90, its own is 86.4), or stands bare for its whole life when B opened below it; no alarm, also 60 s after REST is back. With a sound REST a side reopened inside the stop's own round trip rests on A's level too, in silence. If the stop is taken but its answer lost and the lot closes, it stands with no lot for good. | `stops.rs:112`, `216-240` | S2, S4, S5 | (b) |
| **6** | **A stop that is not placed is not always said.** 400: one try, alarm, bare for the lot's life, also for a plain -1021 or -1001. 401, 403, 429, 503 or no answer: asked each second, **no alarm** in 60 s. Its time is stamped before it waits behind the lists on one thread: lists of 600 ms, or 20 countdowns at 60 ms each, make it -1021. | `stops.rs:209`, `377-378`, `real.rs:59` | S3, S3b, C1 | (b) |
| 7 | **Leverage and margin**: wrong on a coin we know: alarm, nothing is ever sent, held coins are not closed, the bot goes silent, so an armed guard sells. But an **empty** list, or one without our coin, is accepted in silence. Read at the start only: a change by hand later is not seen. | `lib.rs:862`, `1429` | L1 | (d) |
| 8 | The 20 countdowns are signed in the deciding thread in one turn: median 0.9 - 2.3 ms in six runs, largest 5.1. A trade that comes then waits. 120 entries one after another in a minute: 240 settings = the address's whole minute, the lists wait 20 s. | `stops.rs:255-312` | C4, C1 | (d) |
| 9 | A restart whose quantity differs from the disk places no resting stop (two alarms, neither about the stop). | `stops.rs:183` | S7 | (d) |

Fault 5 and 6 in the walks, lots bare over 2 s · at a level over 1 % off · a stop with no lot over 15 s: REST failing 5 % (619 lots) 29 · 3 · 10, longest 332 s; 2 % (698) 9 · 1 · 6; 1 % (605) 5 · 0 · 0; order road alone failing 5 % (359) 0 · 0 · 0; REST sound at 150 ms (608) 10 · 0 · 0, longest 2.6 s.

**For (a2) nothing here blocks**, if a person looks on the exchange's page at the stop after each fill and each close, and at leverage and margin before the start: the bot is silent about both.

## The questions asked

- **Can the stop close a lot not its own?** Yes, at the old lot's level (fault 5): it is `closePosition`, so it takes whatever the side holds. Stay with no lot? Yes, 120 s and more. Leave a lot without a stop and without an alarm? Yes, by faults 5 and 6.
- **The countdown.** 20 coins at once: weight 380 - 520 a minute of 2 400, order count 0. It is switched off when nothing rests. Under a living bot it never ran out. With the bot dead it cancels everything of the coin on the plain road after 120 s: the entries, **and the take and the limit at the stop too**; the coins then have only the resting stop.
- **What the page says.** [`countdownCancelAll`](https://binance.github.io/binance-connector-js/classes/_binance_derivatives-trading-usds-futures.DerivativesTradingUsdsFuturesRestAPI.TradeApi.html): «Cancel all open orders of the specified symbol at the end of the specified countdown», weight 10. **It does not say whether algo orders are among them**; they have a cancel-all of their own (`algoOpenOrders`). Only a drill shows it. A new algo order counts 1 in the 10 s and 1 in the minute order limits; the bot's count does not hold it.
- **Speed**, frame in to the order's bytes written: the executor's loopback test, 2 000 orders, p50 / p99 in µs: 68 / 356, 71 / 197, 68 / 176, 65 / 197 at load 2.3 - 3.9. The page: 68 / 165, 67 / 144, 65 / 160 at load 1.8 - 2.3. So the median is confirmed; my p99 is higher on a busier machine, not split. Beside another's test on four cores (load 8 - 13): 97 / 2 474, 158 / 2 457, 124 / 250.
- With entries, `rest()` and the countdown in the turn (loop2, 200 orders, quiet): 73 / 137 and 67 / 121. `rest()` alone: 0.4 median, 3.1 at p99.9, up to 0.65 ms.

**Not checked:** anything on an account; the codes -4116 and -4130 on a page of the exchange; whether the guard's own reading of a stop is right (the other reader).

Scope vs owner words: «Проверяй спеку бота нового» - items 1 - 6 of the brief, nothing beyond; the faults of the core and the guard are the other reader's.
Speed first: 23 tapes and 9 walks in made time, run in parallel (2 min); builds by `tools/vps-check.sh` in a small workspace of three crates, 10 - 20 s each.
