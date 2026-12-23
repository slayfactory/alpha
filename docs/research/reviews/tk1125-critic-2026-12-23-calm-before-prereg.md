# TK-1125 critic: the protocol draft «a calm market before the blow» (23.12.2026)

Object: `kb/task/TK-1125/calm-before-prereg-draft.md` on `origin/t3/tk1125-records-2` @ 913d32c7c, not registered. Counted: lots, blows, coins, orders, sameness with the pool of 2 447 events, the spread of all fine-step lots together, and marks WITHOUT meaning drawn at random. **The real mark was not read on any lot of cell 1504.** Code `/data/tk1125/critic-high/src/cal.rs`, outputs `cala.txt`, `calb.txt`.

**Verdict: FIX, 9 edits (§ 5); with them PASS. The test can say no and cannot say yes: the effect in hand is 0.29 R, the test sees it in 42 - 46 % of draws, and a mark without meaning that looked as good in the pool passes in 8 - 11 %. The «fresh part» is not fresh. «Кандидат» is not earned on these blows.**

Scope vs owner words: «проверь еще с ебаным шагом цены монеты» - the object, kept; «отделить / падение / рост с обычным импульсным подходом / рост со зверским импульсным подходом» - he sets falls apart and splits the RISES, the draft pools both sides and its quote drops «падение» (edit 8).
Speed first: two counts of 10 and 60 s on 3 threads from stored tables; no engine run, no tape, no lock.
Drop basis: 7 conditions, 7 checked as detectors, 0 only label (step at `ref`, border, fresh key, fresh gate, p, 0.6 R line, signs by month).
False positive: a mark without meaning, chosen as the pool chose this one, gets the draft's «кандидат» in 7 - 10 %, not 5.
False negative: a true effect of 0.29 R misses p < 0.05 in 54 - 58 % of draws.

## 1. Object, mark, border: the same, with three gaps
- **Feature 6: the same.** High over low of the prints of the ten minutes ending at the print of `ref`, in % of the low.
- **The border holds.** 14.63 % is the upper third under the prints' step, blows of 4 % and more. By the exchange's step and blows of 5 % and more the upper third of the pool lies at 14.1 %, and 68 % of events are under 14.6. Freezing it is right.
- **Step over the price at `ref` is a new definition.** Record 31 and H-501 divide by the price of the order. 28 blows change class (413 fine by either).
- **`ref` is not the same moment.** In the pool it stands one second before the 4 % mark is crossed, in cell 1504 before the 5 % mark. A blow longer than a second puts its own start into the ten minutes.
- **R is not defined.** The planned loss of a lot is 4.76 $ at the median, none is cut by the 500 $: R = net $ over 5 is enough.
- **Already seen, and to be said:** my reader printed the pool's own split for blows of 5 % and more, which I left out of record 33: calm 270 events +1.88 $ a trade, wild 130 +0.43. That is **+0.29 R**, the same as in the whole pool, and 329 of the 413 blows of this test are pool blows.

## 2. The «fresh part» is selected, and small
| 413 fine-step blows of cell 1504 (1 632 lots, 52 coins, 180 coin-days) | blows |
|---|---|
| a pool event in the same second | 329 |
| of all: the very extreme of a pool event (within 60 s) | 112 |
| **«fresh» by the draft** | **84** |
| - in the same minute an earlier order of cell 421 had filled at another extreme | 39 |
| - cell 421 had an order at another extreme, not filled | 37 |
| - no pool event of the coin and side within ten minutes | 28 |

- **They are later legs of rushes already read, or places where the first order missed.** Freshness here means «the two entries filled differently», not «days have not shown it».
- **The way of choosing touches the mark itself.** 56 % of the fresh blows have a pool event of the coin in the ten minutes before, against 22 % of the others. In the pool such events are wild in 84 %, the rest in 12 %. So about half of the fresh blows would be wild against a quarter of the others (model).
- **It cannot speak.** Its difference swings by ± 0.4 R (one SE). A true 0.29 R falls below zero there in 21 - 26 % of draws; a mark without meaning passes in 48 - 63 %. The smaller class has about 28 blows, so the gate of 30 switches itself on by a coin toss.
- **What to print in its place:** the 301 blows whose extreme is NOT a pool event's. On the 106 shared blows with the same extreme the result is a copy (likeness of R 0.99); on the 223 shared blows with another extreme it is 0.27. There a true 0.29 R falls below zero in 6 - 9 %, a mark without meaning chosen by the pool in 35 - 45 %.

## 3. Can MAIN decide
Marks without meaning (two thirds calm, drawn by coin and hour, and by coin and day), 300 - 450 draws a row; «as in the pool» = only draws that showed +1.3 .. 1.6 $ a trade there, as this mark did.

| true effect | MAIN, mean and one SE | p < 0.05 | at or under zero |
|---|---|---|---|
| none, any mark | 0.00 ± 0.17 R | 3 - 4 % | 51 - 54 % |
| **none, as in the pool** | +0.05 .. +0.09 | **8 - 11 %** | 26 - 38 % |
| **0.29 R (what the pool showed)** | +0.29 ± 0.17 | **42 - 46 %** | 2 - 4 % |
| 0.6 R | +0.59 ± 0.17 | 96 % | 0 % |

