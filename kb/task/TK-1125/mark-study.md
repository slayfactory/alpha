# TK-1125: the study of the mark price

Owner, 24.12.2026: «оч сильно изучи марк. поверхностные выводы ложно положителные ложноотрицательные не нужны. нужно прям исследование».

One table of what is known, what is asked, what would prove us wrong. A question gets its own page only when it asks for money.

## 0. What the exchange itself says (public pages, read 24.12 through a search engine; Binance's own pages answer a robot with an empty 202, so every rule here is a claim to be checked on stored rows)
- Mark = the median of index x (1 + funding x time left / period), index + the moving mean of «middle of best prices less index», last price. The length of the mean is given as 2.5 minutes, 1 minute (from 05.05.2025) and 30 s in different versions; a third party's page says 30 s became 1 minute on 31.08.2026 for the stock contracts.
- **A source that is over 5 % from the median of all sources is held at 1.05 / 0.95 of that median (older texts: its weight becomes zero), and is let back within 3 %. If more than one source is over 5 % away, the index is the median of the sources and not the weighted sum.** A source silent for 10 s has no weight.
- When no steady source is left: «Last Price Protected», the mark = the mean of the last trades of 10 s, **at most 1 % a second**, and the index holds only our own futures (INITUSDT, 22.12.2026). So a cap a second exists by the exchange's own word; the 3 % of the ordinary mode is counted by us only.
- Liquidations go by the mark. A stop order can be set by the last price or by the mark, as its owner chose.
- `/fapi/v1/constituents` gives the last price of every source and its weight, now only.

## 1. What is counted (critic, blind, `docs/research/reviews/tk1125-critic-2026-12-24-own-mark.md`)
Row at the whole second; liquidations 50 - 250 ms after it (82 % in a blow, 87 % elsewhere); in a stick mark = index of the row x the last ratio, 3 % a row at most; after a moved row 43 % of the sticks' ends stand in those 200 ms.

## 2. The questions

### M. Mechanics (no price of ours, no money; all days open)
- **M1.** Which of the three numbers is the mark, by month, by size of the gap, by coin; 30 s or 60 s; when does the ratio stay the same; the cap 3 % and 1 %: on which rows, which coin-hours stand in the protected mode.
- **M2. The 5 % rule of the index, seen from outside.** Our own futures are a source of many indices (EVAA 0.50, MYX 0.37, AKE 0.35, POWER 0.27). If the rule is as written, the index follows a jump of the futures by its weight up to about 5 % and stands still beyond, until the other venues move. Say from stored rows: the step of the index in the first 1 / 2 / 3 rows against the step of the futures, by the size of the step (under 5 %, over 5 %), for coins with the futures' weight 0, under 0.25, 0.25 and more. A knee at 5 % would be the exchange's own reason for the number our entry found by search («почему там именно 5%»); no knee refutes it.
- **M3.** Who else reads the mark at that ms: bursts of one side at 50 - 250 ms with no liquidation row (stops set by the mark), their $ beside the liquidations' $; when the wall of 15 % itself steps: at the stamp, with the wave, or on its own.
- **M4.** The clock: is it the same 50 - 250 ms on every coin, hour, month, in a rush and in calm; does the wave come later when many coins move at once.

### A. Anatomy of the wave (prices around the row; the open half of the days only, then once on the closed half)
- **A1.** The price by ms from - 1 000 to + 1 000 around the stamp, our side's and the other side's prints apart, by the size of the row and by its way, inside and outside of blows.
- **A2.** How much of the second's move is made in the 200 ms of the wave, and how much of it is given back by + 300, + 500, + 1 000 ms, 5, 10, 60 s.
- **A3.** Wave after wave: what the next row does to a wave's end; is the last wave the end of the stick («иссякание ее инерции»).

### F. Foretelling the row (no money; all days open)
- **F1.** The cap's catch-up: 95 of 100 the right way on the 2 368 rows that go on (21 of 100 on the 525 that point back: silent there), and those are 0.4 % of the 610 734 rows of 0.3 % and more.
- **F2.** Our own futures' part of the index (M2) as a forecast 950 ms before the stamp.
- **F3.** The spot of the venues we can hold (OKX, Bybit, Bitget, Kraken, Binance, Gate, KuCoin where its archive has the coin): how much of the next index row each foretells from its trades up to the send, alone, by weights, by the plain median; by the share of the index the tapes cover. **Leads** = foretells the next row best, not «prints first».
- **F4.** What stays unseen: Binance Alpha (0.22 - 0.26 of the weight, the heaviest). Alpha's trades are served for the past (TK-1127).

