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
  that lost its guard opens nothing until a guard answers `Well`. After a pause of its own the guard judges the silence once it has
  run 1 s without one, 1.8 s after the first at most. A pulse names every held coin first (128 names); a cut one judges no stranger.
- Names are resolved at the start and kept (`net::addr`, both programs); asked again beside, never in the way of a sale.
- The time is asked once a second at most, not in a pause.
- At firing the orders of the named coins are cancelled and the positions read at once. If that read fails, is held by `429` or is not
  back in 300 ms, the closes go from the last one: hedge mode refuses what is not there.
- A cancel refused or unanswered goes again 1 s later. `Flat` is said only on both lists asked after the last cancel's answer.
- A close answered `429` goes again 1 s later; refused, at the next read, no sooner than 60 ms times the sides held (20 lots: at most
  200 orders in 10 s of the exchange's 300). Refused for its stamp (`-1021`): the exchange's time is asked (`/fapi/v1/time`) and the
  same close goes with it, so a local clock off by any amount still sells. While the time is refused the closes do not wait for it:
  they ask a `recvWindow` of 60 000 ms (the widest) and are stamped by our clock moved 0, -59, +59, -118, +118 s, a step each round
  refused for the stamp: a clock off by up to two minutes sells within 7 s (made exchange); further off waits for the time. The
  other way, the exchange's own `Date` header of any answer, needs a change of `bot/net`'s client.
- Weight: positions 2 a second while selling (600 a minute), the lists at most 560 a minute, held also when the reply's header shows the
  address over 2 200; `429` stops the reads and lists for `Retry-After`. After `Flat` one read of the positions each 10 s.
- **`418` is the exchange's ban of the address: the guard sends nothing until `Retry-After` is over** (asking through a ban makes it
  longer). What still works then: the resting stop and the countdown, which are on the exchange; a person closing by the exchange's own
  app or site from another address.
- `alpha-bot-guard <socket> <mark file> <room, $> [--clear-the-fired-mark]`: it fires over the room and 1 %. The mark (armed or fired,
  since when, for which run) is on disk: started again it sells beside a dead bot, and a fired one stays fired until the flag. A torn
  mark is a fired one. A guard killed while its disk hung may have no mark of the firing.

**The clock**: the one who syncs it says the uncertainty (`Hands::clock_error`, half of the best round trip of the last minute). Over
2 ms (a setting), or nothing said for 2 minutes, closes entries and nothing else. Today only tests call it. A `-1021`, or a wall
clock that jumps 20 ms against the monotonic one: the exchange's time is asked (`net::skew`, one code with the guard), entries close,
a refused close goes again, the same, with the learned time. An answer that shows the clock where it was (a request late on its way)
opens at once; a moved or jumped clock stays shut until an answer within the limit, or the syncer's word 60 s after the answer.

**One pause, one budget**: `429` / `418` / `503` on any REST question (lists, stops, countdowns, leverage, time) stop them all for
`Retry-After` (10 s / 120 s / 1 s if none), with `Paused` once a minute. Countdowns are counted in the minute's weight, never held
back by it.

**A restart while REST fails**: with coins in the state file their names go to the guard from the first turn; after 700 ms without
lists the core is told them on the file's word, twice, with `Blind`, and sells (hedge mode refuses what is too much). Entries wait.

**What rests on the exchange for a dead bot** (never on the hot path; one loop, on a change or each 10 ms, one request a turn, on
its own thread, stamped when sent: the stops and countdowns that must stand beside those the answers and lists say stand. A
difference 2 s old is `Unguarded` / `Uncounted`, again each minute, and closes its coin to entries; 10 s old, every coin)
- A `STOP_MARKET` of the whole side (`/fapi/v1/algoOrder`, `closePosition`, by the last price), 10 % from the first fill (a setting,
  on by default), cancelled when the side is flat; the start learns the old ones from their own list. The long walk with a 20 % one
  is the walk without it, lot for lot; at 10 % the made tape jumps over a few of our stops in one print, and those lots end too.
- One change in the core for it: after `-2022` a close waits 2 s at most while the account's word differs from the books. Without the
  wait a side closed by someone else (this stop, a hand) kept its lot sending refused closes for ever; without the 2 s a failing list
  left a stopped lot with no close. A man is told again each minute while the words differ or the refusals go on. In the long walk with
  the lists failing 60 s from the first refusal (account polled) the longest a stopped lot stayed open is 8.0 s; at `d9b832b17` it was
  63.6 s, 22 lots over 15 s (made time, measured).
