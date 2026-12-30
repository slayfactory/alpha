# TK-1125 H-641: add to a stick lot that already pays (row 3 of `double.md`)

Owner: «выясни как удвоить прибыль без просадки или с малой просадкой» · «или приблизиться к удвоению» · «соответствующий риску профит должен быть тогжа» · «таймер мне совсем не нравится» · «запрещено пользоваться пересидкой как взломом системы».

**Thesis.** A lot that is ahead and whose MACD colour still holds has more of the return before it, so a part added there, with the stop of the whole moved, risks only what is won; false if from that point the price's way to the colour's end does not pay the added part's fees and spread.

## Result

**The add pays (+328 | +225 $) but brings more fall than a larger first order for the same $: behind it by 1 091 $ on February - July; on October - December by 177 $, not decided. Nothing comes near twice.** $ are February - July | 1 October - 18 December 2026, 4 ms, brake on. Version 4: 4 362 | 1 366 $ (reproduced to the dollar). Twice = 8 720 | 2 730, near = 7 415 | 2 320.

| row | $ | largest fall % | bad case % | risk-reward | larger version 4 at no larger bad case, filled by the tape and walked (`double-gas.md`), $ |
|---|---|---|---|---|---|
| version 4 | 4 362 \| 1 366 | 7.11 \| 7.14 | 7.35 \| 7.53 | 1.98 \| 2.15 | - |
| **most $:** post-only at +0.5 stop, half, **stop left** (item 6) | 4 299 \| 1 492 | 9.15 \| 7.36 | 10.30 \| 8.43 | 1.76 \| 2.04 | 5 390 \| 1 669 |
| the same, whole (item 6) | 4 095 \| 1 562 | 10.15 \| 8.20 | 12.39 \| 9.02 | 1.63 \| 1.99 | 5 390 \| 1 687 |
| half, stop of the whole at risk (item 3) | 3 682 \| 1 049 | 8.35 \| 7.70 | 9.47 \| 8.53 | 1.96 \| 2.05 | 5 390 \| 1 687 |
| half, stop at entry (item 3, chosen by the written rule) | 3 287 \| 673 | 7.61 \| 9.33 | 8.14 \| 10.28 | 2.64 \| 2.60 | 4 975 \| 1 825 |

Share of redraws a row beats the larger order filled in full, 1 000 $ held, in the order of the rows: 0 | 8, 0 | 5, 0 | 0, 0 | 0 %.

**Why.**
1. The added part is paid: +328 | +225 $ (half, stop left); the same add at a random moment of the lot loses -607 | -161 $. The point is real.
   1a. In 84 | 77 % of the lots that get there the point is reached within 10 ms of the fill: it is the bounce itself, so the add buys it half a stop dearer; the 32 | 24 % not filled are the lots that run.
2. It brings risk with it: the falls deepen, the brake cuts later lots (-395 | -105 $), and the bad case rises to where a plain larger order earns more.
3. Moving the stop to hide that risk costs more than it saves: the same lots' first parts lose -374 | -304 $ (won 62.3 → 55.4 % | 58.3 → 50.2 %).

**The one caveat that changes the decision.** On October - December the stop-left add makes +126 (half) | +196 $ (whole) over version 4, but a larger first order at the same bad case makes more; on February - July it does not even reach version 4.

**The mirror.** Chosen on October - December: half, post-only, stop at risk, third kept, 1 068 $; on February - July 3 593 $, under version 4.

**Try next.** The same $ in the first order of the longs, filled as in `double-gas.md`: version 4 makes 3.22 | 3.48 $ a long lot and 2.51 | 2.30 $ a short one. The filled adds do not decide the side: longs 0.33 | 1.02 $ each, shorts 0.45 | 0.60 $.

## The rule and the cells (written before any $ of a row)

**Lots.** Version 4 with a third at +2.5 %, its stored 4 ms lots, four grids, 500 $; 1 February - 31 July and 1 October - 18 December 2026, seen days. No engine pass.

**The point.** The first moment the price is +0.5 of the lot's stop distance ahead of the entry, while the lot is still open: the add, sent at the news of that print, arrives before the lot's exit is filled (colour) and before the lot's own stop is sent. Chosen on February - July, where +0.5 is the best of the four points in every price of the add (table below). +1 stop is printed beside and is not chosen from.

**The add (cells, 2 × 2 × 2 × 2 = 16 a point).**
- size: half or the whole of the first order as sent (with the brake's share);
- order: **market** - sent at the news, arrives one flight later; or **post-only** limit at the point's price - refused while the price stands past it and sent again at the news of the first print back, filled only by takers' prints a whole step past it, for their coins, until the lot's stop or exit; maker fee;
- stop of the whole: **at risk** - where the worst of both open parts together, fees in, is the lot's first risk; or **at entry** - the first part's entry. Never looser than the lot's own stop. Where it is tighter, a print at it sends a market sale of all open coins (2 flights later), taker fee; else the stored exit stands for both parts;
- the third at +2.5 %: **sold** as now, or **kept** (its order is taken off when the part is added; what was sold before stays sold).

**The price of a market leg.** The print of our side at the arrival, worse by the stored book's own depth for those coins (the walk from the book's own top); no book: the worst quarter of that depth on the range. Beside it, the market cells at the engine's book rule (walk the stored book, never better than the print) as the hard side: **in 30 - 58 % of the add moments the stored book stands behind the tape** (a buyer's print under its bid), so that rule pays the price from before the stick - 2 % a leg.

**The lot's way out** is the stored one (its limit at the stop, or the colour), the added coins' own walk on top of it.

**Deposit.** First orders hold at most 500 $ a grid as now; with the added parts at most 1 000 $; an add over that is not sent. The most out is printed. Brake on (half from 4 % until under 2 %, a quarter from 7 % until under 3.5 %), the added parts in it. Never an add to a lot in minus.

**Control.** The same add at a random moment of the same lot with the price ahead of the entry (4 draws a lot, their mean).

**Ruler.** Version 4 with every order k times larger (k 0.60 … 2.60 by 0.05), k the one whose bad case (one in twenty of 4 000 redraws in 3-day blocks) is nearest the row's; printed with the deposit held to 500 $ and to 1 000 $, and the share of the redraws the row makes more $ in.

