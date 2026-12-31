# TK-1129 M8: the replay of the bot beside the backtest's rows

**Outside the named differences, one exit is left** (TRUUSDT, 14 April, the same print case on all four grids). 28 December and 4 December: none on any grid computed. No fault of the core showed in these rows. A check of code, no trading conclusion.

Core: `t3/tk1129-loop` @ 6f08c2467. Version 4, 4 ms, x1, brake off. Days 14 April, 4 December, 28 December 2026. Run: `bot/replay/compare.sh` (6 to 18 s a day and grid, 6 threads).

## Rows

Each cell: engine / bot / equal / named / **unexplained**. $ = the lots filled on both sides; «sized» = the bot's $ at the engine's lot size.

| day, grid | sends | fills | exits | named (number: rows) | $ engine | $ bot | sized |
|---|---|---|---|---|---|---|---|
| 28.12, 0 | 27/26/20/7/**0** | 12/11/11/1/**0** | 17/20/11/6/**0** | 3:1, 9:2, 11:2, 12:3, 13:6 | 47.98 | 60.97 | 60.97 |
| 14.04, 0 | 47/47/26/21/**0** | 22/22/22/0/**0** | 29/40/15/13/**1** | 7:2, 9:3, 12:10, 13:19 | 24.49 | 32.18 | 32.18 |
| 14.04, 250 | 22/22/22/0/**0** | 22/22/22/0/**0** | 29/40/15/13/**1** | 9:3, 12:10 | 24.07 | 31.97 | 31.97 |
| 14.04, 500 | 22/22/22/0/**0** | 22/22/22/0/**0** | 29/40/15/13/**1** | 9:3, 12:10 | 25.24 | 32.97 | 32.97 |
| 14.04, 750 | 22/22/22/0/**0** | 22/22/22/0/**0** | 29/40/15/13/**1** | 9:3, 12:10 | 24.25 | 31.97 | 31.97 |
| 04.12, 0 | 54/55/28/27/**0** | 23/19/16/8/**0** | 32/35/17/16/**0** | 1:6, 6:3, 7:1, 11:10, 12:6, 13:25 | 59.84 | 69.27 | 55.81 |
| 04.12, 250 | 23/24/22/2/**0** | 23/19/16/8/**0** | 32/35/17/16/**0** | 1:6, 6:3, 7:1, 11:10, 12:6 | 75.39 | 84.29 | 71.33 |
| 04.12, 500 | 23/24/22/2/**0** | 23/19/16/8/**0** | 32/35/17/16/**0** | the same | 47.51 | 56.32 | 43.40 |
| 04.12, 750 | 23/24/22/2/**0** | 23/19/16/8/**0** | 32/35/17/16/**0** | the same | 56.19 | 65.21 | 52.15 |

Refused sends: 1 = 1 (14.04, grid 0), none elsewhere. Grids 250 / 500 / 750: the engine's stored files hold lots and no send table, so only filled sends are compared, their size from the prices; **28 December has no stored lots for these grids: not computed.**

Named: 1 the engine's print cap; 3 no room at the send; 6 LYN / BABY; 7 exactly 2 % or 5 % that `f64` misses (R1); 9 the stop armed by our print, sale before the news of the fill; 11 1 s of life on a still coin; 12 a stop's sale, one engine row beside the bot's limit, market and take pieces (16A.12); 13 the engine's stored send size from the blow's per cent rounded to 3 decimals (not in `launch.md`'s list: found here).

## The one exit outside the names

TRUUSDT long, 14 April: fill at ..007. A print crosses the stop at ..285 (0.007398), the limit at 0.007399 reaches the exchange at ..289, buyers trade at 0.007414 at ..296: the bot sells at 0.007399. The engine (9A) judges the limit by the first **sell** print after arrival (..325, 0.007423) and books a market sale at 0.007420. Right for the robot: the bot (16A.12, a resting limit is filled by the buyer who comes first). The engine's form is the backtest's.

## Where the $ differ (grid 0)

- 28.12, +12.99: one lot gives +12.66 (TAKEUSDT, name 9): our stop sells 7 ms after the fill at 0.04769, the engine 8 ms after at 0.04524. One millisecond on a jumping book: not a skill of the bot.
- 14.04, +7.69: name 9 on two 我踏马来了 lots and BLESS, +4.91; name 12 on 币安人生, +3.30.
- 04.12, -4.03 at the engine's size: AWEUSDT -3.36 (name 12).

## Old core (5ecf46eef) → this core: only the rows that moved

No count moved. Four exits on grid 0, each 1 to 3 ms later at a better price; 6f08c2467 moved nothing against 4a7e664ee.

| exit | ms (last three) | price | bot's $ of the day |
|---|---|---|---|
| 28.12 TAKEUSDT | 276 → 279 | 0.045993 → 0.047695 | 52.19 → 60.97 (both rows of 28.12) |
| 28.12 MAGMAUSDT | 279 → 281 | 0.944559 → 0.944609 | |
| 14.04 BLESSUSDT | 946 → 947 | 0.022368 → 0.022497 | 28.00 → 32.18 (both rows of 14.04) |
| 14.04 我踏马来了USDT | 844 → 847 | 0.009171 → 0.009255 | |

## Speed: one day of the whole market through the loop, one core

All coins in time order, one `Bot`, the simulator as exchange, no book reads, no network.

| day | coins | events, warm-up in | loop, s | of it the bot, s | events / s | busiest second by work |
|---|---|---|---|---|---|---|
| 28.12 | 515 | 45.4 M | 16.7 | 13.6 | 2.7 M | 4.3 ms of 1 000 |
| 14.04 | 538 | 80.7 M | 24.7 | 20.7 | 3.3 M | 4.0 ms |
| 04.12 | 522 | 100.2 M | 30.3 | 24.2 | 3.3 M | 8.2 ms (most events: 25 898 in 5.1 ms) |

## Where the replay is not the spec

- The price step is the 80 % step of D-1, not `tickSize` (16A.2).
- Market exits walk the book at the whole size, as the engine prices them.
- The refused list is keyed by send = arrival - 4 ms.
- Newer commits of the loop branch after 6f08c2467 (the account's word) are not in.

## The dry run beside the backtest (step (a) of the ladder)

On srv: `bash bot/replay/day.sh <alpha-bot-replay> DATE` (env `REC` = the record, `LOAD`, `OUT`, `COUNT`). It replays the archive day (version 4, grid 0, 4 ms), makes the engine's rows, writes `live.txt` and `replay-engine.txt`, adds one line a day and build to `COUNT` (default `REC/dry-count.tsv`, beside the record). `alpha-bot-replay total --count F` adds the lines up: live sends, how many count toward 100, how many are left, «STEP (a) STOPS» on any unexplained. It prints no $ and downloads nothing. It needs from the new-day chain: `store/` with DATE and the day before, `rows/tables/{sends,lots}-*` covering DATE, `pass/all/sn/p0/blow-orders.tsv`, `pass/list1.tsv`; else «DAY NOT LOADED».

- **31 December on** is closed: `run` / `engine` open one date only with `--live` and `TK1129_DRY_DAY` (set by `day.sh` for its own calls). The chain's `env.sh` still ends at 30.12: the chain cannot load 31.12 until its owner widens it.
- **The bot's word explains nothing by itself.** A live refusal where our replay sent (or the reverse) is unexplained unless the reader finds the reason: room counted from the open lots, no whole day before (store), busy (the lot is open in our replay too), LYNUSDT `NotCrypto` (live never trades it). `NotCrypto` on any other coin stays unexplained.
- **Not listening** is judged by the record's clock: down, 1 040 s after a start or after lost prints of the coin, a silence, the 240 minutes of an off-list long. A send equal to the backtest's made while the record says down or warming up is unexplained.
- **Names are held to bounds.** 1: the size. 9: from the fill to the engine's exit, a printed price. 12: the last piece within 150 ms, prices printed since the fill. Every bot exit: not before its fill, not over the lot, a market exit at the price of its ms (the print, or walked through the replay's books), any other at a price printed in the 150 ms before it.
- **The two cores are not one build:** the live binary also takes past closes and trades crypto perpetuals only.
- **The count of 100** starts at `1798750172441` ms, build `f3b11dabf` (`live.md` on `t3/tk1129-join`).

### Spoils (`alpha-bot-replay spoil`, the stored rows of three days)

Unspoiled: replay beside engine 0 / 1 (TRUUSDT) / 0 unexplained (28.12, 14.04, 04.12); the live record 0 / 0 on all three. All 9 refusal words on every send: every send unexplained (26, 47, 55; 54 of 55 beside the engine on 04.12). Sends while down / warming up / after lost prints: reported 7/6/5, 2/2/1, 43/35/1.

**Still not found** (28.12 / 14.04 / 04.12, not found of all):

| spoil | not found | why it passes |
|---|---|---|
| send ms shifted | 1 of 26 / 1 - 3 of 47 / 1 - 2 of 55 | `on2` / `on5` rows (name 7: the engine's ms may differ by 2 - 5), LYNUSDT (6) |
| send coins /2, x2 | 15 of 26 / 25 of 47 / 36 of 55 | unfilled sends: only the replay has a size there |
| send doubled or gone | 0 / 1 gone (ONUSDT) / 1 doubled (LYNUSDT) | a true room / LYN reason remains |
| fill ms (LYNUSDT) | 0 / 0 / 1 of 19 | the engine has no LYN row |
| exit price ±1 step | 9 of 20 / 25 of 40 / 18 of 35 | inside what the tape printed |
| exit price −1 % | 4 of 20 / 5 of 40 / 3 of 35 | inside what the tape printed since the fill (fast books) |
| exit ms ±1 to ±50 | up to 5 of 20 / 17 of 40 / 15 of 35 | inside the windows of names 9 and 12 |
| exit ms +5 000 | 0 / 0 / 0 | found |
| exit coins /2, gone | 0 / 0 / 1 (LYNUSDT, no book) | no engine row |
| lot sold 1 % worse | 2 of 11 / 3 of 22 / 0 of 19 | inside what the tape printed |
| lot exits +8 ms | 0 / 2 of 22 / 2 of 19 | inside the window of name 12 |
| lot's send marked `noroom` | 6 of 11 / 4 of 22 / 1 of 19 | the counted room really is full |
| live price ±1 step beside the engine | 0 / 1 (BULLA, 7) / 1 (LYN) | found beside the replay |
| live size /2 beside the engine | 1 / 4 / 2 | names 7 and 13; found beside the replay |
| live send doubled, gone beside the engine | 0 / 0 / 1 (LYN) | found beside the replay |

A market exit is priced by the book of its ms; without a book store it is held to the prints alone and a crash exit (up to 1.4 % below them, measured) reads as not printed.

**Made record of 28 December, `day.sh` end to end** (measured; the replay's sends written as a record, one taken out, one price moved, hour 17 down): both found unexplained, 8 sends of the hour not listening, lot rows equal; 17 counted, 83 left. 18 - 25 s (12 s before books and lot rows).

