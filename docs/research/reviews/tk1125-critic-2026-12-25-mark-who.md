# TK-1125 critic: who is thrown out by the mark (H-550), the page before it is registered, 25.12.2026

**Verdict: FIX, 11 texts. The question can be asked, better than the page thinks: by the exchange's own rule 20 891 big rows surely had no liquidation. But the page's step 0 would stop it for nothing (it finds 31 of 100 orders where 99 are there), its "+ 90 ms" cannot be read on our tape, and its zero for round prices says yes 7 - 10 times in 100 instead of 2.5.**

Read: `mark-who-draft.md` @ 1cf68d31e, `mark-study.md`, `mark-mechanics.md` M4, `mark-event-draft.md`, `mark-anatomy.md`, `mark-spot.md`, `docs/findings/event-data-fitness-2026-12-11.md` 1.1 - 1.4, PS-1564, `looks/src/markevent/fade/`.

Scope vs owner words: «поверхностные выводы ложно положителные ложноотрицательные не нужны» - each word below has a count that makes it yes and one that makes it no; «может быть посмотреть круглые уровни» - question 2 goes first.
Speed first: the vendor's list as one flat file in 9 s, marks 13 s, the tape of 3 685 coin-days 2 min 40 s (over the minute: two threads, low priority); everything after it from the dumped rows.
Drop basis: 5 conditions (LYNUSDT, row reset, no file of the hour, silent 60 s, no tape), 5 checked as detectors or counted: 4 207 big rows of 46 819 lie in hours without a file, 41 in a silence, 8 coin-days have no tape. The cut before a delisting was not made here.
False positive: question 2 says yes in 6.5 - 9.5 of 100 cases (each side) when nothing is there, right is 2.5; question 1's «others» would come from hidden orders (5 % of the L0 rows, 24 % at the cap) and from orders stamped early (10 of 100).
False negative: step 0 finds 31 of 100 by price within 5 ms and stops at 90; only 11 of 100 liquidations stand before + 90 ms, so a «no» there says little; the 10 % line in $ sits at the edge of the noise (+ 460 $ a row at a true zero).

**Not opened:** any $ or print after a stamp by group, any price after a stamp. The noise is taken from windows before the stamp. The one thing read after it is where the vendor's shown orders stand on our tape.

## 1. Step 0: the vendor's list

The rule was found on 11.12 (`event-data-fitness` 1.3) and the page does not use it. Since 14.04.2026 a window opens with an order; about 1 007 ms later (event time E) the **last** order of the window is shown, with its trade time T. One row a coin for **both** sides together.

| E - T, ms | rows | what it says |
|---|---|---|
| 900 - 1 100 | 2 400 436 (89 %) | exactly one order: **its $ are all the liquidations of that window** |
| under 900 | 228 797 (8.5 %) | two and more; the first stood at E - 1 007, those between are hidden |
| over 1 100 | 66 446 (2.5 %) | late, not known |

The least distance of two event times of a coin is 1 000 ms, none under it in 2.70 M rows. The first orders at E - 1 007 stand 50 - 250 ms after the second like the shown ones (56 of 100 at 90 - 250, 22 at 40 - 90; even would be 16 and 5), so that time is real. By trade time a second holds one row in 98 of 100, up to 8 when rows come late.

| rows of 1 % and more | rows | coin-days | at the cap |
|---|---|---|---|
| all | 46 819 | 3 693 | 3 245 |
| a shown order of the side (L1) | 20 163 | 2 417 | 1 931 |
| - it is the only one, $ known | **13 430** | 2 150 | 1 068 |
| L0 by the page | 22 408 | 2 533 | 1 016 |
| - an order did stand there, hidden | 1 125 | 491 | **242** |
| - **clean: no order of either side** | **20 891** | 2 474 | 745 |

**On our tape** (22 126 shown orders in L1): a print of the side within 5 ms 89 of 100, **at the order's price 31** (33 where it is the only one; the price is the mean of several levels), a print of the side in the 100 ms before 99. Our tape stamps a row by its first fill of up to 100 ms (`event-data-fitness` 1.4). The page's gate asks 90 and one shift: it would stop.

What stays open: a loss at the vendor cannot be seen; orders taken over by the insurance fund may never print.

## 2. Question 1

