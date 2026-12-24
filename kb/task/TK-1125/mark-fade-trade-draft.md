# TK-1125 / H-549, step 2: against the run a mark row stands on, as a trade (open half only)

Owner: «таймер мне совсем не нравится» · «если 5 стоп, тогда должна быть минимум 5 прибыль» · «высокий стоп это попытка взлома системы, не зная что такое баланс и "сообщающиеся сосуды" как риск ревард» · «500 одна лимитка» · «сначала мвп собирай».

Written after the two critics of 25.12 (`docs/research/reviews/tk1125-critic-2026-12-25-mark-protocol.md`, `tk1125-critic-2026-12-25-spec-mark-calibration.md` § 5), rewritten the same night after a third, who read step 1 (`mark-fade-book.md`: our 500 $ keep + 0.472 % a lot on the fine step) and gave 15 texts (`tk1125-critic-2026-12-25-mark-fade-trade.md`). All are in, and the eight sentences of the critic's delta (D1 - D8). No cell of this page has been run.

**Open half only. The closed half is spent: the chosen cell gets its word on new days** (`В-358`, on the owner's word), nowhere else.

**Thesis.** See: a run of 1 % and more in 10 s, a row of the mark that moved 1 % and more with it, and a push behind that row. Do: stand against the run when the wave has passed. Why: the forced orders of that second are through and the run comes back. **Dead when** the price goes beyond the furthest print by the stop. **Done when** the lot has won what it risked, or the run back has lost its colour.

(The earlier thesis, «the push is given back», was wrong about the source: at + 10 s the lots past the last print before the stamp have 0.75 % a lot of all lots beyond it, more than the 0.55 the whole lot makes; the others lose.)

## The way in
Rows and the two price conditions: rule 1 with its amendment, the push still read at + 200 ms. Market at **+ 350 ms** by the book, sent at + 346; this row carries every word and the choice. Why 350: by the recorder's raw stamps, nothing taken off, both news were in by then for 95.9 of 100 lots; at + 250 for none, and the word would hang on a guess about its distance. For the chosen cell alone, rows: + 250, + 300, + 500. A lot whose two news were not in by the send on the raw stamps (about 4 of 100) stays in and is counted; the word is also read without them.

**List: the fine step** (the live strategy's own list, not picked here); the rest of the coins is a row beside.

**One lot a coin, one deposit.** The 10 s hold of rule 1 falls away: a coin is taken until its lot is out. One wave lot over all coins; a row that comes meanwhile is skipped and counted; two in the same second: the one with the earlier stamp, then the name.

## The clock
One clock, as cell 3404: 4 ms hold both ways, a print to us and our order to the exchange; the news of our own fill comes 4 ms after it. The furthest print is the furthest from the stamp to + 346 ms, or our own entry if that is further. The stop and the limit are sent at the news of the fill; the limit stands from the fill + 8 ms. A touch is a print at the stop line or beyond it. The lot leaves by the book 4 ms after the later of the touch and the news of the fill, also when the price is back inside. The way out by the colour: 4 ms after the bar's close. A limit that is already passed at its arrival is filled at market by the book, fee 0.035 %.

Fees: market 0.035 %, limit 0.014 %, each way.

## Six cells, nothing else
Push = from the last print before the stamp to the furthest print. Risk = from the entry to the stop line.

| the stop beyond the furthest print | risk from the entry at the middle (measured, critic, + 250) |
|---|---|
| 1/2 push | 0.44 % |
| 1 push | 0.76 % |
| 2 pushes | 1.41 % |

| the way out | |
|---|---|
| O1 | a limit on our side of the entry as far away that the gain after fees equals the loss at the stop after fees: risk + 0.12 % (0.07 at the stop, 0.049 at the limit). It stands until O2's break; at the break it is taken back and the lot leaves by market |
| O2 | the live strategy's own way out, MACD 12/104/42 on closed bars of 0.25 s, market by the book |

- **O2 is exactly the live reader's (`mr`):** until the histogram has crossed zero into our favour only the stop works; an entry already in our colour waits for a new cross; the bars are warmed on the same tape. Gate: the reader gives back the exits of cell 3404 on its own stored lots, lot by lot. Printed: the seconds from the fill to O2's exit, 10 / 50 / 90 of 100, and how many lots waited for a new cross. Beside, a row: the same lots by a plain clock at that middle. If the clock does as well, the note says «in practice a clock» and claims no event.
- The return to the last print before the stamp (the first draft's O1) is a row at each stop, no cell: with 2 pushes it risks 1.41 to win 0.55.
- **Two orders at once.** The limit is filled by the first print strictly beyond it. If less than our size printed beyond in that ms, the lot is counted, and a row gives the $ when only that part fills and the rest waits. Every market order may only reduce the lot: a limit passed while it flies has closed the lot, and the market order does nothing. In one ms the order of the tape decides.
- The size is set at the send: 500 $, less when the way from our side's best price in the book at + 346 ms to the stop line, plus 0.07 %, would cost over 5 $. The fill does not change it; the stop line and O1's limit are set from the mean price of the fill.
- No clock takes a lot out; how many stand longer than 60 s, 10 min, 1 h is printed.
- **The end of the hours.** A lot still open when its open block of days ends leaves by the last book before midnight and is counted: no price of a closed block is read. The same for a delisting's last half hour and for a tape that stops. A lot's $ belongs to the UTC day of its way in; a lot may pass from one open block into the next.

## The lots
Every fine coin-hour of the open half without a book is fetched into memory (291, and the next hour while a lot still stands). All six cells and all rows are read on the same lots, unweighted. Hours the vendor lacks are counted, their lots are out of every cell alike. Fewer than 90 of 100 lots with a book: no choice.

## What is printed
**The stairs, first table of the note:** $ a lot, $ in all, lots, the furthest fall, on the same lots: (a) + 250, prints, out at + 10 s; (b) the book; (c) + 350; (d) the stop, out at + 10 s; (e) the way out; (f) 5 $ at the stop; (g) one deposit; (h) live first. One change a step, for the named cell and for the chosen one. Steps (a) - (f) read rule 1's own lots, each alone, also when two of one coin stand together without a clock. The bound of one lot a coin and one over all coins comes in at step (g) and changes the list of lots there; the list is printed for each cell.

**One table for the word:** the lots of the one deposit without live (step g): $ a lot and the daily $ alike, a day without a lot is 0, 40 days. Every lot at 500 $ without the deposit's bound, and both strategies together, are rows.

For each cell, in $ of a 500 $ deposit and % of it: lots, a day; won of 100; plus over minus; by month; the furthest fall; Sharpe by days; $ at an equal furthest fall; МПУ and МПП (10 / 50 / 90 of 100, from the fill print to the print of the way out); the worst lot and day. Buy / sell / all with their share of the $; without the largest coin and the largest day; bands by 3-day blocks and coin-days, the wider.

Beside, rows without a word: 8 and more other coins with a lot the same way in the 60 s before the stamp, and alone; a live lot of the same coin and side already open at our way in, or not (one that comes later is hindsight and a row apart); by size of the room (entry to the last print before the stamp; over and under 0.6 %: read off results on these lots, a row, no size rule comes of it without new days); the rest of the coins; the chosen cell on the five nearest quiet seconds out of every quiet second of the half (the verifier's pool), so that it is seen whether the mark is needed.

## Chosen
Named now: **the stop 1 push, O1.** It goes to new days if its $ a lot stands above 0, wider band at 95 %, p by Holm over the six. Another cell takes its place only if it passes the same and its mean over SD of the daily $ is above the named one's with the paired band off zero, blocks of 3 days. If several cells pass the test against the named one, the one with the largest mean over SD. If the named one fails and others pass: the narrowest stop among them, and at one stop O1 before O2. p = twice the share of draws at or under 0, the larger of the two bands' (3-day blocks, coin-days), 4 000 draws, seed 1. None: said so, nothing goes to new days.

What it can see (model, critic): above zero from about 1.1 $ a lot in 80 of 100; which of the six is better, only a difference of 0.64 in the mean over SD of the daily $ (the measured form has 1.05). No ban on falls of the whole market: the idea comes from the closed half, and the open half says the opposite.

The rows and the push were found on these lots: on the other half the fine step kept 0.8 of its size. The number that goes to new days is written as «seen X, expected at most 0.8 X».

## Beside the live strategy
One deposit of 500 $ for both, the live strategy first. The live side is each of the four grids of cell 3404 from its stored lots, the four sums divided by 4. No wave lot opens while a live lot is open; a wave lot leaves by the book when a live lot fills. This page starts no engine: the live lots lost and the wave lots that stood while a live order rested are only counted, and the sum of both is called an upper edge. The wave's path is walked four times, once beside each grid, on the 40 open days alone, and the four sums are divided by 4. A live fill is known 4 ms after it and the wave lot leaves by the book 4 ms later: for these 8 ms both stand, counted. A live lot is «lost» when its order was sent or rested while a wave lot stood; it stays in the sum, therefore the upper edge. $, the furthest fall and Sharpe of both together against the live one alone; the correlation of the days.

Drop basis: as `mark-fade-draft.md`; the fine step is a list, the rest is printed. Tries: 6 (Holm on the open half, one cell named beforehand), about 180 cells of the study before it, 7 of them the third critic's.