- The shuffle of whole blows is honest: 3 - 4 % at no effect, though one coin-day holds 32 blows and five hold 18 %.
- **2.8 SE is 0.45 - 0.47 R, so the line of 0.6 R lets the test through and says nothing.** The right line is the effect in hand, 0.29 R; by that line it is «not decidable» as a yes. The largest of 20 looks is as a rule smaller the second time, so 0.29 is the high end.
- **It can still refuse:** a result at or under zero comes in 2 - 4 % of draws when 0.29 R is true.
- Sides apart: one SE 0.25 R on rises, 0.34 on falls. No word by side is possible.
- Signs by month and the fresh gate change the draft's word by 0 - 3 points of 100: they guard nothing.
- The draft's way out («only the table of the books is printed») shows calm and wild money anyway: the answer without the test.

## 4. Words the thesis does not earn
- **«One large order that ran through a thin book»**: the mark sees neither the number of orders nor the book.
- **«Quiet», «calm»**: the border is a range of 14.6 % in ten minutes; the median of the pool is 8 %. It separates «not yet running wild» from «already running».
- **What the mark mostly is:** did the coin have another blow of 4 % in the ten minutes before. In the pool 84 - 85 % of those that had are wild, 12 - 17 % of the rest. The plain name is «first blow or a repeated one».
- **The owner's two kinds of rise.** In the pool the mark is firm on falls (+1.91 $ [0.85..2.82]) and not on rises (+0.98 [-0.23..2.08]). A pooled yes would not say that his ordinary and wild rises are told apart.
- **«Кандидат»** would name on these blows what these blows already found.

## 5. Edits (replacement text)
1. Thesis → "**Thesis.** With a fine price step the limit at the extreme earns more on a blow that comes before the coin has started to run than on one that comes when it is already running (range of the ten minutes 14.6 % and more). A guess at the reason, not tested here: the first is a push through a hole in the book, the later ones are steps of a move."
2. «Where it comes from», last sentence → "Same days, and 329 of the 413 fine-step blows of cell 1504 are pool blows (112 at the very same extreme). The pool's own blows of 5 % and more have shown the split already: calm 270 events +1.88 $, wild 130 +0.43, +0.29 R. This look asks one thing: does it survive the order of the live robot."
3. Fine step → "the exchange's step of that UTC day (`ctx/*/ticks.tsv`) over the price of the order, under 0.01 %, as in H-501. R = net $ of the lot over 5 $. A blow without ten minutes of prints before `ref` is out and counted."
4. The mark, add → "`ref` stands one second before the 5 % mark is crossed (in the pool: the 4 % mark), so a slow blow counts its own start. Beside, no word: the same ten minutes ending 10 s before `ref`; and «no other blow of 4 % of this coin in the ten minutes before»."
5. «The fresh part» → "**The part that is no copy.** The blows whose extreme is not the extreme of a pool event within 60 s (301 of 413). The same difference on them, with its band. It is not fresh: same days, same rushes. Fresh are only days from 19 December on."
6. «Before the money» → "Known before the look (critic): 413 blows, 1 632 lots, 52 coins; one SE of MAIN 0.17 R, 2.8 SE 0.45 - 0.47. An effect of 0.29 R gives p < 0.05 in 42 - 46 % of draws, a mark without meaning chosen by the pool in 8 - 11 %. MAIN can refuse, it cannot prove. Printed first: lots, blows, coins, days in calm and wild by month and side."
7. «The word» → "«Does not carry over»: the difference at or under zero on all blows. «Carries over to the live order, on seen days»: p < 0.05 and above zero on the part that is no copy; the two shares of the line above stand in the same sentence. «не ясно»: everything between. «Кандидат» is not given on these days. Whatever the word, the mark does not enter the engine before days that did not find it."
8. Owner words → quote «отделить / падение / рост с обычным импульсным подходом / рост со зверским импульсным подходом» and add → "Rises and falls stand apart beside MAIN with one SE (about 0.25 and 0.34 R), no word: this test does not answer his split of the rises."
9. «Trials» → "One test here. Behind it: 20 looks inside the fine step, 20 outside it, three borders, the split by side and by 5 % (critic's record and reader)."

## Development
1. **Best working variant:** the fine step (H-501) stays as it is; this look costs seconds and can only take the calm mark off the table or keep it waiting. Run it after the edits.
2. **What would prove it:** the same text registered now for days from 19 December, border and formula frozen. At 4 - 5 blows a day 0.29 R is seen with a chance of 80 % after about 880 blows, some 6 - 7 months; 0.6 R after about 200, some 6 weeks (model).
3. **A faster way needs the owner:** the months before October are days that did not find the mark (`В-358` keeps them closed). One sentence for him, not a task.
4. **The cheaper mark to carry forward beside it:** «the coin's first blow in ten minutes». The robot knows it from its own list of blows, and it is closer to the owner's words: a first push or a rush.
5. Not checked: whether `ref` of the 5 % mark moves many blows over the border (that would need the mark on the lots), cells 1522 and 1528, the coarse step.
