# TK-1129, verifier: one guard, the saved tick, commissions, two tapes (`t3/tk1129-guard-tick` over `cc683640d`)

**RETURN `t3/tk1129-guard-tick` @ `d477fa8ce897ded5ff35c85308cd1f9e2881f3c9`, for one thing: the new check of the saved tick calls a right file wrong on every day tried, and one such line prints «STEP (a) STOPS».** The guard, `away.rs` and the tapes are right and may land as they are. GC 53097409228 and Quality 53097409242 are green on this SHA. Measured on srv unless marked «read». No key of a real account, no request to the exchange, `tk1129-dry` untouched. Probes: srv `/root/tk1129-verify-gt`.

- **Scope vs owner words:** «Если готов писать бота то начинай» · «раз мы делаем супер бота то давай выжимать максимум»: the open points of my last record, nothing beyond them (§ 5).
- **Speed first:** my warm tree, three programs in 112 s with 2 jobs; the borders read from the environment, so one build for nine moved borders; two lanes. Slow: the made records, 416 s (seven passes of the store a day on a quarter of a core).

## 1. The fault: false «wrong» (`bot/replay/src/live.rs:720-733`, `tape.rs:216`)
One print off the saved tick's grid makes the file «coarser than the exchange's prints», unexplained. Prints off the tick are ordinary:

| day | the file | false lines |
|---|---|---|
| 28.12 | the exchange's own list, saved on srv 25.12 | **3**: BRUSDT 19 prints of 18 179, QUSDT 5 of 31 740, 币安人生USDT 327 of 27 696 |
| 26.12, 27.12 | the same | 3 and 3, the same coins |
| 29.12 | the same | 2 |
| 4.12, the exchange changed ticks at 06:0x | as the program writes it, once at the day's start (here the grid of 3.12) | **15** coins: 8 changed, 7 with strays |

- **Strays:** 0.02 - 1.2 % of a coin's prints, all day long. The executor's pass over 30.12 could not see them: its file had a tick of 1e-8 for every coin but one.
- **Changes inside the day:** batches of 3 - 13 coins on 22.10, 11.11, 18.11, 4.12, 9.12, 16.12, 23.12 (52 in all), at 06:00 - 06:36 UTC, five of the seven on a Wednesday. The live program follows (`relist`), the file does not (`slow.rs:320`: it exists = return), so a right order after the change would be «not by the exchange's tick of that day» (read; the 8 coins of 4.12 had no send that day).
- It leans to the safe side and costs no money, but the count of 100 sends stops on the first day of any build that writes the file. Today's 271e21b79 writes none.
- **Repair:** judge by the share. On 28.12 and 27.12 the day's grid is the exchange's tick in 512 of 515 coins, strays are 1.2 % at most, a file 2 x too coarse puts far more off. So: under, say, 5 % off = a printed remark; clean up to an hour and mostly off after it = «changed by the exchange at HH:MM», named, and sends after it are held to the new grid; else unexplained. The same 512 of 515 would show a file that is too FINE, which passes now (0 lines on both days).

**Beside it, as on master and rare: a day with no file can give a false red too (read).** The rows name the 80 % step, so `by_tick` (`live.rs:706`) is never true for the joined program: a right price by a tick the exchange changed that morning is «the order's price differs». It needs a send of such a coin after the change: none on 4.12 or 28.12. This is the count that runs now. The repair above serves it: with no file take the day's grid.

## 2. The rest of the comparison
- **Both ways of my last record are seen.** A program that rounds by our 80 % step while the file holds another tick: 4 of 4 such prices on 4.12 (BTWUSDT, the file made ten times finer; on 28.12 step and tick agree for all 26). By ten ticks: 22 of 22 and 39 of 39; by a tenth: 24 of 24 and 35 of 35. File and program wrong together, 2, 5, 10 x too coarse: every coin with prints (515, 522).
- **Real record, 31.12 and 1.01:** 13 of 13 and 3 of 3 sends are priced by the exchange's own tick; no false line about a price. The store has no 31.12 yet, so its prints were not held.
- Few prints: no coin had under 1 000 a day; a grid coarser than the tick makes no line (read).
- **Step and tick:** in the program each is where it belongs: the order by `tickSize` (`main_loop.rs:802`), the list by the 80 % step. In the comparison only the branch with no file still mixes them (above).
- **The changed assertion is right.** 2.001 is a multiple of 0.0015 as well, so the price is not wrong by that file; the old line tested the row's step. Nothing is hidden.
- No file: said in the day's text, in its line of the total and in the count of days.

