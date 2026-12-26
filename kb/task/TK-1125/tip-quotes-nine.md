# TK-1125 / H-586, part B: nine more days of quotes, 2 - 10 November 2026

**Result: not read yet. This commit freezes the two named readings, the predictions and the counts before any outcome of these days.**

Owner: «тардис … го» · «ключевая задача — это убрать фиксированные 5% и сделать так, чтобы палки брались либо целиком, либо не брались, ну то есть, либо не входили с лимитками там, где палка ещё летит» · «только если пробуешь не упарывайся жестко. сначала мвп собирай» · «проверь еще с ебаным шагом цены монеты».

## Data (measured)

Tardis raw messages of each coin-minute round a stick (`bookTicker`, `trade`, `depth@0ms`), kept 10 s before to 61 s after `t0`; 388 coin-days, 3 752 minute files, 0 missing, 0 unreadable. 2 014 sticks of `marks25.tsv`, all covered. LYNUSDT out. Code `looks/src/tipquotes/raw.rs`; `tip-quotes-nine/cover.tsv`, `gate.tsv`; srv `/dev/shm/tk1125-quotes/` (in memory). The raw minutes: Storage Box `tk1125-tardis-2026-11/`.

**Gate (passes, as in `tip-quotes.md` § 1):** first print of a side in a ms against the quote stamped up to the ms before: 72 - 76 of 100 at the best on each of the nine days (the five days: 64 - 77); against the quote of the print's own ms 31 - 39.

## Frozen (nothing chosen after an outcome of these days)

Rule of both: `both` < **0.244** = low, at the moment; the clock is Tokyo's (only quotes that had arrived at their recorder with the bounce print), the exchange's clock beside.

1. **The first named reading** (the brief's): live's moments (2 % back, way 5 % +) whose limit would fill; share in flight, low against the rest. **Bar:** ratio at least 1.4, band above 1.0. Seen on the three Tardis days of this very definition: **1.02 [0.54 .. 2.64]** (26.1 of 46 against 25.6 of 39); the 1.36 [0.74 .. 3.84] quoted in the brief is the low **third** (border 0.366), not the border 0.244.
2. **The second named reading** (the coordinator's, from the verifier's record): the third-of-way moments, **the price a quarter of the way beyond ours within 1 s of the send**, low against the rest, refused orders in (and out beside). Same bar. Seen: Tokyo clock 2.24 [1.64 .. 3.17] (out 2.30), exchange clock 2.13 (the verifier's figure, given back by this code).

**Counts, no outcome** (`tip-quotes-nine/nine-counts.md`, `live-blind.md`):

| reading | low | rest | the smallest ratio 80 % power shows (model) |
|---|---|---|---|
| 1, all live's moments; would fill expected about 130 / 140 (by the seen days' shares, model) | 206 | 466 | about 1.6 - 1.8 |
| 2, third-of-way moments, all | 845 | 1 100 | 1.32 - 1.39 |
| live's stored orders, filled lots a grid | 24 | 81 | a description only |

So reading 1 cannot show the bar of 1.4 reliably even on nine days; reading 2 can.

**Predictions (guess):** reading 1 about 1.0 - 1.4 with the band across 1, the bar not met; reading 2 about 1.8 - 2.3, met.
