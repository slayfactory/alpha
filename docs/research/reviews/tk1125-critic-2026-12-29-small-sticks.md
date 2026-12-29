# TK-1125 critic: H-633, the 3 - 5 % sticks beside version 4

Reviewed: `t3/tk1125-small-sticks` @ 833741257, `kb/task/TK-1125/small-sticks.md` with its tables, `looks/src/assembly/rows/sticks.rs`, `tools/p42/tk1125/small-sticks/`. Verdict: **FIX, 6 must and 4 nice**. The gain at 4 ms is real on these days and it is not made by the fill. It lives on the delay, and in October - December on a thin edge.

Owner: «ключевая задача — это убрать фиксированные 5%» · «меня интересует всегда просадка и риск ревард» · «ну да у нас очевидно считается не avg p99 а терминальный хвост» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии»

Every number: version 4 with a third off and the repaired stop charge, one 500 $ deposit a grid, mean of the four grids, February - July | 1 October - 18 December 2026 (seen days), LYNUSDT out. Row = largest fall % of 500 $ / risk-reward / $ (bad case % = one in twenty redraws of 3-day blocks is worse, the brake replayed in each). «Brake» = the launch form (`sitecount::brake::LAUNCH`): half from a 4 % fall until under 2 %, a quarter from 7 % until under 3.5 %. S = the 3 - 5 % sticks with the 20 ms order, SET = version 4 + S. No engine run: the stored lots, taken out with their pieces by the page's own reader.

**Gate.** My own replay, written apart from the page's: version 4 4 608 | 1 477 $, SET 8 172 | 2 040, SET-half 6 217 | 1 609, version 4 with the brake 4 366 | 1 381 (page 4 366 | 1 372). Equal to the dollar without the brake. In tables the two ranges stand as «February - July ; October - December» where a cell holds whole rows, and as «a / b» where it holds one number each.

Scope vs owner words: «убрать фиксированные 5%» -> not done by this row: 5 % stays for the order that lives 1 s, 3 % is a second fixed number beside it; «просадка и риск ревард» -> every row as fall / risk-reward / $ (bad case); «терминальный хвост» -> the bad case, the worst lot, the late orders; «ищем взлом» -> the row for 2025 and three levers are named in «Development».
Speed first: stored lots, one build of the reader, one Rust replay and one Rust tape tool (srv `/tmp/tk1125-crit6`, tmpfs), at most 3 threads; every count under 2 min, the dump of the lots 17 min a delay.
Drop basis: 4 conditions of S (blow under 5 % at the send, fill within 20 ms, list coin, no lot open on the coin and side), 1 checked as a detector (the blow, 3 - 4 against 4 - 5 %), 3 only label.
False positive: "SET is kept" is true for a line of 5 ms and less only. Risk-reward does not improve anywhere, and the bad case is not smaller: the row is more income on the same risk, not less risk.
False negative: "worse than version 4 at 6 ms" is said of October - December alone; on February - July SET stays ahead at every delay counted. "S of 4 - 5 % only" looks like the safer half and is not (§5).
Axes: "S adds at 4 ms" = true plus on both ranges, thin on the second. "S are lots of version 4's quality" = false plus. "S dies with the delay" = true minus on October - December, not seen on February - July. "The fill makes the $" = false minus: refuted at 4 ms for every fill the tape can show, open at 6 ms and for what only a live order shows (§2).
Looks: 5 rows (SET, half, a floor under the stop, blows 3 - 4, blows 4 - 5), each with and without the brake at 3 delays; 9 fills; 9 mixes of delays; 4 money plans; 3 cuts of the fast fills; 5 forms of the 2025 mark. All on seen days, the last three rows after seeing the page.

## Best working variant

**SET with the brake at 4 ms: 8.7 / 1.93 / 7 778 (8.8) | 8.0 / 2.01 / 1 865 (8.2).** Version 4 with the brake: 7.1 / 1.98 / 4 366 (7.4) | 7.1 / 2.16 / 1 381 (7.8). So +78 % | +35 % of $ for 1.4 | 0.4 points of bad case.

