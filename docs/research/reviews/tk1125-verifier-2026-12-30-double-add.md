# TK-1125 verifier: H-641, add to a lot that already pays

`t3/tk1125-double-add` @ c6ace7fa9d007671a33bb12196b22b05be4cecf3 against its base `t3/tk1125-double` 768b69ab1. **RETURN for texts only (T1 - T6); no rerun. The money of the add is right. The larger order beside it is too generous by about 1 200 $ on February - July; with real fills it still earns more than every add row, so the direction stands.**

Scope vs owner words: «выясни как удвоить прибыль без просадки или с малой просадкой» -> 32 cells and 2 later ones on stored lots, no engine pass; nothing beyond row 3 of `double.md`. «мы ищем взлом а не опровержение» -> the page must say what part pays and where it leads (T3, T4).
Speed first: stored lots and tables; own Rust reader 2 s for two days, own twin count 18 s; the branch's binary run on two days only (33 s). No full read on srv.

$ are February - July | 1 October - 18 December, 4 ms, brake on.

## 1. The page against the frame: holds, two gaps

- Rule before numbers: the rule and cells of item 3 were committed 29.12 22:34 UTC, their first $ 30.12 00:56; the two cells of item 6 at 00:57, their $ at 01:34. The rule's text is unchanged since.
- Days, ruler 4 362 | 1 366 $, fees, 1 000 $ most out: as the frame asks. The four committed `rows.tsv` equal the srv outputs byte for byte. No item 3 row makes more than version 4 on any of the three roads (best 4 362 | 1 309 against 4 940 | 1 679 at 3 ms; 2 308 | 442 against 2 918 | 826 as in life).
- The pick by the written rule (half, post-only, stop at entry, 3 287 $) is right.
- Gaps: the mirror is not printed (T5); the Result table shows the larger order held to 500 $, the reading rule names 1 000 $ (T1).
- CI on the head SHA: GC and Quality success.

## 2. The money of the add: right, no look ahead

