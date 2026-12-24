# TK-1125, H-536 (PS-1546): one clock for the news of a refusal and of a fill - verifier, 24.12.2026

`t3/tk1125-reject-news` @ c3f46eb62cb0661a7a711ecde297260ace2aafae, note `kb/task/TK-1125/reject-news.md`.

**Verdict: LAND.** Every number I recounted is right: 954 $ is the live rule with the late stop and nothing else. Five texts (section 7); the dear one: **most of the -55 $ is the price of the exit, not the 4 ms.** The card conflicts with master, see section 7.

Scope vs owner words: «2 раза не попали в сделку, на третий идеально попали» · «и 4мс даже длинная задержка для колокации» - the note asks when the next order can leave and says what stays unmeasured until live orders. In scope, no rule changed.
Speed first: one engine turn of 6 minutes for four cells and two gates, the readers under 5 minutes. My own pass: raw prints around 3 639 orders cut in 2.5 minutes, 3 threads, no engine.
CI of the head: GC success, Quality success (read, not rerun).

## 1. The 954 $ (4 / 4)

- All seven cells from the stored rows by my own books, fine step: 1 009 / 1 132 / 1 100 / 1 046 / **954** / 575 / 594 $; every contract 1 334 / 1 487 / 1 447 / 1 390 / **1 262** / 835 / 854. Drawdowns, lots, months, sides equal.
- **Nothing else moved.** 5 283 lots (four grids) have the same keys as live. 4 658 have the same exit ms and price. 625 stops trigger before fill + 4 ms; my own search on raw prints (sent at fill + 4, arrives fill + 8, first print of a taker on our side) gives the stored ms in 625 of 625; 520 of them differ from live. At 1 and 2 ms 2 752 of 2 752 and 2 740 of 2 740 stops equal.
- 4 / 4 less live: -55 $, blocks [-104; -18], coin-days [-93; -21]. Every contract -72 [-174; +18].

**What the -55 is made of.** 41 moved lots a grid, fine step:

| price of the exit | live $ | 4 / 4 $ | difference |
|---|---|---|---|
| mended (the note, the page's choice) | 1 009 | 954 | -55 [-103; -18] |
| the same, not beyond both books and the tape | 1 021 | 974 | -47 [-93; -13] |
| the book before the exit | 1 068 | 1 035 | -33 [-76; +4] |
| the first book after it | 1 000 | 998 | -2 [-6; +1] |
| the tape's own-side print (moved lots only) | | | +13 [-45; +72] |

- The books of these exits are 14 - 16 ms old at the median and the exit moves by about 4 ms. The mended price stands 72 bps under the tape's own print at the new exit, 23 at the old one.
- Two blows give 26 of the 55: QUSDT short, 17 October, and IDOLUSDT long, 29 October. Their mended price is worse than both books around it.
- On the fine step 4 / 4 is under live at every book price, so the page's rule gives the same word. The size of the step is a matter of price: 2 to 55 $. The band of the note holds the days, not this.

## 2. What still acts sooner than it could

| what | count | $ a grid |
|---|---|---|
| the side freed after an exit, the taking back (`bf`) | 0 of 13 249 orders leave within 1 s of the end of the order or lot before on the same coin and side | 0 |
| the MACD exit | the earliest signal is 2.6 s after the fill (every contract 0.7 s) | 0 |
| the deposit freed at the exit | 8 ms later: the same 406.25 lots | 0 |
| the size | fixed at the send by the blow; the cut by the next second's prints takes no lot at fixed sizes (`tk1125-verifier-2026-12-23-leverage-2.md`) | 0 |
| **the stop at the news** | **24 of the 42 early lots are back inside the stop when the robot learns of the fill** | **-40 .. -46** |

- **The last row is a choice nobody has written down.** 4 / 4 leaves if any print since the fill stood beyond the stop. A robot can do that: it holds the prints and the time of its fill. A robot that looks at the present price keeps these 24 lots; 21 - 22 are stopped later. That costs -40 .. -46 $ more, [-106; +13], by tape prices, out by the next stop or after 10 s .. 15 min (every contract -64 .. -73). The band touches zero.
- A reply later than f + 4 ms is not in the range. By tape prices, against live: 4 ms +13, 6 ms -38, 8 ms -69 [-203; +37], 12 ms -110, 20 ms -149 $. Only live orders tell.
- So 954 does not move by any clock left in the engine. It moves by the look back (about -45), by the exit's price (-2 to -55 already in it) and by the measured r and f.

## 3. The key `nr` on raw prints; the new and the moved lots

- Own replay of every order of cells 1504, 3400, 3401, 3402 from raw prints. Of the orders with a refusal, unique: 608 of 609, 533 of 534, 542 of 543, 572 of 573 equal in the ms of the arrival and of the fill, the price and the count of refusals. The 90 orders my replay does not give are the same 90 in every cell: `nr` is not in them.
- Blind counts equal: refused twice 96 / 132 / 124 / 116, after a refusal 50 / 65 / 63 / 55 lots; 8 ms 11 new.
- New lots of 0 / 0: 17 a grid, +169 $ (+33.9 R), 15 won, 10 coins, 13 days. AINUSDT 27 October gives 70 $, QUSDT 43.
- **All 17 on the tape, not ten: the price of each order is the extreme of the prints up to its send**, to the tick, and the last print at its arrival stands on the good side. Known at the send on the page's clock (r = f).
- **One of the 17 is no second order:** QUSDT short, 13 October 19:20:17 GMT+4, +13.8 $, never refused. The same order fills in live too; there the 500 $ are held by a lot of another coin that 0 / 0 does not have.
- 13 of the 17 fill within 2 ms of the arrival, 14 within 4. That is why 2 / 2 keeps only 8.
- Moved, 28 a grid (the note 27: one lot has the same ms and another price): 24 fill earlier, at a price 25 bps worse at the median; 112 -> 75 $, stopped 9 -> 13.

## 4. The five orders

All five as in the note, in all four grids. FIGHTUSDT, 14 December 18:32:06.860 GMT+4: sent +0, arrives +4 at 0.041562, last print 0.041672, refused; sent +15, arrives +19 at 0.043257, last 0.04418, refused; then 0 / 0 sends at +20, arrives +24 at 0.0442, last 0.0421, fills at +25; live sends at +24, arrives +28 at 0.044339, last 0.041945, fills at +34. 13.9 against 14.0 $. The wait from +4 to +15 is not the news: from +5 to +14 no whole ms ends 2 % back.

## 5. The two red tests

The tape was wrong, not the code. The order is a buy at 94.0; the old tape ends before the arrival at 94.1, above it, so the engine let it rest: (94.0, 2 100, 2 104, 0 refusals), as it should. With 93.95 it is refused. `blow.rs` is the same file at 9ec4e8519 and at the head.

## 6. A look forward: the next order at the print that goes through ours (counts, no verdict)

Cell 1504, sends a grid, my replay. «Through» = a print beyond our price after the send, up to the arrival.

| | fine step | every contract |
|---|---|---|
| refused; such a print stood before | 120 of 120 | 255 of 255 |
| - first such print, ms before the arrival: 3 / 2 / 1 / in its ms | 84 / 17 / 12 / 7 | 165 / 41 / 30 / 19 |
| - and 2 % back from the new extreme before the arrival, so the rule could send | 110 | 226 |
| not refused though such a print stood (both would rest) | **310** | **735** |
| - of them the first order fills later | 215 | 476 |
| - and 2 % back before the arrival | 290 | 696 |
| no such print, rests | 548 | 2 462 |

- The print stands before every refusal, mostly 3 ms before it. But in 72 % of the sends with such a print (every contract 74 %) the order is not refused: the price is back by the arrival. Two orders would then rest, and the first one fills in 215 of 310.
- By the page's clock the next order would arrive 1 - 4 ms after the first, against 4 in 0 / 0 and 8 in live.

## 7. Texts

1. `reject-news.md`, after «(4 / 4).» of the first paragraph, add: «Most of the -55 $ is the price of the exit, not the 4 ms: the books of these exits are about 15 ms old. The same lots at the book before the exit give -33 $, at the first book after it -2 (live 1 000, 4 / 4 998), at the tape's own-side print +13 [-45 .. 72]. On the fine step 4 / 4 stays under live at every book price (verifier).»
2. The same, «What the sample can and cannot see», replace «A difference smaller than 160 $ is not seen. Every difference between a one-clock row and the stored cell is smaller than that.» by: «Between books with other lots a difference smaller than 160 $ is not seen; 0 / 0, 1 / 1 and 2 / 2 are all smaller. 4 / 4 has live's own lots, its band is its own (-55 [-103 .. -19]) and holds the days, not the price of the exit.»
3. The same, «Not looked at», replace the second bullet's first half «`stop-news` does not ask whether the MACD signal would fill between the old and the new stop;» by: «No MACD signal stands between the old and the new stop (the earliest is 2.6 s after the fill), and no order leaves within 1 s of the end of the one before, so `bf` after an exit or a taking back is worth 0 $ (verifier);», and add a bullet: «4 / 4 looks back: at the news it leaves if any print since the fill stood beyond the stop, though in 24 of the 42 early lots a grid the price is back inside. A robot that looks at the present price only: -40 .. -46 $ more [-106 .. 13] (verifier, tape prices). The look back belongs into the spec.»
4. The same, «New and lost lots», add: «One of the 17 (QUSDT short, 13 October, +13.8 $) was never refused: in live the deposit is held by another coin's lot. 13 of the 17 fill within 2 ms of the arrival.»
5. The same, under the fine table: «МПП / МПУ of 1 / 1, 2 / 2 and 4 / 4 are read with the stop's old exit; with the later one 4 / 4 has МПУ -0.89 (every contract -0.94) (verifier).»

**Before it lands:** `kb/task/TK-1125.md` conflicts with master 064c22611 (records-5 landed during this check). Keep master's 25 - 27; this branch's item 26 becomes 28, its old item 25 goes (it is master's 26). The merged head needs its own CI and a look at the card only.

## 8. Not checked

- Whether the last print is a fair witness of the best price at the arrival: the engine refuses by the last print, not by the book.
- The engine's exits of the new lots from my own MACD; they are the stored rows.
- My price of the «present price» robot is the tape's, without its MACD exit; a horizon stands in for it.
- 9800 (8 ms, 0 / 0) order by order; only its books and counts.

Scripts: srv `/data/tk1125/vq-quotes/rn0.py` - `rn16.py`.

## 9. The delta, `t3/tk1125-reject-news` @ 3a9da5581 - LAND

- One merge: c3f46eb62 and master 064c22611 are both in, no file and no line of either is lost, no conflict with master. Against a clean merge only the card, the note and this record differ; `src/wickentry/book/mod.rs` is the automatic merge.
- The five texts stand in `reject-news.md` word for word. The card holds 24 - 28 once each, 25 - 27 are master's, 28 has the right numbers (954, 1 132, 1 009; 998 against 1 000; 40 - 46 $).
- `kb.py check`: 0 errors. CI of this head: GC success, Quality success (read, not rerun). No new counting.
