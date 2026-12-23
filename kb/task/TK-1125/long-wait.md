# The hold of the order after the signal (H-528 = PS-1531)

Page: `long-wait-draft.md` (branch `t3/tk1125-records-5`). Branch `t3/tk1125-long-wait`. Owner: «попробуй повводить различные задержки от сигнала до входа / посмотри все вообще сделки, сколько времени от сигнала до входа у всех. поделай выводы сообщи результат»; made exact: the delay is from the signal to the order.

## State

- Key: `hd=<ms>` in `flight_fill` (`src/wickentry/blow.rs`; the page calls it `bh`, which the engine already uses for the side state). Tests in `blow_tests.rs`. Commit `ab17de99d`.
- Engine pass: `tools/p42/tk1125/hold/run.sh` (srv `/data/tk1125/hold/`, binary `alpha-wickentry-hd`), cells 1504, 3000 + ms (holds), 1808 - 1840 and 9060 - 9602 (network).
- Reader: `book hold` (`src/wickentry/book/hold.rs`): rows 1, 2, 3, 3b, 4, the hold-16 gate, six lots beside the tape.

## The network's delay (amendment 1, `long-wait-amendment-1.md`): where a late picture is not f + o

Owner: «и еще попробуй сэмулировать задержку на сигнал уже сетевую. посмотреть как будет изменяться стратегия». Cells: `bf` = `ml` = d (4, 8, 12, 20, 40, 60, 100, 200, 300, 500), one leg alone at 100. Read in `blow.rs`:

- Signal, entry, cancel by the MACD's end, stop and MACD exit: a print seen f late and an order flying o reach the exchange d = f + o after the print. Same.
- MACD bars are by event time; the robot computes the same bars f later. Same.
- News of a fill: the stop is watched from the fill's own print; live the news comes by the private stream, not the late market data, and the stop fires at the later of the two, both within d. Same.
- News of a rejection is NOT the same: the engine tells the robot `bf` = d after the arrival (live: the reply is not late by the market data), and the resend reads every print up to that moment, f ms newer than a late picture shows. Not mended; the lots it touches are counted per cell (`lots_after_reject`).
- Quiet time `bq` counts from blow print to blow print: both late by the same f. Same.
- The prints cap of the second (`fc=100`) is the exchange's side, not the robot's sight. Same.

## Zone pause (amendment 2, `zone-pause-amendment-2.md`): row 7

Owner: «у нас началась зона сигнала. в зоне сигнала эмулируем какую то задержку / и внутри зоны сигнала будет какой то пик. на этот пик и ставим лиситку».

Engine turn: unit `tk1125-zone` (the coordinator's run, binary `f5bb494f`, stored `bd` form), four gates `gate1504 equal`. Walk with `--beyond-after`, then `book hold --cell zone:d:id`. Seen days 1 Oct - 18 Dec 2026, mean of four grids, one 500 $ deposit a grid. All tables: `long-wait/zone-tables.md` (fine step and every contract), `long-wait/zone-*.tsv`.

Fine step:

| d ms | $ (% of 500) | dd $ | trades | won % | long / short $ | in book / refused / filled | peak at send was the last |
|---|---|---|---|---|---|---|---|
| live 1504 (bounce 2 %) | 1009 (202) | 52 | 406 | 57 | 545 / 464 | 880 / 0 / 413 | 0.29 |
| 0 | 528 (106) | 72 | 496 | 47 | 163 / 365 | 684 / 274 / 505 | 0.09 |
| 50 | 44 (9) | 199 | 410 | 44 | 77 / -33 | 946 / 11 / 418 | 0.41 |
| 100 | 71 (14) | 168 | 393 | 45 | 133 / -62 | 947 / 10 / 400 | 0.43 |
| 250 | 68 (14) | 146 | 377 | 45 | 143 / -75 | 953 / 4 / 384 | 0.44 |
| 500 | 223 (45) | 95 | 352 | 48 | 182 / 40 | 954 / 1 / 356 | 0.46 |
| 1000 | 164 (33) | 107 | 308 | 49 | 152 / 12 | 951 / 4 / 309 | 0.49 |
| 2000 | 134 (27) | 76 | 250 | 50 | 150 / -16 | 948 / 3 / 250 | 0.52 |
| 3000 | 15 (3) | 127 | 187 | 48 | 102 / -87 | 936 / 0 / 187 | 0.55 |
| 5000 | -8 (-2) | 46 | 106 | 48 | 58 / -66 | 774 / 1 / 106 | 0.57 |
| 10000 | 23 (5) | 26 | 47 | 51 | -2 / 25 | 136 / 3 / 47 | 0.39 |
| 1000, life 30 s | 75 (15) | 176 | 441 | 47 | 33 / 43 | 952 / 4 / 443 | 0.49 |
| 3000, life 30 s | -134 (-27) | 233 | 378 | 44 | -23 / -112 | 953 / 0 / 378 | 0.55 |
| 10000, life 30 s | -235 (-47) | 304 | 292 | 42 | -151 / -84 | 949 / 3 / 292 | 0.65 |

- Paired difference against live: every zone row's band lies wholly below zero, fine step and every contract. The nearest is d = 0: -481 $ (-921 .. -77) fine, -1223 $ (-2060 .. -472) every contract.
- At the drawdown of the live rule no zone row stands above 387 $ (d = 0); live 1009 $.
- 13 zone cells = 13 tries, seen days.
- Engine's form: one try; an order whose price is already passed at arrival is refused (post-only), `rejected_sends` of the live rule are its own resends.

## Next

1. srv build of the key (rbuild), then `run.sh` under the engine lock; gate 1504 = `thin-window/run-db`.
2. `book walk --beyond-after` over the nine cells (missing hour files into a /dev/shm overlay of the book store); `book hold` with `--gate-run /data/tk1125/delay/run/p*`; reader gate: hold 0 on the walk without the flag = 1 000 $ fine step (`delay-curve.md`).
3. Tables to `long-wait/`, this note, CI, report to the coordinator.
4. Row 5 (market entry after the signal): no key of the engine gives it on our side of the blow (`bs=f` is the other side, at the blow or its break); the row is dropped.
