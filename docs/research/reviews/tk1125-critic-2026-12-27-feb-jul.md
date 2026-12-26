# TK-1125 critic: the reading of the one honest look, February - July 2026

Read: `kb/task/TK-1125/new-days-result.md` @ 8f946f701 with its tables, `new-days-freeze.md`, `spec-v8-draft.md`, `life-flight.md`, `delay-curve.md`, `open-loss.md`, `week-dec25.md`. Own count over the stored lots: `kb/task/TK-1125/look-critic/` (scripts and outputs). Its gate: cell 3404, fine step, 2 141.19 $ / 1 119.75 trades / fall 68.06 $, and the seen days 954.39 / 406.25 / 52.41, equal to the page. $ = one 500 $ deposit, four grids / 4.

**Verdict: FIX. The strategy is alive on the backtest; the sentence is not fit to be told as written (6 texts).** The number that decides: with an order twice as late (8 ms), nothing refilled, February - July still keeps 927 $ [460 .. 1 414] of 2 141, and with the worst exit price and a print 5 bps beyond us on top 475 $ [53 .. 903].

Scope vs owner words: «если дед энд то поштормим куда идти» asks alive or not, and «поверхностные выводы ложно положительные ложноотрицательные не нужны» asks both ways; nothing is re-chosen here, every cut made after the look is marked so.
Speed first: stored tables, passes of 5 - 40 s; one reading of the tape by the stored Rust reader `retune fill-real`, 198 coin-months in about 3 min on two threads; no engine run, no lock.
Drop basis: 6 conditions, 1 checked as detectors (the fine step, here: +0.09 R [-0.03 .. +0.21] on the new days), 0 only label, 5 reject (LYNUSDT and the 500 $ deposit are his; the 60 s timer, the order's life by a second MACD and the size cut are ours).
False positive: April is 30 % of the $, the last three months 62 %, the ten best trades 16 %; all below the level at which one part carries it.
False negative: an order that lives 1 s gives up 94 $ [-276 .. +95] of 2 226 (4 %) and takes 27 % fewer trades (usual clock).

## 1. Alive, or a trait of the count?

**The page's rows are of two clocks.** 3 058, 1 541 and 2 856 $ (2 ms) belong to the usual clock (2 226 $). Beside the headline of 2 141 $ stand 2 958 (engine's price) and 1 517 (worst of three). 2 ms on one clock was not read.

| what is left of 2 141 $ (428 %), February - July | $ [95 %, 3-day blocks] | % of the deposit | months above 0 |
|---|---|---|---|
| as read | 2 141 [1 483 .. 2 840] | 428 | 6 of 6 |
| the worst of three exit prices | 1 517 [902 .. 2 143] | 303 | 6 of 6 (March +4) |
| 5 / 6 / 8 ms, by the ratio of the seen days (163 / 130 / 105 of 191) | 1 827 / 1 457 / 1 177 | 365 / 291 / 235 | - |
| 5 / 6 / 8 ms, floor on these lots: fills of the first 1 / 2 / 4 ms gone, nothing filled later in their place | 1 818 / 1 579 / 927 | 364 / 316 / 185 | 5 of 6, March below |
| 12 / 20 ms, the same floor | 487 [106 .. 884] / 236 [-91 .. 570] | 97 / 47 | 5 of 6 |
| 8 ms floor + worst price + a print 5 bps beyond us | 475 [53 .. 903] | 95 | 5 of 6 |
| without the best 1 % of lots | 1 755 | 351 | - |
| without the best five days / three coins / April | 1 669 / 1 620 / 1 489 | 334 / 324 / 298 | - |
| without that 1 %, those five days and those three coins at once | 990 on 893 trades | 198 | - |

