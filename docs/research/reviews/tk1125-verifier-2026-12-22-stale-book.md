# TK-1125 verifier: the merge of `t3/tk1125-line-run` and the stale book in every real price (22.12.2026)

Part 1 = the merge head `b5c53728b7f423f7dfb1fb4f41ca2085d7678336`: **LAND**. Part 2 = the fault the coordinator found in `book walk` and its ordered repair (`t3/tk1125-line-late` @ 7848283f9, `walk.rs` `through_tape`): **the fault is real, the rule is right and catches 94 – 97 % of it at 4 / 4; one hole is left, print a second row beside it (§ 3).** No verdict on the money, that is the critic's.

## 1. The merge
- One commit over my LAND d31ca6203, parents d31ca6203 and 71a823985. Against master: 14 files, all of the branch. Only `src/wickentry/book/mod.rs` (+60 −0) and `rings.rs` (+2 −0) differ from both parents; `Line` and its arm stand whole beside `Elsewhere`. Nothing else.
- GC and Quality: success on this head. No conflict with master 670e78802.

## 2. What the fault is, measured
Own reader of the stored books; it gives the told price back exactly on 300 of 300 exits. Stops alone, cells M + L together, $ a grid of four, whole cells (no deposit). «Told» = the last book before the exit; «cut» = the ordered rule; «next book» = the first one stamped after the exit (14 – 15 ms later at the median); «others» = the average price the tape gave to sellers of our side right after.

| | 50 / 100 | 4 / 4, today's rule | 4 / 4, order of `bx=2` first |
|---|---|---|---|
| stops a grid | 323 | 386 | 603 |
| told $ (model) | −1 687 (−1 600) | −562 (−1 591) | **+541 (−2 176)** |
| lots with bids above the last print | 34 % | 77 % | 79 % |
| by how much, median (p90) bps | 8 | 78 (354) | 109 (488) |
| cut − told | −34 | −1 293 | −3 154 |
| next book − told | +36 | −1 362 | −3 345 |
| book 100 ms after − told | +102 | −1 253 | −2 955 |
| others − told | +151 | −1 204 | −2 913 |

- Stops that earn money (+541 $) are the plain sign: no sale can do that. The book is not old by the clock (median 11 – 14 ms, p99 29 – 93), it is older than the move: at 4 / 4 we act inside the crash, at 50 / 100 after it.
- Exits by the MACD hardly feel it: cut −21 $ at 50 / 100, −32 to −34 $ at 4 / 4.

## 3. Is the rule right and enough
1. **Right.** Where the cut bites, the next book says the same: −34 / −29, −1 293 / −1 335, −3 154 / −3 356. In that next book the best bid is back at the old best in only 10 / 5 / 4 % of the lots.
2. **The hole: the last print on the other side.** On 23 % (4 / 4) and 29 % (`bx=2`) of the stops the last print before the exit is a buy at the ask, so the cap stands at the price of the other side, too high for us. There the next book is worse by a further 94 $ and 239 $; where the last print is of our side the cut is already the careful one (+25 / +47 $). That is the whole rest.
   **Print beside it a second row: the cap at the last print of our own side newer than the book.** It gives −38 / −1 430 / −3 480 against the next book's +36 / −1 362 / −3 345, so the two caps hold the next book between them at 4 / 4. Do not take the worst print since the book's stamp: −1 965 / −4 749, too much.
3. **Depth under the last print is overstated too, but our lot does not feel it.** Next book over stale book, sums of $:

| depth under the last print | 50 / 100 | 4 / 4 | `bx=2` first |
|---|---|---|---|
| within 0.1 % | 0.79 | 0.46 | 0.30 |
| within 0.3 % | 0.94 | 0.51 | 0.40 |
| within 1 % | 1.00 | 0.67 | 0.58 |

   Within 0.3 % the median falls from 5 583 to 1 649 $ (4 / 4) and from 6 279 to 1 196 $ (`bx=2`), against a lot of about 330 $. The lot sells below the last print by 12 bps in the cut book and 18 in the next one (`bx=2`: 14 and 23). Enough for one 500 $ deposit; **a larger size may not be read from this walk.**
