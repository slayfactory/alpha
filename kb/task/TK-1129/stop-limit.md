# H-658: a conditional STOP-LIMIT that already lies inside the exchange (1.01.2027)

**Best way to send ahead: form A - the ordinary order always goes, as today, and every level stands beside it. With the ordinary order's wait set by the crowd it makes 4 078 $ at a 9.8 % fall (February - July) and 1 146 $ at 9.9 % (1 October - 18 December): 0.94 | 1.12 * of a larger ordinary order's $ at that fall, a tie (* October - December: the most the larger one reaches is a 7.5 % fall, under form A's 9.9). What stops it now: a conditional order can fire only 8 - 11 ms after the print that sent it, and at 20 $ an order the cheaper lever is a larger ordinary order. One measurement decides: the age at which an order first fires («What decides» below).**

**The send-ahead in place of the ordinary order (Round 2, g = 1.9, alive 11) is not better than the ordinary order made larger.** At full size, D 1, fallback 11 ms it makes 1.05 - 1.22 of the larger order's $ (by the point of the larger order's curve); with the wait by the crowd 0.90 | 1.00. At fallback 4 ms it is under 1 at every D and alive time (0.60 - 1.00). At the same order size it does make more (2 753 against 1 732 $, D 0, fallback 11), with the fall 13.8 against 7.8 %. Model. Round 1's «5 878 against 4 962» is at exit 4 and on blows only.

Owner: «Ну в общем идеи чтобы хоть чут снизить очереди есть? Может виды заявок? Ищи что то» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии».

Numbers: fall % / risk-reward / $ / lots on one 500 $ deposit, four grids, launch brake. **Model, not verified by a second reader.**

## Round 2

Owner: «То есть реально посланное заранее работает?» · «Блин ну прогнозы крутые. Делай».

**What changed against round 1.** Alive 7 | 11 | 15 ms from the print that sent the order (round 1: 7). Every fall, not only those that became a blow (no look-ahead). The reference of the levels is the rolling one at the send (last print 1 s or older), not the stick's own. Exit flight 8 ms only. Rules: **a** - every order whole (500 $ / 5 $ at the stop), every fired level that fills counts, a filled level waits 60 s; **b3 | b10** - the first fill only, the rest cancelled 3 | 10 ms after the fill is heard. Levels 1 or 1.9 points ahead (g). An order not reached is cancelled 1 s after the send.

**Chosen on February - July: g = 1.9, rule a** (mean ratio to the ordinary order of equal fall, alive 7 and 11, D 0 - 3: 1.09 at fallback 11, 0.87 at fallback 4; g 1 a: 0.99 | 0.85; b3 and b10 are below a).

