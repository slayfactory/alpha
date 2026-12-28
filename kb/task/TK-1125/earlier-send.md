# TK-1125 H-623: send earlier to win milliseconds (plan and reading rule, pushed before any $)

Owner: «поэкспериментируй с вот этими 2 процентами. попробуй поменять размер от 1 с небольшим шагом» · «у нас же задержка 4мс расширенная и можно подумать над снижением до 2 мс если это чето даст» · «сделать так, чтобы палки брались либо целиком, либо не брались, ну то есть, либо не входили с лимитками там, где палка ещё летит» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии» · «меня интересует всегда просадка и риск ревард».

**Thesis.** From 4 to 8 ms most of the lost money is orders that fill at 4 ms and never at 8 (H-621 critic, section 3): the price touches the extreme in the first ms after the arrival. An order sent on a smaller bounce is there earlier. A stick that still flies crosses it at the arrival and the post-only rule throws that order out for nothing. The old bounce table (`bounce-grid.md`) was made with the print rule and at the extreme, so it cannot say this.

**Cells** (one limit 0.05 % short of the extreme): bounce 0.5, 0.75, 1, 1.5, 2 % at flight 4 and 8 ms; bounce 2 % also at 2, 3, 6 ms; bounce 1 % also at 6 ms. The flight is also the latency of the MACD exit, as in H-621. Everything else is version 4 with a third at +2.5 % (order life 1 s, size by the book, the still-4-hours long, the limit at the stop 100 ms), on version 1's coin list. A refused send is sent again by the H-621 rule (refused only if the book or a later taker shows it crossed).

**A stick that goes on.** The engine does not move a resting limit: it is short of the extreme, so any print that makes a new extreme fills it. A send in flight cannot be taken back; refused at the arrival, the next one goes to the latest extreme at the next bounce of the cell's size. The order is taken away only when its life ends.

**Ranges.** 1 February - 31 July and 1 October - 18 December 2026, four grids, one 500 $ deposit, fee 0.014 / 0.035 %. August - September and later days are not opened. Seen days: whatever is picked here is picked on them.

**Gate.** Bounce 2 % at 4 and 8 ms equals H-621's lots exactly, both ranges, four grids.

**Reading rule.** A bounce is better than 2 % if (a) at 8 ms it raises the $ and does not raise the largest fall, on BOTH ranges, and (b) at 4 ms its $ are not below 2 % by more than the noise band (95 %, 3-day blocks) on either range. Read order: largest fall (% of 500 $) and risk / reward first, then $; all / long / short; version 4 at 2 % beside every row. Nine bounce-and-delay rows against the base are looked at; no other cut.

**Beside the table.** (a) The delay curve at bounce 2 % and at the best bounce, 2, 3, 4, 6, 8 ms: $ and largest fall per ms (for a best bounce other than 1 % the 2, 3, 6 ms points are not measured: the cells above are all there are). (b) Stick by stick against 2 %: won back at 8 ms, flying at the arrival and what the refusal did, worse lots. (c) Sends a stick and a second; the exchange's order limits are not a subject now.

## Result (engine pass 2, reader dc5ced1f0; one 500 $ deposit, four grids, version 4 with a third)

**Gates.** Bounce 2 % at 4 and 8 ms equals H-621's near-limit lots (cells 9101 / 9108) exactly: engine 16 of 16, after the exit news 16 of 16. Its $ and falls equal H-621's tables (4 ms 4 404 / 10.3 % and 1 377 / 9.7 %; 8 ms 2 645 / 18.1 % and 764 / 10.4 %).

**By the reading rule no smaller bounce beats 2 %.** At 8 ms each one either raises the largest fall or lowers the October - December $; every $ difference at 8 ms is inside the noise band. At 4 ms 0.75 and 1 % give February - July +511 and +430 $ (above the noise band) with October - December -100 and -43 $ (inside it).

$ / largest fall (% of 500 $) / risk-reward; both sides:

| bounce, % | flight, ms | February - July | October - December | $ against 2 % [95 %] (Feb - Jul; Oct - Dec) |
|---|---|---|---|---|
| 0.5 | 4 | 4 952 / 12.3 / 1.74 | 1 302 / 13.2 / 1.63 | +548 [-60, 1 166]; -75 [-399, 205] |
| 0.75 | 4 | 4 915 / 10.5 / 1.73 | 1 278 / 12.2 / 1.71 | +511 [26, 989]; -100 [-372, 135] |
| 1 | 4 | 4 833 / 10.0 / 1.71 | 1 335 / 11.2 / 1.72 | +430 [18, 829]; -43 [-287, 170] |
| 1.5 | 4 | 4 606 / 9.2 / 1.76 | 1 459 / 11.2 / 1.83 | +203 [-78, 495]; +82 [-49, 211] |
| **2** | 4 | **4 404 / 10.3 / 1.78** | **1 377 / 9.7 / 1.87** | - |
| 0.5 | 8 | 2 926 / 16.1 / 1.54 | 712 / 13.4 / 1.57 | +281 [-237, 809]; -53 [-333, 191] |
| 0.75 | 8 | 2 867 / 21.3 / 1.55 | 680 / 13.2 / 1.62 | +222 [-226, 654]; -84 [-344, 150] |
| 1 | 8 | 2 892 / 18.0 / 1.52 | 735 / 12.4 / 1.63 | +248 [-140, 646]; -30 [-257, 172] |
| 1.5 | 8 | 2 743 / 18.3 / 1.55 | 815 / 12.4 / 1.72 | +99 [-181, 383]; +51 [-47, 139] |
| **2** | 8 | **2 645 / 18.1 / 1.53** | **764 / 10.4 / 1.73** | - |

