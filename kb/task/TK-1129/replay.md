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

On srv: `bash bot/replay/day.sh <alpha-bot-replay> DATE` (env `REC` = the record, `LOAD`, `OUT`, `COUNT`, `BUILDS`, `ARCHIVE`, `START_MS`/`START_BUILD`/`START_WHY`). It replays the archive day (version 4, grid 0, 4 ms), makes the engine's rows, writes `live.txt` and `replay-engine.txt`, adds one line a day and build to `COUNT` (default `REC/dry-count.tsv`). It prints no $ and downloads nothing. It needs from the new-day chain: `store/` with DATE and the day before, `rows/tables/{sends,lots}-*` covering DATE, `pass/all/sn/p0/blow-orders.tsv`, `pass/list1.tsv`; else «DAY NOT LOADED». 31 December on: `run` / `engine` open one date only with `--live` and `TK1129_DRY_DAY`; the chain's `env.sh` is another branch's.

### Every word of the record that can take a send out of the count, and its proof (the test plan)

| the record says | taken as | proof outside the record | without it |
|---|---|---|---|
| `send`: coin, side, stamp, `extreme` | the send | our replay's send: coin, side, ms, **extreme with extreme** (`ext:`); an engine send our replay lacks: the order's price made from that extreme | unexplained |
| the send itself, made | equal | 16A.5: the open lots of **our replay** (of the sends the bot made) + the order ≤ 500 $; `live.txt` prints «room tried N times: M sent over it» | unexplained |
| `rows-`: the order's price of a send | equal | our replay's order price. With the day's tick file the price must be `toward_extreme(extreme, tick)`, however near ours (after a change inside the day: the new tick); one step off and so = named «today's tick, one step». Without the file a price off ours is named where it is the one by the day's grid of the prints. The file itself is held to the store's prints (`grid.rs`): under 5 % of a coin's prints off it = a remark (strays, at most 2.55 % on twelve days); changed by the exchange at HH:MM = named; else unexplained; finer than the day's grid = a remark, and the price is held to the grid; the settlement burst that ends a delisted coin's day is left out of the reading | unexplained; no `send` row of the send = unexplained; a day with no file says so in its line of the total |
| `Sized`: size of 8.1 | equal | our replay's size (7 and 13 for the engine) | unexplained |
| `Sized`: sent $ (`--money [--order-usd N]`; `day.sh` always passes `--money`) | equal | the size of 8.1, or the flat order; no line = unexplained | unexplained |
| refused `NoRoom` | named | the open lots of **our replay** (of the sends the bot made) + the order > 500 $ | unexplained |
| refused `Busy` | named | our replay refused `Busy` at that ms and holds that lot open | unexplained |
| refused `NotTraded` | named | the store has no whole day before | unexplained |
| a blow on a coin of `LEFT_OUT` (В-409), whatever the live core says | named by the coin | the name; a live send on such a coin is unexplained | - |
| the same word as our replay | refused alike | our replay | unexplained |
| `Off`, `Late`, `Blind`, `Gap`, `WaveOver`, `TooSmall`, `NotOurs` alone | nothing | none | unexplained |
| `hole` line with `from=` … `to=` (the joined program, one line per closed hole) | «hole proven», not listening: [`from_ms`, `to_ms` + 1 040 s), that coin | the archive (`ARCHIVE`, `trades` or `aggTrades`) holds both ends with the same id, ms, price, and ids between them; `lost` = their count; the bot's own prints hold none of them. Under the same 10 % | unexplained |
| `hole` line «N ids lost» (the old form, which the running build f3b11dabf writes) | not listening | the archive's ids fall between two of the bot's own prints of one window around it | nothing |
| `silences` count | not listening | the store: no coin printed for 1 s within that minute | nothing |
| «no coin open», census `open` | nothing | none | unexplained |
| `rows-`: fills and exits | not a proof of anything | a lot not sold out where our replay sold it, or an hour later, is its own unexplained line | |
| `start`, `unit stopped`, a quiet log (down, 1 040 s warm-up) | not listening | **none exists**: a send made while the record says so is unexplained; the share is printed and a day over 10 % not listened does not count | |
| 240 minutes of an off-list long | not listening | the coin off the list (our replay); the start is the record's: under the same 10 % | unexplained |
| `commit` of the `start` line | the build | `builds.tsv`, the builds of one trade code; older `start` lines are read for a program up for days | not counted; the total says «STEP (a) STOPS» |
| a line of `sends-` or `events-` the reader cannot use: cut short, another first word, a stamp over 60 s from the time it was written, a send of no neighbour day | nothing | none; `live.txt` prints lines read and used | each is unexplained |

