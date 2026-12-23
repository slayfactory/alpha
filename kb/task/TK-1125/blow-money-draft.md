# The money of the blow beside the book, and who had to trade (amendment to PS-1510, H-505)

Owner words: «возможно это работает алгос и нужно что то поискать в стакане»; «глобально нам надо отделить … рост с обычным импульсным подходом / рост со зверским импульсным подходом»; «пока продолжай покать перекапывать»; «ты можешь погонять какие то микроструктурные вещи». Seen days 1 Oct - 18 Dec 2026, every contract, LYNUSDT out, four grids = one sample (sum / 4), 4 ms, R = 5 $, our own side's price, bands = 3-day blocks, 4 000 draws, 95 %. Stored fills, stored prints, stored books, the exchange's small public files of open interest; no engine run. Written after the critic's FIX with five texts (`docs/research/reviews/tk1125-critic-2026-12-23-blow-money.md`), taken as given.

## Thesis
R rises with the $ in the book before the blow (PS-1510 A, base +0.22 R a tenfold [0.12..0.57]); the refill of the book does not explain it. Guess: a deep book is moved by 5 % only by those who must trade (positions closed), and that price comes back; a thin one is moved by anybody.

## Marks
- **F** = log10 of the $ taken by the blow's own side from the first print after `ref` to the extreme `E` of the order that was filled, cut at the print that reaches it (`whoblow.rs`). Known at the send, read from the prints alone.
- **D** = log10 of the $ within 2 % of the best on the side the blow eats, last book at least 1 s before the print of the blow (stored). Known at the send.
- **W** = log10 of the $ that stood from the best price to `E` on the eaten side, same book, between the stored bands by a straight line; blows over 10 % take the 10 % band and are counted apart.
- **V** = log10 of the $ of the day before.
- **O** = change in % of the open interest over the 5-minute interval that holds the blow, and of the interval before it. Known only minutes after the send: a mark of the reason, never a label for the robot.

## A. The money beside the book (H-505)
- Blind first: F, D, W unknown (over 15 % of any = not read); 20 blows by hand against raw prints; quantiles; shares with F under W and over 3 W, deep and thin; correlations.
- **MAIN A:** the slope of R on F beside D, lots of the base (cell 1504). «The money adds to the book» = above zero by its band; «the other way» = under zero; else «not told apart», with 2.8 SE printed (about 0.36 R a tenfold, model). F alone and D alone stand beside it without a word: F alone is expected above zero either way.
- The share D keeps is printed with its band and carries no sentence: with a noisy F the book «keeps half» though the money is all (model, 71 % of draws). Over a way of 5 % and more F is the depth of that way; it does not say who was forced.
- **What it changes:** F beside D above zero and D beside F not: F replaces D as the one frozen label for new days, border = the median of F on the fine step, fixed before the new days. Both above zero: D stays, F is a row. F not above zero: D stays, F is closed as a label. No live rule changes.
- Labels, no word: V beside F (first), F beside D in five classes, F beside W, fine step only (step of the day before), long / short, October / Nov - Dec, inside a coin, `one` beside F, the model price, without the coin that adds most; F over / under its median by deep / thin with lots, R, $ and drawdown on one 500 $ deposit.

## B. Who had to trade: the open interest
- Seen before: blind on 603 of 1 344 base blows it falls in 79 % [70..86] of the deep-book blows and in 57 % [49..67] of the thin (+21 points [12..31]); R was not read. The stored days were picked for listed coins.
- Blind first: the files of the days of every base blow; share with a value, the same table by deep / thin, long / short, fine / coarse, the interval before.
- **MAIN B:** R of the lots where the open interest fell over the blow's 5 minutes less the rest, beside D. «Closing pays» = above zero by its band. Refuted = the band's upper edge under 0.15 R. Else «not told apart». It sees about 0.3 R (model). More than 15 % unknown = not read.
- **A limit written ahead:** the 5 minutes run past our entry, so a price that came back may itself close positions. Beside MAIN B stands the same count on blows whose interval ends within 60 s after the entry and on those that end later; if only the later ones carry it, no sentence on the reason.
- Labels, no word: long / short, fine / coarse, deep / thin by fell / rose (four cells: lots, R, $); rises on a thin book with new positions opened (the owner's «зверский» rise, a guess: it does not come back); the change in thirds.

## Two words are read (A and B): Holm over both.

## Self-deception
1. The guess was written after D's slope was seen on these same lots.
2. About 60 differences are looked at by now on these days; these are two more words.
3. F over the day's volume was read before (feature 3, `meta-thirds.tsv`, blows of 4 %, $ a trade by thirds: rises -0.07 / +0.65 / +0.13, falls -0.47 / +0.86 / +0.14): no line.
4. R steps up near 100 k$ of D, it is no line; F beside a straight D may only mend the bend, so F is also read in five classes of D.
5. Already read, against «one large order»: the more of the way one millisecond makes, the less a rise pays (-0.28 R [-0.58..0.01]).
