# TK-1129 verifier: the second build of the night, 1 January 2027

**Interim, parts 1 - 3, no LAND yet.** Parts 1 and 2 may land as they are. Part 3 needs the repairs A, B and C of `kb/task/TK-1129/night-repairs.diff.txt`; it applies to the night head `d7492af5a`, is formatted, and is **not compiled and its tests have not run**.

- Scope vs owner words: «Почему 3 40 а не через час например» · «Ищи что то»: a line log, a setting of the lines, the step of D-2, a dummy that measures the exchange's own trigger. No rule of an entry or an exit is changed; the step of D-2 opens trading after midnight where there was none.
- Speed first: n/a — reading only.
- How checked: reading of the diffs and the CI result of each head; one read-only look at srv's copy of the probe's log. Nothing built or run.

| part | head | GC, Quality | word |
|---|---|---|---|
| 1 line log | `1e7be4085` | green, green | may land |
| 2 step of D-2 | `1e7be4085` | green, green | may land |
| 3 trigger dummy | `060ead461` | green, green | repairs A - C |
| the join | `d7492af5a` | both running at 22:31 | not read as a whole; holds 1, 2, 3, quiet and mechanics; lacks repair A |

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