Long / short ($ / fall %):

| bounce, flight | Feb - Jul long; short | Oct - Dec long; short |
|---|---|---|
| 0.5, 4 ms | 3 385 / 9.7; 1 566 / 17.6 | 800 / 9.2; 502 / 14.2 |
| 1, 4 ms | 3 338 / 11.9; 1 496 / 17.3 | 796 / 8.3; 539 / 11.1 |
| 1.5, 4 ms | 3 090 / 9.4; 1 516 / 15.2 | 869 / 6.7; 590 / 9.4 |
| 2, 4 ms | 2 930 / 9.9; 1 474 / 9.8 | 818 / 9.2; 559 / 8.4 |
| 0.5, 8 ms | 1 939 / 12.3; 987 / 15.7 | 554 / 8.8; 157 / 19.5 |
| 1, 8 ms | 1 924 / 12.3; 968 / 15.2 | 564 / 7.8; 171 / 16.5 |
| 1.5, 8 ms | 1 733 / 13.4; 1 010 / 19.0 | 614 / 7.6; 201 / 13.7 |
| 2, 8 ms | 1 638 / 13.1; 1 006 / 11.5 | 547 / 10.1; 218 / 13.3 |

**(a) Delay curve** ($ / fall %):

| flight, ms | 2 | 3 | 4 | 6 | 8 |
|---|---|---|---|---|---|
| bounce 2, Feb - Jul | 5 603 / 9.7 | 4 958 / 8.1 | 4 404 / 10.3 | 3 616 / 14.0 | 2 645 / 18.1 |
| bounce 2, Oct - Dec | 2 007 / 6.4 | 1 617 / 7.3 | 1 377 / 9.7 | 911 / 13.6 | 764 / 10.4 |
| bounce 1, Feb - Jul | - | - | 4 833 / 10.0 | 4 017 / 13.7 | 2 892 / 18.0 |
| bounce 1, Oct - Dec | - | - | 1 335 / 11.2 | 935 / 14.6 | 735 / 12.4 |

From 4 to 2 ms at bounce 2 %: +1 199 $ and +630 $ (600 and 315 $ a ms), more than any bounce gave at 4 ms.

**(b) Stick by stick against 2 % at 8 ms** (sticks a grid; $):

| bounce | range | won back (lot here only) | worse price on a shared stick | flying at the arrival: sticks, $ here | refused at least once: sticks, $ here |
|---|---|---|---|---|---|
| 0.5 | Feb - Jul | 788, +1 346 | 276, -1 054 | 365, 42 | 243, 95 |
| 1 | Feb - Jul | 536, +1 098 | 215, -848 | 310, 145 | 150, -11 |
| 1.5 | Feb - Jul | 275, +588 | 143, -455 | 258, 116 | 105, 8 |
| 0.5 | Oct - Dec | 215, +307 | 80, -349 | 107, -48 | 117, -2 |
| 1 | Oct - Dec | 145, +295 | 60, -327 | 94, -16 | 93, 10 |
| 1.5 | Oct - Dec | 72, +219 | 40, -171 | 93, -28 | 78, 7 |

The smaller bounce takes lots that 2 % does not have at 8 ms, and it stands at a worse price on sticks both take: that takes back about three quarters of the gain in February - July (and at 1.5 % in October - December) and more than all of it at 0.5 - 1 % in October - December. «Won back» also holds sticks where no 2 % bounce came (sticks sent 7 929 against 7 302 at 0.5 %, February - July); the two are not split, so the thesis' share of orders that fill at 4 ms and never at 8 is not measured by this table. What a refusal saved against a filled order is not computed here. All classes, 4 ms included: `earlier-send/stick.tsv`.

**(c) Sends** (February - July / October - December, 8 ms; 4 ms is lower): sends a stick 1.031 / 1.033 at 0.5 %, 1.019 / 1.026 at 1 %, 1.012 / 1.017 at 2 %; sticks sent 7 929 / 3 600 at 0.5 % against 7 302 / 3 316 at 2 %; the most sends for one stick 3; the most in one second 9 / 35. `earlier-send/sends.tsv`.

**How an order is taken away.** As in «A stick that goes on» above: the engine does not move a resting limit; a new extreme fills it (it is short of the extreme). It leaves only by a fill, a post-only refusal at the arrival, or the end of its 1 s life; after a refusal the next send goes to the latest extreme at the next bounce of the cell's size.

**Limits.** Seen days; nine rows were looked at against the base. The crossed lists were judged in two passes (second pass: 9 and 40 new sends against 293 and 571). The lots are on srv `/tmp/tk1125-es` (tmpfs, `/data` is full): a reboot loses them. All rows with long / short, trades, win rate, worst trade and months: `earlier-send/rows.tsv`.
