# TK-1125 verifier: `t3/tk1125-new-highs` @ 189919a04 (PS-1493 as amended by PS-1494, PS-1495, PS-1503)

RETURN for one empty table (a wrong column name in the code), one word wider than its lots, and two missing sentences. The engine rule, the lots and every sum are clear.

Scope vs owner words: «в общем разберись с импульснымит перехаями» - half of the lots behind the word on new highs are no new high (point 2). «выяснить почему 5» - no step and no crowd at 5 % holds, with the empty rows filled too (point 1); the one crowd in the table is not told (point 3). «механика шорта и лонга отличается закономерно» - rises and falls stand apart everywhere.
Speed first: stored tables in seconds; 749 rises walked again from raw prints in 41 s on 3 cores; no engine run, no lock, no build.

## 1. To repair
1. **The rows «day_open» of `new-highs-bunching.tsv` are empty: 0 at the centre, 0 beside, p 1.0000, two of the nine Holm tests.** `tables.rs:97, 154` reads the column `dist_day_open`, the event table calls it `dist_open`; a missing column reads as «no value», without an error. PS-1493 «why 5» c asks for this reference, the note does not say it is empty. My count from `run/wide.tsv` (20 411 of 20 417 blows have the value): at 5 % 167 / 653, ratio 1.02, p 0.41; at 10 % 127 / 467, 1.09, p 0.21; placebo 4.3 / 6.3 / 7.7: 0.99 / 1.06 / 1.22. «No crowd at 5 %» stands. Repair the name, make the table once more, and let `tables` call `require` for its columns: the next wrong name must stop the run. All other columns it reads exist (checked by name).
2. **«Entering with the new high loses 0.55 R» is wider than its lots.** The entry follows PS-1494 point 3 (first print beyond the extreme at which E0 rests), so nothing is miscounted. But:
   - in 192 of the 321 lots (all rises: 412 of 748) the price had already been beyond that extreme before, median 52 bps, mostly in the 4 ms of the order's flight: the order rests at an older extreme and the print that fills it is no new high;
   - the loss sits in the entries that follow the bounce print within 10 ms:

   | MAIN 2, new extreme after the bounce print | lots | sum R | mean R | 2.8 SE |
   |---|---|---|---|---|
   | within 10 ms | 136 | -166 | -1.22 [-1.51..-0.96] | 0.39 |
   | later than 10 ms | 185 | -9 | **-0.05 [-0.29..+0.21]** | 0.36 |
   | all rises, within 10 ms | 286 | -274 | -0.96 [-1.16..-0.75] | 0.29 |
   | all rises, later | 462 | -126 | -0.27 [-0.43..-0.12] | 0.23 |

   - with the extreme taken as the running one and its own 2 % bounce (my count, 501 lots of the class) the mean is -0.75 [-0.94..-0.55], again from the first 10 ms (-1.03 on 341) and not from the later ones (-0.14 [-0.65..+0.34] on 109 after 1 s).
   So the sentence is true for a high retaken inside the same burst. For a high retaken after a pause, after a strong hour, it is not shown: less than 0.36 R either way is not excluded. The 10 ms were chosen by me after the sums, on seen days. The critic wrote the sentence: give him this table; the note needs one line with it beside the word.
3. **The one crowd in the bunching table is not in the note.** PS-1494 point 9 asks for the coin's own limit of a market order (`marketTakeBound`). The row says 31 at it, 75 beside, ratio 1.65, p 0.015 (against the price 60 s before, outside the nine tests). Against the price one second before it is 31 / 32, ratio 3.9 (my look, not in the protocol): 28 coins, 31 coin-days, 27 of them on coins with a limit of 15 %, 4 with 10 %. Blows do stop at a border of the exchange, but at 15 and 10 %, not at 5 %. A candidate, seen days, 31 of 20 417 blows.
4. **The share of arrivals without a print in their own millisecond** (PS-1494 point 8: «is printed») is only in `money.log`: 3 051 of 7 493 market sides, 41 %. Put it in the note.

## 2. What is clear
- **The critic's eight edits: 8 of 8 word for word** (compared by script); the after-a-bounce table equals his § 4 in all six rows and is named his count, seen days, candidate H-500.
- **Tables of the protocols:** counts, reproduction, the 329 entries, MAIN 2 with halves and borders, MAIN 3, rows by class, `wave`, side, month and list, curve, step, noise, round, liquidations: there. MAIN 1 (E2) is named not computed, with the reason. `wx` (PS-1495, PS-1503) lives in `next-extreme.md`; the note names the cell, not the file. The eight money tables on srv equal the committed ones (md5).
- **Recount from `run/`:** E3 MAIN 2 -0.547 [-0.757..-0.334] on 321 lots, 2 ms -0.694, at 0.33 % -0.618, October / later -0.549 / -0.545. E3 all rises -0.534 on 748; 252 lots end within 100 ms with -320 of -399 R. E0 rises +0.217 [+0.05..+0.38] on 741, falls +0.220 [+0.06..+0.38] on 697; on / off the list +0.18 / +0.34 and +0.09 / +0.58. All equal.
- **From raw prints, own code, all 749 rises:** reference price 749 of 749, the hour's move 748, E0 lots 749 of 749 in exit and R, E3 748 of 749 at 4 and at 2 ms. The one that differs, ALPINEUSDT 1796424439817 (-1.01 against my -1.85 R), shows that the head of `path.rs` is not quite true: of a run of prints at one price only the first and the last are kept, so an order arriving inside the run meets its last print, 0.3 s later, and the worse prices of that millisecond. The mean moves by 0.001 R; correct the sentence when the file is touched.
- **No look ahead at the send.** Features end at the reference print one second before the first moving print (a test holds it); E0 is the engine's `flight_fill`; E3 arrives 4 ms after the print that shows the extreme and pays the worst print of its millisecond plus 0.07 %.
- **Engine diff:** `wave_end` now calls `wave_end_on` with the same values; `flight_fill` only became visible to the crate. Nine tests beside the code. The Python file reshapes one list, no computing.
- CI: GC and Quality are a success on 189919a04 (read by me). No conflict with master 49f3e9776, none with `t3/tk1125-line-wait` @ 42a327b5e: its two new fields of `BlowCfg` are covered by `..BlowCfg::OFF` (read, not built).

## 3. Beside, not asked
On the same class E0, today's limit against the blow, makes +0.52 R [+0.13..+0.89] when filled within 10 ms of the bounce print (135 lots) and -0.42 R [-0.67..-0.13] when filled later (184). In the bracket, seen days, my cut: a candidate for a time limit of the order after a strong hour, to be read at the real exit.

Not checked: falls from raw prints; the critic's after-a-bounce counts; `liq` against the vendor files; the build of the two branches together.

RETURN t3/tk1125-new-highs 189919a04a49baf1bc48536c99225e04fc70e1f8
