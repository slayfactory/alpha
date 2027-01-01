# TK-1129 verifier: the guard and the core's change, second reading, 01.01.2027

**RETURN `t3/tk1129-hands` @ `d9b832b1744cca2d37074229bd83154a94426630`: G1 and G2 block (b).** Nothing here blocks (a2), one coin at 20 $. G3 - G6 block (d). CI (GC, Quality) is green on the SHA. `bot/hands`, `bot/net`, `bot/wire` belong to the other reader.

- **Scope vs owner words:** «Проверяй спеку бота нового»: `bot/guard` read whole, the diff of `bot/src` since `3ed09c65f`, 31 new tapes. No key, no request to Binance; its contract file of 31.12 and its documentation only.
- **Speed first:** made time 1 s, processes 29 s, TLS 43 s, 70 walks of 100 000 lots in two sets, each under 2 min; the days on one core beside them.
- Tapes: `kb/task/TK-1129/guard-2-tapes.rs.txt`. All figures are measured unless marked «read». Times count from the bot's last pulse.

## 1. What holds

**The promise** (made exchange; real TLS lines on the loopback, answers after 5 | 50 ms):

| coins held | last close, answer after 5 ms | after 50 ms | orders | weight, first minute |
|---|---|---|---|---|
| 1, long or short | 1.02 - 1.07 s | 1.11 - 1.13 s | 1 | 122 - 123 |
| 1, both sides | 1.02 - 1.09 s | 1.11 - 1.13 s | 2 | 123 |
| 5 | 1.03 - 1.04 s | 1.16 - 1.17 s | 5 | 127 |
| 20 | 1.08 - 1.13 s | 1.34 - 1.36 s | 20 | 142 |
| 20, both sides (40 positions) | 1.14 - 1.19 s | 1.60 - 1.63 s | 40 | 137, fired by the room |

- Coins left 0, sold twice 0, never an opening order. Weight and orders are from made time with a road of 10 ms; at 200 ms the weight is 337 at most and 20 lots end at 2.3 s.
- **The resting stop fires in the middle:** 372 runs, one each 5 ms: nothing left, last close 1.9 s at most. 143 closes met a side already sold and were refused `-2022`, harmless.
- An entry that fills while it sells: 387 runs, nothing left, 2.0 s at most. Five closes done but never answered: each side sold once.
- **The core's change does its work.** Sold by nobody's order: the old lot never ends (32 - 93 closes in the tape), the new one ends in 2.1 - 6.6 s. In the walk, lots with over 20 orders: 1 931 - 3 548 → 0.
- **Walk, 100 000 lots in each of the 8 worlds: 0 broken.** My 56 older tapes: the same answers but `q7`, which is now repaired; the loop's 8 rows are the same.
- **`dead()`** never gave up an order that still stood: 0 of 12 484 - 19 325 «unknown» deaths a world, with up to one false «unknown» in three. **`set_last_id`** only raises the number (read, `main_loop.rs:300`).
- **`Silent` each minute:** 10 min without an answer: 60 alarms, one a minute for each of 6 unsettled closes; answered: 0 in the next 10 min.

**The days, 28.12, 14.04 and 04.12, both versions: every row is the same** (1 331 rows, 57 lots), sends and exits unmoved; 621 of 626 bounces equal the research count's, as before.

## 2. S1 - S7

| # | then | now | |
|---|---|---|---|
| S1 | log on `/dev/full`: guard dead, 0 sold | 6 of 6 processes alive; the 3 whose closes were taken sold within 1.1 s | cleared |
| S2 | lists 503: 0 closes in 60 s; cancel unanswered: 0 in 10 min | sold at 1.03 - 1.04 s in both; but `Flat` with 2 orders standing | coins cleared, **orders not: G2** |
| S3 | 5 400 weight a minute, banned after 26 s | 1 401 at most in any 60 s after firing | cleared; a 429 / 418 to a read: **G3** |
| S4 | started again: knows nothing | beside a dead bot 3 of 3 sold within 1.2 s; fired stays fired | cleared; beside a **living** bot: **G1** |
| S5 | stopped 3 s by signal: 39 - 40 of 40 sold | 40 pairs (3 s and 1.2 s, both or the guard alone): 0 sold; the bot then killed: 40 of 40 sold | cleared |
| S6 | clock +1.1 s: fires; -10 min: `Well`, closes refused | fires nothing, `Well` stops, so the bot is fenced; **closes still refused** | half: **G5** |
| S7 | 33 orders of other coins hide a held one, all is sold | the same, at the second read | stands, blocks neither: name held coins first, each once (hands `lib.rs:1685`) |

## 3. The faults, money first