- `countdownCancelAll` of 120 s for each coin with a resting entry, set again every 30 s while anything of ours rests there, the
  coins spread over the 30 s; switched off once nothing has rested for 30 s (weight 10 each). It takes the coin's stops with it: over
  a side held only a resting entry keeps it, and it is switched off at once after.
- The stop is of a lot: a lot that opens where another closed gets its own level; a stop with no lot is cancelled; a code that leaves
  a lot bare is told at once. The exchange's list of stops is read each minute while one stands.
- A coin that is not cross at 10x in `/fapi/v1/symbolConfig`, or is not in it, takes no entry (`Mode`, one alarm a reading); read at
  the start and each hour.
- `Hands::cancel_all` (for the program's stop) and the guard cancel by both roads; the guard takes a stop away only once its side is
  flat.

**The verifier's walks, third reading** (measured in made worlds on srv; before = `7b0787b93`, after = this head; the walk's
harness takes the new interfaces and stamps the made time). «Bare» = coins with no stop on the exchange.

| walk (700 entries, made time) | lots | bare over 2 s (longest, s) | wrong level | stop with no lot over 15 s (longest, s) |
|---|---|---|---|---|
| 11: REST sound, 10 ms | 594 → 601 | 0 (0.0) → 0 (0.0) | 0 → 0 | 0 (0.0) → 0 (0.0) |
| 12: order road HARD, REST sound | 325 → 267 | 0 (0.0) → 0 (0.0) | 0 → 0 | 0 (0.0) → 0 (0.0) |
| 13: REST 1 % each of 4 faults, 30 ms | 605 → 613 | 5 (11.3) → 0 (0.0) | 0 → 0 | 0 (1.1) → 0 (2.2) |
| 14: REST 5 % each of 4 faults, 60 ms | 619 → 579 | 29 (30.4) → 9 (3.6) | 3 → 0 | 10 (332.2) → 0 (3.7) |
| 15: both: HARD and REST 5 % each, 30 ms | 285 → 327 | 23 (10.7) → 6 (4.1) | 0 → 0 | 0 (2.1) → 0 (2.6) |
| 16: REST sound, 150 ms each | 608 → 615 | 10 (2.6) → 0 (0.0) | 0 → 0 | 0 (2.4) → 0 (1.3) |
| 17: order road HARD and 6 % of the requests stall up to 6 s, REST sound | 143 → 208 | 0 (0.0) → 0 (0.0) | 0 → 0 | 0 (1.0) → 0 (0.8) |
| 18: 8 coins only, REST sound, 30 ms | 699 → 698 | 0 (0.0) → 0 (0.0) | 0 → 0 | 0 (0.1) → 0 (0.1) |
| 19: 8 coins only, REST 2 % each of 4 faults, 60 ms | 698 → 696 | 9 (10.3) → 0 (0.0) | 1 → 0 | 6 (238.9) → 0 (3.1) |
| 20: order road HARD and 1 % of the requests stall up to 6 s, REST sound | 293 → 266 | 0 (0.0) → 0 (0.0) | 0 → 0 | 0 (0.1) → 0 (0.0) |

With REST failing 5 % what is left bare is 9 and 6 spells of 4.1 s at worst. The walk counts an alarm as missing at its own 2nd
second (7 and 5 spells), a road before the bot's 2nd second (a reading of the walk's code, not checked spell by spell). Jumps of the
wall clock by -5 ... +5 s with coins held: all flat in every case (before: 4 of 6 jumps over 1 s never flat).

**Speed** (measured, loopback on srv, 2 000 orders a run, load 1.8 - 2.3; frame in to the order's bytes written, us; before =
`c5dee0ac6`, after = `2e7e3dc83`, cold = after without the text written each turn; p50 / p99 of three runs):
before 70 / 145, 73 / 174, 74 / 185; after 68 / 165, 67 / 144, 65 / 160; cold 71 / 159, 75 / 142 (third run disturbed, not counted).
So p50 73 -> 67, the warm text worth 4 - 8 us of it; p99 does not differ beyond the noise. The second reading's bench, which pins its
far end, gives the text alone 8.5 us cold, 0.8 us warm.

