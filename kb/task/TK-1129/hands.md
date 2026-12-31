# TK-1129: the hands (`bot/hands`), the guard (`bot/guard`)

Tried only against a made exchange. No key, no signed request to Binance, no order. No bot binary joins feed + core + hands yet.

**Held in tests**
- `bot/guard/tests/whole.rs` (core + hands + made exchange + guard): spec § 17 ends flat; 1 000 lots and more with cuts end flat by
  the exchange's count, guard quiet; a killed bot is sold out by the guard 0.9 - 1.1 s later; after a restart the core sells whatever
  the account holds.
- `bot/hands/tests/tapes.rs`, `loopback.rs`: the verifier's tapes of `c5dee0ac6`, each with what must hold.

**The rules of the second reading**
- Every signed order has a `recvWindow`: entries 100 ms (a setting), closes, cancels and questions 1 000 ms; the guard's 1 000 ms.
  `-1021` is a final refusal. An «unknown» reaches the core only for a question written after window + clock error + 500 ms. A clock
  error over 20 ms closes entries.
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

**Not covered**
- Machine or network dead: neither the bot nor the guard sells; only stops resting on the exchange protect.
- The guard arms with the first pulse: started again beside a dead bot, it does nothing.
- After the guard has closed something, or after a crash before the last write, the next start refuses the account (the flag).
- Lots are not restored: the core sells what it finds (two words of the account).
- A whole message read from the socket together with the end of TLS is dropped; the lists asked after a gap tell it again.
- Keys: `ALPHA_BINANCE_KEY_FILE`, mode 600, API key then the PEM. State: one file, whole or refused; a failed write stops entries.
