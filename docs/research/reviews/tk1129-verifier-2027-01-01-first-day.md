# TK-1129, verifier: 31 December, the dry run beside the backtest (`t3/tk1129-first-day` over `5a6bccc7d`)

**RETURN `t3/tk1129-first-day` @ `3481010ee1a93b7b723c53fd41b71c7985cf7c38`, for the text of `day-2026-12-31.md` only (§ 3, § 4; the words to put in are in § 7).** The sends, the causes and the three changes of code hold. Two statements on the page are wrong and one is half the cause: its «backtest» money is our replay, not the stored engine; its list of the five exits names three that are explained and «two MAGMA» where there are four. GC 53122185978 and Quality 53122186034 are green on this SHA.

- **Scope vs owner words:** «Если готов писать бота то начинай» · «раз мы делаем супер бота то давай выжимать максимум»: one page of one day and three small changes, nothing beyond them.
- **Speed first:** my warm tree; the loaded day read where it lies; the second engine, today's program and the replay side by side on cores 0-2. Slow: the eight real days of § 5, about 60 s of processor a day, on cores that other jobs share.

Measured on srv unless marked «read» or «reckoned». No key, no request to the exchange, `tk1129-dry` only read. Probes: srv `/root/tk1129-verify-day1`. The sends and the money rest on Rust (my second engine `sfv`, a probe over the branch's own program); small Python scripts only joined tables and re-did the sums of four exits.

**Not run:** the binary of 271e21b79 itself. It refuses 31.12 as a closed day and I left that guard alone. «Today's program» below is the tree of `3481010ee`; its `bot/src` differs from 271e21b79 by one `pub`, `core.rs` and `trades.rs` of `bot/live` by a few added lines.

## 1. The sends: 14 is right, the grid is the same
| count | result |
|---|---|
| `send` lines in the raw record | 14 (13 with a row; `6cbce343b` wrote no rows, so KOMA has none) |
| bounces of the record found by my second engine: coin, side, ms, reference, extreme | 46 of 46 |
| row prices equal to mine | 13 of 13 |
| version 4 sends by my engine in the listened hours | 17: the page's 14 + its 3 |
| sends of the program with no twin; sends the page missed | 0; 0 |
| today's program over the stored tape | 17 of 17 sends; 33 of 33 rows of the record equal, exits included |

- All three builds judge by grid 0 (bar offset 125 ms). The stored table has the same 17 sends on all four grids.
- What the program heard against the exchange's archive, in the windows of the sends: coins 1.0000 (0.9999 - 1.0004 by coin), 32 626 of 32 632 sums by price and side equal.

## 2. The three not sent: the causes are true
- **MAGMA 19:37:51 and 19:49:17:** old build's silences. The repair `1e6c678d2` is in `f3b11dabf`, not in `6cbce343b`. The page's arithmetic covers only the second: the first goes back to 19:21:18, where the census has six silences in the minute.
- **DRIFT 20:55:59:** 1 040 s of warm-up after the 20:49:32 start. By design: today's build refuses it too after the same restart.
- **Would today's build send them?** Yes, all three, with no restart and no silence before them (17 of 17 above). With real orders it keeps the rule of 1 s of silence. By the log's «would have been silent» that rule would have fired once on 31.12 (21:20) and ten times on 1.01 (03:12 eight, 03:13, 09:49), each time with a new warm-up.
- **The hole hid nothing:** both connections were lost 21:20:52 - 21:21:05 (697 coins, 83 505 ids), the warm-up after it ends at 21:38:04 - 05. Neither backtest nor my engine has a version 4 send between 21:15:04 and 21:39:06. It was close: the next send came 61 s after.
- By the census about a third of the coin-time of these hours was closed by warm-up or the hole (the old builds' own clocks).

## 3. The money: +18.50 is our replay, the stored engine says +15.94
$ at the full size, 8 common fills, gross / with commission (taker on every exit, both sides the same way):

| lot | program | replay, no book | replay with the book (the page) | stored engine |
|---|---|---|---|---|
| C98 | -4.94 / -5.13 | -4.94 / -5.13 | -4.95 / -5.13 | -4.74 / -4.92 |
| COOKIE | -0.33 / -0.46 | -0.33 / -0.46 | -0.43 / -0.55 | -0.64 / -0.77 |
| SUN | 15.70 / 15.57 | 15.70 / 15.57 | 15.68 / 15.55 | 15.68 / 15.55 |
| SONIC | -4.66 / -4.83 | -4.66 / -4.83 | -4.66 / -4.83 | -4.75 / -4.92 |
| ANIME | 1.53 / 1.40 | 1.40 / 1.28 | 0.08 / -0.05 | 1.51 / 1.38 |
| SKL | 15.13 / 14.99 | 15.13 / 14.99 | 15.00 / 14.86 | 15.00 / 14.86 |
| ASR | -3.01 / -3.20 | -3.01 / -3.20 | -4.74 / -4.92 | -4.74 / -4.92 |
| MAGMA 22:17 | 1.46 / 1.27 | 2.56 / 2.38 | 2.51 / 2.32 | -1.38 / -1.57 |
| **sum of 8** | **20.87 / 19.62** | 21.85 / 20.60 | **18.50 / 17.25** | **15.94 / 14.69** |

- **Fault 1.** The page writes «backtest» for our replay. Every stored $ of TK-1125 is the engine's. Against it the program shows **+4.93 $** with commission on eight lots, not +2.37 $ gross; most of the extra is MAGMA 22:17 (2.84 $).
- The page's +19.74 $ with commission is right: the program charges maker on its resting limits. The same way the replay gives about 17.38 $ (reckoned). Compare the engine with commission only: some of its stored gross prices carry about 0.02 % of fee.
- The three not sent: +32.85 $ gross confirmed, +32.41 $ with commission.
- **Yes, no book flatters:** 3.35 $ gross of the 20.87 (ASR 1.73, ANIME 1.32, SKL 0.13, COOKIE 0.10, the rest within 0.1).
- **Fault 2, a second cause the page does not name, -0.98 $ in sum:** SONIC, ANIME and MAGMA 22:17 leave at another ms or in other pieces than our replay even without a book. The dry driver hears a print 4 ms after its stamp, on one clock with the answers; the replay hears it at its stamp and the answer 4 ms later. ANIME: sold at ..011 by the program, ..014 by the replay, ..015 by the engine.
- Eight lots of one evening: this says how the simulators differ, not what the robot earns.

## 4. The five exits: the page names the wrong ones
**Fault 3.** In the tool's own output (`day31-cmp/replay-engine.txt`) ANIME 21:48, COOKIE 21:43 and MAGMA 22:17 are **named (9)**. The five unexplained rows are four MAGMA lots, none in the listened hours:

| lot | cause | who is right | $ |
|---|---|---|---|
| 04:55:11 and 14:28:25, shorts | whole coins (62, 67) against unrounded (62.72, 67.88) in the walk of the book; reproduced to 8 decimals | the replay: coins are whole | 0.0004 |
| 16:54:11, long | the replay caps the walk by the last sell print of the book's own ms (`tape.rs:392-415`); the engine only by a print newer than the book (`walk.rs:1074-1086`); both prices reproduced to 8 decimals | the engine, by spec 11.4 «if it is newer than the book» | 0.41 |
| 15:04:26, long, two rows | a stop's sale in pieces, difference (12): the tool misses it, as the engine's one row is at ..309 and the pieces are at ..308 (56 coins) and ..316 (28, at market), one of them after the engine's ms (`rows.rs:688`) | a known difference, not a new one | 2.47 |

- **Difference (9)** (ANIME, COOKIE, MAGMA 22:17): the engine sells no earlier than fill + 8 ms (spec 9.4), the robot arms by its own print (16A.11). Each is right for its own purpose.
- **Earlier days do not move:** my second engine equals the stored engine on 11 of 11 lots of these hours in price, ms of the exit and $. The fault of 16:54:11 is in our replay, so it touches only the replay column of `replay.md`, not a stored $.

## 5. The three changes of the comparison: they do what they say
| check | result |
|---|---|
| file AND program by a tenth of the tick, 28.12, 515 coins | **1 838 of 1 838 caught** (0 before) |
| program by ten ticks; by a tenth with the right file | 1 865 of 1 865; 1 838 of 1 838 |
| right program, with the file and without | 0 of 2 060 flagged |
| coins that left the exchange, last day | 0 of 14 read as a change (11 before), 0 stops |
| days of a tick change, 4.12 and 23.12, made sends of the changed coins | line by line as on master: right prices flagged 14 of 160 on each, three coins a day, all inside two minutes of the change |
| eight real days with the exchange's own list | 0 unexplained on all eight (26, 27, 28, 29.12; 12, 16.12; 23.12; 4.12); named 0, 0, 0, 0; 0, 13; 8; 8. On 16.12 it was 14: PNUT, which left that day, is no longer a «change» |
| files 2, 5 and 10 times too coarse, 28.12 | 515 of 515 coins unexplained each |

- **A finer file in real data, and the grid is right:** my file of 4.12 (the list of 9.12 with the known changes taken back) gives BULLAUSDT 0.000001, the day's grid 0.00001. By its prints the finer tick came only on 9.12 (off the old grid 0.09 % on 4.12, at most 0.94 % on 5 - 8.12, 79 % on 9.12, 91.6 % on 10.12). So the file was wrong, and the new rule holds the price to the true tick.
- Still open, as on master: with **no** tick file a price a tenth of the tick off passes in 794 of 1 838. 31.12 has no file, but its 13 prices equal ours exactly, so nothing passed here.

## 6. Does the day count for the 100 sends? No: 0 of 14
- `launch.md` § 5 (a) asks for «the first 100 sends, none unexplained» and stops at «any send unexplained». It says nothing of minutes or part days.
- The card starts the count at build 271e21b79, 1.01 02:26:13: «the earlier 14 sends are before it». The page agrees.
- Without that rule the day would not pass as it is: from 19:19 three of 17 sends were missed (18 %, `replay.md` allows 10 % not listened). From 20:49:32 it is 1 of 14 (7 %), 13 sends, no send unexplained.
- The tool's «STEP (a) STOPS» for that start comes from seven refusals, not sends; `launch.md` stops only at a send.

## 7. What to change (text only)
1. «backtest» in the table of fills and in the card = «our replay (with the book)»; add the engine: **+15.94 $ gross, +14.69 $ with commission**, beside the program's +20.87 / +19.62 (taker on every exit).
2. After the line on `Sim<NoBook>`: «3.35 $ of it; three lots (SONIC, ANIME, MAGMA 22:17) also leave at another ms, as the dry driver hears prints 4 ms after their stamp: -0.98 $».
3. The last section: the five rows are MAGMA 04:55:11, 14:28:25, 15:04:26 (two rows), 16:54:11; the causes are in § 4.
4. Small: cause 1 covers 19:49:17 only, add 19:21:18 (six silences in that minute) for 19:37:51.

Worth a later branch, not this one: `Books::sale` by spec 11.4; `exit_pieces` to know a piece after the engine's ms.

Also true: 2 610 $ filled of 2 610; 280 minutes, 3 starts; on 1.01 three `oldstep` flags, and 510 of 510 steps equal in the lists of 30.12 and 31.12.

Not checked: the live form with real orders; the census of the old builds by another source; why the engine's row of 15:04:26 is stamped ..309.

# Second reading: `93c5ae5ff510912addb6964d9a3531d5f3b135f5` over `5a6bccc7d`

**LAND `t3/tk1129-first-day` @ `93c5ae5ff510912addb6964d9a3531d5f3b135f5`, on condition that GC 53126723644 and Quality 53126723670 end green on this SHA** (both queued when I read them; the coordinator looks before landing). A reading, no run.

- **Scope vs owner words:** «Если готов писать бота то начинай» · «Делаем. Как на ключ денег закину сообщу.»: the four changes of § 7, the machine's card and the decision, nothing beyond them.
- **Speed first:** n/a - a reading, nothing ran.

1. **The page is as the record.** All eight figures of the engine's column, the sums +20.87 / +18.50 / +15.94 and with commission +19.62 / +17.25 / +14.69 (+19.74 by the program's own rows), 3.35 $ and -0.98 $, 19:21:18, the five rows with their causes, sides and $. The line kept from before, +32.85 $ for the three not sent, is the same in the engine. The card's line gives the same numbers in the right order.
2. **The code:** against `origin/master` (inside this head) `bot/` differs in `grid.rs`, `live.rs` and `live/tests.rs` of `bot/replay` only, and they are byte for byte those of `3481010ee`. Nothing in `src/`, `tools/`, `.claude/` or the manifests.
3. **`В-408.md`:** both sentences of his are verbatim, held against the thread's own messages (10:11:09 and 10:12:01 UTC), and so are the two quotes of the question he answered; «Our reading» is marked «ours, not his». **`tokyo.md`:** no secret: an address, user names, a profile's name and the path of the private key, not its text. `kb.py check` on this head: no broken link of its own.

**To know before landing:** GitHub shows this repository as PUBLIC, and the branch is pushed already. So `tokyo.md` tells anyone the address of the machine that will hold the key, its user names, where the private key lies and that the road in is srv. No secret, and the address of srv is public the same way, but srv is now the one door to the money. Whether the repository stays open is the owner's to say.

Small, for the next commit, none holds the landing:
- The card still waits for «100 $ on the account's futures wallet»; he wrote «деньги на тестовый ключ перевел» at 10:30 UTC. Only the key is open.
- The card's «Next» 2 still counts 100 sends and 5 still asks «whether (a) may be one day»; В-408 answers both. `launch.md` § 5 (a) says 100 as well: one line there with В-408.
