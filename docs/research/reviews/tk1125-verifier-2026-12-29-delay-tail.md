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

# Second look, 29.12

`t3/tk1125-delay-tail` @ 4810d9f25939b06453bd00137e38cadf1743f392, the delta from 7cbedd2c1. **RETURN: the first look's R1 and R2 are repaired and every number holds, but the branch no longer merges into the trunk (three Rust files), and four sentences need the texts below.**

Scope vs owner words: «меня интересует всегда просадка и риск ревард» -> every row keeps fall / risk-reward / $; nothing is chosen on the days of «19-28 декабря давай»; no lever is added.
Speed first: no engine pass; stored tables compared, three feed files read once (52 s), each count on them under 25 s.

## 1. What holds

| check | count |
|---|---|
| far stop starts at fill + two roads (`looks/src/assembly/read/tail.rs:117`), test on both sides of the edge | right |
| costs at 7 ms, brake, from the committed rows | 17.9 / 14.4 / 15.1 \| 13.6 / 4.3 / 1.7 %, equal to my recount |
| costs at 4 ms, brake | 14.0 / 6.7 / 7.3 \| 10.2 / 3.1 / 2.9 %, equal |
| worst 60 s silence at 3 distances | 37.8 -> 10.5 \| 16.0 -> 8.2, equal |
| rows moved in the two `*-rows.tsv` | 36 + 36, all «sound robot, resting stop»; no other row |
| lines moved in the two `*-robot.txt` | 78 + 78, all of the resting stop |
| srv output against the committed tables | rows 36 of 36 and 36 of 36, robot lines 128 of 128 twice |
| October's walk made again | 198 of 198 rows, 64 of 64 robot lines; 180 of 180 rows equal to the first commit's, far stop left out |
| `chain7.sh`, `srv7.sh` | a walk with content is skipped, a new one goes to `walk.tsv.new` and is moved only when done |
| pack on the Storage Box | 1 768 120 159 B, md5 `d2f0da5da3785d1dde6a51c5eb7361f4` read there; `tar -d` against the live files: no difference, 34 218 entries |
| my five texts and the one on 7117 | in as written |
| headline | the whole road of 4 ms; the 7 ms rows stand as the hard side, none dropped; the trunk's 2025 page says the same (4 ms the word, 7 ms the hard row) |

## 2. To repair

**S1. The branch conflicts with origin/master 1487f9c81** (`t3/tk1125-clean-2025-b` landed after its base): `looks/src/assembly/read.rs`, `read/tests.rs`, `rows/brake/mod.rs`. `tools/land.sh` cannot land it and the merged head needs its own CI and LAND. Resolution:

- `read.rs`, in `range`:
```rust
    let modes = (forward, a.forward && !a.widths);
    let mut sold = flights.clone();
    if a.delay_tail {
        sold.extend(tail::FLIGHTS);
    }
    let walk = walk_rows(&walk_path, &sold, modes, a.clean || a.delay_tail, a.delay_tail)?;
```
  `walk_rows` keeps `modes: (bool, bool)`, `every`, `held_only`; its body merges by itself and `held_only` still drops the sales a walk does not hold.
- `rows/brake/mod.rs`: `pub(in crate::assembly) mod sim;` and `pub(in crate::assembly) mod tail;`.
- `read/tests.rs`: keep all three tests.
- Gate: `--silent-only` on October on the merged head repeats its 18 + 18 rows.

**S2. «Kept» on the Storage Box is not whole by itself.** 2 979 of the pack's books are links to `/data/tk1125/newdays/{2026-02-01_2026-07-31,2026-10-01_2026-12-18-warm}/warm-store` (in the 7 ms lots 464 | 210 beside 11 339 | 3 880 real ones). All targets stand today, on the full disk. Text after «with their books»: «; 2 979 of the books are links to `/data/tk1125/newdays/*/warm-store`, which is not in the pack: do not delete it, or pack it too».

**S3. The reading under «The long record» has no source on disk.** `race.txt` was not printed by the `late2.py` beside it (that one prints other rows), and nothing of it is in the branch. The headline leans on this reading, so by `В-367` it is Rust, not a Python script. Repair: a small reader beside `feed-lateness/late.rs`, this table as its gate. The numbers themselves are right (section 3).

**S4. Texts on the feed**, section 4.

## 3. The long record, my own count

Same three files, own reader, the first 3 s of each line cut: 1 195 837 coin-ms on all three (page 1 195 502). Every quantile of the page repeats within 0.02 ms, the 300 and more row within 0.1.

**«Most of the lateness in the crowd is common to all lines»: yes, but the table alone does not show it; this count does.**

| crowd of 300 prints and more | one line | all three at once | common |
|---|---|---|---|
| heard over 8 ms late | 18.1 % | 15.1 % | 83 % |
| heard over 16 ms late | 9.3 % | 6.5 % | 70 % |
| mean lateness over the quiet middle | 5.1 ms | 3.5 ms | 69 % |

**Where it arises: the files do show it. On the side of the exchange's feed, not in our machine.**

- The event stamp is at most 1 ms after the trade in 99 of 100 prints (largest 5), so the delay comes after it.
- Late spans (all three over 8 ms): 390, 10 s in all, the longest 567 ms.
- 146 requests to the order gate were sent inside such spans, from the same machine: there and back 0.81 ms at the middle, 0.98 at 90 % (outside 0.72, 0.86). All 146 answers came before the feed did.
- The whole feed stops, not one coin: of quiet coins traded in the same span none was heard under 4 ms (crowd on time: 97 %). The Google page's «the tail is the coin's own line» does not hold here.
- Not parted: the feed's servers against the way to them.

