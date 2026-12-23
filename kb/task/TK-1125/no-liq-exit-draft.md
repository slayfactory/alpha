### A blow without a forced liquidation: the lot leaves at the quick MACD (TK-1125, H-491)

**Row.** Vessels «stops» and «wins»: fewer lots held into a move that goes on, the size of a lot untouched.
**Thesis.** A blow made by forced liquidations is of a finite size: when the forced orders are filled nobody is left to push, and the price comes back, so the slow exit is right to wait. A blow without them is made by people who want to be there: the way back is short, and the quick exit takes what there is.
**Critic.** `docs/research/reviews/tk1125-critic-2026-12-23-no-liq-exit.md`: the first draft (leave at fill + 2.2 s, wild lots only) stopped at its own gate before registration: 22 lots a grid (40 asked), 2.8 SE 1.10 R (0.6 asked), and it was a timer. No money read. This page is its § 7.

**What is known.** PS-1493, a look on 260 events of the old list: wild blows with a liquidation of the blow's side +2.7 / +3.2 $ a trade, without -2.4 / -2.4 $, 72 trades; the best of many windows, three coins carry 199 of 222 $. L-1083: liquidations of the last minute do not tell a dip from an avalanche. The quick exit on ALL lots of the book loses 45 R [-76 .. -20] (recheck map, P15): the cell must win on `none` what the whole loses. `macd-exit/new-highs-liq.tsv` has printed R by a liquidation inside the blow on the same blows with another exit; 348 of 497 NEW lots are the same fills: the days and most of the lots are seen, the pair (mark, quick exit) is not. The hint's window was another one.

**Object.** Cells 1700 (= 1504 in every stored lot) and 1715 (the same entries, exit at the MACD 6/52/21) of `/data/tk1125/recheck/run` and their walk `recheck/walk.tsv`; four grids = one sample (sum / 4), every contract, LYNUSDT out, entries from 1 October 2026 whose hours have a liquidation file (`/data/liq-vendor/all`, ends 10 December 20:00 UTC): 1 028.5 lots a grid (145 without a file, 147 after the feed's end). **OLD** = a lot of the same coin and side within 60 s of one of PS-1493's 260 events (235), **NEW** = every other lot (793). The word is read on NEW only.

**Mark.** `has` = a liquidation row of the lot's coin and of the blow's side, trade time from the print of `ref_price` to the fill, received by the moment of the decision. `none` = no such row, while some row of any coin came in the 60 s before; else «feed silent», counted. L = 1.2 s, the feed's own delay, fixed on 20 - 30 September 2026 (90 % point 1.146 s).

**Cell (one).** A `none` lot of any class leaves at the first colour break of the MACD 6/52/21, if that break comes at fill + L or later and before its own exit. All other lots stay with 1504. No engine run, no download. The periods are the ones the rule has for the order's life, ours, not moved. L is no timer: nothing leaves at it, it is the time the row needs to reach us. Blind count: the quick break comes first and after L in 420.5 NEW lots: `none` 275.5, `has` 145, wild 34 / 62.5.

**Gate, before money.** 2.8 SE from the spread of (R quick - R slow) pooled over `none` and `has`. Over 0.5 R for test 1 or 0.6 R for test 2: no word for that test.

**Tests, two, Holm, NEW only**, our own side's price, bands by 3-day blocks and by coin-days (4 000 draws, seed 1), the wider one counts.
1. `none`: mean of (R quick - R slow) above 0, 2.8 SE about 0.30 R.
2. The same mean, `none` less `has`, inside side x wild / other, weighted by the `none` lots, above 0, 2.8 SE about 0.51 R.
«Seen» = both, (1) above 0 in October and in November - December, without the best coin and without the best 3-day block. Wild alone is a row: 0.85 and 1.06 R, not decidable.
**Words.** Test 1 alone: «leaving early pays on lots without a row; that the row is the reason is not shown, under <2.8 SE of test 2> not excluded». Test 2 alone: «the row tells the two apart, leaving early does not pay». Neither: «not seen, under <2.8 SE> not excluded»; never «не работает» while the band reaches 0.3 R.

**Rows without a word.** Long and short; the fine step (price step of the day before under 0.01 %); OLD; wild. The other side of the thesis: `has` lots, slow less quick. **His split** («откат, закол хая, и возврат обратно под палку» against «импульсный перехай»): at fill + L the price is back inside the extreme or beyond it, beside `none` / `has`, two by two, and by itself on every lot, those without a liquidation file too. МПП, МПУ and seconds held under both exits, `none` and `has` apart. Noise of the hour, $ of the blow and median second by halves. The mark with the window to fill + 1.0 s. $ of the cell on the 500 $ deposit at 1504's drawdown, as a row, only if test 1 is seen.

**Drop basis** (lots a grid; every row a drop takes away is printed beside): no liquidation file 145, untested; after the feed's end 147, untested; OLD 235, label; quick break before fill + L or after the own exit, untested; feed silent about 1, untested; LYNUSDT, not tradable by the owner's word; the gate itself.

**If seen.** Engine key, the deposit, an honest look on days not opened (his word needed, В-358). A live order needs the liquidation stream beside the trades. **If not.** H-491 closed on these days by the words above; his split, if a row of it stands out, gets a page of its own.
**Speed.** Minutes: a reader in Rust over stored tables.
