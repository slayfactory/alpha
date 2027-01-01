# TK-1129, verifier: the stops before larger orders (`t3/tk1129-stops` over master `065f22f7a`)

**LAND `t3/tk1129-stops` @ `c14eefff9d95a4289a98a87e2b523daa9ee295f3`.** Five of § 7's points and the full disk are closed, and every walk on a sound list is better than master. One new fault, not for the 20 $ orders but before larger ones: **a list of stops older than a second makes the bot replace a good stop** (§ 3). GC 53108249316 and Quality 53108249350 are green on this SHA. Tapes: `kb/task/TK-1129/stops-tapes.rs.txt`. Figures are measured in made worlds on srv unless marked «read». «Master» below is `065f22f7a`; the trunk has since moved to `6f1666fd7` (`t3/tk1129-guard-tick`), the head merges into it without a conflict and the merged tree's 49 tapes pass. No key, no request to the exchange, `tk1129-dry` and `tk1125-day31` untouched.

- **Scope vs owner words:** «Если готов писать бота то начинай» · «раз мы делаем супер бота то давай выжимать максимум»: the repairs of a list of faults and of the full disk, nothing beyond them. The merged `t3/tk1129-guard-tick` is read by the other verifier, not here.
- **Speed first:** tapes, kills and sockets side by side in units of at most 3 cores; 25 tapes in 105 s, 15 walks in 566 s beside a build, the two days side by side in 9 min. Slow: two builds of the three-door program failed on its old calls, some minutes lost.

