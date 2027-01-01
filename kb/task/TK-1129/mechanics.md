# TK-1129: five mechanics of the exchange, and the lot's own stop (В-410)

Status: probe written, **not yet run on the exchange**; no answer below is filled in; no code of the stop.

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

## Answers (to fill from the log)

| line | answer | numbers |
|---|---|---|
| a1 `STOP_MARKET` | | |
| a1 `STOP` | | |
| a1 `TAKE_PROFIT` | | |
| a2 | | |
| a3 | | |
| a4 | | |
| a5 | | |
| b trigger / stop match / our sale match | | |
| b-race | | |
| b-over | | |
| c1 | | |
| c2 | | |
| d `QUEUE` | | |
| d `OPPONENT_5` | | |
| e resting | | |
| e crossing | | |

Also to read in the log: `rateLimits` of the WebSocket answers before and after a conditional order (does it count in `ORDERS`).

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
  short, and what is over the position is refused, cut or expired: not known (`wire.md`, open 3); `b-race` and `b-over` show it. **That is not enough**: the side's position is one sum, so with a second lot
  of the coin on the same side the stop and our own sale of one lot can both fill and sell the other lot. Therefore while the exchange
  stop of a lot stands the bot sends no sale of its own for the same reason (the level): it waits for the stop's news. For any other
  exit (colour, silence) it cancels the stop and sells after the cancel is answered; `-2011` to the cancel = the stop has fired, the
  fill is waited for. A wait without news ends in: cancel, then market sale; the wait is a number, set from line `b`
  (its longest trigger to match), before any code. When the lot is the side's only one, cancel and sale may
  leave together.
- **A dead bot.** The 10 % `closePosition` stop stays as it is if `a5` says both stand; else the own stop replaces it. A countdown that
  runs out takes conditional orders too: the rule of today (it runs over a side held only while an entry rests) holds for both.
- **A start** cancels the bot's old conditional orders of its runs, as it learns them from its list now.
- **Order limits.** An entry becomes three requests (order, two stops) and a cancelled one six. Whether a conditional order counts in
  `ORDERS` is read from the probe's log; the peak of entries in 10 s with this doubling is **not counted** yet.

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
