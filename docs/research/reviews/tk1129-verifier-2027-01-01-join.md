# TK-1129 verifier: the one program `alpha-bot-live`, 1 January 2027

**RETURN `t3/tk1129-join` @ `62cb68f4dad39c0588e9246a2d429bff6d97cfb2`.** Step (a), no orders: nothing blocks it. J2 and J3 block the drill (a2), J1, J2 and J4 the 20 $ (b), J5 the size rule (c), (d). No tape sent an order without the flag, went over a limit of money or left a lot while the guard lived.

The tapes ran on `69d9dc6b5` (GC green, Quality red: three `indexing may panic` in `main_loop.rs`); the later head changes 17 lines of that file, read, the same answers; GC and Quality are green on it.

- **Scope vs owner words:** «Если готов писать бота то начинай» · «Проверяй спеку бота нового»: the joined program and 16A.15 - 27 against it. `bot/hands`, `guard`, `net`, `wire` were not the subject.
- **Speed first:** two whole days through three doors in 9 min side by side; 48 h of made time in 159 s; the worlds and the drill on the wall clock.
- No key, no request to the exchange, the unit `tk1129-dry` and its directory read only. Tapes: `kb/task/TK-1129/join-tapes.rs.txt`. All figures are measured on srv beside others' runs, unless marked «read»; what failed by time was run again on a quieter machine.

## 1. The old faults L1 - L7
| # | before | now |
|---|---|---|
| L1 | 89 of 1 200 prints missed, 0 holes told, a short on a false extreme | the coin is shut at once (`Err(Gap)`); a gap filled too late is told as a hole, blind 1 040 s; other line 50 / 900 / 1 900 / 3 000 ms behind: 1 hole each |
| L2 | both lines silent: nothing asked for, deaf till 22.5 h | both asked for anew; one of two: that one |
| L3 | no fill, no ms, no kind of an exit in the record | all there. **What is still not there: J1** |
| L4 | a start by day costs the next morning | the same, by rule 16A.3: made midnight with the archive shut: 16 of 16 coins without a step, no send (`NotTraded`); archive open again: the 16 steps in after 459 s, the next blow sent |
| L5 | the list of contracts read once | every 600 s: a leaving coin gets no order, a new tick is in the next price (§ 3) |
| L6, L7 | midnight inside the warm-up: the list of D-2 all day | gone (read: live never takes an older step, asks again every 10 min); L7, the order inside one ms and digits past the 8th: the same, harmless |

## 2. One day through three doors (whole market, 20 $ flat)
| | sends: replay / dry / live | same order | exits the same to the last piece: dry, live | sum $: replay / dry / live |
|---|---|---|---|---|
| 28.12, 510 coins, 50.6 M prints | 27 / 27 / 27 | 27 of 27 | 24, 16 | 3.78 / 3.03 / 3.37 |
| 14.04, 535 coins, 93.8 M prints | 41 / 41 / 41 | 41 of 41 | 38, 21 | 4.57 / 4.58 / 3.22 |
| 28.12 by the size rule, deposit 500 $ | 26 / 26 / 26 | 26 of 26 | 23, 15 | 64.0 / 55.4 / 52.8, most out 377 $ |

**Every send is the same: coin, side, ms, price, coins.** The exits differ for these reasons, no other found:
1. The dry form closes a bar at its end while its prints come 4 ms after their stamp: the last 4 ms of every bar are missing (`main.rs`, `BAR_CLOSE_MS` live only). One colour exit 302 ms early (MAGMAUSDT 1798500235660). J6.
2. Dry and live hear a fill beside the print of its ms, the replay 4 ms after it: the stop is armed 3 ms earlier (TAKEUSDT 1798428778267: 0.0460 for 0.0477).
3. The replay's market exit waits for the next print (`stoodin`), the made exchange fills at the last price at once: live's colour exits leave 5 ms after the bar and are booked 0.1 - 0.5 s earlier than the replay's.
4. **Dry and the replay's bare loop never refuse a post-only (their list is empty, `core.rs:159`); the exchange does.** The made one refuses what the price has passed on arrival: 2 of 11 and 5 of 22 entries that dry fills, 7 with prints heard at once; one more is never reached (BRUSDT 1776176724113). So step (a) shows more fills than (b) will have; `live.md` does not say it.
5. My live door has 4 ms to hear and 4 to send, the replay 4 in all. With prints heard at once the sums are 3.15 and 5.64 $: a day of 20 lots says nothing by its sum.

