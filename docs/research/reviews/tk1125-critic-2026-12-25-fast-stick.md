# TK-1125 critic: against a fast stick at once (H-568), the page before any run, 25.12.2026

**Verdict: STOP, by the page's own gate. 4 ms after a fast stick has made 5 % the side we hit is 1 % and more back from the extreme in 67 of 100 (the page stops at over 50), 1.8 % at the middle. In 64 of 100 the "2 % back" of the lead has already happened when our order arrives. No lot, no $ was opened. What is left alive is small and other: a bounded order for the third of the sticks whose price still stands (text 3).**

Read: `fast-stick-draft.md` @ 285a90e86, `forced-elsewhere-count.md` with `read.txt` and `looks/src/forced/` @ 05fbc628a, `whoblow.rs`, `blow.rs`, `stick-end.md`, `mark-study.md` § 3, hypotheses H-479, H-510, H-539, H-541, H-549, `recheck-amend-draft.md`.

Scope vs owner words: «как взять палку ближе к ее концу» - for the fast stick the end is behind us before anybody at 4 ms can act, 64 of 100; «надо как то придумать чтобы не втыкаться посередине палки если она еще летит» - the lots that a bounded order would get are the ones that still fly more often: 38 of 100 go on against 28 of all fast ones; «поверхностные выводы ложно положителные ложноотрицательные не нужны» - both errors stand below with numbers; «сначала мвп собирай» - text 3 is one count of 11 s.
Speed first: one pass of the tape over the 1 810 blows of the open half, 11 s on 4 threads, run twice; the rest from its rows in seconds.

Code and tables: `kb/task/TK-1125/fast-stick-critic/` (`fast.rs`, `agg.awk`, `left.awk`, `live.awk`, `out.txt`), rows on srv `/data/tk1125/critic-small/fast/rows.tsv`. The executor's counts come back exactly: 1 810 blows, 987 fast, 823 slow, 24.4 and 48.1 of 100.

## 1. Is the lead sound? The time is known, half of the difference is not ours to have

