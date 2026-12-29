# TK-1125 verifier: H-636, the tail of the delay

`t3/tk1125-delay-tail` @ 7cbedd2c1bde8c7cc2e321bbca74bda0f4b8a266 against origin/master d8be822e9. **RETURN: two small repairs (R1, R2) and texts. Every money row recounted holds to the last digit.**

Scope vs owner words: «задержку 3 мс» -> the 7 ms cells and the draws with the order at 3 ms; «меня интересует всегда просадка и риск ревард» -> every row is fall / risk-reward / $. No lever of version 4 is chosen. The guard for a silent robot is the one part that bears on «просадка», and its price is the part that is wrong.
Speed first: stored lots only, no engine pass; own Rust reader, 20 s (O-D) and 45 s (F-J) a cell, replays 5 - 60 s, two ranges side by side.

Row = largest fall % / risk-reward / $ (bad case %). F-J = February - July, O-D = 1 October - 18 December 2026. All with the launch brake. «Mine» = own reader (raw walk rows, run files, tape, stored books) and own deposit (closes, sends and fills in one time-ordered queue); the library gives only the tape and book decoders.

## 1. The rows

| row | page F-J | mine | page O-D | mine |
|---|---|---|---|---|
| whole road 4 ms | 7.1 / 1.98 / 4 366 (7.3) | 7.11 / 1.978 / 4 365.9 (7.4) | 7.1 / 2.15 / 1 372 (7.5) | 7.14 / 2.152 / 1 372.1 (7.5) |
| **whole road 7 ms** | 9.0 / 1.76 / 2 922 (9.4) | 8.97 / 1.759 / 2 922.2 (9.4) | 6.4 / 1.93 / 832 (7.5) | 6.39 / 1.931 / 831.7 (7.4) |
| whole road 8 ms | 10.1 / 1.75 / 2 348 (11.4) | 10.13 / 1.746 / 2 348.2 (11.4) | 6.4 / 1.85 / 694 (7.8) | 6.36 / 1.845 / 694.0 (7.8) |
| entry 7, exits 4 | 3 373 $ | 8.25 / 1.920 / 3 372.9 | 1 079 $ | 6.43 / 2.177 / 1 079.3 |
| news once (7117) | 8.5 / 1.79 / 3 082 (9.1) | 8.51 / 1.786 / 3 082.1 (9.1) | 6.2 / 1.92 / 900 (7.3) | 6.20 / 1.919 / 900.0 (7.3) |
| **as in life, order 3 ms** (draw) | 8.2 / 1.80 / 3 135 (9.1) | 8.29 / 1.798 / 3 151 (9.3) | 6.8 / 1.93 / 941 (8.9) | 6.90 / 1.958 / 958 (9.3) |

O-D at 12 and 16 ms are equal too (245.1, 460.7 $). The draws are my own numbers (36 and 48 draws). One draw moves by 107 | 66 $ and 0.4 | 1.1 points of fall; a mean of 24 by 22 | 14 $ and 0.09 | 0.23 points. The page is inside that.

## 2. The mapping of the draw: right

- Whole ms, shares 4 - 7 - 8 - 12 - 16 in proportion: mine give 33 / 46 / 10 / 9 / 2 % of the seconds, both ranges.
- One lateness a second of the blow, for all coins, grids and legs; a stick (second, coin) comes from one cell only, so no lot twice. Lots of one coin side by side: 28 a draw against 32 inside the 7 ms cell alone (F-J), so the mixing adds none.
- 4 coins and more in a second: 4 | 2 seconds of 1 490 | 483.
- News: both samples are read on both ranges and named; the autumn table equals `feed-lateness.md`; its ends (2 and 14 ms) are not in that table.

## 3. Silent robot: right. Far stop: fires before it can exist (R1)

After the brake, on version 4's lots: yes. Falls 11.4 / 21.0 / 37.8 | 7.2 / 10.7 / 16.0 and the one-in-100 losses are equal to mine. If every exit waits only until the one silence ends, the worst moments are the same. «Once in 100» is drawn honestly, but by sticks, not lots; my 200 draws at 60 s: 9.7 (13.4) | 7.0 (9.6), the branch's 9.7 (12.9) | 6.9 (9.3).

**R1.** `looks/src/assembly/read/tail.rs:116`: the far stop may fire from the first print after the fill. The same file lets the early third stand only from fill + two roads (`:56`), and the engine's own stop leaves no earlier. At 1.5 distances and 7 ms that is 37 | 51 % of its firings. With that one line changed to fill + two roads (my reader gives the page's own rows when it is not):

