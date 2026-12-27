# TK-1125 critic: the assembly of the levers in one deposit (H-616)

Read: `kb/task/TK-1125/assembly.md` @ b18915cc4 with its tables, `looks/src/assembly/`, `looks/src/riskset/`, `looks/src/longline/still.rs`. Own count: the page's reader with one more output, a line a lot (fills, walked exits, marks before the send, every take and limit), then my own deposit over it. Gate: twenty rows of the page, at 4 and 8 ms, come out to the dollar on both ranges. No engine run, no closed day. Lots, scripts and the reader's patch: srv `/data/tk1125/assembly-critic/`.

**FIX, 12 texts. The best working set is real as a set: A3. It is the one to freeze, at its own size (x 1).** One 500 $ deposit a grid, 4 ms:

| $ / largest fall | February - July | October - 18 December |
|---|---|---|
| live | 2 102 / 68 | 954 / 52 |
| **A3 as is** | **4 404 / 46** | **1 383 / 27** |
| less live, bands by 3-day blocks | +2 302 [1 824 .. 2 806] | +429 [140 .. 744] |
| A3, every exact touch filled for the order at the extreme (live then 2 721 / 62, 984 / 52) | 4 501 / 46 | 1 423 / 27 |
| A3 at 8 ms (live 1 389 / 82, 520 / 52) | 2 619 / 63 | 901 / 34 |
| less live | +1 229 [893 .. 1 597] | +381 [119 .. 692] |
| A3 at x 1.5: live's fall, on closed $ and with open lots marked | 6 435 / 68 | 1 949 / 40 |
| **my deflated reading: every lever worth half** | 3 219 / 50 | 1 158 / 34 |
| the same at live's fall, straight line | 4 357 = 2.1 x live | 1 761 = 1.8 x |

Why it works: three different places are repaired. The still line brings new lots on other coins, the near limit catches turns before the extreme, the half taken at 2.5 % and the size by the book take the fall off.
**The caveat that decides: without the line the set does not earn more than live on October - December** (+48 [-119 .. 210] $, at half the fall). The line's trading waits for the owner's word, and it carries 1 606 of 4 404 and 381 of 1 383 $.
**What to try next:** one reading of A3 and of the owner's row S2 on unread days, with the marks of section 9 written first.

Scope vs owner words: «напоминаю что мы ищем взлом а не опровержение предыдущей версии» - the best set stands first, live is the ruler. «оч сильно изучи… поверхностные выводы ложно положительные ложноотрицательные не нужны» - both kinds are listed below with numbers. «в общем держим правило шага цены не двигаем верно?» - A3 keeps his list by the step as it is; Ke moves it, so Ke is not in the set to freeze.
Speed first: one light reader at 2 threads over stored lots, about 13 min a pair of cells, no lock; one pass was lost to an 8 GB memory ceiling after 37 min and was run again in pairs. Every sum over the lots is under 30 s.
Drop basis: 7 conditions, 6 checked as detectors, 1 only label. Checked: the 1 s life of the order, the size by the book, the still border, the 500 $ ceiling, the list by the step (Ke against it), the refused send. Label: lots of 1 February out (15 $ of live).
False positive: AM on A4 «is the best row at live's fall» by 6 and 5 %; at A3's own fall it is +189 and -176 $. The near limit's +220 $ at live's fall on October - December is +12 $ if every touch fills live's order too.
False negative: «the days are seen: not a forecast» undersells the set: of 2 496 sets of these levers 99 % beat live at its fall on both ranges, and the pick of either range makes 2.2 and 3.0 x live on the other.

Axes: "A3 beats live" = holds on both ranges, on four price rules, on both fill rules, at 8 ms, by blocks and by coins. "AM and Ke are worth adding" = not shown. "The near limit pays" = February - July holds on both fill rules, October - December only on the strict one. "x 1.5 has live's fall" = holds, open lots too.

## 1. One deposit

