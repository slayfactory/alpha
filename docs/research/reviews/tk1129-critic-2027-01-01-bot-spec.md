# TK-1129 critic: the bot's rule book against the bot's code, 1 January 2027

Read: `spec.md` 0 - 17 and 16A, `launch.md` § 1, 5, `contract.md`, `live.md`, `hands.md`, `join.md`, `replay.md`; code: H = `t3/tk1129-hands` @ 2e7e3dc83, J = `t3/tk1129-join` @ 4194e9701, line numbers of that commit. **bb4ab275c landed on J while this was written: I read its diff of `slow`, `warm`, `live`, `core`, `main`, `main_loop`: it repairs row 4, the rest stands** (its CI was still running). `drill.rs` only skimmed. No engine run, no CI result read. Pairs of figures: February - July | 1 October - 18 December 2026, a grid; measured on the stored 4 ms lots of version 4 unless said otherwise.

Owner: «Проверяй спеку бота нового» · «не забывай проверять себя в спеке на хуйню» · «сделай перепроверку спеки нет ли дебильных синтетик ради синтетик» · «любой какой придумаешь но соответствующий риску профит должен быть»

**Verdict: FIX. The trade itself (sections 2 - 5, 9 - 12, the news limit, the stop, the exits) is in the code as written. What it trades, how much, and what stands when the machine dies are not.** Step (b) at 20 $ flat may go after FIX 1, 2, 4 and 5; step (c) needs all.

## 1. Sentences that are not «as written», worst first

| # | sentence | the code | price |
|---|---|---|---|
| 1 | 0.2, 1.4: crypto coins to USDT | `J bot/live/src/slow.rs:46,59-84`: every `TRADING` contract in USDT, USDC, USD1, U; `contractType` is not read | **315 contracts the figures never saw: 272 stocks, metals, currencies, 43 twins of our coins in another dollar.** 0 of 11 063 stored lots are on them. Against В-175 «ок тогда просто удаляй традфи», where stocks gave -71 $ on 132 longs of the old breakout. The collector has the filter already (`src/collector/binance.rs:440`). A twin makes two lots of one move, past 16A.6. **Few trades: about 4 minutes a day with a range of 5 % against about 100 on our coins** (public candles, last 21 days: 12.5 and 11.2 per 1 000 contract-days against 194; minutes of 250 sampled hours for stocks, of 60 sampled coins for ours). His order, not the $, puts it first |
| 2 | В-356 «лин не может быть в выборке. это неторгуемо» | excluded nowhere in H or J; only the replay's comparison knows it (`rows.rs:290`) | no stored lot is on it: not counted |
| 3 | 8.1, 8.3, 14, 15: size by the stop, brake, line | `J settings.rs:153` always sets `flat`; `bot/src/size.rs:283-285`: flat = no size by the stop, no brake, no line. `order_usd` up to 500 passes (`:13,:82`); the deposit is 500, no setting | right at 20 $. **500 $ flat without a brake is one line of a file away**: worst lot -36 \| -34 $, August - September -76 $ |
| 4 | 16A.4 `TRADING`, no settlement date | at 4194e9701 asked at the start only. **Repaired in bb4ab275c:** the list is read every 10 minutes, a coin that leaves gets no entry. Left: a new listing and a changed `tickSize` or `stepSize` wait for a restart (`live.rs`, `first`) | a lot caught inside: up to its size (arithmetic); 50 of the 334 coins of our lots have left the bot's list. A restart a week is enough |
| 5 | 16A.13 «warm up again» | `main_loop.rs:167-174` drops the 240 minutes, the candles are asked only at a start (`warm.rs:243-264`): **one second of silence blinds still coins for 4 hours**, list coins for 17 minutes | still coins are 37 \| 30 % of the $; about 1.5 $ a silence at full size (arithmetic). How often in Tokyo: not counted |
| 6 | 16A.14 brake and line start at 0 with (c) | lots of (b) go into the same state (`main_loop.rs:420-424,731-735`, `live.rs:131`), nothing resets it | (c) starts with the fall of (b), at most a few $ |
| 7 | 11.4 bars close on their time | `bar_close_ms` 0 in life (`J main.rs:311-315`), though `main_loop.rs:46` says «the feed's 99th percentile» | closing 3 - 4 ms later costs about 0 $; closing before the last prints are in: not counted |
| 8 | 16A.9 «dead only by the exchange's answer» | also by two «unknown», 3 s apart (`exits.rs:52-53,1300-1345`) | 0 $; the code is right, the sentence is short |
| 9 | 16A.3 «at most 5 minutes» | no limit; a coin with a lost print number on D-1 waits for the archive, asked every 10 minutes (`steps.rs`, `warm.rs`) | first 5 minutes 26 \| 19 $ over the range; the rest not counted. At a start the archive replaces the wait for midnight: better than the text |
| 10 | 16A.7, 8.3 | no depth feed at all; the log holds one factor, not both | section 3b |
| 11 | «both forms side by side from step (a)» | nowhere | 0 $; strike the sentence out |

## 2. Code that no sentence holds

