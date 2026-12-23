# TK-1125: the money of the blow beside the book (PS-1511 part A, H-505)
**MAIN A: R on F beside D = +0.19 R a tenfold [0.04..0.61], 1 306 lots a grid - «the money adds to the book» (p 0.003 by the protocol's band, holds after Holm: part B 0.34).** By three stricter counts p 0.06 - 0.20, by coins as blocks 0.15. The skew is one block: without 3 - 5 December (263 lots a grid) +0.43, inside it -0.01.
**D beside F = +0.06 [-0.11..0.22]. Weak: without TAKEUSDT +0.13 [-0.02..0.59], inside a coin +0.06 [-0.09..0.35], model price +0.09 [-0.04..0.51].**

Owner: «возможно это работает алгос и нужно что то поискать в стакане» · «пока продолжай покать перекапывать».

## Blind counts (committed before R was joined; no R, no $ of a lot, no win or loss read)
Base (cell 1700 of the re-check map = cell 1504), 1 Oct - 18 Dec 2026, four grids: 5 271 lots (1 318 a grid), 1 344 distinct blows, stored prints and books, no engine run (`blow-money/blind-wide.tsv`).

| | every | fine step | long | short |
|---|---|---|---|---|
| lots a grid | 1317.75 | 411 | 662 | 655.75 |
| share of lots without F | 0 | 0 | 0 | 0 |
| share without D | 0.0087 | 0.0043 | 0.0079 | 0.0095 |
| share without W | 0.0173 | 0.0103 | 0.0177 | 0.0168 |
| median F / D / W (log10 $) | 5.31 / 4.67 / 5.28 | 5.62 / 4.99 / 5.58 | 5.35 / 4.69 / 5.30 | 5.29 / 4.63 / 5.27 |
| deep books: share F < W / F > 3 W | 0.23 / 0.006 | 0.21 / 0.005 | 0.28 / 0.006 | 0.20 / 0.005 |
| thin books: share F < W / F > 3 W | 0.38 / 0.030 | 0.32 / 0.019 | 0.41 / 0.026 | 0.36 / 0.035 |
| correlation F~D / F~W | 0.87 / 0.96 | 0.76 / 0.94 | 0.86 / 0.95 | 0.87 / 0.97 |
| correlation F~V / F~way | 0.49 / 0.10 | 0.35 / 0.10 | 0.46 / 0.19 | 0.51 / 0.05 |

- All unknown shares are under the 15 % limit. No lot has `E` printed after its order or after its bounce: F is known at the send.
- 162 of 1 331 blows with a book end over 10 % from the best price (W takes the 10 % band there).
- **F by a second path:** 20 blows (every 67th) from the exchange's public daily aggTrades files, exact decimals: own $, other $, print count and the time of `E` equal on 20 of 20 (`blow-money/check.tsv`).


## R joined (`blow-money/main.tsv`)
Gate: D alone = +0.2209 [0.1211..0.5677] on 1 306.25 lots, equal to the stored row of `thin.tsv`. 2.8 SE of MAIN A, marks moved within the day: 0.40.

| slope of F, R a tenfold, beside D unless said | value [95 %] | lots a grid |
|---|---|---|
| **MAIN A** | **+0.19 [0.04..0.61]** | 1 306 |
| F alone / D alone | +0.24 [0.12..0.66] / +0.22 [0.12..0.57] | 1 306 |
| D keeps beside F, share of its slope alone (no sentence) | 0.28 [-0.44..0.77] | 1 306 |
| beside D and V (V beside F alone: +0.03 [-0.06..0.11]) | +0.17 [0.04..0.60] | 1 306 |
| five classes of D, low to high | +0.17 · +0.33 · +0.29 · -0.06 · **+1.26 [0.68..1.81]** | 261 each |
| beside W (W beside F: -0.18 [-0.67..0.27]) | +0.41 [0.11..1.07] | 1 295 |
| fine step (day before) | +0.17 [-0.19..0.61] | 409 |
| long / short | +0.06 [-0.20..0.49] / +0.26 [0.09..0.83] | 657 / 650 |
| October / November - December | +0.55 [0.22..0.95] / +0.08 [-0.04..0.61] | 493 / 814 |
| beside `one` | +0.12 [-0.03..0.59] | 1 306 |

| on one 500 $ deposit (median F = 5.33, log10 $) | mean R [95 %] | lots | $ | drawdown $ |
|---|---|---|---|---|
| F over median, deep / thin book | 0.59 [0.40..0.80] / 0.18 [0.05..0.30] | 334 / 318 | 973 / 293 | 48 / 78 |
| F under median, deep / thin book | -0.55 [-0.90..-0.23] / 0.07 [-0.10..0.17] | 15 / 478 | -41 / 136 | 41 / 136 |
## Attacks
- The part of F the book does not give, moved within the day: 0.00 [-0.28..0.29]; the real slope is above 90 % of them (the verifier's 10 000). F moved alone (-0.04 [-0.17..0.08], above all 4 000) breaks its tie to D and is too narrow a test.
- The book 5 s before: F beside D +0.18 [0.06..0.57], D beside F +0.06 [-0.08..0.31].
- F in five classes of D: only the deepest class is above zero here, but it is not the bend of D: with five classes of D held beside it F keeps +0.31 [0.18..0.62] (verifier), +0.41 [0.29..0.69] (critic).

## Not checked
- No second path for W or for any slope; R is checked only by the gate (the same lots give the stored slope of D).
- F over a way of 5 % and more is the depth of that way, not who was forced (part B).
## Where it can go
1. **D at 100 k$ stays the frozen label for new days; F at 413 k$ (its median on the fine step) is a row.** On the fine step, as yes / no steps over the borders and not per tenfold, D adds beside F (+0.35 [0.07..0.59]) and F beside D is not told apart (+0.29 [-0.16..0.63]); as slopes +0.35 [-0.02..0.69] and +0.17 R a tenfold (the verifier's count). With D cut at its median the two agree on 84 % of the lots, where they do not D's lots are no worse (33 lots +0.55 against 33 at +0.30); at 100 k$ 29 lots +0.49 against 35 at +0.38. This departs from the letter of PS-1511 («F above zero and D not: F replaces D», read there as straight slopes on every contract) and was chosen after the look. F needs prints only: it takes D's place if over 15 % of the new lots have no book.
2. To try: F on deep books (class 5) is where it pays; the exit cost inside F (own price +0.19 against model +0.09) is worth one count.

The blind counts were pushed before R was joined (`dee5c288b`). Reproduce (srv): `tools/p42/tk1125/blow_money.sh` (blind), then `tools/p42/tk1125/blow_money_r.sh`.