- **The deposit is one.** One stick never gives two lots: the near limit stands in place of live's, list and line exclude each other by the coin's step. Lots opened beside another lot of the same coin: 5 and 4 a grid, all of another stick. The ceiling holds: the most out at once is 487 and 496 $ of 500. Nothing is reinvested: the size comes from the stop and the book, never from what was earned.
- **«No lot is dropped» is true of refused sends, not of the deposit.** It has no room for 23 and 24 lots a grid in A3 (S2: 32 and 35; live 8 and 7). Alone they are worth -15 and +58 $, so nothing hides there.
- **But the ceiling itself is a safeguard the robot must have.** On 4 December, 22:46 - 22:48 UTC, the whole market shook: with the still border at 15 % 53 lots a grid of S2 fill in three minutes and the deposit has room for 24. Without the ceiling 2 066 $ stand at once and the fall is 110 $ instead of 57. At the page's 10 % it does not matter (A3 without any ceiling 4 389 / 50 and 1 442 / 27). A resting order is not cancelled by our deposit rule: 6 of the 23 lots on February - July filled within 8 ms of the last one, before anybody could cancel. Taken over the ceiling they change 1 $ and 4 $ of fall.
- **The page's fall is of closed $.** With every open lot marked at every print:

| largest fall, closed / open lots marked | live | A2 | A3 | AM on A4 | A3 less the line |
|---|---|---|---|---|---|
| February - July | 68 / 74 | 48 / 51 | 46 / 50 | 47 / 49 | 46 / 49 |
| October - December | 52 / 53 | 29 / 38 | 27 / 37 | 32 / 37 | 23 / 26 |

  On October - December A3 is 39 % deeper than the page says, live 1 %. At x 1.5 it is 74 and 55 against live's 74 and 53: the claim «the same fall allows x 1.5» holds, with nothing to spare.
- **x 1.5 on days drawn again** (3-day blocks, 500 draws): deeper than live in 30 % of the draws on February - July, 5 % on October - December. x 2: 7 255 / 77 and 2 180 / 48, two thirds of the lots at the 500 $ ceiling.

## 2. The near limit

Its rule is live's: a print a full step beyond its own price. The doubt is live's missing fills, so both worlds are counted by lots, on the list and on the line.

| near limit's share inside the set, $ | February - July | October - December |
|---|---|---|
| A3 less A2, a touch never fills | +997 [756 .. 1 262] | +100 [4 .. 198] |
| A3 less A2, every touch fills both | +269 [138 .. 404] | +10 [-73 .. 88] |
| of it the list / the line | +242 [120 .. 371] / +27 [-26 .. 82] | +18 [-43 .. 79] / -7 [-52 .. 37] |
| without the line, never / always | +774 [564 .. 995] / +242 [120 .. 371] | +43 [-22 .. 110] / +18 [-43 .. 79] |

- **The set does not hang on this question, only the lever's share does.** If touches fill, A2 makes 4 232 / 46 and 1 413 / 29 with live's own order, A3 4 501 / 46 and 1 423 / 27. If they do not, A3 makes 4 404 and 1 383. The near limit gives the same money without knowing the answer: that is the reason to keep it.
- New sticks: 176 a grid, 1 104 $ (98 of them, 683 $, are touches at the extreme) and 30, 161 $ (15, 78 $). The worse price costs 96 and 37 $ on the shared ones.
- **Refused sends:** 98 and 61 lots a grid of A3 came after one, 270 and 274 $. So 6 % and 20 % of the set rest on the second send 4 ms later. A2 has 128 and 204 $ there.
- **Is there enough printed for our size?** Beyond our price, by takers of the other side, within 10 ms of the fill, less than our own size: 5 and 7 % of the lots, 196 and 113 $. Those would be filled in part; the page takes them whole.
- 8 ms of a fast answer matter as for live: 76 % and 69 % of A3's $ come in the first 8 ms after the order's arrival.

## 3. The limit at the stop

| $ against the same set sold at market | February - July | October - December |
|---|---|---|
| the page's rule | +128 [29 .. 231] | +84 [50 .. 123] |
| first ms after the arrival left out | +126 [27 .. 229] | +80 [48 .. 119] |
| that and ten times our $ asked | +49 [-49 .. 149] | +71 [37 .. 111] |
| a mere touch counts | +140 [43 .. 241] | +84 [51 .. 125] |
| without the line, the page's rule | +54 [-16 .. 132] | +62 [36 .. 91] |

- **Touches do not carry it.** Of 584 and 180 stops a grid the limit is asked in 190 and 61; the rest already sell at the stop price or better. Whole in time: 134 and 47; counting touches 136 and 47. Not a coin in time: 43 and 10.
- The price after 100 ms is the book walked at that ms: the late lots lose about 56 and 13 $ more than market at once, the timely ones save about 174 and 95.
- **The 4 ms are on every leg:** the crossing is seen, the limit arrives 4 ms later, the market order leaves at 100 ms and is walked 4 ms after that; the half take stands no earlier than fill + 8 ms.
- On February - July the lever's gain is mostly the line's own stops (+74 of +128 $).
- **At 8 ms the limit makes the worst lot deeper:** A3 -32 and -25 $, live -20 and -19. The $ still gain (A3 without it 2 354 / 67 and 856 / 30 on the page), but a slow stop order pays its 100 ms in a hole.

