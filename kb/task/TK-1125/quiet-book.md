# TK-1125 / H-598: the quiet falls' way out through their own book

Owner: «мы щас ищем взлом для вот этой стратегии где купить в конце палки так чтобы ебало себе не сломать если что» ·
«поверхностные выводы ложно положительные ложноотрицательные не нужны» · «проверь еще с ебаным шагом цены монеты».

**Frozen before any book price is read.** Follows `quiet-falls.md` (H-597), same seen days: a candidate, never a proof.

## Thesis
The way back of a quiet coin's fall (+33 bps in ten seconds) is large enough to pay a real way out through its own thin book, if the way out does not have to cross it.

## Object
The fills of H-597, unchanged: on the quiet falls the named limit at the extreme (1 548) and the limit at the touch (1 948); as the control the same two on the quiet rises of the same coins (1 320, 1 750). Days: 1 October - 18 December 2026 without 1 - 10 November. Nothing after 18 December. Entries, stop triggers, colour turns and through-prints are the tape's, as in H-597.

## Book and prices
- Vendor `orderbook` hour, rebuilt message by message (a snapshot clears; a level of zero size goes). **Clock: the exchange's event time + 3.3 ms**: the book at a moment is that of the messages whose event time + 3.3 ms is at or before it.
- **A market way out** (live's colour, a clock, the stop) walks the other side with the lot's whole size, on the last book known at decision + 4 ms. Size past the last level takes its price.
- **A limit way out** fills, whole, only by a print strictly through its price; unfilled at its end it goes to the market through the book. A post-only order that the book at its arrival would cross does not stand.
- Fees: maker 1.4, taker 3.5 bps.
- A lot whose hour the vendor lacks, or whose moment is before the hour's first snapshot, is **without a book**: counted apart, never dropped from the count. At most 45 GB fetched, in this order: live's orders, quiet falls, rises; lots past the cap count as without a book.

## The check of the reader, before the named row is read
Live's own 1 461 stored filled orders of these days (fine step), live's way out by this book price, against their stored book price (857 $, four grids / 4), lot by lot. H-597's tape price was +0.193 R a lot over it. **It must close to about zero** (within 0.05 R a lot); if not, the cause is named on this page before the named row is read.

**Amendment 1, after the check below and before the named row is read.** The check failed on the stops by the rule above: live's 666 stop exits came out +286.9 $ against the stored -844.9 $ (+1.38 R a lot), its 795 colour exits matched (+0.006 R). Cause: the vendor's book is a 100 ms file, older than the move; at a stop it still shows bids the prints have already passed. **Rule:** a market way out walks that book with the levels beyond the last print of its own side, newer than the book and at or before the arrival, gone (the stored figures' own cut, `docs/research/reviews/tk1125-verifier-2026-12-22-stale-book.md`); size past the last level takes its price, and with no level left the whole takes that print. Every table uses it; the named row by the frozen rule stands beside it. The whole check is rerun.

**Amendment 2 (26.12, about 12:55 by the PC's clock), on the coordinator's word after H-597's verifier (`tk1125-verifier-2026-12-26-quiet-falls.md`, 9fd9f2a53).** **Read before it:** the named row by the last message known at the arrival, cut (amendment 1): -0.140 R [-0.222 .. -0.055]; uncut +0.588. So what follows is not blind to that. **Named price now: the first book message after the order's arrival** (by its transaction time, as the verifier's reader). Reason: on 1 - 10 November, against best quotes with their own ms, the next message is 0.01 R from the quote, the last one 0.49 R too kind, all on the stops. The last message, cut and uncut, stays as rows beside. No quotes exist for these days.

**Two entries added, named before they are read**, on every quiet moment (4 800 falls, 4 129 rises), with the same ways out and the named stop (a quarter of the way beyond the extreme):
- **Post-only at the quote:** at our side's best quote of the moment (the first message after it: a look-ahead of up to one message on the price, 15 ms at the half), 4 ms of flight, moved after the quote once at most (at + 100 ms), cancelled 1 s after the send; a post-only that the book at its arrival would cross does not stand; filled only by a print strictly through. Size by 5 $ at the stop, at most 500 $.
- **Market:** the whole size through the other side at the arrival, taker fee: the upper cost.
For all four entries: share filled, and the way of the filled and of the not filled apart (mid from + 8 ms to + 10 s, by the book and by the tape).

The 45 GB cap cannot hold this: the next message and the new moments need the hours again (44.2 GB spent before). This run has its own cap of 60 GB; the books are kept on disk.

## Named row
The limit at the extreme on the quiet falls, live's way out (mean of the four grids), whole size through the book: **R a lot above zero with its 95 % band by coin-days.**

**Power (model):** H-597's band on these 1 548 lots gives a standard error of 0.043 R; with slips perhaps 0.05: at 80 % power 0.14 R is told from zero. The tape said +0.194; with the gap seen on live's lots taken off, about 0.00 is expected.

## Beside, named now, no word
1. Ways out: live's; a post-only order on the far side's best quote (the book's) 10 s / 60 s after the fill, 10 s to fill, then the market; a take by a limit resting from the fill (it stands from fill + 8 ms) at a quarter / a half / the whole of the way back from the extreme to the stick's start, with the stop, the market at 60 s.
2. All of them with the whole size and with half of it (R by the lot's own risk, 5 $ or 2.5 $).
3. The limit at the touch with the same ways out; the rises beside every row.
4. Each money row prints **way**, **exit cost**, **stop slip** and **fees** apart: R = way - cost - slip - fees. Not stopped: way = our price to the book's mid when the way out was decided, cost = that mid to the price got. Stopped: way = our price to the stop's level, slip = that level to the price got. A take filled: way = our price to the take.
5. Shares of lots whose size is more than the best level of the side hit, and more than the $ within 1 % of that best.

## Rows
Fine / coarse; months; thirds of the 24 h $ (all coins' borders of H-597: 13 566 862 and 145 891 879); hours in four; without the 3 best coins; without the best day; exit flight 5 and 6 ms (the named way out). One 500 $ deposit by the book price: live alone; with these lots beside; the lots alone. $ and %, largest fall, trades, won, worst lot.

## Attack, named
Refused and unfilled entries; the queue at the touch (a through-print is asked, so the queue ahead is spent); one coin or one evening; lots without a book; the count of rows read.

## Result (26.12; seen days, one reading)

**No. The named row is below zero: -0.140 R a lot [-0.222 .. -0.055] on 1 534 lots.** The way is there (+0.165 R, the rises' +0.030) and the way out takes it all: exit cost 0.088, stop slip 0.170, fees 0.047. With the stop slip set to zero the same row is +0.030 R, not told from zero (arithmetic on the row's own parts). Tables: `quiet-book/quiet-book-read.md`; the check: `quiet-book/quiet-book-gate.md`; lots and books: srv `/data/tk1125/quiet-book/`.

- **The check of the reader (measured):** live's 1 461 orders, 861.7 $ against the stored 859.4 $ on the 1 443 with a book, +0.001 R a lot [-0.010 .. +0.016]; stops +0.017, colour exits -0.012; 93 of 100 lots within 0.1 R. By the rule frozen first: +0.631 (`quiet-book-gate-first.md`).
- **The verdict hangs on the stop's price.** By the frozen rule (no cut) the named row is +0.588 [+0.516 .. +0.664]: it sells into bids the prints had already passed. The cut is the rule of live's own stored figures; a verifier of 22.12 found it strict (the next book agrees; own side's next prints pay more).
- Rises, the same lot: -0.328 [-0.424 .. -0.234]. Months: October +0.013, November -0.057, December -0.318. Without the best 3 coins -0.172, without the best day -0.157. Flight 5 / 6 ms: -0.137 / -0.139.
- Ways out on all quiet falls, whole size: limit after 10 s -0.091, after 60 s -0.113; take a quarter / half / the whole back -0.069 / -0.036 / -0.071. Half size, take half back, is the nearest to zero: -0.020 [-0.101 .. +0.064]. Limit at the touch, live's way out: -0.116 [-0.175 .. -0.053].
- **Shares:** the lot is larger than the best level in 67 of 100, than the $ within 1 % of it in 4 of 100.
- **One 500 $ deposit:** live alone +861.7 $ (172 %, fall 51, 361 trades, won 56); with the named falls +200.8 $ (40 %, fall 485, 1 530, 43); the named falls alone -672.5 $ (fall 715, won 39, worst lot -44.7).

**Attack.** Fills: 1 548 of 4 800 moments at the extreme, 1 948 at the touch; the rest were refused or not printed through (not split here). Queue: a fill asks a print strictly through. One coin or evening: largest coin-day 0.8 of 100 lots. Without a book: 14 named lots of 1 548 (12 of 1 320 rises), counted apart. 88 money rows and 7 deposit rows read.

**What still stands, a candidate only.** Fine step, limit at the touch: a take a quarter back +0.219 [+0.009 .. +0.465] on 190 lots, limit after 10 s +0.129 [-0.044 .. +0.333]; rises -0.060 / -0.156; coarse -0.105 / -0.101. One of 88 rows: it has to be named before any other days.

**Deviations.** (1) Amendment 1, the print cut, written after the check failed and before the named row. (2) The hours were fetched coin by coin, not set by set; the cap was never reached. (3) Fetched twice, for the check's rerun: 22.1 + 22.1 = 44.2 GB of 45; the books are now on disk (29 MB). (4) The 24 h $ «thirds of all coins»: the third one is empty, a quiet coin is under 56 M $ by its definition.
