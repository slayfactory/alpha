# TK-1125 verifier: who makes the blow, tape marks (H-490, PS-1496 / 1497), 23.12.2026

Object: `t3/tk1125-who-blow` @ 951e6f1a94ea54ddf0bde0d2d4f87c6f79a79d37 (15 files, +1 900 over 5db68fa40). 1 Oct - 18 Dec 2026, seen days, LYNUSDT out.
**Verdict: RETURN.** The marks are right on every blow and nothing looks ahead. The money is not that of one 500 $ deposit, and with the deposit the main row moves to the edge of the word. The price step is wrong on 957 of 6 095 trades.

Scope vs owner words: «возможно это работает алгос и нужно что то поискать в стакане» - the tape part only, the book part named as later; «про роботов не понял. в чем их роботность» - the note has the figures (clock, one millisecond, equal sizes) and no plain sentence that answers him.
Speed first: no engine run; marks of 3 659 blows with a day of tape each by my own decoder in under 2 min on 3 threads; every recount from stored tables in under 2 min.
## 1. What holds (own count, own code)
- **Marks from the raw prints, own `.tk` decoder:** time of E, `one`, `orders`, `place`, `twins`, number of prints: equal on 3 659 of 3 659 blows.
- **No look ahead:** of 6 095 fills E comes before the bounce print in 3 466 and in its millisecond in 2 629, there cut at the print (`whoblow.rs`, `marks`). Never later. `twins` ends 1 s before the first moving print.
- **`who-money`:** all four prices, both sides, months: equal to 0.1 $. **`who-tests`, own-side:** borders, counts, R, $, October / Nov - Dec equal; `one` rises -0.28 [-0.58..0.00], Holm 0.20 - 0.23; the other three 0.8.
- **`who-gate-a`:** 0 of 3 316 before the cut; after it `one` 2, `orders` 4 (`cut.log`). 80 blows changed by the cut, 156 reach E before the first moving print: equal.
- Tests are real (values by hand for a rise, the cut at E, Holm, the refusal of a sum above the model). Not covered: the hour's mean in `twins`, the join in `trades`.
## 2. Defect one: no 500 $ limit in any money table
`whoblow_read.rs` (`money`, `one_test`, `place`) divides the sum of the grids by 4 and by `DEPOSIT`; it never refuses a lot. The note calls this «one 500 $ book». Without a limit a grid holds up to **5 272 - 6 327 $ at once**. With the limit of the other books (`grant`: by phase, entry time, coin):

| own-side $ | as in the note | with 500 $ | after-book, with 500 $ |
|---|---|---|---|
| trades a grid | 1 524 | 1 334 | 1 334 |
| rises / falls / all | 528 / 548 / 1 077 | **448 / 510 / 958** | 329 / 625 / 954 |
| drawdown, all | 185 | 144 | 191 |
| `one` rises, bottom / top third | +403 / +1 | **+413 / -41** | |

Last print 1 332, model 1 799. By months, own-side: rises 157 / 291, falls 508 / 2.

**The four tests on the lots the deposit takes:**

| mark, side | own-side | Holm | after-book | Holm |
|---|---|---|---|---|
| `one` rises | **-0.37 [-0.66..-0.09]** | **0.04 - 0.05** | -0.39 [-0.70..-0.08] | 0.055 - 0.06 |
| `one` falls | -0.13 [-0.43..0.17] | 0.8 | -0.11 | 0.9 |
| `twins` rises | +0.12 [-0.18..0.43] | 0.8 | +0.12 | 0.9 |
| `twins` falls | +0.34 [0.04..0.64] | 0.08 - 0.09 | +0.28 | 0.21 |

- `one` on rises: same sign in October (-0.58) and Nov - Dec (-0.25), without BTWUSDT (-0.31), in both halves of the step, at all four prices. With the exits that have no book charged as in all-coins Holm is 0.03 at both prices.
- **By the letter the word stays «not seen»:** PS-1497 names all filled orders, and the after-book sum is the lowest with the deposit. But «none is seen» without this row tells less than the count: it is the one mark to carry to days not seen. My cut is a further look on seen days, not a word.
## 3. Defect two: the price step
`whoblow.rs:414` takes `day_tick`, the common divisor of all prints. `blowlist::grid_step` says why that is not the step (prints off the grid), and card item 15 names the same repair for `liquidity.rs`. Too fine by 2 - 10 times on **609 of 3 659 blows, 957 of 6 095 trades, 14 coins** (AGTUSDT, BTWUSDT). Marks and tests do not move; the columns beside them do:

| | note: step bottom / top, halves | right step | step of the day before |
|---|---|---|---|
| `one` rises | 0.0055 / 0.020, -0.26 / -0.12 | 0.0082 / 0.028, -0.10 / -0.19 | 0.0082 / 0.030, -0.08 / -0.17 |
| `one` falls | 0.0083 / 0.027, 0.00 / -0.13 | 0.0134 / 0.033, -0.18 / -0.03 | 0.0132 / 0.033, -0.18 / -0.03 |
| `twins` rises | 0.009 / 0.020, -0.37 / +0.36 | 0.016 / 0.023, -0.43 / +0.41 | the same |
| `twins` falls | 0.016 / 0.024, +0.34 / +0.15 | 0.024 / 0.031, +0.15 / +0.23 | the same |

«A quieter coin with a coarser step» holds. The step of a whole day reads prints after the blow; as a control beside a mark it changes nothing.
## 4. Sentences
1. `twins` on rises loses its sign inside the halves: PS-1497 point 6 calls that «a mark of the coin». The note gives the figures, not the label.
2. «`orders` falls with size, most at 6 % and more»: true for rises (41 -> 20), not for falls (43 -> 31 already at 4 - 5 %, 25 -> 18 at 6 %).
3. «Quantities repeat more after an earlier burst»: the same minutes hold 3.5 - 8 times more prints (388 -> 1 928 - 3 203, 411 -> 1 472 - 1 876), and more prints give more repeats by themselves. Not separated; say so.
4. **`clock` has no sentence, and there is one:** no timer of whole seconds (5.3 / 4.9 %, chance 5), but in the first 2 s of a quarter hour 160 blows of 20 417 against 45 by chance, on 96 coins, 65 days, 141 different quarter hours. Under 1 % of the blows: a trace of timers, not a filter.
5. Looks: the note says 4 tests. Read were 4 tests at 4 prices, before and after the cut, 2 more with 156 unknown (34 rows), and `place` at 4 prices. One line.
6. Seen days said; rises and falls apart. «Both» stands in the note and not in `who-money.tsv`. Card item 13 («at the critic») contradicts item 18; H-490's next step is the old one.
## 5. To repair
The 500 $ limit in who-money, who-tests, who-place, with an «all» row (thirds of all fills beside it, as registered); `grid_step`, the day before; the texts of § 4; card items 13 and 18, H-490.
## 6. CI and merge
GC 51216048655 and Quality 51216048330: success on exactly 951e6f1a9. all-coins is in master (2397ad20d); a trial merge has no conflict, and all-coins touches only `wickentry/book/`, which these files do not use. The merged tree was not compiled.
Not checked: the book walk itself, the rows of the 2.5 % list by blow, `who-class` medians, the book marks.

RETURN t3/tk1125-who-blow 951e6f1a94ea54ddf0bde0d2d4f87c6f79a79d37
