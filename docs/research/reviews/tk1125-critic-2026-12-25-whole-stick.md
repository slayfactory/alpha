# TK-1125 critic: the whole stick or none, no fixed 5 % (H-573), the page before any run, 25.12.2026

**Verdict: STOP before the closed half is read. On the half on which the page itself sets its border, the coin's own measure does the opposite of the thesis: at live's number of fills 27.9 of 100 are dead within 1 s against 18.9 on the fine step, + 9.0 points [+ 3.8; + 14.2]. `own` is not the size of the stick but how busy the coin was. The marks together do no better than the plain 5 %. And the arithmetic nobody had done: leaving orders out pays only where more than 53 of 100 of them die; the best tenth found holds 44. With texts 1 - 3 the page is a finished look and PASSES as that, with no run.**

Read: `whole-stick-draft.md` @ 21b9fad2e, `В-376`, `still-flying.md`, `stick-end.md`, `who-makes-the-blow.md`, `meta-label.md`, `recheck-map.md`, H-571's `mark-in-live.md`. Code and output: `kb/task/TK-1125/whole-stick-critic/` (`ws.rs`, `agg.rs`, `drop.rs`; `agg.txt`, `drop.txt`).

Scope vs owner words: «либо целиком, либо не брались» allows fewer trades; both words of the page demand the same number, so a stick left out must be replaced by a worse one - that is our condition, not the owner's. «Целиком» is defined on the page but stands in no word. «сначала мвп собирай» - the open half answered in 3 minutes of machine time.
Speed first: 19 930 sticks with 24 hours of tape before each, 2 starts x 2 bounces x 40 borders in one pass of about 3 minutes (two processes); no engine, no book.
Drop basis: 5 conditions (ban hours, LYNUSDT, the last 130 s of a day, no `own`, no mark row), 4 checked as detectors: the ban takes 447 of 20 417 sticks, LYNUSDT 0 (not in the list), the end of a day 40 (by subtraction), no `own` 118 of the 19 930 left, all early on 1 October.
False positive: 18 ways of leaving a third out were tried on the open half; the best (- 5.5 points [- 7.6; - 3.5], every contract) is the best of 18 and still under what pays.
False negative: my machine is not live's: 688 of 1 148 live lots of a grid have the same send ms, orders live 5 s by the clock and not by the colour. The sign of `k` is the same on the real lots of the store (2 249 of four grids, 562 a grid). A difference under 8 points on the fine step would not be seen here at 80 of 100.

**Opened by me:** prices after the fill on the open half only. On the closed half only numbers of sends and fills. No R and no $ of any lot by any new cell; the R used in section 3 are the page's own.

## 1. Is it the owner's task

- **Half of it.** «Убрать фиксированные 5 %» is answered by `k`; «не входили … там, где палка ещё летит» by the flight. But live's fills are not «whole or flying»: on the open half, fine step, 26 of 100 are whole, 29 fly, **45 are neither**. A word on flight alone can move while no more sticks are taken whole.
- **An order at the extreme is filled only by a new extreme.** 285 of 673 sticks with an order never came back to it: those are the «not taken» ones, and it works. Every fill is a stick that went on; the only question is how far.
- **The label mixes two things.** Of 269 fills «in flight in 60 s» 85 are stopped later than 1 s; the scoreboard of `В-376` counts stops within 1 s. All marks together see the fast death (0.61) a little better than the flight (0.56 - 0.60).
- **Two pages, two definitions of «whole»:** H-571 measures from the final extreme up to 60 s after the blow print, this page 60 s after the fill. In both a new wave after our exit makes a good trade «not whole». One text for both: text 4.
- **The stop** is a quarter of the largest 1-s move, not of the way from the start (row 1 of `lots.tsv`: 7.109 % and 1.777 %). The page says «a quarter of the way».

## 2. `own`

| rank correlation over sticks | `own` | `k` |
|---|---|---|
| the coin's $ in the 24 h before | **+ 0.82** | - 0.72 |
| the stick's size in 1 s | + 0.02 | + 0.37 |
| price step | - 0.39 (fine step - 0.21) | + 0.34 |
| minutes since the coin's last stick | - 0.22 | + 0.30 |

