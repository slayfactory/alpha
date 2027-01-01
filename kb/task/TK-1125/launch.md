# TK-1125: what a live robot of version 4 needs (28.12, brought to the measured road 29.12.2026; no order sent by this page)

Owner: «ну давай ещзе поищешь взлом для сокращения риска и наверно все будем думать над запуском в прод» · «ну давай сдеаем задержку 3 мс, что в целом тоже более менее реально» · «Ну вот видишь в любом случае быстрее чем ты планировал» · «меня интересует всегда просадка и риск ревард»

**In five lines.**
1. To launch: version 4, a third taken at +2.5 %, the brake, 1x, 500 $ fixed. Whole road 4 ms: fall 7.1 % / risk-reward 1.98 / 4 362 $ (February - July) | 7.1 % / 2.15 / 1 366 $ (1 October - 18 December), seen days, backtest. **2025** (29 June - 11 December, 166 days this strategy was not chosen on, read once): **9.09 % / 1.82 / 2 164 $, bad case 9.66 %** (§ The road).
2. **Plan by the row «as in life»** (the measured tail in it, a model): 7.4 / 1.91 / 3 997 | 7.2 / 2.04 / 1 165 $. October - December is cut to 0.921 for the choice made on it (`neighbours.md`, item 4; the ratio is of the 4 ms rows, carried over by arithmetic: the neighbours were not run as in life): **in 30 days 662 $ | 407 $**, the poorer and later range, **about 380 $ with 19 - 28 December in it** (nothing was picked on those days: 57.4 $ at 4 ms x 0.849 as in life = 49 $; 1 122 $ in 89 days, arithmetic); with the far stop of steps (c) and (d) about 620 | 395 (arithmetic). **Fall to plan with: 107 $ (21 %)**, not 7 %: one lot on a still coin can lose 57 - 64 $ at once (counted without the brake; with it 55 $ (11 %) as that day went, 83 - 90 $ (17 - 18 %) if the lot goes at full size).
3. A silent robot is the new risk: at the worst 60 s the fall is 36 | 14 %. A watcher after 1 s of silence holds it at 8.7 | 9.8 % (§ Guard).
4. The first real order (20 $) needs the core's M1 - M4 and M9, the market exits of M6, the fills of M7 and M8, the live `@trade` feed, signed orders, the account stream, close-all at a restart, the position check, filters, hedge mode and the daily replay; none is written (§2, §5).
5. Step (b) asks two counts: 14 of 20 promised in the first ms filled, and 20 of 30 promised within 4 ms. Open with the owner: five things (§6).

## The road: 4 ms is the main road of this page

Measured in AWS Tokyo on 29.12 (`delay-tail.md`, `spec.md` §16). Ms from the exchange's stamp of a print:

| leg | at 50 / 75 / 90 of 100 |
|---|---|
| news, raw `@trade`, one line, all prints | 1.65 / 1.91 / 2.22 |
| news in a crowd (300 prints and more in 24 ms of the coin) | 2.1 / 4.6 / 15 |
| order, one way (60 post-only orders, quiet minutes) | about 0.6 |
| the whole road | about 2.2 at the middle, 2.7 in a crowd |

4 ms is the middle with something to spare. **Not measured:** an order in a rush or at the touch, the robot's own work between the print and the send, the news of our own fill. The timed order ([timed-order.md](timed-order.md)) is **not run** (`В-398`): the robot's own log shows it at step (b). **The plan is the as-in-life row; 7 ms is the hard side.**

**One table: version 4 with a third, with the brake**; largest fall % / risk-reward / $ (500 $), seen days, backtest. 30 days = $ x 30 / 181 | x 30 / 79 (arithmetic).

