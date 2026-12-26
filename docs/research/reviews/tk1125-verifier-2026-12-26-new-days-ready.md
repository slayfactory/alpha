# TK-1125 verifier: the honest look as one command (`t3/tk1125-new-days-ready` @ d1752e83fe8ecffd1a519bade757b4ca9ee72984) - RETURN

(Second reading, @ e60e18031: RETURN. Third reading, @ 9b3fe7741: at the end, LAND.)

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

# Second reading @ e60e18031d2abd7a619dca2c649da9642fbdb608 - RETURN

**The lock, the stops, the order, the disk and the seen numbers are right. Two things still fail on February - July and on no seen day: the launcher dies at its first step there, and a warm book keeps price levels that no longer exist after a break of the feed.** Both have a short fix, tried here.

Scope vs owner words: February - July stay closed («пока не надо делать форвард на другие месяцы»). Of those months I read file names and, by the coordinator's leave, the row kinds and message numbers of 166 book files; the columns of price and size were not opened (`second/ks.rs`).
Speed first: the warm run is 23 min on the seen days, about 1 h for 181 days (model); my own checks took 37 s, 67 s and about 2 min. No lever missing.

## What must be repaired

**1. `coverage.sh` stops on February - July (finding B is not closed).** I ran it as it stands, names only: 573 names, 96 277 contract-days, 44 names not in the listing table, then exit 141, before a single row was added (`second/coverage-febjul.txt`). Cause: `grep ... | head -1` under `pipefail`; `head` closes the pipe, `grep` dies of it. The old line dies on 43 of the 44 names. On the seen days the list of new names is empty, so the rehearsal never came there. It stops loudly and before any price, so no day is lost, but the page says «Ready».

Ready: in that line `head -1` -> `sed -n 1p`. Tried: 44 of 44 names get a day (`second/first.sh`). The step is then run once on 2026-02-01 2026-07-31, names only, and its tail put on the page.

**2. After a break of the change stream the warm book is crossed.** A level deleted while the vendor was not listening is never deleted in our book. AGTUSDT, 17 October: bid 0.0886, «ask» 0.0605, for 40 minutes; the $ within 2 % read 4 950 in place of 315 350.

- Of the 25 seen moments where usual and warm books differ, 10 are crossed; in 8 of them the $ on one side fall to 0.02 - 0.5 of the true ones.
- **The whole move of word 2, +0.545 -> +0.575 R, is two such AGT blows (8 lots).** Put right, the warm way gives +0.544 (`second/word2.txt`).
- Money is guarded: the walk pays no better than the last print, so such a lot only loses its slippage. Word 1 is safe: +1.32 $.
- The Tardis check could not show it: none of the crossed moments is in 1 - 10 November.
- On February - July breaks are about twice as frequent: 16 of 166 files against 8 of 168; 8 of 28 in March; an hour and the one before it, 14 of 83 pairs against 8 of 84 (chance of that by luck 6 of 100).

Ready, in `warm.rs`, where a window's book is written (`State::book`): while the best bid stands at or over the best ask, drop the one of the two changed longer ago (both, if in the same message). Tried by my own code on the 25 moments: 10 of 10 crossed books come within about 10 % of the full book on both sides, 7 of them to the dollar, the other 15 are untouched (`second/wb.rs`, `wb.txt`). Then the warm seen run once more, and beside its numbers: windows with a break in the warm-up, windows uncrossed. The first build's count of breaks is not stored: `warm.tsv` on the page is of a second build and is all zeros.

**3. A line of the frozen page is not in the code.** § 2a: «the evening of the last day after 20:00 UTC is counted to the last month, not to one of its own». `month_of` is unchanged, so lots of 31 July after 20:00 UTC make a seventh month, 2026-08, and «months above zero» is out of 7. Ready: `month_of(x.lot.t_out.min(end))`, `end` = the last ms of the last day less 4 hours; or strike the line.

## Smaller, same pass

