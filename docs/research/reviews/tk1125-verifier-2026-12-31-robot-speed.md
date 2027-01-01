# TK-1125, verifier: the bench of the robot's own work @ 4e9e86265 (branch `t3/tk1125-robot-speed`)

**The figures stand; eleven places of the text over them were changed** (one commit, the page only). Every figure of the page's three tables was read against `run-quiet.log`: all equal, the shares and the 1 300 µs less the 99 too. GC and Quality of 4e9e86265 are green, but CI does not build the crate; the code was read, not run.

Changed on the page:
1. «not ms» holds at 50 - 99 of 100, quiet machine, 1 frame in 500: the worst of 1 000 in a burst is 1 082 µs.
2. «As rare as a robot's» was 40 orders a second. A robot sends far less often; the way from 1 in 7 to 1 in 500 made the 50 worse (29 → 41, 30 → 61 µs), so a truly rare order is likely slower still: not measured.
3. The signature: HMAC 2.6 - 12 µs, not «about 3» (11.8 at 1 in 500, as Ed25519's 95 already was); at 1 in 500 the largest stage of our own is the TLS encrypt.
4. The kernel's stamp is that of the last bytes of a read; from the sender's write the log has 37 / 431 / 1 939 µs against 29 / 243 / 1 082.
5. «All of it the bench», «60 - 85 % busy» and «an earlier run» have nothing in the stored logs: said so.
6. `session.logon` takes Ed25519 only: **settled**, [Binance's page](https://developers.binance.com/en/docs/products/derivatives-trading-usds-futures/websocket-api-general-info.md), «Only Ed25519 keys are supported for this feature».
7. `spec-v10.md` is `spec.md` now.

Said already and right: no card, no exchange, one connection, the raw `@trade` sends more than the store's prints (how much: not counted), a lean decision not compared with the engine, not linted.

What follows from it: the order's text is 3 % of the way, the kernel's write and the wake-up 77 %; the next lever is the socket and the card, not the text.

**Not checked:** the bench was not run again; the frames' likeness to live `@trade` frames.

Scope vs owner words: «Супер быстрым» - a measurement of where the time goes, no more.
Speed first: n/a - nothing ran, two logs and the code were read.

LAND t3/tk1125-robot-speed c6e42cfea7eb8bd9f62aac900396ab99c627ad1e (the repaired page; the head adds this record only)
