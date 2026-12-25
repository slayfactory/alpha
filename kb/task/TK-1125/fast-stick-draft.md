# TK-1125 / H-568: against a fast stick at once (page, stopped before any $)

**STOPPED 25.12 before any $ (critic), by its own gate: 4 ms after t the side we hit is 1 % and more back in 67 of 100 fast sticks (1.8 % at the middle), in 64 some print of either side has already been 2 % back (at the price we hit: in 46). No lot was opened. The live rule already answers 921 of the 987.** Record: `docs/research/reviews/tk1125-critic-2026-12-25-fast-stick.md`. The bounded order (last section) was read once on the closed half: **the word is no** - of the fast sticks whose price still stands 38.6 of 100 go on (339), of the slow ones 48.2 (714): - 9.5 points where 10 were asked, by blocks [- 15.9; - 1.3], by coin-days [- 16.3; - 3.3], October - 13.3, November - 3.7, December - 16.4. By any print, printed beside and not the word: 34.8 against 45.2. A true 10 is missed at least 5 times in 10 on this many blows, so it is not a «nothing there». Put away: on new days a row, no new bar and no new cut; the halves are not joined.

Owner: «как взять палку ближе к ее концу, иссяканию ее инерции» · «надо как то придумать чтобы не втыкаться посередине палки если она еще летит» · «если 5 стоп, тогда должна быть минимум 5 прибыль, а желатеьно соотношение 1к1.5 или 1к2 или даже 1к3» · «таймер мне совсем не нравится» · «только если пробуешь не упарывайся жестко. сначала мвп собирай».

**Row.** Vessel «wins», the way in. **Thesis.** See: a price that goes from 2.5 to 5 % in under 100 ms (t0 is the ms at 2.5 %, not the start of the stick; critic). Do: stand against it at once, without waiting for a bounce of 2 %. Why: one sweep has emptied the book, and nobody has changed his mind about the price; a stick that needs longer has its buyers or sellers still coming. **If it is false,** a lot against a fast stick at once earns no more than one against a slow stick, or the price is already back when our order arrives.

## Where it comes from (seen, so no blind check on these blows)
H-566's count, a side row found after looking, open half, 1 810 blows: from the first print 5 % away, 1 % further comes before 2 % back in 24.4 of 100 fast sticks (987) and in 48.1 of slow ones (823); by month 21.7 / 48.4, 27.1 / 47.9, 28.2 / 47.6. No money, no delay, no price at which one could stand.

## Already read, not repeated
- **On the live lots the speed says little:** a doubling of the time from half of the blow to the send costs 0.006 R on every contract [-0.028; +0.020], 0.045 on the fine step, 0.011 with the rush held (H-510, dropped); the length of the stick moves the share of stops by - 4.2 points [-11.7; +2.1] (H-541). The live lot is hit only when the price comes back to its extreme after a bounce of 2 %: by then the fast stick's word is used up. So this page asks **before** the bounce.
- Market entry when the stick stalls for 20 - 500 ms: - 213 ... + 424 $, worse than the order at the extreme (H-479); fast and slow together, and later.
- A bounce of 1 % in place of 2 %: - 1 R of 214 (PS-1508); 3 %: - 50 R.
- Against the mark's wave by market: H-549 «кандидат». Its lots and these are counted for the overlap.

## Object
Blows of `marks25.tsv` (3 970, every contract, 1 October - 18 December 2026), less the 176 under the exchange's ban, LYNUSDT out. t0 = the stick's first print there; t = the first print 5 % from `ref`. **Fast** = t - t0 under 100 ms (the cut of the side row, not moved; 10, 30, 300 ms are rows). First check, blind: t0 and `ref` use no print later than t; if they do, the reader takes the last print at least 1 s old as the live detector does, and both counts are given.

**Cut.** Open half = the mark study's blocks. The closed half was opened for lots against the wave (H-549 and after), never for the speed of a stick. The word is read on the open half; the closed half is read **once**, only if the word is a yes, for the named cell alone, and is called «seen for other lots», not new days. New days need the owner's word (В-358).

