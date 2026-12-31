# TK-1129: the hands (`bot/hands`), the guard (`bot/guard`)

Tried only against a made exchange. No key, no signed request to Binance, no order. No bot binary joins feed + core + hands yet.

**Held in tests**
- `bot/guard/tests/whole.rs` (core + hands + made exchange + guard): spec § 17 ends flat; 1 000 lots and more with cuts end flat by
  the exchange's count, guard quiet; a killed bot is sold out by the guard 0.9 - 1.1 s later; after a restart the core sells whatever
  the account holds.
- `bot/hands/tests/tapes.rs`, `loopback.rs`: the verifier's tapes of `c5dee0ac6`, each with what must hold.

**The rules of the second reading**
- Every signed order has a `recvWindow`: entries 100 ms (a setting), closes, cancels and questions 1 000 ms; the guard's 1 000 ms.
  `-1021` is a final refusal. An «unknown» reaches the core only for a question written after window + clock error + 500 ms.
- The start sells nothing itself: coins go to the core as words of the account, only once no order of the earlier run stands; then the
  positions are polled once a second for 60 s. Entries wait until the account is flat or equal to the state on disk. A coin still held
  after 10 s is not named to the guard, which then **cancels and sells everything** and fences the bot.
- A pair orders + positions is believed only with no news of the account between its first question and last answer. `AskPosition` is
  answered by the positions alone, one question a second for all lots.
- Lists: 250 ms doubled to 5 s, `Retry-After` obeyed, half of the minute's 2 400 weight at most; their own thread, 2 s timeout.
- Trades newer than the state file on the account: nothing is sent, unless `--accept-trades-not-in-the-state-file`.

**An order in doubt** (made road 4 ms each way; live, add the real road): cut connection, the first question 8 ms; silent, 505 ms.
An order that never arrived is dead by the core's rule after two answers 3 s apart: about 4 - 5 s.

**Never sold twice** (bot and guard): the guard sells after 1 s without a pulse; a bot whose own last pulse is over 700 ms old sends
nothing until the guard answers that it has not fired; a guard that has fired says so for good. It only closes.

**The guard after its readings** (S1 - S7, G1 - G5)
- No print can kill it or the bot: a line that cannot be written is dropped and counted (`wire::say`). A full pipe that blocks is not
  covered.
- Nothing waits: positions, lists, cancels, four closes and the time each have a connection and a thread; pulses are read while they
  are in the air. The mark is written by its own thread, so a hung disk holds no close. An answer not whole 3 s after its request is
  given up (`http::Client::whole`).
- A guard started again beside a living bot: the bot's socket keeps the guard's path and connects again after a refused send; a bot
  that lost its guard opens nothing until a guard answers `Well`. The guard's pause delays its judgement by 300 ms once, not each time.
- At firing the orders of the named coins are cancelled and the positions read at once. If that read fails, is held by `429` or is not
  back in 300 ms, the closes go from the last one: hedge mode refuses what is not there.
- A cancel refused or unanswered goes again 1 s later. `Flat` is said only on both lists asked after the last cancel's answer.
- A close answered `429` goes again 1 s later; refused, at the next read, no sooner than 60 ms times the sides held (20 lots: at most
  200 orders in 10 s of the exchange's 300). Refused for its stamp (`-1021`): the exchange's time is asked (`/fapi/v1/time`) and the
  same close goes with it, so a local clock off by any amount still sells.
- Weight: positions 2 a second while selling (600 a minute), the lists at most 560 a minute, held also when the reply's header shows the
  address over 2 200; `429` stops the reads and lists for `Retry-After`. After `Flat` one read of the positions each 10 s.
- **`418` is the exchange's ban of the address: the guard sends nothing until `Retry-After` is over** (asking through a ban makes it
  longer). What still works then: the resting stop and the countdown, which are on the exchange; a person closing by the exchange's own
  app or site from another address.
- `alpha-bot-guard <socket> <mark file> <room, $> [--clear-the-fired-mark]`: it fires over the room and 1 %. The mark (armed or fired,
  since when, for which run) is on disk: started again it sells beside a dead bot, and a fired one stays fired until the flag. A torn
  mark is a fired one. A guard killed while its disk hung may have no mark of the firing.

