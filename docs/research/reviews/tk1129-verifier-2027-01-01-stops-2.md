# TK-1129, verifier: the stops before larger orders, second part (`t3/tk1129-stops-2` over master `5a6bccc7d`)

**RETURN `t3/tk1129-stops-2` @ `ec77c50f4c3dad83deb598a3196a3c68ba37fcf3`.** All five repairs work in the made worlds, and master is worse on each of them. But the head brings two faults that master does not have, both short to repair:
1. **A stop that is gone, whose number the exchange will not take a second time (`-4116`), is never put back and never told:** bare 239.7 s of a lot of 240 s, entries open, no alarm. Master: 0.7 s, told (§ 2).
2. **The deciding thread now writes to the terminal.** A terminal held by Ctrl-S stops it; after 1 s of silence the guard sells everything (§ 3).

GC 53124763871 and Quality 53124763931 are green on this SHA; it contained master; the trunk has since moved to `e9071cd5c`, and the card `TK-1129.md` conflicts. Tapes: `kb/task/TK-1129/stops2-tapes.rs.txt`. Figures are measured in made worlds on srv unless marked «read». No key, no request to the exchange, `tk1129-dry` untouched.

- **Scope vs owner words:** «раз мы делаем супер бота то давай выжимать максимум» · «Эти тестовые 100 все равно тестовые. На них пока двигаться будем»: the repairs of my own list and nothing beyond them.
- **Speed first:** one build of the head with every repair behind a switch instead of 18 builds: all switches in 55 s, 27 tapes in 59 s, three walks at a time in 45 - 80 s. Slow: one start of the build lost (a hook stopped the command that wrote its script); the two days and 24 pairs took 32 min on cores shared with two other units.

## 1. Is each point closed, and does its tape fail without the repair?

| point | without it, red | my own measure, master → head |
|---|---|---|
| A1, the old list | 5 tapes | list 1.1 - 12 s old, one lot: each good stop replaced, own coin shut up to 8 s (last record) → nothing replaced, told or shut |
| A2, an answer over 10 s late | 1 | lists' thread held 3 - 24 s, 2 and 6 coins: no stop sent twice, no alarm |
| stop gone for good | 1 | twice: bare 12.1 → 2.1 s; for good: own coin refused 116 of 120 s, the others 108 |
| A3, a disk that stands still | 1 | a real disk frozen 5 s: «healthy» → not healthy; the newest state is on disk after it |
| guard without a clock | 1 (2 switches) | time refused for a minute, clock off by -178 to +119 s: sold after 54 - 60 s → 2.0 - 6.1 s; the time hanging: 4.0 - 12.1 s; further off as on master; 40 sides: none sold in 60 s → all in 2.1 s |
| a dead run's late cancel | 1 | bare 60 → 1.0 s at most |
| the time behind a hanging list | 1 | - |

**No tape holds these** (taken out, all stay green): the second a list must wait before it judges; the 10 s after «it stands»; `-4130` and `429` / `-1021` as answers to the question; the number taken above a dead run's; the failure of a question given up; in the guard, one step a round, and the steps begun anew once the time is known. I read all of them as right.

## 2. What the repair may have broken

- **A stop that is missing, its number free again: put back as fast as on master** on a list up to 0.3 s old (12 cases, to the ms). On lists 1.1 - 9 s old (24 cases) as fast or faster in 21: gone at 2 s, bare 9.1 s beside 10.1 - 69.1. Slower in 3: gone at 62 s, 58.0 beside 20.2, for master's false replacements make it ask the list more often.
- **FAULT 1. Its number not free.** The page says such a refusal «goes the way of any refusal (10 s, a new number)». Not so for `-4116`, the natural one: it is read as «it stands», every 10 s again.

| the exchange's answer to a number it has had | gone at 0.3 s, lot of 240 s: bare | told | master |
|---|---|---|---|
| takes it | 0.7 s | yes | 0.7 s |
| `-1102` | 10.7 s | yes | 0.7 s |
| **`-4116`** | **239.7 s, to the end** | **never** | 0.7 s |

  The exchange's page says «unique among open orders» ([New Algo Order](https://developers.binance.com/docs/derivatives/usds-margined-futures/trade/websocket-api/New-Algo-Order)), so the number should be free; nobody has seen it. A bot must not hang on that in silence. The same path leaves another's stop at a far level in place of ours, untold (master puts ours back).
  **Repair, tried in my copy (`prop.py`, one flag in `Stop`):** if the next list, asked 10 s later, lacks the stop again, tell it and place it under a new number. Then bare 10.8 s and told; lists up to 9 s old as now; a list 12 s old costs one false alarm and 10 ms; the 54 tapes of the branch stay green.
  **One request more in the drill answers the question:** place a stop, cancel it, place it again under the same number.
