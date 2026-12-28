# TK-1125 critic: the size plan, second round (H-624, H-628, H-629)

Read: `kb/task/TK-1125/size-weight.md` @ de186fcbe with its tables, the delta fbace099e..de186fcbe without master's side: `looks/sitecount/src/{count,feed}.rs`, `looks/sitecount/src/bin/sizeplan/*`, `looks/src/assembly/site/size.rs`, `looks/src/riskset/books.rs`. Seen days only: 1 February - 31 July (FJ) and 1 October - 18 December 2026 (OD); August - September is quoted, never used for a choice. From 500 $, four grids, fee 0.014 / 0.035 %, 4 ms unless said. "Bad" = the one-in-twenty bad case. My counter is the branch's own crate with more weights; it gives the page's rows of the best plan, the 0.5 % plan and the page in every cell first.

**FIX: eight texts, no code. The direction stands and is firmer than before; what changes is the order of the first two plans and the reading of H-628.**

| question | verdict | in one line |
|---|---|---|
| 1. repairs, 8 ms marks, his difference | clean | both code lines and the seven texts are as written; 8 ms marks equal the 4 ms ones on 99 % of the common lots |
| 2. which plan is first | FIX | by the rule 1 %; for an owner who reads fall and risk / reward 0.5 %: the step to 1 % buys 1 366 $ on FJ and 29 $ on OD and costs 0.7 and 1.4 points of bad case, 2.1 and 1.6 at 8 ms |
| 3. H-628 | FIX | a real selection on OD, only a smaller stake on FJ; the better form is a weight with twice the border, not three times and not a cut-off |
| 4. "+- 0.0" | right, misread | arithmetic right for the draws; the days themselves move the bad case by 0.5 - 2.5 points, at 8 ms by 1.6 - 5.1 |
| 5. the fill share | FIX | price priority holds; the first millisecond alone fills 91 % of the orders whole: 10 % is strict on FJ, fair on OD |
| 6. H-629 | settled | under the best plan's own weight 11 of 12 switches lie on or under the constant leverage's line at 4 ms |

Scope vs owner words: «короче покрути поищи взлом» is served, the plan earns more than the page at a smaller bad case on both ranges. «меня интересует всегда просадка и риск ревард» and «13% просадка мне не нравится» are not what the rule asks: it takes the most income and prints risk / reward without using it, and its 8 ms limit is the page's 15.9 %, not 13.
Speed first: no engine run; the counter builds in 12 s, a table of 48 counts takes about two minutes on two threads; the days drawn again (question 4) are the only long count, about 12 minutes.
Drop basis: 4 conditions, 2 checked as detectors (the weight by the book, question 3; the leverage switch, question 6), 0 only label; 2 are ours, not the market's: an order at most 10 % of the $ beyond it (question 5), a lot with no book at the page's order (168 of 10 855 orders).
False positive: H-628 on FJ. The rule passes a border because fall and bad case shrink, and they shrink for any smaller stake: the page at 0.85x passes too, with 725 $ more. Books handed round at random among the lots of a side give FJ the same bad case (6.5 against 6.5).
False negative: H-628 on OD is stronger than the page says: at an equal bad case it earns 37 % more, not 7 % less. And the 0.25 % ceiling was not among the plans: risk / reward 1.64 / 2.00, bad 5.8 / 6.6, under the page's bad case by 1.8 - 5.9 points in all four cells.

Axes: "growth at a small book share pays" = true plus on both ranges and both delays. "1 % is the best" = true by the rule, false plus in rank for this owner. "A stricter border cuts the fall" = true and empty until held against a smaller stake. "Leverage by the deposit adds nothing" = true minus.

## 1. The repairs

- `count.rs`: the stop's limit takes `c * slice` of each print; `rule.rs`: a lot with no book is at most the page's order. Both as I wrote them. The texts 3 - 9 are in `size-plan.md` word for word.
- **8 ms marks.** The second mark asks each lot's own range's store and must equal version 4's wherever that one exists, or the program stops. A second look: lots of both delays with the same coin, side, fill and price have the same mark in 7 340 of 7 406 cases on FJ and 3 674 of 3 706 on OD, none off by more than half.
- **His difference is what he says it is.** 7 828 / 3 249 and 4 554 / 1 487 are my own rows with "a lot without any book at the page's order"; my text quoted the rows without that hold.
- The plan's text is the one committed before the results. One line of it is gone from the final page: the thesis (FIX 1).

## 2. Which plan stands first

One dial, the book share, 100 % back in, 0.7x (fall / bad / risk / reward / $):

