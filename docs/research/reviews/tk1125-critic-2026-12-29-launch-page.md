# TK-1125 critic: the launch page at the 6 ms road

Reviewed: `kb/task/TK-1125/launch.md`, `timed-order.md`, `brake/road-*.tsv`, `looks/src/assembly/rows/brake/{road,quota}.rs`, `tools/p42/tk1125/brake/road.sh` @ db035e70e (`t3/tk1125-launch-2`). Verdict: **FIX, 7 must and 4 nice. The variant, the brake, the fall line and the ratio count stand. The won part of the switch-off line goes out: it costs money in every world where the robot still earns and saves nothing the fall line does not save.**

Owner: «ну давай ещзе поищешь взлом для сокращения риска и наверно все будем думать над запуском в прод» · «Да под реальнуб задержку» · «меня интересует всегда просадка и риск ревард» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии».

Every $: version 4 with a third and the brake, 500 $, 6 ms, February - July | 1 October - 18 December 2026, seen days, backtest. My own replay of the stored lots gives 7.9 / 1.87 / 3 468 | 8.0 / 2.01 / 846 (page 7.8 / 1.86 / 3 469 | 8.0 / 2.01 / 848). «180 days» = 60 blocks of 3 days of one range, 4 000 histories, brake on (model).

Scope vs owner words: «просадка и риск ревард» -> each action is read by $ and by the one-in-twenty result; «под реальнуб задержку» -> the live count is tested at news + 3 ms, not at a fixed cell; «ищем взлом» -> one better form, no new version.
Speed first: stored lots only, no engine; 8 worlds x 6 actions x 2 ranges in 52 s on 3 threads (srv `/tmp/tk1125-crit8`), 20 GB free at the start.
Drop basis: 4 conditions, 3 checked as detectors (won line, fall line, 22 of 30), 1 only label (the ladder's stop on the order's way).
False positive: without the brake the best month holds 26 % (April) | 54 % (October) of the $, the ten best lots 7 | 22 %; so October - December's $ lean on October.
False negative: the fall line alone looks weaker (it calls 20 of 100 half-broken robots within 300 lots against 71) and is the steadier one: a sound robot is called in 6.8 | 5.0 % of 180-day histories, with the won line in 7.4 | 66.3 %.
Axes: "0.540 / 8.6 calls 1 in 20" = false plus. "The fall line guards the deposit" = true plus on both ranges. "Half of the fast fills missing = a broken robot" = false plus: it still earns. "22 of 30 separates the two worlds" = true plus for fakes, false minus for a sound robot with a queue.

## 1. The switch-off line

**Honest over two seasons? No.** The 4.9 % comes from histories that mix blocks of both ranges, so a poor season is always diluted. A robot lives in one season at a time: by days 181 x 3.0 + 79 x 25.3 = **9.8 %**, 1 in 10. And 300 lots are 5 - 8 weeks. Over 180 days the line calls a sound robot in 7.4 | **66.3 %**. The fall part alone is even: 6.8 | 5.0 %.

**On the real October - December path** it switches off on 24 October, lot 163, at +268 $, largest fall so far 6.5 %. The other 578 $ of 846 are never made.

**What each action leaves after 180 days, mean $ (one in twenty is worse than):**

| the robot | no line | page: won or fall, off | fall alone, off | **fall alone, then 15 $, at most 100 such lots** |
|---|---|---|---|---|
| sound | 3 439 \| 1 955 | 3 305 \| **1 232** | 3 322 \| 1 913 | **3 438 \| 1 955** |
| half of the fast won lots gone | 1 448 \| 766 | **451 \| 157** | 1 105 \| 576 | **1 429 \| 754** |
| edge half of today's | 1 359 \| 696 | 551 \| 219 | 574 \| 431 | **1 237 \| 661** |
| all fast won lots gone | 4 \| 3 (-135 \| -96) | 6 \| -2 (-43 \| -43) | 8 \| -1 (-44 \| -44) | 12 \| -1 (-54 \| -57) |
| edge zero | 11 \| 2 (-121 \| -112) | 7 \| 1 (-44 \| -44) | 7 \| 1 (-44 \| -44) | 9 \| 2 (-54 \| -56) |
| edge minus half of today's | -483 \| -318 (-620 \| -424) | -32 \| -29 (-47 \| -45) | -32 \| -29 (-47 \| -45) | -39 \| -37 (-57 \| -58) |