- **No future in the time.** `ref` is the last print 1 s and more before t0 (5 of 1 810 differ on my tape), the 5 % are measured from it, t0 lies before t.
- **But t0 is not the start.** It is the ms in which the price first stands 2.5 % from a print 1 s old. The label is "from 2.5 to 5 % in under 100 ms". 216 of the 987 have both in one ms.
- **The size at t is not the cause:** 5.38 % against 5.09 % at the middle; among sticks at 5 - 5.5 % the shares are 19.4 against 49.8.
- **The hollow side is part of it.** Straight after the ms t the side we hit is 2.7 % back, at 4 ms 1.8, at 16 ms 0.95. Part of the early "return" is an empty book that fills up again. `stick-end.md` knew it («often a sale at a hollow bid»).
- **What is left when it is counted as one could trade it** (from the arrival at + 4 ms, price still under 1 % back, both ends told by the stick's own takers, the side at which we would leave):

| | fast | slow | difference |
|---|---|---|---|
| H-566's label, all blows | 24.4 | 48.1 | - 23.7 |
| the stick's own takers only, all decided | 28.0 | 55.2 | - 27.2 |
| **reachable at + 4 ms, own takers** | **38.0** (321 blows) | **50.6** (716) | **- 12.6 [- 19.6; - 3.8]** |
| October / November / December | 31.4 / 43.1 / 47.3 | 50.9 / 49.1 / 50.6 | - 19.5 / - 6.0 / - 3.3 |

  So something stands, half as large, and it fades by the month. It was found on these blows after about 40 comparisons.
- **Slow is another object.** 583 of the 823 took 1 s and more; the live rule has an order after 146 of the slow, after 921 of the 987 fast (one grid, times only). "Fast against slow" is mostly "the live rule's sticks against those it never sees".

## 2. The page's gate, counted (measured, open half)

| ms after t | fast: back from the extreme, % of price, 10 / 50 / 90 | 1 % and more back | 2 % and more | slow: at the middle | 1 % and more |
|---|---|---|---|---|---|
| 2 | - 0.01 / 2.37 / 5.39 | 70.1 | 56.4 | 0.22 | 13.5 |
| **4** | **- 0.10 / 1.82 / 4.55** | **67.4** | **46.3** | **0.18** | **7.3** |
| 8 | - 0.74 / 1.22 / 3.57 | 55.9 | 32.2 | 0.14 | 5.6 |
| 16 | - 1.31 / 0.95 / 3.28 | 48.9 | 29.5 | 0.13 | 6.1 |
| 60 | - 2.21 / 0.92 / 3.39 | 48.9 | 30.0 | 0.13 | 8.3 |

- By month 68 / 66 / 67, rises 69, falls 66, fine price step 67. The gate fails everywhere, and at 2 ms too: speed does not mend it.
- By the last print of any side it is 52 of 100: nearer the bar, still over it. The side we hit is the right one.
- **"At once" is the worst moment to hit.** Between 4 and 16 ms the price we hit gets 0.9 % better at the middle, which is a move against a lot already taken. The page's stop is a quarter of the way, about 1.3 %.
- 80 of 100 fast sticks are decided (64 back, 17 on) before the order arrives.

## 3. The halves and the word

- **The open half cannot carry the word.** The lead was found on it; money on the same 987 blows is the lead told again in $.
- **The closed half is not new for money.** All live lots of all days were seen, their split by speed too (H-510), and `mark-study.md` says of lots against the wave: «no rule about it goes there again». For the price label alone (goes on or back) it is unread and good for one look.
- **The word is not decidable at its bar.** 987 lots are worth 212 coin-days and 12 blocks (largest block 112). With the live lots' spread of 1.73 R, 80 of 100 are seen from 0.15 R if every lot were alone, from 0.33 R by coin-days (model). The bar is 0.10 R. On the 321 reachable: 0.27 R at best.

## 4. Is it a repeat?

- **H-479: yes, in the main.** The page says «fast and slow together». The live blow is mostly the fast one: 921 fast against 146 slow on this half. Market entry 20 - 500 ms after a stall gave - 213 ... + 424 $ against + 738 ... + 1 074 at the extreme, and by the table above 16 - 60 ms is a better price than 4.
- **The row «limit at the extreme known at t» is the live rule:** its bounce of 2 % comes within 4 ms of t in 545 of the 987, within 50 ms in 790.
- **PS-1508 split by speed** has almost no slow side: no power, strike it.
- H-510 and H-541 are told rightly: speed says little on live lots. The reason is now measured: they are nearly all fast.
- H-539 (life of 20 ms) and H-549 (the mark's wave) are other trades.

## Texts

1. **Head of the page, new second line:** "STOPPED 25.12 before any $ (critic), by its own gate: 4 ms after t the side we hit is 1 % and more back in 67 of 100 fast sticks (1.8 % at the middle), in 64 the 2 % of the lead are already gone. No lot was opened. The live rule already answers 921 of the 987."
2. **`forced-elsewhere-count.md`, lead 1, add:** "Critic, 25.12: t0 is the ms at 2.5 %, not the start. 64 of 100 fast sticks are 2 % back within 4 ms, on the hollow side of a swept book. From + 4 ms, for prices still under 1 % back, by the stick's own takers: 38.0 against 50.6 of 100, - 12.6 [- 19.6; - 3.8], by month - 19.5 / - 6.0 / - 3.3. 921 of the 987 already have a live order."
3. **The next step, if any (one count, no $):** "**The bounded order.** At the end of the ms t an order at the extreme less 1 %, filled at once or not at all, arrives + 4 ms. Open half: filled after 321 of 987 fast sticks, 0.03 % from the extreme at the middle, the price still there at 8 ms in 91 of 100. **On the closed half, once, prices only:** of the fast sticks so filled, how many make 1 % on before 2 % back, by the stick's own takers, against the slow ones by the same rule. **«The fast stick that still stands turns»** = at least 10 points fewer, the band (blocks and coin-days, the wider) under 0, and fewer in each month. Yes: a page with money for new days. Anything else: put away. The reader stands (`fast.rs`), 11 s."
4. **Bank, H-568:** "status: dropped; notes: the price is gone at 4 ms in 67 of 100 (gate 50); 93 of 100 fast sticks already have a live order; left: the bounded order, one count on the closed half."
5. **Wherever the page is quoted:** for "5 % within 100 ms of its start" write "from 2.5 to 5 % in under 100 ms".

Drop basis: 4 conditions, 4 checked as detectors: the ban (176 of 3 970 blows of both halves), LYNUSDT (0), no print 5 % away (16 of the open half), first print of our side later than 50 ms (0.3 of 100 fast, 6.1 slow).
False positive: 24.4 against 48.1 read as a trade; 64 of the 76 that "came back" had done so before the order arrives.
False negative: STOP may bury the 321 sticks that still stand. 38 of 100 go on there, a walk without drift gives 55 - 61 (arithmetic); text 3 asks it for 11 s of machine time.

## Development

What works: a stick that jumps from 2.5 to 5 % in one sweep comes back more often than one that climbs, and the live rule lives on exactly those. Why nothing is gained by hurrying: the first 4 ms belong to the hollow book, and the price that is offered then is the bounce itself. Next: (a) text 3; (b) the slow sticks, of which the live rule answers 18 of 100, go on in 48 - 55 of 100 by every way of counting: near a walk without drift, so nothing pulls us there.

## Not checked

- No order book: the side we hit is told by prints; rows of the tape are joined within 100 ms and stamped by their first fill, so a print of our side at an old price may be missing.
- No price of the closed half was read, its fast sticks were not counted.
- The live orders are those of one grid of cell 1504, matched by coin, side and time (bounce from 1 ms before t to 60 s after).
- The overlap with the lots of H-549 was not counted: the page stops before it matters.

## The bounded order on the closed half (the one read of `fast-stick-draft.md`, «The bounded order»)

**Step 1, committed before any label was read.** `fast.rs` as committed, only the list of blocks changed; `closed.awk` reads the columns before the label.

| | blows | price still there at + 4 ms | October / November / December | at + 8 ms, of 100 | a walk without drift goes on, of 100 (arithmetic) |
|---|---|---|---|---|---|
| fast | 1 069 | 339 | 65 / 160 / 114 | 89 | 52 |
| slow | 877 | 714 | 155 / 379 / 180 | 99 | 54 |

**Seen at 80 of 100: 11.1 points by blocks, 9.7 by coin-days** (the open half's bands scaled by these counts). The bar is 10. So a true difference of just 10 would be missed about 3 times in 10, and "put away" will not mean "there is nothing".

Taken where the section leaves it open, before step 2:

- "Filled": the first print of the side we hit at or after + 4 ms comes within 50 ms and is under 1 % back from the extreme known at t; a price beyond the extreme fills too. The same rule for the slow ones. This is `left.awk`, not changed.
- The label starts at + 4 ms from the furthest price up to then; neither end within 60 s counts as "does not go on", as on the open half.
- Months by the day of t (UTC). "Fewer in each month" = the difference is under 0 in all three, whatever the count.
- "At least 10 points" is the plain difference, not rounded. "The band under 0" = the upper edge of both bands, 2.5 - 97.5 of 100 over 4 000 draws, seed 1.

**Step 2, the label, read once** (`left.awk` as committed, the same rows, sha256 in `out.txt`). Goes on = 1 % on before 2 % back, by the stick's own takers, from + 4 ms.

| | fast | slow | difference, points |
|---|---|---|---|
| **closed half** | **38.6** (339) | **48.2** (714) | **- 9.5**, by blocks [- 15.9; - 1.3], by coin-days [- 16.3; - 3.3] |
| October | 33.8 (65) | 47.1 (155) | - 13.3 |
| November | 43.8 (160) | 47.5 (379) | - 3.7 |
| December | 34.2 (114) | 50.6 (180) | - 16.4 |
| open half, where it was found | 38.0 (321) | 50.6 (716) | - 12.6 [- 19.6; - 3.8] |

**The word: NO. «The fast stick that still stands turns» is not said.** Two of the three conditions hold (both bands under 0, fewer in each month), the first does not: 9.5 points where 10 were asked. The bar stays where it was fixed.

- **What the no means:** not "there is nothing". The sign came again on blows on which it was never read, and is off zero. What is not shown is the size we asked for before a page with money.
- **What it does not allow:** joining the two halves to pass the bar (one of them is where the thing was found), or taking the share by any print (34.8 against 45.2). The script prints that one too; it was not the word and is not used.
- **Two corrections of mine.** (1) Step 1 said a true difference of 10 would be missed 3 times in 10. Wrong: with a bar at 10 on the plain difference it is missed at least 5 times in 10, and a true 12.6 at least 1 time in 4 (error 4.0 points, model). The bar was a hard one for these counts; it was mine. (2) "A walk without drift gives 55 - 61" above holds for a start at the extreme; from the prices really met it is 52 - 54.
- **H-568, text for the bank:** "status: postponed; the trade at once stopped by its gate (67 of 100 gone at 4 ms); the bounded order on the closed half: 38.6 against 48.2 of 100, - 9.5 points [- 15.9; - 1.3] of 10 asked, the word is no; no page with money. Next step: on new days this one label as a row beside other counts (`fast.rs`, `left.awk`, not changed), no search for another bar or cut."
- **For the owner's question** «как взять палку ближе к ее концу»: speed tells the turn a little (about 1 stick in 10), not enough to stand against it blind. The live rule already stands against the fast ones after their bounce.

Read on the closed half: this label and the counts of step 1, nothing else. No lot, no $, no way out. The closed half is now used up for the speed of a stick.