| share of the book | FJ | OD | 8 ms FJ | 8 ms OD |
|---|---|---|---|---|
| 0.25 % | 3.6 / 5.8 / 1.64 / 2 907 | 5.4 / 6.6 / 2.00 / 1 247 | 8.3 / 10.0 / 1.49 / 1 795 | 6.8 / 10.2 / 1.61 / 494 |
| **0.5 %** | 4.6 / 6.7 / 1.56 / 4 475 | 6.1 / 7.8 / 1.78 / 1 473 | 8.5 / 12.4 / 1.42 / 2 533 | 8.3 / 11.8 / 1.47 / 463 |
| 0.75 % | 4.7 / 7.2 / 1.51 / 5 402 | 6.4 / 8.7 / 1.68 / 1 488 | 9.3 / 13.8 / 1.36 / 2 799 | 8.8 / 13.0 / 1.42 / 433 |
| 1 % | 4.7 / 7.4 / 1.50 / 5 841 | 6.5 / 9.2 / 1.68 / 1 502 | 10.4 / 14.5 / 1.32 / 2 788 | 8.6 / 13.4 / 1.41 / 423 |
| the page | 5.6 / 7.6 / 1.58 / 3 535 | 6.5 / 10.2 / 1.71 / 1 096 | 11.2 / 15.9 / 1.32 / 1 859 | 9.4 / 15.5 / 1.45 / 465 |

- **The rule committed before the round does not allow 0.5 %.** It asks for the most FJ income among plans no worse than the page: that is 1 %. So 1 % must stay on the page as the rule's pick. The rule answers "what earns most at the page's risk"; the owner asks for fall and risk / reward. Both rows, each with its question.
- **0.5 % first for him,** for reasons that do not come from this round's numbers: it was put first in the first record by "under 13 % at both delays", before this round's plan was written. This round agrees:
  - smaller bad case and higher risk / reward in all four cells; the risk / reward rises down the dial on both ranges and at both delays (from 1 to 0.75 % on OD it stands still), unlike the order of the 845 plans, which did not carry;
  - it is the only one of the two under 13 % at 8 ms, though not firmly (question 4);
  - at a 2 % fill share it earns the same (2 514 against 2 592 $, 839 against 816) with 1.6 - 1.7 points less.