| 7 ms, 1.5 / 2 / 3 distances | F-J page | F-J from fill + 14 | O-D page | O-D from fill + 14 |
|---|---|---|---|---|
| fires, of 100 | 17.9 / 9.9 / 4.1 | 11.3 / 6.5 / 2.9 | 22.2 / 12.8 / 3.9 | 11.0 / 6.2 / 1.8 |
| **costs, % of $** | 47 / 39 / 27 | **18 / 14 / 15** | 59 / 43 / 15 | **14 / 4 / 1.7** |
| fall, sound robot | 11.2 / 10.8 / 10.4 | 9.5 / 9.5 / 9.1 | 8.8 / 8.4 / 6.9 | 7.8 / 6.9 / 6.8 |
| fall, worst 60 s silence | 11.8 / 11.7 / 11.8 | 10.5 / 10.6 / 10.5 | 10.4 / 11.6 / 8.4 | 10.2 / 11.6 / 8.2 |

- With the news counted once (7117, far stop from fill + 7): costs 26 / 17 / 16 | 36 / 16 / 5 %.
- 4 ms table, from fill + 8: 14 / 7 / 7 | 10 / 3 / 3 %, not 39 / 26 / 17 | 48 / 30 / 14.
- The rule's line survives: no distance costs at most 2 % in **both** ranges. But the guard is 1.8 to 10 times cheaper than printed, and at 3 distances O-D passes the line. That is the path to develop: 37.8 -> 10.5 | 16.0 -> 8.2 for 15 | 1.7 %.

Repair: the start in `far`, a test, the silent part run again at 4 and 7 ms, the tables and both rule lines. If a stop laid before the entry is meant, say so and show that the exchange takes it.

## 4. The news counted twice after a fill: yes

`src/wickentry/book/stopnews.rs:324` gives known = last fill + news, `:105` the sale from known + lat; with 7 / 7 the first sale is fill + 14. Of the stopped lots 1 873 of 6 312 | 925 of 2 994 leave later by it; 7117 moves 4 | 0. **One text:** the page says only the early third is not moved in 7117. The limit at the stop is not moved either (`read.rs:509` holds its trigger to fill + 7). With it moved: 8.2 / 1.79 / 3 124 | 5.9 / 1.94 / 918, so the row is slightly under.

## 5. Existing rows: none moves

`book` -> `book_of` is the same body; the longer tape, the kept sales and the dropped paths stand behind `delay_tail`; the rest is new flags and `Clone`. No stored table of another page is in the diff. The seven committed tables equal the srv outputs byte for byte, the scripts srv7, road and base1504 too.

## 6. Scripts, what is kept, CI

- CI on the head SHA: GC and Quality success, all nine jobs.
- **R2.** `chain7.sh:38` writes `--out $D/walk.tsv` over a finished walk; that is how October's `four7` became 0 bytes. Skip when the file has content, write to a side name, then move.
- **Not repeatable today, O-D:** «entry 4, exits 7», «stop 7», «colour 7», «entry 4, exits 12» and the gates from 4 ms lots. Worse, `road.sh` stops for all of version 4 on O-D (`tsv::open`: «is empty»), the main row included. My count of it used `/tmp/tk1125-po/oct/new4` in its place. Walk it again.
- **Keep on the Storage Box before a reboot** (all in tmpfs): `/tmp/tk1125-dt7/{fj,oct}` (1.1 GB with books; lots and walks alone 82 MB packed) and `/tmp/tk1125-po/{fj,oct}/{new4,new8,new8c}` (about 1 GB). Without the books the size rule cannot be read. `/data/tk1125/post-only` holds logs and counts only.
- The other deletes touch the pass's own copies (`$S/books`, its own run directory).

## 7. Texts

1. Beside the main row: one draw ± 107 | 66 $ and ± 0.4 | 1.1 points of fall. The O-D falls of «each ms» (6.5 - 7.4) lie mostly inside it; the $ steps do not.
2. 37.8 is one stick: HUSDT long, 8 June 21:08 UTC; 16.0 is IRYSUSDT long, 23 October 19:59 UTC. Of 100 moments 99 stay at most at 9.6 | 8.9.
3. «Loss by lot» is at full size, without the brake; add the 7 ms «once in 100» row, it is only in `road-robot.txt`.
4. Left out: on average a silent robot gains on stopped lots, 3.3 | 4.5 $ a lot at 60 s, with a worst lot of 157 $. Seen days; a path to look at, not a lever.
5. «O-D's fall drops with delay: fewer trades»: the cause is not counted; at 12 ms there are fewer still and the fall is 9.2.

Not checked: the stop and colour legs alone, version 1, the February - July news rows, the order's measured table (no raw file in the branch), F-J at 12 and 16 ms, which road is the headline (left open by the brief).
