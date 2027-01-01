# TK-1129, verifier: the faults for the larger sizes (`t3/tk1129-full` over `ec8959d95`)

**LAND `t3/tk1129-full` @ `fdd93a2317c3ccb7a960e3bd369e257a667bf562`.** Better than master in every walk; no number twice, nothing above its size, all flat. One of the ten faults (7) is not closed, two small ones are new; all three lean to the safe side or last a minute and are told. GC 53089107770 and Quality 53089107810 are green on this SHA. Tapes: `kb/task/TK-1129/full-tapes.rs.txt`. Figures are measured in made worlds on srv unless marked «read». No key, no request to the exchange, `tk1129-dry` untouched.

- **Scope vs owner words:** «Если готов писать бота то начинай» · «Все равно долго ускорь»: the repairs of two lists of faults, nothing beyond them but the day's tick file, which the comparison needs.
- **Speed first:** five walks side by side in 87 s on 3 cores, 21 tapes of the hands and 28 of the guard in about 2 min each, the day in 6 min. The one slow thing was the first build of the full tree, 8 min. For a few minutes more than 3 cores were mine (the builds beside the walks).

## 1. The walks on one lane (700 entries each, my probe moved to the branch's own queue)
| walk | bare over 2 s: before | the executor | mine | longest | entries shut: before -> now |
|---|---|---|---|---|---|
| 13: 1 % each of 4 faults, 30 ms | 13 | 1 | 0 of 601 lots | - | 2.2 -> 0.2 % |
| 14: 5 %, 60 ms | 139 | 44 | 39 of 552 (two more seeds: 43, 59) | 9.1 s, was 15.7 | 35.7 -> 7.5 % |
| 15: order road and REST 5 %, 30 ms | 71 | 16 | 18 of 312 (13, 32) | 8.8 s, was 13.0 | 15.2 -> 2.9 % |
| 19: 8 coins, 2 %, 60 ms | 31 | 0 | 0 of 696 | - | 1.4 -> 0.2 % |
| 16: sound, 230 ms | 37 | 0 | 0 of 597 | - | 0 -> 0 |

The executor's table is right within what a seed moves. **What the 44 and the 16 are:** a lot whose stop waits for the one lane while requests before it hang (0.7 s, then 2 s). Half last under 2.6 s; the longest of each run 4.6 - 9.1 s. In four traced runs (147 spells) the lane was held by cancels of other stops 159 s, other lots' stops 121 s, countdowns 110 s, the lot's own stop 30 s, the time 11 s. **Every spell was told after 2.0 s, none without an alarm;** a wrong level 0 (was 1), a stop with no lot over 15 s 0 (was 6 and 2), an entry to a coin bare over 2.6 s 0. Arrived twice 0, largest entry 19.9904 $ of 20, the guard fired 0, flat at the end 9 of 9. One request in five fails in walk 14: a bad hour, not a usual one.

## 2. The faults of hands-3
| # | now | |
|---|---|---|
| 1 one queue, a dead second try | stamps at the exchange too old: 0. Twenty lots at once: the last stop after 0.15 s at 10 ms (was 0.34), 3.0 s at 150 ms (was 5.9); one lot's request hanging each time 2.9 - 9.2 s (was 4.4 - 16) | closed; the one lane stays |
| 2 a restart takes good stops off | 70 pairs of road and list time: bare 0 ms in all (was 12 pairs with 60 s) | closed |
| 3 refusals with no pause | worst minute 830 - 951 of 2 400 for 400, 401, 403, 500, 502, 504, -1021 (was 9 300 - 15 400) | closed |
| 4 a forgotten stop beside short lots | gone after 60 s in 4 of 4; the list asked 15 times in 15 min (was 0) | closed |
| 5 -4130 for good on one side | the other side bare 0.06 s (was 58 of 60) | closed |
| 5b «taken», nothing stands | told, but only at 60 s, by the minute's list; the lot is bare all that time and entries stay open | half |
| 6 the guard, clock off, bot dead | one bare 503 or 429 to the time: last sale 1.14 s (was 10.1), two 2.15 s (was 20.2); about 3 cancels a second, worst minute 416 - 1 597 (was 4 942 - 6 005) | closed |
| **7 a cancel refused for good shuts every coin** | **not closed:** other coins' entries are still refused after 10 s, 31 of 40, now while `open_for_entries` says «open». The filter went into `closes_all` (`stops.rs:235`), the entry also asks `closes` (`stops.rs:224`, `lib.rs:749`), which has none. The branch's tape looks at `open()` only | one line |
| 8 a price of 0 | the other coin's stop stands at once, the one without is told | closed |
| 9 a vanished stop | placed again and told | closed |
| 10 two clocks read apart | done before (join-2) | closed |

Also: the list of stops on the road while a lot ends and the next begins, 600 histories at four roads: silent 0, wrong level 0. The pulse with 128 names: as before.

