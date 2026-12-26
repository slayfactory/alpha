# TK-1125 verifier: the honest look as one command (`t3/tk1125-new-days-ready` @ d1752e83fe8ecffd1a519bade757b4ca9ee72984) - RETURN

**The seen days are right to the cent. On February - July the same command would stop without an answer, would leave out 44 contracts that died, and its lock can be passed by mistake.** No day of February - July and none after 18 December was read: file names, answer codes and sizes only.

Scope vs owner words: «пока не надо делать форвард на другие месяцы. я еще почти не видел сделки мне надо провалидировать вообще то что у нас есть» - in force; the branch opens nothing and nothing was opened here. «поверхностные выводы ложно положительные ложноотрицательные не нужны» - items 3 and 4.
Speed first: the look runs once, 815 s on the seen days; the wall that decides is the fetch of books (item 4b), not the engine. My own count of the words takes 18 s. Nothing asked to be made faster.

Own code and output: `kb/task/TK-1125/new-days-ready-verify/`.

## What stops the landing

| | found | how known |
|---|---|---|
| A | The vendor's order-book hours hold no snapshot before mid-September 2026; the walk knows no book until a snapshot row. On stretch (a) every lot is without a walked exit: 100 % against the bound of 15 %, STOP by § 5 (4) after all the downloads | TK-930 (0 snapshot rows on 14 days 2025-07 .. 2026-08); `replay.rs` lines 5, 53, 136 |
| B | 44 crypto contracts traded in February - July are not in the engine's list of November (539 names): 3 190 of 96 277 contract-days, 3.3 %. Their files are in the store, so coverage says 1.00000 | names counted |
| C | The lock passes a page that holds his NO, and a wrong range; `srv.sh` and the binary have no lock | tried, `lock-try.txt` |
| D | `SCRATCH=` on `/box` fails at the overlay: that mount makes no links | tried on a mount of my own with the same settings |
| E | A share that cannot be counted (NaN) says «pass»; a missing `counts.tsv` lets `srv.sh read` go on | read in the code; line 87 tried |

## 1. The lock

Refused, as it should be: swapped dates, one day, no dashes, short form, a space, text after the date, partly before, partly after, 30 February, a line break, `SEEN_FROM` in the environment. A local page is not used, only origin/master; no fetch = refused.

Passes and should not:
1. A draft page on master that quotes his NO and names the two dates. The test is «any «…» and both dates anywhere».
2. A true page that also names the gate's days: `2026-02-01 2026-12-18` and `2026-07-31 2026-12-18` pass, so August and September open too.
3. `srv.sh <from> <to> build|read` on srv and `alpha-wickentry book new-days --from --to` (also `blow-list`, `retune`, `book walk`): no lock at all.
4. Nothing keeps the look to one: a second run writes over the words. The words are not committed after the join, so the first ones can be lost.

So yes: $ of a closed day can be joined by mistake, by `srv.sh` called by hand (`read` needs its own `build` before it) or by a page written as a draft.

Ready text, tested on eight cases (`lock-ready.sh`, `lock-ready-test.txt`): the range is one of the two whole stretches of § 1 and the page holds the exact line `OPEN <from> <to>`. For `srv.sh`, after line 9, and in `run.sh` as said beside:

```
# run.sh writes open.ok after newdays_lock passed and counts.pushed (the pushed commit) after the push of the counts
if [[ $FROM < 2026-10-01 || $TO > 2026-12-18 ]]; then
  [ "$(cat "$P/open.ok" 2>/dev/null)" = "$FROM $TO" ] || { echo "REFUSED: run.sh did not open $FROM .. $TO"; exit 1; }
  if [ "$STAGE" = read ]; then
    [ -s "$O/counts.pushed" ] || { echo "REFUSED: the counts are not pushed"; exit 1; }
    [ ! -s "$O/read/words.tsv" ] || { echo "REFUSED: the words of $FROM .. $TO were read once"; exit 1; }
  fi
fi
```

Line 87: `[ -s "$O/counts/counts.tsv" ] && ! grep -q STOP "$O/counts/counts.tsv" || { ...; exit 1; }`. In `run.sh` after `join_money` of a new range: `git add`, `git commit`, `git push` of the words at once. `lock_test.sh` takes cases 1 and 2.

## 2. The order

- On the screen no $ stands before the push. The push comes before `join_money`; a failed push stops the run.
- **On srv's disk $ exists before the counts**: `run/p*/fills.tsv` (`net_usd`), `walk.tsv`, and `walk.summary` with sums by cell. § 1 says «pushed before $ is joined», so the letter is kept, but one look at `walk.summary` shows the sum. Ready line for the page: «`walk.summary`, `fills.tsv` and `walk.tsv` of a new range hold $: nobody opens them before the push.» Better: the launcher moves the sums of `walk.summary` aside until `read`.
- Stops that stop: coverage, the count file, the gate (`1000.70 406 52.4`).
- Stops that do not: NaN (`NaN > bound` is false: `newdays.rs`, `pass(outside > b)`, `pass(no_walk > ...)`); no `seen-outside.txt` = the verdict «-» without a word; § 5 (2) counts archive against store, not against the engine's list. Ready: `let pass = |stop: bool, x: f64| if stop || !x.is_finite() { "STOP" } else { "pass" };` and the launcher refuses an empty `OUTSIDE_SEEN`.
- The tables `mended/`, `one-clock/`, `one-clock-live/` print «word: yes» for rows of § 4. Three more «words» beside the real three: status «row» there.