| behaviour | reading |
|---|---|
| entry `recvWindow` 100 ms, closes 1 000 (`wire/send.rs:93`) | needed: a stuck order must not come alive late |
| two «unknown» 3 s apart, a close given up after 3 s, account words 500 ms apart | needed, as is the state file; an order in doubt holds its room for about 4 s |
| **clock error 20 ms** (`hands/lib.rs:62,470`) | **not wired: only the tests call `clock_error()`.** There is no clock gate at all: 3a |
| **a print number missing: no entry on the coin while it is missing (bb4ab275c), and for 1 040 s once it is lost, after 2 s** (`engine.rs:24`, `main_loop.rs:367`) | **changes trades, unsaid.** Dry run: 0 in the last hour read, 23 769 in an earlier run. Its price in Tokyo: not counted |
| guard: 1 s without a pulse, fence 0.7 s, limit 505 $ | needed; at 20 $ the limit is no limit: tie it to the step's room. It fires once and stays off until a person comes, about 21 $ a day not earned (arithmetic). It trusts the machine's clock: `chrony` is a condition |
| closes 50 ms - 1 s apart, 80 a minute; bar start 125 (0.4); 9 contracts with a smallest order of 20 - 50 $ | harmless |
| leverage and margin mode are not read (`preflight.rs`) | say it: a wrong mode is hidden risk |

## 3. The coordinator's finds

**a. The clock.** Worse than asked: the 20 ms does not act, and `slow.rs:202-214` takes a new offset every minute whatever its round trip was. Right for Tokyo: **known within 2 ms**. Take an offset only from a request whose round trip is under 5 ms, and check it by the feed: the quickest print of each minute must be heard 0 - 4 ms after its stamp (middle 1.6 ms, `delay-tail.md`). Else no entries, exits go on. The 16 ms is the end of what was counted, not of the profit: +781 | +461 $ are still there at 16; a 24 ms row is not counted.

**b. No book.** Half right. The missing factor alone is not dangerous: every order full 7.7 / 1.96 / 4 634 | 7.5 / 2.08 / 1 334 against 7.1 / 1.98 / 4 362 | 7.1 / 2.15 / 1 366, at most 0.6 points of fall. What is dangerous at 500 $ is row 3: size by the stop, brake, line and the deposit setting must work before (c). The depth feed need not be built; his x1 / x2 question then falls away.

**c. Two «unknown».** The code is right; sentence 16A.21.

**d. The machine dies.** A minute-candle walk from the fill, 6 046 | 1 987 lots, 99 of 100 / the worst:

| left alone | 20 $ an order | own size, up to 385 $ |
|---|---|---|
| 5 minutes | 8 / 15 \| 9 / 15 $ | 106 / 295 \| 130 / 264 $ |
| 1 hour | 14 / 31 \| 17 / 31 | 193 / 357 \| 274 / 459 |
| 8 hours | 20 / 45 \| 31 / 66 | 315 / 856 \| 459 / 1 168 |

The worst are shorts (`STOUSDT` +343 % in a day): at own size more than the 500 $. At 20 $ the 100 $ sub-account is the cap. A lot is open 26 - 70 s a day, so a chance death rarely meets one; a machine choking in a crowd is not chance.

**The order that fits: a market stop 10 % from the first fill, resting on the exchange. It touches 0 of 8 033 stored lots:** of those still open when it could stand (fill + 8 ms) the furthest went 9.8 %. One stick (`COSUSDT`, 4 lots) went 29.8 % and was sold at fill + 8 ms, before any such stop. At 8 % it touches 2 | 0 sticks, at 6 % 7 | 1. It holds a 385 $ lot to about 39 $ plus the jump, 7.7 % of the deposit. The page's choice of 3 stop distances cost 7 | 3 % of the $ (`launch.md` § 1): not needed. Not counted: August - September, the 100 ms wait at the stop, a mark-price trigger. Such orders go through a service of their own since December 2025 (`/fapi/v1/algoOrder`; the old address answers -4120, from a public bug report, the exchange's page would not open here), so cancel-all and the guard must call both. Neither it nor `countdownCancelAll` is in H or J; `launch.md:208` asks for the second before the first real order.

## 4. Where life will differ from the figures he was shown

1. **The first ms after our arrival: 933 | 776 $, 20 | 53 % of the $.** If half of those fills go to others: 3 924 | 1 039 against 4 366 | 1 372. Step (b) exists to count this.
2. **The road, 4 to 7 ms: -1 444 | -540 $.** (b) shows the real middle.
3. **The size: at 20 $ flat about +28 | +18 $ in 14 days** (`launch.md`), and 7 150 $ stay out of reach until row 3 is built.

The 315 contracts outside the figures add about 4 % more jumps (row 1); their $: not counted, a version 4 run on their prints decides. Strike them out instead.

## 5. Nonsense, and risk that is hidden

