# TK-1125 / H-586: best bid and ask by the millisecond at the tip of a stick

**Result (measured, seen days): two questions, two answers. The named mark does not part the bad fills from the good ones (below the bar on the four days and on 9 Dec). It does tell whether the price goes on through our price after the send, and whether a post-only order is refused.**

The second question (the verifier's recount, `docs/research/reviews/tk1125-verifier-2026-12-26-tip-quotes.md`; chosen after this reading, so a reading and not a registered result), all moments, under 0.244 against the rest, of 100:

| the price a quarter of the way beyond ours, third of the way | under 0.244 | rest | ratio [95 %] | 9 Dec |
|---|---|---|---|---|
| within 1 s of the send | 33.8 | 15.9 | 2.13 [1.64 .. 2.83] | 3.69 |
| within 5 s | 39.0 | 25.1 | 1.55 [1.20 .. 1.93] | 2.22 |
| the order refused (last print beyond ours at the arrival) | 18.5 | 6.3 | 2.93 [1.93 .. 4.45] | |

| named mark `both` at the send, third-of-way moments whose limit would fill | low third (predicted to fly) | middle | high | low / rest |
|---|---|---|---|---|
| 1 Oct, 1 Nov, 1 Dec, 8 Dec: share in flight, of 100 (n 177 / 171 / 76) | 43.5 [35.2 .. 51.1] | 45.0 [37.2 .. 52.5] | 55.3 [44.6 .. 65.9] | **0.90 [0.70 .. 1.11]** |
| 9 Dec, the frozen borders (n 26 / 23 / 16) | 50.0 [33.3 .. 70.0] | 60.9 [44.4 .. 75.0] | 68.8 [42.9 .. 87.5] | 0.78 [0.52 .. 1.17] |

- **«Would fill» holds orders a post-only exchange refuses:** 95 of the 424 third-of-way fills and 22 of live's 122. Without them low / rest is **0.71 [0.47 .. 0.94]** (9 Dec 0.59 [0.24 .. 1.29], live's 1.03 [0.52 .. 1.90]): for filled limits the «no» is firmer.
- All moments, would fill or not: 32.7 / 31.5 / 29.5, low / rest 1.07 [0.87 .. 1.30]; 9 Dec 39.2 / 33.3 / 37.8, 1.11 [0.72 .. 1.71].
- Live's moments (2 % back, way 5 % +): would fill 27.4 / 31.2 / 8.3 (n 62 / 48 / 12), 1.03 [0.46 .. 2.18].
- **What these days could show:** at the third-of-way moments a ratio of about 1.4 or more (80 % power, model; 1.30 has about 60 %); put without a model, the upper end of the band is 1.11. Live's moments: only from about 2.0; live's own orders: nothing short of the bar itself (11 filled lots left out a grid).
- **The price step** (the owner: «проверь еще с ебаным шагом цены монеты»): the mark is not the step (rank corr. -0.03); fine step 44.2 vs 49.2 for the rest (0.90 [0.63 .. 1.18]), coarse 0.91 [0.64 .. 1.21]; long 0.89, short 0.91; the step itself as a mark 45.7 / 47.4 / 45.6.
- One thing that looked strong (the clock 4 ms older on live's lots) is mostly the speed of the return, which the prints alone show too: section 5.

Owner: «а почему у нас такие данные?» · «ключевая задача — это убрать фиксированные 5% и сделать так, чтобы палки брались либо целиком, либо не брались, ну то есть, либо не входили с лимитками там, где палка ещё летит» · «только если пробуешь не упарывайся жестко. сначала мвп собирай» · «проверь еще с ебаным шагом цены монеты».

**Thesis** (it joins the two questions above into one; they parted). At the tip a print 2 % back is often one sale at a hollow book, not a return: if both best quotes came back the stick is over, if only the print did it still flies. False if the share in flight is the same in all thirds of the mark.

Code `looks/src/tipquotes/` (`alpha-look tip-quotes`), driver `tools/p42/tk1125/tip_quotes.sh`, tables `tip-quotes/`. The cut quotes of these days are removed from srv (rebuilt by the driver from the free files); only the raw minutes of 2 - 10 Nov are kept. No engine run, no money rule.

## 1. Quotes (measured)

1 Oct, 1 Nov, 1 Dec: Tardis free first-of-month `book_ticker` and `trades` (124 coin-days, none missing). 8 and 9 Dec: our recording (`book*.tsv.zst`). Kept: 60 s each side of each stick of `marks25.tsv`; LYNUSDT out, all other contracts are crypto (exchangeInfo `underlyingType`).

| day | sticks | covered | lost to a silence of the shard > 1 s | no quotes |
|---|---|---|---|---|
| 1 Oct | 213 | 213 | 0 | 0 |
| 1 Nov | 178 | 178 | 0 | 0 |
| 1 Dec | 259 | 259 | 0 | 0 |
| 8 Dec (recording ends 21:52) | 313 | 301 | 10 | 2 |
| 9 Dec (00:11 - 13:37) | 216 | 158 | 28 | 30 |

**Gate: the clocks meet at the quote stamped before the print's ms.** First print of each side in each ms, +-5 s of `t0`, share of 100 at / inside / beyond the best (`tip-quotes/gate.tsv`, all lags -20 ... +20 ms):

| day | quote up to the ms before | quote up to the print's own ms | 2 ms older |
|---|---|---|---|
| 1 Oct | 66 / 17 / 17 | 38 / 52 / 10 | 45 / 27 / 28 |
| 1 Nov | 64 / 18 / 18 | 39 / 50 / 10 | 45 / 28 / 27 |
| 1 Dec | 67 / 17 / 16 | 42 / 49 / 9 | 47 / 26 / 26 |
| 8 Dec | 77 / 11 / 12 | 30 / 61 / 9 | 53 / 23 / 24 |
| 9 Dec | 75 / 12 / 14 | 34 / 57 / 9 | 54 / 23 / 23 |

Read: the book of the print's own ms has already moved (the print looks "inside"), so the brief's clock «quotes with exchange time at or before the send's ms» sees the book **after** the print that sends. A machine cannot know that book at the send; the Tokyo clock and the 4 ms older reading are the honest ones.

## 2. Marks at the send, blind

Moments: the first print back from the running extreme (a) by 2 %, way 5 % and more ("live's", moment 2), (b) by a third of the way, no less than 0.5 % ("third", moment 3). One of each per stick. Full counts, percentiles (fifths = p20 ... p80), correlations: `tip-quotes/blind.md`.

| | live's (2 %) | third of the way |
|---|---|---|
| moments, four days | 303 | 925 |
| moments, 9 Dec | 51 | 150 |
| fine step (< 0.01 %), four days | 145 | 438 |
| `both`: median; borders of its thirds | 0.59; 0.366 / 0.842 | 0.44; 0.244 / 0.666 |
| `both`: rank corr. with the way / with the price step | 0.02 / 0.02 | 0.20 / -0.03 |
| `both`, seen 4 ms older: rank corr. with the clock-0 value | 0.76 | 0.71 |
| `both` by Tokyo's clock (three days): another third | 46 of 204 | 191 of 633 |

- At 190 of the 925 third-of-way moments the middle had not come back at all (`both` = 0 or less): only the print had.
- The mark is not the price step: rank corr. -0.03.
- **The Tokyo clock changes the named mark**: at the third-of-way moments it is the same number in 206 of 633, in another third in 191, rank corr. 0.75, median 0.45 -> 0.40. Reading (2) as the brief asks: only quotes whose `local_timestamp` is at or before the arrival (`trades` file) of the bounce print itself. 8 and 9 Dec have exchange time alone.

**Frozen rule (before any outcome):** skip the send when `both` < **0.244** (clock of the brief). It is the lower third at the third-of-way moments of the four days; the same number is applied to live's moments. One border, no other choice later. The named mark's worst third is the lowest one, named now.

**Prediction (guess):** the lower third flies more than the rest, about 1.1 - 1.3 times, under the bar of 1.4; on the fine step no different.

**Bar (the brief's):** over 53 of 100 of live's orders left out die within 1 s, or the share in flight in the worst third is at least 1.4 times the rest.

## Definitions

- Way = `|extreme - ref|` (`ref` of `marks25.tsv`); `d` = the stick's direction. Eaten side: asks of a rise, bids of a fall.
- `both` (named) = the return of the middle of the best quotes from its own extreme (since `t0` - 1 s) over the return of the print.
- Others: `back` = the eaten best's return over the way; `spread` over the way; `usd` at the eaten best; `last` = its last change went on (+1) or came back (-1); `air` = how far the eaten best went beyond the extreme print, over the way; `mid_back` = the middle's return over the way. Controls: `way`, price step.
- Flight (item 3): our limit at the extreme; the first print beyond it from the send + 4 ms fills it; then a quarter of the way further before a quarter back, inside 60 s of the send. Never beyond = not in flight. "Would fill" = that print within 5 s.

## 3. Flight (measured)

Rule read as frozen: `both` < 0.244 = left out. Tables: `tip-quotes/flight.tsv` (four days), `check.tsv` (9 Dec): every mark by thirds, three moments-sets (kind, all / would fill), strata all / long / short / fine / coarse / way 2.5-5 % / way 5 % + / each day, 95 % bands by coin-days (2 000 draws). Row by row: `flight-rows.tsv`, `check-rows.tsv`.

| `both` < 0.244 (left out) against the rest, share in flight | four days | 9 Dec |
|---|---|---|
| third-of-way, all moments | 32.8 vs 30.5: 1.08 [0.87 .. 1.31] | 39.2 vs 35.4: 1.11 [0.72 .. 1.71] |
| third-of-way, would fill | 43.5 vs 48.2: 0.90 [0.70 .. 1.11] | 50.0 vs 64.1: 0.78 [0.52 .. 1.17] |
| live's, all moments | 22.9 vs 18.2: 1.26 [0.67 .. 2.21] | 46.7 vs 22.2: 2.10 [0.43 .. 4.33] (n 15 / 36) |
| live's, would fill | 29.1 vs 25.4: 1.15 [0.55 .. 2.25] | 63.6 vs 55.6: 1.15 [0.20 .. 2.12] (n 11 / 9) |

Third-of-way, would fill, low / rest by day: 1 Oct 0.67, 1 Nov 1.11, 1 Dec 0.62, 8 Dec 1.11.

By Tokyo's clock (three Tardis days) the low third flies 1.21 [0.92 .. 1.64] times at all third-of-way moments, 1.02 [0.79 .. 1.40] would fill; live's moments 1.41 [0.86 .. 2.75], would fill 1.36 [0.74 .. 3.84] (7 in the top third). Nearer the thesis, still inside the noise.

Other marks, looked at after, the worst third picked by the table (so no word): `back` at third-of-way would-fill 44 / 58 / 39 (the middle third, not a trend; 1.38 [1.09 .. 1.72], 9 Dec 1.30 [0.71 .. 2.06]); `mid_back`, `spread`, `usd`, `last`, `air` none that holds on both sets.

My prediction was 1.1 - 1.3 for the low third: the sign is wrong on would-fill moments.

## 4. Live's orders on these days (a description; a grid = sum of four / 4)

| five days | orders | filled | stopped <= 0.1 s | stopped <= 1 s | of 100 filled, stopped <= 1 s | R |
|---|---|---|---|---|---|---|
| all | 181 | 63.2 | 5.2 | 10.2 | 16 | +36.6 |
| left out by the rule | 37 | 12.2 | 1.2 | 2.2 | **18** (bar: over 53) | +0.3 |
| kept | 135 | 48 | 4 | 7 | 15 | +37.3 |
| no mark (no quotes, or the send print is the extreme) | 9 | 3 | 0 | 1 | 33 | -1.0 |

Four days: left out 33 orders, 11 filled, 1 stopped within 1 s, +2.1 R; kept 117, 42, 7, +41.5 R. 9 Dec: left out 4, 1.2 filled, all dead within 1 s, -1.8 R; kept 18, 6, none, -4.2 R. All rows, both borders and clocks: `tip-quotes/live.md`, per order `live.tsv`.

**The second use (count only): a cancel after the send, fills later than 8 ms.** 149 lots over four grids, 49 in flight, 13 stopped within 1 s. Chance that the flying lot has the lower mark (50 = nothing): `both` at the send 55, 8 ms before the fill 73; the middle's return over the way 51 -> 73; for the stop within 1 s 74 -> 74 and 48 -> 74. **This is read at a moment picked by knowing the fill** (8 ms before it), which a machine does not know; a cancel rule would watch every ms and could cancel good fills the table never shows. It says the book near the fill holds more than the book at the send, not that there is a rule.

## 5. Looked at after the reading: the clock 4 ms older

On live's lots it looks like a rule: left out 129 filled lots (four grids, five days), 37 stopped within 1 s; kept 112, **none**. It does not survive as a finding about quotes:

| control | left out: lots, stopped <= 1 s | kept |
|---|---|---|
| quotes (`both`, 4 ms older) | 129, 37 (10 coin-moments) | 112, 0 |
| prints alone, the same return 4 ms older | 125, 29 (8 coin-moments) | 116, 8 (2) |

The verifier's mend of this table:

- **The stick was matched wrongly for 8 lots** (2 sends). By the order's own blow start: quotes leave out 137 lots / 41 stopped and keep 112 / 0; prints 133 / 33 and 116 / 8.
- **Money** (R, four grids, by own blow): the lots quotes leave out earn **+38.2 R** and the kept +102.9; prints **+56.7** and +93.6. The skip cuts stops and gives up a quarter to a third of the gain.
- **Different sends:** 253 lots are 64 sends; quotes leave out 35 (11 stopped) and keep 28 (none); prints 34 (9) and 29 (2).
- **Neighbours** (quotes, stopped sends left out / kept): 2, 3, 4, 6, 8, 12 ms older 9/2, 7/4, 10/1, 8/3, 9/2, 9/2; border 0.01, 0.1, 0.366, 0.5: 6/5, 7/4, 10/1, 10/1. Zero among the kept is a point, not a plateau. Prints reach the same at 6 - 8 ms. Only under 0.01 do the left-out lots lose money (-13.1 R, 16 sends).
- On all stored days outside these five the print-only mark did not hold (`return-speed.md`: 1.24, the left-out lots earn).

- All 41 stops within 1 s of the four grids (the 4 with no mark included) are 11 coin-moments. Quotes beat prints by 2 of them.
- On the independent-er set (all sticks' would-fill moments, in flight within 1 s of the fill) quotes do not beat prints: live's moments four days 20 vs 6 (quotes) and 17 vs 10 (prints), 9 Dec 23 vs 29 (quotes, reversed) and 38 vs 20 (prints); third-of-way 38 vs 31 and 40 vs 29. `flight-fast.md`, `check-fast.md`.
- On flight as defined, the 4 ms older mark is flat at third-of-way moments (1.03 [0.79 .. 1.29]).
- What it says: a send whose bounce came within the last 4 ms goes into the stop at once more often. That is the speed of the return (H-529's neighbour, the age of the extreme), and it wants its own blind test on days not yet read for it; extremes <= 4 ms old are most sends (184 of 241 filled lots), age alone does not split them.

9 Dec was read once **for the frozen rule**: `check` was run three times, the later two adding columns beside; the rule's numbers did not change.

## Attack on the result

- **The brief's clock sees the book after the send's print** (gate, section 1). If anything, that helps the mark; it still tells nothing. The honest clocks (Tokyo, 4 ms older) are read beside.
- "Never beyond our price" counts as not in flight, so all-moments shares mix "did not fill" with "stopped"; the would-fill row is the one that matters for money.
- Tardis stamps quotes by the event time `E`, our recording (8, 9 Dec) by `T`, 0.2 ms earlier: at clock 0 this puts 10 of 99 sends on the other side of 0.244, at 4 ms older 1 of 99. `E` is the later stamp, so it reads an older book, never the future.
- One moment of each kind per stick (the first). A new extreme's later moments are not read.
- A share of flight is not money: no $ rule, no engine, stop and exit are not replayed here.
- 8 Dec ends 21:52, 9 Dec is 00:11 - 13:37 only; 32 sticks had no quotes and 38 touch a shard's silence over 1 s (both left out as missing data, not as a filter; ours, no word of the owner).
- The four Tardis / own days are seen days; 9 Dec is one day, 65 would-fill third-of-way moments.
- Flight and marks share no price by construction except the extreme: the mark reads before the send, flight after `ts + 4`.

## Not checked

Depth beyond the best; the size at the best as a ratio to the coin's own flow; per-coin split and the largest coin's share; hours under the exchange's ban (not removed here); later moments of a stick; 24 Dec was not opened (В-358).

## Development paths

1. **What works:** the book near the fill (section 4, second use) holds something the send's book does not. Next: a cancel rule read at every ms of the order's life, blind, on stored sends; the cost is a reader over the kept quotes.
2. **Done (H-587, `return-speed.md`):** the speed of the return from prints alone on all stored days; bar not met.
3. Kept, not run: `back` and `mid_back` middle thirds; Tokyo's clock reading of `both` once more days carry quotes.
