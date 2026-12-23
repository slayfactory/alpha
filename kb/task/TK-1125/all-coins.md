# The whole-ms robot on every contract (TK-1125; PS-1504 with PS-1505, 1506, 1507)

Owner: «меня че напрягает что ноябрь декабрь мелкий процент» · «проверь еще с ебаным шагом цены монеты» · «от 70 лямов дейли вольюм» · «до 850 лямов» · «ты тестил другие рычаги тут? ОТ натр или топ другой или топ объёма + топ натр». Seen days, 1 Oct - 18 Dec 2026, LYNUSDT out. All $ measured on stored lots: one 500 $ deposit, mean of four grids; % = of 500 $. Prices of the exit: `last` = capped at the last print, `own` = at our side's print, `after` = first book after the exit.

**Results by the rules written before.**
- MAIN: **«all contracts are better»**, +694 $ [257..1150] over the list at `after` (the lowest lower edge); without BTWUSDT +448 [4..881].
- «All contracts are better» by the letter of the rule: without BTWUSDT the lower edge is +4 $, and other seeds put it between -11 and +5. Read it as: more money (+694 [257..1150]), at the border of the second condition.
- Volume 70 - 850 M$ (PS-1507): **«not told apart»**.
- Longs outside the list (PS-1505 / 1506): **not seen, nothing is cut**.

