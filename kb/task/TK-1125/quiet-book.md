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

**Amendment 2 (26.12, 12:49 by the PC's clock), on the coordinator's word after H-597's verifier (`tk1125-verifier-2026-12-26-quiet-falls.md`, 9fd9f2a53).** **Read before it:** the named row by the last message known at the arrival, cut (amendment 1): -0.140 R [-0.222 .. -0.055]; uncut +0.588. So what follows is not blind to that. **Named price now: the first book message after the order's arrival** (by its transaction time, as the verifier's reader). Reason: on 1 - 10 November, against best quotes with their own ms, the next message is 0.01 R from the quote, the last one 0.49 R too kind, all on the stops. The last message, cut and uncut, stays as rows beside. No quotes exist for these days.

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

## Result (26.12; seen days; measured unless marked)

**No: the named row is not above zero, -0.083 R a lot [-0.167 .. +0.002] on 1 544 lots** (next book message). The way is there (+0.172 R, the rises' +0.027) and the way out takes it: exit cost 0.080, stop slip 0.128, fees 0.047.
**Read first:** -0.140 R (last message, cut); the next-message price and the two new entries were named after it.

Tables: `quiet-book/quiet-book-read.md`; the check: `quiet-book/quiet-book-gate.md`; the earlier reading: `quiet-book/quiet-book-read-cut.md`; lots and books: srv `/data/tk1125/quiet-book/` (`lots.tsv`, `books2/`).

**The check on live's 1 461 orders** (stored 857.3 $): next message 927.4 $, +0.038 R a lot [-0.011 .. +0.092], stops +0.082, colour exits +0.002, no lot without a book. Last message cut: +0.001. As frozen first: +0.631. So on stops the named price is, if anything, kind.

| named lot by the price of the way out | falls, R a lot | rises |
|---|---|---|
| next message (named) | -0.083 [-0.167 .. +0.002] | -0.325 [-0.419 .. -0.225] |
| last message, cut by the prints | -0.140 [-0.222 .. -0.055] | -0.328 |
| last message, as frozen (fails the check) | +0.588 [+0.516 .. +0.664] | +0.273 |

Beside (next message): October +0.128 [+0.012 .. +0.245], November -0.085, December -0.284; without the best 3 coins or the best day -0.107. The other way too: without the worst evening, 4 December (315 of 1 544 lots, -0.52 R each), the row is +0.028 [-0.089 .. +0.124]. By whole days, not coin-days, it is -0.083 [-0.254 .. +0.101]: not told from zero, no proven loss (verifier). Also: fine step +0.035 [-0.177 .. +0.256]; flight 5 / 6 ms -0.084 / -0.086. Every way out of the extreme's lots is within 0.08 R of zero; half size, take half back, +0.053 [-0.017 .. +0.127] is the highest. The lot is larger than the best level in 84 of 100, than the $ within 1 % of it in 5.

**Entries** (quiet falls; live's way out; way = book mid from + 8 ms to + 10 s, bps):

| entry | filled, of 100 | way of the filled | of the not filled | R a lot |
|---|---|---|---|---|
| limit at the extreme | 32 | -36 | +56 | -0.083 [-0.167 .. +0.002] |
| limit at the touch | 41 | -11 | +52 | -0.077 [-0.138 .. -0.016] |
| post-only at the quote | 84 | +19 | +70 | -0.002 [-0.036 .. +0.030] |
| market | 97 | +25 | +83 (107 moments) | -0.172 [-0.199 .. -0.144] (entry over the quote's mid 0.122) |

The quote entry takes most of the way and pays nothing: zero. Rises by it: -0.121. Its price looks up to one message ahead (15 ms at the half), so it is an upper bound. With our side's last print in place of the quote (known at the send) 61 of 100 are filled and a lot pays -0.026 [-0.110 .. +0.056]. On 1 - 10 November (414 falls), by the best quotes with their own ms, +0.084 a lot becomes +0.015; the look-ahead is 0.054 R a moment [-0.005 .. +0.119] (verifier).

**One 500 $ deposit, one price (next message):** live alone +927.4 $ (185 %, largest fall 46, 365 trades, won 58); with the named falls +530.0 $ (fall 379); with the quote falls +1 005.2 $ (201 %, fall 167, 3 790, 54); with market falls -1 247 $. The named falls alone -413.4 $ (fall 635, won 41, worst -33.6); the quote falls alone +176.9 $ (fall 359). The +78 $ over live alone is the look-ahead: with the last print the same deposit makes +769 $ (fall 334), 158 $ less than live alone; the quote falls alone -64 $ (verifier).

**Attack.** Not filled: the two resting limits fill the falls that go on (table). Queue: a fill asks a print strictly through. One coin or evening: largest coin-day 0.8 of 100 lots. Without a book: 4 named lots of 1 548, counted apart. 196 rows and 11 deposit rows read.

**A candidate only, not a word.** Post-only at the quote with a limit way back: half size, take half back +0.035 [+0.009 .. +0.064] on 4 049 falls (rises -0.036); fine step, limit after 10 s +0.082 [+0.003 .. +0.174] on 482 (rises -0.006). Each is one of 196 rows, as many as chance gives (model), and carries the quote's look-ahead: it needs a price taken from what we knew, named before other days.
Half size, take half back: with the last print +0.043 [+0.001 .. +0.080] (rises -0.069), so the look-ahead does not make it; but October +0.089, November +0.047, December -0.010, without the best five days +0.013. The best of 144 rows is as good by chance in 10 of 100 (model). Fine step with a limit after 10 s: on 1 - 10 November, days this page left out, -0.021 [-0.107 .. +0.079] on 104 lots, by the quote known at the send -0.006; as good by chance in 23 of 100: dropped from the candidates (verifier).

**Deviations.** (1) Amendment 1 after the check failed, amendment 2 after -0.140 and +0.588 were read. (2) Fetched three times, 22.1 + 22.1 + 30.6 = 74.8 GB against the 45 of the brief; the books are on disk (78 MB). (3) Hours were fetched coin by coin, not set by set; no run hit its cap. (4) The «24 h $ thirds of all coins»: the third one is empty, a quiet coin is under 56 M $.
