# TK-1129, verifier: the living list of left-out coins, `t3/tk1129-quiet`

**RETURN `t3/tk1129-quiet` @ `91815e56cb3575277840eabc6dfc62c228795a7c`**, for two things: the daily reading of the left-out coins' archives does not fit the Tokyo machine (F1), and the restart has no list of steps (F2). The list, its count, the leaving and the coming back of a coin are right.

CI on exactly this head (read 14:33 UTC): GC 53149468863 and Quality 53149468886, both success. Base `5edd69ad7`. The join with master `26c27d128` is clean.

- **Scope vs owner words:** «надо очевидно отсеить биткоин эфир и все то что не двигается никогда и в топе объема висит» and «разве список не динамическая штука?» are met: counted each day, taken without a restart, no name in the program but LYNUSDT. One thing goes beyond them and is the fault of F1: the steps of the left-out coins are read every day.
- **Speed first:** nothing of the engine was run. My count of the list 1 min, the day-by-day count 2 min (3 at once), the bench 6 s a run; my builds waited in srv's queue beside other work (load 15 - 24 of 8 cores).

Labels: «measured» = run by me; «read» = from the code; «arithmetic» = from sizes.

## To be repaired

**F1. Each day the live process unpacks the whole archives of BTC, ETH and 27 others, in the middle of trading** (`bot/live/src/warm.rs:166-173, 205-213, 93-94`, new in `5c8680866`).

- Before this head a coin that is heard counts its own day, and its file is asked for only after a hole (read). A left-out coin has no count of its own, so its file is read every day, when the exchange puts it out (today between about 06:40 and 07:30 UTC), 4 at a time. BTC and ETH stand first in the table, so they go together.
- `first_file` holds the packed file and the whole text at once. Measured with the dry run's program, the first 60 coins of the table, 31 December: peak 332 MB, 11 s of processor.
- Tokyo has 943 MB and 2 swap GB, two shared cores, and the bot's memory is not locked (read; `kb/machine/tokyo.md`).

| BTC + ETH alone, packed + unpacked (arithmetic, 330 days to 31 December, text = 5.6 x the packed file) | days |
|---|---|
| over 300 MB | 96 |
| over 500 MB | 20 |
| over 943 MB, the whole machine | 5 (5 and 6 February, 3 - 5 December; the largest 1 653 MB) |

- On such a day the bot swaps or is killed while it may hold a lot. The guard sells at a silence and its mark stops the day. How much of the 943 MB is free there: not counted.
- First day it can happen: 3 January (the file of 2 January). On 2 January every build reads all the files once, since a day begun in its middle is not counted; 1 January is a small day.

Text of the repair:
1. `zip.rs`: the file is unpacked as a stream, 64 KB at a time (`flate2::read::DeflateDecoder` over the packed body; `flate2` is in the lock file, `bot/live/Cargo.toml` needs its line), and its lines are given one by one to `StepCount`; the length is checked at the end. Only the packed file is held. `from_archive` uses it for every coin, so the start's peak falls too.
2. `warm.rs`, `steps()`: after the start the files are read by **one** thread, the left-out coins' last; a left-out coin's missing step does not count in `Steps.missing` (now it makes the reading go round every 10 min from midnight to the morning, each time with all the rules sent to the first thread again).
3. Test: a made archive of 200 MB of text is counted while less than 16 MB beyond the packed file is asked for.

If it cannot be ready tonight: this head **without** the `quiet_list` line hears and reads exactly what `5edd69ad7` does (read), and the list waits for the next start.

**F2. `live.md` holds the key and the line of the settings, not the restart.** Text to put in, under «The way to Tokyo»:

> ### The restart with the list, one list
> As `bot` in `/home/bot`. No drill between the stop and the start; if there was one, the start needs `--accept-trades-not-in-the-state-file` once.
> 1. Build on srv at the landed head: `cargo build --release -p alpha-bot-live -p alpha-bot-guard`; `sha256sum` of both; copy them in as `*.new`; the same sums there.
> 2. Keep the way back: `cp alpha-bot-live alpha-bot-live.old; cp alpha-bot-guard alpha-bot-guard.old; cp settings settings.old`.
> 3. The list: `mkdir -p list`, copy `quiet-2026-12-31.txt` to `list/quiet.txt`; the same `sha256sum`; `tail -n +2 list/quiet.txt | wc -l` says 30. It is taken through 3 January UTC; a start after that without a newer one trades the whole pool and says `alarm`.
> 4. The settings: one line more, `quiet_list /home/bot/list/quiet.txt`.
> 5. Flat: on the exchange's page no position and no order. With a lot open, wait.
> 6. Stop the bot (Ctrl-C or SIGTERM), wait for its last line. The guard fires at the silence: that is normal. Stop the guard. The account: flat, no stop left.
> 7. `mv alpha-bot-live.new alpha-bot-live; mv alpha-bot-guard.new alpha-bot-guard`.
> 8. Start the guard with `--clear-the-fired-mark`, then the bot with the same command and the same `--dir run/live` as before (there are the state, yesterday's steps and `woken.tsv`).
> 9. The first five minutes: the terminal says 29 coins fewer `listened to`; no `ALARM`, no `NotOurs`. `events-*.log`: `left out day=2026-12-31` with 30 names, `connection 0 Up`, `connection 1 Up`; no `alarm`, no `wake reading failed`, no `Clock` (the gate goes by the quickest print of each minute, and the large coins' are gone). `free -m`: some memory free.
> 10. No entry for 17 min 20 s. On 2 January none from 00:00 UTC until the exchange's files of 1 January are out (those of 31 December came at 06:40 - 07:30 UTC): a day begun in its middle has no steps of its own.
> 11. The way back: steps 5 and 6, then `mv settings.old settings` **first** (the old build refuses the unknown key `quiet_list` and does not start), the two `.old` programs, step 8. If only the list is wrong: put a right one in its place, it is taken within 10 min with no restart.

## What was asked

**1. The code against the rule.** Each clause holds: `bot/replay/src/quiet.rs:43-46` (a, b, c, d), `:173` (LYNUSDT), `bot/live/src/pool.rs:98-100`, the file at the start and every 10 min (`slow.rs:588-592`), 3 days, 80 names.

| the file | what happens | proof |
|---|---|---|
| absent | the list in force stays, one alarm; at the start the whole pool | their test `each_bad_file_keeps_what_is_in_force` |
| empty; cut at any byte; any one byte changed | not taken | my tape: every cut and every byte of a file |
| yesterday's | taken: it is the rule's usual one (data through D - 1). Of 4 days ago: not | theirs and mine |
| wrong sum; 81 names | not taken | theirs |
| a name twice; the count of names wrong; a space in a name | not taken | my tape |
| a name not in the pool | taken, touches nothing; it stands in the record's line | read |
| no names at all, with a right sum | **taken**, all come back. The count always writes LYNUSDT, so it cannot come from it | my tape |

**2. Safety of a live change.** Their tests ask a stand-in whether a coin is busy; mine ran the whole program (frames, core, hands, a made exchange, the guard), 8 of 8 (measured):

| the list takes the coin out | orders | the coin is given up |
|---|---|---|
| before the blow; at the ms the entry would go | none | at once, the exchange empty |
| the entry just sent; the entry resting | the trade's own three, to flat | only when the exchange holds nothing of ours |
| the lot open; the take filled, the rest open (a part of the lot) | the same three, to flat | the same |
| back in the pool, a blow after 1 000 s | none | - |
| back in the pool, a blow after 1 200 s | three, as any coin | - |

The guard fired in none; no allocation on the first thread in the six with an order or a blow. Not run: an entry filled in part (the made exchange fills whole); the ledger's open row and the coins held each keep the coin, by reading.


- A lot, an order of ours, or coins in the count of the hands keep the coin in the feed (`live.rs:226-231`); the new entry is refused from the first ms (`main_loop.rs:828`). At a start the coins of the state file are heard until the account has answered (`main.rs:429-436`, `engine.rs:207`).
- The account's stream and the guard do not know the list: orders, fills and sales of a left-out coin go as before (read). A strange position in BTC closes the entries as it does now.
- The silence of 1 000 ms: over 328 days the 515 and the 515 less 33 large coins had the same 40 stretches (my count of this afternoon, `tk1129-verifier-2027-01-01-stops-3.md` § 5). The 30 are fewer than those 33.
- The weight: `ticker/price` of all coins answered `x-mbx-used-weight-1m` 2 more (measured): 12 of 2 400 a minute.
- The price question may hold the slow thread 2 s for the connection and 2 s for the answer (read). The clock is read each 60 s and may be 180 s old, the hands close entries after 120 s: it fits. A failure changes nothing on the first thread; a dead slow thread ends the program as before, and the guard sells.
- The first thread takes one lock every 100 ms only while a coin is leaving (`engine.rs:206-220`).
- Connections: both are made anew for each change; the old one is heard until the new one has spoken (`engine.rs:845-860`), so no print is lost by it (read).

**3. The hot path.** Per print: no new line. New: one flag at the moment of a send, and the list of leaving coins every 100 ms. Zero allocations: CI's `no_alloc.rs`, and my tapes with a coin leaving. The bench of one print, record to judgement, on srv under load (least of two keys): 613 ns before, 609 ns now; the order's text 1 745 and 1 738 ns. The middles swing with the load (636 - 820 and 669 - 920 ns).

**4. The count.** My own route: turnover from the exchange's daily candles, lots and blows from the year's two tables, loaded days from the files' names. **30 names, the same 30.** Days, lots and blows agree for all 539 coins; the turnover within 5 % for all but AERGO, STG and VELODROME, which the candles no longer have whole.

| coin | turnover, middle of 7 days, M$ | lots | blows of 5 % | left out |
|---|---|---|---|---|
| BTC / ETH / XRP | 11 070 / 6 185 / 398 | 0 | 0 | yes |
| ID | 10.1 | 0 | 0 | yes, at the border |
| AVNT / PROVE / ZEN / JUP | 1.2 / 1.1 / 2.3 / 7.2 | 0 | 0 | no: under 10 M$ |
| 1000PEPE | 137 | 0 | 1: 22 August 05:09:26, 6 coins that minute, one minute before the flash | no |
| ZEC | 1 639 | 1 | 0 | no |

These four and 1000PEPE are in the 33 of В-409 by hand: that list took the turnover of one day and put aside 05:10 - 05:16 whole.

**The year's money with the list day by day, D from data through D - 1:**
- The branch's own program for each day from 21 to 31 December (before that it refuses: the tables do not cover the window): 29 - 30 names, 88 lots on the next days, **none on a listed coin**.
- From 8 October (the first day with 300 loaded days) by the same rule without that refusal, a small script of mine and no more than that: **1 lot of 535 is lost, ENAUSDT 14 October, -0.67 $**. So the money of the year stays the same but for +0.67 $ of 8 239 $.
- What the rule's length buys (the same script): with 120 loaded days in place of 300 it would have cost 9 lots and 99 $, the largest NEAR of 3 June, 54 $.

**5. `woken.tsv` and the comparison.** A restart under the same day's list keeps the woken coins in; a new day's list puts them out (their test, read). It lies in `--dir`, so the same directory is needed. A torn file costs the memory, no more. `bot/replay` judges each blow and send by the list in force at its ms, and counts the warm-up of a coin that came back (`bot/replay/src/live.rs`, their test of a day with two lists and a wake). Two edges, in the record only, under «later».

## Later, none of it hurts tonight

1. `wake()` does not look at `Retry-After`: after a 429 it would go on asking every 10 s. At 12 of 2 400 it is not reached.
2. The `left out` line at the head of a new day's file is renewed only when a coin enters or leaves the feed (`slow.rs`, `Word::Pool` in `settle`). A coin that wakes, or is listed, while a lot of it is open is written wrongly there, and the comparison of that day judges by it.
3. A coin given up by the first thread and called back within the same 100 ms has never left the feed, yet warms up anew: 1 040 s lost.
4. `settle()` walks the table and copies some 500 names ten times a second, on the slow thread.
5. In a flash of the whole market each 10 s reading that wakes a coin makes both connections anew, up to six times in a minute. What that costs on two cores: not counted.
6. The border of 10 M$ has no width: in ten days ID came in and EIGEN went out. Each return is 1 040 s of blindness of a coin with no lot in 330 days.

Not checked: Tokyo itself (nothing there was touched); the clock's gate without BTC and ETH in the feed (no record of all prints from that machine).

Tapes: `kb/task/TK-1129/quiet-tapes.rs.txt`.
