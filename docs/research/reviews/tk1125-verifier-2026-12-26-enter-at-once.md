# TK-1125, verifier: H-593, going in at once where money stands ahead; the mends of H-591 and H-592

Head b4e7f9365e8f72ad65d8d5c1e3ff07ffa81cf70c, branch `t3/tk1125-enter-at-once`. Page `kb/task/TK-1125/enter-at-once.md`. GC and Quality are a success on this SHA; no conflict with master. Days read: 31 October - 10 November 2026 (31 October only as the 24 h before); 24 Dec not opened.

**RETURN: three texts, no rerun. The money is right to the cent and the «no» stands, also with the exact price at the arrival. What does not stand is the «why»: three quarters of the loss is cost, not the price.**
1. **Of -0.326 R the price's own way is -0.082 [-0.165 .. -0.005], the cost -0.245 [-0.270 .. -0.223]**: spread 0.087, depth 0.098, fees 0.059. The page counts the fees only and writes «the rest is the price».
2. **Without a stop the price goes nowhere after we are in**: -3 bps [-10 .. +3] in 1 s, -5 [-22 .. +10] in 10 s. The stick does stand; there is no return to sell.
3. **There is a place where the way is above zero before costs, and it is the other end of the mark**: falls on quiet coins, while the push is still on. After costs it is zero.

- Scope vs owner words: «где купить в конце палки так чтобы ебало себе не сломать если что» - bought at once it loses, worst lot -20.7 $ at a planned 5 $; «огромный винрейт типа 90%+» - the most any row wins is 71 of 100, at a win of 0.54 of a loss; «соотношение 1к1.5 или 1к2» - the named row has 1.00; «с ебаным шагом цены монеты» - fine -0.281, coarse -0.364.
- Speed first: own pass over 419 books, quotes and tapes 60 - 110 s on 4 threads, tables a few seconds; the page's run was not started again.

## The three mends
1. **«Attack», «the rest is the price».** The gap of 0.232 to the other thirds is 0.101 way and 0.131 cost (depth 0.067, spread 0.032, fees 0.031). Put the split of the named row beside it (table below) and say it in the result line: about a quarter price, three quarters cost.
2. **A path is missing** (В-282). Write in the place of item 3 above with its caveats (section «Where the way is above zero»).
3. **Card: «no row above zero»** is true with the band only. Points above zero exist: live's moments, middle third, post-only, stop a quarter beyond, half back +0.082 [-0.102 .. +0.222] (87 fills); coarse step, live's moments, high third, post-only +0.223 [-0.005 .. +0.522] (70). In all 26 points of 522 rows are above zero, 5 of them on 60 lots and more; the band of none is (corrected: it said 526 rows).

Not blocking: the low and middle thirds (-0.082, -0.107) are too good. The «book at arrival» is the next message, 14 ms after the arrival at the middle and 23 ms at 90 of 100, and in a stick still falling a later price is a cheaper one. With the best quote of the arrival's own ms: about -0.13 to -0.17. The high third stays the worst.

## Item 1. The mends of H-591 and H-592: 14 of 14 done
- **H-591**: speed and refusals beside the 2.67, page and card; the push alone 3.17; the day's $ named as not knowable with 1.08 and 1.29 beside; the 13.5 % as the stamp, 0 rebuild faults; the takers' $ not yet arrived; 3.4 against 41.7 of 100; master merged.
- **H-592**: a price gate of 20 % (`same_asset`) takes ON and QNT out, marks and reading run again and named as a mend after the reading; 595 moments, 1 306 with neither market; `both` 1.07 [0.74 .. 1.38] (mine 1.07 [0.73 .. 1.37]), OKX 1.33 [1.03 .. 1.68] (1.33 [1.03 .. 1.69]), at its arrival 1.19 (1.19), B 0.13; «not told» in headline and card; the age whole; one coin; CI green.

## Item 2. The money
Own Rust in `kb/task/TK-1125/enter-at-once-verify/` (`en_v.rs` lots, `es_v.rs` tables, `en.txt` the comparison).
- **Lot by lot:** market 28 506 of 28 556 the same to 0.000001 $, post-only 6 283 of 6 290, live's limit 1 013 of 1 013. Of the other 57, 47 leave where no book message comes within 100 ms (the page takes the quote, I the last message; at most 3.9 $ a lot, one of them in the named row); 10 are two sticks of UAIUSDT with one calling print, which my comparison mixes up: equal by hand.
- Every other figure of the page as well: strata, without the best coins, hour, day, added marks (-0.319, -0.345), fall 1 131 $, worst -20.7 $, one deposit -945 / -278 / -49 / -862 / -305 $.

