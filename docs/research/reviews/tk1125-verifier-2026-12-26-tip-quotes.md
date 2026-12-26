# TK-1125, verifier: H-586, best quotes by the ms at the tip of a stick

# Third reading: f89221bb69e3a6b6edd54766f6e58dec204b6188 (the six mends only)

**LAND. All six mends are in and the figures are right; the conclusions do not change.** GC and Quality are a success on this SHA. No conflict with master. No day after 18 Dec read.

| mend | done | checked by |
|---|---|---|
| 1. `speed.rs`: the stored fill | yes | all 12 497 rows of the new `speed-lots.tsv` equal mine: five marks, stop within 1 s (before: 32 other), 6 459 held sends |
| 2. fine step first | yes | 0.98, 226 / 146 lots, 28 / 29 of 100; «not shown, which is not no effect» is said |
| 3. item 3b, five points | yes | 353 lost fills, +375 $, 139 stopped; a fill in the held order's arrival ms now counts as lost, as in my count |
| 4. nine days | yes | the 17 of 31 R is out of the headline; 14 coin-days, the one clock and the earlier reading by H-587 are named |
| 5. lateness | yes | 18 of 100 at 5 ms and later, 4 at 8, the middle class 26 |
| 6. `tip-quotes.md` | yes | path 2 is marked done; the cut quotes are said to be gone |

Months (1.22 / 1.27 / 1.16), clocks, borders, the row without the two best coin-days, different sends (787 / 270 and 467 / 130) and won / lost lots were recounted from the rows: all as on the page.

**The band 0.73 .. 1.47 against my 0.71 .. 1.45: the draws alone.** The rows are the same (257 of 905 and 169 of 583 lots, 164 coin-days). The page's seed gives 0.729 .. 1.467 in my code too.

| fine step, ratio 0.98 | low end | high end |
|---|---|---|
| 200 seeds, 1 000 draws (mine) | 0.69 .. 0.74 | 1.42 .. 1.57 |
| 200 seeds, 2 000 draws (the page) | 0.70 .. 0.73 | 1.43 .. 1.53 |
| 200 000 draws | 0.71 | 1.47 |

So the second decimal of these ends says nothing.

- Left over, one number, not a reason to return: `tip-quotes.md` line 133 still has «1.24» for H-587; it is 1.22 now (fine step 0.98).
- Order of landing: this branch before `t3/tk1125-split-entry`, which holds the unmended pages; the two merge without a conflict.
- Scope vs owner words: «проверь еще с ебаным шагом цены монеты» - the fine step now leads the result; «поверхностные выводы ложно положительные ложноотрицательные не нужны» - the pooled 1.22 is named the coarse step's, and «not shown» is kept apart from «no effect».
- Speed first: no engine turn; rows 14 s, bands 28 s, run side by side. `tip-quotes-verify/band_v.rs`, `band.txt`.

# Second reading: ff01b4d38c9a06682c357f1ce959eadd73c8efc5 (H-586 mended, H-587, 2 - 10 November, lateness)

Pages `kb/task/TK-1125/return-speed.md`, `tip-quotes-nine.md`, `tip-quotes.md`, `feed-lateness.md`. GC and Quality are a success on this SHA. No day after 18 Dec read; 24 Dec not opened.

**RETURN: one line of code and texts. All conclusions stand: the bar of H-587 is not met, skipping gives up money, the mark tells that the price goes on (1.96). No rerun of the nine days is needed.**
1. **The fill of `speed.rs` is not the engine's in 937 of 5 003 filled lots.** `live::fill_and_dead` takes a print of the arrival's own ms (send + 4); in the engine that ms is before the order. The stored `t_gone_ms` is the right fill.
2. **For what live trades, the fine step, the mark shows nothing (0.98 [0.71 .. 1.45], chance 50 of 100).** The 1.2 of the headline is made by the coarse step, mostly its shorts (1.68). The headline must say it.
3. **Item 3b has nothing of the future, but a robot cannot do all of it, and it has no control.** 333 of 1 615 held sends leave in silence, 49 would be refused, and half wait just 4 ms, which is simply a slower robot.

