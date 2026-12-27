# TK-1125 H-602: the stick that turns at once

Owner: «ключевая задача — это убрать фиксированные 5% и сделать так, чтобы палки брались либо целиком, либо не брались» · «как взять палку ближе к ее концу, иссяканию ее инерции» · «что снизит рисковую нагрузку» · «а как это убрать чтобы не заруинить стратежку?» · «поверхностные выводы ложно положительные ложноотрицательные не нужны»

Stored lots only, cell 3404 (live, one clock), one 500 $ deposit a grid, mean of four grids. Backtest, not live fills. «New» = 1 February - 31 July, «seen» = 1 October - 18 December. Fine step unless said. Nothing is chosen for live here.

## What rule Z costs and what it takes away

Rule Z: the 2 % bounce came within 10 ms of the first 5 % print - the order lives as live's; later - taken back 10 ms after the send (a fill up to + 14 ms stays). **40 rules were read on these lots before and with it (8 X, 7 Y, 9 X x Y, 16 of Z): a find, not a proof.**

Which bounce: the one that sent the order that was filled; an order sent again after a refusal carries the moment of the re-send, so in 598 of 12 445 new lots and 422 of 5 283 seen ones it is not the blow's first bounce. The $ barely hang on it (by the first bounce, the verifier's rebuild: new 2 150 $ / fall 56 / minuses -1 733, seen 899 / 48 / -702), but a live rule has to choose one.

| | $ (live -> Z) | largest fall $ | sum of minuses $ | sum of pluses $ | trades |
|---|---|---|---|---|---|
| New | 2 141 -> 2 158 | 68 -> 49 | -2 613 -> -1 710 | 4 754 -> 3 869 | 1 120 -> 815 |
| Seen | 954 -> 900 | 52 -> 48 | -1 002 -> -687 | 1 956 -> 1 587 | 406 -> 301 |
| New, every contract | 5 026 -> 5 267 | 123 -> 87 | -7 641 -> -4 849 | 12 667 -> 10 116 | 3 055 -> 2 179 |
| Seen, every contract | 1 263 -> **1 004** | 143 -> 121 | -3 083 -> -2 181 | 4 346 -> 3 185 | 1 142 -> 792 |

The «every contract» rows of the new days leave out one BABYUSDT lot (a short of 5 June, not fine step; the walk takes its exit at 0.9298 in an empty book, the engine has -2.42 $). X = 10 would take it away, Z keeps it (it fills within 10 ms). With it in and its loss bounded by the deposit (500 $): live 4 526, Z 4 767 $.

The idea itself came from a cut of these same days; neither range is a forward check.

