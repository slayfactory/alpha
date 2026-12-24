# TK-1125, H-537 (PS-1547): a limit 1.5 % before the exchange's wall - verifier, 24.12.2026

`t3/tk1125-before-wall` @ 13168387f74f64727bd985307abd66ab6c12995d, note `kb/task/TK-1125/before-wall.md`.

**Verdict: LAND, with the seven texts of section 9.** No bug: my own replay gives the same 421 lots, and «candidate on seen days: yes» also holds on strict terms. **The money does not hold at the size written:**

| each row adds to the one above | lots | R a lot [3-day blocks] | $ plain | $ on one deposit at 1x (drawdown) | joint book at live's drawdown, more than live alone |
|---|---|---|---|---|---|
| the note | 421 | +0.83 [0.45; 1.27] | 1 739 | 1 596 (76) | 1 518 - 1 781 $ |
| exits at the book and size cut, as live is charged | 421 | +0.63 [0.30; 1.01] | 1 163 | 1 006 (89) | 501 - 616 $ |
| without the last half hour before a delisting | 371 | +0.58 [0.28; 1.00] | 945 | 788 (89) | 326 - 421 $ |
| **mark row known after 250 ms, not 95** | **387** | **+0.47 [0.14; 0.95]** | **774** | **622 (125)** | **-9 .. +35 $** |
| after 500 ms | 414 | +0.37 [0.06; 0.87] | 660 | 510 (149) | -255 .. -297 $ |

A lot still earns; beside the live rule it adds $ only by adding drawdown, unless the row is known faster than our recorder gets it.

Scope vs owner words: «как взять палку ближе к ее концу, иссяканию ее инерции» - the order does stand nearer to the end (better than the live entry in 177 - 181 of 188 - 195 pairs); that the wall is the reason is not shown, and the note says so. «если 5 стоп, тогда должна быть минимум 5 прибыль» - holds: 13.00 against 4.70 $ in the note, 11.75 against 5.45 $ on strict terms.
Speed first: step 0 took 135 s, exits 29 s, reading 1 s (5 threads). My replay: 5 379 coin-days with four delays in 14 minutes on 3 threads; the book walk of 421 lots 2 minutes.
CI of the head: GC success, Quality success (read, not rerun).

## 1. What the robot knew

Own code from raw prints and mark rows: arming, moves, 4 ms of flight, post-only, fill beyond the price, both MACDs, stop, exit. **At 95 ms 421 of 421 lots are equal** in fill ms, price, stop, way out, exit ms and exit price. Nothing is read ahead.

