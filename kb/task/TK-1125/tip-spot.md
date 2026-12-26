# TK-1125 / H-592: did spot or the OKX swap go along with the stick

**Result: 1.3 is not told. On the money outcome (A) `both` is 1.07 [0.74 .. 1.38] against a bar of 1.3: the bar is not met, and these moments cannot tell 1.3 from nothing. The 1 s outcome (B) is reversed, 0.13 [0.05 .. 0.25], and that is the age of the stick.** (The mark frozen at e6e43740b, the blind counts pushed at 47af177ed, before the first reading.)

**Mend made after the reading** (verifier, 43da3e43e): two OKX pairs were matched by name and are shares, not the coin (`ON-USDT-SWAP` 71.7 $ against a 0.19 $ coin, `QNT-USDT-SWAP`). A quote now counts only within 20 % of the futures price after the multiplier (`spot::same_asset`); marks and reading were run again. The first reading (`both` 1.02 on 714 moments) is replaced. Added at the same time: the row with OKX at its arrival.

Owner: «а спот? давай развивать тему в сторону спотов если речь про марк прайс значит механика на спотах» · «ключевая задача — это убрать фиксированные 5% и сделать так, чтобы палки брались либо целиком, либо не брались, ну то есть, либо не входили с лимитками там, где палка ещё летит» · «ну оставляй окекс тогда» · «проверь еще с ебаным шагом цены монеты» · «ты заюзал только 5 гб данных. возьми езе».

**Thesis.** The futures flew alone (one hand in a hollow book): it comes back. The other market went along: a real move, it still flies. False if the share that goes on is the same in the thirds of the mark.

**What was asked before, and how this differs.** H-535 asked the index, whose row is 1 - 2 s old, and saw nothing: here the other markets' own best quotes by the millisecond. H-566 (forced closings elsewhere): not shown. L-1164 measured lateness, not direction.

## Frozen

