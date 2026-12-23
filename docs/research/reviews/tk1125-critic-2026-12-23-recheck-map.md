# TK-1125 critic: the reading of the re-check map (PS-1508), 23.12.2026

Object: `kb/task/TK-1125/recheck-map.md` and `macd-exit/recheck-*.tsv` @ c22774917. My counts: the stored lots of `/data/tk1125/recheck/` in my own table (gate: base 213.82 R fine, 293.21 R all, the note's to the digit), bands = 3-day blocks. Scripts and outputs: `/data/tk1125/critic-recheck/e0 - e12`. The marks before the blow come from the two built readers (`book recheck`, `book meta calm`) on cut lot files. No engine run, nothing after 18.12.2026.

**Verdict: FIX, 8 texts (§ 7). The counts are right and the words follow the protocol. Three words mislead the owner: «carries» for the wide stop, «can go» for the 1 % stop and for 15 s. The rule of the peak, mine, was badly made.**

Scope vs owner words: «перепроверить заново весь пул» - 9 of the 14 rules were moved; never taken out: the stop as such, post-only, the list. «взлом системы за счет риска» - P22 is one: more R by a bigger lot.
Speed first: stored tables, 7 - 60 s a script, at most 3 threads; the longest was the bounce label by block, about 5 minutes on 3 threads.
Drop basis: step under 0.01 % (ours, seen, leaves out 910 of 1 318 lots with +79 R); LYNUSDT (ours); «can go» / «carries» in R (ours, not checked for lot size, see § 2).
False positive: fine step: October 63 % of the $, ten best blows 27 %, best coin 19 %, last quarter of the days 17 %. Every contract: 57 / 25 / 17 / 19 %.
False negative: stop 0.5 has the same mean/SD of a day (0.50 against 0.52) with a drawdown of 34 instead of 42 and the worst trade at -9 $ instead of -18; it looks poor only because its lot is half.
Cell of the two axes: the fine-step book leans to true+; its size is partly false+ (§ 1).

## 1. How much of the base is the fit
- **The peak rule cannot tell a fit from a real hump,** and in R it punishes the wide stop by arithmetic. At an equal SD of the daily $ (mean/SD, base less the mean of the neighbours):

| | blow | bounce | stop | exit | fires |
|---|---|---|---|---|---|
| fine step | 0.06 [-0.08..0.18] | 0.04 [-0.04..0.12] | 0.04 [-0.01..0.09] | 0.01 [-0.03..0.06] | 0 of 4 |
| every contract | 0.07 [-0.06..0.18] | 0.09 [-0.00..0.20] | **0.11 [0.02..0.20]** | **0.06 [0.01..0.14]** | 2 of 4 |

- **The size of the fit (model):** blocks drawn again, the best cell of each rule taken, its gain compared with its true one. It adds the rules up and does not see choices made before the map (the entry itself, the step).

| | fine step | every contract |
|---|---|---|
| stored, 79 days | 1 039 $ | 1 360 $ |
| fit of the four numbers / of all nine rules | 17 / 29 % | 31 / 53 % |
| stored less the fit | 740 - 860 $ | 640 - 940 $ |
| the same at the rate of November - December | 450 - 530 $ | 450 - 660 $ |
| **what a fair reader expects of 79 new days (model)** | **about 500 $**, 6.5 a day, 0.4 R a lot | **about 550 $**, 7 a day |
| one SD of a 79-day sum (measured) | 226 $ | 296 $ |

- The larger unknown is the days, not the numbers: October less November - December 11.4 $ a day, p 0.05. At the worst price of the exit take four fifths of it on the fine step, three fifths on every contract.
- **Against the fit:** the numbers were chosen on listed coins (spec v7), the step was not. On the fine step, coins that were never in the list make +0.82 R [0.58..1.06] (122 lots, 34 coins); all lots outside the list +0.49, inside +0.57. Blows of 3 - 4 %, on which nothing was chosen, make +0.44 [0.20..0.73].
- The border of the step: chosen on one half of the blocks (0.01 % in 49 % of the draws), the other half gives 0.81 of mean/SD a block, every contract 0.79. R a lot holds (0.45 and 0.46). So the step makes better lots, not a proven better book.

## 2. MAIN 1: the words and the rules
**P20, P21 and P22 are one answer: the sum of R measures the lot.** 5 $ at the stop: a narrower stop is a bigger lot.

| stop | mean lot, $ | sum in % of price, fine | the same, every contract | $ at the base's daily SD, fine / every | the same at the worst price | worst 1 % of lots, R |
|---|---|---|---|---|---|---|
| 0.15 of the blow | 444 | 219 | 280 | 932 / 755 | 545 / -65 | -5.0 |
| 1 % of the price (P22) | 464 | 299 | 368 | 1 008 / 1 064 | 694 / 69 | -5.1 |
| **0.25 (live)** | 299 | 378 | 526 | 1 039 / 1 360 | 839 / 836 | -3.3 |
| 0.35 (P20) | 216 | 397 | 635 | 994 / 1 318 | 869 / 945 | -2.4 |
| 0.5 (P21) | 153 | 384 | 646 | 995 / 1 266 | 883 / 941 | -1.7 |

- Per $ of position a wider stop loses nothing (0.35 on every contract +109 % of price [4..233]); a narrower one does (P22, fine -79 [-154..-12]). At an equal daily SD 0.25 / 0.35 / 0.5 are not told apart in either book.
- «Can go» for P22 is the hack he named: on every contract the worst price leaves 98 $ of 1 239 with a drawdown of 581.
- **P09:** the +38 R are one coin on one block (IRYSUSDT, +38.4). At the base's daily SD 746 $ against 1 039; every contract -0.16 [-0.24..-0.03] on mean/SD. By R «can go», by risk worse.
- P23, P24 stand by both measures (P24 -0.17 [-0.28..-0.05] fine; both by band on every contract).
- P13 on the coarser steps: -35 R [-69..-6]. One MACD is free on the fine step only.

**The table for the owner** (fine step unless said; risk = mean/SD of the daily $):

| # | rule | state | the count behind it |
|---|---|---|---|
| 1 | coins «Список» | can be replaced: price step under 0.01 % | inside the fine step listed coins +0.57 R, others +0.49; not a cell of the map, the step waits for new days |
| 2 | blow 5 % | carries against 3 % on every contract; the number 5 itself not decided | 3 %: 385 $ with drawdown 693. Fine: 3 / 4 / 6 % the same at equal risk |
| 3 | quiet 60 s | not decided | 300 s: -8 R [-24..6]; 15 s: one coin |
| 4 | bounce 2 % | not decided | 1 %: -1 R [-59..47]; 3 %: -50 R, at equal risk -0.08 [-0.18..0.03] |
| 5 | end of the millisecond | measurement, keep | not in the map |
| 6 | 4 ms | fact, the most sensitive number | 1 ms later at the entry: 868 $ instead of 1 039 |
| 7 | limit exactly at the extreme | carries on every contract; fine step not decided | 0.1 % beyond: -90 R [-173..-24]; fine -20 [-45..3]. Post-only was not moved |
| 8 | fill beyond our price | fact, keep | - |
| 9 | life by MACD 6/52/21 | can be replaced by the MACD of the exit | -3 R [-24..29]; not on the coarser steps |
| 10 | stop a quarter of the blow | not decided from 0.25 to 0.5; narrower is worse at the worst price | table above; a trade without a stop was not run |
| 11 | exit by the MACD colour | **carries** | stop or target instead: -61 and -64 R; bent forms -57 and -71. Periods 8/70/28 - 18/156/63 within 0.03 of risk; his 2/39/15 -86 R [-132..-44] |
| 12 | 5 $ at the stop, 500 $ | his | - |
| 13 | exit price | fact | worst reading 839 $ of 1 039 |
| 14 | fees | his | - |

Carries 3 (2, 7, 11), can be replaced 2 (1, 9), not decided 3 (3, 4, 10), facts and his own 6.

## 3. The price step
- «Carries» is right by the letter and hangs on a hair. My recount of the same lots: -0.27 by days [-0.52..0.02], by coins [-0.53..0.01]; with the month in the regression -0.18 [-0.52..0.13]. Without any one coin -0.31 to -0.20.
- What holds: the order of the classes is the same on two sets of different blows, +0.52 / +0.15 / -0.07 and +0.44 / +0.08 / -0.16.
- Inside one coin: base -0.06, 3 - 4 % blows -0.77, both together **-0.35** (days [-0.51..-0.02], coins [-0.54..-0.15]). The two sets disagree; three coins make half of the second. Coins whose step was changed show no sign (+0.01 to +0.27 and +0.17 to +0.13).
- «Nobody had opened» is a little too much: `new-highs-curve.tsv` holds the mean R of blows of 3 - 4 % by size; not by step.
- **May be said:** "Coins with a fine step pay more a trade, on two sets of blows of the same 79 days. How much, and whether it is the step itself, is not shown."
- **3b is worth its 7 minutes, not before the texts.** If the book is the whole reason, the word comes in 75 - 98 % of the draws when «at least half» is read by the point, in 2 - 21 % when by the band (model, slope -0.27); it is refuted by mistake in 0 - 2 %. The protocol does not say which. → fix it before the pass: "the half is read by the point, the band is printed". It can give a mark that works on every contract and has no border; it decides nothing about the honest look.

## 4. One mark or three: two
Fine step, R a lot, difference with its band; «new» = blows of 3 - 4 %, on which none of the marks was found (this look uses them up):

| mark | base (406 lots) | new (237 lots) | new, coarser steps (556) |
|---|---|---|---|
| ten minutes over 14.6 % less under | -0.42 [-0.81..-0.08] | -0.28 [-0.86..0.41], p 0.09 | -0.56 [-0.93..-0.24] |
| repeated less first (another 4 % within ten minutes) | -0.42 [-0.79..-0.08] | -0.24 [-0.78..0.44] | -0.52 [-0.88..-0.24] |
| in one run less after a bounce | -0.45 [-0.80..-0.10] | **-0.53 [-0.97..-0.12]** | **-0.45 [-0.94..-0.02]** |

- **The ten minutes and «repeated» are one mark:** 84 % of the lots in the same class, correlation 0.65 - 0.69. **The bounce is another:** correlation 0.06 - 0.24 with both, and it keeps its sign inside «first» (-0.51 and -0.46).
- On the coarser steps of the base neither works (-0.05 and +0.09). On fine rises of 4 - 5 % the bounce had the other sign (-0.13, `tk1125-critic-2026-12-23-meta-reading.md` § 4). Its definition moves lots too: 41 rises «in one run» here, about 97 there. So it is a candidate, frozen as `before()` in `recheck.rs`.
- **Simplest to carry: «first or repeated».** No border to choose, the robot knows it from its own blows, and the key nearly exists (`bq=600`: the quiet minute made ten; its own 5 %, one side). Drop the 14.6 %. The bounce goes beside it as the only second label: better on new blows, three numbers of ours inside.
- **His split of the rises, fine step, both sets together:**

| rise | lots | R a lot |
|---|---|---|
| ordinary approach: the first blow in ten minutes | 256 | +0.58 [0.40..0.78] |
| beastly approach: a repeated one | 108 | +0.02 [-0.32..0.41] |
| after a bounce / in one run | 268 / 95 | +0.58 / -0.05 |
| first and after a bounce / all other | 199 / 164 | +0.71 [0.50..0.92] / +0.06 [-0.21..0.34] |

- Falls need no split (+0.64 first, +0.50 repeated). On the coarser steps a rise earns nothing either way (-0.03 and -0.03).
- **His own example does not obey it:** rises of POWERUSDT make -0.18 R as first (26 lots) and -0.05 as repeated (23).

## 5. The shorter life of the order (P26): a draw
- It removes 176 lots a grid (13 %) worth -12 R [-41..15]; on the fine step 47 lots worth -0.7 [-13..10]. The lots kept are the same to the cent.
- 105 against 156 is one fall, 5 - 11 December. With days drawn again the drawdown is lower in 89 % of the draws, by 16 $ at the median [-39..+9]. Fine step 40 against 42. Mean/SD +0.05 [-0.00..0.10].
- I found it on these days after seven cuts, so the lean is mine. It would be a third MACD where the owner asked for one: not into the rule.
- H-502 (take the order back by the size of the return) has its count now: lots with a return of 75 % and more make +0.60 R, 50 - 75 % +0.66, 25 - 50 % +0.38. The late return is not the bad one; this key should not be built.

## 6. What to try next
1. **The honest look: a question to the owner** (В-358). Engine about 4 min a grid for 79 days, so about 40 min for 181, the walk of one cell a minute or two (model); for the past months only the list's coins are prepared (`retune-v3/ctx/old`, 59 in April), without the step of the day; the tables for every contract come first, their cost is not counted.
2. **The true delay,** the smallest post-only orders on the real account. One millisecond at the entry costs 171 of 1 039 $ as a point (mean/SD -0.11 [-0.21..-0.03]), more than any rule not decided. Money and an order: his word.
3. **`bq=600` as one cell,** with both labels beside it: about 16 min of engine, a few minutes of walk, no code.
4. **MAIN 3b** with the point rule: 7 min of the server, about 100 lines and a review.
5. **Stop 0.35 beside 0.25 at equal risk:** free, stored. At the worst price 869 against 839 $ (fine), 945 against 836 (every), and the worst lots are a quarter smaller: less hangs on the exit's price.

**One sentence for the look:** "One book, written before it is opened - the live rules with MACD 12/104/42 for both the order and the exit, price step of the day before under 0.01 %, 4 ms, 5 $ at the stop - and one word, «$ above zero»; beside it, without a word, every contract, first against repeated, after a bounce against in one run, and R by month." 181 days see a gap of 0.43 R between first and repeated in 97 % of the draws, of 0.28 R in 70 % (model).

## 7. Texts for the note
1. Result 1, after «(+70 [18..144])» replace the last sentence → "By the letter of PS-1508 «the live number is a fit». The rule is weak: a real hump fires it too, and in R a wide stop loses by its smaller lot. At an equal SD of the daily $ it fires in 0 of 4 on the fine step and in 2 of 4 (stop, exit) on every contract. The fit is about 17 - 29 % of the sum on the fine step, 31 - 53 % on every contract (model)."
2. Result 2, add → "The words for the stop measure the lot, not the rule: at an equal daily SD 0.25, 0.35, 0.5 and 1 % make 1 039 / 994 / 995 / 1 008 $. P22 is no replacement: at the worst price every contract keeps 98 $ of 1 239. P09: its +38 R are one coin on one block, at equal risk 746 against 1 039 $. For the owner neither «can go» is a word to act on."
3. Result 3, add → "On the coarser steps it loses 35 R [-69..-6]: one MACD is free on the fine step only."
4. Result 5, add → "A fair reader should expect about 500 $ of 79 new days on the fine step and 550 $ on every contract, one SD 226 and 296 (model: less the fit, at the rate of November - December)."
5. Result 6: «nobody had opened» → "read before only as a mean by size"; add → "By coins the band touches zero, with the month in it too (-0.18 [-0.52..0.13]). The order of the three classes is the same on both sets; the size and the reason are not shown."
6. Labels, under the table → "«A rise in one run» and the ten minutes are two marks (correlation 0.06 - 0.24); the ten minutes and «a repeated blow» are one (84 % the same). On the 3 - 4 % blows one run less after a bounce is -0.53 R [-0.97..-0.12]."
7. «Where it can go», 1 → "What holds: the exit by the MACD colour; on every contract the limit exactly at the extreme and a blow of more than 3 %. The stop from a quarter to a half of the blow is one and the same at equal risk." 2 → the list of § 6; the return before the fill and the life 3/26/10 leave it.
8. Put the table of § 2 into the note: it is the one the owner gets.

## Development
- **What works:** the fine step on the first blow of a move, after a bounce: both sides +0.71 to +0.74 R on 327 lots of two sets, seen days.
- **Why (guess):** a hole in a thin book closes once; the second push in ten minutes is no longer a hole.
- **Next:** § 6 in its order. **Outsiders to keep:** falls that repeat (+0.50 R, 107 lots), the stop at half of the blow (the smallest drawdown), blows of 3 - 4 % on the fine step (+0.44 R: more trades of the same kind).
- **Not checked:** the queue at our price; stops and targets at 4 ms instead of 50; rules in pairs (every count here moves one).