**Ordinary order of equal fall** = the same ordinary order with every size × 0.25 … 4, its $ interpolated at the send-ahead's fall. It stops growing on one 500 $ deposit (fallback 4: fall 12.0 % | 7 278 $; fallback 11: 10.4 % | 2 641 $, February - July). `*` = the send-ahead's fall is above the most the ordinary one reaches, so it stands beside that most. **The other direction** (the send-ahead made smaller to the ordinary order's fall) depends on the point, because its fall does not drop in proportion to its size: see «Size and point» below.

**D at which the chosen form stops beating the ordinary order of equal fall** (February - July): fallback 4 - it never beats it; fallback 11 - D = 5 at alive 7, D = 2 at alive 11, every D at alive 15 (D 0 - 1 at alive 11 are +4 - 5 %, a tie). October - December reads D 0 at alive 11 under (0.92) and D 1 - 3 over (1.18 - 1.24): noise of the same size as the difference.

Numbers: fall % / risk-reward / $ / lots. «alive, D, fallback» in ms.

### February - July (chosen here)

| alive, D, fallback | all | long | short | ordinary same door \$ \| ordinary of equal fall \$ \| ratio |
|---|---|---|---|---|
| 7, 0, 4 | 9.5 / 1.82 / 5161 / 2037 | 10.1 / 1.87 / 3414 / 1246 | 7.6 / 1.75 / 1747 / 790 | 4579 \| 5511 \| 0.94 |
| 7, 0, 11 | 9.3 / 1.64 / 3504 / 1889 | 8.8 / 1.66 / 2219 / 1149 | 8.1 / 1.60 / 1285 / 740 | 1732 \| 2280 \| 1.54 |
| 7, 1, 4 | 9.5 / 1.82 / 4676 / 1990 | 7.9 / 1.91 / 3180 / 1205 | 8.2 / 1.69 / 1496 / 785 | 4579 \| 5519 \| 0.85 |
| 7, 1, 11 | 9.5 / 1.63 / 2819 / 1878 | 8.5 / 1.69 / 1830 / 1120 | 10.7 / 1.55 / 989 / 758 | 1732 \| 2384 \| 1.18 |
| 7, 2, 4 | 9.5 / 1.77 / 4661 / 1941 | 9.0 / 1.86 / 3196 / 1184 | 7.4 / 1.65 / 1465 / 756 | 4579 \| 5488 \| 0.85 |
| 7, 2, 11 | 10.2 / 1.58 / 2758 / 1822 | 9.0 / 1.62 / 1769 / 1082 | 10.5 / 1.53 / 989 / 739 | 1732 \| 2478 \| 1.11 |
| 7, 3, 4 | 9.5 / 1.79 / 4385 / 1963 | 8.8 / 1.83 / 2978 / 1174 | 8.2 / 1.71 / 1408 / 789 | 4579 \| 5527 \| 0.79 |
| 7, 3, 11 | 9.7 / 1.58 / 2580 / 1777 | 8.8 / 1.60 / 1669 / 1055 | 8.5 / 1.57 / 911 / 721 | 1732 \| 2554 \| 1.01 |
| 11, 0, 4 | 10.2 / 1.90 / 4917 / 1838 | 8.7 / 1.90 / 3082 / 1086 | 10.4 / 1.90 / 1835 / 752 | 4579 \| 5888 \| 0.84 |
| 11, 0, 11 | 13.8 / 1.70 / 2753 / 1662 | 9.1 / 1.68 / 1611 / 958 | 10.5 / 1.74 / 1142 / 704 | 1732 \| 2641 \| 1.04 * |
| 11, 1, 4 | 9.7 / 1.87 / 4934 / 1757 | 7.2 / 1.82 / 3084 / 1036 | 8.5 / 1.95 / 1850 / 720 | 4579 \| 5629 \| 0.88 |
| 11, 1, 11 | 10.4 / 1.69 / 2772 / 1547 | 8.8 / 1.58 / 1640 / 896 | 9.2 / 1.84 / 1131 / 650 | 1732 \| 2641 \| 1.05 * |
| 11, 2, 4 | 9.2 / 1.86 / 4672 / 1750 | 7.5 / 1.81 / 2971 / 1042 | 7.7 / 1.93 / 1702 / 708 | 4579 \| 5303 \| 0.88 |
| 11, 2, 11 | 11.0 / 1.70 / 2479 / 1560 | 9.7 / 1.63 / 1477 / 907 | 8.6 / 1.80 / 1002 / 652 | 1732 \| 2641 \| 0.94 * |
| 11, 3, 4 | 8.9 / 1.84 / 4584 / 1740 | 8.4 / 1.84 / 2963 / 1025 | 7.7 / 1.84 / 1621 / 715 | 4579 \| 5072 \| 0.90 |
| 11, 3, 11 | 11.5 / 1.68 / 2326 / 1553 | 9.1 / 1.64 / 1424 / 887 | 8.1 / 1.72 / 902 / 666 | 1732 \| 2641 \| 0.88 * |
| 15, 0, 4 | 8.6 / 1.90 / 4789 / 1730 | 9.3 / 1.88 / 3029 / 1024 | 7.6 / 1.93 / 1760 / 705 | 4579 \| 4803 \| 1.00 |
| 15, 0, 11 | 10.9 / 1.73 / 2466 / 1499 | 9.1 / 1.66 / 1472 / 864 | 7.8 / 1.83 / 994 / 634 | 1732 \| 2641 \| 0.93 * |
| 15, 1, 4 | 9.3 / 1.88 / 4740 / 1639 | 7.9 / 1.87 / 2966 / 984 | 6.9 / 1.90 / 1774 / 655 | 4579 \| 5380 \| 0.88 |
| 15, 1, 11 | 9.7 / 1.71 / 2419 / 1428 | 9.0 / 1.60 / 1386 / 834 | 8.5 / 1.86 / 1034 / 594 | 1732 \| 2554 \| 0.95 |
| 15, 2, 4 | 12.1 / 1.89 / 4382 / 1667 | 9.4 / 1.86 / 2742 / 992 | 6.5 / 1.95 / 1640 / 674 | 4579 \| 7278 \| 0.60 * |
| 15, 2, 11 | 13.7 / 1.69 / 2117 / 1443 | 9.9 / 1.61 / 1226 / 827 | 8.0 / 1.82 / 891 / 615 | 1732 \| 2641 \| 0.80 * |
| 15, 3, 4 | 11.2 / 1.95 / 4492 / 1665 | 9.4 / 1.90 / 2871 / 981 | 6.7 / 2.02 / 1621 / 684 | 4579 \| 6531 \| 0.69 |
| 15, 3, 11 | 12.8 / 1.74 / 2157 / 1423 | 9.8 / 1.66 / 1267 / 813 | 7.7 / 1.86 / 890 / 610 | 1732 \| 2641 \| 0.82 * |

### 1 October - 18 December (read once)

| alive, D, fallback | all | long | short | ordinary same door \$ \| ordinary of equal fall \$ \| ratio |
|---|---|---|---|---|
| 7, 0, 4 | 10.5 / 1.98 / 1717 / 719 | 7.1 / 1.96 / 984 / 365 | 7.4 / 1.99 / 733 / 353 | 1173 \| 1862 \| 0.92 * |
| 7, 0, 11 | 10.5 / 1.96 / 1478 / 719 | 9.8 / 1.97 / 832 / 366 | 9.8 / 1.93 / 645 / 353 | 577 \| 803 \| 1.84 * |
| 7, 1, 4 | 12.8 / 1.85 / 1427 / 680 | 8.6 / 1.74 / 851 / 342 | 9.6 / 1.93 / 576 / 338 | 1173 \| 1862 \| 0.77 * |
| 7, 1, 11 | 12.2 / 1.85 / 1201 / 650 | 8.6 / 1.82 / 682 / 320 | 9.7 / 1.87 / 518 / 329 | 577 \| 803 \| 1.50 * |
| 7, 2, 4 | 8.8 / 1.83 / 1466 / 674 | 11.3 / 1.69 / 785 / 340 | 6.3 / 1.99 / 681 / 333 | 1173 \| 1862 \| 0.79 * |
| 7, 2, 11 | 9.5 / 1.87 / 1198 / 641 | 11.4 / 1.76 / 622 / 325 | 5.5 / 2.01 / 576 / 316 | 577 \| 803 \| 1.49 |
| 7, 3, 4 | 12.3 / 1.81 / 1226 / 717 | 11.7 / 1.73 / 759 / 353 | 9.8 / 1.84 / 466 / 363 | 1173 \| 1862 \| 0.66 * |
| 7, 3, 11 | 11.9 / 1.76 / 992 / 672 | 11.9 / 1.64 / 588 / 322 | 9.5 / 1.86 / 404 / 350 | 577 \| 803 \| 1.24 * |
| 11, 0, 4 | 12.9 / 1.84 / 982 / 682 | 13.5 / 1.94 / 588 / 336 | 12.3 / 1.72 / 394 / 345 | 1173 \| 1862 \| 0.53 * |
| 11, 0, 11 | 14.3 / 1.78 / 738 / 653 | 13.5 / 1.86 / 389 / 313 | 11.5 / 1.72 / 348 / 339 | 577 \| 803 \| 0.92 * |
| 11, 1, 4 | 9.0 / 1.89 / 1360 / 548 | 11.2 / 1.91 / 724 / 269 | 7.8 / 1.87 / 636 / 278 | 1173 \| 1862 \| 0.73 * |
| 11, 1, 11 | 10.6 / 1.87 / 988 / 536 | 10.2 / 1.79 / 464 / 257 | 6.5 / 1.96 / 524 / 279 | 577 \| 803 \| 1.23 * |
| 11, 2, 4 | 15.8 / 2.02 / 1165 / 586 | 17.5 / 2.06 / 626 / 300 | 8.0 / 1.98 / 539 / 286 | 1173 \| 1862 \| 0.63 * |
| 11, 2, 11 | 12.8 / 1.96 / 948 / 528 | 16.8 / 1.89 / 432 / 261 | 8.2 / 2.08 / 516 / 267 | 577 \| 803 \| 1.18 * |
| 11, 3, 4 | 8.4 / 1.98 / 1256 / 557 | 9.4 / 2.02 / 712 / 267 | 8.9 / 1.91 / 544 / 290 | 1173 \| 1862 \| 0.67 * |
| 11, 3, 11 | 10.2 / 1.85 / 995 / 504 | 10.0 / 1.89 / 529 / 235 | 7.0 / 1.81 / 466 / 269 | 577 \| 803 \| 1.24 * |
| 15, 0, 4 | 13.8 / 1.93 / 1137 / 634 | 14.7 / 1.82 / 662 / 320 | 9.5 / 2.03 / 475 / 313 | 1173 \| 1862 \| 0.61 * |
| 15, 0, 11 | 15.4 / 1.82 / 716 / 569 | 15.1 / 1.76 / 416 / 284 | 7.8 / 1.86 / 300 / 284 | 577 \| 803 \| 0.89 * |
| 15, 1, 4 | 8.3 / 2.07 / 1192 / 550 | 8.2 / 2.00 / 738 / 278 | 7.6 / 2.09 / 454 / 271 | 1173 \| 1862 \| 0.64 * |
| 15, 1, 11 | 8.3 / 1.92 / 877 / 469 | 9.2 / 1.83 / 566 / 238 | 5.3 / 1.95 / 311 / 230 | 577 \| 655 \| 1.34 |
| 15, 2, 4 | 11.3 / 2.08 / 1210 / 532 | 10.3 / 1.88 / 722 / 265 | 6.6 / 2.24 / 488 / 266 | 1173 \| 1862 \| 0.65 * |
| 15, 2, 11 | 12.1 / 1.96 / 803 / 465 | 12.4 / 1.79 / 501 / 233 | 4.0 / 2.09 / 302 / 231 | 577 \| 803 \| 1.00 * |
| 15, 3, 4 | 9.1 / 2.30 / 1234 / 536 | 7.9 / 2.05 / 742 / 264 | 7.5 / 2.51 / 492 / 272 | 1173 \| 1862 \| 0.66 * |
| 15, 3, 11 | 9.6 / 2.10 / 852 / 477 | 8.4 / 1.89 / 576 / 223 | 8.7 / 2.15 / 276 / 254 | 577 \| 803 \| 1.06 * |

### Size and point of comparison (D 1, alive 11, fallback 11, February - July)

| size of the send-ahead | its fall % \| $ | ordinary order of the same fall, $ | ratio |
|---|---|---|---|
| x0.24 | 6.6 \| 1 002 | about 1 450 | 0.69 |
| x0.40 | 7.7 \| 1 490 | about 1 730 | 0.86 |
| x0.83 | 8.9 \| 2 404 | about 2 000 | 1.20 |
| x1 | 10.4 \| 2 772 | 2 641 (x4) or 2 270 (x1.5, fall 9.8) | 1.05 or 1.22 |

At small sizes it loses; it leads only near full size, where the deposit has no room for all its lots. The ordinary curve is flat from x1.5 to x4 (fall 9.7 - 10.4 %, 2 270 - 2 641 $), so 0.94 - 1.05 is a tie.

### The wait of the ordinary order by the crowd

A fallback of 11 ms is not the usual one: live, 16 - 290 prints in the 10 ms before gave a wait of about 0, 917 - 1 246 prints 3 - 8 ms. Here the ordinary order waits 4 ms at up to 294 prints and 11 ms above (300 - 900 prints are not measured live). Fall % / risk-reward / $ / lots.

| door by the crowd | February - July | 1 October - 18 December |
|---|---|---|
| ordinary order | 7.9 / 1.79 / 3 168 / 1 091 | 6.4 / 1.96 / 653 / 282 |
| ordinary order x1.5 | 9.9 / 1.81 / 4 381 / 1 087 | 7.2 / 1.97 / 816 / 280 |
| ordinary order x4 (all at 500 $) | 10.4 / 1.82 / 4 961 / 1 087 | 7.5 / 2.07 / 1 026 / 281 |
| send-ahead of this page (D 1, alive 11) | 9.8 / 1.78 / 3 878 / 1 633 | 10.3 / 1.89 / 1 028 / 544 |

The ordinary order makes 3 168 $ here, not 1 732 $: that takes the send-ahead's gain away.

### Form A, the best way to send ahead

**A** = the ordinary order always, plus all levels. **B** = the same, levels only where the 4 % print had over 294 prints in its 10 ms. Chosen on February - July, October - December read once; D 1, alive 11, every order whole. Nothing known at the fill tells a stick only the levels get from one both get, so the rule is not to choose.

| door by the crowd | all | long | short | $ against the ordinary order of equal fall |
|---|---|---|---|---|
| A, February - July | 9.8 / 1.77 / 4 078 / 1 864 | 8.1 / 1.73 / 2 708 / 1 102 | 8.9 / 1.80 / 1 370 / 761 | 0.94 |
| B, February - July | 10.4 / 1.82 / 3 666 / 1 486 | 8.7 / 1.82 / 2 433 / 856 | 8.2 / 1.79 / 1 232 / 631 | 0.75 |
| A, 1 October - 18 December | 9.9 / 1.86 / 1 146 / 588 | 11.2 / 1.90 / 636 / 283 | 9.1 / 1.81 / 510 / 305 | 1.12 * |
| B, 1 October - 18 December | 9.9 / 1.84 / 1 055 / 508 | 11.8 / 1.89 / 553 / 224 | 8.5 / 1.79 / 502 / 285 | 1.03 * |

- Were every wait 11 ms, A makes 9.8 / 1.66 / 2 981 / 1 745 (February - July) and 9.9 / 1.81 / 1 096 / 579 (October - December): 1.20 and 1.37 of the larger order.
- Under the door by the crowd it is a tie: without any one month 0.89 - 0.99 of the x1.5 order's $.
- **Its price is the single stick:** the worst one costs at least 108 | 134 $ (-108 | -134 $) against 25 | 30 $ of the ordinary order, because several whole orders stand on one fall.
- At 20 $ an order the larger ordinary order is the cheaper lever. A earns its place once that order stands at its cap: x1.5 plus the levels is 10.8 / 1.85 / 5 148 / 1 840 against 4 961 $ at 10.4 % (February - July only).
- Alive 7 instead of 11: 9.3 / 4 237 $ (1.03) and 10.7 / 1 379 $ (1.34 *).

### What decides

The alive time counts from the exchange's stamp of the print that made us send to the ms the order can fire: news 2 - 3 ms, then 6 - 8 ms to `NEW`, so 8 - 11 ms. Read the alive 11 rows with D 1; 7 is right only if the exchange fires an order before it stamps `NEW`.

**The one measurement:** the age at which an order first fires = exchange stamp of the touching print minus exchange stamp of the print that made us send. Put the dummy's trigger one step ahead of the price, so that the touch comes 4 - 15 ms after the source print; record for each: fired on that print, fired on a later one, or `-2021`. About 20 touches aged 7 - 11 ms decide: most fired -> 7, most missed -> 11. A trigger 2 % back almost never gives a touch that young.

Commands, on the lot tables already written (glue `tools/p42/tk1129/stop-limit-join.sh`): `xstop join OUT MOMENTS ORD4 ORD11 AHEAD4 AHEAD11 1` writes the forms, `alpha-rows --one-deposit` deals them, `xstop ratio CURVE ROWS OUT` puts each beside the ordinary order made larger to its fall (`looks/src/xjoin.rs`). Rows: `stop-limit/{form-a,form-a-curve,form-a-ratio}.tsv`. The forms were found by the critic (`docs/research/reviews/tk1129-critic-2027-01-02-send-ahead-2.md`).

### Which step takes round 1's gain away (g = 1, D 0, fallback 11, exit 8; $ | fall % | ratio to ordinary of equal fall, February - July)

| step | $ | fall | ratio | October - December |
|---|---|---|---|---|
| round 1: blows only, stick's reference, alive 7 | 2 802 | 10.7 | 1.06 | 1 000 / 9.8 / 1.25 |
| + reference frozen at the send, first fill and cancel (b3), blows only | 2 786 | 11.5 | 1.05 | 878 / 10.9 / 1.09 |
| + falls that never reach 5 % | 2 877 | 11.6 | 1.09 | 912 / 10.9 / 1.14 |
| + later fills of one stick (a) | 3 111 | 11.6 | 1.18 | 1 076 / 10.0 / 1.34 |
| **+ alive 11 instead of 7** | **2 549** | **18.6** | **0.96** | **695 / 14.1 / 0.87** |

The alive time takes it: at D 0 -562 $ and +7 points of fall (D 0 only; D 1: -290 $, fall 10.0 -> 12.8; D 3: +98 $, 11.0 -> 11.7; so -560 to +100 $ and +1 to +7 points). The rolling reference costs -16 $, the extra falls add +91 $, the later fills +234 $. Before these steps, exit 8 instead of 4 already took the send-ahead from 3 805 to 2 802 $ (ordinary 2 022 → 1 732 $), and equal fall by a real larger order leaves +6 %, not the +19 % of the linear scale.

### Whose $ it is (g = 1.9, a, alive 11; lots / $ / fall % / risk-reward)

Each group is summed alone on its own deposit, so groups do not add up. `both` = the send-ahead and the ordinary order filled on the same stick (sends 2 s apart at most); crowd = the coin's prints in (send - 10, send] ms, the send's own ms inside (quiet ≤ 83, middle 84 - 294, crowded > 294). Long and short: `stop-limit/parts-r2.tsv`.

February - July:

| group | D 0, fallback 11 | D 1, fallback 11 | D 0, fallback 4 | D 1, fallback 4 |
|---|---|---|---|---|
| both-ahead | 1090 / 1306 / 10.4 / 1.59 | 1048 / 1335 / 10.7 / 1.51 | 1340 / 3743 / 8.3 / 1.86 | 1336 / 3732 / 8.1 / 1.80 |
| both-ord | 801 / 1552 / 7.4 / 1.56 | 796 / 1552 / 7.4 / 1.55 | 1150 / 4261 / 6.5 / 1.95 | 1147 / 4297 / 6.5 / 1.91 |
| only | 608 / 1576 / 10.2 / 1.83 | 550 / 1545 / 6.9 / 1.86 | 475 / 1327 / 8.0 / 1.81 | 422 / 1206 / 6.8 / 1.87 |
| only-ord | 118 / 229 / 4.6 / 1.65 | 123 / 213 / 5.0 / 1.73 | 144 / 346 / 6.3 / 1.74 | 147 / 266 / 6.8 / 1.80 |
| only-first | 556 / 1419 / 7.7 / 1.70 | 510 / 1545 / 6.6 / 1.81 | 433 / 1215 / 6.5 / 1.74 | 398 / 1170 / 6.6 / 1.81 |
| only-later | 125 / 204 / 7.5 / 1.59 | 102 / 82 / 6.8 / 1.24 | 96 / 92 / 7.9 / 1.35 | 72 / 31 / 7.0 / 1.14 |
| only-quiet | 154 / 505 / 6.1 / 1.68 | 148 / 440 / 6.1 / 1.64 | 138 / 438 / 6.8 / 1.78 | 131 / 367 / 6.1 / 1.69 |
| only-middle | 215 / 820 / 6.1 / 1.99 | 195 / 709 / 6.1 / 1.91 | 175 / 540 / 6.1 / 1.78 | 153 / 430 / 6.1 / 1.62 |
| only-crowd | 264 / 460 / 12.7 / 1.68 | 220 / 477 / 9.3 / 1.81 | 158 / 491 / 4.9 / 1.81 | 142 / 459 / 4.4 / 2.10 |
| first | 1392 / 2374 / 13.2 / 1.67 | 1331 / 2413 / 9.5 / 1.69 | 1590 / 4428 / 8.2 / 1.80 | 1553 / 4578 / 8.6 / 1.90 |
| blow | 1575 / 2558 / 13.8 / 1.66 | 1467 / 2567 / 9.7 / 1.63 | 1751 / 4670 / 10.2 / 1.86 | 1682 / 4734 / 9.8 / 1.84 |
| noblow | 95 / 223 / 5.9 / 2.50 | 79 / 194 / 5.9 / 2.65 | 97 / 223 / 5.9 / 2.49 | 81 / 194 / 5.9 / 2.64 |

1 October - 18 December:

| group | D 0, fallback 11 | D 1, fallback 11 | D 0, fallback 4 | D 1, fallback 4 |
|---|---|---|---|---|
| both-ahead | 326 / 366 / 12.6 / 1.96 | 284 / 495 / 12.0 / 1.95 | 399 / 754 / 12.3 / 1.99 | 367 / 843 / 8.0 / 2.04 |
| both-ord | 236 / 566 / 5.9 / 2.14 | 233 / 557 / 6.3 / 2.14 | 300 / 1157 / 5.0 / 2.18 | 297 / 1097 / 5.2 / 2.14 |
| only | 301 / 431 / 11.4 / 1.53 | 242 / 473 / 8.8 / 1.65 | 261 / 353 / 9.6 / 1.61 | 203 / 515 / 7.7 / 1.78 |
| only-ord | 42 / 76 / 5.5 / 1.67 | 44 / 84 / 5.5 / 1.69 | 45 / 78 / 5.1 / 1.90 | 48 / 123 / 5.1 / 2.08 |
| only-first | 251 / 377 / 9.4 / 1.43 | 213 / 383 / 7.7 / 1.60 | 211 / 470 / 7.2 / 1.62 | 197 / 418 / 7.7 / 1.89 |
| only-later | 103 / 116 / 9.8 / 1.53 | 57 / 237 / 2.1 / 2.13 | 84 / 130 / 9.2 / 1.73 | 50 / 234 / 3.5 / 1.77 |
| only-quiet | 70 / 190 / 4.3 / 1.96 | 64 / 119 / 5.2 / 1.80 | 58 / 189 / 4.1 / 2.16 | 54 / 142 / 4.1 / 2.12 |
| only-middle | 44 / 126 / 2.9 / 2.32 | 34 / 112 / 3.8 / 2.46 | 39 / 61 / 2.8 / 1.85 | 29 / 48 / 3.6 / 1.94 |
| only-crowd | 204 / 169 / 14.1 / 1.22 | 145 / 321 / 7.3 / 1.38 | 168 / 182 / 10.3 / 1.44 | 128 / 345 / 8.9 / 1.88 |
| first | 491 / 740 / 12.0 / 1.74 | 436 / 1009 / 8.4 / 1.97 | 522 / 1112 / 11.8 / 1.86 | 490 / 1298 / 8.2 / 2.02 |
| blow | 645 / 658 / 14.4 / 1.87 | 509 / 882 / 10.2 / 1.86 | 653 / 888 / 13.0 / 1.85 | 541 / 1249 / 9.0 / 1.90 |
| noblow | 31 / 76 / 4.7 / 1.77 | 29 / 73 / 4.7 / 1.73 | 31 / 76 / 4.7 / 1.77 | 29 / 73 / 4.7 / 1.73 |

On the sticks both have, the send-ahead makes LESS (fallback 11, D 0: 1 306 against 1 552 $, fall 10.4 against 7.4); its extra $ is the sticks only it has. No single group carries the extra fall: without the later fills (`first`) the fall is 13.2 against 13.8 at D 0, so no variant without a group is named.

### Orders and the falls that never make a blow (g = 1.9, alive 11)

| span | days | orders | a day | max day | peak in 10 s |
|---|---|---|---|---|---|
| February - July | 181 | 94 053 | 520 | 2 168 | 162 |
| August - September (picture) | 61 | 39 402 | 646 | 5 115 | **758** |
| 1 October - 18 December | 79 | 31 029 | 393 | 2 036 | **533** |

The peak passes 300 orders in 10 s in August, September and October: the count above assumes every order goes out. g = 1 sends about a third (peak 336 a day in February, 37 in 10 s there; all months: `stop-limit/orders-r2.tsv`). Falls that came within 1.9 points of 5 % and never made a blow: 12 888 coin-side sends against 3 549 blows (February - July), 4 226 against 1 355 (October - December). The fills on them are few and pay: 95 lots, 223 $ (February - July), 31 lots, 76 $ (October - December), fall 5.9 | 4.7 %.

Worst stick, $ at full size (alive 11): D 0 -185, D 1 -133, D 2 -147 … -152, D 3 -96 … -97 (alive 7: -122 … -216; alive 15: -108 … -133).

Glue: `tools/p42/tk1129/stop-limit-{r2,eq,ord}.sh`, `stop-limit-md.awk` (layout only); `xstop split | scale | ratio` (`looks/src/xsplit.rs`, `xjoin.rs`). Rows: `stop-limit/{rows-r2,equal-fall-r2,ordinary-larger-r2,parts-r2,orders-r2}.tsv`. Tries: 216 cells on February - July (g 2, rule 3, alive 3, D 6, fallback 2); October - December read for the 36 cells of g 1.9, a.

## The plain form (S1) adds nothing

The stop sent at each new extreme is not alive yet when the bounce comes: **81 - 88 % of version 4's filled lots (February - July) turn within 4 ms of their extreme**. The stop serves 35 % of the sticks (1 249 of 3 553), the slow ones, and they bring 260 $ of the fills' 5 050 $ (P = 7, D = 0, fallback 4 ms, no deposit). On them an 11 ms wait costs about as little as none. No S1 row makes more $ than the ordinary order of the same flights.

## What is measured and what is not

- **D, trigger to the book, in a rush is NOT measured** (the probe: +0 ms, calm, n = 3, `mechanics.md`). D = 2 already takes the gain at 4 ms (5 037 against 4 962 February - July, 1 549 against 1 379 October - December); at 11 ms it keeps 2 682 against 2 022 and 1 067 against 749. D = 11 is the floor: 4 209 | 1 621 $ (fallback 4 | 11) against 4 962 | 2 022.
- The price level is not the gain: control **q** (the ordinary order with its limit on S2's 0.5 % level) makes 4 794 $ at 4 ms and 1 825 $ at 11 ms, under the ordinary order.
- Against the **stored** version 4 (4,4) the best row is +9 % on February - July (5 878 against 5 406) and **-10 % on October - December** (1 630 against 1 804): this reader's fill of the ordinary order is 8 % | 24 % under the stored one (no re-send after a refusal, refusal by the last print, no book). Compare S2 with the «own fill» rows.

## Flying fills (filled more than 1 % past the stick's end), share of filled lots

| arm | Feb-Jul | 1.10-18.12 |
|---|---|---|
| ordinary send, 4 ms \| 11 ms | 25 \| 45 % | 30 \| 49 % |
| S1 (P 7, D 0), fallback 4 \| 11 | 26 \| 45 % | 31 \| 49 % |
| S2 (g 1, C 7, D 0), fallback 4 \| 11 | 38 \| 48 % | 45 \| 51 % |
| S2, D 11, fallback 4 \| 11 | 40 \| 56 % | 52 \| 63 % |
| H-649 (limit standing before the 5 %, F 4, February - December, `exchange-queue.md`) | 47 % | |

S2's flying fills do not lose on February - July (+118 $ of 6 398 $ of fills at D 0, fallback 4), -69 of 1 941 $ on October - December.

Where S2's $ come from (D 0, fallback 4, February - July, lots / $ of fills, no deposit): the ordinary send where no level was alive 838 / 3 883; a reached level 1 147 / 1 679; a level not reached at its trigger that filled before the cancel 261 / 837.

## The rules as counted

- Sticks: version 4's (5 % in 1 s, list or a still long), its life (wave end, 1 s), size (5 $ at the stop, 500 $, the takers who met us), stop, take, colour exit; exit flight 4 or 8 ms. No book, no book shrink. BABYUSDT's broken print of 5 June removed (spec 0.3): it alone gave S2's D = 11 rows +9 000 $.
- Trigger = the level x 1.02 (short x 0.98) by the last price; limit = the level x 1.0005 rounded to the step towards it; refused by the last print at its arrival; filled in a later ms by a print past it with a taker who meets us.
- An order is alive P ms (S1: 7, 15; S2: 7) after the print that sent it; trigger not ahead of the price then = refused (-2021) and, in S2, sent again. S1: the old one dies when the new is taken, one change in 10 ms. S2: of the fired levels the deepest reached stays, the others and every unreached one are cancelled C ms after their arrival in the book; after the first fill no new one; never over 500 $ in a stick's lots.
- No stop alive and touched at the bounce: version 4's own send, F = 4 or 11 ms.
- S2's levels hang on the stick's own reference; a robot has the rolling one. Only falls that became a 5 % blow are read.

**Not counted in round 1** (round 2 counts the orders): the exchange's limits for S2 (conditional orders per falling coin, 300 orders in 10 s, their margin), the cancel's own flight for S1's old order, the number of orders sent.

Tries: S1 12 cells, S2 24, each at two exit flights. g and C were chosen on February - July (they differ by about 2 % in $ at D = 0), October - December read once; g = 1.9 reads higher there (2 132 against 1 630 $) and was not chosen on it. August - September and after 18 December are pictures.

## Item 1: age of the extreme at the bounce

From the first print of the extreme to the first print 2 % back, version 4's stored orders of 4 ms; share (%) at or under the age, ms.

| orders | span | long n: 0 / 4 / 7 / 10 / 15 / 25 | short n: same |
|---|---|---|---|
| filled | Feb-Jul | 929: 47 / 88 / 90 / 90 / 91 / 91 | 586: 41 / 81 / 83 / 84 / 86 / 87 |
| filled | 1.10-18.12 | 255: 61 / 77 / 80 / 82 / 84 / 87 | 244: 67 / 86 / 88 / 89 / 89 / 89 |
| filled | Aug-Sep | 494: 49 / 69 / 71 / 72 / 74 / 76 | 208: 57 / 78 / 81 / 83 / 83 / 84 |
| filled | 19-29.12 | 34: 59 / 85 / 88 / 88 / 88 / 91 | 20: 70 / 85 / 90 / 95 / 95 / 95 |
| sent | Feb-Jul | 2 027: 33 / 66 / 67 / 68 / 69 / 70 | 1 296: 27 / 61 / 63 / 64 / 65 / 66 |
| sent | 1.10-18.12 | 757: 53 / 68 / 71 / 72 / 74 / 76 | 511: 54 / 72 / 73 / 74 / 74 / 76 |
| sent | Aug-Sep | 1 051: 46 / 63 / 65 / 65 / 66 / 69 | 517: 37 / 56 / 59 / 60 / 61 / 62 |
| sent | 19-29.12 | 93: 54 / 73 / 75 / 76 / 76 / 77 | 54: 41 / 67 / 69 / 70 / 70 / 72 |

## How

`looks/src/bin/xstop.rs` (tests `looks/src/xstop_tests.rs`; the tape code it shares with `xent` is `looks/src/xtape.rs`), glue `tools/p42/tk1129/stop-limit*.sh`, srv `/root/tk1129-stop`, one month at a time, no engine pass. Every row, by month too: `stop-limit/rows.tsv`; fills and outcomes: `stop-limit/counts.tsv`; ages: `stop-limit/age.tsv`.

## Tables

### Controls (version 4)

| arm | Feb-Jul all | Feb-Jul long \| short | 1.10-18.12 all | 1.10-18.12 long \| short | pictures: Aug-Sep \| 19-29.12 $ |
|---|---|---|---|---|---|
| stored V4 (4,4) | 6.9 / 2.03 / 5406 / 1479 | 7.1 / 2.01 / 3501 \| 6.1 / 2.05 / 1905 | 5.8 / 2.28 / 1804 / 470 | 4.0 / 2.27 / 992 \| 4.5 / 2.25 / 812 | 1799 \| 216 |
| stored V4 (4,8) | 8.1 / 1.84 / 4793 / 1479 | 8.0 / 1.87 / 3118 \| 7.7 / 1.80 / 1675 | 7.2 / 1.99 / 1482 / 472 | 4.4 / 2.08 / 877 \| 8.4 / 1.89 / 605 | 1542 \| 213 |
| stored V4 (8,8) | 9.4 / 1.72 / 3152 / 1287 | 7.8 / 1.72 / 1954 \| 7.2 / 1.71 / 1198 | 8.1 / 1.87 / 862 / 398 | 4.9 / 2.04 / 590 \| 8.7 / 1.67 / 272 | 952 \| 173 |
| stored V4 (11,8) low | 7.6 / 1.68 / 1332 / 620 | 5.5 / 1.71 / 839 \| 8.5 / 1.63 / 493 | 6.5 / 1.89 / 452 / 200 | 5.5 / 2.22 / 357 \| 6.8 / 1.43 / 95 | 750 \| 41 |
| own fill, ordinary send 4, exit 4 | 7.6 / 2.10 / 4962 / 1292 | 7.5 / 2.12 / 3143 \| 5.5 / 2.06 / 1818 | 4.5 / 2.43 / 1379 / 344 | 3.6 / 2.58 / 800 \| 4.1 / 2.27 / 579 | 1558 \| 152 |
| own fill, ordinary send 4, exit 8 | 8.3 / 1.95 / 4579 / 1292 | 8.3 / 2.00 / 2898 \| 6.8 / 1.86 / 1681 | 5.1 / 2.08 / 1173 / 344 | 4.2 / 2.27 / 729 \| 6.5 / 1.88 / 444 | 1350 \| 160 |
| own fill, ordinary send 11, exit 4 | 7.0 / 1.76 / 2022 / 916 | 5.9 / 1.71 / 1181 \| 5.9 / 1.83 / 842 | 4.0 / 2.22 / 749 / 276 | 7.8 / 2.50 / 460 \| 4.2 / 1.95 / 290 | 767 \| 120 |
| own fill, ordinary send 11, exit 8 | 7.8 / 1.58 / 1732 / 916 | 6.1 / 1.60 / 1018 \| 7.6 / 1.55 / 713 | 5.9 / 1.91 / 577 / 274 | 8.8 / 2.05 / 373 \| 6.5 / 1.73 / 204 | 708 \| 119 |
| q: send 4 on S2's level, exit 4 | 6.6 / 1.96 / 4794 / 1419 | 7.2 / 1.99 / 3192 \| 6.8 / 1.90 / 1602 | 5.3 / 2.30 / 1255 / 390 | 4.5 / 2.37 / 776 \| 4.7 / 2.19 / 479 | 1492 \| 78 |
| q: send 4 on S2's level, exit 8 | 7.1 / 1.79 / 4354 / 1419 | 8.6 / 1.83 / 2914 \| 7.0 / 1.74 / 1440 | 5.4 / 2.10 / 1084 / 390 | 4.4 / 2.26 / 752 \| 7.7 / 1.90 / 332 | 1372 \| 95 |
| q: send 11 on S2's level, exit 4 | 8.8 / 1.67 / 1825 / 1003 | 7.3 / 1.71 / 1164 \| 7.3 / 1.61 / 661 | 5.2 / 2.12 / 748 / 317 | 7.4 / 2.16 / 519 \| 5.0 / 2.00 / 229 | 712 \| 70 |
| q: send 11 on S2's level, exit 8 | 9.0 / 1.59 / 1523 / 1003 | 8.2 / 1.66 / 993 \| 8.3 / 1.49 / 531 | 6.8 / 1.87 / 557 / 314 | 8.0 / 1.95 / 412 \| 8.8 / 1.71 / 145 | 646 \| 81 |

### S2, the chosen cell g = 1, cancel 7 (D = touch to book, F = fallback send, X = exit)

| arm | Feb-Jul all | Feb-Jul long \| short | 1.10-18.12 all | 1.10-18.12 long \| short | pictures: Aug-Sep \| 19-29.12 $ |
|---|---|---|---|---|---|
| D 0, F 4, X 4 | 7.6 / 1.96 / 5878 / 2196 | 7.9 / 1.93 / 3800 \| 6.2 / 2.00 / 2078 | 8.0 / 2.03 / 1630 / 694 | 8.5 / 2.23 / 934 \| 10.2 / 1.83 / 697 | 1715 \| 154 |
| D 0, F 4, X 8 | 10.5 / 1.80 / 4772 / 2192 | 10.9 / 1.86 / 3146 \| 9.3 / 1.70 / 1625 | 9.6 / 1.87 / 1265 / 698 | 9.2 / 1.83 / 763 \| 7.3 / 1.89 / 502 | 1388 \| 128 |
| D 0, F 11, X 4 | 8.0 / 1.82 / 3805 / 1904 | 8.0 / 1.71 / 2347 \| 7.0 / 1.98 / 1458 | 9.4 / 1.96 / 1253 / 652 | 10.4 / 2.10 / 695 \| 9.7 / 1.83 / 558 | 1147 \| 142 |
| D 0, F 11, X 8 | 10.7 / 1.61 / 2802 / 1908 | 9.3 / 1.60 / 1725 \| 9.5 / 1.62 / 1077 | 9.8 / 1.75 / 1000 / 654 | 10.4 / 1.59 / 539 \| 4.4 / 1.96 / 461 | 1025 \| 105 |
| D 2, F 4, X 4 | 8.0 / 1.96 / 5037 / 2001 | 8.3 / 1.90 / 3258 \| 7.6 / 2.05 / 1779 | 7.6 / 2.27 / 1549 / 666 | 8.7 / 2.40 / 858 \| 8.4 / 2.14 / 691 | 1763 \| 176 |
| D 2, F 4, X 8 | 9.4 / 1.81 / 4259 / 2002 | 10.1 / 1.82 / 2810 \| 9.7 / 1.80 / 1449 | 10.2 / 2.11 / 1100 / 670 | 11.1 / 2.05 / 645 \| 7.8 / 2.16 / 454 | 1352 \| 151 |
| D 2, F 11, X 4 | 11.2 / 1.76 / 2682 / 1714 | 11.6 / 1.64 / 1625 \| 9.2 / 1.95 / 1058 | 8.7 / 2.12 / 1067 / 613 | 9.3 / 2.17 / 559 \| 5.1 / 2.09 / 508 | 1126 \| 175 |
| D 2, F 11, X 8 | 10.2 / 1.61 / 2127 / 1721 | 12.0 / 1.58 / 1309 \| 9.3 / 1.66 / 818 | 11.2 / 2.00 / 686 / 616 | 11.6 / 1.91 / 385 \| 5.7 / 2.11 / 302 | 840 \| 126 |
| D 11, F 4, X 4 | 8.7 / 2.02 / 4209 / 1640 | 6.7 / 1.98 / 2676 \| 8.3 / 2.07 / 1533 | 6.4 / 2.15 / 1382 / 516 | 5.7 / 2.20 / 798 \| 4.4 / 2.07 / 584 | 1463 \| 31 |
| D 11, F 4, X 8 | 8.8 / 1.86 / 3652 / 1642 | 8.1 / 1.86 / 2341 \| 8.4 / 1.86 / 1311 | 6.4 / 2.08 / 1169 / 519 | 6.2 / 2.24 / 745 \| 5.2 / 1.87 / 424 | 1167 \| 55 |
| D 11, F 11, X 4 | 10.8 / 1.72 / 1621 / 1435 | 9.2 / 1.61 / 902 \| 8.8 / 1.90 / 720 | 7.7 / 2.06 / 866 / 480 | 10.5 / 2.26 / 525 \| 6.0 / 1.86 / 342 | 844 \| 0 |
| D 11, F 11, X 8 | 11.8 / 1.60 / 1295 / 1440 | 12.0 / 1.56 / 732 \| 8.6 / 1.66 / 563 | 7.8 / 1.87 / 655 / 486 | 10.7 / 1.99 / 417 \| 5.8 / 1.74 / 238 | 778 \| 8 |

### S2, the other cells at X = 4 (g / cancel)

| D, F | g1 C7 | g1 C15 | g1.9 C7 | g1.9 C15 |
|---|---|---|---|---|
| D 0, F 4, Feb-Jul | 7.6 / 1.96 / 5878 | 7.6 / 1.94 / 5845 | 7.8 / 2.01 / 5754 | 8.1 / 1.99 / 5755 |
| D 0, F 4, Oct-Dec | 8.0 / 2.03 / 1630 | 8.0 / 2.05 / 1687 | 7.0 / 1.98 / 2132 | 7.4 / 1.98 / 2131 |
| D 0, F 11, Feb-Jul | 8.0 / 1.82 / 3805 | 8.0 / 1.80 / 3781 | 8.4 / 1.80 / 3780 | 8.5 / 1.78 / 3767 |
| D 0, F 11, Oct-Dec | 9.4 / 1.96 / 1253 | 9.4 / 1.96 / 1267 | 7.0 / 1.92 / 1764 | 7.4 / 1.88 / 1714 |
| D 2, F 4, Feb-Jul | 8.0 / 1.96 / 5037 | 8.0 / 1.96 / 5166 | 9.2 / 1.98 / 5130 | 9.2 / 1.97 / 5171 |
| D 2, F 4, Oct-Dec | 7.6 / 2.27 / 1549 | 7.6 / 2.25 / 1559 | 7.5 / 2.00 / 1696 | 7.7 / 1.98 / 1714 |
| D 2, F 11, Feb-Jul | 11.2 / 1.76 / 2682 | 11.4 / 1.76 / 2798 | 9.6 / 1.72 / 2906 | 9.9 / 1.71 / 2930 |
| D 2, F 11, Oct-Dec | 8.7 / 2.12 / 1067 | 8.7 / 2.09 / 1056 | 8.5 / 1.98 / 1326 | 8.5 / 1.97 / 1319 |
| D 11, F 4, Feb-Jul | 8.7 / 2.02 / 4209 | 9.0 / 2.00 / 4228 | 8.2 / 1.97 / 3994 | 8.1 / 1.90 / 4051 |
| D 11, F 4, Oct-Dec | 6.4 / 2.15 / 1382 | 6.7 / 2.12 / 1389 | 5.3 / 2.07 / 1552 | 5.6 / 2.05 / 1560 |
| D 11, F 11, Feb-Jul | 10.8 / 1.72 / 1621 | 10.5 / 1.70 / 1610 | 10.1 / 1.71 / 1609 | 9.7 / 1.66 / 1617 |
| D 11, F 11, Oct-Dec | 7.7 / 2.06 / 866 | 7.7 / 2.00 / 825 | 7.0 / 1.96 / 1049 | 7.0 / 1.93 / 1038 |

### S1, the plain form (P = alive after the print)

| P, D, F, X | Feb-Jul all | long \| short | 1.10-18.12 all | long \| short |
|---|---|---|---|---|
| 7, 0, 4, 4 | 7.5 / 2.06 / 4865 / 1314 | 7.5 / 2.06 / 3084 \| 5.2 / 2.05 / 1781 | 4.5 / 2.28 / 1260 / 347 | 6.9 / 2.29 / 715 \| 4.1 / 2.24 / 546 |
| 7, 0, 4, 8 | 8.3 / 1.87 / 4344 / 1315 | 8.3 / 1.93 / 2770 \| 6.5 / 1.78 / 1574 | 5.0 / 1.96 / 1064 / 347 | 7.4 / 2.02 / 644 \| 6.5 / 1.88 / 420 |
| 7, 0, 11, 4 | 6.8 / 1.70 / 1937 / 945 | 6.5 / 1.63 / 1122 \| 6.0 / 1.79 / 814 | 5.9 / 2.12 / 731 / 288 | 12.0 / 2.29 / 460 \| 4.2 / 1.91 / 271 |
| 7, 0, 11, 8 | 8.1 / 1.49 / 1538 / 945 | 7.0 / 1.48 / 900 \| 7.6 / 1.51 / 638 | 6.5 / 1.88 / 581 / 287 | 10.6 / 1.98 / 378 \| 6.4 / 1.74 / 203 |
| 7, 2, 4, 4 | 6.7 / 2.04 / 4855 / 1304 | 6.5 / 2.05 / 3090 \| 5.2 / 2.01 / 1765 | 4.5 / 2.36 / 1248 / 340 | 3.6 / 2.49 / 714 \| 4.8 / 2.23 / 534 |
| 7, 2, 4, 8 | 8.0 / 1.85 / 4267 / 1305 | 8.2 / 1.91 / 2725 \| 6.5 / 1.75 / 1542 | 5.0 / 2.07 / 1066 / 340 | 4.2 / 2.22 / 652 \| 6.5 / 1.91 / 414 |
| 7, 2, 11, 4 | 6.9 / 1.66 / 1887 / 935 | 6.2 / 1.61 / 1090 \| 5.9 / 1.75 / 797 | 4.6 / 2.19 / 706 / 278 | 9.2 / 2.48 / 454 \| 4.2 / 1.89 / 252 |
| 7, 2, 11, 8 | 8.3 / 1.48 / 1447 / 936 | 6.1 / 1.48 / 855 \| 7.6 / 1.48 / 592 | 5.9 / 1.91 / 547 / 278 | 8.7 / 2.04 / 367 \| 6.9 / 1.73 / 180 |
| 7, 11, 4, 4 | 7.5 / 2.08 / 4839 / 1290 | 7.5 / 2.11 / 3069 \| 5.0 / 2.02 / 1770 | 4.5 / 2.29 / 1229 / 342 | 6.6 / 2.35 / 691 \| 4.1 / 2.22 / 537 |
| 7, 11, 4, 8 | 8.3 / 1.94 / 4452 / 1290 | 8.3 / 1.98 / 2809 \| 5.8 / 1.88 / 1643 | 5.0 / 2.01 / 1027 / 342 | 7.4 / 2.11 / 613 \| 6.5 / 1.89 / 414 |
| 7, 11, 11, 4 | 7.3 / 1.73 / 1872 / 922 | 6.7 / 1.69 / 1085 \| 5.8 / 1.80 / 787 | 4.9 / 2.15 / 683 / 280 | 11.2 / 2.36 / 428 \| 4.3 / 1.91 / 256 |
| 7, 11, 11, 8 | 8.4 / 1.58 / 1596 / 922 | 6.0 / 1.60 / 950 \| 7.6 / 1.56 / 646 | 6.1 / 1.93 / 536 / 280 | 10.7 / 2.08 / 352 \| 6.5 / 1.74 / 184 |
| 15, 0, 4, 4 | 7.5 / 2.06 / 4918 / 1310 | 7.5 / 2.05 / 3103 \| 5.7 / 2.06 / 1815 | 4.8 / 2.40 / 1372 / 350 | 3.6 / 2.59 / 810 \| 4.1 / 2.19 / 562 |
| 15, 0, 4, 8 | 8.3 / 1.91 / 4462 / 1310 | 8.3 / 1.93 / 2800 \| 6.4 / 1.89 / 1662 | 6.0 / 2.06 / 1172 / 350 | 4.2 / 2.26 / 750 \| 6.5 / 1.84 / 423 |
| 15, 0, 11, 4 | 7.0 / 1.71 / 1932 / 936 | 5.5 / 1.66 / 1122 \| 5.9 / 1.79 / 809 | 4.7 / 2.15 / 727 / 282 | 7.2 / 2.52 / 472 \| 4.2 / 1.79 / 256 |
| 15, 0, 11, 8 | 8.0 / 1.51 / 1554 / 936 | 5.9 / 1.51 / 891 \| 7.6 / 1.52 / 663 | 5.9 / 1.87 / 579 / 282 | 5.9 / 2.13 / 404 \| 6.9 / 1.59 / 175 |
| 15, 2, 4, 4 | 6.7 / 2.06 / 4928 / 1298 | 6.5 / 2.06 / 3128 \| 5.7 / 2.05 / 1800 | 4.3 / 2.40 / 1345 / 344 | 3.6 / 2.52 / 781 \| 4.1 / 2.26 / 564 |
| 15, 2, 4, 8 | 7.9 / 1.91 / 4435 / 1298 | 8.1 / 1.92 / 2794 \| 6.4 / 1.88 / 1640 | 5.5 / 2.07 / 1145 / 344 | 4.2 / 2.22 / 717 \| 6.5 / 1.90 / 428 |
| 15, 2, 11, 4 | 7.0 / 1.70 / 1911 / 924 | 6.2 / 1.64 / 1106 \| 6.0 / 1.78 / 805 | 4.0 / 2.16 / 730 / 276 | 7.8 / 2.34 / 439 \| 4.2 / 1.98 / 291 |
| 15, 2, 11, 8 | 8.0 / 1.51 / 1548 / 924 | 6.0 / 1.51 / 904 \| 7.6 / 1.51 / 644 | 5.9 / 1.87 / 573 / 275 | 8.8 / 1.93 / 361 \| 6.5 / 1.78 / 212 |
| 15, 11, 4, 4 | 7.5 / 2.09 / 4955 / 1296 | 7.5 / 2.11 / 3130 \| 5.3 / 2.06 / 1824 | 4.5 / 2.39 / 1349 / 346 | 3.6 / 2.55 / 786 \| 4.1 / 2.23 / 563 |
| 15, 11, 4, 8 | 8.3 / 1.93 / 4511 / 1295 | 8.3 / 1.97 / 2847 \| 6.6 / 1.87 / 1664 | 6.2 / 1.99 / 1101 / 351 | 4.2 / 2.24 / 693 \| 6.5 / 1.77 / 408 |
| 15, 11, 11, 4 | 7.0 / 1.74 / 1955 / 922 | 6.0 / 1.71 / 1148 \| 5.9 / 1.79 / 807 | 4.0 / 2.16 / 737 / 279 | 7.8 / 2.41 / 446 \| 4.2 / 1.93 / 291 |
| 15, 11, 11, 8 | 8.0 / 1.56 / 1635 / 921 | 5.9 / 1.59 / 970 \| 7.6 / 1.52 / 665 | 6.5 / 1.80 / 532 / 282 | 8.8 / 1.98 / 352 \| 6.5 / 1.60 / 179 |

### Months (fall % / risk-reward / $)

| month | S2 D0 F4 X4 | ordinary 4, X4 | stored (4,4) | S2 D0 F11 X8 | ordinary 11, X8 | stored (11,8) low |
|---|---|---|---|---|---|---|
| 02 | 6.4 / 1.71 / 330 | 4.6 / 2.13 / 325 | 5.0 / 1.86 / 313 | 6.7 / 1.56 / 210 | 5.8 / 1.87 / 194 | 3.1 / 1.89 / 170 |
| 03 | 7.6 / 1.92 / 520 | 4.8 / 2.09 / 444 | 4.9 / 2.20 / 546 | 7.9 / 1.46 / 218 | 7.6 / 1.51 / 148 | 7.5 / 1.34 / 34 |
| 04 | 6.9 / 2.05 / 1597 | 4.2 / 2.10 / 1359 | 4.9 / 2.01 / 1574 | 10.7 / 1.78 / 923 | 7.4 / 1.54 / 595 | 6.0 / 1.71 / 495 |
| 05 | 3.7 / 2.32 / 1350 | 3.2 / 2.01 / 983 | 3.2 / 2.02 / 1028 | 5.1 / 1.78 / 736 | 5.2 / 1.47 / 269 | 4.2 / 1.56 / 246 |
| 06 | 6.3 / 1.77 / 1399 | 4.8 / 2.01 / 1259 | 4.8 / 1.95 / 1274 | 10.5 / 1.31 / 423 | 7.7 / 1.43 / 359 | 7.3 / 1.48 / 284 |
| 07 | 7.5 / 1.98 / 681 | 7.6 / 2.19 / 591 | 6.9 / 2.06 / 660 | 7.2 / 1.59 / 294 | 6.2 / 1.81 / 167 | 7.2 / 1.67 / 90 |
| 08 | 5.9 / 1.86 / 1063 | 5.0 / 2.15 / 877 | 5.0 / 2.18 / 1010 | 8.0 / 1.60 / 658 | 6.8 / 1.76 / 444 | 6.1 / 2.01 / 426 |
| 09 | 10.7 / 1.66 / 652 | 4.7 / 2.03 / 681 | 4.8 / 1.91 / 774 | 12.0 / 1.39 / 367 | 7.7 / 1.70 / 264 | 4.8 / 1.72 / 323 |
| 10 | 8.0 / 2.08 / 774 | 4.5 / 2.55 / 722 | 3.7 / 2.50 / 1038 | 9.8 / 1.92 / 520 | 5.0 / 2.11 / 305 | 5.0 / 2.14 / 285 |
| 11 | 4.0 / 2.13 / 432 | 3.3 / 3.11 / 378 | 3.3 / 2.70 / 458 | 6.2 / 1.59 / 247 | 3.0 / 1.94 / 146 | 2.3 / 1.72 / 80 |
| 12 | 5.8 / 1.89 / 424 | 3.4 / 1.92 / 278 | 5.8 / 1.69 / 308 | 9.7 / 1.59 / 233 | 5.9 / 1.61 / 126 | 6.5 / 1.56 / 87 |
| 12 (19-29) | 4.6 / 1.69 / 154 | 2.2 / 2.52 / 152 | 3.7 / 2.20 / 216 | 3.7 / 1.79 / 105 | 2.3 / 1.73 / 119 | 3.0 / 1.43 / 41 |