The third pass (measured, same bench, three runs each in turn; before = `7b0787b93`, after = `998eaa603`; p50 / p99,
load at the run): before 70 / 2554 (3.2), 68 / 2516 (4.1), 71 / 2547 (3.5); after 69 / 2406 (3.8), 69 / 239 (4.0),
68 / 2421 (4.3). p50 unchanged; p99 of this bench jumps with the neighbours' load on both sides (239 ... 2554), so it
says only that neither side is worse.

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
   Seen on 1 January 2027 (the drill, 20 $ of XRPUSDT): the account takes it (`GTE_GTC` in the stream); one that reaches the exchange
   before its stops have heard of the fill is refused with `-4509` («Time in Force (TIF) GTE can only be used with open positions»),
   13 ms after the fill; the next one, 13 ms after its fill, was taken. Asked again after 20 ms, then twice as long each time; a lot
   bare for 2 s is an alarm as before.
10. **`countdownCancelAll` takes the resting stop with it** (the drill of 1 January 2027: one of 5 s ran out, the stop's `ALGO_UPDATE`
    said `CANCELED` in the same ms). So over a side held it runs only while an entry of ours rests and is switched off at once after;
    left: a machine that dies while an entry rests on a coin already held loses that coin's stop 120 s later, and a bot started within
    120 s of such a death finds the stop gone by the list of each minute.
    Two more: an entry that fills after the machine's death (no stop is ever sent for it), and a death in the first ms after a fill,
    before the stop is taken. In all three the coins stand without a stop until somebody looks.
11. The round trip to the clock from the bot's machine: over 4 ms and nothing is opened.
12. A close under 5 $ is taken in hedge mode (3.97 $, the drill of 1 January 2027); were it refused (`-4164` assumed), the core and the
    guard try it once in 10 s, with the alarm each minute.

**Not covered**
- Machine or network dead: neither the bot nor the guard sells; the resting stop holds the coins, the countdown takes the entries.
- A stop that the exchange refuses is said (`Unguarded`) and tried again every 10 s (5 s for a price already past).
- Over 64 coins with entries in a minute, the countdowns take the whole of the hands' 1 200 weight and the lists wait.
- A fill by the resting stop while the bot was dead is a trade the state has not seen: the next start needs the flag.
- After the guard has closed something, or after a crash before the last write, the next start refuses the account (the flag).
- Lots are not restored: the core sells what it finds (two words of the account).
- A whole message read from the socket together with the end of TLS is dropped; the lists asked after a gap tell it again.
- Keys: `ALPHA_BINANCE_KEY_FILE`, mode 600, API key then the PEM. State: one file, whole or refused; a failed write stops entries.

**The fourth pass: the hands before larger orders** (1.01.2027, `t3/tk1129-stops`; faults of `tk1129-verifier-2027-01-01-full.md` § 7;
measured in made worlds on srv; no request to the exchange).
- Fault 7: an entry is shut by its own coin's difference at 2 s, by another's only at 10 s and only if that coin has coins.
- N1: what goes on the lane carries `recvWindow` 600, under the 700 ms of the first wait; stamped once the connection stands. Closes by
  market keep 1 000. Tape N, 750 - 990 ms: a stop with no lot 59 s → 7 ms.
- N2: the time's question goes by the lists' thread; a stop refused for its stamp goes again as the new time is learned. Fourteen lots
  filled at once, one stop refused, the time hanging 0/1/2/4/6 times, the last stop stands after: 163/883/2898/5633/8368 ms → 83 ms each.
- 5b: 1 s after a stop was taken its coin's list is asked once (weight 1 by the exchange's page; 40 without a symbol); absent = placed
  again and told, a second time for the same lot waits 10 s (replaced by the fifth pass). At 20 lots a minute: +20 weight a minute
  of 2 400.
- Two connections serve the lane (`lane::CONNECTIONS`): one key at a time in the air, a cancel of all a coin's orders goes alone.
  Taken because with one connection walks 14 and 15 stayed at 48 - 82 and 10 - 38 spells a seed (nine seeds).

