# Draft: the stop sells into a hole (H-506)

Owner words: «нет выход может быть любой какой придумаешь но соответствующий риску профит должен быть»; «высокое соотношение риск прибыль удобнее держать при сбалансированном стопе»; «запрещено пользоваться пересидкой как взломом системы»; «проверь еще с ебаным шагом цены монеты»; «пока продолжай покать перекапывать». Seen days 1 Oct - 18 Dec 2026, every contract, LYNUSDT out, four grids = one sample (sum / 4), 4 ms, R = 5 $, our own side's price, bands = 3-day blocks, 4 000 draws, 95 %. Corrected base, cell 1504 (`/data/tk1125/thin-window/`). Stored lots, stored prints, the vendor's book; no engine run.

## What is known (descriptive, counted 23.12 on the stored walk, all lots, no deposit)
- 1 307.5 lots a grid make 1 449 $ at our own side's price. The stops: 672.5 lots, -3 459 $. Against the last print the stops lose 740 $ to the book; the MACD exits 145 $ (586 lots).
- The 740 $ sit in few stops: the worst 1 % carry 20 %, 5 % carry 57 %, 10 % carry 75 %; the median stop loses 0.03 % of its size. Long 365 $, short 375 $. 290 $ fall on stops within 10 ms of the fill, 450 $ later.
- The first book after the exit already gives 95 $ back.
- H-426 (a stop left by a resting limit) was «not clear» on the breakout line, H-403 (a stop that waits) is new; neither says anything here (В-371).

## Thesis
The blow has just eaten the book; for some milliseconds our side of it is a hole, and a market stop sent then pays the hole, not the price. A stop that takes no worse than a bound and leaves the rest for a moment pays the price. Against it: the stop fires because the price runs on, and who waits pays more.

## The rule (a stop with a bound)
At the stop's arrival (4 ms after its print): take from the book all that stands no further than Y beyond the stop level; the rest rests at that bound; after T it goes to the market at any price. At once to the market if the best price of our side goes past the stop level by one more stop distance. Y = 0.1, 0.2, 0.4 % of the price, T = 100, 250, 500, 1 000 ms; 12 cells. Cancel and market fly 4 ms too. Fee 0.014 % on what rested, 0.035 % on what was taken. A rested part is filled only by prints of the other side beyond its price, or at its price after the $ that stood there. A stop whose size stands within Y in the book is not touched: no difference by construction.

## Counted first, without the rule
Price of our size on our own side at 0, 10, 25, 50, 100, 250, 500 ms, 1, 2, 5 s after the stop's arrival, less the present exit: sum in $, the worst decile of stops apart, long / short, fine / coarse step (day before), stops within 10 ms of the fill / later; share of books unknown (over 15 % of the stops = not read).

## MAIN, one word
The gain in R a stop, cross-fitted: the cell with the best sum on the odd 3-day blocks is read on the even ones and the other way round. «A bounded stop saves» = above zero by its band; «it costs» = under; else «not told apart». 2.8 SE printed first.

## Beside it, no word
- All 12 cells: $, the worst trade, the 5 % worst stops, МПУ (the furthest price against us) of the touched stops before and after; how many went to the market at the end of T and at what price.
- One 500 $ deposit: $, %, drawdown, Sharpe, mean/SD of the daily $, months, long / short, every contract and the fine step; the same at an equal drawdown.
- The same rule on the MACD exits (145 $).
- The present exit with a delay only (T, no bound): is it the waiting or the bound.
- Without the coin that adds most; stops of the first 10 ms apart.

## Self-deception
1. The cost was seen on these days; the rule is chosen for them. A yes needs new days before it is a line of the live rule.
2. Waiting is a small пересидка: it is bounded by T of a second at most and by one more stop distance, and every cell shows its worst trade and МПУ. If the gain comes with a larger worst trade or drawdown, it is written as a trade of risk for money, not as a saving.
3. «Our own side's price» asks the book at the first print of our side after the stop's order arrives (up to 231 ms late, the verifier's count on one lot): the present exit already waits a little by the reader's convention. The base of the comparison is therefore the book AT the arrival, printed beside the stored one.
4. The bound may only move the loss from the price into the fills: a resting order is hit when the price comes back and left alone when it runs. The market part at the end of T holds these; it is printed apart.
