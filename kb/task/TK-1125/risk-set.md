# TK-1125 H-601: three risk levers in one book (seen days 1.10 - 18.12.2026)

Owner: «я про новое. что снизит рисковую нагрузку» · «на сайт сделки выведены новые?» · «рычаги на снижение риска есть?» ·
«мы щас ищем взлом для вот этой стратегии где купить в конце палки так чтобы ебало себе не сломать если что»

## Plan, frozen before any joined number was read (26.12.2026)

Descriptive: no verdict word. Drops: none.

**Thesis.** Three levers that cut the loss were each read alone. They act at different moments (before the fill, on the size,
after the fill), so together they should cut the fall more than any one of them, and more than live simply traded smaller.

**Base** = cell 3404 (live 1504 on one clock: no stop sent before the news of the fill), the site's book «Мелкий шаг».
**Days** 1 October - 18 December 2026, grids 0 / 250 / 500 / 750 = one sample, $ = sum / 4. LYNUSDT out.
**Steps**: fine step (price step of the day before under 0.01 % of the price) and every contract.

**Levers, nothing tuned:**

| key | when it acts | the rule |
|---|---|---|
| L, order life 1 s | before the fill | cell 1504 with `bl=1000` instead of the MACD life, on the base's one clock (cell 3405, `book stop-news` 4 / 4). The engine run is stored (new-days, cell 9430) |
| S, size | on size | size × min(1, $ behind the extreme / border). $ behind = the book's $ between the extreme and our stop, in the last book stamped before the send. Border 50 067 $ short, 35 425 $ long. A lot with no book, or with the stop past 10 % of the best price, keeps its size; counted |
| T, take | after the fill | a reduce-only limit for half of the lot at 2.5 % our way (rounded away from the entry to a whole price step), sent at the news of the fill (fill + 4 ms), 4 ms of flight (stands at fill + 8 ms). Filled only by a taker's print a full price step beyond it, no more than the printed $. The rest leaves by the stop or the MACD colour as stored. Walked together: the take can fill on any print before the rest's exit fill (`t < t_out`), the exit's flight included |

L, added 27.12 (the verifier): the second is counted from the blow's print, not from the send: an expired order stood 894 ms on the
book on average (21 - 1 000).

