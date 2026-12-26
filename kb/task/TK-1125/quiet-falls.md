# TK-1125 / H-597: falls on quiet coins, the way back after the stick

Owner: «мы щас ищем взлом для вот этой стратегии где купить в конце палки так чтобы ебало себе не сломать если что» ·
«я верю что эта механика по разному работает в лонг и в шорт потому что механика шорта и лонга отличается закономерно» ·
«проверь еще с ебаным шагом цены монеты» · «поверхностные выводы ложно положительные ложноотрицательные не нужны».

**Frozen before any outcome of the other days is read.** Seen days (they were read for other levers): a candidate, never a proof.

## Result
**Partly. The way is there (bar 1 met). The money (bar 2) is met by the frozen tape price, and that price overstates by as much as the whole R: on a book price it is not told from zero.** Seen days: a candidate, never a proof. Tables: `quiet-falls/quiet-read.md`; rows: srv `/data/tk1125/quiet-falls/quiet.tsv`.

**Bar 1, way over 10 s, 69 days (measured).** Falls on quiet coins **+32.7 bps [+26.9 .. +38.5]** (4 800 moments, 424 coins, 2 423 coin-days); rises on the same coins +1.3 [-5.5 .. +8.2]; gap **+31.4 [+21.8 .. +41.8]**. Met.
- It weakens by month: October +41 (gap +57), November +37 (+30), **December +23, gap +12 [-4 .. +28], not told from the rises**. December's +12 is that evening: on 4 December the falls went +20, the rises +34. December without it: +24 against 0, gap +24 [+7 .. +42]. The gap does get smaller, by 17 bps in 30 days [3 .. 30] without that day; the falls' own way by 7 [-2 .. +16], not told: it is the rises that went from -16 to +10 (verifier).
- A slope, not a border: thirds of the 24 h $ over all coins, falls +33 / +26 / +8 [-0 .. +16], rises +1 / +6 / +8.
- Step does not decide: fine +38 [+22 .. +54], coarse +32 [+26 .. +38]. Without the best 3 coins +31, without the best day +35. Way thirds +27 / +39 / +32.
- Hours 18 - 24 the rises go back too (+33), no gap there (-5 [-28 .. +18]).

**The two bars are about different falls (verifier).** Where the limit at the extreme fills (1 548), the price went on down: the way of bar 1 is -42 bps [-54 .. -30] there; where it does not fill (3 252) it is +68 [+62 .. +75]. The order takes the falls that did not go back. The way of +33 needs another order.

