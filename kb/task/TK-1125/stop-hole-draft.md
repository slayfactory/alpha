# The price of a stop by time, and the lot held to the book (H-506)

Owner words: «нет выход может быть любой какой придумаешь но соответствующий риску профит должен быть»; «высокое соотношение риск прибыль удобнее держать при сбалансированном стопе»; «запрещено пользоваться пересидкой как взломом системы»; «проверь еще с ебаным шагом цены монеты». Seen days 1 Oct - 18 Dec 2026, every contract, LYNUSDT out, four grids = one sample (sum / 4), 4 ms, R = 5 $, bands = 3-day blocks, 4 000 draws, 95 %. Corrected base, cell 1504 (`/data/tk1125/thin-window/`). Stored lots, the vendor's book; no engine run. Written after the critic's FIX with six texts (`docs/research/reviews/tk1125-critic-2026-12-23-stop-hole.md`).

## What is known
At our own side's price the stops lose 5.00 $ each, the planned risk (672.5 a grid). 339 a grid go 852 $ beyond the level, 333 end 851 $ before it; 664 of the 852 $ are where our side had printed: a price that ran. My first number, 740 $ lost to the book, was against the last print of any side, in plus for 13 % of the stops: no cost. A later stop was looked at before on these days (seven delays, two cells): not seen.

## Thesis
The blow has just eaten the book on our side; if that is a hole, the next books fill it within milliseconds and our whole size gets a better price a little later. If the price simply ran on, later is no better.

## A. The gate, one word
- **Base:** the first book stamped at or after the arrival of the stop's order (4 ms after its print), walked with the whole size. Second row: the own-side print from the arrival on.
- **Count:** ALL stops, not the touched ones: the price of our size at 10, 25, 50, 100 ms less the price at the arrival, sum in $ (four grids / 4). A stop is touched by that book, never picked by the stored price: stops picked by their own bad price gain 309 $ from the next book with no rule at all.
- **«No hole»** = the best of the four under 100 $ in sum, or its band not above zero. Then no rule is run, H-506 is closed for the stop. **«A hole»** = over 100 $ and above zero by the band, on both rows: then one cell only, Y 0.2 %, T 100 ms, in its own amendment.
- Rows without a word: 250, 500 ms, 1, 2, 5 s; the share of stops whose price is worse than at the arrival; the worst 5 %; long / short; fine / coarse step (day before); stops within 10 ms of the fill / later (the robot may not know its fill yet); the MACD exits, those in plus apart. Books unknown on over 15 % of the stops = not read.
- **By `В-363` item 2 a gain on stops does not count as a better exit:** every stop is in minus. A yes goes to the owner as the price of execution, with МПУ, and he says whether 100 ms is a wait.

## B. The lot held to the book, a label for new days
The lot is at most 5 % of the $ within 2 % on the eaten side, last book at least 1 s before the blow, known at the send. Seen (critic, four caps looked at): every contract 1 345 $ for 1 360 $, drawdown 118 for 156, daily mean/SD +0.058 [0.000..0.119]; the fine step 1 012 for 1 000 $, no difference. No word on seen days. Frozen for the honest look beside the deep-book mark: every contract, daily mean/SD of the capped less the uncapped, 5 % and no other cap.

## Self-deception
1. The first cost was measured against a price nobody of our side could sell at (the critic's find).
2. A gain that comes from asking another book is no gain: both rows are printed.
3. The deposit is busy while a stop waits; not counted here.
