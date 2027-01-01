# TK-1129, verifier: tonight's build of the live bot (`t3/tk1129-evening` = stops-2, two-doors, what is listened to), and `t3/tk1129-road-2`

**LAND `t3/tk1129-evening` @ `5edd69ad781300e53a14a71ccd822f20d52fd2c2`** (it holds `t3/tk1129-stops-2` @ `9bc0184d159eee5d7f863d4bb264fabd43473137` and `t3/tk1129-two-doors` @ `84a2e3ec822b737f6ae9cae9459da43539291088`).
**LAND `t3/tk1129-road-2` @ `2651da0d7272d8daca4248507957be6e717ea2c6`**, second.

CI on exactly these heads (read 14:03 UTC): `5edd69ad7` GC 53146596437 and Quality 53146596341, `2651da0d7` GC 53141177694 and Quality 53141177626: all four success.

Three things to know before the restart:
1. After an ordinary fire of the guard the start is not refused. **A drill between the stop and the start refuses it**, until `--accept-trades-not-in-the-state-file` is given (§ 1).
2. Two small remainders of stops-2, neither for orders of 20 $: another's stop may stand untold in place of ours; a start that was refused counts the known sale again in the brake (§ 1). Both before `size rule`.
3. A day on which the exchange stands still for a second makes the bot sell all and wait out a warm-up (§ 5); that is the rule as it is, not this head.

Base: `c5b132d00`, the build that trades now. Figures are measured in made worlds on srv unless marked «read». No key, no request to the exchange; Tokyo was only read. Tapes: `kb/task/TK-1129/stops3-tapes.rs.txt`.

- **Scope vs owner words:** «Надо просчитать риски роста бекпрешура и других метрик расширяющих ртт и как их либо избежать либо частично нивелировать хотяб»: two-doors does one such thing, it parts our lines over the exchange's addresses. «Выкатывай дашборд и можно запускать тест»: stops-2 holds repairs of faults already found and nothing beyond them.
- **Speed first:** one joined tree for both heads; tapes of the restart in 0.01 s, of the stops in 4 s, each run of the bench 26 s. Slow: my builds on srv ran on all cores for 35 min, against my order of cores 0 - 2, until I saw it and pinned them (13:10 UTC).

## 1. `stops-2`

**Will the restart tonight be refused for no reason? After an ordinary fire of the guard: no.** Ten cases, two to five starts each:

| what happened since the state was written | the start | the brake |
|---|---|---|
| flat, nothing | goes on | right |
| the guard sold the one lot known; the same in three trades; two lots | goes on, the next one too | right, once |
| an entry filled and was never heard, the guard sold it too | **refused**, rightly | **counted again at each start**, below |
| another program traded on the account (**the drill**), the bot flat | **refused at every start** until the flag | right |
| the commission's row stamped 1 ms after its trade | refused | not seen so: the live start of 12:10 UTC passed |

**So for tonight:** the live state is `run 1798806034 1798806034947 0` (13:04 UTC). Stop, new build, start: passes. **Stop, drill with its new step (ix-b), start: `NotOurs`, the program ends.** Then, once: `--accept-trades-not-in-the-state-file`. If the bot has traded before the stop, its mark is above 0 and stays there: the flag is needed at each start until the bot's first own fill. `first-day.md` says neither; the reading of the code is the same on the live build.

The faults of my RETURN of `ec77c50f4`:

| | then | now |
|---|---|---|
| 1. a stop gone, its number refused (`-4116`) | bare 239.7 of 240 s, never told | 0.74 s, told. Gone at 30 s: 30.0 s, till the minute's list, as with a free number. `-1102`: 10.7 s, told |
| 1, its second half: another's stop in place of ours | stays, untold | told and ours put back after 10.8 s **only if** the exchange looks at the number before the side. Else it stays to the end of the lot, 25 questions, untold (remainder A) |
| 2. the deciding thread writes to the terminal | a held terminal fires the guard | closed: the lists' ages go through the ring to the log's thread; no write to a stream is left in the sources of the hands, a test holds it (read) |