- **The + 90 ms line falls twice.** On the tape: of 1 637 orders called at + 90 .. 190 that one print can hold, 174 are stamped before + 90 (11 of 100). In the world: a row carries prices 1 - 2 s old and its way is told 950 ms before in 75 - 81 of 100 (`mark-spot.md`); whoever counts it needs no row. The stream itself is late for all: a trade of the same stamp reaches us 90 ms sooner, so a colocated reader gains the last 4 - 5 ms, not 90.
- **A false «people who read»:** the part before + 90 is a ninth of the burst. Not above zero there = too little to see.
- **A false «others are thrown out too»:** hidden orders (above); the spot of other venues moved with the row while the twin's did not, so the futures are bought at every ms, not only in the wave. Only the step at + 50 .. 250 belongs to the mark, and the page shows that step without a word.
- **A false «liquidations only»:** L0 is where nobody is liquidated: 73 of 100 clean rows are of 1 - 1.5 %, against 58 in L1. Stops stand where positions stand. So nothing in L0 says nothing about L1. **The 13 430 seconds with one known order answer that directly: the burst less that order.**
- **$ cannot carry it:** the largest 1 % of the rows holds a quarter of the $, one coin-day 15 %. The noise of a mean in clean L0 is 234 $ a row: at a true zero the band ends at + 460 $. The shown liquidations are 2 762 $ a row (one order) and 6 512 (more). As the log of two windows the same rows have a noise of 0.012: **3.4 % of the side's flow is seen in 80 of 100**.
- The cleanest corner: 6 102 clean rows on 932 coin-days where the futures went under 0.3 % that way in 10 s. No stop by the last price is set off there, no run is followed. Noise 0.014.

## 3. Question 2

- **The zero is too narrow.** One shift for all coins gives a smooth curve with a few free values, not 500: after a shift of 0.1 of the step 79 of 100 crossed rows are still crossed, after 0.5 still 47. I dealt a false «true grid» a coin-day 400 times and ran the page's test against it: yes in 7.5 of 100 (clean L0) and 8.3 (both), the other way 8.3 and 6.5. A shift dealt **a coin-day** is right by construction.
- **Rows that cannot answer:** 1 709 of 21 272 cross any grid (the step is finer than the way), 3 782 have no way at all (the last price not beyond the row).
- **What it sees** (a shift a coin-day, the log of two windows; clusters are in the deal):

| rows | crossed | coin-days | seen in 80 of 100, share of the side's flow |
|---|---|---|---|
| 1 % and more, clean L0 | 7 543 | 1 569 | 2.6 %; only steps wider than the way 4.6 % |
| 1 % and more, all | 15 863 | 2 296 | 1.8 %; 3.4 % |
| **0.3 % and more, all** | **88 683** | 3 057 | **0.9 %** |

- So the danger is not blindness but a **yes too small to use**. The page has no size in its word.
- log(1 + excess / $ of the minute) has no value when the twins' $ exceed the minute's; the twins are another coin and are not needed, for the grids are compared on the same rows.
- **A yes that is not the mark's:** the last price passed the round price a second ago and more. Its stops, its breakout buyers and the wall behind it work at every ms. Only the wave's window against another window of the same second parts them.
- «One figure in front» is wrong: multiples of 10^k / 10 have two (2.3); the step is 1 - 10 % of the price.
- «In L0 and in both» needs both, so Holm has nothing to correct; and stops stand where positions stand, so asking for L0 too makes a false no.

## 4. Is it worth its cost

- **Question 1 changes no order.** Whoever is thrown out, the lot is chosen by what is known before the row. It is worth a table, not a gate.
- **Question 2 is worth one pass** on rows of 0.3 % and more without step 0 and without twins: about 3 minutes, 88 683 crossed rows. It answers the owner's own guess.
- **What it could bring at best:** 38 of 100 big rows cross a round price. A rule for new days on them sees about 0.36 % a lot in 39 days, against 0.22 for all lots (model, from `mark-study.md` row 4). The whole push is 0.27 %. So a yes under a quarter more flow is knowledge, not a lot.
- Of the rows foretold by the cap 1 778 came before 10 December, 813 crossed a round price, on 325 coin-days: that is the most a foretold size can stand on.

## 5. Texts

