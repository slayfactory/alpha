# TK-1129: `bot/live`, the feed and the dry run (step (a) of the ladder)

No key, no signed request, no order. Linux only; CI job «GC (bot/live)» builds, lints and tests it. `sh bot/live/srv.sh` does
the same on srv.

## Commands

| command | what it does |
|---|---|
| `alpha-bot-live run --dir D [--conns 2] [--spin] [--cpu N] [--minutes M] [--coins N] [--late-ms N] [--hold-ms 2000] [--no-old-step]` | dry run: feed, core, orders to `sim`, record |
| `… run … --feed-only` | the feed, the counts and the log alone |
| `alpha-bot-live warm --dir D` | only the past the core needs, and how far it got |
| `alpha-bot-live marketlot` | contracts whose largest market order is under 500 $ |
| `alpha-bot-live joincheck SYMBOL DATE` | joined raw prints beside the exchange's aggregates on an archive day |

## Threads

1. `bot-engine`: reads all connections, counts each trade id once, asks the core, pushes records. Sleeps in `poll` (1 ms) or
   spins (`--spin`, `--cpu`). Allocates nothing after the start (`tests/no_alloc.rs`: the feed, and the feed with core and
   `sim`).
2. `bot-disk`: every file, behind a fixed ring of 262 144 records. A full ring is counted (`ring_lost`), never waited for.
   `StepCount` runs here, after the decision (verifier: 209 - 276 ns a print).
3. `main`: `exchangeInfo`, the clock's offset, listings, connection renewal (23 h, the next slot 30 min earlier).
4. `bot-warm`: the past of the core; again after midnight.

## The feed

- `wss://fstream.binance.com/public/stream`, `<symbol>@trade`, every coin of our pool (below; 515 on 1 January 2027)
  on each of N connections; the other contracts keep their place in the coin table and are not listened to. `SUBSCRIBE` in batches of 200, 250 ms apart. Each line to one name takes an address
  none of the last four got (`bot/net/src/addr.rs`): on 1 January 2027 both price lines and the account's stood on one of the eight.
- Limits: 1 024 streams a connection, 10 incoming messages a second, 24 h a connection, ping every 3 min
  (<https://developers.binance.com/docs/derivatives/usds-margined-futures/websocket-market-streams>; read through a search
  result: the page itself answers automated fetches with an empty body).
- `X` other than `MARKET` is not a print for the core. A print counts once, when first heard. A replaced connection is dropped
  only after the new one has shown a print; a connection silent for 15 s while another talks is replaced.
- **Dry, a delay line before the core** (`line.rs`, `--hold-ms`, 2 s): prints wait and leave in the order of stamp, then id. A
  coin's gap of ids holds its later prints, and the other coins' from the stamp of its last print before the gap, up to 10 s;
  then it is a hole (`Core::hole`, blind). The dry clock is the newest stamp that left the line, so the core sees no delay. Room:
  524 288 prints; full = the first leaves early, counted, an `alarm` line.
- **Live, no line.** The moment an id jumps the coin may not send (`Why::Gap`). Filled within 2 s with every print given to the
  core in order: free again. A filled print that had to be withheld, or 2 s without it: a hole.
- **No word on any connection for 5 s:** every one is replaced, again every 5 s until one talks, with an `alarm` line.
- TLS: `rustls` makes the handshake, then our own TLS 1.3 record layer (`record.rs`) opens records in place: `rustls` 0.23
  allocates once per received record. A `KeyUpdate` ends the connection, and it is replaced.

## The size and the clock (`live`)

- **`size flat`** (the default): every order `order_usd`, at most 20 $; more is a refusal to start.
- **`size rule`**: 8.1 by the stop, the brake and the launch line (14, 15), on `deposit_usd` (required, to 500); `max_out_usd` is
  the deposit. It starts only in a state directory without flat orders' state (`size-rule.txt` marks it), so its count is empty
  (16A.14).