- `own` runs from 0.26 to 3.85 % (5th to 95th of 100), so 5 % is `k` = 19 on one coin and 1.3 on another, while the sizes stand close together. On live's fills `k` and `own` are one mark (- 0.97). It is not the step and not the age: **it is turnover, the calmness of the coin.**
- **At live's number of fills** (open half; dead in 1 s / in flight / whole of 100):

| start, bounce | fine step | every contract |
|---|---|---|
| 5 %, 2 % (live) | 376 fills: 18.9 / 28.7 / 26.3 | 777: 23.7 / 34.6 / 22.8 |
| 5 %, a third | 356: 18.8 / 27.0 / 25.8 | 696: 24.3 / 33.6 / 22.7 |
| K, 2 % | 369: 23.3 / 33.6 / 28.7 | 779: 29.3 / 38.8 / 26.4 |
| **K, a third (the page)** | **394: 27.9 / 39.1 / 24.6** | **745: 30.2 / 38.3 / 23.6** |

- The page's rule less live: dead + 9.0 [+ 3.8; + 14.2] fine, + 6.5 [+ 2.9; + 11.0] every; in flight + 10.4 [+ 4.6; + 16.1] and + 3.6 [- 1.3; + 9.7]. The word asked for - 8.
- **Why:** seven of ten of its fills are sticks under 5 % on calm coins; only 170 of 394 stand on live's sticks. Between 2.5 and 6 % the flight does not depend on the size (42 - 43 of 100), from 6 to 8 % it is 34.
- **On the real lots, no machine of mine:** dead in 1 s by fifths of `k`, low to high: 21 / 32 / 29 / 27 / 34 of 100 (every contract), 19 / 28 / 28 / 30 / 26 (fine). A stick that is large for a calm coin dies us more often, not less.
- If the hours are clock hours, the last one holds the stick itself. Rolling hours that end before the stick are used here.

## 3. The marks, and what leaving out must reach

