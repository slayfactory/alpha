# TK-1129: the first day on a real account

**Machine:** Linux, 2 cores or more (one is the bot's: `--spin --cpu 1`; the small machine in Tokyo runs WITHOUT `--spin`: it would eat its processor credits), clock kept by `chrony`, a fixed public address.
**Nothing else runs on the bot's machine:** beside other work `--spin` is the slower one (pauses up to 50 ms).

**Key: system generated** (an API key and a secret, signed by HMAC; what an account without VIP / Pro can make, В-408). On
the exchange: create a «system generated» key; rights **reading and futures, no withdrawal**; access bound to the machine's
address **18.178.158.100**. The secret is shown once. On the machine, no step «make the key»:
`(umask 077; cat > /home/bot/bot.key)`, paste the API key, Enter, the secret (64 letters and digits), Enter, Ctrl-D (nothing goes into
the shell's history). The file is `/home/bot/bot.key`, **never under `/home/bot/run/`**: the page's puller copies that folder to srv (the commands
below are run in `/home/bot`, so `bot.key` names that file). The program tells the kind of key by the file's form and refuses anything else, or a file others may read.
With this key no `session.logon` is sent: each order connection first asks `v2/account.balance` (signed, weight 5), each request
is signed. A refusal (`Stop(-1022 | -2014 | -2015)`: signature, key, address or rights) opens nothing.

**Key: self-generated Ed25519** (kept ready for a VIP / Pro account): made on the machine, only the public half leaves it, the
same rights. `openssl genpkey -algorithm ed25519 -out ed.pem; openssl pkey -in ed.pem -pubout` (that text goes to the
exchange), then `( echo APIKEY; cat ed.pem ) > bot.key; chmod 600 bot.key; rm ed.pem`.

**Account:** a sub-account with 100 USDT in USD-M futures, made by hand. Hedge mode and **10x, cross on every coin** are set by
`prepare` (step 5); a coin whose maximum is under 10x is not traded. The live bot reads `symbolConfig` and the brackets: a coin that is otherwise takes
no entry (one `Mode(coin)` alarm), the others do; a new listing comes with the exchange's default and passes the same check before its
first trade (run `prepare` again for it, the bot stopped).
Seen on 1 January 2027: `prepare` set 510 crypto perpetuals (0 refused), the shares and other contracts of the exchange's list stay as they
were, so every start says one `Mode(coin)` that names the first of them. It is no fault: they are never traded.

**Commands, from an empty machine:**
1. `apt install build-essential git curl chrony`, rustup; `git clone`; `cargo build --release -p alpha-bot-live -p alpha-bot-guard`.
2. `settings`: `order_usd 20`, `max_out_usd 420` (step (b) of the ladder: 16 entries resting and 5 orders of open lots), `api`, `stream`, `rest`, `archive` (each `name:port`, the four hosts of the
   exchange's USD-M documentation), `guard /home/bot/guard.sock`.
3. The safety program, in its own terminal, kept running: `ALPHA_BINANCE_KEY_FILE=bot.key ./alpha-bot-guard /home/bot/guard.sock /home/bot/guard.mark 500` (the last: the
   room in $ it lets the bot hold).
   **Every end of the drill or of the bot fires it** (the pulse stops): it sells what is held and its mark stands. So before the
   next command of steps 6 - 8, stop it (Ctrl-C) and start it again with `--clear-the-fired-mark` added. After a firing in live
   trading do that only once a man has looked at the account.
4. No key, no order: `./alpha-bot-live run --dir dry --spin --settings settings` (step (a); with the settings the sizes are the
   flat 20 $). Ctrl-C ends it. A live run is never given a directory of a dry one: their rows would be in one file.
5. The account: `./alpha-bot-live prepare --settings settings --key bot.key --send-orders-to-the-real-exchange`. It sends no
   order; it prints each change and each refusal. A refused hedge mode stops it (open orders or positions: close them).
6. The drill, one quiet coin: `./alpha-bot-live drill --settings settings --key bot.key --coin SYMBOL --dir drill
   --send-orders-to-the-real-exchange`. Each step says «as written»; the first «DIFFERENT» stops with all cancelled and closed. At
   most 45 $ out. It also shows what rests on the exchange for a dead bot: (ix) the `STOP_MARKET` of each side, 10 % off, in the
   exchange's own list; (ix-b) the long's stop is cancelled and sent again under its old number: the line says the exchange's
   code and what the hands did (a number not taken again: they put the stop back under a new one, within 75 s; the long is bare
   for that long); (xi) flat, no stop left; (x) a `countdownCancelAll` let run out with nothing held: the resting order goes.
   The real countdown takes the coin's stops too (1 January 2027): (ix) looks that none of the hands' runs over them.
   Everything said is in `drill/drill-*.log`.
   **Then stop the safety program and start it with `--clear-the-fired-mark`.**
   **How old the exchange's list of stops is:** for each stop the log says `on the list asked M ms after taken`, or
   `not on the list asked M ms after taken` first (the bot: `stop list` lines of `events-*.log` with the coin; the drill: `the list
   of stops asked M ms after taken, named true/false`); M under 0 = a list asked before the answer already shows it; M near 1 000 with no `not` = the list is under 1 s old.
7. Kill and restart. In one line. `--leave-a-lot` sends no pulse, so no safety program sells that long: until the start of the
   next command only its stop, 10 % off, holds it. The line kills the safety program to start it with a cleared mark: `./alpha-bot-live drill --settings settings --key bot.key --coin SYMBOL --leave-a-lot --dir leave
   --send-orders-to-the-real-exchange; pkill -KILL -x alpha-bot-guard`. A long of 20 $ stays open with its stop. Start the safety
   program with `--clear-the-fired-mark`, then `./alpha-bot-live run --live --spin --dir leave --settings settings --key bot.key
   --send-orders-to-the-real-exchange`. Look at the account: the start hands the long to the core, which sells it (rows
   `market restart`). Ctrl-C within a few minutes (no entry goes before 17 minutes of warm-up).
8. The first 20 $ orders: start the safety program with `--clear-the-fired-mark`, then the command of 7 with `--dir live` (on the small machine `--dir run/live` and without `--spin`).

**Stop everything, one command:** `pkill -KILL -x alpha-bot-live` — the safety program cancels and sells within a second of the
silence. It must be running and have heard the bot. If it is not: «cancel all» and «close all» on the exchange by hand.

**Alarms** (`live/events-*.log` and the terminal):
- `Fired` / guard `Fired(Silence | Over | Unknown)`: the safety program sold all (no pulse; over 500 $ held; a coin the bot did not
  name). Nothing more is sent. Look at the account, then start both anew.
- guard `Failing(..)`: its own requests fail: it cannot protect; the bot opens nothing while it says so.
- `Fenced`: the bot stalled, or the safety program is gone: no new order until it answers (once at every start is normal).
- `Stop(code)`: the exchange gave a code after which nothing is opened. `Foreign`: an order or fill the bot did not make.
- `Differs`: the account is not what the state file or the bot's count says: nothing is opened until they agree. An account that
  is flat with no order settles itself; else settle it by hand.
- `NotOurs` (trades the state file has not seen; `--accept-trades-not-in-the-state-file` takes them): nothing is sent, the program
  ends. `Mode(coin)` (leverage or margin of this coin and maybe others): no entry in them. `Leftover(coin)`: a coin of before the start still held, the guard will sell.
  `Unguarded(coin)`: the exchange would not take its resting stop. `Clock`: the time is not known within 2 ms.
- `Lost(0 | 1 | 2)`: an order connection or the account's stream dropped; it is made again.
- `Unsendable`, `Unreadable`, `Spilt`, `Disk` («the state is not on disk»): the bot's own fault: stop, keep the logs, do not restart
  before it is understood.

**Learnt on 1 January 2027:** a close under 5 $ is taken in hedge mode (3.97 $, step (vi)).
**Not known until now:** the shapes of `symbolConfig` and `balance` are read as the documentation writes them.

## The trial day's start (1 January 2027)

- The drill walked «as written» from (i) to (xi) on build a5d746674; kill and restart on c5b132d00: the start sold the left long
  0.6 s after it began, the account flat, 100.88 $.
- 12:20:34 UTC: `bot-live` on build c5b132d00, all coins of ours but the five with Chinese names, which the requests cannot carry (510 of 515), orders of 20 $, `max_out_usd` 420, version 4 of the spec; entries after the
  1 040 s of warm-up. One `Mode` alarm at the start and again an hour later is BTCDOMUSDT (an index), not a coin of ours.
- A start that ends with `NotOurs` in a folder whose mark is still 0: do not start again (the second start skips the check); look at
  the account first.
- **The first trade, 14:08:00 UTC:** MAGMAUSDT long, 5 coins at 3.33576, sold at 3.34131 after the stop's print, +0.0161 $ by the exchange's fees
  (the bot's own record says +0.0196: it counts the fee after the broker's share). On the exchange's stamps, signal print = 0: entry
  received +2, not in the book before +10, filled +13; stop print +22, sale received +24, matched +30. The wait at the exchange
  (8 - 11 and 6 ms; one trade, a queue by our reading) is counted over the year on `t3/tk1129-exchange-queue`.

## Coins that misbehaved (1.01 12:20 UTC - 2.01 00:10 UTC)

`alpha-bot-replay troubles --rec /root/bot-page/run/live --log /root/bot-page/run/live.log` (srv, measured 2.01):

| coin | what | how often | what repairs it |
|---|---|---|---|
| BULLAUSDT | refused for its margin or leverage: no entry | 10 alarms | 10x cross (`prepare`, bot stopped); a maximum under 10x stays untraded |
| BTCDOMUSDT | the same (an index, not a coin of ours; builds from 816557a85 name it no more) | 4 | nothing |
| VTHOUSDT | a trigger dummy unanswered | 1 | nothing for money |
| 哈基米, 币安人生, 我踏马来了, 牛来, 龙虾 (USDT) | not traded: the requests cannot carry the name | each | a change of code: the name percent-encoded |

A `Mode` alarm names one coin a run, the first of the pool: other coins of the same fault are not in the record.