- **Weeks:** 23 of 27 above zero, the worst -30 $. Trades: 1 131 separate ones; the four grids are the same trades four times, not four proofs.
- **Queue: not the weak place.** The engine already asks a print one step THROUGH our price, so 2 141 $ is that row. In the ms of the fill 16 times our size traded at our price or beyond (middle; 917 of 1 120 lots of one grid read, five coin-months of SIREN, RAVE, H and LAB went over the 3 GB). Cutting each lot to a quarter of that leaves 1 952 of 1 974 $, to a tenth 1 789.
- **Asking a deeper print** leaves 1 889 $ at 5 bps, 1 692 at 10, 1 211 at 20, 47 at 50. This drops the best lots by construction (they average +1.6 R, because the price turned at us): a stress, not an estimate.
- **Prices lean against us, not for us:** the book is worse than the tape by 843 $ and better by 101 $.

**What this does not carry to today: speed.** On October - December 30 of 100 lots and 51 of 100 $ are filled in the first ms our order can fill; in February - July 15 and 16. February - July forgives a late order (floor at 5 ms 85 % of the $) more than October - December (49 %). Why the second push came later then is not examined. For a robot started now the ratio of October - December is the one to use.

## 2. His eye on the form

| | Feb | Mar | Apr | May | Jun | Jul | Oct | Nov | Dec 1-18 |
|---|---|---|---|---|---|---|---|---|---|
| % of the deposit | 25 | 8 | 131 | 92 | 104 | 69 | 114 | 54 | 23 |
| $ a day | 4.5 | 1.2 | 21.7 | 15.2 | 17.0 | 11.1 | 18.4 | 9.0 | 6.3 |
| trades a day | 3.4 | 3.3 | 11.9 | 3.8 | 8.9 | 5.8 | 7.1 | 2.8 | 5.7 |
| sticks of 5 % a day, fine step | 7.6 | 6.4 | 25.2 | 10.7 | 23.7 | 12.0 | 16.9 | 7.2 | 11.8 |
| of them filled, of 100 | 45 | 54 | 48 | 37 | 37 | 48 | 43 | 39 | 50 |
| R a trade (error by days) | 0.26 (0.18) | 0.07 (0.17) | 0.37 (0.07) | 0.76 (0.16) | 0.38 (0.08) | 0.36 (0.08) | 0.52 (0.11) | 0.62 (0.20) | 0.18 (0.10) |

- **December is a weak month, not a shown break.** By the day it earned more than February and March; what is low is R, not the count or the share filled. 0.18 is 1.9 errors under the common 0.37. After February - March came April. That does not prove December is followed by the same.
- **His alarm has one real leg: the week of 19 - 25 December.** Two trades on 18 sticks. The 175 + 73 seven-day windows before it hold at least 5 trades and 21 sticks. It is the thinnest of all, over a holiday, seven days: not told.
- **What moves the month: how many sticks fall on these coins.** Over nine months the $ a day go with the count of fine-step sticks (0.85) and of trades (0.78), less with R (0.53), and not with the whole market's turnover (-0.48). The stick's size (5.9 - 6.2 % at the middle) and the best move after the fill (2.8 - 3.5 %) hardly change. The coins' own volatility was not measured apart; the count of sticks stands for it. R differs between months a little more than chance (chi2 16.4 on 8, bound 15.5): May high, March low.
- **It cannot be seen coming:** a week's trades tell the next week's count (0.47), a week's $ do not tell the next week's (-0.04).

**What a worst month means for him** (model, blocks of 3 days drawn from February - July):

| the edge that is left | month below zero | longest without a new high, middle / 1 in 20, days | largest fall in half a year, middle / 1 in 20 |
|---|---|---|---|
| as read | 0.1 of 100 | 11 / 22 | 12 / 20 % |
| 0.55 of it (8 ms) | 5 | 23 / 53 | 20 / 35 % |
| months like February, March and December only, as read / 0.55 | 7 / 22 | 25 / 61, 48 / 126 | 16 / 29 %, 23 / 45 % |

Measured: none of 202 windows of 30 days is below zero (lowest +19 $); the longest stretch without a new high is 14.5 days, from 25 February; the longest row of losers 10.

## 3. What was predicted and what came

