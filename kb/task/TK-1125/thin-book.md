# TK-1125: the thin book before the blow (PS-1510 A) - word: **refuted**

Owner: «пока продолжай покать перекапывать» · «возможно, это работает алгос и нужно что то поискать в стакане».
S = log10 of the $ within 2 % of the best on the side the blow eats (asks on a rise, bids on a fall), last book at least 1 s before the print of the blow, less log10 of the $ of the day before. Seen days 1 Oct - 18 Dec 2026, every contract, LYNUSDT out, four grids = one sample, R = 5 $, 3-day blocks, 4 000 draws. All lots taken, no deposit. Table: `macd-exit/recheck-thin.tsv`.

## Result
1. **«A thin book pays» is refuted: the slope of R on S is above zero on both sets**, so the lot pays more where the book holds more $ for the day's volume.
2. Share of lots without a book 0.75 % (3 - 4 %) and 0.87 % (base), limit 15 %; no book ends inside the 2 % band.
3. 2.8 SE: 0.45 R a tenfold, 0.38 R for one SD of S (0.86) on the 3 - 4 % blows; 0.32 and 0.29 on the base. The model said 0.15.
4. **MAIN, 3 - 4 % blows (792.5 lots a grid):** +0.35 R a tenfold [+0.0002..0.67], about +0.30 R for one SD. The lower edge is at zero.
5. **Base (1 306 lots):** +0.19 [0.09..0.53], about +0.17 R for one SD.

## Labels, no word (slope of S, R a tenfold)
| | 3 - 4 % blows | base |
|---|---|---|
| beside the step of the day before | 0.32 [-0.03..0.63] | 0.13 [0.02..0.47] |
| beside the price | 0.31 [-0.05..0.63] | 0.17 [0.07..0.50] |
| beside the listing's age | 0.33 [-0.03..0.65] | 0.20 [0.09..0.53] |
| long / short | 0.35 [-0.28..0.66] / 0.33 [0.06..0.90] | 0.23 [-0.04..0.65] / 0.16 [0.04..0.54] |
| fine step only (day before) | 0.60 [0.09..1.17], 242 lots | 0.58 [0.23..0.99], 409 lots |
| without the coin that adds most | 0.32 [-0.04..0.62] (POWERUSDT) | 0.15 [0.04..0.55] (BULLAUSDT) |

**The step's slope, S beside it:** -0.26 to -0.16 on the 3 - 4 % blows (S takes 36 % by the point), -0.32 to -0.26 on the base (18 %). Without S the step there is -0.26 [-0.52..0.03] and -0.32 [-0.47..-0.20].

## Attacks
| | 3 - 4 % blows | base |
|---|---|---|
| (a) the book 5 s before instead of 1 s | 0.51 [0.28..0.83] | 0.21 [0.09..0.56] |
| (b) the $ alone, the volume nowhere | 0.43 [0.11..0.73] | 0.22 [0.12..0.57] |
| (b) S alone, no volume beside it | -0.06 [-0.24..0.08] | 0.01 [-0.10..0.11] |
| (c) S shuffled within the day, mean [95 %] | 0.03 [-0.08..0.15] | 0.04 [-0.06..0.13] |

- (a): an older book gives the same sign and no smaller, so the sign is not the blow emptying the book.
- (b): beside the volume, S and the raw $ give one slope by algebra. **S alone gives nothing:** the sign is «more $ in the book at the same day volume», not «S».
- (c): gives nothing, and the real slope is above every one of 4 000 shuffles.

## Part D of PS-1510, what touches it
- The hole thesis was written after a look; here its direct reading of the book has the other sign.
- This is one more difference after about 36 looked at; no correction for them is made.
- The 3 - 4 % blows were already used for the step, the ten minutes and the bounce; only S was unread on them.
- A word on seen days changes no live rule and no line of the frozen book.

## Not checked
- The point lies near the lower edge of its band (base 0.19 in [0.09..0.53]): the draws are skewed; which blocks do it was not counted.
- Books over 2 s old count as unknown (the walk's rule). The queue and who stands in the book are not read.
- 4 360 moments were asked, not the 3 200 of the brief: both sets and both lags.
- No second path for S itself: tests by hand cover its side, moment and unknown books.

## Where it can go
1. What works: nothing to add to the rule. Why the sign turned (guess, not counted): a book that is deep for its volume refills after the push, a thin one keeps moving.
2. To try next: the $ in the book beside the day volume as one label on new days, with the fine step (there it is largest); the same book 1 s before against the first and the repeated blow.

Reproduce: `tools/p42/tk1125/recheck/thin.sh` (srv, wall 252 s, 1 022 hours fetched), `book recheck --thin-moments / --thin-books`, `book quotes`.
