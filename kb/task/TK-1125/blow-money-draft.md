# Draft: the money of the blow against the book (amendment to PS-1510, H-505)

Owner words: «возможно это работает алгос и нужно что то поискать в стакане»; «глобально нам надо отделить … рост с обычным импульсным подходом / рост со зверским импульсным подходом»; «пока продолжай покать перекапывать»; «ты можешь погонять какие то микроструктурные вещи». Seen days 1 Oct - 18 Dec 2026, every contract, LYNUSDT out, four grids = one sample (sum / 4), 4 ms, R = 5 $, our own side's price, bands = 3-day blocks, 4 000 draws, 95 %. Stored fills, stored prints, stored books: no engine run, no download.

## Thesis
R rises with the $ in the book before the blow (PS-1510 A, base +0.22 R a tenfold [0.12..0.57]), and the refill of the book does not explain it. Guess of the critic: to move a deep book by 5 % in a second takes a large forced order (a liquidation, a stop), and its price comes back; a thin book is moved by any order. If so, the $ that made the blow carries the mark by itself, it is known at the send, and it is read from the prints alone, without a feed of the book.

## Marks, both known at the send
- **F** = log10 of the $ taken by the blow's own side (buys on a rise, sells on a fall) from the first print after `ref` to the print of the extreme `E`, inclusive (`whoblow.rs`: `ref`, `E`, the cut at the print that reaches `E`).
- **D** = log10 of the $ within 2 % of the best price on the side the blow eats, last book at least 1 s before the print of the blow (stored, `recheck/thin/books.tsv`).
- **V** = log10 of the $ of the day before.

## Counted blind first, before R is joined
1. F unknown, D unknown (more than 15 % of either = not read); F by hand against raw prints on 20 blows; quantiles of F - D; the share of blows with F < D (less taken than stood within 2 %, so part of the book was pulled) and with F > 3 D (refilled on the way); correlation of F, D, V.
2. 2.8 SE of the slope of MAIN, from R shuffled within the day.
3. **By arithmetic, no evidence:** a blow of 5 % goes through the 2 % band, so F is larger on deep lots unless the book was pulled. «F is larger on deep lots» therefore says nothing for the guess.

## MAIN, one word
The slope of R on F alone, on the lots of the base (cell 1504, 1 318 a grid). «The money of the blow pays» = above zero by its band; «the other way» = under zero; else «not told apart».

## The guess, by the point, no word
Slope of R on F and D together. D keeps under half of its slope alone and F stays above zero = the money explains the book. D keeps half or more = the book has its own part. F at or under zero beside D = the guess is refuted. By algebra the slope of F beside D is also that of F - D beside D (eaten against pulled), one number, not two.

## Labels, no word
V beside F; step of the day before beside F; the size of the blow in % beside F; `one` beside F; long / short; fine / coarse step; first / repeated; F at the model price (the part that is our own exit cost); thirds of F and thirds of F - D (borders = the thirds of the base's lots) with lots, R, $ and drawdown on one 500 $ deposit; without the coin that adds most; the 3 - 4 % blows cut by the past only.

## What it changes
- MAIN above zero and the money explains the book: F replaces D as the one frozen label for new days (never a third label beside it).
- Else D stays the label, and the guess is written as refuted or open.
- No live rule and no line of the frozen book changes on seen days.

## Self-deception
1. The guess was written after D's slope was seen on these same lots; F is correlated with D, so a slope of F alone is expected even if the guess is wrong. The guess is read only with both marks in.
2. About 60 differences are looked at by now on these days; this is one more look with one word.
3. F depends on the size of the blow: a longer way takes more $. The label «size beside F» is read before any sentence on money.