| high third, one a stick, market | R | way, mid to mid | spread, both legs | depth, both legs | fees |
|---|---|---|---|---|---|
| **stop at the extreme, 10 s** | **-0.326** | **-0.082 [-0.165 .. -0.005]** | 0.087 | 0.098 | 0.059 |
| the same by the quotes of the ms | -0.338 [-0.432 .. -0.252] | -0.088 [-0.170 .. -0.012] | 0.096 | 0.095 | 0.059 |
| the same, out after 1 s | -0.295 | -0.048 [-0.102 .. +0.005] | 0.090 | 0.098 | 0.059 |
| the same, half back | -0.241 | -0.019 [-0.074 .. +0.030] | 0.096 | 0.077 | 0.048 |
| no stop, 10 s | -0.288 [-0.441 .. -0.142] | -0.054 [-0.200 .. +0.084] | 0.081 | 0.094 | 0.059 |
| low third, named row | -0.082 | +0.016 | 0.050 | 0.022 | 0.026 |

- **Why the cost is so large in R:** the stop with fees is 1.10 % of the lot at the middle, so 5 $ need a lot of 455 $, and each bp of cost weighs more.
- **In the flight, beside the -0.326:** from the last quote known at the send to the arrival the mid has gone 15 bps [10 .. 20] away from us in the high third, 0.17 R. The return we would buy is partly over before the order is there.

### The attack on the price at arrival
With the last book message **before** the arrival the named row is -0.048, not -0.326. That looked like a rerun; it is an artefact. Inside a stick the messages lag: at the arrival the last message of the low third is 255 bps over the extreme, the quote 75. The best quotes carry their own ms, so I priced both legs by them:

| named row | page | quotes, depth of the last message | quotes, depth of the page's message | lots that fit the best ask (no depth to guess) |
|---|---|---|---|---|
| low | -0.082 | -0.299 | -0.150 | -0.130 (399) |
| middle | -0.107 | -0.328 | -0.154 | -0.130 (292) |
| high | -0.326 | -0.338 | -0.357 | -0.359 (137) |
| high less the rest | -0.232 [-0.342 .. -0.138] | -0.025 | -0.206 [-0.318 .. -0.107] | |

The last message's depth has no asks near a price that has just fallen, so its column is too dark for the low and middle thirds. The bar fails on its first half in every column.

The same lag empties the post-only rows of the low and middle thirds (16 of 762 and 38 of 694 fill): the price is taken from a book of before the blow and refused. They say nothing about those thirds.

## Item 3. The order of things: right
Pushed on GitHub (UTC, 26.12): rows, bar and guess 05:27:56; added rows 05:36:00; blind counts 06:24:23; reading started 06:24:25, written 06:26:34, pushed 06:27:36. The added rows stand in their own section, «before any money was read».

## Item 4. The «no» attacked
**The best row** (post-only, a quarter beyond, half back), high third, -0.033 [-0.132 .. +0.070], won 64 at a win of 0.51 of a loss (66 are needed):

| place | lots | R | won |
|---|---|---|---|
| fine / coarse | 165 / 188 | +0.06 [-0.11 .. +0.19] / -0.11 [-0.21 .. +0.00] | 72 / 57 |
| falls / rises | 187 / 166 | -0.01 [-0.14 .. +0.12] / -0.06 [-0.18 .. +0.05] | 66 / 61 |
| way thirds | 110 / 124 / 119 | -0.01 / -0.04 / -0.05 | 68 / 61 / 62 |
| day $ thirds | 133 / 117 / 103 | -0.02 / -0.17 / +0.10 [-0.14 .. +0.26] | 60 / 58 / 75 |

- Filled at the touch, first in the queue (the best that can be): -0.014 [-0.109 .. +0.077]. Its way is -0.001: this row pays its cost and nothing else.
- Going **with** the stick instead, after half spreads and fees: below zero in every third, -12 to -15 bps in the high one (1 - 10 s).

### Where the way is above zero
By the quotes, one a stick, no stop. 1 624 looks at places, thirds and horizons (they overlap): the band is above zero in 303, below in 63. The high third gives none of the 25 best.

| falls, the coin's $ of the 24 h before under 56 M | moments | +1 s | +10 s | +60 s, bps |
|---|---|---|---|---|
| all | 416, 126 coins | +31 [+20 .. +44] | **+48 [+31 .. +64]** | +54 [+29 .. +80] |
| days 1 - 5 / 6 - 10 | 164 / 252 | +28 / +34 | +41 / +52 | +19 / +77 |
| without the 3 best coins | 380 | +24 | +39 [+24 .. +54] | +41 [+16 .. +66] |
| `reach` low / middle / high | 191 / 134 / 91 | +44 / +31 / +6 | +60 / +53 / +14 [-20 .. +46] | +49 / +88 / +17 |
| falls, larger coins | 397 / 369 | +1 / -12 | +15 / -4 | +16 / -4 |
| rises, the same quiet coins | 298 | +0 | -2 [-20 .. +15] | -6 |

