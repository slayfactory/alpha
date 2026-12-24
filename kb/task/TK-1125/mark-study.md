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
- **F4.** What stays unseen: Binance Alpha (0.22 - 0.26 of the weight, the heaviest). Only a record from now on tells; the owner's word is needed.

### T. Money (a page each, registered before its first number)
- **T1** in before the wave, out after it, by market (H-544). **T2** against the row after the last wave (H-545). **T3** the live rule by the phase of the second, a label (H-545). **T4** a limit laid out before the stamp where the wave should end, out when it is given back. **T5** the wall by the foretold row (H-543).

## 3. How a false yes is kept out (the critic's section «How this study must be built», 24.12)
- **The cut.** No price move around a row has been opened on any day. The 27 blocks of 3 days from 1 October are sorted by their runs of foretelling rows and dealt A B B A (blind). **Open half:** blocks 1, 2, 3, 5, 6, 8, 10, 11, 12, 17, 21, 23, 26, 27. **Closed half:** 4, 7, 9, 13, 14, 15, 16, 18, 19, 20, 22, 24, 25. Block n = days 3n - 2 to 3n counted from 1 October. 1 584 rows / 1 571, 1 149 runs / 1 197. The closed half is closed for moves and $ around the rows; the ms of the second, the cap, the ends of the sticks and the live lots were counted on all days.
- To the closed half goes one frozen rule a question, at most four in all, in a fixed order, judged together (Holm). A rule changed after its closed read is a new hypothesis for new days. Both halves are one autumn: they say nothing about whether it lasts.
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
- **Three words only. Yes:** off zero against the drawn zero and inside the gap cells. **No:** the upper edge of the band is under the cost of the cheapest way in and out (0.049 % limit and market, 0.07 % market twice). **Everything else: «not decidable, sees X %».** A table without its X is not a result. A half is expected to see 0.29 - 0.55 % a lot (model).

## 4a. The order, by worth
1 anatomy (A) · 2 the whole debt of the mark by the cap, 2 - 3 rows ahead (F1) · 3 our live lots by the phase (T3) · 4 money after the wave (T2) · 5 money before the wave (T1) · 6 a limit laid out for the wave (T4) · 7 when the exchange reads the mark (M3, M4) · 8 the spot of the venues (F3), first from the tapes we can hold · 9 the rest of the formula (M1). M2, the 5 % rule of the index, runs beside: it is blind and answers his «почему там именно 5%».

## 5. The state

| question | state | where |
|---|---|---|
| section 1, F1 | counted, blind | critic's record |
| T1, T2 | not sent to the closed half: T1 (with the foretold wave) + 0.163 [+ 0.017; + 0.312] on 759 lots, the half would see 0.21; T2's sign is the other way | `mark-event-draft.md`, critic's record |
| T3 | closed by its own gate: 23 lots a grid known in time on the open half; our lots are not hurt in the wave | critic's record, 6 |
| rule 1 and 2 (against the wave) | page written, goes to the closed half | `mark-fade-draft.md` |
| T5 | page written, waits | `own-mark-draft.md` |
| M1, M2, M4, F2 | counted; M2 stands on three coins, no knee on jumps is «not decidable» | `mark-mechanics.md` |
| F3 | being counted | `mark-spot.md` |
| A1 - A3 | open half read, critic's record: the wave pushes + 0.270 [+ 0.209; + 0.344], given back by 5 s | `mark-anatomy.md` |
| T4 | not sent in the form «1 % beyond, for a foretold row»: the same limit after a row that foretold nothing does as well | critic's record, 5 |

## 6. The ledger of looks at the open half
| n | question | cut, horizon | result | date |
|---|---|---|---|---|
| 1 | the wave pushes (A) | rows of 1 % and more in a blow, + 250 ms | + 0.270 [+ 0.209; + 0.344] less the quiet twins; outside blows + 0.116 | 24.12 |
| 2 | given back | the same, + 5 s | whole: + 0.010 [- 0.069; + 0.099] left; outside - 0.015 | 24.12 |
| 3 | paths by size, cuts, slope, debt | 18 horizons | `mark-anatomy.md` | 24.12 |
| 4 | with the wave after a printed row | in + 99, out + 250 ms | - 0.029 [- 0.048; - 0.011] after fees | 25.12 |
| 5 | with the foretold wave (T1) | one run = one lot | + 0.159 [+ 0.015; + 0.304]; one vote a coin-day - 0.11 | 25.12 |
| 6 | against the wave (rows 4 - 8 together: about 150 cells) | in + 250 ms, out + 10 s, push 0.3 % | + 0.350 [+ 0.272; + 0.452], 3 774 lots | 25.12 |
| 7 | a limit for the foretold wave | 1 % beyond | + 0.120 [- 0.127; + 0.312]; no better than after a plain row | 25.12 |
| 8 | our live lots by the phase | R a lot | not hurt in the wave | 25.12 |