**The count** has its start in `COUNT` itself (`start<TAB>ms<TAB>build<TAB>why`; `alpha-bot-replay start` adds one, the old lines stay). `total --count F --builds B` sums from the last start, named builds only: per day the sends not listened to and their share, the sends that count toward 100, what is left, «STEP (a) STOPS» on any unexplained or a build not named. A new start does not wipe what was before it: «a count was closed with N unexplained» and «day D left out» (no line of any count) are printed.

**Exits are held to bounds** (they are not counted in step (a)): a take or a stop's limit at its own level (`ref:`, `ext:`, the fill) in a ms where the tape met it, a market exit at the price of its ms; name 9 = sold before the news of the fill and the engine at exactly 8 ms; name 12 = the last piece within 150 ms.

### Spoils (`alpha-bot-replay spoil`, the three days replayed again with `ref:`/`ext:`; 28.12 / 14.04 / 04.12)

Unspoiled: replay beside engine 0 / 1 (TRUUSDT) / 0 unexplained; the live record 0 / 0 on all three; the rows as the stored ones, flags apart.

The made record keeps the 500 $, as the program does.

**Room and price** (measured, 28.12 / 14.04 / 04.12). The program that keeps the room: 26 / 46 / 41 sends, room tried 0 / 1 / 14 times, 0 unexplained, also 0 beside the engine. The program that never keeps it: 0 / 1 / 15 sends over it, each unexplained. The order's price one step up, one step down, no `rows-` file, one send's row taken out: every send found (26 / 46 / 41), each time. On 28.12 the room is never tried. The 13 sends of the real record stay equal, every line of it used.

The lists below were measured at a5f7d95e8, whose made record also sent over the room; they are not run again on this head, apart from the claims of all sends gone (a silence, a hole line a coin, «no coin open»), the `Sized` harms and the first lot never closed: nothing cleared. A day's store is now read once for the silences: those claims with the rest of that block take 23 / 53 / 18 s a day at a load of 20.

Reported unexplained, every send (26 / 47 / 55): all 9 refusal words (54 of 55 beside the engine on 04.12); no send made all day under a silence each 15 min, a hole line a coin, «no coin open» each minute; no `Sized` line, sent ten times, sent half (with `--money`). First lot never closed and every later send refused `NoRoom` (24 / 33 / 26 sends): 25 / 34 / 25 lines unexplained, one of them the lot itself; on 04.12 two of the 26 are cleared because our replay's own lots fill the 500 $. Sends equal to the backtest's made while down / warming up: 7/6, 2/2, 43/35. Found on every lot (LYNUSDT on 04.12 apart): all sold 1 ms after the fill, exits 1 / 5 / 20 / 200 ms late and 5 ms early (1 ms and 20 ms: one lot missed on 14.04), stop 0.2 / 0.5 / 2 % farther and 0.5 % nearer, price 0.2 % / 1 % worse.