- **Not carried: the deep book** (word 2). -0.119 R [-0.344 .. 0.119] against +0.545 seen. The $ taken by the blow turned the same way: -0.163 R for 413 000 $ and more.
- **"The first blow was not confirmed" is wrong.** The door was shut by word 2, so it is no word; the row repeats: +0.295 R [0.051 .. 0.555] against +0.406 seen, one clock +0.276 [0.031 .. 0.545]. On rises alone it is not told apart (+0.208 [-0.072 .. 0.489]).
- **Not carried: longs over shorts.** Seen +0.37 R [+0.03 .. +0.63], new -0.04 [-0.21 .. +0.15]. Long 945 $ (0.37 R, 5 of 6 months, March -48 $), short 1 196 $ (0.40 R, 6 of 6).
- **Mostly not carried: the fine step as a source of money.** Fine less coarse +0.41 R seen, +0.09 [-0.03 .. +0.21] new (without the BABYUSDT lot). What it still buys is a smaller fall: 15 against 46 % of the deposit on the usual clock. It is a border of risk now, not of profit.
- **Not carried: "over 850 M$ loses"** (+144 $ [-43 .. 373]) and "the 1 s order falls less" (80 against 74 $).
- **Carried:** fills within 1 s of the first print pay, later ones little (+0.453 R [0.270 .. 0.632]; seen +0.51). P13 is under the base, -159 $ [-295 .. -38]: the order's own MACD 6/52/21 stays, the question spec row 9 had left to this look.
- **The forecast was low:** 500 $ of 79 days were expected (95 % 80 - 1 000), 935 $ per 79 days came. R shrank by a fifth (0.47 -> 0.38), the trades a day rose (5.1 -> 6.2).

## 4. Risk