In both live days: flat at the end, no alarm, most out 19.97 / 39.99 $, two orders at once at most, each lot with its resting stop, 0 of 24 hit.

## 3. What only the live form has
- **Limits and coins:** `order_usd` 25, `max_out_usd` 501 or missing, `deposit_usd` without the rule and the rule without it: refused before any connection. Three coins blown at once with 45 $ of room: two sent, the third `NoRoom`; most out 39.94 $. 20x, isolated, LYNUSDT, TSLAUSDT, C000USDC blown at once: no order at the exchange, but the first two stand as «send» (J1).
- **The clock:** prints 8 or 20 ms late: shut at the next whole minute, nothing sent (20 ms: `Late` besides); open again after the first whole good minute.
- **Silence:** a jam of 1.5 s: every coin shut, the 240 closes asked again, a blow 2 min later `Blind`, one 1 040 s later sent and closed as told. One coin with 3 numbers lost: that coin alone is shut, its neighbour sends. With a lot open: 12.9 coins sold 1.1 s after the last print, stop taken off.
- **The jam of 31.12** in the dry log (21:20:52 - 21:21:03): ETHUSDT lost 8 359 numbers, ZECUSDT 20 612, dozens of coins more; live each of them is blind for 1 040 s and its 240 closes are asked again.
- **Midnight:** a send at 00:00:01.001 goes with yesterday's list; new files at once; the new list after 1 min. **The list read again** after 542 s at most; a tick ten times larger: the next order 1.0348 for 1.03479; a coin that leaves: `NotTraded`; one listed today: `NotTraded`; one listed nine days ago: its step from the archive, sent 21 min after it was heard first.
- **48 h:** 72 told trades, 72 lots, 8 silences: 0 allocations on the first thread, memory 9.0 -> 9.1 MB, ring lost 0. Whole process in the dry run 135 MB. Files: about 140 MB of `sends-*` a day at that hour's rate, nothing deletes old ones (srv is 97 % full).
- **Killed / stopped with a lot open:** KILL with 12.9 coins open: the guard sold them, flat within 3.5 s; started again (mark cleared) the bot says `Differs(Coins)` once, sets its books to the account and goes on; TERM: 0.1 - 0.2 s, code 0. What the guard sold is in no record: J5.

## 4. The road, print to the order's bytes
Kernel's stamp to the order's write, n 1 000, µs, middle / 99 %; each row = the three one after another.

| load of srv | hands alone | joined, `--spin` | joined, no spin |
|---|---|---|---|
| 2.7 | 62 / 125 | **58 / 106** | 166 / 641 |
| 3.4 | 98 / 6 563 | 212 / 4 113 | 137 / 496 |
| 3.7 | 104 / 6 665 | 221 / 3 596 | 93 / 538 |
| the page, load 5 | 74 / 165 | 73 / 166, 84 / 416 | 161 / 581 |

The page's figure holds: joining costs nothing over the hands. **Beside other work on the same cores `--spin` is the slower one.** On the deciding core at load 4: put off it 29 times in 45 s, longest pause 1.0 ms, no other thread of the bot seen there though all 7 may use it; at load 26: 90 410 times, 50 ms. So nothing else belongs on the bot's machine; `first-day.md:3` does not say it.

## 5. The drill, `prepare`, `first-day.md` on the made exchange
Every command exists and does what the page says, but for J2. Without the flag nothing leaves for a foreign address (each of the four hosts tried); key file 644, no guard, one-way account: refused. `prepare`: 0 orders, a second run changes nothing. Drill: 12 lines «as written», 13.7 s, most out 39.99 $, flat, no stop left, no key in the log. `--leave-a-lot`, then `run --live`: sold in 1.0 s.
**Killed after each of the 12 lines:** the guard alive: flat, no order, no stop within 3.5 s. Drill and guard gone at once (the machine dies): up to 20.3 $ long and 20.3 short stand with their 10 % stops; after line 4 a short with no stop (killed between the fill and the stop); after (iii) an entry 3 % away without a countdown stays for good, the next start says `Differs(StrangeOrder)` and trades nothing.
**The most that can be lost:** guard alive: what 40 $ moves in 3 s; machine gone: 2 $ a side at the stop, 4 $; in the gap before the stop up to the 20 $.

