# TK-1125: the robot's own work, from a `@trade` frame to the order's bytes (bench, 31.12.2026)

Owner: «Как ты будешь делать его невероятно быстрым. Супер быстрым» · «брат у нас конвенция скорости. все долэно быть на раст».

**One order, from the kernel's receive stamp to the return of the socket write: tens to a few hundred µs at 50 - 99 of 100, not ms** (measured, a quiet srv, loopback, busy-polling pinned thread; 1 frame in 500 answered). The worst of 1 000 in a burst does reach ms (second row). A bench, not the robot: no key, no exchange, no order.

| total, µs at 50 / 99 / 99.9 of 100 | session (no signature) | HMAC-SHA256 | Ed25519 per order |
|---|---|---|---|
| 1 frame in 500 answered: 40 orders a second (n 1 606, no 99.9) | 41 / 125 | 61 / 192 | 152 / 338 |
| 1 frame in 7 answered (n 114 703, the brief's sample) | 29 / 243 / 1 082 | 30 / 93 / 182 | 132 / 26 370 / 62 624 |
| the same, usual async runtime (tokio, unpinned) | 93 / 1 085 / 3 392 | 101 / 1 580 / 3 810 | 654 / 60 411 / 70 278 |
| server at full speed, busy-poll | 22 / 75 / 299 | 26 / 95 / 3 519 | queue: 136 000 at 50 |

Ed25519's tail at 1 in 7 is the bench's own order rate (about 2 900 signatures a second, in bursts), not a robot's. A robot sends far less often than even 40 a second, with colder caches: **not measured**; from 1 in 7 to 1 in 500 the 50 rose from 29 to 41 µs (session) and from 30 to 61 (HMAC).

**Left of the 1.3 ms** (`launch.md`, in a crowd), at 99 of 100, 1 in 500: session 1 175 µs, HMAC 1 108, Ed25519 962.

## Stages (session, 1 in 7, ns)

| stage | 50 | 99 | 99.9 | share of the sum of the 50s |
|---|---|---|---|---|
| **socket write** (kernel TCP send) | 11 831 | 48 181 | 151 144 | **45 %** |
| socket → read returns (wake-up, copy) | 8 607 | 88 205 | 564 186 | 32 % |
| TLS decrypt of what was read | 2 768 | 40 912 | 248 155 | 10 % |
| TLS encrypt | 1 681 | 4 557 | 16 505 | 6 % |
| order text | 759 | 2 006 | 11 394 | 3 % |
| frame → trade | 485 | 1 544 | 9 476 | 2 % |
| WebSocket mask | 164 | 403 | 1 777 | 1 % |
| trade → decision | 126 | 1 083 | 3 056 | 0 % |
| wait behind earlier frames of the read | 90 | 43 450 | 538 983 | 0 % |

- **Largest stage: the socket write**, the kernel's, then the wake-up: 77 % together. On loopback the write also delivers to the receiver; a real card was **not measured**.
- **Largest of our own stages:** TLS decrypt (2.8 µs); parse + decision + text + mask are 1.5 µs together. At 1 in 500 the write is 51 %, the wake-up 20 %, and of our own TLS encrypt (4.1 µs) is the largest; the other four are 4.1 µs together. With a signature per order it is the signature, text included: HMAC 2.6 - 12 µs, Ed25519 47 - 95 µs (alone - at 1 in 500).
- So the key: a session logged on once, no signature per order. Binance's `session.logon` takes an Ed25519 key only: «Only Ed25519 keys are supported for this feature» ([WebSocket API, authentication request](https://developers.binance.com/en/docs/products/derivatives-trading-usds-futures/websocket-api-general-info.md), read 31.12.2026).

## Parts alone (ns at 50 / 99 / 99.9)

| part | ns | allocations per event |
|---|---|---|
| 1. frame → trade, hand parser (12.9 M frames) | 277 / 648 / 2 911 | 0 |
| 1. frame → trade, `serde_json`, borrowed fields (equal on every frame) | 884 / 2 485 / 11 126 | 0 |
| 2. trade → decision (12.9 M events, 517 coins; 130 blows, 129 sends) | 39 / 426 / 891 | 0 |
| 3. order text, signed form (377 bytes) / session (222 bytes) | 167 / 429 / 1 501 and 243 / 398 / 740 | 0 |
| 3. text + HMAC-SHA256 | 2 635 / 6 072 / 16 950 | 0 |
| 3. text + Ed25519 (`ring`) | 46 872 / 111 724 / 174 699 | 0 |
| 3. WebSocket mask | 13 - 39 / 63 - 109 / 239 - 418 | 0 |
| 3. TLS 1.3 record, AES-128-GCM (`rustls`) | 434 - 581 / 824 - 932 / 3 416 - 3 474 | 1 |

## What was run

- Data: the tick store, 4 December 2026, the busiest hour (23 UTC), 517 coins (5 with non-ASCII names left out), 12 929 580 prints, frames of 160 bytes rebuilt in tape order. The busiest second: 20 073 prints, played 40 times at the true pace.
- **The store holds aggregate trades; raw `@trade` sends more messages for the same tape**, so bursts and queues live are larger. By how much: not counted.
- The decision keeps: the print 1 s back, the 5 % blow, the extreme, the 2 % bounce of `spec.md` 4.2 (v10 then), MACD 6/52/21 and 12/104/42 on 0.25-s bars, one blow a minute; integers only. Left out: coin list, price step, size, book, refusal, order life by MACD, the 1-ms silence timer, stop, take, exit. It was not compared with the engine.
- The repeated second holds no bounce: the loopback orders are forced on every Nth frame.
- Machine: srv, Xeon E5-2699 v4, 2.2 GHz. Bot on one pinned core; the bench's sender and drain took two more (the brief said one or two). No engine run. Quiet: under 8 % busy for a minute before the start, 12 - 30 % through the run, the bench's own up to three cores of eight in it.
- The kernel's stamp is that of the last bytes a read brought, so a frame that queued in the kernel looks younger than it is. From the sender's write instead (in the log): session, 1 in 7, 37 / 431 / 1 939 µs; HMAC 37 / 121 / 241.
- Not in the figures: the network card, the exchange, the news of the fill, the wait for the millisecond's end (counted in the road already), more than one connection.
- One quiet run is in the tables; an earlier one (its log is not kept) agrees at 50 (session 25, HMAC 30 µs) and differs at 99 by up to 2.6 times. Read 99 and 99.9 as an order of size.

## A cheaper cloud machine (2 shared cores)

Not run: a spinning thread takes one of the two cores whole and a shared core can be taken away for ms (a guess); when other jobs held srv (60 - 85 % busy by the writer's note; the log has only the load average, 3.7 of 8 at its end), HMAC 1 in 7 stayed at 37 µs at 50 but rose to 1.8 ms at 99 and 11.8 ms at 99.9 (`run-loaded.log`).

## Files

Code: tag `archive/tk1125-robot-speed`, `tools/p42/tk1125/robot-speed/`, not on master: its parser, TLS and order text live on in `bot/live` and `bot/wire` (`sh srv.sh build`, `sh srv.sh run`; outside the workspace, so CI does not build it; `clippy` is not on srv, **not linted**). Logs: `robot-speed/run-quiet.log`, `robot-speed/run-loaded.log`.