| walk (700 entries; seeds n, 1n, 2n) | spells bare over 2 s, before → now | longest, s | entries shut, % | sent twice | wrong level | above size | flat |
|---|---|---|---|---|---|---|---|
| 13: REST 1 % each of 4 faults, 30 ms | 0 / 1 / 0 → 0 / 0 / 0 | 2.1 → - | 0.1 - 0.2 → 0.1 - 0.4 | 0 | 0 → 0 | 0 | 3 of 3 |
| 14: REST 5 %, 60 ms | 39 / 43 / 59 → 3 / 2 / 3 | 9.1 → 5.0 | 6.2 - 8.4 → 4.6 - 7.6 | 0 | 0 → 1 | 0 | 3 of 3 |
| 15: order road and REST 5 %, 30 ms | 18 / 13 / 32 → 1 / 1 / 1 | 8.8 → 3.2 | 2.5 - 3.3 → 2.0 - 3.3 | 0 | 0 → 0 | 0 | 3 of 3 |
| 19: 8 coins, REST 2 %, 60 ms | 0 / 1 / 3 → 1 / 0 / 0 | 2.8 → 3.5 | 0.2 - 0.3 → 0.1 - 0.3 | 0 | 0 → 0 | 0 | 3 of 3 |
| 16: sound, 230 ms | 0 / 0 / 0 → 0 / 0 / 0 | - | 0 → 0 | 0 | 0 → 0 | 0 | 3 of 3 |

Nine seeds of walks 14 and 15: 503 → 44 spells of 4 909 → 5 077 lots (longest 10.6 → 5.0 s), 167 → 15 of 2 857 → 3 049 (8.8 → 4.8 s);
wrong level 2 → 1; the weight's worst minute 1 615 → 1 697 of 2 400. Before = `c3b205255` with the verifier's harness (his first three
seeds give his 39 / 43 / 59 and 18 / 13 / 32).

Full disk: a state whose write failed is written again every 100 ms (the newest wins, said once a row of failures); the joined
program's tape `entries_open_again_when_the_disk_has_room` is red before and green now.

Send path (loopback on srv, 300 orders a run, frame in to the order's bytes written; before = `c3b205255`, both built into one
target, 20 pairs in turn on three idle cores): p50 61 us beside 64 (lower in 13 of 20), p99 146 beside 158 (lower in 14).
Allocations on the deciding thread 0. Series taken beside other builds scattered both ways (one: p99 158 beside 140 in ten pairs).

**The fifth pass: the verifier's remaining list** (1.01.2027, `t3/tk1129-stops-2`; `tk1129-verifier-2027-01-01-stops.md` § 6; made
worlds on srv, no request to the exchange; seven tapes, each red on `c14eefff9` and green now).
- A1, the old list: a list replaces nothing. A lot's stop it lacks (taken a second before it was asked) is sent again under its own
  number: `-4116` (or `-4130`) = it stands, asked again 10 s later, nothing told; taken = it was not there, told then. A stop with no
  lot is left to its cancel, which an old list no longer stops. The sixth pass changes what `-4116` means here (below).
- Taken and never there: after the second time its coin is shut until a list names it, after 10 s every coin; tried each 10 s.
- A2: the list's round carries the time it was asked at; an answer to an older question is dropped.
- A dead run's late cancel: a stop taken up from a list is looked for after a second too.
- The time has a thread of its own (`bot-time`): a hanging list holds no time.
- A3: a write under way longer than 1 s counts as failed (entries shut, `Disk` told), sound again after a whole write. Not covered:
  `Disk::coins` waits for the write under way, so a new listing on a frozen disk stands the deciding thread still (the guard sells).
- The drill's measure: a line per stop, how old the list was (`first-day.md`).

**The sixth pass: the verifier's returns on the fifth** (1.01.2027, `t3/tk1129-stops-2`; `tk1129-verifier-2027-01-01-stops-2.md`).
- A gone stop whose number is spent: the resend under the same number answered `-4116` is no longer read as «it stands». A new
  number goes at once: taken = the lot was bare, and is covered again; `-4130` = the side's stop stands, the old number is kept and
  checked again 10 s later; two lists that still do not name it: it is not ours (alarm, the list is asked). Tapes: put back at once;
  a standing stop replaces nothing; another's stop does not pass for ours.
- The list-age line goes to the record through the log's thread; a test holds the deciding thread's sources free of stream writes.
- A refused first question of an order connection waits the longer of 1 s and the hold of `-1003`.
- The drill's step (ix-b): the long's stop is cancelled and sent again under its old number; the line says the exchange's code and
  what the hands did (`-4509` is asked once more). Made exchange only: the real code is read in the drill.
- A list (`GET`) is signed as it leaves, its time moved by the wait: behind a dead kept connection it left seconds late and was
  refused. A refusal names the list and the exchange's code.
