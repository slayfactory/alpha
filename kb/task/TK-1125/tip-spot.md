# TK-1125 / H-592: did spot or the OKX swap go along with the stick

**Result: no. On the money outcome (A) `both` is 1.02 [0.72 .. 1.28] against a bar of 1.3. The 1 s outcome (B) came out reversed, 0.25 [0.12 .. 0.45]: where the other market had gone along the price went on less, most of it the age of the stick.** (The mark frozen at e6e43740b, the blind counts pushed at 47af177ed, before the reading.)

Owner: «а спот? давай развивать тему в сторону спотов если речь про марк прайс значит механика на спотах» · «ключевая задача — это убрать фиксированные 5% и сделать так, чтобы палки брались либо целиком, либо не брались, ну то есть, либо не входили с лимитками там, где палка ещё летит» · «ну оставляй окекс тогда» · «проверь еще с ебаным шагом цены монеты» · «ты заюзал только 5 гб данных. возьми езе».

**Thesis.** The futures flew alone (one hand in a hollow book): it comes back. The other market went along: a real move, it still flies. False if the share that goes on is the same in the thirds of the mark.

**What was asked before, and how this differs.** H-535 asked the index, whose row is 1 - 2 s old, and saw nothing: here the other markets' own best quotes by the millisecond. H-566 (forced closings elsewhere): not shown. L-1164 measured lateness, not direction.

## Frozen

