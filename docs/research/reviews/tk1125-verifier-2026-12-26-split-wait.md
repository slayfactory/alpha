# TK-1125, verifier: H-588 (three to five limits) and H-589 (wait instead of skip)

Head 7f74103a6a9d5db219aaaaf4ad6d5b848988df5b, branch `t3/tk1125-split-entry`. Pages `kb/task/TK-1125/split-entry.md`, `wait-return.md`, card `В-379`. GC and Quality are a success on this SHA. No day after 18 Dec read; 24 Dec not opened.

**RETURN: texts and one merge. Every number of both pages is reproduced exactly, and both fine-step conclusions stand. No rerun is needed.**
1. **The coarse-step lead is written on money one deposit cannot make.** With one 500 $ deposit live's coarse step is 66 $, not 618; W is 368 $, not 925. The difference stays: +302 $ [+44 .. +559]; sent only at a print +243 [-79 .. +564].
2. **Most of the +307 is not the mark's.** The same hold with no mark (bounce stood 4 ms, sent at the new extreme) makes +192 of it; with the deposit +120 of 302.
3. **The head still holds the H-587 page and `speed.rs` I returned at ff01b4d38.** The mended f89221bb6 is not in it and not on master.

- Scope vs owner words: «не одной лимиткой входить тремя пятью» - answered, three and five limits, no more; «не входили с лимитками там, где палка ещё летит» - answered as a wait on both steps; «с ебаным шагом цены монеты» - fine and coarse apart. No unasked runs.
- Speed first: no engine turn; own replay of 13 221 orders with all rows below 18 s on 4 threads.

## How
Own Rust reader `kb/task/TK-1125/split-wait-verify/se_v.rs`, output `se.txt`: tick store, the stored orders, own fill, stop, exit, deposit. $ are a grid (four grids / 4), bands 95 % by coin-days; «by days» = whole days drawn. All figures measured on seen days 1 Oct - 18 Dec unless labelled. The 200 random draws R were not redone.

## Item 1. H-588, fine step: confirmed
- **Frozen before the outcome: yes.** 55740abb4 was on GitHub at 02:23:41 UTC, the result commit is 02:36:23; the frozen text did not change after.
- Gate 404.8 lots, 911 $. C3 867 (-44 [-148 .. +60]), A3 736 (-175 [-324 .. -26]), B3 615 (-296 [-485 .. -106]), A5 698, B5 582: all equal the page.
- **Judged fairly: yes.** Places inside the stop, one stop price, 5 $ with fees if every part fills and stops, at most 500 $. Per $ of planned loss the ladder is no worse (A3 0.458, C3 0.483, live 0.450). It earns less because less money stands on the blows that turn at once: A3 loses 391 $ there and gains 216 $ on those that go on.

