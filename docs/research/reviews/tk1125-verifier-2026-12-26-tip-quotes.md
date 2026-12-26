# TK-1125, verifier: H-586, best quotes by the ms at the tip of a stick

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
