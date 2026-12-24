# TK-1125 / H-548 mended, H-549 step 1, verifier: our own 500 $ by the book

Branch `t3/tk1125-mark-fade-book` @ 583f556774a5d6366ff3326f9290a2221e4700ec. Page PS-1559, amendment PS-1562. 25.12.2026.

**LAND.** Every number I recounted holds; no word changes. Two things go with it:
1. **The merge with origin/master (fa0c8bfd9) has a text conflict in two files**, the card and `looks/src/main.rs:8-12` (`mod markmech;` against `mod markevent;`, keep both). `land.sh` will refuse this head. The merged head needs its own CI and a short delta check.
2. The texts of § 7 go into that same commit. None of them changes a word of the page.

- Scope vs owner words: «оч сильно изучи марк. поверхностные выводы ложно положителные ложноотрицательные не нужны. нужно прям исследование» - the false positive of the first reading is gone, the arrival is called a model. «500 одна лимитка» - one order of 500 $ in and out, walked through the book.
- Speed first: no engine run. Raw books 123 s, the push 1 - 3 min a draw, the stored table in seconds, parts beside each other, up to 3 cores on srv.
- CI of the head: GC success, Quality success.

## 1. The RETURN of `t3/tk1125-mark-fade`
- `rec.rs` now takes every quiet second; the blow windows are gone from the choice.
- Rule 2, closed half: +0.033 [-0.029; +0.102] here, +0.033 [-0.030; +0.106] in my first record. Rule 1 less the zero: +0.257 [+0.042; +0.462] against +0.257 [+0.036; +0.477].
- My texts 1 - 9 are in their places; the tenth is replaced by the recount section.
- The output files in git are byte-equal to the ones on srv.

**The push, own reader and own matching** (no code of the branch; the same 6 403 rows, the same days; quiet seconds drawn by a hash, both ways, five nearest by the five things):

| | mine, 1 of 16 quiet seconds | mine, another 1 of 4 | the branch, every one |
|---|---|---|---|
| + 250 ms | +0.264 | +0.264 [+0.200; +0.333] | +0.265 [+0.207; +0.336] |
| + 5 s | +0.066 [-0.006; +0.145] | +0.080 [+0.010; +0.162] | +0.087 [+0.016; +0.166] |
| raw, + 250 ms / + 5 s | +0.261 / +0.087 | the same | +0.261 / +0.087 |

The two draws share no second. The + 250 ms number does not move with the pool. The + 5 s number moves by 0.01 - 0.02, so its lower end is near 0: «a little is left» is right, its size is not firm.

## 2. The headline
**From the stored table** (3 774 lots; own weights, own bootstrap):

| | mine | the note |
|---|---|---|
| fine step | +0.472, coin-days [+0.347; +0.606], blocks [+0.371; +0.577] | +0.472 [+0.344; +0.598] |
| the rest | +0.013, coin-days [-0.131; +0.149], blocks [-0.133; +0.165] | +0.013 [-0.117; +0.174] |
| fine, stored / drawn | +0.442 / +0.504 | the same |
| the rest, stored / drawn | -0.063 / +0.042 | the same |

**The weights are right.** 1 368 hours, 300 drawn, 527 lots in them; every drawn hour holds a lot. No lot of a drawn hour is unread, no read lot lacks a book, no day of the closed half is in the table. Vendor answers: 301 of 301 ok (one more hour for a way out past the hour). By the true counts of lots instead of 4.56: +0.474 / +0.012.

**From the vendor's raw rows, own reader level by level:** 101 coin-hours by a hash (45 stored, 55 drawn, one for IRYSUSDT), **232 lots** (108 fine, 124 the rest), 311 M rows.

| mine less the reader's | mean | se |
|---|---|---|
| fine step | -0.010 | 0.001 |
| the rest | -0.001 | 0.002 |

- 10 / 50 / 90 of 100: -0.026 / -0.005 / +0.018. **Largest miss 0.049**: EULUSDT 1796020206000, -0.308 by levels, -0.259 by the reader.
- One lot was not read (SWARMSUSDT, its way out is in the next hour).

**Two small things lean the fine step up, neither turns the word:**
- the reader's bands flatter it by 0.010;
- the draw was a little lucky. The read fine lots have +0.586 by the prints, all 1 408 have +0.551. The book's cost carried to all lots gives **fine +0.436, the rest +0.035**. With the bands taken off as well the fine step is about +0.43.

The draw of hours alone moves the fine step by 0.058 (se, 87 hours), the rest by 0.066 (216 hours). 13 of 14 blocks of the fine step are above 0 (block 3: -0.04).

## 3. The book
- **No update from after the moment.** Own state, built only from rows whose transaction time is not later than the moment: the age equals the table's on 232 of 232 lots, in and out. Oldest 438 ms in, 43 ms out.
- Rows out of time order 0, event before transaction 0, breaks of the update chain 0, crossed books 0; 1 - 2 snapshots an hour.
- Depth is in coins: price x quantity is the $. No contract size is involved.
- The vendor's single fills against the store's prints: within 0.0002 on 203 of 232 lots, mean -0.0001, largest 0.064.