- **What 1 % has.** All of its advantage is FJ's from the third month on (month by month 218, 384, 1 295, 1 060, 1 929, 898 $ against 215, 345, 1 035, 827, 1 422, 596), when the deposit has grown. Its ten best lots of a grid give 873 $ of 5 841, against 627 of 4 475.
- **At an equal bad case** (1 % at the leverage that gives 0.5 %'s bad case): FJ 5 520 against 4 475 $, for 1 %; OD 1 069 against 1 473, 8 ms 2 272 against 2 533 and 365 against 463, for 0.5 %. Three of four. So the fair rival is 1 % at 0.6x: 5 422 / 1 228 $, bad 6.6 / 8.3, 1.50 / 1.67, 8 ms 13.3 / 11.7.
- August - September (not used here): 0.5 % 6.4 / 9.2 / 1.68 / 1 265, 1 % 8.8 / 12.8 / 1.51 / 1 271. Same money, less fall.

## 3. H-628: a smaller stake or better lots

**Both, by range.** The page at the smaller leverage that gives the same bad case, against the border; $ of the border against $ of the page, all (long, short):

| border, fixed 500 $ | FJ | OD | 8 ms FJ | 8 ms OD |
|---|---|---|---|---|
| x2 | 2 851 / 3 323: -14 % (-13, -14) | 1 077 / 832: +29 % (+25, +22) | 1 717 / 1 570: +9 % (+14, -12) | 494 / 400: +24 % (+8, +47) |
| x3 | 2 378 / 3 103: -23 % (-23, -19) | 1 024 / 748: +37 % (+36, +31) | 1 490 / 1 477: +1 % (+12, -24) | 489 / 365: +34 % (+4, +82) |
| x4 | 2 036 / 2 955: -31 % (-32, -26) | 960 / 698: +38 % (+43, +32) | 1 311 / 1 403: -7 % (+9, -26) | 475 / 342: +39 % (+5, +103) |
| x6 | 1 570 / 2 921: -46 % (-44, -38) | 813 / 607: +34 % (+43, +28) | 1 037 / 1 319: -21 % (-4, -31) | 413 / 308: +34 % (+3, +108) |

- **Blind check: the books handed round at random among a side's lots** (same weights, wrong lots; six times, border x3). FJ: bad 6.5 (6.2 - 7.3) against 6.5, risk / reward 1.60 against 1.65, 2 063 $ against 2 378. OD: bad 13.5 (9.6 - 15.1) against 6.9, 1.58 against 1.99, 595 $ against 1 024. At 8 ms: 13.2 and 17.5 against 11.8 and 11.1. So on FJ the fall is bought by the stake alone, on OD by the lots.
- **Where the better lots are.** Fifths by the book behind the stick at the page's order, no weight: the thickest fifth has a higher risk / reward than the thinnest in all eight cells of side x range x delay (longs 1.40 -> 1.79 and 1.33 -> 2.49, shorts 1.39 -> 1.84 and 0.66 -> 2.43; 8 ms 0.95 -> 1.65, 0.88 -> 1.64, 1.07 -> 1.39, 0.64 -> 1.90). In $ per $ of order FJ moves little at 4 ms (79 -> 111 bps longs, 77 -> 74 shorts), OD much (39 -> 206, -59 -> 103). The thinnest fifth of OD's shorts loses money.
- **Four and six times:** bad 6.2 / 6.3 and 6.1 / 5.4, risk / reward 1.66 / 2.08 and 1.66 / 2.18, income 2 036 / 960 and 1 570 / 813 $; ten times 5.9 / 4.5, 1.68 / 2.24, 1 088 / 574. FJ gains nothing after x2 - x3, and every one of these passes the rule too. "The smallest bad case among the passing" has no floor: it always takes the last step tried.
- **The border and the ceiling are one dial once the deposit grows.** x3 with no ceiling: 6.0 / 6.2, 1.60 / 2.01, 2 813 / 1 245 $. Version 4's weight with a 0.25 % ceiling: 5.8 / 6.6, 1.64 / 2.00, 2 907 / 1 247 $. Do not stack them.
- **Which form for version 4: the weight for every lot with twice the border.** At equal bad case it keeps most of OD's gain and pays the least on FJ; it is up at 8 ms on both.
- **Not "no entry under N $":** N = 35 000 $ gives OD 6.5 / 1 081 $ (+51 %), but FJ's bad case grows from 7.6 to 9.0 with 2 879 $ (-19 %); N = 50 000 9.2 / 2 408; N = 20 000 8.5 / 3 431 and 10.8 / 1 030. A cut-off throws out FJ's thin lots, which pay, and leaves fewer lots to share a bad week.

## 4. The error of the bad case

- **"+- 0.0" is right for what it measures.** 4 000 different draws in ten parts give 0.02 - 0.24; my 0.5 - 0.8 at 100 draws is 0.08 - 0.13 at 4 000. It prints as 0.0 under one decimal.
- **It is not the doubt the reader needs.** The weeks of the range themselves drawn again (100 times, 600 draws in each):

| bad case, all: one standard deviation (tenth - ninetieth of the 100) | FJ | OD | 8 ms FJ | 8 ms OD |
|---|---|---|---|---|
| 0.5 % of the book | 0.8 (5.5 - 7.5) | 1.5 (5.7 - 9.4) | 1.6 (10.0 - 14.4) | 3.0 (8.8 - 16.4) |
| 1 % of the book | 0.7 (6.1 - 8.2) | 2.2 (6.0 - 11.7) | 2.1 (11.5 - 17.2) | 3.4 (9.9 - 18.8) |
| the page | 0.5 (6.8 - 8.0) | 2.5 (6.8 - 12.9) | 2.5 (12.7 - 19.4) | 5.1 (10.9 - 22.9) |
| border x3, fixed 500 $ | 0.6 (5.5 - 7.0) | 1.3 (5.3 - 8.5) | 1.6 (9.6 - 13.7) | 2.9 (8.1 - 15.4) |

- So two plans a point apart in one row are not told apart by the row, only by the same days drawn for both: the days' luck is common to both. Of 100 such ranges (FJ, OD, 8 ms FJ, 8 ms OD):
  - 0.5 % has the smaller bad case than 1 % in 100, 99, 100, 97 and the higher risk / reward in 97, 100, 100, 100; it earns more in 0, 23, 4, 99.
  - 0.5 % against the page: smaller bad case in 94, 100, 100, 100, more income in 100, 100, 100, 63.
  - x3 against the page, $ per point of bad case: higher in 1, 96, 86, 100. The split of question 3 is not the luck of a week.
- "Under 13 % at 8 ms" is itself a guess of the days: 29 and 36 of 100 ranges (FJ, OD) reach 13 for 0.5 %, 72 and 51 for 1 %, 88 and 71 for the page.

## 5. The fill share

- **Right in the counter's own terms.** A print of the taker's side that hits us, at a price strictly beyond ours, had to pass every resting order at our price, whatever the queue. No two orders of ours on one coin fill within 100 ms of each other (0 of 7 973 lots of the plan), so no $ is used twice.
- **What is certain is the first sweep only.** Later prints within the 100 ms may be the answer to the price our order would have held. So I split them, all orders of the seen days on the raw tape:
  - the first millisecond holds 29 % (FJ) and 24 % (OD) of the $ of the 100 ms at the middle lot, 8 and 6 % at the lower quarter;
  - the 1 % plan's order is smaller than the first millisecond's $ in 92 and 91 % of its lots; the middle order is 2.1 and 1.5 % of the 100 ms' $; 20 - 21 % of the lots stand at the 10 % limit.

| the entry may have | FJ $ / bad | OD $ / bad |
|---|---|---|
| 10 % of the 100 ms (the page's) | 5 841 / 7.4 | 1 502 / 9.2 |
| all of the first millisecond, nothing after | 7 529 / 6.4 | 1 529 / 8.5 |
| all of the 100 ms | 7 834 / 6.6 | 2 035 / 8.0 |

- **So 10 % is a strict guess on FJ and a fair one on OD,** not a generous one: the part that needs no guess gives 29 % more and 2 % more. The exits' tenth hardly matters: all of each print gives 6 133 / 1 539 $.
- What this does not cover: that our order rests there before the sweep (the 4 or 8 ms), and that the taker would have sent the same order. Both are the robot's to measure. The rows at 2 % then describe a delay or a missed order, not a queue.

## 6. H-629

Settled by one count under version 4's grown weight, FJ then OD, $ at bad:

| 1 % of the book | FJ | OD | 8 ms FJ | 8 ms OD |
|---|---|---|---|---|
| 0.5x | 4 893 / 5.6 | 976 / 7.5 | 2 142 / 11.8 | 310 / 9.9 |
| 0.7x | 5 841 / 7.4 | 1 502 / 9.2 | 2 788 / 14.5 | 423 / 13.4 |
| 1x | 6 497 / 9.5 | 2 373 / 11.1 | 3 426 / 17.9 | 642 / 17.9 |
| 0.5x -> 1x at twice | 5 813 / 8.6 | 1 338 / 8.8 | 2 915 / 15.5 | 310 / 10.1 |
| 0.5x -> 1x at three times | 5 615 / 8.1 | 972 / 7.8 | 2 606 / 13.9 | 310 / 9.9 |
| 0.7x -> 1x at twice | 6 177 / 8.8 | 1 838 / 9.7 | 3 172 / 16.2 | 423 / 13.7 |

At the same bad case a constant leverage gives 6 221, 6 056, 6 286 $ on FJ and 1 391, 1 062, 1 739 on OD for the three switches. With 0.5 % of the book the same picture: 4 483 / 4 356 / 4 763 against 4 792 / 4 620 / 4 868, and 1 246 / 969 / 1 759 against 1 559 / 1 110 / 1 761. At 4 ms ten of the 12 are under the line, one on it, one over (1 838 against 1 739). At 8 ms they lie within 3 % of it on FJ, on both sides, and on or under it on OD. My own idea of the first record; it does not add.

## FIX

1. `size-weight.md:4` → put back the line committed before the results: «Thesis: a big order on a thin book is what costs the money, for every lot alike, the still coins' longs included; one weight by the book behind the stick with a stricter border cuts the fall and leaves the income.»
2. `size-weight.md:7` → «**First for a small fall and a high risk / reward: all profit back in, leverage 0.7, an order never above 0.5 % of the book $ behind the stick (version 4's weight, grown with the order).** From 500 $, 4 ms: February - July 4 475 $ (the page's fixed 500 $: 3 535), largest fall 4.6 % (5.6), one-in-twenty bad case 6.7 % (7.6), risk / reward 1.56 (1.58); October - 18 December 1 473 $ (1 096), 6.1 (6.5), 7.8 (10.2), 1.78 (1.71). At 8 ms bad 12.4 / 11.8 % (15.9 / 15.5). It is first by the owner's words and by the critic's first record, not by this round's rule. **The rule's pick, the most income at no more than the page's risk: 1 % of the book.** 5 841 / 1 502 $, fall 4.7 / 6.5, bad 7.4 / 9.2, risk / reward 1.50 / 1.68; at 8 ms bad 14.5 / 13.4 %. August - September, not used for the choice: 1 265 $, 6.4, 9.2, 1.68 for 0.5 %; 1 271 $, 8.8, 12.8, 1.51 for 1 %.»
3. `size-weight.md:11` → «**The one caveat that changes the decision.** The delay. At 8 ms on October - December neither plan earns more than the page (463 and 423 against 465 $); 0.5 % keeps the bad case under 13 % on both ranges, 1 % does not; and not firmly: with the weeks drawn again 29 / 36 of 100 ranges reach 13 % (1 %: 72 / 51).»
4. `size-weight.md:15` → add at the end «It is the last step tried because the rule has no floor: 4, 6 and 10 times pass as well. Against the page at a smaller leverage with the same bad case, three times earns 23 % less on February - July and 37 % more on October - December (8 ms: +1 and +34 %); twice: -14, +29, +9, +24 %. So on October - December it picks better lots, on February - July it is a smaller stake.»
5. `size-weight.md:21` → replace «Counted under the three-times border only (the plan's rule), not under the best plan's weight.» by «Under the best plan's own weight the same (the critic): 0.5x -> 1x at twice the start 5 813 / 1 338 $ with bad 8.6 / 8.8, where a constant leverage with that bad case earns 6 221 / 1 391.»
6. `size-weight.md:23` → «Risk / reward of the 1 % plan is a little under the page's on both ranges; of the 0.5 % plan under it on February - July (1.56 against 1.58), over it on October - December and at 8 ms.»
7. `size-weight.md:25` → replace «10 % of the $ printed beyond our price is a guess.» by «10 % of the $ printed beyond our price is a strict guess on February - July and a fair one on October - December: the $ of the first millisecond alone, which no answer of the market can change, fill nine orders in ten whole and give 7 529 / 1 529 $ (the critic).»
8. `size-weight.md:29` → «"+-" = the error of the bad case from the number of draws alone; 0.0 = under 0.05. The days weigh more: with the range's weeks drawn again the bad case moves by 0.5 - 2.5 (4 ms) and 1.6 - 5.1 (8 ms) points (one standard deviation). Compare two plans only on the same draws.» The card `kb/task/TK-1125.md:17` → «first for a small fall: all profit back, 0.7x, order <= 0.5 % of the book: 4 475 / 1 473 $, bad 6.7 / 7.8 (8 ms 12.4 / 11.8); the rule's pick 1 %: 5 841 / 1 502 $, bad 7.4 / 9.2 (14.5 / 13.4)».

## Development

1. **The book share as the only dial.** 0.25 - 1 % under one weight: risk / reward and bad case move together on both ranges and at both delays. Give the owner the dial with its four rows, not one pick of a grid. The 0.25 % row is his lowest fall: more than the page on OD and at 8 ms on OD, 18 % less on FJ, bad case 1.8 - 5.9 points lower everywhere.
2. **Twice the border in version 4 at a fixed 500 $** (every lot, one weight): bad 7.1 / 7.7 against 7.6 / 10.2, risk / reward 1.64 / 1.86 against 1.58 / 1.71, 2 851 / 1 077 $. Its own row with the forward days fixed in advance.
3. **Why does the thin book cost on OD and at 8 ms, and not on FJ at 4 ms?** The thinnest fifth of the shorts on OD loses 59 bps a $ of order. Look at those lots by hour, coin age and by what the book did in the last second before the send; a border by the regime may keep FJ's thin lots and drop OD's.
4. **Side by side:** at 8 ms the border helps longs on FJ (+12 %) and shorts on OD (+82 %) and hurts FJ's shorts (-24 %). A border for each side, chosen on one range and read on the other, is one count.
5. **The fill, live:** log for each order the $ of the first millisecond beyond our price and what we got. A hundred fills settle question 5; until then "all of the first millisecond" is a better base than "10 % of 100 ms": no free number in it.
6. **Twice the border, 1 % of the book, 0.85x, 100 % back:** 3 923 / 1 680 $, bad 7.4 / 8.0, risk / reward 1.57 / 1.89, 8 ms 2 297 / 596 $ with 13.1 / 12.6. Against 0.5 % of the book at the same bad case: -16 % on FJ, +10 % on OD. A rival for the first row on a forward check, not a pick from these days.

## Counts

Scratch counter `weightcrit` on the branch's crate and `prints` on the raw tape (srv `/tmp/tk1125-crit3`), two threads, nothing written outside /tmp. Not checked: our order's effect on the tape, 19 - 25 December, August - September at 8 ms, the exit's walk at a large size.

Verdict: **FIX** (texts 1 - 8, no code).
H-624: **works on both ranges** - growth with a small book share carries at both delays; first by the owner's axes 0.5 %, by the rule 1 %; next = the fill and the delay measured live.
H-628: **works in part** - better lots on October - December, a smaller stake on February - July; next = twice the border as one weight in version 4, read forward.
H-629: **adds nothing here** - on or under the constant leverage's line under both weights; a switch by something other than the deposit is untested.