- **Alone:** area under the curve on live's fills of every contract from 0.42 to 0.58 (0.50 = nothing). Nothing passes 0.60 but one, on the fine step: the $ traded since the extreme over the $ of the way, 0.61 / 0.64 - the `turn` of `still-flying.md`, which is not among the twelve.
- **Together, each block scored by a model that never saw it,** the calmest part of all sticks cut to live's 777 fills: with the page's marks and label 28.7 dead and 34.5 in flight, against live's 23.7 and 34.6. With all 21 marks 23.3 / 38.7 when the model learns the fast death, 25.7 / 32.4 when it learns the flight: one falls, the other rises. Word 2 has nothing to stand on.
- **Not entering at all** (the owner's own second way): the best third left out of live's orders takes the dead from 23.7 to 18.1 of 100 on every contract, 18.9 to 15.2 on the fine step. It holds 35 and 26 dead of 100, and loses 47 of 177 whole fills.
- **The bar from known numbers:** 110 dead lots made - 91 R, the other 296 about + 281 R: - 0.83 against + 0.95 R a lot. A group left out saves money only if over **53 of 100** of it die. The worst tenth by the best model: 44 (77 fills, every contract), 24 (37, fine step). By the average even the worst tenth still pays (model: + 0.17 R a lot; it takes the R of the fine step for every contract and lets the rest of the group earn like all the rest, though fewer of them are whole, 18 against 23 of 100, so the true border is somewhat under 53).

**What leaks, what repeats:**
- `way`, `one`, `ext` of `marks25.tsv` end at the extreme before a bounce of 2 %: to be made anew at our own send.
- The mark row: known at stamp + 95 ms here, + 250 ms in H-571. One number for both.
- Same-ms prints: only up to the print that sends. The price step is of the day before: clean.
- Repeats: `k` ~ `own`; way ~ share of the largest ms (- 0.65); age over the way up ~ ms of the way up (- 0.75); $ over the hour ~ minutes since the last stick (+ 0.51).
- Not on the page and known at the send: $ since the extreme (above), ms of the way up (0.42: a fast rise dies more), own side's $ in the last 4 ms (0.58; 0.63 on sticks of 5 % and more).

**The 77 that die within 0.1 s:** 60 of 100 of them are filled within 10 ms of the send, but so are 52 of 100 of the lots never stopped. The speed of the fill does not tell them and no mark does. The answer the page foresaw is the one: speed (1 ms later costs 34 R, `recheck-map.md` P28).

## 4. What the closed half could see

- Live has 168.5 fills a grid there on the fine step, 558.5 on every contract. From the spread of the open half (blocks and coin-days, first of two words): **12 points for dead, 13 for flight on the fine step; 8 and 10 on every contract** (model). The bar of 8 cannot be reached on the fine step. The border K does not keep the number either: set at live's count on the open half, on the closed one it gives 459 fills against 314 on the fine step, 814 against 862 on every contract. For words about price every contract is the main sample; the fine step beside it with the same sign.
- Learning on 2.5 % sticks: 84 of 100 fills of that pool are under 4 %. There `k`, the $ of the way and the time since the last stick tell nothing (0.47 - 0.50), on 5 % and more 0.59 - 0.63. With the page's marks and label it carries over weakly (on live's fills 0.55 for the flight, 0.49 for the fast death; learned on live's own fills 0.59 and 0.53); with all 21 marks and «dead in 1 s» it does no worse than live's own (0.61 against 0.58).

## 5. Start and bounce apart

Four cells of one pass, nothing extra. The bounce of a third alone: dead - 0.1 [- 2.5; + 1.7], flight - 1.8 [- 5.3; + 0.7], 5 % fewer fills; 343 of 356 on the same sticks, so 3 - 5 points would be seen. **It changes nothing: 2 % stays.** All of the harm comes with the start.

## 6. The smallest version

It is this record: one pass, prices only, open half. Its answer for the owner: «Нет»: a border in the coin's own moves catches more flying sticks, 28 against 19 of 100.

## The texts

1. **Head of the page:** «Looked at on the open half before any run (critic, 25.12). The coin's own measure in place of 5 %, at an equal number of fills: dead within 1 s 27.9 of 100 against 18.9, + 9.0 [+ 3.8; + 14.2]; the marks together no better than 5 %. The closed half was not read and stays for another rule. No run.»
2. **In place of the two words:** «A rule that leaves out live's orders is worth a page only if over 53 of 100 of the orders left out die within 1 s (- 0.83 against + 0.95 R a lot, seen days). The best of 18 cuts holds 35 in its third and 44 in its tenth. No word is asked.»
3. **H-573 in the bank:** «not by the coin's own 1-s moves: that is its turnover (0.82) and the sign is the other way; open again with a mark that finds a tenth with over half dead, or on another place of the order.»
4. **One definition for H-571, H-572, H-573:** «Start = the last print at least 1 s old before the stick. Tip = the furthest price until the price has come back by half of the way, 60 s at most. Share = (tip - fill) / (tip - start): up to a tenth whole, over a quarter in the middle. Flying = stopped within 1 s of the fill. All three are printed for every cell, of 100 fills and in number.»
5. **Stop:** «a quarter of the largest 1-s move at the send (0.3 - 5 %)», in place of «a quarter of the way».
6. **If a model is ever asked again:** learns «dead in 1 s»; `turn`, ms of the way up and own side's $ of the last 4 ms are added; `k` out; every contract is the main sample; checked block by block inside the open half before the closed one is opened.

## Development

- **First, what works:** the plain rule stands. An order at the extreme leaves alone 285 of 673 sticks by itself, and the start of 5 % has fewer flying fills than K with either bounce.
- **Size in place of refusal:** the worst tenth still pays by the average, so half a lot there would cost little; whether the drawdown falls is not counted. One row on stored lots, no engine: R and fall with half the size on the highest tenth, every contract. Caveat: that model is the best of 18.
- **The other sign:** the lowest fifth of `k`, coins in a storm, has the fewest dead (21 and 19 of 100). A row for new days, no cut.
- **For the owner's eye:** twenty live lots on a chart with start, tip and fill by text 4, seven of each kind; it shows «целиком» in the owner's own terms before anything else is defined.

Not checked: R of any cell; the closed half; the life of the order by the colour; the distance to the exchange's price limit as a mark.