- **The clock:** an offset is taken only from a round trip under `clock_rtt_ms` (5). Entries close unless that offset is under
  3 minutes old and the quickest print of the last whole minute was heard 0 - 4 ms after its stamp; one `clock` line in the
  events log at each change. Exits go on. Half of the offset's round trip goes to the hands (`Hands::clock_error`): over 2 ms,
  or after 2 min without a word, they send no entry; a close goes.

- **`own_stop off|market|limit`** (absent = off): each lot's stop lies on the exchange from its entry on (В-410); turned on only after
  its money count, the critic and a verifier ([mechanics.md](mechanics.md), «Built»).

## The past (spec 16A.3)

| what | from where |
|---|---|
| yesterday's price step | own count of a whole day of raw prints, joined; else the public daily `aggTrades` zip of D-1, asked again every 10 min while missing; an empty list is never saved |
| what is traded | only a `PERPETUAL` on a crypto coin (`underlyingType` `COIN`) quoted in `USDT`, never a coin of `LEFT_OUT` (`bot/src/types.rs`: `LYNUSDT`, В-356): 515 of the 837 on 1 January 2027; the large coins that never move (В-409) go by a list counted each day, not built yet. The rest are not listened to |
| after a silence (16A.13) or a hole | the 240 closes of the traded coins off the list are asked again, printed coins first, 100 ms apart; a dry run on the stamps has no silence rule |
| a bar's end (11.4) | both close it 5 ms after its end: live by the clock, dry on the exchange's stamps |
| D-1 not out yet | dry and live: the step of D-2 stands, never finer than the exchange's tick now, until D-1's is out (asked every 10 min); the send's row says `oldstep`. `--no-old-step`: no trade. No D-2 either: no trade (16A.3). A step differs from the day before in 191 of 96 245 coin-days February - July, 56 of 41 073 October - December (the coordinator's count) |
| contracts | `exchangeInfo` every 10 min: one that stops trading or gets a settlement date is not traded at once, new ticks and lots hold from the moment the coin has no lot (live: until then the core and the hands keep the old ones, then both take the new in the running program, `Hands::set_contract`), a new listing is fed at once and takes a row of the hands' table; a coin first traded after the start of D-1 is not traded that day (`onboardDate`) |
| 240 closes | `/fapi/v1/klines` 1m, 100 ms apart, into `Bot::past_closes`; a minute with no trade goes as 0 |
| 1 040 s of bars | live prints |
| brake and launch rule | `D/risk.tsv`, written on change, read at start; an unreadable file stops the start |