- Scope vs owner words: «не входили с лимитками там, где палка ещё летит» - answered for the skip: it costs money on both steps; the wait is only counted, not replayed. «проверь еще с ебаным шагом цены монеты» - the split is in the table, but the first sentence hides it (point 2). «поверхностные выводы ложно положительные ложноотрицательные не нужны» - the pooled 1.24 would be a false positive for live.
- Speed first: no engine turn; H-587 by own reader 13 s for 1 297 coin-days, the nine days from the raw minutes about a minute, 4 threads; the last pass with live's lots 1 min 37 s.

## How
Own Rust: `kb/task/TK-1125/tip-quotes-verify/rs_v.rs` (`rs.txt`) reads the tick store, the stored orders and the runs' `blow-orders.tsv`; `nine_v.rs` (`nine.txt`) reads the raw Tardis minutes themselves, not the cut. Bands: 1 000 draws of whole coin-days. All numbers are measured unless labelled.

## Item 1. «To mend» 1 - 6
1 done · 2 done · 3 done · 4 done · 5 done · 6 done.

## Item 2. H-587
**Frozen before the outcome: yes.** b488e199b was on GitHub at 02:06:57 UTC, 204f16792 is 02:12:32, the reading was written at 02:13:35. After the freeze `speed.rs` changed only in two type names.

**Rows: 12 497 orders, all five marks equal, all 6 459 held sends equal to the ms and the price.** The stop within 1 s differs in 32 rows, by the fill of point 1.

| test days, under 0.244 against the rest | page | mine, the engine's fill |
|---|---|---|
| all: lots, stopped of 100 | 775 / 454, 35 / 28 | 775 / 454, 34 / 28 |
| ratio | 1.24 [1.04 .. 1.51] | 1.22 [1.03 .. 1.47] |
| money, R | +235 / +172 | +235 [+134 .. +344] / +172 [+101 .. +252] |
| fine step | 0.99 [0.73 .. 1.49] | 0.98 [0.71 .. 1.45] |
| coarse step | 1.35 [1.12 .. 1.69] | 1.32 [1.07 .. 1.65] |
| border 0.01 | 1.16 | 1.14 [0.97 .. 1.36] |

**«Skipping loses money» is sound.** Without the five best coin-days of 443 the left-out lots still make +176 R. On the fine step they make +87 R [+30 .. +147], without the best five +40. A left-out lot earns 0.30 R against 0.38 for a kept one (fine 0.38 against 0.49), so the skip could pay only if the deposit had no room for both.

**What the pooling hides:**

| stratum | ratio | left-out money, R |
|---|---|---|
| fine long / fine short | 0.86 [0.47 .. 1.98] / 1.05 [0.75 .. 1.67] | +61 / +26 [-12 .. +66] |
| coarse long / coarse short | 1.11 [0.86 .. 1.44] / **1.68 [1.23 .. 2.48]** | +101 / +48 [-4 .. +102] |

- On the fine step a stopped lot has the lower mark with chance 50 of 100, on the coarse one 55. At 6 and 8 ms older the fine step turns round (0.81, 0.86).
- The band of the fine step reaches 1.45, so «not shown» is right and «no effect» is not. The five days had 3.20 there.
- Coarse shorts are the one cell where the left-out money is not clearly above zero: seen after the reading, one of many.

## Item 3. 2 - 10 November
**Frozen before outcomes: yes.** 61e2419f1 is 02:29:14 UTC, the rows were written at 02:29:40; the second reading was in the code on GitHub at 02:14:22. One line is missing on the page: H-587 had read live's orders of these same days, by prints, 15 minutes before that freeze. The quotes and the moments of all sticks were not read then.

**The reader of the raw minutes is right.** From the raw messages by own code: 2 014 sticks, 3 752 files, 0 missing, 0 without a message, 0 lines of another minute than the file's name, 0 arrivals going back, 0 quotes repeated or out of order where the minutes join. **All 2 619 rows equal: `both` by the exchange's clock and by the arrival, fill, flight.**

