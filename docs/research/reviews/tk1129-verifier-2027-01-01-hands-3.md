# TK-1129, verifier: the hands and the guard, third reading (`7b0787b93..ab08f2eee`, `t3/tk1129-hands`)

**LAND.** Eleven of the twelve old faults are cleared, F3 by half. No number arrived twice, no entry was above its size, every walk ended flat. Nothing found blocks (a2) or (b); ten faults are for (d). Nothing was repaired. No key, no request to the exchange.

CI of the full SHA is green (GC 53058412567, Quality 53058412618). Tapes: `kb/task/TK-1129/hands-3-probe.rs.txt`, output `hands-3-probe.log`. All numbers are measured in made worlds on srv. The steps are my judgement: (a2) drill of one coin at 20 $, (b) 20 $ orders, both from a machine in Tokyo, (d) 500 $.

## 1. The old faults (old = the records hands-2 and guard-3)
| # | old outcome | now | |
|---|---|---|---|
| 1 | the clock jumps over 1 s with lots held: every close refused, no alarm | 7 jumps up to 5 s: flat in 0.04 - 7.8 s, `Clock`, entries shut (K) | cleared |
| 2 | 32 names in a pulse, the guard sold | 128 names, none left out (P1) | cleared |
| 3 | a restart while REST is silent: no word | told at 0.7 s, closes go, 600 pulses (F1b). Coins that the file does not name: still no word, no pulse | cleared |
| 4 | 20 coins ask each second after 429, 418, 503: weight 11 000 | 429: 18 requests a minute, 418: 3, 503: 171; entries shut (C2) | cleared; other codes: fault 3 |
| 5 | a lot keeps the stop of the lot before | right level in 6 of 6 (S5), none left (S4), right at roads of 5 - 200 ms (S2) | cleared; rests: fault 4 |
| 6 | a stop not placed and not told | every code told in 2.2 s (S3) | cleared |
| 7 | an empty margin list is taken in silence | `Mode`, no entry for the coin, read again each hour (L1) | cleared |
| 8 | 20 countdowns in one turn: 0.9 - 2.3 ms | 22 us median, 60 us at most (C4) | cleared |
| 9 | quantity differs from the disk: no stop | placed in 7 of 7 (S7) | cleared |
| F1 | silent name server: last sale after 6 - 62 s | 1.07 s in 5 of 5 (h4) | cleared |
| F2 | standstills fire the guard beside a living bot | 15 shapes: 3 fired -> 1; 3 000 random histories: 0 if the bot speaks at once, 16 if within 60 ms; real processes six times 1.2 s: 0 of 6 (r6) | cleared |
| F3 | time refused: 2 464 requests for it in a minute | 7, but the **cancels** now loop with the refused stamp: 4 919, weight 4 900 - 6 000 a minute | **half**: fault 6 |

## 2. The walks (700 entries each)
The page's table is right: my ten runs give its lots and its spells (0 bare in eight, 9 of 579 and 6 of 327 in the two worst; before 29 and 23). A number twice 0, largest entry 19.9904 $ of 20, coins left 0, guard fired 0. Each bare spell was told by 2.3 s and no entry went to a bare coin.

**But that walk gives each request its own road, and `real.rs` has one thread** (one request at a time, 2 s, then the same text again). The same walks on such a lane (the old head was not run on it):