- **A false call costs** 1 805 | 1 090 $ on average if the robot then stays off to the end of the 180 days.
- **A true call saves** 451 | 289 $ where the edge is minus half. At a zero edge the mean does not move and the one-in-twenty result goes from -121 | -112 to -44 $.
- **Half of the fast fills gone is not a loss.** That robot earns 1 448 | 766 $ in 180 days at a one-in-twenty fall of 10.3 | 10.7 %. At the call it stands at **+420 | +157 $** (one in twenty: +10 | -20). So lot 205 is not too late: nothing is lost by then, and switching off loses the rest, 1 018 | 609 $. It is a reason to repair, not to stop. $ reach zero only when nearly all fast won lots are gone.
- **The won part saves nothing of its own.** At a zero edge both forms call at the same lot (101 against 101 | 94 against 96), at minus half at lot 42 | 40, with the same $. Only with all fast won lots gone is it sooner (66 against 92 | 63 against 98), for the same $.

**The one form: at a fall over 8.6 % the orders go to 20 $ and the count goes on** (counted at 15 $; 20 because of the take, §2). The brake's sum is kept on paper, as if its quarter had been sent. Back to the quarter when the paper fall is under 7 %. After 100 such small lots in all without a lasting return: off. It is the brake's third step, not a new rule. Against "off" it costs about 10 $ in the one-in-twenty case of a broken robot and gives back 116 | 42 $ a half-year with a sound one, 324 | 178 $ with half of the fast won lots gone. The cap of 100 is one of three looked at (50, 100, 200: a corner, not a peak). The won share stays in the log as a message.

**The number for the owner:** a robot with a zero edge or worse costs about 45 - 60 $ of the 500, one time in twenty more. One lot can jump over the line by itself: ROBOUSDT on 4 September, -57.5 $, 11.5 % of the deposit, left out there only because the deposit was busy. With "off" such a lot ends a sound robot.

## 2. The live count (30 promised fast won lots)

At news + 3 ms the robot's own lots differ from the 6 ms replay. Of the promised ones 91 | 92 % are still filled when a fill of the same coin and side within 2 s counts; when it must be *fast* again only 71 - 92 % (the 4 and 8 ms lots). So the match must be written down.

| road news + 3 ms, of 100 counts | under 22 = stop (page) | **under 19 = stop** |
|---|---|---|
| sound, nothing hidden | 0 \| 0 | 0 \| 0 |
| sound, the hardest queue of the tape (17 of 100 won lots lost) | **29 \| 25** | **4 \| 2** |
| half are fakes | 100 \| 100 | 96 \| 96 |
| half are fakes, and the queue | 100 | 100 |

**It separates the two worlds, at 19, not at 22.** At 22 the page stops one sound robot in four where a queue exists; «about 25» was counted at 4 ms with no loss from the road. At 19 both errors are under 1 in 20 (on a quiet road, order 0.6 ms: sound stopped 1, fakes passed 7 of 100). The 30 stand in 29 - 30 different minutes, so they are nearly 30 separate trials.

- **15 $ is too small.** With the exchange's own filters (below) the take, a third, falls under 5 $ in **70 | 75 %** of the list lots at 15 $: a short's take stands 2.5 % lower, and the lot step rounds down. At **20 $**: 5 | 2 %. Whether a closing order is exempt in hedge mode is not known; 20 $ needs no answer.
- **"10 - 14 days" is the rich season.** The page's own table says 7 | 17.5 days at the middle, 33 at most. Plan one to five weeks.
- **It should never stop counting.** It needs only the day's tape and the robot's log. As a rolling count of the last 30 it sees missing fills after 30 promised lots at every size: about 1 - 2.5 weeks against lot 205.

## 3. The timed order at a blow

The plan answers the question asked, how long an order takes in a rush. Four repairs:
1. **It reads the road at the middle; the page reads it by $.** News + 3 ms is 7.0 | 6.8 ms at the middle and lands in the "7 or 8 ms" row, while by $ it is the 6 - 6.7 ms cell of the headline. News + 0.6 ms is 4.4 | 4.1 at the middle and about 5 by $. Read each order's road held between 4 and 8 ms, and take the mean.
2. **The stop contradicts the headline.** "Median over 3 ms" stops the robot on every second day if the order takes exactly the owner's 3 ms.
3. **How many** (95 of 100 readings, model on the measured news):

| road news + 3 ms | 45 orders | 135 | 315 |
|---|---|---|---|
| at the middle | 6.2 - 8.0 | 6.6 - 7.6 | 6.7 - 7.4 |
| by $ | 6.4 - 7.1 | 6.5 - 7.0 | 6.6 - 6.9 |

   45 orders decide between 5, 6 and 7 ms by $, never at the middle. But one day is one day: the news' middle moved between 2.9 and 4.5 ms over nine days. **Smallest: 135 orders on three separate days, about 0.75 $.**
4. **The moment and the line.** The robot sends at the bounce, not at the blow; send at the first 2 % bounce after a 3 % blow, over ws-fapi as on 29.12. In a second with several coins send on each: that is the crash case.

