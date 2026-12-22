# TK-1125 critic: the order in flight, the class 4 – 5 % and PS-1489 (22.12.2026)

Object: PS-1489 (registered 22:22, its row not counted), PS-1486 – PS-1488, `line-late.md` @ 72a4cdf0a, `line-border.md` @ bf15cf3cd. Counts: stored cells of `/data/tk1125/line-flight/run` and `walk-cap.tsv`, my scripts in `/data/tk1125/critic-flight/` on srv. $ = four grids / 4, one deposit of 500 $, 1 Oct – 18 Dec 2026, real price = the capped walk.
**Not opened by me: cell 423 / 424 at 4 – 5 % and at 4 % and more.** MAIN stays unseen until the executor reads it.

**Verdict.** What was told about the cancel: **FIX, withdraw «+95 % instead of +50 %»** (§ 1). The class 4 – 5 %: **PASS as a direction, FIX in the reason and in the pair +132 / +62 %** (§ 2). PS-1489: **FIX, 5 edits** (§ 3, sent first, @ 667f0bc90). PS-1491: **FIX, 5 edits before the run** (§ 4).

Scope vs owner words: «а как ты это "либо" посчитаешь?» - the two gains are counted apart and together only with § 3; «и 4мс даже длинная задержка для колокации» - 4 ms kept, 5 and 8 ms beside it.
Speed first: stored fills and a replay of 10 160 orders under 17 rules in under a minute on two threads; no engine run, no lock.
Drop basis: 3 conditions, 3 checked as detectors, 0 only label (cancel one ms after the order, cancel at 5 – 24 ms, order in the book at the start of its ms).
False positive: the doubling by the cancel: +220 $ on L cut at 5 %, of which 129 $ are the cut; on the robot with the border at 5 % +63 $ [−242..362]; with the cancel 1 ms behind the order −53 $ [−253..142].
False negative: the class 4 – 5 % is no accident of one coin: without its two best coins +329 of 628 $, without its ten best avalanches +400 $, at 8 ms still +451 $ [107..802].

## 1. `bx=3`: the cancel is built in, not earned
The replay is a copy of the engine's `flight_fill` with an own delay for the cancel. Gate: the same set of filled orders in all five cells checked, the same millisecond and price in 99.3 – 99.9 %. My account gives L 204 → 425 and M 357 → 420 $ where the table has 251 → 474 and 377 → 451 (exits without a book are charged a flat 0.76 % here); the differences agree.

**a) 129 of the 220 $ are the cut «5 % at the send»** (see § 3). The comparison of two robots is M, source 5 %: +63 $ by my count, +74 by the table, band across zero.

**b) The rest lives in one millisecond.** On M 390 blows a grid change. In **320 of them the new extreme prints in the very millisecond of the bounce** on which the order was sent, in the other 71 within 1 – 4 ms. The engine then lets the cancel arrive in the same millisecond as the order and puts all prints of that millisecond before both. So the order is never in the book: no race at all.

| real price, $ | L, 5 % and more | less plain post-only | M (source 5 %) | less plain post-only |
|---|---|---|---|---|
| plain post-only | +204 [−2..438] | | +357 [−28..766] | |
| cancel as in the engine (4 ms) | +425 [195..687] | +220 [69..386] | +420 [160..699] | +63 [−242..362] |
| **the same, but at the earliest 1 ms after the order (tie against us)** | +285 [72..533] | **+81 [−55..224]** | +304 [−18..676] | **−53 [−253..142]** |
| cancel 5 ms | +294 | +90 [−50..234] | +358 | +1 |
| 6 ms | +257 | +53 [−47..166] | +367 | +9 |
| 8 ms | +268 | +64 [−45..184] | +404 | +46 [−92..203] |
| 10 ms | +276 | +71 [−36..190] | +429 | +72 [−45..198] |

- The truth is between the second and the third row: both messages leave within microseconds, the tape has whole milliseconds. One millisecond decides the whole effect, and no replay can see inside it.
- If the order is in the book from the start of its millisecond (the prints of it may fill us), plain post-only itself rises: L +254, M +745 $. The arrival millisecond moves more money than the rule.
- **What the cancel does (M):** 152 lots are bought again at a further extreme, 0.51 % better at the median: −197 → +306 $. **100 lots are never bought, and they had earned +438 $.** The blow did not simply go on in them: they turned. The two halves cancel out.
- By the wait from the arrival to the avoided fill: 1 – 4 ms 129 lots, over 100 ms 74 lots; no group carries the gain (−18 … +45 $).
- Class, months, coins (M): October −20, November +23, December +60 $; long +39, short +25; 19 coins up, 13 down (POWER +47, Q −69). The ten best avalanches +186, the ten worst −151.
- **It is the reading «whole ms» under another name.** Model price from the executor's table, L: `first` 360, `first` + cancel 569, `whole` 580, `whole` + cancel 551; M 578 / 586 / 847 / 727. On a robot that reads the whole millisecond the cancel costs 29 and 120 $. The two gains must not be added.

