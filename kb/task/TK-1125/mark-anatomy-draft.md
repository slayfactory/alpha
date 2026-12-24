# TK-1125 / H-544: the anatomy of the wave (the first look at prices around the mark's row)

Owner, 24.12.2026: «оч сильно изучи марк. поверхностные выводы ложно положителные ложноотрицательные не нужны. нужно прям исследование» · «как взять палку ближе к ее концу, иссяканию ее инерции».

**Question.** What does the futures' price do from 1 s before to 60 s after a printed row of the mark: by the size of the row, foretold or not, wave after wave. **Descriptive: no order, no fee, no money.** The open half of the days only (`mark-study.md` § 3, blocks 1, 2, 3, 5, 6, 8, 10, 11, 12, 17, 21, 23, 26, 27); the closed half is not printed, not summed, not looked at.

**Row.** Gauge for «wins» and «stops». **Thesis.** See: a row of the mark that moved. Do: nothing yet. Why: the exchange throws people out 50 - 250 ms after the row; if these forced orders push the price, the path has a step there that no other second has, and where the push ends a part of it is given back. If it is false, the path around a moved row is the path of any second of the same blow with the same gap and the same speed.

## What is read
- **Rows:** every printed row of the stored hours and of the 5 026 fetched coin-hours, 1 October - 18 December, LYNUSDT and the last half hour before a delisting out. In a blow of 5 % (from its first 1 % to 60 s after its last extreme) and outside of blows apart. Size in the row's own way: under 0.05 %, 0.05 - 0.3, 0.3 - 1, 1 - 2.9, the cap.
- **The path:** the last print of the futures at - 1 000, - 500, - 250, - 100, - 1 ms, + 50, 100, 150, 200, 250, 300, 500, 1 000 ms, + 2, 5, 10, 30, 60 s, in % of the last print before the stamp, **in the way of the row** (plus = on, minus = back); the same by the prints of buyers alone and of sellers alone; the furthest point each way by + 1 s and by + 10 s.
- **By:** size; the next row foretold on / nothing owed / back (`back.rs`); which row of the run (first, second, later); thirds of the gap futures / index at the stamp; rise / fall. Beside: the index alone (the futures went under 1 % that way in 10 s) or with them; our futures' weight in the index 0 / above 0 / unknown; the first second of the minute left out.
- **As a slope:** the step from the last print before the stamp to + 250 ms, less the same second's step from - 250 ms to it, against the size of the row, rows of 0.3 % and more, pairs inside a blow (this second against the nearest quiet second of the same blow).
- **The debt:** index x last ratio against the mark (rows «on»): how far the mark went on in the next 1, 2, 3 rows, and the price with it.

## The four controls (each table stands beside its own four)
1. The drawn zero: inside every blow the labels «size» and «foretold» dealt anew among the seconds of the same age since its start (0 - 2, 2 - 5, 5 - 10, 10 - 60 s), 1 000 times; the largest of all horizons of a draw is kept, so ten horizons are one test.
2. The gap: quiet rows (under 0.05 %) of the same blows in the same third of the gap futures / index.
3. The speed: quiet rows in the same third of the futures' move of the last second.
4. The clock: the same rows with the stamp moved by + 500 ms.

## Words (three, `mark-study.md` § 4)
- **«The wave pushes»:** the step from - 1 ms to + 250 ms in the row's way, rows of 1 % and more in a blow, above the drawn zero (largest of all horizons, 95 %) and above the quiet rows inside the gap cells and the speed cells, the wider band of 3-day blocks and coin-days off zero; on the moved clock it is gone.
- **«The push is given back»:** the mean from + 250 ms to the furthest of + 500 ms, 1, 2, 5, 10, 30, 60 s is against the row, by the same four.
- Each of the two: yes / no (the upper edge of the band under 0.049 %) / not decidable, sees X %. Without the largest coin and the largest day, and with one vote a coin-day, beside it.
- What it opens: a way back opens T2 and T4, a push after + 99 ms opens T1, neither opens none of them in this form. The frozen rule for the closed half is written only after this page is read and goes there once.

## Printed before the path is opened
Counts of rows, coins, coin-days in every cell on both halves (counts only on the closed one); the spread of the drawn zero at every horizon and from it the smallest mean each table sees in 80 of 100; three rows by hand.

Tries: two words on the open half. Every other look at the open half goes into the ledger (`mark-study.md` § 6), empty ones too.

## Drop basis
| condition | whose | formula | checked as a detector | removes |
|---|---|---|---|---|
| LYNUSDT | his (В-356) | by name | not needed | rejects |
| last half hour before a delisting | the exchange's | its notice, as in H-537 | H-537 | counted |
| mark over 15 % off the index and not at the cap; rows over 1.5 s apart | ours | `told.rs` | critic, 31 of 779 blows | counted |
| a second with no print of the futures in the last 1 s before the stamp | ours | the tape | blind count | counted, beside |
| the closed half | ours | the block list | not needed | printed as counts only |
