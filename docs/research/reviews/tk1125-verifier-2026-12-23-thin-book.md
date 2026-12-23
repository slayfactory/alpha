# TK-1125 verifier: the thin book before the blow (PS-1510 A), 23.12.2026

Object: `t3/tk1125-thin-book` @ 270c90688c2e3ab1e8a171f555d755f71a7d6857 (8 files, +598 over the landed map 28d5ca319). Seen days, 1 Oct - 18 Dec 2026, LYNUSDT out.
**Verdict: RETURN, for the text only.** S, every slope, the word «refuted» and the code are right. The first sentence of the result says more than the table: by the ratio it names nothing is seen, and over a third of the slope is the cost of our own exit, which the note does not tell.
Scope vs owner words: «возможно это работает алгос и нужно что то поискать в стакане» - one measure of the book, one test, no new run of the engine.
Speed first: no fetch; 700 books and their days of prints in under 2 min on 3 threads; the regressions in under 2 min side by side; the old tables again in 35 s.

## 1. S by my own path
Own Rust reader of the stored book files and of the raw prints, on every blow whose hour lies in the store (the executor's fetched hours are gone, so this is the part of the coins other passes asked for):

| | blows (rises / falls) | best bid and ask, age, $ in the 2 % band | $ of the day before from raw prints | the print of the blow reaches 3 % / 5 % in 1 s |
|---|---|---|---|---|
| 3 - 4 % | 196 (109 / 87) | equal on 196 | equal on 196 (1e-6) | 196 |
| base | 427 (233 / 194) | equal on 427 | equal on 427 | 427 |

The side is right (asks on a rise, bids on a fall), the moment is 1 s before the print of the blow, median age 14 - 16 ms. Unknown: 24 of 3 194 lots (0.75 %) and 46 of 5 271 (0.87 %), all old or unanswered books; no book ends inside the band.

## 2. The slopes, own regression from the stored lots
| | the note | mine |
|---|---|---|
| MAIN, 3 - 4 % (792.5 lots) | +0.350 [0.0002..0.675], 2.8 SE 0.446 | +0.3496 [0.02..0.68], 0.45 |
| base (1 306) | +0.193 [0.09..0.53], 0.325 | +0.1926 [0.08..0.54], 0.34 |
| step, price, age beside S; long, short; fine step; the $ alone; S alone; 5 s | 18 rows | points equal to the fourth digit |
| the step's slope, share taken by S | 36 % / 18 % | equal |
| without POWERUSDT / BULLAUSDT | 0.320 / 0.153 | equal, and they are the right coins |

By coin in place of blocks: [0.15..0.56] and [0.02..0.33]. By month above zero in all six (3 - 4 %: 0.07 / 0.72 / 0.28; base 0.48 / 0.63 / 0.05).
**The word by the letter:** «refuted» = at or above zero as a point on both sets. It is; under 15 % unknown. Right.

## 3. Attack (b): why S alone gives nothing
S is mostly the day's volume with a minus: its correlation with the volume is -0.79 / -0.69, with the $ in the book +0.12 / +0.31. The volume alone goes WITH R (+0.21 [0.06..0.36] / +0.11 [0.04..0.21]), the $ alone too (+0.43 / +0.22). The ratio takes one good sign from the other. It adds up: 0.350 - 0.452 x 0.912 = -0.062; 0.193 - 0.238 x 0.749 = +0.015. Beside the $, the volume has +0.10 [-0.04..0.26] / +0.05 [-0.05..0.14]. So what goes with R is **the $ in the book itself**, not the book against its volume. Thirds by the $: R -0.21 / 0.17 / 0.50 and 0.10 / 0.10 / 0.48; thirds by S: 0.23 / 0.13 / 0.10 and 0.13 / 0.32 / 0.23.

## 4. What the note does not tell: our own exit
R is at our own side's price, so a thin book also costs us more at the way out. The gap between that price and the model's has a slope of its own: +0.13 [0.005..0.175] and +0.07 [-0.09..0.13], **37 % of the slope on both sets**. At the model's price MAIN is +0.22 [-0.10..0.66], the base +0.12 [0.01..0.54]. The word does not move (both points above zero).

## 5. To repair (text)
1. Result 1: «so the lot pays more where the book holds more $ for the day's volume» → «at the same day's volume the lot pays more where the book holds more $; the ratio itself (S alone) shows nothing: -0.06 [-0.24..0.08], +0.01 [-0.10..0.11]».
2. One line from § 4, and in «Where it can go» 1: this part is counted, the refill is the guess; «a book that is deep for its volume» → «a deep book».
3. «+0.30 R for one SD», «+0.17 R»: S does not move by 0.86 at the same volume but by 0.53 / 0.64, so +0.19 R and +0.12 R (2.8 SE 0.24 and 0.21).
4. Attack (b): the reason from § 3 in one line.
As labels, if wanted: inside one coin +0.46 [0.10..0.80] / +0.08 [-0.08..0.39].

## 6. Code, merge, CI
- No look ahead: the book is before the print of the blow, the volume and the step are of the day before. `fresh_3_4` moved out of `step_table` unchanged. **`book recheck` without the new flags, run by me with their binary: 8 of 8 tables equal the committed ones; `thin.tsv` equals git.**
- Tests are real (side, moment, old book, shuffle inside the day). Not covered: the join in `rows_of` and the three branches of the word.
- Merge with master 9ed813572: no conflict; `recheck.rs`, `read.rs`, `walk.rs`, `quotes.rs`, `tsv.rs` are the same there, `mod.rs` adds other commands. By reading it compiles; not built.
- GC 51226072134 (ubuntu, windows, one worker) and Quality 51226072201: success on exactly this SHA.
Not checked: S on the fetched hours, the vendor's files, the 4 000 shuffles by an own draw.
RETURN t3/tk1125-thin-book 270c90688c2e3ab1e8a171f555d755f71a7d6857