- **Moments, outcomes, sets** exactly as `fresh-book.md`: 1 - 10 November, the sticks of `marks25.tsv`; the first return by a third of the way, way 2.5 % and more (the named set) and live's moments beside; the send = arrival in Tokyo of the calling print; **A** = among the limits that fill and are not refused, the share in flight; **B** = a quarter beyond within 1 s.
- **Data** Tardis, the stick minutes: Binance spot `bookTicker` (73 coins) and OKX swap `bbo-tbt` (66 in the list, 64 after the price gate), pairs `/data/tk1125/tardis/pairs.tsv`; ratios of prices only (multipliers 1000 / 1000000 cancel).
- **Clocks.** Spot is known at its arrival at Tardis's recorder: its trades arrive 2.6 ms after their trade time at the middle (1.5 at 1 %, 11 at 99 %), so the recorder stands in Tokyo as the futures one does. OKX is known at its message `ts` + 60 ms (В-373), whatever the arrival says; 30 and 0 ms rows only show what lateness costs.
- **along** = the way of the other market's mid from its last quote known by `t0` - 1 s to its last known at the send, over the futures' way from its last print by `t0` - 1 s to the extreme (both in the stick's direction). No mark: a minute between those two quotes has no file, or no quote by `t0` - 1 s; counted.
- **One main row, `both`:** spot where it has a mark, else OKX. Spot alone and OKX alone beside.
- **High third = went along = predicted to go on.** Third borders by kind of moment and step class (fine < 0.01 %, coarse), from the marks of all moments, blind.
- **Bar:** on A at the third-of-way moments, went along over the rest **at least 1.3**, 95 % band by coin-days above 1.0. One named row, so no Holm.
- **Strata** step, side, way, day $, days halves, without the top coin and hour, the source market, the age of the quote.
- **Prediction (guess):** A about 1.15, under the bar; B about 1.4. A mark mostly of the way or of the quote's age would not count.

Code `looks/src/tipquotes/spot.rs` (`alpha-look tip-quotes --stage spot-marks | spot-read`).

## Blind (no outcome read; the counts after the price gate)

- **Coverage is the first limit**: 1 306 of 2 123 third-of-way moments are on coins with neither market; of the other 817, 595 have the mark (222 have no quote by `t0` - 1 s in the fetched minutes). `both` 595, spot alone 206, OKX alone 480; live's moments 180 of 733 (spot 30). The blind table's «coin has OKX» counts by the pair list, so it still holds the 119 `ON` moments, which carry no mark.
- The gate is taken at each moment, so `INIT` (the same coin, its markets torn apart in a storm) loses its spot mark in 8 moments and keeps the OKX one.
- **along** (third of the way, `both`): 10 % / half / 90 % = 0.00 / 0.38 / 0.77; 15 of 100 did not move at all or went against. Spot's half is 0.43, OKX's 0.32; the two agree only loosely (rank correlation 0.43 on 104 moments).
- **Against** the way 0.15, the step 0.04, day $ 0.08 (rank correlations).
- **The last quote at the send**: 6 ms old at the middle, 45 ms at 90 of 100 (OKX's best quote is sent on change: a quiet market reads as «stayed»).
- **Power** (model): the blind table says A shows 1.38 - 1.46 at 80 %; the verifier, from the bands of the reading, puts it at 1.53 (237 fills, 74 coin-days). The bar asks the point itself to be 1.3: at a true 1.3 it is met in 41 of 100 cases, at a true 1.5 in 76. Spot alone has 64 fills and shows nothing below about 3.8.

Files: `tip-spot/spot-blind.md`.

## Result (seen days, 1 - 10 November; 95 % bands by coin-days)

Share that goes on, of 100, in went along / middle / stayed; then went along over the rest.

| moments | mark | A: of 100 | A: ratio | B: of 100 | B: ratio |
|---|---|---|---|---|---|
| third of the way (the bar) | both | 47.5 / 46.1 / 42.7 | 1.07 [0.74 .. 1.38] | 3.6 / 26.3 / 28.0 | 0.13 [0.05 .. 0.25] |
| third of the way | spot | 26.3 / 50.0 / 47.1 | 0.54 [0.13 .. 1.09] | 7.5 / 26.1 / 12.9 | 0.38 [0.07 .. 0.81] |
| third of the way | OKX (60 ms) | 55.6 / 40.9 / 43.1 | 1.33 [1.03 .. 1.68] | 1.9 / 28.7 / 29.2 | 0.07 [0.00 .. 0.12] |
| third of the way | OKX at 30 ms | 55.6 / 46.0 / 37.0 | 1.33 [1.02 .. 1.74] | 2.5 / 27.5 / 29.8 | 0.09 [0.00 .. 0.19] |
| third of the way | OKX at 0 ms | 42.9 / 50.0 / 42.5 | 0.93 [0.62 .. 1.31] | 15.1 / 19.4 / 25.5 | 0.67 [0.40 .. 1.20] |
| third of the way | OKX at its arrival (added after) | 51.1 / 47.5 / 38.5 | 1.19 [0.79 .. 1.68] | 5.7 / 26.9 / 27.3 | 0.21 [0.07 .. 0.33] |
| live's moments | both | 23.5 / 36.4 / 47.8 | 0.53 [0.22 .. 1.14] | 0.0 / 1.7 / 21.3 | 0.00 |

- **The bar**: not met (p 0.671). No place in the stick is named. 1.3 lies inside the band: **not told**, not «no». A difference of 1.5 and more is unlikely in `both`.
- **Thesis**: not shown on A; B says nothing about it (the age, below).
- **Prediction** (guess): A 1.15 written, 1.07 read; B 1.4 written, 0.13 read - the wrong way round.
- **The OKX row alone is over 1.3**: not the named row, and it is one coin (below).
- **The 60 ms**: В-373 asks that our **order** still pays 60 ms after Binance's print; it does not make OKX's quote 60 ms late, and by the same card OKX has stood in Tokyo since July. Its quotes reach the recorder 2.3 / 3.8 / 11.1 ms after their `ts` (1 % / half / 99 %, the verifier's count). Holding them 60 ms blinds the mark in sticks up to 60 ms old (`along` 0.02 - 0.07 there instead of 0.11 - 0.20, the verifier's). The frozen rule was the cautious one; the row at the arrival is beside it: 1.19 on A, 0.21 on B - no other reading.

## Attack (after the reading)

- **B is the age of the stick, whole.** Half of the third-of-way moments are sent within 1 ms of the stick's start, before the other market can be seen to follow; median age by third of `both`: went along 1 226 ms, middle 1 ms, stayed 1 ms (the way alike: 3.1 / 2.8 / 2.8 %). On B by age thirds (cut at 1 and 627 ms): 0.71 [0.00 .. 1.48], 0.15 [0.00 .. 0.39], older 0.8 of 100 against 0 of 30 - those thirds are too wide, the age still moves inside them. The verifier cut fifths of age: with OKX at its arrival went along over the rest is 1.01 [0.35 .. 1.70] inside them, against 0.13 raw. Nothing is left.
- **On A by age**: 0.85 [0.00 .. 1.52], 1.19 [0.49 .. 1.94], 0.81 [0.34 .. 2.10] (3 moments outside the high third in the last): nothing.
- **One coin.** Without the top coin A is 0.60 [0.21 .. 1.11] (27.3 of 100 went on where the market went along, 40.9 and 53.6 otherwise, 22 fills in the high third): not a reversal either, the band crosses 1. OKX's rise is `AKEUSDT` alone: without it the OKX row is 0.84 [0.00 .. 1.86].
- **Source**: from spot 0.58 [0.14 .. 1.20], from OKX 1.30 [0.98 .. 1.70] on A; days 1-5 / 6-10 1.05 / 1.12; without the top hour 1.11.
- **Live's own filled lots** (a grid): went along 4 lots -2.2 R, middle 4 lots +4.7 R, stayed 18 lots +6.0 R, no mark 97 lots +44.5 R. The mark covers about a fifth of the lots; too few for a word.

Files: `tip-spot/spot-read.md`, `tip-spot/spot.tsv`; the verifier's own code `tip-spot-verify/`.