The new number itself refused (`-4509`, `-2021`, `-1021`, `-4130`, `-4116`, `-1102`): bare 0.8 / 5.8 / 1.8 / 10.8 / 10.8 / 10.8 s, a good stop after each, all told but `-4509` (0.8 s).

The added points:
- **Lists signed as they leave:** right (read). The stamp is moved by the time waited, the line's own hold of `-1003` included.
- **A refused start writes no state, `finish` with no trade heard writes no time 0 (Hole B):** closed for the hands. But `main.rs` still writes before the refusal, next point.
- **The mark does not pass an unknown trade (Hole A):** closed: no start passes it in silence. **Remainder B, new in this head:** `main.rs:363-387` saves the brake with the known lot's sale, and a mark **before** that sale, and leaves the lot in the ledger. Each further start counts the sale again, the one with the flag too: a loss of 1.00 $ reads 2.01, 3.01, 4.01 after four starts. With the flag at the first start: right. The row in the record doubles as well. It reaches no order tonight: a flat order goes by no brake (`settings.rs:13`), and `size rule` starts in a directory of its own. Repair: no `state::save` when `unseen_ms` is there and the flag is not.
- **Margin mode for crypto only:** right (read); the live bot's one alarm since 12:20 UTC is such a one (`Mode(Coin(73))`).