## 6. Faults, money first
| # | what | where | blocks |
|---|---|---|---|
| **J1** | **An entry that did not go out, or that the exchange refused with a code, stands in the record as «send» and nothing more.** Clock shut, wrong leverage (tapes), the guard's fence, -1015, -1021, a filter's code (read): no row, no event, no reason. Tape: 7 such sends in the worlds, 0 at the exchange, 7 rows `send`. Step (b) is there to count fills; these count as orders not filled. | `bot/live/src/trades.rs:182-196` (`_ => return`), `bot/src/exits.rs` `rejected` | (b) |
| **J2** | **By the page the bot never opens after the drill.** Every end of the drill or the bot fires the guard and its mark stands. Steps 6 and 7 say «start the safety program anew», not with `--clear-the-fired-mark`; between 7 and 8 nothing. Tape: the next drill «the hands do not come up», `run --live` `ALARM: Fired`. | `first-day.md:28-32` | (a2), (b) |
| **J3** | **The drill sends a refused post-only again with no pause:** 79 orders in 84 ms, 52 in 70. After 240 in 10 s our own limit says -1015 and the drill ends «DIFFERENT» for no fault of the exchange (read). | `drill.rs:864-911` | (a2) |
| **J4** | **The clock's gate is first tried with real orders.** Dry never judges it (`main.rs` gives no `clock_rtt_ms`), so (a) in Tokyo says nothing of how often it would be shut. And an offset from a trip of 4 - 5 ms is taken over a better one: its half is over the hands' 2 ms, entries are shut for a minute (read). | `engine.rs:788-806`, `slow.rs:239-250`, `hands/src/lib.rs:66` | (b) |
| **J5** | **A lot the guard sold is in no record and not in the brake.** World C, KILL with a lot open: the take of 6.4 coins is counted, the 12.9 sold by the guard are not: no `exit` row, no $ in `state.txt`. 16A.14 wants the brake to take in what a restart closes; the lots a crash sells are the losing ones. | `hands/src/lib.rs:996-1022` (`first_look`), `live/src/trades.rs` | (d) and (c) |
| J6 | Dry: bars without their last 4 ms, no post-only refusal (§ 2, 1 and 4): fewer refusals and other exits than live. Say it in `live.md`, or close the bars at 5 ms there too. | `main.rs`, `core.rs:159` | (a): the comparison only |
| J7 | A stop in the first moments: the last write and the state thread use the same `state.tmp`: 30 of 54 such stops end with code 1 «No such file», 7 of 40 with «the state is not on disk» (again on a quieter machine: 14 of 20). 0 of 30 after a TERM later, 14 of them just as a lot was sold; the file was right each time. | `live/src/live.rs:86`, `hands/src/state.rs:215`, `real.rs:209` | none |
| J8 | The guard's address is fixed, so step 3 cannot be rehearsed on a made exchange (I built it with another). | `guard/src/main.rs` | none |
| J9 | Pages: `join.md:9` gives `order_usd` 5 - 500 (20 is the most) and leaves out `size`, `deposit_usd`, `clock_rtt_ms`; `live.md:100` has the clock at most 1 s behind (60 s); a one-way account is told «by hand» where `prepare` does it (`preflight.rs:107`); `first-day.md:43` says `Differs` opens nothing until settled by hand, a flat account settles itself. | | none |

## 7. The rule book, 16A.15 - 27
**15 - 23 and 25 - 27 are done; 24 is done live, the dry form differs (J6); 19 is done with J4 open.** Nothing is missing.
Where: 15 `slow.rs` `trading()`; 16 `slow.rs:32`; 17 `settings.rs`, `preflight.rs` `own_dir`; 19 `sound.rs`; 20 `wire/src/send.rs:93`; 21 `exits.rs:53`; 22 `engine.rs` `want_past`; 23 `engine.rs:28`, `main_loop.rs:34`; 25 `stops.rs:21`; 27 `exits.rs:61-69`.
**Not checked:** a real countdown, real shapes of `symbolConfig` and `balance`; the gate in Tokyo; the size rule with the brake in force; a full disk (the guard's records).