| Tokyo's clock | page | mine |
|---|---|---|
| a quarter beyond ours in 1 s | 31.1 (845) / 15.9 (1 100), 1.96 [1.64 .. 2.34] | the same, 1.96 [1.63 .. 2.30] |
| refused orders out | 2.16 | 2.16 [1.75 .. 2.70] |
| fine / coarse step | 1.81 / 2.09 | 1.81 [1.42 .. 2.31] / 2.09 [1.61 .. 2.73] |
| live's moments that would fill, in flight | 32.3 (133) / 46.2 (143), 0.70 [0.52 .. 0.96] | the same, 0.70 [0.53 .. 0.96] |
| the same, refused out | - | 0.69 [0.47 .. 0.98] |

- **The turned sign hangs on one clock and one kind of moment.** By the exchange's clock 0.95 [0.65 .. 1.44], 4 ms older 0.96, at third-of-way moments 1.14 [0.99 .. 1.32]. «It does not say our fill is bad» holds everywhere; «the low mark flies less» does not.
- **«+17 R of +31 R» rests on few coin-days.** By own blow start and the engine's fill: 25 lots a grid left out, +16 R [+3 .. +29], 14 coin-days, without the best five +1. On the fine step it is 3 lots and +1 R of +5. It is no part of a headline.
- Beside: at live's moments the low mark also names the refused orders (16.0 against 4.5 of 100) and those that fill at all (53.8 against 27.2).

## Item 4. Waiting instead of skipping (the next branch stands on it)
**Nothing of the future is inside.** At each ms the rule reads prints up to that ms and up to 4 ms before it; `t0`, the extreme and the give-up are known then. The page's counts come out of my code: 994.8 / 620.0 / 0, 0.51 and 2.8 %, 4 and 106 ms.

| a grid | the page's rule | with refusals and the wave's close | the same, sent only in a ms that has a print |
|---|---|---|---|
| sent at the same extreme | 995 | 977 | 919 |
| at a further one | 620 | 636 | 677 |
| never | 0 | 2 | 19 |
| refusals on the way | 49 counted as sent | 54 | 50 |
| sent in silence | 333 | 330 | 0 |
| wait, half / 75 / 90 of 100, ms | 4 / 5 / 106 | 4 / 6 / 115 | 4 / 30 / 441 |
| lost fills (engine's fill), $ | 353, +375 (page 368, +384) | 353, +375 | 399, +559 |

What the replay has to fix beforehand:
1. **Refusal.** The held order also flies 4 ms. In 49 cases (22 of them on the fine step) the price is beyond it at the arrival: post-only refuses it, the robot learns it 4 ms later and goes on. The engine does this already (`bx=2`).
2. **Silence.** 333 sends leave because nothing was printed. A robot cannot tell silence from a late line: 37 of 100 of our sends' prints come later than 4 ms. Either send at a print only (the engine's `bn` works so) or pay the lateness. On the fine step it is 12 of 406, so there it changes little.
3. **A control.** Half of the held sends wait 4 ms: that is a robot at 8 ms, and the stored delay curve has 200 % at 4 ms and 115 % at 8 (`delay-curve.md`). Beside the wait the replay needs the same low sends held a plain 4 ms without the mark, or the wait will be blamed or praised for the delay.
4. **The life.** The engine ends an order by the wave's close, not 60 s after the last extreme. It hardly matters: 2 sends.
5. **The fill** by the engine's rule, not `fill_and_dead`.

**What the counts already say:** the fills that waiting loses are the worse ones: 353 lots, 39 of 100 stopped, +1.1 $ a lot. The 422 left-out lots that fill later as live make +801 $, 30 of 100 stopped, +1.9 $ a lot. On the fine step: 135 lost, +208 $, and 91 kept, +225 $. The money of the further extremes decides, and it is not counted. Of those 620, 195 are sends whose stored order never filled.

