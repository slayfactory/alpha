# TK-1125 / H-586, part B: nine more days of quotes, 2 - 10 November 2026

**Result (measured, nine new days): a low mark says the price will go on through ours after the send (1.96 [1.64 .. 2.34] times as often within 1 s, bar met). It does not say our fill is bad: the first bar is not met. That among the fills the low mark flies less (32 against 46 of 100, 0.70 [0.52 .. 0.96]) holds by Tokyo's clock at live's moments only, not by the other clocks or moments.** Freeze: 61e2419f1, before any outcome.

Owner: «тардис … го» · «ключевая задача — это убрать фиксированные 5% и сделать так, чтобы палки брались либо целиком, либо не брались, ну то есть, либо не входили с лимитками там, где палка ещё летит» · «только если пробуешь не упарывайся жестко. сначала мвп собирай» · «проверь еще с ебаным шагом цены монеты».

## Data (measured)

Tardis raw messages of each coin-minute round a stick (`bookTicker`, `trade`, `depth@0ms`), kept 10 s before to 61 s after `t0`; 388 coin-days, 3 752 minute files, 0 missing, 0 unreadable. 2 014 sticks of `marks25.tsv`, all covered. LYNUSDT out. Code `looks/src/tipquotes/raw.rs`; `tip-quotes-nine/cover.tsv`, `gate.tsv`; The cut quotes are removed from srv; only the raw minutes are kept: Storage Box `tk1125-tardis-2026-11/`.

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

## Reading (`tip-quotes-nine/nine.tsv`, `nine-beyond.md`, `nine-fast.md`, `live.md`)

Tokyo's clock; low = `both` < 0.244.

| reading 1: live's moments that would fill, share in flight | low (n) | rest (n) | low / rest [95 %] |
|---|---|---|---|
| all (**named**) | 32.3 (133) | 46.2 (143) | **0.70 [0.52 .. 0.96]** |
| long | 38.6 (70) | 45.0 (80) | 0.86 [0.61 .. 1.16] |
| short | 25.4 (63) | 47.6 (63) | 0.53 [0.33 .. 0.97] |
| fine step (< 0.01 %) | 31.1 (61) | 44.3 (70) | 0.70 [0.43 .. 1.21] |
| coarse step | 33.3 (72) | 47.9 (73) | 0.70 [0.47 .. 1.16] |
| exchange clock, all | 38.1 (97) | 40.2 (179) | 0.95 [0.64 .. 1.43] |
| all moments, filled or not | 26.7 (206) | 24.2 (466) | 1.10 [0.81 .. 1.54] |

| reading 2: third-of-way, a quarter beyond ours within 1 s | low (n) | rest (n) | low / rest [95 %] |
|---|---|---|---|
| all (**named**) | 31.1 (845) | 15.9 (1 100) | **1.96 [1.64 .. 2.34]** |
| refused orders out | 22.3 (718) | 10.3 (1 017) | 2.16 [1.76 .. 2.69] |
| long / short | 33.7 / 28.1 | 17.6 / 13.7 | 1.91 / 2.05 |
| fine / coarse step | 32.9 / 29.8 | 18.2 / 14.2 | 1.81 / 2.09 |
| exchange clock | 39.2 (612) | 14.8 (1 335) | 2.64 [2.26 .. 3.10] |

- Reading 2 by day: above 1 on all nine (1.06 .. 3.14), the band above 1.0 on six.
- Beside (not named): live's moments, within 1 s, 22.3 vs 6.4 (3.47 [2.36 .. 5.48]; refused out 4.66). Third-of-way moments in flight as first defined: would fill 1.14 [0.98 .. 1.32], all 1.22 [1.06 .. 1.41].
- **Why the two point apart:** a low mark fills far more often (133 of 206 against 143 of 466), so a low send goes into flight more often per send (21 against 14 of 100), but less often per fill. Money is made and lost on fills.
- **The turned sign hangs on one clock and one kind of moment** (the verifier): by the exchange's clock 0.95 [0.65 .. 1.44], 4 ms older 0.96, at third-of-way moments 1.14 [0.99 .. 1.32]; refused orders out 0.69 [0.47 .. 0.98].
- **Live's stored orders** (a grid, 105 filled; a description, resting on few coin-days): the rule leaves out 24 filled lots, +17.2 R, 6 stops within 1 s, and keeps 81, +13.4 R, 27.5 stops. By the own blow start and the engine's fill (the verifier): 25 lots, +16 R [+3 .. +29], 14 coin-days, without the best five +1 R; on the fine step 3 lots, +1 R of +5.
- **These days' orders were not unseen:** H-587 (`return-speed.md`, prints alone) had read live's orders of 2 - 10 Nov 15 minutes before this freeze. The quotes and the moments of all sticks had not been read.
- **The five days' «4 ms older» split is gone on quotes too:** stopped within 1 s 32 of 100 on both sides (76 of 240 and 58 of 180 lots, four grids), against 37 and 0 stops before. (The last two headings of `live.md` name five days by the code's fixed text; their rows are 2 - 10 Nov.)
- Predictions: reading 1 guessed 1.0 - 1.4, it came below 1; reading 2 guessed 1.8 - 2.3, it came 1.96.

## Ages at the send, counts only (`tip-quotes-nine/late.md`)

| age of the last change at the send, ms: half / 90 % | live's sends (297), exchange clock | Tokyo, arrived | all sticks' moments (672), exchange | Tokyo |
|---|---|---|---|---|
| the whole book (`depth@0ms`) | 17 / 39 | 21 / 48 | 15 / 28 | 19 / 34 |
| the best quotes | 0 / 0 | 3.5 / 8.3 | 0 / 0 | 3.7 / 16 |

The exchange-clock «0» is the print's own ms, which the gate shows has already moved past the print. At the send a machine knows a whole book about 20 ms old.

## Not checked

Money of any rule built on the price going on (a limit set deeper at a low mark was not replayed); depth levels beyond the best; a second witness of Tardis' arrival times.

## Development paths

1. **What works:** the mark foretells how far the price goes after the send. Use it where to stand, not whether to stand: at a low mark a limit a quarter of the way further. Not counted.
2. The whole book is ~20 ms old at the send: its levels may say how hollow the side is, the same question as before the print.

