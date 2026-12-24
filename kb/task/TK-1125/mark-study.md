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
- **F1.** The cap's catch-up: done, 81 of 100 the right way on 2 893 rows, and those are 0.5 % of the 610 734 rows of 0.3 % and more.
- **F2.** Our own futures' part of the index (M2) as a forecast 950 ms before the stamp.
- **F3.** The spot of the venues we can hold (OKX, Bybit, Bitget, Kraken, Binance, Gate, KuCoin where its archive has the coin): how much of the next index row each foretells from its trades up to the send, alone, by weights, by the plain median; by the share of the index the tapes cover. **Leads** = foretells the next row best, not «prints first».
- **F4.** What stays unseen: Binance Alpha (0.22 - 0.26 of the weight, the heaviest). Only a record from now on tells; the owner's word is needed.

### T. Money (a page each, registered before its first number)
- **T1** in before the wave, out after it, by market (H-544). **T2** against the row after the last wave (H-545). **T3** the live rule by the phase of the second, a label (H-545). **T4** a limit laid out before the stamp where the wave should end, out when it is given back. **T5** the wall by the foretold row (H-543).

## 3. How a false yes is kept out
- No price around a row has been opened on any day. The days are cut before the first look: an open half to look at, a closed half opened once for one frozen rule a question (the cut: the critic's section; written here before the first run).
- The same reading on empty clocks: the stamps moved by 500 ms; the rows of another coin in the same second; the same move of the price, and the same gap futures / index, in seconds with no row of size.
- The stored rows are of hours near a blow or near the wall. A random draw of coin-hours is fetched and every rate is given for it too.
- One lot a coin and side at a time; bands by 3-day blocks and by coin-days, the wider; without the largest coin and the largest day.
- The count of everything tried is kept in section 5, the lines without a word included.

## 4. How a false no is kept out
- Before each test the smallest effect it can see in 80 of 100 is printed. A test that cannot see two fees says «not seen», never «no».
- A «no» is said about a form (by market, by limit, this horizon), never about the wave. Before «no» a question is asked in a second form that would see the effect if it were there: gross before net, the maker's side beside the taker's, 200 ms beside 10 s.
- Rows that no printed number foretells are 99.5 % of the big ones: a «no» on the foretold rows says nothing about them until F2 and F3 are done.

## 5. The state

| question | state | where |
|---|---|---|
| section 1, F1 | counted, blind | critic's record |
| T1, T2, T3 | page written, blind counts being made | `mark-event-draft.md` |
| T5 | page written, waits for T1 | `own-mark-draft.md` |
| M1 - M4, F2 | next | |
| F3 | next | |
| A1 - A3 | after the cut of the days | |
| T4 | after A | |