- **After costs, at the market:** stop a quarter beyond, 10 s -0.036 [-0.087 .. +0.012]; no stop, 60 s +0.047 [-0.076 .. +0.173] (the depth of the page's message; the last message's gives -0.111 and -0.064). The way is as large as the cost.
- **A maker saves the way in only** (corrected at the second reading; it said «a maker does not pay it», which is false). Live's limit on the same falls: way +0.31 [+0.11 .. +0.54], R +0.08 [-0.17 .. +0.35] (113 fills): 0.20 goes to the spread and depth of the market way out, 0.05 to fees. On rises way -0.24, R -0.41 [-0.65 .. -0.18] (78).
- **A lead, not a result**: picked after the looks on seen days; ten days of one market, and in `calm-before.md` the pool leaned to falls and the live order to rises, so the side alone is no rule.

## Paths (model, for the coordinator)
1. Falls on quiet coins, a maker's order, on the other seen days: the rule written before (under 56 M $ of the 24 h before, falls only, 10 s), rises beside it as the control.
2. The cost is the enemy here, on the way out as well: a maker's way out beside the clock's; the price of the entry from the best quotes, not from the book messages: in a stick the next one comes 14 ms later at the middle.
3. The high third as a sign to stay out of the market order, not as a sign to go in.

# Second reading: 82e0725fe8ecd5b63cb57300e4af61b23e033647

Read: the difference above b4e7f9365 (the page and the card's line; no code). No conflict with master. GC and Quality were still queued at the reading.

**RETURN: three lines. One of them is my own error, taken over from the record above.**
- Scope vs owner words: «поверхностные выводы ложно положительные ложноотрицательные не нужны» - line 1 is a false positive about the maker, line 2 a false negative about the rows.
- Speed first: one pass of the own reader (under two minutes) for the maker's split; nothing else run.

1. **Page, the path: «Live's limit at the extreme does not pay that cost» is false.** Split now (`maker.md`): of its way of +0.31 R 0.20 [0.15 .. 0.26] goes to the spread and depth of the market way out and 0.05 to fees; the way in costs nothing (-0.02 [-0.10 .. +0.07]). So the maker's entry alone does not keep the way, and H-597 needs a way out by a limit beside the clock's. Text: «Live's limit at the extreme saves the cost of the way in, not of the way out: on the same falls way +0.31 R, less 0.20 for the market way out and 0.05 of fees, R +0.08 [-0.17 .. +0.35] (113 fills)».
2. **Card: «of 526 rows ... two points are» is false.** 26 points of 522 rows are above zero, 5 of them on 60 lots and more, the band of none. The two were my examples, not the count; 526 was my miscount.
3. **Page, two places beside the split:**
   - «about 0.04 of the 0.23 between the thirds» stands one paragraph above «fees 0.031»: the first is the high third against the low one at the middle lot, the second against both others at the mean. Drop the fee sentence of «Attack», the split replaces it.
   - «15 bps away from us, 0.17 R» sits in «What the loss is made of» and reads as a part of the loss. Add: «before the entry, not a part of the -0.326».

Right, with their objects: every number of the split and both bands, the gap by parts, the mid without a stop, the low and middle thirds, the post-only fills, the falls by days and without three coins, the rises, the looks and the caveats. Nothing else is said more strongly than here.

Not blocking: «It is not the way» in «Attack» means the size of the blow, and the next paragraph gives a quarter to «the price's own way» (better «the size of the blow»); -0.036 R is at 10 s; the +48 bps are over all thirds of `reach`, by thirds +60 / +53 / +14 [-20 .. +46]; the result line does not carry the split.

# Third reading: c0a1b3a413f300c3de637ddee0c6fbcf4f50e8c5

Read: the difference above 82e0725fe (page, card, my record merged as it was). No file of `looks/`, `src/` or `tools/` changed since b4e7f9365, whose GC and Quality are a success; on this head both were queued at the reading, `tools/land.sh` holds the landing until they are green. No conflict with master.

**LAND: the three lines are in, with their numbers and objects; nothing is said more strongly than above.**
- Scope vs owner words: «поверхностные выводы ложно положительные ложноотрицательные не нужны» - the false line about the maker and the false count are gone; the lead stands as a lead with its looks and its seen days.
- Speed first: texts only, nothing run.
1. The path: way +0.31 R, less 0.20 for the market way out and 0.05 of fees, R +0.08 [-0.17 .. +0.35] (113): as in `maker.md`; a limit way out beside the clock's in H-597.
2. The card: 26 points of 522 rows above zero, 5 on 60 lots and more, the band of none.
3. The fee sentence is out, the 0.17 R is marked as before the entry. Also in: «the size of the blow», the +48 bps by thirds of `reach`.

Not blocking: -0.036 R in the path is the way out after 10 s, the page does not say so.