## 3. The words by my own code (seen days, `wd.txt`)

| | mine | launcher |
|---|---|---|
| word 1 | 1 000.70 $, 406.25 lots, fall 52.41, [621 .. 1 419] | 1 000.70, 406.25, 52.41, [615 .. 1 444] |
| word 2 | +0.541 R, 200 / 211 lots, [0.27 .. 0.78] | +0.545, 199 / 210.25, [0.28 .. 0.79] |
| word 3 | +0.407 R, 266 / 147, [0.07 .. 0.78] | +0.407, 266 / 147, [0.07 .. 0.78] |

Word 2 differs by the age limit of a book, bands by the draws. The words follow § 3, their order and shut doors too.

What the open wording of the frozen page can move, on the same seen lots:

| reading | number |
|---|---|
| word 1, the charge as § 2 words it (one worst quarter of all lots) | 994.28 $ |
| word 1, first day by the step of 30 September, contracts without a day before out | 985.86 $, 404.25 lots |
| word 1, blocks of 13 days | [487 .. 1 527] |
| words 2 / 3 on the lots the deposit took | +0.526 / +0.450 |
| words 2 / 3 on every contract | +0.434 / +0.085 [-0.13 .. +0.25] |

None turns a word on the seen days; word 3 is open to it (it is lost on every contract).

**A ninth hole, not on the page:** the code charges a lot without a walked exit by five bands of day volume (borders 5 / 20 / 70 / 850 M$); § 2 says one worst quarter of all walked lots.

### Which holes are closed before the days are opened

| hole | before the opening? |
|---|---|
| 1 first day's step · 2 lots of words 2 and 3 · 3 the sample of the outside share · 4 blows of the engine · 5 the coin list · 7 the charge without 504 · 9 the bands of the charge | yes, each moves a word or a stop |
| 10 books without a snapshot (A) · 11 the month of the last evening · 12 the day before the first | yes, new, below |
| 6 rows without a command · 8 the clock of the early fills | rows only; a line now is cheap, it may also be written later, before the row's code runs |

Ready text for `new-days-freeze.md`, a section «2a. Said more exactly on 26.12.2026, before any new day is opened»:

- First day: the price step of the first day of the range, and of a coin's first day in the store, is that day's own, as in the gate's run (`ctx_db.py`). By the step of the day before the seen days give 985.86 $ in place of 1 000.70 $.
- Words 2 and 3 are read on every fine-step lot of cell 1504 before the deposit; word 1 on the lots the deposit took. «Under 100 lots a grid» counts the same lots.
- § 5 (3): the blows of the engine = the order rows of cell 1504, filled or not, one a coin, side and print.
- § 5 (5): for each blow that filled, the last print at least 1 s before it against the best bid and ask of that moment. Seen share 0.3666, so the stop is at 0.7332; it catches a broken book only. A share that cannot be counted stops the look.
- The contracts are the crypto USDT names of Binance's archive that have a day in the range, those that died included; the list is made from the archive's file names on the day of the run, written to `list/symbols.txt` and pushed with the counts. § 5 (2) counts the archive's contract-days against the days the engine really read, 99 %.
- A lot without a walked exit is charged the mean gap of the worst quarter of the walked lots of cell 1504 in its own band of day volume (borders 5 / 20 / 70 / 850 M$, the turnover of the UTC day before). On the seen days that gives 1 000.45 $; the gate's 1 000.70 $ pools the lots of cell 504, which exist there only.
- Months are by GMT+4: the evening of the last day after 20:00 UTC is counted to the last month, not to one of its own.
- 31 January 2026 (18 December for the other stretch) is read for the turnover of the day before, and its last 10 minutes for the mark «repeated». No lot and no $ of that day exists.
- Books before 15 September 2026 hold changes only. The book of a moment is built from the changes since 90 minutes before it (TK-930); a level not changed since is not seen. Before the opening the same is done on the seen days with the snapshot rows left out, and these stand here beside the usual ones: $ of word 1, R of words 2 and 3, the lots that cross 100 000 $, the share without a walked exit, the outside share. Seen: [to be filled by the run]. The new days are read by that way alone.

## 4. What February - July has and the rehearsal had not

**a. Contracts that died.** The archive holds 573 crypto names for the 181 days. The engine's list lacks 44 (`names-not-in-the-engine-list.txt`; TON, IP, DENT, COS, LRC among them), 3 190 contract-days. On 1 October - 18 December none is missing, so the rehearsal could not show it. § 2 says «those that died later included»; counted against the list § 5 (2) reads 96.7 % and stops. None of the 44 is in `contracts.csv` either (the listing day): they need a row there.