- **«Twice not there» does not shut a good coin for good.** It opens at the first list that names the stop (8 of 300 s), and with the next lot of the coin at once. It stays shut only while no list can be read: lists failing for good after the second time, 296 of 300 s for the coin and 288 for all, said each minute. That is right.
- **What the 2 false alarms are:** the repeated question about a good stop that itself got no answer for over 2 s on the bad REST. My walk 13 with the list 1.1 s old: 3, two of them this, one a first placing that hung. The coin opens with the answer; nobody is shut for good.
- **The guard sells no well bot:** the clock off by -130 to +130 s, the time hanging or refused (418, 429, 503), 5 min each, 32 worlds: 0 closes, 0 requests with the wide window.
- Small, read: the blind way is for closes only. Orders at rest are cancelled, and what they buy is seen, once the time is known. Under `418` nothing goes for the ban (60 s, as on master).

Walks, my seeds 7013 - 7015 and 7016, 7019:

| list | spells bare over 2 s, 13 / 14 / 15 | longest | a stop with no lot over 15 s | entries shut, % | worst calendar minute |
|---|---|---|---|---|---|
| sound, head = master to the digit | 0 / 4 / 0 | 3.0 s | 0 | 0.1 / 5.3 / 1.7 | 1 330 |
| 1.1 s old | 0 / 5 / 7 | 4.8 | 0 | 0.1 / 6.2 / 4.0 | 1 446 |
| 5 s old | 0 / 6 / 3 | 4.3 | 0 / **1** / 0 | 0.3 / 7.6 / 2.6 | 1 435 |
| 1.1 s old, 5 % hang, 5 % answer 503 | 1 / 7 / 2 | 4.3 | 0 | 0.4 / 8.1 / 2.6 | 1 325 |
| sound, 16 / 19 | 0 / 0 | - | 0 | 0.0 / 0.1 | 1 246 |

All told by 2.3 s, flat, none sent twice, no wrong level, the guard never fired. The one stop with no lot stood 61.6 s, till the minute's list (not traced); the page's «no stop with no lot» is so for its seeds only.

## 3. The deviations

- **Weight over 1 500:** harmless. Mine: 1 446 at most in a calendar minute, 1 542 in any 60 s, of 2 400. By the page 1 619 stood there before the change too. The walks open some 50 lots a minute; today's pace is 27 - 41 sends a day.
- **FAULT 2. The list's age on stderr is written by the deciding thread** (`stops.rs`, `stop_stands` and `audited`), one or two lines a stop; on master it writes none in a sound run, its alarms go through the ring to another thread (read). Measured: the same tape takes 0.9 s, with its terminal held 15 s it takes 15.9 s, the thread waiting in the terminal's write; master 0.7 s held or not. `first-day.md` starts the bot in a terminal, so one Ctrl-S and the next stop should end in a sale of everything and a guard that stays fired (read: its limit of silence is 1 s). **Repair:** give the two lines to the log as the alarms go; then the age is in `drill-*.log` too, and the deviation is gone. `first-day.md` should also say that M may be under 0 (a list on its way as the stop was taken, which names it: -10 ms in the stored days): that is a fresh list.
- **A frozen disk and a new listing:** the deciding thread waits for the write (read). Loud, for the guard sells; rare; older than this branch. May wait.

## 4. The days and the send path

- **28.12 and 14.04, three doors, head beside master `5a6bccc7d`, both built here: all eight files byte for byte the same.** 27 / 27 / 27 and 41 / 41 / 41 sends, live flat, most out 19.97 and 39.99 $.
- **Send path: no slowing seen, but measured on loaded cores.** 24 pairs of 300 orders in turn, load 5.1 - 14.7, other units on the same three cores: median of p50 155.5 beside 147.0 µs (head lower in 11 pairs, higher in 13), of p99 6.0 beside 5.8 ms (11 and 13). That is 2.5 times the quiet level, so it excludes a large cost only. The executor's quiet series: p50 60.5 beside 61.0, p99 144.5 beside 150.0 µs (read). No file of `bot/net`, `bot/wire`, `bot/live` or `src` differs from master; what changed in the hands runs after the acts are on their way.
- Allocations on the deciding thread 0 (the test fails on one; 48 runs, none failed).

## 5. Before the drill and the first 20 $ orders?

**No: master `5a6bccc7d` is enough**, for at 20 $ its faults cost milliseconds without a stop, some noise, or need three failures at once, and an old list shows itself there too (`Unguarded(coin)` about 1.2 s after a stop); this head, run from a terminal, would add fault 2.

## 6. What stands between this and orders of 500 $

Closed: A1 (but fault 1), A2, A3 (but the new listing), the guard without a clock, the stop gone for good, the time behind the lists, the dead run's late cancel.

| | what | weight |
|---|---|---|
| 1 | The ladder itself: 100 sends with none unexplained, the drill, the 20 $ orders | 3 |
| 2 | Fault 1, with its tape; the drill's one request more | 3 |
| 3 | Fault 2 | 3 |
| 4 | The road from Tokyo measured with the lane's own requests | 2 |
| 5 | Tapes for the lines of § 1 that none holds | 1 |
| 6 | The frozen disk and a new listing; the guard's cancels without a clock; a stop with no lot till the minute's list | 1 |

**Not checked:** the exchange's own answers and how old its list is; the real `bot/live` program under a held terminal (the hands' own code was).

RETURN t3/tk1129-stops-2 ec77c50f4c3dad83deb598a3196a3c68ba37fcf3