- It takes away 27 of 100 trades, a third of the minuses and **as many $ of pluses as of minuses** (new 885 against 903, seen 369 against 315). What is left is about the same money with smaller minuses. On the new days the smaller fall is mostly one episode, 22 - 27 March (it holds live's largest fall in three grids of four).
- Z less live, 3-day blocks, 2.5 .. 97.5 %: $ new +17 [-190; +223], seen -54 [-152; +42]; fall new -19 [-52; +2], seen -5 [-30; +5]; minuses new +903 [+630; +1 187] smaller, seen +315 [+146; +565].
- **Every contract on the seen days it loses money: -260 $ [-490; -40].** There the slow turns earn as much per unit of risk as the fast ones.
- Live made smaller to Z's fall earns 1 537 $ (new) and 865 $ (seen) against Z's 2 158 and 900; made smaller to Z's minuses - 1 402 and 655 $.
- **On the seen days Z does not cut the fall better than chance:** its fall is larger than that of 88 of 100 draws that drop as many late lots at random (new: smaller than all 1 000).
- **Every contract on the new days the fall 123 -> 87 is not told apart from chance by whole sticks either:** as many late sticks dropped at random give a median of 88 (Z's 87 is smaller than 52 of 100 draws; by single lots 93; `feb-jul/z-chance.tsv`).
- The count drops stored lots. What the engine would do after taking an order back (arm again, take another blow) is not in it.

## The thesis

See: after 5 % within a second the price jumps 2 % back at once, or creeps back. Do: no order (or a short life) for the creeping one.

**Fine step: the slow turns (bounce later than 10 ms) earn less per unit of risk on both ranges. Every contract: on the new days yes, on the seen days no.** The falsifier named in advance is met in the last cell.

**Inside the same time from the blow to the fill the fine-step difference is -0.22 [-0.50 .. +0.04] new, -0.08 [-0.47 .. +0.21] seen: more than half of the sign is the late fill** (the critic's count; it puts the slow turn's whole difference at -0.50 / -0.33, the table below at -0.49 / -0.30 with nothing held).

R a trade before the deposit, slow less fast, fine step [2.5 .. 97.5 %]:

| inside the same | New | Seen |
|---|---|---|
| nothing | -0.49 [-0.67; -0.32] | -0.30 [-0.63; -0.04] |
| time from the blow to the fill (the critic) | -0.22 [-0.50; **+0.04**] | -0.08 [-0.47; **+0.21**] |
| coin | -0.50 [-0.75; -0.26] | -0.47 [-0.87; -0.13] |
| day | -0.49 [-0.70; -0.28] | -0.37 [-0.79; -0.06] |
| coin-day | -0.50 [-0.84; -0.16] | -0.47 [-0.92; -0.08] |
| size of stick (5-5.5 / -6.5 / -8 / 8+) | -0.56 [-0.74; -0.37] | -0.32 [-0.65; -0.07] |
| band of day volume | -0.48 [-0.66; -0.31] | -0.33 [-0.66; -0.04] |
| first / repeated blow | -0.46 [-0.65; -0.26] | -0.24 [-0.57; **+0.04**] |
| move before the 5 % (H-568) | -0.39 [-0.63; -0.18] | -0.24 [-0.58; **+0.11**] |

Every contract, seen: -0.02 [-0.18; +0.17], and -0.05 .. +0.06 inside each grouping (`oct-dec/strata.tsv`). New, every contract: -0.45 .. -0.56.

## 1. No order when the bounce is later than X

| X ms | New $ | fall | minuses | trades | R | Seen $ | fall | minuses | trades | R |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 1 055 | 60 | -804 | 363 | 0.58 | 402 | 29 | -225 | 105 | 0.77 |
| 2 | 1 504 | 69 | -1 122 | 523 | 0.58 | 496 | 30 | -357 | 154 | 0.65 |
| 5 | 1 911 | 51 | -1 410 | 671 | 0.57 | 671 | 37 | -517 | 221 | 0.61 |
| 10 | 2 052 | 52 | -1 596 | 752 | 0.55 | 800 | 43 | -619 | 266 | 0.60 |
| 20 | 2 123 | 56 | -1 703 | 809 | 0.53 | 868 | 47 | -683 | 293 | 0.59 |
| 50 | 2 128 | 50 | -1 827 | 853 | 0.50 | 890 | 53 | -728 | 314 | 0.57 |
| 100 | 2 105 | 71 | -1 924 | 880 | 0.48 | 847 | 53 | -788 | 326 | 0.52 |
| 300 | 2 131 | 83 | -2 067 | 936 | 0.46 | 886 | 53 | -832 | 347 | 0.51 |
| none (live) | 2 141 | 68 | -2 613 | 1 120 | 0.38 | 954 | 52 | -1 002 | 406 | 0.47 |

No X earns more than live on either range (fine step). % of 500 $, won, pluses over minuses, worst, months, long / short, every contract as rows, the band of the change: `*/curve.tsv`. X = 10, long / short: new 1 014 / 1 038 $ (live 945 / 1 196), seen 381 / 419 (525 / 429). Every contract, X = 10: new 5 149 $ / fall 87 (live 5 026 / 123), seen **773 / 157 (1 263 / 143)**. The BABYUSDT lot whose warm book exits at 0.9298 is out of every row (4 lots over the grids; not fine step).

## 2. The order's life after the send, and X with it

Y alone (a lot filled later than Y + 4 ms after the send is gone), $ / fall: new 5: 1 351 / 72 · 10: 1 803 / 59 · 20: 1 907 / 65 · 50: 1 973 / 58 · 100: 1 867 / 60 · 250: 1 957 / 65 · 1 s: 2 060 / 81; seen 739 / 32 · 799 / 32 · 786 / 36 · 771 / 38 · 745 / 55 · 806 / 59 · 881 / 46. A short life for every order costs more than the cut by the turn. X x Y (`*/grid.tsv`): at X = 10 new 1 697 - 1 878 $; none beats X alone.

## 3. X with the levers of H-601

| fine step | New $ / fall / minuses | live smaller to that fall | Seen $ / fall / minuses | live smaller |
|---|---|---|---|---|
| live | 2 141 / 68 / -2 613 | 2 141 | 954 / 52 / -1 002 | 954 |
| size | 2 011 / 73 / -2 339 | 2 288 | 994 / 50 / -931 | 911 |
| take | 2 250 / 58 / -2 133 | 1 840 | 954 / 42 / -814 | 772 |
| size + take | 2 099 / 56 / -1 914 | 1 754 | 966 / 37 / -744 | 681 |
| X10 | 2 052 / 52 / -1 596 | 1 630 | 800 / 43 / -619 | 785 |
| X10 + size | 1 868 / 52 / -1 471 | 1 636 | 824 / 40 / -574 | 725 |
| X10 + take | 2 039 / 51 / -1 272 | 1 601 | 790 / 41 / -481 | 742 |
| X10 + size + take | 1 878 / 49 / -1 170 | 1 530 | 804 / 38 / -441 | 698 |

The size rule costs 130 - 190 $ on the new days; the take does not.

## 4. The attack

- **(a)** above. The move before the 5 % is not the turn under another name (`*/cross.tsv`: with a fast move before, under 30 ms, new fast +0.54 R, slow +0.21).
- **(b)** 1 000 draws that drop as many lots at random, X = 10. $: the real cut is above all draws on the new days (single lots and whole sticks); seen above all by lots, above 97 of 100 by sticks. Fall smaller than: new 100 / 96 of 100 draws (lots / sticks); seen 93 / 70, so by sticks not told apart on the seen days.
- **(c)** X chosen on half of the 3-day blocks, read on the other. By $ over the fall: new X = 50 on both halves (936 against 995 $, fall 51 / 69; 1 192 against 1 146, 50 / 71); seen 50 and 20 (439 against 473, 416 against 482). By $: 300 or none. **The X is not stable and no choice earns more on the seen days.** Across ranges: read the table of section 1.
- **(d)** exits, stopped share: new fast 44, slow 53 of 100 (seen 45, 46). Stopped within 10 ms of the fill: 13 against 5 (15 / 7); median time to the stop 167 against 788 ms (379 / 735). The slow ones are not stopped at once; they creep.

## 5. Why

After the fill a slow-turn lot goes less our way (best excursion, median 2.57 % against 3.02; seen 2.80 / 3.40) and further against us (-1.55 / -1.30; seen -1.58 / -1.16). The stick is past our stop within 1 s as often (30 and 31 of 100), but within 10 s more often: **52 against 43** (seen 45 / 44). So on the new days, after a creeping turn the price is past our stop more often; on the seen days the 10 s share does not show it. On the seen days it is the fast lots of coarse contracts that stop earning (+0.48 R on the new days, +0.02 on the seen; the slow coarse ones -0.05 and +0.16).

## 6. A slower line (8 ms)

Floor, not the engine: lots filled in the first 4 ms after the arrival are gone. New: live 927 $ / fall 137 / -1 806; X = 10: 911 / 84 / -873. Seen: 248 / 59 / -623; X = 10: 174 / 44 / -291. The cut does not repair the floor; on the seen days it lowers the $ further. The engine's own refill at 8 ms keeps far more (section 8e: 1 411 $).

## 8. Rule Z, the rest

**a. Flat, not one lucky cell.** 16 pairs (border 5 / 10 / 20 / 50 x life 5 / 10 / 20 / 50): new 2 026 - 2 191 $, fall 49 - 57, minuses -1 594 .. -1 906; seen 875 - 924 $, fall 47 - 53, minuses -610 .. -744 (`*/z-grid.tsv`).

**b. Picks.** Seen picks (5, 20) -> on new: 2 171 $ / 49 (live 2 141 / 68). New picks (50, 10) by $ over fall, (20, 20) by $ -> on seen: 881 / 53, 908 / 47 (live 954 / 52). By halves of the 3-day blocks: less fall in all four, $ above live in one of four (`*/z-picks.tsv`).

**c.** Bands above. Against chance (as many late lots dropped, single lots / whole sticks): new $ above 100 / 97 of 100 draws, minuses smaller than 100 / 99, fall smaller than 100 / 99. Seen $ above 99.7 / 94, minuses smaller than 100 / 96, **fall smaller than only 12 / 18**.

**Worst of the three exit prices:** new 1 517 -> 1 678 $, fall 90 -> 78; seen 790 -> 761, **fall 60 -> 70**.

**d. With the levers, March in every row** ($ / fall / minuses):

| | New | March | Seen |
|---|---|---|---|
| Z | 2 158 / 49 / -1 710 | 80 | 900 / 48 / -687 |
| Z + size | 1 973 / 48 / -1 580 | 80 | 940 / 41 / -641 |
| Z + take | 2 175 / 51 / -1 349 | 137 | 908 / 41 / -526 |
| Z + size + take | 2 013 / 49 / -1 241 | 145 | 916 / 38 / -486 |

**The 1 s life of H-601 beside Z** (the critic's count; the life is the engine's own run; $ / fall / minuses):

| | New | Seen |
|---|---|---|
| Z | 2 158 / 49 / -1 710 | 900 / 48 / -687 |
| 1 s life | 2 047 / 74 / -1 808 | 891 / 41 / -648 (stored $: 884) |
| Z less the 1 s life, $ [2.5 .. 97.5 %] | +108 [-101 .. +342] | +11 [-138 .. +145] |

**Z + take is a sum in the minuses only**, not in the $ nor in the fall: Z + take less take is -68 $ [-260 .. +116] new, -41 [-133 .. +52] seen. The critic's own join gives Z + take 2 178 / 51 / -1 346 and 887 / 39 / -526; the table above has 2 175 / 51 / -1 349 and 908 / 41 / -526 (the critic's take is 27 $ under the page's on the seen days).

**e. A slower line, the engine's own runs** (`flight-feb-jul`, one-clock cells 3405 / 3406 / 3408 = 2005 / 2006 / 1808; new days only; each stored live row reproduced, then the BABYUSDT lot out):

| flight | live $ / fall / minuses | Z | hard cut 10 |
|---|---|---|---|
| 4 ms | 2 141 / 68 / -2 613 | 2 158 / 49 / -1 710 | 2 052 / 52 / -1 596 |
| 5 ms | 2 092 / 85 / -2 649 | 2 149 / 64 / -1 683 | 1 937 / 66 / -1 540 |
| 6 ms | 2 038 / 76 / -2 635 | 2 107 / 57 / -1 619 | 1 883 / 57 / -1 477 |
| 8 ms | 1 411 / 82 / -2 655 | 1 477 / 53 / -1 597 | 1 423 / 48 / -1 462 |

Without the BABYUSDT lot Z is +57 / +69 / +66 $ over live at 5 / 6 / 8 ms. **At 6 and 8 ms the sign hangs on that one lot** (fine step there, fill 0.32, +95 $ a grid; the stored live rows have it, Z takes it away): with it in, 6 ms live 2 133 against Z 2 107 (-26 $), 8 ms 1 505 against 1 477 (-29 $); at 5 ms the lot is not there. What holds either way: the smaller fall (6 ms 76 -> 57, 8 ms 82 -> 53) and the smaller minuses (-2 635 -> -1 619, -2 655 -> -1 597).

## March

53 minus lots a grid, -340 $ (March all: 104 lots, +38 $, R 0.07). The list of one grid (54 lots): `feb-jul/march-lots.tsv`. The kind rule, committed before the lots were read (28b21aeb7), first that holds: book made it (no minus at the tape's price) · came back (had stood 2 % our way) · went on (the stop) · colour exit · other.

| kind | March lots / $ | share of $ | other eight months lots / $ | share of $ |
|---|---|---|---|---|
| went on past the stop | 23 / -156 | 46 | 308 / -1 670 | 51 |
| stood 2 %+ our way, came back | 26 / -149 | 44 | 250 / -1 319 | 40 |
| the book made it (tape's exit no minus) | 3 / -31 | 9 | 57 / -234 | 7 |
| colour | 0 / 0 | 0 | 5 / -2 | 0 |
| other | 1 / -4 | 1 | 26 / -50 | 2 |
| all | 53 / -340 | | 645 / -3 274 | |

March's kinds are the usual ones; what differs: more minuses had first stood 3 % our way (21 of 53 against 142 of 645) and a bigger minus a lot (6.4 $ against 5.1). The book takes 149 $ off the tape's price: 1.44 $ a lot against 0.44 - 0.99 in the other months.

**b. The parts overlap.** March $ with the lots of a part taken out (deposit dealt again): nothing 38 · late fill (over 10 ms after the arrival) 152 · slow turn 73 · SIRENUSDT + QUSDT 161 · thin exit book (50 bps and more worse than the tape) 171 · late + two coins 177 · late + thin 170 · all four 182. 81 of 104 lots carry at least one. So they are largely the same lots; no sum of the four effects.

**c. Which is March alone, which all nine months** (R with the trait less R without, after the deposit):

| trait | Feb | Mar | Apr | May | Jun | Jul | Oct | Nov | Dec |
|---|---|---|---|---|---|---|---|---|---|
| late fill | -0.22 | -1.05 | -0.39 | -0.84 | -0.32 | -0.51 | -0.54 | -1.06 | -0.47 |
| slow turn | -0.52 | -0.41 | -0.44 | -1.05 | -0.21 | -0.63 | -0.33 | -0.81 | -0.14 |
| thin exit book | -1.10 | -1.58 | -0.91 | -1.42 | -0.97 | -1.16 | -2.10 | -2.11 | -1.28 |
| the two coins | -0.47 | -0.95 | +0.15 | - | - | - | -0.45 | - | - |

- In all nine: the late fill and the slow turn earn less. The thin exit book too, but it is known only at the exit and the $ of the lot holds it.
- March's own: the two coins' weight (50 of 104 lots) and sign, the book taking twice as much, the late fills losing outright (-115 $; no other month's below -3). A rule for a coin by its name is not made.

**d. The March row** (live 38 $): X = 1 / 2 / 5 / 10 / 20 / 50 / 100 / 300 ms: 39 / 68 / 52 / 73 / 81 / 69 / 49 / 37. Life Y = 5 / 10 / 20 / 50 / 100 / 250 / 1 000: 147 / 152 / 151 / 127 / 114 / 87 / 29. Take of half: 130; Z 80; Z + take 137.

## Gates and run

- The live row reproduced before any table: new 2 141.19 $ / 1 119.75 / 68.06; seen 954.36 / 406.25 / 52.41; 5 / 6 / 8 ms 2 091.82 / 2 132.62 / 1 505.23 $.
- Reader `alpha-look fast-turn` (`looks/src/fastturn/`), binary of 41e8367df on srv (b2bd9503; later commits are lint and launcher only); `tools/p42/tk1125/fast-turn/run.sh`. Books for the size rule: warm (new: the risk row's copy; seen: built by `book warm` from the risk row's `sends.tsv`, `oct-dec/warm-windows.tsv`); fetched by the reader: 0.
- One new idea, not looked at: take the order back by the turn in the engine itself, so that what it does next is counted.