- The state file is written only once the account is known to be ours; a refused start, or one that heard nothing, leaves it.
- Sold while no bot listened: every trade since the state's mark is looked for among the sales counted (the account's commission
  rows). One that is none of them (a lot the state does not know) is said with `ALARM` and the mark stays before it, so the start
  stops there (`--accept-trades-not-in-the-state-file` takes it; its result is in no brake).
- A contract not on a crypto coin raises no margin-mode alarm.

| walk (700 entries, seeds n, 1n, 2n; sound list) | spells bare over 2 s, master `065f22f7a` → now | longest, s | entries shut, % |
|---|---|---|---|
| 13: REST 1 % each of 4 faults | 0 / 1 / 0 → 0 / 0 / 0 | 2.1 → - | 0.1 - 0.2 → 0.1 - 0.4 |
| 14: REST 5 %, 60 ms | 39 / 43 / 59 → 3 / 3 / 4 | 9.1 → 4.0 | 6.2 - 8.4 → 4.6 - 7.6 |
| 15: order road and REST 5 % | 21 / 8 / 35 → 3 / 4 / 1 | 8.8 → 3.8 | 2.2 - 4.4 → 2.6 - 3.7 |
| 16: sound, 230 ms | 0 / 0 / 0 → 0 / 0 / 0 | - | 0 → 0 |
| 19: 8 coins, REST 2 % | 0 / 1 / 3 → 1 / 0 / 0 | 2.8 → 3.5 | 0.2 - 0.3 → 0.1 - 0.3 |

Sent twice 0, every spell told by 2.3 s, flat 15 of 15, a stop with no lot over 15 s 0. One wrong level (walk 14, seed 14: the old
lot's stop whose cancel hangs, as on `c14eefff9`).

| the list old by (walks 13 / 14 / 15, seeds 5013 - 5015) | spells | stop with no lot over 15 s | `Unguarded` in walk 13 | worst calendar minute of weight |
|---|---|---|---|---|
| 0 | 0 / 4 / 5 | 0 | 1 | 1 345 / 1 375 / 1 619 |
| 0.3 s | 0 / 6 / 7 | 0 | 1 | 1 346 / 1 359 / 1 605 |
| 1.1 s | 0 / 8 / 3 | 0 | 2 | 1 356 / 1 389 / 1 123 |
| 3 s | 0 / 3 / 0 | 0 | 1 | 1 373 / 1 476 / 1 293 |
| 5 s | 0 / 10 / 2 | 0 | 2 | 1 408 / 1 463 / 1 241 |

On `c14eefff9` with 1.1 s: spells 2 / 13 / 6, no lot over 15 s 8 / 7 / 10, 323 alarms, 2 104 of weight. The weight is over 1 500 only
in walk 15 (order road and REST both failing), and at 0 s `c14eefff9` reads the same 1 619 there; at 0.3 s it read 1 413.
`Unguarded` said with all in order, walks 13 / 14 / 15: 0 / 10 / 6 (list 0 s), 0 / 18 / 5, 2 / 17 / 13, 0 / 32 / 13, 2 / 25 / 9.

The two days through the three doors: eight files byte for byte those of `c14eefff9`. Send path (loopback, 30 pairs of 300 orders on
cores 3-4, load 3.1 - 8.7, beside `c14eefff9` merged with `6f1666fd7`): p50 60.5 µs beside 61.0, p99 144.5 beside 150.0;
allocations 0.

## The system-generated key (1.01.2027, `t3/tk1129-plain-key`; owner: В-408)

- Key file: the API key, then the secret (64 letters and digits: HMAC) or the Ed25519 PEM; told by the form (`hands/src/keys.rs`).
- HMAC: no `session.logon`. An order connection is ready by the 200 of a signed `v2/account.balance` (weight 5: the exchange
  checks key, signature, address and stamp; it changes nothing). It does not show the trading right: the drill's first order does.
- Every order, cancel, status and positions question carries `apiKey`, `timestamp`, `recvWindow`, `signature` (hex, over the
  parameters sorted by name). The listen key, REST, algo orders, countdown and the guard's closes sign with the same account.
- A refused first request (either kind) is asked again on a new connection after 1 s (before: the connection stayed unready
  until the exchange dropped it); not after a code that stops the bot (`-1022`, `-2014`, `-2015`).
- Made exchanges check key, signature and stamp (`wire/tests/made_key`); loopback, drill, join, day and the guard's whole-path
  tests run with both kinds.