| $ per $ of bad case, with the brake | 4 ms | 6 ms | 8 ms | as in life |
|---|---|---|---|---|
| version 4 | 118 / 35.4 | 81 / 20.2 | 46 / 18.0 | 89 / 27.5 |
| **SET** | **178 / 45.7** | **127 / 19.1** | **72 / 10.6** | **134 / 33.4** |
| SET-half | 173 / 37.6 | 121 / 19.4 | 62 / 12.6 | 126 / 28.4 |

What decides is the delay of the whole road, news and order together: **October - December pays up to about 5.7 ms, February - July at every delay to 8 ms.**

## 1. Where the $ come from

**The wave is still flying, and that is not what earns.** The «bounce» of a small stick is one side of an empty book: at the send the last print stands 2 - 3 % off our price, and 4 ms later prints go through our price again.

| 4 ms, February - July / October - December | S | version 4 |
|---|---|---|
| prints past our price while the order was on its way, % of lots | 62 / 96 | 58 / 74 |
| R a lot with such prints | 0.64 / 0.44 | 0.65 / 0.63 |
| R a lot without them | 1.09 / 1.32 (14 lots) | 0.73 / 0.71 |
| last print before the arrival at our price or past it, % of lots | 13 / 37 | 13 / 26 |
| R a lot of those | 0.22 / 0.16 | 0.27 / 0.43 |
| fill in the first ms after the arrival: lots, R | 405, 0.56 / 307, 0.38 | 334, 0.47 / 195, 0.64 |

The engine already refuses the first of the four harder fills: no lot of either stream fills on a print of the arrival's own ms. $ left, % of the stored (the stream's own $; for SET its gain over version 4 under the same fill, and the share of paired draws):

| 4 ms | S | version 4 | SET over version 4, $ | draws |
|---|---|---|---|---|
| the next ms does not fill us either | 94 / 85 | 93 / 87 | +3 452 / +500 | 100 / 89 |
| a print two steps past our price | 100 / 99 | 97 / 97 | +3 545 / +554 | 100 / 88 |
| a print three steps past | 99 / 99 | 93 / 94 | +3 529 / +554 | 100 / 90 |
| 10 % of the prints past us | 85 / 83 | 84 / 82 | +2 967 / +440 | 95 / 84 |
| 1 000 $ ahead of us | 88 / 89 | 86 / 84 | +3 151 / +484 | 99 / 85 |
| 5 000 $ ahead of us | 66 / 70 | 60 / 67 | +2 394 / +400 | 100 / 83 |
| next ms out, two steps and 10 % at once | 79 / 65 | 76 / 68 | +2 882 / +350 | 99 / 75 |