**b. Books.** The hour files exist by name for 14 of 15 coin-hours tried, dead coins too, but without snapshots (A). The warm way needs the hours from 90 minutes before: about 2.5 files in place of one, so about 43 GB stored in place of 17 (model: 1 099 coin-hours x 181 / 79 x 2.5 x 6.9 MB). TK-930 proved it within 1 % of the price on 29 coin-hours; word 2 reads 2 %, the row H-540 up to our stop: that is not proven. «About 1 h» does not hold until this is built and timed.

**c. Room.** `/` has 6.2 GB free, `/dev/shm` 1.9. `/box` makes no links (`ln -s`, `cp -as`: input/output error), its write cache lies on `/`; after the failure the half-made store is taken for a whole one at the next try. `need /dev/shm 2` stays, whatever `SCRATCH=` says. Way out: fetch an hour, build the asked books, keep them, delete the hour; nothing larger than an hour then lies on the disk.

**d. January.** `blow-list` decodes the whole of 31 January for the turnover, `coin_marks` its last minutes. No lot of January. A line in the page and in the opening page, since the month is the reserve.

**e. Memory** (measured, one grid, 4 threads): 3.10 GB for 18 days, 4.82 GB for 48; about 12.5 GB for 181 (model), under the cap of 20. The books must not lie in `/dev/shm`: they count into the same cap.

**f. Without a finding:** no date is built into the reader, the walk, the quotes or the one-clock way; contexts of February - July exist, so the coins keep their numbers (a new list gives the 44 new ones: the gate shows whether that moves a cent); a changed price step is taken from the day before, as for 33 coins in December; the charge without cell 504 is 0.25 $.

Stretch (b), 19 December - 5 April, has snapshots and none of A; it has the list question and the store to fill.

## 5. Rows of § 4 without a command

May be read later on the same days without spoiling them, if three things hold: the text is not touched after the opening; the code first returns its seen number and is committed before its writer sees a table of the new days; it is run once.

| row | later? |
|---|---|
| mark's state (H-571) · the stick's end (H-561) · the fast stick (H-568) · take of 2.5 % (H-581) | yes: rule, borders and seen number are written, the source is trades and mark rows; the mark files of February - July exist by name (7 of 7 tried) |
| against the mark's wave, O1 (H-549) · size by the money behind (H-540) | yes, but only after the book question (A) is settled, and by that book; H-540's mark reaches further than the 1 % proven |
| the share of fills in the last third by both tips | yes |
| the order's life without live's largest fall | after one line: «the largest fall = from the highest point of live's running sum to its lowest one after it; the lots closed between are taken out of both» |
| the lot held to 5 % of the $ in the book | **no**: neither the depth nor a seen number is written; both before the opening, or the row is struck |
| the wall (H-537) | **not on February - July as written**: it asks for that day's `exchangeInfo`, none older than 22 December is held (`wall-five.md`). Strike it for stretch (a), or write now «by the bounds of 22 December» |
| «Список» | shut, no tables |

## 6. Diff, CI, merge, language, card

30 files, +1 665 -9. GC and Quality are green on the head. Merge with master fa1b7aa31 is clean. English, his words in «…»; `kb.py check` has 0 errors. The gate row, coverage, counts and words of the page equal the stored tables.

The card `kb/task/TK-1125.md` has no line of this work. Ready, into «Next»:

«- **26.12, the honest look as one command (`new-days-ready.md`, launcher `tools/p42/tk1125/new-days/`), rehearsed on the seen days: 1 000.70 $ to the cent, 815 s.** Not ready for February - July: the vendor's books before mid-September 2026 have no snapshots, 44 dead contracts are not in the engine's list, the disk does not hold the books. Opens nothing; closed until the owner's word.»

Texts of `new-days-ready.md`:
- «0 of 96 277 (measured)»: add «in the store; 3 190 of them are of 44 dead contracts the engine's list does not know».
- «about 1 h»: «not counted: the books of February - July need a warm replay, not built».
- «`/box`, not tried with the book readers»: «`/box` makes no links, the overlay fails there».
- «the lock ... the owner's words and the same two dates»: by the exact line `OPEN <from> <to>`.
- Holes: 9 the bands of the charge, 10 books without a snapshot, 11 the month of the last evening, 12 the day before the first day.

## Two ways to land

1. This branch as «rehearsed on the seen days», with the lock, the stops, the page's texts and the card line repaired; `lock.sh` refuses stretch (a) until the warm book is built. It changes no number.
2. With the list and the warm book too; then the seen days are run once more by the warm way.

The first is enough now: he has not asked for the look. The second goes before any question to him about it.

## Not checked

The full rehearsal was not run again. The warm book was not built, so its $ is not counted. Whether the 44 new names move the gate is not counted. Snapshots of February - July were not looked for in the files themselves (closed); the finding rests on TK-930's probe of one coin, which has 14 days between July 2025 and August 2026.