1. **Order**, before «Object»: "Question 2 goes first, on every row of 0.3 % and more; it needs neither the vendor's list nor twins. Question 1 is a table with one word. Step 0 is counted already by the critic (`tk1125-critic-2026-12-25-mark-who.md`, 1)."
2. **Step 0**, replace a, b and the stop: "The list shows the last order of a window of about 1 007 ms, one row a coin for both sides (`event-data-fitness-2026-12-11.md` 1.3). E - T of 900 - 1 100 ms: one order, its $ are all. Under 900: two and more, the first at E - 1 007 ms. Over 1 100: not known. Check: 95 of 100 shown orders have a print of their side in [- 100; + 5] ms of T (critic: 99). No check by price."
3. **L1 and L0**, replace: "**None:** no order of the coin, either side, shown or hidden: no T and no E - 1 007 of a window of two and more in [0; 1 000), no such window open over it, no late row about it (20 891 rows). **One:** the only order of the second is shown, of the forced side (13 430). **More:** (6 633). A hidden order without a shown one (1 157), the other side alone (337), a late row (23 and 100), an hour without a file (4 207), a silence (41): out, counted. Twins obey the same rule: none."
4. **The window**, replace `W`: "$ of the forced side stamped in [0; + 300) ms, for our tape stamps a row up to 100 ms before its last fill; beside it [- 400; - 100). **y** = log((W + u) / (W before + u)), u = 0.2 % of the $ of the last minute + 10 $. Excess = y less the mean y of the five twins. In seconds with one order also **the rest**: W less that order's $, not under 0. $ stand beside every y, without a word."
5. **Question 1, the word**, replace the four: "Read inside the bins of the row's size, each bin weighted by its rows of the kind «one». **«Others act with the wave»:** the excess in «none» is off zero, and it is off zero too less the other side's, and in the rows where the futures went under 0.3 % that way in 10 s. **«Nobody else»:** the upper end of the excess in «none» **and** of the rest in «one» lie under a tenth of the excess in «one». If only the first: «nobody where nobody is liquidated». Else not decidable, sees 0.034 in y. Every band is the wider of 3-day blocks and coin-days."
6. **Question 1, what it cannot say**, add: "Whether the others are called by the mark or read it is not told by the ms: a stamp of our tape is early by up to 100 ms, and the row can be counted from the spot before its stamp. The words «thrown out» and «people who read» are not used. Shown by 10 ms without a word."
7. **Question 2, rows and grid**, replace: "Rows of 0.3 % and more, 1 October - 18 December, all seconds. Round price: a multiple of 10^k / 10 (two figures, a step of 1 - 10 % of the price); beside, half of it. **The way** = from the row before to the nearer of this row and the last price's nearest point in the second before the stamp. Crossed = a round price lies inside the way. Rows without a way, or with a step finer than the way, are out, counted."
8. **Question 2, the statistic**, replace: "The mean of y (no twins) in crossed rows less the same in rows not crossed, inside bins of the row's size (0.3 - 1, 1 - 1.5, 1.5 - 2, 2 - 2.9, cap) x fifths of way / step."
9. **Question 2, the zero**, replace: "Every coin-day gets its own shift, even over the whole step; 1 000 deals. Beside: one shift a coin; the wider of the two is used. Not one shift for all: it says yes 3 times too often."
10. **Question 2, the word**, replace: "One word, no Holm. **«Stops by the mark stand at round prices»:** above 975 of 1 000 deals, and the same statistic with W taken in [+ 500; + 800) is under half of it (else «flow at round prices, not the mark's»). «Stops» only if «none» alone has the same sign; else «flow». **«Of use for the size»** only if its lower edge is above 0.22 (a quarter more flow). «Not at round prices»: the upper edge under 0.05. Rows without a word: rows of 1 % and more, «none» alone, up / down, by month, the half step."
11. **What for**, replace: "Yes and of use: a page for new days on foretold rows with a round price in the way (813 of 1 778 so far); it sees about 0.36 % a lot in 39 days (model). Yes but small, or no: the size of the row is what foretells the push, H-550 rests until another place for stops has its own reason. Question 1 opens no page by itself."

## Development

- **Where stops may stand besides:** the high and low of the last hour and the day. The same reader does it with the level in place of the grid; the zero is the level moved by a dealt part of the hour's range. One line in the same pass, no word, if the executor has the time.
- **The one-order seconds are a tool for the whole study:** there the forced $ are known exactly. «How much does 1 000 $ of a liquidation move the price» can be asked on 13 430 rows without a model.
- **An outsider:** 24 of 100 L0 rows at the cap hide an order. At the cap the list is thinnest just where the push is largest.

## Not checked

- Whether the insurance fund's orders are missing from the list in these days; the vendor's own losses.
- The noise of the twins themselves: the errors above are of one window against another, about a tenth wider with five twins (model).
- The false yes was counted with 100 deals and 400 false grids (error 1.3 points); the coin-day deal was not run through the same mill, it is right by its construction if the days of a coin are independent. Text 9 has the deal by coin for that.
- The cut before a delisting; rows of 0.3 - 1 % on days without a row of 1 %.
- Whether REST shows the mark before the stream does.

## Reproduce

`kb/task/TK-1125/mark-who-critic/`: `liqbin.rs` (the list as one file), `who1.rs` (step 0, kinds of seconds), `who2.rs` (tape: place of the orders, noise, round prices), `rows.rs` + `who3.rs` (noise by group, the false yes) with their `.txt`; srv `/data/tk1125/critic-small/who/`, `rustc --edition 2021 -O`; `liqbin.rs` needs the parquet library of `/opt/rbuild/look-target/release/deps`. The rows lie in `/dev/shm/tk1125-critic-who` and go with a restart.
