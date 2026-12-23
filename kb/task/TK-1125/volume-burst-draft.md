# TK-1125 / H-531: the burst of volume - is the stick still fed when our order is hit, and how large is it for this coin (a look)

Owner, 23.12.2026: «также мне кажется можно что то поделать со всплеском объёма». Beside, on the pauses: «а что там по поводу задержек? ты составил нормальную гипотезу?».

**Why now.** 42 pauses by the clock lost to the live rule (H-528: the best 860 $ at a drawdown of 88 $ against 1 009 $ at 52 $; every pause of 8 ms and more under 230 $; not verified). The money is in the hits of the same burst: signal to fill up to 20 ms 208 lots +164.6 R, later 198 lots +37 R. A clock does not see the burst, the volume does.

**Row.** Vessels «small-minuses» and «wins». **Thesis.** See: the $ of the stick's side die out while our order still waits, or the whole stick was made by little money for this coin. Do: take the order back / do not send. Why: a hit inside the burst is the end of a hole in the book; a hit after it is new money that came back for the extreme.

**Known, not asked again:** $ of the blow beside the book within 2 % +0.19 R a tenfold (H-505, «не ясно», p 0.06 - 0.20 by the strict counts); $ of the blow over the day's volume: no line; prints per ms after the extreme as feature 11 of the second model (H-495, no word); time from half of the way to the extreme: dropped as a scale (H-510); after the fill nothing tells the quick stops (PS-1528).

## Marks (stored prints, four grids of cell 1504, no engine run)
The stick = the prints from the first one beyond half of the way (from the reference to the extreme) up to the extreme; its side = the aggressors who push it; `rate` = $ of that side in the stick over its length in ms (at least 1 ms).
1. `alive` (the mark of the order that waits): $ of the stick's side in the last D ms before the moment T, over D x `rate`; D = the length of the stick, at least 10 ms; T = the fill less 4 ms (the cancel's flight: later nobody can take the order back). A fill within 4 ms of the order's arrival is a class of its own, `at once`.
2. `burst` (the mark of the coin's norm, known at the send): $ of the stick's side in the whole blow up to the send, over the mean $ a minute of the hour before the blow, both sides, log10.
3. Rows beside: `back` = $ of the other side since the extreme over $ of the stick (who answers); the same `alive` by the count of prints; `peak past` = the largest 10 ms by $ lies before / at the extreme.

## Order of work
1. Blind, no R: lots with a mark, classes, coins, rank correlation of `alive` with the time from signal to fill, of `burst` with the $ of the blow, the depth, the day volume; look-ahead check (latest print read against T and the send). Push, send me the line, go on.
2. R of the lots at our own side's price with the mended exits, fine step first, every contract beside; long / short / all:
   - by thirds of each mark: lots, R a lot with the band (3-day blocks, 4 000 draws, seed 1), won, plus / minus, МПП / МПУ, stopped within 1 s;
   - `alive` beside the log of the time from signal to fill, both in one line: does the volume say more than the clock? The same the other way round;
   - the orders sent and not filled by class of `alive` at the end of their life, count only.
3. After the fact, nothing replaces a dropped lot: the $ and drawdown of one 500 $ deposit when the order is taken back at the first moment `alive` falls under 0.5, 0.2, 0.1, 0.05, 0; beside the live rule, at its drawdown too, and beside the clock of 20 ms (829 $ at 30 $).
4. Five lots a class by hand beside the tape.
**Reading.** Rows, no word: seen days, two marks, five borders = 7 tries, said beside every best. `alive` goes to an engine run only if it orders R beside the clock with the band off zero, on both halves of the days. Refuted if beside the clock nothing is left.
Drop basis: LYNUSDT, the owner's word.
