# TK-1129 verifier: the bot's own road, 1 January 2027

**LAND `t3/tk1129-road` @ `bbb93d0361fd44ad3abc33e8a7d9353c0c6ed010`** over master `cc683640d`. No message is lost, doubled or reordered; no dry byte reaches a socket; the orders of both days are the master's. One thing is slower: with two feeds, as the program runs, the order on the **last** print of a burst of 500 leaves about 0.1 ms later, while the 1st and the 100th leave 0.16 and 0.13 ms earlier. Five sentences of the page need repair (§ 4).

- **Scope vs owner words:** «а можем поискать как сократить вдвое микросеки?» · «раз мы делаем супер бота то давай выжимать максимум» · «это же по сути hft»: three cuts in `bot/net`, marks behind a feature, two test files, a page with offers; nothing rented, no decision of the bot touched. Half the time is not reached, and the page says so.
- **Speed first:** one warm target directory, `alpha` built once and only `bot/` swapped; days three at a time, tapes side by side, timings last and alone. Blocks where another program shared the deciding core (the thread's own `schedstat`) are left out and counted.
- GC and Quality are green on exactly this head. Between `305d88795` and it only `bot/live/tests/cost.rs` changed under `bot`. Tapes: `kb/task/TK-1129/road-tapes.rs.txt`. Figures are measured unless marked; machine srv, loopback, µs.

## 1. The three cuts
| cut | attack | found |
|---|---|---|
| (a) a record at a time | head beside master on one script: messages over 1 - n records, n in one record, 1-byte pieces, padding, empty records, tickets, ping / pong, requests between, messages in the upgrade's own record; faults in the middle: close, binary, cut message, alert, new keys, torn record, false length, the other end gone. Three ciphers | 4 417 scripts, 212 990 messages, 5.88 M records, 89 338 requests: **0 faults**. Same messages, same order, one stamp a read |
| | the one difference | at an alert, new keys, a torn or too long record the head hands over what came **before** it; the master dropped it (14 023 messages in these scripts). Better, and the truth |
| (b) dry frames | every byte on the wire opened by the real key with the next number | 400 requests of 1 - 16 300 bytes on each cipher: bytes equal to the master's (848 634, 935 549, 865 640), 11 066 dry frames between them, none before the first request |
| | a request half written when its time ran out | 6 of 6 torn on both; the 4 148 whole ones before came as sent; 346 dry frames after the tear, nothing follows it on the wire |
| | what it touches | read: its own key and counter; the real number, key and mask stay; `frame` and `out` are written whole before each send. Nothing kept over 512 bytes: no dry frames until the next shorter request |
| | a print that comes during one | waits 1.6 at the middle instead of 0.8; 1 in 100 dry frames takes 25 - 38 at load 4 |
| (c) the mask | 2 197 lengths to 70 000, 8 x 8 offsets of text and frame, 2 - 8 masks | 396 416 frames: the master's bytes; unmasked octet by octet by the standard to the text |

**The probe:** off by default, no symbol of it in the release program. `cargo test --release --features probe` also rebuilds `alpha-bot-live` **with** the marks in the same target directory: build the trading program after it, or in a directory of its own.

## 2. The days
| day | sends replay / dry / live | head beside master | orders through the real connection |
|---|---|---|---|
| 28.12, 510 coins | 27 / 27 / 27 | 4 of 4 files the same | the same files; 124 requests, 408 475 answers |
| 14.04, 535 coins | 41 / 41 / 41 | 4 of 4 files the same | the same files; 172 requests, 408 594 answers |

**The page's day proves nothing about these cuts:** its live door speaks over a made link, and `Conn` is not in it. The last column is my own form: each request goes through the head's `Conn`, TLS and a socket, is opened at the other end, and the answers come back in cut records.

## 3. Timings, head beside master in turn
| the order on | n each, load | master p50 / p90 / p99 | head p50 / p90 / p99 | head - master at p50, 95 % |
|---|---|---|---|---|
| a lone print | 2 250, 1.7 - 12 | 67 / 96 / 145 | **60 / 86 / 124** | -6 (-11 .. -2) |
| 1st of 500, two feeds | 200, 13 - 18 | 282 / 336 / 615 | **121 / 162 / 207** | -161 (two clean pairs; six shared ones 421 → 147) |
| 100th, two feeds | 600, 4.3 - 5 | 367 / 504 / 973 | **242 / 325 / 581** | -125 (-157 .. -90), 6 of 6 pairs |
| last, one feed | 1 200, 4.4 - 5 | 685 / 1 080 / 2 093 | 710 / 1 069 / 1 985 | +25 (-41 .. +111): noise |
| **last, two feeds** | 1 200, 2 - 5 | 914 / 1 474 / 2 671 | **1 023 / 1 607 / 3 856** | **+109 (+40 .. +194)**, 10 of 12 pairs |

- The connection alone, 500 records waiting, 3 000 bursts: 1st 16 against 164, 100th 56 against 177, last 227 against 231. So the cut itself costs the last print nothing. My guess for the two feeds: work begins sooner, so reads are smaller and more, each with a turn over the other sockets. Not tested.
- One head block of the last print held a stall of 59 ms (master's longest 22 ms): the shared machine.

## 4. The page, sentence by sentence
Right: the stage table and burst table (recounted from the raw log), frame + seal 3.5 → 0.92, instructions, the loopback share, the machine, all four prices (Amazon's list, read again), zero copy in the ENA README, the network table and its differences.

| # | line | repair |
|---|---|---|
| R1 | road.md:51 «What is sent: the three-door day» | that day does not pass through `bot/net`; name § 2's form as the proof |
| R2 | road.md:40 «The queue in a burst: 1st print ≈ 175» | nothing stands before the 1st print. It is cold memory and one large read: in the executor's own log record 16, JSON 29, core 37, hands 18 against 1.2, 1.0, 1.5, 5.6 |
| R3 | road.md:34, and «last unchanged» on the card | one feed only; two feeds, as the program runs: 914 → 1 023 |
| R4 | road.md:27 «a lone print 57» | true for a print every 0.25 ms. Head, whole / ours: 0.25 ms 47 / 9; 2 ms 73 / 15; 10 ms 92 / 29. On 28.12 a print came every 1.7 ms on average |
| R5 | TK-1129.md:65 «the one cut left over 1 µs» | § 5 has more |

## 5. Cuts above 1 µs the page missed (gains are estimates)
| for | cut | gain | from |
|---|---|---|---|
| lone | a dry print through record, JSON and core between prints, as the dry frame does for the send; no state may change | 5 at 2 ms of silence, 17 at 10 ms | R4's stages |
| lone | read the feed's sockets between each of the hands' three, not once a turn | ≈ 1.5 | a turn of 5, half waited |
| 1st | read at most 16 KB at a time | to 70 | bare socket, 118 KB waiting: first read back after 57 against 130 |
| last | empty the first feed before the second's copies, or the second feed on its own core | to 300 | one feed 710, two 1 023 |
| last | open and parse on a second core, judge on the first | to 200 | the connection alone is 227 of 710 |
| last | 500 prints warm are ≈ 425 by the page's 0.85 each, the road shows 710: split the other ≈ 285 first | unknown | § 3 |

## 6. Small, blocks nothing
- N1 `bot/live/src/engine.rs:784`: a fresh connection whose first print and an alert come in one read now replaces the living one, though it is dead; the next read drops it. Ask for `r.is_ok()` too. The master did so at a close frame only.
- N2 Messages that come in the same read as the upgrade's answer wait for the next bytes, and are lost if none come. In the master too; it concerns the account's stream.

**Not checked:** a real network card, the exchange itself, `--spin` off, the cause of the slower last print; the clean pairs of the 1st print are two.