| row known after | fills | of the 421 | R, tape [3-day blocks] | $ | R, book exits | $, book, size cut |
|---|---|---|---|---|---|---|
| 95 ms (the note) | 421 | 421 | +0.83 [0.45; 1.27] | 1 739 | +0.63 [0.30; 1.01] | 1 163 |
| 250 ms (the recorder's 99th: 244) | 437 | 382 | +0.74 [0.37; 1.25] | 1 623 | **+0.52 [0.16; 0.95]** | **988** |
| 500 ms | 465 | 362 | +0.69 [0.33; 1.18] | 1 597 | +0.43 [0.08; 0.85] | 857 |
| 1 000 ms | 501 | 335 | +0.66 [0.34; 1.11] | 1 653 | not counted | not counted |

The delay alone does not kill it. A third of the $ (615 of 1 739) comes from 76 lots filled 10 - 50 ms after the arming print. Without the fills of the first 50 ms: +0.63 R tape, +0.41 R book, 542 $ with the cut.

## 2. The exits

- From the arrival of our order to the print the note fills it on: median 10 ms, 90th 298 ms. Stops 2 / 82 ms, MACD exits 31 / 483 ms. 13 lots wait over 1 s, one of them 1 159 s.
- The later the print, the kinder it is against the book at our arrival: mean -0.16 % at 0 - 5 ms, -1.47 % at 100 - 1 000 ms (52 lots), -6.2 % over 1 s (7 lots with a book).
- `book walk --beyond-after`, our own sizes: 392 lots have a book, +0.78 R becomes +0.57, 1 538 $ becomes 1 117. The other 29 have a frozen feed (13 are 1000000BOBUSDT) and stay at the tape's price: all 421 give **+0.63 R, 1 318 $**. Stopped lots lose 1.10 R in place of 0.94.
- Stops while the wall forbids: at the arrival the book stood beyond the wall in 11 of 192 (row before) and 8 (row after), in 5 by both rows (-27 $ in all). The stop's own print stood beyond in 3 of 195. A small matter.

## 3. The size

**The lot is not cut** (`size = min(5 $ / risk, 500 $)`), the live rule's is (`fc=100`). In the second after the fill 26 000 $ trade at our price or beyond at the median, 768 $ at the 10th of 100. 20 lots are too large, 15 of them by more than twice (GUAUSDT 7, 1000000BOBUSDT 4), and they carry 312 $ of the 1 739. With the cut: 1 506 $ by the tape, **1 163 $ by the book**. R a lot does not change.

## 4. Can one account hold it

- Sends and moves in the worst 10 s: **3 293 against a limit of 300**; in the worst 60 s: **14 999 against 1 200** (4 December 22:47 UTC). Over the limit are 71 ten-second windows on 8 days and 14 minutes on 5 days. Orders without a price (hours whose mark rows were not fetched) send nothing here, so this is a lower bound.
- 63 of the 421 fills stand in such seconds. They make 158 $ by the tape, 96 $ by the book with the cut: losing them all costs a tenth.
- **A cap costs little.** Nearest to the price first, decided 100 ms before the fill (book, cut, of 1 163 $): at most 1 order 374 lots, 832 $; **2 orders 395 lots, 941 $; 5 orders 407 lots, 1 033 $**; 10 orders 414 lots, 1 060 $; 20 orders 419 lots, 1 175 $. Decided 6 ms to 1 s before the fill the row for 5 orders stays within 1 022 - 1 087 $. A fill younger than that is ranked among the orders at rest when it first stands.
- The 1x deposit row counts open lots only. Every resting order of about 240 $ needs margin too: at 1x two fit.

## 5. Read ahead

- Arming, MACD bars (acted on at the bar's close + 4 ms), busy side, stop: nothing found, my replay uses no later data and gives the same lots.
- No fill print stands beyond its own stop (0 of 421), so the stop's first look costs nothing.
- The 180 fills within 60 s of the last close: +0.62 R tape, +0.37 book, 299 $. The other 241: +0.98 / +0.82, 864 $. They are weaker, not a leak.
- **The price step is read ahead.** It is the divisor of the whole day. PUMPBTCUSDT and 1000000BOBUSDT trade on 0.00001 all day on 5 October; only the prints of their settlement at 09:00 UTC stand on 0.0000001. All 45 fills of the two are at prices that could not be sent. In all 99 lots are off the step in force (median 0.008 %, at most 0.41 %). Put on it, away from the wall, all 99 still fill and lose 2.6 R together, 0.006 R a lot of the 421. Harmless here, wrong in the engine.

**50 of the 421 fills stand in the last half hour of a contract that is delisted at 09:00 UTC:** PUMPBTCUSDT 27, 1000000BOBUSDT 16, PROMPTUSDT 1 (5 October), MITOUSDT 6 (23 October). They make 396 $ of the 1 739, 217 of the 1 163. Binance's notices for other contracts shut new positions 30 minutes before the settlement, some 60 ([10 February 2026](https://www.binance.com/cs/square/post/36056289961865)); I have this from a web search, the pages were not opened. The notices of these four I did not find. Until they are read, these lots do not count. 28 of the 29 frozen books are from the last day of these four. The live rule has 11 - 13 such lots a grid, worth -16 to +19 $.

**Corrected later the same day:** the 30 minutes hold for the 5 October contracts at most (a search result says so for PROMPTUSDT and PUMPBTCUSDT); for MITOUSDT new positions shut 47.5 hours before the settlement, see `tk1125-verifier-2026-12-24-wall-stand.md`, section 4.

## 6. The bounds of 22.12 in October

176 M prints on the 165 coin-days with a fill. 225 stand more than 1 % beyond our wall on its own side, in 6 of 102 coins: NILUSDT 120, IRYSUSDT 54, IOTXUSDT 33, DOSUSDT 10, ARKUSDT 6, KOMAUSDT 2. Without these six: 321 lots, +0.89 R tape, +0.66 book, 1 060 $. The bounds do not make the result.

## 7. The false walls

- Stop distance the same (median 2.03 % at every wall), exits the same code. Hours differ: the false walls fill in more coin-hours (219 - 683 against 145).
- +0.43 at 13 % to +0.72 at 15 %: +0.29 [-0.12; 0.62]. Not a step the sample can see. Against all false walls together +0.49 [0.03; 0.94], but R grows with depth anyway, so the note's line is the fairer test and «the wall adds: no» stands.
- What does differ is the way of losing: 52 % stopped at the true wall against 72 % at 13 %.
- The line is read with tape exits. A false wall has more stops, and stops lose the most to the book; not recounted.

## 8. The joint book with live, one deposit at 1x

The note's 2 665 - 2 721 $ come out the same to the dollar. But live is charged the book there and H-537 the tape. Four grids each:

| H-537 as | $ | drawdown $ | $ at live's drawdown |
|---|---|---|---|
| the note (tape, no cut, 95 ms) | 2 665 - 2 721 | 134 - 143 | 2 837 - 3 087 |
| book, cut | 2 142 - 2 174 | 168 - 179 | 1 820 - 1 922 |
| the same without the last half hour | 1 914 - 1 972 | 168 - 179 | 1 627 - 1 743 |
| **the same, row at 250 ms** | **1 678 - 1 746** | **188 - 199** | **1 303 - 1 379** |
| the same, row at 500 ms | 1 622 - 1 666 | 228 - 239 | 1 045 - 1 089 |

Live alone: 1 306 - 1 352 $ at 147 - 153 $ (without its lots of the last half hour 1 301 - 1 351). Overlap: 188 - 195 of the 421 fills, as written; there ours make 305 - 361 $ on the book with the cut, not 644 - 700.

The page's conditions on the strict row (387 lots, 250 ms): both bands off zero, halves +0.76 / +0.25, without IRYSUSDT +0.42, without 4 December +0.58, mean win 11.75 $ against 5.45 $. **All hold.** December alone is +0.13, without the 10 best lots +0.23.

## 9. Texts

1. `before-wall.md`, after the bullet «Main cell …»: «On the live rule's terms (exit at the book's mended price, size cut to what trades at our price in the next second) the same 421 lots give +0.63 R [0.30; 1.01], 1 163 $ plain, 1 006 $ on one deposit at 1x (drawdown 89 $). Without the 50 fills of the last half hour before a delisting and with the mark row known 250 ms after its stamp: 387 lots, +0.47 R [0.14; 0.95], 774 $ plain, 622 $ on one deposit (drawdown 125 $). The word «candidate» holds on both (verifier).»
2. The same, under the joint table: «Live is charged the book here, H-537 the tape. On equal terms both make 2 142 - 2 174 $ at a drawdown of 168 - 179 $; without the last half hour before a delisting and with the row at 250 ms 1 678 - 1 746 $ at 188 - 199 $. At live's drawdown that is 501 - 616 $ and -9 .. +35 $ more than live alone (verifier).»
3. The same, «Not checked», replace the first two bullets by: «The size is not cut to the traded $, unlike the live rule's: 20 lots are too large and carry 312 $ of the 1 739. A market exit refused by the price bound: 5 of 195 stops, 27 $ (verifier).» and «Our own order's effect on the book.»
4. The same, after «Orders resting at once»: «Sends and moves reach 3 293 in 10 s and 14 999 in 60 s against the exchange's 300 and 1 200, on 8 days. 63 of the 421 fills stand in such seconds and make 158 $ of the 1 739. With at most 5 orders at rest, nearest to the price first, 407 of the 421 fills stay (verifier). Resting orders need margin too; the 1x row does not count it.»
5. The same, «As built», replace «The price step is the greatest common divisor of the day's prices.» by: «The price step is the greatest common divisor of the whole day's prices, which reads ahead: the settlement prints of PUMPBTCUSDT and 1000000BOBUSDT on 5 October 09:00 UTC make the step of their 45 earlier fills too fine. 99 lots stand off the step in force; on it all still fill, 0.006 R a lot less (verifier).»
6. The same, a new bullet in «Not checked»: «50 fills (396 $ of the 1 739) stand in the last half hour before a delisting at 09:00 UTC (PUMPBTCUSDT 27, 1000000BOBUSDT 16, MITOUSDT 6, PROMPTUSDT 1), when Binance as a rule takes no new positions; its notices for these four are not read (verifier).»
7. `kb/task/TK-1125.md`, the H-537 state line, after «1 739 $ plain on seen days»: «(on the live rule's terms, without the last half hour before a delisting and with the row at 250 ms: +0.47 R, 774 $, and nothing more than live alone at its drawdown)».

**Before it lands:** `kb/task/TK-1125.md` conflicts with master 064c22611 (both add at the end; keep both). `src/wickentry/mod.rs` merges by itself. The merged head needs its own CI.

## 10. Not checked

- The caps and the message limits with the row at 250 ms: both were read at 95 ms.
- Binance's own delisting notices for the four contracts.
- The 29 lots with a frozen book: their exits are the tape's.
- The false walls and the neighbours (0.5 %, 1 %, 2 %, target) on the book. The 0.5 % row (+1.98 R) must not be quoted before that.
- Flight above 4 ms at the peaks, when the exchange itself is slow.

Scripts: srv `/data/tk1125/vq-quotes/bw0.py` - `bw16.py`, `bwf/walk.sh`.