**Bar 2, the named limit, live's way out (tape price).** R a lot **+0.194 [+0.113 .. +0.281]** on 1 548 fills of 4 800: way +0.439, exit cost 0.198, fees 0.047; rises -0.041 [-0.125 .. +0.052]. Fine +0.171 [-0.043 .. +0.401], coarse +0.197 [+0.111 .. +0.287]. October +0.342, November +0.054 [-0.117 .. +0.240], December +0.113 [-0.030 .. +0.257].
- **It is carried by few lots:** the median lot is -0.18 R, the best 5 of 100 bring 1 560 of the 1 504 $, 7 and 8 October 565 $. By days +0.194 [+0.089 .. +0.307]; without the best five days +0.085 [+0.004 .. +0.153] (verifier).
- **The price's own error:** the same replay on live's 1 461 stored orders pays +0.193 R a lot more than the stored (book) figure: +1 209 $ against +857 $. Taken off the falls it leaves about 0.00 R (model: measured on live's lots, not on these, and no book for the other days was in the brief). On these coins the tape pays more than on live's: 0.26 R a lot [0.21 .. 0.30] against the vendor's book (10 s twin, 875 fills, verifier), so about -0.06 R is left of the +0.194 (model), not 0.00; the 10 s twin itself is -0.135 R [-0.244 .. -0.025] by the book, +0.123 by the tape.
- Beside (no word): out by market after 10 s +0.179, by the limit +0.182 (the limit saves 0.034 of cost and 0.006 of fees and gives 0.037 of way back); after 60 s +0.202 / +0.204. Limit at the touch: 1 948 fills, +0.133 / +0.129 after 10 s, +0.152 / +0.153 after 60 s; fine step there +0.24 .. +0.27 with bands above zero.

**One 500 $ deposit.** As the page froze it, live at its stored price and ours at the tape's (two price models, not to be subtracted): live 857 $ (172 %, fall 52, 365 trades, won 56), with the quiet falls 1 584 $ (317 %, fall 117, 1 531, 47); without the quiet rises 832 $ (166 %, fall 52, 333, 56).
Added after the reading, one price model (tape): live 1 209 $ (242 %, fall 34, won 61) -> with the falls 1 933 $ (387 %, **fall 116**, won 48). At the book price the added +724 $ would be about -400 $ (model, the same 0.193 R on about 1 170 trades).

**Attack.**
- The jump between the sides: by the last print of any side falls +24.5, rises -10.2 (gap +35): the sign does not hang on the mid. On 1 - 10 November the tape read the cell 4.7 bps under the quotes.
- The return that called the moment: the mid at the start already stands 116 bps over the extreme (rises 126); none of it is in the way.
- One coin or evening: the largest coin-day is 0.8 of 100 falls, but one evening is 14 of 100: 4 December, 22 - 24 h UTC, 682 falls and 527 rises. By days instead of coin-days the way is +32.7 [+26.2 .. +40.3], the gap +31.4 [+16.3 .. +48.1] (verifier).
- Rows read: 70 in the two bars; 9 deposit rows.
- The thesis (nobody follows one seller) is not tested by any row: the rows show the side and the dollars, not who sold.

**Next (a direction):** the same 1 548 lots priced at the book (or vendor quotes) before any money is said of them; then the days after 18 December as the only unseen ones.

## Thesis
In a fall on a quiet coin (few dollars traded in the 24 h before) the stick is one seller's order and nobody follows it, so after the first return by a third of the way the price goes on back up for about ten seconds; in a rise there are followers and it does not.

## Where it came from
1 - 10 November 2026, by best quotes, after 1 624 overlapping looks: falls with the 24 h before under 56 M $ +48 bps [+31 .. +64] in 10 s on 416 moments of 126 coins; larger coins +15 / -4; rises on the same coins -2 [-20 .. +15].

## Frozen
- **Days:** 1 October - 18 December 2026 without 1 - 10 November. No day after 18 December is opened (the reader's tape refuses it); nothing of February - July 2026.
- **Sticks:** `/data/tk1125/who-blow/cut2/marks25.tsv`, status ok, LYNUSDT out.
- **Moment:** the first return by a third of the way, way at least 2.5 % (`marks::moments`, kind 3), one a stick. A moment in the last 400 s of 18 December is left out.
- **Quiet coin:** under **55 969 438 $** traded in the 24 h before the stick's start (the measure the border was cut on). The border is not moved. A coin listed inside those 24 h has the $ it traded.
- **Tape's way:** mid = half of (last print of a buying taker + last print of a selling taker), so a jump between the sides is no way. From the calling print's ms + 8 (news 4, flight 4) to the same + 10 s, signed for our side. The return that called the moment is behind the start.
- **Fine step:** under 0.01 % of the price.

## Bar 1, the way
Falls on quiet coins, the other days: way over 10 s **at least +20 bps**, 95 % band by coin-days above zero, **and** above the rises on the same coins (quiet, coins that have such a fall) with the band of the difference above zero.

## Bar 2, the money
**Named:** one post-only limit at the extreme sent at the moment (arrives 4 ms after the print's ms, lives 5 s, refused if the price is through it at arrival, filled only by a print strictly beyond it), stop a quarter of the way (0.3 - 5 %), 5 $ at the stop with fees, at most 500 $, maker 1.4 / taker 3.5 bps, live's way out (MACD 12/104/42 colour on 0.25 s bars, mean of the four grids' offsets; stop not sent before the fill + 4 ms; every order flies 4 ms; a taker gets the first print of its side). **R a lot above zero with its band**, on the quiet falls, both steps; fine and coarse apart.

**Beside, named now, no word:**
1. The same limit, out by market 10 s and 60 s after the fill.
2. Its twin with a limit exit: at that second a post-only order on the far quote (the last print of the taker who would fill it), 10 s to fill, only by a print through its price; refused or unfilled - the market at the end of the 10 s. The stop stays.
3. A post-only limit at the touch at the moment (the last print of our side), stop a quarter of the way beyond the extreme, lives 5 s; the same four ways out.
4. Every money row prints **way** (our price to the mid when the way out was decided), **exit cost** (that mid to the price got) and **fees** apart: R = way - cost - fees. The entry is a limit: its cost is nothing by construction.

## Rows beside both bars
Rises beside every row; months; fine / coarse; thirds of the 24 h $ over all coins (a slope or a border); without the 3 best coins; without the best day and hour; way thirds; hours of the day in four; coins listed under 30 days apart. The bars' rows that are not named give no word.

## Money on one 500 $ deposit
Live's stored filled orders (`/data/tk1125/exit-ahead/out/orders.tsv`, the fine step is live) on the same days: alone; with the quiet falls added; without the rises on quiet coins. $ and % of 500, largest fall, trades, won. Beside: this reader's replay of live's way out on live's own lots, so that its price by the tape is seen.

## Power (before the reading)
Blind counts (`quiet-falls/quiet-blind.md`, nothing after a send read): 18 225 sticks on 69 days; quiet falls **4 800** moments of 424 coins, 2 423 coin-days; rises on the falls' coins 4 129; fine / coarse falls 538 / 4 262; listed under 30 days 35.
- Bar 1 (model: the band of 1 - 10 November shrunk by the root of the count): standard error 2.5 bps, of the difference 3.5; at 80 % power a way of 7 bps is told from zero and a gap of 10 bps from the rises. A true +48 passes, a true +20 passes half the time.
- Bar 2 (model, from H-593's 113 fills of 416 moments): about 1 300 fills, standard error 0.04 R; 0.11 R is told from zero.

## Same thing first (1 - 10 November, `quiet-falls/quiet-same.md`)
The tape reads the same way as the quotes; no vendor file is needed. On the page's moments (a third of the way), falls on quiet coins, 414: quotes +47.0 [+30.4 .. +63.3]; tape on the quotes' clock +46.8 (less quotes -0.2 [-3.5 .. +3.0]); **tape on the frozen clock ts + 8: +42.3 [+27.6 .. +56.3]**, less quotes -4.7 [-14.0 .. +1.5], under the 10 bps. The verifier's 416 first moments come back to the unit (+47.8 by my quotes). Rises on quiet coins: quotes +1.3, tape +6.7. The tape leans 4 - 5 bps against the thesis on this cell and for the rises.

## Deviations
1. **The first reading died, nothing seen.** `tk1125-quiet-read` was killed for memory at 07:18:45 UTC (20 GB, its limit) after 2 min 41 s; `read.log` empty, no table written. Cause: the calibration on live's own orders kept a tape of every coin. Mend before the second start: one coin's tape at a time; each coin's rows go to `quiet.tsv` as it finishes and a restarted pass does not read it again. No rule, row or border changed.
2. **Added after the reading:** two deposit rows with live's lots at this reader's tape price (`live replayed by the tape`), from the same finished rows; every other figure of the second run equals the first.
3. The sticks are `cut2/marks25.tsv`; the verifier read `who-blow/marks25.tsv` - the 416 moments of 1 - 10 November come out the same.