## 1. Two connections
- **Order, the real `real.rs` over TLS:** 6 worlds x 400 random requests (12 % on a road of 0.2 - 1.2 s, 15 % answered late, cut or unanswered): of 2 344 carried out, two of one key out of order **0**, one past a cancel of all **0**. 181 were carried out twice, under the same number (harmless, as the page says); 195 came too late and were refused.
- **Twenty stops at once, real sockets, the last carried out after:** 5 ms one way: 104 ms; one request hangs 775; two 862; three 975; four 2 916 (each connection hangs twice); both kept connections closed by the far end 150; one answer 2 s late 197. 75 ms one way: 1 431, one hangs 1 882. The host refusing connections for 6 s: back 43 ms after.
- **Walks, my seeds (700 entries each; the harness with one thread for lists and time, as `real.rs` has it, which the executor's had apart):**

| walk | bare over 2 s, three seeds | longest | lots | entries shut | worst 60 s of weight |
|---|---|---|---|---|---|
| 13: REST 1 % each of 4 faults | 0 / 0 / 0 | - | 1 847 | 0.1 - 0.4 % | 1 369 |
| 14: 5 %, 60 ms | 4 / 6 / 4 | 4.5 s | 1 682 | 4.9 - 5.3 % | 1 478 |
| 15: order road and REST 5 % | 5 / 4 / 0 | 4.6 s | 960 | 1.5 - 1.7 % | 1 715 |
| 16: sound, 230 ms | 0 / 0 / 0 | - | 1 833 | 0 | 1 336 |
| 19: 8 coins, 2 % | 2 / 0 / 0 | 3.9 s | 2 091 | 0.1 - 0.4 % | 328 |

  The executor's table holds; on average 4.7 and 3.0 a seed in walks 14 and 15 against their 4.9 and 1.7. In all 15: each spell told by 2.3 s, sent twice 0, wrong level 0, a stop with no lot over 15 s 0, largest entry 19.9904 $, flat, the guard never fired. Their one «wrong level» (seed 14) can only be an old lot's stop whose cancel hangs over a second (read, not traced); the older head has 2 in the same nine seeds.
- **Lists that fail too** (5 % hang, 5 % answer 503; the walks above never fail a list): 13 / 14 / 14 / 15 / 16 / 19: 0 / 8 / 3 / 9 / 0 / 2 spells, longest 5.0 s, all told. Master on three of them (13 / 14 / 15): 0 / 63 / 22 beside 0 / 8 / 9.
- **A restart in the middle:** the dead run's stop that arrives up to 600 ms late is taken up, bare at most 117 ms. Its late *cancel* of a stop the new run has just taken up from the list: bare 60 s, told then (100 - 600 ms after the first turn). It needs a lot closed and opened again within the second of the crash; a stop taken up from a list should be looked for after a second too.

## 2. The window of 600 ms
- N1 is closed: the first try 750 - 1 050 ms late is refused, a stop with no lot 7 ms (was 59 s), no side bare by it.
- **Ten stops at once, sound exchange, the last stands after (head / master):** 150 ms one way 1.7 / 3.2 s; 250: 2.8 / 5.3; 300: 3.3 / 6.3; 340: 3.7 / 7.1; 360: 14.7 / 29.0; 500: 19.0 / 37.5. Over 350 ms one way no first try is answered in time. Over 600 ms nothing stands at all (told after 2 s; master's window was 1 000). The clock 2 ms off either way changes nothing. From Tokyo (about 10 ms) none of this bites.
- Closes by market keep their 1 000 (the window is swapped for one text and put back, `stops.rs:672`; the branch's tape asserts it, read).
- **N2 is closed, with a price.** A hanging time holds no stop. But the time now stands in the queue of the lists: the clock jumps 3 s while ten lots fill and the lists' thread is held 0.5 / 2 / 4 / 8 s: the stops stand after 0.56 / 2.06 / 4.06 / 8.06 s, on master 0.27 s in each. It takes a jump of the clock and a hanging list together, and is told at 2 s.

## 3. Fault 5b: the question after a stop
- **Taken and not there, once:** bare 1.0 s (master 60), told. Twice running: 12 s; five times 45 s; for good: its own coin's entries shut 86 of 120 s, other coins' never, for the stop is believed anew each time.
- **Weight:** the exchange's page gives 1 for one coin's list, 40 for all ([Current All Algo Open Orders](https://developers.binance.com/docs/zh-CN/derivatives/usds-margined-futures/trade/rest-api/Current-All-Algo-Open-Orders)). 20 lots a minute: worst 60 s 500 of 2 400; stops refused -1021 520, -4130 880, taken and never there 599, lists failing 460. 60 a minute: 1 420, with -4130 2 182.
- **A1. A list that is old.** The check comes 1 s after the stop was taken, and one list without it is enough to call it gone (`stops.rs`, `audited`). If the exchange's list shows the state of more than about 1 s ago, each good stop is answered with a second one (-4130), a look, a cancel of all and a new one:

| list old by | one lot, 3 min | master |
|---|---|---|
| to 900 ms | nothing | nothing |
| 1.1 - 5 s | a false alarm each, bare 10 - 61 ms at once, own coin shut up to 8 s | nothing |
| 1.1 s at a road of 60 ms | does not settle: 33 stops in 3 min, own coin shut 130 of 180 s, the stop left after the lot 20 s and more | nothing |
| 300 ms, the coin's other side placed just before the question | both good stops replaced, bare 10 ms | nothing |

  In the walks (one seed of 13 / 14 / 15, 54 entries a minute) with the list 1.1 s old, head beside master: bare over 2 s 2 / 13 / 6 beside 5 / 56 / 23; a stop with no lot over 15 s **8 / 7 / 10**, to 58 s, beside 0; false alarms 323 / 376 / 253 beside 12 / 30 / 12; the worst minute of the clock 2 104 of 2 400 beside 1 409 (walk 13; any 60 s: 2 962). With 300 ms: as on a sound list but for 2 - 17 false alarms. So not worse in bare lots even then, but noisy and near the address's limit; at today's pace of 27 - 41 sends a day far from it.
  How old the exchange's list is nobody knows; the pages do not say. **The drill shows it: `Unguarded(coin)` about 1.2 s after a stop that the list then names is this.** Repair, tried in my copy (`propose.py`, 3 places): a missing stop is first sent again under its own number (-4116 = it stands, and the list is asked again 10 s later), and a list judges only a stop taken a second before it was asked. Then to 5 s old nothing is replaced and nothing is bare, the real «not there» is found as fast as now. In the same walks: 1 377 in the worst minute, spells 0 / 9 / 0, a stop with no lot over 15 s 0 / 8 / 0: better, not whole; the false alarm stays and the cancel of a stop that an old list still misses is open.
- **A2. An answer over 10 s late** is read as the answer to the next question (`listing`, `only`): good stops of other coins are replaced, bare at most 30 ms, an alarm each. It needs the lists' thread held over 10 s. The round that goes with the list should carry its question; the repair of A1 takes the harm out of it (bare 0).

## 4. The disk
- **Full 10 s, 60 s, twice 5 s** (the real thread on a disk of 96 KB): known in under 1 ms, sound again 95 - 97 ms after there is room, the newest of up to 8 273 states on disk, said once a row.
- **60 kills**, 30 of them on a full disk: the file unreadable 0, older than before 0.
- The deciding thread hands over and never waits for the file (the longest offer of a run 0.4 - 1.2 ms, once 5.8, in a unit held to half a core).
- The test's race is the test's: it put its link on a name the disk thread had in use; the repair waits for the name to be free, the program is not touched (c14eefff9, one test file).
- **A3, older than this branch: a disk that stands still is not seen.** Frozen 5 s: `healthy()` says yes throughout, entries stay open while no state is written. A crash then meets an old state and the next start refuses (read). A write under way longer than a second should count as failed.

## 5. The days and the send path
- **28.12 and 14.04, three doors:** all eight files byte for byte those of master: 27 / 27 / 27 and 41 / 41 / 41 sends, live flat, no alarm, most out 19.97 and 39.99 $, 9 and 15 lots with their stops.
- **Send path, the merged tree (head + `6f1666fd7`) in turn with master `065f22f7a`:** 24 pairs of 150 orders over a local socket, load 3.7 - 5.5: median of p50 **62 beside 61.5 µs** (lower in 11 pairs, higher in 13), of p99 **109 beside 128** (lower in 16, higher in 6, 2 equal), of the longest 147 beside 155. No cost to be seen. Allocations on the deciding thread 0 (the test fails on one; no run failed).
- The head alone reads 64.5 beside 59.0 µs (16 pairs of 300; p99 139.5 beside 131): it was cut before the road's repairs of `bot/net`, which master has and the merged tree keeps.

## 6. What stands between this head and orders of 500 $
Weight: 3 = before them without fail, 2 = before them, 1 = may wait.

| | what | weight |
|---|---|---|
| 1 | The ladder itself: 100 sends with none unexplained, the drill, the 20 $ orders | 3 |
| 2 | A1: the old list, three places; first look in the drill how old it is | 3 |
| 3 | The road from Tokyo measured with the lane's own requests: under about 75 ms one way for twenty stops in 1.5 s | 2 |
| 4 | A3: a disk that stands still | 2 |
| 5 | The guard: clock off and the time refused for a minute holds its sale for that minute (60.9 s) | 2 |
| 6 | A stop «taken» and gone for good: after the second time the coin, and after 10 s all coins, should stay shut until a list names one | 2 |
| 7 | The time behind hanging lists (§ 2); A2; the late cancel of a dead run (§ 1) | 1 |
| 8 | Sales while no bot listened: 7 days back at most. Bot and guard are changed together, flat, the mark removed | 1 |

Struck off from `tk1129-verifier-2027-01-01-full.md` § 7: ~~1 fault 7~~ · ~~2 N1~~ · ~~3 N2~~ · ~~4 5b~~ (but A1) · ~~5 one lane~~ (two; the road is point 3) · of 8 ~~the full disk~~. Repaired in the merged branch and judged by the other verifier: 6 the two guard starts, 7 the tick's two ways, of 8 both commissions and the tape of the brake.

**Not checked:** the exchange's own answers, how old its list is, whether a resting stop's number may be used again once it is gone ([New Algo Order](https://developers.binance.com/docs/derivatives/usds-margined-futures/trade/websocket-api/New-Algo-Order) says: unique among open orders); the merged branch; the executor's «red before» of each tape.
