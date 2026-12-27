# TK-1125 H-620: exits on version 4, what its falls are made of, levers on them

Owner: «13% просадка мне не нравится» · «меня интересует всегда просадка и риск ревард» · «а если все вместе? с тейком наполовину. ты делал же тесты с тейками разными? наполовину на треть и так далее?» · «напоминаю что мы ищем взлом а не опровержение предыдущей версии» · «таймер мне совсем не нравится».

## State (27.12): no table, no number - old post-only rule, the pass was stopped

Coordinator, the owner's order: «так досчитывай 4 вариант и делай валидацию всего что есть потому что это выглядит супер подозрительно». The engine's post-only rule is wrong (a print beyond our price is taken for a crossing), so version 4's lots are made again (`t3/tk1125-post-only`, H-621). The pass on the old lots was stopped after 3 of 8 cells: no row, fall or lever was computed. The reader is written; its rows, falls and levers have never run on data (the lots' extras ran on three cells).

## Run on the new lots (one command, from the PC, this branch)

`bash tools/p42/tk1125/exits-v4/run.sh /data/tk1125/exits-v4/ranges-new.txt post-only`

- `ranges-new.txt` (on srv, to be written by whoever makes the lots): one line, for each range `--range <look dir> <from> <to> <pass dir> <live $> <live lots> <live fall>`; the old rule's line is `/data/tk1125/assembly/ranges.txt`. The three gate numbers are live's on the NEW lots.
- A pass dir holds `sn/p{0,500,250,750}/` (cells 3404, 7101, 3408, 7108 in the fills and `blow-orders.tsv` with `max1s_pct`), `walk.tsv` (with the later sales of a stop) and `store/`; the assembly's are `/dev/shm/tk1125-assembly/{fj,oct}` (made by `tools/p42/tk1125/assembly/srv.sh`). `<look dir>` is the honest look's directory of the range.
- Output: `/data/tk1125/exits-v4/post-only/` and `kb/task/TK-1125/exits-v4/post-only/` (`exits.tsv`, `exit-picks.txt`, `falls.tsv`, `levers.tsv`, `lever-picks.txt`).
- Wall: about 40 min of the run (measured 4 min a cell, 8 cells; rows and draws not measured), plus the build (20 min the first time, when `src/` differs). 3 cores, 16 G.
- Before it: merge the post-only branch into this one if it changes `looks/src/assembly/`. Rows read: 149 exits and the joined one, 38 levers.

## Plan (written and pushed before any number, 27.12)

Thesis: the largest fall of the book is a row of losses on one coin and the walk back of lots that were ours; a part taken in the right place and the rest sold on the second touch cut it without touching income.

**Data.** The stored lots, walks and tick store of the assembly (H-616), no engine run. February - July and 1 October - 18 December 2026, seen days only; 1 February's lots out. One 500 $ deposit a grid, the mean of four grids, 4 ms; 8 ms for the best rows. Each range starts with no history.

**Version 4** = the assembly's A3: the near limit 0.05 % short, the risk set on the list (filled within 1 s, size by the book, half out at 2.5 %), the still-4-hours long beside it (its lots keep full size and have no part), the limit at the stop for 100 ms. Gate: 4 404 $ / fall 46 and 1 383 / 27. **Version 1** = live: 2 102 / 68 and 954 / 52.

**Measures, first:** the largest fall (% of 500 $), risk / reward (the mean winning lot over the mean losing one, $); then income, won, the worst lot, the longest losing run; long and short apart; SIRENUSDT apart.

**1. Exits on version 4.** The first part: none, or a third / a half / two thirds at 1.5 %, 2 %, 2.5 %, 1 R, 1.5 R, 2 R, a third or a half of the stick's largest 1 s move (R = the stop's distance). The rest: on the colour · a second limit at half the stick · post-only at the best price so far, set when the histogram (12 / 104 / 42 on 100 ms bars) turns against us, only after +2 % ours, on the colour if it does not fill. 25 x 3 = 75 rows, each with and without a part on the still line's lots, each read both / long / short; one more row joins the best long row and the best short row. A limit fills on a taker's print a whole step past it, for no more than the printed $; two orders of a lot never take the same print's coins; from the fill + 2 flights (the post-only one from its sign + 1 flight) to the stored exit.

**2. What the fall is made of,** versions 1 and 4: the ten deepest falls of the closed $ of a grid (peak to trough, one fall = one stretch under a peak): dates, hours, depth, lots, coins and sides, the longest row of losses on one coin, the share of one coin.

**3. Levers, on version 4, each known before the send** (history = the coin's lots the list admits, closed before the send; no clock):
- after 2 / 3 stops in a row on the same coin and side, or on the coin either side: the coin's next lots at a half / a quarter / none, until its next win or a stick larger than the last stopped one; and the same ending on a win only. A lot not sent still counts as a win or a stop;
- the coin's last 5 / 10 closed lots summing below zero (at least 3 closed): a half / a quarter / none;
- the open risk a coin (size x stop distance over its open lots) not above 1 / 2 / 3 x the median lot's risk: the new lot dropped, or cut to fit.

Beside each row: the same number of lots cut the same way at random, 2 000 draws; the row's place among them in the fall, $ and risk / reward.

**4. H-622, the stop that does not wait** (added 27.12 before any number). Cause seen: a price that jumped far beyond the stop, version 4 waiting 100 ms with its limit at the stop price (ROBOUSDT long, 4 September: 57.5 $ lost where the market at once lost 28.7; August - September is closed, the lot is not read here). Rule: a stopped lot whose price already stands beyond the stop by X of the stop's distance is sold at the market at once, else the 100 ms limit as now. X = 0.1, 0.25, 0.5, 1. Four readings of "the price stands": the last print, or the book's price for our size, each judged when the stop order is sent (the market sale is then the stored one, one flight) and when it arrives (the sale lands one flight later). Same table, same draws (the same number of lots a grid sent to the market at random among those under the limit, 2 000), same reading rule, both ways. The lots each X touches are counted and listed with their $ (`gone-lots.tsv`).

**5. Together.** Each range's picks - exit (long and short), lever, stop rule - applied together and alone, read on both ranges.

**Gate on the new lots.** Live's $, lots and fall without the lots of 1 February as H-621's `versions.tsv` says them (2 117.61 / 1 144.25 / 69.37 and 910.71 / 453.25 / 71.01 at 4 ms); the reader's version 4 must give its row "4 + take half" (4 404.46 / 48.74 and 1 370.10 / 48.42). Fees 0.014 / 0.035 % everywhere (В-391). 4 ms first; 8 ms when H-621's 8 ms lots exist. The week 19 - 25 December is not read here.

**Reading rule.** Pick on one range, read on the other, both ways, for the best row of 1 and of 3. The best row of a range = the smallest largest fall among rows whose $ is not under version 4's there; if none is under version 4's fall with that, the row with the most $ per $ of fall. A lever is said to differ from random on a range when its fall is under 95 % of the draws' falls and its $ not under their median. Every row stays in the tables; a result is a direction, not a closure.

**Rows read:** counted on the page after the run.
