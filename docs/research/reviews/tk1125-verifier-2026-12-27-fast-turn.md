# TK-1125 verifier, H-602: the stick that turns at once

`t3/tk1125-fast-turn` @ 12472a36fc47e243a179e19591f21e475d51ab5a, page `kb/task/TK-1125/fast-turn.md`.

**Verdict: RETURN, for the merge, one test and texts. The headline numbers are right:** my own rebuild from raw prints, with my own charge, deposit and fall, gives the page's live, X = 10 and Z rows on both ranges. No look-ahead in Z.

Scope vs owner words: «а как это убрать чтобы не заруинить стратежку?» is answered by one rule with its price on both ranges, «надо изучить природы минусов в марте и сделать выводы» by March's kinds; nothing is chosen for live. The page keeps to it.
Speed first: one pass over the prints for four flights (312 s, 2 threads), seen days 69 s, each reading 6 - 60 s; no engine run, no lock.

## What to repair

1. **It does not merge with master 8b96d2bbb.** Not the card alone: text conflicts in `kb/task/TK-1125.md`, `looks/src/riskset/mod.rs`, `looks/src/riskset/money.rs`, `src/wickentry/book/mod.rs`. Behind them one that git does not show: master's `books::mark` takes a fourth argument, `stored_only`, and `looks/src/fastturn/load.rs:453` gives three, so the merged tree will not compile. The warm books want `true` there. `land.sh` refuses the text conflict; the merge makes a new head and new CI.
2. **No test fails on a wrong delay.** `delay: order.t_bounce - order.t_blow` and `wait: l.t_in - l.t_order` (`load.rs`, `read`) are the whole rule, and every test builds `Meta` with the delay already in it. With `t_order` in place of `t_bounce` nothing would stop it (by reading, not run): none of the six tests touches the line, and the gates read the live row alone. One small function over an order row, with a test.
3. **8e, «Z holds on a slower line: +57 .. +69 $ over live»: at 6 and 8 ms the sign hangs on the BABYUSDT lot.** There it is a fine-step lot (fill 0.32, +95 $ a grid), it is in the stored live rows, and Z takes it away. With it: 6 ms live 2 133, Z 2 107 (-26); 8 ms live 1 505, Z 1 477 (-29). Without it +69 and +66. The page says the lot is out, not that the sign turns. What holds either way: the fall 76 -> 57 and 82 -> 53, the minuses -2 635 -> -1 619 and -2 655 -> -1 597. At 5 ms the lot is not there: +57.
4. **Which bounce.** The page says «the 2 % bounce came within 10 ms of the first 5 % print». Measured is the bounce that sent the order that was filled, and for an order sent again after a refusal the engine stamps the moment of the re-send. In 422 of 5 283 seen lots and 598 of 12 445 new ones it is not the blow's first bounce. Section 2 below: the $ do not depend on it, a live rule does.
5. **«A find among 16 variants»: 40 rules were read on these lots** before the levers (8 X, 7 Y, 9 X x Y, 16 of Z).
6. **Every contract, new days, fall 123 -> 87:** as many late sticks dropped at random give a median of 88 (the page's own `z-chance.tsv`: smaller than 52 of 100 draws). Say it beside the row, as is done for the seen fine step.
7. **The BABYUSDT lot of the every-contract rows** is named under section 1, not under the first table. X = 10 takes it away, Z keeps it (it fills within 10 ms). With the loss bounded by the deposit (500 $) live would be 4 526 and Z 4 767 $.

## 1. The times, from raw prints

| | lots stored | in my rebuild | arrival equal | bounce equal |
|---|---|---|---|---|
| new, 4 ms | 12 445 | 12 445 | 12 429 | 12 153 |
| seen, 4 ms | 5 283 | 5 279 | 5 279 | 5 113 |
| new, 5 / 6 / 8 ms | 12 333 / 12 033 / 11 172 | all but 4 each | 12 317 / 12 017 / 11 156 | 12 045 / 11 641 / 10 744 |

- The bounces that differ: nearly all are orders sent again after a refusal, where the engine writes the re-send and I the print that turned, up to 7 ms before it. Two lots of the new days (GTCUSDT, 1000WHYUSDT) have another earlier order in my rebuild and the same fill.
- **What a robot 4 ms away knows.** The delay is two event times it already has when it sends. The cancel leaves 10 ms after the send and arrives 4 ms later, so a fill up to + 14 ms after the send stays: the code keeps `wait` <= 10 ms after the arrival, the same moment. Nothing later than the send is used. Not covered: a cancel that is late in the rush, and what the engine does after it (the page says the second).

## 2. The rows

$ / fall / minuses / trades, my charge, deposit and fall:

| | live | X = 10 | Z |
|---|---|---|---|
| new, fine, stored times | 2 141.2 / 68.1 / -2 613 / 1 119.75 | 2 052.0 / 51.8 / -1 596 / 752.25 | 2 158.4 / 48.9 / -1 710 / 814.75 |
| new, fine, my times | the same | 2 046.4 / 51.8 / -1 609 / 756.25 | 2 166.0 / 48.9 / -1 710 / 815.75 |
| seen, fine, both | 954.4 / 52.4 / -1 002 / 406.25 | 799.6 / 43.1 / -619 / 265.75 | 900.4 / 47.5 / -687 / 300.75 |
| new, every, stored | 5 025.9 / 122.7 / -7 641 / 3 054.75 | 5 148.6 / 87.1 / -4 483 / 2 031.75 | 5 266.9 / 87.2 / -4 849 / 2 179.25 |
| seen, every, stored | 1 263.5 / 143.2 / -3 083 / 1 142 | 773.1 / 157.1 / -2 128 / 738 | 1 003.8 / 121.4 / -2 181 / 792 |

- All equal to the page. So are the worst of three prices (1 517 -> 1 678, fall 90 -> 78; 790 -> 761, 60 -> 70) and 8e by my times: Z 2 128 / 2 122 / 1 484 $ at 5 / 6 / 8 ms (page 2 149 / 2 107 / 1 477), X = 10 1 974 / 1 955 / 1 443 (page 1 937 / 1 883 / 1 423; a slower line is refused more often, so more delays there are re-sends).
- **Every contract on the seen days: -260 $**, my band by days [-494 .. -32]. Right, and said.
- Z by the blow's first bounce: new 2 150 / 56 / -1 733, seen 899 / 48 / -702. By the first plain print 2 % back, without the whole-ms rule: 2 182 / 56 / -1 834 and 912 / 58 / -749. The minuses shrink by every reading; the fall of the seen days does not.
- Z less live, 3-day blocks: new +25 [-177 .. +233], seen -54 [-153 .. +38]; minuses +903 [+637 .. +1 203] and +315 [+147 .. +564].
- R before the deposit, slow less fast: fine -0.48 [-0.66 .. -0.30] and -0.30 [-0.62 .. -0.05]; every contract -0.51 and **-0.02 [-0.18 .. +0.17]**: the thesis fails there, and the page says so in the thesis and in the card.
- 16 pairs: new 2 023 - 2 191 $, 14 above live; seen 875 - 924, none above live.

## 3. Chance

1 000 draws of my own, as many late lots dropped. Share of draws Z does better than, whole sticks / single lots:

| | $ | fall | minuses |
|---|---|---|---|
| new, fine | 98 / 100 | 99 / 100 | 100 / 100 |
| seen, fine | 91 / 100 | **16 / 14** | 95 / 100 |
| new, every | 97 / 100 | **54 / 94** | 99 / 100 |
| seen, every | 100 / 100 | 79 / 96 | 97 / 100 |

The page's 12 / 18 (lots / sticks) for the seen fall is right: the smaller fall of the seen days is not beyond chance.

## 4. March

53 minuses a grid, -340.3 $: the book 3 / -31, came back 26 / -149, went on 23 / -156, other 1 / -4. All equal, and so are the other eight months (645 / -3 274). The book takes 148.9 $ of 103.5 lots = 1.44 $ a lot, the other months 0.44 - 0.99. 21 of 53 had stood 3 % our way.

The kind rule is in 28b21aeb7 (23:28:42 UTC); the first tables of the reader on the server are of 00:19, `march-lots.tsv` of 00:25 UTC; `march.rs` is unchanged from that commit to the head.

## 5. The rest

`kb.py check` on the head: 0 errors. GC and Quality: success on 12472a36f. Code after the binary that was read (41e8367df): lint and the launcher only. Days: the reader stops outside 1 February - 31 July and 1 October - 18 December. The changes in `riskset` and `src/wickentry` are visibility and one wrapper.

## Not checked

Sections 2, 3, 5, 6 and 8d of the page (the life alone, the levers, why, the floor), the other groupings of the thesis, the halves and the picks; March's (b) and (c) only against the page's own tables; the cancel in the exchange's queue.

# Second look, the delta: `t3/tk1125-fast-turn` @ 6b69637a618a625bff8134e6c71f1f29f69fca43

**Verdict: LAND.** Every item of the list above is done; the texts of both critics are in with their numbers. Rows not counted again.

Scope vs owner words: «а как это убрать чтобы не заруинить стратежку?» and «надо изучить природы минусов в марте и сделать выводы»: the delta adds what the critics and I asked for, no new rule, nothing chosen for live.
Speed first: the diff, one build of ten lines, one list of stored files; no run of the reader, no lock.

1. **Merge.** Master 8b96d2bbb is inside the branch, a trial merge gives the branch's own tree. Against master the three Rust files differ only by wider visibility, `repeated`, `load_on_base` (master's `load_charged` is another function and stays) and the import lines; `locked`, `load_based`, `row`, `row_tests` are all there. The card loses no line: one is added, one is brought up to date.
2. **`books::mark(.., true)`.** With it an hour the store does not hold stops the reading. The merged reader was not run on the ranges. The hours it asks for are all there: new 2 260 = 2 221 books + 39 marked missing, seen 915 = 915 books. The same counts as in the run that was read, which fetched nothing.
3. **The test.** `times` over an order row read from a file. As written (7, 4); with `t_order` in the function, or with the arrival's column read as the bounce, (11, 4), and the test's equality is false (the function taken out and compiled both ways). It ran in GC on this head: ok.
4. **My texts 3 - 7:** the sign at 6 / 8 ms with and without the BABYUSDT lot, which bounce, 40 rules, 123 -> 87 beside chance (52 by sticks, 93 by lots), the lot out of the every-contract rows with 4 526 and 4 767 $. In the page and the card.
5. **H-602 critic, 5 texts:** the late fill (-0.22 / -0.08, both bands over zero) in the text and as a row, no forward check, 22 - 27 March, «past our stop more often» with +0.48 / +0.02 and -0.05 / +0.16, the 1 s life beside Z and Z + take. Numbers equal the record.
6. **H-601 critic, 9 texts:** in `risk-set-feb-jul.md` (eight) and `risk-set.md` (one); the table of eight rows equals the record cell by cell. The two seen-days readings (949 and 954 $) are named as two.
7. `kb.py check` 0 errors; GC and Quality success on this head.

For the next commit, one line: «Gates and run» still says that after 41e8367df there are «lint and launcher only»; the merge and `times` came after it. The arithmetic is the same by reading.
