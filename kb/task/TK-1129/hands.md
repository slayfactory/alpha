# TK-1129: the hands (`bot/hands`), the guard (`bot/guard`)

Tried only against a made exchange. No key, no signed request to Binance, no order. No bot binary joins feed + core + hands yet.

**Held in tests** (`bot/guard/tests/whole.rs`): spec § 17 ends flat; 1 419 lots with 26 cuts and about 200 dropped connections end
flat by the exchange's count, at most 304 $ held, guard quiet; a killed bot is sold out by the guard 0.9 - 1.1 s later; a restart
closes what agrees, and opens nothing on what does not.

**An order in doubt** (made road 4 ms each way; live, add the real road): cut connection 8 ms; silent connection 505 ms; an order
that never arrived 4.0 s (the core asks twice, 3 s apart; 1.07 s before its accounting was repaired). A request unanswered 500 ms is asked about on the spare; closes are asked first, entries last.

**Never sold twice** (bot and guard): the guard sells after 1 s without a pulse; a bot whose own last pulse is over 700 ms old sends
nothing until the guard answers that it has not fired; a guard that has fired says so for good. It only closes.

**Speed** (loopback on srv, kernel's receive stamp to the return of the order's write, 40 orders a second, no allocation):
**69 / 142 µs at 50 / 99** (max 1.1 ms, n 2 000, load 1.3), beside the bench's 41 / 125. Under load 6.6: 134 / 338.
By stage, on a loaded machine: the order's text 6 - 9 µs, the send 25 - 48 µs (TLS and the kernel; here the write also wakes the
made exchange's sleeping thread). The bench's rig differs, so the gap is not split further.

**Only the first live 20 $ orders can show**
1. That the account takes our orders at all: hedge mode (`LONG`/`SHORT`), leverage and margin are set by hand, not by the bot.
2. That `session.logon` with our Ed25519 key is taken, and the listen key's stream path delivers.
3. The order road and the news road in ms; how often a post-only entry arrives after the price is back and is refused (`-5022`).
4. Whether `order.status` right after a cut already knows the order: `-2013` for a live order would end its lot too early.
5. Which of a fill's two news (reply, stream) comes first, and their trade ids and totals as we read them.
6. The real codes and counts at the limits (`-1015`, `-1003`), and the weight the lists take of the minute's 2 400.
7. The guard's market close on a real position: rounding, `-2022`, a coin that does not trade.

**Not covered**
- Machine or network dead: neither the bot nor the guard sells; only stops resting on the exchange protect.
- The guard arms with the first pulse: started again beside a dead bot, it does nothing.
- After a restart lots are not restored, they are closed (16A.14); the brake counts their price, not their fees.
- The order's text is not made before the trigger (under 10 µs of the total).
- Keys: `ALPHA_BINANCE_KEY_FILE`, mode 600, API key then the PEM. State: one file, whole or refused; a failed write stops entries.
