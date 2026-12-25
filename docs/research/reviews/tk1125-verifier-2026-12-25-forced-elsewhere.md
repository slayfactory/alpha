# TK-1125 verifier: forced closing elsewhere (H-566) and the fast stick (H-568), `t3/tk1125-forced-elsewhere` @ a5a9f46bb, 25.12.2026

**LAND. Every main number comes back from the raw files: OKX 124 / 305, + 2.7 points; the gate 67.4 of 100; the closed half 38.6 against 48.2, - 9.5. One hole was found and measured: 38 of 100 OKX rows of the window lie in files the reader never asked for. With them the word stays (127 / 302, + 2.5). Seven texts to change, below; none moves a decision.**

Scope vs owner words: «поверхностные выводы ложно положителные ложноотрицательные не нужны» - the false «no» was looked for as hard as the false «yes»: two sentences of the note say more than the data see (texts 1 and 5). «как взять палку ближе к ее концу, иссяканию ее инерции» - neither study answers it with a «no»: A sees nothing under 11 points, its row of the end nothing under about 22, B found the sign again but not the size.
Speed first: my reader 100 - 130 s on 2 threads for all 3 794 blows and four venues, OKX's 3 306 later files 64 s; the sums are seconds from the rows. No engine run.

Own code, nothing of the project's crates and nothing of the critic's file: srv `/data/tk1125/vq-fe/` (`src/main.rs`, `a.awk`, `b.awk`, `end.awk`, `hand.py`, rows `blows.tsv`, OKX's later files `okx-later.tar`). All numbers measured unless marked.

## 1. A, from the raw files

| | the note | my reader | with OKX's later files |
|---|---|---|---|
| blows / under the ban / open half without a print 5 % away | 3 970 / 176 / 16 | the same | |
| go on, of 1 810 | 637 | 637 | |
| OKX row / none | 124 / 305 | 124 / 305 | **127 / 302** |
| go on | 41.1 / 38.7 | 41.1 / 38.7 | 41.7 / 38.4 |
| difference at equal cells | + 2.7 [- 7.4; + 14.7] | + 2.7 [- 7.3; + 14.9] | **+ 2.5 [- 8.7; + 14.6]** |
| Bybit | 266 / 1 019, + 1.2 | the same | |
| Bitget | 156 / 1 038, - 3.5 | the same | |
| any of the three | 337 / 1 065, + 1.5 | the same | 337 / 1 065, + 1.5 |
| Binance | 421 / 1 389, + 1.6 | 422 / 1 388, + 1.8 | |
| under 100 ms / the rest | 24.4 (987) / 48.1 (823) | the same | |

- **Side.** Tested on rows the note did not use: rows outside every blow, where Binance moved 0.5 % and more in the 60 s before. BUY after a rise and SELL after a fall: Binance 94, OKX 96, Bybit 97, Bitget 96 of 100 (54 709 / 10 425 / 30 893 / 6 222 rows). `side` is the side of the forced order on all four; no flip is right.
- **60 ms.** The rule (t - 5 s, t - 60 ms] by the exchange's own time is what the code does.
- **By hand, files asked again from the vendor.** AKEUSDT up, t 1793896354832: 10 OKX rows in the window, all BUY, the first six at 0.002827 - 0.002868, inside OKX's own prints (0.002816 at t - 5 s, 0.002954 at t); 4 Bybit rows, all BUY. AKEUSDT down, t 1793898110211: 15 OKX rows, all SELL. ACTUSDT down, t 1793323216955: no row in the window, 3 in the hour's file. The liquidation files are the kept ones byte for byte; the cut tapes equal the raw ones print for print (27 673, 9 635, 120 268, 4 189).
- **Binance is 422, not 421:** QUSDT t0 1792252982928. Its t comes 118 s after the end of the blow; the reader keeps rows only to 90 s after. One blow, no word moves.

**The hole.** The vendor files a row under the hour in which it **received** it, not the hour of the closing. On Binance, Bybit and Bitget that is the same hour (under 1 row in 1 000 is not). On OKX it is not: rows come up to 33 hours late, and the reader opens only the hours of the blow. I asked for the 33 hours after each of the 429 blows.

| OKX, rows of the stick's side in (t - 5 s, t - 60 ms] | files of the note | every file |
|---|---|---|
| rows | 427 | 693 (266 missed, on 67 blows) |
| blows with a row | 124 | 127 |
| all rows before t0, go on | 31, 19.4 | 32, 21.9 |

So a blow «without» was really without in 302 of 305, and the word holds. What does change is the clock (text 2). Whether OKX or the vendor's collector is late is not known. Not recounted with the later files: the $ thirds and the age of the last row, where OKX is one of three.

**The row of the end** comes back exactly (3 285 moments, 34.6; 32 178, 74.2). The note compares it with «every moment» and gives no band. At an equal way travelled, silent less not silent, up to the extreme: + 1.8 points [- 11.5; + 19.6] on 232 blows. That is seen at 80 of 100 only from about 22 (model: 2.8 errors). «Says nothing about the end» is too strong.

## 2. B, the two numbers

| | the critic | my reader |
|---|---|---|
| gate, open half: our side's price 1 % and more back at + 4 ms | 67.4 of 987; middle 1.82 %; 2 % and more 46.3 | the same |
| 2 % back by any print by + 4 ms | 64 | 63.6 |
| open half, still standing | 321 / 716: 38.0 / 50.6, - 12.6 | the same |
| **closed half, still standing** | 339 of 1 069 / 714 of 877 | the same |
| **closed half, go on** | **38.6 / 48.2, - 9.5** | **the same** |
| bands: blocks, coin-days | [- 15.9; - 1.3], [- 16.3; - 3.3] | [- 16.2; - 1.5], [- 16.2; - 3.3] (own draws) |
| October / November / December | 33.8 - 47.1 / 43.8 - 47.5 / 34.2 - 50.6 | the same |

Row by row on the closed half: price at the arrival, the wait for it and the label are equal in all 1 946 blows. The gate holds there too: 66.6 of 100.

The word «no» is right by the bar fixed beforehand: two of three conditions hold, the first misses by half a point. The page says so and does not sell it as «nothing there».

Not recounted: «the live rule already answers 921 of the 987» (it needs the live run of record).

## 3. Was the closed half read once, and only what the page allows

Yes.
- The page fixed the order, the label and the bar at 11:43:03 (9033f6448). The reader was built and run at 11:44:29 - 11:44:41, the counts were committed at 11:44:56, the label at 11:45:54.
- `fast-closed.rs` differs from the committed `fast.rs` in one line, the list of blocks. `rows.tsv` has the sha256 the record gives (23888e18...).
- Step 1 had a file cut to 32 columns; its script stops if a label column is there.
- No lot, no $, no way out. One number beyond the page was printed: the share by any print, 34.8 against 45.2 (- 10.4). The record names it and does not use it; the page is silent (text 7).

## 4. CI

GC and Quality on a5a9f46bb: success, both.

## Texts, ready to paste

`kb/task/TK-1125/forced-elsewhere-count.md`:

1. **«The end of the stick»**, the whole paragraph: "**The end of the stick:** "no forced row anywhere for 0.5 s" showed nothing, and could hardly show it. Moments up to the extreme: extreme not passed 34.6 %, at any moment 34.6 %; at an equal way travelled + 1.8 points (- 11.5 ... + 19.6) on 232 blows, seen at 80 of 100 only from about 22 (verifier). Not a «no»."
2. **Clock table, row OKX:** keep the numbers, add under the table: "OKX's row is too good: the vendor files a row under the hour it received it, and only the hours of the blow were read. With the 33 hours after (verifier), rows of the stick's side in (t - 5 s, t - 60 ms]: 693 in place of 427; receipt - own time 78 s at the middle, 5 hours at p90, 25 hours at p99, 24 % within 2 s." And in the next sentence "on OKX often by minutes" -> "on OKX often by minutes and hours".
3. **«Not checked», "That the vendor's stream was complete inside an hour ..."**, add: "On OKX rows received in a later hour were missed: 3 of the 305 blows «without» had one. With them 127 / 302, + 2.5 (- 8.7 ... + 14.6), the word is the same (verifier). The $ thirds and the age of the last row were not run again."
4. **"A verdict on the study is the critic's; no critic has read this."** -> "The critic read lead 1 only (`tk1125-critic-2026-12-25-fast-stick.md`); the verifier recounted the word from the raw files (`tk1125-verifier-2026-12-25-forced-elsewhere.md`)." And **"No critic, no verifier. No money anywhere."** -> "No critic on the word itself. No money anywhere."
5. **«What to try next», 3:** "Without them the OKX word cannot reach the 8 points it asks" is not so. -> "More OKX blows: the shut half has never been read for this word. If the vendor carries as many there, both halves together see about 8 points (model: 11.4 / √2), the shut half alone about 11. Beyond that only a collector of ours; collectors are stopped on the owner's word."
6. **Table «Rows without a word», Binance's own**, below the table: "One blow more has a Binance row (422 / 1 388, + 1.8): its t lies over 90 s after the end of the blow, where rows were not kept (verifier)."

`kb/task/TK-1125/fast-stick-draft.md`:

7. **Head**, "in 64 the 2 % of the lead are already gone" -> "in 64 some print of either side has already been 2 % back (at the price we hit: in 46)". After "October - 13.3, November - 3.7, December - 16.4." add: "By any print, printed beside and not the word: 34.8 against 45.2."

LAND t3/tk1125-forced-elsewhere a5a9f46bb32e733aaba778a12fb6b9c88ebb7bf3
