# TK-1129 verifier: the live day beside the backtest, second reading, 2 January 2027

**LAND `t3/tk1129-live-day` @ `6db496e414e1ea75ccb631ab4465c6a0985d6203`.** The four repairs hold, no new false «equal», no false stop opened on the real record of 1 January. One stop there is certain and right: the bot's `Late`.

- Scope vs owner words: «и также мне кажется нужно совместить на одном графике бековую сделку и реальнуб» - the twin is as it was, and the day's dollars now stand on the same order; «давай лучше проблный деньб на минимальный объем. а то вдруг все монеты сразу будут плохо работать и надо будет чинить» - a lost, extra or doubled send of the small day is now told.
- Speed first: base 4 min for 27 doctored days (the executor's). Only the diff from `9587a2fb5` was read, its binary used (sources equal to the head by checksum). 29 doctored days at 8 s, two at a time, beside four made days on the real record. All 29 ran though only the changed ones were meant: a filter of mine was lost.

## 1. The repairs

| repair | measured |
|---|---|
| an extra order not filled (01, 03, 25) | «sent here, not there», equal stays 7 |
| a sent note with no row (04, 06) | unexplained, the trial stops |
| two rows of one blow (22, 23) | «sent twice», stops |
| «240 minutes» (05, 06, 13) | «only the backtest» or «the live core refused it: Late», stops |
| a restart's exit beside an unnamed one (12); half filled (18) | «exit kind»; «filled in another part» |
| the page's dollars, real MAGMAUSDT of 1 January beside a twin of 317 $ | 0.03 $ and 0.03 $ |

The other cases say what they said before. The executor's table is right in every row I ran.

**The real record of 1 January beside a made backtest** (`kb/task/TK-1129/live-day-real.py.txt`):

| the backtest | the tool |
|---|---|
| agrees, and sends where the bot said `Late` | 2 of 2 equal, 5 refusals alike, 0 «240 minutes»; stops on `Late` alone, 1 + 1 |
| agrees, without that send | the same; stops on `Late` beside our replay, 0 + 1 |
| lacks PLAYUSDT | «sent here, not there» and «only live», stops |
| has one more long off the list at 14:30 UTC | «only the backtest», stops (it was «240 minutes») |

**Left over, no reason to wait:**
- A `Blind` that was a hole in the feed still reads «240 minutes» on a long off the list while that clock holds some coin (27). The bot's `blind` line has the true reason. It cannot happen on 1 January (no `Blind` that day), and since 16:20 UTC no coin is held by that clock.
- Two coins in one ms on one side still give a false stop (07), and one lost row of such a pair would stay unseen.
- On a wide screen the new heading is cut after «Бектест на заявке бота».

## 2. What the first real comparison must show, corrected

- **«963 lines» of my first list was wrong as a fixed number.** The tool also reads the next day's log, which grows: 996 an hour later. The check is **lines read = lines used**.
- 4 starts, 692 of 1 440 minutes, MAGMAUSDT 14:08:00.790 and PLAYUSDT 21:19:10.145 UTC «there yes», «240 minutes» nowhere.
- **The trial will print STOPS in any case**, for RIVERUSDT, a long at 22:43:04 UTC, the bot's `Late`: 1 beside our replay, and 1 beside the engine if the backtest sends there. That one is explained by hand. Any other unexplained line is a real question.

CI read: GC 53237314941 and Quality 53237314955, success on the head. No conflict with master `3be454636`.

---

# First reading, of `9587a2fb5`

**RETURN `t3/tk1129-live-day` @ `9587a2fb51a121a4f2f7f02276fadef9cb48f0d7`.** An extra live order that was not filled is printed «equal», and three kinds of a missing or extra send do not stop the trial. All four repairs are small and in the comparison, none in the bot.

- Scope vs owner words: «и также мне кажется нужно совместить на одном графике бековую сделку и реальнуб» holds (the twin starts at the same ms in 8 of 8 pairs); «пусть графики в боте открываются как в блоке "сделки"» is untouched (`bot.html` is the landed one); «давай лучше проблный деньб на минимальный объем. а то вдруг все монеты сразу будут плохо работать и надо будет чинить» - the list of coins works, the day's dollars do not compare (repair 4).
- Speed first: base 60 s of `day.sh` (the executor's). Mine: 26 doctored copies of the made day at 8 s each instead of 40, two at a time. The store-wide search for silences was switched off in the record; the undoctored day printed the same bytes with and without it. No engine run.

## Repairs

Each row is a doctored copy of the made live day (`kb/task/TK-1129/live-day-attack.py.txt`, case number in brackets), or the real record.

| # | what was done to the record | what the tool says | what it should say |
|---|---|---|---|
| **1** | An extra live order, not filled, none in the backtest (01) | The main table: «only live», the trial stops, right. «Live orders beside the backtest»: **«sent here yes, there no; equal»**, and it is counted, equal 7 -> 8 | sent here, not there |
| **2a** | The bot's note says `sent: Ok`, its `send` row is lost (04) | **Nothing.** The report is the same byte for byte | unexplained: a sent note with no row |
| **2b** | Two `send` rows of one blow (22; with a second order number and fill, 23) | The sends stay 13, equal 13. Only the rows' section has «bot only» | unexplained: sent twice |
| **3** | A live long is gone, its note kept as `Ok` (06), made `Err(Late)` (13), or gone too (05) | **«240 minutes», not listening**; beside the engine 0 unexplained, no stop | the bot's own word, else «only the backtest» |
| **4** | Not doctored: the page's day row | «Бот» and «Бектест» in dollars side by side, 20 $ orders beside orders of 316 $ (the middle of 54) | both on the bot's order |

**1** is on the real record already: PLAYUSDT, 1 January 21:19:10 UTC, sent and not filled. With an empty backtest the tool prints «sent here yes, there no; equal». The cause is `beside.rs`, `differences`: no fill on both sides returns no difference before `sent` is asked. Two smaller holes in the same function:
- A `restart`, `guard` or `silence` exit gets no «exit kind» where our replay has no name for the backtest's exit (12). With the name there it does (11).
- A half-filled order is «equal», since coins are not compared (18). The rows' section does say it.

**3** is a guess used as a proof. `still_held` asks only three things: a long, a coin off the list, and some coin held in that minute. It is asked before the bot's own word.
- The control: the same record with no coin held gives «the live core refused it: Late» (24) and «only the backtest» (26), and the trial stops.
- The core writes a note for every blow, and for a coin held by this clock the note is `Err(Blind)` (`main_loop.rs`, `send`). `Late` is checked before the list, so `Late` is never this clock.
- Repair: «240 minutes» only where the bot's note of that blow is `Blind`. Any other word wins; no note = «only the backtest». The test `silences_and_the_240_minutes_have_their_own_clock` has no note and changes with it.

**4** is landed code, but this branch brings its first real day. The chart is right: it gives % of each side's own order. The made day could not show it, because its rows kept the large sizes. Repair: the backtest's result as a share of its order, times the bot's order.

## What held

| attack | the tool's word |
|---|---|
| a restart 30 s before a missing send (08) | 4 starts, «warm-up after a start» |
| the same restart, the send kept (09); a send in a warm-up (21) | unexplained: «sent while the record says: warm-up after a start» |
| a `send` row without the bot's note (03); the wrong side (20) | unexplained: «a line of the record the reader cannot use» |
| a late refusal, no coin held (24) | unexplained: «the live core refused it: Late» |
| an exit by the own stop (10) | «own stop on the exchange for the backtest's exit» |
| an `oldstep` send our replay refused (25) | unexplained: «sent what our replay refused: NotOurs» |
| a price one step off (14) | unexplained, with the right price by the day's step |
| two coins in one ms on one side (07) | one true send is called unexplained («the blow's price differs»): a false stop, never a false «equal» |

Worth knowing, no repair asked:
- `oldstep` itself is never printed. A send with it at the same price is plain «equal» (15), and the reader is not told which step was used.
- An order the program held back (16) or the exchange refused (17) is «equal» in the main table and counts toward the 100; each is named only in its own section.
- For the real account «the latest send would have been late by 0 ms» is not a measurement: the field is set to 0.
- `day.sh` takes `rows-` of the day alone, so a lot sold after midnight has no exit. None on 1 January.

Checked besides:
- The five live builds give the rows of 271e21b79 on both days, but for the `ref:` / `ext:` words, as `builds.tsv` says. A new live build needs its own line there; without one the trial stops, loudly.
- The dry record, which has no such files, still opens on the page (16 trades; the executor's page output, read by me).
- The longer reasons stand in a block that wraps, so the phone layout holds by reading; I did not open it on a phone.
- The troubles list on the real record names BULLAUSDT and BTCDOMUSDT (margin or leverage), VTHOUSDT (a dummy with no answer) and the five names the requests cannot carry.

## Merge state

No conflict with master `3be454636` or with the split lines `ba6ce1b19` (`git merge-tree`). GC and Quality are green on the head. In `bot/src` the branch adds only a read-only look at a lot, used by the replay.

## The first real comparison, 1 January: what it must show before we believe it

Read from the real record with an empty backtest, so these are the record's own numbers:

1. **Lines read = lines used (963 at that hour, it grows); 4 starts; 692 of 1 440 minutes.**
2. **Two live sends, both with a backtest send at the same ms:** MAGMAUSDT long 14:08:00.790 UTC (bought 3.33576 13 ms later, sold 3.34131 by the limit 30 ms after the send) and PLAYUSDT long 21:19:10.145 (not filled). «There no» at either = an extra live send, whatever word stands beside it.
3. **No row «240 minutes».** The bot wrote no `Blind` note on 1 January, so on this head every such row is a missing send. Longs off the list between 12:37 and 16:16 UTC are where it can appear.
4. **Six refusals by the bot:** five `NotOurs`, which our replay must refuse too, and one `Late` at 22:43:04 UTC (a long). If the backtest sends that one, it is the news delay and must be written down by hand; the tool will stop the trial on it.
5. Every «warm-up after a start» lies within 17 minutes of 12:20, 16:20, 17:55 or 19:52 UTC; every «down» is before 12:20:34 or beside one of the later three starts. Any other backtest send needs a named reason; «only the backtest» stops the trial.
6. Two sends say nothing about money, and the page's dollars of that day are not comparable before repair 4.