**Roads.** 4 ms; 3 ms (stored cell 7103, `neighbours.md`); as in life (stored cell 7107: the measured news and an order 3 ms on its way, `delay-tail.md`).

**Reading rule.** The chosen row: the most $ on February - July at 4 ms among rows with the largest fall 8.5 % or less and the bad case 9 % or less there; read on October - December. A find: on both ranges more $ than the larger version 4 held to 1 000 $ at its bad case, paired share 80 % or more on October - December and over 50 % on February - July, risk-reward 1.8 or more. Twice = 8 720 | 2 730 $, near = 7 415 | 2 320 $ (version 4: 4 362 | 1 366 $).

**Rows read:** 32 cells, 8 at the engine's book, 16 controls, on three roads.

## Item 6: the add with the lot's own stop left (cells written before their numbers)

Owner: «выясни как удвоить прибыль без просадки или с малой просадкой».

**Thesis.** The added part pays and only the moved stop loses, so the add with the lot's own stop left earns more than a larger first order at the same bad case; false if the larger order does.

**Two cells.** +0.5 stop, post-only at the point's price, **half** and **whole** of the first order; **the lot's stop left where it is**, one stored exit for both parts; the third at +2.5 % sold as now; brake on; at most 1 000 $ out. Everything else as in "the rule and the cells". This add risks more than what is won.

**Beside each:** the larger version 4 at the row's bad case and the paired share; the same add at a random moment (4 draws); both ranges; all / long / short / still-coin longs; the most out. 3 ms and as in life only if at 4 ms one of the two beats its larger version 4 on both ranges.

**The knock-on, split** (the part of a row's gap to version 4 that is neither the added part nor the same lots' first parts): the brake's sizes = the same lots at another brake share; the lots = those that no longer fit the deposit, less those that now do.

### Item 6: the numbers (4 ms)

Neither cell beats its larger version 4 on either range, so 3 ms and as in life were not run for them. The old rows reread here equal item 3's (3 682 | 1 049, 3 287 | 673). Lots lost to the deposit: 0 in every row. Data: `double-add/left4/`.

| row | range | $ | fall % | bad % | rr | worst $ | run | adds | add $ | first part's change $ | most out $ | no top 10 $ | no best coin $ | larger v4, 500 $ held (share %) | larger v4, 1 000 $ held (share %) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| version 4 | February - July | 4362 | 7.11 | 7.35 | 1.98 | -21 | 8 | 0 | 0 | 0 | 493 | 4107 | 4176 | - | - |
| version 4 | October - December | 1366 | 7.14 | 7.53 | 2.15 | -16 | 10 | 0 | 0 | 0 | 454 | 1126 | 1212 | - | - |
| +0.5 half, post-only, stop left, third sold | February - July | 4299 | 9.15 | 10.30 | 1.76 | -23 | 10 | 852 | 328 | -0 | 639 | 3926 | 4083 | 6613 (0) | 6242 (0) |
| +0.5 half, post-only, stop left, third sold | October - December | 1492 | 7.36 | 8.43 | 2.04 | -17 | 10 | 282 | 225 | 0 | 681 | 1168 | 1286 | 1513 (32) | 1582 (8) |
| control +0.5 half, post-only, stop left, third sold | February - July | 3146 | 9.36 | - | 1.53 | -24 | 10 | 733 | -607 | -0 | 619 | 2866 | 2974 | - | - |
| control +0.5 half, post-only, stop left, third sold | October - December | 1057 | 8.04 | - | 1.72 | -19 | 10 | 245 | -161 | 0 | 673 | 810 | 912 | - | - |
| +0.5 whole, post-only, stop left, third sold | February - July | 4095 | 10.15 | 12.39 | 1.63 | -25 | 10 | 855 | 560 | -0 | 840 | 3658 | 3890 | 6899 (0) | 6692 (0) |
| +0.5 whole, post-only, stop left, third sold | October - December | 1562 | 8.20 | 9.02 | 1.99 | -25 | 10 | 286 | 385 | -0 | 986 | 1153 | 1323 | 1779 (9) | 1834 (5) |
| control +0.5 whole, post-only, stop left, third sold | February - July | 1985 | 11.69 | - | 1.28 | -25 | 10 | 739 | -950 | -0 | 840 | 1694 | 1847 | - | - |
| control +0.5 whole, post-only, stop left, third sold | October - December | 792 | 8.66 | - | 1.60 | -30 | 10 | 246 | -220 | 0 | 900 | 538 | 659 | - | - |

| row | range | all $ / fall % | long $ / fall % | short $ / fall % | still-coin long $ / fall % |
|---|---|---|---|---|---|
| version 4 | February - July | 4362 / 7.1 | 2897 / 7.0 | 1465 / 6.6 | 1593 / 6.3 |
| version 4 | October - December | 1366 / 7.1 | 804 / 6.3 | 562 / 5.2 | 394 / 4.0 |
| +0.5 half, post-only, stop left, third sold | February - July | 4299 / 9.2 | 2821 / 9.4 | 1478 / 8.0 | 1538 / 7.1 |
| +0.5 half, post-only, stop left, third sold | October - December | 1492 / 7.4 | 869 / 8.6 | 623 / 9.7 | 454 / 3.8 |
| +0.5 whole, post-only, stop left, third sold | February - July | 4095 / 10.2 | 2729 / 12.0 | 1366 / 9.0 | 1509 / 8.0 |
| +0.5 whole, post-only, stop left, third sold | October - December | 1562 / 8.2 | 926 / 8.2 | 636 / 10.0 | 498 / 5.6 |

**The gap to version 4, split** ($; the four parts add up to the gap):

| row | range | gap | added part | same lots' first part | brake's sizes (same lots) | lots no longer / newly taken (count) |
|---|---|---|---|---|---|---|
| +0.5 half, post-only, stop left, third sold | February - July | -63 | +328 | -0 | -395 | +5 (0 / 2) |
| +0.5 half, post-only, stop left, third sold | October - December | +126 | +225 | +0 | -105 | +5 (0 / 3) |
| +0.5 whole, post-only, stop left, third sold | February - July | -267 | +560 | -0 | -818 | -9 (0 / 7) |
| +0.5 whole, post-only, stop left, third sold | October - December | +196 | +385 | -0 | -194 | +5 (0 / 8) |
| +0.5 half, post-only, stop at risk, third sold | February - July | -680 | +119 | -374 | -425 | -0 (0 / 5) |
| +0.5 half, post-only, stop at risk, third sold | October - December | -317 | +77 | -304 | -119 | +29 (0 / 12) |
| +0.5 half, post-only, stop at entry, third sold | February - July | -1075 | -113 | -842 | -122 | +2 (0 / 4) |
| +0.5 half, post-only, stop at entry, third sold | October - December | -693 | -23 | -430 | -257 | +18 (0 / 21) |

