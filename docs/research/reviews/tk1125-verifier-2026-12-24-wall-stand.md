# TK-1125, H-537 page 2 (PS-1548): can the order before the wall be held - verifier, 24.12.2026

`t3/tk1125-wall-stand` @ dd7f9d3da77b8b8bb78807ab40a5e14d4ab35d19, page `wall-stand-draft.md`, result `kb/task/TK-1125/wall-stand.md`.

**Reading of dd7f9d3da, no landing word: the merged head comes for a delta.** Every number I recounted is right and no text error changes the word. «Can be held: yes» follows from the page's rule, but only at 4 ms of flight and a mark row known after 250 ms, and only on the allowed fills. **Every contract adds nothing to live (-3 .. -47 $). The fine step alone does: +221 $ at live's drawdown, though three coin-days carry it.**

Scope vs owner words: «ух ебать. а марк прайс то я не додумался посмотреть» - the wall is drawn from the mark price, known 250 ms late. «как взять палку ближе к ее концу, иссяканию ее инерции» - ours is the better price in 169 - 172 of 173 - 177 pairs with live. «проверь еще с ебаным шагом цены монеты» - it decides: fine step +0.76 R a lot, coarse +0.19 with the band on zero.
Speed first: my replay read 6 189 coin-days with four step rules in 13 minutes on 3 threads. The 8 % mark store was already deleted, so I looked for hours with a 1 % move first (8 minutes) and fetched 3 398 hours in place of 41 530: 23 s against 472 s. The launcher could do the same.
CI: both runs of dd7f9d3da were cancelled by the next push; the merged head 719b792bc is green in GC and Quality (read, not rerun).

## 1. The main cell from raw prints

Own code: arming at 1 % within 8 % of the wall, row at 250 ms, 4 ms of flight, step from earlier prints, post-only, stop, MACD, exit.

- **429 of 429 fills before the cuts are equal** in arming ms, fill ms, price, step, way out, exit ms, exit price and $ traded beyond. The stop differs by one unit of 1e-8 in 88 (rounding).
- So all 367 of the main cell are equal, and all 96 that the first page did not have.
- The 96: 65 stand within 1 s of a first-page fill, 31 are new. +0.52 R [-0.25; 1.69], 217 $. The other 271: +0.34 R, 372 $.
- Book prices: 319 of the 344 lots I had walked on page 1 are equal. The other 25 differ because the lot is now walked at its cut size.
- **3 of the 367 were never filled.** No taker of the other side traded at our price or beyond in the second, the cut size is 0 $ (GUAUSDT 2, STARUSDT 1). They give 0 $ but +6.1 R to the mean. Without them 364 lots, +0.37 R [0.07; 0.86].

## 2. The budget

- My own ranking, 4 ms before the fill: **the same 367 of 367**.
- Decided 5 ms to 1 s before the fill: 364 - 366 of the 367 stay. In the set at every moment I looked at from 104 to 4 ms before: 362 lots, +0.39 R, 591 $. The choice of the moment does not matter.
- At most 22 orders rest at once. The median at a fill is 1, the 90th of 100 is 9.
- 1x (500 $) for orders and lots together: 335 lots, +0.35 R [0.01; 0.85], 526 $. The 5x are hardly needed.
- **Messages with the push-outs, which the note leaves out:** up to 427 in 10 s and 1 820 in 60 s against 300 and 1 200, on 4 December only. This is an upper bound: 100-ms steps, moves of pushed-out orders still counted. 21 fills stand in such seconds; that whole day makes -41 $.

## 3. The price step

- Both thresholds halved (500 prints, 10 prices) or doubled (2 000, 40): **0 of 429 lots change**.
- 12 lots use today's coarser step (BULLAUSDT 9, AGTUSDT 2, BTCUSDT 1), the rest the day before's. None lacks a day before.
- Nothing reads ahead: the step is fixed before the arming print is counted, my causal code gives the same one 429 times.
- Against the whole day's divisor of page 1: 58 of the 367 at another price, median 0.002 %, at most 0.10 %.

## 4. The delisted contracts