- `WARM_MIN` left in the environment is passed to a new range too: another warm-up than the frozen 90, without a word. In `srv.sh`, branch `SEEN=0`: `WARM_MIN=90`.
- If the read stage dies after the words (a full disk in the mended walk), `run.sh` leaves without fetching or pushing them, and a second start is refused as «read once»: the rows of § 4 then need hand work. Ready: two stages, `words` (read once, fetched and pushed at once) and `rows` (may be repeated).
- Frozen page, «hold changes only»: from April on 8 of 166 files hold snapshot rows after a break. Add: «the few snapshot rows after a break are left out too».
- Frozen page, 31 January: add «and the book changes of its last 90 minutes, for blows early on 1 February».
- В-380 is on `t3/tk1125-week-dec25`; land that branch first, or the page points at a card that is not there.

## The points of the task

| | answer |
|---|---|
| A bars | met: word 1 1.32 $ apart (bar 20), words 2 / 3 0.030 / 0.002 R (0.05), 0.15 of 100 lots change side, fine step 0.49 (5). Word 2, the sum of $ and the lots that change side counted again from both `lots.tsv`: the same |
| A the stream of February - July | same 13 columns, only `update` rows but for the 8 files above, every hour joins the next (83 of 83 pairs), no row without a time or a previous id, no message back in time; 166 of 166 files there (one more pair, a coin with a Chinese name, was not asked). Fewer messages on hot days, 50 000 an hour against 74 000. Different: the breaks, point 2 |
| B | the list and the 99 % against the days read are right by the code; the step before them dies, point 1 |
| C the lock | closed: 14 cases of `lock_test.sh`, my old attempts, `srv.sh` alone, `read` before the push, a second read, another range: all refused; the reader asks for `--opened`. `BOOK=usual` cannot reach a new range |
| D `/box` | not needed by the warm way; the links are only for the gate's usual books in `/dev/shm`. With `SCRATCH=/box` the gate stops loudly |
| E NaN | stops in every share; a missing or empty `counts.tsv` stops both sides; no `seen-outside.txt` stops before the gate |
| F stretch (b), struck rows | § 2, § 3, § 5, § 6, § 7 are the same byte for byte. Two rows of § 4 are struck for (a) with the date and the reason, before any new day; the reasons are missing data, not a result. (b) from 26 December agrees with В-380 |
| G room | the warm run keeps 194 MB for 79 days, so about 0.45 GB for 181 (model); an engine pass writes 8 MB a grid (measured, 67 s), raw hours touch no disk. The launcher asks 3 GB free on `/` at the start and before each grid and stops itself; 4.5 GB are free. The gate's usual books need 3 GB in `/dev/shm` when its scratch was emptied, as now (4.2 free) |
| G time | 1 376 s for 79 days; about 1 h with the gate (model) |

GC and Quality are green on the head, merge with master fa1b7aa31 is clean, `kb.py check` 0 errors, English. The card's «Ready for February - July» stands after points 1 and 2.

## Not checked

The frozen engine on the 44 names (it would read closed prices); by its code a new name takes the next free number. The seen run with the fix of point 2 inside the launcher: my number replaces only the mark of those 8 lots. Three coins with Chinese names are not among my 25 moments.

# Third reading @ 9b3fe7741580a17b8bf2e713df3847d7fd6b7fbf - LAND

**All I returned is repaired, and nothing in § 2 or § 3 moved.** I ran the launcher's way for new days from its first step to its last on 19 - 25 December, days that В-380 opened: 208 s, exit 0, the counts pushed before the words, 12.71 $ on 2 trades, the number of `week-dec25.md`.

Scope vs owner words: February - July stay closed («пока не надо делать форвард на другие месяцы»); nothing of them was read here, not even names. 19 - 25 December are open by «по вчера догрузи сделки глянем статку».
Speed first: 208 s for 7 days, of it the list of names 64 s; for 181 days about 1 h with the gate (model). No lever missing.

## If he says yes today, does one command run to its end?

**Yes, by all I can test without opening the days: one command, about 1 h (model). It surely gives word 1. Words 2 and 3 are words only while the one before is above zero and each kind has 100 lots a grid; else they come as rows.**