4. A last print older than the book (12 – 32 lots a grid): −0.4 / 0 / −8 $, no matter.
5. The repair's band arithmetic against my level-by-level walk: −1 / +13 / +18 $ a grid. Good enough.
6. `books_after` takes the first book stamped **at or after** the exit. On 4 – 6 % of the stops that is the very same book, so it controls nothing there; take strictly after.
7. The decision at the order's arrival (does it cross?) had the same fault; 99e66a639 lets the print rule there. The repaired walk is not on srv yet (`line-flight/walk.tsv` has no `tape_px`), so I did not check its run.

## 4. The 4 ms cells: every real number told is void
One 500 $ deposit, $ a grid, […] = 3-day blocks.

| cell | model | told | **cut** | next book |
|---|---|---|---|---|
| M 4 / 4 `bx=0` | +768 | +1 137 | **+671** [365..1003] | +635 |
| M 4 / 4 `bx=2` first | +578 | +1 502 | **+406** [44..807] | +346 [−22..744] |
| M 4 / 4 `bx=2` whole | +847 | +1 455 | **+673** | +669 |
| M 50 / 100 `bx=0` | +377 | +338 | **+315** | +351 |
| M 50 / 100 `bx=2` first | +293 | +228 | **+179** [−80..456] | +261 |
| L 4 / 4 `bx=0` | +709 | +998 | **+643** | +617 |
| **L 4 / 4 `bx=2` first (MAIN)** | +360 | +873 [520..1276] | **+274 [70..494]** | +240 [39..459] |
| L 4 / 4 `bx=2` whole | +580 | +1 094 | **+459** | +463 |
| L 50 / 100 `bx=0` | +388 | +353 | **+337** | +348 |
| L 50 / 100 `bx=2` first | +134 | +105 | **+85** | +105 |

- Cell 401 whole, four grids: model +2 480, told +6 182, cut +1 789, next book +1 555.
- **The label of PS-1485 moves: «Holds» → «Holds in part».** The band stays above zero, the sum is under half of today's rule: 274 against 354 (half of 709, the model price the text names) or 322 (half of 643, today's rule after the cut). Next book: 240, the same label.
- Told, the real price was above the model by up to 2.6 times. After the cut it is below the model in every row.

## 5. `line-check.md` (15 cells, 50 / 100, one deposit)
| cell | told | **cut** | next book | cut − base | word |
|---|---|---|---|---|---|
| M0 | +337 | **+312** [72..567] | +359 | | |
| L0 | +354 | **+337** [110..586] | +360 | | |
| S1 `ml` 50 | +320 | **+291** | +314 | −21 | same |
| S2 `ml` 250 | +407 | **+376** | +395 | +63 [29..103] | same |
| S3 `ml` 500 | +430 | **+394** | +387 | +82 [9..172] | same |
| Q1 quiet 15 s | +291 | **+250** | +322 | −63 [−192..39] | **«не стоит» → «не видно»** |
| Q2 quiet 5 s | +689 | **+635** | +702 | +323 | same |
| Q3 quiet 1 s | +581 | **+508** | +611 | +196 [−66..503] | same |
| W1 order's life | +291 | **+261** | +311 | −51 | same |
| R1 stop 0.20 | +321 | **+276** | +334 | −36 | same |
| R2 stop 0.30 | +333 | **+310** | +354 | −2 | same |
| R3 stop 0.35 | +298 | **+281** | +319 | −32 | same |
| B1 bounce 1 % | +292 | **+240** | +271 | −73 | same |
| B2 bounce 3 % | +255 | **+240** | +266 | −73 | same |
| LQ3 (− L0) | +835 | **+773** | +834 | +435 | same |

- Q1 turns in 40 of 40 seeds of the band (3 of 40 on the told prices). The other 12 words stay.
- MAIN 2 stays «не видно»: by the MACD −2 → −4 [−13..3]; by the stop +72 → +67 [34..106] (next book +39 [1..81]). The timer stays «ours, not proven»: +244 → +196.
- Beside: M0 long +230, short +83, win / loss 1.56, drawdown 48, months +206 / +47 / +59; L0 long +136, short +201, 1.50, 42, +227 / +51 / +59; Q3 drawdown 113, months +461 / +54 / −7.
- At 50 / 100 the cut is the careful side: the next book is **above** the told price (+359 against +337), because the price comes back after the stop. For M0 and L0 the told numbers stand between the two.