- **Fall:** 68 $ (14 %) by closed trades, 22 - 27 March. By open marks, every lot at its own worst moment, at most 75 $ (15 %). At most two lots open, one a side, 491 $ standing.
- **The stop is not 5 $.** Worst -23.7 $ (4.7 % of the deposit, KOMAUSDT 5 April: the tape's price says +2.1 $, the book -23.7). 60 trades of 1 120 lost over 1.5 R, 640 $ together.
- **"All coins" cannot be offered.** Its short of 5 June lost 231 $ on 140 $ of size: the price stood 2.6 times higher. Ten trades of 2 891 off the fine step lost over 5 R. The one-clock figure for all coins (-4 347 $) is one exit at 68 times the fill, far past the exchange's bound on market orders (10 - 40 % from the mark, `exchange-bound.md:5`); without it the row is about +5 026 $. Neither figure is to be told before the verifier's word on that book.
- **Can it happen on the fine step? Not seen, not excluded.** None of 1 541 trades lost over 5 R. That bounds it only at under 0.19 % of trades, up to four a year. The same 2.6 times against a 376 $ short is -620 $: the deposit is gone at 1x.
- **Leverage:** the path of February - July dies at 5.0 - 5.7x; with a jump of 30 % against one short on top at 2.4x; with a doubled price at 1.1x. 2x lives through this path with a fall near 30 %.

## 5. What a backtest cannot say here, in order of money

1. **Speed in the rush, from a place not yet rented:** 4 -> 8 ms costs 960 - 1 210 $ of 2 141.
2. **The exit's real price:** 624 $ less at the worst of the three prices (1 517), 817 $ more at the engine's (2 958).
3. **Refusals.** The engine refuses 4.5 % of the sends (12 % on October - December) by the last print; the exchange decides by its book.
4. **One jump on a fine-step coin:** up to the whole deposit, once.
5. **Queue and our own 500 $:** 22 - 185 $ of 1 974 at a quarter / a tenth of what traded.

**The cheapest test that could prove it false.**
- **A. No orders, up to 3 days** (В-378, already his word; it waits for the machine's address): news + way of the order in the rush. False as a 4 ms strategy if the middle is over 8 ms. The machine's price was not counted.
- **B. Smallest orders, his decision:** 110 trades at a tenth of the size (0.5 $ at the stop, about 32 $ a lot; each coin's smallest order was not checked). About 18 days at the rate of February - July, longer if the last week goes on. With no edge the lowest point is 5 $ at the middle, 16 $ in one case of twenty. The sum ends below zero in 1 case of 100 if the edge is as read, 7 if 0.55 of it is left, 50 if there is none. The first 100 sends (about 8 days) already tell the arrival, the refusals and the share of the model's fills that are real.

## 6. The two axes, what works and why

**Cell: true+ for "the rule earns on the model's fills"; not scored for "it earns live".** Pushed toward no: best days, coins, month, worst price and a late order together do not take it under zero. Pushed toward yes: the forecast was half of what came.

**What works.** The order that is filled fast after a fast turn: the price has gone 5 % in under a second, turns by 2 %, and the second push that takes our limit is the last. Found after the look, about 30 cuts read: a turn within 10 ms of the blow pays +0.50 R more than a slower one (seen +0.27); a fill within 10 ms of the order +0.48 (seen +0.58). The first is known before the send.

## The sentence

**May be told:**

> «Нет, это не дед энд: за февраль – июль, по замороженным заранее правилам, бэктест даёт +428 % от депозита 500 $, плюс во всех шести месяцах. По худшей цене выхода остаётся 303 %, при задержке 8 мс вместо 4 — примерно 185 – 235 %. Декабрь слабый, но не слом: 6 $ в день, в феврале было 4,5, в марте 1,2. Просадка 14 %, в плохом полугодии ждать 20 – 35 %. Живьём не проверено главное: успевает ли наша заявка в рывке.»

**May not be said:**
- "six months nobody had looked at": passes 4 / 5 of this task read them for the idea and came out plus (`new-days-freeze.md:6`). True is: "the rule's numbers were not chosen on them".
- "it earns" without "on a backtest"; 14 % as the fall to expect; "December is only noise" (1.9 errors, and the last week is the thinnest of all).
- "the queue eats it", "take all coins", "leverage is safe because the fall is 14 %".
- 1 541 / 2 856 / 3 058 $ beside 2 141: another clock.

## FIX

1. The sentence → the text above.
2. `new-days-result.md:37` → its "plus / minus" 1.82 is all plus over all minus; the spec's 1.53 is a mean win over a mean loss, and by that the new days give 1.57. `:93` → say beside it that on one clock with live's charge the worst price gives 1 517 $; the 1 384 of line 117 is charged from 3404's own lots.
3. `spec-v8-draft.md:32` and `:49` → strike the fine step as a source of money and "over 850 M$ loses"; the step stays as a border of risk.
4. `spec-v8-draft.md:37`, `:39` → "103 of 200 R in the first ms", "71 % within 4 ms" are October - December only; February - July 16 and 56 of 100.
5. `spec-v8-draft.md:25` → the split long 1.78 / short 1.38 was not repeated (1.57 / 1.57 by the same measure); `:17` and `:25` → the forecast of 79 days was read: 935 $ for 500. `:40` → P13 read, the life's own MACD stays.
6. `kb/task/TK-1125.md:72` → "the book at 100 000 $ stays the frozen one": strike, not carried. `life-flight.md:3` → the smaller fall of the 1 s order was not repeated.

The site was looked at only through its page file: it prints trades and totals, no such claim was found there. The live data files were not read.

## Development

1. **Next step, one: the listening machine in Tokyo (В-378), no orders.** It touches the largest unknown and can stop the idea for nothing but the rent.
2. Then the smallest orders (B above), the days after 25 December as the clean forward at the same time: count and R beside December's.
3. For days not yet seen, one row each, written before: only turns within 10 ms of the blow; the 1 s order (fewer trades for the same money); the first blow as its own word, before the book.
4. A guard for the jump, since the stop does not hold it: a smaller lot or a cap on shorts by the deposit left if the price goes 2.6 times. Its price in $ is not counted.
5. Outsiders kept: coarse-step coins earn +0.29 R on the new days, near the fine ones; they need the guard of item 4 first.

## Not checked

The BABYUSDT book and the lots from raw prints (the verifier's); 5 / 6 / 8 ms by the engine on the new days (needs the lock); why the second push came later in February - July; August and September; funding; exchange bounds and tiers of those days; the risk row H-601.
