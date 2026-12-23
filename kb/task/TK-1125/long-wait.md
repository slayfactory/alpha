# The hold of the order after the signal (H-528 = PS-1531)

Page: `long-wait-draft.md` (branch `t3/tk1125-records-5`). Branch `t3/tk1125-long-wait`. Owner: «попробуй повводить различные задержки от сигнала до входа / посмотри все вообще сделки, сколько времени от сигнала до входа у всех. поделай выводы сообщи результат»; made exact: the delay is from the signal to the order.

## State

- Key: `hd=<ms>` in `flight_fill` (`src/wickentry/blow.rs`; the page calls it `bh`, which the engine already uses for the side state). Tests in `blow_tests.rs`. Commit `ab17de99d`.
- Engine pass: `tools/p42/tk1125/hold/run.sh` (srv `/data/tk1125/hold/`, binary `alpha-wickentry-hd`), cells 1504 and 3000 + ms.
- Reader: `book hold` (`src/wickentry/book/hold.rs`): rows 1, 2, 3, 3b, 4, the hold-16 gate, six lots beside the tape.

## Next

1. srv build of the key (rbuild), then `run.sh` under the engine lock; gate 1504 = `thin-window/run-db`.
2. `book walk --beyond-after` over the nine cells (missing hour files into a /dev/shm overlay of the book store); `book hold` with `--gate-run /data/tk1125/delay/run/p*`; reader gate: hold 0 on the walk without the flag = 1 000 $ fine step (`delay-curve.md`).
3. Tables to `long-wait/`, this note, CI, report to the coordinator.
4. Row 5 (market entry after the signal): no key of the engine gives it on our side of the blow (`bs=f` is the other side, at the blow or its break); the row is dropped.