### T. Money (a page each, registered before its first number)
- **T1** in before the wave, out after it, by market (H-544). **T2** against the row after the last wave (H-545). **T3** the live rule by the phase of the second, a label (H-545). **T4** a limit laid out before the stamp where the wave should end, out when it is given back. **T5** the wall by the foretold row (H-543).

## 3. How a false yes is kept out (the critic's section «How this study must be built», 24.12)
- **The cut.** No price move around a row has been opened on any day. The 27 blocks of 3 days from 1 October are sorted by their runs of foretelling rows and dealt A B B A (blind). **Open half:** blocks 1, 2, 3, 5, 6, 8, 10, 11, 12, 17, 21, 23, 26, 27. **Closed half:** 4, 7, 9, 13, 14, 15, 16, 18, 19, 20, 22, 24, 25. Block n = days 3n - 2 to 3n counted from 1 October. 1 584 rows / 1 571, 1 149 runs / 1 197. The closed half is closed for moves and $ around the rows; the ms of the second, the cap, the ends of the sticks and the live lots were counted on all days.
- One family of at most four rules; each is judged at 5 % / 4 whenever it is read (25.12, the critic of the protocol: rules 1 and 2 were judged at 5 % together, and a further rule at a new 5 % makes 9.8 %). **After 24.12, 21:12 UTC the closed half is open for every lot against the wave: no rule about it goes there again.** A rule changed after its closed read is a new hypothesis for new days. Both halves are one autumn: they say nothing about whether it lasts.
- **A quiet second is any second of the half with a row under 0.05 %; none is picked by a row or a blow that came after it** (25.12: the first readings took theirs near later rows, and that alone made rule 2 a «yes»).
- **Four controls of the anatomy, a yes must pass all:** (1) the drawn zero: inside every blow the labels «moved» and «foretold» dealt anew among seconds of the same age since its start, 1 000 times; (2) the same gap futures / index in a second with a quiet row; (3) the same move of the price in a second with a quiet row; (4) the clock moved by 500 ms.
- Rows beside: the index alone or with the futures (did the futures go 1 % that way in the last 10 s); our futures' weight in the index 0 or above; the minute's first second left out; one vote a coin-day.
- The stored hours are those near a blow or near the wall; 5 026 further coin-hours whose minute mark candle spans 2.9 % and more make the list of capped rows whole. For rows of 0.3 - 1 % a random draw of coin-hours is read beside.
- One lot a coin and side at a time; bands by 3-day blocks and by coin-days, the wider; without the largest coin and the largest day. Every look gets a line in the ledger, § 5.

## 4. How a false no is kept out
- The mechanics are asked on all rows of 0.3 % and more as a slope over the size of the row, not a threshold; pairs inside a blow (this second against its own quiet second); beside the mean the share of signs.
- The whole path from - 1 s to + 60 s with the furthest point each way, no way out chosen beforehand; ten horizons judged by the largest of all against the drawn zero = one test.
- The gross move first, from the price before the row, then what each way in costs: market at our own side's prints, a limit laid before the wave.
- The result as a curve over how late we know the row: 0, 50, 95, 150, 250 ms.
- Three splits named beforehand: which wave of the run, thirds of the gap, fall / rise. Every question two-sided: with the row and against it.
- **Three words only. Yes:** off zero against the drawn zero and inside the gap cells. **No:** the upper edge of the band is under the cost of the cheapest way in and out (0.049 % limit and market, 0.07 % market twice). **Everything else: «not decidable, sees X %».** A table without its X is not a result. A half sees 0.35 % a lot for rule 1 (measured, closed half). An X from the open half's spread is a lower edge: that half has no crash minute; write it as «sees X % without a crash, about 2.5 X with one».
- «Not decidable» always carries the count that would decide it and its days. If X is not smaller than the effect the rule was sent with, the test was too weak, and the rule is neither better nor worse for it.
- None of the four controls holds a minute when the whole market falls: the twins are matched by the coin's own speed, gap and $. 4 December 22:47 UTC: 193 lots of rule 1, the push is not given back in 10 s.

## 4a. The order, by worth (25.12, the critic of the protocol; it replaces the order of 24.12)

