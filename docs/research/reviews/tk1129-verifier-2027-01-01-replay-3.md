# TK-1129 verifier: the comparison tool, third reading, `t3/tk1129-tape` @ a5f7d95e8

**RETURN.** G1 - G5 are closed, G6 behind a flag `day.sh` does not pass. Two wrong bots still read «0 unexplained, 100 counted»: one that never keeps the 500 $, and one that prices every order one step off. Both are a few lines in `live.rs`. GC and Quality are green on this SHA. Tried with my own build on srv (`/root/tk1129-verify-replay3`), on the rows of 28.12, 14.04, 04.12 and the real record.

## Blocks the count of 100

- **H1. A bot that ignores the 500 $ passes.** Spec 16A.5: what does not fit is not sent. Our replay is a bot a coin, so it sends too, and a live send is never held to the room (`live.rs:694`); only a *refusal* is (`:670`).

| day | sends | made over 500 $ | most held with the order | the tool says | a right bot (refuses them) |
|---|---|---|---|---|---|
| 04.12 | 55 | **15** | **1 348 $** | 55 equal, 55 counted, 0 unexplained | 41 equal, 14 `NoRoom` named, 0 unexplained |
| 14.04 | 47 | 1 | 723 $ | 47 equal, 47 counted | 46 equal, 1 named |
| 28.12 | 26 | 0 | - | the room is never tried | the same |

  Put right: a live send with `held_live(ms) + asked > ROOM` is unexplained. `held_live` is there already, and the right bot shows it gives no false alarm. Print how often the room was tried: a hundred quiet sends say nothing of it.
- **H2. The order's price is not held, and step (a) asks for the price.** `order_price` (`live.rs:600`) names any one step off «today's tick», also where the live row's own `step` equals ours.
  - Every order one step up, or one step down: 128 of 128 named **and counted**; on the real record 13 of 13. One step is up to 11.7 | 10.6 | 15.1 bps (middle 0.2 | 0.8 | 1.6).
  - No `send` row in `rows-`, or an empty file: the price is not looked at, 128 of 128 «equal». Two steps off: found, 128 of 128.
  - Put right: one step is a name only where the live row's `step` differs from ours and its price is `toward_extreme(extreme, its step)`; a send with no row is unexplained. The 14 real sends all hold this, so no false alarm.

## 1. G1 - G6, my old spoils run again

| | then | now |
|---|---|---|
| G1 real record, extreme with extreme | 4 of 13 equal | 13 of 13 |
| G2 first lot never closed, later sends `NoRoom` | 24 of 24 / 30 of 45 / 51 of 53 cleared | 0 / 0 / 0, and the lot is a line of its own |
| G3 no send all day under a hole line a send, or «no coin open» | 128 of 128 cleared, each | 0 cleared |
| G3 a silence claimed before a send that is gone | cleared | 0 of 3 cleared (28.12) |
| G4 the count's start, builds, a program up for days | none | held; no start = error, unknown build = not counted |
| G5 whole lots at the tape's own price: all sold 1 ms after the fill | 16 of 52 found | 43 of 52 |
| G5 stop 0.5 % nearer / exits 5 ms early | 16 of 35 / 37 of 52 | 28 of 35 / 46 of 52 |
| G5 exits 1 / 5 / 20 / 200 ms late | 46 / 49 / 48 / 51 of 52 | 49 / 51 / 51 / 51 |
| G5 stop 0.2 / 0.5 / 2 % farther | 28 of 32 / 26 of 30 / 20 of 21 | 30 / 28 / 21 |
| G5 price 0.2 / 0.5 % worse | 42 / 44 of 52 | 52 / 52 |
| G6 sent half, ten times, no `Sized` line | «equal» | found with `--money`; **without it still «equal»** |

- The page's «found on every lot» for «all sold 1 ms after the fill» and «1 ms late» holds for its own spoil, which keeps the old price. At the tape's price nine and three are missed, worst TAKEUSDT -17.75 $ (name 9, the engine at exactly 8 ms). Exits are not counted in step (a).
- Pairs (wrong side with the true one refused, 20 ms late with a hole, two coins exchanged, doubled, an extra send): all found. The door refuses 2025, January, 31.12 and 01.01 as before.

## 2. Words missing from the table

- The live send itself: no room is asked of it (H1). `rows-` without the send row (H2).
- `Sized` missing: the table says «unexplained»; without `--money` it is «equal», 128 of 128. `day.sh` never passes `--money`. The clean days and the real record give 0 more lines with it: pass it.
- A send line the reader cannot use is dropped with no word: an extra send stamped two days earlier or 0, a line cut short, another first word: 0 unexplained. Print lines read against lines used.
- A build not in `builds.tsv`: 18 sends missing after a restart at noon, no «STOPS». The line «not named … 18 unexplained» is printed, so a reader sees it.
- `start` after a fault: the total no longer says a count was closed with unexplained lines, nor that a day between two was left out. Print both.
- `reference` is not compared, but a wrong one shows in the size: 0.1 % off found for 25 of 26, 1 % off for 26 of 26.
- A hole with two true ends: 2 of 27 sends go out (7 %), at 3 the day does not count. As the page says; about 11 a hundred is the most that can hide.

## 3. «Still not found»

| | blocks? | why |
|---|---|---|
| send ms shifted, 1 / 3 / 2 | no | beside the engine alone (names 7 and 6); beside our replay every shifted live send is found |
| half / double coins of unfilled sends | no | that is our replay's row beside the engine; the live size, half or double, is found beside our replay, unfilled sends too, if there is a `Sized` line |
| `noroom` on 6 of 11 | no | the 500 $ really are full there; the other direction is H1 |

- The cut beside a thin book is not held either: on 28 of 128 sends our replay sends less (ZEREBROUSDT 719 of 21 583 coins), a live «sent in full, `beside_book: None`» is «equal», also with `--money`. The dry run has no book: before step (c), not now.

## 4. The real record

- 31.12 from the start: 13 of 13 equal, 33 of 33 lot rows equal. One more on 01.01 (MAGMAUSDT 00:03:20): equal. By my own reading of the files: the order's price by 5.2 from the extreme, 14 of 14; the extreme among the prints kept around the send, 13 of 14 (COOKIEUSDT's is older than the 1 s kept); a print at the stamp, 14 of 14. Latest 322 ms.
- This is the record beside itself. The archive is the first real test.
- **The page is wrong on the old hole lines:** it says they lie before the count's start. The running build f3b11dabf *is* the count's first build and writes the old form: all 697 hole lines of 31.12 are of it. Nine blows were refused `Blind` after the start, seven by a hole, two in the warm-up. Expect lines «unexplained» on 31.12 wherever our replay sends there: false alarms, each costs a look, and the count then needs a new `start`.

## 5. The core

`git diff 669f2b1ac..a5f7d95e8 -- bot/src src looks`: one word, `pub` on `stop_order_px` (`exits.rs:242`). Nothing else of the core moved.

## Time

A comparison of one day 3 - 8 s. One slow road: a claimed silence reads the whole store each time, over 2 minutes for a day with 96 claims; the program writes one at most.

A fresh run of the three days with my build gives the rows the spoils stood on: 67, 219, 501, none different ($ apart).

Not checked: the archive of 31.12 (not out); today's `tickSize` of the exchange against the live `step`.

Scope vs owner words: «нужна максимальная правдоподобность движка» - the tool, its page and the record only, five items, nothing built.
Speed first: spoils applied to all sends of a day in one run, two processes at a time on srv, no engine run; my own build 10 min 37 s beside the reading.