- Nine is right by the tape: last print 09:00 - 09:01 UTC, none after, all SETTLING on 22 December. EPICUSDT (last print 09:11) and PNUTUSDT (11:30) left too, at other times; the main cell has no lot of them.
- The extra five change **one lot** (GUAUSDT, 11.6 $): 387 -> 386 in the strict set, 368 -> 367 in the main cell.
- **The 30 minutes are wrong for some of them, and that was my rule on page 1.** Binance closes new positions earlier:
  - PTBUSDT, MITOUSDT: from 21 October 09:30 UTC, 47.5 hours before (the notice as quoted by a search; [a news page](https://www.onebullex.com/news/articles/binance-sets-october-23-delisting-for-ptbusdt-and-mitousdt-perpetuals) gives the same day, with the year misprinted).
  - GUAUSDT: from 15 December 11:15 UTC, 45.75 hours before; the 30 minutes are for some market makers ([news page](https://en.bloomingbit.io/feed/news/126628)).
  - PROMPTUSDT, PUMPBTCUSDT: 08:30 UTC, 30 minutes before (search result only, page not opened).
  - Not found: 1000000BOBUSDT, HEIUSDT, MOVRUSDT, VELODROMEUSDT.
- 6 lots of the main cell stand in these windows (GUAUSDT 4, PTBUSDT 2). Without them 361 lots, +0.37 R [0.06; 0.85], 577 $, at 1x 542 $. Without the 3 empty lots too: 360, +0.36 [0.05; 0.85]. **The word stays.**
- **It reaches the live rule on every contract:** 21 lots a grid stand in the same windows, -37 $. On the fine step none, for live and for the wall.

## 5. Is «can be held: yes» fair

By the letter yes: +0.38 R, wider band [0.09; 0.85] off zero, 89 % of 386 kept. Two things must stand beside it.

| fills kept of | same ms | within 1 s |
|---|---|---|
| the strict set, 386 (the note's base) | 344, 89 % | 363, 94 % |
| the page's own 421 | **271, 64 %** | 331, 79 % |
| the same without the last half hour, 370 | 271, 73 % | 331, 89 % |

The page asks «how many of its 421 fills», and by the ms that is below its 70 %. The strict base is fair, because the page takes my reading of the mark and the last half hour was never ours to trade. But it must be said. **The lost fills are the good ones:** the 150 lost make +1.04 R a lot, the 271 kept +0.41.

The sentence: **«By the page's rule yes at 4 ms and a row known after 250 ms: +0.38 R [0.09; 0.85], 89 % of the allowed fills (64 % of the page's 421 by the ms, 79 % within a second). Not proven slower: with 20 ms of flight or a row at 500 ms the band is on zero. On every contract it adds nothing beside live.»**

## 6. The fine step: a row, no verdict

**Chosen after the numbers were seen.** Live trades the fine step only, so this is its like. One 500 $ deposit at 1x, live on one clock, mean of four grids, ties in one ms to live:

| | lots | $ | drawdown $ | $ at live's drawdown | more than live |
|---|---|---|---|---|---|
| live, fine step | 406 | 954 | 52 | 954 | |
| wall, fine step | 127 | 456 | 58 | | |
| **both** | 521 | **1 235** | 55 | **1 175** | **+221 (198 .. 242)** |
| both, wall on every contract | 731 | 1 319 | 149 | 465 | -489 |
| both, without the wall's best coin-day | 480 | 1 189 | 48 | 1 289 | +335 |
| both, without its 3 best coin-days | 477 | 1 100 | 60 | 957 | **+3** |
| both, without IRYSUSDT in either (live 881 at 41) | 450 | 1 117 | 46 | 991 | +110 |

- Draws of 3-day blocks: better than live at an equal drawdown in 0.92, difference [-104; 1 387] $; plain $ [41; 593].
- Months, more than live in plain $: October +193, November +19, December +69. At live's drawdown of the month +156, +22, +19.
- The best coin-day is IRYSUSDT on 23 October: 43 of its 127 lots, 174 of 456 $. It is all of IRYSUSDT, so «without the coin» and «without the event» are one test. Then BIRBUSDT 60 $ and AGTUSDT 29 $.
- The wall alone: +0.76 R [0.30; 1.03], without the best coin-day +0.72 [0.28; 1.26], without three +0.52 [0.17; 0.96].
- Slower: row at 500 ms +0.67 [0.25; 0.94], flight 20 ms +0.58 [0.13; 0.85], 100 ms +0.60 [0.00; 0.97]. It holds up better than the whole set.
- **Overlap in time, same coin and side:** 72 of the 127 have a live lot open or closed in the 60 s before, 25 are open together with one, 8 were filled while it was open. In the 72 ours make 284 $, live's 45 lots about -104 $: we buy after live was stopped. The other 55 make 172 $, +0.69 R.
- Our lots push 8 of live's off the deposit (33 $), live's push 4 of ours.

What it is worth: the only form of the wall that adds to live. The $ hang on three coin-days, the days are seen, the cut is ours after the fact. If new days are asked for, this row should be written down before them.

## 7. The rest of the note

Months, sides, sets, rows, 1x deposit, joint book and words: recounted, equal to the rounding. In the joint book ties in one ms move about 25 $: with them by coin name it is -29 .. +16 $ in place of -47 .. -3. Read it as zero.

## 8. Texts

1. `wall-stand.md`, «Step 1 read», replace the first bold sentence by the sentence of section 5 (the text inside «…»).
2. The same, «Fills kept», add two rows: «| the page's own 421 fills, same millisecond / within 1 s | 271 / 331 | 64.4 % / 78.6 % |» and «| the same without the last half hour before a delisting (370) | 271 / 331 | 73.2 % / 89.5 % |», and below the table: «The 150 lost make +1.04 R a lot, the 271 kept +0.41 (verifier).»
3. The same, «The main cell, as built», replace «(Binance as a rule takes no new positions then)» by: «(the verifier's rule; Binance shut new positions earlier for some: PTBUSDT and MITOUSDT 47.5 hours before, GUAUSDT 45.75. 6 of the 367 lots stand there; without them 361 lots, +0.37 R [0.06; 0.85], 577 $)».
4. The same, after «15 of the 367 lots are cut …»: «3 of them to 0 $ (GUAUSDT 2, STARUSDT 1): nobody could have filled them. Without them 364 lots, +0.37 R [0.07; 0.86], the same $ (verifier).»
5. The same, «Messages», replace the last sentence by: «With the budget's push-outs and re-sends it is at most 427 in 10 s and 1 820 in 60 s, over the limits on 4 December only; 21 fills stand there (verifier, upper bound).» Drop the first bullet of «Not checked» up to the semicolon.
6. The same, under the joint table: «**Row, no verdict, chosen after the numbers were seen:** live trades the fine step only. The wall's 127 fine-step lots beside it (one deposit at 1x, live 954 $ at a drawdown of 52 $): 1 235 $ at 55 $, at live's drawdown +221 $ (198 - 242 by grid), better in 0.92 of the draws of 3-day blocks. Without IRYSUSDT in either book +110 $, without the wall's 3 best coin-days +3 $. October +193, November +19, December +69 $ plain (verifier).»
7. `kb/task/TK-1125.md`, item 30, after «yes»: «(64 % of the page's 421 by the ms)», and at the end: «Row, no verdict, chosen after the numbers: the fine step alone, 127 lots, +0.76 R, adds +221 $ to fine-step live at its drawdown, +3 $ without its 3 best coin-days (verifier).»
8. My own record `tk1125-verifier-2026-12-24-before-wall.md`, section 5, last paragraph: the 30 minutes hold for the 5 October contracts at most; for MITOUSDT it is 47.5 hours. Read it with section 4 here.

## 9. Not checked

- Place 0.5 % and the rows of other delays from raw prints: they are the stored lots, recounted.
- The $ and drawdown with the 21 fills of 4 December lost.
- Margin of live's own resting orders beside ours.
- Binance's own pages: they do not open from here. The four notices not found are listed in section 4.
- The end of a cut order that keeps resting after the second.
- The last print is taken as known at once; only the mark row is late.

Scripts: srv `/data/tk1125/vq-quotes/bs0.py` - `bs14.py`, `bsgen.py`.