## 6. `new-list-reading.md` (fill rule, one deposit)
| | told | **cut** | $ a trade | win / loss | without the ten best |
|---|---|---|---|---|---|
| X3 added | +190 | **+150 [−23..339]** | 0.81 → 0.64 [−0.09..1.47] | 1.28 → 1.21 | +34 → **−6** |
| `a` added | +201 | **+164 [−111..478]** | 0.87 → 0.71 [−0.47..2.17] | 1.36 → 1.34 | −110 → −146 |
| X3 old | +299 | **+283 [86..488]** | 1.36 → 1.29 | 1.50 → 1.46 | +100 → +85 |
| `a` old | +316 | **+272 [−109..669]** | 1.43 → 1.23 | 1.61 → 1.56 | −25 → −68 |

- **The label «держит стакан (виденные дни)» stays**, both sums are above zero. **The words about X3 do not:** its band crosses zero now, and without the ten best trades nothing is left.
- MAIN, $ a trade: X3 −0.24 → −0.41, `a` −0.62 → −0.77; old −0.19 → −0.26 and −0.25 → −0.44. A +45 → +37, B +165 → +132 (`a`: A +52 → +42, B +178 → +152).
- Whole cells of `new-list/walk.tsv`: X3 +835 → +769, `a` +681 → +607, the twin +940 → +865. Your 22 – 43 $ fits the cells under the deposit, not the whole ones.
- Only 14 % of the added trades have a stored book hour (A 51 %, B 3 %). For the rest the cap by the print is all there is: no next book to hold it against without a download.

## 7. Older pages, all at 50 / 100
The cap alone, whole cells, $ a grid; their words were not counted again.

| page | sum told | the cap takes |
|---|---|---|
| PS-1471, cell 4 | +428 (+401 on a deposit) | −26 |
| PS-1471, ladder cells | +3 774 … +5 946 | −141 … −461 |
| PS-1476, cells 12 / 40 / 61 | +428 / +306 / +384 | −26 / −42 / −21 |
| blow-elsewhere, the stops (779 / 744) | | −185 / −163 |

**To be walked again: MAIN 2 of blow-elsewhere** («the book at the exit + 0.15 s less the book at the exit», −36 $). It subtracts the stale book itself, so its sign is open. Not counted by me.

## 8. Lines to replace
1. `kb/task/TK-1125/line-check.md`, the cells and the map: the column «cut» of § 5; Q1's word «не видно»; under MAIN 2 «by the stop, beside» +67 [34..106]; the timer's row «the fill» M0 +312, Q3 +508 (113), Q3 − M0 +196, Q1 − M0 −63. The two other deposit rows need the same cut, not counted.
2. `kb/task/TK-1125/macd-exit/new-list-reading.md`, the answer's table: § 6. Point 1: «Both sums are above zero, both bands cross it; without the ten best trades X3 has −6 $, `a` −146.» Point 2: «MAIN −0.41 on X3, −0.77 on `a`; the old list −0.26 and −0.44.» Point 3: «A +37 $ on 58 trades, B +132 on 178.» Months, sides and the price-step table: from the repaired walk, not counted.
3. The card TK-1125, where M0 / L0 stand at +337 / +354: «+312 / +337 after the cut at the last print; +359 / +360 in the next book».
4. Every page or message with a real price at 4 ms: strike it, take § 4 or the repaired walk.

Not checked: the repaired walk's own run; orders set off the extreme; books of the added coins; the entry side at 50 / 100; words of the older pages.

Scope vs owner words: «проверь еще с ебаным шагом цены монеты» - the step was settled in the LAND of d31ca6203, the merge does not touch it; «не забывай проверять себя в спеке на хуйню» - every told real price recounted, two words move (Q1, PS-1485).
Speed first: stored books and the tick store, scripts of 1 - 60 s, no engine, no build, nothing downloaded.

LAND t3/tk1125-line-run b5c53728b7f423f7dfb1fb4f41ca2085d7678336
