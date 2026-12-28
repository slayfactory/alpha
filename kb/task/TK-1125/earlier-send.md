# TK-1125 H-623: send earlier to win milliseconds (plan and reading rule, pushed before any $)

**Read before the repair of the stop's charge: version 4's $ here are too low, its fall and risk / reward slightly too bad; see `post-only.md`.**

Owner: «поэкспериментируй с вот этими 2 процентами. попробуй поменять размер от 1 с небольшим шагом» · «у нас же задержка 4мс расширенная и можно подумать над снижением до 2 мс если это чето даст» · «сделать так, чтобы палки брались либо целиком, либо не брались, ну то есть, либо не входили с лимитками там, где палка ещё летит» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии» · «меня интересует всегда просадка и риск ревард».

**Thesis.** From 4 to 8 ms most of the lost money is orders that fill at 4 ms and never at 8 (H-621 critic, section 3): the price touches the extreme in the first ms after the arrival. An order sent on a smaller bounce is there earlier. A stick that still flies crosses it at the arrival and the post-only rule throws that order out for nothing. The old bounce table (`bounce-grid.md`) was made with the print rule and at the extreme, so it cannot say this.

**Cells** (one limit 0.05 % short of the extreme): bounce 0.5, 0.75, 1, 1.5, 2 % at flight 4 and 8 ms; bounce 2 % also at 2, 3, 6 ms; bounce 1 % also at 6 ms. The flight is also the latency of the MACD exit, as in H-621. Everything else is version 4 with a third at +2.5 % (order life: 1 s for the list coins' lots, a sieve after the engine, `spec-v9.md` 12.3; the still coins' longs live by MACD, 12.1, and 15 - 51 of their trades a grid fill later than 1 s, up to 27 s; size by the book, the still-4-hours long, the limit at the stop 100 ms), on version 1's coin list. A refused send is sent again by the H-621 rule (refused only if the book or a later taker shows it crossed).

**A stick that goes on.** The engine does not move a resting limit: it is short of the extreme, so any print that makes a new extreme fills it. A send in flight cannot be taken back; refused at the arrival, the next one goes to the latest extreme when the news of the refusal comes, if some ms since that extreme has already ended the cell's bounce away (over half of the resends at 1 %), else at the next such ms (`spec-v9.md` 6.5). The order is taken away only when its life ends.

**Ranges.** 1 February - 31 July and 1 October - 18 December 2026, four grids, one 500 $ deposit, fee 0.014 / 0.035 %. August - September and later days are not opened. Seen days: whatever is picked here is picked on them.

**Gate.** Bounce 2 % at 4 and 8 ms equals H-621's lots exactly, both ranges, four grids.

**Reading rule.** A bounce is better than 2 % if (a) at 8 ms it raises the $ and does not raise the largest fall, on BOTH ranges, and (b) at 4 ms its $ are not below 2 % by more than the noise band (95 %, 3-day blocks) on either range. Read order: largest fall (% of 500 $) and risk / reward first, then $; all / long / short; version 4 at 2 % beside every row. Nine bounce-and-delay rows against the base are looked at; no other cut.

**Beside the table.** (a) The delay curve at bounce 2 % and at the best bounce, 2, 3, 4, 6, 8 ms: $ and largest fall per ms (for a best bounce other than 1 % the 2, 3, 6 ms points are not measured: the cells above are all there are). (b) Stick by stick against 2 %: won back at 8 ms, flying at the arrival and what the refusal did, worse lots. (c) Sends a stick and a second; the exchange's order limits are not a subject now.

## Result (engine pass 2, reader dc5ced1f0; one 500 $ deposit, four grids, version 4 with a third)

**The best working variant: on longs, two half orders, half on a 1 % bounce and half on 2 %.** It pays by a lower fall, not by more $ (at equal sizes +192, -12, +150, +11 $). The smaller bounce is another trade: its order already rests at an earlier extreme and needs no race, and it pays for that by standing too early on the good sticks, so it helps beside 2 % and not instead of it. The pair wins in the fall and in $ at an equal bad case, not in risk / reward. The table is **the critic's count from two stored books, found after the look, not run by the engine** (`docs/research/reviews/tk1125-critic-2026-12-28-earlier-send.md`; about 40 looks: weights, bounces, sides). Longs on their own deposit, $ / largest fall (% of 500 $) / risk-reward per order; **bad case** = the largest fall that one in twenty of 4 000 redraws of whole 3-day blocks exceeds:

| longs only | 2 % whole | half 1 % + half 2 % | redrawn fall lower in | $ at the same bad case |
|---|---|---|---|---|
| Feb - Jul, 4 ms | 2 915 / 9.9 / 1.76, bad case 11.2 | **3 107 / 8.0 / 1.70, bad case 9.2** | 73 % | +863 [618; 1 118] |
| Oct - Dec, 4 ms | 815 / 9.2 / 1.92, bad case 11.6 | **802 / 7.2 / 1.81, bad case 9.7** | 91 % | +149 [66; 234] |
| Feb - Jul, 8 ms | 1 625 / 13.1 / 1.53, bad case 18.0 | **1 775 / 11.9 / 1.51, bad case 15.5** | 77 % | +435 [242; 620] |
| Oct - Dec, 8 ms | 543 / 10.1 / 1.81, bad case 14.3 | **554 / 6.5 / 1.70, bad case 11.5** | 80 % | +149 [55; 244] |

The bands take the two bad cases as known, so they are too narrow; risk / reward per order is below the 2 % order's in all four rows (the verifier's count; the 1.89 / 1.95 / 1.64 / 1.75 printed before came from mixing whole and half lots); the $ gain at 4 ms, February - July, is 54 % its ten best sticks. It is not mere halving: 2 % halved on the same sticks gives $ per bad case x1.09, 0.82, 1.13, 0.82 against x1.30, 1.18, 1.27, 1.27 (rows in the table's order).

**The caveat that changes the decision:** in one deposit with the shorts at 2 % little is left, $ per bad case x1.07, 0.98, 1.11, 1.00 (rows in the table's order).

**The base: version 4 at 2 %**, both sides, one deposit, 4 ms: 4 404 / 10.3 / 1.78 (February - July), 1 377 / 9.7 / 1.87 (October - December).

### One bounce in place of 2 %

**Gates.** Bounce 2 % at 4 and 8 ms equals H-621's near-limit lots (cells 9101 / 9108) exactly: engine 16 of 16, after the exit news 16 of 16. Its $ and falls equal H-621's tables (4 ms 4 404 / 10.3 % and 1 377 / 9.7 %; 8 ms 2 645 / 18.1 % and 764 / 10.4 %).

**By the reading rule no smaller bounce beats 2 %.** The rule could hardly pass any bounce: over redrawn 3-day blocks part (a) holds on both ranges in 1 - 2 of 100 for 0.5 - 1 % and in 8 of 100 for 1.5 %. At the bad case of 2 % (one in twenty of the redrawn falls) 1 % makes -515 and -186 $ at 4 ms, +183 and -163 $ at 8 ms. At 8 ms each one either raises the largest fall or lowers the October - December $; every $ difference at 8 ms is inside the noise band. At 4 ms 0.75 and 1 % give February - July +511 and +430 $ (above the noise band), paid by a larger bad case: at 1 % 13.5 against 11.1 %, with October - December -100 and -43 $ (inside it).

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

At the bad case of 2 % on a deposit of its own: shorts at 1 % -521 / -199 / -380 / -82 $ (4 ms, 8 ms; February - July, October - December in each); longs at 1.5 % +195 / +131 / +98 / +16 $, every band holding zero; in one deposit with shorts at 2 % -292 / +205 / -28 / -1 $.

**(a) Delay curve** ($ / fall %):

| flight, ms | 2 | 3 | 4 | 6 | 8 |
|---|---|---|---|---|---|
| bounce 2, Feb - Jul | 5 603 / 9.7 | 4 958 / 8.1 | 4 404 / 10.3 | 3 616 / 14.0 | 2 645 / 18.1 |
| bounce 2, Oct - Dec | 2 007 / 6.4 | 1 617 / 7.3 | 1 377 / 9.7 | 911 / 13.6 | 764 / 10.4 |
| bounce 1, Feb - Jul | - | - | 4 833 / 10.0 | 4 017 / 13.7 | 2 892 / 18.0 |
| bounce 1, Oct - Dec | - | - | 1 335 / 11.2 | 935 / 14.6 | 735 / 12.4 |

From 4 to 2 ms at bounce 2 %: +1 199 $ and +630 $ (600 and 315 $ a ms), more than any bounce gave at 4 ms. Of it 711 and 464 $ are orders that never fill at 4 ms, 277 and 117 $ the same price filled later, 208 and 13 $ the later exit. Without fills in the first ms after the arrival 2 ms adds 553 and 133 $. 2 ms is not in reach of the feed as measured: the last print of the send's ms is heard after 3.7 and 3.3 ms at the median (`feed-lateness.md`).

**(b) Stick by stick against 2 % at 8 ms** (sticks a grid; $):

| bounce | range | won back (lot here only) | worse price on a shared stick | flying at the arrival: sticks, $ here | refused at least once: sticks, $ here |
|---|---|---|---|---|---|
| 0.5 | Feb - Jul | 788, +1 346 | 276, -1 054 | 365, 42 | 243, 95 |
| 1 | Feb - Jul | 536, +1 098 | 215, -848 | 310, 145 | 150, -11 |
| 1.5 | Feb - Jul | 275, +588 | 143, -455 | 258, 116 | 105, 8 |
| 0.5 | Oct - Dec | 215, +307 | 80, -349 | 107, -48 | 117, -2 |
| 1 | Oct - Dec | 145, +295 | 60, -327 | 94, -16 | 93, 10 |
| 1.5 | Oct - Dec | 72, +219 | 40, -171 | 93, -28 | 78, 7 |

The smaller bounce takes lots that 2 % does not have at 8 ms, and it stands at a worse price on sticks both take: that takes back about three quarters of the gain in February - July (and at 1.5 % in October - December) and more than all of it at 0.5 - 1 % in October - December. «Won back» at 1 %, 8 ms split: 59 and 32 lots where a 2 % bounce never came (+18 and -7 $); 16 and 5 lots that the flight took from 2 % (+72 and +32 $), about 5 % of the 1 377 and 513 $ the flight takes; 396 and 84 lots filled at an earlier extreme where 2 % sent and never filled (+1 049 and +263 $). The thesis does not hold: 69 - 78 % of sends at the same extreme leave in the same ms at any bounce. What a refusal saved at 2 %, 4 ms: +8 and +38 $ (`post-only.md`, first pass against final); at 8 ms not computed. All classes, 4 ms included: `earlier-send/stick.tsv`.

Filled in the last quarter / last third of the stick (60 s): 2 % at 4 ms 53 / 63 and 44 / 57 % of the lots, 1 % 50 / 61 and 42 / 55 %; at 2 ms 55 / 65 and 47 / 59 %. The lots with over a quarter to go hold about 90 % of the minuses.

**(c) Sends** (February - July / October - December, 8 ms; 4 ms is lower): sends a stick 1.031 / 1.033 at 0.5 %, 1.019 / 1.026 at 1 %, 1.012 / 1.017 at 2 %; sticks sent 7 929 / 3 600 at 0.5 % against 7 302 / 3 316 at 2 %; the most sends for one stick 3; the most in one second 9 / 35. `earlier-send/sends.tsv`.

**How an order is taken away.** As in «A stick that goes on» above: the engine does not move a resting limit; a new extreme fills it (it is short of the extreme). It leaves only by a fill, a post-only refusal at the arrival, or the end of its life (1 s for the list coins' lots; by MACD for the still coins' longs, up to 27 s); after a refusal the next send leaves as in «A stick that goes on»: over half of the resends at 1 % when the news of the refusal comes.

**Limits.** Seen days; nine rows were looked at against the base. The crossed lists were judged in two passes (second pass: 9 and 40 new sends against 293 and 571). The last pass ran without them, so 51 (February - July) and 14 (October - December) crossed sends stay unlisted, the 2 % gate cells' included; without the lots of the 40 and 9 every row rises by 0 - 30 $, the falls stay (the other 11 and 5 are not counted). The lots are on srv `/tmp/tk1125-es` (tmpfs, `/data` is full, 2.0 GB, not copied): a reboot loses them. To make them again: `tools/p42/tk1125/earlier-send/engine.sh <bin>`, then `reader.sh 2 gate news walk tables` (both as systemd units; reader binary of dc5ced1f0 in `/tmp/tk1125-es/bin`). `<bin>` = `alpha-wickentry` and `alpha-look` of the engine with the H-621 guard (H-621 @ dc98a94cd, on master since b4a5cee6b); the lots above were made by the H-621 build of 27.12 before the guard, so a remake is checked by the gates, not assumed equal. Pass 1 is a first pass (`--crossed-first-pass`): H-621's lists were judged at 4 and 8 ms, the cells also fly 2, 3, 6. Dry start of pass 1, one coin-day (AGTUSDT, 1 October, the list's header cut to that day, a post-guard build of the H-632 branch): without the flag exit 1, with it exit 0 in 15 s, 43 lines of fills; the whole chain was not run again. Both scripts need the book store `/dev/shm/tk1125-assembly/<range>/store`. Wall on srv: engine chain about 3 h 45 min, reader about 2 h 10 min (exit news 2, book warm 14, gaps 8, walk 38, tables 64 min). They need the H-621 outputs and lists in `/tmp/tk1125-po` (also tmpfs: after a reboot H-621 is run first). The critic's long pair is counted by its own scripts in srv `/tmp/tk1125-crit4` (tmpfs too). All rows with long / short, trades, win rate, worst trade and months: `earlier-send/rows.tsv`.