## 4. The still line, and the best set without it

- **It is the largest part and it is not one lucky border.** All 25 pairs of window (1, 2, 4, 8, 24 hours) and border (5 .. 30 %) under A3 beat live at its fall on both ranges: 4 360 .. 6 506 and 1 477 .. 2 937 $, each range at its own size.
- Alone inside S2: 387 and 83 lots a grid, 3.9 $ a lot on both ranges, won 66 and 64 %, 159 and 55 coins, own fall 38 and 24.
- **Without the line there are two sets, and they answer different wishes:**

| without the line, $ / fall | February - July | October - December | less live, February - July | October - December |
|---|---|---|---|---|
| near limit + limit at the stop, live's size (more $ at live's fall) | 3 133 / 67 | 1 125 / 52 | +1 031 [749 .. 1 319] | **+171 [99 .. 247]** |
| the same if touches fill live | 3 133 / 67 | 1 125 / 52 | +413 [231 .. 604] | +141 [77 .. 208] |
| A3 less the line (live's $ at half the fall) | 2 798 / 46 | 1 002 / 23 | +696 [386 .. 1 028] | +48 [-119 .. 210] |
| the same if touches fill live | 2 798 / 46 | 1 002 / 23 | +77 [-229 .. 393] | +18 [-154 .. 183] |
| A4 less the line | 3 134 / 46 | 1 095 / 23 | +1 032 [624 .. 1 457] | +141 [-63 .. 343] |

  The first is the only one whose $ stay above live's on both ranges and both fill rules. At live's fall the risk set makes more of it: A3 less the line 4 090 and 1 443, A4 less the line 4 598 and 1 578, the first set 3 163 and 1 136.

## 5. Look-ahead

None found in A3.

| what | known when |
|---|---|
| still 4 hours | whole minutes before the stick's own minute; 40 lots a grid of February - July are read from ticks (coins without minute bars, 117 $); one lot has a flat window |
| $ in the book between the extreme and the stop | the book before the send; **122 and 35 lots a grid have no book and keep full size: 455 and 162 $** |
| the step (list or line) | the day before |
| the coarsened step (Ke, not in A3) | the evening before; October carries February - July |
| the half at 2.5 %, the two thirds, 1.5 R | from our own fill and our own stop; stand from fill + 8 ms |
| the 1 s life | our own clock |

The lots without a book: the engine would have a book there. By the mean of the lots that have one the size falls to 0.90 and 0.96, so at most some 45 and 6 $.

## 6. The choice, deflated

I counted 2 496 sets a range, each dealt into the deposit: near limit, limit at the stop, take (none, half, split), size by the book, 1 s life, Ke, line (none, or 5 windows by 5 borders). $ at live's fall, each range at its own size, straight line (live 2 102 and 954).

| | picked on February - July, read on October - December | picked on October - December, read on February - July |
|---|---|---|
| all 2 496 | 2 097 (best there 3 059, median 1 594) | 6 374 (best there 7 807, median 4 548) |
| mean of the first 20 | 1 715, the worst of them 1 241 | 6 114, worst 4 616 |
| the 96 without the line | 1 707 | 4 630 |
| the 52 of the owner's kind: no risk set, no limit at the stop, no take, his list | 1 443 | 5 472 |

- The pick keeps 2.2 and 3.0 x live on the range it has not seen. A3 stands 195th and 17th, AM on A4 122nd and 73rd of 2 496. Both are well inside the good crowd and neither is a peak.
- **What this cannot take out:** the ideas themselves came from these same days. For that I halve them.

| every lever worth half (the books of the set with it and without it, half a size each), $ / fall | February - July | October - December |
|---|---|---|
| A3 in full | 4 404 / 46 | 1 383 / 27 |
| only the near limit halved | 3 905 / 47 | 1 334 / 28 |
| only the line halved | 3 601 / 46 | 1 193 / 23 |
| only the limit at the stop halved | 4 340 / 45 | 1 342 / 29 |
| only the risk set halved | 4 555 / 52 | 1 423 / 35 |
| **all halved** | **3 219 / 50** | **1 158 / 34** |
| all halved, 8 ms (live 1 389 / 82, 520 / 52) | 1 955 / 70 | 700 / 31 |
| all halved and no line at all | 2 500 / 56 | 994 / 34 |

- **Lever by lever** (median over the pairs of sets, $ at live's fall, February - July / October - December; share of pairs where it helps):

| lever | gain | helps in |
|---|---|---|
| still line, 4 hours 10 % | +1 588 / +243 | 100 / 89 % |
| near limit, strict fill | +1 540 / +139 | 100 / 94 % |
| half taken at 2.5 % | +997 / +217 | 100 / 81 % |
| limit at the stop | +255 / +313 | 74 / 100 % |
| Ke | +314 / +101 | 89 / 61 % |
| size by the book | -120 / +256 | 22 / 86 % |
| order lives 1 s | +93 / +180 | 60 / 65 % |
| split by side against the half | +210 / -1 | 92 / 47 % |

  **The size by the book is an October - December lever:** without it A3 makes 4 667 / 51 and 1 351 / 38. The half take is the February - July one: without it 4 406 / 55 and 1 395 / 31. Neither earns $, both cut the fall. They stay as the answer to «ну и если у нас 5% стоп у нас должна быть сниженная позиция при этом».

- **Slices of A3, $:**

| | February - July | October - December |
|---|---|---|
| long less live | +1 941 [1 513 .. 2 394] | +289 [-3 .. 603] |
| short less live | +361 [122 .. 602] | +140 [-11 .. 294] |
| by coins | +2 302 [1 715 .. 2 924], 132 up, 66 down | +429 [149 .. 729], 58 up, 38 down |
| months, A3 / live | 259/88, 472/38, 1 142/653, 788/461, 1 058/520, 685/343 | 706/569, 401/271, 276/114 |
| without the 3 / 10 best coins (live 1 580 / 832; 565 / 230) | 3 900 / 3 014 | 1 031 / 578 |
| without the 10 best trades a grid (live 1 742; 682) | 4 157 | 1 162 |
| SIRENUSDT alone (live +6 / 79) | +118 / 29 | +14 |
| without SIRENUSDT (live 2 114 / 67; 954 / 52) | 4 286 / 46 | 1 365 / 32 |

  Each side alone is not told from zero on October - December, both together are.

## 7. Which set to freeze, and the size

| as is, against A3, $ | February - July | October - December |
|---|---|---|
| split by side on A3 (AM) | +26 [-50 .. 95] | +8 [-23 .. 42] |
| Ke on A3 (A4) | +234 [17 .. 493], 187 of it in April | +52 [-37 .. 163], 52 of it in November |
| both (AM on A4) | +244 [10 .. 517] | +71 [-40 .. 213] |
| both, brought to A3's own fall | +189 | -176 |
| at 8 ms: split / Ke / both | -4 [-84 .. 68] / +108 [-72 .. 333] / +107 [-88 .. 333] | **-27 [-48 .. -6]** / +31 [-45 .. 122] / +19 [-74 .. 127] |

- **Freeze A3.** The split is nothing, at 8 ms on October - December less than nothing. Ke adds 120 and 48 lots a grid, most of its $ in one month of each range, and it widens the owner's list by the step, which he holds. Beside the line it adds less than without it (+234 against +336 $). Print AM on A4 beside it, not in its place.
- **What exactly to freeze (A3):** the list by the step of the day before, both sides, one limit 0.05 % short of the extreme, taken away after 1 s; size x min(1, $ in the book between the extreme and the stop / 35 425 long, 50 067 short), full size without a book; half taken at 2.5 % from fill + 8 ms; the rest on the colour. Beside it a long on a coin outside the list whose minute closes of the last 240 minutes stay within 10 %, the same limit, full size, whole to the colour. Both: at the stop a limit at the stop price for 100 ms, then market. 500 $ a grid at most, in the order of the fills.
- **Size x 1.** The reading on new days is the same at any size, and x 1 needs no argument about the fall. x 1.5 is live's fall and no less (section 1); its worst lot is -36 $ against live's -24, a third of its lots stand at the 500 $ ceiling. It is the step after the reading, not before.

## 8. The price of the market exits

| $ / fall, A3 less live with its band | February - July: live, A3 | gain | October - December: live, A3 | gain |
|---|---|---|---|---|
| the usual ruler (the page's) | 2 102 / 68, 4 404 / 46 | +2 302 [1 824 .. 2 806] | 954 / 52, 1 383 / 27 | +429 [140 .. 744] |
| by the order's arrival | 2 240 / 67, 4 496 / 45 | +2 256 [1 781 .. 2 761] | 997 / 51, 1 416 / 23 | +419 [123 .. 750] |
| never better than the exit's own print | 2 617 / 53, 4 883 / 37 | +2 266 [1 802 .. 2 749] | 1 215 / 37, 1 579 / 19 | +363 [76 .. 682] |
| the engine's print | 2 910 / 52, 5 102 / 35 | +2 192 [1 723 .. 2 678] | 1 310 / 34, 1 673 / 18 | +363 [73 .. 691] |

The gain moves by 5 % and 15 % between the hardest and the softest price. Without the line it is +696, +620, +499, +400 and +48, +25, -48, -79 $: there the choice of the price does decide.

## 9. The owner's row: «то есть мелкий шаг + лонг на стоячем _ лимитка у края = взлом?»

**Partly. It is a real step, about 1.7 and 1.2 x live after my halving, at live's own fall. The breakthrough of two and three times comes only with the risk part (A3).** S2 = his list + the long on a still coin + the near limit, size and stop as live.

| S2 against live, $ / fall | February - July | October - December |
|---|---|---|
| 4 ms, a touch does not fill | 4 559 / 72 against 2 102 / 68 | 1 349 / 54 against 954 / 52 |
| less live | +2 457 [1 943 .. 3 005] | +395 [186 .. 627] |
| 4 ms, every touch fills both | 4 672 / 69 against 2 721 / 62 | 1 387 / 54 against 984 / 52 |
| less live | +1 951 [1 480 .. 2 436] | +403 [193 .. 644] |
| 8 ms, a touch does not fill | 2 631 / 106 against 1 389 / 82 | 951 / 50 against 520 / 52 |
| less live | +1 242 [887 .. 1 602] | +430 [213 .. 679] |
| 8 ms, every touch fills both | 2 700 / 106 against 1 799 / 86 | 988 / 50 against 560 / 52 |
| less live | +901 [610 .. 1 190] | +428 [202 .. 680] |
| both parts halved, 8 ms (at live's fall) | 1 987 / 92 (1 788 = 1.3 x) | 723 / 50 (751 = 1.4 x) |
| **both parts halved, 4 ms** (at live's fall) | 3 273 / 64 (3 497 = 1.7 x) | 1 144 / 52 (1 152 = 1.2 x) |
| both halved, every touch fills | 3 687 / 57 (4 003 = 1.5 x) | 1 192 / 52 (1 201 = 1.2 x) |

| less live by side, 4 ms | February - July | October - December |
|---|---|---|
| long, a touch does not fill / fills | +1 855 [1 406 .. 2 345] / +1 735 [1 274 .. 2 226] | +329 [116 .. 567] / +360 [137 .. 611] |
| short, does not fill / fills | +602 [390 .. 839] / +217 [78 .. 370] | +65 [10 .. 125] / +43 [-15 .. 104] |
| long, 8 ms, does not fill / fills | +911 [631 .. 1 197] / +805 [531 .. 1 078] | +379 [181 .. 601] / +411 [195 .. 649] |
| short, 8 ms, does not fill / fills | +331 [133 .. 560] / +96 [-68 .. 281] | +52 [-7 .. 110] / +17 [-42 .. 73] |

- **The gain over live is above zero on both ranges in all four worlds** (4 and 8 ms, touches or not). Every month is above live at 4 ms (+177 .. +578 and +173, +132, +90 $).
- **What carries it is the long on the still coin:** 1 499 and 325 $ on 387 and 83 lots a grid (1 612 and 363 $ if touches fill). If touches fill, live + the line alone (S1) makes 4 294 / 58 and 1 367 / 54, nothing less than S2 at live's fall. The near limit is then a safeguard and no lever.
- **It does not make the fall smaller:** 72 and 54 against 68 and 52, worst lot -31 against -24 $; at 8 ms on February - July 106 against 82. The cheapest repair is the limit at the stop: 4 707 / 70 and 1 463 / 52, worst -24 and -20, less live +2 605 [2 091 .. 3 148] and +508 [309 .. 733]. With the whole risk set it is A3: 46 and 27.
- Picked on one range and read on the other, his kind of set (52 of them) keeps 1.5 and 2.6 x live; S2 itself is 16th and 5th of the 52.

**The one reading that decides it: the frozen rows on all unread days at once** (12 December 2025 - 31 January 2026, August, 1 - 13 September 2026: 95 days; only the owner's word opens them), the difference to live on the same days, one 500 $ deposit, 4 ms, the usual ruler. Marks from the 3-day blocks of both ranges, drawn 20 000 times:

| less live, 95 days | lots a grid | confirms | refutes | between |
|---|---|---|---|---|
| **S2** | about 760, of them 170 on still coins | **+320 $ and more** | **under +200 $** | not decided |
| A3 (the set to freeze) | about 655 | +310 $ and more | under +175 $ | not decided |
| the still lots of S2 alone | about 170 | +250 $ and more | under +90 $ | not decided |

- With no gain at all S2 passes +320 in 5 % and falls under +200 in 86 %. With half of today's gain it passes in 84 % and is refuted in 5 %; with all of it it always passes.
- **The market's pace matters:** at the pace of October - December the whole gain is +453 $ over 95 days and passes in 86 %, half of it in 23 % only. Live itself does not show it (12 $ a day on both ranges); the count of still lots does: 2.1 a day on February - July, 1.0 on October - December. Fewer than 100 still lots in the 95 days and no mark passed: «not decided», not a refusal.
- **August alone does not decide:** 31 days, about 250 lots; half the gain passes its mark (+185 $) in 40 % only. So one reading of all days, not three by turns.
- Both rows are read once, A3 first. S2 is its own row, because it has the fewest rules: list, line, near limit. No third row is chosen after the reading.

## Texts to repair (`assembly.md` @ b18915cc4)

1. Result, first line: A3 is the set to freeze, AM on A4 stands beside it: as is +244 [10 .. 517] and +71 [-40 .. 213], at A3's own fall +189 and -176 $.
2. Result table and «the same fall allows x 1.5»: say that the fall is of closed $; add the open one (section 1).
3. «No lot is dropped»: true of refused sends. Add the 23 and 24 lots a grid without room, and that the robot must hold the 500 $ ceiling itself.
4. The near limit's «+1 733 / +220» at live's fall: add the other world, +350 and +12 $ if every touch fills live's order too, and that A3 itself does not fall there (4 501 / 46, 1 423 / 27).
5. «Every exact touch filled» has rows 0 and 1 only: add A2, A3, S1 and S2 (sections 2 and 9).
6. The limit at the stop, «+234 / +139»: on February - July without the line it is +54 [-16 .. 132], and with ten times our $ asked +49 [-49 .. 149].
7. «The risk set takes size away where the fall comes from»: the half take does it on February - July, the size by the book on October - December; on February - July the size rule costs 263 $.
8. A3 less the line: add the band against live, +48 [-119 .. 210] on October - December, and the set near limit + limit at the stop, 3 133 / 67 and 1 125 / 52.
9. The lots without a book keep full size: 122 and 35 a grid, 455 and 162 $.
10. Fills are whole: 5 and 7 % of the lots have less than our size printed beyond our price within 10 ms.
11. The caveat: put the number beside it - picked on one range and read on the other 2 097 and 6 374 $, all levers halved 3 219 / 50 and 1 158 / 34.
12. Rows S1 and S2: add the limit at the stop as the first thing to put on S2 (4 707 / 70 and 1 463 / 52, worst lot -24 and -20 instead of -31 and -19).

## Development

- **The next lever is the largest day of the line, not its border.** In a market-wide shake (4 December) many still coins fill inside a minute. A count of sticks in the last minute over all coins is known before the send: size by it, or one line lot at a time.
- **Settle the touch by one live order of the least size at the extreme.** It moves live by up to 619 $ on February - July and decides whether the near limit is a lever or only a safeguard. It does not move A3.
- **A set by side.** The near limit's proven part is the short (+217 [78 .. 370] even if touches fill), the line's is the long. A short with the near limit and a long with live's order on the list costs no new number.
- **The simplest full set is S2 with the limit at the stop and half taken at 2.5 %** (A3 without the size by the book and the 1 s life): 4 749 / 60 and 1 465 / 40, less live +2 647 [2 112 .. 3 190] and +511 [248 .. 817] $; at 8 ms 2 865 / 103 and 964 / 45. More $ than A3 on both ranges, a deeper fall. If two rules of A3 have to go, these are the two.