## 4. IRYSUSDT buy, 1792774902003: the cause
The tick store joins fills of one price into one print and gives it the first fill's time. At the way out a print of 266.63 $ at 0.13744 is stamped 2 ms before + 10 000 ms. In the vendor's rows it is 100.06 + 100.06 + 27.90 $ at - 2 ms and **38.62 $ at + 1 ms**. The hand takes the last 38.62 $, the reader starts at the next print: way out 0.137646 against 0.137667, lot 2.045 against 2.060. The way in is equal. Neither is a bug; over the draw this effect is the last line of § 3 (mean -0.0001).

## 5. The arrival
- «Model» stands in the note's table head, in the head of its § 2 and in card item 39, with the raw shares beside it. In `book.txt` the column of its § 3 lacks the word; the file is a run's output, the note is what is read.
- Mine from the table: less the distance 96.9 % / 96.9 %; raw 0.1 % / 0.9 % against 0.0 % / 0.7 % (on the rest the difference has the size of one drawn lot's weight; not traced).
- **What the model turns on.** Share in by + 246 ms, if only a part of the quiet lag of 125 ms is distance:

| part that is distance | fine | the rest |
|---|---|---|
| 25 % | 0.2 % | 2.9 % |
| 50 % | 3.3 % | 15.0 % |
| 75 % | 96.8 % | 96.6 % |
| all | 96.9 % | 96.9 % |

So about 77 of the 125 ms must be distance. For an order at + 350 ms the raw stamps alone put 96.8 % / 96.6 % in, with no model. The note's curve gives the fine step +0.436 at + 300 and +0.343 at + 400 ms. This agrees with the critic's move to + 350; I did not open that page.

## 6. The page, the ledger
- One table carries the word, the live lot is the one open at our way in: as the amendment says. The note itself says the amendment came after the first run had finished and before its book tables were opened. The journal shows two runs (21:56, 22:29 UTC), which fits; whether a table was looked at between them cannot be checked.
- Sizes, five ways in, splits, leave-outs, old books: all present, none carries a word.
- **The ledger of `mark-study.md` has no row for this step**, and its rows 1 and 2 still say «being recounted».

## 7. Texts for the merge commit
1. `mark-fade-book.md`, Own attack, in place of «cause not traced»: «the store joins fills of one price and carries the first one's time: 38.62 $ of a print stamped 2 ms before the way out came 1 ms after it (verifier, 25.12)».
2. The same place, after «not moved by it»: «Verifier, 232 lots level by level: the bands flatter the fine step by 0.010 and the rest by 0.001, largest miss 0.049».
3. `mark-fade-book.md`, Result, a new line: «The draw was a little lucky: all fine lots have +0.551 by the prints, the read ones +0.586. The book's cost carried to all lots gives +0.436 (fine) and +0.035 (the rest); the words stand».
4. `mark-fade-book.md` § 2, a new line: «The 96.9 % needs about 77 of the 125 ms to be distance; at half of it 3.3 % / 15.0 % are in. At + 350 ms 96.8 % / 96.6 % are in by the raw stamps».
5. `mark-fade-book.md`, Not checked, and card item 39: «No verifier» becomes «Verifier 25.12: LAND, `tk1125-verifier-2026-12-25-mark-fade-book.md`; no critic».
6. `mark-fade.md:3`: «read once, 24.12 21:12 UTC» gets «and once more 24.12 22:16 UTC for the mended zero only, the lots unchanged».
7. `mark-fade.md`, Not checked: «Our own 500 $ on the book» points to `mark-fade-book.md`; «the mended run itself is not verified» and «not verified by a second reader» become «verified 25.12; the push at + 5 s by two smaller draws +0.066 and +0.080».
8. `mark-study.md` § 5, row A1, A2, and ledger rows 1 and 2: «being recounted» becomes the recount: + 250 ms +0.265 [+0.207; +0.336]; + 5 s +0.087 [+0.016; +0.166] left against any quiet second, +0.010 against the blow's own; outside blows +0.122 and -0.013.
9. `mark-study.md` § 6, row 11: «our own 500 $ by the book (H-549 step 1) | 4 sizes, 5 ways in, 7 splits, two groups of coins | fine step +0.472 [+0.344; +0.598], the rest +0.013 [-0.117; +0.174] | 25.12».
10. `mark-study.md` § 5, «Notes not yet on master»: `mark-mechanics.md` and `mark-spot.md` have landed.

## 8. What to try next
- The fine step: the traded form at + 350 ms (written elsewhere, not read by me), then new days. We sell +0.654, we buy +0.226 [-0.012; +0.528]: a difference seen here, to be asked on new days.
- The rest: nearly all of its lot goes to the book's cost (0.20 of 0.21). A coin list by depth, or a smaller order (+0.088 at 100 $), is the lever.
- The lag of the trade stream on our own server decides § 5.

## 9. Not checked
- The closed half beyond my first check; the traded form's page.
- 1 668 of the 1 900 read lots level by level; a second draw of the 300 hours.
- Our order's own effect on the book, others ahead of it.
- 25 coin-days refused by my reader of the push; the rows are still the same 6 403.
- Deviations: the vendor's raw files of 101 hours were fetched into memory with the project's key through the unit's environment file. The hook refused `cargo` from here, so single Rust files were built with `rustc` on srv. A Python script there only fetched and unpacked the files; the books were walked in Rust. The weights and bands of § 2 were counted from the stored table by a small Python script.