Two things must be there first:
1. `new-days-open.md` on origin/master with the line `OPEN 2026-02-01 2026-07-31`. Write the reader's hash into it: `alpha-wickentry.b48be59a`, sha256 `493146eca16e467727087a172b4774bb0de5c97a7d08efcad558866fe0b8fb5d`. The launcher checks the frozen engine and walk by hash, the reader only for being there.
2. 3 GB free in `/dev/shm` for the gate's usual books and 3 GB on `/`. Now 4.2 and 4.4.

What can still stop it, each with its reason on the screen and before any $:

| | how likely |
|---|---|
| one of the 44 dead names is not read by the engine, or under 99 % of the days are | cannot be known without opening the days; the engine takes a new name on seen days (the executor's copy of AGTUSDT) |
| over 15 % of the lots without a book for the exit | seen days 1 %, the week 2.7 %; the vendor had 166 of 166 hours asked by structure, 14 of 15 by name |
| raw blows against the engine's over 1 % apart | seen 0.06 %, the week 0.56 % (one blow of 177) |
| the gate, the outside share | not expected |
| the vendor refuses an hour three times, the link drops, memory | start again, built books are kept; the engine needs 11 GB of the 20 allowed (model: 3.85 GB for 18 days, 6.57 for 79) |

After the words are read only the rows of § 4 can die: the words are then pushed all the same.

## The points

| | answer |
|---|---|
| B, the names | `sed -n` in place of `head`; the executor's run on February - July: 573 names, 44 added. No script of the launcher pipes into `head` or `grep -q` any more. `engine-lock.sh`, sourced by it, has `sort \| head -1` on a handful of file names: too short to break |
| the stop on a made-up name | forced through the whole launcher: `ZZZFAKEUSDT` with one day of 3 606, share 0.99972: STOP before the engine pass, exit 1, no lot made (`third/run-made-up-name.txt`). The share alone: 0.9 % of days lost passes, 1.1 % stops, an empty list stops (`share.txt`) |
| A, the mended book | page, code and test say the same: the older of the two crossing levels goes, both at a tie. Counted again from `lots.tsv` and `broken.tsv`: 33 of 413 fine lots on a break, 4.62 % of all; no fine lot changes side; word 2 +0.5453 |
| is the rule for those lots fair | yes: it is on the frozen page before any new day, it was read on the seen days beside the usual book, it keeps every lot, their number is pushed before $ and a row sets them apart. It leans nowhere: their R less the rest -0.19 [-0.65 .. 0.38] |
| the month line | in the code: the last ms of the last day less 4 hours |
| `WARM_MIN`, a dying row, the snapshot rows, 31 January | repaired. A row made to die after the words: the words were committed and pushed, exit 1; a second start is refused on the PC and on srv (`run-row-dies.txt`). A start beside a running one is refused by the unit's name |
| an hour the vendor lacks | tried: one built hour taken away, its lots are counted as lots without a book (2.7 -> 5.5 % in the week), the run goes on |
| § 2, § 3, § 5, § 6, § 7 | the same byte for byte; § 1 and § 4 too since the second reading |
| the merge of master | touched no file of the new days; the card alone was changed on both sides and keeps both lines. В-380 is there |
| CI, merge | GC and Quality green on the head; clean with master 601ded2bb; `kb.py check` 0 errors |
| room | the week wrote 8.8 MB, 79 days 194 MB; about 0.45 GB for 181 (model) |

## May be added, blocks nothing

- § 2a says «lots on a warm-up with a break 4.6 %»: that is every step; on the fine step, which carries the words, 8.0 % (33 of 413). By the sampled files about twice that on February - July (a guess).
- § 2a, the same place: without the lots on a break word 2 is +0.57 R on the seen days (mine), so they do not carry it.

## Not checked

The gate on the seen days was not run again by me through the final scripts: in my run its stored tables stood in its place. The 44 names in the engine, and the memory for 181 days, are not known before the look.
