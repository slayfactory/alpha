# TK-1125 / H-584, verifier: the limit deeper than the stick's extreme

Branch `t3/tk1125-looks-26` @ 8ba80a881c3f181b71d350074f828d6640ddd976, page `kb/task/TK-1125/deeper-limit.md`. 26.12.2026. Seen days 1 Oct - 18 Dec 2026, $ of one 500 $ deposit, a mean of four grids, order's life 5 s unless said.

**RETURN, texts only. Every number is right; the bold sentence gives to the depth what belongs to the choice of blows.**
1. **On the same blows the deeper price earns more and is stopped less**: 0.3 % beyond +402 $ [264 .. 570], 1 % +777 [546 .. 1 045], 2 % +760 [548 .. 1 005]; stopped 53 -> 46, 78 -> 57, 93 -> 63 of 100.
2. **The deeper row is lower because it misses the blows that turn before it**: 68 a grid worth 558 $ (0.3 %), 188 worth 1 515 $ (1 %), 266 worth 1 607 $ (2 %); of these only 7, 7 and 21 of 100 are stopped at the extreme.
3. Neither the stop, the clock, the re-send, the order's life nor the price rule turns the order of the rows: eleven variants, one direction.

- Scope vs owner words: «где купить в конце палки так чтобы ебало себе не сломать если что» - the look answers it, one page, no extra run. As worded he would hear «a better price is worse»; the measured answer is «a better price helps, but it is given mostly on the blows that go on».
- Speed first: no engine turn; stored orders and the tick store, own reader, 4 threads: 11.8 s for 6 depths x 11 variants (the page's own look: half a minute).

## How
Own Rust `kb/task/TK-1125/deeper-limit-verify/deep_v.rs` (plain `rustc`, own `.tk` decoder), output `dv.txt` beside it. Input: the 3 491 orders of the fine step; the earlier refused orders of the same blow from `blow-orders.tsv` (412 orders have one). Bands: coin-days, 4 000 draws.

## 1. CI
GC success, Quality success, both on 8ba80a881. The diff is one page.

## 2. The rows
| beyond | lots | $ page / mine | own band | minuses page / mine | stopped | last third of the stick | less the extreme, page | mine |
|---|---|---|---|---|---|---|---|---|
| 0 % | 405 | 911 / 911 | 539 .. 1 286 | -1 051 / -1 051 | 45 / 45 | 75 | 0 | 0 |
| 0.3 % | 336 | 755 / 755 | 432 .. 1 100 | -914 / -914 | 46 / 46 | 75 | -156 [-393 .. 81] | -156 [-398 .. 74] |
| 1 % | 216 | 174 / 174 | -66 .. 419 | -664 / -664 | 57 / 57 | 71 | -737 [-1 145 .. -329] | -737 [-1 149 .. -362] |
| 2 % | 139 | 65 / 65 | -141 .. 269 | -449 / -449 | 63 / 63 | 68 | -846 [-1 290 .. -403] | -846 [-1 276 .. -427] |

0.5 % and 3 % also equal. «Not nearer to the end» holds: the share of fills in the last third does not grow (75, 75, 71, 68).

## 3. Place and choice of blows apart
| beyond | blows where both fill: $ at the extreme (stopped) -> at the depth (stopped) | gain of the place | blows only the extreme gets: n, $ (stopped) |
|---|---|---|---|
| 0.3 % | 336: 353 (53) -> 755 (46) | +402 [264 .. 570] | 68, 558 (7) |
| 0.5 % | 284: -3 (62) -> 605 (50) | +608 [406 .. 862] | 121, 914 (7) |
| 1 % | 216: -603 (78) -> 174 (57) | +777 [546 .. 1 045] | 188, 1 515 (7) |
| 2 % | 139: -695 (93) -> 65 (63) | +760 [548 .. 1 005] | 266, 1 607 (21) |

The 139 blows a grid that fill at every one of 0, 0.3, 1 and 2 %: **-695 / -636 / -324 / +65 $**, stopped 93 / 91 / 78 / 63 of 100.

What this gain is and is not: most of it is arithmetic (the same blow, bought cheaper by the depth). «Both fill» is known only after the price has gone on, so +777 $ is not money on offer; it is the size of the price's part. No blow is filled at a depth and not at the extreme (0 of 3 491), so a deeper order brings no new blows, only a better price on the worse ones.

So the second bold sentence is right in its fact (blows that go 1 % beyond: 78 of 100 stopped at the extreme; the others 7) and it is the whole reason; the first one, «deeper is worse», is not a property of the place.

## 4. Is it the stop, the clock, the re-send, the price rule?
$ at 0 / 0.3 / 1 / 2 %, then the 1 % row less the extreme, then the gain of the place at 1 % on the same blows:

| variant | 0 | 0.3 | 1 | 2 | 1 % less the extreme | same blows, 1 % |
|---|---|---|---|---|---|---|
| page's rule | 911 | 755 | 174 | 65 | -737 [-1 149 .. -362] | +777 |
| last print before | 1 029 | 855 | 235 | 86 | -793 [-1 193 .. -429] | +703 |
| first print after | 1 296 | 1 064 | 335 | 185 | -962 [-1 397 .. -572] | +598 |
| stop half as wide | 521 | 406 | 83 | 84 | -438 [-665 .. -238] | +332 |
| no stop, size as live | 1 406 | 1 164 | 451 | 372 | -955 [-1 464 .. -539] | +602 |
| stop left at the extreme order's place | 911 | 818 | 134 | 165 | -777 [-1 240 .. -364] | +737 |
| clock 5 s | 734 | 683 | 129 | 120 | -605 [-1 006 .. -249] | +812 |
| clock 30 s | 601 | 564 | 84 | 64 | -516 [-937 .. -113] | +755 |
| clock 60 s | 659 | 640 | 89 | 36 | -570 [-1 017 .. -138] | +736 |
| from the first send, refused ones used | 911 | 817 | 275 | 157 | -636 [-1 062 .. -258] | +685 |
| order's life 1 s | 822 | 751 | 169 | 141 | -652 [-1 022 .. -320] | +413 |

- One direction in all eleven, on both sides: the row falls, the same blows gain.
- **0.3 % beyond is not told apart from the extreme** in nine of eleven (the band holds zero; not in «half stop» and «no stop»). In the 1 s life it is 751 $ against 822 (-71 [-284 .. 129]) with minuses -558 against -758 and +0.64 R a lot against +0.53.
- The missing re-send costs the deep rows a part, not the order: 1 % 174 -> 275 $ [21 .. 536].
- «No stop» is a probe of the cause, not a proposal: the loss of a lot is then open.

## 5. Texts to change
1. Line 5, bold. Instead of «Deeper is worse, and not nearer to the end: … A price beyond the known extreme is itself the sign that the stick still flies.»: «**A deeper order earns less, and is not nearer to the end: 911 $ at the extreme, 174 at 1 % beyond, 65 at 2 %. Not because of the price: on the same blows 1 % deeper is +777 $ [546 .. 1 045] and stopped 57 of 100 against 78. It misses the 188 blows that turn before it (1 515 $, 7 of 100 stopped) and gets the 216 that go on (-603 $ at the extreme).**»
2. Line 5, «Less the extreme: 0.3 % -156 $ [-393 .. 81]»: add «not told apart from zero»; «worse» starts at 0.5 %.
3. Line 7, «the share of stops grows with the depth. It grows.»: add «by which blows are left; on the same blows it falls: 78 -> 57 at 1 %, 93 -> 63 at 2 %».
4. The own $ of the deep rows want their bands: 1 % 174 [-66 .. 419], 2 % 65 [-141 .. 269], not told apart from zero.
5. Line 43: the re-send is now looked at: 1 % 275 $, 2 % 157 $ from the first send, the same order of rows.
6. No way forward on the page (В-282). What the split points to, none run: (a) a mark known at the send that tells the blows that go 1 % beyond from the others: the split is worth -603 against +1 515 $ at the extreme (at 2 %: -695 against +1 607); (b) 0.3 % beyond with the 1 s life, on days not yet seen; (c) a deeper order beside the live one, on one deposit: it adds at most its own row (174 $ [-66 .. 419]) and doubles the risk in the blows that go on. A tighter stop does not use the mark: half as wide gives 521 $ against 911.
7. Bank H-584, notes: the same two numbers (same blows +777 $, missed blows 1 515 $) and «verified» after the fix.

## Not checked
- The colour exit and the MACD life at the deeper places; the deposit's limit with two orders; every contract; the order of prints inside a ms.
- The page's columns by month, «without 23.10 evening», «without 3 best coins» and the rows given as shares of the stick: not redone.
- The deeper price is not rounded to the tick in either reader (fine step, below 1 bp of the price).

## Second reading: 4e33b85990699d24af3d4bf21669b50a1e8ec814 (26.12.2026)
**RETURN, three texts.** The seven texts of section 5 are in and agree with the numbers here; my record, reader and output came over unchanged. No new pass. GC and Quality of this head were still running when read.

- Scope vs owner words: «где купить в конце палки так чтобы ебало себе не сломать если что» - the page now says it: a better price helps, but it is given on the blows that go on.
- Speed first: texts only; `dv.txt` read again, no pass.

1. **«What the split points to», item 1, names the wrong rows.** H-577 is the second after a funding stamp (TK-1127), not a trade against the wave and not a mark of a stick. H-549 is the wave trade itself, on coins of the fine step: another trade, not a sign at our send. H-540 waits as a rule for the size; its step 1, «knows the flight», does not hold inside the months. No wave row «did not hold on the shut half» either: H-548 read there +0.156 % a lot, not decidable. The rows that did ask this question are H-573, H-541, H-542, H-566 and H-571. Instead: «1. A mark known at the send that tells the two apart. None read so far does it: twelve marks together (H-573) are no better than 5 %; the size of the push (H-541), the money taken away behind the extreme (H-542) and forced closing on other exchanges (H-566) are not decidable on what was read; the money behind the extreme (H-540) holds for the size, not for knowing the flight; the mark's row in the stick's way (H-571) waits for days not yet seen. A new one must name what it sees that they did not.»
2. The same item, «the largest split found in these looks»: **my own wrong words**, taken over from section 5 (mended there). At 2 % the split is wider (-695 against +1 607 $), and a split made by what came after cannot be ranked beside marks known at the send. Strike it.
3. Line 3, «every number redone by the verifier»: too wide. Redone: the rows 0 - 3 % beyond, both lives, in lots, $, R, minuses, fall, stopped, stopped in 1 s, went on by 2 %, less the extreme. Not redone: 5 %, the shares of the stick, won, plus / minus, worst, the months, the two «without» columns. Instead: «the rows from 0 to 3 % beyond redone by the verifier (…), not the 5 %, the shares of the stick, the months and the «without» columns».

Bank H-584 after the fix: the notes as planned (+777 $, 1 515 $); its next step still reads «verifier with H-582», it should name H-585, which takes up this split.