Numbers with an exponent (`4.475E-4`, the archive's small prices) are read as such. A `steps-of-*.tsv` written by a build before
that is wrong for those coins: delete it and it is made anew.

Raw prints are joined as the exchange joins them before `StepCount` (same price and taker side, consecutive, within 100 ms:
<https://developers.binance.com/docs/derivatives/usds-margined-futures/websocket-market-streams/Aggregate-Trade-Streams>).
Measured on 2026-12-29:

| coin | raw prints | exchange's aggregates | joined by us | same start |
|---|---|---|---|---|
| 1000PEPEUSDT | 919 181 | 221 081 | 221 262 | 220 993 |
| SOLUSDT | 1 064 660 | 195 154 | 195 455 | 195 052 |
| TAOUSDT | 672 616 | 166 203 | 166 435 | 166 062 |

First start on srv, all coins: 535 s; 833 with a step (all from the archive), 833 with closes.

## Market order size (31.12)

0 of 833 contracts cannot sell 500 $ by one market order (`MARKET_LOT_SIZE` at the last price).

One contract, `ETHBTC`, is quoted in BTC. The core counts sizes as price × coins = dollars, so a quote that is not a dollar
stablecoin (USDT, USDC, USD1, U) is fed and never traded.

## The dry run

`core.rs`: `Dry` = `main_loop::Bot` + `sim::Sim` (road 4 ms and 4 ms, no book). The simulator gets the prints of coins that
have had an order, one millisecond of a coin at a time: at its next millisecond, 2 ms after it was first heard, or before a
cancel that arrives later than it.

**The late limit (16A.13, 16 ms) is a setting, off by default.** srv is in Europe and the exchange in Tokyo: news is about
118 ms old when heard, and with the limit on no order can ever leave. With it off the core and `sim` run on the exchange's
stamps, as the replay does (a print is heard 4 ms after its stamp; with no print at all for 60 s real time moves the clock on, so
silence still shows), and each send in `sends-DATE.tsv` says «would have been late by N ms» in real time. Silence and blindness
stay on. **Dry never refuses a post-only, the exchange does:** an entry the price has passed on its arrival (the last print of the
blow's millisecond or the next) gets a row `would`, flags `would be refused`; dry still fills it. `--late-ms 16` gives the core the real time of hearing. So srv tests the logic and the feed; the time is tested later
from a machine in Tokyo.

`tests/dry.rs` takes spec 17's trade through this adapter: heard at once and 118 ms late with the limit off (entry, take and
rest closed), 118 ms late with the limit on (nothing sent).

## The record (`D/`)

| file | content |
|---|---|
| `minutes-DATE.tsv` | per minute: prints, repeats, missing, late, withheld, news delay 50/90/99, receive stamp to end of `Core::on` 50/99/99.9/max, the same from the read's return 99.9/max, ring lost |
| `missing-DATE.tsv` | lost trade ids per coin and hour |
| `lines-DATE.tsv` | per feed line and second: prints, first copies, bytes, lateness, socket wait, address, reconnects, `TCP_INFO` ([lines.md](lines.md) § 4); ≈ 16 MB a day with two lines (model) |
| `events-DATE.log` | connections, holes, every note of the core |
| `sends-DATE.tsv` (older than two days: `.tsv.gz`) | per sent order: the coin's prints of 1 s before and 60 s after, heard time and connection |
| `ticks-DATE.tsv` | each coin's public `tickSize`, saved once a day; the comparison holds «today's tick» to it and prints the `held` rows |
| `steps-of-DATE.tsv`, `risk.tsv` | state |

A hole of a coin's trade ids that is given up (not filled in 2 s, or filled by a print too late for the core) is one line:
`<ns>\thole\t<COIN> from=<id> from_ms=<T> from_px=<price> to=<id> to_ms=<T> to_px=<price> lost=<to-from-1>` (`\t` = tab): the last
print before it and the first after; jumps that come while it is open widen it to the last one. A line the queue had no room
for is an `ALARM` line with their count.

`events-DATE.log` also says: each `start`, each stop of the unit, `coins` once a minute (how many are held by which clock),
`blind` beside each blow refused `Blind` (which clock and how much is left, `blind.rs`), and `position asked`.

## Runs on srv, 31.12 (all 833 coins, 2 connections, no `--spin`, other agents' load on the host: 1 - 8 of 8 cores)

| measure | feed alone, 15 min (17:12) | dry run, 35 min (17:29, limit 16 ms) | dry run, 45 min (18:08, limit off) |
|---|---|---|---|
| prints counted once | 1 902 819 | 4 565 517 | 4 580 880 |
| trade ids missing after both connections | 213 141 | 23 769 | 0 |
| connections lost | 9 | 2 | 0 |
| news delay ms 50 / 90 / 99 | 117.6 / 162.1 / 2 928.7 | 119.0 / 241.5 / 806.7 | 117.8 / 120.9 / 202.6 |
| longest, kernel stamp to end of `Core::on`, ms | 1 218 | 964 | 415 |
| longest from the read's return, ms | not measured | not measured | 19.7 |
| CPU share of a core, first thread / process | 0.105 / 0.144 | 0.116 / 0.155 | 0.112 / 0.149 |

- **The feed is not yet proven steady.** The first run lost ids in two bursts (17:12 - 17:14, 17:25 - 17:27); nine minutes
  between them lost 599. The second run's two losses read «TLS closed by the other end»; the first run did not record a reason.
  Why the exchange closed them is not established.
- **Long waits before the read are the network's, not ours.** `ss` in the second run: about 4 % of segments arrived out of
  order; a lost segment holds what came after it for a round trip (237 ms), and the kernel stamp is the held segment's.
- **No order was made live.** In the 45-minute run the core noted 2 blows, both refused `Blind`, and 1 stick. The chain
  send - `sim` - lot - close is shown by `tests/dry.rs` only.
- **Record size:** 0.2 MB a day without sends (measured, a clean run; 9.3 with the holes of the first run). Sends add the
  coin's prints of 61 s each: some 140 MB a day. A day of
  them older than two days is packed to `sends-DATE.tsv.gz` by the slow thread, one file a minute.

## What is not there

- (closed since these runs) the 240 candles had no way into `main_loop`: see the long run below.
- Open lots and the 1 040 s of bars do not survive a restart (the brake, the launch rule and yesterday's steps do).
- With the limit off, `sim` hears nothing of the real road: its 4 ms and 4 ms are the replay's.

## Past closes (`Bot::past_closes`)

The one way into the core for past minutes: `(open time, close)` in any order, the running minute and later ones not taken, what
the prints gave for a minute stands. They count as history only as far as they reach the minute the listening began in, without
a gap. `main_loop/tests.rs`: 240 minutes of closes and of prints give the same answer, quiet and not; a gap or a short history
stays `Blind`.

`Act::AskPosition` in the dry run: `sim` keeps no account, so nothing answers; the ask is written and no `Event::Position` comes.

## Why the two blows of the 45-minute run were `Blind`

No hole and no silence in that run (0 ids missing). The first came 39 s after the start: the 1 040 s of bars. The second came
1 852 s after it, past the 1 040 s: the 240 minutes of an off-list long.

## The long dry run

Unit `tk1129-dry`, directory `/root/tk1129-dry`, 2 connections, late limit off, no end. A thread that dies ends the process
with a failure, and systemd starts it again. Replace the binary by a stop and a start:

```sh
systemctl stop tk1129-dry
sh bot/live/dry-unit.sh target/release/alpha-bot-live   # from the built tree
```

## Fills and exits: `rows-DATE.tsv` (L3)

In the record directory, one file a UTC day **of the lot's send**: every row of a lot is in that one file. The header and the row
are those of `bot/replay`'s own table (`rows::HEAD`, `rows::read` takes it as it is), tab separated:

`grid coin side kind ms price coins attempt send_ms step lot usd flags`

| column | content |
|---|---|
| `grid`, `attempt` | always 0 and 1 |
| `side` | 1 long, -1 short |
| `kind` | `send`, `refused`, `fill` (of the entry), `exit` (a closed piece), `held` (the hands did not send it), `unfilled`, `sold` (a coin the guard or the resting stop closed; at a start also an earlier run's own sale), `would` (dry: above) |
| `ms` | the exchange's: `send` the blow's stamp; `fill`, `exit`, `refused` the trade's or the answer's |
| `price`, `coins` | of this row alone, eight decimals |
| `send_ms` | the entry's blow stamp; 0 for a lot this process did not send |
| `step`, `lot` | the price step the send was judged with (D-1's) and the lot step |
| `usd` | **on `exit` rows**: that piece's result, fees in (paper in a dry run), 0 elsewhere; the replay's puts a lot's sum on its first fill row |
| `flags` | `exit`: `take`, `limit`, `market stop`, `market colour`, `market silence`, `market restart`; `send`: `oldstep` = D-1's step was missing and D-2's stood |
| `flags` of the new ones | `held`: why (`clock`, `the past is not in yet`, `the program is stopping`, `guard fired`, …); `refused`: the exchange's code; empty = post-only; `sold`: `guard`, `stop`, `bot` |

Each send the core gives ends in exactly one of: `held`, `refused`, `unfilled`, filled in full by `fill` rows (entry) or `exit`
rows (close). A cancel or a question about a position is no order and has no row. `rows::read` of `bot/replay` takes the new
kinds and does not compare them.

What was sold while no bot listened (the guard, the resting stop) is read at a live start from the account's trades: a `sold` row
and the brake's state take it.
The `start` line of `events-*.log` ends with `commit <sha>` of the build.

## The count of 100 sends

**Starts at `1798750172441` ms** (31.12 20:49:32 UTC), `tk1129-dry`, build `f3b11dabf2e15e9c712e6a6883ddfd2090667ad8` (the `start` line of
`events-2026-12-31.log`): delay line 2 s, the step of D-2 where D-1 is not out, crypto perpetuals in USDT alone. The step lists
were made anew for it (the archive's exponents had been read wrongly: 31 crypto coins' step of 30.12 differed, none moved between
list and not list at that day's price); the old ones are in `/root/tk1129-dry/old-steps/`.

## A jam is not a hole (31.12, late limit off)

The first 27 minutes of `tk1129-dry` lost hours of warm-up to the silence rule (86 silences by 19:46 UTC, coordinator's reading)
with no id missing in 19:19 - 19:41. On the exchange's stamps the rule is now off; real time pushes the core's clock only after
60 s without a print; holes of ids still blind a coin. `events-*.log` says each minute «would have been silent N times» (gaps
over 1 s between prints as heard: what the live rule, unchanged, would do). Held by `tests/dry.rs` (a 5 s jam changes no act).

What jams: the road, not our traffic. `sar -n DEV` on srv: eth0 takes about 1 MB/s; in 19:41 - 19:43 the packets coming in fell
to a quarter and less of the usual, where our own downloads would have raised them. The builds of those minutes
(`rbuild-*.scope`, nice 19) use no network and the unit's CPU weight is 1 000.


## The living list of left-out coins (В-409)

The program holds one left-out name, `LYNUSDT`. The large coins that never move are a file, named by the `settings` key
`quiet_list <path>`; without the key nothing changes.

- **The count** (`alpha-bot-replay quiet`, `bot/replay/src/quiet.rs`): the tick store, the site chain's whole-range
  `blow-orders.tsv` and version 4's `lots.tsv`. Out of the pool: median turnover of the last 7 loaded days over 10 M$, no lot and
  no blow of 5 % (a minute with 30 coins or more aside) in the last 330 days, at least 300 of them loaded. The daily chain calls it
  after the export (`tools/p42/tk1125/new-day/day.sh`, step `quiet`, `quiet.sh`): `W/quiet-<day>.txt` and `W/quiet-why-<day>.tsv`.
- **The file:** `quiet day=.. .. names=N sum=..` and a name a line (`bot/src/quiet.rs`).
- **The bot** reads it at the start and with each `exchangeInfo` (10 min), on the slow thread. Absent, counted more than 3 days
  ago, a wrong sum, over 80 names: the list in force stays (before the first good one the whole pool is traded) and one `alarm` line
  is written; no stop. A coin that leaves gets no new entry at once and stays in the feed while it has a lot or an order; one that
  comes back is asked for and warms up as a new listing does.
- **The wake:** every 10 s `GET /fapi/v1/ticker/price` (weight 2); a left-out coin 2 % or more from one of its own readings of the
  last 60 s is in again until the next counted day's list (kept over a restart in `D/woken.tsv`). A failed reading, or one over 2 s,
  changes nothing. The price steps of yesterday are read for the left-out coins too, so a woken coin needs no download then; as
  any coin, it is not traded while yesterday's archive file is not yet out (16A.3). The archive's day is unpacked as a
  stream, 64 KB at a time, so only the packed file is held (`zip.rs`); after the start one thread reads, the left-out coins
  last, and a left-out coin's missing step alone does not make it ask again.
- **The record** (`events-*.log`): `left out <TAB> day=.. <TAB> names=..` (with `added=`, `dropped=` on a take; again at the head of
  each new day's file), `wake <TAB> COIN <TAB> why`, `wake reading failed`. `bot/replay` judges each blow by the list in force at its
  ms; with none said, the whole pool.

### The way to Tokyo

Done on 1 January 2027: the key `/root/.ssh/tk1129_list` on srv; the one-purpose line in `/home/bot/.ssh/authorized_keys`;
`/home/bot/list/quiet.txt` of 31 December in place (sum `3b8a84607102…`). Not yet named in `settings`: the bot trades the
whole pool until the restart below.

srv holds only a reading key of the exchange; the writing way is one key that can do one thing, write one file.

Once, by hand:

```bash
# on srv
ssh-keygen -t ed25519 -N '' -C tk1129-list -f /root/.ssh/tk1129_list
# on Tokyo: the directory, and one line in /home/bot/.ssh/authorized_keys with the public part
sudo -u bot mkdir -p /home/bot/list
restrict,from="5.231.25.224",command="head -c 8192 > /home/bot/list/quiet.new && mv /home/bot/list/quiet.new /home/bot/list/quiet.txt" ssh-ed25519 <the public part> tk1129-list
# in the bot's settings
quiet_list /home/bot/list/quiet.txt
```

Each day, after the chain's step `quiet`, on srv (`W` = the run's directory, `L` = the day counted):

```bash
ssh -i /root/.ssh/tk1129_list bot@18.178.158.100 < $W/quiet-$L.txt
```

A file cut on the way fails its sum and is not taken. The chain is started by hand: a day not counted for 3 days raises the
bot's alarm and the last list stays.

### The restart with the list, one list
As `bot` in `/home/bot`. No drill between the stop and the start; if there was one, the start needs `--accept-trades-not-in-the-state-file` once.
1. Build on srv at the landed head: `cargo build --release -p alpha-bot-live -p alpha-bot-guard`; `sha256sum` of both; copy them in as `*.new`; the same sums there.
2. Keep the way back: `cp alpha-bot-live alpha-bot-live.old; cp alpha-bot-guard alpha-bot-guard.old; cp settings settings.old`.
3. The list (**done 1 January**: `list/quiet.txt` is there, sum `3b8a84607102…`): `mkdir -p list`, copy `quiet-2026-12-31.txt` to `list/quiet.txt`; the same `sha256sum`; `tail -n +2 list/quiet.txt | wc -l` says 30. It is taken through 3 January UTC; a start after that without a newer one trades the whole pool and says `alarm`.
4. The settings: one line more, `quiet_list /home/bot/list/quiet.txt`.
5. Flat: on the exchange's page no position and no order. With a lot open, wait.
6. As root: `systemctl stop bot-live`, wait for `inactive` and its last line in `run/live.log`. The guard fires at the silence: that is normal. `systemctl stop bot-guard` (not `kill`: the unit starts it again in a second). The account: flat, no stop left.
7. `mv alpha-bot-live.new alpha-bot-live; mv alpha-bot-guard.new alpha-bot-guard`.
8. As root: `echo 'CLEAR=--clear-the-fired-mark' > /run/bot-guard.env; systemctl start bot-guard; rm /run/bot-guard.env`; `run/guard.log` ends with «the mark is cleared». Then `systemctl start bot-live`: the same command and the same `--dir run/live` as before (there are the state, yesterday's steps and `woken.tsv`).
9. The first five minutes, only the lines after this start (both logs are appended to). `run/live.log`: «833 coins, 486 listened to» (515 of ours less 29; a few more or less if the exchange listed or stopped a coin); no `NotOurs`; no `ALARM` but `Mode(Coin(73))`, which is BTCDOMUSDT, not ours, at the start and once an hour. `events-*.log`: `left out day=2026-12-31` with 30 names, `connection 0 Up`, `connection 1 Up`; no `alarm` but the same one; no `wake reading failed`; `clock entries closed … None` once at the start, then `entries open` within two minutes (26 s on 1 January) and not closed again (the gate goes by the quickest print of each minute, and the large coins' are gone). `free -m`: some memory free.
10. No entry for 17 min 20 s. On 2 January none from 00:00 UTC until ≈ 16 min at most after the exchange's files of 1 January are out (those of 31 December came at 06:40 - 07:30 UTC): a day begun in its middle has no steps of its own.
11. The way back: steps 5 and 6, then the old settings first: `mv settings.old settings` (the old build refuses the unknown key `quiet_list` and does not start), then the two `.old` programs, step 8. If only the list is wrong: put a right one in its place, it is taken within 10 min with no restart.


- **The silence rule with the smaller pool** (the verifier's count, not mine): over 328 days the 515 and the 515 less the dead
  names had the same 40 stretches of 1 000 ms with no print, so the smaller pool adds none
  (`docs/research/reviews/tk1129-verifier-2027-01-01-stops-3.md`, on `t3/tk1129-evening`).