**Replacement for the owner's sentence:** "The robot's own cancel gives no proven gain: for the robot with the border at 5 % +90 % of the deposit [35..151] against +75 % [−2..156], and with a cancel one millisecond behind the order nothing. The +95 % against +50 % came mostly from the way we cut the trades. What helps is not to send in the millisecond in which the price still makes new extremes."

## 2. The class 4 – 5 %: other trades, not better ones (model price; the real price not opened)
| class 4 – 5 % in the line of 4 % | trades | $ | a trade | first 10 ms after the arrival |
|---|---|---|---|---|
| engine, 50 / 100 ms | 147 | +46 [−205..289] | +0.32 | 1 trade |
| engine, 4 / 4 | 196 | +356 [39..696] | +1.82 | 45 trades, +276 $ |
| **post-only, 4 / 4** | 389 | **+628 [171..1108]** | +1.62 | **199 trades, +555 $** |
| post-only, 5 / 4 | 385 | +501 [106..898] | +1.30 | 189, +379 $ |
| post-only, 8 / 4 | 349 | +451 [107..802] | +1.29 | 128, +260 $ |
| post-only, 50 / 100 | 292 | +186 [−72..426] | +0.64 | 28, +26 $ |

- **From the engine at 50 ms to post-only at 4 ms:** blows with the same fill 102, +4 → +37 $; the same blow with another fill 65, +36 → −59 $; **184 blows that 50 ms never filled: +776 $**; 55 that come down from the class above −110 $. The old trades have not become better. The later fills earn +73 $ on 190 trades: that part of the class is still nothing.
- So the 5 % border was not wrong at 50 ms, and at 4 ms the class stands or falls with the first 10 ms. They are also the ones the feed can miss (record on the delay, § 5).
- Ten best avalanches 228 of 628 $; two coins 300 (Q 169, AGT 131), without them +329; October 207, November 268, December 153: **not October.** The coordinator's own class (source 2.5 %) is October: 245 of 362 $.
- **The quiet minute.** Of 405 fills of the class in the source of 4 % only 124 are the same in the source of 2.5 % (+209 $). In 281 (+434 $) the blow had begun under 4 % and an earlier order held the minute: 149 were filled under 4 % (+285 $ here), 87 not at all (+199), 45 at 4 % and more (−50). The class of PS-1487 is the remainder of another robot, cut out of its trades.
- **«+132 % against +62 %» are two cuts of the 2.5 % robot, no robots themselves**; that robot, with every fill it takes, makes +640 $ [−71..1381] on 1 141 trades. The robots are stored: border 4 % +947 $ (+189 %) [346..1616] on 638 trades, border 5 % +546 $ (+109 %) [154..1005] on 413, model price. **The gain of the border +393 $ [−92..902], +350 of it in November, −26 in October**; its 2.8 SE is about 700 $. The size of what he was told holds, the proof does not.

## 3. PS-1489 — FIX, 5 edits before MAIN is read
The material, the list, the source of 4 % and «the worse of the three prices» are right. Two of the three conditions are the same number, the second gain is not tested at all, and the comparison at 5 % is made with a robot that does not exist.

**Why, in numbers**
- «The class 4 – 5 % above zero» and «MAIN less the same cell at 5 % and more» are one sum: on cell 421 (model price, known) 628 and 633 $, SE 236 and 235. The deposit takes away only 1.25 trades a grid.
- **The cancel's gain is not in the conditions.** MAIN could be good with the plain post-only order just as good.
- **The filter «5 % at the send» is no robot under `bx=2`.** An order sent at 4.5 % rests to the end, so its blow leaves the row for good; a robot with the border at 5 % would not have sent it and would have sent the next one. Under `bx=3` the same order is cancelled and comes back at 5 % and more. That is 47 of the 251 blows of the L row, +129 $ of its +220. The cell that is such a robot is stored: 401 / 403, source 5 %.
- What the row can see: 2.8 SE is about 700 $ for 4 % against the source of 5 %, 430 $ for the cancel (M). Two gains of 100 – 300 $ will not be seen apart, and the words must say so.

