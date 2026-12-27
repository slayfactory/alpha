# TK-1125: the price stands beyond the stop at the news of the fill

Owner: «то есть почему вышли где то в очке вообще» · «не забывай проверять себя в спеке на хуйню». Defect found on the
A2ZUSDT stick (`stop-slip.md`). Rule and reading written before the numbers.

## The rule

- A lot is **standing** when the last print at or before fill + 4 ms (the fill's own print included) is at or through its
  stop. The tape's order decides prints of one ms.
- A standing lot whose stored exit is later than fill + 8 ms, by any way, gets a market order sent at fill + 4 ms. It
  arrives at fill + 8 ms and is walked through the stored book like every other stop (`book walk`). Where no book is known:
  the standing price, 2 steps worse.
- A standing lot already gone by fill + 8 ms keeps its stored exit. Every other lot is unchanged.
- The same override under the three rows: live, the risk set, the risk set with the limit at the stop (a standing lot sends
  the market order there too, not the limit). The deposit is dealt again: a slot freed early may take another lot.
- Both ranges (1 February - 31 July, 1 October - 18 December 2026), four grids, fine step and every contract.

## The reading

- Price = dealt $ a grid with the override less the stored $, per row, range and universe; lots by sign; the ten largest.
- «False win» = a standing lot the stored run closed in profit.
- The stored results stand as written if in every row, range and universe $ moves by less than 2 % and the fall by less
  than 2 $ (our thresholds, not the owner's). Otherwise the pages that quote them name the price of the defect.
- Calibration: standing lots gone by fill + 8 ms are walked too; the walk must return their stored net.
- Prediction: the stored run sold these lots later than a robot would; most differences are positive, some negative where
  the price came back. No claim on the size.
