# TK-1125 / H-529: do not stand in the middle of a stick that still flies (marks known at the send; a look)

Owner: «как пример сделка fight / 14 дек 18:32:06 / FIGHT / шорт / 1 / +70,98 / 2 раза не попали в сделку, на третий идеально попали / надо как то придумать чтобы не втыкаться посередине палки если она еще летит».

**His trade.** FIGHTUSDT short, 14 December 14:32:06.86 UTC: the zone starts, the bounce comes 24 ms later, two orders are refused at arrival (the price stood beyond them), the third arrives 28 ms after the start at 0.044339 and is filled at 34 ms, 12.1 % from the reference. It goes 9.2 % our way, 0.02 % against us.
**What it costs when it goes wrong** (stored book, fine step, 406 lots a grid, seen days, after the fact): stopped within 100 ms of the fill 77 lots -58.2 R, within 1 s 110 lots -92.8 R; the whole book is +200 R. That is the ceiling of any such mark, not a promise.
**Refusals:** no order refused before the fill 356 lots +0.45 R a lot (won 55 %), one and more 50 lots +0.77 R (won 75 %).
**What was tried:** the peak has to stand N ms before the send (PS-1491, older list): N = 1 - 20 ms does not beat N = 0, 8 and 20 ms lose. A fixed clock throws away the quick second hits, where the money is.

**Thesis.** The stick has its own pace: while it flies, new extremes come one after another at some gap and the $ go one way. When the peak is older than several of its own gaps, or the $ have turned, it is over. A mark in the stick's own time tells the 110 lots from the rest where a clock in ms does not. Refuted if the marks order neither the share of quick stops nor R.

## Marks, all from prints received up to the send (4 ms before the arrival)
- `pace` (THE test): age of the peak at the send divided by the median gap between the new extremes of the stick from its first print beyond half of the move to the peak (a stick made in one ms: gap 1 ms).
- `turn`: $ of the aggressors against the move since the peak, divided by the $ with the move in a window of the same length before the peak.
- `share`: the bounce at the send as a share of the stick (2 % of a stick of 5 % is not 2 % of 12 %).
- `refused`: an order of this zone was refused before (0 / 1 and more). Seen before this page: a row, no word.
- `last`: the size of the last new extreme's step against the median step (a stick that slows down).

## Reading
1. Object: the stored lots of the live rule (cell 1504, four grids / 4), fine step and every contract, long / short apart; and the orders sent and not filled, for the share of each class.
2. For each mark, by thirds: lots, stopped within 100 ms and 1 s of the fill (share), R a lot with the band (3-day blocks, 4 000 draws, seed 1), won, МПП / МПУ.
3. The test: slope of R on the rank of `pace` with side and month held, one-sided for «older peak pays more», p by draws of days. One test; the other marks are rows.
4. A lot is dropped, not replaced; the sum without the worst third of `pace` at an equal drawdown against the live rule.
5. FIGHTUSDT's trade and the ten quickest stops one by one: marks, the path 200 ms before the send and after the fill.
Not a rule: seen days, a yes is a candidate for days not opened. No border is chosen here.
Drop basis: none.
