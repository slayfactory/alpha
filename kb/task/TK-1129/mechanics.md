# TK-1129: five mechanics of the exchange, and the lot's own stop (В-410)

Status: **probe run on the exchange 1.01.2027 20:15 - 20:19 GMT+4** (XRPUSDT, calm, 20 $ orders, ended flat; build 6e8c87613);
answers below; no code of the stop.

Owner: «Аааа нихуя себе прогрессивно. Делаем. Поищи еще прогрессивные механик вот такого рода взлома» · «Понимаешь же что не взлом
бинанса а взлом механик да?». Why: in the first live trade the exchange held our entry 8 - 11 ms and our sale 6 ms between receipt
and match, our own road 2 ms each (`kb/decision/В-410.md`).

## What is known before the probe

The pages of developers.binance.com answer 202 and empty to us and were not worked around. The repository holds only this
(`hands.md`, `wire.md`):

- A `STOP_MARKET` with `closePosition` is taken (`GTE_GTC` in the stream); one sent 13 ms after the fill was refused
  `-4509` («Time in Force (TIF) GTE can only be used with open positions»), the next, also 13 ms after its fill, was taken (n = 2).
  The words are about `GTE`, which a stop with a quantity and `GTC` does not use.
- A `countdownCancelAll` that runs out cancels the conditional orders of the coin too (measured, same drill).
- `-4116` duplicate number, `-4130` the side's `closePosition` stop stands, `-2021` would trigger at once: from pages and third
  parties, not seen.
- `ORDERS` 300 in 10 s and 1 200 in 1 min per account, REST and WebSocket together.
- Nothing about: a conditional order with a quantity before a position, `priceMatch`, `TRAILING_STOP_MARKET` through `algoOrder`, one
  client id on two connections.

## The questions and the probe's lines

| line | question |
|---|---|
| `a1` | `STOP_MARKET`, `STOP`, `TAKE_PROFIT` with a quantity, `GTC`, no `closePosition`, before any position: taken? |
| `a2` | the same `STOP_MARKET` in one ms with a resting entry: taken? still there after the entry's cancel? |
| `a3` | its level touched with no position: what happens |
| `a4` | with a position, sent in one ms with its market entry: taken? fires? |
| `a5` | a stop with a quantity beside the 10 % `closePosition` one: both taken? |
| `b`, `b-race` | ms from the touching print to trigger and match, against our own sale sent on that print; one order held = the two race |
| `b-over` | a stop for twice what is held (the lot after its third is sold): refused whole, or fills what is there? |
| `c1`, `c2` | trailing entry: smallest `callbackRate`, is `activatePrice` needed, turning print to match |
| `d` | `priceMatch` `QUEUE` / `OPPONENT_5` with `GTX` and `GTC`: which price, of the book at the send or at the stamp |
| `e` | one client id through both order connections back to back: the second's answer, ever two orders, the spread |

Each question is asked 5 times (`b-race` 2). Orders of 20 $, never more than two orders' worth open; every end cancels all, closes
all and says so (`probe end: flat …` or `NOT FLAT`). A refusal with its code is a result. Code: `bot/live/src/drill/probe.rs`; made
exchange: `bot/live/tests/probe.rs`. No new repetition starts after 6 min; the last one and the closing come on top.

What the probe cannot see: the exchange gives no stamp of receipt, so (e)'s spread is between our two answers and, when both are
taken, between the two order stamps. The print's stamp is whole ms.

## The command

```
./alpha-bot-live probe --coin XRPUSDT --settings settings --key bot.key --dir probe --send-orders-to-the-real-exchange
```

