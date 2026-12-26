# TK-1125 / H-597: falls on quiet coins, the way back after the stick

Owner: «мы щас ищем взлом для вот этой стратегии где купить в конце палки так чтобы ебало себе не сломать если что» ·
«я верю что эта механика по разному работает в лонг и в шорт потому что механика шорта и лонга отличается закономерно» ·
«проверь еще с ебаным шагом цены монеты» · «поверхностные выводы ложно положительные ложноотрицательные не нужны».

**Frozen before any outcome of the other days is read.** Seen days (they were read for other levers): a candidate, never a proof.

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