| # | what happens | where | blocks |
|---|---|---|---|
| **G1** | **A guard started again sells everything beside a living bot.** Three of 3 processes, within 1.2 s of its start. The bot's socket never finds the new guard: after the first refused send the system forgets the peer, so `peer_addr` fails and nothing is connected again (20 of 20 pulses `Gone`; also when the guard is replaced between two pulses). The bot does not hear `Fired` and, by `Gone`, is not fenced (read): **two sellers at once.** The writer's test gives pulses by a call, not by the socket. Repair: keep the path, connect to it. | `pulse.rs:133-139`, hands `lib.rs:1702` | (b) |
| **G2** | **`Flat` is said while an entry stands.** The list's coins are dropped when their cancel is queued, not when it is done. Two cancels refused (503 or 429) or three unanswered: `Flat` at 1.0 - 7.0 s, no list is ever asked again, the entry stands. It filled 97 s later in the tape: bought with no bot, sold up to 9 s after (it looks each 10 s). The bot's countdown of 120 s, if set, ends it. Repair: `Flat` only on lists asked after the last cancel's answer. | `lib.rs:442-456`, `547` | (b) |
| **G3** | **No close goes while the positions cannot be read**, though they were read a second before. Read unanswered at the firing: 3.0 - 3.1 s; exchange silent for 5 s: 6.7 s; 503 for 60 s: 61 s; one 429 with `Retry-After` 30: 31 s; 418 for 120: 121 s. One 429 to a **close**: that coin waits 31 s. `hands.md` says closes are never held. Repair: close from the last read; hedge mode refuses what is too much. | `lib.rs:460`, `347` | (d) |
| **G4** | **A sick disk or a starved machine stops the sale.** The mark is written and synced in the selling loop: the disk hangs at the firing, 0 sold until it is back (6 s tape). Turns longer than 250 ms put off the judgement of the silence each time, without end: a turn each 260 ms, 0 sold in 120 s; 4 ms of run in each 300, 0 in 10 s; a disk refusing each write after 300 ms, 0 in 12 s. Repair: a thread for the mark, one delay a pause. | `serve.rs:45-47`, `lib.rs:290` | (d) |
| **G5** | **A clock wrong by over 1 s: the guard can do nothing.** +1.1, +3, -4 s, -10 min: every request `-1021`, 0 sold in 60 s. The writer's test at -4 s passes because its exchange takes a stamp 5 s old while the request says `recvWindow=1000`. Repair: the exchange's time from the refusal's own headers or `/fapi/v1/time`. | `tapes.rs:48`, `lib.rs` `send` | (d) |
| **G6** | **The core: a stopped lot can wait without end.** After a true `-2022` an old word of the stream differs from right books; nothing but a counted list removes it. **No close goes for as long as the lists fail: 60 s → 60 s, 600 s → 600 s; before the change 50 ms.** A man is told once, at 1 s, never again. Needs three things together: a close silent for 3 s, the refusal, a failing list. Repair: wait 2 - 3 s at most, then send; a refused close costs nothing. | `exits.rs:1568` | (d) |

**Worst time a stopped-out lot stays open in the walk, ms, before → after the change** (p99.9 is 5.5 - 5.9 s in the first two columns):

| account | right answers | 1 wrong «unknown» in 10 | lists fail 60 s from the first `-2022` | sold by nobody's order |
|---|---|---|---|---|
| silent | 7 396 → 7 396 | 8 025 → 8 025 | - | - |
| when asked | 8 058 → 8 058 | 8 157 → 8 157 | 8 058 → 8 058 | 9 491 → 9 091 |
| polled | 8 200 → 8 747 | 8 277 → 8 747 | **8 200 → 64 345** (109 lots of 46 772 over a minute, was 0) | 9 790 → 9 390 |
| polled and the stream | 8 277 → 8 277 | 7 768 → 7 768 | **8 277 → 65 239** (60 lots, was 0) | 11 552 → 10 552 |

In that walk one send in 12 is refused `-2022` without cause. With true refusals alone: 2 and 4 lots of 46 000, was 0.

**Small, blocks neither.** A guard restored as fired asks 15 lists in its first second (no pace is set, `lib.rs:233`) and none for the rest of that minute. Twenty lots, every close refused: 400 orders in 10 s against the limit of 300. An answer that comes a byte each 1.5 s holds the read's lane: 0 sold in 40 s (`https.rs:13`, the wait is for each piece). The mark never written (disk full since the bot's start) and the guard killed: 0 sold. A full log pipe nobody reads: 0 sold, as `hands.md` says. The comment of `done` now stands over `alive` (`exits.rs:610`).

## 4. The guard's «limit»: a correction to the brief

«The step's room + 1 %» is not a price. It is how many dollars, at the entry prices, may be held before the guard fires (`lib.rs:224`, `388`). **A close is `MARKET` and carries no price** (`lib.rs:487`): 3 % or 10 % since the last known price change nothing, and such a move does not fire it (20 $ of 20 $: quiet; 40 $: fires).
The bound is the exchange's own, around the **mark** price: [a market order past it is refused or left unfilled](https://www.binance.com/el/support/faq/detail/360039707291). By the contract file of 31.12: 15 % at 392 of 517 contracts, 10 % at 83, 5 % or less at 20. A close refused goes again at each read, 120 a minute, as long as it lives; a part left is sold by the next read.

**Not checked:** a real refusal, 429 or 418; whether hedge mode takes a close under 5 $; name lookup that hangs; the real hands' process beside a guard started again (G1 used the bot's own socket code).
