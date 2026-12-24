# TK-1125 / H-549, step 2: against the mark's wave as a trade (open half only)

Owner: «таймер мне совсем не нравится» · «если 5 стоп, тогда должна быть минимум 5 прибыль» · «высокий стоп это попытка взлома системы, не зная что такое баланс и "сообщающиеся сосуды" как риск ревард» · «500 одна лимитка» · «сначала мвп собирай».

Written after the two critics of 25.12 (`docs/research/reviews/tk1125-critic-2026-12-25-mark-protocol.md`, `tk1125-critic-2026-12-25-spec-mark-calibration.md` § 5). It runs only if step 1 (`mark-fade-book-draft.md`) leaves a lot above 0 by the book.

**Open half only. The closed half is spent: the chosen cell gets its word on new days** (`В-358`, on the owner's word), nowhere else.

**Thesis.** See: the push behind a row of the mark. Do: stand against it when the wave has passed, leave where it is given back. Why: the forced orders are through. **Dead when** the price goes on beyond the push by more than its own noise. **Done when** the price is back at the last print before the stamp.

## The way in
Rows, the two price conditions, one lot a coin: rule 1 with its amendment. Market at + 250 ms by the book, sent at + 246. **List: the fine step** (the live strategy's own list, not picked here); the rest of the coins is a row beside.

## Six cells, nothing else
Push = from the last print before the stamp to the furthest print up to the send (+ 246 ms).

| the stop beyond the extreme | from the entry at the middle (measured, critic) |
|---|---|
| 1/2 push | 0.44 % |
| 1 push | 0.76 % |
| 2 pushes | 1.41 % |

| the way out | |
|---|---|
| O1 | a limit at the last print before the stamp, filled by a strict pass, standing until O2's break; at the break it is taken back and the lot leaves by market. Which lots «never get there» is not known beforehand |
| O2 | the live strategy's own way out, MACD 12/104/42 on closed bars of 0.25 s, market by the book |

The stop is a market order by the book 4 ms after the touch, never at the line. No clock takes a lot out; how many stand longer than 60 s, 10 min, 1 h is printed. Size 500 $, less when the stop would cost over 5 $.

## What is printed, for each cell
In $ of a 500 $ deposit and % of it: lots, a day; won of 100; plus over minus; by month; the furthest fall; Sharpe by days; $ at an equal furthest fall; МПУ and МПП (10 / 50 / 90 of 100); the worst lot and day; the most lots at once. Buy / sell / all; without the largest coin and the largest day; bands by 3-day blocks and coin-days, the wider.

Beside, rows without a word: the measured form itself (no stop, out at + 10 s), so that the price of the stop is seen; in at + 300, 400, 500 ms; 8 and more other coins with a lot the same way within 60 s, and alone; a live lot of the same coin and side already open at our way in, or not (one that comes later is hindsight and a row apart); the rest of the coins.

**Chosen:** the cell with the largest mean over SD of the daily $, paired against its neighbours, the fall beside; only if its $ a lot stands above 0 with the wider band at 95 %, p by Holm over the six, and a neighbour has the same sign. None: said so, nothing goes to new days. No ban on falls of the whole market: the idea comes from the closed half, and the open half says the opposite.

## Beside the live strategy
One deposit of 500 $ for both. A wave lot takes all of it, so the order is written now: the live strategy's order goes first; a wave lot is not opened while a live lot is open, and is closed by the book when a live order fills. $, the furthest fall and Sharpe of both together against the live one alone (cell 3404); the correlation of the days.

Drop basis: as `mark-fade-draft.md`; the fine step is a list, the rest is printed. Tries: 6 (Holm on the open half, one choice), about 170 cells of the study before it.