- **Moments, outcomes, sets** exactly as `fresh-book.md`: 1 - 10 November, the sticks of `marks25.tsv`; the first return by a third of the way, way 2.5 % and more (the named set) and live's moments beside; the send = arrival in Tokyo of the calling print; **A** = among the limits that fill and are not refused, the share in flight; **B** = a quarter beyond within 1 s.
- **Data** Tardis, the stick minutes: Binance spot `bookTicker` (73 coins) and OKX swap `bbo-tbt` (66 coins), pairs `/data/tk1125/tardis/pairs.tsv`; ratios of prices only (multipliers 1000 / 1000000 cancel).
- **Clocks.** Spot is known at its arrival at Tardis's recorder: its trades arrive 2.6 ms after their trade time at the middle (1.5 at 1 %, 11 at 99 %), so the recorder stands in Tokyo as the futures one does. OKX is known at its message `ts` + 60 ms (В-373), whatever the arrival says; 30 and 0 ms rows only show what lateness costs.
- **along** = the way of the other market's mid from its last quote known by `t0` - 1 s to its last known at the send, over the futures' way from its last print by `t0` - 1 s to the extreme (both in the stick's direction). No mark: a minute between those two quotes has no file, or no quote by `t0` - 1 s; counted.
- **One main row, `both`:** spot where it has a mark, else OKX. Spot alone and OKX alone beside.
- **High third = went along = predicted to go on.** Third borders by kind of moment and step class (fine < 0.01 %, coarse), from the marks of all moments, blind.
- **Bar:** on A at the third-of-way moments, went along over the rest **at least 1.3**, 95 % band by coin-days above 1.0. One named row, so no Holm.
- **Strata** step, side, way, day $, days halves, without the top coin and hour, the source market, the age of the quote.
- **Prediction (guess):** A about 1.15, under the bar; B about 1.4. A mark mostly of the way or of the quote's age would not count.

Code `looks/src/tipquotes/spot.rs` (`alpha-look tip-quotes --stage spot-marks | spot-read`).

## Blind (no outcome read)

- **Coverage is the first limit**: of the 162 coins of the third-of-way moments only 101 trade on Binance spot or the OKX swap. 1 187 of 2 123 moments are on coins with neither; of the other 936, 714 have the mark (222 have no quote by `t0` - 1 s in the fetched minutes). `both` 714, spot alone 213, OKX alone 601; live's moments 220 of 733 (spot 31).
- **along** (third of the way, `both`): 10 % / half / 90 % = 0.00 / 0.21 / 0.76; 27 of 100 did not move at all or went against. Spot's half is 0.41, OKX's 0.12; the two agree only loosely (rank correlation 0.40 on 114 moments).
- **Against** the way 0.10, the step -0.25, day $ 0.03 (rank correlations).
- **The last quote at the send**: 8 ms old at the middle, 5 s at 90 of 100 (OKX's best quote is sent on change: a quiet market reads as "stayed").
- **Power** (model): on A the named row shows 1.35 - 1.42 at 80 %, so the 1.3 bar is a little under what these moments can show; under 1.6, A stays the first question. B 1.58 - 1.72.

Files: `tip-spot/spot-blind.md`.

## Result (seen days, 1 - 10 November; 95 % bands by coin-days)

Share that goes on, of 100, in went along / middle / stayed; then went along over the rest.

| moments | mark | A: of 100 | A: ratio | B: of 100 | B: ratio |
|---|---|---|---|---|---|
| third of the way (the bar) | both | 46.1 / 44.4 / 46.1 | 1.02 [0.72 .. 1.28] | 6.8 / 26.5 / 27.1 | 0.25 [0.12 .. 0.45] |
| third of the way | spot | 26.3 / 50.0 / 45.0 | 0.55 [0.13 .. 1.10] | 7.2 / 25.4 / 15.1 | 0.36 [0.07 .. 0.79] |
| third of the way | OKX (60 ms) | 53.1 / 40.2 / 44.9 | 1.25 [0.97 .. 1.60] | 6.0 / 29.8 / 26.8 | 0.21 [0.08 .. 0.39] |
| third of the way | OKX at 30 ms | 51.5 / 43.2 / 43.0 | 1.20 [0.90 .. 1.59] | 5.5 / 30.0 / 27.0 | 0.19 [0.06 .. 0.39] |
| third of the way | OKX at 0 ms | 46.8 / 41.9 / 46.9 | 1.05 [0.70 .. 1.44] | 12.6 / 24.0 / 25.7 | 0.51 [0.30 .. 0.79] |
| live's moments | both | 23.5 / 36.4 / 44.8 | 0.57 [0.21 .. 1.15] | 0.0 / 9.6 / 13.3 | 0.00 |

- **The bar**: not met (p 0.903). No place in the stick is named.
- **Thesis**: not supported: a stick the other market followed does not go on more.
- **Prediction** (guess): A 1.15 written, 1.02 read; B 1.4 written, 0.25 read - the wrong way round.
- **Lateness** (OKX): at 60 and 30 ms the rows read alike; at 0 ms the reversal on B is half as strong (0.51).

## Attack (after the reading)

- **The age of the stick at the send.** Half of the third-of-way moments are sent within 1 ms of the stick's start, before the other market can be seen to follow. Median age by third of `both`: went along 860 ms, middle 1 ms, stayed 1 ms (the way alike: 3.0 / 2.8 / 2.9 %). On B by age thirds (cut at 1 and 627 ms): sent within 1 ms 0.93 [0.43 .. 1.53], no reversal; 1 - 627 ms 0.26 [0.07 .. 0.57], it stays; older 0.8 of 100 against 0 of 40. So most of the reversal is age, not all of it (inside the middle third age still varies).
- **On A by age**: 0.91 [0.44 .. 1.31], 1.15 [0.54 .. 1.81], 1.30 [0.39 .. 4.39] (32 moments in the last): nothing.
- **One coin.** Without the top coin A is 0.59 [0.27 .. 0.95] (28.1 of 100 went on where the market went along, 47.9 and 47.4 otherwise): the level near 1 rests on one coin, and no reading of A above 1 stands.
- **Source**: from spot 0.59 [0.26 .. 1.07], from OKX 1.24 [0.93 .. 1.60] on A; days 1-5 / 6-10 1.08 / 0.97.
- **Live's own filled lots** (a grid): went along 4 lots -2.2 R, middle 11 lots +14.3 R, stayed 19 lots -1.5 R, no mark 89 lots +42.4 R. The mark covers about a quarter of the lots; too few for a word.

Files: `tip-spot/spot-read.md`, `tip-spot/spot.tsv`.