- **All contracts are SIZE, not quality** (more $ at more drawdown: at a drawdown of 50 $ they make less than the list). Quality is the price step under 0.01 % of the price; that border was found on these same days.
- The stored step is read from the prints of the whole day, also those after the blow. With the step of the day before (the day's own on 1 October): 1 001 $ [615..1417], 406 trades, drawdown 52 in place of 1 039 and 42.

## Run and gate

- Engine, four grids, 538 contracts (`topn=0`), `br=w`, `bx=2`, blow 5 %, 4 ms in and out = cell 1504; 2 ms (1522), 8 ms (1528), blow 4 % (1604), plain order (401). Binary `8d332bbe`, walk 452 s, engine 105 - 146 s a grid for five cells (base 101 - 108 s).
- Gate, plain cell against the run of PS-1495: fills byte-equal on all four grids. `blow-orders.tsv` is short of one unfilled row of 3 629 (AINUSDT long, blow 18 Dec 23:25:39.110 UTC, the whole row). Not the binary and not the thread count: re-runs of the same cells at 3 and 8 threads equal the reference line for line; other repeats gave 3 620 rows. The log of unfilled orders varies run to run; the cause is not found, no fill and no $ is touched.
- Reader: `book flight --all-days` (`src/wickentry/book/all_coins.rs`); tables `macd-exit/all-coins-*.tsv`. The flight table equals the one of the unit that ran without the new flags.
- Exits without a book: 53 of 5 271 lots of cell 1504 (46 with a frozen book, 7 with none), 45 of them taken. All 53 are charged in the sums, not left out.

## MAIN: all contracts less the list, each on its own deposit (`all-coins-main.tsv`)

| price | all $ | list $ | difference [95 %] | without BTWUSDT | Oct / Nov / Dec |
|---|---|---|---|---|---|
| model | 2 018 | 847 | +1 171 [678..1 711] | +921 [433..1 438] | +549 / +353 / +268 |
| last | 1 533 | 655 | +878 [444..1 336] | +649 [215..1 092] | +414 / +340 / +124 |
| own | 1 360 | 606 | +754 [308..1 220] | +527 [79..984] | +368 / +279 / +107 |
| **after** | 1 361 | 667 | **+694 [257..1 150]** | +448 [4..881] | +329 / +279 / +86 |

2.8 SE of the difference 636 - 744 $ (770 expected). `after` by month: Nov [70..514], Dec [-184..341]; no word for a month. Longs +470 [101..857], shorts +225 [-58..535] (`after`).

The model refuses a fill when the deposit is full; the exchange does not. A robot that takes the other orders back 4 ms after a fill makes 1 232 $ [639..1838], +581 [150..1014] over the list at `after`, without BTWUSDT +338 [-101..778]: the word is not met.

## The books, full metrics (own-side price; `all-coins-flight.tsv`)

| | all contracts | the list |
|---|---|---|
| $ [3-day blocks] / % | 1 360 [800..1 975] / 272 | 606 [304..958] / 121 |
| trades, won, win / loss | 1 139, 49 %, 1.51 | 365, 50 %, 1.65 |
| drawdown, Sharpe, worst trade | 156 $, 10.3, -31.5 | 50 $, 7.8, -17.5 |
| best / worst move inside a trade, mean | +334 / -166 bps | +341 / -160 bps |
| Oct / Nov / Dec (1 - 18) | 781 / 390 / 189 | 413 / 111 / 82 |
| long / short | 864 / 496 | 396 / 210 |
| without the best coin / ten best trades | 1 133 / 1 008 | 452 / 349 |

At `after` / `last`: 1 361 / 1 533 $, drawdown 156 / 146, worst -25.3 / -31.5.

At the worst of the three prices lot by lot 827 $ [243..1442], December +3; sold into our side's next prints 2 028. The sum is known as 830 to 2 030 $.

**Delay and blow size, all contracts, own-side:** 2 ms 2 579 [1 936..3 324], 4 ms 1 360, 8 ms 888 [413..1 415]. Blow 4 % at 4 ms: 1 262 [426..2 096], December -159, drawdown 315, worst -118. Plain order: 915 [311..1 565].

## Volume of the day before (`all-coins-volume.tsv`)

| price | $ a trade 70 - 850 / rest | difference [95 %] | without the top coin |
|---|---|---|---|
| own | 1.72 / 0.82 | +0.90 [-0.03..1.93] | +0.56 [-0.49..1.64] |
| after | 1.99 / 0.64 | +1.35 [0.36..2.46] | +0.98 [-0.11..2.15] |
| last | 1.89 / 0.96 | +0.93 [0.04..1.93] | +0.59 [-0.41..1.67] |

The book of 70 - 850 M$ alone (own): 795 [389..1 272], 476 trades, drawdown 103, Oct / Nov / Dec 565 / 243 / -12. Longs 414, shorts 381. Without BTWUSDT 583.

## Rows, each group on its own deposit (own-side; `all-coins-rows.tsv`, both readings)

| group | $ [3-day blocks] | trades | drawdown | Oct / Nov / Dec |
|---|---|---|---|---|
| all | 1 360 [800..1 975] | 1 139 | 156 | 781 / 390 / 189 |
| NATR rank top 10 / 25 / 50 / 100 | 562 / 724 / 808 / 788 | 618 - 827 | 121 - 146 | Dec -67 / -6 / 47 / -1 |
| NATR rank past 100 | 511 [158..893] | 318 | 87 | 314 / 73 / 124 |
| volume under 5 / 5 - 20 / 20 - 70 M$ | 36 [-210..316] / 150 / 277 | 346 / 150 / 167 | 109 / 40 / 48 | |
| volume 70 - 850 / over 850 M$ | 795 / -13 [-106..79] | 476 / 50 | 103 / 38 | |
| volume top 100 | 1 046 [537..1 633] | 718 | 152 | 666 / 410 / -30 |
| NATR top 25 / 50 and volume top 100 | 637 / 650 | 565 / 592 | 143 / 156 | Dec -72 / -71 |
| NATR value, fifths low to high | 473 / 129 / 317 / 241 / 225 | 201 - 265 | 51 - 133 | |
| price step under 0.05 % | 1 388 [865..1 970] | 949 | 125 | 821 / 450 / 117 |
| price step 0.05 % and more | -15 [-213..204] | 221 | 143 | -51 / -52 / 88 |

- NATR fifths: borders 0.12 / 0.38 / 0.92 / 1.75 (the unit of the stored series), cut on the lots of 1504; the lowest fifth is the best: 2.07 $ a trade.
- Longs / shorts: price step 0.05 % and more +1 / -16; under it +828 / +560. Volume under 5 M$ +107 / -71.
- Under 0.01 %: 393 trades, +2.55 $ a trade; the rest 746 trades, +0.47; difference +2.08 [1.19..2.98]. Own deposit 1 031 $ [615..1487], drawdown 42. The border was found after the sums: a candidate.
- Bursts: at most 22 orders rest at once (4 743 $); worst minute -50 $, worst day -94 $ (19 % of the deposit).
- Big losses: two trades lose more than 25 $, both filled and stopped within 4 ms by one push; at `after` -18.7 and -17.3. At 2 ms none. Half the lot halves the money too, win / loss stays 1.50.

**By list, part of the all-contracts book (parts add to 1 360):** ours 614 [309..969] (363 trades); a blow of 24 h, not ours 71 [-25..175] (70); none in 30 days, not ours 667 [268..1 107] (315); the rest 8 [-243..256] (392).

## Can 500 $ be filled and sold (`all-coins-fill.tsv`, `-depth`, `-refused`; own-side)

| $ beyond our price | share of lots under 1 / 2 of our size | $ with each lot cut to all of it | to a quarter | $ a trade under 2 / above |
|---|---|---|---|---|
| in the ms of the fill | 21 % / 30 % | 1 343 | 1 111 | 0.85 / 1.34 |
| in the next 100 ms | 7 % / 11 % | 1 328 | 1 121 | 1.87 / 1.11 |

- Lots under 1 in the ms of the fill carry +90 $. Row 9 (ms of fill, under 2 / above): longs 0.85 / 1.84, shorts 0.84 / 0.87. Known at the fill only.
- Exit side of the stored book at the exit: no lot above half of the 10 % band; 8.3 % above half of the 0.5 % band, and those lots make -129 $; the median lot is 3.7 % of the 0.5 % band.
- The 500 $ limit refuses 179 signals a grid on all contracts (their $ +107; at the model +562), 3 on the list (+28).

## Longs and shorts by list (`all-coins-four.tsv`, `-outside`, `-november`; own-side)

| longs of / shorts of | $ | Oct / Nov / Dec |
|---|---|---|
| all / all | 1 360 [800..1 975] | 781 / 390 / 189 |
| all / list | 1 053 [566..1 574] | 740 / 214 / 98 |
| list / all | 875 [422..1 384] | 426 / 282 / 167 |
| list / list | 606 [304..958] | 413 / 111 / 82 |

- Chosen on two months, read on the third: all / all every time (781, 390, 189).
- Longs outside the list: +456 [74..851] as part, 391 trades a grid. November +108 [-85..311]: 42 coins, 21 below zero, worst VELVETUSDT -18, best ESPORTSUSDT +43; days 1-10 / 11-20 / 21+ +104 / -64 / +67. December -10 [-139..101].
- Shorts outside the list (row 10): +290 [14..608]; Oct +8 [-131..158], Nov +171 [35..317], Dec +111 [-71..317]. At `after` +229 [-56..543].

## Size or quality (`all-coins-deposit.tsv`; own-side, 4 ms)

One drawdown over 79 days is thin; the orders of the list and all contracts by $ at equal drawdown are not told apart by the critic (record, «Addition»).

| book | $ | drawdown $ | $ at a drawdown of 50 | losses over wins | trades | win / loss |
|---|---|---|---|---|---|---|
| the list | 606 | 50 | 600 | 0.60 | 365 | 1.65 |
| all contracts | 1 360 | 156 | 436 | 0.69 | 1 139 | 1.51 |
| outside the list | 710 | 178 | 199 | 0.75 | 781 | 1.43 |
| **step under 0.01 %, all** | 1 039 | 42 | **1 234** | 0.48 | 402 | 1.56 |
| step under 0.01 %, in the list | 472 | 34 | 696 | 0.47 | 166 | 1.77 |
| step 0.01 % and more | 348 | 168 | 104 | 0.86 | 751 | 1.44 |

The critic's counts for the first five: 600 / 433 / 197 / 1 224 / 695 $. The gaps are the charge below.

## The deposit where orders rest side by side

Today's reader refuses a fill when 500 $ are taken. Second form (`book flight --all-resting`): orders rest side by side, a fill without room takes the others back one send delay later (they may fill until then), no order is sent without room.

| own-side, 4 ms | $ [3-day blocks] | trades | won | win / loss | drawdown | worst | Oct / Nov / Dec |
|---|---|---|---|---|---|---|---|
| all, fill refused | 1 360 [800..1 975] | 1 139 | 49 % | 1.51 | 156 | -31.5 | 781 / 390 / 189 |
| **all, orders rest** | 1 241 [664..1 868] | 1 136 | 49 % | 1.48 | 156 | -31.5 | 783 / 390 / 68 |
| all, orders rest, worst of three | 726 [85..1 398] | | | | 218 | | 575 / 261 / -110 |

- A grid: 322 orders not sent for lack of room, 18 filled orders of the engine taken back. The list: 4 not sent, no $ changes. Under 0.01 %: 8 not sent, no $ changes.
- The critic has 1 232 $ for the same: the 9 $ are all the charge of 45 taken exits without a book (charged here by the volume band, by the critic by one mean of 122 bps); at that charge the same lots give 1 232.3 $. No walked lot differs.
- Gate: on one book store the reader before this change and after it write 11 tables byte-equal. Against the tables of the first run `all-depth`, `kinds` and the 8 ms rows of `table.tsv` differ (-6 $): the store was rebuilt and lost hours the walk had fetched. The reader now stops on a store that does not hold the exit of every walked lot.

## The choice by price step (step of the coin that UTC day over the entry price)

| step | $ | trades | $ a trade | drawdown |
|---|---|---|---|---|
| under 0.005 % | 577 | 194 | 2.97 | 36 |
| 0.005 - 0.01 % | 482 | 211 | 2.29 | 42 |
| 0.01 - 0.02 % | 155 | 264 | 0.59 | 108 |
| 0.02 - 0.05 % | 268 | 320 | 0.84 | 68 |
| 0.05 % and more | -15 | 221 | -0.07 | 143 |

**Under 0.01 %, one 500 $ deposit** (both deposit forms give the same figures). **The border was found on these days: a candidate, not a result.**

| price of the exit | $ [3-day blocks] | % of 500 | reinvest $ / drawdown % | won | win / loss | profit factor | drawdown $ / % | Sharpe | worst $ | Oct / Nov / Dec |
|---|---|---|---|---|---|---|---|---|---|---|
| own-side | 1 039 [628..1 503] | 208 | 3 244 / 8.1 | 57 % | 1.56 | 2.09 | 42 / 8.4 | 10.3 | -17.5 | 654 / 277 / 108 |
| first book after | 1 040 [622..1 518] | 208 | 3 244 / 8.4 | 58 % | 1.51 | 2.08 | 42 / 8.5 | 9.9 | -17.2 | 662 / 276 / 103 |
| worst of three | 839 [431..1 295] | 168 | 2 000 / 11.0 | 55 % | 1.41 | 1.75 | 56 / 11.3 | 8.4 | -17.5 | 567 / 237 / 35 |

- 402 trades; longest losing row 7; best / worst move inside a trade, mean +3.52 / -1.48 %; weeks below zero 0 (1 at the worst of three).
- Own-side, long: 577 $, 151 trades, Oct / Nov / Dec 442 / 48 / 87. Short: 462 $, 251 trades, 212 / 229 / 21.

| under 0.01 %, own-side; trades a grid and $ | wins | stops | small minuses | net |
|---|---|---|---|---|
| October | 121 · 1 172 | 91 · -512 | 4 · -5 | 654 |
| November | 52 · 452 | 30 · -172 | 2 · -2 | 277 |
| December (1 - 18) | 58 · 369 | 45 · -261 | 0 · 0 | 108 |
| all | 231 · 1 992 | 166 · -946 | 6 · -7 | 1 039 |

A win is +8.64 $ on average (231), a stop -5.71 $ (166), a small minus -1.17 $ (6). Every trade of the four grids: `macd-exit/all-coins-step001-trades.tsv` (1 609 rows).

| $ [3-day blocks], drawdown; own-side / worst of three | 2 ms | 4 ms | 8 ms |
|---|---|---|---|
| under 0.01 % | 1 535 [975..2 200], 39 / 1 267 | 1 039 [628..1 503], 42 / 839 | 594 [265..954], 47 / 439 |
| all, orders rest | 2 466 [1 809..3 214], 93 / 1 742 | 1 241, 156 / 726 | 819 [339..1 344], 154 / 445 |

8 ms from a rebuilt store, 6 to 9 $ low.

**Is the step itself the thing** (`all-coins-step.tsv`; lots of all contracts, own-side; each cut at its median): $ a trade (lots a grid).

| inside | step under 0.01 % | 0.01 % and more |
|---|---|---|
| day volume under 54.6 M$ | 3.25 (90) | 0.54 (478) |
| day volume 54.6 M$ and more | 2.33 (302) | 0.34 (268) |
| blow under 6.3 % | 2.74 (223) | 0.79 (346) |
| blow 6.3 % and more | 2.34 (171) | 0.19 (399) |
| NATR rank 1 - 6 | 2.02 (228) | -0.11 (318) |
| NATR rank 7 and past | 3.35 (161) | 1.09 (405) |

## One trade the owner can open

BULLAUSDT long, 15 Nov 05:22:48 (GMT+4). The whole-ms order takes it too: in at 0.02548 (plain 0.02555), out 4 ms later by the stop. -25.9 $ at own-side (plain -28.2), -17.3 at `after`, -7.1 at `last`, -20.1 at the model.

Its loss is between -7.1 and -25.9 $ by the price taken.

## Not checked

- The days are seen; no new days. A critic and a verifier have read the note (`docs/research/reviews/`).
- The queue at our price; the fill is the engine's. A 2 ms and an 8 ms delay change the sum by +90 % / -35 %: the number rests on the 4 ms.
- The rows are many looks at one sample: no row here is a choice.
- The exchange's bound on market orders against the mark price (31 exits a grid could be refused); contracts in their first days; the reader's delay at 50 000 prints a second.