**New in this diff:**
- **N1. 700 ms is shorter than the stamp's 1 000.** A first try given up at 700 ms may still be carried out until 1 000. Tape N, 750 - 990 ms: the POST of a stop whose lot is closed meanwhile leaves a stop with no lot for 59 s, no alarm, then the minute's list takes it off; a late cancel of all a coin's stops takes the two new ones with it: both sides bare 59 s, told at 60 s. At 1 050 ms nothing. With 2 s of waiting this could not be. The second needs a stranger's stop on the coin first. Cheapest repair: `recvWindow` 600 for what goes on this lane.
- **N2. The time's question goes before the stops** (`lane.rs:19`). A stop refused for its stamp, then the time hangs: with 2 hangs the last of 14 stops comes after 2.8 s, 4: 5.6 s, 6: 8.3 s (0: 0.1 s). The 9.1 s of walk 14 is this. Repair: ask it on the lists' thread, or after the stops.

## 3. The guard and the packing
- **Two guards, real processes:** beside a living one a second ends with code 1 and says why, with the word too, and when the first stands still. A dead socket's file does not hinder: 100 of 100 after TERM, **198 of 200 when the old one is killed and the new one started in the same instant.** In the 2 the new one saw the dying one and ended: no guard, said aloud; the bot then shuts its entries (read). So no silent hole, but look that it stands. Repair: try for a second before refusing. Two started in the same instant: both live in 163 of 200, one deaf, as on master; a lock on the mark file would end it.
- **Packing:** 287 kills in two runs (284 files packed in the second): none lost, no day held back; both files of a day left by a crash: the plain one goes, the next day is packed. 140 MB take 6.6 - 7.4 s and 400 MB of memory, now on a thread of its own. The slow thread only starts it (read). The new day's tick file is one `exchangeInfo` on the slow thread a day.
- A send still resting at the stop: waited for, at most 10 s, else told with the count (read).

## 4. The clock and the comparison
- **The gate:** the lower bound is minus half the round trip of the offset in use, and the hands let no entry out over 2 ms of it. With a print's road of 1 ms a clock slow by up to 3 ms passes, by 1 ms before; fast, 3 ms as before. An error beyond the bound is shut as it was. So a clock wrong by more than its own measurement allows (and a print's road) does not pass; the 2 ms more cost a print judged 2 ms younger than it is.
- **`held` rows** are printed with their reason. **The tick:** a program that rounds by a step that is neither ours nor the exchange's is unexplained. Two ways a wrong tick still passes: (a) it rounds by our replay's step while the saved tick is another (a change it missed): 0 unexplained in 2 of 2 tapes, nothing printed (`live.rs`, `off < near` comes first); (b) no file of that day: named, with the words «not saved»; the running build 271e21b79 writes none, so that is every day of its count. And the file is written by the same reader that gives the program its tick: an error of that reader is in both (read).

## 5. The days
- 28.12, 510 coins: replay / dry / live: 27 / 27 / 27 sends, 27 of 27 the same coin, side, ms, price and coins; 3.78 / 3.03 / 3.37 $, to the cent the join-2 record's. Each send has one last word (28 of 28 and 28 of 28); live flat, no alarm, most out 19.97 $, each of 9 lots with its stop.
- **`builds.tsv`: the sentence is true, the measurement behind it was none.** The executor's two programs are one file (one md5, the second build «Finished in 0.50 s»): f3b11dabf was compared with itself. Built anew, each really compiled (three md5): rows of f3b11dabf and 271e21b79 byte for byte the same on 28.12 (26 sends) and 14.04 (47 sends). This head gives the same rows but for two words added to `flags`.

## 6. The send path
From the frame to the order's bytes written, the head beside the older hands (ab08f2eee), in turn, load 3.0 - 4.1:
- ten pairs of 300 orders, the order of the two swapped: p50 **61 us** (58 - 67) against 64 (61 - 85), the head lower in 8, equal in 1; p99 104 - 172 against 104 - 516. **Not slower.**
- two long rounds of 2 000 before them: p50 68 and 89 against 69 and 68, p99 2 090 and 322 against 265 and 279. The ten pairs do not repeat it, so I read it as the machine's other work; the cause is not traced.
- allocations on the deciding thread 0 (both tests assert it); with resting orders beside: p50 74, p99 161 (n 100), one turn of `rest()` p99.9 1.1 us.

## 7. What stands between this head and orders of 500 $
1. Fault 7: the filter of `closes_all` into `closes`. One line; with it in my copy 40 of 40 entries go out.
2. N1: `recvWindow` under the 700 ms. One number.
3. N2: the time's question off the stops' lane.
4. 5b: a stop «taken» is believed for up to 60 s. Ask the list a second or two after a lot's stop, or hear the account stream's word of it; until it stands the coin is bare.
5. One lane for all stops: 20 lots at once need 3 s at a road of 150 ms; from Tokyo (about 10 ms) 0.15 s. Measure the road there first; the executor's second connection (the card: 0 / 10 / 1 spells in walks 13 / 14 / 19, not run by me) is the lever if it is longer.
6. The guard: the two starts of § 3; a clock off and the time refused for a minute still holds its sale for that minute (60.9 s, as before).
7. The tick's two ways (§ 4), before the count is taken as proof of prices.
8. From the earlier lists, not touched here: sales while no bot listened are counted without the entry's commission, BNB commission a little wrong, 7 days back at most (`away.rs`); bot and guard are changed together, flat, the mark removed; the size rule with the brake in force and a full disk have no tape of the joined program.
9. The ladder itself: 100 sends with none unexplained, the drill, 20 $ orders.

Not checked: the exchange's own answers; the executor's «red on ec8959d95» of each tape; `first-day.md` walked again (its three changed lines are read and right); the tick file written by a running program.