| # | question | the cheapest count | what it sees | what it changes |
|---|---|---|---|---|
| 1 | can our own 500 $ be had at + 250 ms | open half, rule 1's lots against the stored books, fine step and the rest apart | the cost a lot to a few hundredths of a % | over 0.35 % (fine step: 0.55): no trade, stop here |
| 2 | do the row and the prints reach us by then | the vendor's own arrival stamps on the same rows, 50 / 90 / 99 of 100 | directly | the moment of the way in |
| 3 | the traded form: stop, way out without a clock, one deposit | open half only, few cells, a page frozen for new days | 0.13 % on all lots, 0.17 on the fine step (model, no crash in it) | whether there is a lot at all: as it stands the furthest fall is 894 $, more than the deposit: begun on 4 December it loses the 500 $, begun earlier it gives back what it had made (+ 4 569 $ over the closed half, others' prints) **Done 25.12 on the open half (PS-1567):** stop 1 push, limit or colour: +0.45 $ a lot [+0.19; +0.78], +721 $, fall -210 $; 100 ms late +0.19 [-0.01; +0.48] (`mark-fade-trade.md`). **Verified 25.12** (own level walk: +0.41 [+0.15; +0.76], +667 $, fall -214 $). One critic reads the result now |
| 4 | does it hold | new days, one rule, the fine step, one word; the owner's word first (`В-358`) | 39 days 0.22 %, seven days 0.52 (model, no crash) | money or none |
| 5 | M3: who is thrown out by the mark | bursts of one side at + 50 .. 250 ms with and without a liquidation row, $ of each, blind, all days | shares to about 2 points (model) | the size of the push before it comes |
| 6 | the wall's own step (H-547), then T5 | 75 blows near the wall: ms of the first print past the old wall | 16 points (model) | when the order before the wall is moved |
| 7 | «почему 5» for our own entry | stored live lots by the gap futures / index at the fill, our weight 0 against 0.25 and more | lots a cell first | a step at 5 % only with weight: the exchange's rule; none: our grid's number |
| 8 | the F3 bands still missing; a live record of the venues | bands on the ready table; the record only if 2 says we are late, on his word | minutes of work | our own mark, H-543 |

Dropped: T1, T2, T4 in these forms, T3, more jump tests in M2, the weight as a gate (H-546), the rest of M1, the third rule on the closed half.

## 5. The state
All notes of the study so far are on master (25.12): `mark-anatomy.md`, `mark-fade.md`, `mark-fade-book.md`, `mark-mechanics.md`, `mark-spot.md`, `mark-fade-trade.md`, `mark-who.md`, `wall-five.md`, `next-wall.md`.

| question | state | where |
|---|---|---|
| section 1, F1 | counted, blind | critic's record |
| T1, T2 | not sent to the closed half: T1 (with the foretold wave) + 0.163 [+ 0.017; + 0.312] on 759 lots, the half would see 0.21; T2's sign is the other way | `mark-event-draft.md`, critic's record |
| T3 | closed by its own gate: 23 lots a grid known in time on the open half; our lots are not hurt in the wave | critic's record, 6 |
| rule 1, against the wave | closed half read once, 24.12: + 0.156 [- 0.107; + 0.387] after 0.07, 4 013 lots, **not decidable, sees 0.35 %**; the price step under 0.01 % beside it + 0.438 [+ 0.284; + 0.592], a candidate for new days: its border was found on these days, and 5 of the 344 lots of the crash hour are its own | `mark-fade-draft.md`, `mark-fade.md` |
| rule 2, the push is given back | open half yes, + 0.120 [+ 0.089; + 0.156]; closed half **not decidable, sees 0.10 %**: + 0.033 [- 0.030; + 0.106] less every quiet second. The first reading, + 0.135 «given back», took its quiet seconds with hindsight (verifier, 25.12) | the same, `tk1125-verifier-2026-12-25-mark-fade.md` |
| T5, an order at the next wall | counted blind, **too rare** (verified 25.12): a known step at the first touch on 0 coin-days, at the rows after it on 17; the price still at the wall on 15 in the whole store, where the stick goes on (a lead, no word) | `next-wall.md` |
| M1, M2, M4, F2 | counted; M2 stands on three coins, no knee on jumps is «not decidable» | `mark-mechanics.md` |
| F3 | 0.95 s before the row the more liquid spot is the best single one in 114 of 183 coins (chance 66), the sum of the spots beats the best single one in 162 of 185; at the row's own moment 124 of 183 and 157 of 185 (verified 25.12) | `mark-spot.md` |
| M3, who is thrown out by the mark; stops set by the mark | counted (H-550 = PS-1568, verified 25.12): at a round price crossed by the mark the flow is + 0.032 [+ 0.024; + 0.040] larger, on both sides, not of use for the size; where a liquidation stands others act with the wave. When the wall itself steps is not told there | `mark-who.md` |
| «почему там именно 5%» for our own entry | counted (H-552 = PS-1566, verified 25.12): the ends of blows at a gap of 5 **not decidable** (0.97 [0.82; 1.13] with our weight); no step of half a lot's R there (+ 0.03 [- 0.43; + 0.47]), not firm without 4 December | `wall-five.md` |
| the traded form of rule 1 (PS-1565, price by PS-1567) | open half, verified 25.12: stop 1 push, out by limit or colour, + 0.45 $ a lot of 500 $ [+ 0.19; + 0.78] (the verifier's + 0.41 [+ 0.15; + 0.76]); the book 100 ms later + 0.19 [- 0.01; + 0.48]; the closed half is not read | `mark-fade-trade.md` |
| A1, A2 | the wave pushes + 0.270 [+ 0.209; + 0.344] and is given back by 5 s: open half. Recounted against every quiet second: + 250 ms + 0.265 [+ 0.207; + 0.336]; + 5 s + 0.087 [+ 0.016; + 0.166] left against any quiet second, + 0.010 against the blow's own; outside blows + 0.122 and - 0.013; the raw path has the step (+ 0.25 in 200 ms after - 0.02 in the 250 before); not for a minute when everything falls | `mark-anatomy.md` |
| A3, is the last wave the end of the stick | **not answered**: first / second / later row + 0.20 / + 0.28 / + 0.46 is told, where the stick ends is not | `mark-anatomy.md` |
| T4 | not sent in the form «1 % beyond, for a foretold row»: the same limit after a row that foretold nothing does as well | critic's record, 5 |

## 6. The ledger of looks at the open half
| n | question | cut, horizon | result | date |
|---|---|---|---|---|
| 1 | the wave pushes (A) | rows of 1 % and more in a blow, + 250 ms | + 0.270 [+ 0.209; + 0.344] less the blow's own quiet twins, + 0.265 [+ 0.207; + 0.336] less every quiet second; outside blows + 0.122 | 24.12 |
| 2 | given back | the same, + 5 s | whole: + 0.010 [- 0.069; + 0.099] left against the blow's own twins, + 0.087 [+ 0.016; + 0.166] against any quiet second; outside - 0.013 | 24.12 |
| 3 | paths by size, cuts, slope, debt | 18 horizons | `mark-anatomy.md` | 24.12 |
| 4 | with the wave after a printed row | in + 99, out + 250 ms | - 0.029 [- 0.048; - 0.011] after fees | 25.12 |
| 5 | with the foretold wave (T1) | one run = one lot | + 0.159 [+ 0.015; + 0.304]; one vote a coin-day - 0.11 | 25.12 |
| 6 | against the wave (rows 4 - 8 together: about 150 cells) | in + 250 ms, out + 10 s, push 0.3 % | + 0.350 [+ 0.272; + 0.452], 3 774 lots | 25.12 |
| 7 | a limit for the foretold wave | 1 % beyond | + 0.120 [- 0.127; + 0.312]; no better than after a plain row | 25.12 |
| 8 | our live lots by the phase | R a lot | not hurt in the wave | 25.12 |
| 9 | rule 1 by our futures' weight in the index | 0 / under 0.25 / 0.25 and more, after 0.07 (12 cells) | + 0.323 [+ 0.23; + 0.42] on 1 898 lots / + 0.352 / + 0.441 [+ 0.27; + 0.63]: the wave does not need our weight | 25.12 |
| 10 | rule 1 by the crowd: other coins with a lot in the 60 s before | none / 1 - 4 / 5 - 9 / 10 and more, before fees (4 cells) | + 0.43 / + 0.28 / + 0.36 / + 1.00 (69 lots, 2 blocks): on this half crowds pay, so a ban on them would come from the closed half's loss | 25.12 |
| 11 | our own 500 $ by the book (H-549 step 1) | 4 sizes, 5 ways in, 7 splits, two groups of coins | fine step + 0.472 [+ 0.344; + 0.598], the rest + 0.013 [- 0.117; + 0.174] | 25.12 |
| 12 | the third critic's looks before the traded form | the gain cut at the last print before the stamp; four sizes of the room; early and late news (7 cells) | cut - 0.19 [- 0.39; + 0.02]; rooms over 0.6 % + 0.79 against + 0.36 | 25.12 |
| 13 | the wall's own step (H-547) | 75 blows at the wall against two lines that are no wall, kinds at 0.5 % / 2 % / 10 s; the clock | the wall cuts the tip; that it ends the stick is not shown: race -47 / -42 by the page's line; from the same moment 47 against 57 / 59 of 100, -10 [-20; +2] / -12 [-22; +1], the price equal at 10 s: the wall cuts the tip, a turn is not shown | 25.12 |
| 14 | why 5 for our own entry (H-552) | ends of 20 417 blows by the gap; R of 2 836 events, step at a gap of 5 and 16 other borders, live and fine as rows | ends not decidable 1.13 [0.91; 1.40]; R at 5 +0.03 [-0.43; +0.47], no step of 0.5 R, smaller not seen; the fall at 8: dealt 1 - 2 of 1 000, a lead | 25.12 |
| 15 | rule 1 as a trade (H-549 step 2): 6 cells (stop 1/2, 1, 2 pushes x limit-or-colour, colour); beside: 20 rows on the named cell, 48 price columns, 4 quiet zeros; a second reading of the same lots after the verifier's RETURN | in + 350 ms, the first book after our order arrives | named, stop 1 push with limit: + 0.445 [+ 0.189; + 0.778] $ a lot of 500 $, 1 620 lots; stop 1/2 push and the coarse step do not hold | 25.12 |
| 16 | the next wall at the first touch and at the rows after it (H-543 T5) | 6 signals x 4 sizes x moments first / 1 / 2 / 3 x 4 groups; the alive rule as written and 10 s without it | known step 0.5 %+: 0 coin-days at the touch; 17 after it (17 of 17 came; known wall come to in 1 s by 2), 108 without the 2 % turn (116 of 119; 7); too rare; 15 coin-days with the price at the wall; there the stick goes on | 25.12 |
| 17 | who is thrown out by the mark (H-550, PS-1568): round prices, who trades with the wave | rows of 0.3 % (question 1: 1 %) and more, $ of prints in [0; + 300) ms, no price after a stamp | H-550, who is thrown out by the mark (25.12, mark-who.md, PS-1568): a round price in the way of a row adds + 0.032 [+ 0.024; + 0.040] to the log of the forced flow, on both sides (3 %, not of use); untouched for an hour + 0.153 (lead). Others trade with the wave where a liquidation stands; where none stands the wave's own part is + 0.08, none with still futures. The hour's extreme = where liquidations are (51 against 17 of 100 rows). No money read; question 2 to 18.12, question 1 to 10.12. | 25.12 |
| 18 | not at a row held at 3 % (H-555 = PS-1569) | 1 sign with a word; beside: about 10 rows (first row after a held one in 2 windows, spot's own part, index thirds, 2 pushes, every contract, live rows, side x month) | not decidable: held less others + 0.060 [- 1.369; + 0.986] $ a lot (174 / 1 774), no condition holds; the first row after a held one + 1.80 [+ 0.18; + 3.03] on 61, over the other rows + 1.32 [- 0.48; + 2.58], no word | 25.12 |
| 19 | the mark has caught up (H-560) | 0 readings of $; blind: T 51, N 22 rows, borders 0.05 - 0.2 and 0.5 - 2 % | stopped before the $: only a held row owes, the page was its own lead | 25.12 |
| 20 | where the stick ends: the run had turned before the row (H-561) | 1 word (4 conditions), about 25 rows beside, the whole object with 12 rows of attack + the verifier's about 60 lines, the live sticks; blind counts first | not decidable: 43.7 against 41.6, +2.1 [-4.3; +7.4] inside distance; whole object +6.3 [+1.9; +9.7], a look; +2.7 [-0.1; +5.1] with the coin's wobble held; all steps, by 0.5 %: +5.3 [+3.9; +6.6]; no $ | 25.12 |
| 21 | the thin twin, USDC against USDT (H-564): beside the mark study, the same days | 2 blind counts at 0.5 and 1 %, a page with a lot that was never opened, the first book after the sweep | put away: 114 good against 25 at 1 % and 4 ms, about 48 $ in 40 days for one account of 500 $ (model) | 25.12 |
