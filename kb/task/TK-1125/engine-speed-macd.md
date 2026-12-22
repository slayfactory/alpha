# TK-1125 engine speed L1: the MACD exit shares its series (2026-12-22)

Owner words: «прокачать движок так чтобы все считалось супер быстро» · «скорость аксиома» · «ну вот мы сейчас изучаем ТОЛЬКО макди стратегию с импульсами».
Plan: `docs/research/reviews/tk1125-critic-2026-12-22-engine-speed-plan.md` § 2 L1 (branch `t3/tk1125-engine-speed-plan`). Equiv: `docs/research/reviews/tk1125-equiv-2026-12-22-speed-macd.md`.

## Done
- a: `each_bar` divides only for the print that passes the bar's end.
- b: one histogram series per (first warm-up print, fast, slow, signal, bar ms, offset ms) per window, kept in `WalkMemo`, extended as far as a lot asks; bars before the fill's bar minus 2 are warmed, not kept.
- c: not done. After a + b the whole of `macd_exit_memo` (excursion, first pullback and stop search included) is 1.4 % of the samples (was 44.6 %), so c's ceiling on this pass is 1.4 %. Not measured: a pass of `mx=1` cells with a stop, where the stop search scans the tape in `macd_exit`.

## Measured
57-cell pass `bar100/main/H-J-p0`, 8 threads, base 1b081a429 against 00f6ff70f, both files (`fills.tsv`, `book.tsv`) equal to the stored ones, 16 of 16 pass files equal. The machine was NOT quiet (other executors' builds and passes), so the walls carry that noise.

| run | load 1 min at start | base wall s | head wall s | base `cell` thread-s | head `cell` thread-s |
|---|---|---|---|---|---|
| set 1, round 1 | 3.4 / 10.2 | 81.6 | 57.3 | 288.2 | 52.7 |
| set 1, round 2 | 12.6 / 12.6 | 95.5 | 46.8 | 357.6 | 40.6 |
| set 2, round 1 | 14.2 / 15.5 | 84.9 | 39.2 | 323.9 | 35.0 |
| set 2, round 2 | 13.2 / 11.5 | 57.9 | 42.8 | 183.0 | 40.4 |

- `cell` stage: 5 - 9x less. Wall: 1.4 - 2.2x less.
- Other stages (decode 76 - 147, tape arrays 28 - 56, filter 8 - 17 thread-s) are not touched; they moved with the load.
- RSS peak 5.7 - 5.8 GB base, 4.6 - 5.4 GB head.
- The merged head 696e0997f was not re-timed (the H-465 fixes do not touch the shared path).

## Next
- L2 (marks), L3 (decoder), `QuarterGrid::build` / `roll` are now the top of the profile (`PortSeries::span` 11 %, `read_day_file` 11 %, `QuarterGrid::build` 11 %).