Not shown by it, beyond the page's list: a chain of resends, and the road over 8 ms, for which no $ were counted (35 of 100 orders at news + 3 ms).

## 4. The exchange's rules

- **Window and counter are right:** one symbol, fixed 10 minutes, refused orders out, N = sides with a resting order. The definitions and both formulas agree with the search extract of the exchange's page (the page itself answers HTTP 202 here too).
- **N must include the resting takes:** 16 entries + at most 4 open lots = 20, so the threshold is 5 000 / 1.2^19 = **156**, not 325. Still ten times 15. 15 orders of a symbol reach it only from N = 33.
- **The 1 s life:** a quarter of all orders is cancelled within 5 s (1 792 of 7 299 | 817 of 3 314), and 2 957 | 1 359 symbol-windows have a cancel ratio of 1.0. Only the count protects us, not the ratio.
- **All symbols:** the near limit is not a ratio but 300 new orders in 10 s: 129 on 4 December, 43 %. It and N belong to the account, so the robot needs a sub-account of its own.
- **Missing: the heartbeat's weight.** `countdownCancelAll` costs 10 a contract. On all 561 trading contracts every 30 s it is 11 220 a minute against 2 400 allowed. On coins with a resting order only: 320.
- **The filters are known.** A public `exchangeInfo` of 28.12.2026 09:39 UTC lies on srv (`/tmp/tk1125-exinfo.json`). Limits 300 / 1 200 / 2 400; smallest order 5 $ on every contract of our lots; GTX on all; 200 orders a contract; price band 10 - 40 %, so an order 3 % away is allowed; no 500 $ lot over the largest market order. Today's `tickSize` differs from the engine's step in 31 | 23 % of the lots, finer in 21 | 9 %; some of it is the exchange's later changes. With today's tick 17 | 15 % of the lots would change sides of the list, so the robot must take the list from the 80 % rule, never from `tickSize`.

## 5. The $ of the page and the ladder

- **Line 1 promises more than the last season gave.** In 30 days: 575 $ in February - July, 322 in October - December, about 245 from 1 November on. The page must name the poorer one first. At news + 3 ms drawn by the second it is 3 189 | 933 $, so 6 ms is fair to about a tenth.
- **The unseen days belong in the five lines:** August - September, 4 ms, +1 340 $ in two months, 670 a month against 730 on the seen February - July by the same reader: nine tenths held. And the fall to plan with, 107 $ (21 %), stands today in a section nobody is sent to, under a headline of 7.8 %.
- "100 $, the most that can be lost" holds only on a sub-account with nothing else on it.
- News «3.3 | 3.7» is the wrong way round: February - July 3.7, autumn 3.3 (`feed-lateness.md`).
- **Order of the ladder: right.** Missing between (a) and (b): a drill of the order path. Before (c): a stop at the exchange, because a dead robot leaves lots without one.

## 6. Ready texts, word for word

Must:

**T1. `launch.md:6`, add at the end:** «In 30 days: 322 $ in October - December, the poorer and later range, 575 $ in February - July. The unseen August - September at 4 ms, no brake: +1 340 $. **Fall to plan with: 107 $ (21 %)**, not 7.8 %: one lot on a still coin can lose 57 - 64 $ at once.»

**T2. `launch.md:7` ->** «2. **At a fall over 8.6 % the orders go to 20 $ and the count goes on.** The brake's sum is kept on paper as if its quarter had been sent; back to the quarter when that fall is under 7 %; after 100 such small lots in all, off. A sound robot meets it in 7 | 5 % of half-years and loses about nothing by it; a robot with no edge costs 45 - 60 $ one time in twenty. The won share is a message, not a switch: as a switch it stops a sound robot in 66 % of half-years like October - December and saves no $ that the fall does not.»

**T3. `launch.md:8` ->** «3. A robot that gets half of the fast fills still earns (1 448 | 766 $ in 180 days against 3 439 | 1 955): it is repaired, not switched off. It is seen by the live count, 30 promised fast won lots, not by won %. The count is step (b), at 20 $ an order and up to 100 $ on a sub-account, and it goes on at every later size (§5 (b)).»

**T4. `launch.md:170`, the paragraph's first sentence ->** «**The line: a fall over 8.6 %, looked at after every closed piece, from the 20th lot, brake on. Action: 20 $ an order, count on; back to the quarter under 7 % on paper; after 100 small lots in all, off.** The won line 0.540 x lots - 13.6 is written to the log only.» After the table of calls add: «**The 4.9 % is of histories that mix both ranges. A season lived whole: 3.0 or 25.3 %, 9.8 % by days; over 180 days 7.4 | 66.3 %, the fall alone 6.8 | 5.0 %** (critic, `tk1125-critic-2026-12-29-launch-page.md` §1, with the $ of each action).» `:191` -> «- The fall line has a count for 180 days: 6.8 | 5.0 %.» `:230` (which line to live by) goes out: there is no choice left to ask.