**Exact text**
1. «Both stand together» → "**«Both stand together»**: the band of MAIN is above zero; the gain of the border (MAIN less cell 403, `bx=3` on the source of 5 %) is above zero by its band; the gain of the cancel (MAIN less cell 421 at 4 % and more) is above zero by its band. The 2.8 SE of each difference is printed before the difference."
2. «Only one stands» → "**«The line earns, the gains are not seen apart»**: the band of MAIN is above zero, one or both differences cross zero; name which. If a difference is below zero by its band: «<border / cancel> costs»." «Not seen» stays.
3. The class: strike "the class 4 - 5 % has a $ a trade above zero by its band" from the word; print it beside: "class by the size at the send of the order that was filled; beside it how many blows were first sent under 5 % and filled at 5 % and more, trades and $."
4. Wherever a row at «5 % and more» stands beside MAIN: "for the border of 5 % the cells 401 – 404 (source 5 %) are the robot; the cells 421 – 424 cut at 5 % are only a part of the 4 % line and are never compared with each other across `bx`."
5. After «The worse of the three prices decides the word»: "The first book **strictly after** the exit. MAIN's $ is also given with the robot's cancel reaching the exchange 2, 4 and 6 ms later than in the engine and with the ties against us (the cancel works at the earliest 1 ms after the order has arrived; critic's replay, § 1 of his record, rows `c4x1`, `c6`, `c8`, `c10` of the set L in `/data/tk1125/critic-flight/O.pkl`, not opened for 4 %); if the word changes at 4 ms later, the sentence to the owner carries both."

The choice price (8 rows, two months against the third) stands. Add in the same line: "and the mean of the eight rows".

## 4. PS-1491 (no new extreme for N ms before the send) — FIX, 5 edits before the run
No new counts; the numbers are those of § 1 – § 2.

- **Can a robot do it? Yes.** It needs only prints already received and their stamps; no race, no message to take back. A new extreme after the send in the same millisecond leaves the order where it is, which is honest. The stamps are whole milliseconds, so N = 1 is a wait of 0 to 2 ms and N = 2 of 1 to 3: neighbours will look alike. One gap: what it does after a rejection is not written.
- **The three ties are two.** In the engine an order is live from the first print later than its arrival millisecond. «Before the order» and «only from the next millisecond on» are therefore the same reading. The send falls at an unknown place inside its millisecond, so the arrival does too: «all prints of that millisecond before us» and «all after us» are the two ends, nothing lies outside them. One millisecond more is a delay of 5 ms, already known: 947 → 845 $ (source 4 %, model).
- **The worse end is the honest headline, but not for a difference.** If N = 2 is worst under one tie and N = 0 under the other, «less N = 0» compares two exchanges. The worse end at N = 0 is known to be the engine's (source 5 %: 357 against 745 $), so there the headline does not change; what is new is the other end.
- **MAIN does not answer the question of the protocol.** The «why» asks whether the rule hangs on one millisecond; the word asks for money. As written «serves» is granted by +1 $ over N = 0, and «costs» needs a loss of 400 – 700 $ (2.8 SE of like differences) out of 947. The spread is a property of the same orders on the same tape: +388 $ [160..619] at N = 0 on the source of 5 %. **It is seen; make it MAIN.** Halving it alone is not enough: a rule that trades half as much halves it too.
- What to expect: 745 of the 947 $ at 4 ms are fills within 10 ms of the arrival. Patience aims at exactly these; a smaller spread with less money is the likely outcome and has to have its own word.

**Exact text**
1. MAIN and the words → "**MAIN: the spread between the two ties, source 4 %, N = 2 against N = 0, real price; beside it the trades a grid whose fill differs between the ties.** «The rule no longer hangs on the millisecond»: the spread at N = 2 is under half of the spread at N = 0, it is also a smaller share of the cell's worse sum, and the worse sum has its band above zero. «It still hangs on it»: the worse sum has its band above zero, one of the two conditions on the spread fails. «Not seen»: the band of the worse sum crosses zero. The money of patience, N = 2 less N = 0, is printed under each tie apart with its 2.8 SE; «patience earns» / «patience costs» only if its band is on one side of zero under both ties."
2. Ties → "Every cell is read two ways: all prints of the arrival millisecond stand before the order (engine), or all after it (they may fill it; whether it crosses is decided by the last print before that millisecond). The worse of the two sums is the cell's number; a difference between cells is always taken under one and the same tie. A third row, no tie: the arrival 1 ms later (5 ms)."
3. After «No own cancel in any cell» → "After a rejection the robot goes on from the latest extreme: it sends at the first print at which (a) and (b) hold for that extreme, not before it knows of the rejection (arrival + delay). An order at rest is not moved."
4. Choice of N → "For the spec: the smallest N from which on the spread stays under half of that of N = 0 and the worse sum has its band above zero; not the N with the highest sum. `whole` stands beside, it is no point of the row of N." The choice price (two months against the third, the mean of all N) stands for that rule.
5. Cells → "At an entry of 2 and 8 ms the exit stays at 4 ms. Gate: N = 0 under the engine's tie equals the stored cells 421 and 401 row for row."

## Development
- **One key instead of two rules: «no new extreme for N ms before the send», N = 0, 1, 2, 4, with the arrival at 4 ms.** `whole` is N = 0 – 1, the cancel of the engine is the same wish carried out too late. It can be done by a robot, needs no race, and shows whether patience or speed earns.
- The live test (100 smallest post-only orders, record on the delay § 5) should send the cancel at once in half of the orders: it is the only way to see how many milliseconds lie between the two at the exchange.
