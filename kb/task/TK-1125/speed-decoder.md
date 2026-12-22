# TK-1125 speed: L3 the lean day decoder, L7 the window features (plan: critic record 2026-12-22, engine speed)

Branch `t3/tk1125-speed-decoder`. Equality: `docs/research/reviews/tk1125-equiv-2026-12-22-speed-decoder.md`.

## Measured (srv, 8 cores, NOT quiet: load 9 - 14 from other jobs)
The stored 4-cell dump, 8 threads, engine lock held; base and new alternate. Decode = sum of `decode_s` over the three blocks (thread-s).

| session (new binary) | round | wall base -> new, s | decode base -> new, thread-s |
|---|---|---|---|
| L3 only (1b03c275) | 1 | 52.1 -> 36.2 | 175.3 -> 107.0 |
| L3 only | 2 | 33.1 -> 21.6 | 112.8 -> 60.8 |
| L3 + L7 (74430b34) | 1 | 24.4 -> 24.3 | 83.0 -> 60.1 |
| L3 + L7 | 2 | 36.1 -> 31.2 | 118.7 -> 89.1 |
| mean of 4 | | 36.4 -> 28.3 (-22 %) | 122.5 -> 79.3 (-35 %) |

One-thread Equiv probes (both binaries side by side, L3 + L7): j 171.5 -> 159.0 s, stop 221.3 -> 217.0 s, macd 100.0 -> 94.1 s, macd2 93.9 -> 89.7 s (-2 ... -7 %).

`roll` alone (rustc bench on srv, 11 000 values): 25 - 53 ns a value -> 5.7 - 12.2 ns, 3.8 - 6.5 times. Its effect on a whole pass is not measured: the load noise is larger.

## Not done
- The plan's model for decode (-60 ... -75 %) is not reached: measured -35 %. Left in the decode stage: zstd, the varints and the slice copies (not profiled).
- L7 `QuarterGrid`: unchanged. Skipping the index in a one-phase pass is a change of `driver.rs`, which the parallel speed branches edit.
- A quiet-machine timing.