**Holes claimed** (a hole line over every send, the send removed; the archive made from the store's prints, its ids = a print's place in the day). As the archive has it: every one proven (26 / 47 / 55), 0 unexplained. Each of the 9 harms (either end's id, ms or price shifted, span doubled, no id between, the line on another coin): 0 proven, every send unexplained. The rows below are the hole line's.

**Still not found** (not found of all; $ = the whole sale value of the lot's rows that moved, not a loss):

| spoil | not found | worst $ | why it passes |
|---|---|---|---|
| hole line with a harmed id / ms / price, span, coin, or no id between | 0 of 26 / 47 / 55 | - | - |
| a made-up hole whose two ends are true prints of the archive | all (reads as proven) | the send's whole order | only the bot's own prints and the 10 % limit tell it from a true one |
| send ms shifted | 1 of 26 / 3 of 47 / 2 of 55 | - | `on2` / `on5` rows (name 7), LYNUSDT (6) |
| send coins /2, x2 | 15 / 25 / 36 | - | unfilled sends: only one side has a size |
| send gone or doubled | 0 / 1 (ONUSDT) / 1 (LYNUSDT) | - | a true room or LYN reason remains |
| fill ms | 0 / 0 / 1 of 19 (LYNUSDT) | - | the engine has no LYN row |
| one exit row's price ±1 step | 6 of 20 / 15 of 40 / 9 of 35 | one step | within a step of the level or of the ms's market price |
| one exit row's ms ±1 - 50 | up to 2 of 20 / 6 of 40 / 5 of 35 | 0 (price unchanged) | the same price was met in that ms too, inside names 9 / 12 |
| exit coins /2, gone | 0 / 0 / 1 | - | LYNUSDT: no engine row |
| a lot of LYNUSDT, any spoil | 0 / 0 / 1 of 19 | 219 | the engine has no LYN row |
| lot's send marked `noroom` | 6 of 11 / 4 of 22 / 1 of 19 | 376 / 339 / 219 | our replay's lots really fill the 500 $ |
| live price ±1 step beside the engine | 0 / 1 / 1 | one step | name 7 and LYN; found beside the replay |
| live size /2 beside the engine | 1 / 4 / 2 | - | names 7 and 13; found beside the replay |

**Made record of 28 December, `day.sh` end to end** (measured, 18 s at a load of 7): the send taken out and the price moved found; hour 17 down, 8 of 27 sends not listened to, 29 %: the day does not count; lot rows equal.

**The real record of 31 December** (read only; the archive is not out, so «our replay» = the program's own lot rows with each send's blow added, no store): 13 sends from the start, 13 equal, 33 of 33 lot rows equal; the 27 refusals it logged after the start have nothing to stand beside there. **The 697 hole lines of 31.12 prove nothing:** the running build f3b11dabf is the count's first build and writes the old form, and no archive can show the ids it lost without its own prints around them. 7 blows it refused `Blind` after the start stood on such a line (C98, XVS, FLUX, TAU, SKL, FIDA): wherever our replay sends there, the line is unexplained. **The count gets a new `start` with the joined program's build**, which writes the new form; that build goes into `builds.tsv` then.

**Open for step (c):** the cut beside a thin book is not held. Where our replay sends less than the full size (28 of 128 sends), a live «sent in full, `beside_book: None`» is «equal», with `--money` too. The dry run has no book.

## The live day beside the backtest (real money, `t3/tk1129-live-day`)

One command on srv, when the day is loaded: `REC=/root/bot-page/run/live bash bot/replay/day.sh <alpha-bot-replay> DATE`.

- A record with no `sends-` file is the real account's: a send = the lot's own `send` row of `rows-`, its extreme and order number from the
  `Bounce .. Ok` note. Every order is flat (`ORDER_USD`, 20): the size of 8.1 is not asked of it; the room is one flat order a lot our replay
  holds, in `max_out_usd` 420 $. The count is `OUT/../live-count.tsv`, from the first live start (1.01 12:20:34 UTC); nothing is written into
  the pulled record.
- Builds, restarts, warm-up after each start and the left-out list in force are read from `events-`, as before.
- A coin a run named in a `Mode` alarm is named «the account refuses the coin» (BULLAUSDT). The alarm names one coin a run, the first:
  a second such coin stays unexplained.
- `live.txt` gets «== live orders beside the backtest»: for each live order and each backtest order the fill and each exit (the third, the rest),
  ms, price and the name of the exit; the counts: filled there / not here, filled here / not there, price, time, exit kind, own stop. Same time =
  within 20 ms, same price = within 1 bps. The backtest = the engine's rows; its last exit is named by our replay where the stored row does not.
- `alpha-bot-replay troubles --rec /root/bot-page/run/live --log /root/bot-page/run/live.log`: coin, what, how often, what repairs it.
- Try without a loaded live day: `tools/p42/tk1129/liveday/made-live.sh` (31.12 dry record in the live form).
- A comparison only: days from 1 January choose nothing.
- After the verifier's RETURN of 2 January: an order sent here and not there is «sent here, not there» whether it filled or not; a fill of
  another share of the order is «filled in another part»; `restart` / `guard` / `silence` are «exit kind» against an unnamed backtest
  exit too; a note `sent: Ok` with no `send` row and two `send` rows of one blow are unexplained; «240 minutes» only where the bot's own
  note is `Blind`. The page's day row brings the backtest's $ to the bot's order.