## Item 5. Lateness of the nine days
**Right: 297 sends, 3.6 / 4.5 / 6.4 ms, 37 of 100 over 4 ms, all classes equal** (crowd by the store's prints).
- **The engine's border is missing.** The same page says 4.0 and 4.99 are the same to the engine: at 5 ms and later there are **18 of 100** (three days: 17), at 8 and later 4. The 100 - 999 class has 26.
- Over 4 ms the nine days are slower than the three (37 against about 25), at 5 ms the same: «the same shape» needs both numbers.
- The late sends lie in 109 different seconds, so it is no single burst.

## To mend
1. `speed.rs`: the fill = the stored `t_gone_ms`; the table again (14 s); 1.22, 34 / 28, lost fills 353 / +375 $ / 139 stopped.
2. `return-speed.md`, first lines: the fine step apart, «not shown there», the 1.2 is the coarse step's.
3. Item 3b: the five points above, as the definition for the replay.
4. `tip-quotes-nine.md`: the turned sign only by Tokyo's clock; «+17 of +31» out of the headline or with its 14 coin-days; the line about H-587's earlier reading of these days.
5. `feed-lateness.md`: 18 of 100 at 5 ms and later; «not verified» can go from both sections.
6. `tip-quotes.md`: development path 2 is done (H-587); the cut quotes are already gone from srv, only the raw minutes of the nine days are kept.

## Development paths
1. The wait on the fine step alone, by the engine, with the plain 4 ms beside it.
2. The mark as a place, not a yes or no: it says how far the price goes (1.96) and whether the order fills at all (53.8 against 27.2). A deeper limit at a low mark is the page's own path and fits both. Not counted.

---

# First reading: 77c5d38d8

Branch `t3/tk1125-tip-quotes` @ 77c5d38d807e3131afcc3ef33db63194cf83f1fd, page `kb/task/TK-1125/tip-quotes.md`. 26.12.2026. GC and Quality are a success on this SHA. Only 1 Oct, 1 Nov, 1 Dec, 8 Dec, 9 Dec 2026; 24 Dec not opened.

**RETURN, texts only. Every row and number of the result table is right, and no error was found that would stop the follow-up. Two sentences over the numbers are wrong.**
1. **«The named mark does not tell a flying stick» is a false negative made by the definition of flight.** With the frozen border the price goes a quarter of the way beyond our price within 5 s of the send in 39.0 of 100 below the border and 25.1 above it: 1.55 [1.20 .. 1.93]; 9 Dec 2.22 [1.25 .. 4.71]. What the mark does not do is part the bad fills from the good ones: 0.71 [0.47 .. 0.94]. The money conclusion (do not skip by it) stands.
2. **Section 5 leaves out the money.** The 129 lots skipped by quotes 4 ms older hold 37 stops, and they still earn +47.5 R of the +146.3 R of all 253 lots (four grids). The skip cuts stops within 1 s and costs a quarter to a third of the gain.

- Scope vs owner words: «убрать фиксированные 5% и сделать так, чтобы палки брались либо целиком, либо не брались» - the page answers for one mark and one border, blind; the «no» as worded is wider than what was measured. «проверь еще с ебаным шагом цены монеты» - done by the page and again here, both steps give the same. «поверхностные выводы ложно положительные ложноотрицательные не нужны» - point 1 is such a false negative.
- Speed first: no engine turn; own reader 7 - 10 s on 3 threads, the crowd recount 51 s and 22 s, at most 3 downloads at once.
- My definitions in item 2 were chosen after the page's reading. The border and the clock are the page's own, and 9 Dec agrees; still they are a reading, not a pre-registered result.

## How
Own Rust, plain `rustc`: `kb/task/TK-1125/tip-quotes-verify/tq_v.rs` (output `tq.txt`) and `crowd_v.rs` (`crowd.txt`). Bands: draws of whole coin-days. All numbers are measured unless labelled.

## Item 1. The mark, its border, the rows
- **Committed before outcomes: yes.** a8750b418 05:02 holds the blind marks, the rule 0.244, the prediction and the bar; 1a0fd64ab 05:10 is the first flight table, «9 Dec not read»; 1731fb9a1 05:18 is after the reading; 77c5d38d8 05:24 is the page.
- **9 Dec «read once» holds for the frozen rule only.** Its `check` was run three times, with columns added beside; the rule's numbers did not change.
- **Rows: all 1 429 equal to mine** (moment, `both`, fill, flight; 0 differences). The gate table is equal to within 1 of 100.
- **The cut of the quotes is right:** for the 99 sends whose raw minute holds the whole blow, the mark from Tardis' raw messages by `E` equals the mark from the `.q` file 99 of 99, at 0 and at 4 ms older.

| would fill, third of the way | page | mine |
|---|---|---|
| four days, low / rest | 43.5 (177), 0.90 [0.70 .. 1.11] | 43.5 (177) vs 48.2 (247), 0.90 [0.70 .. 1.09] |
| 9 Dec | 50.0 (26), 0.78 [0.52 .. 1.17] | 50.0 (26) vs 64.1 (39), 0.78 [0.52 .. 1.18] |
| all moments, four days / 9 Dec | 1.07 / 1.11 | 1.08 / 1.11 |
| fine / coarse step | 0.90 / 0.91 | 0.90 / 0.91 |

## Item 2. Is the «no» sound?
**Definition of flight: here the effect is hidden.** «All moments» of the page counts our limit hit at any time inside 60 s, and flight only after that fill. Asked straight, «does the price go a quarter of the way beyond our price after the send», the frozen border gives:

| all moments, clock 0 | low | rest | low / rest | 9 Dec |
|---|---|---|---|---|
| third of the way, within 1 s | 33.8 | 15.9 | **2.13 [1.64 .. 2.83]** | 3.69 [1.91 .. 8.69] |
| within 5 s | 39.0 | 25.1 | **1.55 [1.20 .. 1.93]** | 2.22 [1.25 .. 4.71] |
| within 60 s | 55.5 | 47.0 | 1.18 [1.04 .. 1.35] | 1.52 [1.18 .. 2.05] |
| live's moments, within 5 s | | | 2.29 [1.50 .. 3.27] | 5.40 [2.30 .. 16.67] |

- Within 5 s the fine step gives 1.56 [1.13 .. 2.13], the coarse one 1.53 [1.03 .. 2.30].
- **What the mark tells is whether the price comes back to our price at all** (beyond it in 5 s: 75.6 vs 46.0) **and whether the exchange refuses the order** (last print already beyond it at the arrival: 18.5 vs 6.3, 2.93 [1.93 .. 4.45]).
- With the robot that reads the whole ms of the bounce it holds within 1 s: 2.29 [1.55 .. 3.27]; 9 Dec 2.02 [0.00 .. 4.14], too few.
- Prints alone do as well: 4 ms older, within 5 s, quotes 2.09 [1.51 .. 2.91], prints 2.11 [1.56 .. 2.87].

**«Would fill»: it holds orders that a post-only exchange refuses.** 95 of 424 third-of-way fills (57 of them flying, 60 of 100 against 42 for the others) and 22 of 122 of live's. Without them low / rest is 0.71 [0.47 .. 0.94], 9 Dec 0.59 [0.24 .. 1.29], live's 1.03 [0.52 .. 1.90]. So for filled limits the «no» gets firmer.

**Clock: hides nothing for filled limits.** Quotes 0 / 1 / 2 / 4 / 8 ms older give 0.90 / 1.01 / 1.07 / 0.94 / 0.80. The Tardis days stamp quotes by `E`, our recording by `T`, 0.2 ms apart: at clock 0 this puts 10 of 99 sends on the other side of 0.244, at 4 ms older 1 of 99. `E` is the later stamp, so it looks at an older book, never at the future. One line on the page is enough. Silences and shards: the rows reproduce, no error found.

**Power: 1.30 is too low.** On the log scale the spread is 0.118, so 80 % power starts near 1.4, and 1.30 has about 60 % (model). «1.4 would very likely have been seen» is about 80 %. The upper end of the band, 1.11, says it better and needs no model.

## Item 3. Section 5, the clock 4 ms older (the follow-up stands on it)
- **The numbers are right:** quotes 129 lots / 37 stopped vs 112 / 0, prints 125 / 29 vs 116 / 8.
- **Nothing of the future is inside:** quotes end at `ts - 4`; `t0` and the return are known at the send.
- **8 lots (2 sends) are dropped by a wrong match:** the stick of `marks25.tsv` found for them is not the order's own blow (e.g. PUMPBTCUSDT 1790823117316, a stopped one). With the order's own `t_blow_ms`: **quotes 137 / 41 vs 112 / 0, prints 133 / 33 vs 116 / 8.** The finding holds, a little stronger. The follow-up should take the own blow start.
- **Four grids repeat the same sends:** 253 lots are 64 different sends. By own blow quotes leave out 35 sends with 11 stopped and keep 28 with none; prints 34 / 9 and 29 / 2.
- **Money, four grids:** the page's 129 / 112 lots by quotes make +47.5 and +102.9, the 125 / 116 by prints +66.0 and +93.6, the 8 dropped ones -9.3. By own blow: quotes +38.2 and +102.9, prints +56.7 and +93.6. At 6 - 20 ms older the left-out lots earn +111 .. +133 R and the kept ones +8 .. +30.
- **Zero stops among the kept is a point, not a plateau.** Stopped sends left out / kept, quotes 2, 3, 4, 6, 8, 12 ms older: 9/2, 7/4, 10/1, 8/3, 9/2, 9/2. Border 0.01, 0.1, 0.366, 0.5: 6/5, 7/4, 10/1, 10/1. Three stopped sends sit at 0.21 - 0.23, just under 0.244. The direction holds everywhere (the one kept at 4 ms is the wrongly matched send).
- **The one border where the skip pays is the lowest:** under 0.01 (the middle of the quotes has not come back at all) 64 lots, 24 stopped, -13.1 R; 16 different sends. Under 0.1 it is +28.2 R already. Seen after the reading, one cell of many: a question for the follow-up, not a rule.
- **Prints reach the same at 6 - 8 ms older:** 9/1 and 8/1.
- **It is not only the age of the extreme.** Last print at our price 4 ms old or less: 48 sends / 9 stopped, older 16 / 2; first print at our price: 47 / 8 and 17 / 3. A flying one is younger with chance 54 - 57 of 100, against 71 [50 .. 87] for the mark. It is the speed of the return inside the burst.
- **Outside the order list it is not decided:** live's moments, refused ones out, within 1 s: 16.7 vs 7.0, 2.39 [0.74 .. 8.96]; 9 Dec the other way (0.39).

## Item 4. The section by the crowd, `feed-lateness.md` on master
**Right: all rows equal my count** (crowd by the tick store, lateness by Tardis' raw messages instead of the csv).

| prints in the 24 ms | n | half / 75 / 90 | 5 ms and later | 8 |
|---|---|---|---|---|
| 10 - 99, our sends | 28 | 3.1 / 3.5 / 3.8 | 4 | 0 |
| 100 - 299 | 23 | 3.4 / 6.4 / 8.2 | 30 | 17 |
| 300 - 999 | 24 | 3.9 / 5.8 / 9.1 | 33 | 21 |
| 1 000 and more | 23 | 3.4 / 4.0 / 4.1 | 9 | 0 |
| 1 000 and more, the market | 155 | 3.2 / 3.7 / 4.3 | 5 | 0 |

- «None of the 178 crowded moments is 8 ms late»: right.
- **«Few seconds make them» is not right:** the late sends of the two middle classes lie in 5 and 8 different seconds, 7 and 8 sends.
- The unit is the store's joined print: at our sends one holds 2 - 4 raw trades at the middle. By raw trades 41 sends, not 23, have 1 000 and more; none of the 14 with 3 000 and more is 8 ms late either.
- The crowd is the coin's own, not the market's; the section should say so.

## To mend (texts, no new run)
1. Headline and thesis: the mark does not part the bad fills from the good ones; it does tell whether the price goes on through our price and whether the order is refused. Name the two questions apart.
2. Say that «would fill» holds 95 of 424 and 22 of 122 orders a post-only exchange refuses, with the ratio without them.
3. Power: about 1.4, or the band's upper end.
4. Section 5: R of the left-out lots, different sends, the own blow start, the neighbours of clock and border.
5. «9 Dec read once»: for the frozen rule.
6. `feed-lateness.md` on master: «few seconds», the unit, the coin's own crowd.

## Development paths
1. **The follow-up, prints only:** own blow start; border 0.244 and 4 ms named beforehand with their neighbours shown beside; the measure is R beside stops, counted by different sends and coin-days; refused orders apart. A second border named beforehand: the mark at 0 (under 0.01), where the left-out lots lose money here.
2. **Wait instead of skip:** the mark tells that the price is not done yet. A send held back until the return is no longer a part of the burst may keep the +47.5 R and lose the stops. Not counted.
3. The mark as a forecast of a refusal: what a refused send does next (send again, deeper, or not at all). Not counted.