**T5. `launch.md:201`, step (b):** size «**20 $ an order**, flat (at 15 $ the take is under 5 $ in 70 | 75 % of the list lots); **100 $ on a sub-account of its own, the most that can be lost**; stored 6 ms lots at 20 $: worst lot -1.47 $, mean 14 days +22 | +13 $»; goes on «**30 promised fast won lots, at least 19 of them filled.** Promised = the 6 ms replay of the same day's tape; filled = the robot has a fill of the same coin and side within 2 s. Of 100 sound robots 2 - 4 fail even with the hardest queue, of 100 with half fakes 4 pass. One to five weeks»; stops «under 19: no larger size until the cause is found». `:205` -> «- **If (b) stays under 19:** the size does not grow; what such a robot earns: 8.9 / 1.84 / 1 438 | 8.8 / 2.04 / 361 (`small-sticks.md`); the 3 - 5 % sticks stay off.» `:226`: «real orders of 20 $».

**T6. `launch.md:200`, step (a):** goes on «the first 100 sends, none unexplained (coin, side, ms, price; ours); the road by $ (`timed-order.md`) up to 7.5 ms»; stops «the road by $ over 7.5 ms: beyond 8 ms no $ were counted». After it a new row: «**(a2) the drill, one coin, 20 $:** a send and its cancel; a refused post-only; a partial fill; a long and a short at once; the robot killed with a lot open and started again; own lots = the exchange's position after each | cents | all six as written | any difference». In `:202` add to «goes on»: «the last 30 promised fast won lots at 19 or more; a far stop at the exchange for every open lot».

**T7. `timed-order.md`.** Trigger: «the robot's own moment at a smaller blow: the first 2 % bounce after a blow of 3 %, over ws-fapi; in a second with several coins one order on each». How many: «**135 orders on three separate days** (about 45 a day), about 0.75 $». Instead of «Read at the middle and at 9 of 10 ...»: «Read by $: each order's road, the news it heard plus its one way, held between 4 and 8 ms, and the mean of all; the middle and 9 of 10 beside it. 135 orders give it to 0.25 ms, 45 to 0.35.» The table's head «road at the middle» -> «road by $». The ladder's stop -> «a road by $ over 7.5 ms». `launch.md:228`: «the three days ..., about 0.75 $».

Nice:

**T8. `launch.md:80, 90, 91, 161`:** «Filters: public `exchangeInfo` of 28.12.2026 09:39 UTC: smallest order 5 $ on every contract of our lots, 200 orders a contract, price band 10 - 40 %. Today's `tickSize` differs from the engine's step in 31 | 23 % of the lots: round prices by `tickSize`, take the list from the 80 % rule only.» Keep the file outside `/tmp`.

**T9. `launch.md:93`, add:** «Only on contracts with a resting order: 16 x 10 x 2 = 320 weight a minute of 2 400; on every contract it would be 11 220.»

**T10. `launch.md:9` and `:131`:** «against 156 and more: N = 16 entries + 4 takes at most». Add: «The nearer limit is 300 new orders in 10 s, 129 at most so far. Both belong to the account: the robot has a sub-account of its own.»

**T11. `launch.md:14`, `timed-order.md`:** «3.7 | 3.3 ms».

## 7. Development

1. **The live count as the robot's daily check.** It compares the robot with the tape of the same days, so a poor season cannot fool it, which is what the won line could not do. Next: the same count for losing lots; if won ones are missed and lost ones filled, that is the queue seen directly.
2. **The third step of the brake** (20 $, count on) in the brake's own code and its 2025 row: same detector, no new sign.
3. **The jump of a still coin** is now the largest single risk, 57 - 64 $ against a line of 43. What works: these longs carry much of the $. Next variant: half size on still coins only, read by $ per $ of bad case.
4. **The stop armed by the filling print** (page, addition 2): count it at 6 ms; at 8 ms it gave +285 | +132 $.
5. The won line drawn on October - December (0.495 / 7.9 %) stays alive as a message with fewer false alarms: 4.3 | 8.5 %.

## Not checked

The half and quarter sizes are linear here (the whole path agrees within 2 $). The still-coin jump inside the 180-day histories: the worst stored lot is -19 $. The exchange's page itself, only its extract. Whether a slow order and slow news come in the same second. The brake's third step on unseen days. Whether a closing order under 5 $ passes in hedge mode. CI and the landing are the verifier's.

Looks: 8 worlds x 9 actions x 2 ranges, 2 horizons, 3 roads x 2 bars; seen days; no version chosen.