**Remainders A and B are to be closed before `size rule`, not tonight.** Both are new beside the live build (it puts ours back in place of another's: my record of `ec77c50f4`). A needs a hand that takes our stop off and sets its own; the lot is never without a stop.

## 2. Its speed

**The 6 µs are the key and the bench, not the new code.** Ten rounds on srv, 300 orders a run, cores 1 and 2, load 3.2 - 7.2, each key in a process of its own; frame in to the order's bytes written, p50, median of the runs:

| µs | Ed25519 with its session | HMAC |
|---|---|---|
| `c5b132d00`, trades now | 63.0 | 67.5 |
| both heads joined | 59.0 | 69.5 |
| joined less live, median of pairs | -4.0 (higher in 2 of 10) | -0.5 (higher in 4 of 10) |

- HMAC less Ed25519 is +4.5 on the live build and +6.0 on the joined one: the same price on the old code.
- The text of one order by itself: 0.4 - 0.9 µs in a session, 1.7 - 2.0 with HMAC, 37 - 48 with Ed25519 signed each time. So about 1.5 µs are the signature; the rest is the longer message and the made exchange, which checks each signature on the same cores (not parted).
- p99 is noise here: 162 - 205 µs over the four.
- **The bench misleads when both keys run in one process:** the first run pins its thread to core 2, all threads of the second run inherit that one core, and HMAC reads 178 - 186 µs on both builds. Each key needs a process of its own.
- On the live build HMAC is in use already: nothing is lost tonight.

## 3. `two-doors`

**`cf617859a` was red in GC, by its own change:** it kept v4 whenever there was any, and the tests listen on `localhost`, which is v6 first on GitHub's machine and on srv. Three of three red here, the live build three of three green. CI stopped at the first such test; `join.rs` and `no_alloc.rs` of `bot/live` fail the same way (run here). The new head `84a2e3ec8` keeps the kind of the first address: right, for the system sorts first what the machine has a road to. At that head the three suites are green here, and GC and Quality on GitHub.

| attack | what it does |
|---|---|
| a name with one address | always given, never an error (read, and its unit test) |
| the two order lines | `ws-fapi` has 4 addresses from Tokyo, `fstream` 8, `fapi` 8, no v6 (13:03 UTC): the two start on two, the two price lines and the account's on three |
| now, old build | both price lines and the account's on 52.69.148.64, both order lines on 18.180.239.52 |
| the guard's own process | its own list: its four lanes part among themselves, but it may share a door with the bot, as now it may |
| a dead address among them | one connection fails, the next takes another; passed over for the next four connections (before: until the next failure). With 4 addresses and one dead, a failure comes back about each fourth connection |
| the lock | not held while the name is asked; a name never answered is asked outside it (read) |
| the daily reconnect, a re-answer with other addresses | `given` outlives the answer, so a line made again avoids the other lines' |
| `localhost` | above |

Small, not for tonight: the list knows what was **given**, not what **stands**. After about four connections of one line the other line's address is free to be given again, so after a bad hour two lines can share a door. And a door is an address: whether two addresses are two machines of the exchange, nobody has measured.

## 4. The join, and the first minutes in Tokyo

Clean, all of them: the two with each other, each with master `6e2b9585e`; no file of `bot` is changed by both. The joined tree is `4d4401b7b`. Its suite of the joined program (`join.rs`): 12 of 12 green in one run of 229 s; beside a build on the same three cores `a_kill_and_a_restart_with_a_lot_open_end_flat` was red once of seven and `at_3_ms_of_clock_error_…` once of three (no order went out), each green alone. I take it for load: the program measures its clock over a real connection there (a guess; GitHub's run decides).

Order of the evening: the drill last or the flag ready (§ 1); the guard started with `--clear-the-fired-mark`, for the stop of the old bot fires it.

In the first minutes, in this order:
1. The terminal: no `NotOurs`, no `ALARM`. With a drill between: `NotOurs` is expected, start once with the flag.
2. `ss -tnp`: the two price lines and the account's on **three** addresses, the two order lines on **two**; the guard's apart. The same address twice = two-doors does not work.
3. `events-*.log`: `connection 0 Up`, `connection 1 Up`; no `Mode(Coin(73))` any more; no `Clock`. The clock's round trip (now 1.43 / 1.71 / 2.00 ms, least / median / most of 36) on the new addresses: near 2 ms = `Clock` alarms and entries held back, then start anew for other addresses.
4. `state.txt`: a new `run` line only after the account's question is answered.
5. Holes and missing ids of the price lines, beside the last hour of the old build: two addresses may now run apart by more than one did.
6. With the first lot: `stop list <coin> on the list asked M ms after taken`, M about 1 000, never `not on the list`, **and the stop still there after the 120 s** of the countdown; no `hands: the list … answered` with a code; no `Unguarded`.

## 5. What is listened to (`t3/tk1129-evening`)

`5edd69ad7` = the merge of § 1 and § 3 (its tree is the one I tested, `4d4401b7b`), the feed that asks only for contracts our rules trade (`dcbdf4d3f`), and the comparison's repairs (`afaf6a30e`, `8cd1ba981`). The 33 large coins were written in for an hour and taken out again (`В-409`, «быстрый вариант не нужен»): only LYNUSDT is left out, so the bot hears and trades the 515.

| asked | found |
|---|---|
| the coin table and each index | unchanged: `names` still fills the symbol table whole, `heard` is a second list (read) |
| a listing that becomes ours / stops being ours | asked for / dropped, by one change of the connections each (my tape) |
| `grew` true with no new name | no: another order, another tick, a settled coin, a never-traded listing, an empty reading: no reconnect; 100 readings in turned orders: 0 (my tape) |
| decisions, rows, sends of our coins | the same to the byte on the author's tape; the core keeps nothing across coins but the silence and the room (read) |
| the clock's gate | the quickest print of a minute over fewer prints: the same or later; the limit is 4 ms, the live p50 of all prints 1.7 - 2.1 ms (13:19 - 13:21 UTC) |
| blind / missing counters, the census | count what is listened to (read) |
| the minute row | `prints` lower; the live bot had 29 333 prints in its quietest minute of 62, 70 276 on average, before |
| the warm-up | nothing: these contracts had no past minutes before either (`warm.rs`) |

**The 1 s silence, which sells everything.** Counted over the tick store, 328 days (1 February - 25 December), the longest time with no print of any coin, for the 515 and for the 515 less the 33 (the living list's first pool); `gaps.rs` in the tapes:

| stretch of at least | 250 ms | 300 ms | 500 ms | 1 000 ms |
|---|---|---|---|---|
| the 515 | 1 105 | 100 | 63 | 40 |
| less the 33 | 1 104 | 100 | 65 | 40 |

- **Yes, the 515 without the 322 had stretches of 1 000 ms: 40, on 19 of 328 days**, the longest of each day 1.9 - 3.5 s but for 27 October. The smaller pool has the same 40 on the same 19 days: these are pauses of the whole exchange, not of a thin list.
- The days: 3 and 26 February; 12, 26 and 31 March; 16 April; 7 May; 2, 5 and 30 June; 24 July; 17 August; 3 and 11 September; 8, 14, 27 and 28 October; 7 December.
- 27 October: 27 min from 00:30 UTC. A stop of the exchange or a hole of the store: not checked.
- On a day without such a pause the longest was 579 ms (515) and 586 ms (less the 33). So taking off the 33 brings no false sale at 1 000 ms in this year; the margin is about 400 ms.
- Not measured: whether the 322 never-traded contracts, which this head stops hearing, printed inside these 40 pauses (the store does not hold them). By the exchange's stamps, not by arrival in Tokyo: a stall of our own line comes on top.
- So on 19 days of these 328 the bot would have sold all and waited out a warm-up for a pause of 2 - 3 s. That is the rule 16A.13 as it stands on master too.

**The daily comparison (`bot/replay`).** Three faults found here, all repaired in this head:
1. `dcbdf4d3f`: our replay's send on LYNUSDT was explained by the live core's own word `NotCrypto`; no longer heard, it says none: unexplained 1 (my tape). Now named by the coin.
2. `silent()` proved a silence by BTC, ETH and SOL, which the living list may take off the feed (read). Now ZEC, NEAR, TAO: the three only save a reading of the whole store, so any three do; `gaps()` leaves out what is left out.
3. `afaf6a30e`: the left-out coin's name came before the live core's word was marked as said, so each record of a day when these coins were still heard got a second, unexplained line; red in GC on three machines. Repaired as proposed: 42 of 42 tests green, mine beside: with no live word 0 unexplained on a left-out coin, a live send on it 1.

The whole of 31 December (my replay of the day by this head, the engine's tables, the dry run's record), judged by master's comparison and by this one: the two reports are the same to the byte, 10 unexplained beside the replay, 2 beside the engine (MAGMA, `Blind`) in both. None of the left-out coins had a blow that day, so the day does not try the new lines; the tape does.

**`В-409`'s facts, my own count** from the engine's order lists and the year's tables, 1 February - 30 December (the 31st is not in them), four grids:
- version 4: 0 of 11 063 lots on the 33; orders on them only on 22 August (1000PEPE, LINK, XLM, XRP).
- blows of 5 % on the 33: 17 of 14 893 to 18 December (coin, side and ms distinct), all on 22 August, 05:09:26 - 05:13:17 UTC.
- It holds for version 4 alone. The candidate C (4 + the 3 - 5 % sticks) traded four lots on them: ZEN 27 March, FET 22 August, APT and ZEN 23 September.

## 6. `t3/tk1129-road-2` @ `2651da0d7272d8daca4248507957be6e717ea2c6`, the delta since `5ab58b22e` alone

The merge laid beside git's own: by hand are only `READS` 64 → 16, the one conflict, `road-timings.sh` and two pages.
- `READS = 16` is the repair the other verifier measured and asked for (`tk1129-verifier-2027-01-01-road-2.md` § 2); the rest of a jam is read in the next turn, `came` stays true, so the thread does not sleep over it (read).
- The conflict keeps both sides' fields (p90 and the kind of key); a line of a test's print.
- `road-timings.sh` takes the HMAC line of the two; the pages say what was measured.
- It merges clean with the evening's head and with master; `engine.rs` is changed by both in different places. GC and Quality are green on this SHA.
- Its timings have not the trap of § 2: the pinned thread is one of each run's own and ends with it (read).
