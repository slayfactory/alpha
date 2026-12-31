# TK-1129: the joined program (`alpha-bot-live`: feed, core, hands on one thread)

Tried only against a made exchange. No key of Binance, no signed request, no order. Parts: `live.md`, `hands.md`.

**Start** (the mode is chosen once, never switched):
- dry (default): `alpha-bot-live run --dir DIR` — the core's acts go to the simulator. `--settings FILE` gives it live's sizes.
- live: first `ALPHA_BINANCE_KEY_FILE=KEY alpha-bot-guard SOCKET MARK ROOM_USD`, then
  `alpha-bot-live run --live --dir DIR2 --settings FILE --key KEY`.
- Settings, a `key value` a line: `order_usd` (20; 5 - 500), `max_out_usd` (required, to 500), `api`, `stream`, `rest`, `archive`
  (`name:port`), `guard` (the socket), `root_cert` (a made exchange only). 500 $ is the ceiling in code.
- An address that is not 127.0.0.1 also needs `--send-orders-to-the-real-exchange`.

**Refused before the first connection:** no settings or key file; a key others may read; a line unknown, doubled, missing or out of
bounds; a real address without the flag; a directory with `risk.tsv` (a dry run's paper count, marked `dry`). Dry refuses a
directory with live's `state.txt`.

**Refused before the first order:** a one-way account; a position the state file does not know (unless
`--sell-the-coins-the-state-file-does-not-know`); the guard's socket not there.

**Order of a start:** offset, contracts, state file, account → hands lay the state beside the account and close what is not ours to
keep → the past of the coins → entries. **Stop** (SIGTERM, SIGINT, `--minutes`): no new entry; up to 10 s for the open lots to end;
state written; what is left the guard sells when the pulse stops.

**Held in tests** (`bot/live/tests`): spec § 17 from frame to flat, no allocation on the first thread from the minute before the
blow; with a lot open a cut of the feed, a cut of the orders' connections, a kill and restart all end flat, the guard quiet; dry and
live over the same tape send the same four fields of each order (market, buy, price, quantity).

**Speed** (`road.rs`, srv, loopback, kernel's receive stamp to the return of the order's write, n 1 000): with `--spin` **73 / 166 µs** and 84 / 416 (two
runs, load 5) beside the hands alone 74 / 165 and 70 / 137 in the same minutes (69 / 142 in `hands.md`); without `--spin`, as started by
default, 161 / 581 and 177 / 768: the thread's 1 ms sleep, so `live` should be started with `--spin`.

**Only live orders can show:** everything in `hands.md`; whether the start's `positionSide/dual` and `positionRisk` reads parse as
made here; how often the real first answer differs from the simulator's (a take filled on one side only changes what follows).

**Not covered**
- `dry` sees no account: `AskPosition` is only logged.
- The core's repaired accounting (`t3/tk1129-loop` @ 3ed09c65f) is in this build; with it an order that never arrived stays
  in doubt 4.0 s (1.07 s before).
- A restart does not give the core its lots back: the hands tell it the account's coins and it sells them (rows
  `market restart`). The day's brake and launch count are kept in `state.txt`.

**While running** (16A.16): a changed `tickSize` / `stepSize` waits until the coin has no lot and no order, then the core and the
hands take it (`Hands::set_contract`); a new listing is fed on new connections and takes a row of the hands' table and of the
state file's names. No restart.

**The clock:** half of the offset's round trip goes to `Hands::clock_error`; over 2 ms no entry goes, closes do.

**At the stop** with nothing held the hands cancel every order and resting stop of ours; with coins still held the stop stays.
