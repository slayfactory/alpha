# TK-1125 validation A: how the written rules were read (written before any stored lot was opened, 27.12.2026)

Read: `spec-v7-draft.md`, `assembly.md` (whole page, its result tables too), the assembly critic § 7, «The quote at the arrival» of `bounce-grid.md`, `risk-set.md`, `long-line.md`, `stop-slip.md`, the header text and reader of `src/breakout/store.rs`. Not blind to: two search lines that quoted other reviews (the MACD bars are carried forward through empty buckets; «the colour breaks» = a cross to our side on a later bar, then the first weaker bar) and the first trade of the site's list (DFUSDT, entry and exit), printed while looking for the format of the file.

| # | hole: the rules do not say | my reading |
|---|---|---|
| 1 | which price move is «the blow» of the stop: the trigger's price 1 s before, or the largest 1-s move | the trigger's reference (the last print at or before 1 s ago) to the extreme at the send |
| 2 | how the price 0.05 % short is rounded to the step | towards the extreme |
| 3 | what the price step is (exchange's or observed) and which price of the day before it is set against | common divisor of the day's price moves in the store; the last print of the day before; the order is rounded by the step of its own day |
| 4 | the first day of a range (the day before is closed) | the day's own step and first print; the still window is missing there, so no line; the day is left out of the sums |
| 5 | whether the arrival's own ms belongs before or after the arrival | after: the refusal looks at prints before that ms, the fill from that ms on |
| 6 | when the 1 s ends: at the robot or at the book | the robot cancels at blow + 1 000 ms, the order leaves the book one flight later; no send after the second |
| 7 | whether sends stop with the life, and the life's MACD of version 1: from which bar, whose colour | sends stop with it; the colour of our side, bars from the blow on |
| 8 | the fill's aggressor | any print strictly beyond |
| 9 | is the cap of the size cut from the first touch or the fill | from the first print at our price or beyond after the arrival, 1 s, all prints |
| 10 | does the 5 $ hold the fees | no: size = 5 / (stop distance / order price), 500 $ at most |
| 11 | the stop: from the extreme or from our own price; rounded or not | from our own price, not rounded; fires at a print at or beyond it |
| 12 | «awake at once» against the one clock of `stop-slip.md` | one clock: prints from fill + 4 ms on; a price already beyond at the news waits for the next print (the page says that is how it is stored) |
| 13 | the four grids 0 / 250 / 500 / 750: 250 ms of a 0.25-s bar is the same bar | grid 0, bars on the whole quarter second of UTC |
| 14 | the MACD's start and whether an entry's own bar can hold the cross | averages warmed 20 min; a bar closing at or after fill + 4 ms can |
| 15 | 100 ms of the limit at the stop: from the crossing or from its arrival | from its arrival; then 4 ms more for the market order |
| 16 | what stands on the book at the arrival, without a book | the next print of our side's takers at the limit or better within the 100 ms takes the rest whole |
| 17 | the size by the book needs a book | left out of the blind run (full size); joined after |
| 18 | the still line: «within 10 %» of what, minutes without prints, a short history | max / min - 1 <= 10 % over the last prints of the minutes that have one; the tape must reach back past the window |
| 19 | a second lot of the coin while one is open | allowed |
| 20 | a lot that does not fit the 500 $ | dropped whole |
| 21 | refused, then a new extreme | after the news one flight later: at once if the last print is still 2 % back from the extreme so far, else at the next bounce |