**Money.** 5 $ of risk a lot (the engine's size), at most 500 $ standing, granted in the order of the fills inside a grid; a taken
half frees its $ at the take. Fees 0.014 % maker (entry, take), 0.035 % taker (exit). Exit price = our own side's, as stored.
No minimum order size; lots under 5 $ after S are counted.

**Rows:** the eight on / off combinations: base, L, S, T, LS, LT, ST, LST. **The set for the site is LST (all three), chosen now,
whatever the rows say.**

**Gate, before any reading** (a failed gate stops the work):
1. all off: the lots equal the stored base lots (`one-clock/out/f1/lots.tsv`) lot for lot;
2. each lever alone reproduces its own page within 1 %, or the difference is explained row by row:
   L - `life-flight.md`, 1 s at 4 ms: 286 lots, 178 % of 500 $, fall 8.2 % (fine step);
   T - `exit-ahead` (critic's row): half at 8 ms, 906 $, minuses -823 $ (its take stops one flight before the exit: read both ways);
   S - `behind.md`, on its own lots and walk (recheck 1700, mended): every contract fall 151 -> 102 $, fine step 42 -> 40 $.

**Read** for each of the eight, fine step and every contract, each all / long / short: $ and % of 500 $; largest fall $ and %
(per grid, by exits, mean of four); trades; won %; mean plus over mean minus; Sharpe (daily, GMT+4); sum of the minuses; worst
trade; worst day; worst 7 days; МПП / МПУ; by month. Beside each:
- (a) live made smaller until its fall equals the row's: live $ × row fall / live fall. A lever is worth something only above it.
- (b) paired difference to the base, 3-day blocks drawn with replacement (4 000 draws, seed 1), 5 / 50 / 95 %.
- (c) everything without 22 - 24 October (fills of those study days out).
- (d) 2x size without reinvesting: fall % of 500 $ by closed trades, and the deepest open mark under the highest closed balance.

**Only after the rows above are pushed:** 19 - 25 December for LST and the base, apart; nothing chosen on them.
No day after 25 December and none before 1 October.
**Site:** LST, grid 0, 1.10 - 25.12, name «Меньше риска», staged page only; `index.html` unchanged.

## Results, seen days (read after the plan above was pushed)

Code: `alpha-look risk-set` (`looks/src/riskset/`), data and lots on srv `/data/tk1125/risk-set/`, tables `risk-set/rows.tsv`,
`risk-set/counts.tsv`. Glue: `tools/p42/tk1125/risk-set/data.sh`. No engine turn: stored lots, walks and books.

**LST (all three) against the base, fine step:** $ 905 against 949; largest fall 32 against 52 $; sum of the minuses -441
against -1 002 $; worst lot -17.4 both; live made smaller to a 32 $ fall gives 579 $ [+245 .. +643] over it in 3-day blocks;
the fall is 0.50 of live's [0.35 .. 0.63], smaller in every draw; every contract 0.59 [0.35 .. 0.79] (the critic's draws).
Live made smaller to the same fall has minuses of -611 $: LS (-603) is level with it, LST (-441) is 28 % under. Pluses over
minuses 1.95 (live) / 2.52 (LS) / 3.05 (LST). Every contract: 1 262 against 1 259 $, fall 80 against 143 $, minuses -1 401
against -3 081 $, live at that fall 699 $. The income is not told apart from live's (-169 .. +85, -218 .. +221): that it is kept
is not shown.
«905 $ as planned; 888 / 878 $ when the take's arrival ms or the time from the stop's order on pays nothing; the fall stays 32 $».

**The thesis against the pairs.** On the fall LST is below every single lever in both steps (fine 32 against 42 / 50 / 42,
every contract 80 against 98 / 99 / 128). It is not below every pair: LS has the same 32 $ on the fine step and 68 $ against
LST's 80 on every contract. The 80 against 68 on every contract is the money rule: with the half's $ held to the last exit all
three have 1 239 $ at a fall of 66 $. T on top of LS lowers the minuses (fine -603 -> -441) and raises the share of won lots,
at the cost of the mean win: 1.77 -> 1.40 R, win over loss 1.63 -> 1.41, lots over 10 $ 66 -> 41, the best lot 50 -> 30 $; the
mean R of a lot stays. It takes nothing off the largest fall, but the five deepest go 26 -> 21 $.

**Long and short move apart.** Fine step, LST against base: long 392 against 522 $ (-130 [-232 / -33]), short 514 against
427 $ (+87 [-10 / +187]). Every contract: long -202 [-371 / -36], short +204 [+57 / +358]. The long loss is October alone
(-129 / -1 / 0 by month); at an equal fall the longs earn more than live's (392 against 288 $). A set on shorts alone would be
a choice after the look.

**Without 22 - 24 October:** fine step LST 813 $ at a fall of 21 (live at that fall 435); L alone no longer cuts the fine-step
fall there (42 against the base's 41).

### Gates

| gate | page | here | note |
|---|---|---|---|
| all off = stored base lots | lot for lot | 1 625 of 1 625 equal, largest gap 0 $ | pass |
| L, fine step | 286 lots, 890 $, fall 41 | 286 lots, 884 $, fall 41.5 | within 1 % |
| L, every contract | 745 lots, 1 215 $, fall 98 | 745 lots, 1 208 $, fall 98 | within 1 % |
| T, fine step | 906 $, minuses -823 (live on its lots 949 / -1 002) | 950 $, minuses -814 as joined | explained below |
| S, all (on its page's lots) | every 1 361 $ / 151; fine 1 048 $ / 42 | 1 361 / 151; 1 048 / 42 | equal |
| S, the rule | fall 151 -> 102 and 42 -> 40; 1 401 and 1 083 $ | fall 102.2 and 39.7; 1 384 and 1 077 $ | falls equal; $ explained below |

`data.sh` prints DIFFER for cell 3404: only the best and worst move columns, no fill, exit or $.

- **T.** Two differences. (1) The frozen money rule frees a taken half's $ at the take, so under the 500 $ limit 3.75 lots a
  grid more are granted than in live's own set, worth +22.7 $. (2) The take and the stop / colour exit are walked together
  here; the page stopped the take one flight early. On live's own lot set the joint walk gives 927 $ / -813. With the early
  stop (`rows-take-early.tsv`) the row is 931 $ / -821, 908 $ without the extra lots: the page's verifier had 908 / -821, the
  page 906 / -823. So 906 -> 950 is +23 $ from the deposit rule and about +19 $ from the common walk; no clock difference.
- **S.** The page's $ for the rule (1 383 -> 1 401, 1 055 -> 1 083) are its critic's, who charges lots with no book one common
  gap; the «all» rows equal the page's own table exactly. The gain of the rule is +23 / +29 $ here against +18 / +28 there.

### Tables

$ = mean of the four grids. «МПП / МПУ» in R. (a) = live made smaller until its fall is the row's. (b) = row minus base on the
same days, 3-day blocks, 5 / 50 / 95 %. «Worst 7 days» 0 = no 7 days in a row ended below zero.

### Fine step, all lots

| row | $ (% of 500) | fall $ (%) | trades | won % | mean win / loss | Sharpe | minuses $ | worst lot / day / 7 days $ | МПП / МПУ R | Oct / Nov / Dec $ | (a) live at this fall $ | (b) to base, 5 / 50 / 95 % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| base | 949 (190) | 52 (10.5) | 406 | 56 | 1.53 | 10.1 | -1002 | -17.4 / -35 / -31 | 2.05 / -0.87 | 564 / 271 / 114 | 949 | - |
| L | 884 (177) | 42 (8.3) | 286 | 60 | 1.54 | 11.2 | -649 | -17.4 / -29 / 0 | 2.32 / -0.87 | 483 / 262 / 138 | 753 | -65 [-179 / -66 / +50] |
| S | 986 (197) | 50 (10.0) | 410 | 56 | 1.60 | 10.7 | -932 | -17.4 / -33 / -18 | 2.06 / -0.88 | 575 / 281 / 130 | 905 | +38 [+11 / +37 / +67] |
| T | 950 (190) | 42 (8.5) | 410 | 62 | 1.30 | 11.2 | -814 | -17.4 / -28 / -32 | 2.06 / -0.88 | 525 / 269 / 157 | 768 | +1 [-91 / +2 / +92] |
| LS | 915 (183) | 32 (6.4) | 288 | 61 | 1.63 | 11.7 | -603 | -17.4 / -18 / 0 | 2.33 / -0.88 | 503 / 268 / 144 | 579 | -34 [-146 / -35 / +83] |
| LT | 891 (178) | 34 (6.9) | 288 | 68 | 1.31 | 12.9 | -487 | -17.4 / -29 / 0 | 2.33 / -0.88 | 455 / 263 / 173 | 623 | -58 [-182 / -57 / +67] |
| ST | 960 (192) | 37 (7.5) | 410 | 62 | 1.37 | 11.7 | -745 | -17.4 / -22 / -19 | 2.06 / -0.88 | 529 / 278 / 154 | 677 | +12 [-81 / +12 / +104] |
| LST | 905 (181) | 32 (6.4) | 288 | 68 | 1.41 | 13.3 | -441 | -17.4 / -18 / 0 | 2.33 / -0.88 | 470 / 268 / 168 | 579 | -43 [-169 / -43 / +85] |

### Fine step, long and short

| row | side | $ | fall $ | trades | won % | win / loss | Sharpe | minuses $ | (a) live at this fall $ | (b) to base |
|---|---|---|---|---|---|---|---|---|---|---|
| base | long | 522 | 32 | 154 | 59 | 1.78 | 7.3 | -338 | 522 | - |
| base | short | 427 | 67 | 252 | 54 | 1.39 | 6.7 | -664 | 427 | - |
| L | long | 444 | 21 | 104 | 65 | 1.74 | 6.8 | -198 | 332 | -78 [-169 / +10] |
| L | short | 440 | 52 | 182 | 58 | 1.44 | 7.2 | -451 | 332 | +13 [-72 / +99] |
| S | long | 541 | 32 | 158 | 59 | 1.82 | 7.4 | -327 | 522 | +19 [-2 / +46] |
| S | short | 446 | 70 | 252 | 54 | 1.46 | 7.3 | -606 | 441 | +19 [-7 / +45] |
| T | long | 468 | 34 | 158 | 64 | 1.49 | 8.7 | -275 | 549 | -54 [-129 / +12] |
| T | short | 482 | 54 | 252 | 61 | 1.20 | 7.8 | -538 | 340 | +55 [-2 / +119] |
| LS | long | 458 | 21 | 106 | 66 | 1.78 | 6.9 | -189 | 332 | -64 [-158 / +26] |
| LS | short | 457 | 52 | 182 | 58 | 1.53 | 7.9 | -414 | 327 | +30 [-54 / +118] |
| LT | long | 393 | 18 | 106 | 71 | 1.45 | 8.2 | -157 | 288 | -128 [-234 / -29] |
| LT | short | 498 | 41 | 182 | 67 | 1.23 | 8.7 | -331 | 262 | +71 [-21 / +167] |
| ST | long | 463 | 34 | 158 | 64 | 1.53 | 8.4 | -263 | 549 | -58 [-125 / +1] |
| ST | short | 497 | 56 | 252 | 61 | 1.28 | 8.5 | -482 | 353 | +70 [+3 / +142] |
| LST | long | 392 | 18 | 106 | 71 | 1.51 | 8.1 | -148 | 288 | -130 [-232 / -33] |
| LST | short | 514 | 41 | 182 | 67 | 1.35 | 9.5 | -293 | 257 | +87 [-10 / +187] |

### Every contract, all lots

| row | $ (% of 500) | fall $ (%) | trades | won % | mean win / loss | Sharpe | minuses $ | worst lot / day / 7 days $ | МПП / МПУ R | Oct / Nov / Dec $ | (a) live at this fall $ | (b) to base, 5 / 50 / 95 % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| base | 1259 (252) | 143 (28.6) | 1142 | 49 | 1.48 | 9.3 | -3081 | -26.2 / -90 / -57 | 1.89 / -0.92 | 702 / 379 / 179 | 1259 | - |
| L | 1208 (242) | 98 (19.6) | 745 | 51 | 1.56 | 9.5 | -1987 | -26.2 / -81 / -47 | 2.11 / -0.95 | 607 / 359 / 242 | 862 | -51 [-252 / -51 / +157] |
| S | 1322 (264) | 99 (19.9) | 1260 | 48 | 1.66 | 10.9 | -2614 | -19.8 / -60 / -34 | 1.99 / -0.94 | 714 / 457 / 151 | 874 | +63 [-69 / +66 / +190] |
| T | 1300 (260) | 128 (25.6) | 1167 | 55 | 1.21 | 9.7 | -2706 | -26.2 / -72 / -69 | 1.91 / -0.93 | 698 / 357 / 245 | 1125 | +41 [-98 / +39 / +190] |
| LS | 1213 (243) | 68 (13.6) | 810 | 50 | 1.73 | 11.1 | -1720 | -19.8 / -55 / -9 | 2.22 / -0.96 | 611 / 418 / 185 | 598 | -46 [-259 / -39 / +152] |
| LT | 1274 (255) | 91 (18.3) | 762 | 58 | 1.26 | 9.7 | -1662 | -26.2 / -72 / -58 | 2.14 / -0.95 | 619 / 335 / 320 | 803 | +15 [-238 / +6 / +312] |
| ST | 1368 (274) | 90 (18.0) | 1280 | 56 | 1.29 | 11.6 | -2228 | -19.8 / -67 / -24 | 2.01 / -0.95 | 704 / 439 / 225 | 792 | +109 [-51 / +109 / +267] |
| LST | 1262 (252) | 80 (15.9) | 828 | 59 | 1.34 | 12.1 | -1401 | -19.8 / -64 / -15 | 2.24 / -0.96 | 619 / 400 / 243 | 699 | +2 [-218 / +3 / +221] |

### Every contract, long and short

| row | side | $ | fall $ | trades | won % | win / loss | Sharpe | minuses $ | (a) live at this fall $ | (b) to base |
|---|---|---|---|---|---|---|---|---|---|---|
| base | long | 847 | 87 | 565 | 50 | 1.59 | 9.0 | -1447 | 847 | - |
| base | short | 413 | 130 | 577 | 48 | 1.38 | 4.3 | -1634 | 413 | - |
| L | long | 725 | 88 | 372 | 51 | 1.70 | 8.6 | -927 | 854 | -122 [-283 / +36] |
| L | short | 483 | 100 | 373 | 50 | 1.45 | 4.9 | -1060 | 317 | +71 [-47 / +194] |
| S | long | 796 | 70 | 619 | 49 | 1.66 | 8.7 | -1350 | 681 | -50 [-129 / +24] |
| S | short | 526 | 115 | 640 | 46 | 1.64 | 6.5 | -1265 | 364 | +114 [+21 / +205] |
| T | long | 782 | 88 | 576 | 56 | 1.27 | 9.2 | -1301 | 859 | -65 [-162 / +30] |
| T | short | 518 | 111 | 591 | 54 | 1.15 | 5.5 | -1405 | 351 | +106 [+12 / +204] |
| LS | long | 673 | 72 | 406 | 50 | 1.74 | 8.4 | -874 | 705 | -174 [-329 / -23] |
| LS | short | 540 | 75 | 404 | 49 | 1.71 | 6.6 | -846 | 238 | +128 [+0 / +256] |
| LT | long | 696 | 87 | 382 | 58 | 1.34 | 8.9 | -796 | 848 | -150 [-348 / +62] |
| LT | short | 578 | 91 | 380 | 59 | 1.18 | 6.2 | -866 | 287 | +165 [+35 / +303] |
| ST | long | 774 | 67 | 634 | 56 | 1.31 | 9.8 | -1156 | 649 | -73 [-170 / +21] |
| ST | short | 594 | 101 | 646 | 55 | 1.26 | 7.2 | -1072 | 319 | +181 [+48 / +326] |
| LST | long | 645 | 67 | 416 | 58 | 1.38 | 9.8 | -729 | 655 | -202 [-371 / -36] |
| LST | short | 617 | 80 | 412 | 59 | 1.31 | 7.6 | -672 | 253 | +204 [+57 / +358] |

### (c) Without 22 - 24 October

| row | fine $ | fine fall $ | fine live at fall $ | every $ | every fall $ | every live at fall $ |
|---|---|---|---|---|---|---|
| base | 831 | 41 | 831 | 1116 | 143 | 1116 |
| L | 758 | 42 | 848 | 1050 | 98 | 764 |
| S | 866 | 35 | 718 | 1162 | 99 | 774 |
| T | 863 | 42 | 865 | 1166 | 128 | 997 |
| LS | 784 | 30 | 622 | 1047 | 68 | 530 |
| LT | 804 | 34 | 702 | 1141 | 91 | 711 |
| ST | 872 | 33 | 671 | 1228 | 90 | 701 |
| LST | 813 | 21 | 435 | 1121 | 80 | 620 |

### (d) 2x size, no reinvesting (the same lots, sizes doubled, 1 000 $ may stand)

The stored result is doubled, the exit is not walked again for twice the size; the worst lot is then -35 $, 7 % of the deposit.

| row | fine: fall of 500 $ by closed trades | fine: deepest open mark under the closed high | every: closed | every: open mark |
|---|---|---|---|---|
| base | 21.0 % | 106 $ (21.1 %) | 57.3 % | 286 $ (57.3 %) |
| L | 16.6 % | 88 $ (17.5 %) | 39.2 % | 208 $ (41.5 %) |
| S | 20.0 % | 101 $ (20.1 %) | 39.7 % | 199 $ (39.7 %) |
| T | 17.0 % | 99 $ (19.9 %) | 51.2 % | 256 $ (51.2 %) |
| LS | 12.8 % | 70 $ (14.0 %) | 27.2 % | 148 $ (29.7 %) |
| LT | 13.8 % | 77 $ (15.5 %) | 36.5 % | 231 $ (46.1 %) |
| ST | 15.0 % | 76 $ (15.3 %) | 36.0 % | 180 $ (36.0 %) |
| LST | 12.8 % | 70 $ (14.0 %) | 31.8 % | 165 $ (33.1 %) |

### Counts, lots a grid

No book / stop far off = the size rule keeps the size. Zero size = nothing behind the extreme, the lot is not taken.

| set | row | lots | no book | stop far | size cut | zero size | under 5 $ | take hit |
|---|---|---|---|---|---|---|---|---|
| fine | base | 406.25 | 2 | 35 | 0 | 0 | 0 | 0 |
| fine | L | 286 | 2 | 32 | 0 | 0 | 0 | 0 |
| fine | S | 410 | 2 | 35 | 48.5 | 0 | 1 | 0 |
| fine | T | 410 | 2 | 35 | 0 | 0 | 0 | 223 |
| fine | LS | 288 | 2 | 32 | 27 | 0 | 0 | 0 |
| fine | LT | 288 | 2 | 32 | 0 | 0 | 0 | 178.75 |
| fine | ST | 410 | 2 | 35 | 48.5 | 0 | 1 | 223 |
| fine | LST | 288 | 2 | 32 | 27 | 0 | 0 | 178.75 |
| every | base | 1142 | 2 | 148 | 0 | 0 | 1 | 0 |
| every | L | 745.25 | 2 | 114 | 0 | 0 | 1 | 0 |
| every | S | 1259.5 | 2 | 147 | 431.5 | 2.75 | 30.25 | 0 |
| every | T | 1166.75 | 2 | 150.25 | 0 | 0 | 1 | 544.25 |
| every | LS | 810 | 2 | 114 | 231 | 2 | 13 | 0 |
| every | LT | 762 | 2 | 115 | 0 | 0 | 1 | 395.25 |
| every | ST | 1280 | 2 | 149 | 449 | 2.75 | 30.25 | 617 |
| every | LST | 827.5 | 2 | 115 | 246.5 | 2 | 13 | 439.25 |

## 19 - 25 December (read after the rows above were pushed, `3` = ef58efe3e; nothing chosen on them)

Books with December to the 25th (`tools/p42/tk1125/risk-set/week.sh`): the base is the stored week book, the 1 s life is one engine
turn over the same ctx-db (gate: its lots entered before 19.12 equal the stored new-days run, 853 of 853 on each of four grids).
Read with these books, the seen days repeat the rows above within 0.6 %: 18 of 1 625 base lots have no book and their pooled charge
takes the new week in (the same 18 as in `week-dec25.md`).

| 19 - 25.12 | set | $ (% of 500) | fall $ | trades | won % | minuses $ | worst lot $ |
|---|---|---|---|---|---|---|---|
| fine step | base | +12.7 (2.5) | 0 | 2 | 100 | 0 | - |
| fine step | LST | +10.5 (2.1) | 0 | 2 | 100 | 0 | - |
| every contract | base | +23.1 (4.6) | 32 | 35.5 | 40 | -70 | -7.1 |
| every contract | LST | -9.4 (-1.9) | 28 | 18 | 44 | -39 | -7.1 |

The fine step has two trades in the week, both short, both on 19.12: it says nothing about the levers. On every contract LST
takes half as many trades, loses 9 $ where the base made 23 $, and its fall is 28 against 32 $. One week. Long and short:
`risk-set/rows-19-25.tsv`.

## Site, staged

`http://5.231.25.224:8090/next.html`, book «Меньше риска» (`data/runs/wk-risk`, grid 0, fine step, 1.10 - 25.12): 290 lots, 181 of
them closed in two parts. Both exits are drawn and the take's price is in the head line; the row's exit price is the two weighted by
coins. Countings (each equal to its reader's row, lot for lot): fixed 1x 919 $, fixed 2x 1 760 $, reinvested 1x 2 364 $,
reinvested 2x 9 058 $. `index.html` is byte-equal; 73 474 files of the other books are byte-equal; one tick file added to
`data/book`. Scripts: `tools/p42/tk1125/risk-set/site.sh`, `tools/p42/tk1125/macd_site/next.html`.
The switch of `index.html` to `next.html` is not done: it waits for the verifier.

**Without the take (27.12).** The same page, the same choice «Меньше риска»: a setting «тейк на половину: есть / нет» beside
«Реинвест» and «Плечо» (shown on this book only). «нет» reads `data/runs/wk-risk-ls` (life + size, the same lots and dates,
`site.sh lots|export|install ls`); the run list keeps one entry. Countings, each equal to its reader's row: fixed 1x 928 $, fixed 2x
1 769 $, reinvested 1x 2 366 $, reinvested 2x 9 303 $. «есть» stays the default, «Мелкий шаг» stays the first book. 73 767 files of
the other books and `index.html` are byte-equal; no new tick file. The served `next.html` before this is kept as
`next.html.pre-risk2`. One headless look: the setting switches the tables, no page error.

## What is not checked

- 47 of the 179 takes a grid fill in the ms the sell arrives; if such a lot gets no take at all, LST is 865 $, minuses -513 (the critic); if a later print may still fill it, 888 / -447.
  Past 4 ms of flight the take is counted in «The take on a late clock: results» below.

- No verifier and no critic has read this page; nothing here is a verdict.
- The joined walk has a second count (the verifier's), equal. It leans to the take: without the take's own arrival ms all three have
  888 $, without the time from the stop's order on 878 $ (fine step); the fall stays 32 $.
- The take fills on a print a full step beyond it, no queue ahead of it, no more than the printed $; a live queue is not modelled.
- The life of 1 s is one engine turn a cell; its fall on the fine step is one evening (22 - 24 October): without it L does not cut
  the fall there.
- The size borders were picked on these seen days (one of five rules tried, `behind.md`); the set of three was picked after each
  lever was read alone on the same days. The rows on the seen days are not an estimate for new days. Picked on one half of the
  blocks and read on the other, L + S gives 1.37 [0.88 .. 2.16] times live's income over fall, not 1.57. Expected on new days
  (model): a fall of about 0.7 of live's, $ about 0.9.
- 2x on the page's reinvested countings uses the base's matching $ (`fills-cap.tsv`) for the life's lots, by coin, side and ms.
- 19 - 25 December: two fine-step trades. No new day after 25 December and none before 1 October was touched.

## The take on a late clock (plan, written and pushed before its numbers, 27.12)

Owner: «и еще попробуй сэмулировать задержку на сигнал уже сетевую. посмотреть как будет изменяться стратегия». Seen days,
1.10 - 18.12, four grids. Descriptive: no verdict word.

- **Runs:** one engine turn as `life-flight/run.sh` (same binary `reject/alpha-wickentry-nr`, `thin-window/ctx-db`): live (cell 1504)
  and the 1 s life (`bl=1000`) at flights d = 5, 6, 8 ms (`bf` = `ml` = d), then `book stop-news` d / d (one clock), walk and
  `book flight --lots` as `data.sh`. Gate: cell 1504 at 4 ms in the same turn equals the stored run on every grid.
- **Reader:** `alpha-look risk-set --stage late --flight-ms d`: the order's send = its arrival less d (the size rule reads the last
  book before it), the take is sent at the news of the fill and stands 2 d after the fill. Rows: live, LS, LST, and LST with the ms
  in which the sell arrives dead (prints of that ms fill nothing). Money rule as above.
- **Gates:** at d = 4 the eight rows come out equal to `risk-set/rows.tsv`; live and the 1 s life at 5, 6, 8 ms come out as on the
  `life-flight.md` page (lots, $, fall), within 1 % or the difference explained.
- **Read**, fine step and every contract: $, largest fall, mean of the five deepest falls (from one high of the closed $ to the next,
  a fall not there is zero), minuses, pluses over minuses, win / loss, trades, live made smaller to the same fall, paired 3-day bands
  of $ and of the fall (row less live).
- **The rule, written before the numbers:** if at 8 ms LST's minuses are under LS's with no fewer $, the take stays in the set; if
  not, the set for a slower line is LS. At 4 ms both stay as they are.

## The take on a late clock: results (27.12, read after the plan above was pushed)

**By the rule written before: the set for a slower line is LS.** At 8 ms, fine step, LST's minuses are under LS's (-476 against
-532 $) but its $ are fewer (447 against 534), so the condition «no fewer $» fails; every contract the same way (647 against 756 $,
-1 481 against -1 651). At 4 ms both stay.

**February - July (the critic, 27.12):** at 8 ms LST less LS is -22 $, largest fall 54 against 81, ratio 1.07 [1.01 .. 1.15] times LS's. The rule is not repeated; the choice at 8 ms is open.

**The thesis.** The take loses its worth as the flight grows: LST less LS, fine step, -10 / -39 / -44 / -88 $ at 4 / 5 / 6 / 8 ms,
and the minuses it takes off LS go 161 / 104 / 112 / 56 $. Life and size keep their share of the fall: LS's fall over live's is
0.61 / 0.68 / 0.68 / 0.64 on the fine step and 0.47 / 0.52 / 0.53 / 0.56 on every contract. Live itself loses the income with the
flight (949 -> 524 $ fine). LS's $ are told apart from live's at no flight. The fall's band is under zero at 4, 5 and 8 ms on the
fine step (at 6 ms its 95 % is +1 $); on every contract it covers zero at 6 and 8 ms.

**Gates.** The engine turn: cell 1504 at 4 ms equals the stored run on each of the four grids. The reader at d = 4 on the stored lots:
the eight rows and the early-stop rows equal `risk-set/rows.tsv` and `rows-take-early.tsv`. Against `life-flight.md`, % of 500 $ /
fall %, page then here: live fine 163/9.7, 130/10.7, 105/10.3 and 162.6/9.7, 130.1/10.7, 104.7/10.3 at 5 / 6 / 8 ms; live every
contract 211/33.7, 173/38.0, 157/32.8 and 211.7/33.7, 173.2/38.0, 157.7/32.8. The 1 s life
alone (`--stage read` at that flight, row L), same order: lots as the page's on all six rows (268 / 257 / 226 fine, 710.5 / 700.75 /
643.75 against 710 / 701 / 644), falls within 1 %, $ within 1 % on every contract (181.9 / 167.8 / 146.9 against 183 / 169 / 148)
and **1.4 - 1.6 % under on the fine step** (143.0 / 125.1 / 100.3 against 145 / 127 / 102). The gap is in $ per lot between the two
readers (`book hold` there, `book flight --lots` here; at 4 ms the same row reads 884 against 890 $); it is not traced lot by lot,
the page kept no lot list.

Tables: `risk-set/late.tsv`; lots on srv `/data/tk1125/risk-set-late/d4 ... d8`; glue `tools/p42/tk1125/risk-set/late.sh`.

**Fine step** (500 $; $ = mean of four grids)

| ms | row | $ (%) | fall $ (%) | five deepest | minuses | plus / minus | win / loss | trades | live at this fall | $ to live, 5 / 50 / 95 % | fall to live $, 5 / 50 / 95 % |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 4 | live | 949 (190) | 52.4 (10.5) | 39.6 | -1 002 | 1.95 | 1.53 | 406 | 949 | - | - |
| 4 | LS | 915 (183) | 32.0 (6.4) | 26.3 | -603 | 2.52 | 1.63 | 288 | 579 | -34 [-146 / -35 / +83] | -20 [-49 / -27 / -11] |
| 4 | LST | 905 (181) | 32.0 (6.4) | 20.7 | -441 | 3.05 | 1.41 | 288 | 579 | -43 [-169 / -43 / +85] | -20 [-56 / -29 / -16] |
| 4 | LST, sell ms dead | 888 (178) | 32.0 (6.4) | 20.7 | -447 | 2.99 | 1.40 | 288 | 579 | -61 [-183 / -61 / +66] | -20 [-56 / -29 / -16] |
| 5 | live | 813 (163) | 48.5 (9.7) | 37.5 | -974 | 1.83 | 1.50 | 393 | 813 | - | - |
| 5 | LS | 743 (149) | 32.8 (6.6) | 28.6 | -571 | 2.30 | 1.56 | 270 | 550 | -70 [-190 / -71 / +50] | -16 [-31 / -16 / -2] |
| 5 | LST | 704 (141) | 32.8 (6.6) | 25.4 | -467 | 2.51 | 1.38 | 270 | 550 | -110 [-251 / -107 / +31] | -16 [-31 / -18 / -9] |
| 5 | LST, sell ms dead | 700 (140) | 32.8 (6.6) | 25.4 | -468 | 2.50 | 1.40 | 270 | 550 | -113 [-252 / -110 / +25] | -16 [-31 / -18 / -9] |
| 6 | live | 650 (130) | 53.3 (10.7) | 43.2 | -1 022 | 1.64 | 1.53 | 384 | 650 | - | - |
| 6 | LS | 653 (131) | 36.3 (7.3) | 30.9 | -591 | 2.11 | 1.65 | 260 | 443 | +3 [-113 / +3 / +122] | -17 [-45 / -22 / +1] |
| 6 | LST | 610 (122) | 34.5 (6.9) | 27.9 | -479 | 2.27 | 1.47 | 260 | 420 | -41 [-174 / -36 / +87] | -19 [-50 / -25 / -7] |
| 6 | LST, sell ms dead | 610 (122) | 34.5 (6.9) | 27.9 | -479 | 2.27 | 1.47 | 260 | 420 | -41 [-173 / -36 / +87] | -19 [-50 / -25 / -7] |
| 8 | live | 524 (105) | 51.6 (10.3) | 43.0 | -1 004 | 1.52 | 1.47 | 362 | 524 | - | - |
| 8 | LS | 534 (107) | 33.2 (6.6) | 26.1 | -532 | 2.00 | 1.62 | 228 | 337 | +11 [-107 / +9 / +135] | -18 [-63 / -30 / -7] |
| 8 | LST | 447 (89) | 29.5 (5.9) | 25.2 | -476 | 1.94 | 1.36 | 228 | 299 | -77 [-201 / -76 / +54] | -22 [-64 / -30 / -4] |
| 8 | LST, sell ms dead | 439 (88) | 29.5 (5.9) | 25.5 | -484 | 1.91 | 1.34 | 228 | 299 | -85 [-206 / -84 / +44] | -22 [-63 / -29 / -3] |

**Every contract** (500 $; $ = mean of four grids)

| ms | row | $ (%) | fall $ (%) | five deepest | minuses | plus / minus | win / loss | trades | live at this fall | $ to live, 5 / 50 / 95 % | fall to live $, 5 / 50 / 95 % |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 4 | live | 1 259 (252) | 143.2 (28.6) | 82.4 | -3 081 | 1.41 | 1.48 | 1 142 | 1 259 | - | - |
| 4 | LS | 1 213 (243) | 68.0 (13.6) | 54.2 | -1 720 | 1.71 | 1.73 | 810 | 598 | -46 [-259 / -39 / +152] | -75 [-97 / -42 / -15] |
| 4 | LST | 1 262 (252) | 79.5 (15.9) | 47.4 | -1 401 | 1.90 | 1.34 | 828 | 699 | +2 [-218 / +3 / +221] | -64 [-104 / -47 / -23] |
| 4 | LST, sell ms dead | 1 232 (246) | 79.5 (15.9) | 47.4 | -1 413 | 1.87 | 1.34 | 828 | 699 | -27 [-242 / -24 / +187] | -64 [-103 / -47 / -23] |
| 5 | live | 1 058 (212) | 168.3 (33.7) | 100.2 | -3 070 | 1.34 | 1.44 | 1 118 | 1 058 | - | - |
| 5 | LS | 993 (199) | 87.0 (17.4) | 57.9 | -1 672 | 1.59 | 1.66 | 775 | 547 | -65 [-305 / -59 / +157] | -81 [-119 / -56 / -24] |
| 5 | LST | 975 (195) | 82.0 (16.4) | 49.6 | -1 425 | 1.68 | 1.29 | 794 | 516 | -83 [-349 / -78 / +171] | -86 [-133 / -70 / -38] |
| 5 | LST, sell ms dead | 965 (193) | 82.4 (16.5) | 49.6 | -1 433 | 1.67 | 1.29 | 794 | 518 | -94 [-357 / -88 / +158] | -86 [-130 / -69 / -37] |
| 6 | live | 866 (173) | 190.2 (38.0) | 115.2 | -3 207 | 1.27 | 1.41 | 1 110 | 866 | - | - |
| 6 | LS | 927 (185) | 100.7 (20.1) | 80.0 | -1 747 | 1.53 | 1.63 | 764 | 459 | +61 [-158 / +66 / +275] | -89 [-115 / -39 / +25] |
| 6 | LST | 850 (170) | 98.7 (19.7) | 72.9 | -1 539 | 1.55 | 1.23 | 784 | 449 | -16 [-247 / -11 / +227] | -92 [-138 / -51 / +17] |
| 6 | LST, sell ms dead | 850 (170) | 98.7 (19.7) | 72.9 | -1 539 | 1.55 | 1.23 | 784 | 449 | -16 [-247 / -11 / +227] | -92 [-138 / -51 / +17] |
| 8 | live | 789 (158) | 164.0 (32.8) | 97.1 | -3 109 | 1.25 | 1.41 | 1 071 | 789 | - | - |
| 8 | LS | 756 (151) | 92.2 (18.4) | 64.7 | -1 651 | 1.46 | 1.61 | 710 | 444 | -33 [-289 / -27 / +208] | -72 [-108 / -34 / +35] |
| 8 | LST | 647 (129) | 86.4 (17.3) | 61.6 | -1 481 | 1.44 | 1.20 | 721 | 415 | -142 [-394 / -136 / +100] | -78 [-110 / -36 / +36] |
| 8 | LST, sell ms dead | 635 (127) | 86.4 (17.3) | 62.4 | -1 493 | 1.43 | 1.20 | 721 | 415 | -154 [-403 / -147 / +86] | -78 [-106 / -33 / +39] |

Not checked: one engine turn a flight; the joined walk past 4 ms has no second count; no verifier or critic has read these rows.