**A trader would strike out:** the thin-book factor with its feed and its x1 / x2 (more $ without it, 0.6 points of fall); «both forms side by side»; the brake's second step once a count on 2025 agrees (-38 | -40 $, no fall moved on seen days, about 134 of 1 360 lots of 2025). The second colour clock 6 / 52 / 21 is a 2 s limit in disguise (4 275 | 1 379 $ with a plain 2 s): say so.

**Hidden, not cut:** flat to 500 $ without a brake; «5 $ at the stop» while the worst stored lot is -57 $ (`ROBOUSDT`, 4 September); nothing rests on the exchange, and an entry order outlives a dead bot; bot and guard on one machine; leverage unread; the largest fall counts closed $ only.

## 6. Text to paste into 16A

15. Traded: perpetual contracts on a crypto coin, quoted in USDT. No stock, metal, currency or index, no USDC / USD1 / U twin (В-175), not `LYNUSDT` (В-356).
16. The exchange's list is read again every 10 minutes: a contract that is leaving gets no entry. A new one, or one with a new `tickSize` or `stepSize`, is traded after the next restart, a new one not before its first whole day is over.
17. The size is 20 $ flat at (a) and (b), the rule of 8.1 with the brake and the line from (c). A flat size over 20 $ is refused at the start. The deposit is a setting: 250 $ at (c), 500 $ at (d). (c) begins with an empty count.
18. No depth feed; the factor of 8.3 is 1. *At most 0.6 points of fall, +272 | -32 $.*
19. No entry unless the clock is known within 2 ms (offsets only from round trips under 5 ms) and the quickest print of the last minute was heard 0 - 4 ms after its stamp.
20. An entry request is void 100 ms after its stamp, a close after 1 s.
21. (To 9.) «No such order», said twice 3 s apart after the request is void, is the exchange's answer. A fill that comes later is still a lot.
22. (To 13.) After a silence the 240 candles are asked again: still coins wait no longer than list coins.
23. A print number missing: no entry on that coin until it comes; after 2 s it is lost, no entry for 1 040 s. An open lot goes on.
24. A bar is closed 5 ms after its end.
25. At the news of the first fill a market stop rests on the exchange 10 % from that fill, for the whole position, by the last price; it is cancelled when the lot is flat. A coin with a resting entry carries `countdownCancelAll`. *0 of 8 033 stored lots touched.*
26. The guard cancels and sells all after 1 s without a pulse, at more held than the step's room and 1 %, or on a coin the bot did not name; then both stay off until a person starts them. Leverage and margin mode are read at the start, a wrong one is no start.
27. An unsold close goes again after 50 ms, doubling to 1 s, at most 80 a minute. A coin the account holds and the bot does not know is sold after two equal words 500 ms apart.

Strike out: «both forms are written side by side from step (a)».

## FIX list

1. `J slow.rs:59-84` → `contractType` `PERPETUAL`, quote `USDT`, no `LYNUSDT`.
2. `J settings.rs:13,82` → refuse `order_usd` over 20 while flat is the only size; before (c) a `deposit_usd`, the size by the stop, brake, line, a new state directory.
3. Done in bb4ab275c: status and settlement date in life.
4. `H hands/lib.rs:62`, `J slow.rs:202-214` → 2 ms, wired, offsets by round trip; `countdownCancelAll` with each entry.
5. `J warm.rs:243-264` → candles again after a silence; `J main.rs:311-315` → `bar_close_ms` 5.
6. Before (c): the 10 % stop, both cancel-alls, the guard's limit from the step's room; the drill checks that the countdown leaves the stop alone.
7. `spec.md` 16A ← section 6; `launch.md` § 1 ← 10 %, 0 lots, for 3 distances, 7 | 3 % of the $.

Scope vs owner words: he asked for a check of the bot's rules and of our own nonsense; both are here. Nothing in version 4's trade is changed; three are proposed for striking out, none is struck.
Speed first: no engine run. The guards cost the hot path nothing: contract list, clock and candles live on the slow thread; the 10 % stop leaves after the news of the fill, behind the take.
Drop basis: 6 conditions, 2 checked as detectors, 0 only label. All six stop an entry by our own word: late 16 ms (checked: 781 | 461 $ still behind it) and 1 s of silence (checked: the fall is 36 % at 60 s) stay; the lost print number, the clock, the guard's limit and the 100 ms window are unchecked: FIX, each refusal writes a log line with the lot it cost, read at (a) and (b).
False positive: the 10 % stop fires on 0 of 8 033 lots; the 16 ms check drops about 6 - 9 % of crowd sends that would still earn.
False negative: a stop at 10 % comes too late for a jump in the first 8 ms, 1 stick (4 of 8 033 lots); the 505 $ guard at step (b) misses everything up to 25 times the order.

## Development

Works: the trade as written, with every exit in one thread, and a guard of its own. Why: the edge is in the first ms after the arrival, and nothing here slows it. Next, by worth: (1) the first-ms count of (b); (2) the 10 % stop also on 2025 and August - September, from stored lots; (3) the road rows 12, 16, 24 ms with the brake, to set the late limit by $ and not by where the table ended; (4) outsiders: stocks and metals as a rule of their own, on their own prints, if he ever wants them back.
