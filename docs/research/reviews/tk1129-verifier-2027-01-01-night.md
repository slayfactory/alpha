# TK-1129 verifier: the second build of the night, 1 January 2027

**LAND `t3/tk1129-night` @ `fab8f4f7297e127a37c86f52753f666dd0c65453`.** GC and Quality are green on exactly this head (runs 53187922457, 53187922559). All three settings may be on tonight (part 4). Parts 1 - 3 were read before the join; the repairs A - C asked for there are in.

- Scope vs owner words: «Почему 3 40 а не через час например» · «Ищи что то»: a line log, a setting of the lines, the step of D-2, a dummy that measures the exchange's own trigger. No rule of an entry or an exit is changed; the step of D-2 opens trading after midnight where there was none.
- Speed first: n/a — reading only.
- How checked: reading of the diffs and the CI result of each head; read-only looks at srv's copies of the probe's log and of today's live files. Nothing built or run by me. The merge into master gives exactly the tree that CI tested.

| part | head | GC, Quality | word |
|---|---|---|---|
| 1 line log | `1e7be4085` | green, green | may land |
| 2 step of D-2 | `1e7be4085` | green, green | may land |
| 3 trigger dummy | `060ead461` | green, green | repairs A - C |
| 4 the join | `fab8f4f72` | green, green | **LAND** |

## 1. Line log and `lines`
- Setting absent: every line asks for the same coins as now, nothing is dropped. New are counts per print in the first thread, one pass a second over them, and the file `lines-DATE.tsv`, which is written with the setting absent too.
- `full+ours`: line 0 asks for every contract; prints of coins that are not ours are counted and dropped before the core and before the log ring, so neither sees more records. The other lines keep ours. New listings and the living list follow.
- Memory: the buffers of a connection are of fixed size, a histogram takes about 4 KB. Disk: about 16 MB a day (estimate by reading). The page's own run with all coins on one line: 70 MB, 7 % of a core; I did not repeat it.
- The two repairs of the plain dummy are in as given, each with a test.
- Harmless: the last second's row of a day goes into the next day's file.

## 2. The step of D-2
- Open lots keep the rules they were sent with. A new tick or lot waits while the coin holds a lot. Resting entries are not touched when the archive comes at 07 UTC.
- 00:00 - 00:01: the rules of the evening stand; the day is turned a minute after midnight, from the saved file of D-2.
- The list of still coins is made from closes, not from the step. A coarser step keeps a coin off, never lets it in.
- A tick changed overnight: the step is never finer than the tick of the exchange's list, which is asked again through the day.
- If D-1 never comes, the next midnight finds no older step: no trade in that coin, as before.
- Not rechecked: the coordinator's count, 191 of 96 245 and 56 of 41 073 coin-days (0.20 % and 0.14 %).
- Optional, low: a coin listed partway through D-2 takes the step of a part of a day. `warm.rs`, `steps()`: `older.get(&c.name).filter(|_| stepped(c, day - 1))`.

## 3. The trigger dummy
| attack | found |
|---|---|
| can it fill | only if the price moves about 5 % more between the touch and the match. Then it is sold at market at once and no more dummies go |
| taken for a foreign order | no: in 8 of 8 triggered orders of the probe the order's own message carries our client id, and comes 4 - 7 ms before `TRIGGERED` |
| left on the exchange | after a crash, or a stop within 2 s of the send: possible, harmless, it expires when touched. After a 5xx or one failed cancel: possible too, **repair C** |
| a real entry's place | one dummy alive a coin: one conditional place of ten |
| the spare 10 % stop | two dummies in the air hold both REST connections: usually 10 - 16 ms, up to 2.7 s if the exchange holds them. **Repair B** |
| a real entry in the same second | after the join the dummy is on the REST lane, not on the order connections. A real order of the coin cancels it |
| memory | a log record grows from about 112 to 200 bytes: up to 25 MB more once the ring has gone round (estimate by reading) |

### Repairs
- **A, must** (`bot/live/src/live.rs`, after `rig::dummies(…)`): `rig::triggers(&mut self.rig.hands, &self.rig.core, &t.ev, now);`. Prints go through `Live::on`, which has its own loop; `triggers` is called only from `Rig::event`. Without the line the setting does nothing in the live program, and no test sees it. **Test asked for:** in `bot/live/tests/`, `trigger_dummies(5, 0)`, a second of prints, then a fall of 4 % through `Core::on`: one REST `POST` with a client id that starts with `dt`.
- **B** (`bot/hands/src/lane.rs`, `take`): one trigger dummy in the air at most, so one connection is always the stops'. With a test.
- **C** (`bot/hands/src/trigger.rs`): a cancel without an answer, or refused, goes again each 2 s, five in all; none goes, and no dummy is sent, while the exchange has asked for a pause (429, 418); a 5xx to the `POST` no longer counts as a refusal. No test of its own yet.
- Optional, not in the patch: `cancel_all` could cancel the dummies at a clean stop; the program may end before the lane sends them, so the gain is doubtful.

