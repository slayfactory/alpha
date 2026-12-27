# TK-1125 critic: H-617, a sign in time for the first part

Read: `kb/task/TK-1125/early-sign.md` @ e109a42b2 with its tables, `looks/src/riskset/early.rs`, `early_money.rs`; part A: the diff dc64a92e4. Own count: `kb/task/TK-1125/early-sign-critic/` (scripts, outputs, the patch that writes every sign's moment, prices, moved stops and post-only fills lot by lot; the dumps: srv `/data/tk1125/early-sign-critic/*.tsv.gz`).

**Verdict: FIX (7 texts). The page's no is right for what it priced: a part sold at the market at a sign makes fewer $ in 54 of 54 rows. It is not right for the sign's use: as a post-only limit at the best price so far, set once the price was +2 % ours, it adds +143 $ and +37 $ beside the limit part. That is the limit's work more than the sign's: a plain second limit at half the stick does as much.**

**Best working variant: the limit part (long half at 1.5 R, short two thirds at 2.5 %) and the rest offered post-only at the best price so far when the histogram on 100 ms bars turns, only after +2 % ours: 2 443 / 50 and 998 / 38 against 2 300 / 50 and 962 / 40; in the set 3 421 / 46 and 1 314 / 30 against 3 360 / 46 and 1 300 / 30** ($ / largest fall, 500 $ a grid, February - July and October - December; model prices on stored lots). Why: it sells the second touch of the high, on lots that then come back; it costs nothing when the high is not touched again, and there is no walk through a thin book. Caveat: on October - December the gain is inside the noise, +37 [-26 .. +122], and -14 without its three best coins. Next: the same rest at a fixed second limit, half of the stick's largest 1 s move, which needs no sign: 2 437 / 50 and 973 / 39; in the set 3 453 / 46 and 1 311 / 31.

Gate: a third at the sign gives +314 / -378 and +102 / -223 (stopped / colour lots) against the page's +315 / -370 and +105 / -219 for the turn on 100 ms; bases 2 141 / 68, 954 / 52, 2 300 / 50, 962 / 40; the set 3 238 / 56, 1 295 / 35, 3 360 / 46, 1 300 / 30.

Scope vs owner words: «попробуй потестить разные места» and «лучше макди покрути» are read by the page as signs, not as uses; the uses are section 1. «напоминаю что мы ищем взлом а не опровержение предыдущей версии»: the working use stands first. «поверхностные выводы ложно положительные ложноотрицательные не нужны»: both lines below.
Speed first: stored lots; two builds of the reader on Sofia (13 and 4 min), two dumps of 3 min and one read of the set's lots of 6 min on srv at 2 threads; scripts 5 - 60 s, one (g3, 6 372 rows a range) 4 and 10 min on one thread each, over the minute asked. No engine run, no lock, no closed day.
Drop basis: 6 conditions, 3 checked as detectors (the sign, its arm, the place of the price, all against the same age), 0 only label, 3 reject (the fine step, the 500 $ deposit, the 1 s life of the set).
False positive: the row «limit part + post-only»: ten best trades 3 and 6 %, best month 25 and 57 %, last quarter 27 and 23 %. Its gain: +143 [+30 .. +271], +85 without three coins; +37 [-26 .. +122], -14 without three coins. Picked on February - July alone, the best of 110 such rows is another one (zero, 50 ms) and gives -8 on October - December; picked on October - December it is this one and gives +143. 1 062 rows a base and side were read.
False negative: the page's no, taken as «signs are of no use», drops the post-only use (above) and a smaller lead, the lot cut whole when it is found more than 1 % behind (section 3). Short alone in the set the post-only use takes the fall from 37 to 21 on October - December.

## A. The nine texts of the exit split, @ dc64a92e4

1 the page's walk is the ceiling, the usual ruler the floor, the arrival between: done (`exit-split.md:54`, `:123`). 2 the usual ruler beside the print column: done, on top (`:56`). 3 the -30.8 $ short: done; the page keeps no lots, so it is not named, and on the project's books no short of these rows loses more than 20 $ (`:132`). 4 fill + 8 ms and the numbers at + 16: done (`:9`, `:24`). 5 open lots only, +2.6 and +2.7 %: done, and `split.rs` counts them so (`:81`). 6 41 of 91 short rows and the chance of a row: done (`:76`). 7 the mix over the half with bands: done (`:78`). 8 the ratio's cost: done (`:62`, `:78`). 9 the 8 ms sentence: done (`:119`).

All nine stand. One number they took from me is wrong: the mix's October - December fall is 40, not 38 (section 5, text 7).

## 1. Is it the sign or its use

Live list, 12 signs (the page's time-bar and 80-print signs) x arms 0 / 0.5 / 1 / 1.5 / 2 % ours, 59 rows a use, one 500 $ deposit a grid. «Both» = more $ than the base on both ranges.

| use | on no part: rows above, both | best row, $ gain | on the limit part: both | best row, $ gain |
|---|---|---|---|---|
| a third or a half at the market, any arm | 0 of 118 | -30, -59 | 0 of 118 | -18, -68 |
| all sold, price above +1 or +1.5 % | 0 of 118 | -251, -109 | 0 of 118 | +14, -72 |
| all sold while behind by less than 1 % | 2 of 59 | +3, +21 | 1 of 59 | +7, +3 |
| all sold when behind by more than 1 % | 5 of 59 | +41, +50 | 5 of 59 | +20, +32 |
| stop to the fees, the entry, a quarter, a half | 0 of 236 | -79, -24 | 0 of 236 | -46, -15 |
| post-only at the quote, a half or all | 0 of 118 | +234, -66 | 0 of 118 | +27, -16 |
| **post-only at the best price so far, a half or all** | 35 of 118 | +271, +62 | 28 of 118 | **+143, +37** |

- **The page's next step has no room at the market:** the sign heard only after +1.5 or +2 % still loses on both bases.
- **A tighter stop loses everywhere:** at the entry -138 and -52 $ on the limit part at its best sign, at half the distance -46 and -15, the least bad.
- **The room before any deposit:** the post-only use saves +170 $ on dying lots and gives away 33 on colour lots, a grid; +55 and -28 on October - December. A third at the market: +315 / -370 and +105 / -219.
- Long gains on February - July only: +86 [+24 .. +158], then -9 [-34 .. +17]. Short gains on both: +51 [-28 .. +132] and +35 [-18 .. +116], the fall 49 to 38 on October - December.

**Is that the sign?** The same post-only sale of the rest, set by other things:

| the rest sold post-only | gain on the limit part, February - July | October - December |
|---|---|---|
| best so far, at the turn on 100 ms after +2 % | +143 | +37 |
| best so far, at the turn on 50 / 25 ms after +2 % | +150 / +150 | +33 / +28 |
| best so far, 0.5 / 1 / 2 / 4 s after the fill, after +2 % | +94 / +95 / +128 / +90 | +10 / -2 / -11 / -20 |
| fixed limit: half the stick / 2 R / 3 % | +137 / +141 / +90 | +11 / -4 / -15 |

The sign less the half-stick limit: +6 [-108 .. +123] and +25 [-30 .. +95]: not told apart. Less a plain 2 s: +16 [-50 .. +82] and +48 [+18 .. +82]. The turn may carry something on October - December; it is not shown on February - July.

## 2. What a sign knows

Each lot at its sign against other lots of the same age, and of the same age and price, with no sign (`g2`).

- **A sign finds the lots that are still alive.** At the turn on 100 ms 20 and 19 % of the lots die later, against 47 and 45 % of all. At the same age and price with no sign: 18 and 19 %.
- **A sale at the sign against a sale of the same age and price:** +3 bps [-16 .. +22] and +3 [-24 .. +25]. In 47 rows (sign x arm) 0 are told apart from zero on either range, up or down.
- So what a sign adds over at once is that it comes later and to fewer lots: on dying lots it saves less (+315 against +753 $), on colour lots it loses less (-370 against -1 239), and a plain age does the same.

## 3. The lot more than 1 % behind

When the histogram on 80-print bars turns and the last print is more than 1 % against us, 80 and 85 % of such lots die. All sold there: +33 [-77 .. +158] and +37 [-13 .. +91]; at 1.5 % behind +23 [-40 .. +107] and +43 [+8 .. +86]. The same cut at plain ages from 16 ms to 2 s: -51 .. +11 and -15 .. +15. With the limit part and the post-only rest together: 2 440 / 49 and 1 024 / 36, the ratio of the mean plus to the mean minus back from 1.29 and 1.19 to 1.37 and 1.27. A plain stop at -1 % was not read beside it: it may be the whole effect.

## 4. The price and the reading rule

- **The price is fair.** The order at the sign + 4 ms, not before fill + 8 ms, never better than our side's last print; the median time-bar sign comes 0.3 - 2.5 s after the fill, so the 8 ms touch only the print bars and the give-back.
- **It does not make the no.** A sale at the turn on 100 ms loses 18 and 61 bps to holding; the walk past the print is 14 of them. Without it: -4 and -47.
- **The reading rule chose badly, and it was my line** («the bar to pass is the limit's one in five», the exit-split record). It asks only the dying lots. At once passes it with 100 %. The colour lots see the signs too, 80 - 100 %, not 89 - 100 %.
- **The fall is not only size.** Sized to no part's fall, a third at the zero on 50 ms bars makes 2 235 and 1 148, at once 1 994 and 886, no part 2 141 and 954. The limit part makes 3 151 and 1 257, far above.
- Long and short apart: 0 of 108 rows beat no part on both ranges in $; long beats it in 12 of 54 on February - July, none on October - December.

## 5. The limit part and the set

- **962 / 40 is right, 962 / 38 was mine.** Same $, same lots. 38.02 counts a part's $ when the whole lot closes, 40.08 at the part's own ms. On February - July both ways give 49.68. All October - December rows with a part move by 1 - 2 $.
- **My set lacks 37 coins without minute bars**, on both pages: about 100 - 130 $ low on February - July in every row, the order of the rows the same. The engine's own (H-616): half at 2.5 % 3 407 / 48 and 1 284 / 29, the mix 3 458 / 47 and 1 300 / 30.
- **The new use in the set:** the sign +61 [-38 .. +174] and +14 [-28 .. +66]; the half-stick limit +93 [+21 .. +173] and +11 [-20 .. +44]. Short alone: 1 100 / 36 to 1 120 / 36 and 556 / 37 to 591 / 21 by the sign, 1 148 / 36 and 567 / 37 by the fixed limit.

## Development

What works: a limit above the price, and a second one above the first. What does not carry it is the moment of the sign.
1. **Two limits, no sign:** the first part as now, the rest at half of the stick's largest 1 s move. Price it in the page's own reader and in the set with the 37 coins, one row, long and short apart. It is an existing order kind.
2. **The turn as the second limit's level, not its moment:** the half-stick limit from the fill, moved to the best price so far when the histogram turns after +2 %. The two were read apart, never together.
3. **The cut at more than 1 % behind** against a plain stop at -1 % and at -1.5 %: the control first; if the sign adds nothing the stop is the row.
4. **A rule for the next sign, before any $:** at the sign more lots must die later than at the same age and price without it. 47 rows here fail it in one 30 s script.

Not counted: the queue before a post-only order (the page's rule: a taker's print a whole step past it, no more than the printed $); the signs read again after a part is sold; the walked book of my rows (the page's mean walk per sign is charged); the engine's run of any row here.

## FIX

1. `early-sign.md:34` → «No for a first part sold at the market: ...», and after it: «As a post-only limit at the best price so far, after +2 % ours, the turn on 100 ms adds to the limit part: 2 443 / 50 and 998 / 38 (critic, stored lots); a plain second limit at half the stick does as much, 2 437 / 50 and 973 / 39.»
2. `early-sign.md:36` → «89 - 100 %» to «80 - 100 %»; add the reason: «a sign finds lots still alive: 20 and 19 % of them die later, 18 and 19 % at the same age and price without a sign».
3. `early-sign.md:23` (the reading rule) → add below it: «The rule asks only the dying lots; the sale at once passes it too. Against the same age and price no sign is told apart from zero (47 rows, critic).»
4. `early-sign.md:65` → «that is the size taken off, not the sign» to «mostly the size taken off: at no part's fall a third at the zero on 50 ms bars makes 2 235 and 1 148, at once 1 994 and 886, no part 2 141 and 954, the limit part 3 151 and 1 257».
5. `early-sign.md:107` → the next step is counted: at the market with the arm at +1.5 or +2 % no row beats no part or the limit part on both ranges. New next step: two limits, the rest at half the stick. «Not read by a critic» → this record.
6. `early-sign.md:104` → add: «37 coins without minute bars are missing: every February - July number of the set is about 100 - 130 $ low; the engine's: 3 458 / 47 and 1 300 / 30 for the limit part (H-616)».
7. `exit-split.md:7` and `:62` → 962 / 38 to 962 / 40 (a part's $ at its own ms); say at the table that every October - December fall of a row with a part is 1 - 2 $ higher so (a third 42, a half 42, two thirds 42), my count.

**FIX, 7 texts.**