**The road 2.7 / 5 / 16 ms:** the sums are right (2.13, 4.57, 15.1 + 0.6). Two limits are missing:

- The row is 379 bursts of 25 coins, not 5 287 separate moments. The 556 ms over 15.1 on one line lie in 43 bursts, five of them hold 223. Drawn by burst, the 90 % is 10.8 - 20.0, so the road is 11 - 21 ms. With each burst one weight 90 % is 12.0; at the first ms of a burst 8.3.
- «A fifth to a quarter»: at 90 % 17 - 26 % by the same draw; at 99 % over all prints a third.

**«The Google recorder is an upper edge»: only at the middle.** At 90 % it heard our sends in 8.2 | 9.1 ms (100 - 299 | 300 - 999 prints); here the crowd is at 8.3 - 15.1 by the weight taken.

**What the tail costs the headline (model:** the fixed cells mixed by the page's own rule on the measured road, one line): 95 % of the 4 ms $ at 100 - 299 prints, 85 | 86 % at 300 and more. The fall is not counted on this road. The nearest drawn row, «order's way as measured», has 7.6 % in F-J, over the 7.5 % line.

## 4. Exact texts for the page

1. For «Racing three connections ... in the crowd»: «**Racing three connections takes about a fifth (17 - 26 %) off the 90 % in the crowd and nothing off the middle. Most of the lateness is common: of the crowd's coin-ms over 8 ms late on one line 83 % are late on all three (over 16 ms 70 %).** It arises on the feed's side, not in our machine: inside the late spans 146 requests to the gate came back in 0.81 ms at the middle, all before the feed, and every coin of the feed was late at once. Not shown: the feed's servers or the way to them, and the order's own way in a crowd.»
2. After «about 16 at 90 %»: « (11 - 21: the row is 379 bursts of 25 coins, and one line's ms are counted three times in its n)».
3. For «is an upper edge, not our place»: «is an upper edge at the middle, not our place; at 90 % in the crowd this place is no faster (8.3 - 15.1 against 8.2 | 9.1)».
4. Under the headline rows: «The headline is the middle of the road; the measured tail takes about 5 % of its $ at 100 - 299 prints and 15 % at 300 and more (model, a mix of the fixed cells; the fall is not counted). With the owner's 3 ms for the order the middle is 4.6 ms, 5.1 in the crowd: between the 4 and 7 ms rows, about 4 080 | 1 260 and 3 840 | 1 170 $ on a straight line.»
5. In the 4 ms far-stop section «1.8 - 10 times» is the 7 ms table's; here it is «2.3 - 10 times».
6. `В-399`: the title says «the frozen version 4», its summary and the task card say versions 1 - 4. Title: «26 - 28 December 2026 are opened for versions 1 - 4 as they stand (TK-1125)».

Not checked: the merged tree compiled or run; the 13-minute reading (n 445); the request's way of 0.6 ms in a crowd; whether the feed's readers held their TCP window open in the late spans.

CI on 4810d9f25: GC and Quality success, all nine jobs.

# Third look, 29.12

`t3/tk1125-delay-tail` @ 71400da947b232d70c905250528d29783188cbb9, the delta from 4810d9f25. **LAND.** S1 - S4 are repaired; two small things are listed at the end, no number leans on them.

Scope vs owner words: «меня интересует всегда просадка и риск ревард» -> no fall, risk-reward or $ row moved in this delta; it is a merge, one reader of the feed and texts.
Speed first: no new pass; the three feed files read side by side (under 100 s with the count), the rest is comparing files.

| check | count |
|---|---|
| S1, merge | origin/master 1487f9c81 is inside the branch, `git merge-tree` clean; the three conflicts are resolved as written in section 2 of the second look, nothing else is changed by hand in code |
| tests | `read/tests.rs` 13 = 10 of the base + 2 of the branch + 1 of the trunk; `forward/clean/tests.rs` 13, as on the trunk; no Rust under `looks/` or `src/` changed after the merge commit |
| gate on October, the code | the source it was built from equals the head: 1 048 of 1 050 files the same blob, every `.rs` among them; the other two are `keys.tsv` (line ends only) and `Cargo.lock` (the workspace's own `sitecount` entry). The binary has the branch's `--silent-only` and the trunk's new `--bars` |
| gate on October, the rows | 18 + 18 rows and 64 + 64 robot lines, byte for byte the output before the merge; 293 s |
| S2 | the text on the 2 979 linked books is in |
| S3, `feed-lateness/long.rs` | the source and its print on srv are the branch's own; all seven rows of the page repeat, 83 and 70 % common too |
| S4 and `В-399` | texts 1 - 5 are in, the title says versions 1 - 4 |
| CI on this SHA | GC and Quality success, all nine jobs |

**166 against 146 requests: the span rule, not a fault.** Both rules on the same records give exactly 364 spans / 166 inside / 162 answered before the end, and 390 / 146 / 146. My spans start 2 ms after the trade, end 1 ms before the first arrival and take only requests sent 2 ms or more before that end. All 146 are among the 166. Of the 20 others 10 were sent in the last 3 ms of a span (four of them are the ones answered after it) and 10 at its start, before my 2 ms. The middle is 0.81 ms under both, so the sentence on our machine stands.

Listed, not a reason to return:
1. `delay-tail.md`, «Kept»: «paths from `/tmp`» now hangs behind the sentence on the links. Better: «... with their books, paths from `/tmp`; 2 979 of the books are links to `/data/tk1125/newdays/*/warm-store`, which is not in the pack: do not delete it, or pack it too; lots and walks ...».
2. `Cargo.lock` has no entry for the workspace member `sitecount`; the trunk's is the same, so it is older than this branch. A build with `--locked` would refuse.

Not checked: the merged code on February - July; the 13-minute reading (n 445).
