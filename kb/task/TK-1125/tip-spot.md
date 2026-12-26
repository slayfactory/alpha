# TK-1125 / H-592: did spot or the OKX swap go along with the stick

**Result: not read yet. The mark, the bar and the prediction are frozen (e6e43740b); the blind counts are below, no outcome read.**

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