- **S is as hard as version 4 under every fill.** The prints go 85 | 225 steps past our price at the middle, so a step or two changes nothing. $ past our price within the 20 ms: 55 | 89 times our size at the middle, under our size in 1 lot of 100.
- The size of S is capped by the takers of the second after the fill, though the order lives 20 ms. Capped by what passed in its own life S keeps 100 | 98 % of its $: no fault.
- If Binance refuses every order whose price was already passed (more than the vendor's book says), nothing is lost: SET 9.1 / 1.92 / 7 874 (10.0) | 6.5 / 2.06 / 1 753 (6.8).
- **At 6 ms in October - December the fill does matter.** S's $ fall to 69 % with the next ms out, 63 % at 10 % of the prints, 30 % behind 5 000 $; the gain over version 4 is +158 $ as stored, +74, +24, -38 and -78 under the harder fills. A slow line and a hard fill come together in life.

## 2. Fast fills: are the entries inside 4 ms fakes

Owner: «кажется что входы внутри этих 4мс это фейки» · «ну не утверждаю но прям серьезное подозрение»

**The doubt cannot be put aside from the tape, but nothing countable makes these entries fakes, and they are not the ones that flatter the result.** Fills inside 4 ms carry 69 | 87 % of S's $ and 60 | 68 % of version 4's, so the doubt is about both rows alike. A resting order at our price must be filled before the price can trade below it, and the prints go tens of steps through it; so the only open question is whether our order stood there in that ms. If the fast ones were a gift of the model they would be the best lots. The fastest (first ms) are the weakest on three streams of four and still above zero. The hardest queue I can count (5 000 $ ahead) takes away 14 - 19 % of the won lots of the first ms and 22 - 35 % of those of 2 - 4 ms, not half. If every fill of the first ms were a fake, both rows still earn and SET stays ahead in $, but per $ of bad case it is only level with version 4 in October - December (17.0 against 16.9). If half of the fast won lots were missing with every lost lot kept, both rows still earn, but S adds nothing in October - December. Only live orders decide between these, and version 4's own orders can do it.

| 4 ms, no brake; lots thrown out are not refilled | SET | version 4 |
|---|---|---|
| all | 10.7 / 1.90 / 8 172 (11.7) ; 10.2 / 1.99 / 2 040 (12.1) | 10.1 / 1.96 / 4 608 (10.8) ; 9.5 / 2.12 / 1 477 (11.0) |
| fills of the first ms out | 9.1 / 1.92 / 6 544 (9.6) ; 8.5 / 2.14 / 945 (11.1) | 9.9 / 1.96 / 3 675 (10.9) ; 5.6 / 2.13 / 701 (8.3) |
| fills to 4 ms out | 6.3 / 1.82 / 2 975 (9.2) ; 5.9 / 2.06 / 530 (8.1) | 8.1 / 1.84 / 1 831 (11.2) ; 4.3 / 2.05 / 474 (6.9) |
| fills to 4 ms, every second won lot missing | 13.4 / 1.92 / 4 519 (14.5) ; 14.4 / 2.03 / 774 (17.7) | 12.2 / 1.96 / 2 700 (13.1) ; 12.9 / 2.13 / 771 (13.9) |

The coordinator's quick count is confirmed (within 0.6 points of fall and 25 $; which won lot is «every second» differs).

| filled after the arrival, R a lot | 1 ms | 2 - 4 ms | 5 ms and later |
|---|---|---|---|
| S | 0.56 / 0.38 | 0.86 / 0.73 | 1.00 / 0.65 (33 lots) |
| version 4 | 0.53 / 0.68 | 0.89 / 0.73 | 0.63 / 0.58 |

| size kept in first-ms fills, won lots against lost lots, % | S | version 4 |
|---|---|---|
| the next ms does not fill us either | 85 : 95 / 86 : 94 | 84 : 97 / 84 : 96 |
| 5 000 $ ahead of us | 81 : 95 / 86 : 94 | 81 : 97 / 85 : 98 |

What could make a fast fill a fake:

| mechanism | who has counted it | left to a live order |
|---|---|---|
| a queue ahead at our price | §1: 1 000 and 5 000 $ ahead, 10 % of the prints | the real queue of that ms |
| our order comes after the burst | §1: the next ms out; §3: 6 and 8 ms | whether the road is longer **just in the burst**, when all send at once |
| the price already past us at the arrival | refused by the book in the engine; §1: refused by the last print too, nothing lost | the share of real refusals (-5022) |
| one order sweeps many levels | covered: a sweep is matched at one moment against the orders that stand there; prints of the arrival's own ms are never used, so its prints are later than us or not counted | - |
| only a part of our size is taken | §1: what passed in the order's own 20 ms, 100 / 98 % | - |
| the exchange holds or drops orders under load | nobody | all of it |

**The live count that settles it:** version 4 at the smallest size, the exchange's own ms of acceptance, refusal and fill against what the tape promises. 30 promised fast won lots are enough: about 25 come if the countable mechanisms are all there is, about 15 if half are fakes. At the seen pace that is 10 - 14 days (3.7 - 4.6 fast fills a day, 60 % won lots). The 2025 reading cannot answer it: it uses the same tape.

## 3. The delay

News as measured in `feed-lateness.md`, the order's own way assumed: 1.5 ms at the middle, one in ten over 3. Every second of sending draws its own delay; a second with orders on four coins and more is taken as late (16 ms). 60 draws, the delay served by the 4 / 6 / 8 ms lots.

| | version 4 | SET |
|---|---|---|
| as in life, no brake | 11.5 / 1.86 / 4 029 (13.3) ; 10.0 / 2.02 / 1 235 (12.4) | 11.0 / 1.81 / 6 914 (13.5) ; 10.6 / 1.93 / 1 609 (13.7) |
| **as in life, brake** | 7.7 / 1.90 / 3 723 (8.4) ; 7.2 / 2.08 / 1 140 (8.3) | **8.8 / 1.86 / 6 407 (9.5) ; 7.6 / 1.97 / 1 422 (8.5)** |
| the same, order's way 3 ms | 8.2 / 1.83 / 3 189 (9.2) ; 7.3 / 2.00 / 937 (8.5) | 9.0 / 1.80 / 5 294 (9.9) ; 7.7 / 1.93 / 1 057 (8.9) |
| the same as in life, but S sent 12 ms late still fills as at 8 ms | - | 8.8 / 1.86 / 6 529 (9.5) ; 8.1 / 1.98 / 1 357 (9.0) |

(First two rows and the third: an S order 12 ms late and more does not fill at all.)

**Where SET stops paying more than version 4** (every order at one delay, straight line between the counted ms):

| October - December | per $ of bad case | in $ |
|---|---|---|
| with the brake | **5.7 ms** | 6.5 ms |
| without | 5.4 ms | 7.7 ms |

February - July: not reached by 8 ms (72 against 46 $ per $ of bad case). As in life SET is still ahead: +52 % | +21 % of $ per $ of bad case, because half of the orders ride the 4 ms lots. With the order's way at 3 ms the autumn gain is +8 %: nothing. **So the order's own way must be about 1.5 ms at the middle, and that number is assumed, not measured.**

## 4. With the brake, and the money plan

| with the brake | 4 ms | 6 ms | 8 ms |
|---|---|---|---|
| version 4 | 7.1 / 1.98 / 4 366 (7.4) ; 7.1 / 2.16 / 1 381 (7.8) | 7.8 / 1.86 / 3 469 (8.5) ; 8.0 / 2.01 / 848 (8.4) | 9.7 / 1.74 / 2 369 (10.3) ; 6.2 / 1.84 / 699 (7.8) |
| **SET** | **8.7 / 1.93 / 7 778 (8.8) ; 8.0 / 2.01 / 1 865 (8.2)** | 9.3 / 1.84 / 6 074 (9.5) ; 8.2 / 1.92 / 876 (9.2) | 10.1 / 1.71 / 3 868 (10.7) ; 8.0 / 1.84 / 528 (10.0) |
| SET-half | 6.8 / 1.87 / 6 006 (6.9) ; 7.4 / 2.08 / 1 525 (8.1) | 7.3 / 1.78 / 4 785 (7.9) ; 7.4 / 1.99 / 824 (8.5) | 10.1 / 1.70 / 3 100 (10.0) ; 7.3 / 1.96 / 557 (8.8) |
| paired draws, SET over version 4, % | 100 / 93 | 100 / 22 | 97 / 5 |
| paired draws, SET-half over version 4, % | 100 / 65 | 100 / 13 | 100 / 3 |

- **At 8 ms in October - December the brake makes SET bearable, not good:** the bad case halves, 20.5 -> 10.0, and SET still earns less than version 4 (528 against 699 $) on a larger bad case.
- The brake suits SET better than version 4 at 4 ms: it takes 9 % of the autumn $ and a third of the bad case.

**The money plan** (all profit back in, an order at most 0.5 % of the book, 0.7 of the deposit's size, the brake; fall and bad case in % of the deposit's peak). My linear count: no extra charge for size, so version 4 stands above the size plan's own counter (4 693 | 1 571 $); read the difference, not the level.

| 0.7x with the brake | 4 ms | 6 ms | 8 ms |
|---|---|---|---|
| version 4 | 3.7 / 1.84 / 5 885 (4.9) ; 4.5 / 2.17 / 2 003 (4.9) | 4.9 / 1.73 / 4 634 (5.9) ; 4.8 / 2.00 / 1 029 (5.6) | 5.9 / 1.67 / 3 465 (7.4) ; 4.7 / 1.81 / 768 (6.1) |
| SET | 3.5 / 1.72 / 9 146 (6.4) ; 4.6 / 2.19 / 2 984 (5.0) | 4.5 / 1.63 / 7 201 (6.5) ; 6.0 / 1.88 / 1 166 (6.6) | 5.8 / 1.69 / 5 353 (7.0) ; 6.9 / 1.85 / 641 (7.5) |

At 1x with the brake, 4 ms: version 4 6 498 $ (5.8) | 2 731 (5.5), SET 9 689 (8.9) | 3 633 (5.6). February - July's larger bad case is one lot (§6).

## 5. Is it a find

**February - July is a first reading, as far as pages and scripts show**; the page says so with the right reserve, and my own search of `tools/p42/tk1125/` and of the pages found no February - July row under 5 % either. 3 % and 20 ms came from October - December, so 87.0 % there is a choice's own days and only the 99.6 % is a test.

**The count of bets alone gives nothing.** Version 4's own lots moved to other days, as many as S has, no brake, 60 plantings; share of paired draws at 10 / 50 / 90 % of plantings:

| planted edge | February - July | October - December |
|---|---|---|
| whole | 94 / 100 / 100 | 82 / 98 / 100 |
| 0.75 | 66 / 86 / 96 | 60 / 86 / 95 |
| half | 14 / 43 / 64 | 25 / 50 / 74 |
| none | 0 / 0 / 0 | 0 / 0 / 8 |
| S itself, moved to other days | 94 / 100 / 100 | 74 / 91 / 100 |

- More bets help only when each earns over about half of version 4's edge. **Per $ of size S earns 0.78 against 1.10 % | 0.46 against 1.06 %**: 71 % | 43 % of version 4. The page compares R a lot (0.81 against 0.68), which flatters S: its stop is 0.9 - 1.1 % against 1.25 % and more, its size 408 | 476 $ against 304 | 315.
- So October - December sits at the border: the 87 % come from S's lots falling on other minutes than version 4's, not from their quality.
- **Where version 4 follows, S loses.** S lots with a version 4 order on the coin and side within the next 60 s: 236 | 121 lots, -0.27 | -0.45 R, -204 | -257 $; the others 1 180 | 297 lots, 1.03 | 0.84 R. Known only afterwards: a label, but it says what S is: a bet that the stick stops short of 5 %.
- **Spread.** February - July: 95 of 106 coins above zero, the best one 7 % of S's $, every month above zero (176 - 1 294 $), 3 043 of 3 923 $ without the ten best days. October - December: 34 of 50 coins, QUSDT 24 % of the $, five coins 68 %; without the ten best days 400 of 831 $.
- SET without S on its ten best days: 92 % of the paired draws | **58 %**; without S's best coin 98 | 74 %. The autumn half rests on ten days of 71.
- **Blows of 3 - 4 against 4 - 5 %** (chosen after the look): with 3 - 4 % alone 8.4 / 1.92 / 6 745 (9.0), 100 % | 9.6 / 2.00 / 1 846 (12.3), 67 %; with 4 - 5 % alone 12.2 / 1.91 / 6 036 (12.2), 74 % | 13.3 / 2.09 / 1 671 (13.6), 46 %. Neither half is better on both ranges, so neither goes further alone.

## 6. The large lot

**No rule on the stop or on the book mends it; only the size in $ does.** The worst lot is PIEVERSEUSDT on 20 April 2026 at 05:00 UTC, size 406 $, -42.2 $ = -10.4 % of the size, one event on all four grids.

- Counted once, chosen on seen days: S sized as if its stop were never under 1.25 % (so no S lot is larger than version 4's largest). 10.7 / 1.88 / 7 353 (11.4) | 10.6 / 2.03 / 1 870 (12.0); with the brake 8.2 / 1.91 / 7 017 (8.3) | 7.4 / 2.06 / 1 736 (8.1). The worst lot goes from -42.2 to -40.0 $ only: its stop was 1.18 % already. It costs 10 % | 8 % of the $.
- The size cut by the book is in S already (this book was 150 k$ deep).
- The gap past the stop is no worse for a small stop: one lot in 100 loses 1.3 % | 0.7 % of its size beyond the stop, version 4 2.0 % | 1.6 %; one in 500 3.5 | 4.0 against 3.7 | 3.6. What is larger is the size: 57 | 85 % of S's lots are over version 4's largest, 385 $.
- So the price of the tail is the size. SET-half's worst lot is -21.1 | -16.7 $, version 4's own.
- The second worst S lots are -11.8 | -22.2 $: this is one jump, 8.4 % of the deposit, that the brake cannot see coming. **Say it before the launch, do not tune for it.**

## 7. What goes where

- **Launch: version 4 with the brake, without S.** S stands on two numbers nobody has measured: the order's own way (it must be about 1.5 ms) and the truth of the fast fills (87 % of its autumn $).
- **The robot's log: from the first day.** For every small stick the send that would have gone: the ms of the last print heard, the ms of the send, our price, the size, the exits by the tape. Nothing is sent. The delay and the fast fills are learnt from version 4's own live orders. S goes live when both hold: SET with the brake, replayed with the robot's own measured delays, has more $ per $ of bad case than version 4 on both seen ranges, and of 30 promised fast won lots of version 4 at least 22 were really filled.
- **The 2025 reading: yes, one row, SET at full size with the brake, beside G.** Not SET-half: on October - December its true gain is kept in 0 of 100 histories by the same mark. Not without the brake: the launch form is with it.

**Text for `clean-2025.md`, after G (branch `t3/tk1125-clean-2025-b`), before the Chronicle entry, which cannot be changed afterwards:**

> **H = G with the 3 - 5 % sticks** (H-633: set 2 and S in one 500 $ deposit, one lot a coin and side, S's order lives 20 ms, the launch brake on both; 4 ms). Keep: $ >= G's + 670, $ per $ of bad case >= 1.10 of G's, risk / reward >= 1.8. Drop: $ not above G's, or $ per $ of bad case below G's. Between: too few to say. Read last, only if A and G are kept; it changes no other mark. A keep puts S into the robot's log as a confirmed row, not into the robot; a drop leaves S a count in the log. The 6 ms row of H is printed without a mark.

The widths: 100 histories of 168 days in 3-day blocks from each range, the brake replayed; +670 is one half-width of the $ difference on February - July's lots, as the other marks have it (model).

| S's edge left | $ difference to G, 5 / 50 / 95 % | $ per $ of bad case, x G | keep | drop |
|---|---|---|---|---|
| whole | +2 570, +3 185, +3 850 / +451, +907, +1 386 | 1.53 / 1.25 | 95 / 79 | 0 / 1 |
| half | +506, +1 139, +1 726 / -521, -69, +388 | 1.01 / 0.84 | 0 / 0 | 50 / 96 |
| none | -1 628, -1 018, -478 / -1 621, -1 133, -667 | 0.49 / 0.34 | 0 / 0 | 100 / 100 |

- **The reading can bear this trial.** S's lots are other lots; H is read last and moves nothing before it; with half its edge it is never kept.
- The price: S's cell needs its own engine cells (`be=3`, 4 and 6 ms) and its own refused list. It asked 6 033 coin-hours of books on February - July against version 4's 2 549, so about 1.5 - 2 h more on the ~2.8 h pass (model) and a new dry run of the pinned script. If the owner's word comes first, the reading goes without H; H is not worth a second opening of those days.
- The 2025 tape cannot say whether fast fills are real. A keep of H is a keep of the model's S.

## Development

1. **The road first.** The order's own way measured from the machine that will trade is worth more than any rule here: from 6 to 4 ms version 4 with the brake gains 897 | 533 $ and SET 1 704 | 989 $ (measured on the stored lots).
2. **The price that passed us while we flew.** Lots whose last print before the arrival is at our price or past it earn 0.22 | 0.16 R in S and 0.27 | 0.43 R in version 4. Without them version 4 is 10.6 / 2.01 / 4 397 (9.9) | **4.9 / 2.19 / 1 219 (6.6)**, SET 9.1 / 1.92 / 7 874 (10.0) | 6.5 / 2.06 / 1 753 (6.8). Found after the look, one cut, seen days. It is not known at the send: the speed of the last 10 ms names 0 of S's 1 836 lots. It is known one news later, 3 - 4 ms after the arrival: does a cancel, or an exit at the entry price, still catch part of it?
3. **S loses where version 4 follows** (-0.27 | -0.45 R). An S lot still open when the stick reaches 5 % could hand its place to version 4 instead of keeping it out (it pushes out lots worth 358 | 267 $).

## Texts for the page (`kb/task/TK-1125/small-sticks.md`)

Must:
1. :48 and :64, «only on a line of 4 ms or less» and «kept». -> "Kept at 4 ms on seen days. With the launch brake 8.7 / 1.93 / 7 778 (8.8) | 8.0 / 2.01 / 1 865 (8.2). October - December pays more than version 4 per $ of bad case up to about 5.7 ms with the brake and 5.4 ms without; February - July at every delay to 8 ms."
2. After :62, new rows with the brake at 4 / 6 / 8 ms and as in life: the tables of §3 and §4 of this record.
3. :76, "same quality". -> "No: per $ of size S earns 0.78 against 1.10 % on February - July and 0.46 against 1.06 % on October - December. R a lot (0.81 / 0.47) flatters S, whose stop is smaller and size larger. Lots with half of version 4's edge would add nothing, so October - December is at the border."
4. :79, the worst lot. -> "PIEVERSEUSDT, 20 April 2026, 05:00 UTC (not February): size 406 $, stop 1.18 %, -42.2 $ on all four grids. A floor of 1.25 % under the stop leaves -40.0 $ and costs 10 | 8 % of the $; only a smaller size mends it."
5. :102, «Not checked: the queue at our price». -> "Checked by the critic: 65 - 100 % of S's $ stay at 4 ms under seven harder fills, version 4 60 - 100 %. At 6 ms in October - December S's gain over version 4 goes from +158 to between +161 and -78 $. Not checked and not checkable on the tape: whether our order really stood there in the first ms." With the rows of §2 for the owner's doubt, version 4 beside SET.
6. :83, "Next step". -> "Not in the launch. S is written to the robot's log, unsent; version 4's live orders measure the order's way and the fast fills. One row (H) goes to the 2025 reading. «S of 4 - 5 % only» is counted and goes no further: 74 | 46 % of the paired draws."

Nice:
7. :70, "scaled to version 4's $ the largest fall would be 6.0 | 7.4 %": add that on the bad case the same arithmetic gives 6.6 against 10.9 and 8.7 against 11.1.
8. :71, add: "without S's ten best days the paired share is 92 | 58 %; five coins of 50 carry 68 % of S's October - December $".
9. :64, beside 99.6 / 87.0: "October - December chose 3 % and 20 ms, so only February - July is a test".
10. :77, add: "3 % is a second fixed number; the 5 % is not gone".

Not checked by me: the engine itself, the vendor's books, the refused list of the S cells, sizes beyond a linear count, August - September (not opened for this row).