Own table, **looked at after** (fine step, $ a grid less live's 911):

| form | at every send | only at low-mark sends |
|---|---|---|
| 3 parts, 50 / 25 / 25 | -98 [-200 .. +4] | -19 |
| 3 parts, 60 / 20 / 20 | -73 [-150 .. +3] | -14 [-68 .. +40] |
| 3 parts, 80 / 10 / 10 | -33 [-67 .. +1] | -6 |
| 3 parts within a third of the stop | -68 [-178 .. +42] | -3 [-74 .. +68] |
| 5 parts within a third of the stop | -111 [-244 .. +22] | -28 |
| 2 parts, 0 and a half of the stop | -72 [-196 .. +52] | -6 |
| 3 parts, 20 / 30 / 50 | -298 [-503 .. -93] | -87 |

None is above live; the more a form looks like one limit, the nearer it comes. The direction does not change.

## Item 2. H-589, fine step: confirmed
- **Frozen before the outcome: yes.** 482068fd0 was on GitHub at 02:46:20 UTC, before the module (02:49:03) and the reading.
- W 720 $ on 325.8 lots, -191 [-437 .. +55]. Further extreme: 103 lots, -201 → +119 $ (+320). Lost fills: 77 lots 465 $ + 4 lots 38 $ = -503.
- **The stop at the new send is recomputed as written.** The 1-s move equals the stored one in all but 11 sends a grid. With the old stop W is 731 $, so nothing hangs on it.
- **The mark adds nothing here.** The hold without it gives 734 $; W less it is -15 [-150 .. +121]. So «the wait is worth more than the bare delay» speaks for the new extreme, not for the mark.

## Item 3. H-589, coarse step: the lead, attacked

| coarse step, $ a grid | live | W | W less live | W at a print only, less live |
|---|---|---|---|---|
| no deposit limit (the page) | 618 | 925 | +307 [+40 .. +573] | +248 [-36 .. +533] |
| its own 500 $ deposit | 66 | 368 | +302 [+44 .. +559] | +243 [-79 .. +564] |
| one deposit for both steps, coarse part | 69 | 371 | +302 [+47 .. +556] | +214 [-102 .. +530] |
| the same, both steps together | 937 | 1 041 | +104 [-257 .. +464] | +22 [-385 .. +430] |
| live on the fine step, the row on the coarse, one deposit | 937 | 1 255 | +317 [+61 .. +574] | +232 [-86 .. +549] |

- **Against live on the fine step alone (886 $)** the last row is +368 [-94 .. +830], at a print only +283 [-158 .. +724]. This is the choice for real money, since live does not trade the coarse step; its band crosses zero.
- **The deposit eats the level, not the difference.** It refuses 182 live lots worth +552 $; 143 of them (+465 $) are one day, 4 December. That day does not carry the difference: without it +292 [+45 .. +539], with the deposit +320 [+78 .. +563].
- **The mark against the hold without it:** +115 [-65 .. +295] without a deposit, +182 [+12 .. +353] with it (by days [-15 .. +379]); at a print only +57 [-159 .. +272] and +123 [-143 .. +389].
- **«No draw of 200» overstates the mark.** R is not sent again after a refusal and does not ask for 2 % back. In 476.5 of 1 269.8 low sends the coin-day and grid hold no other kind of send, so R only shuffles waits there.
- **Against the engine.** A plain hold of 16 ms:

| | engine, `long-wait.md` | replay, no deposit | replay, one deposit |
|---|---|---|---|
| fine step | 1 009 → 283 | 911 → 264 | 886 → 245 |
| coarse step | 325 → 135 | 618 → 713 | 69 → 12 |
| every contract | 1 334 → 418 | 1 529 → 977 | 937 → 230 |

  Without a deposit the replay's coarse step goes against the engine; with one it goes the same way. So the coarse rows are to be read only with the deposit.
- **Book depth is not in the replay.** The engine's own coarse lots make 678 $ by the tape with one deposit and about 325 $ walked through the book: about 0.5 $ a lot (model). On W's 620 lots that is about 300 $ (guess), nearly all of its 371 $. The difference may stay while the level is near zero.
- **Parts with the deposit:** long +98, short +166 (short's level only 12 $), October +155, November +137, December +10. At a print only December is -45.
- The coarse step was read beside; the page had predicted W below live there.

## Item 4. Texts
Page numbers agree with the tables and with mine; long / short / all and months are right. `split-entry.md` names what was not checked (deposit, engine, colour exit).

**To mend**
1. Merge the mended H-587 (f89221bb6) into the branch, or land it first.
2. `wait-return.md`, coarse line: add the deposit row (66 → 368 $, +302 [+44 .. +559]; at a print only +243 [-79 .. +564]) and live fine + W coarse on one deposit against live fine alone (+368 [-94 .. +830]).
3. Same place: the hold without the mark makes +192 of +307 (with the deposit +120 of 302); on the fine step it gives 734 $ against W's 720.
4. Same place: depth is not in the replay; the engine's coarse lots are 678 $ by the tape, about 325 $ walked.
5. The task card `kb/task/TK-1125.md` has no line on H-588 or H-589: add both with their page links and «Next».
6. `split-entry.md`, optional: heavier first part or nearer places come nearer to live, none above (looked at after).

## For the engine run (write down before it)
- One 500 $ deposit, walked book, refusals sent again, a held order sent only in a ms with a print.
- Rows: live on the fine step alone; plus W on the coarse step; plus the hold without the mark (4 ms, new extreme); plus live on the coarse step. Network 4 and 8 ms.
- **Judge the level, not only the difference:** what the coarse part adds to live on the fine step, in $ and R, by months; December is the weakest.
- The branch `t3/tk1125-wait-engine` (H-590) exists; I did not read it.

## Development paths
- **Coarse step:** the wait, as the run above.
- **Fine step:** a first part at the tip keeps the 503 $ of early fills, a second at the further extreme reaches for the +320 $. Not counted; it needs its own frozen page.
