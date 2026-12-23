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

## Next

1. srv build of the key (rbuild), then `run.sh` under the engine lock; gate 1504 = `thin-window/run-db`.
2. `book walk --beyond-after` over the nine cells (missing hour files into a /dev/shm overlay of the book store); `book hold` with `--gate-run /data/tk1125/delay/run/p*`; reader gate: hold 0 on the walk without the flag = 1 000 $ fine step (`delay-curve.md`).
3. Tables to `long-wait/`, this note, CI, report to the coordinator.
4. Row 5 (market entry after the signal): no key of the engine gives it on our side of the blow (`bs=f` is the other side, at the blow or its break); the row is dropped.
