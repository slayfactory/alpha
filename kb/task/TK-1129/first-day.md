# TK-1129: the first day on a real account

**Machine:** Linux, 2 cores or more (one is the bot's: `--spin --cpu 1`), clock kept by `chrony`, a fixed public address.

**Key:** made on the machine, only the public half leaves it. Rights: futures only, **no withdrawal**, bound to the machine's
address, self-generated **Ed25519** (`session.logon` takes no other).
`openssl genpkey -algorithm ed25519 -out ed.pem; openssl pkey -in ed.pem -pubout` (that text goes to the exchange), then
`( echo APIKEY; cat ed.pem ) > bot.key; chmod 600 bot.key; rm ed.pem`.

**Account** (by hand; the bot sets none of it): a sub-account with 100 USDT in USD-M futures; **hedge mode**; **10x, cross** (the
drill checks its own coin only; the live bot checks neither).

**Commands, from an empty machine:**
1. `apt install build-essential git curl chrony`, rustup; `git clone`; `cargo build --release -p alpha-bot-live -p alpha-bot-guard`.
2. `settings`: `order_usd 20`, `max_out_usd 420` (step (b) of the ladder: 16 entries resting and 5 orders of open lots), `api`, `stream`, `rest`, `archive` (each `name:port`, the four hosts of the
   exchange's USD-M documentation), `guard /home/bot/guard.sock`.
3. The safety program, in its own terminal, kept running: `ALPHA_BINANCE_KEY_FILE=bot.key ./alpha-bot-guard /home/bot/guard.sock`.
4. No key, no order: `./alpha-bot-live run --dir dry --spin` (step (a)).
5. The drill, one quiet coin: `./alpha-bot-live drill --settings settings --key bot.key --coin SYMBOL --dir drill
   --send-orders-to-the-real-exchange`. Each step says «as written»; the first «DIFFERENT» stops with all cancelled and closed. At
   most 45 $ out. Everything said is in `drill/drill-*.log`. **Then start the safety program anew** (the drill's pulse stopped).
6. Kill and restart: the same command with `--leave-a-lot --dir leave` (a long stays open), then
   `./alpha-bot-live run --live --spin --dir leave --settings settings --key bot.key --send-orders-to-the-real-exchange`. Look at the
   account: the start must close the long. Ctrl-C within a few minutes (no entry goes before 17 minutes of warm-up).
7. The first 20 $ orders: the command of 6 with `--dir live`.

**Stop everything, one command:** `pkill -KILL -x alpha-bot-live` — the safety program cancels and sells within a second of the
silence. It must be running and have heard the bot. If it is not: «cancel all» and «close all» on the exchange by hand.

**Alarms** (`live/events-*.log` and the terminal):
- `Fired` / guard `Fired(Silence | Over | Unknown)`: the safety program sold all (no pulse; over 500 $ held; a coin the bot did not
  name). Nothing more is sent. Look at the account, then start both anew.
- guard `Failing(..)`: its own requests fail: it cannot protect; the bot opens nothing while it says so.
- `Fenced`: the bot stalled, or the safety program is gone: no new order until it answers (once at every start is normal).
- `Stop(code)`: the exchange gave a code after which nothing is opened. `Foreign`: an order or fill the bot did not make.
- `Differs`: at the start the account is not what the state file says: nothing is opened; settle by hand.
- `Lost(0 | 1 | 2)`: an order connection or the account's stream dropped; it is made again.
- `Unsendable`, `Unreadable`, `Spilt`, `Disk` («the state is not on disk»): the bot's own fault: stop, keep the logs, do not restart
  before it is understood.

**Not known until now:** whether a close under 5 $ is taken in hedge mode (step (vi) answers it; «DIFFERENT» there is a finding,
not a fault of the drill); the shapes of `symbolConfig` and `balance` are read as the documentation writes them.