The safety program must be running (it hears the probe's pulse and sells all if the probe dies). If the machine
or its network dies, nobody sells: up to 40 $ of the coin and its orders stay until a person closes them. Everything sent and heard, keys left
out: `probe/probe-<run>.log`.

## Answers (1.01.2027, `/home/bot/run/probe/probe-1798820120.log` in Tokyo; a calm coin, small n)

| line | answer | numbers |
|---|---|---|
| a1 `STOP_MARKET` | taken before any position | 5 of 5; answered 9.7 - 16.0 ms after the send (a plain order by WebSocket 1.1 - 3.5, middle 1.2, n = 35; the conditional ones went by REST: two roads, not one comparison) |
| a1 `STOP` | taken | 5 of 5; 10.5 - 12.7 ms |
| a1 `TAKE_PROFIT` | taken | 5 of 5; 9.9 - 11.3 ms |
| a2 | taken in one ms with the resting entry (33 - 56 us after it); **stays after the entry's cancel** | 5 of 5, 5 of 5 |
| a3 | fires and is rejected («Reduce only reject»), no fill, **gone** | 4 of 4 touched; trigger +0, +0, +0, +1 ms |
| a4 | taken in the ms of the market entry, fires | 12 of 12 taken; 4 of 4 touched fired; 11 of the 12 were stamped 3 - 6 ms after the fill, one 10 ms before it (not touched) |
| a5 | both stand when the spare is taken; the spare itself refused `-4509` right after the fill | spare 2 of 5 taken, the stop with a quantity 5 of 5 |
| b trigger / stop match / our sale match | **+0 / +0 / +2 ms** from the touching print | 3 of 3 each |
| b-race | the exchange's stop filled, our sale refused `-2022`, nothing left | n = 1 |
| b-over | a stop of twice what is held fills what is there, nothing left, no short opened | 2 of 2 touched |
| c1 | smallest `callbackRate` 0.1 %; `activatePrice` not needed | 0.05 and 0.01 refused `-2007` |
| c2 | match +1 ms from the turning print | 2 fired, 1 measured (the reader did not find the other's turning print) |
| d `QUEUE` | taken with `GTX` and `GTC`, the best price of our side | 25 of 25; the book did not move between send and stamp in any: **which book it takes is not answered** |
| d `OPPONENT_5` | `GTC` taken at the fifth price of the other side; `GTX` refused `-5022` | 5 of 5, 5 of 5; the book did not move either |
| e resting | the second refused `-4116`, one order | 5 of 5; the answers 27 - 216 us apart |
| e crossing | **once both were taken: two orders under one name, double the coins** | 1 of 5; the other 4 one order |

What follows from them:

- **Form A is taken** (`a1`, `a2`, `a4`): the stop can leave with the entry, before the fill. **Its whole road was not run:** no stop
  that stood before a fill was then touched. The exchange stamps `NEW` **4 ms after our send** (53 orders by REST: 3 - 9 ms, middle
  4), but the word of it comes 7 ms after that stamp (all other news 1 - 2 ms), and no level was touched sooner than 535 ms after it:
  from which ms the stop acts is not shown, 4 to 11 ms. A fill earlier than that is bare for the difference. The WebSocket's
  `algoOrder.place` was not tried.
- **Two plain market orders of the same calm run were stamped 19 and 23 ms after our send** (the other 71 within 2 ms); the stop
  sent with the first was stamped at 9 ms, 10 ms before its entry filled. So a conditional order does not wait where a plain one
  waits: the stop can stand before a held-up entry fills, and a level touched in between takes it away (`a3`) before the fill, the
  very case the mechanic is for. `REJECTED` comes 3 - 10 ms after the trigger.
- The stop on the exchange acts in the print's own ms; ours 2 ms later, in calm. **How long it waits in a rush is not measured.**
- `a3`: a level touched before the fill takes the stop away: the bot must hear `REJECTED` and keep its own sale for that lot.
- `b-over`, `b-race`: two sales of one lot do not open a short; with a second lot of the coin and side they could sell it (design below).
- `e`: one name on two lines is safe only for an order that rests (`GTX`); one that fills at once can be doubled. H-652 for the entry
  only, never for a sale or a market order.
- `-4509` of the spare `closePosition` stop right after a fill: 3 of 5 here; the bot asks again, as today.

`ORDERS` counts a conditional order as one, like a plain one, a refused double too; a cancel counts nothing. Limits 300 in 10 s,
1 200 in a minute.

**Not shown by these few calm orders:** a rush (the fired stop becomes a market order and may wait in the same queue as ours); Form A
in one piece; the price on a thin book; how often `e` doubles (1 of 5 = 0.5 - 72 %); shorts; which book `QUEUE` takes.

## Design of the own stop (paper; no code until the answers)

**Level.** Level = our price x (1 - side x s), s = a quarter of the blow (spec 9.1, 9.2), rounded towards the fill (16A.12). The entry
is post-only, so our price is the limit's: the level is known at the send.

**One difference from the rule as counted.** Today the bot sends a limit at the level and, 100 ms later, a market order (9A). A stop on
the exchange is one order: `STOP_MARKET` takes at once. Version 4 with a market order at the level is **not counted**; it is counted
before the stop goes live.

### Form A, if it stands before the fill (`a1`, `a2` taken)

- The entry and a `STOP_MARKET` (quantity = the entry's, side closing, `positionSide`, id tied to the lot) leave in one ms.
- **Entry ends with nothing filled** (cancelled, expired, refused): `DELETE` of the stop on that news. The stop must go: left behind,
  it would sell a later lot of the coin and side at a stale level.
- **Level touched with nothing held**: our post-only rests on the near side of the level, so a print that reaches the level has gone
  through our price and filled us; the bare touch is the refused or just-cancelled entry. By `a3` the order is then gone; if an entry
  fills after that, the hands hear `ALGO_UPDATE` and send the stop again.
- **The stop is refused or unanswered while the entry is taken** (`-2021`, a cut answer, a limit): until the stream says `NEW` for the
  stop, the bot's own sale at the level stays armed; a stop refused or unheard is sent again on the first news of a fill, as in Form B.

### Form B, if it is taken only with a position (`-4509` or the like)

- Sent on the first news of a fill, quantity = filled, asked again after `-4509` as the spare is today.
- It saves the road and the queue at the exit only; nothing at the entry. The lot is bare from the fill to the stop's arrival.

### Both forms

- **Part fill and the third sold at +2.5 %.** Two stops leave with the entry, 1/3 and 2/3 of it, at the same level. When the third is
  sold, only the 1/3 stop is cancelled: the lot is never bare, and at most a third of another lot is at risk until the cancel is
  answered. Cost: one more order per entry; a third of 20 $ is above the 5 $ minimum. What a stop larger than a part-filled lot does is
  `b-over`.
- **Our sale against the exchange's stop.** In hedge mode a `SELL` with `positionSide=LONG` only reduces the long: it never opens a
  short, and what is over the position is refused (`-2022`, our sale, n = 1)
  or cut to what is held (the stop, n = 2). **That is not enough**: the side's position is one sum, so with a second lot
  of the coin on the same side the stop and our own sale of one lot can both fill and sell the other lot. Therefore while the exchange
  stop of a lot stands the bot sends no sale of its own for the same reason (the level): it waits for the stop's news. For any other
  exit (colour, silence) it cancels the stop and sells after the cancel is answered; `-2011` to the cancel = the stop has fired, the
  fill is waited for. A wait without news ends in: cancel, then market sale; the wait is a number **not known yet**: line `b`
  gives 0 ms in calm, and a wait set from it would run out in a rush before the stop's own news. When the lot is the side's only one, cancel and sale may
  leave together.
- **A dead bot.** The 10 % `closePosition` stop stays as it is if `a5` says both stand; else the own stop replaces it. A countdown that
  runs out takes conditional orders too: the rule of today (it runs over a side held only while an entry rests) holds for both.
- **A start** cancels the bot's old conditional orders of its runs, as it learns them from its list now.
- **Order limits.** An entry becomes three requests (order, two stops) and a cancelled one six. Three of them count in `ORDERS` (300 in 10 s), cancels do not; the peak of entries in 10 s with this doubling is **not counted** yet.

## Built (1.01.2027, branch `t3/tk1129-own-stop`, setting `own_stop off|market|limit`, absent = off)

Form A, on the made-up exchange only: nothing of it has run on the exchange. Off = no own stop is made, the bytes sent are as before.

- **Send.** With the entry the core makes two closing orders `OwnStop` at the level (1/3 and 2/3; one where a third is under the
  smallest order). `market` = `STOP_MARKET`, `limit` = `STOP` with the limit at the level and the market sale 100 ms after the
  trigger. `clientAlgoId` = the order's id `r<run>-<n>`. **They go by REST (`/fapi/v1/algoOrder`, the resting 10 % stop's door and
  signing), behind the entry, not by the order connections**: the brief names both, and only the REST door was probed;
  `algoOrder.place` over WebSocket was never tried.
- **Level.** Until the stream says `NEW` the bot's sale at the level is armed. After it the bot waits; after `OWN_STOP_WAIT_MS` = 60
  (not measured in a rush) it cancels, and sells on the answer. `-2011` to the cancel = it has fired, the fill is waited for. A cancel
  with no answer holds the coins 60 ms more, then the sale goes anyway (added here: the exchange refuses what is over).
- **Nothing filled**: both cancelled, again until confirmed; while a 429 / 418 pause runs nothing leaves. **Rejected or expired before
  the fill**: the bot's sale is armed again, one new stop per part at the first fill (not where the refusal is heard after
  the fill: then the bot's sale alone covers the lot).
- **Third sold**: only the 1/3 stop is cancelled. **Any other exit**: both cancelled, the sale leaves beside the cancel (the core holds
  one lot a coin and side, so no lot sells another's coins).
- **Around.** Guard: its `algoOpenOrders` of a coin takes them too. Spare stop: they are not counted as it. Start: a dead run's are
  cancelled as the list shows them. `cancel_all` and the countdown take them. Limits: each stop counts one order; none leaves when the
  entries' room (240 in 10 s, 960 a minute) is gone, the entry still goes.
- **Record.** `own-stops-DATE.tsv`: our send, answer, `NEW`, the first print through the level and when heard, trigger, match, cancel
  and its answer, status. The reader `road` shows an own stop's exit as `stop`, its print the touching one.

**Repaired after the verifier's walks of 2.01** (`docs/research/reviews/tk1129-verifier-2027-01-02-own-stop.md`):

- **A held entry** (our own limit; code 0 or -1015, the order never left): each of its stops ends on the hands' word that it never
  left, also when that word comes after its cancel was made; nothing more is cancelled or asked.
- **A stop the core has given up** and the exchange's list still shows: the hands cancel it (alive = its ledger row is open).
- **408, -1006, -1007 to a stop's POST** are no refusal: the exchange may have taken it; the stream and the list decide.

**The drill step** (`--own-stop`, `bot/live/src/drill/own.rs`), one calm coin, at most 17 $ a lot, run once with `own_stop market` and
once with `limit` in a copy of the settings; the bot stopped, the account flat, the safety program running, as in the commands below:

```
./alpha-bot-live-probe drill --coin XRPUSDT --settings settings-own --key bot.key --dir own-drill --own-stop --send-orders-to-the-real-exchange
```

First an entry 3 % under the price with its stops: all cancelled, none left. Then an entry at the ask less one tick (repriced, up to
10 min); the level is 3 ticks under the entry (under the bid where the spread is wider), not version 4's distance, and the third's sale
rests at + 2.5 %. The level is waited for 120 s, then the step cancels and sells by itself. It prints for each stop: send, `NEW`,
touching print (from `aggTrades`), trigger, match, our hearing, cancel, status; the last line is `own stop: PASS` or
`own stop: FAIL <why>`. Where a third is under the smallest order it says so and sends one stop.

**Two more exit paths** (`drill/exits.rs`, long then short, a 6 $ lot each; same conditions, no `own_stop` setting needed):
`./alpha-bot-live-probe drill --coin XRPUSDT --settings settings-own --key bot.key --dir exit-drill --stop-unfilled --send-orders-to-the-real-exchange`
and the same with `--spare-stop`. PASS = one line a side, `stop-unfilled long: PASS ms after the trigger print: triggered +a, match +b,
known +c, position zero +d …; market sent +e after the trigger` (e ≥ 100); `spare-stop long: PASS …; the bot sent no sale`. Any FAIL
cancels all of the coin, sells by market, exit code 1. Cost (estimate, not measured): four round trips of 6 $, under 0.05 $.

**The stop stood out** (setting `own_stop_out <bps>`, 0 - 300, absent = 0 = as above; 2.01.2027, not live). The two orders stand that far beyond
the lot's level (trigger and limit, on a whole tick outward); `own-stops-DATE.tsv` carries the level sent. Two roads at a print of the **true**
level: (1) the lot's own 9A sale goes at once for the whole lot, by an order connection, and nothing is cancelled yet; when the exchange says
the sale has filled, the stops are cancelled (REST). (2) A sale refused, or one that never arrives, leaves the stops resting: at their price
the exchange triggers them and sells. A run through both prices in one ms sends both: the exchange sells what is held once and refuses the
rest (`-2022`, raising no alarm here). The take's third cancels its stop as before; any exit other than the stop cancels both at once.
Refused at start: over 300, without `own_stop`, or wider than the price band (`PERCENT_PRICE`) of a traded coin. The distance from the
entry is the level's (up to 5 %) and this, so it can pass a 3 or 5 % band; whether the exchange takes such a stop is **not known** (a
refused one leaves the lot's sale armed at the level).
At the touch the take is cancelled and its third goes by market beside the 9A limit, as today. Cost in the made worlds: 10 lots stopped at
once send 60 orders, 420 messages in 10 s (at the level: 50 and 320).

**Way back:** the same build with `own_stop off` and a restart: the start cancels what stands and sells the lot. Do not go back to the
older build directly: it refuses the line `own_stop`, and a `state.txt` with a row `own` reads as not whole.

**A dead machine:** a `limit` stop that the price jumps over stays unfilled; what covers the lot then is the exchange's 10 % market
stop and the safety program, and a lot just filled may not have the 10 % stop yet. `limit` needs a living bot, `market` does not.

**Measured since:** the triggered order's `clientOrderId` is the `clientAlgoId` (8 of 8). **Not measured:** REST `DELETE` under load; the 60 ms wait in a rush; Form A's whole road (send to fill) on the exchange; the money of a market
order at the level against version 4's limit.

## Tonight, as commands (on the Tokyo machine, user `bot`, `/home/bot`)

Build on srv from the branch head, copy beside the running binary, do not overwrite it:

```
cargo build --release -p alpha-bot-live        # on srv; copy target/release/alpha-bot-live to Tokyo as alpha-bot-live-probe
# before 1: if state.txt in the bot's directory names XRPUSDT, take another quiet coin for the probe
systemctl stop bot-live                        # 1. the bot stops; its silence fires the safety program: all cancelled and sold
#    WAIT for the line «guard: Flat» of the safety program. Without it do not go on: the bot's lots are still being sold
bash /root/launch.sh guard                     # 2. only after «guard: Flat»: the safety program anew, its mark cleared
./alpha-bot-live-probe probe --coin XRPUSDT --settings settings --key bot.key --dir probe --send-orders-to-the-real-exchange   # 3.
#    WAIT for «guard: Flat» again, also after «probe end: flat»
# 4. the probe's silence has fired the safety program: anew, as in 2
# 5. the bot as it was started, plus, at every start until the bot's first own fill: --accept-trades-not-in-the-state-file
```

The flag of 5 is needed because the probe's trades are of no lot the bot's state knows: without it the start stops. The probe itself
refuses to start unless the account is flat with no order.

## Exit drills on the real exchange, 2.01 05:37 - 05:43 UTC (measured; XRPUSDT, 8.4 coins ≈ 6 $, `bot-live` stopped)
- Safety program, a hand's lot: bought 1798868231841, sold 1798868234092 (2.25 s), client id `g…-1`; `guard.log`: `Fired(Silence)`, `Flat`.
- `--stop-unfilled` long PASS, ms after the trigger print: triggered +0, market sent +102, match +102, position zero +103.
- `--stop-unfilled` short: level not touched in 60 s (no fault). `--spare-stop` long: price did not come in 60 s (level 0.7164, lowest public print 0.7166).
- `--spare-stop` short PASS: match +14, position zero +15 ms; the bot sent no sale. Logs: Tokyo `/home/bot/run/exit-drill/`, srv `run/exit-drill/`.
- Guard at 05:45:02, once: `Failing("the positions: 400 -1021")` (stamp refused). By the code (`bot/guard/src/lib.rs`): asks `/fapi/v1/time`, sends nothing signed until it answers, reads the positions at once after.
- Blind for one round trip of the time plus one read (model: ≈ 10 ms at the drills' 5 ms; not measured); a time request unanswered or refused: again 1 s later. Why the stamp was off: not established.