## Item 1: the count, no $ of a row

Stored 4 ms lots of version 4. The way = from the price at the add's arrival to the lot's real exit, % of price per added part. "Net of taker fees": 0.035 % in, the lot's own exit fee out. "Book depth": the stored book's own walk for the added size. "Engine's book": the walk of the stored book, never better than the print; it is not usable here (see the rule below). Post-only: the filled coins only, maker fee in. Data: `double-add/count/`.

| range | point, stops | side | lots that get there (of dealt) | back to entry % | way, % of price [3-day band] | way, stops | net of taker fees | net of fees and book depth | at the engine's book | post-only filled % | post-only net [band] |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Feb-Jul | +0.5 | all | 1242 of 1484 | 62 | +0.09 [-0.05 .. +0.21] | +0.06 | +0.02 | -0.10 | -2.23 | 68 | +0.29 [+0.14 .. +0.44] |
| Feb-Jul | +0.5 | long | 742 of 900 | 59 | +0.13 [-0.03 .. +0.28] | +0.10 | +0.06 | -0.08 | -2.35 | 64 | +0.22 [-0.00 .. +0.45] |
| Feb-Jul | +0.5 | short | 500 of 583 | 68 | +0.03 [-0.19 .. +0.23] | +0.02 | -0.04 | -0.14 | -2.07 | 75 | +0.38 [+0.16 .. +0.60] |
| Feb-Jul | +0.5 | still long | 334 of 412 | 50 | +0.25 [+0.03 .. +0.44] | +0.18 | +0.18 | +0.04 | -2.42 | 56 | +0.29 [-0.01 .. +0.58] |
| Feb-Jul | +1 | all | 1114 of 1484 | 53 | +0.04 [-0.10 .. +0.16] | +0.02 | -0.03 | -0.16 | -2.17 | 72 | +0.14 [-0.02 .. +0.29] |
| Feb-Jul | +1 | long | 666 of 900 | 49 | +0.08 [-0.07 .. +0.23] | +0.05 | +0.01 | -0.13 | -2.27 | 71 | +0.12 [-0.10 .. +0.34] |
| Feb-Jul | +1 | short | 449 of 583 | 59 | -0.03 [-0.24 .. +0.17] | -0.02 | -0.09 | -0.20 | -2.03 | 74 | +0.17 [-0.05 .. +0.39] |
| Feb-Jul | +1 | still long | 299 of 412 | 40 | +0.20 [+0.01 .. +0.38] | +0.14 | +0.13 | -0.01 | -2.35 | 62 | +0.14 [-0.14 .. +0.41] |
| Feb-Jul | +1.5 | all | 942 of 1484 | 42 | -0.08 [-0.22 .. +0.06] | -0.05 | -0.15 | -0.29 | -2.28 | 76 | -0.07 [-0.22 .. +0.07] |
| Feb-Jul | +1.5 | long | 570 of 900 | 39 | -0.05 [-0.22 .. +0.13] | -0.02 | -0.11 | -0.26 | -2.31 | 77 | -0.05 [-0.26 .. +0.15] |
| Feb-Jul | +1.5 | short | 372 of 583 | 47 | -0.13 [-0.37 .. +0.10] | -0.09 | -0.20 | -0.32 | -2.23 | 76 | -0.10 [-0.34 .. +0.13] |
| Feb-Jul | +1.5 | still long | 257 of 412 | 31 | +0.05 [-0.15 .. +0.24] | +0.06 | -0.02 | -0.16 | -2.28 | 75 | +0.00 [-0.20 .. +0.21] |
| Feb-Jul | +2 | all | 705 of 1484 | 29 | -0.19 [-0.35 .. -0.05] | -0.13 | -0.26 | -0.42 | -2.44 | 77 | -0.21 [-0.36 .. -0.07] |
| Feb-Jul | +2 | long | 433 of 900 | 28 | -0.12 [-0.32 .. +0.09] | -0.08 | -0.19 | -0.35 | -2.35 | 76 | -0.20 [-0.37 .. -0.01] |
| Feb-Jul | +2 | short | 272 of 583 | 31 | -0.31 [-0.61 .. -0.02] | -0.20 | -0.38 | -0.53 | -2.56 | 79 | -0.24 [-0.60 .. +0.12] |
| Feb-Jul | +2 | still long | 197 of 412 | 20 | -0.07 [-0.31 .. +0.18] | -0.03 | -0.14 | -0.28 | -2.22 | 75 | -0.19 [-0.44 .. +0.06] |
| Oct-Dec | +0.5 | all | 369 of 474 | 66 | +0.26 [-0.06 .. +0.56] | +0.17 | +0.19 | +0.06 | -1.53 | 76 | +0.62 [+0.29 .. +0.93] |
| Oct-Dec | +0.5 | long | 179 of 230 | 63 | +0.54 [+0.13 .. +0.96] | +0.32 | +0.47 | +0.30 | -1.21 | 73 | +0.87 [+0.42 .. +1.36] |
| Oct-Dec | +0.5 | short | 190 of 244 | 68 | -0.00 [-0.47 .. +0.39] | +0.04 | -0.07 | -0.17 | -1.84 | 78 | +0.40 [-0.00 .. +0.76] |
| Oct-Dec | +0.5 | still long | 76 of 94 | 65 | +0.46 [-0.10 .. +1.22] | +0.29 | +0.39 | +0.14 | -1.18 | 75 | +1.05 [+0.24 .. +2.02] |
| Oct-Dec | +1 | all | 338 of 474 | 58 | +0.14 [-0.16 .. +0.42] | +0.11 | +0.07 | -0.07 | -1.64 | 78 | +0.31 [+0.01 .. +0.60] |
| Oct-Dec | +1 | long | 162 of 230 | 53 | +0.39 [-0.04 .. +0.83] | +0.23 | +0.32 | +0.13 | -1.28 | 78 | +0.65 [+0.18 .. +1.11] |
| Oct-Dec | +1 | short | 177 of 244 | 62 | -0.09 [-0.53 .. +0.31] | -0.00 | -0.15 | -0.25 | -1.96 | 77 | -0.00 [-0.42 .. +0.41] |
| Oct-Dec | +1 | still long | 70 of 94 | 55 | +0.20 [-0.39 .. +0.97] | +0.15 | +0.13 | -0.16 | -1.46 | 83 | +0.53 [-0.29 .. +1.44] |
| Oct-Dec | +1.5 | all | 291 of 474 | 48 | +0.02 [-0.25 .. +0.28] | +0.04 | -0.05 | -0.20 | -1.75 | 79 | +0.07 [-0.18 .. +0.30] |
| Oct-Dec | +1.5 | long | 140 of 230 | 44 | +0.19 [-0.19 .. +0.60] | +0.12 | +0.13 | -0.07 | -1.54 | 79 | +0.39 [-0.05 .. +0.79] |
| Oct-Dec | +1.5 | short | 150 of 244 | 51 | -0.15 [-0.55 .. +0.24] | -0.03 | -0.21 | -0.33 | -1.94 | 79 | -0.23 [-0.63 .. +0.14] |
| Oct-Dec | +1.5 | still long | 59 of 94 | 43 | -0.02 [-0.64 .. +0.78] | +0.04 | -0.08 | -0.39 | -1.59 | 76 | +0.08 [-0.75 .. +1.02] |
| Oct-Dec | +2 | all | 220 of 474 | 34 | +0.05 [-0.22 .. +0.30] | +0.06 | -0.02 | -0.21 | -2.07 | 76 | +0.27 [-0.01 .. +0.53] |
| Oct-Dec | +2 | long | 110 of 230 | 35 | +0.29 [-0.17 .. +0.75] | +0.19 | +0.23 | -0.01 | -1.77 | 77 | +0.47 [-0.08 .. +1.06] |
| Oct-Dec | +2 | short | 110 of 244 | 34 | -0.20 [-0.67 .. +0.22] | -0.08 | -0.26 | -0.42 | -2.37 | 75 | +0.06 [-0.35 .. +0.36] |
| Oct-Dec | +2 | still long | 46 of 94 | 35 | -0.13 [-0.85 .. +0.73] | +0.00 | -0.20 | -0.58 | -1.75 | 78 | +0.21 [-0.73 .. +1.23] |