| whole road | February - July | 1 October - 18 December | $ in 30 days | source |
|---|---|---|---|---|
| 2 ms | 6.5 / 2.16 / 5 639 | 4.8 / 2.45 / 2 092 | 935 \| 794 | `neighbours.md` |
| 3 ms | 6.0 / 2.01 / 4 944 | 5.0 / 2.32 / 1 685 | 819 \| 640 | `neighbours.md` |
| **4 ms, the main road** | **7.1 / 1.98 / 4 362** | **7.1 / 2.15 / 1 366** | **723 \| 519** | `spec.md` (after R5) |
| **as in life: the plan** (critic's model) | **7.4 / 1.91 / 3 997** | **7.2 / 2.04 / 1 165** | **662 \| 407** (442 before the cut of 0.921) | `delay-tail.md`, `spec.md` §16 |
| 6 ms (the page before; the fall of 8.6 % was drawn on it) | 7.8 / 1.86 / 3 469 | 8.0 / 2.01 / 848 | 575 \| 322 | `small-sticks.md` |
| 7 ms, the hard side | 9.0 / 1.76 / 2 922 | 6.4 / 1.93 / 832 | 484 \| 316 | `delay-tail.md` |

**2025 beside the 4 ms row** (29 June - 11 December, 166 days, read once 31.12 by PS-1575 as amended by PS-1579; PS-1578 and PS-1580 amend PS-1576 and set the order of the readings; registered figures, not the critic's replay: `clean-2025/4ms/read/sets.tsv`, rows G and 2, on branch `t3/tk1125-read-2025`; the charge before R5, which took 4 | 6 $ on the seen days; `tk1125-critic-2026-12-31-version4-2025.md`):

| 4 ms, 2025 | largest fall % / risk-reward / $ | bad case % | $ in 30 days |
|---|---|---|---|
| **version 4 with the brake** | **9.09 / 1.82 / 2 164** | **9.66** | **391** (x 30 / 166, arithmetic; not as in life) |
| without the brake | 16.42 / 1.89 / 2 655 | 18.90 | 480 |

- **The draws of 2026 understate a fall without the brake** (16.42 % is reached by 0 of 4 000 redraws of February - July's days, the critic's replay); with the brake 9.1 % came against 7.1 % seen by the same reader on both ranges (`clean-2025.md`, row G). The 7.7 % of February - July in `brake.md` and in the critic's replay is the site's counter on the same days, lots, coins, starts and post-only rule: one stop (TACUSDT long, 7 July 15:10 UTC) costs 1.43 $ less there, so the fall stands at 3.9 % and not 4.2 %, and the next order (279 $, a stop) goes whole and not at a half.
- 7 ms on these days is not read; on the seen days the 7 ms row left 67 | 61 % of the $ (2 922 | 832 against 4 366 | 1 372).

The 4 ms row is the row of a robot that waits: 2.2 ms of road (2.7 in a crowd) and at most 1 ms of waiting, under 5.0. That leaves 1.3 ms in a crowd for the robot's own work, not timed. A robot that sends at the first print 2 % back is another robot: 853 $ against 1 370.

Rows other than 4 ms were counted before the R5 charge repair (4 ms then: 4 366 | 1 372 $).

- October - December is the range where the stop's share, the exit and the window were picked (on version 1); version 4's six neighbours there give 1 264 $ against 1 372, 0.921 (`neighbours.md`, item 4; the rule was written before the run), so the $ to plan with are 1 264 at 4 ms and about 1 073 as in life (1 165 x 0.921, arithmetic). February - July needs no cut (+1.0 %). The other rows of the table are as run.
- The 2 and 3 ms rows passed the verifier's recount (`tk1125-verifier-2026-12-29-three-tops.md`); new lots filled in the first ms are 51 | 45 % of the $ gained from 4 to 3 ms and 58 | 85 % from 3 to 2, so the plan does not stand on them.

**1 - 28 December** (4 ms, `week-dec28.md`, counted before R5): brake 7.1 % / 1.54 / +231.3 $ / 164 trades; no brake 9.5 % / 1.56 / +297.3 $ / 164. 26 - 28.12 alone is one coin (MAGMAUSDT: 61.4 of 77.4 $).

**Unseen days** (August - September, 4 ms, no brake, read once; critic `tk1125-critic-2026-12-27-aug-sep-reading.md`): +1 340 $, fall 35 $ (7 %), risk / reward 1.72; as in life +1 182 / 34 / 1.67. **The fall to plan with is about 107 $ (21 %) without the brake (with it: line 2):** one still-coin long (ROBOUSDT, 4 September) loses 57.5 $, 64 by the book, and was left out only because the deposit was busy. Before the stop's repair.

## Guard of a silent robot (`delay-tail.md`, 4 ms lots)

A robot that stops sending leaves lots with no stop (`countdownCancelAll` cancels orders, **not positions**). Exits sold late, brake, fall % of 500 $, February - July | October - December:

| guard | fall at the worst silence, % | sound robot: $ lost (brake) | sound robot: fall % / risk-reward |
|---|---|---|---|
| none; silence of 1 / 10 / 60 s | 8.7 / 20.1 / 36.2 \| 9.8 / 13.5 / 14.4 | 0 | 7.1 / 1.98 \| 7.1 / 2.15 |
| **watcher**: a second process with its own connection and a heartbeat, sells after 1 s of silence (the row of 1 s above; its own road and a false alarm are not counted) | 8.7 \| 9.8 | 0 | unchanged |
| far stop at the exchange, 1.5 stop distances | 8.4 \| 9.9 | 14 \| 10 % | 7.5 / 1.72 \| 7.6 / 1.88 |
| far stop, 2 distances | 8.7 \| 11.0 | 7 \| 3 % | 7.5 / 1.78 \| 6.1 / 1.99 |
| far stop, 3 distances | 10.6 \| 8.4 | 7 \| 3 % | 7.5 / 1.79 \| 7.1 / 2.08 |

- One lot, one in a hundred stopped lots, silence of 60 s, full size: 61 | 44 $; the worst 155 | 60 $. On 7 ms lots the worst 60 s takes the fall to 37.8 | 16.0 %.
- **1 January 2027: the resting stop stands 10 % from the first fill** (`tk1129-critic-2027-01-01-bot-spec.md` § 3d): it touches 0 of 8 033 stored lots of February - July and October - 18 December, so none of the rows of 1.5 / 2 / 3 distances above is used; it holds a 385 $ lot to about 39 $ and the jump. A dead machine without it, 8 hours, worst: 45 | 66 $ at 20 $ an order, 856 | 1 168 $ at own size. It is on from the first real order.
- How often a silence happens: **not known**. The far stop fired by the mark price: **not counted** (a walk of stored lots).
- **By step:** (a) none, no orders. (a2) none for money; the watcher is tried in the drill's kill case (before (c), §5). (b) none required: at 20 $ the worst lot above is 8 $ or more (155 $ on a lot of at most 385 $; arithmetic), and the sub-account holds 100 $. **(c) and (d): both** - the watcher for a dead or deaf robot, a far stop for every open lot in case the watcher dies too. No distance of 1.5 / 2 / 3 costs under 2 % of the $ in both ranges (the rule of `delay-tail.md`), and none is chosen here. **The plan's $ do not hold the far stop:** 7 | 3 % of the $ at 3 distances, about 3 720 | 1 040 $ (October - December with the cut of 0.921; 1 130 as run), and risk / reward about 0.2 | 0.1 lower (arithmetic).

## 1. What the robot does

Coins: every USDT-M coin contract except `LYNUSDT` (`В-356`: «лин не может быть в выборке. это неторгуемо»); still coins are any contract off the list. Orders resting at once, at most: 8 | 16 over every contract, 7 | 11 on version 4's own coins. The $ are the mean of four starts of the 0.25-s bar (125, 187, 0, 62 ms past the quarter second, spec 0.4); the robot is given one. Code of the backtest is [src/wickentry](../../../src/wickentry) (**not** `breakout::tick`) and [looks/src](../../../looks/src); `docs/ARCHITECTURE.md` does not describe it.

| step | reads | sends / cancels | must be known before the send | spec |
|---|---|---|---|---|
| 0 day start | all prints of D-1 | - | price step per coin (80 % rule) → the list (step / price < 0.0001) | 1.1 - 1.3 |
| 1 every print | raw `@trade` on `/public`, several connections, a print counts once, by its trade id, when first heard; a ms is closed by the first connection that shows a later ms | - | 1 040 s of 0.25-s bars per coin (both MACDs); the print 1 s back; 60 s quiet per coin and side. After a start, 1 040 s of prints and 240 closed minutes a coin come from the exchange's history, or the coin waits 17 minutes (still coins 4 hours) | 2, 11.1 |
| 2 blow ≥ 5 % | trades, 240 closed minutes | - | still coin or not (long, range < 10 %) | 1.6, 2.2 |
| 3 bounce ≥ 2 % in a ms closed by a later print or by 1 ms of silence after its last print (spec 4.2) | trades | **GTX limit**, 0.05 % short of the extreme | size = min(500, 5 / (s + 0.00049)); list coins × min(1, book $ extreme to stop / 35 425 long, 50 067 short); deposit free at the send, resting orders counted; one lot or order a coin and side (`spec.md` 16A.5, 16A.6; the backtest judges the 500 $ at the **fill**). No book, or a stop over 10 % from the best price: **full size**, so a lost depth feed sends full orders; every order full costs 0.6 points of fall at most | 4, 5.2, 7.2, 8, 13.1 |
| 4 refused (-5022) | answer | **the robot: the blow ends, no second send** (16A.8). The backtest: **a new order** at the latest extreme: once ms (arrival + 4) is judged (spec 6.5) if a bounce was seen since it, else at the next ms that shows one; only while the order's life lasts | latest extreme | 6.3 - 6.5 |
| 5 not filled | trades | **cancel**: 1 s from the stamp of the order's answer, still coins too; dead only by the exchange's answer (16A.9; the backtest: the MACD 6/52/21 turn, on list coins 1 s after arrival if that is earlier). Before the send the 6/52/21 turn still ends the wait for a bounce (12.1) | arrival time | 12 |
| 6 fill (also partial) | own account stream | **reduce limit**, a third at +2.5 % (list coins), of what is filled when the entry has ended (16A.10) | fill price, filled quantity | 10 |
| 7 stop crossed | trades | cancel the entry's rest and the take; one plain limit at the level, rounded to `tickSize` towards the fill price, for the lot less the take's coins, 100 ms → **cancel** → market, again until zero (16A.12) | stop = fill × (1 ∓ s), robot-side. **Armed by the print that fills us** (a print past our price after the order's answer), set right from the fill message | 9, 9A |
| 8 colour turns | 0.25-s bar ends **by the clock** | market for the rest; cancel the take | MACD 12/104/42: the histogram crosses into our favour after the fill, then its first weaker bar | 11 |
| 9 closed | account stream | - | deposit freed; result for the brake | 13, 14 |

Two points: (1) the engine sells one road after a stop's print; in life the fill's print is itself the news, so arming by it gains, at 7 ms, +160 | +68 $ and -0.5 | -0.2 point of fall (`delay-tail.md`, walk of stored lots; at 4 ms **not counted**). (2) Racing three connections takes 17 - 26 % off the 90th of 100 in a crowd and nothing off the middle (`delay-tail.md`); the $ gain is **not counted**.

## 2. What exists, what does not (tree of 29.12, master 0176f08ef)

| part | code | verdict |
|---|---|---|
| price step | `src/wickentry/blowlist.rs:198` | once a day over D-1. A coin with no D-1: the backtest takes that same day, a look at later data; the robot does not trade it at all until it has a whole D-1 (`spec.md` 16A.3) |
| MACD state, bar clock, blow test, quiet time, order price, lot size, stop test | `macd.rs:310-379`, `blow.rs:398-410`, `blow.rs:736`, `riskexit.rs:247`, `walk.rs:166` | take as is (one value at a time), but `f64`: a research pass, the hot-path rule bans `f64` for price and size |
| brake | `looks/sitecount/src/brake.rs` (220 lines) | take as is (`LAUNCH`, `Replay::size`) |
| entry, resend, order life | `blow.rs:1072-1345` (`flight_fill`), `Life` `blow.rs:330`, `whole_ms` `blow.rs:957` | **rewrite**: walks a slice of a stored file (not look-ahead, below) |
| lots, caps, exits | `engine.rs` 2 961 lines, `macd.rs` 2 031, `walk.rs` 790 | **rewrite** as a per-event state machine |
| 1 s of life, still coin, take, size by book, stop limit, deposit | `looks/src/assembly/{rows,read}.rs`, `longline/still.rs`, `riskset/{books,money,walk}.rs` | **rewrite**: a second pass over finished lots, minute bars and book files |
| websocket transport | `src/collector/{net,reactor,session,shard}.rs`, `probe/lines.rs` (476 lines, Linux) | reuse |
| live trades | raw `@trade` on `/public`: only `probe/lines.rs:399-460` (the recorder); the collector `binance.rs:282` takes `aggTrade` on `/market` | **wrong stream in the collector** (`@aggTrade` comes 130 - 150 ms late): take the probe's. No futures documentation of raw `@trade` was found |
| live book behind the price | none (the collector keeps no depth, В-115) | **missing**: diff depth is 100 / 250 / 500 ms; the backtest reads a vendor's book stamped before send - 1 ms |
| signed orders (send, cancel, errors, rate counters) | 0 lines | **missing** |
| own account stream (fills, listen key or WS session) | 0 lines | **missing** |
| state on disk after a restart (open lots, stops, takes, deposit, brake sum) and the history refetch | 0 lines | **missing** |
| robot's lots against the exchange's position and open orders | 0 lines | **missing** |
| exchange filters (tick, quantity step, min notional, price band), leverage, hedge mode | 0 lines | **missing** |
| silent-robot guard (watcher, countdown cancel, far stop) | 0 lines | **missing** |

**Not look-ahead:** the code computes the end of the wave from later bars but uses it only once the print in hand is past it (`blow.rs`, `Life::over`). A second engine without the shortcut agrees on 99 % of the sticks and on cut tapes (134 023 and 62 876 decisions, 0 differ). What the $ do use afterwards: the size cut by the second after the fill, the 1 s judged at the fill, the deposit dealt in fill order (`spec.md`, «Known only afterwards»).

With `spec.md` 16A the «rewrite» rows lose the re-send and the second MACD's clock after the send (8, 9; before the send 12.1 stays) and gain the send-time room, the one lot a coin and side and the order handling of the exits (5, 6, 12).

## 3. What the exchange allows

Binance's documentation pages answered this machine with HTTP 202; used instead: Binance's own connector on GitHub and search extracts. No live endpoint was called. Filters: public `exchangeInfo` of 28.12.2026 09:39 UTC (`box:offload-srv-2026-12-28/tk1125-exinfo.json`): smallest order 5 $ on every contract of our lots, 200 resting orders a contract, price band 10 - 40 %. Today's `tickSize` differs from the engine's step in 31 | 23 % of the lots: round prices by `tickSize`, take the list from the 80 % rule only.

| what | allows |
|---|---|
| new orders | 300 in 10 s, 1 200 a minute per account ([FAQ](https://www.binance.com/en/support/faq/281596e222414cdd9051664ea621cdc3), dated 12.2024); cancels do not count against it (connector, `cancel_order` «Weight(IP): 1») |
| post-only | `timeInForce = GTX`; refused -5022 if it would take; a refused order appears only in the answer ([change log](https://developers.binance.com/docs/derivatives/usds-margined-futures/change-log)) |
| order over WebSocket | `ws-fapi` `order.place`; shares the order count with REST (search extract, not shown in the connector) |
| position mode | **hedge mode is needed**: a long and a short of one coin stand together **3 times a grid** (one-way nets them); `reduceOnly` cannot be sent, the close goes by `positionSide` |
| smallest order | 5 $; a closing order is exempt only when reduce-only, which hedge mode forbids, so for the take **not known**. A take is a third, so an entry under 15 $ gives a take under 5 $: step (b) uses 20 $ |
| leverage and margin | ≤ 20x in an account's first 30 days. **Resting orders hold margin** (the engine holds none): with every sent order in the room **-27 \| -54 $** for version 4, -27 \| -58 $ for C (`robot-room.md`). Arithmetic: 16 × 500 $ + 500 $ open = 8 500 $ → 425 $ at 20x, 850 $ at 10x, more than the deposit; at 1 000 $ positions twice that. The top leverage of our small coins is not known (brackets by contract) |
| silent robot | `countdownCancelAll`, per contract, weight 10, heartbeat (30 s / 120 s in the example); on contracts with a resting order: 320 weight a minute of 2 400 |

**What version 4 sends** (entry orders, every contract before the list; 4 ms stored lots; srv `/tmp/tk1125-po/{fj,oct}/new4`, `/tmp` can be wiped), a grid, February - July | October - December: 7 291 - 7 307 | 3 306 - 3 315 sends; most in any 10 s / 1 min 16 / 30 | 63 / 155; with cancels 43 / 82 | 178 / 446. All new orders (refused ones, takes, exits), 10 s / 1 min, of the 300 / 1 200 allowed (the verifier's count): every contract 32 / 58 | **129 / 336**; version 4's own coins at most 27 / 41 | **78 / 195**.

**Ratio bans are far off** ([Quantitative Rules](https://www.binance.com/en/support/faq/4f462ebe6ff445d4a170be7d9e897272), 31.08.2026; per symbol, fixed 10-minute windows, rejected orders not counted): at most 15 orders of one symbol in a window against 156 and more (N = 16 entries + 4 takes at most; counted on the 6 ms stored sends, **not re-counted at 4 ms**). The nearer limit is 300 new orders in 10 s, 129 at most. Both belong to the account: the robot has a sub-account of its own, reads `apiTradingStatus`, and takes -4400 as «this coin is closed for 5 minutes».

## What C needs beyond version 4 (30.12; a candidate, spec «C»)

C = version 4 + 3 - 5 % sticks, at most 300 $, living 40 ms. No new step, order or purchase.

- **Streams, data:** none new. The same `@trade`, D-1 step, 240 closed minutes, book, account stream. New in the core: a second blow state per coin and side (3 %, its own 60 s quiet), a 40 ms cancel clock, a 300 $ ceiling, one room and one lot a coin and side over both streams, checked **at the send**, counting every order from its send until it is filled or its cancel has landed. **Version 4 is refused while a stick's order rests on its coin and side** (spec «C», rule (a)): the order is dropped, not held back, and the stick is not cancelled for it. The refusal costs 0 $, the room 27 | 58 $ (`robot-room.md`).
- **Orders a day** (stored 4 ms order lists, a grid, February - July | October - December; list coins both sides + every long off the list, still or not: an upper count; `double-set/sends.sh`, `sends.tsv`): sticks **73 | 62 sends**, **56 | 51 cancels** (unfilled at 40 ms); version 4 itself 28 | 29 sends.
- **Limits:** all new orders of both streams, takes and exits at 3 a fill (upper), most in 10 s / 1 min: **63 / 95 | 188 / 418** of 300 / 1 200; cancels do not count. One coin in 10 minutes: at most 20 | 27 entries. The share of unfilled orders rises; the ratio rules (§3) are not re-counted at their own thresholds.
- **40 ms against the 0.6 ms order way:** the cancel is sent by the robot's clock and lands about 0.6 ms later in a quiet minute (not measured in a rush). A late cancel adds $ on stored lots (+28 | +1 $ at 4 ms late; August - September -3 at 1 ms).
- **Smallest order:** exchange 5 $. A stick before the thin book is at least 385 $ → 300 $; at the brake's quarter **96 $** or more. A thin book (list coins) can push it under 5 $: then no order (filled sticks: none without the brake, the smallest 15 | 37 $; at the quarter 4 | 0 a grid). A take is a third: under an entry of 15 $ it is under 5 $ (§3).
- **Ladder:** whether C joins is the owner's word; none is given. **2025, read once 31.12 (PS-1576): keep, not a pass.** Every sent order holding its room: 10.23 % / 1.77 / 2 951 $ against version 4's 9.10 % / 1.84 / 2 107 $; at 6 ms no (13.81 %, the registered row: an unfilled order holds no room). If the owner takes C: its decisions are logged from (a); its orders at 20 $ only after version 4's first 30 entry orders show a middle of 4 ms or less; they grow only when of 30 promised within 4 ms at least 20 were filled. Ours, the critic's order (`tk1125-critic-2026-12-31-doubling-2025.md` §5; a proposal): version 4 first, the sticks a few days later, not as late as (d). Version 4's first 30 entry orders take one or two days; then the sticks at 20 $ beside (b) (they take about 8 % of version 4's lots from its count), with their own count of 30 promised fast fills (about 6 - 9 days), won and lost alike; only then the sticks at (c)'s size.

## 4. Where backtest and live can differ, by $ at stake

Rows are counted on the 4 ms lots (now the main road), before the stop-charge repair: base 4 404 | 1 377 $. Rows do not add up. **All at once** (refusal rule H-621; `tk1125-critic-2026-12-27-true-to-life.md` §A.3): as in life 3 781 | 1 162 $ (fall 11 | 12 %), worst sensible 1 857 | 627 $ (14 | 18 %), of the engine's 4 396 | 1 339.

**A slip under the plan row of `launch.md` (1 165 $).** It weighs the crowd classes by our sends counted in the store's joined prints (1 000 and more: 22 of 100 in October - December) and applies them to classes counted in raw trades. By raw trades 53 of 100 of version 4's November sends are in that class. The recorder did not hear those sends late (9 of 100 at 8 ms and later, the order included), the 31 bursts of 29.12 say 48. The two still do not agree; the plan row should name it. (`docs/research/reviews/tk1125-critic-2026-12-31-print-by-print.md`, section 2; the row is not repriced.)

| # | difference | $ Feb-Jul \| Oct-Dec | the robot writes |
|---|---|---|---|
| 1 | the road: 4 → 7 ms (brake, the table above; R5 not in it) | -1 444 \| -540 | T of the bounce print, its arrival, send, answer, `transactTime` |
| 2 | share of the prints past our price (queue) | a tenth: -797 \| -257; a quarter: -371 \| -165 | $ at our price at send and fill; prints past it in 100 ms and 1 s; filled / ordered |
| 2a | the first ms after the arrival goes to others | the order still stands: -364 \| -164 (brake); the order is lost: -923 \| -664 | fill ms - arrival ms, promised first-ms lots filled |
| 3 | exit book eaten by the crowd (worst of three books) | -654 \| -99 | book at the exit's send, fill price against the walk |
| 4 | lateness in the rush (inside row 1: the plan row holds its share) | see the table of roads | arrival − T of every print |
| 5 | market order past the price band | -80 \| -25 | rejects, partial fills |
| 6 | stop's 100 ms limit filled only by later prints behind a queue | -3 \| -3; ten times our $: -82 \| -12 | limit's filled quantity, market's price |
| 7 | 1 s of life: the queue ahead; a robot's cancel flies | not known | cancel send, answer, fill T − arrival |
| 8 | a touch may fill live | errs against the backtest, +97 \| +40 | fills with no print past our price |
| 9 | «the whole ms» of the bounce: the robot judges it at a later print or after 1 ms of silence (spec 4.2) | October - 18 December, version 4 \| C: 1 486 \| 1 948 beside the exchange, 1 328 \| 1 608 with 1.1 ms more, against 1 370 \| 1 701 in the 4 ms row (model) | the ms judged, first and last arrival of its prints, what closed it, its prints heard after the send |
| 9a | the clock ends a bar before its last prints are heard | not known; exits 3 - 4 ms later about 0 | last print's arrival - bar end |
| 10 | book for the size up to 100 ms old | not known | book age at send, factor |
| 11 | live tape raw, the backtest's is the `aggTrade` archive | not known | record both |
| 12 | resting orders hold nothing in the rows of this page | -27 \| -54 $ for version 4 (§3, margin) | margin in use at every send |
| 13 | tick: engine's step vs `tickSize` | differ in 31 \| 23 % of the lots | both, per coin and day |
| 14 | funding: none in the backtest | 11 \| 4 $ at a rate of 1 % | funding paid, per lot |

## 5. Ladder

About 8 | 6 lots a day a grid (4 ms: 1 484 | 475 lots in 181 | 79 days).

### The switch-off line (drawn at 6 ms, read again at 4 ms: it stands)

**A fall over 8.6 %, looked at after every closed piece, from the 20th lot, brake on. Action: 20 $ an order, count on; back to the quarter under 7 % on paper; after 100 small lots in all, off.** The won line 0.540 x lots - 13.6 is written to the log only (form: `looks/src/assembly/rows/brake/road.rs`; calls: `brake/road-called.tsv`).

Calls within 300 lots, % of histories (both ranges mixed; mean of four grids):

| robot | road | with the won line 0.540 beside the fall (log only, stops nothing) | the fall alone (the line) |
|---|---|---|---|
| sound | **4 ms** | 0.2 | **0.0** |
| sound | 6 ms | 4.9 | 2.4 |
| half of the fast fills | **4 ms** | 29.8 | **2.6** (by range 2.6 \| 1.9) |
| half of the fast fills | 6 ms | 70.7 | 20.3 |

**2025, read 31.12; nothing here is set on it.** With the brake these days earned 2 164 $. The line as used was crossed on all four grids in the critic's replay (six times, lots 246 - 293, 14 - 18 September; the reading's own falls of the first 300 lots say three of four) and lifted after 9 - 26 small lots; 9 - 22 $ a grid not earned; "off" not reached. The log line 0.540 would have written at lots 253 - 768 (the replay too). The dropped line 0.575 would have stopped an earning robot at lots 83 - 135 on four grids of four (registered): won share is a message about the market, never an action. The "0.0 %" for a sound robot is a share of histories drawn from 2026; on days like 2025's one in twenty half-years falls 9.7 % or more.

- **At 4 ms the fall line almost never calls a half-filled robot: missing fills are for the live count (b), counted at 4 ms by the critic (below).** The won line, written to the log only, sees them at 4 ms in 28.9 % of histories within 300 lots (19.7 | 67.3 by range), a sound robot in 0.2 %. On the stored 4 ms path neither the fall line nor the won line calls a grid (`brake/road-path.tsv`). At 6 ms October - December the won line would have been crossed at lot 163, the fall never (8.1 % at most); within 300 lots a sound robot would be crossed in 3.0 | 25.3 % with the won line 0.540 beside the fall, 2.4 | 0.4 % by the fall alone, which is the line. **The won share never stops the robot.**
- **At 4 ms over 180 days** (critic, `tk1125-critic-2026-12-29-launch-road.md` §2): a sound robot crosses 8.6 % in 0.0 | 1.1 % of histories, as in life 1.2 | 0.4; with half of the fast won lots gone in 6.6 | 13.3 %, and it still earns 2 371 | 1 499 $ against 4 387 | 3 213; with no edge always, at lot 109 | 98, and it loses 50 | 55 $ one time in twenty (122 | 114 without the line).
- One still-coin lot (57.5 $, 64 by the book, 11 - 13 % of 500 $) alone crosses the line of a sound robot at full size. It does not end a sound robot: back after 33 - 46 small lots, 15 - 26 $ lost by the line.
- Not redrawn: at 4 ms one sound half-year in twenty falls over 7.4 | 8.2 %; a line anywhere from 7.5 to 10 % moves the one-in-twenty loss of a robot with no edge by 7 $.

### The steps

| step, its question | size, most it loses | goes on | stops |
|---|---|---|---|
| (a) no orders: does the robot decide what the engine decides on the same day? | 0 $ | the first 100 sends, none unexplained (coin, side, price, and the exchange's stamp of the bounce print, not the ms of our send; ours) | any send unexplained |
| **(a2) the drill, one quiet coin, 20 $:** a send and its cancel; a refused post-only; a long and a short at once; a close under 5 $ in hedge mode; the robot killed with a lot open and started again, close-all closes it; own lots = the exchange's position after each. A partial fill cannot be ordered: made-up messages to the core. **Before (c), the same drill:** a far stop set, moved and cancelled; the robot killed again, the watcher closes the lot | cents; 8 $ or more if a lot is left on a running coin | all as written | any difference |
| **(b) the live count: is what the tape promises in the first 4 ms really filled?** | **20 $ an order**, flat; 10x for the margin only (16 resting + 5 open orders = 420 $, 42 $ of margin); **100 $ on a sub-account of its own, the most that can be lost**; stored 4 ms lots at 20 $ (with the take and the 100 ms limit; by market alone not counted): worst lot -1.35 $, largest fall 4.2 $, mean 14 days +28 \| +18 $ | **Two counts, won and lost lots alike: of 20 promised in the first ms after the arrival at least 14 filled, and of 30 promised within 4 ms at least 20.** Promised = the **4 ms** replay of the same day's tape; filled = the robot has a fill of the same coin and side within 2 s. Of 100 sound robots 0 are stopped, 8 \| 4 behind 5 000 $ at our price; 1 \| 2 pass with half of the fast fills refused, 5 \| 3 with half of the first ms, 0 with all of it (seen days). 11 \| 8 days at the middle, 21 \| 18 nine times in ten, 32 \| 21 at most. The road by $ from the robot's log: up to about 5 ms the plan row stands, from 5 to 7.5 the plan is that road's row | either count short: no larger size until the cause is found; the road over 7.5 ms (beyond 7 ms: only the 8 and 12 ms rows, `delay-tail.md`) |
| (c) half: are larger orders filled as the small ones, do the exits cost what the replay says? | 250 $ working deposit; no edge: 25 - 28 $ one time in twenty; one still-coin lot 29 - 32 $ at once | **40 promised fast won lots since the first day of (b), at least 25 filled** (of 100, started at every lot, while (b) is started on every day: 9 \| 1 stopped behind 5 000 $, 5 \| 5 pass with half missing; 13 \| 18 days at the middle, 37 \| 33 at most); filled $ against ordered $ and exit price against the replay, lot by lot (bar set from the log of (b), before (c)); the line not crossed; watcher and far stop | under 25; the switch-off line |
| (d) the plan («частичный компаунд», В-390) | 500 $, fixed until positions up to 1 000 $ are counted; no edge: 50 - 55 $ one time in twenty; one still-coin lot 57 - 64 $ at once | while the line is not crossed; the last 40 promised fast won lots at 25 or more (the bar of (c) carried on; its false stops as a rolling count are not counted); watcher and far stop | the switch-off line; under 25: the size does not grow until the cause is found |

- «Fast» = filled within 4 ms of the order's arrival on the replay of the same day's tape; «fast won» = with a result above zero. A robot 2 ms later than the replay still gets 94 | 84 % of the won lots of 2 - 4 ms, 77 | 74 % of the first ms and all of 5 - 8 ms.
- **If (b) falls short:** the size does not grow. The first ms wholly refused, the order lost: 7.6 / 1.97 / 3 443 | 5.0 / 2.14 / 708; the order still standing and filled by later prints: 7.3 / 1.97 / 4 002 | 7.6 / 2.28 / 1 208, which the count does not see: the log writes fill ms - arrival ms. Half of the fast won lots missing: 7.8 / 1.98 / 2 332 | 8.2 / 2.23 / 663. The 3 - 5 % sticks are off too.
- The share of the prints (row 2) is **not** decided by (b).

**What the first real order needs:** M1 - M4, M9 (the loop), the stop and colour exits of M6, the fills of M7, the sends and fills of M8, the live `@trade` feed and the start's history, signed orders, the account stream, `countdownCancelAll` (a dead robot's resting orders), cancel-all and close-all at a restart, the position check, filters, hedge mode, the daily 4 ms replay. **Not before (c):** M5, the take and the 100 ms limit of M6, the exit prices of M7 and M8, the live book, the brake, the watcher, the far stop. At (b) the lot leaves by market at the stop or at the colour turn; the full exits run at 20 $ before (c). So the drill's far-stop and watcher cases run before (c); before (b) a killed robot's lot is closed by close-all at the restart.

**What is counted again when the road is 4 ms instead of 6:**

| step | at 4 ms |
|---|---|
| (a) | nothing to recount: the core's fill simulator takes the road as a parameter, set 4 ms |
| (a2) | nothing to count |
| (b) | counted: the $ of the version and of a half-filled robot, the line's calls; counted by the critic: the two counts, their errors, days, $ at 20 $ |
| (c) | half of the 4 ms row by arithmetic: 2 181 \| 683 $, the same fall in % |
| (d) | counted: the table of roads. Positions up to 1 000 $: **not counted**, not needed before (d) |

### The first step: the robot core on the stored tape (no key, no account, no connection; **not written**)

Takes in, one at a time: prints in tape order; bar ends and the 1-s cancel as clock events cut from the prints' own stamps; before the day, D-1 prints (step), 240 closed minutes, 1 040 s of warm-up; the stored book at each send and exit. A fill simulator plays the exchange (spec 6, 7, 9.4, 9A, 10.2, 11.4) and tells the core «refused», «filled», «stopped»; the core never reads a later print. New module under `src/` (name not chosen); price and size as integers, no allocation per event.

Modules, one executor each. All lines below are of today's tree; `E:` = `src/wickentry/`, `L:` = `looks/src/`.

| M | module, inputs | needed before | test against the engine (same day, coin, grid) | reuses |
|---|---|---|---|---|
| 1 | **the types**: event, decision, lot, state, integer price/size | (b) | compiles; round trip to the engine's `f64` | none |
| 2 | **coin list**: D-1 prints, 240 closed minutes → step, listed, still | (b) | step and list equal for every coin and day | `E:blowlist.rs:198` `grid_step`; `L:fastturn/load.rs:21,404` (FINE); `L:longline/still.rs:59` `windows`; `L:riskset/lots.rs:12` (`DROPPED`) |
| 3 | **bars and MACD**: prints + clock → colour turns, order life 6/52/21 | (b) | same bar ends and exit signals | `E:macd.rs:310-379` (`MacdState`, `bar_of`, `bar_end`), `E:macd.rs:92` `WARM_MULT`, `:762` (the cross), `:890` (the first weaker bar), `E:engine.rs:604` `wave_end_on` |
| 4 | **blow, extreme, bounce, send, resend**: prints + clock + refused → send / cancel | (b) | sends, ms, price, attempt number exact | `E:blow.rs:389-410` (`ref_print`, `short_of`, `take_quiet`), `:736` `order_price`, `:957` `whole_ms`, `E:filter.rs:76` `tick_round`; `flight_fill` `:1072` is the text to follow |
| 5 | **size**: stop distance, book, deposit, brake → $ and coins; the launch rule (spec 15: not in the comparison) | (c) | size equal before the print cap | `E:riskexit.rs:247` `lot_usd`, `L:riskset/books.rs:56` `answer`, `L:riskset/money.rs:53` `scale`, `looks/sitecount/src/brake.rs:23,101` |
| 6 | **exits**: fill, prints, signals → take, stop limit, market, cancel | stop and colour by market (b); take and 100 ms limit (c) | part, send ms, price, coins exact | `E:walk.rs:166` `stop_hit`, `L:assembly/read.rs:435` `limit_sale`, `L:riskset/walk.rs:15,28` (take), `E:book/stopnews.rs:80` `moved_exit` |
| 7 | **fill simulator** (the tape as exchange): order, tape, book → refused, filled, exit prices | fills (b); exit prices (c) | fills and exit prices exact | `E:fillcap.rs:53,80`, `looks/sitecount/src/cap.rs:40` `CapBook`, `looks/sitecount/src/book.rs:62` `through_tape`, `E:crossed.rs:143` `has` |
| 8 | **comparison**: rows of the core and of the engine → one report of differences | sends, fills (b); exit prices (c) | the named allowed differences below, each counted apart | the engine's `blow-orders.tsv`, lots, walk rows |
| 9 | **the main loop**: events in (prints and clock events of all coins in one order), decisions out; the books of open orders and lots, the warm-up, the order of the modules; one lot a price, at most 10 a side (spec 7.2) | (b) | the rows below, over all coins of a day | the modules above |

**What the sentences of `spec.md` 16A change in M4 - M9:** M4: no re-send branch (8), and M3's order life 6/52/21 bounds only the wait for the bounce (12.1); after the send one 1 s clock on every order, from the answer's stamp (9). M5: the size is judged at the send with the room and the resting orders (5); no book = full size (7). M6: one plain limit at the level for the lot less the take's coins, the stop armed by our print, every exit first cancels the entry's rest and the take, unsold coins go again (10 - 12). M7, M8: both forms of 8 and 9 side by side from (a). M9: one lot or order a coin and side in place of ten a side (6); `TRADING` and a whole D-1 before a send (3, 4); 1 s of silence, late news, restart and the brake's disk marks (13, 14).

**Order:** M1 first (all read it). Then **M2, M3, M5, M7 in parallel** (no shared state). M4 waits for M2 (step, listed), M3 (order life) and the refusals (M7, or the engine's list); M6 waits for M3 and M7; M9 (the loop and spec 7.2) goes to one executor after M6; M8 is written alongside M4 (its input is the engine's stored files, known today) and runs last, after M9; for step (a) without M5.

| | |
|---|---|
| rows to compare | **send**: grid, coin, side, ms, price, size $ before the print cap, attempt; **cancel**: ms, reason (1 s, wave, extreme); **refused**: ms; **fill**: ms, price, coins; **exit**: part, send ms, price, coins |
| equal means | ms equal; price and size to the price and lot step; no «close enough» |
| named allowed differences | (1) the engine cuts size by the prints of the second after the fill: compare before the cut; (2) it drops a list lot filled over 1 s after arrival, the core cancels at 1 s from the stamp of the order's answer and keeps a fill that lands before the cancel's answer; (3) it deals the 500 $ in fill order: compare before the deposit; the brake apart: the engine's closed pieces fed to M5, the share equal at every send; (4) refused sends come to the engine from a list: the simulator gets the same list; (5) a coin's first day takes its own day's step; (6) `LYNUSDT` out, the hand-removed BABYUSDT fill; (7) `f64` against integers on an exact 2 % or 5 % (spec R1) and off-grid prices (R2); (8) an exit without a book is charged from the gaps of the whole range (spec 11.4): compare its ms and coins, not its price; (9) the stop armed by our own print (§1 row 7); (10) no second send; (11) 1 s of life on still coins. Anything else is a fault in one of the two |
| days (seen only) | 14 April and 4 December 2026, the busiest send days of their ranges (grid 0: 155 sends, 82 filled; 434 and 229; a median day 33 and 35). 4 December is a crash day, so a quiet day beside it next |

**Equal does not prove:** that fills are real (M7 is made of the engine's own functions), refusals (the list is given), much of the exits (22 | 23 lots of version 4 a grid on these days, 8 | 5 of the first ms, 5 | 6 in more than one piece: before (c) the core runs over all stored days), and the bar in life: the clock ends a bar while its last prints are still flying, 2.2 ms for 9 of 10, 15 in a crowd. The core closes a bar N ms after its end, N = 0 in the comparison; a colour exit 3 - 4 ms later costs about 0 $ (`delay-tail.md`).

## 6. From the owner (only what is open)

| what is asked | cost |
|---|---|
| the word to write the robot core (§5) | no key, no money |
| the word for real orders of 20 $, on a sub-account of 100 $ | up to 100 $ |
| the robot's machine in AWS Tokyo (`В-378`: «я заблокирован там»; the timing of 29.12 ran on one there; whether the robot may live on it is his word) | 0.0054 - 0.0136 $/h (t4g.nano - t3.micro) + 0.005 $/h address: about 8 - 14 $ a month |
| a trading key (futures only, no withdrawal, bound to the machine's address, through the private card only); hedge mode and leverage set | free |
| before step (c): the border x1 or x2 of `spec.md` 8.3 (this page is on x1) | x2 beside the brake: 24 \| 18 \| 8 % of the $ on February - July \| August - September \| October - 18 December for 0.7 \| 3.3 \| 1.9 points of bad case (the critic's replay) |
