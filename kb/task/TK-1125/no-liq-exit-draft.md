### A wild blow without a forced liquidation: leave early (TK-1125, H-491)

**Row.** Vessels «stops» and «wins»: fewer lots held into a move that goes on, the size of a lot untouched.
**Thesis.** A wild blow made by forced liquidations is of a finite size: when the forced orders are filled, nobody is left to push, and the price comes back. A wild blow without them is made by people who want to be there, and it goes on. The liquidation row reaches us about a second after its trade, too late for the entry, in time for the exit: half of the lots are held longer than 5.5 s.

**What is known.** PS-1493, a look on 260 events of the old list: wild blows with a liquidation of the blow's side +2.7 (rises) / +3.2 $ (falls) a trade, without -2.4 / -2.4 $, 72 trades; +5.05 [1.31 .. 7.99] and +5.52 [0.76 .. 9.71]. The critic of PS-1496 (§ 5): the best of many windows (1 515 others give +1.17 $ at the median), three coins carry 199 of 222 $, 5 of the 60 have the row only after the send, received by the send it tells nothing. L-1083: liquidations of the last minute do not tell a dip from an avalanche at the -1 % touch. The feed gives at most one row a second and coin: «none» is a lower bound of «no liquidation». So the number above is a hint found by looking, and this page tests it on lots it was not found on.

**Object.** The lots of cell 1504, `/data/tk1125/thin-window/run-db`, every contract, LYNUSDT out, four grids = one sample (sum / 4), entries 1 October - 10 December 2026 whose hours have a liquidation file (`/data/liq-vendor/all`, ends 10 December 20:00 UTC). 1 173.5 lots a grid, 61 % open 2.5 s after the fill (counted blind). Lots, not the 500 $ deposit: one fall may hold several.
- **OLD** = a lot of the same coin and side within 60 s of one of PS-1493's 260 events. **NEW** = every other lot. The word is read on NEW only; OLD is a row.
- **Wild** = 3 % or more in the blow's direction in the minute before the blow, as `class_of` of PS-1493 (wild and wild + strong together), known before the send.

**Mark.** A liquidation row of the lot's coin, of the blow's side (rise: shorts bought back; fall: longs sold), trade time from the print of `ref_price` to the fill + 1.0 s. `L` = the 90 % point of (receipt - trade time) over all rows of the object's hours, rounded up to 0.1 s, fixed in the blind step. `D` = fill + 1.0 s + `L`. **has** = such a row received by D; **none** = no such row received by D.

**Cell (one).** A wild lot with `none`, still open at D, is sent out at D + 4 ms at market, our side's real price through the book by the rule of the base's exit; where no book is stored, the base's own charge for such lots. Everything else is 1504, its stop included. A lot closed before D is not touched.

**Blind step, before any price after D is read.** Lots a grid by OLD / NEW × wild / other × has / none / no file × closed before D / open at D, long and short apart; `L`; the coins' shares; the number of 3-day blocks; the spread of the base's R of NEW wild lots open at D (their own final R, not split by the mark). From these: 2.8 SE of the mean for the cell's lots, by coin-days. **Gate: 2.8 SE over 0.6 R, or fewer than 40 lots a grid in the cell → the page stops with «no power», H-491 waits for new days, no money is read.**

**Tests, two, Holm, bands by 3-day blocks (4 000 draws, seed 1), NEW only, rises and falls together.**
1. **The cell pays:** mean of (R left at D - R held) over its lots, above 0.
2. **It is the mark, not the early leaving:** the same mean less the same mean over the wild `has` lots open at D, above 0.
«Seen» = both, and the mean of test 1 above 0 in October and in November - December, without the best coin and without the best 3-day block. Test 1 alone = «leaving early pays on wild blows, the liquidation does not matter»: named, no cell of it here. Neither = «not seen, an effect under <2.8 SE> is not excluded».

**Rows without a word.** The cell on the fine step; long and short; OLD; all classes instead of wild; D + 0.5 and + 1 s; the share of the cell's lots that end at the stop, the trailing MACD exit and their R; МПП and МПУ after D; what the cell does to $ on the lots at equal size. The $ of the 500 $ deposit only if «seen», by an engine key, at an equal drawdown.

**If seen.** Engine key, the deposit, an honest look on days not opened (his word needed, В-358). A live order needs the liquidation stream beside the trades; its lag is the vendor's here, ours is not measured. **If not seen.** H-491 «не ясно» or «не работает» by the band; the wild class stays as it is.
**Drop basis: none** - no lot, coin or day is taken out for its result.
**Speed.** Reader in Rust over the stored run, no engine run, no download.