| walk | lots | bare over 2 s (longest) | wrong level | stop with no lot over 15 s (longest) | entries shut |
|---|---|---|---|---|---|
| 13: 1 % each of 4 faults, 30 ms | 574 | 13 (6.7 s) | 0 | 0 (4.6 s) | 2.2 % |
| 14: 5 %, 60 ms | 326 | 139 (15.7 s) | 1 (1.3 % off) | 6 (297 s) | 35.7 % |
| 15: order road and REST 5 %, 30 ms | 220 | 71 (13.0 s) | 0 | 2 (169 s) | 15.2 % |
| 19: 8 coins, 2 %, 60 ms | 680 | 31 (4.6 s) | 0 | 1 (65 s) | 1.4 % |
| 16: sound, 230 ms (srv's road) | 602 | 37 (3.3 s) | 0 | 0 (3.3 s) | 0.0 % |

Here too: twice 0, over size 0, flat at the end, 0 entries to a coin bare over 2.6 s. Told by 2.3 s but for 3 spells (the latest at 3.9 s).

## 3. Faults, money first (all block (d), none (a2) or (b))
1. **The lane of what rests is one queue with a dead second try.** `hands/src/real.rs:149` stamps once, `:244` sends the same text after a 2 s hang: it is always -1021, so a sound clock is doubted and a stop that was taken is forgotten. 20 lots at once: the last stop after 0.34 s (REST 10 ms), 5.9 s (150 ms); with one hanging request 4.4 - 16 s (B). Urgency is lost once queued. Cheapest repair: stamp each try; then stops before countdowns.
2. **A restart can take its own good stops off, in silence.** Lists over 700 ms in all (from about 230 ms each, srv's road): `Blind`, new stops refused -4130, cancel-all, then the older list «shows» the old stop (`stops.rs:665`): 1 - 4 of 5 coins bare for 60 s, as a rule with no alarm (J, 12 of 70 pairs of road and list time). The core sells them in 1.3 s; with closes refused too, bare 18 s (Z). With lists under 200 ms each it does not happen.
3. **The countdown's other refusals have no pause** (`stops.rs:609`, `real.rs:47`): 20 coins with entries that stay and 400, 500, 502, 504 or -1021: 9 300 - 15 400 weight a minute of 2 400 (D). Entries shut after 2 - 10 s. With the core's short entries 1 069 (y1). A stop refused -1021 goes again at once (`stops.rs:631`): 1 200 a minute.
4. **A forgotten stop stays while lots are short.** The list of stops is asked only after 60 s with a stop always standing (`stops.rs:685`): lots of 5 - 50 s: 0 times in 15 min (L). It is forgotten when the POST's answer hangs and the DELETE fails once (M). The next lot of the side meets -4130 and is bare for a second.
5. **-4130 for good on one side takes the other side's good stop each second** (`stops.rs:456`): bare 58 of 60 s, alarm, entries shut (A). «Taken» (200, -4116) but nothing stands: bare with **no alarm**; the audit only places again (`stops.rs:706`).
6. **The guard, clock off over 1 s, bot dead**: cancels without a pause (`guard/src/lib.rs:512`); one bare 503 or 429 to the time delays the last sale to 10.1 s, it was 1.03 s (`:503`, `:505`): new in this diff.
7. A DELETE answered by an unknown code for good shuts every coin after 10 s, for as long as it lasts (`stops.rs:622`). Nothing else shuts for good: one lost answer 2 - 5 s, a lost answer to the time after a jump 60 s (C).
8. A held coin with price 0 starves every other coin's stop (`stops.rs:507` returns with no pause), told (G). I know no way to it from the exchange.
9. A vanished stop is seen by the audit only, placed again, never told (I).
10. **A busy core looks like a clock that jumped.** The deciding thread held for over 20 ms between its readings of the two clocks gives `Clock` and shuts entries (`hands/src/lib.rs:1380`), until an answer to the time within 2 ms or for 60 s. Seen with the repository's own test, other work on its core: `loopback.rs:312` failed in 7 of 12 runs (an eighth did not start), then 4 of 8, once in about 45 others; the cause is read from the code, the alarm is seen. Cheapest repair: read the steady clock on both sides of the wall clock.

**The first 10 s with 5 held** (E, Z): REST 10 - 30 ms: named to the guard from 21 ms, entries open at 0.1 - 0.2 s, flat at 0.6 - 0.8 s, bare 0 with the old stops, 0.15 - 0.34 s without. Closes refused for 20 s: the guard sells at 17.0 s. **Oscillation** on a sound exchange: none, 2 requests a lot and entry; weight of 20 coins 490 a minute.

## 4. The pulse beside the guard
64 held + 64 entries: every stop, countdown and name there; one more: `Spilt`, held coins stay named (F). 84 names: not fired. A piece cut at any byte is not taken (one tail of 72 bytes is). 9 lost in a row: 0 fired; 10: fires. An old bot beside a new guard, or the reverse: neither reads the other. A fresh guard never arms; **one with an armed mark sells beside the living old bot after 1.1 s**. So both are changed together, flat, with the mark removed: a line for the runbook.

## 5. The send path
`loopback`, 2 000 orders, frame in to the order's bytes written, p50 / p99, us: **61 / 196** at load 3.99; 82 / 5 145 at 4.4; 93 / 5 985 at 4.9. Only the first is a run under load 4. The page: 69 / 2 406, 69 / 239, 68 / 2 421 at 3.8 - 4.3. So the median stands, and p99 is the neighbours', as the page says. With entries and the loop of what rests in the turn (loop2, 200 orders a run): 94 - 111 / 2 573 - 8 114, 0 allocations; `rest()` 9 us at p99.9.

Scope vs owner words: «Если готов писать бота то начинай», «Проверяй спеку бота нового» - items 1 - 5 read, nothing added to the bot.
Speed first: walks in parallel on 3 cores, 5 min 22 s for 17; hands' tapes 15 s; one build of 36 s; at most 4 cores (5 for some minutes, once).
Not checked: the exchange's own codes and order of events; the old head on the real lane; `bot/live`, which does not use these hands on this branch; leverage and margin on a real account.