**The clock**: the one who syncs it says the uncertainty (`Hands::clock_error`, half of the best round trip of the last minute). Over
2 ms (a setting), or nothing said for 2 minutes, closes entries and nothing else. Today only tests call it.

**What rests on the exchange for a dead bot** (never on the hot path: after the core's takes and closes)
- A `STOP_MARKET` of the whole side (`/fapi/v1/algoOrder`, `closePosition`, by the last price), 10 % from the first fill (a setting,
  on by default), cancelled when the side is flat; the start learns the old ones from their own list. The long walk with a 20 % one
  is the walk without it, lot for lot; at 10 % the made tape jumps over a few of our stops in one print, and those lots end too.
- One change in the core for it: after `-2022` a close waits 2 s at most while the account's word differs from the books. Without the
  wait a side closed by someone else (this stop, a hand) kept its lot sending refused closes for ever; without the 2 s a failing list
  left a stopped lot with no close. A man is told again each minute while the words differ or the refusals go on. In the long walk with
  the lists failing 60 s from the first refusal (account polled) the longest a stopped lot stayed open is 8.0 s; at `d9b832b17` it was
  63.6 s, 22 lots over 15 s (made time, measured).
- `countdownCancelAll` of 120 s for each coin with a resting entry, set again every 30 s while anything of ours rests there, switched
  off when nothing does (weight 10 each).
- At the start every coin must be cross at 10x (`/fapi/v1/symbolConfig`, one request), else nothing is sent.
- `Hands::cancel_all` (for the program's stop) and the guard cancel by both roads; the guard takes a stop away only once its side is
  flat.

**Speed** (measured, loopback on srv, 2 000 orders a run, load 1.8 - 2.3; frame in to the order's bytes written, us; before =
`c5dee0ac6`, after = `2e7e3dc83`, cold = after without the text written each turn; p50 / p99 of three runs):
before 70 / 145, 73 / 174, 74 / 185; after 68 / 165, 67 / 144, 65 / 160; cold 71 / 159, 75 / 142 (third run disturbed, not counted).
So p50 73 -> 67, the warm text worth 4 - 8 us of it; p99 does not differ beyond the noise. The second reading's bench, which pins its
far end, gives the text alone 8.5 us cold, 0.8 us warm.

**Only the first live 20 $ orders can show**
1. That the account takes our orders at all: hedge mode (`LONG`/`SHORT`), leverage and margin are set by hand, not by the bot.
2. That `session.logon` with our Ed25519 key is taken, and the listen key's stream path delivers.
3. The order road and the news road in ms; how often a post-only entry arrives after the price is back and is refused (`-5022`).
4. **Whether an entry's window of 100 ms is over the one-way road from the bot's machine**: if not, entries are refused `-1021`.
5. Whether `order.status` right after a cut already knows the order.
6. Which of a fill's two news (reply, stream) comes first, and their trade ids and totals as we read them.
7. The real codes and counts at the limits (`-1015`, `-1003`), and the weight the lists take.
8. The guard's market close on a real position: rounding, `-2022`, a coin that does not trade.
9. **The resting stop**: that the account takes it; its parameters and codes (`-4116`, `-4130`, `-2011`, `-2021`) are read from the
   pages and third parties, not seen; which client id the order it makes carries (we also know it by `STOP_MARKET` + close-all).
10. **Whether `countdownCancelAll` leaves the resting stop alone: not known.** If it cancels it, the stop of a dead bot is gone 120 s
    after the last heartbeat.
11. The round trip to the clock from the bot's machine: over 4 ms and nothing is opened.

**Not covered**
- Machine or network dead: neither the bot nor the guard sells; the resting stop holds the coins, the countdown takes the entries.
- A stop that the exchange refuses is said (`Unguarded`) and not tried again until the side is flat.
- A fill by the resting stop while the bot was dead is a trade the state has not seen: the next start needs the flag.
- After the guard has closed something, or after a crash before the last write, the next start refuses the account (the flag).
- Lots are not restored: the core sells what it finds (two words of the account).
- A whole message read from the socket together with the end of TLS is dropped; the lists asked after a gap tell it again.
- Keys: `ALPHA_BINANCE_KEY_FILE`, mode 600, API key then the PEM. State: one file, whole or refused; a failed write stops entries.
