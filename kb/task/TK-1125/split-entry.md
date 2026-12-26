# TK-1125 / H-588: the entry split into three to five limits, the mark says when (a look, 26.12.2026)

Owner (В-379): «попробуй поискать взлом на новой дате + частичных входах. типа не одной лимиткой входить тремя пятью» · «где купить в конце палки так чтобы ебало себе не сломать если что» · «если 5 стоп, тогда должна быть минимум 5 прибыль, а желатеьно соотношение 1к1.5 или 1к2 или даже 1к3» · «проверь еще с ебаным шагом цены монеты» · «только если пробуешь не упарывайся жестко. сначала мвп собирай».

**Frozen before any outcome of these rows** (this page's first commit). Seen days: 1 October - 18 December 2026. A candidate, never a proof; no engine run.

## Thesis
On a blow that goes on, deeper parts under one common stop buy better and risk less a dollar; on a blow that turns at the tip only the first part fills. Equal parts lose the turned blows' gain, so the ladder pays only where the mark says the price is not done. **False if the ladder at low-mark sends is no better than the single limit at the same sends.**

## Definitions
- **Send**: a row of `/data/tk1125/exit-ahead/out/orders.tsv` (every entry order of the live cell, filled or not; fine price step < 0.01 % of the price, live's own filter; coarse step apart). Four grids, a grid = sum / 4. No LYNUSDT, no TradFi.
- **E** = the send's price (the stick's extreme), **D** = live's stop distance = a quarter of the largest 1-s move, clamped to 0.3 - 5 %. **S** = E moved by D against us: the common stop price. `sd` = +1 when we buy.
- **Places** of N parts: E moved by D·k/N beyond the extreme, k = 0 .. N-1, rounded to the nearest price step (a tie to the side of E). Two parts on one step = one order of both sizes (counted: how often). A place at or beyond S is not sent (counted).
- **Size**, two readings of each ladder: **risk 5 $** (the named one): equal parts in $, all filled and stopped at the stop price = 5 $ with fees 0.049 % (1 % of the 500 $ deposit), all parts together at most 500 $; **live's total**: live's size split into equal parts. Live's size = min(5 / (D + 0.00049), 500) $. The exchange's minimum taken as 5 $ (the smallest part printed). The deposit's limit across positions is not held.
- **Fill** (`deeper-limit.md`): sent at `t_send`, 4 ms of flight; a part is refused if the last print at or before the arrival is strictly beyond its price (post-only); it lives 5 s from the arrival; it fills on a print strictly beyond its price by the right aggressor. No queue, no size of the print.
- **Way out** (one position): stop on any print at or beyond S from the first fill on; else 10 s after the first fill (+4 ms). The stop's market order arrives 8 ms after the print that fired it; a part filled before that arrival stays in the position (our cancel is not faster than our stop), none after. Every market order gets the worst print of our side in its ms. Fees 0.014 % in, 0.035 % out.
- **The mark** (H-587, prints alone): over the order's own blow (`t_blow_ms`, `ref_price` of `blow-orders.tsv`), the return of the print known 4 ms before the send from the farthest print the stick had reached by then (prints since `t_blow` - 1 s), over the return of the send's print (our price less the last print at or before the send). Low = under **0.244**. No mark (no own blow, or the last print at or beyond our price) = treated as high (one limit), counted.

## Rows (no others chosen later)
| row | sends | entry |
|---|---|---|
| live | every | one limit at E |
| A3, A5 | every | N = 3 / 5 places, one common stop S |
| B3, B5 | every | the same places, each part with D from its own price and its own exit on that stop (same 10 s clock); size: all filled and stopped = 5 $ (and live's total) |
| **C3** (**named**, risk 5 $), C5 | mark >= 0.244 or none: live; mark < 0.244: A3 / A5 | |
| D1 | as C, but the same number of sends picked at random inside the coin-day (per grid), 200 draws | control: the mark or only the dollars at risk |
| D2 | the other side of the border: ladder at mark >= 0.244, live below | control |

## Printed per row
Sends, lots, positions by parts filled, $ and % of 500 $, minuses, won, plus / minus, worst, fall (per grid, averaged), Sharpe by days (daily $ over the 79 days, x √365), stopped <= 0.1 s and <= 1 s from the first fill; long / short / all; fine and coarse step; months; without the 3 best coins; the five days the mark was found on (1 Oct, 1 Nov, 1 Dec, 8 Dec, 9 Dec), 2 - 10 November, the other days. Difference to live by coin-days, 95 % band (sum ± 1.96·√Σx² of the paired coin-day differences). $ per $ of planned loss of the filled parts.

## The blows that turned and that went on
At the send: **went on** = an order 1 % beyond E would fill (same rule); **turned** = live fills and that one does not; **no tip** = live does not fill (refused or never). The difference of A3, A5, C3, C5 to live in $ on each.

## Avalanches
Positions with all parts filled and stopped within 0.1 s of the first fill: how many, how many $, beside live's stopped <= 0.1 s on the same sends.

## The new data, counts only (2 - 10 November, Tardis minutes, `depth@0ms`)
At low-mark sends of those days. The book = the sizes last reported by the diffs of the send's minute and the minute before (no snapshot in the files: a level not changed there is unseen; said how often), events before `t_send`. **Usual size** = the median of the seen non-empty levels on our side within D of E. A place is **backed** if a level within one price step behind it (the place or one step deeper) holds >= 3 x usual. A place is **reached** if a print at or beyond it comes within the order's life; the price **turns at it** if in the 5 s after reaching it no print goes beyond the next place (the stop for the last one); beside: no print beyond one price step past the place. Counts: places backed, and the share turned among reached places, backed against the rest. No money rule from it.

## Gate
One part = live must give 405 lots and 911 $ a grid (fine step) before any other row is printed.

## Prediction (written before the run)
- A3 and A5 earn less than live: the turned blows' gain falls with the first part (about half of live's size at risk 5 $). Guess A3 650 $ a grid against 911.
- C3 within ±150 $ of live, the band includes zero: the bar is not met on the first clause. Low-mark sends are a minority (about a third of the sends).
- Turned-and-went-on split: the ladder gains on the went-on blows and loses on the turned; at the low-mark sends the gain on the first exceeds the loss on the second by less than the band.
- 2 - 10 November: backed places are rare (under 1 in 5) and the turn share there is within noise of the rest.

## Bar
The named row C3 (risk 5 $) either beats live's single limit by coin-days (the 95 % band of the paired difference above 0), or holds the money (at least 0.95 of live's) with the sum of minuses or the fall smaller by a quarter or more. Otherwise a direction, not a closure: what part works and what to try next.
