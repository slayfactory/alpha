# TK-1125 critic: the live spec and its calibration after the mark (25.12.2026)

Read on master 15a81024b: `spec-v8-draft.md` with its amendment and the clean-room places, my calibration of 24.12, `new-days-freeze.md`, `recheck-map.md`, `quick-small.md`, `delay-curve.md`; the mark's anatomy @ 7e8b053b8, `mark-fade.md` @ 96b201b02. Counts: stored lots of cell 3404 (one clock, 1 625 lots in four grids = 406.25 a grid, 948 $ in my rebuild, the page has 954), stored mark rows, the stored blow list. 1 October - 18 December, seen days. No engine run, no pass over the tape. A label, no verdict on the live rule: **FIX, 12 texts.**

Scope vs owner words: «проверь спеку и откалиббруй» - the text rule by rule, then the three numbers; «таймер мне совсем не нравится» - items 1 and 4 (the 60 s, the order's life, the exit's own clock); «высокий стоп это попытка взлома системы», «запрещено пользоваться пересидкой» with «мпп и мпу» - item 4. The rule is not moved.
Speed first: stored tables only; the join of 48 959 moments with the mark rows 2 s in Rust, each table 3 - 60 s, 2 cores.
Drop basis: 4 conditions, 0 checked as detectors, 3 only label (the mark's state before the order; many coins at once; a live lot beside), 1 rejects: the fine step as the only list of the next form (item 5, FIX: the rest stays as a row).
False positive: «filled before the next row is better» (+0.65 against +0.09 R) is the wait, not the row: false stamps give the same. The seen rule itself: October 59 % of the money, the ten best lots 29 %, the last 20 days 19 %.
False negative: the state of the mark a minute before the order (+0.08 against +0.59 R) had no word anywhere; a ban for a falling market would cut the best crowd of the open half.

## The numbers to believe on 79 new days (model)

| | seen, one clock | to expect | two draws in three | 95 of 100 |
|---|---|---|---|---|
| money, $ | 954 | **500** (100 %) | 280 - 730 | 80 - 1 000 |
| furthest fall, $ | 52 | **82** (16 %) | 61 - 113 | over 152 in one path of twenty |
| won of 100 | 56 | **54** | 50 - 58 | 46 - 63 |

They stand after items 2 and 3. Redrawn from the lots with the feed's lateness in: 490 $, fall 80, won 53. Without the 15 crowded hours: 506 $, 74, 55. New here: the share of won lots.

## 1. The text, rule by rule

The words agree with the stored lots: the stop is a quarter of the blow within 0.3 - 5 % in 1 625 of 1 625, the order arrives 4 ms after the bounce, no fill in the arrival's ms, no way out sooner than 8 ms, 60 001 ms the shortest quiet between two blows. The code itself was not read again (clean room, 416 of 416).

| # | rule | say | the number |
|---|---|---|---|
| 1 | price step under 0.01 % | keep | the lots against the wave rank the same way, open half: +0.55 % a lot on the fine step, +0.23 on the rest |
| 2 | blow 5 % in 1 s | keep, ground stands | only 18 of 406 blows come within 1 s after a row of 1 % that way: the wave does not make the blow |
| 3 | one blow in 60 s | reword, test next | still a timer and synthetic. It does not see to a fresh start: 115 of 406 orders arrive with a row of 1 % that way in the last 60 s, +0.10 R |
| 4 | bounce 2 % | keep, not decided | the mark says nothing of it |
| 5 | end of the ms | keep | a measurement, not touched |
| 6 | 4 ms | keep | 183 lots filled within 4 ms of the arrival make 706 of 948 $ |
| 7 | limit at the extreme | keep | not touched |
| 8 | fill by a print beyond | keep | 30 of 100 fills [26 - 34] stand at + 50 .. + 250 ms of the second, 20 by chance |
| 9 | order's life, MACD 6/52/21 | reword | synthetic. «Until the next row» is no better ground: false stamps do the same (item 2) |
| 10 | stop a quarter of the blow | reword | by the true mark **1** stop a grid is past the exchange's bound, not 6; 2 orders a grid are past the limit bound (-10 $) |
| 11 | exit MACD 12/104/42 | reword, test next | it works as a clock: 90 of 100 leave 5 - 16 s after the fill, the middle 10.3. Never set against a plain clock |
| 12 | 5 $ at the stop | keep | holds: 1 577 of 1 625 sizes, the other 12 a grid cut by the prints |
| 13, 14 | exit price, fees | keep | not touched |

Of the four grounds named in the brief the mark has broken none. It has taken away the 60 s' excuse and one possible new ground for the order's life.

## 2. The mark's second

Share of 100 by the ms of the second (by chance 5 / 20 / 25 / 25 / 25):

| | 0 - 50 | 50 - 250 | 250 - 500 | 500 - 750 | 750 - 1000 |
|---|---|---|---|---|---|
| blow | 6 | 24 | 24 | 24 | 23 |
| order at the book | 7 | 23 | 25 | 21 | 25 |
| fill | 5 | **30** | 21 | 21 | 23 |
| fill, a row of 1 % that way (83 a grid) | 6 | **49** | 20 | 11 | 14 |
| stop later than 250 ms after the fill (100 a grid) | 6 | **48** [36 - 63] | 16 | 13 | 17 |
| way out by the MACD | 6 | 21 | 23 | 24 | 26 |

The wave fills us and it stops us. It does not start the blow and does not close the good lots.

**Before or after the next row.**

| | lots a grid | $ | R a lot, coin-days | blocks |
|---|---|---|---|---|
| filled before the next row | 272 | 885 | +0.65 [+0.45; +0.84] | [+0.45; +0.87] |
| filled after it | 134 | 63 | +0.09 [-0.13; +0.33] | [-0.14; +0.36] |
| difference | | | +0.56 [+0.23; +0.87] | [+0.21; +0.89] |
| the same with seven false stamps, 125 .. 875 ms later | | | +0.43 .. +0.57 | all above 0 |

So it is the wait. Within waits of 5 - 1 000 ms the true row gives +0.62, the false ones +0.17 .. +0.68. No rule may be hung on the row here.

**Is the money the wave's?** No.
- Filled 50 - 250 ms after a row of 1 % that way: 42 lots, 140 $ (15 %), +0.67 R [+0.16; +1.20]; against the rest +0.25 [-0.30; +0.84], not told apart.
- The push of 0.27 % on their size is 36 $, 4 % of the money; on every fill in a second with such a row 69 $, 7 %. That is the ceiling.
- 788 of 948 $ come from the 240 lots with no such row in the 60 s before the fill.

**What the row does tell: the state before the order.** A row of 1 % that way, 250 ms - 60 s old at the arrival (known in time if the row reaches us in 250 ms):

| | lots a grid | $ | R a lot | fall, $ |
|---|---|---|---|---|
| such a row | 97 | 40 | +0.08 [-0.32; +0.35] | |
| none | 309 | 908 | +0.59 | 39 |
| difference | | | +0.51, coin-days [+0.18; +0.94], blocks [+0.27; +0.90] | |

The windows 5, 10, 20, 30, 60 s all lean one way; so do October, November and December (by the fill). It is not only the frozen page's «repeated blow»: inside first blows +0.24 against +0.67, inside repeated ones +0.04 against +0.36. The likely reason: our order stands at the old extreme and is filled only by a new one; if that comes when the wave should already be given back, the move is real (fills 250 ms and more after such a row: 116 lots, +21 $, +0.04 R).

**What may be said on lots seen this often.** About 150 cuts were looked at here. Ceilings and noes hold («not the wave's money», «not the row but the wait»). The state of the mark is the best of many cuts: a row for new days, not a filter.

## 3. Hours when many coins move

Hours with 20 and more coins blown by 2.5 % one way: 15 of the 79 days' hours, 8 with lots of ours.

| | lots a grid | $ | R a lot | fall, $ |
|---|---|---|---|---|
| these hours | 39 | 39 | +0.20 [-0.76; +0.70] | 60 |
| all others | 367 | 909 | +0.50 [+0.33; +0.67] | 50 |
| 16+ other coins in the 10 min before the order (known in time) | 19 | 8 | +0.09 [-0.50; +0.70] | |

- **4 December, 22 - 23 h: 6 lots, +18 $.** The crash that hurt the wave's lots did not hurt the live rule.
- 24 of the 39 lots are one hour, 23 October 19 h, 22 of them IRYSUSDT (+48 $): one coin, not the market.
- The furthest fall of 52 $ (23 October 19:55 - 24 October 01:30, 9 lots) has 17 $, a third, from that hour.
- A stop costs 1.39 R there against 0.98: -0.42 [-0.96; +0.08], not told apart.
- What guards us is the deposit: never more than 2 lots open, 437 $. Of the 6.75 refused lots 5 are of 23 October 19 h (+60 $ not taken).
- **The hole in the text is place 2, «a resting order holds nothing».** The exchange keeps margin for resting orders. At most 4 rest at once (4 December) and 8 are sent in 10 s. If they hold their size at 1x: 965 $, fall 52, the same money (model). With a higher leverage set, all may be filled: 3 at once, 748 $.

What the spec has to say: no ban, no filter; the bound is the deposit, and the robot itself must keep it.

## 4. Calibration

- **Most over-fitted number: the exit's 12/104/42.** The only one of four whose peak stays above its neighbours at a full 5 $: 23 R [3; 49], about a tenth of the sum; his own 2/39/15 makes 415 $ less. And it acts as a clock of about 10 s that nobody has set against a plain clock.
- **Untested number: the share of fills in the rush that are real,** taken as 100 of 100. 639 of 948 $ hang on it. The mark study changes nothing in this; Test 0 stays first.
- **MAE / MFE, in R (10 / 50 / 90 of 100).** Won: against us 0.04 / 0.41 / 0.94, for us 1.32 / 2.51 / 3.96. Lost: 1.01 / 1.20 / 2.14 and 0.17 / 1.27 / 2.78. On the deposit MPP 1.99 %, MPU -0.84 % (his «мпп», «мпу»).
- **Is profit bought by sitting through a loss? Inside the stop, partly; beyond it, no.** No lot that touched the stop was held on to the MACD (0 of 1 625). The stop is set before the entry, 1.5 % at the middle, 2.4 at 90 of 100, never moved. Lost lots last 0.7 s at the middle, won ones 10.
  - 95 won lots a grid stood half way to the stop or further: 724 of the 1 950 $ won. All 270 that got there end at -275 $; cut there they would make -676 (model, no slip). So about 400 $ is paid for giving the lot its whole stop. That is what a stop is for; the narrower one of the map (0.15) made less too.
  - **43 $ (5 %) is luck of the flight:** 13 lots a grid touched the stop and left in plus because the price came back in the 8 ms. Not to be counted on.
- 102 of the 179 lost lots had been 1 R in plus (-602 $). Targets of 2 and 3 R were run and lose 61 and 64 R: a label, no way out of it.

## 5. The next form: fair as a measurement, not yet as a choice

Open half only (3 774 lots; fine step 1 408).

| point | count | say |
|---|---|---|
| S1, a quarter of the push | 0.27 % from the entry at the middle; within 10 s the price goes 0.82 % against us at the middle and 0.13 in the calmest tenth. At least 44 of 100 lots hit it, about 7 of 10 between the known points (model) | synthetic: the live rule's quarter copied onto a push ten times smaller. Out |
| 5 $ risk | 97 of 100 lots with S1 and 63 with S2 stand at the 500 $ limit; the risk is 1.7 and 4.1 $ at the middle, fees a fifth of S1's | the size is «500 $», say so; count in $, not R |
| «its extreme» | 34 of 100 entries are already past the push of + 200 ms | the furthest print up to the send (+ 246 ms) |
| O3, half and half | lot by lot the mean of O1 and O2: it can never be the largest | synthetic, out |
| O1, the limit | 53 of 100 fine lots stand past it at + 10 s; the other 47 have no way out but the stop and hold the whole deposit | the rest leaves by O2's break |
| six cells | two stops have no neighbour between them | **six is right, other six:** the stop 1/2, 1 and 2 pushes beyond the extreme (0.44, 0.76 and 1.41 % from the entry at the middle, under live's 1.5; at the widest 81 of 100 lots do risk 5 $) x O1, O2 |
| choice by an equal furthest fall | one path of 40 days; a lot at 500 $ cannot be scaled up | the mean over the SD of the daily $, paired, the fall beside |
| ban when the whole market falls | open half, 8 and more other coins the same way in 60 s: **+1.35 % [+0.92; +1.74], 71 lots,** alone +0.34 | the idea comes from the closed half's 4 December: not allowed as a choice, and the open half says the opposite. A row. The guard is one lot, 500 $, a stop |
| a live lot beside | open half -0.06 (411 lots) against +0.40 | the -1.05 is the closed half's: do not use it. A row |
| the fine step as the only list | the rest makes +0.23 [+0.12; +0.34] too | main = fine step (live's own list, not picked here), the rest a row |
| own 500 $ on stored books | the hour's book is there for 698 of 1 408 fine lots; by prints both parts make +0.55 | fetch the rest first, or say «half» |
| one deposit with live | a live lot is open in the 10 s of 149 of the 1 408 | write who goes first: a wave lot takes all 500 $ |

Missing besides: a row with the measured form itself (no stop, out at + 10 s: 3 875 $ at a fall of 294, one lot at a time, others' prints), so that the price of the stop is seen; how late the row reaches us (in at + 500 ms leaves +0.22 of +0.35, all contracts); the count of cells tried, about 150 before this. **The closed half is spent:** the chosen cell gets its word on new days only.

## Texts to change

In `spec-v8-draft.md`:
1. «The book now», after «over 149 $ in one path of twenty.» → «**Won: 54 of 100 to expect (two draws in three 50 - 58), seen 56.** The three numbers stand after the study of the mark (critic, 25.12).»
2. Row 2, now, add → «The mark's wave does not make the blow: 18 of 406 come within 1 s after a mark row of 1 % that way.»
3. Row 3, now, add → «The timer does not see to a fresh start: 115 of 406 orders arrive with a mark row of 1 % that way in the last 60 s, +0.10 R a lot.»
4. Row 9, now, add → «Ending the life at the next mark row is no better ground: filled before it +0.65 R, after it +0.09, but stamps moved by 125 - 875 ms give the same difference. It is the wait, not the mark.»
5. Row 10, from «6 stops a grid would be beyond it» to «not modelled.» → «by the mark row of that millisecond 1 stop a grid is beyond it, and 2 orders a grid stand past the limit-price bound and would be refused (-10 $); bounds of one snapshot of December, not modelled.» Then in the state strike «; the exchange's bound is not modelled».
6. Row 11, now, add → «In practice a clock: 90 of 100 of its exits come 5 - 16 s after the fill, 10.3 at the middle. Not yet set against a plain clock of the same length. The most over-fitted number of the spec.»
7. «How it is read», place 2, last sentence → «In the model a resting order holds nothing; the exchange keeps margin for it. At most 4 rest at once. If each holds its size at 1x the money is the same (965 against 948 $, model). The robot itself keeps open lots under 500 $.»
8. New paragraph after «His bars» → «**The mark's second (25.12).** 30 of 100 fills and 48 of 100 later stops stand 50 - 250 ms after the whole second, 20 by chance: the wave of the mark fills us and stops us. The money is not the wave's: 42 lots filled in it make 140 of 948 $, its own push is 36 $ of that. The stop is not held back for the wave.»
9. New paragraph → «**When many coins move at once.** 15 hours with 20 and more coins blown one way: 39 lots, +39 $, +0.20 R [-0.76; +0.70]; 24 of them in one hour, 23 October 19 h, 22 of IRYSUSDT. The crash of 4 December: 6 lots, +18 $. No ban and no filter. The bound is the deposit: never more than 2 lots open, 437 $.»
10. New paragraph → «**Against the stop.** Won lots stood 0.41 R against us at the middle, 0.94 at 90 of 100; no lot past its stop was kept. 13 lots a grid (+43 $) touched the stop and left in plus because the price came back in 8 ms: luck of the flight.»
11. Weak place 3, first sentence, add → «Most of all the exit's periods: 23 R [3; 49] above their neighbours, his 2/39/15 makes 415 $ less.»

In `new-days-freeze.md` § 4:
12. New row → «**The mark's state before the order** (critic, 25.12; the best of about 150 cuts on the seen days, a label, no lot is dropped). Lots of cell 3404 whose order arrives 250 ms - 60 s after a printed mark row of 1 % and more in the blow's way (row and reset as in `markevent/fade/rec.rs`) against the rest. Read: R a lot, $ and fall of both; beside, inside first and repeated blows apart; the same with the futures' own 1 % in 1 s in place of the row. Seen: 97 lots a grid, +40 $, +0.08 R, against +0.59; without them 908 $ at a fall of 39.»

## The next tests, by worth
1. **Test 0,** live, his word: real fills and arrival in the rush; 430 $ of the figure hang on it. Log the arrival of the mark row in the same seconds: text 12 and the next form both need it.
2. **The next form with the six cells of item 5,** open half, stored books. The largest new money, all of it model so far.
3. **The exit against a plain clock** of 8, 10 and 12 s, as a placebo, never as a rule: does the colour earn anything? One walk over stored fills.
4. **The mark's state** (text 12): costs nothing, waits for new days. First its twin from the price alone on the seen days: if that does as well, the mark is not needed.
5. **The look of the histogram,** 12/104/42 beside his 2/39/15 on ten trades: asked for by him, still not done.

## Development
- What works: the fill within a second at the extreme, with no big mark row in the minute behind it: 230 lots and 761 $ of the 948.
- The two trades fit together: live earns where the mark stands still, the wave's lot only where it jumps. One deposit for both is worth a page once the next form has its price on the book.
- An outsider kept alive: taking the order back 250 ms after a row of 1 % that way. The 49 lots it could catch make -23 $, the fall gets no smaller (58 $): no money now, but it is an event and not a timer.

## Not checked
- The code against the text (clean room of 24.12 taken). The tape: what a stopped lot did after the wave, when the best price came, a clock exit.
- How late the mark row reaches us. The share of S1's hits is from two separate spreads, not lot by lot.
- The exchange's margin rule is from its public description, not tried on an account.
- 8 lots a grid (+61 $) stand on rows more than 15 % off the index or after a gap: no row is said of them.
- The resting orders are taken by the coin-day's step: it agrees with the lots' own flag in 87 of 100 orders, so their number is rather too high.
- No correction for the number of cuts.

## Reproduce
`kb/task/TK-1125/spec-mark-critic/`: `ev.py` (moments), `near.rs` (mark rows beside them, `rustc --edition 2021 -O`), `base.py`, `a1` - `a9`, `b1` - `b5` with their `.txt`. On srv `/data/tk1125/critic-mark/`; `ev.py`, `a6`, `a8`, `b4` need `x/x1` from `one-clock/runs.tgz`. Bands: 4 000 draws, seed 1, coin-days and 3-day blocks; where one band is given it is the wider or the blocks'. The mark rows lie in memory (`/dev/shm`) and go with a restart; `near.tsv` keeps what was read.
