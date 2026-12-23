# TK-1125 verifier: t3/tk1125-delay-note @ c566b58c6489e3316cfb216a072b1e99003bd5b8 (H-497, PS-1518; on top of delay-curve 3ab1fa29290146ed3b4469002633abe285632847)

Counted by my own reader from the stored table `/data/tk1125/delay/walk.tsv.gz`, the stored fills and orders and the tick store. No engine run, nothing downloaded.

Verdict: RETURN for three texts, all three mine. The table, the script and the gates are right. The sentences I offered came from my own walk, which lacked the book hours that were gone; now that the full table is stored, one of them no longer holds as written and two numbers differ from the note's own rows. Exact replacements in § 3.

## 1. The table
- md5 `f443e7c386b44f8ed0e445fa3c8a4c79`, 10 485 184 bytes, 82 649 rows, 16 cells, no row twice; the same 82 649 lots as the fills of the four grids, no entry price or exit time differs.
- Cell 1504, fine step, through my own first-come deposit, four grids / 4: **1 000.4490 $**, 406.25 lots; the note's table 1 000.4490.
- All 16 fine rows and the six rows of every contract I took are equal to the last printed digit: 1 / 2 / 3 / 8 / 20 ms 1 581.16 / 1 519.07 / 1 084.28 / 574.85 / 241.21.
- The six money tables in git are byte for byte those on srv; the log says the same of the ones made again.

## 2. The new numbers of the note against the full table (fine step)
| text of the note | note | full table |
|---|---|---|
| mean of 1 - 3 ms | 1 385 | **1 395** [882 .. 2 014]; the note's own three rows also give 1 395 |
| the same over 4 ms | +385 [+33 .. +797] | **+394** [+31 .. +812] |
| rush at 2, rest at 2 | 1 491, +491 [+90 .. +939] | 1 519, the note's own row: +518 [+112 .. +964] |
| rush at 4, rest at 2 | 1 358, +359 [+110 .. +648] | **1 387**, +386 [+129 .. +682] |
| rush at 8, rest at 2 | 1 028, +29 [-411 .. +502] | **1 056**, +56 [-391 .. +533] |
| rush at 2, rest at 4 | 1 134, +135 [-103 .. +368] | 1 135, +135 [-104 .. +368] |
| rush at 8, rest at 4 | 669, -330 [-638 .. -52] | 670, -331 [-638 .. -53] |
| a stop sent once the fill is known | 48 - 59 | stands: no deposit lot of the 4 ms cell lacked its hour |

- The six rows are copied from my record without an error and named as my own walk. But the note now carries two sums for the same rows (1 491 and 1 519), and the sentence «1 028 $» above them has no such name.
- **"The 435 $ between 2 and 3 is not told apart from its neighbours" does not hold as written.** On my short walk the step less the mean of the two beside it was +316 [-27 .. +675]. On the full table it is **+362 [+15 .. +729]**: alone it is above zero. It was picked as the largest of the three such steps after the money was seen; with that allowed for, p = 0.10 (every contract +369 [-6 .. +747], p = 0.13). So a cliff is not shown, for that reason and not for the one written. § 2 of my record `tk1125-verifier-2026-12-23-delay-curve.md` is corrected by this line; its LAND stands, for the note then did not hold the sentence.

## 3. Replacements, word for word
1. «Result», the line "1 - 3 ms are one row: …" becomes:
   "1 - 3 ms are best read as one row: 1 395 $ on average, +394 [+31 .. +812] over 4 ms. The 435 $ between 2 and 3 stand 362 [+15 .. +729] above the mean of the two steps beside them, but this step is the largest of three picked after the fact (p 0.10): at which of these milliseconds the money sits is not shown."
2. Row 4 (b), the line "If the 301 rush blows …" becomes:
   "If the 301 rush blows still arrive at 8 ms and the rest at 2, the sum is 1 056 $, +56 [-391 .. +533] over the 4 ms row: of the +518 of 2 ms nearly nothing is left."
3. The line over the six rows and the rows become:

   "The verifier's rows, counted from the stored table (fine step; after the fact, no word; `docs/research/reviews/tk1125-verifier-2026-12-23-delay-note.md` § 2):"

| the 301 rush blows at | the rest at | $ | less the 4 ms row |
|---|---|---|---|
| 4 ms | 4 ms | 1 000 | 0 |
| 2 | 2 | 1 519 | +518 [+112 .. +964] |
| 4 | 2 | 1 387 | +386 [+129 .. +682] |
| 8 | 2 | 1 056 | +56 [-391 .. +533] |
| 2 | 4 | 1 135 | +135 [-104 .. +368] |
| 8 | 4 | 670 | -331 [-638 .. -53] |

With these three in, and nothing else changed, the branch is a LAND from my side.

## 4. The script
- It does what its header says: walks the same fills, fetches only what the store lacks (680 of 1 076 hours; none of the 680 is in the book store, no file there was written today), packs the table, lists the hours, compares the books (32, none a cent apart). 16 streams is the walk's default. The copy on srv is the one in git. No secret value in it.
- It removes only names of its own (`tk1125-delay-store`, `-walk.tsv`, `-again`, `-a`, `-b` in `/dev/shm`). The store there is links, so removing it does not touch the book store.
- Two slips, no return: when the walk fails it leaves the overlay in memory; the overlay's name is shared with `money.sh`, so the two must not run together.

## 5. The rest
- CI on the head: GC and Quality success; no conflict with the present master; two files changed, no Rust.
- The lateness by classes: «not counted» is honest. `lag.txt` holds 33 blows, 19 of 1 000 prints and more, median 3.5 ms, as the note says.
- Optional: the note lost "no critic read these numbers yet", which is still true.

Scope vs owner words: «перепроверяй спеку» - the branch stores the missing table and puts the check's rows into the note; nothing beyond it.
Speed first: the whole re-read of the table takes 7 s; the walk made again took 197 s.
Not checked: the fetched book hours themselves, which are not kept.

RETURN t3/tk1125-delay-note c566b58c6489e3316cfb216a072b1e99003bd5b8