## The lot
- Sent at the end of the ms t, arrives + 4 ms, **market**. Price = the first print at or after the arrival that hits the side we hit (against a rise: a sell print); if none comes within 50 ms, the lot stays, takes the first one after, and is counted apart. A row by the vendor's book for the lots whose coin-hour is stored.
- Stop: a quarter of the way from `ref` to the extreme known at the arrival, 0.3 - 5 %, from the entry, 4 ms, own side's price, as the live engine does it.
- Way out: the live one, MACD 12/104/42 on closed bars of 0.25 s after a cross in our favour (`looks/src/markevent/fade/trade/colour.rs`; its gate against cell 3404 is passed, run again).
- 5 $ at the stop, 500 $ at most; market 0.035 % both ways; 60 s quiet per coin and side; each lot alone. R = net / 5 $.

## Counted first (may stop the page)
1. How many fast and slow blows, coins, days.
2. **Is the price still there:** entry price against the extreme at t, in % of the price, 10 / 50 / 90 of 100, for 4, 2, 8, 16, 60 ms. If at 4 ms the price has come back by more than 1 % (half of the 2 % that the side row counts) in more than half of the fast blows, the trade is not to be had by us: said, no money is opened, only this table and the same table for an order at the extreme.
3. The difference in R a lot seen at 80 of 100, from the lots' spread alone.

## The word (one)
**«Against a fast stick at once earns»**: net R a lot of the fast blows on the open half above 0, 95 % band by 3-day blocks and by coin-days, the wider; and at least + 0.10 R (a smaller one does not pay for a mistake of 1 ms). Beside it, needed for the thesis but no second word: fast less slow, with its band.

## Rows without a word
Slow ones; the cut at 10 / 30 / 300 ms; delay 2 / 8 / 16 / 60 ms; the fine step (under 0.01 %) alone and the rest; long / short; by month; without the largest coin and day; a stop at half of the blow at 5 $ of risk; out at 1 R and 2 R by a limit in place of the colour; a **limit order at the extreme known at t** (post-only, 4 ms, life by the live MACD) in place of the market one: how many are hit, R a lot; stored cells of PS-1508 with a bounce of 1 / 2 / 3 % (1707 / 1700 / 1708) split by fast and slow: does a fast stick want a smaller bounce, a slow one a larger. Overlap with the live lots and H-549's. МПП and МПУ, won of 100, plus over minus; $ and % of the 500 $ deposit, furthest fall, with live beside and at an equal fall.

## Traps named beforehand
- «1 % further before 2 % back» is asymmetric and starts at the extreme; within one ms prints jump between bids and offers, and a «2 % back» can be one print. The lot's own price is the answer to that, not the share.
- A fast stick is a thin coin: 500 $ against a swept book may move it. The row by the book.
- The size of the blow known only at its end enters nothing here.
- The first print after the arrival may be our own competitor's: every ms counts, hence the row of delays.

Drop basis: the ban, LYNUSDT, blows without a print 5 % away on the tape (16 of the open half); counted with their cause. Tries: 1 word, about 25 rows; the lead itself came after about 40 comparisons of H-566.

## The bounded order (critic's text 3, fixed here before the closed half is read)
At the end of the ms t an order at the extreme known at t less 1 % (against a rise; mirrored in a fall), filled at once or not at all, arrives + 4 ms. **Open half, seen:** filled after 321 of 987 fast sticks, 0.03 % from the extreme at the middle, the price still there at 8 ms in 91 of 100; of them 38.0 of 100 go on, of the slow ones by the same rule 50.6: - 12.6 points [- 19.6; - 3.8], by month - 19.5 / - 6.0 / - 3.3.

**On the closed half, once, prices only** (blocks 4, 7, 9, 13 - 16, 18 - 20, 22, 24, 25; the ban and LYNUSDT out): of the fast sticks so filled, how many make 1 % on before 2 % back, by the stick's own takers, against the slow ones by the same rule. **«The fast stick that still stands turns»** = at least 10 points fewer, the band (blocks and coin-days, the wider) under 0, and fewer in each month. Yes: a page with money for new days. Anything else: put away. Printed with it: the number of blows on each side, by month; the difference the data see at 80 of 100, said before the word; the share for a walk without drift (the same label on the same tapes from quiet seconds is not asked). Reader: `fast-stick-critic/fast.rs` as committed, no line of the label changed. No lot, no $, no exit is opened on that half. Tries: 1 word, no rows.