## 3. The guard
| real processes, load 8 - 11 | this head | fdd93a231 |
|---|---|---|
| kill -9 and start in one instant | **200 of 200** live, at most 83 ms | 156 of 200 |
| TERM and start | 100 of 100 | 81 of 100 |
| two at once: exactly one lives | **200 of 200** | 72 of 200, both live in 128 |
| two with no files yet / kill -9 and three / six at once | 100 of 100 / 100 of 100 / 40 of 40 | - |

- Every loser says why and ends with code 1 after 1.0 s; as a unit: `Result=exit-code`, status 1.
- Refused as it should: beside one that stands still (SIGSTOP), the same mark with another socket, the same socket with another mark, the mark or the lock file removed or replaced, the socket file removed. A stale lock file, with text too: up in 5 ms. A twin without a key does not hinder the right one.
- No lock to be had (ENOLCK, ENOSYS, EOPNOTSUPP), no inode, read only: code 1 and the system's words. A full disk: it lives.
- **Two still live, both by hand:** lock AND socket file removed under a living one; another user's guard with its own mark in a directory open to all (as on master).
- **None lives and the guard says nothing:** it is killed or its terminal closes (SIGHUP). The bot says it (`Fenced`) and sends no entry (read). No silent case at a start was found.
- Small: after root's guard another user's does not start, «Permission denied (os error 13)» with no file named: the lock file is root's. One user for both, and the path in the words.

## 4. `away.rs`, 13 hand-made histories of a 20 $ lot
- **Exact to 0.000001 $ in 8:** three fills of one order, a short in two orders, BNB, USDT and BNB mixed, half sold by the guard, another coin's commission, a rebate, no asset named. The entry's share comes from the state file, so a lot older than 7 days has it too.
- A take in BNB is counted 0.0044 $ too dear (the taker's rate: the safe side). Coins the state never knew: their entry's 0.0014 $ is missing.
- Not touched here, as on master: a lot opened AND sold unheard, a sale outside the exchange's answer, or half of it, is counted as 0, 0 and half with **no word** (1.01, 1.00, 0.50 $ of a lot). One line «N coins gone, no sale found» would do.

## 5. The tapes and the diff
- **The brake:** green as written; red in 7 of 8 borders moved by one step (0.01 % of the deposit) and with «over» for «on». **Green with the quarter's mark one step lower (34.95 $):** the walk jumps from 9.99 to 35.00 (`join.rs:966`), and so does the core's own test. Repair: -25.00 (half), then -0.01 (quarter).
- **The full disk:** no disk is filled, the write goes to `/dev/full`. On a real disk of 64 KB filled to the last byte it is the same: lot closed, alarm, entry held, the old state file whole.
- **The fault is true:** with room again 3 of 3 signals were held, 0 sent; `real.rs:338-352` waits for the next change. The ignored tape is red.
- **Beyond the brief:** nothing in the code. Two merges bring my earlier records, a log and a text of tapes.

Not checked: a send after a change inside the day; the exchange's answers; a tick file written by a running program; the repair of `real.rs` tried by the executor; the whole count run to its printed stop (the column and the line are read, the executor's test holds the column).

# Second reading: `736223e90f00607acc9a893e67f43bc16d3a75c1` over `065f22f7a`

**LAND `t3/tk1129-guard-tick` @ `736223e90f00607acc9a893e67f43bc16d3a75c1`.** The fault is gone: 0 false stops on eight real days and on the last day of 14 coins that left the exchange. What is left is words and rare cases, all on the safe side but the finer file (2). GC 53107593902 and Quality 53107593905 are green on this SHA. Everything here ran on the branch merged with master.