## 4. The night head `fab8f4f72`
- **The repairs** stand in it byte for byte as given (`diff` of the three code files against the patch: empty). The later three commits touch tests and one page only.
- **The joins:** it holds all of line log, dummies, mechanics, quiet and the trigger dummies. Every place resolved by hand was read: the 15 settings keys and their order; the files of the day, all opened, counted and flushed; the trigger dummy moved from the order connections to the REST lane. No conflict was settled by dropping a side, but for the dummies' word enum, lost in `343a481a6` and put back in `d7492af5a`.
- **The trading path since the build that runs (`ba5c29b6d`)**, both new settings absent: one test for "no trigger" an event; a position word of 0 no longer goes to a dummy; a filled dummy hides 10 s. Real orders are sent as before. The guard's own code is not touched: its program need not be replaced.
- **The Live-level test** is in `bot/live/tests/road.rs`: 1.2 s of prints and a fall of 4.1 % through `Core::on`, 0 requests with no setting, 1 with it. It failed on the two heads before for its own made exchange (no margin list), on the proof branch too, so those runs prove nothing of the call. **Now they do:** `ok` on this head; on the proof branch `b51402dd0`, which differs by that one line only, it alone fails: 0 requests where 1 is due, with entries open and the move seen.

### The three settings for tonight
| setting | word | why |
|---|---|---|
| `dummies 200` | **yes** | it runs so since 17:55 UTC: 4 sent in 94 minutes, 4 expired, 0 filled, 0 refused; the day's cap is far |
| `lines full+ours` | **yes** | needs `--conns 2` (the program runs with 2). Until 16:20 UTC today both lines heard all 833 coins on this machine, so the load is known and under that. In the day's 428 minutes, the busiest of 463 552 prints included: 0 records lost, 0 prints missing, our own part 7.4 ms at worst (47 ms in the first minute of the first start) |
| `trigger_dummies 200` | **yes** | 5 - 25 $ each, one a coin, 8 alive at most, behind the real stops on the lane. New to the exchange is only `IOC` on a conditional order: refused twice, they end by themselves |

- **The one thing to know of the full line:** the exchange cut connection 0 twice today in a rush (14:34:47, 15:00:31 UTC, `TLS closed by the other end`), when both heard all coins; it was back in 1 s and the other line covered it: 0 prints missing. Since both hear ours only (16:20) no cut, but no rush either, so it is not known whether fewer coins help.
- **Memory:** 70 MB was measured for the old build, both lines with all coins. The new record's ring adds up to 25 MB once it has gone round, about 5 - 7 minutes after the start at today's 40 000 - 50 000 prints a minute (estimate by reading). The machine has 943 MB and 2 GB swap; the peak is the warm-up, and it is as before.
- **Way back:** the build of 17:55 does not know `lines` and `trigger_dummies` and will not start with them in the file. Take both lines out before going back to it.

### The first 10 minutes
1. `live.log`: `833 coins, 48x listened to, 2 connections, spin false, the first hears every contract`. `events`: `start` with the right commit, both connections `Up`, `entries open` at the next whole minute.
2. `lines-2027-01-01.tsv`: two rows a second, `full` and `ours`; `full` has more prints; `sock_p99_us` well under 1 000; `reconnects` 0.
3. `minutes-2027-01-01.tsv`: `ring_lost`, `bad`, `unknown`, `missing` 0; `inside_p99_us` mostly 170 - 300 as tonight; `prints` as tonight (40 000 - 50 000), for the foreign ones are not counted there.
4. `events`: no `DummiesOff`, `DummyFilled`, `DummyStuck`.
5. Memory of the program under 120 MB and swap not growing after the warm-up (`free -m` twice, 5 minutes apart).
6. `trigger-dummies-2027-01-01.tsv` may not be there yet: a move of 4 % is rare, and no file means no move. At the first line with `why` = `-`: status `expired` (triggered) or `canceled` (not triggered in 2 s), `code` 0. If the first says `refused`, take its `code` and the setting out; nothing else is harmed.