Own reader (tape, fills, stops, deposit and brake written from the page's text) against the branch's binary on the same days:

| days | row | $ code / mine | adds a grid | add $ code / mine |
|---|---|---|---|---|
| 23 - 24 October | version 4 | 129 / 128.7 | - | - |
| | half, stop left | 87 / 87.4 | 28.5 / 28.0 | 4 / 4.7 |
| | whole, stop left | 104 / 109.2 | 28.8 / 28.0 | 22 / 25.3 |
| | half, at risk | 81 / 79.8 | 29.0 / 28.0 | 1 / 0.5 |
| | half, at entry | 55 / 55.7 | 29.0 / 28.0 | -15 / -13.5 |
| 10 - 11 June | version 4 | 77 / 75.5 | - | - |
| | half, stop left | 72 / 70.5 | 10 / 10 | -4 / -5.0 |
| | whole, stop left | 68 / 65.4 | 10 / 10 | -9 / -10.0 |
| | half, at risk | 66 / 65.9 | 10 / 10 | -6 / -6.6 |
| | half, at entry | 61 / 67.5 | 10 / 10 | -8 / -5.5 |

What is left of the gap: my lots are the dump of 28.12 (before the repaired rules), my moved stop is priced at the print without the book's depth. On eight such pairs of days (16 days) the half with the stop left earns +129 $ in the added part, seven of the eight above zero.

Three lots by hand (ms from the lot's fill; half of the order; stop at risk):

| lot | news, arrival | fill | the whole's stop | the third | end |
|---|---|---|---|---|---|
| won: AGTUSDT long, fill 1792729726778 at 0.072596 | +1, +9 | +220, sellers at 0.073851 and 0.07385, limit 0.07385975, 70.81 $ | 0.070954, not reached | 47.21 $ sold at +8, +1.17 $, stays sold | +14 450 at 0.07900, taker: **+4.89 $** |
| lost: IRYSUSDT short, fill 1792783466408 at 0.33728 | +1, +9 | +18, buyers from 0.33526, limit 0.334932, 153.69 $ | 0.339561 (own 0.341976), hit | not reached | bought back at +68 at 0.34463, taker: **-4.53 $**, the first part -6.85 $; with the stop left +77 at 0.34201, maker: -3.29 and -4.37 $ |
| not filled: IRYSUSDT long, fill 1792783511210 at 0.34509 | +208, +216 | no seller a step under 0.348045 before the exit at +5 427 | - | sold as stored | nothing added; the lot itself won 18.70 $ |

- The order leaves 4 ms after the print and arrives 4 ms later; the fill needs a taker's print a whole step beyond, for its coins; the stop moves only from the news of the fill. No later print is used.
- The lost lot shows why moving the stop costs: a market order 2 flights late against a maker limit.
- One small thing against the add: a limit refused and sent again is taken as standing without a second look at the price at its arrival (`tape.rs`, `post`). Not counted; one line in Limits (T6).

## 3. The larger order beside it: too generous, and the direction holds

The ruler takes every larger order as filled in full and sells it at the stored result per $; the add pays its own walk of the book at the exit. `double-gas.md` items 1 - 2 fill only what printed beyond the price and walk the book. Its stored table (branch `t3/tk1125-double-gas`, not verified yet) and my own count:

| larger version 4 | $ | bad case % |
|---|---|---|
| page, k 1.65, 1 000 $ held (mine 6 262 \| 1 915) | 6 242 \| - | 10.32 \| - |
| plain k 1.5, filled, exit walked (`double-gas`), 1.40 filled | 5 234 \| 1 715 | 8.20 \| 8.62 |
| plain k 2, the same, 1.78 filled | 5 285 \| 1 807 | 9.49 \| 9.69 |
| mine, k 1.5, filled by the tape, no exit walk | 5 754 \| 1 823 | 8.19 \| 8.61 |

So filled $ stop growing near 5 400 $ on February - July. Each add row beside the best filled plain k at no larger bad case (to 0.02 points):

| row | $ | page's larger order (500 $ held) | filled larger order |
|---|---|---|---|
| half, stop left | 4 299 \| 1 492 | 6 613 \| 1 513 | **5 390 \| 1 669** |
| whole, stop left | 4 095 \| 1 562 | 6 899 \| 1 779 | **5 390 \| 1 687** |
| half, at risk | 3 682 \| 1 049 | 6 344 \| 1 513 | **5 390 \| 1 687** |
| half, at entry | 3 287 \| 673 | 5 376 \| 1 960 | **4 975 \| 1 825** |

- February - July: clear, at least 1 091 $ apart. October - December: the half with the stop left is 177 $ behind, but at a bad case 0.4 points lower the filled order makes 1 477 $, less than the row: not decided there. The paired shares against the filled order: not counted.
- The comparison still leans to the add: it takes all $ printed beyond its price, the filled larger order 10 % of them.
- **Against version 4 as it is:** half, stop left -63 | +126 $, whole -267 | +196 $; largest fall 9.15 | 7.36 % against 7.11 | 7.14, bad case 10.30 | 8.43 against 7.35 | 7.53. The small fall of the frame fails on February - July. $ per point of bad case: 417 | 177 against 593 | 181.

## 4. What works, and what to try

- The added part pays: +328 | +225 $, the same add at a random moment -607 | -161 $.
- Why the first order does it better: in 84 | 77 % of the lots that get there the print at +0.5 stop comes within 10 ms of the fill. The point is mostly the bounce itself, not a later confirmation, so the add buys the same bounce half a stop dearer.
- Why the add keeps little: 32 | 24 % are not filled, and those are the lots that run. If every half were filled at its point (brake off, fees in): about 1 170 | 430 $ against 328 | 225 $.
- Long against short (corrected at the second reading): the filled adds make 0.33 | 1.02 $ each on longs, 0.45 | 0.60 $ on shorts. The first text said 1.21 | 1.93 against 0.69 | 0.72 $: that is every half filled at its point, brake off, not what the add earns. What does speak for longs is the first order: 3.22 | 3.48 $ a lot against 2.51 | 2.30 $ for shorts.
- **Try next:** put these $ into the first order of the longs only, filled and walked as in `double-gas.md`, with its state «while under 2 %» (its k 1.5 already makes 5 166 | 1 647 $ at 7.85 | 8.42 % on both sides). A hint from seen days, not a result.

## 5. The texts to change (`kb/task/TK-1125/double-add.md`)

- **T1.** Result table, last column: head «larger version 4 at no larger bad case, filled by the tape and walked (`double-gas.md`), $», values 5 390 | 1 669, 5 390 | 1 687, 5 390 | 1 687, 4 975 | 1 825. Drop the shares there, or say «share against the order filled in full, 1 000 $ held: 0 | 8, 0 | 5, 0 | 0, 0 | 0 %».
- **T2.** Bold first line -> «**The add pays (+328 | +225 $) but brings more fall than a larger first order for the same $: behind it by 1 091 $ on February - July; on October - December by 177 $, not decided. Nothing comes near twice.**»
- **T3** (corrected at the second reading). «Try next. Not another add at +0.5 stop: … (the ruler wins every row) … none was seen in this count.» -> «**Try next.** The same $ in the first order of the longs, filled as in `double-gas.md`: version 4 makes 3.22 | 3.48 $ a long lot and 2.51 | 2.30 $ a short one. The filled adds do not decide the side: longs 0.33 | 1.02 $ each, shorts 0.45 | 0.60 $.» A result closes no variant (В-282).
- **T4.** «Why», a new point 1a: «In 84 | 77 % of the lots that get there the point is reached within 10 ms of the fill: it is the bounce itself, so the add buys it half a stop dearer; the 32 | 24 % not filled are the lots that run.»
- **T5.** After the pick, the mirror: «Chosen on October - December: half, post-only, stop at risk, third kept, 1 068 $; on February - July 3 593 $, under version 4.»
- **T6.** Limits: «The ruler of items 3, 4 and 6 fills a larger order in full and does not walk its exit: about 1 200 $ too much on February - July. The add takes all $ printed beyond its price. A limit sent again is not checked a second time at its arrival.» And «No critic and no verifier reading yet» -> «Verifier: `docs/research/reviews/tk1125-verifier-2026-12-30-double-add.md`; no critic yet; no Chronicle entry.»

Not checked: the 3 ms road's books, the count table's bands, a full recount of either range, the inside of the `double-gas` reader. Own sources: srv `/tmp/tk1125-vadd/{hand,twin}.rs`.