- **Scope vs owner words:** «раз мы делаем супер бота то давай выжимать максимум»: the one fault of the first reading and two small lines, no more.
- **Speed first:** the first three builds in 145 s, days beside tapes in two lanes. Slow: eight days one after another, 694 s; my first made-sends pass was too fine and was cut from twelve hours of the day to two.

## 1. False lines and changes
| day | the file | unexplained | named | remarks |
|---|---|---|---|---|
| 26, 27, 28, 29.12 | the exchange's list of 25.12 | 0, 0, 0, 0 | 0 | 3, 3, 3, 2 |
| 12.12, 16.12 | its list of 9.12 | 0, 0 | 0, 14 | 5, 3 |
| 23.12 | its list of 22.12 | 0 | 8 | 4 |
| 4.12 | the list of 9.12 with the later changes taken back | 0 | 8 | 13 |

- **The 5 % line holds, with less room than the text says.** Strays of a living coin reach **2.55 %** (币安人生USDT on 4.12, its tick the same in three lists), not 1.22 % (`grid.rs:4`, the card). Over 91 days none of eight stray coins passed 5 % off its tick of the time (three had a ten times finer one in October, by their prints). A file x2 leaves at least 37.4 % off.
- **The minute:** of 16 changes (4.12, 23.12) ten are found at the very print, six 12 - 119 s late. 320 made sends round them: the old tick kept and the new one too early are caught, a right one passes, except inside those seconds (28 false, 28 missed, all within two minutes; I aimed at them).
- **Delisting is called a tick change:** 11 of 14 coins that left since October end in a burst of settlement prints off the tick, as PNUTUSDT on 16.12, «changed by the exchange at 11:30, 0.00001000 to 0.00000020». No stop and no send after it; the words mislead.
- The program reads the list again every **600 s** (`slow.rs:38`), not «in the seconds» as the card says: an order by the old tick in that time is unexplained. By the rate of sends about 0.01 of a send in 76 days (reckoned).

## 2. Wrong files and programs
- Files x2, x5, x10 on 28.12: 515 of 515 coins unexplained each, nothing named.
- Made sends, all 515 coins, file right: by ten ticks 1 865 of 1 865 wrong prices caught, by a tenth 1 838 of 1 838, right ones 0 of 2 060 flagged.
- **Yes, wrong prices pass behind a finer file:** file AND program by a tenth of the tick: 1 838 wrong prices, **0 caught**, only a remark for each coin, and the total does not repeat remarks. As before this branch. It needs the one reader of the list to be wrong, and the exchange refuses the first such order of step (b). Repair, one condition: behind a file finer than the day's grid hold the price to the grid; the grid was the tick in 515 of 515 coins, so nothing false comes of it.

## 3. The day with no file (the count that runs now)
- **The «3 of 515 with a coarse grid» are not found.** On 28.12 the day's grid is the exchange's tick in 515 of 515, and no coin was «finer than the day's grid» on the seven days with the exchange's own list. The three that differ are BRUSDT, QUSDT and 币安人生USDT: their strays make the grid FINER only if every print counts, and the 5 % rule sets that right. They made 82 of 1 425 sends in 91 days (QUSDT 67).
- False: 0 of 2 060 made sends; 6 of 320 round a change, inside two minutes of it.
- Passes, as on master: a wrong price under half a step from ours (by a tenth of the tick 794 of 1 838), and the old tick kept after a change (182 of 182).
- **The words do not tell the reader what to do:** «the order's price differs» names neither the grid nor the price it gives; the total still says «held to our replay alone» (`live.rs:1413`) while the day says «held to the prints' grid». Better: «differs: by the day's grid G it is P; look up the coin's tick of that day».

## 4. The two small lines
- The brake: **8 of 8** moved borders red, the walk as written green. The quarter's mark one step lower is now caught at 34.99 $.
- «ALARM: 10 coins gone, no sale found: coin 0, AUSDT» with no sale, 5 where half was found, nothing where all was. A lot opened AND sold unheard stays silent: the state never knew it.

## 5. Merge
No conflict with `065f22f7a`; only the card was touched on both sides. The merged tree builds (replay, live, the tapes).

Not checked: 31.12 with its prints (a closed day, opened by the coordinator's `day.sh`); the whole test set of the merged tree; a tick file written by a running program.