+0.5 is the best point of the four in every price of the add on February - July. Fees and the added size's walk are paid at +0.5 by the post-only limit, not by a taker order.

## Item 3: all cells, 4 ms, all sides

"Adds" = lots of one grid that got the added part; "add $" = the added parts' own money; "first part's change" = the same lots' first parts against version 4 at the same size; "run" = longest losing run. Data: `double-add/ms4/{rows,months}.tsv` (all / long / short / still-coin long for every row).


**February - July** (ruler: the larger version 4 at the row's bad case, deposit held to 500 / 1 000 $; share = redraws the row beats it)

| row | $ | fall % | rr | bad % | won % | worst $ | run | adds | add $ | first part's change $ | most out $ | no top 10 $ | no best coin $ | ruler 500 $ (share %) | ruler 1 000 $ (share %) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| version 4 | 4362 | 7.11 | 1.98 | 7.35 | 62.3 | -21 | 8 | 0 | 0 | 0 | 493 | 4107 | 4176 | - | - |
| +0.5 half, market, stop at risk, third sold | 2566 | 8.32 | 1.89 | 10.56 | 51.7 | -38 | 12 | 1238 | -332 | -523 | 663 | 2264 | 2437 | 6680 (0) | 6533 (0) |
| +0.5 half, market, stop at risk, third kept | 2448 | 9.36 | 1.88 | 11.61 | 51.1 | -38 | 13 | 1240 | -290 | -463 | 673 | 2124 | 2317 | 6899 (0) | 6692 (0) |
| +0.5 half, market, stop at entry, third sold | 1775 | 8.73 | 2.31 | 9.00 | 44.8 | -26 | 12 | 1239 | -611 | -973 | 663 | 1518 | 1676 | 5987 (0) | 5607 (0) |
| +0.5 half, market, stop at entry, third kept | 1616 | 8.76 | 2.36 | 9.66 | 43.2 | -26 | 12 | 1242 | -566 | -942 | 663 | 1356 | 1512 | 6431 (0) | 5976 (0) |
| +0.5 half, post-only, stop at risk, third sold | 3682 | 8.35 | 1.96 | 9.47 | 55.4 | -37 | 10 | 856 | 119 | -374 | 639 | 3370 | 3504 | 6344 (0) | 5841 (0) |
| +0.5 half, post-only, stop at risk, third kept | 3593 | 8.70 | 1.92 | 10.03 | 55.2 | -37 | 10 | 856 | 114 | -398 | 745 | 3266 | 3421 | 6562 (0) | 6163 (0) |
| +0.5 half, post-only, stop at entry, third sold | 3287 | 7.61 | 2.64 | 8.14 | 50.0 | -21 | 9 | 854 | -113 | -842 | 639 | 2997 | 3140 | 5376 (0) | 4901 (0) |
| +0.5 half, post-only, stop at entry, third kept | 3224 | 7.74 | 2.75 | 8.18 | 48.5 | -16 | 10 | 856 | -115 | -815 | 619 | 2930 | 3075 | 5376 (0) | 4901 (0) |
| +0.5 whole, market, stop at risk, third sold | 1109 | 13.55 | 1.90 | 14.98 | 43.4 | -35 | 13 | 1246 | -741 | -640 | 770 | 801 | 1005 | 6899 (0) | 6692 (0) |
| +0.5 whole, market, stop at risk, third kept | 1042 | 14.32 | 1.91 | 16.39 | 42.9 | -40 | 17 | 1246 | -663 | -599 | 770 | 720 | 933 | 6899 (0) | 6692 (0) |
| +0.5 whole, market, stop at entry, third sold | 772 | 15.23 | 1.96 | 15.93 | 41.2 | -35 | 13 | 1247 | -777 | -683 | 885 | 503 | 688 | 6899 (0) | 6692 (0) |
| +0.5 whole, market, stop at entry, third kept | 764 | 16.77 | 2.00 | 17.40 | 40.6 | -35 | 13 | 1247 | -732 | -635 | 885 | 482 | 667 | 6899 (0) | 6692 (0) |
| +0.5 whole, post-only, stop at risk, third sold | 3078 | 9.36 | 2.16 | 12.36 | 49.8 | -20 | 11 | 859 | 60 | -477 | 840 | 2730 | 2891 | 6899 (0) | 6692 (0) |
| +0.5 whole, post-only, stop at risk, third kept | 2950 | 10.44 | 2.12 | 13.29 | 49.7 | -20 | 11 | 860 | 67 | -477 | 840 | 2587 | 2763 | 6899 (0) | 6692 (0) |
| +0.5 whole, post-only, stop at entry, third sold | 2726 | 8.65 | 2.49 | 9.28 | 45.9 | -17 | 10 | 860 | -209 | -751 | 840 | 2391 | 2568 | 6132 (0) | 5718 (0) |
| +0.5 whole, post-only, stop at entry, third kept | 2610 | 8.84 | 2.47 | 9.85 | 45.5 | -19 | 10 | 861 | -216 | -742 | 840 | 2272 | 2448 | 6494 (0) | 6095 (0) |
| +1 half, market, stop at risk, third sold | 2653 | 8.51 | 1.89 | 10.04 | 52.8 | -38 | 12 | 1114 | -379 | -429 | 663 | 2309 | 2524 | 6562 (0) | 6163 (0) |
| +1 half, market, stop at risk, third kept | 2552 | 10.13 | 1.86 | 11.27 | 52.1 | -38 | 12 | 1116 | -363 | -404 | 663 | 2171 | 2412 | 6899 (0) | 6692 (0) |
| +1 half, market, stop at entry, third sold | 2294 | 8.33 | 2.10 | 8.59 | 49.3 | -26 | 12 | 1112 | -557 | -736 | 663 | 1947 | 2179 | 5702 (0) | 5320 (0) |
| +1 half, market, stop at entry, third kept | 2124 | 8.71 | 2.14 | 9.23 | 47.6 | -26 | 12 | 1118 | -532 | -706 | 663 | 1742 | 1994 | 6132 (0) | 5718 (0) |
| +1 half, post-only, stop at risk, third sold | 3641 | 8.63 | 1.95 | 9.75 | 55.9 | -31 | 8 | 803 | -37 | -298 | 639 | 3278 | 3462 | 6431 (0) | 5976 (0) |
| +1 half, post-only, stop at risk, third kept | 3599 | 9.06 | 1.93 | 10.24 | 55.6 | -31 | 8 | 804 | -39 | -294 | 745 | 3201 | 3421 | 6613 (0) | 6242 (0) |
| +1 half, post-only, stop at entry, third sold | 3241 | 7.84 | 2.20 | 8.75 | 52.3 | -25 | 10 | 804 | -236 | -603 | 639 | 2909 | 3107 | 5791 (0) | 5466 (0) |
| +1 half, post-only, stop at entry, third kept | 3163 | 7.99 | 2.21 | 8.84 | 51.6 | -25 | 10 | 804 | -240 | -617 | 745 | 2789 | 3009 | 5791 (0) | 5466 (0) |
| +1 whole, market, stop at risk, third sold | 1039 | 11.69 | 1.78 | 13.17 | 44.7 | -35 | 17 | 1120 | -823 | -512 | 885 | 693 | 932 | 6899 (0) | 6692 (0) |
| +1 whole, market, stop at risk, third kept | 966 | 11.99 | 1.79 | 14.34 | 44.0 | -35 | 17 | 1120 | -787 | -542 | 885 | 603 | 851 | 6899 (0) | 6692 (0) |
| +1 whole, market, stop at entry, third sold | 1212 | 12.68 | 1.81 | 13.82 | 45.7 | -35 | 21 | 1118 | -771 | -488 | 885 | 813 | 1087 | 6899 (0) | 6692 (0) |
| +1 whole, market, stop at entry, third kept | 1047 | 14.35 | 1.79 | 14.87 | 44.8 | -35 | 21 | 1118 | -746 | -455 | 885 | 628 | 904 | 6899 (0) | 6692 (0) |
| +1 whole, post-only, stop at risk, third sold | 2494 | 9.47 | 2.02 | 10.61 | 49.3 | -22 | 11 | 809 | -364 | -590 | 840 | 2077 | 2339 | 6680 (0) | 6533 (0) |
| +1 whole, post-only, stop at risk, third kept | 2428 | 9.62 | 2.03 | 10.93 | 48.9 | -25 | 17 | 810 | -329 | -562 | 840 | 1983 | 2255 | 6899 (0) | 6692 (0) |
| +1 whole, post-only, stop at entry, third sold | 2605 | 9.47 | 2.02 | 10.60 | 49.6 | -22 | 11 | 809 | -347 | -562 | 840 | 2189 | 2450 | 6680 (0) | 6533 (0) |
| +1 whole, post-only, stop at entry, third kept | 2506 | 9.62 | 2.02 | 10.92 | 49.2 | -25 | 17 | 810 | -317 | -532 | 840 | 2061 | 2333 | 6899 (0) | 6692 (0) |

**October - December** (ruler: the larger version 4 at the row's bad case, deposit held to 500 / 1 000 $; share = redraws the row beats it)

| row | $ | fall % | rr | bad % | won % | worst $ | run | adds | add $ | first part's change $ | most out $ | no top 10 $ | no best coin $ | ruler 500 $ (share %) | ruler 1 000 $ (share %) |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| version 4 | 1366 | 7.14 | 2.15 | 7.53 | 58.3 | -16 | 10 | 0 | 0 | 0 | 454 | 1126 | 1212 | - | - |
| +0.5 half, market, stop at risk, third sold | 522 | 12.06 | 2.18 | 13.91 | 42.6 | -16 | 12 | 387 | -143 | -339 | 577 | 266 | 382 | 1960 (0) | 2008 (0) |
| +0.5 half, market, stop at risk, third kept | 499 | 12.07 | 2.23 | 14.18 | 41.6 | -17 | 12 | 387 | -107 | -338 | 577 | 217 | 347 | 1960 (0) | 2008 (0) |
| +0.5 half, market, stop at entry, third sold | 221 | 16.10 | 2.33 | 24.29 | 37.2 | -14 | 16 | 387 | -193 | -415 | 577 | 25 | 157 | 1960 (0) | 2008 (0) |
| +0.5 half, market, stop at entry, third kept | 191 | 16.25 | 2.40 | 25.48 | 35.1 | -17 | 16 | 387 | -184 | -443 | 577 | -22 | 125 | 1960 (0) | 2008 (0) |
| +0.5 half, post-only, stop at risk, third sold | 1049 | 7.70 | 2.05 | 8.53 | 50.2 | -20 | 10 | 291 | 77 | -304 | 689 | 761 | 879 | 1513 (0) | 1582 (0) |
| +0.5 half, post-only, stop at risk, third kept | 1068 | 7.70 | 2.05 | 8.53 | 50.1 | -20 | 10 | 291 | 77 | -253 | 689 | 756 | 884 | 1513 (0) | 1582 (0) |
| +0.5 half, post-only, stop at entry, third sold | 673 | 9.33 | 2.60 | 10.28 | 43.7 | -17 | 14 | 300 | -23 | -430 | 576 | 443 | 511 | 1960 (0) | 2008 (0) |
| +0.5 half, post-only, stop at entry, third kept | 682 | 9.33 | 2.75 | 10.26 | 42.2 | -17 | 14 | 300 | -21 | -415 | 576 | 424 | 509 | 1960 (0) | 2008 (0) |
| +0.5 whole, market, stop at risk, third sold | 7 | 21.93 | 2.08 | 47.14 | 32.7 | -18 | 20 | 387 | -270 | -270 | 768 | -167 | -63 | 1960 (0) | 2008 (0) |
| +0.5 whole, market, stop at risk, third kept | -13 | 24.49 | 2.10 | 50.71 | 31.8 | -18 | 20 | 387 | -268 | -315 | 768 | -203 | -85 | 1960 (0) | 2008 (0) |
| +0.5 whole, market, stop at entry, third sold | -11 | 23.44 | 1.95 | 52.53 | 33.6 | -14 | 17 | 387 | -275 | -309 | 768 | -189 | -61 | 1960 (0) | 2008 (0) |
| +0.5 whole, market, stop at entry, third kept | -35 | 25.53 | 1.99 | 55.61 | 32.3 | -18 | 17 | 387 | -267 | -326 | 768 | -220 | -90 | 1960 (0) | 2008 (0) |
| +0.5 whole, post-only, stop at risk, third sold | 631 | 10.82 | 2.13 | 11.08 | 43.7 | -24 | 11 | 300 | -48 | -341 | 769 | 346 | 459 | 1960 (0) | 2008 (0) |
| +0.5 whole, post-only, stop at risk, third kept | 631 | 10.82 | 2.17 | 11.10 | 43.5 | -24 | 11 | 300 | -44 | -298 | 769 | 325 | 447 | 1960 (0) | 2008 (0) |
| +0.5 whole, post-only, stop at entry, third sold | 542 | 11.40 | 2.68 | 13.57 | 39.0 | -14 | 14 | 300 | -85 | -394 | 767 | 255 | 365 | 1960 (0) | 2008 (0) |
| +0.5 whole, post-only, stop at entry, third kept | 514 | 11.40 | 2.70 | 13.58 | 38.3 | -14 | 14 | 300 | -94 | -374 | 767 | 235 | 349 | 1960 (0) | 2008 (0) |
| +1 half, market, stop at risk, third sold | 557 | 11.93 | 2.25 | 14.24 | 43.4 | -14 | 12 | 355 | -154 | -284 | 577 | 314 | 404 | 1960 (0) | 2008 (0) |
| +1 half, market, stop at risk, third kept | 496 | 12.00 | 2.18 | 14.18 | 42.7 | -17 | 12 | 356 | -131 | -269 | 577 | 245 | 345 | 1960 (0) | 2008 (0) |
| +1 half, market, stop at entry, third sold | 342 | 15.46 | 2.25 | 21.39 | 41.0 | -14 | 13 | 354 | -186 | -353 | 577 | 138 | 258 | 1960 (0) | 2008 (0) |
| +1 half, market, stop at entry, third kept | 285 | 15.63 | 2.22 | 22.46 | 39.2 | -17 | 13 | 354 | -183 | -388 | 610 | 63 | 196 | 1960 (0) | 2008 (0) |
| +1 half, post-only, stop at risk, third sold | 789 | 10.60 | 2.11 | 10.60 | 47.2 | -18 | 11 | 280 | -51 | -286 | 626 | 511 | 633 | 1960 (0) | 2008 (0) |
| +1 half, post-only, stop at risk, third kept | 735 | 10.60 | 2.05 | 10.60 | 46.9 | -18 | 11 | 280 | -56 | -266 | 626 | 438 | 589 | 1960 (0) | 2008 (0) |
| +1 half, post-only, stop at entry, third sold | 641 | 10.65 | 2.60 | 11.23 | 42.8 | -12 | 12 | 281 | -84 | -377 | 576 | 395 | 495 | 1960 (0) | 2008 (0) |
| +1 half, post-only, stop at entry, third kept | 599 | 10.65 | 2.56 | 11.14 | 42.0 | -12 | 12 | 281 | -88 | -344 | 574 | 338 | 465 | 1960 (0) | 2008 (0) |
| +1 whole, market, stop at risk, third sold | 46 | 23.89 | 1.96 | 48.05 | 35.3 | -18 | 20 | 356 | -287 | -254 | 768 | -144 | -20 | 1960 (0) | 2008 (0) |
| +1 whole, market, stop at risk, third kept | 59 | 25.03 | 2.04 | 50.68 | 34.6 | -18 | 20 | 356 | -262 | -268 | 768 | -159 | -16 | 1960 (0) | 2008 (0) |
| +1 whole, market, stop at entry, third sold | 82 | 23.07 | 1.88 | 47.67 | 37.4 | -14 | 14 | 356 | -276 | -270 | 768 | -140 | 17 | 1960 (0) | 2008 (0) |
| +1 whole, market, stop at entry, third kept | 44 | 24.37 | 1.86 | 50.42 | 36.3 | -18 | 14 | 356 | -273 | -291 | 768 | -186 | -14 | 1960 (0) | 2008 (0) |
| +1 whole, post-only, stop at risk, third sold | 369 | 12.63 | 2.23 | 16.22 | 39.8 | -15 | 13 | 282 | -189 | -306 | 765 | 141 | 260 | 1960 (0) | 2008 (0) |
| +1 whole, post-only, stop at risk, third kept | 376 | 12.63 | 2.23 | 16.29 | 39.7 | -15 | 13 | 282 | -181 | -299 | 765 | 118 | 283 | 1960 (0) | 2008 (0) |
| +1 whole, post-only, stop at entry, third sold | 390 | 12.63 | 2.23 | 15.93 | 40.2 | -15 | 13 | 282 | -176 | -297 | 765 | 161 | 262 | 1960 (0) | 2008 (0) |
| +1 whole, post-only, stop at entry, third kept | 397 | 12.63 | 2.23 | 16.09 | 40.2 | -15 | 13 | 282 | -169 | -297 | 765 | 140 | 286 | 1960 (0) | 2008 (0) |

### Long, short, still-coin long

| row | range | all $ / fall % | long $ / fall % | short $ / fall % | still-coin long $ / fall % |
|---|---|---|---|---|---|
| version 4 | February - July | 4362 / 7.1 | 2897 / 7.0 | 1465 / 6.6 | 1593 / 6.3 |
| version 4 | October - December | 1366 / 7.1 | 804 / 6.3 | 562 / 5.2 | 394 / 4.0 |
| +0.5 half, post-only, stop at risk, third sold | February - July | 3682 / 8.3 | 2602 / 7.8 | 1080 / 11.4 | 1456 / 7.4 |
| +0.5 half, post-only, stop at risk, third sold | October - December | 1049 / 7.7 | 617 / 8.0 | 432 / 9.9 | 209 / 6.9 |
| +0.5 half, post-only, stop at entry, third sold | February - July | 3287 / 7.6 | 2300 / 6.2 | 987 / 10.4 | 1257 / 6.1 |
| +0.5 half, post-only, stop at entry, third sold | October - December | 673 / 9.3 | 319 / 10.1 | 354 / 8.4 | 47 / 9.3 |
| +0.5 half, market, stop at risk, third sold | February - July | 2566 / 8.3 | 1912 / 10.8 | 654 / 9.9 | 1120 / 7.5 |
| +0.5 half, market, stop at risk, third sold | October - December | 522 / 12.1 | 364 / 11.9 | 158 / 12.4 | 73 / 12.0 |
| +1 half, post-only, stop at risk, third sold | February - July | 3641 / 8.6 | 2559 / 7.8 | 1082 / 12.3 | 1438 / 6.5 |
| +1 half, post-only, stop at risk, third sold | October - December | 789 / 10.6 | 505 / 10.7 | 284 / 9.9 | 169 / 10.6 |

### By month, $

| row | month 2 | month 3 | month 4 | month 5 | month 6 | month 7 | month 8 | month 10 (Oct range) | month 11 (Oct range) | month 12 (Oct range) |
|---|---|---|---|---|---|---|---|---|---|---|
| version 4 | 271 | 485 | 1190 | 824 | 1057 | 523 | 12 | 775 | 417 | 174 |
| +0.5 half, post-only, stop at risk, third sold | 271 | 330 | 904 | 865 | 840 | 454 | 18 | 498 | 382 | 170 |
| +0.5 half, post-only, stop at entry, third sold | 197 | 363 | 661 | 612 | 891 | 545 | 18 | 372 | 330 | -29 |
| +0.5 half, market, stop at risk, third sold | 178 | 247 | 605 | 623 | 462 | 436 | 15 | 280 | 244 | -2 |
| +1 half, post-only, stop at risk, third sold | 221 | 360 | 966 | 880 | 789 | 408 | 17 | 393 | 331 | 66 |

### The control (random moment, 4 draws) and the engine's book rule

The engine-book rows are an artefact of the stored book standing behind the tape; they are printed for the record and not used.

| row | range | $ | fall % | rr | add $ |
|---|---|---|---|---|---|
| +0.5 half, market, stop at risk, third sold, engine book | February - July | -763 | 167.0 | 1.09 | -1315 |
| +0.5 half, market, stop at risk, third sold, engine book | October - December | -262 | 54.3 | 1.30 | -376 |
| +0.5 half, market, stop at risk, third kept, engine book | February - July | -794 | 174.1 | 1.12 | -1307 |
| +0.5 half, market, stop at risk, third kept, engine book | October - December | -293 | 60.2 | 1.30 | -370 |
| +0.5 half, market, stop at entry, third sold, engine book | February - July | -811 | 168.9 | 1.00 | -1325 |
| +0.5 half, market, stop at entry, third sold, engine book | October - December | -348 | 71.6 | 1.15 | -400 |
| +0.5 half, market, stop at entry, third kept, engine book | February - July | -847 | 176.4 | 1.05 | -1321 |
| +0.5 half, market, stop at entry, third kept, engine book | October - December | -384 | 78.5 | 1.21 | -400 |
| +0.5 whole, market, stop at risk, third sold, engine book | February - July | -2439 | 493.1 | 0.84 | -2788 |
| +0.5 whole, market, stop at risk, third sold, engine book | October - December | -783 | 157.8 | 1.04 | -815 |
| +0.5 whole, market, stop at risk, third kept, engine book | February - July | -2483 | 502.1 | 0.88 | -2791 |
| +0.5 whole, market, stop at risk, third kept, engine book | October - December | -816 | 164.2 | 1.09 | -815 |
| +0.5 whole, market, stop at entry, third sold, engine book | February - July | -2122 | 430.6 | 0.79 | -2625 |
| +0.5 whole, market, stop at entry, third sold, engine book | October - December | -742 | 150.4 | 0.89 | -797 |
| +0.5 whole, market, stop at entry, third kept, engine book | February - July | -2160 | 438.6 | 0.81 | -2625 |
| +0.5 whole, market, stop at entry, third kept, engine book | October - December | -779 | 157.3 | 0.92 | -797 |
| control +0.5 half, market, stop at entry, third kept | February - July | 3207 | 8.0 | 1.96 | -1112 |
| control +0.5 half, market, stop at entry, third kept | October - December | 979 | 7.4 | 2.14 | -322 |
| control +0.5 half, market, stop at entry, third sold | February - July | 3296 | 7.9 | 2.00 | -1120 |
| control +0.5 half, market, stop at entry, third sold | October - December | 1034 | 7.3 | 2.21 | -325 |
| control +0.5 half, market, stop at risk, third kept | February - July | 2565 | 9.0 | 1.54 | -1087 |
| control +0.5 half, market, stop at risk, third kept | October - December | 853 | 8.0 | 1.80 | -304 |
| control +0.5 half, market, stop at risk, third sold | February - July | 2690 | 8.8 | 1.57 | -1111 |
| control +0.5 half, market, stop at risk, third sold | October - December | 889 | 8.0 | 1.83 | -312 |
| control +0.5 half, post-only, stop at entry, third kept | February - July | 3852 | 7.7 | 2.21 | -574 |
| control +0.5 half, post-only, stop at entry, third kept | October - December | 1194 | 7.2 | 2.31 | -154 |
| control +0.5 half, post-only, stop at entry, third sold | February - July | 3873 | 7.6 | 2.21 | -574 |
| control +0.5 half, post-only, stop at entry, third sold | October - December | 1196 | 7.2 | 2.32 | -154 |
| control +0.5 half, post-only, stop at risk, third kept | February - July | 3332 | 8.8 | 1.75 | -608 |
| control +0.5 half, post-only, stop at risk, third kept | October - December | 1121 | 7.3 | 1.93 | -156 |
| control +0.5 half, post-only, stop at risk, third sold | February - July | 3386 | 8.6 | 1.77 | -612 |
| control +0.5 half, post-only, stop at risk, third sold | October - December | 1122 | 7.4 | 1.93 | -156 |
| control +0.5 whole, market, stop at entry, third kept | February - July | 1370 | 10.9 | 1.46 | -1527 |
| control +0.5 whole, market, stop at entry, third kept | October - December | 481 | 10.3 | 1.74 | -467 |
| control +0.5 whole, market, stop at entry, third sold | February - July | 1462 | 10.8 | 1.48 | -1591 |
| control +0.5 whole, market, stop at entry, third sold | October - December | 502 | 10.4 | 1.76 | -484 |
| control +0.5 whole, market, stop at risk, third kept | February - July | 1103 | 11.1 | 1.36 | -1460 |
| control +0.5 whole, market, stop at risk, third kept | October - December | 395 | 10.9 | 1.69 | -468 |
| control +0.5 whole, market, stop at risk, third sold | February - July | 1193 | 10.6 | 1.38 | -1534 |
| control +0.5 whole, market, stop at risk, third sold | October - December | 420 | 11.0 | 1.71 | -488 |
| control +0.5 whole, post-only, stop at entry, third kept | February - July | 2777 | 10.9 | 1.83 | -1009 |
| control +0.5 whole, post-only, stop at entry, third kept | October - December | 873 | 8.6 | 2.00 | -259 |
| control +0.5 whole, post-only, stop at entry, third sold | February - July | 2815 | 10.9 | 1.84 | -1014 |
| control +0.5 whole, post-only, stop at entry, third sold | October - December | 885 | 8.5 | 2.01 | -259 |
| control +0.5 whole, post-only, stop at risk, third kept | February - July | 2503 | 9.9 | 1.66 | -1025 |
| control +0.5 whole, post-only, stop at risk, third kept | October - December | 819 | 8.6 | 1.90 | -268 |
| control +0.5 whole, post-only, stop at risk, third sold | February - July | 2542 | 9.6 | 1.66 | -1033 |
| control +0.5 whole, post-only, stop at risk, third sold | October - December | 820 | 8.6 | 1.90 | -268 |

## Item 4: the other roads

Same rows, $ February - July | October - December, brake on. Data: `double-add/ms7/` (as in life), `double-add/ms3/`. No add row of item 3 (32 cells) makes more $ than version 4 on either range on any road read.

| road | version 4 | +0.5 half post-only, stop at risk, third sold | the same, stop at entry |
|---|---|---|---|
| 3 ms: $ | 4 940 \| 1 679 | 4 362 \| 1 284 | 3 592 \| 793 |
| 3 ms: fall % | 6.03 \| 4.95 | 7.50 \| 7.09 | 7.46 \| 10.12 |
| 3 ms: bad case % | 6.75 \| 6.00 | 8.95 \| 8.23 | 7.75 \| 12.24 |
| 4 ms: $ | 4 362 \| 1 366 | 3 682 \| 1 049 | 3 287 \| 673 |
| 4 ms: fall % | 7.11 \| 7.14 | 8.35 \| 7.70 | 7.61 \| 9.33 |
| as in life (7 ms): $ | 2 918 \| 826 | 2 308 \| 442 | 1 859 \| 218 |
| as in life (7 ms): fall % | 8.97 \| 6.39 | 10.02 \| 8.51 | 10.06 \| 8.01 |
| as in life (7 ms): bad case % | 9.43 \| 7.47 | 10.93 \| 10.14 | 9.62 \| 11.10 |

Gate as in life: version 4 is 2 918 | 826 $ here against 2 922 | 832 stored (`delay-tail.md`).

Gate at 3 ms: version 4 is 4 940 | 1 679 $ here against 4 944 | 1 685 stored (`neighbours.md`). Its books: the 4 ms store with the 3 ms exits' and sends' moments added (`run.sh`).

## Limits

- Seen days only; no day outside February - July and 1 October - 18 December.
- A market leg is priced by the print plus the stored book's depth: in 30 - 58 % of add moments the stored book stands behind the tape (bid above a buyer's print).
- The fast-fill stresses of `double.md` (every fill of the first ms missed; half of the fast winners missed) were not run: no row passes before them.
- The random-moment control is the mean of 4 draws.
- The ruler of items 3, 4 and 6 fills a larger order in full and does not walk its exit: about 1 200 $ too much on February - July. The add takes all $ printed beyond its price. A limit sent again is not checked a second time at its arrival.
- Verifier: `docs/research/reviews/tk1125-verifier-2026-12-30-double-add.md`; no critic yet; no Chronicle entry.

## Reproduce

`tools/p42/tk1125/double-add/run.sh` on srv (`count`, `rows 4 7 3`); tables: `table.py <dir> main|sides|months|control|left|count`. Code: `looks/src/assembly/rows/add/`.
